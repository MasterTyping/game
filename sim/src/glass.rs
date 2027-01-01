//! 새 3층 "반짝의 유리홀". 설계는 `docs/REMAKE.md` 7장이다. 2층을 이기면 우물 마당에서, 아니면 `--place=Glass`로 연다.
//!
//! 등 밝힌 긴 홀의 서쪽 머리에 빛우물이, 그 밑에 물집과 물길이, 북쪽에 물탑이, 동쪽 머리에 장미창이 있다. 높은 회랑에서 홀을 보고 밑으로 떨어졌다가, 한 바퀴를 돌아 같은 회랑으로 돌아와 홀에 든다.
//! 싸움의 무대는 옛 온실의 것을 제자리에 그대로 쓴다. 그래서 앞의 다섯 방은 모두 x가 0보다 작거나 무대의 서쪽이고, y는 건물의 진짜 높이다. 무대만 y 0이 건물의 높이 16이다.
//! 각은 `belfry`와 같다: 축에서 동쪽이 0도이고 북쪽으로 잰다(도). `well`과는 반대이고, `light::way`는 남쪽이 0이라 거울의 각은 `Lamp::toward`로만 구한다.
//!
//! 여기에는 모든 방이 함께 쓰는 것만 둔다. 방의 상자, 길, 이정표, 봇, 등은 저마다의 파일에 있다. 연장은 `belfry`에서 베꼈다: 그쪽은 축이 박혀 있다.

use std::sync::LazyLock;

use glam::{Quat, Vec3};

use crate::camera::{Shot, View, Way, nearest};
use crate::castle::{Floor, Place};
use crate::crystal::light::{self, Lamp};
use crate::level::{Block, Gate, Level, Look, SwitchKind};
use crate::rooms::Bot;
use crate::roof::{THICK, board};
use crate::rpg::Element;
use crate::{Input, RADIUS, World};

pub mod cascade;
pub mod flume;
pub mod gallery;
pub mod puzzle;
pub mod rose;
pub mod tale;

pub const SPANS: [[f32; 2]; 6] = [[-386.0, -320.0], [-278.0, -238.0], [-196.0, -102.0], [-60.0, 4.0], [46.0, 108.0], [150.0, 224.0]];
/// 방마다의 축. 물길은 첫 웅덩이, 장미창은 둘째 기둥, 무대는 홀의 가운데다.
pub const AXIS: [Vec3; 6] = [Vec3::new(-346.0, 0.0, 0.0), Vec3::new(-258.0, 0.0, 0.0), Vec3::new(-190.0, 0.0, 0.0), Vec3::new(-28.0, 0.0, 0.0), Vec3::new(74.0, 0.0, -6.0), Vec3::new(187.0, 0.0, 0.0)];
/// 방의 번호.
pub const GALLERY: usize = 0;
pub const PUZZLE: usize = 1;
pub const FLUME: usize = 2;
pub const CASCADE: usize = 3;
pub const ROSE: usize = 4;
pub const STAGE: usize = 5;

/// 디딘 데보다 이만큼 떨어지면 받는다.
pub const CATCH: f32 = 2.5;
/// 걷는 사람의 등 뒤.
pub const IN: Shot = Shot { back: 6.5, up: 3.4, ahead: 5.0, aim: 1.0, lens: 62.0, solid: true };

/// `Floor::glass`에 놓인다. 방마다 제 칸만 쓴다. 저장하지 않으므로 이정표와 켜진 스위치에서 되살릴 수 있어야 한다. 거울과 빛은 `Floor::crystal`의 `lamps`에 있다.
#[derive(Clone, Default, Debug)]
pub struct Works {
    pub gallery: gallery::Works,
    pub puzzle: puzzle::Works,
    pub flume: flume::Works,
    pub cascade: cascade::Works,
    pub rose: rose::Works,
}

/// 돌아온 북문 안의 이정표. 번호는 저장되므로 늘리거나 옮기지 않는다: 회랑 0 1, 조각 2, 물길 3 4, 폭포 5 6, 장미창 7 8 9, 회랑의 북문 10, 무대 11.
pub const RETURN: usize = 10;
/// 이정표와 그 등을 저장하는 번호의 차례로 잇는다. 회랑의 마지막 것은 돌아온 북문의 것이다.
fn in_order(of: [Vec<Vec3>; 5]) -> Vec<Vec3> {
    let [mut gallery, puzzle, flume, cascade, rose] = of;
    let back = gallery.pop();
    [gallery, puzzle, flume, cascade, rose].into_iter().flatten().chain(back).collect()
}

