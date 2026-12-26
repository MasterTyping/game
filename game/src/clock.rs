//! 태엽 탑의 장식과 보스 째깍.

pub mod face;
pub mod sway;
pub mod works;

use glam::{Quat, Vec3};
use sim::DT;
use sim::boss::{Boss, Prop, PropKind, RING_WIDTH};
use sim::arena::Stage;
use sim::castle::{Blade, Floor, Place};
use sim::clock::{BELFRY, BELT, BURST, DIAL, DRUM, FUSE, HALL, LASH, LASH_ARC, ORGEL, PENDULUM, REV, SHAFT, SLOPES, SPANS, TRACK, YARD, act, charge, lane, licking, swing, tooth, waits};
use sim::level::{Block, Level, Look};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::dressing::gothic;
use crate::models::{DARK, Rig, Theme, hex, prop as model, random};
use crate::fx;
use crate::render::{BRICK, GLOW, Instance, PLAIN, STONE};
use crate::rooms;
use crate::shapes::Shape::*;

const BRASS: u32 = 0xe2a93b;
const COPPER: u32 = 0xc8703f;
/// 톱니와 관에 입히는 낡은 쇠붙이. 놋쇠, 구리, 무쇠.
const AGED: [u32; 3] = [0x9a8050, 0x665a50, 0x5a5e68];
const IRON: u32 = 0x5b5561;
/// 붉은 구리 기둥을 그을린 쇠빛으로 누르는 곱수.
const SOOT: Vec3 = Vec3::new(0.40, 0.52, 0.68);
/// 오르골의 놋쇠 띠와 돌기가 장난감처럼 반짝이지 않게 누르는 곱수.
const DULL: Vec3 = Vec3::new(0.36, 0.38, 0.42);
const WARN: u32 = fx::DANGER;

pub const THEME: Theme = Theme {
    floor: (STONE, 0xa6a8ac),
    wall: (STONE, 0x82868c),
    hedge: (STONE, 0x74787e),
    trim: 0xaeb0b4,
    cloths: [0x2f8f8a, 0xff8a2b, 0x34699a, 0xb8433a, 0x4f8f4a],
    green: false,
};


/// 벽시계: 방, 서쪽 끝에서 잰 자리, 지름, 초침이 도는 빠르기, 남쪽에서 돌아선 각도. 시계판 방에서는 벽 전체가 시계다.
const FACES: [(usize, [f32; 3], f32, f32, f32); 15] = [
    // 방마다 가는 길의 끝을 막는 큰 시계
    (YARD, [69.4, 18.6, 0.0], 11.0, 0.5, -FRAC_PI_2),
    (PENDULUM, [187.4, 16.6, -2.5], 8.5, 0.7, -FRAC_PI_2),
    (BELFRY, [296.0, 12.6, 0.0], 11.0, 0.4, -FRAC_PI_2),
    // 종탑의 천장이 낮아지는 턱마다 하나씩. 비탈을 달려 내려가는 내내 앞에 보인다.
    (BELFRY, [98.5, 56.8, 0.0], 8.4, 0.5, -FRAC_PI_2),
    (BELFRY, [154.5, 44.8, 0.0], 8.4, 0.6, -FRAC_PI_2),
    (BELFRY, [210.5, 32.8, 0.0], 8.4, 0.7, -FRAC_PI_2),
    (HALL, [9.0, 7.0, -7.5], 4.6, 0.8, 0.0),
    (HALL, [222.5, 7.2, -7.5], 5.0, 1.0, 0.0),
    // 신자석의 끝을 막는 큰 시계. 높이 12m의 톱니벽 위로 온전히 보이게 건다.
    (HALL, [229.4, 19.9, 0.0], 10.0, 0.3, -FRAC_PI_2),
    (SHAFT, [16.0, 6.5, -4.5], 5.0, 0.7, 0.0),
    (SHAFT, [40.0, 32.2, -4.5], 13.0, 0.4, 0.0),
    (DIAL, [24.0, 15.0, -4.5], 29.0, 0.12, 0.0),
    (PENDULUM, [6.0, 10.0, -6.5], 5.0, 0.8, 0.0),
    (PENDULUM, [143.0, 12.0, -6.5], 7.0, 0.5, 0.0),
    (BELFRY, [15.0, 43.0, -7.5], 9.0, 0.6, 0.0),
];

