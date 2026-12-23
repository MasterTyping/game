//! 바람의 정원과 안뜰, 두 곳에 있는 모리의 상점, 보스 팔랑.

use glam::{Quat, Vec3};
use sim::boss::{Boss, Prop};
use sim::castle::Floor;
use sim::garden::act;

use crate::models::{glare, DARK, Rig, Theme, WHITE, hex, theme};
use crate::render::{GLOW, Instance, PLAIN, STONE, TERRAIN};
use crate::shapes::Shape::*;

pub const THEME: Theme = Theme {
    floor: (TERRAIN, 0x8fbe62),
    wall: (STONE, 0xffe6c2),
    hedge: (TERRAIN, 0x5f9a4c),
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

/// 보스가 만든 물건.
pub fn prop(out: &mut Vec<Instance>, p: &Prop, at: Vec3, _time: f32) {
    Rig::new(out, at, Quat::IDENTITY).turned(Pinwheel, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(p.size), Vec3::ONE);
}

/// 바람개비 허수아비 팔랑.
pub fn boss(out: &mut Vec<Instance>, b: &Boss, at: Vec3, time: f32) {
    let turn = Quat::from_rotation_arc(Vec3::NEG_Z, b.facing);
    let lean = if b.act == act::STOMP { 0.0 } else { (time * 3.0).sin() * 0.12 };
    let mut rig = Rig::new(out, at, turn * Quat::from_rotation_z(lean));
    let lit = b.flash > 21;
    let c = |color: u32| if lit { 0xffffff } else { color };
    rig.material = if lit { GLOW } else { PLAIN };
    rig.turned(Palang, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, glare(lit));
    // 부채 공격 앞에는 바람개비가 빠르게 돈다.
    let speed = if b.act == act::FAN { 16.0 } else { 4.0 };
    for side in [-1.0, 1.0] {
        rig.turned(Pinwheel, Vec3::new(side * 1.75, 0.1, -0.25), Quat::from_rotation_z(time * speed * side), Vec3::ONE, glare(lit));
    }
    for side in [-0.26, 0.26] {
        rig.part(Ball, [side, 1.13, -0.58], [0.24, 0.3, 0.14], DARK);
        rig.part(Ball, [side - 0.04, 1.2, -0.645], [0.08, 0.09, 0.04], WHITE);
        let brow = if b.rage() { side.signum() * 0.5 } else { -side.signum() * 0.2 };
        rig.turned(Box, Vec3::new(side, 1.36, -0.57), Quat::from_rotation_z(brow), Vec3::new(0.34, 0.08, 0.08), hex(c(0x5a3a22)));
    }
}
