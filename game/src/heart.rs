//! 성의 심장의 장식과 원소 도둑, 아리 공주. 북쪽 벽이 없어 폭풍이 그대로 보인다.

use glam::{Mat4, Quat, Vec3, Vec4};
use sim::boss::{Boss, Prop};
use sim::castle::{DEPTH, Floor, WALL_HEIGHT};
use sim::heart::layout::{ARENA, COURT, EYE, HALL, INVERT, MEMORY, OLD, RING, SHAFT, WAY};
use sim::heart::{MARBLE_BEAT, MARBLE_WARN, SLASH_HALF, act, wind_up};
use sim::level::{Level, Look};
use sim::rpg::Element;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::models::{glare, DARK, Rig, Theme, WHITE, hex, instance, random};
use crate::rooms::dress;
use crate::{clock, forms, fx, models};
use crate::render::{BUBBLE, CLIFF, CRYSTAL, ENERGY, GLOW, Instance, PLAIN, STONE};
use crate::shapes::Shape::*;

pub const THEME: Theme = Theme {
    floor: (STONE, 0xaca2d6),
    wall: (STONE, 0x7d70a6),
    hedge: (STONE, 0x5a4d85),
    trim: 0xc3b2ee,
    cloths: [0x5b3fa8, 0xff6fb5, 0x2fa9c9, 0x3d2f7a, 0xe0a52e],
    green: false,
};

const GOLD: u32 = 0xf2b632;
const WIND: u32 = 0x8ff0ff;
const LASH: u32 = 0x3a1a4a;
/// 하늘을 가로로 나눈 띠. 아래부터 윗변의 높이와 색이다.
const SKY: [(f32, u32); 10] = [
    (-14.0, 0x20143f),
    (-6.0, 0x35205f),
    (0.0, 0x563186),
    (4.0, 0x7b45a6),
    (8.0, 0x6a3c9c),
    (13.0, 0x4d2f86),
    (20.0, 0x36246c),
    (30.0, 0x261a55),
    (60.0, 0x1a1242),
    (130.0, 0x140e35),
];

/// 원소를 가둔 유리구슬. 자리와 지름이다. 길에서 떨어진 허공이나 벽 앞에 떠 있다.
const GLOBES: [(Vec3, f32); 42] = [
    globe(COURT + 8.0, 5.5, -14.0, 4.4),
    globe(COURT + 33.0, 5.0, -13.0, 3.6),
    globe(COURT + 58.0, 7.0, -15.0, 5.0),
    globe(COURT + 88.0, 6.0, -14.0, 4.4),
    globe(COURT + 106.0, 9.0, -16.0, 4.0),
    globe(HALL + 20.0, 4.0, -14.0, 4.4),
    globe(HALL + 40.0, 6.0, -20.0, 5.0),
    globe(HALL + 88.0, 5.0, -16.0, 4.6),
    globe(HALL + 108.0, 6.0, -18.0, 5.2),
    globe(HALL + 44.0, 9.0, -48.0, 5.0),
    globe(HALL + 78.0, 8.0, -60.0, 5.4),
    globe(SHAFT + 16.0, 6.0, -2.1, 1.7),
    globe(SHAFT + 46.0, 7.0, -2.1, 1.7),
    globe(SHAFT + 24.0, 18.0, -2.1, 1.7),
    globe(SHAFT + 50.0, 18.0, -2.1, 1.7),
    globe(SHAFT + 32.0, 30.0, -2.1, 1.7),
    globe(SHAFT + 60.0, 30.0, -2.1, 1.7),
    globe(SHAFT + 18.0, 42.0, -2.1, 1.7),
    globe(SHAFT + 45.0, 42.0, -2.1, 1.7),
    globe(INVERT + 30.0, 10.5, -4.6, 2.2),
    globe(INVERT + 92.0, 10.5, -4.6, 2.2),
    globe(INVERT + 51.0, 29.5, -4.6, 2.4),
    globe(INVERT + 110.0, 29.0, -4.6, 2.4),
    globe(RING + 34.0, -6.0, 0.0, 13.0),
    globe(MEMORY + 24.0, 12.5, -10.5, 4.0),
    globe(MEMORY + 66.0, 13.0, -10.5, 4.4),
    globe(MEMORY + 88.0, 15.0, -10.5, 4.0),
    globe(MEMORY + 118.0, 12.5, -10.5, 4.4),
    globe(EYE + 26.0, 46.0, 0.0, 10.0),
    globe(EYE + 26.0, 26.0, 0.0, 11.0),
    globe(EYE + 26.0, 6.0, 0.0, 10.0),
    globe(WAY + 24.0, 5.0, -13.5, 4.4),
    globe(WAY + 66.0, 6.0, -15.0, 5.0),
    globe(WAY + 108.0, 5.0, -13.5, 4.2),
    globe(WAY + 156.0, 6.5, -16.0, 5.4),
    globe(WAY + 200.0, 4.6, -13.0, 4.2),
    globe(WAY + 232.0, 5.5, -14.0, 4.8),
    globe(WAY + 306.0, 6.0, -15.0, 5.0),
    globe(WAY + 366.0, 5.0, -13.5, 4.6),
    globe(WAY + 412.0, 6.0, -14.0, 4.4),
    globe(ARENA + 4.0, 5.4, -13.5, 4.2),
    globe(ARENA + 23.0, 5.4, -13.5, 4.2),
];

const fn globe(x: f32, y: f32, z: f32, size: f32) -> (Vec3, f32) {
    (Vec3::new(x, y, z), size)
}

/// 무대 뒤에 뜬 커다란 유리구슬. 아리 공주가 갇혀 있다.
const CORE: Vec3 = Vec3::new(ARENA + 13.5, 5.2, -17.5);
const ELEMENTS: [Element; 4] = [Element::Earth, Element::Wind, Element::Fire, Element::Water];
/// 풀려난 공주와 꼬마 구름의 자리. 창턱 위라 아무도 밟을 수 없어 길을 막지 않는다.
const FREED: Vec3 = Vec3::new(ARENA + 20.2, 0.89, -7.5);
const FRIEND: Vec3 = Vec3::new(ARENA + 17.7, 2.6, -7.9);

pub fn decor(out: &mut Vec<Instance>, level: &Level) {
    let floor = level.floor.as_ref().expect("성의 층이다");
    dress(out, level, &THEME);
    // 방마다 하늘을 두를 남북의 끝과, 하늘의 띠를 위아래로 늘리는 배율
    let skies = [([-8.0, 8.0], 1.0), ([-64.0, 12.0], 1.0), ([-3.0, 5.0], 1.0), ([-6.0, 6.0], 1.0), ([-34.0, 34.0], 1.0), ([-7.0, 7.0], 1.0), ([-26.0, 26.0], 7.0), ([-8.0, 8.0], 1.0), ([-7.0, 7.0], 1.0)];
    for (room, (deep, tall)) in skies.into_iter().enumerate() {
        storm(out, room as u32, floor.span(room), deep, tall);
    }
    trims(out, level);
    for (at, size) in GLOBES {
        cradle(out, at, size);
    }
    court(out);
    shaft(out);
    invert(out);
    memory(out);
    way(out);
    arena(out, floor);
}

