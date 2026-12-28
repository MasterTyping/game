//! "너새의 지붕"의 장치에 붙는 빛과 먼지. 모형은 부르는 쪽이 고르고, 여기서는 불과 자국만 얹는다. 다른 층의 네온빛 표시는 쓰지 않는다.

use std::f32::consts::{PI, TAU};

use glam::{Quat, Vec3};
use sim::castle::Floor;
use sim::level::Gate;
use sim::{DT, World};

use crate::devices::{self, kindled};
use crate::fx;
use crate::models::{Rig, hex, instance, random};
use crate::render::{Instance, PLAIN};
use crate::shapes::Shape::{self, *};

const FIRE: u32 = 0xffac58;
/// 비에 젖은 마당에서 이는 먼지. 제 빛이 없는 그림이라 어둡게 적어야 둘레와 어울린다.
const DUST: [u32; 2] = [0x5c554b, 0x4a453f];

/// 심지에 붙은 불과 둘레에 번지는 빛, 가끔 오르는 불티. `lit`은 0~1이다.
pub fn fire(out: &mut Vec<Instance>, at: Vec3, size: f32, lit: f32, time: f32, seed: u32) {
    if lit <= 0.0 {
        return;
    }
    // 불은 늘 조금 떨리고 이따금 크게 눕는다.
    let waver = 0.90 + 0.06 * (time * 9.0 + seed as f32).sin() * (time * 3.7).sin() + 0.04 * (time * 23.0).sin();
    fx::flame(out, at, size * lit * waver, 0.95, seed);
    let heart = at + Vec3::Y * size * 0.35;
    fx::sprite(out, heart, size * 4.6, (hex(FIRE), 0.30 * lit * waver), (0, 0.0, 0.0));
    devices::motes(out, heart, size * 0.35, hex(FIRE), time * 0.7, seed, 2);
}

/// 매단 등불. `at`은 불이 앉는 자리이고, 모형은 거기를 원점으로 삼아 `size`배로 그린다. `lit`이 0이면 식은 등이다.
pub fn lantern(out: &mut Vec<Instance>, shape: Shape, at: Vec3, turn: Quat, (size, lit): (f32, f32), time: f32, seed: u32) {
    out.push(instance(shape, at, turn, Vec3::splat(size), Vec3::ONE.extend(1.0), PLAIN));
    fire(out, at - Vec3::Y * 0.22 * size, 0.62 * size, lit, time, seed);
}

/// 능력이 깃든 등불. 휘어 세운 장대 끝에서 느리게 흔들리고 바닥에 빛이 고인다.
pub fn keepsake(out: &mut Vec<Instance>, (lamp, pole): (Shape, Shape), at: Vec3, foot: f32, time: f32) {
    let (from, tip) = (Vec3::new(at.x - 0.8, foot, at.z - 0.4), at + Vec3::Y * 1.05);
    let way = tip - from;
    // 장대의 모형은 길이가 4다.
    let thin = Vec3::new(0.38, way.length() / 4.0, 0.38);
    out.push(instance(pole, from, Quat::from_rotation_arc(Vec3::Y, way.normalize()), thin, Vec3::ONE.extend(1.0), PLAIN));
    let sway = Quat::from_rotation_x((time * 1.3).sin() * 0.05) * Quat::from_rotation_z((time * 1.7).sin() * 0.07);
    let hang = tip - Vec3::Y * 0.12;
    let at = hang + sway * (at - hang);
    devices::cord(out, CordRope, at + sway * Vec3::Y * 0.42, hang, 0.4);
    lantern(out, lamp, at, sway, (0.46, 1.0), time, 17);
    fx::sprite(out, at, 3.4, (hex(FIRE), 0.22), (0, 0.0, 0.0));
    fx::floor(out, at.with_y(foot + 0.05), 4.8, (hex(FIRE), 0.13 + 0.015 * (time * 5.0).sin()), (3, 0.0));
    devices::motes(out, at, 0.55, hex(FIRE), time, 71, 5);
}

