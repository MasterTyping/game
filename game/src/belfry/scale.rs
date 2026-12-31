//! 방2 "쇳물 저울 우물"의 모습. 자리와 규칙은 `sim::belfry::scale`, 모형은 `assets/scans/bel_scale.py`가 정한다.

use std::f32::consts::{FRAC_PI_2, TAU};

use glam::{Quat, Vec2, Vec3};
use sim::World;
use sim::castle::Place;
#[cfg(test)]
use sim::belfry::{LANE, between, polar};
use sim::belfry::scale::{ARM, DEEP, HINGE, KEY, LADLES, LANES, LOW, Ladle, PANS, TOP, at, reach};
use sim::belfry::{AXIS, PORCH, SCALE, mirror, spot, turn};

use super::{beam, lanes};
use crate::hall::Lamp;
use crate::models::{hex, instance, random};
use crate::render::{BURNING, GLOW, Instance};
use crate::roof::put;
use crate::shapes::Shape::{self, *};
use crate::sound::{HISS, IRON, Note, TAIKO, WOOD};
use crate::{devices, fx, worn};

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[
    (ScaPan, "ScaPan"),
    (ScaRack, "ScaRack"),
    (ScaScreen, "ScaScreen"),
    (ScaSill, "ScaSill"),
    (ScaLadle, "ScaLadle"),
    (ScaMelt, "ScaMelt"),
    (ScaArm, "ScaArm"),
    (ScaArmB, "ScaArmB"),
    (ScaFurnace, "ScaFurnace"),
    (ScaGutter, "ScaGutter"),
    (ScaMoulds, "ScaMoulds"),
    (ScaWindow, "ScaWindow"),
];

/// 가마에서 벽을 따라 돌아 옛 주물간의 구멍으로 드는 홈통: 반지름, 두 끝의 각, 두 끝의 높이.
const RUN: (f32, [f32; 2], [f32; 2]) = (20.45, [84.0, 172.0], [7.35, 8.1]);
/// 가마의 옆에서 바가지로 뻗은 홈통이 시작하는 자리(바깥, 옆, 바가지의 위).
const TAP: Vec3 = Vec3::new(17.4, 1.5, 0.62);
/// 사슬을 넘기는 도르래가 기둥에서 나온 만큼과 옆으로 비킨 만큼과 높이.
const SHEAVE: Vec3 = Vec3::new(2.62, 0.85, 19.75);

/// 막이의 기둥에 건 등의 높이. 바가지의 두 팔 사이를 비킨다.
const LAMPS: [f32; 2] = [9.6, 12.1];

/// 안개 낀 낮빛이 드는 창의 각과 턱의 높이. 가마의 양옆과 두 회랑의 가운데다.
const WINDOWS: [[f32; 2]; 4] = [[162.5, 9.95], [-162.5, 9.95], [97.5, 9.3], [-97.5, 9.3]];
/// 접시의 등판에서 덮개 밑으로 매단 등의 고리. 태엽 손잡이의 위다.
const HANGS: Vec3 = Vec3::new(1.55, 2.66, 0.0);

/// 움직이지 않는 것.
pub fn decor(out: &mut Vec<Instance>) {
    // 문 앞의 회랑 벽에 붙은 틀 선반과 도시락 여섯
    put(out, ScaMoulds, spot(SCALE, 20.5, 161.0, TOP), turn(161.0), Vec3::ONE);
}

/// 접시의 자리에 맞추어 돌린 모형.
fn set(out: &mut Vec<Instance>, shape: Shape, room: usize, n: usize, off: Vec2, y: f32) {
    put(out, shape, at(room, n, off, y), turn(PANS[n]), Vec3::ONE);
}

/// 달아오른 것. `heat`가 1이면 갓 부은 쇳물이다.
fn hot(out: &mut Vec<Instance>, shape: Shape, at: Vec3, rot: Quat, size: Vec3, heat: f32) {
    let color = hex(0x7a1c06).lerp(hex(0xff8a2c) * 2.3, heat);
    out.push(Instance { form: BURNING, ..instance(shape, at, rot, size, color.extend(1.0), GLOW) });
}

