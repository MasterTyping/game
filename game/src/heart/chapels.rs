//! 눈의 둘레에 매달린 여섯 예배당. 후진 하나씩을 썰어 낸 돌 테가 허공에 사슬로 걸려 있고, 문간과 비탈이 갈지자로 잇는다.
//!
//! 무엇을 할 방인지는 모습으로 갈린다. 쏟는 방은 한쪽 벽이 떨어져 나갔고, 무거운 방은 거기에 쇠띠와 추를 둘렀고, 톱니에 거는 방은 벽이 다 있고 고리와 쇠 활이 달렸다.

use glam::{Quat, Vec3};
use sim::World;
use sim::heart::eye::{self, BRIDGE, COUNT, DOORSTEP, HALF, LANDING, LID};
use sim::heart::layout::{EYE, EYES, TOP};
use sim::heart::slam::{Cradle, DEEP, Kind, TOGETHER};
use sim::level::Look;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_6, PI};

use super::stump::{EMBER, calls, candle, near, path as stone};
use crate::dressing::heart as relics;
use crate::models::{Rig, hex, instance};
use crate::render::{GLOW, Instance, PLAIN, RUNE};
use crate::shapes::Shape::{self, *};
use crate::{devices, forms::tinted, fx};

/// 앞마당의 방에 견준 크기.
const SCALE: f32 = HALF / sim::heart::slam::HALF;
/// 매단 사슬이 사라지는 높이.
const VAULT: f32 = TOP + 24.0;
const PAW: u32 = 0xffa24a;
const FEATHER: u32 = 0x7ec8ff;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// 방마다 뒷벽과 거기서 새는 빛, 등이 걸린 자리(가운데에서의 x, y). 후진, 오르간, 납골당, 약초방, 장미창, 보물 창고.
const ROOMS: [(Shape, u32, [f32; 2]); COUNT] = [
    (ChapelApse, 0xffd9a0, [2.75, 0.9]),
    (EyeOrgan, 0xffb060, [2.2, 0.6]),
    (EyeCrypt, 0x90e8c8, [2.25, 1.0]),
    (EyeHerbs, 0xb8e878, [1.9, 1.9]),
    (EyeWheel, 0xc8a0ff, [4.7, 4.2]),
    (EyeVault, 0xffc850, [3.2, 3.6]),
];

