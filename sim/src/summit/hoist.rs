//! 방 0의 장치: 도르래를 걸고, 둘이 쥐어 흔들림을 잡으며 돌을 올리고, 서로의 등을 덮고, 함께 손을 뗀다.
//! 단추는 원소 스킬 하나다. 자리가 일을 정한다: 1P의 물레에 선 사람이 감고, 2P의 물레에 선 사람이 잡고 푼다.
//!
//! 잘못 눌러 잃는 것은 없다. 올라간 돌은 내려오지 않고, 한 손만 떼면 돌이 한 뼘 되올라가 기다린다.
//! 짝이 없거나 제 차례에 오래 가만히 있으면 대신해 준다. 놓는 줄도 그렇다: 짝의 줄이 먼저 팽팽해지고, 그다음 남은 사람을 따라 쥐고 뗀다.
//! 단추를 누르거나 막대를 움직이는 짝의 손은 대신 쥐지도 떼지도 않는다.

use glam::{Quat, Vec3};

use super::{CRANE, DECK, HUNG, PATIENCE, SEATED, SET, WALL, crane, feet, mate, polar, spot};
use crate::camera::{Pose as Eye, View};
use crate::folk::Pose;
use crate::keep::tale::call;
use crate::rooms::Bot;
use crate::{Event, Input, World};

/// 부러진 단마다의 들보 문. 돌의 윗면과 밑면이 이 높이에 걸친다.
pub const TIERS: [f32; 3] = super::ramp::TIERS;
/// 돌의 높이, 바구니에 놓인 밑면, 팔 끝까지 감은 밑면, 멈춤쇠가 문 밑면, 놓인 밑면.
pub const TALL: f32 = 1.3;
pub const LOW: f32 = 0.3;
pub const HIGH: f32 = 23.4;
pub const HELD: f32 = DECK + 0.2;
/// 거중기의 팔의 길이.
pub const ARM: f32 = 12.4;
/// 틱마다 오르는 만큼과, 한 사람이 감을 때 흔들림이 커지는 만큼, 함께 쥔 때와 놓아둔 때와 들보에 비빌 때 줄어드는 몫.
const UP: f32 = 2.0 / 60.0;
const GROW: f32 = 0.0062;
const CALM: f32 = 0.965;
const FREE: f32 = 0.994;
const RUB: f32 = 0.985;
/// 들보 사이를 지날 수 있는 흔들림과, 가장 큰 흔들림(m).
pub const FIT: f32 = 0.5;
const MOST: f32 = 1.4;
/// 팔이 도는 틱과 내리는 틱.
const SWING: f32 = 290.0;
const LOWER: f32 = 275.0;
/// 덮개를 씌우는 틱.
pub const COVER: u32 = 24;
/// 무게가 두 줄로 옮겨 오는 틱, 그 뒤로 더 쥐어야 하는 틱, 한 손이 먼저 떨어져도 기다려 주는 틱.
pub const LIFT: u32 = 45;
pub const READY: u32 = LIFT + 30;
pub const GRACE: u32 = 30;
/// 한 손만 떨어지면 되올라가는 만큼.
const BACK: f32 = 0.25;
/// 물레에 선 것으로 치는 거리, 줄 앞에 선 것으로 치는 거리, 줄을 놓고 떠난 것으로 치는 거리.
const AT: f32 = 2.2;
const NEAR: f32 = 1.8;
const LEFT: f32 = 2.6;
/// 줄 앞에서 짝이 이만큼 가만히 있으면 곁의 짝이 대신한다. 말을 읽는 시간이 있어 물레보다 길다.
const LONG: u32 = PATIENCE * 2;

/// 놓인 다음의 때(틱): 등이 꺼진다, 첫 종, 종과 종 사이, 종의 수, 돌집이 열린다.
pub const DARK: u32 = 70;
pub const TOLL: u32 = 280;
pub const EVERY: u32 = 200;
pub const TOLLS: u32 = 7;
pub const OPEN: u32 = 300;
/// 버팀목이 다 빠진 때와, 문까지 열린 때.
const FALLEN: u32 = OPEN + 30;
const CLEAR: u32 = 360;
/// 이어 하는 사람에게는 다 지난 일이다.
const OVER: u32 = 100_000;