/// 벽에 붙어 도는 톱니의 줄: 방, 처음과 끝의 x, 낮은 쪽과 높은 쪽의 y, 벽의 z, 사이.
const TRAINS: [(usize, [f32; 2], [f32; 2], f32, f32); 8] = [
    (HALL, [16.0, 54.0], [6.6, 8.0], -7.75, 5.0),
    (HALL, [82.0, 156.0], [5.0, 7.1], -7.75, 6.4),
    (HALL, [180.0, 197.0], [5.0, 7.4], -7.75, 6.0),
    (PENDULUM, [14.0, 85.0], [15.0, 18.4], -6.75, 5.4),
    (PENDULUM, [150.0, 196.0], [12.0, 18.0], -6.75, 5.6),
    (BELT, [6.0, 116.0], [8.0, 11.0], -4.75, 7.4),
    (BELT, [12.0, 116.0], [19.5, 22.6], -4.75, 7.0),
    (BELT, [12.0, 116.0], [34.0, 37.0], -4.75, 6.6),
];

/// 구덩이 밑에 누워 도는 톱니: 방, x와 z, 지름, `AGED`의 차례.
const DEEP_GEARS: [(usize, f32, f32, f32, usize); 6] = [
    (HALL, 164.0, -1.5, 8.5, 1),
    (HALL, 172.4, 1.8, 8.5, 0),
    (PENDULUM, 72.6, 1.5, 8.5, 0),
    (PENDULUM, 80.6, -1.5, 8.5, 1),
    (PENDULUM, 86.6, 3.8, 4.4, 2),
    (PENDULUM, 165.5, -2.5, 5.0, 0),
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
    (PENDULUM, [152.0, 0.0, -6.2]),
    (BELT, [6.0, 0.0, -4.2]),
    (BELFRY, [270.0, 0.0, -7.2]),
];

/// 갱의 북쪽 벽을 뚫은 큰 창: 가운데의 x, 턱의 높이, 폭과 높이의 배율. 턱은 앞에 선 사람의 머리보다 높다.
const LIGHTS: [[f32; 4]; 7] = [
    [31.5, 3.0, 1.5, 2.0],
    [9.5, 26.0, 1.45, 1.6],
    [17.5, 26.0, 1.45, 1.6],
    [50.3, 17.0, 1.1, 1.5],
    [35.2, 43.8, 1.3, 1.25],
    [42.2, 43.8, 1.3, 1.25],
    [49.2, 43.8, 1.3, 1.25],
];

