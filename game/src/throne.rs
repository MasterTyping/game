//! 무지개 옥좌의 장식과, 아리 공주의 공격을 미리 알리는 표시. 폭풍 위로 솟아 구름이 발밑에 깔린다.
//!
//! 공주의 몸은 여기서 그리지 않는다.

use glam::{Quat, Vec3};
use sim::boss::Boss;
use sim::level::Level;
use sim::throne::spire::{BOW, CENTER, ROOF};
use sim::throne::{GLINT, SPANS, act, mirrors};
use sim::arena::Stage;
use std::f32::consts::{FRAC_PI_2, PI};

use crate::forms::{self, tinted};
use crate::fx;
use crate::heart;
use crate::models::{Rig, Theme, hex, instance, random};
use crate::render::{BRICK, CLIFF, CRYSTAL, GLOW, Instance, PLAIN, SPRITE, STONE};
use crate::rooms::dress;
use crate::shapes::Shape::*;

pub mod spire;

pub const THEME: Theme = Theme {
    floor: (STONE, 0xb8a59a),
    wall: (BRICK, 0xecbc96),
    hedge: (BRICK, 0xcf9c78),
    trim: 0xb8a294,
    cloths: [0xf57f8c, 0xff8fc4, 0xf7db78, 0x8ed89a, 0x7cc6f4],
    green: false,
};

/// 아리의 머리색과 같은 일곱 빛깔. 빨강부터 보라까지다.
pub const RAINBOW: [u32; 7] = [0xf57f8c, 0xfbab6c, 0xf7db78, 0x8ed89a, 0x7cc6f4, 0x8291ea, 0xc194ee];
const GOLD: u32 = 0xf2b632;
/// 왕관 지붕의 북쪽 하늘에 뜬 옥좌.
const SEAT: Vec3 = Vec3::new(CENTER.x, ROOF + 2.0, CENTER.z - BOW - 24.0);
/// 하늘의 높이와 그 자리의 색. 사이는 섞는다. 밑은 폭풍이고 위로 갈수록 별이 뜬 밤이다.
const SKY: [(f32, u32); 8] = [(-40.0, 0x2a1a52), (-10.0, 0x43296f), (-3.0, 0x744a8c), (2.0, 0x8a5c80), (6.0, 0x715486), (12.0, 0x5a5292), (24.0, 0x383a74), (90.0, 0x262657)];

pub fn decor(out: &mut Vec<Instance>, level: &Level) {
    dress(out, level, &THEME);
    let [west, east] = SPANS[0];
    sky(out, 0, [west, east]);
    edges(out, [west, east]);
    rainbow(out, Vec3::new((west + east) / 2.0 + 6.0, -5.0, -20.0), 11.5, 0.55);
    // 무대로 가는 문까지 무지개 한 줄기를 깔아 길을 보인다.
    let mut rig = Rig { material: STONE, ..Rig::new(out, Vec3::new((west + east) / 2.0, 0.02, 0.0), Quat::IDENTITY) };
    for (n, color) in RAINBOW.into_iter().enumerate() {
        rig.part(Box, [0.0, 0.0, (n as f32 - 3.0) * 0.34], [east - west - 5.0, 0.03, 0.34], color);
    }
    spire::decor(out);
}

/// 둘러친 하늘과 북쪽의 별, 발밑의 구름바다.
fn sky(out: &mut Vec<Instance>, room: u32, [west, east]: [f32; 2]) {
    let long = east - west;
    let middle = Vec3::new((west + east) / 2.0, 0.0, 0.0);
    let mut rig = Rig { material: GLOW, ..Rig::new(out, middle, Quat::IDENTITY) };
    for pair in SKY.windows(2) {
        let ((low, from), (high, to)) = (pair[0], pair[1]);
        for n in 0..8 {
            let at = |n: f32| low + (high - low) * n / 8.0;
            let color = hex(from).lerp(hex(to), (n as f32 + 0.5) / 8.0);
            let (a, b) = (at(n as f32), at(n as f32 + 1.0));
            // 고리의 단면은 둥글어서, 크게 겹쳐 가운데만 보여야 줄무늬가 지지 않는다.
            rig.turned(Ring, Vec3::Y * (a + b) / 2.0, Quat::IDENTITY, Vec3::new((long + 140.0) / 0.68, (b - a) * 6.0 / 0.09, 72.0 / 0.68), color);
        }
    }
    rig.part(Box, [0.0, -32.0, 0.0], [long + 140.0, 0.4, 90.0], SKY[0].1);
    let r = |i: u32, n: u32| random(room * 1000 + i * 7 + n + 11_000);
    for i in 0..(long * 1.4) as u32 {
        let at = middle + Vec3::new((r(i, 0) - 0.5) * long, 11.0 + r(i, 1) * 16.0, -33.0);
        fx::sprite(out, at, 0.3 + r(i, 2) * 0.5, (hex(0xfff4d8), 0.9), (1, 0.0, 0.0));
    }
    // 가까울수록 낮게 깔아 폭풍을 내려다보는 높이로 보인다.
    for i in 0..(long * 1.5) as u32 {
        let near = r(i, 3);
        let at = middle + Vec3::new((r(i, 4) - 0.5) * long, 0.5 - near * 10.0 - r(i, 5) * 1.5, -30.0 + near * 34.0);
        let size = 8.0 + r(i, 6) * 7.0;
        let color = hex([0xf3c3d4, 0xc79bd0, 0x8f6fb8][(near * 2.99) as usize]);
        fx::light(out, Box, at, Quat::IDENTITY, Vec3::new(size, size * 0.42, 1.0), (color, 0.8), (SPRITE, tinted(11, i % 24, 0.0)));
    }
}

