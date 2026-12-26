//! 시계판: 등 뒤에서 빛나는 큰 시계의 두 바늘에 매달려 도는 방.
//!
//! 값 하나가 두 바늘을 함께 돌린다. 1P의 태엽은 앞으로, 2P의 태엽은 두 배로 빨리 뒤로 돌리고, 둘을 함께 조였다 놓으면 바늘이 가리킨 종을 친다.
//! 혼자면 바늘이 저절로 오가고 태엽은 그것을 붙든다. 종 앞에서 붙들었다 놓으면 친다.
//! 아홉 시와 세 시의 종은 어느 쪽부터 쳐도 되고, 둘이 다 울린 다음 자정을 치면 열두 시의 문이 열린다. 문은 종만이 연다.

use std::f32::consts::{PI, TAU};

use glam::Vec3;

use super::arbor::{self, Arbor, COCKED, Lone, Turn};
use super::halls::{DIAL, FACE, SPANS, at, blade, camps, chaser, coins, fruits};
use crate::camera::View;
use crate::castle::HEDGE;
use crate::level::{Level, Look, SwitchKind};
use crate::rpg::Event;
use crate::turn::Motion;
use crate::{RADIUS, World};

/// 두 바늘의 축과, 축에서 발판의 윗면까지. 분침과 시침이다.
pub const HUB: Vec3 = Vec3::new(24.0, 10.35, 0.0);
pub const LONG: [f32; 2] = [10.0, 6.0];
/// 발판의 폭과 깊이의 절반, 두께. 납작한 방이라 톱날을 앞뒤로 비켜설 만큼 깊지 않다. 여섯 시에 온 분침의 발판은 바닥 바로 위다.
pub const DECK: [f32; 2] = [2.1, 1.7];
pub const DEEP: f32 = 1.3;
pub const THICK: f32 = 0.3;
/// 값이 0에서 1로 가는 동안 분침은 여섯 시에서 한 바퀴, 시침은 아홉 시에서 반 바퀴를 돈다.
pub const TURN: [f32; 2] = [TAU, PI];
const FROM: [f32; 2] = [0.0, PI / 2.0];
/// 한 바퀴를 앞으로 도는 틱. 푸는 태엽은 절반이다.
pub const LAP: u32 = 450;
/// 아홉 시와 세 시와 자정에 올 때의 값과, 이만큼 어긋나도 치는 너그러움.
pub const HOURS: [f32; 3] = [0.25, 0.75, 0.5];
pub const NEAR: f32 = 0.03;
/// 두 발판이 나란한 높이에 와서 건너뛸 수 있는 값.
pub const HOPS: [f32; 2] = [1.0 / 3.0, 2.0 / 3.0];
/// 열두 시의 발코니. 서쪽과 동쪽 끝이고, 윗면은 자정의 분침과 나란하다.
pub const PORCH: [f32; 2] = [21.0, 27.0];
pub const NOON: f32 = HUB.y + LONG[0];
/// 놓친 사람을 받는 그물은 낮은 쪽 발판보다 이만큼 밑을 따라다닌다.
const SLACK: f32 = 4.0;
/// 분침의 길을 드나드는 톱날의 반지름.
pub const TOOTH: f32 = 0.85;
/// 톱날이 막는 자리를 지날 때의 값, 한 번 드나드는 초, 발판의 바깥쪽 절반만 막는지. 절반만 막는 것은 기다리지 않아도 축 쪽으로 비켜서면 지난다.
pub const SAWS: [(f32, f32, bool); 6] = [(0.13, 1.8, false), (0.29, 1.8, true), (0.42, 2.0, false), (0.58, 2.0, false), (0.71, 1.8, true), (0.87, 1.8, false)];

/// 시계판의 기억. 바늘의 자리는 `Floor::sets`에 있다.
#[derive(Clone, Default, Debug)]
pub struct Dial {
    pub arbor: Arbor,
    /// 분침과 시침의 벌.
    pub hands: [usize; 2],
    /// 바늘을 따라다니는 그물.
    net: usize,
    /// 두 사람이 마지막으로 탄 바늘. 다른 데 내려서면 잊는다.
    seats: [Option<usize>; 2],
    /// 이번 틱에 돈 만큼.
    pub by: f32,
    /// 마지막으로 친 틱과, 울린 종. 헛쳤으면 종은 없다.
    pub struck: (u32, Option<usize>),
    /// 혼자일 때 바늘이 되돌아가는 중인지. 끝에 닿을 때마다 바뀐다.
    pub back: bool,
}

