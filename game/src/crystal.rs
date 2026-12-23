//! 수정 온실의 장식과 보스 반짝.

use glam::{Mat4, Quat, Vec3};
use sim::boss::{Boss, Hazard, Prop, PropKind, RING_WIDTH};
use sim::castle::{Floor, Place, WALL_HEIGHT};
use sim::crystal::{BEDS, BITE, MIRROR_STOP, PITS, SWELL, act, blink, settled, spots, sweep, tell};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::fx;
use crate::models::{glare, DARK, Rig, Theme, WHITE, hex, random};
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

pub fn decor(out: &mut Vec<Instance>, floor: &Floor) {
    let mut rig = Rig::new(out, Vec3::ZERO, Quat::IDENTITY);
    let mut seed = 40;
    for (n, pair) in floor.edges.windows(2).enumerate() {
        let (left, right) = (pair[0], pair[1]);
        // 북쪽 벽의 아치 유리창
        let count = ((right - left - 9.0) / 4.4) as u32;
        let gap = (right - left - 9.0) / count as f32;
        for i in 0..count {
            let at = Vec3::new(left + 4.5 + gap * (i as f32 + 0.5), 5.4, -6.96);
            let glass = [0x9ff0f2, 0xf7b8e4, 0xc3b4ff][(n + i as usize) % 3];
            rig.material = GLOW;
            rig.turned(Box, at, Quat::IDENTITY, Vec3::new(2.4, 4.6, 0.1), hex(glass));
            rig.turned(Cylinder, at + Vec3::Y * 2.3, Quat::from_rotation_x(FRAC_PI_2), Vec3::new(2.4, 0.1, 2.4), hex(glass));
            rig.material = PLAIN;
            rig.turned(Box, at + Vec3::new(0.0, 0.6, 0.06), Quat::IDENTITY, Vec3::new(0.14, 5.8, 0.1), hex(WHITE));
            for y in [-2.3, 0.0, 2.3] {
                rig.turned(Box, at + Vec3::new(0.0, y, 0.06), Quat::IDENTITY, Vec3::new(2.6, 0.14, 0.12), hex(WHITE));
            }
        }
        // 벽 너머의 유리 지붕 뼈대
        let (middle, wide) = ((left + right) / 2.0, (right - left) / 2.0);
        for i in 0..12 {
            let turn = (i as f32 + 0.5) * PI / 12.0;
            let at = Vec3::new(middle + turn.cos() * wide, WALL_HEIGHT + turn.sin() * wide * 0.8, -13.0);
            let lean = Quat::from_rotation_z((turn.cos() * 0.8).atan2(-turn.sin()));
            rig.turned(Box, at, lean, Vec3::new(wide * 0.27, 0.45, 0.45), hex(WHITE));
        }
        for i in 1..6 {
            let turn = i as f32 * PI / 6.0;
            let tip = Vec3::new(turn.cos() * wide, turn.sin() * wide * 0.8, 0.0);
            let rot = Quat::from_rotation_arc(Vec3::Y, tip.normalize());
            rig.turned(Box, Vec3::new(middle, WALL_HEIGHT, -13.1) + tip / 2.0, rot, Vec3::new(0.22, tip.length(), 0.22), hex(0xd9f7f4));
        }
        for (i, share) in [0.24, 0.52, 0.8].into_iter().enumerate() {
            seed += 1;
            let at = Vec3::new(left + (right - left) * share, 11.6 + random(seed) * 2.6, -9.6 - (i % 2) as f32 * 1.4);
            bloom(&mut rig, at, 3.6 + random(seed + 50) * 1.6, [0xff7fbe, 0x9a78ff, 0x45d6cc, 0xff9f8a][(n + i) % 4]);
        }
        // 벽 밑의 수정과 벽을 타고 내려온 덩굴
        for x in [left + 1.6, left + (right - left) * 0.38, right - 1.6] {
            seed += 1;
            let dug = !floor.camps.iter().any(|c| (c.x - x).abs() < 0.9);
            if dug && !PITS.iter().any(|p| (p[0] - 0.6..p[1] + 0.6).contains(&x)) {
                gems(&mut rig, Vec3::new(x, 0.0, -6.4), 0.9 + random(seed) * 0.5, seed);
            }
        }
        for x in [left + 4.2, middle + 1.0, right - 4.2] {
            for i in 0..7 {
                seed += 1;
                let at = Vec3::new(x + (i as f32 * 1.3).sin() * 0.22, 9.8 - i as f32 * 0.5, -6.8);
                let size = 0.62 - i as f32 * 0.05;
                let (shape, color) = if i % 3 == 2 { (Flower, 0xff9fd0) } else { (Bush, LEAF) };
                rig.turned(shape, at, Quat::from_rotation_z(seed as f32), Vec3::new(size, size, 0.4), hex(color));
            }
        }
        // 남쪽 울타리 위의 작은 수정. 발밑을 가리지 않게 낮다.
        for i in 0..((right - left) / 3.2) as u32 {
            seed += 1;
            let at = Vec3::new(left + 1.5 + i as f32 * 3.2, 0.95, 7.5);
            rig.material = CRYSTAL;
            rig.turned(Rock, at, Quat::from_rotation_z(random(seed) - 0.5), Vec3::new(0.4, 0.75, 0.4), hex(GEMS[seed as usize % 4]));
            rig.material = PLAIN;
        }
    }
    // 수련 연못의 물과 연잎. 떨어지면 물속으로 지나간다.
    rig.material = GLOW;
    rig.part(Box, [56.0, -2.3, 0.0], [11.9, 0.1, 17.0], 0x39bfc4);
    for i in 0..9 {
        let at = [50.8 + random(i + 10) * 10.4, -2.2, -6.0 + random(i + 30) * 12.0];
        rig.part(Cylinder, at, [1.5, 0.08, 1.5], 0x7fe8b0);
        if i % 2 == 0 {
            rig.part(Ball, [at[0], -2.0, at[2]], [0.6, 0.4, 0.6], 0xffa6d8);
        }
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
    // 화단 옆면을 타고 오르는 수정 등불
    for [from, to, top] in BEDS {
        for i in 0..(top / 2.2) as u32 {
            let x = from + 0.6 + (to - from - 1.2) * random(i + from as u32);
            rig.part(Ball, [x, top - 1.4 - i as f32 * 2.0, 7.1], [0.42; 3], GEMS[i as usize % 4]);
        }
    }
}

/// 떠다니는 꽃가루와 나비.
pub fn alive(out: &mut Vec<Instance>, time: f32) {
    let mut rig = Rig { material: GLOW, ..Rig::new(out, Vec3::ZERO, Quat::IDENTITY) };
    for i in 0..90 {
        let rise = (time * (0.03 + random(i) * 0.04) + random(i + 100)).fract();
        let x = -5.0 + i as f32 * 2.0 + (time * 0.6 + i as f32).sin() * 0.8;
        let at = Vec3::new(x, rise * 13.0, -6.2 + random(i + 200) * 6.0);
        let size = (rise * PI).sin() * (0.07 + random(i + 300) * 0.09);
        rig.turned(Rock, at, Quat::from_rotation_y(time + i as f32), Vec3::splat(size), hex(GEMS[i as usize % 4]) * 1.4);
    }
    for i in 0..14 {
        let turn = time * 0.5 + i as f32 * 1.9;
        let at = Vec3::new(2.0 + i as f32 * 12.6 + turn.sin() * 2.2, 3.4 + (turn * 2.3).sin() * 0.7 + (i % 3) as f32, -5.2 + (turn * 0.7).cos());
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