/// 떠 있는 바닥의 금테와 모퉁이의 등불, 허공 쪽 벼랑의 윗면.
fn trims(out: &mut Vec<Instance>, level: &Level) {
    for b in level.blocks.iter().filter(|b| b.look == Look::Floor && b.half.y == 0.5) {
        let mut rig = Rig::new(out, b.center + Vec3::Y * 0.5, b.rot);
        for side in [-1.0, 1.0] {
            rig.part(Box, [side * b.half.x, -0.16, 0.0], [0.24, 0.3, b.half.z * 2.0 + 0.24], GOLD);
            rig.part(Box, [0.0, -0.16, side * b.half.z], [b.half.x * 2.0, 0.3, 0.24], GOLD);
        }
        rig.material = GLOW;
        for (x, z) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
            rig.part(Rock, [x * (b.half.x - 0.3), 0.3, z * (b.half.z - 0.3)], [0.36, 0.6, 0.36], WIND);
        }
    }
    // `dress`는 길에서 먼 벼랑의 윗면을 깔지 않는다.
    for b in level.blocks.iter().filter(|b| b.look == Look::Prop && b.half.x > 1.3 && b.half.z > 1.3 && b.center.z.abs() >= 8.0) {
        let mut rig = Rig { material: STONE, ..Rig::new(out, b.center + Vec3::Y * b.half.y, Quat::IDENTITY) };
        rig.part(Box, [0.0, -0.1, 0.0], [b.half.x * 2.0 + 0.1, 0.24, b.half.z * 2.0 + 0.1], THEME.floor.1);
    }
}

/// 폭풍 치는 하늘과 구름, 떠 있는 돌. 어느 쪽을 보아도 이어지게 방을 둘러싼다.
fn storm(out: &mut Vec<Instance>, room: u32, [west, east]: [f32; 2], [north, south]: [f32; 2], tall: f32) {
    let middle = Vec3::new((west + east) / 2.0, 0.0, (north + south) / 2.0);
    let (long, deep) = (east - west, south - north);
    let mut rig = Rig { material: GLOW, ..Rig::new(out, middle, Quat::IDENTITY) };
    // 안쪽 면의 반지름이 0.34인 고리를 크게 늘여 띠로 쓴다. 이웃한 띠와 겹쳐 틈이 없다.
    let wide = [(long + 60.0) / 0.68, (deep + 56.0) / 0.68];
    let mut low = -40.0;
    for (high, color) in SKY {
        rig.part(Ring, [0.0, (low + high) / 2.0 * tall, 0.0], [wide[0], (high - low) * tall / 0.09, wide[1]], color);
        low = high;
    }
    // 구덩이 밑으로도 하늘이 이어진다.
    rig.part(Box, [0.0, -32.0, 0.0], [long + 60.0, 0.4, deep + 56.0], SKY[0].1);
    let r = |i: u32, n: u32| random(room * 1000 + i * 7 + n + 3000);
    // 북쪽 하늘과 방 밑의 구름. 짙은 것이 높이 뜬다.
    for i in 0..(long * 0.55) as u32 {
        let x = -long / 2.0 + (i as f32 + r(i, 0)) * long / (long * 0.55);
        let depth = r(i, 1);
        let y = [-8.0, -3.0, 1.0, 12.0, 17.0][i as usize % 5] + r(i, 2) * 4.0;
        let size = 7.0 + r(i, 3) * 9.0;
        let shades: [u32; 3] = if y < 6.0 { [0x9a5fc4, 0x7a4ab0, 0x5d3a96] } else { [0x4a3390, 0x3b2878, 0x2f2068] };
        let color = shades[(depth * 2.99) as usize];
        let z = -deep / 2.0 - 25.0 + depth * 9.0;
        rig.part(Ball, [x, y * tall, z], [size, size * 0.3, 3.0], color);
        rig.part(Ball, [x + size * 0.3, y * tall + size * 0.09, z - 0.6], [size * 0.55, size * 0.3, 3.0], color);
    }
    for i in 0..(long * 0.3) as u32 {
        let size = 5.0 + r(i, 4) * 7.0;
        let at = [(r(i, 5) - 0.5) * long, -10.0 - r(i, 6) * 7.0, (r(i, 7) - 0.5) * (deep + 14.0)];
        rig.part(Ball, at, [size, size * 0.3, size * 0.7], [0x5d3a96, 0x7a4ab0, 0x3b2878][i as usize % 3]);
    }
    // 발판으로 보이지 않게 방에서 떨어뜨린 돌
    for i in 0..(long / 6.0) as u32 {
        let x = -long / 2.0 + (i as f32 + r(i, 8)) * 6.0;
        let at = middle + Vec3::new(x, -2.0 + r(i, 9) * 12.0, -deep / 2.0 - 8.0 - r(i, 10) * 10.0);
        let size = 1.2 + r(i, 11) * 2.6;
        let mut rig = Rig { material: CLIFF, ..Rig::new(rig.out, at, Quat::from_rotation_y(r(i, 12) * TAU)) };
        rig.turned(Cone, Vec3::NEG_Y * size * 0.5, Quat::from_rotation_x(PI), Vec3::new(size, size * 1.3, size * 0.9), hex(0xb59fe0));
        rig.material = STONE;
        rig.turned(Rock, Vec3::Y * size * 0.12, Quat::IDENTITY, Vec3::new(size * 1.1, size * 0.5, size), hex(0x9a8cc8));
    }
}

/// 남쪽 난간을 따라 선 등불.
fn rail(out: &mut Vec<Instance>, [west, east]: [f32; 2], z: f32, step: f32) {
    let mut rig = Rig::new(out, Vec3::ZERO, Quat::IDENTITY);
    for i in 0..((east - west) / step) as u32 {
        let x = west + step / 2.0 + i as f32 * step;
        rig.material = STONE;
        rig.part(Cylinder, [x, 0.95, z], [0.5, 0.3, 0.5], 0x8a7fb0);
        rig.material = GLOW;
        rig.part(Rock, [x, 1.25, z], [0.32, 0.5, 0.32], if i % 2 == 0 { WIND } else { 0xffd66b });
    }
}

/// 북쪽 허공에 늘어선 부러진 기둥과 끊긴 아치.
fn ruins(out: &mut Vec<Instance>, [west, east]: [f32; 2], z: f32) {
    for i in 0..((east - west) / 13.0) as u32 {
        let r = |n: u32| random(i * 11 + n + 4000 + west as u32);
        let tall = 4.0 + r(0) * 7.0;
        let mut rig = Rig { material: STONE, ..Rig::new(out, Vec3::new(west + 5.0 + i as f32 * 13.0, -1.0, z), Quat::from_rotation_z((r(1) - 0.5) * 0.12)) };
        rig.part(Box, [0.0, 0.4, 0.0], [2.2, 1.6, 2.0], 0x7d70a6);
        rig.part(Cylinder, [0.0, tall / 2.0, 0.0], [1.4, tall, 1.4], THEME.trim);
        rig.turned(Rock, Vec3::Y * tall, Quat::from_rotation_y(r(2) * TAU), Vec3::new(1.6, 1.0, 1.6), hex(0x9a8cc8));
        if i % 3 == 0 {
            rig.turned(Box, Vec3::new(2.0, tall + 0.4, 0.0), Quat::from_rotation_z(0.35), Vec3::new(4.6, 0.7, 1.1), hex(THEME.trim));
        }
        rig.material = PLAIN;
        rig.part(Cylinder, [0.0, tall * 0.7, 0.0], [1.6, 0.2, 1.6], GOLD);
    }
}

fn court(out: &mut Vec<Instance>) {
    rail(out, [COURT, COURT + 112.0], 8.5, 5.0);
    ruins(out, [COURT + 18.0, COURT + 112.0], -11.0);
    // 위 테라스를 받치는 금빛 까치발과 매달린 사슬등
    for x in [27.0, 33.0, 39.0, 45.0, 65.0, 71.0, 77.0, 83.0] {
        let mut rig = Rig::new(out, Vec3::new(COURT + x, 11.9, -1.2), Quat::IDENTITY);
        rig.turned(Cone, Vec3::new(0.0, -0.8, -0.6), Quat::from_rotation_x(PI), Vec3::new(0.9, 1.6, 0.9), hex(GOLD));
        rig.part(Cylinder, [0.0, -2.0, -0.6], [0.07, 1.4, 0.07], GOLD);
        rig.material = CRYSTAL;
        rig.turned(Rock, Vec3::new(0.0, -3.0, -0.6), Quat::IDENTITY, Vec3::new(0.45, 0.9, 0.45), hex(WIND));
    }
}

