//! 거꾸로 선 성. 천장이던 궁륭의 밑면을 밟고 지나가고, 돌아올 때는 매달린 첨탑 밑의 둑길을 걷는다.
//!
//! 밟을 길은 회칠한 밝은 궁륭과 돌판이고, 거꾸로 선 살림은 어둡게 물러나 있다. 샹들리에의 초만이 두 길을 데운다.

use glam::{EulerRot, Quat, Vec3};
use sim::World;
use sim::heart::layout::{EAVES, INVERT};
use sim::heart::upside::{BENDS, CHASMS, FALLEN, HOUSE, PADS, SUNK, VAULTS, WIDE, top};
use std::f32::consts::{FRAC_PI_2, PI};

use super::stump::{EMBER, path, stone};
use crate::dressing::heart as relics;
use crate::models::{hex, instance};
use crate::render::{BRICK, Instance, PLAIN};
use crate::shapes::Shape::*;
use crate::{devices, fx};

/// 윗길에서 머리 위의 뒤집힌 바닥까지.
const CEILING: f32 = 11.4;
/// 아랫길에 매단 등: x, y, z. 첨탑에서 사슬로 내려와 굽이의 안쪽을 비춘다.
const LAMPS: [(f32, f32, f32); 11] = [(118.0, 5.6, 3.4), (109.0, 6.6, 2.0), (100.6, 6.4, 3.6), (93.6, 5.4, -4.6), (78.0, 5.4, -3.6), (66.0, 5.6, 4.2), (48.6, 5.0, 0.6), (42.4, 4.4, -2.0), (30.0, 5.6, 3.6), (18.0, 5.6, -3.0), (8.0, 5.6, 3.0)];
/// 위로 자란 샹들리에의 x와 z. 길의 가장자리에 서고, 빛은 길에 닿는다.
const TREES: [(f32, f32); 8] = [(4.0, 5.0), (12.8, -5.0), (29.0, 5.0), (39.0, -5.0), (61.4, 5.0), (73.0, -5.0), (88.0, 5.0), (125.8, -5.0)];
/// 매달린 첨탑: x, z, 크기. 길 위로는 떨어지는 돌을 문 셋이 걸린다.
const SPIRES: [(f32, f32, f32); 14] = [(113.0, 5.0, 0.62), (104.5, 5.0, 0.6), (97.0, -3.6, 0.62), (117.5, -8.6, 1.0), (107.0, -8.0, 0.8), (88.0, 9.0, 1.05), (81.0, -9.2, 1.1), (70.5, 9.6, 0.9), (63.0, -9.0, 1.0), (47.0, 7.6, 1.05), (38.5, 9.0, 0.85), (28.5, 5.4, 0.62), (19.5, 4.6, 0.8), (6.0, 5.2, 0.7)];

