//! 듣는 방의 그림. 모형은 `assets/dressing/listen.py`가 굽고, 자리는 모두 `sim::throne::listen`의 수와 길에서 잰다.
//!
//! 아랫길의 붉은 바닥은 늘 듣는 의자의 앞이라 벗어나야 하는 데다. 윗길의 고요에는 바닥이 아니라 사람의 발밑에 멈춰 선 두 발과 노래가 돌아올 때까지 조여드는 고리를 그려, 서 있으라고 알린다.
//! 노래는 물 위의 그릇에서 물결로 번지고, 고요가 오기 전에 벽감의 촛불이 양 끝에서부터 꺼진다.

use glam::{Quat, Vec3};
use sim::level::Level;
use sim::throne::listen::{AWAY, CENTER, CHAIRS, DOOR, Ear, GAPS, GRATES, Hall, HUSH, LANES, LOUD, LOW, NICHE, PIT, ROW, SLEEPERS, SONG, STAIRS, TEACHER, TIER, TREAD, UPPER, VEIL, WARN, facing, lane, polar, reach, spot};
use sim::throne::steps::PART;
use sim::{RADIUS, World};
use std::f32::consts::PI;

use super::banquet::{masonry, thread, wicks, wood};
use crate::dressing::gothic;
use crate::fx;
use crate::hud::COLORS;
use crate::models::{hex, instance};
use crate::render::{BRICK, GLOW, Instance, PLAIN};
use crate::shapes::Shape::*;

/// 발자국이 놓이는 높이와 켤레 안에서 벌어지는 거리.
const INLAY: f32 = 0.04;
const APART: f32 = 0.34;
/// 벽감 한 칸의 각도와, 가운데에서 한쪽 끝까지의 칸.
const BAY: f32 = 6.1;
const BAYS: i32 = 10;
/// 휘장을 건 막대의 높이.
const ROD: f32 = 5.2;
/// 물의 높이와 노래하는 그릇의 자리.
pub const WATER: f32 = -5.3;
const BOWL: Vec3 = Vec3::new(CENTER.x, WATER + 0.3, CENTER.z - 5.6);
/// 벽감에 꺼지지 않고 켜진 촛불의 빛깔과, 듣는 의자와 듣지 않는 의자의 빛.
const WAKE: u32 = 0xff5a30;
const DOZE: u32 = 0x5a6ea8;

/// 둥근 토막을 각도 `s`에 놓는 각도.
fn round(s: f32) -> Quat {
    Quat::from_rotation_y((90.0 - s).to_radians())
}

/// 벽감의 칸들. 가운데 세 칸과 두 문의 곁에는 의자 대신 석상이 섰다.
fn bays() -> impl Iterator<Item = f32> {
    (-BAYS..=BAYS).map(|n| n as f32 * BAY)
}

fn sleepers() -> impl Iterator<Item = f32> {
    bays().filter(|s| (7.0..SLEEPERS).contains(&s.abs()))
}

/// 줄지은 의자의 각도. `g`번 줄이다.
fn row(g: usize) -> impl Iterator<Item = f32> {
    CHAIRS.into_iter().map(move |s| if g == 0 { s } else { -s })
}

/// 녹아 붙은 초의 자리.
fn tapers() -> impl Iterator<Item = (Vec3, f32)> {
    let low = [-47.5, -10.4, 10.4, 47.5].map(|s| (spot(s, 16.6, LOW), 1.0));
    let high = [-65.0, -7.0, 41.5, 65.0].map(|s| (spot(s, TIER[1] - 0.5, 0.0), 0.9));
    low.into_iter().chain(high)
}

