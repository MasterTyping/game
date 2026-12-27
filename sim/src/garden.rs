//! 성 1층 "바람의 정원".
//!
//! 한 바닥에 이어진 여섯 뜰(`grounds`) | 팔랑의 무대(`hill`)

use glam::{Quat, Vec3};

use crate::boss::{Arena, Beat, Boss, HazardKind, PropKind, Touch};
use crate::castle::{APART, Place};
use crate::level::Level;
use crate::rooms::Bot;
use crate::{DT, Input, World};

pub mod bout;
pub mod grounds;
pub mod hill;

/// 폐허와 풍차 뜰의 반쪽 열쇠. 둘 다 얻으면 성문 뜰로 가는 문이 열린다.
pub(crate) const HALVES: usize = 9;

/// 정원의 땅과 무대.
pub const SPANS: [[f32; 2]; 2] = [[0.0, grounds::WIDE], [grounds::WIDE + APART, grounds::WIDE + APART + hill::WIDE]];

pub(crate) fn level() -> Level {
    let arena = SPANS[1][0];
    let mut l = Level::rooms(Place::Garden, &SPANS, hill::exit(arena));
    grounds::build(&mut l);
    hill::build(&mut l, arena, BODY);
    l.passage([(grounds::DOOR, Vec3::NEG_X), (hill::door(arena), Vec3::NEG_Z)], None, Some(grounds::GATE));
    l
}

/// 맞물린 열쇠를 들고 있고, 아직 무대에 들어가지 않았는지.
pub fn holds_key(w: &World) -> bool {
    w.level.group_on(HALVES, w.tick) && w.level.floor.as_ref().is_some_and(|f| !f.visited[1])
}

/// 팔랑의 동작. 그림도 이 번호를 본다.
pub mod act {
    pub const DRIFT: u32 = 0;
    pub const FAN: u32 = 1;
    pub const SEEDS: u32 = 3;
    /// 한쪽 끝으로 날아가 반대쪽으로 바람을 분다. `facing`이 바람의 방향이다.
    pub const GALE: u32 = 5;
    /// 높이 가로지르며 씨앗을 줄지어 떨어뜨린다. 쏘아 떨어뜨릴 수 있다.
    pub const BOMBER: u32 = 6;
    /// 바닥에 길을 그은 뒤 낮게 가로지른다.
    pub const SWOOP: u32 = 7;
    /// 떠도는 회오리를 부른다.
    pub const TWISTER: u32 = 8;
    /// 높이 맴돌며 노려 쏜다. 떨어뜨리지 않으면 한참을 계속한다.
    pub const ACE: u32 = 9;
}

/// 열 단계. 새것을 맨 앞에 둔다. 나는 동작끼리는 단계가 바뀌어도 이어지지 않게 늘 다른 동작을 사이에 둔다.
pub(crate) const PHASES: [&[Beat]; 10] = [
    &[&[(act::SEEDS, 1)]],
    &[&[(act::FAN, 1)]],
    &[&[(act::SWOOP, 1)]],
    &[&[(act::BOMBER, 1)], &[(act::SEEDS, 1)]],
    &[&[(act::GALE, 1)], &[(act::BOMBER, 1)]],
    &[&[(act::TWISTER, 1)], &[(act::SWOOP, 2)]],
    &[&[(act::BOMBER, 1), (act::TWISTER, 1)], &[(act::FAN, 2)]],
    &[&[(act::GALE, 1), (act::SEEDS, 2)], &[(act::BOMBER, 2)]],
    &[&[(act::FAN, 1), (act::TWISTER, 1)], &[(act::SWOOP, 2), (act::SEEDS, 1)]],
    &[&[(act::ACE, 1), (act::SEEDS, 1)], &[(act::GALE, 1), (act::TWISTER, 1)]],
];

/// 동작의 무게. 한 번에 읽을 것과 할 일이 많을수록 크다.
#[cfg(test)]
pub(crate) fn weight(act: u32) -> f32 {
    match act {
        // 표시된 자리에서 걸어 나온다.
        act::SEEDS => 1.0,
        // 사이의 틈을 찾아야 한다.
        act::FAN => 1.1,
        // 때맞춰 길에서 나와야 한다.
        act::SWOOP => 1.4,
        // 줄지은 자리를 피하며 위를 쏜다.
        act::BOMBER => 1.6,
        // 바람을 거스르며 공을 피한다.
        act::GALE => 1.7,
        // 다른 동작 중에도 계속 지켜봐야 한다.
        act::TWISTER => 2.0,
        // 쉬지 않고 움직이며 격추해야 끝난다.
        _ => 3.0,
    }
}

/// `GALE`에서 바람이 부는 틱.
pub const BLOW: std::ops::Range<u32> = 90..240;
/// 바람이 미는 빠르기. 거슬러 달리면 제자리에서 버틴다.
const BLOW_SPEED: f32 = 3.5;
/// `SWOOP`에서 한 번 가로지르는 데 걸리는 틱과, 그중 길이 보이는 틱과 달리는 틱.
const SWEEP: u32 = 150;
const LANE: std::ops::Range<u32> = 40..SWEEP;
const RUSH: u32 = 90;
/// 노린 사람의 앞뒤로 달려오는 거리. 가운데 가까이에서는 탑을 이만큼(라디안)까지만 돈다.
const RUSH_HALF: f32 = 14.0;
const RUSH_TURN: f32 = 1.9;
/// 땅에 선 사람의 가운데가 이보다 길에서 멀면 맞지 않는다.
pub const LANE_HALF: f32 = 1.5;
/// 달릴 때는 낮게 웅크려 한 번 뛰어서 넘을 수 있다.
const LOW: f32 = 1.1;
const BODY: f32 = 1.5;
const TUCKED: f32 = 1.1;
/// 뛰어도 닿지 않는, 쏘아서 떨어뜨리는 높이. 돌단에서 뛰면 덮칠 수 있다.
const SKY: f32 = 8.0;
/// `BOMBER`가 자리를 잡는 틱과 한 번 가로지르는 틱, 틱마다 가는 거리.
const CLIMB: u32 = 45;
const PASS: u32 = 240;
const CRUISE: f32 = 0.11;
/// 씨앗이 팔랑의 높이를 지날 때 팔랑도 그 위에 오도록 앞서 놓는 거리.
const LEAD: f32 = 7.0;
/// 나란한 씨앗 줄의 사이. 줄 사이로도 빠져나간다.
const LANE_GAP: f32 = 4.0;
/// 부채의 이웃한 공 사이의 각도.
pub const FAN_GAP: f32 = 0.42;
/// 나는 동안 버티는 힘. 기본 방울 여섯이고 `ACE`는 열이다.
const GRIP: f32 = 60.0;
const ACE_GRIP: f32 = 100.0;
const ACE_TICKS: u32 = 600;
/// 떨어진 뒤 비틀거리는 틱. 한 번 떨어뜨려 한 단계를 다 깎지는 못한다.
const DAZE: u32 = 80;
const WHIRL_WAIT: u32 = 50;
/// 언덕을 떠도는 회오리의 빠르기.
const WHIRL_SPEED: f32 = 4.5;
/// 건초를 남기는 마지막 씨앗의 크기.
pub(crate) const LAST_SEED: f32 = 1.1;
/// 사람이 부딪치지 않게 떠다닐 때 더 오르는 높이.
const HIGH: f32 = 2.6;
pub(crate) const BALE: f32 = 0.9;
/// 건초를 쳐 보내는 데 드는 방울의 피해. 기본 방울로 네 번이다.
pub(crate) const BALE_HP: f32 = 40.0;
const PINWHEEL_HP: f32 = 30.0;
/// 바람개비가 멈춰 있는 틱. 혼자면 반대쪽 끝까지 달려갈 수 있다.
const PINWHEEL_DOWN: u32 = 210;
const SOLO_PINWHEEL_DOWN: u32 = 720;
/// 팔랑이 맴도는 둘레의 반지름과, 가까운 사람에게서 비켜난 각도.
const POST: f32 = 13.0;
const ASIDE: f32 = 0.65;
/// 옮겨 갈 때와 숨을 고를 때 한 틱에 가는 거리.
const GLIDE: f32 = 0.7;
const STROLL: f32 = 0.16;

/// 비틀거리는 동안 땅으로 내려앉는다. 하던 공격은 그만둔다. 무너진 바깥에서 떨어져도 언덕 위로 온다.
pub(crate) fn slump(b: &mut Boss, a: &mut Arena) {
    linger(a);
    b.radius = BODY;
    let ground = a.stage.land(b.pos, 2.0);
    b.pos = b.pos.move_towards(ground.with_y(b.pos.y), 0.3);
    b.pos.y = (b.pos.y - 0.25).max(ground.y + BODY).min(b.pos.y);
    if b.act != act::DRIFT || b.ticks > 0 {
        // 막 쓰러졌다. 건초에 맞아도 날던 것은 떨어진다.
        b.dazed = b.dazed.min(DAZE);
        b.fly(0.0);
        b.over.clear();
        b.act(act::DRIFT);
    }
    if b.dazed == 1 {
        // 실컷 맞았으니 숨을 고르지 않고 바로 다음 동작을 한다. 동작마다 예고는 따로 있다.
        b.begin(PHASES[b.phase as usize]);
    }
}

