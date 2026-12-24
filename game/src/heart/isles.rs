//! 원소 도둑의 무대에 뜬 섬들. 저마다 제 원소의 윤곽과 빛깔을 가져 멀리서도 다음에 갈 곳이 보인다.

use glam::{Quat, Vec3};
use sim::World;
use sim::arena::Piece;
use sim::boss::Hazard;
use sim::heart::STOKE;
use sim::heart::isles::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::{GOLD, THEME};
use crate::dressing::heart::put;
use crate::fx;
use crate::models::{Rig, WHITE, hex, random};
use crate::render::{BRICK, CLIFF, CRYSTAL, ENERGY, GLOW, Instance, PLAIN, RUNNING, STONE};
use crate::shapes::Shape::*;

const GALE: u32 = 0x8ff0ff;
const EMBER: u32 = 0xff7a2e;
const BROOK: u32 = 0x4fb7ea;
const MOSS: u32 = 0x9ad67a;
const BASALT: [u32; 2] = [0x4a3f4c, 0x3d3441];

/// 뒤집힌 봉우리. 떠 있는 섬의 밑이다. `half`는 윗면의 반쪽이다.
fn root(rig: &mut Rig, half: Vec3, tall: f32, colors: [u32; 2]) {
    rig.material = CLIFF;
    rig.turned(Cone, Vec3::NEG_Y * (tall / 2.0 + 1.6), Quat::from_rotation_x(PI), Vec3::new(half.x * 1.9, tall, half.z * 1.9), hex(colors[0]));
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
    root(&mut rig, Vec3::new(half.x, 0.0, half.z), 12.0, [0xb8a4c8, 0x7d6c88]);
    edge(&mut rig, half);
    // 네 모퉁이를 밝히는 촛대. 발 디딜 자리는 비운다.
    for (x, z) in [(-4.3, -4.8), (-4.3, 4.8), (4.3, -4.8), (4.3, 4.8)] {
        let at = CENTER + SHORE[0] + Vec3::new(x, 0.0, z);
        put(out, Candelabra, at, Quat::IDENTITY, 1.0);
        put(out, GildedUrn, at - Vec3::Z * z.signum() * 1.5, Quat::IDENTITY, 0.8);
    }
}

/// 섬 끝의 금테와 모퉁이의 수정등.
fn edge(rig: &mut Rig, half: Vec3) {
    rig.material = PLAIN;
    for side in [-1.0, 1.0] {
        rig.part(Box, [side * half.x, -0.12, 0.0], [0.26, 0.3, half.z * 2.0 + 0.26], GOLD);
        rig.part(Box, [0.0, -0.12, side * half.z], [half.x * 2.0 + 0.26, 0.3, 0.26], GOLD);
    }
    rig.material = GLOW;
    for (x, z) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
        rig.part(Rock, [x * (half.x - 0.35), 0.35, z * (half.z - 0.35)], [0.4, 0.7, 0.4], GALE);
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
            wind(out, b.center + Vec3::Y * b.half.y + off, b.rot * Quat::from_rotation_z(piece.part * 0.6), b.half, n * 2 + k, piece.shakes());
        }
    }
    if let Some(piece) = shown(8) {
        fire(out, CENTER + FIRE + moved(piece, 8, time), time, piece.shakes());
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
        let color = [GALE, EMBER, BROOK, MOSS, GOLD, GOLD][n];
        // 가야 할 쪽으로 화살이 흐른다.
        let way = [Vec3::NEG_Z, Vec3::X, Vec3::Z, Vec3::NEG_Z, Vec3::X, Vec3::X][n];
        bridge(out, CENTER + mid + moved(piece, n, time), half, way, color, time, piece.shakes());
    }
    if let Some(piece) = shown(20) {
        let half = GATE[1];
        let mut rig = Rig { material: STONE, ..Rig::new(out, CENTER + GATE[0] + moved(piece, 20, time), Quat::IDENTITY) };
        rig.part(Box, [0.0, -0.6, 0.0], [half.x * 2.0, 1.2, half.z * 2.0], THEME.floor.1);
        root(&mut rig, half, 9.0, [0xb8a4c8, 0x7d6c88]);
        edge(&mut rig, half);
    }
}

