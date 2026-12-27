//! 가게들에 새로 짓는 장치의 모형과 그림과 소리. 칸마다의 뜻은 `crate::works::Works`에 있다.

use glam::{Mat3, Mat4, Quat, Vec3};
use sim::World;
use sim::castle::Place;
use sim::shop::{ALTAR, BEAM, CHESTS, DEED, DIAL, DIE, Dice, Errand, GLASS, Glass, KEY_REACH, KEYS, MIXED, HOIST, LIT, LOWER, NICHE, PEGS, PIT, PLEDGE, PULL, Pact, RATTLE, RING, Robes, SHUTTER, SLIP, TIGHT, Trick, apse, around, die, side};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::dressing::gothic;
use crate::fx;
use crate::hud::COLORS;
use crate::models::{Rig, hex, random, text};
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
    (FrostStand, "FrostStand"),
    (FrostTag, "FrostTag"),
    (RingFloor, "RingFloor"),
    (FrostBay, "FrostBay"),
    (FrostPane, "FrostPane"),
    (FrostRib, "FrostRib"),
    (LyingMirror, "LyingMirror"),
    (Shroud, "Shroud"),
    (OddChest, "OddChest"),
    (OddLid, "OddLid"),
    (OddTeeth, "OddTeeth"),
    (FrostFork, "FrostFork"),
    (DebtStand, "DebtStand"),
    (DebtTag, "DebtTag"),
    (ProwFloor, "ProwFloor"),
    (PactDais, "PactDais"),
    (PactAltar, "PactAltar"),
    (WaxHand, "WaxHand"),
    (DeedSheet, "DeedSheet"),
    (DeedRod, "DeedRod"),
    (VowWall, "VowWall"),
    (VowNiche, "VowNiche"),
    (Seori, "Seori"),
    (Geumeum, "Geumeum"),
    (TrunkStand, "TrunkStand"),
    (ClaimTag, "ClaimTag"),
    (RobeFloor, "RobeFloor"),
    (ApseBay, "ApseBay"),
    (ApseRib, "ApseRib"),
    (RobeWall, "RobeWall"),
    (LostCoat, "LostCoat"),
    (CrestWind, "CrestWind"),
    (CrestGear, "CrestGear"),
    (CrestCrystal, "CrestCrystal"),
    (CrestFlame, "CrestFlame"),
    (CrestCrown, "CrestCrown"),
    (LampCrane, "LampCrane"),
    (PullCord, "PullCord"),
    (TagBunch, "TagBunch"),
    (Maru, "Maru"),
];

pub const WORKS: Works = Works { kits: &[(include_bytes!("../../assets/dressing/shops.glb"), KIT), (include_bytes!("../../assets/dressing/wands.glb"), &[(WandStem, "WandStem"), (WandLoop, "WandLoop"), (WandBeads, "WandBeads")])], standing: &[], plain: &[], jutting: &[], scene, cue, sounds: SOUNDS };

fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let Some((keep, Some(trick))) = world.level.floor.as_ref().map(|f| (f.keep, f.trick)) else { return };
    match keep {
        Place::Hub => dice(out, world, &trick.dice, time, t),
        Place::Clock => hand(out, world, &trick, time, t),
        Place::Crystal => glass(out, world, &trick.glass, time),
        Place::Heart => pact(out, world, &trick.pact, time),
        Place::Throne => robes(out, world, &trick.robes, time, t),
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
            let (waver, turn) = (1.0 + 0.12 * (time * 8.0 + k as f32).sin(), Quat::from_rotation_y(k as f32 * 2.0));
            // 초 끝의 자리는 assets/dressing/ruins.py의 candles와 같다.
            for stub in [[-0.07, 0.34, -0.05], [0.09, 0.24, -0.03], [0.0, 0.16, 0.09]] {
                gothic::flames(out, Ball, candle + turn * Vec3::from(stub) * 0.85 + Vec3::Y * 0.10, turn, Vec3::new(0.09, 0.24 * waver, 0.09), own * 1.5);
            }
            fx::sprite(out, candle + Vec3::Y * 0.40, 0.95 * waver, (own, 0.45), (0, 0.0, 0.0));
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

/// 궤짝 하나. `gape`는 뚜껑이 들린 각이고, 흉내에게는 이빨이 있다.
pub(crate) fn chest(rig: &mut Rig, at: Vec3, turn: Quat, size: f32, gape: f32, teeth: bool, tint: Vec3) {
    rig.lucent(OddChest, at, turn, Vec3::splat(size), tint);
    let (hinge, lid) = (at + turn * Vec3::new(0.0, 0.57, -0.42) * size, turn * Quat::from_rotation_x(-gape));
    rig.lucent(OddLid, hinge, lid, Vec3::splat(size), tint);
    if teeth {
        rig.lucent(OddTeeth, hinge, lid, Vec3::splat(size), Vec3::ONE);
    }
}

/// 서리의 거울과 궤짝 넷. 거울은 흉내만 비추므로 진짜 앞에서는 텅 비어 있다.
fn glass(out: &mut Vec<Instance>, world: &World, glass: &Glass, time: f32) {
    let (cold, gold) = (hex(0x9cdcff), hex(0xffc060));
    let turn = |angle: f32| Quat::from_rotation_y(angle - FRAC_PI_2);
    let (foot, front) = (around(glass.at, GLASS) + Vec3::Y * 0.36, turn(glass.at));
    Rig::new(out, foot, front).lucent(LyingMirror, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, Vec3::splat(1.1));
    // 비친 모습은 거울이 도는 것과 거꾸로 틀 안을 미끄러져 지난다.
    for n in 1..4 {
        let across = -(glass.chest(n).1 - glass.at).sin() * CHESTS * 0.75;
        let shown = ((1.05 - across.abs()) / 0.35).clamp(0.0, 1.0);
        if shown > 0.0 {
            let gape = 0.50 + 0.10 * (time * 2.2 + n as f32).sin();
            let mut rig = Rig::new(out, foot, front);
            chest(&mut rig, Vec3::new(across.clamp(-0.55, 0.55), 1.05, -0.62), Quat::IDENTITY, 0.98 * shown, gape, true, hex(0x86d0f4) * 1.5);
            fx::sprite(out, foot + front * Vec3::new(across * 0.6, 1.75, -0.2), 1.7 * shown, (cold, 0.5 * shown), (0, 0.0, 0.0));
        }
    }
    // 유리에 스치는 빛과, 마주한 궤짝에 떨어지는 빛. 진짜든 흉내든 똑같이 떨어진다.
    fx::sprite(out, foot + front * Vec3::new(0.62, 2.75, 0.05), 0.9, (Vec3::ONE, 0.10), (0, 0.0, 0.0));
    if let Some(n) = glass.faces() {
        let at = glass.chest(n).0;
        fx::floor(out, at + Vec3::Y * 0.05, 2.9, (cold, 0.55), (3, 0.0));
        fx::beam(out, foot + front * Vec3::new(0.0, 1.9, 0.1), at + Vec3::Y * 0.5, 0.32, fx::Style::Tint(cold), 0.22);
    }
    // 손잡이는 잡을 수 있는 놋쇠다. 가까이 서면 끌고 갈 길이 바닥에 뜬다.
    let near = world.players.iter().flatten().any(|p| p.active() && world.at_glass(p.pos));
    for side in [-1.74, 1.74] {
        let strength = if glass.swung { 0.9 } else if near { 0.7 } else { 0.30 + 0.15 * (time * 2.6).sin() };
        fx::sprite(out, foot + front * Vec3::new(side, 1.33, 0.12), 1.1, (gold, strength), (0, 0.0, 0.0));
    }
    let open = glass.open > 0;
    if near && !open {
        // 손잡이에서 두 쪽으로 불씨가 레일을 따라 흘러 끌고 갈 길을 보인다.
        for k in 0..8 {
            let way = [-1.0, 1.0][k % 2];
            let p = (time * 0.7 + (k / 2) as f32 / 4.0).fract();
            let along = |p: f32| around(glass.at + way * (0.10 + 0.26 * p), 9.0) + Vec3::Y * 0.16;
            fx::trail(out, along(p), along(p + 0.02) - along(p), (0.14, 0.9), (gold, 1.2 * (p * PI).sin()), k as u32);
            fx::sprite(out, along(p), 0.24, (gold, (p * PI).sin()), (1, k as f32 / 8.0, 0.0));
        }
    }
    for n in 0..4 {
        let (at, angle) = glass.chest(n);
        let shaken = n == glass.tried && glass.age < RATTLE;
        let shake = if shaken { (time * 60.0).sin() * 0.07 } else { 0.0 };
        let gape = if n == 0 && open {
            1.9 * (1.0 - (1.0 - (glass.open as f32 / 28.0).min(1.0)).powi(3))
        } else if shaken {
            0.55 * (glass.age as f32 * 0.55).sin().abs()
        } else {
            0.0
        };
        let face = turn(angle) * Quat::from_rotation_y(shake);
        chest(&mut Rig::new(out, at, Quat::IDENTITY), Vec3::ZERO, face, 1.06, gape, shaken, Vec3::splat(1.15));
        if n == 0 && open {
            let part = (glass.open as f32 / 28.0).min(1.0);
            fx::sprite(out, at + Vec3::Y * 0.8, 2.6 * part, (gold, 0.75), (0, 0.0, 0.0));
            fx::floor(out, at + Vec3::Y * 0.05, 3.4 * part, (gold, 0.45), (3, 0.0));
            fx::beam(out, at + Vec3::Y * 0.4, at + Vec3::Y * (0.5 + 4.0 * part), 0.40, fx::Style::Tint(gold), 0.35 * part);
        } else if !open && glass.age >= MIXED {
            // 자물쇠의 차가운 빛
            fx::sprite(out, at + face * Vec3::new(0.0, 0.40, 0.52), 0.5, (cold, 0.45 + 0.2 * (time * 1.7 + angle * 5.0).sin()), (0, 0.0, 0.0));
        }
    }
    // 깨진 유리로 들어와 못 위로 내리는 눈
    for n in 0..70 {
        let [a, b, c] = [9100, 9300, 9500].map(|s| random(s + n));
        let fall = (time * (0.35 + 0.25 * b) + c * 7.0) % 7.0;
        let at = RING + Quat::from_rotation_y(a * PI) * Vec3::X * (1.0 + 9.5 * b) + Vec3::new((time * 0.6 + c * TAU).sin() * 0.4, 7.0 - fall, 0.0);
        fx::sprite(out, at, 0.09 + 0.07 * c, (hex(0xd8ecff), 0.7), (0, 0.0, 0.0));
    }
}

/// 꼭짓점에 걸린 그믐의 계약서와, 제단 위의 두 인장.
fn pact(out: &mut Vec<Instance>, world: &World, pact: &Pact, time: f32) {
    let party = &world.party;
    let signed = party.deals.iter().find(|d| d.0 == Place::Heart).map(|d| d.1);
    let (owed, done) = (party.debt > 0, signed == Some(true) && party.debt == 0);
    let (ember, violet) = (hex(0xff4a2a), hex(0x9a50f0));
    let sway = Quat::from_rotation_z(0.012 * (time * 0.9).sin()) * Quat::from_rotation_x(-0.10 + 0.012 * (time * 0.7).sin());
    let top = DEED + Vec3::Y * 2.2;
    let at = |x: f32, y: f32, z: f32| top + sway * Vec3::new(x, y, z);
    // 끝난 계약서는 그을어 반만 남았다.
    let (long, paper) = if done { (0.45, hex(0x4a342c)) } else { (1.0, Vec3::splat(1.1)) };
    Rig::new(out, top, sway).lucent(DeedSheet, Vec3::ZERO, Quat::IDENTITY, Vec3::new(1.0, long, 1.0), paper);
    Rig::new(out, top, sway).lucent(DeedRod, Vec3::Y * 0.08, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    for side in [-1.55, 1.55] {
        Rig::new(out, at(side, 0.2, 0.0), Quat::IDENTITY).turned(CordChain, Vec3::ZERO, Quat::IDENTITY, Vec3::new(1.0, 6.0, 1.0), Vec3::splat(0.5));
    }
    if done {
        for n in 0..5 {
            fx::flame(out, at(n as f32 * 0.6 - 1.2, -4.4 * long - 0.05, 0.05), 0.35, 0.5, n);
        }
    } else {
        Rig::new(out, top, sway).lucent(DeedRod, Vec3::Y * -4.45, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
        // 글 대신 심장부의 문장이 그을려 찍혀 있다. 조건은 화면 아래의 계약 카드에 적는다.
        let ink = if signed.is_some() { hex(0xb02414) } else { hex(0x6a3422) };
        Rig::new(out, at(0.0, -1.75, 0.07), sway).lucent(CrestFlame, Vec3::ZERO, Quat::IDENTITY, Vec3::new(1.5, 1.5, 0.35), ink);
    }
    let solo = world.solo();
    let hands = |k: usize| if solo { world.players[k].is_some() } else { true };
    // 서명할 사람 수만큼 손자국이 그을려 있다. 제단에 손을 얹으면 달아오르고, 맺으면 붉은 밀랍으로 굳는다.
    if !done {
        for k in (0..2).filter(|&k| hands(k)) {
            let seat = at(if solo { 0.0 } else { [-0.62, 0.62][k] }, -3.68, 0.12);
            let heat = if signed.is_some() || pact.seals[k] > 0 { 1.0 } else { pact.holds[k] as f32 / PLEDGE as f32 };
            Rig::new(out, seat, sway).lucent(WaxHand, Vec3::ZERO, Quat::from_rotation_z([0.12, -0.14][k]), Vec3::splat(1.35), hex(0x3a2016).lerp(hex(0xe03020), heat));
            if signed.is_none() {
                fx::sprite(out, seat + Vec3::Z * 0.1, 1.5, (hex(COLORS[k]), 0.6 * heat), (0, 0.0, 0.0));
                continue;
            }
            fx::sprite(out, seat + Vec3::Z * 0.1, 1.5, (if owed { violet } else { ember }, 0.45 + 0.1 * (time * 3.0 + k as f32).sin()), (0, 0.0, 0.0));
        }
    }
    if owed {
        // 빚을 갚을 때까지 사슬이 계약서를 묶고, 제단에서 보랏빛 불이 탄다.
        for (x, lean) in [(-1.75, -0.66), (1.75, 0.66)] {
            Rig::new(out, at(x, 0.05, 0.22), sway * Quat::from_rotation_z(-lean)).turned(CordChain, Vec3::ZERO, Quat::from_rotation_x(PI), Vec3::new(2.2, 5.3, 2.2), Vec3::splat(0.8));
        }
        for x in [-0.8, 0.8] {
            fx::sprite(out, ALTAR + Vec3::new(x, 1.45, 0.0), 1.5 + 0.12 * (time * 6.0 + x).sin(), (violet, 0.8), (0, 0.0, 0.0));
        }
    }
    let near = world.players.iter().flatten().any(|p| p.active() && world.at_altar(p.pos).is_some());
    for k in 0..2 {
        let own = hex(COLORS[k]);
        let seat = ALTAR + Vec3::new([-0.8, 0.8][k], 1.03, 0.0);
        let flat = Quat::from_rotation_x(-FRAC_PI_2);
        let held = pact.holds[k] as f32 / PLEDGE as f32;
        let lit = pact.seals[k] > 0;
        let tint = if !hands(k) || done { Vec3::splat(0.12) } else { (own * if lit { 1.7 } else { 0.55 + 0.7 * held }).max(Vec3::splat(0.05)) };
        Rig::new(out, seat, flat).lucent(WaxHand, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(0.95), tint);
        if !hands(k) || done {
            continue;
        }
        let strength = if lit { 0.9 } else if near { 0.45 + 0.12 * (time * 4.0).sin() } else { 0.22 };
        fx::sprite(out, seat + Vec3::Y * 0.15, 1.1 + 0.9 * held, (own, strength), (0, 0.0, 0.0));
        // 손을 얹은 만큼 발밑의 고리가 차오른다.
        if near || held > 0.0 {
            let foot = ALTAR + Vec3::new([-0.8, 0.8][k], 0.04, 1.15);
            fx::floor(out, foot, 1.5, (own, 0.45), (3, 0.0));
            fx::floor(out, foot + Vec3::Y * 0.01, 1.5 * held, (own, 0.9), (3, 0.0));
        }
    }
    // 허공을 떠도는 재와 불티
    for n in 0..36 {
        let [a, b, c] = [9700, 9800, 9900].map(|s| random(s + n));
        let rise = (time * (0.25 + 0.2 * b) + c * 6.0) % 6.0;
        fx::sprite(out, Vec3::new(7.0 + 7.0 * a + (time * 0.5 + c * TAU).sin() * 0.3, rise, -3.5 + 6.0 * b), 0.07 + 0.05 * a, (ember, 0.8 * (1.0 - rise / 6.0)), (0, 0.0, 0.0));
    }
}

/// 문장의 모형과, 그 자리의 외투가 띠는 빛깔.
pub const CRESTS: [(Shape, u32); 5] = [(CrestWind, 0xb48cd0), (CrestGear, 0xd89a40), (CrestCrystal, 0x70c4f0), (CrestFlame, 0xf06030), (CrestCrown, 0xf0c860)];

/// 흔적이 밴 외투의 천. 심장부의 것은 그을렸다.
const CLOTH: [u32; 5] = [0xa898b0, 0xa88858, 0x9cb8c8, 0x5c443c, 0xc0b498];

/// 문장 밑의 고리에 걸린 외투의 꼭대기와 바라보는 쪽.
fn hook(n: usize) -> (Vec3, Quat) {
    (apse(PEGS[n], NICHE - 0.26).with_y(3.34), Quat::from_rotation_y(PEGS[n] - FRAC_PI_2))
}

/// 외투에 남은 흔적. 떨어지고 떠오르는 모양이 저마다 달라 빛깔을 몰라도 가려진다. `at`은 옷걸이의 꼭대기다.
fn trace(out: &mut Vec<Instance>, kind: usize, (at, turn, size): (Vec3, Quat, f32), time: f32, strength: f32) {
    let spot = |x: f32, y: f32, z: f32| at + turn * Vec3::new(x, y, z) * size;
    let own = hex(CRESTS[kind].1);
    for n in 0..18u32 {
        let [a, b, c] = [10_100, 10_200, 10_300].map(|s| random(s + n + kind as u32 * 40));
        let (x, y) = ((a - 0.5) * 0.84, -0.34 - 1.25 * b);
        let part = (time * (0.22 + 0.16 * c) + a).fract();
        match kind {
            // 자락에 붙은 꽃잎과, 둘레를 맴도는 꽃잎
            0 => {
                let (at, spin) = if n < 11 { (spot(x, y, 0.30), a * TAU) } else { (spot(0.0, -1.7 * part, 0.0) + Quat::from_rotation_y(a * TAU + time * 1.4) * Vec3::X * (0.55 + 0.25 * c) * size, time * 3.0 + b * TAU) };
                let (shape, wide) = if n % 4 == 0 { (WindLeaf, 0.5) } else { (Petal, 0.26) };
                let color = if n % 4 == 0 { 0x8ab050 } else { [0xe4c4f4, 0xfff0e0, 0xc8a0e0][n as usize % 3] };
                Rig::new(out, at, turn).lucent(shape, Vec3::ZERO, Quat::from_rotation_z(spin) * Quat::from_rotation_x(1.2), Vec3::splat(wide * size * strength), hex(color));
            }
            // 검은 기름이 흘러 방울져 떨어지고, 톱니가 박혀 있다.
            1 => {
                if n < 9 {
                    let long = 0.24 + 0.30 * c;
                    Rig::new(out, spot(x, y * 0.75 - 0.1, 0.31), turn).lucent(Ball, Vec3::ZERO, Quat::IDENTITY, Vec3::new(0.10, long, 0.05) * size * strength, hex(0x0a0806));
                    let fall = spot(x, -1.55 - 0.75 * part * part, 0.25);
                    Rig::new(out, fall, turn).lucent(Ball, Vec3::ZERO, Quat::IDENTITY, Vec3::new(0.07, 0.11, 0.07) * size * strength, hex(0x0c0a08));
                } else if n < 12 {
                    let (x, y) = [(-0.24, -0.62), (0.26, -0.98), (-0.16, -1.36)][n as usize - 9];
                    Rig::new(out, spot(x, y, 0.33), turn).lucent(Gear, Vec3::ZERO, Quat::from_rotation_z(time * 0.8 * (a - 0.5)), Vec3::splat(0.17 * size * strength), own * 1.3);
                }
            }
            // 수정 가루가 어깨에 앉아 반짝인다.
            2 => {
                if n < 5 {
                    let (x, y, lean) = [(-0.38, -0.36, 0.5), (0.38, -0.36, -0.5), (-0.20, -0.95, 0.3), (0.24, -1.25, -0.2), (0.0, -1.55, 0.1)][n as usize];
                    Rig::new(out, spot(x, y, 0.22), turn).lucent(CrystalCluster, Vec3::ZERO, Quat::from_rotation_z(lean) * Quat::from_rotation_x(0.9), Vec3::splat(0.32 * size * strength), hex(0x9ce4ff) * 1.4);
                }
                let blink = (time * 2.6 + a * TAU).sin().max(0.0);
                fx::sprite(out, spot(x * 1.2, y + 0.1, 0.36), (0.10 + 0.20 * blink) * size, (hex(0xc8f4ff), strength * (0.4 + 0.6 * blink)), (0, 0.0, 0.0));
            }
            // 재가 부스러져 내리고 불티가 오른다. 단은 아직 붉다.
            3 => {
                Rig::new(out, spot(x * 1.1, -1.5 - 0.7 * part, 0.24), turn).lucent(Box, Vec3::ZERO, Quat::from_rotation_z(time + a * TAU), Vec3::splat(0.05 * size * strength), hex(0x8a847c));
                fx::sprite(out, spot(x * 1.1 + 0.06 * (time * 2.0 + b * TAU).sin(), -1.60 + 1.7 * part, 0.34), 0.26 * size, (own, strength * (1.0 - part)), (0, 0.0, 0.0));
                if n < 8 {
                    let glow = 0.55 + 0.35 * (time * 2.2 + a * TAU).sin();
                    fx::sprite(out, spot((n as f32 / 7.0 - 0.5) * 0.86, -1.60, 0.30), 0.55 * size, (hex(0xff4a18), strength * glow), (0, 0.0, 0.0));
                }
            }
            // 깃에 맨 일곱 빛 리본. 두 갈래가 앞으로 늘어져 살랑인다.
            _ => {
                let (tail, row) = (n / 9, n % 9);
                let side = [-1.0, 1.0][tail as usize];
                let sway = 0.05 * (time * 1.8 + row as f32 * 0.7 + tail as f32).sin();
                for (k, color) in crate::throne::RAINBOW.into_iter().enumerate() {
                    let off = (k as f32 - 3.0) * 0.032;
                    Rig::new(out, spot(side * (0.05 + 0.030 * row as f32) + off + sway, -0.42 - 0.125 * row as f32, 0.34), turn).lucent(Box, Vec3::ZERO, Quat::from_rotation_z(side * 0.23), Vec3::new(0.033, 0.135, 0.02) * size * strength, hex(color) * 1.15);
                    if row < 5 {
                        // 매듭의 고리
                        let bend = row as f32 / 4.0 * PI;
                        let far = 0.13 + 0.014 * (k as f32 - 3.0);
                        Rig::new(out, spot(side * (0.15 - far * bend.cos()), -0.36 + far * 0.75 * bend.sin(), 0.35), turn).lucent(Box, Vec3::ZERO, Quat::from_rotation_z(-side * (bend - FRAC_PI_2)), Vec3::new(0.11, 0.018, 0.02) * size * strength, hex(color) * 1.15);
                    }
                }
            }
        }
    }
}

/// 마루의 외투 다섯과 흔적을 비추는 등.
fn robes(out: &mut Vec<Instance>, world: &World, robes: &Robes, time: f32, t: f32) {
    let (gold, warm) = (hex(0xffc060), hex(0xffd898));
    let lit = robes.lamp > 0;
    // 꺼지기 전 두 숨은 깜박여 알린다.
    let bright = if !lit { 0.0 } else if world.solo() && robes.lamp < 120 { 0.55 + 0.45 * (time * 11.0).sin() } else { 1.0 };
    Rig::new(out, PULL, Quat::IDENTITY).lucent(LampCrane, Vec3::ZERO, Quat::IDENTITY, Vec3::new(1.0, 1.12, 1.0), Vec3::splat(1.2));
    let bulb = BEAM + Vec3::Y * 3.68;
    if lit {
        fx::beam(out, bulb - Vec3::Y * 0.1, BEAM + Vec3::Y * 0.05, LIT * 0.62, fx::Style::Tint(warm), if world.traced() { 0.09 } else { 0.30 } * bright);
        fx::sprite(out, bulb, 1.5, (warm, 0.95 * bright), (0, 0.0, 0.0));
        fx::floor(out, BEAM + Vec3::Y * 0.05, LIT * 2.1, (warm, 0.75 * bright), (0, 0.0));
    }
    fx::floor(out, BEAM + Vec3::Y * 0.06, LIT * 2.0, (gold, if lit { 0.55 } else { 0.10 }), (3, 0.0));
    let done = robes.now().is_none();
    // 줄은 붙든 동안 내려와 있다. 붉은 줄과 놋쇠 고리는 이 방에서 여기뿐이다.
    let cord = PULL + Vec3::new(-0.36, 3.84 - if robes.pulled { 0.28 } else { 0.0 }, 0.06);
    Rig::new(out, cord, Quat::from_rotation_z(0.05 * (time * 1.1).sin())).lucent(PullCord, Vec3::ZERO, Quat::IDENTITY, Vec3::new(1.2, 1.5, 1.2), Vec3::splat(1.3));
    if !done {
        fx::sprite(out, cord - Vec3::Y * 1.59, 0.8, (gold, if lit { 0.75 } else { 0.35 + 0.15 * (time * 2.6).sin() }), (0, 0.0, 0.0));
    }

    let faded = Vec3::new(0.62, 0.60, 0.58);
    for n in 0..5 {
        let ((at, turn), color) = (hook(n), hex(CRESTS[n].1));
        let crest = at + turn * Vec3::new(0.0, 1.08, 0.36);
        if robes.full(n) {
            Rig::new(out, at, turn).lucent(LostCoat, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(1.18), hex(CLOTH[n]) * 1.5);
            trace(out, n, (at, turn, 1.18), time, 0.85);
            fx::sprite(out, crest, 1.9, (color, 0.50 + 0.08 * (time * 1.7 + n as f32).sin()), (0, 0.0, 0.0));
        }
    }
    // 사슬. 지금 외투가 빈 갈고리로 돌아오기까지 한 숨 걸린다.
    let drop = 1.0 - (1.0 - robes.age as f32 / LOWER as f32).powi(3);
    let hung = robes.held.is_none() && !done;
    let top = HOIST + Vec3::Y * (2.75 + if hung { 5.0 * (1.0 - drop) } else { 0.6 });
    Rig::new(out, top + Vec3::Y * 0.06, Quat::IDENTITY).turned(CordChain, Vec3::ZERO, Quat::IDENTITY, Vec3::new(1.0, 7.5, 1.0), Vec3::splat(0.8));
    if hung {
        let swing = Quat::from_rotation_z(0.05 * (time * 1.5).sin() + 0.25 * (1.0 - drop) * (time * 5.0).sin());
        Rig::new(out, top, swing).lucent(LostCoat, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(1.18), faded * 1.15);
        if robes.age >= LOWER {
            let ask = 0.45 + 0.18 * (time * 3.0).sin();
            fx::floor(out, HOIST + Vec3::Y * 0.06, 2.1, (gold, ask), (0, 0.0));
            fx::sprite(out, top - Vec3::Y * 0.9, 2.4, (gold, 0.16), (0, 0.0, 0.0));
        }
    }
    if let Some((i, now)) = robes.held.zip(robes.now())
        && let Some(p) = &world.players[i]
    {
        // 든 외투는 머리 옆으로 높이 들어 앞면이 화면을 본다. 등불 밑에 들면 사람 뒤로 떠올라 흔적이 가리지 않고 크게 드러난다.
        let body = p.prev_pos.lerp(p.pos, t);
        let deep = if lit { ((LIT - (body - BEAM).with_y(0.0).length()) / 0.7).clamp(0.0, 1.0) } else { 0.0 };
        let deep = deep * deep * (3.0 - 2.0 * deep);
        let at = (body + Vec3::new(0.62, 1.42, 0.05)).lerp(BEAM + Vec3::new(0.0, 3.4, -0.95), deep);
        let (turn, size) = (Quat::from_rotation_z(-0.06 + 0.05 * (time * 2.2).sin()), 1.05 + 0.30 * deep);
        let shown = world.traced();
        Rig::new(out, at, turn).lucent(LostCoat, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(size), faded.lerp(hex(CLOTH[now]) * 1.9, deep));
        if shown {
            trace(out, now, (at, turn, size), time, deep.max(0.3));
        }
        // 빈 문장마다 걸 자리가 든 사람의 빛깔로 뜬다. 등불의 자리도 부른다.
        let own = hex(COLORS[i]);
        let pulse = 0.50 + 0.20 * (time * 3.4).sin();
        for n in (0..5).filter(|&n| !robes.full(n)) {
            let near = world.errand(i) == Some(Errand::Hang(n));
            fx::floor(out, apse(PEGS[n], NICHE - 1.2) + Vec3::Y * 0.06, if near { 2.0 } else { 1.6 }, (own, if near { 1.0 } else { pulse + 0.2 }), (0, 0.0));
            fx::sprite(out, hook(n).0 + hook(n).1 * Vec3::new(0.0, 1.08, 0.36), 1.7, (own, if near { 0.55 } else { 0.16 }), (0, 0.0, 0.0));
        }
        if !shown {
            fx::floor(out, BEAM + Vec3::Y * 0.07, LIT * 2.1, (own, pulse + 0.2), (0, 0.0));
        }
    }
    // 제 문장이 아니면 외투가 미끄러져 천장으로 걷힌다.
    let (peg, coat, age) = robes.slip;
    if age < SLIP {
        let part = (age as f32 + t) / SLIP as f32;
        let (at, turn) = hook(peg);
        let up = ((part - 0.35) / 0.65).max(0.0).powi(2);
        let shake = if part < 0.35 { 0.18 * (time * 38.0).sin() } else { 0.0 };
        let at = at + turn * Vec3::new(0.0, 6.5 * up, 0.25 + 0.5 * up);
        Rig::new(out, at, turn * Quat::from_rotation_z(shake)).lucent(LostCoat, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(1.18), faded);
        trace(out, coat, (at, turn, 1.18), time, 0.6 * (1.0 - up));
    }
    // 등불과 어둠 사이를 떠도는 먼지
    for n in 0..44 {
        let [a, b, c] = [10_600, 10_700, 10_800].map(|s| random(s + n));
        let near = n % 2 == 0;
        let middle = if near { BEAM } else { Vec3::new(10.0, 0.0, -0.5) };
        let far = if near { LIT } else { 6.0 };
        let at = middle + Quat::from_rotation_y(a * TAU + time * 0.06) * Vec3::X * far * b.sqrt() + Vec3::Y * (5.0 - (time * 0.12 + c * 5.0) % 4.8);
        fx::sprite(out, at, 0.05 + 0.04 * c, (warm, if near { 0.15 + 0.7 * bright } else { 0.28 }), (0, 0.0, 0.0));
    }
}

/// 마루의 지팡이에 매단 보관표 다발. 걸음 없이도 천장에서 내려온 바람에 흔들린다.
pub fn tags(out: &mut Vec<Instance>, at: Vec3, turn: Quat, tall: f32, time: f32) {
    let swing = Quat::from_rotation_z(0.10 * (time * 1.2).sin() + 0.03 * (time * 3.7).sin());
    Rig::new(out, at, turn).lucent(TagBunch, Vec3::ZERO, swing, Vec3::splat(tall * 0.95), Vec3::splat(1.3));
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
    // 놋쇠 바퀴가 레일을 구른다.
    (0.30, &[Note::new(&TAIKO, 0.0, 0.32, 70.0, 62.0, 0.9), Note::new(&IRON, 0.02, 0.10, 240.0, 230.0, 0.35), Note::new(&HISS, 0.0, 0.34, 700.0, 520.0, 0.4)]),
    // 흉내가 이를 딱딱 부딪친다.
    (0.45, &[Note::new(&WOOD, 0.0, 0.05, 520.0, 430.0, 1.0), Note::new(&WOOD, 0.11, 0.05, 560.0, 450.0, 1.0), Note::new(&WOOD, 0.22, 0.05, 500.0, 410.0, 1.0), Note::new(&WOOD, 0.33, 0.06, 540.0, 380.0, 1.1), Note::new(&TAIKO, 0.0, 0.3, 120.0, 80.0, 0.6)]),
    // 궤짝들이 미끄러져 자리를 바꾼다.
    (0.45, &[Note::new(&HISS, 0.0, 0.9, 1200.0, 420.0, 0.8), Note::new(&TAIKO, 0.05, 0.8, 84.0, 60.0, 0.9), Note::new(&WOOD, 1.1, 0.07, 260.0, 180.0, 0.9)]),
    // 진짜가 열린다.
    (0.60, &[Note::new(&WOOD, 0.0, 0.08, 220.0, 150.0, 0.8), Note::new(&TOLL, 0.10, 1.2, 587.0, 587.0, 0.7), Note::new(&TOLL, 0.24, 1.2, 740.0, 740.0, 0.6), Note::new(&TOLL, 0.38, 1.6, 880.0, 880.0, 0.7)]),
    // 인장 하나가 찍힌다.
    (0.55, &[Note::new(&TAIKO, 0.0, 0.3, 110.0, 58.0, 1.3), Note::new(&HISS, 0.02, 0.4, 3200.0, 1200.0, 0.6)]),
    // 계약이 맺어진다.
    (0.65, &[Note::new(&TAIKO, 0.0, 0.7, 74.0, 36.0, 1.4), Note::new(&TOLL, 0.05, 2.0, 147.0, 147.0, 1.0), Note::new(&TOLL, 0.30, 1.8, 156.0, 156.0, 0.5), Note::new(&CELLO, 0.2, 1.2, 73.0, 69.0, 0.9)]),
    // 물린다.
    (0.45, &[Note::new(&HISS, 0.0, 0.5, 2400.0, 700.0, 0.8), Note::new(&CELLO, 0.05, 0.6, 131.0, 147.0, 0.7)]),
    // 빚이 재가 된다.
    (0.55, &[Note::new(&IRON, 0.0, 0.12, 420.0, 380.0, 0.9), Note::new(&HISS, 0.05, 0.8, 1800.0, 500.0, 0.6), Note::new(&TOLL, 0.15, 1.4, 294.0, 294.0, 0.8), Note::new(&TOLL, 0.35, 1.6, 440.0, 440.0, 0.7)]),
    // 등불이 켜진다.
    (0.45, &[Note::new(&IRON, 0.0, 0.06, 520.0, 480.0, 0.7), Note::new(&HISS, 0.04, 0.35, 2600.0, 1400.0, 0.5), Note::new(&TOLL, 0.06, 0.8, 392.0, 392.0, 0.4)]),
    // 옷자락이 사슬에서 미끄러진다.
    (0.45, &[Note::new(&HISS, 0.0, 0.30, 1100.0, 1900.0, 0.9), Note::new(&IRON, 0.02, 0.10, 760.0, 700.0, 0.5)]),
    // 제 고리에 걸린다.
    (0.60, &[Note::new(&WOOD, 0.0, 0.07, 280.0, 210.0, 0.9), Note::new(&HISS, 0.02, 0.25, 1500.0, 800.0, 0.5), Note::new(&TOLL, 0.10, 1.4, 330.0, 330.0, 0.8), Note::new(&TOLL, 0.28, 1.4, 494.0, 494.0, 0.5)]),
    // 고리에서 미끄러져 걷힌다.
    (0.45, &[Note::new(&HISS, 0.0, 0.45, 1700.0, 600.0, 0.9), Note::new(&CELLO, 0.08, 0.5, 156.0, 139.0, 0.7), Note::new(&IRON, 0.35, 0.4, 300.0, 380.0, 0.4)]),
    // 다섯 벌이 모두 제자리에 걸렸다.
    (0.70, &[Note::new(&WOOD, 0.0, 0.07, 280.0, 210.0, 0.9), Note::new(&TOLL, 0.10, 1.8, 247.0, 247.0, 0.9), Note::new(&TOLL, 0.35, 1.8, 330.0, 330.0, 0.8), Note::new(&TOLL, 0.60, 2.0, 494.0, 494.0, 0.8), Note::new(&CELLO, 0.2, 1.8, 123.0, 123.0, 0.7)]),
];

/// 서리의 지팡이에 매단 소리굽쇠. 가끔 저 혼자 떨며 운다.
pub fn fork(out: &mut Vec<Instance>, at: Vec3, turn: Quat, tall: f32, time: f32) {
    let hum = ((time * 0.6).sin() - 0.6).max(0.0) / 0.4;
    let swing = Quat::from_rotation_z(0.10 * (time * 1.3).sin() + 0.03 * hum * (time * 55.0).sin());
    Rig::new(out, at, turn).lucent(FrostFork, Vec3::ZERO, swing, Vec3::splat(tall), Vec3::splat(1.2));
    fx::sprite(out, at + turn * swing * Vec3::NEG_Y * 0.62 * tall, 0.8 + 0.5 * hum, (hex(0x9cdcff), 0.35 + 0.35 * hum), (0, 0.0, 0.0));
}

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
        GRAB | LAMP => {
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
        ROLL => {
            if let Some(p) = run(26.0) {
                for k in 0..3 {
                    fx::puff(out, at + Quat::from_rotation_y(k as f32 * 2.1 + seed as f32) * Vec3::X * 0.8 + Vec3::Y * 0.4, 0.6, hex(0xb8ccd8) * 0.5, (seed + k, p));
                }
            }
        }
        TRUE | PAID | HANG | HOME => {
            if let Some(p) = run(60.0) {
                fx::sprite(out, at, 1.5 + 3.5 * p, (gold, 0.8 * (1.0 - p)), (0, 0.0, 0.0));
                fx::sparks(out, at, age, (18, 3.4), seed);
            }
        }
        STAMP | SIGN => {
            if let Some(p) = run(44.0) {
                let wide = if n == SIGN { 6.0 } else { 2.2 };
                fx::sprite(out, at, 0.6 + wide * p, (hex(0xff4a2a), 0.9 * (1.0 - p)), (0, 0.0, 0.0));
                fx::sparks(out, at, age, (if n == SIGN { 22 } else { 8 }, 2.6), seed);
            }
        }
        VOID | RATTLE | SLIP | TAKE => {
            if let Some(p) = run(36.0) {
                for k in 0..4 {
                    let way = Quat::from_rotation_y(k as f32 * FRAC_PI_2 + seed as f32) * Vec3::X;
                    fx::puff(out, at + way * (0.4 + 0.8 * p) - Vec3::Y * 0.4, 0.8, hex(0x8e9aa8) * 0.7, (seed + k, p));
                }
            }
        }
        _ => {}
    }
}
