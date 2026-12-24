//! 시작 화면의 배경. 달밤의 구름 위에 뜬 벽돌 성.

use glam::{Quat, Vec2, Vec3, Vec4, vec4};
use sim::rpg::Element;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::forms;
use crate::fx::sprite;
use crate::models::{DARK, Rig, hex, instance, random};
use crate::render::{BUBBLE, CLIFF, CRYSTAL, FOV_Y, GLOW, Instance, PLAIN, SKY, STONE, TERRAIN, WOOD};
use crate::shapes::Shape::*;

const ELEMENTS: [Element; 4] = [Element::Earth, Element::Wind, Element::Fire, Element::Water];

/// 주황빛 도는 갈색 벽돌.
const WALL: u32 = 0xb0683f;
const TRIM: u32 = 0x6a4433;
const ROOF: u32 = 0x3a3346;
const COPPER: u32 = 0x8a3a26;
const VIOLET: u32 = 0x4c3068;
const GOLD: u32 = 0xc08a35;
const LIT: u32 = 0xffa63c;
const HEDGE: u32 = 0x3d4a34;
const WATER: u32 = 0x24465c;
const GRASS: u32 = 0x6c7050;
const BONE: u32 = 0xa89a88;
const CROW: u32 = 0x08070a;

/// 벽에 걸린 횃불의 자리와 빛이 닿는 거리(m).
pub const TORCHES: [Vec4; 11] = [
    // 성문
    vec4(-3.5, 3.6, 6.3, 11.0),
    vec4(3.5, 3.6, 6.3, 11.0),
    // 앞 성벽
    vec4(-11.3, 3.4, 4.0, 9.0),
    vec4(-18.6, 3.4, 4.0, 9.0),
    vec4(10.4, 3.4, 4.0, 9.0),
    vec4(17.0, 3.4, 4.0, 9.0),
    // 본채
    vec4(-4.1, 7.6, -1.2, 10.0),
    vec4(4.1, 7.6, -1.2, 10.0),
    vec4(0.0, 16.9, -2.2, 9.0),
    // 화덕과 시계판
    vec4(-14.5, 6.2, 3.6, 10.0),
    vec4(-14.5, 16.6, 3.6, 10.0),
];

/// 성벽 안쪽 마당의 높이.
const COURT: f32 = 4.5;
const CLOCK: Vec3 = Vec3::new(-14.5, COURT, -2.0);
const DOME: Vec3 = Vec3::new(14.5, COURT + 2.6, -3.4);
const DOME_WIDE: f32 = 13.0;
/// 공주가 갇힌 유리구슬.
const GLOBE: Vec3 = Vec3::new(0.0, 27.2, -6.0);
/// 앞뜰의 큰 바람개비. 땅에서의 높이가 y다.
const WHEELS: [(Vec3, f32); 4] = [
    (Vec3::new(-11.5, 4.4, 9.5), 2.1),
    (Vec3::new(-18.5, 3.3, 8.0), 1.4),
    (Vec3::new(10.5, 4.0, 9.8), 1.8),
    (Vec3::new(-6.4, 3.0, 12.4), 1.3),
];
/// 뾰족지붕의 탑: 발, 반지름, 벽 높이, 지붕 높이, 지붕 색.
const TOWERS: [([f32; 3], f32, f32, f32, u32); 11] = [
    // 성문 양옆
    ([-3.5, 0.0, 4.2], 1.5, 8.0, 3.6, ROOF),
    ([3.5, 0.0, 4.2], 1.5, 8.0, 3.6, ROOF),
    // 앞 성벽의 모서리
    ([-21.5, -0.5, 2.0], 1.9, 8.4, 4.4, ROOF),
    ([21.5, -0.5, 2.0], 1.9, 8.4, 4.4, ROOF),
    // 본채의 네 귀퉁이
    ([-6.0, COURT, -2.4], 1.25, 10.4, 3.8, ROOF),
    ([6.0, COURT, -2.4], 1.25, 10.4, 3.8, ROOF),
    ([-6.4, COURT, -11.0], 1.6, 14.0, 5.0, ROOF),
    ([6.4, COURT, -11.0], 1.6, 14.0, 5.0, ROOF),
    // 뒤쪽 성벽
    ([-20.5, 0.0, -11.0], 1.7, 13.0, 4.8, ROOF),
    ([20.5, 0.0, -11.0], 1.7, 13.5, 4.8, ROOF),
    // 다리 건너 망루
    ([-27.0, 0.8, -7.0], 1.2, 6.0, 3.2, COPPER),
];

/// 불 켜진 아치 창. `at`은 창 한가운데이고 벽은 +z를 본다.
fn window(rig: &mut Rig, at: Vec3, wide: f32, tall: f32) {
    let front = Quat::from_rotation_x(FRAC_PI_2);
    for (material, color, grow, lift) in [(PLAIN, TRIM, 1.45, 0.0), (GLOW, LIT, 1.0, 0.06)] {
        rig.material = material;
        let wide = wide * grow;
        rig.turned(Box, at + Vec3::Z * lift, Quat::IDENTITY, Vec3::new(wide, tall, 0.16), hex(color));
        rig.turned(Cylinder, at + Vec3::new(0.0, tall / 2.0, lift), front, Vec3::new(wide, 0.16, wide), hex(color));
    }
}

/// 성가퀴를 얹은 벽. `from`과 `to`는 벽 밑의 두 끝이다.
fn wall(rig: &mut Rig, from: Vec3, to: Vec3, tall: f32) {
    let along = to - from;
    let turn = Quat::from_rotation_arc(Vec3::X, along.normalize());
    let middle = from + along / 2.0;
    rig.material = STONE;
    rig.turned(Box, middle + Vec3::Y * tall / 2.0, turn, Vec3::new(along.length(), tall, 1.2), hex(WALL));
    rig.turned(Box, middle + Vec3::Y * tall, turn, Vec3::new(along.length(), 0.45, 1.7), hex(TRIM));
    let count = (along.length() / 1.5) as u32;
    for i in 0..count {
        let at = from + along * (i as f32 + 0.5) / count as f32 + Vec3::Y * (tall + 0.6);
        rig.turned(Box, at, turn, Vec3::new(0.8, 0.9, 1.3), hex(WALL));
    }
}

