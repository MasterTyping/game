//! 방2 "갈라진 고리"의 모습. 자리와 규칙은 `sim::keep::ring`, 모형은 `assets/scans/kee_ring.py`가 정한다.
// shortcut: 도개교와 버팀기둥과 돌걸상이 없다, C 갈래가 `kee_ring`의 모형으로 바꾼다

use glam::Vec3;
use sim::World;
use sim::keep::ring::{APART, BRIDGE, DOORS, HALF, LOW, PAVED, TOP, leaf, run};
use sim::keep::{AXIS, RING, beside, spot};
use sim::level::Switch;

use super::{arc_paved, brackets, paved};
use crate::glass::{beam, boards, props, rail};
use crate::hall::{Lamp, Mood};
use crate::render::Instance;
use crate::shapes::Shape;

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[];

/// 움직이지 않는 것.
pub fn decor(out: &mut Vec<Instance>) {
    let c = AXIS[RING];
    for side in [1.0, -1.0] {
        let road = run(side);
        paved(out, &road, HALF[0]);
        brackets(out, RING, &road, HALF[0], 4.2);
        rail(out, &beside(&road, side * (HALF[0] - 0.12)));
        boards(out, &leaf(side), HALF[0]);
        rail(out, &leaf(side).map(|p| p - (p - c).with_y(0.0).normalize() * (HALF[0] - 0.12)));
    }
    for (a, y) in [(DOORS[0], TOP), (DOORS[1], LOW)] {
        arc_paved(out, RING, [PAVED[0], PAVED[1] + 0.6], [a - APART, a + APART], y);
        let edge: Vec<Vec3> = (0..=6).map(|k| spot(RING, PAVED[0] + 0.3, a - APART + APART * k as f32 / 3.0, y)).collect();
        rail(out, &edge);
        brackets(out, RING, &edge.iter().map(|p| *p + (*p - c).with_y(0.0).normalize() * 3.0).collect::<Vec<_>>(), 3.0, 3.6);
    }
    // 비 치는 다리: 널길과 난간, 기둥과 지붕의 마룻대.
    boards(out, &BRIDGE, HALF[1]);
    props(out, &BRIDGE[12..], HALF[1], 5.0, 2.0);
    for side in [1.0, -1.0] {
        let edge = beside(&BRIDGE[12..], side * (HALF[1] - 0.12));
        rail(out, &edge);
        for (at, _) in crate::glass::along(&edge, 3.4) {
            beam(out, at, at + Vec3::Y * 3.6, 0.7);
        }
        for pair in edge.chunks(4).collect::<Vec<_>>().windows(2) {
            beam(out, pair[0][0] + Vec3::Y * 3.6, pair[1][0] + Vec3::Y * 3.6, 0.7);
        }
    }
    let roof: Vec<Vec3> = BRIDGE[12..].iter().map(|p| *p + Vec3::Y * 3.9).collect();
    boards(out, &roof, HALF[1] + 0.5);
}

/// 매 프레임 그리는 장치.
pub fn scene(_: &mut Vec<Instance>, _: &World, _: f32, _: f32) {}

/// 스위치 `s`에 딸린 이 방의 그림. `age`는 켜진 뒤의 틱이고 꺼져 있으면 없다.
pub fn gear(_: &mut Vec<Instance>, _: &World, _: &Switch, _: Option<f32>, _: f32) {}

/// 이 방의 장치가 바꾸는 빛. 매 프레임 불리고, 방의 날씨에서 처음 값이 온다.
pub fn mood(_: &World, _: f32, _: &mut Mood, _: &mut Vec<Lamp>) {}

/// 방의 구역 밖에 보이는 것. `decor`와 달리 방의 자리에서 잘리지 않는다. 아성의 벽과 갱과 밧줄은 `keep::surround`가 이미 그린다.
pub fn beyond(_: &mut Vec<Instance>) {}

/// `Event::Cue(8 * 2 + n)`의 소리.
pub const SOUNDS: [super::Sound; 8] = [super::QUIET; 8];

/// `Event::Cue(8 * 2 + n)`이 난 자리에 피는 빛. `n`은 0에서 7까지다.
pub fn cue(_: &mut Vec<Instance>, _: Vec3, _: u8, _: f32, _: u32) {}

/// 사람이 디디는 이 방의 모형. 발밑에 그림이 있는지 재는 시험이 읽는다.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[];

/// 길이 지나지만 `decor`에 발판이 없는 자리. 일부러 끊은 데와 `scene`이 그리는 움직이는 발판이다.
#[cfg(test)]
pub fn bare(_: Vec3) -> bool {
    false
}
