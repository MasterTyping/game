//! 그렝이와의 싸움. 자리와 몸놀림은 아직 옛 도둑의 것이고, 단계표와 곱자가 세우는 턱만 이 층의 것이다.
// shortcut: 몸이 옛 도둑처럼 자리 사이를 곧장 난다, G 갈래가 `attack`을 걷는 것으로 바꾼다. 다른 파일은 고치지 않아도 된다: `boss.rs`는 여기만 부른다

use glam::{Quat, Vec3};

use crate::boss::{Arena, Beat, Boss, Touch};
use crate::castle::Floor;
use super::tale;
use crate::heart;
use crate::heart::act::{BOLT as LINE, FLOOD, GEARS as ROLL, HAIL, MEDLEY, PAIR, RUSH, SOB as NAILS, SPIRAL, STOMP as TAMP, SWEEP as CHIP, THROW};
use crate::level::{Level, Look};
use crate::rpg::Element;
use crate::{RADIUS, World};

/// 곱자를 세운다. 앞에 ㄱ자 먹줄이 그어지고 그 자리에서 낮은 돌 턱이 올라와 길을 막는다. 다치지는 않는다.
pub const SILL: u32 = 19;
/// 먹줄이 보이는 틱, 턱이 다 오르는 틱, 서 있는 틱.
pub const LINED: u32 = 40;
pub const RISE: u32 = 12;
pub const STAND: u32 = 300;
/// 턱의 높이와 두께의 반, 팔 하나의 길이, 겨눈 사람에게서 떨어진 거리. 한 번 뛰면 넘는다.
pub const TALL: f32 = 1.0;
const THIN: f32 = 0.3;
pub const ARM: f32 = 7.0;
const BEFORE: f32 = 3.0;
/// 한꺼번에 서 있는 턱.
const MOST: usize = 3;
/// 달려오다 턱에 박혀 비틀거리는 틱.
const CRASH: u32 = 100;
/// 땅에 묻혀 있는 자리.
const SUNK: f32 = -60.0;

/// 단계마다 도는 동작. 셈은 `target/work/f4/layout.py`에 있다.
#[rustfmt::skip]
pub(crate) const PHASES: [&[Beat]; 10] = [
    &[&[(CHIP, 2), (THROW, 2)], &[(TAMP, 2), (THROW, 1)], &[(CHIP, 3), (TAMP, 1)], &[(TAMP, 3), (CHIP, 1)], &[(CHIP, 3), (THROW, 3)]],
    &[&[(RUSH, 2)], &[(TAMP, 2), (CHIP, 2)], &[(RUSH, 3)], &[(TAMP, 3), (CHIP, 1)], &[(CHIP, 3), (THROW, 2)], &[(TAMP, 2), (THROW, 1)]],
    &[&[(SILL, 2), (THROW, 2)], &[(RUSH, 3), (SILL, 1)], &[(TAMP, 3), (THROW, 1)], &[(LINE, 2), (THROW, 1)], &[(TAMP, 3), (SILL, 1)], &[(CHIP, 2)]],
    &[&[(SPIRAL, 2), (THROW, 1)], &[(LINE, 2), (TAMP, 2)], &[(RUSH, 3), (SILL, 1)], &[(SPIRAL, 3), (CHIP, 2)], &[(TAMP, 2), (THROW, 1)]],
    &[&[(TAMP, 2), (SPIRAL, 2)], &[(RUSH, 2), (LINE, 2)], &[(SPIRAL, 3), (LINE, 1)], &[(RUSH, 3), (SILL, 3)]],
    &[&[(HAIL, 2), (THROW, 2)], &[(RUSH, 3), (LINE, 1), (SILL, 1)], &[(SPIRAL, 3), (LINE, 2)], &[(HAIL, 3), (TAMP, 2)]],
    &[&[(NAILS, 2), (THROW, 1)], &[(TAMP, 3), (NAILS, 1)], &[(HAIL, 3), (THROW, 2)], &[(NAILS, 3), (HAIL, 1)], &[(RUSH, 2), (HAIL, 3)]],
    &[&[(FLOOD, 2), (THROW, 2)], &[(RUSH, 3), (FLOOD, 1)], &[(NAILS, 3), (LINE, 2)], &[(FLOOD, 3), (HAIL, 2)]],
    &[&[(PAIR, 2), (HAIL, 1)], &[(MEDLEY, 3), (ROLL, 2)], &[(TAMP, 3), (LINE, 2)], &[(FLOOD, 3), (SILL, 2)], &[(NAILS, 2), (SPIRAL, 1)]],
    &[&[(PAIR, 3), (ROLL, 1)], &[(HAIL, 3), (LINE, 2)], &[(RUSH, 3), (FLOOD, 1), (SILL, 1)], &[(NAILS, 3), (FLOOD, 1)]],
];