pub fn decor(out: &mut Vec<Instance>, _level: &Level) {
    let glow = gothic::style(sim::castle::Place::Throne).lamp;
    for (from, to) in [(-67.0, GAPS[0][0]), (GAPS[0][1], GAPS[1][0]), (GAPS[1][1], 68.0)] {
        let count = ((to - from) / 4.0f32).round() as u32;
        let wide = (to - from) / count as f32 / 4.0;
        (0..count).for_each(|n| masonry(out, HallTier, CENTER, round(from + (n as f32 + 0.5) * 4.0 * wide), Vec3::new(1.0, 1.0, wide)));
    }
    (-16..=16).for_each(|n| masonry(out, HallWell, CENTER + Vec3::Y * LOW, round(n as f32 * 4.0), Vec3::ONE));
    // 끊긴 자리는 짝의 바닥이 올 빈자리를 본다.
    for (s, east) in GAPS.into_iter().flat_map(|[a, z]| [(a, true), (z, false)]) {
        let turn = facing(s) * Quat::from_rotation_y(if east { PI / 2.0 } else { -PI / 2.0 });
        masonry(out, TierBreak, spot(s, UPPER, 0.0), turn, Vec3::new((TIER[1] - TIER[0]) / 5.8, 1.0, 1.0));
    }
    for s in STAIRS {
        out.push(instance(HallFlight, spot(s, TIER[0], 0.0), facing(s), Vec3::ONE, Vec3::splat(1.45).extend(1.0), PLAIN));
    }
    for s in bays() {
        masonry(out, HallBay, CENTER, round(s), Vec3::new(1.0, 1.0, BAY / 6.0));
        if s.abs() < 7.0 || (SLEEPERS..52.0).contains(&s.abs()) {
            masonry(out, Niche, spot(s, NICHE + 0.6, 0.1), facing(s), Vec3::splat(1.0));
        } else if s.abs() < SLEEPERS {
            wood(out, Listener, spot(s, NICHE, 0.02), facing(s), Vec3::new(1.05, 1.18, 1.0));
        }
    }
    wood(out, Listener, spot(TEACHER, NICHE, 0.02), facing(TEACHER), Vec3::new(1.05, 1.18, 1.0));
    // 휘장을 건 막대는 걷힌 뒤에도 남는다.
    wood(out, CurtainRod, spot(VEIL, 16.0, ROD), facing(VEIL) * Quat::from_rotation_y(PI / 2.0), Vec3::new(1.42, 1.0, 1.0));
    for r in [10.8, 14.0, 17.4, 21.2] {
        (0..14).for_each(|n| wood(out, HangingChain, spot(VEIL, r, ROD + 0.6 + n as f32), Quat::IDENTITY, Vec3::ONE));
    }
    // 난간 뒤의 벽에는 등이 드문드문 걸렸다.
    for s in bays().step_by(4) {
        gothic::lamp(out, spot(s, 24.0, 7.0), facing(s), 0.0, glow);
    }
    for [a, b] in GRATES {
        wood(out, HallGrate, CENTER, round((a + b) / 2.0), Vec3::ONE);
    }
    wood(out, SingingBowl, BOWL, Quat::IDENTITY, Vec3::ONE);
    // 그릇을 비추는 검은 물
    out.push(instance(Cylinder, CENTER.with_y(WATER - 0.1), Quat::IDENTITY, Vec3::new(30.0, 0.2, 30.0), hex(0x141c30).extend(1.0), PLAIN));
    for (at, size) in tapers() {
        wood(out, Tapers, at, Quat::from_rotation_y(at.x), Vec3::splat(size));
    }
    for s in [-51.0, -57.5, 51.0, 57.5] {
        gothic::candelabrum(out, spot(s, TIER[1] - 0.55, 0.0), facing(s), hex(glow));
    }
    // 매단 의자의 사슬은 높은 궁륭까지 이어진다.
    for s in (0..4).map(|n| GAPS[0][0] + (GAPS[0][1] - GAPS[0][0]) * (n as f32 + 0.5) / 4.0) {
        (0..10).for_each(|n| wood(out, HangingChain, spot(s, UPPER + 2.3, 13.6 + n as f32), Quat::IDENTITY, Vec3::ONE));
    }
}

