//! 긴 풀밭의 첫머리: 굴대에서 빠진 큰 물레바퀴를 타고 골짜기를 건넌다.
//!
//! 둑에서 불을 배워 기름과 불씨로 금 간 벽을 부수고 바퀴에 탄다.
//! 가운데 발판에 선 사람이 몸을 기울여 바퀴를 몰고, 빗장은 종을 쏘거나 앞뒤로 나눠 서서 바람개비와 화로를 켜야 내려간다.
//! 바퀴에 탄 사람은 떨어져도 가운데 발판으로 돌아온다.

use std::f32::consts::TAU;

use glam::{Vec2, Vec3};

use super::MEADOW;
use super::meadow::{cast, hurdle, mine, pair, stand};
use super::tree::{post, spring};
use crate::camera::{SECTION, Shot, View};
use crate::level::{Lesson, Level, Look, Switch, SwitchKind};
use crate::rooms::{Bot, bell, slide};
use crate::rpg::{Element, Skill};
use crate::spell::Spell;
use crate::{BUBBLE_TICKS, DT, Input, NET_TICKS, Player, RADIUS, SOLO_BUBBLE_TICKS, State, World};

/// 굴대에서 널까지.
pub const REACH: f32 = 9.0;
pub const PLANKS: usize = 10;
/// 널과 가운데 발판의 x, z 폭. 윗면이 굴대의 높이면 둑과 같은 높이다.
pub const PLANK: Vec2 = Vec2::new(4.5, 5.0);
pub const DECK: Vec2 = Vec2::new(9.0, 6.0);
/// 바퀴의 한가운데 z.
pub const MIDDLE: f32 = -3.5;
/// 널 하나만큼 구르는 거리. 이만큼씩 멈추면 널이 늘 굴대의 앞뒤에 나란하다.
const STEP: f32 = REACH * TAU / PLANKS as f32;
/// 굴대가 가는 거리.
pub const ROLL: f32 = STEP * 10.0;
/// 둑의 끝에서 굴대까지.
const SHORE: f32 = REACH + PLANK.x / 2.0 + 0.4;
/// 바퀴가 기다리는 서쪽 둑과 골짜기의 폭. 풀밭의 x는 골짜기의 동쪽 끝부터 잰다.
pub const BANK: f32 = 16.0;
pub const VALLEY: f32 = ROLL + SHORE * 2.0;
pub const WIDE: f32 = BANK + VALLEY;

/// 불 구슬과 금 간 벽. 골짜기의 동쪽 끝부터 잰다.
const FLAME: Vec3 = Vec3::new(-89.0, 1.4, MIDDLE);
pub(super) const WALL: f32 = -84.0;

/// 빗장마다 바퀴가 막히는 자리(널 몇 칸)와, 켤 것과 그 자리(굴대에서 잰 x, y). 둘이면 함께 켜져 있어야 한다.
const KNOTS: [(f32, &[(SwitchKind, [f32; 2])]); 3] = [
    (3.0, &[(SwitchKind::Target, [14.0, 2.6])]),
    (6.0, &[(SwitchKind::Brazier, [14.0, 2.2]), (SwitchKind::Vane, [-11.8, 1.8])]),
    (8.0, &[(SwitchKind::Target, [13.0, 4.2])]),
];
/// 혼자면 켜고 돌아서서 다른 쪽도 켜야 한다.
const BOTH: u32 = 660;
pub(super) const KNOT: usize = MEADOW + 7;
/// 빗장이 굴대보다 앞선 거리. 바퀴의 맨 앞에 선 널에 걸린다.
const AHEAD: f32 = 11.5;
/// 빗장 위로 보이는 막의 높이. 그 위는 보이지 않게 막는다.
const FENCE: f32 = 7.0;

