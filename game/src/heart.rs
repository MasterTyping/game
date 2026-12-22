//! 성의 심장의 장식과 바람 도둑.

use glam::{Quat, Vec3};
use sim::boss::Boss;
use sim::castle::Floor;

use crate::models::{Rig, Theme};
use crate::render::{Instance, STONE};
use crate::shapes::Shape::*;

pub const THEME: Theme = Theme {
    floor: (STONE, 0x6d6680),
    wall: (STONE, 0x857d99),
    hedge: (STONE, 0x4a4458),
    trim: 0xb9a8e0,
    cloths: [0x4c3f7a, 0x9b6bff, 0x7fe9f5, 0xf0596a, 0xffc928],
    green: false,
};

pub fn decor(_: &mut Vec<Instance>, _: &Floor) {}

pub fn boss(out: &mut Vec<Instance>, b: &Boss, at: Vec3, _: f32) {
    let mut rig = Rig::new(out, at, Quat::IDENTITY);
    rig.part(Ball, [0.0; 3], [b.radius * 2.0; 3], 0xe8433f);
}
