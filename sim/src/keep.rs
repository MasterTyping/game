//! 새 4층 "그렝이의 옛 성". 설계는 `docs/REMAKE.md` 7장이다. 3층을 이기면 우물 마당에서, 아니면 `--place=Keep`으로 연다.
//!
//! 큰 탑의 껍질 속에 삼백 년 전의 첫 성이 들어앉아 있다. 가운데는 갱으로 뚫렸고 맨 밑에 작업등 하나가 켜져 있다. 마당에서 본당 지붕 밑과 고리를 지나 모형 방과 지하실을 거쳐 그 등 앞까지 내려간다.
//! 자리는 모두 옛 아성의 가운데에서 잰다. 각은 `belfry`와 같다: 동쪽이 0도이고 북쪽으로 잰다(도). `well`과는 반대다. 성에서의 높이는 여기의 y에서 6을 뺀 것이다.
//!
//! 여기에는 모든 방이 함께 쓰는 것만 둔다. 방의 상자, 길, 이정표, 봇, 등은 저마다의 파일에 있다.

use std::sync::LazyLock;

use glam::{Quat, Vec3};

use crate::camera::{Shot, View, Way, nearest};
use crate::castle::{Floor, Place};
use crate::folk::{Pose, Stand, Who};
use crate::level::{Block, Level, Look};
use crate::rooms::Bot;
use crate::rpg::Element;
use crate::works::Deed;
use crate::{Input, RADIUS, World};

pub use crate::glass::beside;
pub(crate) use crate::glass::{camp, cross, curve, lane, line, rail, stop};

pub mod attic;
pub mod cellar;
pub mod court;
pub mod duel;
pub mod foot;
pub mod model;
pub mod ring;
pub mod supper;
pub mod tale;

pub const SPANS: [[f32; 2]; 6] = [[0.0, 80.0], [122.0, 200.0], [242.0, 330.0], [372.0, 502.0], [544.0, 618.0], [660.0, 756.0]];
/// 방마다 옛 아성의 가운데가 놓인 자리. 모형 방만 방의 서쪽 끝이고, 지하실의 것은 구역 밖이라 원점일 뿐이다.
pub const AXIS: [Vec3; 6] = [Vec3::new(40.0, 0.0, 0.0), Vec3::new(180.0, 0.0, 0.0), Vec3::new(282.0, 0.0, 0.0), Vec3::new(372.0, 0.0, 0.0), Vec3::new(659.0, 0.0, 0.0), Vec3::new(708.0, 0.0, 0.0)];
/// 방의 번호.
pub const COURT: usize = 0;
pub const ATTIC: usize = 1;
pub const RING: usize = 2;
pub const MODEL: usize = 3;
pub const CELLAR: usize = 4;
pub const FOOT: usize = 5;

/// 아성의 벽 안쪽과 바깥쪽, 갱의 반지름. 갱은 `HOLE`에서 밑둥의 천장이 된다.
pub const WALL: [f32; 2] = [34.0, 37.0];
pub const SHAFT: f32 = 13.0;
pub const HOLE: f32 = 18.0;
/// 벽에 난 문의 높이.
pub const DOOR: f32 = 4.4;
/// 디딘 데보다 이만큼 떨어지면 받는다.
pub const CATCH: f32 = 2.5;
/// 걷는 사람의 등 뒤.
pub const IN: Shot = Shot { back: 7.6, up: 3.4, ahead: 5.0, aim: 1.0, lens: 62.0, solid: true };
/// 부러진 비계 세 단의 높이. 모형의 남탑에서는 이것의 `heart::model::SCALE`분의 1이고, 지하실에는 이대로 서 있다.
pub const TIERS: [f32; 3] = [4.5, 9.0, 14.4];

