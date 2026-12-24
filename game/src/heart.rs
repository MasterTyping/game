//! 성의 심장의 장식과 원소 도둑, 아리 공주. 북쪽 벽이 없어 폭풍이 그대로 보인다.

use glam::{Mat4, Quat, Vec3};
use sim::boss::{Boss, Prop};
use sim::camera::{LENS, Pose};
use sim::castle::{DEPTH, Floor, Place, WALL_HEIGHT};
use sim::heart::layout::{ARENA, COURT, EYE, HALL, INVERT, MEMORY, OLD, RING, SHAFT, WAY};
use sim::heart::{MARBLE_BEAT, MARBLE_WARN, SLASH_HALF, act, wind_up};
use sim::level::{Level, Look};
use sim::rpg::Element;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::dressing::{gothic, heart as relics};
use crate::models::{Rig, Theme, WHITE, hex, instance, random};
use crate::rooms::dress;
use crate::{ari, forms, fx, models};
use crate::puppet::{Stage, Troupe};
use crate::render::{BRICK, BUBBLE, CLIFF, ENERGY, GLOW, Instance, PLAIN, STONE};
use crate::shapes::Shape::*;

pub const THEME: Theme = Theme {
    floor: (STONE, 0x9c90b8),
    wall: (BRICK, 0x8a6068),
    hedge: (STONE, 0x4c4062),
    trim: 0xac98b2,
    cloths: [0x5b3fa8, 0xff6fb5, 0x2fa9c9, 0x3d2f7a, 0xe0a52e],
    green: false,
};

const GOLD: u32 = 0xf2b632;
/// 보랏빛 하늘이 물든 돌
const VEIL: u32 = 0xc8bce0;
const WIND: u32 = 0x8ff0ff;
/// 놋쇠에 곱해 푸른 쇠로 바꾸는 빛깔
const STEEL: u32 = 0xa8b8f0;
/// 거꾸로 자라 볕을 못 본 잎
const DUSK: Vec3 = Vec3::new(0.62, 0.62, 0.95);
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
    (400.0, 0x140e35),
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
    globe(SHAFT + 16.0, 8.6, -2.1, 1.7),
    globe(SHAFT + 46.0, 8.6, -2.1, 1.7),
    globe(SHAFT + 24.0, 20.6, -2.1, 1.7),
    globe(SHAFT + 50.0, 20.6, -2.1, 1.7),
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
/// 엔딩에서 공주와 꼬마 구름이 서는 옥좌 무대의 자리. 창턱 위라 아무도 밟을 수 없어 길을 막지 않는다.
const FREED: Vec3 = Vec3::new(sim::throne::ARENA + 20.2, 0.89, -7.5);
const FRIEND: Vec3 = Vec3::new(sim::throne::ARENA + 18.0, 2.1, -7.7);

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

/// 떠 있는 바닥의 돌띠와 모퉁이의 보석, 허공 쪽 벼랑의 윗면.
fn trims(out: &mut Vec<Instance>, level: &Level) {
    for b in level.blocks.iter().filter(|b| b.look == Look::Floor && b.half.y == 0.5) {
        let top = b.center + Vec3::Y * 0.5;
        ledge(out, top, b.rot, [b.half.x, b.half.z], 0..4);
        for (x, z) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
            gem(out, top + b.rot * Vec3::new(x * (b.half.x - 0.35), 0.0, z * (b.half.z - 0.35)), 0.8, VEIL, WIND);
        }
    }
    // `dress`는 길에서 먼 벼랑의 윗면을 깔지 않는다.
    for b in level.blocks.iter().filter(|b| b.look == Look::Prop && b.half.x > 1.3 && b.half.z > 1.3 && b.center.z.abs() >= 8.0) {
        let mut rig = Rig { material: STONE, ..Rig::new(out, b.center + Vec3::Y * b.half.y, Quat::IDENTITY) };
        rig.part(Box, [0.0, -0.1, 0.0], [b.half.x * 2.0 + 0.1, 0.24, b.half.z * 2.0 + 0.1], THEME.floor.1);
    }
}

