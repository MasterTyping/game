//! 방 0 "긴 밥상"의 모습. 자리와 규칙은 `sim::steeple::board`, 모형은 `assets/scans/ste_board.py`가 정한다.
//!
//! 널마다 맞줄 하나가 걸려 있다. 한쪽 끝은 짝의 널에, 다른 끝은 내 상 곁의 모래 자루에 매였고, 두 상 사이의 들보에 달린 도르래 둘을 넘는다.
//! 걷지 않은 상판은 조금 떠 있다가 밟히면 내려앉고, 자루를 붙들던 짧은 줄을 놓는다. 그러면 1P의 자루는 떨어지며 늘어진 짝의 널을 당겨 올리고, 2P의 자루는 세워 둔 널이 누우며 따라 오른다. 널을 걸쇠가 물면 맞줄이 풀려 자루 쪽으로 쏟아진다.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use glam::{Quat, Vec3};
use sim::World;
use sim::castle::Floor;
use sim::level::{Level, Look, Switch};
use sim::steeple::board::{BOWLS, CELL, DEEP, DOOR, GULF, GULFS, HALF, HUBS, LAMP, LONG, OVEN, QUAY, RAFT, SERVE, SIDE, THICK, WALL, WIDE, arms, at};
use sim::steeple::{BOARD, SPANS};
use sim::throne::steps::{Lane, PART};

use super::{PLANK, Sound, TIER, knock};
use crate::devices::cord;
use crate::fx;
use crate::glass::{beam, facing};
use crate::hall::{Lamp, Mood};
use crate::models::{hex, instance, random};
use crate::render::{Instance, PLAIN};
use crate::roof::put;
use crate::shapes::Shape::{self, *};
use crate::sound::{HISS, IRON, Note, TAIKO, TOLL, WOOD};
use crate::worn;

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[
    (SteTopA0, "SteTopA0"),
    (SteTopA1, "SteTopA1"),
    (SteTopA2, "SteTopA2"),
    (SteTopB0, "SteTopB0"),
    (SteTopB1, "SteTopB1"),
    (SteTopB2, "SteTopB2"),
    (SteLeg, "SteLeg"),
    (SteLatch, "SteLatch"),
    (SteSack, "SteSack"),
    (SteCrumbs0, "SteCrumbs0"),
    (SteCrumbs1, "SteCrumbs1"),
    (SteCrumbs2, "SteCrumbs2"),
    (SteServe, "SteServe"),
    (SteOven, "SteOven"),
    (SteOvenDead, "SteOvenDead"),
    (SteTruss, "SteTruss"),
    (SteRoof0, "SteRoof0"),
    (SteRoof1, "SteRoof1"),
    (SteClere, "SteClere"),
    (SteGable, "SteGable"),
    (SteLedge0, "SteLedge0"),
    (SteLedge1, "SteLedge1"),
    (SteCoats, "SteCoats"),
    (StePatch0, "StePatch0"),
    (StePatch1, "StePatch1"),
    (StePatch2, "StePatch2"),
];

/// 널이 걸리는 소리는 1P의 것이 낮고 2P의 것이 높다. 그다음은 걸쇠와 도르래, 걷는 발밑에서 줄이 풀리는 소리다.
pub const SOUNDS: [Sound; 5] = [
    (0.5, &[Note::new(&TAIKO, 0.0, 0.12, 78.0, 48.0, 1.0), Note::new(&WOOD, 0.0, 0.06, 170.0, 110.0, 0.8), Note::new(&IRON, 0.07, 0.05, 410.0, 390.0, 0.25)]),
    (0.45, &[Note::new(&WOOD, 0.0, 0.07, 290.0, 190.0, 1.0), Note::new(&TAIKO, 0.0, 0.08, 120.0, 76.0, 0.6), Note::new(&IRON, 0.07, 0.05, 560.0, 530.0, 0.25)]),
    (0.5, &[Note::new(&IRON, 0.0, 0.10, 300.0, 280.0, 0.8), Note::new(&WOOD, 0.05, 0.08, 210.0, 140.0, 0.8), Note::new(&TOLL, 0.10, 0.5, 220.0, 220.0, 0.6)]),
    (0.24, &[Note::new(&WOOD, 0.0, 0.05, 150.0, 110.0, 1.0), Note::new(&HISS, 0.0, 0.09, 900.0, 600.0, 0.25)]),
    (0.22, &[Note::new(&WOOD, 0.0, 0.04, 250.0, 190.0, 1.0), Note::new(&HISS, 0.0, 0.08, 1300.0, 900.0, 0.25)]),
];

/// 도르래의 들보가 걸린 높이와, 두 상의 가운데 금에서 비킨 만큼. 자루가 상다리 사이로 내려갈 만큼 안쪽이다.
const RAIL: f32 = 9.5;
const APART: f32 = 1.15;
/// 들보에서 도르래의 바퀴 밑까지.
const WHEEL: f32 = 0.75;
/// 바닥에 닿은 자루의 매듭과, 걸쇠가 문 널에서 줄이 다 풀리는 데까지 더 걷는 거리.
const DOWN: f32 = DEEP + 1.0;
const SLACK: [f32; 2] = [4.5, 3.0];
/// 걷지 않은 상판이 떠 있는 높이.
const PROUD: f32 = 0.07;
/// 지붕틀 사이.
const BAY: f32 = 98.0 / 9.0;
/// 화덕의 아궁이 수.
const MOUTHS: usize = 9;
/// 불빛과 손때로 누레진 나무.
const WARM: Vec3 = Vec3::new(1.55, 1.28, 1.0);

