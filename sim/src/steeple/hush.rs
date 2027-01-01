//! 방 2 "등의 방"(y 0, 아랫길 -2.4). 늙은 일꾼들의 등을 바람을 피해 들여 건 둥근 방이다. 한 사람이 쇠판에 서서 줄을 당기는 동안 짝이 등 밑을 지나고, 가운데 층계에서 위아래를 바꾼다.
//! 두 길과 층계의 자리는 옛 듣는 방(`throne::listen`)의 것이고, 걸음이 널을 놓는 규칙은 `throne::steps`의 것이다. 거기의 노래와 의자는 가져오지 않는다.
//!
//! 늘어진 줄에 걸린 등은 발소리에 흔들린다. 그 밑을 `LOUD`보다 많이 걸으면 덮개 하나가 미끄러지고, 허리의 등이 그 사람을 길의 첫머리로 당긴다. 다치지 않는다.
//! 짝이 없거나 쉬면 그림자가 대신 선다. 둘이 서로 어긋나 아무 일도 안 되면 잠깐 뒤에 줄이 저절로 당겨져, 아무도 갇히지 않는다.

use std::f32::consts::FRAC_PI_2;

use glam::{Quat, Vec3};

use super::{AXIS, HUSH, IN, Lines, PATIENCE, SPANS, cross, curve, east, line, polar, shell, spot};
use crate::camera::{Shot, View, Way};
use crate::folk::Pose;
use crate::keep::tale::call;
use crate::level::{Block, Level, Look, SwitchKind};
use crate::rooms::Bot;
use crate::throne::ferry;
use crate::throne::listen::{self, GAPS, GRATES, LANES, LOW, PIT, TIER, TREAD, UPPER};
use crate::throne::steps::{CELL, Coil, Lane};
use crate::turn::Motion;
use crate::{Event, Input, Player, RADIUS, World};

/// 둥근 벽의 안쪽과 바깥쪽, 그 꼭대기.
pub const WALL: [f32; 2] = [21.9, 22.9];
pub const TALL: f32 = 15.0;
/// 들어오는 문과 나가는 문의 각.
pub const DOORS: [f32; 2] = [151.0, 29.0];
/// 첫 줄을 지난 사람이 쉬는 가운데 층계의 이정표.
const MIDDLE: usize = 6;
/// 다 지난 뒤 볕뉘의 등이 다 감겨 오르는 틱. 그때까지 나가는 문을 열지 않는다.
pub const LIFTED: u32 = 150;
/// 한가운데의 쇠받침에 걸린 볕뉘의 등.
pub const LAMP: Vec3 = Vec3::new(AXIS[HUSH].x, 1.2, AXIS[HUSH].z);
/// 천장에서 하늘빛이 드는 구멍의 반지름.
pub const EYE: f32 = 3.0;

/// 층계에 걸리지 않고 아랫길을 도는 반지름.
const FOOT: f32 = 12.2;

/// 멎지 않은 등 밑을 이만큼(m) 걸으면 덮개가 미끄러진다.
pub const LOUD: f32 = listen::LOUD;
/// 줄이 당겨지는 틱과 풀리는 틱. 반쯤 당겨지면 멎은 것이다.
const PULL: f32 = 14.0;
const SLACK: f32 = 30.0;
/// 그림자가 등 밑을 걷는 빠르기(m/틱).
const TIPTOE: f32 = 0.13;
/// 등을 건 들보의 각과, 그 높이와, 들보의 안쪽 끝의 반지름. 바깥쪽 끝은 벽에 박혔고 안쪽 끝은 지붕에서 쇠줄로 달았다.
pub const FRAMES: [[f32; 3]; 2] = [[134.6, 114.6, 96.2], [81.4, 61.75, 45.6]];
pub const BEAM: f32 = 4.5;
pub const TIP: f32 = 9.6;
/// 짝의 걸음이 눕히는 널의 두께와, 벽에 기대선 각.
pub const THICK: f32 = 0.24;
pub const LEAN: f32 = FRAC_PI_2 * 0.97;
/// 푼 줄의 상자가 묻히는 깊이와, 줄의 높이의 반.
const SUNK: f32 = -200.0;
const ROPE: f32 = 0.55;

/// `Event::Cue`의 번호: 줄이 팽팽해진다, 풀린다, 덮개가 미끄러진다, 다시 덮인다, 볕뉘의 등이 감겨 오른다, 문의 바람막이가 걷힌다, 등끼리 부딪는다.
pub const TAUT: u8 = 56;
pub const LOOSE: u8 = 57;
pub const SLIP: u8 = 58;
pub const COVER: u8 = 59;
pub const WIND_UP: u8 = 60;
pub const UNVEIL: u8 = 61;
pub const CLINK: u8 = 62;
/// 미끄러진 덮개가 제 추에 끌려 다시 덮이는 틱.
pub const BARE: u32 = 100;