/// 네모난 윗면의 옆을 두르는 돌띠. 옆면은 남, 동, 북, 서의 차례다.
fn ledge(out: &mut Vec<Instance>, top: Vec3, rot: Quat, [x, z]: [f32; 2], sides: std::ops::Range<u32>) {
    for k in sides {
        let turn = rot * Quat::from_rotation_y(k as f32 * FRAC_PI_2);
        let (half, deep) = if k % 2 == 0 { (x, z) } else { (z, x) };
        let at = |side: f32| top + turn * Vec3::new(side * half, 0.0, deep);
        gothic::row(out, Cornice, at(-1.0), at(1.0), turn, VEIL);
    }
}

/// 쇠발톱이 문 보석.
pub fn gem(out: &mut Vec<Instance>, foot: Vec3, size: f32, stone: u32, color: u32) {
    let mut rig = Rig::new(out, foot, Quat::IDENTITY);
    rig.turned(GemMount, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(size), hex(stone));
    rig.material = GLOW;
    rig.turned(Rock, Vec3::Y * 0.56 * size, Quat::IDENTITY, Vec3::new(0.30, 0.44, 0.30) * size, hex(color));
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
        rig.turned(Cone, Vec3::NEG_Y * size * 0.5, Quat::from_rotation_x(PI), Vec3::new(size, size * 1.3, size * 0.9), hex(0xb8a4c8));
        rig.material = STONE;
        rig.turned(Rock, Vec3::Y * size * 0.12, Quat::IDENTITY, Vec3::new(size * 1.1, size * 0.5, size), hex(0x7d6c88));
    }
}

/// 남쪽 담의 난간과 그 위의 보석. `z`는 담의 가운데다.
fn rail(out: &mut Vec<Instance>, [west, east]: [f32; 2], z: f32, step: f32) {
    gothic::row(out, Balustrade, Vec3::new(west, 0.8, z + 0.5), Vec3::new(east, 0.8, z + 0.5), Quat::IDENTITY, VEIL);
    for i in 0..((east - west) / step) as u32 {
        gem(out, Vec3::new(west + step / 2.0 + i as f32 * step, 0.85, z), 1.0, VEIL, if i % 2 == 0 { WIND } else { 0xffc05a });
    }
}

/// 북쪽 허공에 늘어선 부러진 기둥과 끊긴 아치.
fn ruins(out: &mut Vec<Instance>, [west, east]: [f32; 2], z: f32) {
    for i in 0..((east - west) / 13.0) as u32 {
        let r = |n: u32| random(i * 11 + n + 4000 + west as u32);
        let tall = 4.0 + r(0) * 7.0;
        gothic::ruin(out, Vec3::new(west + 5.0 + i as f32 * 13.0, -1.0, z), tall, r(1));
    }
}

fn court(out: &mut Vec<Instance>) {
    rail(out, [COURT, COURT + 112.0], 8.5, 5.0);
    ruins(out, [COURT + 18.0, COURT + 112.0], -11.0);
    // 위 테라스 밑에 매달린 사슬등
    for x in [27.0, 33.0, 39.0, 45.0, 65.0, 71.0, 77.0, 83.0] {
        relics::lamp(out, Vec3::new(COURT + x, 11.3, -1.8), Quat::IDENTITY, 1.2);
    }
}

/// 갱의 벽에 붙은 톱니와 놋쇠 관.
fn shaft(out: &mut Vec<Instance>) {
    const WALL: f32 = -3.0;
    for (n, y) in [9.0, 21.0, 33.0, 45.0].into_iter().enumerate() {
        for i in 0..15 {
            models::prop(out, Conduit, Vec3::new(SHAFT + 10.0 + i as f32 * 4.0, y, WALL), Quat::IDENTITY, 1.0);
        }
        for i in 0..8 {
            let x = SHAFT + 11.0 + i as f32 * 7.6;
            models::prop(out, Conduit, Vec3::new(x, y - 2.0, WALL), Quat::from_rotation_z(FRAC_PI_2), 1.0);
            // 벽의 높은 창
            gothic::window(out, Vec3::new(x + 3.8, y - 4.4, WALL), Quat::IDENTITY, [1.3, 2.6], VEIL, Some(hex([0x6a3c9c, 0x7b45a6, 0x2f7fa9][(i + n) % 3])));
        }
    }
    // 창을 가리지 않게 창 사이의 관 위에 단다.
    for (n, y, size, color) in [(3.0, 5.0, 2.6, STEEL), (0.0, 17.0, 2.2, 0xffffff), (4.0, 19.0, 2.6, STEEL), (2.0, 29.5, 2.4, 0xffffff), (5.0, 30.0, 2.6, STEEL), (6.0, 42.0, 2.6, 0xffffff), (3.0, 43.0, 2.4, STEEL)] {
        cog(out, Vec3::new(SHAFT + 11.0 + n * 7.6, y, WALL + 0.3), n, size, color);
    }
}