fn way(side: usize, s: f32) -> Quat {
    let way = at(side, s + 0.01, 0.0) - at(side, s - 0.01, 0.0);
    Quat::from_rotation_y((-way.z).atan2(way.x))
}

/// 두 상의 가운데 금에서 왼손으로 `off`만큼 비킨 데.
fn amid(s: f32, off: f32, y: f32) -> Vec3 {
    at(0, s, off - SIDE) + Vec3::Y * y
}

/// 쇠줄. 처마의 그을음과 녹을 입었다.
fn chain(out: &mut Vec<Instance>, from: Vec3, to: Vec3) {
    let first = out.len();
    cord(out, CordChain, from, to, 1.2);
    for link in &mut out[first..] {
        link.color = hex(0x8a6038).extend(1.0).to_array().into();
    }
}

/// `side`의 상의 `s`에 놓인 상판이 걸음에 눌려 내려앉은 만큼(0~1).
fn trod(lanes: &[&Lane], side: usize, s: f32) -> f32 {
    let start = |l: &Lane| l.rank.map_or(GULFS[l.owner], |n| n as f32 * CELL);
    lanes.iter().find(|l| l.owner == side && (start(l)..start(l) + l.long).contains(&s)).map_or(1.0, |l| smooth(-1.0, -0.2, l.lit - (s - start(l))))
}

/// 두 그릇을 비운 뒤 볕뉘의 등이 지붕 밑의 도르래까지 감겨 오른 높이.
pub fn wound(world: &World, room: usize) -> f32 {
    let eaten = world.level.floor.as_ref().map_or(0, |f| f.steeple.board.eaten);
    if room == BOARD { 11.0 * smooth(10.0, 230.0, eaten as f32) } else { 0.0 }
}

fn tinted(out: &mut Vec<Instance>, shape: Shape, at: Vec3, rot: Quat, color: Vec3) {
    out.push(instance(shape, at, rot, Vec3::ONE, color.extend(1.0), PLAIN));
}

/// `side`의 상에서 `s`에 놓이는 상판 한 장. `top`은 지금 윗면의 가운데다. 굽이의 바깥으로 도는 상과 안쪽으로 도는 상의 모형이 다르다.
fn leaf(out: &mut Vec<Instance>, side: usize, s: f32, top: Vec3, rot: Quat) {
    let first = s <= LONG / 2.0;
    let n = (s / PART) as u32 + side as u32 * 100;
    let luck = |k: u32| random(n * 13 + k + 41300);
    let shape = match (first == (side == 0), n * 7 % 3) {
        (true, 0) => SteTopA0,
        (true, 1) => SteTopA1,
        (true, _) => SteTopA2,
        (false, 0) => SteTopB0,
        (false, 1) => SteTopB1,
        (false, _) => SteTopB2,
    };
    let rot = if first { rot * Quat::from_rotation_y(PI) } else { rot };
    tinted(out, shape, top, rot, WARM * (0.86 + 0.28 * luck(0)));
}

/// 상의 가장자리에 남은 살림. 걷는 데는 비운다.
fn crumbs(out: &mut Vec<Instance>, side: usize, s: f32, top: Vec3, rot: Quat) {
    let n = (s / PART) as u32 + side as u32 * 100;
    let luck = |k: u32| random(n * 17 + k + 42700);
    if luck(0) < 0.62 {
        let edge = if luck(1) < 0.5 { 1.0 } else { -1.0 };
        put(out, [SteCrumbs0, SteCrumbs1, SteCrumbs2][(luck(2) * 3.0) as usize % 3], top + rot * Vec3::new(0.5 * (luck(3) - 0.5), 0.01, edge * 2.12), rot * Quat::from_rotation_y(if edge > 0.0 { 0.0 } else { PI } + 0.5 * (luck(4) - 0.5)), Vec3::ONE);
    }
}

/// 처음부터 성한 상판이 놓인 거리.
fn whole() -> impl Iterator<Item = (usize, f32)> {
    [(0, 0.0, CELL), (1, 0.0, CELL), (0, GULFS[0], GULFS[0] + GULF), (1, GULFS[1], LONG)].into_iter().flat_map(|(side, from, to)| (0..((to - from) / PART) as usize).map(move |n| (side, from + (n as f32 + 0.5) * PART)))
}

/// 둑에 남은 옛 마루. 널마다 빛깔과 길이가 다르고 이음이 어긋난다.
fn boards(out: &mut Vec<Instance>, top: Vec3, rot: Quat, [long, wide]: [f32; 2], seed: u32) {
    let rows = (wide / 0.46).round();
    for row in 0..rows as u32 {
        let luck = |k: u32| random(seed + row * 71 + k);
        let z = wide * ((row as f32 + 0.5) / rows - 0.5);
        let (mut from, mut k) = (-long / 2.0 - 2.4 * luck(0), 1);
        while from < long / 2.0 {
            let to = from + 2.6 + 1.4 * luck(k);
            let (a, b) = (from.max(-long / 2.0), to.min(long / 2.0));
            if b - a > 0.05 {
                let tone = WARM * (0.62 + 0.52 * luck(k + 1)) * Vec3::new(1.0, 0.94 + 0.06 * luck(k + 2), 0.84 + 0.16 * luck(k + 2));
                let at = top + rot * Vec3::new((a + b) / 2.0, -0.02 * luck(k + 3) - 0.004, z);
                let size = Vec3::new((b - a) / PLANK[0], 1.0, wide / rows / PLANK[1] * 0.975);
                out.push(instance(SteBoard, at, rot * Quat::from_rotation_y(if luck(k + 4) < 0.5 { 0.0 } else { PI }), size, tone.extend(1.0), PLAIN));
            }
            (from, k) = (to, k + 5);
        }
    }
}

