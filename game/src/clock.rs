//! 태엽 탑의 장식과 보스 째깍.

pub mod court;
pub mod dial;
pub mod echo;
pub mod face;
pub mod nave;
pub mod peal;
pub mod sway;
pub mod tune;
pub mod well;
pub mod wind;
pub mod works;

use glam::{Quat, Vec3};
use sim::{DT, RADIUS, World};
use sim::boss::{Boss, Prop, PropKind, RING_WIDTH};
use sim::arena::Stage;
use sim::castle::{Blade, Floor, Place};
use sim::clock::{BELFRY, BELT, BURST, DIAL, FUSE, HALL, LASH, LASH_ARC, ORGEL, PENDULUM, REV, SHAFT, SPANS, TRACK, YARD, act, charge, lane, licking, swing, waits};
use sim::level::Level;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::dressing::gothic;
use crate::models::{Rig, Theme, hex, prop as model, random};
use crate::{devices, fx};
use crate::render::{BRICK, GLOW, Instance, PLAIN, STONE};
use crate::rooms;
use crate::shapes::Shape::*;

/// 톱니와 관에 입히는 낡은 쇠붙이. 놋쇠, 구리, 무쇠.
const AGED: [u32; 3] = [0x9a8050, 0x665a50, 0x5a5e68];
const IRON: u32 = 0x5b5561;
/// 붉은 구리 기둥을 그을린 쇠빛으로 누르는 곱수.
const SOOT: Vec3 = Vec3::new(0.12, 0.42, 1.3);
const WARN: u32 = fx::DANGER;

pub const THEME: Theme = Theme {
    floor: (STONE, 0xa6a8ac),
    wall: (STONE, 0x82868c),
    hedge: (STONE, 0x74787e),
    trim: 0xaeb0b4,
    cloths: [0x2f8f8a, 0xff8a2b, 0x34699a, 0xb8433a, 0x4f8f4a],
    green: false,
};

/// 방에 혼자일 때 뛰는 열쇠. 태엽이 하나라, 지금 쥐어야 할 때만 그 방에 있는 사람의 것이 뛴다.
fn lone(world: &World, room: usize, on: bool) -> [bool; 2] {
    let here = |i: usize| world.players[i].as_ref().zip(world.level.floor.as_ref()).is_some_and(|(p, floor)| floor.room(p.pos) == room);
    std::array::from_fn(|i| on && here(i))
}