/// 아무도 몰지 않을 때의 빠르기와, 발판의 끝에서 기울여 더하는 빠르기(m/s).
const CRUISE: f32 = 4.0;
const LEAN: f32 = 4.5;
/// 둑에 남은 사람을 데리러 돌아오는 빠르기.
const RETURN: f32 = 10.0;
/// 한 틱에 바뀌는 빠르기.
const EASE: f32 = 0.12;
/// 먼저 탄 사람이 동료를 기다리는 틱. 지나면 동료를 방울로 데려온다.
const WAIT: u32 = 240;

#[derive(Clone, Debug)]
pub struct Wheel {
    /// 처음 굴대의 자리.
    from: Vec3,
    /// 굴러온 거리와 빠르기.
    pub gone: f32,
    pub speed: f32,
    deck: usize,
    planks: [usize; PLANKS],
    /// 바퀴를 마지막 디딤으로 삼은 사람.
    pub aboard: [bool; 2],
    wait: u32,
}

impl Wheel {
    pub fn axle(&self) -> Vec3 {
        self.from + Vec3::X * self.gone
    }

    /// 위에서 앞으로 넘어가며 돈 각도.
    pub fn angle(&self) -> f32 {
        self.gone / REACH
    }

    /// `n`번째 널의 윗면. 서쪽에서 올라 동쪽으로 내려간다.
    pub fn plank(&self, n: usize) -> Vec3 {
        let turn = self.angle() + n as f32 * TAU / PLANKS as f32;
        self.axle() + Vec3::new(-turn.cos(), turn.sin(), 0.0) * REACH
    }

    /// 울리지 않은 빗장 앞이나 골짜기의 끝까지만 구른다.
    fn stop(&self, level: &Level, tick: u32) -> f32 {
        let shut = |n: &usize| level.gates.iter().any(|g| g.group == KNOT + n && g.t < 1.0) && !level.group_on(KNOT + n, tick);
        (0..KNOTS.len()).find(shut).map_or(ROLL, |n| KNOTS[n].0 * STEP)
    }
}

/// `east`는 골짜기의 동쪽 끝, 풀밭이 시작하는 x다.
pub(super) fn build(l: &mut Level, east: f32) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(east + x, y, z);
    let from = v(SHORE - VALLEY, 0.0, MIDDLE);
    let planks = std::array::from_fn(|_| l.slab(from, PLANK, Look::Mover));
    let deck = l.slab(from, DECK, Look::Mover);
    let wheel = Wheel { from, gone: 0.0, speed: 0.0, deck, planks, aboard: [false; 2], wait: 0 };
    for (n, &block) in planks.iter().enumerate() {
        l.blocks[block].center = wheel.plank(n) - Vec3::Y * l.blocks[block].half.y;
    }
    l.floor_mut().wheel = Some(wheel);
    for (n, (steps, bells)) in KNOTS.into_iter().enumerate() {
        let axle = from + Vec3::X * steps * STEP;
        let bar = l.wall(axle + Vec3::new(AHEAD, -REACH - 1.0, -3.6), axle + Vec3::new(AHEAD + 0.8, 0.4, 3.6), Look::Gate(KNOT + n));
        slide(l, KNOT + n, bar, Vec3::NEG_Y * 12.0, true);
        // 낮은 빗장을 뛰어넘거나 올라타지 못하게, 울릴 때까지 골짜기를 끝까지 막는다. 장치 앞은 스킬과 방울이 지나는 막이다.
        for (low, high, look, by) in [(-REACH - 2.0, 0.4, Look::Unseen, -60.0), (0.4, FENCE, Look::Barrier, -FENCE - REACH - 2.0), (FENCE, 60.0, Look::Unseen, 72.0)] {
            let part = l.wall(v(axle.x - east + AHEAD, low, -12.0), v(axle.x - east + AHEAD + 0.2, high, 4.6), look);
            slide(l, KNOT + n, part, Vec3::Y * by, true);
        }
        let hold = (bells.len() > 1).then_some(BOTH);
        l.switches.extend(bells.iter().map(|&(kind, [x, y])| Switch { kind, ..bell(KNOT + n, axle + Vec3::new(x, y, 0.0), hold) }));
        if hold.is_some() {
            pair(l, [Element::Wind, Element::Fire], axle + Vec3::new(0.0, 6.0, -6.0), Vec3::X);
        }
    }
    // 불을 배우자마자 써야 바퀴에 탄다. 방을 끝내는 번호에 넣어 구슬 없이는 끝나지 않는다.
    l.switch(SwitchKind::Orb(Skill::Fire), MEADOW, v(FLAME.x, FLAME.y, FLAME.z));
    hurdle(l, east + WALL, 0.0, [-7.0, 0.0], 5.0, Look::Cracked);
    pair(l, [Element::Fire; 2], v(WALL - 3.0, 7.0, -8.0), Vec3::X);
    // 널이 넘어가는 꼭대기를 따라 동전이 늘어선다.
    l.floor_mut().coins.extend((0..9).map(|n| from + Vec3::new(ROLL * (0.12 + n as f32 * 0.095), REACH + 1.4, 0.0)));
    post(l, Lesson::Shoot, from + Vec3::new(4.0, 6.0, -6.0), Vec3::X);
    // 옆에서 바퀴 전체를 본다. 널이 어디로 도는지 한눈에 보인다.
    let shot = Shot { back: 25.0, up: 4.0, aim: 1.5, ..SECTION };
    l.zone(v(-WIDE - 1.0, -20.0, -13.0), v(5.0, 60.0, 4.6), View::Side { dir: Vec3::NEG_Z, at: v(0.0, 0.0, MIDDLE), shot });
}

