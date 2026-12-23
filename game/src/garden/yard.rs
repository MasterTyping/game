//! 앞마당의 모습. 울타리 성의 창과 깃발, 문마다 그 방을 알리는 문장.

use std::f32::consts::{FRAC_PI_2, PI};

use glam::{Quat, Vec3};
use sim::level::Level;

use super::THEME;
use crate::models::{Rig, hex, prop, random};
use crate::render::{GLOW, GRASS, Instance, PLAIN, STONE, WOOD};
use crate::shapes::Shape::*;

/// 성의 앞면과, 단마다의 서쪽 끝, 동쪽 끝, 높이.
const FRONT: f32 = -2.0;
const DECKS: [[f32; 3]; 3] = [[5.4, 21.4, 24.0], [21.4, 66.6, 12.0], [66.6, 82.0, 24.0]];

/// `at`은 방의 서쪽 끝 x다.
pub fn decor(out: &mut Vec<Instance>, level: &Level, at: f32) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(at + x, y, z);
    for (n, [west, east, top]) in DECKS.into_iter().enumerate() {
        let mut rig = Rig { material: STONE, ..Rig::new(out, Vec3::X * at, Quat::IDENTITY) };
        let (middle, wide) = ((west + east) / 2.0, east - west);
        // 단의 턱을 따라 두른 돌띠와 받침돌
        rig.turned(Box, Vec3::new(middle, top - 0.85, FRONT + 0.08), Quat::IDENTITY, Vec3::new(wide, 0.5, 0.5), hex(THEME.trim));
        for i in 0..(wide / 2.0) as u32 {
            rig.turned(Box, Vec3::new(west + 1.0 + i as f32 * 2.0, top - 1.35, FRONT + 0.05), Quat::IDENTITY, Vec3::new(0.6, 0.6, 0.4), hex(THEME.trim) * 0.85);
        }
        for x in [west + 0.5, east - 0.5] {
            rig.turned(Box, Vec3::new(x, top / 2.0 - 0.6, FRONT + 0.05), Quat::IDENTITY, Vec3::new(1.0, top - 1.2, 0.4), hex(THEME.trim) * 0.8);
            vine(rig.out, Vec3::new(at + x, 0.0, FRONT + 0.3), top - 1.5, n as u32 * 97 + x as u32);
        }
        // 북쪽 끝의 뾰족한 산울타리
        for i in 0..(wide / 3.2) as u32 {
            prop_bush(out, v(west + 1.6 + i as f32 * 3.2, top + 0.7, -7.7), i);
        }
    }
    for (x, y) in [(13.4, 9.0), (13.4, 16.0), (31.0, 7.5), (50.0, 7.5), (74.3, 8.5), (74.3, 15.5), (69.5, 19.5), (79.1, 19.5)] {
        window(out, v(x, y, FRONT));
    }
    for (x, y, cloth) in [(9.0, 17.0, 0), (17.8, 17.0, 1), (46.0, 8.6, 3), (54.0, 8.6, 4), (69.5, 13.0, 2), (79.1, 13.0, 0)] {
        drape(out, v(x, y, FRONT + 0.1), Quat::IDENTITY, THEME.cloths[cloth]);
    }
    for (x, y, cloth) in [(6.0, 24.0, 0), (20.6, 24.0, 2), (67.2, 24.0, 3), (81.4, 24.0, 1), (44.6, 31.0, 4), (51.4, 31.0, 0), (92.4, 29.5, 2)] {
        flag(out, v(x, y, -7.6), 4.5, THEME.cloths[cloth]);
    }
    // 떠 있는 테라스와 종루를 받치는 기둥
    let mut rig = Rig { material: STONE, ..Rig::new(out, Vec3::X * at, Quat::IDENTITY) };
    for (x, foot, head) in [(83.8, 0.0, 29.0), (92.3, 3.8, 29.0), (44.6, 12.0, 30.6), (51.4, 12.0, 30.6)] {
        rig.turned(Cylinder, Vec3::new(x, (foot + head) / 2.0, -7.6), Quat::IDENTITY, Vec3::new(0.7, head - foot, 0.7), hex(THEME.trim) * 0.85);
        rig.turned(Box, Vec3::new(x, head - 0.3, -7.4), Quat::IDENTITY, Vec3::new(1.3, 0.6, 1.0), hex(THEME.trim));
    }
    // 승강기가 오르는 레일
    rig.material = WOOD;
    for (x, top) in [(36.0, 11.4), (79.8, 23.4)] {
        for side in [-1.7, 1.7] {
            rig.part(Box, [x + side, top / 2.0, FRONT + 0.12], [0.22, top, 0.3], 0x8a5a34);
        }
        for i in 1..(top / 2.5) as u32 {
            rig.part(Box, [x, i as f32 * 2.5, FRONT + 0.06], [3.4, 0.16, 0.16], 0xb98a5a);
        }
    }
    for (x, y, turn) in [(4.4, 0.0, 0.0), (55.5, 12.0, 0.0), (28.6, 12.0, PI)] {
        prop(out, Guidepost, v(x, y, if y > 0.0 { -7.2 } else { -1.2 }), Quat::from_rotation_y(turn), 1.3);
    }
    let ways = &level.floor.as_ref().expect("정원이다").passages;
    for (n, way) in ways.iter().take(9).enumerate().filter(|(n, _)| n % 2 == 0) {
        crest(out, way.ends[0].0 + Vec3::new(0.0, 4.5, -0.8), n / 2);
    }
}

