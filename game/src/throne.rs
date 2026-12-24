//! 무지개 옥좌의 장식과, 아리 공주의 공격을 미리 알리는 표시. 폭풍 위로 솟아 구름이 발밑에 깔린다.
//!
//! 공주의 몸은 여기서 그리지 않는다.

use glam::{Quat, Vec3};
use sim::boss::Boss;
use sim::level::Level;
use sim::throne::{ARENA, GLINT, SPANS, act, mirrors};
use std::f32::consts::{FRAC_PI_2, PI};

use crate::dressing::gothic;
use crate::forms::{self, tinted};
use crate::fx;
use crate::heart;
use crate::models::{Rig, Theme, hex, instance, random};
use crate::render::{BRICK, CRYSTAL, GLAZED, GLOW, Instance, SPRITE, STONE};
use crate::rooms::dress;
use crate::shapes::Shape::*;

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
/// 하늘의 높이와 그 자리의 색. 사이는 섞는다. 밑은 폭풍이고 위로 갈수록 별이 뜬 밤이다.
const SKY: [(f32, u32); 8] = [(-40.0, 0x2a1a52), (-10.0, 0x43296f), (-3.0, 0x744a8c), (2.0, 0x8a5c80), (6.0, 0x715486), (12.0, 0x5a5292), (24.0, 0x383a74), (90.0, 0x262657)];

