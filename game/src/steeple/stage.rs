//! 방 4 "볕뉘의 무대"의 모습. 자리와 규칙은 `sim::steeple::stage`, 모형은 `assets/scans/ste_stage.py`가 정한다.

use std::f32::consts::FRAC_PI_2;

use glam::{Quat, Vec3};
use sim::World;
use sim::level::{Level, Switch};
use sim::steeple::stage::HATCH;
use sim::steeple::{AXIS, STAGE};
use sim::throne::spire::{COURT, COURT_ROUND, CROWN, LANDING, LANDINGS, PORCH, ROOF, SPIRE};

use super::{BAY, Hole, QUIET, Sound, TIER, deck, floorboards, ring, rope, row, slab};
use crate::glass::{beam, pillar};
use crate::hall::{Lamp, Mood};
use crate::keep::foot::sills;
use crate::render::Instance;
use crate::shapes::Shape;

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[];

/// 움직이지 않는 것.
// shortcut: 발 디딜 데와 탑의 벽만 공통 연장으로 세운 바탕이다, 무대를 짓는 갈래가 `SteCourt`부터의 제 모형으로 바꾼다
pub fn decor(out: &mut Vec<Instance>, _level: &Level) {
    let c = AXIS[STAGE];
    let v = Vec3::new;
    // 들보와 널로 덮은 곁탑의 마루와 문간.
    pillar(out, c + COURT - Vec3::Y * 0.3, COURT_ROUND - 0.6, 35.0);
    floorboards(out, c + COURT, [0.0, COURT_ROUND]);
    let [mid, half] = PORCH;
    deck(out, &[c + mid - Vec3::X * half.x, c + mid + Vec3::X * (half.x + 1.5)], half.z);
    let wall = c + mid - Vec3::Z * 3.3;
    for (from, to) in [(-BAY / 2.0 - 2.6, -BAY / 2.0), (BAY / 2.0, BAY / 2.0 + 2.6)] {
        row(out, [wall + Vec3::X * from, wall + Vec3::X * to], Vec3::Z, 1);
    }
    for x in [-3.2, 3.2] {
        beam(out, c + mid + v(x, -30.0, 1.8), c + mid + v(x, -0.3, 1.8), 1.8);
    }
    // 첨탑과 그 벽에서 내민 세 단, 널을 깐 지붕.
    ring(out, STAGE, SPIRE, (ROOF - 0.6 - TIER * 6.0, 6), &[Hole { at: [0.0, 0.0], sill: None }], true);
    for (at, turn) in LANDINGS {
        let (rot, long) = (Quat::from_rotation_y(turn), LANDING * 2.0);
        slab(out, c + at, rot, [long.x, long.y]);
        let inward = (-at).with_y(0.0).normalize();
        for s in [-0.8, -0.3, 0.3, 0.8] {
            let edge = c + at + inward.cross(Vec3::Y) * s * LANDING.x - Vec3::Y * 0.4;
            beam(out, edge + inward * 9.0 - Vec3::Y * 7.0, edge - inward * 4.0, 1.7);
            beam(out, edge + inward * 9.0, edge - inward * LANDING.y, 1.7);
        }
        rope(out, &[-1.0, 1.0].map(|s| c + at - inward * (LANDING.y - 0.1) + inward.cross(Vec3::Y) * s * LANDING.x));
    }
    floorboards(out, c + Vec3::Y * ROOF, [0.0, CROWN]);
    for a in (0..18).map(|k| k as f32 * 20.0) {
        let out_ = Quat::from_rotation_y(a.to_radians()) * Vec3::X;
        beam(out, c + out_ * SPIRE + Vec3::Y * (ROOF - 6.0), c + out_ * (CROWN - 0.4) + Vec3::Y * (ROOF - 0.5), 1.8);
    }
}

/// 매 프레임 그리는 장치: 놓이고 걷히는 비탈과 마루, 바닥에서 솟은 턱, 이긴 뒤에 열리는 들창.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, _: f32) {
    let floor = world.level.floor.as_ref().expect("층 안이다");
    for (n, p) in floor.stage.pieces.iter().enumerate().filter(|(_, p)| p.part < 1.0) {
        let shake = if p.shakes() { Vec3::new((time * 71.0 + n as f32).sin(), (time * 93.0).sin(), (time * 83.0).cos()) * 0.07 } else { Vec3::ZERO };
        for b in p.boxes(&world.level) {
            let (top, rot) = (b.center + shake + b.rot * Vec3::Y * b.half.y, b.rot * Quat::from_rotation_y(FRAC_PI_2));
            slab(out, top, rot, [b.half.z * 2.0, b.half.x * 2.0]);
        }
    }
    sills(out, floor);
    if floor.boss.as_ref().is_some_and(|b| b.hp <= 0.0) {
        // 뒤로 젖혀진 문짝 곁의 기둥에 등이 걸렸다.
        let at = AXIS[STAGE] + HATCH;
        slab(out, at + Vec3::new(1.6, 1.2, 0.0), Quat::from_rotation_z(1.9), [2.4, 3.0]);
        let post = at + Vec3::new(1.9, 0.0, 2.2);
        beam(out, post, post + Vec3::Y * 3.9, 1.0);
        super::sconce(out, post + Vec3::new(-0.15, 3.4, 0.0), Vec3::NEG_X);
    }
}

/// 스위치 `s`에 딸린 이 방의 그림.
pub fn gear(_: &mut Vec<Instance>, _: &World, _: &Switch, _: Option<f32>, _: f32) {}

/// 이 방의 장치가 바꾸는 빛. 매 프레임 불리고, 방의 날씨에서 처음 값이 온다.
pub fn mood(_: &World, _: f32, _: &mut Mood, _: &mut Vec<Lamp>) {}

/// 방의 구역 밖에 보이는 것. `decor`와 달리 방의 자리에서 잘리지 않는다. 성과 마을과 산은 `steeple::surround`가 이미 그린다.
pub fn beyond(_: &mut Vec<Instance>) {}

/// `Event::Cue(64 + n)`의 소리.
pub const SOUNDS: [Sound; 8] = [QUIET; 8];
/// `Event::Cue(72 + n)`의 소리. 볕뉘의 싸움이다.
pub const DUEL: [Sound; 8] = [QUIET; 8];

/// `Event::Cue(64 + n)`이 난 자리에 피는 빛. `n`은 0에서 7까지다.
pub fn cue(_: &mut Vec<Instance>, _: Vec3, _: u8, _: f32, _: u32) {}

/// `Event::Cue(72 + n)`이 난 자리에 피는 빛.
pub fn struck(_: &mut Vec<Instance>, _: Vec3, _: u8, _: f32, _: u32) {}

/// 시험이 이 방의 길로 치는 모형과, 방이 제 모습으로 이미 그린 바닥이라 널을 깔지 않는 데.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[];
