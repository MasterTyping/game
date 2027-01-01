//! 1번 방인 오르간 계단. 어둠에서 솟은 거대한 오르간을 두 계단이 나사처럼 감아 오르고, 한 사람의 걸음이 다른 사람의 계단을 꺼내 놓는다.
//! 1P의 걸음은 오르간의 배에서 돌판을 밀어내고, 2P의 걸음은 세워 둔 나무 건반을 눕힌다. 윗바퀴에서는 돌판도 세워 두었다 눕힌다. 걸을 때마다 오르간이 한 음을 낸다.
//!
//! 한 바퀴를 오르면 단에서 오르간의 심장으로 들어가 엇갈려 건너고, 그 뒤로는 짝이 오르던 쪽의 계단을 오른다.
//! 윗바퀴의 계단은 칸마다 한 조각이 비어 뛰어 넘는다. 혼자면 메아리가 첫 칸부터 짝의 길을 함께 걷는다.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_8, TAU};

use glam::{Quat, Vec3};

use super::SPANS;
use super::steps::{CELL, Coil, Lane, PART, ROUND};
use crate::camera::{Shot, View, Way};
use crate::level::{Block, Level, Look, SwitchKind};
use crate::rooms::Bot;
use crate::turn::Motion;
use crate::{Input, RADIUS, World};

/// 오르간의 축.
pub const CENTER: Vec3 = Vec3::new(SPANS[1][0] + 21.5, 0.0, 0.0);
/// 오르간의 배와, 계단의 안쪽 끝과 바깥 끝, 발밑을 두른 바닥과 둥근 벽의 반지름.
pub const CASE: f32 = 7.9;
pub const STAIR: [f32; 2] = [ROUND - DEEP / 2.0, ROUND + DEEP / 2.0];
pub const DEEP: f32 = 4.2;
pub const RING: f32 = 15.0;
pub const SHAFT: f32 = 21.5;
/// 단의 높이와 지붕의 높이. 한 바퀴에 이만큼씩 오른다.
pub const HEART: f32 = 12.0;
pub const CROWN: f32 = 24.0;
/// 한 바퀴의 칸과, 두 사람이 저마다 잇따라 걷는 길의 수. 마지막 칸에는 발자국이 없다.
const CELLS: usize = 8;
pub const RANKS: usize = CELLS * 2 - 1;
/// 심장을 건너는 두 다리의 가운데 x와 폭의 반, 심장 양 끝의 성한 바닥이 시작하는 z.
pub const BRIDGE: f32 = 1.5;
pub const HALF: f32 = 1.5;
pub const SILL: f32 = 4.0;
/// 두 계단이 바닥에서 시작하는 각도. 그래야 단의 가운데가 오르간의 남쪽과 북쪽이다.
pub const START: [f32; 2] = [-FRAC_PI_2 - FRAC_PI_8, FRAC_PI_2 - FRAC_PI_8];
/// 놓이기 전의 자리: 돌판은 새긴 머리만 내놓고 이만큼 들어가 있고, 건반은 이 각도로 서 있다.
pub const DRAWN: f32 = 3.4;
pub const RAISED: f32 = 1.45;
/// 조각의 두께와, 바깥 끝에서도 틈이 없는 길이의 반.
pub const THICK: f32 = 0.45;
const LONG: f32 = 1.24;
/// 두 사람의 길을 모두 걸으면 켜진다.
pub const SUNG: usize = 1;
/// 발치의 서쪽에 놓인 연주대와 동쪽에 떨어진 관의 자리, 관이 누운 쪽.
pub const CONSOLE: Vec3 = Vec3::new(CENTER.x - CASE - 0.1, 0.0, 0.0);
pub const FALLEN: Vec3 = Vec3::new(CENTER.x + 9.1, 0.0, 5.4);
pub const FALLEN_TURN: f32 = 2.1;
/// 지붕의 가에 큰 관이 솟은 각도의 처음과 끝.
pub const CREST: [f32; 2] = [-FRAC_PI_8, FRAC_PI_8 * 2.0];
/// 들어서는 문과 지붕에서 나가는 문.
pub const DOOR: Vec3 = Vec3::new(SPANS[1][0] + 2.4, 0.0, 0.0);
pub const TOP: Vec3 = Vec3::new(CENTER.x + 4.6, CROWN, 0.0);

/// 계단의 처음에서 `s`만큼 간 자리와 각도. 한 바퀴, 평평한 단, 한 바퀴, 평평한 끝의 차례다.
pub fn stair(side: usize, s: f32) -> (Vec3, Quat) {
    stair_at(CENTER, side, s)
}

/// `c`에 선 기둥을 감는 계단의 자리.
pub fn stair_at(c: Vec3, side: usize, s: f32) -> (Vec3, Quat) {
    let turn = CELL * CELLS as f32;
    let (from, high, rise) = match s {
        s if s < turn => (0.0, 0.0, HEART / turn),
        s if s < turn + CELL => (turn, HEART, 0.0),
        s if s < turn * 2.0 + CELL => (turn + CELL, HEART, HEART / turn),
        _ => (turn * 2.0 + CELL, CROWN, 0.0),
    };
    Coil { axis: c + Vec3::Y * high, start: START[side] + from / ROUND, rise, round: ROUND, side: 0.0, hand: 1.0 }.at(s - from)
}

/// `owner`의 `rank`째 길이 시작하는 계단과 거리. 심장을 건너는 길은 `None`이다. 심장을 건너면 짝이 오르던 쪽의 계단이다.
pub(crate) fn place(owner: usize, rank: usize) -> Option<(usize, f32)> {
    match rank {
        7 => None,
        n if n < 7 => Some((owner, n as f32 * CELL)),
        n => Some((1 - owner, (n + 1) as f32 * CELL)),
    }
}

/// 윗면의 가운데가 `at`인 조각. `half`는 안팎으로의 반이고 `turn`의 +z가 오르간 쪽이다.
fn slab(l: &mut Level, (at, turn): (Vec3, Quat), long: f32, half: f32) -> usize {
    l.blocks.push(Block { center: at - turn * Vec3::Y * THICK / 2.0, half: Vec3::new(long, THICK / 2.0, half), rot: turn, look: Look::Stage });
    l.blocks.len() - 1
}

