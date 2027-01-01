//! 방 1 "내려오는 길"(y 14 → 0). 마감돌이 놓여 처음으로 열린 안의 돌계단이다. 둘이 나란히 걸어 내려온다.
//! 뛰지도 구르지도 않는다. 안쪽 사람과 바깥쪽 사람이 나란하고, 앞선 사람은 기다리듯 느려진다.

use std::sync::LazyLock;

use glam::Vec3;

use super::{AXIS, CRANE, DOWN, LAST, PATIENCE, SPANS, WALL, beside, curve, feet, gone, idle, lane, line, polar, rail, spot};
use crate::camera::{Shot, View, Way};
use crate::castle::Place;
use crate::folk::{Pose, Stand, Who};
use crate::keep::{deck, shell, shut};
use crate::level::{Level, SwitchKind};
use crate::rooms::Bot;
use crate::story::Scene;
use crate::{Event, Input, RADIUS, World, camera};

/// 계단의 반지름과 반폭, 처음과 끝의 각(도). 시계 방향으로 한 바퀴 하고 더 내려온다.
pub const ROUND: f32 = 8.4;
pub const HALF: f32 = 2.4;
pub const ENDS: [f32; 2] = [170.0, -262.0];
pub const HIGH: f32 = 14.0;
/// 첫 층참이 뒤로 이어져 닿는 문의 각. 등 뒤의 눈이 이 층참 위에 선다.
pub const GATE: f32 = 214.0;
/// 식구들이 있는 창의 각과 그 앞의 평평한 길이: 너새(북탑 쪽), 그렝이(해 쪽), 볕뉘, 서기(마을 쪽)의 차례다.
pub const STOPS: [f32; 4] = [86.0, -26.5, -94.0, -184.0];
const FLAT: f32 = 3.0;
/// 아래 문의 각과 반폭(도).
pub const DOOR: [f32; 2] = [86.0, 7.0];
/// 걷는 빠르기와, 외침이 떠 있는 동안의 빠르기(m/s). 달리는 사람은 12이다.
pub const WALK: f32 = 4.4;
pub const SLOW: f32 = 2.0;
const RUN: f32 = 12.0;
/// 이보다 앞서면 느려진다. 이보다 가까우면 한 화면이고, 뒤의 것보다 멀어지면 나눈다.
const LEAD: f32 = 3.0;
pub(super) const APART: [f32; 2] = [5.0, 6.5];
/// 문 앞에 온 것으로 치는 거리.
const NEAR: f32 = 3.0;

/// 볕뉘가 무릎 꿇은 자리와, 내민 손목까지와 버팀의 발까지의 거리(`folk::duo`의 값이다). 손목은 버팀의 왼쪽이라 몸은 그만큼 비켜 선다.
const KNEEL: [f32; 2] = [10.3, -7.0];
const REACH: [f32; 3] = [0.88, 1.27, 0.12];
/// 손을 내민 뒤의 틱: 부목이 대어진다, 다 매었다. 고개를 숙이고 있는 틱.
pub const SPLINT: u32 = 40;
pub const BOUND: u32 = 150;
pub const BOW: u32 = 50;
/// 이만큼 가까우면 손을 내밀거나 고개를 숙일 수 있다.
const BESIDE: f32 = 4.6;
/// 손을 내미는 자리까지 걷는 빠르기(m/틱)와, 막혀도 이때는 가 있는 틱.
const STEP: f32 = 0.06;
const LED: u32 = 90;
/// 혼자일 때 짝이 창가에서 제 몫을 하는 동안 기다리듯 걷는 빠르기(m/s).
const LINGER: f32 = 0.6;
/// 계단을 다 내려와 꼭대기의 돌을 올려다보는 틱과, 눈이 도로 내려오는 틱.
pub const LOOK: u32 = 150;
const LOWER: u32 = 50;

/// 눈이 축에서 이보다 멀어지지 않는다. 벽기둥의 낯이 그 밖이다.
const EYE: f32 = 9.5;
/// 겨눈 거리에 곱해 바라보는 곳을 올린다.
const TILT: f32 = 0.12;

