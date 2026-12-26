//! 앞마당: 접히는 계단이 두 태엽을 가르친다.
//!
//! 계단은 두 토막이고 한 축에 걸려 있다. 1P의 태엽은 아래 토막을 세우며 위 토막을 접고, 2P의 태엽은 그 반대다. 둘이 번갈아 조여야 테라스에 오른다.
//! 손을 떼도 계단은 그대로 있어, 누가 먼저 올라가거나 나가 버려도 갇히지 않는다. 테라스의 종은 모두 올라온 다음 둘을 함께 조였다 놓아야 울린다.

use glam::{Quat, Vec3};

use super::arbor::{self, Arbor, COCKED, Turn};
use super::halls::{FRONT, YARD, at};
use crate::camera::{BEHIND, Shot, View, Way};
use crate::level::{Block, Lesson, Level, Look, Sign, SwitchKind};
use crate::rpg::Event;
use crate::turn::Motion;
use crate::{RADIUS, World};

/// 층계참과 테라스의 윗면.
pub const LANDING: f32 = 3.75;
pub const TERRACE: f32 = 7.5;
/// 두 토막이 시작하는 서쪽 끝과, 디딤돌의 수, 너비.
pub const FLIGHTS: [f32; 2] = [20.5, 36.5];
pub const TREADS: usize = 10;
pub const TREAD: f32 = 1.05;
/// 디딤돌이 놓인 z의 가운데와 절반.
pub const LANE: (f32, f32) = (-2.4, 2.8);
/// 접힌 토막은 바닥보다 이만큼 낮아 바닥에 묻힌다.
const FLUSH: f32 = 0.02;
/// 토막마다 디딤돌이 놓인 길이와, 다 섰을 때 기운 각도.
pub const RUN: f32 = TREADS as f32 * TREAD;
pub fn slope() -> f32 {
    LANDING.atan2(RUN)
}
/// 접힌 계단을 다 세우는 틱. 위 토막은 절반이면 선다.
pub const FOLD: u32 = 120;
/// 종이 매달린 자리와 문.
pub const BELL: Vec3 = Vec3::new(63.0, 12.6, -5.0);

/// 앞마당의 기억. 디딤돌의 자리는 `Floor::sets`에 있다.
#[derive(Clone, Default, Debug)]
pub struct Court {
    pub arbor: Arbor,
    /// 아래 토막과 위 토막의 벌. 발은 디딤돌이 아니라 밑동을 축으로 기우는 비탈을 딛는다.
    pub flights: [usize; 2],
    /// 축이 간 만큼. 0이면 위 토막이, 1이면 아래 토막이 서 있다.
    pub fold: f32,
    /// 이번 틱에 축이 간 만큼.
    pub by: f32,
    pub struck: u32,
}

/// `flight`번 토막이 `part`만큼 섰을 때 `n`번째 디딤돌의 윗면 가운데.
pub fn tread(flight: usize, n: usize, part: f32) -> Vec3 {
    let rise = (slope() * part).tan() * TREAD * (n as f32 + 0.5);
    at(YARD, FLIGHTS[flight] + TREAD * (n as f32 + 0.5), LANDING * flight as f32 + rise, LANE.0)
}

