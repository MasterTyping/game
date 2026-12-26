//! 태엽 탑을 끝까지 푸는 자동 입력과, 방마다 할 일.

use glam::Vec3;

use super::halls::*;
use crate::castle::Floor;
use crate::level::Block;
use crate::rooms::Bot;
use crate::rpg::Skill;
use crate::{Input, Player, RADIUS, World};

// 발판의 차례. 방의 순서대로 놓았다.
const YARD_LIFT: usize = 0;
const STONES: [usize; 3] = [1, 2, 3];
const SHAFT_LIFT: usize = 4;
const TOWER_LIFTS: [usize; 2] = [5, 6];
const TEETH: [(usize, usize); 5] = [(4, 10), (5, 11), (10, 12), (13, 13), (14, 14)];
const FERRIES: [usize; 2] = [15, 17];
const BELT_LIFT: usize = 16;
const BELFRY_LIFTS: [usize; 2] = [18, 19];
const CAR: usize = 23;
const GREAT_END: f32 = GREAT[1];

/// 할 일 줄에 적을 다음 목표.
pub(crate) fn goal(w: &World) -> Option<&'static str> {
    let on = |group| w.level.group_on(group, w.tick);
    let open = |group| w.level.gates.iter().any(|g| g.group == group && g.t >= 1.0);
    Some(match w.room()? {
        YARD if on(FRONT) => "문을 지나 톱니 현관으로",
        YARD => "테라스의 종을 치자",
        HALL if on(WHEEL) => "멈춘 톱니바퀴 너머로",
        HALL => "공을 끼워 톱니바퀴를 멈추자",
        SHAFT if w.can(Skill::Hook) => "고리를 걸고 갱 꼭대기로",
        SHAFT => "갱 위의 구슬을 찾자",
        DIAL if on(FACE) => "열두 시의 문으로",
        DIAL => "시계 양쪽의 종을 치자",
        PENDULUM if open(PAIR) => "추의 방을 나가자",
        PENDULUM if open(COG) => "두 발판으로 끝의 문을 열자",
        PENDULUM if on(ACROSS) => "추 사이를 지나 톱니문을 열자",
        PENDULUM => "분동을 밟아 큰 추를 타자",
        ORGEL if on(SONG) => "꼭대기의 문으로",
        ORGEL => "꼭대기의 음을 차례대로 치자",
        BELT => "벨트 맨 위의 문으로",
        BELFRY if on(TOLL) => "비탈을 달려 째깍의 문으로",
        BELFRY => "종탑 꼭대기의 종을 치자",
        STAGE if w.level.floor.as_ref()?.boss.as_ref().is_some_and(|b| b.hp > 0.0 && !b.awake) => "시계판 한가운데로 나가자",
        _ => return None,
    })
}

pub(crate) fn bot(w: &World, i: usize) -> Input {
    let (Some(p), Some(floor)) = (&w.players[i], &w.level.floor) else { return Input::default() };
    // 문은 둘을 함께 옮기므로 한 사람만 누른다. 온 길로 되돌아가지는 않는다.
    let way_on = floor.passage(p.pos).is_some_and(|(n, side)| side == 0 && w.passable(&floor.passages[n]));
    if way_on && p.ground.is_some() && (i == 0 || w.solo()) {
        return Input { special: !p.held.special, ..Default::default() };
    }
    let b = Bot::new(w, i, p);
    let room = floor.room(p.pos);
    let run = Run { floor, room, x: p.pos.x - SPANS[room][0], y: b.feet().y, z: p.pos.z, air: p.ground.is_none(), b };
    match room {
        YARD => run.yard(),
        HALL => run.hall(),
        SHAFT => run.shaft(),
        DIAL => run.dial(),
        PENDULUM => run.pendulum(),
        ORGEL => run.orgel(),
        BELT => run.belt(),
        BELFRY => run.belfry(),
        _ => run.b.walk(Vec3::new(EXIT + 1.0, 0.0, run.b.lane)),
    }
}

/// 한 방을 지나는 자동 입력. 자리와 높이만 보고 정하므로 어느 이정표에서 시작해도 된다.
struct Run<'a> {
    b: Bot<'a>,
    floor: &'a Floor,
    room: usize,
    /// 방의 서쪽 끝에서 잰 자리와 발의 높이.
    x: f32,
    y: f32,
    z: f32,
    air: bool,
}

