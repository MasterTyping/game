//! 새 5층 "볕뉘의 첨탑". 설계는 `docs/REMAKE.md` 8장이다. 마당에 문이 놓일 때까지 `--place=Steeple`로만 연다.
//!
//! 짓다 만 남탑이다. 발치에 붙은 밥집에서 들어가, 탑 속의 기둥을 감아 오르고, 등을 걸어 둔 둥근 방을 지나, 밖의 비계로 첨탑을 감아 지붕에 이른다.
//! 각은 `belfry`와 같다: 동쪽이 0도이고 북쪽으로 잰다(도). 빌려 온 `throne`의 것은 다르므로 `south`로만 바꾼다. 높이는 방마다 0에서 시작하고, 성에서의 높이는 `RISE`를 더한 것이다.
//!
//! 여기에는 모든 방이 함께 쓰는 것만 둔다. 방의 상자, 길, 이정표, 봇, 등은 저마다의 파일에 있다.

use std::sync::LazyLock;

use glam::Vec3;

use crate::glass::{at_door, on_level};
use crate::camera::{Shot, Way, nearest};
use crate::castle::{Floor, Place};
use crate::folk::Pose;
use crate::level::Level;
use crate::rooms::Bot;
use crate::{Input, RADIUS, World};

pub use crate::glass::beside;
pub(crate) use crate::glass::{camp, curve, lane, line, rail, stop};
pub(crate) use crate::keep::{along, around, begin, end, shell, shut};

pub mod board;
pub mod duel;
pub mod hush;
pub mod stage;
pub mod stair;
pub mod tale;
pub mod wind;

pub const SPANS: [[f32; 2]; 5] = [[0.0, 98.0], [140.0, 183.0], [225.0, 268.0], [310.0, 382.0], [424.0, 488.0]];
/// 방마다의 가운데. 긴 밥상의 것은 방의 서쪽 끝이다.
pub const AXIS: [Vec3; 5] = [Vec3::ZERO, Vec3::new(161.5, 0.0, 0.0), Vec3::new(246.0, 0.0, 9.0), Vec3::new(346.0, 0.0, 0.0), Vec3::new(456.0, 0.0, -10.0)];
/// 방의 0이 성에서 얼마나 높은지. 바깥을 그릴 때만 쓴다.
pub const RISE: [f32; 5] = [60.0, 60.0, 90.0, 90.0, 104.0];
/// 방의 번호. 스위치의 묶음도 이 번호다.
pub const BOARD: usize = 0;
pub const STAIR: usize = 1;
pub const HUSH: usize = 2;
pub const WIND: usize = 3;
pub const STAGE: usize = 4;

/// 디딘 데보다 이만큼 떨어지면 받는다. 계단에서는 헐린 칸에 내려서지 않게 조금 먼저 받는다.
pub const CATCH: [f32; 4] = [2.5, 2.2, 2.5, 2.5];
/// 문이 길을 가로막은 폭의 반.
const GATE: f32 = 3.4;
/// 쉬는 짝을 기다리는 틱. 장치의 그림자가 나서는 때와 같다.
pub(crate) const PATIENCE: u32 = crate::throne::ferry::REST;
/// 걷는 사람의 등 뒤.
pub const IN: Shot = Shot { back: 7.6, up: 3.4, ahead: 5.0, aim: 1.0, lens: 62.0, solid: true };

/// `Floor::steeple`에 놓인다. 방마다 제 칸만 쓴다. 저장하지 않으므로 이정표와 켜진 스위치와 들은 말에서 되살릴 수 있어야 한다.
#[derive(Clone, Default, Debug)]
pub struct Works {
    pub board: board::Works,
    pub stair: stair::Works,
    pub hush: hush::Works,
    pub wind: wind::Works,
    pub stage: stage::Works,
    pub duel: duel::Works,
    /// 한 사람이 문 앞에 섰는데 짝이 멀리서 가만히 있은 틱.
    waited: u32,
    /// 그림자가 서 있던 데. 길의 꺾인 데에서 건너뛰지 않고 따라간다.
    shadow: Option<Vec3>,
}

/// 이정표를 저장하는 번호의 차례로 잇는다: 밥상 0 1, 계단 2 3 4, 등의 방 5 6, 바깥 나선 7. 무대의 8은 `stage::level`이 적는다. 저장되므로 늘리거나 옮기지 않는다.
fn in_order(of: [Vec<Vec3>; 4]) -> Vec<Vec3> {
    of.into_iter().flatten().collect()
}

pub fn spot(room: usize, r: f32, a: f32, y: f32) -> Vec3 {
    AXIS[room] + around(r, a, y)
}

