//! 원소 도둑의 무대에 뜬 섬들. 저마다 제 원소의 윤곽과 빛깔을 가져 멀리서도 다음에 갈 곳이 보인다.

use glam::{Mat3, Quat, Vec3};
use sim::World;
use sim::arena::Piece;
use sim::boss::Hazard;
use sim::castle::Place;
use sim::heart::STOKE;
use sim::heart::isles::*;
use sim::rpg::Element;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::THEME;
use crate::dressing::gothic;
use crate::dressing::heart::put;
use crate::{devices, forms::tinted, fx};
use crate::models::{Rig, WHITE, hex, instance, random};
use crate::render::{BRICK, CLIFF, GLOW, Instance, PLAIN, RUNE, RUNNING, STONE};
use crate::shapes::Shape::*;

const GALE: u32 = 0x4aa8b0;
const EMBER: u32 = 0xd8561c;
const BROOK: u32 = 0x2f6690;
const MOSS: u32 = 0x6f9a48;
/// 섬과 고리의 네 쪽이 지닌 원소의 차례.
const ELEMENTS: [(Element, u32); 4] = [(Element::Wind, GALE), (Element::Fire, EMBER), (Element::Water, BROOK), (Element::Earth, MOSS)];

/// 뒤집힌 봉우리. 떠 있는 섬의 밑이다. `half`는 윗면의 반쪽이다.
fn root(rig: &mut Rig, half: Vec3, tall: f32, colors: [u32; 2]) {
    rig.material = CLIFF;
    crate::outside::belly(rig.out, rig.at - Vec3::Y * 1.6, Vec3::new(half.x * 1.9, tall * 1.05, half.z * 1.9));
    for n in 0..9 {
        let turn = Quat::from_rotation_y(n as f32 * TAU / 9.0);
        // 윗면을 뚫고 나오지 않게 제 키의 반보다 깊이 단다.
        let tall = 6.0 + (n * 7 % 5) as f32;
        let at = turn * Vec3::X * 0.68 * half - Vec3::Y * (tall / 2.0 + 1.6);
        rig.turned(Rock, at, turn, Vec3::new(half.x * 0.7, tall, half.z * 0.7), hex(colors[n % 2]));
    }
}

/// 움직이지 않는 것: 들어서는 섬.
pub fn decor(out: &mut Vec<Instance>) {
    let half = SHORE[1];
    let mut rig = Rig { material: STONE, ..Rig::new(out, CENTER + SHORE[0], Quat::IDENTITY) };
    rig.part(Box, [0.0, -0.6, 0.0], [half.x * 2.0, 1.2, half.z * 2.0], THEME.floor.1);
    rig.part(Box, [0.0, -1.5, 0.0], [half.x * 1.9, 0.8, half.z * 1.9], THEME.wall.1);
    root(&mut rig, Vec3::new(half.x, 0.0, half.z), 12.0, [0x8a849c, 0x6a6478]);
    edge(out, CENTER + SHORE[0], half);
    rotunda(out);
    // 네 모퉁이를 밝히는 촛대. 발 디딜 자리는 비운다.
    for (x, z) in [(-4.3, -4.8), (-4.3, 4.8), (4.3, -4.8), (4.3, 4.8)] {
        let at = CENTER + SHORE[0] + Vec3::new(x, 0.0, z);
        put(out, Candelabra, at, Quat::IDENTITY, 1.0);
        put(out, GildedUrn, at - Vec3::Z * z.signum() * 1.5, Quat::IDENTITY, 0.8);
    }
}