/// 끝이 살짝 벌어진 뾰족지붕.
fn roof(rig: &mut Rig, foot: Vec3, wide: f32, tall: f32, color: u32) {
    rig.material = PLAIN;
    rig.turned(Cone, foot + Vec3::Y * tall * 0.2, Quat::IDENTITY, Vec3::new(wide * 1.32, tall * 0.4, wide * 1.32), hex(color) * 0.8);
    rig.turned(Cone, foot + Vec3::Y * tall * 0.52, Quat::IDENTITY, Vec3::new(wide, tall * 0.96, wide), hex(color));
    rig.material = GLOW;
    rig.turned(Ball, foot + Vec3::Y * tall, Quat::IDENTITY, Vec3::splat(0.45), hex(GOLD));
}

fn tower(rig: &mut Rig, foot: Vec3, radius: f32, tall: f32, cap: f32, color: u32) {
    let wide = radius * 2.0;
    rig.material = STONE;
    rig.turned(Cylinder, foot + Vec3::Y * tall / 2.0, Quat::IDENTITY, Vec3::new(wide, tall, wide), hex(WALL));
    rig.turned(Cylinder, foot + Vec3::Y * 0.4, Quat::IDENTITY, Vec3::new(wide * 1.15, 0.8, wide * 1.15), hex(TRIM));
    rig.turned(Cylinder, foot + Vec3::Y * (tall - 1.0), Quat::IDENTITY, Vec3::new(wide * 1.22, 2.0, wide * 1.22), hex(WALL));
    rig.turned(Cylinder, foot + Vec3::Y * (tall - 2.1), Quat::IDENTITY, Vec3::new(wide * 1.3, 0.35, wide * 1.3), hex(TRIM));
    window(rig, foot + Vec3::new(0.0, tall - 1.0, radius * 1.22), 0.6, 0.8);
    window(rig, foot + Vec3::new(0.0, tall * 0.55, radius), 0.55, 1.1);
    roof(rig, foot + Vec3::Y * tall, wide * 1.22, cap, color);
}

/// 잎이 다 진 나무.
fn tree(rig: &mut Rig, foot: Vec3, size: f32) {
    rig.material = PLAIN;
    let bark = hex(0x4a3a34);
    let own = Quat::from_rotation_y(foot.x * 3.0);
    let mut limb = |from: Vec3, turn: Quat, long: f32, wide: f32| {
        rig.turned(Cone, foot + own * (from + turn * Vec3::Y * long / 2.0) * size, own * turn, Vec3::new(wide, long, wide) * size, bark);
    };
    limb(Vec3::ZERO, Quat::from_rotation_z(0.08), 1.5, 0.22);
    for (up, around, lean, long) in [(0.5f32, 0.0f32, 0.9, 0.75), (0.62, 2.3, 1.0, 0.7), (0.78, 4.2, 0.8, 0.62), (0.9, 1.2, 0.7, 0.5), (1.02, 3.3, 0.75, 0.42)] {
        let turn = Quat::from_rotation_y(around) * Quat::from_rotation_z(lean);
        let from = Vec3::new(-up * 0.08, up, 0.0);
        limb(from, turn, long, 0.10);
        // 가지 끝에서 갈라진 잔가지
        limb(from + turn * Vec3::Y * long * 0.5, turn * Quat::from_rotation_z(-0.8), long * 0.5, 0.05);
    }
}

/// 풀이 덮인 땅과 그 밑의 바위.
fn island(rig: &mut Rig) {
    rig.material = TERRAIN;
    for (x, y, z, wide, deep) in [(0.0, 0.0, -1.0, 52.0, 30.0), (-13.0, -0.25, 6.0, 26.0, 19.0), (13.0, -0.2, 6.0, 27.0, 19.0), (0.0, -0.1, 9.0, 22.0, 17.0)] {
        rig.turned(Cylinder, Vec3::new(x, y - 1.3, z), Quat::IDENTITY, Vec3::new(wide, 2.6, deep), hex(GRASS));
    }
    rig.material = CLIFF;
    let flip = Quat::from_rotation_x(PI);
    for (x, z, wide, deep, drop) in [
        (0.0, -1.0, 40.0, 26.0, 12.0),
        (-14.0, 4.0, 23.0, 18.0, 10.0),
        (14.0, 4.0, 24.0, 18.0, 11.0),
        (2.0, 8.0, 20.0, 15.0, 10.5),
        (-21.0, -1.0, 11.0, 14.0, 7.5),
        (21.0, -1.0, 11.0, 14.0, 6.5),
        (-6.0, 7.0, 13.0, 15.0, 11.0),
        (8.0, 6.0, 13.0, 14.0, 11.5),
    ] {
        rig.turned(Cone, Vec3::new(x, -2.2 - drop / 2.0, z), flip * Quat::from_rotation_y(x), Vec3::new(wide, drop, deep), Vec3::splat(1.05));
    }
    // 가장자리에 매달린 모난 바위
    for i in 0..34 {
        let turn = i as f32 / 34.0 * TAU + random(i) * 0.12;
        let inward = 0.72 + random(i + 50) * 0.24;
        let at = Vec3::new(turn.cos() * 25.0 * inward, -3.4 - (1.0 - inward) * 12.0, 1.0 + turn.sin() * 14.0 * inward);
        let size = Vec3::new(4.0 + random(i + 90) * 3.0, 5.0 + random(i + 130) * 4.0, 4.5);
        rig.turned(Rock, at, flip * Quat::from_rotation_y(turn * 3.0), size, Vec3::splat(0.95 + random(i + 170) * 0.2));
    }
}

/// 멀리 떠 있는 작은 섬.
fn islet(rig: &mut Rig, at: Vec3, size: f32) {
    rig.material = TERRAIN;
    rig.turned(Cylinder, at - Vec3::Y * size * 0.1, Quat::IDENTITY, Vec3::new(size, size * 0.2, size * 0.8), hex(GRASS));
    rig.material = CLIFF;
    for (x, wide, drop) in [(0.0, 0.8, 1.5), (-0.24, 0.55, 0.9), (0.26, 0.5, 1.1)] {
        let turn = Quat::from_rotation_x(PI) * Quat::from_rotation_y(at.x + x);
        rig.turned(Rock, at + Vec3::new(x, -0.12 - drop * 0.3, 0.0) * size, turn, Vec3::new(wide, drop, wide) * size, Vec3::ONE);
    }
    tree(rig, at + Vec3::new(-0.2, 0.0, 0.05) * size, size * 0.42);
    tree(rig, at + Vec3::new(0.22, 0.0, -0.1) * size, size * 0.34);
}

