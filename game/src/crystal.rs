//! 수정 온실의 장식과 보스 반짝.

use glam::{Mat4, Quat, Vec3};
use sim::boss::{Boss, Hazard, Prop, PropKind, RING_WIDTH};
use sim::castle::Place;
use sim::crystal::floor::{CURTAIN, FALLS, GLASS, MOON, RAIN, ROSE, SPANS, UNDER, YARD, at};
use sim::crystal::{BITE, MIRROR_STOP, SWELL, act, blink, settled, spots, sweep, tell};
use sim::level::Level;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::fx;
use crate::models::{glare, DARK, Rig, Theme, WHITE, hex, random};
use crate::rooms::dress;
use crate::render::{CRYSTAL, GLOW, Instance, PLAIN, STONE};
use crate::shapes::Shape::*;

pub const THEME: Theme = Theme {
    floor: (STONE, 0xb0fff0),
    wall: (STONE, 0xd2c0ff),
    hedge: (STONE, 0x4fb8ae),
    trim: 0xf3d3ff,
    cloths: [0x3fc7c0, 0xff4f9a, 0x8f6bff, 0xff8fc0, 0x4cc4e8],
    green: false,
};

const GEMS: [u32; 4] = [0x6ff0e6, 0xff8fd0, 0xa98bff, 0x7fd4ff];
const LEAF: u32 = 0x2f9e86;

/// 삐죽하게 모여 난 수정.
fn gems(rig: &mut Rig, at: Vec3, size: f32, seed: u32) {
    rig.material = CRYSTAL;
    for i in 0..4 {
        let lean = Quat::from_rotation_y(i as f32 * 1.7 + random(seed)) * Quat::from_rotation_x(if i == 0 { 0.0 } else { 0.5 });
        let tall = size * (1.5 - i as f32 * 0.22);
        let color = GEMS[(seed + i / 2) as usize % 4];
        rig.turned(Rock, at + lean * Vec3::Y * tall * 0.4, lean, Vec3::new(size * 0.5, tall, size * 0.5), hex(color));
    }
    rig.material = PLAIN;
}

/// 벽 너머로 고개를 내민 커다란 꽃. 가운데가 빛난다.
fn bloom(rig: &mut Rig, at: Vec3, size: f32, color: u32) {
    let stem = at.y + 6.0;
    rig.turned(Cylinder, at - Vec3::Y * stem / 2.0 - Vec3::Z * 0.2 * size, Quat::IDENTITY, Vec3::new(0.18 * size, stem, 0.18 * size), hex(LEAF));
    rig.turned(Bloom, at, Quat::from_rotation_x(0.25) * Quat::from_rotation_z(at.x), Vec3::splat(size), hex(color) * 1.8);
    rig.material = GLOW;
    rig.turned(Ball, at + Vec3::Z * 0.22 * size, Quat::IDENTITY, Vec3::splat(0.42 * size), hex(0xfff2a0));
    rig.material = PLAIN;
}

/// 벽에 난 아치 유리창. `at`은 벽 겉면에서 유리의 가운데다.
fn window(rig: &mut Rig, at: Vec3, [wide, tall]: [f32; 2], color: u32) {
    rig.material = GLOW;
    rig.turned(Box, at, Quat::IDENTITY, Vec3::new(wide, tall, 0.1), hex(color));
    rig.turned(Cylinder, at + Vec3::Y * tall / 2.0, Quat::from_rotation_x(FRAC_PI_2), Vec3::new(wide, 0.1, wide), hex(color));
    rig.material = PLAIN;
    rig.turned(Box, at + Vec3::new(0.0, wide * 0.25, 0.06), Quat::IDENTITY, Vec3::new(0.14, tall + wide * 0.5, 0.1), hex(WHITE));
    for y in [-0.5, 0.0, 0.5] {
        rig.turned(Box, at + Vec3::new(0.0, y * tall, 0.06), Quat::IDENTITY, Vec3::new(wide + 0.2, 0.14, 0.12), hex(WHITE));
    }
}

/// 벽을 타고 내려온 덩굴
fn vine(rig: &mut Rig, top: Vec3, long: u32, seed: u32) {
    for i in 0..long {
        let at = top + Vec3::new((i as f32 * 1.3).sin() * 0.22, -(i as f32) * 0.5, 0.0);
        let size = 0.62 - i as f32 / long as f32 * 0.35;
        let (shape, color) = if i % 3 == 2 { (Flower, 0xff9fd0) } else { (Bush, LEAF) };
        rig.turned(shape, at, Quat::from_rotation_z((seed + i) as f32), Vec3::new(size, size, 0.4), hex(color));
    }
}

const PANES: [u32; 3] = [0x9ff0f2, 0xf7b8e4, 0xc3b4ff];
const BLOOMS: [u32; 4] = [0xff7fbe, 0x9a78ff, 0x45d6cc, 0xff9f8a];
const WATER: u32 = 0x39bfc4;