/// 무대를 두른 벽(`hall::heart`)의 모퉁이마다 선 기둥과 촛대, 어둠 속에서 솟은 부러진 기둥들.
fn rotunda(out: &mut Vec<Instance>) {
    let style = gothic::style(Place::Heart);
    let far = 66.0 / (PI / 16.0).cos();
    for n in 0..16 {
        let turn = Quat::from_rotation_y((n as f32 + 0.5) * TAU / 16.0);
        let mut rig = Rig { material: BRICK, ..Rig::new(out, CENTER - turn * Vec3::Z * far, turn) };
        for k in 0..5 {
            rig.part(HallShaft, [0.0, -33.0 + k as f32 * 9.0, 0.0], [3.0, 3.0, 2.6], style.stone);
        }
        rig.part(HallCapital, [0.0, 12.0, 0.0], [3.0, 2.4, 2.6], style.stone);
        // 싸움의 배경에 드는 높이다. 무대에서 멀어 붉은 예고를 물들이지 않는다.
        rig.part(HallCorbel, [0.0, 2.0, 1.0], [2.0, 2.0, 3.0], style.stone);
        gothic::flames(rig.out, CandelabrumFlames, rig.at + turn * Vec3::new(0.0, 2.0, 1.9), turn, Vec3::splat(2.4), hex(style.lamp));
        rig.material = PLAIN;
        rig.part(IronCandelabrum, [0.0, 2.0, 1.9], [2.4; 3], WHITE);
    }
    // 디딜 곳으로 보이지 않게 떨어지면 건져 올리는 높이보다 한참 밑에서 끝난다.
    for n in 0..10 {
        let r = |k: u32| random(n * 5 + k + 2100);
        let spot = Quat::from_rotation_y(n as f32 * 2.4) * Vec3::X * (14.0 + 4.4 * n as f32);
        let size = Vec3::new(6.4, 5.0, 6.4) * (0.8 + r(0) * 0.4);
        out.push(instance(CrackedPillar, CENTER + spot - Vec3::Y * (25.0 + r(1) * 5.0), Quat::from_rotation_y(r(2) * TAU) * Quat::from_rotation_x(r(3) * 0.2 - 0.1), size, (hex(style.stone) * 0.5).extend(1.0), PLAIN));
    }
}

/// 섬 끝의 돌띠와 모퉁이의 수정등.
fn edge(out: &mut Vec<Instance>, top: Vec3, half: Vec3) {
    super::ledge(out, top, Quat::IDENTITY, [half.x, half.z], 0..4);
    for (x, z) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
        super::gem(out, top + Vec3::new(x * (half.x - 0.35), 0.0, z * (half.z - 0.35)), 0.8, super::VEIL, GALE);
    }
}

/// 조각이 지금 옮겨 간 만큼. 떨어지기 전에는 떤다.
fn moved(piece: &Piece, n: usize, time: f32) -> Vec3 {
    let shake = if piece.shakes() { Vec3::new((time * 71.0 + n as f32).sin(), (time * 93.0).sin(), (time * 83.0).cos()) * 0.07 } else { Vec3::ZERO };
    piece.place().1 + shake
}

pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32) {
    let Some(floor) = world.level.floor.as_ref() else { return };
    let room = floor.room(CENTER);
    if !world.players.iter().flatten().any(|p| floor.room(p.pos) == room) {
        return;
    }
    let pieces = &floor.stage.pieces;
    let shown = |n: usize| Some(&pieces[n]).filter(|p| p.part < 1.0);
    for n in 0..8 {
        let Some(piece) = shown(n) else { continue };
        for (k, b) in piece.boxes(&world.level).enumerate() {
            let off = moved(piece, n, time) * Vec3::new(1.0, 0.0, 1.0);
            wind(out, b.center + Vec3::Y * b.half.y + off, b.rot * Quat::from_rotation_z(piece.part * 0.6), b.half, n * 2 + k, piece.shakes(), time);
        }
    }
    if let Some(piece) = shown(8) {
        fire(out, CENTER + FIRE + moved(piece, 8, time), piece.shakes(), time);
    }
    if let Some(piece) = shown(9) {
        water(out, CENTER + WATER + moved(piece, 9, time), time);
    }
    for n in 10..14 {
        if let Some(piece) = shown(n) {
            quarter(out, CENTER + moved(piece, n, time), n - 10, time);
        }
    }
    for (n, ([west, east], [north, south], _)) in BRIDGES.into_iter().enumerate() {
        let Some(piece) = shown(14 + n) else { continue };
        let (half, mid) = (Vec3::new((east - west) / 2.0, 0.0, (south - north) / 2.0), Vec3::new((east + west) / 2.0, 0.0, (north + south) / 2.0));
        // 가야 할 쪽으로 다음 섬의 원소가 흐른다. 이긴 뒤의 다리는 금빛이다.
        let element = ELEMENTS.get(n).copied();
        let way = [Vec3::NEG_Z, Vec3::X, Vec3::Z, Vec3::NEG_Z, Vec3::X, Vec3::X][n];
        bridge(out, CENTER + mid + moved(piece, n, time), half, way, element, time, piece.shakes());
    }
    if let Some(piece) = shown(20) {
        let half = GATE[1];
        let mut rig = Rig { material: STONE, ..Rig::new(out, CENTER + GATE[0] + moved(piece, 20, time), Quat::IDENTITY) };
        rig.part(Box, [0.0, -0.6, 0.0], [half.x * 2.0, 1.2, half.z * 2.0], THEME.floor.1);
        root(&mut rig, half, 9.0, [0x8a849c, 0x6a6478]);
        let at = rig.at;
        edge(out, at, half);
    }
}