/// `owner`의 걸음이 놓는 조각 하나.
fn part(l: &mut Level, owner: usize, (at, turn): (Vec3, Quat), long: f32, half: f32, refuge: Vec3) -> (usize, Vec3, Quat) {
    let n = slab(l, (at, turn), long, half);
    let inward = turn * Vec3::Z;
    let block = &mut l.blocks[n];
    // 심장의 둘레에서는 돌판이 들어갈 속이 없어 건반처럼 세워 둔다.
    let motion = if owner == 0 && at.y <= HEART {
        block.center += inward * DRAWN;
        Motion::Slide(-inward * DRAWN)
    } else {
        let (pivot, axis) = (at + inward * half, turn * Vec3::X);
        let away = Quat::from_axis_angle(axis, RAISED);
        (block.center, block.rot) = (pivot + away * (block.center - pivot), away * turn);
        Motion::Turn { at: pivot, axis, angle: -RAISED }
    };
    let set = l.turning(&[n], motion, refuge);
    l.floor_mut().sets[set].steady = true;
    (set, at, turn)
}

/// 축을 두른 벽. `open`이 참인 쪽은 비운다. 쪽의 가운데는 22.5도의 홀수 반 배다.
fn wall(l: &mut Level, c: Vec3, [inner, outer]: [f32; 2], [low, high]: [f32; 2], look: Look, open: impl Fn(f32) -> bool) {
    for angle in (0..16).map(|n| (n as f32 + 0.5) * FRAC_PI_8).filter(|a| !open(*a)) {
        let half = Vec3::new((outer - inner) / 2.0, (high - low) / 2.0, outer * (FRAC_PI_8 / 2.0).tan());
        let rot = Quat::from_rotation_y(-angle);
        l.blocks.push(Block { center: c + rot * Vec3::X * (inner + outer) / 2.0 + Vec3::Y * low.midpoint(high), half, rot, look });
    }
}

pub(super) fn build(l: &mut Level) {
    let v = Vec3::new;
    let c = CENTER;
    let [west, east] = SPANS[1];
    // 문간에서 오르간의 발치까지는 어둠을 건너는 다리다.
    l.ground([west, c.x - RING + 0.6], [-4.0, 4.0]);
    l.disc(c, RING, CASE - 0.6, 1.2);
    // 둥근 벽. 문간만 트였다.
    wall(l, c, [SHAFT, SHAFT + 1.0], [-12.0, 60.0], Look::Unseen, |a| (a - std::f32::consts::PI).abs() < 0.3);
    for (from, to) in [(v(west - 1.0, -12.0, -9.0), v(west, 60.0, 9.0)), (v(west, -12.0, -9.0), v(west + 4.0, 60.0, -4.6)), (v(west, -12.0, 4.6), v(west + 4.0, 60.0, 9.0))] {
        l.wall(from, to, Look::Unseen);
    }
    core(l, c);
    wall(l, c, [CASE - 1.4, CASE], [CROWN, CROWN + 10.0], Look::Stage, |a| !(CREST[0]..CREST[1]).contains(&if a > TAU / 2.0 { a - TAU } else { a }));
    l.wall(CONSOLE + v(-1.15, 0.0, -1.8), CONSOLE + v(0.1, 2.6, 1.8), Look::Stage);
    l.blocks.push(Block { center: FALLEN + Vec3::Y * 0.42, half: v(2.3, 0.42, 0.42), rot: Quat::from_rotation_y(-FALLEN_TURN), look: Look::Stage });
    heart(l, c);
    flights(l, c, SUNG, true);
    let turn = CELL * CELLS as f32;

    // 계단의 가운데와, 뛰어 넘는 빈자리 위와, 심장의 다리 위의 동전.
    let coins = (0..2).flat_map(|side| [12.0, 28.0, 44.0, 60.0, 85.0, 101.0, 117.0, 133.0].map(|s| (side, s)));
    let coins: Vec<_> = coins.map(|(side, s)| stair(side, s).0 + Vec3::Y * if s > turn { 1.9 } else { 0.8 }).chain([-1.0, 1.0].map(|x| c + v(x * BRIDGE, HEART + 0.8, 0.0))).collect();
    l.floor_mut().coins.extend(coins);
    // 떨어진 데서 가장 가까운 그물이 받는다. 안쪽으로 떨어지면 아래 계단에 선다.
    for top in [-3.9, 2.4, 8.1, 14.2, 19.8] {
        l.net([west, east], [-SHAFT, SHAFT], top);
    }
    l.add_fruit(c + v(-9.6, 0.8, 9.6), true);
    l.add_fruit(c + v(-2.5, CROWN + 0.8, 5.0), true);

    // 심장 안에서는 건너가는 쪽을, 지붕에서는 문을 본다.
    let (low, high) = (HEART - 3.0, CROWN - 2.0);
    l.zone(c + v(-3.4, low, -CASE), c + v(0.0, high, CASE), View::behind(Vec3::Z));
    l.zone(c + v(0.0, low, -CASE), c + v(3.4, high, CASE), View::behind(Vec3::NEG_Z));
    l.zone(c + v(-5.6, CROWN - 0.5, -5.6), c + v(5.6, 60.0, 5.6), View::behind(Vec3::X));
    // 문간에서는 오르간을 올려다본다.
    l.shot(v(west - 1.0, -20.0, -9.0), v(c.x - RING - 0.5, 8.0, 9.0), View::Chase { way: Way::Line(Vec3::X), shot: Shot { back: 8.5, up: 2.4, ahead: 6.0, aim: 3.6, lens: 66.0, solid: false } });
    // 오르간을 안쪽에 두고 바깥에서 돈다. 오르는 쪽으로 틀어 앞의 빈자리와 거기로 나올 조각이 함께 보인다.
    let climb = Shot { back: 9.2, up: 5.0, ahead: 3.2, aim: 0.6, lens: 62.0, solid: false };
    l.shot(v(west - 1.0, -20.0, -30.0), v(east + 1.0, 60.0, 30.0), View::Chase { way: Way::Round { axis: c, turn: CLIMB }, shot: climb });
    // 빈 연주대에서 시작해, 관을 따라 지붕까지 올려다본다.
    let opening = View::Rail { run: [Vec3::ZERO; 2], eye: [c + v(-13.0, 2.6, 3.4), c + v(-19.5, 7.5, 6.5)], look: [c + v(-8.0, 2.2, 0.0), c + v(0.0, 14.5, 0.0)], lens: 64.0 };
    l.floor_mut().reveals.push((1, opening));
    l.beat(SUNG, 90, View::glide([c + v(-20.5, CROWN + 11.0, 0.0), c + v(-18.0, CROWN + 9.0, 0.0)], [c + v(-1.0, CROWN, 0.0), c + v(1.0, CROWN + 1.0, 0.0)]));
}

