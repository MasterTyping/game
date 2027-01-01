//! 순간의 연출. 규칙이 남긴 알림(`Notice`)을 빛과 먼지로 그린다.

use glam::{Mat3, Mat4, Quat, Vec2, Vec3, Vec3Swizzles, Vec4};
use sim::boss::{Hazard, HazardKind, SLAM};
use sim::castle::Place;
use sim::garden::nest;
use sim::rpg::{Bubble, Element, Event, Skill};
use sim::story::FALL;
use sim::{DT, NOTICE_TICKS, World};
use std::f32::consts::{PI, TAU};

use crate::anim;
use crate::forms::{self, pack, tinted};
use crate::devices;
use crate::golem;
use crate::hall::Lamp;
use crate::models::{Rig, hex, instance, lucent, random};
use crate::render::{BLAZE, CRYSTAL, ENERGY, GLOW, Instance, PILLAR, PLAIN, RIBBON, RUNE, SPRITE, TRAIL, VOLUME, HALL, WOOD};
use crate::shapes::Shape::{self, *};

pub const DANGER: u32 = 0xff3a1a;
const GOLD: u32 = 0xffc23f;
/// 보스를 지키는 막.
const GUARD: u32 = 0xcdb8ff;
/// 쓰러지는 보스의 몸이 잇따라 터지는 틱. 소리와 흔들림도 이때를 따른다.
pub const CHAIN: [u32; 4] = [0, 12, 24, 38];

/// 빛 한 조각. `form`은 `forms::pack`이나 `forms::tinted`가 만든 값이다.
pub fn light(out: &mut Vec<Instance>, shape: Shape, at: Vec3, rot: Quat, size: Vec3, (color, strength): (Vec3, f32), (material, form): (u32, u32)) {
    if strength > 0.0 {
        out.push(Instance { form, ..instance(shape, at, rot, size, color.extend(strength), material) });
    }
}

/// 카메라를 보는 그림. `roll`은 0~1이고 무늬도 바꾼다.
pub fn sprite(out: &mut Vec<Instance>, at: Vec3, size: f32, glow: (Vec3, f32), (kind, roll, part): (u32, f32, f32)) {
    light(out, Box, at, Quat::IDENTITY, Vec3::splat(size), glow, (SPRITE, tinted(kind, (roll * 256.0) as u32, part)));
}

/// 바닥에 눕힌 그림.
pub fn floor(out: &mut Vec<Instance>, at: Vec3, wide: f32, glow: (Vec3, f32), (kind, part): (u32, f32)) {
    light(out, Box, at, Quat::IDENTITY, Vec3::new(wide, 0.01, wide), glow, (RUNE, tinted(kind, 0, part)));
}

/// 부피로 그리는 힘의 종류. 셰이더의 `volume`과 같아야 한다.
#[derive(Clone, Copy)]
pub enum Bulk {
    Twister,
    /// 바닥을 훑는 물결. 앞은 +x다.
    Surge,
    /// x를 따라 뻗은 빛줄기.
    Beam,
    /// 날아가는 것. 앞은 -z다.
    Missile,
    /// 몸을 감아 도는 바람.
    Swirl,
    Cloud,
    /// x를 따라 내리꽂힌 번개.
    Bolt,
    /// 터져 피었다 지는 불덩이.
    Blast,
    /// 빛나지 않는 흙먼지의 덩어리.
    Plume,
    /// 고리로 서서 밀려 나가는 벽.
    Shock,
    /// 가운데를 감아 도는 가는 빛의 활.
    Orbit,
}

/// 부피의 결과 빛깔.
#[derive(Clone, Copy)]
pub enum Style {
    Of(Element),
    Tint(Vec3),
    Rainbow,
}

impl Style {
    /// 셰이더에 넘길 빛깔과 `Instance::form`.
    fn dye(self, kind: u32, seed: u32, part: f32) -> (Vec3, u32) {
        match self {
            Style::Of(element) => (Vec3::ONE, pack(Some(element), kind, seed, part)),
            Style::Tint(color) => (color, tinted(kind, seed, part)),
            Style::Rainbow => (Vec3::ONE, 6 | pack(None, kind, seed, part)),
        }
    }
}

/// `size`는 상자의 크기다. `part`의 뜻은 종류마다 다르다.
pub fn bulk(out: &mut Vec<Instance>, (kind, style): (Bulk, Style), at: Vec3, rot: Quat, size: Vec3, strength: f32, (seed, part): (u32, f32)) {
    let (color, form) = style.dye(kind as u32, seed, part);
    if size.min_element() > 0.01 {
        light(out, Box, at, rot, size, (color, strength), (VOLUME, form));
    }
}

/// 원소의 덩어리. `size`는 반지름이고 꼬리는 `way`의 반대쪽으로 끌린다. `hollow`가 1이면 가운데가 비어 속의 물건이 보인다.
pub fn missile(out: &mut Vec<Instance>, style: Style, at: Vec3, way: Vec3, size: f32, (seed, hollow): (u32, f32)) {
    let way = way.normalize_or(Vec3::NEG_Z);
    let (wide, long) = (size / 0.3, size / 0.3 * 1.7);
    bulk(out, (Bulk::Missile, style), at - way * (long - wide) / 2.0, Quat::from_rotation_arc(Vec3::NEG_Z, way), Vec3::new(wide, wide, long), 1.0, (seed, hollow));
}

/// 두 점을 잇는 빛줄기. 겉의 반지름이 `radius`다.
pub fn beam(out: &mut Vec<Instance>, from: Vec3, to: Vec3, radius: f32, style: Style, strength: f32) {
    streak(out, (Bulk::Beam, style), from, to, radius, (strength, 0.0));
}

/// 두 점을 잇는 빛줄기나 번개. `part`는 번개의 모습이다. 0은 내리친 것, 0.5는 치기 전의 잔불꽃, 1은 끝이 스러지는 것이다. 빛줄기는 1이 검은 연기가 감싼 빛, 0이 맑은 빛이다. 물이면 0.5까지가 물줄기이고, 앞 토막들의 길이를 32m로 나눈 값이다.
pub fn streak(out: &mut Vec<Instance>, kind: (Bulk, Style), from: Vec3, to: Vec3, radius: f32, (strength, part): (f32, f32)) {
    let way = to - from;
    let wide = radius * 3.4;
    bulk(out, kind, (from + to) / 2.0, Quat::from_rotation_arc(Vec3::X, way.normalize_or(Vec3::X)), Vec3::new(way.length(), wide, wide), strength, (0, part));
}

/// 위험한 것이 지나갈 바닥의 띠. 바닥에 놓인 `from`에서 `way`로 `long`만큼이고 `half`가 맞는 반폭이다. `near`만큼 차오른다.
pub fn lane(out: &mut Vec<Instance>, from: Vec3, way: Vec3, (long, half): (f32, f32), glow: (Vec3, f32), near: f32) {
    let turn = Quat::from_rotation_y((-way.z).atan2(way.x));
    light(out, Box, from + Vec3::Y * 0.085 + turn * Vec3::X * long / 2.0, turn, Vec3::new(long, 0.01, half * 2.0), glow, (RUNE, tinted(8, 0, near)));
}

/// 둥글게 휜 바닥의 띠. `middle`을 가운데로 반지름 `radius`를 따라 `from`에서 `to`까지고 `half`가 맞는 반폭이다. `arrow`면 가는 쪽을 알린다.
pub fn bend(out: &mut Vec<Instance>, middle: Vec3, (radius, half): (f32, f32), [from, to]: [f32; 2], arrow: bool) {
    let count = ((to - from).abs() * radius / 1.6).ceil();
    let slice = (to - from) / count;
    // 토막의 네모가 휜 띠의 안쪽 모서리까지 덮게 한다.
    let size = Vec3::new(half * 2.0 + radius * (1.0 - (slice / 2.0).cos()) * 4.0, 0.01, 2.0 * (radius + half) * (slice / 2.0).tan().abs());
    for n in 0..count as u32 {
        let turn = Quat::from_rotation_y(from + slice * (n as f32 + 0.5));
        // 갈매기가 토막의 이음매에서 끊기지 않게 지나온 길이를 넘긴다. 1.9는 셰이더의 갈매기 간격이다.
        let gone = (n as f32 + 0.5) * slice.abs() * radius / 1.9;
        let seed = if !arrow { 0 } else if slice > 0.0 { 1 } else { 2 };
        let shape = Vec3::new(radius, slice.abs() / 2.0, half);
        light(out, Box, middle + turn * Vec3::X * radius + Vec3::Y * 0.085, turn, size, (shape, 1.0), (RUNE, tinted(11, seed, gone.fract())));
    }
}

/// 달아오르는 네모난 바닥. 테두리까지가 맞는 자리고 `near`만큼 달아오른다.
pub fn slab(out: &mut Vec<Instance>, at: Vec3, size: Vec3, near: f32) {
    light(out, Box, at + Vec3::Y * 0.085, Quat::IDENTITY, size.with_y(0.01), (hex(DANGER), 1.0), (RUNE, tinted(10, 0, near)));
}

/// 줄지어 타는 불. `half`는 줄의 반쪽이고 `strength`가 1이면 2m쯤 솟는다.
pub fn fire(out: &mut Vec<Instance>, foot: Vec3, half: Vec3, strength: f32, seed: u32) {
    if strength > 0.02 {
        let model = Mat4::from_cols(Vec4::Y, Vec4::Y * 2.0, half.extend(0.0), foot.extend(1.0));
        out.push(Instance { model, color: Vec4::splat(strength), material: BLAZE, shape: Box as u32, bones: 0, form: pack(None, 1, seed, 0.0) });
    }
}

/// 한 무더기의 불. `at`은 불의 밑동이고 `size`의 8할쯤 솟는다. 위에서 내려다보아도 눈을 향한다.
pub fn flame(out: &mut Vec<Instance>, at: Vec3, size: f32, strength: f32, seed: u32) {
    sprite(out, at + Vec3::Y * size * 0.36, size, (Vec3::ONE, strength), (14, random(seed), 0.0));
}

/// 불 밑의 숯. `round`면 둥글다.
pub fn embers(out: &mut Vec<Instance>, at: Vec3, wide: f32, strength: f32, round: bool) {
    light(out, Box, at, Quat::IDENTITY, Vec3::new(wide, 0.01, wide), (Vec3::ONE, strength), (RUNE, tinted(13, round as u32, 0.0)));
}

/// 곧 무너질 땅. `at`은 윗면의 가운데다. 고리의 한 토막이면 `far`가 고리의 가운데까지의 거리라 이웃의 땅은 물들이지 않고, 네모난 판이면 0이다.
pub fn doom(out: &mut Vec<Instance>, at: Vec3, turn: Quat, half: Vec3, far: f32) {
    let slice = (half.z / (far + half.x)).atan();
    light(out, Box, at + Vec3::Y * 0.06, turn, (half * 2.0).with_y(0.01), (Vec3::new(far, slice, 0.0), 1.0), (RUNE, tinted(12, 0, 0.0)));
}

/// 무너질 돌바닥. 붉은 빛 없이, `part`(0~1)가 커질수록 검은 틈이 벌어지고 틈마다 돌가루가 인다.
pub fn crack(out: &mut Vec<Instance>, at: Vec3, turn: Quat, half: Vec3, far: f32, part: f32) {
    if part <= 0.0 {
        return;
    }
    let slice = (half.z / (far + half.x)).atan();
    light(out, Box, at + Vec3::Y * 0.09, turn, (half * 2.0).with_y(0.01), (Vec3::new(far, slice, part), 1.0), (RUNE, tinted(12, 0, 0.0)));
    for i in 0..5u32 {
        let seed = (at.x * 13.0 + at.z * 7.0) as i32 as u32 ^ i * 977;
        let life = (part * 5.0 + random(seed)).fract();
        let round = seed.wrapping_add((part * 5.0 + random(seed)) as u32 * 31);
        let spot = Vec3::new((random(round + 1) - 0.5) * 1.8 * half.x, 0.1 + life * 0.9, (random(round + 2) - 0.5) * 1.3 * half.z);
        puff(out, at + turn * spot, 0.9 + 1.1 * part, hex(0x6a645a), (round, life));
    }
}

/// 땅에서 터지는 흙먼지. 바닥의 `at`에서 `p`(0~1)를 따라 피었다 스러진다.
pub fn burst(out: &mut Vec<Instance>, at: Vec3, size: f32, color: u32, (seed, p): (u32, f32)) {
    if p < 1.0 {
        bulk(out, (Bulk::Plume, Style::Tint(hex(color))), at + Vec3::Y * size * (0.20 + 0.14 * p), Quat::IDENTITY, Vec3::new(1.4, 1.0, 1.4) * size, 0.95, (seed.wrapping_mul(37), p));
    }
}