/// 이 방의 장치가 기억하는 것.
#[derive(Clone, Default, Debug)]
pub struct Works {
    /// 줄마다 당겨진 만큼(0~1)과 지난 틱의 것.
    pub taut: [f32; 2],
    pub was: [f32; 2],
    /// 사람마다 멎지 않은 등 밑을 걸은 거리.
    pub heard: [f32; 2],
    /// 덮개가 미끄러진 자리와 틱.
    pub slipped: Option<(Vec3, u32)>,
    /// 두 아랫길을 다 지난 뒤의 틱.
    pub over: u32,
    shown: bool,
    /// 한 사람만 제자리에 있은 틱과, 그래서 도움이 나섰는지.
    waited: [u32; 2],
    helped: [bool; 2],
    /// 길을 남기고 누군가 문 앞에 선 틱.
    done_for: u32,
    /// 둘의 놀이에서 대신 나선 그림자의 발. 몸은 혼자일 때만 비치므로 그 불빛만 그린다.
    pub help: Option<Vec3>,
    /// 등 밑에 들기 전에 마지막으로 선 데.
    rest: [Option<Vec3>; 2],
    /// 널이 없는 데를 막은 줄의 상자.
    ropes: [usize; 2],
}

/// 1P는 윗길로 가다 가운데 층계에서 내려가고, 2P는 아랫길로 가다 거기서 올라온다.
pub static LINES: Lines = Lines::new(|| {
    let at = |r: f32, a: f32, y: f32| spot(HUSH, r, a, y);
    let arc = |r: f32, from: f32, to: f32, y: f32| { let n = ((to - from).abs() / 6.0).ceil() as usize; (0..=n).map(move |k| spot(HUSH, r, from + (to - from) * k as f32 / n as f32, y)) };
    // 층계의 옆모습을 그대로 따른다.
    let down = |a: f32| listen::RISE.iter().rev().map(move |&(r, y)| spot(HUSH, r, a, y));
    let door = at(20.9, DOORS[0], 0.0);
    let out = [at(UPPER, 31.5, 0.0), at(20.9, DOORS[1], 0.0)];
    let first = [door, at(UPPER, 147.0, 0.0)].into_iter().chain(arc(UPPER, 141.0, 95.0, 0.0)).chain(down(90.0)).chain([at(TREAD - 1.6, 86.0, LOW)]).chain(arc(TREAD, 80.0, 44.0, LOW)).chain([at(TREAD - 1.2, 39.0, LOW)]).chain(down(36.0).collect::<Vec<_>>().into_iter().rev()).chain(out);
    let second = [door, at(UPPER - 0.4, 147.0, 0.0)].into_iter().chain(down(144.0)).chain([at(TREAD - 1.6, 140.0, LOW)]).chain(arc(TREAD, 134.0, 100.0, LOW)).chain([at(TREAD - 1.4, 94.0, LOW)]).chain(down(90.0).collect::<Vec<_>>().into_iter().rev()).chain([at(UPPER - 0.6, 86.0, 0.0)]).chain(arc(UPPER, 80.0, 38.0, 0.0)).chain(out);
    vec![line(curve(&first.collect::<Vec<_>>(), 3)), line(curve(&second.collect::<Vec<_>>(), 3))]
});

/// 화면이 보는 길. 층계의 꺾인 모퉁이를 비스듬히 질러가서, 둥근 벽에 등을 대고 돌지 않는다.
static VIEWS: Lines = Lines::new(|| {
    [
        &[(20.9, 151.0), (19.0, 142.0), (18.8, 122.0), (17.6, 106.0), (15.6, 91.0), (13.5, 75.0), (13.4, 52.0), (16.6, 39.0), (20.9, 29.0)],
        &[(20.9, 151.0), (17.6, 143.0), (13.6, 130.0), (13.0, 112.0), (14.6, 94.0), (18.4, 79.0), (19.4, 58.0), (19.4, 40.0), (20.9, 29.0)],
    ].map(|spots: &[(f32, f32); 9]| line(curve(&spots.map(|(r, a)| spot(HUSH, r, a, 0.0)), 4))).into()
});

pub(super) fn enter() -> (Vec3, Vec3) {
    (spot(HUSH, 20.9, DOORS[0], 0.0), -super::around(1.0, DOORS[0], 0.0))
}

pub(super) fn out() -> (Vec3, Vec3) {
    (spot(HUSH, 20.9, DOORS[1], 0.0), -super::around(1.0, DOORS[1], 0.0))
}

pub(crate) fn camps() -> Vec<Vec3> {
    vec![spot(HUSH, UPPER - 0.4, 142.0, 0.0), spot(HUSH, 18.1, 95.0, 0.0)]
}

pub(crate) fn lanterns() -> Vec<Vec3> {
    vec![spot(HUSH, 21.1, 142.0, 0.0), spot(HUSH, 21.1, 95.0, 0.0)]
}

