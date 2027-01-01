//! 방 0 "긴 밥상"(y 0). 일꾼 수백이 먹던 밥집이다. 벽가의 둥근 화덕 둘을 하나씩 돌아 놓인 두 상이 어둠 위로 나란히 휘어 간다.
//! 첫 칸만 성하고, 그 뒤의 널은 짝이 제 상을 걸은 만큼 온다. 두 사람의 널은 모두 바깥 가장자리의 돌쩌귀에 달렸다. 1P의 걸음은 늘어진 널을 밑에서 당겨 올리고, 2P의 걸음은 세워 둔 널을 눕힌다.
//! 끝의 두 골은 짝을 판에 태워 건넨다. 판은 둘 다 탈 사람의 발 앞에서 떠나, 거꾸로 걷는 일이 없다.
//!
//! 걸음과 판의 규칙은 `throne::steps`와 `throne::ferry`의 것이고, 여기에는 자리와 길과 봇만 있다.

use std::f32::consts::{FRAC_PI_2, PI};
use std::sync::LazyLock;

use glam::{Quat, Vec3};

use super::{AXIS, BOARD, GATE, Lines, SPANS, beside, cross, curve, line};
use crate::camera::{Shot, View, Way};
use crate::level::{Block, Level, Look, SwitchKind};
use crate::rooms::Bot;
use crate::throne::ferry::Ferry;
use crate::throne::steps::{Coil, Lane, PART};
use crate::turn::Motion;
use crate::{Input, RADIUS, World};

/// 둑의 깊이, 한 칸의 길이, 굽이의 가운데 선의 반지름, 가운데 선에서 상까지, 상의 폭.
pub const QUAY: f32 = 14.0;
pub const CELL: f32 = crate::throne::steps::CELL;
pub const MID: f32 = 22.0;
pub const SIDE: f32 = 4.3;
pub const WIDE: f32 = 5.2;
/// 굽이마다의 칸과 온 길의 길이. 굽이 하나가 도는 각의 반은 `HALF`다.
const BEND: f32 = CELL * 5.0;
pub const LONG: f32 = BEND * 2.0;
pub const HALF: f32 = BEND / MID / 2.0;
/// 굽이의 축. 화덕도 여기에 선다.
pub const HUBS: [Vec3; 2] = [Vec3::new(31.3568, 0.0, 13.5182), Vec3::new(66.0704, 0.0, -13.5182)];
pub const OVEN: f32 = 8.0;
/// 가마의 어깨 높이. 굽이의 안쪽으로 도는 카메라가 그 위로 넘어다본다.
pub const SHOULDER: f32 = 4.6;
/// 벽까지의 z와, 벽가에 남은 마루의 폭. 거기로는 뛰어내리지 못한다. 그다음은 밑의 바닥과 지붕.
pub const WALL: f32 = 21.5;
pub const SHELF: f32 = 2.8;
pub const DEEP: f32 = -6.0;
pub const TALL: f32 = 16.0;
/// 두 골이 시작하는 거리. 앞의 것은 2P의 상에 있어 1P가 태우고, 뒤의 것은 그 반대다. 건너는 동안 짝의 상은 성하다.
pub const GULFS: [f32; 2] = [CELL * 7.0, CELL * 8.5];
pub const GULF: f32 = CELL * 1.5;
pub const RAFT: f32 = PART * 2.0;
/// 놓이기 전의 널이 돌쩌귀에서 늘어진 각과 세워 둔 각. 널의 두께.
const HUNG: f32 = 1.1;
const RAISED: f32 = 1.45;
pub const THICK: f32 = 0.45;
/// 상의 끝을 막은 줄의 높이.
const ROPE: f32 = 1.1;
/// 다 이어진 상에서 줄이 묻혀 있는 깊이.
const SUNKEN: f32 = -200.0;
/// 들어서는 문과 나가는 문.
pub const DOOR: [Vec3; 2] = [Vec3::new(2.4, 0.0, 0.0), Vec3::new(95.0, 0.0, 0.0)];
/// 동쪽 둑의 작은 상에 나란히 놓인 두 그릇과, 그 위에 매달린 볕뉘의 등. 상은 두 사람의 길 사이에 있다. 등은 세워 둔 널(5.2)보다 높아 문에서부터 보인다.
pub const SERVE: Vec3 = Vec3::new(90.4, 0.0, -1.7);
pub const BOWLS: [Vec3; 2] = [Vec3::new(90.4, 0.87, -1.98), Vec3::new(90.4, 0.87, -1.42)];
pub const LAMP: Vec3 = Vec3::new(90.4, 6.5, -1.7);

/// 이 방의 장치가 기억하는 것.
#[derive(Clone, Default, Debug)]
pub struct Works {
    /// 상마다 널이 끊긴 데를 막은 줄의 상자와, 줄이 걸린 거리. 다 이어졌으면 `None`이다.
    ropes: [usize; 2],
    pub edge: [Option<f32>; 2],
    /// 덜 놓인 널에 올라앉은 틱.
    perched: [u32; 2],
    /// 두 그릇 앞에 닿은 뒤의 틱. 말하는 동안은 멎는다. 그림이 등을 감아 올린다.
    pub eaten: u32,
}

