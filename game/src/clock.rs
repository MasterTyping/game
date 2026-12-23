//! 태엽 탑의 장식과 보스 째깍.

use glam::{Mat4, Quat, Vec3};
use sim::DT;
use sim::boss::{Boss, Prop, PropKind, RING_WIDTH};
use sim::castle::{Blade, DEPTH, Floor};
use sim::clock::{BELFRY, BELT, BURST, DIAL, DRUM, FUSE, HALL, LASH, LASH_ARC, ORGEL, PENDULUM, REV, SHAFT, SLOPES, SPANS, STAGE, YARD, act, charge, licking, swing, tooth, wound};
use sim::level::{Block, Level, Look};
use std::f32::consts::{FRAC_PI_2, TAU};

use crate::models::{glare, DARK, Rig, Theme, WHITE, hex, random};
use crate::render::{GLOW, Instance, PLAIN, STONE, WOOD};
use crate::rooms;
use crate::shapes::Shape::*;

const BRASS: u32 = 0xe2a93b;
const COPPER: u32 = 0xc8703f;
const OAK: u32 = 0x7a4a2c;
const IRON: u32 = 0x5b5561;
const FACE: u32 = 0xfff1d0;
const WARN: u32 = 0xff5a3a;

pub const THEME: Theme = Theme {
    floor: (WOOD, 0xe0ad72),
    wall: (STONE, 0xd08e62),
    hedge: (WOOD, 0x9a5f38),
    trim: 0xd9a441,
    cloths: [0x2f8f8a, 0xff8a2b, 0x34699a, 0xb8433a, 0x4f8f4a],
    green: false,
};

/// 벽시계: 방, 서쪽 끝에서 잰 자리, 지름, 초침이 도는 빠르기. 시계판 방에서는 벽 전체가 시계다.
const FACES: [(usize, [f32; 3], f32, f32); 11] = [
    (YARD, [24.0, 15.2, -7.5], 9.0, 0.5),
    (YARD, [60.0, 17.5, -7.5], 4.0, 1.3),
    (HALL, [9.0, 7.0, -7.5], 4.6, 0.8),
    (HALL, [222.5, 7.2, -7.5], 5.0, 1.0),
    (SHAFT, [16.0, 6.5, -4.5], 5.0, 0.7),
    (SHAFT, [40.0, 33.0, -4.5], 9.0, 0.4),
    (DIAL, [24.0, 15.0, -4.5], 29.0, 0.12),
    (PENDULUM, [6.0, 10.0, -6.5], 5.0, 0.8),
    (PENDULUM, [101.0, 12.0, -6.5], 7.0, 0.5),
    (BELFRY, [15.0, 43.0, -7.5], 9.0, 0.6),
    (STAGE, [13.0, 5.4, -6.5], 7.4, 1.0),
];

/// 벽에 붙어 도는 톱니의 줄: 방, 처음과 끝의 x, 낮은 쪽과 높은 쪽의 y, 벽의 z, 사이.
const TRAINS: [(usize, [f32; 2], [f32; 2], f32, f32); 12] = [
    (YARD, [33.0, 54.0], [13.0, 19.0], -7.75, 5.2),
    (HALL, [16.0, 54.0], [6.6, 9.4], -7.75, 5.0),
    (HALL, [82.0, 156.0], [5.0, 8.6], -7.75, 6.4),
    (HALL, [180.0, 197.0], [5.0, 8.4], -7.75, 6.0),
    (SHAFT, [24.0, 40.0], [6.0, 11.0], -4.75, 5.0),
    (SHAFT, [6.0, 50.0], [27.0, 37.0], -4.75, 6.6),
    (SHAFT, [12.0, 52.0], [52.5, 54.5], -4.75, 6.0),
    (PENDULUM, [14.0, 96.0], [15.0, 19.6], -6.75, 5.4),
    (PENDULUM, [108.0, 154.0], [12.0, 18.0], -6.75, 5.6),
    (BELT, [6.0, 116.0], [8.0, 11.0], -4.75, 7.4),
    (BELT, [12.0, 116.0], [19.5, 22.6], -4.75, 7.0),
    (BELT, [12.0, 116.0], [34.0, 41.0], -4.75, 6.6),
];

/// 구덩이 밑에 누워 도는 톱니: 방, x와 z, 지름, 색.
const DEEP_GEARS: [(usize, f32, f32, f32, u32); 8] = [
    (HALL, 164.0, -1.5, 8.5, COPPER),
    (HALL, 172.4, 1.8, 8.5, BRASS),
    (PENDULUM, 72.6, 1.5, 8.5, BRASS),
    (PENDULUM, 80.6, -1.5, 8.5, COPPER),
    (PENDULUM, 86.6, 3.8, 4.4, IRON),
    (PENDULUM, 123.5, -2.5, 5.0, BRASS),
    (STAGE, 6.0, -9.0, 5.0, COPPER),
    (STAGE, 20.0, -9.0, 5.0, BRASS),
];

/// 북쪽 벽에 기대선 괘종시계: 방, 바닥의 자리.
const CASES: [(usize, [f32; 3]); 11] = [
    (YARD, [10.0, 0.0, -7.2]),
    (YARD, [50.5, 7.5, -7.2]),
    (HALL, [5.0, 0.0, -7.2]),
    (HALL, [66.0, 0.0, -7.2]),
    (HALL, [199.0, 0.0, -7.2]),
    (SHAFT, [9.0, 0.0, -4.2]),
    (PENDULUM, [4.0, 0.0, -6.2]),
    (PENDULUM, [64.0, 0.0, -6.2]),
    (PENDULUM, [110.0, 0.0, -6.2]),
    (BELT, [6.0, 0.0, -4.2]),
    (BELFRY, [270.0, 0.0, -7.2]),
];

fn at(room: usize, [x, y, z]: [f32; 3]) -> Vec3 {
    Vec3::new(SPANS[room][0] + x, y, z)
}

/// 축이 +y인 톱니바퀴.
fn gear(rig: &mut Rig, at: Vec3, turn: Quat, wide: f32, color: u32) {
    rig.turned(Gear, at, turn * Quat::from_rotation_x(FRAC_PI_2), Vec3::new(wide / 2.0, wide / 2.0, 1.1), hex(color));
}