/// 등불의 불이 두 사람에게 옮겨 간 순간. `age`는 틱이다.
pub fn kindle(out: &mut Vec<Instance>, at: Vec3, age: f32, seed: u32) {
    const LAST: f32 = 78.0;
    if age >= LAST {
        return;
    }
    let p = age / LAST;
    let glow = (age / 8.0).min(1.0) * (1.0 - p).powi(2);
    fx::sprite(out, at, 2.6 + 1.6 * p, (hex(FIRE), 0.38 * glow), (0, 0.0, 0.0));
    fx::floor(out, at - Vec3::Y * 1.33, 6.0 + 2.0 * p, (hex(FIRE), 0.28 * glow), (3, 0.0));
    fx::sparks(out, at, age, (16, 2.6), seed);
    for i in 0..26 {
        let luck = |k: u32| random(seed.wrapping_add(i * 7 + k));
        let own = p * (1.0 + 0.5 * luck(0));
        if own < 1.0 {
            // 소용돌이 대신 더운 바람을 타고 제각기 떠오른다.
            let side = Quat::from_rotation_y(luck(1) * TAU + own * 1.6) * Vec3::X * (0.2 + 1.3 * luck(2) * own.sqrt());
            let spot = at + side + Vec3::Y * (own * (1.2 + 2.0 * luck(3)) - 0.3);
            fx::sprite(out, spot, 0.10 + 0.14 * luck(4), (hex(FIRE), (1.0 - own) * (0.6 + 0.4 * (age * 0.4 + luck(5) * TAU).sin())), (1, luck(6), 0.0));
        }
    }
    for i in 0..3 {
        fx::puff(out, at + Vec3::Y * (0.3 + 1.3 * p) + Vec3::X * (i as f32 - 1.0) * 0.25, 0.9, hex(DUST[1]), (seed + i, p));
    }
}

