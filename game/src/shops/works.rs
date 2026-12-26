//! 가게들에 새로 짓는 장치의 모형과 그림과 소리. 칸마다의 뜻은 `crate::works::Works`에 있다.

use glam::{Mat3, Mat4, Quat, Vec3};
use sim::World;
use sim::castle::Place;
use sim::shop::{DIAL, DIE, Dice, KEY_REACH, KEYS, PIT, SHUTTER, TIGHT, Trick, die, side};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::fx;
use crate::hud::COLORS;
use crate::models::{Rig, hex, text};
use crate::render::Instance;
use crate::shapes::Shape::{self, *};
use crate::sound::{CELLO, HISS, IRON, Note, TAIKO, TOLL, WOOD};
use crate::works::Works;

const KIT: &[(Shape, &str)] = &[
    (CaskStand, "CaskStand"),
    (RootStand, "RootStand"),
    (GearStand, "GearStand"),
    (SlateTag, "SlateTag"),
    (FlipTag, "FlipTag"),
    (CellarFloor, "CellarFloor"),
    (ClockFloor, "ClockFloor"),
    (DicePit, "DicePit"),
    (HaggleDie, "HaggleDie"),
    (CellarPier, "CellarPier"),
    (Tun, "Tun"),
    (ShopRib, "ShopRib"),
    (ShopWeb, "ShopWeb"),
    (CellarWall, "CellarWall"),
    (CellarNiche, "CellarNiche"),
    (PriceDial, "PriceDial"),
    (PriceHand, "PriceHand"),
    (DialLeaf, "DialLeaf"),
    (KeyPost, "KeyPost"),
    (KeyRing, "KeyRing"),
    (Bob, "Bob"),
    (Hangyeol, "Hangyeol"),
];

pub const WORKS: Works = Works { kits: &[(include_bytes!("../../assets/dressing/shops.glb"), KIT)], standing: &[], plain: &[], jutting: &[], scene, cue, sounds: SOUNDS };

fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let Some((keep, Some(trick))) = world.level.floor.as_ref().map(|f| (f.keep, f.trick)) else { return };
    match keep {
        Place::Hub => dice(out, world, &trick.dice, time, t),
        Place::Clock => hand(out, world, &trick, time, t),
        _ => {}
    }
}

/// `text`로 적은 것을 `turn`으로 돌려 `at`에 붙인다. `turn`의 +z가 글의 앞이다.
fn carve(out: &mut Vec<Instance>, words: &str, at: Vec3, turn: Quat, tall: f32, color: u32) {
    let first = out.len();
    text(out, words, Vec3::ZERO, Vec3::X, tall, color);
    let to = Mat4::from_rotation_translation(turn, at);
    out[first..].iter_mut().for_each(|i| i.model = to * i.model);
}