/// `i`가 지금 선 자리에서 감을 태엽. 짝의 것은 누구도 대신 감지 않아 뒤는 늘 꺼져 있다.
pub fn springs(world: &World, i: usize) -> [bool; 2] {
    use sim::clock as rules;
    // 새 종탑에서는 방의 규칙이 저마다 적어 준다.
    if let Some(floor) = world.level.floor.as_ref().filter(|f| f.place == Place::Belfry) {
        return [floor.belfry.keys[i], false];
    }
    let (Some(floor), Some(p)) = (world.level.floor.as_ref().filter(|f| f.place == Place::Clock), &world.players[i]) else { return [false; 2] };
    let room = floor.room(p.pos);
    let (works, x, y) = (&floor.clock, p.pos.x - SPANS[room][0], p.pos.y - RADIUS);
    let near = |at: f32, low: f32| (x - at).abs() < 3.5 && (y - low).abs() < 3.0;
    let shut = |group| !world.level.group_on(group, world.tick);
    let along = |from: f32, to: f32| (from..to).contains(&x) && y.abs() < 3.0;
    let past = |edge: f32| world.players.iter().flatten().all(|p| p.pos.x - SPANS[room][0] > edge);
    // 혼자면 어느 쪽의 태엽이든 제 버튼으로 감는다. 놓아야 할 자리에서는 뜨지 않는다.
    let (keys, alone) = match room {
        YARD => {
            let bell = near(rules::court::BELL.x, rules::court::TERRACE) && shut(rules::FRONT);
            ([near(18.4, 0.0) || bell, near(33.6, rules::court::LANDING) && !world.solo() || bell], world.solo())
        }
        // 짝이 뒤의 톱니나 뭍에 남았으면, 트인 곳을 짝에게서 멀리 돌리라고 하지 않는다.
        HALL => {
            use rules::nave::{PINCH, SHORES};
            ([near(4.0, 0.0) || near(61.5, 0.0) || along(PINCH[1], SHORES[1]) && past(PINCH[1]), along(SHORES[0], PINCH[1] + 2.5) && past(SHORES[0]) && !works.nave.alone], works.nave.alone)
        }
        SHAFT => {
            use rules::well::{CHIME, MIDDLE, TOP, UNDER, stop};
            let bell = shut(CHIME) && world.players.iter().flatten().all(|p| p.pos.y > TOP - 0.5);
            // 둘이면 짝의 접시를, 혼자면 딛고 선 접시를 올린다. 다 올랐으면 감을 것이 없고, 목 밑에서는 다 올라도 망치를 쳐야 한다.
            let end = stop(world);
            let left = end == UNDER || (0..2).any(|n| world.pans()[n] < end - 0.05 && world.aboard(n, i) == world.solo());
            ([bell || (x - MIDDLE).abs() < 7.5 && left; 2], world.solo())
        }
        DIAL => {
            // 혼자면 쥐는 것이 바늘을 세우므로 바닥에서는 뜨지 않는다.
            let bell = rules::dial::aligned(rules::dial::hour(world)).is_some_and(|n| !rules::dial::rung(world)[n] && rules::dial::manned(world, n));
            ([near(4.8, 0.0) && !world.solo() || bell, near(43.2, 0.0) && !world.solo() || bell], world.solo())
        }
        PENDULUM => {
            let gong = rules::sway::landed(world) && shut(rules::sway::TOCK) && x < rules::sway::GATE;
            (std::array::from_fn(|n| gong || sway::KEYS.iter().any(|shore| near(shore[n], 0.0))), works.sway.alone)
        }
        ORGEL => ([x < 12.0 && y < 4.0 || rules::tune::gathered(world) && shut(rules::SONG); 2], world.solo()),
        BELT => ([rules::echo::PANS.iter().any(|&(at, low)| near(at, low)); 2], world.solo()),
        BELFRY => {
            let top = rules::belfry::ready(world) && shut(rules::TOLL);
            ([top || y < rules::belfry::TOP - 1.0 && (8.0..22.0).contains(&x); 2], works.peal.alone)
        }
        _ => return [false; 2],
    };
    [keys[i] || alone && keys[1 - i], false]
}

/// 벽시계: 방, 서쪽 끝에서 잰 자리, 지름, 초침이 도는 빠르기, 남쪽에서 돌아선 각도. 시계판의 방은 `dial`이 그린다.
const FACES: [(usize, [f32; 3], f32, f32, f32); 6] = [
    // 방마다 가는 길의 끝을 막는 큰 시계
    (YARD, [69.4, 18.6, 0.0], 11.0, 0.5, -FRAC_PI_2),
    (PENDULUM, [197.4, 13.4, 1.0], 9.0, 0.7, -FRAC_PI_2),
    (HALL, [62.5, 7.4, -7.5], 4.6, 0.8, 0.0),
    (HALL, [222.5, 7.2, -7.5], 5.0, 1.0, 0.0),
    // 신자석의 끝을 막는 큰 시계. 높이 12m의 톱니벽 위로 온전히 보이게 건다.
    (HALL, [229.4, 19.9, 0.0], 10.0, 0.3, -FRAC_PI_2),
    (PENDULUM, [6.0, 10.0, -6.5], 5.0, 0.8, 0.0),
];

/// 벽에 붙어 도는 톱니의 줄: 방, 처음과 끝의 x, 낮은 쪽과 높은 쪽의 y, 벽의 z, 사이.
const TRAINS: [(usize, [f32; 2], [f32; 2], f32, f32); 8] = [
    (HALL, [12.0, 28.0], [3.0, 8.0], -7.75, 5.0),
    (HALL, [38.0, 54.0], [3.0, 8.0], -7.75, 5.0),
    (HALL, [82.0, 156.0], [5.0, 7.1], -7.75, 6.4),
    (HALL, [180.0, 197.0], [5.0, 7.4], -7.75, 6.0),
    (PENDULUM, [14.0, 85.0], [15.0, 18.4], -6.75, 5.4),
    (BELT, [28.0, 46.0], [8.0, 12.0], -4.75, 6.6),
    (BELT, [75.6, 82.0], [21.0, 25.0], -4.75, 6.4),
    (BELT, [110.0, 117.0], [35.0, 38.0], -4.75, 6.0),
];