/// 움직이지 않는 것.
pub fn decor(out: &mut Vec<Instance>, _level: &Level) {
    let v = Vec3::new;
    let [west, east] = SPANS[BOARD];
    hall(out, west, east);
    // 두 둑: 상의 머리에 맞춰 비스듬히 끝난다.
    let lean = v(HALF.cos(), 0.0, -HALF.sin());
    for turned in [false, true] {
        let flip = |p: Vec3| if turned { v(DOOR[0].x + DOOR[1].x - p.x, p.y, -p.z) } else { p };
        boards(out, flip(v(4.0, 0.0, 0.0)) - Vec3::Y * 0.012, Quat::IDENTITY, [8.0, 18.0], 43000 + turned as u32 * 900);
        let (middle, rot) = (flip(v(QUAY, 0.0, 0.0) - lean * 7.0), Quat::from_rotation_y(HALF));
        boards(out, middle, rot, [14.0, 16.0], 45000 + turned as u32 * 900);
        // 둑의 가장자리를 받친 도리와 기둥.
        let edge = |x: f32, z: f32| middle + rot * v(if turned { -x } else { x }, -0.28, z);
        beam(out, edge(6.85, -8.0), edge(6.85, 8.0), 1.3);
        for z in [-7.6, -2.6, 2.6, 7.6] {
            beam(out, edge(6.8, z).with_y(DEEP), edge(6.8, z), 1.3);
            beam(out, edge(3.0, z), edge(7.1, z), 1.0);
        }
        // 떠난 일꾼들의 겉옷이 문 곁의 못에 그대로 걸렸다.
        for z in [-6.6, 6.6] {
            put(out, SteCoats, v(if turned { east - 0.42 } else { west + 0.42 }, 2.5, z), facing(if turned { Vec3::NEG_X } else { Vec3::X }), Vec3::ONE);
        }
        for (shape, at, turn) in [(VilBarrel, v(1.5, 0.0, -8.0), 0.4), (VilBarrel, v(2.5, 0.0, -8.3), 2.0), (VilBench, v(1.5, 0.0, 7.0), FRAC_PI_2)] {
            put(out, shape, flip(at), Quat::from_rotation_y(turn), Vec3::splat(1.25));
        }
    }
    for (side, s) in whole() {
        crumbs(out, side, s, at(side, s, 0.0), way(side, s));
    }
    // 상다리와 도리. 널이 아직 없는 데에도 서 있어 길이 어디로 갈지 보인다.
    for (side, k) in (0..2).flat_map(|side| (0..=20).map(move |k| (side, k))) {
        let s = k as f32 * LONG / 20.0;
        for hand in [1.0, -1.0] {
            let turn = way(side, s) * Quat::from_rotation_y(if hand > 0.0 { PI } else { 0.0 });
            tinted(out, SteLeg, at(side, s, hand * WIDE / 2.0), turn, WARM);
            if k < 20 {
                let p = |s: f32| at(side, s, hand * (WIDE / 2.0 + 0.27)) - Vec3::Y * 0.50;
                beam(out, p(s), p(s + LONG / 20.0), 0.85);
            }
        }
        // 1P의 상은 널이 위에서 누우니 가로장이 받친다. 2P의 상은 널이 밑에서 올라와 비워 둔다.
        if side == 0 {
            beam(out, at(0, s, -WIDE / 2.0 - 0.2) - Vec3::Y * 0.45, at(0, s, WIDE / 2.0 + 0.2) - Vec3::Y * 0.45, 0.7);
        }
    }
    // 맞줄의 들보 둘. 지붕틀에 쇠줄로 매달려 상의 굽이를 따라간다.
    for hand in [-1.0, 1.0] {
        for k in 0..30 {
            let p = |k: usize| amid(k as f32 * LONG / 30.0, hand * APART, RAIL + 0.1);
            beam(out, p(k), p(k + 1), 0.75);
        }
    }
    for k in 0..=20 {
        let s = k as f32 * LONG / 20.0;
        beam(out, amid(s, -APART - 0.5, RAIL + 0.32), amid(s, APART + 0.5, RAIL + 0.32), 0.6);
        chain(out, amid(s, 0.0, RAIL + 0.4), amid(s, 0.0, 13.0));
    }
    // 골에서는 판의 바깥 귀까지 줄에 매야 해서 들보가 하나 더 있다.
    for (owner, from) in GULFS.into_iter().enumerate() {
        let side = 1 - owner;
        let out_ = [1.0, -1.0][side] * (WIDE / 2.0 - 0.1);
        for k in 0..6 {
            let p = |k: usize| at(side, from + 2.0 * k as f32, out_) + Vec3::Y * (RAIL + 0.1);
            beam(out, p(k), p(k + 1), 0.75);
        }
        for s in [0.4, 6.0, 11.6] {
            chain(out, at(side, from + s, out_) + Vec3::Y * RAIL, at(side, from + s, out_) + Vec3::Y * 13.4);
        }
    }
    // 등마다 상다리에서 팔 하나와 버팀목이 나와 받친다.
    for (n, foot) in arms().enumerate() {
        let (side, s) = (n / 7, 4.0 + 12.0 * (n % 7) as f32);
        let leg = at(side, s, [1.0, -1.0][side] * (WIDE / 2.0 + 0.2));
        let out_ = (foot - leg).normalize();
        beam(out, leg - Vec3::Y * 0.12 - out_ * 0.1, foot - Vec3::Y * 0.12 + out_ * 0.3, 0.75);
        beam(out, leg - Vec3::Y * 1.05, foot - Vec3::Y * 0.2, 0.55);
    }
    // 볕뉘의 등을 단 줄은 마룻대 밑의 도르래에 걸려 있다.
    cord(out, CordRope, LAMP.with_y(11.0), LAMP.with_y(19.0), 1.0);
    put(out, SteSheave, LAMP.with_y(19.7), Quat::IDENTITY, Vec3::splat(1.4));
    put(out, SteServe, SERVE, Quat::from_rotation_y(FRAC_PI_2), Vec3::ONE);
}

