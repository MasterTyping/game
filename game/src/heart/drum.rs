//! 거꾸로 선 성의 구르는 방. 네 면은 정원, 온실, 태엽 탑, 심장의 방이라 구를 때마다 다른 방에 내려선다.

use glam::{Quat, Vec3};
use sim::World;
use sim::heart::drum::*;
use std::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_2, PI, TAU};

use super::{GOLD, THEME, rose};
use crate::models::{Rig, hex, instance, prop};
use crate::render::{BRICK, GLOW, Instance, PLAIN, STONE};
use crate::shapes::Shape::{self, *};
use crate::{devices, fx};

/// 창살의 틀
const IRON: u32 = 0x4a4650;

/// 면마다의 바닥과 거기 박힌 빛, 등의 빛깔, 돌관의 빛깔: 정원, 온실, 태엽 탑, 심장의 방.
const FACES: [(Shape, Option<Shape>, u32, u32); 4] = [
    (DrumMeadow, None, 0xd8f090, 0x8a9478),
    (DrumHouse, Some(DrumHousePane), 0x80f0d0, 0x6c8078),
    (DrumDial, None, 0xffc060, 0x8a7458),
    (DrumVein, Some(DrumVeinGlow), 0xff6a70, 0x605a70),
];

/// 막힌 홍예를 두른 돌관. 부딪히는 상자를 꼭 채우고 뚜껑의 돌띠만 조금 나온다.
fn tomb(out: &mut Vec<Instance>, foot: Vec3, turn: Quat, size: Vec3, color: u32) {
    let mut rig = Rig { material: STONE, ..Rig::new(out, foot, turn) };
    rig.turned(Box, Vec3::Y * size.y / 2.0, Quat::IDENTITY, size - Vec3::new(0.3, 0.02, 0.3), hex(color));
    rig.part(Box, [0.0, 0.12, 0.0], [size.x, 0.24, size.z], THEME.trim);
    rig.part(Box, [0.0, size.y - 0.4, 0.0], [size.x, 0.24, size.z], THEME.trim);
    rig.part(Box, [0.0, size.y - 0.14, 0.0], [size.x + 0.16, 0.28, size.z + 0.16], THEME.trim);
    rig.material = BRICK;
    for k in 0..4 {
        let face = Quat::from_rotation_y(k as f32 * FRAC_PI_2);
        let (wide, deep) = if k % 2 == 0 { (size.x, size.z) } else { (size.z, size.x) };
        rig.turned(HallArcade, face * Vec3::new(0.0, 0.24, deep / 2.0 - 0.15), face, Vec3::new((wide - 0.1) / 8.0, (size.y - 0.6) / 4.0, 0.35), hex(super::VEIL));
    }
}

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
        rig.part(Box, [-0.5, side * HALF, 0.0], [0.8, 0.8, HALF * 2.0 + 0.8], IRON);
        rig.part(Box, [-0.5, 0.0, side * HALF], [0.8, HALF * 2.0, 0.8], IRON);
    }
    // 동쪽 벽의 커다란 둥근 창. 방이 구르는 동안에도 제자리라 얼마나 굴렀는지 보인다.
    let (x, turn) = (AXIS.x + LONG - 0.02, Quat::from_rotation_y(-FRAC_PI_2));
    rose(out, AXIS.with_x(x), 2.8, turn);
    super::bank(out, x, AXIS.y - 7.5, -FRAC_PI_2, Vec3::new(0.95, 1.6, 1.0), &[-9.8, 9.8]);
    // 가까이에서는 둥근 창이 화면 위로 벗어나, 발치에도 막힌 홍예를 두른다.
    for z in [-9.75, -3.25, 3.25, 9.75] {
        out.push(instance(HallArcade, Vec3::new(x, AXIS.y - HALF, z), turn, Vec3::new(6.5 / 8.0, 1.2, 0.8), hex(super::VEIL).extend(1.0), BRICK));
    }
}

pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32) {
    let Some(floor) = world.level.floor.as_ref() else { return };
    let Some(drum) = &floor.drum else { return };
    // 위아래 길의 끝에서부터 들여다보인다.
    if !world.players.iter().flatten().any(|p| floor.room(p.pos) == floor.room(AXIS) && p.pos.x > WEST - 60.0) {
        return;
    }
    let rolled = Quat::from_rotation_x(drum.angle());
    for (face, (floor, inlay, lamp, stone)) in FACES.into_iter().enumerate() {
        let mut rig = Rig { material: STONE, ..Rig::new(out, AXIS, rolled * lay(face)) };
        rig.part(Box, [LONG / 2.0, -HALF - 0.8, 0.0], [LONG, 1.0, HALF * 2.0 + 1.4], IRON);
        for side in [-1.0, 1.0] {
            // 모서리의 돌 기둥
            rig.part(Box, [LONG / 2.0, -HALF + 0.2, side * (HALF - 0.2)], [LONG, 0.4, 0.4], THEME.trim);
        }
        let turn = rolled * lay(face);
        let spot = |x: f32, y: f32, z: f32| AXIS + turn * Vec3::new(x, y - HALF, z);
        let warm = hex(lamp);
        for (n, x) in [LONG / 6.0, LONG / 2.0, LONG * 5.0 / 6.0].into_iter().enumerate() {
            // 이웃한 토막은 반 바퀴 돌려 되풀이가 보이지 않게 한다.
            let lie = turn * Quat::from_rotation_y(n as f32 * PI);
            out.push(instance(floor, spot(x, 0.0, 0.0), lie, Vec3::ONE, Vec3::splat(1.35).extend(1.0), PLAIN));
            if let Some(inlay) = inlay {
                let beat = if face == 3 { 0.75 + 0.35 * (time * 2.2 - x * 0.12).sin().powi(4) } else { 0.8 };
                out.push(instance(inlay, spot(x, 0.0, 0.0), lie, Vec3::ONE, Vec3::splat(beat).extend(1.0), GLOW));
            }
        }
        // 모서리의 갈비와 거기 물린 등. 어느 면이 바닥이어도 네 모서리가 다 밝다.
        for (n, x) in [0.4, 10.0, 20.0, LONG - 0.4].into_iter().enumerate() {
            out.push(instance(DrumHaunch, spot(x, 0.0, -HALF), turn * Quat::from_rotation_y(-FRAC_PI_2), Vec3::ONE, Vec3::splat(1.4).extend(1.0), PLAIN));
            if n < 3 {
                let at = spot(x + 5.0, 0.55, 0.55 - HALF);
                super::stump::caged(out, at, turn * Vec3::new(0.0, FRAC_1_SQRT_2, FRAC_1_SQRT_2), 1.4, warm * 1.5);
                fx::sprite(out, at, 8.0, (warm, 0.5 + 0.05 * (time * 1.7 + x).sin()), (0, 0.0, 0.0));
            }
        }
        // 심장의 방에만 융단이 남았다.
        for n in 0..if face == 3 { 5 } else { 0 } {
            out.push(instance(WovenRug, spot(4.2 + n as f32 * 5.4, 0.0, 0.0), turn, Vec3::new(2.5, 0.05, 1.8), (hex(0x5a3a60) * 2.0).extend(1.0), PLAIN));
        }
        for &(x, z, size) in FURNITURE[face] {
            tomb(out, spot(x, 0.0, z), turn, size, stone);
        }
        // 가장자리에 놓인 살림. 부딪치지 않게 모서리에만 둔다.
        for (n, (x, side)) in [(2.0, -1.0), (15.0, 1.0), (28.0, -1.0), (28.0, 1.0)].into_iter().enumerate() {
            let shape = [Armchair, GildedUrn, Candelabra, Reliquary][(n + face) % 4];
            prop(out, shape, AXIS + turn * Vec3::new(x, -HALF, side * (HALF - 1.4)), turn * Quat::from_rotation_y(if side > 0.0 { PI } else { 0.0 }), 1.3);
        }
    }
    // 구르는 동안에만 축을 도는 빛
    for n in 0..if drum.ticks > 0 { 16 } else { 0 } {
        let turn = Quat::from_rotation_x(time * 5.0 + n as f32 * TAU / 16.0);
        let color = hex([0x5ab8c8, 0xe08a30][n % 2]);
        fx::trail(out, AXIS + Vec3::X * (3.0 + n as f32 * 1.6) + turn * Vec3::Y * 3.0, turn * Vec3::Z, (0.3, 2.6), (color, 0.8), n as u32 * 31);
        // 벽에서는 돌가루가 떨어진다.
        let p = (time * 0.9 + n as f32 * 0.37).fract();
        fx::puff(out, AXIS + Vec3::new(2.0 + n as f32 * 1.7, HALF - 2.0 - 9.0 * p * p, (n * 5 % 16) as f32 - 8.0), 2.4, Vec3::splat(0.34), (n as u32 * 7, p));
    }
    // 나가는 문 위의 등. 구를 때마다 하나씩 켜지고, 다 켜지면 창살이 내려간다.
    let [door, high] = DOOR;
    let mut rig = Rig { material: STONE, ..Rig::new(out, AXIS.with_y(high + 0.7), Quat::IDENTITY) };
    rig.part(Box, [-0.5, 0.0, 0.0], [1.0, 1.4, door * 2.0 + 1.0], THEME.trim);
    rig.part(Box, [-0.5, 0.6, 0.0], [1.2, 0.24, door * 2.0 + 1.2], THEME.trim);
    for n in 0..TURNS {
        let lit = drum.turned > n;
        for side in [-1.0, 1.0] {
            // 쇠테에 물린 보석
            let (at, turn) = (Vec3::new(side * 0.5 - 0.5, 0.0, (n as f32 - (TURNS - 1) as f32 / 2.0) * 2.4), Quat::from_rotation_y(side * FRAC_PI_2));
            rig.material = PLAIN;
            rig.turned(GemBezel, at, turn, Vec3::splat(0.36), Vec3::ONE);
            if lit {
                devices::inlay(&mut rig, GemRound, at, turn, Vec3::new(0.72, 0.72, 0.3), hex(0xe08a30), 1.0);
                fx::flame(rig.out, rig.at + at + Vec3::X * side * 0.3, 0.9, 1.0, n * 7);
            } else {
                rig.lucent(GemRound, at, turn, Vec3::new(0.72, 0.72, 0.3), hex(0x2c2434));
            }
        }
    }
    // 창살은 마지막에 구를 때 내려간다.
    let bars = &world.level.blocks[drum.bars.0];
    let mut rig = Rig { material: PLAIN, ..Rig::new(out, bars.center, Quat::IDENTITY) };
    for n in 0..9 {
        rig.part(Cylinder, [0.0, 0.0, (n as f32 - 4.0) * 0.75], [0.16, bars.half.y * 2.0, 0.16], IRON);
    }
    // 두 겹의 무쇠 격자. 층계참에서도 안에서도 앞면이 보인다.
    for face in [-1.0, 1.0] {
        let turn = Quat::from_rotation_y(face * FRAC_PI_2);
        for (at, size) in devices::cells([bars.half.z * 2.0, bars.half.y * 2.0], [2.0, 2.0]) {
            rig.turned(GateScreen, turn * at + Vec3::X * face * 0.08, turn, size, Vec3::ONE);
        }
    }
}