/// 문 위의 문장: 나무, 꽃, 산울타리, 바람개비, 깃발.
fn crest(out: &mut Vec<Instance>, at: Vec3, room: usize) {
    let mut rig = Rig { material: WOOD, ..Rig::new(out, at, Quat::IDENTITY) };
    let flat = Quat::from_rotation_x(FRAC_PI_2);
    rig.turned(Cylinder, Vec3::ZERO, flat, Vec3::new(1.7, 0.2, 1.7), hex(0x8a5a34));
    rig.turned(Cylinder, Vec3::Z * 0.06, flat, Vec3::new(1.45, 0.2, 1.45), hex(0xffe6c2));
    rig.material = PLAIN;
    match room {
        0 => {
            rig.part(Box, [0.0, -0.3, 0.25], [0.22, 0.6, 0.15], 0x8a5a34);
            rig.part(Bush, [0.0, 0.2, 0.25], [1.0, 0.8, 0.4], 0x4f9e3c);
        }
        1 => rig.part(Flower, [0.0, 0.0, 0.3], [1.1; 3], 0xff8fb0),
        2 => {
            for y in [-0.36, 0.0, 0.36] {
                rig.part(Box, [y * 0.4, y, 0.2], [0.8, 0.18, 0.15], 0x3f8f58);
            }
        }
        3 => rig.part(Pinwheel, [0.0, 0.0, 0.3], [0.75; 3], 0xffffff),
        _ => {
            for x in [-0.4, 0.0, 0.4] {
                rig.part(Box, [x, 0.2, 0.2], [0.24, 0.3, 0.15], 0x8b93a8);
            }
            rig.part(Box, [0.0, -0.15, 0.2], [1.04, 0.5, 0.15], 0x8b93a8);
        }
    }
}