/// 눈금이 열두 개인 시계판. `turn`은 +y를 판이 보는 쪽으로 돌린다.
fn dial(rig: &mut Rig, at: Vec3, turn: Quat, wide: f32) {
    rig.turned(Cylinder, at, turn, Vec3::new(wide, 0.12, wide), hex(FACE));
    rig.turned(Ring, at, turn, Vec3::new(wide * 1.12, 1.6, wide * 1.12), hex(BRASS));
    for i in 0..12 {
        let out = turn * Quat::from_rotation_y(i as f32 * TAU / 12.0);
        let long = if i % 3 == 0 { 0.12 } else { 0.06 };
        rig.turned(Box, at + out * Vec3::new(wide * 0.38, 0.08, 0.0), out, Vec3::new(wide * long, 0.06, wide * 0.035), hex(OAK));
    }
}

/// 바닥이 아니라 위에서 드리운 막대에 매달려 흔들리는 톱니.
fn hung(b: &&Blade) -> bool {
    b.from.x == b.to.x && b.from.y == b.to.y && b.from.y > 5.0 || b.from.x > SPANS[BELFRY][0] + 40.0
}

/// 막대가 매달린 곳은 지나는 길의 가운데에서 이만큼 위다.
const PIVOT: f32 = 8.0;

/// 태엽 탑에서 늘 움직이는 톱니바퀴, 시곗바늘, 시계추. 매 프레임 그린다.
pub fn alive(out: &mut Vec<Instance>, floor: &Floor, time: f32) {
    let front = Quat::from_rotation_x(FRAC_PI_2);
    let mut rig = Rig::new(out, Vec3::ZERO, Quat::IDENTITY);
    for (n, (room, [from, to], [low, high], z, step)) in TRAINS.into_iter().enumerate() {
        for i in 0..=((to - from) / step) as u32 {
            let seed = n as u32 * 97 + i;
            // 이웃한 톱니는 서로 반대로 돌고, 작을수록 빠르다.
            let (way, wide) = (if i % 2 == 0 { 1.4 } else { -1.4 }, step * (0.75 + random(seed) * 0.4));
            let y = low + (high - low) * random(seed + 41);
            let color = [COPPER, BRASS, BRASS, IRON][(random(seed + 83) * 4.0) as usize % 4];
            gear(&mut rig, at(room, [from + i as f32 * step, y, z]), front * Quat::from_rotation_y(time * way / wide), wide, color);
        }
    }
    for (i, (room, x, z, wide, color)) in DEEP_GEARS.into_iter().enumerate() {
        let way = if i % 2 == 0 { 2.0 } else { -2.0 };
        gear(&mut rig, at(room, [x, -5.0, z]), Quat::from_rotation_y(time * way / wide), wide, color);
    }
    for (room, face, wide, speed) in FACES {
        let face = at(room, face);
        for (long, thick, turn) in [(0.36, 0.05, time * speed), (0.24, 0.075, time * speed / 12.0 + 1.0)] {
            let turn = Quat::from_rotation_z(-turn);
            let size = Vec3::new(wide * thick, wide * long, 0.08);
            rig.turned(Box, face + Vec3::Z * 0.2 + turn * Vec3::Y * wide * long * 0.42, turn, size, hex(DARK));
        }
        rig.turned(Cylinder, face + Vec3::Z * 0.24, front, Vec3::new(wide * 0.1, 0.1, wide * 0.1), hex(COPPER));
    }
    // 흔들리는 톱니를 매단 막대. 톱니는 한 틱 늦게 그려지므로 막대도 맞춘다.
    for b in floor.blades.iter().filter(hung) {
        let turn = ((time - DT) / (b.period as f32 * DT) + b.phase) * TAU;
        let tip = b.from.lerp(b.to, 0.5 - turn.cos() * 0.5);
        let rod = tip - (b.from.midpoint(b.to) + Vec3::Y * PIVOT);
        rig.turned(Cylinder, tip - rod / 2.0, Quat::from_rotation_arc(Vec3::NEG_Y, rod.normalize()), Vec3::new(0.22, rod.length(), 0.22), hex(BRASS));
    }
    // 괘종시계의 추
    for (i, (room, foot)) in CASES.into_iter().enumerate() {
        let lean = Quat::from_rotation_z((time * 2.6 + i as f32).sin() * 0.3);
        let top = at(room, foot) + Vec3::new(0.0, 2.1, 0.52);
        rig.turned(Box, top + lean * Vec3::NEG_Y * 0.45, lean, Vec3::new(0.06, 0.9, 0.05), hex(BRASS));
        rig.turned(Cylinder, top + lean * Vec3::NEG_Y * 0.95, lean * front, Vec3::new(0.38, 0.08, 0.38), hex(BRASS));
    }
}