/// 벽 한 줄(두 단). 밑은 국과 사람의 김에 절어 누렇고, 칸마다 바랜 정도가 다르다.
fn row(out: &mut Vec<Instance>, ends: [Vec3; 2], ahead: Vec3, tiers: usize) {
    let first = out.len();
    super::row(out, ends, ahead, tiers);
    for wall in &mut out[first..] {
        let at = wall.model.w_axis;
        let luck = |k: u32| random((at.x * 3.0 + at.y * 7.0 + at.z * 11.0).abs() as u32 + k);
        // 화덕 곁일수록 그을었다.
        let soot = 1.0 - 0.38 * smooth(20.0, 9.0, HUBS[1].distance(at.truncate().with_y(0.0)));
        let tone = Vec3::new(1.34, 1.12, 0.86).lerp(Vec3::new(1.10, 1.06, 0.96), luck(1)) * (0.84 + 0.30 * luck(2)) * soot;
        wall.color = tone.extend(1.0).to_array().into();
    }
    // 회칠이 크게 떨어진 칸은 본이 하나라 구멍의 꼴이 같다. 넷에 셋은 사람들이 저마다 다르게 막거나 가렸다.
    let torn: Vec<Vec3> = out[first..].iter().filter(|i| i.shape == SteWall1 as u32).map(|i| i.model.w_axis.truncate()).collect();
    for (k, at) in torn.into_iter().enumerate() {
        let n = k + if ahead.z < 0.0 { 2 } else { 0 };
        let luck = |k: u32| random(n as u32 * 7 + k + 49300);
        // 마루 밑에는 널을 수 없다.
        if let Some(shape) = [Some(StePatch0), None, Some(StePatch1), Some(StePatch2).filter(|_| at.y == 0.0)][n % 4] {
            let middle = at + facing(ahead) * Vec3::new(-0.5 + 0.6 * (luck(0) - 0.5), 6.6 + 0.4 * (luck(1) - 0.5), 0.0);
            put(out, shape, middle, facing(ahead), Vec3::new(0.95 + 0.2 * luck(2), 1.0, 1.0));
        }
    }
}

