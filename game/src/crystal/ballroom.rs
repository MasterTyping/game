//! 반짝의 무도회장. 긴 벽돌 홀과 발코니, 차고 빠지는 물, 물에 뜬 연잎, 떨어지는 샹들리에.

use glam::{Quat, Vec3};
use sim::World;
use sim::crystal::ballroom::{CENTER, DEEP, FLOOD, HALF, HIGH, JETS, LEDGE, LONG, PAD, WALL, full};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::{BLOOMS, GEMS, PANES, THEME, WATER, gems};
use crate::dressing::gothic;
use crate::models::{Rig, hex, instance, random};
use crate::render::{BRICK, CRYSTAL, GLAZED, GLOW, Instance, PLAIN, RUNNING, STONE};
use crate::shapes::Shape::*;

const MARBLE: u32 = 0xe6dcd2;
const GOLD: u32 = 0xe9c46a;
/// 막힌 끝 너머로 이어져 보이는 길이. 화면의 눈은 그 안에 선다.
const BEYOND: f32 = 17.0;
/// 샹들리에가 매달린 높이.
const HUNG: f32 = 11.5;

/// 움직이지 않는 것.
pub fn decor(out: &mut Vec<Instance>) {
    let [long, wide] = HALF;
    let far = long + BEYOND;
    let mut rig = Rig { material: STONE, ..Rig::new(out, CENTER, Quat::IDENTITY) };
    // 들어갈 수 없는 양 끝의 못과 옆벽
    for side in [-1.0f32, 1.0] {
        let x = side * (long + 1.0 + BEYOND / 2.0);
        rig.part(Box, [x, -1.6, 0.0], [BEYOND, 2.0, wide * 2.0 + 2.0], 0x3f7f80);
        rig.material = BRICK;
        for z in [-1.0, 1.0] {
            rig.part(Box, [x, WALL / 2.0 - 1.0, z * (wide + 0.5)], [BEYOND, WALL + 2.0, 1.0], THEME.wall.1);
        }
        // 홀의 끝에 선 커다란 장미창
        rig.part(Box, [side * (far + 1.5), 10.0, 0.0], [1.0, 26.0, wide * 2.0 + 6.0], THEME.wall.1);
        rig.material = STONE;
        for z in [-1.0, 1.0] {
            rig.part(Box, [side * (far + 1.0), 11.0, z * (wide + 1.0)], [3.0, 28.0, 3.0], THEME.trim);
        }
        let turn = Quat::from_rotation_y(-side * FRAC_PI_2);
        let face = CENTER + Vec3::new(side * (far + 0.95), 12.0, 0.0);
        rose(rig.out, face, turn, 7.5);
        for z in [-1.0, 1.0] {
            gothic::window(rig.out, face + turn * Vec3::new(z * 10.4, -4.5, 0.0), turn, [2.6, 9.0], MARBLE, Some(hex(PANES[2])));
        }
    }
    // 바닥의 꽃무늬와 줄눈
    rig.material = PLAIN;
    for x in [-24.0f32, 0.0, 24.0] {
        let size = if x == 0.0 { 1.7 } else { 1.1 };
        for i in 0..8 {
            let turn = Quat::from_rotation_y(i as f32 * TAU / 8.0);
            rig.turned(Ball, Vec3::X * x + turn * Vec3::X * 2.9 * size, turn, Vec3::new(3.6 * size, 0.05, 1.7 * size), hex([0xf6b6dc, 0xc9b5ff][i % 2]));
        }
        rig.turned(Cylinder, Vec3::X * x, Quat::IDENTITY, Vec3::new(2.2 * size, 0.06, 2.2 * size), hex(0xfff0b8));
    }
    rig.material = STONE;
    for z in [-7.9, 7.9] {
        rig.part(Box, [0.0, 0.01, z], [long * 2.0, 0.04, 0.5], GOLD);
    }
    for i in 0..15 {
        rig.part(Box, [(i as f32 - 7.0) * 4.8, 0.008, 0.0], [0.16, 0.03, 15.4], MARBLE);
    }

    for side in [-1.0f32, 1.0] {
        let turn = Quat::from_rotation_y(if side > 0.0 { PI } else { 0.0 });
        let middle = (LEDGE + wide) / 2.0;
        rig.material = BRICK;
        rig.part(Box, [0.0, HIGH / 2.0 - 0.3, side * (middle + 0.1)], [LONG * 2.0 - 0.1, HIGH - 0.6, wide - LEDGE - 0.3], THEME.wall.1);
        rig.material = STONE;
        rig.part(Box, [0.0, HIGH - 0.25, side * middle], [LONG * 2.0, 0.5, wide - LEDGE], MARBLE);
        rig.part(Box, [0.0, HIGH - 0.02, side * (LEDGE + 0.12)], [LONG * 2.0, 0.08, 0.24], GOLD);
        for i in 0..12 {
            // 발코니를 받치는 아치와 그 사이의 기둥
            let x = (i as f32 - 5.5) * 4.5;
            let face = CENTER + Vec3::new(x, 1.9, side * (LEDGE + 0.2));
            gothic::window(rig.out, face, turn, [2.2, 2.6], MARBLE, Some(hex([0x3f9fb4, 0x8a78c8][i % 2])));
            rig.part(Box, [x + 2.25, HIGH / 2.0 - 0.3, side * (LEDGE + 0.02)], [0.5, HIGH - 0.4, 0.4], MARBLE);
        }
        // 높은 창과 벽기둥
        for i in 0..12 {
            let x = (i as f32 - 5.5) * 8.4;
            let wall = CENTER + Vec3::new(x, 0.0, side * (wide - 0.02));
            let low = if x.abs() < LONG { HIGH } else { 0.0 };
            gothic::window(rig.out, wall + Vec3::Y * (low + (WALL - low) * 0.5), turn, [3.4, (WALL - low) * 0.66], MARBLE, Some(hex(PANES[i % 3])));
            gothic::pillar(rig.out, wall + Vec3::new(4.2, low, 0.0), turn, WALL - 0.5, true, MARBLE);
        }
        rig.part(Box, [0.0, WALL + 0.3, side * (wide + 0.3)], [far * 2.0, 0.7, 1.8], MARBLE);
    }
    // 유리 지붕의 갈빗대
    rig.material = STONE;
    for i in 0..13 {
        let x = (i as f32 - 6.0) * 8.4;
        for n in 0..10 {
            let turn = (n as f32 + 0.5) * PI / 10.0;
            let at = Vec3::new(x, WALL + 0.4 + turn.sin() * 7.0, turn.cos() * wide);
            let lean = Quat::from_rotation_x((turn.cos() * 7.0).atan2(turn.sin() * wide));
            rig.turned(Box, at, lean, Vec3::new(0.5, 0.5, 4.3), hex(MARBLE));
        }
    }
    rig.part(Box, [0.0, WALL + 7.4, 0.0], [far * 2.0, 0.5, 0.5], GOLD);
    for (n, (x, z)) in [(-34.0, 12.0), (34.0, 12.0), (34.0, -12.0), (-28.4, 12.0), (28.4, 12.0), (28.4, -12.0)].into_iter().enumerate() {
        gems(&mut rig, CENTER + Vec3::new(x, 0.0, z), 1.6, n as u32);
    }
    for [x, z] in JETS {
        let mut rig = Rig { material: STONE, ..Rig::new(rig.out, CENTER + Vec3::new(x, 0.0, z), Quat::IDENTITY) };
        rig.turned(Ring, Vec3::Y * 0.1, Quat::IDENTITY, Vec3::new(4.0, 1.6, 4.0), hex(MARBLE));
        rig.turned(Ring, Vec3::Y * 0.2, Quat::IDENTITY, Vec3::new(3.7, 0.8, 3.7), hex(GOLD));
    }
}