/// 언덕을 맴돌다가 `PHASES`의 동작을 차례로 한다. 겹친 동작은 무대에서 따로 벌어진다.
pub(crate) fn attack(b: &mut Boss, a: &mut Arena) {
    let prey = a.nearest(b.pos);
    if !matches!(b.act, act::GALE | act::SWOOP | act::BOMBER) && !aimed(b) {
        b.face(prey);
    }
    linger(a);
    for l in b.layers() {
        if stage(a, l.act, l.ticks, l.level) {
            b.over.retain(|o| o.act != l.act);
        }
    }
    b.radius = if b.act == act::SWOOP { TUCKED } else { BODY };
    let center = hill::center(b);
    let ground = a.stage.land(prey, 0.0).y;
    // 사람이 선 둘레. 땅의 끝과 탑에서는 비켜난다.
    let edge = if b.form() > 0 { hill::CORE } else { hill::RIM };
    let (turn, around) = (hill::toward(prey - center), (prey - center).with_y(0.0).length().clamp(hill::TOWER[0] + 3.0, edge - 2.5));
    let float = b.home.y + ground + (b.ticks as f32 * 0.08).sin() * 0.25;
    let high = b.home.y + ground + HIGH;
    // 사람의 어느 쪽에 있는지. 가까운 쪽에서 시작한다.
    let side = if (hill::toward(b.pos - center) - turn).sin() < 0.0 { -1.0 } else { 1.0 };
    let t = b.ticks;
    match b.act {
        act::FAN => {
            // 세기만큼 거듭 펼치고, 그때마다 다시 겨눈다.
            let shots = fan(b.level);
            if t >= 35 && (t - 35).is_multiple_of(40) && (t - 35) / 40 < b.level {
                let from = b.pos.with_y(ground + 0.9);
                for n in 0..shots {
                    let turn = (n as f32 - (shots - 1) as f32 / 2.0) * FAN_GAP;
                    a.orb(from, Quat::from_rotation_y(turn) * b.facing * 8.0, 0.45);
                }
            }
            if t > 45 + 40 * b.level {
                b.act(act::DRIFT);
            }
        }
        act::SWOOP => {
            let since = (t - 1) % SWEEP;
            if since < LANE.start {
                // 사람을 지나는 둘레를 골라 가까운 쪽 끝으로 높이 날아간다. 길이 보인 뒤에는 바꾸지 않는다.
                let sign = if since == 0 { -side } else { spin(b, center) };
                b.mark = (center + hill::spot(turn, around)).with_y(ground);
                fly(b, a, center + hill::spot(turn - sign * half_turn(around), around), high, GLIDE);
                b.facing = way_around(hill::toward(b.pos - center), sign);
            } else {
                let lane = Lane::of(b);
                let part = since.saturating_sub(RUSH) as f32 / (SWEEP - RUSH) as f32;
                let y = b.pos.y + (b.mark.y + LOW - b.pos.y).max(-0.07);
                let next = lane.at(part).with_y(y);
                b.pos = if since < RUSH { b.pos.with_y(y).move_towards(next, GLIDE) } else { next };
                b.facing = way_around(hill::toward(b.pos - center), (lane.to - lane.from).signum());
            }
            if t > SWEEP * b.level {
                b.act(act::DRIFT);
            }
        }
        act::BOMBER => {
            let (pass, since) = (t.saturating_sub(CLIMB) / PASS, t.saturating_sub(CLIMB) % PASS);
            if t == 1 {
                b.facing = way_around(hill::toward(b.pos - center), -side);
            }
            if t == CLIMB / 2 {
                b.fly(GRIP);
            }
            // 둘레는 가로지르기 전에만 고른다. 한 번 비켜서면 그동안은 안심하고 쏠 수 있다.
            if t < CLIMB || since > PASS - 40 {
                b.mark = center + hill::spot(turn, around);
            }
            let ring = (b.mark - center).length();
            if t < CLIMB {
                let sign = spin(b, center);
                fly(b, a, center + hill::spot(turn - sign * PASS as f32 * CRUISE * 0.45 / ring, ring), SKY, GLIDE);
                b.facing = way_around(hill::toward(b.pos - center), sign);
            } else {
                if since == 0 && pass == 1 {
                    b.facing = -b.facing;
                }
                let sign = spin(b, center);
                let here = hill::toward(b.pos - center);
                let far = (b.pos - center).with_y(0.0).length();
                let next = here + sign * CRUISE / far;
                b.pos = (center + hill::spot(next, far + (ring - far).clamp(-0.1, 0.1))).with_y(b.pos.y + (SKY - b.pos.y).clamp(-0.2, 0.2));
                b.facing = way_around(next, sign);
                if since % 20 == 1 && since < PASS - 45 {
                    for lane in 0..b.level {
                        let out = ring + (lane as f32 - (b.level - 1) as f32 / 2.0) * LANE_GAP;
                        // 처음 가로지를 때 건초 하나를 남긴다. 되돌려 보내면 바로 떨어진다.
                        let last = pass == 0 && since == 61 && lane == 0;
                        let at = center + hill::spot(next + sign * LEAD / ring, out.clamp(hill::TOWER[0] + 1.5, edge - 1.5));
                        a.rock(at.with_y(SKY), if last { LAST_SEED } else { 0.9 }, 50);
                    }
                }
            }
            if t >= CLIMB + PASS * 2 {
                b.fly(0.0);
                b.act(act::DRIFT);
            }
        }
        act::ACE => {
            if t == CLIMB / 2 {
                b.fly(ACE_GRIP);
            }
            // 탑을 등지고 사람의 앞을 크게 오간다. 땅의 끝이나 돌단에 선 사람도 늘 겨눌 수 있다.
            let ahead = turn + 1.6 * (t as f32 * 0.008).sin();
            fly(b, a, center + hill::spot(ahead, 8.0), SKY, 0.12);
            // 세 발씩 끊어 노린다. 멈추지 않고 달리면 모두 뒤에 떨어진다.
            let since = t.saturating_sub(CLIMB);
            if t >= CLIMB && since % 90 < 12 * (2 + b.level) && (since % 90).is_multiple_of(12) {
                let at = a.prey[since as usize / 90 % a.prey.len()];
                a.orb(b.pos, (at - b.pos).normalize_or(Vec3::NEG_Y) * 9.0, 0.45);
            }
            if t >= ACE_TICKS {
                b.fly(0.0);
                b.act(act::DRIFT);
            }
        }
        act::GALE => {
            // 사람과 같은 둘레에 비켜서서 둘레를 따라 분다. 버티지 않으면 끝으로 밀려나고, 탑의 뒤는 바람이 닿지 않는다.
            if t < 15 {
                b.mark = center + hill::spot(turn + side * (POST / around).min(1.6), around);
                b.facing = (prey - b.mark).with_y(0.0).normalize_or(b.facing);
            }
            let y = if (60..240).contains(&t) { float } else { high };
            // 옮겨 다닐 때는 사람이 부딪치지 않게 높이 날고, 먼저 가 있던 사람이 비키도록 천천히 내려온다.
            if t >= 15 {
                b.pos = a.stage.circle(b.pos, b.mark.with_y(b.pos.y), if t < 60 { GLIDE } else { 0.1 });
            }
            b.pos.y += (y - b.pos.y).clamp(-0.06, 0.2);
            if BLOW.contains(&t) {
                a.push = b.facing * BLOW_SPEED;
                let stage = a.stage;
                for bale in a.props.iter_mut().filter(|p| p.kind == PropKind::Bale && p.flung.is_none()) {
                    bale.pos = stage.land(bale.pos + b.facing * BLOW_SPEED * DT, 1.5) + Vec3::Y * bale.size;
                }
                let (since, every) = (t - BLOW.start, 45 - 10 * b.level);
                if since % every == 10 {
                    let across = Vec3::Y.cross(b.facing);
                    let at = (prey - b.pos).dot(across);
                    let off = [at, -4.0, 4.0, at][(since / every) as usize % 4];
                    let from = b.pos.with_y(ground + 0.9) + across * off + b.facing * 1.5;
                    // 코앞에 선 사람은 보고 피할 틈이 없으므로 그 공은 쏘지 않는다.
                    if a.nearest(from).distance(from) > 4.8 {
                        a.orb(from, b.facing * 7.0, 0.45);
                    }
                }
            }
            if t > 260 {
                b.act(act::DRIFT);
            }
        }
        _ => {
            // 가까운 사람의 곁을 맴돌며 숨을 고른다. 겹친 동작이 끝나야 다음으로 넘어간다.
            let lean = if b.beat.is_multiple_of(2) { ASIDE } else { -ASIDE };
            let goal = center + hill::spot(turn + lean, POST);
            // 사람의 머리 위를 지나 옮겨 갈 때는 높이 난다.
            let far = (goal - b.pos).with_y(0.0).length() > 4.0;
            fly(b, a, goal, if far { high } else { float }, STROLL);
            if b.act != act::DRIFT {
                if stage(a, b.act, t, b.level) {
                    b.act(act::DRIFT);
                }
            } else if t > b.pause() && b.over.is_empty() {
                b.begin(PHASES[b.phase as usize]);
            }
        }
    }
}

/// `y`로 떠오르며 언덕을 돌아 `goal`로 간다. 낮게 떠 있으면 먼저 떠오른다. 곁에 선 사람을 치고 가지 않는다.
fn fly(b: &mut Boss, a: &Arena, goal: Vec3, y: f32, step: f32) {
    let from = b.pos;
    b.pos.y += (y - from.y).clamp(-0.2, 0.2);
    if step <= STROLL || from.y > y - 1.0 {
        b.pos = a.stage.circle(b.pos, goal.with_y(b.pos.y), step);
    }
}

/// 언덕의 `turn` 쪽에서 둘레를 따라 `sign`으로 도는 방향.
fn way_around(turn: f32, sign: f32) -> Vec3 {
    Quat::from_rotation_y(turn) * Vec3::NEG_Z * sign
}

/// 보스가 둘레를 어느 쪽으로 도는지. `toward`가 커지는 쪽이 1이다.
fn spin(b: &Boss, center: Vec3) -> f32 {
    1f32.copysign((b.pos - center).cross(b.facing).y)
}

/// 둘레 `around`에서 노린 사람의 앞뒤로 달리는 각도.
fn half_turn(around: f32) -> f32 {
    (RUSH_HALF / around).min(RUSH_TURN)
}

/// 바닥에 보이는 길. 언덕의 둘레를 따라 굽어 있다. `from`에서 `to`(라디안)까지 달린다.
#[derive(Clone, Copy, Debug)]
pub struct Lane {
    pub center: Vec3,
    pub radius: f32,
    pub from: f32,
    pub to: f32,
}

impl Lane {
    fn of(b: &Boss) -> Self {
        let center = hill::center(b).with_y(b.mark.y);
        let radius = (b.mark - center).length();
        let (middle, half) = (hill::toward(b.mark - center), half_turn(radius));
        // 달리는 동안에도 도는 쪽은 그대로라 길이 바뀌지 않는다.
        let sign = spin(b, center);
        Self { center, radius, from: middle - sign * half, to: middle + sign * half }
    }

    /// 길의 `part`(0~1)만큼 간 바닥.
    pub fn at(&self, part: f32) -> Vec3 {
        self.center + hill::spot(self.from + (self.to - self.from) * part, self.radius)
    }
}

/// 부채 하나의 공의 수.
pub fn fan(level: u32) -> u32 {
    2 + level
}