/// 가운데 선에서 잰 거리 `s`에서, `side`(0이면 1P, 1이면 2P)의 상 위의 자리. `by`는 상의 가운데에서 가는 쪽의 왼손으로 비킨 만큼이다.
pub fn at(side: usize, s: f32, by: f32) -> Vec3 {
    let out = SIDE * [1.0, -1.0][side] + by;
    let (hub, a, r) = if s <= BEND { (HUBS[0], -FRAC_PI_2 - HALF + s / MID, MID + out) } else { (HUBS[1], FRAC_PI_2 + HALF - (s - BEND) / MID, MID - out) };
    hub + Vec3::new(r * a.cos(), 0.0, r * a.sin())
}

/// `p`가 `side`의 상을 따라 온 거리와, 상의 가운데에서 왼손으로 벗어난 거리.
pub fn measure(side: usize, p: Vec3) -> (f32, f32) {
    let bend = |n: usize| {
        let (off, hand) = (p - HUBS[n], [1.0, -1.0][n]);
        let turned = (hand * off.z.atan2(off.x) + FRAC_PI_2 + PI).rem_euclid(PI * 2.0) - PI;
        (turned * MID + BEND * (n as f32 + 0.5), hand * (off.with_y(0.0).length() - MID) - SIDE * [1.0, -1.0][side])
    };
    // 두 굽이는 한가운데의 금에서 만난다.
    let n = usize::from((p - HUBS[0]).dot(HUBS[0] - HUBS[1]) < 0.0 && bend(0).0 > BEND);
    bend(n)
}

/// `side`의 상에 놓인 것의 자리와 각도. +x가 가는 쪽이다.
fn place(side: usize, s: f32) -> (Vec3, Quat) {
    let way = at(side, s + 0.01, 0.0) - at(side, s - 0.01, 0.0);
    (at(side, s, 0.0), Quat::from_rotation_y((-way.z).atan2(way.x)))
}

/// 서쪽 둑에서 제 상의 머리까지, 그리고 그것을 반 바퀴 돌린 동쪽 둑.
fn quay(side: usize) -> Vec<Vec3> {
    let (head, lean) = (at(side, 0.0, 0.0), Vec3::new(HALF.cos(), 0.0, -HALF.sin()));
    let door = DOOR[0] + Vec3::Z * [-0.9, 0.9][side];
    if side == 0 {
        return curve(&[door, door + Vec3::X * 4.2, head, at(0, 0.6 * CELL, 0.0)], 8).into_iter().take(17).collect();
    }
    // 2P는 남쪽으로 돌아 나가 짝의 상을 밟지 않는다.
    curve(&[door, Vec3::new(6.6, 0.0, 4.6), Vec3::new(10.9, 0.0, 6.9), head - lean * 2.2, head, at(1, 0.3 * CELL, 0.0)], 8).into_iter().take(33).collect()
}

pub static LINES: Lines = Lines::new(|| {
    (0..2).map(|side| {
        let middle = (1..40).map(|k| at(side, LONG * k as f32 / 40.0, 0.0));
        let east = quay(1 - side).into_iter().rev().map(|p| Vec3::new(DOOR[0].x + DOOR[1].x - p.x, 0.0, -p.z));
        line(quay(side).into_iter().chain(middle).chain(east).collect())
    }).collect()
});

/// 두 상의 가운데 선. 한 화면을 함께 볼 때 화면은 이것을 따른다.
static CENTER: LazyLock<Vec<Vec3>> = LazyLock::new(|| {
    let middle = (1..40).map(|k| { let s = LONG * k as f32 / 40.0; at(0, s, 0.0).midpoint(at(1, s, 0.0)) });
    let ends = [DOOR[0], Vec3::new(10.6, 0.0, 0.0)];
    curve(&ends.into_iter().chain(middle).chain(ends.map(|p| Vec3::new(DOOR[0].x + DOOR[1].x - p.x, 0.0, 0.0)).into_iter().rev()).collect::<Vec<_>>(), 2)
});

pub(super) fn out() -> (Vec3, Vec3) {
    (DOOR[1], Vec3::NEG_X)
}

pub(crate) fn camps() -> Vec<Vec3> {
    vec![Vec3::new(5.6, 0.0, 0.0), at(0, REST, 0.0)]
}

/// 두 골 앞의 이정표에서 다시 서는 거리. 둘 다 제 상에 선다.
const REST: f32 = CELL * 6.6;

pub(super) fn rest(side: usize) -> (Vec3, Vec3) {
    let (at, turn) = place(side, REST);
    (at, turn * Vec3::X)
}

pub(crate) fn lanterns() -> Vec<Vec3> {
    vec![Vec3::new(4.6, 0.0, -5.6), at(0, REST, WIDE / 2.0 - 0.4)]
}

/// 상의 등은 널이 오가지 않는 바깥 가장자리의 상다리마다 내민 팔에 선다. 상다리는 4 m마다 있다.
pub(crate) fn lamps() -> Vec<Vec3> {
    let quays = [Vec3::new(6.0, 0.0, 6.8), Vec3::new(91.0, 0.0, -6.8), Vec3::new(13.4, 0.0, 8.6), Vec3::new(13.4, 0.0, -8.6)];
    quays.into_iter().chain(arms()).collect()
}

