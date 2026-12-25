//! 거꾸로 선 성의 구르는 방. 네 면은 정원, 온실, 태엽 탑, 심장의 방이라 구를 때마다 다른 방에 내려선다.

use glam::{Quat, Vec3};
use sim::World;
use sim::heart::drum::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::{GOLD, THEME, rose};
use crate::models::{Rig, hex, prop};
use crate::render::{GLOW, Instance, PLAIN, STONE, WOOD};
use crate::shapes::Shape::*;

/// 면마다 바닥의 두 빛깔과 융단, 가구의 빛깔.
const FACES: [([u32; 2], u32, u32); 4] = [
    ([0x8a80a4, 0x7b7194], 0x2f6a68, 0x4a3448),
    ([0x8e9a90, 0x7f8b82], 0x8a6a2c, 0x4a3424),
    ([0xa09080, 0x8f8071], 0x4a3c78, 0x54382a),
    ([0x7c8c9c, 0x6d7d8d], 0x5a3a60, 0x3c3446),
];

/// 돌지 않는 것: 양 끝의 벽과 문틀.
pub fn decor(out: &mut Vec<Instance>) {
    let mut rig = Rig { material: STONE, ..Rig::new(out, AXIS, Quat::IDENTITY) };
    let (wide, [door, high]) = (HALF * 1.5, DOOR);
    let color = THEME.wall.1;
    let upper = HALF - 4.0;
    rig.part(Box, [LONG + 0.5, 0.0, 0.0], [1.0, wide * 2.0, wide * 2.0], color);
    rig.material = STONE;
    for (low, top) in [(-HALF, high - HALF), (upper, HALF)] {
        for side in [-1.0, 1.0] {
            rig.part(Box, [-0.5, (low + top) / 2.0, side * (door + 0.25)], [1.3, top - low, 0.5], THEME.trim);
        }
    }
    // 서쪽 벽은 금빛 창살뿐이라, 뒤에서 따라오는 화면에도 긴 길에서도 안이 들여다보인다.
    rig.material = PLAIN;
    for n in -4..=4i32 {
        let at = n as f32 * 3.2;
        if n.abs() > 1 {
            rig.part(Box, [-0.5, 0.0, at], [0.18, HALF * 2.0, 0.18], GOLD);
        }
        for side in [-1.0, 1.0] {
            rig.part(Box, [-0.5, at, side * (HALF + door) / 2.0], [0.18, 0.18, HALF - door], GOLD);
        }
    }
    for side in [-1.0, 1.0] {
        rig.part(Box, [-0.5, side * HALF, 0.0], [0.8, 0.8, HALF * 2.0 + 0.8], 0x7a6030);
        rig.part(Box, [-0.5, 0.0, side * HALF], [0.8, HALF * 2.0, 0.8], 0x7a6030);
    }
    // 동쪽 벽의 커다란 둥근 창. 방이 구르는 동안에도 제자리라 얼마나 굴렀는지 보인다.
    rose(out, AXIS + Vec3::X * (LONG - 0.05), 2.8, Quat::from_rotation_y(-FRAC_PI_2));
}

pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32) {
    let Some(floor) = world.level.floor.as_ref() else { return };
    let Some(drum) = &floor.drum else { return };
    // 위아래 길의 끝에서부터 들여다보인다.
    if !world.players.iter().flatten().any(|p| floor.room(p.pos) == floor.room(AXIS) && p.pos.x > WEST - 60.0) {
        return;
    }
    let rolled = Quat::from_rotation_x(drum.angle());
    for (face, (floors, rug, wood)) in FACES.into_iter().enumerate() {
        let mut rig = Rig { material: STONE, ..Rig::new(out, AXIS, rolled * lay(face)) };
        for (n, x) in [LONG / 6.0, LONG / 2.0, LONG * 5.0 / 6.0].into_iter().enumerate() {
            rig.part(Box, [x, -HALF - 0.5, 0.0], [LONG / 3.0, 1.0, HALF * 2.0 + 2.0], floors[n % 2]);
        }
        rig.material = PLAIN;
        rig.part(Box, [LONG / 2.0, -HALF + 0.02, 0.0], [LONG * 0.86, 0.05, 5.0], rug);
        for side in [-1.0, 1.0] {
            rig.part(Box, [LONG / 2.0, -HALF + 0.03, side * 2.3], [LONG * 0.86, 0.06, 0.24], GOLD);
            // 모서리의 금빛 기둥
            rig.part(Box, [LONG / 2.0, -HALF + 0.2, side * (HALF - 0.2)], [LONG, 0.4, 0.4], GOLD);
        }
        for &(x, z, size) in FURNITURE[face] {
            let at = |y: f32| Vec3::new(x, y - HALF, z);
            rig.material = WOOD;
            rig.turned(Box, at(size.y / 2.0), Quat::IDENTITY, size, hex(wood));
            rig.material = PLAIN;
            rig.turned(Box, at(size.y - 0.1), Quat::IDENTITY, size.with_y(0.24) + Vec3::new(0.16, 0.0, 0.16), hex(GOLD));
        }
        // 가장자리에 놓인 살림. 부딪치지 않게 모서리에만 둔다.
        let turn = rolled * lay(face);
        for (n, (x, side)) in [(2.0, -1.0), (15.0, 1.0), (28.0, -1.0), (28.0, 1.0)].into_iter().enumerate() {
            let shape = [Armchair, GildedUrn, Candelabra, Reliquary][(n + face) % 4];
            prop(out, shape, AXIS + turn * Vec3::new(x, -HALF, side * (HALF - 1.4)), turn * Quat::from_rotation_y(if side > 0.0 { PI } else { 0.0 }), 1.3);
        }
    }
    // 구르는 동안 축을 도는 빛
    let mut rig = Rig { material: GLOW, ..Rig::new(out, AXIS, Quat::IDENTITY) };
    let spin = if drum.ticks > 0 { 5.0 } else { 0.6 };
    for n in 0..16 {
        let turn = Quat::from_rotation_x(time * spin + n as f32 * TAU / 16.0);
        rig.turned(Rock, Vec3::X * (3.0 + n as f32 * 1.6) + turn * Vec3::Y * 3.0, turn, Vec3::splat(0.35), hex([0x7fe9f5, 0xffd66b][n % 2]));
    }
    // 나가는 문 위의 등. 구를 때마다 하나씩 켜지고, 다 켜지면 창살이 내려간다.
    let [door, high] = DOOR;
    let mut rig = Rig { material: PLAIN, ..Rig::new(out, AXIS.with_y(high + 0.7), Quat::IDENTITY) };
    rig.part(Box, [-0.5, 0.0, 0.0], [1.0, 1.4, door * 2.0 + 1.0], 0x7a6030);
    for n in 0..TURNS {
        let lit = drum.turned > n;
        rig.material = if lit { GLOW } else { PLAIN };
        for side in [-1.0, 1.0] {
            rig.part(Ball, [side * 0.55 - 0.5, 0.0, (n as f32 - (TURNS - 1) as f32 / 2.0) * 2.4], [0.5, 0.95, 0.95], if lit { 0x7fe9f5 } else { 0x4a3550 });
        }
    }
    // 창살은 마지막에 구를 때 내려간다.
    let bars = &world.level.blocks[drum.bars.0];
    let mut rig = Rig { material: PLAIN, ..Rig::new(out, bars.center, Quat::IDENTITY) };
    for n in 0..9 {
        rig.part(Cylinder, [0.0, 0.0, (n as f32 - 4.0) * 0.75], [0.2, bars.half.y * 2.0, 0.2], GOLD);
    }
    for y in [-0.6, 0.6] {
        rig.part(Box, [0.0, y * bars.half.y, 0.0], [0.26, 0.24, bars.half.z * 2.0], 0x7a6030);
    }
}
