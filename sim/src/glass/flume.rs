//! 방 2 "빗물 물길"(h 11 → 0). 한 사람은 짐배를 타고 물 위로, 한 사람은 난간길로 나란히 내려간다.
// shortcut: 물막이와 널다리와 막힌 물집이 없어 배가 멎지 않고 끝까지 가고, 난간길이 끝까지 이어져 있다, 장치를 지을 때 `step`의 셈과 `RAIL`의 마지막 토막을 나눈다

use std::sync::LazyLock;

use glam::{Quat, Vec3};

use super::{AXIS, FLUME, beside, cross, lane, line, rail, stairs, stop};
use crate::camera::Shot;
use crate::level::{Block, Level, Look};
use crate::rooms::Bot;
use crate::{DT, Input, Player, RADIUS, World};

pub const ROOM: usize = FLUME;

/// 이 방의 장치가 기억하는 것.
#[derive(Clone, Default, Debug)]
pub struct Works {
    /// 배를 이루는 상자. 첫째가 바닥이고 나머지는 난간이다.
    pub hull: [usize; 5],
    /// 배의 가운데가 물길을 따라 온 거리와 빠르기, 누가 탄 뒤로 흐른 틱.
    pub gone: f32,
    pub speed: f32,
    pub laden: u32,
}

/// 첫 웅덩이의 바닥과 그 반지름, 거기로 떨어지기 시작하는 높이.
pub const POOL: f32 = 10.7;
pub const BASIN: f32 = 3.6;
const DROP: f32 = 17.0;
/// 물길의 반폭, 둑의 두께와 높이.
pub const HALF: f32 = 2.4;
pub const BANK: [f32; 2] = [0.5, 0.35];
/// 난간길의 자리(물의 가운데에서 왼손으로)와 물에서 잰 높이와 반폭.
pub const WALK: [f32; 3] = [4.3, 0.6, 1.3];
/// 배의 반쪽 길이와 폭, 물에서 잰 바닥의 높이, 난간의 높이.
pub const BARGE: [f32; 4] = [1.5, 1.2, 0.35, 0.9];
/// 타고 나서 떠나기까지의 틱, 물길과 쏟아지는 물에서의 빠르기.
pub const WAIT: u32 = 30;
pub const PACE: [f32; 2] = [7.0, 10.0];
/// 배가 처음 매인 자리.
pub const BERTH: f32 = BASIN + 1.7;

/// `turns`(반지름, 도)대로 굽어 가는 선. `high`의 앞에서 뒤까지 고르게 내려간다.
fn snake(from: Vec3, heading: f32, turns: &[f32], r: f32, high: [f32; 2]) -> (Vec<Vec3>, f32) {
    const PARTS: usize = 40;
    let (mut h, mut road) = (heading.to_radians(), vec![from.with_y(high[0])]);
    let count = turns.len() * PARTS;
    for turn in turns {
        let by = turn.to_radians() / PARTS as f32;
        for _ in 0..PARTS {
            let last = road[road.len() - 1];
            let y = high[0] + (high[1] - high[0]) * road.len() as f32 / count as f32;
            road.push((last + Vec3::new((h + by / 2.0).cos(), 0.0, (h + by / 2.0).sin()) * r * by.abs()).with_y(y));
            h += by;
        }
    }
    (road, h.to_degrees())
}