/// `Event::Cue`의 번호. 이 방의 것은 16부터다: 먼 종, 아래 문이 열린다.
pub const BELL: u8 = 16;
pub const OPEN: u8 = 17;

#[derive(Clone, Default, Debug)]
pub struct Works {
    /// 한 사람만 문 앞에 선 틱.
    waited: u32,
    /// 문이 열리기 시작한 뒤의 틱.
    pub open: u32,
    /// 버팀은 볕뉘에게, 매듭은 서기에게 걸어가기 시작한 뒤의 틱. 그것이 사람인지 혼자일 때의 짝인지.
    led: [u32; 2],
    played: [bool; 2],
    /// 버팀이 손을 맡긴 뒤의 틱.
    pub bound: u32,
    /// 매듭이 고개를 숙이기 시작한 뒤의 틱.
    pub bow: u32,
    /// 꼭대기의 돌을 올려다보기 시작한 뒤의 틱.
    pub look: u32,
}

/// 두 사람이 창가에서 손으로 하는 일.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Gesture {
    /// 1P가 굳은 손을 맡긴다. 손목이 놓일 자리다.
    Lend(Vec3),
    Bow,
}

/// 계단의 각 `a`(170..-262)에서의 높이.
pub fn fall(a: f32) -> f32 {
    let far = |from: f32, to: f32| (from - to).to_radians() * ROUND;
    let grade = HIGH / (far(ENDS[0], ENDS[1]) - FLAT * 4.0);
    let flat: f32 = STOPS.iter().map(|&s| (far(ENDS[0], a) - (far(ENDS[0], s) - FLAT / 2.0)).clamp(0.0, FLAT)).sum();
    HIGH - (far(ENDS[0], a) - flat) * grade
}

/// 끝에서 문 쪽으로 굽는 길까지.
pub static ROAD: LazyLock<Vec<Vec3>> = LazyLock::new(|| {
    let round = (0..=144).map(|k| { let a = ENDS[0] + (ENDS[1] - ENDS[0]) * k as f32 / 144.0; spot(DOWN, ROUND, a, fall(a)) });
    round.chain(curve(&[(ROUND, 98.0), (9.0, 91.5), (10.2, 87.5), (10.9, DOOR[0])].map(|(r, a)| spot(DOWN, r, a, 0.0)), 4).into_iter().skip(1)).collect()
});

/// 첫 층참의 문에서 계단이 끝나는 데까지. 바닥과 난간이 이것을 따른다.
pub static STEPS: LazyLock<Vec<Vec3>> = LazyLock::new(|| {
    let landing = (0..12).map(|k| spot(DOWN, ROUND, GATE - (GATE - ENDS[0]) * k as f32 / 12.0, HIGH));
    landing.chain(ROAD[..=144].iter().copied()).collect()
});

pub static LINES: LazyLock<[[Vec<Vec3>; 2]; 2]> = LazyLock::new(|| [line(ROAD.clone()), line(ROAD.clone())]);

pub fn enter() -> (Vec3, Vec3) {
    crate::keep::begin(&ROAD)
}

pub(super) fn camp() -> Vec3 {
    spot(DOWN, ROUND, 160.0, fall(160.0))
}

pub(super) fn lantern() -> Vec3 {
    spot(DOWN, 11.1, 160.0, fall(160.0))
}

/// 아래 문의 밑.
pub fn door() -> Vec3 {
    spot(DOWN, WALL[0], DOOR[0], 0.0)
}

pub(super) fn view() -> View {
    View::Chase { way: Way::Road(&ROAD), shot: Shot { back: 5.8, up: 2.8, ahead: 5.0, aim: 0.5, lens: 62.0, solid: false } }
}

