//! 방 1 "내려오는 길"(y 14 → 0). 마감돌이 놓여 처음으로 열린 안의 돌계단이다. 둘이 나란히 걸어 내려온다.
//! 뛰지도 구르지도 않는다. 안쪽 사람과 바깥쪽 사람이 나란하고, 앞선 사람은 기다리듯 느려진다.

use std::sync::LazyLock;

use glam::Vec3;

use super::{AXIS, CRANE, DOWN, LAST, PATIENCE, SPANS, WALL, beside, curve, feet, gone, idle, lane, line, polar, rail, spot};
use crate::camera::{Shot, View, Way};
use crate::folk::{Pose, Stand, Who};
use crate::keep::{deck, shell, shut};
use crate::level::{Level, SwitchKind};
use crate::{Event, World};

/// 계단의 반지름과 반폭, 처음과 끝의 각(도). 시계 방향으로 한 바퀴 하고 더 내려온다.
pub const ROUND: f32 = 8.4;
pub const HALF: f32 = 2.4;
pub const ENDS: [f32; 2] = [170.0, -262.0];
pub const HIGH: f32 = 14.0;
/// 식구들이 있는 창의 각과 그 앞의 평평한 길이: 너새, 그렝이, 볕뉘, 서기의 차례다.
pub const STOPS: [f32; 4] = [75.0, -35.0, -110.0, -183.0];
const FLAT: f32 = 3.0;
/// 아래 문의 각과 반폭(도).
pub const DOOR: [f32; 2] = [86.0, 7.0];
/// 걷는 빠르기와, 외침이 떠 있는 동안의 빠르기(m/s). 달리는 사람은 12이다.
pub const WALK: f32 = 4.4;
pub const SLOW: f32 = 2.0;
const RUN: f32 = 12.0;
/// 이보다 앞서면 느려진다. 이보다 가까우면 한 화면이고, 뒤의 것보다 멀어지면 나눈다.
const LEAD: f32 = 3.0;
pub(super) const APART: [f32; 2] = [5.0, 6.5];
/// 문 앞에 온 것으로 치는 거리.
const NEAR: f32 = 3.0;

/// `Event::Cue`의 번호. 이 방의 것은 16부터다: 먼 종, 아래 문이 열린다.
pub const BELL: u8 = 16;
pub const OPEN: u8 = 17;

#[derive(Clone, Default, Debug)]
pub struct Works {
    /// 한 사람만 문 앞에 선 틱.
    waited: u32,
    /// 문이 열리기 시작한 뒤의 틱.
    pub open: u32,
}

/// 계단의 각 `a`(170..-262)에서의 높이.
pub fn fall(a: f32) -> f32 {
    let far = |from: f32, to: f32| (from - to).to_radians() * ROUND;
    let grade = HIGH / (far(ENDS[0], ENDS[1]) - FLAT * 4.0);
    let flat: f32 = STOPS.iter().map(|&s| (far(ENDS[0], a) - (far(ENDS[0], s) - FLAT / 2.0)).clamp(0.0, FLAT)).sum();
    HIGH - (far(ENDS[0], a) - flat) * grade
}

/// 끝에서 문 쪽으로 굽는 길까지.
pub static ROAD: LazyLock<Vec<Vec3>> = LazyLock::new(|| {
    let round = (0..=144).map(|k| { let a = ENDS[0] + (ENDS[1] - ENDS[0]) * k as f32 / 144.0; spot(DOWN, ROUND, a, fall(a)) });
    round.chain(curve(&[(ROUND, 98.0), (9.0, 91.5), (10.2, 87.5), (10.9, DOOR[0])].map(|(r, a)| spot(DOWN, r, a, 0.0)), 4).into_iter().skip(1)).collect()
});

pub static LINES: LazyLock<[[Vec<Vec3>; 2]; 2]> = LazyLock::new(|| [line(ROAD.clone()), line(ROAD.clone())]);

pub fn enter() -> (Vec3, Vec3) {
    crate::keep::begin(&ROAD)
}

pub(super) fn camp() -> Vec3 {
    spot(DOWN, ROUND, 160.0, fall(160.0))
}

pub(super) fn lantern() -> Vec3 {
    spot(DOWN, 11.1, 160.0, fall(160.0))
}

/// 아래 문의 밑.
pub fn door() -> Vec3 {
    spot(DOWN, WALL[0], DOOR[0], 0.0)
}

pub(super) fn view() -> View {
    View::Chase { way: Way::Road(&ROAD), shot: Shot { back: 5.8, up: 2.8, ahead: 5.0, aim: 0.5, lens: 62.0, solid: true } }
}