/// 밥집의 껍데기: 벽과 처마 밑의 긴 창, 지붕, 두 화덕, 벽가에 남은 마루, 6 m 밑의 흙바닥.
fn hall(out: &mut Vec<Instance>, west: f32, east: f32) {
    let v = Vec3::new;
    let low = -TIER;
    for (from, to, ahead) in [(v(west, low, -WALL), v(east, low, -WALL), Vec3::Z), (v(west, low, WALL), v(east, low, WALL), Vec3::NEG_Z)] {
        row(out, [from, to], ahead, 2);
    }
    put(out, VilYard, v((west + east) / 2.0, DEEP - 0.1, 0.0), Quat::IDENTITY, v(1.3, 0.3, 1.3));
    for n in 0..9usize {
        let x = west + BAY * (n as f32 + 0.5);
        put(out, SteTruss, v(x, 0.0, 0.0), if n % 2 == 0 { Quat::IDENTITY } else { Quat::from_rotation_y(PI) }, Vec3::ONE);
        for (south, ahead) in [(true, Vec3::NEG_Z), (false, Vec3::Z)] {
            let z = if south { WALL } else { -WALL };
            put(out, SteClere, v(x, 0.0, z), facing(ahead), Vec3::ONE);
            // 첫 굴뚝이 무너지며 그 위의 지붕도 뚫었다.
            let holed = south && n == 2 || !south && matches!(n, 1 | 4 | 7);
            put(out, if holed { SteRoof1 } else { SteRoof0 }, v(x, 0.0, 0.0), if south { Quat::IDENTITY } else { Quat::from_rotation_y(PI) }, Vec3::ONE);
            // 화덕이 선 데에는 마루가 남지 않았다.
            if if south { !matches!(n, 2 | 3) } else { !matches!(n, 5 | 6) } {
                let stacked = (n + usize::from(south)) % 3 == 1;
                put(out, if stacked { SteLedge1 } else { SteLedge0 }, v(x, 0.0, z), facing(ahead), Vec3::ONE);
                if !stacked {
                    let luck = |k: u32| random(n as u32 * 31 + k + 47100 + u32::from(south) * 500);
                    let on = |x_: f32, z_: f32| v(x, -1.0, z) + facing(ahead) * v(x_, 0.0, z_);
                    put(out, VilBench, on(-2.6, 1.5), Quat::from_rotation_y(0.3 * (luck(0) - 0.5)), Vec3::splat(1.3));
                    put(out, [VilBarrel, VilWoodpile, VilPot][(n + usize::from(south)) % 3], on(2.2 + luck(1), 1.3), Quat::from_rotation_y(TAU * luck(2)), Vec3::splat(1.15));
                }
            }
        }
    }
    put(out, SteOvenDead, HUBS[0], Quat::from_rotation_y(0.35), Vec3::ONE);
    put(out, SteOven, HUBS[1], Quat::IDENTITY, Vec3::ONE);
    // 선반에 얹힌 솥과, 무너진 굴뚝의 돌 더미.
    for (n, a) in [70.0f32, 98.0, 128.0].into_iter().enumerate() {
        let (sin, cos) = a.to_radians().sin_cos();
        put(out, VilPot, HUBS[1] + v(cos, 0.0, sin) * (OVEN + 0.45) - Vec3::Y * 0.22, Quat::from_rotation_y(n as f32 * 2.0), Vec3::splat([1.3, 1.0, 1.15][n]));
    }
    for n in 0..11u32 {
        let luck = |k: u32| random(n * 23 + k + 47900);
        let (sin, cos) = (TAU * (0.55 + 0.4 * luck(0))).sin_cos();
        put(out, if luck(1) < 0.5 { RidgeHeapA } else { RidgeHeapB }, (HUBS[0] + v(cos, 0.0, sin) * (OVEN + 1.5 + 2.0 * luck(2))).with_y(DEEP + 0.1), Quat::from_rotation_y(TAU * luck(3)), Vec3::splat(1.0 + 0.9 * luck(4)));
    }
    // 바닥에 떨어져 뒹구는 걸상과 통과 걷어 낸 널.
    for n in 0..26u32 {
        let luck = |k: u32| random(n * 29 + k + 48600);
        let p = v(west + 4.0 + 90.0 * luck(0), DEEP, 34.0 * (luck(1) - 0.5));
        if HUBS.iter().all(|h| h.with_y(DEEP).distance(p) > OVEN + 2.0) {
            let turn = Quat::from_rotation_y(TAU * luck(3));
            match n % 4 {
                0 => put(out, VilBench, p, turn * Quat::from_rotation_x(if luck(4) < 0.5 { 0.0 } else { FRAC_PI_2 }), Vec3::splat(1.3)),
                1 => put(out, VilBarrel, p, turn, Vec3::splat(1.2)),
                _ => (0..4).for_each(|k| put(out, SteBoard, p + v(0.5 * luck(5 + k), 0.12 + 0.11 * k as f32, 0.4 * luck(9 + k)), turn * Quat::from_rotation_y(luck(13 + k) - 0.5), v(1.4, 1.0, 1.0))),
            }
        }
    }
}

/// 벌이 `t`에 온 만큼(0~1). 굳은 벌은 1이다.
fn come(floor: &Floor, set: usize, t: f32) -> f32 {
    let set = &floor.sets[set];
    if set.blocks.is_empty() { 1.0 } else { set.was + (set.value - set.was) * t }
}

/// 벌의 첫 상자의 윗면과 각도.
fn pose(floor: &Floor, (set, at, turn): (usize, Vec3, Quat), t: f32) -> (Vec3, Quat) {
    floor.sets[set].blocks.first().map_or((at, turn), |&(_, middle, rot)| {
        let (at, turn) = floor.sets[set].place(t, (middle, rot));
        (at + turn * Vec3::Y * THICK / 2.0, turn)
    })
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let p = ((x - a) / (b - a)).clamp(0.0, 1.0);
    p * p * (3.0 - 2.0 * p)
}

/// 꺾인 줄. 앞에서 `gone`만큼은 이미 풀려 지나갔다.
fn line(out: &mut Vec<Instance>, path: &[Vec3], mut gone: f32) {
    for p in path.windows(2) {
        let long = p[0].distance(p[1]);
        if gone < long {
            cord(out, CordRope, p[0].lerp(p[1], gone / long), p[1], 0.34);
        }
        gone = (gone - long).max(0.0);
    }
}

/// 짝의 널을 놓는 맞줄 하나. `s`는 널이 놓이는 거리, `own`은 그것을 놓는 내 상판 곁의 자루가 달린 거리, `v`는 온 만큼, `past`는 걸쇠가 문 뒤로 주인이 더 걸은 만큼(0~1)이다.
fn tackle(out: &mut Vec<Instance>, owner: usize, [s, from]: [f32; 2], (top, rot): (Vec3, Quat), v: f32, past: f32) {
    let side = 1 - owner;
    let hand = [1.0, -1.0][side];
    // 두 상의 도르래가 엇갈려 줄이 겹치지 않는다.
    let (s, near) = (s + hand * 0.45, hand * WIDE / 2.0 * 0.97);
    let [over, own] = [(s, hand), (from, -hand)].map(|(s, h)| amid(s, h * APART, RAIL - WHEEL));
    for (p, s) in [(over, s), (own, from)] {
        put(out, SteSheave, p.with_y(RAIL), way(0, s), Vec3::splat(0.82));
    }
    let hook = top + rot * Vec3::new(hand * 0.45, 0.0, near);
    let long = hook.distance(over);
    // 줄의 길이는 늘 같아 널이 움직인 만큼 자루가 움직인다.
    let flat = (RAIL - WHEEL).hypot(0.6);
    let rest = [DOWN, DOWN + 2.9][owner];
    let sack = (rest + long - flat).max(DOWN);
    let sack = sack + (DOWN - sack) * smooth(0.0, 0.3, past);
    let low = own.with_y(sack);
    if past < 1.0 {
        let whole = long + over.distance(own) + own.distance(low);
        line(out, &[hook, over, own, low], past * whole);
    }
    // 밟기 전에는 상판의 귀에 맨 짧은 줄이 자루를 붙들고 있다. 밟히면 놓여 늘어진다.
    let edge = at(owner, from, hand * (WIDE / 2.0 + 0.02)) - Vec3::Y * 0.05;
    cord(out, CordRope, edge, (edge - Vec3::Y * 0.7).lerp(low, 1.0 - smooth(0.0, 0.15, v)), 0.34);
    let sway = if v > 0.0 && v < 1.0 { 0.05 * (v * 19.0).sin() } else { 0.0 };
    put(out, SteSack, low, Quat::from_rotation_y(s * 2.3) * Quat::from_rotation_z(sway), Vec3::ONE);
}