/// 밟는 판. `body`는 함께 꺼지는 모형들이고, `gem`이 있으면 그 홈에 잿불처럼 빛깔이 남는다. 없어도 바닥에 번지는 빛으로 짝을 알아본다.
pub fn plate(rig: &mut Rig, body: &[Shape], gem: Option<Shape>, down: f32, color: Vec3, time: f32) {
    let sink = Vec3::Y * (0.10 - 0.10 * down);
    for &shape in body {
        rig.turned(shape, sink, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    }
    let (at, seed) = (rig.at, rig.at.x as i32 as u32);
    let breath = 0.5 + 0.5 * (time * 1.1 + at.x).sin();
    // 짝의 빛깔은 옅게만 남기고 잿불빛으로 누른다.
    let glow = kindled(color).lerp(hex(FIRE), 0.65);
    if let Some(gem) = gem {
        devices::inlay(rig, gem, sink, Quat::IDENTITY, Vec3::ONE, color, 0.34 + 0.10 * breath + 0.42 * down);
    }
    fx::floor(rig.out, at + Vec3::Y * 0.26, 3.6, (glow, 0.05 + 0.02 * breath + 0.03 * down), (3, 0.0));
    devices::motes(rig.out, at + Vec3::Y * 0.15, 0.95, glow, time * 0.6, seed, if down > 0.5 { 5 } else { 2 });
}

/// 닿으면 도는 권양기. `foot`에 `stand`가 서고, `axle`(발에서 잰 자리)에 앞을 보는 `wheel`이 `turned`라디안만큼 돌아 있다. 돌리기 전에는 손잡이 곁의 작은 불빛이 부른다.
pub fn winch(out: &mut Vec<Instance>, (stand, wheel): (Shape, Shape), (foot, turn): (Vec3, Quat), (axle, size): (Vec3, f32), (turned, on): (f32, bool), time: f32) {
    let mut rig = Rig::new(out, foot, turn);
    rig.turned(stand, Vec3::ZERO, Quat::IDENTITY, Vec3::new(1.0, (axle.y + 0.35) / 4.0, 1.0), Vec3::ONE);
    // 바퀴의 모형은 땅에 닿은 데가 원점이라 굴대가 0.74 위에 있다.
    let spin = Quat::from_rotation_z(turned);
    rig.turned(wheel, axle - spin * Vec3::Y * 0.74 * size, spin, Vec3::splat(size), Vec3::ONE);
    if !on {
        let at = foot + turn * axle;
        fx::sprite(rig.out, at, 1.9, (hex(FIRE), 0.16 + 0.05 * (time * 2.0).sin()), (0, 0.0, 0.0));
        devices::motes(rig.out, at - Vec3::Y * 0.3, 0.45, hex(FIRE), time * 0.7, foot.x as i32 as u32, 3);
    }
}

/// 이정표인 돌 등롱. 닿기 전에는 심지에 불씨만 남아 있고, `age`틱 전에 켜졌으면 화창에 불이 앉는다.
pub fn shrine(out: &mut Vec<Instance>, at: Vec3, age: Option<f32>, time: f32, seed: u32) {
    const SIZE: f32 = 1.5;
    out.push(instance(VilShrine, at, Quat::from_rotation_y(at.x), Vec3::splat(SIZE), Vec3::ONE.extend(1.0), PLAIN));
    let heart = at + Vec3::Y * 0.52 * SIZE;
    let Some(age) = age else {
        return fx::sprite(out, heart, 0.6, (hex(0xff8a3a), 0.40 + 0.12 * (time * 2.3).sin()), (0, 0.0, 0.0));
    };
    let lit = 1.0 - (1.0 - (age / 20.0).min(1.0)).powi(3);
    let flash = 1.0 + 1.1 * (-age / 9.0).exp();
    fire(out, heart - Vec3::Y * 0.12, 0.42 * flash.min(1.6), lit, time, seed);
    fx::sprite(out, heart, 2.6 * lit * flash, (hex(FIRE), 0.30), (0, 0.0, 0.0));
    fx::floor(out, at + Vec3::Y * 0.05, 4.6, (hex(FIRE), 0.16 * lit), (3, 0.0));
}

/// 두레박. 밧줄은 도르래를 아는 `roof::scene`이 맨다. 모형은 윗면이 원점이고 반폭이 1.3이다.
pub fn bucket(out: &mut Vec<Instance>, shape: Shape, b: &sim::level::Block) {
    out.push(instance(shape, b.center + Vec3::Y * b.half.y, b.rot, Vec3::new(b.half.x / 1.3, 1.0, b.half.z / 1.3), Vec3::ONE.extend(1.0), PLAIN));
}

/// 끌려 오는 다리에서 떨어지는 먼지와 나뭇조각.
pub fn gate_dust(out: &mut Vec<Instance>, g: &Gate, half: Vec3) {
    let stir = (g.t * PI).sin().sqrt();
    for i in 0..6 {
        let seed = g.block as u32 * 61 + i;
        let luck = |k: u32| random(seed + k * 100);
        let life = (g.t * 1.6 + luck(0)).fract();
        let edge = Vec3::new((luck(1) - 0.5) * 2.0 * half.x, -half.y, (luck(2) - 0.5) * 2.0 * half.z);
        let spot = g.spot() + edge - Vec3::Y * life * 0.9 + Vec3::X * life * 0.4;
        fx::sprite(out, spot, (0.7 + 0.9 * luck(3)) * (0.6 + 0.6 * life), (hex(DUST[i as usize % 2]), 0.9 * stir * (life * PI).sin()), (11, luck(4), life));
        // 부스러진 널 조각은 구르며 곧장 떨어진다.
        let fall = (g.t * 2.2 + luck(5)).fract();
        let chip = g.spot() + edge.with_z(edge.z * 0.95) - Vec3::Y * 5.0 * fall * fall;
        let turn = Quat::from_rotation_y(luck(6) * TAU) * Quat::from_rotation_z(luck(7) * TAU + fall * 9.0);
        let size = Vec3::new(0.05 + 0.10 * luck(8), 0.012, 0.025) * stir * (1.0 - fall.powi(4));
        if size.min_element() > 1e-4 {
            out.push(instance(Box, chip, turn, size, (hex(0x6b5238) * (0.6 + 0.6 * luck(9))).extend(1.0), PLAIN));
        }
    }
}

/// 그물에 얹힌 바람을 타고 천천히 내려앉는 잎. 사람 곁에서만 보인다.
pub fn leaves(out: &mut Vec<Instance>, world: &World, floor: &Floor, time: f32) {
    const STEP: f32 = 4.0;
    for (net, p) in floor.nets.iter().flat_map(|n| world.players.iter().flatten().map(move |p| (n, p))) {
        if !(0.0..15.0).contains(&(p.pos.y - net.top)) {
            continue;
        }
        let cell = (p.pos / STEP).floor();
        for n in 0..25 {
            let (x, z) = (cell.x + (n % 5) as f32 - 2.0, cell.z + (n / 5) as f32 - 2.0);
            let middle = Vec3::new((x + 0.5) * STEP, net.top, (z + 0.5) * STEP);
            let near = ((9.0 - (p.pos - middle).with_y(0.0).length()) / 3.0).min(1.0);
            // 둘이 함께 있을 때 같은 잎을 두 번 그리지 않는다.
            let mine = world.players.iter().flatten().min_by(|a, b| a.pos.distance(middle).total_cmp(&b.pos.distance(middle))).is_some_and(|o| std::ptr::eq(o, p));
            if near > 0.0 && mine {
                leaf(out, middle, (3.0, STEP * 0.4), near, time, (x as i32 * 73 + z as i32 * 179) as u32);
            }
        }
    }
}

/// `foot`의 `high` 위에서 갈지자로 흔들리며 내려와 사라지는 잎 하나.
pub fn leaf(out: &mut Vec<Instance>, foot: Vec3, (high, wide): (f32, f32), near: f32, time: f32, seed: u32) {
    let luck = |k: u32| random(seed.wrapping_mul(31).wrapping_add(k));
    // 1초에 반 미터쯤 떨어진다.
    let p = (time * (0.45 + 0.25 * luck(0)) / high + luck(1)).fract();
    let swing = time * (1.1 + 0.5 * luck(2)) + luck(3) * TAU;
    let at = foot + Vec3::new((luck(4) - 0.5) * 2.0 * wide + swing.sin() * 0.45, (1.0 - p) * high, (luck(5) - 0.5) * 2.0 * wide + (swing * 0.7).cos() * 0.3);
    // 흔들리는 쪽으로 기울고, 끝에서 뒤집힌다.
    let turn = Quat::from_rotation_y(luck(6) * TAU + time * 0.25) * Quat::from_rotation_z(swing.cos() * 0.8) * Quat::from_rotation_x((swing * 0.7).sin() * 0.5);
    let size = (0.20 + 0.10 * luck(7)) * near * ((p * PI).sin() * 5.0).min(1.0);
    if size > 0.01 {
        out.push(instance(WindLeaf, at, turn, Vec3::splat(size), hex([0x7a5a34, 0x6a6238, 0x8a4f2c, 0x5c4a34][(luck(8) * 4.0) as usize % 4]).extend(1.0), PLAIN));
    }
}

/// 닳은 금속 동전. 제 빛을 내지 않고 등불과 하늘만 받는다.
pub fn coin(out: &mut Vec<Instance>, at: Vec3, time: f32) {
    let turn = Quat::from_rotation_y(time * 1.2 + at.x);
    out.push(instance(Coin, at + Vec3::Y * (time * 1.4 + at.x).sin() * 0.04, turn, Vec3::splat(0.52), Vec3::new(0.74, 0.62, 0.46).extend(1.0), PLAIN));
}

/// `ticks`만큼 켜진 바퀴가 돌아간 각. 한 바퀴 반을 돌고 멎는다.
pub fn cranked(ticks: f32) -> f32 {
    let p = (ticks * DT / 1.6).clamp(0.0, 1.0);
    (1.0 - (1.0 - p).powi(3)) * 1.5 * TAU
}
