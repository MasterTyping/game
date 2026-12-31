//! 당목의 무대(구역 5, y 0). 큰 문 앞마당에 누운 시계판과 당목의 싸움이다.
//!
//! 판과 동작은 태엽 탑의 것(`clock::face`, `clock::attack`)을 그대로 쓰고 셋을 얹는다: 제 차례(`PHASES`), 새 동작 「세기」(`COUNT`), 둘의 틈(기둥에 박힌 동안 짝이 발판을 밟으면 청동판이 뜯긴다).

use std::sync::LazyLock;

use glam::Vec3;

use super::{AXIS, DIAL, IN, SPANS, line, turn};
use crate::arena::Stage;
use crate::boss::{Arena, Beat, Boss, HazardKind, PropKind};
use crate::camera::{Shot, View, Way};
use crate::castle::Place;
use crate::clock::{self, CRASH, act, face};
use crate::level::{Level, Look};
use crate::rooms::Bot;
use crate::rpg::Event;
use crate::{Input, World};

/// 이 방의 장치가 기억하는 것.
#[derive(Clone, Default, Debug)]
pub struct Works {
    /// 기둥마다 가죽이 터진 틱. 그 뒤로 그 종은 소리를 낸다.
    pub burst: [Option<u32>; 4],
    /// 기둥마다 마지막으로 들이받힌 틱. 종이 흔들린다.
    pub struck: [Option<u32>; 4],
    /// 두 통나무가 마지막으로 테를 친 틱. 서쪽과 동쪽이다.
    pub logs: [Option<u32>; 2],
    /// 지난 틱에 비틀거리던 틱과, 서 있던 발판의 자리. 판이 뜯겼는지 가려낸다.
    dazed: u32,
    plates: Vec<Vec3>,
}

/// 시계판의 반지름과 현관의 반폭. `clock::face`와 같다.
pub const RIM: f32 = face::RIM;
pub const PORCH: f32 = face::PORCH[1];
/// 켤 것이 없는 무리라 늘 켜져 있다. 이기고 등롱의 상을 읽으면 층이 끝난다.
const END: usize = usize::MAX;

/// 가운데의 여섯 쪽 가운데 넷을 부르고, 부르지 못한 두 쪽만 남기고 태운다.
pub const COUNT: u32 = 11;
/// 가운데로 뛰기 전에 웅크리는 틱, 내려앉는 틱, 첫 쪽을 부르는 틱, 부르는 사이.
pub const LEAP: u32 = 26;
pub const LAND: u32 = 62;
pub const CALL: u32 = 84;
pub const GAP: u32 = 25;
/// 넷째를 부른 뒤 타기까지, 타는 동안.
pub const STOKE: u32 = 75;
const BURN: u32 = 42;
/// 한 번 세는 데 걸리는 틱.
pub const TALLY: u32 = CALL + GAP * 3 + STOKE + BURN + 24;
/// 당목이 선 한가운데. 타지 않지만 그의 몸이 있다.
pub const HOLE: f32 = 1.6;

/// 단계마다 하는 동작들. 새로 보이는 것이 맨 앞이다. 판을 조인 다음은 늘 들이받기라, 기둥에 박으면 짝이 판을 뜯을 틈이 난다. 놓쳐도 한 동작 걸러 다시 들이받는다.
pub(crate) const PHASES: [&[Beat]; 10] = [
    &[&[(act::CHARGE, 1)], &[(act::HOP, 1)], &[(act::CHARGE, 2)], &[(act::SPIT, 1)], &[(act::HOP, 1)], &[(act::DIZZY, 1)]],
    &[&[(act::TONGUE, 1)], &[(act::CHARGE, 2)], &[(act::HOP, 1)], &[(act::TONGUE, 2)], &[(act::SPIT, 1)], &[(act::DIZZY, 1)]],
    &[&[(act::BOMBS, 1)], &[(act::CHARGE, 2)], &[(act::HOP, 2)], &[(act::TONGUE, 1)], &[(act::BOMBS, 1)], &[(act::DIZZY, 1)]],
    &[&[(act::CLAD, 1)], &[(act::CHARGE, 2)], &[(act::SPIT, 2)], &[(act::CHARGE, 2)], &[(act::TONGUE, 2)], &[(act::DIZZY, 1)]],
    &[&[(act::PENDULUM, 1)], &[(act::SPIT, 1), (act::PENDULUM, 1)], &[(act::CLAD, 1)], &[(act::CHARGE, 2)], &[(act::HOP, 2)], &[(act::CHARGE, 2)]],
    &[&[(act::CHARGE, 2), (act::BOMBS, 1)], &[(act::BOMBS, 1), (act::PENDULUM, 1)], &[(act::CLAD, 1)], &[(act::CHARGE, 2)], &[(act::DIZZY, 1)]],
    // 바깥 네 조각이 떨어지고 바늘이 다리가 된다.
    &[&[(act::GEARS, 1)], &[(act::TONGUE, 1), (act::GEARS, 1)], &[(act::HOP, 2)], &[(act::CLAD, 1)], &[(act::CHARGE, 2)], &[(act::BOMBS, 1)], &[(act::CHARGE, 2)]],
    &[&[(COUNT, 1)], &[(act::CHARGE, 3)], &[(act::SPIT, 2)], &[(act::HOP, 2)], &[(act::GEARS, 1)], &[(COUNT, 1)], &[(act::TONGUE, 2)]],
    &[&[(act::CHARGE, 2), (act::PENDULUM, 1)], &[(act::CLAD, 1)], &[(act::CHARGE, 2)], &[(COUNT, 1)], &[(act::BOMBS, 2)], &[(act::TONGUE, 2)]],
    // 두 번째로 세다가 다섯에서 말이 끊긴다.
    &[&[(act::SPIT, 2), (act::GEARS, 1)], &[(act::CHARGE, 3)], &[(act::TONGUE, 2), (act::BOMBS, 1)], &[(act::HOP, 3)], &[(COUNT, 2)], &[(act::DIZZY, 1)]],
];