/// 매 프레임 그리는 장치: 짝이 놓는 널과 그 맞줄, 건네주는 판, 널이 끊긴 데를 막은 줄, 화덕의 불과 국의 김.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let floor = world.level.floor.as_ref().expect("층 안이다");
    let [west, east] = SPANS[BOARD];
    let lanes: Vec<&Lane> = floor.throne.lanes.iter().filter(|l| (west..east).contains(&l.at(0.0).0.x)).collect();
    // 주인이 지금까지 걸은 거리. 지나온 널의 줄이 이만큼 풀린다.
    let walked = [0, 1].map(|o| lanes.iter().filter(|l| l.owner == o).map(|l| l.lit).sum::<f32>());
    // 상마다, 널의 앞머리에 선 줄이 일어선 만큼.
    let mut laid = [[1.0f32; 25]; 2];
    for lane in &lanes {
        let side = 1 - lane.owner;
        for (k, &part) in lane.parts.iter().enumerate() {
            let (top, rot) = pose(floor, part, t);
            let s = match lane.rank {
                Some(n) => (n + 1) as f32 * CELL + (k as f32 + 0.5) * PART,
                None => GULFS[lane.owner] + (k as f32 + 0.5) * PART,
            };
            let v = come(floor, part.0, t);
            leaf(out, side, s, top + Vec3::Y * PROUD * v * (1.0 - trod(&lanes, side, s)), rot);
            bite(out, side, s, v);
            if let Some(n) = lane.rank {
                let j = n * 4 + k;
                laid[side][j + 1] = v;
                let own = (j - k.min(1)) as f32 * PART + if k == 0 { 0.55 } else { 1.45 };
                let past = (walked[lane.owner] - j as f32 * PART - SLACK[0]) / SLACK[1];
                tackle(out, lane.owner, [s, own], (top, rot), v, if v < 1.0 { 0.0 } else { past.clamp(0.0, 1.0) });
            }
        }
        if lane.ferry.is_some() {
            raft(out, floor, lane, world, t);
        }
    }
    for (side, s) in whole() {
        leaf(out, side, s, at(side, s, 0.0) + Vec3::Y * PROUD * (1.0 - trod(&lanes, side, s)), way(side, s));
        bite(out, side, s, 1.0);
    }
    for (side, laid) in laid.iter().enumerate() {
        for j in 0..24 {
            // 앞 널이 물리면 줄이 일어서고, 제 널이 오면 눕는다.
            barrier(out, side, CELL + j as f32 * PART, smooth(0.7, 1.0, laid[j]) * (1.0 - smooth(0.0, 0.3, laid[j + 1])));
        }
        if let Some(s) = floor.steeple.board.edge[side].filter(|s| *s > CELL * 7.0 - 0.1) {
            barrier(out, side, s, 1.0);
        }
    }
    hearth(out, time);
    ends(out, world);
    daylight(out);
    // 멀리서도 읽히게 볕뉘의 등이 먼지 낀 공기를 밝힌다.
    fx::sprite(out, LAMP + Vec3::Y * wound(world, BOARD), 17.0, (hex(super::WHITE), 0.42), (0, 0.0, 0.0));
    // 두 그릇에서 오르는 김. 비우면 그친다.
    for (n, bowl) in BOWLS.into_iter().enumerate().filter(|_| floor.steeple.board.eaten < 2) {
        for k in 0..5u32 {
            let p = (time * 0.28 + k as f32 / 5.0 + n as f32 * 0.37).fract();
            let drift = Vec3::new(0.10 * (time * 0.7 + k as f32).sin() * p, 0.05 + 1.5 * p, 0.12 * (time * 0.5 + k as f32 * 2.0).cos() * p);
            fx::sprite(out, bowl + drift, 0.30 + 0.75 * p, (hex(0xfff0d8), 0.20 * (p * 6.0).min(1.0) * (1.0 - p)), (0, 0.0, 0.0));
        }
    }
}

/// 널의 두 가장자리를 무는 걸쇠. 널이 닿을 때 일어나 밑을 받친다.
fn bite(out: &mut Vec<Instance>, side: usize, s: f32, v: f32) {
    for hand in [1.0, -1.0] {
        let turn = way(side, s) * Quat::from_rotation_y(if hand > 0.0 { PI } else { 0.0 }) * Quat::from_rotation_x(-1.35 * (1.0 - smooth(0.86, 1.0, v)));
        put(out, SteLatch, at(side, s, hand * (WIDE / 2.0 + 0.20)) - Vec3::Y * 0.30, turn, Vec3::ONE);
    }
}