pub(crate) fn lamps() -> Vec<Vec3> {
    // 쇠판 둘의 곁과 층계 셋의 발치, 나가는 문.
    let plates = listen::GRATES.map(|[a, b]| spot(HUSH, 21.2, east((a + b) / 2.0), 0.0));
    let foot = listen::STAIRS.map(|s| spot(HUSH, PIT[0] + 0.4, east(s), LOW));
    plates.into_iter().chain(foot).chain([spot(HUSH, 21.2, 40.0, 0.0), spot(HUSH, PIT[1] - 0.6, 118.0, LOW), spot(HUSH, PIT[1] - 0.6, 62.0, LOW)]).collect()
}

pub(crate) fn level(l: &mut Level) {
    let c = AXIS[HUSH];
    // 아랫길은 둥근 바닥으로 이어져 가운데의 등을 에워싼다.
    l.disc(c + Vec3::Y * LOW, WALL[1], 0.0, 1.0);
    shell(l, c, WALL, [LOW - 1.0, TALL], &[]);
    listen::tiers(l, c);
    lanes(l, c);
    // 등을 건 줄 밑으로만 지나게 안쪽은 밧줄이 막는다.
    for g in 0..2 {
        super::rail(l, &inside(g), ROPE * 2.0);
    }
    // 널이 없는 윗길의 앞을 줄이 막는다. 앞만 눌러 쇠판까지 온 사람이 거기 선다. 뛰어넘을 수는 있지만 문은 두 아랫길을 다 걸어야 열린다.
    let ropes = GAPS.map(|[from, _]| {
        let a = east(from - 0.45);
        l.blocks.push(Block { center: spot(HUSH, UPPER, a, ROPE), half: Vec3::new((TIER[1] - TIER[0]) / 2.0, ROPE, 0.1), rot: Quat::from_rotation_y(a.to_radians()), look: Look::Unseen });
        l.blocks.len() - 1
    });
    l.floor_mut().steeple.hush.ropes = ropes;
    // 층계의 밑은 속이 찼다. 옆에서 그 밑으로 들어가 갇히지 않는다.
    for (at, k) in listen::STAIRS.iter().flat_map(|s| (0..4).map(move |k| (east(*s), k as f32))) {
        let (r, high) = (13.6 + k * 0.95, 0.2 + k * 0.48);
        l.blocks.push(Block { center: spot(HUSH, r + 0.475, at, LOW + high / 2.0), half: Vec3::new(0.475, high / 2.0, listen::HALF), rot: Quat::from_rotation_y(at.to_radians()), look: Look::Unseen });
    }
    let [west, east] = SPANS[HUSH];
    let shot = Shot { back: 7.0, up: 3.0, ..IN };
    l.shot(Vec3::new(west - 1.0, -12.0, -15.0), Vec3::new(east + 1.0, 60.0, 33.0), View::Chase { way: Way::Stairs(&VIEWS), shot });
    // 가운데의 덮지 않은 등에서 물러나 문 안에 선다.
    l.floor_mut().reveals.push((HUSH, View::Rail { run: [Vec3::ZERO; 2], eye: [c + super::around(7.0, 140.0, 2.6), c + super::around(20.0, 150.0, 4.4)], look: [LAMP, c + super::around(6.0, 75.0, 0.0)], lens: 62.0 }));
}

/// 다 지난 뒤의 화면. 남쪽 바닥에 물러나 두 사람의 어깨 너머로, 볕뉘의 등이 지붕의 구멍으로 오르고 나가는 문에 볕이 드는 것을 함께 본다.
fn farewell() -> View {
    let eye = spot(HUSH, FAREWELL[0], FAREWELL[1], 1.0);
    let ahead = |y: f32| spot(HUSH, 8.0, 56.0, y);
    View::Rail { run: [Vec3::ZERO; 2], eye: [eye, eye + Vec3::Y * 0.6], look: [ahead(0.5), ahead(10.5)], lens: 68.0 }
}

/// 그 눈이 선 반지름과 각. 남쪽에 걸린 등은 이 앞을 비운다.
pub const FAREWELL: [f32; 2] = [16.0, 245.0];

/// 아랫길의 두 줄과, 그 걸음이 윗길의 빈자리에 눕히는 널. 널은 벽가에 세워 둔 것이다.
fn lanes(l: &mut Level, c: Vec3) {
    for (g, (from, owner)) in LANES.into_iter().enumerate() {
        let coil = Coil { axis: c.with_y(LOW), start: from.to_radians() - FRAC_PI_2, rise: 0.0, round: TREAD, side: 0.0, hand: 1.0 };
        let mut lane = Lane::new(owner, coil.at(0.0).0, Vec3::ZERO, CELL, l.switches.len());
        lane.coil = Some(coil);
        l.switch(SwitchKind::Landing, HUSH, lane.at(CELL - 1.0).0);
        lane.parts = (0..4).map(|n| part(l, leaf(g, n))).collect();
        l.floor_mut().throne.lanes.push(lane);
    }
}

