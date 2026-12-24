//! 아리 공주의 무대에 선 것들. 꽃무늬 뜰과 첨탑, 그 둘레의 세 단과 무지개 비탈, 왕관 모양의 지붕이다.

use glam::{Quat, Vec3};
use sim::World;
use sim::throne::spire::*;
use std::f32::consts::{FRAC_PI_4, PI, TAU};

use super::{GOLD, RAINBOW, SEAT, SKY, seat};
use crate::dressing::gothic;
use crate::forms::tinted;
use crate::fx;
use crate::models::{Rig, hex, random};
use crate::render::{BRICK, CLIFF, CRYSTAL, GLOW, Instance, PLAIN, SPRITE, STONE};
use crate::shapes::Shape::*;

const MARBLE: [u32; 2] = [0xf3e6ee, 0xe2cfe0];
const WALL: u32 = 0xecbc96;
const TRIM: u32 = 0xf6e3d0;

pub fn decor(out: &mut Vec<Instance>) {
    sky(out);
    seat(out, SEAT);
    let mut rig = Rig { material: STONE, ..Rig::new(out, CENTER, Quat::IDENTITY) };

    // 뜰. 일곱 빛깔의 테가 둘러 있고, 끝에는 낮은 금빛 꽃등이 선다.
    let wide = COURT_ROUND * 2.0;
    rig.turned(Cylinder, COURT - Vec3::Y * 0.5, Quat::IDENTITY, Vec3::new(wide, 1.0, wide), hex(MARBLE[0]));
    rig.turned(Cylinder, COURT - Vec3::Y * 1.6, Quat::IDENTITY, Vec3::new(wide * 0.94, 1.4, wide * 0.94), hex(WALL));
    rig.material = CLIFF;
    rig.turned(Cone, COURT - Vec3::Y * 13.0, Quat::from_rotation_x(PI), Vec3::new(wide * 0.9, 22.0, wide * 0.9), hex(0xc9b4e6));
    for (n, color) in RAINBOW.into_iter().enumerate() {
        band(&mut rig, COURT, 17.6 - n as f32 * 0.42, 0.42, 40, hex(color));
    }
    for (far, color) in [(13.4, 0xf0b8cf), (8.6, 0xb9a4e6), (4.2, 0xf0b8cf)] {
        band(&mut rig, COURT, far, 0.8, 32, hex(color));
    }
    rim(&mut rig, COURT, COURT_ROUND, 24);

    // 들어서는 단과 뜰을 잇는 길
    let half = PORCH[1];
    slab(&mut rig, PORCH[0], Vec3::new(half.x, 0.0, half.z));
    slab(&mut rig, Vec3::new(-20.8, 0.0, PORCH[0].z), Vec3::new(1.4, 0.0, 2.5));

    // 첨탑. 창과 버팀벽이 여덟 쪽으로 나고, 위로 갈수록 벌어져 지붕을 받친다.
    rig.material = BRICK;
    rig.part(Cylinder, [0.0, (ROOF - 24.0) / 2.0, 0.0], [SPIRE * 2.0, ROOF + 24.0, SPIRE * 2.0], WALL);
    rig.material = STONE;
    for y in [-1.0, 5.4, 11.4, 17.4] {
        rig.part(Cylinder, [0.0, y, 0.0], [SPIRE * 2.0 + 0.9, 0.6, SPIRE * 2.0 + 0.9], TRIM);
    }
    for n in 0..5 {
        let t = n as f32 / 4.0;
        let far = SPIRE + 0.4 + (CROWN - SPIRE - 0.6) * t * t;
        rig.part(Cylinder, [0.0, ROOF - 4.6 + n as f32 * 0.9, 0.0], [far * 2.0, 1.0, far * 2.0], [TRIM, WALL][n % 2]);
    }
    for n in 0..8 {
        let turn = Quat::from_rotation_y((n as f32 + 0.5) * FRAC_PI_4);
        for (y, tall) in [(-9.0, 5.0), (0.6, 3.6), (6.8, 3.6), (12.8, 3.6)] {
            let glow = hex(RAINBOW[(n + y as i32 as usize % 5) % 7]).lerp(hex(0xffe9b0), 0.5);
            gothic::window(rig.out, CENTER + turn * Vec3::Z * (SPIRE - 0.05) + Vec3::Y * y, turn, [1.8, tall], TRIM, Some(glow));
        }
        let side = Quat::from_rotation_y(n as f32 * FRAC_PI_4);
        gothic::pillar(rig.out, CENTER + side * Vec3::Z * (SPIRE - 0.1) - Vec3::Y * 16.0, side, 20.8, true, TRIM);
    }

    // 세 단. 저마다 다른 빛깔의 융단이 깔린다.
    for (n, (mid, turn)) in LANDINGS.into_iter().enumerate() {
        let spin = Quat::from_rotation_y(turn);
        let reach = (spin * Vec3::new(LANDING.x, 0.0, LANDING.y)).abs();
        slab(&mut rig, mid, reach);
        rig.material = PLAIN;
        for (k, color) in RAINBOW.into_iter().skip(n * 2).take(3).enumerate() {
            let at = mid + spin * Vec3::Z * (k as f32 - 1.0) * 0.9 + Vec3::Y * 0.02;
            rig.turned(Box, at, spin, Vec3::new(LANDING.x * 1.8, 0.05, 0.9), hex(color).lerp(Vec3::ONE, 0.25));
        }
        // 첨탑에서 뻗어 단을 받치는 까치발
        let out_way = (mid * Vec3::new(1.0, 0.0, 1.0)).normalize();
        let along = Vec3::Y.cross(out_way);
        rig.material = STONE;
        for side in [-8.0, -2.7, 2.7, 8.0] {
            let foot = mid - out_way * 4.0 + along * side - Vec3::Y * 2.6;
            rig.turned(Cone, foot, Quat::from_rotation_arc(Vec3::Y, (Vec3::NEG_Y * 1.2 + out_way * -0.8).normalize()), Vec3::new(1.6, 5.0, 1.6), hex(TRIM));
        }
    }

    // 지붕과 왕관의 뾰족한 끝
    let roof = Vec3::Y * ROOF;
    rig.material = STONE;
    rig.turned(Cylinder, roof - Vec3::Y * 0.4, Quat::IDENTITY, Vec3::new(CROWN * 2.0, 0.8, CROWN * 2.0), hex(MARBLE[1]));
    rig.turned(Cylinder, roof - Vec3::Y * 0.19, Quat::IDENTITY, Vec3::new(CROWN * 1.5, 0.4, CROWN * 1.5), hex(MARBLE[0]));
    band(&mut rig, roof, CROWN * 0.76, 0.3, 32, hex(GOLD));
    band(&mut rig, roof, CROWN - 0.3, 0.7, 40, hex(GOLD));
    for (far, color) in [(9.0, 0xb9a4e6), (5.0, 0xf0b8cf)] {
        band(&mut rig, roof, far, 0.8, 32, hex(color));
    }
    for (n, at) in points().enumerate() {
        let turn = Quat::from_rotation_y((n as f32 + 0.5) * FRAC_PI_4);
        rig.material = PLAIN;
        rig.turned(Cylinder, at + Vec3::Y * 1.5, turn, Vec3::new(2.0, 3.0, 2.0), hex(GOLD));
        rig.turned(Cone, at + Vec3::Y * 4.7, turn, Vec3::new(2.0, 3.6, 2.0), hex(0xffd45e));
        rig.turned(Ring, at + Vec3::Y * 3.0, turn, Vec3::new(2.7, 2.6, 2.7), hex(0xd8952a));
        rig.material = CRYSTAL;
        rig.turned(Rock, at + Vec3::Y * 1.7 + turn * Vec3::X * 0.95, turn, Vec3::new(0.7, 1.3, 1.0), hex(RAINBOW[n % 7]));
        rig.turned(Rock, at + Vec3::Y * 6.9, turn, Vec3::new(0.9, 1.4, 0.9), hex(RAINBOW[n % 7]));
    }
}

