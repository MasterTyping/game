//! 태엽 탑의 장식과 보스 째깍.

use glam::{Quat, Vec3};
use sim::DT;
use sim::boss::{Boss, Prop, PropKind, RING_WIDTH};
use sim::castle::{Blade, DEPTH, Floor};
use sim::clock::{BELFRY, BELT, BURST, DIAL, DRUM, FUSE, HALL, LASH, LASH_ARC, ORGEL, PENDULUM, REV, SHAFT, SLOPES, SPANS, STAGE, YARD, act, charge, licking, swing, tooth};
use sim::level::{Block, Level, Look};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::dressing::gothic;
use crate::models::{DARK, Rig, Theme, hex, prop as model, random};
use crate::render::{BRICK, GLOW, Instance, PLAIN, WOOD};
use crate::rooms;
use crate::shapes::Shape::*;

const BRASS: u32 = 0xe2a93b;
const COPPER: u32 = 0xc8703f;
const OAK: u32 = 0x7a4a2c;
/// 톱니와 관에 입히는 낡은 쇠붙이. 놋쇠, 구리, 무쇠.
const AGED: [u32; 3] = [0xb88a40, 0xa35c38, 0x5e5e62];
const IRON: u32 = 0x5b5561;
const WARN: u32 = 0xff5a3a;

pub const THEME: Theme = Theme {
    floor: (WOOD, 0xc48e58),
    wall: (BRICK, 0xba7f48),
    hedge: (WOOD, 0x7a4a2c),
    trim: 0xc49c74,
    cloths: [0x2f8f8a, 0xff8a2b, 0x34699a, 0xb8433a, 0x4f8f4a],
    green: false,
};

/// 보스 무대의 가운데. 무대의 장식은 여기서 재어 넓이가 바뀌어도 따라간다.
const MID: f32 = (SPANS[STAGE][1] - SPANS[STAGE][0]) / 2.0;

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
    (STAGE, [MID, 5.4, -6.5], 7.4, 1.0),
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

