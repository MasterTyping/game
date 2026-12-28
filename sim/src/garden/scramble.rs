//! 긴 풀밭의 첫머리, 큰길에서 비켜난 빈터에서 벌이는 별씨 다툼. 떨어지는 별씨를 더 많이 줍는 쪽이 이긴다. 가까이서 밀치면 하나둘 흘린다.
//! 이겨도 져도 얻고 잃는 것이 없고, 하지 않아도 막히는 것이 없다. 혼자면 도깨비불이 상대다.

use glam::{Quat, Vec3};

use super::works::Stand;
use super::{SPANS, wheel};
use crate::camera::Pose;
use crate::level::Level;
use crate::rpg::Event;
use crate::{DT, Input, World};

/// 셈을 세는 틱, 다투는 틱, 끝난 뒤 바로 다시 할 수 있는 틱.
pub const READY: u32 = 180;
pub const LONG: u32 = 45 * 60;
pub const AFTER: u32 = 10 * 60;
/// 빈터의 가운데.
pub const GLADE: Vec3 = Vec3::new(SPANS[2][0] + wheel::WIDE + 13.0, 0.0, -22.5);
/// 처음 겨룰 때 서는 자리와 그 둘레.
pub const POST: (Vec3, f32) = (Vec3::new(GLADE.x - 5.0, 0.0, -12.5), 2.6);
/// 빈터의 가운데에서 이보다 멀어지면 그만둔 것이다.
const AWAY: f32 = 17.0;
/// 별씨를 줍는 거리, 내려오는 빠르기, 바닥에 남는 틱.
const PICK: f32 = 1.35;
const SINK: f32 = 3.2;
const STAYS: u32 = 7 * 60;
/// 별씨가 돋는 간격과 금빛 별씨의 차례, 그 값.
const EVERY: u32 = 42;
const GOLD_EVERY: u32 = 11;
pub const GOLD: u32 = 3;
/// 밀치는 거리, 다시 밀칠 수 있을 때까지, 밀린 사람이 다시 밀리지 않는 틱, 흘리는 수.
pub const SHOVE: f32 = 2.8;
const WAIT: u32 = 45;
const SAFE: u32 = 100;
const SPILL: u32 = 2;
/// 도깨비불의 빠르기.
const WISP: f32 = 2.3;
/// 별씨를 삼킨 뒤 잠시 머무는 틱.
const GULP: u32 = 55;

#[derive(Clone, Copy, Debug)]
pub struct Star {
    pub pos: Vec3,
    /// 다 내려오면 뜨는 높이.
    pub rest: f32,
    pub gold: bool,
    pub age: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct Wisp {
    pub pos: Vec3,
    pub prev: Vec3,
    vel: Vec3,
    pub stun: u32,
}

#[derive(Clone, Debug)]
pub struct Bout {
    pub age: u32,
    pub score: [u32; 2],
    pub stars: Vec<Star>,
    /// 혼자일 때의 상대. 사람이 비운 자리의 점수를 쓴다.
    pub wisp: Option<Wisp>,
    count: u32,
    luck: u32,
    held: [bool; 2],
    pub shoved: [u32; 2],
    wait: [u32; 2],
    from: Pose,
}

impl Bout {
    pub fn left(&self) -> u32 {
        (READY + LONG).saturating_sub(self.age)
    }

    pub fn over(&self) -> bool {
        self.age >= READY + LONG
    }

    /// 이긴 쪽. 비기면 `None`이다.
    pub fn winner(&self) -> Option<usize> {
        (self.score[0] != self.score[1]).then(|| usize::from(self.score[1] > self.score[0]))
    }

    fn dice(&mut self) -> f32 {
        self.luck = self.luck.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.luck >> 8) as f32 / (1 << 24) as f32
    }

    pub(super) fn view(&self) -> Pose {
        // 벼랑과 큰길을 등지고 남서쪽에서 본다.
        let pose = Pose { lens: 52.0, ..Pose::new(GLADE + Vec3::new(-10.0, 14.5, 15.2), GLADE + Vec3::new(0.0, -1.0, 1.6)) };
        let part = (self.age as f32 / 60.0).min(1.0);
        self.from.lerp(pose, part * part * (3.0 - 2.0 * part))
    }
}

/// `spot`에서 바닥 바로 위까지 내려올 별씨.
fn star(level: &Level, spot: Vec3, gold: bool) -> Star {
    let floor = level.ground_below(spot).map_or(0.0, |g| spot.y - g.dist);
    Star { pos: spot, rest: floor + 0.8, gold, age: 0 }
}

impl World {
    pub fn bout(&self) -> Option<&Bout> {
        self.level.floor.as_ref()?.garden.bout.as_ref()
    }