/// `p`가 축에서 떨어진 반지름과 각(0..360).
pub fn polar(room: usize, p: Vec3) -> [f32; 2] {
    let off = p - AXIS[room];
    [off.with_y(0.0).length(), south(off.z.atan2(off.x)).rem_euclid(360.0)]
}

/// 남쪽으로 재는 라디안(`throne`의 계단)을 이 층의 각으로 바꾼다. 부호는 여기서만 바꾼다.
pub fn south(a: f32) -> f32 {
    -a.to_degrees()
}

/// 북쪽이 0이고 동쪽으로 재는 도(`throne::listen`)를 이 층의 각으로 바꾼다.
pub fn east(a: f32) -> f32 {
    90.0 - a
}

/// 짝과 나란히 가는 길의 묶음. `Way::Stairs`의 꼴이다.
pub(crate) type Lines = LazyLock<Vec<[Vec<Vec3>; 2]>>;

pub(crate) fn level() -> Level {
    let mut l = Level::rooms(Place::Steeple, &SPANS, stage::EXIT);
    for ends in [(board::out(), stair::enter()), (stair::out(), hush::enter()), (hush::out(), wind::enter()), (wind::out(), stage::enter())] {
        stop(&mut l, ends.0, GATE);
        // 무대의 문간은 그 방이 막는다.
        if ends.1.0.x < SPANS[STAGE][0] {
            shut(&mut l, ends.1, GATE);
            lane(&mut l, &[ends.1.0 + ends.1.1 * 0.1, ends.1.0 - ends.1.1 * 1.7], 2.45);
        }
        // 짝을 기다리며 앞을 누르는 사람이 문틀 속에서 빠지지 않게, 막힌 데까지 바닥을 잇는다.
        lane(&mut l, &[ends.0.0 + ends.0.1 * 0.1, ends.0.0 - ends.0.1 * 1.7], 2.45);
        l.passage([ends.0, ends.1], None, None);
    }
    board::level(&mut l);
    stair::level(&mut l);
    hush::level(&mut l);
    wind::level(&mut l);
    let floor = l.floor_mut();
    floor.camps = in_order([board::camps(), stair::camps(), hush::camps(), wind::camps()]).into_iter().map(camp).collect();
    floor.camp = Some(0);
    // 무대의 이정표가 층의 마지막 것이라야 한다.
    stage::level(&mut l);
    l
}

/// 함께 깨어난 둘은 저마다 제 상에 선다. 혼자여도 제 상이다.
pub(crate) fn part(w: &mut World) {
    let at = board::camps()[1];
    for i in 0..2 {
        if let Some(p) = w.players[i].as_mut().filter(|p| p.pos.distance(at) < 3.0) {
            let (at, dir) = board::rest(i);
            p.seat(at + Vec3::Y * RADIUS, dir);
            w.cameras[i] = crate::Camera::new(at, dir);
            w.prev_cameras[i] = w.cameras[i];
        }
    }
}

/// 이정표마다 등이 선 자리. 길을 막지 않게 옆에 세운다.
pub fn shrine(n: usize, at: Vec3) -> Vec3 {
    in_order([board::lanterns(), stair::lanterns(), hush::lanterns(), wind::lanterns()]).get(n).copied().unwrap_or(at)
}

/// 떨어진 사람을 받고, 사람들이 있는 방의 장치를 움직인다.
pub(crate) fn step(w: &mut World) {
    let solo = w.solo();
    w.level.floor_mut().fort.shade = None;
    // 무대에서는 단마다 맨 그물이 받는다.
    for p in w.players.iter_mut().flatten().filter(|p| p.active() && p.ground.is_none() && p.hook.is_none() && p.pos.x < SPANS[STAGE][0] - 21.0) {
        let room = SPANS.iter().position(|s| p.pos.x < s[1] + 21.0).unwrap_or(0);
        if p.pos.y - RADIUS < p.stood - CATCH[room] {
            p.catch(solo);
        }
    }
    match w.room() {
        Some(BOARD) => board::step(w),
        Some(STAIR) => stair::step(w),
        Some(HUSH) => hush::step(w),
        Some(WIND) => wind::step(w),
        Some(STAGE) => stage::step(w),
        _ => {}
    }
    tale::step(w);
}

/// 앞만 누르는 사람. 여기서는 뛸 데가 없다.
#[cfg(test)]
pub(crate) fn forward() -> Input {
    Input { stick: glam::Vec2::Y, ..Input::default() }
}

/// 방마다의 길. 1P가 첫 것을, 2P가 다음 것을 간다. 혼자여도 제 길이다. 무대에는 없다.
pub fn roads(room: usize) -> &'static [[Vec<Vec3>; 2]] {
    match room {
        BOARD => &board::LINES,
        STAIR => &stair::LINES,
        HUSH => &hush::LINES,
        WIND => &wind::LINES,
        _ => &[],
    }
}

