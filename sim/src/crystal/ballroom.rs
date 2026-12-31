//! 반짝의 무대: 물에 잠기는 긴 무도회장. 자리는 홀의 가운데부터 잰다.
//!
//! 처음에는 마른 바닥이고 분수가 양옆의 높은 발코니로 띄워 준다. 넷째 단계에서 물이 발코니까지 차올라 연잎을 디디며
//! 싸우고, 일곱째 단계에서 물이 빠지며 샹들리에가 떨어져 수정 기둥이 된다.

use std::ops::Range;

use glam::{Vec2, Vec3};

use crate::arena::{ALWAYS, Raft, Shape};
use crate::boss::Boss;
use crate::camera::View;
use crate::castle::{HEDGE, Place, Wind};
use crate::level::{Level, Look};

/// 홀의 가운데와 층이 끝나는 x.
pub const CENTER: Vec3 = Vec3::new(187.0, 0.0, 0.0);
pub(crate) const SPAN: [f32; 2] = [150.0, 224.0];
pub(crate) const EXIT: f32 = CENTER.x + 31.0;
/// 홀의 반쪽 길이와 반쪽 폭.
pub const HALF: [f32; 2] = [35.0, 13.0];
/// 발코니의 안쪽 끝, 높이, 반쪽 길이.
pub const LEDGE: f32 = 9.0;
pub const HIGH: f32 = 4.8;
pub const LONG: f32 = 27.0;
pub const WALL: f32 = 16.0;
/// 가득 찬 물과 빠지고 남은 물의 높이.
pub const DEEP: f32 = 4.5;
const SHALLOW: f32 = 0.12;
const DRY: f32 = -1.2;
/// 물이 차는 단계와 빠지는 단계.
pub const FLOOD: Range<u32> = 3..6;
/// 연잎의 자리와 디딜 수 있는 반쪽 너비.
pub const PADS: [[f32; 2]; 10] =
    [[-29.0, 0.0], [-21.0, 5.6], [-20.0, -5.6], [-12.0, 0.4], [-4.0, 5.8], [-3.0, -5.4], [5.0, 0.0], [10.0, 6.0], [10.5, -5.8], [23.0, 0.0]];
pub const PAD: f32 = 2.3;
/// 발코니로 띄우는 분수의 자리.
pub const JETS: [[f32; 2]; 4] = [[-15.0, 7.0], [-15.0, -7.0], [15.0, 7.0], [15.0, -7.0]];

pub(crate) fn door() -> Vec3 {
    CENTER + Vec3::new(-32.0, 0.0, -10.5)
}

/// `room`은 이 층에서 무대의 번호다.
pub(crate) fn build(l: &mut Level, room: usize) {
    let c = CENTER;
    let [long, wide] = HALF;
    l.stage_mut().center = Some(c);
    l.stage_mut().hall = true;
    l.chamber([c.x - long, c.x + long], [-wide, wide], [HEDGE, HEDGE, WALL, WALL]);
    l.plot(c, Shape::Box(Vec2::new(long, wide)), 0..FLOOD.start);
    l.plot(c, Shape::Box(Vec2::new(long, wide)), FLOOD.end..u32::MAX);
    // 잠긴 동안에는 물도 땅으로 친다. 봉오리와 기둥은 물 위에 피고, 사람은 헤엄친다.
    l.plot(c + Vec3::Y * DEEP, Shape::Box(Vec2::new(long, wide)), FLOOD);
    for side in [-1.0, 1.0] {
        let edges = [LEDGE * side, wide * side];
        l.wall(c + Vec3::new(-LONG, 0.0, edges[0].min(edges[1])), c + Vec3::new(LONG, HIGH, edges[0].max(edges[1])), Look::Stage);
        let half = (wide - LEDGE) / 2.0;
        l.plot(c + Vec3::new(0.0, HIGH, side * (LEDGE + half)), Shape::Box(Vec2::new(LONG, half)), ALWAYS);
        l.add_fruit(c + Vec3::new(side * 20.0, HIGH + 0.6, side * 11.5), false);
    }
    for [x, z] in PADS {
        let block = l.slab(c + Vec3::new(x, -0.2, z), Vec2::splat(PAD * 2.0), Look::Stage);
        l.stage_mut().rafts.push(Raft { block, low: -0.2, high: HIGH, deep: DEEP });
        l.plot(c + Vec3::new(x, HIGH, z), Shape::Box(Vec2::splat(PAD)), FLOOD);
    }
    for [x, z] in JETS {
        l.floor_mut().winds.push(Wind { pos: c + Vec3::new(x, 0.0, z), radius: 1.5, height: HIGH + 1.4, group: None, on: true, anyone: true });
    }
    l.stage_mut().tide = vec![(0..FLOOD.start, DRY), (FLOOD, DEEP), (FLOOD.end..u32::MAX, SHALLOW)];
    let floor = l.floor_mut();
    floor.camps.push(c + Vec3::new(-31.0, 0.0, 3.0));
    floor.boss = Some(Boss::new(Place::Crystal, c + Vec3::new(-14.0, 1.7, 0.0), 1.4, 2700.0));
    floor.reveals.push((room, View::fixed(c + Vec3::new(-50.0, 11.0, 7.0), c + Vec3::new(5.0, 3.0, 0.0))));
}

/// 골렘이 지금 싸우는 바닥의 높이.
pub fn ground(b: &Boss) -> f32 {
    b.home.y - 1.7
}

/// 그 높이에서 홀의 반쪽 폭. 발코니 높이에서는 벽까지다.
pub fn reach(b: &Boss) -> f32 {
    if ground(b) > 1.0 { HALF[1] } else { LEDGE }
}

/// 물이 차거나 빠진 정도. 0이면 마른 바닥, 1이면 발코니까지 찼다.
pub fn full(water: Option<f32>) -> f32 {
    ((water.unwrap_or(DRY) - SHALLOW) / (DEEP - SHALLOW)).clamp(0.0, 1.0)
}