/// 구덩이 밑에 누워 도는 톱니: 방, x와 z, 지름, `AGED`의 차례.
const DEEP_GEARS: [(usize, f32, f32, f32, usize); 5] = [
    (HALL, 164.0, -4.5, 8.5, 1),
    (HALL, 171.4, 12.8, 8.5, 0),
    (PENDULUM, 72.6, 1.5, 8.5, 0),
    (PENDULUM, 80.6, -1.5, 8.5, 1),
    (PENDULUM, 86.6, 3.8, 4.4, 2),
];

/// 북쪽 벽에 기대선 괘종시계: 방, 바닥의 자리.
const CASES: [(usize, [f32; 3]); 9] = [
    (YARD, [10.0, 0.0, -7.2]),
    (YARD, [50.5, 7.5, -7.2]),
    (HALL, [5.4, 0.0, -7.2]),
    (HALL, [71.0, 0.0, -7.2]),
    (HALL, [199.0, 2.4, -7.2]),
    (PENDULUM, [4.0, 0.0, -6.2]),
    (PENDULUM, [64.0, 0.0, -6.2]),
    (PENDULUM, [150.0, 0.0, -6.2]),
    (BELT, [5.4, 0.0, -4.2]),
];

/// 저울 우물의 유리 밖, 잘록한 목 양옆의 벽을 뚫은 큰 창: 가운데의 x, 턱의 높이, 폭과 높이의 배율.
const LIGHTS: [[f32; 4]; 2] = [[10.6, 20.0, 1.3, 1.4], [49.4, 20.0, 1.3, 1.4]];