/// 달빛에 머리만 드러난 먹구름.
fn cloud(rig: &mut Rig, at: Vec3, size: f32, seed: u32) {
    rig.material = GLOW;
    for i in 0..7 {
        let r = |n: u32| random(seed * 31 + i * 5 + n);
        let x = (i as f32 - 3.0) * 0.25;
        let wide = (0.34 + r(0) * 0.42) * (1.0 - x.abs() * 0.45);
        let offset = Vec3::new(x, wide * 0.3, (r(1) - 0.5) * 0.5) * size;
        let shape = Vec3::new(wide * 1.15, wide * 0.8, wide) * size;
        rig.turned(Ball, at + offset, Quat::IDENTITY, shape, hex([0x15131c, 0x1a1721][i as usize % 2]));
        rig.turned(Ball, at + offset + Vec3::new(0.08, 0.11, 0.05) * wide * size, Quat::IDENTITY, shape * 0.9, hex(0x2b2631));
    }
}

/// 바람의 정원: 울타리, 꽃밭, 분수, 바람개비 기둥.
fn garden(rig: &mut Rig) {
    // 성문으로 가는 길
    rig.material = STONE;
    for i in 0..10 {
        rig.part(Cylinder, [0.0, 0.05, 6.5 + i as f32 * 1.1], [3.2, 0.12, 1.5], TRIM);
    }
    rig.turned(Ring, Vec3::new(0.0, 0.3, 11.2), Quat::IDENTITY, Vec3::new(5.4, 5.0, 5.4), hex(WALL));
    rig.part(Cylinder, [0.0, 1.2, 11.2], [0.7, 2.4, 0.7], WALL);
    rig.part(Cylinder, [0.0, 1.7, 11.2], [2.4, 0.25, 2.4], WALL);
    rig.material = GLOW;
    rig.part(Cylinder, [0.0, 0.4, 11.2], [4.6, 0.14, 4.6], WATER);
    rig.part(Cylinder, [0.0, 1.85, 11.2], [2.1, 0.1, 2.1], WATER);
    // 네모나게 두른 울타리 미로
    for (x, z, wide, deep) in [(-11.5, 9.5, 8.6, 6.6), (-11.5, 9.5, 4.6, 3.2), (10.5, 9.8, 8.0, 6.0), (10.5, 9.8, 4.2, 2.8)] {
        rig.material = PLAIN;
        for side in [-1.0, 1.0] {
            rig.part(Box, [x, 0.6, z + side * deep / 2.0], [wide, 1.2, 0.8], HEDGE);
            rig.part(Box, [x + side * wide / 2.0, 0.6, z], [0.8, 1.2, deep], HEDGE);
        }
        for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            rig.turned(Bush, Vec3::new(x + sx * wide / 2.0, 1.5, z + sz * deep / 2.0), Quat::IDENTITY, Vec3::splat(1.5), hex(0x4a5638));
        }
    }
    // 줄지어 심은 꽃
    for i in 0..64 {
        let (x, z, deep) = [(-11.5, 9.5, 2.4), (10.5, 9.8, 2.2)][i as usize % 2];
        let turn = i as f32 / 64.0 * TAU;
        let at = Vec3::new(x + turn.cos() * 3.1, 0.5, z + turn.sin() * deep);
        let petal = [0x8a2030, 0x9a8f86, 0x6e1626, 0x5a3a78][i as usize / 2 % 4];
        rig.turned(Flower, at, Quat::from_rotation_x(-0.6), Vec3::splat(0.95), hex(petal));
    }
    for (at, size) in WHEELS {
        rig.part(Cylinder, [at.x, at.y / 2.0, at.z], [size * 0.14, at.y, size * 0.14], BONE);
    }
    for (x, z, size) in [
        (-21.0, 6.6, 3.4),
        (-16.6, 12.6, 2.6),
        (-23.0, 3.2, 2.4),
        (16.8, 12.4, 2.6),
        (5.6, 14.6, 1.9),
        (-24.0, -5.0, 3.0),
        (23.6, -5.5, 3.2),
    ] {
        tree(rig, Vec3::new(x, 0.0, z), size);
    }
    // 가장자리를 따라 난 덤불
    for i in 0..40 {
        let turn = 0.15 + i as f32 / 40.0 * (PI - 0.3);
        let at = Vec3::new(turn.cos() * 24.6, 0.1, 1.8 + turn.sin() * 14.4);
        // 물이 떨어지는 자리는 비운다.
        if (at.x - 19.0).abs() > 2.2 {
            rig.turned(Bush, at, Quat::from_rotation_y(turn * 9.0), Vec3::splat(0.9 + random(i + 300) * 0.9), hex([0x3f4a30, 0x4c4a32, 0x35402f][i as usize % 3]));
        }
    }
}