/// 상의 등이 선 팔의 끝.
pub fn arms() -> impl Iterator<Item = Vec3> {
    (0..2).flat_map(|side| (0..7).map(move |k| at(side, 4.0 + 12.0 * k as f32, [1.0, -1.0][side] * (WIDE / 2.0 + 0.9))))
}

/// 윗면의 가운데가 `s`인 널 한 장. 굽이의 바깥에서도 이웃과 틈이 없게 맞춘다.
fn slab(l: &mut Level, side: usize, s: f32) -> usize {
    let (at, rot) = place(side, s);
    // 굽이의 바깥쪽 가장자리까지의 반지름. 너무 길면 이웃 널에 선 사람을 덮친다.
    let wide = if (s <= BEND) == (side == 0) { MID + SIDE } else { MID - SIDE } + WIDE / 2.0;
    let long = wide * (PART / 2.0 / MID).tan() + 0.01;
    l.blocks.push(Block { center: at - Vec3::Y * THICK / 2.0, half: Vec3::new(long, THICK / 2.0, WIDE / 2.0), rot, look: Look::Stage });
    l.blocks.len() - 1
}

/// `owner`의 걸음이 짝의 상에 놓는 널. 1P의 것은 늘어진 데서 당겨 올라오고 2P의 것은 세워 둔 데서 눕는다. 골을 메우는 널은 판에 걸리지 않게 모두 밑에 늘어져 있다.
fn part(l: &mut Level, owner: usize, s: f32, gulf: bool) -> (usize, Vec3, Quat) {
    let side = 1 - owner;
    let (at, rot) = place(side, s);
    let n = slab(l, side, s);
    let block = &mut l.blocks[n];
    // 돌쩌귀는 짝의 상에서 먼 가장자리에 있다. +z는 가는 쪽의 오른손이고, 1P의 상은 왼쪽이다.
    let (out, hung) = ([-1.0, 1.0][side], owner == 0 || gulf);
    let (pivot, axis) = (at + rot * Vec3::Z * out * WIDE / 2.0 - Vec3::Y * if hung { THICK } else { 0.0 }, rot * Vec3::X);
    let angle = out * if hung { HUNG } else { -RAISED };
    let away = Quat::from_axis_angle(axis, -angle);
    (block.center, block.rot) = (pivot + away * (block.center - pivot), away * rot);
    let motion = Motion::Turn { at: pivot, axis, angle };
    // 받아 올릴 자리는 바로 앞의 칸이다. 이 널이 움직일 때는 이미 놓여 있다.
    let refuge = self::at(side, (s / CELL).floor() * CELL - 1.5, 0.0);
    let set = l.turning(&[n], motion, refuge);
    l.floor_mut().sets[set].steady = true;
    (set, at, rot)
}

/// `side`의 상에서 `s`부터 한 칸의 널들이 놓이는 거리.
fn four(s: f32) -> impl Iterator<Item = f32> {
    (0..(CELL / PART) as usize).map(move |n| s + (n as f32 + 0.5) * PART)
}

