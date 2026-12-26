//! 긴 만찬장과, 짝의 바닥을 놓는 발자국의 그림. 모형은 `assets/dressing/banquet.py`가 굽고, 자리는 모두 `sim::throne::steps`의 수와 길에서 잰다.

use glam::{Quat, Vec3};
use sim::World;
use sim::level::Level;
use sim::throne::steps::{CELL, DEEP, DOOR, FIRST, FLOOR, GULF, GULFS, LAST, Lane, PART, PIVOT, RAFT, SUNK, SWING, TABLE, WHOLE, WIDE};
use sim::throne::SPANS;
use sim::turn::Set;
use std::f32::consts::{FRAC_PI_2, PI};

use super::THEME;
use crate::dressing::gothic;
use crate::devices::{kindled, motes};
use crate::forms::tinted;
use crate::fx;
use crate::hud::COLORS;
use crate::models::{hex, instance, prop, random};
use crate::render::{AURA, BRICK, ENERGY, GLOW, Instance, PLAIN, STONE};
use crate::shapes::Shape::{self, *};

/// 발자국이 놓이는 높이와, 켤레 안에서 앞뒤로 어긋나는 거리와 벌어지는 거리. 판 하나(`PART`)에 한 켤레다.
const INLAY: f32 = 0.034;
const GAIT: f32 = 0.34;
const APART: f32 = 0.34;
/// 벽이 물러난 두 칸의 서쪽 끝과 동쪽 끝: 북쪽의 다락, 남쪽의 무너진 칸. 껍데기의 기둥이 서는 금이다.
const BAYS: [[f32; 2]; 2] = [[16.25, 31.5], [31.5, 46.75]];
/// 바랜 걸개의 빛깔.
const FADED: [u32; 3] = [0x5a2430, 0x3c3460, 0x5c4a2c];
/// 판이 타는 쇠길이 골의 가운데에서 떨어진 거리와, 의자를 매단 쇠길의 높이.
const TRACK: f32 = 2.8;
const BEAM: f32 = PIVOT + 0.45;
/// `banquet.py`의 TAPERS에서 심지의 자리.
const WICKS: [[f32; 3]; 5] = [[0.0, 0.92, 0.0], [0.26, 0.56, 0.10], [-0.24, 0.70, 0.13], [0.08, 0.38, -0.26], [-0.15, 0.48, -0.21]];

pub(super) fn wood(out: &mut Vec<Instance>, shape: Shape, at: Vec3, turn: Quat, size: Vec3) {
    out.push(instance(shape, at, turn, size, Vec3::splat(1.5).extend(1.0), PLAIN));
}

/// 길을 다 걸으면 촛불이 켜지는 촛대. 1P의 길은 문의 북쪽, 2P의 길은 남쪽이다.
fn candle(k: usize) -> Vec3 {
    let side = if k.is_multiple_of(2) { -1.0 } else { 1.0 };
    DOOR + Vec3::new(1.2 - (k / 2) as f32 * 0.4, 0.0, side * (2.7 + (k / 2) as f32 * 1.4))
}

/// 식탁의 토막들. 서쪽 끝 x와 길이, 가운데 z다.
fn boards() -> impl Iterator<Item = (f32, f32, f32)> {
    WHOLE.into_iter().flat_map(|(z, a, b)| {
        let count = ((b - a) / CELL).round().max(1.0);
        (0..count as u32).map(move |n| (FIRST + a + n as f32 * (b - a) / count, (b - a) / count, z))
    })
}

/// 식탁의 바깥쪽 가에 놓인 굵은 초들.
fn tapers() -> impl Iterator<Item = Vec3> {
    boards().enumerate().map(|(n, (x, long, z))| Vec3::new(x + if long < PART + 0.1 { 1.0 } else { [2.1, 5.7, 3.9][n % 3] }, 0.0, z + z.signum() * 1.95))
}

