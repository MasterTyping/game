//! 함께 움직이는 상자들. 한 축을 돌거나 한쪽으로 미끄러지고, 자리는 0에서 1까지의 값 하나가 정한다.
//!
//! 무엇이 값을 움직이는지는 층마다 정한다. 여기서는 상자를 옮기고, 위에 선 사람과 공과 상자를 싣고 가고, 누가 낄 자리면 멈춘다.

use glam::{Quat, Vec3};

use crate::ball::BALL_RADIUS;
use crate::level::{Level, Look};
use crate::{CRATE_RADIUS, RADIUS, World};

/// 이만큼 파묻힌 채 빠져나갈 곳이 없으면 낀 것이다.
const CRUSH: f32 = 0.06;

#[derive(Clone, Copy, Debug)]
pub enum Motion {
    /// 값이 1이 될 때까지 `at`을 지나는 `axis`를 `angle`(라디안)만큼 돈다.
    Turn { at: Vec3, axis: Vec3, angle: f32 },
    Slide(Vec3),
    /// `Turn`과 같은 길을 돌지만 상자는 기울지 않는다. 축에 매단 발판이다.
    Orbit { at: Vec3, axis: Vec3, angle: f32 },
}

#[derive(Clone, Debug)]
pub struct Set {
    pub motion: Motion,
    /// 상자와 값이 0일 때의 자리.
    pub blocks: Vec<(usize, Vec3, Quat)>,
    /// 지금 값과 지난 틱의 값. `World::turn`으로만 바꾼다.
    pub value: f32,
    pub was: f32,
    /// 사람이 선 채로는 내려앉지 않는다.
    pub steady: bool,
    /// 누가 돌아올 자리를 상자가 덮으면 대신 내려설 자리. 어느 벌도 지나지 않는 단단한 바닥이다.
    refuge: Vec3,
}

impl Set {
    /// 값이 `value`일 때, 값이 0일 때 `at`에 `rot`으로 놓인 것의 자리.
    pub fn at(&self, value: f32, (at, rot): (Vec3, Quat)) -> (Vec3, Quat) {
        match self.motion {
            Motion::Turn { at: pivot, axis, angle } => {
                let turn = Quat::from_axis_angle(axis, angle * value);
                (pivot + turn * (at - pivot), turn * rot)
            }
            Motion::Slide(way) => (at + way * value, rot),
            Motion::Orbit { at: pivot, axis, angle } => (pivot + Quat::from_axis_angle(axis, angle * value) * (at - pivot), rot),
        }
    }

    /// 틱 사이 `t`의 그림에 쓰는 자리. 값이 0일 때의 자리로 적은 것을 옮긴다. 위에 실린 것의 `prev_pos`와 `pos` 사이도 이와 함께 움직인다.
    pub fn place(&self, t: f32, spot: (Vec3, Quat)) -> (Vec3, Quat) {
        self.at(self.was + (self.value - self.was) * t, spot)
    }
}

impl Level {
    /// `blocks`를 한 벌로 묶고 번호를 돌려준다. 그림은 층이 `Set::place`로 직접 그린다.
    pub fn turning(&mut self, blocks: &[usize], motion: Motion, refuge: Vec3) -> usize {
        let spot = |&n: &usize| {
            let b = &self.blocks[n];
            assert!(matches!(b.look, Look::Stage | Look::Unseen | Look::Tray), "움직이는 상자는 층이 직접 그리는 모습이어야 한다: {:?}", b.look);
            (n, b.center, b.rot)
        };
        let blocks = blocks.iter().map(spot).collect();
        let motion = match motion {
            Motion::Turn { at, axis, angle } => Motion::Turn { at, axis: axis.normalize(), angle },
            Motion::Orbit { at, axis, angle } => Motion::Orbit { at, axis: axis.normalize(), angle },
            slide => slide,
        };
        let sets = &mut self.floor_mut().sets;
        sets.push(Set { motion, blocks, value: 0.0, was: 0.0, steady: false, refuge });
        sets.len() - 1
    }

