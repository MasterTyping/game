//! 다섯째 방 "용마루 달리기"의 모습. 자리와 막는 것은 `sim::roof::ridge`가, 모형의 크기는 `assets/scans/ridge.py`가 정한다.
//!
//! 바람바퀴를 불면 거기 감긴 밧줄이 내려앉은 용마루를 건너가 짝 앞의 창살을 든다. 바퀴와 밧줄과 창살은 `Trip::lift` 하나를 함께 따른다.

use std::f32::consts::{PI, TAU};

use glam::{Quat, Vec3};
use sim::World;
use sim::garden::rail::Snag;
use sim::rpg::Element;
use sim::roof::ridge::{AXIS, COURSE, DEEP, FACE, GOODS, PORCH, YARD, spot, ways};

use super::{FLAME, along, crown, put};
use crate::models::{hex, instance, random};
use crate::render::{GLOW, Instance, PLAIN};
use crate::shapes::Shape::{self, *};
use crate::sound::{IRON, Note, WIND, WOOD};
use crate::{devices, fx, roof_air, worn};

pub const PARTS: &[(Shape, &str)] = &[
    (RidgeRun0, "RidgeRun0"),
    (RidgeRun1, "RidgeRun1"),
    (RidgeRun2, "RidgeRun2"),
    (RidgeRun3, "RidgeRun3"),
    (RidgeRun4, "RidgeRun4"),
    (RidgeRun5, "RidgeRun5"),
    (RidgeRun6, "RidgeRun6"),
    (RidgeRun7, "RidgeRun7"),
    (RidgeRun8, "RidgeRun8"),
    (RidgeRun9, "RidgeRun9"),
    (RidgeRun10, "RidgeRun10"),
    (RidgeRun11, "RidgeRun11"),
    (RidgeHeapA, "RidgeHeapA"),
    (RidgeHeapB, "RidgeHeapB"),
    (RidgeBeam, "RidgeBeam"),
    (RidgeGantry, "RidgeGantry"),
    (RidgeLeaf, "RidgeLeaf"),
    (RidgeStand, "RidgeStand"),
    (RidgeYard, "RidgeYard"),
    (RidgePorch, "RidgePorch"),
    (RidgeKeep, "RidgeKeep"),
    (RidgePile, "RidgePile"),
    (RidgeSled, "RidgeSled"),
    (RidgeEave, "RidgeEave"),
    (RidgeKerb, "RidgeKerb"),
    (RidgeFlue, "RidgeFlue"),
    (RidgePier, "RidgePier"),
    (RidgeStair, "RidgeStair"),
    (RidgeFloor, "RidgeFloor"),
    (RidgeTable, "RidgeTable"),
    (RidgeShaft, "RidgeShaft"),
    (RidgeLit, "RidgeLit"),
    (RidgeTube, "RidgeTube"),
];
const RUNS: [Shape; 12] = [RidgeRun0, RidgeRun1, RidgeRun2, RidgeRun3, RidgeRun4, RidgeRun5, RidgeRun6, RidgeRun7, RidgeRun8, RidgeRun9, RidgeRun10, RidgeRun11];
const _: () = assert!(RidgeTube as usize - RidgeRun0 as usize + 1 == PARTS.len());

/// 레일의 가운데에서 바람바퀴의 굴대까지: 옆과 위.
const HUB: [f32; 2] = [3.95, 2.0];
/// 창살이 다 들린 높이와, 창살을 매단 들보의 높이.
const RAISED: f32 = 2.75;
const HEAD: f32 = 5.4;

/// 켜진 등의 발. 탑의 문 양옆과 들머리의 문루 안쪽이다.
fn lamps() -> [Vec3; 4] {
    let right = ways()[1];
    [spot(PORCH[1] + 1.2, 0.0, PORCH[3]) - right * 2.6, spot(PORCH[1] + 1.2, 0.0, PORCH[3]) + right * 2.6, spot(YARD[0] - 1.0, 0.0, YARD[3]) - right * 3.3, spot(YARD[0] - 1.0, 0.0, YARD[3]) + right * 3.3]
}

/// 모형의 +x가 들머리의 바깥을 보게 돌린다.
fn outward() -> Quat {
    Quat::from_rotation_y(FACE.to_radians())
}

/// 모형의 +x가 길의 앞을, +z가 오른쪽을 보게 돌린다.
fn ahead(far: f32) -> Quat {
    along(COURSE.way(far))
}

pub fn decor(out: &mut Vec<Instance>) {
    road(out);
    crown::on_keep(out);
}