fn cog(out: &mut Vec<Instance>, at: Vec3, turn: f32, size: f32, color: u32) {
    Rig::new(out, at, Quat::from_rotation_z(turn)).turned(Cog, Vec3::ZERO, Quat::IDENTITY, Vec3::new(size, size, size.sqrt()) * 1.1, hex(color));
}

/// 거꾸로 매달린 앞마당. 나무와 바람개비와 탑이 모두 아래로 자란다.
fn invert(out: &mut Vec<Instance>) {
    let down = Quat::from_rotation_x(PI);
    // 윗길의 아랫면에서 매달린 망루들
    for i in 0..15 {
        let x = 6.0 + i as f32 * 8.6;
        if (18.0..24.0).contains(&x) {
            continue;
        }
        let long = 3.0 + random(i + 6000) * 3.0;
        let mut rig = Rig::new(out, Vec3::new(INVERT + x, 16.6, -4.4), down);
        rig.turned(Turret, Vec3::ZERO, Quat::IDENTITY, Vec3::new(1.0, long / 3.0, 1.0), hex(VEIL));
        rig.turned(Spire, Vec3::Y * long, Quat::IDENTITY, Vec3::new(1.15, 1.0, 1.15), hex(VEIL) * 2.0);
    }
    // 발코니 아랫면에서 자라는 덤불과 고사리, 거꾸로 도는 바람개비
    for i in 0..16 {
        let at = Vec3::new(INVERT + 10.6 + i as f32 * 1.7, 25.0, -5.0 + random(i + 6100) * 2.6);
        let size = 0.7 + random(i + 6200) * 0.4;
        Rig::new(out, at, down * Quat::from_rotation_y(i as f32 * 2.0)).turned([Shrub, FernClump][i as usize % 2], Vec3::ZERO, Quat::IDENTITY, Vec3::splat(size), DUSK);
    }
    for (x, y) in [(14.0, 25.0), (33.0, 25.0), (70.0, 34.0), (92.0, 34.0)] {
        models::prop(out, Pinwheel, Vec3::new(INVERT + x, y, -5.0), down, 1.5);
    }
    // 벽에 거꾸로 그려진 성문과 창
    for i in 0..13 {
        let x = 8.0 + i as f32 * 10.0;
        for y in [30.0, 7.0] {
            if (18.0..24.5).contains(&x) && y < 10.0 {
                continue;
            }
            gothic::window(out, Vec3::new(INVERT + x, y + 0.6, -6.0), Quat::from_rotation_z(PI), [1.5, 2.8], VEIL, Some(hex([0x7b45a6, 0x9c5cb8, 0x2f7fa9][i % 3])));
        }
        gothic::banner(out, Vec3::new(INVERT + x + 5.0, 26.1, -6.0), Quat::from_rotation_z(PI), 3.4, hex(THEME.cloths[i % 5]) * 0.8);
    }
    rail(out, [INVERT, INVERT + 74.0], 6.5, 5.0);
    rail(out, [INVERT + 88.0, INVERT + 136.0], 6.5, 5.0);
}

