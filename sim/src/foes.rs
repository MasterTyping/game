//! 무리를 지어 싸우는 적의 몸짓: 겨누고, 덮치고, 지친다. 모든 공격은 자리를 먼저 알리고, 비켜 낸 사람에게 되받아칠 틈을 준다.

use glam::Vec3;

use crate::boss::{Hazard, HazardKind};
use crate::level::{Block, Enemy, EnemyKind, Look};
use crate::rooms::Bot;
use crate::{DT, Input, World};

/// 두 자리 사이를 벽이 막지 않는지.
pub(crate) fn clear(blocks: &[Block], from: Vec3, to: Vec3) -> bool {
    !blocks.iter().any(|b| b.solid() && b.look != Look::Unseen && b.ray(from, to - from).is_some_and(|(t, _)| t < 1.0))
}

/// 벽에 파묻힌 만큼 옆으로 밀려난 자리.
pub(crate) fn eased(blocks: &[Block], p: Vec3, radius: f32) -> Vec3 {
    let out = blocks.iter().filter(|b| b.solid()).filter_map(|b| b.push_out(p, radius)).filter(|(n, _)| n.y.abs() < 0.5);
    out.fold(p, |at, (n, depth)| at + (n * depth).with_y(0.0))
}

/// 집에서 이만큼까지 쫓고, 이보다 조금 더 멀리까지 본다.
const LEASH: f32 = 10.0;
const SIGHT: f32 = 14.0;
const WALK: f32 = 4.2;
const RUSH: f32 = 17.0;
/// 덮치는 틱.
const DASH: u32 = 26;
/// 던진 것이 떨어지기까지 바닥에 표시가 있는 틱.
const LOB: u32 = 48;
/// 땅을 치는 고리가 퍼지는 빠르기(m/s)와 틱.
const RING: (f32, u32) = (9.0, 62);
/// 큰 몸이 한 번 밟히거나 들이받힌 뒤 다시 듣지 않는 틱과, 그때 다치는 양.
const NUMB: u32 = 40;
const BUMP: f32 = 45.0;

/// 지금 하려는 공격. 그림이 바닥에 그대로 그린다. `near`는 다 겨눈 정도(0~1)다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Threat {
    /// 이 쪽으로 이만큼 덮친다.
    Rush { way: Vec3, far: f32, near: f32 },
    /// 제자리에서 땅을 친다.
    Slam { near: f32 },
}

impl EnemyKind {
    /// 이 파일의 몸짓으로 움직이는 적인지.
    pub fn fights(self) -> bool {
        matches!(self, EnemyKind::Rusher | EnemyKind::Thrower | EnemyKind::Elder)
    }

    /// 보통 적보다 큰 정도.
    pub fn bulk(self) -> f32 {
        match self {
            EnemyKind::Elder => 2.2,
            EnemyKind::Rusher => 1.3,
            EnemyKind::Thrower => 1.1,
            EnemyKind::Chaser | EnemyKind::Spiky => 1.0,
        }
    }

    /// 겨누는 틱과, 공격한 뒤 지쳐 있는 틱.
    fn beats(self) -> [u32; 2] {
        match self {
            EnemyKind::Elder => [54, 84],
            EnemyKind::Thrower => [32, 90],
            _ => [44, 62],
        }
    }
}

impl Enemy {
    /// 우두머리는 세 번에 한 번 땅을 친다.
    fn slams(&self) -> bool {
        self.kind == EnemyKind::Elder && self.round % 3 == 2
    }

    /// 겨누기, 덮치기, 지치기가 끝나는 때.
    fn ends(&self) -> [u32; 3] {
        let [wind, rest] = self.kind.beats();
        let dash = if self.kind == EnemyKind::Thrower || self.slams() { 1 } else { DASH };
        [wind, wind + dash, wind + dash + rest]
    }

    /// 지쳐서 두 배로 다친다. 닿아도 다치지 않는다.
    pub fn tired(&self) -> bool {
        self.beat > self.ends()[1]
    }

    /// 싸우는 몸짓의 어디쯤인지: 겨눈 정도(0~1), 덮치는 중이면 1보다 크고, 지쳤으면 2보다 크다. 쉬는 중이면 0이다.
    pub fn stage(&self) -> f32 {
        let [wind, dash, rest] = self.ends();
        match self.beat {
            b if b <= wind => b as f32 / wind as f32,
            b if b <= dash => 1.0 + (b - wind) as f32 / (dash - wind + 1) as f32,
            b => 2.0 + (b - dash) as f32 / (rest - dash + 1) as f32,
        }
    }

    pub fn threat(&self) -> Option<Threat> {
        let [wind, ..] = self.ends();
        let near = self.beat as f32 / wind as f32;
        match self.kind {
            _ if self.beat == 0 || self.beat > wind || !self.alive => None,
            EnemyKind::Thrower => None,
            _ if self.slams() => Some(Threat::Slam { near }),
            _ => Some(Threat::Rush { way: self.aim, far: RUSH * DASH as f32 * DT, near }),
        }
    }

