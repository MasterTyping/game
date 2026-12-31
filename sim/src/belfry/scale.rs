//! 방2 "쇳물 저울 우물"(구역 1, y 7 → 14). 긴 반 바퀴를 따로 돌아, 목표 문의 양옆에 나란히 서는 접시로 오른다.
// shortcut: 접시 자리에 곧은 계단이 서 있다, 접시를 지을 때 걷어 낸다

use std::sync::LazyLock;

use glam::Vec3;

use super::{FLIGHT, IN, LANE, SCALE, SHAFT, WALL, arc, bridge, cross, flight, flights, lanes, line, meet, shell, spot, stairs};
use crate::level::Level;
use crate::{Input, World};

/// 이 방의 장치가 기억하는 것.
#[derive(Clone, Default, Debug)]
pub struct Works {}

/// 회랑(각, 각, 높이). 72도 앞뒤로 한 조각이 빠져 있다. 오른쪽 나선의 것이다.
pub const LANES: [[f32; 3]; 3] = [[4.5, 64.5, 7.0], [79.5, 109.5, 7.0], [157.5, 172.5, 14.0]];
pub const FLIGHTS: [[f32; 2]; 1] = [[109.5, 7.0]];

/// 혼자면 오른쪽으로 간다.
pub static LINES: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| {
    [1.0, -1.0].map(|side| {
        let [from, low] = FLIGHTS[0];
        let mut road = vec![spot(SCALE, WALL, 0.0, 7.0), spot(SCALE, 18.6, 0.0, 7.0)];
        road.extend(arc(SCALE, LANE, [side * 8.0, side * (from - 2.0)], [low; 2]));
        road.extend(flight(SCALE, side, from, low));
        road.extend(arc(SCALE, LANE, [side * (from + FLIGHT + 2.0), side * 168.0], [14.0; 2]));
        road.push(spot(SCALE, WALL, 180.0, 14.0));
        line(road)
    }).into()
});
pub static ROAD: LazyLock<&'static [Vec3]> = LazyLock::new(|| &LINES[0][0]);

pub(crate) fn camps() -> Vec<Vec3> {
    vec![spot(SCALE, 16.8, 0.0, 7.0)]
}

pub(crate) fn lanterns() -> Vec<Vec3> {
    vec![spot(SCALE, 20.0, 10.5, 7.0)]
}

pub(crate) fn lamps() -> Vec<Vec3> {
    [(-10.5, 7.0), (52.0, 7.0), (-52.0, 7.0), (98.0, 7.0), (-98.0, 7.0), (170.5, 14.0), (189.5, 14.0)].map(|(a, y)| spot(SCALE, if y > 7.0 || a == -10.5 { 20.3 } else { 18.0 }, a, y)).into()
}

pub(crate) fn level(l: &mut Level) {
    shell(l, SCALE, &[], |_| 60.0);
    bridge(l, SCALE, 1, SHAFT);
    bridge(l, SCALE, 2, SHAFT);
    lanes(l, SCALE, &LANES);
    flights(l, SCALE, FLIGHTS[0]);
    meet(l, SCALE, 2);
    stairs(l, SCALE, &LINES, IN);
}

pub(crate) fn step(w: &mut World) {
    cross(w, SCALE);
}

pub(crate) fn bot(_: &World, _: usize) -> Option<Input> {
    None
}

/// 앞만 누르는 사람이 여기서 장치를 기다리는지. 태엽이나 짝이 있어야 지나는 데를 지으면 그 앞에 선 동안 `true`다.
#[cfg(test)]
pub(crate) fn waits(_: &World, _: usize) -> bool {
    false
}