pub fn decor(out: &mut Vec<Instance>, level: &Level) {
    let [west, east] = SPANS[0];
    let flip = |back: bool| Quat::from_rotation_y(if back { PI } else { 0.0 });
    for (k, (x, long, z)) in boards().enumerate() {
        let short = long < PART + 0.1;
        let middle = Vec3::new(x + long / 2.0, 0.0, z);
        wood(out, if short { BanquetStub } else { BanquetTable }, middle, flip(k % 3 == 1), Vec3::new(if short { 1.0 } else { long / CELL }, 1.0, 1.0));
        for far in if short { vec![1.0] } else { vec![1.1, long - 1.1] } {
            wood(out, BanquetLeg, Vec3::new(x + far, -0.9, z), Quat::from_rotation_y(far + k as f32), Vec3::ONE);
        }
        if short { continue }
        let side = z.signum();
        for (far, side) in [([2.4, 5.2, 3.0][k % 3], side), ([4.9, 2.2, 4.6][k % 3], -side)] {
            wood(out, BanquetLinen, Vec3::new(x + far, 0.0, z + side * WIDE / 2.0), flip(side < 0.0), Vec3::new(1.0, 1.0 + 0.25 * random(k as u32 + 12_300), 1.0));
        }
        // 거인이 두고 간 상차림. 뛰어 건너는 안쪽은 비운다.
        for (n, far) in [0.9f32, 3.2, 4.9, long - 1.0].into_iter().enumerate() {
            if (far - [2.1, 5.7, 3.9][k % 3]).abs() > 1.0 {
                let spin = flip(random((k * 9 + n) as u32 + 12_400) > 0.5) * Quat::from_rotation_y((random((k * 9 + n) as u32 + 12_500) - 0.5) * 0.3);
                wood(out, if (k + n) % 3 == 1 { FallenGoblet } else { Trencher }, Vec3::new(x + far, 0.02, z + side * 1.95), spin, Vec3::splat(0.9));
            }
        }
    }
    // 부러진 끝은 짝의 바닥이 올 빈자리를 본다.
    for (z, a, b) in WHOLE {
        for (at, back) in [(FIRST + a, true), (FIRST + b, false)] {
            if (FIRST + 0.1..LAST - 0.1).contains(&at) {
                wood(out, BanquetBreak, Vec3::new(at, 0.0, z), flip(back), Vec3::ONE);
            }
        }
    }
    for lane in level.floor.as_ref().expect("옥좌다").throne.lanes.iter().filter(|l| l.straight()) {
        // 놓이는 칸에 박힌 것은 조각과 함께 움직여 `alive`가 그린다.
        for n in 0..if lane.under.is_empty() { (lane.long / PART) as usize } else { 0 } {
            tile(out, lane.from + lane.way * (n as f32 + 0.5) * PART, Quat::IDENTITY);
        }
        // 의자를 매단 축은 궁륭에서 내려온 사슬에 걸려 있다.
        if lane.owner == 1 && lane.raft.is_none() {
            for at in lane.parts.iter().map(|p| p.1) {
                (0..9).for_each(|n| wood(out, HangingChain, at.with_y(PIVOT + n as f32), Quat::IDENTITY, Vec3::ONE));
            }
        }
    }
    // 판이 골을 건너는 쇠길. 의자는 위의 쇠길에도 걸려 있다.
    for (owner, (z, gulf)) in GULFS.into_iter().enumerate() {
        for x in (0..(GULF / PART) as usize).map(|n| FIRST + gulf + (n as f32 + 0.5) * PART) {
            for side in [-TRACK, TRACK] {
                wood(out, GulfRail, Vec3::new(x, -0.62, z + side), Quat::IDENTITY, Vec3::ONE);
            }
            if owner == 1 {
                wood(out, GulfRail, Vec3::new(x, BEAM, z), Quat::IDENTITY, Vec3::new(1.0, 1.6, 2.0));
                (0..9).for_each(|n| wood(out, HangingChain, Vec3::new(x, BEAM + n as f32, z), Quat::IDENTITY, Vec3::ONE));
            }
        }
    }
    for at in tapers() {
        wood(out, Tapers, at, Quat::from_rotation_y(at.x), Vec3::ONE);
    }
    // 두 벽에는 바랜 걸개와 벽등이 번갈아 걸려 있다. 어둠 속의 벽도 돌로 읽힌다.
    let lamp = hex(gothic::style(sim::castle::Place::Throne).lamp);
    for (z, turn, up) in [(DEEP[1], flip(true), 0.0), (DEEP[0], flip(false), 1.5)] {
        let [from, to] = BAYS[usize::from(z > 0.0)];
        for n in 0..14 {
            let at = Vec3::new(west + 3.5 + n as f32 * 4.3, up, z);
            if (from - 1.0..to + 1.0).contains(&at.x) { continue }
            if n == 1 || n == 12 {
                // 네 귀에는 석상의 벽감이 있어 걸개의 줄이 끊긴다.
                masonry(out, Niche, at.with_y(0.4), turn, Vec3::splat(1.3));
            } else if n % 2 == 0 {
                out.push(instance(Tapestry, at + Vec3::Y * 2.6, turn, Vec3::new(1.7, 1.9, 1.7), (hex(FADED[n / 2 % 3]) * 1.6).extend(1.0), PLAIN));
            } else {
                gothic::lamp(out, at + Vec3::Y * 1.2, turn, 0.0, gothic::style(sim::castle::Place::Throne).lamp);
            }
        }
    }
    loft(out, lamp);
    fallen(out);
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
    for k in 0..6 {
        prop(out, IronCandelabrum, candle(k), Quat::from_rotation_y(k as f32), 1.0);
    }
    for (x, z) in [(west + 1.6, -FLOOR + 1.3), (west + 1.6, FLOOR - 1.3), (east - 1.6, -FLOOR + 1.3), (east - 1.6, FLOOR - 1.3)] {
        gothic::candelabrum(out, Vec3::new(x, 0.0, z), Quat::IDENTITY, lamp);
    }
    // 문 곁에는 끝내 앉지 못한 손님의 의자가 남았다.
    for (x, z, turn) in [(west + 2.6, -6.2, 0.4), (west + 3.9, -7.2, -0.2), (LAST + 0.9, -7.6, 1.2)] {
        prop(out, HighChair, Vec3::new(x, 0.0, z), Quat::from_rotation_y(turn), 1.05);
    }
}