/// 튀어 오르는 물.
pub fn splash(out: &mut Vec<Instance>, at: Vec3, size: f32, (seed, p): (u32, f32)) {
    if p < 1.0 {
        sprite(out, at + Vec3::Y * size * 0.42, size, (Vec3::ONE, 0.9), (13, random(seed), p));
    }
}

/// 부딪친 자리에서 튀어 식으며 떨어지는 불티. `age`는 튄 뒤의 틱이다.
pub fn sparks(out: &mut Vec<Instance>, at: Vec3, age: f32, (count, speed): (u32, f32), seed: u32) {
    let s = age * DT;
    for i in 0..count {
        let pick = |n: u32| random(seed.wrapping_mul(61).wrapping_add(i * 11 + n));
        let left = 1.0 - s / (0.3 + 0.5 * pick(0));
        let way = Quat::from_rotation_y((i as f32 + pick(1)) * TAU / count as f32) * Vec3::new(1.0, 0.4 + 1.8 * pick(2), 0.0).normalize();
        let vel = way * speed * (0.35 + 0.65 * pick(3)) - Vec3::Y * 9.0 * s;
        let spot = at + (vel + Vec3::Y * 4.5 * s) * s;
        if left > 0.0 && spot.y > at.y - 0.1 {
            let size = Vec3::new(0.02, (vel.length() * 0.045).max(0.05), 0.02) * left.sqrt();
            let color = Vec3::new(2.2, 0.5, 0.06).lerp(Vec3::new(4.5, 3.0, 1.4), left);
            out.push(instance(Box, spot, Quat::from_rotation_arc(Vec3::Y, vel.normalize_or(Vec3::Y)), size, color.extend(1.0), GLOW));
        }
    }
}

/// 부딪친 자리에서 튀는 흙덩이와 돌. 빛나지 않아서 다치는 것과 헷갈리지 않는다.
pub fn rubble(out: &mut Vec<Instance>, at: Vec3, age: f32, (count, size): (u32, f32), color: u32, seed: u32) {
    let (s, left) = (age * DT, 1.0 - age / RUBBLE);
    for i in 0..if left > 0.0 { count } else { 0 } {
        let pick = |n: u32| random(seed.wrapping_mul(89).wrapping_add(i * 17 + n));
        let around = Quat::from_rotation_y((i as f32 + pick(0)) * TAU / count as f32);
        let high = ((2.5 + pick(1) * 4.0) * s - 9.0 * s * s).max(0.0);
        let spot = at + around * Vec3::X * (1.0 + pick(2) * 3.2) * s + Vec3::Y * high;
        let turn = around * Quat::from_rotation_z(pick(3) * 6.0 + age.min(30.0) * 0.25);
        out.push(instance(Rock, spot, turn, Vec3::splat(size * (0.4 + pick(4) * 0.8) * left.min(0.3) / 0.3), (hex(color) * (0.7 + 0.5 * pick(5))).extend(1.0), PLAIN));
    }
}

const RUBBLE: f32 = 44.0;

/// 깨진 막. 둘러싸던 자리에서 유리 조각이 바깥으로 튀어 떨어진다. `at`은 막의 가운데다.
fn sunder(out: &mut Vec<Instance>, at: Vec3, radius: f32, age: f32, seed: u32) {
    const COUNT: u32 = 26;
    let (s, left) = (age * DT, 1.0 - age / RUBBLE);
    for i in 0..if left > 0.0 { COUNT } else { 0 } {
        let pick = |n: u32| random(seed.wrapping_mul(71).wrapping_add(i * 19 + n));
        let around = Quat::from_rotation_y((i as f32 + pick(0)) * TAU * 0.382);
        let way = around * Vec3::new(1.0, pick(1) * 1.8 - 0.6, 0.0).normalize();
        let spot = at + way * (radius + (3.0 + 5.0 * pick(2)) * s) + Vec3::Y * (2.0 * s - 9.0 * s * s);
        let size = (0.16 + 0.24 * pick(3)) * left.min(0.4) / 0.4;
        let turn = around * Quat::from_rotation_z(pick(4) * TAU + age * 0.28) * Quat::from_rotation_x(age * 0.2);
        out.push(instance(Cone, spot, turn, Vec3::new(size, size * 2.6, size * 0.25), hex(GUARD).extend(1.0), GLOW));
    }
}

/// 한 바퀴가 못 되는 일곱 빛깔의 활. `turn`의 xy면에 서고 `from`에서 `to`까지의 각도만 그린다.
pub fn arc(out: &mut Vec<Instance>, at: Vec3, turn: Quat, reach: f32, [from, to]: [f32; 2], strength: f32) {
    let flat = turn * Quat::from_rotation_x(-PI / 2.0);
    let ends = Vec3::new(from.min(to) / TAU, from.max(to) / TAU, 0.76);
    light(out, Box, at, flat, Vec3::new(reach * 2.0, 0.01, reach * 2.0), (ends, strength), (RUNE, tinted(9, 0, 0.0)));
}

pub fn puff(out: &mut Vec<Instance>, at: Vec3, size: f32, color: Vec3, (seed, part): (u32, f32)) {
    sprite(out, at, size * (0.6 + 0.6 * part), (color, (1.0 - part).sqrt()), (11, random(seed), part));
}

/// 열린 문 너머로 보이는 돌 복도. 깊이는 셰이더가 그린다. `turn`의 +z가 앞이고 문틀의 원점에 놓는다.
pub fn hall(out: &mut Vec<Instance>, at: Vec3, turn: Quat, color: Vec3) {
    light(out, Box, at, turn, Vec3::new(2.5, 3.8, 0.02), (color, 1.0), (HALL, tinted(0, 0, 0.0)));
}

/// 몸이나 날아가는 것 뒤로 끌리는 빛. `way`는 나아가는 쪽이다.
pub fn trail(out: &mut Vec<Instance>, at: Vec3, way: Vec3, (wide, long): (f32, f32), glow: (Vec3, f32), seed: u32) {
    let turn = Quat::from_rotation_arc(Vec3::Y, -way.normalize_or(Vec3::NEG_Z));
    light(out, Cone, at + turn * Vec3::Y * long / 2.0, turn, Vec3::new(wide, long, wide), glow, (TRAIL, tinted(0, seed, 0.0)));
}

/// 칼자국 한 토막. 양 끝의 (안쪽, 날 끝) 사이를 잇는다.
fn cut(out: &mut Vec<Instance>, [(hand, tip), (near, end)]: [(Vec3, Vec3); 2], form: u32, strength: f32) {
    let along = end - tip;
    let across = (tip - hand + end - near) / 2.0;
    let thin = along.cross(across).normalize_or(Vec3::Y) * 0.002;
    let middle = (tip + end - across) / 2.0;
    // 안쪽이 날 끝보다 좁은 만큼을 셰이더가 잘라, 이웃한 토막과 겹치지도 벌어지지도 않게 한다.
    let narrow = ((end - near - tip + hand).dot(along) / along.length_squared()).clamp(-3.0, 3.0);
    let wide = 1.04 + (-narrow).max(0.0);
    let model = Mat4::from_cols((along * wide).extend(0.0), across.extend(0.0), thin.extend(0.0), middle.extend(1.0));
    out.push(Instance { model, color: Vec4::new(narrow, wide, 0.0, strength), material: TRAIL, shape: Box as u32, bones: 0, form });
}

/// 휘두른 무기가 가르고 간 자취. `path`는 `Animator::marks`의 것이고, 뒤에서 `skip`만큼은 아직 지나지 않았고 `life`틱 동안 남는다.
/// `magic`이면 쇳빛 칼자국이 아니라 지팡이 머리가 끄는 옅은 빛의 자락이다.
pub fn slash(out: &mut Vec<Instance>, path: &[(Vec3, Vec3, f32)], (skip, life): (f32, f32), element: Option<Element>, magic: bool) {
    let form = match element {
        None if !magic => tinted(1, 0, 0.0),
        _ => pack(element.or(Some(Element::Wind)), 1, 0, 0.0),
    };
    let long = anim::PATH as f32 * life;
    // 틱마다 꺾인 데를 둥글게 편다. 양 끝은 무기에 붙어 있다.
    let smooth = |n: usize| {
        let r = n.min(path.len() - 1 - n).min(anim::PATH / 2);
        let sum = path[n - r..=n + r].iter().fold((Vec3::ZERO, Vec3::ZERO), |sum, m| (sum.0 + m.0, sum.1 + m.1));
        (sum.0 / (2 * r + 1) as f32, sum.1 / (2 * r + 1) as f32)
    };
    for (n, w) in path.windows(2).enumerate() {
        let hot = w[1].2;
        if hot < 0.02 {
            continue;
        }
        let ((hand, tip), (near, end)) = (smooth(n), smooth(n + 1));
        let age = ((path.len() - 2 - n) as f32 - skip) / long;
        let (hand, near) = if magic { (tip.lerp(hand, 0.5), end.lerp(near, 0.5)) } else { (hand, near) };
        let along = end - tip;
        // 빠르게 지나간 데만 남는다.
        let strength = hot * ((along.length() * anim::PATH as f32 - 0.05) / 0.25).clamp(0.0, 1.0) * if magic { 0.5 } else { 1.0 };
        if !(0.0..1.0).contains(&age) || strength < 0.02 {
            continue;
        }
        cut(out, [(hand, tip), (near, end)], form | ((age * 65535.0) as u32) << 16 | (long as u32).min(255) << 8, strength);
        let (tip, earth) = (w[0].1, element == Some(Element::Earth));
        // 날에서 떨어져 나온 부스러기.
        let pick = |k: u32| random((tip.x * 911.0 + tip.z * 577.0 + tip.y * 313.0) as i32 as u32 ^ k * 7919);
        if magic || element.is_none() || element == Some(Element::Wind) || pick(0) > if earth { 0.5 } else { 0.24 } {
            continue;
        }
        let (shape, material, color, fall) = match element {
            Some(Element::Fire) => (Box, GLOW, Vec3::new(3.6, 1.0, 0.12), 0.5),
            Some(Element::Water) => (Ball, GLOW, hex(0x8fc8e8), -1.6),
            _ => (Rock, PLAIN, hex(0x8f7657) * (0.7 + 0.6 * pick(7)), -1.6),
        };
        let s = age * life * DT;
        let drift = along.normalize_or_zero() * 2.0 * pick(1) + Vec3::new(pick(2) - 0.5, pick(3) - 0.3, pick(4) - 0.5) * 2.0;
        let at = tip + drift * s + Vec3::Y * fall * s * s * 6.0;
        let size = (0.010 + 0.022 * pick(5)) * if earth { 2.2 } else { 1.0 } * (1.0 - age) * strength;
        out.push(instance(shape, at, Quat::from_rotation_z(pick(6) * 6.0 + age * 4.0), Vec3::splat(size), color.extend(1.0), material));
    }
}

/// 내리찍거나 떨어져 내린 자리에서 낮게 퍼지는 먼지와 튀는 불티.
pub fn slam(out: &mut Vec<Instance>, at: Vec3, size: f32, age: f32) {
    let seed = (at.x * 37.0 + at.z * 91.0) as i32 as u32;
    // 온몸으로 내려찍은 먼지는 충격의 고리가 지나간 뒤에 솟는다.
    let late = age - if size > 1.5 { 7.0 } else { 0.0 };
    let p = late / 24.0;
    for k in 0..if (0.0..1.0).contains(&p) { 10 } else { 0 } {
        let way = Quat::from_rotation_y((k as f32 + random(seed.wrapping_add(k)) * 0.6) * TAU / 10.0) * Vec3::X;
        let far = size * (0.3 + 0.9 * (1.0 - (1.0 - p).powi(3)));
        puff(out, at + way * far + Vec3::Y * (0.12 + 0.2 * p), size * 0.8, hex(0x9a958e), (seed.wrapping_add(k), p));
    }
    let first = out.len();
    sparks(out, at + Vec3::Y * 0.05, age, ((16.0 * size) as u32, 4.0), seed);
    // 발밑에서는 가까이 보이므로 꼬리를 가늘게 뽑고, 하얗게 튀어 검붉게 식힌다.
    for (k, spark) in out[first..].iter_mut().enumerate() {
        let pick = random(seed.wrapping_add(k as u32 * 5));
        let cool = (age / (8.0 + 16.0 * pick)).min(1.0);
        spark.shape = Cone as u32;
        spark.model *= Mat4::from_quat(Quat::from_rotation_x(PI)) * Mat4::from_scale(Vec3::new(0.45, 0.6 + 1.6 * pick, 0.45));
        spark.color = Vec3::new(4.0, 1.9, 0.5).lerp(Vec3::new(0.9, 0.09, 0.01), cool.sqrt()).extend(1.0);
    }
    rubble(out, at, age, (6, 0.10 * size), GRIT, seed);
    if size > 1.5 {
        // 온몸으로 내려찍은 것이다. 고리의 끝이 맞는 데까지다.
        let run = |ticks: f32| Some(age / ticks).filter(|p| *p < 1.0);
        ring(out, at + Vec3::Y * 0.05, sim::POUND_RADIUS * 2.0, 0xffdca8, run(26.0));
        impact(out, at - Vec3::Y * 0.3, 2.4, 0xffb060, run(9.0), seed);
        rubble(out, at, age, (12, 0.22), GRIT, seed ^ 9);
        // 흙은 둘레에서만 솟아 몸을 가리지 않는다.
        for k in 0..if late >= 0.0 { 5 } else { 0 } {
            let way = Quat::from_rotation_y((k as f32 + random(seed + k) * 0.5) * TAU / 5.0) * Vec3::X;
            burst(out, at + way * (2.0 + 0.9 * (late / 34.0).min(1.0)), 1.1, GRIT, (seed + k, late / 34.0));
        }
    }
}