/// 값이 `value`일 때 `n`번 바늘의 발판 윗면 가운데. 여섯 시에서 시곗바늘 쪽으로 잰다.
pub fn tip(n: usize, value: f32) -> Vec3 {
    let turn = FROM[n] + TURN[n] * value;
    at(DIAL, HUB.x, HUB.y, HUB.z) - Vec3::new(turn.sin(), turn.cos(), 0.0) * LONG[n]
}

/// 톱날이 물러났을 때와 길을 막을 때의 자리. 시계의 테에서 안쪽으로 나온다.
pub fn saw(n: usize) -> [Vec3; 2] {
    let (hub, foot) = (at(DIAL, HUB.x, HUB.y, HUB.z), tip(0, SAWS[n].0) + Vec3::Y * 0.7);
    let out = (foot - hub).normalize();
    if SAWS[n].2 { [foot + out * 3.4, foot + out * 1.1] } else { [foot + out * 3.4, foot + out * 0.2] }
}

pub(super) fn build(l: &mut Level) {
    let v = |x, y, z| at(DIAL, x, y, z);
    l.chamber(SPANS[DIAL], [-5.0, 5.0], [34.0, 34.0, 34.0, HEDGE]);
    // 옆에서 보는 납작한 방이라 앞뒤로 좁은 띠에서만 움직인다. 발코니 앞만 뒤로 트였다.
    l.wall(v(0.0, 0.0, DEEP + 0.1), v(48.0, 60.0, DEEP + 1.1), Look::Unseen);
    for (from, to, low, high) in [(0.0, PORCH[0], 0.0, 60.0), (PORCH[1], 48.0, 0.0, 60.0), (PORCH[0], PORCH[1], 0.0, NOON - 0.5)] {
        l.wall(v(from, low, -5.0), v(to, high, -DEEP - 0.1), Look::Unseen);
    }
    l.wall(v(PORCH[0], NOON - 0.5, -5.0), v(PORCH[1], NOON, -DEEP - 0.1), Look::Stage);
    for n in 0..2 {
        let (top, half) = (tip(n, 0.0), Vec3::new(DECK[n], THICK / 2.0, DEEP));
        let block = l.wall(top - Vec3::Y * THICK - half.with_y(0.0), top + half.with_y(0.0), Look::Stage);
        let motion = Motion::Orbit { at: v(HUB.x, HUB.y - THICK / 2.0, HUB.z), axis: Vec3::NEG_Z, angle: TURN[n] };
        let set = l.turning(&[block], motion, v(7.0, 0.0, 0.0));
        l.floor_mut().clock.dial.hands[n] = set;
    }
    // 아홉 시, 세 시, 자정의 차례다. 켜는 것은 태엽의 망치뿐이다.
    for (x, y) in [(HUB.x - LONG[0] - 3.6, HUB.y), (HUB.x + LONG[0] + 3.6, HUB.y), (HUB.x, NOON + 3.4)] {
        l.switch(SwitchKind::Landing, FACE, v(x, y, -3.0));
    }
    for (n, (_, seconds, _)) in SAWS.into_iter().enumerate() {
        let [from, to] = saw(n);
        l.floor_mut().blades.push(blade(from, to, seconds, n as f32 * 0.25, TOOTH));
    }
    l.floor_mut().clock.dial.net = l.floor_mut().nets.len();
    l.net(SPANS[DIAL], [-5.0, 5.0], -SLACK);

    chaser(l, v(41.0, 0.0, 0.0));
    camps(l, DIAL, &[(4.0, 0.0, -0.4)]);
    // 바늘의 길을 따라 놓은 동전이 갈 곳을 알린다.
    let row = [0.07, 0.19, 0.31, 0.45, 0.55, 0.69, 0.81, 0.93].map(|t| tip(0, t)).into_iter().chain([0.42, 0.58].map(|t| tip(1, t)));
    let row: Vec<Vec3> = row.map(|p| p + Vec3::Y * 0.9).collect();
    l.floor_mut().coins.extend(row);
    coins(l, DIAL, &[(8.0, 0.9, 0.0, 2)]);
    fruits(l, DIAL, &[(12.0, 0.0, 0.0, false), (36.0, 0.0, 0.0, false), (45.0, 0.0, 0.0, true)]);
    // 시계 전체를 바로 앞에서 납작하게 본다. 혼자든 둘이든 같은 화면이라 바늘과 종이 늘 다 보인다.
    l.both(v(-1.0, -20.0, -30.0), v(49.0, 60.0, 30.0), View::fixed(v(24.0, 13.7, 28.5), v(24.0, 13.3, 0.0)));
    // 발판에서 물러나며 시계 전체가 드러난다.
    l.floor_mut().reveals.push((DIAL, View::track([v(15.0, 3.0, 9.0), v(24.0, 13.7, 28.5)], [v(20.0, 4.0, 0.0), v(24.0, 13.3, 0.0)])));
    // 자정이 울리면 열두 시로 다가간다. 두 바늘이 다 거기 있어 탄 사람도 함께 든다.
    l.beat(FACE, 90, View::track([v(24.0, 16.5, 23.0), v(24.0, 18.4, 14.0)], [v(24.0, 16.0, 0.0), v(24.0, 18.9, 0.0)]));
}

