//! 층마다 함께 쓰는 것. 길을 걷는 봇과, 쏘는 종, 밟는 돌, 밀려나는 상자를 세우는 도우미다.

use glam::{Quat, Vec2, Vec3};

use crate::ball::BALL_RADIUS;
use crate::castle::walk;
use crate::current::Current;
use crate::level::{Block, Gate, Level, Look, Switch, SwitchKind};
use crate::rpg::Element;
use crate::spell::Spell;
use crate::{DT, GRAVITY, Input, JUMP_SPEED, Player, RADIUS, RUN_SPEED, World};

/// `from`번부터의 물길마다 그 뒤에서 석수가 입을 벌리고 있다.
pub(crate) fn beasts(l: &mut Level, from: usize) {
    for n in from..l.floor_mut().currents.len() {
        let (at, turn) = maw(&l.floor_mut().currents[n]);
        l.blocks.push(Block { center: at + turn * Vec3::new(0.0, 0.0, -1.6), half: Vec3::new(1.4, 1.1, 1.2), rot: turn, look: Look::Stage });
    }
}

/// 바람길을 뿜는 석수의 입과, +z를 물길 쪽으로 돌리는 각도.
pub fn maw(c: &Current) -> (Vec3, Quat) {
    let way = c.way(0, 0.0).with_y(0.0).normalize();
    (c.at(0, 0.0) - way * 0.5, Quat::from_rotation_y(way.x.atan2(way.z)))
}

/// 쏘는 종.
pub(crate) fn bell(group: usize, pos: Vec3, hold: Option<u32>) -> Switch {
    Switch { kind: SwitchKind::Target, group, pos, solo_pos: pos, on_until: 0, hold, order: None, fill: 0 }
}

pub(crate) fn plate(l: &mut Level, group: usize, pos: Vec3, hold: Option<u32>) {
    l.switches.push(Switch { kind: SwitchKind::Plate, ..bell(group, pos, hold) });
}

/// 같은 번호의 스위치가 켜지면 상자를 `by`만큼 옮긴다.
pub(crate) fn slide(l: &mut Level, group: usize, block: usize, by: Vec3, latch: bool) {
    let closed = l.blocks[block].center;
    l.gates.push(Gate { group, block, closed, open: closed + by, t: 0.0, latch, from: 0.0, to: 0.0, lane: 0.0 });
}

pub(crate) struct Bot<'a> {
    pub(crate) w: &'a World,
    pub(crate) i: usize,
    pub(crate) p: &'a Player,
    /// 둘이면 서로 비켜서 다닌다. 혼자면 0이다.
    pub(crate) lane: f32,
}

impl<'a> Bot<'a> {
    pub(crate) fn new(w: &'a World, i: usize, p: &'a Player) -> Self {
        Self { w, i, p, lane: if w.solo() { 0.0 } else { i as f32 * 2.0 - 1.0 } }
    }

    pub(crate) fn on(&self, group: usize) -> bool {
        self.w.level.group_on(group, self.w.tick)
    }

    pub(crate) fn feet(&self) -> Vec3 {
        self.p.pos - Vec3::Y * RADIUS
    }

    /// `goal`로 걷는다.
    pub(crate) fn walk(&self, goal: Vec3) -> Input {
        Input { stick: walk(self.w, self.i, goal), ..Default::default() }
    }

    /// 뛰어오르는 동안 버튼을 놓지 않는다.
    pub(crate) fn hop(&self, now: bool) -> bool {
        if self.p.ground.is_some() { now && !self.p.held.jump } else { self.p.vel.y > 0.0 }
    }

    /// `from`에서 `vel`로 `ticks` 동안 가면 위험한 것에 닿는지. `arc`면 뛰어서 간다.
    pub(crate) fn struck(&self, from: Vec3, vel: Vec3, ticks: [u32; 2], arc: bool) -> bool {
        let floor = self.w.level.floor.as_ref().expect("방 안이다");
        (0..=ticks[1] - ticks[0]).step_by(3).any(|t| {
            let s = t as f32 * DT;
            let rise = if arc { JUMP_SPEED * s - GRAVITY * s * s / 2.0 } else { 0.0 };
            let at = from + vel * s + Vec3::Y * rise;
            floor.sharp(self.w.tick + ticks[0] + t).any(|(b, radius)| b.distance(at) < radius + RADIUS + 0.35)
        })
    }

    /// 낮은 것과 틈을 뛰어넘고 위험한 것을 기다리며 `goal`로 간다.
    pub(crate) fn go(&self, x: f32, y: f32, z: f32) -> Input {
        let (level, p) = (&self.w.level, self.p);
        let goal = Vec3::new(x, y, z);
        let way = (goal - p.pos).with_y(0.0);
        let dir = way.normalize_or_zero();
        let feet = self.feet();
        let edge = level.ground_below(p.pos + dir * (0.6 + p.speed() * 0.04)).is_none_or(|g| g.dist > RADIUS + 1.2);
        let hit = |up: f32, ahead: f32| level.blocks.iter().any(|b| !matches!(b.look, Look::Ball(_)) && b.push_out(feet + Vec3::Y * up + dir * ahead, 0.25).is_some());
        let knee = hit(0.4, 0.7 + p.speed() * 0.12) && !hit(3.3, 0.7 + p.speed() * 0.12);
        let rise = y > feet.y + 0.4 && way.length() < 4.4;
        let foe = level.enemies.iter().any(|e| e.alive && (e.pos.y - p.pos.y).abs() < 1.0 && {
            let to = (e.pos - p.pos).with_y(0.0);
            to.length() < 3.4 && to.normalize_or_zero().dot(dir) > 0.8
        });
        let run = dir * RUN_SPEED;
        if p.ground.is_some() && way.length() > 2.0 && self.struck(p.pos, run, [0, 40], false) {
            // 달려오는 톱니는 코앞에서 뛰어넘고, 그럴 수 없으면 기다린다.
            let fast = p.vel.dot(dir) > 7.0;
            if fast && !self.struck(p.pos, dir * 11.0, [0, 54], true) {
                return Input { jump: self.hop(self.struck(p.pos, run, [0, 16], false)), ..self.walk(goal) };
            }
            if !self.struck(p.pos, run, [0, 22], false) {
                return self.walk(goal);
            }
            // 가만히 있어도 맞을 자리면 물러선다.
            let back = self.struck(p.pos, Vec3::ZERO, [0, 40], false);
            return if back { self.walk(p.pos - dir * 3.0) } else { Input::default() };
        }
        Input { jump: self.hop(edge || knee || rise || foe), ..self.walk(goal) }
    }