pub fn spot(room: usize, r: f32, a: f32, y: f32) -> Vec3 {
    let (sin, cos) = a.to_radians().sin_cos();
    AXIS[room] + Vec3::new(r * cos, y, -r * sin)
}

/// 상자의 x가 바깥을, z가 각이 작아지는 쪽을 보게 돌린다.
pub fn turn(a: f32) -> Quat {
    Quat::from_rotation_y(a.to_radians())
}

/// `p`가 축에서 떨어진 반지름과 각(0..360).
pub fn polar(room: usize, p: Vec3) -> [f32; 2] {
    let off = p - AXIS[room];
    [off.with_y(0.0).length(), (-off.z).atan2(off.x).to_degrees().rem_euclid(360.0)]
}

/// `from`에서 `to`까지 둘레를 도는 길의 점. 높이는 고르게 오른다.
pub(crate) fn arc(room: usize, r: f32, [from, to]: [f32; 2], [low, high]: [f32; 2]) -> Vec<Vec3> {
    let count = ((to - from).abs() / 4.0).ceil().max(1.0) as usize;
    (0..=count).map(|k| { let t = k as f32 / count as f32; spot(room, r, from + (to - from) * t, low + (high - low) * t) }).collect()
}

/// 점들을 매끄럽게 잇는 선(Catmull-Rom). 점마다 `count`토막으로 나눈다.
pub(crate) fn curve(points: &[Vec3], count: usize) -> Vec<Vec3> {
    let last = points.len() - 1;
    let at = |n: isize| if n < 0 { points[0] * 2.0 - points[1] } else if n as usize > last { points[last] * 2.0 - points[last - 1] } else { points[n as usize] };
    let part = |n: usize, t: f32| {
        let [a, b, c, d] = [-1, 0, 1, 2].map(|k| at(n as isize + k));
        (b * 2.0 + (c - a) * t + (a * 2.0 - b * 5.0 + c * 4.0 - d) * t * t + (b * 3.0 - a - c * 3.0 + d) * t * t * t) / 2.0
    };
    (0..last).flat_map(|n| (0..count).map(move |k| (n, k as f32 / count as f32))).map(|(n, t)| part(n, t)).chain([points[last]]).collect()
}

/// `Way::Stairs`가 쓰는 길: 화면이 앞이나 뒤를 볼 때의 차례. 이 층은 늘 앞으로만 가므로 둘이 같다. 다르게 두면 급히 꺾는 갈림에서 화면이 거꾸로 돌아 사람과 마주 본다.
pub(crate) fn line(points: Vec<Vec3>) -> [Vec<Vec3>; 2] {
    [points.clone(), points]
}

/// 둘레를 따라 굽은 바닥. `r`은 안쪽과 바깥쪽이고 윗면이 `y`다.
pub(crate) fn deck(l: &mut Level, room: usize, r: [f32; 2], [from, to]: [f32; 2], y: f32) {
    let count = ((to - from) / 6.0).ceil().max(1.0);
    let half = (to - from) / count / 2.0;
    for k in 0..count as usize {
        let a = from + half * (2 * k + 1) as f32;
        let wide = Vec3::new((r[1] - r[0]) / 2.0, THICK / 2.0, r[1] * half.to_radians().tan());
        l.blocks.push(Block { center: spot(room, (r[0] + r[1]) / 2.0, a, y - THICK / 2.0), half: wide, rot: turn(a), look: Look::Stage });
    }
}

/// 굽은 길을 따라 이어 붙인 바닥. 윗면이 점들을 지난다.
pub(crate) fn lane(l: &mut Level, road: &[Vec3], half: f32) {
    for pair in road.windows(2) {
        board(l, [pair[0], pair[1]], half, 0.12, Look::Stage);
    }
}

/// 길의 옆 `side`에 선 난간. 사람만 막고 빛과 화면은 지난다. 그림은 방이 그린다.
pub(crate) fn rail(l: &mut Level, road: &[Vec3], high: f32) {
    for pair in road.windows(2) {
        let n = board(l, [pair[0], pair[1]], 0.12, 0.05, Look::Barrier);
        let b = &mut l.blocks[n];
        (b.center.y, b.half.y) = (b.center.y + THICK / 2.0 + high / 2.0, high / 2.0);
    }
}