pub fn decor(out: &mut Vec<Instance>, level: &Level) {
    dress(out, level, &THEME);
    let floor = level.floor.as_ref().expect("성의 층이다");
    let mut rig = Rig::new(out, Vec3::ZERO, Quat::IDENTITY);
    // 앞마당과 무대: 북쪽 벽의 유리창과 벽 너머의 유리 지붕
    for (n, [left, right], z, top) in [(0, [0.0, 68.0], -7.94, 14.0), (1, [68.0, 108.0], -7.94, 14.0), (2, [150.5, 175.5], -6.94, 10.0)] {
        let wide = (right - left) / 2.0;
        let count = (wide * 2.0 / 7.0) as u32;
        for i in 0..count {
            let x = left + wide * 2.0 * (i as f32 + 0.5) / count as f32;
            let hidden = floor.passages.iter().flat_map(|p| p.ends).any(|(e, _)| (e.x - x).abs() < 3.4 && e.y < 13.0) || floor.doors.iter().any(|d| (d.pos.x - x).abs() < 3.0);
            if !hidden {
                window(&mut rig, Vec3::new(x, top * 0.54, z), [2.4, top * 0.46], PANES[(n + i as usize) % 3]);
            }
            bloom(&mut rig, Vec3::new(x + 3.0, top + 1.6 + random(i + 90) * 2.6, z - 2.6), 3.6 + random(i + 50) * 1.6, BLOOMS[(n + i as usize) % 4]);
        }
        for i in 0..12 {
            let turn = (i as f32 + 0.5) * PI / 12.0;
            let at = Vec3::new(left + wide + turn.cos() * wide, top + turn.sin() * wide.min(16.0) * 0.8, z - 6.0);
            let lean = Quat::from_rotation_z((turn.cos() * 0.8 * (wide.min(16.0) / wide)).atan2(-turn.sin()));
            rig.turned(Box, at, lean, Vec3::new(wide * 0.27, 0.45, 0.45), hex(WHITE));
        }
    }
    for i in 0..30 {
        let at = Vec3::new(1.5 + i as f32 * 3.6, 0.95, 8.5);
        rig.material = CRYSTAL;
        rig.turned(Rock, at, Quat::from_rotation_z(random(i) - 0.5), Vec3::new(0.4, 0.75, 0.4), hex(GEMS[i as usize % 4]));
    }
    rig.material = PLAIN;
    for (n, x) in [11.0, 27.5, 64.0, 78.0, 106.0].into_iter().enumerate() {
        gems(&mut rig, at(YARD, x, 0.0, -7.2), 1.1, n as u32);
        vine(&mut rig, at(YARD, x + 1.6, 13.0, -7.8), 12, n as u32);
    }

    // 계단 폭포: 단마다 떨어지는 물과 양옆의 꽃
    for (n, (z, high, low)) in [(-58.0, 30.0, 27.0), (-46.0, 27.0, 24.0), (-28.0, 24.0, 20.0), (-8.0, 20.0, 0.0)].into_iter().enumerate() {
        rig.material = GLOW;
        for (x, wide) in [(4.0, 4.0), (14.0, 6.0), (24.0, 4.0)] {
            rig.turned(Box, at(FALLS, x, (high + low) / 2.0, z + 0.08), Quat::IDENTITY, Vec3::new(wide, high - low, 0.1), hex(WATER));
            // 물줄기가 지나온 얕은 물길
            rig.turned(Box, at(FALLS, x, high + 0.03, z - 4.0), Quat::IDENTITY, Vec3::new(wide, 0.05, 8.0), hex(0x7fe3e2));
            for i in 0..wide as u32 * 2 {
                rig.turned(Ball, at(FALLS, x - wide / 2.0 + 0.25 + i as f32 * 0.5, low + 0.15, z + 0.4), Quat::IDENTITY, Vec3::splat(0.4 + random(i + n as u32 * 9) * 0.35), hex(0xe8fbff));
            }
        }
        rig.material = PLAIN;
    }
    rig.material = GLOW;
    let lean = Quat::from_rotation_x((16.0f32 / 40.0).atan());
    for x in [9.0, 19.0] {
        rig.turned(Box, at(FALLS, x, 8.06, 40.0), lean, Vec3::new(2.6, 0.08, 43.0), hex(0x7fe3e2));
    }
    rig.turned(Cylinder, at(FALLS, 6.5, 0.03, 71.0), Quat::IDENTITY, Vec3::new(9.0, 0.05, 11.0), hex(WATER));
    for i in 0..7 {
        let turn = i as f32 * TAU / 7.0;
        rig.turned(Cylinder, at(FALLS, 6.5 + turn.cos() * 3.4, 0.09, 71.0 + turn.sin() * 4.2), Quat::IDENTITY, Vec3::new(1.4, 0.06, 1.4), hex(0x7fe8b0));
        rig.turned(Ball, at(FALLS, 6.5 + turn.cos() * 3.4, 0.25, 71.0 + turn.sin() * 4.2), Quat::IDENTITY, Vec3::new(0.5, 0.35, 0.5), hex(0xffa6d8));
    }
    rig.material = PLAIN;
    for (n, (z, y)) in [(-74.0, 30.0), (-62.0, 30.0), (-50.0, 27.0), (-37.0, 24.0), (-14.0, 20.0), (12.0, 16.0), (75.0, 0.0)].into_iter().enumerate() {
        for x in [1.2, 26.8] {
            if n < 6 || x > 20.0 {
                gems(&mut rig, at(FALLS, x, y, z), 1.3, n as u32 + x as u32);
            }
        }
    }
    for i in 0..6 {
        bloom(&mut rig, at(FALLS, 2.0 + i as f32 * 4.8, 41.0 + (i % 2) as f32 * 2.4, -81.0), 4.6, BLOOMS[i % 4]);
    }

    // 커튼 회랑: 두 층의 긴 창과 창마다 드리운 비단
    for i in 0..15 {
        let x = 5.0 + i as f32 * 10.0;
        for (y, tall) in [(5.4, 4.4), (20.0, 7.0)] {
            // 문과 거친 벽과 높은 화단은 비켜 간다.
            if (130.0..140.0).contains(&x) || y > 10.0 && (58.0..72.0).contains(&x) || (x < 12.0 && y > 10.0) {
                continue;
            }
            window(&mut rig, at(CURTAIN, x, y, -4.94), [3.4, tall], PANES[i % 3]);
            for side in [-1.0, 1.0] {
                for n in 0..3 {
                    let cloth = Vec3::new(0.55, tall + 2.4 - n as f32 * 0.5, 0.3);
                    rig.turned(Cylinder, at(CURTAIN, x + side * (2.1 + n as f32 * 0.42), y + 0.3 + n as f32 * 0.25, -4.75), Quat::IDENTITY, cloth, hex(THEME.cloths[(i + n) % 5]));
                }
            }
            rig.turned(Cylinder, at(CURTAIN, x, y + tall / 2.0 + 1.6, -4.7), Quat::from_rotation_z(FRAC_PI_2), Vec3::new(0.2, 7.4, 0.2), hex(0xe9c46a));
        }
    }

    // 네 유리 갱: 높은 창과 벽을 오르는 꽃덩굴
    for (n, y) in [6.0, 17.5, 30.0, 42.5].into_iter().enumerate() {
        for (i, x) in [5.0, 12.5, 20.0, 36.0, 43.5, 51.0].into_iter().enumerate() {
            window(&mut rig, at(GLASS, x, y, -4.94), [2.6, 5.6], PANES[(n + i) % 3]);
        }
        for x in [1.4, 54.6] {
            gems(&mut rig, at(GLASS, x, 0.0, -3.6 + n as f32 * 2.0), 1.0 + random(n as u32) * 0.8, n as u32);
            vine(&mut rig, at(GLASS, x, y + 5.0, -4.7), 16, n as u32);
        }
    }
    // 달과 해의 집: 바닥에 놓인 해와 달
    for (x, z, color) in [(7.0, 4.5, 0xffd98a), (23.0, -6.0, 0xb9c8ff), (26.5, 20.5, 0xffd98a), (52.0, 9.0, 0xb9c8ff)] {
        rig.turned(Cylinder, at(MOON, x, 0.02, z), Quat::IDENTITY, Vec3::new(4.0, 0.05, 4.0), hex(color));
        if color == 0xffd98a {
            for i in 0..8 {
                let turn = Quat::from_rotation_y(i as f32 * TAU / 8.0);
                rig.turned(Cone, at(MOON, x, 0.03, z) + turn * Vec3::Z * 2.7, turn * Quat::from_rotation_x(FRAC_PI_2), Vec3::new(0.9, 1.2, 0.05), hex(color));
            }
        } else {
            rig.turned(Cylinder, at(MOON, x + 0.9, 0.05, z - 0.4), Quat::IDENTITY, Vec3::new(3.2, 0.05, 3.2), hex(0x7a86c8));
        }
    }
    for (n, b) in level.blocks.iter().filter(|b| b.look == sim::level::Look::Prop && b.center.y == 1.5 && (SPANS[MOON][0]..SPANS[MOON][1]).contains(&b.center.x)).enumerate() {
        // 위에서 보이는 벽머리의 꽃과 수정
        let long = b.half.x.max(b.half.z);
        for i in 0..(long * 2.0 / 2.4) as u32 {
            let far = -long + 1.2 + i as f32 * 2.4;
            let at = b.center + Vec3::new(if b.half.x > b.half.z { far } else { 0.0 }, 1.6, if b.half.x > b.half.z { 0.0 } else { far });
            let (shape, color) = if (i + n as u32) % 3 == 0 { (Flower, BLOOMS[n % 4]) } else { (Bush, LEAF) };
            rig.turned(shape, at, Quat::from_rotation_x(if shape == Flower { -1.2 } else { 0.0 }), Vec3::splat(0.95), hex(color));
        }
    }

    // 바닥 밑의 바닥: 내려갈수록 창이 줄고 뿌리와 수정이 자란다.
    for (n, y) in [39.0, 33.0, 27.0, 21.0, 15.0, 9.0, 3.0].into_iter().enumerate() {
        for i in 0..8 {
            let x = 5.0 + i as f32 * 10.0;
            if n < 3 && (n > 0 || i > 0) {
                window(&mut rig, at(UNDER, x, y - 0.4, -4.94), [3.0, 2.2], PANES[(n + i) % 3]);
            } else if n >= 3 && (n < 6 || i != 7) {
                rig.turned(Cylinder, at(UNDER, x + random(i as u32 + 8) * 3.0, y, -4.7), Quat::from_rotation_z(random((i + n) as u32) - 0.5), Vec3::new(0.5, 6.4, 0.4), hex(0x6a4f78));
                gems(&mut rig, at(UNDER, x + 3.0, y - 2.9, -4.3), 0.5 + n as f32 * 0.14, (i + n) as u32);
            }
        }
    }
    rig.material = GLOW;
    rig.part(Box, at(UNDER, 43.0, 0.03, -3.0).to_array(), [46.0, 0.05, 2.6], WATER);
    rig.material = PLAIN;

    // 빗물 수로: 양옆의 물길과 벽을 타고 내리는 물, 스테인드글라스
    for i in 0..12 {
        let x = 7.0 + i as f32 * 14.0;
        for side in [-1.0f32, 1.0] {
            let turn = Quat::from_rotation_y(if side > 0.0 { PI } else { 0.0 });
            let mut wall = Rig::new(rig.out, at(RAIN, x, 6.4, side * 6.94), turn);
            window(&mut wall, Vec3::ZERO, [3.6, 5.6], PANES[i % 3]);
            wall.material = GLOW;
            wall.turned(Box, Vec3::new(5.0, -0.9, 0.06), Quat::IDENTITY, Vec3::new(1.2, 11.0, 0.12), hex(WATER));
            wall.turned(Ball, Vec3::new(5.0, -6.2, 0.3), Quat::IDENTITY, Vec3::new(1.8, 0.7, 0.8), hex(0xe8fbff));
        }
    }
    rig.material = GLOW;
    for [west, east] in [[0.0, 32.0], [35.0, 48.0], [51.0, 108.0], [111.0, 170.0]] {
        for z in [-6.4, 6.4] {
            rig.part(Box, at(RAIN, (west + east) / 2.0, 0.04, z).to_array(), [east - west, 0.06, 1.0], WATER);
        }
    }
    rig.material = PLAIN;

    // 장미 다리: 다리 양옆으로 솟은 커다란 장미와 가시덩굴
    for i in 0..16 {
        let x = 14.0 + i as f32 * 9.6;
        // 뒤에서 따라가는 앞쪽 것은 화면을 가리지 않게 작고 높다.
        let near = x < 105.0;
        let high = if x < 56.0 { 15.0 + x * 0.32 } else { 26.0 };
        let size = if near { 2.6 } else { 4.6 } + random(i as u32) * 1.6;
        bloom(&mut rig, at(ROSE, x, high + random(i as u32 + 30) * 4.0, -6.0), size, [0xff5f8f, 0xff9fc4, 0xd94f8a][i % 3]);
        // 남쪽 것은 옆에서 볼 때 길을 가리지 않게 다리보다 낮다.
        if near {
            bloom(&mut rig, at(ROSE, x + 5.0, high - 2.0 + random(i as u32 + 60) * 3.0, 10.5), size + 1.0, [0xff9fc4, 0xff5f8f][i % 2]);
        }
        if [[62.0, 98.0], [112.0, 146.0]].iter().any(|s| (s[0]..s[1]).contains(&(x + 4.0))) {
            bloom(&mut rig, at(ROSE, x + 4.0, 16.5 + random(i as u32 + 60) * 1.5, 5.4), size * 0.8, [0xff9fc4, 0xff5f8f][i % 2]);
        }
    }
    for i in 0..11 {
        window(&mut rig, at(ROSE, 9.0 + i as f32 * 14.8, 28.5, -6.94), [4.0, 6.0], PANES[i % 3]);
    }

    // 반짝의 무대: 꽃무늬 바닥과 줄지어 선 거울
    if let Some(boss) = &floor.boss {
        let home = boss.home.with_y(0.0);
        rig.material = PLAIN;
        for i in 0..8 {
            let turn = Quat::from_rotation_y(i as f32 * TAU / 8.0);
            let color = if i % 2 == 0 { 0xf6b6dc } else { 0xc9b5ff };
            rig.turned(Ball, home + turn * Vec3::X * 2.9, turn, Vec3::new(3.6, 0.05, 1.7), hex(color));
        }
        rig.turned(Cylinder, home, Quat::IDENTITY, Vec3::new(2.2, 0.06, 2.2), hex(0xfff0b8));
        for (x, size) in [(-5.4, 0.8), (0.0, 1.25), (5.4, 0.8)] {
            let at = home + Vec3::new(x, 1.0 + 2.6 * size, -6.6);
            rig.material = PLAIN;
            // 여왕이 세우는 거울과 헷갈리지 않게 벽의 거울은 어둡고 빛나지 않는다.
            rig.turned(Ball, at, Quat::IDENTITY, Vec3::new(3.3, 4.8, 0.4) * size, hex(0x8f7a4a));
            for i in 0..5 {
                let turn = Quat::from_rotation_z((i as f32 - 2.0) * 0.42);
                rig.turned(Rock, at + turn * Vec3::Y * 2.5 * size, turn, Vec3::new(0.5, 1.1, 0.4) * size, hex(0x8a5a86));
            }
            rig.turned(Ball, at + Vec3::Z * 0.1, Quat::IDENTITY, Vec3::new(2.8, 4.2, 0.4) * size, hex(0x566a86));
            rig.turned(Box, at + Vec3::new(-0.35, 0.5, 0.3) * size, Quat::from_rotation_z(-0.5), Vec3::new(0.16, 1.6, 0.06) * size, hex(0x8ea2bd));
        }
    }
}