/// 부채가 날아갈 쪽을 정하고 기다리는 반 초. 이때는 `facing`이 바뀌지 않는다.
pub fn aimed(b: &Boss) -> bool {
    b.act == act::FAN && b.dazed == 0 && b.ticks < 40 * b.level && (b.ticks + 4) % 40 >= 9
}

/// 무대에서 벌어지는 동작. 몸으로도 하고 겹쳐서도 한다. 끝났으면 `true`. 도둑과 공주도 빌려 쓴다.
pub(crate) fn stage(a: &mut Arena, act: u32, t: u32, level: u32) -> bool {
    if act == act::SEEDS {
        // 사람마다 돌아가며 노린다. 마지막 씨앗이 건초가 된다.
        let (n, count) = (t / 22, level * 2 + 1);
        if t % 22 == 10 && n < count {
            let at = a.stage.land(a.prey[n as usize % a.prey.len()], 1.5);
            a.rock(at, if n + 1 == count { LAST_SEED } else { 0.9 }, 50);
        }
        return t > count * 22 + 60;
    }
    if t == 1 && let Some(center) = a.stage.center {
        // 사람의 반대쪽에서 생겨 탑의 옆으로 지나오게 떠난다.
        let prey = a.nearest(center);
        for n in 0..level {
            let side = if n % 2 == 0 { 1.0 } else { -1.0 };
            let from = center + hill::spot(hill::toward(prey - center) + side * (1.5 + 0.5 * (n / 2) as f32), hill::CORE - 4.0);
            a.twister(from, (prey - from).with_y(0.0).normalize_or(Vec3::X) * WHIRL_SPEED, WHIRL_WAIT, 480);
        }
    } else if t == 1 {
        // 사람에게서 먼 끝에 생겨 사람 쪽으로 떠난다.
        let gap = |x: f32| a.nearest(Vec3::X * x).distance(Vec3::X * x);
        let (from, dir) = if gap(a.west) > gap(a.east) { (a.west, 1.0) } else { (a.east, -1.0) };
        for n in 0..level {
            let side = if n % 2 == 0 { 1.0 } else { -1.0 };
            a.twister(Vec3::new(from + dir * (3.0 + 3.0 * n as f32), 0.0, side * -3.0), Vec3::new(dir * 3.2, 0.0, side * 2.0), WHIRL_WAIT, 480);
        }
    }
    t > 110
}

/// 팔랑이 비틀거리는 동안에도 이어지는 것. 떨어진 건초를 남기고, 회오리를 곧게 보내다 땅의 끝에서 돌려세운다.
pub(crate) fn linger(a: &mut Arena) {
    a.land(PropKind::Bale, 2, 720);
    let (west, east) = (a.west + 1.5, a.east - 1.5);
    let stage = a.stage;
    for h in a.hazards.iter_mut().filter(|h| h.kind == HazardKind::Twister && h.ticks >= h.wait) {
        if stage.center.is_some() {
            let back = (stage.land(h.pos, 2.0) - h.pos).with_y(0.0).normalize_or_zero();
            h.way -= back * (h.way.dot(back) * 2.0).min(0.0);
            // 젖으면 무거워 느리게 간다.
            h.vel = h.way * (0.5 + 0.5 * h.reach);
            continue;
        }
        if h.pos.x < west && h.way.x < 0.0 || h.pos.x > east && h.way.x > 0.0 {
            h.way.x = -h.way.x;
        }
        if h.pos.z * h.way.z.signum() > 5.0 {
            h.way.z = -h.way.z;
        }
        h.vel = h.way;
    }
}

pub(crate) fn pinwheel(a: &mut Arena, x: f32) {
    a.prop(PropKind::Pinwheel, Vec3::new(x, 1.3, -4.5), 1.1, PINWHEEL_HP, u32::MAX);
}

/// 물건을 건드렸을 때. 건드린 사람이 다치면 `true`.
pub(crate) fn touch(b: &mut Boss, a: &mut Arena, n: usize, how: Touch, who: usize) -> bool {
    let p = &mut a.props[n];
    let shot = match how {
        Touch::Bubble(damage, _) => {
            p.hp -= damage;
            true
        }
        Touch::Roll | Touch::Dash | Touch::Pound | Touch::Hook => false,
        Touch::Stomp | Touch::Bump => return false,
    };
    if shot && p.hp > 0.0 {
        return false;
    }
    if p.kind == PropKind::Bale {
        // 고양이가 가장 세게 굴린다.
        p.flung = Some(if shot { 30.0 } else if who == 0 { 70.0 } else { 50.0 });
        p.life = p.ticks + 180;
        return false;
    }
    p.hp = PINWHEEL_HP;
    if p.down == 0 {
        p.down = if a.solo { SOLO_PINWHEEL_DOWN } else { PINWHEEL_DOWN };
    }
    a.unlock(b, 240);
    false
}

/// 자동 입력이 싸우며 풀 장치. 갈 자리와, 그쪽으로 쏘기만 하면 되는지.
pub(crate) fn aid(w: &World, i: usize, boss: &Boss) -> Option<(Vec3, bool)> {
    let p = w.players[i].as_ref()?;
    if let Some(lane) = lane(boss) {
        let out = (p.pos - lane.center).with_y(0.0);
        let off = out.length() - lane.radius;
        if off.abs() < LANE_HALF + 0.7 {
            // 달려올 길에서 비켜선다. 땅의 끝에 가까우면 안쪽으로, 탑에 가까우면 바깥으로 나온다.
            let side = if lane.radius < 9.0 { 1.0 } else if lane.radius > 11.0 { -1.0 } else { off };
            return Some((p.pos + out.normalize_or(Vec3::X) * 3f32.copysign(side), false));
        }
    }
    let floor = w.level.floor.as_ref()?;
    let mut wheels = floor.props.iter().filter(|p| p.kind == PropKind::Pinwheel);
    // 둘이면 1P가 서쪽, 2P가 동쪽을 맡는다.
    let mine = if w.solo() { wheels.find(|p| p.down == 0) } else { wheels.nth(i).filter(|p| p.down == 0) };
    mine.map(|p| (p.pos, true))
}

/// 바닥에 보이는 길.
pub fn lane(b: &Boss) -> Option<Lane> {
    let since = b.ticks.saturating_sub(1) % SWEEP;
    (b.kind == Place::Garden && b.act == act::SWOOP && b.dazed == 0 && LANE.contains(&since)).then(|| Lane::of(b))
}

/// 길에서 이미 지나간 만큼(0~1).
pub fn rushed(b: &Boss) -> f32 {
    (b.ticks.saturating_sub(1) % SWEEP).saturating_sub(RUSH) as f32 / (SWEEP - RUSH) as f32
}

