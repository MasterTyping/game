//! 방 4 "장미창 다리"(h 5 → 21). 부러진 기둥 셋을 뿌리가 든 돌과 언 빛으로 이어 꺼진 장미창까지 오른다.
// shortcut: 뿌리가 든 돌은 저절로 오르내리고 빛은 처음부터 얼어 있다, 장치를 지을 때 돌은 `Level::sprout`으로 바꾸고 `keep`을 걷어 낸다

use std::sync::LazyLock;

use glam::{Vec2, Vec3};

use super::{IN, LOOP, ROSE, cross, curve, lane, line, rail, stairs, stop, turn};
use crate::camera::Shot;
use crate::crystal::light::{self, Lamp};
use crate::level::Level;
use crate::rooms::Bot;
use crate::{Input, World};

/// 이 방의 장치가 기억하는 것.
#[derive(Clone, Default, Debug)]
pub struct Works {
    /// 장미창이 켜진 틱.
    pub lit: Option<u32>,
}

/// 세 기둥의 가운데와 꼭대기, 반지름.
pub const PILLARS: [(Vec3, f32); 3] = [(Vec3::new(60.0, 7.4, 8.0), 5.0), (Vec3::new(74.0, 14.2, -6.0), 4.6), (Vec3::new(92.0, 21.0, 4.0), 5.0)];
/// 첫 기둥을 감는 층계의 반지름과 반폭, 어귀의 높이.
pub const WIND: [f32; 2] = [6.4, 1.6];
pub const FOOT: f32 = 5.0;
/// 뿌리가 든 돌의 너비와 낮고 높은 윗면. 6.8을 줄이면 두 번 뛰어 오른다.
pub const STONE: [f32; 3] = [3.4, 7.2, 14.0];
/// 돌이 한 번 다녀오는 초.
const SWAY: f32 = 8.0;
/// 두 거울이 기둥의 가운데에서 떨어진 거리.
const MIRRORS: [f32; 2] = [3.4, 3.2];
/// 장미창이 선 각(셋째 기둥에서, 달의 방위)과 거리, 가운데의 높이, 지름.
pub const WINDOW: [f32; 4] = [51.0, 13.0, 25.5, 9.0];
/// 창 앞의 다리가 끝나는 뜰과 문의 각.
const YARD: (f32, f32, f32) = (10.2, 60.0, 3.0);
const DOOR: [f32; 2] = [12.0, 72.0];

/// `n`번째 기둥의 가운데에서 잰 자리.
pub fn from(n: usize, r: f32, a: f32, y: f32) -> Vec3 {
    let (sin, cos) = a.to_radians().sin_cos();
    PILLARS[n].0.with_y(y) + Vec3::new(r * cos, 0.0, -r * sin)
}

/// `n`번째 기둥에서 다음 기둥으로 가는 쪽.
pub fn onward(n: usize) -> Vec3 {
    (PILLARS[n + 1].0 - PILLARS[n].0).with_y(0.0).normalize()
}

/// 돌의 윗면 가운데. 두 기둥의 가장자리 사이의 한가운데다.
pub fn stone(y: f32) -> Vec3 {
    let gap = PILLARS[0].0.distance(PILLARS[1].0.with_y(PILLARS[0].0.y)) - PILLARS[0].1 - PILLARS[1].1;
    (PILLARS[0].0 + onward(0) * (PILLARS[0].1 + gap / 2.0)).with_y(y)
}

/// 두 거울의 밑동.
pub fn mirrors() -> [Vec3; 2] {
    [PILLARS[1].0 + onward(1) * MIRRORS[0], PILLARS[2].0 - onward(1) * MIRRORS[1]]
}

