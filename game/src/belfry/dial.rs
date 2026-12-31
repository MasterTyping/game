//! 당목의 무대의 모습. 자리와 규칙은 `sim::belfry::dial`, 모형은 `assets/scans/bel_dial.py`가 정한다.

use glam::{Quat, Vec3};
use sim::World;
use sim::belfry::{AXIS, DIAL, OUTER, STOREY, turn};

use crate::render::Instance;
use crate::roof::put;
use crate::shapes::Shape::{self, *};

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[(DiaHour, "DiaHour"), (DiaMid, "DiaMid"), (DiaPath, "DiaPath")];

/// 움직이지 않는 것.
pub fn decor(out: &mut Vec<Instance>) {
    let axis = AXIS[DIAL];
    (0..12).for_each(|n| put(out, DiaHour, axis, turn(n as f32 * 30.0), Vec3::ONE));
    put(out, DiaMid, axis, Quat::IDENTITY, Vec3::ONE);
    put(out, DiaPath, axis - Vec3::X * 33.5, Quat::IDENTITY, Vec3::ONE);
}

/// 나온 탑. 옆방의 하늘에 비치지 않게 이 방의 바깥 풍경으로 그린다.
pub fn tower(out: &mut Vec<Instance>) {
    let axis = AXIS[DIAL];
    let tower = axis - Vec3::X * (39.0 + OUTER);
    for k in 0..8 {
        let a = k as f32 * 45.0;
        for n in -1..6 {
            put(out, if k == 0 && n == 0 { BelOuterGate } else { BelOuter }, tower + Vec3::Y * STOREY * n as f32, turn(a), Vec3::ONE);
        }
    }
    put(out, BelDoor, axis - Vec3::X * (39.0 + OUTER - 44.0), turn(180.0), Vec3::ONE);
    (0..24).for_each(|k| put(out, BelParapet, tower + Vec3::Y * STOREY * 6.0, turn(k as f32 * 15.0), Vec3::ONE));
}

/// 매 프레임 그리는 장치.
pub fn scene(_: &mut Vec<Instance>, _: &World, _: f32, _: f32) {}

/// `Event::Cue(8 * 방 + n)`의 소리.
pub const SOUNDS: [super::Sound; 8] = [super::QUIET; 8];

/// `Event::Cue(8 * 방 + n)`이 난 자리에 피는 빛. `n`은 0에서 7까지다.
pub fn cue(_: &mut Vec<Instance>, _: Vec3, _: u8, _: f32, _: u32) {}

/// 사람이 디디는 이 방의 모형. 발밑에 그림이 있는지 재는 시험이 읽는다.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[DiaHour, DiaMid, DiaPath];

/// 길이 지나지만 `decor`와 `still`에 발판이 없는 자리. 일부러 끊은 데와 `scene`이 그리는 움직이는 발판이다.
#[cfg(test)]
pub fn bare(_: Vec3) -> bool {
    false
}
