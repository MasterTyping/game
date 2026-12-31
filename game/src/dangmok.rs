//! 2층 보스 당목의 모습과 자세. 모형과 뼈대는 식구로 설 때와 같은 `assets/dangmok.glb` 하나이고(`folk`), 원점은 발바닥에서 1.4 위다.

use std::sync::LazyLock;

use glam::{Mat4, Quat, Vec3};
use sim::arena::Stage as Ground;
use sim::belfry::dial::{CALL, COUNT, GAP, LAND, LEAP, STOKE, TALLY, tally};
use sim::boss::{Boss, Hazard};
use sim::clock::{LASH_ARC, LASH_TURN, act, charge, licking, swing};
use sim::folk::Who;

use crate::folk::{kit, read};
use crate::models::{hex, instance};
use crate::puppet::{Hands, Look, Moves, Pose, Stage, yaw};
use crate::render::{DRY, Instance, PLAIN};
use crate::shapes::Shape::{self, *};
use crate::{devices, fx};

const BODY: [Shape; 6] = [DangmokHead, Dangmok, DangmokGear, DangmokHammer, DangmokClapper, DangmokPlates];
/// 당직의 등을 찬 왼쪽 허리. 기본 자세의 모형 좌표다.
const BELT: Vec3 = Vec3::new(-0.52, -0.02, -0.16);
/// 발바닥에서 원점까지.
pub const HIGH: f32 = 1.4;

/// `assets/folk/dangmok-*.txt`의 자세. 새 자세는 여기에 이름과 함께 더한다.
/// `count`는 망치를 세워 짚고 빈손을 펴 하나씩 세는 순간, `down`은 그 손바닥으로 아래를 눌러 "내려가라"고 하는 순간이다. 둘을 오가면 손짓이 된다.
/// `offer`는 추를 던져 올린 순간, `sweep`은 앞으로 뻗은 주먹에 밧줄을 감아쥔 순간이다.
const STANCES: [(&str, &str); 11] = [
    ("charge", include_str!("../assets/folk/dangmok-charge.txt")),
    ("clap", include_str!("../assets/folk/dangmok-clap.txt")),
    ("count", include_str!("../assets/folk/dangmok-count.txt")),
    ("down", include_str!("../assets/folk/dangmok-down.txt")),
    ("kneel", include_str!("../assets/folk/dangmok-kneel.txt")),
    ("lift", include_str!("../assets/folk/dangmok-lift.txt")),
    ("look", include_str!("../assets/folk/dangmok-look.txt")),
    ("offer", include_str!("../assets/folk/dangmok-offer.txt")),
    ("slam", include_str!("../assets/folk/dangmok-slam.txt")),
    ("stuck", include_str!("../assets/folk/dangmok-stuck.txt")),
    ("sweep", include_str!("../assets/folk/dangmok-sweep.txt")),
];

/// 이름으로 찾은 자세. 사이는 `Pose::mix`로 섞는다.
pub fn stance(name: &str) -> &'static Pose {
    static ALL: LazyLock<Vec<Pose>> = LazyLock::new(|| STANCES.iter().map(|(_, text)| read(&kit(Who::Dangmok).bones, text, |joint, by| Some((joint.to_owned(), by)))).collect());
    &ALL[STANCES.iter().position(|s| s.0 == name).unwrap_or_else(|| panic!("당목에게 {name} 자세가 없다"))]
}

// shortcut: 숙소의 놋쇠가 부르기 전에는 쓰는 데가 없다, 방4를 합치면 이 줄을 지운다
#[allow(dead_code)]
/// 규칙이 움직이지 않는 당목의 몸. 숙소에 선 놋쇠처럼 발의 자리와 도는 각(라디안)과 빛깔로 세운다.
pub fn figure(s: &mut Stage, pose: &Pose, feet: Vec3, turn: f32, tint: Vec3) {
    let at = Mat4::from_rotation_translation(Quat::from_rotation_y(turn), feet + Vec3::Y * HIGH);
    Look::new(&kit(Who::Dangmok).bones, pose, [0.0; 2], at).coat(s, &BODY, tint, (PLAIN, DRY));
}