/// 꽃잎마다 빛깔이 다른 둥근 창.
pub(super) fn rose(out: &mut Vec<Instance>, at: Vec3, turn: Quat, size: f32) {
    let flat = turn * Quat::from_rotation_x(FRAC_PI_2);
    let mut rig = Rig { material: STONE, ..Rig::new(out, at, flat) };
    rig.turned(Cylinder, Vec3::ZERO, Quat::IDENTITY, Vec3::new(size * 2.15, 0.3, size * 2.15), hex(0x37405c));
    rig.turned(Ring, Vec3::Y * 0.2, Quat::IDENTITY, Vec3::new(size * 2.4, 3.0, size * 2.4), hex(MARBLE));
    for i in 0..12 {
        let around = Quat::from_rotation_y(i as f32 * TAU / 12.0);
        for (far, long, wide, n) in [(0.68, 0.52, 0.32, 0), (0.29, 0.30, 0.13, 1)] {
            let leaf = instance(Ball, at + flat * (around * Vec3::X * size * far + Vec3::Y * 0.2), flat * around, Vec3::new(long, 0.03, wide) * size, hex(BLOOMS[(i + n) % 4]).extend(1.0), GLOW);
            out.push(Instance { form: GLAZED, ..leaf });
        }
    }
    let mut rig = Rig { material: GLOW, ..Rig::new(out, at, flat) };
    rig.turned(Ball, Vec3::Y * 0.3, Quat::IDENTITY, Vec3::new(1.7, 0.5, 1.7), hex(0xfff2a0));
}