    pub(super) fn challenge(&mut self) {
        let first = self.players.iter().position(Option::is_some).unwrap_or(0);
        let luck = self.tick.wrapping_mul(0x9e37_79b9) | 1;
        let wisp = self.solo().then(|| Wisp { pos: GLADE + Vec3::new(0.0, 2.2, -5.0), prev: GLADE, vel: Vec3::ZERO, stun: 0 });
        let bout = Bout { age: 0, score: [0; 2], stars: vec![], wisp, count: 0, luck, held: [true; 2], shoved: [0; 2], wait: [0; 2], from: self.cameras[first].pose() };
        self.level.floor_mut().garden.bout = Some(bout);
        // 빈터를 떠돌던 적은 제자리로 보낸다. 다투는 동안에는 움직이지 않는다.
        for e in self.level.enemies.iter_mut().filter(|e| (e.pos - GLADE).with_y(0.0).length() < 13.0) {
            (e.pos, e.prev_pos) = (e.home, e.home);
        }
        self.notify(Event::Cue(4), GLADE + Vec3::Y);
    }

    pub(super) fn step_bout(&mut self) {
        let Some(mut bout) = self.level.floor_mut().garden.bout.take() else { return };
        bout.age += 1;
        let gone = |p: &crate::Player| (p.pos - GLADE).with_y(0.0).length() > AWAY;
        // 사람 수가 바뀌거나 누가 떠나면 그만둔다.
        if bout.wisp.is_some() != self.solo() || self.players.iter().flatten().any(gone) || bout.age >= READY + LONG + AFTER {
            return;
        }
        for n in bout.shoved.iter_mut().chain(&mut bout.wait) {
            *n = n.saturating_sub(1);
        }
        let mut cues = vec![];
        if bout.age == READY || bout.age == READY + LONG {
            cues.push((9, GLADE + Vec3::Y * 2.0));
        }
        if bout.over() {
            bout.stars.clear();
        } else if bout.age >= READY {
            if (bout.age - READY) % EVERY == 0 {
                bout.count += 1;
                let gold = bout.count % GOLD_EVERY == 0;
                // 금빛은 늘 한가운데에 내려, 둘이 한곳으로 모인다.
                let far = if gold { 0.0 } else { 2.8 + 5.4 * bout.dice() };
                let spot = GLADE + Quat::from_rotation_y(bout.dice() * std::f32::consts::TAU) * Vec3::X * far + Vec3::Y * 8.0;
                bout.stars.push(star(&self.level, spot, gold));
            }
            self.step_wisp(&mut bout);
            let wisp = bout.wisp.map(|w| (w.pos, w.stun == 0));
            // 빈자리는 도깨비불이 채운다. 둘이 함께 닿으면 가까운 쪽이 줍는다.
            let bodies: [Option<Vec3>; 2] = std::array::from_fn(|i| match &self.players[i] {
                Some(p) => p.active().then_some(p.pos),
                None => wisp.filter(|w| w.1).map(|w| w.0),
            });
            let (score, mut gulp) = (&mut bout.score, false);
            bout.stars.retain_mut(|s| {
                s.age += 1;
                s.pos.y = (s.pos.y - SINK * DT).max(s.rest);
                let near = |i: &usize| bodies[*i].map_or(f32::MAX, |b| b.distance(s.pos));
                let who = (0..2).min_by(|a, b| near(a).total_cmp(&near(b))).filter(|i| near(i) < PICK && s.age > 30);
                if let Some(i) = who {
                    gulp |= self.players[i].is_none();
                    score[i] += if s.gold { GOLD } else { 1 };
                    cues.push((if s.gold { 11 } else { 10 }, s.pos));
                }
                who.is_none() && s.age < STAYS
            });
            if let Some(w) = bout.wisp.as_mut().filter(|_| gulp) {
                w.stun = GULP;
            }
        }
        self.level.floor_mut().garden.bout = Some(bout);
        for (cue, at) in cues {
            self.notify(Event::Cue(cue), at);
        }
    }

    /// 도깨비불은 가깝고 값진 별씨를 쫓되, 사람이 먼저 닿을 것은 두고 간다.
    fn step_wisp(&self, bout: &mut Bout) {
        let Some(wisp) = &mut bout.wisp else { return };
        wisp.prev = wisp.pos;
        wisp.stun = wisp.stun.saturating_sub(1);
        let rival = self.players.iter().flatten().next().map_or(Vec3::MAX, |p| p.pos);
        let worth = |s: &&Star| wisp.pos.distance(s.pos) - if s.gold { 3.0 } else { 0.0 } + (9.0 - rival.distance(s.pos)).max(0.0);
        let goal = bout.stars.iter().min_by(|a, b| worth(a).total_cmp(&worth(b))).map_or(GLADE + Vec3::Y, |s| s.pos.with_y(s.pos.y.min(2.4)));
        let want = if wisp.stun > 0 { Vec3::ZERO } else { (goal - wisp.pos).clamp_length_max(1.0) * WISP };
        wisp.vel += (want - wisp.vel).clamp_length_max(16.0 * DT);
        wisp.pos += wisp.vel * DT;
    }