/// 둥근 섬의 바깥 끝을 두르는 돌띠. 조각과 함께 기울고 떨어진다. `half`는 바깥 변의 반쪽이다.
fn brim(rig: &mut Rig, edge: Vec3, turn: Quat, half: f32) {
    let at = |side: f32| rig.at + rig.rot * (edge + turn * Vec3::new(0.06, -0.06, side * half));
    let (from, to) = (at(1.0), at(-1.0));
    gothic::row(rig.out, Cornice, from, to, rig.rot * turn * Quat::from_rotation_y(FRAC_PI_2), super::VEIL);
}

/// 바람 섬의 한 조각. 섬 둘레로 돛이 늘어져 커다란 바람개비로 보인다.
fn wind(out: &mut Vec<Instance>, top: Vec3, rot: Quat, half: Vec3, n: usize, warn: bool, time: f32) {
    let mut rig = Rig::new(out, top, rot);
    let size = half * 2.0;
    rig.turned(WindFlag, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, Vec3::new(1.15, 1.22, 1.35) * [1.0, 0.9][n % 2]);
    rig.material = STONE;
    rig.part(Box, [-0.6, -1.5, 0.0], [size.x * 0.9, 1.3, size.z * 0.9], 0x8fa3bd);
    rig.material = CLIFF;
    rig.turned(Rock, Vec3::new(-1.5, -4.2, 0.0), Quat::from_rotation_y(n as f32), Vec3::new(size.x * 0.9, 6.5, size.z), hex([0x8b97b8, 0x76809f][n % 2]));
    // 이웃한 조각의 홈과 이어져 섬 전체가 바람개비가 된다. 홈의 빛이 숨 쉬며 돈다.
    let breath = 0.5 + 0.34 * (time * 2.0 - n as f32 * PI / 4.0).sin();
    devices::inlay(&mut rig, WindVein, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, hex(GALE), breath);
    brim(&mut rig, Vec3::X * half.x, Quat::IDENTITY, 2.98);
    if n.is_multiple_of(2) {
        // 밑으로 기운 돛이라 디딜 곳으로 보이지 않는다.
        let sail = Quat::from_rotation_z(-0.95) * Quat::from_rotation_x(0.35);
        rig.turned(Cylinder, Vec3::new(half.x + 2.2, -2.7, 2.0), sail * Quat::from_rotation_z(FRAC_PI_2), Vec3::new(0.22, 7.4, 0.22), hex(0x3c342e));
        // 찢긴 문장 깃발을 돛으로 폈다.
        let hang = rot * sail * Quat::from_mat3(&Mat3::from_cols(Vec3::Z, Vec3::NEG_X, Vec3::NEG_Y));
        gothic::banner(rig.out, top + rot * (Vec3::new(half.x + 2.2, -2.8, 0.0) - sail * Vec3::X * 3.5), hang, 7.0, hex(0x5b4a86));
    }
    if warn {
        fx::doom(rig.out, top, rot, half, (top - CENTER - WIND).with_y(0.0).length());
    }
}

