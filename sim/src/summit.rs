//! 끝 층 "남탑 꼭대기". 설계는 `docs/REMAKE.md` 9장과 `target/work/f6/PLAN.md`이다. 우물 마당의 다섯째 발코니에서 든다.
//!
//! 짓다 만 여덟모 탑 하나의 밖과 안이다. 바깥의 비계로 한 바퀴를 올라 마감돌을 놓고, 그 돌이 연 안의 돌계단으로 내려온다.
//! 각은 `belfry`와 같다: 동쪽이 0도이고 북쪽으로 잰다(도). 높이 0은 여덟모의 발치이고 성에서는 `RISE`다.
//!
//! 여기에는 두 방이 함께 쓰는 것만 둔다. 방의 상자, 길, 이정표, 장치는 저마다의 파일에 있다.

use glam::Vec3;

use crate::camera::{Shot, View, Way, nearest};
use crate::castle::{Floor, Place};
use crate::folk::Pose;
use crate::glass::{camp, on_level, resting};
use crate::keep::around;
use crate::level::Level;
use crate::rooms::Bot;
use crate::story::Scene;
use crate::{Input, Player, RADIUS, World};

pub(crate) use crate::glass::{PATIENCE, curve, lane, line, rail};
pub use crate::glass::beside;

pub mod crane;
pub mod hoist;
pub mod ramp;
pub mod stair;
pub mod tale;

pub const SPANS: [[f32; 2]; 2] = [[0.0, 44.0], [86.0, 116.0]];
/// 탑의 축. 두 방의 탑은 같은 탑이다.
pub const AXIS: [Vec3; 2] = [Vec3::new(22.0, 0.0, 0.0), Vec3::new(101.0, 0.0, 0.0)];
/// 방의 0이 성에서 얼마나 높은지. 바깥을 그릴 때만 쓴다.
pub const RISE: f32 = 130.0;
pub const CRANE: usize = 0;
pub const DOWN: usize = 1;

/// 스위치의 묶음. 도르래를 걸었다, 돌이 테 위에 멎었다, 놓였다, 아래 문이 열렸다.
pub const HUNG: usize = 0;
pub const SEATED: usize = 1;
pub const SET: usize = 2;
pub const LAST: usize = 3;

/// 여덟모의 벽의 안쪽과 바깥쪽, 벽의 윗변, 마루의 높이.
pub const WALL: [f32; 2] = [11.4, 12.9];
pub const TOP: f32 = 16.0;
pub const DECK: f32 = 20.0;
/// 디딘 데보다 이만큼 떨어지면 받는다. 벽 위의 마루에서는 둥근 천장에 묻히지 않게 바로 받는다.
pub const CATCH: [f32; 2] = [2.5, 1.0];
/// 이름이 다 올라갈 때까지 빈 밧줄을 비추는 틱.
pub const CREDITS: u32 = 1800;

/// `Floor::summit`에 놓인다. 저장하지 않으므로 이정표와 켜진 스위치에서 되살릴 수 있어야 한다.
#[derive(Clone, Default, Debug)]
pub struct Works {
    pub hoist: hoist::Works,
    pub stair: stair::Works,
    /// 그림자가 서 있던 데. 건너뛰지 않고 걸어간다.
    shadow: Option<Vec3>,
}

pub fn spot(room: usize, r: f32, a: f32, y: f32) -> Vec3 {
    AXIS[room] + around(r, a, y)
}

/// `p`가 축에서 떨어진 반지름과 각(0..360).
pub fn polar(room: usize, p: Vec3) -> [f32; 2] {
    let off = p - AXIS[room];
    [off.with_y(0.0).length(), (-off.z.atan2(off.x)).to_degrees().rem_euclid(360.0)]
}

pub(crate) fn feet(p: &Player) -> Vec3 {
    p.pos - Vec3::Y * RADIUS
}