/// 물길의 가운데 선(물낯)과, 거기서 이어 쏟아지는 물.
pub static CHANNEL: LazyLock<Vec<Vec3>> = LazyLock::new(|| snake(AXIS[FLUME], 70.0, &[-140.0, 140.0, -140.0], 11.0, [11.0, 4.0]).0);
pub static SPILL: LazyLock<Vec<Vec3>> = LazyLock::new(|| snake(*CHANNEL.last().expect("물길에는 점이 있다"), -70.0, &[100.0], 10.0, [4.0, 0.0]).0);
/// 물 위의 길 전부와 점마다 온 거리.
static COURSE: LazyLock<(Vec<Vec3>, Vec<f32>)> = LazyLock::new(|| {
    let road = [&CHANNEL[..], &SPILL[1..]].concat();
    let mut far = vec![0.0];
    road.windows(2).for_each(|p| far.push(far[far.len() - 1] + p[0].distance(p[1])));
    (road, far)
});
/// 난간길. 첫 웅덩이의 가운데에서 비탈로 올라선다.
pub static RAIL: LazyLock<Vec<Vec3>> = LazyLock::new(|| {
    let side: Vec<Vec3> = beside(&COURSE.0, WALK[0]).into_iter().map(|p| p + Vec3::Y * WALK[1]).collect();
    let from = COURSE.1.partition_point(|s| *s < 5.0);
    let mut road = vec![AXIS[FLUME] + Vec3::Y * POOL];
    // 마지막에는 물과 같은 높이로 내려선다.
    road.extend(side[from..].iter().step_by(4).map(|p| p.with_y(p.y - WALK[1] * (1.0 - p.y / 2.0).clamp(0.0, 1.0))));
    let (door, inward) = out();
    road.push(door + inward * 3.4);
    road
});
pub static LINES: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| {
    let mut road = RAIL.clone();
    let (door, inward) = out();
    road.extend([door, door - inward]);
    vec![line(road)]
});
pub static ROAD: LazyLock<&'static [Vec3]> = LazyLock::new(|| &LINES[0][0]);

const SHOT: Shot = Shot { back: 8.0, up: 4.2, ahead: 5.0, aim: 0.6, lens: 62.0, solid: true };

/// 물길을 따라 `far`만큼 온 물낯과 거기서 흐르는 쪽.
pub fn along(far: f32) -> (Vec3, Vec3) {
    let (road, dist) = &*COURSE;
    let n = dist.partition_point(|s| *s < far).clamp(1, road.len() - 1);
    let part = ((far - dist[n - 1]) / (dist[n] - dist[n - 1])).clamp(0.0, 1.0);
    // 토막마다 꺾이지 않게 두 토막의 쪽을 잇는다.
    let way = |k: usize| (road[(k + 1).min(road.len() - 1)] - road[k.saturating_sub(1)]).with_y(0.0).normalize();
    (road[n - 1].lerp(road[n], part), way(n - 1).lerp(way(n), part).normalize())
}

/// 물길과 쏟아지는 물의 길이.
pub fn long() -> [f32; 2] {
    let far = &COURSE.1;
    [far[CHANNEL.len() - 1], far[far.len() - 1]]
}

/// 배가 멎는 자리.
pub fn quay() -> f32 {
    long()[1] - BARGE[0]
}

/// 배의 가운데(물낯)와 뱃머리가 보는 쪽으로 돌린 각.
pub fn afloat(far: f32) -> (Vec3, Quat) {
    let (at, way) = along(far);
    (at, Quat::from_rotation_y(f32::atan2(-way.z, way.x)))
}

/// 배의 가운데에서 잰 상자들의 자리와 반쪽 크기. 바닥과, 앞뒤와 양옆의 난간이다.
fn hull() -> [(Vec3, Vec3); 5] {
    let [long, wide, top, high] = BARGE;
    let v = Vec3::new;
    let up = top + high / 2.0;
    [
        (v(0.0, top - 0.2, 0.0), v(long, 0.2, wide)),
        (v(long - 0.06, up, 0.0), v(0.06, high / 2.0, wide)),
        (v(0.06 - long, up, 0.0), v(0.06, high / 2.0, wide)),
        (v(0.0, up, wide - 0.06), v(long, high / 2.0, 0.06)),
        (v(0.0, up, 0.06 - wide), v(long, high / 2.0, 0.06)),
    ]
}

pub(super) fn enter() -> (Vec3, Vec3) {
    let (_, way) = along(0.0);
    (AXIS[FLUME] + Vec3::Y * DROP - way * 1.4, way)
}

