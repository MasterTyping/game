//! 방울 공: 잠든 적을 밟고, 밀고, 차고, 타고 다닌다. 둥지의 적은 다시 나온다.

use glam::{Quat, Vec3};

use crate::boss::HazardKind;
use crate::castle::Floor;
use crate::level::{Ball, Block, Enemy, Level, Look};
use crate::rpg::{self, Event};
use crate::{AIM_COS, DT, ENEMY_RADIUS, FALL_DEPTH, FALL_SPEED, FLOOR_NORMAL_Y, GRAVITY, Player, RADIUS, World, on_any_plate};

/// 몸은 이 반지름의 구다.
pub const BALL_RADIUS: f32 = 0.7;
const BALL_HALF: Vec3 = Vec3::new(0.8, BALL_RADIUS, 0.8);
pub const BALL_SPEED: f32 = 14.0;
pub(crate) const BALL_TICKS: u32 = 600;
/// 터지기 전에 흔들려 알리는 틱.
pub const BALL_WARNING: u32 = 180;
const BALL_BOUNCES: u32 = 3;
/// 탄 사람이 1초에 방향을 트는 라디안.
const BALL_TURN: f32 = 2.5;
/// 구르는 공은 가벼워서 3m 틈을 언제나 넘는다. 보통 중력이면 닿는 순간에 따라 셋에 하나는 떨어진다.
const ROLL_GRAVITY: f32 = 22.0;
const PUSH_SPEED: f32 = 4.0;
const BALL_REACH: f32 = 1.9;
const BALL_DAMAGE: f32 = 30.0;
/// 둥지의 적이 다시 나오기까지와, 비켜 주어야 하는 거리.
const NEST_TICKS: u32 = 300;
const NEST_ROOM: f32 = 2.0;

impl World {
    /// 앞쪽의 가장 가까운 공과, 그 공을 밟고 서 있는지. 밟고 있는 공이 먼저다.
    pub fn ball_near(&self, pos: Vec3, facing: Vec3) -> Option<(usize, bool)> {
        let balls = || self.level.enemies.iter().enumerate().filter_map(|(n, e)| Some((n, e.pos, e.ball.as_ref()?)));
        if let Some((n, ..)) = balls().find(|(.., b)| self.level.blocks[b.block].holds(pos)) {
            return Some((n, true));
        }
        let ahead = |at: Vec3| (at - pos).with_y(0.0).normalize_or(facing).dot(facing) > AIM_COS;
        let near = balls().filter(|(_, at, b)| b.roll.is_none() && at.distance(pos) < BALL_REACH && ahead(*at));
        near.min_by(|a, b| a.1.distance(pos).total_cmp(&b.1.distance(pos))).map(|b| (b.0, false))
    }

    /// 앞의 공을 차거나, 밟고 선 공을 굴리고 멈췄으면 `true`.
    pub(crate) fn kick_ball(&mut self, pos: Vec3, facing: Vec3) -> bool {
        let Some((n, _)) = self.ball_near(pos, facing) else { return false };
        let Enemy { pos, ball: Some(ball), .. } = &mut self.level.enemies[n] else { return false };
        ball.roll = if ball.roll.is_some() { None } else { Some(facing) };
        ball.bounces = 0;
        let at = *pos;
        if ball.roll.is_some() {
            self.notify(Event::Kick, at);
        }
        true
    }

    /// 쓰러진 적을 방울 공으로 감싼다. 터진 공이 쓰던 상자를 다시 쓴다.
    pub(crate) fn lull(&mut self, enemy: usize) {
        let Level { blocks, enemies, floor, .. } = &mut self.level;
        let e = &mut enemies[enemy];
        let shape = Block { center: e.pos, half: BALL_HALF, rot: Quat::IDENTITY, look: Look::Ball(true) };
        let empty = blocks.iter().position(|b| matches!(b.look, Look::Ball(_)) && b.half == Vec3::ZERO);
        let block = empty.unwrap_or(blocks.len());
        if empty.is_some() { blocks[block] = shape } else { blocks.push(shape) }
        let room = floor.as_ref().map_or(0, |f| f.room(e.pos));
        e.ball = Some(Ball { block, vel: Vec3::ZERO, roll: None, turn: Quat::IDENTITY, prev_turn: Quat::IDENTITY, bounces: 0, left: BALL_TICKS, grounded: false, room });
        let at = e.pos;
        self.notify(Event::Sleep, at);
    }