    /// `edge`의 `z`에서 `goal` 쪽으로 힘껏 달려 뛴다. 앞의 `room`보다 달릴 자리가 모자라면 물러선다.
    pub(crate) fn leap(&self, [edge, z, room]: [f32; 3], goal: Vec3) -> Input {
        let p = self.p;
        let dir = Vec3::X * (goal.x - edge).signum();
        let left = (Vec3::X * edge - p.pos).dot(dir);
        let speed = p.vel.dot(dir);
        if p.ground.is_none() || left < -0.6 {
            return Input { jump: self.hop(false), ..self.walk(goal) };
        }
        let line = Vec3::new(edge, p.pos.y, z);
        if left < room && speed < (14.0 * (room - left)).sqrt() || left < 3.0 && speed < 1.0 {
            return self.walk(line - dir * 9.0);
        }
        // 뛰어 있는 동안 등불에 닿을 때면 달리지 않고 기다린다.
        let soon = if speed > 6.0 { (left / 11.0 * 60.0) as u32 } else { 66 };
        if left > 5.0 && self.struck(line, dir * 11.5, [soon, soon + 48], true) {
            return self.walk(line - dir * 8.0);
        }
        Input { jump: self.hop(left < 0.5), ..self.walk(line + dir * 6.0) }
    }

    /// 두 거친 면 사이를 오른다. 처음에는 `first` 쪽으로 뛴다.
    pub(crate) fn climb(&self, first: f32) -> Input {
        let p = self.p;
        let way = if p.vel.x.abs() > 0.5 { p.vel.x.signum() } else { p.wall.map_or(first, |(n, _)| n.x) };
        // 바로 위를 지나는 것이 있으면 벽에 붙어 미끄러지며 기다린다.
        let wait = self.struck(p.pos, Vec3::new(way * 6.0, 6.0, 0.0), [0, 24], false) && !self.struck(p.pos, Vec3::NEG_Y * 3.0, [0, 24], false);
        let jump = if p.wall.is_some() || p.ground.is_some() { !p.held.jump && !wait } else { p.vel.y > 0.0 };
        let stick = p.wall.filter(|_| wait).map_or(way, |(n, _)| -n.x);
        // 스틱을 기울인 채 구역을 넘으면 위쪽이 아직 예전 방향이다.
        let camera = self.w.cameras[self.i];
        Input { stick: Vec2::new(camera.right().x, camera.heading.x) * stick, jump, ..Default::default() }
    }

    /// 이 스킬을 쓸 사람인지. 혼자면 짝의 것도 쓴다.
    pub(crate) fn casts(&self, spell: Spell) -> bool {
        self.w.covers(self.i) || Spell::of(spell.element(), self.i) == spell
    }

    /// 이 스킬의 원소로 바꾸는 버튼. 배우기 전에 눌렀으면 놓았다가 다시 누른다.
    fn pick(&self, spell: Spell) -> Option<Element> {
        let element = Some(spell.element());
        element.filter(|_| self.w.element(self.i) != element && self.p.held.pick != element)
    }

    /// 원소를 고르고 `now`면 스킬을 쓴다. 물줄기는 누르고 있는다.
    pub(crate) fn cast(&self, spell: Spell, now: bool) -> Input {
        let (own, held) = (Spell::of(spell.element(), self.i) == spell, self.p.held);
        let ready = now && self.w.element(self.i) == Some(spell.element());
        let press = |before: bool| ready && (spell == Spell::Jet || self.p.spell_wait == 0 && !before);
        Input { pick: self.pick(spell), spell: own && press(held.spell), other: !own && press(held.other), ..Default::default() }
    }

    /// `stand`에 서서 `dir`를 보고 스킬을 쓴다.
    pub(crate) fn stance(&self, stand: Vec3, dir: Vec3, spell: Spell) -> Input {
        let off = (stand - self.p.pos).with_y(0.0);
        let turned = self.p.facing.dot(dir) > 0.99;
        let aside = off - dir * off.dot(dir);
        if off.length() > 0.7 || aside.length() > 0.35 {
            return Input { pick: self.pick(spell), ..self.go(stand.x, stand.y, stand.z) };
        }
        // 걸어야 돌아서므로, 지나쳤으면 물러섰다가 앞으로 걷는다.
        let step = if turned { 0.0 } else if off.dot(dir) < -0.15 && self.p.vel.dot(dir) < 0.05 { -1.0 } else { 2.0 };
        let stick = self.walk(self.p.pos + dir * step).stick;
        Input { stick, ..self.cast(spell, turned && self.p.ground.is_some()) }
    }

    /// `at` 가까이에 선 회오리의 가운데. 곧 사라질 것은 세지 않는다.
    pub(crate) fn whirl(&self, at: Vec3) -> Option<Vec3> {
        let whirl = self.w.level.floor.as_ref()?.spells.whirl.as_ref()?;
        (whirl.wind.pos.distance(at) < 1.2 && whirl.until > self.w.tick + 50).then_some(whirl.wind.pos)
    }