impl World {
    /// 바퀴를 한 틱 굴리고, 탄 사람을 싣고 간다.
    pub(crate) fn step_wheel(&mut self) {
        let Some(mut wheel) = self.level.floor.as_mut().and_then(|f| f.wheel.take()) else { return };
        let floor = self.level.floor.as_ref().expect("방금 보았다");
        let room = floor.room(wheel.from);
        let axle = wheel.axle();
        let deck = wheel.deck;
        let valley = wheel.from.x - SHORE + 0.5..wheel.from.x + ROLL + SHORE - 0.5;
        let on = |p: &Player, n: usize| self.level.blocks[n].holds(p.pos);
        let here = |p: &&Player| floor.room(p.pos) == room;
        let mut lean = vec![];
        let mut left = [false; 2];
        for i in 0..2 {
            let Some(p) = self.players[i].as_ref().filter(here) else {
                wheel.aboard[i] = false;
                continue;
            };
            if p.active() && p.ground.is_some() {
                // 골짜기 위에서 디딘 것은 무엇이든 바퀴의 것으로 친다. 가라앉는 빗장에 탄 사람도 되돌아올 자리를 잃지 않는다.
                wheel.aboard[i] = valley.contains(&p.pos.x);
                if on(p, deck) {
                    lean.push(((p.pos.x - axle.x) / (DECK.x / 2.0 - 1.0)).clamp(-1.0, 1.0));
                }
            }
            left[i] = !wheel.aboard[i] && p.safe.x < wheel.from.x;
        }
        let riding = wheel.aboard.contains(&true);
        wheel.wait = if riding && left.contains(&true) { wheel.wait + 1 } else { 0 };
        let steer = lean.iter().sum::<f32>() / lean.len().max(1) as f32;
        let goal = match () {
            _ if riding && wheel.gone < ROLL && wheel.wait == 0 => CRUISE + LEAN * steer,
            _ if !riding && left.contains(&true) => -RETURN,
            _ => 0.0,
        };
        let fetch = wheel.wait > WAIT;
        wheel.speed += (goal - wheel.speed).clamp(-EASE, EASE);
        let want = wheel.gone + wheel.speed * DT;
        // 되돌아올 때는 이미 연 빗장만 지난다.
        wheel.gone = want.clamp(0.0, wheel.stop(&self.level, self.tick).max(wheel.gone.min(want)));
        if wheel.gone != want {
            wheel.speed = 0.0;
        }
        for (n, block) in wheel.planks.into_iter().enumerate() {
            self.carry(block, wheel.plank(n) - Vec3::Y * self.level.blocks[block].half.y);
        }
        self.carry(wheel.deck, wheel.axle() - Vec3::Y * self.level.blocks[wheel.deck].half.y);
        let short = if self.solo() { SOLO_BUBBLE_TICKS } else { BUBBLE_TICKS } - NET_TICKS;
        for (i, p) in self.players.iter_mut().enumerate() {
            let Some(p) = p.as_mut().filter(|p| wheel.aboard[i] || left[i] || p.pos.x < wheel.from.x + ROLL + SHORE) else { continue };
            if self.level.floor.as_ref().is_none_or(|f| f.room(p.pos) != room) {
                continue;
            }
            // 골짜기로 떨어지거나 빗장과 함께 가라앉으면 바로 받아 올린다.
            let fell = p.active() && p.pos.y < wheel.from.y - REACH - 1.6;
            let called = fetch && left[i] && p.active();
            wheel.aboard[i] |= called;
            if wheel.aboard[i] {
                p.safe = wheel.axle() + Vec3::new(if i == 0 { -1.0 } else { 1.0 }, RADIUS, 0.0);
            }
            if fell || called {
                p.enter_bubble();
                p.state = State::Bubble { ticks: short };
            }
        }
        self.level.floor_mut().wheel = Some(wheel);
    }
}

