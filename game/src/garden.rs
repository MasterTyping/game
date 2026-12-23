//! 바람의 정원과 안뜰, 모리의 상점, 보스 팔랑.

mod wall;
mod yard;

use glam::{Quat, Vec3};
use sim::boss::{Boss, Hazard, Prop, PropKind, TWISTER_HEIGHT};
use sim::garden::{BLOW, FAN_GAP, LANE_HALF, SPANS, act, aimed, fan, lane};
use sim::castle::Place;
use sim::level::{Level, Look};
use sim::{DT, World};
use std::f32::consts::{FRAC_PI_2, TAU};

use crate::models::{glare, DARK, Rig, Theme, WHITE, hex, random, theme};
use crate::fx::DANGER;
use crate::render::{CRYSTAL, GLOW, GRASS, Instance, PLAIN, STONE, TERRAIN, WOOD};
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
        // 나머지는 다다르면 도는 바람개비. 미로와 풍차의 끝에서는 문을 가리지 않게 옆에 선다.
        _ => {
            let foot = if matches!(group, 60 | 80) { Vec3::new(at.x, 0.0, -3.5) } else { at - Vec3::Y };
            let mut rig = Rig::new(out, foot, Quat::IDENTITY);
            rig.part(Cylinder, [0.0, 1.3, 0.0], [0.18, 2.6, 0.18], 0x8a5a34);
            rig.turned(Pinwheel, Vec3::new(0.0, 2.7, 0.15), Quat::from_rotation_z(if on { time * 9.0 } else { 0.0 }), Vec3::splat(1.1), Vec3::ONE);
        }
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

/// 성 앞면의 창: 가운데, 너비와 높이, 어느 층을 깨면 불이 켜지는지.
fn windows() -> impl Iterator<Item = (Vec3, [f32; 2], Place)> {
    // 1층은 정원, 양 끝은 두 탑, 2층은 가까운 탑, 꼭대기는 심장이 켠다.
    let first = [33.5, 57.0, 63.0, 69.0, 75.0, 91.0, 104.0, 110.0, 116.0].map(|x| (Vec3::new(x, 8.6, -8.0), [2.0, 3.6], Place::Garden));
    let second = [42.0, 49.0, 56.0, 78.0, 85.0, 92.0, 98.5].map(|x| (Vec3::new(x, 19.0, -14.0), [2.0, 4.4], if x < 70.0 { Place::Clock } else { Place::Crystal }));
    let west = [(13.0, 23.0), (17.0, 23.0), (24.5, 21.0), (31.0, 21.0)].map(|(x, y)| (Vec3::new(x, y, -14.0), [1.8, 3.8], Place::Clock));
    let east = [(109.0, 21.0), (115.5, 21.0), (124.0, 27.0), (128.0, 28.5), (132.0, 29.2), (136.0, 28.5)].map(|(x, y)| (Vec3::new(x, y, -14.0), [2.4, 6.0], Place::Crystal));
    let top = [(52.0, 27.0), (58.5, 30.0), (78.0, 30.0), (82.0, 30.0), (88.0, 27.0), (94.0, 27.0)].map(|(x, y)| (Vec3::new(x, y, -20.0), [1.8, 3.6], Place::Heart));
    let keep = [68.5, 79.5].map(|x| (Vec3::new(x, 41.5, -25.4), [1.8, 4.6], Place::Heart));
    first.into_iter().chain(second).chain(west).chain(east).chain(top).chain(keep)
}

/// 위가 둥근 창 하나. `grow`만큼 부풀려 틀과 유리를 같은 모양으로 그린다.
fn arch(rig: &mut Rig, at: Vec3, [wide, tall]: [f32; 2], grow: f32, color: Vec3) {
    rig.turned(Box, at, Quat::IDENTITY, Vec3::new(wide + grow, tall + grow, 0.3), color);
    rig.turned(Cylinder, at + Vec3::Y * tall / 2.0, Quat::from_rotation_x(FRAC_PI_2), Vec3::new(wide + grow, 0.3, wide + grow), color);
}