/// `from`에서 `to`로 흐르는 홈통. 조금씩 다른 빛의 덩이가 흘러간다.
fn channel(out: &mut Vec<Instance>, from: Vec3, to: Vec3, time: f32, stone: bool) {
    let way = to - from;
    let long = way.length();
    let flat = way.with_y(0.0).normalize();
    let rot = Quat::from_rotation_y((-flat.z).atan2(flat.x)) * Quat::from_rotation_z((way.y / long).asin());
    if stone {
        put(out, ScaGutter, from, rot, Vec3::new(long, 1.0, 1.0));
    }
    for k in 0..12 {
        // 두 줄로 나누어, 가장자리에 굳은 검붉은 더껑이가 흘러가는 것을 보인다.
        let (part, side) = (((k / 2) as f32 + 0.5) / 6.0, (k % 2) as f32 - 0.5);
        let mid = from + way * part + flat.cross(Vec3::Y) * side * 0.15;
        let beat = ((mid.x + mid.z) * 2.3 + side * 5.0 - time * 2.2).sin() * ((mid.x - mid.z) * 1.1 + side * 3.0 + time * 0.7).sin();
        hot(out, Box, mid + Vec3::Y * 0.02, rot, Vec3::new(long / 6.0 + 0.01, 0.05, 0.151), (0.42 + 0.55 * beat).clamp(0.05, 1.0));
    }
}

/// 벽을 따라 도는 홈통의 마디.
fn run() -> impl Iterator<Item = (usize, [f32; 2], [Vec2; 2])> {
    let (r, [from, to], [low, high]) = RUN;
    let count = ((to - from).to_radians() * r).round() as usize;
    let part = move |k: usize| k as f32 / count as f32;
    (0..count).map(move |k| (k, [k, k + 1].map(|k| from + (to - from) * part(k)), [k, k + 1].map(|k| Vec2::new(r, low + (high - low) * part(k)))))
}

/// 쇳물이 도는 길. 벽의 홈통과 가마에서 바가지로 뻗은 넷이다.
fn streams(out: &mut Vec<Instance>, room: usize, time: f32, stone: bool) {
    for side in [1.0, -1.0] {
        for (k, a, p) in run() {
            let [low, high] = [0, 1].map(|i| spot(room, p[i].x, side * a[i], p[i].y));
            channel(out, high, low, time, stone);
            if stone && k % 3 == 1 {
                let out_ = spot(0, 1.0, side * a[0], 0.0) - AXIS[0];
                beam(out, low - out_ * 0.35 - Vec3::Y * 0.3, low + out_ * 0.7 - Vec3::Y * 0.3, 0.5);
            }
            if stone && k % 7 == 3 && a[0] < 135.0 {
                // 마디에 고인 쇳물이 길을 비춘다.
                hot(out, ScaMelt, low.lerp(high, 0.5) + Vec3::Y * 0.06, Quat::IDENTITY, Vec3::new(0.17, 1.0, 0.17), 0.95);
            }
        }
    }
    for n in 0..2 {
        for (k, high) in LADLES.into_iter().enumerate() {
            let [from, to] = tap(room, n, k, high);
            let count = from.distance(to).round();
            (0..count as u32).for_each(|k| channel(out, from.lerp(to, k as f32 / count), from.lerp(to, (k + 1) as f32 / count), time, stone));
            if stone {
                // 가마에서 뻗은 외팔보와 버팀쇠가 받친다.
                let drop = Vec3::Y * 0.32;
                beam(out, from - (to - from) * 0.05 - drop, to - drop + (from - to).normalize() * 0.3, 0.55);
                beam(out, from - Vec3::Y * 1.7, from.lerp(to, 0.55) - drop, 0.45);
            }
        }
    }
}