    /// 공을 밀고 굴리고 터뜨린다.
    pub(crate) fn step_balls(&mut self) {
        let solo = self.solo();
        let pushed = self.players.each_mut().map(|p| p.as_mut().is_some_and(|p| p.push.take().is_some()));
        for n in 0..self.level.enemies.len() {
            let Some(mut ball) = self.level.enemies[n].ball.take() else { continue };
            let from = self.level.enemies[n].pos;
            let shape = self.level.blocks[ball.block].clone();
            // 닫히는 문에 끼었는지는 밀려나기 전에 본다.
            let crushed = self.level.gates.iter().any(|g| self.level.blocks[g.block].overlap(from, BALL_RADIUS - 0.1).is_some());
            let on = |p: &Player| p.active() && p.ground.is_some() && shape.holds(p.pos);
            let riders = self.players.each_ref().map(|p| p.as_ref().is_some_and(on));
            let ridden = riders.contains(&true);
            if !ridden && !on_any_plate(&self.level.switches, from, solo) {
                ball.left = ball.left.saturating_sub(1);
            }

            let mut flat = Vec3::ZERO;
            let mut pushers = [false; 2];
            let mut braced = [false; 2];
            if let Some(dir) = &mut ball.roll {
                let lean: Vec3 = self.players.iter().zip(riders).filter(|r| r.1).filter_map(|r| r.0.as_ref()).map(|p| p.wish).sum();
                if lean.length() > 0.3 {
                    let angle = dir.cross(lean).y.atan2(dir.dot(lean));
                    *dir = (Quat::from_rotation_y(angle.clamp(-BALL_TURN * DT, BALL_TURN * DT)) * *dir).normalize();
                }
                flat = *dir * BALL_SPEED;
            } else if shape.look == Look::Ball(false) {
                // 옆에 닿은 사람과 그쪽 면의 법선
                let sides = self.players.each_ref().map(|p| {
                    let p = p.as_ref().filter(|p| p.active() && p.ground.is_some())?;
                    let (n, _) = shape.overlap(p.pos, RADIUS + 0.08)?;
                    (n.y.abs() < 0.3).then(|| (n.with_y(0.0).normalize(), p.wish))
                });
                pushers = sides.map(|s| s.is_some_and(|(n, wish)| wish.dot(-n) > 0.5));
                // 귀퉁이에서 각도가 오락가락해도 밀던 자세는 이어 간다.
                braced = std::array::from_fn(|i| sides[i].is_some_and(|(n, wish)| wish.dot(-n) > if pushed[i] { 0.2 } else { 0.5 }));
                if let Some(i) = pushers.iter().position(|&p| p) {
                    flat = sides[i].map_or(Vec3::ZERO, |(n, _)| -n * PUSH_SPEED);
                }
                // 반대편에 사람이 있으면 더 밀리지 않는다. 뛰어오른 사람도 센다.
                let blocked = |p: &Player| shape.overlap(p.pos, RADIUS + 0.08).is_some_and(|(n, _)| n.dot(flat) > 0.0);
                if self.players.iter().flatten().filter(|p| p.active()).any(blocked) {
                    (flat, pushers) = (Vec3::ZERO, [false; 2]);
                }
            }
            // 회오리는 구르던 공도 붙들어 가운데에 둔다. 사람이 탄 공은 끌지 않는다.
            let pull = self.level.floor.as_ref().and_then(|f| f.spells.pull(from)).filter(|_| !ridden);
            if let Some((way, held)) = pull {
                if held {
                    ball.roll = None;
                }
                if ball.roll.is_none() && pushers == [false; 2] {
                    flat = way;
                }
            }
            // 옆에서 보는 곳에서는 사람처럼 한 면에 모은다. 비스듬히 차도 똑바로 구른다.
            if let Some((dir, at)) = self.level.floor.as_ref().and_then(|f| f.plane(from)) {
                let along = dir.cross(Vec3::Y);
                if let Some(roll) = &mut ball.roll {
                    *roll = along * 1f32.copysign(roll.dot(along));
                    flat = *roll * BALL_SPEED;
                }
                flat = along * flat.dot(along) + dir * ((at - from).dot(dir) * 5.0).clamp(-PUSH_SPEED, PUSH_SPEED);
            }

            let mut pos = from;
            let weight = if ball.roll.is_some() { ROLL_GRAVITY } else { GRAVITY };
            let mut vel = flat.with_y((ball.vel.y - weight * DT).max(-FALL_SPEED));
            ball.grounded = false;
            let mut bounced = None;
            let steps = (vel.length() * DT / (BALL_RADIUS * 0.4)).ceil().max(1.0);
            'moving: for _ in 0..steps as u32 {
                pos += vel * DT / steps;
                for (_, block) in self.level.blocks.iter().enumerate().filter(|b| b.0 != ball.block) {
                    let Some((n, depth)) = block.push_out(pos, BALL_RADIUS) else { continue };
                    pos += n * depth;
                    if n.y > FLOOR_NORMAL_Y {
                        vel.y = vel.y.max(0.0);
                        ball.grounded = true;
                    } else if let Some(dir) = ball.roll.filter(|dir| n.y.abs() < 0.3 && dir.dot(n) < -0.2) {
                        let n = n.with_y(0.0).normalize();
                        ball.bounces += u32::from(!ridden);
                        bounced = Some(pos - n * BALL_RADIUS);
                        ball.roll = (!ridden).then(|| (dir - n * 2.0 * dir.dot(n)).normalize());
                        break 'moving;
                    } else {
                        vel -= n * vel.dot(n).min(0.0);
                    }
                }
            }
            if let Some(at) = bounced {
                self.notify(Event::Bounce(ball.bounces), at);
            }
            ball.vel = vel;
            ball.prev_turn = ball.turn;
            ball.turn = (Quat::from_scaled_axis(Vec3::Y.cross(pos - from) / BALL_RADIUS) * ball.turn).normalize();
            self.level.enemies[n].prev_pos = from - self.level.enemies[n].borne;
            self.level.enemies[n].pos = pos;
            self.carry(ball.block, pos);
            // 둘이 타면 몸이 겹치지 않게 좌우로 나눠 선다.
            let apart = if riders == [true; 2] { 0.4 } else { 0.0 };
            for (p, ((rides, pushes), side)) in self.players.iter_mut().zip(riders.into_iter().zip(pushers).zip([-apart, apart])) {
                let Some(p) = p else { continue };
                if pushes {
                    p.pos += (pos - from).with_y(0.0);
                }
                if rides && let Some(dir) = ball.roll {
                    p.ride = Some(dir * BALL_SPEED);
                    p.pos += (pos + dir.cross(Vec3::Y) * side - p.pos).with_y(0.0) * 0.15;
                }
            }

            for (p, _) in self.players.iter_mut().zip(braced).filter(|p| p.1) {
                let Some(p) = p else { continue };
                p.push = Some(pos - p.pos);
            }

            if ball.roll.is_some() {
                let hit = |e: &Enemy| e.alive && e.pos.distance(pos) < BALL_RADIUS + ENEMY_RADIUS;
                let struck: Vec<usize> = (0..self.level.enemies.len()).filter(|&e| hit(&self.level.enemies[e])).collect();
                struck.into_iter().for_each(|e| self.strike(e, rpg::SMASH, false));
            }
            let boss = self.level.floor.as_ref().and_then(Floor::fighting).is_some_and(|b| b.pos.distance(pos) < b.radius + BALL_RADIUS);
            if boss && ball.roll.is_some() {
                self.strike_boss(BALL_DAMAGE, None, pos);
            }
            let sharp = self.level.floor.as_ref().is_some_and(|f| {
                f.room(pos) != ball.room
                    || f.sharp(self.tick).any(|(at, radius)| at.distance(pos) < radius + BALL_RADIUS)
                    || f.hazards.iter().any(|h| h.kind == HazardKind::Rock && h.touches(pos))
            });
            if crushed || boss || sharp || ball.left == 0 || ball.bounces >= BALL_BOUNCES || pos.y < -FALL_DEPTH {
                self.level.blocks[ball.block].remove();
                for p in self.players.iter_mut().zip(riders).filter(|r| r.1).filter_map(|r| r.0.as_mut()) {
                    p.let_go();
                    p.bounce();
                }
                self.notify(Event::Pop(BALL_RADIUS), pos);
            } else {
                self.level.enemies[n].ball = Some(ball);
            }
        }
    }

    /// 둥지의 적은 몸도 공도 없어진 뒤 얼마쯤 지나 다시 나온다. 바로 옆에 사람이 있으면 기다린다.
    pub(crate) fn step_nests(&mut self) {
        for e in self.level.enemies.iter_mut().filter(|e| e.nest && !e.alive && e.ball.is_none()) {
            e.gone += 1;
            let crowded = self.players.iter().flatten().any(|p| p.pos.distance(e.home) < NEST_ROOM);
            if e.gone >= NEST_TICKS && !crowded {
                (e.pos, e.prev_pos, e.hp, e.alive, e.gone) = (e.home, e.home, rpg::enemy(e.kind).0, true, 0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boss::{Boss, Hazard};
    use crate::castle::{BOUNTY, Blade, DEPTH, Place};
    use crate::level::{EnemyKind, SwitchKind};
    use crate::rpg::Skill;
    use crate::{Input, State};
    use glam::Vec2;

    const IDLE: Input = Input::IDLE;
    const EAST: Input = Input { stick: Vec2::X, ..IDLE };
    const WEST: Input = Input { stick: Vec2::NEG_X, ..IDLE };
    const SPECIAL: Input = Input { special: true, ..IDLE };

    /// x가 -6에서 90까지인 방. `pits`에는 바닥이 없다.
    fn hall(pits: &[[f32; 2]]) -> Level {
        let mut l = Level::shell(Place::Roof, &[-6.0, 90.0], pits, 88.0);
        l.floor_mut().tall = true;
        l
    }

    /// 사람들은 공에서 떨어진 서쪽 끝에 선다.
    fn world(level: Level, players: usize) -> World {
        let mut w = World::new(level);
        w.drain = false;
        for i in 0..players {
            w.join(i);
            put(&mut w, i, Vec3::new(-4.0, 0.0, i as f32 * 3.0));
        }
        w
    }

    fn put(w: &mut World, i: usize, feet: Vec3) {
        let p = w.players[i].as_mut().unwrap();
        (p.pos, p.vel, p.facing) = (feet + Vec3::Y * RADIUS, Vec3::ZERO, Vec3::X);
    }

    fn player(w: &World, i: usize) -> &Player {
        w.players[i].as_ref().unwrap()
    }

    fn run(w: &mut World, ticks: u32, inputs: [Input; 2]) {
        (0..ticks).for_each(|_| w.step(inputs));
    }

    /// `feet`에 잠든 적을 놓는다.
    fn asleep(w: &mut World, feet: Vec3) -> usize {
        let n = w.level.enemies.len();
        w.level.add_enemy(EnemyKind::Chaser, feet + Vec3::Y * BALL_RADIUS, Vec3::Z);
        w.strike(n, rpg::SMASH, true);
        n
    }

    fn ball(w: &World, n: usize) -> Option<&Ball> {
        w.level.enemies[n].ball.as_ref()
    }

    /// 0번 사람이 `x`의 공에 올라타 동쪽으로 구르기 시작한다.
    fn mount(w: &mut World, x: f32) -> usize {
        let n = asleep(w, Vec3::new(x, 0.0, 0.0));
        put(w, 0, Vec3::new(x, 1.4, 0.0));
        run(w, 5, [IDLE; 2]);
        w.step([SPECIAL, IDLE]);
        n
    }

    #[test]
    fn bubbles_lull_and_bodies_pop() {
        let mut w = world(hall(&[]), 1);
        w.level.add_enemy(EnemyKind::Chaser, Vec3::new(8.0, 0.6, 0.0), Vec3::Z);
        put(&mut w, 0, Vec3::ZERO);
        let mut shots = 0;
        while w.level.enemies[0].alive && w.tick < 200 {
            let before = w.shots.len();
            w.step([Input { attack: shots < 2, ..IDLE }, IDLE]);
            shots += u32::from(w.shots.len() > before);
        }
        assert!(shots == 2 && ball(&w, 0).is_some(), "{shots}");
        // 윗면은 발밑이 1.4m인 땅이고, 서 있는 동안은 터지지 않는다.
        let at = w.level.enemies[0].pos;
put(&mut w, 0, at + Vec3::Y * 1.5);
        run(&mut w, BALL_TICKS + 60, [IDLE; 2]);
        assert!(player(&w, 0).ground.is_some() && (player(&w, 0).pos.y - 1.9).abs() < 0.01, "{}", player(&w, 0).pos);
        // 고양이의 돌진은 재우고, 밟기와 높은 방이 아닌 층의 방울은 쓰러뜨린다.
        for (tall, stomp, sleeps) in [(true, false, true), (true, true, false), (false, false, false)] {
            let mut l = hall(&[]);
            l.floor_mut().tall = tall;
            l.add_enemy(EnemyKind::Chaser, Vec3::new(8.0, 0.6, 0.0), Vec3::Z);
            let mut w = world(l, 1);
            w.party.skills = vec![Skill::Beast];
            put(&mut w, 0, if stomp { Vec3::new(8.0, 3.0, 0.0) } else { Vec3::new(4.0, 0.0, 0.0) });
            w.players[0].as_mut().unwrap().vel.x = if stomp { 0.0 } else { 15.0 };
            run(&mut w, 40, [Input { roll: !stomp, ..IDLE }, IDLE]);
            assert_eq!((w.level.enemies[0].alive, ball(&w, 0).is_some()), (false, sleeps), "{tall} {stomp}");
        }
    }

    #[test]
    fn kicked_ball_rolls_bowls_and_pops_on_the_third_wall() {
        let mut l = hall(&[]);
        l.wall(Vec3::new(30.0, 0.0, -7.0), Vec3::new(31.0, 8.0, 7.0), Look::Prop);
        let mut w = world(l, 1);
        w.level.add_enemy(EnemyKind::Spiky, Vec3::new(20.0, 0.6, 0.0), Vec3::ZERO);
        let n = asleep(&mut w, Vec3::new(3.0, 0.0, 0.0));
        put(&mut w, 0, Vec3::new(1.4, 0.0, 0.0));
        run(&mut w, 3, [IDLE; 2]);
        w.step([SPECIAL, IDLE]);
        run(&mut w, 59, [IDLE; 2]);
        assert!((w.level.enemies[n].pos.x - 17.0).abs() < 0.1, "{}", w.level.enemies[n].pos);
        run(&mut w, 30, [IDLE; 2]);
        // 맞은 적은 잠들지 않고 쓰러진다.
        assert!(!w.level.enemies[0].alive && ball(&w, 0).is_none());
        let mut bounces = 0;
        for _ in 0..500 {
            w.step([IDLE; 2]);
            bounces = ball(&w, n).map_or(bounces, |b| b.bounces);
        }
        assert_eq!((bounces, ball(&w, n).is_none()), (2, true));
    }

    #[test]
    fn a_ride_crosses_three_metres_but_not_four_and_keeps_its_footing() {
        // 틈의 끝에 닿는 순간은 출발한 자리에 따라 다르다.
        for (players, start) in [1, 2].into_iter().flat_map(|p| (0..12).map(move |k| (p, 10.0 + k as f32 * 0.02))) {
            for (gap, crosses) in [(3.0, true), (4.0, false)] {
                let mut w = world(hall(&[[30.0, 30.0 + gap]]), players);
                let n = mount(&mut w, start);
                if players == 2 {
                    let at = w.level.enemies[n].pos;
put(&mut w, 1, at + Vec3::new(0.5, BALL_RADIUS, 0.0));
                }
                for _ in 0..160 {
                    w.step([IDLE; 2]);
                    if crosses {
                        let on = |p: &Player| p.ground.is_some() && p.ride.is_some();
                        assert!(w.players.iter().flatten().all(on), "{}", player(&w, 0).pos);
                    }
                }
                assert_eq!(player(&w, 0).pos.x > 40.0, crosses, "{gap} {}", player(&w, 0).pos);
            }
        }
    }

    #[test]
    fn riders_steer_jump_back_on_and_stop_at_walls() {
        let mut w = world(hall(&[]), 1);
        let n = mount(&mut w, 10.0);
        // 뛰었다가 구르는 같은 공 위로 다시 내려선다.
        let jump = Input { jump: true, ..EAST };
        run(&mut w, 25, [jump, IDLE]);
        assert!(player(&w, 0).ride.is_none() && player(&w, 0).pos.y > 3.0);
        run(&mut w, 45, [jump, IDLE]);
        assert!(player(&w, 0).ride.is_some(), "{} {}", player(&w, 0).pos, w.level.enemies[n].pos);
        // 북쪽으로 틀면 반지름 5.6m로 돈다.
        run(&mut w, 20, [Input { stick: Vec2::Y, ..IDLE }, IDLE]);
        let dir = ball(&w, n).unwrap().roll.unwrap();
        assert!((dir.angle_between(Vec3::X) - 20.0 * BALL_TURN * DT).abs() < 0.01 && dir.z < 0.0, "{dir}");
        run(&mut w, 120, [IDLE; 2]);
        assert!(ball(&w, n).is_some_and(|b| b.roll.is_none()) && player(&w, 0).pos.y > 1.8);
        // 돌아서서 누르면 다시 구르고, 또 누르면 멈춘다.
        run(&mut w, 5, [Input { stick: Vec2::NEG_Y, ..IDLE }, IDLE]);
        for rolls in [true, false] {
            run(&mut w, 10, [SPECIAL, IDLE]);
            assert_eq!(ball(&w, n).map(|b| b.roll.is_some()), Some(rolls));
            run(&mut w, 2, [IDLE; 2]);
        }
    }

    #[test]
    fn brambles_catch_everyone_but_riders() {
        // 가운데에 구멍이 있어 공이 내려앉아도 탄 사람은 걸리지 않는다.
        let field = || {
            let mut l = hall(&[[50.0, 53.0]]);
            l.bramble([20.0, 60.0], [-7.0, 7.0], 0.0);
            l
        };
        for i in 0..2 {
            for beat in [0, 14, 20, 33, 47] {
                let mut w = world(field(), i + 1);
                put(&mut w, i, Vec3::new(8.0, 0.0, 0.0));
                let mut inputs = [IDLE; 2];
                let mut far = 0.0f32;
                for t in 0..300 {
                    inputs[i] = Input { jump: beat > 0 && t % beat < beat / 2, ..EAST };
                    w.step(inputs);
                    far = far.max(player(&w, i).pos.x);
                    if player(&w, i).state != State::Active {
                        break;
                    }
                }
                assert!(player(&w, i).state != State::Active && far < 40.0, "{i} {beat} {far}");
                let safe = player(&w, i).safe.x;
                assert!((8.0..20.0).contains(&safe), "{safe}");
            }
        }
        for players in [1, 2] {
            let mut w = world(field(), players);
            let n = mount(&mut w, 10.0);
            if players == 2 {
                let at = w.level.enemies[n].pos;
put(&mut w, 1, at + Vec3::new(-0.4, BALL_RADIUS, 0.0));
            }
            run(&mut w, 240, [IDLE; 2]);
            assert_eq!(w.falls, 0);
            assert!(w.players.iter().flatten().all(|p| p.active() && p.pos.x > 61.0), "{:?}", [0, 1].map(|i| w.players[i].as_ref().map(|p| (p.pos, p.ride))));
        }
    }

    #[test]
    fn a_ball_on_the_head_never_moves_anyone() {
        for (x, z) in [(0.0, 0.0), (0.4, 0.0), (-0.9, 0.7), (1.25, 0.0)] {
            let mut w = world(hall(&[]), 2);
            for i in 0..2 {
                let feet = Vec3::new(20.0, 0.0, i as f32 * 0.6);
                put(&mut w, i, feet);
            }
            let n = asleep(&mut w, Vec3::new(20.0 + x, 6.0, z));
            let before = [0, 1].map(|i| player(&w, i).pos);
            for _ in 0..120 {
                w.step([IDLE; 2]);
                for (i, before) in before.into_iter().enumerate() {
                    assert!(player(&w, i).pos.distance(before) < 0.03, "{x} {z}: {}", player(&w, i).pos);
                }
            }
            assert!(ball(&w, n).is_some_and(|b| b.grounded));
            // 비켜서면 다시 단단해져 밀 수 있다.
            put(&mut w, 0, Vec3::new(16.0, 0.0, z));
            put(&mut w, 1, Vec3::new(16.0, 0.0, z + 1.0));
            run(&mut w, 120, [EAST; 2]);
            assert!(w.level.enemies[n].pos.x > 21.0 + x, "{}", w.level.enemies[n].pos);
        }
    }

    #[test]
    fn nobody_is_crushed_between_a_ball_and_a_wall() {
        let mut l = hall(&[]);
        l.wall(Vec3::new(30.0, 0.0, -7.0), Vec3::new(31.0, 8.0, 7.0), Look::Prop);
        // 1P가 밀거나 차고, 2P는 벽에 붙어 서 있다.
        for kick in [false, true] {
            let mut w = world(hall(&[]), 2);
            w.level.blocks.clone_from(&l.blocks);
            put(&mut w, 1, Vec3::new(29.45, 0.0, 0.0));
            let n = asleep(&mut w, Vec3::new(26.0, 0.0, 0.0));
            put(&mut w, 0, Vec3::new(24.4, 0.0, 0.0));
            run(&mut w, 3, [IDLE; 2]);
            for t in 0..200 {
                w.step([Input { special: kick && t == 0, ..EAST }, IDLE]);
                let p = player(&w, 1).pos;
                assert!(p.distance(Vec3::new(29.45, RADIUS, 0.0)) < 0.08, "{kick} {p}");
            }
            assert!(kick || w.level.enemies[n].pos.x > 27.0);
        }
    }

    /// 공을 여럿 놓고 아무렇게나 눌러도 바닥이나 벽 속으로 들어가지 않는다.
    #[test]
    fn random_play_never_enters_the_ground() {
        let mut seed = 0x2545_f491u32;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed >> 4
        };
        let (mut rides, mut kicks) = (0, 0);
        for round in 0..30 {
            let mut l = Level::shell(Place::Roof, &[-6.0, 14.0], &[], 60.0);
            l.floor_mut().tall = true;
            // 머리 위로 내려오는 발판이 사람을 누르는 것은 공과 상관없으므로 사람보다 높이 둔다.
            l.mover(Vec3::new(8.0, 2.0, 0.0), Vec3::new(8.0, 5.0, 0.0), Vec2::new(5.0, 5.0), 4.0, 0.0);
            l.mover(Vec3::new(0.0, 0.6, -4.0), Vec3::new(6.0, 0.6, -4.0), Vec2::new(3.0, 3.0), 3.0, 0.0);
            for (x, y) in [(-3.0, 0.7), (0.0, 0.7), (3.0, 0.7), (8.0, 6.0)] {
                l.add_nest(EnemyKind::Chaser, Vec3::new(x, y, 2.0), Vec3::Z);
            }
            let mut w = world(l, 2);
            w.party.skills = vec![Skill::DoubleJump, Skill::Beast, Skill::Dash, Skill::WallKick];
            let mut held = [IDLE; 2];
            for t in 0..1800 {
                for e in 0..4 {
                    if t % 90 == e * 20 + 5 && w.level.enemies[e].alive {
                        w.strike(e, rpg::SMASH, true);
                    }
                }
                // 머리 위로 공을 떨어뜨린다.
                if t % 100 == 0 {
                    let p = player(&w, t / 100 % 2).pos;
                    asleep(&mut w, p + Vec3::new(0.3, 3.0, 0.2));
                }
                for input in &mut held {
                    match next() % 40 {
                        0..=3 => input.stick = Vec2::from_angle((next() % 628) as f32 / 100.0),
                        4 => input.jump = !input.jump,
                        5..=8 => input.special = !input.special,
                        9 => input.dash = !input.dash,
                        10 => input.roll = !input.roll && round % 3 == 0,
                        _ => {}
                    }
                }
                w.step(held);
                kicks += w.notices.iter().filter(|n| n.event == Event::Kick && n.tick == w.tick).count();
                for p in w.players.iter().flatten().filter(|p| p.active()) {
                    rides += u32::from(p.ride.is_some());
                    assert!(p.pos.y > RADIUS - 0.05 && p.pos.is_finite(), "{round} {t}: {}", p.pos);
                    assert!((-5.6..13.6).contains(&p.pos.x) && p.pos.z.abs() < DEPTH, "{round} {t}: {}", p.pos);
                }
            }
        }
        assert!(rides > 400 && kicks > 200, "{rides} {kicks}");
    }

    #[test]
    fn rewards_come_once_and_only_nests_refill() {
        for players in [1, 2] {
            let mut l = hall(&[]);
            l.add_nest(EnemyKind::Chaser, Vec3::new(30.0, 0.6, 0.0), Vec3::Z);
            l.add_enemy(EnemyKind::Chaser, Vec3::new(50.0, 0.6, 0.0), Vec3::Z);
            let mut w = world(l, players);
            w.strike(0, rpg::SMASH, true);
            w.strike(1, rpg::SMASH, false);
            let paid = (w.party.xp, w.party.level, w.party.purse, w.kills);
            assert_eq!((paid.2, paid.3), (BOUNTY * 2, 2));
            // 공이 있는 동안에는 나오지 않는다.
            run(&mut w, BALL_TICKS - 1, [IDLE; 2]);
            assert!(ball(&w, 0).is_some());
            // 바로 옆에 사람이 있으면 기다린다.
            put(&mut w, 0, Vec3::new(31.5, 0.0, 0.0));
            run(&mut w, NEST_TICKS + 60, [IDLE; 2]);
            assert!(ball(&w, 0).is_none() && !w.level.enemies[0].alive);
            put(&mut w, 0, Vec3::new(45.0, 0.0, 0.0));
            run(&mut w, 2, [IDLE; 2]);
            assert!(w.level.enemies[0].alive && w.level.enemies[0].hp == 20.0);
            w.strike(0, rpg::SMASH, true);
            assert!(ball(&w, 0).is_some());
            assert_eq!((w.party.xp, w.party.level, w.party.purse, w.kills), paid);
            run(&mut w, 2000, [IDLE; 2]);
            assert!(!w.level.enemies[1].alive);
        }
    }

    /// 앞의 공을 찰 때만 발을 구르고, 공에 올라탈 때는 구르지 않는다.
    #[test]
    fn kicking_a_ball_stomps_once() {
        let mut w = world(hall(&[]), 1);
        let n = asleep(&mut w, Vec3::new(10.0, 0.0, 0.0));
        put(&mut w, 0, Vec3::new(8.6, 0.0, 0.0));
        run(&mut w, 2, [IDLE; 2]);
        w.step([SPECIAL, IDLE]);
        assert!(ball(&w, n).unwrap().roll.is_some() && player(&w, 0).stomp == crate::STOMP_TICKS - 1);
        run(&mut w, crate::STOMP_TICKS, [SPECIAL, IDLE]);
        assert!(player(&w, 0).stomp == 0);
        let mut w = world(hall(&[]), 1);
        mount(&mut w, 10.0);
        assert!(player(&w, 0).ride.is_some() && player(&w, 0).stomp == 0);
    }

    /// 동작은 `push`를 보고 고른다. 벽에 막힌 공을 밀 때도 버티는 자세를 한다.
    #[test]
    fn a_pusher_faces_a_rolling_ball() {
        let mut l = hall(&[]);
        l.wall(Vec3::new(14.0, 0.0, -7.0), Vec3::new(15.0, 8.0, 7.0), Look::Prop);
        let mut w = world(l, 1);
        let n = asleep(&mut w, Vec3::new(10.0, 0.0, 0.0));
        put(&mut w, 0, Vec3::new(8.0, 0.0, 0.0));
        run(&mut w, 2, [IDLE; 2]);
        assert!(player(&w, 0).push.is_none());
        run(&mut w, 60, [EAST; 2]);
        let gone = w.level.enemies[n].pos.x - 10.0;
        let to = player(&w, 0).push.unwrap();
        assert!(gone > 1.0 && (1.25..1.35).contains(&to.x) && to.z.abs() < 0.01, "{gone} {to}");
        // 위에 있던 곳이 미는 쪽으로 넘어간다.
        let top = ball(&w, n).unwrap().turn * Vec3::Y;
        let angle = gone / BALL_RADIUS;
        assert!(top.distance(Vec3::new(angle.sin(), angle.cos(), 0.0)) < 0.05, "{top}");
        run(&mut w, 120, [EAST; 2]);
        let (at, turn) = (w.level.enemies[n].pos, ball(&w, n).unwrap().turn);
        run(&mut w, 30, [EAST; 2]);
        assert!(player(&w, 0).push.is_some() && w.level.enemies[n].pos.distance(at) < 0.01);
        assert!(ball(&w, n).unwrap().turn.angle_between(turn) < 0.05);
        run(&mut w, 2, [IDLE; 2]);
        assert!(player(&w, 0).push.is_none());
    }

    /// 둘이 한 공을 나란히 밀어도 자세가 깜박이지 않는다.
    #[test]
    fn two_pushers_do_not_flicker() {
        let mut w = world(hall(&[]), 2);
        asleep(&mut w, Vec3::new(5.0, 0.0, 0.0));
        put(&mut w, 0, Vec3::new(2.4, 0.0, -0.9));
        put(&mut w, 1, Vec3::new(3.5, 0.0, 0.4));
        let (mut was, mut changes) = ([false; 2], 0);
        for _ in 0..200 {
            w.step([EAST; 2]);
            let now = [0, 1].map(|i| player(&w, i).push.is_some());
            changes += (0..2).filter(|&i| now[i] != was[i]).count();
            was = now;
        }
        assert!((2..=6).contains(&changes), "{changes}");
    }

    #[test]
    fn a_pushed_ball_holds_a_plate() {
        for players in [1, 2] {
            let mut l = hall(&[]);
            l.switch(SwitchKind::Plate, 0, Vec3::new(18.0, 0.0, 0.0));
            l.shut(24.0, 0);
            l.gates[0].latch = false;
            let mut w = world(l, players);
            let n = asleep(&mut w, Vec3::new(10.0, 0.0, 0.0));
            put(&mut w, 0, Vec3::new(8.0, 0.0, 0.0));
            let mut ticks = 0;
            while w.level.enemies[n].pos.x < 18.0 && ticks < 400 {
                w.step([EAST, IDLE]);
                ticks += 1;
            }
            assert!((120..180).contains(&ticks), "8m에 {ticks}틱");
            put(&mut w, 0, Vec3::new(5.0, 0.0, 0.0));
            // 발판 위에서는 때가 되어도 터지지 않아 문이 열려 있다.
            run(&mut w, BALL_TICKS * 2, [IDLE; 2]);
            assert!(ball(&w, n).is_some() && w.level.gates[0].t == 1.0);
        }
    }

    #[test]
    fn many_things_pop_a_ball() {
        const AT: Vec3 = Vec3::new(20.0, BALL_RADIUS, 0.0);
        let quiet = |_: &mut World| {};
        let blade = |w: &mut World| w.level.floor_mut().blades.push(Blade { from: AT + Vec3::X, to: AT + Vec3::X, period: 60, phase: 0.0, radius: 1.0, lamp: None, frost: Default::default() });
        let rock = |w: &mut World| {
            w.level.floor_mut().hazards.push(Hazard { kind: HazardKind::Rock, pos: AT.with_y(0.0), prev_pos: AT, vel: Vec3::ZERO, size: 1.0, grow: 0.0, ticks: 0, life: 20, way: Vec3::ZERO, turn: 0.0, wait: 0, reach: 1.0 });
        };
        let gate = |w: &mut World| {
            w.level.shut(20.0, 7);
            // 열려 있던 문이 공 밑에서 닫힌다.
            w.level.switch(SwitchKind::Target, 7, Vec3::new(80.0, 3.0, 0.0));
            let g = &mut w.level.gates[0];
            (g.t, g.latch) = (1.0, false);
            w.level.blocks[g.block].center = g.open;
        };
        let pound = |w: &mut World| {
            w.party.skills = vec![Skill::Pound];
            put(w, 0, AT + Vec3::new(2.0, 3.0, 0.0));
            w.players[0].as_mut().unwrap().pounding = true;
        };
        let leave = |w: &mut World| {
            w.level.floor_mut().edges = vec![-6.0, 22.0, 90.0];
            w.level.floor_mut().visited = vec![false; 2];
            w.level.enemies[0].ball.as_mut().unwrap().roll = Some(Vec3::X);
        };
        type Case = (&'static str, fn(&mut World), bool);
        let cases: [Case; 6] =
            [("그대로", quiet, false), ("톱니", blade, true), ("돌", rock, true), ("문", gate, true), ("내려찍기", pound, true), ("방", leave, true)];
        for (name, set, pops) in cases {
            let mut w = world(hall(&[]), 1);
            let n = asleep(&mut w, AT.with_y(0.0));
            run(&mut w, 5, [IDLE; 2]);
            set(&mut w);
            run(&mut w, 60, [IDLE; 2]);
            assert_eq!(ball(&w, n).is_none(), pops, "{name}");
        }
        // 탄 사람은 튀어 오른다. 방울은 남은 때를 되돌리고 지나친다.
        let mut w = world(hall(&[]), 1);
        let n = mount(&mut w, 20.0);
        w.level.enemies[n].ball.as_mut().unwrap().left = 0;
        w.step([IDLE; 2]);
        assert!(ball(&w, n).is_none() && player(&w, 0).vel.y == 10.0);
        let n = asleep(&mut w, Vec3::new(8.0, 0.0, 0.0));
        put(&mut w, 0, Vec3::ZERO);
        run(&mut w, 300, [IDLE; 2]);
        w.step([Input { attack: true, ..IDLE }, IDLE]);
        run(&mut w, 40, [IDLE; 2]);
        assert!(ball(&w, n).unwrap().left > BALL_TICKS - 40 && w.shots.iter().any(|s| s.pos.x > 9.0));
        // 구르는 공은 보스에게 30을 준다.
        let mut w = world(hall(&[]), 1);
        let mut boss = Boss::new(Place::Roof, Vec3::new(30.0, 1.5, 0.0), 1.5, 500.0);
        (boss.awake, boss.shield) = (true, 0);
        w.level.floor_mut().boss = Some(boss);
        let n = asleep(&mut w, Vec3::new(20.0, 0.0, 0.0));
        w.level.enemies[n].ball.as_mut().unwrap().roll = Some(Vec3::X);
        w.players[0] = None;
        for _ in 0..60 {
            w.tick += 1;
            w.step_balls();
        }
        assert_eq!((ball(&w, n).is_none(), w.level.floor_mut().boss.as_ref().unwrap().hp), (true, 500.0 - BALL_DAMAGE));
    }

    #[test]
    fn stacked_balls_and_people_ride_a_lift() {
        let mut l = hall(&[]);
        l.mover(Vec3::new(20.0, 0.7, 0.0), Vec3::new(26.0, 10.0, 0.0), Vec2::new(4.0, 4.0), 6.0, 0.0);
        let mut w = world(l, 1);
        let low = asleep(&mut w, Vec3::new(20.0, 0.8, 0.0));
        let high = asleep(&mut w, Vec3::new(20.0, 2.3, 0.0));
        put(&mut w, 0, Vec3::new(20.0, 3.8, 0.0));
        run(&mut w, 20, [IDLE; 2]);
        let mut top = 0.0f32;
        for _ in 0..400 {
            w.step([IDLE; 2]);
            assert!(player(&w, 0).ground.is_some() && ball(&w, low).is_some() && ball(&w, high).is_some(), "{}", player(&w, 0).pos);
            top = top.max(player(&w, 0).pos.y);
        }
        assert!(top > 13.0, "{top}");
        // 높은 데서 내려서면 새 층이 받아 주므로 낮게 내려왔을 때 내린다.
        while player(&w, 0).pos.y > 4.5 {
            w.step([IDLE; 2]);
            assert!(player(&w, 0).ride.is_some() || player(&w, 0).ground.is_some());
        }
        assert!(run_west(&mut w));
    }

    /// 공에서 걸어 내려오면 공은 그 자리에 남는다.
    fn run_west(w: &mut World) -> bool {
        run(w, 60, [WEST, IDLE]);
        player(w, 0).pos.y < 5.0 && player(w, 0).active()
    }
}