/// 떠다니는 꽃가루와 나비.
pub fn alive(out: &mut Vec<Instance>, time: f32) {
    let mut rig = Rig { material: GLOW, ..Rig::new(out, Vec3::ZERO, Quat::IDENTITY) };
    // 방마다 앞의 화면을 채울 만큼. 끝이 -3.6인 방은 옆에서 보아 길이 좁다.
    for (room, [west, east]) in SPANS.into_iter().enumerate() {
        let (high, low, count) = match room {
            FALLS => (44.0, -40.0, 60),
            GLASS | UNDER => (44.0, -3.6, 60),
            CURTAIN => (24.0, -3.6, 80),
            ROSE => (32.0, -5.0, 90),
            _ => (13.0, -6.0, 80),
        };
        let x = |far: f32| west + (east - west) * far;
        for i in 0..count {
            let seed = i + room as u32 * 400;
            let fall = room == RAIN;
            let rise = (time * if fall { 0.9 } else { 0.03 + random(seed) * 0.04 } + random(seed + 100)).fract();
            let z = if room == MOON || room == FALLS { low + random(seed + 200) * -2.0 * low } else { low + random(seed + 200) * 4.0 };
            let at = Vec3::new(x((i as f32 + 0.5) / count as f32) + (time * 0.6 + i as f32).sin() * 0.8, if fall { 1.0 - rise } else { rise } * high, z);
            let size = (rise * PI).sin() * (0.07 + random(seed + 300) * 0.09);
            // 수로에는 꽃가루 대신 새는 빗방울이 떨어진다.
            let shape = if fall { Vec3::new(0.05, 0.5, 0.05) } else { Vec3::splat(size) };
            rig.turned(Rock, at, Quat::from_rotation_y(time + i as f32), shape, hex(GEMS[i as usize % 4]) * 1.4);
        }
    }
    for i in 0..9 {
        let turn = time * 0.5 + i as f32 * 1.9;
        let at = Vec3::new(4.0 + i as f32 * 12.0 + turn.sin() * 2.2, 3.4 + (turn * 2.3).sin() * 0.7 + (i % 3) as f32, -5.2 + (turn * 0.7).cos());
        let way = Quat::from_rotation_y(turn.cos().atan2(0.4));
        for side in [-1.0, 1.0] {
            let flap = way * Quat::from_rotation_z(side * (0.3 + (time * 11.0 + i as f32).sin().abs() * 0.9));
            let wing = flap * Vec3::new(side * 0.2, 0.0, 0.0);
            rig.turned(Ball, at + wing, flap, Vec3::new(0.4, 0.05, 0.5), hex(GEMS[i % 4]));
        }
    }
}