/// 구덩이 밑에 누워 도는 톱니: 방, x와 z, 지름, `AGED`의 차례.
const DEEP_GEARS: [(usize, f32, f32, f32, usize); 8] = [
    (HALL, 164.0, -1.5, 8.5, 1),
    (HALL, 172.4, 1.8, 8.5, 0),
    (PENDULUM, 72.6, 1.5, 8.5, 0),
    (PENDULUM, 80.6, -1.5, 8.5, 1),
    (PENDULUM, 86.6, 3.8, 4.4, 2),
    (PENDULUM, 123.5, -2.5, 5.0, 0),
    (STAGE, MID - 7.0, -9.0, 5.0, 1),
    (STAGE, MID + 7.0, -9.0, 5.0, 0),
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

/// 축이 +z인 톱니바퀴. 살이 여섯인 것과 이가 잔 것이 있다.
fn gear(rig: &mut Rig, at: Vec3, turn: Quat, wide: f32, metal: usize) {
    let shape = if metal == 1 { CogFine } else { CogArched };
    rig.turned(shape, at, turn, Vec3::new(wide * 0.58, wide * 0.58, 0.4), hex(AGED[metal]) * 1.3);
}

/// 로마 숫자를 새긴 시계판. +z를 보고, 지름은 테까지 `wide`의 1.12배다. `at`은 벽에서 0.5m 앞이다.
fn dial(rig: &mut Rig, at: Vec3, wide: f32) {
    rig.turned(ClockDial, at - Vec3::Z * 0.5, Quat::IDENTITY, Vec3::new(wide * 0.56, wide * 0.56, 0.55), Vec3::ONE);
}

/// 길이가 `long`인 바늘.
fn hand(rig: &mut Rig, shape: crate::shapes::Shape, at: Vec3, turn: f32, long: f32) {
    rig.turned(shape, at, Quat::from_rotation_z(-turn), Vec3::new(long, long, 0.18), Vec3::ONE);
}

/// 바닥이 아니라 위에서 드리운 막대에 매달려 흔들리는 톱니.
fn hung(b: &&Blade) -> bool {
    b.from.x == b.to.x && b.from.y == b.to.y && b.from.y > 5.0 || b.from.x > SPANS[BELFRY][0] + 40.0
}

/// 막대가 매달린 곳은 지나는 길의 가운데에서 이만큼 위다.
const PIVOT: f32 = 8.0;

/// 태엽 탑에서 늘 움직이는 톱니바퀴, 시곗바늘, 시계추. 매 프레임 그린다.
pub fn alive(out: &mut Vec<Instance>, floor: &Floor, time: f32) {
    let mut rig = Rig::new(out, Vec3::ZERO, Quat::IDENTITY);
    for (n, (room, [from, to], [low, high], z, step)) in TRAINS.into_iter().enumerate() {
        for i in 0..=((to - from) / step) as u32 {
            let seed = n as u32 * 97 + i;
            // 이웃한 톱니는 서로 반대로 돌고, 작을수록 빠르다.
            let (way, wide) = (if i % 2 == 0 { 1.4 } else { -1.4 }, step * (0.75 + random(seed) * 0.4));
            let y = low + (high - low) * random(seed + 41);
            let metal = [1, 0, 0, 2][(random(seed + 83) * 4.0) as usize % 4];
            gear(&mut rig, at(room, [from + i as f32 * step, y, z]), Quat::from_rotation_z(-time * way / wide), wide, metal);
        }
    }
    for (i, (room, x, z, wide, metal)) in DEEP_GEARS.into_iter().enumerate() {
        let way = if i % 2 == 0 { 2.0 } else { -2.0 };
        gear(&mut rig, at(room, [x, -5.0, z]), Quat::from_rotation_y(time * way / wide) * Quat::from_rotation_x(-FRAC_PI_2), wide, metal);
    }
    for (room, face, wide, speed) in FACES {
        let face = at(room, face);
        hand(&mut rig, DialHour, face - Vec3::Z * 0.04, time * speed / 12.0 + 1.0, wide * 0.30);
        hand(&mut rig, DialMinute, face + Vec3::Z * 0.08, time * speed, wide * 0.44);
    }
    // 흔들리는 톱니를 매단 막대. 톱니는 한 틱 늦게 그려지므로 막대도 맞춘다.
    for b in floor.blades.iter().filter(hung) {
        let turn = ((time - DT) / (b.period as f32 * DT) + b.phase) * TAU;
        let tip = b.from.lerp(b.to, 0.5 - turn.cos() * 0.5);
        let rod = tip - (b.from.midpoint(b.to) + Vec3::Y * PIVOT);
        rig.turned(SwingRod, tip - rod / 2.0, Quat::from_rotation_arc(Vec3::NEG_Y, rod.normalize()), Vec3::new(1.0, rod.length() / 2.0, 1.0), Vec3::ONE);
    }
    // 괘종시계의 추
    for (i, (room, foot)) in CASES.into_iter().enumerate() {
        let lean = Quat::from_rotation_z((time * 2.6 + i as f32).sin() * 0.17);
        rig.turned(CaseBob, at(room, foot) + Vec3::new(0.0, 2.4, -0.3), lean, Vec3::ONE, Vec3::ONE);
    }
}

pub fn decor(out: &mut Vec<Instance>, level: &Level) {
    rooms::dress(out, level, &THEME);
    let floor = level.floor.as_ref().expect("성의 층이다");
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
        (STAGE, [0.0, MID * 2.0], 0.0, 9.3, -7.0),
    ] {
        let (west, long) = (SPANS[room][0] + from + 0.5, to - from - 1.0);
        let row = |out: &mut Rig, shape, y, z, step: f32, half: Vec3, color| {
            let count = (long / step).round();
            for i in 0..count as u32 {
                out.turned(shape, v(west + (i as f32 + 0.5) * long / count, y, z), Quat::IDENTITY, half * v(long / count / step, 1.0, 1.0), color);
            }
        };
        row(&mut rig, Wainscot, base, z, 2.0, Vec3::ONE, Vec3::ONE);
        row(&mut rig, CopperDuct, pipe, z + 0.25, 3.0, v(1.5, 0.3, 0.3), hex(AGED[1]) * 1.3);
    }
    for (room, face, wide, _) in FACES {
        dial(&mut rig, at(room, face), wide);
    }
    for (room, foot) in CASES {
        rig.turned(LongCase, at(room, foot) - Vec3::Z * 0.78, Quat::IDENTITY, v(0.85, 4.8, 1.0), Vec3::ONE);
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
        let count = along.length().round().max(1.0);
        for i in 0..count as u32 {
            rig.turned(RackBar, a.lerp(b, i as f32 / count), turn, v(0.23, along.length() / count, 0.23), Vec3::ONE);
        }
        for (end, turn) in [(a, turn * Quat::from_rotation_x(PI)), (b, turn)] {
            rig.turned(RackHead, end, turn, v(0.32, 0.55, 0.32), Vec3::ONE);
        }
    }
    for b in &floor.blades {
        // 톱니가 지나는 바닥의 홈
        if b.from.y < 1.0 && b.from.x == b.to.x && b.radius < 2.0 {
            let long = (b.to.z - b.from.z).abs() + 2.4;
            let middle = b.from.midpoint(b.to).with_y(0.02);
            rig.turned(Box, middle, Quat::IDENTITY, v(1.3, 0.05, long), hex(AGED[0]));
            rig.turned(Box, middle + Vec3::Y * 0.01, Quat::IDENTITY, v(0.5, 0.06, long - 0.4), hex(DARK));
        }
    }
    // 흔들리는 톱니를 매단 틀. 길 양쪽 끝에 다리를 세운다.
    for b in floor.blades.iter().filter(hung) {
        let pivot = b.from.midpoint(b.to) + Vec3::Y * PIVOT;
        rig.turned(SwingAxle, pivot, Quat::IDENTITY, v(0.5, 0.5, 7.8), Vec3::ONE);
        if b.from.x > SPANS[BELFRY][0] + 40.0 {
            for z in [-7.7, 7.7] {
                let foot = pivot.with_z(z) - Vec3::Y * (PIVOT + 1.5);
                for i in 0..4 {
                    rig.turned(DrumShaft, foot + Vec3::Y * i as f32 * 2.65, Quat::IDENTITY, v(0.47, 2.65, 0.47), Vec3::ONE);
                }
                rig.turned(RackHead, foot + Vec3::Y * 10.75, Quat::IDENTITY, v(0.45, 0.7, 0.45), Vec3::ONE);
            }
        }
    }
    towers(&mut rig);
    clutter(&mut rig);
    orgel(&mut rig, level);
    belt(&mut rig, level);
    belfry(&mut rig);
    // 째깍의 무대 바닥에 새긴 커다란 시계판
    // 하얀 탄과 위험 표시가 묻히지 않게 벽의 것보다 어둡다.
    rig.turned(ClockDial, at(STAGE, [MID, 0.0, 0.0]), Quat::from_rotation_x(-FRAC_PI_2), v(6.4, 6.4, 0.055), Vec3::splat(0.68));
}