    /// `at`에 회오리를 세워 타고 `dir`쪽의 턱으로 오른다.
    #[cfg(test)]
    pub(crate) fn hoist(&self, at: Vec3, dir: Vec3) -> Input {
        if self.p.ground.is_none() && (self.p.pos - at).with_y(0.0).length() < 3.0 || self.whirl(at).is_some() {
            let aside = (self.p.pos - at).with_y(0.0);
            // 회오리에 들 때까지는 가운데로 간다.
            let inside = (aside - dir * aside.dot(dir)).length() < 1.0 && aside.dot(dir) > -1.4;
            return Input { jump: false, ..self.walk(if inside { self.p.pos + dir * 5.0 } else { at }) };
        }
        let stand = at - dir * 2.5;
        if self.casts(Spell::Whirl) { self.stance(stand, dir, Spell::Whirl) } else { self.go(stand.x - dir.x, stand.y, stand.z + self.lane) }
    }

    pub(crate) fn open(&self, group: usize) -> bool {
        self.w.level.gates.iter().any(|g| g.group == group && g.t >= 1.0)
    }

    /// x의 두 값 사이에 잠든 공.
    pub(crate) fn ball(&self, [west, east]: [f32; 2]) -> Option<Vec3> {
        let here = |at: &Vec3| (west..east).contains(&at.x) && (at.y - self.p.pos.y).abs() < 8.0;
        self.w.level.enemies.iter().filter(|e| e.ball.is_some()).map(|e| e.pos).find(here)
    }

    pub(crate) fn on_ball(&self, p: &Player) -> bool {
        p.ground.is_some() && self.w.level.enemies.iter().any(|e| e.ball.as_ref().is_some_and(|b| self.w.level.blocks[b.block].holds(p.pos)))
    }

    /// `stand`에 서서 x의 두 값 사이에 있는 적을 재운다.
    pub(crate) fn wrap(&self, stand: Vec3, [west, east]: [f32; 2]) -> Input {
        let p = self.p;
        let Some(e) = self.w.level.enemies.iter().find(|e| e.alive && (west..east).contains(&e.pos.x) && (e.pos.y - p.pos.y).abs() < 6.0) else {
            return self.go(stand.x, stand.y, stand.z);
        };
        if (stand - p.pos).with_y(0.0).length() > 1.2 {
            return self.go(stand.x, stand.y, stand.z);
        }
        let to = (e.pos - p.pos).with_y(0.0).normalize_or_zero();
        let turned = p.facing.dot(to) > 0.8;
        Input { attack: turned, ..self.walk(p.pos + to * if turned { 0.0 } else { 0.6 }) }
    }

    /// 공 위로 뛰어오른다.
    pub(crate) fn mount(&self, ball: Vec3) -> Input {
        let p = self.p;
        let way = (ball - p.pos).with_y(0.0);
        let above = p.pos.y > ball.y + BALL_RADIUS + RADIUS || way.length() > 1.6;
        let jump = self.hop(way.length() < 2.6);
        // 바로 옆이면 조금 물러섰다가 뛴다.
        if p.ground.is_some() && way.length() < 1.5 {
            return self.walk(p.pos - way.normalize_or(Vec3::X) * 3.0);
        }
        Input { jump, ..if above { self.walk(ball) } else { Input::default() } }
    }