fn room_of(p: Vec3) -> usize {
    SPANS.iter().position(|s| p.x < s[1] + 21.0).unwrap_or(STAGE)
}

/// `p`에서 가장 가까운 길까지의 거리.
#[cfg(test)]
pub(crate) fn off(p: Vec3) -> f32 {
    roads(room_of(p)).iter().map(|line| nearest(&line[0], p).1.distance(p)).fold(f32::MAX, f32::min)
}

/// `i`가 가는 길. 짝의 길로 건너간 사람에게는 그 길이다.
fn own(room: usize, i: usize, p: Vec3) -> Option<&'static [Vec3]> {
    let lines = roads(room);
    let near = |n: usize| on_level(&lines[n][0], p).0;
    let own = i % lines.len().max(1);
    let n = (0..lines.len()).find(|&n| near(own) > 5.0 && near(n) + 1.5 < near(own)).unwrap_or(own);
    lines.get(n).map(|l| &l[0][..])
}

/// 스틱의 앞. 두 사람이 한 화면을 보아도 저마다 제 길이 가는 쪽이다.
pub(crate) fn heading(w: &World, i: usize) -> Option<Vec3> {
    let p = w.players[i].as_ref()?;
    let feet = p.pos - Vec3::Y * RADIUS;
    Some(onward(own(room_of(p.pos), i, feet)?, feet, p.facing))
}

/// 길을 따라가는 쪽. 길에서 멀리 벗어났으면 먼저 길로 돌아간다. 층계의 옆구리에 대고 밀지 않는다.
fn onward(road: &'static [Vec3], feet: Vec3, now: Vec3) -> Vec3 {
    let (far, at) = on_level(road, feet);
    let dir = Way::Road(road).dir(feet, now);
    let off = (at - feet).with_y(0.0);
    let back = match room_of(feet) {
        STAIR => stair::back(road, feet),
        HUSH => hush::back(road, feet),
        _ => None,
    };
    if let Some(back) = back {
        return back;
    }
    // 길 위에서 뛰어오른 것은 벗어난 것이 아니다.
    let astray = if off.length() > 1.2 { ((far - 1.2) / 1.8).clamp(0.0, 1.0) } else { 0.0 };
    (off * astray + dir * 4.0 * (1.0 - astray)).try_normalize().unwrap_or(dir)
}

/// `p`에서 깨어난 사람이 볼 쪽.
pub(crate) fn ahead(_floor: &Floor, p: Vec3) -> Vec3 {
    let near = |line: &&[Vec<Vec3>; 2]| nearest(&line[0], p).1.distance(p);
    let line = roads(room_of(p)).iter().min_by(|a, b| near(a).total_cmp(&near(b)));
    line.map_or(Vec3::Z, |line| Way::Road(&line[0]).dir(p, Vec3::X))
}

/// 처음부터 끝까지 가는 자동 입력. 방의 봇이 할 일이 없으면 제 길을 따라가고, 무대에서는 싸운다.
pub(crate) fn bot(w: &World, i: usize) -> Input {
    let (Some(p), Some(floor)) = (&w.players[i], &w.level.floor) else { return Input::default() };
    let b = Bot::new(w, i, p);
    let room = floor.room(p.pos);
    let special = match room {
        BOARD => board::bot(&b),
        HUSH => hush::bot(&b),
        STAGE => Some(stage::bot(&b)),
        _ => None,
    };
    if let Some(input) = special {
        return input;
    }
    // 문 앞에서는 짝을 기다리며 서 있는다.
    if floor.passages.get(room).is_some_and(|d| (d.ends[0].0 - b.feet()).dot(d.ends[0].1) > -0.9 && d.ends[0].0.distance(b.feet()) < 3.0) {
        return Input::default();
    }
    let Some(road) = own(room, i, b.feet()) else { return Input::default() };
    let dir = onward(road, b.feet(), p.facing);
    // 한 길을 함께 갈 때는 옆으로 비켜서 간다.
    let off = if roads(room).len() == 1 { b.lane * 0.7 - (b.feet() - nearest(road, b.feet()).1).dot(dir.cross(Vec3::Y)) } else { 0.0 };
    b.walk(p.pos + (dir + dir.cross(Vec3::Y) * (off * 0.3).clamp(-0.3, 0.3)) * 8.0)
}

/// 켜진 등의 발. 방의 그림과 불빛이 함께 쓴다.
pub fn lamps(room: usize) -> &'static [Vec3] {
    static ALL: LazyLock<[Vec<Vec3>; 5]> = LazyLock::new(|| [board::lamps(), stair::lamps(), hush::lamps(), wind::lamps(), stage::lamps()]);
    ALL.get(room).map_or(&[], |all| all)
}