pub(crate) fn level(l: &mut Level) {
    let v = Vec3::new;
    let [west, east] = SPANS[BOARD];
    // 둑은 두 상의 머리에 맞춰 비스듬하게 끝난다.
    let lean = v(HALF.cos(), 0.0, -HALF.sin());
    for turned in [false, true] {
        let flip = |p: Vec3| if turned { v(DOOR[0].x + DOOR[1].x - p.x, p.y, -p.z) } else { p };
        l.blocks.push(Block { center: flip(v(QUAY, -0.5, 0.0) - lean * 7.0), half: v(7.0, 0.5, 8.0), rot: Quat::from_rotation_y(HALF), look: Look::Stage });
        l.blocks.push(Block { center: flip(v(4.0, -0.5, 0.0)), half: v(4.0, 0.5, 9.0), rot: Quat::IDENTITY, look: Look::Stage });
    }
    l.wall(v(west, DEEP - 1.0, -WALL), v(east, DEEP, WALL), Look::Stage);
    for (from, to) in [(v(west - 1.0, DEEP, -WALL), v(west, TALL, WALL)), (v(west, DEEP, -WALL - 1.0), v(east, TALL, SHELF - WALL)), (v(west, DEEP, WALL - SHELF), v(east, TALL, WALL + 1.0)), (SERVE - v(0.45, 0.0, 0.9), SERVE + v(0.45, 0.8, 0.9))] {
        l.wall(from, to, Look::Unseen);
    }
    // 보이지 않는 벽은 눈을 막지 않는다. 그려진 두 긴 벽과 동쪽 벽은 눈도 넘지 못한다.
    l.wall(v(east, DEEP, -WALL), v(east + 1.0, TALL, WALL), Look::Stage);
    for side in [-1.0, 1.0] {
        l.wall(v(west, DEEP, side * (WALL + 0.5) - 0.5), v(east, TALL, side * (WALL + 0.5) + 0.5), Look::Stage);
    }
    for hub in HUBS {
        l.disc(hub + Vec3::Y * SHOULDER, OVEN, 0.0, SHOULDER - DEEP);
        // 상에서 뛰어 가마에 올라서지 못한다.
        for n in 0..8 {
            l.blocks.push(Block { center: hub + Vec3::Y * (SHOULDER + 5.0), half: v(OVEN * 0.92, 5.0, OVEN * 0.383), rot: Quat::from_rotation_y(n as f32 * PI / 8.0), look: Look::Unseen });
        }
    }
    // 처음부터 성한 널: 두 상의 첫 칸과, 골을 건네주는 동안 걷는 데.
    for (side, from, to) in [(0, 0.0, CELL), (1, 0.0, CELL), (0, GULFS[0], GULFS[0] + GULF), (1, GULFS[1], LONG)] {
        for n in 0..((to - from) / PART) as usize {
            slab(l, side, from + (n as f32 + 0.5) * PART);
        }
    }
    let first = l.floor_mut().throne.lanes.len();
    for (k, owner) in (0..6).flat_map(|k| [(k, 0), (k, 1)]) {
        let s = k as f32 * CELL;
        let parts: Vec<_> = four(s + CELL).map(|s| part(l, owner, s, false)).collect();
        let under = if k == 0 { vec![] } else { l.floor_mut().throne.lanes[first + (k - 1) * 2 + 1 - owner].parts.iter().map(|p| Some(p.0)).collect() };
        let lane = lane(l, owner, s, CELL);
        l.floor_mut().throne.lanes.push(Lane { parts, under, rank: Some(k), ..lane });
    }
    for (owner, from) in GULFS.into_iter().enumerate() {
        let side = 1 - owner;
        let mut blocks: Vec<usize> = [0.5, 1.5].map(|n| slab(l, side, from + n * PART)).into();
        let (front, rot) = place(side, from + RAFT - 0.1);
        l.blocks.push(Block { center: front + Vec3::Y * ROPE / 2.0, half: v(0.1, ROPE / 2.0, WIDE / 2.0), rot, look: Look::Unseen });
        let rope = l.blocks.len() - 1;
        blocks.push(rope);
        let set = l.turning(&blocks, Motion::Turn { at: HUBS[1], axis: Vec3::Y, angle: (GULF - RAFT) / MID }, at(side, from - 1.0, 0.0));
        // 판이 건너가 대고 나면 지나온 골도 널이 메운다. 늦게 온 사람이 건널 길이다.
        let parts = (0..((GULF - RAFT) / PART) as usize).map(|n| part(l, owner, from + (n as f32 + 0.5) * PART, true)).collect();
        let lane = lane(l, owner, from, GULF);
        l.floor_mut().throne.lanes.push(Lane { parts, ferry: Some(Ferry { set, rope, far: 0.0, aboard: false }), ..lane });
    }
    let ropes = [0, 1].map(|_| l.wall(v(-0.1, SUNKEN, -WIDE / 2.0), v(0.1, SUNKEN + ROPE, WIDE / 2.0), Look::Unseen));
    l.floor_mut().steeple.board = Works { ropes, edge: [None; 2], ..Works::default() };
    // 두 사람과 두 상이 늘 한 화면에 있어야 내 걸음이 무엇을 움직이는지 안다.
    let shot = Shot { back: 11.5, up: 5.0, ahead: 9.0, aim: 4.1, lens: 60.0, solid: true };
    l.both(v(west - 1.0, DEEP, -WALL), v(east + 1.0, 60.0, WALL), View::Chase { way: Way::Road(&CENTER), shot });
    // 두 그릇에서 물러나 두 사람의 등 뒤로 온다.
    l.floor_mut().reveals.push((BOARD, View::Rail { run: [Vec3::ZERO; 2], eye: [v(78.0, 4.4, 3.0), v(-5.0, 7.4, 0.0)], look: [LAMP - Vec3::Y * 2.6, v(20.0, 1.2, 0.0)], lens: 58.0 }));
}

/// `owner`가 제 상에서 `s`부터 `long`만큼 걷는 길.
fn lane(l: &mut Level, owner: usize, s: f32, long: f32) -> Lane {
    let n = usize::from(s >= BEND);
    let hand = [1.0, -1.0][n];
    let start = [-FRAC_PI_2 - HALF, FRAC_PI_2 + HALF][n] + hand * (s - BEND * n as f32) / MID;
    let coil = Coil { axis: AXIS[BOARD] + HUBS[n], start, rise: 0.0, round: MID, side: hand * SIDE * [1.0, -1.0][owner], hand };
    let mut lane = Lane::new(owner, coil.at(0.0).0, Vec3::ZERO, long, l.switches.len());
    lane.coil = Some(coil);
    l.switch(SwitchKind::Landing, BOARD, lane.at(long - 1.0).0);
    lane
}

/// 두 사람이 모든 길을 걸어 문이 열렸는지.
pub fn fed(w: &World) -> bool {
    w.level.group_on(BOARD, w.tick)
}