pub(super) fn out() -> (Vec3, Vec3) {
    let (at, way) = along(long()[1]);
    (at + way * 6.4, -way)
}

pub(crate) fn camps() -> Vec<Vec3> {
    // 난간길에서 첫 웅덩이와 셋째 웅덩이의 곁. 다시 서는 사람의 등 뒤가 물집의 벽에서 떨어져 있다.
    [6.0, 54.0].map(shore_at).into()
}

pub(crate) fn lanterns() -> Vec<Vec3> {
    [4.6, 52.2].map(|far| shore_at(far) + (shore_at(far) - along(far).0).with_y(0.0).normalize() * 0.95).into()
}

pub(crate) fn lamps() -> Vec<Vec3> {
    // 웅덩이 네 군데와 물막이 셋의 자리, 끝.
    let quay = out().0 + out().1.cross(Vec3::Y) * 2.6;
    [14.0, 27.0, 40.0, 67.0, 80.0].map(|far| shore_at(far) + (shore_at(far) - along(far).0).with_y(0.0).normalize() * 0.95).into_iter().chain([quay]).collect()
}

/// 물길을 `far`만큼 온 데의 난간길 가운데.
pub fn shore_at(far: f32) -> Vec3 {
    let (at, way) = along(far);
    at - way.cross(Vec3::Y) * WALK[0] + Vec3::Y * (WALK[1] - WALK[1] * (1.0 - at.y / 2.0).clamp(0.0, 1.0))
}

/// `p`에서 가장 가까운 물 위의 거리.
fn beside_water(p: Vec3) -> f32 {
    let (road, dist) = &*COURSE;
    let near = |n: &usize| (road[*n] - p).with_y((road[*n].y - p.y) * 3.0).length_squared();
    dist[(0..road.len()).min_by(|a, b| near(a).total_cmp(&near(b))).unwrap_or(0)]
}

pub(crate) fn level(l: &mut Level) {
    let axis = AXIS[FLUME];
    let y = |p: &Vec3, by: f32| *p + Vec3::Y * by;
    l.disc(axis + Vec3::Y * POOL, BASIN, 0.0, 1.0);
    lane(l, &RAIL, WALK[2]);
    let road: Vec<Vec3> = COURSE.0.iter().step_by(4).copied().collect();
    let from = 2;
    for side in [1.0, -1.0] {
        let bank: Vec<Vec3> = beside(&road, side * (HALF + BANK[0] / 2.0)).iter().skip(from).map(|p| y(p, BANK[1])).collect();
        lane(l, &bank, BANK[0] / 2.0);
    }
    // 난간길의 바깥쪽 난간.
    let edge: Vec<Vec3> = beside(&RAIL[1..], WALK[2]).to_vec();
    rail(l, &edge, 0.95);
    let (door, inward) = out();
    l.disc(door + inward * 2.4, 4.6, 0.0, 1.0);
    stop(l, out(), 4.0);
    let (at, rot) = afloat(BERTH);
    let first = l.blocks.len();
    for (n, (off, half)) in hull().into_iter().enumerate() {
        l.blocks.push(Block { center: at + rot * off, half, rot, look: if n == 0 { Look::Stage } else { Look::Barrier } });
    }
    l.floor_mut().glass.flume = Works { hull: std::array::from_fn(|n| first + n), gone: BERTH, ..Works::default() };
    stairs(l, FLUME, &LINES, SHOT);
}

/// 물집에 떨어지는 동안에는 물낯에서 떨어진 높이를 잰다.
pub(super) fn pour(p: &mut Player) {
    if (p.pos - AXIS[FLUME]).with_y(0.0).length() < BASIN + 1.0 && p.pos.y > POOL {
        p.stood = p.stood.min(POOL);
    }
}

