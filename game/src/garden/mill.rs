//! 바람 풍차의 속. 나무 바닥, 벽에 걸린 톱니와 날개, 매달린 솥, 곡식 자루.

use glam::{Quat, Vec3};
use sim::level::{Level, Look};
use std::f32::consts::{FRAC_PI_2, PI};

use super::WARM;
use crate::rooms::candles;
use crate::models::{Rig, guidepost, hex};
use crate::render::{GLOW, Instance, PLAIN, WOOD};
use crate::shapes::Shape::*;

const PLANKS: [u32; 3] = [0x6e5842, 0x62503c, 0x766048];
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
    for (x, y, size, turn) in [(21.0, 28.6, 3.0, 0.0), (25.8, 30.0, 2.1, 0.2), (8.4, 19.4, 2.1, 0.1), (45.6, 21.4, 2.3, 0.0), (45.0, 31.6, 2.6, 0.25), (9.0, 15.0, 2.6, 0.0), (13.6, 17.0, 1.9, 0.2), (35.0, 16.0, 3.0, 0.1), (40.6, 13.8, 2.2, 0.3), (43.0, 45.0, 2.4, 0.0)] {
        rig.turned(Gear, Vec3::new(x, y, WALL), Quat::from_rotation_z(turn), Vec3::new(size, size, 0.5), hex(0x4c4f54));
        rig.turned(Gear, Vec3::new(x, y, WALL + 0.2), Quat::from_rotation_z(-turn), Vec3::new(size * 0.3, size * 0.3, 0.6), hex(0x7a6a48));
    }
    // 날개를 타고 오르는 자리 뒤에 펼친 풍차 날개
    let hub = Vec3::new(9.6, 30.0, WALL);
    for n in 0..4 {
        rig.turned(Sail, hub, Quat::from_rotation_z(0.5 + n as f32 * FRAC_PI_2), Vec3::ONE, Vec3::new(0.62, 0.62, 0.60));
    }
    rig.turned(Gear, hub + Vec3::Z * 0.2, Quat::IDENTITY, Vec3::new(0.7, 0.7, 0.5), hex(0xa9823a));

    // 둥근 창. 오를수록 볕이 밝다.
    for (x, y) in [(9.0, 9.4), (44.0, 9.0), (10.6, 41.0), (42.6, 38.6), (24.0, 48.5), (36.0, 48.5)] {
        let at = Vec3::new(x, y, WALL - 0.28);
        rig.turned(Rose, at, Quat::IDENTITY, Vec3::splat(0.62), Vec3::ONE);
        rig.material = GLOW;
        rig.turned(RoseGlass, at, Quat::IDENTITY, Vec3::splat(0.62), hex(0x90b4c8));
        rig.material = PLAIN;
    }

    // 허공의 장치를 매단 대들보와 사슬: 우리의 바람개비, 솥, 날개 뒤의 바람개비
    rig.material = WOOD;
    for (x, low, high, z) in [(22.5, 3.75, 10.3, -1.2), (22.0, 13.4, 18.5, -2.5), (46.0, 23.75, 34.8, 0.0)] {
        for side in [-1.0, 1.0] {
            rig.part(Box, [x + side * 1.35, (low + high) / 2.0, z - 0.2], [0.14, high - low, 0.14], 0x4a5058);
        }
        rig.part(Box, [x, low - 0.12, z], [2.9, 0.22, 1.5], PLANKS[1]);
    }
    rig.material = PLAIN;

    // 북쪽 구석의 곡식 자루
    for (x, y) in [(10.6, 0.0), (18.0, 11.0), (33.0, 23.0), (41.0, 35.5)] {
        rig.turned(Sacks, Vec3::new(x + 0.5, y, -4.9), Quat::from_rotation_y((x * 7.0).sin() * 0.4), Vec3::ONE, Vec3::ONE);
    }

    // 뛰어내리는 통의 바닥에 쌓인 밀짚
    for z in [-2.4, 0.0, 2.4] {
        rig.turned(Litter, Vec3::new(1.9, 0.06, z), Quat::from_rotation_y(z), Vec3::new(1.5, 0.5, 1.5), Vec3::new(0.55, 0.53, 0.48));
    }
    // 가는 쪽: 1층은 서쪽 단으로, 나머지는 다음 단으로
    for (x, y, west) in [(17.0, 0.0, true), (10.8, 5.5, false), (24.0, 11.0, false), (15.0, 23.0, true), (17.6, 35.5, false), (42.8, 35.5, false), (30.0, 42.5, true), (27.0, 0.0, false)] {
        guidepost(out, Vec3::new(at + x, y, -4.0), Quat::from_rotation_y(if west { PI } else { 0.0 }), 1.2);
    }
    candles(out, at, &[
        [13.4, 0.0, -4.9], [20.4, 0.0, -4.9], [33.8, 0.0, -4.9], [43.4, 0.0, -4.9], [7.4, 5.5, -4.9], [27.2, 11.0, -4.9], [46.6, 17.5, -4.9], [18.4, 19.2, -4.9],
        [10.6, 23.0, -4.9], [37.0, 23.0, -4.9], [20.0, 35.5, -4.9], [45.0, 35.5, -4.9], [21.6, 42.5, -4.9], [37.6, 42.5, -4.9], [15.6, 47.0, -4.9],
    ]);
}