/// 길가의 촛대: 방, 바닥의 자리.
const CANDLES: [(usize, [f32; 3]); 87] = [
    (YARD, [14.0, 0.0, -6.6]),
    (YARD, [30.0, 0.0, -6.6]),
    (YARD, [14.0, 0.0, 8.0]),
    (YARD, [55.0, 7.5, -6.6]),
    (YARD, [64.0, 7.5, -6.4]),
    (YARD, [56.0, 7.5, 9.0]),
    (YARD, [66.0, 7.5, 9.0]),
    (HALL, [38.0, 0.0, -6.2]),
    (HALL, [38.0, 0.0, 7.0]),
    (HALL, [52.0, 0.0, 7.0]),
    (HALL, [66.0, 0.0, 7.0]),
    (HALL, [74.0, 0.0, -6.2]),
    (HALL, [157.0, 0.0, 5.6]),
    (HALL, [180.0, 0.0, 5.6]),
    (HALL, [180.0, 0.0, -5.8]),
    (HALL, [190.0, 0.0, 5.6]),
    (HALL, [200.0, 0.0, -5.8]),
    (HALL, [200.0, 0.0, 5.6]),
    (HALL, [210.0, 0.0, 5.6]),
    (HALL, [224.0, 0.0, 5.4]),
    (SHAFT, [25.0, 14.0, -4.2]),
    (SHAFT, [50.0, 14.0, -4.2]),
    (SHAFT, [27.0, 23.5, -4.2]),
    (SHAFT, [44.5, 23.5, -4.2]),
    (SHAFT, [26.0, 41.0, -4.2]),
    (SHAFT, [51.5, 41.0, -4.2]),
    (SHAFT, [12.5, 50.0, -4.2]),
    (SHAFT, [19.0, 50.0, -4.2]),
    (DIAL, [7.0, 0.0, -4.2]),
    (DIAL, [41.0, 0.0, -4.2]),
    (DIAL, [2.4, 15.0, -4.2]),
    (DIAL, [45.6, 15.0, -4.2]),
    (PENDULUM, [31.0, 12.0, -6.3]),
    (PENDULUM, [38.0, 12.0, -6.3]),
    (PENDULUM, [46.0, 12.0, -6.3]),
    (PENDULUM, [56.0, 0.0, -6.2]),
    (PENDULUM, [66.0, 0.0, 6.2]),
    (PENDULUM, [95.0, 0.0, -15.0]),
    (PENDULUM, [95.0, 0.0, 15.0]),
    (PENDULUM, [133.0, 0.0, -15.0]),
    (PENDULUM, [133.0, 0.0, 15.0]),
    (PENDULUM, [147.0, 0.0, 6.2]),
    (PENDULUM, [157.0, 0.0, -6.2]),
    (PENDULUM, [175.0, 0.0, 6.2]),
    (PENDULUM, [187.0, 0.0, 6.2]),
    (ORGEL, [2.0, 0.0, 6.0]),
    (ORGEL, [2.0, 0.0, 18.0]),
    (ORGEL, [2.0, 0.0, -12.0]),
    (ORGEL, [16.0, 0.0, -18.5]),
    (ORGEL, [38.0, 0.0, -12.0]),
    (ORGEL, [38.0, 0.0, 8.0]),
    (ORGEL, [13.8, 40.0, 0.0]),
    (ORGEL, [13.8, 40.0, 6.3]),
    (ORGEL, [26.2, 40.0, -1.5]),
    (BELT, [12.0, 0.0, -4.2]),
    (BELT, [32.0, 0.0, -4.2]),
    (BELT, [47.0, 0.0, -4.2]),
    (BELT, [68.0, 0.0, -4.2]),
    (BELT, [93.0, 0.0, -4.2]),
    (BELT, [110.0, 0.0, -4.2]),
    (BELT, [33.0, 13.0, -4.2]),
    (BELT, [46.0, 13.0, -4.2]),
    (BELT, [58.5, 13.0, -4.2]),
    (BELT, [90.0, 13.0, -4.2]),
    (BELT, [108.0, 13.0, -4.2]),
    (BELT, [15.0, 26.0, -4.2]),
    (BELT, [28.0, 26.0, -4.2]),
    (BELT, [83.0, 26.0, -4.2]),
    (BELT, [94.0, 26.0, -4.2]),
    (BELT, [109.0, 26.0, -4.2]),
    (BELFRY, [13.0, 0.0, -6.8]),
    (BELFRY, [27.0, 0.0, -6.8]),
    (BELFRY, [31.5, 48.0, -13.0]),
    (BELFRY, [45.0, 48.0, -9.5]),
    (BELFRY, [45.0, 48.0, 9.5]),
    (BELFRY, [92.5, 36.0, -13.4]),
    (BELFRY, [92.5, 36.0, 13.4]),
    (BELFRY, [151.0, 24.0, -13.4]),
    (BELFRY, [151.0, 24.0, 13.4]),
    (BELFRY, [209.0, 12.0, -13.4]),
    (BELFRY, [209.0, 12.0, 13.4]),
    (BELFRY, [268.0, 0.0, -13.5]),
    (BELFRY, [268.0, 0.0, 13.5]),
    (BELFRY, [281.0, 0.0, -13.5]),
    (BELFRY, [281.0, 0.0, 13.5]),
    (BELFRY, [293.5, 0.0, -6.8]),
    (BELFRY, [293.5, 0.0, 6.8]),
];

