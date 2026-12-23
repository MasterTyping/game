//! 바람의 정원과 안뜰, 모리의 상점, 보스 팔랑.

mod wall;
mod yard;

use glam::{Quat, Vec3};
use sim::boss::{Boss, Prop, PropKind};
use sim::garden::{BLOW, SPANS, act};
use sim::level::Level;
use std::f32::consts::FRAC_PI_2;

use crate::models::{glare, DARK, Rig, Theme, WHITE, hex, theme};
use crate::render::{GLOW, GRASS, Instance, PLAIN, STONE, TERRAIN, WOOD};
use crate::rooms;
use crate::shapes::Shape::*;

mod maze;
mod meadow;
mod mill;
mod tree;

const LEAVES: [u32; 3] = [0x4f9e3c, 0x5fae45, 0x3f8f58];
const PETALS: [u32; 3] = [0xff8fb0, 0xf7f4ff, 0xffd84a];

pub const THEME: Theme = Theme {
    floor: (TERRAIN, 0x8fbe62),
    wall: (STONE, 0xffe6c2),
    hedge: (TERRAIN, 0x5f9a4c),
    trim: 0xffe6c2,
    cloths: [0xb07cff, 0xf0596a, 0x2fb5d8, 0x3fbf6b, 0xf2b632],
    green: true,
};

pub fn decor(out: &mut Vec<Instance>, level: &Level) {
    rooms::dress(out, level, &THEME);
    tree::decor(out, level, SPANS[1][0]);
    meadow::decor(out, level, SPANS[2][0]);
    maze::decor(out, level, SPANS[3][0]);
    mill::decor(out, level, SPANS[4][0]);
    yard::decor(out, level, SPANS[0][0]);
    wall::decor(out, level, SPANS[5][0]);
}

/// 공용 장식이 풀을 깔지 않는 깊은 자리의 풀과 둘레의 잎. `top`은 윗면의 가운데다.
fn turf(rig: &mut Rig, top: Vec3, wide: f32, deep: f32) {
    rig.material = TERRAIN;
    rig.turned(Box, top - Vec3::Y * 0.1, Quat::IDENTITY, Vec3::new(wide * 2.0 + 0.1, 0.24, deep * 2.0 + 0.1), hex(THEME.floor.1));
    rig.material = GRASS;
    let round = ((wide + deep) * 3.6) as u32;
    for i in 0..round {
        let turn = i as f32 / round as f32 * std::f32::consts::TAU;
        let way = Vec3::new(turn.sin() * wide, 0.0, turn.cos() * deep);
        let edge = way / (way.x.abs() / wide).max(way.z.abs() / deep);
        rig.turned(Bush, top + edge - Vec3::Y * 0.3, Quat::from_rotation_y(i as f32), Vec3::new(0.9, 0.7, 0.9), hex(LEAVES[i as usize % 3]));
    }
}

/// 다가가면 켜지는 것의 모습. 번호는 `sim::garden`의 미로(60부터)와 풍차(80부터)의 것이다.
pub fn lock(out: &mut Vec<Instance>, group: usize, at: Vec3, on: bool, time: f32) {
    let spin = Quat::from_rotation_y(time * 1.6);
    match group {
        // 반쪽 열쇠. 미로의 것은 바닥 밑에 있으므로 새장 위로 올려 그린다.
        61 | 81 if !on => {
            let at = at.with_y(at.y.max(3.6) + (time * 2.0).sin() * 0.12);
            let mut rig = Rig { material: GLOW, ..Rig::new(out, at, spin) };
            rig.turned(Key, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(1.5), Vec3::splat(1.6));
        }
        // 뜰의 등불. 위에서 보므로 지붕을 덮지 않는다.
        63..=66 => {
            let mut rig = Rig::new(out, at.with_y(0.0), Quat::IDENTITY);
            rig.part(Cylinder, [0.0, 0.12, 0.0], [1.3, 0.24, 1.3], 0x9a8f86);
            rig.part(Cylinder, [0.0, 1.2, 0.0], [0.22, 2.2, 0.22], 0x5a4030);
            rig.part(Ring, [0.0, 2.6, 0.0], [1.0, 1.0, 1.0], 0xf2b632);
            if on {
                rig.material = GLOW;
                rig.part(Ring, [0.0, 0.1, 0.0], [2.6, 0.5, 2.6], 0xffd98a);
            }
            rig.part(Ball, [0.0, 2.8, 0.0], [1.3; 3], if on { 0xffd98a } else { 0x6f7a88 });
        }
        // 방의 끝을 알리는 바람개비. 문을 가리지 않게 옆에 서고, 다다르면 돈다.
        60 | 80 => {
            let mut rig = Rig::new(out, Vec3::new(at.x, 0.0, -3.5), Quat::IDENTITY);
            rig.part(Cylinder, [0.0, 1.3, 0.0], [0.18, 2.6, 0.18], 0x8a5a34);
            rig.turned(Pinwheel, Vec3::new(0.0, 2.7, 0.15), Quat::from_rotation_z(if on { time * 9.0 } else { 0.0 }), Vec3::splat(1.1), Vec3::ONE);
        }
        _ => {}
    }
}