    /// 놀이가 시작되기 전에 `n`번 벌을 값이 `value`인 자리에 놓는다.
    pub(crate) fn settle(&mut self, n: usize, value: f32) {
        let set = &mut self.floor_mut().sets[n];
        (set.value, set.was) = (value, value);
        let set = set.clone();
        for &(b, at, rot) in &set.blocks {
            (self.blocks[b].center, self.blocks[b].rot) = set.at(value, (at, rot));
        }
    }

    /// `p`에 선 사람이 움직이는 상자 위에 있는지. 여기는 돌아올 자리도, 스킬로 무엇을 세울 자리도 아니다.
    pub(crate) fn afloat(&self, p: Vec3) -> bool {
        self.floor.iter().flat_map(|f| &f.sets).flat_map(|s| &s.blocks).any(|b| self.blocks[b.0].holds(p))
    }

    /// 움직이는 상자가 `low`와 `high` 사이를 지나는지.
    pub(crate) fn sweeps(&self, low: Vec3, high: Vec3) -> bool {
        self.floor.iter().flat_map(|f| &f.sets).any(|set| {
            // shortcut: 값을 서른두 번 나눠 본다, 한 벌이 60m 넘게 움직이면 더 잘게 나눈다
            (0..=32).any(|n| set.blocks.iter().any(|&(b, at, rot)| {
                let (at, rot) = set.at(n as f32 / 32.0, (at, rot));
                let half = self.blocks[b].half;
                let wide = (rot * Vec3::X * half.x).abs() + (rot * Vec3::Y * half.y).abs() + (rot * Vec3::Z * half.z).abs();
                (at - wide).cmplt(high).all() && (at + wide).cmpgt(low).all()
            }))
        })
    }

    /// `p`에 선 사람이 상자 사이에 끼어 어디로도 밀려나지 못하는지.
    fn crushes(&self, p: Vec3) -> bool {
        let near: Vec<_> = self.blocks.iter().filter(|b| b.push_out(p, RADIUS + 1.0).is_some()).collect();
        let mut at = p;
        for _ in 0..6 {
            near.iter().for_each(|b| at += b.push_out(at, RADIUS).map_or(Vec3::ZERO, |(n, depth)| n * depth));
        }
        near.iter().any(|b| b.push_out(at, RADIUS - CRUSH).is_some())
    }
}

impl World {
    /// 틱의 처음에 지난 값을 적어 두고, 지난 틱에 싣고 간 만큼을 지운다.
    pub(crate) fn settle_sets(&mut self) {
        self.level.floor.iter_mut().flat_map(|f| &mut f.sets).for_each(|s| s.was = s.value);
        self.players.iter_mut().flatten().for_each(|p| p.borne = Vec3::ZERO);
        self.level.crates.iter_mut().for_each(|c| c.borne = Vec3::ZERO);
        self.level.enemies.iter_mut().for_each(|e| e.borne = Vec3::ZERO);
    }

    fn bear(&mut self, sign: f32) {
        self.players.iter_mut().flatten().for_each(|p| p.borne += p.pos * sign);
        self.level.crates.iter_mut().for_each(|c| c.borne += c.pos * sign);
        self.level.enemies.iter_mut().for_each(|e| e.borne += e.pos * sign);
    }

    /// `n`번 벌에 사람이 서 있는지. 내린 다음에 되돌릴 장치가 쓴다.
    pub fn riding(&self, n: usize) -> bool {
        let Some(set) = self.level.floor.as_ref().and_then(|f| f.sets.get(n)) else { return false };
        self.players.iter().flatten().any(|p| p.active() && p.ground.is_some() && set.blocks.iter().any(|b| self.level.blocks[b.0].holds(p.pos)))
    }

    /// `n`번 벌을 `goal`까지 `ticks`에 걸쳐 고르게 옮기는 한 틱. 다 왔으면 `true`.
    pub fn turn_to(&mut self, n: usize, goal: f32, ticks: u32) -> bool {
        let value = self.level.floor_mut().sets[n].value;
        self.turn(n, value + (goal - value).clamp(-1.0 / ticks as f32, 1.0 / ticks as f32)) && self.level.floor_mut().sets[n].value == goal
    }

