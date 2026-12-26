//! 오르간 계단의 그림. 모형은 `assets/dressing/organ.py`가 굽고, 자리는 모두 `sim::throne::organ`의 수와 길에서 잰다.

use glam::{Quat, Vec3};
use sim::World;
use sim::level::Level;
use sim::throne::organ::{BRIDGE, CASE, CENTER, CONSOLE, CREST, CROWN, DOOR, FALLEN, HEART, RING, SHAFT, THICK, TOP, stair};
use sim::throne::steps::{CELL, Lane, PART};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_8, PI, TAU};

use super::THEME;
use super::banquet::{ghost, masonry, print, thread, wicks, wood};
use crate::dressing::gothic;
use crate::fx;
use crate::hud::COLORS;
use crate::models::{hex, instance, prop};
use crate::render::{BRICK, Instance};
use crate::shapes::Shape::*;

/// 발자국이 놓이는 높이와, 켤레 안에서 벌어지는 거리.
const INLAY: f32 = 0.036;
const APART: f32 = 0.34;
/// 계단의 칸이 만나는 자리마다 배에 단 등의 높이. 세워 둔 건반보다 위다. 꼭대기에서는 지붕의 처마 밑에 단다.
const LAMP: f32 = 4.45;

/// 축에서 `angle`(동쪽이 0이고 남쪽이 π/2) 쪽을 보게 하는 각도.
fn toward(angle: f32) -> Quat {
    Quat::from_rotation_y(-angle)
}

fn spot(angle: f32, far: f32, y: f32) -> Vec3 {
    CENTER + toward(angle) * Vec3::X * far + Vec3::Y * y
}

/// 그 길의 끝에 달린 등의 자리와 각도. 심장의 길에는 없다.
fn lamp(lane: &Lane) -> Option<(Vec3, Quat)> {
    lane.coil.as_ref()?;
    let out = (lane.at(lane.long).0 - CENTER).with_y(0.0).normalize();
    Some((CENTER + out * (CASE + 0.02) + Vec3::Y * (lane.at(lane.long).0.y + LAMP).min(CROWN - 1.5), Quat::from_rotation_y(out.x.atan2(out.z))))
}

/// 녹아 붙은 초의 자리, 각도, 크기: 발치의 가장자리, 지붕의 서쪽 가, 심장의 바람통 위.
fn tapers() -> impl Iterator<Item = (Vec3, Quat, f32)> {
    let rim = [1.02, 2.52, 4.4, 5.85].map(|a| (spot(a, RING - 0.75, 0.0), toward(a), 1.1));
    let roof = [2.98, 3.3, 3.75].map(|a| (spot(a, 6.9, CROWN), toward(a), 1.1));
    let heart = [(-3.9, -4.0), (3.9, -4.0), (-3.9, 4.0), (3.9, 4.0f32)].map(|(x, z)| (CENTER + Vec3::new(x, HEART + 2.2, z), toward(x * z), 0.8));
    rim.into_iter().chain(roof).chain(heart)
}