/// 이정표의 차례는 저장되므로 늘리거나 옮기지 않는다: 들머리, 둘째 부러진 단, 마루, 첫 층참.
fn camps() -> [Vec3; 4] {
    let [entry, tier] = ramp::camps();
    [entry, tier, crane::CAMP, stair::camp()]
}

pub(crate) fn level() -> Level {
    let mut l = Level::rooms(Place::Summit, &SPANS, SPANS[DOWN][1]);
    l.passage([crane::out(), stair::enter()], None, None);
    ramp::level(&mut l);
    crane::level(&mut l);
    stair::level(&mut l);
    let floor = l.floor_mut();
    floor.camps = camps().map(camp).into();
    floor.camp = Some(0);
    floor.last = Some(LAST);
    l
}

/// 이정표마다 등이 선 자리. 길을 막지 않게 옆에 세운다.
pub fn shrine(n: usize, at: Vec3) -> Vec3 {
    [spot(CRANE, 13.4, 218.0, 0.0), spot(CRANE, ramp::SHRINE[0], ramp::SHRINE[1], ramp::TIERS[1]), spot(CRANE, 9.7, 305.5, DECK), stair::lantern()].get(n).copied().unwrap_or(at)
}

/// 확인용. 다섯 층을 지나 이름을 알고 등을 바꿔 찬 두 사람으로 이 층을 바로 연다.
pub fn climb(w: &mut World) {
    w.party.cleared.extend(crate::well::LEAVES);
    w.told.extend((0..4).map(Scene::Cellar));
}

/// 확인용. 마감돌까지 놓고 등을 끈 다음으로 친다.
pub fn set(w: &mut World) {
    w.level.switches.iter_mut().filter(|s| s.group != LAST).for_each(|s| s.on_until = u32::MAX);
    w.told.push(Scene::Enter(Place::Summit));
}

/// 떨어진 사람을 받고, 사람들이 있는 방의 장치를 움직인다.
pub(crate) fn step(w: &mut World) {
    let solo = w.solo();
    w.level.floor_mut().fort.shade = None;
    for p in w.players.iter_mut().flatten().filter(|p| p.active() && p.ground.is_none()) {
        let high = p.stood > TOP && polar(CRANE, p.pos)[0] < WALL[1] + 1.0;
        if p.pos.y - RADIUS < p.stood - CATCH[usize::from(high)] {
            p.catch(solo);
        }
    }
    // 놓인 다음의 일은 방을 옮겨도 이어진다. 종이 계단에서도 울린다.
    hoist::step(w);
    ramp::step(w);
    if w.room() == Some(DOWN) {
        stair::step(w);
    }
    tale::step(w);
}

/// 놓는 단추는 원소가 아니라 늘 이 층의 장치의 것이다.
pub(crate) fn deed(w: &mut World, i: usize, deed: crate::works::Deed) -> bool {
    deed == crate::works::Deed::Spell && { if w.room() == Some(DOWN) { stair::press(w, i) } else { hoist::press(w, i) }; true }
}

/// `i`가 지금 눌러야 하는 것과 그 그림이 뜰 자리. 단추를 받는 방이 정한다.
pub fn calls(w: &World, i: usize) -> Option<(Vec3, hoist::Press)> {
    if w.place() != Place::Summit {
        return None;
    }
    if w.room() == Some(DOWN) { stair::calls(w, i) } else { hoist::calls(w, i) }
}

/// 지금의 길. 1P가 첫 것을, 2P가 다음 것을 간다. 혼자여도 제 길이다.
pub fn roads(level: &Level, room: usize) -> &'static [[Vec<Vec3>; 2]; 2] {
    let on = |group: usize| level.group_on(group, 1);
    match room {
        DOWN => &stair::LINES,
        _ if on(SET) => &crane::HOME,
        _ if on(SEATED) => &crane::CLOSE,
        _ => &crane::LINES,
    }
}

fn room_of(p: Vec3) -> usize {
    usize::from(p.x > (SPANS[0][1] + SPANS[1][0]) / 2.0)
}