/// `Floor::fort`에 놓인다. 방마다 제 칸만 쓴다. 저장하지 않으므로 이정표와 켜진 스위치와 들은 말에서 되살릴 수 있어야 한다.
#[derive(Clone, Default, Debug)]
pub struct Works {
    pub court: court::Works,
    pub attic: attic::Works,
    pub ring: ring::Works,
    pub model: model::Works,
    pub cellar: cellar::Works,
    pub foot: foot::Works,
    pub duel: duel::Works,
    /// 놀이 중에 외친 말과, 지금 것이 나온 뒤의 틱.
    pub(crate) calls: tale::Calls,
    /// 이번 틱에 방이 세운 그림자 짝.
    pub(crate) shade: Option<Stand>,
}

/// 이정표를 저장하는 번호의 차례로 잇는다: 마당 0 1, 천장 2 3, 고리 4 5, 모형 6 7 8, 지하실 9 10. 밑둥의 11은 `isles::build`가 적는다. 저장되므로 늘리거나 옮기지 않는다.
fn in_order(of: [Vec<Vec3>; 5]) -> Vec<Vec3> {
    of.into_iter().flatten().collect()
}

pub fn spot(room: usize, r: f32, a: f32, y: f32) -> Vec3 {
    AXIS[room] + around(r, a, y)
}