    /// `n`번 벌의 값을 이번 틱에 `value`로 바꾼다. 누가 낄 자리면 그대로 두고 `false`다. 한 틱에 0.3m 안으로 움직인다.
    pub fn turn(&mut self, n: usize, value: f32) -> bool {
        let set = self.level.floor_mut().sets[n].clone();
        let value = value.clamp(0.0, 1.0);
        if value == set.value {
            return true;
        }
        // 지금 자리에 있는 것이 새 값에서 갈 자리.
        let hung = set.blocks.first().map_or(Vec3::ZERO, |b| set.at(value, (b.1, b.2)).0 - set.at(set.value, (b.1, b.2)).0);
        let carried = |p: Vec3| match set.motion {
            // 기울지 않으므로 상자가 간 만큼만 간다. 그래서 한 벌에 상자는 하나다.
            Motion::Orbit { .. } => p + hung,
            Motion::Turn { at, axis, angle } => at + Quat::from_axis_angle(axis, angle * (value - set.value)) * (p - at),
            Motion::Slide(way) => p + way * (value - set.value),
        };
        let blocks = &self.level.blocks;
        let holds = |p: Vec3| set.blocks.iter().any(|b| blocks[b.0].holds(p));
        let loads = |p: Vec3, radius: f32| set.blocks.iter().filter_map(|b| blocks[b.0].ray_down(p)).any(|(dist, _)| (dist - radius).abs() < 0.15);
        let riders: Vec<_> = (0..2).filter_map(|i| Some((i, self.players[i].as_ref().filter(|p| p.active())?))).map(|(i, p)| (i, p.pos, p.ground.is_some() && holds(p.pos))).collect();
        if set.steady && riders.iter().any(|&(_, at, rides)| rides && carried(at).y < at.y - 1e-4) {
            return false;
        }
        let crates: Vec<_> = self.level.crates.iter().enumerate().filter(|(_, c)| !c.held && loads(c.pos, CRATE_RADIUS)).map(|(n, c)| (n, carried(c.pos))).collect();
        // 공도 제 상자가 있어 `carry`로 옮긴다.
        let balls: Vec<_> = self.level.enemies.iter().filter(|e| loads(e.pos, BALL_RADIUS)).filter_map(|e| Some((e.ball.as_ref()?.block, carried(e.pos)))).collect();
        let lay = |level: &mut Level, value: f32| {
            for &(b, at, rot) in &set.blocks {
                (level.blocks[b].center, level.blocks[b].rot) = set.at(value, (at, rot));
            }
        };
        let crushed = |level: &Level, at: Vec3| level.crushes(at);
        // 이미 끼어 있던 사람 때문에 영영 멈추지는 않는다.
        let stuck: Vec<bool> = riders.iter().map(|r| crushed(&self.level, r.1)).collect();
        lay(&mut self.level, value);
        if riders.iter().zip(stuck).any(|(&(_, at, rides), stuck)| !stuck && crushed(&self.level, if rides { carried(at) } else { at })) {
            lay(&mut self.level, set.value);
            return false;
        }
        // 옮긴 앞뒤의 자리를 빼고 더해, 공 위에 선 사람까지 실려 간 만큼을 적는다.
        self.bear(-1.0);
        for (i, at, _) in riders.into_iter().filter(|r| r.2) {
            self.players[i].iter_mut().for_each(|p| p.pos = carried(at));
        }
        crates.into_iter().for_each(|(n, at)| self.level.crates[n].pos = at);
        balls.into_iter().for_each(|(block, at)| self.carry(block, at));
        self.bear(1.0);
        // 멈춘 뒤에 쓰러지는 사람과 곁으로 들어오는 동료도 이 자리에 선다. 그래서 방울에 들기 전부터 옮겨 둔다.
        for p in self.players.iter_mut().flatten() {
            if set.blocks.iter().any(|b| self.level.blocks[b.0].push_out(p.safe, RADIUS - CRUSH).is_some()) {
                p.safe = set.refuge + Vec3::Y * RADIUS;
            }
        }
        self.level.floor_mut().sets[n].value = value;
        true
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::{FRAC_PI_2, TAU};

    use super::*;
    use crate::Input;
    use crate::castle::Place;
    use crate::level::EnemyKind;
    use crate::spell::Spell;

    const IDLE: Input = Input::IDLE;
    const DOOR: Vec3 = Vec3::new(-30.0, 0.0, 0.0);

    /// 넓은 바닥 위 `at`에 놓인 상자 하나가 움직이는 세계. 사람은 상자 위 `on`에 서 있다.
    fn world(at: Vec3, half: Vec3, motion: Motion, on: Vec3) -> World {
        let mut l = Level::rooms(Place::Roof, &[[-40.0, 80.0]], 78.0);
        l.chamber([-40.0, 80.0], [-30.0, 30.0], [40.0, 40.0, 40.0, 0.8]);
        let block = l.wall(at - half, at + half, Look::Stage);
        l.casting(0);
        l.turning(&[block], motion, DOOR);
        let mut w = World::new(l);
        w.join(0);
        seat(&mut w, at + on.with_y(half.y));
        w
    }

    fn seat(w: &mut World, at: Vec3) {
        w.players[0].as_mut().unwrap().seat(at + Vec3::Y * RADIUS, Vec3::X);
        (0..5).for_each(|_| w.step([IDLE; 2]));
    }

    /// 틱마다 `goal`로 밀며 `ticks`만큼 흐른다.
    fn run(w: &mut World, goal: f32, over: u32, ticks: u32) {
        for _ in 0..ticks {
            w.settle_sets();
            w.turn_to(0, goal, over);
            w.step([IDLE; 2]);
        }
    }

    fn at(w: &World) -> Vec3 {
        w.players[0].as_ref().unwrap().pos
    }

    fn value(w: &World) -> f32 {
        w.level.floor.as_ref().unwrap().sets[0].value
    }

    /// 어디에 서 있든 도는 판이 싣고 돌고, 미끄러지는 판이 싣고 간다.
    #[test]
    fn a_set_carries_whoever_stands_on_it() {
        let (mid, half) = (Vec3::new(10.0, 2.0, 0.0), Vec3::new(6.0, 0.5, 6.0));
        for (x, z) in (0..5).flat_map(|x| (0..5).map(move |z| (x as f32 * 2.5 - 5.0, z as f32 * 2.5 - 5.0))) {
            let on = Vec3::new(x, 0.0, z);
            for turned in [0.25, 0.5, 1.0] {
                let motion = Motion::Turn { at: mid, axis: Vec3::Y * 3.0, angle: TAU };
                let mut w = world(mid, half, motion, on);
                run(&mut w, turned, 400, 400);
                let want = mid + Quat::from_rotation_y(TAU * turned) * on;
                assert!((at(&w) - want).with_y(0.0).length() < 0.2 && w.players[0].as_ref().unwrap().ground.is_some(), "{on} {turned} {} {want}", at(&w));
            }
            let way = Vec3::new(8.0, 5.0, -3.0);
            let mut w = world(mid, half, Motion::Slide(way), on);
            run(&mut w, 1.0, 200, 205);
            assert!((at(&w) - (mid + on + way + Vec3::Y)).length() < 0.2, "{on} {}", at(&w));
        }
    }

    /// 바닥이 벽이 되도록 굴러도 사람은 다치지 않고 밑의 바닥에 내려선다.
    #[test]
    fn a_rolling_set_lets_people_slide_off_unhurt() {
        let (mid, half) = (Vec3::new(10.0, 5.0, 0.0), Vec3::new(6.0, 0.5, 5.0));
        for z in [-4.0, -1.0, 2.0, 4.0] {
            let mut w = world(mid, half, Motion::Turn { at: mid, axis: Vec3::X, angle: FRAC_PI_2 }, Vec3::Z * z);
            run(&mut w, 1.0, 160, 300);
            assert!(at(&w).y > 0.4 && at(&w).y < 1.0 && w.falls == 0 && value(&w) == 1.0, "{z} {} {}", at(&w), value(&w));
        }
    }

    /// 밑이나 옆에 사람이 끼면 멈추고, 비키면 이어 간다.
    #[test]
    fn a_set_never_crushes_anyone() {
        let mut w = world(Vec3::new(10.0, 6.0, 0.0), Vec3::new(4.0, 0.5, 4.0), Motion::Slide(Vec3::NEG_Y * 5.4), Vec3::ZERO);
        for on in [Vec3::ZERO, Vec3::X * 3.8] {
            seat(&mut w, Vec3::new(10.0, 0.0, 0.0) + on);
            run(&mut w, 1.0, 120, 240);
            assert!(value(&w) < 0.95 && at(&w).y > RADIUS - 0.1, "{} {}", value(&w), at(&w));
            seat(&mut w, Vec3::new(30.0, 0.0, 0.0));
            run(&mut w, 1.0, 120, 240);
            assert_eq!(value(&w), 1.0);
            run(&mut w, 0.0, 120, 240);
            assert_eq!(value(&w), 0.0);
        }
        // 벽으로 밀어붙인다.
        let mut w = world(Vec3::new(10.0, 1.5, 0.0), Vec3::new(1.0, 1.5, 4.0), Motion::Slide(Vec3::X * 8.0), Vec3::ZERO);
        w.level.wall(Vec3::new(19.5, 0.0, -9.0), Vec3::new(21.0, 9.0, 9.0), Look::Prop);
        seat(&mut w, Vec3::new(18.0, 0.0, 0.0));
        run(&mut w, 1.0, 160, 400);
        assert!(value(&w) < 0.98 && at(&w).x < 19.1 && at(&w).x > 17.0, "{} {}", value(&w), at(&w));
    }

    /// 싣고 오르다 천장에 닿으면 멈추고, `steady`면 사람이 선 채로는 내려앉지 않는다.
    #[test]
    fn a_set_minds_its_riders() {
        let deck = Vec3::new(3.0, 0.5, 3.0);
        let mut w = world(Vec3::new(10.0, 1.0, 0.0), deck, Motion::Slide(Vec3::Y * 8.0), Vec3::ZERO);
        w.level.wall(Vec3::new(0.0, 5.0, -9.0), Vec3::new(20.0, 6.0, 9.0), Look::Prop);
        run(&mut w, 1.0, 200, 400);
        assert!(value(&w) < 0.4 && at(&w).y < 4.6, "{} {}", value(&w), at(&w));
        let mut w = world(Vec3::new(10.0, 5.0, 0.0), deck, Motion::Slide(Vec3::NEG_Y * 4.0), Vec3::ZERO);
        w.level.floor_mut().sets[0].steady = true;
        run(&mut w, 1.0, 60, 100);
        assert!(value(&w) == 0.0 && w.riding(0));
        seat(&mut w, Vec3::new(30.0, 0.0, 0.0));
        run(&mut w, 1.0, 60, 100);
        assert!(value(&w) == 1.0 && !w.riding(0));
    }

    /// 방울에 든 사람의 돌아갈 자리를 덮으면 문 앞에서 다시 선다. 움직이는 상자 위는 돌아올 자리가 되지 않는다.
    #[test]
    fn a_bubble_never_lands_inside_a_set() {
        let (from, half) = (Vec3::new(10.0, 2.0, 0.0), Vec3::new(3.0, 2.0, 3.0));
        let mut w = world(from, half, Motion::Slide(Vec3::X * 12.0), Vec3::ZERO);
        assert!(!w.level.firm(from + Vec3::Y * 2.0) && w.level.firm(Vec3::new(40.0, 0.0, 0.0)));
        seat(&mut w, Vec3::new(22.0, 0.0, 0.0));
        w.players[0].as_mut().unwrap().enter_bubble();
        run(&mut w, 1.0, 60, 400);
        assert!(value(&w) == 1.0 && (at(&w) - DOOR).length() < 1.5 && w.players[0].as_ref().unwrap().active(), "{}", at(&w));
    }

    /// 벌이 멈춘 뒤에 쓰러져도, 곁으로 동료가 들어와도 벌 속에 서지 않는다.
    #[test]
    fn nobody_returns_inside_a_set_that_has_stopped() {
        let (from, half) = (Vec3::new(10.0, 0.5, 0.0), Vec3::new(3.0, 0.5, 3.0));
        for joins in [false, true] {
            let mut w = world(from, half, Motion::Slide(Vec3::X * 12.0), Vec3::ZERO);
            // 바닥에 섰다가 판에 올라타, 섰던 자리를 판이 덮을 때까지 간다.
            seat(&mut w, Vec3::new(22.0, 0.0, 0.0));
            w.players[0].as_mut().unwrap().pos = from + Vec3::Y;
            run(&mut w, 1.0, 60, 100);
            assert!(value(&w) == 1.0 && w.riding(0));
            if joins {
                w.join(1);
            } else {
                w.heroes[0].hp = 0.0;
            }
            run(&mut w, 1.0, 60, 400);
            let p = w.players[usize::from(joins)].as_ref().unwrap();
            assert!(p.active() && (p.pos - DOOR).length() < 2.5, "{joins} {}", p.pos);
        }
    }

    /// 틱 사이의 그림에서도 사람과 상자와 공과 공을 탄 사람이 벌 위의 제자리에 있다.
    #[test]
    fn riders_are_drawn_where_the_set_is_drawn() {
        let (mid, half) = (Vec3::new(10.0, 2.0, 0.0), Vec3::new(8.0, 0.5, 8.0));
        let top = mid + Vec3::Y * 0.5;
        for motion in [Motion::Slide(Vec3::new(12.0, 0.0, -4.0)), Motion::Slide(Vec3::Y * 12.0), Motion::Slide(Vec3::NEG_Y * 1.4), Motion::Turn { at: mid, axis: Vec3::Y, angle: FRAC_PI_2 }] {
            let mut w = world(mid, half, motion, Vec3::ZERO);
            w.level.crates.push(crate::level::Crate { group: 0, home: DOOR, pos: top + Vec3::new(5.0, CRATE_RADIUS, 0.0), prev_pos: top, vel: Vec3::ZERO, held: false, idle: 0, borne: Vec3::ZERO });
            w.level.add_enemy(EnemyKind::Spiky, top + Vec3::new(0.0, BALL_RADIUS, 5.0), Vec3::ZERO);
            w.lull(0);
            w.level.enemies[0].alive = false;
            (0..60).for_each(|_| w.step([IDLE; 2]));
            w.join(1);
            let ball = w.level.enemies[0].pos;
            w.players[1].as_mut().unwrap().seat(ball + Vec3::Y * (BALL_RADIUS + RADIUS), Vec3::X);
            (0..5).for_each(|_| w.step([IDLE; 2]));
            let spots = |w: &World, t: f32| {
                let (at, rot) = w.level.floor.as_ref().unwrap().sets[0].place(t, (mid, Quat::IDENTITY));
                let people = w.players.iter().flatten().map(|p| (p.prev_pos, p.pos));
                let things = [(w.level.crates[0].prev_pos, w.level.crates[0].pos), (w.level.enemies[0].prev_pos, w.level.enemies[0].pos)];
                people.chain(things).map(|(was, now)| rot.inverse() * (was.lerp(now, t) - at)).collect::<Vec<_>>()
            };
            for _ in 0..50 {
                // `step`은 벌을 먼저 움직이고 사람을 움직인다.
                w.settle_sets();
                assert!(w.turn_to(0, 1.0, 50) == (value(&w) == 1.0));
                (0..2).for_each(|i| w.step_player(i, IDLE));
                w.step_crates();
                w.step_balls();
                let ends = spots(&w, 1.0);
                assert!(ends.iter().all(|p| p.y > 0.8), "{ends:?}");
                for t in [0.0, 0.3, 0.7] {
                    let gap = spots(&w, t).iter().zip(&ends).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max);
                    assert!(gap < 0.03, "{motion:?} {t} {gap}");
                }
            }
        }
    }