/// `at`을 가운데로 키우거나 줄인다.
fn scale(out: &mut [Instance], at: Vec3, size: f32) {
    let squeeze = Mat4::from_translation(at) * Mat4::from_scale(Vec3::splat(size.max(0.01))) * Mat4::from_translation(-at);
    out.iter_mut().for_each(|part| part.model = squeeze * part.model);
}

/// 보스가 만든 물건.
pub fn prop(out: &mut Vec<Instance>, p: &Prop, at: Vec3, time: f32) {
    let start = out.len();
    let ticks = p.ticks as f32;
    // 솟아나고, 저절로 사라지기 전에 줄어든다.
    let grown = (ticks / 14.0).min(1.0) * ((p.life as f32 - ticks) / 20.0).min(1.0);
    match p.kind {
        PropKind::Pillar if p.flung.is_some() => {
            let mut rig = Rig { material: GLOW, ..Rig::new(out, at, Quat::IDENTITY) };
            for i in 0..8 {
                let turn = Quat::from_rotation_y(i as f32 * TAU / 8.0 + time * 9.0) * Quat::from_rotation_z(i as f32 * 1.3);
                rig.turned(Rock, turn * Vec3::X * 0.75, turn, Vec3::new(0.3, 0.75, 0.3), hex(GEMS[i % 4]) * 1.3);
            }
        }
        PropKind::Pillar => {
            // 방울에 맞을수록 낮아진다.
            let tall = 0.6 + p.hp * 0.08;
            let foot = at - Vec3::Y * p.size;
            let mut rig = Rig { material: CRYSTAL, ..Rig::new(out, foot, Quat::from_rotation_y(p.pos.x)) };
            rig.turned(Rock, Vec3::Y * 1.25 * tall, Quat::IDENTITY, Vec3::new(1.15, 3.3 * tall, 1.15), hex(0x6ff0e6));
            for i in 0..6 {
                let lean = Quat::from_rotation_y(i as f32 * TAU / 6.0) * Quat::from_rotation_x(0.42);
                let long = (1.5 + random(i + 7) * 0.8) * tall;
                rig.turned(Rock, lean * Vec3::Y * long * 0.45 + lean * Vec3::Z * 0.25, lean, Vec3::new(0.6, long, 0.6), hex(GEMS[i as usize % 4]));
            }
            if p.down > 0 {
                // 광선을 받아 빛이 차오른다. 다 차면 깨져 날아간다.
                let mut rig = Rig { material: GLOW, ..Rig::new(out, foot, Quat::IDENTITY) };
                rig.turned(Rock, Vec3::Y * 1.25 * tall, Quat::from_rotation_y(time * 6.0), Vec3::new(1.2, 3.4 * tall, 1.2), hex(0xfff2a0) * (0.6 + p.down as f32 * 0.04));
            }
            scale(&mut out[start..], foot, grown);
        }
        PropKind::Mirror => {
            let foot = at.with_y(0.0);
            let stopped = p.down > 0;
            // 멈추면 고개를 숙이고, 다시 켜질 때가 가까우면 떨린다.
            let shake = if (1..60).contains(&p.down) { (time * 30.0).sin() * 0.05 } else { 0.0 };
            let lean = Quat::from_rotation_y(if p.pos.x > 163.0 { -0.45 } else { 0.45 }) * Quat::from_rotation_z(shake) * Quat::from_rotation_x(if stopped { 0.35 } else { 0.0 });
            let mut rig = Rig::new(out, foot, lean);
            // 켜져 있으면 보스를 도는 고리와 같은 빛깔로 빛난다.
            rig.material = if stopped { PLAIN } else { GLOW };
            let gold = hex(if stopped { 0x8f86a0 } else { 0xb79bff });
            rig.turned(Cylinder, Vec3::Y * 0.12, Quat::IDENTITY, Vec3::new(1.5, 0.24, 1.0), gold);
            rig.turned(Ball, Vec3::Y * 1.65, Quat::IDENTITY, Vec3::new(2.3, 3.0, 0.4), gold);
            for i in 0..5 {
                let turn = Quat::from_rotation_z((i as f32 - 2.0) * 0.42);
                rig.turned(Rock, Vec3::Y * 1.65 + turn * Vec3::Y * 1.6, turn, Vec3::new(0.35, 0.8, 0.3), hex(if stopped { 0x6d6480 } else { 0xf1eaff }));
            }
            rig.turned(Ball, Vec3::new(0.0, 1.65, 0.08), Quat::IDENTITY, Vec3::new(1.9, 2.55, 0.4), hex(0x4a4462));
            rig.material = GLOW;
            // 빛은 맞을수록 줄고, 멈춘 뒤에는 아래부터 다시 차오른다.
            let full = if stopped { 1.0 - (p.down as f32 / MIRROR_STOP as f32).min(1.0) } else { 0.4 + p.hp * 0.12 };
            rig.turned(Ball, Vec3::new(0.0, 0.45 + 1.2 * full, 0.14), Quat::IDENTITY, Vec3::new(1.75, 2.4, 0.4) * full.max(0.01), hex(if stopped { 0x8a93c8 } else { 0xf4ecff }));
            if !stopped {
                rig.turned(Box, Vec3::new(-0.25, 1.95, 0.36), Quat::from_rotation_z(-0.5), Vec3::new(0.12, 1.0, 0.05), hex(0xb79bff));
                rig.turned(Ring, Vec3::Y * 0.08, Quat::IDENTITY, Vec3::new(3.2, 0.7, 3.2), hex(0xcdb8ff));
            }
            scale(&mut out[start..], foot, grown);
        }
        PropKind::Double => {
            // 진짜와 똑같지만 왕관이 반짝이지 않고 늘 화면 쪽만 본다. 들키면 왕관이 사라진다.
            let b = Boss { facing: Vec3::Z, max: 1.0, ..Boss::new(Place::Crystal, at, 1.4, p.hp) };
            boss(out, &b, at, time);
            let left = if p.hp > 0.0 { SWELL as f32 } else { p.life as f32 - ticks };
            let swell = 1.0 - left / SWELL as f32;
            scale(&mut out[start..], at, (ticks / 16.0).min(1.0) * (1.0 + swell * 0.45));
            if swell > 0.0 {
                let mut rig = Rig { material: GLOW, ..Rig::new(out, at.with_y(0.0), Quat::IDENTITY) };
                rig.turned(Ring, Vec3::Y * 0.08, Quat::IDENTITY, Vec3::new(4.4, 1.2, 4.4), hex(0xff2f7a));
            }
        }
        PropKind::Bud => {
            let near = (ticks / BITE as f32).min(1.0);
            let held = p.holds.is_some();
            let mut rig = Rig { material: GLOW, ..Rig::new(out, at.with_y(0.0), Quat::IDENTITY) };
            if !held {
                // 물리는 자리. 안쪽이 다 차면 다문다.
                let wide = (p.size + 0.5) * 2.0;
                rig.turned(Ring, Vec3::Y * 0.06, Quat::IDENTITY, Vec3::new(wide / 0.92, 0.7, wide / 0.92), hex(0xff2f7a));
                rig.turned(Cylinder, Vec3::Y * 0.03, Quat::IDENTITY, Vec3::new(wide * near, 0.04, wide * near), hex(0xd9303c));
            }
            rig.material = PLAIN;
            // 바닥에 펼쳐졌던 꽃잎이 때가 되면 몸을 감싼다.
            let shut = if held { 1.0 } else { ((ticks - BITE as f32 + 6.0) / 8.0).clamp(0.0, 1.0) };
            for i in 0..7 {
                let around = Quat::from_rotation_y(i as f32 * TAU / 7.0);
                let petal = around * Quat::from_rotation_x(1.35 - shut * 1.45);
                let long = 1.5 * (0.35 + near * 0.65);
                let color = if i % 2 == 0 { 0xff6fb4 } else { 0xb58bff };
                rig.turned(Petal, around * Vec3::Z * (0.35 + shut * 0.4) + Vec3::Y * 0.1 + petal * Vec3::Y * long * 0.45, petal, Vec3::new(1.0, long, 0.8), hex(color));
            }
        }
        _ => {}
    }
}