/// `Event::Cue`의 번호: 도르래를 건다, 줄을 꿴다, 톱니가 문다, 밧줄이 운다, 들보에 비빈다, 돌집이 열린다, 멈춤쇠, 덮개, 줄을 쥔다, 무게가 다 옮겨 왔다, 되올라간다, 놓인다.
pub const HANG: u8 = 0;
pub const THREAD: u8 = 1;
pub const PAWL: u8 = 2;
pub const CREAK: u8 = 3;
pub const SCRAPE: u8 = 4;
pub const UNSEAL: u8 = 5;
pub const LATCH: u8 = 6;
pub const LEATHER: u8 = 7;
pub const TAKE: u8 = 8;
pub const TAUT: u8 = 9;
pub const RETURN: u8 = 10;
pub const LAND: u8 = 11;

#[derive(Clone, Copy, Default, PartialEq, PartialOrd, Debug)]
pub enum Stage {
    /// 도르래와 줄.
    #[default]
    Rig,
    Raise,
    Swing,
    Lower,
    /// 두 줄 앞에 모인다.
    Ask,
    Cover,
    Grip,
    After,
}

/// 눌러야 하는 것의 그림: 한 번 누른다, 쥐고 있는다, 쥔 손을 편다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Press {
    Tap,
    Hold,
    Let,
}

/// 두 손. 저마다 쥐었는지이고, 없으면(멈췄다 돌아옴, 드나듦, 줄에서 떠남) 아무 뜻도 아니다.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Hands {
    pub tight: u32,
    pub off: u32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Turn {
    Idle,
    Grip,
    Ready,
    Slip,
    Back,
    Set,
}

impl Hands {
    pub fn tick(&mut self, hands: [Option<bool>; 2]) -> Turn {
        let [Some(a), Some(b)] = hands else {
            *self = Self::default();
            return Turn::Idle;
        };
        if a && b {
            self.tight += 1;
            self.off = 0;
            return if self.tight >= READY { Turn::Ready } else { Turn::Grip };
        }
        if self.tight < READY {
            *self = Self::default();
            return Turn::Idle;
        }
        if !a && !b {
            return Turn::Set;
        }
        self.off += 1;
        if self.off > GRACE {
            *self = Self::default();
            return Turn::Back;
        }
        Turn::Slip
    }
}

#[derive(Clone, Debug)]
pub struct Works {
    pub stage: Stage,
    /// 도르래를 걸었는지, 줄을 꿰었는지.
    pub rigged: [bool; 2],
    /// 돌의 밑면의 높이와 지난 틱의 것, 흔들리는 폭(m), 팔이 돈 몫(0~1).
    pub y: f32,
    pub was: f32,
    pub sway: f32,
    pub arm: f32,
    /// 이번 틱에 1P의 물레를 감는지, 2P의 줄을 당기는지.
    pub work: [bool; 2],
    /// 사람마다 등이 덮이는 틱. `COVER`면 다 덮였다.
    pub covers: [u32; 2],
    pub hands: Hands,
    /// 한 손만 떼어 돌이 되올라가 있는지.
    pub back: bool,
    /// 놓인 뒤의 틱. 0이면 아직이다.
    pub set: u32,
    /// 돌집의 문을 막은 상자, 그 앞의 버팀목, 테에 놓인 돌.
    pub(super) door: usize,
    pub(super) strut: usize,
    pub(super) plug: usize,
    pub(super) begun: bool,
    crew: [bool; 2],
    /// 사람마다 제 차례인데 아무것도 누르지 않은 틱과, 물레까지 왔는지, 새로 쥔 것인지.
    still: [u32; 2],
    arrived: [bool; 2],
    fresh: [bool; 2],
    /// 먼저 손을 뗀 사람.
    first: usize,
    /// 한 가지 일을 기다린 틱.
    wait: u32,
    /// 모두 줄 앞에 모였는지.
    close: bool,
    shown: bool,
}

impl Default for Works {
    fn default() -> Self {
        Self { stage: Stage::Rig, rigged: [false; 2], y: LOW, was: LOW, sway: 0.0, arm: 0.0, work: [false; 2], covers: [0; 2], hands: Hands::default(), back: false, set: 0, door: 0, strut: 0, plug: 0, begun: false, crew: [false; 2], still: [0; 2], arrived: [false; 2], fresh: [false; 2], first: 0, wait: 0, close: false, shown: false }
    }
}

impl Works {
    /// `who`가 찬 등의 밝기.
    pub(super) fn wick(&self, who: usize) -> f32 {
        if self.set > DARK { 0.0 } else { 1.0 - 0.75 * self.covers[who] as f32 / COVER as f32 }
    }