/// 흐르는 물의 겉면.
pub(super) fn stream(out: &mut Vec<Instance>, shape: crate::shapes::Shape, at: Vec3, size: Vec3, clear: f32) {
    out.push(Instance { form: RUNNING, ..instance(shape, at, Quat::IDENTITY, size, hex(WATER).extend(clear), GLOW) });
}

/// 틱마다 움직이는 것: 물, 연잎, 분수, 샹들리에.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32) {
    let Some(floor) = world.level.floor.as_ref() else { return };
    if world.room() != Some(floor.room(CENTER)) {
        return;
    }
    let stage = &floor.stage;
    let (water, part) = (stage.water.unwrap_or(-1.0), full(stage.water));
    let after = stage.phase >= FLOOD.end;
    // 매달린 샹들리에는 물이 빠지는 동안 떨어진다.
    let drop = if after { 1.0 - part } else { 0.0 };
    // 물이 차면 화면의 눈도 올라가므로, 앞을 가리지 않게 함께 끌어 올린다.
    let high = (HUNG + 6.0 * part - 0.7) * (1.0 - drop * drop) + 0.7;
    let mut rig = Rig { material: PLAIN, ..Rig::new(out, CENTER + Vec3::Y * high, Quat::from_rotation_z(drop * 0.22) * Quat::from_rotation_y(time * 0.1 * (1.0 - drop))) };
    for (y, wide, n) in [(0.0, 7.6, 12), (1.5, 4.6, 8)] {
        rig.turned(Ring, Vec3::Y * y, Quat::IDENTITY, Vec3::new(wide, 1.6, wide), hex(GOLD));
        for i in 0..n {
            let at = Quat::from_rotation_y(i as f32 * TAU / n as f32) * Vec3::X * wide * 0.47;
            rig.material = CRYSTAL;
            rig.turned(Rock, at + Vec3::Y * (y - 0.7), Quat::IDENTITY, Vec3::new(0.36, 1.3, 0.36), hex(GEMS[i % 4]));
            if !after {
                rig.material = GLOW;
                rig.turned(Ball, at + Vec3::Y * (y + 0.45), Quat::IDENTITY, Vec3::new(0.22, 0.42, 0.22), hex(0xffe9a8) * 1.4);
            }
            rig.material = PLAIN;
        }
    }
    rig.turned(Cylinder, Vec3::Y * 1.1, Quat::IDENTITY, Vec3::new(0.7, 3.4, 0.7), hex(GOLD));
    if !after {
        let long = WALL + 5.0 - high;
        rig.turned(Cylinder, Vec3::Y * (2.0 + long / 2.0), Quat::IDENTITY, Vec3::new(0.16, long, 0.16), hex(GOLD));
    }

    for (n, raft) in stage.rafts.iter().enumerate() {
        let block = &world.level.blocks[raft.block];
        let top = block.center.y + block.half.y;
        // 마른 바닥에는 시든 잎만 남는다. 물이 차기 전에는 없다.
        if top < 0.0 && !after {
            continue;
        }
        let mut rig = Rig::new(out, block.center.with_y(top.max(0.06)), Quat::from_rotation_y(n as f32 * 1.9));
        let wide = PAD * 2.35;
        let color = hex(if top < 0.0 { 0x7a8a4c } else { [0x4fb56a, 0x3fa878][n % 2] });
        rig.turned(Cylinder, Vec3::NEG_Y * 0.07, Quat::IDENTITY, Vec3::new(wide, 0.14, wide), color);
        rig.turned(Ring, Vec3::NEG_Y * 0.04, Quat::IDENTITY, Vec3::new(wide * 1.06, 1.1, wide * 1.06), color * 0.75);
        for i in 0..9 {
            let turn = Quat::from_rotation_y(i as f32 * TAU / 9.0);
            rig.turned(Box, turn * Vec3::X * wide * 0.25 + Vec3::Y * 0.01, turn, Vec3::new(wide * 0.42, 0.02, 0.07), color * 1.35);
        }
        if top > 0.0 && n % 3 == 0 {
            for i in 0..6 {
                let turn = Quat::from_rotation_y(i as f32 * TAU / 6.0);
                rig.turned(Petal, Vec3::new(wide * 0.4, 0.3, 0.0) + turn * Vec3::Z * 0.22, turn * Quat::from_rotation_x(0.5), Vec3::new(0.5, 0.8, 0.4), hex([0xffa6d8, 0xfff0f8][i % 2]));
            }
        }
    }

    for [x, z] in JETS {
        let foot = CENTER + Vec3::new(x, water.max(0.0), z);
        let tall = HIGH + 1.2 - foot.y;
        stream(out, Cylinder, foot + Vec3::Y * 0.12, Vec3::new(3.4, 0.1, 3.4), 0.9);
        stream(out, Cylinder, foot + Vec3::Y * tall / 2.0, Vec3::new(1.3, tall, 1.3), 0.55);
        let mut rig = Rig { material: GLOW, ..Rig::new(out, foot, Quat::IDENTITY) };
        for i in 0..14 {
            // 꼭대기에서 갈라져 둘레로 떨어지는 물방울
            let t = (time * 0.9 + random(i) * 3.0).fract();
            let way = Quat::from_rotation_y(i as f32 * 2.4) * Vec3::X * (0.5 + t * 1.7);
            rig.turned(Ball, way + Vec3::Y * (tall + (t * 1.2 - t * t * 4.0)).max(0.0), Quat::IDENTITY, Vec3::splat(0.26 * (1.0 - t * 0.6)), hex(0xe8fbff));
        }
    }
    if water > 0.0 {
        let long = (HALF[0] + BEYOND) * 2.0;
        stream(out, Box, CENTER + Vec3::Y * (water - 0.03), Vec3::new(long, 0.06, HALF[1] * 2.0 - 0.02), 0.26 + 0.46 * (water / DEEP).min(1.0));
    }
    // 차고 빠지는 동안 벽에서 쏟아지거나 바닥으로 빨려 드는 물
    if stage.flows() && (FLOOD.contains(&stage.phase) || after) {
        for side in [-1.0f32, 1.0] {
            for i in 0..6 {
                let x = (i as f32 - 2.5) * 8.4 + 4.2;
                let top = if after { water } else { HIGH };
                stream(out, Box, CENTER + Vec3::new(x, top / 2.0, side * (LEDGE - 0.1)), Vec3::new(2.4, top.max(0.1), 0.2), 0.9);
            }
        }
        let mut rig = Rig { material: GLOW, ..Rig::new(out, CENTER.with_y(water.max(0.0)), Quat::IDENTITY) };
        for i in 0..70 {
            let (a, b) = (random(i + 40), random(i + 140));
            let bob = (time * 5.0 + i as f32).sin() * 0.12;
            rig.turned(Ball, Vec3::new((a - 0.5) * HALF[0] * 2.0, bob, (b - 0.5) * 17.0), Quat::IDENTITY, Vec3::new(0.7, 0.28, 0.7) * (0.6 + b), hex(0xe8fbff));
        }
    }
    let mut rig = Rig::new(out, CENTER, Quat::IDENTITY);
    if part > 0.5 {
        // 잠긴 바닥에서 흔들리는 물풀
        for i in 0..26 {
            let at = Vec3::new((random(i + 300) - 0.5) * 66.0, 0.0, (random(i + 330) - 0.5) * 17.0);
            let sway = Quat::from_rotation_x((time * 1.3 + i as f32).sin() * 0.16);
            rig.turned(Bush, at + Vec3::Y * 1.3, sway, Vec3::new(0.5, 2.8, 0.5), hex(0x2f9e86));
        }
    }
}
