//! 새 2층 "당목의 종탑". 설계는 `docs/REMAKE.md` 7장이다. 다른 층이 다 될 때까지 `--place=Belfry`나 우물 마당의 둘째 문으로만 연다.
//!
//! 다섯 방이 같은 탑의 같은 자리를 쓴다. 방마다 다른 것은 축의 x뿐이고 y는 탑 속의 진짜 높이라, 위아래로 늘 이웃 방이 보인다.
//! 두 나선이 벽을 따라 서로 반대로 감아 오르다 반 바퀴마다 다리에서 만난다. 꼭대기에서 탑의 바깥을 감아 내려와 첫 방의 윗문으로 돌아오고, 그 밑의 큰 문이 당목의 무대로 이어진다.
//! 각은 축에서 동쪽이 0도이고 북쪽으로 잰다(도). `roof`와 같고 `well`과는 반대다.
//!
//! 여기에는 모든 방이 함께 쓰는 것만 둔다. 방의 상자, 길, 이정표, 봇, 등은 저마다의 파일에 있다.

use std::sync::LazyLock;

use glam::{Quat, Vec3};

use crate::camera::{Shot, View, Way, nearest};
use crate::castle::{Floor, Place};
use crate::level::{Block, Level, Look};
use crate::rooms::Bot;
use crate::roof::{THICK, board};
use crate::{Input, RADIUS, World};

pub mod dial;
pub mod drum;
pub mod lodge;
pub mod peal;
pub mod porch;
pub mod scale;
pub mod slope;

pub const SPANS: [[f32; 2]; 6] = [[0.0, 90.0], [132.0, 184.0], [226.0, 278.0], [320.0, 372.0], [414.0, 514.0], [556.0, 632.0]];
/// 방마다 탑의 축. 마지막은 시계판의 가운데다.
pub const AXIS: [Vec3; 6] = [Vec3::new(64.0, 0.0, 0.0), Vec3::new(158.0, 0.0, 0.0), Vec3::new(252.0, 0.0, 0.0), Vec3::new(346.0, 0.0, 0.0), Vec3::new(464.0, 0.0, 0.0), Vec3::new(594.0, 0.0, 0.0)];
/// 방의 번호.
pub const PORCH: usize = 0;
pub const SCALE: usize = 1;
pub const DRUM: usize = 2;
pub const LODGE: usize = 3;
pub const PEAL: usize = 4;
pub const DIAL: usize = 5;

/// 벽의 안쪽과 바깥 반지름, 빈 통의 반지름, 두 나선의 길 가운데와 반폭.
pub const WALL: f32 = 21.0;
pub const OUTER: f32 = 23.0;
pub const SHAFT: f32 = 13.8;
pub const LANE: f32 = 16.0;
pub const HALF: f32 = 2.2;
/// 한 층의 높이와, 꼭대기 마당의 높이.
pub const STOREY: f32 = 7.0;
pub const CROWN: f32 = 44.0;
/// 두 나선이 만나는 다리의 각과 높이와 각의 반폭.
pub const BRIDGES: [[f32; 2]; 5] = [[180.0, 0.0], [0.0, 7.0], [180.0, 14.0], [0.0, 21.0], [180.0, 28.0]];
pub const WIDE: f32 = 13.0;
/// 내리막이 끝나는 윗문과, 무대로 가는 큰 문의 각과 높이.
pub const UPPER: [f32; 2] = [315.0, 9.0];
pub const GATE: [f32; 2] = [0.0, 0.0];
/// 벽에 난 문의 반폭과 높이.
pub const DOOR: [f32; 2] = [1.8, 3.4];
/// 곧은 계단 하나가 차지하는 각과 반폭. 한 층을 오른다.
pub const FLIGHT: f32 = 48.0;
pub const STAIR: f32 = 2.0;
/// 벽을 이루는 조각 하나의 각.
const PIECE: f32 = 5.0;

/// 디딘 데보다 이만큼 떨어지면 받는다.
pub const CATCH: f32 = 2.5;
/// 탑 안에서 걷는 사람의 등 뒤.
pub const IN: Shot = Shot { back: 7.6, up: 3.4, ahead: 5.0, aim: 1.0, lens: 62.0, solid: true };
/// 둘이 만나는 다리에서 함께 보는 화면. 조금 더 물러선다.
const MEET: Shot = Shot { back: 9.0, up: 4.2, ..IN };

