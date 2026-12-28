//! 새 1층 "너새의 지붕". 설계는 `docs/REMAKE.md` 7장이고, 다른 층이 다 될 때까지 `--place=Roof`로만 연다. 지금은 첫 방뿐이다.
//!
//! 지하실과 문간 비계: 밖으로 나가는 큰 문은 빗장이 질려 있다. 두 거친 벽을 차고 올라 비계에 서고, 둥근 벽을 거의 한 바퀴 감아 올라 그 문의 바로 위로 넘는다.
//! 각은 `AXIS`에서 동쪽이 0도이고 북쪽으로 잰다(도). 길은 각이 커지는 쪽으로 오른다.

use std::f32::consts::FRAC_PI_2;

use glam::{Quat, Vec2, Vec3};

use crate::camera::{BEHIND, Pose, Shot, View, Way};
use crate::castle::{Place, Swap};
use crate::level::{Block, Level, Look, SwitchKind};
use crate::rooms::{Bot, plate, slide};
use crate::rpg::Skill;
use crate::{Input, World};

pub const SPANS: [[f32; 2]; 1] = [[0.0, 48.0]];
/// 방의 가운데와, 벽의 안쪽 반지름.
pub const AXIS: Vec3 = Vec3::new(24.0, 0.0, 0.0);
pub const WALL: f32 = 23.5;
/// 비계의 길 가운데의 반지름과 반폭과 두께.
pub const WALK: f32 = 16.5;
pub const HALF: f32 = 2.4;
pub const THICK: f32 = 0.4;
/// 비계가 오르기 시작하는 각과 다 오르는 각, 그 높이. 널은 `END`까지 있다.
pub const RISE: [[f32; 2]; 2] = [[140.0, 6.0], [416.0, 16.0]];
pub const END: f32 = 430.0;
/// 널이 빠진 데. 가운데 것은 뛰어 건널 수 없고, 짝이 걸어 주는 다리로만 건넌다.
pub const GAPS: [[f32; 2]; 3] = [[195.0, 205.0], BRIDGE, [375.0, 385.0]];
pub const BRIDGE: [f32; 2] = [260.0, 325.0];
/// 다리 두 줄의 반지름과 반폭. 안쪽은 이쪽의 발판이 붙들고, 바깥쪽은 건너간 사람이 걸어 준다.
pub const ROWS: [f32; 2] = [15.3, 17.7];
pub const ROW: f32 = 1.12;
/// 비계의 높은 마당과, 문 위의 처마.
pub const LOFT: f32 = 24.0;
/// 문의 반폭과 높이. 북쪽 벽의 한가운데에 있다.
pub const DOOR: [f32; 2] = [3.0, 9.0];
/// 두 굴뚝의 거친 면: 서쪽과 동쪽 x, 바닥과 서쪽 벽의 윗면, 북쪽과 남쪽 끝.
pub const FLUES: [([f32; 2], [f32; 2], [f32; 2]); 2] = [([12.5, 17.0], [0.0, 6.0], [-15.0, -10.5]), ([22.5, 27.0], [16.0, LOFT], [-23.3, -16.6])];
/// 두레박의 아래쪽 윗면 가운데. 먼저 오른 사람이 내려 준다.
pub const HOISTS: [Vec3; 2] = [Vec3::new(14.2, 0.05, -7.3), Vec3::new(24.1, 16.05, -14.9)];

const KICK: usize = 0;
const NEAR: usize = 1;
const FAR: usize = 2;
const ROPES: [usize; 2] = [3, 4];
const OUT: usize = 5;
/// 처마 끝의 두 발판. 함께 서면 바깥으로 나간다.
const SILLS: [Vec3; 2] = [Vec3::new(15.6, LOFT, -18.4), Vec3::new(15.6, LOFT, -15.4)];

pub fn spot(r: f32, a: f32, y: f32) -> Vec3 {
    let (sin, cos) = a.to_radians().sin_cos();
    AXIS + Vec3::new(r * cos, y, -r * sin)
}