pub fn alive(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let hall = &world.level.floor.as_ref().expect("옥좌다").throne.hall;
    let done = [0, 1].map(|g| lane(world, g).done(world));
    let over = done == [true; 2];
    song(out, hall, time);
    // 벽감의 의자. 고요가 다가오면 촛불이 양 끝에서부터 가운데로 꺼진다.
    let left = SONG.saturating_sub(hall.song) as f32 / WARN as f32;
    for (n, s) in sleepers().chain([TEACHER]).enumerate() {
        // 배우는 동안에는 문간의 의자만, 그 뒤로는 나머지만 노래에 귀를 연다.
        let mine = (s == TEACHER) != hall.taught;
        let lit = if over || !mine { 1.0 } else { (left * 1.3 - (1.0 - s.abs() / SLEEPERS).max(0.0)).clamp(0.0, 1.0) };
        let wake = !over && mine && hall.hushed();
        slot(out, spot(s, NICHE, 0.02), facing(s), Vec3::new(1.05, 1.18, 1.0), wake, time + n as f32);
        for side in [-1.0, 1.0] {
            fx::flame(out, spot(s, NICHE - 0.9, 0.05) + facing(s) * Vec3::X * side * 0.86, 0.55 * lit, lit, n as u32 * 2 + u32::from(side > 0.0));
        }
    }
    veil(out, hall.drawn);
    for g in 0..2 {
        rows(out, hall, g, done[g], over, time);
        prints(out, world, g, time);
        for &(set, at, turn) in &lane(world, g).parts {
            let owner = LANES[g].1;
            let set = &world.level.floor.as_ref().expect("옥좌다").sets[set];
            // 굳은 조각은 벌에서 풀려 다 온 자리에 있다.
            let lift = if set.blocks.is_empty() { 0.0 } else { set.place(t, (Vec3::Y * AWAY[owner], Quat::IDENTITY)).0.y };
            if owner == 0 {
                out.push(instance(StoneLeaf, at + Vec3::Y * lift, turn, Vec3::new(1.08, 1.0, 4.4 / 5.2), Vec3::splat(1.35).extend(1.0), BRICK));
            } else {
                wood(out, SwingChair, at + Vec3::Y * lift - turn * Vec3::Z * 0.35, turn, Vec3::new(1.06, 1.0, 0.98));
            }
            if !done[g] { missing(out, at, turn, hex(COLORS[owner]), time) }
        }
        if !done[g] { thread(out, world, lane(world, g), hex(COLORS[LANES[g].1]), time, t) }
    }
    for (n, (at, size)) in tapers().enumerate() {
        wicks(out, at, Quat::from_rotation_y(at.x), size, n as u32);
    }
    for (i, p) in world.players.iter().enumerate().filter_map(|(i, p)| Some((i, p.as_ref()?))).filter(|(_, p)| p.active()) {
        // 창에서는 사람이 작다. 발밑의 고리가 누구인지와, 의자가 얼마나 들었는지를 알린다.
        let at = p.prev_pos.lerp(p.pos, t);
        let Some(g) = world.level.ground_below(at).filter(|g| g.dist < 12.0) else { continue };
        let foot = at.with_y(at.y - g.dist + 0.05);
        let heard = (hall.heard[i] / LOUD).clamp(0.0, 1.0);
        fx::floor(out, foot, 2.3, (hex(COLORS[i]), 0.85), (1, 0.55));
        if !over && hall.hushed() && hall.ear(at) == Some(Ear::Niche) {
            still(out, foot, i, (hall.song - SONG) as f32 / HUSH as f32);
        }
        if heard > 0.02 {
            fx::floor(out, foot + Vec3::Y * 0.02, 2.4 + 2.4 * heard, (hex(fx::DANGER), 0.6 + heard), (1, 0.5));
        }
        // 듣는 의자 앞에 선 사람에게는 가장 가까운 의자가 귀를 기울인 빛이 닿는다.
        if heard > 0.02 && let Some(ear) = hall.ear(at) {
            let s = polar(at).0;
            let near = |mut all: Vec<f32>| { all.sort_by(|a, b| (a - s).abs().total_cmp(&(b - s).abs())); all[0] };
            let from = match ear { Ear::Niche => spot(near(if hall.taught { sleepers().collect() } else { vec![TEACHER] }), NICHE - 0.5, 1.8), Ear::Row(g) => spot(near(row(g).collect()), ROW - 0.5, LOW + 1.5) };
            fx::beam(out, from, at + Vec3::Y * (0.4 - RADIUS), 0.05 + 0.08 * heard, fx::Style::Tint(hex(WAKE)), 0.35 + heard * 0.6);
        }
    }
}