/// 바닥에 두른 얇은 테. `far`는 바깥 반지름이다.
fn band(rig: &mut Rig, mid: Vec3, far: f32, wide: f32, count: u32, color: Vec3) {
    rig.material = PLAIN;
    for i in 0..count {
        let turn = Quat::from_rotation_y(i as f32 * TAU / count as f32);
        rig.turned(Box, mid + turn * Vec3::X * (far - wide / 2.0) + Vec3::Y * 0.02, turn, Vec3::new(wide, 0.05, far * TAU / count as f32 * 1.02), color);
    }
}

/// 둥근 땅의 끝을 알리는 꽃등.
fn rim(rig: &mut Rig, mid: Vec3, far: f32, count: u32) {
    for i in 0..count {
        let turn = Quat::from_rotation_y((i as f32 + 0.5) * TAU / count as f32);
        let foot = mid + turn * Vec3::X * (far - 0.2);
        rig.material = PLAIN;
        rig.turned(Cylinder, foot + Vec3::Y * 0.25, turn, Vec3::new(0.6, 0.6, 0.6), hex(GOLD));
        rig.material = GLOW;
        rig.turned(Rock, foot + Vec3::Y * 0.8, turn, Vec3::new(0.4, 0.7, 0.4), hex(RAINBOW[i as usize % 7]));
    }
}