/// 태엽 탑: 큰 시계판과 화덕.
fn clock(rig: &mut Rig) {
    let front = Quat::from_rotation_x(FRAC_PI_2);
    let mut rig = Rig::new(rig.out, CLOCK, Quat::IDENTITY);
    rig.material = STONE;
    rig.part(Box, [0.0, 7.0, 0.0], [7.4, 14.0, 7.4], WALL);
    rig.part(Box, [0.0, 0.6, 0.0], [8.6, 1.2, 8.6], TRIM);
    rig.part(Box, [0.0, 6.2, 0.0], [8.0, 0.5, 8.0], COPPER);
    rig.part(Box, [0.0, 14.0, 0.0], [9.0, 1.0, 9.0], COPPER);
    for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        rig.material = STONE;
        rig.part(Box, [x * 3.7, 7.0, z * 3.7], [1.1, 14.0, 1.1], WALL);
        rig.part(Box, [x * 3.9, 15.2, z * 3.9], [1.3, 1.6, 1.3], WALL);
        roof(&mut rig, Vec3::new(x * 3.9, 16.0, z * 3.9), 1.4, 2.4, COPPER);
    }
    roof(&mut rig, Vec3::Y * 14.5, 7.6, 7.6, COPPER);
    // 시계판
    let face = Vec3::new(0.0, 10.2, 3.75);
    rig.turned(Cylinder, face, front, Vec3::new(6.6, 0.3, 6.6), hex(GOLD));
    rig.material = GLOW;
    rig.turned(Cylinder, face + Vec3::Z * 0.1, front, Vec3::new(5.7, 0.3, 5.7), hex(0xd8b27c));
    rig.material = PLAIN;
    for i in 0..12 {
        let turn = Quat::from_rotation_z(i as f32 * TAU / 12.0);
        let long = if i % 3 == 0 { 0.8 } else { 0.4 };
        rig.turned(Box, face + turn * Vec3::Y * 2.3 + Vec3::Z * 0.28, turn, Vec3::new(0.24, long, 0.08), hex(DARK));
    }
    // 화덕의 불빛이 새는 아치
    for (material, color, wide, lift) in [(STONE, TRIM, 5.0, 0.0), (GLOW, 0xb83a12, 4.0, 0.12), (GLOW, 0xff8a24, 2.4, 0.2)] {
        rig.material = material;
        rig.part(Box, [0.0, 1.6, 3.7 + lift], [wide, 3.2, 0.3], color);
        rig.turned(Cylinder, Vec3::new(0.0, 3.2, 3.7 + lift), front, Vec3::new(wide, 0.3, wide * 0.8), hex(color));
    }
    // 연기 나는 굴뚝
    rig.material = STONE;
    rig.part(Cylinder, [-5.0, 5.0, -1.0], [1.5, 10.0, 1.5], COPPER);
    rig.part(Cylinder, [-5.0, 10.0, -1.0], [2.0, 0.7, 2.0], COPPER);
}

/// 수정 온실: 유리 지붕의 뼈대와 안의 수정.
fn greenhouse(rig: &mut Rig) {
    let foot = DOME.with_y(COURT);
    let radius = DOME_WIDE / 2.0;
    rig.material = STONE;
    rig.turned(Cylinder, foot + Vec3::Y * 1.3, Quat::IDENTITY, Vec3::new(DOME_WIDE + 0.6, 2.6, DOME_WIDE + 0.6), hex(WALL));
    rig.turned(Cylinder, foot + Vec3::Y * 2.6, Quat::IDENTITY, Vec3::new(DOME_WIDE + 1.4, 0.4, DOME_WIDE + 1.4), hex(0x3f6a66));
    // 살은 꼭대기로 모인다.
    rig.material = PLAIN;
    for i in 0..10 {
        let around = Quat::from_rotation_y(i as f32 / 10.0 * TAU);
        for j in 0..6 {
            let up = (j as f32 + 0.5) / 6.0 * FRAC_PI_2;
            let at = around * Vec3::new(up.cos(), up.sin(), 0.0) * radius;
            rig.turned(Box, DOME + at, around * Quat::from_rotation_z(up), Vec3::new(0.2, radius * 0.27, 0.26), hex(BONE));
        }
    }
    for up in [0.42f32, 0.85] {
        let wide = up.cos() * DOME_WIDE * 1.02;
        rig.turned(Ring, DOME + Vec3::Y * up.sin() * radius, Quat::IDENTITY, Vec3::new(wide, 1.6, wide), hex(BONE));
    }
    // 수정: 가운데의 큰 것과 둘레의 작은 것
    rig.material = CRYSTAL;
    for (x, z, tall, lean, color) in [
        (0.0, 0.0, 8.4, 0.0, 0xff8fd0),
        (-2.2, 0.8, 5.6, 0.3, 0x6ff0e6),
        (2.3, 0.6, 6.2, -0.3, 0xa98bff),
        (0.8, 2.6, 3.8, -0.1, 0x7fd4ff),
        (-3.6, 2.2, 3.0, 0.5, 0xff8fd0),
        (3.9, 2.0, 3.2, -0.5, 0x6ff0e6),
    ] {
        rig.turned(Rock, DOME + Vec3::new(x, tall * 0.28 - 0.6, z), Quat::from_rotation_z(lean), Vec3::new(tall * 0.34, tall, tall * 0.34), hex(color) * 0.4);
    }
    rig.turned(Rock, DOME + Vec3::Y * (radius + 1.2), Quat::IDENTITY, Vec3::new(1.2, 3.2, 1.2), hex(0x6ff0e6) * 0.5);
    for (i, x) in [-7.4, -6.4, 6.6, 7.6].into_iter().enumerate() {
        rig.turned(Rock, foot + Vec3::new(x, 1.0, 3.0), Quat::from_rotation_z(-x * 0.04), Vec3::new(1.2, 3.4 - i as f32 % 2.0, 1.2), hex([0xff8fd0, 0x7fd4ff][i % 2]) * 0.4);
    }
    // 못에서 넘쳐 섬 끝까지 가는 물길
    rig.material = GLOW;
    rig.part(Box, [19.0, 0.08, 6.6], [2.4, 0.1, 8.6], WATER);
}