/// 가만히 설 자리. 멈춰 선 두 발을 따라 고리가 조여들고, 다 조이면 노래가 돌아온다.
fn still(out: &mut Vec<Instance>, foot: Vec3, i: usize, part: f32) {
    let own = hex(COLORS[i]);
    for side in [-1.0, 1.0] {
        // 창 쪽에서 똑바로 읽히게 발끝을 북쪽으로 둔다.
        out.push(instance([PrintBoot, PrintSlipper][i], foot + Vec3::new(side * 0.55, 0.02, 0.1), Quat::from_rotation_y(PI / 2.0), Vec3::new(1.7, 1.0, 1.7), (own * 2.0).extend(1.0), GLOW));
    }
    fx::floor(out, foot + Vec3::Y * 0.03, 2.6 + 3.0 * (1.0 - part), (hex(0xdfe8ff), 0.9), (1, 0.55));
}

/// 문간의 휘장. 막대로 걷혀 올라간다.
fn veil(out: &mut Vec<Instance>, drawn: f32) {
    let ease = drawn * drawn * (3.0 - 2.0 * drawn);
    let turn = facing(VEIL);
    for n in 0..30 {
        // 굵은 주름과 가는 주름이 번갈아 늘어진다.
        let (r, deep) = (PIT[0] + 0.2 + n as f32 * 0.383, n % 2 == 1);
        let foot = if r < TIER[0] { LOW } else { 0.0 } + 0.06;
        let tall = (ROD - foot) * (1.0 - 0.88 * ease);
        let at = spot(VEIL, r, ROD - tall / 2.0) + turn * Vec3::X * if deep { 0.12 } else { -0.06 };
        out.push(instance(Cylinder, at, turn, Vec3::new(0.34, tall, 0.56), (hex(if deep { 0x4a1220 } else { 0x7c2030 }) * 1.3).extend(1.0), PLAIN));
        out.push(instance(Cylinder, at - Vec3::Y * (tall / 2.0 - 0.14), turn, Vec3::new(0.38, 0.2, 0.6), hex(0x9a7434).extend(1.0), PLAIN));
    }
}

/// 의자가 듣는 붉은 바닥. 각도는 규칙의 도다.
fn hears(out: &mut Vec<Instance>, y: f32, radius: f32, half: f32, [a, b]: [f32; 2]) {
    fx::bend(out, CENTER.with_y(y - 0.02), (radius, half), [a, b].map(|s| (90.0 - s).to_radians()), false);
}

/// 등받이의 틈과 귀의 빛. 들을 때는 붉게 숨 쉰다.
fn slot(out: &mut Vec<Instance>, at: Vec3, turn: Quat, size: Vec3, wake: bool, time: f32) {
    let color = if wake { hex(WAKE) * (1.5 + 0.4 * (time * 5.0).sin()) } else { hex(DOZE) * 0.5 };
    out.push(instance(ListenerSlot, at, turn, size, color.extend(1.0), GLOW));
    if wake {
        fx::sprite(out, at + turn * Vec3::new(0.0, 1.6 * size.y, 0.0), 2.2, (hex(WAKE), 0.35), (0, 0.0, 0.0));
    }
}