    /// 돌의 밑면의 한가운데. 흔들림은 그림이 더한다.
    pub fn stone(&self) -> Vec3 {
        hang(self.arm).with_y(self.y)
    }

    /// 마루의 등이 꺼진 다음, 위에서 `n`번째 등이 아직 켜져 있는지.
    pub fn lit(&self, n: usize) -> bool {
        self.set < DARK + 6 + 6 * n as u32
    }
}

pub fn mast() -> Vec3 {
    spot(CRANE, ARM, 252.0 + (8.0 / ARM).acos().to_degrees(), DECK)
}

/// 팔이 `turned`만큼 돈 때 팔 끝의 바로 밑. 바구니 위에서 떠나 테의 한가운데에 멎는다.
pub fn hang(turned: f32) -> Vec3 {
    let (mast, from) = (mast(), spot(CRANE, 16.0, 252.0, DECK));
    let [a, b] = [from, spot(CRANE, 0.0, 0.0, DECK)].map(|p| p - mast);
    let slew = a.cross(b).y.atan2(a.dot(b));
    mast + Quat::from_rotation_y(slew * turned) * a
}

/// 사람이 서는 물레 앞과, 물레가 선 쪽. 버팀의 물레는 옆으로 틀어 남쪽의 눈과 사람 사이를 막지 않는다.
pub fn winches() -> [(Vec3, Vec3); 2] {
    [(8.5, 290.0, 330.0), (8.8, 213.0, 213.0)].map(|(r, a, out)| (spot(CRANE, r, a, DECK), crate::keep::around(1.0, out, 0.0)))
}

/// 놓는 줄 두 가닥의 밑.
pub fn rope(i: usize) -> Vec3 {
    spot(CRANE, 2.6, [274.0, 230.0][i], DECK)
}

fn works(w: &World) -> &Works {
    &super::floor(w).summit.hoist
}

/// 돌이 아직 지나지 않은 문 바로 밑에 왔는지.
fn before(y: f32) -> bool {
    TIERS.iter().any(|k| (0.0..0.35).contains(&(k - 0.1 - (y + TALL))))
}

/// 돌이 들보 문에 걸쳐 있는지.
fn within(y: f32) -> bool {
    TIERS.iter().any(|k| k - 0.1 < y + TALL && y < k + 0.35)
}

/// 흔들림을 잡는 사람이 쥐어야 하는지: 문 앞에서 `tight`보다 흔들리거나 들보에 비비면 쥐고, 쥐었으면 다 멎을 때까지 쥔다. 혼자면 이때 손을 편다.
fn sways(works: &Works, braking: bool, tight: f32) -> bool {
    works.sway > if braking { 0.05 } else if before(works.y) { tight } else if within(works.y) { FIT } else { MOST }
}

/// 어느 물레에 섰는지.
fn at(p: &crate::Player) -> Option<usize> {
    (0..2).find(|&s| p.active() && p.ground.is_some() && feet(p).distance(winches()[s].0) < AT)
}

fn roped(p: &crate::Player) -> f32 {
    (0..2).map(|i| feet(p).distance(rope(i))).fold(f32::MAX, f32::min)
}

/// 아직 제 차례가 아니라 물레 앞에서 기다리는지. 그동안은 쉬는 것으로 세지 않는다. 둘이 같은 물레에 섰으면 기다리는 것이 아니다.
fn waits(w: &World, i: usize) -> bool {
    let [me, mate] = [i, 1 - i].map(|i| w.players[i].as_ref().and_then(at));
    works(w).stage < Stage::Ask && me.is_some() && me != mate && calls(w, i).is_none()
}

/// `i`의 짝이 스스로 하지 않는지: 없거나 제 차례에 `long`틱 동안 아무것도 누르지 않았다.
fn away(w: &World, i: usize, long: u32) -> bool {
    w.players[1 - i].is_none() || works(w).still[1 - i] > long
}