/// 동작 하나가 사람에게 읽고 하게 만드는 일의 무게. 턱은 다치지 않아 가장 가볍다.
#[cfg(test)]
pub(crate) fn weight(act: u32) -> f32 {
    if act == SILL { 1.5 } else { heart::weight(act) }
}

/// ㄱ자 턱 하나. `at`은 모서리이고, `turn`한 x와 z 쪽으로 팔이 뻗는다.
#[derive(Clone, Copy, Debug)]
pub struct Sill {
    pub at: Vec3,
    pub turn: Quat,
    /// 먹줄이 그어진 뒤의 틱.
    pub ticks: u32,
}

impl Sill {
    /// 바닥에서 올라온 정도. 0이면 먹줄뿐이다.
    pub fn risen(&self) -> f32 {
        let t = self.ticks;
        ((t.saturating_sub(LINED) as f32 / RISE as f32).min(1.0)).min((LINED + STAND + RISE).saturating_sub(t) as f32 / RISE as f32)
    }

    /// 두 팔의 가운데와 반쪽 크기. 크기는 돌리기 전의 것이다.
    pub fn arms(&self) -> [(Vec3, Vec3); 2] {
        let half = ARM / 2.0;
        [(Vec3::X * half, Vec3::new(half + THIN, TALL / 2.0, THIN)), (Vec3::Z * half, Vec3::new(THIN, TALL / 2.0, half + THIN))].map(|(off, size)| (self.at + self.turn * off, size))
    }

    /// `p`가 팔에서 떨어진 거리(m). 높이는 보지 않는다.
    fn gap(&self, p: Vec3) -> f32 {
        let far = |(mid, half): (Vec3, Vec3)| (((self.turn.inverse() * (p - mid)).abs() - half).max(Vec3::ZERO)).with_y(0.0).length();
        self.arms().map(far).into_iter().fold(f32::MAX, f32::min)
    }
}

/// `Floor::fort`의 제 칸.
#[derive(Clone, Default, Debug)]
pub struct Works {
    pub sills: [Option<Sill>; MOST],
    blocks: Vec<usize>,
}

pub(crate) fn level(l: &mut Level) {
    let size = Vec3::splat(0.5);
    let blocks = (0..MOST * 2).map(|_| l.wall(Vec3::Y * SUNK - size, Vec3::Y * SUNK + size, Look::Stage)).collect();
    l.floor_mut().fort.duel.blocks = blocks;
}