/// 비계의 길에서 각 `a`의 높이.
pub fn height(a: f32) -> f32 {
    let [[from, low], [to, high]] = RISE;
    low + (high - low) * ((a - from) / (to - from)).clamp(0.0, 1.0)
}

/// 비계의 널 한 장마다의 두 끝. `r`은 가운데의 반지름이다.
fn boards([from, to]: [f32; 2], r: f32) -> impl Iterator<Item = [Vec3; 2]> {
    let count = ((to - from) / 9.0).round();
    let at = move |k: usize| { let a = from + (to - from) * k as f32 / count; spot(r, a, height(a)) };
    (0..count as usize).map(move |k| [at(k), at(k + 1)])
}

/// 처음부터 놓여 있는 비계의 널.
pub fn decks() -> impl Iterator<Item = [Vec3; 2]> {
    let ends = std::iter::once(RISE[0][0]).chain(GAPS.map(|g| g[1]));
    ends.zip(GAPS.map(|g| g[0]).into_iter().chain([END])).flat_map(|(from, to)| boards([from, to], WALK))
}

/// 두 끝을 잇는 널의 한가운데와 기울기와 길이. 어느 쪽으로 가든 옆으로는 기울지 않는다.
pub fn lie([a, b]: [Vec3; 2]) -> (Vec3, Quat, f32) {
    let line = b - a;
    let turn = Quat::from_rotation_y(f32::atan2(-line.z, line.x));
    (a.midpoint(b), turn * Quat::from_rotation_z(line.y.atan2(line.with_y(0.0).length())), line.length())
}

/// 비계를 받친 장대의 발과 머리. 안쪽과 바깥쪽이 차례로 짝이다. 다리의 밑과 굴뚝의 둘레는 비운다.
pub fn posts() -> impl Iterator<Item = [Vec3; 2]> {
    let ends = [158.0, 184.0, 212.0, 235.0, 255.0, 330.0, 350.0, 370.0, 392.0, 412.0];
    ends.into_iter().flat_map(|a| [WALK - HALF - 0.35, WALK + HALF + 0.35].map(|r| [spot(r, a, 0.0), spot(r, a, height(a) - 0.2)]))
}

/// 깨어난 두 침상의 자리와 각.
pub const COTS: [(Vec3, f32); 2] = [(Vec3::new(4.6, 0.0, -6.2), 1.9), (Vec3::new(7.4, 0.0, -6.6), 1.5)];

/// `a`에서 `b`까지의 널. 이웃과 바깥쪽 모서리까지 맞닿게 `over`만큼 길다.
fn board(l: &mut Level, ends: [Vec3; 2], half: f32, over: f32, look: Look) -> usize {
    let (middle, rot, long) = lie(ends);
    l.blocks.push(Block { center: middle - rot * Vec3::Y * THICK / 2.0, half: Vec3::new(long / 2.0 + over, THICK / 2.0, half), rot, look });
    l.blocks.len() - 1
}