/// 노래의 물결과, 물에 뜬 촛불.
fn song(out: &mut Vec<Instance>, hall: &Hall, time: f32) {
    let sings = !hall.hushed();
    for k in 0..5 {
        let age = (hall.song as f32 / 150.0 + k as f32 / 5.0).fract();
        if sings && hall.song as f32 > age * 150.0 {
            fx::ring(out, BOWL.with_y(WATER + 0.04), 17.0, 0x2c4166, Some(age * 0.8));
        }
    }
    let swell = if sings { 0.6 + 0.4 * (hall.song as f32 * PI / 15.0).sin().abs() } else { 0.08 };
    fx::sprite(out, BOWL + Vec3::Y * 1.6, 5.5, (hex(0xa8c4ff), 0.5 * swell), (0, 0.0, 0.0));
    fx::floor(out, BOWL + Vec3::Y * 1.3, 3.3, (hex(0xbcd0ff), 0.9 * swell), (3, 0.0));
    // 그릇에서 창으로 떠오르는 음
    for k in 0..if sings { 7 } else { 0 } {
        let rise = (time * 0.16 + k as f32 / 7.0).fract();
        let turn = Quat::from_rotation_y(k as f32 * 2.1 + rise * 2.0);
        super::note(out, BOWL + Vec3::Y * (1.8 + rise * 5.0) + turn * Vec3::X * (0.5 + rise * 1.6), 0.34 * (rise * PI).sin().max(0.05), hex(super::RAINBOW[k]));
    }
    for k in 0..9 {
        let a = k as f32 * 0.7 + 0.2;
        let far = 3.6 + (k * 5 % 7) as f32 * 0.62;
        let at = BOWL.with_y(WATER) + Vec3::new((a + time * 0.02).cos() * far, 0.04 * (time + a).sin(), (a + time * 0.02).sin() * far * 0.8);
        out.push(instance(Cylinder, at + Vec3::Y * 0.09, Quat::IDENTITY, Vec3::new(0.34, 0.18, 0.34), hex(0xc9b98e).extend(1.0), PLAIN));
        fx::flame(out, at + Vec3::Y * 0.2, 0.42, 1.0, k * 11);
    }
}

/// 늘 듣는 의자의 줄. 쇠판이 울리면 그쪽으로 돌아앉아 등을 보인다. 다 지나면 나가는 문을 바라본다.
fn rows(out: &mut Vec<Instance>, hall: &Hall, g: usize, done: bool, over: bool, time: f32) {
    let middle = spot((GRATES[g][0] + GRATES[g][1]) / 2.0, UPPER, 0.0);
    let ease = hall.turned[g] * hall.turned[g] * (3.0 - 2.0 * hall.turned[g]);
    for (n, s) in row(g).enumerate() {
        let at = spot(s, ROW, LOW);
        let toward = |to: Vec3| { let way = (to - at).with_y(0.0); Quat::from_rotation_y(way.x.atan2(way.z)) };
        // 걸은 줄은 다시 듣지 않는다. 마지막에는 모두 나가는 문을 본다.
        let turn = if over { toward(spot(DOOR, UPPER, 0.0)) } else if done { facing(s) * Quat::from_rotation_y(0.5) } else { facing(s).slerp(toward(middle), ease) };
        wood(out, Listener, at, turn, Vec3::ONE);
        slot(out, at, turn, Vec3::ONE, hall.taught && !done && hall.turned[g] == 0.0, time + n as f32);
        if hall.call[g] > 0 {
            // 쇠판의 울림이 의자의 귀로 간다.
            for k in 0..4 {
                let p = (time * 1.4 + k as f32 / 4.0).fract();
                let along = |p: f32| middle.lerp(at + Vec3::Y * 1.8, p) + Vec3::Y * (p * PI).sin() * 1.2;
                fx::trail(out, along(p), along(p + 0.02) - along(p), (0.16, 1.2), (hex(0xffc860), 1.1 * (p * PI).sin()), (n * 7 + k) as u32);
            }
        }
    }
    let own = hex(COLORS[1 - LANES[g].1]);
    let ring = if hall.call[g] > 0 { 1.0 } else { 0.0 };
    // 휘장이 걷히기 전에는 깨어 있는 것이 없다.
    if !done && hall.taught {
        if hall.turned[g] == 0.0 { hears(out, LOW, TREAD, 1.5, reach(g)) }
        // 구를 사람의 빛이 쇠판 밑에서 새어 나온다.
        let pulse = 0.45 + 0.25 * (time * 2.5).sin() + ring;
        fx::floor(out, middle + Vec3::Y * 0.06, 4.4, (own, pulse), (3, 0.0));
        let beat = (time * if ring > 0.0 { 2.2 } else { 0.7 }).fract();
        fx::ring(out, middle + Vec3::Y * 0.08, 5.0 + 3.0 * ring, COLORS[1 - LANES[g].1], Some(beat));
    }
}

