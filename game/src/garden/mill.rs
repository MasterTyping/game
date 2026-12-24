//! 바람 풍차의 속. 나무 바닥, 벽에 걸린 톱니와 날개, 곡식 자루.

use glam::{Quat, Vec3};
use sim::level::{Level, Look};
use std::f32::consts::{FRAC_PI_2, PI};

use super::WARM;
use crate::models::{Rig, guidepost, hex};
use crate::render::{GLOW, Instance, PLAIN, WOOD};
use crate::shapes::Shape::*;

const PLANKS: [u32; 3] = [0x86603e, 0x785436, 0x90684a];
/// 북쪽 벽의 바로 앞.
const WALL: f32 = -5.7;

/// `at`은 방의 서쪽 끝 x다.
pub fn decor(out: &mut Vec<Instance>, level: &Level, at: f32) {
    let mut rig = Rig { material: WOOD, ..Rig::new(out, Vec3::X * at, Quat::IDENTITY) };
    // 가장자리의 풀은 남기고 가운데에 널을 깐다.
    let deck = |b: &&sim::level::Block| b.look == Look::Prop && b.half.x > 1.3 && b.half.z == 6.0;
    let decks = level.blocks.iter().filter(deck).map(|b| [b.center.x - at - b.half.x, b.center.x - at + b.half.x, b.center.y + b.half.y]);
    for [west, east, y] in decks.chain([[4.0, 48.0, 0.0]]).filter(|d| d[0] > 0.0 && d[1] < 48.1) {
        for n in 0..(east - west) as u32 {
            rig.part(Box, [west + 0.5 + n as f32, y + 0.02, 0.0], [0.97, 0.06, 10.4], PLANKS[n as usize % 3]);
        }
    }

    // 벽에 걸린 큰 톱니와 가운데 굴대. 위험한 쇠 톱니와 달리 나무 빛이고 벽에 붙어 있다.
    rig.material = PLAIN;
    for n in 0..13 {
        rig.part(Shaft, [21.0, n as f32 * 4.0, WALL], [0.9, 1.0, 0.6], WARM);
    }
    for (x, y, size, turn) in [(21.0, 29.5, 3.0, 0.0), (26.1, 31.4, 2.1, 0.2), (21.0, 17.5, 2.4, 0.1), (36.5, 31.0, 2.6, 0.0), (41.2, 33.4, 2.0, 0.25), (9.0, 15.0, 2.6, 0.0), (13.6, 17.0, 1.9, 0.2), (35.0, 16.0, 3.0, 0.1), (40.6, 13.8, 2.2, 0.3), (43.0, 45.0, 2.4, 0.0)] {
        rig.turned(Gear, Vec3::new(x, y, WALL), Quat::from_rotation_z(turn), Vec3::new(size, size, 0.5), hex(0x6e4c30));
        rig.turned(Gear, Vec3::new(x, y, WALL + 0.2), Quat::from_rotation_z(-turn), Vec3::new(size * 0.3, size * 0.3, 0.6), hex(0x4a5058));
    }
    // 날개를 타고 오르는 자리 뒤에 펼친 풍차 날개
    let hub = Vec3::new(9.6, 30.0, WALL);
    for n in 0..4 {
        rig.turned(Sail, hub, Quat::from_rotation_z(0.5 + n as f32 * FRAC_PI_2), Vec3::ONE, Vec3::ONE);
    }
    rig.turned(Gear, hub + Vec3::Z * 0.2, Quat::IDENTITY, Vec3::new(0.7, 0.7, 0.5), hex(0xa9823a));

    // 둥근 창. 오를수록 볕이 밝다.
    for (x, y) in [(16.0, 8.0), (44.0, 9.0), (34.5, 27.5), (12.0, 41.0), (32.0, 38.0), (24.0, 48.5), (36.0, 48.5)] {
        let at = Vec3::new(x, y, WALL - 0.28);
        rig.turned(Rose, at, Quat::IDENTITY, Vec3::splat(0.62), Vec3::ONE);
        rig.material = GLOW;
        rig.turned(RoseGlass, at, Quat::IDENTITY, Vec3::splat(0.62), hex(0x9cc4d8));
        rig.material = PLAIN;
    }

    // 북쪽 구석의 곡식 자루
    for (x, y) in [(10.6, 0.0), (22.5, 0.0), (31.5, 0.0), (9.5, 5.5), (17.5, 11.0), (33.0, 23.0), (15.0, 23.0), (17.0, 35.5), (30.0, 42.5), (16.0, 47.0)] {
        rig.turned(Sacks, Vec3::new(x + 0.5, y, -4.9), Quat::from_rotation_y((x * 7.0).sin() * 0.4), Vec3::ONE, Vec3::ONE);
    }

    // 뛰어내리는 통의 바닥에 쌓인 밀짚
    for z in [-2.4, 0.0, 2.4] {
        rig.turned(Litter, Vec3::new(1.9, 0.06, z), Quat::from_rotation_y(z), Vec3::new(1.5, 0.5, 1.5), Vec3::ONE);
    }
    // 가는 쪽: 1층은 서쪽 단으로, 나머지는 다음 단으로
    for (x, y, west) in [(17.0, 0.0, true), (10.8, 5.5, false), (24.0, 11.0, false), (32.0, 23.0, true), (18.5, 35.5, false), (30.0, 42.5, true), (30.0, 0.0, false)] {
        guidepost(out, Vec3::new(at + x, y, -4.0), Quat::from_rotation_y(if west { PI } else { 0.0 }), 1.2);
    }
}