/// 가운데에 선 기둥: 속이 찬 배와, 두 문이 난 가슴과, 지붕.
pub(crate) fn core(l: &mut Level, c: Vec3) {
    let front = |a: f32| (a.rem_euclid(TAU / 2.0) - FRAC_PI_2).abs() < FRAC_PI_8;
    wall(l, c, [CASE - 0.9, CASE], [-1.0, HEART], Look::Stage, |_| false);
    // 심장에서 빠진 사람이 들어가 있는 돌판 위에 서지 않게 배의 속을 채운다.
    wall(l, c, [5.0, CASE - 0.8], [-1.0, HEART - 1.0], Look::Unseen, |_| false);
    wall(l, c, [CASE - 0.9, CASE], [HEART, CROWN - 1.0], Look::Stage, front);
    wall(l, c, [CASE - 0.9, CASE], [HEART + 5.6, CROWN - 1.0], Look::Stage, |a| !front(a));
    l.disc(c + Vec3::Y * CROWN, STAIR[0] + 0.1, 0.0, 1.0);
}

/// 심장의 양 끝 바닥과, 다리가 나오는 양옆의 바람 궤짝.
pub(crate) fn heart(l: &mut Level, c: Vec3) {
    let v = Vec3::new;
    for side in [-1.0f32, 1.0] {
        let (near, far) = (side * SILL, side * (STAIR[0] + 0.1));
        l.wall(c + v(-3.3, HEART - 1.0, near.min(far)), c + v(3.3, HEART, near.max(far)), Look::Stage);
        l.wall(c + v((side * 3.3).min(side * 7.2), HEART - 4.0, -SILL - 0.6), c + v((side * 3.3).max(side * 7.2), HEART + 2.2, SILL + 0.6), Look::Stage);
    }
}

/// 기둥을 감는 두 계단과 두 사람의 길. 길을 다 걸으면 `group`이 켜진다. `gaps`면 윗바퀴의 칸마다 한 조각이 빈다.
pub(crate) fn flights(l: &mut Level, c: Vec3, group: usize, gaps: bool) {
    let v = Vec3::new;
    let turn = CELL * CELLS as f32;
    let whole = |s: f32| s < CELL || (turn..turn + CELL * 2.0).contains(&s) || s >= turn * 2.0 + CELL;
    let steps = ((turn * 2.0 + CELL * 2.0) / PART) as usize;
    for (side, s) in (0..2).flat_map(|side| (0..steps).map(move |n| (side, (n as f32 + 0.5) * PART))).filter(|(_, s)| whole(*s)) {
        let (at, tilt) = stair_at(c, side, s);
        // 비탈과 단이 만나는 데서는 네모의 모서리가 턱이 되어 발에 걸린다. 잘게 나누어 턱을 없앤다.
        for n in [-1.0, 0.0, 1.0] {
            let inward = n * DEEP / 3.0;
            slab(l, (at + tilt * Vec3::Z * inward, tilt), (ROUND - inward + DEEP / 6.0) * (PART / 2.0 / ROUND).tan() + 0.01, DEEP / 6.0 + 0.01);
        }
    }

    let first = l.floor_mut().throne.lanes.len();
    let at = |owner: usize, rank: usize| first + rank * 2 + owner;
    for (rank, owner) in (0..RANKS).flat_map(|r| [(r, 0), (r, 1)]) {
        let base = l.switches.len();
        let mut lane = match place(owner, rank) {
            Some((side, s)) => {
                let (from, _) = stair_at(c, side, s);
                let climbs = Coil { axis: c.with_y(from.y), start: START[side] + s / ROUND, rise: HEART / turn, round: ROUND, side: 0.0, hand: 1.0 };
                let mut lane = Lane::new(owner, from, Vec3::ZERO, CELL, base);
                lane.coil = Some(climbs);
                lane
            }
            None => {
                let way = [Vec3::Z, Vec3::NEG_Z][owner];
                Lane::new(owner, c + v([-BRIDGE, BRIDGE][owner], HEART, 0.0) - way * CELL, way, CELL, base)
            }
        };
        lane.rank = Some(rank);
        l.switch(SwitchKind::Landing, group, lane.at(CELL - 1.0).0);
        // 짝이 다음에 디딜 칸. 심장에서는 다리의 가운데 네 조각이다.
        lane.parts = match place(1 - owner, rank) {
            Some((side, s)) => {
                let refuge = stair_at(c, side, if s < turn { CELL / 2.0 } else { turn + CELL / 2.0 }).0;
                let high = s > turn;
                let gap = |n: &usize| !(gaps && high && *n == 2);
                (0..(CELL / PART) as usize).filter(gap).map(|n| part(l, owner, stair_at(c, side, s + CELL + (n as f32 + 0.5) * PART), LONG, DEEP / 2.0, refuge)).collect()
            }
            None => {
                let way = [Vec3::NEG_Z, Vec3::Z][owner];
                let mid = c + v([BRIDGE, -BRIDGE][owner], HEART, 0.0);
                let turned = Lane::new(1 - owner, mid, way, CELL, 0).at(0.0).1;
                (0..4).map(|n| part(l, owner, (mid + way * (n as f32 - 1.5) * PART, turned), PART / 2.0, HALF, mid - way * (SILL + 1.6))).collect()
            }
        };
        l.floor_mut().throne.lanes.push(lane);
    }
    // 저마다의 발자국이 어느 조각에 박히는지.
    for (rank, owner) in (0..RANKS).flat_map(|r| [(r, 0), (r, 1)]) {
        let lanes = &l.floor_mut().throne.lanes;
        let sets = |maker: &Lane| maker.parts.iter().map(|p| Some(p.0)).collect::<Vec<_>>();
        let under = match rank {
            0 | 8 => vec![],
            7 => { let four = sets(&lanes[at(1 - owner, 7)]); vec![None, None, four[0], four[1]] }
            n if n < 7 || !gaps => sets(&lanes[at(1 - owner, n - 1)]),
            n => { let three = sets(&lanes[at(1 - owner, n - 1)]); vec![three[0], three[1], None, three[2]] }
        };
        l.floor_mut().throne.lanes[at(owner, rank)].under = under;
    }
}