/// 정원, 태엽 탑, 온실의 기억. 저마다 그 층의 소품이 유리빛으로 남았다.
fn memory(out: &mut Vec<Instance>) {
    rail(out, [MEMORY, MEMORY + 125.0], 7.5, 5.0);
    for i in 0..26 {
        let x = 1.0 + i as f32 * 1.6;
        if (13.0..23.0).contains(&x) || (27.0..34.0).contains(&x) || (2.5..8.0).contains(&x) {
            continue;
        }
        models::prop(out, [Shrub, Wildflowers, FernClump][i % 3], Vec3::new(MEMORY + x, 0.0, -6.5), Quat::from_rotation_y(i as f32), 0.9 + random(i as u32 + 6300) * 0.4);
    }
    for x in [10.5, 38.5] {
        models::prop(out, Pinwheel, Vec3::new(MEMORY + x, 2.6, -6.6), Quat::IDENTITY, 1.3);
    }
    for (x, y, size, color, turn) in [(52.0, 5.5, 3.0, 0xffffff, 0.0), (55.5, 9.0, 2.0, STEEL, 0.2), (65.0, 6.0, 2.6, 0xffffff, 0.1)] {
        cog(out, Vec3::new(OLD + x, y, -6.95), turn, size, color);
    }
    // 온실의 수정 무리
    for i in 0..17 {
        let (x, grain) = (76.0 + i as f32 * 2.9, random(i + 6400));
        if (76.5..83.5).contains(&x) || (90.5..97.5).contains(&x) || (98.0..102.0).contains(&x) || (108.5..118.0).contains(&x) {
            continue;
        }
        models::prop(out, CrystalCluster, Vec3::new(OLD + x, 0.0, -6.4), Quat::from_rotation_y(grain * TAU), 1.3 + grain * 0.7);
    }
    lanes(out);
    // 두 탑의 돌띠와 불 켜진 창
    for (x, top) in [(80.0, 7.0), (94.0, 12.0)] {
        ledge(out, Vec3::new(OLD + x, top, -5.5), Quat::IDENTITY, [2.0, 2.5], 0..2);
        ledge(out, Vec3::new(OLD + x, top, -5.5), Quat::IDENTITY, [2.0, 2.5], 3..4);
        for y in [2.2, 4.4, 8.2].into_iter().filter(|y| y + 1.0 < top) {
            gothic::window(out, Vec3::new(OLD + x, y, -3.0), Quat::IDENTITY, [0.8, 1.2], VEIL, Some(hex(0xe09a48)));
        }
    }
}

/// 달리는 길의 양옆에 무너진 기둥, 머리 위에 끊긴 아치.
fn way(out: &mut Vec<Instance>) {
    rail(out, [WAY, WAY + 430.0], 8.5, 6.0);
    ruins(out, [WAY + 4.0, WAY + 426.0], -10.6);
    for (n, x) in [28.0, 68.0, 107.0, 305.0, 347.0, 386.0, 415.0].into_iter().enumerate() {
        // 다발기둥은 벽에 붙는 반쪽이라 등을 맞댄다.
        let mut pier = |z: f32, top: f32| [-1.0, 1.0].into_iter().for_each(|side| gothic::pillar(out, Vec3::new(WAY + x, 0.0, z), Quat::from_rotation_y(side * FRAC_PI_2), top, true, VEIL));
        // 셋에 하나는 아치가 무너졌다.
        if n % 3 == 1 {
            pier(-7.5, 6.2);
            pier(7.5, 3.4);
            continue;
        }
        pier(-7.5, 6.2);
        pier(7.5, 6.2);
        for side in [-1.0, 1.0] {
            let turn = Quat::from_rotation_y(side * FRAC_PI_2);
            Rig::new(out, Vec3::new(WAY + x, 6.2, 0.0), turn).turned(Arcade, Vec3::ZERO, Quat::IDENTITY, Vec3::new(15.0 / 8.0, 0.9, 1.6), hex(VEIL));
        }
    }
}

/// 보스 무대의 창턱과 들보, 매달린 수정등.
fn arena(out: &mut Vec<Instance>, floor: &Floor) {
    let [west, east] = floor.span(8);
    rail(out, [west, east], 7.5, 4.0);
    sill(out, [west, east], VEIL);
    for i in 0..((east - west) / 6.5) as u32 {
        relics::lamp(out, Vec3::new(west + 4.0 + i as f32 * 6.5, WALL_HEIGHT - 1.0, -7.2), Quat::IDENTITY, 0.8 + random(i + 40) * 0.5);
    }
    nest(out);
    posts(out, [west, east], &THEME);
}