/// 구름에서 솟아 구름으로 지는 무지개. `wide`는 한 빛깔의 폭이다.
pub fn rainbow(out: &mut Vec<Instance>, at: Vec3, inside: f32, wide: f32) {
    const PARTS: u32 = 30;
    let mut rig = Rig { material: GLOW, ..Rig::new(out, at, Quat::IDENTITY) };
    for (n, color) in RAINBOW.into_iter().rev().enumerate() {
        let far = inside + n as f32 * wide;
        for i in 0..PARTS {
            let turn = Quat::from_rotation_z(((i as f32 + 0.5) / PARTS as f32 - 0.5) * PI);
            rig.turned(Box, turn * Vec3::Y * far, turn, Vec3::new(far * PI / PARTS as f32 * 1.06, wide * 1.02, 0.1), hex(color) * 0.9);
        }
    }
}

/// 낮은 난간의 금테와, 일곱 빛깔로 늘어선 수정등.
fn edges(out: &mut Vec<Instance>, [west, east]: [f32; 2]) {
    let mut rig = Rig::new(out, Vec3::ZERO, Quat::IDENTITY);
    for z in [-7.5, 7.5] {
        rig.material = PLAIN;
        rig.part(Box, [(west + east) / 2.0, 0.84, z], [east - west, 0.1, 1.1], 0xc08c34);
        for i in 0..((east - west) / 3.0) as u32 {
            let x = west + 1.5 + i as f32 * 3.0;
            rig.material = STONE;
            rig.part(Cylinder, [x, 0.98, z], [0.5, 0.22, 0.5], THEME.trim);
            rig.material = GLOW;
            rig.part(Rock, [x, 1.28, z], [0.3, 0.48, 0.3], RAINBOW[i as usize % 7]);
        }
    }
}

/// 무대 뒤에 떠 있는 옥좌. 등받이는 일곱 음을 내는 관이고, 곁에는 아무도 앉지 않은 의자가 놓여 있다.
fn seat(out: &mut Vec<Instance>, at: Vec3) {
    let mut rig = Rig { material: CLIFF, ..Rig::new(out, at, Quat::IDENTITY) };
    rig.turned(Cone, Vec3::NEG_Y * 4.2, Quat::from_rotation_x(PI), Vec3::new(18.0, 8.0, 9.0), hex(0xc9b4e6));
    rig.material = STONE;
    rig.part(Cylinder, [0.0, 0.0, 0.0], [18.4, 0.6, 9.4], 0xe4d6ee);
    for (n, wide) in [8.0, 6.6, 5.2].into_iter().enumerate() {
        let y = 0.5 + n as f32 * 0.42;
        rig.part(Box, [0.0, y, -0.6], [wide, 0.42, 5.2 - n as f32 * 0.8], THEME.trim);
        rig.material = PLAIN;
        rig.part(Box, [0.0, y + 0.18, 2.02 - n as f32 * 0.4], [wide + 0.04, 0.1, 0.06], GOLD);
        rig.material = STONE;
    }
    rig.material = PLAIN;
    rig.part(Box, [0.0, 2.1, -1.0], [3.4, 0.9, 2.2], GOLD);
    rig.part(Box, [0.0, 2.62, -0.9], [2.7, 0.3, 2.0], 0x8a4fae);
    for side in [-1.0, 1.0] {
        rig.part(Box, [side * 1.75, 2.9, -0.9], [0.42, 1.5, 2.0], GOLD);
        rig.part(Ball, [side * 1.75, 3.75, 0.0], [0.62; 3], GOLD);
    }
    for (n, color) in RAINBOW.into_iter().enumerate() {
        let x = (n as f32 - 3.0) * 0.62;
        let tall = 5.6 - (x * x) * 0.5;
        rig.material = CRYSTAL;
        rig.part(Cylinder, [x, 1.6 + tall / 2.0, -1.9], [0.58, tall, 0.58], color);
        rig.material = PLAIN;
        rig.part(Ball, [x, 1.6 + tall, -1.9], [0.6, 0.5, 0.6], GOLD);
        rig.part(Box, [x, 3.3, -1.62], [0.62, 0.2, 0.2], GOLD);
    }
    rig.turned(Crown, Vec3::new(0.0, 7.75, -1.9), Quat::IDENTITY, Vec3::splat(1.6), Vec3::splat(2.5));
    for (x, z, turn) in [(-7.0, 0.8, 0.5), (-5.0, 1.9, 0.25), (5.0, 1.9, -0.25), (7.0, 0.8, -0.5)] {
        rig.turned(Armchair, Vec3::new(x, 0.3, z), Quat::from_rotation_y(turn), Vec3::splat(1.5), Vec3::ONE);
    }
}

