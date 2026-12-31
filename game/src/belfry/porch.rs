//! 방1 "벙어리 종의 현관"의 모습. 자리와 규칙은 `sim::belfry::porch`, 모형은 `assets/scans/bel_porch.py`가 정한다.

use glam::{Quat, Vec3};
use sim::World;
use sim::belfry::porch::{BANKS, BROAD, FLIGHTS, LANES, RING};
use sim::belfry::{AXIS, PORCH, STOREY, UPPER, mirror, turn};
#[cfg(test)]
use sim::belfry::{between, polar};

use super::{beam, flights};
use crate::devices;
use crate::render::Instance;
use crate::roof::put;
use crate::shapes::Shape::{self, *};
use crate::worn;

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[(PorBankOut, "PorBankOut"), (PorBankIn, "PorBankIn"), (PorSill, "PorSill")];

/// 움직이지 않는 것.
pub fn decor(out: &mut Vec<Instance>) {
    let axis = AXIS[PORCH];
    put(out, PorBankOut, axis, Quat::IDENTITY, Vec3::ONE);
    put(out, PorBankIn, axis, Quat::IDENTITY, Vec3::ONE);
    put(out, PorSill, axis + Vec3::Y * 7.0, turn(UPPER[0]), Vec3::ONE);
    // 우물 마당에서 나온 문
    let way = (BANKS[0][1] - BANKS[0][0]).normalize();
    put(out, VilArch, BANKS[0][0] + way * 0.2, Quat::from_rotation_y((-way.x).atan2(-way.z)), Vec3::ONE);
    // 내려앉은 큰 종. 바닥에 입을 묻고 조금 기울었다.
    put(out, BelBell, axis + Vec3::Y * 5.6, Quat::from_rotation_y(0.6) * Quat::from_rotation_z(0.09), Vec3::splat(3.6));
    // 무너진 다릿목에 남은 기중기. 고리는 그 팔에 걸렸다.
    let ring = axis + RING;
    let [foot, top] = [ring + Vec3::new(0.6, -RING.y - 11.8, -5.2), ring + Vec3::new(0.6, 3.4, -5.2)];
    beam(out, foot, top, 1.5);
    beam(out, foot + Vec3::new(3.2, 0.0, -2.4), top - Vec3::Y * 5.0, 1.1);
    beam(out, foot + Vec3::new(-3.2, 0.0, -2.4), top - Vec3::Y * 5.0, 1.1);
    let tip = ring.with_y(top.y - 0.5) - (top - ring).with_y(0.0) * 0.12;
    beam(out, top - Vec3::Y * 0.5 + (top - ring).with_y(0.0) * 0.25, tip, 1.1);
    beam(out, top - Vec3::Y * 3.2, tip.lerp(top - Vec3::Y * 0.5, 0.45), 0.8);
    devices::cord(out, CordChain, ring + Vec3::Y * 0.8, ring.with_y(top.y - 0.5), 1.4);
}

/// 둑길 옆 기둥에 걸린 갈고리. 집으면 기둥만 남는다.
pub fn gear(out: &mut Vec<Instance>, at: Vec3, taken: bool, time: f32) {
    let foot = at + Vec3::new(-0.7, -1.4, 0.9);
    beam(out, foot - Vec3::Y * 0.3, foot + Vec3::Y * 2.0, 0.55);
    if !taken {
        put(out, VilGear, foot + Vec3::new(0.0, 1.75, -0.16), Quat::IDENTITY, Vec3::ONE);
        worn::fire(out, foot + Vec3::Y * 2.02, 0.2, 1.0, time, 17);
    }
}

/// 이 방의 길과 장치가 멎은 모습. 탑의 다섯 방(`room`)에 저마다 한 번씩 그려, 이웃 방에서도 보인다. 제 방에서 움직이는 것은 `room`이 제 방이면 빼고 `scene`에서 그린다.
pub fn still(out: &mut Vec<Instance>, room: usize) {
    // 저울 방부터는 윗회랑의 한 조각이 내려앉은 뒤다. 그것은 저울이 그린다.
    if room == PORCH {
        let foot = AXIS[room] + Vec3::Y * STOREY;
        for a in (0..6).map(|k| LANES[0][0] + 15.0 * (k as f32 + 0.5)) {
            // 윗문 밑에서는 회랑이 벽까지 닿는다.
            put(out, if (BROAD[0]..BROAD[1]).contains(&a) { BelDeck } else { BelLane }, foot, turn(a), Vec3::ONE);
            put(out, BelLane, foot, turn(mirror(a)), Vec3::ONE);
        }
    }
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
pub const FLOORS: &[Shape] = &[PorBankOut, PorBankIn, PorSill];

/// 길이 지나지만 `decor`와 `still`에 발판이 없는 자리. 일부러 끊은 데와 `scene`이 그리는 움직이는 발판이다.
#[cfg(test)]
pub fn bare(p: Vec3) -> bool {
    let [r, a] = polar(PORCH, p);
    // 끊긴 둑길과, 윗문의 턱에서 내려서는 데
    (-55.0..-29.0).contains(&(p.x - AXIS[PORCH].x)) || between(a, UPPER[0]) < 7.0 && between(a, UPPER[0]) > 4.0 && r > 19.0
}
