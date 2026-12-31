//! 방1 "조각 맞추는 방"의 모습. 자리와 규칙은 `sim::glass::puzzle`, 모형은 `assets/scans/gla_puzzle.py`가 정한다.

use glam::{Quat, Vec3};
use sim::World;
use sim::level::Switch;
use sim::glass::puzzle::{FLOOR, HUSH, SILL, STEP, TIER, WALL};
use sim::glass::{AXIS, PUZZLE, spot};

use super::{beam, pool, round, tangent};
use crate::models::random;
use crate::hall::{Lamp, Mood};
use crate::render::Instance;
use crate::roof::put;
use crate::shapes::Shape::{self, *};

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[];

/// 움직이지 않는 것.
pub fn decor(out: &mut Vec<Instance>) {
    let axis = AXIS[PUZZLE];
    round(out, axis, WALL, |_| FLOOR + STEP, |a| (!(170.0..190.0).contains(&a)).then_some([1, 0, 1, 1, 0][a as usize / 15 % 5]));
    for n in 1..3 {
        round(out, axis, WALL, |_| FLOOR + STEP - 12.0 * n as f32, |_| Some(1));
    }
    round(out, axis, WALL, |_| FLOOR + STEP + 11.5, |a| [None, Some(2), None, Some(2), Some(1)][a as usize / 15 % 5]);
    pool(out, axis + Vec3::Y * 2.0, WALL);
    // 덮개를 걸었던 들보 넷의 밑동. 벽에서 나와 부러졌다.
    for a in [40.0, 130.0, 220.0, 310.0] {
        beam(out, spot(PUZZLE, WALL + 0.3, a, FLOOR - 0.9), spot(PUZZLE, WALL - 1.6, a, FLOOR - 0.9), 1.6);
    }
}

/// 둥근 덮개의 널. 가운데가 낮고 둘레가 한 단 높다. 서쪽에는 문턱에서 내려오는 단이 있다. 떨어지는 동안에는 저마다 돌며 진다.
pub(super) fn lid(out: &mut Vec<Instance>, fell: f32) {
    let axis = AXIS[PUZZLE] + Vec3::Y * FLOOR;
    let mut plank = |n: u32, at: Vec3, rot: Quat, long: f32| {
        let luck = |k: u32| random(n * 17 + k + 900);
        let (late, spin) = (0.25 * luck(0), Vec3::new(luck(1) - 0.5, (luck(2) - 0.5) * 0.4, luck(3) - 0.5) * 3.0);
        let t = (fell - late).max(0.0);
        let at = at - Vec3::Y * (4.9 * t * t + 0.015 * luck(4));
        put(out, if n % 2 == 0 { GlaPlank0 } else { GlaPlank1 }, at, Quat::from_scaled_axis(spin * t) * rot, Vec3::new(long, 1.0, 1.0));
    };
    let mut n = 0;
    let rows = (TIER / 0.46) as i32;
    for row in -rows..=rows {
        let z = row as f32 * 0.46;
        let half = (TIER * TIER - z * z).max(0.0).sqrt();
        let parts = (half * 2.0 / 4.6).ceil().max(1.0);
        for k in 0..parts as u32 {
            plank(n, axis + Vec3::new(-half + half * 2.0 * (k as f32 + 0.5) / parts, 0.0, z), Quat::IDENTITY, half * 2.0 / parts - 0.02);
            n += 1;
        }
    }
    for k in 0..216 {
        let a = k as f32 / 216.0 * 360.0;
        plank(n + k, spot(PUZZLE, (TIER + WALL) / 2.0, a, FLOOR + STEP), tangent(a) * Quat::from_rotation_y(std::f32::consts::FRAC_PI_2), WALL - TIER + 0.1);
    }
    for (step, low) in [(0.0, 0.0), (1.0, 0.35), (2.0, 0.7), (3.0, 1.05)] {
        let ends = if step == 0.0 { [WALL, 13.2] } else { [13.9 - step * 0.7, 13.2 - step * 0.7] };
        let count = ((ends[0] - ends[1]) / 0.44f32).ceil();
        for k in 0..count as u32 {
            let r = ends[0] + (ends[1] - ends[0]) * (k as f32 + 0.5) / count;
            plank(n + 300 + k + step as u32 * 20, spot(PUZZLE, r, 180.0, FLOOR + SILL - low), tangent(180.0), 4.0);
        }
    }
}

/// 매 프레임 그리는 장치.
pub fn scene(out: &mut Vec<Instance>, world: &World, _: f32, t: f32) {
    let Some(works) = world.level.floor.as_ref().map(|f| &f.glass.puzzle) else { return };
    let fell = works.loosed.filter(|_| works.open).map_or(0.0, |at| ((world.tick - at - HUSH) as f32 + t) / 60.0);
    if fell < 4.0 {
        lid(out, fell);
    }
}

/// 스위치 `s`에 딸린 이 방의 그림. 쐐기(`Target`)와 물통(`Basin`)은 통째로 여기서 그린다. `age`는 켜진 뒤의 틱이고 꺼져 있으면 없다. `wheel`은 빛추에서만 오는, 사슬이 나가는 도르래의 자리다.
pub fn gear(_: &mut Vec<Instance>, _: &World, _: &Switch, _: Option<f32>, _: Option<Vec3>, _: f32) {}

/// 이 방의 장치가 바꾸는 빛. 매 프레임 불리고, 방의 날씨에서 처음 값이 온다.
pub fn mood(_: &World, _: f32, _: &mut Mood, _: &mut Vec<Lamp>) {}

/// 방 밖에 보이는 것. `decor`와 달리 방의 자리에서 잘리지 않는다.
pub fn beyond(_: &mut Vec<Instance>) {}

/// `Event::Cue(8 * (방 + 1) + n)`의 소리.
pub const SOUNDS: [super::Sound; 8] = [super::QUIET; 8];

/// `Event::Cue(8 * (방 + 1) + n)`이 난 자리에 피는 빛. `n`은 0에서 7까지다.
pub fn cue(_: &mut Vec<Instance>, _: Vec3, _: u8, _: f32, _: u32) {}

/// 사람이 디디는 이 방의 모형. 발밑에 그림이 있는지 재는 시험이 읽는다.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[];

/// 길이 지나지만 `decor`에 발판이 없는 자리. 일부러 끊은 데와 `scene`이 그리는 움직이는 발판이다.
#[cfg(test)]
pub fn bare(_: Vec3) -> bool {
    false
}