/// 바닥에서 솟는 수정 창. 솟기 전에는 맞을 자리가 차오른다.
pub fn spear(out: &mut Vec<Instance>, h: &Hazard, at: Vec3) {
    let near = (h.ticks as f32 / h.wait as f32).min(1.0);
    fx::floor(out, at + Vec3::Y * 0.06, h.size * 2.4, (hex(0xff3a2c), 1.0), (2, near));
    if h.ticks >= h.wait {
        // 솟았다가 사라지기 직전에 가라앉는다.
        let up = ((h.ticks - h.wait) as f32 / 4.0).min((h.life - h.ticks) as f32 / 5.0).clamp(0.05, 1.0);
        let mut rig = Rig { material: CRYSTAL, ..Rig::new(out, at, Quat::from_rotation_y(at.x * 3.0)) };
        rig.turned(Rock, Vec3::Y * h.way.y * up * 0.5, Quat::IDENTITY, Vec3::new(h.size * 1.5, h.way.y * 1.15 * up, h.size * 1.5), hex(GEMS[1]));
        for i in 0..4 {
            let lean = Quat::from_rotation_y(i as f32 * FRAC_PI_2) * Quat::from_rotation_x(0.3);
            let long = h.way.y * 0.65 * up;
            rig.turned(Rock, lean * Vec3::Y * long * 0.45 + lean * Vec3::Z * h.size * 0.3, lean, Vec3::new(h.size * 0.8, long, h.size * 0.8), hex(GEMS[i % 4]));
        }
    }
}