pub fn decor(out: &mut Vec<Instance>, level: &Level) {
    let lanes = || level.floor.as_ref().expect("옥좌다").throne.lanes.iter().filter(|l| l.rank.is_some());
    let glow = gothic::style(sim::castle::Place::Throne).lamp;
    let sides = || (0..16).map(|n| (n as f32 + 0.5) * FRAC_PI_8);
    for angle in sides() {
        let turn = toward(angle);
        wood(out, OrganCase, CENTER, turn, Vec3::ONE);
        masonry(out, OrganFoot, CENTER, turn, Vec3::ONE);
        wood(out, OrganCrown, CENTER + Vec3::Y * CROWN, turn, Vec3::ONE);
        if (angle.rem_euclid(PI) - FRAC_PI_2).abs() > FRAC_PI_8 {
            wood(out, OrganPipes, CENTER + Vec3::Y * HEART, turn, Vec3::ONE);
        }
        if (CREST[0]..CREST[1]).contains(&(if angle > PI { angle - TAU } else { angle })) {
            wood(out, OrganCrest, CENTER + Vec3::Y * CROWN, turn, Vec3::ONE);
        }
    }
    for angle in [FRAC_PI_2, -FRAC_PI_2] {
        wood(out, OrganDoor, CENTER + Vec3::Y * HEART, toward(angle), Vec3::ONE);
    }
    for back in [0.0, PI] {
        wood(out, HeartBellows, CENTER + Vec3::Y * HEART, Quat::from_rotation_y(back), Vec3::ONE);
    }
    // 심장의 두 문턱
    for (n, (z, x)) in [-1.0f32, 1.0].into_iter().flat_map(|z| [(z, -BRIDGE), (z, BRIDGE)]).enumerate() {
        for far in [5.0, 7.0] {
            masonry(out, HeartSlate, CENTER + Vec3::new(x, HEART, z * far), Quat::from_rotation_y(FRAC_PI_2 + if n % 2 == 0 { PI } else { 0.0 }), Vec3::new(1.0, 1.0, 1.03));
        }
    }
    // 처음부터 놓여 있는 계단
    let whole = |s: &f32| *s < CELL || (CELL * 8.0..CELL * 10.0).contains(s) || *s > CELL * 17.0;
    for (at, turn) in (0..2).flat_map(|side| (0..72).map(|n| (n as f32 + 0.5) * PART).filter(whole).map(move |s| stair(side, s))) {
        masonry(out, OrganStep, at, turn, Vec3::ONE);
    }
    for lane in lanes() {
        if let Some((at, turn)) = lamp(lane) {
            out.push(instance(Sconce, at, turn, Vec3::splat(1.25), Vec3::ONE.extend(1.0), crate::render::PLAIN));
        }
    }
    // 빈 연주대와, 끝내 돌아오지 않은 연주자의 의자
    wood(out, OrganConsole, CONSOLE, Quat::from_rotation_y(-FRAC_PI_2), Vec3::ONE);
    prop(out, HighChair, CONSOLE + Vec3::new(-2.9, 0.0, 0.5), Quat::from_rotation_y(FRAC_PI_2 + 0.35), 1.05);
    for side in [-1.0, 1.0] {
        gothic::candelabrum(out, CONSOLE + Vec3::new(-0.5, 0.0, side * 2.7), Quat::IDENTITY, hex(glow));
    }
    wood(out, FallenPipe, FALLEN, Quat::from_rotation_y(-FALLEN_TURN), Vec3::ONE);
    // 발치의 가장자리와 지붕의 서쪽 가를 두른 촛불
    for angle in [0.42, 1.9, 3.76, 5.2] {
        let at = spot(angle, RING - 0.75, 0.0);
        gothic::candelabrum(out, at, toward(angle), hex(glow));
    }
    for (at, turn, size) in tapers() {
        wood(out, Tapers, at, turn, Vec3::splat(size));
    }
    // 문간의 다리는 어둠에서 솟은 기둥 위에 있다.
    let west = DOOR.x - 2.4;
    for side in [-1.0, 1.0] {
        let end = CENTER.x - RING + 0.7;
        gothic::row(out, Cornice, Vec3::new(west, 0.0, side * 4.0), Vec3::new(end, 0.0, side * 4.0), Quat::from_rotation_y(if side < 0.0 { PI } else { 0.0 }), THEME.trim);
        masonry(out, TierPier, Vec3::new(end - 1.2, -2.0, side * 2.6), Quat::IDENTITY, Vec3::ONE);
        gothic::candelabrum(out, Vec3::new(west + 1.2, 0.0, side * 3.2), Quat::IDENTITY, hex(glow));
    }
    // 둥근 벽에는 석상의 벽감이 두 층으로 둘러 서서, 오르는 사람을 지켜본다.
    for n in 0..8 {
        let angle = (n as f32 + 0.5) * FRAC_PI_8 * 2.0;
        for y in [2.0, 16.0] {
            masonry(out, Niche, spot(angle, SHAFT + 3.2, y), Quat::from_rotation_y(-angle - FRAC_PI_2), Vec3::splat(1.9));
        }
        if n % 2 == 0 { continue }
        let (at, turn) = (spot(angle, SHAFT + 2.9, 10.5), Quat::from_rotation_y(-angle - FRAC_PI_2));
        gothic::lamp(out, at, turn, 0.0, glow);
    }
}

/// 조각과 함께 움직이는 것의 자리와 각도. `p`는 조각이 다 왔을 때의 자리다.
fn posed(world: &World, (set, at, turn): (usize, Vec3, Quat), p: Vec3, t: f32) -> (Vec3, Quat) {
    let set = &world.level.floor.as_ref().expect("옥좌다").sets[set];
    // 굳은 조각은 벌에서 풀려 다 온 자리에 있다.
    let Some(&(_, middle, rot)) = set.blocks.first() else { return (p, Quat::IDENTITY) };
    let away = rot * turn.inverse();
    set.place(t, (middle + away * (p - (at - turn * Vec3::Y * THICK / 2.0)), away))
}

