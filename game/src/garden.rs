//! 바람의 정원과 안뜰, 두 곳에 있는 모리의 상점, 보스 팔랑.

use glam::{Quat, Vec3};
use sim::boss::{Boss, Hazard, Prop, PropKind, TWISTER_HEIGHT};
use sim::castle::Floor;
use sim::garden::{BLOW, FAN_GAP, LANE_HALF, act, aimed, fan, lane};
use std::f32::consts::{FRAC_PI_2, TAU};

use crate::models::{glare, DARK, Rig, Theme, WHITE, hex, theme};
use crate::fx::DANGER;
use crate::render::{GLOW, Instance, PLAIN, STONE, TERRAIN};
use crate::shapes::Shape::*;

pub const THEME: Theme = Theme {
    floor: (TERRAIN, 0x8fbe62),
    wall: (STONE, 0xffe6c2),
    hedge: (TERRAIN, 0x5f9a4c),
    trim: 0xffe6c2,
    cloths: [0xb07cff, 0xf0596a, 0x2fb5d8, 0x3fbf6b, 0xf2b632],
    green: true,
};

pub fn decor(out: &mut Vec<Instance>, _: &Floor) {
    stall(out);
}

fn stall(out: &mut Vec<Instance>) {
    let mut rig = Rig::new(out, Vec3::ZERO, Quat::IDENTITY);
    rig.part(Box, [-7.2, 3.6, -5.6], [9.5, 0.15, 2.8], 0xf0596a);
    for i in 0..5 {
        rig.part(Box, [-11.0 + i as f32 * 1.9, 3.62, -5.6], [0.95, 0.17, 2.82], WHITE);
    }
    for x in [-11.7, -2.7] {
        rig.part(Cylinder, [x, 1.8, -4.4], [0.2, 3.6, 0.2], 0x8a5a34);
    }
    for (shape, x, z, turn) in [(Suitcase, -13.2, -4.6, 0.5), (Armchair, -7.3, -5.6, 3.4), (Backpack, -1.7, -5.6, 2.8)] {
        rig.turned(shape, Vec3::new(x, 0.0, z), Quat::from_rotation_y(turn), Vec3::splat(1.4), Vec3::ONE);
    }
}

/// 가운데 분수와 층마다 다른 문 앞의 길.
pub fn hub(out: &mut Vec<Instance>, floor: &Floor) {
    stall(out);
    let mut rig = Rig { material: STONE, ..Rig::new(out, Vec3::new(18.0, 0.0, 4.4), Quat::IDENTITY) };
    rig.turned(Ring, Vec3::Y * 0.2, Quat::IDENTITY, Vec3::new(4.2, 3.4, 4.2), Vec3::ONE);
    rig.turned(Cylinder, Vec3::Y * 0.8, Quat::IDENTITY, Vec3::new(0.6, 1.6, 0.6), Vec3::ONE);
    rig.material = PLAIN;
    rig.part(Cylinder, [0.0, 0.18, 0.0], [3.6, 0.12, 3.6], 0x6fd0f0);
    rig.part(Cylinder, [0.0, 1.6, 0.0], [1.6, 0.2, 1.6], 0x9fe4f7);
    for door in &floor.doors {
        let mut rig = Rig { material: STONE, ..Rig::new(out, door.pos, Quat::IDENTITY) };
        for (i, z) in [0.3, 1.6, 2.8].into_iter().enumerate() {
            rig.part(Cylinder, [0.2 * (i as f32 - 1.0), 0.03, z], [1.5 - i as f32 * 0.2, 0.08, 1.0], 0xf3e3c2);
        }
        rig.material = PLAIN;
        for side in [-1.9, 1.9] {
            rig.part(Cylinder, [side, 0.8, -0.2], [0.18, 1.6, 0.18], 0x8a5a34);
            rig.part(Ball, [side, 1.8, -0.2], [0.5; 3], theme(door.to).cloths[1]);
        }
    }
}