pub(super) fn build(l: &mut Level) {
    let v = |x, y, z| at(YARD, x, y, z);
    l.wall(v(31.0, 0.0, -8.0), v(47.0, LANDING, 2.0), Look::Prop);
    for flight in 0..2 {
        let foot = v(FLIGHTS[flight], LANDING * flight as f32 - FLUSH, LANE.0);
        // 위 토막은 선 채로 시작한다. 밑이 두꺼워 옆에서 기어들 데가 없다.
        let (up, thick) = (flight == 1, LANDING + 0.4);
        let rot = Quat::from_rotation_z(if up { slope() } else { 0.0 });
        let half = Vec3::new(RUN.hypot(LANDING) / 2.0 + 0.05, thick / 2.0, LANE.1);
        l.blocks.push(Block { center: foot + rot * Vec3::new(half.x, -half.y, 0.0), half, rot, look: Look::Stage });
        let motion = Motion::Turn { at: foot, axis: Vec3::Z, angle: if up { -slope() } else { slope() } };
        let set = l.turning(&[l.blocks.len() - 1], motion, v(if up { 33.5 } else { 17.0 }, LANDING * flight as f32, LANE.0));
        l.floor_mut().clock.court.flights[flight] = set;
    }
    l.switch(SwitchKind::Landing, FRONT, v(BELL.x, BELL.y, BELL.z));
    for (lesson, player, x, y, z) in [
        (Lesson::Turn, 0, 23.2, 4.6, -6.6),
        (Lesson::Latch, 1, 23.2, 4.6, -6.6),
        (Lesson::Turn, 1, 39.2, LANDING + 4.6, -6.6),
        (Lesson::Latch, 0, 39.2, LANDING + 4.6, -6.6),
        (Lesson::Strike, 0, 51.6, TERRACE + 4.0, -4.9),
        (Lesson::Strike, 1, 56.6, TERRACE + 4.0, -4.9),
    ] {
        l.signs.push(Sign { lesson, player, pos: v(x, y, z), across: Vec3::X });
    }
    // 계단은 남서쪽 낮은 데서 비껴 보아 두 토막과 테라스의 문이 한 화면에 든다. 둘이 한 화면을 보아야 제 태엽에 짝의 발밑이 솟는 것이 보인다.
    let aslant = Way::Line(Vec3::new(0.72, 0.0, -0.694).normalize());
    l.both(v(12.0, -20.0, -30.0), v(49.0, 60.0, 9.5), View::Chase { way: aslant, shot: Shot { back: 11.5, up: 4.0, ahead: 3.0, aim: 2.2, lens: 62.0, solid: true } });
    l.both(v(49.0, 4.0, -30.0), v(71.0, 60.0, 30.0), View::Chase { way: Way::Line(Vec3::X), shot: Shot { back: 11.5, up: 4.4, aim: 2.4, ..BEHIND } });
    // 종이 울리면 문이 열리는 것을 두 사람의 어깨 너머로 비춘다.
    l.beat(FRONT, 80, View::track([v(44.0, 13.6, 6.0), v(47.5, 12.6, 4.6)], [v(62.0, 9.8, -1.8), v(63.5, 9.6, -1.4)]));
}

pub(super) fn step(w: &mut World) {
    let v = |x, y, z| at(YARD, x, y, z);
    // 어디에 서 있든 태엽이 닿는다. 그래야 먼저 오른 사람이 짝을 두고 가지 못한다.
    let hands = arbor::hands(w, [v(-1.0, -4.0, -9.0), v(71.0, 60.0, 23.0)]);
    let (here, solo) = (w.room() == Some(YARD), w.solo());
    let court = &mut w.level.floor_mut().clock.court;
    let (taut, was) = (court.arbor.taut, court.fold);
    let turn = court.arbor.read(hands, solo, FOLD);
    if let Turn::By(by) = turn {
        court.fold = (was + by).clamp(0.0, 1.0);
    }
    let (goal, flights, cocked) = (court.fold, court.flights, court.arbor.taut == COCKED && taut < COCKED);
    court.by = goal - was;
    if !here {
        return;
    }
    let bell = v(BELL.x, BELL.y, BELL.z);
    if cocked {
        w.notify(Event::Cue(1), bell);
    }
    if goal != was {
        // 솟는 토막의 가운데에서 소리가 난다.
        let spot = tread(usize::from(goal < was), TREADS / 2, 0.5);
        if w.tick.is_multiple_of(10) {
            w.notify(Event::Cue(0), spot);
        }
        if goal == 0.0 || goal == 1.0 {
            w.notify(Event::Cue(2), spot);
        }
    }
    // 누가 끼어 멈췄던 토막은 늦게라도 따라온다.
    flights.into_iter().for_each(|n| _ = w.turn_to(n, goal, FOLD / 3));
    if turn == Turn::Strike {
        let tick = w.tick;
        w.level.floor_mut().clock.court.struck = tick;
        let up = w.players.iter().flatten().filter(|p| p.active()).all(|p| p.pos.y - RADIUS > TERRACE - 0.6);
        if !up || w.level.group_on(FRONT, tick) {
            return w.notify(Event::Cue(3), bell);
        }
        w.level.switches.iter_mut().filter(|s| s.group == FRONT).for_each(|s| s.on_until = u32::MAX);
        w.notify(Event::Cue(5), bell);
    }
}

#[cfg(test)]
pub(super) mod tests {
    use glam::Vec2;

    use super::*;
    use crate::Input;
    use crate::castle::Place;
    use crate::rpg::{Skill, Ware};

    const IDLE: [Input; 2] = [Input::IDLE; 2];
    const SPELL: Input = Input { spell: true, ..Input::IDLE };

    /// `room`에서 시작하는 세계. 이 방까지 배울 수 없는 능력은 모두 뺀다.
    pub fn world(room: usize, who: &[usize]) -> World {
        let mut w = World::new(Level::of(Place::Clock));
        assert!(w.start_in(room));
        w.party.skills.retain(|s| ![Skill::Hook, Skill::Pound].contains(s));
        who.iter().for_each(|&i| w.join(i));
        w
    }

