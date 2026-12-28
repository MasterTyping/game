//! 두 주인공이 드는 무기. 같은 번호의 무기가 1P에게는 검, 2P에게는 지팡이다.

use glam::{Quat, Vec3};

use crate::render::Instance;

/// 무기 하나. 쥐는 자리는 (0, -0.3, 0)이고 끝은 +Y, 검의 날은 +Z를 본다. 1은 캐릭터의 0.35다.
pub(crate) fn arm(out: &mut Vec<Instance>, at: Vec3, rot: Quat, who: usize, weapon: usize) {
    let _ = who;
    crate::models::wand(out, at, rot, weapon);
}
