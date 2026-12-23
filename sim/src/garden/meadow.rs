//! 정원의 긴 풀밭. 자리는 `docs/LEVEL_DESIGN.md` 5장의 것이고, x는 방의 서쪽 끝부터 잰다.

use glam::Vec3;

use super::MEADOW;
use crate::camera::View;
use crate::castle::HEDGE;
use crate::level::{Level, SwitchKind};
use crate::rpg::Skill;
use crate::rooms::{Bot, bell};
use crate::{Input, World};

pub(super) const WIDE: f32 = 345.0;
const DEEP: [f32; 2] = [-12.0, 12.0];
/// 들어서는 자리와 나오는 쪽.
pub(super) const ENTER: (Vec3, Vec3) = (Vec3::new(4.0, 0.0, 2.0), Vec3::X);
/// 끝난 뒤 앞마당으로 나가는 문의 자리와 나오는 쪽.
pub(super) const LEAVE: (Vec3, Vec3) = (Vec3::new(339.0, 0.0, 0.0), Vec3::NEG_X);
const ORB: usize = MEADOW + 1;

/// `at`은 방의 서쪽 끝 x다.
pub(super) fn build(l: &mut Level, at: f32) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(at + x, y, z);
    l.chamber([at, at + WIDE], DEEP, [12.0, 12.0, 12.0, HEDGE]);
    l.switch(SwitchKind::Orb(Skill::Beast), ORB, v(20.0, 1.4, 0.0));
    l.switches.push(bell(MEADOW, v(WIDE - 3.0, 2.0, 0.0), None));
    l.zone(v(-1.0, -20.0, DEEP[0]), v(WIDE + 1.0, 60.0, DEEP[1]), View::Follow(Vec3::NEG_Z));
    l.floor_mut().camps.push(at * Vec3::X + ENTER.0);
}

pub(super) fn goal(_: &World) -> &'static str {
    "동쪽 끝의 종을 치자"
}

/// 방 안에 있고 아직 끝내지 않았을 때의 자동 입력. 끝낸 뒤 나가는 것은 `garden::bot`이 한다.
pub(super) fn bot(bot: &Bot, at: f32) -> Input {
    let x = bot.p.pos.x - at;
    Input { attack: x > WIDE - 14.0 && bot.p.facing.x > 0.8, ..bot.walk(Vec3::new(at + if x < WIDE - 8.0 { x + 10.0 } else { x + 0.5 }, 0.0, bot.lane)) }
}