/// 벽 너머로 솟은 시계탑들. 높이 오른 곳에서 보인다.
fn towers(rig: &mut Rig) {
    // 오르골 방에서는 화면이 북쪽으로도 돌아가므로 세우지 않는다.
    let clear = |x: f32| !(SPANS[ORGEL][0] - 10.0..SPANS[ORGEL][1] + 10.0).contains(&x);
    for (i, x) in (0..62).map(|i| (i, -2.0 + i as f32 * 23.0)).filter(|t| clear(t.1)) {
        let (tall, z) = (17.0 + (i * 7 % 5) as f32 * 1.6, -17.0 - (i % 2) as f32 * 6.0);
        // 종탑의 비탈에서는 내려가는 길을 따라 낮아진다.
        let slope = |x: f32| (48.0 - (x - 1064.0) * 0.22).clamp(0.0, 48.0);
        let base = if x > 1010.0 && x < 1330.0 { slope(x) - 14.0 } else { 0.0 };
        rig.material = BRICK;
        rig.part(Box, [x, base + tall / 2.0 - 30.0, z], [6.0, tall + 60.0, 6.0], if i % 2 == 0 { 0xb67a48 } else { 0xc48a54 });
        rig.material = PLAIN;
        gothic::band(rig.out, Vec3::new(x - 3.2, base + tall + 0.2, z + 3.0), Vec3::new(x + 3.2, base + tall + 0.2, z + 3.0), Quat::IDENTITY, 0xd2c4bc);
        gothic::roof(rig.out, Vec3::new(x, base + tall + 0.2, z), 8.4, 6.4, 0xffffff);
        let face = Vec3::new(x, base + tall - 3.4, z + 3.5);
        dial(rig, face, 4.0);
        hand(rig, DialHour, face, 1.0 + i as f32, 1.2);
        hand(rig, DialMinute, face + Vec3::Z * 0.1, i as f32 * 2.3, 1.76);
        gothic::window(rig.out, face - Vec3::new(0.0, 5.2, 0.5), Quat::IDENTITY, [1.5, 2.6], 0xd2c4bc, Some(hex(0xd8762a) * 0.8));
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
        (STAGE, [MID * 2.0 - 1.6, 0.0, 6.2]),
    ]
    .into_iter()
    .enumerate()
    {
        // 앞쪽에 놓인 것이 길을 가리지 않게 허리보다 낮춘다.
        let (shape, size) = [(CrateStack, 0.62), (GearHeap, 0.8), (SpringCoils, 0.9)][i % 3];
        model(rig.out, shape, at(room, spot) - Vec3::Z * 0.4, Quat::from_rotation_y(random(i as u32 + 900) * 0.8 - 0.4), size);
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
        (STAGE, [3.0, MID * 2.0 - 2.0], 2.6, -7.0, MID * 2.0 - 6.0),
    ] {
        for i in 0..=((to - from) / step) as u32 {
            let [x, y, z] = at(room, [from + i as f32 * step, base, wall]).to_array();
            gothic::lamp(rig.out, Vec3::new(x, y + 0.4, z), Quat::IDENTITY, 0.0, 0xff9a3c);
        }
    }
    rig.material = PLAIN;
}