pub(super) fn masonry(out: &mut Vec<Instance>, shape: Shape, at: Vec3, turn: Quat, size: Vec3) {
    out.push(instance(shape, at, turn, size, (hex(THEME.trim) * 1.7).extend(1.0), BRICK));
}

/// 악사들의 다락. 촛불은 켜져 있는데 아무도 없다.
fn loft(out: &mut Vec<Instance>, lamp: Vec3) {
    const HIGH: f32 = -0.6;
    let [from, to] = BAYS[0];
    let (z, middle) = (DEEP[0] - 1.6, from.midpoint(to));
    out.push(instance(Box, Vec3::new(middle, HIGH - 11.0, z - 3.4), Quat::IDENTITY, Vec3::new(to - from, 22.0, 7.0), hex(THEME.wall.1).extend(1.0), STONE));
    gothic::row(out, Cornice, Vec3::new(from, HIGH, z + 0.1), Vec3::new(to, HIGH, z + 0.1), Quat::IDENTITY, THEME.trim);
    gothic::row(out, Balustrade, Vec3::new(from, HIGH + 0.9, z - 0.2), Vec3::new(to, HIGH + 0.9, z - 0.2), Quat::IDENTITY, THEME.trim);
    for n in 0..=3 {
        let x = from + 0.9 + n as f32 * (to - from - 1.8) / 3.0;
        gothic::pillar(out, Vec3::new(x, HIGH, z - 0.9), Quat::IDENTITY, HIGH + 6.0, true, THEME.trim);
        if n < 3 {
            let wide = (to - from - 1.8) / 3.0;
            masonry(out, Arcade, Vec3::new(x + wide / 2.0, HIGH + 6.0, z - 0.9), Quat::IDENTITY, Vec3::new(wide / 8.0, 1.0, 1.0));
            // 비어 있는 의자와 촛대가 번갈아 놓였다.
            let seat = Vec3::new(x + wide / 2.0, HIGH, z - 3.2);
            prop(out, HighChair, seat - Vec3::X * 0.7, Quat::from_rotation_y(n as f32 * 0.5 - 0.5), 1.15);
            gothic::candelabrum(out, seat + Vec3::new(1.1, 0.0, 0.6), Quat::IDENTITY, lamp);
        }
    }
}