/// 탑의 꼭대기를 뺀 방의 것. 꼭대기의 무대에서 내려다볼 때도 그린다.
pub fn road(out: &mut Vec<Instance>) {
    let long = COURSE.length();
    for (n, shape) in RUNS.into_iter().enumerate() {
        put(out, shape, COURSE.at(long * (n as f32 + 0.5) / RUNS.len() as f32, 0.0), Quat::IDENTITY, Vec3::ONE);
    }
    put(out, RidgeYard, spot(YARD[0], 0.0, YARD[3]), outward(), Vec3::ONE);
    put(out, RidgePorch, spot(PORCH[0], 0.0, PORCH[3]), outward(), Vec3::ONE);
    put(out, RidgeKeep, AXIS + Vec3::Y * PORCH[3], outward(), Vec3::ONE);
    // 문 안의 층계는 위에서 쏟아지는 등불 빛에 잠겨 있다.
    out.push(instance(RidgeLit, AXIS + Vec3::Y * PORCH[3], outward(), Vec3::ONE, (hex(0xffb260) * 3.2).extend(1.0), PLAIN));
    put(out, FlyGate, spot(YARD[0], 0.0, YARD[3]), outward(), Vec3::ONE);
    for (n, (far, lanes, snag)) in COURSE.snags.iter().enumerate() {
        match snag {
            Snag::Beam => put(out, RidgeBeam, COURSE.at(*far, 0.0), ahead(*far) * Quat::from_rotation_y(if n % 2 == 0 { PI } else { 0.0 }), Vec3::ONE),
            Snag::Grille => put(out, RidgeGantry, COURSE.at(*far, 0.0), ahead(*far), Vec3::ONE),
            Snag::Thorn => for lane in (0..3).filter(|l| lanes[*l]) {
                let k = n + lane;
                put(out, [RidgeHeapA, RidgeHeapB][k % 2], COURSE.at(*far, lane as f32 - 1.0), ahead(*far) * Quat::from_rotation_y(if k % 4 < 2 { 0.0 } else { PI }), Vec3::ONE);
            },
            Snag::Gap(_) => {}
        }
    }
    for far in COURSE.bells {
        for side in [-1.0, 1.0] {
            put(out, RidgeStand, hub(far, side), ahead(far), Vec3::ONE);
        }
    }
    for (shape, [r, right]) in [RidgeSled, RidgePile].into_iter().zip(GOODS) {
        put(out, shape, spot(r, 0.0, YARD[3]) + ways()[1] * right, outward() * Quat::from_rotation_y(PI), Vec3::ONE);
    }
    for at in lamps() {
        put(out, VilLamp, at, Quat::from_rotation_y(at.x), Vec3::ONE);
        out.push(instance(VilLampGlass, at, Quat::from_rotation_y(at.x), Vec3::ONE, (hex(0xffb060) * 1.8).extend(1.0), GLOW));
    }
}

/// 바람바퀴의 굴대. 왼쪽이 -1이다.
fn hub(far: f32, side: f32) -> Vec3 {
    COURSE.at(far, 0.0) + COURSE.right(far) * side * HUB[0] + Vec3::Y * HUB[1]
}

