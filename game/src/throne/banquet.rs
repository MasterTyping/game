//! 긴 만찬장과, 짝의 바닥을 놓는 발자국의 그림. 모형은 `assets/dressing/banquet.py`가 굽고, 자리는 모두 `sim::throne::steps`의 수에서 잰다.

use glam::{Quat, Vec3};
use sim::World;
use sim::throne::steps::{CELL, CELLS, DOOR, FIRST, FLOOR, LAST, Lane, PART, PARTS, PIVOT, SWING, TABLE, WIDE, cell};
use sim::throne::SPANS;
use std::f32::consts::{FRAC_PI_2, PI};

use super::THEME;
use crate::dressing::gothic;
use crate::fx;
use crate::hud::COLORS;
use crate::models::{hex, instance, prop, random};
use crate::render::{BRICK, GLOW, Instance, PLAIN};
use crate::shapes::Shape::{self, *};

/// 판 하나에 발자국 한 켤레다.
const TILE: f32 = 1.6;
const PAIRS: usize = (CELL / TILE) as usize;
/// 발자국이 놓이는 높이와, 켤레 안에서 앞뒤로 어긋나는 거리와 벌어지는 거리.
const INLAY: f32 = 0.034;
const GAIT: f32 = 0.34;
const APART: f32 = 0.34;
/// 닳은 놋쇠. 불이 들지 않은 발자국의 빛깔이다.
const BRASS: u32 = 0x9a7434;
/// `banquet.py`의 TAPERS에서 심지의 자리.
const WICKS: [[f32; 3]; 5] = [[0.0, 0.92, 0.0], [0.26, 0.56, 0.10], [-0.24, 0.70, 0.13], [0.08, 0.38, -0.26], [-0.15, 0.48, -0.21]];

fn wood(out: &mut Vec<Instance>, shape: Shape, at: Vec3, turn: Quat, size: Vec3) {
    out.push(instance(shape, at, turn, size, Vec3::splat(1.5).extend(1.0), PLAIN));
}

/// 촛불이 켜지는 촛대. 1P의 길은 문의 북쪽, 2P의 길은 남쪽이다.
fn candle(k: usize) -> Vec3 {
    let side = if k.is_multiple_of(2) { -1.0 } else { 1.0 };
    DOOR + Vec3::new(-0.4 - (k / 2) as f32 * 1.5, 0.0, side * (2.7 + (k / 2) as f32 * 0.5))
}

/// 식탁의 바깥쪽 가에 놓인 굵은 초들.
fn tapers() -> impl Iterator<Item = Vec3> {
    (0..CELLS).map(|k| (cell(k), k)).map(|((x, [whole, _]), k)| Vec3::new(x + [2.1, 5.7, 3.9][k % 3], 0.0, whole + whole.signum() * 1.95))
}