/// 아성의 가운데에서 잰 자리.
pub fn around(r: f32, a: f32, y: f32) -> Vec3 {
    let (sin, cos) = a.to_radians().sin_cos();
    Vec3::new(r * cos, y, -r * sin)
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

/// 둘레를 따라 굽은 바닥. `r`은 안쪽과 바깥쪽이고 윗면이 `y`다.
pub(crate) fn deck(l: &mut Level, center: Vec3, r: [f32; 2], [from, to]: [f32; 2], y: f32) {
    let count = ((to - from) / 6.0).ceil().max(1.0);
    let half = (to - from) / count / 2.0;
    for k in 0..count as usize {
        let a = from + half * (2 * k + 1) as f32;
        let wide = Vec3::new((r[1] - r[0]) / 2.0, 0.2, r[1] * half.to_radians().tan());
        l.blocks.push(Block { center: center + around((r[0] + r[1]) / 2.0, a, y - 0.2), half: wide, rot: turn(a), look: Look::Stage });
    }
}

/// 둥근 벽. 문마다 각과 반폭(도)과 문지방의 높이를 적으면 거기서 `DOOR`만큼 비운다.
pub(crate) fn shell(l: &mut Level, center: Vec3, r: [f32; 2], [low, high]: [f32; 2], doors: &[[f32; 3]]) {
    const PIECE: f32 = 5.0;
    for k in 0..72 {
        let a = PIECE * (k as f32 + 0.5);
        let door = doors.iter().find(|h| ((h[0] - a + 180.0).rem_euclid(360.0) - 180.0).abs() < h[1]).map(|h| h[2]);
        for [low, high] in door.map_or(vec![[low, high]], |y| vec![[low, y], [y + DOOR, high]]) {
            if low < high {
                let half = Vec3::new((r[1] - r[0]) / 2.0, (high - low) / 2.0, r[1] * (PIECE / 2.0).to_radians().tan() + 0.02);
                l.blocks.push(Block { center: center + around((r[0] + r[1]) / 2.0, a, (low + high) / 2.0), half, rot: turn(a), look: Look::Stage });
            }
        }
    }
}

/// 길의 `side`만큼 옆에 길을 따라 선 낮은 굴의 벽.
pub(crate) fn fence(l: &mut Level, road: &[Vec3], side: f32, high: f32) {
    for pair in beside(road, side).windows(2) {
        let long = pair[0].distance(pair[1]);
        let rot = Quat::from_rotation_arc(Vec3::X, (pair[1] - pair[0]).with_y(0.0).normalize_or(Vec3::X));
        l.blocks.push(Block { center: pair[0].midpoint(pair[1]) + Vec3::Y * high / 2.0, half: Vec3::new(long / 2.0 + 0.1, high / 2.0, 0.2), rot, look: Look::Stage });
    }
}

/// 길의 첫 점에 선 문과 길이 가는 쪽, 그리고 끝에 선 문과 돌아오는 쪽. `Passage::ends`의 꼴이다.
pub(crate) fn begin(road: &[Vec3]) -> (Vec3, Vec3) {
    (road[0], (road[1] - road[0]).with_y(0.0).normalize())
}

pub(crate) fn end(road: &[Vec3]) -> (Vec3, Vec3) {
    let last = road.len() - 1;
    (road[last], (road[last - 1] - road[last]).with_y(0.0).normalize())
}

/// 길을 따라 `every`마다, 옆으로 `by`만큼 비켜 선 자리. 양수면 가는 쪽의 왼손이다. 길의 두 끝에서도 `every`를 넘지 않는다.
pub(crate) fn along(road: &[Vec3], every: f32, by: f32) -> Vec<Vec3> {
    let edge = beside(road, by);
    let long: f32 = road.windows(2).map(|p| p[0].distance(p[1])).sum();
    let count = (long / every).ceil().max(1.0) as usize;
    (0..count).map(|k| {
        let mut left = long * (k as f32 + 0.5) / count as f32;
        for n in 0..road.len() - 1 {
            let leg = road[n].distance(road[n + 1]);
            if left <= leg {
                return edge[n].lerp(edge[n + 1], left / leg);
            }
            left -= leg;
        }
        edge[edge.len() - 1]
    }).collect()
}

/// 들어온 문의 뒤를 막은 벽. 화면은 그 너머까지 물러선다.
pub(crate) fn shut(l: &mut Level, (at, inward): (Vec3, Vec3), half: f32) {
    let rot = Quat::from_rotation_arc(Vec3::X, inward);
    l.blocks.push(Block { center: at - inward * 1.0 + Vec3::Y * 3.0, half: Vec3::new(0.2, 4.0, half), rot, look: Look::Barrier });
}

/// 둥근 벽의 문으로 막 들어선 사람을 문틀 밑으로 들여다보는 화면. `stairs`보다 먼저 부른다.
pub(crate) fn doorway(l: &mut Level, lines: &'static [[Vec<Vec3>; 2]], (at, _): (Vec3, Vec3)) {
    let shot = Shot { back: 7.4, up: 2.0, ahead: 5.0, aim: 1.2, lens: 62.0, solid: true };
    l.shot(at - Vec3::new(3.6, 2.0, 3.6), at + Vec3::new(3.6, 5.0, 3.6), View::Chase { way: Way::Stairs(lines), shot });
}

/// 방 전체를 길로 보는 화면. 먼저 적은 구역이 이기므로 방의 다른 화면을 다 적은 뒤에 부른다.
pub(crate) fn stairs(l: &mut Level, room: usize, lines: &'static [[Vec<Vec3>; 2]], shot: Shot) {
    let [west, east] = SPANS[room];
    l.shot(Vec3::new(west - 6.0, -12.0, -80.0), Vec3::new(east + 6.0, 110.0, 80.0), View::Chase { way: Way::Stairs(lines), shot });
}

pub(crate) fn level() -> Level {
    let mut l = Level::rooms(Place::Keep, &SPANS, foot::EXIT);
    for ends in [(court::out(), attic::enter()), (attic::out(), ring::enter()), (ring::out(), model::enter()), (model::out(), cellar::enter()), (cellar::out(), foot::enter())] {
        stop(&mut l, ends.0, 3.4);
        shut(&mut l, ends.1, 3.4);
        // 짝을 기다리며 앞을 누르는 사람과 뒷걸음질한 사람이 문틀 속에서 빠지지 않게, 막힌 데까지 바닥을 잇는다.
        for (at, inward) in [ends.0, ends.1] {
            lane(&mut l, &[at + inward * 0.1, at - inward * 1.7], 2.45);
        }
        l.passage([ends.0, ends.1], None, None);
    }
    court::level(&mut l);
    attic::level(&mut l);
    ring::level(&mut l);
    model::level(&mut l);
    cellar::level(&mut l);
    let floor = l.floor_mut();
    floor.only = Some(Element::Earth);
    floor.camps = in_order([court::camps(), attic::camps(), ring::camps(), model::camps(), cellar::camps()]).into_iter().map(camp).collect();
    floor.camp = Some(0);
    l.casting(COURT);
    l.casting(ATTIC);
    // 무대의 이정표가 층의 마지막 것이라야 한다.
    foot::level(&mut l);
    l
}

/// 고리의 갈림에서 함께 깨어난 둘은 저마다 제 길의 머리에 선다. 겹쳐 서면 앞만 눌러도 한쪽 길로 함께 간다.
pub(crate) fn part(w: &mut World) {
    let fork = ring::camps()[0];
    if w.players.iter().flatten().filter(|p| p.pos.distance(fork) < 3.0).count() == 2 {
        for (i, side) in [1.0, -1.0].into_iter().enumerate() {
            let at = spot(RING, 30.0, ring::DOORS[0] + side * 5.0, ring::TOP);
            let dir = Way::Road(&ring::LINES[i][0]).dir(at, Vec3::X);
            w.players[i].as_mut().expect("둘이 있다").seat(at + Vec3::Y * RADIUS, dir);
            w.cameras[i] = crate::Camera::new(at, dir);
            w.prev_cameras[i] = w.cameras[i];
        }
    }
}

/// 이정표마다 등이 선 자리. 길을 막지 않게 옆에 세운다.
pub fn shrine(n: usize, at: Vec3) -> Vec3 {
    in_order([court::lanterns(), attic::lanterns(), ring::lanterns(), model::lanterns(), cellar::lanterns()]).get(n).copied().unwrap_or(at)
}

/// 떨어진 사람을 받고, 사람들이 있는 방의 장치를 움직인다.
pub(crate) fn step(w: &mut World) {
    let solo = w.solo();
    w.level.floor_mut().fort.shade = None;
    // 밑둥에서는 옛 섬의 그물이 받는다.
    for p in w.players.iter_mut().flatten().filter(|p| p.active() && p.ground.is_none() && p.hook.is_none() && p.pos.x < SPANS[FOOT][0] - 21.0) {
        let near = w.level.ground_below(p.pos).is_some_and(|g| g.dist < 3.0);
        if p.pos.y - RADIUS < p.stood - CATCH && !near && !attic::plunges(p.pos) {
            p.catch(solo);
        }
    }
    match w.room() {
        Some(COURT) => court::step(w),
        Some(ATTIC) => attic::step(w),
        Some(RING) => ring::step(w),
        Some(MODEL) => model::step(w),
        Some(CELLAR) => cellar::step(w),
        Some(FOOT) => foot::step(w),
        _ => {}
    }
    tale::step(w);
}

/// 내려찍음과 내려섬. 매달린 방은 이것으로 구른다.
pub(crate) fn deed(w: &mut World, i: usize, deed: Deed) -> bool {
    match w.room() {
        Some(COURT) => court::deed(w, i, deed),
        Some(FOOT) => foot::deed(w, i, deed),
        _ => false,
    }
}

/// 앞이 끊겼거나 턱이라 뛰어야 하는지. 통의 윗문에서는 뛰지 않고 그냥 떨어진다.
fn leap(w: &World, i: usize, way: Vec3) -> bool {
    let falls = |p: &crate::Player| attic::plunges(p.pos + way * 1.5) && p.pos.y > AXIS[ATTIC].y + attic::HIGH - 6.0;
    crate::belfry::leap(w, i, way) && !w.players[i].as_ref().is_some_and(falls)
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
        Some(COURT) => court::waits(w, i),
        Some(ATTIC) => attic::waits(w, i),
        Some(RING) => ring::waits(w, i),
        Some(MODEL) => model::waits(w, i),
        Some(CELLAR) => cellar::waits(w, i),
        _ => true,
    }
}