/// 턱을 세우고 가라앉힌다. 사람 밑에서는 솟지 않고 비킬 때까지 기다린다.
pub(crate) fn step(w: &mut World) {
    let feet: Vec<Vec3> = w.players.iter().flatten().filter(|p| p.active()).map(|p| p.pos).collect();
    let floor = w.level.floor_mut();
    let Some(b) = &floor.boss else { return };
    let phase = b.phase;
    let mut sills = floor.fort.duel.sills;
    for s in &mut sills {
        let blocked = s.is_some_and(|s| s.ticks == LINED && feet.iter().any(|&p| s.gap(p) < RADIUS + 0.3));
        *s = s.map(|s| Sill { ticks: s.ticks + u32::from(!blocked), ..s }).filter(|s| s.ticks < LINED + STAND + RISE && b.hp > 0.0);
    }
    // 겹친 동작으로도 세운다. 세기만큼 40틱 사이를 두고 하나씩이다.
    let acts = [(b.act, b.level, b.ticks)].into_iter().chain(b.over.iter().map(|o| (o.act, o.level, o.ticks)));
    let due = acts.filter(|a| a.0 == SILL && a.2 % LINED == 1 && a.2 / LINED < a.1).map(|a| a.2 / LINED).next();
    if let Some(n) = due.filter(|_| b.dazed == 0 && b.hp > 0.0) && !feet.is_empty() {
        let prey = feet[n as usize % feet.len()];
        let to = (b.pos - prey).with_y(0.0).normalize_or(Vec3::X);
        let at = floor.stage.land(prey + to * BEFORE, 1.0);
        // 두 팔이 겨눈 사람을 비켜 그렝이 쪽으로 벌어져, 사람은 늘 트인 쪽에 있다.
        let turn = Quat::from_rotation_arc(Vec3::new(1.0, 0.0, 1.0).normalize(), to);
        if let Some(free) = sills.iter_mut().find(|s| s.is_none()) {
            *free = Some(Sill { at, turn, ticks: 0 });
        }
    }
    // 달려오다 제 턱에 박히면 비틀거리고 그 턱은 내려앉는다.
    let (at, reach, rushing) = (b.pos, b.radius, b.act == RUSH && heart::rams(b));
    let hit = sills.iter_mut().flatten().find(|s| rushing && s.risen() == 1.0 && s.gap(at) < reach);
    let crashed = hit.map(|s| s.ticks = LINED + STAND).is_some();
    if let Some(b) = floor.boss.as_mut().filter(|_| crashed) {
        b.daze(CRASH);
    }
    floor.fort.duel.sills = sills;
    let blocks = floor.fort.duel.blocks.clone();
    for (n, pair) in blocks.chunks(2).enumerate() {
        for (k, &block) in pair.iter().enumerate() {
            let block = &mut w.level.blocks[block];
            match sills[n].filter(|s| s.risen() > 0.0) {
                Some(s) => {
                    let (mid, half) = s.arms()[k];
                    (block.center, block.half, block.rot) = (mid + Vec3::Y * (TALL * s.risen() - half.y), half, s.turn);
                }
                None => block.center = Vec3::Y * SUNK,
            }
        }
    }
    if let Some((_, lines)) = tale::TURNS.iter().find(|t| t.0 == phase) {
        tale::call(w, lines);
    }
}

/// `at`에서 `way`로 가는 자동 입력의 바로 앞에 턱이 서 있거나 솟는 중이라 뛰어야 하는지.
pub(crate) fn barred(floor: &Floor, at: Vec3, way: Vec3) -> bool {
    let ahead = at + way.with_y(0.0).normalize_or_zero() * 1.3;
    way.length() > 0.1 && floor.fort.duel.sills.iter().flatten().any(|s| s.risen() > 0.0 && s.gap(ahead) < 0.8)
}

pub(crate) fn weakness(b: &Boss) -> Element {
    heart::weakness(b)
}

pub(crate) fn rams(b: &Boss) -> bool {
    heart::rams(b)
}

pub(crate) fn slump(b: &mut Boss) {
    heart::slump(b);
}

pub(crate) fn attack(b: &mut Boss, a: &mut Arena) {
    heart::attack(b, a);
}

pub(crate) fn touch(b: &mut Boss, a: &mut Arena, n: usize, how: Touch, who: usize) -> bool {
    heart::touch(b, a, n, how, who)
}