/// 길을 가는 쪽의 왼손으로 `by`만큼 옮긴 것. 음수면 오른손이다.
pub fn beside(road: &[Vec3], by: f32) -> Vec<Vec3> {
    let last = road.len() - 1;
    (0..=last).map(|n| road[n] - (road[(n + 1).min(last)] - road[n.saturating_sub(1)]).with_y(0.0).normalize().cross(Vec3::Y) * by).collect()
}

/// 둥근 벽. 각마다의 `holes`(각, 반폭)는 비우고 문 위의 `lintel`부터 다시 막는다.
pub(crate) fn shell(l: &mut Level, room: usize, r: [f32; 2], [low, high]: [f32; 2], holes: &[[f32; 3]]) {
    const PIECE: f32 = 5.0;
    for k in 0..72 {
        let a = PIECE * (k as f32 + 0.5);
        let low = holes.iter().find(|h| ((h[0] - a + 180.0).rem_euclid(360.0) - 180.0).abs() < h[1]).map_or(low, |h| h[2]);
        if low >= high {
            continue;
        }
        let half = Vec3::new((r[1] - r[0]) / 2.0, (high - low) / 2.0, r[1] * (PIECE / 2.0).to_radians().tan() + 0.02);
        l.blocks.push(Block { center: spot(room, (r[0] + r[1]) / 2.0, a, (low + high) / 2.0), half, rot: turn(a), look: Look::Stage });
    }
}

/// 길을 가로막는 얇은 막. `at`은 바닥의 가운데이고 `a`는 축에서 본 각이다. `half`는 길의 반폭이다.
fn across(l: &mut Level, at: Vec3, a: f32, half: f32, high: f32, look: Look) -> usize {
    l.blocks.push(Block { center: at + Vec3::Y * high / 2.0, half: Vec3::new(half, high / 2.0, 0.12), rot: turn(a), look });
    l.blocks.len() - 1
}

/// 납틀 유리막. 대시로 깨지고, 단단한 동안 빛과 사람을 함께 막는다.
pub(crate) fn pane(l: &mut Level, at: Vec3, a: f32, half: f32, high: f32) -> usize {
    across(l, at, a, half, high, Look::Crystal)
}

/// 쇠창살문. 사람만 막고 빛은 지난다. `group`이 켜지면 위로 올라가 다시 내려오지 않는다.
pub(crate) fn grate(l: &mut Level, group: usize, at: Vec3, a: f32, half: f32, high: f32) -> usize {
    let block = across(l, at, a, half, high, Look::Barrier);
    let closed = l.blocks[block].center;
    l.gates.push(Gate { group, block, closed, open: closed + Vec3::Y * (high - 0.3), t: 0.0, latch: true, from: at.x, to: at.x, lane: 0.0 });
    // 여는 일은 눈앞에서 벌어지므로 놀이를 멈추고 비추지 않는다. 비출 것은 방이 적는다.
    l.beat(group, 0, View::fixed(at, at + Vec3::X));
    block
}

/// 빛추 하나. 빛이 `light::DWELL`틱 머물면 켜져 다시 꺼지지 않는다. `at`은 둥근 유리의 가운데다. 빛을 보내는 거울의 `eyes`에 같은 자리를 적는다.
pub(crate) fn lock(l: &mut Level, group: usize, at: Vec3) {
    l.switch(SwitchKind::Landing, group, at);
}

/// 붙박이 거울이 빛추 `eye`로 보내는 빛. `from`이 없으면 달빛 드는 창 `moon`에서 받는다.
pub(crate) fn fixed(moon: Vec3, foot: Vec3, from: Option<usize>, eye: (usize, Vec3)) -> Lamp {
    let to = eye.1 - foot;
    let a = to.x.atan2(to.z).to_degrees();
    let mut lamp = Lamp::relay(foot, [a; 2], a, from.unwrap_or(0), &[eye]);
    (lamp.source, lamp.feed, lamp.lit, lamp.keeps) = (moon, from, from.is_none(), light::DWELL);
    lamp
}

