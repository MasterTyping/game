//! 방1 "벙어리 종의 현관"의 모습. 자리와 규칙은 `sim::belfry::porch`, 모형은 `assets/scans/bel_porch.py`가 정한다.

use std::f32::consts::{FRAC_PI_2, TAU};

use glam::{Quat, Vec3};
use sim::World;
use sim::belfry::porch::{BANKS, BELL, BROAD, FLIGHTS, HANGS, KEYS, LANES, LOOSE, RACK, RING, SHAFT_AT, SLIP, STAND, bar, lifts, stand};
use sim::belfry::{AXIS, FLIGHT, GATE, PORCH, STOREY, UPPER, WALL, mirror, spot, turn};
#[cfg(test)]
use sim::belfry::{between, polar};
use sim::castle::Place;
use sim::clock::arbor::COCKED;

use super::beam;
use crate::hall::{Lamp, Mood};
use crate::models::{hex, instance, random};
use crate::render::{GLOW, Instance};
use crate::roof::put;
use crate::shapes::Shape::{self, *};
use crate::sound::{HISS, IRON, Note, TAIKO, WOOD};
use crate::{devices, fx, worn};

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[
    (PorBankOut, "PorBankOut"),
    (PorBankIn, "PorBankIn"),
    (PorSill, "PorSill"),
    (PorFold, "PorFold"),
    (PorSole, "PorSole"),
    (PorHead, "PorHead"),
    (PorHeadB, "PorHeadB"),
    (PorShaft, "PorShaft"),
    (PorSheave, "PorSheave"),
    (PorGantry, "PorGantry"),
    (PorElbow, "PorElbow"),
    (PorGrille, "PorGrille"),
    (PorThroat, "PorThroat"),
    (PorCradle, "PorCradle"),
    (PorRack, "PorRack"),
    (PorWeight, "PorWeight"),
    (PorPost, "PorPost"),
    (PorBar, "PorBar"),
    (PorLime, "PorLime"),
    (PorLimeB, "PorLimeB"),
    (PorDado, "PorDado"),
];

/// 종의 고리가 입보다 높은 만큼.
const CROWN: f32 = 1.70 * BELL;
/// 문의 창살이 들리는 높이.
const LIFT: f32 = 3.1;
/// 큰 문의 사슬이 벽을 타는 도르래(반지름, 각, 높이). 맨 앞의 밑에 무게추가 매달렸다.
const ELBOWS: [[f32; 3]; 4] = [[20.4, 326.0, 12.7], [20.4, 345.6, 12.3], [20.4, 345.6, 5.35], [20.4, 0.0, 5.25]];
/// 무게추의 고리가 처음 매달린 높이와, 떨어지는 거리.
const LOAD: [f32; 2] = [11.35, 2.97];
/// 벽의 창(`BelWall2`) 가운데 이 방에서 보이는 것의 각과 가운데 높이. 안개 낀 낮빛이 든다.
const WINDOWS: [[f32; 2]; 2] = [[45.0, 10.6], [270.0, 10.6]];
/// 회의 빛깔. 돌의 그림을 밝고 누렇게 바랜다.
const LIME: Vec3 = Vec3::new(2.1, 1.75, 1.25);
const DAY: u32 = 0xc4d2dc;
/// 들보에 사슬로 매단 등의 고리. 두 계단의 머리와 종 곁을 비춘다. 들어선 데서 두 문을 보는 줄은 비운다.
const HUNG: [Vec3; 4] = [Vec3::new(0.0, 9.3, 11.0), Vec3::new(0.0, 9.3, -11.0), Vec3::new(-3.6, 9.0, -6.2), Vec3::new(3.6, 9.0, -6.2)];