pub fn decor(out: &mut Vec<Instance>, level: &Level) {
    rooms::dress(out, level, &THEME);
    let floor = level.floor.as_ref().expect("성의 층이다");
    let front = Quat::from_rotation_x(FRAC_PI_2);
    let lying = Quat::from_rotation_z(FRAC_PI_2);
    let v = Vec3::new;
    let mut rig = Rig::new(out, Vec3::ZERO, Quat::IDENTITY);
    // 북쪽 벽을 두르는 나무판과 놋쇠 관: 방, 처음과 끝, 바닥, 관의 높이, 벽의 z
    for (room, [from, to], base, pipe, z) in [
        (YARD, [0.0, 46.0], 0.0, 10.6, -8.0),
        (YARD, [46.0, 70.0], 7.5, 14.0, -8.0),
        (HALL, [0.0, 160.0], 0.0, 11.0, -8.0),
        (HALL, [176.5, 230.0], 0.0, 11.0, -8.0),
        (SHAFT, [0.0, 58.0], 0.0, 12.4, -5.0),
        (PENDULUM, [0.0, 20.0], 0.0, 20.8, -7.0),
        (PENDULUM, [48.0, 69.0], 0.0, 20.8, -7.0),
        (PENDULUM, [89.0, 121.0], 0.0, 20.8, -7.0),
        (PENDULUM, [126.0, 156.0], 0.0, 20.8, -7.0),
        (BELT, [0.0, 34.0], 0.0, 11.6, -5.0),
        (BELT, [42.0, 70.0], 0.0, 11.6, -5.0),
        (BELT, [90.0, 118.0], 0.0, 11.6, -5.0),
        (STAGE, [0.0, 26.0], 0.0, 9.3, -7.0),
    ] {
        let (middle, long) = (SPANS[room][0] + (from + to) / 2.0, to - from - 1.0);
        rig.material = WOOD;
        rig.turned(Box, v(middle, base + 0.7, z + 0.05), Quat::IDENTITY, v(long, 1.4, 0.2), hex(OAK));
        rig.material = PLAIN;
        rig.turned(Box, v(middle, base + 1.45, z + 0.1), Quat::IDENTITY, v(long, 0.14, 0.34), hex(BRASS));
        rig.turned(Cylinder, v(middle, pipe, z + 0.25), lying, v(0.34, long, 0.34), hex(COPPER));
        for i in 0..(long / 6.0) as u32 {
            rig.turned(Cylinder, v(SPANS[room][0] + from + 4.0 + i as f32 * 6.0, pipe, z + 0.25), lying, v(0.52, 0.4, 0.52), hex(BRASS));
        }
    }
    for (room, face, wide, _) in FACES {
        dial(&mut rig, at(room, face), front, wide);
    }
    for (room, foot) in CASES {
        let [x, y, z] = at(room, foot).to_array();
        rig.material = WOOD;
        rig.part(Box, [x, y + 1.6, z], [1.3, 3.2, 0.8], 0x9c5a34);
        rig.part(Box, [x, y + 0.25, z + 0.05], [1.6, 0.5, 0.95], OAK);
        rig.material = PLAIN;
        rig.part(Box, [x, y + 1.4, z + 0.4], [0.85, 1.6, 0.06], 0x3b2620);
        rig.turned(Cone, v(x, y + 3.75, z), Quat::IDENTITY, v(1.9, 1.1, 1.2), hex(OAK));
        rig.turned(Cylinder, v(x, y + 2.7, z + 0.42), front, v(0.95, 0.1, 0.95), hex(FACE));
        rig.part(Box, [x, y + 2.85, z + 0.5], [0.07, 0.34, 0.04], DARK);
        rig.part(Box, [x + 0.12, y + 2.7, z + 0.5], [0.26, 0.07, 0.04], DARK);
    }
    // 움직이는 발판이 다니는 길. 위에 선 사람을 꿰지 않게, 오르내리는 발판의 기둥은 옆에 세운다.
    for m in &floor.movers {
        let aside = match m.to - m.from {
            d if d.y.abs() < 0.1 => Vec3::NEG_Y * 0.7,
            d if d.z.abs() < 0.1 => Vec3::NEG_Z * (level.blocks[m.block].half.z + 0.25),
            _ => Vec3::X * 2.2,
        };
        let (a, b) = (m.from + aside, m.to + aside);
        let along = b - a;
        let turn = Quat::from_rotation_arc(Vec3::Y, along.normalize());
        rig.turned(Cylinder, a.midpoint(b), turn, v(0.36, along.length() + 0.4, 0.36), hex(IRON));
        for end in [a, b] {
            rig.turned(Ball, end, Quat::IDENTITY, Vec3::splat(0.62), hex(BRASS));
        }
    }
    for b in &floor.blades {
        // 톱니가 지나는 바닥의 홈
        if b.from.y < 1.0 && b.from.x == b.to.x && b.radius < 2.0 {
            let long = (b.to.z - b.from.z).abs() + 2.4;
            let middle = b.from.midpoint(b.to).with_y(0.02);
            rig.turned(Box, middle, Quat::IDENTITY, v(1.3, 0.05, long), hex(COPPER));
            rig.turned(Box, middle + Vec3::Y * 0.01, Quat::IDENTITY, v(0.5, 0.06, long - 0.4), hex(DARK));
        }
    }
    // 흔들리는 톱니를 매단 틀. 길 양쪽 끝에 다리를 세운다.
    for b in floor.blades.iter().filter(hung) {
        let pivot = b.from.midpoint(b.to) + Vec3::Y * PIVOT;
        rig.turned(Cylinder, pivot, front, v(0.5, 15.6, 0.5), hex(IRON));
        rig.turned(Ball, pivot, Quat::IDENTITY, Vec3::splat(0.9), hex(BRASS));
        if b.from.x > SPANS[BELFRY][0] + 40.0 {
            for z in [-7.7, 7.7] {
                rig.turned(Cylinder, pivot.with_z(z) - Vec3::Y * PIVOT / 2.0, Quat::IDENTITY, v(0.6, PIVOT + 3.0, 0.6), hex(BRASS));
            }
        }
    }
    towers(&mut rig);
    clutter(&mut rig);
    orgel(&mut rig, level);
    belt(&mut rig, level);
    belfry(&mut rig);
    // 째깍의 무대 바닥에 새긴 커다란 시계판
    let middle = at(STAGE, [13.0, 0.0, 0.0]);
    rig.turned(Cylinder, middle, Quat::IDENTITY, v(11.6, 0.05, 11.6), hex(0xf0cf95));
    rig.turned(Ring, middle, Quat::IDENTITY, v(12.8, 0.6, 12.8), hex(BRASS));
    for i in 0..12 {
        let turn = Quat::from_rotation_y(i as f32 * TAU / 12.0);
        let long = if i % 3 == 0 { 1.6 } else { 0.8 };
        rig.turned(Box, middle + turn * v(4.3, 0.03, 0.0), turn, v(long, 0.05, 0.35), hex(COPPER));
    }
}

/// 벽 너머로 솟은 시계탑들. 높이 오른 곳에서 보인다.
fn towers(rig: &mut Rig) {
    let front = Quat::from_rotation_x(FRAC_PI_2);
    // 오르골 방에서는 화면이 북쪽으로도 돌아가므로 세우지 않는다.
    let clear = |x: f32| !(SPANS[ORGEL][0] - 10.0..SPANS[ORGEL][1] + 10.0).contains(&x);
    for (i, x) in (0..62).map(|i| (i, -2.0 + i as f32 * 23.0)).filter(|t| clear(t.1)) {
        let (tall, z) = (17.0 + (i * 7 % 5) as f32 * 1.6, -17.0 - (i % 2) as f32 * 6.0);
        // 종탑의 비탈에서는 내려가는 길을 따라 낮아진다.
        let slope = |x: f32| (48.0 - (x - 1064.0) * 0.22).clamp(0.0, 48.0);
        let base = if x > 1010.0 && x < 1330.0 { slope(x) - 14.0 } else { 0.0 };
        rig.material = STONE;
        rig.part(Box, [x, base + tall / 2.0 - 30.0, z], [6.0, tall + 60.0, 6.0], if i % 2 == 0 { 0xb9714c } else { 0xc98d5c });
        rig.material = PLAIN;
        rig.part(Box, [x, base + tall, z], [6.8, 0.7, 6.8], BRASS);
        rig.part(Cone, [x, base + tall + 3.0, z], [7.6, 5.6, 7.6], if i % 2 == 0 { 0x2f8f8a } else { 0x34699a });
        rig.part(Ball, [x, base + tall + 5.9, z], [0.8; 3], BRASS);
        dial(rig, Vec3::new(x, base + tall - 3.0, z + 3.1), front, 4.2);
        rig.part(Box, [x, base + tall - 2.4, z + 3.3], [0.25, 1.4, 0.1], DARK);
        rig.part(Box, [x + 0.5, base + tall - 3.0, z + 3.3], [1.1, 0.25, 0.1], DARK);
        gear(rig, Vec3::new(x + 9.0, base + 11.5, z + 5.0), front, 6.5, if i % 2 == 0 { BRASS } else { COPPER });
    }
}