    /// 대신 내려설 자리와 이정표를 벌이 덮으면 거기로 돌아오는 사람이 묻힌다. 층마다의 벌을 여기서 본다.
    #[test]
    fn no_set_passes_a_refuge_or_a_camp() {
        for (place, l) in crate::castle::FLOORS.map(|p| (p, Level::of(p))) {
            let floor = l.floor.as_ref().unwrap();
            for spot in floor.sets.iter().map(|s| s.refuge).chain(floor.camps.iter().map(|c| *c + Vec3::new(1.4, 0.0, 1.0))) {
                // 벌이 다 놓여야 생기는 바닥 위의 자리는 놓인 다음에만 쓰인다. 첨탑의 널이 그렇다.
                let holds = |set: &Set, value: f32| set.blocks.iter().any(|&(b, at, rot)| {
                    let (center, rot) = set.at(value, (at, rot));
                    let block = crate::level::Block { center, rot, ..l.blocks[b].clone() };
                    let up = rot * Vec3::Y;
                    up.y > 0.99 && (center.y + up.y * block.half.y - spot.y).abs() < 0.05 && block.overlap(spot, RADIUS).is_some()
                });
                let moving = floor.sets.iter().filter(|s| holds(s, 0.0) || !holds(s, 1.0));
                for (set, n) in moving.flat_map(|s| (0..=100).map(move |n| (s, n))) {
                    for &(b, at, rot) in &set.blocks {
                        let (center, rot) = set.at(n as f32 / 100.0, (at, rot));
                        let block = crate::level::Block { center, rot, ..l.blocks[b].clone() };
                        assert!(block.push_out(spot + Vec3::Y * RADIUS, RADIUS - CRUSH).is_none(), "{place:?} {spot} {n}");
                    }
                }
            }
        }
    }