/// 금테를 두른 네모난 단. `half`는 윗면의 반쪽이다.
fn slab(rig: &mut Rig, mid: Vec3, half: Vec3) {
    rig.material = STONE;
    rig.turned(Box, mid - Vec3::Y * 0.45, Quat::IDENTITY, Vec3::new(half.x * 2.0, 0.9, half.z * 2.0), hex(MARBLE[0]));
    rig.turned(Box, mid - Vec3::Y * 1.2, Quat::IDENTITY, Vec3::new(half.x * 1.86, 0.7, half.z * 1.86), hex(TRIM));
    rig.material = PLAIN;
    for side in [-1.0, 1.0] {
        rig.turned(Box, mid + Vec3::new(side * half.x, -0.1, 0.0), Quat::IDENTITY, Vec3::new(0.3, 0.34, half.z * 2.0 + 0.3), hex(GOLD));
        rig.turned(Box, mid + Vec3::new(0.0, -0.1, side * half.z), Quat::IDENTITY, Vec3::new(half.x * 2.0 + 0.3, 0.34, 0.3), hex(GOLD));
    }
}

/// 첨탑을 둘러싼 하늘. 뜰에서는 노을 속이고 지붕에서는 별 밑이다.
fn sky(out: &mut Vec<Instance>) {
    let middle = CENTER + Vec3::Z * 14.0;
    let mut rig = Rig { material: GLOW, ..Rig::new(out, middle, Quat::IDENTITY) };
    let wide = 250.0 / 0.68;
    for pair in SKY.windows(2) {
        let ((low, from), (high, to)) = (pair[0], pair[1]);
        for n in 0..8 {
            // 높이 오르는 무대라 노을의 띠를 위로 늘인다.
            let at = |n: f32| (low + (high - low) * n / 8.0) * 1.9;
            let (a, b) = (at(n as f32), at(n as f32 + 1.0));
            rig.turned(Ring, Vec3::Y * (a + b) / 2.0, Quat::IDENTITY, Vec3::new(wide, (b - a) * 6.0 / 0.09, wide), hex(from).lerp(hex(to), (n as f32 + 0.5) / 8.0));
        }
    }
    rig.part(Box, [0.0, -60.0, 0.0], [250.0, 0.4, 250.0], SKY[0].1);
    let r = |i: u32, n: u32| random(i * 7 + n + 31_000);
    let around = |i: u32, far: f32| Quat::from_rotation_y(r(i, 0) * TAU) * Vec3::X * far;
    for i in 0..170 {
        fx::sprite(out, middle + around(i, 112.0) + Vec3::Y * (34.0 + r(i, 1) * 70.0), 0.7 + r(i, 2) * 1.4, (hex(0xfff4d8), 0.9), (1, 0.0, 0.0));
    }
    // 발밑의 구름바다와, 오르며 지나치는 구름
    for i in 200..430 {
        let near = r(i, 3);
        let low = i < 370;
        let at = middle + around(i, if low { 24.0 + near * 80.0 } else { 52.0 + near * 40.0 }) + Vec3::Y * if low { -7.0 - r(i, 5) * 6.0 } else { 6.0 + r(i, 5) * 20.0 };
        let size = if low { 14.0 + r(i, 6) * 14.0 } else { 9.0 + r(i, 6) * 8.0 };
        let color = hex([0xf3c3d4, 0xc79bd0, 0x9f7fc8][(r(i, 4) * 2.99) as usize]);
        fx::light(out, Box, at, Quat::IDENTITY, Vec3::new(size, size * 0.42, 1.0), (color, 0.8), (SPRITE, tinted(11, i % 24, 0.0)));
    }
    // 멀리서 첨탑을 감싸는 큰 무지개
    super::rainbow(out, CENTER + Vec3::new(0.0, -8.0, -62.0), 48.0, 1.5);
}