pub(crate) fn step(w: &mut World) {
    sail(w);
    // 물에 빠진 사람은 지나온 자리 곁의 난간으로 돌아온다. 첫 웅덩이는 얕아 걸어 다닌다.
    let solo = w.solo();
    for p in w.players.iter_mut().flatten().filter(|p| p.active()) {
        if (p.pos - AXIS[FLUME]).with_y(0.0).length() < BASIN + 0.6 {
            continue;
        }
        let far = beside_water(p.pos);
        let (at, _) = along(far);
        if (p.pos - at).with_y(0.0).length() < HALF && p.pos.y - RADIUS < at.y - 0.3 && p.pos.y > at.y - 3.0 && p.ground.is_none() {
            p.safe = shore_at((far - 2.0).max(5.0)) + Vec3::Y * RADIUS;
            p.catch(solo);
        }
    }
    cross(w, FLUME);
}

/// 누가 타면 잠깐 뒤에 떠나고, 비면 멎는다. 상자의 자리를 틱마다 옮기고 난간 안의 사람을 함께 옮긴다. 뛰어오른 사람도 물살에 실려 배와 함께 간다.
fn sail(w: &mut World) {
    let works = w.level.floor_mut().glass.flume.clone();
    let aboard = |p: &Player, (at, rot): (Vec3, Quat)| { let off = rot.inverse() * (p.pos - at); p.active() && off.x.abs() < BARGE[0] && off.z.abs() < BARGE[1] && (BARGE[2]..BARGE[2] + 6.6).contains(&off.y) };
    let now = afloat(works.gone);
    let laden = w.players.iter().flatten().any(|p| aboard(p, now));
    let count = if laden { works.laden + 1 } else { 0 };
    let most = PACE[usize::from(works.gone > long()[0])];
    let left = quay() - works.gone;
    let speed = if count < WAIT { 0.0 } else { (works.speed + 0.12).min(most).min(left / DT) };
    let gone = works.gone + speed * DT;
    let next = afloat(gone);
    if speed > 0.0 {
        let turn = next.1 * now.1.inverse();
        for p in w.players.iter_mut().flatten().filter(|p| aboard(p, now)) {
            let to = next.0 + turn * (p.pos - now.0);
            p.borne += to - p.pos;
            p.pos = to;
            // 배가 떠난 뒤에는 그 자리에 물뿐이다.
            p.safe = shore_at(gone) + Vec3::Y * RADIUS;
        }
        for (n, (off, _)) in works.hull.into_iter().zip(hull()) {
            (w.level.blocks[n].center, w.level.blocks[n].rot) = (next.0 + next.1 * off, next.1);
        }
    }
    let works = &mut w.level.floor_mut().glass.flume;
    (works.gone, works.speed, works.laden) = (gone, speed, count);
}

/// 둘이면 1P가 배를 타고 2P는 난간길로 간다.
pub(crate) fn bot(w: &World, i: usize) -> Option<Input> {
    let p = w.players[i].as_ref()?;
    let works = &w.level.floor.as_ref()?.glass.flume;
    if w.solo() || i > 0 {
        return None;
    }
    let b = Bot::new(w, i, p);
    let (at, rot) = afloat(works.gone);
    let off = rot.inverse() * (p.pos - at);
    let near = off.with_y(0.0).length();
    let on = off.x.abs() < BARGE[0] && off.z.abs() < BARGE[1];
    if works.gone > quay() - 0.1 {
        // 다 왔으면 뱃머리의 난간을 넘어 내린다.
        return on.then(|| Input { jump: b.hop(true), ..b.walk(out().0) });
    }
    if on {
        return Some(b.walk(at + Vec3::Y));
    }
    // 배가 제 곁에 매여 있을 때만 탄다.
    (works.gone < BERTH + 0.1 && near < 7.0).then(|| Input { jump: b.hop(near < 3.4), ..b.walk(at) })
}