/// `Floor::belfry`에 놓인다. 방마다 제 칸만 쓴다. 저장하지 않으므로 이정표와 켜진 스위치에서 되살릴 수 있어야 한다.
#[derive(Clone, Default, Debug)]
pub struct Works {
    pub porch: porch::Works,
    pub scale: scale::Works,
    pub drum: drum::Works,
    pub lodge: lodge::Works,
    pub peal: peal::Works,
    pub dial: dial::Works,
    /// 저마다 지금 쥐어서 무엇이 도는 태엽이 곁에 있는지. 방의 `step`이 매 틱 적으면 화면에 그 버튼이 뜬다.
    pub keys: [bool; 2],
    /// 당목이 처음 종 기둥에 박혀 이 층의 첫 종소리가 났다. 그 전에는 어떤 종도 울리지 않는다.
    pub rung: bool,
}

/// 이 방 저 방의 이정표를 잇는 차례. 번호는 저장되므로 늘리거나 옮기지 않는다: 현관 0 1, 저울 2, 통 3 4, 숙소 5 6, 종탑과 내리막 7..=11, 윗문 12, 무대 13.
pub const RETURN: usize = 12;
/// 이정표와 그 등을 저장하는 번호의 차례로 잇는다. 현관의 마지막 것은 돌아온 윗문의 것이다.
fn in_order(of: [Vec<Vec3>; 6]) -> Vec<Vec3> {
    let [mut porch, scale, drum, lodge, peal, dial] = of;
    let back = porch.pop();
    [porch, scale, drum, lodge, peal].into_iter().flatten().chain(back).chain(dial).collect()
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

/// 두 각의 사이(도).
pub fn between(a: f32, b: f32) -> f32 {
    ((a - b + 180.0).rem_euclid(360.0) - 180.0).abs()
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

/// 축을 지나는 남북으로 뒤집은 각. 오른쪽 나선 `R`의 각을 왼쪽 나선 `L`의 각으로 바꾼다.
pub fn mirror(a: f32) -> f32 {
    -a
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

/// 두 나선의 회랑. 각은 오른쪽 나선의 것이고 왼쪽은 거울이다.
pub(crate) fn lanes(l: &mut Level, room: usize, all: &[[f32; 3]]) {
    for &[from, to, y] in all {
        deck(l, room, [LANE - HALF, LANE + HALF], [from, to], y);
        deck(l, room, [LANE - HALF, LANE + HALF], [mirror(to), mirror(from)], y);
    }
}

/// 곧은 계단의 두 끝. `from`에서 `FLIGHT`만큼 돌아 한 층을 오른다. `side`는 오른쪽이 1이다.
pub fn flight(room: usize, side: f32, from: f32, low: f32) -> [Vec3; 2] {
    [spot(room, LANE, side * from, low), spot(room, LANE, side * (from + FLIGHT), low + STOREY)]
}

/// 계단 발치에 비스듬히 괸 디딤돌의 두 끝. 28도의 비탈은 가만히 섰다 걷는 사람을 바닥에 도로 붙여 막으므로 기울기를 둘로 나눈다.
pub fn sill([foot, top]: [Vec3; 2]) -> [Vec3; 2] {
    let along = (top - foot).normalize();
    [foot - along.with_y(0.0).normalize() * 1.1, foot + along * 1.1]
}

/// 두 나선의 계단 한 짝. 발치와 꼭대기의 쐐기 틈은 층계참이 덮는다.
pub(crate) fn flights(l: &mut Level, room: usize, [from, low]: [f32; 2]) {
    for side in [1.0, -1.0] {
        let ends = flight(room, side, from, low);
        board(l, ends, STAIR, 0.0, Look::Stage);
        board(l, sill(ends), STAIR, 0.0, Look::Stage);
        for (a, y) in [(from, low), (from + FLIGHT, low + STOREY)] {
            let ends = if y == low { [a - 8.0, a + 2.0] } else { [a - 2.0, a + 8.0] };
            let ends = if side > 0.0 { ends } else { [mirror(ends[1]), mirror(ends[0])] };
            deck(l, room, [LANE - HALF - 0.6, LANE + HALF + 0.6], ends, y);
        }
    }
}

/// 축을 감고 오르는 비탈. 멎은 통의 이와 멎은 종이 서 있을 자리다.
pub(crate) fn spiral(l: &mut Level, room: usize, r: f32, half: f32, ends: [f32; 2], rise: [f32; 2]) {
    for pair in spiral_road(room, r, ends, rise).windows(2) {
        board(l, [pair[0], pair[1]], half, 0.12, Look::Stage);
    }
}

pub(crate) fn spiral_road(room: usize, r: f32, [from, to]: [f32; 2], [low, high]: [f32; 2]) -> Vec<Vec3> {
    let count = ((to - from) / 5.0).ceil();
    (0..=count as usize).map(|k| { let t = k as f32 / count; spot(room, r, from + (to - from) * t, low + (high - low) * t) }).collect()
}

/// 다리 `n`의 바닥. 안쪽 끝은 `inner`까지다.
pub(crate) fn bridge(l: &mut Level, room: usize, n: usize, inner: f32) {
    let [a, y] = BRIDGES[n];
    deck(l, room, [inner, WALL + 0.2], [a - WIDE, a + WIDE], y);
}

/// 탑의 벽. `holes`는 사람이 지나는 문의 각과 높이이고, `top`은 각마다 벽이 선 높이다.
pub(crate) fn shell(l: &mut Level, room: usize, holes: &[[f32; 2]], top: impl Fn(f32) -> f32) {
    for k in 0..(360.0 / PIECE) as usize {
        let a = PIECE * (k as f32 + 0.5);
        let mut put = |low: f32, high: f32| {
            let half = Vec3::new((OUTER - WALL) / 2.0, (high - low) / 2.0, OUTER * (PIECE / 2.0).to_radians().tan() + 0.02);
            l.blocks.push(Block { center: spot(room, (WALL + OUTER) / 2.0, a, (low + high) / 2.0), half, rot: turn(a), look: Look::Stage });
        };
        match holes.iter().find(|h| between(h[0], a) < PIECE) {
            Some(&[_, y]) => {
                put(-8.0, y - THICK);
                put(y + DOOR[1], top(a));
            }
            None => put(-8.0, top(a)),
        }
    }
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

/// 두 나선이 만나는 다리 `n`에서는 둘이 한 화면으로 문을 본다. 방의 화면보다 먼저 적는다.
pub(crate) fn meet(l: &mut Level, room: usize, n: usize) {
    let [a, y] = BRIDGES[n];
    let ends = [spot(room, SHAFT - 1.0, a, y - 0.5) - Vec3::Z * 6.0, spot(room, WALL + 1.0, a, y + 5.0) + Vec3::Z * 6.0];
    l.both(ends[0].min(ends[1]), ends[0].max(ends[1]), View::Chase { way: Way::Hub(spot(room, WALL + 4.0, a, y)), shot: MEET });
}

/// 문 앞의 바닥과 방으로 들어가는 쪽.
fn way_in(room: usize, [a, y]: [f32; 2]) -> (Vec3, Vec3) {
    (spot(room, WALL - 0.4, a, y), -(turn(a) * Vec3::X))
}

/// 문을 지나 들어선 자리. 등 뒤의 벽 앞에 눈이 설 만큼 들어와 있다. 문 앞에 바로 서면 화면이 바닥만 내려다본다.
fn landing(room: usize, door: [f32; 2]) -> (Vec3, Vec3) {
    let (at, inward) = way_in(room, door);
    (at + inward * 4.0, inward)
}

/// 문의 번호. 앞의 넷은 다리 `n + 1`을 지난다.
pub(crate) const LOOP: usize = 4;
pub(crate) const LAST: usize = 5;

/// 함께하는 사람이 모두 문 앞에 섰으면 둘을 함께 건넨다. 누르는 것은 없다.
pub(crate) fn cross(w: &mut World, passage: usize) {
    let (at, inward) = w.level.floor_mut().passages[passage].ends[0];
    let near = |p: &crate::Player| { let off = p.pos - at; p.active() && off.dot(inward) < 1.7 && off.with_y(0.0).length() < 4.7 && (-0.5..2.5).contains(&off.y) };
    if w.players.iter().flatten().all(near) {
        w.go(crate::shop::Way::Passage(passage, 1), Vec3::INFINITY, -inward);
    }
}

pub(crate) fn level() -> Level {
    let mut l = Level::rooms(Place::Belfry, &SPANS, SPANS[DIAL][1]);
    for n in 0..4 {
        l.passage([way_in(n, BRIDGES[n + 1]), landing(n + 1, BRIDGES[n + 1])], None, None);
    }
    // 내리막에서는 바깥에서 문으로 들어온다.
    let (at, _) = way_in(PORCH, UPPER);
    l.passage([(spot(PEAL, OUTER + 0.6, UPPER[0], UPPER[1]), turn(UPPER[0]) * Vec3::X), (at, way_in(PORCH, UPPER).1)], None, None);
    l.passage([way_in(PORCH, GATE), (AXIS[DIAL] - Vec3::X * 33.0, Vec3::X)], None, None);
    porch::level(&mut l);
    scale::level(&mut l);
    drum::level(&mut l);
    lodge::level(&mut l);
    peal::level(&mut l);
    slope::level(&mut l);
    // 무대의 이정표가 층의 마지막 것이라야 한다.
    dial::level(&mut l);
    let floor = l.floor_mut();
    floor.camps = in_order([porch::camps(), scale::camps(), drum::camps(), lodge::camps(), peal::camps(), dial::camps()]).into_iter().map(camp).collect();
    floor.camp = Some(0);
    l
}

/// 이정표마다 등이 선 자리. 길을 막지 않게 옆에 세운다.
pub fn shrine(n: usize, at: Vec3) -> Vec3 {
    in_order([porch::lanterns(), scale::lanterns(), drum::lanterns(), lodge::lanterns(), peal::lanterns(), dial::lanterns()]).get(n).copied().unwrap_or(at)
}

/// 떨어진 사람을 받고, 사람들이 있는 방의 장치를 움직인다.
pub(crate) fn step(w: &mut World) {
    let solo = w.solo();
    for p in w.players.iter_mut().flatten().filter(|p| p.active() && p.ground.is_none() && p.hook.is_none()) {
        // 가파른 지붕을 뛰어 내려가는 사람은 디뎠던 데가 아니라 그 밑의 지붕에서 잰다.
        let from = slope::under(p.pos).map_or(p.stood, |y| y.min(p.stood));
        // 계단 꼭대기에서 달려 내려가다 뜬 사람은 곧 발이 닿는다.
        let near = w.level.ground_below(p.pos).is_some_and(|g| g.dist < 3.0);
        if p.pos.y - RADIUS < from - CATCH && !near {
            p.catch(solo);
        }
    }
    w.level.floor_mut().belfry.keys = [false; 2];
    match w.room() {
        Some(PORCH) => porch::step(w),
        Some(SCALE) => scale::step(w),
        Some(DRUM) => drum::step(w),
        Some(LODGE) => lodge::step(w),
        Some(PEAL) => {
            porch::turn_back(w);
            peal::step(w);
            slope::step(w);
        }
        _ => dial::step(w),
    }
}

/// `heading`으로 가던 사람이 뛸 때인지. 바닥이 끊기거나 턱에 막히면 뛰고, 떠올랐는데 아직 허공이 앞이면 한 번 더 뛴다.
fn leap(w: &World, i: usize, heading: Vec3) -> bool {
    let Some(p) = &w.players[i] else { return false };
    let hole = |at: Vec3| w.level.ground_below(at).is_none_or(|g| g.dist > RADIUS + 1.2);
    let face = w.level.blocks.iter().any(|b| matches!(b.look, Look::Stage | Look::Tray) && b.ray(p.pos + Vec3::Y * 0.2, heading).is_some_and(|(far, n)| far < 1.4 && n.y < 0.5) && (b.center + b.rot * Vec3::Y * b.half.y).y < p.pos.y + 6.0);
    if p.ground.is_some() {
        // 앞을 막은 벽 너머의 허공은 뛸 데가 아니다.
        let near = 0.35 + p.speed() * 0.05;
        let wall = || w.level.blocks.iter().any(|b| b.solid() && b.ray(p.pos + Vec3::Y * 0.2, heading).is_some_and(|(far, _)| far < near));
        !p.held.jump && (face || hole(p.pos + heading * near) && !wall())
    } else if p.air_jump && p.vel.y < 2.0 && (face || w.level.ground_below(p.pos + heading * 0.6).is_none_or(|g| g.dist > 4.0)) {
        !p.held.jump
    } else {
        p.vel.y > 0.0
    }
}

/// 앞만 누르는 사람. 바닥이 끊기면 뛰고, 고리가 보이면 갈고리를 건다.
#[cfg(test)]
pub(crate) fn forward(w: &World, i: usize) -> Input {
    let jump = leap(w, i, w.cameras[i].heading);
    Input { stick: glam::Vec2::Y, jump, special: porch::hooks(w, i), ..Input::default() }
}

/// 앞만 누르는 사람이 장치 앞에 멈춰 선 것인지. 방마다 제 파일에 적는다.
#[cfg(test)]
pub(crate) fn waits(w: &World, i: usize) -> bool {
    match w.room() {
        Some(PORCH) => porch::waits(w, i),
        Some(SCALE) => scale::waits(w, i),
        Some(DRUM) => drum::waits(w, i),
        Some(LODGE) => lodge::waits(w, i),
        Some(PEAL) => peal::waits(w, i),
        _ => dial::waits(w, i),
    }
}

/// 방마다의 길. 첫 것이 혼자 가는 길이고, 둘이면 1P가 첫 것을, 2P가 다음 것을 간다.
pub fn roads(floor: &Floor, room: usize) -> &'static [[Vec<Vec3>; 2]] {
    match room {
        // 종탑을 지나온 사람에게 첫 방은 돌아가는 길이다.
        PORCH if floor.visited[PEAL] => &porch::BACK,
        PORCH => &porch::LINES,
        SCALE => &scale::LINES,
        DRUM => &drum::LINES,
        LODGE => &lodge::LINES,
        PEAL => &peal::LINES,
        _ => &dial::LINES,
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
fn on_level(road: &[Vec3], p: Vec3) -> (f32, Vec3) {
    let tall = Vec3::new(1.0, 4.0, 1.0);
    let far = |q: Vec3| ((q - p) * tall).length();
    let at = |leg: &[Vec3]| {
        let long = (leg[1] - leg[0]) * tall;
        leg[0].lerp(leg[1], (((p - leg[0]) * tall).dot(long) / long.length_squared().max(1e-6)).clamp(0.0, 1.0))
    };
    let best = road.windows(2).map(at).min_by(|a, b| far(*a).total_cmp(&far(*b))).unwrap_or(p);
    (far(best), best)
}

/// 처음부터 끝까지 가는 자동 입력. 방의 봇이 할 일이 없으면 제 길을 따라간다.
pub(crate) fn bot(w: &World, i: usize) -> Input {
    let Some(p) = &w.players[i] else { return Input::default() };
    let own = match w.room() {
        Some(PORCH) => porch::bot(w, i),
        Some(SCALE) => scale::bot(w, i),
        Some(DRUM) => drum::bot(w, i),
        Some(LODGE) => lodge::bot(w, i),
        Some(PEAL) => peal::bot(w, i).or_else(|| slope::bot(w, i)),
        _ => dial::bot(w, i),
    };
    if let Some(input) = own {
        return input;
    }
    let Some(floor) = &w.level.floor else { return Input::default() };
    let b = Bot::new(w, i, p);
    let lines = roads(floor, floor.room(p.pos));
    // 짝이 나가 혼자가 되었어도 이미 든 나선으로 마저 오른다.
    let own = if w.solo() { 0 } else { i % lines.len() };
    let near = |n: usize| on_level(&lines[n][0], b.feet());
    let road = (0..lines.len()).find(|&n| near(n).0 + 1.0 < near(own).0).unwrap_or(own);
    // 아래로 떨어져 길을 벗어났으면 같은 높이에서 가장 가까운 데로 돌아간다.
    if p.ground.is_some() && let (3.0.., at) = near(road) {
        let room = floor.room(p.pos);
        let ([r, from], [_, to]) = (polar(room, p.pos), polar(room, at));
        // 계단 밑은 낮아 지나지 못한다. 벽과 계단 사이로 돌아간다.
        let under = |b: &Block| b.look == Look::Stage && b.rot.x.abs().max(b.rot.z.abs()) > 0.1 && b.ray(p.pos, (at - p.pos).with_y(0.0).normalize_or(Vec3::X)).is_some_and(|(far, _)| far < 8.0);
        let short = (to - from + 180.0).rem_euclid(360.0) - 180.0;
        let goal = if short.abs() > 14.0 && w.level.blocks.iter().any(under) { spot(room, 19.6, if r > 18.8 { from + 10f32.copysign(short) } else { from }, 0.0) } else { at };
        return b.walk(goal);
    }
    let road = &lines[road][0];
    let dir = Way::Road(road).dir(b.feet(), p.facing);
    // 한 길을 함께 갈 때는 옆으로 비켜서 간다.
    let off = if lines.len() == 1 { b.lane * 0.5 - (b.feet() - nearest(road, b.feet()).1).dot(dir.cross(Vec3::Y)) } else { 0.0 };
    let goal = p.pos + (dir + dir.cross(Vec3::Y) * (off * 0.3).clamp(-0.3, 0.3)) * 8.0;
    Input { jump: leap(w, i, dir), special: porch::hooks(w, i), ..b.walk(goal) }
}

/// 켜진 등의 발. 방의 그림과 불빛이 함께 쓴다.
pub fn lamps(room: usize) -> &'static [Vec3] {
    static ALL: LazyLock<[Vec<Vec3>; 6]> = LazyLock::new(|| [porch::lamps(), scale::lamps(), drum::lamps(), lodge::lamps(), [peal::lamps(), slope::lamps()].concat(), dial::lamps()]);
    &ALL[room]
}

#[cfg(test)]
pub(crate) mod tests;