/// 시계가 돌아간 만큼.
pub fn hour(w: &World) -> f32 {
    w.level.floor.as_ref().map_or(0.0, |f| f.sets[f.clock.dial.hands[0]].value)
}

/// `i`가 탄 바늘. 그 위에서 뛰는 동안에도 탄 것이다.
pub fn aboard(w: &World, i: usize) -> Option<usize> {
    let p = w.players[i].as_ref().filter(|p| p.active())?.pos;
    let value = hour(w);
    (0..2).find(|&n| {
        let off = p - tip(n, value);
        off.x.abs() < DECK[n] + RADIUS && off.z.abs() < DEEP + 0.3 && (0.0..3.4).contains(&off.y)
    })
}

/// 아홉 시와 세 시와 자정의 종이 울렸는지.
pub fn rung(w: &World) -> [bool; 3] {
    let mut bells = w.level.switches.iter().filter(|s| s.group == FACE).map(|s| s.on_until >= w.tick);
    std::array::from_fn(|_| bells.next().unwrap_or(false))
}

/// 바늘이 지금 가리키는 종.
pub fn aligned(value: f32) -> Option<usize> {
    HOURS.iter().position(|h| (h - value).abs() < NEAR)
}

/// `n`번 종을 칠 사람이 다 탔는지. 아홉 시와 세 시는 두 바늘이 다 무거워야 하고, 혼자면 분침만 탄다. 자정은 모두 바늘이나 발코니에 있으면 된다.
pub fn manned(w: &World, n: usize) -> bool {
    let on = [aboard(w, 0), aboard(w, 1)];
    let up = |i: usize| w.players[i].as_ref().is_none_or(|p| p.active() && (on[i].is_some() || p.pos.y > NOON - 1.0));
    match n {
        2 => rung(w)[..2] == [true; 2] && up(0) && up(1),
        _ if w.solo() => on.contains(&Some(0)),
        _ => on.contains(&Some(0)) && on.contains(&Some(1)),
    }
}

/// 시계가 다음에 가리켜야 할 값. 바닥에 남은 사람부터 태우고, 하나씩 나눠 탄 다음, 아홉 시와 세 시를 치고 자정에 모인다. 그림이 이 값으로 빛을 잇는다.
pub fn next(w: &World) -> Option<f32> {
    let (value, rung) = (hour(w), rung(w));
    let who: Vec<_> = w.players.iter().enumerate().filter_map(|(i, p)| Some((p.as_ref()?, aboard(w, i)))).collect();
    let near = |[a, b]: [f32; 2]| if (a - value).abs() <= (b - value).abs() { a } else { b };
    if who.iter().any(|(p, on)| p.stood < 1.0 && p.ground.is_some() && on.is_none()) {
        return Some(near([0.0, 1.0]));
    }
    // 건너뛰는 사람과 방울에 든 사람을 기다린다.
    if who.is_empty() || who.iter().any(|(p, _)| !p.active() || p.ground.is_none()) || rung[2] && who.iter().any(|(p, on)| p.pos.y > NOON - 1.0 && on.is_none()) {
        return None;
    }
    let on = |n: Option<usize>| who.iter().any(|w| w.1 == n);
    let split = on(Some(0)) && (who.len() == 1 || on(Some(1)));
    Some(match rung {
        _ if on(None) => HOURS[2],
        // 문에 닿는 것은 분침뿐이라, 모두 시침에 탔으면 하나는 옮겨 타야 한다.
        _ if !on(Some(0)) => near(HOPS),
        [true, true, _] => HOURS[2],
        _ if !split => near(HOPS),
        [west, ..] => HOURS[usize::from(west)],
    })
}