/// 동작 한 토막의 한 순간: 틱, 자세의 이름(비면 선 자세), 부딪치듯 빨라지며 닿는지.
type Key = (f32, &'static str, bool);

/// 틱 `t`의 자세. 앞뒤의 두 순간을 섞는다. 끝난 뒤에는 마지막 순간에 머문다.
fn act_at(h: &Hands, keys: &[Key], t: f32) -> Pose {
    let still = |name: &str| if name.is_empty() { h.bones.rest() } else { stance(name).clone() };
    let next = keys.partition_point(|k| k.0 <= t);
    if next == 0 || next == keys.len() {
        return still(keys[next.min(keys.len() - 1)].1);
    }
    let (a, b) = (keys[next - 1], keys[next]);
    let x = (t - a.0) / (b.0 - a.0);
    still(a.1).mix(&still(b.1), if b.2 { x * x * x } else { x * x * (3.0 - 2.0 * x) })
}

/// 깊이 숙였다가 뛰어올라 망치를 들고, 내려서며 땅을 친다. 세기만큼 제자리에서 거듭 뛴다.
const HOP: &[Key] = &[(0.0, "", false), (24.0, "charge", false), (44.0, "lift", false), (58.0, "lift", false), (act::LAND as f32, "slam", true), (act::AGAIN as f32, "slam", false), (102.0, "lift", false), (108.0, "lift", false), (act::STOMP as f32, "slam", true)];
/// 망치를 들었다가 판의 홈을 내리쳐 쇳물을 튀긴다.
const SPIT: &[Key] = &[(0.0, "", false), (22.0, "lift", false), (28.0, "lift", false), (act::GULP as f32, "slam", true), (64.0, "slam", false), (86.0, "", false)];
const CLAD: &[Key] = &[(0.0, "", false), (22.0, "offer", false), (30.0, "clap", true), (54.0, "clap", false), (70.0, "", false)];
/// 셈을 놓쳤다. 손가락을 다시 펴 본다.
const LOST: &[Key] = &[(0.0, "", false), (18.0, "count", false), (44.0, "count", false), (62.0, "look", false), (96.0, "look", false), (112.0, "count", false), (130.0, "", false)];
/// 25틱에 하나씩 되풀이하는 것.
const TOSS: &[Key] = &[(0.0, "offer", false), (12.0, "count", false), (25.0, "offer", true)];
const POUND: &[Key] = &[(0.0, "slam", false), (4.0, "slam", false), (15.0, "lift", false), (25.0, "slam", true)];

/// 기둥에 박혀 있는지. 들이받다 비틀거리는 것은 박힌 것이다.
fn jammed(b: &Boss) -> bool {
    b.dazed > 0 && b.act == act::CHARGE
}

pub fn pose(b: &Boss, m: &Moves, h: &mut Hands) {
    let t = b.ticks as f32;
    let hush = !b.awake || m.talk;
    h.pose = match b.act {
        _ if b.hp <= 0.0 => stance("kneel").clone(),
        // 등을 돌리고 세고 있다. 하나씩 짚는 손이 천천히 오르내린다.
        _ if hush => h.bones.rest().mix(stance("count"), 0.5 - 0.5 * (m.clock * 1.4).cos()),
        // 종은 어깨로 들이받고 거기에 매달린다. 때가 다 되면 몸을 뗀다.
        _ if jammed(b) => stance("stuck").clone().mix(&h.bones.rest(), ((18.0 - b.dazed as f32) / 18.0).clamp(0.0, 1.0)),
        _ if b.dazed > 0 => stance("kneel").mix(&h.bones.rest(), ((24.0 - b.dazed as f32) / 24.0).clamp(0.0, 1.0)),
        act::HOP => {
            // 세 번째로 뛰는 것은 두 번째의 되풀이다.
            let more = (act::STOMP - act::LAND) as f32;
            let t = if t > act::STOMP as f32 { act::LAND as f32 + (t - act::LAND as f32) % more } else { t };
            let last = b.ticks as f32 >= act::LAND as f32 + more * b.level.saturating_sub(1) as f32;
            act_at(h, HOP, if last { t.min(act::AGAIN as f32) } else { t })
        }
        act::SPIT => act_at(h, SPIT, t),
        act::CHARGE => {
            let (ready, left) = charge(b);
            // 빗나가면 발을 버티며 멎는다.
            h.bones.rest().mix(stance("charge"), if left > 0.0 { (ready * 2.2).min(1.0) } else { 0.45 })
        }
        act::TONGUE => stance("sweep").clone(),
        act::CLAD => act_at(h, CLAD, t),
        act::DIZZY => act_at(h, LOST, t),
        act::BOMBS => act_at(h, TOSS, t % 25.0).mix(&h.bones.rest(), ((t - 100.0) / 20.0).clamp(0.0, 1.0)),
        act::GEARS => {
            let end = 20.0 + 25.0 * (b.level * 2) as f32;
            let pound = act_at(h, POUND, (t + 5.0).min(end + 5.0) % 25.0);
            h.bones.rest().mix(&pound, (t / 14.0).min(1.0)).mix(&h.bones.rest(), ((t - end - 12.0) / 20.0).clamp(0.0, 1.0))
        }
        act::PENDULUM => match swing(b.level, b.ticks) {
            // 통나무를 맨 데를 가리키듯 망치를 들었다가 판을 치면 그것이 놓인다.
            Some((_, ready)) => act_at(h, &[(0.0, "", false), (0.35, "lift", false), (0.62, "slam", true), (0.85, "slam", false), (1.0, "", false)], ready),
            None => h.bones.rest(),
        },
        COUNT => {
            let (_, t) = tally(b);
            let call = CALL as f32;
            let last = call + GAP as f32 * 3.0;
            if t <= LAND {
                // 멀리 뛰어 가운데에 내려선다. `HOP`과 같은 몸짓이고 틱만 다르다.
                act_at(h, &[(0.0, "", false), (LEAP as f32 - 4.0, "charge", false), (LEAP as f32 + 14.0, "lift", false), (LAND as f32, "kneel", true)], t as f32)
            } else if t < CALL {
                act_at(h, &[(LAND as f32, "kneel", false), (call - 10.0, "lift", false), (call, "slam", true)], t as f32)
            } else if (t as f32) < last {
                act_at(h, POUND, (t - CALL) as f32 % GAP as f32)
            } else {
                // 넷까지 세고, 다시 세어 본다. 빈 둘은 끝내 부르지 못한다.
                act_at(h, &[(last, "slam", false), (last + 8.0, "slam", false), (last + 28.0, "count", false), (last + STOKE as f32, "look", false), (TALLY as f32 - 20.0, "look", false), (TALLY as f32, "", false)], t as f32)
            }
        }
        _ => h.bones.rest(),
    };
    if jammed(b) && b.hp > 0.0 {
        // 규칙의 몸은 기둥에서 한 뼘 떨어져 멎는다. 어깨가 기둥에 닿게 앞으로 옮긴다.
        h.shift("Hips", 0.0, 0.0, -0.75 * (b.dazed as f32 / 18.0).min(1.0));
    }
    let breath = (m.clock * 1.6).sin();
    h.size("Chest", 1.0 + breath * 0.004, 1.0 + breath * 0.006, 1.0 + breath * 0.008);
    h.turn("Chest", breath * 0.4, 0.0, 0.0);
    h.turn("Head", -breath * 0.4, 0.0, 0.0);
    if let Some((way, ready)) = licking(b).filter(|_| b.dazed == 0 && b.hp > 0.0) {
        // 밧줄이 가는 쪽으로 허리부터 비튼다.
        let speed = LASH_TURN[(b.level.clamp(1, 3) - 1) as usize];
        let gone = ((ready - 1.0).max(0.0) * 36.0 / 60.0 * speed).min(LASH_ARC * 2.0);
        let turn = (way * (gone - LASH_ARC * ready.min(1.0))).to_degrees() * 0.32;
        h.turn("Spine", 0.0, turn, 0.0);
        h.turn("Chest", 0.0, turn, 0.0);
    }
    let running = b.act == act::CHARGE && charge(b).0 == 1.0 && charge(b).1 > 0.0 && b.dazed == 0;
    if running || b.act == act::SIT && b.hp > 0.0 && b.dazed == 0 {
        stride(h, m, running);
    }
}

/// 내딛는 다리. 걸음은 천천히 무겁고, 들이받을 때는 낮고 빠르다.
fn stride(h: &mut Hands, m: &Moves, running: bool) {
    let speed = m.go.with_y(0.0).length();
    let part = (speed / 4.0).min(1.0);
    let (pace, wide) = if running { (17.0, 26.0) } else { (7.4, 20.0) };
    let (s, c) = (m.clock * pace).sin_cos();
    for (side, s, c) in [("R", s, c), ("L", -s, -c)] {
        // 앞으로 나올 때 무릎을 접어 든다.
        let lift = c.max(0.0) * part;
        for half in ["Seat", "Thigh"] {
            h.turn(&format!("{half}{side}"), wide * 0.5 * s * part + 5.0 * lift, 0.0, 0.0);
        }
        for half in ["Knee", "Shin"] {
            h.turn(&format!("{half}{side}"), -wide * 0.8 * lift, 0.0, 0.0);
        }
        h.turn(&format!("Foot{side}"), -wide * s * part * 0.6 + wide * 0.6 * lift, 0.0, 0.0);
    }
    h.shift("Hips", 0.0, (-0.05 + 0.05 * (2.0 * m.clock * pace).cos()) * part, 0.0);
    h.turn("Chest", 0.0, 4.0 * s * part, 0.0);
}

pub fn draw(s: &mut Stage, b: &Boss, look: &Look) {
    // 등은 허리가 기울어도 곧게 매달린다.
    let ring = look.spot("Hips", BELT);
    s.out.push(instance(DiaLamp, ring, Quat::from_rotation_y(yaw(b.facing)), Vec3::splat(1.25), Vec3::ONE.extend(1.0), PLAIN));
    let wick = ring - Vec3::Y * 0.45;
    fx::flame(s.out, wick - Vec3::Y * 0.10, 0.34, 1.0, 97);
    // 아직 등을 돌리고 세는 동안에는 안개 속에서도 불이 번져, 어디로 가야 하는지 보인다.
    let (wide, strong) = if b.awake { (1.5, 0.55) } else { (5.0, 0.95) };
    fx::sprite(s.out, wick, wide, (hex(0xffb052), strong), (0, 0.0, 0.0));
    if let Some(from) = b.chain.filter(|_| b.hp > 0.0) {
        // 짝이 밟은 발판에서 그의 청동판까지 팽팽하게 당겨진 사슬
        let belt = look.spot("Spine", Vec3::new(0.0, -0.30, 0.0));
        devices::cord(s.out, CordChain, from + Vec3::Y * 0.4, belt, 2.4);
        fx::sprite(s.out, belt, 1.6, (hex(0xffb84a), 0.5), (0, 0.0, 0.0));
    }
    if b.flash > 21 {
        look.body(s, &BODY, true, Vec3::ONE);
    } else {
        look.coat(s, &BODY, Vec3::ONE, (PLAIN, DRY));
    }
}

/// 바닥에 보이는 동작의 예고. 째깍에게서 온 것은 그대로고, 세러 뛰어들 때의 자리만 더한다. 부른 쪽은 `belfry::dial::sector`가 그린다.
pub fn omen(out: &mut Vec<Instance>, b: &Boss, stage: &Ground, at: Vec3) {
    crate::clock::omen(out, b, stage, at);
    if b.act == COUNT && b.dazed == 0 && b.hp > 0.0 && (LEAP..LAND).contains(&b.ticks) {
        fx::mark(out, b.mark, b.radius * 2.0, (b.ticks - LEAP) as f32 / (LAND - LEAP) as f32);
    }
}

/// 후리는 종줄. 왼손에서 내려와 발목 높이로 뻗고, 끝에 작은 추가 달려 팽팽하다. `at`은 규칙의 줄이 도는 자리다.
pub fn rope(out: &mut Vec<Instance>, h: &Hazard, at: Vec3, fist: Vec3) {
    let way = h.way * h.reach;
    let live = h.ticks >= h.wait;
    let near = (h.ticks as f32 / h.wait.max(1) as f32).min(1.0);
    // 겨누는 동안에는 판에 늘어져 있다가 들린다.
    let low = at - Vec3::Y * 0.42 * (1.0 - near.powi(3));
    fx::lane(out, at - Vec3::Y * 0.5, way, (way.length(), h.size), (hex(fx::DANGER), if live { 0.9 } else { 0.5 + 0.3 * near }), near);
    let bend = low + way * 0.20;
    devices::cord(out, CordRope, fist, bend, 2.6);
    devices::cord(out, CordRope, bend, low + way * 0.97, 2.6);
    out.push(instance(DiaWeight, low + way * 0.97, Quat::from_rotation_arc(Vec3::NEG_Y, way.normalize_or(Vec3::X)), Vec3::splat(0.34), Vec3::ONE.extend(1.0), PLAIN));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::puppet::{Puppet, Troupe};
    use sim::castle::Place;

    /// 종탑의 보스는 당목으로 그려지고, 자세마다 온몸이 성하다.
    #[test]
    fn he_stands_as_the_boss_of_the_belfry() {
        let (troupe, mut puppet) = (Troupe::load(), Puppet::default());
        let b = Boss::new(Place::Belfry, Vec3::Y * HIGH, 1.0, 1.0);
        puppet.tick(&troupe, Some(&b), (false, false));
        let (mut out, mut bones) = (vec![], vec![]);
        puppet.draw(&troupe, &mut Stage { out: &mut out, bones: &mut bones }, &b, 1.0, 0.0);
        assert!(BODY.iter().all(|s| out.iter().any(|i| i.shape == *s as u32)));
        for (name, _) in STANCES {
            assert!(kit(Who::Dangmok).bones.place(stance(name)).iter().all(|m| m.w_axis.is_finite() && m.w_axis.truncate().length() < 6.0), "{name}");
        }
    }
}