/// 이정표 옆에서 다시 시작하는 사람이 `at`에 서도록 옮긴 자리.
pub(crate) fn camp(at: Vec3) -> Vec3 {
    at - Vec3::new(1.4, 0.0, 1.0)
}

/// 방 전체를 갈라진 길로 보는 화면.
pub(crate) fn stairs(l: &mut Level, room: usize, lines: &'static [[Vec<Vec3>; 2]], shot: Shot) {
    let [west, east] = SPANS[room];
    l.shot(Vec3::new(west - 6.0, -12.0, -60.0), Vec3::new(east + 6.0, 90.0, 60.0), View::Chase { way: Way::Stairs(lines), shot });
}

/// 문의 번호. 처음 넷은 방의 번호와 같고, 회랑에는 나가는 문이 둘이다.
pub(crate) const LOOP: usize = 4;
pub(crate) const LAST: usize = 5;

/// 쉬는 짝을 기다리는 틱. 장치의 그림자가 나서는 때와 같다.
pub(crate) const PATIENCE: u32 = crate::throne::ferry::REST;

/// 2층부터 5층까지 방의 나가는 문. 함께하는 사람이 모두 문 앞에 섰으면 둘을 함께 건넨다. 누르는 것은 없다.
/// 한 사람이 섰는데 짝이 멀리서 가만히 있으면 잠깐 기다렸다 함께 데려간다. 걸어오는 짝은 기다린다.
pub(crate) fn cross(w: &mut World, passage: usize) {
    let end = w.level.floor_mut().passages[passage].ends[0];
    let here = |p: &crate::Player| at_door(end, p);
    // 1층과 2층에서 쉬는 것으로 친 짝은 더 기다리지 않는다.
    let all = w.met(here);
    let door = &mut w.level.floor_mut().passages[passage];
    let people = || w.players.iter().flatten();
    door.waited = if people().any(here) && people().all(|p| here(p) || resting(p)) { door.waited + 1 } else { 0 };
    if door.waited > PATIENCE || all {
        door.waited = 0;
        w.go(crate::shop::Way::Passage(passage, 1), Vec3::INFINITY, -end.1);
    }
}

/// 땅에 가만히 서 있는 사람인지.
pub(crate) fn resting(p: &crate::Player) -> bool {
    p.active() && p.ground.is_some() && p.speed() < 0.5
}

/// 나가는 문 앞에 선 사람인지.
pub(crate) fn at_door((at, inward): (Vec3, Vec3), p: &crate::Player) -> bool {
    let off = p.pos - at;
    p.active() && off.dot(inward) < 1.7 && off.with_y(0.0).length() < 4.7 && (-0.5..2.5).contains(&off.y)
}

/// 장미창 방 바깥의 허공까지 떨어진 사람을 받는다. 무대는 이보다 동쪽이다.
const OUTSIDE: f32 = 130.0;

/// 문의 뒤를 막은 벽. 짝을 기다리는 사람이 문을 지나쳐 달려 나가지 않는다.
pub(crate) fn stop(l: &mut Level, (at, inward): (Vec3, Vec3), half: f32) {
    let rot = Quat::from_rotation_arc(Vec3::X, inward);
    l.blocks.push(Block { center: at - inward * 1.6 + Vec3::Y * 3.0, half: Vec3::new(0.4, 4.0, half), rot, look: Look::Stage });
}

pub(crate) fn level() -> Level {
    let mut l = Level::rooms(Place::Glass, &SPANS, crate::crystal::ballroom::EXIT);
    let stage = (crate::crystal::ballroom::door(), Vec3::X);
    for ends in [(gallery::out(), puzzle::enter()), (puzzle::out(), flume::enter()), (flume::out(), cascade::enter()), (cascade::out(), rose::enter()), (rose::out(), gallery::back())] {
        l.passage([ends.0, ends.1], None, None);
    }
    l.passage([gallery::down(), stage], None, None);
    gallery::level(&mut l);
    puzzle::level(&mut l);
    flume::level(&mut l);
    cascade::level(&mut l);
    rose::level(&mut l);
    let floor = l.floor_mut();
    floor.only = Some(Element::Water);
    floor.camps = in_order([gallery::camps(), puzzle::camps(), flume::camps(), cascade::camps(), rose::camps()]).into_iter().map(camp).collect();
    floor.camp = Some(0);
    l.casting(CASCADE);
    l.casting(ROSE);
    // 무대의 이정표가 층의 마지막 것이라야 한다.
    crate::crystal::ballroom::build(&mut l, STAGE);
    l
}