/// 가마의 옆구리에서 쉬는 바가지의 위까지.
fn tap(room: usize, n: usize, k: usize, high: f32) -> [Vec3; 2] {
    let side = PANS[n].signum();
    let y = high + TAP.z;
    let from = AXIS[room] + Vec3::new(-TAP.x, y + 0.25, -side * (TAP.y + 0.35 * k as f32));
    let rest = at(room, n, reach(k, 0.0), y);
    [from, rest + (from - rest).with_y(0.0).normalize() * 0.35]
}

/// 매단 등. `hook`이 고리다.
fn lantern(out: &mut Vec<Instance>, hook: Vec3, turn: Quat) {
    put(out, LampRound, hook, turn, Vec3::splat(3.4));
    out.push(instance(LampRoundPane, hook, turn, Vec3::splat(3.4), (hex(0xffb060) * 1.8).extend(1.0), GLOW));
}

/// 멎어 있는 틀. 두 접시와 바가지만 빠졌다.
fn frame(out: &mut Vec<Instance>, room: usize) {
    for n in 0..2 {
        set(out, ScaRack, room, n, Vec2::ZERO, 0.0);
        set(out, ScaScreen, room, n, Vec2::ZERO.with_y(2.28), 0.0);
        // 톱니 기둥을 벽에 문 들보에 매단 등 둘. 접시의 등 뒤에서 벽과 사슬을 비춘다.
        for y in [9.14, 16.54] {
            lantern(out, at(room, n, Vec2::new(4.1, 0.0), y), turn(PANS[n]));
        }
        // 막이의 안쪽 기둥에 건 등 둘. 접시가 지나는 자리의 옆이다.
        for y in LAMPS {
            let hook = at(room, n, Vec2::new(-2.95, 2.3), y);
            beam(out, at(room, n, Vec2::new(-2.4, 2.3), y - 0.35), hook + Vec3::Y * 0.06, 0.2);
            lantern(out, hook, turn(PANS[n]));
        }
        set(out, ScaSill, room, n, Vec2::ZERO.with_y(-2.6), LOW + 0.03);
        set(out, ScaSill, room, n, Vec2::ZERO.with_y(2.6), TOP + 0.03);
    }
    // 목표 문의 홍예 양옆에 건 등
    for a in [172.0, 188.0] {
        let hook = spot(room, 20.1, a, TOP + 3.55);
        beam(out, spot(room, 21.2, a, TOP + 3.6), hook + Vec3::Y * 0.05, 0.2);
        lantern(out, hook, turn(a));
    }
    for (k, [a, y]) in WINDOWS.into_iter().enumerate() {
        let at = |z: f32, up: f32| spot(room, 20.86, a, y + up) + turn(a) * Vec3::Z * z;
        put(out, ScaWindow, at(0.0, 0.0), turn(a), Vec3::ONE);
        for n in 0..8u32 {
            // 칸마다 때가 낀 만큼 다르게 밝다.
            let light = 0.45 + 0.6 * random(n * 7 + k as u32 * 31 + 1201);
            let pane = at((n % 2) as f32 * 0.57 - 0.285, 0.33 + 0.58 * (n / 2) as f32);
            out.push(instance(Box, pane, turn(a), Vec3::new(0.02, 0.56, 0.55), (hex(0xa9bccb) * light).extend(1.0), GLOW));
        }
    }
    put(out, ScaFurnace, AXIS[room], turn(180.0), Vec3::ONE);
    // 가마 속의 벌건 벽
    hot(out, Cylinder, AXIS[room] + Vec3::new(-17.95, 9.2, 0.0), Quat::from_rotation_z(-FRAC_PI_2), Vec3::new(2.1, 0.01, 1.56), 0.72);
}