/// 방 가장자리의 부품 상자와 태엽 더미, 벽등.
fn clutter(rig: &mut Rig) {
    for (i, (room, spot)) in [
        (YARD, [7.0, 0.0, 6.8]),
        (YARD, [38.0, 0.0, -6.6]),
        (YARD, [57.0, 7.5, 6.8]),
        (HALL, [12.0, 0.0, 6.8]),
        (HALL, [63.0, 0.0, 6.9]),
        (HALL, [74.0, 0.0, -6.8]),
        (HALL, [156.0, 0.0, -6.8]),
        (HALL, [186.0, 0.0, -6.8]),
        (HALL, [211.0, 0.0, 6.8]),
        (SHAFT, [14.0, 0.0, -4.0]),
        (SHAFT, [5.0, 14.0, -4.0]),
        (SHAFT, [48.0, 41.0, -4.0]),
        (DIAL, [2.0, 0.0, -3.8]),
        (DIAL, [46.0, 0.0, -3.8]),
        (PENDULUM, [2.0, 0.0, 5.8]),
        (PENDULUM, [24.0, 12.0, -6.0]),
        (PENDULUM, [62.0, 0.0, 5.8]),
        (PENDULUM, [94.0, 0.0, -6.0]),
        (PENDULUM, [107.0, 0.0, 5.8]),
        (PENDULUM, [151.0, 0.0, -5.8]),
        (ORGEL, [3.0, 0.0, -3.0]),
        (ORGEL, [36.5, 0.0, 17.0]),
        (ORGEL, [30.0, 0.0, -17.5]),
        (BELT, [10.0, 0.0, -4.0]),
        (BELT, [45.0, 0.0, -4.0]),
        (BELT, [30.0, 13.0, -4.0]),
        (BELT, [68.0, 26.0, -4.0]),
        (BELFRY, [27.0, 0.0, 6.8]),
        (BELFRY, [44.0, 48.0, -6.6]),
        (BELFRY, [276.0, 0.0, 6.8]),
        (STAGE, [1.6, 0.0, 6.2]),
        (STAGE, [24.4, 0.0, 6.2]),
    ]
    .into_iter()
    .enumerate()
    {
        let [x, y, z] = at(room, spot).to_array();
        rig.material = WOOD;
        rig.part(Box, [x, y + 0.35, z], [1.0, 0.7, 0.9], 0xb8773f);
        rig.material = PLAIN;
        rig.part(Box, [x, y + 0.4, z], [1.06, 0.14, 0.96], IRON);
        let color = [BRASS, COPPER][i % 2];
        rig.turned(Ring, Vec3::new(x + 0.1, y + 0.85, z), Quat::from_rotation_x(0.35), Vec3::new(0.9, 1.4, 0.9), hex(color));
        rig.turned(Cylinder, Vec3::new(x + 0.1, y + 0.85, z), Quat::from_rotation_x(0.35), Vec3::new(0.3, 0.3, 0.3), hex(color));
    }
    for (room, [from, to], base, wall, step) in [
        (YARD, [6.0, 44.0], 3.4, -8.0, 9.0),
        (YARD, [48.0, 68.0], 10.0, -8.0, 7.0),
        (HALL, [2.0, 158.0], 2.6, -8.0, 13.0),
        (HALL, [180.0, 226.0], 2.6, -8.0, 11.0),
        (SHAFT, [6.0, 50.0], 2.6, -5.0, 11.0),
        (SHAFT, [6.0, 50.0], 16.6, -5.0, 11.0),
        (SHAFT, [26.0, 50.0], 43.6, -5.0, 8.0),
        (PENDULUM, [8.0, 18.0], 2.6, -7.0, 9.0),
        (PENDULUM, [22.0, 48.0], 14.6, -7.0, 8.0),
        (PENDULUM, [50.0, 68.0], 2.6, -7.0, 8.0),
        (PENDULUM, [91.0, 120.0], 2.6, -7.0, 9.0),
        (PENDULUM, [128.0, 154.0], 2.6, -7.0, 8.0),
        (BELT, [4.0, 116.0], 2.6, -5.0, 14.0),
        (BELT, [6.0, 112.0], 15.6, -5.0, 14.0),
        (BELT, [12.0, 116.0], 28.6, -5.0, 14.0),
        (BELFRY, [4.0, 28.0], 3.0, -8.0, 11.0),
        (BELFRY, [4.0, 28.0], 25.0, -8.0, 11.0),
        (STAGE, [3.0, 24.0], 2.6, -7.0, 20.0),
    ] {
        for i in 0..=((to - from) / step) as u32 {
            let [x, y, z] = at(room, [from + i as f32 * step, base, wall]).to_array();
            rig.material = PLAIN;
            rig.part(Box, [x, y, z + 0.2], [0.2, 0.9, 0.3], IRON);
            rig.part(Cone, [x, y + 0.9, z + 0.55], [0.8, 0.35, 0.8], COPPER);
            rig.material = GLOW;
            rig.part(Ball, [x, y + 0.5, z + 0.55], [0.5, 0.6, 0.5], 0xffd98a);
        }
    }
    rig.material = PLAIN;
}