/// 이정표마다 등이 선 자리. 길을 막지 않게 옆에 세운다. 무대의 것은 옛 자리 그대로다.
pub fn shrine(n: usize, at: Vec3) -> Vec3 {
    in_order([gallery::lanterns(), puzzle::lanterns(), flume::lanterns(), cascade::lanterns(), rose::lanterns()]).get(n).copied().unwrap_or(at)
}

/// 떨어진 사람을 받고, 사람들이 있는 방의 장치를 움직인다.
pub(crate) fn step(w: &mut World) {
    let solo = w.solo();
    let falling = puzzle::open(w);
    for p in w.players.iter_mut().flatten().filter(|p| p.active() && p.ground.is_none() && p.hook.is_none() && !falling && p.pos.x < OUTSIDE) {
        flume::pour(p);
        let near = w.level.ground_below(p.pos).is_some_and(|g| g.dist < 3.0);
        if p.pos.y - RADIUS < p.stood - CATCH && !near {
            p.catch(solo);
        }
    }
    match w.room() {
        Some(GALLERY) => gallery::step(w),
        Some(PUZZLE) => puzzle::step(w),
        Some(FLUME) => flume::step(w),
        Some(CASCADE) => cascade::step(w),
        Some(ROSE) => {
            gallery::turn_back(w);
            rose::step(w);
        }
        _ => {}
    }
    light::step(w);
}

/// `heading`으로 가던 사람이 뛸 때인지. 바닥이 끊기거나 턱에 막히면 뛰고, 떠올랐는데 아직 허공이 앞이면 한 번 더 뛴다.
fn leap(w: &World, i: usize, heading: Vec3) -> bool {
    let Some(p) = &w.players[i] else { return false };
    let hole = |at: Vec3| w.level.ground_below(at).is_none_or(|g| g.dist > RADIUS + 1.2);
    let face = w.level.blocks.iter().any(|b| matches!(b.look, Look::Stage | Look::Tray) && b.ray(p.pos + Vec3::Y * 0.2, heading).is_some_and(|(far, n)| far < 1.4 && n.y < 0.5) && (b.center + b.rot * Vec3::Y * b.half.y).y < p.pos.y + 6.0);
    if p.ground.is_some() {
        !p.held.jump && (face || hole(p.pos + heading * (0.35 + p.speed() * 0.05)))
    } else if p.air_jump && p.vel.y < 2.0 && (face || w.level.ground_below(p.pos + heading * 0.6).is_none_or(|g| g.dist > 4.0)) {
        !p.held.jump
    } else {
        p.vel.y > 0.0
    }
}

/// 앞만 누르는 사람. 바닥이 끊기거나 턱이 있으면 뛴다.
#[cfg(test)]
pub(crate) fn forward(w: &World, i: usize) -> Input {
    Input { stick: glam::Vec2::Y, jump: leap(w, i, w.cameras[i].heading), ..Input::default() }
}

/// 앞만 누르는 사람이 장치 앞에 멈춰 선 것인지. 방마다 제 파일에 적는다.
#[cfg(test)]
pub(crate) fn waits(w: &World, i: usize) -> bool {
    match w.room() {
        Some(GALLERY) => gallery::waits(w, i),
        Some(PUZZLE) => puzzle::waits(w, i),
        Some(FLUME) => flume::waits(w, i),
        Some(CASCADE) => cascade::waits(w, i),
        Some(ROSE) => rose::waits(w, i),
        _ => true,
    }
}

/// 방마다의 길. 첫 것이 혼자 가는 길이고, 둘이면 1P가 첫 것을, 2P가 다음 것을 간다. 무대에는 없다.
pub fn roads(floor: &Floor, room: usize) -> &'static [[Vec<Vec3>; 2]] {
    match room {
        // 장미창을 지나온 사람에게 회랑은 돌아가는 길이다.
        GALLERY if floor.visited[ROSE] => &gallery::BACKWARD,
        GALLERY => &gallery::LINES,
        PUZZLE => &puzzle::LINES,
        FLUME => &flume::LINES,
        CASCADE => &cascade::LINES,
        ROSE => &rose::LINES,
        _ => &[],
    }
}