/// 윗바퀴에서 헛디딘 사람은 이만큼(m) 떨어지면 받아 올린다. 아래를 도는 짝의 계단에 떨어지면 먼 길을 되돌아와야 하기 때문이다.
const SLIP: f32 = 2.2;

pub(super) fn step(w: &mut World) {
    let solo = w.solo();
    for p in w.players.iter_mut().flatten() {
        let off = p.pos - CENTER;
        let out = (STAIR[0]..SHAFT).contains(&off.with_y(0.0).length());
        let slipped = p.stood > HEART + 0.2 && p.pos.y - RADIUS < p.stood - SLIP;
        if out && slipped && p.active() && p.ground.is_none() && !p.gliding && p.hook.is_none() {
            p.catch(solo);
        }
    }
}

/// 축을 보는 데서 오르는 쪽으로 화면을 튼 각도.
const CLIMB: f32 = 0.95;

/// 오르간에서 사람이 선 데.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Spot {
    Foot,
    /// 계단과 그 처음에서 간 거리.
    Stair(usize, f32),
    Heart,
    Crown,
}

fn spot(feet: Vec3) -> Spot {
    let off = feet - CENTER;
    let far = off.with_y(0.0).length();
    if far < CASE {
        return if off.y > CROWN - 1.0 { Spot::Crown } else if off.y > HEART - 2.0 { Spot::Heart } else { Spot::Foot };
    }
    let turn = CELL * CELLS as f32;
    // 발밑의 계단 가운데 가장 가까운 것.
    let near = (0..2).flat_map(|side| {
        let s = (off.z.atan2(off.x) - START[side]).rem_euclid(TAU) * ROUND;
        [s, s + turn, s + turn * 2.0].map(|s| (side, s))
    }).filter(|&(_, s)| s < turn * 2.0 + CELL * 2.0).map(|(side, s)| (side, s, off.y - stair(side, s).0.y)).filter(|n| n.2 > -0.3);
    let near = near.min_by(|a, b| a.2.total_cmp(&b.2)).filter(|n| far < STAIR[1] + 0.6 && n.2 < off.y - 0.3);
    near.map_or(Spot::Foot, |(side, s, _)| Spot::Stair(side, s))
}

/// 제 길을 이어 걷고, 다 걸으면 지붕의 문으로 간다.
pub(super) fn bot(b: &Bot) -> Input {
    guide(b, false)
}

/// `shun`이면 걸음이 놓은 바닥을 디디지 않는다.
fn guide(b: &Bot, shun: bool) -> Input {
    let w = b.w;
    let lanes = &w.level.floor.as_ref().expect("옥좌다").throne.lanes;
    let find = |owner: usize, rank: usize| lanes.iter().find(|l| l.owner == owner && l.rank == Some(rank)).expect("길이 있다");
    if b.feet().x < CENTER.x - RING - 0.5 {
        return b.walk(CENTER + Vec3::new(-RING + 1.0, 0.0, b.lane * 1.5));
    }
    // 돌아온 사람은 메아리가 제 길을 걷는 동안 짝을 따라 오른다.
    let works = &w.level.floor.as_ref().expect("옥좌다").throne;
    let mate = w.players[1 - b.i].as_ref().filter(|m| m.active() && works.echo[b.i] && !works.echo[1 - b.i] && find(b.i, 0).done(w) && !find(1 - b.i, RANKS - 1).done(w));
    if let Some(mate) = mate {
        return match spot(mate.pos - Vec3::Y * RADIUS) {
            Spot::Stair(side, s) => go(b, Spot::Stair(side, (s - 2.0).max(0.4)), shun),
            _ if spot(b.feet()) == Spot::Heart => tread(b, mate.pos - (mate.pos - CENTER).with_x(0.0).with_y(0.0).normalize_or_zero(), shun),
            there => go(b, there, shun),
        };
    }
    let Some(lane) = (0..RANKS).map(|n| find(b.i, n)).find(|l| !l.done(w)) else {
        if spot(b.feet()) == Spot::Crown {
            return b.walk(TOP + Vec3::new(-1.0, 0.0, b.lane));
        }
        return match spot(b.feet()) {
            // 끝 단에 다 오르면 지붕으로 들어선다.
            Spot::Stair(_, s) if s > CELL * 17.0 => tread(b, CENTER + (b.feet() - CENTER).with_y(0.0).normalize() * 5.0, shun),
            Spot::Stair(side, s) if s > CELL * CELLS as f32 => go(b, Spot::Stair(side, CELL * 17.6), shun),
            _ => go(b, Spot::Stair(1 - b.i, CELL * 17.6), shun),
        };
    };
    let at = if lane.lead == Some(b.i) { CELL + 1.0 } else { lane.lit.clamp(0.4, CELL - 0.4) };
    match place(lane.owner, lane.rank.unwrap_or(0)) {
        Some((side, s)) => go(b, Spot::Stair(side, s + at), shun),
        // 짝의 쪽으로 올라와 버렸으면 내려가 제 계단으로 다시 오른다.
        None => match spot(b.feet()) {
            Spot::Heart if (b.feet() - lane.from).dot(lane.way) < lane.lit + 3.0 => tread(b, lane.at(at).0, shun),
            Spot::Stair(side, _) if side == b.i => go(b, Spot::Heart, shun),
            _ => go(b, Spot::Stair(b.i, CELL * 7.5), shun),
        },
    }
}