/// 등받이의 관에서 새어 나오는 빛의 음. 싸움이 끝나면 멎는다.
pub fn alive(out: &mut Vec<Instance>, time: f32, silent: bool) {
    for i in 0..if silent { 0 } else { 14 } {
        let rise = (time * 0.12 + random(i + 12_000)).fract();
        let lane = i as usize % 7;
        let at = Vec3::new(SEAT.x + (lane as f32 - 3.0) * (0.62 + rise * 1.6), SEAT.y + 6.6 + rise * 7.0, SEAT.z - 1.3);
        note(out, at + Vec3::X * (time + i as f32).sin() * 0.3, 0.55 * (rise * PI).sin().max(0.05), hex(RAINBOW[lane]));
    }
}

/// 화면을 보는 음표 하나. `size`는 머리의 폭이다.
pub fn note(out: &mut Vec<Instance>, at: Vec3, size: f32, color: Vec3) {
    let mut rig = Rig { material: GLOW, ..Rig::new(out, at, Quat::from_rotation_z(-0.15)) };
    rig.turned(Ball, Vec3::ZERO, Quat::from_rotation_z(0.35), Vec3::new(1.0, 0.78, 0.7) * size, color);
    rig.turned(Box, Vec3::new(0.43, 0.85, 0.0) * size, Quat::IDENTITY, Vec3::new(0.13, 1.7, 0.13) * size, color);
    rig.turned(Box, Vec3::new(0.7, 1.45, 0.0) * size, Quat::from_rotation_z(-0.7), Vec3::new(0.7, 0.24, 0.12) * size, color);
}

/// 아리가 곧 할 일을 바닥에 미리 보인다. 띠와 원의 너비가 맞는 너비다.
pub fn omen(out: &mut Vec<Instance>, b: &Boss, ground: &Stage, at: Vec3, time: f32) {
    if b.hp <= 0.0 {
        return;
    }
    let low = ground.ground();
    if b.form() == 3 {
        // 무지개 모습은 약점이 자꾸 바뀌므로 발밑에도 그 원소의 빛을 깐다.
        let color = hex(forms::color(Some(b.weakness())));
        fx::floor(out, at.with_y(low + 0.06), 4.2 + (time * 3.0).sin() * 0.2, (color, 1.0), (3, 0.0));
        for i in 0..4 {
            let turn = Quat::from_rotation_y(time * 1.6 + i as f32 * FRAC_PI_2);
            out.push(instance(Rock, at.with_y(low + 0.35) + turn * Vec3::X * 1.9, turn, Vec3::new(0.24, 0.5, 0.24), color.extend(1.0), GLOW));
        }
    }
    let layers = b.over.iter().map(|l| (l.act, l.level, l.ticks)).chain((b.dazed == 0).then_some((b.act, b.level, b.ticks)));
    for (_, level, t) in layers.filter(|l| l.0 == act::MIRROR) {
        glasses(out, ground, level, t, time);
    }
    if b.dazed > 0 {
        return;
    }
    match b.act {
        act::GUST if b.ticks < act::CUT * b.level && (sim::throne::AIMED..act::CUT_AT).contains(&(b.ticks % act::CUT)) => {
            let near = (b.ticks % act::CUT - sim::throne::AIMED) as f32 / (act::CUT_AT - sim::throne::AIMED) as f32;
            heart::lane(out, b, ground, at + b.facing * 1.5, 40.0, sim::heart::SLASH_HALF, near);
        }
        act::HAMMER if b.ticks < act::BLOW * b.level && (1..act::BLOW_AT).contains(&(b.ticks % act::BLOW)) => {
            fx::falling(out, b.mark.with_y(low), b.radius * 2.4, 3.0, (b.ticks % act::BLOW) as f32 / act::BLOW_AT as f32);
        }
        act::CLOAK if b.ticks < act::FLIT * b.level => {
            let t = b.ticks % act::FLIT;
            if t < act::SWAP {
                let near = t as f32 / act::SWAP as f32;
                heart::whirl(out, b.mark, 1.8 - 0.6 * near, 9, time * 9.0, 0xc194ee);
                fx::floor(out, b.mark.with_y(low + 0.06), 2.0 + near, (hex(0xc194ee), 0.4 + 0.6 * near), (3, 0.0));
            } else if t < act::SLASH {
                heart::lane(out, b, ground, at + b.facing * 1.5, 40.0, sim::heart::SLASH_HALF, (t - act::SWAP) as f32 / (act::SLASH - act::SWAP) as f32);
            }
        }
        _ => {}
    }
}

