//! 긴 풀밭의 울타리 말뚝과 풍차, 벼랑의 바위.

use std::f32::consts::{FRAC_PI_2, TAU};

use glam::{Quat, Vec3};
use sim::World;
use sim::garden::meadow::{CROWN, CROWNS, HILLS, POOL, WATER};
use sim::garden::wheel::{self, MIDDLE, REACH, VALLEY};
use sim::level::{Level, Look};

use super::{LEAVES, PETALS, THEME, turf};
use crate::models::{Rig, hex, random};
use crate::render::{BRICK, GRASS, Instance, PLAIN, STONE, TERRAIN, WOOD};
use crate::shapes::Shape::*;

const WIDE: f32 = 345.0;
/// 처음 풀밭과 나무 위 길은 북쪽으로 더 넓다. 언덕 숲은 그만큼 물러난다.
const MEET: f32 = 206.0;
const BACK: f32 = 22.0;

pub fn decor(out: &mut Vec<Instance>, level: &Level, at: f32) {
    let at = at + wheel::WIDE;
    north(out, at);
    valley(out, at);
    aqueduct(out, at);
    let mut rig = Rig::new(out, Vec3::X * at, Quat::IDENTITY);
    // 처음 풀밭의 꽃. 밟고 지나는 가운데는 성기다.
    for i in 0..380 {
        let (x, side) = (1.0 + random(i) * 97.0, random(i + 300));
        let z = if i >= 260 { -33.0 + side * 21.0 } else if side < 0.4 { -11.6 + side * 7.0 } else if side < 0.75 { 2.2 + (side - 0.4) * 5.0 } else { 5.6 + (side - 0.75) * 24.0 };
        rig.material = PLAIN;
        rig.turned(Flower, Vec3::new(x, 0.25, z), Quat::from_rotation_y(random(i + 600) * 2.0 - 1.0) * Quat::from_rotation_x(-0.7), Vec3::splat(0.4 + random(i + 900) * 0.4), hex(PETALS[i as usize % 3]));
    }
    // 울타리 너머의 언덕 숲과 풍차
    rig.material = TERRAIN;
    for ends in [0.0, 100.0, 206.0, 264.0, 298.0, WIDE].windows(2) {
        let (high, middle) = (ground(ends[0]) - 0.4, (ends[0] + ends[1]) / 2.0);
        rig.part(Box, [middle, high - 3.0, -18.6 - back(middle)], [ends[1] - ends[0], 6.0, 12.0], 0x6c8a50);
    }
    for i in 0..58 {
        let x = i as f32 * 6.0 + random(i + 1200) * 3.0;
        let size = 5.0 + random(i + 1300) * 4.0;
        let high = ground(x);
        // 굴뚝은 북쪽에서 본다.
        // 멀리 물러난 숲은 성기게 심어도 이어져 보인다.
        if (244.0..276.0).contains(&x) || x < MEET && i % 3 > 0 {
            continue;
        }
        rig.material = GRASS;
        rig.turned(Bush, Vec3::new(x, high + size * 0.5, -17.0 - back(x) - random(i + 1400) * 5.0), Quat::from_rotation_y(i as f32), Vec3::splat(size), hex(LEAVES[i as usize % 3]) * 0.85);
        rig.material = WOOD;
        rig.part(Cylinder, [x, high - 2.0, -18.0 - back(x)], [0.9, 8.0, 0.9], 0x865a38);
    }
    for x in [70.0, 170.0, 280.0] {
        mill(&mut rig, Vec3::new(x, ground(x), -20.0 - back(x)));
    }
    // 내리막의 남쪽 쇠울타리. 꺾인 바닥을 따라간다.
    for b in level.blocks.iter().filter(|b| matches!(b.look, Look::Floor | Look::Slope) && b.center.z > 5.0 && (at..at + WIDE).contains(&b.center.x)) {
        let mut rig = Rig::new(rig.out, b.center, b.rot);
        let bays = (b.half.z / 0.75).round();
        // 블록의 +x 끝이 남쪽인지 북쪽인지는 돌아간 쪽에 달렸다.
        let south = (b.rot * Vec3::X).z.signum() * (b.half.x - 0.15);
        for i in 0..bays as u32 {
            let along = (i as f32 * 2.0 + 1.0 - bays) * b.half.z / bays;
            rig.turned(Spears, Vec3::new(south, b.half.y, along), Quat::from_rotation_y(FRAC_PI_2), Vec3::new(b.half.z / bays / 0.75, 1.0, 1.0), Vec3::ONE);
        }
    }
    // 벼랑: 윗면의 풀과 앞면의 바위
    let top = level.blocks.iter().find(|b| b.look == Look::Prop && (b.center - Vec3::new(at + 30.0, 11.9, -9.0)).length() < 1.0);
    if let Some(b) = top {
        turf(&mut rig, b.center + Vec3::Y * b.half.y - Vec3::X * at, b.half.x, b.half.z);
    }
    rig.material = STONE;
    for i in 0..34 {
        let x = 24.0 + random(i + 1500) * 12.0;
        let y = 0.6 + random(i + 1600) * 10.0;
        // 구멍의 입구는 비워 둔다.
        if (27.6..32.4).contains(&x) && y < 4.0 {
            continue;
        }
        let size = 1.0 + random(i + 1700) * 1.2;
        rig.turned(Crag, Vec3::new(x, y, -6.1), Quat::from_rotation_z(i as f32), Vec3::new(size * 1.5, size * 1.2, 0.8), Vec3::ONE);
    }
}

