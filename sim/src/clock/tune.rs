//! 오르골: 저절로 도는 통에 박힌 이를 밟고 오르는 방. 이 기계만은 태엽이 멎게 하지 못하고 잠깐 거들거나 붙들 뿐이다.
//!
//! 통은 이를 싣고 제 빠르기로 돈다. 1P의 태엽은 재촉하고, 2P의 태엽은 붙들어 세운다. 벽에서 뻗은 빗 셋은 이가 다섯씩 묶인 토막의 넷을 제자리에서 훑어, 거기 선 사람을 떨어뜨린다.
//! 어느 자리에 세워 두어도 빗 하나는 길을 막으므로, 쉬는 이에서 통을 돌려 다음 토막을 튼 다음 붙들고 오른다. 둘을 함께 조였다 놓으면 빗이 튕겨 벽으로 물러났다가 천천히 돌아온다.
//! 혼자면 태엽은 붙들기만 하고, 붙들었다 놓을 때마다 빗이 튕긴다.
//! 모두 꼭대기에 서면 곡이 멎고, 열두 박 동안 저마다의 빛깔이 켜질 때 제 태엽을 두드린다. 문은 그 열두 박만이 연다. 혼자면 짝의 여섯은 쉬는 박이다.

use std::f32::consts::TAU;

use glam::{Quat, Vec3};

use super::arbor::{self, Arbor, COCKED, Lone, Turn};
use super::halls::{ORGEL, SONG, SPANS, at, camps, fruits};
use crate::camera::{ORBIT, Shot, View, Way};
use crate::castle::HEDGE;
use crate::level::{Block, Level, Look, SwitchKind};
use crate::rpg::Event;
use crate::turn::Motion;
use crate::{Input, Player, RADIUS, World};

/// 통의 축. 탑의 벽과 통의 반지름, 통의 높이.
pub const AXIS: Vec3 = Vec3::new(20.0, 0.0, 0.0);
pub const WALL: f32 = 19.6;
pub const DRUM: (f32, f32) = (7.0, 40.0);
/// 벽을 따라 두른 단이 시작하는 반지름과 윗면. 여기서 첫 이에 오른다.
pub const RIM: (f32, f32) = (15.0, 1.2);
/// 통에 박힌 이. 하나마다 이만큼 높고, 이만큼(도) 돌아가 있다.
pub const TEETH: usize = 16;
pub const RISE: f32 = 2.5;
pub const STEP: f32 = 30.0;
/// 이의 처음과 끝 반지름, 두께, 폭의 절반. 뒤의 것은 다섯마다 하나인 쉬는 이다.
pub const REACH: [f32; 2] = [6.7, 13.0];
pub const THICK: f32 = 0.5;
pub const HALF: [f32; 2] = [1.7, 2.3];
/// 처음에 첫 이가 있는 각도(도).
const START: f32 = 235.0;
/// 통이 저절로 한 바퀴 도는 틱과, 재촉하면 빨라지는 배수.
pub const LAP: u32 = 960;
const HURRY: f32 = 2.5;
/// 빗이 선 각도(도)와, 빗의 이가 쓸 때 위아래로 남기는 틈.
pub const COMBS: [f32; 3] = [40.0, 310.0, 220.0];
pub const TINE: (f32, f32) = (0.32, 1.85);
/// 튕겨 물러나는 거리와, 물러나 있는 틱.
pub const RECOIL: f32 = 6.6;
pub const FOLDED: u32 = 270;
/// 벽에 붙은 쉬는 단: 각도(도)와 나란한 이의 차례.
pub const LEDGES: [(f32, usize); 2] = [(352.0, 5), (262.0, 10)];
/// 꼭대기에서 두드릴 태엽의 차례와, 한 박의 틱, 앞뒤로 봐주는 틱, 첫 박까지의 틱.
pub const NOTES: [usize; 12] = [0, 1, 0, 1, 0, 0, 1, 1, 0, 1, 0, 1];
pub const BEAT: u32 = 40;
pub const GRACE: u32 = 10;
pub const READY: u32 = 100;
/// 이만큼 맞히면 문이 열리고, 이만큼 해 보았으면 그냥 열린다.
pub const ENOUGH: usize = 9;
/// 혼자면 제 여섯 가운데 이만큼이다. 쉬는 박을 두드리면 하나씩 깎인다.
pub const LONE: usize = 4;
pub const TRIES: u32 = 3;
/// 통의 돌기가 튕기는 음. `Event::Cue`의 차례로는 일곱 번째부터다.
const TUNE: [u8; 16] = [0, 2, 4, 3, 1, 3, 2, 0, 1, 4, 3, 2, 4, 1, 2, 0];
const PLUCK: u8 = 7;
pub const WRONG: u8 = 12;