/// 움직이는 것: 접시와 손잡이와 두 사슬과 네 바가지. `wound`는 두 태엽이 감은 만큼(m)이다.
fn machine(out: &mut Vec<Instance>, room: usize, pans: [f32; 2], wound: [f32; 2], ladles: [[(Ladle, f32); 2]; 2]) {
    for n in 0..2 {
        let (y, base) = (pans[n], turn(PANS[n]));
        set(out, ScaPan, room, n, Vec2::ZERO, y);
        lantern(out, at(room, n, HANGS.truncate().with_y(0.0), y + HANGS.y), base);
        // 손잡이는 축을 보고 돌아, 멎은 화면에서 감는 것이 원으로 보인다. 뒤의 톱니가 함께 돈다.
        let wind = base * Quat::from_rotation_y(FRAC_PI_2);
        put(out, BelKey, at(room, n, Vec2::X * KEY, y), wind, Vec3::ONE);
        put(out, BelWheel, at(room, n, Vec2::X * (KEY + 0.34), y + 1.0), wind * Quat::from_rotation_z(-wound[n] * 5.0), Vec3::splat(0.5));
        put(out, BelCrank, at(room, n, Vec2::X * KEY, y + 1.0), wind * Quat::from_rotation_z(-wound[n] * 5.0), Vec3::ONE);
        // 늘 쥐던 데라 놋쇠와 쇠가 닳아 빛난다.
        out.iter_mut().rev().take(2).for_each(|i| i.color *= Vec3::splat(1.8).extend(1.0));
        // 내 손잡이의 사슬은 등판을 지나 올라 문 위를 건너 짝의 접시로 간다.
        let sheave = |n: usize, tang: f32| at(room, n, Vec2::new(SHEAVE.x, tang * SHEAVE.y), SHEAVE.z);
        let (near, far) = (sheave(n, -1.0), sheave(1 - n, 1.0));
        let drum = at(room, n, Vec2::new(KEY + 0.34, -0.5), y + 1.0);
        let through = at(room, n, Vec2::new(SHEAVE.x, -0.85), y + 1.3);
        devices::cord(out, CordChain, drum, through, 1.5);
        devices::cord(out, CordChain, through, near, 1.5);
        let over = Vec3::Y * (0.30 + 0.12 * n as f32);
        devices::cord(out, CordChain, near + over, far + over, 1.5);
        devices::cord(out, CordChain, at(room, 1 - n, Vec2::new(SHEAVE.x, 0.85), pans[1 - n] + 4.5), far, 1.5);
        let across = far - near;
        let facing = Quat::from_rotation_y((-across.z).atan2(across.x));
        for at in [near, far] {
            put(out, BelWheel, at, facing * Quat::from_rotation_z(-wound[n] / 0.34), Vec3::splat(0.34));
        }
        for k in 0..2 {
            let (ladle, t) = ladles[n][k];
            let part = ladle.part(t);
            let tip = at(room, n, reach(k, part), LADLES[k]);
            let hinge = at(room, n, HINGE, LADLES[k]);
            let way = (tip - hinge).normalize();
            let yaw = Quat::from_rotation_y((-way.z).atan2(way.x));
            put(out, if k == 0 { ScaArm } else { ScaArmB }, hinge + Vec3::Y * ARM, yaw, Vec3::ONE);
            // 다 들어와서 기울고, 비우고 나서 바로 선다. 비스듬히 매달려 흔들린다.
            let past = ladle.phase as f32 + t - (sim::belfry::scale::FILL + sim::belfry::scale::SWING) as f32;
            let tip_over = if ladle.out { (past / 8.0).clamp(0.0, 1.0) * ((sim::belfry::scale::POUR as f32 + 6.0 - past) / 10.0).clamp(0.0, 1.0) } else { 0.0 };
            let lean = tip_over * 1.25 + if ladle.out && part < 1.0 { 0.10 * (past * 0.12).sin() } else { 0.0 };
            let rot = yaw * Quat::from_rotation_z(lean);
            let pivot = Vec3::Y * 0.10;
            let body = tip + pivot - rot * pivot;
            put(out, ScaLadle, body, rot, Vec3::ONE);
            let full = level(&ladle, t);
            if full > 0.0 {
                hot(out, ScaMelt, body + rot * Vec3::Y * (-0.28 + 0.52 * full), rot, Vec3::new(0.29 + 0.09 * full, 1.0, 0.29 + 0.09 * full), 0.85);
            }
        }
    }
}