/// 출구를 지키는 석상: 방, 바닥의 자리, 남쪽에서 돌아선 각도.
const STATUES: [(usize, [f32; 3], f32); 10] = [
    (YARD, [68.6, 7.5, -4.2], -FRAC_PI_2),
    (YARD, [68.6, 7.5, 4.2], -FRAC_PI_2),
    (HALL, [228.4, 0.0, -4.2], -FRAC_PI_2),
    (HALL, [228.4, 0.0, 4.2], -FRAC_PI_2),
    (BELFRY, [294.6, 0.0, -4.4], -FRAC_PI_2),
    (BELFRY, [294.6, 0.0, 4.4], -FRAC_PI_2),
    (BELFRY, [274.5, 0.0, -13.8], 0.0),
    (BELFRY, [274.5, 0.0, 13.8], PI),
    (BELFRY, [287.0, 0.0, -13.8], 0.0),
    (BELFRY, [287.0, 0.0, 13.8], PI),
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
fn dial(rig: &mut Rig, at: Vec3, wide: f32, turn: Quat) {
    // 큰 시계판은 뒤에서 달빛이 비친다. 벽을 다 덮는 것 앞에서는 은빛 윤곽의 사람이 묻히므로 어둡게 둔다.
    let color = match wide {
        w if w > 8.0 => {
            rig.material = GLOW;
            // 갱의 것은 눈앞에 있고, 신자석의 것은 70m 너머 안개 속에 있다.
            hex(0xa8c0f0) * if w > 20.0 { 0.36 } else if w > 12.0 { 0.5 } else { 1.1 }
        }
        _ => Vec3::splat(0.8),
    };
    rig.turned(ClockDial, at - turn * Vec3::Z * 0.5, turn, Vec3::new(wide * 0.56, wide * 0.56, 0.55), color);
    rig.material = PLAIN;
}

fn statue(rig: &mut Rig, at: Vec3, turn: f32) {
    rig.material = BRICK;
    rig.turned(HoodedStatue, at, Quat::from_rotation_y(turn), Vec3::splat(1.3), hex(THEME.trim));
    rig.material = PLAIN;
}

/// 길이가 `long`인 바늘.
fn hand(rig: &mut Rig, shape: crate::shapes::Shape, at: Vec3, face: Quat, turn: f32, long: f32) {
    rig.turned(shape, at, face * Quat::from_rotation_z(-turn), Vec3::new(long, long, 0.18), Vec3::ONE);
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
    for (room, face, wide, speed, turn) in FACES {
        let (face, turn) = (at(room, face), Quat::from_rotation_y(turn));
        hand(&mut rig, DialHour, face - turn * Vec3::Z * 0.04, turn, time * speed / 12.0 + 1.0, wide * 0.30);
        hand(&mut rig, DialMinute, face + turn * Vec3::Z * 0.08, turn, time * speed, wide * 0.44);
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
    // 북쪽 벽을 두르는 나무판: 방, 처음과 끝, 바닥, 벽의 z
    for (room, [from, to], base, z) in [
        (YARD, [0.0, 46.0], 0.0, -8.0),
        (YARD, [46.0, 70.0], 7.5, -8.0),
        (HALL, [0.0, 160.0], 0.0, -8.0),
        (HALL, [176.5, 230.0], 0.0, -8.0),
        (SHAFT, [0.0, 58.0], 0.0, -5.0),
        (PENDULUM, [0.0, 20.0], 0.0, -7.0),
        (PENDULUM, [48.0, 69.0], 0.0, -7.0),
        (PENDULUM, [139.0, 163.0], 0.0, -7.0),
        (PENDULUM, [168.0, 198.0], 0.0, -7.0),
        (BELT, [0.0, 34.0], 0.0, -5.0),
        (BELT, [42.0, 70.0], 0.0, -5.0),
        (BELT, [90.0, 118.0], 0.0, -5.0),
    ] {
        let (west, long) = (SPANS[room][0] + from + 0.5, to - from - 1.0);
        let row = |out: &mut Rig, shape, y, z, step: f32, half: Vec3, color| {
            let count = (long / step).round();
            for i in 0..count as u32 {
                out.turned(shape, v(west + (i as f32 + 0.5) * long / count, y, z), Quat::IDENTITY, half * v(long / count / step, 1.0, 1.0), color);
            }
        };
        // 붉은 널이 돌벽을 갈색으로 물들이지 않게 그을린 참나무로 누른다.
        row(&mut rig, Wainscot, base, z, 2.0, Vec3::ONE, v(0.34, 0.42, 0.52));
    }
    for (room, face, wide, _, turn) in FACES {
        dial(&mut rig, at(room, face), wide, Quat::from_rotation_y(turn));
    }
    let style = gothic::style(Place::Clock);
    for (n, [x, y, wide, tall]) in LIGHTS.into_iter().enumerate() {
        crate::hall::window(rig.out, at(SHAFT, [x, y, -5.0]), Quat::IDENTITY, v(wide, tall, 1.0), hex(style.stone), hex(style.panes[n % 2]));
    }
    for (room, foot, turn) in STATUES {
        statue(&mut rig, at(room, foot), turn);
    }
    // 멀리서 보는 시계판의 방은 화면보다 좁다. 양옆의 빈 어둠을 벽으로 잇는다.
    rig.material = STONE;
    rig.turned(HallSheet, at(DIAL, [24.0, 10.0, -6.3]), Quat::IDENTITY, v(130.0, 100.0, 1.0), hex(THEME.wall.1) * 0.6);
    rig.material = PLAIN;
    // 가는 길을 따라 선 촛대. 톱니와 발판이 지나는 자리는 비운다.
    for (room, [x, y, z]) in CANDLES {
        gothic::candelabrum(rig.out, at(room, [x, y, z]), Quat::IDENTITY, hex(gothic::style(Place::Clock).lamp));
    }
    for (room, foot) in CASES {
        rig.turned(LongCase, at(room, foot) - Vec3::Z * 0.78, Quat::IDENTITY, v(0.85, 4.8, 1.0), Vec3::ONE);
    }
    // 움직이는 발판이 다니는 길. 위에 선 사람을 꿰지 않게, 오르내리는 발판의 기둥은 옆에 세운다.
    for m in floor.movers.iter().filter(|m| m.arm.is_none()) {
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
        let broad = b.from.x > SPANS[BELFRY][0] + 40.0;
        rig.turned(SwingAxle, pivot, Quat::IDENTITY, v(0.5, 0.5, if broad { 14.8 } else { 7.8 }), Vec3::ONE);
        if broad {
            for z in [-14.7, 14.7] {
                let foot = pivot.with_z(z) - Vec3::Y * (PIVOT + 1.5);
                for i in 0..4 {
                    rig.turned(DrumShaft, foot + Vec3::Y * i as f32 * 2.65, Quat::IDENTITY, v(0.47, 2.65, 0.47), SOOT);
                }
                rig.turned(RackHead, foot + Vec3::Y * 10.75, Quat::IDENTITY, v(0.45, 0.7, 0.45), Vec3::ONE);
            }
        }
    }
    clutter(&mut rig);
    orgel(&mut rig, level);
    pipes(rig.out);
    belt(&mut rig, level);
    belfry(&mut rig);
    face::decor(out, level);
    sway::decor(out);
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
        (PENDULUM, [136.0, 0.0, -6.0]),
        (PENDULUM, [149.0, 0.0, 5.8]),
        (PENDULUM, [193.0, 0.0, -5.8]),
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
        (PENDULUM, [8.0, 18.0], 2.6, -7.0, 9.0),
        (PENDULUM, [22.0, 48.0], 14.6, -7.0, 8.0),
        (PENDULUM, [50.0, 68.0], 2.6, -7.0, 8.0),
        (PENDULUM, [142.0, 162.0], 2.6, -7.0, 9.0),
        (PENDULUM, [170.0, 196.0], 2.6, -7.0, 8.0),
        (BELT, [4.0, 116.0], 2.6, -5.0, 14.0),
        (BELT, [6.0, 112.0], 15.6, -5.0, 14.0),
        (BELT, [12.0, 116.0], 28.6, -5.0, 14.0),
        (BELFRY, [4.0, 28.0], 3.0, -8.0, 11.0),
        (BELFRY, [4.0, 28.0], 25.0, -8.0, 11.0),
    ] {
        for i in 0..=((to - from) / step) as u32 {
            let [x, y, z] = at(room, [from + i as f32 * step, base, wall]).to_array();
            gothic::lamp(rig.out, Vec3::new(x, y + 0.4, z), Quat::IDENTITY, 0.0, gothic::style(Place::Clock).lamp);
        }
    }
    rig.material = PLAIN;
}

/// 오르골을 둘러싼 벽의 관. 벽과 함께 바깥에서는 보이지 않는 도형으로 세운다.
fn pipes(out: &mut Vec<Instance>) {
    let mut rig = Rig::new(out, at(ORGEL, [20.0, 0.0, 0.0]), Quat::IDENTITY);
    for side in 0..4 {
        let turn = Quat::from_rotation_y(side as f32 * FRAC_PI_2);
        for i in 0..20 {
            let x = i as f32 - 9.5;
            let tall = 38.0 - x.abs() * 2.2;
            let foot = turn * Vec3::new(x * 0.78, -2.0, -26.9);
            rig.turned(HallShaft, foot, turn, Vec3::new(0.65, tall / 3.0, 1.0), hex(0xc0c4cc));
            rig.turned(HallLunette, foot + turn * Vec3::new(0.0, 5.0, 0.6), turn, Vec3::new(0.07, 0.2, 1.0), hex(DARK));
        }
    }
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
                rig.turned(DrumBand, middle + turn * v((k as f32 - 3.0) * half / 3.5, y, half), turn, v(half / 7.0, 0.25, 0.15), DULL);
            }
        }
        for n in 0..70 {
            let seed = side * 131 + n;
            let spot = v((random(seed) - 0.5) * (half * 2.0 - 1.6), 1.6 + random(seed + 57) * (high - 3.2), half);
            rig.turned(DrumPin, middle + turn * spot, turn, v(0.2, 0.2, 0.3), DULL);
        }
        // 귀퉁이의 꼬인 기둥
        for i in 0..13 {
            rig.turned(DrumShaft, middle + turn * v(half, i as f32 * high / 13.0, half), Quat::IDENTITY, v(0.47, high / 13.0, 0.47), SOOT * v(0.32, 0.45, 0.55));
        }
    }
    // 계단마다 통에서 뻗은 까치발
    for n in 0..15 {
        let foot = tooth(n) - Vec3::Y * 0.95;
        let inward = (middle - foot).with_y(0.0).normalize();
        rig.turned(DrumBracket, foot + inward * 1.5, Quat::from_rotation_arc(Vec3::Z, inward), v(0.25, 0.65, 2.7), Vec3::ONE);
        // 움직이지 않는 계단에만 판돌을 깐다.
        if let Some(b) = level.blocks.iter().find(|b| b.look == Look::Prop && (b.center + Vec3::Y * b.half.y).distance(tooth(n)) < 0.1) {
            rig.material = STONE;
            rig.turned(Box, tooth(n) - Vec3::Y * 0.1, Quat::IDENTITY, Vec3::new(b.half.x * 2.0 + 0.1, 0.24, b.half.z * 2.0 + 0.1), hex(THEME.floor.1));
            rig.material = PLAIN;
        }
    }
    // 바닥에 새긴 다섯 줄 악보
    for i in 0..5 {
        rig.part(Box, [middle.x, 0.02, 12.6 + i as f32 * 1.5], [38.0, 0.04, 0.12], 0x8c8e92);
    }
    rig.turned(InlaidClef, v(middle.x - 11.0, 0.0, 16.2), Quat::IDENTITY, v(0.8, 0.05, 0.8), Vec3::splat(0.5));
    for i in 3..11 {
        let spot = Vec3::new(middle.x - 17.0 + i as f32 * 3.4, 0.01, 12.6 + (random(i + 300) * 5.0).floor() * 1.5);
        rig.turned(InlaidNote, spot, Quat::IDENTITY, v(1.0, 0.05, 1.0), Vec3::splat(0.5));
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
            rig.turned(Box, Vec3::new(x, b.center.y + b.half.y + 0.03, 0.0), Quat::IDENTITY, Vec3::new(0.16, 0.05, b.half.z * 1.9), hex(IRON));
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
        for z in [-14.8, 14.8] {
            for i in 0..=11 {
                let foot = |i: u32| from.lerp(to, i as f32 / 11.0).with_z(z);
                rig.turned(RailPost, foot(i), Quat::IDENTITY, Vec3::new(0.18, 1.56, 0.18), Vec3::ONE);
                if i < 11 {
                    rig.turned(SlopeRail, foot(i).midpoint(foot(i + 1)), turn, Vec3::new((to - from).length() / 22.0, 1.12, 0.1), Vec3::ONE);
                }
            }
        }
        // 비탈에 가로지른 디딤돌
        for i in 1..15 {
            rig.material = STONE;
            rig.turned(Box, from.lerp(to, i as f32 / 15.0) + Vec3::Y * 0.02, turn, Vec3::new(0.35, 0.06, 29.0), hex(THEME.trim));
            rig.material = PLAIN;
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
        for way in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
            fx::lane(rig.out, at - Vec3::Y * p.size, way, (BURST.0 * BURST.1 as f32 * DT + RING_WIDTH, BURST.2 + RING_WIDTH), (hex(WARN), 0.95), 1.0 - left / 0.3);
        }
    }
    // 남은 시간만큼 느려지는 태엽. 시간의 제곱을 따라 돌아 부드럽게 멈춘다.
    rig.turned(WindKey, Vec3::Y * 1.15, Quat::from_rotation_y(left * left * 40.0), Vec3::splat(0.42), Vec3::ONE);
}