    pub fn put(w: &mut World, i: usize, spot: Vec3) {
        w.players[i].as_mut().unwrap().seat(spot + Vec3::Y * RADIUS, Vec3::X);
    }

    pub struct Trip {
        pub ticks: u32,
        /// 한 사람이 움직이지도 태엽을 쥐지도 않은 가장 긴 틱.
        pub idle: u32,
        pub hits: usize,
    }

    /// `end`에 다다를 때까지 자동으로 푼다. `flip`은 (누가, 나가는 틱, 돌아오는 틱)이다.
    pub fn solve(w: &mut World, end: impl Fn(&World) -> bool, flip: Option<(usize, u32, u32)>, note: &str) -> Trip {
        let (start, mut idle, mut trip) = (w.tick, [0; 2], Trip { ticks: 0, idle: 0, hits: 0 });
        while !end(w) {
            let now = w.tick - start;
            assert!(now < 90 * 60, "{note}: {:?}", w.players.iter().flatten().map(|p| (p.pos - Vec3::X * super::super::SPANS[w.room().unwrap()][0], p.active())).collect::<Vec<_>>());
            if let Some((i, out, back)) = flip {
                if now == out { w.leave(i) }
                if now == back { w.join(i) }
            }
            let (inputs, hp) = ([w.bot(0), w.bot(1)], [0, 1].map(|i| w.heroes[i].hp));
            w.step(inputs);
            trip.hits += (0..2).filter(|&i| w.heroes[i].hp < hp[i] - 1.0).count();
            for (i, p) in w.players.iter().enumerate().filter_map(|(i, p)| Some((i, p.as_ref()?))) {
                // 톱니에 실려 가는 것은 움직이는 것으로 치지 않는다.
                let input = inputs[i];
                let moves = input.stick.length() > 0.2 || input.jump || input.attack || input.special || input.spell || input.other || !p.active() || w.paused();
                idle[i] = if moves { 0 } else { idle[i] + 1 };
                trip.idle = trip.idle.max(idle[i]);
            }
        }
        trip.ticks = w.tick - start;
        trip
    }

    /// 마구 뛰고 달리고 나는 버튼. 씨앗으로 정한다.
    pub fn wild(dice: &mut u32) -> Input {
        *dice ^= *dice << 13;
        *dice ^= *dice >> 17;
        *dice ^= *dice << 5;
        let bit = |n: u32| *dice >> n & 1 == 1;
        let turn = (*dice >> 8 & 15) as f32 * 0.4;
        Input { stick: Vec2::new(turn.cos(), turn.sin()), jump: bit(0) || bit(1), special: bit(2) && bit(3), dash: bit(4) && bit(5), attack: bit(6), roll: bit(7) && bit(12), ..Input::IDLE }
    }

    /// 배울 수 있는 것을 다 배우고 신을 수 있는 것을 다 신긴다.
    pub fn master(w: &mut World) {
        w.party.skills = vec![Skill::WallKick, Skill::DoubleJump, Skill::Beast, Skill::Pound, Skill::Hook, Skill::Dash, Skill::Wind, Skill::Water, Skill::Earth, Skill::Fire];
        w.party.wares.push(Ware::Boots);
        w.level.enemies.clear();
    }

    const TEAMS: [&[usize]; 3] = [&[0], &[1], &[0, 1]];

    #[test]
    fn every_team_unfolds_the_stair() {
        for who in TEAMS {
            let mut w = world(YARD, who);
            let trip = solve(&mut w, |w| w.room() != Some(YARD), None, &format!("{who:?}"));
            println!("{who:?} {:.1}초, 가장 오래 손 놓은 {:.1}초", trip.ticks as f32 / 60.0, trip.idle as f32 / 60.0);
            assert!(trip.idle < 5 * 60 && trip.hits == 0 && w.falls == 0, "{who:?} {} {} {}", trip.idle, trip.hits, w.falls);
        }
    }

    #[test]
    fn leaving_the_stair_midway_strands_no_one() {
        for (i, out) in (0..2).flat_map(|i| (30..1200).step_by(45).map(move |t| (i, t))) {
            for back in [out + 90, out + 420, u32::MAX] {
                let note = format!("{i} {out} {back}");
                let trip = solve(&mut world(YARD, &[0, 1]), |w| w.room() != Some(YARD), Some((i, out, back)), &note);
                assert!(trip.idle < 5 * 60, "{note} {}", trip.idle);
            }
        }
    }