/// 바가지에 찬 쇳물(0..1).
fn level(ladle: &Ladle, t: f32) -> f32 {
    use sim::belfry::scale::{FILL, POUR, SWING, TURN};
    let past = ladle.phase as f32 + t;
    let fill = (past / (FILL as f32 * 0.8)).clamp(0.0, 1.0);
    if ladle.out {
        1.0 - ((past - (FILL + SWING) as f32) / POUR as f32).clamp(0.0, 1.0)
    } else if past > FILL as f32 {
        // 접시가 막아 들어가지 못한 바가지는 도로 홈통 밑에 쏟아 비운다.
        1.0 - ((past - (TURN - 40) as f32) / 30.0).clamp(0.0, 1.0)
    } else {
        fill
    }
}

/// 이 방의 길과 장치가 멎은 모습. 탑의 다섯 방(`room`)에 저마다 한 번씩 그려, 이웃 방에서도 보인다. 제 방에서 움직이는 것은 `room`이 제 방이면 빼고 `scene`에서 그린다.
pub fn still(out: &mut Vec<Instance>, room: usize) {
    // 첫 층의 회랑은 현관에서 아직 성하다. 그것은 현관이 그린다. 현관의 층계참과 겹치는 데에서 두 겉이 다투지 않게 조금 띄운다.
    if room != PORCH {
        let from = out.len();
        lanes(out, room, &LANES[..2]);
        out[from..].iter_mut().for_each(|i| i.model.w_axis.y += 0.015);
    }
    // 문 앞은 벽까지 닿는 마루다.
    for a in [163.2, mirror(163.2)] {
        put(out, BelDeck, spot(room, 0.0, 0.0, TOP), turn(a), Vec3::ONE);
    }
    frame(out, room);
    streams(out, room, 0.0, true);
    if room != SCALE {
        let pans = [if room == PORCH { LOW } else { TOP }; 2];
        machine(out, room, pans, [0.0; 2], Default::default());
    }
}

/// 그린 때의 두 접시 높이.
fn heights(world: &World, t: f32) -> Option<[f32; 2]> {
    let floor = world.level.floor.as_ref().filter(|_| world.place() == Place::Belfry && world.room() == Some(SCALE))?;
    Some(floor.belfry.scale.pans.map(|n| floor.sets.get(n).map_or(LOW, |s| LOW + (TOP - LOW) * (s.was + (s.value - s.was) * t))))
}

/// 이 방에 매단 등의 빛. 화면이 가까운 열 개만 켜므로 붙어 있는 등은 하나로 친다. 접시의 것은 함께 오르내린다.
pub fn lights(world: &World, t: f32) -> impl Iterator<Item = Lamp> {
    let glow = |at: Vec3, radius: f32, power: f32| Lamp { at, radius, color: Vec3::new(1.0, 0.68, 0.36) * power, seed: at.x + at.z };
    heights(world, t).into_iter().flat_map(move |pans| {
        let own = [0, 1].into_iter().flat_map(move |n| [
            glow(at(SCALE, n, Vec2::X * 0.9, pans[n] + 1.9), 10.0, 30.0),
            glow(at(SCALE, n, Vec2::new(-2.95, 1.6), 10.9), 11.0, 18.0),
            glow(at(SCALE, n, Vec2::new(3.4, 0.0), 13.0), 14.0, 24.0),
        ]);
        own.chain([glow(spot(SCALE, 18.6, 180.0, TOP + 3.2), 14.0, 44.0)])
    })
}