/// 계단과 발치와 심장을 이어 `goal`로 간다.
fn go(b: &Bot, goal: Spot, shun: bool) -> Input {
    let (w, feet) = (b.w, b.feet());
    let turn = CELL * CELLS as f32;
    let landing = turn + CELL / 2.0;
    let along = |side: usize, from: f32, to: f32| {
        let ahead = from + (to - from).clamp(-3.8, 3.8);
        if ahead < 0.2 { tread(b, stair(side, 0.0).0 + (stair(side, 0.0).0 - stair(side, 1.5).0).with_y(0.0), shun) } else { leap(b, side, from, ahead, shun) }
    };
    let high = match goal { Spot::Stair(_, s) => s > turn, Spot::Foot => false, _ => true };
    let whole = |side: usize| w.level.ground_below(stair(side, turn - 1.0).0 + Vec3::Y * RADIUS).is_some_and(|g| g.dist < 1.0);
    match (spot(feet), goal) {
        (Spot::Stair(side, s), Spot::Stair(to, there)) if side == to && (s > turn || !high || whole(side)) => along(side, s, there),
        // 단에서 심장으로 들어선다. 1P가 건너는 다리는 서쪽이다.
        (Spot::Stair(side, s), _) if high && s > turn - 0.5 => {
            if (s - landing).abs() > 2.4 { return along(side, s, landing) }
            let north = side == 0;
            tread(b, CENTER + Vec3::new(if north { -BRIDGE } else { BRIDGE }, HEART, if north { -5.0 } else { 5.0 }), shun)
        }
        (Spot::Stair(side, s), _) => along(side, s, if high && whole(side) { landing } else { -2.0 }),
        (Spot::Heart, Spot::Stair(to, _)) if high => {
            // 서쪽 다리는 남쪽으로, 동쪽 다리는 북쪽으로 건넌다.
            let (x, z) = if to == 0 { (BRIDGE, -9.4) } else { (-BRIDGE, 9.4) };
            let off = feet - CENTER;
            tread(b, CENTER + Vec3::new(x, HEART, if (off.x - x).abs() > 0.8 { off.z.clamp(-6.0, 6.0) } else { z }), shun)
        }
        (Spot::Heart | Spot::Crown, _) => tread(b, CENTER + Vec3::new(0.0, 0.0, 9.5 * feet.z.signum()), shun),
        (Spot::Foot, _) => {
            // 발치에서는 계단의 바깥으로 돌아 첫 칸 앞에 선다.
            let to = if let Spot::Stair(to, _) = goal && (!high || whole(to)) { to } else { usize::from(!whole(0)) };
            let off = feet - CENTER;
            let short = |a: f32| (a + TAU / 2.0).rem_euclid(TAU) - TAU / 2.0;
            let left = short(START[to] - 1.6 / ROUND - off.z.atan2(off.x));
            let wide = off.with_y(0.0).length();
            let near = (if wide < STAIR[1] { -0.45 } else { -0.14 }..0.14).contains(&left);
            // 계단 옆구리에 걸리지 않게 바깥으로 나온 뒤에 돈다.
            let angle = off.z.atan2(off.x) + if wide < 13.0 { 0.0 } else { left.clamp(-0.26, 0.26) };
            let far = if near { ROUND } else { 14.0 };
            let aim = if near && wide < ROUND + 1.0 { stair(to, 2.0).0 } else { CENTER + Vec3::new(angle.cos(), 0.0, angle.sin()) * far };
            tread(b, aim, shun)
        }
    }
}

/// 계단을 따라 간다. 빈 조각은 건너편이 놓여 있으면 뛰어 넘고, 아니면 그 앞에서 기다린다.
fn leap(b: &Bot, side: usize, from: f32, to: f32, shun: bool) -> Input {
    let way = (to - from).signum();
    let floor = b.w.level.floor.as_ref().expect("옥좌다");
    // 오는 중인 조각은 아직 바닥이 아니다.
    let there = |s: f32| {
        let whole = stair(side, ((s / PART).floor() + 0.5) * PART).0;
        let coming = floor.throne.lanes.iter().flat_map(|l| &l.parts).any(|&(n, at, _)| at.distance(whole) < 0.1 && floor.sets[n].value < 1.0);
        !coming && solid(b, stair(side, s).0, shun)
    };
    let ahead = |d: f32| stair(side, from + way * d).0;
    if b.p.ground.is_none() {
        // 떨어질 때는 앞에서 가장 가까운 바닥으로 내린다.
        let land = (1..12).map(|n| n as f32 * 0.35).find(|&d| there(from + way * d) && there(from + way * (d + 0.7)));
        return Input { jump: b.hop(false), ..b.walk(ahead(if b.p.vel.y > 0.0 { 3.6 } else { land.unwrap_or(3.6) })) };
    }
    let hole = !there(from + way * 0.9);
    let over = [3.2, 3.6, 4.0].into_iter().all(|d| there(from + way * d));
    // 아직 오는 중인 조각에는 뛰어들지 않는다. 처음부터 비워 둔 데만 넘는다.
    let gap = from > CELL * 9.5 && (CELL / 2.0..CELL * 0.75).contains(&((from + way * 0.9) % CELL));
    if hole && gap && over && (to - from).abs() > 2.0 {
        return Input { jump: b.hop(true), ..b.walk(ahead(3.6)) };
    }
    if hole && !over && way < 0.0 && b.w.level.ground_below(ahead(2.0)).is_some_and(|g| g.dist < 8.0) {
        // 내려갈 칸이 아직 없으면 아래를 도는 짝의 계단으로 뛰어내린다.
        return b.walk(ahead(2.4));
    }
    // 오는 조각의 길을 막지 않게 가장자리에서 한 걸음 물러나 기다린다.
    if hole && !gap && !there(from + way * 0.65) {
        return b.walk(ahead(-1.2));
    }
    tread(b, stair(side, to).0, shun)
}