/// 몸이 땅과 벽과 허공을 밀거나 고리에 닿은 자취.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Step {
    /// 땅을 박차거나 미끄러진다.
    Hop,
    Land,
    /// 허공을 딛는다.
    Flip,
    /// 벽을 찬다.
    Wall,
    /// 갈고리가 고리를 문다.
    Latch,
    /// 고리에 닿아 튀어 오른다.
    Swing,
}

/// 되풀이되는 동작이라 작게 피고 곧 진다. `size`는 세기(0~1)다.
pub fn step(out: &mut Vec<Instance>, (kind, at, size, age): (Step, Vec3, f32, f32)) {
    let seed = (at.x * 53.0 + at.z * 71.0) as i32 as u32;
    let run = |ticks: f32| Some(age / ticks).filter(|p| *p < 1.0);
    let mut dust = |count: u32, wide: f32, high: f32| {
        let Some(p) = run(20.0) else { return };
        for k in 0..count {
            let way = Quat::from_rotation_y((k as f32 + random(seed + k) * 0.7) * TAU / count as f32) * Vec3::X;
            puff(out, at + way * wide * (0.35 + 0.65 * p.sqrt()) + Vec3::Y * (0.1 + high * p), 0.4 + 0.45 * size, hex(0xc9bda6), (seed + k, p));
        }
    };
    match kind {
        Step::Hop => dust(5, 0.55, 0.15),
        Step::Land => dust(6, 0.5 + size, 0.2),
        Step::Flip => ring(out, at, 1.6, 0xa8ecff, run(16.0)),
        Step::Wall => {
            dust(6, 0.9, 0.6);
            rubble(out, at, age, (5, 0.10), GRIT, seed);
        }
        Step::Latch => {
            // 겨눈 고리의 테두리 밖까지 번져야 물린 줄 안다.
            impact(out, at, 4.4, 0xfff0c0, run(12.0), seed);
            sparks(out, at, age, (12, 7.0), seed);
        }
        Step::Swing => {
            impact(out, at, 1.6, GOLD, run(14.0), seed);
            sparks(out, at, age, (6, 3.5), seed);
        }
    }
}

/// 앞날이 활처럼 휜 검기 한 장. `turn`의 +x가 나아가는 쪽이고 xy면에 눕는다. `reach`는 반폭, `curl`은 반각이고 몸은 뒤로 `thick`만큼 끌린다.
fn crescent(out: &mut Vec<Instance>, element: Option<Element>, at: Vec3, turn: Quat, [reach, curl, thick]: [f32; 3], strength: f32) {
    const PARTS: i32 = 10;
    // 가장 두꺼운 데. 한쪽으로 치우쳐야 양쪽 결이 거울처럼 맞서지 않는다.
    const PEAK: i32 = 4;
    let bow = reach / curl.min(PI / 2.0).sin();
    let rim = |n: f32| {
        let a = 2.0 * n / PARTS as f32 - 1.0;
        let way = Vec3::new((a * curl).cos(), (a * curl).sin(), 0.0);
        let tip = way * bow - Vec3::X * bow;
        let hand = tip - (way + Vec3::X).normalize_or(Vec3::Y) * thick * (1.0 - 0.7 * a.abs());
        (at + turn * hand, at + turn * tip)
    };
    for n in 0..PARTS {
        // 셰이더는 나이를 먹은 데부터 안쪽을 걷는다. 이웃한 토막의 나이를 이어, 결이 끊기지 않게 한다.
        let (step, side) = if n < PEAK { (PEAK - 1 - n, PEAK) } else { (n - PEAK, PARTS - PEAK) };
        // 토막 사이로 바닥이 실금처럼 비치지 않게 조금 겹친다.
        let (from, to) = (rim(n as f32 - 0.02), rim(n as f32 + 1.02));
        let ends = if n < PEAK { [from, to] } else { [to, from] };
        let long = side as f32 * 1.6;
        cut(out, ends, pack(element, 1, long as u32, step as f32 / long), strength);
    }
}

/// 1P가 베어 날리는 검기. `birth`는 떠난 틱이라 벨 때마다 기울기가 다르고, `left`는 스러지기까지 남은 정도다.
pub fn wave(out: &mut Vec<Instance>, bubble: &Bubble, at: Vec3, way: Vec3, birth: u32, age: f32, left: f32) {
    let way = way.normalize_or(Vec3::NEG_Z);
    let element = bubble.element;
    let (hops, seeks) = (element.is_none() && bubble.bounces > 0, element.is_none() && bubble.homing > 0.0);
    let small = if bubble.count > 1 || seeks { 0.8 } else { 1.0 };
    let grown = (0.3 + age / 5.0).min(1.0);
    // 맞는 넓이보다 넓어 보이지 않게 한다.
    let reach = (0.35 + bubble.radius * 1.2) * small * grown;
    let side = way.cross(Vec3::Y).normalize_or(Vec3::X);
    let flat = Quat::from_mat3(&Mat3::from_cols(way, side, way.cross(side)));
    let roll = (random(birth) - 0.5) * 2.0 + if birth % 2 == 0 { 0.35 } else { -0.35 };
    // 뒤에서 보아도 활이 보이게 앞날을 조금 든다.
    let turn = Quat::from_axis_angle(way, roll) * flat * Quat::from_rotation_y(0.45);
    let thick = 0.95 * reach * (0.35 + 0.65 * left);
    let blade = |out: &mut Vec<Instance>, back: f32, turn: Quat, size: [f32; 3], strength: f32| crescent(out, element, at - way * back, turn, size, 1.8 * strength * left);
    match element {
        // 도는 두 날이 벽을 되튄다.
        None if hops => (0..2).for_each(|n| {
            let turn = turn * Quat::from_rotation_z(age * 0.45 + n as f32 * PI);
            crescent(out, element, at + turn * Vec3::X * reach * 0.75, turn, [reach * 0.75, 1.2, thick * 0.8], 1.8 * left);
        }),
        None if seeks => blade(out, 0.0, turn * Quat::from_rotation_x(age * 0.22), [reach, 1.9, thick * 0.8], 1.0),
        None => blade(out, 0.0, turn, [reach, 1.05, thick], 1.0),
        Some(Element::Wind) => (0..3).for_each(|n| {
            let n = n as f32;
            blade(out, n * 0.35 * grown, turn * Quat::from_rotation_x((n - 1.0) * 0.32), [reach * (1.0 - 0.14 * n), 0.9, thick * 0.55], 1.0 - 0.2 * n);
        }),
        Some(Element::Earth) => (0..2).for_each(|n| blade(out, n as f32 * 0.22, turn * Quat::from_rotation_x(n as f32 * 0.22 - 0.11), [reach, 1.15, thick * 1.15], 1.0)),
        Some(_) => blade(out, 0.0, turn, [reach, 1.05, thick * 1.2], 1.0),
    }
    let color = hex(forms::color(element));
    // 밝은 돌바닥에서도 날이 묻히지 않게 짙은 빛무리를 받친다. 바닥에 닿으면 곧은 금으로 잘려 보인다.
    sprite(out, at, (reach * 1.9).min(1.6), (color * color, 0.55 * left), (0, 0.0, 0.0));
    // 날의 뒤로 찢겨 끌리는 결.
    for n in 0..3 {
        let pick = |k: u32| random(birth.wrapping_mul(41).wrapping_add(n * 13 + k));
        let from = at + turn * Vec3::Y * reach * (pick(0) * 1.7 - 0.85) - way * reach * 0.5;
        trail(out, from, way, (0.07, (0.5 + 0.9 * pick(1)) * grown), (color, 0.75 * left), n * 71);
    }
    for n in 0..if element.is_some() { 6 } else { 0 } {
        // 부스러기는 뒤로 흘러 처지며 되풀이된다.
        let clock = age / 14.0 + n as f32 / 6.0;
        let (life, pick) = (clock.fract(), |k: u32| random(birth.wrapping_add(clock as u32 * 31 + n * 17 + k)));
        let spot = at + turn * Vec3::Y * reach * (pick(0) * 1.6 - 0.8) - way * (reach * 0.5 + life * 1.3);
        let shown = (life * PI).sin() * left;
        match element {
            Some(Element::Fire) if n % 2 == 0 => sprite(out, spot, reach * 0.9, (Vec3::ONE, 0.8 * shown), (4, pick(1), 0.0)),
            Some(Element::Fire) => sprite(out, spot + Vec3::Y * life * 0.4, 0.22, (hex(0xff8a3a), shown), (1, pick(1), 0.0)),
            Some(Element::Water) => sprite(out, spot - Vec3::Y * life * life * 0.7, 0.10 + 0.12 * pick(1), (Vec3::ONE, shown.sqrt()), (5, 0.5, 0.0)),
            Some(Element::Earth) if n % 2 == 0 => puff(out, spot, 0.9, hex(0x9a8a70), (n, life)),
            Some(Element::Earth) => out.push(instance(Rock, spot - Vec3::Y * life * life * 0.6, Quat::from_rotation_z(age * 0.2 + pick(2) * 6.0), Vec3::splat(0.10 + 0.16 * pick(3)) * shown.sqrt(), hex(0x6a5a4c).extend(1.0), PLAIN)),
            _ => {}
        }
    }
}

/// 원소 없는 마법의 빛깔.
const AZURE: u32 = 0x49cfe6;

fn magic(element: Option<Element>) -> Style {
    element.map_or(Style::Tint(hex(AZURE)), Style::Of)
}

/// 2P의 지팡이가 쏘는 마법. 빛의 탄이 도는 글자 고리를 두르고 꼬리를 끈다.
pub fn spell(out: &mut Vec<Instance>, bubble: &Bubble, at: Vec3, way: Vec3, size: f32, age: f32, left: f32) {
    let style = magic(bubble.element);
    let size = if bubble.count > 1 { size * 0.8 } else { size };
    comet(out, style, at, way, size, age);
    let turn = Quat::from_rotation_arc(Vec3::Y, way.normalize_or(Vec3::NEG_Z)) * Quat::from_rotation_y(age * 0.12);
    let (color, form) = style.dye(0, 0, 0.0);
    let wide = (size * 1.25).min(2.2);
    light(out, Box, at, turn, Vec3::new(wide, 0.01, wide), (color, left), (RUNE, form));
    if bubble.homing > 0.0 {
        // 따라가는 탄은 둘레를 도는 불티를 거느린다.
        for n in 0..4 {
            let turn = Quat::from_rotation_arc(Vec3::NEG_Z, way.normalize_or(Vec3::NEG_Z)) * Quat::from_rotation_z(age * 0.35 + n as f32 * TAU / 4.0);
            let (color, form) = style.dye(1, 0, 0.0);
            light(out, Box, at + turn * Vec3::new(size * 0.8, 0.0, 0.1), Quat::IDENTITY, Vec3::splat(0.3), (color, left), (SPRITE, form));
        }
    }
}

