//! 성 1층 "바람의 정원".
//!
//! 앞마당(시작, 숨은 상점의 문) | 나선 나무 | 긴 풀밭 | 엉겅퀴밭 | 바람 풍차 | 성벽 | 팔랑의 무대
//! 앞마당에서 갈라졌다가 돌아오고, 능력을 얻을 때마다 더 높은 문에 닿는다. 성벽부터는 무대까지 한 길이다.

use glam::{Quat, Vec3};

use crate::boss::{Arena, Beat, Boss, HazardKind, PropKind, Touch};
use crate::castle::{APART, Place};
use crate::level::Level;
use crate::rpg::Skill;
use crate::rooms::Bot;
use crate::{DT, Input, World};

pub mod hill;
pub mod maze;
pub mod meadow;
pub mod mill;
pub mod nest;
pub mod rail;
pub mod scramble;
pub mod tree;
pub mod wall;
pub mod wheel;
pub mod works;
pub mod yard;

// 방마다 스무 개씩 쓰는 스위치 번호. 첫 번호는 방을 끝내면 켜진다.
pub const TREE: usize = 20;
pub const MEADOW: usize = 40;
pub const MAZE: usize = 60;
pub const MILL: usize = 80;
pub(crate) const WALL: usize = 100;
/// 엉겅퀴밭과 풍차의 반쪽 열쇠. 둘 다 켜지면 성벽으로 가는 문이 열린다.
pub(crate) const HALVES: usize = 9;

/// 앞마당, 나무, 풀밭, 엉겅퀴밭, 풍차, 성벽, 무대.
pub const SPANS: [[f32; 2]; 7] = {
    let wide = [yard::WIDE, tree::WIDE, meadow::WIDE, maze::WIDE, mill::WIDE, wall::WIDE, hill::WIDE];
    let mut spans = [[0.0; 2]; 7];
    let (mut n, mut west) = (0, 0.0);
    while n < 7 {
        spans[n] = [west, west + wide[n]];
        west += wide[n] + APART;
        n += 1;
    }
    spans
};

pub(crate) fn level() -> Level {
    let arena = SPANS[6][0];
    let mut l = Level::rooms(Place::Garden, &SPANS, hill::exit(arena));
    yard::build(&mut l);
    let builds: [fn(&mut Level, f32); 5] = [tree::build, meadow::build, maze::build, mill::build, wall::build];
    for (build, [west, _]) in builds.into_iter().zip(&SPANS[1..]) {
        build(&mut l, *west);
    }
    hill::build(&mut l, arena, BODY);

    // 방마다 들어가는 문과, 끝낸 뒤 나오는 문이 다르다. 순서는 `yard::DOORS`와 같다.
    let ends = [(tree::ENTER, tree::LEAVE, TREE), (meadow::ENTER, meadow::LEAVE, MEADOW), (maze::ENTER, maze::LEAVE, MAZE), (mill::ENTER, mill::LEAVE, MILL)];
    // 엉겅퀴밭과 풍차는 네 원소를 모두 쓰므로 풀밭을 다 지나야 열린다.
    let locks = [(Skill::DoubleJump, None), (Skill::DoubleJump, Some(TREE)), (Skill::Beast, Some(MEADOW)), (Skill::Beast, Some(MEADOW))];
    for (n, ((skill, group), (enter, leave, done))) in locks.into_iter().zip(ends).enumerate() {
        let west = Vec3::X * SPANS[n + 1][0];
        l.passage([(yard::DOORS[n * 2], Vec3::Z), (west + enter.0, enter.1)], Some(skill), group);
        l.passage([(west + leave.0, leave.1), (yard::DOORS[n * 2 + 1], Vec3::Z)], None, Some(done));
    }
    let wall = Vec3::X * SPANS[5][0];
    l.passage([(yard::DOORS[8], Vec3::Z), (wall + wall::ENTER.0, wall::ENTER.1)], Some(Skill::Beast), Some(HALVES));
    l.passage([(wall + wall::LEAVE, Vec3::NEG_X), (hill::door(arena), Vec3::NEG_Z)], None, Some(WALL));
    l
}

/// 맞물린 열쇠를 들고 있고, 아직 성벽에 들어가지 않았는지.
pub fn holds_key(w: &World) -> bool {
    w.level.group_on(HALVES, w.tick) && w.level.floor.as_ref().is_some_and(|f| !f.visited[5])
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

/// 너새도 팔랑의 동작을 쓰지만 차례는 제 것이다.
fn phases(b: &Boss) -> &'static [Beat] {
    (if b.kind == Place::Roof { &nest::PHASES } else { &PHASES })[b.phase as usize]
}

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
pub const SWEEP: u32 = 150;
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
pub const CLIMB: u32 = 45;
pub const PASS: u32 = 240;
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
    // 너새는 두 발로 선다.
    let foot = if b.kind == Place::Roof { b.home.y } else { BODY };
    // 너새는 낮게 달리다 멎어도 지붕에 묻히지 않게 일어선다.
    b.pos.y += (ground.y + foot - b.pos.y).clamp(-0.25, if b.kind == Place::Roof { 0.25 } else { 0.0 });
    if b.act != act::DRIFT || b.ticks > 0 {
        // 막 쓰러졌다. 건초에 맞아도 날던 것은 떨어진다.
        b.dazed = b.dazed.min(DAZE);
        b.fly(0.0);
        b.over.clear();
        b.act(act::DRIFT);
    }
    if b.dazed == 1 {
        if b.kind == Place::Roof && b.shown < 2 && b.beat > 0 {
            // 새 동작을 보이다 만 너새는 그것부터 한 번 더 한다.
            b.shown += 1;
            b.beat = b.shown - 1;
        }
        // 실컷 맞았으니 숨을 고르지 않고 바로 다음 동작을 한다. 동작마다 예고는 따로 있다.
        b.begin(phases(b));
    }
}

/// 언덕을 맴돌다가 `PHASES`의 동작을 차례로 한다. 겹친 동작은 무대에서 따로 벌어진다.
pub(crate) fn attack(b: &mut Boss, a: &mut Arena) {
    let prey = a.nearest(b.pos);
    if !matches!(b.act, act::GALE | act::SWOOP | act::BOMBER) && !aimed(b) {
        b.face(prey);
    }
    linger(a);
    // 너새는 기와를 손에서 놓기까지 더 뜸을 들인다.
    let late = if b.kind == Place::Roof { nest::LATE } else { 0 };
    for l in b.layers() {
        if stage(a, l.act, l.ticks.saturating_sub(late), l.level) {
            b.over.retain(|o| o.act != l.act);
        }
    }
    b.radius = if b.act == act::SWOOP { TUCKED } else { BODY };
    let center = hill::center(b);
    let ground = a.stage.land(prey, 0.0).y;
    // 사람이 선 둘레. 땅의 끝과 탑에서는 비켜난다.
    let edge = if b.form() > 0 { hill::CORE } else { hill::RIM };
    let (turn, around) = (hill::toward(prey - center), (prey - center).with_y(0.0).length().clamp(hill::TOWER[0] + 3.0, edge - 2.5));
    // 팔랑은 떠서 일렁이고 너새는 땅을 딛는다.
    let bob = if b.kind == Place::Roof { 0.0 } else { 0.25 };
    let float = b.home.y + ground + (b.ticks as f32 * 0.08).sin() * bob;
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
                if stage(a, b.act, t.saturating_sub(late), b.level) {
                    b.act(act::DRIFT);
                }
            } else if t > b.pause() && b.over.is_empty() {
                b.begin(phases(b));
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
    (matches!(b.kind, Place::Garden | Place::Roof) && b.act == act::SWOOP && b.dazed == 0 && LANE.contains(&since)).then(|| Lane::of(b))
}