    /// 한 틱 싸운다. `prey`는 보이는 사람 가운데 가장 가까운 자리다. 바닥에 남기는 공격은 돌려준다.
    pub(crate) fn fight(&mut self, prey: Option<Vec3>) -> Option<Hazard> {
        let to = prey.map(|p| (p - self.pos).with_y(0.0));
        let [wind, dash, rest] = self.ends();
        if self.beat == 0 {
            let far = if self.kind == EnemyKind::Thrower { 9.0 } else { 6.5 };
            let goal = match (prey, to) {
                (Some(_), Some(to)) if to.length() < far => {
                    self.beat = 1;
                    self.aim = to.normalize_or(Vec3::Z);
                    return None;
                }
                (Some(p), _) => p,
                _ => self.home,
            };
            self.go(goal, WALK);
            return None;
        }
        self.beat += 1;
        let hazard = |kind, pos: Vec3, size, grow, life| Hazard { kind, pos, prev_pos: pos, vel: Vec3::ZERO, size, grow, ticks: 0, life, way: Vec3::ZERO, turn: 0.0, wait: 0, reach: 1.0 };
        let foot = self.home.y - crate::ENEMY_RADIUS * self.kind.bulk();
        match self.beat {
            // 다 겨누기 조금 전에 방향을 굳혀, 보고 비킬 수 있다.
            b if b <= wind * 2 / 3 => self.aim = to.and_then(Vec3::try_normalize).unwrap_or(self.aim),
            b if b <= wind => {}
            b if b <= dash => match self.kind {
                EnemyKind::Thrower => return prey.map(|p| hazard(HazardKind::Rock, p.with_y(foot), 1.7, 0.0, LOB)),
                _ if self.slams() => return Some(hazard(HazardKind::Ring, self.pos.with_y(foot), 0.5, RING.0, RING.1)),
                _ => self.go(self.pos + self.aim * RUSH, RUSH),
            },
            b if b >= rest => (self.beat, self.round) = (0, self.round + 1),
            _ => {}
        }
        None
    }

    /// 집에서 `LEASH`보다 멀리는 가지 않는다.
    fn go(&mut self, goal: Vec3, speed: f32) {
        let goal = self.home + (goal - self.home).with_y(0.0).clamp_length_max(LEASH);
        self.pos = self.pos.move_towards(goal, speed * DT);
    }

    /// 다치는 양을 적의 사정에 맞춘다. 우두머리는 밟거나 들이받아도 한 번에 쓰러지지 않는다.
    pub(crate) fn takes(&mut self, damage: f32, tick: u32) -> f32 {
        if self.kind != EnemyKind::Elder {
            return if self.tired() { damage * 2.0 } else { damage };
        }
        if damage >= crate::rpg::SMASH {
            if self.numb > tick {
                return 0.0;
            }
            self.numb = tick + NUMB;
        }
        damage.min(BUMP) * if self.tired() { 2.0 } else { 1.0 }
    }
}

/// `home`의 적이 볼 수 있는 자리인지.
pub(crate) fn sees(home: Vec3, p: Vec3) -> bool {
    (p - home).with_y(0.0).length() < SIGHT && (p.y - home.y).abs() < 6.0
}

