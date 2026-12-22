//! 수정 온실의 장식과 보스 반짝.

use glam::{Mat4, Quat, Vec3};
use sim::boss::Boss;
use sim::castle::{Floor, WALL_HEIGHT};
use sim::crystal::{BEDS, PITS, act, blink, spot};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::models::{DARK, Rig, Theme, WHITE, hex, random};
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
    rig.turned(Cylinder, at - Vec3::Y * stem / 2.0, Quat::IDENTITY, Vec3::new(0.18 * size, stem, 0.18 * size), hex(LEAF));
    for (sides, long, tint) in [(7, 1.0, 1.0), (5, 0.62, 1.5)] {
        for i in 0..sides {
            let turn = Quat::from_rotation_x(0.25) * Quat::from_rotation_z(i as f32 * TAU / sides as f32);
            let offset = turn * Vec3::new(0.0, 0.5 * size * long, 0.12 * size * tint);
            rig.turned(Ball, at + offset, turn, Vec3::new(0.52 * size * long, 0.95 * size * long, 0.16 * size), hex(color) * tint);
        }
    }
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
            let at = Vec3::new(left + (right - left) * share, 11.6 + random(seed) * 2.6, -9.6);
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
                rig.turned(Ball, at, Quat::IDENTITY, Vec3::new(size, size * 0.9, 0.3), hex(if i % 3 == 2 { 0xff9fd0 } else { LEAF }));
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
            rig.turned(Ball, at, Quat::IDENTITY, Vec3::new(3.3, 4.8, 0.4) * size, hex(0xffc928));
            for i in 0..5 {
                let turn = Quat::from_rotation_z((i as f32 - 2.0) * 0.42);
                rig.turned(Rock, at + turn * Vec3::Y * 2.5 * size, turn, Vec3::new(0.5, 1.1, 0.4) * size, hex(0xff6fb4));
            }
            rig.material = GLOW;
            rig.turned(Ball, at + Vec3::Z * 0.1, Quat::IDENTITY, Vec3::new(2.8, 4.2, 0.4) * size, hex(0xc9f4ff));
            rig.turned(Box, at + Vec3::new(-0.35, 0.5, 0.3) * size, Quat::from_rotation_z(-0.5), Vec3::new(0.16, 1.6, 0.06) * size, hex(0xffffff));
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