pub(crate) fn level(l: &mut Level) {
    let c = AXIS[DOWN];
    shell(l, c, WALL, [-1.0, super::TOP], &[]);
    l.disc(c, WALL[1], 0.0, 1.0);
    let steps = &ROAD[..=144];
    lane(l, steps, HALF);
    // 계단은 벽까지 닿는다. 창가의 턱이 거기 있다.
    lane(l, &beside(steps, 11.15 - ROUND), 0.4);
    rail(l, &beside(steps, -HALF), 0.9);
    // 첫 층참은 문 뒤까지 이어진다.
    lane(l, &[enter().0 + enter().1 * 0.1, enter().0 - enter().1 * 1.7], HALF);
    shut(l, enter(), HALF);
    // 둥근 천장. 화면이 그 너머로 넘어가지 않게 한다.
    for ([low, high], y) in [([9.4, WALL[1]], 16.9), ([6.0, 9.4], 17.6), ([0.3, 6.0], 19.1)] {
        deck(l, c, [low, high], [0.0, 360.0], y);
    }
    for group in [super::HUNG, super::SEATED, super::SET] {
        // 켜진 것으로 이어 하는 자리를 안다. 손으로 켜는 것이 아니다.
        l.switch(SwitchKind::Landing, group, AXIS[CRANE] + Vec3::Y * (super::DECK + 1.0));
    }
    l.switch(SwitchKind::Landing, LAST, door() + Vec3::Y);
    let [west, east] = SPANS[DOWN];
    l.shot(Vec3::new(west - 1.0, -12.0, -20.0), Vec3::new(east + 1.0, 40.0, 20.0), view());
}

/// 아래 문의 장여와, 창가의 식구들. 길에서 비켜난 턱에 있다.
pub(super) fn stands(since: u32) -> Vec<Stand> {
    let at = |who: Who, a: f32, pose: Pose| {
        let feet = spot(DOWN, 11.3, a, fall(a));
        Stand { who, feet, facing: (spot(DOWN, ROUND, a + 20.0, feet.y) - feet).normalize(), pose, since }
    };
    let door = spot(DOWN, 10.3, 99.0, 0.0);
    vec![
        at(Who::Greng, STOPS[1], Pose::Sit),
        at(Who::Byeotnwi, STOPS[2], Pose::Look),
        at(Who::Seogi, STOPS[3], Pose::Look),
        Stand { who: Who::Jangyeo, feet: door, facing: (spot(DOWN, ROUND, 98.0, 0.0) - door).normalize(), pose: Pose::Rest, since },
    ]
}

/// 이 방에서 `i`가 원소 단추를 눌렀다.
/// shortcut: 아직 누를 것이 없다, 갈래 C가 서기의 창에서 하는 매듭의 절을 여기에 잇는다.
pub(super) fn press(_: &mut World, _: usize) {}

/// 이 방에서 `i`가 눌러야 하는 것과 그 그림이 뜰 자리.
pub(super) fn calls(_: &World, _: usize) -> Option<(Vec3, super::hoist::Press)> {
    None
}

/// `i`가 걷는 빠르기의 몫.
pub(super) fn pace(w: &World, i: usize) -> Option<f32> {
    let p = w.players[i].as_ref().filter(|p| super::room_of(p.pos) == DOWN)?;
    let far = |p: &crate::Player| gone(&ROAD, feet(p));
    // 안쪽과 바깥쪽이 나란하게, 바닥에서는 그대로 걷는다.
    let round = if feet(p).y > 0.1 { polar(DOWN, p.pos)[0] / ROUND } else { 1.0 };
    let wait = w.players[1 - i].as_ref().filter(|m| !idle(m)).map_or(1.0, |m| if far(p) - far(m) > LEAD { 0.5 } else { 1.0 });
    Some(if w.call().is_some() { SLOW } else { WALK } / RUN * round * wait)
}

pub(crate) fn step(w: &mut World) {
    let people: Vec<(bool, bool)> = w.players.iter().flatten().map(|p| (feet(p).distance(door()) < NEAR && p.active(), idle(p))).collect();
    let here = people.iter().any(|p| p.0) && people.iter().all(|p| p.0 || p.1);
    let all = people.iter().all(|p| p.0);
    let works = &mut w.level.floor_mut().summit.stair;
    works.waited = if here { works.waited + 1 } else { 0 };
    if works.open == 0 && (all || works.waited > PATIENCE) {
        works.open = 1;
        // 다시 온 사람도 이 한마디는 듣는다.
        super::tale::again(w, super::tale::END);
        return;
    }
    if works.open > 0 {
        works.open += 1;
        match works.open {
            2 => w.notify(Event::Cue(OPEN), door() + Vec3::Y * 1.5),
            80 => w.level.switches.iter_mut().filter(|s| s.group == LAST).for_each(|s| s.on_until = u32::MAX),
            _ => {}
        }
    }
    // 혼자면 짝이 곁에서 나란히 내려온다.
    if let Some(p) = w.players.iter().flatten().next().filter(|_| w.solo()) {
        let (at, [r, a]) = (feet(p), polar(DOWN, p.pos));
        let facing = Way::Road(&ROAD).dir(at, p.facing);
        let to = if at.y > 0.1 { spot(DOWN, if r > ROUND { r - 1.7 } else { r + 1.7 }, a, at.y) } else { at + facing.cross(Vec3::Y) * if r > 9.5 { -1.5 } else { 1.5 } };
        let moving = p.speed() > 0.5;
        super::mate(w, to, facing, if moving { Pose::Walk } else { Pose::Rest });
    }
}