/// 마법이 지팡이 머리를 떠나거나 터지는 순간 펼쳐지는 진. `way`를 보고 선다. `p`(0~1)를 따라 퍼지며 스러진다.
pub fn rite(out: &mut Vec<Instance>, element: Option<Element>, at: Vec3, way: Vec3, strength: f32, p: f32) {
    let (color, form) = magic(element).dye(0, 0, p * 0.4);
    let wide = 0.5 + 0.7 * p.sqrt();
    light(out, Box, at, Quat::from_rotation_arc(Vec3::Y, way.normalize_or(Vec3::NEG_Z)), Vec3::new(wide, 0.01, wide), (color, strength * (1.0 - p)), (RUNE, form));
}

/// 마법의 덩어리와 빛무리와 꼬리.
fn comet(out: &mut Vec<Instance>, style: Style, at: Vec3, way: Vec3, size: f32, age: f32) {
    let grown = (age / 10.0).min(1.0);
    let (color, form) = style.dye(0, 0, 0.0);
    light(out, Box, at, Quat::IDENTITY, Vec3::splat((size * 2.0).min(1.4)), (color, 0.7), (SPRITE, form));
    let turn = Quat::from_rotation_arc(Vec3::NEG_Z, way.normalize_or(Vec3::NEG_Z));
    // 빛과 바람은 덩어리의 꼬리가 조각조각 떨어져 보여, 심지만 얇게 감싸고 빛줄기를 끈다.
    let (earth, light_only) = (matches!(style, Style::Of(Element::Earth)), matches!(style, Style::Tint(_) | Style::Of(Element::Wind)));
    let wide = size * if light_only { 0.8 } else { 1.25 };
    // 큰 탄의 꼬리가 화면을 가리지 않게 한다.
    let long = wide + if light_only { 0.0 } else { (size * 1.5).min(1.6) * grown };
    // 돌은 속이 보이게 가운데를 비운다.
    let hollow = if earth || light_only { 0.9 } else { 0.0 };
    bulk(out, (Bulk::Missile, style), at + turn * Vec3::Z * (long - wide) / 2.0, turn, Vec3::new(wide, wide, long), 1.0, (0, hollow));
    bulk(out, (Bulk::Orbit, style), at, turn, Vec3::splat((size * 1.1).min(2.5)), grown, (0, 0.0));
    if !earth {
        // 밝은 바닥 위에서도 읽히는 흰 심지.
        let core = if let Style::Of(element) = style { hex(forms::color(Some(element))) } else { color };
        out.push(instance(Ball, at, Quat::IDENTITY, Vec3::splat(size * 0.42), (core.lerp(Vec3::ONE, 0.15) * 1.9).extend(1.0), GLOW));
        for (n, wide, long) in [(0, 0.75, 4.0), (1, 0.4, 5.5)] {
            trail(out, at - way.normalize_or_zero() * size * 0.2, way, (size * wide, (size * long).min(3.6) * grown), (core, 1.4), n * 37);
        }
    }
}

/// 쏜 것이 맞거나 다한 자리. 검기는 짧게 그어지는 칼자국과 불티로, 마법은 터지는 빛과 퍼지는 진으로 끝난다.
fn spent(out: &mut Vec<Instance>, who: usize, element: Option<Element>, at: Vec3, radius: f32, age: f32, seed: u32) {
    let p = age / 14.0;
    if p >= 1.0 {
        return;
    }
    let size = 0.7 + radius;
    if who == 0 {
        for n in 0..2 {
            let turn = Quat::from_rotation_y(random(seed) * TAU) * Quat::from_rotation_x(0.7 - 1.4 * n as f32);
            crescent(out, element, at, turn, [size * (0.7 + 0.5 * p.sqrt()), 0.5, size * 0.3 * (1.0 - p)], (1.0 - p).powi(2));
        }
        sprite(out, at, size * 1.3, (hex(forms::color(element)), (1.0 - p).sqrt()), (10, random(seed), p));
        let first = out.len();
        sparks(out, at, age, (7, 5.0), seed);
        out[first..].iter_mut().filter(|_| element.is_some()).for_each(|s| s.color = (hex(forms::color(element)) * 2.2).extend(1.0));
        return;
    }
    let style = magic(element);
    let mut picture = |at: Vec3, size: f32, strength: f32, kind: u32| {
        let (color, form) = style.dye(kind, seed & 255, p);
        light(out, Box, at, Quat::IDENTITY, Vec3::splat(size), (color, strength), (SPRITE, form));
    };
    picture(at, size * 2.4, 0.9 * (1.0 - p).powi(2), 0);
    for n in 0..8 {
        let pick = |k: u32| random(seed.wrapping_mul(61).wrapping_add(n * 11 + k));
        let way = Quat::from_rotation_y((n as f32 + pick(0)) * TAU / 8.0) * Vec3::new(1.0, pick(1) * 2.0 - 0.8, 0.0).normalize();
        picture(at + way * size * (0.3 + 0.9 * (1.0 - (1.0 - p).powi(2))), 0.2 + 0.15 * pick(2), 1.0 - p, 1);
    }
    rite(out, element, at, Vec3::Y, 1.0, p);
}

/// 빛나는 것이 둘레의 돌과 사람을 비추는 빛. 그림과 부피는 스스로 밝을 뿐이라, 이것이 없으면 허공에 붙인 종이로 보인다.
pub fn lamp(i: &Instance) -> Option<Lamp> {
    const MISSILE: u32 = Bulk::Missile as u32;
    const BLAST: u32 = Bulk::Blast as u32;
    const BEAM: u32 = Bulk::Beam as u32;
    if i.material != VOLUME {
        return None;
    }
    let (size, part) = (i.model.y_axis.truncate().length(), (i.form >> 16) as f32 / 65535.0);
    let (at, power) = match i.form >> 4 & 15 {
        MISSILE => (Vec3::ZERO, 3.5 * size),
        BLAST => (Vec3::ZERO, 9.0 * size * (1.0 - part).powi(3)),
        // 빛줄기는 닿은 자리를 비춘다.
        BEAM => (Vec3::X * 0.47, 2.4 * size),
        _ => return None,
    };
    let color = match i.form & 15 {
        1 => hex(forms::color(Some(Element::Earth))),
        2 => hex(forms::color(Some(Element::Wind))),
        3 => hex(forms::color(Some(Element::Fire))),
        4 => hex(forms::color(Some(Element::Water))),
        5 => i.color.truncate(),
        _ => Vec3::ONE,
    };
    let radius = (3.0 + size * 2.2).min(14.0);
    Some(Lamp { at: i.model.transform_point3(at), radius, color: color * power * i.color.w.min(1.0), seed: 0.0 })
}

/// 겨눈 자리의 낙인. 어느 쪽에서 보아도 둥글다.
pub fn ringed(out: &mut Vec<Instance>, at: Vec3, size: f32, color: Vec3) {
    sprite(out, at, size, (color, 1.0), (8, 0.0, 0.0));
}

/// `turn`의 위쪽을 축으로 감아 도는 바람 자락.
pub fn swirl(out: &mut Vec<Instance>, middle: Vec3, turn: Quat, radius: f32, long: f32, power: f32) {
    light(out, Cylinder, middle, turn, Vec3::new(radius * 2.0, long, radius * 2.0), (Vec3::ONE, power), (RIBBON, pack(Some(Element::Wind), 3, 0, 0.0)));
}

/// 치솟는 바람기둥.
pub fn gale(out: &mut Vec<Instance>, foot: Vec3, radius: f32, height: f32) {
    let middle = foot + Vec3::Y * height / 2.0;
    let color = hex(0xbff4ff);
    for (n, wide) in [2.0, 1.2].into_iter().enumerate() {
        let size = Vec3::new(radius * wide, height, radius * wide);
        light(out, Cylinder, middle, Quat::from_rotation_y(n as f32), size, (color, 0.8), (PILLAR, tinted(1, 0, 0.0)));
    }
    swirl(out, middle, Quat::IDENTITY, radius * 0.85, height, 0.55);
    floor(out, foot + Vec3::Y * 0.1, radius * 2.6, (color, 0.6), (3, 0.0));
}

/// 무언가 떨어질 자리. `near`는 떨어질 때가 가까운 정도다.
pub fn mark(out: &mut Vec<Instance>, spot: Vec3, wide: f32, near: f32) {
    // 강물의 겉(0.07)보다 높아야 잠기지 않는다.
    floor(out, spot + Vec3::Y * 0.09, wide, (hex(DANGER), 1.0), (2, near));
    // 때가 가까울수록 갈라진 틈에서 불씨가 떠오른다.
    let seed = (spot.x * 13.0 + spot.z * 29.0) as i32 as u32;
    for i in 0..4 {
        let luck = |n: u32| random(seed.wrapping_add(i * 9 + n));
        let p = (near * 1.6 + luck(0)).fract();
        let at = spot + Quat::from_rotation_y(luck(1) * TAU + p) * Vec3::X * wide * 0.42 * luck(2).sqrt() + Vec3::Y * (0.1 + p * (0.5 + 0.7 * luck(3)));
        let size = 0.045 * (p * PI).sin() * near.min(1.0);
        if size > 0.004 {
            out.push(instance(Box, at, Quat::from_rotation_z(p * 5.0 + luck(0) * 6.0), Vec3::new(size, size * 1.6, size), Vec4::new(2.6, 0.55, 0.06, 1.0), GLOW));
        }
    }
}

/// 떨어질 자리와 거기까지의 길.
pub fn falling(out: &mut Vec<Instance>, spot: Vec3, wide: f32, height: f32, near: f32) {
    let color = hex(DANGER);
    mark(out, spot, wide, near);
    light(out, Cylinder, spot + Vec3::Y * height / 2.0, Quat::IDENTITY, Vec3::new(wide * 0.8, height, wide * 0.8), (color, 0.22 + 0.30 * near), (PILLAR, tinted(2, 0, 0.0)));
}

/// 상이 든 등롱이 떨어질 자리와 거기까지의 길.
pub fn landing(out: &mut Vec<Instance>, spot: Vec3, height: f32) {
    let color = hex(GOLD);
    floor(out, spot + Vec3::Y * 0.06, 2.6, (color, 1.0), (3, 0.0));
    light(out, Cylinder, spot + Vec3::Y * height / 2.0, Quat::IDENTITY, Vec3::new(1.6, height, 1.6), (color, 0.35), (PILLAR, tinted(2, 0, 0.0)));
}

/// 보스가 만든 위험한 것의 빛과 꼬리, 떨어질 자리. `ground`는 싸우는 바닥의 높이고 `ray`는 빛줄기의 결이다. 몸은 층마다 달라 `models.rs`가 그린다.
pub fn hazard(out: &mut Vec<Instance>, h: &Hazard, at: Vec3, color: Vec3, ray: (Bulk, Style), ground: f32) {
    match h.kind {
        HazardKind::Orb => {
            sprite(out, at, h.size * 4.5, (color, 0.35), (0, 0.0, 0.0));
            bulk(out, (Bulk::Orbit, Style::Tint(color)), at, Quat::IDENTITY, Vec3::splat(h.size * 3.4), 0.8, (0, 0.0));
            if h.vel.y < -1.0 && at.y > ground + 0.5 {
                // 위에서 쏜 공은 떨어질 자리를 바닥에 알린다.
                let left = (at.y - ground - 0.5) / -h.vel.y;
                mark(out, (at + h.vel * left).with_y(ground), h.size * 2.4, 1.0 - left.min(1.0));
            }
        }
        // 고리의 빛이 맞는 폭보다 넓으면 어디를 뛰어야 할지 헷갈린다.
        HazardKind::Ring | HazardKind::Wave => {}
        // 회오리는 `garden.rs`가 자리까지 그린다.
        HazardKind::Twister => {}
        // 타는 바닥은 `heart::isles`가 그린다.
        HazardKind::Flame => {}
        // 솟는 수정 창은 `crystal::spear`가 그린다.
        HazardKind::Beam if h.way.y > 0.0 => {}
        HazardKind::Beam => {
            let way = h.way * h.reach;
            // 다치기 전에는 가는 선이 겨누고 바닥이 차오른다. 켜지면 맞는 굵기 그대로다.
            let near = (h.ticks as f32 / h.wait.max(1) as f32).min(1.0);
            let live = h.ticks >= h.wait;
            lane(out, at.with_y(ground), way, (way.length(), h.size), (hex(DANGER), if live { 0.9 } else { 0.6 + 0.25 * near }), near);
            let settle = 1.25 - 0.25 * (h.ticks.saturating_sub(h.wait) as f32 / 6.0).min(1.0);
            let (radius, glow) = match ray.0 {
                Bulk::Bolt if live => (h.size * settle, (1.0, 0.0)),
                _ if live => (h.size * settle, (1.0, 1.0)),
                // 치기 전의 번개는 희미한 잔불꽃으로만 튄다.
                Bulk::Bolt => (h.size, (0.25 + 0.30 * near, 0.5)),
                _ => (0.03 + 0.05 * near, (0.55 + 0.4 * near, 1.0)),
            };
            streak(out, ray, at, at + way, radius, glow);
            if live && matches!(ray.1, Style::Of(Element::Fire)) {
                fire(out, at + way / 2.0 - Vec3::Y * 0.2, way / 2.0, 0.65, (h.way.y * 9.0) as u32 + h.life);
            }
            if live {
                // 막힌 자리나 끝에서 불티가 튄다.
                let beat = h.ticks % 24;
                sparks(out, at + way, beat as f32, (10, 4.5), h.ticks - beat);
            }
        }
        HazardKind::Rock => {
            let near = (h.ticks as f32 / h.life as f32).min(1.0);
            // 여럿이 한꺼번에 떨어지므로 길까지 비추면 사람이 가려진다. 자리만 알린다.
            mark(out, at, h.size * 2.4, near);
            trail(out, at + Vec3::Y * h.height(), Vec3::NEG_Y, (h.size * 1.5, h.size * 4.0), (color, 0.4), 0);
        }
    }
}