/// 누른 것을 받는다. 도르래와 덮개만 누르는 순간을 본다. 나머지는 쥐고 있는 동안이다.
pub(crate) fn press(w: &mut World, i: usize) {
    let Some(p) = w.players[i].as_ref().filter(|p| p.active()) else { return };
    let here = feet(p);
    match works(w).stage {
        Stage::Rig => if let Some(s) = at(p) {
            // 도르래가 걸려야 줄을 꿴다.
            let n = usize::from(works(w).rigged[0]);
            if s == n || away(w, i, PATIENCE) { rig(w, n) }
        },
        Stage::Cover if roped(p) < LEFT => {
            let near = w.players[1 - i].as_ref().is_none_or(|m| feet(m).distance(here) < LEFT * 1.5 && m.active());
            let works = &mut w.level.floor_mut().summit.hoist;
            if near && works.covers[1 - i] == 0 {
                works.covers[1 - i] = 1;
                works.wait = 0;
                // 함께 망설이던 틱은 세지 않는다. 짝의 차례는 이제부터다.
                works.still[1 - i] = 0;
                w.notify(Event::Cue(LEATHER), here + Vec3::Y);
            }
        }
        _ => {}
    }
}

fn rig(w: &mut World, n: usize) {
    let works = &mut w.level.floor_mut().summit.hoist;
    works.rigged[n] = true;
    works.wait = 0;
    w.notify(Event::Cue([HANG, THREAD][n]), mast() + Vec3::Y * 2.0);
}

fn light(w: &mut World, group: usize) {
    w.level.switches.iter_mut().filter(|s| s.group == group).for_each(|s| s.on_until = u32::MAX);
}

/// 켜진 스위치에서 되살린다.
fn restore(w: &mut World) {
    let on = [HUNG, SEATED, SET].map(|g| w.level.group_on(g, w.tick));
    let works = &mut w.level.floor_mut().summit.hoist;
    works.begun = true;
    if on[0] {
        (works.stage, works.rigged) = (Stage::Raise, [true; 2]);
    }
    if on[1] {
        (works.stage, works.y, works.was, works.arm) = (Stage::Ask, HELD, HELD, 1.0);
    }
    if on[2] {
        (works.stage, works.y, works.was, works.set, works.covers) = (Stage::After, DECK, DECK, OVER, [COVER; 2]);
    }
}

pub(crate) fn step(w: &mut World) {
    if !works(w).begun {
        restore(w);
    }
    let crew = w.players.each_ref().map(Option::is_some);
    let broke = std::mem::take(&mut w.stalled) | (crew != works(w).crew);
    let quiet = |p: &crate::Player| p.held.stick.length() < 0.3 && !(p.held.spell || p.held.jump || p.held.attack || p.held.special || p.held.dash);
    let still = [0, 1].map(|i| w.players[i].as_ref().filter(|p| quiet(p)).map_or(0, |_| works(w).still[i] + u32::from(!waits(w, i))));
    let works = &mut w.level.floor_mut().summit.hoist;
    (works.crew, works.still, works.was, works.work) = (crew, still, works.y, [false; 2]);
    for i in 0..2 {
        if let Some(p) = &w.players[i] {
            let works = &mut w.level.floor.as_mut().expect("꼭대기다").summit.hoist;
            works.arrived[i] = feet(p).y > DECK - 0.5 && p.pos.x < super::SPANS[CRANE][1] && (works.arrived[i] || at(p).is_some());
        }
    }
    match self::works(w).stage {
        Stage::Rig => hang_up(w),
        Stage::Raise | Stage::Swing | Stage::Lower => wind(w),
        Stage::Ask | Stage::Cover | Stage::Grip => ropes(w, broke),
        Stage::After => after(w),
    }
    // 테의 구멍에는 돌이 내려온 다음에만 디딜 데가 있다.
    let works = self::works(w);
    let (plug, seated) = (works.plug, works.stage >= Stage::Ask);
    w.level.blocks[plug].center.y = if seated { DECK - 0.25 } else { -200.0 };
    shade(w);
}

/// 혼자거나 짝이 쉬면, 제 차례가 지난 다음 짝의 차례를 짝이 한다.
fn hang_up(w: &mut World) {
    let works = works(w);
    if works.rigged == [true; 2] {
        light(w, HUNG);
        w.level.floor_mut().summit.hoist.stage = Stage::Raise;
        w.tell(crate::story::Scene::Sight(crate::castle::Place::Summit, 0));
        return;
    }
    let n = usize::from(works.rigged[0]);
    // 한 사람이 물레 앞에 섰는데 짝의 차례다.
    let helps = (0..2).any(|i| w.players[i].as_ref().and_then(at) == Some(1 - n) && away(w, i, PATIENCE));
    let works = &mut w.level.floor_mut().summit.hoist;
    works.wait = if helps { works.wait + 1 } else { 0 };
    if works.wait > 50 {
        rig(w, n);
    }
}