pub fn alive(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let lanes = &world.level.floor.as_ref().expect("옥좌다").throne.lanes;
    let organ = || lanes.iter().filter(|l| l.rank.is_some());
    for (k, lane) in organ().enumerate() {
        let (own, done) = (hex(COLORS[lane.owner]), lane.done(world));
        let ready = lane.rank == Some(0) || organ().any(|l| l.owner == lane.owner && l.rank.map(|r| r + 1) == lane.rank && l.done(world));
        for &part in &lane.parts {
            let (at, away) = posed(world, part, part.1, t);
            let heart = lane.coil.is_none();
            let shape = [[StoneTongue, OrganKey], [HeartSlate, HeartBoard]][usize::from(heart)][lane.owner];
            if lane.owner == 0 { masonry(out, shape, at, away * part.2, Vec3::ONE) } else { wood(out, shape, at, away * part.2, Vec3::ONE) }
            if ready && !done { ghost(out, world, part.0, PhantomLeaf, lane.owner, part.1, part.2, Vec3::new(1.1, 0.6, if heart { 0.58 } else { 0.82 }), time) }
        }
        prints(out, world, lane, lanes, ready, time, t);
        if done && let Some((at, turn)) = lamp(lane) {
            // 다 걸은 칸마다 걸은 사람의 불이 켜진다.
            let fire = at + turn * Vec3::new(0.0, 0.03, 0.57);
            gothic::flames(out, Ball, fire, turn, Vec3::new(0.24, 0.40, 0.24), own * 1.5);
            fx::sprite(out, fire, 2.0, (own, 0.5), (0, 0.0, 0.0));
        }
        if !done {
            thread(out, world, lane, own, time, t);
            sing(out, lane, own, k as u32);
        }
    }
    for (n, (at, turn, size)) in tapers().enumerate() {
        wicks(out, at, turn, size, n as u32);
    }
}

/// 걷는 동안 그 곁의 관이 주인의 빛으로 울린다.
fn sing(out: &mut Vec<Instance>, lane: &Lane, own: Vec3, seed: u32) {
    if lane.lit <= 0.0 || lane.idle > 30 { return }
    let at = lane.at(lane.lit).0;
    let from = (at - CENTER).with_y(0.0).normalize_or_zero();
    for k in 0..3 {
        let rise = k as f32 * 1.1 + 1.2;
        fx::sprite(out, CENTER + from * (CASE + 0.25) + Vec3::Y * (at.y + rise), 1.7 - k as f32 * 0.35, (own, 0.42 - k as f32 * 0.1), (0, seed as f32, 0.0));
    }
}

/// 발자국. 걸은 데까지 주인의 색으로 켜지고, 걸을 차례인 길에는 걸을 쪽으로 물결이 지나간다.
fn prints(out: &mut Vec<Instance>, world: &World, lane: &Lane, lanes: &[Lane], ready: bool, time: f32, t: f32) {
    let done = lane.done(world);
    let climbs = lane.rank > Some(8);
    for part in 0..(lane.long / PART) as usize {
        let under = lane.under.get(part).copied().flatten();
        // 윗바퀴에는 칸마다 조각 하나가 비어 있다.
        if under.is_none() && climbs { continue }
        let holder = under.and_then(|n| lanes.iter().flat_map(|l| &l.parts).find(|p| p.0 == n)).copied();
        let put = |(p, turn): (Vec3, Quat)| {
            let (at, away) = holder.map_or((p, Quat::IDENTITY), |h| posed(world, h, p, t));
            (at, away * turn)
        };
        let (at, turn) = put(lane.at((part as f32 + 0.5) * PART));
        out.push(instance(PrintTile, at, turn, Vec3::new(PART / 1.6 * 0.9, 1.0, 0.92), Vec3::splat(1.4).extend(1.0), BRICK));
        for foot in 0..2 {
            let far = (part as f32 + 0.25 + foot as f32 * 0.5) * PART;
            let (at, turn) = lane.at(far);
            let side = if foot == 0 { -APART } else { APART };
            let lit = if done { 0.55 } else { ((lane.lit - far) / 0.4 + 0.5).clamp(0.0, 1.0) };
            let wave = if done || !ready { 0.0 } else { (1.0 - ((time * 4.0 - far).rem_euclid(lane.long + 5.0) / 1.8)).clamp(0.0, 1.0) };
            let next = lane.lit > 0.0 && !done && (far - lane.lit - 0.5).abs() < 0.5;
            let (at, turn) = put((at + turn * Vec3::new(0.0, INLAY, side), turn));
            print(out, lane.owner, at, turn, 1.12, lit.max(wave * 0.45).max(if next { 0.45 + 0.35 * (time * 6.0).sin() } else { 0.0 }));
        }
    }
}

/// 떨어진 관이 누운 쪽.
const FALLEN_TURN: f32 = sim::throne::organ::FALLEN_TURN;
/// 지붕의 문은 규칙이 정한 자리에 선다.
const _: () = assert!(TOP.y == CROWN);