/// 사슬 발판. 솟아오르고, 눌리면 내려앉아 빛난다.
fn plate(out: &mut Vec<Instance>, p: &Prop, at: Vec3, time: f32) {
    let rise = (p.ticks as f32 / 30.0).min(1.0);
    let held = p.down > 0;
    let mut rig = Rig::new(out, at + Vec3::Y * (if held { -0.16 } else { -0.04 } - (1.0 - rise) * 0.4), Quat::IDENTITY);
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
    let waiting = waits(p);
    // 좁은 무대의 톱니는 구르기 전까지 쪽을 갖지 않는다.
    let way = p.vel.normalize_or(Vec3::X * (middle - at.x).signum());
    let mut rig = Rig::new(out, at, Quat::from_rotation_arc(Vec3::X, way));
    if waiting {
        let long = if p.vel == Vec3::ZERO { 24.0 } else { TRACK } * (p.ticks as f32 / REV as f32).min(1.0);
        fx::lane(rig.out, at - Vec3::Y * p.size, way, (long, 0.82), (hex(WARN), 0.95), (p.ticks as f32 / REV as f32).min(1.0));
    }
    let spin = Quat::from_rotation_z(if waiting { -time * 14.0 } else { -at.dot(way) / p.size });
    let grown = (p.ticks as f32 / 12.0).min(1.0);
    rig.turned(Gear, Vec3::ZERO, spin, Vec3::new(0.86, 0.86, 1.6) * grown, hex(COPPER));
    let front = spin * Quat::from_rotation_x(FRAC_PI_2);
    rig.turned(Ring, Vec3::ZERO, front, Vec3::new(1.3, 5.0, 1.3) * grown, hex(BRASS));
    rig.turned(Cylinder, Vec3::ZERO, front, Vec3::new(0.5, 0.8, 0.5) * grown, hex(IRON));
}