fn wind(w: &mut World) {
    let post = [0, 1].map(|s| (0..2).find(|&i| w.players[i].as_ref().and_then(at) == Some(s)));
    let held = |s: usize| post[s].is_some_and(|i| w.players[i].as_ref().is_some_and(|p| p.held.spell));
    let lone = (0..2).find(|&i| w.players[i].as_ref().is_some_and(|p| at(p).is_some()) && away(w, i, PATIENCE));
    let solo = lone.map(|i| w.players[i].as_ref().is_some_and(|p| p.held.spell));
    // 혼자면 쥐면 감고, 떼면 짝과 함께 잡은 것이다.
    let [one, two] = match solo {
        Some(held) => [true, !held],
        None => [held(0), held(1)],
    };
    let tick = w.tick;
    let works = &mut w.level.floor_mut().summit.hoist;
    let (before, high) = (works.sway, works.y);
    let mut cues = vec![];
    match works.stage {
        Stage::Raise => {
            works.work = [one, two];
            if one && two || !one {
                works.sway *= if two { CALM } else { FREE };
            } else {
                works.sway = (works.sway + GROW).min(MOST);
                if within(works.y) && works.sway > FIT {
                    works.sway *= RUB;
                    if tick.is_multiple_of(24) { cues.push(SCRAPE) }
                } else {
                    works.y += UP;
                    if (works.y * 2.0) as u32 > (high * 2.0) as u32 { cues.push(PAWL) }
                }
            }
            if before < 0.3 && works.sway >= 0.3 { cues.push(CREAK) }
            if works.y >= HIGH {
                (works.y, works.stage) = (HIGH, Stage::Swing);
                cues.push(LATCH);
            }
        }
        Stage::Swing => {
            works.sway *= CALM;
            let go = solo.unwrap_or(one);
            works.work = [go, false];
            if go {
                let arm = works.arm;
                works.arm = (arm + 1.0 / SWING).min(1.0);
                if (works.arm * 12.0) as u32 > (arm * 12.0) as u32 { cues.push(PAWL) }
            }
            if works.arm >= 1.0 {
                works.stage = Stage::Lower;
                cues.push(LATCH);
            }
        }
        _ => {
            works.sway *= CALM;
            let go = solo.unwrap_or(two);
            works.work = [false, go];
            if go {
                works.y = (works.y - (HIGH - HELD) / LOWER).max(HELD);
                if (works.y * 4.0) as u32 != (high * 4.0) as u32 { cues.push(PAWL) }
            }
        }
    }
    let (at, sway, done) = (works.stone(), works.sway, works.y <= HELD && works.arm >= 1.0);
    cues.into_iter().for_each(|n| w.notify(Event::Cue(n), at));
    if sway >= 0.25 {
        call(w, super::tale::SWAYS);
    }
    if done {
        light(w, SEATED);
        let works = &mut w.level.floor_mut().summit.hoist;
        (works.stage, works.wait, works.still) = (Stage::Ask, 0, [0; 2]);
        w.notify(Event::Cue(LATCH), at);
    }
}

/// 두 줄 앞에서: 묻고, 덮고, 쥐고, 뗀다.
fn ropes(w: &mut World, broke: bool) {
    let near: [Option<f32>; 2] = w.players.each_ref().map(|p| p.as_ref().map(|p| if p.active() { roped(p) } else { f32::MAX }));
    let reach = if works(w).close { LEFT } else { NEAR };
    let close = near.iter().flatten().all(|d| *d < reach);
    w.level.floor_mut().summit.hoist.close = close;
    let here = (0..2).find(|&i| near[i].is_some_and(|d| d < reach));
    // 짝이 쉬느라 오지 않으면 방울이 줄 앞으로 데려온다.
    if let Some(i) = here.filter(|&i| !close && away(w, i, PATIENCE)) {
        let me = near_feet(w, i);
        let foot = if rope(0).distance(me) > rope(1).distance(me) { rope(0) } else { rope(1) };
        if let Some(p) = w.players[1 - i].as_mut().filter(|p| p.active()) {
            p.safe = foot + Vec3::Y * crate::RADIUS;
            p.catch(false);
        }
        return;
    }
    if !close {
        w.level.floor_mut().summit.hoist.hands = Hands::default();
        return;
    }
    match works(w).stage {
        Stage::Ask => {
            let works = &mut w.level.floor_mut().summit.hoist;
            (works.stage, works.wait, works.still, works.fresh) = (Stage::Cover, 0, [0; 2], [false; 2]);
            super::tale::ask(w);
        }
        Stage::Cover => cover(w),
        _ => grip(w, broke),
    }
}