/// 갱의 벽에 붙은 톱니와 금빛 관. 구슬이 관을 따라 구른다.
fn shaft(out: &mut Vec<Instance>) {
    let mut rig = Rig::new(out, Vec3::new(SHAFT, 0.0, -2.8), Quat::IDENTITY);
    for (n, y) in [9.0, 21.0, 33.0, 45.0].into_iter().enumerate() {
        rig.material = PLAIN;
        rig.part(Box, [38.0, y, 0.0], [60.0, 0.34, 0.3], GOLD);
        for i in 0..8 {
            let x = 11.0 + i as f32 * 7.6;
            rig.material = PLAIN;
            rig.part(Cylinder, [x, y - 2.0, 0.0], [0.2, 4.0, 0.2], 0xa8742c);
            rig.material = GLOW;
            // 벽의 높은 창
            rig.part(Box, [x + 3.8, y - 4.4, -0.1], [1.3, 2.6, 0.12], [0x6a3c9c, 0x7b45a6, 0x2fa9c9][(i + n) % 3]);
            rig.part(Ball, [x + 3.8, y - 3.1, -0.1], [1.3, 1.3, 0.12], [0x6a3c9c, 0x7b45a6, 0x2fa9c9][(i + n) % 3]);
        }
    }
    for (x, y, size, color) in [(33.0, 5.0, 2.6, 0x8b7fc0), (13.0, 17.0, 2.2, 0xa8742c), (38.0, 19.0, 3.0, 0x8b7fc0), (26.0, 29.5, 2.4, 0xa8742c), (45.0, 30.0, 3.2, 0x8b7fc0), (55.0, 42.0, 2.6, 0xa8742c), (30.0, 43.0, 2.4, 0x8b7fc0)] {
        Rig::new(out, Vec3::new(SHAFT + x, y, -2.6), Quat::from_rotation_z(x)).turned(Gear, Vec3::ZERO, Quat::IDENTITY, Vec3::new(size, size, 0.5), hex(color));
    }
}

/// 거꾸로 매달린 앞마당. 나무와 바람개비와 탑이 모두 아래로 자란다.
fn invert(out: &mut Vec<Instance>) {
    let down = Quat::from_rotation_x(PI);
    let mut rig = Rig::new(out, Vec3::new(INVERT, 0.0, 0.0), Quat::IDENTITY);
    // 윗길의 아랫면에서 매달린 첨탑들
    for i in 0..15 {
        let (x, grain) = (6.0 + i as f32 * 8.6, random(i + 6000));
        if (18.0..24.0).contains(&x) {
            continue;
        }
        let long = 3.0 + grain * 3.0;
        rig.material = STONE;
        rig.part(Cylinder, [x, 16.6 - long / 2.0, -4.4], [2.0, long, 2.0], if i % 2 == 0 { 0x7d70a6 } else { 0x9a8cc8 });
        rig.part(Cylinder, [x, 16.6 - long, -4.4], [2.5, 0.5, 2.5], THEME.trim);
        rig.material = PLAIN;
        rig.turned(Cone, Vec3::new(x, 15.4 - long, -4.4), down, Vec3::new(2.4, 2.4, 2.4), hex(THEME.cloths[i as usize % 3]));
        rig.material = GLOW;
        rig.part(Box, [x, 16.9 - long * 0.6, -3.4], [0.5, 1.0, 0.1], 0xffd66b);
        rig.part(Ball, [x, 16.4 - long * 0.6, -3.4], [0.5, 0.5, 0.1], 0xffd66b);
    }
    // 발코니 아랫면에서 자라는 풀과 꽃, 거꾸로 도는 바람개비
    for i in 0..60 {
        let (x, z) = (10.6 + i as f32 * 0.44, -5.0 + random(i + 6100) * 3.0);
        let size = 0.5 + random(i + 6200) * 0.5;
        rig.material = PLAIN;
        rig.turned(Bush, Vec3::new(x, 24.9, z), down, Vec3::splat(size), hex([0x7a5ac0, 0x5b3fa8, 0x9a6fd0][i as usize % 3]));
        if i % 4 == 0 {
            rig.turned(Flower, Vec3::new(x, 24.6, z + 0.5), Quat::from_rotation_x(0.6), Vec3::splat(0.5), hex([0xff8fb0, 0xffd84a, WHITE][i as usize / 4 % 3]));
        }
    }
    for (x, y) in [(14.0, 25.0), (33.0, 25.0), (70.0, 34.0), (92.0, 34.0)] {
        models::prop(out, Pinwheel, Vec3::new(INVERT + x, y, -5.0), down, 1.5);
    }
    // 벽에 거꾸로 그려진 성문과 창
    let mut rig = Rig::new(out, Vec3::new(INVERT, 0.0, -5.95), Quat::IDENTITY);
    for i in 0..13 {
        let x = 8.0 + i as f32 * 10.0;
        rig.material = GLOW;
        for y in [30.0, 7.0] {
            if (18.0..24.5).contains(&x) && y < 10.0 {
                continue;
            }
            rig.part(Box, [x, y + 0.6, 0.0], [1.5, 2.4, 0.14], [0x7b45a6, 0xb56fd0, 0x2fa9c9][i % 3]);
            rig.part(Ball, [x, y - 0.6, 0.0], [1.5, 1.5, 0.14], [0x7b45a6, 0xb56fd0, 0x2fa9c9][i % 3]);
        }
        rig.material = PLAIN;
        rig.part(Box, [x + 5.0, 27.4, 0.05], [1.3, 2.6, 0.08], THEME.cloths[i % 5]);
        rig.turned(Cone, Vec3::new(x + 5.0, 29.1, 0.05), Quat::IDENTITY, Vec3::new(1.3, 0.9, 0.08), hex(THEME.cloths[i % 5]));
    }
    rail(out, [INVERT, INVERT + 74.0], 6.5, 5.0);
    rail(out, [INVERT + 88.0, INVERT + 136.0], 6.5, 5.0);
}