/// 오르골의 기억. 통의 자리는 `Floor::sets`에 있다.
#[derive(Clone, Default, Debug)]
pub struct Tune {
    pub arbor: Arbor,
    /// 통과 이의 벌.
    pub set: usize,
    /// 통이 간 바퀴의 나머지와, 저절로 도는 빠르기의 몇 배로 돌고 있는지.
    pub turn: f32,
    pub pace: f32,
    /// 빗 셋의 벌과, 튕겨 나간 빗이 돌아오기까지 남은 틱.
    pub combs: [usize; 3],
    pub folded: u32,
    /// 두 사람이 마지막으로 디딘 이.
    seats: [Option<usize>; 2],
    /// 꼭대기의 열두 박이 시작한 지 흐른 틱과, 박마다의 맞고 틀림, 지금까지 해 본 수.
    pub beat: u32,
    pub hits: [Option<bool>; 12],
    pub tries: u32,
    /// 지난 틱에 혼자였는지. 짝이 나가는 때를 안다.
    solo: bool,
    /// 지난 틱에 두드리고 있던 태엽.
    held: [bool; 2],
    /// 꼭대기를 비추는 구역. 박마다 다가간다.
    zone: usize,
}

/// 축에서 `degrees`쪽으로 `far`만큼 떨어진 자리. 0이면 동쪽이고 위에서 보아 시계 반대로 돈다.
pub fn around(degrees: f32, far: f32, y: f32) -> Vec3 {
    at(ORGEL, AXIS.x, y, AXIS.z) + Quat::from_rotation_y(degrees.to_radians()) * Vec3::X * far
}

/// 통이 `turn`바퀴 돌았을 때 `n`번 이의 각도(도)와 윗면의 높이. 통은 이를 밟고 오르는 쪽의 반대로 돈다.
pub fn angle(n: usize, turn: f32) -> f32 {
    START + STEP * n as f32 - 360.0 * turn
}
pub fn height(n: usize) -> f32 {
    (n + 1) as f32 * RISE
}
/// 다섯마다 하나는 넓고, 빗이 닿지 않는다.
pub fn rests(n: usize) -> bool {
    n.is_multiple_of(5)
}

/// 이를 밟고 오르는 사람 앞에 빗이 있는지. `n`은 지금 선 이고, 쉬는 이면 다음 토막을 본다.
pub fn barred(n: usize, turn: f32) -> bool {
    let k = n / 5;
    if k > 2 {
        return false;
    }
    let first = if rests(n) { n + 1 } else { n };
    let off = (COMBS[k] - angle(first, turn) + 24.0).rem_euclid(360.0);
    off < (k * 5 + 4 - first) as f32 * STEP + 24.0 + 15.0
}

/// 지금 빗이 막아 기다려야 하는지. 튕겨 나간 빗은 한동안 막지 않는다.
pub fn blocked(w: &World, n: usize) -> bool {
    let tune = &w.level.floor.as_ref().expect("방 안이다").clock.tune;
    barred(n, tune.turn) && tune.folded < if rests(n) { 230 } else { 60 }
}