/// 모리의 스무 면 주사위와, 던진 수를 적는 두 석판과, 남은 몫을 알리는 두 촛불.
fn dice(out: &mut Vec<Instance>, world: &World, dice: &Dice, time: f32, t: f32) {
    let (now, was) = (die(dice), die(&Dice { age: dice.age.saturating_sub(1), ..*dice }));
    let (at, turn) = if dice.rolling() { (was.0.lerp(now.0, t), was.1.slerp(now.1, t)) } else { now };
    let gold = hex(0xffb050);
    let done = !dice.rolling() && dice.throws[0].is_some();
    Rig::new(out, at, turn).lucent(HaggleDie, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    for n in 1..=20 {
        let (away, up) = side(n);
        let face = Quat::from_mat3(&Mat3::from_cols(up.cross(away), up, away));
        // 6과 9는 밑줄로 가른다.
        let words = match n { 6 => "6.".into(), 9 => "9.".into(), n => n.to_string() };
        let lit = done && n == dice.face();
        carve(out, &words, at + turn * away * (DIE - 0.035), turn * face, 0.34, if lit { 0xb02a14 } else { 0x2a1d12 });
    }
    let solo = world.solo();
    for k in 0..2 {
        let own = if solo { usize::from(world.players[0].is_none()) } else { k };
        let throw = if solo { dice.throws[k] } else { dice.throws.into_iter().flatten().find(|t| t.0 == k) };
        // 구르는 동안에는 아직 적지 않는다.
        let last = dice.throws.into_iter().flatten().last() == throw;
        let known = throw.filter(|_| !(dice.rolling() && last));
        let foot = PIT + Vec3::new([-1.75, 1.75][k], 0.0, -2.45);
        let lean = Quat::from_rotation_y([0.25, -0.25][k]);
        Rig::new(out, foot + Vec3::Y * 1.12, lean).turned(SlateTag, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(0.72), Vec3::ONE);
        if let Some((_, n)) = known {
            carve(out, &n.to_string(), foot + Vec3::new(0.0, 1.12, 0.0) + lean * Vec3::Z * 0.04, lean, 0.46, if n >= 10 { 0xf0c060 } else { 0x9a948a });
        }
        // 촛불이 켜져 있으면 아직 던질 수 있다. 빛깔은 던질 사람의 것이다.
        let candle = PIT + Vec3::new([-2.32, 2.32][k], 0.05, -0.9);
        Rig::new(out, candle, Quat::from_rotation_y(k as f32 * 2.0)).turned(Candles, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(0.85), Vec3::ONE);
        if throw.is_none() {
            let own = hex(COLORS[own]);
            let waver = 1.0 + 0.12 * (time * 8.0 + k as f32).sin();
            fx::sprite(out, candle + Vec3::Y * 0.42, 0.95 * waver, (own, 0.95), (0, 0.0, 0.0));
            fx::floor(out, candle + Vec3::Y * 0.06, 1.3, (own, 0.35), (3, 0.0));
        }
    }
    if dice.free(0, solo) || dice.free(1, solo) {
        fx::floor(out, PIT - Vec3::Y * 0.42, 3.3, (gold, 0.14 + 0.06 * (time * 2.4).sin()), (3, 0.0));
    }
    if done && dice.face() >= 10 {
        fx::sprite(out, at + Vec3::Y * 0.5, 2.4, (gold, 0.20), (0, 0.0, 0.0));
    }
}

/// 문자판을 멀리서도 읽게 키운 배.
pub const BIG: f32 = 1.18;

/// 한결의 값 바늘과 덧문, 그 바늘을 잡는 두 열쇠.
fn hand(out: &mut Vec<Instance>, world: &World, trick: &Trick, time: f32, _t: f32) {
    let Trick { off, hand, .. } = *trick;
    let gold = hex(0xffc060);
    let held = hand.grip > 0;
    let tight = hand.grip >= TIGHT;
    // 잡힌 바늘은 물릴 때까지 떤다.
    let shake = if held && !tight { 0.02 * (time * 70.0).sin() } else { 0.0 };
    let front = Quat::from_rotation_z(-PI * hand.drop + shake);
    Rig::new(out, DIAL + Vec3::Z * 0.40 * BIG, front).lucent(PriceHand, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(BIG), if off > 0 || tight { gold * 1.3 } else { Vec3::ONE });
    if off > 0 || tight {
        fx::sprite(out, DIAL + (Vec3::Z * 0.5 + front * Vec3::Y * 1.5) * BIG, 1.3 + 0.1 * (time * 5.0).sin(), (gold, 0.8), (0, 0.0, 0.0));
    }
    // 덧문은 빠르게 닫히고 천천히 열린다.
    let since = (SHUTTER - hand.shut) as f32;
    let closed = if hand.shut == 0 { 0.0 } else { (since / 9.0).min(1.0).powi(2) * (hand.shut as f32 / 45.0).min(1.0) };
    for flip in [0.0, PI] {
        let swing = Quat::from_rotation_y(-2.15 * (1.0 - closed));
        let mut rig = Rig::new(out, DIAL, Quat::IDENTITY);
        // 오른쪽 짝은 왼쪽 짝을 뒤집어 단다. 위아래가 같아 티가 나지 않는다.
        let turn = if flip == 0.0 { swing } else { swing.inverse() * Quat::from_rotation_z(PI) };
        rig.turned(DialLeaf, Vec3::new(if flip == 0.0 { -2.14 } else { 2.14 }, 0.0, 0.55) * BIG, turn, Vec3::splat(BIG), Vec3::splat(1.25));
    }
    if hand.shut == 0 {
        let shown = if off > 0 { off } else { hand.off() };
        let words = if shown == 0 { "0%".to_string() } else { format!("-{shown}%") };
        carve(out, &words, DIAL + Vec3::new(-0.86, 0.0, 0.25) * BIG, Quat::IDENTITY, 0.42 * BIG, if off > 0 || tight { 0xffd070 } else { 0xb8a888 });
    }
    let solo = world.solo();
    let inside = world.players.iter().flatten().any(|p| p.active() && (p.pos - KEYS).with_y(0.0).length() < KEY_REACH);
    for k in 0..2 {
        let own = hex(COLORS[k]);
        let way = [-1.0, 1.0][k];
        // 서쪽 열쇠는 바늘과 같은 쪽으로, 동쪽 열쇠는 거꾸로 돈다. 둘을 함께 잡으면 멎는다.
        let speed = if hand.keys[k] && !held { 9.0 } else if hand.keys[k] { 0.0 } else { 0.25 };
        let stem = Quat::from_rotation_z(-way * FRAC_PI_2) * Quat::from_rotation_y(time * speed * way);
        let at = KEYS + Vec3::new(way * 1.28, 0.67, 0.0);
        Rig::new(out, at, stem).lucent(WindKey, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(0.46), Vec3::splat(0.55).lerp([own * 1.6, Vec3::new(0.5, 1.3, 3.2)][k], if hand.keys[k] { 0.9 } else { 0.35 }));
        let strength = if hand.keys[k] { 0.8 } else if inside { 0.28 + 0.1 * (time * 4.0).sin() } else { 0.16 };
        fx::sprite(out, at + Vec3::X * way * 0.1, 1.1, (own, strength), (0, 0.0, 0.0));
        // 둘이면 저마다의 자리에 제 빛깔의 고리가 뜬다.
        if inside && !solo || hand.keys[k] {
            fx::floor(out, KEYS + Vec3::new(way * 1.45, 0.06, 0.0), 1.5, (own, strength), (3, 0.0));
        }
    }
    if held {
        let full = hand.grip.min(TIGHT) as f32 / TIGHT as f32;
        fx::floor(out, KEYS + Vec3::Y * 0.07, KEY_REACH * 2.0 * full, (gold, 0.5), (3, 0.0));
        fx::sprite(out, KEYS + Vec3::Y * 1.3, 0.6 + 1.2 * full, (gold, 0.3 + 0.5 * full), (0, 0.0, 0.0));
    }
}

/// 차례는 `sim::shop::cue`의 번호다.
const SOUNDS: &[(f32, &[Note])] = &[
    // 돌을 떠밀어 구른다.
    (0.55, &[Note::new(&TAIKO, 0.0, 0.25, 120.0, 60.0, 1.2), Note::new(&WOOD, 0.0, 0.08, 300.0, 180.0, 0.9), Note::new(&HISS, 0.03, 0.3, 900.0, 300.0, 0.5)]),
    // 판에 튄다.
    (0.40, &[Note::new(&WOOD, 0.0, 0.06, 240.0, 160.0, 1.0), Note::new(&TAIKO, 0.0, 0.14, 105.0, 62.0, 0.9)]),
    // 낮은 수
    (0.40, &[Note::new(&WOOD, 0.0, 0.08, 190.0, 130.0, 1.0), Note::new(&CELLO, 0.10, 0.4, 147.0, 131.0, 0.7)]),
    // 높은 수
    (0.55, &[Note::new(&WOOD, 0.0, 0.08, 220.0, 150.0, 1.0), Note::new(&TOLL, 0.08, 0.9, 294.0, 294.0, 0.7), Note::new(&TOLL, 0.26, 1.1, 440.0, 440.0, 0.8)]),
    // 열쇠를 잡는다.
    (0.35, &[Note::new(&IRON, 0.0, 0.05, 620.0, 560.0, 0.8), Note::new(&WOOD, 0.03, 0.04, 420.0, 380.0, 0.6)]),
    // 바늘이 꽉 물린다.
    (0.50, &[Note::new(&IRON, 0.0, 0.10, 880.0, 860.0, 0.9), Note::new(&TOLL, 0.05, 0.6, 587.0, 587.0, 0.6)]),
    // 값을 새긴다.
    (0.60, &[Note::new(&IRON, 0.0, 0.08, 330.0, 300.0, 1.0), Note::new(&TOLL, 0.04, 1.3, 294.0, 294.0, 1.0), Note::new(&TOLL, 0.30, 1.2, 587.0, 587.0, 0.5)]),
    // 덧문이 닫힌다.
    (0.55, &[Note::new(&TAIKO, 0.10, 0.5, 92.0, 44.0, 1.4), Note::new(&IRON, 0.10, 0.35, 210.0, 170.0, 1.0), Note::new(&HISS, 0.12, 0.3, 1600.0, 500.0, 0.5)]),
];

/// 한결의 지팡이에 매단 진자. 반 초에 한 번 지난다.
pub fn pendulum(out: &mut Vec<Instance>, at: Vec3, turn: Quat, tall: f32, time: f32) {
    let swing = Quat::from_rotation_z(0.30 * (time * TAU / 2.0).sin());
    Rig::new(out, at, turn).lucent(Bob, Vec3::ZERO, swing, Vec3::splat(tall * 0.8), Vec3::splat(1.1));
}

fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    let run = |ticks: f32| (age < ticks).then_some(age / ticks);
    use sim::shop::cue::*;
    let (dust, gold) = (hex(0x8a7c68), hex(0xffc060));
    match n {
        THROW | KNOCK => {
            if let Some(p) = run(30.0) {
                for k in 0..4 {
                    let way = Quat::from_rotation_y(k as f32 * FRAC_PI_2 + seed as f32) * Vec3::X;
                    fx::puff(out, at + way * (0.4 + 0.7 * p) + Vec3::Y * 0.2 * p, 0.7, dust * 0.8, (seed + k, p));
                }
            }
        }
        GRAB => {
            if let Some(p) = run(20.0) {
                fx::sprite(out, at, 1.5 * p + 0.3, (gold, 0.5 * (1.0 - p)), (0, 0.0, 0.0));
            }
        }
        HIGH | SEAL | TIGHT => {
            if let Some(p) = run(50.0) {
                fx::sprite(out, at + Vec3::Z * 0.6, 1.5 + 3.5 * p, (gold, 0.8 * (1.0 - p)), (0, 0.0, 0.0));
                fx::sparks(out, at + Vec3::Z * 0.6, age, (14, 3.0), seed);
            }
        }
        SLAM => {
            if let Some(p) = run(40.0) {
                for k in 0..8 {
                    let way = Quat::from_rotation_z(k as f32 * TAU / 8.0) * Vec3::X;
                    fx::puff(out, at + way * (1.8 + 0.8 * p) + Vec3::Z * 0.7, 1.0, dust * 0.6, (seed + k, p));
                }
            }
        }
        _ => {}
    }
}