/// 움직이지 않는 것.
pub fn decor(out: &mut Vec<Instance>) {
    let axis = AXIS[PORCH];
    put(out, PorBankOut, axis, Quat::IDENTITY, Vec3::ONE);
    put(out, PorBankIn, axis, Quat::IDENTITY, Vec3::ONE);
    put(out, PorSill, axis + Vec3::Y * 7.0, turn(UPPER[0]), Vec3::ONE);
    // 우물 마당에서 나온 문
    let way = (BANKS[0][1] - BANKS[0][0]).normalize();
    put(out, VilArch, BANKS[0][0] + way * 0.2, Quat::from_rotation_y((-way.x).atan2(-way.z)), Vec3::ONE);
    put(out, PorRack, spot(PORCH, RACK[0], RACK[1], 0.0), turn(RACK[1]), Vec3::ONE);
    out.last_mut().unwrap().color *= Vec3::splat(2.2).extend(1.0);
    // 벽의 발에 두른 판자와 그 위에 남은 누런 회. 문이 있는 데는 비었다.
    for a in [45.0, 90.0, 135.0, 225.0, 270.0, 315.0] {
        put(out, PorDado, axis, turn(a), Vec3::ONE);
        for y in if a == 315.0 { &[0.0][..] } else { &[0.0, STOREY] } {
            let window = *y > 0.0 && WINDOWS.iter().any(|w| w[0] == a);
            put(out, if window || a == 135.0 { PorLimeB } else { PorLime }, axis + Vec3::Y * *y, turn(a), Vec3::ONE);
            out.last_mut().unwrap().color *= LIME.extend(1.0);
        }
    }
    // 천장의 두 들보와 거기에 매단 등
    put(out, PorGantry, axis, Quat::IDENTITY, Vec3::ONE);
    for at in HUNG {
        devices::cord(out, CordChain, axis + at + Vec3::Y * 0.1, (axis + at).with_y(12.9), 0.7);
        lantern(out, axis + at);
    }
    // 목표 문의 홍예 양옆에 내건 등
    for a in DOORWAY {
        let hook = spot(PORCH, 20.0, a, STOREY + 3.7);
        beam(out, spot(PORCH, WALL + 0.2, a, STOREY + 3.75), hook + Vec3::Y * 0.05, 0.2);
        lantern(out, hook);
    }
    // 두 문의 창살을 든 사슬이 드는 목과, 큰 문의 사슬이 벽을 타는 도르래
    for y in [STOREY, 0.0] {
        put(out, PorThroat, axis + Vec3::Y * y, Quat::IDENTITY, Vec3::ONE);
    }
    for [r, a, y] in ELBOWS {
        put(out, PorElbow, spot(PORCH, r, a, y), turn(a) * Quat::from_rotation_y(-FRAC_PI_2), Vec3::ONE);
    }
    // 처음부터 큰 문에서 윗문 곁의 무게추까지 눈으로 따라갈 수 있다.
    let at = |[r, a, y]: [f32; 3]| spot(PORCH, r, a, y);
    for pair in ELBOWS.windows(2) {
        let side = if pair[0][2] > 12.0 && pair[1][2] > 12.0 { Vec3::Y * 0.28 } else { Vec3::ZERO };
        devices::cord(out, CordChain, at(pair[0]) + side, at(pair[1]) + side, 1.5);
    }
    devices::cord(out, CordChain, at(ELBOWS[3]), at(ELBOWS[3]).with_y(4.45), 1.5);
    for [a, y] in WINDOWS {
        for n in 0..8u32 {
            // 칸마다 때가 낀 만큼 다르게 밝다.
            let light = 0.5 + 0.6 * random(n * 7 + a as u32 + 1301);
            let pane = spot(PORCH, WALL + 0.34, a, y - 0.86 + 0.56 * (n / 2) as f32) + turn(a) * Vec3::Z * ((n % 2) as f32 * 0.55 - 0.275);
            out.push(instance(Box, pane, turn(a), Vec3::new(0.02, 0.55, 0.54), (hex(DAY) * light).extend(1.0), GLOW));
        }
    }
    // 무너진 다릿목에 남은 기중기. 고리는 그 팔에 걸렸다.
    let ring = axis + RING;
    let [foot, top] = [ring + Vec3::new(0.6, -RING.y - 11.8, -5.2), ring + Vec3::new(0.6, 3.4, -5.2)];
    beam(out, foot, top, 1.5);
    beam(out, foot + Vec3::new(3.2, 0.0, -2.4), top - Vec3::Y * 5.0, 1.1);
    beam(out, foot + Vec3::new(-3.2, 0.0, -2.4), top - Vec3::Y * 5.0, 1.1);
    let tip = ring.with_y(top.y - 0.5) - (top - ring).with_y(0.0) * 0.12;
    beam(out, top - Vec3::Y * 0.5 + (top - ring).with_y(0.0) * 0.25, tip, 1.1);
    beam(out, top - Vec3::Y * 3.2, tip.lerp(top - Vec3::Y * 0.5, 0.45), 0.8);
    devices::cord(out, CordChain, ring + Vec3::Y * 0.8, ring.with_y(top.y - 0.5), 1.4);
}

