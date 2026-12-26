//! 태엽 탑의 방마다 되풀이되는 장치: 태엽 열쇠, 색유리 띠, 새장 등, 흘러가는 불씨와 발자국. 모형은 `assets/dressing/wind.py`가 만든다.

use glam::{Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::hud::COLORS;
use crate::models::{Rig, hex, random};
use crate::render::{GLOW, Instance};
use crate::shapes::Shape::*;
use crate::{devices, fx};

/// 누구의 것도 아닌 장치가 기다리는 빛. 2P의 푸른빛과 헷갈리지 않게 밀랍빛이다.
pub const WAX: u32 = 0xc4ac84;
/// 때가 되었거나 다 된 장치의 금빛.
pub const GOLD: u32 = 0xffc865;

/// 딛고 설 것이 기다리는 빛과 그 열. 나무와 놋쇠와 밀랍빛보다 밝은 달빛으로 느리게 숨 쉰다.
pub fn waiting(time: f32) -> (Vec3, f32) {
    (hex(0xf2f3f6) * (1.7 + 0.35 * (time * 2.4).sin()), 0.99)
}

/// 앞(+z)을 보는 띠를 바닥에 눕힌다. `z`면 길이가 z를 따른다.
pub fn laid(z: bool) -> Quat {
    Quat::from_rotation_y(if z { FRAC_PI_2 } else { 0.0 }) * Quat::from_rotation_x(-FRAC_PI_2)
}

/// 쇠 홈에 물린 색유리의 띠. `at`은 뒷면의 가운데이고, `heat`가 1이면 끓듯이 일렁인다.
pub fn strip(out: &mut Vec<Instance>, at: Vec3, turn: Quat, [long, high]: [f32; 2], color: Vec3, heat: f32) {
    let mut rig = Rig::new(out, at, turn);
    let count = (long / 2.0).round().max(1.0);
    // 누운 띠가 딛는 면 위로 3cm를 넘지 않는다.
    let size = Vec3::new(long / count / 2.0, high / 0.16, 0.6);
    for n in 0..count as u32 {
        let spot = Vec3::X * ((n as f32 + 0.5) / count - 0.5) * long;
        rig.lucent(StripIron, spot, Quat::IDENTITY, size, Vec3::ONE);
        devices::inlay(&mut rig, StripGlass, spot, Quat::IDENTITY, size, color, heat);
    }
}

/// 쇠 새장에 든 유리 심장. 폭이 `size`이고, 켜지면 속이 끓고 불티가 오른다.
pub fn lamp(out: &mut Vec<Instance>, at: Vec3, size: f32, color: Vec3, heat: f32, time: f32) {
    let mut rig = Rig::new(out, at, Quat::IDENTITY);
    rig.lucent(CageIron, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(size / 0.84), Vec3::ONE);
    heart(out, at, size, color, heat, time);
}

/// 새장 없는 유리 심장. 제 새장을 가진 모형에 넣는다.
pub fn heart(out: &mut Vec<Instance>, at: Vec3, size: f32, color: Vec3, heat: f32, time: f32) {
    devices::inlay(&mut Rig::new(out, at, Quat::IDENTITY), CageHeart, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(size / 0.84), color, heat);
    fx::sprite(out, at, size * 2.6, (color, 0.12 + 0.5 * heat.min(1.0).powi(3)), (0, 0.0, 0.0));
    if heat >= 1.0 {
        devices::motes(out, at, size * 0.6, color, time, (at.x * 7.0 + at.y) as i32 as u32, 4);
    }
}

/// 떠가는 불씨 하나. 가운데만 희게 단다.
pub fn cinder(out: &mut Vec<Instance>, at: Vec3, size: f32, color: Vec3, strength: f32) {
    fx::sprite(out, at, size * 1.7, (color, strength), (1, (at.x * 3.1 + at.y).fract().abs(), 0.0));
}

/// 태엽 하나. 판 위의 고양이 귀와 굽은 뿔이 누구의 것인지, 유리의 열이 쥐었는지와 지금 조일 차례인지 알린다.
pub fn key(out: &mut Vec<Instance>, (spot, face, size): (Vec3, Quat, f32), i: usize, [held, calls]: [bool; 2], (turn, time): (f32, f32)) {
    let own = hex(COLORS[i]);
    let beat = 0.5 + 0.5 * (time * 6.0).sin();
    let heat = if held { 1.0 } else if calls { 0.72 + 0.27 * beat } else { 0.68 };
    let mut rig = Rig::new(out, spot, face);
    rig.lucent(KeySeat, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(0.6 * size), Vec3::splat(0.8));
    rig.lucent([KeyEars, KeyHorns][i], Vec3::ZERO, Quat::IDENTITY, Vec3::splat(0.6 * size), Vec3::ONE);
    let (at, turn, wide) = (Vec3::Z * 0.75 * size, Quat::from_rotation_z(-turn), Vec3::splat(0.9 * size));
    rig.lucent(KeyIron, at, turn, wide, Vec3::ONE);
    devices::inlay(&mut rig, KeyGlass, at, turn, wide, own, heat);
    let front = spot + face * Vec3::Z * 0.9 * size;
    fx::sprite(out, front, 4.2 * size, (own, if held { 0.7 } else if calls { 0.25 + 0.25 * beat } else { 0.08 }), (0, 0.0, 0.0));
    if held || calls {
        devices::motes(out, front, 1.2 * size, own, time, i as u32 + spot.x as i32 as u32, if held { 9 } else { 4 });
    }
    if held {
        // 물린 이에서 불꽃이 튄다.
        let beat = (time * 60.0) as u32 % 26;
        fx::sparks(out, spot + face * Vec3::new(0.0, -1.1, 0.4) * size, beat as f32, (4, 3.0), (time * 60.0) as u32 / 26);
    }
}

/// 태엽에서 그것이 움직이는 것으로 휘어 날아가는 불씨. 주인의 빛깔로 식으며 닿는다.
pub fn flow(out: &mut Vec<Instance>, from: Vec3, to: Vec3, i: usize, time: f32) {
    stream(out, from, to, hex(COLORS[i]), time);
}

pub fn stream(out: &mut Vec<Instance>, from: Vec3, to: Vec3, color: Vec3, time: f32) {
    let count = ((from.distance(to) * 3.0) as u32).clamp(14, 44);
    for k in 0..count {
        let luck = |n: u32| random(k * 11 + n);
        let part = (luck(0) + time * (0.55 + 0.25 * luck(1))).fract();
        let stray = Quat::from_rotation_y(luck(2) * TAU + part * 6.0) * Vec3::new(0.08 + 0.5 * luck(3), (luck(4) - 0.5) * 0.6, 0.0) * (part * PI).sin();
        let spot = from.lerp(to, part) + Vec3::Y * (part * PI).sin() * 0.9 + stray;
        let hot = Vec3::new(1.0, 0.45, 0.12).lerp(color, (part * 1.6).min(1.0));
        fx::sprite(out, spot, 0.35 + 1.0 * luck(5).powi(3), (hot, (part * PI).sin().sqrt()), (1, luck(6), 0.0));
        if k % 9 == 4 {
            fx::puff(out, spot, 0.8, Vec3::new(0.15, 0.13, 0.12), (k, part.max(0.4)));
        }
    }
    fx::sprite(out, to, 2.6, (color, 0.45 + 0.15 * (time * 9.0).sin()), (0, 0.0, 0.0));
}

/// 지나온 길에 남은 달군 발자국. 공중을 지난 데는 불씨로 남는다.
pub fn tracks(out: &mut Vec<Instance>, path: impl Iterator<Item = (Vec3, bool)>, color: Vec3, strength: f32) {
    let path: Vec<_> = path.collect();
    for (n, w) in path.windows(2).enumerate() {
        let ((at, firm), way) = (w[0], w[1].0 - w[0].0);
        if !firm || way.y.abs() > 0.05 {
            cinder(out, at + Vec3::Y * 0.4, 0.5, color, strength);
        } else if way.length() > 0.1 {
            let turn = Quat::from_rotation_y((-way.x).atan2(-way.z));
            let side = if n % 2 == 0 { 0.17 } else { -0.17 };
            fx::light(out, Footmark, at + turn * Vec3::X * side + Vec3::Y * 0.05, turn * laid(false), Vec3::new(side.signum(), 1.0, 1.0) * 0.85, (color * 1.3 * strength, 1.0), (GLOW, 0));
        }
    }
}

/// 떨어지는 모래 줄기. 닿은 데서 가루가 인다.
pub fn sand(rig: &mut Rig, foot: Vec3, high: f32, wide: f32, time: f32) {
    let sway = (time * 9.0 + foot.x).sin() * 0.12;
    rig.turned(SandVeil, foot, Quat::from_rotation_y(time * 1.7), Vec3::new(wide * (1.0 + sway), high, wide * (1.0 - sway)), Vec3::ONE);
    let at = rig.at + foot;
    for k in 0..6u32 {
        let p = (time * 0.8 + k as f32 / 6.0).fract();
        let way = Quat::from_rotation_y(k as f32 * 2.4) * Vec3::X * (wide + p * 0.7);
        fx::puff(rig.out, at + way * 0.6 + Vec3::Y * 0.25 * p, 0.6 + wide, hex(0x8a7048), (k, p));
        let p = (time * 1.3 + random(k + 5)).fract();
        fx::puff(rig.out, at + Vec3::Y * high * (1.0 - p * p), 0.35 + wide * 0.8, hex(0xa4875a), (k + 9, 0.3 + p * 0.4));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 누운 띠는 딛는 면 위로 3cm를 넘지 않고, 이어 붙인 길이가 바란 길이와 같다.
    #[test]
    fn a_laid_strip_stays_flat_and_whole() {
        let meshes = crate::shapes::build();
        for z in [false, true] {
            let mut out = vec![];
            strip(&mut out, Vec3::ZERO, laid(z), [5.1, 0.2], Vec3::ONE, 1.0);
            let points: Vec<Vec3> = out.iter().flat_map(|i| meshes.ranges[i.shape as usize].clone().map(|v| i.model.transform_point3(meshes.vertices[v as usize].position))).collect();
            assert!(points.iter().all(|p| (-0.01..=0.03).contains(&p.y)));
            let long = points.iter().map(|p| if z { p.z } else { p.x }).fold(0.0, f32::max);
            assert!((long - 2.55).abs() < 0.05, "{long}");
        }
    }
}