/// 널이 끊긴 데를 막은 줄 두 가닥. 말뚝은 상다리의 축에 달려 `up`만큼 일어선다.
fn barrier(out: &mut Vec<Instance>, side: usize, s: f32, up: f32) {
    if up <= 0.0 {
        return;
    }
    let turn = way(side, s) * Quat::from_rotation_z(FRAC_PI_2 * (1.0 - up));
    let ends = [-1.0, 1.0].map(|by| at(side, s, by * (WIDE / 2.0 + 0.12)) - Vec3::Y * 0.12);
    ends.iter().for_each(|&p| beam(out, p, p + turn * Vec3::Y * 1.3, 0.5));
    for y in [0.68, 1.14] {
        let high = ends.map(|p| p + turn * Vec3::Y * y);
        let low = high[0].midpoint(high[1]) - Vec3::Y * 0.14;
        high.iter().for_each(|&p| cord(out, CordRope, p, low, 0.5));
    }
}

/// 네 귀를 줄에 맨 판. 위의 들보를 타는 도르래에 매달려 가고, 끄는 줄은 골의 끝을 돌아 걷는 사람 곁의 자루로 내려간다.
fn raft(out: &mut Vec<Instance>, floor: &Floor, lane: &Lane, world: &World, t: f32) {
    let Some(ferry) = &lane.ferry else { return };
    let (owner, side) = (lane.owner, 1 - lane.owner);
    let (set, from) = (&floor.sets[ferry.set], GULFS[owner]);
    let hand = [1.0, -1.0][side];
    let gone = (GULF - RAFT) * if set.blocks.is_empty() { 1.0 } else { come(floor, ferry.set, t) };
    if set.blocks.is_empty() {
        for n in [0.5, 1.5] {
            let s = from + gone + n * PART;
            leaf(out, side, s, at(side, s, 0.0), way(side, s));
        }
    }
    for (n, &(block, middle, rot)) in set.blocks.iter().filter(|b| world.level.blocks[b.0].look == Look::Stage).enumerate() {
        let b = &world.level.blocks[block];
        let (at, rot) = set.place(t, (middle, rot));
        leaf(out, side, from + (n as f32 + 0.5) * PART, at + rot * Vec3::Y * b.half.y, rot);
    }
    // 판이 맞은편에 물리면 줄은 할 일을 마친다. 앞사람이 나아가는 만큼 감겨 올라간다.
    let off = world.players.iter().flatten().map(|p| p.pos.x - at(side, from + GULF, 0.0).x).fold(f32::MIN, f32::max);
    let up = if gone > GULF - RAFT - 0.05 { smooth(1.0, 5.0, off) } else { 0.0 };
    for s in [0.15, RAFT - 0.15] {
        let s = from + gone + s;
        let (inner, outer) = (at(side, s, -hand * (WIDE / 2.0 - 0.1)), at(side, s, hand * (WIDE / 2.0 - 0.1)));
        for (foot, head) in [(inner, amid(s, hand * APART, RAIL - WHEEL)), (outer, outer.with_y(RAIL - WHEEL))] {
            cord(out, CordRope, (foot - Vec3::Y * 0.1).lerp(head, up * 0.85), head, 0.5);
            put(out, SteSheave, head.with_y(RAIL), way(side, s), Vec3::splat(0.9));
        }
        // 네 줄이 받친 가로장.
        beam(out, inner - Vec3::Y * 0.28, outer - Vec3::Y * 0.28, 0.6);
    }
    // 판의 앞은 줄이 막고, 건너편에 닿으면서 눕는다.
    barrier(out, side, from + gone + RAFT - 0.1, 1.0 - smooth(GULF - RAFT - 0.5, GULF - RAFT, gone));
    let end = from + GULF - 0.5;
    let (near, far, own) = (amid(from + gone + RAFT, hand * APART, RAIL - 0.35), amid(end, hand * APART, RAIL - 0.35), amid(end, -hand * APART, RAIL - 0.35));
    put(out, SteSheave, own.with_y(RAIL), way(0, end), Vec3::splat(0.9));
    // 자루 쪽은 두 겹으로 걸어 판이 간 만큼의 반만 내려온다.
    let low = own.with_y(DOWN + 1.5 + (GULF - RAFT - gone) * 0.5);
    line(out, &[near, far, own, low], 0.0);
    cord(out, CordRope, low, own + way(0, end) * Vec3::X * 0.3, 0.34);
    put(out, SteSack, low, Quat::from_rotation_y(1.3), Vec3::splat(1.35));
}

/// 화덕의 아궁이 `n`이 보는 쪽.
fn mouth(n: usize) -> Vec3 {
    let (sin, cos) = (TAU * (n as f32 + 0.5) / MOUTHS as f32 - PI).sin_cos();
    Vec3::new(cos, 0.0, sin)
}

