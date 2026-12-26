//! 바람 풍차의 속: 위로 갈수록 좁아지는 탑, 도는 굴대와 바퀴, 창밖을 지나는 날개, 매달린 솥과 곡식 자루. 탑의 모형은 `assets/dressing/mill.py`가 굽는다.

use glam::{Quat, Vec3};
use sim::World;
use sim::garden::mill::BRAKE;
use sim::level::{Level, Look};
use std::f32::consts::{FRAC_PI_2, PI};

use super::SPANS;

use crate::rooms::candles;
use crate::models::{Rig, guidepost, instance};
use crate::render::{BRICK, Instance, PLAIN, WOOD};
use crate::shapes::Shape::{self, *};
use crate::theatre::{PROUD, stone};

/// 기름때가 앉은 쇠.
const IRON: u32 = 0x4c4f54;
/// 탑의 가운데와 폭, 단의 북쪽 끝. 뒷벽과의 사이에 굴대와 바퀴가 돈다.
const MIDDLE: f32 = 24.0;
const WIDE: f32 = 48.0;
const NORTH: f32 = -6.0;
const AXLE: f32 = -11.5;
/// 날개가 달린 바람굴대. 뒷벽 바깥에서 돌며 무너진 창을 지난다.
const HUB: Vec3 = Vec3::new(36.0, 30.5, -21.5);

/// `at`은 방의 서쪽 끝 x다.
pub fn decor(out: &mut Vec<Instance>, level: &Level, at: f32) {
    let still = Quat::IDENTITY;
    let v = |x: f32, y: f32, z: f32| Vec3::new(at + x, y, z);
    // 탑의 껍데기. 잘린 옆벽은 밑으로 갈수록 두껍고, 뒷벽은 사람이 지나는 면에서 멀리 둥글게 물러나 있다.
    for (n, shape) in [MillBackA, MillBackB, MillBackC].into_iter().enumerate() {
        // 멀리 물러난 벽이라 앞의 것보다 밝혀야 돌이 읽힌다.
        out.push(instance(shape, v(MIDDLE, n as f32 * 17.0, NORTH), still, Vec3::ONE, Vec3::splat(1.45).extend(1.0), BRICK));
    }
    stone(out, MillGround, v(MIDDLE, PROUD, NORTH), still, Vec3::ONE);
    timber(out, MillCap, v(MIDDLE, 51.0, NORTH), still, Vec3::ONE);
    for (shape, y) in [(MillPostsA, 12.5), (MillPostsB, 37.5)] {
        timber(out, shape, v(MIDDLE, y, NORTH), still, Vec3::ONE);
    }
    let east = Vec3::new(-1.0, 1.0, 1.0);
    for (shape, x, y, size) in [(MillFlankA, 0.0, 0.0, Vec3::ONE), (MillFlankB, 0.0, 26.0, Vec3::ONE), (MillFlankA, WIDE, 0.0, east), (MillFlankB, WIDE, 26.0, east)] {
        stone(out, shape, v(x, y, 0.0), still, size);
    }
    stone(out, MillStones, v(MIDDLE, PROUD, AXLE), still, Vec3::ONE);

    // 단과 칸막이. 문이나 막이 아닌, 방의 깊이를 다 채운 것이다.
    for b in level.blocks.iter().filter(|b| b.look == Look::Stage && b.half.z == 6.0 && (0.0..WIDE).contains(&(b.center.x - at)) && b.half.y > 0.0) {
        let (wide, tall) = (b.half.x * 2.0, b.half.y * 2.0);
        let (top, foot) = (b.center + Vec3::Y * b.half.y, b.center - Vec3::Y * b.half.y);
        if wide > 15.0 && tall > 2.0 {
            timber(out, MillBin, foot, still, Vec3::new(wide / 15.4, 1.0, 1.0));
        } else if tall < 1.0 {
            let count = (wide / 3.0).round().max(1.0);
            for n in 0..count as u32 {
                let x = (n as f32 + 0.5) * wide / count - b.half.x;
                timber(out, [MillDeckA, MillDeckB][(n % 2) as usize], top + Vec3::new(x, PROUD, 0.0), still, Vec3::new(wide / count / 3.0, 1.0, 1.0));
            }
            for (side, turn) in [(1.0, 0.0), (-1.0, PI)] {
                timber(out, MillEnd, top + Vec3::new(side * b.half.x, PROUD, 0.0), Quat::from_rotation_y(turn), Vec3::ONE);
            }
        } else {
            let count = (tall / 2.0).round().max(1.0);
            for n in 0..count as u32 {
                stone(out, MillPier, foot + Vec3::Y * n as f32 * tall / count, still, Vec3::new(wide, tall / count / 2.0, 1.0));
            }
        }
    }

    let mut rig = Rig::new(out, Vec3::X * at, Quat::IDENTITY);
    // 허공의 장치를 매단 대들보와 사슬: 우리의 바람개비, 솥, 날개 뒤의 바람개비
    rig.material = WOOD;
    for (x, low, high, z) in [(22.5, 3.75, 10.3, -1.2), (22.0, 13.4, 18.5, -2.5), (46.0, 23.75, 34.8, 0.0)] {
        for side in [-1.0, 1.0] {
            rig.part(Box, [x + side * 1.35, (low + high) / 2.0, z - 0.2], [0.14, high - low, 0.14], 0x4a5058);
        }
        rig.part(Box, [x, low - 0.12, z], [2.9, 0.22, 1.5], IRON);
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
        [9.0, 0.0, -12.0], [17.0, 0.0, -14.0], [33.0, 0.0, -14.0], [41.0, 0.0, -11.0],
        [8.0, 17.0, -13.2], [40.0, 17.0, -13.4], [13.0, 34.0, -13.0], [24.0, 34.0, -14.4], [36.0, 34.0, -13.4],
        [13.4, 0.0, -4.9], [20.4, 0.0, -4.9], [33.8, 0.0, -4.9], [43.4, 0.0, -4.9], [7.4, 5.5, -4.9], [27.2, 11.0, -4.9], [46.6, 17.5, -4.9], [18.4, 19.2, -4.9],
        [10.6, 23.0, -4.9], [37.0, 23.0, -4.9], [20.0, 35.5, -4.9], [45.0, 35.5, -4.9], [21.6, 42.5, -4.9], [37.6, 42.5, -4.9], [15.6, 47.0, -4.9],
    ]);
}