/// 보스 무대의 들보를 받치는 두 기둥. 양옆의 벽은 낮게만 그린다.
pub fn posts(out: &mut Vec<Instance>, sides: [f32; 2], theme: &Theme) {
    let mut rig = Rig { material: STONE, ..Rig::new(out, Vec3::ZERO, Quat::IDENTITY) };
    sides.into_iter().for_each(|x| rig.part(Box, [x, WALL_HEIGHT / 2.0 - 0.45, -7.5], [1.0, WALL_HEIGHT - 0.9, 1.0], theme.wall.1));
}

/// 보스 무대의 북쪽 창턱과 들보에 두른 석물.
pub fn sill(out: &mut Vec<Instance>, [west, east]: [f32; 2], stone: u32) {
    for (shape, y) in [(Balustrade, 0.8), (Cornice, WALL_HEIGHT - 0.4)] {
        gothic::row(out, shape, Vec3::new(west, y, -7.0), Vec3::new(east, y, -7.0), Quat::IDENTITY, stone);
    }
}

/// 유리구슬을 받치는 쇠 받침. 떠 있는 성의 조각이 떠받친다.
fn cradle(out: &mut Vec<Instance>, at: Vec3, size: f32) {
    let mut rig = Rig::new(out, at, Quat::IDENTITY);
    rig.turned(Claw, Vec3::ZERO, Quat::from_rotation_y(at.x), Vec3::splat(size), Vec3::ONE);
    rig.turned(Isle, Vec3::NEG_Y * size * 0.71, Quat::from_rotation_y(at.x * 2.0), Vec3::new(0.62, 0.55, 0.62) * size, hex(VEIL));
}

/// 두 길의 문틀. 낮은 남쪽 벽에도 문이 있는 자리를 알려 준다.
fn lanes(out: &mut Vec<Instance>) {
    for x in [108.0, 118.0] {
        // 기둥은 두께 0.8인 벽을 감싸고, 문간으로 나오지 않게 가늘다.
        let mut rig = Rig::new(out, Vec3::new(OLD + x + 0.45, 0.0, 3.0), Quat::from_rotation_y(-FRAC_PI_2));
        for side in [-1.85, 1.85] {
            rig.turned(Pier, Vec3::new(side, 0.0, 0.0), Quat::IDENTITY, Vec3::new(0.5, 1.05, 1.7), hex(VEIL));
            rig.turned(Capital, Vec3::new(side, 3.15, 0.0), Quat::IDENTITY, Vec3::new(0.5, 0.5, 1.3), hex(VEIL));
        }
        rig.turned(Arcade, Vec3::new(0.0, 3.6, 0.45), Quat::IDENTITY, Vec3::new(3.7 / 8.0, 0.42, 1.4), hex(VEIL));
    }
}

/// 무대 뒤에 떠 있는 꼬마의 방. 의자는 여럿인데 앉을 사람이 없다.
fn nest(out: &mut Vec<Instance>) {
    let foot = CORE.with_y(-0.1);
    out.push(instance(Isle, foot, Quat::IDENTITY, Vec3::new(8.8, 4.6, 4.8), hex(VEIL).extend(1.0), PLAIN));
    for (shape, x, z, turn, size) in [
        (HighChair, -7.0, 1.4, 1.2, 1.15),
        (HighChair, -3.9, 2.6, 0.3, 1.15),
        (HighChair, 5.4, 2.0, -0.6, 1.15),
        (ElementJars, -5.4, 2.6, 0.4, 0.9),
        (Relics, 3.7, 3.0, -0.3, 1.0),
        (Candelabra, 6.9, 1.7, 0.0, 1.0),
        (Reliquary, -2.2, 3.7, 0.1, 0.9),
    ] {
        relics::put(out, shape, foot + Vec3::new(x, 0.0, z), Quat::from_rotation_y(turn), size);
    }
}