pub(crate) fn level() -> Level {
    let mut l = Level::rooms(Place::Roof, &SPANS, SPANS[0][1]);
    let v = Vec3::new;
    l.disc(AXIS, WALL + 0.4, 0.0, 2.0);
    for n in 0..24 {
        let a = n as f32 * 15.0;
        let half = v(0.5, 32.0, (WALL + 1.0) * 7.5f32.to_radians().tan() + 0.05);
        l.blocks.push(Block { center: spot(WALL + 0.5, a, 30.0), half, rot: Quat::from_rotation_y(a.to_radians()), look: Look::Unseen });
    }

    // 비계
    for piece in decks() {
        board(&mut l, piece, HALF, 0.22, Look::Stage);
    }
    for [foot, top] in posts() {
        l.wall(foot - v(0.15, 0.0, 0.15), top + v(0.15, 0.0, 0.15), Look::Unseen);
    }
    for (at, _) in COTS {
        l.wall(at - v(0.6, 0.0, 1.1), at + v(0.6, 0.6, 1.1), Look::Unseen);
    }
    // 끌려 올라와 걸리는 다리. 안쪽은 발판을 밟은 동안만, 바깥쪽은 한 번 걸리면 남는다.
    for (r, group) in ROWS.into_iter().zip([NEAR, FAR]) {
        for piece in boards(BRIDGE, r) {
            let block = board(&mut l, piece, ROW, 0.12, Look::Gate(group));
            l.blocks[block].center.y -= 7.0;
            slide(&mut l, group, block, Vec3::Y * 7.0, group == FAR);
        }
    }
    let [near, far] = [BRIDGE[0] - 5.0, BRIDGE[1] + 5.0].map(height);
    plate(&mut l, NEAR, spot(ROWS[1], BRIDGE[0] - 5.0, near), None);
    let held = l.switches.len() - 1;
    plate(&mut l, FAR, spot(ROWS[0], BRIDGE[1] + 5.0, far), None);
    // 혼자면 밟고 나서 건너갈 틈이 있다.
    l.floor_mut().swaps.push(Swap::Hold(held, Some(480)));

    // 두 굴뚝: 동쪽 벽의 밑으로 들어가 벽을 차고 올라 서쪽 벽을 넘는다.
    for (([west, east], [low, high], [north, south]), group) in FLUES.into_iter().zip(ROPES) {
        l.wall(v(west - 1.0, low, north), v(west, high, south), Look::Stage);
        l.wall(v(east, low + 3.2, north), v(east + 1.0, high + 5.0, south), Look::Stage);
        l.rough(west, 1.0, [low + 0.4, high], [north, south]);
        l.rough(east, -1.0, [low + 3.2, high + 5.0], [north, south]);
        // 보는 쪽은 트여 보이지만 떨어지지는 않는다. 바닥에서는 걸어서 드나든다.
        l.wall(v(west, low + 3.2, south), v(east + 1.0, high + 7.0, south + 0.3), Look::Unseen);
        l.wall(v(west, low + 3.2, north - 0.3), v(east + 1.0, high + 7.0, north), Look::Unseen);
        l.switch(SwitchKind::Touch, group, v(west - 1.7, high + 0.9, (north + south) / 2.0));
    }
    for (bottom, (group, top)) in HOISTS.into_iter().zip(ROPES.into_iter().zip([6.0, LOFT])) {
        l.mover(bottom, bottom.with_y(top), Vec2::new(2.6, 2.6), 9.0, 0.0);
        l.floor_mut().movers.last_mut().expect("방금 놓았다").group = Some(group);
    }
    // 첫 굴뚝 위의 마당, 문 위의 마당, 처마
    l.wall(v(7.2, 5.3, -15.6), v(11.5, 6.0, -8.0), Look::Stage);
    l.wall(v(11.5, 5.3, -10.5), v(12.85, 6.0, -6.0), Look::Stage);
    l.wall(v(21.5, 15.3, -23.3), v(32.6, 16.0, -16.6), Look::Stage);
    l.wall(v(28.0, 15.3, -16.6), v(32.6, 16.0, -14.4), Look::Stage);
    l.wall(v(13.0, LOFT - 0.7, -23.3), v(21.5, LOFT, -13.6), Look::Stage);
    l.wall(v(21.5, LOFT - 0.7, -16.6), v(22.6, LOFT, -13.6), Look::Stage);

    l.switch(SwitchKind::Orb(Skill::WallKick), KICK, v(22.0, 1.4, -8.0));
    for sill in SILLS {
        plate(&mut l, OUT, sill, None);
        let n = l.switches.len() - 1;
        l.floor_mut().swaps.push(Swap::Hold(n, Some(480)));
    }
    // 떨어진 사람을 되돌리는 그물. 사람 키의 위에 걸려 있어 바닥에서는 그 밑을 다닌다.
    l.net([0.5, 47.5], [-23.5, 23.5], 4.6);

    let coins = [160.0, 172.0, 184.0, 200.0, 216.0, 228.0, 240.0, 345.0, 357.0, 380.0, 396.0, 408.0].map(|a: f32| spot(WALK, a, height(a) + if GAPS.iter().any(|g| (g[0]..g[1]).contains(&a)) { 2.2 } else { 0.9 }));
    let floor = l.floor_mut();
    floor.coins = coins.into_iter().chain((0..4).map(|n| spot(18.0, 330.0 - n as f32 * 9.0, 0.9))).collect();
    floor.camps = vec![v(5.0, 0.0, 3.0), v(9.8, 6.0, -9.4), spot(WALK, 338.0, height(338.0)), v(30.4, 16.0, -18.6)];
    floor.last = Some(OUT);
    l.add_fruit(spot(18.5, 20.0, 0.8), false);
    l.add_fruit(v(18.6, LOFT + 0.8, -18.8), true);

    // 처음 깨어나는 자리는 붙박이 화면이다. 남쪽을 막은 돛천 너머가 보이지 않는다.
    l.both(v(-1.0, -2.0, -8.0), v(9.5, 4.0, 12.0), View::Fixed(Pose { lens: 62.0, ..Pose::new(v(16.0, 4.2, 5.4), v(8.0, 1.9, -1.5)) }));
    // 두 굴뚝은 옆에서 본다. 문 위의 것은 둘이 엇갈려 오르는 것을 한 화면에 담는다.
    l.zone(v(10.6, -2.0, -16.0), v(18.6, 13.0, -10.0), View::follow(Vec3::NEG_Z));
    l.both(v(19.0, 15.0, -22.0), v(34.0, 34.0, -13.0), View::Fixed(Pose { lens: 62.0, ..Pose::new(v(27.5, 21.5, 0.5), v(24.6, 21.2, -19.0)) }));
    l.zone(v(0.0, LOFT - 1.0, -22.0), v(22.6, 40.0, -12.0), View::follow(v(-0.35, 0.0, -1.0).normalize()));
    // 비계에서는 길을 따라 뒤에서 보되 방의 가운데로 조금 튼다. 앞으로 갈 길이 우물 너머로 휘어 오른다.
    let along = View::Chase { way: Way::Round { axis: AXIS, turn: -FRAC_PI_2 * 0.78 }, shot: Shot { back: 9.0, up: 4.4, ahead: 5.0, aim: 0.6, lens: 66.0, solid: true } };
    l.shot(v(-1.0, 4.7, -24.0), v(49.0, 60.0, 24.0), along);
    l.zone(v(-1.0, -3.0, -24.0), v(49.0, 4.7, 24.0), View::Chase { way: Way::Line(v(-0.25, 0.0, -1.0).normalize()), shot: Shot { back: 12.0, up: 5.4, aim: 2.4, lens: 64.0, ..BEHIND } });
    // 뒤에 남은 짝에게 놓이는 다리를 안에서 비춘다. 앞 다리는 밟은 사람의 눈앞에 놓인다.
    l.beat(NEAR, 0, View::behind(Vec3::X));
    l.beat(FAR, 80, View::Fixed(Pose { lens: 64.0, ..Pose::new(v(19.0, 17.0, -6.0), v(29.0, 9.5, 15.0)) }));
    // 들어서면 잠긴 문에서 그 위의 처마까지 훑고 내려온다.
    l.floor_mut().reveals.push((0, View::glide([v(27.0, 5.0, 8.0), v(18.0, 7.0, 7.0)], [v(24.0, 22.0, -21.0), v(12.0, 3.0, -8.0)])));
    l
}