/// 궁륭이 내려앉은 칸. 떨어진 돌이 부러진 단 위에 쌓였고, 동강 난 기둥이 그 위에 기대어 있다.
fn fallen(out: &mut Vec<Instance>) {
    const HIGH: f32 = -1.6;
    let [from, to] = BAYS[1];
    let z = DEEP[1] + 2.0;
    out.push(instance(Box, Vec3::new(from.midpoint(to), HIGH - 11.0, z + 4.0), Quat::IDENTITY, Vec3::new(to - from, 22.0, 8.0), hex(THEME.wall.1).extend(1.0), STONE));
    for n in 0..3 {
        let wide = (to - from) / 3.0;
        masonry(out, TierBreak, Vec3::new(from + (n as f32 + 0.5) * wide, HIGH + 0.1, z), Quat::from_rotation_y(PI), Vec3::new(wide / 5.8, 1.0, 1.0));
    }
    // 뒤로 갈수록 높이 쌓인 돌무더기. 돌은 밑의 돌에 반쯤 묻힌다.
    for n in 0..18u32 {
        let luck = |k: u32| random(n * 5 + k + 12_600);
        let (back, x) = (luck(0), 1.2 + (n as f32 + luck(1)) * (to - from - 2.4) / 18.0);
        let heap = back * 3.6 * (0.45 + 0.55 * ((x - 7.0) * 0.28).cos().max(0.0));
        let at = Vec3::new(from + x, HIGH + heap - 0.35, z + 0.9 + back * 5.4);
        let turn = Quat::from_rotation_y(luck(2) * 6.0) * Quat::from_rotation_x((luck(3) - 0.5) * 0.9);
        masonry(out, if n % 4 == 1 { Rubble } else { Boulder }, at, turn, Vec3::splat(if n % 4 == 1 { 2.6 } else { 1.7 + 1.5 * back }));
    }
    for (x, back, turn, size) in [(1.6, 2.0, 0.4, 1.7), (13.6, 3.0, 3.7, 2.2)] {
        masonry(out, CrackedPillar, Vec3::new(from + x, HIGH - 0.1, z + back), Quat::from_rotation_y(turn), Vec3::splat(size));
    }
    let lean = Quat::from_rotation_y(0.5) * Quat::from_rotation_z(1.12);
    masonry(out, CrackedPillar, Vec3::new(from + 11.0, HIGH + 0.5, z + 2.2), lean, Vec3::splat(2.5));
}

/// 발자국 한 켤레를 받치는 판.
fn tile(out: &mut Vec<Instance>, at: Vec3, turn: Quat) {
    out.push(instance(PrintTile, at, turn, Vec3::new(PART / 1.6, 1.0, 1.0), Vec3::splat(1.4).extend(1.0), BRICK));
}

/// 다 왔을 때 `at`에 있는 것이 조각이 오는 동안 있는 자리.
fn posed(set: &Set, owner: usize, part: Vec3, at: Vec3, t: f32) -> (Vec3, Quat) {
    if owner == 0 {
        return set.place(t, (at - Vec3::Y * SUNK, Quat::IDENTITY));
    }
    let (pivot, away) = (part.with_y(PIVOT), Quat::from_rotation_x(SWING));
    set.place(t, (pivot + away * (at - pivot), away))
}

pub fn alive(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let lanes = &world.level.floor.as_ref().expect("옥좌다").throne.lanes;
    for (k, lane) in lanes.iter().filter(|l| l.straight()).enumerate() {
        let done = lane.done(world);
        let own = hex(COLORS[lane.owner]);
        parts(out, world, lane, t);
        prints(out, world, lane, lanes, time, t);
        if done {
            gothic::flames(out, CandelabrumFlames, candle(k), Quat::from_rotation_y(k as f32), Vec3::ONE, own * 1.4);
            fx::sprite(out, candle(k) + Vec3::Y * 2.0, 2.4, (own, 0.5), (0, 0.0, 0.0));
        } else {
            missing(out, world, lane, time);
        }
        thread(out, world, lane, own, time, t);
    }
    for (n, at) in tapers().enumerate() {
        wicks(out, at, Quat::from_rotation_y(at.x), 1.0, n as u32);
    }
}