/// 길가의 촛대: 방, 바닥의 자리.
const CANDLES: [(usize, [f32; 3]); 82] = [
    (YARD, [14.0, 0.0, -6.6]),
    (YARD, [14.0, 0.0, 6.6]),
    (YARD, [46.0, 3.75, 1.2]),
    (YARD, [24.0, 0.0, 17.6]),
    (YARD, [55.0, 7.5, -6.6]),
    (YARD, [64.0, 7.5, -6.4]),
    (YARD, [56.6, 7.5, 6.8]),
    (YARD, [66.0, 7.5, 6.8]),
    (HALL, [1.6, 0.0, -6.6]),
    (HALL, [1.6, 0.0, 19.6]),
    (HALL, [6.6, 0.0, 19.6]),
    (HALL, [58.4, 0.0, 19.0]),
    (HALL, [66.0, 0.0, 14.6]),
    (HALL, [74.0, 0.0, -6.2]),
    (HALL, [157.0, 0.0, 5.6]),
    (HALL, [179.0, 0.0, 10.0]),
    (HALL, [180.0, 0.0, -5.8]),
    (HALL, [189.8, 2.4, -7.0]),
    (HALL, [202.0, 2.4, -7.0]),
    (HALL, [211.0, 2.4, -7.0]),
    (HALL, [189.0, 2.2, 12.6]),
    (HALL, [201.0, 2.2, 14.0]),
    (HALL, [220.0, 0.0, -6.6]),
    (SHAFT, [13.0, 0.0, -4.2]),
    (SHAFT, [37.6, 0.0, -4.2]),
    (SHAFT, [10.0, 14.0, -4.2]),
    (SHAFT, [19.8, 14.0, -4.2]),
    (SHAFT, [6.6, 50.0, -4.2]),
    (SHAFT, [11.0, 50.0, -4.2]),
    (SHAFT, [44.0, 50.0, -4.2]),
    (SHAFT, [53.6, 50.0, -4.2]),
    (DIAL, [7.0, 0.0, -4.2]),
    (DIAL, [41.0, 0.0, -4.2]),
    (DIAL, [2.4, 0.0, -4.2]),
    (DIAL, [45.6, 0.0, -4.2]),
    (PENDULUM, [21.6, 12.0, -6.3]),
    (PENDULUM, [50.6, 0.0, -6.3]),
    (PENDULUM, [56.0, 0.0, -6.2]),
    (PENDULUM, [66.0, 0.0, 6.2]),
    (PENDULUM, [95.0, 0.0, -15.0]),
    (PENDULUM, [133.0, 0.0, -15.0]),
    (PENDULUM, [147.0, 0.0, -6.2]),
    (PENDULUM, [159.6, 2.4, -6.2]),
    (PENDULUM, [176.4, 2.4, -6.2]),
    (PENDULUM, [159.6, 2.4, 6.2]),
    (PENDULUM, [176.4, 2.4, 6.2]),
    (PENDULUM, [194.0, 0.0, -6.2]),
    (BELT, [2.6, 0.0, -4.2]),
    (BELT, [21.0, 0.0, -4.2]),
    (BELT, [27.0, 0.0, -4.2]),
    (BELT, [37.0, 0.0, -4.2]),
    (BELT, [50.4, 7.2, -4.2]),
    (BELT, [60.4, 14.4, -4.2]),
    (BELT, [81.6, 14.4, -4.2]),
    (BELT, [91.0, 26.0, -4.2]),
    (BELT, [109.2, 26.0, -4.2]),
    (BELT, [117.0, 26.0, -4.2]),
    (BELT, [109.0, 26.0, -4.2]),
    (ORGEL, [3.2, 1.2, 8.0]),
    (ORGEL, [3.2, 1.2, -8.0]),
    (ORGEL, [20.0, 1.2, 18.6]),
    (ORGEL, [33.0, 1.2, -13.0]),
    (ORGEL, [15.4, 40.0, -4.0]),
    (ORGEL, [24.6, 40.0, -4.0]),
    (ORGEL, [25.5, 40.0, 2.4]),
    (BELFRY, [3.0, 0.0, -6.8]),
    (BELFRY, [27.0, 0.0, -6.8]),
    (BELFRY, [31.5, 48.0, -7.6]),
    (BELFRY, [44.0, 48.0, -7.6]),
    (BELFRY, [44.0, 48.0, 7.6]),
    (BELFRY, [91.0, 36.0, -7.8]),
    (BELFRY, [91.0, 36.0, 7.8]),
    (BELFRY, [151.0, 24.0, -7.8]),
    (BELFRY, [151.0, 24.0, 7.8]),
    (BELFRY, [209.0, 12.0, -7.8]),
    (BELFRY, [209.0, 12.0, 7.8]),
    (BELFRY, [270.0, 0.0, -6.6]),
    (BELFRY, [270.0, 0.0, 6.6]),
    (BELFRY, [283.0, 0.0, -12.0]),
    (BELFRY, [283.0, 0.0, 12.0]),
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
        (YARD, [0.0, 31.0], 0.0, -8.0),
        (YARD, [47.0, 70.0], 7.5, -8.0),
        (HALL, [0.0, 8.0], 0.0, -8.0),
        (HALL, [68.0, 160.0], 0.0, -8.0),
        (HALL, [176.5, 185.0], 0.0, -8.0),
        (HALL, [189.0, 212.0], 2.4, -8.0),
        (HALL, [217.0, 230.0], 0.0, -8.0),
        (PENDULUM, [0.0, 20.0], 0.0, -7.0),
        (PENDULUM, [48.0, 69.0], 0.0, -7.0),
        (PENDULUM, [140.0, 153.0], 0.0, -7.0),
        (PENDULUM, [159.0, 177.0], 2.4, -7.0),
        (PENDULUM, [183.0, 198.0], 0.0, -7.0),
        (BELT, [0.0, 23.0], 0.0, -5.0),
        (BELT, [25.0, 38.0], 0.0, -5.0),
        (BELT, [49.0, 58.0], 7.2, -5.0),
        (BELT, [59.0, 84.0], 14.4, -5.0),
        (BELT, [90.0, 118.0], 26.0, -5.0),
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
            let middle = b.from.midpoint(b.to).with_y(0.005);
            rig.turned(StripIron, middle, wind::laid(true), v(long / 2.0, 5.0, 0.2), Vec3::ONE);
        }
    }
    // 흔들리는 톱니를 매단 틀. 길 양쪽 끝에 다리를 세운다.
    for b in floor.blades.iter().filter(hung) {
        let pivot = b.from.midpoint(b.to) + Vec3::Y * PIVOT;
        let broad = b.from.x > SPANS[BELFRY][0] + 40.0;
        rig.turned(SwingAxle, if broad { pivot.with_z(0.0) } else { pivot }, Quat::IDENTITY, v(0.5, 0.5, if broad { 9.0 } else { 7.8 }), Vec3::ONE);
        if broad {
            for z in [-8.8, 8.8] {
                let foot = pivot.with_z(z) - Vec3::Y * (PIVOT + 1.5);
                for i in 0..4 {
                    rig.turned(DrumShaft, foot + Vec3::Y * i as f32 * 2.65, Quat::IDENTITY, v(0.47, 2.65, 0.47), SOOT);
                }
                rig.turned(RackHead, foot + Vec3::Y * 10.75, Quat::IDENTITY, v(0.45, 0.7, 0.45), Vec3::ONE);
            }
        }
    }
    clutter(&mut rig);
    face::decor(out, level);
    sway::decor(out);
    well::decor(out);
    court::decor(out);
    nave::decor(out);
    dial::decor(out);
    tune::decor(out);
    echo::decor(out);
    peal::decor(out, level);
}

