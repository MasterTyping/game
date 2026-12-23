//! 긴 풀밭의 울타리 말뚝과 풍차, 벼랑의 바위.

use glam::{Quat, Vec3};
use sim::level::{Level, Look};

use super::{LEAVES, PETALS, turf};
use crate::models::{Rig, hex, random};
use crate::render::{GRASS, Instance, PLAIN, STONE, TERRAIN, WOOD};
use crate::shapes::Shape::*;

const WIDE: f32 = 345.0;

pub fn decor(out: &mut Vec<Instance>, level: &Level, at: f32) {
    let mut rig = Rig::new(out, Vec3::X * at, Quat::IDENTITY);
    // 처음 풀밭의 꽃. 밟고 지나는 가운데는 성기다.
    for i in 0..260 {
        let (x, side) = (1.0 + random(i) * 97.0, random(i + 300));
        let z = if side < 0.4 { -11.6 + side * 7.0 } else if side < 0.75 { 2.2 + (side - 0.4) * 5.0 } else { 5.6 + (side - 0.75) * 24.0 };
        rig.material = PLAIN;
        rig.turned(Flower, Vec3::new(x, 0.25, z), Quat::from_rotation_y(random(i + 600) * 2.0 - 1.0) * Quat::from_rotation_x(-0.7), Vec3::splat(0.4 + random(i + 900) * 0.4), hex(PETALS[i as usize % 3]));
    }
    // 울타리 너머의 언덕 숲과 풍차
    rig.material = TERRAIN;
    for ends in [0.0, 100.0, 206.0, 264.0, 298.0, WIDE].windows(2) {
        let (high, middle) = (ground(ends[0]) - 0.4, (ends[0] + ends[1]) / 2.0);
        rig.part(Box, [middle, high - 3.0, -18.6], [ends[1] - ends[0], 6.0, 12.0], 0x7fb056);
    }
    for i in 0..58 {
        let x = i as f32 * 6.0 + random(i + 1200) * 3.0;
        let size = 5.0 + random(i + 1300) * 4.0;
        let high = ground(x);
        // 굴뚝은 북쪽에서 본다.
        if (244.0..276.0).contains(&x) {
            continue;
        }
        rig.material = GRASS;
        rig.turned(Bush, Vec3::new(x, high + size * 0.5, -17.0 - random(i + 1400) * 5.0), Quat::from_rotation_y(i as f32), Vec3::splat(size), hex(LEAVES[i as usize % 3]) * 0.85);
        rig.material = WOOD;
        rig.part(Cylinder, [x, high - 2.0, -18.0], [0.9, 8.0, 0.9], 0x865a38);
    }
    for x in [70.0, 170.0, 280.0] {
        mill(&mut rig, Vec3::new(x, ground(x), -20.0));
    }
    // 내리막의 남쪽 말뚝. 줄은 꺾인 바닥을 따라간다.
    for b in level.blocks.iter().filter(|b| matches!(b.look, Look::Floor | Look::Slope) && b.center.z > 5.0 && (at..at + WIDE).contains(&b.center.x)) {
        let mut rig = Rig { material: WOOD, ..Rig::new(rig.out, b.center, b.rot) };
        let posts = (b.half.z / 1.5).ceil() as u32;
        // 블록의 +x 끝이 남쪽인지 북쪽인지는 돌아간 쪽에 달렸다.
        let south = (b.rot * Vec3::X).z.signum() * (b.half.x - 0.15);
        for i in 0..=posts {
            let along = (i as f32 / posts as f32 * 2.0 - 1.0) * (b.half.z - 0.1);
            rig.part(Cylinder, [south, b.half.y + 0.4, along], [0.2, 0.9, 0.2], 0x8a5a34);
        }
        rig.part(Box, [south, b.half.y + 0.65, 0.0], [0.1, 0.12, b.half.z * 2.0], 0xb98a5a);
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
        rig.turned(Rock, Vec3::new(x, y, -6.1), Quat::from_rotation_y(i as f32), Vec3::new(size * 1.4, size, 0.7), hex([0xd9c6a4, 0xcbb691, 0xe6d6b8][i as usize % 3]));
    }
}

/// 나가는 길의 바닥 높이. 울타리 너머의 언덕도 함께 높아진다.
fn ground(x: f32) -> f32 {
    [(100.0, 0.0), (206.0, 5.2), (264.0, 10.4), (298.0, 15.6)].into_iter().find(|s| x < s.0).map_or(20.8, |s| s.1)
}

fn mill(rig: &mut Rig, at: Vec3) {
    rig.material = STONE;
    for (n, wide) in [5.0, 4.4, 3.8].into_iter().enumerate() {
        rig.turned(Cylinder, at + Vec3::Y * (2.0 + n as f32 * 4.0), Quat::IDENTITY, Vec3::new(wide, 4.0, wide), hex(0xffe6c2));
    }
    rig.material = WOOD;
    rig.turned(Cone, at + Vec3::Y * 13.6, Quat::IDENTITY, Vec3::new(5.0, 3.4, 5.0), hex(0xc8573f));
    rig.material = PLAIN;
    rig.turned(Pinwheel, at + Vec3::new(0.0, 11.0, 2.6), Quat::from_rotation_z(0.4), Vec3::splat(5.0), Vec3::ONE);
}