/// 한 틱이 지나 `tick`이 `now`가 되었다. 그대로면 멈춘 길이를 센다. 먼저 멈췄던 것도 남겨, 메뉴를 다시 열 때 지난 일이 되살아나지 않게 한다.
pub fn hold(held: &mut Vec<(u32, u32)>, tick: u32, now: u32) {
    if now != tick {
        // 층을 옮기면 시각이 처음으로 돌아갈 수 있다. 가장 오래 남는 알림보다 먼저 멈춘 것은 쓸 데가 없다.
        held.retain(|h| h.0 <= now && now - h.0 < NOTICE_TICKS * 3);
    } else if let Some((_, ticks)) = held.last_mut().filter(|h| h.0 == tick) {
        *ticks += 1;
    } else {
        held.push((tick, 1));
    }
}

/// 규칙이 알린 일마다 잠깐 피었다 지는 빛. `held`는 규칙이 멈춘 틱들과 그 길이다.
pub fn notices(out: &mut Vec<Instance>, world: &World, held: &[(u32, u32)], t: f32) {
    for (n, notice) in world.notices.iter().enumerate() {
        let still: u32 = held.iter().filter(|h| notice.tick <= h.0).map(|h| h.1).sum();
        let age = (world.tick - notice.tick + still) as f32 + t;
        // 앞선 알림이 먼저 지워져도 그림이 튀지 않게, 함께 지워질 것들 사이의 차례만 센다.
        let n = world.notices[..n].iter().filter(|o| o.tick == notice.tick && o.event.ticks() == notice.event.ticks()).count();
        // 보스를 이겨 얻은 것은 쓰러지는 모습을 다 비춘 다음에 사람에게서 빛난다.
        let won = matches!(notice.event, Event::Learned(_) | Event::LevelUp) && world.notices.iter().any(|n| n.event == Event::Fanfare && n.tick == notice.tick);
        let age = if won { age - FALL as f32 } else { age };
        if age < 0.0 {
            continue;
        }
        let seed = notice.tick.wrapping_mul(31).wrapping_add(n as u32 * 97);
        let at = notice.pos;
        // `ticks`틱 동안 0에서 1로 간다.
        let run = |ticks: f32| Some(age / ticks).filter(|p| *p < 1.0);
        match notice.event {
            Event::Pop(radius) => {
                if let Some(p) = run(20.0) {
                    sprite(out, at, radius * 5.0, (Vec3::ONE, (1.0 - p).sqrt()), (9, random(seed), p));
                }
            }
            Event::Spent { who, radius, element } => spent(out, who, element, at, radius, age, seed),
            Event::Crash(size) => {
                let floor = world.level.floor.as_ref();
                let form = floor.and_then(|f| f.boss.as_ref()).map_or(0, |b| b.form());
                // 너새는 가늘어서 큰 먼지와 고리에는 통째로 묻히고, 솟는 먼지 기둥은 작아도 발을 지운다.
                let thin = size >= SLAM && nest::here(world);
                if !thin {
                    crash(out, at, size, (floor.map_or(Place::Hub, |f| f.place), form), age, seed);
                }
                if size >= SLAM {
                    // 보스의 몸 밑에서 밝은 돌먼지가 밀려 나와 떨어진 무게가 보인다.
                    slam(out, at + Vec3::Y * 0.05, if thin { 1.4 } else { 3.0 }, age);
                    rubble(out, at, age, (14, if thin { 0.2 } else { 0.36 }), GRIT, seed ^ 9);
                    if !thin {
                        ring(out, at + Vec3::Y * 0.1, 8.0, 0xc9b79a, run(30.0));
                    }
                }
            }
            Event::Damage(_) => {
                impact(out, at, 2.5, 0xffb84a, run(14.0), seed);
                sparks(out, at, age, (6, 4.0), seed);
            }
            Event::Guarded => {
                // 막에 튕긴 것이라 불티가 보랏빛이고 섬광이 작다.
                impact(out, at, 1.4, GUARD, run(12.0), seed);
                let first = out.len();
                sparks(out, at, age, (10, 5.5), seed);
                out[first..].iter_mut().for_each(|s| s.color = (hex(GUARD) * 2.2).extend(1.0));
                ring(out, at, 1.8, GUARD, run(16.0));
            }
            // 그렝이는 돌짐째 주저앉는다. 빛이 아니라 돌가루와 돌조각이 튄다.
            Event::Broken | Event::Downed if matches!(world.place(), Place::Keep | Place::Steeple) => cave(out, at - Vec3::Y, age, seed),
            Event::Broken | Event::Downed => {
                impact(out, at, 5.0, 0xffd76a, run(36.0), seed);
                sparks(out, at, age, (30, 9.0), seed);
                ring(out, at, 7.0, GUARD, run(42.0));
                if notice.event == Event::Broken {
                    let radius = world.level.floor.as_ref().and_then(|f| f.boss.as_ref()).map_or(1.2, |b| b.radius);
                    sunder(out, at - Vec3::Y, radius * 1.4, age, seed);
                }
            }
            // 끊긴 자리에서는 삼 부스러기만 튄다. 돌먼지는 너새가 주저앉을 때 `Puppet`이 낸다.
            Event::Snapped => {
                let first = out.len();
                rubble(out, at, age, (12, 0.14), 0xd8c39a, seed);
                out[first..].iter_mut().for_each(|i| i.model *= Mat4::from_scale(Vec3::new(0.16, 2.2, 0.16)));
            }
            Event::Weak(_) => {
                // 비틀거리는 너새와 그렝이는 줄줄이 맞는다. 불꽃이 가는 몸을 덮지 않게 줄인다.
                let size = if nest::here(world) || world.place() == Place::Keep { 0.45 } else { 1.0 };
                impact(out, at, 3.4 * size, 0xff9a3c, run(22.0), seed);
                sparks(out, at, age, (16, 6.5), seed);
                ring(out, at, 3.6 * size, 0xffc65a, run(26.0));
            }
            Event::Hurt(_) => {
                impact(out, at, 2.4, 0xff4a4a, run(18.0), seed);
                sparks(out, at, age, (12, 6.0), seed);
            }
            Event::Faint => {
                ring(out, at, 4.0, 0xa9dcff, run(34.0));
                rising(out, at, 0xcfeeff, run(56.0), (14, 1.3), seed);
            }
            Event::Bounce(count) => {
                // 튕길수록 크게 번져 곧 터질 것을 알린다.
                impact(out, at, 1.3 + 0.4 * count as f32, 0xa8e6ff, run(16.0), seed);
                for i in 0..5 {
                    let way = Quat::from_rotation_y(i as f32 * TAU / 5.0 + random(seed)) * Vec3::X;
                    if let Some(p) = run(22.0) {
                        puff(out, at + way * (0.2 + 0.6 * p.sqrt()) + Vec3::Y * 0.4 * p, 0.6, hex(0x8c8074), (seed + i, p));
                    }
                }
            }
            Event::Slip | Event::Kick | Event::Heave => {
                if notice.event == Event::Kick {
                    impact(out, at, 2.0, 0xffd9a0, run(16.0), seed);
                    sparks(out, at, age, (8, 5.0), seed);
                }
                if let Some(p) = run(24.0) {
                    for i in 0..7 {
                        let turn = Quat::from_rotation_y(i as f32 * TAU / 7.0 + random(seed));
                        let way = turn * Vec3::X * (0.25 + 0.7 * p.sqrt()) + Vec3::Y * (0.1 + 0.5 * p * random(seed + i));
                        puff(out, at + way, 0.65, hex(0x8c8074), (seed + i, p));
                    }
                }
            }
            Event::Sleep => {
                ring(out, at, 2.6, 0xa8c8ff, run(30.0));
                rising(out, at, 0xbfd4ff, run(45.0), (6, 0.9), seed);
            }
            Event::Coin | Event::Key => {
                // 주운 것이 튀어 올랐다가 가장 가까운 사람에게 빨려 든다.
                let body = nearest(world, at, t);
                let far = (8.0 + at.distance(body) * 1.4).min(26.0);
                let p = age / far;
                let key = notice.event == Event::Key;
                if world.place().remade() && !key {
                    // 빛무리 없이 작은 쇠붙이만 튀어 들어온다.
                    if p < 1.0 {
                        let side = Quat::from_rotation_y(random(seed) * TAU) * Vec3::X * 0.4 + Vec3::Y * (0.6 + 0.5 * random(seed + 1));
                        crate::worn::coin(out, at.lerp(body, p * p) + side * (p * PI).sin(), age * 0.2);
                    } else {
                        sparks(out, body, age - far, (6, 1.8), seed);
                    }
                    continue;
                }
                if p < 1.0 {
                    let side = Quat::from_rotation_y(random(seed) * TAU) * Vec3::X * 0.7 + Vec3::Y * (0.8 + 0.6 * random(seed + 1));
                    let spot = at.lerp(body, p * p) + side * (p * PI).sin();
                    let turn = Quat::from_rotation_y(age * 0.7 + random(seed + 2) * TAU);
                    lucent(out, if key { Key } else { Coin }, spot, turn, Vec3::splat(1.0 - 0.5 * p * p));
                    sprite(out, spot, 1.1, (hex(GOLD), 0.5), (0, 0.0, 0.0));
                } else {
                    let run = |ticks: f32| Some((age - far) / ticks).filter(|p| *p < 1.0);
                    impact(out, body, 0.7, GOLD, run(10.0), seed);
                    rising(out, body, 0xffdf8a, run(24.0), (3, 0.6), seed);
                }
                if key {
                    glory(out, body - Vec3::Y * 0.5, GOLD, run(54.0), seed);
                }
            }
            Event::Pick | Event::Bought => {
                impact(out, at, 1.6, GOLD, run(18.0), seed);
                rising(out, at, 0xffdf8a, run(32.0), (6, 0.7), seed);
            }
            Event::Heal(_) if world.place().remade() => sparks(out, at, age, (10, 1.8), seed),
            Event::Heal(_) => {
                rising(out, at, 0x7dff9a, run(48.0), (12, 1.0), seed);
                if let Some(p) = run(40.0) {
                    floor(out, at - Vec3::Y * 0.5, 2.6, (hex(0x5cf07c), (p * PI).sin() * 0.8), (3, 0.0));
                }
            }
            Event::Cue(n) => crate::works::of(world).into_iter().for_each(|w| (w.cue)(out, at, n, age, seed)),
            Event::Uncork => {
                ring(out, at, 3.2, 0xbff4ff, run(30.0));
                rising(out, at, 0xdff8ff, run(46.0), (10, 0.8), seed);
            }
            Event::Saved if world.place().remade() => sparks(out, at, age, (12, 2.2), seed),
            Event::Saved => {
                // 구슬에 붙은 불빛이 바닥에 번진다.
                ring(out, at - Vec3::Y * 1.9, 4.6, 0xffb347, run(38.0));
                sparks(out, at, age, (14, 3.4), seed);
                rising(out, at - Vec3::Y, 0xffd58a, run(50.0), (10, 0.9), seed);
            }
            Event::LevelUp => glory(out, at - Vec3::Y * 0.5, GOLD, run(60.0), seed),
            Event::Secret => {
                // 벽이 연기가 되어 걷히고 문이 드러난다.
                for i in 0..14 {
                    let side = Vec3::new(random(seed + i) - 0.5, random(seed + i + 40) - 0.5, 0.4) * Vec3::new(3.6, 4.0, 1.0);
                    if let Some(p) = run(40.0) {
                        puff(out, at + side * (1.0 + p * 0.5), 1.5, hex(0x857b72), (seed + i, p));
                    }
                }
                glory(out, at - Vec3::Y * 1.9, 0xffdf8a, run(70.0), seed);
            }
            Event::Learned(Skill::Wind | Skill::Beast) if world.place() == Place::Roof => crate::worn::breeze(out, at, age, seed),
            Event::Learned(Skill::DoubleJump) if world.place() == Place::Roof => crate::roof::loft::learned(out, at, age, seed),
            Event::Learned(_) if matches!(world.place(), Place::Roof | Place::Belfry | Place::Glass | Place::Keep | Place::Steeple | Place::Summit) => crate::worn::kindle(out, at, age, seed),
            Event::Learned(_) => {
                glory(out, at - Vec3::Y * 0.8, 0xfff0a8, run(80.0), seed);
                ring(out, at, 7.0, 0xfff0a8, run(36.0));
            }
            // 진 그렝이는 터지지 않는다. 등의 돌이 잇따라 쏟아지며 먼지가 인다.
            Event::Fanfare if world.place() == Place::Keep => {
                for (n, beat) in (0..).zip(CHAIN).filter(|c| age >= c.1 as f32) {
                    let side = Quat::from_rotation_y(random(seed) * TAU + n as f32 * 2.6) * Vec3::X * 0.9;
                    cave(out, at - Vec3::Y + side, age - beat as f32, seed + n * 7);
                }
            }
            Event::Fanfare => {
                // 골렘과 공주는 져서 땅으로 내려앉으므로 터지는 자리도 따라 내려간다.
                let sinks = matches!(world.place(), Place::Crystal | Place::Throne | Place::Glass);
                let deep = world.level.ground_below(at).filter(|_| sinks).map_or(0.0, |g| (g.dist - 1.6).max(0.0));
                for (n, beat) in CHAIN.into_iter().enumerate().filter(|c| age >= c.1 as f32) {
                    // 몸의 이쪽저쪽에서 터지다가 가운데에서 가장 크게 터진다.
                    let (n, late) = (n as u32, age - beat as f32);
                    let last = n + 1 == CHAIN.len() as u32;
                    let side = Quat::from_rotation_y(random(seed) * TAU + n as f32 * 2.6) * Vec3::X * 0.9 + Vec3::Y * (0.7 - n as f32 * 0.9);
                    let at = at - Vec3::Y * deep * (beat as f32 / 36.0).min(1.0);
                    let spot = if last { at } else { at + side };
                    if n > 0 {
                        // 처음에는 때린 자리의 섬광만으로 넉넉하다. 하얗게 번쩍이는 몸을 연기로 가리지 않는다.
                        impact(out, spot, if last { 8.0 } else { 4.2 }, 0xff9a3c, Some(late / 30.0).filter(|p| *p < 1.0), seed + n * 7);
                    }
                    sparks(out, spot, late, if last { (44, 10.0) } else { (20, 8.0) }, seed + n * 7);
                    rubble(out, spot - Vec3::Y, late, (8, 0.2), GRIT, seed + n * 7);
                }
                // 고리와 반짝임은 마지막 한 번과 함께 퍼진다.
                let run = |ticks: f32| Some((age - CHAIN[3] as f32) / ticks).filter(|p| (0.0..1.0).contains(p));
                for n in 0..3 {
                    ring(out, at - Vec3::Y * (deep + n as f32 * 0.7), 9.0 + n as f32 * 3.0, [0xff8a3c, GOLD, 0xc9b79a][n], run(32.0 + n as f32 * 8.0));
                }
                rising(out, at - Vec3::Y, 0xffe9a0, run(50.0), (28, 2.6), seed);
            }
            Event::Knock(_) => {
                impact(out, at, 2.6, GOLD, run(16.0), seed);
                ring(out, at, 3.2, 0xffdf8a, run(24.0));
            }
            Event::Prize(..) => glory(out, at - Vec3::Y, GOLD, run(70.0), seed),
            Event::Locked(_) | Event::Whistle => {}
            Event::Cast(spell) => ring(out, at, 1.9, forms::color(Some(spell.element())), run(14.0)),
            Event::Fizzle => {
                if let Some(p) = run(18.0) {
                    puff(out, at + Vec3::Y * 0.6, 0.9, hex(0xb8b2c0), (seed, p));
                }
            }
            Event::Blast => blast(out, at, age, seed),
            Event::Shatter { middle, half, rot, way } => shatter(out, world, at, (middle, half, rot), way, age, seed),
            Event::Unseal { element, half, wait } => {
                let age = age - wait as f32;
                if age >= 0.0 {
                    unseal(out, world, at, element, half, age, seed);
                } else {
                    // 규칙은 던질 때 문을 치우지만, 불덩이가 닿을 때까지는 그대로 서 있다.
                    devices::seal(&mut Rig::new(out, at, Quat::IDENTITY), element, half, world.tick as f32 * DT);
                }
            }
            Event::Thud(fast) => thud(out, at, Vec3::ZERO, (fast * 0.09).clamp(0.7, 1.4), age, seed),
            // 켜진 장치의 빛은 `links`가 그린다.
            Event::Struck => {}
        }
    }
}

