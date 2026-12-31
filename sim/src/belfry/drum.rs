//! 방3 "돌 켜는 통"(구역 2, y 14 → 21). 도는 통의 이를 딛고 감아 오른다.
// shortcut: 통이 멎은 나선이고 꼭대기의 돌이 이미 갈라져 있다, 통을 지을 때 바꾼다

use std::sync::LazyLock;

use glam::Vec3;

use super::{DRUM, HALF, IN, SHAFT, WALL, bridge, cross, line, meet, shell, spiral, spiral_road, spot, stairs};
use crate::camera::Shot;
use crate::level::Level;
use crate::{Input, World};

/// 이 방의 장치가 기억하는 것.
#[derive(Clone, Default, Debug)]
pub struct Works {}

/// 이를 딛는 길의 반지름과 반폭과, 감아 오르는 각과 높이.
pub const TEETH: [f32; 2] = [10.2, 1.9];
pub const WIND: [[f32; 2]; 2] = [[194.0, 345.0], [14.0, 21.0]];
/// 두 다리는 이의 발치까지 안으로 들어와 있다.
pub const INNER: f32 = TEETH[0] - TEETH[1];

pub static LINES: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| {
    let mut road = vec![spot(DRUM, WALL, 180.0, 14.0), spot(DRUM, SHAFT, 180.0, 14.0), spot(DRUM, 10.6, 188.0, 14.0)];
    road.extend(spiral_road(DRUM, TEETH[0], WIND[0], WIND[1]));
    road.extend([spot(DRUM, 10.9, 352.0, 21.0), spot(DRUM, SHAFT, 0.0, 21.0), spot(DRUM, WALL, 0.0, 21.0)]);
    vec![line(road)]
});
pub static ROAD: LazyLock<&'static [Vec3]> = LazyLock::new(|| &LINES[0][0]);

/// 숙소의 마루에 뚫린 구멍 안에서 돈다.
const SHOT: Shot = Shot { back: 7.0, up: 3.2, ..IN };

/// 3은 M2, 4는 M3의 돌 앞이다.
pub(crate) fn camps() -> Vec<Vec3> {
    vec![spot(DRUM, 14.4, 180.0, 14.0), spot(DRUM, 13.2, 0.0, 21.0)]
}

pub(crate) fn lanterns() -> Vec<Vec3> {
    vec![spot(DRUM, 20.0, 190.5, 14.0), spot(DRUM, 14.4, 10.5, 21.0)]
}

pub(crate) fn lamps() -> Vec<Vec3> {
    [(169.5, 14.0), (-10.5, 21.0), (10.5, 21.0)].map(|(a, y)| spot(DRUM, 20.3, a, y)).into()
}

pub(crate) fn level(l: &mut Level) {
    shell(l, DRUM, &[], |_| 60.0);
    bridge(l, DRUM, 2, INNER);
    bridge(l, DRUM, 3, INNER);
    spiral(l, DRUM, TEETH[0], TEETH[1].min(HALF), WIND[0], WIND[1]);
    meet(l, DRUM, 3);
    stairs(l, DRUM, &LINES, SHOT);
}

pub(crate) fn step(w: &mut World) {
    cross(w, DRUM);
}

pub(crate) fn bot(_: &World, _: usize) -> Option<Input> {
    None
}

/// 앞만 누르는 사람이 여기서 장치를 기다리는지. 태엽이나 짝이 있어야 지나는 데를 지으면 그 앞에 선 동안 `true`다.
#[cfg(test)]
pub(crate) fn waits(_: &World, _: usize) -> bool {
    false
}