/// 모리의 상점. 천막 밑에 물건을 늘어놓고, 짐과 등불과 깔개로 방을 채운다.
pub fn shop(out: &mut Vec<Instance>) {
    let mut rig = Rig::new(out, Vec3::new(19.4, 0.0, 0.0), Quat::IDENTITY);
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
    let mut rig = Rig { material: WOOD, ..Rig::new(out, Vec3::ZERO, Quat::IDENTITY) };
    // 판자 바닥과 깔개
    for i in 0..10 {
        rig.part(Box, [1.0 + i as f32 * 2.0, 0.02, -1.25], [2.0, 0.06, 11.4], [0xc98f4e, 0xbd8245][i % 2]);
    }
    rig.material = PLAIN;
    for (n, wide) in [6.4, 5.4, 4.2, 2.6].into_iter().enumerate() {
        rig.part(Cylinder, [11.0, 0.06 + n as f32 * 0.015, 1.0], [wide * 1.6, 0.02, wide], [0x8a3f5c, 0xf2b632, 0xb0506e, 0xffe6c2][n]);
    }
    // 북쪽 벽의 선반과 병
    for (x, y) in [(5.4, 5.6), (18.4, 3.0), (18.4, 5.0)] {
        rig.part(Box, [x, y, -6.6], [2.6, 0.14, 0.8], 0x8a5a34);
        for i in 0..4 {
            let color = [0xf0596a, 0x6fd0f0, 0xf2b632, 0x7dd87d][(i + x as usize) % 4];
            rig.part(Cylinder, [x - 0.9 + i as f32 * 0.6, y + 0.36, -6.6], [0.34, 0.55, 0.34], color);
            rig.part(Ball, [x - 0.9 + i as f32 * 0.6, y + 0.72, -6.6], [0.2; 3], 0x8a5a34);
        }
    }
    // 천장에서 드리운 등불
    for x in [3.4, 10.0, 16.6] {
        rig.material = PLAIN;
        rig.part(Cylinder, [x, 7.6, -1.0], [0.05, 2.6, 0.05], 0x5a4030);
        rig.part(Cone, [x, 6.4, -1.0], [0.9, 0.5, 0.9], 0x8a5a34);
        rig.material = GLOW;
        rig.part(Ball, [x, 6.0, -1.0], [0.55; 3], 0xffd98a);
    }
}

/// 가운데 분수와 층마다 다른 문 앞의 길.
pub fn hub(out: &mut Vec<Instance>, level: &Level) {
    let floor = level.floor.as_ref().expect("성의 층이다");
    let mut rig = Rig { material: STONE, ..Rig::new(out, Vec3::new(18.0, 0.0, 4.4), Quat::IDENTITY) };
    rig.turned(Ring, Vec3::Y * 0.2, Quat::IDENTITY, Vec3::new(4.2, 3.4, 4.2), Vec3::ONE);
    rig.turned(Cylinder, Vec3::Y * 0.8, Quat::IDENTITY, Vec3::new(0.6, 1.6, 0.6), Vec3::ONE);
    rig.material = PLAIN;
    rig.part(Cylinder, [0.0, 0.18, 0.0], [3.6, 0.12, 3.6], 0x6fd0f0);
    rig.part(Cylinder, [0.0, 1.6, 0.0], [1.6, 0.2, 1.6], 0x9fe4f7);
    for door in floor.doors.iter().filter(|d| d.to != sim::castle::Place::Shop) {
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

/// 바람개비 허수아비 팔랑.
pub fn boss(out: &mut Vec<Instance>, b: &Boss, at: Vec3, time: f32) {
    if b.act == act::GALE && (20..BLOW.end).contains(&b.ticks) && b.dazed == 0 {
        gale(out, b, time);
    }
    let turn = Quat::from_rotation_arc(Vec3::NEG_Z, b.facing);
    let dazed = b.dazed > 0;
    let lean = if b.act == act::STOMP { 0.0 } else { (time * 3.0).sin() * 0.12 };
    // 비틀거리면 앞으로 꺾이고 바람개비가 멎는다.
    let bow = if dazed { Quat::from_rotation_x(-0.45) * Quat::from_rotation_z(0.25) } else { Quat::IDENTITY };
    let mut rig = Rig::new(out, at, turn * bow * Quat::from_rotation_z(lean));
    let lit = b.flash > 21;
    let c = |color: u32| if lit { 0xffffff } else { color };
    rig.material = if lit { GLOW } else { PLAIN };
    rig.turned(Palang, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, glare(lit));
    // 부채와 바람 공격 앞에는 바람개비가 빠르게 돈다.
    let speed = if dazed { 0.0 } else if matches!(b.act, act::FAN | act::WALL | act::GALE) { 16.0 } else { 4.0 };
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
