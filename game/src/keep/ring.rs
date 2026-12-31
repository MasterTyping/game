//! 방2 "갈라진 고리"의 모습. 자리와 규칙은 `sim::keep::ring`, 모형은 `assets/scans/kee_ring.py`가 정한다.
// shortcut: 도개교와 버팀기둥과 돌걸상이 없다, C 갈래가 `kee_ring`의 모형으로 바꾼다

use glam::{Quat, Vec3};
use sim::World;
use sim::keep::ring::{APART, BRIDGE, DOORS, HALF, LOW, PAVED, TOP, leaf, run};
use sim::keep::{AXIS, RING, beside, spot};
use sim::level::{Block, Look, Switch};

use super::{arc_paved, brackets, clad, paved};
use crate::glass::{beam, boards, facing, props, rail};
use crate::hall::{Lamp, Mood};
use crate::render::Instance;
use crate::roof::put;
use crate::shapes::Shape::{self, *};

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
pub fn beyond(out: &mut Vec<Instance>) {
    // 다리가 닿는 별채. 다음 방의 문이 허공에 서지 않게 땅에서부터 올라온 돌채다.
    // shortcut: 돌벽으로 싼 상자다, C 갈래가 `kee_ring`의 모형으로 바꾼다
    let (at, inward) = sim::keep::ring::out();
    let (deep, tall) = (4.0, 21.0);
    let (rot, center) = (facing(inward), at - inward * (deep + 1.4) + Vec3::Y * (8.6 - tall));
    // 문이 난 자리는 비우고 옆과 위와 뒤를 두른다.
    let mut wall = |[west, east]: [f32; 2], [low, high]: [f32; 2], [back, front]: [f32; 2]| {
        let half = Vec3::new(east - west, high - low, front - back) / 2.0;
        clad(out, &Block { center: at + rot * Vec3::new(west + half.x, low + half.y, back + half.z), half, rot, look: Look::Stage }, true);
    };
    for side in [[-7.0, -3.0], [3.0, 7.0]] {
        wall(side, [8.6 - 2.0 * tall, 8.6], [-9.4, -0.9]);
    }
    wall([-3.0, 3.0], [5.0, 8.6], [-9.4, -1.1]);
    wall([-3.0, 3.0], [8.6 - 2.0 * tall, -0.7], [-9.4, -0.9]);
    // 외쪽 널지붕
    let eave = |z: f32, y: f32| [-7.6, 7.6].map(|x| center + facing(inward) * Vec3::new(x, tall + y, z));
    for k in 0..12 {
        let t = (k as f32 + 0.5) / 12.0;
        let [a, b] = eave(-deep - 1.0 + (2.0 * deep + 2.6) * t, 2.6 - 2.4 * t);
        put(out, if k % 2 == 0 { GlaPlank0 } else { GlaPlank1 }, a.midpoint(b), facing(inward) * Quat::from_rotation_x(0.22), Vec3::new(15.2, 1.0, 2.1));
    }
}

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
