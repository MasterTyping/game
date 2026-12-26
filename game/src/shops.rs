//! 층마다 다른 가게의 그림. 정원의 가게는 바람 장수 달래가 지키는, 마른 우물을 두른 여덟모 방이다.

use glam::{Quat, Vec3};
use sim::World;
use sim::castle::{Floor, Place};
use sim::chat::Folk;
use sim::story::Speaker;
use sim::shop::{BLOW, DRIFT_WAY, GALES, Gale, WELL, WELL_WIDE};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

pub mod works;

use crate::dressing::gothic;
use crate::fx;
use crate::models::{Rig, hex, instance, random};
use crate::render::{BRICK, GLOW, Instance, PLAIN, STONE, WOOD};
use crate::shapes::Shape::*;

/// 물건을 얹은 상의 상보와 값표에 곱하는 빛깔, 값표의 크기, 지갑 깃발의 자리와 도는 각과 크기.
pub struct Counter {
    pub cloth: Vec3,
    pub tag: Vec3,
    pub tall: f32,
    pub purse: (Vec3, f32, f32),
}

pub fn counter(keep: Place) -> Counter {
    match keep {
        // 달래의 가게는 상과 값표가 방을 둘러 놓여 눈에 가까우므로, 낡고 작은 것을 쓴다. 지갑은 북서쪽 벽에 건다.
        Place::Garden => Counter { cloth: Vec3::new(0.12, 0.17, 0.16), tag: Vec3::new(0.20, 0.155, 0.10), tall: 0.8, purse: (Vec3::new(5.75, 4.3, -4.25), FRAC_PI_4, 0.8) },
        _ => Counter { cloth: Vec3::ONE, tag: Vec3::ONE, tall: 1.4, purse: (Vec3::new(12.15, 4.9, -6.2), 0.0, 1.2) },
    }
}

/// 움직이지 않는 것을 놓는다.
pub fn decor(out: &mut Vec<Instance>, keep: Place) {
    match keep {
        Place::Garden => well(out),
        _ => cellar(out),
    }
}

/// 바닥을 `decor`가 따로 그리는 가게인지. 달래의 가게는 우물이 뚫려 있다.
pub fn floored(keep: Place) -> bool {
    keep == Place::Garden
}

/// 가게를 보는 두더지. 몸은 같고 옷과 짐이 다르다.
pub fn keeper(out: &mut Vec<Instance>, world: &World, floor: &Floor, folk: &Folk, time: f32) {
    let mori = folk.who == Speaker::Keeper;
    // 늙은 숨을 쉬느라 천천히 부푼다. 발은 바닥에 붙어 있다.
    // 이야기하는 동안은 두 사람 쪽으로 돌아선다.
    let near: Vec<Vec3> = world.players.iter().flatten().map(|p| p.pos - folk.pos).collect();
    let yaw = if world.talk.is_some() && !near.is_empty() { near.iter().sum::<Vec3>() } else if mori { Vec3::new(0.35, 0.0, 1.0) } else { DALLAE_FRONT };
    let (turn, tall) = (Quat::from_rotation_y((-yaw.x).atan2(-yaw.z)), 1.3 * (1.0 + (time * 1.3).sin() * 0.006));
    let at = folk.pos + Vec3::Y * 1.22 * tall;
    // 달래의 털과 누더기는 어두워, 구석에서도 먼저 눈에 띄게 밝힌다.
    let (body, light) = if mori { (Mole, 1.0) } else { (Dallae, 1.7) };
    out.push(instance(body, at, turn, Vec3::splat(tall), Vec3::splat(light).extend(1.0), PLAIN));
    // 안경이나 두건 속에서 타는 눈
    for side in [-0.165, 0.165] {
        out.push(instance(Ball, at + turn * Vec3::new(side, 0.553, -0.625) * tall, Quat::IDENTITY, Vec3::splat(0.05), hex(if mori { 0xffa040 } else { 0xa8e070 }).extend(1.0), GLOW));
    }
    if !mori {
        pinwheel(out, floor, at + turn * Vec3::new(1.07, 0.94, -0.76) * tall, turn, tall, time);
        return;
    }
    // 지팡이에 건 등불. 자리는 `bosses.py`의 등과 같다.
    let lamp = at + turn * Vec3::new(1.07, 0.58, -0.54) * tall;
    let waver = 1.0 + 0.10 * (time * 7.3).sin() * (time * 3.1).sin();
    out.push(instance(Ball, lamp, Quat::IDENTITY, Vec3::new(0.10, 0.19, 0.10) * waver, hex(0xffa040).extend(1.0), GLOW));
    fx::sprite(out, lamp, 1.7 * waver, (hex(0xff8a30), 0.55), (0, 0.0, 0.0));
}