/// `g`번 아랫길의 안쪽에 맨 밧줄 난간.
pub fn inside(g: usize) -> Vec<Vec3> {
    let [from, _, to] = FRAMES[g];
    (0..=12).map(|k| spot(HUSH, PIT[0] - 0.2, from + (to - from) * k as f32 / 12.0, LOW)).collect()
}

/// `g`번 빈자리에 눕는 `n`번째 널의 각(도).
pub fn leaf(g: usize, n: usize) -> f32 {
    let [a, b] = GAPS[g];
    east(a + (b - a) * (n as f32 + 0.5) / 4.0)
}

/// 벽 밑의 경첩으로 눕는 널 하나. 다 누운 자리로 적고, 세워서 짓는다.
fn part(l: &mut Level, a: f32) -> (usize, Vec3, Quat) {
    let (at, rot) = (spot(HUSH, UPPER, a, 0.0), Quat::from_rotation_y(a.to_radians()));
    let half = Vec3::new((TIER[1] - TIER[0]) / 2.0, THICK / 2.0, TIER[1] * 2.95f32.to_radians().tan());
    let (pivot, away) = (spot(HUSH, TIER[1], a, -THICK / 2.0), Quat::from_axis_angle(rot * Vec3::Z, -LEAN));
    l.blocks.push(Block { center: pivot + away * (at - Vec3::Y * THICK / 2.0 - pivot), half, rot: away * rot, look: Look::Unseen });
    let set = l.turning(&[l.blocks.len() - 1], Motion::Turn { at: pivot, axis: rot * Vec3::Z, angle: LEAN }, spot(HUSH, UPPER, 92.0, 0.0));
    l.floor_mut().sets[set].steady = true;
    (set, at, rot)
}

/// 갈 길을 막아선 층계의 옆 구석에 선 사람이 그 발치로 돌아가는 쪽. 층계의 옆구리를 밀지 않는다.
pub(super) fn back(road: &[Vec3], feet: Vec3) -> Option<Vec3> {
    let [r, a] = polar(HUSH, feet);
    if feet.y > LOW + 0.2 || r < FOOT {
        return None;
    }
    let near = crate::camera::nearest(road, feet).0;
    let to_foot = |up: f32| (spot(HUSH, FOOT - 0.8, up, LOW) - feet).with_y(0.0).normalize_or_zero();
    let aside = |up: f32| r * (up - a).to_radians().sin();
    if let Some(up) = road[near..].iter().find(|p| p.y > feet.y + 0.3).map(|p| polar(HUSH, *p)[1]) && (1.2..4.0).contains(&aside(up).abs()) {
        return Some(to_foot(up));
    }
    // 길은 늘 각이 작아지는 쪽으로 간다.
    listen::STAIRS.map(east).into_iter().find(|&s| (-2.4..-1.2).contains(&aside(s))).map(to_foot)
}

/// `g`번 아랫길이 `throne.lanes`의 몇째인지.
fn nth(w: &World, g: usize) -> usize {
    let lanes = &w.level.floor.as_ref().expect("첨탑이다").throne.lanes;
    lanes.iter().enumerate().filter(|(_, l)| w.level.switches[l.switch].group == HUSH).nth(g).expect("아랫길은 둘이다").0
}

/// `g`번 아랫길.
pub fn lane(w: &World, g: usize) -> &Lane {
    &w.level.floor.as_ref().expect("첨탑이다").throne.lanes[nth(w, g)]
}

/// 발이 선 쇠판. 윗길에만 있다.
fn plate(feet: Vec3) -> Option<usize> {
    let [r, a] = polar(HUSH, feet);
    (0..2).find(|&g| r > TIER[0] && feet.y > -0.5 && (GRATES[g][0]..GRATES[g][1]).contains(&(90.0 - a)))
}

/// 머리 위에 등이 걸린 줄. 날아 지나가도 그 밑이다.
pub fn under(feet: Vec3) -> Option<usize> {
    let [r, a] = polar(HUSH, feet);
    (0..2).find(|&g| r < TIER[0] - 0.4 && r > PIT[0] && within(listen::reach(g), a))
}

fn within([a, b]: [f32; 2], at: f32) -> bool {
    (a..=b).contains(&(90.0 - at))
}

/// `g`번 줄의 밑을 지나려는 사람: 그 밑에 들었거나 바로 앞에 왔다.
fn passing(g: usize, feet: Vec3) -> bool {
    let [from, to] = listen::reach(g);
    let [r, a] = polar(HUSH, feet);
    feet.y < -1.0 && r < TIER[0] && within([from - [13.0, 4.5][g], to], a)
}

fn feet(p: &Player) -> Vec3 {
    p.pos - Vec3::Y * RADIUS
}