/// 목표 문의 양옆에 내건 등의 각.
const DOORWAY: [f32; 2] = [-7.6, 7.6];

/// 매단 등. `hook`이 고리다.
fn lantern(out: &mut Vec<Instance>, hook: Vec3) {
    let turn = Quat::from_rotation_y(hook.x + hook.z);
    put(out, LampRound, hook, turn, Vec3::splat(3.4));
    out.push(instance(LampRoundPane, hook, turn, Vec3::splat(3.4), (hex(0xffb060) * 1.8).extend(1.0), GLOW));
}

/// `side`쪽 계단이 `up`만큼 선 모습.
fn stair(out: &mut Vec<Instance>, room: usize, side: f32, up: f32) -> Vec3 {
    let (foot, rot) = stand(side, up);
    let foot = foot - AXIS[PORCH] + AXIS[room];
    put(out, PorFold, foot, rot, Vec3::ONE);
    foot + rot * Vec3::new(STAND[0] - 1.15, 0.6, 0.0)
}

/// 계단의 발치를 막는 가로대와 그 기둥. 계단과 같은 사슬 도르래에 매여 함께 오르내린다.
fn gate(out: &mut Vec<Instance>, room: usize, side: f32, up: f32) {
    let (at, rot) = bar(side, 1.0 - up);
    let at = at - AXIS[PORCH] + AXIS[room];
    let face = if side > 0.0 { Quat::IDENTITY } else { Quat::from_rotation_y(FRAC_PI_2 * 2.0) };
    put(out, PorPost, at.with_y(0.0), stand(side, 0.0).1 * face, Vec3::ONE);
    put(out, PorBar, at, rot * face, Vec3::ONE);
    devices::cord(out, CordChain, at + rot * Vec3::new(0.0, 0.28, 4.6 * side), AXIS[room] + Vec3::new(0.95 * side, SHAFT_AT + 0.05, 16.3 * side + 0.27 * side), 1.0);
}

/// 앉거나 매달린 큰 종. `sunk`가 1이면 받침에 앉았다.
fn bell(out: &mut Vec<Instance>, room: usize, sunk: f32, sway: f32) -> Vec3 {
    let top = AXIS[room] + Vec3::Y * (HANGS[0] + (HANGS[1] - HANGS[0]) * sunk + CROWN);
    // 앉으며 조금 기운다.
    let lean = ((sunk - 0.97) / 0.03).clamp(0.0, 1.0) * 0.035;
    put(out, BelBell, top, Quat::from_rotation_z(lean) * Quat::from_rotation_x(sway) * Quat::from_rotation_y(0.6), Vec3::splat(BELL));
    // 오래 묵은 청동이라 새 놋쇠처럼 번쩍이지 않는다.
    out.last_mut().unwrap().color *= Vec3::new(0.60, 0.56, 0.50).extend(1.0);
    top
}

/// 둑길 옆 기둥에 걸린 갈고리. 집으면 기둥만 남는다.
pub fn gear(out: &mut Vec<Instance>, at: Vec3, taken: bool, time: f32) {
    let foot = at + Vec3::new(-0.7, -1.4, 0.9);
    beam(out, foot - Vec3::Y * 0.3, foot + Vec3::Y * 2.0, 0.55);
    if !taken {
        put(out, VilGear, foot + Vec3::new(0.0, 1.75, -0.16), Quat::IDENTITY, Vec3::ONE);
        worn::fire(out, foot + Vec3::Y * 2.02, 0.2, 1.0, time, 17);
    }
}

