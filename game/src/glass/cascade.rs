//! 방3 "계단 폭포"의 모습. 자리와 규칙은 `sim::glass::cascade`, 모형은 `assets/scans/gla_cascade.py`가 정한다.

use glam::Vec3;
use sim::World;
use sim::level::Switch;
use sim::glass::cascade::{BRIDGES, HALF, NARROW, ROAD_AT, TERRACES, TOWER};
use sim::glass::{AXIS, CASCADE, spot};

use super::{boards, pillar, pool, props, rail};
use crate::hall::{Lamp, Mood};
use crate::render::Instance;
use crate::shapes::Shape;

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[];

/// 물탑 밑의 고인 물.
const GROUND: f32 = -4.0;

fn arc(r: f32, [from, to, low, high]: [f32; 4]) -> Vec<Vec3> {
    let count = ((to - from) / 4.0).ceil() as u32;
    (0..=count).map(|k| { let t = k as f32 / count as f32; spot(CASCADE, r, from + (to - from) * t, low + (high - low) * t) }).collect()
}

/// 움직이지 않는 것.
pub fn decor(out: &mut Vec<Instance>) {
    let axis = AXIS[CASCADE];
    pillar(out, axis + Vec3::Y * TOWER[1], TOWER[0], TOWER[1] - GROUND);
    let ends = [[178.0, 200.0, 0.0, 0.0], [500.0, 512.0, 5.0, 5.0]];
    for part in TERRACES.into_iter().chain(ends) {
        let road = arc(ROAD_AT, part);
        boards(out, &road, HALF);
        props(out, &road, HALF, 4.5, GROUND);
        rail(out, &arc(ROAD_AT + HALF - 0.12, part));
    }
    for [from, to, y] in BRIDGES {
        let road = arc(ROAD_AT, [from - 0.5, to + 0.5, y, y]);
        boards(out, &road, NARROW);
        props(out, &road, NARROW, 6.0, GROUND);
    }
    pool(out, axis + Vec3::Y * GROUND, 30.0);
}

/// 매 프레임 그리는 장치.
pub fn scene(_: &mut Vec<Instance>, _: &World, _: f32, _: f32) {}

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