/// 박힌 채 묶였을 때 청동판이 한 틱에 닳는 만큼. 45틱이면 다 뜯긴다.
const TORN: f32 = 3.2;
/// 방의 서쪽 끝에서 이만큼 들어서면 당목이 돌아선다. 현관의 이정표에서는 아직 등을 돌리고 세고 있고, 도는 판에 몇 걸음 올라서야 듣는다.
pub(crate) const WAKE: f32 = 12.0;
/// 들이받아 박힌 자리에서 기둥의 가운데까지. 몸과 기둥과 한 걸음이다.
const NEAR: f32 = 1.5 + face::PILLAR[1] + 1.2;

pub static LINES: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| vec![line(vec![AXIS[DIAL] - Vec3::X * 37.6, AXIS[DIAL] - Vec3::X * 20.0, AXIS[DIAL]])]);
pub static ROAD: LazyLock<&'static [Vec3]> = LazyLock::new(|| &LINES[0][0]);

/// 문을 등지고 선 자리의 화면. 물러설 데가 탑까지 8밖에 없다.
const SHOT: Shot = Shot { back: 8.0, up: 4.4, ahead: 6.0, aim: 0.6, ..IN };

pub(crate) fn camps() -> Vec<Vec3> {
    vec![AXIS[DIAL] - Vec3::X * 30.5]
}

pub(crate) fn lanterns() -> Vec<Vec3> {
    vec![AXIS[DIAL] + Vec3::new(-34.0, 0.0, 4.9)]
}

pub(crate) fn lamps() -> Vec<Vec3> {
    [(-36.8, -4.9), (-31.0, -5.2), (-31.0, 5.2)].map(|(x, z)| AXIS[DIAL] + Vec3::new(x, 0.0, z)).into()
}

pub(crate) fn level(l: &mut Level) {
    let axis = AXIS[DIAL];
    let v = Vec3::new;
    let (fruits, reveals) = (l.fruits.len(), l.floor_mut().reveals.len());
    face::build(l, SPANS[DIAL][0]);
    // 옛 무대의 동쪽 난간은 나갈 문이 없는 여기서는 까닭이 없다. 마지막 여섯 상자의 앞 셋이다.
    let n = l.blocks.len();
    l.blocks.drain(n - 6..n - 3);
    let east = l.blocks.iter_mut().rev().find(|b| b.look == Look::Unseen && b.half.y > 32.0 && b.center.x > axis.x + face::RIM + 5.0).expect("판의 둘레");
    east.center.x -= face::PORCH[0];
    l.fruits.truncate(fruits);
    // 나온 탑. 눈이 그 속으로 물러나지 않게 막는다.
    l.wall(axis + v(-62.0, -2.0, -23.0), axis + v(-39.0, 45.0, 23.0), Look::Stage);
    let floor = l.floor_mut();
    floor.last = Some(END);
    floor.reveals.truncate(reveals);
    floor.stage.rest = 9;
    if let Some(b) = &mut floor.boss {
        // 등을 돌리고 다리 쪽을 보며 세고 있다.
        (b.kind, b.facing) = (Place::Belfry, Vec3::X);
    }
    let [west, east] = SPANS[DIAL];
    l.shot(v(west - 6.0, -12.0, -60.0), v(east + 6.0, 90.0, 60.0), View::Chase { way: Way::Hub(axis + Vec3::X * 24.0), shot: SHOT });
}

/// 세는 차례의 `n`번째(0부터 5)에 부르는 쪽의 각(도). 뒤의 둘은 부르지 못한다.
/// 부르지 못한 둘은 마주 보고 있어서, 어디에 서 있든 바로 옆쪽이거나 제 쪽이다. 맨 먼저 부르는 데가 겨눈 사람의 쪽이다.
pub fn sextant(b: &Boss, n: usize) -> f32 {
    // 부른 수로 도는 쪽을 바꾼다. 바로 옆의 빈 쪽이 늘 같은 손 쪽이 아니다.
    let way = if b.nets.is_multiple_of(2) { 1.0 } else { -1.0 };
    [0.0, -1.0, 2.0, 3.0, 1.0, 4.0][n] * 60.0 * way + super::polar(DIAL, b.mark - b.home + AXIS[DIAL])[1]
}

/// 세는 동안의 때: (몇 번째 세는지, 그 안의 틱).
pub fn tally(b: &Boss) -> (u32, u32) {
    if b.ticks < TALLY { (0, b.ticks) } else { (1 + (b.ticks - TALLY) / (TALLY - LAND), LAND + (b.ticks - TALLY) % (TALLY - LAND)) }
}