fn solid(b: &Bot, at: Vec3, shun: bool) -> bool {
    let p = at.with_y(at.y + RADIUS);
    b.w.level.ground_below(p).is_some_and(|g| g.dist < RADIUS + 0.6) && !(shun && made(b, p))
}

/// `p`가 걸음이 놓은 조각 위인지. 굳은 조각은 벌에서 풀려 있어 자리로 본다.
fn made(b: &Bot, p: Vec3) -> bool {
    let lanes = &b.w.level.floor.as_ref().expect("옥좌다").throne.lanes;
    lanes.iter().filter(|l| l.rank.is_some()).flat_map(|l| &l.parts).any(|&(_, at, turn)| {
        let off = turn.inverse() * (p - Vec3::Y * RADIUS - at);
        off.x.abs() < PART / 2.0 && off.y.abs() < 0.6 && off.z.abs() < if at.y == HEART { HALF } else { DEEP / 2.0 }
    })
}

/// 앞이 비었으면 멈춰 기다리며 걷는다.
fn tread(b: &Bot, goal: Vec3, shun: bool) -> Input {
    let to = (goal - b.p.pos).with_y(0.0);
    let ahead = b.feet() + to.normalize_or_zero() * to.length().min(0.9 + b.p.vel.with_y(0.0).length() * 0.12);
    if b.p.ground.is_some() && !solid(b, ahead, shun) { b.walk(b.p.pos) } else { Input { jump: b.hop(false), ..b.walk(goal) } }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::Player;
    use crate::castle::Floor;
    use crate::throne::steps::tests::{dice, wild, world as banquet};

    const IDLE: Input = Input::IDLE;

    /// 다 놓인 뒤에 `side`의 계단을 끝까지 오른다. 짝의 계단의 단에 서 있으면 심장을 건너간다.
    pub(in crate::throne) fn climb(w: &World, i: usize, side: usize) -> Input {
        go(&Bot::new(w, i, who(w, i)), Spot::Stair(side, CELL * 17.6), false)
    }

    fn floor(w: &World) -> &Floor {
        w.level.floor.as_ref().unwrap()
    }

    fn lane(w: &World, owner: usize, rank: usize) -> &Lane {
        floor(w).throne.lanes.iter().find(|l| l.owner == owner && l.rank == Some(rank)).unwrap()
    }

    fn who(w: &World, i: usize) -> &Player {
        w.players[i].as_ref().unwrap()
    }

    fn put(w: &mut World, i: usize, feet: Vec3) {
        w.players[i].as_mut().unwrap().seat(feet + Vec3::Y * RADIUS, Vec3::X);
        w.step([IDLE; 2]);
    }

    fn wait(w: &mut World, ticks: u32) {
        (0..ticks).for_each(|_| w.step([IDLE; 2]));
    }

    /// 문을 막 지나 오르간 앞에 선 세계.
    fn world(players: &[usize]) -> World {
        let mut w = banquet(players);
        w.reveal = None;
        for &i in players { put(&mut w, i, DOOR + Vec3::new(1.5, 0.0, i as f32 * 2.0 - 1.0)) }
        w
    }

    /// 두 사람의 길을 `ranks`까지 다 걸은 것으로 친다.
    fn finish(w: &mut World, ranks: usize) {
        for (owner, rank) in (0..ranks).flat_map(|r| [(0, r), (1, r)]) {
            let n = lane(w, owner, rank).switch;
            w.level.switches[n].on_until = u32::MAX;
        }
        wait(w, 240);
    }

    fn lit(w: &World) -> Vec<(usize, f32, bool)> {
        floor(w).throne.lanes.iter().filter_map(|l| Some((l.rank?, l.lit, l.done(w)))).filter(|l| !l.2).collect()
    }

    fn done(w: &World) -> bool {
        w.level.group_on(SUNG, w.tick)
    }

    /// 1P만, 2P만, 둘이, 그리고 한 사람이 떠났다 돌아와도 지붕까지 오른다. 멈춰 기다리는 시간은 짧고, 떨어지지 않고, 문이 열리는 것을 본다.
    #[test]
    fn the_organ_is_climbed_by_anyone() {
        let runs = [(&[0][..], None), (&[1], None), (&[0, 1], None)].into_iter().chain([0, 1].into_iter().flat_map(|i| (0..13).map(move |t| (&[0, 1][..], Some((i, 60 + t * 60))))));
        for (who, gone) in runs {
            let mut w = world(who);
            let from = w.tick;
            let (mut still, mut longest, mut seen) = ([0u32; 2], 0, false);
            let mut hidden = [[0u32; 4]; 2];
            while w.room() == Some(1) {
                if let Some((i, t)) = gone {
                    if w.tick - from == t { w.leave(i) }
                    if w.tick - from == t + 240 { w.join(i) }
                }
                w.step([w.bot(0), w.bot(1)]);
                seen |= done(&w) && (w.reveal.is_some() || w.cinema.filming());
                assert!(w.tick - from < 60 * 90, "{who:?} {gone:?} {:.1?} {:?}", w.players.iter().flatten().map(|p| (p.pos - CENTER, spot(p.pos - Vec3::Y * RADIUS))).collect::<Vec<_>>(), lit(&w));
                for (i, p) in w.players.iter().enumerate().filter_map(|(i, p)| Some((i, p.as_ref()?))) {
                    if w.paused() || w.room() != Some(1) { continue }
                    still[i] = if (p.pos - p.prev_pos).with_y(0.0).length() < 0.02 { still[i] + 1 } else { 0 };
                    longest = longest.max(still[i]);
                    // 심장의 문을 나설 때 화면은 관 너머로 돌아 나온다. 방을 여는 화면과 문이 열리는 화면은 저마다의 시험에서 본다.
                    if w.reveal.is_some() || p.pos.x < CENTER.x - RING + 1.5 { continue }
                    let (c, head) = (&w.cameras[i], p.pos + Vec3::Y * 0.5);
                    let out = !crate::camera::report::sees([c.eye(), c.target()], c.pose().lens, if w.solo() || w.one_screen { 16.0 / 9.0 } else { 637.0 / 720.0 }, p.pos);
                    let shut = out || w.level.blocks.iter().filter(|b| b.solid() && b.look != Look::Unseen).any(|b| b.ray(head, c.eye() - head).is_some_and(|(t, _)| t < 1.0));
                    let [all, bad, run, most] = &mut hidden[i];
                    (*all, *bad, *run) = (*all + 1, *bad + u32::from(shut), if shut { *run + 1 } else { 0 });
                    *most = (*run).max(*most);
                }
            }
            println!("{who:?} {gone:?} {:.1}초, 가장 오래 선 틱 {longest}, 떨어진 수 {}, 가림 {hidden:?}, 문이 열리는 화면 {seen}", (w.tick - from) as f32 / 60.0, w.falls);
            assert!(w.falls == 0 && longest < if gone.is_some() { 900 } else { 300 } && seen, "{who:?} {gone:?} {longest} {} {seen}", w.falls);
            assert!(hidden.iter().all(|[all, bad, _, most]| bad * 11 <= *all && *most <= 60), "{who:?} {gone:?} {hidden:?}");
        }
    }

    /// 혼자면 첫 칸을 걷는 동안 제 앞의 칸이 놓인다. 둘이면 짝의 앞에만 놓인다.
    #[test]
    fn a_lone_first_step_lays_the_next() {
        for (i, who_is) in [(0, &[0][..]), (1, &[1]), (0, &[0, 1]), (1, &[0, 1])] {
            let mut w = world(who_is);
            let foot = lane(&w, i, 0).at(0.4).0 + Vec3::Y * 0.1;
            put(&mut w, i, foot);
            for _ in 0..60 * 3 {
                let mut inputs = [IDLE; 2];
                if lane(&w, i, 0).lit < 5.0 { inputs[i] = w.bot(i) }
                w.step(inputs);
            }
            let laid = |owner: usize| floor(&w).sets[lane(&w, owner, 0).parts[0].0].value;
            assert!(!lane(&w, i, 0).done(&w) && laid(i) == 1.0, "{i} {who_is:?} {}", lane(&w, i, 0).lit);
            assert_eq!(laid(1 - i), f32::from(who_is.len() == 1), "{i} {who_is:?}");
        }
    }

    /// 놓인 조각을 밟지 않으면 둘째 칸에도 오르지 못한다.
    #[test]
    fn nobody_climbs_without_the_steps_of_the_other() {
        for who in [&[0][..], &[1], &[0, 1]] {
            let mut w = world(who);
            for _ in 0..60 * 30 {
                let play = |i: usize| w.players[i].as_ref().map_or(IDLE, |p| guide(&Bot::new(&w, i, p), true));
                w.step([play(0), play(1)]);
            }
            assert!((0..2).all(|i| lane(&w, i, 0).done(&w) && !lane(&w, i, 1).done(&w)) && !done(&w), "{who:?} {:?}", lit(&w));
        }
    }

    /// 모든 능력과 장화가 있어도 한 줄이라도 덜 걸으면 지붕의 문이 열리지 않는다.
    #[test]
    fn nothing_opens_the_roof_but_every_step() {
        for (owner, rank) in [0, 1, 5, 7, 8, 11, 14].into_iter().flat_map(|r| [(0, r), (1, r)]) {
            for (who, seed) in [&[0][..], &[1], &[0, 1]].into_iter().flat_map(|who| (0..4u32).map(move |s| (who, s))) {
                let mut w = world(who);
                w.party.wares.push(crate::rpg::Ware::Boots);
                // 혼자면 메아리가 짝의 길을 이으니, 같은 차례의 두 길을 함께 비운다.
                let left = [Some(owner), (who.len() == 1).then_some(1 - owner)].map(|o| o.map(|o| lane(&w, o, rank).switch));
                w.level.switches.iter_mut().enumerate().filter(|(k, _)| !left.contains(&Some(*k))).for_each(|(_, s)| s.on_until = u32::MAX);
                wait(&mut w, 60);
                for &i in who {
                    let at = [CENTER + Vec3::new(1.0, CROWN, 2.0), lane(&w, owner, rank).at(5.0).0, lane(&w, owner, rank).at(-1.5).0][(seed as usize + i) % 3];
                    put(&mut w, i, at + Vec3::Y * 0.2);
                }
                let mut roll = dice(seed + rank as u32 * 101 + 1);
                let (mut inputs, mut far) = ([IDLE; 2], 0.0f32);
                for t in 0..60 * 15 {
                    if t % 12 == 0 {
                        for &i in who { inputs[i] = wild(&w, i, &mut roll, Vec3::ZERO) }
                    }
                    w.step(inputs);
                    if lane(&w, owner, rank).done(&w) {
                        assert!(CELL - far < 0.6, "{owner} {rank} {who:?} {seed} {far}");
                        break;
                    }
                    let most = lane(&w, owner, rank).lit.max(if who.len() == 1 { lane(&w, 1 - owner, rank).lit } else { 0.0 });
                    far = far.max(most);
                    // 들어온 문으로 돌아가는 것은 앞서 나가는 것이 아니다.
                    if w.room() == Some(0) { break }
                    assert!(w.room() == Some(1) && !done(&w), "{owner} {rank} {who:?} {seed}");
                }
            }
        }
    }

    /// 아무렇게나 뛰어다닌 뒤에도, 짝이 떠난 뒤에도 지붕까지 갈 수 있다.
    #[test]
    fn no_mess_ever_locks_the_stair() {
        let mut worst = 0;
        for seed in 1..60u32 {
            let mut w = world(&[0, 1]);
            let ranks = seed as usize % 14;
            finish(&mut w, ranks);
            for i in 0..2 {
                let at = stair(i, seed as f32 * 13.7 % ((ranks + 1) as f32 * CELL)).0;
                if w.level.firm(at) { put(&mut w, i, at) }
            }
            let mut roll = dice(seed);
            let mut inputs = [IDLE; 2];
            for t in 0..60 * 12 {
                if t % 12 == 0 { inputs = [0, 1].map(|i| wild(&w, i, &mut roll, Vec3::ZERO)) }
                w.step(inputs);
            }
            if seed.is_multiple_of(3) { w.leave(seed as usize % 2) }
            let from = w.tick;
            while w.room() == Some(1) {
                w.step([w.bot(0), w.bot(1)]);
                assert!(w.tick - from < 60 * 90, "초 {seed} {:.1?} {:?}", w.players.iter().flatten().map(|p| (p.pos - CENTER, spot(p.pos - Vec3::Y * RADIUS))).collect::<Vec<_>>(), lit(&w));
            }
            worst = worst.max(w.tick - from);
        }
        println!("가장 오래 걸린 마무리 {:.1}초", worst as f32 / 60.0);
    }

    /// 계단의 어디서 바깥으로 떨어져도 가까운 데로 돌아온다. 안쪽 아래에 계단이 있으면 거기에 선다.
    #[test]
    fn a_fall_from_the_stair_returns_nearby() {
        // 바깥으로 넘어진 거리. 윗바퀴의 빈자리에서는 그대로 빠진다.
        for ((s, out), i) in [20.0, 36.0, 52.0, 68.0, 78.0, 92.0, 107.0, 126.0].map(|s| (s, 5.4)).into_iter().chain([(83.4, 0.0), (107.4, 0.0), (131.4, 0.0)]).flat_map(|s| [(s, 0), (s, 1)]) {
            let mut w = world(&[0, 1]);
            finish(&mut w, RANKS);
            let (at, turn) = stair(i, s);
            put(&mut w, i, at + Vec3::Y * 0.1);
            wait(&mut w, 20);
            assert!((who(&w, i).pos - at).length() < 1.2, "{i} {s} 미끄러진다 {}", who(&w, i).pos - at);
            let p = w.players[i].as_mut().unwrap();
            p.pos = if out > 0.0 { at - turn * Vec3::Z * out } else { stair(i, s + 1.6).0 } + Vec3::Y;
            p.ground = None;
            let mut ticks = 0;
            while { let p = who(&w, i); !p.active() || p.ground.is_none() } {
                w.step([IDLE; 2]);
                ticks += 1;
                assert!(ticks < 60 * 6);
            }
            // 첫 바퀴의 낮은 데서는 발치의 바닥에 그대로 선다.
            let back = who(&w, i).pos;
            assert!(back.distance(at) < 4.0 || back.y == RADIUS && s < 30.0, "{i} {s} {at} {back}");
        }
    }

    /// 둘이 온 힘으로 달려도 바닥이 먼저 놓인다. 함께 출발하면 멈추지 않고 단까지 오른다.
    #[test]
    fn two_who_climb_together_never_stop() {
        for late in [0, 10, 20] {
            let mut w = world(&[0, 1]);
            for i in 0..2 { put(&mut w, i, stair(i, 0.6).0 + Vec3::Y * 0.1) }
            let from = w.tick;
            let mut still = 0;
            while (0..2).any(|i| who(&w, i).pos.y < HEART + 0.3) {
                let go = |i: usize| if i == 0 || w.tick - from >= late { w.bot(i) } else { IDLE };
                w.step([go(0), go(1)]);
                still += u32::from(w.tick - from > late + 60 && w.players.iter().flatten().any(|p| p.pos.y < HEART && p.vel.with_y(0.0).length() < 3.0));
                assert!(w.falls == 0 && w.tick - from < 60 * 14, "{late}");
            }
            assert!(still <= [0, 12, 40][late as usize / 10], "{late} {still}");
        }
    }

    /// 다 걸은 계단은 저장했다 이어도 놓여 있다.
    #[test]
    fn the_stair_is_there_when_the_castle_is_opened_again() {
        for ranks in [0, 1, 6, 8, 12, RANKS] {
            let mut w = world(&[0]);
            for (owner, rank) in (0..ranks).flat_map(|r| [(0, r), (1, r)]) {
                let n = lane(&w, owner, rank).switch;
                w.level.switches[n].on_until = u32::MAX;
            }
            w.level.floor_mut().throne.ready = false;
            wait(&mut w, 200);
            for (owner, rank) in (0..RANKS).flat_map(|r| [(0, r), (1, r)]) {
                for &(n, at, _) in &lane(&w, owner, rank).parts {
                    assert_eq!((floor(&w).sets[n].value, w.level.firm(at)), (f32::from(rank < ranks), rank < ranks), "{ranks} {owner} {rank}");
                }
            }
        }
    }

    /// 메아리는 남은 사람이 걷는 동안에만 가고, 돌아온 사람이 제 길 하나를 다 걸으면 그친다.
    #[test]
    fn the_echo_follows_the_one_who_stays() {
        let mut w = world(&[0]);
        finish(&mut w, 3);
        wait(&mut w, 300);
        assert_eq!((lane(&w, 0, 3).lit, lane(&w, 1, 3).lit), (0.0, 0.0));
        while lane(&w, 0, 3).lit < 4.0 {
            w.step([w.bot(0), IDLE]);
            assert!(w.tick < 60 * 60);
        }
        assert!(lane(&w, 1, 3).lit > 2.0 && lane(&w, 1, 3).lead.is_none());
        w.join(1);
        assert!(floor(&w).throne.echo[1]);
        // 짝을 따라다니는 동안에는 이어지고, 제 계단에 올라 한 칸을 걸어야 그친다.
        let start = lane(&w, 1, 4).at(0.5).0 + Vec3::Y * 0.1;
        put(&mut w, 1, start);
        while floor(&w).throne.echo[1] {
            let p = who(&w, 1);
            let Spot::Stair(1, s) = spot(p.pos - Vec3::Y * RADIUS) else { panic!("{}", p.pos - CENTER) };
            let own = leap(&Bot::new(&w, 1, p), 1, s, s + 3.0, false);
            w.step([w.bot(0), own]);
            assert!(w.tick < 60 * 60, "{s} {:?}", lit(&w));
        }
    }
}