/// 방 가장자리의 부품 상자와 태엽 더미, 벽등.
fn clutter(rig: &mut Rig) {
    for (i, (room, spot)) in [
        (YARD, [7.0, 0.0, 6.8]),
        (YARD, [44.4, 3.75, -6.9]),
        (YARD, [57.0, 7.5, 6.8]),
        (HALL, [2.2, 0.0, 17.0]),
        (HALL, [59.4, 0.0, 17.4]),
        (HALL, [74.0, 0.0, -6.8]),
        (HALL, [156.0, 0.0, -6.8]),
        (HALL, [183.6, 0.0, -6.8]),
        (HALL, [219.0, 0.0, 6.8]),
        (DIAL, [2.0, 0.0, -3.8]),
        (DIAL, [46.0, 0.0, -3.8]),
        (PENDULUM, [2.0, 0.0, 5.8]),
        (PENDULUM, [24.0, 12.0, -6.0]),
        (PENDULUM, [62.0, 0.0, 5.8]),
        (PENDULUM, [142.4, 0.0, 9.0]),
        (PENDULUM, [193.0, 0.0, -5.8]),
        (BELT, [32.6, 0.0, -4.0]),
        (BELT, [50.0, 7.2, -4.0]),
        (BELT, [79.6, 14.4, -4.0]),
        (BELT, [115.4, 26.0, -4.0]),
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
        (PENDULUM, [23.0, 48.0], 14.6, -7.0, 8.0),
        (PENDULUM, [50.0, 68.0], 2.6, -7.0, 8.0),
        (PENDULUM, [146.0, 154.0], 3.0, -7.0, 7.0),
        (PENDULUM, [185.0, 196.0], 3.0, -7.0, 8.0),
        (BELT, [4.0, 37.0], 3.2, -5.0, 8.0),
        (BELT, [55.0, 56.0], 10.4, -5.0, 8.0),
        (BELT, [59.6, 80.0], 17.6, -5.0, 9.0),
        (BELT, [91.0, 118.0], 29.2, -5.0, 8.6),
    ] {
        for i in 0..=((to - from) / step) as u32 {
            let [x, y, z] = at(room, [from + i as f32 * step, base, wall]).to_array();
            gothic::lamp(rig.out, Vec3::new(x, y + 0.4, z), Quat::IDENTITY, 0.0, gothic::style(Place::Clock).lamp);
        }
    }
    rig.material = PLAIN;
}

