//! 방 3 "바깥 나선"(y 0 → 14). 돌을 실은 노새가 오르던 비계 길이 첨탑의 밖을 감아 남쪽의 곁탑으로 간다. 장치가 없는 쉬는 길이다.
//! 노새가 쉬던 데마다 길이 밖으로 불룩하다. 서쪽 단의 밑을 지나지만 두 번 뛰어도 거기로 오르지 못한다.

use glam::Vec3;

use super::{AXIS, Lines, SPANS, WIND, along, beside, cross, curve, lane, line, rail, shell, spot};
use crate::camera::{Shot, View, Way};
use crate::level::Level;
use crate::World;

/// 탑의 안쪽과 바깥쪽 벽, 길의 폭의 반, 밧줄 난간의 높이.
pub const TOWER: [f32; 2] = [21.0, 22.0];
pub const HALF: f32 = 1.8;
pub const ROPE: f32 = 1.1;
/// 탑의 벽이 내려가고 올라간 높이.
pub const SKIN: [f32; 2] = [-30.0, 26.0];
/// 첨탑 끝에 매달린 볕뉘의 등.
pub const LAMP: Vec3 = Vec3::new(AXIS[WIND].x, 31.0, 0.0);
/// 탑을 감는 동안의 각과 반지름, 그다음의 점들.
const ROUND: [[f32; 2]; 15] = [[29.0, 24.0], [30.1, 26.3], [32.6, 28.3], [36.2, 29.5], [41.0, 30.0], [50.0, 29.4], [62.0, 27.8], [76.0, 27.6], [90.0, 29.6], [105.0, 29.8], [119.0, 27.8], [133.0, 27.6], [147.0, 29.4], [160.0, 29.8], [171.0, 29.4]];
const LAST: [Vec3; 6] = [Vec3::new(-29.6, 13.0, 5.0), Vec3::new(-31.2, 13.3, 14.0), Vec3::new(-30.2, 13.6, 23.0), Vec3::new(-27.2, 13.8, 31.0), Vec3::new(-25.8, 14.0, 37.5), Vec3::new(-26.0, 14.0, 43.4)];

pub static ROAD: std::sync::LazyLock<Vec<Vec3>> = std::sync::LazyLock::new(|| {
    let round = ROUND.map(|[a, r]| spot(WIND, r, a, 12.6 * (a - 29.0) / 145.0));
    curve(&round.into_iter().chain(LAST.map(|p| AXIS[WIND] + p)).collect::<Vec<_>>(), 8)
});

pub static LINES: Lines = Lines::new(|| vec![line(ROAD.clone())]);

pub(super) fn enter() -> (Vec3, Vec3) {
    super::begin(&ROAD)
}

pub(super) fn out() -> (Vec3, Vec3) {
    super::end(&ROAD)
}

pub(crate) fn camps() -> Vec<Vec3> {
    vec![ROAD[12]]
}

pub(crate) fn lanterns() -> Vec<Vec3> {
    vec![beside(&ROAD, 1.5)[14]]
}

pub(crate) fn lamps() -> Vec<Vec3> {
    along(&ROAD, 9.0, 1.55)
}

pub(crate) fn level(l: &mut Level) {
    let c = AXIS[WIND];
    shell(l, c, TOWER, SKIN, &[[29.0, 5.0, 0.0]]);
    lane(l, &ROAD, HALF);
    for side in [-HALF, HALF] {
        // 난간은 문틀에서 시작해 곁탑의 문에서 끝난다.
        rail(l, &beside(&ROAD[3..ROAD.len() - 3], side), ROPE);
    }
    let [west, east] = SPANS[WIND];
    let shot = Shot { back: 8.2, up: 3.6, ahead: 5.0, aim: 1.2, lens: 64.0, solid: true };
    l.shot(Vec3::new(west - 1.0, -12.0, -60.0), Vec3::new(east + 1.0, 90.0, 60.0), View::Chase { way: Way::Stairs(&LINES), shot });
    // 떠오르는 해를 마주 보고 선 데에서 길로 돌아온다.
    l.floor_mut().reveals.push((WIND, View::Rail { run: [Vec3::ZERO; 2], eye: [c + super::around(24.5, 33.0, 5.6), c + super::around(21.5, 20.0, 5.0)], look: [c + super::around(60.0, 29.0, 8.0), c + super::around(34.0, 44.0, 1.0)], lens: 64.0 }));
}

pub(crate) fn step(w: &mut World) {
    super::beside_me(w, WIND);
    cross(w, WIND);
}