/// 보스가 만든 물건. 생길 때 자라나고 사라지기 전에 줄어든다.
pub fn prop(out: &mut Vec<Instance>, p: &Prop, at: Vec3, time: f32) {
    let grown = (p.ticks as f32 / 15.0).min((p.life - p.ticks) as f32 / 40.0).clamp(0.05, 1.0);
    if p.kind == PropKind::Bale {
        // 바람에 밀리면 구르고, 날아가는 동안에는 빙글빙글 돈다.
        let roll = if p.flung.is_some() { time * 14.0 } else { -at.x / p.size };
        let mut rig = Rig::new(out, at, Quat::from_rotation_y(0.35) * Quat::from_rotation_z(roll));
        let lying = Quat::from_rotation_x(FRAC_PI_2);
        let wide = p.size * 2.0 * grown;
        rig.turned(Cylinder, Vec3::ZERO, lying, Vec3::new(wide, wide * 0.95, wide), hex(0xe9b93f));
        for side in [-1.0, 1.0] {
            // 양쪽 면의 말린 결과 붉은 끈
            for (n, size) in [0.98, 0.62, 0.28].into_iter().enumerate() {
                rig.turned(Ring, Vec3::Z * side * wide * 0.475, lying, Vec3::new(wide * size, wide * 0.3, wide * size), hex([0xc98f24, 0xb97f1e, 0xa86f1a][n]));
            }
            rig.turned(Cylinder, Vec3::Z * side * wide * 0.24, lying, Vec3::new(wide * 1.03, wide * 0.09, wide * 1.03), hex(0xe8505b));
        }
        return;
    }
    let mut rig = Rig::new(out, at, Quat::IDENTITY);
    let up = grown;
    rig.part(Cylinder, [0.0, -at.y / 2.0, -0.12], [0.2, at.y * up, 0.2], 0x8a5a34);
    rig.part(Cylinder, [0.0, 0.08 - at.y, -0.12], [1.3 * up, 0.16, 1.3 * up], 0xb98a4e);
    // 멈추면 잿빛으로 고개를 떨구고, 다시 돌기 전에는 떤다.
    let (turn, color) = match p.down {
        0 => (Quat::from_rotation_z(time * 9.0), Vec3::ONE),
        left => (Quat::from_rotation_x(0.35) * Quat::from_rotation_z(if left < 60 { (time * 25.0).sin() * 0.15 } else { 0.0 }), Vec3::splat(0.3)),
    };
    rig.turned(Pinwheel, Vec3::ZERO, turn, Vec3::splat(p.size * up), color);
    if p.down == 0 {
        // 보스를 도는 고리와 같은 빛깔로 지키는 장치임을 알린다.
        rig.material = GLOW;
        let wide = p.size * 2.9 * up;
        rig.turned(Ring, Vec3::NEG_Z * 0.1, Quat::from_rotation_x(FRAC_PI_2), Vec3::new(wide, 0.8, wide), hex(0xcdb8ff));
    }
}

/// 무대를 가로지르는 바람 줄기와 나뭇잎. 바람이 세지기 전에는 느리고 성기게 보인다.
fn gale(out: &mut Vec<Instance>, b: &Boss, time: f32) {
    const LONG: f32 = 25.0;
    let strong = BLOW.contains(&b.ticks);
    let count = if strong { 48 } else { 24 };
    let mut rig = Rig::new(out, b.home.with_y(0.0) + Vec3::X * -15.0, Quat::IDENTITY);
    for n in 0..count {
        let seed = n as f32 * 0.618;
        let along = (time * if strong { 0.75 } else { 0.35 } + seed).fract();
        let x = if b.facing.x > 0.0 { along } else { 1.0 - along } * LONG;
        let at = Vec3::new(x, 0.3 + (seed * 7.3).fract() * 3.0, (seed * 3.7).fract() * 13.0 - 6.5);
        if n % 2 == 0 {
            rig.material = GLOW;
            // 머리가 굵은 줄기라 멈춘 화면에서도 부는 쪽이 보인다.
            let head = Quat::from_rotation_z(-b.facing.x.signum() * FRAC_PI_2);
            let long = if strong { 2.4 } else { 1.2 };
            rig.turned(Box, at - b.facing * long / 2.0, Quat::IDENTITY, Vec3::new(long, 0.05, 0.05), hex(0xe8fbff));
            rig.turned(Cone, at, head, Vec3::new(0.26, 0.5, 0.26), hex(0xe8fbff));
        } else {
            rig.material = PLAIN;
            let spin = Quat::from_rotation_y(time * 5.0 + seed) * Quat::from_rotation_x(time * 7.0 + seed);
            rig.turned(Petal, at, spin, Vec3::splat(0.75), hex([0x7fc94a, 0xf2b632][n / 2 % 2]));
        }
    }
}

/// 바닥에 미리 그리는 자리. 낮게 달려올 길과 부채가 날아갈 줄이다.
pub fn omen(out: &mut Vec<Instance>, b: &Boss, at: Vec3, time: f32) {
    let mut rig = Rig { material: GLOW, ..Rig::new(out, at.with_y(0.05), Quat::IDENTITY) };
    if let Some(left) = lane(b) {
        // 땅에 선 사람의 가운데가 이 띠에 들면 맞는다. 화살표가 달릴 쪽으로 흐른다.
        let (ahead, long) = (b.facing, left + LANE_HALF * 2.0);
        rig.turned(Box, ahead * left / 2.0, Quat::IDENTITY, Vec3::new(long, 0.02, LANE_HALF * 2.0), hex(DANGER) * 0.35);
        for side in [-1.0, 1.0] {
            rig.turned(Box, ahead * left / 2.0 + Vec3::Z * side * (LANE_HALF - 0.06), Quat::IDENTITY, Vec3::new(long, 0.05, 0.12), hex(DANGER));
        }
        for n in 0..(left / 2.5) as u32 {
            let x = (n as f32 + (time * 1.5).fract()) * 2.5;
            for side in [-1.0, 1.0] {
                rig.turned(Box, ahead * x + Vec3::new(0.0, 0.02, side * 0.35), Quat::from_rotation_y(side * b.facing.x * 0.8), Vec3::new(1.0, 0.03, 0.2), hex(DANGER));
            }
        }
    }
    if aimed(b) {
        let shots = fan(b.level);
        for n in 0..shots {
            let way = Quat::from_rotation_y((n as f32 - (shots - 1) as f32 / 2.0) * FAN_GAP) * b.facing;
            rig.turned(Box, way * 5.5, Quat::from_rotation_arc(Vec3::X, way), Vec3::new(8.0, 0.02, 0.14), hex(DANGER));
        }
    }
}