/// `at`에서 가장 가까운 사람의 몸. 아무도 없으면 그 자리다.
pub fn nearest(world: &World, at: Vec3, t: f32) -> Vec3 {
    let bodies = world.players.iter().flatten().filter(|p| p.active()).map(|p| p.prev_pos.lerp(p.pos, t));
    bodies.min_by(|a, b| a.distance(at).total_cmp(&b.distance(at))).unwrap_or(at)
}

/// 돌짐이 바닥에 쏟아진 자리의 먼지와 돌조각.
fn cave(out: &mut Vec<Instance>, foot: Vec3, age: f32, seed: u32) {
    let p = age / 44.0;
    for i in 0..if p < 1.0 { 12 } else { 0 } {
        let way = Quat::from_rotation_y(i as f32 * TAU / 12.0 + random(seed + i)) * Vec3::X;
        puff(out, foot + way * (1.0 + 2.2 * p.sqrt()) + Vec3::Y * 0.8 * p * random(seed + i), 1.5, hex(crate::greng::DUST), (seed + i, p));
    }
    crate::greng::chips(out, foot + Vec3::Y * 0.4, age, (16, 0.24), seed);
    sparks(out, foot + Vec3::Y, age, (10, 5.0), seed);
}

/// 크게 터지는 불.
fn blast(out: &mut Vec<Instance>, at: Vec3, age: f32, seed: u32) {
    let run = |ticks: f32| Some(age / ticks).filter(|p| *p < 1.0);
    impact(out, at, 5.0, 0xff9a3c, run(24.0), seed);
    if let Some(p) = run(44.0) {
        bulk(out, (Bulk::Blast, Style::Of(Element::Fire)), at + Vec3::Y * (0.6 + p), Quat::IDENTITY, Vec3::splat(6.4), 1.0, (seed.wrapping_mul(37), p));
    }
    ring(out, at, 7.0, 0xffc65a, run(26.0));
    sparks(out, at, age, (34, 9.0), seed);
    rubble(out, at, age, (14, 0.24), 0x8a7f76, seed);
    // 불이 식을 때 먼지가 뒤따라 인다.
    if age > 16.0 {
        burst(out, at, 5.0, 0x4a4038, (seed, (age - 16.0) / 42.0));
    }
}

/// 판에서 떨어져 나온 조각이 사라지기까지의 틱.
const SHARDS: f32 = 50.0;

/// 깨진 판의 온 면에서 `way`로 날아가 바닥에 떨어지는 조각. 맞은 자리 `at`에서 멀수록 금이 늦게 닿는다.
/// `piece`는 조각의 번호와 자리와 돌아간 각도와 크기를 받아 그린다.
fn shards(world: &World, at: Vec3, (middle, half, rot): (Vec3, Vec3, Quat), way: Vec3, age: f32, count: u32, seed: u32, mut piece: impl FnMut(u32, Vec3, Quat, f32)) {
    const PULL: f32 = 20.0;
    let left = ((SHARDS - age) / 12.0).min(1.0);
    if left <= 0.0 {
        return;
    }
    // 바닥을 재려면 층의 돌을 모두 훑어야 하므로, 두 걸음 칸마다 한 번만 재어 조각끼리 나눠 쓴다.
    // 누운 판은 둘레의 바닥과 높이가 같으므로 판의 윗면보다 조금 위에서 잰다.
    let top = middle.y + (rot.inverse() * Vec3::Y).abs().dot(half).min(1.0) + 0.2;
    let mut floors: Vec<(Vec2, f32)> = vec![];
    let mut floor = |spot: Vec3| {
        let cell = (spot.xz() / 2.0).round() * 2.0;
        floors.iter().find(|f| f.0 == cell).map(|f| f.1).unwrap_or_else(|| {
            let high = world.level.ground_below(Vec3::new(cell.x, top, cell.y)).map_or(top - 60.0, |g| top - g.dist);
            floors.push((cell, high));
            high
        })
    };
    for i in 0..count {
        let pick = |n: u32| random(seed.wrapping_mul(83).wrapping_add(i * 19 + n));
        let from = middle + rot * ((Vec3::new(pick(0), pick(1), pick(2)) * 2.0 - 1.0) * half);
        let vel = way * (4.0 + 7.0 * pick(3)) + Vec3::new(pick(4) - 0.5, pick(5) * 0.8 - 0.1, pick(6) - 0.5) * 6.0;
        // 바닥에 닿을 때까지의 초. 날아간 자리의 바닥으로 한 번 더 잰다.
        let mut fall = |spot: Vec3| {
            let deep = (from.y - floor(spot) - 0.05).max(0.0);
            (vel.y + (vel.y * vel.y + 2.0 * PULL * deep).sqrt()) / PULL
        };
        let first = fall(from).min(0.7);
        let down = fall(from + vel.with_y(0.0) * first);
        let s = ((age - (from.distance(at) * 0.7).min(7.0)).max(0.0) * DT).min(down);
        let spin = Quat::from_axis_angle(Vec3::new(pick(7) - 0.5, 0.3, pick(8) - 0.5).normalize(), pick(9) * TAU + s * (5.0 + 9.0 * pick(10)));
        piece(i, from + vel * s - Vec3::Y * PULL * s * s / 2.0, spin, (0.3 + 0.6 * pick(11).powi(2)) * left);
    }
}

/// 얼음판의 온 면을 훑는 서리 먼지와 봉인의 연기. `drift`로 밀리며 스러진다.
fn veil(out: &mut Vec<Instance>, (middle, half, rot): (Vec3, Vec3, Quat), drift: Vec3, (count, size): (u32, f32), color: Vec3, p: f32, seed: u32) {
    for i in 0..if p < 1.0 { count } else { 0 } {
        let pick = |n: u32| random(seed.wrapping_mul(71).wrapping_add(i * 13 + n));
        let spot = middle + rot * ((Vec3::new(pick(0), pick(1), pick(2)) * 2.0 - 1.0) * half);
        let stray = Vec3::new(pick(3) - 0.5, pick(4) - 0.4, pick(5) - 0.5) * 2.0;
        puff(out, spot + (drift + stray) * (1.0 - (1.0 - p).powi(2)), size * (0.7 + 0.6 * pick(6)), color, (seed.wrapping_add(i), p));
    }
}

/// 대시로 뚫은 얼음. 판 전체가 조각나 달리던 쪽으로 쏟아진다.
fn shatter(out: &mut Vec<Instance>, world: &World, at: Vec3, pane: (Vec3, Vec3, Quat), way: Vec3, age: f32, seed: u32) {
    let count = (pane.1.max_element() * 7.0).clamp(30.0, 40.0) as u32;
    shards(world, at, pane, way, age, count, seed, |i, spot, turn, size| {
        let luck = random(seed.wrapping_add(i * 5));
        if crate::glass::ours(world) {
            // 납틀에서 빠진 납작한 유리 조각들
            let shape = if i % 2 == 0 { GlaHeapGlassA } else { GlaHeapGlassB };
            crate::glass::glass(out, shape, spot, turn, Vec3::splat(size * (0.5 + 0.5 * luck)), 0.9, 0.9);
        } else if i % 2 == 0 {
            // 판에서 떨어져 나온 넓고 얇은 덩어리
            out.push(instance(Rock, spot, turn, Vec3::new(size * (1.3 + luck), size * (2.0 - luck), 0.10 + 0.25 * size), hex([0x5f9ab4, 0x86bdd2][(i / 2 % 2) as usize]).extend(1.0), CRYSTAL));
        } else {
            out.push(instance(Splinter, spot, turn, Vec3::new(size * 0.5, size * (1.0 + 0.5 * luck), size * 0.4), Vec3::new(0.95, 0.85, 0.66).extend(1.0), CRYSTAL));
        }
    });
    veil(out, pane, way * 2.6, (12, 1.9), if crate::glass::ours(world) { hex(0x8f8a80) } else { hex(0xb9d2de) }, age / 38.0, seed);
    // 뚫고 지나는 몸을 덮지 않게 섬광은 짧고 옅다.
    sprite(out, at, 4.0, (hex(0x8fd0ee), 0.8 * (1.0 - age / 9.0)), (10, random(seed), (age / 9.0).min(1.0)));
    ring(out, at - Vec3::Y * 0.4, 5.0, 0x8fd0ee, Some(age / 24.0).filter(|p| *p < 1.0));
}

