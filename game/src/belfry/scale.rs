//! 방2 "쇳물 저울 우물"의 모습. 자리와 규칙은 `sim::belfry::scale`, 모형은 `assets/scans/bel_scale.py`가 정한다.

use glam::Vec3;
use sim::World;

use crate::render::Instance;
use crate::shapes::Shape;

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[];

/// 움직이지 않는 것.
pub fn decor(_: &mut Vec<Instance>) {}

/// 매 프레임 그리는 장치.
pub fn scene(_: &mut Vec<Instance>, _: &World, _: f32, _: f32) {}

/// `Event::Cue(8 * 방 + n)`의 소리.
pub const SOUNDS: [super::Sound; 8] = [super::QUIET; 8];

/// `Event::Cue(8 * 방 + n)`이 난 자리에 피는 빛. `n`은 0에서 7까지다.
pub fn cue(_: &mut Vec<Instance>, _: Vec3, _: u8, _: f32, _: u32) {}