/// 오르골의 통. 놋쇠 띠를 두르고 네 면에 음을 튕기는 돌기를 박는다.
fn orgel(rig: &mut Rig, level: &Level) {
    let middle = at(ORGEL, [20.0, 0.0, 0.0]);
    let (half, high) = DRUM;
    for i in 0..=(high / 5.0) as u32 {
        let y = (i as f32 * 5.0).clamp(0.3, high - 0.45);
        rig.turned(Box, middle + Vec3::Y * y, Quat::IDENTITY, Vec3::new(half * 2.0 + 0.24, 0.5, half * 2.0 + 0.24), hex(BRASS));
    }
    for side in 0..4 {
        let turn = Quat::from_rotation_y(side as f32 * FRAC_PI_2);
        for n in 0..70 {
            let seed = side * 131 + n;
            let spot = Vec3::new((random(seed) - 0.5) * (half * 2.0 - 1.6), 1.6 + random(seed + 57) * (high - 3.2), half + 0.1);
            rig.turned(Ball, middle + turn * spot, turn, Vec3::new(0.34, 0.34, 0.5), hex(if n % 3 == 0 { FACE } else { BRASS }));
        }
        // 귀퉁이의 기둥
        rig.turned(Cylinder, middle + turn * Vec3::new(half, high / 2.0, half), Quat::IDENTITY, Vec3::new(0.9, high, 0.9), hex(COPPER));
    }
    // 계단마다 통에서 뻗은 까치발
    for n in 0..15 {
        let foot = tooth(n) - Vec3::Y * 0.95;
        let inward = (middle - foot).with_y(0.0).normalize();
        rig.turned(Box, foot + inward * 1.5, Quat::from_rotation_arc(Vec3::Z, inward), Vec3::new(0.5, 0.5, 5.4), hex(IRON));
        // 움직이지 않는 계단에만 판자를 깐다.
        if let Some(b) = level.blocks.iter().find(|b| b.look == Look::Prop && (b.center + Vec3::Y * b.half.y).distance(tooth(n)) < 0.1) {
            rig.material = WOOD;
            rig.turned(Box, tooth(n) - Vec3::Y * 0.1, Quat::IDENTITY, Vec3::new(b.half.x * 2.0 + 0.1, 0.24, b.half.z * 2.0 + 0.1), hex(THEME.floor.1));
            rig.material = PLAIN;
        }
    }
    // 바닥에 새긴 다섯 줄 악보
    for i in 0..5 {
        rig.part(Box, [middle.x, 0.02, 12.6 + i as f32 * 1.5], [38.0, 0.04, 0.12], OAK);
    }
    for i in 0..11 {
        let spot = Vec3::new(middle.x - 17.0 + i as f32 * 3.4, 0.03, 12.6 + (random(i + 300) * 5.0).floor() * 1.5);
        rig.turned(Cylinder, spot, Quat::from_rotation_y(0.4), Vec3::new(1.1, 0.06, 0.8), hex(DARK));
        rig.turned(Box, spot + Vec3::new(0.45, 0.0, -1.3), Quat::IDENTITY, Vec3::new(0.12, 0.05, 2.6), hex(DARK));
    }
}

/// 단마다 남쪽 옆면에 벨트를 굴리는 바퀴를 단다.
fn belt(rig: &mut Rig, level: &Level) {
    let [west, east] = SPANS[BELT];
    let front = Quat::from_rotation_x(FRAC_PI_2);
    let deck = |b: &&Block| (west..east).contains(&b.center.x) && b.half.x > 5.0 && b.half.y < 0.5 && b.half.z > 4.0;
    for b in level.blocks.iter().filter(deck) {
        let face = Vec3::new(b.center.x, b.center.y - 0.15, b.center.z + b.half.z + 0.06);
        rig.turned(Box, face, Quat::IDENTITY, Vec3::new(b.half.x * 2.0, 0.8, 0.12), hex(DARK));
        for i in 0..(b.half.x * 2.0 / 1.5) as u32 {
            let x = b.center.x - b.half.x + 0.8 + i as f32 * 1.5;
            rig.turned(Cylinder, face.with_x(x) + Vec3::Z * 0.08, front, Vec3::new(0.62, 0.12, 0.62), hex(if i % 2 == 0 { BRASS } else { IRON }));
        }
        // 벨트 위의 이음매. 발밑이 흐르는 쪽을 보여 준다.
        for i in 0..(b.half.x * 2.0 / 2.5) as u32 {
            let x = b.center.x - b.half.x + 1.2 + i as f32 * 2.5;
            rig.turned(Box, Vec3::new(x, b.center.y + b.half.y + 0.03, 0.0), Quat::IDENTITY, Vec3::new(0.16, 0.05, b.half.z * 1.9), hex(OAK));
        }
    }
}

/// 종탑의 큰 종과, 비탈 가장자리의 난간.
fn belfry(rig: &mut Rig) {
    let bell = at(BELFRY, [38.0, 54.5, -5.0]);
    for x in [-3.4, 3.4] {
        rig.turned(Cylinder, bell + Vec3::new(x, -2.4, -1.6), Quat::IDENTITY, Vec3::new(0.7, 8.2, 0.7), hex(IRON));
    }
    rig.turned(Cylinder, bell + Vec3::new(0.0, 1.7, -1.6), Quat::from_rotation_z(FRAC_PI_2), Vec3::new(0.8, 7.6, 0.8), hex(IRON));
    for (y, wide, tall) in [(0.0, 3.0, 2.4), (-1.3, 4.0, 0.7)] {
        rig.turned(Cylinder, bell + Vec3::new(0.0, y, -1.6), Quat::IDENTITY, Vec3::new(wide, tall, wide), hex(BRASS));
    }
    rig.turned(Ball, bell + Vec3::new(0.0, 1.0, -1.6), Quat::IDENTITY, Vec3::new(3.0, 1.8, 3.0), hex(BRASS));
    for (from, to) in SLOPES.into_iter().map(|[a, b, _]| (a, b)) {
        let (from, to) = (at(BELFRY, [from.0, from.1, 0.0]), at(BELFRY, [to.0, to.1, 0.0]));
        let turn = Quat::from_rotation_arc(Vec3::X, (to - from).normalize());
        for z in [-7.8, 7.8] {
            rig.turned(Cylinder, from.midpoint(to) + Vec3::new(0.0, 1.1, z), turn * Quat::from_rotation_z(FRAC_PI_2), Vec3::new(0.2, (to - from).length(), 0.2), hex(BRASS));
            for i in 0..=11 {
                rig.turned(Cylinder, from.lerp(to, i as f32 / 11.0) + Vec3::new(0.0, 0.55, z), Quat::IDENTITY, Vec3::new(0.26, 1.1, 0.26), hex(IRON));
            }
        }
        // 비탈에 가로지른 판자
        for i in 1..15 {
            rig.turned(Box, from.lerp(to, i as f32 / 15.0) + Vec3::Y * 0.02, turn, Vec3::new(0.3, 0.06, 15.0), hex(OAK));
        }
    }
}

/// 보스가 만든 물건.
pub fn prop(out: &mut Vec<Instance>, p: &Prop, at: Vec3, time: f32, middle: f32) {
    match p.kind {
        PropKind::Plate => plate(out, p, at, time),
        PropKind::Gear => rolling(out, p, at, time, middle),
        _ => bomb(out, p, at, time),
    }
}