/// 용암이 비치는 현무암 바닥과 낮은 담, 네 모퉁이의 화로.
fn fire(out: &mut Vec<Instance>, at: Vec3, warn: bool, time: f32) {
    let far = FIRE_HALF;
    let mut rig = Rig { material: STONE, ..Rig::new(out, at, Quat::IDENTITY) };
    // 칸과 칸 사이로 밑의 불이 비친다. 예고의 붉은 테와 헷갈리지 않게 식은 빛이다.
    rig.material = GLOW;
    rig.part(Box, [0.0, -0.2, 0.0], [far * 2.0 - 0.3, 0.2, far * 2.0 - 0.3], 0x7a2c0c);
    rig.material = STONE;
    let count = (far / TILE) as i32;
    for (x, z) in (0..count).flat_map(|x| (0..count).map(move |z| (x, z))) {
        // 칸마다 다른 쪽으로 돌려 갈라진 금이 되풀이되어 보이지 않는다.
        let spot = Vec3::new((x * 2 + 1 - count) as f32 * TILE, 0.0, (z * 2 + 1 - count) as f32 * TILE);
        rig.material = PLAIN;
        rig.turned(FireFlag, spot, Quat::from_rotation_y(((x * 3 + z) % 4) as f32 * FRAC_PI_2), Vec3::new(1.0, 1.0, 1.0), Vec3::splat([0.95, 0.8][((x + z) % 2) as usize]));
        devices::motes(rig.out, at + spot, 3.4, hex(EMBER), time, (x * 7 + z) as u32, 2);
    }
    rig.material = STONE;
    rig.part(Box, [0.0, -1.15, 0.0], [far * 2.0, 1.7, far * 2.0], 0x352c38);
    root(&mut rig, Vec3::new(far, 0.0, far), 20.0, [0x40343f, 0x2e2530]);
    // 담. 다리가 닿는 두 곳은 비어 있다.
    for i in 0..28 {
        let along = i as f32 + 0.5 - far;
        let tall = |n: usize| 0.85 + (n * 7 % 5) as f32 * 0.12;
        let mut stone = |x: f32, z: f32, n: usize| {
            rig.material = PLAIN;
            rig.turned(FireWall, Vec3::new(x, 0.0, z), Quat::from_rotation_y((n % 4) as f32 * FRAC_PI_2), Vec3::new(1.0, tall(n) / 1.2, 1.0), Vec3::ONE);
        };
        stone(along, -far + 0.35, i);
        stone(far - 0.35, along, i + 3);
        if !(-4.5..2.5).contains(&along) {
            stone(-far + 0.35, along, i + 5);
        }
        if !(-7.5..-0.5).contains(&along) {
            stone(along, far - 0.35, i + 7);
        }
    }
    for (n, (x, z)) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)].into_iter().enumerate() {
        let foot = Vec3::new(x * (far + 0.9), 0.0, z * (far + 0.9));
        rig.material = PLAIN;
        rig.turned(FirePylon, foot, Quat::from_rotation_y(n as f32), Vec3::ONE, Vec3::ONE);
        // 숯이 가득한 그릇 위로 여러 무더기가 함께 탄다.
        fx::embers(rig.out, at + foot + Vec3::Y * 2.95, 2.6, 1.0, true);
        for k in 0..4 {
            let spot = Quat::from_rotation_y(k as f32 * TAU / 3.0 + n as f32) * Vec3::X * if k == 3 { 0.0 } else { 0.6 };
            fx::flame(rig.out, at + foot + spot + Vec3::Y * 2.9, if k == 3 { 3.0 } else { 1.9 }, 1.0, (n * 4 + k) as u32 * 31);
        }
    }
    if warn {
        fx::doom(rig.out, at, Quat::IDENTITY, Vec3::splat(far), 0.0);
    }
}

/// 달아오르다가 타는 바닥 한 칸. 테두리까지가 다치는 자리다.
pub fn flame(out: &mut Vec<Instance>, h: &Hazard) {
    fx::slab(out, h.pos, Vec3::splat(h.size * 2.0), h.ticks as f32 / STOKE as f32);
    blaze(out, h);
}