    /// 다투는 동안 공격 버튼은 방울 대신 밀치기다. 남은 입력을 돌려준다.
    pub(crate) fn spar(&mut self, i: usize, input: Input) -> Input {
        // 바닥의 높이를 재는 동안 층을 빌리므로 잠시 꺼내 둔다.
        let Some(mut bout) = self.level.floor.as_mut().and_then(|f| f.garden.bout.take()) else { return input };
        let over = bout.over();
        let left = if over { input } else { self.shove(&mut bout, i, input) };
        self.level.floor_mut().garden.bout = Some(bout);
        left
    }

    fn shove(&mut self, bout: &mut Bout, i: usize, input: Input) -> Input {
        let pressed = !std::mem::replace(&mut bout.held[i], input.attack) && input.attack;
        let left = Input { attack: false, spell: false, other: false, ..input };
        let me = match &self.players[i] {
            Some(p) if pressed && p.active() && p.morph == 0 && bout.age >= READY && bout.wait[i] == 0 => p.pos,
            _ => return left,
        };
        bout.wait[i] = WAIT;
        let foe = 1 - i;
        let at = self.players[foe].as_ref().filter(|p| p.active()).map(|p| p.pos).or(bout.wisp.map(|w| w.pos)).unwrap_or(Vec3::MAX);
        let hit = at.distance(me) < SHOVE && bout.shoved[foe] == 0;
        if hit {
            let push = (at - me).with_y(0.0).normalize_or(Vec3::X);
            bout.shoved[foe] = SAFE;
            let spill = bout.score[foe].min(SPILL);
            bout.score[foe] -= spill;
            for n in 0..spill {
                let away = Quat::from_rotation_y(n as f32 * 1.4 - 0.7) * push * 2.6;
                // 빈터 밖으로는 흘리지 않는다.
                let spot = GLADE + (at + away - GLADE).with_y(0.0).clamp_length_max(8.0) + Vec3::Y * 3.0;
                bout.stars.push(star(&self.level, spot, false));
            }
            if let Some(w) = &mut bout.wisp {
                (w.vel, w.stun) = (push * 12.0, 55);
            }
            if let Some(p) = &mut self.players[foe] {
                p.let_go();
                (p.vel, p.ground, p.coyote, p.stun, p.facing) = (push * 11.0 + Vec3::Y * 7.0, None, 0, 28, -push);
            }
        }
        self.notify(Event::Cue(if hit { 8 } else { 6 }), if hit { at } else { me });
        left
    }

    /// 놀이의 화면을 함께 보는 동안 적은 움직이지 않는다.
    pub(crate) fn at_play(&self) -> bool {
        self.trip().is_some() || self.bout().is_some_and(|b| !b.over())
    }
}

/// 겨룸을 청할 자리에 섰는지. 막 끝났으면 빈터 어디서나 다시 청한다.
pub(super) fn beside(w: &World, p: Vec3) -> Option<Stand> {
    let near = |at: Vec3, far: f32| (p - at).with_y(0.0).length() < far;
    let near = match w.bout() {
        Some(b) => b.age > READY + LONG + 45 && near(GLADE, AWAY),
        None => near(POST.0, POST.1) && p.y < 2.0,
    };
    near.then_some(Stand::Duel)
}

#[cfg(test)]
mod tests {
    use super::super::rail::tests::{put, world};
    use super::*;
    use crate::RADIUS;

    const IDLE: Input = Input::IDLE;
    const CALL: Input = Input { special: true, ..IDLE };

    /// 가까운 별씨로 걷고, 상대가 닿으면 `rude`일 때 민다.
    fn chase(w: &World, i: usize, rude: bool) -> Input {
        let (Some(b), Some(p)) = (w.bout(), &w.players[i]) else { return IDLE };
        let Some(star) = b.stars.iter().filter(|s| s.pos.y < 2.5).min_by(|a, b| a.pos.distance(p.pos).total_cmp(&b.pos.distance(p.pos))) else { return IDLE };
        let way = (star.pos - p.pos).with_y(0.0);
        let c = &w.cameras[i];
        // 지나치지 않게 미리 늦춘다.
        let go = way - p.vel.with_y(0.0) * 0.3;
        let foe = w.players[1 - i].as_ref().map(|q| q.pos).or(b.wisp.map(|w| w.pos)).unwrap();
        Input { stick: glam::Vec2::new(go.dot(c.right()), go.dot(c.heading)).clamp_length_max(1.0), jump: star.pos.y > p.pos.y + 0.9 && way.length() < 3.0 && !p.held.jump, attack: rude && foe.distance(p.pos) < 2.4 && !p.held.attack, ..IDLE }
    }