/// 첫 기둥을 감는 층계. 끝의 35도는 기둥의 꼭대기와 높이가 같아, 안쪽으로 질러 가는 사람이 턱에 걸리지 않는다.
pub static STEPS: LazyLock<Vec<Vec3>> = LazyLock::new(|| {
    let mut road = curve(&[Vec3::new(48.0, FOOT, 18.5), Vec3::new(51.4, 5.1, 16.4), Vec3::new(53.2, 5.3, 12.6), from(0, WIND[0], 180.0, 5.5)], 6);
    let count = 40;
    road.extend((1..=count).map(|k| { let t = k as f32 / count as f32; from(0, WIND[0], 180.0 - 220.0 * t, 5.5 + 1.9 * (t / 0.84).min(1.0)) }));
    road
});

pub static LINES: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| {
    let mut road = STEPS.clone();
    let [a, b, c] = PILLARS.map(|p| p.0);
    road.extend([from(0, 4.4, -28.0, a.y), from(0, 3.2, 5.0, a.y), a + onward(0) * 4.4, stone(STONE[1]), stone(STONE[2]), b - onward(0) * 4.0]);
    // 거울을 비켜 간다.
    let aside = onward(1).cross(Vec3::Y);
    let ice = [b + onward(1) * (PILLARS[1].1 - 0.4), c - onward(1) * (PILLARS[2].1 - 0.4)];
    road.extend([b - aside * 1.2, b + onward(1) * 2.6 - aside * 1.6, ice[0], ice[1], c - onward(1) * 2.4 - aside * 1.6, from(2, 2.0, 60.0, c.y)]);
    road.extend(bridge());
    road.push(from(2, DOOR[0], DOOR[1], c.y));
    vec![line(road)]
});
pub static ROAD: LazyLock<&'static [Vec3]> = LazyLock::new(|| &LINES[0][0]);

/// 셋째 기둥에서 창 앞의 뜰까지 굽은 다리.
pub fn bridge() -> Vec<Vec3> {
    let y = PILLARS[2].0.y;
    curve(&[from(2, 4.4, 38.0, y), from(2, 7.2, 41.0, y), from(2, 9.4, 50.0, y), from(2, 10.6, 62.0, y)], 5)
}

const SHOT: Shot = Shot { back: 8.0, up: 3.8, ..IN };

pub(super) fn enter() -> (Vec3, Vec3) {
    (STEPS[0], (STEPS[3] - STEPS[0]).with_y(0.0).normalize())
}

pub(super) fn out() -> (Vec3, Vec3) {
    (from(2, DOOR[0], DOOR[1], PILLARS[2].0.y), -(turn(DOOR[1]) * Vec3::X))
}

pub(crate) fn camps() -> Vec<Vec3> {
    let [_, b, c] = PILLARS.map(|p| p.0);
    vec![STEPS[3], b - onward(0) * 2.0, c + Vec3::new(0.6, 0.0, -0.6)]
}

pub(crate) fn lanterns() -> Vec<Vec3> {
    vec![Vec3::new(47.3, FOOT, 20.8), from(1, 3.8, 200.0, PILLARS[1].0.y), from(2, 4.1, -60.0, PILLARS[2].0.y)]
}

pub(crate) fn lamps() -> Vec<Vec3> {
    let top = PILLARS.map(|p| p.0.y);
    vec![from(0, 4.2, 110.0, top[0]), from(1, 3.9, 60.0, top[1]), from(2, 4.2, 120.0, top[2]), from(2, 12.6, 63.0, top[2]), from(2, 11.0, 46.0, top[2])]
}