/// 정원, 태엽 탑, 온실의 기억. 저마다 그 층의 소품이 유리빛으로 남았다.
fn memory(out: &mut Vec<Instance>) {
    rail(out, [MEMORY, MEMORY + 125.0], 7.5, 5.0);
    let mut rig = Rig::new(out, Vec3::new(MEMORY, 0.0, 0.0), Quat::IDENTITY);
    for i in 0..70 {
        let x = 1.0 + i as f32 * 0.6;
        if (13.0..23.0).contains(&x) || (27.0..34.0).contains(&x) || (2.5..8.0).contains(&x) {
            continue;
        }
        let size = 0.6 + random(i + 6300) * 0.6;
        rig.turned(Bush, Vec3::new(x, size * 0.3, -6.6), Quat::from_rotation_y(i as f32), Vec3::splat(size), hex([0x4f9e3c, 0x5fae45, 0x3f8f58][i as usize % 3]));
        if i % 2 == 0 {
            rig.turned(Flower, Vec3::new(x, size * 0.8, -6.2), Quat::from_rotation_x(-0.5), Vec3::splat(0.42), hex([0xff8fb0, 0xf7f4ff, 0xffd84a][i as usize / 2 % 3]));
        }
    }
    for x in [10.5, 38.5] {
        models::prop(out, Pinwheel, Vec3::new(MEMORY + x, 2.6, -6.6), Quat::IDENTITY, 1.3);
    }
    for (x, y, size, color, turn) in [(52.0, 5.5, 3.0, 0xc98f2e, 0.0), (55.5, 9.0, 2.0, 0x8b98a8, 0.2), (65.0, 6.0, 2.6, 0xa8742c, 0.1)] {
        Rig::new(out, Vec3::new(OLD + x, y, -6.7), Quat::from_rotation_z(turn)).turned(Gear, Vec3::ZERO, Quat::IDENTITY, Vec3::new(size, size, 0.6), hex(color));
    }
    // 온실의 수정 무리
    let mut rig = Rig { material: CRYSTAL, ..Rig::new(out, Vec3::new(OLD, 0.0, 0.0), Quat::IDENTITY) };
    for i in 0..26 {
        let (x, grain) = (76.0 + i as f32 * 1.9, random(i + 6400));
        if (77.0..83.0).contains(&x) || (91.0..97.0).contains(&x) || (98.5..101.5).contains(&x) || (109.0..117.5).contains(&x) {
            continue;
        }
        rig.turned(Rock, Vec3::new(x, 0.5 + grain, -6.5), Quat::from_rotation_z((grain - 0.5) * 0.7), Vec3::new(0.7, 2.0 + grain * 2.0, 0.7), hex([WIND, 0xff9fd0, 0xb79cff][i as usize % 3]));
    }
    lanes(out);
    // 두 탑의 금테
    for (x, top) in [(80.0, 7.0), (94.0, 12.0)] {
        let mut rig = Rig::new(out, Vec3::new(OLD + x, top, -5.0), Quat::IDENTITY);
        rig.part(Box, [0.0, -0.35, 0.0], [4.16, 0.3, 4.16], GOLD);
        rig.part(Box, [0.0, -top + 0.2, 0.0], [4.3, 0.4, 4.3], 0x5a4d85);
        rig.material = GLOW;
        for y in [2.2, 4.4, 8.2].into_iter().filter(|y| y + 1.0 < top) {
            rig.part(Box, [0.0, y - top, 2.0], [0.7, 1.3, 0.08], 0xffd66b);
            rig.part(Ball, [0.0, y - top + 0.65, 2.0], [0.7, 0.7, 0.08], 0xffd66b);
        }
    }
}

/// 달리는 길의 양옆에 무너진 기둥, 머리 위에 끊긴 아치.
fn way(out: &mut Vec<Instance>) {
    rail(out, [WAY, WAY + 430.0], 8.5, 6.0);
    ruins(out, [WAY + 4.0, WAY + 426.0], -10.6);
    for (n, x) in [28.0, 68.0, 107.0, 305.0, 347.0, 386.0, 415.0].into_iter().enumerate() {
        let mut rig = Rig { material: STONE, ..Rig::new(out, Vec3::new(WAY + x, 0.0, 0.0), Quat::IDENTITY) };
        for z in [-7.5, 7.5] {
            rig.part(Box, [0.0, 4.6, z], [1.3, 9.2, 1.0], THEME.trim);
        }
        // 셋에 하나는 들보가 부러졌다.
        if n % 3 == 1 {
            rig.turned(Box, Vec3::new(0.0, 8.6, -5.0), Quat::from_rotation_x(0.3), Vec3::new(1.2, 0.9, 5.6), hex(THEME.trim));
        } else {
            rig.part(Box, [0.0, 9.5, 0.0], [1.4, 1.0, 16.4], THEME.trim);
            rig.material = PLAIN;
            rig.part(Box, [0.0, 8.9, 0.0], [0.12, 0.3, 15.0], GOLD);
            rig.part(Box, [0.02, 7.9, 0.0], [0.08, 1.9, 2.2], THEME.cloths[n % 5]);
        }
    }
}

/// 보스 무대의 창턱과 들보, 매달린 수정등.
fn arena(out: &mut Vec<Instance>, floor: &Floor) {
    let [west, east] = floor.span(8);
    let (middle, length) = ((west + east) / 2.0, east - west);
    rail(out, [west, east], 7.5, 4.0);
    let mut rig = Rig::new(out, Vec3::ZERO, Quat::IDENTITY);
    rig.part(Box, [middle, 0.84, -7.5], [length, 0.1, 1.2], GOLD);
    rig.part(Box, [middle, WALL_HEIGHT - 0.95, -7.45], [length, 0.14, 1.2], GOLD);
    for i in 0..(length / 6.5) as u32 {
        let x = west + 4.0 + i as f32 * 6.5;
        let drop = 0.9 + random(i + 40) * 1.4;
        rig.material = PLAIN;
        rig.part(Cylinder, [x, WALL_HEIGHT - 1.0 - drop / 2.0, -7.2], [0.07, drop, 0.07], GOLD);
        rig.material = CRYSTAL;
        rig.turned(Rock, Vec3::new(x, WALL_HEIGHT - 1.3 - drop, -7.2), Quat::IDENTITY, Vec3::new(0.45, 0.9, 0.45), hex(WIND));
    }
    nest(out);
}

/// 유리구슬을 받치는 금빛 받침. 바위가 떠받친다.
fn cradle(out: &mut Vec<Instance>, at: Vec3, size: f32) {
    let mut rig = Rig::new(out, at - Vec3::Y * size * 0.5, Quat::IDENTITY);
    rig.turned(Ring, Vec3::Y * size * 0.08, Quat::IDENTITY, Vec3::new(size * 0.8, size * 0.9, size * 0.8), hex(GOLD));
    for i in 0..3 {
        let turn = Quat::from_rotation_y(i as f32 * TAU / 3.0 + FRAC_PI_2);
        rig.turned(Cone, turn * Vec3::new(0.0, size * 0.2, size * 0.42), turn * Quat::from_rotation_x(0.35), Vec3::new(0.4, size * 0.5, 0.4), hex(GOLD));
    }
    rig.material = CLIFF;
    rig.turned(Cone, Vec3::NEG_Y * size * 0.5, Quat::from_rotation_x(PI), Vec3::new(size * 0.95, size, size * 0.95), hex(0xb59fe0));
}

/// 두 길의 문틀. 낮은 남쪽 벽에도 문이 있는 자리를 알려 준다.
fn lanes(out: &mut Vec<Instance>) {
    for x in [108.0, 118.0] {
        let mut rig = Rig::new(out, Vec3::new(OLD + x, 0.0, 3.0), Quat::IDENTITY);
        for z in [-1.7, 1.7] {
            rig.part(Box, [0.0, 2.35, z], [1.0, 4.7, 0.36], 0xc3b2ee);
            rig.part(Ball, [0.0, 4.9, z], [0.6; 3], GOLD);
        }
        rig.part(Box, [0.0, 4.65, 0.0], [0.7, 0.3, 3.4], 0xc3b2ee);
    }
}