pub(crate) fn aid(w: &World, i: usize, b: &Boss) -> Option<(Vec3, bool)> {
    heart::aid(w, i, b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Input;
    use crate::keep::{AXIS, FOOT};
    use crate::keep::tests::{ALL, wake};

    #[test]
    fn follows_the_curve() {
        crate::boss::tests::follows_the_curve(&PHASES, weight, 30);
    }

    /// 턱은 사람 밑에서 솟지 않고 다치게 하지 않으며, 봇은 앞을 막은 턱을 뛰어넘는다. 때가 되면 가라앉는다.
    #[test]
    fn sills_hurt_nobody_and_trap_nobody() {
        for players in ALL {
            let mut w = wake(players, 11, 0.0);
            let shore = AXIS[FOOT] + crate::heart::isles::SHORE[0];
            let i = players[0];
            // 발밑에 그어진 턱은 비킬 때까지 솟지 않는다.
            w.level.floor_mut().fort.duel.sills[0] = Some(Sill { at: shore, turn: Quat::IDENTITY, ticks: 0 });
            for &i in players {
                w.players[i].as_mut().unwrap().seat(shore + Vec3::new(1.0 + i as f32, RADIUS, 0.0), Vec3::X);
            }
            let hp = w.heroes[i].hp;
            (0..120).for_each(|_| step(&mut w));
            assert_eq!(w.level.floor_mut().fort.duel.sills[0].unwrap().ticks, LINED);
            for &i in players {
                w.players[i].as_mut().unwrap().seat(shore + Vec3::new(3.0 - i as f32, RADIUS, 3.0), Vec3::NEG_Z);
            }
            (0..60).for_each(|_| step(&mut w));
            assert_eq!(w.level.floor_mut().fort.duel.sills[0].unwrap().risen(), 1.0);
            // 턱을 마주 보고 달리다가 `barred`가 이르는 때에만 뛴다.
            w.cut_cameras();
            for _ in 0..90 {
                let input = |w: &World, i: usize| w.players[i].as_ref().map_or(Input::IDLE, |p| {
                    let floor = w.level.floor.as_ref().unwrap();
                    let jump = barred(floor, p.pos, Vec3::NEG_Z) && !p.held.jump || p.ground.is_none() && p.vel.y > 0.0;
                    Input { stick: crate::castle::walk(w, i, p.pos - Vec3::Z * 4.0 * f32::from(p.pos.z > shore.z - 2.0)), jump, ..Input::IDLE }
                });
                let now = [input(&w, 0), input(&w, 1)];
                w.step(now);
            }
            for p in w.players.iter().flatten() {
                assert!(p.pos.z < shore.z - 0.5 && p.active(), "{players:?} {}", p.pos - shore);
            }
            assert!(hp - w.heroes[i].hp < 1.0);
            (0..LINED + STAND + RISE).for_each(|_| step(&mut w));
            assert!(w.level.floor_mut().fort.duel.sills.iter().all(Option::is_none));
            assert!(w.level.floor_mut().fort.duel.blocks.clone().iter().all(|&b| w.level.blocks[b].center.y == SUNK));
        }
    }

    /// 혼자든 둘이든 봇이 이기고 두레박까지 가 층을 끝낸다. 걷는 싸움은 G가 짓지만 문은 열려 있다.
    #[test]
    fn beaten_by_anyone() {
        for players in ALL {
            let mut w = wake(players, 11, 0.0);
            let mut sills = 0;
            while w.finished.is_none() {
                w.step([w.bot(0), w.bot(1)]);
                sills = sills.max(w.level.floor_mut().fort.duel.sills.iter().flatten().count());
                assert!(w.time() < 60 * 480, "{players:?} {:?}", w.level.floor_mut().boss.as_ref().map(|b| (b.hp, b.phase, b.act)));
            }
            println!("{players:?} {}초, 떨어짐 {}, 턱 {sills}", w.time() / 60, w.falls);
            assert!(sills > 1 && w.party.cleared.contains(&crate::castle::Place::Keep));
        }
    }
}