/// 곁에 보이는 무리와 싸우는 자동 입력. 알린 공격은 비켜서고, 지친 틈에 쏜다. 싸울 상대가 없으면 `None`이다.
pub(crate) fn duel(bot: &Bot) -> Option<Input> {
    let (w, p) = (bot.w, bot.p);
    let flat = |v: Vec3| v.with_y(0.0);
    let near = |e: &&Enemy| e.alive && e.pack.is_some() && sees(e.home, p.pos) && clear(&w.level.blocks, e.pos, p.pos);
    let foe = w.level.enemies.iter().filter(near).min_by(|a, b| a.pos.distance(p.pos).total_cmp(&b.pos.distance(p.pos)))?;
    let to = flat(foe.pos - p.pos);
    let ahead = to.normalize_or(Vec3::X);
    let room = 7.0 + foe.kind.bulk();
    // 멀면 벽과 울타리를 돌아가는 길로 다가간다.
    if to.length() > room + 2.0 {
        return None;
    }
    let mut wish = if to.length() < room - 3.0 { -ahead } else { ahead * 0.12 };
    let mut jump = false;
    for e in w.level.enemies.iter().filter(near) {
        let from = flat(p.pos - e.pos);
        let wide = crate::RADIUS + crate::ENEMY_RADIUS * e.kind.bulk() + 1.0;
        let rushing = e.kind != EnemyKind::Thrower && !e.slams() && e.beat > 0 && e.beat <= e.ends()[1];
        if rushing && from.length() < 12.0 && from.dot(e.aim) > -wide {
            let side = from - e.aim * from.dot(e.aim);
            if side.length() < wide + 0.6 {
                wish = side.normalize_or(e.aim.cross(Vec3::Y));
            }
        }
    }
    for h in &w.level.floor.as_ref()?.hazards {
        let from = flat(p.pos - h.pos);
        match h.kind {
            HazardKind::Ring => jump |= (0.0..h.grow * 0.28 + 0.6).contains(&(from.length() - h.size)),
            HazardKind::Rock if from.length() < h.size + 1.4 => wish = from.normalize_or(ahead.cross(Vec3::Y)),
            _ => {}
        }
    }
    // 벽에 막히면 벽을 따라 비켜선다.
    let free = |way: Vec3| clear(&w.level.blocks, p.pos, p.pos + way * 2.0);
    let way = wish.normalize_or(ahead);
    if wish.length() > 0.2 && !free(way) {
        wish = [0.8, -0.8, 1.6, -1.6, 2.4, -2.4].map(|turn| glam::Quat::from_rotation_y(turn) * way).into_iter().find(|&at| free(at)).unwrap_or(-way);
    }
    let input = bot.walk(p.pos + wish * 4.0);
    Some(Input { jump: jump || p.ground.is_none() && p.vel.y > 0.0, attack: p.facing.dot(ahead) > 0.6 && w.tick % 2 == 0, ..input })
}

impl World {
    /// 무리가 다 쓰러졌으면 그 무리의 스위치를 켠다.
    pub(crate) fn step_packs(&mut self) {
        let level = &mut self.level;
        for s in level.switches.iter_mut().filter(|s| s.on_until == 0 && s.kind == crate::level::SwitchKind::Foes) {
            let mut pack = level.enemies.iter().filter(|e| e.pack == Some(s.group)).peekable();
            if pack.peek().is_some() && pack.all(|e| !e.alive) {
                s.on_until = u32::MAX;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Level;

    fn foe(kind: EnemyKind) -> Enemy {
        let mut l = Level::greybox();
        l.add_enemy(kind, Vec3::Y * 0.6, Vec3::Z);
        l.enemies.pop().expect("방금 넣었다")
    }

    /// 겨눈 뒤에 옆으로 두 걸음 비킨 사람은 덮쳐도 닿지 않고, 그다음에는 지쳐 있다.
    #[test]
    fn a_rush_is_seen_coming_and_leaves_an_opening() {
        for kind in [EnemyKind::Rusher, EnemyKind::Elder] {
            let mut e = foe(kind);
            let mut p = Vec3::new(6.0, 0.6, 0.0);
            let (mut warned, mut tired) = (0, 0);
            for _ in 0..400 {
                e.fight(Some(p));
                let locked = e.threat().is_some_and(|t| matches!(t, Threat::Rush { near, .. } if near > 0.67));
                warned += u32::from(e.threat().is_some());
                tired += u32::from(e.tired());
                if locked {
                    // 걷는 빠르기로 비킨다.
                    p.z += 9.0 * DT;
                }
                if !e.tired() && e.beat > 0 {
                    assert!(e.pos.distance(p) > crate::RADIUS + crate::ENEMY_RADIUS * kind.bulk(), "{kind:?} {}", e.beat);
                }
                if e.round > 0 {
                    break;
                }
            }
            assert!(warned >= 40 && tired >= 60, "{kind:?} {warned} {tired}");
        }
    }

    #[test]
    fn an_elder_slams_every_third_time_and_never_falls_at_once() {
        let mut e = foe(EnemyKind::Elder);
        let rings: Vec<u32> = (0..2000).filter_map(|_| e.fight(Some(Vec3::new(5.0, 0.6, 0.0))).map(|h| { assert_eq!(h.kind, HazardKind::Ring); e.round })).collect();
        assert!(rings.len() > 1 && rings.iter().all(|r| r % 3 == 2), "{rings:?}");
        let mut e = foe(EnemyKind::Elder);
        assert!(e.takes(crate::rpg::SMASH, 100) <= BUMP && e.takes(crate::rpg::SMASH, 101) == 0.0 && e.takes(crate::rpg::SMASH, 100 + NUMB) > 0.0);
    }

    #[test]
    fn nobody_chases_far_from_home() {
        for kind in [EnemyKind::Rusher, EnemyKind::Thrower, EnemyKind::Elder] {
            let mut e = foe(kind);
            for t in 0..1200 {
                e.fight(Some(Vec3::new(30.0 * (t as f32 * 0.01).cos(), 0.6, 30.0 * (t as f32 * 0.013).sin())));
                assert!(e.pos.distance(e.home) < LEASH + 0.1 && e.pos.y == e.home.y);
            }
        }
    }
}