pub(crate) fn step(w: &mut World) {
    let floor = w.level.floor.as_ref().expect("첨탑이다");
    if !floor.throne.ready && let Some(camp) = floor.camp.filter(|n| *n > 0) {
        // 두 골 앞의 이정표에서 이어 하면 거기까지의 상은 다 놓여 있다.
        let lit: Vec<usize> = floor.throne.lanes.iter().filter(|l| w.level.switches[l.switch].group == BOARD && (camp > 1 || l.rank.is_some())).map(|l| l.switch).collect();
        for n in lit {
            w.level.switches[n].on_until = u32::MAX;
        }
    }
    crate::throne::steps::step(w);
    fence(w);
    fetch(w);
    eat(w);
    if w.solo() && let Some(p) = w.players.iter().position(Option::is_some) {
        let side = w.players[p].as_ref().map_or(p, |q| table(p, q.pos));
        let floor = w.level.floor.as_ref().expect("첨탑이다");
        // 그림자는 짝의 상에서 빛의 끝에 서 있고, 판에 탔으면 판과 함께 간다.
        let here = floor.throne.lanes.iter().filter(|l| w.level.switches[l.switch].group == BOARD && !l.done(w)).find(|l| l.owner != side || l.ferry.is_some());
        let (feet, dir) = match here {
            Some(Lane { ferry: Some(f), owner, .. }) if *owner == side => {
                let (at, rot) = floor.sets[f.set].place(1.0, place(1 - side, GULFS[side] + RAFT / 2.0));
                (at, rot * Vec3::X)
            }
            Some(l) => { let (at, rot) = l.at(l.lit); (at, rot * Vec3::X) }
            None => (SERVE + Vec3::new(-1.5, 0.0, [-0.8, 0.8][1 - side]), Vec3::X),
        };
        super::shade(w, feet, dir);
    }
    cross(w, BOARD);
}

/// 두 그릇 앞에 닿아 말을 마치면 둘 다 마신다. 체력이 차고, 볕뉘의 등이 감겨 오른다.
fn eat(w: &mut World) {
    if !served(w) {
        return;
    }
    let eaten = &mut w.level.floor_mut().steeple.board.eaten;
    *eaten += 1;
    // 첫 틱에 말이 시작되고, 말하는 동안은 이 셈이 멎는다.
    if *eaten == 2 {
        for hero in &mut w.heroes {
            hero.heal(hero.max_hp());
        }
    }
}

/// 길을 모두 걸은 사람들이 두 그릇 앞에 닿았는지. 한 번 닿았으면 그대로다.
pub(super) fn served(w: &World) -> bool {
    let people = || w.players.iter().flatten();
    let past = |x: f32| people().filter(|p| p.pos.x > x).count();
    // 둘이 나란히 설 때까지 기다리되, 먼저 문까지 간 사람은 붙들지 않는다.
    let here = people().all(|p| p.active() && p.ground.is_some()) && past(SERVE.x - 4.0) > 0 && (past(SERVE.x - 7.0) == people().count() || past(DOOR[1].x - 3.0) > 0);
    fed(w) && (here || w.level.floor.as_ref().is_some_and(|f| f.steeple.board.eaten > 0))
}

/// 혼자면 화면이 두 상의 가운데가 아니라 제가 선 상을 따라간다.
pub(crate) fn lead(w: &World, i: usize, view: View) -> View {
    let (View::Chase { way: Way::Road(road), shot }, true, Some(p)) = (view, w.solo(), &w.players[i]) else { return view };
    if !std::ptr::eq(road.as_ptr(), CENTER.as_ptr()) {
        return view;
    }
    // 사람을 조금 위에 두어 밑에 뜨는 외침이 발치를 덮지 않는다.
    View::Chase { way: Way::Road(&LINES[table(i, p.pos)][0]), shot: Shot { aim: 2.6, ..shot } }
}

/// 널이 끊긴 데마다 줄 하나가 걸려 있다. 앞만 누르는 사람이 허공으로 걸어 나가지 않고, 눕는 널에 깔리지도 않는다. 뛰어넘을 수는 있다.
fn fence(w: &mut World) {
    let floor = w.level.floor.as_ref().expect("첨탑이다");
    let mut edge = [None::<f32>; 2];
    for lane in &floor.throne.lanes {
        // 판의 길이 끝나기 전에는 골의 앞을 막지 않는다. 거기서는 판의 줄이 막는다.
        if let Some(k) = lane.rank.filter(|_| w.level.switches[lane.switch].group == BOARD) && let Some(n) = lane.parts.iter().position(|p| floor.sets[p.0].value < 1.0) {
            let s = (k + 1) as f32 * CELL + n as f32 * PART;
            let side = 1 - lane.owner;
            edge[side] = Some(edge[side].map_or(s, |e| e.min(s)));
        }
    }
    // 판이 떠난 골과, 아직 판이 오지 않은 골.
    for (owner, from) in GULFS.into_iter().enumerate() {
        let lane = floor.throne.lanes.iter().find(|l| l.owner == owner && l.ferry.is_some());
        if let Some(lane) = lane.filter(|l| l.lit > 0.0 && !l.parts.iter().all(|p| floor.sets[p.0].value == 1.0)) {
            let gone = lane.lit < lane.long || !lane.done(w);
            let n = lane.parts.iter().position(|p| floor.sets[p.0].value < 1.0).unwrap_or(0);
            let side = 1 - owner;
            let s = from + if gone { 0.0 } else { n as f32 * PART };
            edge[side] = Some(edge[side].map_or(s, |e| e.min(s)));
        }
    }
    let works = &mut w.level.floor_mut().steeple.board;
    works.edge = edge;
    let ropes = works.ropes;
    for (side, block) in ropes.into_iter().enumerate() {
        let b = &mut w.level.blocks[block];
        (b.center, b.rot) = edge[side].map_or((b.center.with_y(SUNKEN), b.rot), |s| { let (at, rot) = place(side, s - 0.5); (at + Vec3::Y * ROPE / 2.0, rot) });
    }
}