/// 오르골의 통. 놋쇠 띠를 두르고 네 면에 음을 튕기는 돌기를 박는다.
fn orgel(rig: &mut Rig, level: &Level) {
    let middle = at(ORGEL, [20.0, 0.0, 0.0]);
    let (half, high) = DRUM;
    let v = Vec3::new;
    for side in 0..4 {
        let turn = Quat::from_rotation_y(side as f32 * FRAC_PI_2);
        for i in 0..=(high / 5.0) as u32 {
            let y = (i as f32 * 5.0).clamp(0.3, high - 0.45);
            for k in 0..7 {
                rig.turned(DrumBand, middle + turn * v((k as f32 - 3.0) * half / 3.5, y, half), turn, v(half / 7.0, 0.25, 0.15), Vec3::ONE);
            }
        }
        for n in 0..70 {
            let seed = side * 131 + n;
            let spot = v((random(seed) - 0.5) * (half * 2.0 - 1.6), 1.6 + random(seed + 57) * (high - 3.2), half);
            rig.turned(DrumPin, middle + turn * spot, turn, v(0.27, 0.27, 0.36), Vec3::ONE);
        }
        // 귀퉁이의 꼬인 기둥
        for i in 0..13 {
            rig.turned(DrumShaft, middle + turn * v(half, i as f32 * high / 13.0, half), Quat::IDENTITY, v(0.47, high / 13.0, 0.47), Vec3::ONE);
        }
    }
    // 계단마다 통에서 뻗은 까치발
    for n in 0..15 {
        let foot = tooth(n) - Vec3::Y * 0.95;
        let inward = (middle - foot).with_y(0.0).normalize();
        rig.turned(DrumBracket, foot + inward * 1.5, Quat::from_rotation_arc(Vec3::Z, inward), v(0.25, 0.65, 2.7), Vec3::ONE);
        // 움직이지 않는 계단에만 판자를 깐다.
        if let Some(b) = level.blocks.iter().find(|b| b.look == Look::Prop && (b.center + Vec3::Y * b.half.y).distance(tooth(n)) < 0.1) {
            rig.material = WOOD;
            rig.turned(Box, tooth(n) - Vec3::Y * 0.1, Quat::IDENTITY, Vec3::new(b.half.x * 2.0 + 0.1, 0.24, b.half.z * 2.0 + 0.1), hex(THEME.floor.1));
            rig.material = PLAIN;
        }
    }
    // 바닥에 새긴 다섯 줄 악보
    for i in 0..5 {
        rig.part(Box, [middle.x, 0.02, 12.6 + i as f32 * 1.5], [38.0, 0.04, 0.12], 0x86602a);
    }
    rig.turned(InlaidClef, v(middle.x - 11.0, 0.0, 16.2), Quat::IDENTITY, v(0.8, 0.05, 0.8), Vec3::ONE);
    for i in 3..11 {
        let spot = Vec3::new(middle.x - 17.0 + i as f32 * 3.4, 0.01, 12.6 + (random(i + 300) * 5.0).floor() * 1.5);
        rig.turned(InlaidNote, spot, Quat::IDENTITY, v(1.0, 0.05, 1.0), Vec3::ONE);
    }
}