/// 가는 데를 가리키는 호박빛 작업등: 문마다의 문지방과 문이 향한 쪽.
pub fn amber(room: usize) -> Option<(Vec3, Vec3)> {
    [board::out, stair::out, hush::out, wind::out].get(room).map(|door| door())
}

/// 층의 목표인 볕뉘의 등이 방마다 매달린 데. 지나온 방에서는 `UP`만큼 감겨 올라간다. 바깥 나선에서는 줄을 타고 앞서가고(`wind::Works`), 무대에서는 볕뉘가 들고 있다.
pub fn goal(level: &Level, room: usize) -> Option<Vec3> {
    [board::LAMP, stair::lamp(level), hush::LAMP].get(room).copied()
}

/// 혼자일 때 옅게 비치는 짝. 길의 `s`에서 `next`를 보고 걷는다.
fn shade(w: &mut World, feet: Vec3, facing: Vec3) {
    let was = &mut w.level.floor_mut().steeple.shadow;
    // 방을 옮겼으면 그 자리에서 나타난다.
    let feet = was.filter(|at| at.distance(feet) < 8.0).map_or(feet, |at| at + (feet - at).clamp_length_max(0.35));
    *was = Some(feet);
    crate::keep::shade(w, feet, facing.with_y(0.0).normalize_or(Vec3::X), Pose::Walk);
}

/// 나가는 문. 방의 길을 모두 걸었고 둘이 문 앞에 모였으면 다음 방으로 간다. 짝이 가만히 있으면 잠깐 기다렸다 함께 데려간다.
fn cross(w: &mut World, room: usize) {
    if !w.level.group_on(room, w.tick) {
        return;
    }
    let end = w.level.floor_mut().passages[room].ends[0];
    let here = |p: &crate::Player| at_door(end, p);
    let (any, held) = (w.players.iter().flatten().any(here), w.players.iter().flatten().all(|p| here(p) || p.active() && p.ground.is_some() && p.speed() < 0.5));
    let waited = &mut w.level.floor_mut().steeple.waited;
    *waited = if any && held { *waited + 1 } else { 0 };
    if *waited > PATIENCE {
        *waited = 0;
        w.go(crate::shop::Way::Passage(room, 1), Vec3::INFINITY, -end.1);
    } else {
        crate::glass::cross(w, room);
    }
}

/// 장치가 없는 데에서 그림자는 짝의 길을 사람과 같은 만큼 가서, 한 걸음 앞의 곁에 선다. 화면과 사람 사이에 들지 않는다.
fn beside_me(w: &mut World, room: usize) {
    let Some(i) = w.players.iter().position(|p| p.as_ref().is_some_and(|p| p.active() && p.ground.is_some())) else { return };
    let (Some(p), lines) = (&w.players[i], roads(room)) else { return };
    let [mine, other] = [i, 1 - i].map(|i| &lines[i % lines.len()][0]);
    let long = |road: &[Vec3]| road.windows(2).map(|p| p[0].distance(p[1])).sum::<f32>();
    let (n, near) = nearest(mine, p.pos - Vec3::Y * RADIUS);
    let gone = (long(&mine[..=n]) + mine[n].distance(near)) / long(mine);
    // 들어선 데에서는 나란히 선다. 거기서 하는 말을 비추는 화면이 둘을 함께 담는다.
    let off = ((gone * long(mine) - 4.0) / 4.0).clamp(0.0, 1.0);
    let (at, dir) = walk(other, gone * long(other) + 1.6 * off);
    let at = at + dir.with_y(0.0).normalize_or_zero().cross(Vec3::Y) * [-1.0, 1.0][1 - i] * (1.5 - 0.7 * off);
    // 층계에서는 디딤판에 발을 댄다.
    let feet = w.level.ground_below(at + Vec3::Y * 0.9).filter(|g| g.dist < 1.8).map_or(at, |g| at + Vec3::Y * (0.9 - g.dist));
    shade(w, feet, dir);
}

/// 길을 `s`만큼 간 자리와 가는 쪽.
fn walk(road: &[Vec3], mut s: f32) -> (Vec3, Vec3) {
    for p in road.windows(2) {
        let leg = p[0].distance(p[1]);
        if s <= leg && leg > 0.0 {
            return (p[0].lerp(p[1], s / leg), p[1] - p[0]);
        }
        s -= leg;
    }
    (road[road.len() - 1], road[road.len() - 1] - road[road.len() - 2])
}

#[cfg(test)]
pub(crate) mod tests;