    /// 공과 상자도 함께 간다.
    #[test]
    fn a_set_carries_balls_and_crates() {
        let (mid, half) = (Vec3::new(10.0, 2.0, 0.0), Vec3::new(8.0, 0.5, 8.0));
        let mut w = world(mid, half, Motion::Turn { at: mid, axis: Vec3::Y, angle: FRAC_PI_2 }, Vec3::ZERO);
        let top = mid + Vec3::Y * 0.5;
        w.level.crates.push(crate::level::Crate { group: 0, home: DOOR, pos: top + Vec3::new(5.0, CRATE_RADIUS, 0.0), prev_pos: top, vel: Vec3::ZERO, held: false, idle: 0, borne: Vec3::ZERO });
        w.level.add_enemy(EnemyKind::Spiky, top + Vec3::new(0.0, BALL_RADIUS, 5.0), Vec3::Z);
        w.lull(0);
        w.level.enemies[0].alive = false;
        (0..60).for_each(|_| w.step([IDLE; 2]));
        let ball = w.level.enemies[0].pos;
        run(&mut w, 1.0, 90, 95);
        let turn = Quat::from_rotation_y(FRAC_PI_2);
        assert!((w.level.crates[0].pos - (top + turn * Vec3::X * 5.0)).with_y(0.0).length() < 0.4, "{}", w.level.crates[0].pos);
        assert!((w.level.enemies[0].pos - (mid + turn * (ball - mid))).with_y(0.0).length() < 0.4, "{} {ball}", w.level.enemies[0].pos);
    }