/// 가운데로 뛰어가 땅을 네 번 친다. 칠 때마다 한 쪽이 달아오르고, 넷이 함께 탄다.
fn count(b: &mut Boss, a: &mut Arena) {
    let center = a.stage.center.unwrap_or_default();
    let ground = a.stage.land(center, 0.0).y + clock::SIT;
    let (turn_no, t) = tally(b);
    if turn_no >= b.level {
        b.act(act::SIT);
        return;
    }
    if t < LEAP {
        b.face(if (center - b.pos).with_y(0.0).length() > 1.0 { center } else { a.nearest(b.pos) });
        b.mark = center.with_y(ground - clock::SIT);
    } else if t <= LAND {
        let part = |t: u32| (t - LEAP) as f32 / (LAND - LEAP) as f32;
        // 멀리서 올수록 높이 뛴다.
        let far = (center - b.pos).with_y(0.0).length() / (1.0 - part(t)).max(1.0 / 36.0);
        let next = b.pos.lerp(center.with_y(b.pos.y), 1.0 / (LAND + 1 - t) as f32);
        b.pos = next.with_y(ground + (far * 0.7).min(14.0) * part(t) * (1.0 - part(t)));
    } else {
        b.pos = center.with_y(ground);
    }
    if t == CALL - 12 {
        let prey = a.nearest(b.pos);
        b.face(prey);
        // 판에 새긴 쪽에 맞춘다. 첫 쪽의 자리는 `mark`가 기억한다.
        let first = (super::polar(DIAL, prey - center + AXIS[DIAL])[1] / 60.0).round() * 60.0;
        b.mark = center + turn(first) * Vec3::X * 4.0;
        b.nets += 1;
    }
    let called = t.saturating_sub(CALL) / GAP;
    if t >= CALL && (t - CALL).is_multiple_of(GAP) && called < 4 {
        let way = turn(sextant(b, called as usize)) * Vec3::X;
        b.facing = way;
        let wait = GAP * (3 - called) + STOKE;
        a.sector(center, way * RIM, HOLE, wait, wait + BURN);
    }
}

/// 들이받으려던 기둥에 모자랄 때 더 내딛는 거리.
pub(crate) const STRETCH: f32 = 2.5;
/// 첫 단계에서 기둥 쪽으로 고개를 돌리는 한계(코사인). 35도다.
const LEANING: f32 = 0.82;

/// 기둥은 고리에 실려 돈다. 길이 기둥에 닿는다고 금빛으로 알렸으면, 기둥이 간 만큼 고개를 돌려 그 말을 지킨다.
fn steer(b: &mut Boss, a: &Arena) {
    let (ready, left) = clock::charge(b);
    let (end, crash) = clock::lane(b, a.stage, b.pos);
    if ready == 0.0 || left == 0.0 {
        return;
    }
    let way = |p: Vec3| (p - b.pos).with_y(0.0).normalize_or(b.facing);
    // 한 뼘 모자라게 멎을 기둥이면 마저 내딛는다. 달리는 동안 기둥이 물러나도 금빛 길은 끝까지 맞다.
    let short = |p: Vec3| (p - b.pos).with_y(0.0).length() - face::PILLAR[1] - 1.8 - left;
    let ahead = |p: &&(Vec3, f32)| way(p.0).dot(b.facing) > 0.9 && b.facing.cross(p.0 - b.pos).y.abs() < p.1 + 1.5 && short(p.0) < STRETCH;
    if let Some(post) = a.stage.posts.iter().find(ahead).filter(|_| ready == 1.0) {
        b.facing = way(post.0);
        // 이미 달리고 있고 닿을 길이 있을 때만 내딛는다. 땅이 끊겨 못 가는데 때를 늦추면 끝에서 헛걸음만 한다.
        b.ticks -= u32::from(left < clock::RUN && short(post.0) > 0.0 && clock::lane(b, a.stage, b.pos).1);
        return;
    }
    if !crash {
        // 첫 단계에서는 가까운 기둥 쪽으로 치우쳐 겨눈다. 들이받으면 박힌다는 것을 일찍 한 번 본다.
        let near = a.stage.posts.iter().filter(|p| short(p.0) < STRETCH).map(|p| way(p.0)).max_by(|x, y| x.dot(b.facing).total_cmp(&y.dot(b.facing)));
        if let Some(near) = near.filter(|n| b.phase == 0 && ready < 1.0 && n.dot(b.facing) > LEANING) {
            b.facing = b.facing.lerp(near, 0.15).normalize();
        }
        return;
    }
    let center = a.stage.center.unwrap_or_default();
    if let Some(n) = a.stage.post(end + b.facing * 0.5, 1.5) {
        let post = a.stage.posts[n].0;
        let was = center + glam::Quat::from_rotation_y(-face::TURN[1] * crate::DT) * (post - center);
        b.facing = glam::Quat::from_rotation_arc(way(was), way(post)) * b.facing;
    }
}

/// 솟은 고리에 둘러싸인 가운데 판에 있는지.
fn sunk(b: &Boss, a: &Arena) -> bool {
    face::RAISED.contains(&a.stage.phase) && (b.pos - a.stage.center.unwrap_or_default()).with_y(0.0).length() < face::HUB
}

/// 앞이 턱이나 낭떠러지면 달리기를 그치고 발을 버틴다. 박히는 것은 종 기둥뿐이다.
fn brake(b: &mut Boss, a: &Arena) {
    let (ready, left) = clock::charge(b);
    let next = b.pos + b.facing * 0.5;
    if ready < 1.0 || left == 0.0 || a.stage.post(next, 1.5).is_some() || !clock::blocked(a.stage, b.pos, b.facing) && a.stage.inside(next, 1.5) {
        return;
    }
    while clock::charge(b).1 > 0.0 {
        b.ticks += 1;
    }
}

/// 뛰어 내릴 자리를 고친다. 가운데에서는 솟은 고리 위로 오르되 사람을 비키고, 종 기둥에는 겹쳐 내리지 않는다.
fn perch(b: &mut Boss, a: &Arena) {
    if sunk(b, a) {
        let center = a.stage.center.unwrap_or_default();
        let way = (a.nearest(b.pos) - center).with_y(0.0).normalize_or(b.facing);
        let spots = [0.0, 40.0, -40.0, 80.0, -80.0, 120.0].map(|by| center + turn(by) * way * 12.5);
        let free = |at: &Vec3| a.prey.iter().all(|p| (p - at).with_y(0.0).length() > 4.5);
        let at = spots.into_iter().find(free).unwrap_or(spots[5]);
        b.mark = a.stage.land(at + Vec3::Y * 4.0, 2.0);
    }
    if let Some(n) = a.stage.post(b.mark, 1.5) {
        let post = a.stage.posts[n].0;
        b.mark = a.stage.land(post.with_y(b.pos.y) + (b.pos - post).with_y(0.0).normalize_or(b.facing) * 5.0, 2.0);
    }
}