/// 이 방의 길과 장치가 멎은 모습. 탑의 다섯 방(`room`)에 저마다 한 번씩 그려, 이웃 방에서도 보인다. 제 방에서 움직이는 것은 `room`이 제 방이면 빼고 `scene`에서 그린다.
pub fn still(out: &mut Vec<Instance>, room: usize) {
    // 저울 방부터는 윗회랑의 한 조각이 내려앉은 뒤다. 그것은 저울이 그린다.
    if room == PORCH {
        let foot = AXIS[room] + Vec3::Y * STOREY;
        for a in (0..6).map(|k| LANES[0][0] + 15.0 * (k as f32 + 0.5)) {
            // 윗문 밑에서는 회랑이 벽까지 닿는다.
            put(out, if (BROAD[0]..BROAD[1]).contains(&a) { BelDeck } else { BelLane }, foot, turn(a), Vec3::ONE);
            put(out, BelLane, foot, turn(mirror(a)), Vec3::ONE);
        }
    }
    let axis = AXIS[room];
    let top = FLIGHTS[0][0] + FLIGHT;
    put(out, PorHead, axis + Vec3::Y * (STOREY + 0.015), turn(top), Vec3::ONE);
    put(out, PorHeadB, axis + Vec3::Y * (STOREY + 0.015), turn(mirror(top)), Vec3::ONE);
    put(out, PorCradle, axis, Quat::IDENTITY, Vec3::ONE);
    for side in [1.0, -1.0] {
        let (foot, rot) = stand(side, 0.0);
        put(out, PorSole, foot.with_y(0.0) - AXIS[PORCH] + axis, rot, Vec3::ONE);
        // 이 방을 푼 다음의 모습: 종이 내려앉으며 오른쪽 계단을 세워 두었다.
        if room != PORCH {
            stair(out, room, side, side.max(0.0));
            gate(out, room, side, side.max(0.0));
        }
    }
    if room != PORCH {
        bell(out, room, 1.0, 0.0);
    }
}

/// 그린 때의 (오른쪽 계단이 선 만큼, 왼쪽 계단이 선 만큼, 종이 내려앉은 만큼).
fn machine(world: &World, t: f32) -> Option<[f32; 3]> {
    let floor = world.level.floor.as_ref().filter(|_| world.place() == Place::Belfry && world.room() == Some(PORCH))?;
    let works = &floor.belfry.porch;
    let at = |n: usize| floor.sets[n].was + (floor.sets[n].value - floor.sets[n].was) * t;
    Some([at(works.flights[0]), 1.0 - at(works.flights[1]), at(works.bell)])
}