/// 그 칸에서 솟는 불. 타기 전에는 아무것도 그리지 않는다.
pub fn blaze(out: &mut Vec<Instance>, h: &Hazard) {
    if h.ticks < h.wait {
        return;
    }
    let left = (h.life.saturating_sub(h.ticks) as f32 / 18.0).min(1.0) * ((h.ticks - h.wait) as f32 / 8.0).min(1.0);
    let seed = (h.pos.x * 3.0 + h.pos.z * 17.0).abs() as u32;
    fx::embers(out, h.pos + Vec3::Y * 0.09, h.size * 2.0, left, false);
    let count = (h.size / 0.6).ceil() as u32;
    for i in 0..count * count {
        let luck = |n: u32| random(seed + i * 7 + n + 700);
        let cell = Vec3::new((i % count) as f32 + 0.15 + 0.7 * luck(0), 0.0, (i / count) as f32 + 0.15 + 0.7 * luck(1)) / count as f32;
        let spot = h.pos + (cell * 2.0 - Vec3::new(1.0, 0.0, 1.0)) * (h.size - 0.4);
        // 넘을 수 있는 높이만큼만 솟는다.
        fx::flame(out, spot, 1.6 + 0.8 * luck(2), left * (0.7 + 0.5 * luck(3)), seed + i * 53);
        if i % 5 == 0 {
            // 불길 끝에서 식어 떠오르는 그을음
            let p = (h.ticks as f32 / 70.0 + luck(4)).fract();
            fx::sprite(out, spot + Vec3::Y * (0.9 + 1.6 * p), 1.0 + 1.2 * p, (hex(0x2c2624), (p * PI).sin() * 0.45 * left), (11, luck(5), p));
        }
    }
}

/// 방금 놓은 판에 흐르는 물의 결을 준다.
fn run(rig: &mut Rig) {
    if let Some(i) = rig.out.last_mut() {
        i.form = RUNNING;
    }
}