/// 매 프레임 그리는 장치.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let Some(floor) = &world.level.floor else { return };
    let works = &floor.belfry.scale;
    let Some(pans) = heights(world, t) else { return };
    machine(out, SCALE, pans, works.wound, works.ladles.map(|both| both.map(|l| (l, t))));
    streams(out, SCALE, time, false);
    // 가마의 불
    for (k, z) in [-0.45, 0.0, 0.42].into_iter().enumerate() {
        worn::fire(out, AXIS[SCALE] + Vec3::new(-17.5, 8.35, z), 0.95 + 0.25 * (k % 2) as f32, 1.0, time, 71 + k as u32 * 5);
    }
    for k in 0..14u32 {
        let life = (time * 0.35 + random(k + 811)).fract();
        let from = AXIS[SCALE] + Vec3::new(-16.9 + 1.2 * life, 9.6 + 3.0 * life, (random(k + 817) - 0.5) * 1.6 + (time + k as f32).sin() * 0.2);
        fx::sprite(out, from, 0.05, (hex(0xff9a40), 1.0 - life), (0, 0.0, 0.0));
    }
    for n in 0..2 {
        for (k, ladle) in works.ladles[n].iter().enumerate() {
            let past = ladle.phase as f32 + t;
            // 홈통에서 바가지로 떨어지는 쇳물
            if past < sim::belfry::scale::FILL as f32 * 0.8 {
                let [_, lip] = tap(SCALE, n, k, LADLES[k]);
                let rest = at(SCALE, n, reach(k, 0.0), LADLES[k] - 0.2 + 0.4 * level(ladle, t));
                let mid = lip.lerp(rest, 0.55).with_y(lip.y - 0.12);
                pour(out, lip, mid, 0.11, time);
                pour(out, mid, rest, 0.09, time);
            }
            drips(out, n, k, ladle, past, pans[n]);
            if ladle.pours() {
                let off = reach(k, 1.0);
                let lip = off + (HINGE - off).normalize() * 0.42;
                let foot = at(SCALE, n, lip, pans[n] + 0.02);
                pour(out, at(SCALE, n, lip, LADLES[k] - 0.05), foot, 0.12, time);
                let spread = ((past - (sim::belfry::scale::FILL + sim::belfry::scale::SWING) as f32) / 14.0).clamp(0.0, 1.0);
                pool(out, foot, spread.sqrt(), 0.85);
            } else if ladle.out && past >= (sim::belfry::scale::FILL + sim::belfry::scale::SWING) as f32 {
                // 널에 남아 식는 얼룩
                let cool = 1.0 - (past - (sim::belfry::scale::FILL + sim::belfry::scale::SWING + sim::belfry::scale::POUR) as f32) / sim::belfry::scale::SWING as f32;
                let off = reach(k, 1.0);
                let foot = at(SCALE, n, off + (HINGE - off).normalize() * 0.42, pans[n] + 0.02);
                pool(out, foot, cool.max(0.0).sqrt(), 0.85 * cool.max(0.0));
            } else if ladle.out {
                // 부을 자리가 미리 벌겋게 비친다.
                let off = reach(k, 1.0);
                fx::sprite(out, at(SCALE, n, reach(k, ladle.part(t)), LADLES[k] - DEEP), 1.6, (hex(0xff7a28), 0.35), (0, 0.0, 0.0));
                fx::floor(out, at(SCALE, n, off, pans[n] + 0.03), 2.6, (hex(0xff5a1c), 0.55 * ladle.part(t)), (0, 0.0));
            }
        }
    }
}