/// 여왕의 동작을 미리 알리는 바닥의 표시.
pub fn omen(out: &mut Vec<Instance>, b: &Boss, at: Vec3, time: f32) {
    if b.dazed > 0 {
        return;
    }
    if let Some((from, vel, half, near)) = sweep(b) {
        // 물결이 나갈 줄과 가는 쪽. 줄의 폭은 물결이 맞는 폭과 같다.
        let mut rig = Rig { material: GLOW, ..Rig::new(out, from, Quat::from_rotation_arc(Vec3::X, vel.normalize_or(Vec3::X))) };
        rig.part(Box, [0.0, 0.04, 0.0], [RING_WIDTH * 2.0 * near, 0.03, half.length() * 2.0], 0xff3a2c);
        for i in 0..5 {
            let go = (time * 1.6).fract();
            for side in [-1.0, 1.0] {
                let turn = Quat::from_rotation_y(side * 0.7);
                rig.turned(Box, Vec3::new(1.0 + go * 1.6, 0.05, (i as f32 - 2.0) * 2.6 + side * 0.26), turn, Vec3::new(0.75, 0.04, 0.16), hex(0xff8fd0));
            }
        }
    }
    // 휘는 꽃잎을 뿌리기 전에 발밑에서 반짝이가 모인다. 겹쳐서 할 때는 몸짓으로 알 수 없다.
    let petals = b.over.iter().find(|l| l.act == act::PETALS && l.level == 1).map(|l| l.ticks).or((b.act == act::PETALS && b.level == 1).then_some(b.ticks));
    if let Some(near) = petals.filter(|t| *t < 50).map(|t| t as f32 / 50.0) {
        let mut rig = Rig { material: GLOW, ..Rig::new(out, at.with_y(0.9), Quat::IDENTITY) };
        for i in 0..8 {
            let turn = Quat::from_rotation_y(i as f32 * TAU / 8.0 + time * 5.0);
            rig.turned(Petal, turn * Vec3::X * (2.6 - near * 1.4), turn, Vec3::splat(0.3 + near * 0.3), hex(0xffa6d8));
        }
    }
}