/// 무대 뒤에 떠 있는 꼬마의 방. 의자는 여럿인데 앉을 사람이 없다.
fn nest(out: &mut Vec<Instance>) {
    let mut rig = Rig { material: CLIFF, ..Rig::new(out, CORE.with_y(-0.4), Quat::IDENTITY) };
    rig.turned(Cone, Vec3::NEG_Y * 4.0, Quat::from_rotation_x(PI), Vec3::new(17.0, 8.0, 9.0), hex(0xb59fe0));
    rig.material = STONE;
    rig.part(Cylinder, [0.0, 0.0, 0.0], [17.4, 0.6, 9.4], 0x8a7fb0);
    rig.material = PLAIN;
    rig.part(Cylinder, [-5.4, 0.9, 2.2], [2.2, 0.16, 2.2], 0xf6d9a8);
    rig.part(Cylinder, [-5.4, 0.55, 2.2], [0.3, 0.7, 0.3], 0x8a5a34);
    for (x, color) in [(-6.0, 0xf0596a), (-5.4, 0x2fb5d8), (-4.8, GOLD)] {
        rig.part(Cylinder, [x, 1.1, 2.4], [0.34, 0.3, 0.34], color);
    }
    for (x, z, turn) in [(-7.2, 1.8, 1.9), (-3.6, 1.8, -1.9), (5.4, 2.2, -2.6)] {
        rig.turned(Armchair, Vec3::new(x, 0.3, z), Quat::from_rotation_y(turn), Vec3::splat(1.5), Vec3::ONE);
    }
    // 정원에서 주워 온 바람개비
    for (x, tall, color) in [(3.4, 2.6, 0xff7f6a), (7.0, 2.0, 0x6fd08a), (-1.9, 1.7, 0xffd84a)] {
        rig.part(Cylinder, [x, 0.3 + tall / 2.0, 3.2], [0.1, tall, 0.1], WHITE);
        for i in 0..4 {
            let turn = Quat::from_rotation_z(i as f32 * FRAC_PI_2 + x);
            rig.turned(Cone, Vec3::new(x, 0.3 + tall, 3.35) + turn * Vec3::Y * 0.36, turn, Vec3::new(0.5, 0.7, 0.1), hex(if i % 2 == 0 { color } else { WHITE }));
        }
    }
}

/// 구슬 속에서 맴도는 원소와 공주, 번개. 프레임마다 그린다.
/// `beaten`이면 공주가 깨어나고, `free`면 구슬이 모두 열려 `ending`이 대신 그린다.
pub fn alive(out: &mut Vec<Instance>, time: f32, beaten: bool, free: bool) {
    let globes = if free { &[][..] } else { &GLOBES[..] };
    for (n, &(at, size)) in globes.iter().enumerate() {
        spirit(out, ELEMENTS[n % 4], at, size * 0.42, 12, time * 1.6 + n as f32);
    }
    if !free {
        // 유리가 돋보기처럼 안을 크게 비춘다. 멀리서도 공주가 보여야 한다.
        let drift = Vec3::new((time * 0.7).sin() * 0.12, (time * 1.1).sin() * 0.2 - 2.2, 0.0);
        let lean = if beaten { 0.0 } else { (time * 0.5).sin() * 0.09 };
        ari(out, CORE + drift, Quat::from_rotation_z(lean) * Quat::from_rotation_y(PI), 2.7, time, beaten);
        lights(out, CORE, 4.7, 0.6, time);
        let mut rig = Rig::new(out, CORE, Quat::from_rotation_z((time * 0.4).sin() * 0.05));
        rig.turned(Ring, Vec3::NEG_Y * 2.7, Quat::IDENTITY, Vec3::new(6.6, 2.6, 6.6), hex(GOLD));
    }
    // 번개는 멀리서 짧게, 방마다 다른 자리에 친다.
    let turn = (time / 3.7) as u32;
    let age = time % 3.7;
    if age < 0.22 {
        // 층이 길어 26m마다 하나씩 친다. 다른 방의 것은 그리지 않는다.
        for k in 0..(ARENA / 26.0) as u32 + 2 {
            let mut at = Vec3::new(random(turn * 9 + k) * 20.0 + k as f32 * 26.0, 19.0, 0.0);
            // 방의 북쪽 끝보다 뒤에 친다.
            at.z = match at.x {
                HALL..SHAFT => -86.0,
                RING..MEMORY => -58.0,
                EYE..WAY => -50.0,
                _ => -32.0,
            };
            for i in 0..5 {
                let to = at + Vec3::new((random(turn * 31 + k * 5 + i) - 0.5) * 6.0, -4.2, 0.0);
                let rot = Quat::from_rotation_arc(Vec3::Y, (to - at).normalize());
                let mut rig = Rig { material: ENERGY, ..Rig::new(out, at.midpoint(to), rot) };
                rig.turned(Box, Vec3::ZERO, Quat::IDENTITY, Vec3::new(0.3 * (1.0 - age * 3.0), at.distance(to) + 0.1, 0.1), hex(0xd9c4ff) * 2.0);
                at = to;
            }
        }
    }
    for (at, size) in globes.iter().copied().chain((!free).then_some((CORE, 7.6))) {
        out.push(instance(Ball, at, Quat::IDENTITY, Vec3::splat(size), hex(0xb9d8ff).extend(0.14), BUBBLE));
    }
}

/// 구한 뒤의 눈과 바라보는 곳. 대화 상자 위로 둘의 얼굴이 보이게 낮은 곳을 본다.
pub const ENDING_VIEW: (Vec3, Vec3) = (Vec3::new(ARENA + 19.0, 3.0, 0.2), Vec3::new(ARENA + 19.0, 1.3, -7.5));

/// 맑게 갠 하늘 앞의 공주와 꼬마 구름.
pub fn ending(out: &mut Vec<Instance>, time: f32) {
    let mut rig = Rig { material: GLOW, ..Rig::new(out, Vec3::ZERO, Quat::IDENTITY) };
    // 폭풍을 가리는 새벽하늘. 위로 갈수록 푸르다.
    let mut low = -30.0;
    for (high, color) in [(0.0, 0xffe3c2), (3.0, 0xffd6c4), (6.0, 0xf3d3e2), (9.0, 0xcfd8f6), (13.0, 0xa9d2f7), (40.0, 0x86c1f2)] {
        rig.part(Box, [FREED.x, (low + high) / 2.0, -23.0], [120.0, high - low, 0.4], color);
        low = high;
    }
    for i in 0..14 {
        let x = FREED.x - 26.0 + ((i as f32 * 3.9 + time * 0.25) % 52.0);
        let y = -2.5 + random(i + 9000) * 3.0 + if i % 3 == 0 { 7.0 } else { 0.0 };
        let size = 3.5 + random(i + 9100) * 3.0;
        rig.part(Ball, [x, y, -21.5], [size, size * 0.36, 1.2], WHITE);
        rig.part(Ball, [x + size * 0.22, y + size * 0.12, -21.2], [size * 0.5, size * 0.4, 1.2], WHITE);
    }
    freed(out, FREED, time);
    friend(out, FRIEND, 0.85, time);
    lights(out, FREED + Vec3::Y * 2.7, 1.5, 0.22, time);
}

/// 풀려난 공주. `at`은 발밑이다.
pub fn freed(out: &mut Vec<Instance>, at: Vec3, time: f32) {
    ari(out, at, Quat::from_rotation_y(PI + 0.2), 1.35, time, true);
}

/// 웃는 꼬마 구름. `at`은 몸 가운데다.
pub fn friend(out: &mut Vec<Instance>, at: Vec3, size: f32, time: f32) {
    let pose = Mat4::from_scale_rotation_translation(Vec3::splat(size), Quat::from_rotation_y(PI + 0.4), at + Vec3::Y * (time * 1.8).sin() * 0.1);
    let first = out.len();
    child(&mut Rig::new(out, Vec3::ZERO, Quat::IDENTITY), act::DRIFT, 0, time, true, false, |c| c);
    out[first..].iter_mut().for_each(|part| part.model = pose * part.model);
}