/// 째깍이 곧 할 일을 바닥에 알린다. 그은 자리가 맞는 자리다.
pub fn omen(out: &mut Vec<Instance>, b: &Boss, stage: &Stage, at: Vec3) {
    if b.hp <= 0.0 {
        return;
    }
    let ground = at - Vec3::Y * 1.35;
    if b.act == act::CHARGE && b.dazed == 0 {
        let (ready, left) = charge(b);
        // 달릴 길. 알리는 동안 차오르고, 기둥이나 턱에 닿으면 금빛으로 알려 꾀어낸 것을 안다.
        if ready > 0.0 && left > 0.0 {
            let (end, crash) = lane(b, stage, at);
            let color = hex(if crash { 0xffd23a } else { WARN });
            fx::lane(out, ground - Vec3::Y * 0.05, b.facing, ((end - at).length() + b.radius, b.radius), (color, 0.95), ready);
        }
    }
    if b.act == act::HOP && b.dazed == 0 && (act::LEAP..act::LAND).contains(&b.ticks) {
        // 뛰어오른 뒤 내릴 자리
        fx::mark(out, b.mark, b.radius * 2.0, (b.ticks - act::LEAP) as f32 / (act::LAND - act::LEAP) as f32);
    }
    if let Some((way, ready)) = licking(b).filter(|_| b.dazed == 0) {
        // 긴 바늘이 훑을 넓이의 끝이 도는 쪽으로 갈라지며 달아오른다.
        let toward = (-b.facing.z).atan2(b.facing.x);
        let count = 24;
        for i in 0..=(count as f32 * ready.min(1.0)) as u32 {
            let turn = |n: f32| toward + way * LASH_ARC * (n / count as f32 * 2.0 - 1.0);
            if stage.holds(ground + Quat::from_rotation_y(turn(i as f32)) * Vec3::X * LASH, 0.0) {
                fx::bend(out, ground - Vec3::Y * 0.05, (LASH, 0.16), [turn(i as f32 - 0.5), turn(i as f32 + 0.5)], false);
            }
        }
    }
    for (level, ticks) in b.over.iter().map(|l| (l.act, l.level, l.ticks)).chain([(b.act, b.level, b.ticks)]).filter(|l| l.0 == act::PENDULUM).map(|l| (l.1, l.2)) {
        // 다음 물결이 나올 쪽의 테를 가운데부터 채운다.
        if let Some((side, ready)) = swing(level, ticks) {
            let west = if side < 0.0 { PI } else { 0.0 };
            fx::bend(out, stage.center.unwrap_or_default() + Vec3::Y * 0.1, (face::EDGE, RING_WIDTH), [west - ready * 1.2, west + ready * 1.2], false);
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
        rig.part(Ring, [0.0, -0.5, 0.0], [1.5, 2.6, 1.5], IRON);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::castle::Place;

    /// 기둥에 부딪칠 줄만 금빛이다.
    #[test]
    fn a_lane_into_a_pillar_turns_gold() {
        let level = Level::of(Place::Clock);
        let stage = &level.floor.as_ref().unwrap().stage;
        let post = stage.posts[0].0;
        for (back, gold) in [(8.0, true), (20.0, false)] {
            let way = (post - stage.center.unwrap()).normalize();
            let at = post - way * back + Vec3::Y * 1.4;
            let mut b = Boss::new(Place::Clock, at, 1.5, 100.0);
            (b.act, b.ticks, b.facing) = (act::CHARGE, 60, way);
            let mut out = vec![];
            omen(&mut out, &b, stage, at);
            let color = hex(if gold { 0xffd23a } else { WARN });
            assert!(!out.is_empty() && out.iter().all(|i| i.color.truncate() == color), "{back}");
        }
    }
}