pub(crate) fn step(w: &mut World) {
    let mut works = std::mem::take(&mut w.level.floor_mut().steeple.hush);
    works.was = works.taut;
    let (solo, idle) = (w.solo(), ferry::resting(w));
    // 가운데 층계에서 이어서 하는 사람은 첫 줄을 이미 지났다.
    let floor = w.level.floor_mut();
    if !floor.throne.ready && floor.camp == Some(MIDDLE) {
        let first = lane(w, 0).switch;
        w.level.switches[first].on_until = u32::MAX;
    }
    let doer: Vec<Option<Vec3>> = (0..2).map(|i| w.players[i].as_ref().filter(|p| p.active()).map(feet)).collect();
    // 혼자면 짝은 늘 쉬는 것이다.
    let away = |i: usize| doer[i].is_none() && solo || idle[i];
    let done = [0, 1].map(|g| lane(w, g).done(w));
    let mut stand = None;
    for g in 0..2 {
        let n = nth(w, g);
        let on = (0..2).find(|&i| doer[i].is_some_and(|p| plate(p) == Some(g)));
        let near = |i: &usize| doer[*i].is_some_and(|p| passing(g, p));
        // 등 밑에서 쉬는 사람은 지나는 사람이 아니다.
        let goes = (0..2).find(|i| near(i) && !idle[*i]);
        if done[g] || on.is_some() && goes.is_some() {
            works.waited[g] = 0;
            works.helped[g] &= !done[g];
        } else if let Some(i) = on.or((0..2).find(near)) {
            works.waited[g] += 1;
            let mate = 1 - i;
            let both = on.is_some() && doer[mate].is_some_and(|p| plate(p) == Some(g));
            works.helped[g] |= away(mate) || works.waited[g] > if both { PATIENCE / 3 } else { PATIENCE };
        } else {
            // 길의 첫머리로 당겨지는 동안에는 기다린 만큼을 잊지 않는다.
            works.helped[g] = false;
        }
        let held = on.is_some() || works.helped[g];
        works.taut[g] = (works.taut[g] + if held || done[g] { 1.0 / PULL } else { -1.0 / SLACK }).clamp(0.0, 1.0);
        let (was, now) = (works.was[g], works.taut[g]);
        let middle = spot(HUSH, UPPER, east((GRATES[g][0] + GRATES[g][1]) / 2.0), 0.0);
        if held && was == 0.0 && now > 0.0 && !done[g] {
            w.notify(Event::Cue(TAUT), middle);
            call(w, super::tale::PLATES[g]);
        }
        if was == 1.0 && now < 1.0 {
            w.notify(Event::Cue(LOOSE), middle);
        }
        // 누가 걷든 이 길은 그 사람의 길이다. 둘이 맡은 일을 바꾸어도 된다.
        let walker = (0..2).find(|&i| doer[i].is_some_and(|p| under(p) == Some(g)) && !idle[i]);
        let lane = &mut w.level.floor_mut().throne.lanes[n];
        if let Some(i) = walker {
            lane.owner = i;
        }
        // 아무도 그 길을 이끌지 않으면 그림자가 걷는다. 깨어난 사람이 빛의 끝에 닿으면 다시 그의 길이다.
        let alone = works.helped[g] && on.is_some() || works.done_for > PATIENCE;
        if alone && !done[g] && lane.lead.is_none() {
            lane.lit = (lane.lit + TIPTOE).min(lane.long);
            lane.idle = 0;
            stand = Some((lane.at(lane.lit).0, lane.at(lane.lit).1 * Vec3::X, Pose::Walk));
        } else if works.helped[g] && on.is_none() {
            stand = Some((middle, AXIS[HUSH] - middle, Pose::Look));
        }
    }
    hush(w, &mut works, &doer, done);
    crate::throne::steps::step(w);
    fence(w, &works);
    if done == [true; 2] {
        works.over += 1;
        // 뛰던 사람이 내려설 때까지 잠깐 다시 해 본다.
        works.shown |= !works.shown && works.over < 30 && w.moment(farewell(), LIFTED - 10);
        for (at, n) in [(20, UNVEIL), (30, WIND_UP)] {
            if works.over == at {
                w.notify(Event::Cue(n), if n == UNVEIL { out().0 } else { LAMP });
            }
        }
    }
    // 길을 남기고 문 앞에 섰다. 뛰어넘어 왔거나 짝이 길에서 헤맨다.
    let all = doer.iter().flatten().any(|p| p.distance(out().0) < 4.0);
    works.help = stand.filter(|_| !solo).map(|s| s.0);
    let lifted = works.over > LIFTED;
    works.done_for = if all && done != [true; 2] { works.done_for + 1 } else { 0 };
    w.level.floor_mut().steeple.hush = works;
    match stand {
        Some((at, dir, pose)) => {
            super::shade(w, at, dir);
            w.level.floor_mut().fort.shade.iter_mut().for_each(|s| s.pose = pose);
        }
        None => super::beside_me(w, HUSH),
    }
    if lifted {
        cross(w, HUSH);
    }
}