/// 벽을 더듬어 다가가는 대신, 이 방의 눈은 벽에서 안쪽으로 떨어져 선다. 둘이 함께 보는 화면(`joint`)은 창가의 얼굴이 상태판 밑으로 내려오게 조금 위를 본다.
pub(crate) fn indoors(pose: camera::Pose, joint: bool) -> camera::Pose {
    let camera::Pose { eye, target, .. } = pose;
    if super::room_of(eye) != DOWN {
        return pose;
    }
    let c = AXIS[DOWN].with_y(eye.y);
    camera::Pose { eye: c + (eye - c).clamp_length_max(EYE), target: target + Vec3::Y * eye.distance(target) * if joint { TILT } else { 0.0 }, ..pose }
}

pub(crate) fn level(l: &mut Level) {
    let c = AXIS[DOWN];
    shell(l, c, WALL, [-1.0, super::TOP], &[]);
    l.disc(c, WALL[1], 0.0, 1.0);
    lane(l, &STEPS, HALF);
    // 계단은 벽까지 닿는다. 창가의 턱이 거기 있다.
    lane(l, &beside(&STEPS, 11.15 - ROUND), 0.4);
    rail(l, &beside(&STEPS, -HALF), 0.9);
    shut(l, (spot(DOWN, ROUND, GATE + 6.0, HIGH), (STEPS[1] - STEPS[0]).normalize()), HALF);
    // 둥근 천장. 화면이 그 너머로 넘어가지 않게 한다.
    for ([low, high], y) in [([9.4, WALL[1]], 16.9), ([6.0, 9.4], 17.6), ([0.3, 6.0], 19.1)] {
        deck(l, c, [low, high], [0.0, 360.0], y);
    }
    for group in [super::HUNG, super::SEATED, super::SET] {
        // 켜진 것으로 이어 하는 자리를 안다. 손으로 켜는 것이 아니다.
        l.switch(SwitchKind::Landing, group, AXIS[CRANE] + Vec3::Y * (super::DECK + 1.0));
    }
    l.switch(SwitchKind::Landing, LAST, door() + Vec3::Y);
    let [west, east] = SPANS[DOWN];
    l.shot(Vec3::new(west - 1.0, -12.0, -20.0), Vec3::new(east + 1.0, 40.0, 20.0), view());
}

/// 볕뉘의 발과 보는 쪽. 내려오는 사람을 마주 본다.
fn kneeling() -> (Vec3, Vec3) {
    let a = STOPS[2] + KNEEL[1];
    let feet = spot(DOWN, KNEEL[0], a, fall(a));
    (feet, (spot(DOWN, KNEEL[0], a + 9.0, feet.y) - feet).normalize())
}

/// 버팀이 손을 맡기는 발자리와 보는 쪽, 그 왼 손목의 자리.
fn lending() -> (Vec3, Vec3, Vec3) {
    let (knelt, out) = kneeling();
    let [wrist, feet, aside] = REACH;
    (knelt + out * feet - out.cross(Vec3::Y) * aside, -out, knelt + out * wrist + Vec3::Y * 1.13)
}

/// 서기의 발. 마을 쪽 창가다.
fn sipping() -> Vec3 {
    spot(DOWN, 10.7, STOPS[3] - 4.0, fall(STOPS[3]))
}

/// 매듭이 고개를 숙이는 발자리와 보는 쪽. 서기의 곁에서 벽 쪽으로 돌아서야 숙인 것이 등 뒤의 화면에 보인다.
fn bowing() -> (Vec3, Vec3) {
    let a = STOPS[3] - 4.0;
    let feet = spot(DOWN, 8.9, a, fall(a));
    (feet, (sipping() - feet).with_y(0.0).normalize())
}