pub fn decor(out: &mut Vec<Instance>) {
    let [west, east] = SPANS[0];
    let flip = |back: bool| Quat::from_rotation_y(if back { PI } else { 0.0 });
    for k in 0..CELLS {
        let (x, [whole, torn]) = cell(k);
        let middle = Vec3::new(x + CELL / 2.0, 0.0, whole);
        wood(out, BanquetTable, middle, flip(k % 4 > 1), Vec3::ONE);
        for far in [1.1, CELL - 1.1] {
            wood(out, BanquetLeg, Vec3::new(x + far, -0.9, whole), Quat::from_rotation_y(far + k as f32), Vec3::ONE);
        }
        // 부러진 끝은 짝의 바닥이 올 빈자리를 본다.
        for (at, back) in [(x, true), (x + CELL, false)] {
            if (FIRST + 0.1..LAST - 0.1).contains(&at) {
                wood(out, BanquetBreak, Vec3::new(at, 0.0, whole), flip(back), Vec3::ONE);
            }
        }
        let out_ = whole.signum();
        for (far, side) in [([2.4, 5.2, 3.0][k % 3], out_), ([5.6, 2.2, 4.6][k % 3], -out_)] {
            wood(out, BanquetLinen, Vec3::new(x + far, 0.0, whole + side * WIDE / 2.0), flip(side < 0.0), Vec3::new(1.0, 1.0 + 0.25 * random(k as u32 + 12_300), 1.0));
        }
        for n in 0..PAIRS {
            out.push(instance(PrintTile, Vec3::new(x + (n as f32 + 0.5) * TILE, 0.0, whole), Quat::IDENTITY, Vec3::ONE, Vec3::splat(1.4).extend(1.0), BRICK));
        }
        // 거인이 두고 간 상차림. 뛰어 건너는 안쪽은 비운다.
        let edge = whole + out_ * 1.95;
        for (n, far) in [0.9f32, 3.2, 4.9, 7.0].into_iter().enumerate() {
            if (far - [2.1, 5.7, 3.9][k % 3]).abs() > 1.0 {
                let spin = flip(random((k * 9 + n) as u32 + 12_400) > 0.5) * Quat::from_rotation_y((random((k * 9 + n) as u32 + 12_500) - 0.5) * 0.3);
                wood(out, if (k + n) % 3 == 1 { FallenGoblet } else { Trencher }, Vec3::new(x + far, 0.02, edge), spin, Vec3::splat(0.9));
            }
        }
        // 의자를 매단 축은 궁륭에서 내려온 사슬에 걸려 있다.
        if k % 2 == 1 {
            for part in 0..PARTS {
                for n in 0..9 {
                    wood(out, HangingChain, Vec3::new(x + (part as f32 + 0.5) * PART, PIVOT + n as f32, torn), Quat::IDENTITY, Vec3::ONE);
                }
            }
        }
    }
    for at in tapers() {
        wood(out, Tapers, at, Quat::from_rotation_y(at.x), Vec3::ONE);
    }
    // 앞뒤의 바닥은 어둠에서 솟은 기둥 위에 있다.
    for (x, way) in [(FIRST, FRAC_PI_2), (LAST, -FRAC_PI_2)] {
        gothic::row(out, Cornice, Vec3::new(x, 0.0, -FLOOR), Vec3::new(x, 0.0, FLOOR), Quat::from_rotation_y(way), THEME.trim);
    }
    for (from, to) in [(west, FIRST), (LAST, east)] {
        for side in [-1.0, 1.0] {
            gothic::row(out, Cornice, Vec3::new(from, 0.0, side * FLOOR), Vec3::new(to, 0.0, side * FLOOR), flip(side < 0.0), THEME.trim);
            for z in [side * TABLE, side * (FLOOR - 1.4)] {
                let x = if from == west { FIRST - 1.6 } else { LAST + 1.6 };
                out.push(instance(TierPier, Vec3::new(x, -2.0, z), Quat::IDENTITY, Vec3::ONE, (hex(THEME.trim) * 1.9).extend(1.0), BRICK));
            }
        }
    }
    for k in 0..CELLS {
        prop(out, IronCandelabrum, candle(k), Quat::from_rotation_y(k as f32), 1.0);
    }
    let lamp = hex(gothic::style(sim::castle::Place::Throne).lamp);
    for (x, z) in [(west + 1.6, -FLOOR + 1.3), (west + 1.6, FLOOR - 1.3), (east - 1.6, -FLOOR + 1.3), (east - 1.6, FLOOR - 1.3)] {
        gothic::candelabrum(out, Vec3::new(x, 0.0, z), Quat::IDENTITY, lamp);
    }
    // 문 곁에는 끝내 앉지 못한 손님의 의자가 남았다.
    for (x, z, turn) in [(west + 2.6, -6.2, 0.4), (west + 3.9, -7.2, -0.2), (LAST + 3.0, 7.0, 2.8), (LAST + 4.4, 6.6, 3.4)] {
        prop(out, HighChair, Vec3::new(x, 0.0, z), Quat::from_rotation_y(turn), 1.05);
    }
}

pub fn alive(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let floor = world.level.floor.as_ref().expect("옥좌다");
    for (k, lane) in floor.throne.lanes.iter().enumerate() {
        let done = lane.done(world);
        let own = hex(COLORS[lane.owner]);
        parts(out, world, lane, k, t);
        prints(out, lane, done, own, time);
        if done {
            gothic::flames(out, CandelabrumFlames, candle(k), Quat::from_rotation_y(k as f32), Vec3::ONE, own * 1.4);
            fx::sprite(out, candle(k) + Vec3::Y * 2.0, 2.4, (own, 0.5), (0, 0.0, 0.0));
        } else {
            missing(out, k, own, time);
        }
        thread(out, world, lane, own, time, t);
    }
    for (n, at) in tapers().enumerate() {
        for (i, [x, y, z]) in WICKS.into_iter().enumerate() {
            fx::flame(out, at + Quat::from_rotation_y(at.x) * Vec3::new(x, y - 0.06, z), 0.34, 1.0, (n * 7 + i) as u32);
        }
    }
}