/// 매 프레임 그리는 장치.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let (Some([right, left, sunk]), Some(floor)) = (machine(world, t), &world.level.floor) else { return };
    let works = &floor.belfry.porch;
    let axis = AXIS[PORCH];
    // 함께 쥐고 버티는 동안 축이 떤다.
    let taut = works.arbor.taut as f32 / COCKED as f32;
    let strain = taut * (time * 47.0).sin() * 0.012;
    let shaft = axis + Vec3::Y * (SHAFT_AT + strain);
    let spin = right * 21.0 + strain * 3.0;
    put(out, PorShaft, shaft, Quat::from_rotation_x(spin), Vec3::ONE);
    put(out, PorSheave, shaft, Quat::from_rotation_x(sunk * 19.0), Vec3::ONE);

    // 두 계단과, 고삐처럼 모여 도르래를 넘어 북에 반대로 감긴 사슬
    for (side, up) in [(1.0, right), (-1.0, left)] {
        let tip = stair(out, PORCH, side, up);
        gate(out, PORCH, side, up);
        let wide = stand(side, 0.0).1 * Vec3::Z * 2.03;
        let pulley = axis + Vec3::new(0.95 * side, SHAFT_AT + 0.05, 16.3 * side);
        let knot = tip + (pulley - tip).normalize() * 3.6;
        for ear in [-1.0, 1.0] {
            devices::cord(out, CordChain, tip + wide * ear, knot, 1.3);
        }
        devices::cord(out, CordChain, knot, pulley + Vec3::Z * side * 0.27, 1.8);
        devices::cord(out, CordChain, pulley + Vec3::Y * 0.28, shaft + Vec3::new(0.95 * side, 0.32, 0.0), 1.8);
    }

    // 종과, 그 사슬의 다른 끝에 매달린 윗문의 창살
    let still = works.back || sunk >= 1.0;
    let top = bell(out, PORCH, sunk, if still { 0.0 } else { 0.012 * (time * 0.9).sin() + strain });
    for z in [-0.16, 0.16] {
        devices::cord(out, CordChain, top - Vec3::Y * 0.12 + Vec3::Z * z, shaft + Vec3::new(0.0, 0.0, z * 2.2), 2.2);
    }
    let corner = axis + Vec3::new(20.05, SHAFT_AT + 0.33, 0.0);
    devices::cord(out, CordChain, shaft + Vec3::Y * 0.38, corner, 2.0);
    devices::cord(out, CordChain, corner + Vec3::X * 0.28 - Vec3::Y * 0.2, axis + Vec3::new(20.45, STOREY + 4.4, 0.0), 2.0);
    let lift = lifts(world, t);
    for (n, y) in [(0, STOREY), (1, GATE[1])] {
        put(out, PorGrille, axis + Vec3::Y * (y + lift[n] * LIFT), Quat::IDENTITY, Vec3::ONE);
    }

    // 다리 위의 두 손잡이. 사슬이 동쪽 끝의 톱니를 돌린다.
    for (i, [r, a]) in KEYS.into_iter().enumerate() {
        let at = spot(PORCH, r, a, STOREY);
        let face = Quat::from_rotation_y(-FRAC_PI_2);
        let held = works.arbor.keys[i];
        put(out, BelKey, at, face, Vec3::ONE);
        let crank = Quat::from_rotation_z(right * TAU * 3.0 + if held { taut * 1.4 } else { 0.0 });
        put(out, BelCrank, at + Vec3::Y, face * crank, Vec3::ONE);
        // 늘 쥐던 데라 놋쇠와 쇠가 닳아 빛난다.
        out.last_mut().unwrap().color *= Vec3::splat(1.7).extend(1.0);
        let wheel = axis + Vec3::new(18.3, SHAFT_AT, 0.0);
        let side = at.z.signum();
        for edge in [-1.0, 1.0] {
            devices::cord(out, CordChain, at + Vec3::new(0.05, 1.0, 0.15 * edge), wheel + Vec3::new(0.0, if edge == side { -0.10 } else { 0.10 }, 0.46 * if edge == side { side } else { side * 0.6 }), 0.7);
        }
    }

    // 큰 문의 무게추. 받침대가 미끄러지면 떨어져 벽을 탄 사슬을 당긴다.
    let since = if works.back { works.since as f32 + t - 1.0 } else { 0.0 };
    let fall = ((since - SLIP as f32) / 24.0).clamp(0.0, 1.0).powi(2);
    let [r, a, y] = ELBOWS[0];
    let ring = spot(PORCH, r, a, LOAD[0] - LOAD[1] * fall);
    put(out, PorWeight, ring, turn(a), Vec3::ONE);
    devices::cord(out, CordChain, ring, spot(PORCH, r, a, y - 0.1), 1.5);
    let topple = ((since - SLIP as f32 + 10.0) / 22.0).clamp(0.0, 1.0).powi(2) * 1.42;
    let foot = spot(PORCH, r - 0.55, a + 0.0, STOREY);
    let up = turn(a) * Quat::from_rotation_x(-0.05 - 0.09 * (since / LOOSE as f32).min(1.0) - topple) * Vec3::Y * (LOAD[0] - 1.33 - STOREY);
    beam(out, foot, foot + up, 0.42);
    // 큰 문의 틈으로 새는 불빛. 문이 들리면 밝아진다.
    for (k, z) in [-1.1, 0.0, 1.1].into_iter().enumerate() {
        let glow = 0.20 + 0.10 * (time * (5.0 + k as f32) + k as f32 * 2.0).sin() + 0.35 * lift[1];
        fx::sprite(out, axis + Vec3::new(WALL + 0.9, 1.1 + 0.3 * k as f32, z), 2.6, (hex(0xff9a40), glow), (0, 0.0, 0.0));
    }

    // 창에서 비스듬히 내리는 낮빛의 줄기
    for [a, y] in WINDOWS {
        for n in 0..12 {
            let p = n as f32 / 11.0;
            fx::sprite(out, spot(PORCH, WALL - 0.4 - 9.0 * p, a, y - 7.5 * p), 1.5 + 1.5 * p, (hex(DAY), 0.075 * (1.0 - 0.8 * p)), (0, 0.0, 0.0));
        }
    }
}