/// 앞만 누르는 사람이 여기서 장치를 기다리는지. 난간길은 끝까지 이어져 있다.
#[cfg(test)]
pub(crate) fn waits(_: &World, _: usize) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::glass::tests::wake;
    use glam::Vec2;

    fn off(w: &World, i: usize) -> Vec3 {
        let (at, rot) = afloat(w.level.floor.as_ref().unwrap().glass.flume.gone);
        rot.inverse() * (w.players[i].as_ref().unwrap().pos - at)
    }

    fn board(who: &[usize]) -> World {
        let mut w = wake(who, 3, 0.0);
        let (at, rot) = afloat(BERTH);
        for (k, &i) in who.iter().enumerate() {
            w.players[i].as_mut().unwrap().seat(at + rot * Vec3::new(0.6 - 1.2 * k as f32, BARGE[2] + RADIUS, 0.0), Vec3::X);
        }
        w
    }

    /// 초속 7로 굽은 물길 80을 가고 쏟아지는 물까지 타는 동안, 가만히 서 있든 걷고 구르든 제자리에서 뛰든 두 사람이 난간 안에 있다.
    #[test]
    fn the_barge_spills_nobody() {
        println!("물길 {:?}, 난간길 {:.1}", long(), RAIL.windows(2).map(|p| p[0].distance(p[1])).sum::<f32>());
        for who in [&[0][..], &[1], &[0, 1]] {
            for mash in 0..3 {
                let mut w = board(who);
                let mut seed = 77u32;
                let mut now = [Input::IDLE; 2];
                let (mut most, mut top, mut ticks) = (0f32, 0f32, 0);
                while w.level.floor.as_ref().unwrap().glass.flume.gone < quay() - 0.05 {
                    if mash > 0 && ticks % 12 == 0 {
                        now = [0, 1].map(|_| { seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); let n = seed >> 16; Input { stick: if mash == 1 { Vec2::from_angle(n as f32) } else { Vec2::ZERO }, roll: mash == 1 && n & 3 == 0, jump: mash == 2 && n & 1 == 0, ..Input::IDLE } });
                    }
                    let before = w.level.floor.as_ref().unwrap().glass.flume.gone;
                    w.step(now);
                    ticks += 1;
                    let gone = w.level.floor.as_ref().unwrap().glass.flume.gone;
                    if gone < long()[0] {
                        top = top.max((gone - before) / DT);
                    }
                    for &i in who {
                        let off = off(&w, i);
                        most = most.max((off.x.abs() - BARGE[0]).max(off.z.abs() - BARGE[1]));
                        assert!(off.x.abs() < BARGE[0] && off.z.abs() < BARGE[1] && off.y > BARGE[2] + RADIUS - 0.1, "{who:?} {mash} {gone:.1} {off}");
                    }
                    assert!(ticks < 60 * 30, "{who:?} {mash}");
                }
                println!("{who:?} 마구 {mash}: {ticks}틱, 빠르기 {top:.2}, 난간까지 {most:.2}");
                assert!(top > PACE[0] - 0.05 && w.falls == 0);
            }
        }
    }

    #[test]
    fn an_empty_barge_stays() {
        let mut w = wake(&[0], 3, 0.0);
        (0..200).for_each(|_| w.step([Input::IDLE; 2]));
        assert_eq!(w.level.floor.as_ref().unwrap().glass.flume.gone, BERTH);
    }

    /// 물에 빠지면 곁의 난간으로 돌아온다.
    #[test]
    fn the_water_gives_back() {
        for far in [12.0, 40.0, 75.0, 90.0] {
            let mut w = wake(&[0], 3, 0.0);
            w.players[0].as_mut().unwrap().seat(along(far).0 + Vec3::Y * 1.0, Vec3::X);
            (0..240).for_each(|_| w.step([Input::IDLE; 2]));
            let p = w.players[0].as_ref().unwrap();
            assert!(p.active() && p.ground.is_some() && p.pos.distance(shore_at(far)) < 4.0, "{far} {}", p.pos);
        }
    }
}
