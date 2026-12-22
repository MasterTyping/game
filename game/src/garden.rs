//! 바람의 정원과 안뜰, 두 곳에 있는 모리의 상점, 보스 팔랑.

use glam::{Quat, Vec3};
use sim::boss::Boss;
use sim::castle::Floor;
use sim::garden::act;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::models::{DARK, Rig, Theme, WHITE, hex, theme};
use crate::render::{GLOW, Instance, PLAIN, STONE, TERRAIN, WOOD};
use crate::shapes::Shape::*;

pub const THEME: Theme = Theme {
    floor: (TERRAIN, 0x8ccf55),
    wall: (STONE, 0xffe6c2),
    hedge: (TERRAIN, 0x5fae45),
    trim: 0xffe6c2,
    cloths: [0xb07cff, 0xf0596a, 0x2fb5d8, 0x3fbf6b, 0xf2b632],
    green: true,
};

pub fn decor(out: &mut Vec<Instance>, _: &Floor) {
    stall(out);
}

fn stall(out: &mut Vec<Instance>) {
    let mut rig = Rig::new(out, Vec3::ZERO, Quat::IDENTITY);
    rig.part(Box, [-7.2, 3.6, -5.6], [9.5, 0.15, 2.8], 0xf0596a);
    for i in 0..5 {
        rig.part(Box, [-11.0 + i as f32 * 1.9, 3.62, -5.6], [0.95, 0.17, 2.82], WHITE);
    }
    for x in [-11.7, -2.7] {
        rig.part(Cylinder, [x, 1.8, -4.4], [0.2, 3.6, 0.2], 0x8a5a34);
    }
    for (shape, x, z, turn) in [(Suitcase, -13.2, -4.6, 0.5), (Armchair, -7.3, -5.6, 3.4), (Backpack, -1.7, -5.6, 2.8)] {
        rig.turned(shape, Vec3::new(x, 0.0, z), Quat::from_rotation_y(turn), Vec3::splat(1.4), Vec3::ONE);
    }
}

/// 가운데 분수와 층마다 다른 문 앞의 길.
pub fn hub(out: &mut Vec<Instance>, floor: &Floor) {
    stall(out);
    let mut rig = Rig { material: STONE, ..Rig::new(out, Vec3::new(18.0, 0.0, 4.4), Quat::IDENTITY) };
    rig.turned(Ring, Vec3::Y * 0.2, Quat::IDENTITY, Vec3::new(4.2, 3.4, 4.2), Vec3::ONE);
    rig.turned(Cylinder, Vec3::Y * 0.8, Quat::IDENTITY, Vec3::new(0.6, 1.6, 0.6), Vec3::ONE);
    rig.material = PLAIN;
    rig.part(Cylinder, [0.0, 0.18, 0.0], [3.6, 0.12, 3.6], 0x6fd0f0);
    rig.part(Cylinder, [0.0, 1.6, 0.0], [1.6, 0.2, 1.6], 0x9fe4f7);
    for door in &floor.doors {
        let mut rig = Rig { material: STONE, ..Rig::new(out, door.pos, Quat::IDENTITY) };
        for (i, z) in [0.3, 1.6, 2.8].into_iter().enumerate() {
            rig.part(Cylinder, [0.2 * (i as f32 - 1.0), 0.03, z], [1.5 - i as f32 * 0.2, 0.08, 1.0], 0xf3e3c2);
        }
        rig.material = PLAIN;
        for side in [-1.9, 1.9] {
            rig.part(Cylinder, [side, 0.8, -0.2], [0.18, 1.6, 0.18], 0x8a5a34);
            rig.part(Ball, [side, 1.8, -0.2], [0.5; 3], theme(door.to).cloths[1]);
        }
    }
}

/// 바람개비 허수아비 팔랑.
pub fn boss(out: &mut Vec<Instance>, b: &Boss, at: Vec3, time: f32) {
    let turn = Quat::from_rotation_arc(Vec3::NEG_Z, b.facing);
    let lean = if b.act == act::STOMP { 0.0 } else { (time * 3.0).sin() * 0.12 };
    let mut rig = Rig::new(out, at, turn * Quat::from_rotation_z(lean));
    let lit = b.flash > 21;
    let c = |color: u32| if lit { 0xffffff } else { color };
    rig.material = if lit { GLOW } else { WOOD };
    rig.part(Cylinder, [0.0, -1.0, 0.0], [0.28, 1.9, 0.28], c(0x9a6a3c));
    rig.part(Cylinder, [0.0, 0.25, 0.0], [0.22, 0.22, 0.22], c(0x9a6a3c));
    rig.material = if lit { GLOW } else { PLAIN };
    // 옷과 짚
    rig.part(Cone, [0.0, -0.2, 0.0], [1.9, 1.7, 1.5], c(0x4c9ad6));
    for i in 0..8 {
        let a = i as f32 * TAU / 8.0;
        rig.turned(Cone, Vec3::new(a.cos() * 0.7, -1.05, a.sin() * 0.55), Quat::from_rotation_x(PI), Vec3::new(0.3, 0.6, 0.3), hex(c(0xf2cf6a)));
    }
    rig.part(Cylinder, [0.0, 0.45, 0.0], [0.9, 0.25, 0.9], c(0xe8433f));
    // 양팔과 바람개비. 부채 공격 앞에는 빠르게 돈다.
    let speed = if b.act == act::FAN { 16.0 } else { 4.0 };
    for side in [-1.0, 1.0] {
        rig.turned(Cylinder, Vec3::new(side * 1.0, 0.1, 0.0), Quat::from_rotation_z(FRAC_PI_2), Vec3::new(0.2, 1.3, 0.2), hex(c(0x9a6a3c)));
        for i in 0..4 {
            let spin = Quat::from_rotation_z(time * speed * side + i as f32 * FRAC_PI_2);
            let color = [0xff7f6a, 0xffd84a, 0x6fd08a, 0xfff8ea][i];
            rig.turned(Cone, Vec3::new(side * 1.75, 0.1, -0.35) + spin * Vec3::Y * 0.5, spin, Vec3::new(0.65, 1.0, 0.12), hex(c(color)));
        }
        rig.part(Ball, [side * 1.75, 0.1, -0.45], [0.26; 3], c(0xffc928));
    }
    // 자루 머리와 밀짚모자
    rig.part(Ball, [0.0, 1.05, 0.0], [1.35, 1.2, 1.25], c(0xf1dcae));
    for side in [-0.28, 0.28] {
        rig.part(Ball, [side, 1.12, -0.58], [0.2, 0.28, 0.14], DARK);
        let brow = if b.rage() { side.signum() * 0.5 } else { -side.signum() * 0.2 };
        rig.turned(Box, Vec3::new(side, 1.36, -0.58), Quat::from_rotation_z(brow), Vec3::new(0.34, 0.08, 0.08), hex(DARK));
        rig.part(Ball, [side * 1.7, 0.9, -0.5], [0.24, 0.16, 0.12], c(0xff9f8a));
    }
    rig.part(Cone, [0.0, 0.98, -0.72], [0.2, 0.3, 0.2], c(0xf28b3a));
    rig.part(Box, [0.0, 0.76, -0.56], [0.5, 0.07, 0.1], DARK);
    rig.part(Cylinder, [0.0, 1.55, 0.0], [2.1, 0.1, 2.1], c(0xe5b95a));
    rig.part(Cone, [0.0, 1.95, 0.0], [1.2, 0.9, 1.2], c(0xe5b95a));
    rig.part(Cylinder, [0.0, 1.66, 0.0], [1.15, 0.14, 1.15], c(0xe8433f));
}