/// 가운데 본채와 심장 탑.
fn keep(rig: &mut Rig) {
    let c = Vec3::new(0.0, 0.0, -6.5);
    rig.material = STONE;
    rig.turned(Box, c + Vec3::Y * 8.7, Quat::IDENTITY, Vec3::new(12.0, 8.4, 9.0), hex(WALL));
    rig.turned(Box, c + Vec3::Y * 14.4, Quat::IDENTITY, Vec3::new(7.6, 4.0, 7.0), hex(WALL));
    for (tall, wide, deep) in [(COURT, 12.0, 8.4), (12.4, 7.6, 4.0)] {
        for side in [-1.0, 1.0] {
            let z = c.z + if tall == COURT { 4.5 } else { 3.5 };
            // 앞면의 성가퀴
            rig.material = STONE;
            for i in 0..3 {
                rig.part(Box, [side * (0.75 + i as f32 * wide / 8.0), tall + deep + 0.5, z - 0.4], [0.85, 1.0, 0.8], WALL);
            }
        }
        rig.part(Box, [0.0, tall + deep, c.z], [wide + 0.7, 0.45, if tall == COURT { 9.7 } else { 7.7 }], TRIM);
    }
    // 큰 장미창과 나란한 창
    let front = Quat::from_rotation_x(FRAC_PI_2);
    let rose = Vec3::new(0.0, 10.6, c.z + 4.55);
    rig.material = PLAIN;
    rig.turned(Cylinder, rose, front, Vec3::new(3.4, 0.2, 3.4), hex(GOLD));
    rig.material = GLOW;
    for i in 0..8 {
        let turn = Quat::from_rotation_z(i as f32 * TAU / 8.0);
        let color = forms::color(Some(ELEMENTS[i % 4]));
        rig.turned(Ball, rose + turn * Vec3::Y * 1.0 + Vec3::Z * 0.12, turn, Vec3::new(0.7, 1.0, 0.12), hex(color));
    }
    rig.turned(Ball, rose + Vec3::Z * 0.15, Quat::IDENTITY, Vec3::new(0.8, 0.8, 0.16), hex(LIT));
    for x in [-3.6, 3.6] {
        window(rig, Vec3::new(x, 10.4, c.z + 4.55), 0.8, 1.7);
    }
    for x in [-2.0, 0.0, 2.0] {
        window(rig, Vec3::new(x, 14.4, c.z + 3.55), 0.8, 1.6);
    }
    // 심장 탑. 꼭대기의 받침이 유리구슬을 떠받친다.
    let up = |y: f32| Vec3::new(0.0, y, GLOBE.z);
    rig.material = STONE;
    rig.turned(Cylinder, up(19.0), Quat::IDENTITY, Vec3::new(4.4, 6.0, 4.4), hex(WALL));
    rig.turned(Cone, up(21.6), Quat::from_rotation_x(PI), Vec3::new(7.2, 3.6, 7.2), hex(TRIM));
    rig.turned(Cylinder, up(23.4), Quat::IDENTITY, Vec3::new(6.6, 0.7, 6.6), hex(VIOLET));
    window(rig, up(18.6) + Vec3::Z * 2.2, 0.8, 2.0);
    rig.material = PLAIN;
    rig.turned(Ring, up(23.8), Quat::IDENTITY, Vec3::new(5.4, 4.0, 5.4), hex(GOLD));
    for i in 0..6 {
        let around = Quat::from_rotation_y(i as f32 / 6.0 * TAU);
        roof(rig, up(23.6) + around * Vec3::X * 3.0, 0.7, 2.4, VIOLET);
    }
    // 구슬 속의 공주. 구슬이 드리운 그늘에 얼굴이 묻히지 않게 빛내고, 앞이 -z라 돌려세운다.
    let mut rig = Rig::new(rig.out, GLOBE - Vec3::Y * 2.9, Quat::from_rotation_y(PI));
    rig.material = GLOW;
    let tall = 3.5;
    rig.turned(Princess, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(tall), Vec3::ONE);
    for side in [-1.0, 1.0] {
        let turn = Quat::from_rotation_y(side * 0.5) * Quat::from_rotation_z(side * 0.6);
        rig.turned(PrincessArm, Vec3::new(side * 0.15, 0.7, 0.0) * tall, turn, Vec3::new(side, 1.0, 1.0) * tall, Vec3::ONE);
        rig.part(Ball, [side * 0.118 * tall, 1.035 * tall, -0.26 * tall], [0.4, 0.58, 0.2], 0x3d1a78);
    }
}

/// 섬을 구름 밑으로 붙들어 맨 굵은 쇠사슬.
fn chains(rig: &mut Rig) {
    rig.material = PLAIN;
    for (from, way) in [(Vec3::new(-23.0, -2.4, 7.0), Vec3::new(-0.42, -0.8, 0.25)), (Vec3::new(23.0, -2.4, 7.0), Vec3::new(0.42, -0.8, 0.25)), (Vec3::new(-8.0, -9.0, 10.0), Vec3::new(-0.16, -1.0, 0.1)), (Vec3::new(9.0, -9.0, 10.0), Vec3::new(0.2, -1.0, 0.1))] {
        let along = Quat::from_rotation_arc(Vec3::Y, way.normalize());
        for i in 0..14 {
            // 고리의 구멍은 위아래로 뚫려 있어 눕힌 뒤 하나씩 엇갈려 돌린다.
            let turn = along * Quat::from_rotation_y(i as f32 * FRAC_PI_2) * Quat::from_rotation_x(FRAC_PI_2);
            rig.turned(Ring, from + way.normalize() * i as f32 * 1.5, turn, Vec3::new(1.3, 2.6, 2.1), hex(0x4a4248));
        }
    }
}