/// 볕에 바랜 나무로 짠 것.
fn timber(out: &mut Vec<Instance>, shape: Shape, at: Vec3, turn: Quat, size: Vec3) {
    out.push(instance(shape, at, turn, size, Vec3::new(1.9, 1.85, 1.8).extend(1.0), PLAIN));
}

/// 도는 것: 바람을 받아 늘 천천히 도는 날개와, 제동 장치가 풀려야 물리는 굴대와 바퀴.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32) {
    let west = Vec3::X * SPANS[4][0];
    // 날개 하나가 16초마다 창을 지난다. 흔들림이 적은 설정에서는 사람 뒤에서 아무것도 휩쓸지 않는다.
    let sails = if world.calm { 0.5 } else { time * 0.1 };
    let freed = world.level.group_on(BRAKE, world.tick);
    let turn = if freed && !world.calm { time * 0.5 } else { (time * 0.7).sin() * 0.02 };
    stone(out, MillHub, west + HUB, Quat::from_rotation_y(PI) * Quat::from_rotation_z(sails), Vec3::ONE);
    for n in 0..4 {
        timber(out, MillSail, west + HUB, Quat::from_rotation_z(-sails - n as f32 * FRAC_PI_2), Vec3::ONE);
    }
    timber(out, MillBrake, west + HUB.with_z(-12.6), Quat::from_rotation_z(-sails), Vec3::ONE);
    let axle = west + Vec3::new(MIDDLE, 0.0, AXLE);
    for n in 0..4 {
        timber(out, MillShaft, axle + Vec3::Y * (1.8 + n as f32 * 12.0), Quat::from_rotation_y(turn), Vec3::ONE);
    }
    for (y, size) in [(15.0, 1.0), (31.0, 0.92), (45.6, 0.8)] {
        timber(out, MillSpur, axle + Vec3::Y * y, Quat::from_rotation_y(turn), Vec3::splat(size));
    }
}
