//! 방0 "먹줄 마당"의 모습. 자리와 규칙은 `sim::keep::court`, 모형은 `assets/scans/kee_court.py`가 정한다.
// shortcut: 매달린 방은 널로 싼 상자이고 창살과 널다리가 없다, A 갈래가 `kee_court`의 모형으로 바꾼다

use glam::Vec3;
use sim::World;
use sim::keep::court::{AXLE, HALF, LEDGE, SILL, part};
use sim::keep::{AXIS, COURT, beside};
use sim::level::Switch;

use super::{brackets, clad, paved};
use crate::glass::{beam, rail};
use crate::hall::{Lamp, Mood};
use crate::render::Instance;
use crate::shapes::Shape;

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[];

/// 움직이지 않는 것.
pub fn decor(out: &mut Vec<Instance>) {
    for (n, half) in [(0, HALF[0]), (1, HALF[1]), (3, HALF[2])] {
        paved(out, part(n), half);
        brackets(out, COURT, part(n), half, 4.2);
    }
    let c = AXIS[COURT];
    let [[west, east], [north, south]] = SILL;
    let z = (north + south) / 2.0;
    paved(out, &[c + Vec3::new(west, LEDGE, z), c + Vec3::new(east, LEDGE, z)], (south - north) / 2.0);
    for side in [1.0, -1.0] {
        rail(out, &beside(&part(3)[8..], side * (HALF[2] - 0.12)));
    }
    // 매달린 방을 꿴 굴대. 뒤쪽 벽에서 나온다.
    beam(out, c + Vec3::new(0.0, AXLE.y, -35.0), c + Vec3::new(0.0, AXLE.y, -11.0), 2.6);
}

/// 매 프레임 그리는 장치.
pub fn scene(out: &mut Vec<Instance>, world: &World, _: f32, _: f32) {
    let Some(cradle) = world.level.floor.as_ref().and_then(|f| f.heart.cradles.first()) else { return };
    let set = &world.level.floor.as_ref().expect("층 안이다").sets[cradle.set];
    set.blocks.iter().for_each(|b| clad(out, &world.level.blocks[b.0], false));
}

/// 스위치 `s`에 딸린 이 방의 그림. `age`는 켜진 뒤의 틱이고 꺼져 있으면 없다.
pub fn gear(_: &mut Vec<Instance>, _: &World, _: &Switch, _: Option<f32>, _: f32) {}

/// 이 방의 장치가 바꾸는 빛. 매 프레임 불리고, 방의 날씨에서 처음 값이 온다.
pub fn mood(_: &World, _: f32, _: &mut Mood, _: &mut Vec<Lamp>) {}

/// 방의 구역 밖에 보이는 것. `decor`와 달리 방의 자리에서 잘리지 않는다. 아성의 벽과 갱과 밧줄은 `keep::surround`가 이미 그린다.
pub fn beyond(_: &mut Vec<Instance>) {}

/// `Event::Cue(8 * 0 + n)`의 소리.
pub const SOUNDS: [super::Sound; 8] = [super::QUIET; 8];

/// `Event::Cue(8 * 0 + n)`이 난 자리에 피는 빛. `n`은 0에서 7까지다.
pub fn cue(_: &mut Vec<Instance>, _: Vec3, _: u8, _: f32, _: u32) {}

/// 사람이 디디는 이 방의 모형. 발밑에 그림이 있는지 재는 시험이 읽는다.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[];

/// 길이 지나지만 `decor`에 발판이 없는 자리. 일부러 끊은 데와 `scene`이 그리는 움직이는 발판이다. 매달린 방이 도는 자리다.
#[cfg(test)]
pub fn bare(p: Vec3) -> bool {
    (p - AXIS[COURT] - AXLE).with_z(0.0).length() < 15.6 && (-35.0..-13.0).contains(&(p.z - AXIS[COURT].z))
}