/// 발자국. 걸은 데까지 주인의 색으로 켜지고, 의자가 돌아앉은 동안에는 걸을 쪽으로 물결이 지나간다.
fn prints(out: &mut Vec<Instance>, world: &World, g: usize, time: f32) {
    let (lane, hall) = (lane(world, g), &world.level.floor.as_ref().expect("옥좌다").throne.hall);
    let (shape, own, done) = ([PrintBoot, PrintSlipper][lane.owner], hex(COLORS[lane.owner]), lane.done(world));
    let ready = hall.turned[g] > 0.0;
    for part in 0..(lane.long / PART) as usize {
        let (at, turn) = lane.at((part as f32 + 0.5) * PART);
        out.push(instance(PrintTile, at, turn, Vec3::new(PART / 1.6 * 0.95, 1.0, 0.96), Vec3::splat(1.4).extend(1.0), BRICK));
        for foot in 0..2 {
            let far = (part as f32 + 0.25 + foot as f32 * 0.5) * PART;
            let (at, turn) = lane.at(far);
            let side = if foot == 0 { -APART } else { APART };
            let lit = if done { 0.55 } else { ((lane.lit - far) / 0.4 + 0.5).clamp(0.0, 1.0) };
            let wave = if done || !ready { 0.0 } else { (1.0 - ((time * 6.0 - far).rem_euclid(lane.long + 4.0) / 2.4)).clamp(0.0, 1.0) };
            let color = (hex(0x9a7434) * 0.6).lerp(own * 1.9, lit.max(wave * 0.8).max(0.28));
            out.push(instance(shape, at + turn * Vec3::new(0.0, INLAY, side), turn, Vec3::new(1.35, 1.0, 1.35), color.extend(1.0), GLOW));
        }
    }
}

/// 걸으면 올 조각의 네 귀. 놓아 줄 사람의 색으로 떠 있다.
fn missing(out: &mut Vec<Instance>, at: Vec3, turn: Quat, own: Vec3, time: f32) {
    let glow = own * (0.6 + 0.12 * (time * 1.6 + at.x).sin());
    let half = (TIER[1] - TIER[0]) / 2.0 - 0.1;
    for (sx, sz) in [(-1.0f32, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0f32)] {
        let corner = Vec3::new(sx * (0.94 - sz * 0.10), 0.0, sz * half);
        for size in [Vec3::new(0.5, 0.05, 0.05), Vec3::new(0.05, 0.05, 0.7)] {
            let inward = if size.x > size.z { Vec3::X * -sx * 0.25 } else { Vec3::Z * -sz * 0.35 };
            out.push(instance(Box, at + turn * (corner + inward), turn, size, glow.extend(1.0), GLOW));
        }
    }
}