fn near_feet(w: &World, i: usize) -> Vec3 {
    w.players[i].as_ref().map_or(Vec3::ZERO, feet)
}

fn cover(w: &mut World) {
    // 부탁받은 사람이 먼저 덮고 나서야 짝도 덮는다. 먼저 덮어 주지 않는다.
    let owed = (0..2).find(|&i| w.players[i].is_some() && away(w, i, LONG) && works(w).covers[1 - i] == COVER && works(w).covers[i] == 0);
    let works = &mut w.level.floor_mut().summit.hoist;
    for c in works.covers.iter_mut().filter(|c| (1..COVER).contains(*c)) {
        *c += 1;
    }
    if works.covers == [COVER; 2] {
        (works.stage, works.fresh, works.hands, works.still) = (Stage::Grip, [false; 2], Hands::default(), [0; 2]);
        return;
    }
    if let Some(i) = owed {
        works.wait += 1;
        if works.wait > 50 {
            works.covers[i] = 1;
            let at = near_feet(w, i) + Vec3::Y;
            w.notify(Event::Cue(LEATHER), at);
        }
    }
}

fn grip(w: &mut World, broke: bool) {
    let lone = (0..2).find(|&i| w.players[i].is_some() && away(w, i, LONG));
    let held = w.players.each_ref().map(|p| p.as_ref().is_some_and(|p| p.held.spell));
    let works = &mut w.level.floor_mut().summit.hoist;
    // 덮개를 씌우느라 누르고 있던 것은 쥔 것이 아니다.
    (0..2).for_each(|i| works.fresh[i] |= !held[i]);
    let mut hands = [0, 1].map(|i| Some(held[i] && works.fresh[i]));
    // 혼자서는 어긋나지 않는다.
    if let Some(i) = lone {
        hands[1 - i] = hands[i];
    }
    if broke {
        hands = [None; 2];
    }
    let was = works.hands;
    let turn = works.hands.tick(hands);
    works.work = hands.map(|h| h == Some(true));
    if turn == Turn::Slip && was.off == 0 {
        works.first = usize::from(hands[0] == Some(true));
    }
    let goal = match turn {
        Turn::Set => DECK,
        Turn::Back => HELD + BACK,
        Turn::Idle if works.back => HELD + BACK,
        _ => HELD,
    };
    works.back = turn == Turn::Back || works.back && turn == Turn::Idle;
    works.y += (goal - works.y).clamp(-0.02, 0.02);
    let (at, first) = (works.stone(), works.first);
    let cue = match turn {
        Turn::Grip if was.tight == 0 => Some(TAKE),
        Turn::Ready if was.tight + 1 == READY => Some(TAUT),
        Turn::Back => Some(RETURN),
        Turn::Set => Some(LAND),
        _ => None,
    };
    if let Some(n) = cue {
        w.notify(Event::Cue(n), at);
    }
    if turn == Turn::Back {
        call(w, super::tale::AGAIN[1 - first]);
    }
    if turn == Turn::Set {
        light(w, SET);
        let works = &mut w.level.floor_mut().summit.hoist;
        (works.stage, works.set, works.work) = (Stage::After, 1, [false; 2]);
    }
}

/// 등이 꺼지는 것을 비추는 화면이 켜지는 때와 그 길이. 두 사람이 아직 줄 곁에 있을 때 시작해 마을의 불이 꺼질 때까지다.
pub const FAR: u32 = 24;
pub const DIM: u32 = 230;
/// 남쪽에서 서쪽 골짜기를 내려다본다. 두 사람과 돌과 돌집이 오른쪽에, 마을이 마루의 가장자리 너머 왼쪽에 든다.
fn darkening() -> View {
    View::Fixed(Eye { lens: 66.0, ..Eye::new(spot(CRANE, 21.0, 280.0, 27.0), spot(CRANE, 12.0, 210.0, 12.0)) })
}

/// 등이 꺼지는 것을 비추는 동안의 화면.
pub(super) fn dimming(w: &World) -> Option<View> {
    w.reveal.filter(|_| (FAR..FAR + DIM).contains(&works(w).set)).map(|_| darkening())
}