/// 처음부터 끝까지 가는 자동 입력. 자리와 높이만 보고 정한다.
pub(crate) fn bot(w: &World, i: usize) -> Input {
    let Some(p) = &w.players[i] else { return Input::default() };
    let b = Bot::new(w, i, p);
    let (feet, solo) = (b.feet(), w.solo());
    let v = Vec3::new;
    // 굴뚝 안이면 오른다.
    for ([west, east], [low, high], [north, south]) in FLUES {
        let inside = feet.x > west - 0.6 && feet.x < east + 0.2 && feet.z > north && feet.z < south && feet.y > low - 0.3 && feet.y < high + 4.0;
        if inside && w.can(Skill::WallKick) && !(feet.y >= high && p.ground.is_some()) {
            return if feet.y > high + 0.5 { Input { jump: true, ..b.walk(v(west - 3.0, 0.0, (north + south) / 2.0)) } } else { b.climb(-1.0) };
        }
    }
    if feet.y > LOFT - 1.0 {
        let rope = v(FLUES[1].0[0] - 1.7, 0.0, -18.8);
        return b.walk(if !b.on(ROPES[1]) { rope } else if solo && !lit(w, 0) { SILLS[0] } else { SILLS[if solo { 1 } else { i }] });
    }
    if feet.y < 4.0 {
        let door = FLUES[0];
        let gate = v(door.0[1] + 2.6, 0.0, -12.7);
        return if !w.can(Skill::WallKick) {
            b.walk(v(22.0, 0.0, -8.0))
        } else if (feet.z - gate.z).abs() > 1.0 && feet.x < gate.x - 0.4 {
            // 비계의 밑에서는 두레박과 벽을 비켜 돈다.
            b.walk(v(gate.x + 0.6, 0.0, -7.0))
        } else if (feet.z - gate.z).abs() > 0.8 {
            b.walk(gate)
        } else {
            b.walk(v(door.0[0] + 1.6, 0.0, -12.7))
        };
    }
    let flat = p.pos - AXIS;
    let r = flat.with_y(0.0).length();
    let mut a = (-flat.z).atan2(flat.x).to_degrees().rem_euclid(360.0);
    // 한 바퀴를 넘은 뒤인지는 높이로 가린다.
    if a < 120.0 || a < RISE[0][0] && feet.y > 10.0 {
        a += 360.0;
    }
    if a < 146.0 {
        return b.walk(if b.on(ROPES[0]) { v(9.8, 0.0, -8.4) } else { v(FLUES[0].0[0] - 1.7, 0.0, -12.7) });
    }
    if a > 424.0 {
        let [west, east] = FLUES[1].0;
        return if feet.x > east + 2.2 || feet.z < -17.6 { b.walk(v(if feet.z < -17.6 { west + 1.6 } else { 30.2 }, 0.0, -18.8)) } else { b.walk(v(30.2, 0.0, -17.0)) };
    }
    let ahead = |r: f32| spot(r, a + 9.0, 0.0);
    let [near, far] = [BRIDGE[0] - 5.0, BRIDGE[1] + 5.0];
    if a > near - 7.0 && a < BRIDGE[0] && !raised(w, FAR) {
        let mate = w.players[1 - i].as_ref().map(|m| m.pos);
        let stands = |r: f32, at: f32| b.walk(spot(r, at, 0.0));
        // 둘이면 2P가 이쪽을 붙들고 1P가 건너간다.
        return if solo && !b.on(NEAR) || !solo && i == 1 {
            stands(ROWS[1], near)
        } else if (r - ROWS[0]).abs() > 0.5 {
            stands(ROWS[0], near)
        } else if raised(w, NEAR) && (solo || mate.is_some()) {
            b.walk(ahead(ROWS[0]))
        } else {
            stands(ROWS[0], near)
        };
    }
    if a >= BRIDGE[0] && a < far - 1.0 {
        return b.walk(ahead(if raised(w, FAR) && r > WALK { ROWS[1] } else { ROWS[0] }));
    }
    if a > near - 12.0 && a < BRIDGE[0] {
        return b.walk(ahead(ROWS[1]));
    }
    if a > far - 2.0 && a < far + 4.0 && !raised(w, FAR) {
        return b.walk(spot(ROWS[0], far, 0.0));
    }
    let gap = GAPS.iter().any(|g| *g != BRIDGE && (g[0] - 3.4..g[0] + 1.0).contains(&a));
    Input { jump: b.hop(gap), ..b.walk(ahead(WALK + b.lane * 0.7)) }
}