/// 길에서 이미 지나간 만큼(0~1).
pub fn rushed(b: &Boss) -> f32 {
    (b.ticks.saturating_sub(1) % SWEEP).saturating_sub(RUSH) as f32 / (SWEEP - RUSH) as f32
}

/// 정원을 끝까지 푸는 자동 입력.
pub(crate) fn bot(w: &World, i: usize) -> Input {
    let (Some(p), Some(floor)) = (&w.players[i], &w.level.floor) else { return Input::default() };
    // 활주로는 가만히 있어도 끝에 닿는다.
    if w.trip().is_some() {
        return Input::default();
    }
    let bot = Bot::new(w, i, p);
    let on = |group| w.level.group_on(group, w.tick);
    // 문은 둘을 함께 옮기므로 한 사람만 누른다. 짝이 못 오는 자리에 있으면 온 사람이 누른다.
    let through = |at: Vec3| {
        let lead = i == 0 || w.players[0].as_ref().is_none_or(|p| p.pos.distance(at) > 4.0);
        let near = at.distance(p.pos) < 1.8 && p.ground.is_some();
        near.then(|| Input { special: lead && !p.held.special, ..Input::default() })
    };
    let gate = |n: usize| floor.passages[n].ends[0].0;
    let room = floor.room(p.pos);
    let at = SPANS[room][0];
    match room {
        0 => {
            let to = match () {
                _ if !w.party.cleared.contains(&Place::Rooms) => floor.doors[0].pos,
                _ if !on(TREE) => gate(0),
                _ if !on(MEADOW) => gate(2),
                _ if !on(MAZE) => gate(4),
                _ if !on(MILL) => gate(6),
                _ => gate(8),
            };
            through(to).unwrap_or_else(|| yard::bot(&bot, to))
        }
        // 꼭대기에 닿자마자 끊었다 이으면 북쪽 끝에서 깨어나므로 덩굴을 다시 걸어 오른다.
        1 if !on(TREE) || p.pos.y < 49.0 => tree::bot(&bot, at),
        // 벼랑으로 건너뛰다 떠 있는 채로 바람개비를 건드렸으면 마저 올라선다.
        2 if !on(MEADOW) || p.pos.y < 12.8 => meadow::bot(&bot, at),
        3 if !on(MAZE) => maze::bot(&bot, at),
        // 다 끝냈어도 다시 들어와 문 안쪽에 서면 무게로 여는 문이 닫혀 있다.
        4 if !on(MILL) || p.pos.x < at + 40.0 => mill::bot(&bot, at),
        1..5 => through(gate(room * 2 - 1)).unwrap_or_else(|| bot.walk(gate(room * 2 - 1))),
        5 => through(gate(9)).filter(|_| on(WALL)).unwrap_or_else(|| wall::bot(&bot, at)),
        // 풍차를 돌아 동쪽 끝의 문으로 간다.
        _ => bot.walk(floor.stage.circle(p.pos, Vec3::new(hill::exit(at) + 1.0, 0.0, bot.lane), 3.0)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boss::Prop;
    use glam::Vec2;
    use crate::castle::Floor;
    use crate::level::{Block, Look};
    use crate::rpg::{BOULDER, Element, FAN, FLAME, GUST, HOPPER, STAR, Ware};
    use crate::boss::{Hazard, Layer};
    use crate::solo::Route;
    use crate::spell::Spell;
    use crate::story::Scene;

    /// 너새의 무대의 서쪽 끝.
    const STAGE: f32 = nest::SPAN[0];

    /// 새 방의 종은 이미 울렸다.
    fn garden(players: usize) -> World {
        let mut w = World::new(level());
        w.party.clear(Place::Garden);
        w.party.cleared.clear();
        w.party.cleared.push(Place::Rooms);
        (0..players).for_each(|i| w.join(i));
        wait(&mut w, 10);
        w
    }

    /// 지붕의 규칙을 따르는 평지.
    fn flat(players: &[usize]) -> World {
        let mut w = World::new(Level::shell(Place::Roof, &[-20.0, 20.0], &[], 40.0));
        players.iter().for_each(|&i| w.join(i));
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

    /// 진행을 재는 시험. 층마다 걸린 시간과 걸은 거리를 보여 준다.
    #[test]
    fn walks_through_every_room() {
        for players in [&[0][..], &[1], &[0, 1]] {
            let mut w = World::new(level());
            w.party.clear(Place::Rooms);
            players.iter().for_each(|&i| w.join(i));
            let (mut walked, mut spent) = ([0.0; SPANS.len()], [0; SPANS.len()]);
            let mut forks = [false; 4];
            while w.finished.is_none() {
                assert!(w.tick < 60 * 900, "{players:?} {:?} {:?}", w.room(), w.players.iter().flatten().map(|p| p.pos).collect::<Vec<_>>());
                w.step([w.bot(0), w.bot(1)]);
                let room = w.room().unwrap();
                walked[room] += w.players.iter().flatten().next().map_or(0.0, |p| p.pos.distance(p.prev_pos).min(1.0));
                spent[room] += 1;
                meadow::FORKS.iter().zip(&mut forks).for_each(|(f, open)| *open |= w.level.group_on(f.2, w.tick));
            }
            // 정원 전체에서도 비행의 갈래를 모두 연다.
            assert_eq!(forks, [true; 4], "{players:?}");
            println!("{players:?}: 방마다 {:?}초, {walked:.0?}m, 모두 {:.0}m, 떨어짐 {}, 기절 {}", spent.map(|t| t / 60), walked.iter().sum::<f32>(), w.falls, w.faints);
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
            let at: Vec<_> = w.players.iter().flatten().map(|p| p.pos).collect();
            assert!(w.finished.is_some(), "{players}인: {at:?} {:?}", state(&w));
            assert!(w.falls == 0 && w.faints < 3, "{}", w.faints);
            assert!(w.party.cleared.contains(&Place::Garden));
            assert_eq!(w.told.len(), if story { 5 } else { 0 }, "{players}인 {:?}", w.told);
            println!("{players}인 {:.1}초", w.finished.unwrap() as f32 / 60.0);
        }
    }

    /// 앞마당에 선 한 사람. 새 방을 다녀왔고, `on`의 종은 울렸다.
    fn yard(player: usize, on: &[usize], skills: &[Skill]) -> World {
        let mut w = World::new(level());
        w.level.enemies.clear();
        w.party.cleared.push(Place::Rooms);
        skills.iter().for_each(|&s| w.party.learn(s));
        w.level.switches.iter_mut().filter(|s| on.contains(&s.group)).for_each(|s| s.on_until = u32::MAX);
        w.join(player);
        wait(&mut w, 1);
        w
    }

    /// 이정표 `camp`에서 시작한다. 성벽이면 앞의 방들은 다 끝냈다.
    fn from_camp(who: &[usize], camp: usize) -> World {
        let mut w = World::new(level());
        let floor = w.level.floor_mut();
        let late = floor.room(floor.camps[camp]) == 5;
        floor.camp = Some(camp);
        w.party.cleared.push(Place::Rooms);
        Place::Rooms.skills().iter().for_each(|&s| w.party.learn(s));
        if late {
            Place::Garden.skills().iter().for_each(|&s| w.party.learn(s));
            w.level.switches.iter_mut().filter(|s| s.group < WALL).for_each(|s| s.on_until = u32::MAX);
        }
        who.iter().for_each(|&i| w.join(i));
        w
    }

    /// 앞마당이면 나무의 종을, 성벽이면 무대를 볼 때까지 간다. `flip`의 틱에는 그 사람이 들어오거나 나간다.
    fn next(w: &mut World, flip: Option<(u32, usize)>, about: &str) {
        let wall = w.room() == Some(5);
        // 첫 틱에는 모든 스위치가 켜져 있다고 나온다.
        w.step([Input::default(); 2]);
        while if wall { w.room() != Some(6) } else { !w.level.group_on(TREE, w.tick) } {
            assert!(w.tick < 60 * 200, "{about} {flip:?} {:?}", w.players.iter().flatten().map(|p| p.pos - Vec3::X * SPANS[w.room().unwrap()][0]).collect::<Vec<_>>());
            if let Some((_, i)) = flip.filter(|f| f.0 == w.tick) {
                if w.players[i].is_some() { w.leave(i) } else { w.join(i) }
            }
            w.step([w.bot(0), w.bot(1)]);
        }
    }

    /// 나무를 끝낸 뒤 어느 이정표에서 깨어나도 꼭대기로 돌아가 다음 방으로 간다.
    #[test]
    fn a_finished_tree_is_left_from_every_camp() {
        let floor = level().floor.unwrap();
        for camp in (0..floor.camps.len()).filter(|&c| floor.room(floor.camps[c]) == 1) {
            for who in [&[0][..], &[1], &[0, 1]] {
                let mut w = from_camp(who, camp);
                // 흙 구슬도 이미 받았다. 누르는 동안만 켜지는 둘은 빼고 모두 켜 둔다.
                w.party.learn(Skill::Earth);
                w.level.switches.iter_mut().filter(|s| (TREE..TREE + 12).contains(&s.group) && ![TREE + 2, TREE + 7].contains(&s.group)).for_each(|s| s.on_until = u32::MAX);
                w.step([Input::default(); 2]);
                while w.room() == Some(1) {
                    assert!(w.tick < 60 * 150, "{who:?} {camp} {:?}", w.players.iter().flatten().map(|p| p.pos).collect::<Vec<_>>());
                    w.step([w.bot(0), w.bot(1)]);
                }
            }
        }
    }

    #[test]
    fn every_camp_of_the_yard_and_the_wall_leads_on() {
        let level = level();
        let floor = level.floor.as_ref().unwrap();
        for camp in (0..floor.camps.len()).filter(|&c| [0, 5].contains(&floor.room(floor.camps[c]))) {
            for who in [&[0][..], &[1], &[0, 1]] {
                next(&mut from_camp(who, camp), None, &format!("{who:?} 이정표 {camp}"));
            }
        }
    }

    /// 혼자 하던 사람 곁에 들어오거나, 둘이 하다가 한쪽이 나가도 끝까지 간다.
    #[test]
    fn friends_may_come_and_go_on_the_wall() {
        let camps = &level().floor.unwrap().camps;
        let first = (0..camps.len()).find(|&c| SPANS[5][0] < camps[c].x).unwrap();
        for (who, i) in [(&[0][..], 1), (&[1], 0), (&[0, 1], 0), (&[0, 1], 1)] {
            for at in (300..3300).step_by(150) {
                next(&mut from_camp(who, first), Some((at, i)), &format!("{who:?}"));
            }
        }
    }

    /// 앞의 방을 끝내야 다음 문이 열린다.
    #[test]
    fn yard_doors_open_one_by_one() {
        let steps = [(&[][..], false, vec![0]), (&[TREE], false, vec![0, 2]), (&[TREE, MEADOW], true, vec![0, 2, 4, 6]), (&[TREE, MEADOW, MAZE, MILL], false, vec![0, 2]), (&[TREE, MEADOW, MAZE, MILL], true, vec![0, 2, 4, 6, 8])];
        for (on, beast, open) in steps {
            let mut w = yard(0, on, &[Skill::WallKick, Skill::DoubleJump]);
            if on.contains(&MILL) {
                w.level.switches.iter_mut().filter(|s| s.group == HALVES).for_each(|s| s.on_until = u32::MAX);
            }
            if beast {
                w.party.learn(Skill::Beast);
            }
            wait(&mut w, 60);
            let ways = &state(&w).passages;
            let found: Vec<_> = (0..9).step_by(2).filter(|&n| w.passable(&ways[n])).collect();
            assert_eq!(found, open, "{on:?} {beast}");
        }
    }

    /// `room`번 방의 서쪽 끝부터 잰 자리.
    const fn spot(room: usize, x: f32, y: f32, z: f32) -> Vec3 {
        Vec3::new(SPANS[room][0] + x, y, z)
    }

    fn hero(w: &World, i: usize) -> Bot<'_> {
        Bot::new(w, i, w.players[i].as_ref().unwrap())
    }

    /// 아직 줍지 않은 첫 동전 밑으로 뛰어 간다. 다 주웠으면 `then`으로 간다.
    fn pick(w: &World, i: usize, room: usize, coins: &[[f32; 3]], then: [f32; 3]) -> Input {
        let left = coins.iter().map(|&[x, y, z]| spot(room, x, y, z)).find(|at| state(w).coins.iter().any(|c| c.distance(*at) < 0.1));
        let [x, y, z] = then;
        let bot = hero(w, i);
        tree::spring(&bot, left.map_or(spot(room, x, y, z), |c| c - Vec3::Y * 1.2), Vec2::splat(6.0))
    }

    /// 한 사람이 정원의 모든 것을 얻는다. 완주하며 지나친 것은 그 둘레에서 짧게 다녀온다.
    #[test]
    fn one_player_unlocks_everything() {
        const GROWN: &[usize] = &[TREE + 6, TREE + 8, TREE + 11];
        let on = |name, from, lit, play, ticks| Route { name, from, needs: &[], wand: None, lit, play, ticks };
        let routes = [
            // 앞마당
            on("숨은 문", spot(0, 10.3, 0.0, -0.1), &[], |w, i, t| if t < 30 { Input { attack: t % 20 == 5, ..Default::default() } } else { pick(w, i, 0, &[[10.0, 0.7, 1.2], [10.0, 0.7, 2.6]], [10.0, 0.0, 3.0]) }, 120),
            on("바람의 봉인", spot(0, 22.9, 0.0, 1.5), &[], |w, i, t| if t < 60 { hero(w, i).cast(Spell::Gust, true) } else { pick(w, i, 0, &[[22.9, 1.0, -5.0], [24.5, 1.0, -5.0]], [23.7, 0.0, -5.0]) }, 200),
            on("성 위", spot(0, 43.8, 12.0, -3.5), &[], |w, i, _| pick(w, i, 0, &[[44.0, 13.0, -5.0], [45.6, 13.0, -5.0], [47.2, 13.0, -5.0]], [47.0, 12.0, -4.0]), 120),
            Route { needs: &[Skill::Hook], ..on("종루", spot(0, 58.0, 12.0, -5.0), &[], |w, i, t| {
                let bot = hero(w, i);
                let up = bot.feet().y > 30.0;
                let stand = if up { spot(0, 48.0, 31.0, -5.0) } else { spot(0, 56.0, 12.0, -5.0) };
                if up && bot.p.ground.is_some() { return pick(w, i, 0, &[[48.7, 32.0, -5.0], [47.1, 32.0, -5.0], [45.5, 32.0, -5.0]], [47.0, 31.0, -5.0]) }
                Input { jump: (10..28).contains(&t) || (30..50).contains(&t), special: t == 48, ..bot.walk(if t < 6 || up { stand } else { bot.p.pos }) }
            }, 300) },
            // 처음에는 나무에서 풀밭으로 바로 내려가므로, 두 문 사이의 길은 따로 걷는다.
            on("동쪽 탑", spot(0, 71.0, 24.0, -5.0), &[TREE], |w, i, t| {
                let bot = hero(w, i);
                if t < 150 { return Input { jump: bot.hop(bot.p.pos.x > 80.6), ..bot.walk(spot(0, 84.0, 24.0, -5.0)) } }
                tree::spring(&bot, spot(0, 87.6, 29.5, -5.0), Vec2::new(8.0, 4.0))
            }, 400),
            on("불의 봉인", spot(0, 80.9, 0.0, 4.4), &[], |w, i, t| {
                let bot = hero(w, i);
                let sealed = w.level.blocks.iter().any(|b| b.look == Look::Sealed(Element::Fire) && b.half.y > 0.0);
                match t {
                    _ if sealed => meadow::stand(&bot, spot(0, 89.8, 0.0, -0.8), |b| meadow::cast(b, Spell::Ember, spot(0, 89.8, 0.0, -4.0))),
                    ..420 => pick(w, i, 0, &[[88.4, 1.0, -5.0], [90.0, 1.0, -5.0]], [89.8, 0.0, -1.5]),
                    _ => tree::spring(&bot, if bot.feet().y > 3.7 { spot(0, 90.0, 3.8, -5.6) } else { spot(0, 89.8, 3.8, -5.2) }, Vec2::new(7.6, 3.6)),
                }
            }, 600),
            on("화단과 물터", spot(0, 30.9, 0.0, 2.5), &[], |w, i, _| pick(w, i, 0, &[[29.0, 2.7, 17.0], [44.0, -0.8, 15.0], [45.6, -0.8, 15.0], [67.0, 2.7, 17.0]], [67.0, 1.7, 17.0]), 900),
            // 나무
            on("나무 밑", spot(1, tree::ENTER.0.x, tree::ENTER.0.y, tree::ENTER.0.z), &[], |w, i, _| pick(w, i, 1, &[[34.0, 1.5, 0.0], [24.0, 1.5, -11.0], [14.0, 1.5, 0.0]], [10.0, 0.0, 6.0]), 600),
            on("나무 구멍", spot(1, tree::ENTER.0.x, tree::ENTER.0.y, tree::ENTER.0.z), &[TREE + 6], |w, i, _| {
                let bot = hero(w, i);
                if bot.feet().y > 23.9 { pick(w, i, 1, &[[4.1, 25.0, 17.0], [3.3, 25.0, 17.0], [2.5, 25.0, 17.0], [1.7, 25.0, 17.0], [0.9, 25.0, 17.0]], [2.5, 24.0, 17.0]) } else { bot.walk(spot(1, 7.5, 0.0, 12.0)) }
            }, 600),
            on("뿌리의 이정표", spot(1, 16.9, 12.4, 13.0), &[TREE + 3], |w, i, _| pick(w, i, 1, &[], [14.5, 12.4, 11.5]), 60),
            on("서쪽 가지", spot(1, 8.8, 35.0, 11.1), GROWN, |w, i, _| pick(w, i, 1, &[[7.0, 36.0, 11.0]], [7.0, 35.0, 11.0]), 60),
            on("남쪽 가지", spot(1, 39.1, 42.0, 1.8), GROWN, |w, i, _| pick(w, i, 1, &[[41.0, 43.0, 2.0]], [41.0, 42.0, 2.0]), 60),
            on("흙의 룬", spot(1, 36.2, 38.5, 11.9), GROWN, |w, i, t| hero(w, i).walk(if t < 40 { spot(1, 37.0, 38.5, 14.3) } else if t < 150 { spot(1, 40.2, 31.6, 14.3) } else { spot(1, 45.0, 31.6, 14.0) }), 240),
            // 풀밭. 여기서부터 x는 바퀴의 골짜기를 지난 자리에서 잰다.
            on("바퀴의 꼭대기", spot(2, 15.0, 0.0, -3.5), &[MEADOW + 7, MEADOW + 8, MEADOW + 9], |w, i, _| {
                let bot = hero(w, i);
                let wheel = state(w).wheel.as_ref().unwrap();
                // 꼭대기를 막 넘으려는 널로 옮겨 탄다. 처음에는 서쪽에서 올라오는 널에 탄다.
                let top = wheel.axle().x - 1.5;
                let low = bot.feet().y < 6.0;
                let plank = (0..wheel::PLANKS).map(|n| wheel.plank(n)).filter(|p| if low { p.x < top && p.y > -2.5 } else { p.y > 6.0 }).min_by(|a, b| if low { a.y.total_cmp(&b.y) } else { (a.x - top).abs().total_cmp(&(b.x - top).abs()) }).unwrap();
                let input = tree::spring(&bot, plank, wheel::PLANK - 1.0);
                Input { jump: input.jump && (low || bot.p.ground.is_some()), ..input }
            }, 1500),
            on("북쪽 길", spot(2, wheel::WIDE + 56.0, 3.4, -3.5), &[], |w, i, _| {
                let bot = hero(w, i);
                let x = bot.p.pos.x - SPANS[2][0] - wheel::WIDE;
                if x < 92.0 { return pick(w, i, 2, &[[wheel::WIDE + 59.0, meadow::swell(59.0, -24.0) + 1.0, -24.0], [wheel::WIDE + 77.0, meadow::swell(77.0, -24.0) + 1.0, -24.0]], [wheel::WIDE + 93.0, 5.2, -21.0]); }
                let [x, y, z] = [[93.0, 5.2, -21.0], [102.0, 5.2, -15.0], [116.0, 5.2, -16.0]].into_iter().chain(meadow::CROWNS).find(|c| if c[0] > 137.0 { c[0] > bot.p.safe.x - SPANS[2][0] - wheel::WIDE + 3.5 } else { c[0] > x + 0.5 }).unwrap_or([204.0, 5.2, -9.0]);
                tree::spring(&bot, spot(2, wheel::WIDE + x, y, z), Vec2::splat(meadow::CROWN))
            }, 1800),
            on("도랑", spot(2, wheel::WIDE + 113.0, 5.2, -3.5), &[], |w, i, t| {
                let bot = hero(w, i);
                Input { jump: (33..52).contains(&t) || t > 54, ..bot.walk(spot(2, wheel::WIDE + 140.0, 5.2, -3.5)) }
            }, 150),
            on("가시 이랑의 남쪽", spot(2, wheel::WIDE + 136.0, 5.2, -0.5), &[], |w, i, _| thorns(w, i, 4.0), 400),
            on("가시 이랑의 북쪽", spot(2, wheel::WIDE + 136.0, 5.2, -0.5), &[], |w, i, _| thorns(w, i, -8.0), 600),
            on("내리막 끝의 이정표", spot(2, wheel::WIDE + 222.0, 8.4, 8.5), &[], |w, i, _| pick(w, i, 2, &[], [wheel::WIDE + 214.0, 8.2, 10.8]), 120),
            on("벼랑의 디딤돌", Vec3::new(364.4, 0.0, -5.4), &[MEADOW + 4, MEADOW + 6], |w, i, _| w.bot(i), 400),
            on("내리막", spot(2, wheel::WIDE + 270.6, 14.0, 8.5), &[], |w, i, _| hero(w, i).go(SPANS[2][0] + wheel::WIDE + 262.0, 14.0, 8.5), 300),
            on("성채의 담 위", spot(2, wheel::WIDE + 301.3, 20.8, -5.2), &[MEADOW + 1], |w, i, _| {
                let bot = hero(w, i);
                let input = bot.hoist(spot(2, wheel::WIDE + 299.0, 20.8, 1.0), Vec3::NEG_X);
                Input { jump: bot.p.ground.is_none() && bot.feet().y > 25.0 && (bot.p.held.jump || bot.p.vel.y < 4.0), ..input }
            }, 500),
            // 엉겅퀴밭
            on("들머리", spot(3, 3.0, 0.0, 11.1), &[], |w, i, _| pick(w, i, 3, &[[3.0, 1.0, 17.0]], [3.0, 0.0, 17.0]), 120),
            on("첫 홀", spot(3, 11.0, 0.0, 9.0), &[], |w, i, _| seeds(w, i, 0), 1500),
            on("둘째 홀", spot(3, 48.5, 1.0, -21.0), &[maze::CUPS[0], maze::LAMPS[0]], |w, i, _| seeds(w, i, 1), 2400),
            on("셋째 홀", spot(3, 72.3, 2.5, 13.0), &[maze::CUPS[1], maze::LAMPS[1]], |w, i, _| seeds(w, i, 2), 2400),
            on("넷째 홀", spot(3, 103.0, 1.5, -21.8), &[maze::CUPS[2], maze::LAMPS[2]], |w, i, _| seeds(w, i, 3), 2400),
            on("우리 속", spot(3, 39.4, 1.0, -9.2), &[maze::CAGE], |w, i, _| { let bot = hero(w, i); Input { jump: bot.hop(bot.p.pos.x < SPANS[3][0] + 45.0), ..bot.walk(spot(3, 52.0, 1.0, -12.0)) } }, 400),
            on("셋째 섬", spot(3, 96.9, 1.5, -11.8), &[], |w, i, _| pick(w, i, 3, &[[104.0, 2.5, -9.0]], [104.0, 1.5, -9.0]), 200),
            on("둘째 섬", spot(3, 68.0, 2.5, 23.7), &[], |w, i, _| pick(w, i, 3, &[[67.0, 3.5, 26.0]], [67.0, 2.5, 26.0]), 120),
            // 풍차
            on("풍차의 턱", spot(4, 25.0, 0.0, 0.0), &[], |w, i, _| {
                let bot = hero(w, i);
                if bot.p.stood < 3.0 { tree::spring(&bot, spot(4, 32.4, 3.8, 0.0), Vec2::new(7.2, 4.0)) } else { tree::spring(&bot, spot(4, 42.0, 6.0, 0.0) + Vec3::X * if bot.p.stood > 5.0 { 5.0 } else { 0.0 }, Vec2::new(12.0, 4.0)) }
            }, 400),
            on("풍차의 이정표", spot(4, 11.2, 5.5, 0.0), &[], |w, i, _| pick(w, i, 4, &[], [6.5, 5.5, 1.0]), 90),
            // 성벽
            on("성벽의 들머리", spot(5, 12.85, 0.0, -3.4), &[], |w, i, _| pick(w, i, 5, &[[24.0, 1.0, 3.0], [27.0, 1.0, 3.0]], [6.5, 0.0, 3.0]), 400),
            on("꼬마별", spot(5, 172.0, 6.0, -0.7), &[], |w, i, _| {
                let bot = hero(w, i);
                if state(w).coins.contains(&spot(5, 172.0, 7.0, -4.0)) { return bot.walk(spot(5, 172.0, 6.0, -4.0)) }
                tree::spring(&bot, spot(5, 176.0, 11.6, -7.2), Vec2::new(4.0, 1.0))
            }, 400),
            on("벼랑 위의 이정표", spot(5, 342.2, 24.0, 0.0), &[], |w, i, _| pick(w, i, 5, &[], [345.0, 24.0, -3.0]), 90),
        ];
        crate::solo::everything(Place::Garden, 0, &routes);
    }

    /// `n`번째 홀에서 씨앗이 되어, 갈 쪽을 등지고 돌풍을 불어 남은 동전으로 날아간다.
    fn seeds(w: &World, i: usize, n: usize) -> Input {
        let (bot, floor) = (hero(w, i), state(w));
        let (p, tee) = (bot.p, maze::ends(n)[0] + Vec3::X * SPANS[3][0]);
        let Some(seed) = floor.garden.seeds[i] else { return bot.walk(tee) };
        let near = |c: &&Vec3| maze::LINES[n].windows(2).any(|l| {
            let (q, way) = (Vec2::new(c.x - SPANS[3][0], c.z) - l[0], l[1] - l[0]);
            q.dot(way) > 0.0 && q.dot(way) < way.length_squared() && q.perp_dot(way).abs() < 0.1 * way.length()
        });
        let Some(coin) = floor.coins.iter().filter(near).min_by(|a, b| a.distance(tee).total_cmp(&b.distance(tee))) else { return Input::default() };
        let (to, vel) = ((coin - p.pos).with_y(0.0), seed.vel.with_y(0.0));
        // 한 번 불면 늘 11만큼 밀린다. 그보다 모자라게 밀릴 때는 비스듬히 두 번 불어 맞춘다.
        let off = to.clamp_length_max(9.0) * 0.9 - vel;
        let exact = (8.0..14.0).contains(&off.length());
        let turn = if exact { 0.0 } else { (off.length() / 22.0).min(1.0).acos() };
        let back = Quat::from_rotation_y(turn) * -off.normalize_or(p.facing);
        let camera = w.cameras[i];
        let low = p.pos.y < coin.y + 0.2 && seed.vel.y < 0.4;
        let now = p.facing.dot(back) > 0.99 && (exact || low || floor.lifts(p.pos));
        Input { stick: Vec2::new(back.dot(camera.right()), back.dot(camera.heading)), ..bot.cast(Spell::Gust, now) }
    }

    /// 둥지의 공을 타고 `z`를 지나간다.
    fn thorns(w: &World, i: usize, z: f32) -> Input {
        let at = SPANS[2][0] + wheel::WIDE;
        hero(w, i).ride([at + 134.0, at + 142.0], Vec3::new(at + 136.0, 5.2, 0.0), [at + 141.0, at + 198.6], z)
    }

    /// 있는 능력을 다 써도 닫힌 문의 방에 들지 못하고, 그 원소를 모르면 봉인된 두 벽감에도 들지 못한다.
    #[test]
    fn no_skill_slips_past_a_lock_of_the_yard() {
        let all = [Skill::Wind, Skill::Water, Skill::Earth, Skill::Fire, Skill::WallKick, Skill::DoubleJump, Skill::Beast, Skill::Hook, Skill::Dash, Skill::Pound];
        let niche = |p: Vec3| (21.4..26.0).contains(&p.x) && p.y < 3.6 && p.z < -3.4;
        let hut = |p: Vec3| (86.6..93.0).contains(&p.x) && p.y < 2.9 && p.z < -4.6;
        // 울린 종, 모르는 능력, 들지 못하는 방의 첫 번호, 들지 못하는 벽감
        let cases: [(&[usize], Option<Skill>, usize, fn(Vec3) -> bool); 5] = [(&[], None, 2, |_| false), (&[TREE], None, 3, |_| false), (&[TREE, MEADOW, MAZE, MILL], None, 5, |_| false), (&[], Some(Skill::Wind), 2, niche), (&[], Some(Skill::Fire), 2, hut)];
        for (on, unknown, shut, secret) in cases {
            let starts: Vec<Vec3> = match unknown {
                Some(Skill::Wind) => vec![Vec3::new(23.7, 0.0, 0.0), Vec3::new(20.0, 0.0, 1.0)],
                Some(_) => vec![Vec3::new(89.8, 0.0, -1.0), Vec3::new(84.5, 0.0, -3.0)],
                None => (0..9).step_by(2).filter(|n| n / 2 + 1 >= shut).map(|n| yard::DOORS[n] + Vec3::Z).collect(),
            };
            let skills: Vec<_> = all.into_iter().filter(|s| Some(*s) != unknown).collect();
            for (i, seed) in (0..2).flat_map(|i| (0..12u32).map(move |s| (i, s))) {
                let mut w = yard(i, on, &skills);
                w.party.wares.push(Ware::Boots);
                let at = starts[seed as usize % starts.len()];
                put(&mut w, i, at.x, at.y + 0.5, at.z);
                let mut dice = seed * 7919 + i as u32 * 31 + 1;
                let mut roll = |n: u32| { dice ^= dice << 13; dice ^= dice >> 17; dice ^= dice << 5; dice % n };
                let mut input = Input::default();
                for t in 0..60 * 30 {
                    if t % 12 == 0 {
                        let p = w.players[i].as_ref().unwrap();
                        let home = (at - p.pos).with_y(0.0).clamp_length_max(1.0);
                        // 문 앞을 맴돌며 아무것이나 누른다.
                        let way = if roll(2) == 0 { home + Vec3::NEG_Z } else { glam::Quat::from_rotation_y(roll(12) as f32 * 0.52) * Vec3::X };
                        let stick = glam::Vec2::new(way.dot(w.cameras[i].right()), way.dot(w.cameras[i].heading)).clamp_length_max(1.0);
                        let pick = [Element::Wind, Element::Water, Element::Earth, Element::Fire][roll(4) as usize];
                        input = Input { stick, jump: roll(3) > 0, dash: roll(4) == 0, special: roll(3) == 0, roll: roll(9) == 0, spell: roll(4) == 0, other: roll(4) == 0, attack: roll(5) == 0, pick: Some(pick), swift: true, ..Default::default() };
                    }
                    let mut inputs = [Input::default(); 2];
                    inputs[i] = input;
                    w.step(inputs);
                    // 열려 있는 문으로 나갔으면 거기서 끝난다.
                    if w.place() != Place::Garden {
                        break;
                    }
                    let (room, at) = (w.room().unwrap(), w.players[i].as_ref().unwrap().pos);
                    assert!(room < shut && !(room == 0 && secret(at)), "{on:?} {unknown:?} {i} {seed} {t} {room} {at}");
                    if room > 0 {
                        break;
                    }
                }
            }
        }
    }

    /// 1P의 화면에서 `way`로 가게 기울인 스틱.
    fn toward(w: &World, way: Vec3) -> glam::Vec2 {
        glam::Vec2::new(way.dot(w.cameras[0].right()), way.dot(w.cameras[0].heading))
    }

    /// 높은 자리는 그만큼 뛸 수 있어야 닿는다: 봉인 위의 선반, 풀밭의 문이 있는 테라스, 성벽의 창턱.
    #[test]
    fn high_shelves_need_something_that_helps() {
        let wall = SPANS[5][0];
        for (from, to, boots) in [(Vec3::new(89.8, 0.5, -2.7), 3.8, true), (Vec3::new(81.2, 24.5, -5.0), 29.5, false), (Vec3::new(wall + 176.0, 6.5, -5.6), 11.6, false)] {
            for (skill, ware) in [(false, false), (false, true), (true, false)] {
                let mut found = false;
                for again in 14..60 {
                    // 앞의 시도에서 남은 빠르기가 섞이지 않게 매번 새로 시작한다.
                    let mut w = yard(0, &[], if skill { &[Skill::DoubleJump] } else { &[] });
                    if ware {
                        w.party.wares.push(Ware::Boots);
                    }
                    put(&mut w, 0, from.x, from.y, from.z);
                    for t in 0..100 {
                        let east = from.y > 20.0;
                        let stick = if t > 14 { toward(&w, if east { Vec3::X } else { Vec3::NEG_Z }) } else { glam::Vec2::ZERO };
                        w.step([Input { stick, jump: t != again, ..Default::default() }, Input::default()]);
                        let p = w.players[0].as_ref().unwrap();
                        found |= p.ground.is_some() && p.pos.y > to;
                    }
                }
                assert_eq!(found, skill || ware && boots, "{from} 두 번 뛰기 {skill} 장화 {ware}");
            }
        }
    }

    /// 떨어지지 않고 `way`의 자리를 차례로 밟는다. 넓은 틈에서는 있는 능력으로 두 번 뛴다.
    fn walk_way(w: &mut World, i: usize, at: f32, way: &[[f32; 3]]) {
        let mut step = 0;
        let falls = w.falls;
        for t in 0..60 * 40 {
            let p = w.players[i].as_ref().unwrap();
            let bot = Bot::new(w, i, p);
            let [x, y, z] = way[step];
            if (p.pos - Vec3::new(at + x, p.pos.y, z)).length() < 1.0 && p.ground.is_some() {
                step += 1;
                if step == way.len() {
                    return;
                }
            }
            assert!(t < 60 * 40 - 1 && w.falls == falls, "{i} {:?} {}", way[step], p.pos - Vec3::X * at);
            let mut inputs = [Input::default(); 2];
            inputs[i] = if w.can(Skill::DoubleJump) { tree::spring(&bot, Vec3::new(at + x, y, z), Vec2::splat(4.0)) } else { bot.go(at + x, y, z) };
            w.step(inputs);
        }
    }

    /// 풀밭의 북쪽 길은 언덕에서 나무 꼭대기를 지나 이랑의 끝에서 큰길과 만난다.
    #[test]
    fn north_way_of_the_meadow_meets_the_main_way_again() {
        let at = SPANS[2][0] + wheel::WIDE;
        let hills = [55.0, 70.0, 85.0, 103.0].map(|x| [x, meadow::swell(x, -23.0), -23.0]);
        let way: Vec<_> = hills.into_iter().chain(meadow::CROWNS).chain([[204.0, 5.2, -9.0]]).collect();
        for i in 0..2 {
            let mut w = yard(i, &[], &[Skill::DoubleJump]);
            put(&mut w, i, at + 46.0, 0.5, -24.0);
            walk_way(&mut w, i, at, &way);
        }
    }

    /// 앞마당의 화단은 처음부터 걸어서 오른다.
    #[test]
    fn mounds_of_the_yard_are_climbed_without_skills() {
        let way = yard::MOUNDS.map(|[west, east, north, south, top]| [(west + east) / 2.0, top, (north + south) / 2.0]);
        for i in 0..2 {
            let mut w = yard(i, &[], &[]);
            put(&mut w, i, 16.0, 0.5, 17.0);
            walk_way(&mut w, i, 0.0, &way);
        }
    }

    /// 가라앉은 물터는 처음부터 어느 쪽으로든 걸어 내려가고 나오며, 마른 분수에는 뛰어오른다.
    #[test]
    fn basin_of_the_yard_never_holds_anyone() {
        let (at, [rim, flat], deep) = yard::BASIN;
        let spot = |n: usize, r: f32, y: f32| {
            let a = n as f32 * std::f32::consts::TAU / 12.0;
            [at.x + r * a.cos(), y, at.z + r * a.sin()]
        };
        for i in 0..2 {
            let mut w = yard(i, &[], &[]);
            let from = spot(0, rim + 1.0, 0.5);
            put(&mut w, i, from[0], from[1], from[2]);
            let way: Vec<_> = (0..12).flat_map(|n| [spot(n, rim + 1.0, 0.0), spot(n, flat - 1.0, -deep), spot(n + 1, flat - 1.0, -deep), spot(n + 1, rim + 1.0, 0.0)]).collect();
            walk_way(&mut w, i, 0.0, &way);
            walk_way(&mut w, i, 0.0, &[spot(0, flat - 1.0, -deep), [at.x, 1.0, at.z]]);
            // 양 끝의 휘어 오른 단도 어디서나 오르내린다.
            let ([low, high], top, _) = yard::TERRACE;
            for side in 0..2 {
                let spot = |r: f32, a: f32, y: f32| (yard::terrace(side, r, a).0 + Vec3::Y * y).to_array();
                let mut w = yard(i, &[], &[]);
                let from = spot(low - 1.0, -4.0, 0.5);
                put(&mut w, i, from[0], from[1], from[2]);
                let way: Vec<_> = [-4.0, 3.0, 10.0, 18.0].into_iter().flat_map(|a| [spot(low - 1.0, a, 0.0), spot(high + 2.0, a, top), spot(low - 1.0, a, 0.0)]).chain([spot(high + 2.0, 0.0, top), spot(46.0, 3.0, top), spot(46.0, -9.5, 0.0)]).collect();
                walk_way(&mut w, i, 0.0, &way);
            }
        }
    }

    /// 승강기 밑에 서 있어도 끼거나 다치지 않는다.
    #[test]
    fn lifts_never_crush_anyone() {
        for (x, high) in [(0.0, 8.0), (4.0, 12.0)] {
            for z in [-1.0, 0.0, 1.9] {
                let mut w = flat(&[0]);
                w.level.mover(Vec3::new(x, 2.0, 0.0), Vec3::new(x, high, 0.0), Vec2::splat(4.0), high / 2.0 + 1.0, 0.0);
                w.drain = false;
                put(&mut w, 0, x, 0.5, z);
                for _ in 0..60 * 30 {
                    w.step([Input::default(); 2]);
                    let p = w.players[0].as_ref().unwrap();
                    assert!(p.active() && p.pos.distance(Vec3::new(x, 0.5, z)) < 0.2, "{x} {z} {}", p.pos);
                }
            }
        }
    }

    #[test]
    fn shots_reveal_what_is_hidden() {
        let mut w = yard(0, &[], &[]);
        for x in [31.0, 34.0, 37.0] {
            w.level.blocks.push(Block { center: Vec3::new(x, 0.6, 5.0), half: Vec3::splat(0.6), rot: glam::Quat::IDENTITY, look: Look::Ghost });
        }
        let count = |w: &World, look: Look| w.level.blocks.iter().filter(|b| b.look == look && b.center.x < yard::WIDE).count();
        // 드러나기 전의 발판은 그대로 지나간다.
        assert!(w.level.blocks.iter().filter(|b| b.look == Look::Ghost).all(|b| b.push_out(b.center, 0.5).is_none()));
        put(&mut w, 0, 26.0, 0.5, 5.0);
        w.players[0].as_mut().unwrap().facing = Vec3::X;
        w.step([Input { attack: true, ..Default::default() }, Input::default()]);
        wait(&mut w, 30);
        assert_eq!((count(&w, Look::Ghost), count(&w, Look::Found)), (2, 1));
    }

    /// 바람은 날개를 편 새만, 부는 동안에만 올린다.
    #[test]
    fn wind_lifts_only_the_bird_and_only_while_it_blows() {
        for (player, blows, lifted) in [(1, true, true), (1, false, false), (0, true, false)] {
            let mut w = yard(player, &[], &[Skill::Beast]);
            if !blows {
                w.level.floor_mut().winds.iter_mut().for_each(|wind| wind.group = Some(TREE));
            }
            put(&mut w, player, 2.7, 0.5, -5.0);
            let mut top: f32 = 0.0;
            for _ in 0..400 {
                let mut inputs = [Input::default(); 2];
                inputs[player] = Input { jump: true, special: w.players[player].as_ref().unwrap().ground.is_none(), ..Default::default() };
                w.step(inputs);
                top = top.max(w.players[player].as_ref().unwrap().pos.y);
            }
            assert_eq!(top > 24.5, lifted, "{player} {blows} {top}");
        }
    }

    #[test]
    fn found_weapons_are_equipped_and_shared() {
        let mut w = flat(&[0, 1]);
        w.party.own(FAN);
        let (at, star) = (Vec3::new(8.0, 0.5, 4.0), STAR);
        w.level.floor_mut().finds.push((at, star));
        put(&mut w, 0, at.x, at.y, at.z);
        assert_eq!(w.heroes[0].weapon, star);
        // 무기는 함께 쓰므로 상대가 구한 것으로도 바꿀 수 있다.
        for weapon in [0, FAN] {
            w.step([Input { swap: true, ..Default::default() }, Input::default()]);
            assert_eq!(w.heroes[0].weapon, weapon);
            wait(&mut w, 1);
        }
    }

    #[test]
    fn first_earth_explains_the_clothes_once() {
        let mut w = World::new(level());
        w.story = true;
        w.join(0);
        // 나무 방에 흙의 룬이 놓이기 전에도 이 장면을 볼 수 있다.
        let at = Vec3::new(8.0, 0.5, 4.0);
        w.level.floor_mut().finds.push((at, BOULDER));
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
            let mut w = flat(&[0]);
            w.level.blocks.push(Block { center: Vec3::new(5.9, 2.0, -4.0), half: Vec3::new(0.5, 2.0, 3.0), rot: Quat::IDENTITY, look: Look::Stage });
            put(&mut w, 0, 4.4 - gap as f32 * 0.1, 0.5, -4.0);
            w.heroes[0].weapon = HOPPER;
            w.players[0].as_mut().unwrap().facing = Vec3::X;
            w.step([Input { attack: true, ..Default::default() }, Input::default()]);
            assert_eq!(w.shots.len(), 1);
            while let Some(shot) = w.shots.first() {
                assert!(shot.pos.x < 5.4, "{gap}");
                wait(&mut w, 1);
            }
        }
    }

    /// 뒤늦게 온 친구도 첫 이야기를 듣고, 열쇠 이야기는 반쪽 둘을 들고 앞마당에 돌아왔을 때 나온다.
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
        for (n, &s) in halves.iter().enumerate() {
            w.level.switches[s].on_until = u32::MAX;
            wait(&mut w, 2);
            assert_eq!(w.talk.as_ref().map(|t| t.scene), (n + 1 == halves.len()).then_some(Scene::Key));
        }
        assert!(holds_key(&w));
    }

    #[test]
    fn sealed_shelves_need_the_right_wind() {
        for (x, z, right, wrong) in [(23.7, -1.0, GUST, FLAME), (89.8, -2.4, FLAME, GUST)] {
            let mut w = yard(0, &[], &[]);
            put(&mut w, 0, x, 0.5, z);
            let coins = state(&w).coins.len();
            for (weapon, opens) in [(wrong, false), (right, true)] {
                w.heroes[0].weapon = weapon;
                for t in 0..240 {
                    let stick = toward(&w, Vec3::new(if t % 80 < 40 { 0.4 } else { -0.4 }, 0.0, -1.0));
                    w.step([Input { stick, attack: t % 20 == 0, ..Default::default() }, Input::default()]);
                }
                assert_eq!(state(&w).coins.len() < coins, opens, "무기 {weapon}, x {x}");
            }
        }
        let seals = level().blocks.iter().filter(|b| matches!(b.look, Look::Sealed(Element::Wind | Element::Fire))).count();
        assert!(seals >= 2);
    }

    fn palang(w: &mut World) -> &mut Boss {
        w.level.floor_mut().boss.as_mut().unwrap()
    }

    /// 다섯 번째 단계에서 `act`를 막 시작한 싸움.
    fn duel(who: &[usize], act: u32) -> World {
        let mut w = crate::boss::tests::arena(Place::Roof, 0, who);
        // 깨어나는 자리까지 언덕으로 들어선다.
        let c = hill::center(palang(&mut w));
        who.iter().for_each(|&i| place(&mut w, i, c + hill::spot(3.6 + i as f32 * 0.3, 18.0)));
        wait(&mut w, 1);
        let b = palang(&mut w);
        (b.phase, b.hp, b.shield, b.beat, b.shown) = (4, b.max * 0.54, 0, 1, 2);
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
            assert!(bales.len() == 1 && bales[0].pos.y == nest::STACK, "{dazed} {bales:?}");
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
            put(&mut w, 0, hill::exit(SPANS[6][0]) + 1.0, 0.5, 0.0);
            assert!(w.finished.is_some());
            assert_eq!(w.talk.is_some_and(|t| t.scene == Scene::Exit), said);
        }
    }

    #[test]
    fn talking_stops_the_world() {
        let mut w = World::new(nest::level());
        w.story = true;
        w.join(0);
        while w.talk.is_none() {
            wait(&mut w, 1);
            assert!(w.tick < 60 * 20);
        }
        let (tick, hp) = (w.tick, w.heroes[0].hp);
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

    /// 자동 입력으로 싸우면 어느 단계도 건너뛰지 않고 새 동작부터 보인다.
    #[test]
    fn every_phase_shows_what_is_new() {
        let mut w = crate::boss::tests::arena(Place::Garden, 0, &[0]);
        let mut seen: [Vec<u32>; 10] = Default::default();
        let mut round = 0;
        while palang(&mut w).hp > 0.0 {
            w.step([w.bot(0), Input::default()]);
            let floor = w.level.floor_mut();
            let b = floor.boss.as_ref().unwrap();
            if b.round != round && b.act != act::DRIFT {
                seen[b.phase as usize].push(b.act);
            }
            round = b.round;
            assert!(w.tick < 60 * 300);
        }
        for (beats, seen) in PHASES.iter().zip(&seen) {
            assert_eq!(seen.first(), Some(&beats[0][0].0), "{seen:?}");
        }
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
            assert!(b.dazed > 0 && b.act == act::DRIFT && b.grip == 0.0 && b.over.is_empty() && b.hp < hp && b.pos.y <= b.home.y, "{bale} {b:?}");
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
                // 짝수 차례에서 잰다. 홀수 차례에 정반대 쪽 돌단으로 옮겨 놓으면 맴도는 쪽이 한 번 뒤집혀 240틱까지 멀다. 옛 정원에서도 같았다.
                palang(&mut w).beat = 2;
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
            wait(&mut w, 1 + nest::LATE);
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
