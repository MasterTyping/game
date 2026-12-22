//! 수정 온실의 장식과 보스 반짝.

use glam::{Quat, Vec3};
use sim::boss::Boss;
use sim::castle::Floor;

use crate::models::{Rig, Theme};
use crate::render::{Instance, STONE};
use crate::shapes::Shape::*;

pub const THEME: Theme = Theme {
    floor: (STONE, 0xa8d8d0),
    wall: (STONE, 0xd6ecf5),
    hedge: (STONE, 0x5fb5a8),
    trim: 0xc8f0ff,
    cloths: [0x8f6bff, 0x4cc4e8, 0xff8fc0, 0x6fd08a, 0xb07cff],
    green: false,
};

pub fn decor(_: &mut Vec<Instance>, _: &Floor) {}

pub fn boss(out: &mut Vec<Instance>, b: &Boss, at: Vec3, _: f32) {
    let mut rig = Rig::new(out, at, Quat::IDENTITY);
    rig.part(Ball, [0.0; 3], [b.radius * 2.0; 3], 0xe8433f);
}