fn after(w: &mut World) {
    let works = &mut w.level.floor_mut().summit.hoist;
    works.y += (DECK - works.y).clamp(-0.02, 0.02);
    works.set = (works.set + 1).min(OVER + 1);
    let (set, door, strut, shown) = (works.set, works.door, works.strut, works.shown);
    if set == FAR && !shown {
        w.level.floor_mut().summit.hoist.shown = true;
        w.moment(darkening(), DIM);
    }
    let rung = set.checked_sub(TOLL).filter(|t| t % EVERY == 0 && t / EVERY < TOLLS);
    if let Some(n) = rung {
        let c = w.players.iter().flatten().next().map_or(Vec3::ZERO, |p| p.pos);
        // 북탑은 북쪽 멀리 있다. 어디서 듣든 같은 크기다.
        w.notify(Event::Cue(super::stair::BELL), c + Vec3::new(0.0, 4.0, -14.0));
        if n / EVERY + 1 == TOLLS {
            call(w, super::tale::SEVEN);
        }
    }
    if set == OPEN {
        w.notify(Event::Cue(UNSEAL), crane::out().0 + Vec3::Y);
    }
    if set >= FALLEN {
        w.level.blocks[strut].center.y = -200.0;
    }
    if set >= CLEAR {
        w.level.blocks[door].center.y = -200.0;
        if w.room() == Some(CRANE) {
            crate::glass::cross(w, 0);
        }
    }
}

/// 혼자일 때 짝의 몸. 먼저 올라와 제 물레 앞에서 기다린다.
fn shade(w: &mut World) {
    let Some(i) = w.players.iter().position(Option::is_some).filter(|_| w.solo() && w.room() == Some(CRANE)) else { return };
    let me = near_feet(w, i);
    let works = works(w);
    let (stage, set, covering) = (works.stage, works.set, works.covers[i] > 0 && works.covers[i] < COVER);
    let axis = spot(CRANE, 0.0, 0.0, DECK);
    let (to, facing, pose) = match stage {
        Stage::Rig | Stage::Raise | Stage::Swing | Stage::Lower => {
            // 주인공이 짝의 물레에 섰으면 짝은 다른 쪽을 맡는다.
            let s = w.players[i].as_ref().and_then(at).map_or(1 - i, |s| 1 - s);
            let (to, out) = winches()[s];
            (to, out, if works.work[s] && stage != Stage::Rig { Pose::Pull } else { Pose::Look })
        }
        Stage::After if set > DARK + 60 => {
            // 문까지 남은 길이 주인공보다 조금 짧게 앞서 걷다가 문 앞에서 기다린다.
            let [mine, other] = [i, 1 - i].map(|i| &crane::HOME[i][0][..]);
            let long = |road: &[Vec3]| super::gone(road, road[road.len() - 1]);
            // 버팀목이 빠지기 전에는 그 앞에서 기다린다.
            let left = (long(mine) - super::gone(mine, me) - 1.2).clamp(if set < FALLEN { 3.4 } else { 1.4 }, 6.0);
            let (to, dir) = super::walk(other, long(other) - left);
            (to, dir, Pose::Look)
        }
        _ => {
            // 주인공이 선 줄의 다른 쪽.
            let n = usize::from(me.distance(rope(0)) < me.distance(rope(1)));
            let to = rope(n);
            (to, if covering { me - to } else { axis - to }, if works.work[1 - i] { Pose::Pull } else { Pose::Look })
        }
    };
    mate(w, to, facing, pose);
}

/// 마루의 화면. 세 화면이 모두 남쪽 바깥에서 안을 보므로 앞은 늘 안쪽이다.
pub(super) fn view(w: &World, i: usize) -> Option<View> {
    let works = works(w);
    let p = w.players[i].as_ref()?;
    let high = p.pos.y > DECK - 0.5 && polar(CRANE, p.pos)[0] < WALL[1];
    if !high || works.set > DARK + 20 {
        return None;
    }
    let eye = |eye: (f32, f32, f32), look: (f32, f32, f32), lens: f32| Some(View::Fixed(Eye { lens, ..Eye::new(spot(CRANE, eye.0, eye.1, eye.2), spot(CRANE, look.0, look.1, look.2)) }));
    // 놓고 떠난 사람을 따라 빈 줄만 비추지 않는다.
    if works.stage >= Stage::Ask && works.close && (works.set == 0 || polar(CRANE, p.pos)[0] < 4.2) {
        return eye((8.6, 252.0, 22.5), (1.0, 252.0, 21.45), 36.0);
    }
    if !works.arrived[i] {
        return None;
    }
    // 바닥의 돌과 마루의 두 사람을 팔의 옆에서 함께 담는 데까지 다가간다. 머리는 상태판의 밑에 있다.
    if works.stage <= Stage::Raise && works.y < TIERS[2] + 5.0 {
        return eye((16.0, 240.0, 34.0), (4.0, 254.0, 14.0), 64.0);
    }
    if works.stage <= Stage::Swing {
        return eye((24.0, 255.0, 29.0), (7.0, 254.0, 20.6), 46.0);
    }
    // 돌이 테 위에 왔으면 더 다가간다.
    eye((19.0, 255.0, 27.0), (4.0, 254.0, 22.0), 44.0)
}