/// 걸음이 옮기는 조각들. 자리는 규칙의 벌이 정한다.
fn parts(out: &mut Vec<Instance>, world: &World, lane: &Lane, k: usize, t: f32) {
    let floor = world.level.floor.as_ref().expect("옥좌다");
    let (x, [_, torn]) = cell(k);
    for (part, &n) in lane.sets.iter().enumerate() {
        let set = &floor.sets[n];
        let at = Vec3::new(x + (part as f32 + 0.5) * PART, 0.0, torn);
        if lane.owner == 0 {
            let (at, turn) = set.place(t, (Vec3::new(at.x, set.blocks[0].1.y + 0.4, at.z), Quat::IDENTITY));
            out.push(instance(StoneLeaf, at, turn, Vec3::ONE, Vec3::splat(1.35).extend(1.0), BRICK));
        } else {
            let (pivot, away) = (at.with_y(PIVOT), Quat::from_rotation_x(SWING));
            let (at, turn) = set.place(t, (pivot + away * (at - pivot), away));
            wood(out, SwingChair, at, turn, Vec3::new(if part % 2 == 0 { 1.0 } else { 0.985 }, 1.0, 1.0));
        }
    }
}

/// 발자국. 걸은 데까지 주인의 색으로 켜지고, 아직 걷지 않은 길에는 걸을 쪽으로 물결이 지나간다.
fn prints(out: &mut Vec<Instance>, lane: &Lane, done: bool, own: Vec3, time: f32) {
    let shape = [PrintBoot, PrintSlipper][lane.owner];
    for n in 0..PAIRS * 2 {
        let far = (n as f32 + 0.5) * TILE / 2.0;
        let side = if n % 2 == 0 { -APART } else { APART };
        let at = lane.from + lane.way * (far + if n % 2 == 0 { GAIT * 0.2 } else { -GAIT * 0.2 }) + Vec3::new(0.0, INLAY, side);
        let lit = if done { 0.55 } else { ((lane.lit - far) / 0.4 + 0.5).clamp(0.0, 1.0) };
        let wave = if done { 0.0 } else { (1.0 - ((time * 4.0 - far).rem_euclid(CELL + 5.0) / 1.8)).clamp(0.0, 1.0) };
        let color = (hex(BRASS) * 0.55).lerp(own * 1.9, lit.max(wave * 0.45));
        out.push(instance(shape, at, Quat::IDENTITY, Vec3::new(1.12, 1.0, 1.12), color.extend(1.0), GLOW));
    }
}

/// 아직 없는 바닥의 테두리. 놓아 줄 사람의 색으로 옅게 떠 있다.
fn missing(out: &mut Vec<Instance>, k: usize, own: Vec3, time: f32) {
    let (x, [_, torn]) = cell(k);
    let glow = own * (0.5 + 0.12 * (time * 1.6 + k as f32).sin());
    for part in 0..PARTS {
        let from = x + part as f32 * PART;
        // 조각마다 네 귀만 그어, 디딜 수 있는 판으로 보이지 않는다.
        for (cx, cz) in [(0.0, -1.0), (1.0, -1.0), (0.0, 1.0), (1.0, 1.0)] {
            let at = Vec3::new(from + 0.08 + cx * (PART - 0.16), -0.02, torn + cz * (WIDE / 2.0 - 0.08));
            for size in [Vec3::new(0.5, 0.035, 0.035), Vec3::new(0.035, 0.035, 0.7)] {
                let inward = Vec3::new(0.5 - cx, 0.0, -cz * 0.5) * size;
                let inward = if size.x > size.z { inward.with_z(0.0) } else { inward.with_x(0.0) };
                out.push(instance(Box, at + inward, Quat::IDENTITY, size, glow.extend(1.0), GLOW));
            }
        }
    }
}

/// 걷는 발에서 지금 오는 조각으로 건너가는 빛. 무엇이 무엇을 움직이는지 보인다.
fn thread(out: &mut Vec<Instance>, world: &World, lane: &Lane, own: Vec3, time: f32, t: f32) {
    let floor = world.level.floor.as_ref().expect("옥좌다");
    let coming = lane.sets.iter().map(|&n| &floor.sets[n]).enumerate().filter(|(_, s)| (s.value - s.was).abs() > 1e-4);
    let from = lane.from + lane.way * lane.lit + Vec3::Y * 0.1;
    for (part, set) in coming {
        let (_, start, rot) = set.blocks[0];
        let (to, _) = set.place(t, (start, rot));
        for k in 0..9 {
            let p = (time * 1.5 + k as f32 / 9.0).fract();
            let along = |p: f32| from.lerp(to, p) + Vec3::Y * (p * PI).sin() * 1.5;
            let way = along(p + 0.02) - along(p);
            fx::trail(out, along(p), way, (0.16, 1.3), (own, 1.1 * (p * PI).sin()), (part * 13 + k) as u32);
        }
    }
}