    /// 움직이는 상자 위와 그 상자가 지날 자리에는 스킬로 아무것도 세우지 못한다.
    #[test]
    fn nothing_is_built_where_a_set_moves() {
        let mut w = world(Vec3::new(10.0, 1.0, 0.0), Vec3::new(6.0, 0.5, 6.0), Motion::Slide(Vec3::X * 20.0), Vec3::ZERO);
        w.party.skills = vec![Spell::Pillar.element().skill(), Spell::Whirl.element().skill()];
        let mut cast = |at: Vec3, element| {
            seat(&mut w, at);
            w.heroes[0].element = element;
            w.players[0].as_mut().unwrap().spell_wait = 0;
            let spells = &mut w.level.floor_mut().spells;
            (spells.pillar, spells.whirl) = (None, None);
            w.step([Input { spell: true, ..IDLE }, IDLE]);
            w.step([IDLE; 2]);
            let spells = &w.level.floor_mut().spells;
            spells.pillar.is_some() || spells.whirl.is_some()
        };
        assert!(!cast(Vec3::new(10.0, 1.5, 0.0), Spell::Pillar.element()));
        assert!(!cast(Vec3::new(22.0, 0.0, 0.0), Spell::Pillar.element()));
        assert!(cast(Vec3::new(50.0, 0.0, 0.0), Spell::Pillar.element()));
    }
}
