//! 싸우는 그렝이의 몸.
// shortcut: 어떤 동작에서도 선 자세 그대로다, G 갈래가 `assets/folk/greng-*.txt`의 자세와 흔들리는 관절을 `dangmok.rs`처럼 더한다

use glam::Vec3;
use sim::boss::Boss;

use crate::puppet::{Hands, Look, Stage};
use crate::render::{DRY, GLOW, PLAIN};
use crate::shapes::Shape::{self, *};

const BODY: [Shape; 7] = [GrengHead, Greng, GrengGear, GrengSquare, GrengLoad, GrengLamp, GrengPulley];

pub fn pose(_: &Boss, h: &mut Hands) {
    h.pose = h.bones.rest();
}

pub fn draw(s: &mut Stage, b: &Boss, look: &Look) {
    if b.flash > 21 {
        look.body(s, &BODY, true, Vec3::ONE);
    } else {
        look.coat(s, &BODY, Vec3::ONE, (PLAIN, DRY));
    }
    look.coat(s, &[GrengLampGlow], crate::models::hex(crate::keep::EMBER) * 2.0, (GLOW, 0));
}