/// 바람 섬의 한 조각. 섬 둘레로 돛이 늘어져 커다란 바람개비로 보인다.
fn wind(out: &mut Vec<Instance>, top: Vec3, rot: Quat, half: Vec3, n: usize, warn: bool) {
    let mut rig = Rig { material: STONE, ..Rig::new(out, top, rot) };
    let size = half * 2.0;
    rig.part(Box, [0.0, -0.45, 0.0], [size.x, 0.9, size.z], [0xc6dbe6, 0xb4cddc][n % 2]);
    rig.part(Box, [-0.6, -1.5, 0.0], [size.x * 0.9, 1.3, size.z * 0.9], 0x8fa3bd);
    rig.material = CLIFF;
    rig.turned(Rock, Vec3::new(-1.5, -4.2, 0.0), Quat::from_rotation_y(n as f32), Vec3::new(size.x * 0.9, 6.5, size.z), hex([0x8b97b8, 0x76809f][n % 2]));
    // 가운데로 감겨 드는 바람의 무늬
    rig.material = GLOW;
    for i in 0..3 {
        rig.turned(Box, Vec3::new(i as f32 * 3.2 - 3.4, 0.03, (i as f32 - 1.0) * 1.1), Quat::from_rotation_y(-0.35), Vec3::new(2.9, 0.03, 0.16), hex(GALE) * 0.8);
    }
    rig.material = PLAIN;
    rig.part(Box, [half.x - 0.1, -0.05, 0.0], [0.4, 0.3, size.z], GOLD);
    if n.is_multiple_of(2) {
        // 밑으로 기운 돛이라 디딜 곳으로 보이지 않는다.
        let sail = Quat::from_rotation_z(-0.95) * Quat::from_rotation_x(0.35);
        rig.turned(Box, Vec3::new(half.x + 2.2, -2.8, 0.0), sail, Vec3::new(7.0, 0.12, 4.2), hex([0xf4fbff, 0xff8fae][n / 2 % 2]));
        rig.material = PLAIN;
        rig.turned(Cylinder, Vec3::new(half.x + 2.2, -2.7, 2.0), sail * Quat::from_rotation_z(FRAC_PI_2), Vec3::new(0.22, 7.4, 0.22), hex(0x8a5a34));
    }
    if warn {
        cracks(&mut rig, half, n);
    }
}

/// 무너질 땅의 붉은 금.
fn cracks(rig: &mut Rig, half: Vec3, n: usize) {
    rig.material = GLOW;
    for i in 0..5 {
        let at = Vec3::new((i as f32 - 2.0) * half.x * 0.4, 0.06, ((i * 5 + n) % 4) as f32 * half.z * 0.3 - half.z * 0.45);
        rig.turned(Box, at, Quat::from_rotation_y(i as f32 * 1.3 + n as f32), Vec3::new(2.6, 0.04, 0.18), hex(fx::DANGER));
    }
}

