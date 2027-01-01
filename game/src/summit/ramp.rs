//! 방 0의 앞쪽: 여덟모의 바깥 낯, 짐을 부리던 턱, 바깥을 감아 오르는 비계. 자리와 규칙은 `sim::summit::ramp`, 모형은 `assets/scans/sum_ramp.py`가 정한다.

use std::f32::consts::TAU;

use glam::{Mat3, Quat, Vec3};
use sim::level::Level;
use sim::summit::ramp::{BAY, ENDS, HALF, LEDGE, REST, ROUND, TIERS, at, edge, helix, rise};
use sim::summit::{AXIS, CRANE, beside, spot};

use super::{QUIET, Sound};
use crate::glass::{beam, facing};
use crate::render::Instance;
use crate::roof::put;
use crate::shapes::Shape::{self, *};
use crate::steeple::rope;
use crate::devices::cord;

pub const PARTS: &[(Shape, &str)] = &[
    (SumWall0, "SumWall0"),
    (SumWall1, "SumWall1"),
    (SumWall2, "SumWall2"),
    (SumWall3, "SumWall3"),
    (SumLedge, "SumLedge"),
    (SumBay, "SumBay"),
    (SumWay0, "SumWay0"),
    (SumWay1, "SumWay1"),
    (SumWay2, "SumWay2"),
    (SumBroken0, "SumBroken0"),
    (SumBroken1, "SumBroken1"),
    (SumBroken2, "SumBroken2"),
    (SumStub0, "SumStub0"),
    (SumStub1, "SumStub1"),
    (SumStub2, "SumStub2"),
    (SumShed, "SumShed"),
    (SumCage, "SumCage"),
];

/// 여덟모의 가운데에서 낯까지와 한 낯의 높이. `sum_ramp.py`의 `FACE`, `HIGH`와 맞는다.
pub const FLAT: f32 = 12.35;
pub const HIGH: f32 = 16.0;
/// 여덟 낯이 보는 쪽. 하나는 돌이 오르는 쪽(252도)을 본다.
pub fn sides() -> impl Iterator<Item = f32> {
    (0..8).map(|n| 27.0 + 45.0 * n as f32)
}
/// 비계의 칸과 부러졌던 단의 길이.
const PIECE: [f32; 2] = [2.66, 3.0];

pub fn decor(out: &mut Vec<Instance>, _: &Level) {
    // 벽은 발밑으로도 이어진다. 밑의 네모난 탑은 구름처럼 먼 데에 있다.
    for (n, a) in sides().enumerate() {
        let foot = spot(CRANE, FLAT, a, 0.0);
        for tier in -4..1 {
            // 돌이 오르는 낯에는 창을 내지 않는다.
            let kind = if a == 252.0 && tier == 0 { 0 } else { (n * 3 + (tier + 4) as usize) % 4 };
            put(out, [SumWall0, SumWall1, SumWall2, SumWall3][kind], foot + Vec3::Y * HIGH * tier as f32 * if tier < 0 { 0.94 } else { 1.0 }, facing(foot - AXIS[CRANE]), Vec3::ONE);
        }
    }
    let half = (LEDGE[1] - LEDGE[0]) / 16.0;
    for k in 0..8 {
        put(out, SumLedge, AXIS[CRANE], Quat::from_rotation_y((LEDGE[0] + half * (2 * k + 1) as f32).to_radians()), Vec3::ONE);
    }
    put(out, SumBay, AXIS[CRANE], Quat::from_rotation_y(((BAY[0] + BAY[1]) / 2.0).to_radians()), Vec3::ONE);
    rope(out, &edge());
    scaffold(out);
    for (k, &y) in TIERS.iter().enumerate() {
        put(out, [SumStub0, SumStub1, SumStub2][k], spot(CRANE, FLAT, 252.0, y), facing(spot(CRANE, 1.0, 252.0, 0.0) - AXIS[CRANE]), Vec3::ONE);
    }
    // 벗어 놓은 돌은 벽 밑에 있다.
    put(out, SumShed, spot(CRANE, FLAT + 0.55, 244.0, 0.0), facing(spot(CRANE, 1.0, 252.0, 0.0) - AXIS[CRANE]), Vec3::ONE);
    // 짐칸은 벽에서 내민 들보에 매달렸다.
    let cage = spot(CRANE, 14.8, 203.0, 0.16);
    put(out, SumCage, cage, facing(spot(CRANE, 14.6, 222.0, 0.0) - cage.with_y(0.0)), Vec3::ONE);
    let top = cage.with_y(8.5);
    beam(out, spot(CRANE, FLAT - 0.2, 203.0, 8.7), spot(CRANE, 15.4, 203.0, 8.7), 1.0);
    beam(out, spot(CRANE, FLAT, 203.0, 6.0), spot(CRANE, 14.3, 203.0, 8.5), 0.7);
    cord(out, CordRope, cage + Vec3::Y * 2.7, top, 1.0);
}

/// `Event::Cue(12 + n)`의 소리.
pub const SOUNDS: [Sound; 4] = [QUIET; 4];

/// `Event::Cue(12 + n)`이 난 자리의 그림.
pub fn cue(_: &mut Vec<Instance>, _: Vec3, _: u8, _: f32, _: u32) {}

/// 널을 깐 길. 부러졌던 단에는 새 널을 이었고 그 사이는 세 칸을 돌려 쓴다.
fn scaffold(out: &mut Vec<Instance>) {
    let long = (ENDS[1] - ENDS[0]).to_radians() * ROUND;
    let flat = |tier: f32| (0..).map(|k| k as f32 * 0.05).find(|&s| rise(s) >= tier - 0.001).expect("비계의 단이다");
    let piece = |out: &mut Vec<Instance>, shape: Shape, s: f32, size: f32| {
        let a = ENDS[0] + (s / ROUND).to_degrees();
        let dir = (at(a + 0.6) - at(a - 0.6)).normalize();
        let side = dir.cross(Vec3::Y).normalize();
        put(out, shape, at(a), Quat::from_mat3(&Mat3::from_cols(dir, side.cross(dir), side)), Vec3::new(size, 1.0, 1.0));
    };
    let mut from = 0.0;
    for (k, to) in TIERS.iter().map(|&t| flat(t)).chain([long]).enumerate() {
        let count = ((to - from) / PIECE[0]).round().max(1.0);
        for n in 0..count as usize {
            // 바깥 가장자리가 가운데보다 길어 조금 겹친다.
            piece(out, [SumWay0, SumWay1, SumWay0, SumWay2, SumWay1][(n * 2 + k) % 5], from + (to - from) * (n as f32 + 0.5) / count, (to - from) / count / PIECE[0] * 1.06);
        }
        if k < TIERS.len() {
            piece(out, [SumBroken0, SumBroken1, SumBroken2][k], to + REST / 2.0, 1.06);
        }
        from = to + REST;
    }
    for side in [-HALF, HALF] {
        rope(out, &beside(&helix(), side));
    }
    // 위의 길을 아래의 벽에 기대는 쇠줄 대신, 길의 바깥을 세로 장대가 잇는다.
    for k in 0..15 {
        let a = ENDS[0] + 8.0 + 20.5 * k as f32;
        let foot = spot(CRANE, ROUND + HALF + 0.12, a, at(a).y);
        beam(out, foot - Vec3::Y * 1.1, foot + Vec3::Y * (2.2 + 0.5 * (a * TAU).sin()), 0.36);
    }
}