/// 문간과 비탈과 다리, 테를 매단 사슬과 쇠 활.
pub fn decor(out: &mut Vec<Instance>) {
    let still = Quat::IDENTITY;
    let [north, south] = eye::DEEP;
    let deep = (south - north) / 13.6;
    for n in 0..COUNT {
        let (at, y, way) = (eye::axle(n), eye::step(n), eye::side(n));
        let [x0, x1] = eye::porch(n);
        if n + 1 == COUNT || !eye::pours(n) {
            stone(out, Causeway, v((x0 + x1) / 2.0, y, 1.0), still, v((x1 - x0) / 4.83, 1.0, deep));
        } else {
            stone(out, ChapelPorch, v(eye::well(n), y, -1.4), still, Vec3::ONE);
        }
        if n + 1 < COUNT {
            ramp(out, n);
        }
        if n == 0 {
            stone(out, Causeway, v((x0 + x1 - 4.0) / 2.0, y, 1.0), still, v((x1 - x0 - 4.0) / 4.83, 1.0, deep));
        }
        candle(out, v(if way < 0.0 { x0 + 0.5 } else { x1 - 0.5 }, y, -4.6));
        // 테의 굴대를 천장에 매단 굵은 사슬. 뒷벽 뒤로 오르므로 사람을 가리지 않는다.
        for side in [-1.0, 1.0] {
            devices::cord(out, CordChain, at + v(side * 1.2, 0.0, DEEP[0] - 1.7), v(at.x + side * 2.4, VAULT, DEEP[0] - 2.2), 3.0);
        }
        stone(out, HallArcade, v(at.x, y - LANDING - 6.6, north - 1.4), still, v(1.6, 1.4, 0.8));
        if !eye::pours(n) {
            // 톱니에 거는 방의 남쪽 다리. 밑은 막힌 홍예가 받친다.
            let (a, b) = (at.x + way * DOORSTEP[0], at.x - way * 7.2);
            let (low, high) = (a.min(b), a.max(b));
            // 다리는 기운 귀퉁이가 닿는 두 틈에서 끊어진다.
            let ([l0, l1], [r0, r1]) = (eye::breach(at.x, -1.0), eye::breach(at.x, 1.0));
            for (k, [from, to]) in [[low, l0], [l1, r0], [r1, high]].into_iter().enumerate() {
                let (x, long) = ((from + to) / 2.0, to - from);
                stone(out, BankDeck, v(x, y, (BRIDGE + south) / 2.0), still, v(long / 4.0 * if k % 2 == 0 { 1.0 } else { -1.0 }, 0.55, (south - BRIDGE) / 6.7));
                stone(out, HallArcade, v(x, y - 3.1, south - 0.35), still, v(long / 8.0, 0.55, 0.7));
            }
            out.push(instance(ToothRail, at, still, v(SCALE, SCALE, 1.0), Vec3::splat(1.5).extend(1.0), PLAIN));
            for a in [-44.0f32, 44.0] {
                let from = at + Quat::from_rotation_z(-a.to_radians()) * Vec3::Y * 16.9 * SCALE + Vec3::Z * 1.35;
                devices::cord(out, CordChain, from, from.with_y(VAULT), 2.2);
            }
        }
    }
    // 바닥의 나가는 문과 마지막 예배당이 쏟아 내는 자리.
    for x in [44.6, 50.6] {
        candle(out, v(EYE + x, 0.0, -4.4));
    }
    for (x, y) in [(3.0, 66.0), (49.0, 52.0), (3.4, 44.0), (49.2, 33.0), (3.2, 22.0), (48.0, 15.0), (13.0, 8.0)] {
        let foot = v(EYE + x, y, -4.0);
        relics::lamp(out, foot, Quat::IDENTITY, 1.6);
        devices::cord(out, CordChain, foot, foot.with_y((y + 14.0).min(VAULT)), 1.0);
    }
}

/// 쏟아지는 사람을 받는 판과 다음 문간으로 내려가는 비탈.
fn ramp(out: &mut Vec<Instance>, n: usize) {
    let [north, south] = eye::DEEP;
    let (way, deep, at) = (if n.is_multiple_of(2) { 1.0 } else { -1.0 }, (south - north) / 13.6, eye::axle(n).x);
    let y = eye::step(n) - LANDING;
    let bend = v(at + way * 3.0, y, 1.0);
    let head = v(eye::head(n), y, 1.0);
    let foot = v(at + way * 11.3, eye::step(n + 1), 1.0);
    for (from, to) in [(head, bend), (bend, foot)] {
        let (long, run) = (from.distance(to), to - from);
        let count = (long / 5.2).round();
        let turn = Quat::from_rotation_z((run.y * way).atan2(run.x * way));
        for k in 0..count as u32 {
            stone(out, Causeway, from.lerp(to, (k as f32 + 0.5) / count), turn * Quat::from_rotation_y(if k % 2 == 0 { 0.0 } else { PI }), v(long / count / 4.83, 1.0, deep));
        }
    }
}

pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let Some(floor) = &world.level.floor else { return };
    for n in 0..COUNT {
        let c = floor.heart.cradle(EYES + n);
        if near(world, c) {
            doors(out, world, c, n, time);
            chapel(out, c, world, floor.sets[c.set].place(t, (c.at, Quat::IDENTITY)).1, (n, time));
        }
    }
}