/// 녹아 붙은 초 한 무더기의 불꽃.
pub(super) fn wicks(out: &mut Vec<Instance>, at: Vec3, turn: Quat, size: f32, seed: u32) {
    for (i, [x, y, z]) in WICKS.into_iter().enumerate() {
        fx::flame(out, at + turn * Vec3::new(x, y - 0.06, z) * size, 0.34 * size, 1.0, seed * 7 + i as u32);
    }
}

/// 걸음이 옮기는 조각과 판. 자리는 규칙의 벌이 정한다.
fn parts(out: &mut Vec<Instance>, world: &World, lane: &Lane, t: f32) {
    let sets = &world.level.floor.as_ref().expect("옥좌다").sets;
    let chair = |out: &mut Vec<Instance>, n: usize, at, turn| wood(out, SwingChair, at, turn, Vec3::new(if n.is_multiple_of(2) { 1.0 } else { 0.985 }, 1.0, 1.0));
    for (n, &(set, rest, _)) in lane.parts.iter().enumerate() {
        let (at, turn) = posed(&sets[set], lane.owner, rest, rest, t);
        if lane.owner == 0 {
            out.push(instance(StoneLeaf, at, turn, Vec3::ONE, Vec3::splat(1.35).extend(1.0), BRICK));
        } else {
            chair(out, n, at, turn);
        }
    }
    let Some(raft) = &lane.raft else { return };
    let (at, turn) = sets[raft.set].place(t, (raft.at, Quat::IDENTITY));
    if lane.owner == 0 {
        out.push(instance(StoneSled, at, turn, Vec3::ONE, Vec3::splat(1.35).extend(1.0), BRICK));
    } else {
        (0..2).for_each(|n| chair(out, n, at + Vec3::X * (n as f32 - 0.5) * PART, turn));
    }
    if world.solo() || lane.done(world) { return }
    // 짝이 설 자리에는 짝의 두 발이 나란히 박혀 있다. 여기서는 걷지 않고 선다.
    let mate = 1 - lane.owner;
    let glow = if raft.aboard { 1.0 } else { 0.5 + 0.3 * (world.tick as f32 * 0.1).sin() };
    tile(out, at, turn);
    for side in [-0.24, 0.24] {
        print(out, mate, at + Vec3::new(0.0, INLAY, side), Quat::IDENTITY, 1.3, glow);
    }
}

/// 발자국. 걸은 데까지 주인의 색으로 켜지고, 아직 걷지 않은 길에는 걸을 쪽으로 물결이 지나간다. 멈춘 데에서는 다음 발자국이 숨 쉰다.
fn prints(out: &mut Vec<Instance>, world: &World, lane: &Lane, lanes: &[Lane], time: f32, t: f32) {
    let done = lane.done(world);
    // 짝이 서쪽 끝에서 판에 탔으면 되돌아 걷는 길이다.
    let back = !done && lane.way.x < 0.0 && lane.raft.as_ref().is_some_and(|r| r.aboard);
    let ahead = Quat::from_rotation_y(if (lane.way.x < 0.0) != back { PI } else { 0.0 });
    // 이 발자국이 박힌 조각들. 짝의 길이 놓는다.
    let under = lanes.iter().find(|l| !lane.under.is_empty() && l.parts.first().map(|p| p.0) == lane.under[0]);
    let put = |out: &mut Vec<Instance>, part: usize, make: &mut dyn FnMut(&mut Vec<Instance>, &dyn Fn(Vec3) -> (Vec3, Quat))| match under {
        Some(maker) => {
            let (set, rest, _) = maker.parts[part];
            let set = &world.level.floor.as_ref().expect("옥좌다").sets[set];
            make(out, &|at| posed(set, maker.owner, rest, at, t));
        }
        None => make(out, &|at| (at, Quat::IDENTITY)),
    };
    for part in 0..(lane.long / PART) as usize {
        put(out, part, &mut |out, pose| {
            if under.is_some() {
                let (at, turn) = pose(lane.from + lane.way * (part as f32 + 0.5) * PART);
                tile(out, at, turn);
            }
            for foot in 0..2 {
                let far = (part as f32 + 0.25 + foot as f32 * 0.5) * PART;
                let side = if foot == 0 { -1.0 } else { 1.0 };
                let (at, turn) = pose(lane.from + lane.way * (far - side * GAIT * 0.2) + Vec3::new(0.0, INLAY, side * APART));
                let lit = if done { 0.55 } else { ((lane.lit - far) / 0.4 + 0.5).clamp(0.0, 1.0) };
                let run = if back { lane.long - far } else { far };
                let wave = if done { 0.0 } else { (1.0 - ((time * 4.0 - run).rem_euclid(lane.long + 5.0) / 1.8)).clamp(0.0, 1.0) };
                let next = lane.lit > 0.0 && !done && (far - lane.lit - 0.5).abs() < 0.5;
                print(out, lane.owner, at, turn * ahead, 1.12, lit.max(wave * 0.45).max(if next { 0.45 + 0.35 * (time * 6.0).sin() } else { 0.0 }));
            }
        });
    }
}

