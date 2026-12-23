use sim::castle::Place;

use glam::{Quat, Vec3};

use super::Spots;
use crate::models::{Rig, hex, prop};
use crate::render::{GLOW, Instance};
use crate::shapes::Shape::{Ball, Boulder, StoneLantern};

pub fn dress(out: &mut Vec<Instance>, spots: &Spots, _: Place) {
    for s in spots.feet.iter().filter(|s| s.high > 0.8) {
        let size = 0.85 + s.roll(2) * 0.4;
        let at = s.at + s.out * 0.7;
        if s.luck < 0.10 {
            prop(out, Boulder, at, s.turn() * Quat::from_rotation_y(s.roll(3) - 0.5), size);
        } else if s.luck < 0.18 && s.high > 2.2 {
            prop(out, StoneLantern, at, s.turn(), size);
            // 창 안의 불빛
            let mut rig = Rig { material: GLOW, ..Rig::new(out, at, s.turn()) };
            rig.turned(Ball, Vec3::Y * 1.04 * size, Quat::IDENTITY, Vec3::new(0.345, 0.27, 0.345) * size, hex(0xffd878));
        }
    }
}