/// 수정꽃 여왕 반짝. 손거울을 놓지 않고, 사라질 때는 꽃잎을 오므린다.
pub fn boss(out: &mut Vec<Instance>, b: &Boss, at: Vec3, time: f32) {
    let ticks = b.ticks as f32;
    let gone = blink(b) as f32;
    let vanish = b.act == act::VANISH && b.awake;
    if vanish && ticks < gone {
        // 나타날 자리에 빛기둥과 모여드는 반짝이
        let near = ticks / gone;
        for spot in spots(b) {
            let mut rig = Rig { material: GLOW, ..Rig::new(out, spot.with_y(0.0), Quat::IDENTITY) };
            rig.turned(Ring, Vec3::Y * 0.08, Quat::IDENTITY, Vec3::new(3.6, 0.8, 3.6), hex(0xff4f9a));
            for i in 0..14 {
                let turn = Quat::from_rotation_y(i as f32 * TAU / 14.0 + time * 4.0);
                let lift = (i as f32 * 0.37 + time * 1.5).fract() * 3.2;
                let size = 0.14 + near * 0.26;
                rig.turned(Rock, turn * Vec3::X * (2.2 - near * 1.5) + Vec3::Y * lift, turn, Vec3::new(size, size * 1.7, size), hex(0xfff2a0));
            }
        }
    }
    let start = out.len();
    let lit = b.flash > 21;
    let c = |color: u32| hex(if lit { 0xffffff } else { color });
    let solid = if lit { GLOW } else { PLAIN };
    let dance = b.act == act::DANCE;
    let turn = Quat::from_rotation_arc(Vec3::NEG_Z, b.facing);
    let sway = if dance { 0.16 } else { (time * 2.4).sin() * 0.06 };
    let mut rig = Rig { material: solid, ..Rig::new(out, at, turn * Quat::from_rotation_z(sway)) };

    // 치마는 뒤집힌 꽃. 춤출 때 활짝 퍼진다.
    let flare = if dance { 1.05 } else { 0.55 + (time * 2.0).sin() * 0.04 };
    for (count, long, drop, color) in [(9, 1.5, -0.55, 0xff6fb4), (7, 1.15, -0.4, 0xb58bff)] {
        for i in 0..count {
            let around = Quat::from_rotation_y(i as f32 * TAU / count as f32 + long);
            let petal = around * Quat::from_rotation_x(flare);
            // 꽃잎은 뿌리가 아래라 뒤집어 단다.
            let hang = petal * Quat::from_rotation_z(PI);
            rig.turned(Petal, Vec3::Y * drop + petal * Vec3::NEG_Y * long * 0.45, hang, Vec3::new(0.95, long * 1.1, 0.9), c(color));
        }
    }
    rig.turned(Queen, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, glare(lit));

    // 얼굴 뒤의 꽃잎. 부채를 쏘기 전에 벌어지며 빛난다.
    let charge = match b.act {
        act::PETALS => (ticks / 30.0).min(1.0),
        act::TRICK => settled(b).map_or(0.0, |t| (((t % 90) as f32 - 36.0) / 30.0).clamp(0.0, 1.0)),
        _ => 0.0,
    };
    for i in 0..9 {
        let spin = Quat::from_rotation_z(i as f32 * TAU / 9.0 + if dance { time * 5.0 } else { 0.0 });
        let long = 0.95 + charge * 0.6;
        rig.material = if lit || charge > 0.0 { GLOW } else { PLAIN };
        let offset = Vec3::new(0.0, 1.15, 0.3) + spin * Vec3::Y * (0.45 + long * 0.35);
        rig.turned(Petal, offset, spin, Vec3::new(0.8, long * 1.1, 0.8), c(if i % 2 == 0 { 0x6ff0e6 } else { 0xff8fd0 }));
    }
    rig.material = solid;
    for side in [-1.0, 1.0] {
        let shut = vanish || b.act == act::PETALS && ticks < 12.0;
        let eye = Vec3::new(side * 0.27, 1.18, -0.46);
        rig.turned(Ball, eye, Quat::IDENTITY, Vec3::new(0.24, if shut { 0.05 } else { 0.34 }, 0.12), hex(DARK));
        if !shut {
            rig.turned(Ball, eye + Vec3::new(-0.04, 0.08, -0.06), Quat::IDENTITY, Vec3::splat(0.09), hex(WHITE));
        }
        for i in 0..3 {
            let lash = Quat::from_rotation_z(-side * (0.35 + i as f32 * 0.4));
            rig.turned(Box, eye + Vec3::Y * 0.1 + lash * Vec3::Y * 0.17, lash, Vec3::new(0.035, 0.15, 0.04), hex(DARK));
        }
        let brow = if b.rage() { side * 0.55 } else { -side * 0.25 };
        rig.turned(Box, Vec3::new(side * 0.28, 1.5, -0.4), Quat::from_rotation_z(brow), Vec3::new(0.28, 0.06, 0.06), c(0x8f3f9a));
    }
    let mouth = if b.rage() { Vec3::new(0.3, 0.2, 0.1) } else { Vec3::new(0.2, 0.09, 0.1) };
    rig.turned(Ball, Vec3::new(0.0, 0.86, -0.46), Quat::IDENTITY, mouth, c(0xd9306f));

    // 쇠 왕관. 화나면 삐뚤어진다.
    let tilt = Quat::from_rotation_z(if b.rage() { 0.38 } else { 0.0 });
    let head = Vec3::Y * 1.72;
    // 지면 쇠 왕관이 벗겨진다.
    if b.hp > 0.0 {
        rig.turned(Crown, head + Vec3::Y * 0.08, tilt, Vec3::ONE, glare(lit));
        if tell(b) || vanish && ticks > gone {
            // 가짜 틈에서 멀리서도 가려낼 수 있게 진짜의 왕관만 금빛으로 반짝인다.
            rig.material = GLOW;
            for i in 0..6 {
                let around = Quat::from_rotation_y(i as f32 * TAU / 6.0 + time * 2.0);
                let size = 0.16 + (time * 5.0 + i as f32 * 2.0).sin() * 0.05;
                rig.turned(Rock, head + around * Vec3::X * 0.75 + Vec3::Y * (0.45 + (i % 2) as f32 * 0.3), around, Vec3::new(size, size * 2.2, size), hex(0xffd84a) * 1.3);
            }
            rig.material = solid;
        }
    }

    // 왼손은 허리에, 오른손에는 손거울. 수정 비를 부를 때는 거울을 치켜든다.
    let raise = if matches!(b.act, act::RAIN | act::MIRROR | act::BUDS) { 1.0 } else if dance { 0.6 } else { 0.0 };
    let hand = Vec3::new(1.0, 0.45 + raise * 1.15, -0.35);
    for (shoulder, to) in [(Vec3::new(0.35, 0.42, 0.0), hand), (Vec3::new(-0.35, 0.42, 0.0), Vec3::new(-0.8, if dance { 0.8 } else { 0.0 }, -0.1))] {
        let arm = to - shoulder;
        rig.turned(Cylinder, shoulder + arm / 2.0, Quat::from_rotation_arc(Vec3::Y, arm.normalize()), Vec3::new(0.14, arm.length(), 0.14), c(0xffc4dd));
        rig.turned(Ball, to, Quat::IDENTITY, Vec3::splat(0.25), c(0xffe3ee));
    }
    rig.turned(HandMirror, hand, Quat::IDENTITY, Vec3::ONE, glare(lit));
    let face = Quat::from_rotation_x(FRAC_PI_2);
    rig.material = GLOW;
    rig.turned(Cylinder, hand + Vec3::Y * 0.65, face, Vec3::new(0.5, 0.14, 0.5), hex(if raise == 1.0 { 0xffffff } else { 0x9ff0f2 }));

    // 사라질 때 한 점으로 줄었다가 새 자리에서 피어난다.
    let size = if !vanish {
        1.0
    } else if ticks < gone {
        1.0 - ((ticks - gone + 22.0) / 20.0).clamp(0.0, 1.0)
    } else {
        ((ticks - gone) / 16.0).min(1.0)
    };
    scale(&mut out[start..], at, size);
}
