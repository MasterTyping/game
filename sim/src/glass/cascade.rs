//! 방 3 "계단 폭포"(h 0 → 5). 물탑 하나를 감아 오르는 외길이고, 두 군데가 끊겨 폭포가 떨어진다.
// shortcut: 폭포도 거울도 없이 끊긴 두 군데에 돌다리가 놓여 있다, 폭포를 지을 때 `BRIDGES`를 물에 잠긴 끊긴 다리로 바꾼다

use std::sync::LazyLock;

use glam::Vec3;

use super::{AXIS, CASCADE, arc, cross, deck, lane, line, rail, shell, spot, stairs, stop, turn};
use crate::camera::Shot;
use crate::level::{Level, SwitchKind};
use crate::rpg::Skill;
use crate::{Input, World};

/// 이 방의 장치가 기억하는 것.
#[derive(Clone, Default, Debug)]
pub struct Works {}

/// 길의 가운데 반지름과 반폭, 물탑의 반지름과 꼭대기.
pub const ROAD_AT: f32 = 16.0;
pub const HALF: f32 = 2.5;
pub const TOWER: [f32; 2] = [9.0, 13.0];
/// 세 단과 두 끊긴 데: 두 끝의 각과 높이.
pub const TERRACES: [[f32; 4]; 3] = [[200.0, 270.0, 0.0, 2.5], [315.0, 385.0, 2.5, 5.0], [430.0, 500.0, 5.0, 5.0]];
pub const BRIDGES: [[f32; 3]; 2] = [[270.0, 315.0, 2.5], [385.0, 430.0, 5.0]];
/// 끊긴 데에 놓인 돌다리의 반폭.
pub const NARROW: f32 = 1.2;
const ORB: usize = 40;
/// 어귀와 나가는 문의 각.
pub const DOORS: [f32; 2] = [200.0, 500.0];
/// 어귀의 뒤와 문의 뒤로 이어진 바닥의 끝.
const BEHIND: f32 = 178.0;
const BEYOND: f32 = 508.0;

pub static LINES: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| {
    let mut road = vec![spot(CASCADE, ROAD_AT, 194.0, 0.0)];
    for (n, [from, to, low, high]) in TERRACES.into_iter().enumerate() {
        road.extend(arc(CASCADE, ROAD_AT, [from, to], [low, high]));
        if let Some([a, b, y]) = BRIDGES.get(n) {
            road.extend(arc(CASCADE, ROAD_AT, [a + 2.0, b - 2.0], [*y; 2]));
        }
    }
    road.push(spot(CASCADE, ROAD_AT, DOORS[1] + 6.0, 5.0));
    vec![line(road)]
});
pub static ROAD: LazyLock<&'static [Vec3]> = LazyLock::new(|| &LINES[0][0]);

const SHOT: Shot = Shot { back: 8.5, up: 3.8, ahead: 5.0, aim: 1.0, lens: 62.0, solid: true };

/// 각이 커지는 쪽.
fn along(a: f32) -> Vec3 {
    turn(a) * Vec3::NEG_Z
}

pub(super) fn enter() -> (Vec3, Vec3) {
    (spot(CASCADE, ROAD_AT, DOORS[0], 0.0), along(DOORS[0]))
}

pub(super) fn out() -> (Vec3, Vec3) {
    (spot(CASCADE, ROAD_AT, DOORS[1] + 4.0, 5.0), -along(DOORS[1] + 4.0))
}

pub(crate) fn camps() -> Vec<Vec3> {
    vec![spot(CASCADE, ROAD_AT, 207.0, 0.1), spot(CASCADE, ROAD_AT, 326.0, 2.9)]
}

pub(crate) fn lanterns() -> Vec<Vec3> {
    vec![spot(CASCADE, 17.9, 201.0, 0.0), spot(CASCADE, 14.0, 319.0, 2.65)]
}

pub(crate) fn lamps() -> Vec<Vec3> {
    [(14.0, 240.0, 1.43), (18.0, 352.0, 3.8), (18.0, 378.0, 4.75), (14.0, 452.0, 5.0), (18.0, 498.0, 5.0)].map(|(r, a, y)| spot(CASCADE, r, a, y)).into()
}

pub(crate) fn level(l: &mut Level) {
    l.disc(AXIS[CASCADE] + Vec3::Y * TOWER[1], TOWER[0], 0.0, TOWER[1] + 4.0);
    let v = |[a, b]: [f32; 2], [low, high]: [f32; 2]| arc(CASCADE, ROAD_AT, [a, b], [low, high]);
    for [from, to, low, high] in TERRACES {
        lane(l, &v([from, to], [low, high]), HALF);
        rail(l, &arc(CASCADE, ROAD_AT + HALF - 0.12, [from, to], [low, high]), 0.9);
    }
    for [from, to, y] in BRIDGES {
        lane(l, &v([from - 0.5, to + 0.5], [y; 2]), NARROW);
    }
    deck(l, CASCADE, [ROAD_AT - HALF, ROAD_AT + HALF], [BEHIND, 200.0], 0.0);
    deck(l, CASCADE, [ROAD_AT - HALF, ROAD_AT + HALF], [500.0, BEYOND + 4.0], 5.0);
    // 어귀의 등 뒤와 문의 뒤를 막은 벽. 두 집 사이는 물탑과 바깥벽이 메운다.
    let holes = [[270.0, 116.0, 30.0], [14.0, 142.0, 30.0]];
    shell(l, CASCADE, [ROAD_AT + HALF, ROAD_AT + HALF + 0.8], [-4.0, 14.0], &holes);
    stop(l, out(), HALF);
    // 이 방에서 물의 쌍을 배운다. 좁은 길목이라 그냥 지나칠 수 없다.
    l.switch(SwitchKind::Orb(Skill::Water), ORB, spot(CASCADE, ROAD_AT, 232.0, 2.3));
    stairs(l, CASCADE, &LINES, SHOT);
}

pub(crate) fn step(w: &mut World) {
    cross(w, CASCADE);
}

pub(crate) fn bot(_: &World, _: usize) -> Option<Input> {
    None
}

/// 앞만 누르는 사람이 여기서 장치를 기다리는지. 폭포를 지으면 그 앞에 선 동안 `true`다.
#[cfg(test)]
pub(crate) fn waits(_: &World, _: usize) -> bool {
    false
}