/// 단마다 남쪽 옆면에 벨트를 굴리는 바퀴를 단다.
fn belt(rig: &mut Rig, level: &Level) {
    let [west, east] = SPANS[BELT];
    let deck = |b: &&Block| (west..east).contains(&b.center.x) && b.half.x > 5.0 && b.half.y < 0.5 && b.half.z > 4.0;
    for b in level.blocks.iter().filter(deck) {
        let face = Vec3::new(b.center.x, b.center.y - 0.15, b.center.z + b.half.z + 0.06);
        let count = (b.half.x * 2.0 / 1.5).round();
        let step = b.half.x * 2.0 / count;
        for i in 0..count as u32 {
            let x = b.center.x - b.half.x + (i as f32 + 0.5) * step;
            rig.turned(BeltFrame, face.with_x(x) - Vec3::Z * 0.06, Quat::IDENTITY, Vec3::new(step / 2.0, 0.42, 0.15), Vec3::ONE);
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
    let bell = at(BELFRY, [38.0, 54.5, -6.6]);
    rig.turned(GreatBell, bell, Quat::IDENTITY, Vec3::new(2.05, 2.3, 2.05), Vec3::ONE);
    rig.turned(BellFrame, bell, Quat::IDENTITY, Vec3::new(3.8, 6.6, 0.4), Vec3::ONE);
    for (from, to) in SLOPES.into_iter().map(|[a, b, _]| (a, b)) {
        let (from, to) = (at(BELFRY, [from.0, from.1, 0.0]), at(BELFRY, [to.0, to.1, 0.0]));
        let turn = Quat::from_rotation_arc(Vec3::X, (to - from).normalize());
        for z in [-7.8, 7.8] {
            for i in 0..=11 {
                let foot = |i: u32| from.lerp(to, i as f32 / 11.0).with_z(z);
                rig.turned(RailPost, foot(i), Quat::IDENTITY, Vec3::new(0.18, 1.56, 0.18), Vec3::ONE);
                if i < 11 {
                    rig.turned(SlopeRail, foot(i).midpoint(foot(i + 1)), turn, Vec3::new((to - from).length() / 22.0, 1.12, 0.1), Vec3::ONE);
                }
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
        rig.turned(ClockDial, Vec3::Z * side * 0.6, Quat::from_rotation_y(if side < 0.0 { PI } else { 0.0 }), Vec3::new(0.44, 0.44, 0.1), Vec3::ONE);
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
    let lying = Quat::from_rotation_x(-FRAC_PI_2);
    rig.part(Cylinder, [0.0, -0.04, 0.0], [3.3, 0.08, 3.3], DARK);
    rig.turned(CogFine, Vec3::ZERO, lying, Vec3::new(1.8, 1.8, 0.08), hex(AGED[2]) * 1.6);
    rig.turned(CogArched, Vec3::Y * 0.1, Quat::from_rotation_y(time * if held { 3.0 } else { 0.5 }) * lying, Vec3::new(1.25, 1.25, 0.08), hex(BRASS) * 1.2);
    rig.part(Cylinder, [0.0, 0.12, 0.0], [0.8, 0.12, 0.8], if held { 0xffe9a8 } else { COPPER });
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