/// 방마다의 길. 첫 것이 혼자 가는 길이고, 둘이면 1P가 첫 것을, 2P가 다음 것을 간다. 무대에는 없다.
pub fn roads(floor: &Floor, room: usize) -> &'static [[Vec<Vec3>; 2]] {
    match room {
        COURT => &court::LINES,
        ATTIC => &attic::LINES,
        RING => &ring::LINES,
        MODEL => &model::LINES,
        // 지하실을 본 사람에게 굴은 돌아오는 길이다.
        CELLAR if floor.fort.cellar.back => &cellar::BACK,
        CELLAR => &cellar::LINES,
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

/// 처음부터 끝까지 가는 자동 입력. 방의 봇이 할 일이 없으면 제 길을 따라가고, 무대에서는 싸운다.
pub(crate) fn bot(w: &World, i: usize) -> Input {
    let Some(p) = &w.players[i] else { return Input::default() };
    let own = match w.room() {
        Some(COURT) => court::bot(w, i),
        Some(ATTIC) => attic::bot(w, i),
        Some(RING) => ring::bot(w, i),
        Some(MODEL) => model::bot(w, i),
        Some(CELLAR) => cellar::bot(w, i),
        _ => foot::bot(w, i),
    };
    if let Some(input) = own {
        return input;
    }
    let Some(floor) = &w.level.floor else { return Input::default() };
    let b = Bot::new(w, i, p);
    // 문 앞에서는 짝을 기다리며 서 있는다.
    if floor.passages.get(floor.room(p.pos)).is_some_and(|d| (d.ends[0].0 - b.feet()).dot(d.ends[0].1) > -0.9 && d.ends[0].0.distance(b.feet()) < 3.0) {
        return Input::default();
    }
    let lines = roads(floor, floor.room(p.pos));
    // 짝이 나가 혼자가 되었어도 이미 든 길로 마저 간다.
    let own = if w.solo() { 0 } else { i % lines.len() };
    let near = |n: usize| crate::glass::on_level(&lines[n][0], b.feet());
    let road = (0..lines.len()).find(|&n| near(n).0 + 1.0 < near(own).0).unwrap_or(own);
    if p.ground.is_some() && let (3.0.., at) = near(road) {
        return Input { jump: leap(w, i, (at - p.pos).with_y(0.0).normalize_or(p.facing)), ..b.walk(at) };
    }
    let road = &lines[road][0];
    let dir = Way::Road(road).dir(b.feet(), p.facing);
    // 한 길을 함께 갈 때는 옆으로 비켜서 간다.
    let off = if lines.len() == 1 || floor.room(p.pos) == CELLAR { b.lane * 0.5 - (b.feet() - nearest(road, b.feet()).1).dot(dir.cross(Vec3::Y)) } else { 0.0 };
    let goal = p.pos + (dir + dir.cross(Vec3::Y) * (off * 0.3).clamp(-0.3, 0.3)) * 8.0;
    Input { jump: leap(w, i, dir), ..b.walk(goal) }
}

/// 켜진 등의 발. 방의 그림과 불빛이 함께 쓴다.
pub fn lamps(room: usize) -> &'static [Vec3] {
    static ALL: LazyLock<[Vec<Vec3>; 6]> = LazyLock::new(|| [court::lamps(), attic::lamps(), ring::lamps(), model::lamps(), cellar::lamps(), foot::lamps()]);
    ALL.get(room).map_or(&[], |all| all)
}

/// 가는 데를 가리키는 호박빛 작업등: 문마다의 문지방과 문이 향한 쪽.
pub fn amber(room: usize) -> Option<(Vec3, Vec3)> {
    [court::out, attic::out, ring::out, model::out, cellar::out].get(room).map(|door| door())
}

/// 혼자일 때 등에서 비친 짝을 이번 틱 동안 `feet`에 세운다. 둘이면 아무 일도 없다. 방의 `step`에서 틱마다 부른다.
pub(crate) fn shade(w: &mut World, feet: Vec3, facing: Vec3, pose: Pose) {
    if w.solo() {
        let since = w.tick;
        w.level.floor_mut().fort.shade = Some(Stand { who: Who::Jangyeo, feet, facing, pose, since });
    }
}

impl World {
    /// 방이 세운 그림자 짝의 발과 보는 쪽과 자세. `who`는 쓰지 않는다: 지금 없는 쪽의 사람이다.
    pub fn shade(&self) -> Option<Stand> {
        self.level.floor.as_ref().and_then(|f| f.fort.shade).filter(|_| self.solo())
    }
}

#[cfg(test)]
pub(crate) mod tests;