/// 보스가 만든 물건.
pub fn prop(out: &mut Vec<Instance>, p: &Prop, at: Vec3, time: f32, middle: f32) {
    match p.kind {
        // 너새의 처진 줄은 `garden::nest`가 그린다.
        PropKind::Plate if p.size == sim::garden::nest::KNOT => {}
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
    let size = Vec3::splat(if left < 0.3 { 1.1 } else { 1.0 });
    rig.lucent(BombShell, Vec3::ZERO, Quat::IDENTITY, size, Vec3::ONE);
    // 태엽이 풀릴수록 갈비 사이의 불이 달아오른다.
    let heat = if hot || flying { 1.0 } else { 0.35 + 0.5 * (1.0 - left) };
    devices::inlay(&mut rig, BombCore, Vec3::ZERO, Quat::IDENTITY, size, hex(0xff5a1e), heat);
    // 앞뒤의 시계판. 바늘이 한 바퀴 돌면 터진다.
    for side in [-1.0, 1.0] {
        let face = Quat::from_rotation_y(if side < 0.0 { PI } else { 0.0 });
        rig.turned(ClockDial, Vec3::Z * side * 0.66, face, Vec3::new(0.40, 0.40, 0.1), Vec3::ONE);
        hand(&mut rig, DialMinute, Vec3::Z * side * 0.76, face, (1.0 - left) * TAU, 0.34);
    }
    fx::sprite(rig.out, at, 3.4, (hex(0xff5a1e), 0.15 + 0.6 * (1.0 - left) + if hot { 0.25 } else { 0.0 }), (0, 0.0, 0.0));
    if !flying {
        fx::embers(rig.out, at + Vec3::Y * 0.5, 0.7, 1.0 - left * 0.8, true);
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
    // 눌린 채 남은 시간만큼 둘레의 불 고리가 줄어든다. 비어 있으면 틈의 빛이 숨 쉰다.
    devices::plate(&mut rig, if held { 1.0 } else { 0.0 }, hex(0xffc23a), time);
    if held {
        let left = (p.down as f32 / 60.0).min(1.0);
        fx::floor(rig.out, at + Vec3::Y * 0.3, 2.0 + 4.0 * left, (hex(0xffd84a), 1.0), (3, 0.0));
    }
    if rise < 1.0 {
        for k in 0..6u32 {
            let way = Quat::from_rotation_y(k as f32 * TAU / 6.0) * Vec3::X;
            fx::puff(rig.out, at + way * (1.3 + rise), 1.3, hex(0x6e685f), (k, rise));
        }
    }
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
    // 벼린 톱날 둘이 놋쇠 톱니를 물었다. 닿으면 베이는 것으로 읽힌다.
    rig.turned(CogFine, Vec3::ZERO, spin, Vec3::new(0.66, 0.66, 0.34) * grown, hex(AGED[0]) * 1.3);
    for side in [-1.0, 1.0] {
        rig.turned(SawIron, Vec3::Z * side * 0.26 * grown, spin * Quat::from_rotation_z(side * 0.2), Vec3::new(0.80, 0.80, 0.8) * grown, Vec3::ONE);
    }
    fx::sprite(rig.out, at, 2.4, (hex(WARN), 0.35), (0, 0.0, 0.0));
    if grown >= 1.0 {
        // 바닥을 긁는 데서 불꽃이 튄다.
        let beat = (time * 60.0) as u32;
        fx::sparks(rig.out, at - Vec3::Y * p.size * 0.9 - way * 0.3, (beat % 16) as f32, (6, 4.0), beat / 16);
    }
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
pub fn chain(out: &mut Vec<Instance>, b: &Boss, at: Vec3, time: f32) {
    if let Some(from) = b.chain.filter(|_| b.hp > 0.0) {
        let (from, to) = (from + Vec3::Y * 0.3, at - Vec3::Y * 0.4);
        devices::cord(out, CordChain, from, to, 2.4);
        // 팽팽한 고리를 따라 달궈진 빛이 판에서 째깍에게로 달린다.
        wind::stream(out, from, to, hex(wind::GOLD), time);
        out.push(crate::models::instance(CogFine, at - Vec3::Y * 0.5, Quat::from_rotation_x(FRAC_PI_2), Vec3::new(0.8, 0.8, 0.5), (hex(AGED[2]) * 1.3).extend(1.0), PLAIN));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::castle::Place;

    /// 기둥에 부딪칠 줄만 금빛이다.
    #[test]
    fn a_lane_into_a_pillar_turns_gold() {
        let level = Level::of(Place::Belfry);
        let stage = &level.floor.as_ref().unwrap().stage;
        let post = stage.posts[0].0;
        // 당목은 모자라면 `STRETCH`만큼 더 내딛는다.
        for (back, gold) in [(8.0, true), (24.0, false)] {
            let way = (post - stage.center.unwrap()).normalize();
            let at = post - way * back + Vec3::Y * 1.4;
            assert!(stage.holds(at, 0.0), "{back}");
            let mut b = Boss::new(Place::Belfry, at, 1.5, 100.0);
            (b.act, b.ticks, b.facing) = (act::CHARGE, 60, way);
            let mut out = vec![];
            omen(&mut out, &b, stage, at);
            let color = hex(if gold { 0xffd23a } else { WARN });
            assert!(!out.is_empty() && out.iter().all(|i| i.color.truncate() == color), "{back}");
        }
    }
}