fn own(w: &World, i: usize, p: Vec3) -> &'static [Vec3] {
    &roads(&w.level, room_of(p))[i][0]
}

/// 길을 따라가는 쪽. 길에서 멀리 벗어났으면 먼저 길로 돌아간다.
fn onward(road: &'static [Vec3], feet: Vec3, now: Vec3) -> Vec3 {
    let (far, at) = on_level(road, feet);
    let off = (at - feet).with_y(0.0);
    // 길의 끝을 지나쳤으면 돌아선다.
    let dir = if at == road[road.len() - 1] && off.length() > 0.3 { off.normalize() } else { Way::Road(road).dir(feet, now) };
    let astray = if off.length() > 1.2 { ((far - 1.2) / 1.8).clamp(0.0, 1.0) } else { 0.0 };
    (off * astray + dir * 4.0 * (1.0 - astray)).try_normalize().unwrap_or(dir)
}

/// `p`에서 깨어난 사람이 볼 쪽.
pub(crate) fn ahead(level: &Level, p: Vec3) -> Vec3 {
    Way::Road(&roads(level, room_of(p))[0][0]).dir(p, Vec3::X)
}

/// 걷는 사람의 등 뒤.
const CHASE: Shot = Shot { back: 7.0, up: 3.0, ahead: 5.0, aim: 1.0, lens: 62.0, solid: true };

/// `i`의 화면. 구역은 사람의 자리만 보지만 여기서는 돌의 높이와 장치의 때도 화면을 바꾼다.
pub(crate) fn shot(w: &World, i: usize) -> Option<View> {
    if w.place() != Place::Summit {
        return None;
    }
    let p = w.players[i].as_ref()?;
    // 방울에 싸인 사람은 돌아갈 자리에 있는 것으로 본다.
    let at = if p.active() { feet(p) } else { p.safe };
    if room_of(at) == DOWN {
        return Some(stair::view());
    }
    hoist::view(w, i).or(Some(View::Chase { way: Way::Road(own(w, i, at)), shot: CHASE }))
}

/// 둘이 한 화면을 보는 때: 저마다 제 물레나 줄 앞에 섰거나, 계단을 가까이 내려온다.
pub(crate) fn shared(w: &World) -> Option<View> {
    let [Some(a), Some(b)] = &w.players else { return None };
    if w.place() != Place::Summit {
        return None;
    }
    if room_of(a.pos) == DOWN {
        // 나뉜 뒤에는 조금 더 가까워져야 합친다.
        return (a.pos.distance(b.pos) < if w.one_screen { stair::APART[1] } else { stair::APART[0] }).then(stair::view);
    }
    // 등이 꺼지는 것도 한 화면으로 본다.
    hoist::dimming(w).or_else(|| hoist::view(w, 0).filter(|v| hoist::view(w, 1).as_ref() == Some(v)))
}

/// 스틱의 앞. 따라가는 화면에서는 제 길이 가는 쪽이고, 마루의 멎은 화면에서는 화면의 안쪽이되 줄이 그쪽에 있으면 줄로 향한다.
pub(crate) fn heading(w: &World, i: usize, screen: Vec3) -> Option<Vec3> {
    let p = w.players[i].as_ref()?;
    let at = feet(p);
    let set = w.level.group_on(SET, w.tick);
    if let Some(stone) = hoist::inward(w, i) {
        return Some(stone);
    }
    if room_of(at) == CRANE && !set && hoist::view(w, i).is_some() {
        let goal = (hoist::rope(i) - at).with_y(0.0).normalize_or(screen);
        return Some(if w.level.group_on(SEATED, w.tick) && goal.dot(screen) > 0.5 { goal } else { screen });
    }
    Some(onward(own(w, i, at), at, p.facing))
}