/// 이 방의 떠도는 빛. 들보에 매단 등과 창의 낮빛과, 큰 문의 틈으로 새는 불이다.
pub fn glow(world: &World, t: f32, mood: &mut Mood, lamps: &mut Vec<Lamp>) {
    if machine(world, t).is_none() {
        return;
    }
    let axis = AXIS[PORCH];
    // 둑길에서 드는 데와 두 창으로 안개 낀 낮빛이 번진다.
    let inside = world.players.iter().flatten().map(|p| ((24.0 - p.pos.with_y(0.0).distance(axis)) / 6.0).clamp(0.0, 1.0)).fold(0.0, f32::max);
    mood.low *= 1.0 + 1.7 * inside;
    mood.high *= 1.0 + 1.9 * inside;
    // 화면마다 가까운 등 열만 비추므로, 사람에게서 먼 벽등과 다른 층의 등은 서서히 거두어 두 문과 종의 빛이 멀리서도 남게 한다.
    lamps.retain_mut(|l| {
        let far = world.players.iter().flatten().map(|p| ((p.pos - l.at) * Vec3::new(1.0, 2.0, 1.0)).length()).fold(f32::MAX, f32::min);
        l.color *= ((12.0 - far) / 4.0).clamp(0.0, 1.0);
        far < 12.0
    });
    let warm = Vec3::new(1.0, 0.68, 0.36);
    let mut light = |at: Vec3, radius: f32, color: Vec3| lamps.push(Lamp { at, radius, color, seed: at.x + at.z });
    // 두 계단의 머리에 매단 등
    for at in &HUNG[..2] {
        light(axis + *at - Vec3::Y * 0.8, 19.0, warm * 60.0);
    }
    // 종 곁의 두 등은 놋쇠에 되비쳐 통의 한가운데를 넓게 비춘다.
    light(axis + Vec3::new(-7.0, 6.4, 0.0), 32.0, warm * 120.0);
    light(spot(PORCH, 18.2, 0.0, STOREY + 3.2), 18.0, warm * 110.0);
    light(axis + Vec3::new(20.2, 1.5, 0.0), 16.0, Vec3::new(1.0, 0.56, 0.24) * (44.0 + 34.0 * lifts(world, t)[1]));
    // 무게추는 등이 닿지 않는 벽에 걸려 있다. 그 밑의 이정표 등이 비춘다.
    light(spot(PORCH, 18.6, 322.0, STOREY + 2.4), 9.0, warm * 22.0);
}

const fn note(voice: &'static crate::sound::Voice, at: f32, len: f32, from: f32, to: f32, gain: f32) -> Note {
    Note::new(voice, at, len, from, to, gain)
}