/// 등 밑을 걷는 발소리. 시간이 아니라 걸은 거리로 재므로 달려도 지나지 못한다.
fn hush(w: &mut World, works: &mut Works, doer: &[Option<Vec3>], done: [bool; 2]) {
    let solo = w.solo();
    if works.slipped.is_some_and(|s| w.tick == s.1 + BARE) {
        let at = works.slipped.expect("방금 보았다").0;
        w.notify(Event::Cue(COVER), at);
    }
    for (i, at) in doer.iter().enumerate() {
        let Some(at) = *at else { works.heard[i] = 0.0; continue };
        let row = under(at);
        let p = w.players[i].as_mut().expect("있는 사람이다");
        let moved = p.pos.distance(p.prev_pos);
        let was = works.heard[i];
        let Some(g) = row else {
            if p.ground.is_some() && w.level.firm(at) {
                works.rest[i] = Some(p.pos);
            }
            // 천천히 잊어, 조금씩 걸어 들어가지 못한다.
            works.heard[i] = (was - 0.05).max(0.0);
            continue;
        };
        works.heard[i] = if done[g] || works.taut[g] > 0.5 { 0.0 } else if moved < 3.0 { was + moved } else { was };
        let heard = works.heard[i];
        if heard > LOUD {
            works.heard[i] = 0.0;
            if let Some(rest) = works.rest[i] {
                p.safe = rest;
            }
            p.catch(solo);
            works.slipped = Some((at, w.tick));
            w.notify(Event::Cue(SLIP), at + Vec3::Y * 4.0);
        } else if (heard / 1.1) as u32 > (was / 1.1) as u32 {
            w.notify(Event::Cue(CLINK), at + Vec3::Y * 4.5);
        }
    }
}

/// 널이 다 누우면 그 앞의 줄을 푼다.
fn fence(w: &mut World, works: &Works) {
    for (g, n) in works.ropes.into_iter().enumerate() {
        let floor = w.level.floor.as_ref().expect("첨탑이다");
        let laid = lane(w, g).parts.iter().all(|p| floor.sets[p.0].value == 1.0);
        w.level.blocks[n].center.y = if laid { SUNK } else { ROPE };
    }
}

/// 짝이 줄을 당길 때까지 등 앞에서 기다리고, 짝이 지날 때까지 쇠판에 선다. 나머지는 길을 따라간다.
pub(super) fn bot(b: &Bot) -> Option<Input> {
    let works = &b.w.level.floor.as_ref()?.steeple.hush;
    let at = b.feet();
    let waits = |g: usize| !lane(b.w, g).done(b.w) && (plate(at) == Some(g) && 90.0 - polar(HUSH, at)[1] > GRATES[g][0] + 2.5 || passing(g, at) && 90.0 - polar(HUSH, at)[1] > listen::reach(g)[0] - 3.5 && works.taut[g] < 0.6);
    (0..2).any(waits).then(Input::default)
}

/// 한 줄에 걸린 등의 반지름과, 처음 틀에서 마지막 틀까지의 몫(0~1). 줄마다 반 칸씩 엇갈린다.
pub fn rows() -> impl Iterator<Item = (usize, f32, f32)> {
    LINES_AT.into_iter().enumerate().flat_map(|(n, r)| (0..8).map(move |k| (n, r, (k as f32 + 0.3 + 0.4 * (n % 2) as f32) / 8.0)))
}