/// `i`가 지금 눌러야 하는 것과 그 그림이 뜰 자리.
pub fn calls(w: &World, i: usize) -> Option<(Vec3, Press)> {
    let p = w.players[i].as_ref().filter(|p| p.active())?;
    let works = works(w);
    let head = Some(feet(p) + Vec3::Y * 2.3);
    let lone = away(w, i, PATIENCE);
    let post = at(p);
    let press = match works.stage {
        Stage::Rig => (lone && post.is_some() && !works.rigged[0] || post == Some(usize::from(works.rigged[0]))).then_some(Press::Tap),
        // 혼자면 문 앞에서 손을 펴는 것이 함께 쥐는 것이다. 흔들림이 멎으면 다시 쥔다.
        Stage::Raise if lone && post.is_some() => Some(if (before(works.y) || within(works.y)) && sways(works, !p.held.spell, FIT * 0.7) { Press::Let } else { Press::Hold }),
        Stage::Raise => match (post?, p.held.spell) {
            (0, _) => Some(Press::Hold),
            (_, held) if sways(works, held, 0.15) => Some(Press::Hold),
            // 다 멎었는데 쥐고 있으면 돌이 오르지 못한다.
            (_, held) => held.then_some(Press::Let),
        },
        Stage::Swing => (post == Some(0) || lone && post.is_some()).then_some(Press::Hold),
        Stage::Lower => (post == Some(1) || lone && post.is_some()).then_some(Press::Hold),
        Stage::Cover if works.close && works.covers[1 - i] == 0 => {
            // 짝의 허리 위에 뜬다.
            let mate = w.players[1 - i].as_ref().map(feet).or_else(|| w.shade().map(|s| s.feet))?;
            return Some((mate + Vec3::Y * 1.5, Press::Tap));
        }
        Stage::Grip if works.close => Some(if works.hands.tight >= READY { Press::Let } else { Press::Hold }),
        _ => None,
    }?;
    head.map(|at| (at, press))
}

/// 저절로 하는 사람. 1P가 감고 2P가 문 앞에서 잡는다.
pub(super) fn bot(b: &Bot) -> Option<Input> {
    let works = works(b.w);
    let here = b.feet();
    let spell = |on: bool| Some(Input { spell: on, ..Input::default() });
    // 버팀목이 빠질 때까지 그 앞에서 기다린다.
    if works.stage == Stage::After && works.set < FALLEN && b.p.pos.x < super::SPANS[CRANE][1] && here.distance(crane::out().0) < 3.6 {
        return spell(false);
    }
    if here.y < DECK - 0.5 || b.p.pos.x > super::SPANS[CRANE][1] || works.stage == Stage::After {
        return None;
    }
    if works.stage >= Stage::Ask {
        // 멀리서는 길을 따라온다.
        if here.distance(rope(b.i)) > 4.0 {
            return None;
        }
        if here.distance(rope(b.i)) > 1.0 {
            return Some(b.walk(rope(b.i) + Vec3::Y * crate::RADIUS));
        }
        return match works.stage {
            Stage::Cover => spell(works.close && works.covers[1 - b.i] == 0 && !b.p.held.spell),
            // 둘이 조금 어긋나게 뗀다.
            Stage::Grip => spell(works.fresh[b.i] && works.hands.tight < READY + [10, 25][b.i] && works.hands.off < 15),
            _ => spell(false),
        };
    }
    at(b.p)?;
    let lone = away(b.w, b.i, PATIENCE);
    let brake = before(works.y) && works.sway > 0.1;
    match works.stage {
        Stage::Rig => spell((lone || at(b.p) == Some(usize::from(works.rigged[0]))) && !b.p.held.spell),
        Stage::Raise => spell(if lone { !brake } else { b.i == 0 || brake }),
        Stage::Swing => spell(lone || b.i == 0),
        _ => spell(lone || b.i == 1),
    }
}