/// `Event::Cue(8 * 방 + n)`의 소리.
pub const SOUNDS: [super::Sound; 8] = [
    // 축이 돌며 사슬이 감긴다
    (0.26, &[note(&WOOD, 0.0, 0.09, 165.0, 130.0, 0.7), note(&IRON, 0.05, 0.08, 520.0, 500.0, 0.25), note(&IRON, 0.12, 0.08, 560.0, 530.0, 0.22), note(&HISS, 0.0, 0.18, 900.0, 600.0, 0.15)]),
    // 함께 버티어 축이 끝까지 팽팽하다
    (0.40, &[note(&WOOD, 0.0, 0.25, 110.0, 150.0, 0.8), note(&IRON, 0.10, 0.10, 640.0, 640.0, 0.45)]),
    // 계단의 코가 층계참에 닿는다
    (0.45, &[note(&TAIKO, 0.0, 0.25, 105.0, 70.0, 0.8), note(&WOOD, 0.0, 0.12, 210.0, 150.0, 0.7), note(&IRON, 0.05, 0.08, 610.0, 600.0, 0.4)]),
    // 종이 사슬을 풀며 내려간다
    (0.32, &[note(&IRON, 0.0, 0.09, 330.0, 310.0, 0.4), note(&IRON, 0.14, 0.09, 345.0, 320.0, 0.35), note(&WOOD, 0.05, 0.12, 120.0, 100.0, 0.6), note(&IRON, 0.27, 0.09, 325.0, 305.0, 0.35)]),
    // 동여맨 종이 받침에 앉는다. 울리지 않고 퍽 하고 만다
    (0.65, &[note(&TAIKO, 0.0, 0.6, 62.0, 38.0, 1.0), note(&WOOD, 0.01, 0.2, 105.0, 70.0, 0.8), note(&HISS, 0.03, 0.4, 700.0, 260.0, 0.5)]),
    // 덜 모인 채 놓아 멈춤쇠만 덜컥인다
    (0.32, &[note(&IRON, 0.0, 0.07, 420.0, 400.0, 0.5), note(&WOOD, 0.02, 0.08, 180.0, 150.0, 0.5)]),
    // 걸린 것이 빠진다
    (0.60, &[note(&IRON, 0.0, 0.16, 700.0, 560.0, 0.7), note(&WOOD, 0.02, 0.14, 240.0, 150.0, 0.7), note(&IRON, 0.13, 0.2, 380.0, 340.0, 0.5)]),
    // 무게추가 떨어지고 창살이 들려 물린다
    (0.70, &[note(&TAIKO, 0.0, 0.5, 80.0, 42.0, 1.0), note(&IRON, 0.03, 0.3, 290.0, 270.0, 0.5), note(&HISS, 0.02, 0.25, 1400.0, 500.0, 0.4), note(&IRON, 0.36, 0.14, 520.0, 500.0, 0.5)]),
];

/// `Event::Cue(8 * 방 + n)`이 난 자리에 피는 빛. `n`은 0에서 7까지다.
pub fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    let dust = |out: &mut Vec<Instance>, count: u32, wide: f32, size: f32, last: f32| {
        for i in 0..count {
            let luck = |k: u32| random(seed.wrapping_add(i * 13 + k));
            let part = age / last / (0.7 + 0.3 * luck(0));
            if part < 1.0 {
                let way = Quat::from_rotation_y((i as f32 + luck(1)) / count as f32 * TAU) * Vec3::X;
                fx::puff(out, at + way * wide * (0.6 + 0.9 * part.sqrt()) + Vec3::Y * (luck(2) * 0.4 + part * 0.5), size, hex(0x8a7f6c) * 0.5, (seed + i, part));
            }
        }
    };
    match n {
        2 => dust(out, 7, 1.4, 1.1, 40.0),
        4 => {
            dust(out, 20, BELL + 0.3, 2.2, 60.0);
            fx::rubble(out, at.with_y(0.4), age, (16, 0.12), 0x9a907e, seed);
        }
        6 => fx::sparks(out, at, age, (16, 3.6), seed),
        7 => {
            dust(out, 10, 0.8, 1.5, 50.0);
            fx::rubble(out, at, age, (10, 0.10), 0x9a907e, seed);
        }
        _ => {}
    }
}

/// 사람이 디디는 이 방의 모형. 발밑에 그림이 있는지 재는 시험이 읽는다.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[PorBankOut, PorBankIn, PorSill, PorFold, PorSole, PorHead, PorHeadB];

/// 길이 지나지만 `decor`와 `still`에 발판이 없는 자리. 일부러 끊은 데와 `scene`이 그리는 움직이는 발판이다.
#[cfg(test)]
pub fn bare(p: Vec3) -> bool {
    let [r, a] = polar(PORCH, p);
    // 끊긴 둑길과, 윗문의 턱에서 내려서는 데와, 접히는 계단
    (-55.0..-29.0).contains(&(p.x - AXIS[PORCH].x)) || between(a, UPPER[0]) < 7.0 && between(a, UPPER[0]) > 4.0 && r > 19.0 || (88.0..144.0).contains(&between(a, 0.0)) && r > 14.0 && r < 18.0
}
