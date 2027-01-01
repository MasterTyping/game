//! 방 0의 앞쪽: 여덟모의 바깥 낯, 짐을 부리던 턱, 바깥을 감아 오르는 비계. 자리와 규칙은 `sim::summit::ramp`, 모형은 `assets/scans/sum_ramp.py`가 정한다.

use std::f32::consts::{PI, TAU};

use glam::{Mat3, Quat, Vec3};
use sim::level::Level;
use sim::summit::ramp::{BAY, BOARD, ENDS, GUST, HALF, LASH, LEDGE, REST, ROUND, SHRINE, TIERS, at, edge, helix, rise};
use sim::summit::{AXIS, CRANE, beside, spot};

use super::{QUIET, Sound};
use crate::fx;
use crate::glass::{beam, facing};
use crate::models::{hex, instance, random};
use crate::render::{Instance, PLAIN};
use crate::roof::put;
use crate::shapes::Shape::{self, *};
use crate::sound::{MOAN, Note, WIND, WOOD};
use crate::steeple::rope;
use crate::devices::cord;

pub const PARTS: &[(Shape, &str)] = &[
    (SumWall0, "SumWall0"),
    (SumWall1, "SumWall1"),
    (SumWall2, "SumWall2"),
    (SumWall3, "SumWall3"),
    (SumWall4, "SumWall4"),
    (SumWall5, "SumWall5"),
    (SumWall6, "SumWall6"),
    (SumWall7, "SumWall7"),
    (SumLedge, "SumLedge"),
    (SumBay, "SumBay"),
    (SumWay0, "SumWay0"),
    (SumWay1, "SumWay1"),
    (SumWay2, "SumWay2"),
    (SumWay3, "SumWay3"),
    (SumWay4, "SumWay4"),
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
    // 벽은 발밑으로도 이어져 네모난 탑(`SumShaft`)에 얹힌다. 밑의 낯은 내려다볼 때만 보이므로 위의 것을 어긋나게 쓴다.
    const WALLS: [Shape; 8] = [SumWall0, SumWall1, SumWall2, SumWall3, SumWall4, SumWall5, SumWall6, SumWall7];
    for (n, a) in sides().enumerate() {
        let foot = spot(CRANE, FLAT, a, 0.0);
        for (shape, y) in [(WALLS[n], 0.0), (WALLS[(n + 3) % 8], -0.94 * HIGH)] {
            put(out, shape, foot + Vec3::Y * y, facing(foot - AXIS[CRANE]), Vec3::ONE);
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
    // 이정표 등을 얹은 까치발. 비계의 가로장에서 난간 밖으로 내밀었다.
    let arm = |r: f32, off: f32, y: f32| spot(CRANE, r, SHRINE[1] + off, TIERS[1] + y);
    for off in [-1.5, 1.5] {
        beam(out, arm(15.4, off, -0.34), arm(18.8, off, -0.22), 0.9);
        beam(out, arm(16.4, off, -1.9), arm(18.3, off, -0.32), 0.7);
    }
    for r in [17.35, 17.65, 17.95, 18.25, 18.55] {
        beam(out, arm(r, -2.7, -0.06), arm(r, 2.7, -0.06), 0.8);
    }
    // 벗어 놓은 돌은 바구니로 가는 길의 벽 밑에 있다.
    put(out, SumShed, spot(CRANE, FLAT + 0.62, 241.0, 0.0), facing(spot(CRANE, 1.0, 252.0, 0.0) - AXIS[CRANE]), Vec3::ONE);
    // 짐칸은 벽에서 내민 들보에 매달렸다.
    let cage = spot(CRANE, 14.8, 203.0, 0.16);
    put(out, SumCage, cage, facing(spot(CRANE, 14.6, 222.0, 0.0) - cage.with_y(0.0)), Vec3::ONE);
    let top = cage.with_y(8.5);
    beam(out, spot(CRANE, FLAT - 0.2, 203.0, 8.7), spot(CRANE, 15.4, 203.0, 8.7), 1.0);
    beam(out, spot(CRANE, FLAT, 203.0, 6.0), spot(CRANE, 14.3, 203.0, 8.5), 0.7);
    cord(out, CordRope, cage + Vec3::Y * 2.7, top, 1.0);
}

/// `Event::Cue(12 + n)`의 소리. 차례는 `sim::summit::ramp`의 번호와 같다. 넷째는 비었다.
pub const SOUNDS: [Sound; 4] = [
    // 새로 이은 널이 몸무게에 휜다.
    (0.32, &[Note::new(&WOOD, 0.0, 0.14, 150.0, 96.0, 0.9), Note::new(&MOAN, 0.05, 0.3, 230.0, 170.0, 0.6), Note::new(&WOOD, 0.24, 0.08, 210.0, 150.0, 0.5)]),
    // 널을 동인 줄이 도로 조인다.
    (0.24, &[Note::new(&MOAN, 0.0, 0.34, 300.0, 380.0, 0.8), Note::new(&WOOD, 0.3, 0.06, 240.0, 200.0, 0.4)]),
    // 벽 모서리를 돌아 나온 바람.
    (0.34, &[Note::new(&WIND, 0.0, 0.5, 320.0, 760.0, 0.8), Note::new(&MOAN, 0.1, 0.6, 410.0, 300.0, 0.35)]),
    QUIET,
];

/// `Event::Cue(12 + n)`이 난 자리의 그림. 널은 틈으로 먼지를 뱉고 바깥 가장자리로 부스러기를 흘린다. 줄은 튕겨 떨고, 바람은 골짜기의 잎을 벽에서 허공 쪽으로 쓸고 간다.
pub fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    let part = age / 56.0;
    if part >= 1.0 {
        return;
    }
    let away = (at - AXIS[CRANE]).with_y(0.0).normalize();
    // 오르는 쪽의 반대다.
    let along = away.cross(Vec3::Y);
    let pick = |n: u32| random(seed.wrapping_add(n));
    match n + 12 {
        BOARD => {
            for k in 0..8 {
                let off = along * (2.4 * pick(k) - 1.2) + away * (3.2 * pick(k + 20) - 1.6);
                fx::puff(out, at + off + Vec3::Y * (0.10 + (0.5 + 0.5 * pick(k + 40)) * part), 0.55, Vec3::new(0.60, 0.52, 0.41), (seed + k, part));
            }
            for k in 0..10 {
                let fall = (part * 1.3 - 0.3 * pick(k + 60)).clamp(0.0, 1.0);
                let spot = at + along * (2.6 * pick(k + 80) - 1.3) + away * (HALF + 0.15 + 0.5 * fall) - Vec3::Y * (0.05 + 5.0 * fall * fall);
                let turn = Quat::from_rotation_y(pick(k) * TAU) * Quat::from_rotation_z(fall * 9.0);
                out.push(instance(Box, spot, turn, Vec3::new(0.05 + 0.10 * pick(k + 90), 0.015, 0.03) * (1.001 - fall), hex(0x6b5238).extend(1.0), PLAIN));
            }
        }
        LASH => {
            // 이은 단의 끝을 가로지른 줄이 떨다가 도로 붙는다.
            let high = 0.20 * (-age / 13.0).exp() * (age * 1.1).cos().abs();
            let knot = |k: usize| at + along * 0.4 + away * (HALF * (k as f32 / 3.0 - 1.0)) + Vec3::Y * (0.05 + high * (k as f32 * PI / 6.0).sin());
            (0..6).for_each(|k| cord(out, CordRope, knot(k), knot(k + 1), 0.55));
            (0..5).for_each(|k| fx::puff(out, knot(k as usize + 1) + Vec3::Y * 0.5 * part, 0.35, Vec3::new(0.62, 0.54, 0.42), (seed + k, part)));
        }
        GUST => for k in 0..12 {
            let pick = |n: u32| pick(k * 13 + n);
            let (late, high) = (pick(0) * 0.35, pick(1));
            let run = ((part - late) / 0.65).clamp(0.0, 1.0);
            let spot = at + along * (5.0 * pick(2) - 4.0 + 7.0 * run) + away * (0.6 + 2.6 * run) + Vec3::Y * (0.9 + 1.7 * high + 0.5 * (run * 7.0 + high * 6.0).sin());
            let turn = Quat::from_rotation_y(pick(3) * TAU + age * 0.16) * Quat::from_rotation_x(pick(4) * TAU + age * 0.21);
            let size = (run * (1.0 - run) * 8.0).min(1.0) * (0.15 + 0.08 * pick(5));
            out.push(instance(WindLeaf, spot, turn, Vec3::splat(size.max(0.001)), hex([0x8a6a34, 0x7a6a38, 0x8a4f2c][k as usize % 3]).extend(1.0), PLAIN));
        },
        _ => {}
    }
}

/// 널을 깐 길. 부러졌던 단에는 새 널을 이었고 그 사이는 다섯 칸을 섞어 쓴다.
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
            piece(out, [SumWay0, SumWay3, SumWay1, SumWay2, SumWay0, SumWay4, SumWay2, SumWay1][(n * 3 + k * 2) % 8], from + (to - from) * (n as f32 + 0.5) / count, (to - from) / count / PIECE[0] * 1.06);
        }
        if k < TIERS.len() {
            piece(out, [SumBroken0, SumBroken1, SumBroken2][k], to + REST / 2.0, 1.06);
        }
        from = to + REST;
    }
    for side in [-HALF, HALF] {
        rope(out, &beside(&helix(), side));
    }
}