/// 계단을 내려오는 걸음의 몫(0~1). 다른 데서는 없다.
pub(crate) fn pace(w: &World, i: usize) -> Option<f32> {
    (w.place() == Place::Summit).then(|| stair::pace(w, i)).flatten()
}

/// 처음부터 끝까지 가는 자동 입력. 장치 앞이 아니면 제 길을 따라간다.
pub(crate) fn bot(w: &World, i: usize) -> Input {
    let Some(p) = &w.players[i] else { return Input::default() };
    let b = Bot::new(w, i, p);
    if let Some(input) = hoist::bot(&b).or_else(|| (b.w.room() == Some(DOWN)).then(|| stair::bot(&b)).flatten()) {
        return input;
    }
    let (road, at) = (own(w, i, b.feet()), b.feet());
    // 길이 끝나면 선다.
    if road[road.len() - 1].distance(at) < 0.8 {
        return Input::default();
    }
    let dir = onward(road, at, p.facing);
    // 한 길을 함께 가는 동안은 옆으로 비켜서 간다.
    let apart = if room_of(at) == DOWN || at.y < DECK - 0.2 { b.lane * 0.7 } else { return b.walk(p.pos + dir * 8.0) };
    let off = apart - (at - nearest(road, at).1).dot(dir.cross(Vec3::Y));
    b.walk(p.pos + (dir + dir.cross(Vec3::Y) * (off * 0.3).clamp(-0.3, 0.3)) * 8.0)
}

/// 아직 꺼지지 않은 등의 발. 이 층의 등은 아침에도 켜져 있고, 돌이 놓이면 모두 꺼진다.
pub fn lamps(room: usize) -> &'static [Vec3] {
    static ALL: std::sync::LazyLock<Vec<Vec3>> = std::sync::LazyLock::new(ramp::lamps);
    if room == CRANE { &ALL } else { &[] }
}

/// 혼자일 때 제 몸으로 함께 있는 짝. 걸음으로 옮겨 간다.
fn mate(w: &mut World, to: Vec3, facing: Vec3, pose: Pose) {
    let was = &mut w.level.floor_mut().summit.shadow;
    let at = was.filter(|at| at.distance(to) < 14.0).map_or(to, |at| at + (to - at).clamp_length_max(0.14));
    let moved = was.is_some_and(|was| was.distance(at) > 0.03);
    *was = Some(at);
    let way = if moved && at.distance(to) > 0.2 { to - at } else { facing };
    crate::keep::shade(w, at, way.with_y(0.0).normalize_or(Vec3::X), if moved { Pose::Walk } else { pose });
}

/// 길을 `s`만큼 간 자리와 가는 쪽.
pub(crate) use crate::steeple::walk;

/// 길 위에서 `road`의 처음부터 `p`의 곁까지의 거리.
pub(crate) fn gone(road: &[Vec3], p: Vec3) -> f32 {
    let (n, near) = nearest(road, p);
    road[..=n].windows(2).map(|p| p[0].distance(p[1])).sum::<f32>() + road[n].distance(near)
}

impl World {
    /// 허리의 `k`번째 등의 밝기. 짝이 덮개를 씌우면 솔기로만 빛이 새고, 마감돌이 놓이면 꺼진다. 다른 데서는 둘이 같다(`lamp`).
    pub fn wick(&self, k: usize) -> f32 {
        let Some(floor) = self.level.floor.as_ref().filter(|f| f.place == Place::Summit) else { return self.lamp() };
        floor.summit.hoist.wick(if self.swapped() { 1 - k } else { k })
    }
}

/// 마음대로 쉬는 사람인지: 가만히 서서 아무것도 누르지 않는다.
fn idle(p: &Player) -> bool {
    let h = &p.held;
    resting(p) && h.stick.length() < 0.3 && !(h.spell || h.jump || h.attack || h.special || h.dash || h.roll)
}

fn floor(w: &World) -> &Floor {
    w.level.floor.as_ref().expect("꼭대기다")
}

#[cfg(test)]
pub(crate) mod tests;