/// 구슬 속에서 맴도는 원소와 공주, 번개. 프레임마다 그린다.
/// `beaten`이면 공주가 깨어나고, `free`면 공주가 구슬을 열고 옥좌로 떠난 뒤다.
pub fn alive(s: &mut Stage, troupe: &Troupe, time: f32, beaten: bool, free: bool) {
    for (n, &(at, size)) in GLOBES.iter().enumerate() {
        spirit(s.out, ELEMENTS[n % 4], at, size * 0.42, 12, time * 1.6 + n as f32);
    }
    if !free {
        // 유리가 돋보기처럼 안을 크게 비춘다. 멀리서도 공주가 보여야 한다.
        let drift = Vec3::new((time * 0.7).sin() * 0.12, (time * 1.1).sin() * 0.2 - 2.2, 0.0);
        let lean = if beaten { 0.0 } else { (time * 0.5).sin() * 0.09 };
        ari::princess(s, troupe, CORE + drift, Quat::from_rotation_z(lean) * Quat::from_rotation_y(PI), 1.35, time, if beaten { ari::Guest::Glad } else { ari::Guest::Asleep });
        lights(s.out, CORE, 4.7, 0.6, time);
        models::prop(s.out, Claw, CORE, Quat::IDENTITY, 7.5);
    }
    let out = &mut *s.out;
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
    for (at, size) in GLOBES.iter().copied().chain((!free).then_some((CORE, 7.6))) {
        out.push(instance(Ball, at, Quat::IDENTITY, Vec3::splat(size), hex(0xb9d8ff).extend(0.14), BUBBLE));
    }
}

/// 구한 뒤의 눈과 바라보는 곳. 대화 상자 위로 둘의 얼굴이 보이게 낮은 곳을 본다.
pub const ENDING_VIEW: Pose = Pose { eye: Vec3::new(sim::throne::ARENA + 19.0, 3.0, 0.2), target: Vec3::new(sim::throne::ARENA + 19.0, 1.3, -7.5), lens: LENS };

/// 맑게 갠 하늘 앞의 공주와 꼬마 구름. `glad`가 아니면 둘 다 웃음을 거두고 손을 모은다.
pub fn ending(s: &mut Stage, troupe: &Troupe, time: f32, glad: bool) {
    let mut rig = Rig { material: GLOW, ..Rig::new(s.out, Vec3::ZERO, Quat::IDENTITY) };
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
    freed(s, troupe, FREED, time, glad);
    friend(s, troupe, FRIEND, 0.6, time, glad);
    lights(s.out, FREED + Vec3::Y * 2.7, 1.5, 0.22, time);
}

/// 풀려난 공주. `at`은 발밑이다.
pub fn freed(s: &mut Stage, troupe: &Troupe, at: Vec3, time: f32, glad: bool) {
    ari::princess(s, troupe, at, Quat::from_rotation_y(PI + 0.2), 0.675, time, if glad { ari::Guest::Glad } else { ari::Guest::Sorry });
}

/// 놀러 온 꼬마 구름. `at`은 몸 가운데다.
pub fn friend(s: &mut Stage, troupe: &Troupe, at: Vec3, size: f32, time: f32, glad: bool) {
    // 체력이 없는 보스는 눈물을 그치고 웃는다.
    let b = Boss { awake: !glad, act: 20 + act::DRIFT, facing: Quat::from_rotation_y(PI + 0.4) * Vec3::NEG_Z, ..Boss::new(Place::Heart, at, 1.0, 0.0) };
    let first = s.out.len();
    troupe.still(s, &b, at + Vec3::Y * (time * 1.8).sin() * 0.1, time);
    let small = Mat4::from_translation(at) * Mat4::from_scale(Vec3::splat(size)) * Mat4::from_translation(-at);
    s.out[first..].iter_mut().for_each(|part| part.model = small * part.model);
}

/// 소용돌이치는 바람 줄기.
pub(crate) fn whirl(out: &mut Vec<Instance>, at: Vec3, reach: f32, count: u32, turn: f32, color: u32) {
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
pub(crate) fn lane(out: &mut Vec<Instance>, b: &Boss, from: Vec3, long: f32, half: f32, near: f32) {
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