/// 줄을 뛰어넘어 세워 둔 널에 올라앉은 사람을 데려온다. 거기서는 앞을 눌러도 널을 타고 오르내릴 뿐이다.
fn fetch(w: &mut World) {
    let (solo, edge) = (w.solo(), w.level.floor_mut().steeple.board.edge);
    // 널이 끊긴 데에 걸친 자리면 그 앞의 성한 자리.
    let back = |p: Vec3| (0..2).find_map(|side| {
        let (s, by) = measure(side, p);
        edge[side].filter(|e| (e - 0.9..e + CELL).contains(&s) && by.abs() < WIDE / 2.0 + 0.5).map(|e| at(side, e - 2.0, 0.0) + Vec3::Y * RADIUS)
    });
    for i in 0..2 {
        let Some(p) = &mut w.players[i] else { continue };
        let over = p.active() && back(p.pos).is_some();
        // 세워 둔 널을 디뎠어도 거기로 돌려보내지 않는다.
        p.safe = back(p.safe).unwrap_or(p.safe);
        let perched = &mut w.level.floor.as_mut().expect("첨탑이다").steeple.board.perched[i];
        *perched = if over { *perched + 1 } else { 0 };
        if *perched > super::PATIENCE {
            p.catch(solo);
        }
    }
}

/// `i`가 선 상. 짝의 상에 올라섰으면 그 상이고, 둑에서는 제 상이다.
fn table(i: usize, feet: Vec3) -> usize {
    let on = |n: usize| { let (s, by) = measure(n, feet); (0.0..LONG).contains(&s) && by.abs() < WIDE / 2.0 };
    if on(1 - i) && !on(i) { 1 - i } else { i }
}

/// 제 상을 걷고, 앞이 비었으면 서서 기다린다. 걷지 않고 지나친 데가 있으면 되돌아간다.
pub(super) fn bot(b: &Bot) -> Option<Input> {
    let (w, feet) = (b.w, b.feet());
    // 화덕의 어깨에 올라섰으면 먼저 내려선다.
    if feet.y > 1.0 {
        return Some(b.walk(feet + super::heading(w, b.i)? * 4.0));
    }
    let side = table(b.i, feet);
    let (s, _) = measure(side, feet);
    let lanes = &w.level.floor.as_ref()?.throne.lanes;
    let start = |l: &Lane| if l.ferry.is_some() { GULFS[l.owner] } else { l.rank.unwrap_or(0) as f32 * CELL };
    let left = lanes.iter().filter(|l| l.owner == side && !l.done(w) && w.level.switches[l.switch].group == BOARD).map(|l| start(l) + l.ferry.as_ref().map_or(l.lit, |f| f.far)).fold(f32::MAX, f32::min);
    let goal = if s > left + 1.6 { at(side, left.max(0.4), 0.0) } else if (1.0..LONG - 1.0).contains(&s) { at(side, s + 3.0, 0.0) } else {
        if (feet - DOOR[1]).length() < 4.0 {
            return Some(b.walk(DOOR[1] + Vec3::new(-0.6, 0.0, b.lane * 0.9)));
        }
        return Some(ahead(b, feet + super::heading(w, b.i)? * 4.0));
    };
    Some(ahead(b, goal))
}

/// 한 걸음 앞이 비었으면 멈춰 선다.
fn ahead(b: &Bot, goal: Vec3) -> Input {
    let to = (goal - b.p.pos).with_y(0.0);
    let next = b.p.pos + to.normalize_or_zero() * to.length().min(0.9 + b.p.vel.with_y(0.0).length() * 0.12);
    let hole = b.p.ground.is_some() && b.w.level.ground_below(next).is_none_or(|g| g.dist > RADIUS + 0.5);
    if hole { b.walk(b.p.pos) } else { b.walk(goal) }
}

/// 상의 가장자리. 그림이 받침다리와 도르래를 세운다.
pub fn edge(side: usize, by: f32) -> Vec<Vec3> {
    beside(&(0..=40).map(|k| at(side, LONG * k as f32 / 40.0, 0.0)).collect::<Vec<_>>(), by)
}

/// 문이 가로막은 폭의 반. 그림이 같은 폭으로 문을 세운다.
pub const LEAF: f32 = GATE;

#[cfg(test)]
mod tests {
    use super::super::tests::{ALL, places, run, wake};
    use super::*;