/// 등을 거는 줄들의 반지름.
pub const LINES_AT: [f32; 4] = [11.5, 13.2, 14.9, 16.3];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::steeple::forward;
    use crate::steeple::tests::{ALL, places, run, wake};

    fn works(w: &World) -> &Works {
        &w.level.floor.as_ref().unwrap().steeple.hush
    }

    fn put(w: &mut World, i: usize, at: Vec3) {
        w.players[i].as_mut().unwrap().seat(at + Vec3::Y * RADIUS, Vec3::X);
    }

    /// 쇠판에 서면 줄이 팽팽해져 짝이 지나고, 짝의 걸음이 그 사람의 앞을 놓는다.
    #[test]
    fn standing_still_stills_the_lamps() {
        let mut w = wake(&[0, 1], 5, 0.0);
        put(&mut w, 0, spot(HUSH, UPPER, 125.0, 0.0));
        put(&mut w, 1, spot(HUSH, FOOT, 138.0, LOW));
        (0..30).for_each(|_| w.step([Input::IDLE; 2]));
        assert_eq!(works(&w).taut[0], 1.0);
        assert!(run(&mut w, 200, |w, i| if i == 1 { w.bot(1) } else { Input::IDLE }, |w| lane(w, 0).done(w)), "{:?}", places(&w));
        assert!(works(&w).slipped.is_none());
        // 널이 다 누웠으니 줄이 풀려 앞으로 간다.
        assert!(run(&mut w, 200, |_, i| if i == 0 { forward() } else { Input::IDLE }, |w| polar(HUSH, w.players[0].as_ref().unwrap().pos)[1] < 95.0), "{:?}", places(&w));
    }

    /// 아무도 줄을 당기지 않으면 달려도 뛰어도 대시해도 못 지나고, 다치지 않은 채 길의 첫머리로 돌아온다.
    #[test]
    fn running_does_not_slip_past() {
        for how in 0..3 {
            let mut w = wake(&[0, 1], 5, 0.0);
            put(&mut w, 1, spot(HUSH, TREAD, 136.0, LOW));
            let hp = w.heroes[1].hp;
            let mut passed = |t: u32| {
                let p = w.players[1].as_ref().unwrap();
                let a = polar(HUSH, p.pos)[1];
                let mut input = Bot::new(&w, 1, p).walk(spot(HUSH, TREAD, a - 5.0, LOW));
                (input.jump, input.dash) = (how == 1 && t % 20 < 10, how == 2 && t % 20 == 0);
                // 1P도 윗길의 문간에서 서성인다.
                let mut pace = Input::IDLE;
                pace.stick.x = if t / 30 % 2 == 0 { 1.0 } else { -1.0 };
                w.step([pace, input]);
                let p = w.players[1].as_ref().unwrap();
                assert!(!p.active() || polar(HUSH, p.pos)[1] > 97.0, "{how} {:?}", places(&w));
                works(&w).slipped.is_none()
            };
            assert!((0..200).any(|t| !passed(t)) && !lane(&w, 0).done(&w), "{how}");
            assert!(hp - w.heroes[1].hp < 2.0);
            (0..240).for_each(|_| w.step([Input::IDLE; 2]));
            let [_, a] = polar(HUSH, w.players[1].as_ref().unwrap().pos);
            assert!((133.0..150.0).contains(&a), "{how} {a}");
        }
    }

    /// 줄을 뛰어넘어 나가는 문까지 가도 아랫길을 다 걷지 않으면 열리지 않는다. 그렇다고 거기 갇히지도 않는다.
    #[test]
    fn no_gate_can_be_jumped() {
        let mut w = wake(&[0, 1], 5, 0.0);
        put(&mut w, 0, spot(HUSH, UPPER, 32.0, 0.0));
        put(&mut w, 1, spot(HUSH, UPPER, 34.0, 0.0));
        let ahead = |w: &World, i: usize| w.players[i].as_ref().map_or(Input::IDLE, |p| Bot::new(w, i, p).walk(out().0));
        assert!(!run(&mut w, 170, ahead, |w| w.room() != Some(HUSH)), "문이 열렸다");
        assert!(run(&mut w, 600, ahead, |w| w.room() == Some(HUSH + 1)), "{:?}", places(&w));
        // 쇠판의 앞에서 어느 쪽으로 두 번 뛰어도 문 앞에는 줄과 빈자리가 남는다.
        for g in 0..2 {
            let w = wake(&[0], 5, 0.0);
            let rope = &w.level.blocks[works(&w).ropes[g]];
            assert!(rope.half.y * 2.0 >= 1.1 && !lane(&w, g).done(&w));
        }
    }

    /// 앞만 눌러도 한 번에 5초 넘게 서 있지 않고, 등 밑에서 붙들리지 않는다.
    #[test]
    fn waits_are_short() {
        for (players, camp) in ALL.into_iter().flat_map(|p| [(p, 5), (p, MIDDLE)]) {
            let mut w = wake(players, camp, 0.0);
            w.reveal = None;
            let (mut still, mut most) = ([0; 2], 0);
            while w.room() == Some(HUSH) {
                w.step([forward(); 2]);
                assert!(w.time() < 60 * 60, "{players:?} {:?}", places(&w));
                for &i in players {
                    let p = w.players[i].as_ref().unwrap();
                    still[i] = if p.speed() < 0.5 && !w.paused() { still[i] + 1 } else { 0 };
                    most = most.max(still[i]);
                }
            }
            println!("{players:?} {camp} 가장 긴 기다림 {most}틱, 모두 {}틱", w.time());
            assert!(most < 200, "{players:?} {camp} {most}");
            assert!(works(&w).slipped.is_none(), "{players:?}");
        }
    }

    /// 둘이 한 쇠판에 서도, 짝이 어디에 가만히 있어도, 서로 일을 바꾸어도 모두 지나간다.
    #[test]
    fn two_on_one_plate_are_not_stuck() {
        for a in [125.0, 78.0] {
            let mut w = wake(&[0, 1], 5, 0.0);
            [(0, 1.0), (1, -1.0)].into_iter().for_each(|(i, by)| put(&mut w, i, spot(HUSH, UPPER + by, a, 0.0)));
            assert!(run(&mut w, 60 * 40, |_, _| forward(), |w| w.room() == Some(HUSH + 1)), "{a} {:?}", places(&w));
        }
        // 2P가 먼저 쇠판에 서고 1P가 아래로 간다.
        let mut w = wake(&[0, 1], 5, 0.0);
        put(&mut w, 1, spot(HUSH, UPPER, 125.0, 0.0));
        put(&mut w, 0, spot(HUSH, TREAD, 136.0, LOW));
        assert!(run(&mut w, 90, |w, i| if i == 0 { Bot::new(w, 0, w.players[0].as_ref().unwrap()).walk(spot(HUSH, TREAD, polar(HUSH, w.players[0].as_ref().unwrap().pos)[1] - 20.0, LOW)) } else { Input::IDLE }, |w| lane(w, 0).done(w)), "{:?}", places(&w));
        let upper = [125.0, 94.0, 78.0, 32.0].map(|a| (UPPER, a));
        let lower = [143.0, 138.0, 130.0, 115.0, 99.0, 84.0, 78.0, 65.0, 48.0].map(|a| (TREAD, a));
        let all = upper.into_iter().chain(lower).chain([(16.0, 120.0), (16.0, 60.0), (5.0, 120.0), (11.0, 110.0)]);
        for (idle, (r, a)) in all.flat_map(|at| [(0, at), (1, at)]) {
            let mut w = wake(&[0, 1], 5, 0.0);
            put(&mut w, idle, spot(HUSH, r, a, if r > TIER[0] { 0.0 } else { LOW }));
            assert!(run(&mut w, 60 * 25, |_, i| if i == idle { Input::IDLE } else { forward() }, |w| w.room() == Some(HUSH + 1)), "{idle} {r} {a} {:?}", places(&w));
        }
    }

    /// 걷다가 멈춘 짝도 남은 사람을 가두지 않고, 다시 깨어나면 제 길을 마저 간다.
    #[test]
    fn a_partner_who_stops_midway_holds_nobody() {
        for (idle, at, wakes) in (0..2).flat_map(|i| (30..360).step_by(30).flat_map(move |t| [(i, t, u32::MAX), (i, t, t + 200)])) {
            let mut w = wake(&[0, 1], 5, 0.0);
            w.reveal = None;
            let from = w.tick;
            let press = |w: &World, i: usize| if i == idle && (at..wakes).contains(&(w.tick - from)) { Input::IDLE } else { w.bot(i) };
            assert!(run(&mut w, 60 * 30, press, |w| w.room() == Some(HUSH + 1)), "{idle} {at} {wakes} {:?}", places(&w));
        }
    }

    /// 둘이 어긋나 있어도 한 번에 기다리는 것은 3초 남짓이다.
    #[test]
    fn out_of_step_is_not_out_of_luck() {
        for at in [[(UPPER, 78.0), (UPPER, 125.0)], [(8.0, 200.0), (8.0, 250.0)], [(UPPER, 32.0), (UPPER, 125.0)], [(UPPER, 32.0), (TREAD, 130.0)], [(TREAD, 65.0), (UPPER, 32.0)]] {
            let mut w = wake(&[0, 1], 5, 0.0);
            w.reveal = None;
            at.into_iter().enumerate().for_each(|(i, (r, a))| put(&mut w, i, spot(HUSH, r, a, if r > TIER[0] { 0.0 } else { LOW })));
            let (mut still, mut most) = ([0; 2], 0);
            while w.room() == Some(HUSH) && works(&w).over < LIFTED {
                w.step([forward(); 2]);
                assert!(w.time() < 60 * 40, "{at:?} {:?}", places(&w));
                for i in 0..2 {
                    still[i] = if w.players[i].as_ref().unwrap().speed() < 0.5 && works(&w).over == 0 { still[i] + 1 } else { 0 };
                    most = most.max(still[i]);
                }
            }
            println!("{at:?} 가장 긴 기다림 {most}틱, 모두 {}틱", w.time());
            assert!(most < 240, "{at:?} {most}");
        }
    }

    /// 누가 남았든 다 지나면 볕뉘의 등이 오르는 것을 한 번 비추고, 다 오르기 전에는 나가지 않는다.
    #[test]
    fn the_lamp_rises_before_anyone_leaves() {
        for players in ALL {
            let mut w = wake(players, 5, 0.0);
            w.reveal = None;
            let (mut shown, mut over) = (0, 0);
            while w.room() == Some(HUSH) {
                w.step([forward(); 2]);
                assert!(w.time() < 60 * 60, "{players:?} {:?}", places(&w));
                shown += u32::from(works(&w).over > 0 && w.revealing());
                over = over.max(works(&w).over);
            }
            assert!(shown > 100 && over >= LIFTED, "{players:?} {shown} {over}");
        }
    }
}
