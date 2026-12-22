//! 태엽 탑의 장식과 보스 째깍.

use glam::{Quat, Vec3};
use sim::boss::Boss;
use sim::castle::Floor;

use crate::models::{Rig, Theme};
use crate::render::{Instance, STONE};
use crate::shapes::Shape::*;

pub const THEME: Theme = Theme {
    floor: (STONE, 0xd9b27a),
    wall: (STONE, 0xe8c79a),
    hedge: (STONE, 0xb0803e),
    trim: 0xd9a441,
    cloths: [0xc98f2e, 0xe8933a, 0x5d8f8a, 0xd9603c, 0xf2b632],
    green: false,
};

pub fn decor(_: &mut Vec<Instance>, _: &Floor) {}

pub fn boss(out: &mut Vec<Instance>, b: &Boss, at: Vec3, _: f32) {
    let mut rig = Rig::new(out, at, Quat::IDENTITY);
    rig.part(Ball, [0.0; 3], [b.radius * 2.0; 3], 0xe8433f);
}