/// 아래 문의 장여와, 창가의 식구들. 길에서 비켜난 턱에 있다.
pub(super) fn stands(since: u32) -> Vec<Stand> {
    // 창턱에 걸터앉은 둘은 방의 가운데를 본다.
    let sit = |who: Who, r: f32, a: f32| {
        let feet = spot(DOWN, r, a, fall(a));
        Stand { who, feet, facing: (AXIS[DOWN] - feet).with_y(0.0).normalize(), pose: Pose::Sit, since }
    };
    let (knelt, out) = kneeling();
    let door = spot(DOWN, 10.3, 99.0, 0.0);
    vec![
        sit(Who::Neosae, 10.72, STOPS[0]),
        sit(Who::Greng, 10.45, STOPS[1]),
        Stand { who: Who::Byeotnwi, feet: knelt, facing: out, pose: Pose::Kneel, since },
        Stand { who: Who::Seogi, feet: sipping(), facing: (spot(DOWN, 9.0, STOPS[3] + 16.0, sipping().y) - sipping()).normalize(), pose: Pose::Cup, since },
        Stand { who: Who::Jangyeo, feet: door, facing: (spot(DOWN, ROUND, 98.0, 0.0) - door).normalize(), pose: Pose::Rest, since },
    ]
}

/// 볕뉘에게 손을 내밀거나(1P) 서기에게 고개를 숙일(2P) 수 있는 자리인지. 하지 않고 지나가도 된다.
fn asked(w: &World, i: usize, feet: Vec3) -> bool {
    let heard = i == 0 || w.told.contains(&Scene::Sight(Place::Summit, 1));
    let at = if i == 0 { lending().2 } else { sipping() };
    heard && w.talk.is_none() && super::floor(w).summit.stair.led[i] == 0 && at.distance(feet) < BESIDE
}

fn begin(w: &mut World, i: usize) {
    let played = w.players[i].is_some();
    let works = &mut w.level.floor_mut().summit.stair;
    (works.led[i], works.played[i]) = (1, played);
}

/// 이 방에서 `i`가 원소 단추를 눌렀다.
pub(super) fn press(w: &mut World, i: usize) {
    if calls(w, i).is_some() {
        begin(w, i);
    }
}

/// 이 방에서 `i`가 눌러야 하는 것과 그 그림이 뜰 자리.
pub(super) fn calls(w: &World, i: usize) -> Option<(Vec3, super::hoist::Press)> {
    let p = w.players[i].as_ref().filter(|p| p.active())?;
    // 벽 쪽에 있는 식구의 얼굴을 덮지 않게 난간 쪽으로 비켜 뜬다.
    let inward = (AXIS[DOWN] - feet(p)).with_y(0.0).normalize_or_zero();
    asked(w, i, feet(p)).then(|| (feet(p) + Vec3::Y * 2.3 + inward * 0.6, super::hoist::Press::Tap))
}

/// 저절로 하는 사람은 그림을 잠깐 읽고 누른다.
pub(super) fn bot(b: &Bot) -> Option<Input> {
    calls(b.w, b.i).filter(|_| b.w.tick % 60 < 2).map(|_| Input { spell: !b.p.held.spell, ..Input::default() })
}

/// `i`가 지금 손으로 하는 일. 혼자일 때의 짝도 한다.
pub fn gesture(w: &World, i: usize) -> Option<Gesture> {
    let works = &w.level.floor.as_ref().filter(|f| f.place == Place::Summit)?.summit.stair;
    match i {
        0 => (1..BOUND).contains(&works.bound).then(|| Gesture::Lend(lending().2)),
        _ => (1..BOW).contains(&works.bow).then_some(Gesture::Bow),
    }
}

/// 몸짓을 하느라 제자리에 선 사람인지.
fn busy(works: &Works, i: usize) -> bool {
    works.led[i] > 0 && [works.bound < BOUND, works.bow < BOW][i]
}