/// 회랑이 감고 도는 골짜기: 버려진 집들과 숲, 먼 산과 구름 위의 성.
pub fn surround(out: &mut Vec<Instance>) {
    let low = |r: f32, a: f32| spot(r, a, DEEP);
    put(out, VilYard, AXIS + Vec3::Y * DEEP, Quat::IDENTITY, Vec3::new(4.6, 1.0, 4.6));
    for ridge in super::RIDGES {
        put(out, ridge, AXIS + Vec3::Y * (DEEP - 4.0), Quat::from_rotation_y(2.1), Vec3::new(125.0, 52.0, 125.0));
    }
    // 회랑과 탑이 선 자리를 비켜 심는다.
    let road: Vec<Vec3> = (0..(COURSE.length() / 4.0) as u32).map(|n| COURSE.at(n as f32 * 4.0, 0.0).with_y(0.0)).collect();
    let clear = |at: Vec3, room: f32| road.iter().all(|p| p.distance(at.with_y(0.0)) > 7.5 + room) && at.with_y(0.0).distance(AXIS.with_y(0.0)) > 13.0 + room;
    for (n, (shape, r, a)) in [(VilHouse, 30.0, 70.0), (VilBarn, 38.0, 112.0), (VilCottage, 27.0, 150.0), (VilStable, 40.0, 176.0), (VilChurch, 32.0, 214.0), (VilCottage, 40.0, 250.0), (VilHouse, 28.0, 286.0), (VilBarn, 100.0, 60.0), (VilCottage, 98.0, 140.0), (VilHouse, 96.0, 200.0), (VilCottage, 92.0, 268.0)].into_iter().enumerate() {
        put(out, shape, low(r, a), Quat::from_rotation_y(n as f32 * 2.4), Vec3::ONE);
    }
    for n in 0..260u32 {
        let luck = |k: u32| random(n * 17 + k + 12100);
        let (shape, size) = [(VilTree, 1.3), (VilDeadTree, 1.4), (VilTreeB, 1.4), (VilBoulder, 2.2), (VilTree, 1.0)][n as usize % 5];
        let at = low(16.0 + 112.0 * luck(0).sqrt(), 360.0 * luck(1));
        if clear(at, 2.5) {
            put(out, shape, at, Quat::from_rotation_y(luck(2) * TAU), Vec3::splat(size * (0.8 + 0.5 * luck(3))));
        }
    }
    for n in 0..16u32 {
        let luck = |k: u32| random(n * 23 + k + 12900);
        let at = low(94.0 + 34.0 * luck(0), n as f32 * 22.5 + 10.0 * luck(1)) - Vec3::Y * 2.0;
        if clear(at, 9.0) {
            put(out, [VilCrag0, VilCrag1, VilCrag2][n as usize % 3], at, Quat::from_rotation_y(luck(2) * TAU), Vec3::new(2.0, 1.6 + 1.2 * luck(3), 2.0));
        }
    }
    let at = spot(176.0, 262.0, 12.0);
    let turn = Quat::from_rotation_y((AXIS.x - at.x).atan2(AXIS.z - at.z));
    put(out, VilCastleCrag, at, turn, Vec3::new(2.0, 2.6, 2.0));
    put(out, VilCastle, at, turn, Vec3::splat(2.0));
    out.push(instance(VilCastleLights, at, turn, Vec3::splat(2.0), (hex(0xffb060) * 1.4).extend(1.0), GLOW));
}

/// 처진 밧줄.
fn slack(out: &mut Vec<Instance>, from: Vec3, to: Vec3, deep: f32) {
    let on = |k: u32| { let s = k as f32 / 12.0; from.lerp(to, s) - Vec3::Y * deep * 4.0 * s * (1.0 - s) };
    (0..12).for_each(|k| devices::cord(out, CordRope, on(k), on(k + 1), 0.65));
}

/// 바람바퀴와, 짝 앞의 창살까지 건너간 밧줄.
pub fn machines(out: &mut Vec<Instance>, world: &World, time: f32) {
    let gates = COURSE.snags.iter().filter(|s| s.2 == Snag::Grille).map(|s| s.0);
    for (n, (far, gate)) in COURSE.bells.into_iter().zip(gates).enumerate() {
        let (turn, front) = (ahead(gate), COURSE.way(gate));
        for (own, side) in [-1.0, 1.0].into_iter().enumerate() {
            // 제 바퀴는 건너편의 창살을 든다.
            let lift = world.trip().map_or(0.0, |t| t.lift[n][1 - own]);
            let (at, way) = (hub(far, side), ahead(far));
            put(out, GutWheel, at, way * Quat::from_rotation_y(PI / 2.0) * Quat::from_rotation_z(lift * 3.0 * TAU + 0.08 * (time * 0.9 + side).sin()), Vec3::ONE);
            let other = COURSE.at(gate, -side);
            let leaf = other + Vec3::Y * RAISED * lift;
            put(out, RidgeLeaf, leaf, turn, Vec3::ONE);
            let beam = other + Vec3::Y * HEAD - front * 0.24;
            let arm = at + way * Vec3::new(0.62, 1.42, 0.0);
            devices::cord(out, CordRope, at + way * Vec3::new(0.16, 0.2, 0.0), arm, 1.0);
            slack(out, arm, beam, 1.0 - 0.8 * lift);
            devices::cord(out, CordRope, beam, leaf + Vec3::Y * 2.3, 1.0);
        }
    }
}