    /// 공에 함께 올라타 `end`까지 굴러가서 뛰어내린다. 공은 `shore`를 넘기 전에 탄다. `lane`은 달릴 z.
    pub(crate) fn ride(&self, nest: [f32; 2], stand: Vec3, [shore, end]: [f32; 2], lane: f32) -> Input {
        let p = self.p;
        let dir = Vec3::X * (end - shore).signum();
        let past = |x: f32| (p.pos - Vec3::X * x).dot(dir) > 0.0;
        if p.ride.is_some() || past(shore) {
            let goal = Vec3::new(p.pos.x + dir.x * 10.0, p.pos.y, lane);
            return Input { jump: self.hop(past(end)), ..self.walk(goal) };
        }
        let mate = self.w.players[1 - self.i].as_ref().filter(|m| m.pos.distance(p.pos) < 16.0 && (shore - m.pos.x) * dir.x > 0.0);
        if self.on_ball(p) {
            // 가는 쪽을 보고 서서 동료를 기다린다.
            let ready = (self.i == 0 || mate.is_none()) && mate.is_none_or(|m| self.on_ball(m));
            let turned = p.facing.dot(dir) > 0.95;
            let input = self.walk(p.pos + dir * if turned { 0.0 } else { 0.5 });
            return Input { special: ready && turned && !p.held.special, ..input };
        }
        match self.ball(nest) {
            Some(ball) => self.mount(ball),
            None => self.wrap(stand, nest),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camera::View;
    use crate::level::EnemyKind;
    use crate::rpg::{Event, Skill};
    use crate::shop::Way;
    use crate::castle::{Place, WALL_HEIGHT};
    use crate::{Choice, DASH_COOLDOWN, KICK_LOCK, NOTICE_TICKS, Player};

    /// 능력마다 규칙을 시험하는 방 셋.
    /// 방마다 서쪽과 동쪽 끝, 그리고 남북 끝.
    const YARD: [[f32; 2]; 3] = [[-6.0, 90.0], [132.0, 166.0], [208.0, 262.0]];
    /// 갱의 두 거친 면과 올라설 턱의 높이.
    const SHAFT: [f32; 2] = [15.4, 20.0];
    const CLIFF: f32 = 12.0;
    /// 공을 내주는 둥지와, 그 공을 타고 건너는 가시 이랑.
    const NEST: f32 = 38.0;
    const THORNS: [f32; 2] = [48.0, 74.0];
    /// 셋째 방의 높은 단 사이. 밑에 바람 그물이 있다.
    const GAP: [f32; 2] = [222.0, 229.0];
    const LAST: f32 = 256.0;
    const DEEP: [f32; 2] = [-7.0, 7.0];

    /// 여러 단을 쌓는 층의 규칙을 따르는 긴 방 하나.
    fn shell(edges: &[f32], pits: &[[f32; 2]], exit: f32) -> Level {
        let mut l = Level::shell(Place::Roof, edges, pits, exit);
        l.floor_mut().tall = true;
        l
    }

    fn yard() -> Level {
        let mut l = Level::rooms(Place::Well, &YARD, LAST);
        let v = Vec3::new;
        let [first, maze, high] = YARD;
        // 카메라가 서는 쪽은 낮은 울타리만 둔다.
        l.chamber(first, DEEP, [WALL_HEIGHT, WALL_HEIGHT, WALL_HEIGHT, 0.8]);
        l.chamber(maze, DEEP, [3.0, 3.0, 3.0, 0.8]);
        l.chamber(high, DEEP, [0.8, WALL_HEIGHT, WALL_HEIGHT, 0.8]);

        // 서쪽 벽은 밑이 트여 있어 걸어 들어간다.
        l.wall(v(SHAFT[0] - 1.0, 3.0, -7.0), v(SHAFT[0], CLIFF, 7.0), Look::Prop);
        l.wall(v(SHAFT[1], 0.0, -7.0), v(30.0, CLIFF, 7.0), Look::Prop);
        l.rough(SHAFT[0], 1.0, [3.0, CLIFF], DEEP);
        l.rough(SHAFT[1], -1.0, [0.0, CLIFF], DEEP);
        l.add_nest(EnemyKind::Chaser, v(NEST, 0.6, 0.0), Vec3::Z);
        l.bramble(THORNS, DEEP, 0.0);
        l.floor_mut().camps = vec![v(2.0, 0.0, 3.0)];

        // 위에서 보는 방. 표적을 맞혀야 다음 문이 열린다.
        l.wall(v(142.0, 0.0, -7.0), v(143.0, 2.5, 3.0), Look::Prop);
        l.wall(v(150.0, 0.0, -3.0), v(151.0, 2.5, 7.0), Look::Prop);
        l.switch(SwitchKind::Target, 0, v(160.0, 1.2, -4.0));

        l.wall(v(high[0], 0.0, -7.0), v(GAP[0], CLIFF, 7.0), Look::Prop);
        l.wall(v(GAP[1], 0.0, -7.0), v(238.0, CLIFF, 7.0), Look::Prop);
        l.net(GAP, DEEP, 7.0);

        l.passage([(v(88.0, 0.0, 0.0), Vec3::NEG_X), (v(134.0, 0.0, 0.0), Vec3::X)], Some(Skill::WallKick), None);
        l.passage([(v(164.0, 0.0, 0.0), Vec3::NEG_X), (v(212.0, CLIFF, -5.5), Vec3::Z)], None, Some(0));

        let mut zone = |[west, east]: [f32; 2], view| l.zone(v(west, -20.0, DEEP[0]), v(east, 60.0, DEEP[1]), view);
        zone([first[0], 12.0], View::follow(Vec3::NEG_Z));
        zone([12.0, 37.0], View::side(Vec3::NEG_Z, Vec3::ZERO));
        zone([37.0, first[1]], View::follow(Vec3::X));
        zone(maze, View::top(Vec3::NEG_Z));
        zone([high[0], 242.0], View::follow(Vec3::X));
        zone([242.0, high[1]], View::fixed(v(251.0, 7.0, 15.0), v(251.0, 1.0, 0.0)));
        l
    }

    /// 갱을 오르고, 공을 타고, 문 둘을 지나 출구까지 간다.
    fn yard_bot(w: &World, i: usize) -> Input {
        let (Some(p), Some(floor)) = (&w.players[i], &w.level.floor) else { return Input::default() };
        let side = if i == 0 { -1.0 } else { 1.0 };
        let to = |x: f32, z: f32| walk(w, i, Vec3::new(x, 0.0, z));
        match floor.room(p.pos) {
            0 if p.pos.x < SHAFT[0] + 0.4 => Input { stick: to(18.0, side), ..Default::default() },
            0 if p.pos.y > CLIFF + 0.4 || p.pos.x > SHAFT[1] => ride(w, i, NEST, THORNS[0] - 2.0, 88.0),
            0 => {
                let jump = if p.wall.is_some() || p.ground.is_some() { !p.held.jump } else { p.vel.y > 0.0 };
                Input { stick: Vec2::X * if p.vel.x < 0.0 { -1.0 } else { 1.0 }, jump, ..Default::default() }
            }
            1 => {
                let unlit = !w.level.group_on(0, w.tick);
                let stick = match p.pos.x {
                    ..144.0 => to(144.5, 5.0),
                    ..152.0 => to(152.5, -5.0),
                    // 표적을 바라보고 다가간다.
                    ..157.0 if unlit => to(157.5, -4.0),
                    _ => to(164.0, side),
                };
                Input { stick, attack: unlit && p.pos.x > 152.0, ..Default::default() }
            }
            _ => {
                let edge = p.pos.y > CLIFF && (GAP[0] - 2.0..GAP[0] + 1.0).contains(&p.pos.x);
                Input { stick: to(LAST + 2.0, side), jump: edge && p.ground.is_some() || p.ground.is_none() && p.vel.y > 0.0, ..Default::default() }
            }
        }
    }

    /// `nest`의 적을 재우고, 다 함께 올라타 `goal`까지 굴러간다. 공은 `shore`를 넘기 전에 탄다.
    fn ride(w: &World, i: usize, nest: f32, shore: f32, goal: f32) -> Input {
        let Some(p) = &w.players[i] else { return Input::default() };
        let to = |x: f32| walk(w, i, Vec3::new(x, 0.0, if i == 0 { -1.0 } else { 1.0 }));
        let on = |p: &Player| p.ground.is_some() && w.level.enemies.iter().any(|e| e.ball.as_ref().is_some_and(|b| w.level.blocks[b.block].holds(p.pos)));
        if p.ride.is_some() || p.pos.x > shore {
            return Input { stick: to(goal), ..Default::default() };
        }
        if on(p) {
            // 동쪽을 보고 서서 동료를 기다린다.
            let ready = i == 0 || w.solo();
            let together = w.players.iter().flatten().all(on);
            let stick = if p.facing.x < 0.95 { Vec2::X * 0.3 } else { Vec2::ZERO };
            return Input { stick, special: ready && together && stick == Vec2::ZERO && !p.held.special, ..Default::default() };
        }
        let Some(ball) = w.level.enemies.iter().find(|e| e.ball.is_some()).map(|e| e.pos) else {
            // 적이 나오기를 기다렸다가 물러서서 쏜다.
            let near = p.pos.y < 1.0 && p.facing.x > 0.9;
            return Input { stick: to(nest - 6.5), attack: near && w.level.enemies.iter().any(|e| e.alive), ..Default::default() };
        };
        let way = (ball - p.pos).with_y(0.0);
        let jump = if p.ground.is_some() { way.length() < 2.6 } else { p.vel.y > 0.0 };
        let above = p.pos.y > ball.y + BALL_RADIUS + RADIUS || way.length() > 1.6;
        Input { stick: if above { walk(w, i, ball) } else { Vec2::ZERO }, jump, ..Default::default() }
    }

    const IDLE: Input = Input::IDLE;

    fn world(level: Level, players: usize, skills: &[Skill]) -> World {
        let mut w = World::new(level);
        w.party.skills = skills.into();
        (0..players).for_each(|i| w.join(i));
        w.step([IDLE; 2]);
        w
    }

    fn player_active(w: &World, i: usize) -> bool {
        w.players[i].as_ref().is_some_and(Player::active)
    }

    fn put(w: &mut World, i: usize, feet: Vec3) {
        w.players[i].as_mut().unwrap().pos = feet + Vec3::Y * RADIUS;
        w.step([IDLE; 2]);
    }

    fn player(w: &World, i: usize) -> &Player {
        w.players[i].as_ref().unwrap()
    }

    /// 40초 동안 갱에서 닿은 가장 높은 발밑과, 출구에 닿았으면 걸린 틱.
    fn climb(level: Level, players: usize, skills: &[Skill]) -> (f32, Option<u32>) {
        let mut w = world(level, players, skills);
        let mut top = 0.0f32;
        let mut finished = None;
        while w.time() < 60 * 40 && finished.is_none() {
            w.step([0, 1].map(|i| if player_active(&w, i) { yard_bot(&w, i) } else { IDLE }));
            // 새 층의 문은 층마다 여는 법이 달라, 문 앞에 서면 시험이 연다.
            let floor = w.level.floor.as_ref().unwrap();
            let door = floor.passages.iter().position(|d| w.passable(d) && w.players.iter().flatten().any(|p| p.active() && p.ground.is_some() && p.pos.distance(d.ends[0].0) < 2.0));
            if let Some(n) = door.filter(|_| w.curtain().is_none()) {
                w.go(Way::Passage(n, 1), player(&w, 0).pos, Vec3::X);
            }
            top = w.players.iter().flatten().fold(top, |top, p| top.max(p.pos.y - RADIUS));
            finished = w.players.iter().flatten().all(|p| p.active() && p.pos.x >= LAST).then(|| w.time());
        }
        (top, finished)
    }

    #[test]
    fn shaft_needs_the_wall_kick_and_rough_walls() {
        for players in [1, 2] {
            let (top, finished) = climb(yard(), players, &[Skill::WallKick]);
            assert!(top > CLIFF && finished.is_some(), "{players}인 {top}");
            println!("{players}인 갱 {:.1}초", finished.unwrap() as f32 / 60.0);
        }
        // 못 배웠으면 모든 것을 다 가져도 못 오른다.
        let others = [Skill::DoubleJump, Skill::Beast, Skill::Hook, Skill::Dash, Skill::Pound];
        let (top, finished) = climb(yard(), 2, &others);
        assert!(top < 7.0 && finished.is_none(), "{top}");
        // 매끈한 벽에서는 배웠어도 안 된다.
        let mut smooth = yard();
        smooth.blocks.iter_mut().filter(|b| b.look == Look::Rough).for_each(|b| b.look = Look::Prop);
        let (top, finished) = climb(smooth, 1, &[Skill::WallKick]);
        assert!(top < 3.5 && finished.is_none(), "{top}");
    }

    /// 매끈한 턱은 벽차기를 배워도 전과 같은 높이까지만 열린다.
    #[test]
    fn smooth_gates_hold_against_the_wall_kick() {
        for (gate, skills) in [(3.7, &[Skill::WallKick][..]), (7.0, &[Skill::WallKick, Skill::DoubleJump, Skill::Dash])] {
            for second in (6..60).step_by(4) {
                for third in (second + 4..76).step_by(6) {
                    let mut l = shell(&[-6.0, 50.0], &[], 46.0);
                    l.wall(Vec3::new(10.0, 0.0, -7.0), Vec3::new(20.0, gate, 7.0), Look::Prop);
                    // 옆면이 아닌 곳이 거친 판도 도움이 되지 않는다.
                    l.wall(Vec3::new(9.0, 0.0, -0.1), Vec3::new(10.0, gate, 0.1), Look::Rough);
                    let mut w = world(l, 1, skills);
                    put(&mut w, 0, Vec3::new(7.5, 0.0, 0.0));
                    for t in 0..100 {
                        let jump = t != second && t != third;
                        w.step([Input { stick: Vec2::X, jump, dash: t == third, ..IDLE }, IDLE]);
                        let p = player(&w, 0);
                        assert!(p.ground.is_none() || p.pos.y < 1.0, "{gate}m 턱에 올라섰다: {second} {third}");
                    }
                }
            }
        }
    }

    #[test]
    fn only_the_wide_faces_are_rough() {
        let mut l = shell(&[-6.0, 50.0], &[], 46.0);
        l.rough(10.0, -1.0, [2.0, 8.0], [-2.0, 2.0]);
        for (at, rough) in [
            (Vec3::new(9.45, 5.0, 0.0), Some(true)),
            (Vec3::new(10.75, 5.0, 0.0), Some(true)),
            // 남쪽 옆면, 모서리, 윗면, 그리고 0.1m보다 먼 곳
            (Vec3::new(10.1, 5.0, 2.55), Some(false)),
            (Vec3::new(9.7, 5.0, 2.4), Some(false)),
            (Vec3::new(10.1, 8.55, 0.0), None),
            (Vec3::new(9.35, 5.0, 0.0), None),
        ] {
            assert_eq!(l.wall_beside(at).map(|w| w.1), rough, "{at}");
        }
    }

    #[test]
    fn kick_locks_the_stick_and_refills_nothing() {
        let mut w = world(yard(), 1, &[Skill::WallKick, Skill::DoubleJump, Skill::Dash]);
        let toward = Input { stick: Vec2::X, ..IDLE };
        put(&mut w, 0, Vec3::new(19.4, 6.0, 0.0));
        let p = w.players[0].as_mut().unwrap();
        (p.air_jump, p.dash_ready) = (false, false);
        // 벽 쪽으로 기울이면 천천히 미끄러진다.
        (0..40).for_each(|_| w.step([toward, IDLE]));
        assert_eq!(player(&w, 0).sliding, Some(Vec3::NEG_X));
        assert!((player(&w, 0).vel.y + 3.0).abs() < 0.01);
        w.step([Input { jump: true, ..toward }, IDLE]);
        for _ in 1..KICK_LOCK {
            assert!(player(&w, 0).kicking() && (player(&w, 0).vel.x + 6.0).abs() < 0.01, "{}", player(&w, 0).vel);
            w.step([Input { jump: true, ..toward }, IDLE]);
        }
        (0..3).for_each(|_| w.step([Input { jump: true, ..toward }, IDLE]));
        let p = player(&w, 0);
        assert!(!p.kicking() && p.kick > 0 && p.vel.x > -6.0);
        assert!(!p.air_jump && !p.dash_ready && p.sliding.is_none());
        // 스틱을 놓고 차면 멀리 뛴다.
        let p = w.players[0].as_mut().unwrap();
        p.let_go();
        p.vel = Vec3::ZERO;
        put(&mut w, 0, Vec3::new(19.45, 6.0, 0.0));
        w.step([Input { jump: true, ..IDLE }, IDLE]);
        assert!((player(&w, 0).vel.x + 9.0).abs() < 0.01, "{}", player(&w, 0).vel);
    }

    #[test]
    fn locked_buttons_answer_once_and_do_nothing() {
        let heard = |w: &World, event| w.notices.iter().filter(|n| n.event == event && n.tick == w.tick).count();
        let buttons = [Input { roll: true, ..IDLE }, Input { dash: true, ..IDLE }, Input { special: true, ..IDLE }, Input { jump: true, ..IDLE }];
        for (i, input) in (0..2).flat_map(|i| buttons.map(|b| (i, b))) {
            for (skills, times) in [(&[][..], 1), (&[Skill::DoubleJump, Skill::Beast, Skill::Dash, Skill::Pound], 0)] {
                let mut w = world(yard(), 2, skills);
                put(&mut w, i, Vec3::new(5.0, 6.0, 0.0));
                let (mut answers, mut acted) = (0, false);
                // 떠 있는 0.6초 동안 버튼을 연달아 누른다.
                for t in 0..36 {
                    let mut inputs = [IDLE; 2];
                    inputs[i] = if t % 12 < 6 { input } else { IDLE };
                    w.step(inputs);
                    let missing = if input.dash { Skill::Dash } else if input.jump { Skill::DoubleJump } else if input.special && i == 0 { Skill::Pound } else { Skill::Beast };
                    answers += heard(&w, Event::Locked(missing));
                    let p = player(&w, i);
                    acted |= p.rolling || p.dash > 0 || p.pounding || p.gliding || p.flip > 0;
                }
                assert_eq!((answers, acted), (times, times == 0), "{i} {input:?}");
            }
        }
        // 매끈한 벽을 차려 하면 마른 소리만 난다.
        let mut w = world(yard(), 1, &[Skill::WallKick]);
        put(&mut w, 0, Vec3::new(30.5, 6.0, 0.0));
        let mut dry = 0;
        for t in 0..20 {
            w.step([Input { jump: t % 8 < 4, ..IDLE }, IDLE]);
            dry += heard(&w, Event::Slip);
            assert!(!w.notices.iter().any(|n| matches!(n.event, Event::Locked(_))));
        }
        assert_eq!(dry, 1);
        assert!(player(&w, 0).kick == 0 && NOTICE_TICKS > DASH_COOLDOWN);
    }

    /// 높은 단에서 떨어지거나 들어와도 맨 아래로 내려가지 않는다.
    #[test]
    fn tall_rooms_keep_you_on_your_own_floor() {
        let high = Vec3::new(25.0, CLIFF, 0.0);
        let mut w = world(yard(), 1, &[]);
        put(&mut w, 0, high);
        w.join(1);
        w.step([IDLE; 2]);
        let mate = player(&w, 1);
        assert!(mate.ground.is_some() && (0.5..2.0).contains(&mate.pos.distance(player(&w, 0).pos)), "{}", mate.pos);
        w.players[1].as_mut().unwrap().pos.y = -20.0;
        (0..crate::BUBBLE_TICKS + 30).for_each(|_| w.step([IDLE; 2]));
        assert!(player(&w, 1).active() && player(&w, 1).pos.y > CLIFF);
        // 멀리 떨어져도 끌려오지 않는다.
        let mut l = shell(&[-6.0, 150.0], &[], 146.0);
        l.floor_mut().camps = vec![Vec3::ZERO];
        let mut w = world(l, 2, &[]);
        put(&mut w, 0, Vec3::new(140.0, 0.0, 0.0));
        (0..60).for_each(|_| w.step([IDLE; 2]));
        assert!(player(&w, 1).active() && player(&w, 1).pos.x < 10.0);
    }

    #[test]
    fn nobody_aims_through_a_floor() {
        for (deck, hit) in [(false, true), (true, false)] {
            // 겨누기와 따라가는 방울을 함께 본다.
            for weapon in [0, crate::rpg::STAR] {
                let mut l = shell(&[-6.0, 50.0], &[], 46.0);
                if deck {
                    l.slab(Vec3::new(20.0, 5.0, 0.0), Vec2::new(14.0, 14.0), Look::Prop);
                }
                l.add_enemy(EnemyKind::Chaser, Vec3::new(20.0, 5.6, 0.0), Vec3::X);
                let mut w = world(l, 1, &[]);
                w.heroes[0].weapon = weapon;
                put(&mut w, 0, Vec3::new(14.5, 0.0, 0.0));
                w.players[0].as_mut().unwrap().facing = Vec3::X;
                w.step([Input { attack: true, ..IDLE }, IDLE]);
                assert_eq!(w.shots[0].vel.y > 1.0, hit, "{weapon}");
                (0..20).for_each(|_| w.step([IDLE; 2]));
                assert!(hit || w.shots.iter().all(|s| s.vel.y.abs() < 0.1), "{weapon}");
            }
        }
    }

    /// 문 하나로 이어진 두 방. 발판은 0번 스위치다. 문을 두드리는 것은 옛 층의 규칙이라 정원의 이름을 쓴다.
    fn doors(skill: Option<Skill>, group: Option<usize>) -> Level {
        let mut l = Level::rooms(Place::Garden, &[[0.0, 40.0], [82.0, 120.0]], 118.0);
        l.chamber([0.0, 40.0], DEEP, [3.0; 4]);
        l.chamber([82.0, 120.0], DEEP, [3.0; 4]);
        l.switch(SwitchKind::Plate, 0, Vec3::new(20.0, 0.0, 0.0));
        l.passage([(Vec3::new(38.0, 0.0, 0.0), Vec3::NEG_X), (Vec3::new(84.0, 0.0, 0.0), Vec3::X)], skill, group);
        l
    }

    fn knock(w: &mut World, i: usize) {
        let mut inputs = [IDLE; 2];
        inputs[i].special = true;
        w.step(inputs);
    }

    #[test]
    fn door_takes_both_wherever_the_partner_is() {
        for (i, bubble) in [(0, false), (1, false), (0, true)] {
            let mut w = world(doors(None, None), 2, &[]);
            put(&mut w, i, Vec3::new(37.0, 0.0, 1.0));
            put(&mut w, 1 - i, Vec3::new(3.0, 5.0, -4.0));
            if bubble {
                w.players[1 - i].as_mut().unwrap().enter_bubble();
            }
            knock(&mut w, i);
            let tick = w.tick;
            let mut dark = false;
            for t in 1..=crate::shop::ROOM.done {
                assert!(w.paused(), "{t}");
                let room = w.room().unwrap();
                assert!(room == 0 || dark, "밝을 때 옮겨졌다");
                w.step([IDLE; 2]);
                dark |= w.curtain().is_some_and(|c| c.covers());
            }
            assert!(!w.paused() && w.curtain().is_none() && w.tick == tick);
            assert_eq!(w.room(), Some(1));
            run(&mut w, 200);
            for n in 0..2 {
                let p = player(&w, n);
                assert!(p.active() && p.ground.is_some() && p.pos.distance(Vec3::new(85.2, 0.5, 0.0)) < 1.0, "{n} {}", p.pos);
            }
            assert_eq!((w.falls, w.faints), (0, 0));
            // 같은 문으로 돌아온다.
            knock(&mut w, 1 - i);
            run(&mut w, crate::shop::ROOM.done);
            assert_eq!(w.room(), Some(0));
        }
    }

    #[test]
    fn doors_wait_for_a_skill_or_a_switch() {
        let near = Vec3::new(37.0, 0.0, 0.0);
        for (skills, open) in [(&[][..], false), (&[Skill::Dash], false), (&[Skill::WallKick], true)] {
            let mut w = world(doors(Some(Skill::WallKick), None), 1, skills);
            put(&mut w, 0, near);
            knock(&mut w, 0);
            assert_eq!(w.paused(), open);
        }
        // 동료가 발판에서 끌려와도 한 번 지난 문은 닫히지 않는다.
        let mut w = world(doors(None, Some(0)), 2, &[]);
        put(&mut w, 0, near);
        knock(&mut w, 0);
        assert!(!w.paused());
        put(&mut w, 1, Vec3::new(20.0, 0.0, 0.0));
        run(&mut w, 30);
        knock(&mut w, 0);
        assert!(w.paused());
        run(&mut w, 200);
        assert!(w.room() == Some(1) && !w.level.group_on(0, w.tick));
        knock(&mut w, 0);
        run(&mut w, crate::shop::ROOM.done);
        assert_eq!(w.room(), Some(0));
    }

    fn run(w: &mut World, ticks: u32) {
        (0..ticks).for_each(|_| w.step([IDLE; 2]));
    }

    /// 그물이 받는 세 조건을 하나씩 어긴다.
    #[test]
    fn nets_catch_only_those_who_fall_from_above() {
        // 선 높이, 뛰어드는 자리의 바닥 높이, 활공하는지, 붙잡히는지
        for (from, below, glide, caught) in [
            (12.0, 0.0, false, true),
            (12.0, 2.0, false, true),
            // 그물 아래 4m 안에 바닥이 있으면 일부러 내려가는 것이다.
            (12.0, 3.5, false, false),
            (12.0, 0.0, true, false),
            // 그물보다 낮은 땅에서 뛰어올라 지났다가 떨어진다.
            (6.0, 0.0, false, false),
        ] {
            let mut l = Level::rooms(Place::Well, &[[0.0, 40.0]], 38.0);
            l.chamber([0.0, 40.0], DEEP, [3.0; 4]);
            l.wall(Vec3::new(0.0, 0.0, -7.0), Vec3::new(10.0, from, 7.0), Look::Prop);
            if below > 0.0 {
                l.wall(Vec3::new(10.0, 0.0, -7.0), Vec3::new(40.0, below, 7.0), Look::Prop);
            }
            l.net([0.0, 40.0], DEEP, 7.0);
            let mut w = world(l, 2, &[Skill::Beast]);
            let start = Vec3::new(8.0, from, 0.0);
            put(&mut w, 1, start);
            w.heroes[1].hp = 40.0;
            let (mut held, mut low) = (false, f32::MAX);
            for t in 0..360 {
                let p = player(&w, 1);
                let fly = Input { stick: Vec2::X, jump: t > 20, special: glide && p.pos.x > 10.5, ..IDLE };
                w.step([IDLE, if held || t < 20 { IDLE } else { fly }]);
                held |= !player(&w, 1).active();
                low = low.min(player(&w, 1).pos.y - RADIUS);
            }
            assert_eq!(held, caught, "{from} {below} {glide}");
            let p = player(&w, 1);
            if caught {
                assert!(low > 6.0 && p.active() && p.pos.distance(start) < 4.0 && p.pos.y > from, "{} {low}", p.pos);
            } else {
                assert!((p.pos.y - RADIUS - below).abs() < 0.1, "{}", p.pos);
            }
            // 떨어진 횟수로 세지 않고, 저절로 줄어든 것 말고는 체력도 그대로다.
            assert!(w.falls == 0 && w.faints == 0 && w.heroes[1].hp > 36.0);
        }
    }

    #[test]
    fn every_door_leads_to_firm_ground_inside_a_zone() {
        let mut w = world(yard(), 2, &[]);
        let floor = w.level.floor_mut().clone();
        for (n, door) in floor.passages.iter().enumerate() {
            for (side, (at, _)) in door.ends.into_iter().enumerate() {
                w.pass(n, side);
                for i in 0..2 {
                    let p = player(&w, i);
                    assert!(w.level.firm(p.pos - Vec3::Y * RADIUS) && w.level.blocks.iter().all(|b| b.push_out(p.pos, RADIUS - 0.01).is_none()), "{n} {side}");
                    assert!(w.cameras[i].zone.is_some(), "{n} {side}");
                }
                let [west, east] = floor.span(floor.room(at));
                assert!((west..east).contains(&at.x));
            }
        }
    }

    #[test]
    fn calm_row_shows_only_where_views_change() {
        for place in crate::castle::FLOORS {
            // 넓은 층은 방마다 시점이 바뀐다.
            let level = Level::of(place);
            let moves = !level.floor.as_ref().unwrap().zones.is_empty();
            assert_eq!(World::new(level).rows().contains(&Choice::Calm), moves, "{place:?}");
        }
        let mut w = world(yard(), 1, &[]);
        w.menu = Some([w.rows().len() - 1; 2]);
        w.step([Input { jump: true, ..IDLE }, IDLE]);
        assert_eq!(w.wishes, [(Choice::Calm, 1)]);
    }

    /// 공의 둥근 모서리에 걸친 발은 그물보다 높지만, 거기로 되돌아오면 그물에 떨어지기를 되풀이한다.
    #[test]
    fn slipping_off_a_ball_never_saves_a_spot_in_the_brambles() {
        for angle in (0..360).step_by(5) {
            for tilt in [0.17, 0.26, 0.4] {
                let mut w = world(yard(), 1, &[]);
                let ball = Vec3::new(61.0, BALL_RADIUS, 0.0);
                w.level.add_enemy(EnemyKind::Chaser, ball, Vec3::Z);
                let n = w.level.enemies.len() - 1;
                w.level.enemies[n].alive = false;
                w.lull(n);
                put(&mut w, 0, ball + Vec3::Y * BALL_RADIUS);
                run(&mut w, 5);
                let stick = Vec2::from_angle((angle as f32).to_radians()) * tilt;
                for _ in 0..90 {
                    w.step([Input { stick, ..IDLE }, IDLE]);
                    let safe = player(&w, 0).safe;
                    assert!(!(THORNS[0]..THORNS[1]).contains(&safe.x), "{angle} {tilt} {safe}");
                }
            }
        }
    }

    /// 화면이 어디를 보든 `x`쪽(동쪽이 +)과 `z`쪽(북쪽이 +)으로 기울인 스틱.
    fn toward(w: &World, i: usize, to: Vec2) -> Vec2 {
        let (to, camera) = (Vec3::new(to.x, 0.0, -to.y), &w.cameras[i]);
        Vec2::new(to.dot(camera.right()), to.dot(camera.heading))
    }

    /// 두 이정표에 따로 선 둘이 불을 서로 빼앗지 않는다.
    #[test]
    fn two_posts_do_not_steal_the_light_from_each_other() {
        let mut w = world(doors(None, None), 2, &[]);
        let camps = vec![Vec3::new(8.0, 0.0, 0.0), Vec3::new(28.0, 0.0, 0.0)];
        w.level.floor_mut().camps.clone_from(&camps);
        put(&mut w, 0, camps[0]);
        put(&mut w, 1, camps[1]);
        let mut lit = 0;
        let mut step = |w: &mut World, inputs| {
            w.step(inputs);
            lit += w.notices.iter().filter(|n| n.event == Event::Saved && n.tick == w.tick).count();
        };
        (0..60).for_each(|_| step(&mut w, [IDLE; 2]));
        assert_eq!(w.level.floor_mut().camp, Some(1));
        // 벗어났다가 돌아오면 다시 켜진다.
        for x in [1.0, -1.0] {
            (0..40).for_each(|_| {
                let stick = toward(&w, 0, Vec2::X * x);
                step(&mut w, [Input { stick, ..IDLE }, IDLE]);
            });
        }
        assert_eq!((w.level.floor_mut().camp, lit), (Some(0), 1));
    }

    #[test]
    fn a_door_knocked_on_the_last_tick_does_not_open_in_the_next_run() {
        let mut w = world(Level::of(Place::Roof), 2, &[]);
        w.go(crate::shop::Way::Passage(0, 1), Vec3::ZERO, Vec3::Z);
        w.enter(Place::Roof);
        run(&mut w, crate::shop::ROOM.done + 5);
        assert_eq!(w.room(), Some(0));
    }
}
