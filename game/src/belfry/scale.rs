//! 방2 "쇳물 저울 우물"의 모습. 자리와 규칙은 `sim::belfry::scale`, 모형은 `assets/scans/bel_scale.py`가 정한다.

use sim::World;

use crate::render::Instance;
use crate::shapes::Shape;

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[];

/// 움직이지 않는 것.
pub fn decor(_: &mut Vec<Instance>) {}

/// 매 프레임 그리는 장치.
pub fn scene(_: &mut Vec<Instance>, _: &World, _: f32, _: f32) {}