fn window(out: &mut Vec<Instance>, at: Vec3) {
    let mut rig = Rig { material: STONE, ..Rig::new(out, at, Quat::IDENTITY) };
    rig.turned(Box, Vec3::ZERO, Quat::IDENTITY, Vec3::new(2.0, 2.8, 0.3), hex(THEME.trim));
    rig.turned(Cylinder, Vec3::Y * 1.4, Quat::from_rotation_x(FRAC_PI_2), Vec3::new(2.0, 0.3, 2.0), hex(THEME.trim));
    rig.material = GLOW;
    rig.part(Box, [0.0, 0.0, 0.1], [1.4, 2.4, 0.2], 0xffd98a);
    rig.turned(Cylinder, Vec3::new(0.0, 1.2, 0.1), Quat::from_rotation_x(FRAC_PI_2), Vec3::new(1.4, 0.2, 1.4), hex(0xffd98a));
    rig.material = WOOD;
    rig.part(Box, [0.0, 0.3, 0.22], [0.12, 3.0, 0.1], 0x8a5a34);
    rig.part(Box, [0.0, 0.2, 0.22], [1.4, 0.12, 0.1], 0x8a5a34);
    // 창 밑의 화분
    rig.part(Box, [0.0, -1.5, 0.35], [2.2, 0.4, 0.6], 0x8a5a34);
    rig.material = GRASS;
    for i in 0..4 {
        let x = -0.75 + i as f32 * 0.5;
        rig.part(Bush, [x, -1.2, 0.4], [0.6, 0.5, 0.5], 0x4f9e3c);
        rig.part(Flower, [x, -1.0, 0.65], [0.34; 3], [0xff8fb0, 0xffd84a][i % 2]);
    }
}

/// 벽에 드리운 천.
pub(super) fn drape(out: &mut Vec<Instance>, at: Vec3, turn: Quat, cloth: u32) {
    let mut rig = Rig::new(out, at, turn);
    rig.part(Cylinder, [0.0, 1.5, 0.1], [0.14; 3], 0x8a5a34);
    rig.part(Box, [0.0, 0.0, 0.05], [1.4, 3.0, 0.08], cloth);
    rig.part(Box, [0.0, 0.2, 0.09], [0.5, 0.5, 0.08], 0xffffff);
    rig.turned(Cone, Vec3::new(0.0, -1.9, 0.05), Quat::from_rotation_x(PI), Vec3::new(1.4, 0.8, 0.08), hex(cloth));
}

/// 장대 끝의 세모난 깃발. 바람은 늘 동쪽으로 분다.
pub(super) fn flag(out: &mut Vec<Instance>, foot: Vec3, high: f32, cloth: u32) {
    let mut rig = Rig { material: WOOD, ..Rig::new(out, foot, Quat::IDENTITY) };
    rig.part(Cylinder, [0.0, high / 2.0, 0.0], [0.14, high, 0.14], 0x8a5a34);
    rig.material = PLAIN;
    rig.part(Ball, [0.0, high, 0.0], [0.3; 3], 0xf2b632);
    rig.turned(Cone, Vec3::new(1.0, high - 0.6, 0.0), Quat::from_rotation_z(-FRAC_PI_2), Vec3::new(1.0, 2.0, 0.08), hex(cloth));
}

fn vine(out: &mut Vec<Instance>, foot: Vec3, high: f32, seed: u32) {
    let mut rig = Rig { material: GRASS, ..Rig::new(out, foot, Quat::IDENTITY) };
    for i in 0..(high / 0.7) as u32 {
        let (side, size) = (random(seed + i) - 0.5, 0.5 + random(seed + i + 400) * 0.6);
        rig.turned(Bush, Vec3::new(side * 1.4, i as f32 * 0.7 + 0.3, 0.0), Quat::from_rotation_z(i as f32), Vec3::new(size, size, size * 0.4), hex([0x4f9e3c, 0x5fae45, 0x3f8f58][i as usize % 3]));
    }
}

fn prop_bush(out: &mut Vec<Instance>, at: Vec3, n: u32) {
    let mut rig = Rig { material: GRASS, ..Rig::new(out, at, Quat::from_rotation_y(n as f32)) };
    rig.part(Bush, [0.0; 3], [1.5, 1.3, 1.0], [0x3f8f58, 0x4f9e3c][n as usize % 2]);
}