/// `MIRROR` 동안 무대 구석에 떠서 빛줄기를 쏘는 거울. 쏘기 전에 밝아진다.
fn glasses(out: &mut Vec<Instance>, ground: &Stage, level: u32, t: u32, time: f32) {
    let grown = (t as f32 / 18.0).min(1.0) * ((GLINT * level + 21).saturating_sub(t) as f32 / 15.0).min(1.0);
    if grown <= 0.0 {
        return;
    }
    for (n, foot) in mirrors(ground, level).enumerate() {
        let at = foot + Vec3::Y * (0.5 + (time * 2.0 + n as f32).sin() * 0.08);
        let toward = (ground.center.unwrap_or(at) - at).with_y(0.0).normalize_or(Vec3::Z);
        let turn = Quat::from_rotation_y(toward.x.atan2(toward.z)) * Quat::from_rotation_z((time * 1.3 + n as f32).sin() * 0.06);
        let mut rig = Rig { material: GLOW, ..Rig::new(out, at, turn) };
        rig.turned(Ball, Vec3::NEG_Z * 0.05, Quat::IDENTITY, Vec3::new(1.3, 1.7, 0.2) * grown, hex(GOLD));
        rig.turned(Ball, Vec3::Z * 0.03, Quat::IDENTITY, Vec3::new(1.06, 1.44, 0.2) * grown, hex(0xd8f0ff));
        rig.turned(Box, Vec3::new(-0.15, 0.2, 0.14), Quat::from_rotation_z(-0.5), Vec3::new(0.09, 0.7, 0.03) * grown, hex(0x9fb6f4));
        for i in 0..5 {
            let ray = Quat::from_rotation_z((i as f32 - 2.0) * 0.42);
            rig.turned(Rock, ray * Vec3::Y * 0.98 * grown, ray, Vec3::new(0.2, 0.42, 0.18) * grown, hex(RAINBOW[(i * 3 + n) % 7]));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::arena::Shape;
    use sim::castle::Place;

    /// 어느 단계의 어느 동작에서도 표시가 무대 밖으로 나가거나 깨진 값이 되지 않는다.
    #[test]
    fn omens_stay_on_the_stage() {
        let mut ground = sim::level::Level::of(Place::Throne).floor.unwrap().stage;
        for phase in 0..10 {
            ground.phase = phase;
            let field = ground.field(phase).unwrap().clone();
            ground.center = Some(field.mid);
            let far = match field.shape {
                Shape::Round { radius, .. } => radius,
                Shape::Box(half) => half.length(),
            };
            for act in act::CHANGE..=act::RAINBOW {
                for ticks in (1..300).step_by(7) {
                    for facing in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
                        let mark = field.mid + Vec3::new(-5.0, 1.7, 3.0);
                        let b = Boss { phase, act, ticks, facing, mark, level: 3, ..Boss::new(Place::Throne, field.mid + Vec3::new(5.0, 1.7, 0.0), 1.3, 5400.0) };
                        let mut out = vec![];
                        omen(&mut out, &b, &ground, b.pos, ticks as f32 / 60.0);
                        for i in &out {
                            let at = i.model.w_axis;
                            assert!(i.model.is_finite() && i.color.is_finite(), "{act} {ticks}");
                            let off = at.truncate() - field.mid;
                            assert!(off.with_y(0.0).length() < far + 2.0 && off.y > -0.5, "{act} {ticks} {at}");
                        }
                    }
                }
            }
        }
        // 이긴 뒤에는 아무 표시도 없다.
        let mut out = vec![];
        omen(&mut out, &Boss::new(Place::Throne, Vec3::ZERO, 1.3, 0.0), &ground, Vec3::ZERO, 0.0);
        assert!(out.is_empty());
    }
}