/// 둑의 벽을 부수고 가운데 발판으로 건너가 앞에 서고, 막히면 빗장의 장치를 켠다.
pub(super) fn bot(bot: &Bot, east: f32) -> Input {
    let wheel = bot.w.level.floor.as_ref().and_then(|f| f.wheel.as_ref()).expect("골짜기에는 바퀴가 있다");
    let (p, axle) = (bot.p, wheel.axle());
    let x = p.pos.x;
    let step = |goal: Vec3, wide: Vec2| spring(bot, goal + Vec3::Z * bot.lane * 0.5, wide);
    if wheel.gone >= ROLL && x > axle.x - DECK.x / 2.0 {
        let plank = axle + Vec3::X * REACH;
        return if x < axle.x + DECK.x / 2.0 + 0.4 && p.pos.y < 1.5 { step(plank, PLANK) } else { bot.go(east + 5.0, 0.0, MIDDLE) };
    }
    if x < east + WALL && bot.w.level.blocks.iter().any(|b| b.look == Look::Cracked && (b.center.x - east - WALL).abs() < 1.0 && b.half.y > 0.0) {
        return breach(bot, east);
    }
    if x < axle.x - REACH - PLANK.x / 2.0 {
        return if wheel.gone < 0.1 { step(axle - Vec3::X * REACH, PLANK) } else { bot.walk(Vec3::new(east - WIDE + BANK - 1.6, 0.0, MIDDLE)) };
    }
    if (x - axle.x).abs() > DECK.x / 2.0 {
        return step(axle, DECK);
    }
    // 앞을 막은 빗장의 것만 켠다. 다음 빗장의 바람개비를 미리 돌리려 물러서면 바퀴도 물러난다.
    let next = (KNOT..KNOT + KNOTS.len()).find(|n| !bot.on(*n) && !bot.w.level.gates.iter().any(|g| g.group == *n && g.t >= 1.0));
    let near = |s: &&crate::level::Switch| Some(s.group) == next && s.on_until < bot.w.tick && s.pos.distance(p.pos) < 18.0;
    let own = |s: &&Switch| match s.kind {
        SwitchKind::Vane => mine(bot, Spell::Gust),
        SwitchKind::Brazier => mine(bot, Spell::Ember),
        _ => true,
    };
    match bot.w.level.switches.iter().filter(near).find(own) {
        // 발판의 앞쪽에서는 돌풍이 닿지 않는다.
        Some(s) if s.kind == SwitchKind::Vane && s.pos.x < x - 8.7 && x > axle.x - 3.4 => bot.walk(axle - Vec3::X * 3.4),
        Some(s) if s.kind == SwitchKind::Vane => stand(bot, axle - Vec3::X * 3.4, |_| cast(bot, Spell::Gust, s.pos)),
        Some(s) if s.kind == SwitchKind::Brazier => cast(bot, Spell::Ember, s.pos),
        // 그쪽을 본 다음에 쏜다.
        Some(s) if (s.pos.x - x) * p.facing.x > 0.0 && p.facing.x.abs() > 0.9 => Input { attack: true, ..Default::default() },
        Some(s) => bot.walk(p.pos + Vec3::X * (s.pos.x - x).signum()),
        None => bot.walk(axle + Vec3::new(3.0, 0.0, bot.lane * 0.5)),
    }
}