    fn lanes(w: &World) -> Vec<(usize, Option<usize>, f32, bool)> {
        w.level.floor.as_ref().unwrap().throne.lanes.iter().filter(|l| w.level.switches[l.switch].group == BOARD).map(|l| (l.owner, l.rank, l.lit, l.done(w))).collect()
    }

    fn over(w: &World) -> bool {
        w.room() != Some(BOARD)
    }

    /// 자리와 거리를 오가도 그대로이고, 두 사람의 상은 길이가 같다.
    #[test]
    fn both_boards_are_one_length() {
        for side in 0..2 {
            for k in 0..=80 {
                let (s, by) = measure(side, at(side, k as f32, 0.7));
                assert!((s - k as f32).abs() < 0.01 && (by - 0.7).abs() < 0.01, "{side} {k} {s} {by}");
            }
        }
        let long = |side: usize| (0..800).map(|k| at(side, k as f32 / 10.0, 0.0).distance(at(side, (k + 1) as f32 / 10.0, 0.0))).sum::<f32>();
        assert!((long(0) - long(1)).abs() < 0.1 && (long(0) - 79.9).abs() < 0.2, "{} {}", long(0), long(1));
    }

    /// 1P만, 2P만, 둘이, 그리고 한 사람이 떠났다 돌아와도 휜 두 상을 끝까지 걷는다. 떨어지지 않고, 가만히 기다리는 시간은 짧다.
    #[test]
    fn the_boards_are_crossed_by_anyone() {
        let runs = ALL.into_iter().map(|who| (who, None)).chain((0..2).flat_map(|i| (1..14).map(move |t| (&[0, 1][..], Some((i, t * 60))))));
        for (who, gone) in runs {
            let mut w = wake(who, 0, 0.0);
            let (from, mut still, mut longest) = (w.tick, [0u32; 2], 0);
            while !over(&w) {
                let t = w.tick - from;
                if let Some((i, at)) = gone {
                    if t == at { w.leave(i) }
                    if t == at + 480 { w.join(i) }
                }
                w.step([w.bot(0), w.bot(1)]);
                for (i, p) in w.players.iter().enumerate() {
                    still[i] = if p.as_ref().is_some_and(|p| p.speed() < 0.5) && !w.paused() && w.fade.is_none() { still[i] + 1 } else { 0 };
                    longest = longest.max(still[i]);
                }
                assert!(t < 60 * 60, "{who:?} {gone:?} {:?} {:?}", places(&w), lanes(&w));
            }
            println!("{who:?} {gone:?} {}틱, 기다림 {longest}", w.tick - from);
            assert!(w.falls == 0 && longest < 300, "{who:?} {gone:?} {} {longest}", w.falls);
        }
    }

    /// 혼자여도 둘이어도 눈이 두 긴 벽을 넘지 않는다. 넘으면 벽의 등짝이 화면을 덮는다.
    #[test]
    fn the_eye_stays_in_the_hall() {
        for who in ALL {
            let mut w = wake(who, 0, 0.0);
            while !over(&w) {
                w.step([w.bot(0), w.bot(1)]);
                for (i, _) in w.players.iter().enumerate().filter(|p| p.1.is_some()) {
                    let eye = w.cameras[i].pose().eye;
                    assert!(w.fade.is_some() || eye.z.abs() < WALL, "{who:?} {eye} {:?}", places(&w));
                }
                assert!(w.tick < 60 * 120, "{who:?} {:?}", places(&w));
            }
        }
    }

    /// 짝이 어디에서 손을 놓아도 잠깐 뒤에 그의 그림자가 마저 걸어 길이 끝난다.
    #[test]
    fn an_idle_partner_holds_nobody() {
        for (idle, stop) in (0..2).flat_map(|i| [0, 90, 200, 320, 420, 500, 560].map(|t| (i, t))) {
            let mut w = wake(&[0, 1], 0, 0.0);
            let from = w.tick;
            let opened = run(&mut w, 60 * 90, |w, i| if i == idle && w.tick - from > stop { Input::IDLE } else { w.bot(i) }, fed);
            assert!(opened, "{idle} {stop} {:?} {:?}", places(&w), lanes(&w));
            println!("{idle} {stop} {}틱", w.tick - from);
        }
    }

    /// 상을 바꾸어 서도, 둘이 한 상에 올라서도 길이 끝난다.
    #[test]
    fn any_table_will_do() {
        for sides in [[1, 0], [0, 0], [1, 1]] {
            let mut w = wake(&[0, 1], 0, 0.0);
            for (i, side) in sides.into_iter().enumerate() {
                w.players[i].as_mut().unwrap().seat(at(side, 2.0 + 1.5 * i as f32, 0.0) + Vec3::Y * RADIUS, Vec3::X);
            }
            let from = w.tick;
            assert!(run(&mut w, 60 * 60, |w, i| w.bot(i), over), "{sides:?} {:?} {:?}", places(&w), lanes(&w));
            println!("{sides:?} {}틱", w.tick - from);
        }
    }