/// 움직이지 않는 성의 전경. 한 번만 만든다.
pub fn scenery() -> Vec<Instance> {
    let mut out = vec![instance(Ball, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(7000.0), Vec4::ONE, SKY)];
    let mut rig = Rig::new(&mut out, Vec3::ZERO, Quat::IDENTITY);
    island(&mut rig);
    // 성벽 안의 높은 마당
    rig.material = STONE;
    rig.part(Box, [0.0, COURT / 2.0, -5.0], [42.0, COURT, 14.0], WALL);
    rig.material = TERRAIN;
    rig.part(Box, [0.0, COURT, -5.0], [41.0, 0.3, 13.6], GRASS);
    wall(&mut rig, Vec3::new(-21.5, 0.0, 2.6), Vec3::new(-3.0, 0.0, 2.6), 5.4);
    wall(&mut rig, Vec3::new(3.0, 0.0, 2.6), Vec3::new(21.5, 0.0, 2.6), 5.4);
    wall(&mut rig, Vec3::new(-20.5, COURT, -11.4), Vec3::new(20.5, COURT, -11.4), 5.0);
    // 탑과 온실을 잇는 구름다리
    for side in [-1.0, 1.0] {
        wall(&mut rig, Vec3::new(side * 6.0, 9.2, -6.0), Vec3::new(side * 11.5, 9.2, -6.0), 1.8);
    }
    // 성문
    let front = Quat::from_rotation_x(FRAC_PI_2);
    rig.material = STONE;
    rig.part(Box, [0.0, 3.6, 3.4], [5.0, 7.2, 2.0], WALL);
    rig.part(Box, [0.0, 7.2, 3.4], [5.4, 0.45, 2.6], TRIM);
    for (material, color, wide, lift) in [(STONE, TRIM, 3.9, 0.0), (WOOD, 0x9a5a34, 3.0, 0.1)] {
        rig.material = material;
        rig.part(Box, [0.0, 1.7, 4.4 + lift], [wide, 3.4, 0.2], color);
        rig.turned(Cylinder, Vec3::new(0.0, 3.4, 4.4 + lift), front, Vec3::new(wide, 0.2, wide), hex(color));
    }
    for (foot, radius, tall, cap, color) in TOWERS {
        tower(&mut rig, foot.into(), radius, tall, cap, color);
    }
    // 네 원소의 깃발. 그늘에서도 제 색이 보이게 빛낸다.
    rig.material = GLOW;
    for (x, element) in [-15.2, -7.4, 7.2, 13.6].into_iter().zip(ELEMENTS) {
        let color = forms::color(Some(element));
        rig.turned(Box, Vec3::new(x, 3.9, 3.3), Quat::IDENTITY, Vec3::new(1.9, 3.0, 0.1), hex(color) * 0.22);
        rig.turned(Cone, Vec3::new(x, 1.95, 3.3), Quat::from_rotation_x(PI), Vec3::new(1.9, 0.9, 0.1), hex(color) * 0.22);
        rig.part(Box, [x, 5.4, 3.35], [2.3, 0.2, 0.2], GOLD);
        rig.part(Ball, [x, 4.0, 3.36], [0.95, 0.95, 0.1], color);
    }
    garden(&mut rig);
    clock(&mut rig);
    greenhouse(&mut rig);
    keep(&mut rig);
    // 망루가 선 작은 섬과 다리
    rig.material = WOOD;
    for i in 0..6 {
        let x = -25.6 + i as f32 * 0.7;
        rig.part(Box, [x, 0.7 - (i as f32 - 2.5).abs() * 0.05, -5.6], [0.62, 0.16, 1.5], 0xc98a55);
    }
    islet(&mut rig, Vec3::new(-28.0, 0.7, -7.5), 6.0);
    for (x, y, z, size) in [(-50.0, 9.0, -44.0, 8.0), (47.0, 15.0, -56.0, 9.0), (66.0, -2.0, -30.0, 8.0), (-76.0, 1.0, -40.0, 11.0), (27.0, 27.0, -94.0, 8.0), (-34.0, 31.0, -98.0, 9.0), (92.0, 16.0, -64.0, 11.0)] {
        islet(&mut rig, Vec3::new(x, y, z), size);
    }
    // 구름 바다. 멀수록 크고 지평선까지 이어진다.
    for i in 0..130 {
        let far = i as f32 / 130.0;
        let z = 16.0 - far * far * 420.0;
        let x = ((i as f32 * 0.618 + random(i + 500) * 0.1).fract() - 0.5) * (190.0 - z * 1.8);
        cloud(&mut rig, Vec3::new(x, -20.0 - random(i + 700) * 5.0, z), 13.0 + far * 34.0 + random(i + 900) * 8.0, i);
    }
    for (i, (x, y, z, size)) in [(-70.0, 30.0, -120.0, 14.0), (78.0, 42.0, -130.0, 18.0), (-120.0, 56.0, -170.0, 22.0), (130.0, 20.0, -150.0, 22.0), (32.0, 8.0, -110.0, 16.0), (-40.0, 4.0, -100.0, 16.0)].into_iter().enumerate() {
        cloud(&mut rig, Vec3::new(x, y, z), size, i as u32);
    }
    chains(&mut rig);
    // 돌 무늬가 어두워 벽돌의 색이 살도록 밝힌다.
    for stone in out.iter_mut().filter(|i| i.material == STONE) {
        stone.color *= Vec3::splat(1.7).extend(1.0);
    }
    out
}