/// 틱마다 움직이는 것: 무지개 비탈과 그 사이의 자리, 지붕 둘레로 펼쳐지는 무지개.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32) {
    let Some(floor) = world.level.floor.as_ref() else { return };
    let room = floor.room(CENTER);
    if !world.players.iter().flatten().any(|p| floor.room(p.pos) == room) {
        return;
    }
    let shake = |n: usize| Vec3::new((time * 71.0 + n as f32).sin(), (time * 93.0).sin(), (time * 83.0).cos()) * 0.07;
    let boxes = |from: usize, to: usize| {
        let pieces = floor.stage.pieces.iter().enumerate().skip(from).take(to - from).filter(|(_, p)| p.part < 1.0);
        pieces.flat_map(|(n, p)| p.boxes(&world.level).map(move |b| (n, b, if p.shakes() { shake(n) } else { Vec3::ZERO })))
    };
    let mut rig = Rig::new(out, Vec3::ZERO, Quat::IDENTITY);
    for (n, b, off) in boxes(0, 8) {
        // 일곱 빛깔이 지붕에서 바깥으로 차례로 펼쳐진다.
        let wide = b.half.x * 2.0 / 7.0;
        for (k, color) in RAINBOW.into_iter().rev().enumerate() {
            let at = b.center + off + b.rot * Vec3::new((k as f32 - 3.0) * wide, b.half.y - 0.12, 0.0);
            rig.material = GLOW;
            // 바깥으로 갈수록 넓은 조각이라 안쪽은 겹치지 않게 줄인다.
            let long = b.half.z * 2.0 * (CROWN - 0.6 + (k as f32 + 1.0) * wide) / BOW;
            let shine = 0.80 + 0.08 * (time * 1.5 - k as f32 * 0.5 + n as f32 * 0.4).sin();
            rig.turned(Box, at, b.rot, Vec3::new(wide, 0.24, long), hex(color) * shine);
        }
        rig.material = PLAIN;
        rig.turned(Box, b.center + off + b.rot * Vec3::new(b.half.x, b.half.y - 0.1, 0.0), b.rot, Vec3::new(0.3, 0.4, b.half.z * 2.0), hex(GOLD));
    }
    for (n, b, off) in boxes(8, 13) {
        let wide = b.half.x * 2.0 / 7.0;
        rig.material = GLOW;
        for (k, color) in RAINBOW.into_iter().enumerate() {
            let at = b.center + off + b.rot * Vec3::new((k as f32 - 3.0) * wide, b.half.y - 0.15, 0.0);
            rig.turned(Box, at, b.rot, Vec3::new(wide, 0.3, b.half.z * 2.0), hex(color) * 0.88);
        }
        // 위로 흐르는 빛이 오를 쪽을 알린다. 비탈의 위는 언제나 -z다.
        for i in 0..6 {
            let z = b.half.z - (i as f32 / 6.0 * b.half.z * 2.0 + time * 6.0 + n as f32).rem_euclid(b.half.z * 2.0);
            for side in [-1.0, 1.0] {
                let turn = b.rot * Quat::from_rotation_y(side * -0.8);
                rig.turned(Box, b.center + off + b.rot * Vec3::new(side * 0.6, b.half.y + 0.03, z), turn, Vec3::new(1.8, 0.04, 0.26), hex(0xfffbe8));
            }
        }
        rig.material = PLAIN;
        for side in [-1.0, 1.0] {
            rig.turned(Box, b.center + off + b.rot * Vec3::new(side * b.half.x, 0.1, 0.0), b.rot, Vec3::new(0.24, 1.3, b.half.z * 2.0), hex(GOLD));
        }
    }
    for (_, b, off) in boxes(13, 17) {
        slab(&mut rig, b.center + off + Vec3::Y * b.half.y, b.half);
    }
    // 뜰의 등에서 피어오르는 꽃잎
    for i in 0..24 {
        let rise = (time * 0.05 + random(i + 32_000)).fract();
        let turn = Quat::from_rotation_y(random(i + 32_100) * TAU + time * 0.2);
        let at = CENTER + turn * Vec3::X * (15.0 + random(i + 32_200) * 14.0) + Vec3::Y * rise * (ROOF + 10.0);
        rig.material = GLOW;
        rig.turned(Petal, at, turn * Quat::from_rotation_x(time + i as f32), Vec3::splat(0.45), hex(RAINBOW[i as usize % 7]));
    }
}