fn back(x: f32) -> f32 {
    if x < MEET { BACK } else { 0.0 }
}

/// 북쪽 언덕의 풀과, 이랑 위로 놓인 나무들.
fn north(out: &mut Vec<Instance>, at: f32) {
    let mut rig = Rig::new(out, Vec3::X * at, Quat::IDENTITY);
    for [west, east, north, south, top] in HILLS {
        turf(&mut rig, Vec3::new((west + east) / 2.0, top, (north + south) / 2.0), (east - west) / 2.0, (south - north) / 2.0);
    }
    for (n, [x, y, z]) in CROWNS.into_iter().enumerate() {
        turf(&mut rig, Vec3::new(x, y, z), CROWN / 2.0, CROWN / 2.0);
        for i in 0..5 {
            let turn = Quat::from_rotation_y(i as f32 * 1.257 + n as f32);
            rig.material = GRASS;
            rig.turned(Bush, Vec3::new(x, y - 2.0, z) + turn * Vec3::X * 2.1, turn, Vec3::new(4.6, 3.6, 4.6), hex(LEAVES[(i + n) % 3]) * 0.8);
        }
        rig.material = WOOD;
        rig.part(Cylinder, [x, y - 10.0, z], [1.7, 15.0, 1.7], 0x865a38);
    }
}

/// 물이 차는 자리를 양옆에서 받치는 수로의 옆벽과 기둥. 가운데는 비어 있어 떨어지는 것이 보인다.
fn aqueduct(out: &mut Vec<Instance>, at: f32) {
    for side in [-1.0, 1.0] {
        let mut rig = Rig { material: BRICK, ..Rig::new(out, POOL + Vec3::new(at, 0.0, side * (WATER.y / 2.0 + 0.45)), Quat::IDENTITY) };
        rig.part(Box, [0.0, -1.7, 0.0], [WATER.x, 3.2, 0.6], THEME.wall.1);
        for x in [-8.0, 0.0, 8.0] {
            rig.part(Box, [x, -10.0, 0.0], [1.6, 14.0, 1.0], THEME.wall.1);
        }
        rig.material = STONE;
        rig.part(Box, [0.0, -3.2, 0.0], [WATER.x, 0.4, 0.9], THEME.trim);
    }
}