/// 샘에서 폭포로 흐르는 강과 그 가운데의 바위.
fn water(out: &mut Vec<Instance>, at: Vec3, time: f32) {
    let half = Vec3::new(WATER_HALF.x, 0.0, WATER_HALF.y);
    let mut rig = Rig { material: STONE, ..Rig::new(out, at, Quat::IDENTITY) };
    rig.part(Box, [0.0, -0.8, 0.0], [half.x * 2.0, 1.4, half.z * 2.0], 0x6a7c92);
    root(&mut rig, half, 15.0, [0x66748c, 0x525e76]);
    rig.material = GLOW;
    rig.part(Box, [0.0, 0.02, 0.0], [half.x * 2.0, 0.1, half.z * 2.0 - 1.4], 0x1f4c68);
    run(&mut rig);
    // 물살. 떠미는 빠르기 그대로 흐른다.
    rig.material = GLOW;
    for i in 0..64 {
        let r = |n: u32| random(i * 5 + n + 800);
        let x = half.x - (r(0) * half.x * 2.0 + time * CURRENT * (0.9 + r(3) * 0.3)).rem_euclid(half.x * 2.0);
        let spot = at + Vec3::new(x, 0.09, (r(1) * 2.0 - 1.0) * (half.z - 1.1));
        // 여울의 거품은 길게 끌리고, 마른 잎이 떠내려간다. 양 끝에서는 스러져 튀지 않는다.
        let shown = ((half.x - x.abs()) / 2.0).min(1.0);
        fx::light(rig.out, Box, spot, Quat::IDENTITY, Vec3::new(3.0 + r(2) * 3.0, 0.01, 0.45 + 0.4 * r(4)), (hex(0xbfe4f0), 0.55 * shown), (RUNE, tinted(3, i, 0.0)));
        if i % 4 == 0 {
            rig.material = PLAIN;
            rig.turned(WindLeaf, spot - at, Quat::from_rotation_y(r(3) * 6.0 + time * 0.4) * Quat::from_rotation_x(FRAC_PI_2), Vec3::splat(0.5 * shown), hex(0x7a6a40));
        }
    }
    // 강둑. 발을 헛디디지 않게 끝을 보인다.
    for i in 0..22 {
        let x = i as f32 * 2.0 + 1.0 - half.x;
        for side in [-1.0, 1.0] {
            // 다리가 닿는 자리는 비운다.
            let door = side < 0.0 && ((15.0..21.0).contains(&x) || (-12.0..-6.0).contains(&x));
            if door {
                continue;
            }
            rig.material = STONE;
            let r = random(i * 3 + side as i32 as u32 % 7 + 900);
            rig.turned(Crag, Vec3::new(x, 0.0, side * (half.z - 0.25)), Quat::from_rotation_y((r - 0.5) * 0.8 + if i % 2 == 0 { PI } else { 0.0 }), Vec3::new(2.5, 1.0 + r * 0.7, 1.4), hex([0x7c8798, 0x6c7688][i as usize % 2]));
        }
    }
    for (n, rock) in ROCKS.into_iter().enumerate() {
        // 뒤에 선 사람의 화면을 가리지 않게 낮다.
        rig.material = PLAIN;
        rig.turned(RiverRock, rock, Quat::from_rotation_y(PI + (n as f32 - 1.0) * 0.5), Vec3::ONE, Vec3::splat(1.15));
        // 물살은 바위의 동쪽에 부딪혀 거품을 물고 양옆으로 갈라진다. 서쪽의 물은 잔잔하고 환해, 여기 서면 떠밀리지 않는 것이 보인다.
        fx::floor(rig.out, at + rock + Vec3::new(-2.6, 0.1, 0.0), 5.4, (hex(0x8fd0e0), 0.55 + 0.1 * (time * 1.4).sin()), (3, 0.0));
        for k in 0..12 {
            let p = (time * 0.5 + k as f32 / 12.0).fract();
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            let spot = Quat::from_rotation_y(side * p * 2.0) * Vec3::X * (1.7 + 0.9 * p) + Vec3::Y * 0.14;
            fx::sprite(rig.out, at + rock + spot, 0.7 + 0.5 * p, (hex(0xcfe8f0), 0.75 * (p * PI).sin()), (11, random(k + n as u32 * 20), 0.0));
        }
    }
    // 동쪽 끝의 샘: 물을 쏟는 큰 항아리 셋
    for z in [-5.5, 0.0, 5.5] {
        rig.material = PLAIN;
        let foot = Vec3::new(half.x + 1.4, 1.0, z);
        let lean = Quat::from_rotation_z(1.1);
        rig.turned(GildedUrn, foot + lean * Vec3::NEG_Y * 2.0, lean * Quat::from_rotation_y(z), Vec3::splat(2.1), Vec3::splat(1.2));
        let mouth = at + foot + lean * Vec3::Y * 2.3;
        let land = at + Vec3::new(half.x - 2.6, 0.1, z);
        fx::streak(rig.out, (fx::Bulk::Beam, fx::Style::Of(Element::Water)), mouth, land, 0.55, (1.0, 0.0));
        for k in 0..2 {
            fx::splash(rig.out, land, 2.4, (k, (time * 1.3 + k as f32 * 0.5 + z).rem_euclid(1.0)));
        }
    }
    // 서쪽 끝의 폭포
    rig.material = GLOW;
    rig.part(Box, [-half.x - 0.2, -7.0, 0.0], [0.4, 14.0, half.z * 2.0 - 1.4], 0x1f4c68);
    run(&mut rig);
    for i in 0..40 {
        let r = |n: u32| random(i * 7 + n + 1200);
        let y = -(r(0) * 15.0 + time * (9.0 + r(2) * 4.0)).rem_euclid(15.0);
        fx::trail(rig.out, at + Vec3::new(-half.x - 0.5, y, (r(1) * 2.0 - 1.0) * (half.z - 1.0)), Vec3::NEG_Y, (0.3, 2.2 + r(3) * 2.0), (hex(0xcfe8f0), 0.5), i * 13);
    }
    for i in 0..10 {
        let z = (i as f32 / 9.0 * 2.0 - 1.0) * (half.z - 1.0);
        let size = 1.6 + (time * 3.0 + i as f32 * 1.7).sin() * 0.3;
        fx::sprite(rig.out, at + Vec3::new(-half.x - 0.8, -0.3, z), size, (hex(0xe8faff), 0.7), (11, random(i), 0.0));
    }
}