/// 정원을 끝까지 푸는 자동 입력.
pub(crate) fn bot(w: &World, i: usize) -> Input {
    let (Some(p), Some(floor)) = (&w.players[i], &w.level.floor) else { return Input::default() };
    let bot = Bot::new(w, i, p);
    if floor.room(p.pos) == 0 {
        return grounds::bot(&bot);
    }
    // 풍차를 돌아 동쪽 끝의 문으로 간다.
    bot.walk(floor.stage.circle(p.pos, Vec3::new(hill::exit(SPANS[1][0]) + 1.0, 0.0, bot.lane), 3.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boss::Prop;
    use glam::Vec2;
    use crate::castle::Floor;
    use crate::level::{Block, Look, SwitchKind};
    use crate::rpg::{BOULDER, Element, FAN, FLAME, GUST, HOPPER, Loot, STAR, Skill, Ware};
    use crate::boss::{Hazard, Layer};
    use crate::solo::Route;
    use crate::spell::Spell;
    use crate::story::{Scene, Speaker};

    /// 무대의 서쪽 끝.
    const STAGE: f32 = SPANS[1][0];

    fn garden(players: usize) -> World {
        let mut w = World::new(level());
        (0..players).for_each(|i| w.join(i));
        wait(&mut w, 10);
        w
    }

    fn wait(w: &mut World, ticks: u32) {
        (0..ticks).for_each(|_| w.step([Input::default(); 2]));
    }

    fn state(w: &World) -> &Floor {
        w.level.floor.as_ref().unwrap()
    }

    fn put(w: &mut World, i: usize, x: f32, y: f32, z: f32) {
        w.players[i].as_mut().unwrap().pos = Vec3::new(x, y, z);
        wait(w, 5);
    }

    fn places(w: &World) -> Vec<Vec3> {
        w.players.iter().flatten().map(|p| p.pos).collect()
    }

    /// 땅의 이름난 뜰. 진행을 보이는 데에만 쓴다.
    fn court(p: Vec3) -> usize {
        let ([west, east], mid) = grounds::WALLS;
        let row = usize::from(p.x > west) + usize::from(p.x > east);
        if p.x > grounds::WIDE { 6 } else { row * 2 + usize::from(p.z < mid) }
    }

    /// 진행을 재는 시험. 뜰마다 걸린 시간을 보여 준다. 여섯 뜰을 모두 지나 무대까지 간다.
    #[test]
    fn walks_through_every_court() {
        for players in [&[0][..], &[1], &[0, 1]] {
            let mut w = World::new(level());
            players.iter().for_each(|&i| w.join(i));
            let mut spent = [0; 7];
            while w.finished.is_none() {
                assert!(w.tick < 60 * 900, "{players:?} {:?} {:?}", w.room(), places(&w));
                w.step([w.bot(0), w.bot(1)]);
                spent[court(places(&w)[0])] += 1;
            }
            assert!(spent.iter().all(|&t| t > 60), "{spent:?}");
            println!("{players:?}: 뜰마다 {:?}초, 떨어짐 {}, 기절 {}, 레벨 {}", spent.map(|t| t / 60), w.falls, w.faints, w.party.level);
        }
    }

    #[test]
    fn garden_can_be_finished_alone_and_together() {
        for (players, story) in [(1, false), (2, false), (1, true), (2, true)] {
            let mut w = garden(players);
            w.story = story;
            while w.finished.is_none() && w.tick < 60 * 900 {
                w.step([w.bot(0), w.bot(1)]);
            }
            assert!(w.finished.is_some(), "{players}인: {:?}", places(&w));
            assert!(w.falls == 0 && w.faints < 3, "{}", w.faints);
            assert!(w.party.cleared.contains(&Place::Garden));
            println!("{players}인 {:.1}초 {:?}", w.finished.unwrap() as f32 / 60.0, w.told);
            for scene in [Scene::Start, Scene::Earth, Scene::Key, Scene::Boss(Place::Garden), Scene::Won(Place::Garden)] {
                assert_eq!(w.told.contains(&scene), story, "{players}인 {scene:?}");
            }
        }
    }

    /// 처음부터 무대의 문을 지날 때까지 한 걸음씩. `each`는 틱마다 불린다.
    fn play(mut w: World, about: &str, mut each: impl FnMut(&mut World)) -> World {
        while w.room() == Some(0) {
            assert!(w.tick < 60 * 600, "{about} {:?}", places(&w));
            each(&mut w);
            w.step([w.bot(0), w.bot(1)]);
        }
        w
    }

    /// 혼자 하던 사람 곁에 들어오거나, 둘이 하다가 한쪽이 나가도 끝까지 간다.
    #[test]
    fn friends_may_come_and_go() {
        for (who, i) in [(&[0][..], 1), (&[1], 0), (&[0, 1], 0), (&[0, 1], 1)] {
            for at in (600..9000).step_by(1400) {
                let mut w = World::new(level());
                who.iter().for_each(|&i| w.join(i));
                play(w, &format!("{who:?} {i} {at}"), |w| if w.tick == at {
                    if w.players[i].is_some() { w.leave(i) } else { w.join(i) }
                });
            }
        }
    }

    /// 어느 때에 저장하고 그만두어도, 되살린 곳에서 끝까지 간다. 연 문과 궤와 쓰러뜨린 적은 그대로다.
    #[test]
    fn a_saved_garden_goes_on_from_anywhere() {
        for at in (900..12000).step_by(1100) {
            let mut w = garden(1);
            while w.tick < at && w.room() == Some(0) {
                w.step([w.bot(0), Input::default()]);
            }
            let mut again = World::new(Level::of(Place::Garden));
            w.level.floor_mut().stamp = again.level.floor_mut().stamp;
            assert!(again.restore(&w.save()));
            let on = |w: &World| w.level.switches.iter().map(|s| s.on_until == u32::MAX).collect::<Vec<_>>();
            assert_eq!(on(&w), on(&again), "{at}");
            assert_eq!(w.keys(), again.keys(), "{at}");
            assert!(w.level.enemies.iter().zip(&again.level.enemies).all(|(a, b)| a.alive == b.alive), "{at}");
            again.join(0);
            play(again, &format!("{at}틱에 저장"), |_| ());
        }
    }

    /// 모든 능력과 장화가 있어도 열쇠나 종이나 무리 없이는 닫힌 문 너머로 가지 못하고, 원소 없이는 봉인된 벽감에 들지 못한다.
    #[test]
    fn no_skill_slips_past_a_lock() {
        let all = [Skill::Wind, Skill::Water, Skill::Earth, Skill::Fire, Skill::WallKick, Skill::DoubleJump, Skill::Beast, Skill::Hook, Skill::Dash, Skill::Pound];
        let niche = |n: usize| move |p: Vec3| { let (x, z, _) = grounds::NOOKS[n]; (x + 0.6..x + 7.0).contains(&p.x) && p.y < 3.0 && (z..z + 3.0).contains(&p.z) };
        // 모르는 능력, 떠나는 자리, 나가려는 쪽, 닿으면 안 되는 곳
        let east = |x: f32| move |p: Vec3| p.x > x + 1.6;
        let north = |z: f32| move |p: Vec3| p.z < z - 1.6;
        type Shut = Box<dyn Fn(Vec3) -> bool>;
        let cases: Vec<(Option<Skill>, Vec3, Vec3, Shut)> = vec![
            (None, Vec3::new(53.0, 0.5, 30.0), Vec3::X, Box::new(east(57.0))),
            (None, Vec3::new(53.0, 0.5, -27.0), Vec3::X, Box::new(east(57.0))),
            (None, Vec3::new(109.0, 0.5, -27.0), Vec3::X, Box::new(east(113.0))),
            (None, Vec3::new(141.0, 0.5, 7.0), Vec3::NEG_Z, Box::new(north(3.0))),
            (Some(Skill::Wind), Vec3::new(17.8, 0.5, 10.5), Vec3::NEG_Z, Box::new(niche(0))),
            (Some(Skill::Fire), Vec3::new(85.8, 0.5, -49.5), Vec3::NEG_Z, Box::new(niche(2))),
        ];
        for (unknown, at, way_out, secret) in cases {
            for (i, seed) in (0..2).flat_map(|i| (0..8u32).map(move |s| (i, s))) {
                let mut w = World::new(level());
                w.level.enemies.clear();
                all.into_iter().filter(|s| Some(*s) != unknown).for_each(|s| w.party.learn(s));
                w.party.wares.push(Ware::Boots);
                w.join(i);
                put(&mut w, i, at.x, at.y, at.z);
                let mut dice = seed * 7919 + i as u32 * 31 + 1;
                let mut roll = |n: u32| { dice ^= dice << 13; dice ^= dice >> 17; dice ^= dice << 5; dice % n };
                let mut input = Input::default();
                for t in 0..60 * 30 {
                    if t % 12 == 0 {
                        let p = w.players[i].as_ref().unwrap();
                        let home = (at - p.pos).with_y(0.0).clamp_length_max(1.0);
                        // 문 앞을 맴돌며 아무것이나 누른다.
                        let way = if roll(2) == 0 { home + way_out } else { Quat::from_rotation_y(roll(12) as f32 * 0.52) * Vec3::X };
                        let stick = Vec2::new(way.dot(w.cameras[i].right()), way.dot(w.cameras[i].heading)).clamp_length_max(1.0);
                        let pick = [Element::Wind, Element::Water, Element::Earth, Element::Fire][roll(4) as usize];
                        input = Input { stick, jump: roll(3) > 0, dash: roll(4) == 0, special: roll(3) == 0, roll: roll(9) == 0, spell: roll(4) == 0, other: roll(4) == 0, attack: roll(5) == 0, pick: Some(pick), ..Default::default() };
                    }
                    let mut inputs = [Input::default(); 2];
                    inputs[i] = input;
                    w.step(inputs);
                    if w.place() != Place::Garden {
                        break;
                    }
                    let now = w.players[i].as_ref().unwrap().pos;
                    // 멀리 떠내려가 다른 뜰을 걷는 것은 이 문을 지난 것이 아니다.
                    assert!(now.distance(at) > 14.0 || !secret(now), "{unknown:?} {at} {i} {seed} {t} {now}");
                }
            }
        }
    }

    /// 적과 궤와 열쇠와 이정표는 벽에 묻히지 않고, 걸을 수 있는 바닥에 놓인다.
    #[test]
    fn everything_stands_on_open_ground() {
        let l = level();
        let floor = l.floor.as_ref().unwrap();
        let foes = l.enemies.iter().map(|e| (e.home, 0.6 * e.kind.bulk() - 0.05));
        let things = l.switches.iter().map(|s| (s.pos.with_y(s.pos.y.max(1.0)), 0.5)).chain(floor.coins.iter().map(|&c| (c + Vec3::Y * 0.3, 0.95))).chain(floor.camps.iter().map(|&c| (c + Vec3::Y, 0.8)));
        for (at, wide) in foes.chain(things).filter(|t| t.0.x < grounds::WIDE) {
            let hit = l.blocks.iter().find(|b| b.look != Look::Floor && b.overlap(at, wide).is_some());
            assert!(hit.is_none(), "{at} {hit:?}");
            assert!(l.ground_below(at).is_some_and(|g| g.dist < 3.5), "{at}");
        }
    }

    /// 궤는 지키는 무리가 쓰러져야 열리고, 열쇠는 제 문만 연다. 지름길은 건너편에서만 열린다.
    #[test]
    fn keys_come_from_guarded_chests() {
        let mut w = garden(1);
        let chests: Vec<_> = w.level.switches.iter().filter_map(|s| match s.kind { SwitchKind::Chest { loot: Loot::Key, after } => Some((s.pos, after.unwrap())), _ => None }).collect();
        assert_eq!(chests.len(), 3);
        let shut = |w: &World| w.level.gates.iter().filter(|g| g.t == 0.0 && g.closed.x < grounds::WIDE).count();
        assert_eq!(shut(&w), 4);
        w.drain = false;
        for (n, (at, pack)) in chests.into_iter().enumerate() {
            put(&mut w, 0, at.x + 1.0, 0.5, at.z);
            assert_eq!(w.chest(w.players[0].as_ref().unwrap().pos), None, "{at}");
            w.level.enemies.iter_mut().filter(|e| e.pack == Some(pack)).for_each(|e| (e.alive, e.hp) = (false, 0.0));
            put(&mut w, 0, at.x + 1.0, 0.5, at.z);
            let purse = w.keys();
            w.step([Input { special: true, ..Default::default() }, Input::default()]);
            wait(&mut w, 1);
            assert_eq!(w.keys(), purse + 1, "{n} {at}");
        }
        assert!(holds_key(&w) && shut(&w) == 4);
        for (n, way) in [1, 5].into_iter().enumerate() {
            let [x, z] = grounds::WAYS[way];
            put(&mut w, 0, x - 3.0, 0.5, z);
            wait(&mut w, 90);
            assert!(shut(&w) == 3 - n && w.keys() == [2, 0][n], "{way} {} {}", shut(&w), w.keys());
        }
    }

    /// 앞뜰의 모리는 씨앗 셋을 부탁하고, 모두 찾아 주면 덜 다치는 외투를 한 번 준다.
    #[test]
    fn the_gardener_pays_for_three_seeds() {
        let mut w = garden(1);
        w.level.enemies.clear();
        w.story = true;
        let folk = state(&w).folks.iter().find(|f| f.who == Speaker::Keeper).unwrap().pos;
        let ask = |w: &mut World| {
            put(w, 0, folk.x + 1.2, 0.5, folk.z);
            w.talk = None;
            w.step([Input { special: true, ..Default::default() }, Input::default()]);
            let scene = w.talk.take().map(|t| t.scene);
            wait(w, 2);
            scene
        };
        w.told = vec![Scene::Start];
        assert!(w.has_news(Speaker::Keeper) && w.seeds().is_none());
        assert_eq!(ask(&mut w), Some(Scene::Quest(0)));
        assert_eq!((ask(&mut w), w.seeds()), (Some(Scene::Quest(1)), Some([0, 3])));
        for at in w.level.switches.iter().filter(|s| s.kind == SwitchKind::Seed).map(|s| s.pos).collect::<Vec<_>>() {
            assert!(!w.party.has(Ware::Cloak) && !w.has_news(Speaker::Keeper));
            put(&mut w, 0, at.x, at.y, at.z);
        }
        assert!(w.has_news(Speaker::Keeper) && w.seeds() == Some([3, 3]));
        assert_eq!(ask(&mut w), Some(Scene::Quest(2)));
        assert!(w.party.has(Ware::Cloak) && w.seeds().is_none() && !w.has_news(Speaker::Keeper));
        let purse = w.party.purse;
        assert_eq!((ask(&mut w), w.party.purse), (Some(Scene::Quest(3)), purse));
        // 외투를 입으면 덜 다친다.
        let harm = |cloak: bool| {
            let mut w = garden(1);
            w.party.wares.extend(cloak.then_some(Ware::Cloak));
            w.drain = false;
            let hp = w.heroes[0].hp;
            w.hurt(0, Vec3::ZERO);
            hp - w.heroes[0].hp
        };
        assert!(harm(true) < harm(false) && harm(true) > 0.0);
    }

    fn hero(w: &World, i: usize) -> Bot<'_> {
        Bot::new(w, i, w.players[i].as_ref().unwrap())
    }

    /// 봉인된 벽감 `n`을 스킬로 열고 들어가 궤를 연다.
    fn raid(w: &World, i: usize, t: u32, n: usize) -> Input {
        let (bot, (x, z, look)) = (hero(w, i), grounds::NOOKS[n]);
        let near = Vec3::new(x + 3.8, 0.0, z + 7.5);
        if bot.p.pos.distance(near) > 7.0 {
            return grounds::roam(&bot, near).unwrap_or_default();
        }
        let shut = w.level.blocks.iter().any(|b| b.look == look && b.half.y > 0.0);
        if shut {
            let stand = |far: f32| Vec3::new(x + 3.8, 0.0, z + 4.2 + far);
            return match look {
                Look::Sealed(Element::Wind) => bot.stance(stand(2.0), Vec3::NEG_Z, Spell::Gust),
                Look::Sealed(_) => bot.stance(stand(4.0), Vec3::NEG_Z, Spell::Ember),
                // 기름을 붓고 불을 붙인다.
                _ => bot.stance(stand(4.0), Vec3::NEG_Z, if t % 160 < 80 { Spell::Oil } else { Spell::Ember }),
            };
        }
        let at = Vec3::new(x + 3.8, 0.0, z + 1.4);
        if w.chest(bot.p.pos).is_some() { Input { special: !bot.p.held.special, ..Default::default() } } else { bot.walk(at) }
    }

    /// 걸어서 닿는 것 가운데 남은 것을 가까운 차례로 줍는다. 무리가 남은 궤와 상점은 뒤로 미룬다.
    fn sweep(w: &World, i: usize, _: u32) -> Input {
        let bot = hero(w, i);
        if let Some(input) = crate::foes::duel(&bot) {
            return input;
        }
        if w.chest(bot.p.pos).is_some() {
            return Input { special: !bot.p.held.special, ..Default::default() };
        }
        let floor = state(w);
        let nook = |p: Vec3| grounds::NOOKS.iter().any(|&(x, z, _)| (x..x + 7.6).contains(&p.x) && (z..z + 4.2).contains(&p.z));
        let guards = |g: Option<usize>| w.level.enemies.iter().filter(move |e| e.alive && g.is_some() && e.pack == g).map(|e| e.pos);
        let chests = w.level.switches.iter().filter(|s| s.on_until == 0).flat_map(|s| match s.kind {
            SwitchKind::Chest { after, .. } => guards(after).next().or(Some(s.pos)),
            SwitchKind::Seed => Some(s.pos),
            _ => None,
        });
        let things = floor.coins.iter().copied().chain(chests).filter(|&p| p.x < grounds::WIDE && !nook(p));
        let next = things.min_by(|a, b| a.distance(bot.p.pos).total_cmp(&b.distance(bot.p.pos)));
        next.and_then(|at| grounds::roam(&bot, at)).unwrap_or_default()
    }

    /// 한 사람이 정원의 모든 것을 얻는다. 완주하며 지나친 것은 그 둘레에서 짧게 다녀온다.
    #[test]
    fn one_player_unlocks_everything() {
        use grounds::*;
        const OPEN: &[usize] = &[FRONT, GARTH_PACK, ABBOT, THORN, MILLER, GATE, LOCKS[0], LOCKS[1]];
        let on = |name, from, lit, play, ticks| Route { name, from, needs: &[], wand: None, lit, play, ticks };
        fn camp(w: &World, i: usize, n: usize) -> Input {
            roam(&hero(w, i), state(w).camps[n]).unwrap_or_default()
        }
        let start = level().floor.unwrap().camps[0] + Vec3::new(1.4, 0.0, 1.0);
        let routes = [
            on("숨은 문", start, &[], |w, i, _| {
                let (bot, door) = (hero(w, i), state(w).doors[1].pos);
                let stand = door + Vec3::Z * 3.0;
                if bot.p.pos.distance(stand) > 1.5 { roam(&bot, stand).unwrap_or_default() } else { Input { attack: w.tick % 20 == 5, ..bot.walk(door + Vec3::Z * 2.0) } }
            }, 900),
            on("바람의 벽감", start, OPEN, |w, i, t| raid(w, i, t, 0), 1200),
            on("금 간 벽감", start, OPEN, |w, i, t| raid(w, i, t, 1), 2400),
            on("불의 벽감", start, OPEN, |w, i, t| raid(w, i, t, 2), 2400),
            on("첫 이정표", start, &[], |w, i, t| if t < 120 { hero(w, i).walk(Vec3::new(14.0, 0.0, 31.0)) } else { camp(w, i, 0) }, 400),
            on("회랑의 이정표", start, &[], |w, i, _| camp(w, i, 1), 900),
            on("과수원의 이정표", start, OPEN, |w, i, _| camp(w, i, 2), 1200),
            on("폐허의 이정표", start, OPEN, |w, i, _| camp(w, i, 3), 1800),
            on("풍차 뜰의 이정표", start, OPEN, |w, i, _| camp(w, i, 4), 1800),
            on("성문 뜰의 이정표", start, OPEN, |w, i, _| camp(w, i, 5), 2400),
            on("계단의 이정표", start, OPEN, |w, i, _| camp(w, i, 6), 2400),
            on("뜰의 나머지", start, OPEN, sweep, 60 * 420),
        ];
        crate::solo::everything(Place::Garden, 0, &routes);
    }

    /// 길을 이끄는 빛은 완주하는 내내 발 앞에서 다음 할 일까지 끊기지 않고 이어진다.
    #[test]
    fn the_guiding_light_always_leads_on() {
        let mut lost = 0;
        play(garden(1), "빛", |w| if w.tick % 60 == 0 {
            let (from, to) = (w.players[0].as_ref().unwrap().pos, grounds::goal(w));
            let end = grounds::trail(w, from, 400).last().copied().unwrap_or(from);
            // 벽에 붙은 적에게는 그 곁까지만 이어지고, 연 문이 다 내려갈 때까지는 잠깐 끊긴다.
            lost = if (end - to).with_y(0.0).length() < 4.5 { 0 } else { lost + 1 };
            assert!(lost < 3, "{from} {to} {end}");
        });
    }

    /// 앞뜰의 적은 울타리를 뚫고 쫓아오지 않는다.
    #[test]
    fn chasers_stay_out_of_hedges() {
        let mut w = garden(1);
        for t in 0..600 {
            let at = Vec3::new(40.0, crate::RADIUS, 17.0 + 26.0 * f32::from(t > 300));
            let p = w.players[0].as_mut().unwrap();
            (p.pos, p.vel, p.invulnerable) = (at, Vec3::ZERO, 60);
            w.step([Input::default(); 2]);
            for e in w.level.enemies.iter().filter(|e| e.alive && e.kind == crate::level::EnemyKind::Chaser) {
                assert!(!w.level.blocks.iter().any(|b| b.push_out(e.pos, 0.05).is_some()), "{t} {}", e.pos);
            }
        }
    }

    /// 떨어지지 않고 `way`의 자리를 차례로 밟는다.
    fn walk_way(w: &mut World, i: usize, way: &[[f32; 3]]) {
        let mut step = 0;
        let falls = w.falls;
        for t in 0..60 * 40 {
            let p = w.players[i].as_ref().unwrap();
            let bot = Bot::new(w, i, p);
            let [x, y, z] = way[step];
            if (p.pos - Vec3::new(x, p.pos.y, z)).length() < 1.0 && p.ground.is_some() {
                step += 1;
                if step == way.len() {
                    return;
                }
            }
            assert!(t < 60 * 40 - 1 && w.falls == falls, "{i} {:?} {}", way[step], p.pos);
            let mut inputs = [Input::default(); 2];
            inputs[i] = bot.go(x, y, z);
            w.step(inputs);
        }
    }

    /// 가라앉은 물터는 처음부터 어느 쪽으로든 걸어 내려가고 나오며, 마른 분수에는 뛰어오른다.
    #[test]
    fn basin_never_holds_anyone() {
        let (at, [rim, flat], deep) = grounds::BASIN;
        let spot = |n: usize, r: f32, y: f32| {
            let a = n as f32 * std::f32::consts::TAU / 12.0;
            [at.x + r * a.cos(), y, at.z + r * a.sin()]
        };
        for i in 0..2 {
            let mut w = garden(0);
            w.level.enemies.clear();
            w.join(i);
            let from = spot(0, rim + 1.0, 0.5);
            put(&mut w, i, from[0], from[1], from[2]);
            let way: Vec<_> = (0..12).flat_map(|n| [spot(n, rim + 1.0, 0.0), spot(n, flat - 1.0, -deep), spot(n + 1, flat - 1.0, -deep), spot(n + 1, rim + 1.0, 0.0)]).collect();
            walk_way(&mut w, i, &way);
            walk_way(&mut w, i, &[spot(0, flat - 1.0, -deep), [at.x, 1.0, at.z]]);
        }
    }

    /// 1P의 화면에서 `way`로 가게 기울인 스틱.
    fn toward(w: &World, way: Vec3) -> Vec2 {
        Vec2::new(way.dot(w.cameras[0].right()), way.dot(w.cameras[0].heading))
    }

    #[test]
    fn shots_reveal_what_is_hidden() {
        let mut w = garden(1);
        w.level.enemies.clear();
        for x in [31.0, 34.0, 37.0] {
            w.level.blocks.push(Block { center: Vec3::new(x, 0.6, 9.0), half: Vec3::splat(0.6), rot: Quat::IDENTITY, look: Look::Ghost });
        }
        let count = |w: &World, look: Look| w.level.blocks.iter().filter(|b| b.look == look && b.center.x < grounds::WIDE).count();
        // 드러나기 전의 발판은 그대로 지나간다.
        assert!(w.level.blocks.iter().filter(|b| b.look == Look::Ghost).all(|b| b.push_out(b.center, 0.5).is_none()));
        put(&mut w, 0, 26.0, 0.5, 9.0);
        w.players[0].as_mut().unwrap().facing = Vec3::X;
        w.step([Input { attack: true, ..Default::default() }, Input::default()]);
        wait(&mut w, 30);
        assert_eq!((count(&w, Look::Ghost), count(&w, Look::Found)), (2, 1));
    }

    #[test]
    fn found_weapons_are_equipped_and_shared() {
        let mut w = garden(2);
        w.level.enemies.clear();
        w.party.own(FAN);
        let at = w.level.switches.iter().find(|s| matches!(s.kind, SwitchKind::Chest { loot: Loot::Weapon(STAR), .. })).unwrap().pos;
        put(&mut w, 0, at.x, 0.5, at.z + 1.0);
        w.step([Input { special: true, ..Default::default() }, Input::default()]);
        assert_eq!(w.heroes[0].weapon, STAR);
        // 무기는 함께 쓰므로 상대가 구한 것으로도 바꿀 수 있다.
        wait(&mut w, 1);
        for weapon in [0, FAN] {
            w.step([Input { swap: true, ..Default::default() }, Input::default()]);
            assert_eq!(w.heroes[0].weapon, weapon);
            wait(&mut w, 1);
        }
    }

    #[test]
    fn first_earth_explains_the_clothes_once() {
        let mut w = World::new(level());
        w.level.enemies.clear();
        w.story = true;
        w.join(0);
        let at = state(&w).finds.iter().find(|f| f.1 == BOULDER).unwrap().0;
        put(&mut w, 0, at.x, at.y, at.z);
        assert_eq!((w.heroes[0].weapon, w.talk.take().map(|t| t.scene)), (BOULDER, Some(Scene::Earth)));
        wait(&mut w, 1);
        assert_eq!(w.talk.take().map(|t| t.scene), Some(Scene::Start));
        wait(&mut w, 5);
        assert!(w.talk.is_none());
    }

    #[test]
    fn hopper_does_not_pass_through_walls() {
        for gap in 0..15 {
            let mut w = garden(1);
            w.level.enemies.clear();
            put(&mut w, 0, 54.9 - gap as f32 * 0.1, 0.5, 50.0);
            w.heroes[0].weapon = HOPPER;
            w.players[0].as_mut().unwrap().facing = Vec3::X;
            w.step([Input { attack: true, ..Default::default() }, Input::default()]);
            assert_eq!(w.shots.len(), 1);
            while let Some(shot) = w.shots.first() {
                assert!(shot.pos.x < 56.0, "{gap}");
                wait(&mut w, 1);
            }
        }
    }

    /// 뒤늦게 온 친구도 첫 이야기를 듣고, 열쇠 이야기는 반쪽 둘을 모두 얻었을 때 나온다.
    #[test]
    fn late_friend_still_gets_the_scenes() {
        let mut w = World::new(level());
        w.story = true;
        w.join(0);
        wait(&mut w, 5);
        w.join(1);
        let mut lines = 1;
        while w.talk.as_mut().is_some_and(|t| t.advance()) {
            lines += 1;
        }
        w.talk = None;
        assert_eq!(lines, 18);
        wait(&mut w, 60);
        assert!(w.talk.is_none() && !holds_key(&w));
        let halves: Vec<_> = (0..w.level.switches.len()).filter(|&s| w.level.switches[s].group == HALVES).collect();
        assert_eq!(halves.len(), 2);
        for (n, &s) in halves.iter().enumerate() {
            w.level.switches[s].on_until = u32::MAX;
            wait(&mut w, 2);
            assert_eq!(w.talk.as_ref().map(|t| t.scene), (n + 1 == halves.len()).then_some(Scene::Key));
        }
        assert!(holds_key(&w));
    }

    /// 벽감의 막은 제 원소의 방울로만 걷힌다.
    #[test]
    fn sealed_nooks_need_the_right_wind() {
        for (n, right, wrong) in [(0, GUST, FLAME), (2, FLAME, GUST)] {
            let mut w = garden(1);
            w.level.enemies.clear();
            let (x, z, look) = grounds::NOOKS[n];
            put(&mut w, 0, x + 3.8, 0.5, z + 7.0);
            for (weapon, opens) in [(wrong, false), (right, true)] {
                w.heroes[0].weapon = weapon;
                for t in 0..240 {
                    let stick = toward(&w, Vec3::new(if t % 80 < 40 { 0.4 } else { -0.4 }, 0.0, -1.0));
                    w.step([Input { stick, attack: t % 20 == 0, ..Default::default() }, Input::default()]);
                }
                assert_eq!(!w.level.blocks.iter().any(|b| b.look == look && b.half.y > 0.0), opens, "대롱 {weapon}, 벽감 {n}");
            }
        }
    }

    fn palang(w: &mut World) -> &mut Boss {
        w.level.floor_mut().boss.as_mut().unwrap()
    }

    /// 다섯 번째 단계에서 `act`를 막 시작한 싸움.
    fn duel(who: &[usize], act: u32) -> World {
        let mut w = crate::boss::tests::arena(Place::Garden, 0, who);
        // 깨어나는 자리까지 언덕으로 들어선다.
        let c = hill::center(palang(&mut w));
        who.iter().for_each(|&i| place(&mut w, i, c + hill::spot(3.6 + i as f32 * 0.3, 18.0)));
        wait(&mut w, 1);
        let b = palang(&mut w);
        (b.phase, b.hp, b.shield) = (4, b.max * 0.54, 0);
        b.act(act);
        w
    }

    fn kinds(w: &World, kind: PropKind) -> Vec<&Prop> {
        state(w).props.iter().filter(|p| p.kind == kind).collect()
    }

    /// `at`의 서쪽에서 달려와 구른다.
    fn roll(w: &mut World, i: usize, at: Vec3) {
        let p = w.players[i].as_mut().unwrap();
        (p.pos, p.vel) = (Vec3::new(at.x - 3.0, 0.5, at.z), Vec3::X * 11.0);
        let mut inputs = [Input::default(); 2];
        inputs[i].roll = true;
        (0..25).for_each(|_| w.step(inputs));
    }

    #[test]
    fn last_seed_becomes_a_bale() {
        // 떨어지는 사이에 팔랑이 비틀거려도 남는다.
        let left = [80, 0].map(|dazed| {
            let mut w = duel(&[0], act::SEEDS);
            wait(&mut w, 100);
            assert!(kinds(&w, PropKind::Bale).is_empty());
            palang(&mut w).dazed = dazed;
            wait(&mut w, 110);
            let bales = kinds(&w, PropKind::Bale);
            assert!(bales.len() == 1 && bales[0].pos.y == BALE, "{dazed} {bales:?}");
            w
        });
        let [_, mut w] = left;
        // 그대로 두면 사라진다.
        palang(&mut w).ticks = 0;
        for _ in 0..730 {
            palang(&mut w).act(act::DRIFT);
            wait(&mut w, 1);
        }
        assert!(kinds(&w, PropKind::Bale).is_empty());
    }

    #[test]
    fn anyone_can_send_a_bale_back() {
        let at = Vec3::new(STAGE + 9.0, BALE, 4.0);
        let hurt = |i: usize, shots: u32| {
            let mut w = duel(&[i], act::DRIFT);
            palang(&mut w).ticks = 2;
            w.level.floor_mut().props.clear();
            let (props, hazards) = (&mut vec![], &mut vec![]);
            Arena { prey: vec![], hazards, props, solo: true, push: Vec3::ZERO, west: STAGE, east: STAGE + 25.0, stage: &crate::arena::Stage::strip(STAGE, STAGE + 25.0) }.prop(PropKind::Bale, at, BALE, BALE_HP, 720);
            w.level.floor_mut().props.append(props);
            let hp = palang(&mut w).hp;
            if shots == 0 {
                roll(&mut w, i, at);
            }
            (0..shots).for_each(|_| assert!(w.shoot_prop(at, 0.3, 10.0, None, i)));
            (0..60).for_each(|_| {
                palang(&mut w).ticks = 2;
                wait(&mut w, 1);
            });
            hp - palang(&mut w).hp
        };
        let [cat, bird, bubbles, few] = [hurt(0, 0), hurt(1, 0), hurt(0, 4), hurt(0, 3)];
        assert!(cat > bird && bird > bubbles && bubbles > 0.0 && few == 0.0, "{cat} {bird} {bubbles} {few}");
    }

    /// 양쪽 바람개비가 지키는 싸움. 원소 도둑이 이 장치를 훔쳐 쓴다.
    fn guarded(who: &[usize]) -> World {
        let mut w = duel(who, act::DRIFT);
        let (props, hazards) = (&mut vec![], &mut vec![]);
        let mut a = Arena { prey: vec![], hazards, props, solo: true, push: Vec3::ZERO, west: 1489.0, east: 1514.0, stage: &crate::arena::Stage::strip(1489.0, 1514.0) };
        [STAGE + 14.0, STAGE + 42.0].into_iter().for_each(|x| pinwheel(&mut a, x));
        w.level.floor_mut().props.append(props);
        palang(&mut w).guard = true;
        w
    }

    /// 바람개비 둘을 `gap`틱 사이로 멈추면 지키는 힘이 풀리는지.
    fn breaks(who: &[usize], gap: u32) -> bool {
        let mut w = guarded(who);
        let at = [0, 1].map(|n| kinds(&w, PropKind::Pinwheel)[n].pos);
        roll(&mut w, who[0], at[0]);
        assert_eq!((kinds(&w, PropKind::Pinwheel)[0].down > 0, palang(&mut w).guard), (true, true));
        for _ in 0..gap {
            palang(&mut w).act(act::DRIFT);
            wait(&mut w, 1);
        }
        (0..3).for_each(|_| assert!(w.shoot_prop(at[1], 0.3, 10.0, None, *who.last().unwrap())));
        let b = palang(&mut w);
        let broke = !b.guard && b.dazed > 200;
        wait(&mut w, 1);
        assert_eq!(kinds(&w, PropKind::Pinwheel).is_empty(), broke);
        broke
    }

    #[test]
    fn pinwheels_must_rest_together() {
        for (who, gap, broke) in [(&[0][..], 600, true), (&[1], 600, true), (&[0], 740, false), (&[0, 1], 150, true), (&[0, 1], 220, false)] {
            assert_eq!(breaks(who, gap), broke, "{who:?} {gap}");
        }
    }

    /// 방울만 쏘는 자동 입력도 혼자서든 둘이서든 바람막이를 푼다.
    #[test]
    fn bubbles_alone_break_the_guard() {
        for who in [&[0][..], &[1], &[0, 1]] {
            let mut w = guarded(who);
            let start = w.tick;
            while palang(&mut w).guard {
                w.step([w.bot(0), w.bot(1)]);
                assert!(w.tick - start < 60 * 20, "{who:?}");
            }
        }
    }

    /// 바람은 버티면 막을 수 있고, 가만히 있으면 밀리며, 풍차 뒤에는 닿지 않는다. 어디서도 언덕 밖으로 내던지지 않는다.
    #[test]
    fn gale_pushes_but_can_be_held_and_the_mill_gives_shelter() {
        for phase in [4, 7] {
            for hold in [false, true] {
                let mut w = duel(&[0], act::GALE);
                settle(&mut w, phase);
                let c = hill::center(palang(&mut w));
                place(&mut w, 0, c + hill::spot(1.0, 11.0));
                palang(&mut w).act(act::GALE);
                wait(&mut w, BLOW.start - 1);
                let (from, wind) = (palang(&mut w).pos, palang(&mut w).facing);
                let start = w.players[0].as_ref().unwrap().pos;
                assert!(from.distance(start) > 9.0 && wind.dot(start - from) > 0.0, "{from} {wind}");
                for _ in BLOW {
                    w.players[0].as_mut().unwrap().invulnerable = 1000;
                    let against = if hold { -wind } else { Vec3::ZERO };
                    w.step([Input { stick: toward(&w, against), ..Default::default() }, Input::default()]);
                }
                let p = w.players[0].as_ref().unwrap();
                let moved = (p.pos - start).dot(wind);
                assert!(p.active() && if hold { moved < 0.5 } else { moved > 3.0 }, "{phase} {hold} {moved}");
                // 바람을 맞으며 보스를 겨눌 수 있다.
                assert!(!hold || p.facing.dot(-wind) > 0.9);
                // 탑의 뒤에 서면 밀리지 않는다.
                place(&mut w, 0, c + wind * (hill::TOWER[0] + 2.0));
                (palang(&mut w).act, palang(&mut w).ticks) = (act::GALE, BLOW.start);
                (palang(&mut w).pos, palang(&mut w).facing) = (c - wind * 12.0 + Vec3::Y * 2.0, wind);
                let before = w.players[0].as_ref().unwrap().pos;
                wait(&mut w, 60);
                assert!(w.players[0].as_ref().unwrap().pos.distance(before) < 0.2 && palang(&mut w).act == act::GALE);
            }
        }
    }

    /// 메뉴로 돌아가 불을 먼저 찾았으면, 불을 찾으러 가자는 말은 나오지 않는다.
    #[test]
    fn exit_scene_fits_what_is_already_found() {
        for (cleared, said) in [(vec![Place::Garden], true), (vec![Place::Garden, Place::Clock], false)] {
            let mut w = World::new(level());
            w.story = true;
            w.told = vec![Scene::Start, Scene::Key];
            w.party.cleared = cleared;
            w.join(0);
            let floor = w.level.floor_mut();
            let boss = floor.boss.as_mut().unwrap();
            (boss.awake, boss.hp) = (true, 0.0);
            w.level.floor_mut().signed = true;
            put(&mut w, 0, hill::exit(STAGE) + 1.0, 0.5, 0.0);
            assert!(w.finished.is_some());
            assert_eq!(w.talk.is_some_and(|t| t.scene == Scene::Exit), said);
        }
    }

    #[test]
    fn talking_stops_the_world() {
        let mut w = World::new(level());
        w.story = true;
        w.join(0);
        wait(&mut w, 5);
        let (tick, hp) = (w.tick, w.heroes[0].hp);
        assert!(w.talk.is_some());
        wait(&mut w, 300);
        assert_eq!((w.tick, w.heroes[0].hp), (tick, hp));
        // 대시로 건너뛴 버튼이 대시가 되지는 않는다.
        let dash = Input { dash: true, ..Default::default() };
        w.step([dash, Input::default()]);
        w.step([dash, Input::default()]);
        assert!(w.talk.is_none() && w.players[0].as_ref().unwrap().dash == 0);
    }

    #[test]
    fn ten_phases_follow_the_curve() {
        crate::boss::tests::follows_the_curve(&PHASES, weight, 0);
    }

    /// 새 동작이 먼저 나오고, 나는 동작은 단계가 바뀌는 때에도 잇달아 나오지 않는다.
    #[test]
    fn flights_never_follow_each_other() {
        let flies = |b: &Beat| matches!(b[0].0, act::BOMBER | act::ACE);
        for (n, beats) in PHASES.iter().enumerate() {
            let next = PHASES.get(n + 1).unwrap_or(&PHASES[0]);
            for (i, beat) in beats.iter().enumerate().filter(|(_, b)| flies(b)) {
                assert!(!flies(&beats[(i + 1) % beats.len()]) && !flies(&next[0]), "{}단계 {beat:?}", n + 1);
            }
            assert!(PHASES[..n].iter().all(|before| before[0] != beats[0]), "{}단계", n + 1);
        }
    }

    /// 자동 입력으로 싸우면 단계마다 새 동작부터 보인다. 큰 피해가 겹치면 한 단계가 짧게 지나가기도 하므로 때를 바꿔 여러 번 싸운다.
    #[test]
    fn every_phase_shows_what_is_new() {
        const FIGHTS: u32 = 10;
        let mut shown = [0; 10];
        for delay in 0..FIGHTS {
            let mut w = crate::boss::tests::arena(Place::Garden, 0, &[0]);
            wait(&mut w, delay * 5);
            let mut seen: [Vec<u32>; 10] = Default::default();
            let mut round = 0;
            while palang(&mut w).hp > 0.0 {
                w.step([w.bot(0), Input::default()]);
                let b = w.level.floor.as_ref().unwrap().boss.as_ref().unwrap();
                if b.round != round && b.act != act::DRIFT {
                    seen[b.phase as usize].push(b.act);
                }
                round = b.round;
                assert!(w.tick < 60 * 300);
            }
            for ((beats, seen), shown) in PHASES.iter().zip(&seen).zip(&mut shown) {
                assert!(seen.first().is_none_or(|&act| act == beats[0][0].0), "{delay} {seen:?}");
                *shown += u32::from(!seen.is_empty());
            }
        }
        assert!(shown.iter().all(|&n| n >= FIGHTS * 7 / 10), "{shown:?}");
        println!("단계마다 새 동작을 본 싸움 {shown:?}");
    }

    /// 방울 몇 번이나 되돌려 보낸 건초 하나면 떨어지고, 하던 동작은 끝난다.
    #[test]
    fn a_flying_boss_can_be_shot_down() {
        for bale in [false, true] {
            let mut w = duel(&[0], act::BOMBER);
            palang(&mut w).over = vec![Layer { act: act::TWISTER, level: 1, ticks: 0 }];
            wait(&mut w, 100);
            let b = palang(&mut w);
            let (at, hp) = (b.pos, b.hp);
            assert!(b.grip == GRIP && at.y > 5.0, "{b:?}");
            if bale {
                let mut bale = fallen(at).seed().unwrap();
                bale.flung = Some(30.0);
                w.level.floor_mut().props.push(bale);
                while palang(&mut w).dazed == 0 {
                    wait(&mut w, 1);
                }
            } else {
                (1..GRIP as u32 / 10).for_each(|_| assert!(w.strike_boss(10.0, None, at)));
                assert_eq!(palang(&mut w).dazed, 0);
                w.strike_boss(10.0, None, at);
            }
            wait(&mut w, 30);
            let b = palang(&mut w);
            assert!(b.dazed > 0 && b.act == act::DRIFT && b.grip == 0.0 && b.over.is_empty() && b.hp < hp && b.pos.y < b.home.y, "{bale} {b:?}");
        }
    }

    /// `at` 밑에 떨어진 건초 씨앗.
    fn fallen(at: Vec3) -> Hazard {
        let mut hazards = vec![];
        Arena { prey: vec![], hazards: &mut hazards, props: &mut vec![], solo: true, push: Vec3::ZERO, west: 1489.0, east: 1514.0, stage: &crate::arena::Stage::strip(1489.0, 1514.0) }.rock(at, LAST_SEED, 0);
        hazards.remove(0)
    }

    /// 쏘지 않아도 나는 동작은 끝이 있고, 내려앉으면 격추할 수 없다.
    #[test]
    fn flights_end_by_themselves() {
        for (act, most) in [(act::BOMBER, CLIMB + PASS * 2), (act::ACE, ACE_TICKS)] {
            let mut w = duel(&[0], act);
            wait(&mut w, most - 1);
            assert!(palang(&mut w).grip > 0.0);
            wait(&mut w, 2);
            assert_eq!((palang(&mut w).act, palang(&mut w).grip), (act::DRIFT, 0.0));
        }
    }

    /// 싸움을 `phase`단계로 옮기고 무대가 다 바뀔 때까지 기다린다. 사람은 가운데에 둔다.
    fn settle(w: &mut World, phase: u32) {
        for _ in 0..340 {
            let c = hill::center(palang(w));
            for i in 0..2 {
                if w.players[i].is_some() {
                    place(w, i, c + hill::spot(i as f32 * 0.4, 10.0));
                }
            }
            let b = palang(w);
            (b.phase, b.hp, b.shield) = (phase, b.max * (0.96 - phase as f32 / 10.0), 0);
            b.act(act::DRIFT);
            wait(w, 1);
        }
        w.level.floor_mut().hazards.clear();
    }

    /// 다치지 않은 채 `at`에 세운다.
    fn place(w: &mut World, i: usize, at: Vec3) {
        w.heroes[i].hp = 100.0;
        let p = w.players[i].as_mut().unwrap();
        (p.pos, p.vel, p.invulnerable) = (at + Vec3::Y * crate::RADIUS, Vec3::ZERO, 0);
    }

    /// 길에 서 있으면 맞고, 표시된 폭 밖이거나 때맞춰 한 번 뛰면 맞지 않는다. 길은 반 초 넘게 먼저 보인다.
    #[test]
    fn swoop_hits_only_the_marked_lane() {
        for (phase, far) in [(4, 22.0), (4, 8.0), (6, 12.0)] {
            for (off, jump, hit) in [(0.0, false, true), (LANE_HALF - 0.1, false, true), (LANE_HALF + 0.1, false, false), (-LANE_HALF - 0.1, false, false), (0.0, true, false)] {
                let mut w = duel(&[0], act::DRIFT);
                settle(&mut w, phase);
                let c = hill::center(palang(&mut w));
                place(&mut w, 0, c + hill::spot(2.0, far));
                palang(&mut w).act(act::SWOOP);
                while lane(palang(&mut w)).is_none() {
                    wait(&mut w, 1);
                }
                let path = lane(palang(&mut w)).unwrap();
                assert!((path.radius - far).abs() < 1.0 && (path.at(0.5) - path.center).normalize().dot(hill::spot(2.0, 1.0)) > 0.99);
                let hp = w.heroes[0].hp;
                let mut first = None;
                for t in 0..105 {
                    let b = palang(&mut w).pos;
                    let p = w.players[0].as_mut().unwrap();
                    if w.heroes[0].hp == hp && p.ground.is_some() {
                        p.pos = (c + hill::spot(2.0, path.radius + off)).with_y(p.pos.y);
                    }
                    let jump = jump && ((b - p.pos).with_y(0.0).length() < 7.5 && b.y < 1.3 || p.ground.is_none());
                    w.step([Input { jump, ..Default::default() }, Input::default()]);
                    if first.is_none() && w.heroes[0].hp < hp {
                        first = Some(t);
                    }
                }
                assert_eq!(first.is_some(), hit, "{phase} {far} {off} {jump}");
                assert!(first.is_none_or(|t| t > 30), "{first:?}");
            }
        }
    }

    /// 팔랑이 갈 자리에 먼저 서 있어도 길이나 내려오는 몸, 날아오는 공을 반 초는 보고 맞는다.
    #[test]
    fn standing_where_palang_lands_still_leaves_time() {
        for (act, seen) in [(act::SWOOP, LANE.start), (act::GALE, 60)] {
            for turn in [0.0, 1.5, 3.0, 4.5] {
                let mut w = duel(&[0, 1], act);
                let c = hill::center(palang(&mut w));
                place(&mut w, 1, c + hill::spot(turn, 12.0));
                while palang(&mut w).act == act && palang(&mut w).ticks < BLOW.end {
                    let b = palang(&mut w).clone();
                    // 1P는 팔랑이 갈 자리에, 2P는 노려지는 자리에 서 있다.
                    let spot = lane(&b).map_or(b.mark, |l| l.at(0.0));
                    if b.ticks > 1 {
                        let spot = state(&w).stage.land(spot, 1.0);
                        place(&mut w, 0, spot);
                    }
                    place(&mut w, 1, c + hill::spot(turn, 12.0));
                    wait(&mut w, 1);
                    let b = palang(&mut w).clone();
                    for p in w.players.iter().flatten() {
                        assert!(b.act != act || b.ticks > seen + 30 || p.pos.distance(b.pos) > b.radius + crate::RADIUS, "{act} {turn} {}", b.ticks);
                        assert!(state(&w).hazards.iter().all(|h| h.ticks > 30 || !h.touches(p.pos)), "{act} {turn} {}", b.ticks);
                    }
                }
            }
        }
    }

    /// 언덕이 아무리 넓어도 팔랑이 사람 곁으로 온다. 가만히 서 있어도 2초 넘게 겨눌 수 없는 때가 없다.
    #[test]
    fn palang_comes_to_whoever_stands_still() {
        for phase in [0, 4, 6, 9] {
            for (turn, far) in [(0.0, 22.0), (2.0, 12.0), (4.0, 6.0), (hill::DECKS[1], hill::DECK[0])] {
                let mut w = duel(&[0], act::DRIFT);
                settle(&mut w, phase);
                let at = hill::center(palang(&mut w)) + hill::spot(turn, far);
                let at = at.with_y(if far == hill::DECK[0] { hill::DECK[1] } else { 0.0 });
                let at = state(&w).stage.land(at + Vec3::Y * 0.5, 1.0);
                let mut away = 0;
                for t in 0..60 * 20 {
                    place(&mut w, 0, at);
                    palang(&mut w).shield = 9;
                    wait(&mut w, 1);
                    let gap = palang(&mut w).pos.distance(at);
                    away = if gap < crate::AIM_RANGE { 0 } else { away + 1 };
                    assert!(away < 120, "{phase} {turn} {far} {t}: {gap} act{}", palang(&mut w).act);
                }
            }
        }
    }

    /// 바람기둥을 타면 아무 능력 없이도 누구나 돌단에 오른다. 바깥 땅이 사라진 뒤에도 그렇다.
    #[test]
    fn drafts_lift_anyone_to_the_decks() {
        for phase in [0, 6] {
            for (i, turn) in [(0, hill::DECKS[0]), (1, hill::DECKS[1]), (0, hill::DECKS[2])] {
                let mut w = duel(&[i], act::DRIFT);
                settle(&mut w, phase);
                w.party.skills.clear();
                let c = hill::center(palang(&mut w));
                let deck = c + hill::spot(turn, hill::DECK[0]);
                let draft = state(&w).winds.iter().map(|d| d.pos).filter(|d| d.x > STAGE).min_by(|a, b| a.distance(deck).total_cmp(&b.distance(deck))).unwrap();
                place(&mut w, i, c + (draft - c).normalize() * 13.0);
                let mut up = false;
                for t in 0..240 {
                    palang(&mut w).shield = 9;
                    w.players[i].as_mut().unwrap().invulnerable = 100;
                    let p = w.players[i].as_ref().unwrap();
                    let to = if p.pos.y > hill::DECK[1] + 0.6 { deck } else { draft };
                    let way = ((to - p.pos).with_y(0.0) * 0.6 - p.vel.with_y(0.0) * 0.1).clamp_length_max(1.0);
                    let stick = glam::Vec2::new(way.dot(w.cameras[i].right()), way.dot(w.cameras[i].heading));
                    let mut inputs = [Input::default(); 2];
                    inputs[i] = Input { stick, jump: (20..40).contains(&t), ..Default::default() };
                    w.step(inputs);
                    let p = w.players[i].as_ref().unwrap();
                    up |= p.ground.is_some() && (p.pos.y - hill::DECK[1] - 0.5).abs() < 0.1;
                }
                assert!(up, "{phase} {i} {turn} {}", w.players[i].as_ref().unwrap().pos - c);
            }
        }
    }

    /// 회오리가 앗아 간 뒤의 언덕: 바깥에서 떨어져도 1초 남짓이면 안쪽으로 돌아오고, 이기면 땅이 돌아와 문까지 걷는다.
    #[test]
    fn the_lost_ring_costs_little_and_returns_after_the_win() {
        for i in 0..2 {
            let mut w = duel(&[i], act::DRIFT);
            settle(&mut w, 6);
            let c = hill::center(palang(&mut w));
            place(&mut w, i, c + hill::spot(1.8, 21.0) + Vec3::Y);
            let mut back = None;
            for t in 0..200 {
                palang(&mut w).ticks = 2;
                wait(&mut w, 1);
                let p = w.players[i].as_ref().unwrap();
                back = back.or((p.active() && p.ground.is_some() && (p.pos - c).with_y(0.0).length() < hill::CORE).then_some(t));
            }
            assert!(back.is_some_and(|t| t < 130) && w.falls == 0, "{back:?}");
            let b = palang(&mut w);
            (b.hp, b.shield, b.phase) = (1.0, 0, 9);
            let at = b.pos;
            w.strike_boss(50.0, None, at);
            w.level.floor_mut().signed = true;
            while w.finished.is_none() {
                w.step([w.bot(0), w.bot(1)]);
                assert!(w.tick < 60 * 60, "{}", w.players[i].as_ref().unwrap().pos - c);
            }
        }
    }

    #[test]
    fn every_beat_on_the_hill_leaves_a_way_out() {
        crate::boss::tests::leaves_a_way_out(Place::Garden, |b| b.dazed == 0);
    }

    /// 회오리는 세기만큼 생기고, 자라는 동안에는 다치지 않으며, 팔랑이 비틀거려도 무대를 벗어나지 않는다.
    #[test]
    fn twisters_grow_first_and_stay_inside() {
        for level in 1..=3 {
            let mut w = duel(&[0], act::TWISTER);
            palang(&mut w).level = level;
            wait(&mut w, 1);
            let whirls = |w: &World| state(w).hazards.iter().filter(|h| h.kind == HazardKind::Twister).cloned().collect::<Vec<_>>();
            assert_eq!(whirls(&w).len(), level as usize);
            palang(&mut w).dazed = 1000;
            for t in 0..460 {
                for h in whirls(&w) {
                    assert_eq!(h.touches(h.pos.with_y(0.5)), h.ticks >= WHIRL_WAIT, "{t}");
                    assert!(state(&w).stage.holds(h.pos, 1.5), "{}", h.pos);
                }
                wait(&mut w, 1);
            }
            wait(&mut w, 30);
            assert!(whirls(&w).is_empty());
        }
    }

    /// 어느 동작도 세기를 올리면 위험한 것이 늘고, 어느 공도 생기고 반 초 안에 땅에 닿지 않는다.
    #[test]
    fn levels_add_danger_and_shots_can_be_seen_coming() {
        for act in [act::FAN, act::SEEDS, act::GALE, act::BOMBER, act::TWISTER, act::ACE] {
            let mut made = 0;
            for level in 1..=3 {
                let mut w = duel(&[0], act);
                palang(&mut w).level = level;
                let mut count = 0;
                while palang(&mut w).act == act {
                    put(&mut w, 0, STAGE + 44.0, 0.5, 0.0);
                    (w.players[0].as_mut().unwrap().invulnerable, palang(&mut w).shield) = (1000, 9);
                    count += state(&w).hazards.iter().filter(|h| (1..=5).contains(&h.ticks)).count();
                    assert!(act != act::ACE || state(&w).hazards.iter().all(|h| h.pos.y > 0.95 || h.ticks > 30));
                }
                assert!(count > made, "{act} {level}: {count} {made}");
                made = count;
            }
        }
    }
}