/// 소용돌이치는 바람 줄기.
fn whirl(out: &mut Vec<Instance>, at: Vec3, reach: f32, count: u32, turn: f32, color: u32) {
    let mut rig = Rig { material: GLOW, ..Rig::new(out, at, Quat::IDENTITY) };
    for i in 0..count {
        let t = (i as f32 + 0.5) / count as f32;
        let y = t * 2.0 - 1.0;
        // 구슬 안쪽 면을 따라 감아 오르고 두 가닥이 엇갈린다.
        let spin = Quat::from_rotation_y(turn * (1.0 + (i % 2) as f32 * 0.35) + t * 7.0 + (i % 2) as f32 * PI);
        let wide = (1.0 - y * y).sqrt() * 0.85;
        let size = Vec3::new(reach * 0.75 * wide.max(0.3), reach * 0.09, reach * 0.09);
        rig.turned(Ball, spin * Vec3::new(0.0, y * reach * 0.85, wide * reach), spin, size, hex(if i % 3 == 0 { WHITE } else { color }));
    }
}

/// 구슬에 갇힌 원소. 바람은 띠로 감아 돌고, 흙은 덩어리로 구르고, 불은 혀를 날름대며 솟고, 물은 물결치며 돈다.
fn spirit(out: &mut Vec<Instance>, element: Element, at: Vec3, reach: f32, count: u32, turn: f32) {
    let color = forms::color(Some(element));
    if element == Element::Wind {
        return whirl(out, at, reach, count, turn, color);
    }
    let mut rig = Rig { material: GLOW, ..Rig::new(out, at, Quat::IDENTITY) };
    for i in 0..count {
        let t = (i as f32 + 0.5) / count as f32;
        let grain = random(i + 8000);
        match element {
            Element::Fire => {
                let rise = (turn * 0.35 + t * 5.0).fract();
                let spin = Quat::from_rotation_y(t * TAU + turn * 0.4);
                let wide = (1.0 - rise) * (0.35 + grain * 0.3);
                let size = Vec3::new(0.42, 0.85, 0.42) * reach * (1.15 - rise) * (rise * 8.0).min(1.0);
                let color = [0xffe27a, 0xffa02e, color][(rise * 2.99) as usize];
                rig.turned(Cone, spin * Vec3::X * wide * reach + Vec3::Y * (rise * 1.5 - 0.7) * reach, spin * Quat::from_rotation_z(0.25), size, hex(color));
            }
            Element::Water => {
                let spin = Quat::from_rotation_y(t * TAU + turn * 0.8);
                let wave = (t * TAU * 3.0 + turn * 2.0).sin() * 0.3 + if i % 2 == 0 { 0.22 } else { -0.22 };
                let size = Vec3::new(0.2, 0.2 + grain * 0.12, 0.52) * reach;
                rig.turned(Ball, spin * Vec3::X * reach * 0.72 + Vec3::Y * wave * reach, spin, size, hex([color, 0xbfe8ff, 0x2a6fe0][i as usize % 3]));
            }
            _ => {
                let spin = Quat::from_rotation_y(t * TAU + turn * 0.5);
                let far = 0.35 + grain * 0.45;
                let size = Vec3::splat(reach * (0.24 + random(i + 8100) * 0.26));
                rig.turned(Rock, spin * Vec3::new(far, (random(i + 8200) - 0.5) * 0.9, 0.0) * reach, spin * Quat::from_rotation_x(turn + grain * 6.0), size, hex([color, 0x8a5a2c, 0xe8bd7a][i as usize % 3]));
            }
        }
    }
}

/// 공주를 맴도는 네 원소의 빛. 꼬리를 끈다.
fn lights(out: &mut Vec<Instance>, at: Vec3, reach: f32, size: f32, time: f32) {
    for (n, element) in ELEMENTS.into_iter().enumerate() {
        let color = hex(forms::color(Some(element)));
        for i in 0..9 {
            let back = i as f32;
            let turn = time * 0.7 + n as f32 * FRAC_PI_2 - back * 0.075;
            let spot = at + Vec3::new(turn.cos() * reach, (turn * 2.0 + n as f32).sin() * reach * 0.22, turn.sin() * reach * 0.8);
            let shade = color.lerp(Vec3::ONE, if i == 0 { 0.35 } else { 0.0 }) * (1.4 - back * 0.08);
            out.push(instance(Ball, spot, Quat::IDENTITY, Vec3::splat(size * (1.0 - back * 0.1)), shade.extend(1.0), ENERGY));
        }
    }
}