    /// 어디에 어떻게 흩어져 있고 계단이 얼마나 접혀 있어도 다시 만나 문을 연다.
    #[test]
    fn the_stair_goes_on_from_anywhere() {
        let spots = [at(YARD, 4.0, 0.0, 0.0), at(YARD, 25.0, 0.0, 6.0), at(YARD, 33.5, LANDING, 0.0), at(YARD, 41.0, 0.0, 8.0), at(YARD, 50.0, TERRACE, 3.0)];
        for (n, (a, b)) in spots.iter().flat_map(|a| spots.iter().map(move |b| (*a, *b))).enumerate() {
            for fold in [0.0, 0.4, 1.0] {
                let mut w = world(YARD, &[0, 1]);
                w.level.floor_mut().clock.court.fold = fold;
                put(&mut w, 0, a);
                put(&mut w, 1, b);
                let trip = solve(&mut w, |w| w.room() != Some(YARD), None, &format!("{n} {fold}"));
                assert!(trip.idle < 5 * 60, "{n} {fold} {}", trip.idle);
            }
        }
    }

    /// 문은 종만이 열고, 종은 모두 테라스에 있고 둘이 다 조였다 놓아야 울린다. 어떤 재주로 먼저 올라가도 같다.
    #[test]
    fn only_both_keys_on_the_terrace_open_the_door() {
        let ring = |w: &mut World, keys: [Input; 2]| {
            (0..60).for_each(|_| w.step(keys));
            (0..5).for_each(|_| w.step(IDLE));
            w.level.group_on(FRONT, w.tick)
        };
        let mut w = world(YARD, &[0, 1]);
        master(&mut w);
        put(&mut w, 0, at(YARD, 55.0, TERRACE, 0.0));
        assert!(!ring(&mut w, [SPELL; 2]), "짝이 밑에 있다");
        put(&mut w, 1, at(YARD, 57.0, TERRACE, 0.0));
        assert!(!ring(&mut w, [SPELL, Input::IDLE]) && !ring(&mut w, [Input::IDLE, SPELL]));
        assert!(ring(&mut w, [SPELL; 2]));
        for (i, seed) in (0..2).flat_map(|i| (1..30u32).map(move |s| (i, s))) {
            let mut w = world(YARD, &[i]);
            master(&mut w);
            put(&mut w, i, at(YARD, [20.0, 33.0, 56.0][seed as usize % 3], [0.0, LANDING, TERRACE][seed as usize % 3], 0.0));
            let mut dice = seed.wrapping_mul(0x9e37_79b9) | 1;
            let mut input = Input::IDLE;
            for t in 0..900 {
                if t % 7 == 0 { input = wild(&mut dice) }
                let mut inputs = IDLE;
                inputs[i] = input;
                w.step(inputs);
                let p = w.players[i].as_ref().unwrap().pos;
                assert!(w.room() == Some(YARD) && !w.level.group_on(FRONT, w.tick), "{i} {seed} {t}");
                // 굽은 벽 안에 있다.
                let off = p - at(YARD, 35.0, p.y, 0.0);
                assert!(off.z < 7.6 || off.length() < 21.8, "{i} {seed} {p}");
            }
        }
    }

    /// 능력이 없으면 접힌 토막 앞의 턱은 뛰어넘지 못하고, 솟는 디딤돌은 선 사람을 싣고 오른다.
    #[test]
    fn a_folded_flight_is_a_wall_and_a_rising_one_lifts() {
        for i in 0..2 {
            let mut w = world(YARD, &[i]);
            w.level.enemies.clear();
            w.party.skills.clear();
            put(&mut w, i, at(YARD, 28.0, 0.0, LANE.0));
            for t in 0..240 {
                let mut inputs = IDLE;
                inputs[i] = Input { stick: crate::castle::walk(&w, i, at(YARD, 40.0, 0.0, LANE.0)), jump: t % 40 < 20, ..Input::IDLE };
                w.step(inputs);
                assert!(w.players[i].as_ref().unwrap().stood < 1.0);
            }
            put(&mut w, i, tread(0, 8, 0.0));
            let mut inputs = IDLE;
            inputs[i] = if i == 0 { SPELL } else { Input { other: true, ..Input::IDLE } };
            (0..200).for_each(|_| w.step(inputs));
            let p = w.players[i].as_ref().unwrap();
            assert!((p.pos.y - RADIUS - tread(0, 8, 1.0).y).abs() < 0.35 && w.falls == 0, "{}", p.pos);
        }
    }
}