/// 달래는 우물을 내려다보며 비스듬히 선다.
const DALLAE_FRONT: Vec3 = Vec3::new(-0.75, 0.0, 0.85);

/// `n`번째 벽의 앞에 놓는 자리. 0이 북쪽이고 서쪽으로 돈다. `side`는 벽을 따라 오른쪽, `out`은 벽에서 떨어진 거리다.
fn wall(n: u32, side: f32, y: f32, out: f32) -> (Vec3, Quat) {
    let turn = Quat::from_rotation_y(n as f32 * FRAC_PI_4);
    (WELL + turn * Vec3::new(side, y, out - WELL_WIDE), turn)
}

/// 봉한 단지. 밀랍을 싼 천의 빛깔이 저마다 다르다.
fn jar(rig: &mut Rig, at: Vec3, turn: Quat, size: f32, seed: u32) {
    let cloth = [0xc8b690, 0x8e9a7c, 0xa88468, 0x8a94a4][seed as usize % 4];
    let shade = 0.75 + 0.35 * random(seed + 7);
    rig.turned(WindJar, at, turn, Vec3::splat(size), Vec3::splat(shade));
    rig.turned(JarCap, at, turn, Vec3::splat(size), hex(cloth));
}

/// 달래의 가게. 움직이지 않는 것을 놓는다.
fn well(out: &mut Vec<Instance>) {
    let lamp = hex(gothic::style(Place::Shop).lamp);
    let mut rig = Rig { material: PLAIN, ..Rig::new(out, Vec3::ZERO, Quat::IDENTITY) };
    // 우물을 겹겹이 두른 판석
    for n in 0..4 {
        rig.turned(WellPaving, WELL + Vec3::Y * 0.02, Quat::from_rotation_y(n as f32 * FRAC_PI_2), Vec3::ONE, Vec3::ONE);
    }
    // 우물의 난간과 끝없이 내려가는 어둠
    rig.turned(WellHead, WELL, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    rig.material = STONE;
    for n in 0..8 {
        let turn = Quat::from_rotation_y(n as f32 * FRAC_PI_4);
        for y in [-0.9, -2.7] {
            rig.turned(Box, WELL + turn * Vec3::new(0.0, y, -1.13), turn, Vec3::new(0.95, 1.8, 0.35), Vec3::splat(if y > -1.0 { 0.10 } else { 0.03 }));
        }
    }
    rig.turned(Cylinder, WELL - Vec3::Y * 3.0, Quat::IDENTITY, Vec3::new(2.6, 0.1, 2.6), Vec3::splat(0.004));
    rig.material = PLAIN;

    // 단지를 얹은 돌
    rig.material = STONE;
    for (n, (_, at)) in GALES.into_iter().enumerate() {
        for (wide, tall) in [(1.3, 0.14), (1.06, 0.27)] {
            rig.turned(Cylinder, at + Vec3::Y * tall / 2.0, Quat::from_rotation_y(n as f32), Vec3::new(wide, tall, wide), Vec3::splat(0.2 + 0.02 * n as f32));
        }
    }
    rig.material = PLAIN;

    // 벽마다 시렁에 봉한 단지가 늘어섰다. 북쪽은 나가는 문이다.
    for (n, side, y) in [(1, 0.3, 1.9), (2, 1.2, 2.0), (6, -1.2, 2.0), (7, 0.1, 2.3)] {
        let (at, turn) = wall(n, side, y, 0.42);
        rig.turned(Shelf, at, turn, Vec3::ONE, Vec3::splat(0.55));
    }
    for (n, side, y) in [(1, 0.3, 3.0), (2, 1.2, 3.3), (6, -1.2, 3.3), (7, 0.1, 3.5), (7, 0.1, 4.7)] {
        let (at, turn) = wall(n, side, y, 0.36);
        rig.material = WOOD;
        rig.turned(Box, at - Vec3::Y * 0.05, turn, Vec3::new(2.9, 0.09, 0.56), Vec3::splat(0.42));
        rig.material = PLAIN;
        for end in [-1.15, 1.15] {
            let (at, _) = wall(n, side + end, y - 0.08, 0.02);
            rig.turned(HallCorbel, at, turn, Vec3::new(0.18, 0.32, 0.85), Vec3::splat(0.5));
        }
        for k in 0..5 {
            let luck = n * 31 + (y * 10.0) as u32 * 7 + k;
            if random(luck) < 0.2 {
                continue;
            }
            let (at, turn) = wall(n, side + (k as f32 - 2.0) * 0.56 + (random(luck + 40) - 0.5) * 0.08, y, 0.36);
            jar(&mut rig, at, turn * Quat::from_rotation_y(random(luck + 80) * TAU), 0.46 + 0.16 * random(luck + 120), luck);
        }
    }
    // 천장의 갈비뼈에 매단 단지. 바람이 불면 서로 부딪쳐 운다.
    for (n, (x, z, y, size)) in [(-5.2, -0.4, 5.0, 0.6), (-1.9, -4.9, 5.6, 0.5), (2.1, -4.8, 5.2, 0.6), (5.0, -0.7, 5.3, 0.5), (2.7, -5.1, 5.9, 0.42)].into_iter().enumerate() {
        let at = WELL + Vec3::new(x, y, z);
        rig.turned(CordRope, at + Vec3::Y * 0.9 * size, Quat::IDENTITY, Vec3::new(0.6, 5.0, 0.6), Vec3::splat(0.6));
        jar(&mut rig, at, Quat::from_rotation_y(n as f32), size, n as u32 + 3);
    }
    // 벽을 타고 내려온 마른 덩굴과 무너진 귀퉁이
    for (n, side, y) in [(1, 1.9, 6.6), (2, 2.3, 6.6), (7, -2.0, 6.8), (6, -2.4, 6.4), (0, -2.1, 6.4)] {
        let (at, turn) = wall(n, side, y, 0.12);
        rig.turned(VineCurtain, at, turn, Vec3::new(1.1, 1.5, 1.0), Vec3::new(0.62, 0.66, 0.5));
    }
    for (shape, n, side, out, turn, size) in [
        (ClayPots, 1, -1.7, 0.75, 0.4, 1.0),
        (Sacks, 2, -1.9, 0.75, -0.2, 0.85),
        (PlanterBox, 3, 0.9, 0.55, 0.1, 1.1),
        (WateringCans, 3, -0.9, 0.8, 1.9, 1.0),
        (HighChair, 7, 1.5, 0.8, 0.35, 1.0),
        (RootTangle, 5, -0.6, 0.5, 0.0, 1.0),
        (Barrels, 6, -2.0, 0.7, 0.3, 0.8),
        (Rubble, 5, 1.6, 0.9, 1.0, 1.2),
        (FernClump, 3, 2.3, 0.7, 0.0, 1.1),
        (FernClump, 5, 2.2, 0.8, 2.0, 0.9),
        (FernClump, 1, 2.3, 0.6, 1.0, 0.8),
    ] {
        let (at, face) = wall(n, side, 0.03, out);
        rig.turned(shape, at, face * Quat::from_rotation_y(turn), Vec3::splat(size), Vec3::splat(0.8));
    }
    // 우물 곁에 풀어 둔 두레박
    rig.turned(WellBucket, WELL + Vec3::new(-0.2, 0.92, -2.35), Quat::from_rotation_y(0.7), Vec3::splat(0.52), Vec3::splat(0.75));
    // 촛불
    for (n, side) in [(1, 2.35), (7, -2.35), (2, -2.5), (6, 2.3)] {
        let (at, turn) = wall(n, side, 0.03, 0.55);
        gothic::candelabrum(rig.out, at, turn, lamp);
    }
    for (n, side, y) in [(0, -2.2, 3.2), (0, 2.2, 3.2)] {
        let (at, turn) = wall(n, side, y, 0.0);
        gothic::lamp(rig.out, at, turn, 0.0, gothic::style(Place::Shop).lamp);
    }
    // 달래의 얼굴을 비추는 등
    rig.turned(ChainLamp, WELL + Vec3::new(3.1, 5.3, -1.7), Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    fx::sprite(rig.out, WELL + Vec3::new(3.1, 4.1, -1.7), 0.9, (lamp, 0.6), (0, 0.0, 0.0));
    let face = WELL + Vec3::new(5.7, 0.03, -0.7);
    gothic::candelabrum(rig.out, face, Quat::from_rotation_y(-FRAC_PI_2), lamp);
    for at in [Vec3::new(1.02, 0.74, 0.62), Vec3::new(-0.72, 0.74, -0.98)] {
        rig.turned(Candles, WELL + at, Quat::from_rotation_y(at.x), Vec3::splat(0.7), Vec3::ONE);
        fx::sprite(rig.out, WELL + at + Vec3::Y * 0.35, 0.6, (lamp, 0.7), (0, 0.0, 0.0));
    }
}

/// 모리의 상점. 홀 밑의 둥근 천장 지하실에 책장과 짐과 화로를 벽으로 붙여 놓는다.
fn cellar(out: &mut Vec<Instance>) {
    let lamp = hex(gothic::style(Place::Shop).lamp);
    let (east, west) = (Quat::from_rotation_y(FRAC_PI_2), Quat::from_rotation_y(-FRAC_PI_2));
    let mut rig = Rig { material: BRICK, ..Rig::new(out, Vec3::ZERO, Quat::IDENTITY) };
    // 물건 뒤의 막힌 홍예와, 천장의 갈비뼈를 받치는 받침돌
    rig.turned(HallArcade, Vec3::new(12.0, 0.0, -7.0), Quat::IDENTITY, Vec3::new(1.15, 1.0, 1.0), Vec3::ONE);
    for x in [7.0, 13.0] {
        rig.turned(HallCorbel, Vec3::new(x, 6.0, -7.0), Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    }
    rig.material = PLAIN;
    for (shape, at, turn, size) in [
        (Bookcase, Vec3::new(6.0, 0.0, -7.0), Quat::IDENTITY, 1.0),
        (Bookcase, Vec3::new(0.0, 0.0, 0.6), east, 1.0),
        (Barrels, Vec3::new(18.7, 0.0, -1.6), west, 1.0),
        (CrateStack, Vec3::new(19.95, 0.0, 1.2), west, 1.0),
        (Sacks, Vec3::new(18.6, 0.0, 2.9), west, 1.0),
        (Shelf, Vec3::new(18.4, 5.07, -6.6), Quat::IDENTITY, 1.0),
    ] {
        rig.turned(shape, at, turn, Vec3::splat(size), Vec3::ONE);
    }
    rig.turned(Suitcase, Vec3::new(6.2, 0.0, -4.6), Quat::from_rotation_y(0.5), Vec3::splat(1.4), hex(0x8a8078));
    // 깔개의 붉은 무늬를 식힌다.
    rig.turned(Rug, Vec3::new(11.0, 0.02, 1.0), Quat::IDENTITY, Vec3::new(5.1, 1.0, 3.2), hex(0x7f8aa6));
    // 지갑 깃발을 드리운 쇠막대
    for x in [10.6, 13.7] {
        rig.turned(Cylinder, Vec3::new(x, 6.9, -6.2), Quat::IDENTITY, Vec3::new(0.05, 4.2, 0.05), hex(0x14161a));
    }
    for x in [2.98, 10.0, 17.02] {
        let hook = Vec3::new(x, 9.5, -0.73);
        rig.turned(Chandelier, hook, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
        gothic::flames(rig.out, Flames, hook, Quat::IDENTITY, Vec3::ONE, lamp);
    }
    for at in [Vec3::new(7.4, 0.0, -6.2), Vec3::new(16.9, 0.0, -6.2)] {
        rig.turned(Candles, at, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
        fx::sprite(rig.out, at + Vec3::Y * 0.5, 0.8, (lamp, 0.7), (0, 0.0, 0.0));
    }
    let fire = Vec3::new(18.3, 0.0, -5.7);
    rig.turned(Brazier, fire, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    fx::sprite(rig.out, fire + Vec3::Y * 1.3, 1.5, (lamp, 0.7), (0, 0.0, 0.0));
    for at in [Vec3::new(4.5, 0.0, -6.2), Vec3::new(0.8, 0.0, -2.6)] {
        gothic::candelabrum(rig.out, at, Quat::IDENTITY, lamp);
    }
    gothic::lamp(rig.out, Vec3::new(0.0, 3.6, 2.6), east, 0.0, gothic::style(Place::Shop).lamp);
    gothic::lamp(rig.out, Vec3::new(20.0, 3.6, -3.6), west, 0.0, gothic::style(Place::Shop).lamp);
}

/// 부는 바람과, 얼마나 세게 부는지(0~1). 일고 잦아드는 동안 부드럽게 바뀐다.
fn blowing(floor: &Floor) -> (Option<Gale>, f32) {
    let Some(trick) = floor.trick else { return (None, 0.0) };
    (trick.gale, (trick.left as f32 / 40.0).min(1.0))
}

/// 달래의 지팡이에 꽂은 바람개비. 지금 부는 바람을 따라 돈다.
fn pinwheel(out: &mut Vec<Instance>, floor: &Floor, at: Vec3, turn: Quat, tall: f32, time: f32) {
    let speed = match blowing(floor).0 {
        None => 0.7,
        Some(Gale::Hush) => 0.0,
        Some(Gale::Lift) => 3.0,
        Some(_) => 11.0,
    };
    let mut rig = Rig::new(out, at, turn);
    rig.turned(Pinwheel, Vec3::ZERO, Quat::from_rotation_y(PI) * Quat::from_rotation_z(time * speed), Vec3::splat(0.34 * tall), hex(0x8e8068) * 0.8);
}

/// 가게마다 매 프레임 움직이는 것.
pub fn scene(out: &mut Vec<Instance>, floor: &Floor, time: f32) {
    if floor.keep == Place::Garden {
        gales(out, floor, time);
    }
}

/// 단지와, 방 안을 떠도는 꽃잎과 먼지. 부는 바람마다 다르게 난다.
fn gales(out: &mut Vec<Instance>, floor: &Floor, time: f32) {
    let (gale, power) = blowing(floor);
    let glow = hex(0xbff4ff);
    for (n, (own, at)) in GALES.into_iter().enumerate() {
        let mut rig = Rig::new(out, at + Vec3::Y * 0.26, Quat::from_rotation_y(n as f32 * 1.7));
        if gale != Some(own) {
            // 봉한 단지는 속의 바람 때문에 가끔 떤다.
            let shiver = (time * 31.0 + n as f32).sin() * ((time * 0.7 + n as f32 * 1.9).sin() - 0.8).max(0.0) * 0.12;
            jar(&mut rig, Vec3::ZERO, Quat::from_rotation_z(shiver), 0.92, n as u32);
            continue;
        }
        rig.turned(WindJar, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(0.92), Vec3::ONE);
        // 벗겨 낸 천은 발치에 떨어져 있다.
        rig.turned(JarCap, Vec3::new(0.62, 0.28, 0.35), Quat::from_rotation_x(2.6), Vec3::splat(0.92), hex([0xc8b690, 0x8e9a7c, 0xa88468, 0x8a94a4][n]));
        fx::sprite(out, at + Vec3::Y * 1.15, 1.4 * power, (glow, 0.55), (0, 0.0, 0.0));
    }
    let Some(gale) = gale else {
        drift(out, 14, |a, b, c| (WELL + Quat::from_rotation_y(a * TAU + time * 0.05) * Vec3::X * (1.5 + 4.5 * b) + Vec3::Y * (5.5 - (time * 0.25 + c * 5.5) % 5.5), time * 0.8 + c * TAU, 1.0));
        return;
    };
    match gale {
        // 기둥과 꽃잎은 `winds`를 그리는 곳에서 그린다. 여기서는 방 안의 것이 우물로 빨려들어 솟는다.
        Gale::Lift => drift(out, 60, |a, b, c| {
            let t = (time * (0.45 + 0.3 * b) + c).fract();
            let far = if t < 0.45 { 5.5 - (5.5 - 1.2) * (t / 0.45) } else { 1.2 + (t - 0.45) * 2.2 };
            let high = if t < 0.45 { 0.25 + 0.6 * t } else { 0.6 + (t - 0.45) * 13.0 };
            (WELL + Quat::from_rotation_y(a * TAU + t * 2.6) * Vec3::X * far + Vec3::Y * high, time * 6.0 + b * TAU, power)
        }),
        Gale::Push => {
            let across = DRIFT_WAY.cross(Vec3::Y);
            let along = Quat::from_rotation_arc(Vec3::Y, DRIFT_WAY);
            for (side, y, wide) in [(-2.6, 1.5, 1.5), (2.4, 1.9, 1.9)] {
                fx::swirl(out, WELL + across * side + Vec3::Y * y, along, wide, 11.0, 0.5 * power);
            }
            drift(out, 80, |a, b, c| {
                let t = (time * (1.1 + 0.6 * b) + c).fract();
                let high = 0.3 + 4.2 * b * b + 0.25 * (t * 9.0 + a * TAU).sin();
                (WELL + DRIFT_WAY * (t * 13.0 - 6.5) + across * (a - 0.5) * 10.0 + Vec3::Y * high, time * 14.0 + a * TAU, power)
            });
            streaks(out, power, |a, b| {
                let t = (time * 1.3 + a * 7.0).fract();
                (WELL + DRIFT_WAY * (t * 12.0 - 6.0) + across * (a - 0.5) * 9.0 + Vec3::Y * (0.5 + 3.4 * b), DRIFT_WAY, (t * PI).sin())
            });
        }
        Gale::Whirl => {
            let ring = |a: f32, b: f32, fast: f32| {
                let turn = Quat::from_rotation_y(-(time * fast / (0.5 + b * 0.5) + a * TAU));
                (WELL + turn * Vec3::X * (1.7 + 3.9 * b), turn * Vec3::NEG_Z)
            };
            for (wide, tall, y) in [(2.6, 3.4, 1.9), (4.8, 1.6, 1.0)] {
                fx::swirl(out, WELL + Vec3::Y * y, Quat::IDENTITY, wide, tall, 0.5 * power);
            }
            drift(out, 90, |a, b, c| (ring(a, b, 2.4).0 + Vec3::Y * (0.3 + 4.4 * c * (1.0 - 0.6 * b)), time * 12.0 + c * TAU, power));
            streaks(out, power, |a, b| {
                let (at, way) = ring(a, b, 2.4);
                (at + Vec3::Y * (0.5 + 3.2 * (a * 5.0).fract()), way, 0.9)
            });
        }
        // 꽃잎이 허공에 멎는다. 시간을 쓰지 않는다.
        Gale::Hush => {
            drift(out, 80, |a, b, c| (WELL + Quat::from_rotation_y(a * TAU) * Vec3::X * (0.6 + 5.2 * b.sqrt()) + Vec3::Y * (0.5 + 4.6 * c), c * 20.0, power));
            // 허공에 멎은 먼지가 달빛을 받아 빛난다.
            for n in 0..40 {
                let [a, b, c] = [8100, 8300, 8500].map(|s| random(s + n));
                let at = WELL + Quat::from_rotation_y(a * TAU) * Vec3::X * 5.4 * b.sqrt() + Vec3::Y * (0.4 + 4.0 * c);
                fx::sprite(out, at, 0.22 + 0.14 * a, (hex(0xc4d4f0), 0.8 * power), (0, 0.0, 0.0));
            }
            let rest = floor.trick.map_or(0, |t| t.left) as f32 / BLOW as f32;
            for n in 0..3 {
                let wide = 3.0 + n as f32 * 3.4 + rest * 0.6;
                fx::floor(out, WELL + Vec3::Y * 0.1, wide, (hex(0x9fb4d8), 0.22 * power), (3, 0.0));
            }
        }
    }
}

/// 마른 꽃잎과 잎사귀 `count`장. `place`는 고른 수 셋으로 자리와 도는 각과 크기를 정한다.
fn drift(out: &mut Vec<Instance>, count: u32, place: impl Fn(f32, f32, f32) -> (Vec3, f32, f32)) {
    for n in 0..count {
        let [a, b, c] = [7100, 7300, 7500].map(|s| random(s + n));
        let (at, spin, size) = place(a, b, c);
        let turn = Quat::from_rotation_y(a * TAU) * Quat::from_rotation_x(spin) * Quat::from_rotation_z(spin * 0.6);
        let (shape, wide, color) = if n % 3 == 0 { (WindLeaf, 0.5, 0xb0985c) } else { (Petal, 0.2, [0xcdb4dc, 0xf0e6d0, 0xb09abf][n as usize % 3]) };
        Rig::new(out, at, turn).lucent(shape, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(wide * size * (0.7 + 0.6 * b)), hex(color));
    }
}

/// 공기를 가르는 가는 빛줄기.
fn streaks(out: &mut Vec<Instance>, power: f32, place: impl Fn(f32, f32) -> (Vec3, Vec3, f32)) {
    for n in 0..26 {
        let (at, way, shown) = place(random(7700 + n), random(7800 + n));
        let turn = Quat::from_rotation_arc(Vec3::Z, way.normalize());
        let size = Vec3::new(0.018, 0.018, 1.7 * shown.max(0.01));
        Rig { material: GLOW, ..Rig::new(out, at, turn) }.turned(Box, Vec3::ZERO, Quat::IDENTITY, size, hex(0xcfeef4) * 0.5 * power * shown);
    }
}