/// 남쪽 다리의 두 틈을 막은 문. 그 틈으로 비탈이 쏟아질 톱니에 걸어야 할 동안에는 청동 해가 숨 쉬고, 걸고 나면 환하다.
fn doors(out: &mut Vec<Instance>, world: &World, c: &Cradle, n: usize, time: f32) {
    for g in world.level.gates.iter().filter(|g| g.group == EYES + n && world.level.blocks[g.block].look == Look::Stage) {
        let at = world.level.blocks[g.block].center - Vec3::Z * 0.4;
        out.push(instance(BreachDoor, at, Quat::IDENTITY, Vec3::new(1.0, 1.0, 0.97), Vec3::splat(1.35).extend(1.0), PLAIN));
        // 서쪽이 들리면 동쪽 틈으로 쏟아진다.
        let lamp = c.lamps[if c.lamps[1].is_some() && g.closed.x < c.at.x { 1 } else { 0 }];
        let lit = lamp.is_some_and(|s| world.level.switches[s].on_until > 0);
        if g.t < 0.5 {
            fx::sprite(out, at + v(0.0, 0.0, 2.5), if lit { 3.2 } else { 2.2 }, (hex(EMBER), if lit { 0.9 } else { 0.25 + 0.15 * (time * 3.0).sin() }), (0, 0.0, 0.0));
        }
    }
}