/// 널 틈으로 새어 우물 바닥까지 떨어지는 쇳물 방울. 떨어지며 잘아지고 검붉게 식는다.
fn drips(out: &mut Vec<Instance>, n: usize, k: usize, ladle: &Ladle, past: f32, pan: f32) {
    use sim::belfry::scale::{FILL, POUR, SWING};
    let since = past - (FILL + SWING) as f32;
    if !ladle.out || since < 0.0 {
        return;
    }
    let off = reach(k, 1.0);
    let foot = off + (HINGE - off).normalize() * 0.42;
    for j in 0..46u32 {
        let luck = |i: u32| random(j * 13 + i + n as u32 * 700 + k as u32 * 300 + 4400);
        let age = (since - 3.0 - (POUR as f32 + 8.0) * luck(0)) / 60.0;
        let fall = 4.9 * age * age;
        let y = pan - 0.32 - fall;
        if age < 0.0 || y < 0.05 {
            continue;
        }
        // 널 사이의 틈은 회랑을 가로질러 났다.
        let gap = (luck(1) * 4.0).floor() * 0.36 - 0.54;
        let at = at(SCALE, n, foot + Vec2::new((luck(2) - 0.5) * 1.5, gap + (luck(3) - 0.5) * 0.05), y);
        let part = (age / 1.2).min(1.0);
        let wide = (0.030 + 0.045 * luck(4) * luck(4)) * (1.0 - 0.6 * part);
        hot(out, Ball, at, Quat::IDENTITY, Vec3::new(wide, wide * (1.3 + 5.0 * age), wide), 0.95 * (1.0 - part).powf(0.8) + 0.05);
    }
}

/// 널에 튀어 번진 쇳물. 한 장의 둥근 판으로 보이지 않게 크고 작은 웅덩이로 흩는다. `size`가 0이면 다 식었다.
fn pool(out: &mut Vec<Instance>, foot: Vec3, size: f32, heat: f32) {
    for k in 0..11u32 {
        let luck = |n: u32| random(k * 17 + n + 923);
        let far = if k == 0 { 0.0 } else { 0.25 + 0.95 * luck(0) };
        let at = foot + Quat::from_rotation_y(k as f32 * 2.4) * Vec3::X * far * size + Vec3::Y * 0.002 * k as f32;
        let wide = (0.42 - 0.26 * far) * (0.6 + 0.8 * luck(1)) * size;
        if wide > 0.01 {
            hot(out, ScaMelt, at, Quat::from_rotation_y(luck(2) * TAU), Vec3::new(wide * 1.4, 1.0, wide * 0.8), heat * (0.8 + 0.2 * luck(3)));
        }
    }
}

/// 떨어지는 쇳물 줄기.
fn pour(out: &mut Vec<Instance>, from: Vec3, to: Vec3, thick: f32, time: f32) {
    let way = to - from;
    if way.length() < 0.02 {
        return;
    }
    let wide = thick * (1.0 + 0.15 * (time * 31.0).sin());
    hot(out, Cylinder, from.midpoint(to), Quat::from_rotation_arc(Vec3::Y, way.normalize()), Vec3::new(wide, way.length(), wide), 0.95);
}