/// 째깍의 동작에 「세기」를 더하고, 통통 뛰는 대신 걷는다.
pub(crate) fn attack(b: &mut Boss, a: &mut Arena) {
    let act = b.act;
    perform(b, a);
    // 앞 단계에서 하던 동작이 끝난 것은 세지 않는다.
    if b.beat > 0 && (act != act::SIT && b.act == act::SIT || act == act::CHARGE && b.dazed > 0) {
        b.shown = 2;
    }
}

fn perform(b: &mut Boss, a: &mut Arena) {
    if b.act == COUNT {
        clock::machines(a);
        clock::armor(b, a);
        // 사슬에 묶이면 뛰지 못한다.
        if b.dazed == 0 && b.chain.is_some() && b.ticks < LEAP {
            b.act(act::SIT);
        } else if b.dazed == 0 {
            count(b, a);
        }
        return;
    }
    if b.act == act::CHARGE && b.dazed == 0 {
        if b.ticks == 1 && b.chain.is_none() && sunk(b, a) {
            // 솟은 고리에 둘러싸여 있으면 고리 위로 먼저 뛰어올라, 기둥이 보이는 데서 들이받는다.
            b.act(act::HOP);
            b.over.clear();
            (b.level, b.beat) = (1, b.beat.saturating_sub(1));
        } else {
            steer(b, a);
            brake(b, a);
        }
    }
    let from = b.pos;
    // 판을 조인 동안에는 종을 지키느라 종 곁의 사람부터 쫓는다. 하나가 기둥에서 꾀고 하나가 발판을 맡을 수 있다.
    let bell = |p: &Vec3| a.stage.post(*p, 4.0).is_some();
    let ringer = a.prey.iter().copied().find(bell).filter(|_| b.guard && matches!(b.act, act::SIT | act::CHARGE | act::HOP));
    let prey = ringer.map(|p| std::mem::replace(&mut a.prey, vec![p]));
    clock::attack(b, a);
    if let Some(prey) = prey {
        a.prey = prey;
    }
    if b.act == act::HOP && b.ticks < act::LEAP {
        perch(b, a);
    }
    if b.act == act::SIT {
        // 큰 몸은 미끄러지지 않는다. 뛰던 틱의 반쯤만 나아가고 발은 땅에 둔다.
        let ground = a.stage.land(b.pos, 0.0).y + clock::SIT;
        let step = (b.pos - from).with_y(0.0) * 0.55;
        b.pos = (from + step).with_y(if from.y > ground + 0.3 { from.y - 0.25 } else { ground });
    }
}

/// 기둥에 박혀 있는 동안에도 청동판은 물려 있다. 그때 짝이 발판을 밟으면 한 번에 뜯긴다.
pub(crate) fn slump(b: &mut Boss, a: &mut Arena) {
    let stuck = b.dazed > 0;
    if b.dazed == 1 && b.shown < 2 && b.beat > 0 {
        // 새 동작을 보이다 말았으면 그것부터 한 번 더 한다.
        b.shown += 1;
        b.beat = b.shown - 1;
    }
    // 기둥에 박힌 동안은 들이받던 채다. 그림이 이것을 보고 매달린 자세로 그린다.
    let hung = b.act == act::CHARGE && b.dazed > 1 && a.stage.post(b.pos, NEAR - face::PILLAR[1]).is_some();
    if hung {
        b.act = act::SIT;
    }
    clock::slump(b, a);
    if hung {
        b.act = act::CHARGE;
    }
    a.hazards.retain(|h| h.kind != HazardKind::Flame);
    if stuck && a.count(PropKind::Plate) > 0 {
        if a.props.iter().any(|p| p.kind == PropKind::Plate && p.down > 0) {
            a.props.iter_mut().filter(|p| p.kind == PropKind::Plate).for_each(|p| p.hp += TORN);
        }
        clock::armor(b, a);
    }
}

/// 종 기둥으로 달리거나 박혀 있으면, 그 줄을 옆에서 보는 쪽. `now`에서 덜 도는 쪽이다.
pub(crate) fn beside(b: &Boss, stage: &Stage, now: Vec3) -> Option<Vec3> {
    let hits = b.act == act::CHARGE && (b.dazed > 0 || clock::charge(b).0 > 0.0 && clock::charge(b).1 > 0.0 && clock::lane(b, stage, b.pos).1);
    let side = b.facing.cross(Vec3::Y);
    hits.then(|| if side.dot(now) < 0.0 { -side } else { side })
}