    /// 앞만 눌러도, 짝이 있든 없든 문 앞까지 간다.
    #[test]
    fn forward_alone_crosses_the_boards() {
        for who in ALL {
            let mut w = wake(who, 0, 0.0);
            assert!(run(&mut w, 60 * 60, |_, _| super::super::forward(), over), "{who:?} {:?} {:?}", places(&w), lanes(&w));
            assert_eq!(w.falls, 0, "{who:?}");
            println!("{who:?} {}틱", w.time());
        }
    }

    /// 둘이 옆으로 벗어나 섞인 뒤에도, 줄을 뛰어넘어 세워 둔 널에 올라앉은 뒤에도 앞만 누르면 문 앞까지 간다.
    #[test]
    fn forward_alone_mends_a_bad_start() {
        use glam::Vec2;
        for (side, hold) in [Vec2::NEG_X, Vec2::X].into_iter().flat_map(|s| [60, 120, 180, 240].map(|t| (s, t))) {
            let mut w = wake(&[0, 1], 0, 0.0);
            w.reveal = None;
            (0..hold).for_each(|_| w.step([Input { stick: side, ..Input::IDLE }; 2]));
            assert!(run(&mut w, 60 * 60, |_, _| super::super::forward(), over), "{side} {hold} {:?} {:?}", places(&w), lanes(&w));
        }
        for (me, k, press) in [(1, 0.0, Vec2::NEG_Y), (1, 0.0, Vec2::X), (0, 0.0, Vec2::NEG_Y)] {
            let mut w = wake(&[me], 0, 0.0);
            (0..300).for_each(|_| w.step([w.bot(0), w.bot(1)]));
            let way = Quat::from_rotation_y(k) * Vec3::X;
            for t in 0..80 {
                let p = w.players[me].as_ref().unwrap();
                let mut input = Bot::new(&w, me, p).walk(p.pos + way * 8.0);
                (input.jump, input.dash) = ((4..16).contains(&t) || (26..38).contains(&t), t == 48);
                w.step([input; 2]);
            }
            (0..60).for_each(|_| w.step([Input { stick: press, ..Input::IDLE }; 2]));
            assert!(run(&mut w, 60 * 60, |_, _| super::super::forward(), over), "{me} {press} {:?} {:?}", places(&w), lanes(&w));
        }
    }

    /// 골을 뛰어넘어도 문은 모든 길을 걸어야 열리고, 뛰어넘은 사람이 남은 사람을 가두지 않는다.
    #[test]
    fn a_leaper_skips_nothing() {
        for leaper in 0..2 {
            let mut w = wake(&[0, 1], 1, 0.0);
            w.players[leaper].as_mut().unwrap().seat(DOOR[1] + Vec3::new(-4.0, RADIUS, 0.0), Vec3::X);
            w.step([Input::IDLE; 2]);
            assert!(!fed(&w));
            assert!(run(&mut w, 60 * 40, |w, i| if i == leaper { Input::IDLE } else { w.bot(i) }, fed), "{leaper} {:?} {:?}", places(&w), lanes(&w));
        }
    }

    /// 판의 길을 걷다 말고 짝의 상으로 건너간 사람에게 판이 돌아온다. 혼자여도, 걷던 짝이 멎었어도 앞만 누르면 건넌다.
    #[test]
    fn the_raft_comes_back_for_whoever_waits() {
        for (owner, both) in [(0, false), (1, false), (0, true), (1, true)] {
            for me in if both { vec![1 - owner] } else { vec![0, 1] } {
                let mut w = wake(if both { &[0, 1] } else if me == 0 { &[0] } else { &[1] }, 1, 0.0);
                w.reveal = None;
                let n = w.level.floor.as_ref().unwrap().throne.lanes.iter().position(|l| l.ferry.is_some() && l.owner == owner).unwrap();
                if owner == 1 {
                    let first = w.level.floor.as_ref().unwrap().throne.lanes[n - 1].switch;
                    w.level.switches[first].on_until = u32::MAX;
                }
                let f = w.level.floor_mut().throne.lanes[n].ferry.as_mut().unwrap();
                f.far = 4.0;
                w.level.floor_mut().throne.lanes[n].lit = 4.0;
                let rides = 1 - owner;
                w.players[me].as_mut().unwrap().seat(at(rides, GULFS[owner] - 2.0, 0.0) + Vec3::Y * RADIUS, Vec3::X);
                let done = run(&mut w, 60 * 40, |_, i| if i == me { super::super::forward() } else { Input::IDLE }, fed);
                assert!(done, "{owner} {both} {me} {:?} {:?}", places(&w), lanes(&w));
            }
        }
    }

    /// 두 그릇 앞에 닿으면 둘 다 체력이 차고 등이 감기기 시작한다.
    #[test]
    fn the_soup_mends_both() {
        let mut w = wake(&[0, 1], 1, 0.0);
        w.heroes.iter_mut().for_each(|h| h.hp = 20.0);
        assert!(run(&mut w, 60 * 40, |w, i| w.bot(i), |w| w.level.floor.as_ref().unwrap().steeple.board.eaten > 2));
        assert!(w.heroes.iter().all(|h| h.hp > h.max_hp() * 0.95));
    }
}