    fn begin(players: &[usize]) -> World {
        let mut w = world(players);
        put(&mut w, POST.0);
        w.step([CALL; 2]);
        assert!(w.bout().is_some());
        w
    }

    /// 끝까지 하면 이긴 쪽이 있고, 바로 다시 할 수 있으며, 그대로 두면 저절로 끝난다. 얻고 잃는 것은 없다.
    #[test]
    fn a_bout_ends_and_can_be_played_again() {
        for players in [&[0][..], &[1], &[0, 1]] {
            let mut w = begin(players);
            // 빈터에 놓인 동전은 다투지 않아도 줍는 것이다.
            w.level.floor_mut().coins.clear();
            let before = (w.party.purse, w.party.xp);
            for round in 0..2 {
                while !w.bout().unwrap().over() {
                    w.step([chase(&w, 0, true), chase(&w, 1, true)]);
                    assert!(w.one_screen);
                }
                let score = w.bout().unwrap().score;
                println!("{players:?} {round}: {score:?}");
                assert!(score.iter().all(|s| *s > 3), "{players:?} {score:?}");
                (0..60).for_each(|_| w.step([IDLE; 2]));
                if round == 0 {
                    w.step([CALL; 2]);
                    assert!(w.bout().unwrap().age < 3);
                }
            }
            (0..AFTER).for_each(|_| w.step([IDLE; 2]));
            assert!(w.bout().is_none() && (w.party.purse, w.party.xp) == before && w.faints == 0);
        }
    }

    /// 혼자 할 때의 상대는 부지런하면 이기고 가만히 있으면 진다.
    #[test]
    fn the_wisp_is_a_fair_rival() {
        let (mut won, mut games) = (0, 0);
        for wait in [0, 7, 19, 31, 47, 61] {
            for busy in [true, false] {
                let mut w = world(&[0]);
                put(&mut w, POST.0);
                (0..wait).for_each(|_| w.step([IDLE; 2]));
                w.step([CALL; 2]);
                while !w.bout().unwrap().over() {
                    w.step([if busy { chase(&w, 0, false) } else { IDLE }, IDLE]);
                }
                let b = w.bout().unwrap();
                println!("{busy} {:?}", b.score);
                if busy {
                    (won, games) = (won + u32::from(b.winner() == Some(0)), games + 1);
                } else {
                    assert_eq!(b.winner(), Some(1));
                }
            }
        }
        assert!(won * 2 >= games && won > 0, "{won}/{games}");
    }

    /// 밀치면 흘리고, 잇따라 밀리지 않으며, 방울은 나가지 않는다.
    #[test]
    fn a_shove_spills_stars_once() {
        let mut w = begin(&[0, 1]);
        while w.bout().unwrap().age < READY + 5 {
            w.step([IDLE; 2]);
        }
        for (i, x) in [(0, GLADE.x), (1, GLADE.x + 1.6)] {
            let p = w.players[i].as_mut().unwrap();
            (p.pos, p.vel) = (Vec3::new(x, RADIUS, GLADE.z), Vec3::ZERO);
        }
        let bout = w.level.floor_mut().garden.bout.as_mut().unwrap();
        (bout.score, bout.stars) = ([5, 5], vec![]);
        w.step([Input { attack: true, ..IDLE }, IDLE]);
        assert_eq!(w.bout().unwrap().score, [5, 3]);
        assert!(w.bout().unwrap().stars.len() == 2 && w.shots.is_empty() && w.players[1].as_ref().unwrap().vel.x > 5.0);
        for n in 0..WAIT + 3 {
            w.step([Input { attack: n % 2 == 1, ..IDLE }, IDLE]);
        }
        assert_eq!(w.bout().unwrap().score[1], 3);
    }

    /// 걸어 나가거나 짝이 들어오면 그만두고, 빈터는 전과 같다.
    #[test]
    fn walking_off_ends_the_bout() {
        let mut w = begin(&[0]);
        put(&mut w, GLADE + Vec3::new(20.0, 0.0, 20.0));
        assert!(w.bout().is_none() && !w.at_play());
        let mut w = begin(&[0]);
        w.join(1);
        w.step([IDLE; 2]);
        assert!(w.bout().is_none());
    }
}