/// 용암이 비치는 현무암 바닥과 낮은 담, 네 모퉁이의 화로.
fn fire(out: &mut Vec<Instance>, at: Vec3, time: f32, warn: bool) {
    let far = FIRE_HALF;
    let mut rig = Rig { material: STONE, ..Rig::new(out, at, Quat::IDENTITY) };
    // 칸과 칸 사이로 밑의 불이 비친다.
    rig.material = GLOW;
    rig.part(Box, [0.0, -0.35, 0.0], [far * 2.0, 0.5, far * 2.0], 0xe0521f);
    rig.material = STONE;
    let count = (far / TILE) as i32;
    for (x, z) in (0..count).flat_map(|x| (0..count).map(move |z| (x, z))) {
        let spot = [(x * 2 + 1 - count) as f32 * TILE, -0.2, (z * 2 + 1 - count) as f32 * TILE];
        rig.part(Box, spot, [TILE * 2.0 - 0.22, 0.4, TILE * 2.0 - 0.22], BASALT[((x + z) % 2) as usize]);
    }
    rig.part(Box, [0.0, -1.3, 0.0], [far * 2.0, 1.4, far * 2.0], 0x352c38);
    root(&mut rig, Vec3::new(far, 0.0, far), 20.0, [0x40343f, 0x2e2530]);
    // 담. 다리가 닿는 두 곳은 비어 있다.
    for i in 0..28 {
        let along = i as f32 + 0.5 - far;
        let tall = |n: usize| 0.85 + (n * 7 % 5) as f32 * 0.12;
        let mut stone = |x: f32, z: f32, n: usize| {
            rig.material = STONE;
            rig.part(Box, [x, tall(n) / 2.0, z], [0.95, tall(n), 0.95], BASALT[n % 2]);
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
        rig.material = BRICK;
        rig.turned(Cylinder, foot + Vec3::Y * 0.4, Quat::IDENTITY, Vec3::new(2.4, 5.0, 2.4), hex(0x5a3a40));
        rig.material = PLAIN;
        rig.turned(Cylinder, foot + Vec3::Y * 3.0, Quat::IDENTITY, Vec3::new(3.0, 0.5, 3.0), hex(0xc08c34));
        blaze(&mut rig, foot + Vec3::Y * 3.2, 1.0, 2.6, n as u32, time);
    }
    if warn {
        for n in 0..4 {
            let mut rig = Rig::new(rig.out, at + Quat::from_rotation_y(n as f32 * FRAC_PI_2) * Vec3::new(7.0, 0.0, 7.0), Quat::IDENTITY);
            cracks(&mut rig, Vec3::splat(6.0), n);
        }
    }
}

/// 일렁이는 불꽃 한 무더기.
fn blaze(rig: &mut Rig, at: Vec3, wide: f32, tall: f32, seed: u32, time: f32) {
    rig.material = ENERGY;
    for i in 0..4 {
        let r = random(seed * 13 + i + 700);
        let lick = 0.7 + 0.3 * (time * (7.0 + r * 4.0) + r * TAU).sin();
        let foot = Quat::from_rotation_y(i as f32 * 1.7 + r) * Vec3::X * wide * 0.35 * (i.min(1)) as f32;
        let size = Vec3::new(wide * 0.8, tall * lick * (1.0 - i as f32 * 0.14), wide * 0.8);
        rig.turned(Cone, at + foot + Vec3::Y * size.y / 2.0, Quat::from_rotation_z((time * 5.0 + r * 9.0).sin() * 0.12), size, hex([0xffd66b, EMBER, 0xff4d2e, EMBER][i as usize]));
    }
}

/// 달아오르다가 타는 바닥 한 칸. 테두리까지가 다치는 자리다.
pub fn flame(out: &mut Vec<Instance>, h: &Hazard, time: f32) {
    let wide = h.size * 2.0;
    let mut rig = Rig { material: GLOW, ..Rig::new(out, h.pos, Quat::IDENTITY) };
    if h.ticks < h.wait {
        let near = h.ticks as f32 / STOKE as f32;
        let beat = 0.75 + 0.25 * (h.ticks as f32 * (0.1 + near * 0.25)).sin();
        rig.turned(Box, Vec3::Y * 0.04, Quat::IDENTITY, Vec3::new(wide * near, 0.04, wide * near), hex(EMBER) * beat * 0.75);
        for side in [-1.0, 1.0] {
            rig.part(Box, [side * (h.size - 0.08), 0.07, 0.0], [0.16, 0.06, wide], fx::DANGER);
            rig.part(Box, [0.0, 0.07, side * (h.size - 0.08)], [wide, 0.06, 0.16], fx::DANGER);
        }
        return;
    }
    let left = (h.life.saturating_sub(h.ticks) as f32 / 18.0).min(1.0) * ((h.ticks - h.wait) as f32 / 8.0).min(1.0);
    rig.turned(Box, Vec3::Y * 0.05, Quat::IDENTITY, Vec3::new(wide, 0.05, wide), hex(0xff5a24));
    let seed = (h.pos.x * 3.0 + h.pos.z * 17.0).abs() as u32;
    let count = (h.size / 1.1) as i32;
    for (x, z) in (0..count).flat_map(|x| (0..count).map(move |z| (x, z))) {
        let spot = Vec3::new((x * 2 + 1 - count) as f32, 0.0, (z * 2 + 1 - count) as f32) * h.size / count as f32;
        // 넘을 수 있는 높이만큼만 솟는다.
        blaze(&mut rig, spot, 1.3, 1.5 * left, seed + (x * 5 + z) as u32, time);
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
    rig.part(Box, [0.0, -0.8, 0.0], [half.x * 2.0, 1.4, half.z * 2.0], 0x5f86a6);
    root(&mut rig, half, 15.0, [0x5d7fa8, 0x4a668c]);
    rig.material = GLOW;
    rig.part(Box, [0.0, 0.02, 0.0], [half.x * 2.0, 0.1, half.z * 2.0 - 1.4], BROOK);
    run(&mut rig);
    // 물살. 떠미는 빠르기 그대로 흐른다.
    rig.material = GLOW;
    for i in 0..64 {
        let r = |n: u32| random(i * 5 + n + 800);
        let x = half.x - (r(0) * half.x * 2.0 + time * CURRENT * (0.9 + r(3) * 0.3)).rem_euclid(half.x * 2.0);
        rig.turned(Box, Vec3::new(x, 0.09, (r(1) * 2.0 - 1.0) * (half.z - 1.1)), Quat::IDENTITY, Vec3::new(1.2 + r(2) * 2.0, 0.02, 0.09), hex([0xd6f6ff, 0x9fe0fb][i as usize % 2]));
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
            rig.turned(Rock, Vec3::new(x, 0.1, side * (half.z - 0.25)), Quat::from_rotation_y(r * 6.0), Vec3::new(2.3, 0.7 + r * 0.5, 1.2), hex([0x9fb9d0, 0x86a2bd][i as usize % 2]));
        }
    }
    for (n, rock) in ROCKS.into_iter().enumerate() {
        // 뒤에 선 사람의 화면을 가리지 않게 낮다.
        rig.material = STONE;
        rig.turned(Rock, rock + Vec3::Y * 0.8, Quat::from_rotation_y(n as f32 * 1.9), Vec3::new(3.1, 3.4, 3.1), hex(0x9fb9d4));
        rig.material = GLOW;
        // 바위 뒤의 잔잔한 물. 여기 서면 떠밀리지 않는다.
        rig.turned(Ring, rock + Vec3::Y * 0.1, Quat::IDENTITY, Vec3::new(4.6, 0.6, 4.6), hex(0xd6f6ff));
    }
    // 동쪽 끝의 샘: 물을 쏟는 큰 항아리 셋
    for z in [-5.5, 0.0, 5.5] {
        rig.material = PLAIN;
        let foot = Vec3::new(half.x + 1.4, 1.0, z);
        rig.turned(Cylinder, foot, Quat::from_rotation_z(0.9), Vec3::new(3.0, 3.6, 3.0), hex(0xe9b64a));
        rig.turned(Ring, foot + Quat::from_rotation_z(0.9) * Vec3::Y * 1.8, Quat::from_rotation_z(0.9), Vec3::new(3.6, 3.0, 3.6), hex(0xfff0c8));
        rig.material = GLOW;
        rig.turned(Box, Vec3::new(half.x - 0.5, 0.7, z), Quat::from_rotation_z(0.75), Vec3::new(2.4, 0.3, 2.4), hex(BROOK));
        run(&mut rig);
    }
    // 서쪽 끝의 폭포
    rig.part(Box, [-half.x - 0.2, -7.0, 0.0], [0.4, 14.0, half.z * 2.0 - 1.4], BROOK);
    run(&mut rig);
    for i in 0..40 {
        let r = |n: u32| random(i * 7 + n + 1200);
        let y = -(r(0) * 15.0 + time * (9.0 + r(2) * 4.0)).rem_euclid(15.0);
        rig.turned(Box, Vec3::new(-half.x - 0.5, y, (r(1) * 2.0 - 1.0) * (half.z - 1.0)), Quat::IDENTITY, Vec3::new(0.06, 1.6 + r(3) * 2.0, 0.12), hex(WHITE) * 0.95);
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
    let glow = [GALE, EMBER, BROOK, MOSS][n];
    let mut rig = Rig { material: STONE, ..Rig::new(out, center, Quat::IDENTITY) };
    let wide = 2.0 * far * (PI / 16.0).tan();
    for k in 0..4 {
        let turn = Quat::from_rotation_y((n * 4 + k) as f32 * TAU / 16.0);
        let put = |out: f32, y: f32| turn * Vec3::X * out + Vec3::Y * y;
        rig.material = STONE;
        rig.turned(Box, put((far + near) / 2.0, -0.5), turn, Vec3::new(far - near, 1.0, wide), hex([0xb9a98c, 0xa8987c][k % 2]));
        rig.material = CLIFF;
        rig.turned(Rock, put(12.0, -3.8), turn * Quat::from_rotation_y(k as f32), Vec3::new(9.0, 7.0, 7.0), hex([0x8a7a63, 0x756753][k % 2]));
        rig.material = PLAIN;
        rig.turned(Box, put(far - 0.1, -0.05), turn, Vec3::new(0.4, 0.3, wide), hex(GOLD));
        rig.turned(Box, put(near + 0.3, -0.05), turn, Vec3::new(0.4, 0.3, near * 0.42), hex(GOLD));
        rig.material = GLOW;
        for (at, long) in [(9.0, 0.36), (15.2, 0.39)] {
            rig.turned(Box, put(at, 0.03), turn, Vec3::new(0.22, 0.03, at * long), hex(glow) * 0.85);
        }
    }
    let foot = menhirs().nth(n).unwrap_or_default();
    let turn = Quat::from_rotation_y((n as f32 + 0.5) * FRAC_PI_2);
    rig.material = STONE;
    rig.turned(Rock, foot + Vec3::Y * 1.6, turn, Vec3::new(2.5, 5.4, 2.7), hex(0xc4b394));
    rig.material = CRYSTAL;
    let bob = Vec3::Y * (5.2 + (time * 1.6 + n as f32).sin() * 0.2);
    rig.turned(Rock, foot + bob, Quat::from_rotation_y(time + n as f32), Vec3::new(0.9, 1.7, 0.9), hex(glow));
    rig.material = GLOW;
    rig.turned(Ring, foot + Vec3::Y * 0.06, Quat::IDENTITY, Vec3::new(3.9, 0.5, 3.9), hex(glow));
}

/// 판석을 이어 놓은 다리. 화살이 건너갈 쪽으로 흐른다.
fn bridge(out: &mut Vec<Instance>, mid: Vec3, half: Vec3, way: Vec3, color: u32, time: f32, warn: bool) {
    let mut rig = Rig { material: STONE, ..Rig::new(out, mid, Quat::from_rotation_arc(Vec3::X, way)) };
    let (long, wide) = if way.x.abs() > 0.5 { (half.x, half.z) } else { (half.z, half.x) };
    let count = (long / 1.1).round().max(1.0);
    for i in 0..count as u32 {
        let x = ((i as f32 + 0.5) / count * 2.0 - 1.0) * long;
        let r = random(i + 1500) - 0.5;
        rig.material = STONE;
        rig.part(Box, [x, -0.25, r * 0.3], [long * 2.0 / count - 0.1, 0.5, wide * 2.0], [0xb7a8cf, 0xa394bd][i as usize % 2]);
        rig.material = CLIFF;
        rig.turned(Rock, Vec3::new(x, -1.2, r * wide), Quat::from_rotation_y(r * 8.0), Vec3::new(2.4, 1.6 + r, wide * 1.4), hex(0x7d6c88));
    }
    rig.material = GLOW;
    for side in [-1.0, 1.0] {
        rig.part(Box, [0.0, 0.03, side * (wide - 0.15)], [long * 2.0, 0.05, 0.14], if warn { fx::DANGER } else { color });
    }
    let steps = (long / 2.0).max(1.0) as u32;
    for i in 0..steps {
        let x = (i as f32 / steps as f32 * long * 2.0 + time * 5.0).rem_euclid(long * 2.0) - long;
        for side in [-1.0, 1.0] {
            rig.turned(Box, Vec3::new(x, 0.04, side * 0.55), Quat::from_rotation_y(side * 0.75), Vec3::new(1.7, 0.04, 0.3), hex(color));
        }
    }
}