impl Run<'_> {
    fn p(&self) -> &Player {
        self.b.p
    }

    fn at(&self, x: f32, y: f32, z: f32) -> Vec3 {
        at(self.room, x, y, z)
    }

    /// 내려가기 시작하면 다시 눌러 한 번 더 뛴다. 곧 땅에 닿을 때 누르면 땅에서 뛰자마자 써 버린다.
    fn again(&self, need: bool) -> bool {
        let p = self.p();
        let landing = || self.b.w.level.ground_below(p.pos).is_some_and(|g| g.dist < RADIUS + 0.2 - p.vel.y * 0.12);
        self.air && p.vel.y < 0.0 && need && !p.held.jump && !landing()
    }

    /// 틈과 낮은 턱을 두 번 뛰기까지 써서 넘는다.
    fn go(&self, x: f32, y: f32, z: f32) -> Input {
        self.to(self.at(x, y, z))
    }

    fn to(&self, goal: Vec3) -> Input {
        // 떠 있는 단은 밑에서 뛰면 머리를 부딪치므로, 가장자리 바로 밖에서 다 오른 뒤에 들어간다.
        let stand = self.eave(goal);
        let input = self.b.go(goal.x, goal.y, goal.z);
        let far = (goal - self.p().pos).with_y(0.0).length();
        let deep = self.b.w.level.ground_below(self.p().pos).is_none_or(|g| g.dist > RADIUS + 2.5);
        let need = self.y < goal.y + 0.3 && (far > 1.0 || self.y < goal.y - 0.2) && (deep || goal.y > self.y + 0.5);
        let Some(stand) = stand else { return Input { jump: input.jump || self.again(need), ..input } };
        let close = (stand - self.p().pos).with_y(0.0).length();
        if self.air {
            return Input { jump: self.b.hop(false) || self.again(need), ..self.b.walk(stand) };
        }
        let firm = self.b.w.level.ground_below(stand.with_y(self.p().pos.y)).is_some_and(|g| g.dist < RADIUS + 1.0);
        match (firm, close < 0.7) {
            (true, near) if near || close < 5.0 => Input { jump: self.b.hop(near), ..self.b.walk(stand) },
            _ => input,
        }
    }

    /// `goal`이 머리 위에 떠 있는 단이면, 가장 가까운 가장자리 바로 밖.
    fn eave(&self, goal: Vec3) -> Option<Vec3> {
        let p = self.p().pos;
        let over = |b: &&Block| {
            let (top, from) = (b.center.y + b.half.y, (goal - b.center).abs());
            (top - goal.y).abs() < 0.7 && from.x <= b.half.x && from.z <= b.half.z && self.y < top - 0.1 && top - 2.0 * b.half.y > self.y + 0.3
        };
        let b = self.b.w.level.blocks.iter().find(over)?;
        let out = p - b.center;
        let reach = b.half + Vec3::splat(RADIUS + 0.25);
        let mut at = out;
        if out.x.abs() < reach.x && out.z.abs() < reach.z {
            if reach.x - out.x.abs() < reach.z - out.z.abs() { at.x = reach.x * out.x.signum() } else { at.z = reach.z * out.z.signum() }
        } else {
            at = Vec3::new(out.x.clamp(-reach.x, reach.x), 0.0, out.z.clamp(-reach.z, reach.z));
        }
        Some((b.center + at).with_y(goal.y))
    }

    fn top(&self, mover: usize, later: u32) -> Vec3 {
        self.floor.movers[mover].at(self.b.w.tick + later) + Vec3::Y * 0.35
    }

    /// 승강기가 내려오면 올라타고, `out`의 높이에 이르면 건너간다.
    fn ride(&self, mover: usize, wait: Vec3, out: Vec3) -> Input {
        let (lift, p) = (self.top(mover, 0), self.p());
        let near = (p.pos - lift).with_y(0.0);
        let aboard = near.abs().max_element() < 1.9 && self.y > lift.y - 0.3;
        if self.y > out.y - 0.8 {
            let jump = self.b.hop(self.y < out.y - 0.1) || self.again(self.y < out.y + 0.2);
            Input { jump, ..self.b.walk(out) }
        } else if aboard {
            self.b.walk(lift + Vec3::Z * self.b.lane * 0.7)
        } else if lift.y < wait.y + 1.6 || self.air {
            let close = near.length() < 3.8 && lift.y > self.y + 0.1;
            Input { jump: self.b.hop(close) || self.again(self.y < lift.y + 0.2), ..self.b.walk(lift) }
        } else {
            self.to(wait)
        }
    }

    /// `from`의 가장자리에서 동서로 오가는 발판을 타고 `to`의 가장자리로 건넌다.
    fn ferry(&self, mover: usize, y: f32, [from, to]: [f32; 2]) -> Input {
        let dir = (to - from).signum();
        let boat = |later| self.top(mover, later).x - SPANS[self.room][0];
        let shore = self.at(to + dir * 3.0, y, self.b.lane);
        let near = (to - boat(0)) * dir < 6.5;
        let deck = self.at(boat(6), y, self.b.lane);
        let falling = self.again(self.y < y + 0.6);
        if self.air {
            let past = near && (self.x - boat(0)) * dir > -1.0;
            return Input { jump: self.b.hop(false) || falling, ..self.b.walk(if past { shore } else { deck }) };
        }
        if (self.x - from) * dir > 0.3 {
            return Input { jump: self.b.hop(near), ..self.b.walk(if near { shore } else { deck }) };
        }
        let come = (boat(20) - from) * dir < 6.0;
        let edge = (from - self.x) * dir < 1.0;
        let wait = self.at(from - dir * 1.4, y, self.b.lane);
        if (from - self.x) * dir > 4.0 { self.to(wait) } else { Input { jump: self.b.hop(come && edge), ..self.b.walk(if come { deck } else { wait }) } }
    }

    /// `spot`에 서서 `goal`을 바라보고 `hit`이면 쏜다.
    fn face(&self, goal: Vec3) -> (Input, bool) {
        let p = self.p();
        let to = (goal - p.pos).with_y(0.0).normalize_or_zero();
        let turned = p.facing.dot(to) > 0.96;
        (self.b.walk(p.pos + to * if turned { 0.0 } else { 2.0 }), turned)
    }

    fn shoot(&self, spot: Vec3, bell: Vec3) -> Input {
        if self.air || (spot - self.p().pos).with_y(0.0).length() > 1.4 {
            return self.to(spot);
        }
        let (input, turned) = self.face(bell);
        Input { attack: turned, ..input }
    }

    /// `spot`에 서서 `ring`에 갈고리를 건다.
    fn sling(&self, spot: Vec3, ring: Vec3, now: bool) -> Input {
        let (input, turned) = self.face(ring);
        let (to, dir) = ((spot - self.p().pos).with_y(0.0), (ring - spot).with_y(0.0).normalize());
        // 조금 지나쳐 뒤로 갔다가 고리를 향해 돌아선다.
        let back = to.dot(dir) < if self.p().vel.dot(dir) < -1.0 { 0.3 } else { -0.6 };
        if self.air || to.length() > 1.6 || !turned && back {
            return self.to(spot - dir);
        }
        Input { special: turned && now && !self.p().held.special, ..input }
    }

    /// 고리를 지나 `goal`에 내린다. 멀거나 낮으면 한 번 더 뛴다.
    fn land(&self, goal: Vec3) -> Input {
        let over = (goal - self.p().pos).with_y(0.0).length() < 2.0;
        let need = self.p().hook.is_none() && self.y < goal.y + if over { -0.2 } else { 0.3 };
        Input { jump: self.b.hop(false) || self.again(need), ..self.b.walk(goal) }
    }

    fn yard(&self) -> Input {
        let lane = self.b.lane;
        match self.x {
            45.7.. if self.y > 7.0 => {
                let bell = self.at(61.0, 0.0, -5.5);
                if self.b.on(FRONT) { self.go(67.0, 7.5, lane * 0.3) } else { self.shoot(self.at(57.0, 7.5, -2.0 + lane), bell) }
            }
            ..38.0 => self.go(40.0, 0.0, lane),
            _ => self.ride(YARD_LIFT, self.at(39.6, 0.0, lane), self.at(50.0, 7.5, lane)),
        }
    }

    fn hall(&self) -> Input {
        let lane = self.b.lane;
        let side = if lane == 0.0 { 1.0 } else { lane };
        match self.x {
            ..38.0 => self.go(self.x + 6.0, 0.0, lane),
            ..61.0 => self.go(self.x + 6.0, 0.0, side * 2.4),
            ..151.0 => {
                // 큰 톱니의 빈 쪽으로 공을 튼다.
                let clear = if (97.0..117.0).contains(&self.x) { -4.6 } else { 4.6 };
                let far = |x| self.at(x, 0.0, 0.0).x;
                self.b.ride([far(62.0), far(78.0)], self.at(65.0, 0.0, 0.0), [far(77.5), far(151.0)], clear)
            }
            ..179.5 => {
                let path = STONES.map(|m| (self.top(m, 0), self.top(m, 36)));
                let bank = self.at(181.0, 0.0, lane);
                self.stones(&[path[0], path[1], path[2], (bank, bank)])
            }
            _ if self.b.on(WHEEL) || self.x > 217.0 => {
                // 끼워 둔 공을 돌아간다.
                let far = |x| self.at(x, 0.0, 0.0).x;
                let ball = self.b.ball([far(205.0), far(216.0)]).map_or(1.0, |b| b.z);
                if self.x < 218.0 { self.go(219.0, 0.0, if ball > 0.0 { -4.0 } else { 4.0 } + lane) } else { self.go(226.0, 0.0, lane * 0.4) }
            }
            _ => {
                let far = |x| self.at(x, 0.0, 0.0).x;
                self.b.ride([far(188.0), far(206.0)], self.at(190.5, 0.0, 1.0), [far(205.5), far(230.0)], 0.0)
            }
        }
    }

    /// 구덩이 위의 발판을 차례로 밟는다. `stones`는 (지금 자리, 뛰어서 닿을 때의 자리)이고 끝은 땅이다.
    fn stones(&self, stones: &[(Vec3, Vec3)]) -> Input {
        let p = self.p();
        let Some(next) = stones.iter().position(|(now, _)| now.x - 1.7 > p.pos.x) else { return self.b.walk(stones[stones.len() - 1].0) };
        let (now, soon) = stones[next];
        if self.air {
            // 갓 떠난 발판이 아니라 앞에 있는 발판에 내리고, 모자라면 한 번 더 뛴다.
            let past = if p.vel.y > 0.0 { 0.4 } else { -0.5 };
            let ahead = stones.iter().find(|(at, _)| at.x > p.pos.x + past).map_or((now, soon), |s| *s);
            let over = (ahead.0.x - p.pos.x).abs() < 1.7;
            let short = p.vel.y < 0.0 && !over && p.pos.y < now.y + 1.2;
            return Input { jump: p.vel.y > 0.0 || short, ..self.b.walk(if over { ahead.0 } else { ahead.1 }) };
        }
        let here = if next == 0 { Vec3::new(now.x - 5.0, 0.0, soon.z.clamp(-1.0, 1.0)) } else { stones[next - 1].0 };
        let ready = (soon.z - p.pos.z).abs() < 2.4 && (p.pos.x - here.x).abs() < 1.6;
        Input { jump: ready, ..self.b.walk(if ready { soon } else { here }) }
    }

    fn shaft(&self) -> Input {
        let (x, y) = (self.x, self.y);
        let v = |x, y| self.at(x, y, 0.0);
        let rings: [Vec3; 3] = std::array::from_fn(|n| self.b.w.level.hooks[n].pos);
        let hooked = self.p().hook.is_some();
        match y {
            49.2.. => self.go(20.5, 50.0, self.b.lane * 0.3),
            // 고리에서 승강기로
            33.0.. if x < 23.8 => {
                let lift = self.top(SHAFT_LIFT, 0);
                if y > 48.5 && x < 11.0 { Input { jump: self.b.hop(false) || self.again(y < 50.2), ..self.b.walk(v(15.0, 50.0)) } } else { self.land(lift + Vec3::X * self.b.lane) }
            }
            40.5.. if !hooked => self.sling(v(25.6, 41.0), rings[2], self.top(SHAFT_LIFT, 70).y < 45.0 && self.top(SHAFT_LIFT, 40).y < 46.0),
            _ if hooked => Input::default(),
            22.8.. if x > 46.0 => self.b.climb(1.0),
            22.8.. => self.sling(v(43.6, 23.5), rings[1], true),
            _ if x > 52.8 && (self.air || x > 54.6) => self.b.climb(1.0),
            _ if x > 52.8 && y < 13.0 => self.go(55.7, 0.0, 0.0),
            // 첫 고리에서 튀어 나온 다음
            _ if self.air && y > 17.5 && (17.0..26.0).contains(&x) => self.land(v(28.0, 23.5)),
            13.0.. if !self.b.w.can(Skill::Hook) => self.go(10.0, 14.0, 0.0),
            13.0.. => self.sling(v(10.0, 14.0), rings[0], true),
            _ => self.go(55.7, 0.0, 0.0),
        }
    }

    fn dial(&self) -> Input {
        let p = self.p();
        let (y, stood) = (self.y, p.stood);
        let bells: Vec<_> = self.b.w.level.switches.iter().filter(|s| s.group == FACE).collect();
        let dark = |side: f32| bells[usize::from(side > 0.0)].on_until == 0;
        let mine = if self.b.i == 0 { -1.0 } else { 1.0 };
        // 둘이면 한쪽씩 맡고, 혼자면 제 쪽부터 친 뒤 꼭대기를 넘어간다.
        let side = if !dark(mine) && self.b.w.solo() { -mine } else { mine };
        let here = (self.x - 24.0).signum();
        let go = |side: f32, u: f32, y: f32| self.go(24.0 + side * u, y, self.b.lane * 0.6);
        let ring = |side: f32| self.at(24.0 + side * 12.0, 22.0, 0.0);
        let bell = |side: f32| bells[usize::from(side > 0.0)].pos;
        if p.hook.is_some() {
            return Input::default();
        }
        match stood {
            26.5.. if self.b.on(FACE) => self.b.walk(self.at(24.0 + self.b.lane, 27.0, -2.0)),
            26.5.. if dark(side) => go(side, 6.2, 22.0),
            26.5.. => Input::default(),
            21.5.. if dark(here) => go(here, 19.0, 15.0),
            21.5.. => self.go(24.0, 27.0, self.b.lane),
            14.5.. if self.air && y > 15.5 => self.land(self.at(24.0 + here * 6.2, 22.0, 0.0)),
            14.5.. if dark(here) => self.shoot(self.at(24.0 + here * 19.5, 15.0, 0.0), bell(here)),
            14.5.. => self.sling(self.at(24.0 + here * 18.5, 15.0, 0.0), ring(here), true),
            9.0.. => go(here, 19.0, 15.0),
            4.0.. => go(here, 12.5, 9.5),
            _ => go(side, 7.5, 4.5),
        }
    }

    fn pendulum(&self) -> Input {
        let (p, lane) = (self.p(), self.b.lane);
        let grounded = !self.air;
        match self.x {
            ..19.5 if self.y > 6.9 && self.x > 11.9 => self.ride(TOWER_LIFTS[1], self.at(13.8, 7.0, 1.0), self.at(22.0, 12.0, lane)),
            ..19.5 => self.ride(TOWER_LIFTS[0], self.at(6.6, 0.0, 1.0), self.at(14.0, 7.0, 1.0)),
            ..65.0 if self.y > 2.0 => self.go(if self.x > 56.0 { 68.0 } else { self.x + 7.0 }, if self.x > 56.0 { 0.0 } else { 12.0 }, lane),
            ..89.0 => {
                let jump = grounded && self.x > 67.8 || !grounded && p.vel.y > 0.0;
                let hook = self.b.w.pick_hook(p.pos, p.facing).is_some_and(|h| h.x > p.pos.x + 2.0);
                Input { jump, special: !grounded && p.hook.is_none() && hook && self.b.w.tick.is_multiple_of(2), ..self.b.walk(self.at(90.5, 0.0, 0.0)) }
            }
            ..GREAT_END => self.great(),
            ..188.0 => self.together(),
            _ => self.go(195.0, 0.0, lane * 0.4),
        }
    }

    /// 1P가 분동을 밟으면 2P가 추를 타고 건너 종을 친다. 그 뒤로는 추가 크게 흔들려 1P도 건넌다. 혼자면 분동이 버티는 동안 탄다.
    fn great(&self) -> Input {
        let (w, p) = (self.b.w, self.p());
        let switch = |group: usize| w.level.switches.iter().find(|s| s.group == group).expect("추의 방의 스위치다");
        let done = self.b.on(ACROSS);
        let [west, east] = GAP;
        if self.x > east + 0.3 && !self.air {
            return if done { self.go(143.0, 0.0, self.b.lane * 0.5) } else { self.shoot(self.at(135.0, 0.0, -4.0), switch(ACROSS).pos) };
        }
        let (car, soon) = (self.top(CAR, 0), self.top(CAR, 26));
        let bank = |x: f32| self.at(x, 0.0, 0.0).x;
        let hop = |goal: Vec3, now: bool| Input { jump: if self.air { p.vel.y > 0.0 || self.again(self.y < goal.y + 0.4) } else { now }, ..self.b.walk(goal) };
        if self.x > west - 0.3 {
            // 추가 건너편에 다가갈 때 뛰어내린다.
            let leave = car.x > bank(east) - CAR_HALF - 3.4 && soon.x > car.x - 1.0;
            if leave || p.pos.x > car.x + CAR_HALF {
                return hop(self.at(east + 3.0, 0.0, 0.0), p.pos.x > car.x + CAR_HALF - 1.0);
            }
            return hop(car, false);
        }
        let left = switch(SWAY).on_until.saturating_sub(w.tick);
        let hold = !done && if w.solo() { left < 120 || left < 480 && self.z < -8.0 } else { self.b.i == 0 };
        if hold {
            return self.b.walk(switch(SWAY).pos);
        }
        let near = soon.x - CAR_HALF < bank(west) + 1.6;
        hop(if near && (self.z.abs() < 2.0 || self.air) { soon } else { self.at(west - 1.4, 0.0, 0.0) }, near && self.x > west - 1.0)
    }

    /// 1P가 상자를 던져 바람을 일으키면 2P가 난간의 발판을 밟고, 문을 지난 뒤 둘이 함께 밟는다.
    fn together(&self) -> Input {
        let (w, p, grounded) = (self.b.w, self.p(), !self.air);
        let v = |x, y, z| self.at(x, y, z);
        let press = w.tick % 4 < 2;
        let switch = |group: usize, n: usize| w.level.switches.iter().filter(move |s| s.group == group).nth(n).expect("추의 방의 발판이다");
        let [cog, door] = [COG, PAIR].map(|n| w.level.gates.iter().any(|g| g.group == n && g.t >= 1.0));
        // 바람을 타고 `out`에 내린다.
        let fly = |wind: usize, out: Vec3| {
            let wind = &self.floor.winds[wind];
            let there = (p.pos - out).with_y(0.0).length() < 3.0 && p.pos.y > out.y;
            let high = p.pos.y > out.y + 3.0 || !grounded && p.pos.y > out.y + 0.6 && !self.floor.lifts(p.pos);
            let goal = if there || high { out } else { wind.pos };
            let near = (p.pos - wind.pos).with_y(0.0).length() < 1.2;
            Input { jump: wind.on && !there && (near || !grounded), special: !grounded, ..self.b.walk(goal) }
        };
        // 구덩이 앞과 상자의 섬에서 뛴다.
        let edge = (161.8..163.0).contains(&self.x) || (166.8..168.0).contains(&self.x);
        let cross = |goal: Vec3| Input { jump: if grounded { edge } else { p.vel.y > 0.0 }, ..self.b.walk(goal) };
        if door {
            return cross(v(191.0, 0.0, 0.0));
        }
        if w.solo() {
            return cross(match (cog, switch(PAIR, 0).on_until > w.tick + 240) {
                (false, _) => v(170.5, 0.0, 3.5),
                (true, false) => v(179.0, 0.0, 1.5),
                (true, true) => v(184.5, 0.0, 3.6),
            });
        }
        match (self.b.i, cog) {
            (0, true) => cross(v(184.5, 0.0, 3.6)),
            (0, false) => {
                let c = &w.level.crates[0];
                if c.held {
                    let ahead = (switch(WIND, 0).pos - p.pos).with_y(0.0).normalize_or_zero();
                    let ready = p.facing.dot(ahead) > 0.95 && self.x < 162.0;
                    Input { special: press && ready, ..self.b.walk(p.pos + ahead * 1.5) }
                } else if c.pos.distance(c.home) < 0.5 {
                    Input { special: press && c.pos.distance(p.pos) < 1.8, ..self.b.walk(c.pos) }
                } else {
                    cross(v(171.0, 0.0, 3.0))
                }
            }
            (_, false) => fly(0, switch(COG, 0).pos),
            (_, true) if self.x > 175.0 => fly(1, switch(PAIR, 0).pos),
            (_, true) => cross(v(176.0, 0.0, 0.0)),
        }
    }

    fn orgel(&self) -> Input {
        let p = self.p();
        let v = |x, y, z| self.at(x, y, z);
        let lane = self.b.lane * 0.5;
        if p.stood > DRUM.1 - 0.5 {
            let order = self.b.w.sequence_done(SONG);
            let note = self.b.w.level.switches.iter().find(|s| s.group == SONG && s.order == Some(order));
            // 음은 제 앞에 서서 친다. 가까운 음이 먼저 울리면 차례가 틀어진다.
            return match note.filter(|_| !self.b.on(SONG)) {
                Some(note) if self.b.i == 0 || self.b.w.solo() => self.shoot(note.pos + Vec3::new(0.0, -1.4, 3.6), note.pos),
                Some(_) => self.to(v(22.0, DRUM.1, 3.0)),
                None => self.to(v(25.0, DRUM.1, -3.8)),
            };
        }
        let Some(next) = (0..15).find(|&n| tooth(n).y > p.stood + 0.5) else { return self.to(v(22.0, DRUM.1, 4.5)) };
        if next == 0 && !self.air {
            // 떨어졌으면 통을 돌아 처음으로 간다.
            return match (self.x, self.z) {
                (_, 7.6..) => self.to(tooth(0) + Vec3::X * lane),
                (..13.0, _) => self.to(v(5.0, 0.0, 12.0)),
                (27.0.., _) => self.to(v(34.0, 0.0, 14.0)),
                _ => self.to(v(5.0, 0.0, -12.0)),
            };
        }
        let middle = v(20.0, 0.0, 0.0);
        let mover = TEETH.iter().find(|t| t.0 == next).map(|t| self.top(t.1, 0));
        // 빗살이 다 들어가도 남는 안쪽을 밟는다.
        let deep = |n: usize| {
            let out = (tooth(n) - middle).with_y(0.0);
            tooth(n) - out.normalize() * if n % 3 == 0 { 1.5 } else { out.dot(out.normalize()) - 8.6 }
        };
        if next == 10 {
            let lift = mover.expect("오르내리는 계단이다");
            let aboard = (p.pos - lift).with_y(0.0).abs().max_element() < 2.6 && self.y > lift.y - 0.3;
            return if aboard { self.b.walk(lift) } else if lift.y < 26.6 || self.air { self.to(lift) } else { self.to(tooth(9) + Vec3::Z * 1.5) };
        }
        self.to(deep(next) + (tooth(next) - middle).with_y(0.0).normalize().cross(Vec3::Y) * lane)
    }

    fn belt(&self) -> Input {
        let (x, y, p) = (self.x, self.y, self.p());
        let lane = self.b.lane;
        match y {
            // 고리 사슬
            18.0.. if (28.0..66.0).contains(&x) && (self.air || x > 28.4) => {
                let hook = self.b.w.pick_hook(p.pos, p.facing).is_some_and(|h| h.x > p.pos.x + 2.0);
                let low = y < 26.4;
                let jump = !self.air || p.vel.y > 0.0 || self.again(low && !hook);
                Input { jump, special: self.air && p.hook.is_none() && hook && self.b.w.tick.is_multiple_of(2), ..self.b.walk(self.at(69.0, 26.0, 0.0)) }
            }
            25.4.. if (82.0..84.4).contains(&x) && !self.air => {
                let clear = !self.b.struck(p.pos, Vec3::X * 11.0, [0, 48], true);
                Input { jump: self.b.hop(clear && x > 83.0), ..self.b.walk(self.at(if clear { 94.0 } else { 82.8 }, 26.0, 0.0)) }
            }
            25.4.. if x > 8.7 => self.go(114.5, 26.0, 0.0),
            12.4.. if x < 8.7 => if self.air || x < 7.6 { self.b.climb(-1.0) } else { self.go(6.3, 13.0, 0.0) },
            12.4.. | 8.0.. if (71.5..88.3).contains(&x) => self.ferry(FERRIES[1], 13.0, [88.0, 72.0]),
            12.4.. if x < 113.2 => {
                if x > 88.0 { self.ferry(FERRIES[1], 13.0, [88.0, 72.0]) } else { self.go(6.0, 13.0, 0.0) }
            }
            _ if x > 107.0 => self.ride(BELT_LIFT, self.at(111.5, 0.0, lane), self.at(109.0, 13.0, lane)),
            _ if (66.0..90.3).contains(&x) => self.ferry(FERRIES[0], 0.0, [70.0, 90.0]),
            _ => self.go(if x < 70.0 { 68.0 } else { 111.0 }, 0.0, 0.0),
        }
    }

    fn belfry(&self) -> Input {
        let (p, lane) = (self.p(), self.b.lane);
        let v = |x, y, z| self.at(x, y, z);
        let side = lane * 0.7;
        if self.x > 30.0 {
            if !self.b.on(TOLL) {
                return self.shoot(v(35.5, 48.0, -1.0 + lane), v(38.0, 0.0, -5.0));
            }
            return if self.x > 262.0 { self.go(292.0, 0.0, lane * 0.4) } else { self.descend() };
        }
        if p.hook.is_some() {
            return Input::default();
        }
        match p.stood {
            ..4.0 => self.to(v(9.0, 4.5, -3.0 + side)),
            ..8.9 => self.to(v(17.0, 9.0, -3.0 + side)),
            ..19.4 => self.ride(BELFRY_LIFTS[0], v(18.6, 9.0, -2.0), v(17.5, 20.0, -2.0)),
            ..27.8 if self.air && self.y > 21.5 => self.land(v(3.0, 28.0, -2.0)),
            ..27.8 => self.sling(v(13.4, 20.0, -2.0), v(8.0, 28.2, -2.0), true),
            ..32.4 => self.to(v(11.5, 32.5, -3.0 + side)),
            // 시계추가 지나간 뒤에 뛴다.
            ..36.9 if !self.air && self.b.struck(v(15.6, 36.0, -2.0), Vec3::ZERO, [20, 50], false) => self.b.walk(v(12.5, 32.5, -3.0 + side)),
            ..36.9 => self.to(v(19.5, 37.0, -2.0 + side)),
            _ => self.ride(BELFRY_LIFTS[1], v(21.0, 37.0, -2.0), v(33.0, 48.0, side)),
        }
    }

    /// 비탈을 달려 내려간다. 다음 추가 갈 쪽의 반대로 비킨다.
    fn descend(&self) -> Input {
        let (p, w) = (self.p(), self.b.w);
        let next = self.floor.blades.iter().filter(|b| b.from.x == b.to.x && (0.0..26.0).contains(&(b.from.x - p.pos.x)));
        let next = next.min_by(|a, b| a.from.x.total_cmp(&b.from.x));
        let z = next.map_or(self.b.lane * 1.5, |b| {
            let late = (b.from.x - p.pos.x) / p.vel.x.max(8.0) * 60.0;
            if b.at(w.tick + late as u32).z > 0.0 { -5.0 } else { 5.0 }
        });
        let ahead = p.pos + Vec3::X * (0.6 + p.speed() * 0.04);
        let edge = w.level.ground_below(ahead).is_none_or(|g| g.dist > RADIUS + 1.2);
        let foe = w.level.enemies.iter().any(|e| e.alive && (e.pos.y - p.pos.y).abs() < 1.5 && (0.0..4.0).contains(&(e.pos.x - p.pos.x)) && (e.pos.z - p.pos.z).abs() < 2.0);
        let deep = w.level.ground_below(p.pos).is_none_or(|g| g.dist > 4.0);
        Input { jump: self.b.hop(edge || foe) || self.again(deep), ..self.b.walk(Vec3::new(p.pos.x + 12.0, 0.0, z)) }
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;
    use crate::DT;
    use crate::castle::{Blade, Place, walk};
    use crate::level::{Look, Switch, SwitchKind};
    use crate::rpg::{GUST, TIDE};

    const IDLE: [Input; 2] = [Input::IDLE; 2];
    const TEAMS: [&[usize]; 3] = [&[0], &[1], &[0, 1]];

    fn camps() -> Vec<Vec3> {
        level().floor_mut().camps.clone()
    }

    /// 이정표 `camp`에서 시작한다. 거기까지 오는 동안 켰을 것은 켜 둔다.
    fn from_camp(players: &[usize], camp: usize) -> World {
        let mut w = World::new(level());
        let floor = w.level.floor_mut();
        floor.camp = Some(camp);
        let (at, room) = (floor.camps[camp], floor.room(floor.camps[camp]));
        if room > SHAFT || room == SHAFT && at.y > 20.0 {
            w.party.skills.push(Skill::Hook);
        }
        let done = |s: &Switch| {
            let own = s.group == HOOK && at.y > 20.0 || s.group == TOLL && at.x > SPANS[BELFRY][0] + 50.0;
            (SPANS[room][0] > s.pos.x) || room == SHAFT && own || room == BELFRY && own
        };
        let tick = w.tick;
        w.level.switches.iter_mut().filter(|s| done(s)).for_each(|s| s.on_until = u32::MAX);
        let on: Vec<_> = w.level.gates.iter().map(|g| w.level.group_on(g.group, tick)).collect();
        w.level.gates.iter_mut().zip(on).filter(|(_, on)| *on).for_each(|(g, _)| g.t = 1.0);
        players.iter().for_each(|&i| w.join(i));
        w
    }

    fn spots(w: &World) -> Vec<Vec3> {
        w.players.iter().flatten().map(|p| p.pos - Vec3::X * SPANS[w.room().unwrap()][0]).collect()
    }

    /// `room`에 이르거나 층이 끝날 때까지 돌린다. 걸린 틱과 걸은 거리를 방마다 준다.
    fn run(w: &mut World, room: usize, seconds: u32, note: &str) -> Result<[(f32, f32); 9], String> {
        let mut rooms = [(0.0, 0.0); 9];
        let end = w.tick + seconds * 60;
        while w.finished.is_none() && w.room().is_none_or(|r| r < room) {
            if w.tick >= end {
                return Err(format!("{note}: {seconds}초 안에 못 갔다. {:?}번 방 {:?} 추락 {}", w.room(), spots(w), w.falls));
            }
            let now = w.room().unwrap();
            w.step([w.bot(0), w.bot(1)]);
            let count = w.players.iter().flatten().count() as f32;
            rooms[now].0 += DT;
            // 문으로 옮긴 거리는 걸은 것이 아니다.
            rooms[now].1 += w.players.iter().flatten().map(|p| p.pos.distance(p.prev_pos)).filter(|d| *d < 1.0).sum::<f32>() / count;
        }
        Ok(rooms)
    }

    #[test]
    fn every_camp_leads_to_the_next_room() {
        let mut stuck = vec![];
        for who in TEAMS {
            for (n, at) in camps().into_iter().enumerate() {
                let mut w = from_camp(who, n);
                let room = level().floor_mut().room(at);
                // 보스를 이기는 데는 더 걸린다.
                match run(&mut w, room + 1, if room == STAGE { 300 } else { 70 }, &format!("{who:?} 이정표 {n}")) {
                    Ok(spent) => println!("{who:?} 이정표 {n} ({room}번 방) {:.0}초 {:.0}m 추락 {} 기절 {}", spent[room].0, spent[room].1, w.falls, w.faints),
                    Err(why) => stuck.push(why),
                }
            }
        }
        assert!(stuck.is_empty(), "{stuck:#?}");
    }

    /// 조립 벨트의 2층에서 3층으로 바로 날아가지 못한다. 3층의 서쪽에 다다르면 고리가 켜진다.
    #[test]
    fn belt_rings_wait_for_the_third_floor() {
        let mut w = World::new(level());
        w.join(0);
        w.step(IDLE);
        let v = |x, y| super::super::halls::at(BELT, x, y, 0.0);
        let found = |w: &World| (44..72).any(|x| [Vec3::X, Vec3::NEG_X].iter().any(|&way| w.pick_hook(v(x as f32, 18.5), way).is_some()));
        assert!(!found(&w));
        w.players[0].as_mut().unwrap().seat(v(22.0, 26.5), Vec3::X);
        w.step(IDLE);
        assert!(found(&w));
    }

    /// 이야기까지 켜고 처음부터 째깍을 이길 때까지. 예전 층은 보스 앞까지 38초였다.
    #[test]
    fn clock_can_be_finished_alone_and_together() {
        for who in TEAMS {
            let mut w = World::new(level());
            w.story = true;
            who.iter().for_each(|&i| w.join(i));
            let rooms = run(&mut w, 9, 600, &format!("{who:?}")).unwrap();
            rooms.iter().enumerate().for_each(|(n, (s, m))| println!("{who:?} {n}번 방 {s:.1}초 {m:.0}m"));
            let (time, way) = rooms[..STAGE].iter().fold((0.0, 0.0), |a, r| (a.0 + r.0, a.1 + r.1));
            println!("{who:?} 보스 앞까지 {time:.0}초 {way:.0}m, 모두 {}초, 추락 {}, 기절 {}", w.time() / 60, w.falls, w.faints);
            assert!(w.finished.is_some() && w.party.cleared.contains(&Place::Clock));
            assert!(way > 1200.0 && time > 38.0 * 3.0 && w.faints < 4, "{time} {way} {}", w.faints);
        }
    }

    /// 어느 순간에 끊어도 이어서 다음 방에 이른다. 다음 방부터는 거기서 끊은 것과 같다.
    #[test]
    fn no_save_leaves_you_stuck() {
        let mut stuck = vec![];
        for who in TEAMS {
            let mut w = World::new(level());
            who.iter().for_each(|&i| w.join(i));
            while w.finished.is_none() {
                assert!(w.tick < 600 * 60, "{:?}번 방 {:?}", w.room(), spots(&w));
                if w.tick % 300 == 0 {
                    let mut again = World::new(level());
                    assert!(again.restore(&w.save()));
                    who.iter().for_each(|&i| again.join(i));
                    let next = again.room().unwrap() + 1;
                    stuck.extend(run(&mut again, next, 200, &format!("{who:?} {}틱", w.tick)).err());
                }
                w.step([w.bot(0), w.bot(1)]);
            }
        }
        assert!(stuck.is_empty(), "{stuck:#?}");
    }

    /// 방의 어느 때에 들어오거나 나가도 다음 방에 이른다.
    fn flips(who: &[usize], i: usize) {
        let mut stuck = vec![];
        for room in YARD..STAGE {
            let first = camps().iter().position(|c| level().floor_mut().room(*c) == room).unwrap();
            for tick in (120..2600).step_by(310) {
                let mut w = from_camp(who, first);
                while w.tick < tick && w.room() == Some(room) {
                    w.step([w.bot(0), w.bot(1)]);
                }
                if w.room() != Some(room) {
                    break;
                }
                if w.players[i].is_some() { w.leave(i) } else { w.join(i) }
                stuck.extend(run(&mut w, room + 1, 100, &format!("{who:?} {room}번 방 {tick}틱에 {i}")).err());
            }
        }
        assert!(stuck.is_empty(), "{stuck:#?}");
    }

    #[test]
    fn joining_never_blocks_the_way() {
        flips(&[0], 1);
        flips(&[1], 0);
    }

    #[test]
    fn first_player_leaving_never_blocks_the_way() {
        flips(&[0, 1], 0);
    }

    #[test]
    fn second_player_leaving_never_blocks_the_way() {
        flips(&[0, 1], 1);
    }

    #[test]
    fn every_door_leads_to_firm_ground_inside_a_zone() {
        let mut w = World::new(level());
        (0..2).for_each(|i| w.join(i));
        let floor = w.level.floor_mut().clone();
        for (n, door) in floor.passages.iter().enumerate() {
            for (side, (at, _)) in door.ends.into_iter().enumerate() {
                w.pass(n, side);
                let room = floor.room(at);
                assert_eq!(room, n + side);
                for i in 0..2 {
                    let p = w.players[i].as_ref().unwrap();
                    assert_eq!(floor.room(p.pos), room);
                    assert!(w.level.firm(p.pos - Vec3::Y * RADIUS) && w.level.blocks.iter().all(|b| b.push_out(p.pos, RADIUS - 0.01).is_none()), "{n} {side}");
                    // 보스는 예전 카메라로 싸운다.
                    assert_eq!(w.cameras[i].zone.is_some(), room != STAGE, "{n} {side}");
                }
            }
        }
        for at in camps() {
            let clear = |b: &Blade| (0..b.period).all(|t| b.at(t).distance(at + Vec3::Y * RADIUS) > b.radius + RADIUS);
            assert!(w.level.firm(at) && floor.blades.iter().all(clear), "{at}");
        }
    }

    /// 맨손으로는 못 가고, 맞는 대롱으로 봉인을 풀면 숨은 동전을 줍는다.
    #[test]
    fn seals_hide_reachable_coins() {
        let up = |t: u32, first: u32| t >= first && t != first + 27;
        let v = |x, y, z| at(HALL, x, y, z);
        for (weapon, start, coin) in [(TIDE, v(173.5, 3.0, -3.3), v(176.4, 8.8, -6.7)), (GUST, v(22.5, 0.5, -1.0), v(22.8, 0.7, -6.9))] {
            for owned in [false, true] {
                let mut w = World::new(level());
                w.join(0);
                w.level.enemies.clear();
                w.level.floor_mut().blades.clear();
                if owned {
                    w.party.own(weapon);
                    w.heroes[0].weapon = weapon;
                }
                let root = weapon == TIDE;
                // 씨앗은 멀리서 뛰며 맞힌다.
                let p = w.players[0].as_mut().unwrap();
                (p.pos, p.facing) = (start, if root { Vec3::X } else { Vec3::NEG_Z });
                w.step([Input { attack: true, ..Default::default() }, Input::default()]);
                (0..40).for_each(|_| w.step(IDLE));
                // 씨앗 발판은 남쪽에서, 구름 방은 바로 앞에서 북쪽으로 간다.
                let legs: &[(Vec3, Vec3)] = if root {
                    &[(v(177.4, 0.5, 0.6), v(177.4, 0.0, -3.3)), (v(177.4, 4.1, -3.3), v(176.4, 0.0, -6.6))]
                } else {
                    &[(v(22.8, 0.5, -1.0), v(22.8, 0.0, -6.8))]
                };
                for &(from, to) in legs {
                    let p = w.players[0].as_mut().unwrap();
                    // 앞 구간을 해냈을 때만 이어 간다.
                    if from.y > 1.0 && p.pos.distance(from) > 1.5 {
                        break;
                    }
                    (p.pos, p.vel) = (from, Vec3::ZERO);
                    w.step(IDLE);
                    for t in 0..110 {
                        let stick = if !root || t > if from.y > 1.0 { 28 } else { 20 } { walk(&w, 0, to) } else { Vec2::ZERO };
                        w.step([Input { stick, jump: root && up(t, 1), ..Default::default() }, Input::default()]);
                    }
                }
                let left = w.level.floor.as_ref().unwrap().coins.iter().any(|c| c.distance(coin) < 0.1);
                assert_eq!(left, !owned, "{weapon} {:?}", spots(&w));
            }
        }
    }

    #[test]
    fn partners_open_the_cog_and_never_get_separated() {
        let mut w = World::new(level());
        (0..2).for_each(|i| w.join(i));
        let put = |w: &mut World, i: usize, x: f32, y: f32, z: f32| w.players[i].as_mut().unwrap().pos = at(PENDULUM, x, y, z);
        let gate = |w: &World| w.level.gates.iter().find(|g| g.group == COG).unwrap().t;
        // 2P가 내려온 문을 다 열기 전에 떠나면 다시 막히지만, 동쪽에서는 디딤돌로 넘어올 수 있다.
        put(&mut w, 0, 176.0, 5.1, -5.2);
        put(&mut w, 1, 161.0, 0.5, 0.0);
        w.step(IDLE);
        for t in 1..90 {
            let to = at(PENDULUM, 168.0, 0.0, -5.2);
            let stick = if t > 25 { walk(&w, 0, to) } else { Vec2::ZERO };
            w.step([Input { stick, jump: t > 2 && t != 32, ..Default::default() }, Input::default()]);
        }
        assert!(w.players[0].as_ref().unwrap().pos.x < at(PENDULUM, 173.5, 0.0, 0.0).x, "{:?}", spots(&w));
        assert_eq!(gate(&w), 0.0);
        put(&mut w, 1, 168.0, BALCONY + 0.5, -5.3);
        (0..240).for_each(|_| w.step(IDLE));
        assert_eq!(gate(&w), 1.0);
    }

    /// 분동을 밟지 않으면 큰 추는 건너편에 닿지 않고, 밟으면 양쪽 바닥에 닿을 듯 흔들린다. 타고 있는 동안에는 분동에서 내려와도 멎지 않는다.
    #[test]
    fn the_great_pendulum_crosses_only_when_it_is_pushed() {
        let reach = |w: &mut World| {
            let mut far = [f32::MAX, f32::MIN];
            for _ in 0..600 {
                w.step(IDLE);
                let x = w.level.floor.as_ref().unwrap().movers[CAR].at(w.tick).x - SPANS[PENDULUM][0];
                far = [far[0].min(x - CAR_HALF), far[1].max(x + CAR_HALF)];
            }
            far
        };
        let mut w = World::new(level());
        (0..2).for_each(|i| w.join(i));
        let put = |w: &mut World, i: usize, x: f32, z: f32| w.players[i].as_mut().unwrap().seat(at(PENDULUM, x, 0.5, z), Vec3::X);
        put(&mut w, 0, 95.0, 0.0);
        put(&mut w, 1, 95.0, 3.0);
        let still = reach(&mut w);
        assert!(still[0] > GAP[0] + 7.0 && still[1] < GAP[1] - 7.0, "{still:?}");
        put(&mut w, 0, 93.0, -9.0);
        let wide = reach(&mut w);
        assert!((GAP[0]..GAP[0] + 1.0).contains(&wide[0]) && (GAP[1] - 1.0..GAP[1]).contains(&wide[1]), "{wide:?}");
        let deck = w.level.floor.as_ref().unwrap().movers[CAR].at(w.tick) + Vec3::Y * 0.9;
        put(&mut w, 0, 95.0, 0.0);
        w.players[1].as_mut().unwrap().seat(deck, Vec3::X);
        assert_eq!(reach(&mut w), wide);
        assert_eq!(w.falls, 0);
    }

    /// 앞마당과 톱니 현관의 남쪽 길은 능력 없이도 끝까지 가고 큰길로 다시 만난다.
    #[test]
    fn southern_ways_meet_the_main_way_again() {
        let yard = [[31.5, 1.6, 13.0], [35.5, 3.2, 16.5], [39.5, 4.8, 13.5], [43.2, 6.4, 16.5], [49.0, 7.5, 16.0], [60.0, 7.5, 0.0]];
        let hall = [[14.0, 1.7, 19.8], [18.5, 3.4, 19.8], [24.0, 3.4, 19.8], [29.5, 3.4, 19.8], [35.0, 1.7, 19.8], [39.0, 0.0, 0.0]];
        for (room, start, way) in [(YARD, [29.5, 0.0], &yard), (HALL, [11.0, 14.0], &hall)] {
            for i in 0..2 {
                let mut w = World::new(level());
                w.join(i);
                w.level.enemies.clear();
                w.players[i].as_mut().unwrap().seat(at(room, start[0], 0.5, start[1]), Vec3::X);
                for goal in way {
                    let goal = at(room, goal[0], goal[1], goal[2]);
                    let end = w.tick + 60 * 12;
                    loop {
                        let p = w.players[i].as_ref().unwrap();
                        if (p.pos - goal).with_y(0.0).length() < 1.2 && p.ground.is_some() && p.stood > goal.y - 0.3 {
                            break;
                        }
                        assert!(w.tick < end, "{i} {goal} {}", p.pos);
                        let mut inputs = IDLE;
                        inputs[i] = Bot::new(&w, i, p).go(goal.x, goal.y, goal.z);
                        w.step(inputs);
                    }
                }
                assert_eq!(w.falls, 0);
            }
        }
    }

    /// 고리를 걸지 못하면 갱의 첫 단보다 위로 오르지 못하고, 구슬은 그 단에 있다.
    #[test]
    fn the_shaft_teaches_its_hook_before_asking_for_it() {
        let l = level();
        let orb = l.switches.iter().find(|s| s.kind == SwitchKind::Orb(Skill::Hook)).unwrap().pos;
        let mut above: Vec<_> = l.blocks.iter().filter(|b| b.look == Look::Prop && b.half.y < 0.5 && (SPANS[SHAFT][0]..SPANS[SHAFT][1]).contains(&b.center.x)).map(|b| b.center.y + b.half.y).filter(|y| *y > orb.y).collect();
        above.sort_by(f32::total_cmp);
        assert!((13.0..15.5).contains(&(orb.y - 1.4 + 0.5)) && above[0] - 14.0 > 7.0, "{orb} {above:?}");
        assert_eq!(l.floor.as_ref().unwrap().passages[SHAFT].skill, Some(Skill::Hook));
    }

    /// 멎은 추 옆의 분동을 디디고 아무 때나 두 번 뛰어도 건너편에 닿지 않는다. 활공하는 새와 다른 층에서 배운 대시만 그냥 건넌다.
    #[test]
    fn the_weights_are_no_way_across() {
        for (i, second) in (0..2).flat_map(|i| (4..90).step_by(4).map(move |t| (i, t))) {
            let mut w = World::new(level());
            w.party.skills = vec![Skill::WallKick, Skill::DoubleJump, Skill::Beast, Skill::Pound, Skill::Hook];
            w.join(i);
            w.level.enemies.clear();
            let (x, y, z) = WEIGHTS[1];
            w.players[i].as_mut().unwrap().seat(at(PENDULUM, x - 1.2, y + 0.5, z), Vec3::X);
            let mut left = None;
            for t in 0..400 {
                let p = w.players[i].as_ref().unwrap();
                if p.pos.x > at(PENDULUM, x + 1.6, 0.0, 0.0).x {
                    left.get_or_insert(t);
                }
                let since = left.map(|from| t - from);
                let mut inputs = IDLE;
                inputs[i] = Input { stick: walk(&w, i, at(PENDULUM, 135.0, 0.0, z)), jump: since.is_some_and(|s| s + 2 < second || s >= second), ..Default::default() };
                w.step(inputs);
                let p = w.players[i].as_ref().unwrap();
                assert!(p.ground.is_none() || p.pos.x < at(PENDULUM, 110.0, 0.0, 0.0).x, "{i} {second} {}", p.pos);
            }
            assert!(w.falls > 0 || left.is_some(), "뛰지도 못했다");
        }
    }

    /// 한 스위치가 떨어진 것들을 열면 컷을 나눠 저마다 가까이서 비춘다.
    #[test]
    fn far_apart_gates_get_their_own_shots() {
        use crate::cinema::tests::{each_part_gets_a_shot, visit};
        each_part_gets_a_shot(visit(Place::Clock), 1, 330.0, 2);
    }
}