pub(super) fn build(l: &mut Level) {
    let (west, mid) = (SPANS[ORGEL][0], at(ORGEL, AXIS.x, 0.0, AXIS.z));
    let (radius, high) = DRUM;
    // 네모난 바닥은 모서리가 둥근 벽을 뚫고 나간다. 벽 쪽은 두른 단이 덮으므로 그 안만 깐다.
    for (x, z) in [([-11.5, 11.5], 15.5), ([-15.5, -11.5], 11.5), ([11.5, 15.5], 11.5)] {
        l.ground(x.map(|x| mid.x + x), [-z, z]);
    }
    l.fence(SPANS[ORGEL], [-20.0, 20.0], [HEDGE; 4]);
    let boxed = |l: &mut Level, center: Vec3, half: Vec3, degrees: f32, look: Look| {
        l.blocks.push(Block { center, half, rot: Quat::from_rotation_y(degrees.to_radians()), look });
        l.blocks.len() - 1
    };
    // 둥근 벽과, 벽을 따라 두른 단. 단은 화면 쪽이 `ChimeRim`으로 그리고, 되돌아올 발판이 되도록 윗면만 보이는 것으로 친다.
    for k in 0..16 {
        let turn = k as f32 * 22.5;
        let wide = (WALL + 0.6) * (std::f32::consts::PI / 16.0).tan();
        boxed(l, around(turn, WALL + 0.5, 28.0), Vec3::new(0.5, 32.0, wide), turn, Look::Unseen);
        for (low, high, look) in [(0.0, RIM.1 - 0.2, Look::Unseen), (RIM.1 - 0.2, RIM.1, Look::Stage)] {
            boxed(l, around(turn, (RIM.0 + WALL) / 2.0 + 0.2, (low + high) / 2.0), Vec3::new((WALL - RIM.0) / 2.0 + 0.2, (high - low) / 2.0, wide), turn, look);
        }
    }
    // 상자 여섯을 겹친 열두모 기둥
    let round = |l: &mut Level, low: f32, high: f32| -> Vec<usize> {
        let (sin, cos) = 15f32.to_radians().sin_cos();
        (0..6).map(|k| boxed(l, mid.with_y((low + high) / 2.0), Vec3::new(radius * cos, (high - low) / 2.0, radius * sin), 30.0 * k as f32, Look::Stage)).collect()
    };
    // 뚜껑은 통과 함께 돌지 않는다.
    round(l, high - 0.6, high);
    let mut drum = round(l, 0.0, high - 0.62);
    for n in 0..TEETH {
        let half = Vec3::new((REACH[1] - REACH[0]) / 2.0, THICK / 2.0, HALF[usize::from(rests(n))]);
        drum.push(boxed(l, around(angle(n, 0.0), (REACH[0] + REACH[1]) / 2.0, height(n) - THICK / 2.0), half, angle(n, 0.0), Look::Stage));
    }
    let set = l.turning(&drum, Motion::Turn { at: mid, axis: Vec3::Y, angle: -TAU }, Vec3::new(west + 3.0, RIM.1, 1.5));
    for (k, turn) in COMBS.into_iter().enumerate() {
        let mut comb = vec![];
        for n in k * 5 + 1..k * 5 + 5 {
            let (low, tall) = (height(n) + TINE.0, TINE.1 - TINE.0);
            comb.push(boxed(l, around(turn, (7.3 + 14.5) / 2.0, low + tall / 2.0), Vec3::new((14.5 - 7.3) / 2.0, tall / 2.0, 0.28), turn, Look::Stage));
        }
        let (low, high) = (height(k * 5 + 1) - 1.0, height(k * 5 + 4) + 2.6);
        comb.push(boxed(l, around(turn, (14.5 + WALL) / 2.0, (low + high) / 2.0), Vec3::new((WALL - 14.5) / 2.0, (high - low) / 2.0, 0.5), turn, Look::Stage));
        let back = Quat::from_rotation_y(turn.to_radians()) * Vec3::X * RECOIL;
        l.floor_mut().clock.tune.combs[k] = l.turning(&comb, Motion::Slide(back), Vec3::new(west + 3.0, RIM.1, 1.5));
    }
    for (turn, n) in LEDGES {
        boxed(l, around(turn, 16.6, height(n) - 0.4), Vec3::new(3.0, 0.4, 2.6), turn, Look::Stage);
    }
    l.switch(SwitchKind::Landing, SONG, at(ORGEL, AXIS.x, high + 5.0, -5.0));

    let ledge = |k: usize| around(LEDGES[k].0, 16.4, height(LEDGES[k].1)) - Vec3::X * SPANS[ORGEL][0];
    let spot = |p: Vec3| (p.x - 0.7, p.y, p.z - 0.5);
    camps(l, ORGEL, &[(4.0, RIM.1, 3.0), spot(ledge(0)), spot(ledge(1)), (17.6, high, 2.6)]);
    // 단을 따라 돌며 줍고, 꼭대기로 갈수록 빗과 멀어진다.
    let floor = l.floor_mut();
    floor.coins.extend([130.0, 120.0, 110.0, 230.0, 240.0, 250.0].map(|a| around(a, 17.4, RIM.1 + 0.8)));
    floor.coins.extend(LEDGES.iter().flat_map(|&(a, n)| [-5.0, 5.0].map(|by| around(a + by, 18.0, height(n) + 0.8))));
    let [a, b] = [0, 1].map(ledge);
    fruits(l, ORGEL, &[(33.0, RIM.1, 12.0, true), (a.x + 1.5, a.y, a.z + 1.4, false), (b.x + 1.4, b.y, b.z + 1.5, false), (24.5, high, 2.0, false)]);

    // 꼭대기에서는 북쪽의 문과 열두 음을 함께 본다.
    let floor = l.floor_mut();
    (floor.clock.tune.set, floor.clock.tune.zone) = (set, floor.zones.len());
    l.both(at(ORGEL, AXIS.x - 7.3, high - 0.3, -7.3), at(ORGEL, AXIS.x + 7.3, 60.0, 7.3), top(FAR[0]));
    // 통을 바라보며 함께 돈다. 혼자 뒤에 남아도 통에 가리지 않게 저마다의 화면이다.
    l.shot(at(ORGEL, -1.0, -20.0, -30.0), at(ORGEL, 41.0, 60.0, 30.0), View::Chase { way: Way::Round { axis: mid, turn: 0.0 }, shot: Shot { back: 14.0, up: 5.0, ahead: 2.0, aim: 1.6, solid: false, ..ORBIT } });
    l.floor_mut().reveals.push((ORGEL, View::track([at(ORGEL, 10.0, 6.0, 33.0), at(ORGEL, -8.0, 13.0, 27.0)], [at(ORGEL, 20.0, 31.0, 0.0), at(ORGEL, 17.0, 9.0, 0.0)])));
    let door = at(ORGEL, AXIS.x, high, -4.6);
    l.beat(SONG, 80, View::track([door + Vec3::new(3.5, 5.2, 15.5), door + Vec3::new(1.5, 4.0, 13.0)], [door + Vec3::Y * 2.6, door + Vec3::Y * 2.4]));
}