/// 박힌 발자국 하나. 식어 있어도 주인의 빛깔이 재 밑의 불씨처럼 남고, `heat`가 1이면 끓는 빛이 찬다.
pub(super) fn print(out: &mut Vec<Instance>, owner: usize, at: Vec3, turn: Quat, size: f32, heat: f32) {
    let own = kindled(hex(COLORS[owner]));
    let (color, material) = if heat >= 0.95 { (own * 1.5, ENERGY) } else { (own * (0.16 + heat), GLOW) };
    out.push(instance([PrintBoot, PrintSlipper][owner], at, turn, Vec3::new(size, 1.0, size), color.extend(1.0), material));
}

/// 아직 오지 않은 바닥의 넋. 놓아 줄 사람의 빛깔로 어렴풋이 피어오르고, 벌 `set`의 조각이 오는 만큼 스러진다.
#[allow(clippy::too_many_arguments)]
pub(super) fn ghost(out: &mut Vec<Instance>, world: &World, set: usize, shape: Shape, owner: usize, at: Vec3, turn: Quat, size: Vec3, time: f32) {
    let left = 1.0 - world.level.floor.as_ref().expect("옥좌다").sets[set].value;
    if left <= 0.0 { return }
    let own = kindled(hex(COLORS[owner]));
    let breath = [0.55, 0.36][owner] * (0.8 + 0.2 * (time * 1.6 + at.x / CELL + at.y).sin());
    fx::light(out, shape, at, turn, size, (own, breath * left), (AURA, tinted(0, 45, (time * 0.03 + at.x * 0.37).fract())));
    motes(out, at - Vec3::Y * 0.4, 1.0, own, time, (at.x * 7.0 + at.z) as u32, 2);
}

/// 아직 없는 바닥. 골에서는 판이 가 닿을 자리까지 떠 있고, 조각이 오는 만큼 스러진다.
fn missing(out: &mut Vec<Instance>, world: &World, lane: &Lane, time: f32) {
    let goal = lane.raft.as_ref().and_then(|r| Some((r.set, lane.parts.last()?.1))).into_iter().flat_map(|(set, at)| [1.0, 2.0].map(|n| (set, at + Vec3::X * n * PART)));
    for (set, at) in lane.parts.iter().map(|p| (p.0, p.1)).chain(goal.take((RAFT / PART) as usize)) {
        ghost(out, world, set, [PhantomLeaf, PhantomChair][lane.owner], lane.owner, at, Quat::IDENTITY, Vec3::ONE, time);
    }
}

/// 걷는 발에서 지금 오는 조각이나 판으로 건너가는 빛. 무엇이 무엇을 움직이는지 보인다.
pub(super) fn thread(out: &mut Vec<Instance>, world: &World, lane: &Lane, own: Vec3, time: f32, t: f32) {
    let floor = world.level.floor.as_ref().expect("옥좌다");
    let coming = lane.parts.iter().map(|p| p.0).chain(lane.raft.as_ref().map(|r| r.set)).map(|n| &floor.sets[n]).enumerate().filter(|(_, s)| (s.value - s.was).abs() > 1e-4);
    let from = lane.at(lane.lit).0 + Vec3::Y * 0.1;
    if lane.lit > 0.0 && lane.idle < 30 {
        // 밟는 발밑에서 불씨가 인다.
        motes(out, from, 0.7, own, time, lane.switch as u32, 6);
    }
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