pub(super) fn step(w: &mut World) {
    let v = |x, y, z| at(DIAL, x, y, z);
    let hands = arbor::hands(w, [v(-1.0, -4.0, -6.0), v(49.0, 60.0, 6.0)]);
    let (here, solo) = (w.room() == Some(DIAL), w.solo());
    // 문이 열린 다음에는 탄 사람이 내릴 수 있게 자정에서 기다린다. 바닥에 있으면 태우러 온다.
    let waits = rung(w)[2] && aligned(hour(w)) == Some(2) && manned(w, 2);
    let dial = &mut w.level.floor_mut().clock.dial;
    let taut = dial.arbor.taut;
    let slack = if waits { 0.0 } else if dial.back { -1.0 } else { 1.0 };
    let turn = dial.arbor.read(hands, solo.then_some(Lone { slack, cock: true }), LAP);
    let (sets, net, cocked) = (dial.hands, dial.net, dial.arbor.taut == COCKED && taut < COCKED);
    dial.by = 0.0;
    if !here {
        return;
    }
    let hub = v(HUB.x, HUB.y, HUB.z);
    let was = hour(w);
    match turn {
        Turn::By(by) => {
            let goal = (was + by).clamp(0.0, 1.0);
            // 한 축에 걸려 있어 한쪽이 걸리면 둘 다 멎는다.
            if goal != was && w.turn(sets[0], goal) && !w.turn(sets[1], goal) {
                w.turn(sets[0], was);
            }
            let now = hour(w);
            let dial = &mut w.level.floor_mut().clock.dial;
            dial.by = now - was;
            dial.back = now == 1.0 || dial.back && now > 0.0;
            if now == was {
                if w.tick.is_multiple_of(30) {
                    w.notify(Event::Cue(6), hub);
                }
            } else if now == 0.0 || now == 1.0 || aligned(now) != aligned(was) && aligned(now).is_some() {
                // 종을 칠 수 있는 자리에 오면 멈춤쇠가 걸리는 소리가 난다.
                w.notify(Event::Cue(2), tip(0, now));
            } else if w.tick.is_multiple_of(12) {
                w.notify(Event::Cue(0), hub);
            }
        }
        Turn::Strike => strike(w, was),
        Turn::Still => {}
    }
    if cocked {
        w.notify(Event::Cue(1), hub);
    }
    let value = hour(w);
    w.level.floor_mut().nets[net].top = tip(0, value).y.min(tip(1, value).y) - SLACK;
    // 바늘을 놓친 사람은 바닥이 아니라 타고 있던 바늘로 돌아온다. 같은 바늘이면 나란히 선다.
    for i in 0..2 {
        let on = aboard(w, i);
        let Some(p) = &w.players[i] else { continue };
        let landed = p.active() && p.ground.is_some();
        let on = on.filter(|_| landed);
        let seat = &mut w.level.floor_mut().clock.dial.seats[i];
        *seat = on.or(seat.filter(|_| !landed));
        if let Some(n) = *seat {
            let spot = tip(n, value) + Vec3::new(i as f32 * 1.6 - 0.8, RADIUS, 0.0);
            w.players[i].iter_mut().for_each(|p| p.safe = spot);
        }
    }
}

fn strike(w: &mut World, value: f32) {
    let bell = aligned(value).filter(|&n| !rung(w)[n] && manned(w, n));
    let tick = w.tick;
    w.level.floor_mut().clock.dial.struck = (tick, bell);
    let Some(n) = bell else { return w.notify(Event::Cue(3), tip(0, value)) };
    let bell = w.level.switches.iter_mut().filter(|s| s.group == FACE).nth(n).expect("종은 셋이다");
    bell.on_until = u32::MAX;
    let pos = bell.pos;
    w.notify(Event::Cue(5), pos);
}

#[cfg(test)]
mod tests {
    use glam::Quat;

    use super::*;
    use crate::Input;
    use crate::clock::court::tests::{master, put, solve, wild, world};

    const TEAMS: [&[usize]; 3] = [&[0], &[1], &[0, 1]];
    const SPELL: Input = Input { spell: true, ..Input::IDLE };