/// 꼭대기의 화면이 축에서 물러난 거리. 열두 박을 지나며 다가가고, 흔들림이 적은 설정에서는 가운데 것으로 머문다.
const FAR: [f32; 3] = [18.0, 15.0, 16.5];

/// 뚜껑은 좁아 멈춘 눈에도 모두 담긴다. 둘이어도 활의 꼭대기와 박을 알리는 추가 상태판 밑에 온전히 든다.
fn top(back: f32) -> View {
    let v = |y, z| at(ORGEL, AXIS.x, DRUM.1 + y, z);
    View::fixed(v(5.0, back), v(2.7, -6.0))
}

/// `p`가 꼭대기의 뚜껑에 섰거나 그 위에서 뛰는지.
pub fn atop(p: Vec3) -> bool {
    (p - at(ORGEL, AXIS.x, p.y, AXIS.z)).length() < DRUM.0 + 0.4 && p.y > DRUM.1
}

/// 모두 꼭대기에 올랐는지. 그동안 통은 멎는다.
pub fn gathered(w: &World) -> bool {
    let mut who = w.players.iter().flatten().peekable();
    who.peek().is_some() && who.all(|p| atop(if p.active() { p.pos } else { p.safe }))
}

/// `p`에 선 사람이 딛고 있는 이.
pub fn tooth(w: &World, p: Vec3) -> Option<usize> {
    let turn = w.level.floor.as_ref()?.clock.tune.turn;
    let n = ((p.y - RADIUS) / RISE - 1.0).round();
    let n = Some(n as usize).filter(|&n| n < TEETH && p.y > RISE && (p.y - RADIUS - height(n)).abs() < 0.3)?;
    let off = Quat::from_rotation_y(-angle(n, turn).to_radians()) * (p - at(ORGEL, AXIS.x, p.y, AXIS.z));
    (off.x > REACH[0] && off.x < REACH[1] + RADIUS && off.z.abs() < HALF[usize::from(rests(n))] + RADIUS).then_some(n)
}

/// 지금 두드릴 음과, 그 박까지 남은 틱.
pub fn due(tick: u32) -> (usize, i32) {
    let n = ((tick as i32 - READY as i32 + BEAT as i32 / 2).max(0) / BEAT as i32).min(11);
    (n as usize, READY as i32 + n * BEAT as i32 - tick as i32)
}

/// 높은 데서 놓쳐 떨어지는 중인지. 바닥까지 떨어뜨리지 않고 방울로 감싼다.
pub(super) fn dropped(p: &Player) -> bool {
    p.active() && p.pos.y - RADIUS < p.stood - 5.0 && p.stood > 6.0 && p.hook.is_none() && !p.gliding
}

