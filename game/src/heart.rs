//! 성의 심장의 장식과 원소 도둑, 아리 공주. 바닥이 꺼진 옛 홀이라 벽 너머가 아니라 발밑이 비어 있다.

use glam::{Mat4, Quat, Vec3};
use sim::boss::{Boss, Prop};
use sim::camera::{LENS, Pose};
use sim::arena::Stage as Ground;
use sim::castle::{DOOR_HEIGHT, Place};
use sim::heart::isles::CENTER;
use sim::heart::layout::{ARENA, COURT, EYE, HALL, INVERT, MEMORY, OLD, RING, SHAFT, TOP, WAY};
use sim::heart::{MARBLE_BEAT, MARBLE_WARN, SLASH_HALF, act, wind_up};
use sim::level::{Level, Look};
use sim::rpg::Element;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::dressing::{gothic, heart as relics};
use crate::fx::{Bulk, Style};
use crate::models::{Rig, Theme, WHITE, hex, instance, random};
use crate::rooms::dress;
use crate::{ari, forms, fx, models};
use crate::puppet::{Stage, Troupe};
use crate::render::{BRICK, BUBBLE, ENERGY, GLOW, Instance, PLAIN, STONE};
use crate::shapes::Shape::*;

pub mod drum;
pub mod isles;

pub const THEME: Theme = Theme {
    floor: (STONE, 0x9c9aa8),
    wall: (STONE, 0x7c7a86),
    hedge: (STONE, 0x5a5866),
    trim: 0xa8a4b0,
    cloths: [0x5b3fa8, 0xff6fb5, 0x2fa9c9, 0x3d2f7a, 0xe0a52e],
    green: false,
};

/// 빛을 잃은 놋쇠. 새 금빛은 주울 것과 헷갈린다.
const GOLD: u32 = 0xa8843c;
/// 새로 두른 벽의 돌(`gothic::style`)과 같은 빛깔
const VEIL: u32 = 0xe8e6f0;
const WIND: u32 = 0x8ff0ff;
/// 놋쇠에 곱해 푸른 쇠로 바꾸는 빛깔
const STEEL: u32 = 0xa8b8f0;
/// 긴 길의 끝에서 빛나는 장미창: 가운데와 크기, 보는 쪽.
const ROSES: [(Vec3, f32, f32); 7] = [
    (Vec3::new(COURT + 111.9, 19.0, 0.0), 3.0, -FRAC_PI_2),
    (Vec3::new(HALL + 124.95, 11.5, 0.0), 2.6, -FRAC_PI_2),
    (Vec3::new(HALL - 0.95, 11.5, 0.0), 2.6, FRAC_PI_2),
    (Vec3::new(HALL + 62.0, 17.0, -64.95), 2.6, 0.0),
    (Vec3::new(RING + 34.0, 14.5, -44.95), 2.6, 0.0),
    (Vec3::new(MEMORY + 124.9, 19.0, 0.0), 3.0, -FRAC_PI_2),
    (Vec3::new(WAY + 429.9, 17.5, 0.0), 2.8, -FRAC_PI_2),
];
/// 원소를 가둔 유리구슬. 자리와 지름이다. 길에서 떨어진 허공이나 벽 앞에 떠 있다.
const GLOBES: [(Vec3, f32); 42] = [
    globe(COURT + 8.0, 5.5, -12.3, 4.4),
    globe(COURT + 33.0, 5.0, -12.3, 3.6),
    globe(COURT + 58.0, 7.0, -12.3, 5.0),
    globe(COURT + 88.0, 6.0, -12.3, 4.4),
    globe(COURT + 106.0, 9.0, -12.3, 4.0),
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
    globe(MEMORY + 24.0, 8.4, -5.2, 2.2),
    globe(MEMORY + 66.0, 8.4, -5.2, 2.2),
    globe(MEMORY + 84.0, 8.4, -5.2, 2.2),
    globe(MEMORY + 118.0, 8.4, -5.2, 2.2),
    globe(EYE + 26.0, 46.0, 0.0, 10.0),
    globe(EYE + 26.0, 26.0, 0.0, 11.0),
    globe(EYE + 26.0, 6.0, 0.0, 10.0),
    globe(WAY + 24.0, 5.0, -12.3, 4.4),
    globe(WAY + 66.0, 6.0, -12.3, 5.0),
    globe(WAY + 108.0, 5.0, -12.3, 4.2),
    globe(WAY + 156.0, 6.5, -12.3, 5.4),
    globe(WAY + 200.0, 4.6, -12.3, 4.2),
    globe(WAY + 232.0, 5.5, -12.3, 4.8),
    globe(WAY + 306.0, 6.0, -12.3, 5.0),
    globe(WAY + 366.0, 5.0, -12.3, 4.6),
    globe(WAY + 412.0, 6.0, -12.3, 4.4),
    globe(ARENA + 8.0, 7.0, 32.0, 5.0),
    globe(ARENA + 90.0, 9.0, 22.0, 6.0),
];