    fn out(w: &World) -> bool {
        w.room() != Some(DIAL)
    }

    /// 두 바늘을 `value`까지 돌려 놓는다.
    fn set(w: &mut World, value: f32) {
        let hands = w.level.floor_mut().clock.dial.hands;
        for k in 1..=500 {
            w.settle_sets();
            hands.iter().for_each(|&n| assert!(w.turn(n, value * k as f32 / 500.0)));
        }
    }

    /// 두 태엽을 다 조였다 놓는다.
    fn ring(w: &mut World) -> [bool; 3] {
        (0..50).for_each(|_| w.step([SPELL; 2]));
        (0..4).for_each(|_| w.step([Input::IDLE; 2]));
        rung(w)
    }

    #[test]
    fn every_team_rides_the_hands_to_midnight() {
        for who in TEAMS {
            let mut w = world(DIAL, who);
            let trip = solve(&mut w, out, None, &format!("{who:?}"));
            println!("{who:?} 시계판 {:.1}초, 가장 오래 손 놓은 {:.1}초, 다침 {} 추락 {}", trip.ticks as f32 / 60.0, trip.idle as f32 / 60.0, trip.hits, w.falls);
            assert!(trip.idle < 5 * 60 && trip.hits == 0 && w.falls == 0 && trip.ticks < 60 * 60, "{who:?} {} {} {}", trip.idle, trip.hits, w.falls);
        }
    }

    #[test]
    fn leaving_the_hands_midway_strands_no_one() {
        for (i, gone) in (0..2).flat_map(|i| (30..1800).step_by(60).map(move |t| (i, t))) {
            for back in [gone + 90, gone + 420, u32::MAX] {
                let note = format!("{i} {gone} {back}");
                let trip = solve(&mut world(DIAL, &[0, 1]), out, Some((i, gone, back)), &note);
                assert!(trip.idle < 5 * 60, "{note} {}", trip.idle);
            }
        }
    }

    /// 어디에 흩어져 있고 몇 시에 멎어 있어도 다시 바늘에 올라 끝낸다.
    #[test]
    fn the_hands_go_on_from_anywhere() {
        for value in [0.0, 0.2, 0.34, 0.5, 0.7, 1.0] {
            let spots = [at(DIAL, 4.0, 0.0, 0.0), at(DIAL, 40.0, 0.0, 0.0), tip(0, value), tip(1, value), at(DIAL, 23.0, NOON, -3.6)];
            for (n, (a, b)) in spots.iter().flat_map(|a| spots.iter().map(move |b| (*a, *b))).enumerate() {
                for bells in 0..4 {
                    let mut w = world(DIAL, &[0, 1]);
                    w.level.switches.iter_mut().filter(|s| s.group == FACE).enumerate().filter(|(k, _)| bells >> k & 1 == 1).for_each(|(_, s)| s.on_until = u32::MAX);
                    set(&mut w, value);
                    put(&mut w, 0, a - Vec3::X * 0.6);
                    put(&mut w, 1, b + Vec3::X * 0.6);
let trip = solve(&mut w, out, None, &format!("{n} {value} {bells}"));
                    assert!(trip.ticks < 60 * 60, "{n} {value} {bells} {}", trip.ticks);
                }
            }
        }
    }