fn lit(w: &World, n: usize) -> bool {
    w.level.switches.iter().filter(|s| s.group == OUT).nth(n).is_some_and(|s| s.on_until >= w.tick)
}

/// 다리가 다 올라와 걸렸는지.
fn raised(w: &World, row: usize) -> bool {
    w.level.gates.iter().filter(|g| g.group == row).all(|g| g.t >= 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RADIUS;

    fn enter(players: &[usize]) -> World {
        let mut w = World::new(Level::of(Place::Roof));
        w.story = false;
        players.iter().for_each(|&i| w.join(i));
        w
    }

    /// 혼자서도(누구로든), 둘이서도 끝까지 간다. 짝은 뛰지 못해도 두레박을 타고 따라온다.
    #[test]
    fn every_party_climbs_over_the_door() {
        for players in [&[0][..], &[1], &[0, 1]] {
            let mut w = enter(players);
            while w.finished.is_none() {
                let spots: Vec<_> = w.players.iter().flatten().map(|p| p.pos).collect();
                assert!(w.time() < 60 * 150, "{players:?} {spots:?}");
                w.step([w.bot(0), w.bot(1)]);
            }
            println!("{players:?} {}초, 떨어짐 {}", w.finished.unwrap() / 60, w.falls);
            assert_eq!(w.falls, 0, "{players:?}");
        }
    }

    /// 다리가 없는 큰 틈은 달려 뛰어도 건너지 못한다. 떨어져도 몇 초 안에 비계나 바닥에 선다.
    #[test]
    fn nobody_leaps_the_bridge_and_whoever_falls_is_back_soon() {
        for r in [WALK - HALF + 0.2, WALK, WALK + HALF - 0.2] {
            for early in [0.0, 0.5, 1.2] {
                let mut w = enter(&[0]);
                w.party.learn(Skill::WallKick);
                let from = BRIDGE[0] - 32.0;
                w.players[0].as_mut().unwrap().seat(spot(r, from, height(from) + RADIUS), spot(r, from + 90.0, 0.0) - spot(r, from, 0.0));
                w.cut_cameras();
                let mut air = false;
                for _ in 0..60 * 5 {
                    let p = w.players[0].as_ref().unwrap();
                    let flat = p.pos - AXIS;
                    let a = (-flat.z).atan2(flat.x).to_degrees().rem_euclid(360.0);
                    let edge = (BRIDGE[0] - a).to_radians() * r;
                    air |= edge < 0.4 + early;
                    // 틈에 들어서면 가장 가까운 건너편으로 곧게 난다.
                    let to = if air { spot(WALK - HALF, BRIDGE[1] + 6.0, 0.0) } else { spot(r, a + 8.0, 0.0) };
                    let input = Input { jump: air, ..Bot::new(&w, 0, p).walk(to) };
                    let p = w.players[0].as_ref().unwrap();
                    assert!(!(p.ground.is_some() && a > BRIDGE[1] - 2.0 && p.pos.y > 9.0), "{r} {early}: 건너뛰었다 {}", p.pos);
                    if air && p.pos.y < 5.6 {
                        break;
                    }
                    w.step([input, Input::IDLE]);
                }
                assert!(air, "{r}");
                (0..180).for_each(|_| w.step([Input::IDLE; 2]));
                let p = w.players[0].as_ref().unwrap();
                assert!(p.active() && p.ground.is_some(), "{r} {early} {}", p.pos);
            }
        }
    }

    /// 한 사람이 먼저 오르면, 벽을 차지 않는 짝도 두레박을 타고 두 굴뚝을 모두 오른다.
    #[test]
    fn the_rope_brings_the_other_one_up() {
        for (n, bottom) in HOISTS.into_iter().enumerate() {
            let mut w = enter(&[0]);
            w.level.switches.iter_mut().filter(|s| s.group == ROPES[n]).for_each(|s| s.on_until = u32::MAX);
            (0..20).for_each(|_| w.step([Input::IDLE; 2]));
            w.players[0].as_mut().unwrap().seat(bottom + Vec3::new(0.0, 1.0, 0.0), Vec3::X);
            let mut top = f32::MIN;
            for _ in 0..60 * 9 {
                w.step([Input::IDLE; 2]);
                top = top.max(w.players[0].as_ref().unwrap().pos.y - RADIUS);
            }
            assert!(top > FLUES[n].1[1] - 0.1, "{n} {top}");
        }
    }

    /// `roof.py`가 이 목록의 상자마다 돌을 쌓는다. 배치를 바꾸면 `STONES=1`로 이 시험을 돌리고 모형을 다시 굽는다. 널과 움직이는 것은 제 모형이 있다.
    #[test]
    fn the_masonry_follows_the_layout() {
        let l = level();
        let middle = (SPANS[0][0] + SPANS[0][1]) / 2.0;
        let made = l.blocks.iter().filter(|b| b.look == Look::Stage && b.half.y > THICK * 0.6);
        let rows: Vec<_> = made.map(|b| format!("[{:.3},{:.3},{:.3}, {:.3},{:.3},{:.3}, {:.4},{:.4},{:.4},{:.4}]", b.center.x - middle, b.center.y, b.center.z, b.half.x, b.half.y, b.half.z, b.rot.x, b.rot.y, b.rot.z, b.rot.w)).collect();
        let text = format!("{{\"Cellar\": {{\"long\": {}, \"parts\": 1, \"boxes\": [\n{}]}}}}\n", SPANS[0][1] - SPANS[0][0], rows.join(",\n"));
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../game/assets/dressing/roof.json");
        if std::env::var("STONES").is_ok() {
            std::fs::write(path, &text).unwrap();
        }
        assert!(std::fs::read_to_string(path).is_ok_and(|old| old == text), "배치와 돌의 목록이 다르다. STONES=1로 다시 적고 roof.py를 돌린다");
    }

    /// 이음매에 걸리지 않게 이웃한 널의 윗면이 거의 같다. 바깥 모서리에도 틈이 없다.
    #[test]
    fn the_scaffold_has_no_lips_or_holes() {
        let w = enter(&[0]);
        for n in 0..=(430 - 141) * 4 {
            let a = 141.0 + n as f32 / 4.0;
            if GAPS.iter().any(|g| (g[0] - 0.8..g[1] + 0.8).contains(&a)) {
                continue;
            }
            for off in [-HALF + 0.2, 0.0, HALF - 0.2] {
                let at = spot(WALK + off, a, height(a) + 0.5);
                let dist = w.level.ground_below(at).map(|g| g.dist);
                assert!(dist.is_some_and(|d| (d - 0.5).abs() < 0.12), "{a} {off} {dist:?}");
            }
        }
    }

    /// 모든 이정표에서 다시 시작해도 끝까지 간다.
    #[test]
    fn every_camp_leads_on() {
        for camp in 0..Level::of(Place::Roof).floor_mut().camps.len() {
            let mut w = World::new(Level::of(Place::Roof));
            w.story = false;
            w.level.floor_mut().camp = Some(camp);
            if camp > 0 {
                w.party.learn(Skill::WallKick);
            }
            w.join(0);
            while w.finished.is_none() {
                assert!(w.time() < 60 * 120, "{camp} {:?}", w.players[0].as_ref().map(|p| p.pos));
                w.step([w.bot(0), Input::IDLE]);
            }
        }
    }
}