fn chapel(out: &mut Vec<Instance>, c: &Cradle, world: &World, turn: Quat, (n, time): (usize, f32)) {
    let warm = hex(EMBER);
    let done = world.level.group_on(EYES + n, world.tick);
    let gone = |face: usize| c.open == Some(face);
    // 트인 쪽이 동쪽이면 반 바퀴 돌려 놓는다.
    let lie = Quat::from_rotation_z(if gone(1) { PI } else { 0.0 });
    let mut rig = Rig::new(out, c.at, turn);
    let tint = if c.kind == Kind::Heavy { v(0.82, 0.84, 0.95) } else if c.open.is_some() { v(1.2, 1.12, 1.0) } else { v(1.05, 1.0, 1.02) };
    rig.turned(if c.open.is_some() { ChapelRing } else { ChapelWhole }, Vec3::ZERO, lie, Vec3::ONE, tint);
    let (wall, glow, lamps) = ROOMS[n];
    let glow = hex(glow);
    rig.turned(wall, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, Vec3::splat(1.2));
    if c.kind == Kind::Heavy {
        rig.turned(ChapelIron, Vec3::ZERO, lie, Vec3::ONE, Vec3::splat(1.3));
    }
    if c.open.is_none() {
        rig.turned(StumpHorns, Vec3::ZERO, Quat::IDENTITY, v(SCALE, SCALE, 1.0), Vec3::splat(1.3));
        for (k, r) in c.rings().enumerate() {
            let local = turn.inverse() * (world.level.anchors[r].pos - c.at);
            rig.lucent(VineRing, local, Quat::from_rotation_z(k as f32 * 1.3), Vec3::ONE, Vec3::splat(1.3));
        }
    }
    // 후진에만 큰 창과 석상이 있고, 장미창은 벽을 통째로 차지한다. 구르면 함께 거꾸로 선다.
    if n == 0 {
        let foot = v(0.0, -3.3, DEEP[0] - 0.12);
        rig.turned(Lancet, foot, Quat::IDENTITY, v(1.15, 1.25, 1.0), Vec3::splat(1.15));
        rig.material = GLOW;
        rig.turned(LancetGlass, foot + Vec3::Z * 0.01, Quat::IDENTITY, v(1.15, 1.25, 1.0), glow);
        rig.material = PLAIN;
        for x in [-3.7, 3.7] {
            rig.lucent(HoodedStatue, v(x, -HALF, DEEP[0] - 0.1), Quat::IDENTITY, Vec3::splat(1.3), hex(0xd8d4e0));
        }
    } else if wall == EyeWheel {
        rig.material = GLOW;
        rig.turned(EyeWheelGlass, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
        rig.material = PLAIN;
    }
    let up = |face: usize| (turn * Quat::from_rotation_z(face as f32 * FRAC_PI_2) * Vec3::Y).y;
    for face in (0..4).filter(|&f| !gone(f)) {
        let side = Quat::from_rotation_z(face as f32 * FRAC_PI_2);
        // 바닥도 방의 것을 따른다. 앞마당의 바닥은 20m라 줄여 깐다.
        let (floor, size, tint) = [(ChapelFloor, 1.0, v(1.4, 1.32, 1.25)), (StumpPlanks, 0.55, Vec3::splat(1.5)), (StumpFlags, 0.55, v(1.0, 1.12, 1.1)), (ChapelFloor, 1.0, v(1.35, 1.15, 0.85)), (ChapelFloor, 1.0, v(1.1, 1.05, 1.6)), (StumpPanels, 0.55, v(1.5, 1.35, 1.25))][n];
        rig.turned(floor, side * v(0.0, -HALF, 0.0), side, v(size, 1.0, 1.0), tint);
        // 바닥쇠는 밟을 수 있는 면에만 드러난다. 천장의 것은 어두워 보이지 않는다.
        if up(face) > 0.3 {
            discs(&mut rig, c, world, side, done, time);
        }
    }
    let spot = |p: Vec3| c.at + turn * p;
    for (k, x) in [-lamps[0], lamps[0]].into_iter().enumerate() {
        rig.turned(Sconce, v(x, lamps[1], DEEP[0] + 0.05), Quat::IDENTITY, Vec3::splat(1.1), Vec3::splat(1.6));
        let at = spot(v(x, lamps[1], DEEP[0] + 0.45));
        fx::flame(rig.out, at + Vec3::Y * 0.25, 0.7, 1.0, (n * 2 + k) as u32 * 7);
        fx::sprite(rig.out, at + Vec3::Y * 0.3, 4.2, (warm, 0.30 + 0.05 * (time * 7.0 + (n + k) as f32 * 2.0).sin()), (0, 0.0, 0.0));
    }
    // 창빛이 바닥에 어린다.
    fx::sprite(rig.out, spot(v(0.0, 0.4, DEEP[0] + 0.7)), 8.5, (glow, 0.26), (0, 0.0, 0.0));
    if c.open.is_none() {
        calls(rig.out, c, world, time);
        // 쇠 활의 등은 걸어야 할 톱니에만 있고, 한 번 건 등은 꺼지지 않는다.
        for (lamp, side) in c.lamps.into_iter().zip([1.0, -1.0]) {
            let Some(lamp) = lamp else { continue };
            let at = c.at + Quat::from_rotation_z(-side * FRAC_PI_6) * Vec3::Y * 17.3 * SCALE + Vec3::Z * 1.6;
            let lit = world.level.switches[lamp].on_until > 0;
            rig.out.push(instance(Ball, at, Quat::IDENTITY, Vec3::splat(0.7), (if lit { warm * 3.0 } else { hex(0x6a5a48) }).extend(1.0), if lit { GLOW } else { PLAIN }));
            fx::sprite(rig.out, at, if lit { 5.5 } else { 2.6 }, (warm, if lit { 0.9 } else { 0.22 + 0.12 * (time * 3.0).sin() }), (0, 0.0, 0.0));
        }
    } else if c.down() > 0.8 {
        // 쏟아진 자리의 빛기둥이 밑의 비탈을 가리킨다.
        fx::floor(rig.out, v(c.at.x, eye::step(n) - if n + 1 == COUNT { HALF - 2.1 } else { LANDING } + 0.12, -1.0), 6.0, (warm, 0.55), (3, 0.0));
        fx::sprite(rig.out, c.at - Vec3::Y * (HALF + 1.5), 7.0, (warm, 0.35), (0, 0.0, 0.0));
    } else {
        // 트인 벽 쪽으로 불씨가 흘러, 어느 쪽이 쏟아지는 쪽인지 보인다.
        let out_way = turn * Quat::from_rotation_z(c.open.unwrap_or(0) as f32 * FRAC_PI_2) * Vec3::NEG_Y;
        if out_way.x.abs() > 0.8 {
            for k in 0..3 {
                let p = (k as f32 / 3.0 + time * 0.35).fract();
                let at = c.at + out_way * (1.2 + 4.6 * p) - Vec3::Y * (HALF - 0.12) + Vec3::Z;
                fx::light(rig.out, Box, at, Quat::IDENTITY, v(1.1, 0.01, 1.1), (warm, 0.9 * (p * PI).sin()), (RUNE, tinted(3, 0, 0.0)));
            }
        }
    }
    if done && c.open.is_none() {
        // 기운 바닥을 따라 불씨가 꺼진 귀퉁이로 흐르고, 거기 트인 다리의 틈에서 빛이 오른다.
        let low = if c.westward() { 1.0 } else { -1.0 };
        let face = (0..4).max_by(|&a, &b| up(a).total_cmp(&up(b))).unwrap_or(0);
        let lie = turn * Quat::from_rotation_z(face as f32 * FRAC_PI_2);
        for k in 0..4 {
            let p = (k as f32 / 4.0 + time * 0.3).fract();
            fx::light(rig.out, Box, c.at + lie * v(low * (9.0 * p - 4.4), -HALF + 0.12, 0.6), lie, v(1.3, 0.01, 1.3), (warm, 1.1 * (p * PI).sin()), (RUNE, tinted(3, 0, 0.0)));
        }
        fx::sprite(rig.out, v(c.at.x + low * eye::BREACH[0], eye::step(n) - 2.2, 4.6), 5.5, (warm, 0.5 + 0.1 * (time * 2.0).sin()), (0, 0.0, 0.0));
    }
    // 문간의 바닥문은 할 일을 하면 열린다. 열린 우물 속에서 빛이 오른다.
    if done && n + 1 < COUNT && eye::pours(n) {
        fx::sprite(rig.out, v(eye::well(n), eye::step(n) - LID, -1.4), 5.0, (warm, 0.5 + 0.1 * (time * 2.0).sin()), (0, 0.0, 0.0));
        fx::floor(rig.out, v(eye::well(n), eye::step(n) + 0.06, -1.4), 2.6, (warm, 0.5), (3, 0.0));
    }
}

/// 한 면의 바닥쇠. 톱니에 거는 방은 두 끝에 하나씩, 쏟는 방은 트인 쪽에 하나, 무거운 방은 거기에 둘이 나란하다.
fn discs(rig: &mut Rig, c: &Cradle, world: &World, side: Quat, done: bool, time: f32) {
    let warm = hex(EMBER);
    let pulse = if done { 0.15 } else { 0.55 + 0.25 * (time * 3.0).sin() };
    let turn = rig.rot * side;
    let hole = c.open.map(|face| (turn.inverse() * rig.rot * Quat::from_rotation_z(face as f32 * FRAC_PI_2) * Vec3::NEG_Y).x);
    let mut put = |x: f32, z: f32, size: f32, color: Vec3, power: f32| {
        rig.lucent(StrikeDisc, side * v(x, -HALF, z), side, v(size, 1.0, size), Vec3::splat(1.1));
        fx::light(rig.out, Box, c.at + turn * v(x, -HALF + 0.09, z), turn, v(4.4 * size, 0.01, 4.4 * size), (color, power), (RUNE, tinted(3, 0, 0.0)));
    };
    match (c.kind, hole) {
        (Kind::Heavy, Some(hole)) => {
            // 먼저 찍은 사람의 바닥쇠는 짝을 기다리는 동안 환하게 탄다.
            let x = if hole.abs() > 0.5 { hole.signum() * 3.4 } else { 3.4 };
            for (i, (z, color)) in [(-2.6, PAW), (0.5, FEATHER)].into_iter().enumerate() {
                let hot = c.hits[i].is_some_and(|h| world.tick - h < TOGETHER);
                put(x, z, 0.85, hex(color), if hot { 1.6 } else { pulse });
            }
        }
        (_, Some(hole)) if hole.abs() > 0.5 => put(hole.signum() * 3.6, -1.0, 1.0, warm, pulse),
        _ => {
            for x in [-3.8, 3.8] {
                put(x, -1.0, 0.9, warm, pulse);
            }
        }
    }
}