const TEAL: u32 = 0x2f8f8a;
const GLASS: u32 = 0x8fe0dc;
const VIOLET: u32 = 0x8a6fd0;
const GOLD: u32 = 0xe2a93b;
/// 시계탑의 얼굴, 탑과 돔과 본성의 꼭대기
const DIAL: Vec3 = Vec3::new(10.0, 33.0, -13.9);
const SPIRES: [(Vec3, Place); 3] = [(Vec3::new(10.0, 57.0, -17.0), Place::Clock), (Vec3::new(130.0, 48.0, -17.0), Place::Crystal), (Vec3::new(75.0, 61.0, -31.0), Place::Heart)];
/// 정원을 깨면 깃발이 오르는, 정원 문 양옆의 기둥
const POLES: [Vec3; 2] = [Vec3::new(50.4, 10.5, -7.6), Vec3::new(55.6, 10.5, -7.6)];

/// 안뜰의 성. 테라스마다 돌을 깔고 창을 내고, 시계탑과 유리 돔과 본성의 지붕을 얹는다.
pub fn hub(out: &mut Vec<Instance>, level: &Level) {
    crate::rooms::dress(out, level, &THEME);
    let mut rig = Rig { material: STONE, ..Rig::new(out, Vec3::ZERO, Quat::IDENTITY) };
    let mut seed = 5200;
    let mut next = || {
        seed += 1;
        random(seed)
    };
    for b in level.blocks.iter().filter(|b| b.look == Look::Prop && b.center.z < -8.0) {
        let top = b.center + Vec3::Y * b.half.y;
        let front = top + Vec3::Z * b.half.z;
        let (wide, edge) = (b.half.x * 2.0, b.half.x - 0.6);
        rig.material = STONE;
        rig.turned(Box, front + Vec3::new(0.0, -0.3, 0.05), Quat::IDENTITY, Vec3::new(wide, 0.5, 0.4), hex(0xd9b98c));
        // 오를 수 없는 벽에는 성가퀴를, 걷는 테라스에는 잔디를 얹는다.
        if [28.0, 30.0, 38.0, 44.0, 46.0].contains(&top.y) {
            for i in 0..(wide / 2.4) as i32 {
                rig.turned(Box, front + Vec3::new(-b.half.x + 1.2 + i as f32 * 2.4, 0.5, -0.5), Quat::IDENTITY, Vec3::new(1.3, 1.0, 0.9), hex(THEME.trim));
            }
            continue;
        }
        if wide < 1.0 || top.y < 5.0 {
            continue;
        }
        rig.material = TERRAIN;
        rig.turned(Box, top - Vec3::Y * 0.02, Quat::IDENTITY, Vec3::new(wide, 0.14, b.half.z * 2.0), hex(THEME.floor.1));
        rig.material = GRASS;
        for i in 0..(wide / 1.1) as i32 {
            // 남쪽 가장자리는 발밑을 가리지 않게 밖으로 늘어뜨린다.
            let at = front + Vec3::new(-edge + i as f32 * 1.1 + next() * 0.3, -0.25 - next() * 0.4, 0.15);
            let size = 0.5 + next() * 0.4;
            rig.turned(Bush, at, Quat::from_rotation_y(i as f32), Vec3::new(size * 1.6, size, size), hex([0x4f9e3c, 0x5fae45, 0x3f8f58][i as usize % 3]));
            if next() < 0.3 {
                rig.turned(Flower, at + Vec3::new(0.3, 0.1, 0.35), Quat::IDENTITY, Vec3::splat(0.4), hex([0xff8fb0, 0xf7f4ff, 0xffd84a][(next() * 3.0) as usize % 3]));
            }
        }
    }
    // 앞면의 기둥: x, 벽의 z, 밑과 위
    rig.material = STONE;
    let columns = [21.0, 60.0, 72.0, 88.5, 95.0, 101.0, 119.0].map(|x| (x, -8.0, 0.0, 12.0)).into_iter();
    let columns = columns.chain([0.8, 19.2, 120.8, 139.2].map(|x| (x, -8.0, 0.0, 16.5)));
    let columns = columns.chain([39.0, 52.5, 74.5, 88.5, 101.0].map(|x| (x, -14.0, 12.0, 24.0)));
    let columns = columns.chain([0.8, 19.2].map(|x| (x, -14.0, 16.5, 44.0))).chain([120.8, 139.2].map(|x| (x, -14.0, 16.5, 38.0)));
    for (x, z, low, high) in columns.chain([57.0, 83.0].map(|x| (x, -20.0, 24.0, 36.0))).chain([66.6, 83.4].map(|x| (x, -25.4, 36.0, 46.0))) {
        rig.turned(Box, Vec3::new(x, (low + high) / 2.0 - 0.2, z + 0.1), Quat::IDENTITY, Vec3::new(1.3, high - low - 0.4, 0.6), hex(0xe6cda4));
        rig.turned(Box, Vec3::new(x, low + 0.5, z + 0.15), Quat::IDENTITY, Vec3::new(1.8, 1.0, 0.8), hex(0xd9b98c));
        rig.turned(Box, Vec3::new(x, high - 0.9, z + 0.15), Quat::IDENTITY, Vec3::new(1.8, 0.7, 0.8), hex(0xd9b98c));
    }
    for (at, size, _) in windows() {
        arch(&mut rig, at - Vec3::Z * 0.05, size, 0.6, hex(0xd9b98c));
        arch(&mut rig, at + Vec3::Z * 0.02, size, 0.0, hex(0x3d4664));
        // 창살과 창턱
        let [wide, tall] = size;
        rig.turned(Box, at + Vec3::new(0.0, wide * 0.2, 0.16), Quat::IDENTITY, Vec3::new(0.16, tall + wide * 0.4, 0.14), hex(0x8a5a34));
        for y in [-0.2, 0.2, 0.5] {
            rig.turned(Box, at + Vec3::new(0.0, y * tall, 0.16), Quat::IDENTITY, Vec3::new(wide, 0.16, 0.14), hex(0x8a5a34));
        }
        rig.turned(Box, at + Vec3::new(0.0, -tall / 2.0 - 0.2, 0.25), Quat::IDENTITY, Vec3::new(wide + 1.0, 0.35, 0.7), hex(0xd9b98c));
    }
    // 벽에 늘어뜨린 층마다의 색
    rig.material = PLAIN;
    for (x, y, z, place) in [(30.0, 9.0, -8.0, Place::Garden), (60.0, 9.0, -7.7, Place::Garden), (72.0, 9.0, -7.7, Place::Garden), (107.0, 9.0, -8.0, Place::Garden), (21.5, 22.0, -14.0, Place::Clock), (45.5, 19.5, -14.0, Place::Clock), (52.5, 19.5, -13.7, Place::Clock), (81.5, 19.5, -14.0, Place::Crystal), (88.5, 19.5, -13.7, Place::Crystal), (118.0, 22.0, -14.0, Place::Crystal), (55.0, 28.0, -20.0, Place::Heart), (91.0, 27.5, -20.0, Place::Heart), (72.0, 32.0, -20.0, Place::Heart)] {
        let (at, color) = (Vec3::new(x, y, z + 0.1), hex(theme(place).cloths[1]));
        rig.turned(Box, at, Quat::IDENTITY, Vec3::new(1.5, 4.4, 0.1), color);
        rig.turned(Cone, at - Vec3::Y * 2.7, Quat::from_rotation_x(std::f32::consts::PI), Vec3::new(1.5, 1.0, 0.1), color);
        rig.turned(Box, at + Vec3::Y * 2.2, Quat::IDENTITY, Vec3::new(2.0, 0.2, 0.25), hex(0x8a5a34));
        rig.turned(Ball, at + Vec3::Z * 0.05, Quat::IDENTITY, Vec3::new(0.8, 0.8, 0.1), hex(WHITE));
    }
    // 세 지붕: 청록 고깔, 유리 돔, 보랏빛 첨탑
    let spire = |rig: &mut Rig, foot: Vec3, wide: f32, tall: f32, cap: f32, color: u32| {
        rig.material = STONE;
        rig.turned(Cylinder, foot + Vec3::Y * tall / 2.0, Quat::IDENTITY, Vec3::new(wide, tall, wide), hex(THEME.wall.1));
        rig.turned(Cylinder, foot + Vec3::Y * tall, Quat::IDENTITY, Vec3::new(wide * 1.2, 0.8, wide * 1.2), hex(0xd9b98c));
        rig.turned(Cone, foot + Vec3::Y * (tall + cap / 2.0), Quat::IDENTITY, Vec3::new(wide * 1.3, cap, wide * 1.3), hex(color));
    };
    spire(&mut rig, Vec3::new(10.0, 43.0, -17.0), 7.0, 5.0, 9.0, TEAL);
    [2.2, 17.8].into_iter().for_each(|x| spire(&mut rig, Vec3::new(x, 43.0, -17.0), 3.0, 3.0, 5.0, TEAL));
    spire(&mut rig, Vec3::new(75.0, 36.0, -31.0), 9.0, 15.0, 10.0, VIOLET);
    // 서쪽은 전망대의 화면을 가리지 않게 비운다.
    spire(&mut rig, Vec3::new(87.0, 28.0, -30.5), 5.0, 15.0, 8.0, VIOLET);
    [29.0, 111.0].into_iter().for_each(|x| spire(&mut rig, Vec3::new(x, 27.0, -23.0), 5.0, 7.0, 6.5, 0xf0596a));
    rig.material = CRYSTAL;
    rig.turned(Ball, Vec3::new(130.0, 38.5, -17.0), Quat::IDENTITY, Vec3::new(17.0, 17.0, 7.0), hex(GLASS));
    rig.material = PLAIN;
    for lean in [-1.1, -0.55, 0.0, 0.55, 1.1] {
        // 돔의 살
        for i in 0..8 {
            let up = i as f32 / 8.0 * FRAC_PI_2;
            let at = Vec3::new(130.0 + lean * 7.6 * up.cos(), 38.5 + 8.6 * up.sin(), -17.0 + 3.7 * up.cos() * (1.0 - lean * lean * 0.55));
            rig.turned(Ball, at, Quat::IDENTITY, Vec3::splat(0.6), hex(WHITE));
        }
    }
    let front = Quat::from_rotation_x(FRAC_PI_2);
    // 시계의 얼굴
    for (wide, lift, color) in [(12.0, 0.0, GOLD), (10.8, 0.1, 0xfff1d0)] {
        rig.turned(Cylinder, DIAL + Vec3::Z * lift, front, Vec3::new(wide, 0.4, wide), hex(color));
    }
    for i in 0..12 {
        let turn = Quat::from_rotation_z(i as f32 * TAU / 12.0);
        let long = if i % 3 == 0 { 1.2 } else { 0.7 };
        rig.turned(Box, DIAL + turn * Vec3::Y * 4.5 + Vec3::Z * 0.32, turn, Vec3::new(0.35, long, 0.1), hex(DARK));
    }
    // 심장 문 위의 하트 창틀
    rig.turned(Cylinder, Vec3::new(74.0, 42.8, -25.3), front, Vec3::new(4.6, 0.3, 4.6), hex(GOLD));

    // 마당의 길: 가운데 길과, 땅에 있는 문마다 갈라지는 디딤돌
    rig.material = STONE;
    for i in 0..70 {
        let at = Vec3::new(1.0 + i as f32 * 2.0, 0.03, (i as f32 * 0.35).sin() * 0.7 + 0.8);
        rig.turned(Cylinder, at, Quat::from_rotation_y(i as f32), Vec3::new(1.7 + next() * 0.5, 0.08, 1.5 + next() * 0.8), hex(0xf3e3c2));
    }
    let floor = level.floor.as_ref().expect("성의 층이다");
    for door in &floor.doors {
        let foot = door.pos;
        rig.material = STONE;
        for z in [0.4_f32, 1.8, 3.2, 4.6].into_iter().take(if foot.y > 0.0 { 2 } else { 4 }) {
            rig.turned(Cylinder, foot + Vec3::new((z * 3.0).sin() * 0.2, 0.1, z), Quat::IDENTITY, Vec3::new(2.0, 0.06, 1.1), hex(0xf3e3c2));
        }
        rig.material = PLAIN;
        for side in [-2.3, 2.3] {
            rig.turned(Cylinder, foot + Vec3::new(side, 1.1, -0.4), Quat::IDENTITY, Vec3::new(0.2, 2.2, 0.2), hex(0x8a5a34));
            rig.turned(Ball, foot + Vec3::new(side, 2.4, -0.4), Quat::IDENTITY, Vec3::splat(0.6), hex(if door.to == Place::Shop { 0xf2b632 } else { theme(door.to).cloths[1] }));
        }
    }
    // 모리의 가게 천막과 짐
    for i in 0..6 {
        let at = Vec3::new(21.5 + i as f32, 4.5, -6.9);
        rig.turned(Box, at, Quat::from_rotation_x(0.35), Vec3::new(1.0, 0.15, 2.4), hex(if i % 2 == 0 { 0xf0596a } else { WHITE }));
    }
    for (shape, at, turn) in [(Suitcase, Vec3::new(27.6, 0.0, -7.0), 0.5), (Backpack, Vec3::new(30.8, 0.0, -6.8), 2.8), (Armchair, Vec3::new(64.4, 36.0, -24.4), 3.1), (Woodlog, Vec3::new(70.0, 0.0, 9.6), 0.0), (Telescope, Vec3::new(56.9, 36.0, -20.9), 0.4)] {
        rig.turned(shape, at, Quat::from_rotation_y(turn), Vec3::splat(1.4), Vec3::ONE);
    }
    // 분수
    let pool = Vec3::new(70.0, 0.0, 5.0);
    rig.material = STONE;
    rig.turned(Ring, pool + Vec3::Y * 0.25, Quat::IDENTITY, Vec3::new(4.4, 4.0, 4.4), Vec3::ONE);
    rig.turned(Cylinder, pool + Vec3::Y * 0.9, Quat::IDENTITY, Vec3::new(0.7, 1.8, 0.7), Vec3::ONE);
    rig.material = PLAIN;
    rig.turned(Cylinder, pool + Vec3::Y * 0.24, Quat::IDENTITY, Vec3::new(3.9, 0.12, 3.9), hex(0x6fd0f0));
    rig.turned(Cylinder, pool + Vec3::Y * 1.8, Quat::IDENTITY, Vec3::new(1.7, 0.2, 1.7), hex(0x9fe4f7));
    // 북쪽 벽 앞의 나무와 덤불. 남쪽은 화면을 가리지 않게 낮은 꽃만 심는다.
    for (x, size) in [(7.0, 3.6), (34.0, 3.2), (63.0, 4.0), (68.0, 3.2), (75.5, 3.8), (91.0, 4.2), (106.0, 3.4), (115.0, 4.2), (125.0, 3.4), (131.0, 4.4), (137.0, 3.6)] {
        let foot = Vec3::new(x, 0.0, -6.6);
        rig.material = PLAIN;
        rig.turned(Cylinder, foot + Vec3::Y * size * 0.4, Quat::IDENTITY, Vec3::new(size * 0.14, size * 0.8, size * 0.14), hex(0x7a4f36));
        rig.material = GRASS;
        for (dx, y, wide) in [(0.0, 1.05, 0.8), (-0.3, 0.85, 0.6), (0.32, 0.88, 0.62)] {
            let color = [0x5fae45, 0xff9fc0, 0x4f9e3c][x as usize % 3];
            rig.turned(Bush, foot + Vec3::new(dx, y, 0.0) * size, Quat::from_rotation_y(x + dx), Vec3::splat(wide * size) * Vec3::new(1.0, 1.0, 0.7), hex(color));
        }
    }
    rig.material = GRASS;
    for i in 0..125 {
        let at = Vec3::new(0.8 + i as f32 * 1.12, 0.2, 11.2 + next() * 0.6);
        let size = 0.6 + next() * 0.5;
        rig.turned(Bush, at, Quat::from_rotation_y(i as f32), Vec3::new(size * 1.4, size, size), hex([0x4f9e3c, 0x5fae45, 0x3f8f58][i % 3]));
        rig.turned(Flower, at + Vec3::new(0.3, size * 0.6, 0.1), Quat::from_rotation_x(-0.8), Vec3::splat(0.45), hex([0xff8fb0, 0xf7f4ff, 0xffd84a][(next() * 3.0) as usize % 3]));
    }
}

