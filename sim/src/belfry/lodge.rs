//! 방4 "당직 숙소"(구역 3, y 21 → 28). 고리 마루를 반 바퀴 돌고, 짝의 놋쇠가 인 쟁반을 딛고 윗마루에 오른다.
// shortcut: 쟁반 자리에 곧은 계단이 서 있고 우리의 두 문이 열려 있다, 놋쇠를 지을 때 바꾼다

use std::sync::LazyLock;

use glam::Vec3;

use super::{FLIGHT, IN, LANE, LODGE, SHAFT, WALL, arc, bridge, cross, deck, flight, flights, lanes, line, meet, shell, spot, stairs};
use crate::level::Level;
use crate::{Input, World};

/// 이 방의 장치가 기억하는 것.
#[derive(Clone, Default, Debug)]
pub struct Works {}

/// 윗마루의 회랑과, 거기로 오르는 계단. 아래는 벽까지 닿는 고리 마루다.
pub const LANES: [[f32; 3]; 1] = [[148.0, 178.0, 28.0]];
pub const FLIGHTS: [[f32; 2]; 1] = [[100.0, 21.0]];
/// 고리 마루의 높이.
pub const FLOOR: f32 = 21.0;

/// 혼자면 오른쪽으로 간다.
pub static LINES: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| {
    [1.0, -1.0].map(|side| {
        let [from, low] = FLIGHTS[0];
        let mut road = vec![spot(LODGE, WALL, 0.0, low), spot(LODGE, 18.6, 0.0, low)];
        road.extend(arc(LODGE, LANE, [side * 8.0, side * (from - 2.0)], [low; 2]));
        road.extend(flight(LODGE, side, from, low));
        road.extend(arc(LODGE, LANE, [side * (from + FLIGHT + 2.0), side * 168.0], [28.0; 2]));
        road.push(spot(LODGE, WALL, 180.0, 28.0));
        line(road)
    }).into()
});
pub static ROAD: LazyLock<&'static [Vec3]> = LazyLock::new(|| &LINES[0][0]);

/// 5는 M3, 6은 두 길이 만나는 갠 침상 앞이다.
pub(crate) fn camps() -> Vec<Vec3> {
    vec![spot(LODGE, 16.8, 0.0, FLOOR), spot(LODGE, LANE, 94.0, FLOOR)]
}

pub(crate) fn lanterns() -> Vec<Vec3> {
    vec![spot(LODGE, 20.0, 10.5, FLOOR), spot(LODGE, 19.8, 93.0, FLOOR)]
}

pub(crate) fn lamps() -> Vec<Vec3> {
    [(-10.5, 21.0), (60.0, 21.0), (-60.0, 21.0), (-93.0, 21.0), (169.5, 28.0), (190.5, 28.0)].map(|(a, y)| spot(LODGE, 20.3, a, y)).into()
}

pub(crate) fn level(l: &mut Level) {
    shell(l, LODGE, &[], |_| 60.0);
    deck(l, LODGE, [SHAFT, WALL + 0.2], [0.0, 360.0], FLOOR);
    bridge(l, LODGE, 4, SHAFT);
    lanes(l, LODGE, &LANES);
    flights(l, LODGE, FLIGHTS[0]);
    meet(l, LODGE, 4);
    stairs(l, LODGE, &LINES, IN);
}

pub(crate) fn step(w: &mut World) {
    cross(w, LODGE);
}

pub(crate) fn bot(_: &World, _: usize) -> Option<Input> {
    None
}

/// 앞만 누르는 사람이 여기서 장치를 기다리는지. 태엽이나 짝이 있어야 지나는 데를 지으면 그 앞에 선 동안 `true`다.
#[cfg(test)]
pub(crate) fn waits(_: &World, _: usize) -> bool {
    false
}