/// 구슬을 두른 고리의 한쪽. 넷이 저마다 바람, 불, 물, 흙의 무늬를 지녔다.
fn quarter(out: &mut Vec<Instance>, center: Vec3, n: usize, time: f32) {
    let [far, near] = RING;
    let (element, glow) = ELEMENTS[n];
    let mut rig = Rig { material: STONE, ..Rig::new(out, center, Quat::IDENTITY) };
    for k in 0..4 {
        let turn = Quat::from_rotation_y((n * 4 + k) as f32 * TAU / 16.0);
        let put = |out: f32, y: f32| turn * Vec3::X * out + Vec3::Y * y;
        rig.material = PLAIN;
        rig.turned(RingFlag, put((far + near) / 2.0, 0.0), turn, Vec3::ONE, Vec3::new(1.2, 1.15, 1.35) * [1.0, 0.9][k % 2]);
        // 다음 조각으로 빛이 돌아 흐른다.
        let heat = 0.5 + 0.34 * (time * 2.0 - (n * 4 + k) as f32 * PI / 4.0).sin();
        devices::inlay(&mut rig, RingVein, put((far + near) / 2.0, 0.0), turn, Vec3::ONE, hex(glow), heat);
        brim(&mut rig, put(far, 0.0), turn, 3.38);
        rig.material = CLIFF;
        rig.turned(Rock, put(12.0, -3.8), turn * Quat::from_rotation_y(k as f32), Vec3::new(9.0, 7.0, 7.0), hex([0x6c6480, 0x5d5670][k % 2]));
    }
    let foot = menhirs().nth(n).unwrap_or_default();
    let turn = Quat::from_rotation_y((n as f32 + 0.5) * FRAC_PI_2);
    // 몸은 부딪히는 기둥(반지름 1.1m, 높이 3.4m)만 하다. 구슬을 등지고 선다.
    rig.material = BRICK;
    rig.turned(HoodedStatue, foot, turn * Quat::from_rotation_y(FRAC_PI_2), Vec3::splat(1.3), hex(THEME.trim) * 1.8);
    rig.material = PLAIN;
    rig.turned(StoneCollar, foot, Quat::IDENTITY, Vec3::ONE, Vec3::splat(1.2));
    devices::inlay(&mut rig, CollarVein, foot, Quat::from_rotation_y(time * 0.2), Vec3::ONE, hex(glow), 0.95);
    // 되찾은 원소가 석상의 머리 위에서 산다.
    let bob = Vec3::Y * (4.9 + (time * 1.6 + n as f32).sin() * 0.2);
    super::spirit(rig.out, element, center + foot + bob, 0.75, 7, time * 1.6);
    fx::sprite(rig.out, center + foot + bob, 3.4, (hex(glow), 0.4), (0, 0.0, 0.0));
}

/// 둑길의 돌을 이어 놓은 다리. 두 가의 홈에서 빛이 건너갈 쪽으로 밀려가고, 그 위로 원소의 덩어리가 날아간다.
fn bridge(out: &mut Vec<Instance>, mid: Vec3, half: Vec3, way: Vec3, element: Option<(Element, u32)>, time: f32, warn: bool) {
    let turn = Quat::from_rotation_y((-way.z).atan2(way.x));
    let (long, wide) = if way.x.abs() > 0.5 { (half.x, half.z) } else { (half.z, half.x) };
    let count = (long / 2.4).round().max(1.0);
    for i in 0..count as u32 {
        let x = ((i as f32 + 0.5) / count * 2.0 - 1.0) * long;
        let lie = turn * Quat::from_rotation_y(if i % 2 == 0 { 0.0 } else { PI });
        super::stump::path(out, Causeway, mid + turn * Vec3::X * x, lie, Vec3::new(long * 2.0 / count / 4.83, 0.7, wide * 2.0 / 13.6));
    }
    let color = hex(element.map_or(0xe0a030, |(_, glow)| glow));
    let color = if warn { hex(fx::DANGER) } else { color };
    let mut rig = Rig::new(out, mid, turn);
    let count = long.round().max(1.0);
    for i in 0..count as u32 {
        let x = ((i as f32 + 0.5) / count * 2.0 - 1.0) * long;
        let heat = 0.5 + 0.49 * (time * 6.0 - x * 0.7).sin().max(0.0);
        for side in [-1.0, 1.0] {
            let (spot, size) = (Vec3::new(x, 0.015, side * (wide - 0.22)), Vec3::new(long / count, 1.0, 1.0));
            rig.turned(BridgeRail, spot, Quat::IDENTITY, size, Vec3::splat(1.2));
            devices::inlay(&mut rig, BridgeVein, spot, Quat::IDENTITY, size, color, heat);
        }
    }
    let steps = (long / 4.0).max(1.0) as u32;
    for i in 0..steps * 2 {
        let p = (i as f32 / (steps * 2) as f32 + time * 2.6 / long).fract();
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let spot = mid + turn * Vec3::new((p * 2.0 - 1.0) * long, 0.55 + 0.2 * (time * 3.0 + i as f32).sin(), side * (wide - 0.3));
        fx::missile(out, element.map_or(fx::Style::Tint(color), |(e, _)| fx::Style::Of(e)), spot, way, 0.17 * (p * PI).sin().sqrt(), (i * 40, 0.0));
    }
}
