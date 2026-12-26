//! 무지개 옥좌의 장식과, 아리 공주의 공격을 미리 알리는 표시. 잠긴 성채의 회랑과 둥근 옥좌의 방이다.
//!
//! 공주의 몸은 여기서 그리지 않는다.

use glam::{Quat, Vec3};
use sim::boss::Boss;
use sim::level::Level;
use sim::throne::spire::{BOW, CENTER, ROOF};
use sim::throne::{GLINT, SPANS, act, mirrors};
use sim::arena::Stage;
use std::f32::consts::{FRAC_PI_2, PI};

use crate::dressing::gothic;
use crate::forms;
use crate::fx;
use crate::heart;
use crate::models::{Rig, Theme, hex, prop, random};
use crate::render::{BRICK, CRYSTAL, GLOW, Instance, PLAIN, STONE};
use crate::rooms::dress;
use crate::shapes::Shape::*;

pub mod spire;
pub mod works;

pub const THEME: Theme = Theme {
    floor: (STONE, 0xa09ca0),
    wall: (STONE, 0x7c767a),
    hedge: (STONE, 0x6e666a),
    trim: 0xb0a8a8,
    cloths: [0xf57f8c, 0xff8fc4, 0xf7db78, 0x8ed89a, 0x7cc6f4],
    green: false,
};

/// 아리의 머리색과 같은 일곱 빛깔. 빨강부터 보라까지다.
pub const RAINBOW: [u32; 7] = [0xf57f8c, 0xfbab6c, 0xf7db78, 0x8ed89a, 0x7cc6f4, 0x8291ea, 0xc194ee];
/// 무지개를 색유리로 옮긴 짙은 빛깔과, 조각을 잇는 납.
fn stained(n: usize) -> Vec3 {
    let color = hex(RAINBOW[n]);
    let deep = color * color;
    deep.lerp(Vec3::splat(deep.element_sum() / 3.0), 0.2) * 0.3
}
const LEAD: u32 = 0x1c1822;
const GOLD: u32 = 0xf2b632;
/// 오래된 놋쇠와, 바닥에 까는 잿빛 보라 천.
const BRASS: u32 = 0x8a6a34;
const CLOTH: u32 = 0x4e4658;
/// 왕관 지붕의 북쪽 발코니에 놓인 옥좌.
const SEAT: Vec3 = Vec3::new(CENTER.x, ROOF + 2.0, CENTER.z - BOW - 24.0);

pub fn decor(out: &mut Vec<Instance>, level: &Level) {
    dress(out, level, &THEME);
    let [west, east] = SPANS[0];
    edges(out, [west, east]);
    // 무대로 가는 문까지 천을 깔아 길을 보인다.
    carpet(out, Vec3::new((west + east) / 2.0, 0.0, 0.0), [east - west - 5.0, 2.6]);
    chairs(out);
    spire::decor(out);
}

/// 놋쇠 실로 가를 두른 천. x를 따라 깐다.
fn carpet(out: &mut Vec<Instance>, at: Vec3, [long, wide]: [f32; 2]) {
    let mut rig = Rig::new(out, at, Quat::IDENTITY);
    rig.part(Box, [0.0, 0.02, 0.0], [long, 0.03, wide], CLOTH);
    for (side, far, broad) in [-1.0, 1.0].into_iter().flat_map(|s| [(s, 0.17, 0.09), (s, 0.34, 0.03)]) {
        rig.part(Box, [0.0, 0.025, side * (wide / 2.0 - far)], [long - far * 2.0, 0.03, broad], BRASS);
        rig.part(Box, [side * (long / 2.0 - far), 0.025, 0.0], [broad, 0.03, wide - far * 2.0], BRASS);
    }
}

/// 오지 않은 손님의 자리. 벽 밑에 가지런히 놓였고, 아무도 앉은 적이 없다.
fn chairs(out: &mut Vec<Instance>) {
    for (n, x) in [13.2, 14.4, 15.6, 17.6, 18.8, 20.0, 27.0, 28.2].into_iter().enumerate() {
        prop(out, HighChair, Vec3::new(x, 0.0, -6.35), Quat::from_rotation_y((random(n as u32 + 12_100) - 0.5) * 0.24), 1.05);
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

/// 양쪽 담의 난간.
fn edges(out: &mut Vec<Instance>, [west, east]: [f32; 2]) {
    for z in [-7.5, 7.5] {
        gothic::row(out, Balustrade, Vec3::new(west, 0.8, z + 0.5), Vec3::new(east, 0.8, z + 0.5), Quat::IDENTITY, THEME.trim);
    }
}

/// 무대 뒤의 발코니에 놓인 옥좌. 등받이는 일곱 음을 내는 관이고, 곁에는 아무도 앉지 않은 의자가 놓여 있다.
fn seat(out: &mut Vec<Instance>, at: Vec3) {
    let mut rig = Rig::new(out, at, Quat::IDENTITY);
    // 북쪽 단에 오른 화면이 이 밑에 서므로 받침은 모두 뒤쪽에 둔다.
    rig.material = STONE;
    for (y, back, size) in [(-0.6, -3.5, [20.0, 1.2, 16.0]), (-1.9, -7.0, [17.0, 1.4, 8.6]), (-3.1, -8.2, [15.0, 1.0, 6.2])] {
        rig.part(Box, [0.0, y, back], size, THEME.wall.1);
    }
    rig.part(Box, [0.0, -0.12, 4.52], [20.2, 0.24, 0.24], THEME.trim);
    for (x, turn) in [(-8.6, 0.35), (8.6, -0.35)] {
        rig.material = BRICK;
        rig.turned(HoodedStatue, Vec3::new(x, 0.0, -3.5), Quat::from_rotation_y(turn), Vec3::splat(2.2), hex(THEME.trim));
        gothic::candelabrum(rig.out, at + Vec3::new(x, 0.0, 2.6), Quat::IDENTITY, hex(gothic::style(sim::castle::Place::Throne).lamp));
    }
    for x in [-6.0, 6.0] {
        spire::pier(&mut rig, Vec3::new(x, -3.6, -10.0), 2.0, 4);
    }
    rig.material = PLAIN;
    rig.turned(HighSeat, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, hex(0xc8bcc0));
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
        let at = Vec3::new(SEAT.x + (lane as f32 - 3.0) * (0.62 + rise * 1.6), SEAT.y + 6.6 + rise * 7.0, SEAT.z - 1.3);
        note(out, at + Vec3::X * (time + i as f32).sin() * 0.3, 0.55 * (rise * PI).sin().max(0.05), hex(RAINBOW[lane]));
    }
}

/// 화면을 보는 음표 하나. `size`는 머리의 폭이다.
pub fn note(out: &mut Vec<Instance>, at: Vec3, size: f32, color: Vec3) {
    // 빛을 머금은 유리라서 어느 바닥 위에서도 빛깔이 또렷하다.
    let mut rig = Rig { material: CRYSTAL, ..Rig::new(out, at, Quat::from_rotation_z(-0.15)) };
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
            fx::sprite(out, at.with_y(low + 0.35) + turn * Vec3::X * 1.9, 0.8, (color, 1.0), (1, 0.0, 0.0));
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
                heart::whirl(out, b.mark, 1.8 - 0.6 * near, 0xc194ee);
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
                Shape::Round { radius, .. } | Shape::Arc { radius, .. } => radius,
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