/// 자동 입력이 싸우며 할 일. 부른 쪽에서 나와 부르지 못한 쪽으로 간다.
pub(crate) fn aid(w: &World, i: usize, boss: &Boss) -> Option<(Vec3, bool)> {
    let (p, floor) = (w.players[i].as_ref()?, w.level.floor.as_ref()?);
    let hot = |at: Vec3| floor.hazards.iter().any(|h| h.kind == HazardKind::Flame && h.tile(at) < 0.8);
    if floor.hazards.iter().any(|h| h.kind == HazardKind::Flame) {
        let center = floor.stage.center?;
        let far = (p.pos - center).with_y(0.0).length().clamp(6.0, 14.0);
        let free = (0..72).map(|k| center + turn(k as f32 * 5.0) * Vec3::X * far).filter(|&at| !hot(at) && [4, 5].iter().any(|&n| super::between(sextant(boss, n), super::polar(DIAL, at)[1]) < 18.0));
        return free.min_by(|a, b| a.distance(p.pos).total_cmp(&b.distance(p.pos))).map(|at| (at.with_y(p.pos.y), false)).filter(|(at, _)| hot(p.pos) || (*at - p.pos).with_y(0.0).length() > 3.0);
    }
    // 청동판을 조였으면 기둥 뒤에 서서 들이받기를 기다린다. 둘이면 2P가 꾄다.
    if boss.guard && boss.dazed == 0 && !matches!(boss.act, act::CHARGE | act::GEARS) && (w.solo() || i == 1) && !floor.props.iter().any(|q| q.kind == PropKind::Gear) {
        let near = floor.stage.posts.iter().map(|t| t.0).min_by(|a, b| a.distance(p.pos).total_cmp(&b.distance(p.pos)))?;
        let at = near + (near - boss.pos).with_y(0.0).normalize_or(Vec3::X) * 3.0;
        if (at - p.pos).with_y(0.0).length() > 1.5 {
            return Some((at, false));
        }
    }
    clock::aid(w, i, boss)
}

/// 무대에서 난 일을 알린다. 들이받힌 종, 테를 친 통나무, 땅을 치는 망치, 뜯긴 판.
pub(crate) fn step(w: &mut World) {
    let tick = w.tick;
    let floor = w.level.floor_mut();
    let Some(b) = floor.boss.clone() else { return };
    // 망치로 판을 치며 세는 동안에는 판이 멎는다. 고른 쪽에 서 있으면 실려 나가지 않는다. 이기면 일이 끝나 멎는다.
    floor.stage.still = b.hp <= 0.0 || b.awake && b.dazed == 0 && b.act == COUNT && b.ticks >= CALL;
    if b.hp <= 0.0 && let Some(center) = floor.stage.center {
        // 홈에 걸쳐 무릎을 꿇지 않게 가까운 바닥으로 옮긴다.
        let out = (b.pos - center).with_y(0.0);
        let edge = [face::HUB, face::INNER].into_iter().map(|e| out.length() - e).find(|by| by.abs() < 2.0);
        if let (Some(by), Some(b)) = (edge, &mut floor.boss) {
            b.pos += out.normalize_or(Vec3::X) * (2.0 - by.abs()).min(0.05) * by.signum();
        }
    }
    let (stage, works) = (&floor.stage, &mut floor.belfry.dial);
    let mut cues: Vec<(u8, Vec3)> = vec![];
    if !b.awake {
        *works = Works::default();
    }
    if b.dazed > works.dazed && works.dazed == 0 && b.dazed + 1 >= CRASH
        && let Some(n) = stage.posts.iter().position(|(at, _)| (*at - b.pos).with_y(0.0).length() < NEAR)
    {
        works.struck[n] = Some(tick);
        works.burst[n].get_or_insert(tick);
        floor.belfry.rung = true;
        cues.push((n as u8, stage.posts[n].0 + Vec3::Y * 3.4));
    }
    let works = &mut floor.belfry.dial;
    works.dazed = b.dazed;
    for h in floor.hazards.iter().filter(|h| h.ticks == 1) {
        match h.kind {
            // 폭탄의 짧은 물결은 옆으로 뻗은 폭이 좁다.
            HazardKind::Wave if h.life > clock::BURST.1 => {
                works.logs[usize::from(h.vel.x < 0.0)] = Some(tick);
                cues.push((4, h.pos));
            }
            HazardKind::Flame => cues.push((5, b.pos + b.facing * 2.4 - Vec3::Y * 1.2)),
            _ => {}
        }
    }
    if let Some(h) = floor.hazards.iter().find(|h| h.kind == HazardKind::Flame && h.ticks == h.wait) {
        cues.push((6, h.pos));
    }
    let plates: Vec<Vec3> = floor.props.iter().filter(|p| p.kind == PropKind::Plate).map(|p| p.pos).collect();
    if plates.is_empty() && !works.plates.is_empty() && b.dazed > CRASH && b.hp > 0.0 {
        cues.push((7, b.pos));
    }
    works.plates = plates;
    for (n, at) in cues {
        w.notify(Event::Cue(8 * DIAL as u8 + n), at);
    }
}

pub(crate) fn bot(w: &World, i: usize) -> Option<Input> {
    let (p, floor) = (w.players[i].as_ref()?, w.level.floor.as_ref()?);
    let b = floor.boss.as_ref()?;
    // 이긴 뒤에는 그 자리에서 층이 끝나기를 기다린다. 싸움은 `boss::fight`가 한다.
    Some(if b.hp <= 0.0 { Input::IDLE } else { Bot::new(w, i, p).walk(AXIS[DIAL]) })
}

/// 앞만 누르는 사람이 여기서 장치를 기다리는지. 무대에 올라서면 싸움이다.
#[cfg(test)]
pub(crate) fn waits(w: &World, _: usize) -> bool {
    w.level.floor.as_ref().is_some_and(|f| f.boss.as_ref().is_some_and(|b| b.awake))
}