/// 볕뉘와 서기의 창에서 하는 일을 한 틱 잇는다.
fn tend(w: &mut World) {
    let solo = w.solo();
    for i in 0..2 {
        // 혼자면 짝이 스스로 한다.
        let shadow = super::floor(w).summit.shadow.filter(|_| solo);
        if w.players[i].is_none() && !busy(&super::floor(w).summit.stair, i) && shadow.is_some_and(|feet| asked(w, i, feet)) {
            begin(w, i);
        }
        if !busy(&super::floor(w).summit.stair, i) {
            continue;
        }
        let (spot, way) = if i == 0 { (lending().0, lending().1) } else { bowing() };
        let works = &mut w.level.floor_mut().summit.stair;
        let played = w.players[i].is_some();
        let p = w.players[i].as_mut().filter(|p| p.active());
        let count = if i == 0 { &mut works.bound } else { &mut works.bow };
        let Some(at) = p.as_deref().map(feet).or(shadow).filter(|_| works.played[i] == played) else {
            // 하던 사람이 나갔거나, 짝이 하던 것을 들어온 사람이 이어받았다. 처음부터 다시 묻는다.
            (works.led[i], *count) = (0, 0);
            continue;
        };
        // 식구의 앞까지 몇 걸음을 걸어간다.
        let off = (spot - at).with_y(0.0);
        works.led[i] += 1;
        let there = off.length() < 0.06 || works.led[i] > LED;
        *count += u32::from(there);
        if let Some(p) = p {
            let by = if there { off } else { off.clamp_length_max(STEP) };
            let [r, a] = polar(DOWN, p.pos + by);
            // 난간 안의 각을 계단이 도는 대로 센다.
            p.pos = super::spot(DOWN, r, a, fall(a - 360.0) + RADIUS);
            p.facing = if there { way } else { by.normalize() };
            p.vel = if there { Vec3::ZERO } else { by * 60.0 };
        }
    }
    // 들은 대로 마시고, 손을 맡으면 맨다.
    let works = &super::floor(w).summit.stair;
    let binding = (1..BOUND).contains(&works.bound);
    let sips = w.told.contains(&Scene::Sight(Place::Summit, 1));
    let tick = w.tick;
    for s in &mut w.folk {
        let pose = match s.who {
            Who::Byeotnwi => if binding { Pose::Bind } else { Pose::Kneel },
            Who::Seogi => if sips { Pose::Sip } else { Pose::Cup },
            _ => continue,
        };
        if s.pose != pose {
            (s.pose, s.since) = (pose, tick);
        }
    }
}

/// 계단이 끝난 데의 맞은편, 테 속의 돌이 들여다보이게 가운데에 가까운 데에서, 다 내려온 사람들을 보던 눈이 꼭대기의 돌로 고개를 든다. `back`이면 도로 내린다.
fn upward(back: bool) -> View {
    let eye = spot(DOWN, 4.6, -82.0, 0.5);
    let ahead = (AXIS[DOWN] - eye).with_y(0.0).normalize();
    let rise = if back { [2.9, 0.25] } else { [0.25, 2.9] };
    View::Rail { run: [Vec3::ZERO; 2], eye: [eye; 2], look: rise.map(|rise| eye + (ahead + Vec3::Y * rise) * 10.0), lens: 54.0 }
}

/// `i`가 걷는 빠르기의 몫.
pub(super) fn pace(w: &World, i: usize) -> Option<f32> {
    let p = w.players[i].as_ref().filter(|p| super::room_of(p.pos) == DOWN)?;
    let works = &super::floor(w).summit.stair;
    // 손을 맡기거나 고개를 숙이거나 꼭대기를 올려다보는 동안은 선다.
    if busy(works, i) || w.revealing() && (1..=LOOK).contains(&works.look) {
        return Some(0.0);
    }
    let far = |p: &crate::Player| gone(&ROAD, feet(p));
    let lingers = w.solo() && busy(works, 1 - i);
    // 안쪽과 바깥쪽이 나란하게, 바닥에서는 그대로 걷는다.
    let round = if feet(p).y > 0.1 { polar(DOWN, p.pos)[0] / ROUND } else { 1.0 };
    let wait = w.players[1 - i].as_ref().filter(|m| !idle(m)).map_or(1.0, |m| if far(p) - far(m) > LEAD { 0.5 } else { 1.0 });
    // 누를 것이 떠 있는 동안에도 읽고 누를 틈이 있게 천천히 걷는다.
    let speed = if lingers { LINGER } else if w.call().is_some() || asked(w, i, feet(p)) { SLOW } else { WALK };
    Some(speed / RUN * round * wait)
}