/// 구슬에서 불을 배우고, 1P의 기름에 2P가 불을 붙인다.
fn breach(bot: &Bot, east: f32) -> Input {
    let w = bot.w;
    let wall = Vec3::new(east + WALL, 1.2, MIDDLE);
    if w.level.switches.iter().any(|s| s.kind == SwitchKind::Orb(Skill::Fire) && s.on_until == 0) {
        return bot.walk(Vec3::X * east + FLAME);
    }
    let oil = w.level.floor.as_ref().and_then(|f| f.spells.oils.iter().find(|o| o.at.distance(wall) < 4.0));
    let (spell, at) = oil.map_or((Spell::Oil, wall), |o| (Spell::Ember, o.at));
    stand(bot, wall - Vec3::X * if mine(bot, spell) { 5.0 } else { 7.0 }, |b| if mine(b, spell) { cast(b, spell, at) } else { Input::default() })
}

#[cfg(test)]
mod tests {
    use super::super::meadow;
    use super::super::tree::tests::alone;
    use super::*;
    use crate::castle::Place;
    use crate::rpg::Ware;

    fn world(players: &[usize]) -> World {
        let mut w = World::new(alone(meadow::WIDE, MEADOW, meadow::build));
        w.party.clear(Place::Rooms);
        w.level.floor_mut().camp = Some(0);
        players.iter().for_each(|&i| w.join(i));
        w.step([Input::default(); 2]);
        w
    }

    fn wheel(w: &World) -> &Wheel {
        w.level.floor.as_ref().unwrap().wheel.as_ref().unwrap()
    }

    fn put(w: &mut World, i: usize, at: Vec3) {
        let p = w.players[i].as_mut().unwrap();
        (p.pos, p.prev_pos, p.vel, p.ground) = (at + Vec3::Y * RADIUS, at + Vec3::Y * RADIUS, Vec3::ZERO, None);
        w.step([Input::default(); 2]);
    }

    /// 모두 풀밭에 내릴 때까지의 틱.
    fn cross(w: &mut World, seconds: u32) -> u32 {
        let start = w.tick;
        while w.players.iter().flatten().any(|p| p.pos.x < WIDE + 2.0 || !p.active()) {
            assert!(w.tick - start < seconds * 60, "{:?} {:?}", wheel(w), w.players.iter().flatten().map(|p| (p.pos, p.state)).collect::<Vec<_>>());
            let inputs = std::array::from_fn(|i| w.players[i].as_ref().filter(|p| p.active()).map_or(Input::default(), |p| meadow::bot(&Bot::new(w, i, p), 0.0)));
            w.step(inputs);
        }
        w.tick - start
    }

    #[test]
    fn everyone_rides_across() {
        for players in [&[0][..], &[1], &[0, 1]] {
            for late in [0, 37, 90] {
                let mut w = world(players);
                (0..late).for_each(|_| w.step([Input::default(); 2]));
                println!("{players:?}: {:.1}초, 기절 {}", cross(&mut w, 60) as f32 / 60.0, w.faints);
            }
        }
    }