/// 풀린 봉인. 쇠문은 녹아 무너지고, 먹구름은 찢겨 흩어지고, 연꽃은 물을 뿜는다.
fn unseal(out: &mut Vec<Instance>, world: &World, at: Vec3, element: Element, half: Vec3, age: f32, seed: u32) {
    let run = |ticks: f32| Some(age / ticks).filter(|p| *p < 1.0);
    let (seal, foot) = ((at, half, Quat::IDENTITY), at - Vec3::Y * half.y);
    match element {
        Element::Fire => {
            shards(world, at, seal, Vec3::ZERO, age, 34, seed, |i, spot, turn, size| {
                // 문에서 떨어진 그을린 널과 쇠 창살. 사이에 섞인 가는 쇳조각만 달아서 검붉게 식는다.
                match i % 3 {
                    0 => out.push(instance(GateScreen, spot, turn, Vec3::new(size * 0.8, size * 0.8, 1.0), Vec3::ONE.extend(1.0), PLAIN)),
                    1 => out.push(instance(Box, spot, turn, Vec3::new(size * 0.6, size * 1.6, size * 0.25), hex(0x4a3c32).extend(1.0), WOOD)),
                    _ => {
                        let heat = (1.0 - age / (12.0 + 6.0 * random(seed.wrapping_add(i)))).max(0.0);
                        out.push(instance(Rock, spot, turn, Vec3::new(size * 0.2, size * 1.1, size * 0.2), hex(0x1c1512).lerp(Vec3::new(0.9, 0.2, 0.03), heat).extend(1.0), GLOW));
                    }
                }
            });
            if let Some(p) = run(40.0) {
                bulk(out, (Bulk::Blast, Style::Of(Element::Fire)), at, Quat::IDENTITY, Vec3::splat(half.max_element() * 1.9), 0.85, (seed.wrapping_mul(37), p));
            }
            sparks(out, at, age, (34, 8.0), seed);
            veil(out, seal, Vec3::Y * 1.8, (9, 2.2), hex(SOOT), age / 50.0, seed);
            embers(out, foot + Vec3::Y * 0.07, half.x.max(half.z) * 2.2, (1.0 - age / SHARDS).max(0.0), true);
        }
        Element::Wind => {
            // 갇혔던 구름이 양옆과 위로 찢겨 나간다.
            for (n, side) in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z].into_iter().enumerate() {
                veil(out, seal, side * 3.6 + Vec3::Y * 1.2, (6, 2.6), hex([0x565e6c, 0x3a424e][n % 2]), age / 44.0, seed + n as u32 * 40);
            }
            let p = age / 30.0;
            for i in 0..if p < 1.0 { 26 } else { 0 } {
                let pick = |n: u32| random(seed.wrapping_mul(67).wrapping_add(i * 13 + n));
                let from = Vec3::new(pick(0), pick(1), pick(2)) * 2.0 - 1.0;
                let spot = at + from * half + Vec3::new(from.x, 0.3 + 0.5 * pick(3), from.z) * 3.6 * (1.0 - (1.0 - p).powi(2));
                let turn = Quat::from_rotation_y(pick(4) * TAU) * Quat::from_rotation_z(age * 0.09 * (pick(5) - 0.5));
                out.push(instance(Thunderhead, spot, turn, Vec3::new(1.5, 1.2, 0.8) * (0.8 + 0.5 * pick(6)) * (1.0 - p * p), hex([0x565e6c, 0x626a7a, 0x4c5462][i as usize % 3]).extend(1.0), PLAIN));
            }
            if let Some(p) = run(34.0) {
                swirl(out, at, Quat::from_rotation_y(age * 0.2), half.max_element() * (0.7 + 1.3 * p), half.y * 2.0, 0.9 * (1.0 - p));
            }
            ring(out, foot + Vec3::Y * 0.08, half.max_element() * 4.0, 0x76ccba, run(34.0));
        }
        _ => {
            for i in 0..5 {
                let way = Quat::from_rotation_y(i as f32 * TAU / 5.0) * Vec3::X * half.x.min(half.z) * if i == 0 { 0.0 } else { 0.9 };
                splash(out, at + way, if i == 0 { 4.2 } else { 2.4 }, (seed + i, (age - i as f32) .max(0.0) / 34.0));
            }
            ring(out, at + Vec3::Y * half.y, half.max_element() * 3.2, 0x52a4d4, run(32.0));
            rising(out, at, 0x9fd8f4, run(46.0), (12, half.x.min(2.0)), seed);
        }
    }
}

/// 무거운 것이 바닥에 닿아 멎은 자리. `along`은 먼지가 깔릴 반쪽이다. 빛나지 않아서 다치는 것과 헷갈리지 않는다.
pub fn thud(out: &mut Vec<Instance>, at: Vec3, along: Vec3, size: f32, age: f32, seed: u32) {
    let p = age / 40.0;
    if p >= 1.0 {
        return;
    }
    let across = along.cross(Vec3::Y).normalize_or(Vec3::X);
    let count = 6 + along.length() as u32 * 2;
    for i in 0..count {
        let pick = |n: u32| random(seed.wrapping_mul(47).wrapping_add(i * 9 + n));
        let side = if i % 2 == 0 { across } else { -across } + along.normalize_or(Vec3::Z) * (pick(0) - 0.5) * 1.6;
        let spot = at + along * ((i as f32 + 0.5) / count as f32 * 2.0 - 1.0) + side * size * (0.3 + 1.1 * (1.0 - (1.0 - p).powi(3)));
        puff(out, spot + Vec3::Y * (0.2 + 0.5 * p * pick(1)), size * 1.25, hex(0xa39a8c), (seed.wrapping_add(i), p));
    }
    for (n, far) in [-0.6, 0.0, 0.6].into_iter().enumerate() {
        rubble(out, at + along * far, age, (5, 0.17 * size), GRIT, seed.wrapping_add(n as u32 * 7));
    }
}

/// 무거운 것이 떨어진 자리. 무엇이 떨어졌는지에 따라 튀는 것이 다르다.
pub fn crash(out: &mut Vec<Instance>, at: Vec3, size: f32, (place, form): (Place, u32), age: f32, seed: u32) {
    let ground = at + Vec3::Y * 0.05;
    match (place, form) {
        (Place::Heart, 2..) => return splash(out, ground, 1.4 + size * 2.6, (seed, age / 40.0)),
        (Place::Clock | Place::Belfry, _) | (Place::Heart | Place::Throne, 1) => sparks(out, ground, age, (26, 8.0), seed),
        (Place::Crystal, _) | (Place::Throne, 2) if age < golem::BURST => golem::burst(out, ground, age, 10, seed),
        _ => {}
    }
    // 돌로 다지는 옛 성에서는 불티 없이 먼지만 인다.
    if !matches!(place, Place::Clock | Place::Belfry | Place::Keep) {
        sparks(out, ground, age, (10, 6.0), seed ^ 5);
    }
    // 먼지가 가라앉은 뒤에도 그을음이 낮게 남아 스러진다.
    for i in 0..3 {
        let p = age / 56.0;
        let luck = |n: u32| random(seed.wrapping_mul(43).wrapping_add(i * 7 + n));
        let away = Quat::from_rotation_y((i as f32 + luck(0)) * TAU / 3.0) * Vec3::X * size * (0.3 + 0.9 * p);
        if p < 1.0 {
            puff(out, ground + away + Vec3::Y * (0.35 + 1.3 * p), 1.2 + size, hex(SOOT) * 0.8, (seed.wrapping_add(i), p));
        }
    }
    let soil = if place == Place::Garden { SOIL } else { GRIT };
    rubble(out, ground, age, (9, 0.16 + size * 0.10), soil, seed);
    burst(out, ground, 1.6 + size * 2.8, soil, (seed, age / 46.0));
}

/// 뜰의 흙과 성의 돌가루.
const SOIL: u32 = 0x6e5844;
pub const GRIT: u32 = 0x7a726c;
/// 탄 자리에서 오르는 그을음.
pub const SOOT: u32 = 0x3a3331;

/// 부딪친 자리의 섬광.
pub fn impact(out: &mut Vec<Instance>, at: Vec3, size: f32, color: u32, run: Option<f32>, seed: u32) {
    let Some(p) = run else { return };
    let hue = Style::Tint(hex(color));
    bulk(out, (Bulk::Blast, hue), at, Quat::IDENTITY, Vec3::splat(size * 0.95), 1.0, (seed.wrapping_mul(37), p));
    bulk(out, (Bulk::Orbit, hue), at, Quat::IDENTITY, Vec3::splat(size * (0.7 + 0.5 * p.sqrt())), 1.0, (seed.wrapping_mul(53), p.max(0.01)));
    sprite(out, at, size * 1.15, (hex(color), (1.0 - p).sqrt()), (10, random(seed), p));
    sprite(out, at, size * 1.3, (hex(color), 0.4 * (1.0 - p).powi(2)), (0, 0.0, 0.0));
}

/// 납작하게 퍼져 나가는 고리.
pub fn ring(out: &mut Vec<Instance>, at: Vec3, reach: f32, color: u32, run: Option<f32>) {
    let Some(p) = run else { return };
    let wide = reach * (1.0 - (1.0 - p).powi(3));
    floor(out, at, wide, (hex(color), (1.0 - p).powi(2) * 1.2), (1, p));
    // 큰 고리도 사람의 허리를 넘지 않는다.
    let tall = (reach * 0.20).min(1.1);
    bulk(out, (Bulk::Shock, Style::Tint(hex(color))), at + Vec3::Y * tall / 2.0, Quat::IDENTITY, Vec3::new(wide, tall, wide), 1.0, (color, p));
}

/// 돌며 떠오르는 반짝임.
pub fn rising(out: &mut Vec<Instance>, at: Vec3, color: u32, run: Option<f32>, (count, wide): (u32, f32), seed: u32) {
    let Some(p) = run else { return };
    for i in 0..count {
        let (a, b) = (random(seed + i * 3), random(seed + i * 3 + 1));
        let life = (p * 1.35 - b * 0.35).clamp(0.0, 1.0);
        let turn = Quat::from_rotation_y(a * TAU + life * 2.5);
        let spot = at + turn * Vec3::X * wide * (0.35 + 0.65 * b) + Vec3::Y * (life * (1.1 + a) - 0.4) * wide.max(1.0);
        sprite(out, spot, 0.22 + 0.2 * a, (hex(color), (life * PI).sin()), (1, 0.0, 0.0));
    }
}

/// 성장하거나 능력을 배운 사람을 감싸는 빛기둥.
pub fn glory(out: &mut Vec<Instance>, foot: Vec3, color: u32, run: Option<f32>, seed: u32) {
    let Some(p) = run else { return };
    let (color_, shine) = (hex(color), (p * 5.0).min(1.0) * (1.0 - p).sqrt());
    floor(out, foot + Vec3::Y * 0.08, 3.4 * (p * 6.0).min(1.0), (color_, shine), (0, p));
    for (wide, tall) in [(2.0, 4.5), (0.9, 6.0)] {
        light(out, Cylinder, foot + Vec3::Y * tall / 2.0, Quat::IDENTITY, Vec3::new(wide, tall, wide), (color_, shine * 0.7), (PILLAR, tinted(0, 0, p.max(0.002))));
    }
    light(out, Ball, foot + Vec3::Y * 1.3, Quat::IDENTITY, Vec3::new(2.4, 2.9, 2.4), (color_, 1.0), (RIBBON, tinted(3, 0, p.max(0.002))));
    rising(out, foot + Vec3::Y * 0.6, color, run, (14, 1.2), seed);
}