/// `Event::Cue(8 * 방 + n)`의 소리.
pub const SOUNDS: [super::Sound; 8] = [
    // 톱니가 한 칸 걸린다.
    (0.28, &[Note::new(&IRON, 0.0, 0.07, 420.0, 330.0, 0.8), Note::new(&WOOD, 0.01, 0.06, 210.0, 150.0, 0.6)]),
    // 멈춤쇠에 걸려 사슬이 팽팽해진다.
    (0.45, &[Note::new(&IRON, 0.0, 0.22, 190.0, 150.0, 1.0), Note::new(&TAIKO, 0.0, 0.20, 95.0, 62.0, 0.9), Note::new(&IRON, 0.07, 0.10, 520.0, 460.0, 0.35)]),
    // 바가지의 팔이 삐걱이며 돌아 들어온다.
    (0.40, &[Note::new(&WOOD, 0.0, 0.12, 170.0, 240.0, 0.8), Note::new(&WOOD, 0.22, 0.12, 180.0, 260.0, 0.7), Note::new(&IRON, 0.40, 0.16, 300.0, 260.0, 0.45)]),
    // 쇳물이 쏟아져 널을 지진다.
    (0.50, &[Note::new(&HISS, 0.0, 0.55, 1500.0, 500.0, 1.0), Note::new(&TAIKO, 0.02, 0.4, 72.0, 48.0, 0.8), Note::new(&HISS, 0.35, 0.4, 3000.0, 1100.0, 0.5)]),
    // 접시가 덜컥 내려앉는다.
    (0.60, &[Note::new(&TAIKO, 0.0, 0.35, 110.0, 50.0, 1.3), Note::new(&IRON, 0.02, 0.25, 230.0, 160.0, 0.9), Note::new(&WOOD, 0.12, 0.10, 260.0, 150.0, 0.8)]),
    // 끝까지 올라 회랑에 맞물린다.
    (0.50, &[Note::new(&WOOD, 0.0, 0.12, 200.0, 140.0, 1.0), Note::new(&IRON, 0.05, 0.25, 260.0, 240.0, 0.8), Note::new(&IRON, 0.18, 0.25, 390.0, 370.0, 0.5)]),
    // 오르지 못하는 접시의 헛도는 태엽
    (0.30, &[Note::new(&IRON, 0.0, 0.06, 300.0, 260.0, 0.7), Note::new(&IRON, 0.09, 0.06, 280.0, 240.0, 0.6), Note::new(&WOOD, 0.10, 0.06, 190.0, 150.0, 0.5)]),
    super::QUIET,
];

/// `Event::Cue(8 * 방 + n)`이 난 자리에 피는 빛. `n`은 0에서 7까지다.
pub fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    match n {
        1 | 6 => fx::sparks(out, at, age, (8, 2.6), seed),
        3 => {
            fx::sparks(out, at + Vec3::Y * 0.15, age, (26, 5.0), seed);
            (0..5).for_each(|k| {
                let p = age / 40.0 - 0.06 * k as f32;
                if (0.0..1.0).contains(&p) {
                    fx::puff(out, at + Quat::from_rotation_y(k as f32 * TAU / 5.0) * Vec3::X * 0.6 + Vec3::Y * (0.3 + 1.6 * p), 0.9, hex(0x6a5a50), (seed.wrapping_add(k), p));
                }
            });
        }
        4 | 5 => (0..8).filter(|_| age < 36.0).for_each(|k| {
            let way = Quat::from_rotation_y(k as f32 * TAU / 8.0 + 0.3) * Vec3::X;
            fx::puff(out, at + way * (1.6 + age * 0.02) - Vec3::Y * 0.1, 0.6, hex(0x57483a), (seed.wrapping_add(k), age / 36.0));
        }),
        _ => {}
    }
}

/// 사람이 디디는 이 방의 모형. 발밑에 그림이 있는지 재는 시험이 읽는다.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[ScaSill];

/// 길이 지나지만 `decor`와 `still`에 발판이 없는 자리. 일부러 끊은 데와 `scene`이 그리는 움직이는 발판이다.
#[cfg(test)]
pub fn bare(p: Vec3) -> bool {
    let a = between(polar(SCALE, p)[1], 0.0);
    a > LANES[0][1] - 0.5 && a < LANES[1][0] + 0.5 && p.y < 7.1 || (LANES[1][1]..LANES[2][0]).contains(&a) && (polar(SCALE, p)[0] - LANE).abs() < 1.0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 바가지와 팔은 들어올 수 있을 때 접시의 바닥과 덮개에 닿지 않고, 막이와 기둥도 지나지 않는다.
    #[test]
    fn ladles_swing_clear() {
        for k in 0..2 {
            for part in (0..=40).map(|p| p as f32 / 40.0) {
                let off = reach(k, part);
                // 막이는 접시에서 오르는 쪽으로 2.2에 선다. 팔은 그 안쪽에서만 돈다.
                assert!(off.y < 2.5 && (off.y < 1.7 || off.x < HINGE.x), "{k} {part} {off}");
            }
        }
        let still = Ladle::default();
        assert_eq!((still.part(30.0), level(&still, 0.0)), (0.0, 0.0));
    }
}