/// 깃발, 구름, 불빛처럼 움직이는 것. 프레임마다 그린다.
pub fn alive(out: &mut Vec<Instance>, time: f32) {
    let front = Quat::from_rotation_x(FRAC_PI_2);
    let mut rig = Rig::new(out, Vec3::ZERO, Quat::IDENTITY);
    // 바람개비의 앞은 -z다.
    for (i, (at, size)) in WHEELS.into_iter().enumerate() {
        let turn = Quat::from_rotation_y(PI) * Quat::from_rotation_z(time * (1.2 + i as f32 * 0.3));
        rig.turned(Pinwheel, at + Vec3::Z * 0.4, turn, Vec3::splat(size), Vec3::splat(0.9));
    }
    // 지붕 끝의 깃발
    for (n, (foot, _, tall, cap, _)) in TOWERS.into_iter().enumerate() {
        let top = Vec3::from(foot) + Vec3::Y * (tall + cap);
        rig.part(Cylinder, [top.x, top.y + 0.7, top.z], [0.1, 1.5, 0.1], BONE);
        for i in 0..4 {
            let x = i as f32 * 0.42 + 0.25;
            let wave = (time * 5.0 - i as f32 * 0.9 + n as f32).sin() * 0.05 * (i + 1) as f32;
            rig.part(Box, [top.x + x, top.y + 1.0 + wave, top.z], [0.44, 0.85 - i as f32 * 0.15, 0.06], [0x9a1f2c, 0x6e1626][n % 2]);
        }
    }
    // 시곗바늘과 톱니바퀴
    let face = CLOCK + Vec3::new(0.0, 10.2, 4.1);
    for (long, thick, speed) in [(2.1, 0.26, 0.5), (1.4, 0.36, 0.5 / 12.0)] {
        let turn = Quat::from_rotation_z(-time * speed - 0.9);
        rig.turned(Box, face + turn * Vec3::Y * long * 0.42, turn, Vec3::new(thick, long, 0.1), hex(DARK));
    }
    rig.turned(Cylinder, face + Vec3::Z * 0.06, front, Vec3::new(0.6, 0.12, 0.6), hex(COPPER));
    for (x, y, z, radius, way, color) in [(-3.7, 4.9, 4.2, 1.5, 1.0, GOLD), (-1.7, 6.0, 4.3, 0.85, -1.76, COPPER), (3.4, 5.0, 4.2, 1.2, -1.2, GOLD)] {
        rig.turned(Gear, CLOCK + Vec3::new(x, y, z), Quat::from_rotation_z(time * 0.6 * way), Vec3::new(radius, radius, 1.0), hex(color));
    }
    rig.material = GLOW;
    for i in 0..7 {
        let age = (time * 0.12 + i as f32 / 7.0).fract();
        let at = CLOCK + Vec3::new(-5.0 - age * 3.0 + (age * 9.0).sin() * 0.3, 10.6 + age * 7.0, -1.0);
        rig.turned(Ball, at, Quat::IDENTITY, Vec3::splat((0.8 + age * 1.8) * (1.0 - age).sqrt()), hex(0x2a2327));
    }
    // 온실의 물이 못을 지나 섬 끝에서 떨어진다.
    falls(&mut rig, Vec3::new(19.0, COURT, 3.4), COURT, 1.9, time);
    falls(&mut rig, Vec3::new(19.0, 0.0, 11.4), 19.0, 2.3, time);
    // 분수
    for i in 0..18 {
        let age = (time * 0.7 + i as f32 / 6.0).fract();
        let out = Quat::from_rotation_y((i / 6) as f32 + i as f32 * TAU / 6.0) * Vec3::X * age * 1.9;
        rig.turned(Ball, Vec3::new(0.0, 2.4 + age * 3.4 - age * age * 5.0, 11.2) + out, Quat::IDENTITY, Vec3::splat(0.34), hex(0x5f8ea6));
    }
    storm(&mut rig, time);
    for i in 0..9 {
        let turn = time * 0.16 + i as f32 * 0.21 + (i % 3) as f32 * 2.1;
        let at = Vec3::new(turn.cos() * 36.0, 20.0 + (i % 3) as f32 * 3.5 + (time * 0.7 + i as f32).sin(), -32.0 + turn.sin() * 14.0);
        bird(&mut rig, at, Quat::from_rotation_y(-turn), (time * 7.0 + i as f32 * 1.3).sin() * 0.6);
    }
    // 횃불. 둘레의 빛무리는 벽에 닿는 빛과 함께 일렁인다.
    for (i, torch) in TORCHES.into_iter().enumerate() {
        let at = torch.truncate();
        let mut rig = Rig::new(out, at, Quat::IDENTITY);
        rig.part(Cylinder, [0.0, -0.75, -0.1], [0.22, 1.0, 0.22], 0x2c2026);
        rig.part(Cylinder, [0.0, -0.3, -0.1], [0.55, 0.25, 0.55], 0x4a4248);
        let beat = 0.85 + 0.15 * (time * 9.0 + i as f32 * 2.4).sin();
        sprite(out, at, 5.0, (hex(0xff8a30), 0.45 * beat), (0, 0.0, 0.0));
        sprite(out, at + Vec3::new(0.0, 0.45, 0.1), 1.9, (Vec3::ONE, beat), (4, 0.0, 0.0));
    }
    // 바람에 날려 오르는 불티
    for i in 0..70 {
        let r = |n: u32| random(i * 7 + n + 2000);
        let age = (time * (0.05 + r(0) * 0.05) + r(1)).fract();
        let at = Vec3::new((r(2) - 0.5) * 56.0 + (time * 0.6 + r(3) * 9.0).sin() * 1.5 + age * 6.0, -4.0 + age * 34.0, 2.0 + r(4) * 16.0);
        sprite(out, at, 0.35 + r(5) * 0.35, (hex(0xff7a28), (age * PI).sin()), (0, 0.0, 0.0));
    }
    // 반투명한 것은 뒤에서부터 그린다.
    out.push(instance(Ball, DOME, Quat::IDENTITY, Vec3::splat(DOME_WIDE), hex(0x5f9092).extend(0.06), BUBBLE));
    out.push(instance(Ball, GLOBE, Quat::IDENTITY, Vec3::splat(7.4), hex(0xe6d4ff).extend(0.06), BUBBLE));
    elements(out, time);
}

/// 위 끝이 `top`인 폭포. 밝은 줄기가 흘러내리고 아래에서 물보라가 인다.
fn falls(rig: &mut Rig, top: Vec3, drop: f32, wide: f32, time: f32) {
    rig.turned(Box, top - Vec3::Y * drop / 2.0, Quat::IDENTITY, Vec3::new(wide, drop, 0.3), hex(WATER));
    for i in 0..(drop * 1.6) as u32 {
        let age = (time * (7.0 / drop) + random(i + 1100)).fract();
        let long = drop * 0.12 + 0.5;
        let at = top + Vec3::new((random(i + 1200) - 0.5) * wide * 0.86, -(long / 2.0 + age * (drop - long)), 0.18);
        rig.turned(Box, at, Quat::IDENTITY, Vec3::new(0.2, long, 0.1), hex(0x5f8ea6));
    }
    for i in 0..8 {
        let puff = 0.8 + 0.3 * (time * 4.0 + i as f32 * 1.7).sin();
        let at = top + Vec3::new((i as f32 / 7.0 - 0.5) * wide * 1.3, -drop + 0.1, 0.4 + (i % 2) as f32 * 0.4);
        rig.turned(Ball, at, Quat::IDENTITY, Vec3::splat(puff * wide * 0.4), hex(0x4a6f86));
    }
}

/// 유리구슬을 휘감은 보랏빛 먹구름. 구슬 앞은 비워 공주가 보이고, 뒤는 어두워 구슬이 도드라진다.
fn storm(rig: &mut Rig, time: f32) {
    rig.material = GLOW;
    for i in 0..60 {
        let r = random(i + 1300);
        let bob = (time * 1.1 + i as f32 * 2.3).sin() * 0.2;
        let at = if i < 28 {
            // 받침을 도는 고리
            let turn = i as f32 / 28.0 * TAU + time * 0.22;
            Vec3::new(turn.cos() * 5.0, bob - 3.9, turn.sin() * 4.0)
        } else {
            // 등 뒤에서 피어오른 구름
            let turn = -0.35 + (i - 28) as f32 / 31.0 * (PI + 0.7);
            let far = [4.4, 1.9][i as usize % 2] + bob;
            Vec3::new(turn.cos() * far * 1.08, turn.sin() * far, -4.6 + r)
        };
        let size = 1.9 + r * 1.6;
        rig.turned(Ball, GLOBE + at, Quat::IDENTITY, Vec3::splat(size), hex(0x1e1236));
        rig.turned(Ball, GLOBE + at + Vec3::new(0.09, 0.16, 0.05) * size, Quat::IDENTITY, Vec3::splat(size * 0.86), hex([0x3a2166, 0x482a7c][i as usize % 2]));
    }
    // 가끔 번개가 친다.
    let beat = (time * 0.45).fract();
    if beat < 0.05 || (0.09..0.13).contains(&beat) {
        let side = if ((time * 0.45) as u32).is_multiple_of(2) { -1.0 } else { 1.0 };
        for (x, y, lean) in [(4.6, -2.8, 0.4), (4.5, -4.2, -0.5), (4.9, -5.6, 0.35)] {
            rig.turned(Box, GLOBE + Vec3::new(x * side, y, 2.2), Quat::from_rotation_z(lean), Vec3::new(0.24, 1.7, 0.12), hex(0xfff6a8));
        }
    }
}