const fn globe(x: f32, y: f32, z: f32, size: f32) -> (Vec3, f32) {
    (Vec3::new(x, y, z), size)
}

/// 섬들의 한가운데에 뜬 커다란 유리구슬. 아리 공주가 갇혀 있다.
const CORE: Vec3 = Vec3::new(CENTER.x, 6.0, CENTER.z);
const ELEMENTS: [Element; 4] = [Element::Earth, Element::Wind, Element::Fire, Element::Water];
/// 엔딩에서 공주와 꼬마 구름이 서는 자리와 보는 눈. 왕관 지붕의 북쪽 끝이다.
const STEP: Vec3 = Vec3::new(sim::throne::spire::CENTER.x, sim::throne::spire::ROOF, sim::throne::spire::CENTER.z - 20.0);
const FREED: Vec3 = Vec3::new(STEP.x + 1.2, STEP.y, STEP.z);
const FRIEND: Vec3 = Vec3::new(STEP.x - 1.0, STEP.y + 1.2, STEP.z - 0.2);

pub fn decor(out: &mut Vec<Instance>, level: &Level) {
    dress(out, level, &THEME);
    trims(out, level);
    for (at, size) in GLOBES {
        cradle(out, at, size);
    }
    for (at, size, turn) in ROSES {
        rose(out, at, size, Quat::from_rotation_y(turn));
    }
    for (x, [north, south], [low, high], turn) in PATCHES {
        let at = Vec3::new(x, low.midpoint(high), north.midpoint(south));
        out.push(instance(HallSheet, at, Quat::from_rotation_y(turn), Vec3::new(south - north, high - low, 1.0), hex(THEME.wall.1).extend(1.0), STONE));
    }
    court(out);
    hall(out);
    ring(out);
    invert(out);
    memory(out);
    // 탑의 바닥에 내려선 자리와 나가는 문을 밝힌다.
    for [x, y, z] in [[2.6, 0.0, -7.4], [9.4, 0.0, -7.4], [1.0, TOP, 25.0], [11.0, TOP, 25.0]] {
        candle(out, Vec3::new(EYE + x, y, z));
    }
    way(out);
    nest(out);
    isles::decor(out);
    drum::decor(out);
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
    // 남쪽 벽을 낮춘 문의 들보가 허공에서 끝나지 않게 낮은 벽에 가는 기둥을 세워 받친다.
    for b in level.blocks.iter().filter(|b| b.look == Look::Prop && b.half.abs_diff_eq(Vec3::new(0.5, 0.35, 2.0), 0.01)) {
        let (foot, top) = (b.center.y + b.half.y - 0.7 - DOOR_HEIGHT + 0.8, b.center.y + b.half.y + 0.25);
        let mut rig = Rig { material: STONE, ..Rig::new(out, b.center.with_y(0.0) + Vec3::Z * 2.3, Quat::IDENTITY) };
        rig.part(Box, [0.0, (foot + top) / 2.0, 0.0], [0.7, top - foot, 0.6], THEME.trim);
        for y in [foot + 0.15, top - 0.1] {
            rig.part(Box, [0.0, y, 0.0], [1.14, 0.3, 0.86], THEME.trim);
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

/// 달빛이 비치는 둥근 창. 지름은 `size`의 4.7배다.
fn rose(out: &mut Vec<Instance>, at: Vec3, size: f32, turn: Quat) {
    let scale = Vec3::new(size, size, 1.2);
    out.push(instance(Rose, at, turn, scale, hex(VEIL).extend(1.0), BRICK));
    out.push(instance(RoseGlass, at, turn, scale, hex(0xc4b4ff).extend(1.0), GLOW));
}

/// 벽에 달빛이 드는 키 큰 창을 줄지어 낸다. `x`는 벽의 자리다.
fn bank(out: &mut Vec<Instance>, x: f32, foot: f32, turn: f32, size: Vec3, spots: &[f32]) {
    let style = gothic::style(Place::Heart);
    for &z in spots {
        crate::hall::window(out, Vec3::new(x, foot, z), Quat::from_rotation_y(turn), size, hex(style.stone), hex(style.panes[0]));
    }
}

/// 끝벽이 방의 옆벽보다 좁은 자리를 막는 판: x, z의 범위, 높이의 범위, 보는 쪽. 껍데기는 끝벽 위로만 판을 세워 그 옆 아래가 빈다.
const PATCHES: [(f32, [f32; 2], [f32; 2], f32); 3] = [
    (COURT + 112.02, [-16.05, -8.0], [-27.0, 10.0], -FRAC_PI_2),
    (INVERT - 0.02, [6.0, 21.05], [-27.0, 22.8], FRAC_PI_2),
    (WAY + 430.02, [-16.05, -8.0], [-27.0, 10.0], -FRAC_PI_2),
];

/// 두건을 쓴 석상. 부딪히지 않으므로 발이 닿지 않는 모서리에만 세운다.
fn statue(out: &mut Vec<Instance>, foot: Vec3, turn: f32) {
    out.push(instance(HoodedStatue, foot, Quat::from_rotation_y(turn), Vec3::splat(1.3), hex(THEME.trim).extend(1.0), BRICK));
}

fn candle(out: &mut Vec<Instance>, foot: Vec3) {
    gothic::candelabrum(out, foot, Quat::IDENTITY, hex(gothic::style(Place::Heart).lamp));
}

/// 남쪽 담의 난간과 그 위의 보석. `z`는 담의 가운데다.
fn rail(out: &mut Vec<Instance>, [west, east]: [f32; 2], z: f32) {
    const STEP: f32 = 14.0;
    gothic::row(out, Balustrade, Vec3::new(west, 0.8, z + 0.5), Vec3::new(east, 0.8, z + 0.5), Quat::IDENTITY, VEIL);
    for i in 0..((east - west) / STEP) as u32 {
        gem(out, Vec3::new(west + STEP / 2.0 + i as f32 * STEP, 0.85, z), 1.0, VEIL, 0xb98cff);
    }
}

fn court(out: &mut Vec<Instance>) {
    rail(out, [COURT, COURT + 112.0], 8.5);
    // 위 테라스 밑에 매달린 사슬등
    for x in [33.0, 71.0] {
        relics::lamp(out, Vec3::new(COURT + x, 11.3, -1.8), Quat::IDENTITY, 1.2);
    }
    statue(out, Vec3::new(COURT + 103.0, 0.0, 6.8), PI);
    // 뜰에서 바라보는 동쪽 벽의 높은 창. 장미창의 양옆이다.
    for z in [-12.5, 13.5, 20.0, 26.5] {
        gothic::window(out, Vec3::new(COURT + 112.95, 15.0, z), Quat::from_rotation_y(-FRAC_PI_2), [2.8, 9.0], VEIL, Some(hex(gothic::style(Place::Heart).panes[0])));
    }
}

/// 종 곁의 촛대. 어두운 팔의 끝이 멀리서도 보인다.
fn hall(out: &mut Vec<Instance>) {
    // 동서의 벽은 장미창뿐이라, 벼랑 너머로 보이는 북쪽 절반에 단보다 낮은 데서 솟는 창을 낸다.
    for (x, turn) in [(-1.03, FRAC_PI_2), (125.03, -FRAC_PI_2)] {
        bank(out, HALL + x, -3.0, turn, Vec3::new(1.4, 2.0, 1.5), &[-18.0, -30.0, -42.0, -54.0]);
    }
    for [x, y, z] in [[4.0, 0.0, 3.8], [120.0, 0.0, -3.8], [59.0, 7.5, -60.8], [51.0, 0.0, 9.0], [73.0, 0.0, 9.0]] {
        candle(out, Vec3::new(HALL + x, y, z));
    }
}

/// 구멍을 내려다보는 네 석상과 그 곁의 촛대. 들어온 문의 양옆에도 하나씩 세운다.
fn ring(out: &mut Vec<Instance>) {
    for x in [28.0, 40.0] {
        candle(out, Vec3::new(RING + x, 0.0, 23.4));
    }
    for (x, z) in [(11.0, -20.3), (57.0, -20.3), (11.0, 20.3), (57.0, 20.3)] {
        statue(out, Vec3::new(RING + x, 0.0, z), (34.0 - x as f32).atan2(-z));
        candle(out, Vec3::new(RING + x, 0.0, z * 1.13));
    }
}

fn cog(out: &mut Vec<Instance>, at: Vec3, turn: f32, size: f32, color: u32) {
    Rig::new(out, at, Quat::from_rotation_z(turn)).turned(Cog, Vec3::ZERO, Quat::IDENTITY, Vec3::new(size, size, size.sqrt()) * 1.1, hex(color));
}

/// 거꾸로 매달린 앞마당. 나무와 바람개비와 탑이 모두 아래로 자란다.
fn invert(out: &mut Vec<Instance>) {
    let down = Quat::from_rotation_x(PI);
    // 윗길의 아랫면에서 매달린 망루들
    for i in 0..7 {
        let x = 8.0 + i as f32 * 20.75;
        if (18.0..24.0).contains(&x) {
            continue;
        }
        let long = 3.0 + random(i + 6000) * 3.0;
        let mut rig = Rig::new(out, Vec3::new(INVERT + x, 16.6, -4.4), down);
        rig.turned(Turret, Vec3::ZERO, Quat::IDENTITY, Vec3::new(1.0, long / 3.0, 1.0), hex(VEIL));
        rig.turned(Spire, Vec3::Y * long, Quat::IDENTITY, Vec3::new(1.15, 1.0, 1.15), hex(VEIL) * 2.0);
    }
    // 발코니 아랫면에 매단 등
    for x in [12.5, 20.0, 27.5, 35.0] {
        relics::lamp(out, Vec3::new(INVERT + x, 25.0, -5.2), Quat::IDENTITY, 0.8);
    }
    vault(out);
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
    rail(out, [INVERT, INVERT + 74.0], 6.5);
    rail(out, [INVERT + 88.0, INVERT + 135.0], 6.5);
}

/// 윗길을 떠받치는 덩어리의 밑을 둥근 천장으로 덮는다. 칸은 북쪽 벽의 기둥과 같은 자리에서 나뉜다.
fn vault(out: &mut Vec<Instance>) {
    const END: f32 = 136.0;
    let [first, step] = gothic::grid(168.0, 7.0);
    let mut from = 0.0;
    for n in 1.. {
        let to = (first + n as f32 * step).min(END);
        let (at, size) = (Vec3::new(INVERT + (from + to) / 2.0, 16.5, 0.0), Vec3::new((to - from) / 8.0, 4.0 / 4.5, 1.0));
        out.push(instance(HallRibs, at, Quat::IDENTITY, size, hex(VEIL).extend(1.0), BRICK));
        out.push(instance(HallWeb, at, Quat::IDENTITY, size, hex(THEME.wall.1).extend(1.0), STONE));
        if to == END {
            break;
        }
        from = to;
    }
}

/// 정원, 태엽 탑, 온실의 기억. 저마다 그 층의 소품이 유리빛으로 남았다.
fn memory(out: &mut Vec<Instance>) {
    rail(out, [MEMORY, MEMORY + 125.0], 7.5);
    for (x, root) in [(10.5, 12.4), (38.5, 35.5)] {
        statue(out, Vec3::new(MEMORY + x, 0.0, -6.2), 0.0);
        models::prop(out, RootTangle, Vec3::new(MEMORY + root, 0.0, -6.4), Quat::IDENTITY, 1.0);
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
    for x in [47.0, 66.5] {
        candle(out, Vec3::new(MEMORY + x, 0.0, 5.8));
    }
    // 두 탑의 돌띠와 불 켜진 창
    for (x, top) in [(80.0, 7.0), (94.0, 12.0)] {
        ledge(out, Vec3::new(OLD + x, top, -5.5), Quat::IDENTITY, [2.0, 2.5], 0..2);
        ledge(out, Vec3::new(OLD + x, top, -5.5), Quat::IDENTITY, [2.0, 2.5], 3..4);
        for y in [2.2, 4.4, 8.2].into_iter().filter(|y| y + 1.0 < top) {
            gothic::window(out, Vec3::new(OLD + x, y, -3.0), Quat::IDENTITY, [0.8, 1.2], VEIL, Some(hex(0xe09a48)));
        }
    }
}

/// 달리는 길. 갈림이 바뀌는 자리마다 석상 한 쌍이 길을 내려다본다. 옆에서 보는 탑의 앞은 비운다.
fn way(out: &mut Vec<Instance>) {
    rail(out, [WAY, WAY + 430.0], 8.5);
    // 문의 양옆의 키 큰 창과 돌띠가 낮은 끝벽을 위의 장미창과 한 벽으로 묶는다.
    let (x, turn) = (WAY + 429.95, Quat::from_rotation_y(-FRAC_PI_2));
    bank(out, x, 2.4, -FRAC_PI_2, Vec3::new(1.0, 0.8, 1.0), &[-4.8, 4.8]);
    gothic::band(out, Vec3::new(x, 10.6, -8.0), Vec3::new(x, 10.6, 8.0), turn, VEIL);
    for x in [107.0, 305.0, 415.0] {
        for side in [-1.0f32, 1.0] {
            statue(out, Vec3::new(WAY + x, 0.0, side * 7.4), if side < 0.0 { 0.0 } else { PI });
        }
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

/// 구슬 밑에 떠 있는 꼬마의 방. 의자는 여럿인데 앉을 사람이 없다. 고리가 놓이면 그 구멍으로 내려다보인다.
fn nest(out: &mut Vec<Instance>) {
    let foot = CORE.with_y(-2.9);
    out.push(instance(Isle, foot, Quat::IDENTITY, Vec3::new(5.4, 4.6, 5.4), hex(VEIL).extend(1.0), PLAIN));
    for (shape, x, z, turn, size) in [
        (HighChair, -2.6, 2.4, 1.2, 1.15),
        (HighChair, 2.6, 2.4, -1.2, 1.15),
        (HighChair, 0.0, -3.0, 0.2, 1.15),
        (ElementJars, 0.0, 2.8, 0.4, 0.9),
        (Relics, 3.4, -0.6, -0.3, 1.0),
        (Candelabra, -3.6, -0.8, 0.0, 1.0),
        (Reliquary, -2.0, -2.8, 0.1, 0.9),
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
        ari::princess(s, troupe, CORE + drift, Quat::from_rotation_z(lean) * Quat::from_rotation_y(PI), 1.09, time, if beaten { ari::Guest::Glad } else { ari::Guest::Asleep });
        lights(s.out, CORE, 4.7, 0.6, time);
        models::prop(s.out, Claw, CORE, Quat::IDENTITY, 7.5);
    }
    let out = &mut *s.out;
    for (at, size) in GLOBES.iter().copied().chain((!free).then_some((CORE, 7.6))) {
        out.push(instance(Ball, at, Quat::IDENTITY, Vec3::splat(size), hex(0xb9d8ff).extend(0.14), BUBBLE));
    }
}

/// 구한 뒤의 눈과 바라보는 곳. 대화 상자 위로 둘의 얼굴이 보이게 낮은 곳을 본다.
pub const ENDING_VIEW: Pose = Pose { eye: Vec3::new(STEP.x, STEP.y + 2.1, STEP.z + 7.7), target: Vec3::new(STEP.x, STEP.y + 0.4, STEP.z), lens: LENS };

/// 맑게 갠 하늘 앞의 공주와 꼬마 구름. `glad`가 아니면 둘 다 웃음을 거두고 손을 모은다.
pub fn ending(s: &mut Stage, troupe: &Troupe, time: f32, glad: bool) {
    let mut rig = Rig { material: GLOW, ..Rig::new(s.out, FREED + Vec3::Z * 7.5, Quat::IDENTITY) };
    // 폭풍을 가리는 새벽하늘. 위로 갈수록 푸르다.
    let mut low = -30.0;
    for (high, color) in [(0.0, 0xffe3c2), (3.0, 0xffd6c4), (6.0, 0xf3d3e2), (9.0, 0xcfd8f6), (13.0, 0xa9d2f7), (40.0, 0x86c1f2)] {
        rig.part(Box, [0.0, (low + high) / 2.0, -23.0], [120.0, high - low, 0.4], color);
        low = high;
    }
    for i in 0..14 {
        let x = -26.0 + ((i as f32 * 3.9 + time * 0.25) % 52.0);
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
    ari::princess(s, troupe, at, Quat::from_rotation_y(PI + 0.2), 0.545, time, if glad { ari::Guest::Glad } else { ari::Guest::Sorry });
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
pub(crate) fn whirl(out: &mut Vec<Instance>, at: Vec3, reach: f32, color: u32) {
    for (n, tilt) in [0.16f32, -0.22].into_iter().enumerate() {
        let size = reach * (2.1 - 0.35 * n as f32);
        fx::bulk(out, (Bulk::Swirl, Style::Tint(hex(color))), at, Quat::from_rotation_z(tilt), Vec3::new(size, size * 0.95, size), 1.0, (color % 251 + n as u32 * 110, 0.0));
    }
}

/// 구슬에 갇힌 원소. 바람은 띠로 감아 돌고, 흙은 덩어리로 구르고, 불은 솟고, 물은 휘돈다.
fn spirit(out: &mut Vec<Instance>, element: Element, at: Vec3, reach: f32, count: u32, turn: f32) {
    let color = forms::color(Some(element));
    if element == Element::Wind {
        return whirl(out, at, reach, color);
    }
    if element != Element::Earth {
        let spin = Quat::from_rotation_y(turn);
        // 불은 솟고 물은 휘돈다.
        let way = if element == Element::Fire { Vec3::NEG_Y } else { spin * Vec3::new(1.0, -0.35, 0.0) };
        return fx::missile(out, Style::Of(element), at + way * reach * 0.25, way, reach * 0.5, (0, 0.0));
    }
    let mut rig = Rig { material: PLAIN, ..Rig::new(out, at, Quat::IDENTITY) };
    for i in 0..count {
        let t = (i as f32 + 0.5) / count as f32;
        let grain = random(i + 8000);
        let spin = Quat::from_rotation_y(t * TAU + turn * 0.5);
        let far = 0.35 + grain * 0.45;
        let size = Vec3::splat(reach * (0.24 + random(i + 8100) * 0.26));
        rig.turned(Rock, spin * Vec3::new(far, (random(i + 8200) - 0.5) * 0.9, 0.0) * reach, spin * Quat::from_rotation_x(turn + grain * 6.0), size, hex([color, 0x8a5a2c, 0xe8bd7a][i as usize % 3]));
    }
}

/// 공주를 맴도는 네 원소의 빛. 저마다 제 원소로 타며 꼬리를 끈다.
fn lights(out: &mut Vec<Instance>, at: Vec3, reach: f32, size: f32, time: f32) {
    for (n, element) in ELEMENTS.into_iter().enumerate() {
        let turn = time * 0.7 + n as f32 * FRAC_PI_2;
        let spot = |turn: f32| at + Vec3::new(turn.cos() * reach, (turn * 2.0 + n as f32).sin() * reach * 0.22, turn.sin() * reach * 0.8);
        let (now, way) = (spot(turn), spot(turn + 0.02) - spot(turn));
        fx::sprite(out, now, size * 4.0, (hex(forms::color(Some(element))), 0.6), (0, 0.0, 0.0));
        fx::missile(out, Style::Of(element), now, way, size * 0.75, (n as u32 * 50, 0.0));
    }
}

/// 도둑이 곧 할 일을 바닥과 공중에 미리 보여 준다. 띠의 너비가 맞는 너비다.
pub fn omen(out: &mut Vec<Instance>, b: &Boss, ground: &Ground, at: Vec3, time: f32) {
    if b.hp <= 0.0 || b.dazed > 0 {
        return;
    }
    match b.act {
        act::BLINK if b.ticks < act::FLIT * b.level => {
            let t = b.ticks % act::FLIT;
            if t < act::SWAP {
                // 나타날 자리에 바람이 모인다.
                let near = t as f32 / act::SWAP as f32;
                whirl(out, b.mark, 1.8 - 0.6 * near, WIND);
                fx::floor(out, b.mark.with_y(ground.ground() + 0.06), 2.0 + near, (hex(WIND), 0.4 + 0.6 * near), (3, 0.0));
            } else if t < act::SLASH {
                // 떠난 자리에는 흩어지는 나비 떼가 남는다.
                let left = 1.0 - (t - act::SWAP) as f32 / (act::SLASH - act::SWAP) as f32;
                crate::thief::scatter(out, b.mark, 1.0 - left * 0.6, time);
                lane(out, b, ground, at + b.facing * 1.5, 40.0, SLASH_HALF, 1.0 - left);
            }
        }
        act::DIVE if b.ticks < act::LUNGE * b.level && b.ticks % act::LUNGE < act::CROUCH => {
            lane(out, b, ground, at, 12.0 + b.radius, b.radius, (b.ticks % act::LUNGE) as f32 / act::CROUCH as f32);
        }
        // 속임수에는 띠가 없다. 띠가 보이면 진짜다.
        act::RUSH if (wind_up(b) + 1..=wind_up(b) + act::WIND_UP).contains(&b.ticks) => {
            lane(out, b, ground, at, at.distance(b.mark) + b.radius, b.radius, (b.ticks - wind_up(b)) as f32 / act::WIND_UP as f32);
        }
        act::KITE => whirl(out, at - Vec3::Y * 1.2, 2.0, WIND),
        act::STORM => {
            // 타고 다니는 먹구름. 비는 그 밑에만 떨어진다.
            // 속에서 번개가 천천히 비쳤다 스러진다. 번쩍이면 멀미가 난다.
            let flash = (time * 2.1).sin().max(0.0).powi(3) * 0.8;
            fx::bulk(out, (Bulk::Cloud, Style::Tint(hex(0x6b58b0))), at - Vec3::Y * 1.55, Quat::IDENTITY, Vec3::new(4.8, 2.0, 4.8), 1.0, (0, flash));
        }
        _ => {}
    }
}

/// `from`에서 보스가 보는 쪽으로 지나갈 바닥의 띠. 무대 밖은 그리지 않는다. `near`는 지나갈 때가 가까운 정도다.
pub(crate) fn lane(out: &mut Vec<Instance>, b: &Boss, ground: &Ground, from: Vec3, long: f32, half: f32, near: f32) {
    let long = (0..(long * 2.0) as u32).map(|n| n as f32 / 2.0).take_while(|&n| ground.holds(from + b.facing * n, 0.0)).last().unwrap_or(0.0);
    fx::lane(out, from.with_y(ground.ground()), b.facing, (long, half), (hex(fx::DANGER), 0.6 + 0.35 * near), near);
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
        out.push(instance(Ring, at.with_y(0.12), Quat::IDENTITY, Vec3::new(size * 1.6, 0.8, size * 1.6), hex(0xf2b632).extend(1.0), PLAIN));
    }
}