/// 태엽 폭탄. 등의 태엽이 점점 느려지고, 터지기 직전에는 붉게 부푼다.
fn bomb(out: &mut Vec<Instance>, p: &Prop, at: Vec3, time: f32) {
    let flying = p.flung.is_some();
    let left = if flying { 1.0 } else { 1.0 - p.ticks as f32 / FUSE as f32 };
    let turn = if flying { Quat::from_rotation_z(time * 12.0) } else { Quat::from_rotation_z((time * 9.0).sin() * 0.06) };
    // 1초에 두 번만 깜박인다.
    let hot = !flying && left < 0.3 && (left * FUSE as f32 / 60.0 * 2.0).fract() > 0.5;
    let mut rig = Rig::new(out, at, turn);
    let wide = if left < 0.3 { 1.5 } else { 1.35 };
    rig.material = if hot { GLOW } else { PLAIN };
    rig.part(Ball, [0.0; 3], [wide; 3], if hot { 0xff6a4a } else { 0x3f3a55 });
    rig.material = PLAIN;
    rig.turned(Ring, Vec3::ZERO, Quat::from_rotation_x(FRAC_PI_2), Vec3::new(1.55, 1.6, 1.55), hex(BRASS));
    rig.part(Ring, [0.0; 3], [1.55, 1.6, 1.55], BRASS);
    rig.part(Cylinder, [0.0, 0.72, 0.0], [0.5, 0.2, 0.5], COPPER);
    // 앞뒤의 시계판. 바늘이 한 바퀴 돌면 터진다.
    for side in [-1.0, 1.0] {
        let hand = Quat::from_rotation_z(-side * (1.0 - left) * TAU);
        rig.turned(Cylinder, Vec3::Z * side * 0.64, Quat::from_rotation_x(FRAC_PI_2), Vec3::new(0.8, 0.12, 0.8), hex(FACE));
        rig.turned(Box, Vec3::Z * side * 0.73 + hand * Vec3::Y * 0.15, hand, Vec3::new(0.09, 0.34, 0.05), hex(0xd9303c));
    }
    if !flying && left < 0.3 {
        // 터지면 네 쪽으로 가는 물결이 닿을 자리. 대각선은 비어 있다.
        rig.rot = Quat::IDENTITY;
        rig.material = GLOW;
        let (long, wide) = (BURST.0 * BURST.1 as f32 * DT + RING_WIDTH, (BURST.2 + RING_WIDTH) * 2.0);
        for (x, z) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
            let turn = Quat::from_rotation_arc(Vec3::X, Vec3::new(x, 0.0, z));
            // 무대 밖에는 긋지 않는다.
            let long = if z == 0.0 { long } else { long.min(DEPTH - at.z * z) };
            for side in [-0.5, 0.5] {
                rig.turned(Box, turn * Vec3::new(long / 2.0, 0.05 - at.y, side * wide), turn, Vec3::new(long, 0.04, 0.12), hex(WARN));
            }
            rig.turned(Box, turn * Vec3::new(long, 0.05 - at.y, 0.0), turn, Vec3::new(0.12, 0.04, wide), hex(WARN));
        }
        rig.rot = turn;
        rig.material = PLAIN;
    }
    // 남은 시간만큼 느려지는 태엽. 시간의 제곱을 따라 돌아 부드럽게 멈춘다.
    rig.turned(WindKey, Vec3::Y * 1.15, Quat::from_rotation_y(left * left * 40.0), Vec3::splat(0.42), Vec3::ONE);
}

/// 사슬 발판. 솟아오르고, 눌리면 내려앉아 빛난다.
fn plate(out: &mut Vec<Instance>, p: &Prop, at: Vec3, time: f32) {
    let rise = (p.ticks as f32 / 30.0).min(1.0);
    let held = p.down > 0;
    let mut rig = Rig::new(out, at.with_y(if held { -0.06 } else { 0.06 } - (1.0 - rise) * 0.4), Quat::IDENTITY);
    rig.part(Cylinder, [0.0; 3], [3.6, 0.16, 3.6], IRON);
    rig.turned(Gear, Vec3::Y * 0.08, Quat::from_rotation_y(time * if held { 3.0 } else { 0.5 }) * Quat::from_rotation_x(FRAC_PI_2), Vec3::new(1.4, 1.4, 0.3), hex(BRASS));
    rig.part(Cylinder, [0.0, 0.12, 0.0], [1.9, 0.12, 1.9], if held { 0xffe9a8 } else { COPPER });
    rig.material = GLOW;
    // 눌린 채 남은 시간만큼 줄어드는 고리. 비어 있으면 눈에 띄게 숨 쉰다.
    let wide = if held { 1.2 + 2.6 * (p.down as f32 / 60.0).min(1.0) } else { 3.7 + (time * 4.0).sin() * 0.12 };
    rig.part(Ring, [0.0, 0.14, 0.0], [wide, 1.0, wide], if held { 0xffd84a } else { 0x7fe0d0 });
}

/// 길을 따라 구르는 톱니. 구르기 전에는 제자리에서 돌며 지나갈 길을 비춘다.
fn rolling(out: &mut Vec<Instance>, p: &Prop, at: Vec3, time: f32, middle: f32) {
    let waiting = p.vel.x == 0.0;
    let way = if waiting { (middle - at.x).signum() } else { p.vel.x.signum() };
    let mut rig = Rig::new(out, at, Quat::IDENTITY);
    if waiting {
        // 째깍과 도둑의 무대 모두 벽에서 벽까지 닿는 길이다.
        let long = 24.0 * (p.ticks as f32 / REV as f32).min(1.0);
        rig.material = GLOW;
        for side in [-0.75, 0.75] {
            rig.part(Box, [way * long / 2.0, 0.05 - at.y, side], [long, 0.05, 0.14], 0xff7a4a);
        }
        rig.material = PLAIN;
    }
    let spin = Quat::from_rotation_z(if waiting { -way * time * 14.0 } else { -at.x / p.size });
    let grown = (p.ticks as f32 / 12.0).min(1.0);
    rig.turned(Gear, Vec3::ZERO, spin, Vec3::new(0.86, 0.86, 1.6) * grown, hex(COPPER));
    let front = spin * Quat::from_rotation_x(FRAC_PI_2);
    rig.turned(Ring, Vec3::ZERO, front, Vec3::new(1.3, 5.0, 1.3) * grown, hex(BRASS));
    rig.turned(Cylinder, Vec3::ZERO, front, Vec3::new(0.5, 0.8, 0.5) * grown, hex(IRON));
}