pub(crate) fn level(l: &mut Level) {
    lane(l, &STEPS, WIND[1]);
    let entry = STEPS[0];
    l.wall(Vec3::new(46.0, FOOT - 0.4, entry.z - 2.2), entry + Vec3::new(0.6, 0.0, 2.9), crate::level::Look::Stage);
    rail(l, &super::beside(&STEPS, WIND[1] - 0.1), 0.9);
    for (top, r) in PILLARS {
        l.disc(top, r, 0.0, top.y + 4.0);
    }
    l.mover(stone(STONE[1]), stone(STONE[2]), Vec2::splat(STONE[0]), SWAY, 0.0);
    lane(l, &bridge(), 1.5);
    let (r, a, half) = YARD;
    l.disc(from(2, r, a, PILLARS[2].0.y), half, 0.0, 0.6);
    stop(l, out(), 3.0);
    let [foot, far] = mirrors();
    let to = far - foot;
    let start = to.x.atan2(to.z).to_degrees();
    let mut lamp = Lamp::new(foot + Vec3::new(-2.0, 7.0, -4.0), foot, [-180.0, 180.0], start);
    (lamp.rests, lamp.tilts) = (vec![far + Vec3::Y * light::SKIM], true);
    lamp.keep(l, 0);
    l.floor_mut().crystal.lamps.push(lamp);
    stairs(l, ROSE, &LINES, SHOT);
}

pub(crate) fn step(w: &mut World) {
    // shortcut: 셋째 기둥에 사람이 오르면 켜진다, 거울의 빛이 창의 빛추에 닿는 규칙이 서면 그것으로 바꾼다.
    let (top, r) = PILLARS[2];
    if w.players.iter().flatten().any(|p| p.active() && p.pos.y > top.y && (p.pos - top).with_y(0.0).length() < r) {
        let tick = w.tick;
        w.level.floor_mut().glass.rose.lit.get_or_insert(tick);
    }
    cross(w, LOOP);
}

/// 돌의 지금 윗면.
fn top(w: &World) -> Option<f32> {
    let floor = w.level.floor.as_ref()?;
    let m = floor.movers.iter().find(|m| floor.room(m.from) == ROSE)?;
    let b = &w.level.blocks[m.block];
    Some(b.center.y + b.half.y)
}

/// 낮게 내려온 돌에 뛰어 타고, 높이 오르면 건너편에 내린다.
pub(crate) fn bot(w: &World, i: usize) -> Option<Input> {
    let p = w.players[i].as_ref()?;
    let b = Bot::new(w, i, p);
    let (feet, high) = (b.feet(), top(w)?);
    let off = (p.pos - stone(0.0)).with_y(0.0);
    let on = off.abs().max_element() < STONE[0] / 2.0 + 0.2 && (feet.y - high).abs() < 0.4;
    let over = PILLARS[1].0 - onward(0) * 2.6;
    if on {
        return Some(if high > STONE[2] - 0.7 { Input { jump: b.hop(true), ..b.walk(over) } } else { b.walk(stone(0.0) + onward(0) * 0.6 + onward(0).cross(Vec3::Y) * b.lane * 0.6) });
    }
    let edge = PILLARS[0].0 + onward(0) * 4.2;
    if feet.y < STONE[1] - 0.4 || feet.y > PILLARS[1].0.y - 1.0 && off.dot(onward(0)) > 2.4 {
        return None;
    }
    if p.ground.is_none() {
        // 뛰어오른 몸은 가던 데로 내린다.
        return Some(Input { jump: b.hop(false), ..b.walk(if feet.y > STONE[2] - 0.8 { over } else { stone(0.0) }) });
    }
    if feet.y > PILLARS[0].0.y + 0.3 || (p.pos - edge).with_y(0.0).length() > 2.2 {
        return None;
    }
    let ready = high < STONE[1] + 0.9;
    let spot = edge + onward(0).cross(Vec3::Y) * b.lane * 0.7;
    Some(if ready { Input { jump: b.hop(off.dot(onward(0)) > -5.6), ..b.walk(stone(0.0)) } } else { b.walk(spot) })
}

/// 앞만 누르는 사람이 여기서 장치를 기다리는지. 돌이 오르내리는 틈 앞과 돌 위다.
#[cfg(test)]
pub(crate) fn waits(w: &World, i: usize) -> bool {
    let Some(p) = &w.players[i] else { return false };
    let off = (p.pos - stone(0.0)).with_y(0.0);
    off.length() < 8.5 && p.pos.y - crate::RADIUS < PILLARS[1].0.y - 0.1 && off.dot(onward(0)) < 5.2
}