/// 둘째 화덕에는 볕뉘가 국을 데운 불이 있다.
fn hearth(out: &mut Vec<Instance>, time: f32) {
    for n in 0..MOUTHS {
        let (to, seed) = (mouth(n), 40 + n as u32 * 3);
        let heart = HUBS[1] + to * (OVEN - 1.1);
        for (by, size) in [(-0.38, 0.8), (0.0, 1.15), (0.38, 0.75)] {
            worn::fire(out, heart + to.cross(Vec3::Y) * by + Vec3::Y * 0.1, size, 1.0, time, seed + (by * 5.0) as i32 as u32 % 7);
        }
        fx::sprite(out, heart + to * 0.6 + Vec3::Y * 0.6, 4.2, (hex(0xff7a2c), 0.34), (0, 0.0, 0.0));
    }
}

/// 문이 난 두 끝벽. 들어선 사람의 등 뒤에 선 눈이 벽을 넘어가 있으면 `doors`처럼 그리지 않는다. 벽의 등짝이 화면을 덮는다.
fn ends(out: &mut Vec<Instance>, world: &World) {
    let [west, east] = SPANS[BOARD];
    for (x, ahead) in [(west, Vec3::X), (east, Vec3::NEG_X)] {
        if (0..2).any(|i| world.players[i].is_some() && (world.cameras[i].pose().eye.x - x) * ahead.x < 0.4) {
            continue;
        }
        let at = |z: f32| Vec3::new(x, -TIER, z);
        let half = super::BAY / 2.0;
        row(out, [at(-WALL), at(-half)], ahead, 2);
        row(out, [at(half), at(WALL)], ahead, 2);
        // 문의 칸은 `doors`가 그린다.
        row(out, [at(-half), at(half)], ahead, 1);
        put(out, SteGable, Vec3::X * x, facing(ahead), Vec3::ONE);
    }
}

/// 북쪽의 긴 창으로 비껴 든 새벽이 국 김과 먼지에 걸린 줄기. 해는 날씨표의 것과 같은 쪽이다.
fn daylight(out: &mut Vec<Instance>) {
    let sun = Vec3::from_array(crate::weather::DAWN.sun).normalize();
    for (n, x) in [39.0, 52.5, 64.0, 78.5, 93.0f32].into_iter().enumerate() {
        let from = Vec3::new(x, 10.6, -WALL);
        let wide = [2.4, 3.2, 2.2, 3.0, 2.6][n];
        fx::beam(out, from, from - sun * 44.0, wide, fx::Style::Tint(hex(0xff9a48)), 0.03);
    }
}

/// 스위치 `s`에 딸린 이 방의 그림. 걸음이 켜는 것은 `scene`의 널이 곧 그림이다.
pub fn gear(_: &mut Vec<Instance>, _: &World, _: &Switch, _: Option<f32>, _: f32) {}

/// 이 방의 장치가 바꾸는 빛. 매 프레임 불리고, 방의 날씨에서 처음 값이 온다.
pub fn mood(_: &World, _: f32, mood: &mut Mood, glows: &mut Vec<Lamp>) {
    // 처마 밑의 긴 창과 동쪽 박공의 큰 창으로 새벽이 낮게 든다.
    mood.key *= 1.9;
    mood.low *= Vec3::new(1.25, 1.05, 0.85);
    mood.high *= Vec3::new(1.05, 1.0, 0.95);
    let fire = |at: Vec3, radius: f32, power: f32, seed: f32| Lamp { at, radius, color: hex(0xff8a3c) * power, seed };
    for (n, k) in [5, 6, 7].into_iter().enumerate() {
        glows.push(fire(HUBS[1] + mouth(k) * (OVEN + 1.6) + Vec3::Y * 1.3, 17.0, 26.0, n as f32 + 1.0));
    }
    glows.push(Lamp { at: LAMP.with_y(2.4), radius: 9.0, color: hex(0xffd9a0) * 9.0, seed: 6.0 });
}

/// 알림 0 ~ 4의 그림: 널이 제자리에 닿은 것(0, 1), 길을 다 걸은 것(2), 걷는 발밑(3, 4).
pub fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    if n <= 2 {
        knock(out, at, WIDE / 2.0 - 0.8, age, seed);
    }
}

/// 시험이 이 방의 길로 치는 모형과, 방이 제 모습으로 이미 그린 바닥이라 널을 깔지 않는 데.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[SteTopA0, SteTopA1, SteTopA2, SteTopB0, SteTopB1, SteTopB2];
#[cfg(test)]
pub fn bare(p: Vec3) -> bool {
    // 성한 상판은 밟히며 내려앉으므로 `scene`이 그린다. 아래의 시험이 본다.
    whole().any(|(side, s)| { let (far, by) = sim::steeple::board::measure(side, p); (far - s).abs() <= PART / 2.0 && by.abs() < WIDE / 2.0 })
}

/// 성한 상판은 모두 제자리에 그려지고, 걷지 않은 것만 떠 있다.
#[cfg(test)]
#[test]
fn whole_boards_are_drawn_and_rise_until_trodden() {
    let mut w = World::new(Level::of(sim::castle::Place::Steeple));
    w.join(0);
    w.step([sim::Input::IDLE; 2]);
    let mut out = vec![];
    scene(&mut out, &w, 0.0, 1.0);
    for (side, s) in whole() {
        let spot = at(side, s, 0.0);
        let up = out.iter().filter(|i| FLOORS.iter().any(|f| *f as u32 == i.shape)).map(|i| i.model.w_axis.truncate() - spot).find(|off| off.with_y(0.0).length() < 0.05 && off.y.abs() < 0.2);
        assert!(up.is_some_and(|off| (off.y - PROUD).abs() < 1e-3), "{side} {s} {up:?}");
    }
}