/// 바닥에 지져 새긴 원소의 진. 꺼졌을 때는 옅은 그을음으로만 남긴다.
pub fn sigil(out: &mut Vec<Instance>, at: Vec3, wide: f32, element: Element, strength: f32) {
    light(out, Box, at, Quat::IDENTITY, Vec3::new(wide, 0.01, wide), (Vec3::ONE, strength), (RUNE, pack(Some(element), 0, 0, 0.0)));
}

/// 문틀을 따라 새어 나오는 빛의 띠. `half`의 x는 문의 두께다.
pub fn seam(out: &mut Vec<Instance>, at: Vec3, half: Vec3, color: Vec3, strength: f32) {
    let color = color * (0.35 + 0.35 * strength);
    for (y, z) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
        let size = if z == 0.0 { Vec3::new(0.05, 0.04, half.z * 2.0) } else { Vec3::new(0.05, half.y * 2.0, 0.04) };
        out.push(instance(Box, at + Vec3::new(0.0, y * half.y, z * half.z), Quat::IDENTITY, size * strength, color.extend(1.0), ENERGY));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::level::Level;
    use sim::rpg::{Notice, Skill};

    /// 충돌의 자취는 어느 층에서나 피었다가 1초 안에 말끔히 사라진다.
    #[test]
    fn every_crash_settles() {
        for place in [Place::Garden, Place::Clock, Place::Crystal, Place::Heart, Place::Throne] {
            for form in 0..4 {
                let drawn = |age: f32| {
                    let mut out = vec![];
                    crash(&mut out, Vec3::ONE, 0.9, (place, form), age, 7);
                    assert!(out.iter().all(|i| i.model.is_finite() && i.color.is_finite() && i.color.w > 0.0), "{place:?} {form} {age}");
                    out.len()
                };
                (0..60).for_each(|age| assert!(age > 30 || drawn(age as f32) > 0, "{place:?} {form} {age}"));
                assert_eq!(drawn(60.0), 0, "{place:?} {form}");
            }
        }
    }

    /// 터지는 것은 둘레를 비추다가 끝까지 줄곧 어두워지고, 먼지와 바닥의 그림은 비추지 않는다.
    #[test]
    fn a_blast_lights_the_room_and_dies() {
        let shine = |p: f32| {
            let mut out = vec![];
            impact(&mut out, Vec3::ONE, 4.0, GOLD, Some(p), 3);
            let lamps: Vec<_> = out.iter().filter_map(lamp).collect();
            assert!(lamps.len() == 1 && lamps[0].at.distance(Vec3::ONE) < 1e-3);
            lamps[0].color.length()
        };
        assert!(shine(0.0) > 1.0 && shine(0.99) < 0.01);
        (0..99).for_each(|n| assert!(shine(n as f32 / 100.0) >= shine((n + 1) as f32 / 100.0)));
        let mut out = vec![];
        burst(&mut out, Vec3::ONE, 3.0, GRIT, (1, 0.2));
        ring(&mut out, Vec3::ONE, 3.0, GOLD, Some(0.2));
        assert!(!out.is_empty() && out.iter().all(|i| lamp(i).is_none()));
    }

    /// 얼음 조각은 깨진 판의 자리에서 나와 대시한 쪽으로 날고, 바닥을 뚫지 않는다.
    #[test]
    fn a_broken_pane_falls_forward() {
        let world = World::new(Level::greybox());
        let foot = world.level.at(20.0);
        let (middle, way) = (foot + Vec3::Y * 4.0, world.level.dir(20.0));
        let drawn = |age: f32| {
            let mut spots = vec![];
            shards(&world, middle, (middle, Vec3::splat(1.0), Quat::IDENTITY), way, age, 36, 5, |_, at, _, size| spots.push((at, size)));
            spots
        };
        let ahead = |age: f32| drawn(age).iter().map(|s| (s.0 - middle).dot(way)).sum::<f32>() / 36.0;
        assert!(ahead(0.0).abs() < 0.5 && ahead(30.0) > 2.0);
        for age in 0..50 {
            let under = |at: Vec3| world.level.ground_below(at.with_y(foot.y + 6.0)).is_some_and(|g| at.y < foot.y + 6.0 - g.dist - 0.1);
            assert!(drawn(age as f32).iter().all(|&(at, size)| size > 0.0 && !under(at)), "{age}");
        }
        assert!(drawn(SHARDS).is_empty());
    }

    /// 몸의 자취는 곧바로 피고, 마당에 쌓이지 않게 알림보다 먼저 진다.
    #[test]
    fn every_step_settles() {
        for kind in [Step::Hop, Step::Land, Step::Flip, Step::Wall, Step::Latch, Step::Swing] {
            let drawn = |age: f32| {
                let mut out = vec![];
                step(&mut out, (kind, Vec3::ONE, 0.7, age));
                assert!(out.iter().all(|i| i.model.is_finite() && i.color.is_finite()), "{kind:?} {age}");
                out.len()
            };
            assert!(drawn(1.0) > 0 && drawn(crate::anim::MARK) == 0, "{kind:?}");
        }
        let mut out = vec![];
        slam(&mut out, Vec3::ONE, 2.9, 60.0);
        assert!(out.is_empty());
    }

    /// 휜 띠의 토막은 어느 쪽으로 돌아도 띠의 가운데에 놓이고, 처음부터 끝까지 빈틈없이 잇는다.
    #[test]
    fn a_bend_is_whole() {
        for turn in [-4.0, -0.3, 0.3, 4.0] {
            let mut out = vec![];
            bend(&mut out, Vec3::ZERO, (9.0, 1.2), [0.5, 0.5 + turn], true);
            assert!((out.iter().map(|i| i.color.y * 2.0).sum::<f32>() - turn.abs()).abs() < 1e-3);
            assert!(out.iter().all(|i| (i.model.w_axis.truncate().with_y(0.0).length() - 9.0).abs() < 1e-3));
        }
    }

    /// 치기 전의 번개는 희미한 잔불꽃이고, 치는 순간부터 온전한 줄기다. 둘은 같은 굵기를 차지한다.
    #[test]
    fn lightning_waits_dimly() {
        let bolt = |ticks| {
            let h = Hazard { kind: HazardKind::Beam, pos: Vec3::Y, prev_pos: Vec3::Y, vel: Vec3::ZERO, size: 0.4, grow: 0.0, ticks, life: 90, way: Vec3::X, turn: 0.0, wait: 40, reach: 9.0 };
            let mut out = vec![];
            hazard(&mut out, &h, Vec3::Y, Vec3::ONE, (Bulk::Bolt, Style::Tint(Vec3::ONE)), 0.0);
            *out.iter().find(|i| i.material == VOLUME).unwrap()
        };
        let (soon, live) = (bolt(39), bolt(60));
        assert!(soon.color.w < 0.6 && live.color.w == 1.0 && soon.form != live.form);
        assert!((soon.model.y_axis.length() - live.model.y_axis.length()).abs() < 1e-3);
    }

    /// 쏜 것은 어느 무기로든 맞는 넓이보다 넓어 보이지 않고, 여럿이 날아도 무겁지 않다.
    #[test]
    fn shots_look_no_wider_than_they_hit() {
        for weapon in &sim::rpg::WEAPONS {
            for (birth, age) in (0..40).flat_map(|b| [1.0, 6.0, 30.5].map(|a| (b, a))) {
                let (mut cuts, mut bolts) = (vec![], vec![]);
                wave(&mut cuts, &weapon.bubble, Vec3::ZERO, Vec3::NEG_Z, birth, age, 1.0);
                spell(&mut bolts, &weapon.bubble, Vec3::ZERO, Vec3::NEG_Z, weapon.bubble.radius * 2.0, age, 1.0);
                assert!(cuts.len() < 40 && bolts.len() < 40, "{}: {} {}", weapon.title, cuts.len(), bolts.len());
                assert!(cuts.iter().chain(&bolts).all(|i| i.model.is_finite() && i.color.is_finite()), "{}", weapon.title);
                for i in cuts.iter().filter(|i| i.material == TRAIL && i.shape == Box as u32) {
                    let tip = i.model.transform_point3(Vec3::Y * 0.5).truncate().length();
                    assert!(tip < 0.75 + weapon.bubble.radius, "{}: {tip}", weapon.title);
                }
            }
        }
    }

    /// 알림의 빛은 저절로 사라지고, 크기나 세기가 깨진 값이 되지 않는다.
    #[test]
    fn every_notice_blooms_and_fades() {
        let mut world = World::new(Level::greybox());
        world.tick = 1000;
        let events = [
            Event::Pop(0.35), Event::Spent { who: 0, radius: 0.9, element: Some(Element::Earth) }, Event::Spent { who: 1, radius: 0.35, element: None }, Event::Crash(1.2), Event::Crash(SLAM), Event::Damage(5.0), Event::Weak(9.0), Event::Hurt(9.0), Event::Heal(9.0), Event::Fanfare, Event::LevelUp,
            Event::Pick, Event::Coin, Event::Key, Event::Bounce(3), Event::Faint, Event::Bought, Event::Saved, Event::Slip, Event::Sleep, Event::Kick, Event::Learned(Skill::Dash), Event::Guarded, Event::Broken, Event::Snapped, Event::Downed,
            Event::Cast(sim::spell::Spell::Vine), Event::Fizzle, Event::Blast, Event::Knock(1), Event::Prize(sim::sign::Prize::Point, 0), Event::Uncork,
            Event::Shatter { middle: Vec3::Y * 4.0, half: Vec3::new(2.0, 4.0, 0.3), rot: Quat::IDENTITY, way: Vec3::NEG_Z }, Event::Heave, Event::Thud(12.0),
            Event::Unseal { element: Element::Fire, half: Vec3::new(2.0, 2.0, 0.4), wait: 9 }, Event::Unseal { element: Element::Wind, half: Vec3::new(2.0, 2.0, 0.4), wait: 0 },
            Event::Unseal { element: Element::Water, half: Vec3::new(1.5, 0.3, 1.5), wait: 0 },
        ];
        for event in events {
            let drawn = |age: u32| {
                let mut world = World::new(Level::greybox());
                world.tick = 1000;
                world.notices = vec![Notice { event, pos: Vec3::ONE, tick: 1000 - age }];
                let mut out = vec![];
                notices(&mut out, &world, &[], 0.5);
                assert!(out.iter().all(|i| i.model.is_finite() && i.color.is_finite() && i.color.w > 0.0), "{event:?}");
                out.len()
            };
            assert!(drawn(3) > 0, "{event:?}");
            assert_eq!(drawn(event.ticks()), 0, "{event:?}");
        }
        // 앞선 알림이 지워져도 날던 동전은 제 길로 난다. 함께 나온 동전은 길이 다르다.
        let coins = |older: &[Notice]| {
            let mut world = World::new(Level::greybox());
            world.tick = 1010;
            let coin = Notice { event: Event::Coin, pos: Vec3::ONE, tick: 1000 };
            world.notices = [older, &[coin.clone(), coin]].concat();
            let mut out = vec![];
            notices(&mut out, &world, &[], 0.5);
            out.iter().map(|i| i.model).collect::<Vec<_>>()
        };
        let alone = coins(&[]);
        assert_ne!(alone[..alone.len() / 2], alone[alone.len() / 2..]);
        assert!(coins(&[Notice { event: Event::Slip, pos: Vec3::ONE, tick: 990 }]).ends_with(&alone));
        // 대화로 규칙이 멈춰도 끝까지 진행하고, 그 뒤의 알림은 처음부터 그린다.
        world.notices = vec![Notice { event: Event::Fanfare, pos: Vec3::ONE, tick: 999 }];
        for (held, blooms) in [((1000, 5), true), ((1000, 90), false), ((998, 90), true)] {
            let mut out = vec![];
            notices(&mut out, &world, &[held], 0.0);
            assert_eq!(!out.is_empty(), blooms, "{held:?}");
        }
        // 대화가 끝나고 메뉴를 다시 열었다 닫아도 다 터진 것이 되살아나지 않는다.
        let mut held = vec![];
        for (from, to, ticks) in [(1000, 1000, 90), (1000, 1001, 1), (1020, 1020, 4), (1020, 1021, 1)] {
            (0..ticks).for_each(|_| hold(&mut held, from, to));
            let (mut out, mut world) = (vec![], World::new(Level::greybox()));
            (world.tick, world.notices) = (to, vec![Notice { event: Event::Fanfare, pos: Vec3::ONE, tick: 999 }]);
            notices(&mut out, &world, &held, 0.0);
            assert!(out.is_empty(), "{held:?}");
        }
        assert_eq!(held, [(1000, 90), (1020, 4)]);
    }
}