/// 떠도는 회오리. 자라는 동안은 가늘고, 바닥의 테가 맞는 자리다. 앞의 화살표가 갈 쪽이다.
pub fn twister(out: &mut Vec<Instance>, h: &Hazard, at: Vec3, time: f32) {
    let grown = (h.ticks as f32 / h.wait as f32).min(1.0).min((h.life - h.ticks) as f32 / 20.0);
    let mut rig = Rig::new(out, at, Quat::IDENTITY);
    for n in 0..9 {
        let up = n as f32 / 8.0;
        let wide = h.size * (0.5 + 1.7 * up) * grown;
        let sway = Quat::from_rotation_y(time * 5.0 + up * 4.0) * Vec3::X * 0.2 * (1.0 - up);
        rig.material = GLOW;
        rig.turned(Ring, sway + Vec3::Y * (0.15 + up * (TWISTER_HEIGHT - 0.4) * grown), Quat::from_rotation_y(time * 6.0 + up * 2.0) * Quat::from_rotation_z(0.2), Vec3::new(wide, 0.7, wide), hex([0xe8fbff, 0xbfe9d8][n % 2]));
        rig.material = PLAIN;
        let turn = Quat::from_rotation_y(-time * 9.0 + n as f32 * TAU / 3.5);
        rig.turned(Petal, sway + turn * Vec3::X * wide / 2.0 + Vec3::Y * (0.3 + up * 2.8 * grown), turn * Quat::from_rotation_x(time * 7.0), Vec3::splat(0.6 * grown), hex([0x7fc94a, 0xf2b632][n % 2]));
    }
    rig.material = GLOW;
    rig.turned(Ring, Vec3::Y * 0.05, Quat::IDENTITY, Vec3::new(h.size * 2.4, 0.5, h.size * 2.4), hex(DANGER));
    let way = h.way.normalize_or(Vec3::X);
    for (step, wide) in [(1.7, 0.5), (2.3, 0.36), (2.8, 0.24)] {
        rig.turned(Box, way * step + Vec3::Y * 0.05, Quat::from_rotation_arc(Vec3::X, way), Vec3::new(0.22, 0.03, wide), hex(DANGER));
    }
}

/// 바람개비 허수아비 팔랑.
pub fn boss(out: &mut Vec<Instance>, b: &Boss, at: Vec3, time: f32) {
    if b.act == act::GALE && (20..BLOW.end).contains(&b.ticks) && b.dazed == 0 {
        gale(out, b, time);
    }
    let turn = Quat::from_rotation_arc(Vec3::NEG_Z, b.facing);
    let dazed = b.dazed > 0;
    let lean = if b.act == act::SWOOP { 0.0 } else { (time * 3.0).sin() * 0.12 };
    // 비틀거리면 앞으로 꺾이고 바람개비가 멎는다.
    let bow = if dazed { Quat::from_rotation_x(-0.45) * Quat::from_rotation_z(0.25) } else { Quat::IDENTITY };
    let mut rig = Rig::new(out, at, turn * bow * Quat::from_rotation_z(lean));
    let lit = b.flash > 21;
    let c = |color: u32| if lit { 0xffffff } else { color };
    rig.material = if lit { GLOW } else { PLAIN };
    rig.turned(Palang, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, glare(lit));
    // 부채와 바람 공격 앞에는 바람개비가 빠르게 돈다.
    let speed = if dazed { 0.0 } else if matches!(b.act, act::FAN | act::TWISTER | act::GALE) { 16.0 } else { 4.0 };
    for side in [-1.0, 1.0] {
        rig.turned(Pinwheel, Vec3::new(side * 1.75, 0.1, -0.25), Quat::from_rotation_z(time * speed * side), Vec3::ONE, glare(lit));
    }
    for side in [-0.26, 0.26] {
        rig.part(Ball, [side, 1.13, -0.58], [0.24, 0.3, 0.14], DARK);
        rig.part(Ball, [side - 0.04, 1.2, -0.645], [0.08, 0.09, 0.04], WHITE);
        let brow = if b.rage() { side.signum() * 0.5 } else { -side.signum() * 0.2 };
        rig.turned(Box, Vec3::new(side, 1.36, -0.57), Quat::from_rotation_z(brow), Vec3::new(0.34, 0.08, 0.08), hex(c(0x5a3a22)));
    }
}