/// 무대에 든 봇이 층을 끝내기까지 기다려 주는 틱.
#[cfg(test)]
pub(crate) const FIGHT: u32 = 60 * 400;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RADIUS;
    use crate::belfry::tests::{ALL, wake};
    use crate::boss::Hazard;
    use crate::boss::tests::{arena, follows_the_curve, leaves_a_way_out};

    const IDLE: [Input; 2] = [Input::IDLE; 2];

    fn boss(w: &mut World) -> &mut Boss {
        w.level.floor_mut().boss.as_mut().unwrap()
    }

    fn put(w: &mut World, i: usize, at: Vec3) {
        w.players[i].as_mut().unwrap().seat(at + Vec3::Y * RADIUS, Vec3::X);
    }

    /// `phase`단계의 당목이 가운데에서 막 `act`를 시작한 싸움. 사람은 서쪽에 있다.
    fn duel(who: &[usize], phase: u32, act: u32) -> World {
        let mut w = arena(Place::Belfry, 0, who);
        who.iter().for_each(|&i| put(&mut w, i, AXIS[DIAL] + Vec3::new(-11.0, 0.0, 4.0 * i as f32)));
        w.step(IDLE);
        let b = boss(&mut w);
        (b.phase, b.hp, b.shield) = (phase, b.max * (1.0 - phase as f32 * 0.1) - 1.0, 0);
        (b.pos, b.beat, b.shown) = (AXIS[DIAL] + Vec3::Y * clock::SIT, 1, 2);
        b.act(act);
        b.level = 1;
        w
    }

    fn flames(w: &World) -> Vec<Hazard> {
        w.level.floor.as_ref().unwrap().hazards.iter().filter(|h| h.kind == HazardKind::Flame).cloned().collect()
    }

    fn weight(act: u32) -> f32 {
        if act == COUNT { 3.0 } else { clock::weight(act) }
    }

    #[test]
    fn it_grows_harder_along_the_curve() {
        follows_the_curve(&PHASES, weight, 10);
    }

    #[test]
    fn the_dial_leaves_a_way_out() {
        leaves_a_way_out(Place::Belfry, |b| b.dazed == 0);
    }

    /// 어느 단계에서든 새 동작을 만나고, 첫 단계에서 한 번은 기둥에 박아 첫 종을 울린다. 청동판도 뜯는다.
    #[test]
    fn every_phase_shows_its_new_move_and_the_first_bell_rings_early() {
        for who in ALL {
            let mut w = arena(Place::Belfry, 0, who);
            let (mut seen, mut ticks, mut hits, mut torn, mut rung) = (vec![vec![]; 10], [0; 10], [0; 10], [0; 2], None);
            while boss(&mut w).hp > 0.0 {
                let b = boss(&mut w).clone();
                let phase = b.phase as usize;
                ticks[phase] += 1;
                seen[phase].push(b.act);
                let hp = w.heroes.each_ref().map(|h| h.hp);
                w.step([w.bot(0), w.bot(1)]);
                hits[phase] += (0..2).filter(|&i| w.heroes[i].hp < hp[i] - 5.0).count();
                torn[usize::from(b.dazed > 0)] += w.notices.iter().filter(|n| n.tick + 1 == w.tick && n.event == Event::Cue(47)).count();
                if w.level.floor_mut().belfry.rung && rung.is_none() {
                    rung = Some(phase);
                }
                assert!(w.tick < FIGHT, "{who:?} {phase}");
            }
            println!("{who:?} 단계마다 {:?}초, 맞음 {hits:?}, 뜯은 판(그냥, 박힌 동안) {torn:?}, 첫 종 {rung:?}단계", ticks.map(|t| t / 60));
            for (n, beats) in PHASES.iter().enumerate() {
                assert!(seen[n].contains(&beats[0][0].0), "{who:?} {n}");
            }
            assert!(rung <= Some(1) && rung.is_some() && torn[1] > 0, "{who:?} {rung:?} {torn:?}");
        }
    }

    /// 기둥에 박힌 동안에는 스스로 풀려나기 전에 판이 뜯긴다. 둘이면 짝이 45틱쯤 서 있으면 되고, 혼자면 꾀어 박은 뒤 달려가 밟아도 된다.
    #[test]
    fn the_plates_tear_while_he_is_stuck() {
        for who in ALL {
            let mut w = duel(who, 3, act::CLAD);
            (0..80).for_each(|_| w.step(IDLE));
            let plate = w.level.floor_mut().props.iter().find(|p| p.kind == PropKind::Plate).unwrap().pos;
            assert!(boss(&mut w).guard);
            // 박힌 채로도 판은 물려 있다.
            boss(&mut w).daze(CRASH);
            w.step(IDLE);
            assert!(boss(&mut w).guard && !boss(&mut w).open());
            let runner = *who.last().unwrap();
            // 혼자면 기둥 앞에서 발판까지 9를 달려간다.
            let from = plate - Vec3::X * if who.len() == 1 { 9.0 } else { 0.0 };
            put(&mut w, runner, from.with_y(0.0));
            let mut torn = None;
            for t in 0..CRASH - 1 {
                let mut input = IDLE;
                let camera = w.cameras[runner];
                let to = (plate - w.players[runner].as_ref().unwrap().pos).with_y(0.0).clamp_length_max(1.0);
                input[runner].stick = glam::Vec2::new(to.dot(camera.right()), to.dot(camera.heading));
                w.step(input);
                if boss(&mut w).dazed > CRASH {
                    torn = Some(t);
                    break;
                }
            }
            println!("{who:?} {torn:?}틱");
            w.step(IDLE);
            assert!(torn.is_some() && boss(&mut w).open(), "{who:?}");
            assert!(w.notices.iter().any(|n| n.event == Event::Cue(47)));
        }
    }

    /// 판을 조였으면 가까운 짝을 두고 종 곁에 선 사람에게 들이받는다.
    #[test]
    fn clad_he_goes_for_the_one_by_the_bell() {
        let mut w = duel(&[0, 1], 3, act::CLAD);
        (0..80).for_each(|_| w.step(IDLE));
        let post = w.level.floor_mut().stage.posts[0].0;
        let way = (post - AXIS[DIAL]).with_y(0.0).normalize();
        boss(&mut w).pos = w.level.floor_mut().stage.land(post - way * 10.0 + Vec3::Y * 3.0, 1.0) + Vec3::Y * clock::SIT;
        boss(&mut w).act(act::CHARGE);
        for _ in 0..30 {
            let (at, post) = (boss(&mut w).pos, w.level.floor_mut().stage.posts[0].0);
            let near = w.level.floor_mut().stage.land(at - way * 4.0, 1.0);
            put(&mut w, 0, near);
            put(&mut w, 1, post + way * 3.0);
            w.step(IDLE);
        }
        let b = boss(&mut w).clone();
        assert!(b.guard && b.act == act::CHARGE && b.facing.dot(way) > 0.9, "{}", b.facing);
    }

    /// 장치를 하나도 쓰지 않고 맞히기만 해도 청동판은 언젠가 깨진다.
    #[test]
    fn plain_shots_break_the_plates() {
        let mut w = duel(&[0], 3, act::CLAD);
        (0..80).for_each(|_| w.step(IDLE));
        let broke = (0..200).any(|_| {
            let at = boss(&mut w).pos;
            w.strike_boss(10.0, None, at);
            w.step(IDLE);
            boss(&mut w).dazed > CRASH
        });
        assert!(broke && !boss(&mut w).guard);
    }

    /// 부르지 못한 두 쪽은 끝까지 안전하고, 부른 네 쪽에 서 있으면 다친다. 넷은 함께 탄다.
    #[test]
    fn the_two_uncalled_parts_never_burn() {
        for n in 0..6 {
            let mut w = duel(&[0], 7, COUNT);
            // 가운데 판은 돌지 않는다.
            let mut hit = false;
            for t in 0..TALLY {
                if t > CALL {
                    let at = boss(&mut w).home.with_y(0.0) + turn(sextant(boss(&mut w), n)) * Vec3::X * 6.5;
                    put(&mut w, 0, at);
                }
                let hp = w.heroes[0].hp;
                w.step(IDLE);
                hit |= w.heroes[0].hp < hp - 5.0;
                assert!(!hit || t + 3 >= CALL + GAP * 3 + STOKE, "{n} {t}");
            }
            assert_eq!(hit, n < 4, "{n}");
        }
    }

    /// 어느 쪽에 서 있든 세는 것을 보고 걸어서 빈 쪽에 닿는다. 뛰지 않는다.
    #[test]
    fn anyone_can_walk_to_an_uncalled_part() {
        for (k, far) in (0..12).flat_map(|k| [5.0, 10.0, 16.0].map(|far| (k, far))) {
            let mut w = duel(&[0], 7, COUNT);
            put(&mut w, 0, AXIS[DIAL] + turn(k as f32 * 30.0 + 7.0) * Vec3::X * far);
            let hp = w.heroes[0].hp;
            while boss(&mut w).act == COUNT {
                let input = if flames(&w).len() < 2 { Input::IDLE } else { Input { jump: false, attack: false, ..w.bot(0) } };
                w.step([input, Input::IDLE]);
            }
            assert!(w.heroes[0].hp >= hp - 5.0, "{k} {far}");
        }
    }

    /// 망치는 땅을 치고 사람은 치지 않는다. 뛰어서 내리는 자리는 사람에게서 떨어져 있다.
    #[test]
    fn the_hammer_never_falls_on_a_person() {
        let mut w = duel(&[0], 0, act::HOP);
        put(&mut w, 0, AXIS[DIAL] - Vec3::X * 11.0);
        let hp = w.heroes[0].hp;
        (0..act::LAND + 1).for_each(|_| w.step(IDLE));
        let gap = (boss(&mut w).pos - w.players[0].as_ref().unwrap().pos).with_y(0.0).length();
        assert!(gap > 2.5 && w.heroes[0].hp >= hp - 0.1, "{gap}");
    }

    /// 땅이 끊겨도, 턱이 막아도 제자리에서 달리지 않는다. 금빛으로 알린 길의 끝에는 늘 종 기둥이 있다.
    #[test]
    fn a_charge_never_runs_on_the_spot() {
        for phase in [0, 3, 6, 7, 9] {
            let (mut posts, mut gold) = (0, 0);
            for k in 0..48 {
                let mut w = duel(&[0], phase, act::SIT);
                (0..260 + k * 11).for_each(|_| {
                    boss(&mut w).act(act::SIT);
                    w.step(IDLE);
                });
                let post = w.level.floor_mut().stage.posts[k % 4].0;
                let inward = (AXIS[DIAL] - post).with_y(0.0).normalize();
                let from = post + turn((k * 37 % 120) as f32 - 60.0) * inward * (5.0 + (k * 7 % 12) as f32);
                let from = w.level.floor_mut().stage.land(from + Vec3::Y * 3.0, 1.5);
                let b = boss(&mut w);
                (b.pos, b.beat, b.shown) = (from + Vec3::Y * clock::SIT, 1, 2);
                b.act(act::CHARGE);
                b.level = 1;
                put(&mut w, 0, post - inward * 3.0);
                let (mut still, mut total, mut told) = (0, 0, false);
                while boss(&mut w).act == act::CHARGE && boss(&mut w).dazed == 0 {
                    w.heroes[0].hp = 100.0;
                    let was = boss(&mut w).pos;
                    w.step(IDLE);
                    let b = boss(&mut w).clone();
                    let (ready, left) = clock::charge(&b);
                    let run = ready == 1.0 && left > 0.0 && b.dazed == 0;
                    if run {
                        told = clock::lane(&b, &w.level.floor_mut().stage, b.pos).1;
                    }
                    still = if run && (b.pos - was).with_y(0.0).length() < 0.03 { still + 1 } else { 0 };
                    total += 1;
                    assert!(still < 3 && total < 240, "{phase} {k} {still} {total}");
                }
                let hit = boss(&mut w).dazed > 0;
                w.step(IDLE);
                assert!(!hit || w.level.floor_mut().belfry.rung, "{phase} {k}");
                (posts, gold) = (posts + u32::from(hit), gold + u32::from(told && !hit));
            }
            println!("{phase}: 박힘 {posts}/48, 빗나간 금빛 {gold}");
            assert!(posts > 12 && gold == 0, "{phase} {posts} {gold}");
        }
    }

    /// 안쪽 고리가 솟은 동안 가운데에 있으면 고리 위로 뛰어오른 다음 들이받는다. 거기서는 기둥에 닿는다.
    #[test]
    fn he_climbs_the_ring_before_he_charges() {
        let mut w = duel(&[0], 3, act::SIT);
        let post = |w: &mut World| w.level.floor_mut().stage.posts[1].0;
        // 고리가 다 솟을 때까지 기다린다.
        (0..200).for_each(|_| {
            boss(&mut w).act(act::SIT);
            w.step(IDLE);
        });
        boss(&mut w).pos = AXIS[DIAL] + Vec3::Y * clock::SIT;
        boss(&mut w).act(act::CHARGE);
        let (mut leapt, mut t) = (false, 0);
        while boss(&mut w).dazed == 0 {
            let at = post(&mut w);
            if clock::charge(boss(&mut w)).0 == 0.0 || boss(&mut w).act != act::CHARGE {
                put(&mut w, 0, at + (at - AXIS[DIAL]).with_y(0.0).normalize() * 3.0);
            }
            w.heroes[0].hp = 100.0;
            w.step(IDLE);
            leapt |= boss(&mut w).act == act::HOP;
            t += 1;
            assert!(t < 900);
        }
        w.step(IDLE);
        assert!(leapt && w.level.floor_mut().belfry.rung);
    }

    /// 넷을 부르는 동안 판이 멎어, 빈 쪽에 한 번 들어선 사람은 가만히 서 있어도 타지 않는다.
    #[test]
    fn standing_still_in_an_uncalled_part_is_safe() {
        for (n, far, off) in [4, 5].into_iter().flat_map(|n| [7.0, 12.0, 16.0].into_iter().flat_map(move |far| [-24.0, 0.0, 24.0].map(|off| (n, far, off)))) {
            let mut w = duel(&[0], 7, COUNT);
            (0..CALL + 1).for_each(|_| w.step(IDLE));
            let at = AXIS[DIAL] + turn(sextant(boss(&mut w), n) + off) * Vec3::X * far;
            put(&mut w, 0, at);
            let hp = w.heroes[0].hp;
            while boss(&mut w).act == COUNT {
                w.step(IDLE);
            }
            assert!(w.heroes[0].hp >= hp - 5.0, "{n} {far} {off}");
        }
    }

    /// 들이받힌 기둥은 그대로 서 있고, 그 종은 그때부터 운다. 첫 종이 층의 종소리를 푼다.
    #[test]
    fn a_rammed_post_stays_and_its_bell_wakes() {
        let mut w = duel(&[0], 0, act::CHARGE);
        let mut hung = 0;
        for _ in 0..400 {
            let post = w.level.floor_mut().stage.posts[0].0;
            let from = boss(&mut w).pos;
            if clock::charge(boss(&mut w)).0 == 0.0 {
                put(&mut w, 0, post + (post - from).with_y(0.0).normalize() * 3.0);
                boss(&mut w).pos = (post - (post - AXIS[DIAL]).with_y(0.0).normalize() * 9.0).with_y(clock::SIT);
            }
            assert!(!w.level.floor_mut().belfry.rung || boss(&mut w).dazed > 0);
            w.step(IDLE);
            if w.level.floor_mut().belfry.rung {
                break;
            }
        }
        assert!(w.notices.iter().any(|n| n.event == Event::Cue(40)));
        // 풀려날 때까지 박힌 채이고, 풀려나면 곧바로 또 달리지 않는다.
        while boss(&mut w).dazed > 0 {
            hung += u32::from(boss(&mut w).act == act::CHARGE);
            w.step(IDLE);
        }
        assert!(hung > CRASH - 5 && boss(&mut w).act == act::SIT, "{hung}");
        let floor = w.level.floor_mut();
        assert!(floor.belfry.rung && floor.belfry.dial.burst[0].is_some() && floor.belfry.dial.burst[1..].iter().all(Option::is_none));
        assert!(floor.stage.posts[0].0.length() < 1e4);
    }

    /// 이기면 층이 끝나고 무대의 문으로 다시 들어서도 층이 끝난 채다.
    #[test]
    fn winning_ends_the_floor() {
        let mut w = wake(&[0], 13, 0.0);
        // 이정표에서는 아직 등을 돌리고 있다. 판에 올라서야 싸움이 시작된다.
        (0..60).for_each(|_| w.step(IDLE));
        assert!(!boss(&mut w).awake);
        for _ in 0..60 * 5 {
            w.step([w.bot(0), Input::IDLE]);
        }
        let b = boss(&mut w);
        assert!(b.awake);
        (b.phase, b.hp, b.shield) = (9, 1.0, 0);
        // 홈에 걸친 채 이겨도 바닥 위로 옮겨 무릎을 꿇는다.
        b.pos = AXIS[DIAL] + Vec3::new(face::HUB + 0.3, clock::SIT, 0.0);
        let at = b.pos;
        w.strike_boss(1e6, None, at);
        for _ in 0..60 * 60 {
            w.step([w.bot(0), Input::IDLE]);
            if w.finished.is_some() {
                break;
            }
        }
        let gap = (boss(&mut w).pos - AXIS[DIAL]).with_y(0.0).length() - face::HUB;
        assert!(gap.abs() > 1.9, "{gap}");
        assert!(w.finished.is_some() && w.party.cleared.contains(&Place::Belfry));
    }
}