pub(super) fn step(w: &mut World) {
    let hands = arbor::hands(w, [at(ORGEL, -1.0, -4.0, -21.0), at(ORGEL, 41.0, 60.0, 21.0)]);
    let (here, solo, up) = (w.room() == Some(ORGEL), w.solo(), gathered(w));
    let tune = &mut w.level.floor_mut().clock.tune;
    let taut = tune.arbor.taut;
    let struck = tune.arbor.read(hands, solo.then_some(Lone { slack: 0.0, cock: true }), LAP) == Turn::Strike;
    if !here {
        return;
    }
    let cocked = tune.arbor.taut == COCKED && taut < COCKED;
    tune.folded = if struck && !up { FOLDED } else { tune.folded.saturating_sub(1) };
    let (combs, folded) = (tune.combs, tune.folded);
    let goal = match tune.arbor.keys {
        _ if up => 0.0,
        [_, true] => 0.0,
        [true, _] => HURRY,
        _ => 1.0,
    };
    // 무거운 통이라 빠르기가 천천히 바뀐다.
    tune.pace += (goal - tune.pace).clamp(-0.06, 0.06);
    let (set, was, by) = (tune.set, tune.turn, tune.pace / LAP as f32);
    let now = (was + by).fract();
    if w.turn(set, now) {
        let floor = w.level.floor_mut();
        floor.clock.tune.turn = now;
        // 한 바퀴를 넘기는 틱에도 그림이 거꾸로 감기지 않는다.
        floor.sets[set].was = now - by;
        let pin = |turn: f32| (turn * 32.0) as usize;
        if pin(now) != pin(was) {
            let n = pin(now) % TUNE.len();
            w.notify(Event::Cue(PLUCK + TUNE[n]), around(COMBS[n % 3], 9.0, height(n % 3 * 5 + 2)));
        }
    } else {
        w.level.floor_mut().clock.tune.pace = 0.0;
    }
    // 돌아오는 빗은 거기 선 사람을 밀어낼 만큼만 느리다.
    combs.into_iter().for_each(|n| _ = if folded > 70 { w.turn_to(n, 1.0, 24) } else { w.turn_to(n, 0.0, 70) });
    if !up && (struck || cocked) {
        w.notify(Event::Cue(if struck { 2 } else { 1 }), around(270.0, 10.0, w.players.iter().flatten().map(|p| p.pos.y).fold(0.0, f32::max)));
    }
    beats(w, hands, up);
    // 떨어진 사람은 바닥까지 가지 않고, 마지막으로 지난 쉬는 이로 돌아온다.
    for i in 0..2 {
        let Some(p) = &w.players[i] else { continue };
        let (pos, landed, falling) = (p.pos, p.active() && p.ground.is_some(), dropped(p));
        let on = tooth(w, pos).filter(|_| landed);
        let tune = &mut w.level.floor_mut().clock.tune;
        let turn = tune.turn;
        tune.seats[i] = on.or(tune.seats[i].filter(|_| !landed));
        let spot = tune.seats[i].map(|n| n - n % 5).map(|n| around(angle(n, turn), 10.6 + i as f32 * 1.6 - 0.8, height(n) + RADIUS));
        let Some(p) = &mut w.players[i] else { continue };
        p.safe = spot.unwrap_or(p.safe);
        if falling {
            p.catch(solo);
        }
    }
}

/// 맞힌 박의 수에서, 두드린 쉬는 박의 수를 뺀 것.
fn good(hits: &[Option<bool>; 12], rest: [bool; 12]) -> usize {
    let count = |hit: bool, rests: bool| hits.iter().zip(rest).filter(|(h, r)| **h == Some(hit) && *r == rests).count();
    count(true, false).saturating_sub(count(false, true))
}