/// 골짜기를 건너는 두 줄의 다리. 바퀴의 테가 그 위를 구른다.
fn valley(out: &mut Vec<Instance>, at: f32) {
    let rail = -REACH - RIM;
    for z in [MIDDLE - TREAD, MIDDLE + TREAD] {
        let mut rig = Rig { material: BRICK, ..Rig::new(out, Vec3::new(at - VALLEY / 2.0, rail, z), Quat::IDENTITY) };
        rig.part(Box, [0.0, -0.7, 0.0], [VALLEY + 3.0, 1.4, 1.5], THEME.wall.1);
        rig.material = STONE;
        rig.part(Box, [0.0, -0.05, 0.0], [VALLEY + 3.0, 0.3, 1.8], THEME.trim);
        let count = (VALLEY / 10.0) as i32;
        for n in 0..=count {
            let x = (n as f32 / count as f32 - 0.5) * (VALLEY - 2.0);
            rig.material = BRICK;
            rig.part(Box, [x, -8.0, 0.0], [2.2, 14.0, 1.4], THEME.wall.1);
            rig.material = STONE;
            rig.part(Box, [x, -1.7, 0.0], [3.6, 0.7, 1.7], THEME.trim);
        }
    }
}

/// 테의 두께와, 한가운데에서 두 테까지.
const RIM: f32 = 0.45;
const TREAD: f32 = 3.9;

/// 틱마다 구르는 물레바퀴의 테와 살. 널과 가운데 발판은 여느 발판처럼 그린다.
pub fn scene(out: &mut Vec<Instance>, world: &World) {
    let Some((floor, wheel)) = world.level.floor.as_ref().and_then(|f| Some((f, f.wheel.as_ref()?))) else { return };
    let room = floor.room(wheel.axle());
    if !world.players.iter().flatten().any(|p| floor.room(p.pos) == room) {
        return;
    }
    let axle = wheel.axle() - Vec3::Y * 0.35;
    for side in [-1.0, 1.0] {
        let mut rig = Rig { material: WOOD, ..Rig::new(out, axle + Vec3::Z * side * TREAD, Quat::from_rotation_z(-wheel.angle())) };
        for n in 0..wheel::PLANKS * 2 {
            let turn = Quat::from_rotation_z(n as f32 * TAU / (wheel::PLANKS * 2) as f32);
            let long = REACH * TAU / (wheel::PLANKS * 2) as f32;
            rig.turned(Box, turn * Vec3::Y * REACH, turn, Vec3::new(long * 1.03, RIM * 2.0, 0.5), hex([0x9a6638, 0x8a5a34][n % 2]));
            if n % 2 == 0 {
                rig.turned(Box, turn * Quat::from_rotation_z(FRAC_PI_2) * Vec3::Y * REACH / 2.0, turn * Quat::from_rotation_z(FRAC_PI_2), Vec3::new(0.34, REACH, 0.26), hex(0xa8743f));
            }
        }
        rig.material = STONE;
        rig.turned(Cylinder, Vec3::ZERO, Quat::from_rotation_x(FRAC_PI_2), Vec3::new(2.4, 0.7, 2.4), hex(0x5d6b78));
    }
}

/// 나가는 길의 바닥 높이. 울타리 너머의 언덕도 함께 높아진다.
fn ground(x: f32) -> f32 {
    [(100.0, 0.0), (206.0, 5.2), (264.0, 10.4), (298.0, 15.6)].into_iter().find(|s| x < s.0).map_or(20.8, |s| s.1)
}

fn mill(rig: &mut Rig, at: Vec3) {
    rig.material = PLAIN;
    rig.turned(MillTower, at, Quat::IDENTITY, Vec3::splat(8.0), Vec3::ONE);
    for n in 0..4 {
        rig.turned(Sail, at + Vec3::new(0.0, 11.0, 2.6), Quat::from_rotation_z(0.4 + n as f32 * FRAC_PI_2), Vec3::ONE, Vec3::ONE);
    }
}