pub fn decor(out: &mut Vec<Instance>, level: &Level) {
    dress(out, level, &THEME);
    for (room, [west, east]) in SPANS.into_iter().enumerate() {
        sky(out, room as u32, [west, east]);
        edges(out, [west, east]);
    }
    let first = out.len();
    let [west, east] = SPANS[0];
    rainbow(out, Vec3::new((west + east) / 2.0 + 6.0, -5.0, -20.0), 11.5, 0.55);
    // 무대로 가는 문까지 일곱 빛깔로 짠 벨벳을 깔아 길을 보인다.
    let at = |x: f32| Vec3::new(x, 0.045, 0.0);
    gothic::row(out, Runner, at(west + 2.5), at(east - 2.5), Quat::IDENTITY, 0xdcd4d4);
    let [west, east] = SPANS[1];
    rainbow(out, Vec3::new((west + east) / 2.0, -4.0, -21.0), 11.0, 0.55);
    // 하늘의 무지개는 납줄로 이은 색유리다.
    for i in out[first..].iter_mut().filter(|i| i.material == GLOW) {
        i.form = GLAZED;
        i.color *= Vec3::splat(0.75).extend(1.0);
    }
    heart::sill(out, [west, east], THEME.trim);
    heart::posts(out, [west, east], &THEME);
    seat(out, Vec3::new((west + east) / 2.0, -0.3, -16.5));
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

/// 양쪽 담의 난간과, 일곱 빛깔로 늘어선 보석.
fn edges(out: &mut Vec<Instance>, [west, east]: [f32; 2]) {
    for z in [-7.5, 7.5] {
        gothic::row(out, Balustrade, Vec3::new(west, 0.8, z + 0.5), Vec3::new(east, 0.8, z + 0.5), Quat::IDENTITY, THEME.trim);
        for i in 0..((east - west) / 3.0) as u32 {
            heart::gem(out, Vec3::new(west + 1.5 + i as f32 * 3.0, 0.85, z), 1.0, THEME.trim, RAINBOW[i as usize % 7]);
        }
    }
}

/// 무대 뒤에 떠 있는 옥좌. 등받이는 일곱 음을 내는 관이고, 곁에는 아무도 앉지 않은 의자가 놓여 있다.
fn seat(out: &mut Vec<Instance>, at: Vec3) {
    let mut rig = Rig::new(out, at, Quat::IDENTITY);
    rig.turned(Isle, Vec3::ZERO, Quat::IDENTITY, Vec3::new(9.2, 4.6, 4.7), hex(THEME.trim));
    rig.turned(HighSeat, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, hex(0xe8d8d0));
    for (x, z, turn) in [(-7.0, 0.8, 0.5), (-5.0, 2.4, 0.25), (5.0, 2.4, -0.25), (7.0, 0.8, -0.5)] {
        rig.turned(HighChair, Vec3::new(x, 0.0, z), Quat::from_rotation_y(turn), Vec3::splat(1.15), Vec3::ONE);
    }
    // 관의 자리와 높이는 assets/dressing/ruins.py의 high_seat와 같다.
    rig.material = CRYSTAL;
    for (n, color) in RAINBOW.into_iter().enumerate() {
        let x = (n as f32 - 3.0) * 0.56;
        let top = 6.95 - x * x * 0.42;
        rig.part(Cylinder, [x, (2.3 + top) / 2.0, -1.9], [0.40, top - 2.3, 0.40], color);
    }
}

/// 등받이의 관에서 새어 나오는 빛의 음. 싸움이 끝나면 멎는다.
pub fn alive(out: &mut Vec<Instance>, time: f32, silent: bool) {
    for i in 0..if silent { 0 } else { 14 } {
        let rise = (time * 0.12 + random(i + 12_000)).fract();
        let lane = i as usize % 7;
        let at = Vec3::new((SPANS[1][0] + SPANS[1][1]) / 2.0 + (lane as f32 - 3.0) * (0.62 + rise * 1.6), 6.0 + rise * 7.0, -17.8);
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
pub fn omen(out: &mut Vec<Instance>, b: &Boss, at: Vec3, time: f32) {
    if b.hp <= 0.0 {
        return;
    }
    if b.form() == 3 {
        // 무지개 모습은 약점이 자꾸 바뀌므로 발밑에도 그 원소의 빛을 깐다.
        let color = hex(forms::color(Some(b.weakness())));
        fx::floor(out, at.with_y(0.06), 4.2 + (time * 3.0).sin() * 0.2, (color, 1.0), (3, 0.0));
        for i in 0..4 {
            let turn = Quat::from_rotation_y(time * 1.6 + i as f32 * FRAC_PI_2);
            out.push(instance(Rock, at.with_y(0.35) + turn * Vec3::X * 1.9, turn, Vec3::new(0.24, 0.5, 0.24), color.extend(1.0), GLOW));
        }
    }
    let layers = b.over.iter().map(|l| (l.act, l.level, l.ticks)).chain((b.dazed == 0).then_some((b.act, b.level, b.ticks)));
    for (_, level, t) in layers.filter(|l| l.0 == act::MIRROR) {
        glasses(out, level, t, time);
    }
    if b.dazed > 0 {
        return;
    }
    match b.act {
        act::GUST if b.ticks < act::CUT * b.level && (sim::throne::AIMED..act::CUT_AT).contains(&(b.ticks % act::CUT)) => {
            let near = (b.ticks % act::CUT - sim::throne::AIMED) as f32 / (act::CUT_AT - sim::throne::AIMED) as f32;
            heart::lane(out, b, at + b.facing * 1.5, 40.0, sim::heart::SLASH_HALF, near);
        }
        act::HAMMER if b.ticks < act::BLOW * b.level && (1..act::BLOW_AT).contains(&(b.ticks % act::BLOW)) => {
            fx::falling(out, b.mark.with_y(0.0), b.radius * 2.4, 3.0, (b.ticks % act::BLOW) as f32 / act::BLOW_AT as f32);
        }
        act::CLOAK if b.ticks < act::FLIT * b.level => {
            let t = b.ticks % act::FLIT;
            if t < act::SWAP {
                let near = t as f32 / act::SWAP as f32;
                heart::whirl(out, b.mark, 1.8 - 0.6 * near, 9, time * 9.0, 0xc194ee);
                fx::floor(out, b.mark.with_y(0.06), 2.0 + near, (hex(0xc194ee), 0.4 + 0.6 * near), (3, 0.0));
            } else if t < act::SLASH {
                heart::lane(out, b, at + b.facing * 1.5, 40.0, sim::heart::SLASH_HALF, (t - act::SWAP) as f32 / (act::SLASH - act::SWAP) as f32);
            }
        }
        _ => {}
    }
}

/// `MIRROR` 동안 무대 구석에 떠서 빛줄기를 쏘는 거울. 쏘기 전에 밝아진다.
fn glasses(out: &mut Vec<Instance>, level: u32, t: u32, time: f32) {
    let grown = (t as f32 / 18.0).min(1.0) * ((GLINT * level + 21).saturating_sub(t) as f32 / 15.0).min(1.0);
    if grown <= 0.0 {
        return;
    }
    for (n, foot) in mirrors(level).enumerate() {
        let at = foot + Vec3::Y * (0.5 + (time * 2.0 + n as f32).sin() * 0.08);
        let toward = Vec3::new(ARENA + 13.5, at.y, 0.0) - at;
        // 거울의 앞은 화면에서도 보이게 무대 쪽으로 반만 튼다.
        let turn = Quat::from_rotation_y(toward.x.signum() * 0.5) * Quat::from_rotation_z((time * 1.3 + n as f32).sin() * 0.06);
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
    use sim::castle::Place;

    /// 어느 단계의 어느 동작에서도 표시가 무대 밖으로 나가거나 깨진 값이 되지 않는다.
    #[test]
    fn omens_stay_on_the_stage() {
        for phase in [0, 3, 6, 8] {
            for act in act::CHANGE..=act::RAINBOW {
                for ticks in (1..300).step_by(7) {
                    for facing in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
                        let mark = Vec3::new(ARENA + 5.0, 1.7, 3.0);
                        let b = Boss { phase, act, ticks, facing, mark, level: 3, ..Boss::new(Place::Throne, Vec3::new(ARENA + 17.0, 1.7, 0.0), 1.3, 5400.0) };
                        let mut out = vec![];
                        omen(&mut out, &b, b.pos, ticks as f32 / 60.0);
                        for i in &out {
                            let at = i.model.w_axis;
                            assert!(i.model.is_finite() && i.color.is_finite(), "{act} {ticks}");
                            assert!((SPANS[1][0] - 1.5..SPANS[1][1] + 1.5).contains(&at.x) && at.z.abs() < 8.0, "{act} {ticks} {at}");
                        }
                    }
                }
            }
        }
        // 이긴 뒤에는 아무 표시도 없다.
        let mut out = vec![];
        omen(&mut out, &Boss::new(Place::Throne, Vec3::ZERO, 1.3, 0.0), Vec3::ZERO, 0.0);
        assert!(out.is_empty());
    }
}