/// 까마귀.
fn bird(rig: &mut Rig, at: Vec3, turn: Quat, flap: f32) {
    rig.turned(Ball, at, turn, Vec3::new(0.4, 0.35, 1.2), hex(CROW));
    for side in [-1.0, 1.0] {
        let wing = turn * Quat::from_rotation_z(side * (flap + 0.2));
        rig.turned(Box, at + wing * Vec3::X * side * 0.75, wing, Vec3::new(1.5, 0.08, 0.5), hex(CROW));
    }
}

/// 성을 도는 네 원소의 빛과 꼬리.
fn elements(out: &mut Vec<Instance>, time: f32) {
    let place = |n: usize, time: f32| {
        let turn = time * 0.22 + n as f32 * TAU / 4.0;
        Vec3::new(turn.cos() * 25.0, 17.0 + (time * 0.5 + n as f32 * 1.9).sin() * 2.2, turn.sin() * 17.0 - 2.0)
    };
    for (n, element) in ELEMENTS.into_iter().enumerate() {
        let color = hex(forms::color(Some(element)));
        let mut rig = Rig { material: GLOW, ..Rig::new(out, Vec3::ZERO, Quat::IDENTITY) };
        for i in 1..18 {
            let part = i as f32 / 18.0;
            rig.turned(Ball, place(n, time - i as f32 * 0.13), Quat::IDENTITY, Vec3::splat(0.85 * (1.0 - part)), color.lerp(Vec3::ONE, 0.3 * part));
        }
        let at = place(n, time);
        rig.turned(Rock, at, Quat::from_rotation_y(time * 1.5), Vec3::new(1.7, 2.2, 1.7), color * 1.15);
        out.push(instance(Ball, at, Quat::IDENTITY, Vec3::splat(2.9 + (time * 3.0 + n as f32).sin() * 0.15), color.extend(0.05), BUBBLE));
    }
}

/// 1280×720에서 메뉴가 차지하는 왼쪽의 너비.
pub const COLUMN: f32 = 430.0;

/// 메뉴를 성 옆에 둘 만큼 넓은 창인지. 좁으면 성을 가운데 두고 위아래에 글을 쓴다.
pub fn beside(size: Vec2) -> bool {
    size.x >= size.y * 1.3
}

/// 시작 화면의 글과 틀에 곱할 값.
pub fn fit(size: Vec2) -> f32 {
    let base = if beside(size) { Vec2::new(1280.0, 720.0) } else { Vec2::new(560.0, 900.0) };
    (size / base).min_element()
}

/// 눈과 바라보는 곳. 낮은 데서 올려다보아 성이 달을 등지고 솟는다.
pub fn view(time: f32, size: Vec2) -> (Vec3, Vec3) {
    let sway = Quat::from_rotation_y((time * 0.11).sin() * 0.1);
    // 메뉴 옆에 남는 자리가 좁을수록 물러선다.
    let far = if beside(size) { 68.0 * (1.7 * size.y / size.x).clamp(1.0, 1.3) } else { 78.0 };
    let eye = sway * Vec3::new(0.0, 9.0 + (time * 0.17).sin() * 1.5, far);
    let castle = Vec3::Y * if beside(size) { 10.4 } else { 8.0 };
    // 메뉴가 없는 쪽의 한가운데에 성이 오도록 고개를 왼쪽으로 돌린다.
    let aside = if beside(size) { COLUMN * fit(size) / size.x } else { 0.0 };
    let turn = (aside * (FOV_Y / 2.0).to_radians().tan() * size.x / size.y).atan();
    // 그림자는 바라보는 곳보다 35m 앞을 중심으로 그리므로, 성에 맞게 가까운 곳을 짚는다.
    (eye, eye + Quat::from_rotation_y(turn) * (castle - eye) * 0.45)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::view_proj;

    /// 떠다니는 동안 성이 화면과 글자에 잘리지 않고, 눈이 무엇에도 파묻히지 않는다.
    #[test]
    fn the_whole_castle_stays_in_view() {
        let still = scenery();
        let edges = [GLOBE + Vec3::Y * 5.0, Vec3::new(-31.0, 0.0, -7.5), Vec3::new(26.0, 0.0, -1.0), Vec3::new(-26.0, 0.0, 6.0), Vec3::new(26.0, 0.0, 6.0), Vec3::new(0.0, -10.0, 6.0), CLOCK + Vec3::Y * 22.1];
        for time in (0..240).map(|t| t as f32) {
            let mut all = still.clone();
            alive(&mut all, time);
            assert!(all.len() < 5000, "{}", all.len());
            let around: Vec<_> = all.iter().filter(|i| i.material != SKY).map(|i| {
                let size = (0..3).map(|n| i.model.col(n).truncate().length()).fold(0.0, f32::max);
                (i.model.w_axis.truncate(), size, i.shape)
            }).collect();
            for size in [Vec2::new(700.0, 900.0), Vec2::new(1024.0, 768.0), Vec2::new(1280.0, 720.0), Vec2::new(2100.0, 700.0)] {
                let (eye, target) = view(time, size);
                for (at, size, shape) in &around {
                    assert!(eye.distance(*at) > size + 1.0, "{time}초에 {shape}번 도형");
                }
                // 넓은 창에서는 메뉴의 오른쪽, 좁은 창에서는 제목과 메뉴의 사이다.
                let menu = COLUMN * fit(size) / size.x * 2.0 - 1.0;
                let (left, low, high) = if beside(size) { (menu, -0.98, 0.98) } else { (-0.98, -0.42, 0.6) };
                for edge in edges {
                    let at = view_proj(eye, target, size).project_point3(edge);
                    assert!((left..0.98).contains(&at.x) && (low..high).contains(&at.y), "{time}초 {size} {edge} -> {at}");
                }
            }
        }
    }
}
