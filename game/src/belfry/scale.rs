//! 방2 "쇳물 저울 우물"의 모습. 자리와 규칙은 `sim::belfry::scale`, 모형은 `assets/scans/bel_scale.py`가 정한다.

use glam::Vec3;
use sim::World;
use sim::belfry::scale::{FLIGHTS, LANES};
use sim::belfry::{PORCH, STOREY};
#[cfg(test)]
use sim::belfry::{SCALE, between, polar};

use super::{flights, lanes};
use crate::render::Instance;
use crate::shapes::Shape;

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[];

/// 움직이지 않는 것.
pub fn decor(_: &mut Vec<Instance>) {}

/// 이 방의 길과 장치가 멎은 모습. 탑의 다섯 방(`room`)에 저마다 한 번씩 그려, 이웃 방에서도 보인다. 제 방에서 움직이는 것은 `room`이 제 방이면 빼고 `scene`에서 그린다.
pub fn still(out: &mut Vec<Instance>, room: usize) {
    // 첫 층의 회랑은 현관에서 아직 성하다. 그것은 현관이 그린다.
    LANES.iter().filter(|l| room != PORCH || l[2] > STOREY).for_each(|l| lanes(out, room, &[*l]));
    flights(out, room, &FLIGHTS);
}

/// 매 프레임 그리는 장치.
pub fn scene(_: &mut Vec<Instance>, _: &World, _: f32, _: f32) {}

/// `Event::Cue(8 * 방 + n)`의 소리.
pub const SOUNDS: [super::Sound; 8] = [super::QUIET; 8];

/// `Event::Cue(8 * 방 + n)`이 난 자리에 피는 빛. `n`은 0에서 7까지다.
pub fn cue(_: &mut Vec<Instance>, _: Vec3, _: u8, _: f32, _: u32) {}

/// 사람이 디디는 이 방의 모형. 발밑에 그림이 있는지 재는 시험이 읽는다.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[];

/// 길이 지나지만 `decor`와 `still`에 발판이 없는 자리. 일부러 끊은 데와 `scene`이 그리는 움직이는 발판이다.
#[cfg(test)]
pub fn bare(p: Vec3) -> bool {
    let a = between(polar(SCALE, p)[1], 0.0);
    a > 64.0 && a < 80.0 && p.y < 7.1
}