/// 아리 공주. 잠들면 두 손을 모으고, 깨어나면 손을 흔든다. `at`은 발밑이고 앞은 -Z다.
fn ari(out: &mut Vec<Instance>, at: Vec3, rot: Quat, size: f32, time: f32, awake: bool) {
    let first = out.len();
    let mut rig = Rig { material: GLOW, ..Rig::new(out, Vec3::ZERO, Quat::IDENTITY) };
    // 붓질과 그늘이 얼굴을 칙칙하게 해서 스스로 빛나게 한다.
    rig.turned(Princess, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    for side in [-1.0, 1.0] {
        let (around, lift) = match (awake, side > 0.0) {
            (false, _) => (1.95, 0.75),
            (true, true) => (0.45, 2.05 + (time * 7.0).sin() * 0.28),
            (true, false) => (0.5, 0.5 + (time * 1.7).sin() * 0.04),
        };
        let turn = Quat::from_rotation_y(side * around) * Quat::from_rotation_z(side * lift);
        rig.turned(PrincessArm, Vec3::new(side * 0.15, 0.7, 0.0), turn, Vec3::new(side, 1.0, 1.0), Vec3::ONE);
    }
    let blink = !awake || time % 3.6 < 0.12;
    for side in [-1.0, 1.0] {
        let turn = Quat::from_rotation_y(-side * 0.38);
        let eye = Vec3::new(side * 0.118, 1.035, -0.262);
        let mut put = |shape, [x, y, z]: [f32; 3], size: [f32; 3], lean: f32, color| {
            rig.turned(shape, eye + turn * Vec3::new(x, y, z) * 1.15, turn * Quat::from_rotation_z(lean), Vec3::from(size) * 1.15, hex(color));
        };
        if blink {
            // 아래로 휜 속눈썹
            for i in -2..=2 {
                let x = i as f32 * 0.024;
                put(Ball, [x, -0.035 + x * x * 9.0, -0.014 + x * x * 2.0], [0.036, 0.018, 0.018], i as f32 * 0.4, LASH);
            }
            continue;
        }
        // 안쪽부터 흰자, 홍채, 눈동자, 반짝이는 빛
        put(Ball, [0.0, 0.0, 0.0], [0.122, 0.17, 0.05], 0.0, LASH);
        put(Ball, [0.0, -0.007, -0.006], [0.112, 0.152, 0.05], 0.0, 0xfffafd);
        put(Ball, [-side * 0.004, -0.006, -0.012], [0.092, 0.146, 0.05], 0.0, 0x6a2fd0);
        put(Ball, [-side * 0.004, -0.036, -0.018], [0.07, 0.07, 0.045], 0.0, 0xc78bff);
        put(Ball, [-side * 0.004, 0.0, -0.021], [0.042, 0.07, 0.045], 0.0, 0x2c1160);
        put(Ball, [0.02, 0.036, -0.03], [0.04, 0.048, 0.035], 0.0, 0xffffff);
        put(Ball, [-0.02, -0.042, -0.032], [0.02, 0.022, 0.03], 0.0, 0xffffff);
        put(Ball, [side * 0.006, 0.074, -0.01], [0.14, 0.03, 0.05], -side * 0.1, LASH);
        put(Ball, [side * 0.072, 0.068, 0.0], [0.05, 0.018, 0.03], side * 0.35, LASH);
    }
    if awake {
        rig.part(Ball, [0.0, 0.925, -0.29], [0.075, 0.05, 0.03], 0xa82e52);
        rig.part(Ball, [0.0, 0.913, -0.297], [0.045, 0.022, 0.025], 0xff8fa0);
        rig.part(Ball, [0.0, 0.942, -0.294], [0.082, 0.018, 0.03], 0xffe4da);
    } else {
        rig.part(Ball, [0.0, 0.925, -0.296], [0.034, 0.012, 0.02], 0xc0506c);
    }
    let breathe = Vec3::new(1.0, 1.0 + (time * 2.2).sin() * 0.008, 1.0);
    let pose = Mat4::from_scale_rotation_translation(breathe * size, rot, at);
    out[first..].iter_mut().for_each(|part| part.model = pose * part.model);
}

/// 원소 도둑. 두건 쓴 그림자, 쇠로 무장한 도둑, 꼬마 구름의 차례로 바뀐다.
pub fn boss(out: &mut Vec<Instance>, b: &Boss, at: Vec3, time: f32) {
    let stage = b.act / 10;
    let t = if b.act == act::DIVE { b.ticks % act::LUNGE } else { b.ticks } as f32;
    let crouch = act::CROUCH as f32;
    let turn = Quat::from_rotation_arc(Vec3::NEG_Z, b.facing);
    let changing = b.act % 10 == act::CHANGE;
    if b.act == act::DIVE && b.ticks < act::LUNGE * 2 && t < crouch {
        // 덮칠 길을 바닥에 미리 보여 준다.
        let mut rig = Rig { material: GLOW, ..Rig::new(out, at.with_y(0.05), turn) };
        for i in 0..6 {
            let z = -2.0 - i as f32 * 2.0;
            let on = t / crouch * 6.0 > i as f32;
            for side in [-0.6f32, 0.6] {
                let lean = Quat::from_rotation_y(-side.signum() * 0.7);
                rig.turned(Box, Vec3::new(side, 0.0, z), lean, Vec3::new(1.7, 0.05, 0.4), hex(if on { 0xff4d6d } else { 0x9a4a8a }));
            }
        }
    }
    // 떨면서 부풀거나, 덮치기 전에 뒤로 젖히거나, 찍을 때 납작해진다.
    let (mut lean, mut tall) = (0.0, 1.0 + (time * 3.0).sin() * 0.03);
    match b.act {
        act::DIVE if t < crouch => lean = -0.35,
        act::DIVE if t < 72.0 => lean = 0.8,
        act::STOMP => tall = if b.ticks % 45 < 28 { 1.15 } else { 0.8 },
        act::SOB => tall = 1.0 + (time * 30.0).sin() * 0.05,
        _ => {}
    }
    let spin = if changing { t * 0.25 } else if b.act == act::SPIRAL && t > 40.0 { t * 0.3 } else { 0.0 };
    let rot = turn * Quat::from_rotation_y(spin) * Quat::from_rotation_x(-lean);
    let first = out.len();
    let lit = b.flash > 21;
    let mut rig = Rig { material: if lit { GLOW } else { PLAIN }, ..Rig::new(out, Vec3::ZERO, Quat::IDENTITY) };
    let c = |color: u32| if lit { 0xffffff } else { color };
    match stage {
        0 | 1 => thief(&mut rig, b, time, stage == 1, lit, c),
        _ => child(&mut rig, b.act, b.ticks, time, false, lit, c),
    }
    // 조립한 뒤 한꺼번에 기울이고 늘인다.
    let pose = Mat4::from_scale_rotation_translation(Vec3::new(1.0 / tall.sqrt(), tall, 1.0 / tall.sqrt()), rot, at);
    out[first..].iter_mut().for_each(|part| part.model = pose * part.model);
    // 발밑을 맴도는 훔친 원소의 기운. 모습을 바꿀 때는 온몸을 감싼다.
    let reach = if changing { 2.6 } else { 1.5 };
    for (n, element) in ELEMENTS.into_iter().enumerate() {
        whirl(out, at - Vec3::Y * if changing { 0.0 } else { 1.1 }, reach, if changing { 8 } else { 3 }, time * 6.0 + n as f32 * FRAC_PI_2, forms::color(Some(element)));
    }
    clock::chain(out, b, at);
    if changing {
        out.push(instance(Ball, at, Quat::IDENTITY, Vec3::splat(5.2), Vec4::new(0.8, 0.7, 1.0, 0.3), BUBBLE));
    }
}

/// 도둑이 곧 할 일을 바닥과 공중에 미리 보여 준다. 띠의 너비가 맞는 너비다.
pub fn omen(out: &mut Vec<Instance>, b: &Boss, at: Vec3, time: f32) {
    if b.hp <= 0.0 || b.dazed > 0 {
        return;
    }
    match b.act {
        act::BLINK if b.ticks < act::FLIT * b.level => {
            let t = b.ticks % act::FLIT;
            if t < act::SWAP {
                // 나타날 자리에 바람이 모인다.
                let near = t as f32 / act::SWAP as f32;
                whirl(out, b.mark, 1.8 - 0.6 * near, 9, time * 9.0, WIND);
                fx::floor(out, b.mark.with_y(0.06), 2.0 + near, (hex(WIND), 0.4 + 0.6 * near), (3, 0.0));
            } else if t < act::SLASH {
                // 떠난 자리에 흐려지는 허깨비가 남는다.
                let left = 1.0 - (t - act::SWAP) as f32 / (act::SLASH - act::SWAP) as f32;
                let turn = Quat::from_rotation_arc(Vec3::NEG_Z, (at - b.mark).with_y(0.0).normalize_or(Vec3::NEG_Z));
                out.push(instance(Thief, b.mark, turn, Vec3::ONE, hex(0x8a5fe0).extend(0.5 * left), BUBBLE));
                lane(out, b, at + b.facing * 1.5, 40.0, SLASH_HALF, 1.0 - left);
            }
        }
        act::DIVE if b.ticks < act::LUNGE * b.level && b.ticks % act::LUNGE < act::CROUCH => {
            lane(out, b, at, 12.0 + b.radius, b.radius, (b.ticks % act::LUNGE) as f32 / act::CROUCH as f32);
        }
        // 속임수에는 띠가 없다. 띠가 보이면 진짜다.
        act::RUSH if (wind_up(b) + 1..=wind_up(b) + act::WIND_UP).contains(&b.ticks) => {
            lane(out, b, at, at.distance(b.mark) + b.radius, b.radius, (b.ticks - wind_up(b)) as f32 / act::WIND_UP as f32);
        }
        act::KITE => whirl(out, at - Vec3::Y * 1.2, 2.0, 10, time * 8.0, WIND),
        act::STORM => {
            // 타고 다니는 먹구름. 비는 그 밑에만 떨어진다.
            let mut rig = Rig { material: PLAIN, ..Rig::new(out, at - Vec3::Y * 1.1, Quat::IDENTITY) };
            for i in 0..9 {
                let turn = Quat::from_rotation_y(i as f32 * TAU / 9.0 + time * 0.4);
                let size = 1.2 + random(i + 640) * 0.8;
                rig.turned(Ball, turn * Vec3::X * 1.4, turn, Vec3::new(size, size * 0.6, size), hex([0x5d4a9a, 0x7a68b8, 0x4a3a82][i as usize % 3]));
            }
            rig.part(Ball, [0.0, 0.0, 0.0], [2.8, 0.9, 2.8], 0x5d4a9a);
        }
        _ => {}
    }
}

/// `from`에서 보스가 보는 쪽으로 지나갈 바닥의 띠. 무대 밖은 그리지 않는다. `near`는 지나갈 때가 가까운 정도다.
fn lane(out: &mut Vec<Instance>, b: &Boss, from: Vec3, long: f32, half: f32, near: f32) {
    let edge = |at: f32, way: f32, wall: f32| if way.abs() < 0.01 { f32::INFINITY } else { (wall * way.signum() - at) / way };
    let long = long.min(edge(from.z, b.facing.z, DEPTH)).min(edge(from.x - b.home.x, b.facing.x, if b.facing.x > 0.0 { 10.0 } else { 17.0 })).max(0.0);
    let turn = Quat::from_rotation_arc(Vec3::X, b.facing);
    let middle = (from + b.facing * long / 2.0).with_y(0.05);
    out.push(instance(Box, middle, turn, Vec3::new(long, 0.02, half * 2.0), hex(0xff4d6d).extend(0.2 + 0.3 * near), GLOW));
    for side in [-1.0, 1.0] {
        out.push(instance(Box, middle + turn * Vec3::Z * side * (half - 0.05), turn, Vec3::new(long, 0.05, 0.1), hex(0xff4d6d).extend(1.0), GLOW));
    }
}

/// 훔친 유리구슬. 갇힌 원소가 빨리 돌고 밝아지면 곧 뿜는다.
pub fn prop(out: &mut Vec<Instance>, p: &Prop, element: Element, at: Vec3, time: f32) {
    let size = p.size * (p.ticks as f32 / 40.0).min(1.0) * (p.life.saturating_sub(p.ticks) as f32 / 20.0).min(1.0);
    let left = MARBLE_BEAT - p.ticks % MARBLE_BEAT;
    let ripe = 1.0 - (left as f32 / MARBLE_WARN as f32).min(1.0);
    let color = hex(forms::color(Some(element)));
    spirit(out, element, at, size * 0.75, 9, time * (3.0 + if p.flung.is_some() { 9.0 } else { 0.0 }));
    if ripe > 0.0 {
        out.push(instance(Ball, at, Quat::IDENTITY, Vec3::splat(size * 1.1 * ripe), color.lerp(Vec3::ONE, 0.4).extend(1.0), ENERGY));
    }
    out.push(instance(Ball, at, Quat::IDENTITY, Vec3::splat(size * 2.0), color.lerp(Vec3::ONE, 0.5).extend(0.3), BUBBLE));
    if p.flung.is_none() {
        out.push(instance(Ring, at.with_y(0.12), Quat::IDENTITY, Vec3::new(size * 1.6, 0.8, size * 1.6), hex(GOLD).extend(1.0), PLAIN));
    }
}

fn thief(rig: &mut Rig, b: &Boss, time: f32, armed: bool, lit: bool, c: impl Fn(u32) -> u32) {
    rig.turned(Thief, Vec3::Y * (time * 4.0).sin() * 0.04, Quat::IDENTITY, Vec3::ONE, glare(lit));
    let angry = b.act % 10 != act::DRIFT;
    let old = rig.material;
    rig.material = GLOW;
    for side in [-0.32, 0.32] {
        rig.part(Ball, [side, 0.98, -0.95], [0.32, if angry { 0.26 } else { 0.42 }, 0.16], c(if angry { 0xffc928 } else { WIND }));
    }
    rig.material = old;
    // 떠 있는 장갑. 공격할 때 치켜들고 기운을 모은다.
    let raised = matches!(b.act, act::SWEEP | act::SPIRAL | act::DIVE | act::GEARS) || matches!(b.act % 10, act::THROW | act::GUARD);
    for side in [-1.0, 1.0] {
        let hand = Vec3::new(side * 1.75, if raised { 1.1 } else { 0.1 } + (time * 3.0 + side).sin() * 0.1, -0.5);
        rig.turned(ThiefGlove, hand, Quat::IDENTITY, Vec3::new(side, 1.0, 1.0), glare(lit));
        if raised {
            let old = std::mem::replace(&mut rig.material, GLOW);
            let grow = 0.3 + (b.ticks as f32 / 40.0).min(1.0) * 0.6;
            rig.turned(Rock, hand + Vec3::Y * 0.85, Quat::from_rotation_y(time * 8.0), Vec3::splat(grow), hex(0xff6fb5));
            rig.material = old;
        }
    }
    if !armed {
        return;
    }
    // 훔친 쇠붙이로 만든 갑옷과 등 뒤의 톱니
    rig.turned(ThiefArmor, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, glare(lit));
    rig.turned(ThiefWheel, Vec3::new(0.0, 0.7, 1.15), Quat::from_rotation_z(time * 1.5), Vec3::ONE, glare(lit));
}

/// 두건이 벗겨진 꼬마 구름. `glad`면 눈물을 그치고 웃는다.
fn child(rig: &mut Rig, doing: u32, ticks: u32, time: f32, glad: bool, lit: bool, c: impl Fn(u32) -> u32) {
    let sobbing = doing == act::SOB;
    let breathe = 1.0 + (time * 2.5).sin() * 0.02;
    rig.turned(Cloud, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(breathe), glare(lit));
    // 커다란 눈과 발그레한 볼
    for side in [-0.42, 0.42] {
        let open = if sobbing { 0.12 } else { 0.55 };
        rig.part(Ball, [side, 0.12, -1.0], [0.4, open, 0.2], DARK);
        if !sobbing {
            rig.part(Ball, [side - 0.07, 0.25, -1.1], [0.15, 0.18, 0.08], WHITE);
            rig.part(Ball, [side + 0.08, 0.0, -1.1], [0.08; 3], WHITE);
        }
        let brow = Quat::from_rotation_z(-side.signum() * if glad { 0.15 } else { 0.4 });
        rig.turned(Box, Vec3::new(side, 0.58, -0.98), brow, Vec3::new(0.38, 0.08, 0.08), hex(c(0x8a7fc0)));
        rig.part(Ball, [side * 1.75, -0.18, -0.86], [0.34, 0.2, 0.14], c(0xff9fc0));
        // 눈물은 볼을 타고 떨어진다.
        for i in 0..if sobbing { 4 } else { i32::from(!glad) } {
            let fall = (time * 1.6 + i as f32 * 0.25 + side).fract();
            rig.part(Ball, [side * (1.1 + fall * if sobbing { 1.6 } else { 0.2 }), -0.15 - fall * 1.1, -1.12], [0.17, 0.26, 0.17], 0x6fd0f0);
        }
        // 작은 손
        let up = if doing == act::HAIL || matches!(doing % 10, act::THROW | act::GUARD) { 1.3 } else if sobbing { 0.35 } else { -0.45 };
        rig.part(Ball, [side.signum() * 1.4, up + (time * 6.0 + side).sin() * 0.08, -0.55], [0.55; 3], c(0xffffff));
    }
    rig.part(Ball, [0.0, -0.38, -1.06], [if sobbing || glad { 0.5 } else { 0.26 }, if sobbing { 0.42 } else if glad { 0.24 } else { 0.12 }, 0.14], c(0xb0457a));
    if !glad && doing == 20 + act::DRIFT {
        // 곧 뿌릴 눈물이 머리 위에 맺힌다.
        let grow = (ticks as f32 / act::SNIFF as f32).min(1.0) * if ticks <= act::SNIFF { 0.6 } else { 0.0 };
        let old = std::mem::replace(&mut rig.material, GLOW);
        for side in [-0.6, 0.0, 0.6] {
            rig.part(Rock, [side, 2.6 - side.abs() * 0.4, -0.2], [grow; 3], 0x6fd0f0);
        }
        rig.material = old;
    }
    // 머리에 돋은 새싹
    for side in [-1.0, 1.0] {
        let leaf = Quat::from_rotation_z(-side * (1.0 + (time * 4.0).sin() * 0.12));
        rig.turned(Ball, Vec3::new(side * 0.26, 1.92, 0.1), leaf, Vec3::new(0.22, 0.6, 0.12), hex(c(0x7ccf4e)));
    }
}