/// 꼭대기의 열두 박. 켜지는 빛깔이 제 것일 때 태엽을 두드린다.
fn beats(w: &mut World, hands: [Option<Input>; 2], up: bool) {
    let (open, solo, calm) = (w.level.group_on(SONG, w.tick), w.solo(), w.calm);
    let rest = NOTES.map(|i| solo && w.players[i].is_none());
    let floor = w.level.floor_mut();
    let tune = &mut floor.clock.tune;
    let down = hands.map(|h| h.is_some_and(|h| h.spell));
    let struck: [bool; 2] = std::array::from_fn(|i| down[i] && !tune.held[i]);
    tune.held = down;
    if solo && !tune.solo {
        // 나간 짝이 놓친 박은 남은 사람이 쉬는 박을 두드린 것이 아니다.
        tune.hits.iter_mut().zip(rest).for_each(|(h, r)| if r { *h = None });
    }
    tune.solo = solo;
    let mut cues = vec![];
    if !up || open {
        (tune.beat, tune.hits) = (0, [None; 12]);
    } else {
        tune.beat += 1;
        let (n, left) = due(tune.beat);
        let tap = if rest[n] { struck.contains(&true) } else { struck[NOTES[n]] };
        if tap && tune.hits[n].is_none() && left < BEAT as i32 / 2 {
            tune.hits[n] = Some(!rest[n] && left.unsigned_abs() <= GRACE);
            cues.push(if tune.hits[n] == Some(true) { PLUCK + TUNE[n] } else { WRONG });
        }
        for k in 0..12 {
            // 지나간 쉬는 박은 짝이 막 들어와도 틀린 것이 되지 않는다.
            if !rest[k] && tune.hits[k].is_none() && tune.beat == READY + k as u32 * BEAT + GRACE + 1 {
                tune.hits[k] = Some(false);
                cues.push(WRONG);
            }
        }
    }
    let done = tune.beat > READY + 11 * BEAT + GRACE + 20;
    let good = good(&tune.hits, rest);
    if done {
        tune.tries += 1;
        (tune.beat, tune.hits) = (0, [None; 12]);
    }
    let win = done && (good >= if solo { LONE } else { ENOUGH } || tune.tries >= TRIES);
    let past = if tune.beat < READY { 0 } else { (tune.beat - READY) / BEAT + 1 };
    let back = if calm { FAR[2] } else { FAR[0] + (FAR[1] - FAR[0]) * past.min(12) as f32 / 12.0 };
    floor.zones[tune.zone].view = top(back);
    let door = at(ORGEL, AXIS.x, DRUM.1 + 5.0, -5.0);
    if win {
        w.level.switches.iter_mut().filter(|s| s.group == SONG).for_each(|s| s.on_until = u32::MAX);
        cues.push(5);
    } else if done {
        cues.push(3);
    }
    cues.into_iter().for_each(|n| w.notify(Event::Cue(n), door));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clock::court::tests::{master, put, solve, wild, world};

    const TEAMS: [&[usize]; 3] = [&[0], &[1], &[0, 1]];
    const SPELL: Input = Input { spell: true, ..Input::IDLE };

    fn out(w: &World) -> bool {
        w.room() != Some(ORGEL)
    }

    /// 통을 `turn`까지 돌려 놓는다.
    fn set(w: &mut World, turn: f32) {
        let n = w.level.floor_mut().clock.tune.set;
        for k in 1..=300 {
            w.settle_sets();
            assert!(w.turn(n, turn * k as f32 / 300.0));
        }
        w.level.floor_mut().clock.tune.turn = turn;
    }

    #[test]
    fn every_team_climbs_the_drum() {
        for who in TEAMS {
            let mut w = world(ORGEL, who);
            let trip = solve(&mut w, out, None, &format!("{who:?}"));
            println!("{who:?} 오르골 {:.1}초, 가장 오래 손 놓은 {:.1}초, 다침 {} 추락 {}", trip.ticks as f32 / 60.0, trip.idle as f32 / 60.0, trip.hits, w.falls);
            assert!(trip.idle < 5 * 60 && trip.hits == 0 && w.falls == 0 && trip.ticks < 75 * 60, "{who:?} {} {} {}", trip.idle, trip.hits, w.falls);
        }
    }

    #[test]
    fn leaving_the_drum_midway_strands_no_one() {
        for (i, gone) in (0..2).flat_map(|i| (30..2400).step_by(80).map(move |t| (i, t))) {
            for back in [gone + 90, gone + 420, u32::MAX] {
                let note = format!("{i} {gone} {back}");
                let trip = solve(&mut world(ORGEL, &[0, 1]), out, Some((i, gone, back)), &note);
                assert!(trip.idle < 5 * 60, "{note} {}", trip.idle);
            }
        }
    }

    /// 어디에 흩어져 있고 통이 어떻게 멎어 있어도 꼭대기에 모인다.
    #[test]
    fn the_drum_goes_on_from_anywhere() {
        for turn in [0.0, 0.2, 0.45, 0.7, 0.9] {
            let spots = [around(180.0, 17.4, RIM.1), around(20.0, 14.2, 0.0), around(angle(3, turn), 10.5, height(3)), around(angle(8, turn), 10.5, height(8)), around(LEDGES[1].0, 16.6, height(10)), at(ORGEL, 20.0, DRUM.1, 0.0)];
            for (n, (a, b)) in spots.iter().flat_map(|a| spots.iter().map(move |b| (*a, *b))).enumerate() {
                let mut w = world(ORGEL, &[0, 1]);
                set(&mut w, turn);
                put(&mut w, 0, a);
                put(&mut w, 1, b + Vec3::Y * 0.1);
                let trip = solve(&mut w, out, None, &format!("{n} {turn}"));
                assert!(trip.ticks < 80 * 60, "{n} {turn} {}", trip.ticks);
            }
        }
    }

    /// 재주를 다 배우고 마구 뛰어도 문은 모두 꼭대기에 선 열두 박만이 연다.
    #[test]
    fn only_the_twelve_beats_open_the_door() {
        for (i, seed) in (0..2).flat_map(|i| (1..40u32).map(move |s| (i, s))) {
            let mut w = world(ORGEL, &[i]);
            master(&mut w);
            w.level.floor_mut().passages.clear();
            let from = [around(180.0, 17.4, RIM.1), around(angle(5, 0.0), 10.5, height(5)), around(angle(12, 0.0), 10.5, height(12)), at(ORGEL, 20.0, DRUM.1, 2.0)][seed as usize % 4];
            put(&mut w, i, from);
            let mut dice = seed.wrapping_mul(0x9e37_79b9) | 1;
            let (mut input, mut tried) = (Input::IDLE, 0);
            for t in 0..1500 {
                if t % 11 == 0 {
                    input = wild(&mut dice);
                    (input.spell, input.other) = (dice >> 21 & 1 == 0, dice >> 24 & 3 == 0);
                }
                let mut inputs = [Input::IDLE; 2];
                inputs[i] = input;
                w.heroes[i].hp = 100.0;
                let good = good(&w.level.floor_mut().clock.tune.hits, NOTES.map(|n| n != i));
                w.step(inputs);
                tried = tried.max(w.level.floor_mut().clock.tune.tries);
                let p = w.players[i].as_ref().unwrap().pos;
                assert!(w.room() == Some(ORGEL) && (p - at(ORGEL, AXIS.x, p.y, 0.0)).length() < WALL + 0.1, "{i} {seed} {t} {p}");
                if w.level.group_on(SONG, w.tick) {
                    assert!((good >= LONE || tried >= TRIES) && gathered(&w), "{i} {seed} {t} {good} {tried}");
                    break;
                }
            }
        }
        // 짝이 밑에 있으면 곡이 멎지 않는다.
        let mut w = world(ORGEL, &[0, 1]);
        put(&mut w, 0, at(ORGEL, 20.0, DRUM.1, 0.0));
        (0..400).for_each(|_| w.step([Input::IDLE; 2]));
        let tune = &w.level.floor_mut().clock.tune;
        assert!(tune.beat == 0 && tune.pace == 1.0);
    }

    /// 아홉을 맞히면 바로 열리고, 하나도 못 맞혀도 세 번이면 열린다. 제 빛깔이 아닌 때 누르는 것은 틀린 것이 아니다.
    #[test]
    fn nine_of_twelve_opens_and_so_does_the_third_try() {
        for (skip, tries) in [(0, 1), (3, 1), (4, 3), (12, 3)] {
            let mut w = world(ORGEL, &[0, 1]);
            (0..2).for_each(|i| put(&mut w, i, at(ORGEL, 19.0 + 2.0 * i as f32, DRUM.1, 1.0)));
            w.step([Input::IDLE; 2]);
            while !w.level.group_on(SONG, w.tick) {
                let (n, left) = due(w.level.floor_mut().clock.tune.beat + 1);
                let press = |i: usize| if left == 6 && n >= skip && NOTES[n] == i { SPELL } else { Input::IDLE };
                w.step([press(0), press(1)]);
                assert!(w.tick < 60 * 60);
            }
            assert_eq!(w.level.floor_mut().clock.tune.tries, tries, "{skip}");
        }
    }

    /// 혼자면 제 여섯 가운데 넷이면 열린다. 짝의 박은 두드리면 하나씩 깎이고, 손 놓고 있거나 아무 때나 두드려서는 세 번을 다 채워야 열린다.
    #[test]
    fn one_player_plays_only_the_own_six() {
        // (맞히는 제 박, 두드리는 쉬는 박, 연 때까지 끝까지 간 곡)
        for (i, (own, rests, tries)) in (0..2).flat_map(|i| [(6, 0, 1), (4, 0, 1), (6, 2, 1), (3, 0, 3), (6, 3, 3), (6, 6, 3), (0, 0, 3)].map(move |c| (i, c))) {
            let mut w = world(ORGEL, &[i]);
            put(&mut w, i, at(ORGEL, 20.0, DRUM.1, 1.0));
            w.step([Input::IDLE; 2]);
            while !w.level.group_on(SONG, w.tick) {
                let (n, left) = due(w.level.floor_mut().clock.tune.beat + 1);
                let before = NOTES[..n].iter().filter(|&&k| (k == i) == (NOTES[n] == i)).count();
                let mut inputs = [Input::IDLE; 2];
                if left == 6 && before < if NOTES[n] == i { own } else { rests } { inputs[i] = SPELL }
                w.step(inputs);
                assert!(w.tick < 60 * 60);
            }
            assert_eq!(w.level.floor_mut().clock.tune.tries, tries, "{i} {own} {rests}");
        }
        // 짝이 세 박을 놓치고 나가도, 제 박을 다 맞힌 사람은 그 곡으로 연다.
        for i in 0..2 {
            let mut w = world(ORGEL, &[0, 1]);
            (0..2).for_each(|i| put(&mut w, i, at(ORGEL, 20.0, DRUM.1, 1.0)));
            w.step([Input::IDLE; 2]);
            while !w.level.group_on(SONG, w.tick) {
                let (n, left) = due(w.level.floor_mut().clock.tune.beat + 1);
                if w.players[1 - i].is_some() && NOTES[..n].iter().filter(|&&k| k != i).count() == 4 { w.leave(1 - i) }
                let mut inputs = [Input::IDLE; 2];
                if left == 6 && NOTES[n] == i { inputs[i] = SPELL }
                w.step(inputs);
                assert!(w.tick < 60 * 60);
            }
            assert_eq!((w.solo(), w.level.floor_mut().clock.tune.tries), (true, 1), "{i}");
        }
        // 박자를 듣지 않고 두드리기만 하면 어떤 빠르기로도 한 번에 열리지 않는다.
        for (i, every) in (0..2).flat_map(|i| [4, 7, 10, 15, 24, 30, 48].map(move |n| (i, n))) {
            let mut w = world(ORGEL, &[i]);
            put(&mut w, i, at(ORGEL, 20.0, DRUM.1, 1.0));
            w.step([Input::IDLE; 2]);
            while !w.level.group_on(SONG, w.tick) {
                let mut inputs = [Input::IDLE; 2];
                inputs[i].spell = w.tick % every < every / 2;
                w.step(inputs);
                assert!(w.tick < 60 * 60);
            }
            assert_eq!(w.level.floor_mut().clock.tune.tries, TRIES, "{i} {every}");
        }
    }

    /// 놓친 사람은 바닥이 아니라 지나온 쉬는 이로 돌아오고, 빗에 쓸려도 다치지 않는다.
    #[test]
    fn whoever_falls_comes_back_to_the_last_rest() {
        for (i, n) in (0..2).flat_map(|i| [6, 7, 8, 9, 11, 14].map(move |n| (i, n))) {
            let mut w = world(ORGEL, &[i]);
            w.party.skills.clear();
            put(&mut w, i, around(angle(n, 0.0), 10.5, height(n)));
            let (mut low, hp) = (f32::MAX, w.heroes[i].hp);
            for _ in 0..1300 {
                w.step([Input::IDLE; 2]);
                low = low.min(w.players[i].as_ref().unwrap().pos.y);
            }
            let p = w.players[i].as_ref().unwrap();
            assert!(p.active() && tooth(&w, p.pos) == Some(n - n % 5) && w.falls == 0 && w.heroes[i].hp > hp - 30.0, "{i} {n} {low} {}", p.pos);
            assert!(low > height(n) - 13.0);
        }
    }

    /// 둘을 함께 조였다 놓으면 빗이 벽으로 물러나 이 위에 선 사람을 쓸지 않고, 잠시 뒤에 돌아온다.
    #[test]
    fn a_strike_throws_the_combs_back() {
        let mut w = world(ORGEL, &[0, 1]);
        (0..2).for_each(|i| put(&mut w, i, around(180.0 + 6.0 * i as f32, 17.4, RIM.1)));
        let value = |w: &mut World| { let floor = w.level.floor_mut(); floor.sets[floor.clock.tune.combs[1]].value };
        (0..COCKED + 5).for_each(|_| w.step([SPELL; 2]));
        assert_eq!(value(&mut w), 0.0);
        (0..40).for_each(|_| w.step([Input::IDLE; 2]));
        assert_eq!(value(&mut w), 1.0);
        (0..FOLDED).for_each(|_| w.step([Input::IDLE; 2]));
        assert_eq!(value(&mut w), 0.0);
    }

    /// 어느 자리에 세워 두어도 토막 셋이 한꺼번에 트이지는 않지만, 하나씩은 넉넉히 트인다.
    #[test]
    fn no_single_stop_clears_all_three_combs() {
        let mut open = [0; 3];
        for k in 0..360 {
            let clear = [0, 5, 10].map(|n| !barred(n, k as f32 / 360.0));
            assert!(clear != [true; 3], "{k}");
            clear.iter().zip(&mut open).for_each(|(c, n)| *n += usize::from(*c));
        }
        assert!(open.iter().all(|&n| n > 120), "{open:?}");
    }
    /// 단의 바깥은 화면의 둥근 벽(반지름 20m의 열여섯모) 속으로 반 미터까지만 숨는다. 더 깊으면 단 위로 벽이 솟는다.
    #[test]
    fn the_rim_ends_at_the_wall() {
        let l = Level::of(crate::Place::Clock);
        let shown = 20.0 * (std::f32::consts::PI / 16.0).cos();
        let rim: Vec<_> = l.blocks.iter().filter(|b| b.look == Look::Stage && (b.center.y - RIM.1 + 0.1).abs() < 0.01 && l.floor.as_ref().unwrap().room(b.center) == ORGEL).collect();
        assert_eq!(rim.len(), 16);
        for b in rim {
            let out = (b.center - at(ORGEL, AXIS.x, b.center.y, 0.0)).length() + b.half.x - shown;
            assert!((0.0..0.55).contains(&out), "{out}");
        }
    }
}
