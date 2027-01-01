//! 방 1 "되쌓는 계단"의 모습. 자리와 규칙은 `sim::steeple::stair`, 모형은 `assets/scans/ste_stair.py`가 정한다.

use std::f32::consts::FRAC_PI_2;

use glam::{Quat, Vec3};
use sim::World;
use sim::level::{Level, Switch};
use sim::steeple::stair::{BRIDGED, CLEFT, CLIMB, CROWN, HALF, HEART, LONG, TOP, WALL};
use sim::steeple::{AXIS, STAIR, beside, spot};
use sim::throne::organ::{CASE, DEEP, stair_at};
use sim::throne::steps::PART;

use super::{Hole, deck, floorboards, leaf, moving, ring, rope, row, slab};
use crate::glass::{along, beam, pillar};
use crate::hall::{Lamp, Mood};
use crate::render::Instance;
use crate::roof::put;
use crate::shapes::Shape::{self, *};


/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[];

/// 디딤판 한 장. 바깥쪽에서도 이웃과 틈이 없게 길다.
const TREAD: [f32; 2] = [PART * 1.24, DEEP];

/// 움직이지 않는 것.
// shortcut: 길과 벽과 기둥만 공통 연장으로 세운 바탕이다, 계단을 짓는 갈래가 기둥과 디딤판과 꼭대기를 제 모형으로 바꾼다
pub fn decor(out: &mut Vec<Instance>, level: &Level) {
    let c = AXIS[STAIR];
    ring(out, STAIR, WALL[0] + 0.2, (-0.6, 5), &[Hole { at: CLEFT, sill: None }, Hole { at: [CLIMB[1], leaf(WALL[0])], sill: Some(TOP) }, Hole { at: [180.0, leaf(WALL[0])], sill: Some(0.0) }], false);
    floorboards(out, c, [CASE - 1.0, WALL[1]]);
    // 기둥: 속이 빈 가운데 층의 두 문만 비운다.
    pillar(out, c + Vec3::Y * (HEART - 0.5), CASE, HEART - 0.5);
    // 꼭대기에는 마루가 깔린다. 돌은 그 밑까지만 쌓는다.
    // 기둥의 한 단은 5 m다. 더 내려오면 가운데 층의 두 문을 막는다.
    pillar(out, c + Vec3::Y * (CROWN - 0.9), CASE + 0.4, 5.0);
    for k in [1.0, 2.0, 3.0, 5.0, 6.0, 7.0] {
        put(out, GlaTower, c + Vec3::Y * (HEART - 0.2), Quat::from_rotation_y((45.0f32 * k + 90.0).to_radians()), Vec3::new(CASE / 9.0, 1.27, CASE / 9.0));
    }
    // 기둥 속: 널마루 한 장 위에 회벽 두 낯과 널천장이 섰다.
    floorboards(out, c + Vec3::Y * HEART, [0.0, CASE + 0.2]);
    for z in [-7.9, 7.9] {
        // 문지방이 마루와 단의 벌어진 사이를 덮는다.
        slab(out, c + Vec3::new(0.0, HEART - 0.03, z), Quat::from_rotation_y(FRAC_PI_2), [1.4, 6.6]);
    }
    for x in [-3.3f32, 3.3] {
        row(out, [-5.75, 5.75].map(|z| c + Vec3::new(x + 0.1f32.copysign(x), HEART, z)), Vec3::NEG_X * x.signum(), 1);
    }
    floorboards(out, c + Vec3::Y * (HEART + 7.0), [0.0, CASE - 1.0]);
    floorboards(out, c + Vec3::Y * (CROWN + 0.01), [0.0, CASE + 0.5]);
    // 처음부터 놓인 디딤판. 짝이 놓는 것은 `scene`이 그린다.
    let floor = level.floor.as_ref().expect("층 안이다");
    let later: Vec<Vec3> = floor.throne.lanes.iter().flat_map(|l| l.parts.iter().map(|p| p.1)).collect();
    for (at, turn) in (0..2).flat_map(|side| (0..(LONG / PART) as usize).map(move |n| stair_at(AXIS[STAIR], side, (n as f32 + 0.5) * PART))) {
        if later.iter().all(|p| p.distance(at) > 0.6) {
            slab(out, at, turn, TREAD);
        }
        // 디딤판마다 기둥에서 내민 까치발.
        let inner = (c - at).with_y(0.0).normalize();
        beam(out, at + inner * (DEEP / 2.0 + 0.5) - Vec3::Y * 1.3, at - inner * (DEEP / 2.0 - 0.5) - Vec3::Y * 0.35, 0.8);
    }
    deck(out, &BRIDGED[6..], HALF);
    rope(out, &beside(&BRIDGED[14..], -HALF + 0.08));
    for (at, _) in along(&BRIDGED[20..], 3.0) {
        let out_ = (at - c).with_y(0.0).normalize();
        beam(out, at + out_ * 2.2 - Vec3::Y * 2.0, at - out_ * 1.4 - Vec3::Y * 0.4, 1.1);
    }
    // 기둥 꼭대기에서 벽까지 건너지른 들보에 볕뉘의 등이 걸려 있다.
    for a in [30.0, 120.0] {
        beam(out, spot(STAIR, WALL[0], a, CROWN + 17.0), spot(STAIR, WALL[0], a + 180.0, CROWN + 17.0), 2.4);
    }
}

/// 매 프레임 그리는 장치: 짝이 놓는 디딤판.
pub fn scene(out: &mut Vec<Instance>, world: &World, _: f32, t: f32) {
    let floor = world.level.floor.as_ref().expect("층 안이다");
    for (at, rot, size) in moving(floor, STAIR, TREAD, t) {
        slab(out, at, rot, size);
    }
}

/// 스위치 `s`에 딸린 이 방의 그림. 걸음이 켜는 것은 `scene`의 디딤판이 곧 그림이다.
pub fn gear(_: &mut Vec<Instance>, _: &World, _: &Switch, _: Option<f32>, _: f32) {}

/// 이 방의 장치가 바꾸는 빛. 매 프레임 불리고, 방의 날씨에서 처음 값이 온다.
pub fn mood(_: &World, _: f32, _: &mut Mood, _: &mut Vec<Lamp>) {}

/// 알림 5 ~ 40의 그림. `n`은 0부터 열여덟이 1P의 걸음, 그다음 열여덟이 2P의 걸음이고 낮은 음에서 높은 음의 차례다.
pub fn cue(_: &mut Vec<Instance>, _: Vec3, _: u8, _: f32, _: u32) {}

/// 시험이 이 방의 길로 치는 모형과, 방이 제 모습으로 이미 그린 바닥이라 널을 깔지 않는 데.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[];
#[cfg(test)]
pub fn bare(_: Vec3) -> bool {
    false
}