pub(crate) fn step(w: &mut World) {
    tend(w);
    // 다 내려온 사람들이 한 번 위를 본다. 계단에서 쉬는 짝은 기다리지 않는다. 흔들림이 적은 설정에서는 화면을 두고 돌만 반짝인다.
    let low = |p: &crate::Player| feet(p).y < 0.03;
    let down = w.players.iter().flatten().any(low) && w.players.iter().flatten().all(|p| low(p) || idle(p));
    let works = &super::floor(w).summit.stair;
    let look = works.look;
    if look > 0 || works.open == 0 && down {
        // 발이 묶인 사람들이 화면 밑으로 벗어나도 꼭대기까지 고개를 든다.
        let turn = match look { 0 => Some((false, LOOK)), LOOK => Some((true, LOWER)), _ => None };
        if let Some((back, ticks)) = turn.filter(|_| !w.calm) {
            w.reveal = Some((upward(back), 0, [ticks, ticks + 1]));
        }
        w.level.floor_mut().summit.stair.look += 1;
    }
    let people: Vec<(bool, bool)> = w.players.iter().flatten().map(|p| (feet(p).distance(door()) < NEAR && p.active(), idle(p))).collect();
    let here = people.iter().any(|p| p.0) && people.iter().all(|p| p.0 || p.1);
    let all = people.iter().all(|p| p.0);
    // 올려다보고 눈이 제자리로 내려올 때까지 문도 기다린다.
    let gazing = (1..LOOK + LOWER).contains(&super::floor(w).summit.stair.look);
    let works = &mut w.level.floor_mut().summit.stair;
    works.waited = if here { works.waited + 1 } else { 0 };
    if works.open == 0 && !gazing && (all || works.waited > PATIENCE) {
        works.open = 1;
        // 다시 온 사람도 이 한마디는 듣는다.
        super::tale::again(w, super::tale::END);
        return;
    }
    if works.open > 0 {
        works.open += 1;
        match works.open {
            2 => w.notify(Event::Cue(OPEN), door() + Vec3::Y * 1.5),
            80 => w.level.switches.iter_mut().filter(|s| s.group == LAST).for_each(|s| s.on_until = u32::MAX),
            _ => {}
        }
    }
    // 혼자면 짝이 곁에서 나란히 내려온다. 창가에 앉은 식구의 손을 지나지 않게 되도록 난간 쪽이다.
    if let Some(p) = w.players.iter().flatten().next().filter(|_| w.solo()) {
        let (at, [r, a]) = (feet(p), polar(DOWN, p.pos));
        let facing = Way::Road(&ROAD).dir(at, p.facing);
        let to = if at.y > 0.1 { spot(DOWN, if r > ROUND - 0.5 { r - 1.7 } else { r + 1.7 }, a, at.y) } else { at + facing.cross(Vec3::Y) * 1.5 };
        let moving = p.speed() > 0.5;
        let mate = usize::from(w.players[0].is_some());
        let tending = busy(&super::floor(w).summit.stair, mate);
        let (to, facing) = match mate {
            0 if tending => (lending().0, lending().1),
            1 if tending => bowing(),
            _ => (to, facing),
        };
        let moving = moving && !tending;
        super::mate(w, to, facing, if moving { Pose::Walk } else { Pose::Rest });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [&[usize]; 3] = [&[0], &[1], &[0, 1]];

    fn landing(players: &[usize]) -> World {
        let mut w = World::new(Level::of(Place::Summit));
        w.story = true;
        let floor = w.level.floor_mut();
        floor.camp = Some(3);
        floor.visited[0] = true;
        w.level.switches.iter_mut().filter(|s| s.group != LAST).for_each(|s| s.on_until = u32::MAX);
        players.iter().for_each(|&i| w.join(i));
        w
    }

    /// 손을 맡기고, 고개를 숙이고, 다 내려와 위를 본다. 혼자면 짝의 몫은 짝이 한다.
    #[test]
    fn hands_and_bows_on_the_way_down() {
        for players in ALL {
            let (mut w, mut eyes) = (landing(players), 0);
            for _ in 0..60 * 90 {
                w.step([w.bot(0), w.bot(1)]);
                eyes += u32::from(w.revealing());
                if w.finished.is_some() {
                    break;
                }
            }
            let works = &super::super::floor(&w).summit.stair;
            assert!(works.bound >= BOUND && works.bow >= BOW && works.look >= LOOK && eyes >= LOOK - 1, "{players:?} {works:?} {eyes}");
            assert!(w.finished.is_some(), "{players:?}");
        }
    }

    /// 아무것도 누르지 않고 앞으로만 밀어도 끝까지 내려온다. 두 사람이면 손도 고개도 그냥 지나친다.
    #[test]
    fn walking_past_them_is_allowed() {
        let mut w = landing(&[0, 1]);
        for t in 0..60 * 120 {
            w.step([Input { jump: t % 40 == 0 && w.talk.is_some(), ..AHEAD }; 2]);
            if w.finished.is_some() {
                break;
            }
        }
        let works = &super::super::floor(&w).summit.stair;
        assert!(w.finished.is_some() && works.bound == 0 && works.bow == 0, "{works:?}");
    }

    /// 이 방의 눈은 벽 가까이 선 사람을 볼 때도 벽 안쪽에 있다.
    #[test]
    fn the_eye_stays_indoors() {
        let mut w = landing(&[0, 1]);
        for _ in 0..60 * 40 {
            w.step([w.bot(0), w.bot(1)]);
            if w.talk.is_none() && w.finished.is_none() {
                for eye in w.cameras.map(|c| c.eye()).into_iter().filter(|e| super::super::room_of(*e) == DOWN) {
                    assert!(polar(DOWN, eye)[0] < EYE + 0.01, "{eye}");
                }
            }
        }
    }

    const AHEAD: Input = Input { stick: glam::Vec2::Y, ..Input::IDLE };

    /// 앞으로만 걸어도 저마다의 그림이 읽고 누를 만큼 떠 있다.
    #[test]
    fn the_pictures_stay_long_enough() {
        for players in ALL {
            let (mut w, mut shown) = (landing(players), [0; 2]);
            for t in 0..60 * 60 {
                w.step([Input { jump: t % 40 == 0 && w.talk.is_some(), ..AHEAD }; 2]);
                (0..2).for_each(|i| shown[i] += u32::from(calls(&w, i).is_some()));
            }
            assert!(players.iter().all(|&i| shown[i] >= 90), "{players:?} {shown:?}");
        }
    }

    /// 짝의 손을 매는 동안 들어온 사람은 끌려가지 않고 제 손을 새로 내민다.
    #[test]
    fn a_newcomer_is_not_seized() {
        for after in [20, 60, 100, 140] {
            let mut w = landing(&[1]);
            let mut t = 0;
            while super::super::floor(&w).summit.stair.led[0] < after {
                w.step([Input::IDLE, AHEAD]);
                t += 1;
                assert!(t < 60 * 30);
            }
            w.join(0);
            for _ in 0..60 {
                let was = w.players[0].as_ref().unwrap().pos;
                w.step([Input::IDLE, AHEAD]);
                let p = w.players[0].as_ref().unwrap();
                assert!(p.pos.distance(was) < 0.2, "{after} {}", p.pos.distance(was));
            }
            assert!(!busy(&super::super::floor(&w).summit.stair, 0), "{after}");
        }
    }

    /// 짝이 계단에서 쉬어도 내려온 사람은 꼭대기를 올려다본다.
    #[test]
    fn a_resting_partner_does_not_take_the_last_look() {
        for idler in 0..2 {
            let mut w = landing(&[0, 1]);
            for t in 0..60 * 60 {
                let mut input = [Input { jump: t % 40 == 0 && w.talk.is_some(), ..AHEAD }; 2];
                if t > 300 {
                    input[idler] = Input::IDLE;
                }
                w.step(input);
                if w.finished.is_some() {
                    break;
                }
            }
            let works = &super::super::floor(&w).summit.stair;
            assert!(w.finished.is_some() && works.look >= LOOK, "{idler} {works:?}");
        }
    }
}