    #[test]
    fn a_plank_carries_its_rider_over_the_top_and_leaning_steers() {
        let mut w = world(&[0, 1]);
        let (deck, plank) = (wheel(&w).axle(), wheel(&w).plank(0));
        put(&mut w, 0, deck + Vec3::X * 3.0);
        put(&mut w, 1, plank);
        let mut high = 0f32;
        for _ in 0..240 {
            w.step([Input::default(); 2]);
            high = high.max(w.players[1].as_ref().unwrap().pos.y);
        }
        assert!(high > REACH, "널이 {high}까지만 올랐다");
        assert!(wheel(&w).speed == 0.0, "울리지 않은 빗장 앞에서 멈춘다");
        let blocked = wheel(&w).gone;
        let back = wheel(&w).axle() - Vec3::X * 3.5;
        put(&mut w, 0, back);
        (0..60).for_each(|_| w.step([Input::default(); 2]));
        assert!(wheel(&w).gone < blocked, "뒤로 기울이면 물러난다");
    }

    #[test]
    fn whoever_falls_comes_back_to_the_wheel() {
        let mut w = world(&[0]);
        let deck = wheel(&w).axle();
        put(&mut w, 0, deck);
        (0..90).for_each(|_| w.step([Input::default(); 2]));
        // 밑의 널까지 지나친 자리
        let side = wheel(&w).axle() + Vec3::new(0.0, -10.6, 5.0);
        put(&mut w, 0, side);
        let start = w.tick;
        while w.players[0].as_ref().unwrap().ground.is_none() {
            assert!(w.tick - start < 300);
            w.step([Input::default(); 2]);
        }
        assert!(w.players[0].as_ref().unwrap().pos.y > 0.0);
        assert!(wheel(&w).aboard[0] && w.falls + w.faints == 0, "{:?} {} {}", wheel(&w), w.falls, w.tick - start);
    }

    #[test]
    fn a_friend_left_on_the_bank_is_brought_aboard_and_an_empty_wheel_returns() {
        let mut w = world(&[0, 1]);
        let deck = wheel(&w).axle();
        put(&mut w, 0, deck);
        (0..WAIT + 200).for_each(|_| w.step([Input::default(); 2]));
        assert_eq!(wheel(&w).aboard, [true; 2]);
        w.leave(0);
        assert!(wheel(&w).gone > 0.0);
        put(&mut w, 1, Vec3::new(8.0, 0.0, 0.0));
        (0..600).for_each(|_| w.step([Input::default(); 2]));
        assert_eq!(wheel(&w).gone, 0.0);
    }

    #[test]
    fn friends_may_come_and_go_on_the_wheel() {
        for tick in (30..1200).step_by(90) {
            for (players, i) in [(&[0, 1][..], 0), (&[0, 1], 1), (&[0], 1), (&[1], 0)] {
                let mut w = world(players);
                for _ in 0..tick {
                    let inputs = std::array::from_fn(|i| w.players[i].as_ref().filter(|p| p.active()).map_or(Input::default(), |p| meadow::bot(&Bot::new(&w, i, p), 0.0)));
                    w.step(inputs);
                }
                if w.players[i].is_some() { w.leave(i) } else { w.join(i) }
                cross(&mut w, 60);
            }
        }
    }

    /// 바퀴가 `n`번째 빗장 앞에 막혀 선 방.
    fn knotted(players: &[usize], n: usize) -> World {
        let mut w = world(players);
        w.party.learn(Skill::Fire);
        let open = KNOT..KNOT + n;
        w.level.switches.iter_mut().filter(|s| open.contains(&s.group)).for_each(|s| s.on_until = u32::MAX);
        w.level.gates.iter_mut().filter(|g| open.contains(&g.group)).for_each(|g| g.t = 1.0);
        w.level.floor_mut().wheel.as_mut().unwrap().gone = KNOTS[n].0 * STEP;
        w.step([Input::default(); 2]);
        let deck = wheel(&w).axle();
        players.iter().for_each(|&i| put(&mut w, i, deck + Vec3::new(3.0, 0.0, i as f32 - 0.5)));
        w
    }

