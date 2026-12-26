//! 가게들에 새로 짓는 장치의 모형과 그림과 소리. 칸마다의 뜻은 `crate::works::Works`에 있다.

use glam::{Mat3, Mat4, Quat, Vec3};
use sim::World;
use sim::castle::Place;
use sim::shop::{ALTAR, CHESTS, DEED, DIAL, DIE, Dice, GLASS, Glass, KEY_REACH, KEYS, MIXED, PIT, PLEDGE, Pact, RATTLE, RING, SHUTTER, TIGHT, Trick, around, die, side};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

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
];

pub const WORKS: Works = Works { kits: &[(include_bytes!("../../assets/dressing/shops.glb"), KIT)], standing: &[], plain: &[], jutting: &[], scene, cue, sounds: SOUNDS };

fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let Some((keep, Some(trick))) = world.level.floor.as_ref().map(|f| (f.keep, f.trick)) else { return };
    match keep {
        Place::Hub => dice(out, world, &trick.dice, time, t),
        Place::Clock => hand(out, world, &trick, time, t),
        Place::Crystal => glass(out, world, &trick.glass, time),
        Place::Heart => pact(out, world, &trick.pact, time),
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

/// 궤짝 하나. `gape`는 뚜껑이 들린 각이고, 흉내에게는 이빨이 있다.
fn chest(rig: &mut Rig, at: Vec3, turn: Quat, size: f32, gape: f32, teeth: bool, tint: Vec3) {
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
        for (from, to) in [(glass.at + 0.10, glass.at + 0.26), (glass.at - 0.10, glass.at - 0.26)] {
            fx::floor(out, around((from + to) / 2.0, 9.0) + Vec3::Y * 0.06, 1.2, (gold, 0.5), (3, 0.0));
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
        // 조건은 처음부터 모두 적혀 있다.
        let ink = if signed.is_some() { 0x7a100c } else { 0x24140e };
        for (words, y, tall) in [("외상 계약", -0.55, 0.46), ("물건 하나를 절반 값에", -1.12, 0.245), ("나머지를 갚거나", -1.62, 0.245), ("보스가 쓰러질 때까지", -1.99, 0.245), ("과일은 절반만 듣는다", -2.36, 0.245), ("오직 한 번", -2.86, 0.245)] {
            carve(out, words, at(0.0, y, 0.10), sway, tall, ink);
        }
    }
    let solo = world.solo();
    let hands = |k: usize| if solo { world.players[k].is_some() } else { true };
    // 서명한 사람 수만큼 인장이 찍혀 있다.
    if signed.is_some() && !done {
        for k in (0..2).filter(|&k| hands(k)) {
            let seat = at(if solo { 0.0 } else { [-0.62, 0.62][k] }, -3.68, 0.12);
            Rig::new(out, seat, sway).lucent(WaxHand, Vec3::ZERO, Quat::from_rotation_z([0.12, -0.14][k]), Vec3::splat(1.35), hex(0xe03020));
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
        ROLL => {
            if let Some(p) = run(26.0) {
                for k in 0..3 {
                    fx::puff(out, at + Quat::from_rotation_y(k as f32 * 2.1 + seed as f32) * Vec3::X * 0.8 + Vec3::Y * 0.4, 0.6, hex(0xb8ccd8) * 0.5, (seed + k, p));
                }
            }
        }
        TRUE | PAID => {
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
        VOID | RATTLE => {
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