/// `p`에서 가장 가까운 길까지의 거리.
#[cfg(test)]
pub(crate) fn off(floor: &Floor, p: Vec3) -> f32 {
    roads(floor, floor.room(p)).iter().map(|line| nearest(&line[0], p).1.distance(p)).fold(f32::MAX, f32::min)
}

/// `p`에서 깨어난 사람이 볼 쪽.
pub(crate) fn ahead(floor: &Floor, p: Vec3) -> Vec3 {
    let near = |line: &&[Vec<Vec3>; 2]| nearest(&line[0], p).1.distance(p);
    let line = roads(floor, floor.room(p)).iter().min_by(|a, b| near(a).total_cmp(&near(b)));
    line.map_or(Vec3::X, |line| Way::Road(&line[0]).dir(p, Vec3::X))
}

/// `p`에서 가장 가까운 길 위의 점과 거기까지의 거리. 높이의 차는 네 배로 친다.
pub(crate) fn on_level(road: &[Vec3], p: Vec3) -> (f32, Vec3) {
    let tall = Vec3::new(1.0, 4.0, 1.0);
    let far = |q: Vec3| ((q - p) * tall).length();
    let at = |leg: &[Vec3]| {
        let long = (leg[1] - leg[0]) * tall;
        leg[0].lerp(leg[1], (((p - leg[0]) * tall).dot(long) / long.length_squared().max(1e-6)).clamp(0.0, 1.0))
    };
    let best = road.windows(2).map(at).min_by(|a, b| far(*a).total_cmp(&far(*b))).unwrap_or(p);
    (far(best), best)
}

/// 처음부터 끝까지 가는 자동 입력. 방의 봇이 할 일이 없으면 제 길을 따라가고, 무대에서는 싸운다.
pub(crate) fn bot(w: &World, i: usize) -> Input {
    let Some(p) = &w.players[i] else { return Input::default() };
    let own = match w.room() {
        Some(GALLERY) => gallery::bot(w, i),
        Some(PUZZLE) => puzzle::bot(w, i),
        Some(FLUME) => flume::bot(w, i),
        Some(CASCADE) => cascade::bot(w, i),
        Some(ROSE) => rose::bot(w, i),
        _ => {
            let b = Bot::new(w, i, p);
            return b.walk(Vec3::new(crate::crystal::ballroom::EXIT + 1.0, 0.0, b.lane));
        }
    };
    if let Some(input) = own {
        return input;
    }
    let Some(floor) = &w.level.floor else { return Input::default() };
    let b = Bot::new(w, i, p);
    let lines = roads(floor, floor.room(p.pos));
    // 짝이 나가 혼자가 되었어도 이미 든 길로 마저 간다.
    let own = if w.solo() { 0 } else { i % lines.len() };
    let near = |n: usize| on_level(&lines[n][0], b.feet());
    let road = (0..lines.len()).find(|&n| near(n).0 + 1.0 < near(own).0).unwrap_or(own);
    if p.ground.is_some() && let (3.0.., at) = near(road) {
        return Input { jump: leap(w, i, (at - p.pos).with_y(0.0).normalize_or(p.facing)), ..b.walk(at) };
    }
    let road = &lines[road][0];
    let dir = Way::Road(road).dir(b.feet(), p.facing);
    // 한 길을 함께 갈 때는 옆으로 비켜서 간다.
    let off = if lines.len() == 1 { b.lane * 0.5 - (b.feet() - nearest(road, b.feet()).1).dot(dir.cross(Vec3::Y)) } else { 0.0 };
    let goal = p.pos + (dir + dir.cross(Vec3::Y) * (off * 0.3).clamp(-0.3, 0.3)) * 8.0;
    Input { jump: leap(w, i, dir), ..b.walk(goal) }
}

/// 켜진 등의 발. 방의 그림과 불빛이 함께 쓴다.
pub fn lamps(room: usize) -> &'static [Vec3] {
    static ALL: LazyLock<[Vec<Vec3>; 5]> = LazyLock::new(|| [gallery::lamps(), puzzle::lamps(), flume::lamps(), cascade::lamps(), rose::lamps()]);
    ALL.get(room).map_or(&[], |all| all)
}

#[cfg(test)]
pub(crate) mod tests;