/// 째깍이 곧 할 일을 바닥에 알린다. 그은 자리가 맞는 자리다.
pub fn omen(out: &mut Vec<Instance>, b: &Boss, at: Vec3, time: f32) {
    if b.hp <= 0.0 {
        return;
    }
    let mut rig = Rig { material: GLOW, ..Rig::new(out, Vec3::ZERO, Quat::IDENTITY) };
    let (west, east) = (SPANS[STAGE][0], SPANS[STAGE][1]);
    if b.act == act::CHARGE && b.dazed == 0 {
        let (ready, left) = charge(b);
        // 달릴 길. 알리는 동안 차오르고, 벽에 닿으면 금빛으로 알려 꾀어낸 것을 안다.
        let end = (at.x + b.facing.x * left).clamp(west + 1.6, east - 1.6);
        let crash = left > 0.0 && (end - at.x).abs() < left - 0.01;
        let color = hex(if crash { 0xffd23a } else { WARN });
        let (tip, middle) = (end + b.facing.x * b.radius, at.with_y(0.05));
        if ready > 0.0 && left > 0.0 {
            let long = (tip - at.x).abs();
            for side in [-1.0, 1.0] {
                rig.turned(Box, middle + Vec3::new(b.facing.x * long / 2.0, 0.0, side * b.radius), Quat::IDENTITY, Vec3::new(long, 0.05, 0.14), color);
            }
            rig.turned(Box, middle + Vec3::X * b.facing.x * long, Quat::IDENTITY, Vec3::new(0.14, 0.05, b.radius * 2.0), color);
            // 앞으로 흐르는 화살
            for i in 0..(long / 1.4) as u32 {
                let x = i as f32 * 1.4 + (time * 5.0).fract() * 1.4;
                if x < long * ready {
                    for side in [-1.0, 1.0] {
                        let turn = Quat::from_rotation_y(side * b.facing.x * 0.8);
                        rig.turned(Box, middle + Vec3::new(b.facing.x * x, 0.0, side * 0.36), turn, Vec3::new(1.0, 0.04, 0.16), color);
                    }
                }
            }
        }
    }
    if let Some((way, ready)) = licking(b).filter(|_| b.dazed == 0) {
        // 혀가 훑을 넓이의 끝을 도는 쪽으로 점점이 긋는다.
        let count = 24;
        for i in 0..=(count as f32 * ready.min(1.0)) as u32 {
            let turn = Quat::from_rotation_y(way * LASH_ARC * (i as f32 / count as f32 * 2.0 - 1.0));
            let spot = at.with_y(0.05) + turn * b.facing * LASH;
            if spot.z.abs() < DEPTH && spot.x > west && spot.x < east {
                rig.turned(Cylinder, spot, Quat::IDENTITY, Vec3::new(0.32, 0.05, 0.32), hex(WARN));
            }
        }
    }
    for (level, ticks) in b.over.iter().map(|l| (l.act, l.level, l.ticks)).chain([(b.act, b.level, b.ticks)]).filter(|l| l.0 == act::PENDULUM).map(|l| (l.1, l.2)) {
        // 다음 물결이 나올 벽 밑을 가운데부터 채운다.
        if let Some((side, ready)) = swing(level, ticks) {
            let x = if side < 0.0 { west } else { east };
            rig.turned(Box, Vec3::new(x, 0.06, 0.0), Quat::IDENTITY, Vec3::new(RING_WIDTH * 2.0, 0.05, DEPTH * 2.0 * ready), hex(WARN));
        }
    }
}