/// 불빛과 불티와 골짜기의 공기.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let flames = lamps().map(|at| at + FLAME);
    for (n, at) in flames.iter().enumerate() {
        worn::fire(out, *at - Vec3::Y * 0.05, 0.22, 1.0, time, n as u32 * 7);
    }
    // 탑의 문과 그 위의 창. 처음 선 자리에서도, 달리는 내내도 갈 곳을 알린다.
    let glow = hex(0xffa850);
    let pane = |out: &mut Vec<Instance>, r: f32, y: f32, high: f32, wide: f32| {
        let at = spot(r, 0.0, PORCH[3] + y);
        out.push(instance(Box, at, outward(), Vec3::new(0.05, high, wide), (glow * 1.1).extend(1.0), GLOW));
        for z in [-wide / 6.0, wide / 6.0] {
            out.push(instance(Box, at + outward() * Vec3::new(0.05, 0.0, z), outward(), Vec3::new(0.06, high, 0.07), hex(0x1c1a18).extend(1.0), PLAIN));
        }
    };
    pane(out, PORCH[1] - 0.35, 7.7, 2.7, 1.8);
    pane(out, PORCH[1] - 0.35, 14.7, 2.7, 1.8);
    for (y, size, power) in [(2.0, 4.5, 0.5), (2.4, 9.0, 0.28), (7.6, 5.0, 0.35), (14.6, 5.0, 0.35)] {
        fx::sprite(out, spot(PORCH[1] + 0.6, 0.0, PORCH[3] + y), size, (glow, power * (0.93 + 0.07 * (time * 2.3).sin())), (0, 0.0, 0.0));
    }
    crate::garden::rail::grinding(out, world, time, t);
    if let Some(trip) = world.trip() {
        // 아직 돌지 않은 바퀴의 곁을 지날 때 제 바퀴에 결이 맴돈다.
        for (n, far) in COURSE.bells.into_iter().enumerate() {
            for own in (0..2).filter(|own| !trip.open[n][1 - own] && (0.0..45.0).contains(&(far - trip.far))) {
                let at = hub(far, own as f32 * 2.0 - 1.0);
                fx::swirl(out, at, ahead(far) * Quat::from_rotation_z(PI / 2.0), 1.15 + 0.1 * (time * 5.0).sin(), 0.7, 0.55);
                fx::sprite(out, at, 3.2, (hex(0xbfe8ee), 0.35 + 0.12 * (time * 5.0).sin()), (0, 0.0, 0.0));
            }
        }
    }
    roof_air::air(out, world, time, t, &[], &flames);
}

/// 7은 바람이 바퀴를 돌리는 것, 9는 뜰에 내려서는 것이고 나머지는 정원의 활주로와 같다.
pub fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    let p = age / 40.0;
    if p >= 1.0 {
        return;
    }
    if n == 9 {
        // 뜰의 돌바닥에 내려서며 이는 먼지.
        return (0..14).for_each(|k| fx::puff(out, at + Quat::from_rotation_y(k as f32 * TAU / 14.0) * Vec3::X * (0.5 + 2.4 * random(seed + k)) * p.sqrt() - Vec3::Y * 0.7, 0.7, hex(0x4a4843), (seed.wrapping_add(k), p)));
    }
    if n != 7 {
        return crate::garden::rail::cue(out, at, n, p, seed);
    }
    // 탄 사람의 손을 떠난 바람이 가까운 바퀴에 가 닿은 뒤 바퀴를 감는다.
    let hubs = COURSE.bells.into_iter().flat_map(|far| [hub(far, -1.0), hub(far, 1.0)]);
    let Some(goal) = hubs.min_by(|a, b| a.distance(at).total_cmp(&b.distance(at))) else { return };
    let (fly, tint) = ((p / 0.2).min(1.0), hex(0xd6eef0));
    if fly < 1.0 {
        return fx::missile(out, fx::Style::Of(Element::Wind), at.lerp(goal, fly), goal - at, 0.8, (seed, 0.0));
    }
    let left = (1.0 - p) / 0.8;
    for k in 0..18 {
        let turn = Quat::from_rotation_y(k as f32 * TAU / 18.0 + p * 5.0);
        fx::trail(out, goal + turn * Vec3::X * (0.6 + 1.9 * p.sqrt()) + Vec3::Y * (random(seed + k * 7) - 0.5) * 1.6, turn * Vec3::Z, (0.13, 1.7 * left), (tint, 0.8 * left), k * 11);
    }
    fx::sprite(out, goal, 4.0, (tint, 0.7 * left * left), (0, 0.0, 0.0));
}

/// 바람이 덮치고, 바퀴가 돌며, 밧줄이 창살을 끌어 올린다.
pub const WHIRL: (f32, &[Note]) = (0.6, &[Note::new(&WIND, 0.0, 0.5, 500.0, 1700.0, 1.3), Note::new(&WOOD, 0.08, 0.07, 260.0, 200.0, 0.6), Note::new(&WOOD, 0.20, 0.07, 280.0, 210.0, 0.6), Note::new(&WOOD, 0.32, 0.07, 300.0, 220.0, 0.6), Note::new(&IRON, 0.42, 0.22, 330.0, 300.0, 0.6)]);