pub fn decor(out: &mut Vec<Instance>) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(INVERT + x, y, z);
    let still = Quat::IDENTITY;
    // 윗길
    for ([a, b], deep) in VAULTS {
        let cuts = if deep == 0.0 { ((b - a) / 3.2).round() as i32 } else { 4 };
        for n in 0..cuts {
            let x = |k: i32| a + (b - a) * k as f32 / cuts as f32;
            let (from, to) = (v(x(n), top(x(n) + 1e-3), 0.0), v(x(n + 1), top(x(n + 1) - 1e-3), 0.0));
            let way = to - from;
            let pitch = Quat::from_rotation_z(way.y.atan2(way.x)) * Quat::from_rotation_y(if n % 2 == 0 { 0.0 } else { PI });
            path(out, FlipVault, from.midpoint(to), pitch, Vec3::new(way.length() / 3.0 + 0.01, 1.0, 1.0));
        }
        for x in [a + 0.35, b - 0.35] {
            stone(out, FlipRib, v(x, EAVES + 0.04, 0.0), still, Vec3::ONE);
            for z in [-6.3, 6.3] {
                stone(out, FlipColumn, v(x, EAVES + 1.1, z), still, Vec3::new(1.0, 0.79, 1.0));
            }
        }
    }
    for x in (0..11).map(|n| 6.0 + 12.2 * n as f32) {
        // 머리 위는 이 홀의 바닥이다. 창살 벽이 지나는 칸은 비운다.
        stone(out, FlipFloor, v(x, EAVES + CEILING, 0.0), Quat::from_rotation_y(if (x as i32) % 2 == 0 { 0.0 } else { PI }), Vec3::ONE);
    }
    for (x, z) in TREES {
        out.push(instance(FlipTree, v(x, EAVES + 0.35, z), Quat::from_rotation_y(x), Vec3::splat(0.95), Vec3::splat(1.4).extend(1.0), PLAIN));
    }
    stone(out, FlipGallery, v(0.0, EAVES, -6.0), still, Vec3::ONE);
    stone(out, FlipSluice, v(100.0, EAVES, 0.0), still, Vec3::ONE);
    // 골의 두 옆은 궁륭의 어깨가 드러난 돌벽이다. 가시는 `dress`가 깐다.
    for [a, b] in CHASMS {
        for (x, turn) in [(a, FRAC_PI_2), (b, -FRAC_PI_2)] {
            for z in [-3.0, 3.0] {
                stone(out, TierPier, v(x, EAVES - 1.0, z), Quat::from_rotation_y(turn), Vec3::new(1.5, 0.62, 0.35));
            }
        }
        for n in 0..((b - a) / 3.0).ceil() as i32 {
            stone(out, Causeway, v(a + 1.5 + 3.0 * n as f32, EAVES - SUNK, 0.0), still, Vec3::new(3.2 / 4.83, 0.8, 12.6 / 13.6));
        }
    }
    // 아랫길: 굽이마다 구덩이에서 솟은 기둥이 받친다.
    for bend in BENDS {
        for w in bend.windows(2) {
            let (from, to) = (v(w[0].x, w[0].y, w[0].z), v(w[1].x, w[1].y, w[1].z));
            let way = to - from;
            let rot = Quat::from_euler(EulerRot::YZX, -way.z.atan2(way.x), way.y.atan2(way.x.hypot(way.z)), 0.0);
            let count = (way.length() / 4.5).round().max(1.0);
            for k in 0..count as i32 {
                path(out, Causeway, from.lerp(to, (k as f32 + 0.5) / count), rot, Vec3::new(way.length() / count / 4.83, 1.0, WIDE * 2.0 / 13.6));
            }
        }
        for at in &bend[1..bend.len() - 1] {
            path(out, BendPad, v(at.x, at.y + 0.02, at.z), Quat::from_rotation_y(at.x), Vec3::ONE);
        }
    }
    for ([a, b], wide) in PADS {
        let count = ((b - a) / 4.8).round().max(1.0);
        for k in 0..count as i32 {
            path(out, Causeway, v(a + (b - a) * (k as f32 + 0.5) / count, 0.0, 0.0), Quat::from_rotation_y(if k % 2 == 0 { 0.0 } else { PI }), Vec3::new((b - a) / count / 4.83, 1.0, wide * 2.0 / 13.6));
            for turn in [0.0, PI] {
                stone(out, TierPier, v(a + (b - a) * (k as f32 + 0.5) / count, -1.0, 0.0), Quat::from_rotation_y(turn), Vec3::new((b - a) / count / 2.0, 1.8, 2.4));
            }
        }
    }
    // 서쪽 홀에 떨어진 궁륭. 그 위에 머리 위로 뚫린 자리의 조각과 부러진 기둥이 흩어졌다.
    for (n, w) in FALLEN.windows(2).enumerate() {
        let (from, to) = (v(w[0][0], w[0][1], 0.0), v(w[1][0], w[1][1], 0.0));
        let way = to - from;
        path(out, FlipVault, from.midpoint(to), Quat::from_rotation_z(way.y.atan2(way.x)) * Quat::from_rotation_y(if n % 2 == 0 { 0.0 } else { PI }), Vec3::new(way.length() / 3.0 + 0.02, 1.0, 1.0));
    }
    for (x, turn) in [(7.6, 0.0), (18.4, PI)] {
        stone(out, FlipRib, v(x, 0.02, 0.0), Quat::from_rotation_y(turn), Vec3::ONE);
    }
    stone(out, FlipHouse, v(HOUSE, 0.0, 0.0), still, Vec3::ONE);
    for (n, (x, z, size)) in SPIRES.into_iter().enumerate() {
        out.push(instance(FlipSpire, v(x, 19.6, z), Quat::from_rotation_y(n as f32 * 1.3), Vec3::splat(size), Vec3::splat(1.9).extend(1.0), BRICK));
    }
    // 서쪽 홀의 벽: 뒤집힌 회랑이 두 번 더 이어진다.
    for x in [14.0, 0.0] {
        stone(out, FlipGallery, v(x + if x == 0.0 { 0.0 } else { 14.0 }, 7.3, -6.0), Quat::from_rotation_z(0.0), Vec3::new(if x == 0.0 { 1.0 } else { -1.0 }, 1.0, 1.0));
    }
    for x in [4.0, 11.0, 18.0, 25.0, 32.0, 62.5, 73.0, 123.0, 134.0] {
        for z in [-6.5, 6.5] {
            stone(out, FlipColumn, v(x, 0.0, z), still, Vec3::new(1.0, 1.5, 1.0));
        }
    }
    for (x, y, z) in LAMPS {
        relics::lamp(out, v(x, y, z), Quat::from_rotation_y(x), 1.3);
        devices::cord(out, CordChain, v(x, y, z), v(x, 19.4, z), 1.2);
    }
    for (x, z) in [(31.0, -5.0), (3.0, 5.0), (52.0, -5.0), (72.5, 5.0), (90.0, -5.2), (121.5, -5.0), (134.0, 5.0)] {
        super::candle(out, v(x, 0.0, z));
    }
}

pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, _: f32) {
    if world.players.iter().any(Option::is_some) && world.room() != Some(3) {
        return;
    }
    let v = |x: f32, y: f32, z: f32| Vec3::new(INVERT + x, y, z);
    let warm = hex(EMBER);
    // 뒤집힌 성에서도 불꽃은 위로 오른다. 초의 끝이 아래라, 불꽃이 초를 거슬러 핥는다. 남쪽의 것은 카메라 앞에서 비쳐 보이므로 불꽃을 그리지 않는다.
    for (n, (x, z)) in TREES.into_iter().enumerate().filter(|t| t.1.1 < 0.0) {
        let foot = v(x, EAVES + 0.35, z);
        for k in 0..4 {
            let at = foot + Quat::from_rotation_y(x - (k * 2) as f32 * PI / 4.0) * Vec3::new(1.43, 3.26, 0.0);
            fx::flame(out, at, 0.5, 0.9, n as u32 * 8 + k);
        }
        fx::sprite(out, foot + Vec3::Y * 3.6, 5.0, (warm, 0.4 + 0.04 * (time * 5.0 + x).sin()), (0, 0.0, 0.0));
    }
    // 첨탑의 창에서 새는 빛이 길을 찾아 준다.
    for (x, z, size) in SPIRES {
        fx::sprite(out, v(x, 19.6 - 4.0 * size, z), 6.5 * size, (hex(0xffd9a0), 0.55), (0, 0.0, 0.0));
    }
    // 구덩이 밑에서 창백한 빛이 비쳐 올라 매달린 성의 밑면을 훑는다.
    for n in 0..9 {
        let at = v(40.0 + 9.6 * n as f32, -12.0, if n % 2 == 0 { -4.0 } else { 5.0 });
        fx::sprite(out, at, 20.0, (hex(0x7f9be0), 0.3 + 0.04 * (time * 0.8 + n as f32).sin()), (0, 0.0, 0.0));
    }
    // 뒤집힌 바닥의 깔개를 따라 놓인 촛불
    for n in 0..11 {
        for side in [-1.0, 1.0] {
            fx::sprite(out, v(3.0 + 12.2 * n as f32, EAVES + CEILING - 0.8, side * 1.9), 3.2, (warm, 0.55), (0, 0.0, 0.0));
        }
    }
    devices::cord(out, CordChain, v(47.5, EAVES + 6.6, 0.0), v(47.5, EAVES + CEILING, 0.0), 1.6);
    devices::cord(out, CordChain, v(56.0, EAVES + 6.6, 0.0), v(56.0, EAVES + CEILING, 0.0), 1.6);
}