/// 수정꽃 여왕 반짝. 손거울을 놓지 않고, 사라질 때는 꽃잎을 오므린다.
pub fn boss(out: &mut Vec<Instance>, b: &Boss, at: Vec3, time: f32) {
    let ticks = b.ticks as f32;
    let gone = blink(b) as f32;
    let vanish = b.act == act::VANISH && b.awake;
    if vanish && ticks < gone {
        // 나타날 자리에 빛기둥과 모여드는 반짝이
        let near = ticks / gone;
        let mut rig = Rig { material: GLOW, ..Rig::new(out, spot(b).with_y(0.0), Quat::IDENTITY) };
        rig.turned(Ring, Vec3::Y * 0.08, Quat::IDENTITY, Vec3::new(3.6, 0.8, 3.6), hex(0xff4f9a));
        for i in 0..14 {
            let turn = Quat::from_rotation_y(i as f32 * TAU / 14.0 + time * 4.0);
            let lift = (i as f32 * 0.37 + time * 1.5).fract() * 3.2;
            let size = 0.14 + near * 0.26;
            rig.turned(Rock, turn * Vec3::X * (2.2 - near * 1.5) + Vec3::Y * lift, turn, Vec3::new(size, size * 1.7, size), hex(0xfff2a0));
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
            rig.turned(Ball, Vec3::Y * drop + petal * Vec3::NEG_Y * long * 0.45, petal, Vec3::new(0.72, long, 0.2), c(color));
        }
    }
    rig.turned(Cone, Vec3::Y * 0.05, Quat::IDENTITY, Vec3::new(0.95, 1.1, 0.85), c(0x8f5fe8));
    rig.turned(Ball, Vec3::Y * 0.38, Quat::IDENTITY, Vec3::new(0.75, 0.6, 0.6), c(0xff9fd2));

    // 얼굴 뒤의 꽃잎. 부채를 쏘기 전에 벌어지며 빛난다.
    let charge = if b.act == act::PETALS { (ticks / 30.0).min(1.0) } else { 0.0 };
    for i in 0..9 {
        let spin = Quat::from_rotation_z(i as f32 * TAU / 9.0 + if dance { time * 5.0 } else { 0.0 });
        let long = 0.95 + charge * 0.6;
        rig.material = if lit || charge > 0.0 { GLOW } else { CRYSTAL };
        let offset = Vec3::new(0.0, 1.15, 0.3) + spin * Vec3::Y * (0.45 + long * 0.35);
        rig.turned(Ball, offset, spin, Vec3::new(0.56, long, 0.16), c(if i % 2 == 0 { 0x6ff0e6 } else { 0xff8fd0 }));
    }
    rig.material = solid;
    rig.turned(Ball, Vec3::Y * 1.15, Quat::IDENTITY, Vec3::new(1.2, 1.1, 1.0), c(0xffe3ee));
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
        rig.turned(Ball, Vec3::new(side * 0.42, 0.98, -0.4), Quat::IDENTITY, Vec3::new(0.22, 0.13, 0.1), c(0xff8fb4));
        rig.turned(Rock, Vec3::new(side * 0.6, 0.85, -0.1), Quat::IDENTITY, Vec3::new(0.16, 0.3, 0.16), c(0x6ff0e6));
    }
    let mouth = if b.rage() { Vec3::new(0.3, 0.2, 0.1) } else { Vec3::new(0.2, 0.09, 0.1) };
    rig.turned(Ball, Vec3::new(0.0, 0.86, -0.46), Quat::IDENTITY, mouth, c(0xd9306f));

    // 자석이 끌어당길 쇠 왕관. 화나면 삐뚤어진다.
    let tilt = Quat::from_rotation_z(if b.rage() { 0.38 } else { 0.0 });
    let head = Vec3::Y * 1.72;
    rig.turned(Cylinder, head, tilt, Vec3::new(0.78, 0.26, 0.78), c(0x9aa4b8));
    for i in 0..6 {
        let around = Quat::from_rotation_y(i as f32 * TAU / 6.0);
        let tip = tilt * (around * Vec3::new(0.0, 0.3, -0.33));
        rig.turned(Cone, head + tip, tilt, Vec3::new(0.24, 0.4, 0.16), c(0xb9c2d4));
        rig.turned(Ball, head + tip + tilt * Vec3::Y * 0.22, tilt, Vec3::splat(0.12), c(0xff4f9a));
    }

    // 왼손은 허리에, 오른손에는 손거울. 수정 비를 부를 때는 거울을 치켜든다.
    let raise = if b.act == act::RAIN { 1.0 } else if dance { 0.6 } else { 0.0 };
    let hand = Vec3::new(1.0, 0.45 + raise * 1.15, -0.35);
    for (shoulder, to) in [(Vec3::new(0.35, 0.42, 0.0), hand), (Vec3::new(-0.35, 0.42, 0.0), Vec3::new(-0.8, if dance { 0.8 } else { 0.0 }, -0.1))] {
        let arm = to - shoulder;
        rig.turned(Cylinder, shoulder + arm / 2.0, Quat::from_rotation_arc(Vec3::Y, arm.normalize()), Vec3::new(0.14, arm.length(), 0.14), c(0xffc4dd));
        rig.turned(Ball, to, Quat::IDENTITY, Vec3::splat(0.25), c(0xffe3ee));
    }
    rig.turned(Cylinder, hand + Vec3::Y * 0.2, Quat::IDENTITY, Vec3::new(0.08, 0.4, 0.08), c(0xffc928));
    let face = Quat::from_rotation_x(FRAC_PI_2);
    rig.turned(Cylinder, hand + Vec3::Y * 0.65, face, Vec3::new(0.66, 0.1, 0.66), c(0xffc928));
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
    let squeeze = Mat4::from_translation(at) * Mat4::from_scale(Vec3::splat(size.max(0.01))) * Mat4::from_translation(-at);
    out[start..].iter_mut().for_each(|part| part.model = squeeze * part.model);
}