/// 태엽 두꺼비 째깍.
pub fn boss(out: &mut Vec<Instance>, b: &Boss, at: Vec3, time: f32) {
    let first = out.len();
    let t = b.ticks as f32;
    let dizzy = b.act == act::DIZZY || b.dazed > 0;
    let rage = b.form() == 2;
    let leaping = b.pos.y > 1.45 && b.hp > 0.0;
    let mut turn = Quat::from_rotation_y((-b.facing.x).atan2(-b.facing.z));
    if dizzy {
        turn *= Quat::from_rotation_z((time * 4.0).sin() * 0.14);
    }
    let mut rig = Rig::new(out, at, turn);
    let lit = b.flash > 21;
    let c = |color: u32| if lit { 0xffffff } else { color };
    rig.material = if lit { GLOW } else { PLAIN };
    let skin = c(if rage { 0x9a9a3a } else { 0x4fa07c });
    let tint = if rage && !lit { Vec3::new(2.4, 0.85, 0.45) } else { glare(lit) };
    rig.turned(Toad, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, tint);
    // 뒷다리와 앞다리. 뛰어오르면 뒤로 뻗는다.
    for side in [-1.0, 1.0] {
        let (y, z) = if leaping { (-1.2, 1.2) } else { (-0.75, 0.55) };
        rig.turned(ToadLeg, Vec3::new(side * 1.35, y, z), Quat::IDENTITY, Vec3::new(side, 1.0, 1.0), tint);
        let raise = if matches!(b.act, act::BOMBS | act::GEARS) && !dizzy { 1.3 + (time * 14.0).sin() * 0.2 } else { 0.0 };
        rig.turned(ToadArm, Vec3::new(side * 1.15, -0.85 + raise, -1.0), Quat::from_rotation_x(raise * 0.9), Vec3::new(side, 1.0, 1.0), tint);
    }
    // 튀어나온 눈. 어지러우면 소용돌이가 돈다.
    for side in [-1.0, 1.0] {
        rig.part(Ball, [side * 0.78, 1.08, -0.78], [0.86, 0.86, 0.74], c(WHITE));
        let eye = Vec3::new(side * 0.78, 1.08, -1.16);
        if dizzy {
            for (i, wide) in [0.62, 0.3].into_iter().enumerate() {
                let spin = Quat::from_rotation_z(time * 6.0 * side) * Quat::from_rotation_x(FRAC_PI_2);
                let shift = Quat::from_rotation_z(time * 6.0 * side) * Vec3::X * 0.06 * i as f32;
                rig.turned(Ring, eye + shift, spin, Vec3::new(wide, 0.6, wide), hex(DARK));
            }
        } else {
            rig.part(Ball, [eye.x - side * 0.1, eye.y, eye.z], [0.24, 0.52, 0.2], DARK);
            rig.part(Ball, [eye.x - side * 0.04, eye.y + 0.14, eye.z - 0.09], [0.1; 3], WHITE);
            let brow = Quat::from_rotation_z(side * if rage { 0.45 } else { 0.12 });
            rig.turned(Box, eye + Vec3::new(0.0, 0.46, 0.12), brow, Vec3::new(0.85, 0.17, 0.3), hex(c(BRASS)));
        }
    }
    // 입. 뱉기 전에 볼을 부풀리고 크게 벌린다.
    if b.act == act::SPIT && !dizzy && b.ticks < act::GULP + 34 {
        let open = (t / act::GULP as f32).min(1.0);
        rig.part(Ball, [0.0, -0.1, -1.3], [1.2 + open * 0.6, 0.2 + open * 1.0, 0.6], 0x7c2433);
        rig.part(Ball, [0.0, -0.38, -1.5], [0.8, 0.25, 0.7], 0xff7f8f);
        for side in [-1.0, 1.0] {
            rig.part(Ball, [side * 1.25, -0.2, -0.9], [0.5 + open * 0.6; 3], skin);
        }
        rig.material = GLOW;
        rig.part(Rock, [0.0, -0.05, -1.62], [open * 0.75; 3], THEME.cloths[1]);
        rig.material = if lit { GLOW } else { PLAIN };
    }
    // 가슴의 작은 시계
    let dial = Vec3::new(0.0, -0.72, -1.4);
    let front = Quat::from_rotation_x(FRAC_PI_2 - 0.3);
    rig.turned(Cylinder, dial, front, Vec3::new(0.8, 0.2, 0.8), hex(c(BRASS)));
    rig.turned(Cylinder, dial - Vec3::Z * 0.06, front, Vec3::new(0.62, 0.2, 0.62), hex(c(FACE)));
    let hand = Quat::from_rotation_z(-wound(b) * TAU);
    rig.turned(Box, dial + Vec3::new(0.0, 0.0, -0.2) + hand * Vec3::Y * 0.12, hand, Vec3::new(0.07, 0.3, 0.06), hex(DARK));
    // 등의 태엽. 남은 만큼만 빠르게 돌고, 다 풀리면 멈춘다.
    let speed = if dizzy { 0.0 } else if b.act == act::CLAD { 16.0 } else { 2.0 + 7.0 * wound(b) };
    let lean = Quat::from_rotation_x(0.5);
    let spin = lean * Quat::from_rotation_y(if dizzy { (time * 9.0).sin() * 0.1 } else { time * speed });
    let root = Vec3::new(0.0, 0.7, 0.8);
    rig.turned(WindKey, root + lean * Vec3::Y * 1.6, spin, Vec3::ONE, glare(lit));
    // 태엽 갑옷. 묶이면 벌어져 등의 태엽이 드러난다.
    if b.guard {
        for (y, z, wide) in [(-0.35, 0.0, 3.5), (0.3, 0.1, 3.2)] {
            rig.turned(Ring, Vec3::new(0.0, y, z), Quat::IDENTITY, Vec3::new(wide, 4.0, wide * 0.95), hex(c(BRASS)));
        }
        rig.turned(Ball, Vec3::new(0.0, 0.75, 0.75), lean, Vec3::new(2.3, 1.2, 2.0), hex(c(COPPER)));
        rig.turned(Gear, Vec3::new(0.0, 1.35, 1.1), lean * Quat::from_rotation_x(FRAC_PI_2), Vec3::new(0.7, 0.7, 0.5), hex(c(BRASS)));
    }
    if b.act == act::DIZZY && b.dazed == 0 {
        rig.material = GLOW;
        for i in 0..5 {
            let a = time * 3.0 + i as f32 * TAU / 5.0;
            rig.part(Rock, [a.cos() * 1.5, 2.2 + (a * 2.0).sin() * 0.15, a.sin() * 1.5 - 0.4], [0.42; 3], 0xffd84a);
        }
    }
    // 웅크리고, 뛰어오르며 늘어나고, 내려앉으며 납작해진다.
    let tall = match b.act {
        _ if leaping => 1.12,
        act::HOP if b.ticks < act::LEAP => 1.0 - 0.38 * (t / act::LEAP as f32),
        act::HOP if b.ticks > act::STOMP => 0.7 + 0.3 * ((t - act::STOMP as f32) / 20.0).min(1.0),
        act::HOP => 0.7,
        _ if dizzy => 0.8 + (time * 2.5).sin() * 0.03,
        _ => 1.0 + (time * 5.0).sin() * 0.03,
    };
    let foot = at - Vec3::Y * 1.4;
    let wide = 1.0 / tall.sqrt();
    let squash = Mat4::from_translation(foot) * Mat4::from_scale(Vec3::new(wide, tall, wide)) * Mat4::from_translation(-foot);
    out[first..].iter_mut().for_each(|i| i.model = squash * i.model);
    chain(out, b, at);
}

/// 발판에서 보스까지 팽팽하게 이어진 사슬.
pub fn chain(out: &mut Vec<Instance>, b: &Boss, at: Vec3) {
    if let Some(from) = b.chain.filter(|_| b.hp > 0.0) {
        let (from, to) = (from + Vec3::Y * 0.3, at - Vec3::Y * 0.4);
        let along = to - from;
        let turn = Quat::from_rotation_arc(Vec3::X, along.normalize_or(Vec3::X));
        let mut rig = Rig::new(out, from, turn);
        let links = (along.length() / 0.5) as u32;
        for i in 0..links {
            // 이웃한 고리는 서로 직각으로 꿰인다.
            let roll = Quat::from_rotation_x(if i % 2 == 0 { 0.0 } else { FRAC_PI_2 });
            rig.turned(Ring, Vec3::X * (i as f32 * 0.5), roll, Vec3::new(0.75, 1.6, 0.5), hex(if i % 2 == 0 { 0xffd36b } else { BRASS }));
        }
        rig.at = at;
        rig.rot = Quat::IDENTITY;
        rig.part(Ring, [0.0, -0.5, 0.0], [3.6, 4.0, 3.6], IRON);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::castle::Place;

    /// 벽에 부딪칠 줄만 금빛이고, 줄의 끝은 몸이 멈추는 벽 앞이다.
    #[test]
    fn a_lane_into_the_wall_turns_gold() {
        for (x, gold) in [(13.0, false), (9.0, true)].map(|(x, gold)| (SPANS[STAGE][0] + x, gold)) {
            let at = Vec3::new(x, 1.4, 0.0);
            let mut b = Boss::new(Place::Clock, at, 1.5, 100.0);
            (b.act, b.ticks) = (act::CHARGE, 60);
            let mut out = vec![];
            omen(&mut out, &b, at, 0.0);
            let color = hex(if gold { 0xffd23a } else { WARN });
            assert!(!out.is_empty() && out.iter().all(|i| i.color.truncate() == color), "{x}");
            assert!(out.iter().all(|i| i.model.w_axis.x >= SPANS[STAGE][0]), "{x}");
        }
    }
}