    /// 내려가는 빗장에 올라타도 바퀴로 돌아오고, 그사이 짝이 나가도 혼자 끝까지 간다.
    #[test]
    fn riding_a_bolt_down_never_strands_anyone() {
        for (players, i) in [(&[0][..], 0), (&[1], 1), (&[0, 1], 0), (&[0, 1], 1)] {
            for n in 0..KNOTS.len() {
                for late in [0, 200, 900] {
                    for alone in [false, true] {
                        let mut w = knotted(players, n);
                        let bar = w.level.blocks.iter().find(|b| b.look == Look::Gate(KNOT + n)).unwrap();
                        let top = bar.center + Vec3::new(bar.half.x - 0.01, bar.half.y, 0.0);
                        put(&mut w, i, top);
                        (0..10).for_each(|_| w.step([Input::default(); 2]));
                        assert!(w.players[i].as_ref().is_some_and(|p| p.ground.is_some() && p.pos.x > top.x - 0.1), "빗장 위에 서야 한다");
                        w.level.switches.iter_mut().filter(|s| s.group == KNOT + n).for_each(|s| s.on_until = u32::MAX);
                        (0..late).for_each(|_| w.step([Input::default(); 2]));
                        if alone && players.len() > 1 {
                            w.leave(1 - i);
                        }
                        cross(&mut w, 60);
                    }
                }
            }
        }
    }

    /// 장화를 신고 두 번 뛰어도 닫힌 빗장을 넘지 못한다.
    #[test]
    fn nobody_leaps_past_a_shut_bolt() {
        for (i, n, boots) in (0..12).map(|k| (k % 2, k / 2 % 3, k >= 6)) {
            let mut w = knotted(&[i], n);
            if boots {
                w.party.wares.push(Ware::Boots);
            }
            let axle = wheel(&w).axle();
            for (first, again) in (0..60).step_by(4).flat_map(|a| (8..64).step_by(8).map(move |b| (a, a + b))) {
                put(&mut w, i, axle - Vec3::X * 3.0);
                for t in 0..110 {
                    let p = w.players[i].as_ref().unwrap();
                    if !p.active() {
                        break;
                    }
                    assert!(p.pos.x < axle.x + AHEAD, "{i} {n} 장화 {boots} {first} {again}: {}", p.pos);
                    let jump = (first..again - 2).contains(&t) || t >= again;
                    let input = Input { jump, ..Bot::new(&w, i, p).walk(p.pos + Vec3::X * 5.0) };
                    let mut inputs = [Input::default(); 2];
                    inputs[i] = input;
                    w.step(inputs);
                }
                let p = w.players[i].as_mut().unwrap();
                p.state = State::Active;
            }
        }
        // 회오리나 폭발로 떠도, 빗장 옆으로 떨어지며 돌아가도 틈이 없다.
        let l = alone(meadow::WIDE, MEADOW, meadow::build);
        for (steps, _) in KNOTS {
            let axle = l.floor.as_ref().unwrap().wheel.as_ref().unwrap().axle() + Vec3::X * steps * STEP;
            for (y, z) in (-21..119).flat_map(|y| (-23..=9).map(move |z| (y as f32 / 2.0, z as f32 / 2.0))) {
                let from = Vec3::new(axle.x + AHEAD - 0.5, y, z);
                assert!(l.blocks.iter().any(|b| b.solid() && b.ray(from, Vec3::X * 2.0).is_some_and(|(t, _)| t < 1.0)), "{from}");
            }
        }
    }
}