    /// 종은 바늘이 제시각을 가리키고 탈 사람이 다 탔을 때만 울리고, 문은 두 종 다음에 친 자정만이 연다.
    #[test]
    fn only_midnight_after_both_bells_opens_the_door() {
        let mut w = world(DIAL, &[0, 1]);
        master(&mut w);
        set(&mut w, HOURS[0]);
        put(&mut w, 0, tip(0, HOURS[0]));
        put(&mut w, 1, at(DIAL, 5.0, 0.0, 0.0));
        assert_eq!(ring(&mut w), [false; 3], "짝이 바닥에 있다");
        put(&mut w, 1, tip(1, HOURS[0]));
        assert_eq!(ring(&mut w), [true, false, false]);
        let mut w = world(DIAL, &[0]);
        set(&mut w, HOURS[2]);
        put(&mut w, 0, tip(0, HOURS[2]));
        w.level.enemies.clear();
        let strike = |w: &mut World| {
            (0..60).for_each(|_| w.step([SPELL, Input::IDLE]));
            (0..4).for_each(|_| w.step([Input::IDLE; 2]));
            rung(w)
        };
        w.step([Input::IDLE; 2]);
        assert_eq!(strike(&mut w), [false; 3], "자정이 먼저다");
        // 재주를 다 배우고 마구 뛰고 태엽을 아무렇게나 쥐어도 차례를 건너뛰지 못하고, 납작한 띠를 벗어나지도 못한다.
        for (i, seed) in (0..2).flat_map(|i| (1..40u32).map(move |s| (i, s))) {
            let mut w = world(DIAL, &[i]);
            master(&mut w);
            let from = [0.0, 0.25, 0.5, 0.75][seed as usize % 4];
            set(&mut w, from);
            put(&mut w, i, tip(0, from));
            let mut dice = seed.wrapping_mul(0x9e37_79b9) | 1;
            let mut input = Input::IDLE;
            for t in 0..1200 {
                if t % 11 == 0 {
                    input = wild(&mut dice);
                    (input.spell, input.other) = (dice >> 21 & 3 == 0, dice >> 24 & 7 == 0);
                }
                let mut inputs = [Input::IDLE; 2];
                inputs[i] = input;
                w.heroes[i].hp = 100.0;
                let was = rung(&w);
                w.step(inputs);
                let now = rung(&w);
                assert!(!now[2] || was[..2] == [true; 2], "{i} {seed} {t}");
                for n in (0..3).filter(|&n| now[n] && !was[n]) {
                    assert!((hour(&w) - HOURS[n]).abs() < NEAR + 0.01 && aboard(&w, i).is_some() | (n == 2), "{i} {seed} {t} {n}");
                }
                // 방울은 벽을 지나 돌아온다.
                let Some(p) = w.players[i].as_ref().filter(|p| p.active()).map(|p| p.pos) else { continue };
                assert!(w.room() == Some(DIAL) && p.z.abs() < DEEP + 0.1 || p.y > NOON - 0.6 && p.z > -5.0 && p.z < DEEP, "{i} {seed} {t} {p}");
            }
        }
    }

    /// 도는 발판에서 걸어 나가 떨어져도 타고 있던 바늘로 돌아온다.
    #[test]
    fn whoever_drops_comes_back_to_the_hand() {
        for (i, n) in (0..2).flat_map(|i| (0..2).map(move |n| (i, n))) {
            let mut w = world(DIAL, &[i]);
            w.party.skills.clear();
            set(&mut w, 0.35);
            put(&mut w, i, tip(n, 0.35));
            (0..5).for_each(|_| w.step([Input::IDLE; 2]));
            let mut low = f32::MAX;
            for _ in 0..500 {
                let mut inputs = [Input::IDLE; 2];
                let p = w.players[i].as_ref().unwrap();
                low = low.min(p.pos.y);
                if low > tip(n, 0.35).y - 1.0 { inputs[i].stick = crate::castle::walk(&w, i, at(DIAL, 10.0, 0.0, 0.0)) }
                w.step(inputs);
            }
            let p = w.players[i].as_ref().unwrap();
            assert!(low < tip(n, 0.35).y - 2.0 && p.active() && aboard(&w, i) == Some(n) && w.falls == 0, "{i} {n} {low} {}", p.pos);
        }
    }

    /// 발판은 바늘 끝에 매달려 돌아도 기울지 않고, 두 바늘은 자정에 만난다.
    #[test]
    fn both_hands_meet_at_midnight_and_stay_level() {
        let mut w = world(DIAL, &[0]);
        set(&mut w, 0.5);
        let floor = w.level.floor.as_ref().unwrap();
        for n in 0..2 {
            let set = &floor.sets[floor.clock.dial.hands[n]];
            let b = &w.level.blocks[set.blocks[0].0];
            assert!((b.center + Vec3::Y * THICK / 2.0).distance(tip(n, 0.5)) < 0.01 && b.rot.angle_between(Quat::IDENTITY) < 1e-3, "{n} {}", b.center);
        }
        assert!((tip(0, 0.5).y - NOON).abs() < 0.01 && (tip(0, 0.5).x - tip(1, 0.5).x).abs() < 0.01);
        HOPS.iter().for_each(|&h| assert!((tip(0, h).y - tip(1, h).y).abs() < 0.4));
        // 바늘 끝은 `Set::at`이 옮기는 상자와 같은 빠르기로 0.3m 안을 간다.
        assert!(tip(0, 0.0).distance(tip(0, 2.0 / LAP as f32)) < 0.3);
    }
}