/// 깬 층만큼 깨어나는 성. 들어설 때마다 창에 서쪽부터 불이 번지고 깃발이 기둥을 오른다.
pub fn awake(out: &mut Vec<Instance>, world: &World, time: f32) {
    let done = |place: Place| world.party.cleared.contains(&place);
    let since = world.time() as f32 * DT;
    let mut rig = Rig { material: GLOW, ..Rig::new(out, Vec3::ZERO, Quat::IDENTITY) };
    for (at, size, place) in windows() {
        let lit = ((since * 45.0 - at.x) / 12.0).clamp(0.0, 1.0);
        if done(place) && lit > 0.0 {
            let flicker = 0.92 + (time * 1.7 + at.x * 3.1).sin() * 0.08;
            arch(&mut rig, at + Vec3::Z * 0.04, size, 0.0, hex(0x3d4664).lerp(hex(0xffcf70) * flicker, lit));
        }
    }
    if done(Place::Heart) {
        rig.turned(Cylinder, Vec3::new(74.0, 42.8, -25.25), Quat::from_rotation_x(FRAC_PI_2), Vec3::new(3.9, 0.3, 3.9), hex(0xff9ac8) * (0.9 + (time * 2.2).sin() * 0.1));
    }
    // 깃발: 정원은 문 양옆, 나머지는 저마다의 꼭대기에서 오른다.
    rig.material = PLAIN;
    let flags = POLES.map(|p| (p, 10.5, Place::Garden)).into_iter().chain(SPIRES.map(|(p, place)| (p + Vec3::Y * 4.0, 6.0, place)));
    for (top, tall, place) in flags {
        rig.turned(Cylinder, top - Vec3::Y * tall / 2.0, Quat::IDENTITY, Vec3::new(0.22, tall, 0.22), hex(0x8a5a34));
        rig.turned(Ball, top, Quat::IDENTITY, Vec3::splat(0.5), hex(GOLD));
        if done(place) {
            let up = (since / 2.5).min(1.0);
            let wave = Quat::from_rotation_y((time * 2.6 + top.x).sin() * 0.25);
            let at = top - Vec3::Y * (0.4 + (1.0 - up) * (tall - 3.0));
            for (n, wide) in [0.9_f32, 0.9, 0.7].into_iter().enumerate() {
                let bend = wave * Quat::from_rotation_y((time * 4.0 - n as f32).sin() * 0.2);
                rig.turned(Box, at + wave * Vec3::X * (0.6 + n as f32 * 0.95) - Vec3::Y * 0.9, bend, Vec3::new(1.05, 1.8 * wide, 0.1), hex(theme(place).cloths[1]));
            }
        }
    }
    // 불이 돌아오기 전에는 시계도 멎어 있다.
    let hour = if done(Place::Clock) { time } else { 0.0 };
    for (long, thick, turn) in [(4.0, 0.3, hour * 0.5), (2.7, 0.45, hour * 0.5 / 12.0 + 1.0)] {
        let turn = Quat::from_rotation_z(-turn);
        rig.turned(Box, DIAL + turn * Vec3::Y * long * 0.42 + Vec3::Z * 0.45, turn, Vec3::new(thick, long, 0.12), hex(DARK));
    }
    for (x, y, wide, way) in [(17.0, 37.8, 1.6, 0.6), (3.0, 38.6, 1.9, -0.5), (17.2, 28.4, 1.3, -0.8)] {
        rig.turned(Gear, Vec3::new(x, y, -13.8), Quat::from_rotation_z(hour * way), Vec3::new(wide, wide, 0.8), hex(GOLD));
    }
    // 물이 돌아오면 분수가 솟는다.
    if done(Place::Crystal) {
        rig.material = GLOW;
        for i in 0..24 {
            let life = (time * 0.8 + i as f32 / 24.0).fract();
            let turn = Quat::from_rotation_y(i as f32 * 2.4);
            let at = Vec3::new(70.0, 1.9 + life * 5.5 - life * life * 7.0, 5.0) + turn * Vec3::X * life * 1.6;
            rig.turned(Ball, at, Quat::IDENTITY, Vec3::splat(0.22), hex(0xbfeeff));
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

#[cfg(test)]
mod tests {
    use super::*;

    /// 층을 하나 깰 때마다 불과 깃발이 늘고, 도형은 한 방의 한도를 넘지 않는다.
    #[test]
    fn castle_wakes_floor_by_floor() {
        let mut world = World::new(Level::of(Place::Hub));
        world.join(0);
        // 들어선 뒤 불이 동쪽 끝까지 번질 때까지
        (0..240).for_each(|_| world.step([sim::Input::default(); 2]));
        let count = |w: &World| {
            let mut out = vec![];
            awake(&mut out, w, 4.0);
            out.len()
        };
        let mut before = count(&world);
        for place in [Place::Garden, Place::Clock, Place::Crystal, Place::Heart] {
            world.party.cleared.push(place);
            let now = count(&world);
            assert!(now > before, "{place:?}");
            before = now;
        }
        assert!(crate::models::scenery(&world.level, world.room()).len() + before < 12_000);
    }
}
