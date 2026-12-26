//! 태엽 탑을 끝까지 푸는 자동 입력과, 방마다 할 일.

use glam::Vec3;

use super::arbor::{Arbor, COCKED};
use super::belfry::{self, Great};
use super::court::{self, LANDING, TERRACE};
use super::dial::{self, HOPS, HOURS, NOON};
use super::echo::{self, ALTAR, HIGH, PIT, STEPS, TRAY};
use super::halls::*;
use super::nave::{self, AXIS, COGS, HUB, PINCH, SHORES};
use super::sway::{self, CAR_HALF, GAP, GREAT, TOCK};
use super::tune;
use super::well::*;
use crate::castle::Floor;
use crate::level::Block;
use crate::rooms::Bot;
use crate::rpg::Skill;
use crate::{Input, Player, RADIUS, World};

// 발판의 차례. 방의 순서대로 놓았다.
const TOWER_LIFTS: [usize; 2] = [0, 1];
const CAR: usize = 5;
/// 톱니를 건너 뭍에 올라선 자리와, 구덩이의 발판이 뭍에 이만큼 다가오면 오르내리는 거리.
const SHORE_END: f32 = SHORES[1] + 1.0;
const SPOKE_NEAR: f32 = 4.6;
const GREAT_END: f32 = GREAT[1];
/// 시계의 축이 선 자리.
const HUB_X: f32 = dial::HUB.x;

/// 할 일 줄에 적을 다음 목표.
pub(crate) fn goal(w: &World) -> Option<&'static str> {
    let on = |group| w.level.group_on(group, w.tick);
    Some(match w.room()? {
        YARD if on(FRONT) => "문을 지나 톱니 현관으로",
        YARD if w.players.iter().flatten().all(|p| p.pos.y > TERRACE) => "두 태엽을 함께 조였다 놓아 문의 종을 울리자",
        YARD => "계단을 접었다 펴며 모두 테라스에 오르자",
        HALL if on(WHEEL) => "멈춘 톱니바퀴 너머로",
        HALL if w.players.iter().flatten().any(|p| p.pos.x < SPANS[HALL][0] + SHORES[1]) => "두 톱니의 트인 곳을 맞추어 건너자",
        HALL => "공을 끼워 톱니바퀴를 멈추자",
        SHAFT if on(CHIME) => "종이 연 문으로",
        SHAFT if on(PLUG) => "모두 우물 꼭대기에 올라 종을 울리자",
        SHAFT if w.can(Skill::Hook) => "두 태엽을 함께 조였다 놓아 막힌 목을 뚫자",
        SHAFT if w.solo() => "두 접시를 번갈아 건너뛰며 벽감의 구슬을 얻자",
        SHAFT => "서로의 접시를 번갈아 올려 벽감의 구슬을 얻자",
        DIAL if on(FACE) => "열두 시의 문으로",
        DIAL if dial::rung(w)[..2] == [true; 2] => "모두 바늘에 올라 자정의 종을 울리자",
        DIAL if w.solo() => "긴바늘을 타고 돌아 아홉 시와 세 시의 종을 울리자",
        DIAL => "두 바늘에 하나씩 타고 아홉 시와 세 시의 종을 울리자",
        PENDULUM if on(TOCK) => "추의 방을 나가자",
        PENDULUM if sway::landed(w) => "추를 함께 당겼다 놓아 징을 치자",
        PENDULUM => "추가 가는 쪽에 맞추어 번갈아 밀고 타고 건너자",
        ORGEL if on(SONG) => "꼭대기의 문으로",
        ORGEL if tune::gathered(w) => "제 빛깔의 음이 울릴 때 저마다 태엽을 두드리자",
        ORGEL => "빗을 피해 통을 재촉하고 붙들며 꼭대기로 오르자",
        BELT if on(HOUR) => "정각이 연 문으로",
        BELT => match echo::part(w) {
            0 => "저울에 제 분신을 남기고 창살문을 지나자",
            1 => "턱 밑에 분신을 남기고 그 쟁반을 디뎌 오르자",
            2 => "저울까지 달려가는 분신을 남겨 승강판을 타자",
            _ => "제단의 세 저울을 함께 눌러 정각을 울리자",
        },
        BELFRY if on(TOLL) && belfry::lowest(w).is_some() => "흔들리는 종을 번갈아 들어 올리고 갈아타며 꼭대기에 모이자",
        BELFRY if matches!(w.level.floor.as_ref()?.clock.peal.great, Great::Falling(_) | Great::Rolling(_)) => "굴러오는 종보다 먼저 지붕을 달려 내려가자",
        BELFRY if on(TOLL) => "비탈을 달려 째깍의 문으로",
        BELFRY if belfry::ready(w) => "두 태엽을 큰 종에 물려 끝까지 조였다 놓자",
        BELFRY => "흔들리는 종을 번갈아 들어 올리고 갈아타며 꼭대기에 모이자",
        STAGE if w.level.floor.as_ref()?.boss.as_ref().is_some_and(|b| b.hp > 0.0 && !b.awake) => "시계판 한가운데로 나가자",
        _ => return None,
    })
}

pub(crate) fn bot(w: &World, i: usize) -> Input {
    let (Some(p), Some(floor)) = (&w.players[i], &w.level.floor) else { return Input::default() };
    // 문은 둘을 함께 옮기므로 한 사람만 누른다. 온 길로 되돌아가지는 않는다.
    let way_on = floor.passage(p.pos).is_some_and(|(n, side)| side == 0 && w.passable(&floor.passages[n]));
    // 시계판에서는 시침에 탄 짝이 문까지 올라오지 못한다.
    let below = i == 1 && floor.room(p.pos) == DIAL && w.players[0].as_ref().is_some_and(|q| q.pos.y < NOON - 1.0);
    if way_on && p.ground.is_some() && (i == 0 || w.solo() || below) {
        return Input { special: !p.held.special, ..Default::default() };
    }
    let b = Bot::new(w, i, p);
    let room = floor.room(p.pos);
    let run = Run { floor, room, x: p.pos.x - SPANS[room][0], y: b.feet().y, z: p.pos.z, air: p.ground.is_none(), b };
    match room {
        YARD => run.yard(),
        HALL => run.hall(),
        SHAFT => run.well(),
        DIAL => run.dial(),
        PENDULUM => run.pendulum(),
        ORGEL => run.orgel(),
        BELT => run.belt(),
        BELFRY => run.belfry(),
        // 판의 둘레는 막혀 있고 문 앞만 트였다. 옆에서 곧장 가면 벽에 붙은 채 도는 판에 실려 돌아온다.
        _ if p.pos.z.abs() > 3.0 => run.b.walk(Vec3::new(EXIT - 14.0, 0.0, 0.0)),
        _ => run.b.walk(Vec3::new(EXIT + 1.0, 0.0, run.b.lane)),
    }
}

/// 저울 우물의 축에 할 일.
#[derive(Clone, Copy, PartialEq)]
enum Key {
    Rest,
    Wind,
    Back,
    /// 둘을 함께 조여 멈춰 세운다.
    Hold,
    Strike,
}

/// 벽감에 선 사람과, 목 위의 비탈에 선 사람의 발은 이보다 낮다.
const NICHE_TOP: f32 = NICHE + 1.0;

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

    /// `spot`에 서서 `goal`을 바라보고 `hit`이면 쏜다.
    fn face(&self, goal: Vec3) -> (Input, bool) {
        let p = self.p();
        let to = (goal - p.pos).with_y(0.0).normalize_or_zero();
        let turned = p.facing.dot(to) > 0.96;
        (self.b.walk(p.pos + to * if turned { 0.0 } else { 2.0 }), turned)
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

    /// 축에 할 일을 이 사람의 버튼으로 옮긴다. `alone`이면 짝의 태엽은 걸쇠로 건다.
    fn keys(&self, arbor: &Arbor, key: Key, alone: bool) -> Input {
        let want = match key {
            Key::Rest => [false; 2],
            Key::Wind => [true, false],
            Key::Back => [false, true],
            Key::Hold => [true; 2],
            // 다 젖혔으면 놓는다.
            Key::Strike => [arbor.taut < COCKED; 2],
        };
        let latch = arbor.latch.is_some() != (want[1 - self.b.i] || key == Key::Strike);
        Input { spell: want[self.b.i], other: alone && latch && !self.p().held.other, ..Default::default() }
    }

    /// 계단에 할 일. 밑에 남은 사람부터 층계참에 올리고, 위 토막을 오르는 사람이 있으면 그것부터 마친다.
    fn fold(&self) -> Key {
        let (w, court) = (self.b.w, &self.floor.clock.court);
        let up = |low: f32, high: f32| w.players.iter().flatten().any(|p| (low..high).contains(&p.stood));
        if !up(-1.0, TERRACE - 0.1) {
            return if self.b.on(FRONT) { Key::Rest } else { Key::Strike };
        }
        let climbing = w.players.iter().flatten().any(|p| p.pos.x > at(YARD, court::FLIGHTS[1] + 0.6, 0.0, 0.0).x && p.stood < TERRACE - 0.1 && p.stood > LANDING - 0.2 && p.pos.z < court::LANE.0 + court::LANE.1);
        match up(-1.0, LANDING - 0.03) && !climbing {
            true if court.fold < 1.0 => Key::Wind,
            false if court.fold > 0.0 => Key::Back,
            _ => Key::Rest,
        }
    }

    fn yard(&self) -> Input {
        let (lane, stood, z) = (self.b.lane, self.p().stood, court::LANE.0);
        let court = &self.floor.clock.court;
        let hands = self.keys(&court.arbor, self.fold(), self.b.w.solo());
        let go = match stood {
            // 층계참의 남쪽에서는 두 번 뛰어 바로 오른다.
            ..3.7 if self.x > 32.0 && self.z > 1.4 && self.b.w.can(Skill::DoubleJump) => Input { jump: self.b.hop(self.z < 4.4) || self.again(true), ..self.b.walk(self.at(self.x.clamp(33.0, 44.0), 0.0, 1.0)) },
            // 층계참의 남쪽으로 떨어졌으면 처음부터 다시 오른다.
            ..0.1 if self.x > 18.0 && self.z > 0.6 => self.go(18.2, 0.0, if self.x > 21.0 { 2.0 } else { z }),
            ..0.1 if self.x < 18.5 => self.go(19.4, 0.0, z + lane),
            // 다 솟기 전에 층계참의 모서리에 기대면 계단이 끼어 멈춘다.
            ..3.6 if self.x > 29.4 && self.floor.sets[court.flights[0]].value < 1.0 => Input::default(),
            // 세우는 짝을 기다리는 동안에도 비탈에 서서 함께 솟는다.
            ..3.6 => self.b.walk(self.at(33.4, LANDING, z + lane)),
            // 위 토막의 옆으로 올랐으면 그 발치로 돌아간다.
            ..7.4 if self.x > 34.6 && self.z > 0.0 => self.b.walk(self.at(34.2, LANDING, if self.x > 35.6 { 1.4 } else { z })),
            ..7.4 if self.x < 35.2 && court.fold > 0.5 => self.b.walk(self.at(34.4, LANDING, z + lane)),
            ..7.4 => self.b.walk(self.at(50.0, TERRACE, z + lane)),
            _ if self.b.on(FRONT) => self.go(67.0, TERRACE, lane * 0.3),
            _ => self.go(57.0, TERRACE, -1.0 + lane * 1.5),
        };
        Input { spell: hands.spell, other: hands.other, ..go }
    }

    /// 두 톱니에 할 일. 서쪽 뭍에 남은 사람부터 태우고, 다음에 가운데를 건네고, 마지막에 내린다.
    fn mesh(&self) -> Key {
        let (w, spun) = (self.b.w, nave::spun(self.b.w));
        let x = |p: &Player| p.pos.x - SPANS[HALL][0];
        let any = |low: f32, high: f32| w.players.iter().flatten().any(|p| (low..high).contains(&x(p)));
        let mid = (PINCH[0] + PINCH[1]) / 2.0;
        match (any(-1.0, SHORES[0] + 2.4), any(SHORES[0] + 2.4, mid + 1.6), any(mid + 1.6, SHORES[1])) {
            (true, ..) | (false, false, true) if spun < 1.0 => Key::Wind,
            (false, true, _) if spun > 0.0 => Key::Back,
            _ => Key::Rest,
        }
    }

    fn cogs(&self) -> Input {
        let (w, x, z) = (self.b.w, self.x, self.z - AXIS);
        let nave = &self.floor.clock.nave;
        let hands = self.keys(&nave.arbor, self.mesh(), nave.alone);
        let spun = nave::spun(w);
        let side = 3.4 * if z.abs() > 1.2 { z.signum() } else if self.b.lane == 0.0 { 1.0 } else { self.b.lane };
        let (ashore, meet) = (spun > 0.97, spun < 0.03);
        let go = match x {
            _ if !w.can(Skill::Pound) && x < SHORES[0] => self.go(5.6, 0.0, 4.4),
            // 트인 곳이 오기 전에는 뭍의 끝에서 기다린다.
            _ if x < SHORES[0] + 1.0 && !ashore => self.go(6.0, 0.0, AXIS + side),
            _ if x < COGS[0] - 8.0 && ashore => self.b.walk(self.at(COGS[0] - 5.6, 0.0, AXIS + side)),
            _ if x < PINCH[1] + 1.0 && meet && x > COGS[0] => self.b.walk(self.at(COGS[1] - 5.6, 0.0, AXIS + side)),
            _ if x > COGS[1] && ashore => self.b.walk(self.at(SHORES[1] + 4.0, 0.0, AXIS + side)),
            // 문턱에 걸쳐 서면 톱니가 돌지 못하므로 안으로 들어선다. 톱니와 함께 도는 동안에는 홈에서 비켜 있기만 한다.
            _ if (COGS[0] + 9.0..COGS[1] - 9.0).contains(&x) => self.b.walk(self.at(if x < PINCH[0] { COGS[0] + 7.0 } else { COGS[1] - 7.0 }, 0.0, AXIS + side)),
            _ => {
                let n = usize::from(x > PINCH[0]);
                let mid = self.at(COGS[n], 0.0, AXIS);
                let set = &self.floor.sets[nave.cogs[n]];
                let way = set.at(set.value, (mid + nave::mouth(n), glam::Quat::IDENTITY)).0 - mid;
                // 홈의 어느 쪽에 섰는지와 가운데에서 떨어진 만큼.
                let (across, off) = (way.cross(Vec3::Y), self.p().pos - mid);
                let flank = if off.dot(across) < 0.0 { -3.4 } else { 3.4 };
                let spot = mid + way * off.dot(way).clamp(5.0, 7.0) + across * flank;
                if (spot - self.p().pos).with_y(0.0).length() > 0.9 { self.b.walk(spot) } else { Input::default() }
            }
        };
        Input { spell: hands.spell, other: hands.other, ..go }
    }

    fn hall(&self) -> Input {
        let lane = self.b.lane;
        match self.x {
            ..SHORE_END => self.cogs(),
            // 공에서 내려설 때까지는 공을 모는 규칙이 이어진다.
            x if x < 151.0 || x < 160.0 && self.p().ride.is_some() => {
                // 큰 톱니의 빈 쪽으로 공을 튼다.
                let clear = if (97.0..117.0).contains(&self.x) { -4.6 } else { 4.6 };
                let far = |x| self.at(x, 0.0, 0.0).x;
                let ride = self.b.ride([far(62.0), far(78.0)], self.at(65.0, 0.0, 0.0), [far(77.5), far(151.0)], clear);
                // 아직 톱니에 남은 짝이 있으면 제 태엽을 거들어 준다.
                let hands = if self.x < nave::REACH { self.keys(&self.floor.clock.nave.arbor, self.mesh(), false) } else { Input::default() };
                Input { spell: hands.spell, ..ride }
            }
            ..177.5 => self.carousel(),
            _ if self.b.on(WHEEL) || self.x > 217.0 => {
                // 끼워 둔 공을 돌아간다.
                let far = |x| self.at(x, 0.0, 0.0).x;
                let ball = self.b.ball([far(205.0), far(216.0)]).map_or(1.0, |b| b.z);
                if self.x < 218.0 { self.b.walk(self.at(219.0, 0.0, if ball > 0.0 { -4.0 } else { 4.0 } + lane)) } else { self.go(226.0, 0.0, lane * 0.4) }
            }
            _ => {
                let far = |x| self.at(x, 0.0, 0.0).x;
                self.b.ride([far(188.0), far(206.0)], self.at(190.5, 0.0, 1.0), [far(205.5), far(230.0)], if self.x < 208.0 { 5.0 } else { 0.0 })
            }
        }
    }

    /// 구덩이를 도는 발판. 서쪽 뭍으로 오는 것에 올라타 동쪽 뭍에서 내린다.
    fn carousel(&self) -> Input {
        let (p, nave) = (self.p(), &self.floor.clock.nave);
        let hub = self.at(HUB.x, 0.0, HUB.z);
        let plate = |k: usize, later: f32| {
            let (b, _, _) = self.floor.sets[nave.ferry].blocks[k];
            let turn = glam::Quat::from_rotation_y(std::f32::consts::TAU * later / nave::ROUND as f32);
            hub + turn * (self.b.w.level.blocks[b].center - hub).with_y(0.0)
        };
        let shore = self.at(180.5, 0.0, HUB.z);
        if self.x < 160.1 && !self.air {
            // 뛰어서 닿을 때 발판이 서쪽 끝에 있을 것을 고른다.
            let come = (0..3).map(|k| plate(k, 24.0)).find(|s| (s.x - hub.x) < -SPOKE_NEAR);
            let wait = self.at(158.9, 0.0, HUB.z);
            return match come {
                Some(spot) if self.x > 158.0 => Input { jump: self.b.hop(true), ..self.b.walk(spot) },
                _ => self.go(wait.x - SPANS[HALL][0], 0.0, HUB.z + self.b.lane * 0.8),
            };
        }
        let near = (0..3).map(|k| plate(k, 0.0)).min_by(|a, b| a.distance(p.pos).total_cmp(&b.distance(p.pos))).expect("발판은 셋이다");
        // 두 번 뛰면 동쪽 끝에 닿기 전에도 뭍에 이른다.
        let east = near.x - hub.x > if self.b.w.can(Skill::DoubleJump) { 3.0 } else { SPOKE_NEAR };
        let on = (near - p.pos).with_y(0.0).length();
        if self.x > 176.0 || east && !self.air || self.air && self.x > HUB.x && p.vel.x > 0.0 {
            return Input { jump: self.b.hop(east && self.x < 176.2) || self.again(self.y < 0.6), ..self.b.walk(shore) };
        }
        Input { jump: self.b.hop(false) || self.again(self.y < 0.6 && on > 1.2), ..if on > 0.8 || self.air { self.b.walk(near) } else { Input::default() } }
    }

    /// 저울이 지금 해야 할 일. 누가 물어도 답이 같아야 태엽이 엇갈리지 않는다.
    fn weigh(&self) -> Key {
        let w = self.b.w;
        let (pans, was) = (w.pans(), self.floor.clock.well.hauls);
        let who = |n: usize| w.players[rider(w, n)].as_ref();
        if w.players.iter().flatten().all(|p| p.pos.y > TOP - 0.2) {
            return if self.b.on(CHIME) { Key::Rest } else { Key::Strike };
        }
        // 이대로 오르면 곧 톱날에 닿을 때는, 톱날이 지나거나 탄 사람이 비킬 때까지 멈춘다.
        let sawn = |n: usize| who(n).is_some_and(|p| self.b.struck(p.pos, Vec3::Y * (TRAVEL * 60.0 / HOIST as f32), [0, 20], false));
        // 접시의 가운데에 바로 선 다음에 올린다.
        let ready = |n: usize| w.aboard(n, rider(w, n)) && !w.aboard(n, 1 - rider(w, n)) && pans[n] < w.most(n) - 0.01 && !sawn(n);
        // 올리던 것을 멈춤쇠까지 마저 올리고, 다음은 낮은 쪽이다.
        let low = usize::from(pans[1] < pans[0]);
        match was.into_iter().chain([low, 1 - low]).find(|&n| ready(n)) {
            // 혼자면 제 태엽으로, 둘이면 짝의 태엽으로 오른다.
            Some(n) if (rider(w, n) == 0) == w.solo() => Key::Wind,
            Some(_) => Key::Back,
            None if !self.b.on(PLUG) && w.can(Skill::Hook) && w.players.iter().flatten().all(|p| p.pos.y > UNDER) => Key::Strike,
            None => Key::Rest,
        }
    }

    fn well(&self) -> Input {
        let (x, y) = (self.x, self.y);
        let hands = self.keys(&self.floor.clock.well.arbor, self.weigh(), self.b.w.solo());
        let go = self.climb_well(x, y);
        Input { spell: hands.spell, other: hands.other, ..go }
    }

    /// 태엽을 뺀 몸놀림.
    fn climb_well(&self, x: f32, y: f32) -> Input {
        let (w, i, lane) = (self.b.w, self.b.i, self.b.lane);
        let v = |x, y| self.at(x, y, 0.0);
        let (pans, stood) = (w.pans(), self.p().stood);
        if self.p().hook.is_some() {
            return Input::default();
        }
        if stood > TOP - 0.5 {
            return if self.b.on(CHIME) { self.go(8.0, TOP, lane * 0.3) } else if x > MIDDLE { self.land(v(16.0, TOP)) } else { self.go(12.5 + lane, TOP, 0.0) };
        }
        // 혼자면 문에서 가까운 접시부터 타고, 멈춤쇠에 걸릴 때마다 낮은 접시로 건너뛴다. 꼭대기에서는 문이 있는 서쪽이다.
        let n = if !w.solo() {
            (0..2).find(|&n| rider(w, n) == i).expect("둘이면 저마다 하나다")
        } else if (pans[0] - pans[1]).abs() > LEAD - 0.1 {
            usize::from(pans[1] < pans[0])
        } else if pans[1] > REST + TRAVEL - 0.2 {
            0
        } else {
            (0..2).find(|&n| w.aboard(n, i)).unwrap_or(0)
        };
        // 구슬은 서쪽에 탄 사람이 얻는다. 혼자면 어느 쪽이든 간다.
        let orb = !w.can(Skill::Hook) && (n == 0 || w.solo()) && stood > NICHE - 0.8 && (pans[n] > NICHE - 0.8 || stood < NICHE + 0.2 && x < 22.0);
        // 태엽을 감던 톱니가 다 들어간 다음에 내린다.
        let orb = orb && !(w.aboard(0, i) && self.floor.clock.well.cogs[0].up > 0.0);
        if orb && x > PANS[0] - 1.5 && x < PANS[1] + 3.0 {
            // 틈 위의 톱날에 닿지 않게 낮게 건넌다. 서쪽 접시가 낮으면 그냥 내려선다.
            let edge = w.aboard(1, i) && x < PANS[1] - 1.8 && pans[0] > stood - 0.5;
            return Input { jump: edge && !self.air && !self.p().held.jump, ..self.b.walk(v(PANS[0] - 3.0, stood)) };
        }
        if orb {
            return self.go(12.5, NICHE, 0.0);
        }
        // 꼭대기에서는 어느 접시에서든 고리에 건다.
        if let Some(n) = (0..2).find(|&n| w.aboard(n, i) && pans[n] > REST + TRAVEL - 0.2 && (n == 0 || !w.solo())) {
            return self.sling(v(PANS[n] - 0.5, pans[n]), w.level.hooks.iter().find(|h| h.pos.y > TOP && h.pos.x < v(MIDDLE, 0.0).x).expect("꼭대기의 고리다").pos, true);
        }
        if w.aboard(n, i) {
            let top = pans[n];
            let cog = self.floor.clock.well.cogs[n];
            // 다음 톱날이 막지 않는 쪽으로 미리 비킨다. 짝을 올리는 동안에는 톱니를 한 번에 넘기 좋은 가운데에 가깝게 선다.
            let next = SAWS.iter().filter(|t| t.0 == n && t.1 + TOOTH > top).min_by(|a, b| a.1.total_cmp(&b.1));
            let side = next.filter(|t| t.1 < top + 4.5).map_or(0.0, |t| -t.2 * if cog.up > 0.0 { 0.35 } else if self.air { 2.1 } else { 1.5 });
            // 멈춤쇠에 걸려 있는 동안 쓸고 오는 톱날과, 짝을 올리는 동안 홈을 달려오는 톱니는 뛰어넘는다.
            let run = cog.up == 1.0 && (3..14).any(|k| (cog.x(k as f32) + PANS[n] - x).abs() < HOOP + RADIUS + 0.1);
            let swept = self.floor.clock.well.hauls != Some(n) && (run || self.b.struck(self.p().pos, Vec3::ZERO, [0, 15], false));
            return Input { jump: self.b.hop(swept), ..self.b.walk(v(PANS[n] + side, top)) };
        }
        if self.air && y > TOP - 6.0 && !(w.solo() && pans[0] < REST + TRAVEL - 0.2) {
            return self.land(v(15.0, TOP));
        }
        // 멈춤쇠에 걸린 높은 접시에서 낮은 접시로. 틈의 톱날이 비킨 때에 걸어 내려서거나 뛰어넘어, 톱날이 닿지 않는 바깥쪽에 선다.
        if w.solo() && w.aboard(1 - n, i) {
            let way = (PANS[n] - PANS[1 - n]).signum();
            let far = (x - PANS[1 - n]) * way;
            let clear = |x: f32, y: f32, arc: bool| !self.b.struck(self.p().pos, Vec3::new(way * x, y, 0.0), [0, 57], arc);
            // 딛고 선 높이의 톱날이 안쪽을 막으면, 바깥쪽에서 곧게 솟았다가 가장 높은 데서 한 번 더 뛰어 넘는다.
            let beside = SAWS.iter().any(|t| t.0 == 1 - n && t.2 == way && (t.1 - stood - RADIUS).abs() < TOOTH + RADIUS + 0.4);
            let (walk, leap) = (clear(6.5, (pans[n] - stood) * 1.3, false), clear(6.5, 0.0, true));
            let top = self.air && far < 1.7 && self.p().vel.y < 2.0;
            let goes = if self.air { !top || leap } else { far > 1.7 || far > 0.9 && (walk || leap) };
            let hop = if top { self.again(leap) } else { self.b.hop(goes && !walk || beside && far < -1.2) };
            let aim = if goes { v(PANS[n] + way * 1.4, pans[n]) } else { v(PANS[1 - n] + way * if beside || self.air { -1.5 } else { 1.3 }, pans[1 - n]) };
            return Input { jump: hop, ..self.b.walk(aim) };
        }
        // 탈 접시가 발밑에 오면 건너간다. 짝의 접시에서는 틈의 톱날을 넘어 바로 뛴다.
        if w.aboard(1 - n, i) && (pans[n] - stood).abs() < 0.9 {
            let edge = (x - PANS[1 - n]) * (PANS[n] - x).signum() > 1.6;
            return Input { jump: self.b.hop(edge), ..self.b.walk(v(PANS[n], pans[n])) };
        }
        if w.solo() && self.air && x > PANS[0] && x < PANS[1] {
            return Input { jump: self.b.hop(false), ..self.b.walk(v(PANS[n] + (PANS[n] - MIDDLE).signum() * 1.4, pans[n])) };
        }
        if (pans[n] - stood).abs() < 0.9 || self.air {
            return self.to(v(PANS[n], pans[n]));
        }
        let (wait, floor) = match stood {
            ..4.0 => ([20.0, 40.0][n], 0.0),
            ..NICHE_TOP => ([20.5, 39.5][usize::from(x > MIDDLE)], NICHE),
            _ => ([20.6, 39.4][usize::from(x > MIDDLE)], 31.5),
        };
        // 짝의 접시에 섰으면 그대로 기다린다.
        if w.aboard(1 - n, i) { self.b.walk(v(PANS[1 - n], pans[1 - n])) } else { self.go(wait, floor, 0.0) }
    }

    /// 두 바늘에 할 일. 갈 데는 `dial::next`가 정한다.
    fn hour(&self) -> Key {
        let (w, value) = (self.b.w, dial::hour(self.b.w));
        let Some(goal) = dial::next(w) else { return Key::Rest };
        let off = goal - value;
        if off.abs() < 0.008 {
            let bell = dial::aligned(value).filter(|&n| !dial::rung(w)[n] && dial::manned(w, n));
            return if bell.is_some() { Key::Strike } else { Key::Rest };
        }
        // 이대로 돌면 톱날에 닿고 그대로 있으면 안 닿을 때는 기다린다.
        let pace = if off > 0.0 { 1.0 } else { -2.0 } / dial::LAP as f32;
        let hit = |pace: f32| (0..2).filter(|&i| dial::aboard(w, i) == Some(0)).any(|i| {
            let off = w.players[i].as_ref().map_or(Vec3::ZERO, |p| p.pos - dial::tip(0, value));
            (0..42).step_by(2).any(|t| {
                let at = dial::tip(0, (value + pace * t as f32).clamp(0.0, 1.0)) + off;
                self.floor.sharp(w.tick + t).any(|(b, radius)| b.distance(at) < radius + RADIUS + 0.2)
            })
        });
        if hit(pace) && !hit(0.0) { Key::Rest } else if off > 0.0 { Key::Wind } else { Key::Back }
    }

    fn dial(&self) -> Input {
        let (w, i, lane) = (self.b.w, self.b.i, self.b.lane);
        let value = dial::hour(w);
        let hands = self.keys(&self.floor.clock.dial.arbor, self.hour(), w.solo());
        let (on, rung) = (dial::aboard(w, i), dial::rung(w));
        let meet = HOPS.iter().any(|h| (h - value).abs() < 0.02);
        // 짝과 같은 바늘에 탔으면 1P가, 혼자 시침에 남았으면 그 사람이 건너뛴다.
        let mate = if w.solo() { on == Some(1) } else { i == 0 && on.is_some() && on == dial::aboard(w, 1) };
        let go = match on {
            _ if rung[2] && self.y > NOON - 0.5 => self.b.walk(self.at(HUB_X + lane, NOON, -3.4)),
            Some(n) if mate && meet && (n == 1 || !(rung[0] && rung[1])) => {
                let to = dial::tip(1 - n, value);
                let edge = (self.p().pos.x - dial::tip(n, value).x) * (to.x - self.p().pos.x).signum() > dial::DECK[n] - 0.7;
                Input { jump: self.b.hop(edge && !self.air) || self.again(self.y < to.y + 0.2), ..self.b.walk(to) }
            }
            // 공중에서는 건너뛰던 바늘로 마저 간다.
            // 바깥쪽을 막은 톱날을 지날 때는 축 쪽으로 비켜선다.
            Some(0) if (0.15..0.29).contains(&(value - 0.5).abs()) => self.b.walk(dial::tip(0, value) + Vec3::X * ((0.5 - value).signum() * 1.4 + lane * 0.3)),
            Some(n) => self.b.walk(dial::tip(n, value) + Vec3::X * lane * 0.7),
            None if self.air && self.y > 1.0 => {
                let near = (0..2).map(|n| dial::tip(n, value)).min_by(|a, b| (a.x - self.p().pos.x).abs().total_cmp(&(b.x - self.p().pos.x).abs())).expect("바늘은 둘이다");
                let to = if meet && self.p().vel.x.abs() > 2.0 { (0..2).map(|n| dial::tip(n, value)).find(|t| (t.x - self.p().pos.x) * self.p().vel.x > 0.0).unwrap_or(near) } else { near };
                Input { jump: self.b.hop(false) || self.again(self.y < to.y + 0.2), ..self.b.walk(to) }
            }
            None if self.y > NOON - 1.0 => if (value - HOURS[2]).abs() < 0.008 { self.b.walk(dial::tip(0, value)) } else { Input::default() },
            // 내려오는 발판의 밑에 서면 끼므로 발판이 오는 쪽의 맞은편에서 기다린다.
            None if value > 0.012 && value < 0.988 => self.go(HUB_X + if value > 0.5 { -4.5 } else { 4.5 } + lane, 0.0, 0.0),
            None => self.go(HUB_X + lane * 0.7, 0.35, 0.0),
        };
        Input { spell: hands.spell, other: hands.other, ..go }
    }

    fn pendulum(&self) -> Input {
        let (p, lane) = (self.p(), self.b.lane);
        let grounded = !self.air;
        match self.x {
            ..19.5 if self.y > 6.9 && self.x > 11.9 => self.ride(TOWER_LIFTS[1], self.at(13.8, 7.0, 1.0), self.at(22.0, 12.0, lane)),
            ..19.5 => self.ride(TOWER_LIFTS[0], self.at(6.6, 0.0, 1.0), self.at(14.0, 7.0, 1.0)),
            ..65.0 if self.y > 2.0 => self.go(if self.x > 56.0 { 68.0 } else { self.x + 7.0 }, if self.x > 56.0 { 0.0 } else if self.x < 48.0 { self.y } else { 12.0 }, lane),
            ..89.0 => {
                let jump = grounded && self.x > 67.8 || !grounded && p.vel.y > 0.0;
                let hook = self.b.w.pick_hook(p.pos, p.facing).is_some_and(|h| h.x > p.pos.x + 2.0);
                Input { jump, special: !grounded && p.hook.is_none() && hook && self.b.w.tick.is_multiple_of(2), ..self.b.walk(self.at(90.5, 0.0, 0.0)) }
            }
            ..GREAT_END => {
                let hands = self.keys(&self.floor.clock.sway.arbor, self.push(), self.floor.clock.sway.alone);
                Input { spell: hands.spell, other: hands.other, ..self.great() }
            }
            ..195.0 => self.go((self.x + 8.0).min(195.0), self.y, lane * 0.4),
            _ => self.go(195.0, 0.0, lane * 0.4),
        }
    }

    /// 큰 추에 할 일. 가는 쪽의 태엽을 쥐어 키우고, 모두 건넜으면 함께 당겼다 놓는다.
    fn push(&self) -> Key {
        let sway = &self.floor.clock.sway;
        let turning = (sway.beat % 0.5 - 0.25).abs() > 0.235;
        match () {
            _ if self.b.on(TOCK) || sway.slam.is_some() => Key::Rest,
            _ if sway.power >= sway::WIDE && sway::landed(self.b.w) => Key::Strike,
            _ if turning => Key::Rest,
            _ if sway::eastward(sway.beat) => Key::Wind,
            _ => Key::Back,
        }
    }

    /// 추가 뭍에 닿을 만큼 커지면 올라타 건넌다.
    fn great(&self) -> Input {
        let p = self.p();
        let lane = self.b.lane * 1.2;
        let [west, east] = GAP;
        if self.x > east + 0.3 && !self.air {
            return if self.b.on(TOCK) { self.go(143.0, 0.0, self.b.lane * 0.5) } else { self.b.walk(self.at(134.5, 0.0, lane)) };
        }
        let (car, soon) = (self.top(CAR, 0) + Vec3::Z * lane, self.top(CAR, 26) + Vec3::Z * lane);
        let bank = |x: f32| self.at(x, 0.0, 0.0).x;
        let hop = |goal: Vec3, now: bool| Input { jump: if self.air { p.vel.y > 0.0 || self.again(self.y < goal.y + 0.4) } else { now }, ..self.b.walk(goal) };
        if self.x > west - 0.3 {
            // 추가 건너편에 다가갈 때 뛰어내린다.
            let leave = car.x > bank(east) - CAR_HALF - 3.4 && soon.x > car.x - 1.0;
            if leave || p.pos.x > car.x + CAR_HALF {
                return hop(self.at(east + 3.0, 0.0, lane), p.pos.x > car.x + CAR_HALF - 1.0);
            }
            return hop(car, false);
        }
        let near = soon.x - CAR_HALF < bank(west) + 2.4;
        hop(if near { soon } else { self.at(west - 1.4, 0.0, lane) }, near && self.x > west - 1.0)
    }

    /// 통에 할 일. 토막을 오르는 사람이 있으면 붙들고, 쉬는 이에서 길이 트이기를 기다리는 사람만 있으면 재촉한다.
    fn drum(&self) -> Key {
        let w = self.b.w;
        let on = |p: &Player| if p.ground.is_some() { tune::tooth(w, p.pos) } else { (1..tune::TEETH).find(|&n| (tune::height(n) - p.stood).abs() < 0.3 && (p.pos - self.at(tune::AXIS.x, p.pos.y, 0.0)).length() < tune::RIM.0) };
        let who: Vec<_> = w.players.iter().flatten().filter(|p| p.active()).map(|p| (p, on(p))).collect();
        let climbs = who.iter().filter_map(|w| w.1).find(|&n| !tune::rests(n) && n < tune::TEETH - 1);
        match climbs {
            // 오르던 토막을 빗이 막고 있으면 지나갈 때까지 둔다.
            Some(n) if tune::blocked(w, n) => Key::Wind,
            // 둘이면 붙드는 김에 함께 조였다 놓아 빗을 튕겨 낸다.
            Some(_) if !w.solo() => Key::Strike,
            Some(_) => Key::Back,
            None if tune::gathered(w) || who.iter().any(|(p, _)| p.ground.is_none()) => Key::Rest,
            // 길이 트인 사람부터 보낸다.
            None if who.iter().any(|(_, n)| n.is_some_and(|n| n < tune::TEETH - 1 && !tune::blocked(w, n) && !self.ahead(n))) => Key::Rest,
            None if who.iter().any(|(p, n)| !tune::atop(p.pos) && n.is_none_or(|n| tune::blocked(w, n))) => Key::Wind,
            None => Key::Rest,
        }
    }

    /// `n`번 이보다 한참 밑에 짝이 있는지.
    fn ahead(&self, n: usize) -> bool {
        self.b.w.players.iter().flatten().any(|p| p.stood < tune::height(n) - 1.0)
    }

    fn orgel(&self) -> Input {
        let (p, w, tune) = (self.p(), self.b.w, &self.floor.clock.tune);
        let axis = self.at(tune::AXIS.x, p.pos.y, 0.0);
        let hands = self.keys(&tune.arbor, self.drum(), w.solo());
        if tune::atop(p.pos) {
            if self.b.on(SONG) {
                return self.b.walk(self.at(tune::AXIS.x + self.b.lane, tune::DRUM.1, -3.4));
            }
            // 먼저 오른 사람도 짝이 다 오를 때까지 통을 붙들어 준다.
            if !tune::gathered(w) {
                return Input { spell: hands.spell, ..self.b.walk(self.at(tune::AXIS.x + self.b.lane, tune::DRUM.1, 1.0)) };
            }
            let (n, left) = tune::due(tune.beat + 1);
            let now = (-2..=0).contains(&left) && tune.beat > 60;
            let own = tune::NOTES[n] == self.b.i;
            let stand = self.b.walk(self.at(tune::AXIS.x + self.b.lane * 2.0, tune::DRUM.1, 1.5));
            return Input { spell: now && own, other: now && !own && w.solo(), ..stand };
        }
        // `n`번 이가 `later`틱 뒤에 있을 자리.
        let foot = |n: usize, later: f32| tune::around(tune::angle(n, tune.turn + tune.pace * later / tune::LAP as f32), 10.9 + self.b.lane * 0.7, tune::height(n));
        let on = tune::tooth(w, p.pos).filter(|_| !self.air);
        let next = (0..tune::TEETH).find(|&n| tune::height(n) > p.stood + 0.2);
        // 벽에 붙은 단에서는 나란한 이로 건너간다.
        let ledge = tune::LEDGES.iter().map(|l| l.1).find(|&n| (tune::height(n) - p.stood).abs() < 0.1 && on.is_none() && (p.pos - axis).length() > 13.4);
        let go = match (on, ledge.or(next)) {
            (Some(n), _) if n == tune::TEETH - 1 => self.b.walk(self.at(tune::AXIS.x, tune::DRUM.1, 0.0)),
            // 토막 하나를 넘게 뒤처진 짝은 기다려 준다.
            (Some(n), _) if tune::rests(n) && (tune::blocked(w, n) || tune.pace > 1.3 || self.ahead(n)) => {
                let rest = foot(n, 0.0);
                if rest.distance(p.pos) > 1.2 { self.b.walk(rest) } else { Input::default() }
            }
            (_, None) => self.b.walk(axis),
            (_, Some(n)) => {
                let far = |later| (foot(n, later) - p.pos).with_y(0.0).length();
                let floor = on.is_none() && !self.air;
                if floor && far(30.0) > if ledge.is_some() { 6.5 } else { 7.0 } {
                    // 벽을 따라 이를 마중 나간다.
                    let out = (p.pos - axis).normalize_or(Vec3::NEG_X);
                    let wait = if ledge.is_some() { axis + out * 15.6 } else { axis + glam::Quat::from_rotation_y(0.35) * out * 16.4 };
                    if ledge.is_none() && p.stood < 0.9 { self.to(wait.with_y(tune::RIM.1)) } else if wait.distance(p.pos) > 0.8 { self.b.walk(wait) } else { Input::default() }
                } else {
                    // 이의 밑을 들이받지 않게, 다 솟을 때까지는 가장자리 밖에서 오른다.
                    let goal = foot(n, if self.air { 10.0 } else { 36.0 });
                    let under = self.air && self.y < goal.y - 0.1 && far(0.0) < 3.1;
                    let near = far(0.0).min(far(36.0)) < 5.7 || on.is_none();
                    Input { jump: self.b.hop(near) || self.again(self.y < goal.y + 0.1 && far(0.0) > 1.2), ..if under { Input::default() } else { self.b.walk(goal) } }
                }
            }
        };
        Input { spell: hands.spell, other: hands.other, ..go }
    }

    /// 끝자리가 `spot`인 분신의 번호.
    fn figure(&self, spot: Vec3) -> Option<usize> {
        (0..2).find(|&n| self.floor.clock.echo.figures[n].as_ref().is_some_and(|f| f.last().distance(spot) < 1.4))
    }

    /// `spot`까지 달려가 거기에 `n`번 분신을 남긴다. `from`이 있으면 거기서부터 태엽을 쥐고 달린다.
    fn leave(&self, n: usize, from: Option<Vec3>, spot: Vec3) -> Input {
        let (p, own) = (self.p(), n == self.b.i);
        let on = self.floor.clock.echo.notes[n].is_some();
        let near = |at: Vec3| (at - self.b.feet()).with_y(0.0).length() < 0.6 && !self.air;
        // 짝의 태엽은 한 번 눌러 켜고 다시 눌러 끈다.
        let press = |now: bool| if own { Input { spell: now, ..Input::default() } } else { Input { other: now != on && !p.held.other, ..Input::default() } };
        let ends = near(spot);
        let hand = press(if on { !ends } else { ends && from.is_none() || from.is_some_and(near) });
        let go = match from {
            Some(from) if !on && !near(from) => self.to(from),
            _ if ends => Input::default(),
            _ => self.to(spot),
        };
        Input { spell: hand.spell, other: hand.other, ..go }
    }

    /// `spot`에 선 분신의 쟁반을 디디고 `goal`의 턱 위로 오른다.
    fn step_up(&self, spot: Vec3, goal: Vec3) -> Input {
        let (plate, away) = (spot + Vec3::Y * echo::PLATE.0, (self.p().pos - spot).with_y(0.0).length());
        let way = (goal.x - spot.x).signum();
        let edge = (goal.x - self.p().pos.x) * way;
        if self.y > goal.y - 0.1 && edge < 4.0 {
            return Input { jump: self.b.hop(false), ..self.b.walk(goal) };
        }
        let high = self.p().stood > plate.y - 0.3;
        if self.air {
            // 쟁반에서 뛰었으면 곧게 솟았다가 턱보다 높아진 다음에 들어간다.
            let up = high && self.y > goal.y - 1.6;
            return Input { jump: self.b.hop(false) || self.again(high || self.y < plate.y), ..self.b.walk(if up { goal } else { plate }) };
        }
        if high {
            return Input { jump: self.b.hop(away < 0.6), ..self.b.walk(plate) };
        }
        Input { jump: self.b.hop(away < 0.8), ..self.go(spot.x - SPANS[BELT][0], spot.y, 0.0) }
    }

    fn belt(&self) -> Input {
        let (w, x, i, lane) = (self.b.w, self.x, self.b.i, self.b.lane);
        let echo = &self.floor.clock.echo;
        let at = |x: f32, y: f32| self.at(x, y, 0.0);
        let part = |p: &Player| (p.pos.x - SPANS[BELT][0], p.stood);
        // 같은 데 있는 짝. 있으면 1P가 분신을 남긴다.
        let mate = w.players[1 - i].as_ref().map(part);
        let with = |low: f32, from: f32| mate.is_some_and(|(x, y)| y > low - 0.5 && x > from);
        let lead = |low: f32, from: f32, to: f32| i == 0 || !mate.is_some_and(|(x, y)| (y - low).abs() < 3.0 && x > from && x < to);
        let stood = self.p().stood;
        if stood > HIGH - 0.5 && (!self.air || self.y > HIGH - 1.0) {
            if self.b.on(HOUR) {
                return if x < ALTAR.0[0] { self.up_altar(0, ALTAR.0[0]) } else { self.go(114.5, HIGH, lane * 0.3) };
            }
            return self.altar(with(HIGH, STEPS[2].0));
        }
        let base = STEPS[1].1;
        if stood > base - 0.5 && (!self.air || self.y > base - 1.0) {
            let tray = self.floor.sets[echo.tray].value;
            let walks = (0..2).find(|&n| echo.figures[n].as_ref().is_some_and(|f| echo::weighs(1, f.last()) && f.first().distance(f.last()) > 2.6));
            let aboard = (x - TRAY.0).abs() < TRAY.1;
            // 저울에 눌러앉은 석상이 있으면 승강판이 내려오지 않으므로 남긴 사람이 다른 데로 옮긴다.
            let stuck = (0..2).find(|&n| (n == i || w.solo()) && echo.figures[n].as_ref().is_some_and(|f| echo::weighs(1, f.last()) && Some(n) != walks));
            return match () {
                // 떠난 승강판 밑에 들어섰으면 우묵한 자리에서 뛰어 나온다.
                _ if (x - TRAY.0).abs() < TRAY.1 + 0.9 && self.y < base + tray * (HIGH - base) - 0.3 => Input { jump: self.b.hop(true), ..self.b.walk(at(81.0, base)) },
                _ if !aboard && !self.air && walks.is_some() && stuck.is_some() => self.leave(stuck.expect("방금 보았다"), None, self.b.feet()),
                _ if aboard && self.y > HIGH - 0.8 => self.b.walk(at(92.0, HIGH)),
                _ if aboard => self.b.walk(at(TRAY.0 + lane * 0.8, base)),
                _ if walks.is_none() && lead(base, STEPS[1].0, TRAY.0) => self.leave(i, Some(at(67.0, base)), at(echo::PANS[1].0, base)),
                _ if walks.is_none() => self.go(68.4, base, lane),
                _ if tray < 0.02 && x > 80.0 => self.b.walk(at(TRAY.0 + lane * 0.8, base)),
                _ => self.go(82.4, base, lane),
            };
        }
        // 턱 둘은 한 사람이 남긴 분신을 함께 디딘다.
        for (n, low) in [(1, STEPS[0].1), (0, 0.0)] {
            let (edge, top) = STEPS[n];
            let spot = at(edge - 1.6, low);
            if stood < low - 0.5 || n == 0 && x < PIT[1] {
                continue;
            }
            return match self.figure(spot) {
                Some(_) => self.step_up(spot, at(edge + 2.0, top)),
                None if lead(low, edge - 11.0, edge) => self.leave(i, None, spot),
                None => self.go(edge - 4.4, low, 0.0),
            };
        }
        if x > echo::GATE + 0.6 {
            return self.go(45.0, 0.0, lane * 0.4);
        }
        match self.figure(at(echo::PANS[0].0, 0.0)) {
            None if lead(0.0, -1.0, echo::GATE) => self.leave(i, None, at(echo::PANS[0].0, 0.0)),
            _ if self.floor.sets[echo.gate].value > 0.6 => self.go(27.0, 0.0, lane * 0.4),
            _ => self.go(21.0, 0.0, lane * 0.4),
        }
    }

    /// 서쪽(0)이나 동쪽(1) 저울의 분신을 디디고 제단에 오른다.
    fn up_altar(&self, side: usize, edge: f32) -> Input {
        let pan = echo::pan([2, 4][side]);
        if self.figure(pan).is_none() {
            return self.leave(self.b.i, None, pan);
        }
        self.step_up(pan, self.at(edge + if side == 0 { 1.4 } else { -1.4 }, ALTAR.1, 0.0))
    }

    /// 제단의 세 저울. 서쪽에 분신 하나를 남기고 넘어가, 동쪽에 하나를 더 남기고 다시 올라 꼭대기를 누른다.
    fn altar(&self, both: bool) -> Input {
        let (w, x, i) = (self.b.w, self.x, self.b.i);
        // 혼자면 제 분신이 서쪽, 짝의 분신이 동쪽이다. 둘이면 1P가 서쪽, 2P가 동쪽을 맡는다.
        let (west, east) = if w.solo() { (i, 1 - i) } else { (0, 1) };
        let [low, high] = ALTAR.0;
        let set = [2, 4].map(|n| self.figure(echo::pan(n)).is_some());
        let mine = |n: usize| w.solo() || n == i;
        if !both && !w.solo() {
            return self.go(92.4, HIGH, 0.0);
        }
        if self.p().stood > ALTAR.1 - 0.5 && (!self.air || self.y > ALTAR.1 - 0.6) {
            let top = self.at(echo::PANS[3].0 + self.b.lane * 0.6, ALTAR.1, 0.0);
            return match set {
                [true, false] if mine(east) => self.b.walk(self.at(high + 1.8, HIGH, 0.0)),
                [false, _] if mine(west) => self.b.walk(self.at(low - 1.8, HIGH, 0.0)),
                _ => self.b.walk(top),
            };
        }
        match x < (low + high) / 2.0 {
            true if set[0] => self.up_altar(0, low),
            true if mine(west) => self.leave(west, None, echo::pan(2)),
            true => self.go(91.6, HIGH, 0.0),
            false if set[1] => self.up_altar(1, high),
            // 서쪽을 맡은 사람이 동쪽에 있어도 여기서 디딜 분신부터 남긴다.
            false if mine(east) => self.leave(east, None, echo::pan(4)),
            false if !with_mate(w, i, high) => self.leave(i, None, echo::pan(4)),
            false => self.go(106.4, HIGH, 0.0),
        }
    }

    /// 종 다섯이 걸린 축에 할 일. 가장 낮은 사람부터 들어 올린다.
    fn peal(&self) -> Key {
        let (w, peal) = (self.b.w, &self.floor.clock.peal);
        if belfry::ready(w) && !self.b.on(TOLL) {
            // 다 당겨졌으면 놓는다.
            return if peal.drawn < belfry::DRAWN { Key::Hold } else { Key::Rest };
        }
        let on = |i: usize, p: &Player| belfry::aboard(w, i).or_else(|| (p.ground.is_none() && p.stood > 0.5).then(|| (0..belfry::BELLS).min_by(|&a, &b| (belfry::deck(a, peal.swing).y - p.stood).abs().total_cmp(&(belfry::deck(b, peal.swing).y - p.stood).abs())).expect("종은 다섯이다")));
        let who = w.players.iter().enumerate().filter_map(|(i, p)| Some((p.as_ref()?, i))).filter(|(p, _)| p.active() && p.stood < belfry::TOP - 0.2 && p.pos.x < self.at(belfry::YARD[1], 0.0, 0.0).x);
        let Some((p, i)) = who.min_by(|a, b| a.0.stood.total_cmp(&b.0.stood)) else { return Key::Rest };
        // 바닥과 서쪽의 단에서는 동쪽 종이 다 내려와야 탄다.
        let up = on(i, p).is_some_and(|k| k.is_multiple_of(2));
        let goal = if up { 1.0 } else { 0.0 };
        let pace = if up { 1.0 } else { -2.0 } / belfry::SWING as f32;
        // 이대로 가면 톱날에 닿고 그대로 있으면 안 닿을 때는 둘을 함께 조여 기다린다.
        let hit = |pace: f32| w.players.iter().enumerate().filter_map(|(i, p)| Some((p.as_ref()?, belfry::aboard(w, i)?))).any(|(p, k)| {
            let off = p.pos - belfry::deck(k, peal.swing);
            (0..44).step_by(2).any(|t| {
                let at = belfry::deck(k, (peal.swing + pace * t as f32).clamp(0.0, 1.0)) + off;
                self.floor.sharp(w.tick + t).any(|(b, radius)| b.distance(at) < radius + RADIUS + 0.2)
            })
        });
        match up {
            _ if peal.swing != goal && hit(pace) && !hit(0.0) => Key::Hold,
            true => Key::Wind,
            false => Key::Back,
        }
    }

    fn belfry(&self) -> Input {
        let (w, p, lane, peal) = (self.b.w, self.p(), self.b.lane, &self.floor.clock.peal);
        if self.x > belfry::YARD[1] - 0.5 || self.b.on(TOLL) && self.y > belfry::TOP - 0.5 {
            return if self.x > belfry::ARCH.0 - 3.0 { self.go(292.0, 0.0, lane * 0.4) } else { self.descend() };
        }
        let hands = self.keys(&peal.arbor, self.peal(), peal.alone);
        let go = if p.stood > belfry::TOP - 0.2 && (!self.air || self.x > belfry::YARD[0]) {
            self.b.walk(self.at(37.0, belfry::TOP, lane * 1.6))
        } else {
            let on = belfry::aboard(w, self.b.i);
            let deck = |k: usize| belfry::deck(k, peal.swing);
            let ledge = belfry::LEDGES.iter().position(|y| (y - p.stood).abs() < 0.1 && self.x < 5.2);
            // 다음에 옮겨 탈 데와, 지금 옮겨 탈 수 있는지.
            let (goal, meets) = match on {
                Some(k) => {
                    let end = if k.is_multiple_of(2) { 1.0 } else { 0.0 };
                    (if k + 1 < belfry::BELLS { deck(k + 1) } else { self.at(28.0, belfry::TOP, PLANE_Z) }, (peal.swing - end).abs() < 0.02)
                }
                None if let Some(n) = ledge => (deck(n * 2 + 1), peal.swing < 0.02),
                None if self.air && self.y > 2.0 => {
                    let ahead = (0..belfry::BELLS).filter(|&k| (deck(k).y - p.stood).abs() < 2.4 && (deck(k).x - p.pos.x) * p.vel.x > 0.0).min_by(|&a, &b| (deck(a).x - p.pos.x).abs().total_cmp(&(deck(b).x - p.pos.x).abs()));
                    (if p.stood > 44.0 { self.at(28.0, belfry::TOP, PLANE_Z) } else { ahead.map_or(self.at(15.0, 0.0, PLANE_Z), deck) }, true)
                }
                None => (deck(0), peal.swing < 0.04),
            };
            match on {
                _ if self.air => Input { jump: self.b.hop(false) || self.again(self.y < goal.y + 0.2), ..self.b.walk(goal) },
                // 톱날이 드나드는 쪽의 반대편에 선다.
                Some(k) if !meets => self.b.walk(deck(k) + Vec3::X * (lane * 0.6 + if k.is_multiple_of(2) { 0.5 } else { -0.5 })),
                None if !meets && ledge.is_none() => self.go(15.6 + lane * 0.6, 0.0, PLANE_Z),
                None if !meets => self.b.walk(self.at(3.4, self.y, PLANE_Z + lane * 0.6)),
                _ => {
                    // 발판의 끝까지 달려 뛴다.
                    let off = (goal.x - p.pos.x).abs();
                    Input { jump: self.b.hop(off < if on.is_some() && goal.y < belfry::TOP { 8.4 } else if on.is_some() { 7.0 } else { 7.6 }), ..self.b.walk(goal) }
                }
            }
        };
        Input { spell: hands.spell, other: hands.other, ..go }
    }

    /// 지붕을 달려 내려간다. 틈과 돌턱은 뛰어넘고, 다음 톱니가 갈 쪽의 반대로 비킨다.
    fn descend(&self) -> Input {
        let (p, w) = (self.p(), self.b.w);
        // 등에 오르기 전에는 제 줄 쪽, 오른 다음에는 이미 든 쪽이다.
        let side = 1f32.copysign(if self.x > belfry::SPINE.0[0] - 4.0 { self.z } else { self.b.lane });
        let late = |b: &crate::castle::Blade| w.tick + ((b.from.x - p.pos.x) / p.vel.x.max(8.0) * 60.0) as u32;
        let next = self.floor.blades.iter().filter(|b| b.from.x == b.to.x && (0.0..26.0).contains(&(b.from.x - p.pos.x)));
        let next = next.min_by(|a, b| a.from.x.total_cmp(&b.from.x));
        let z = match next {
            // 지나갈 때 톱니에서 가장 먼 줄을 고른다. 등이 가른 두 홈에서는 든 쪽을 벗어나지 못한다.
            Some(b) => {
                let twin = b.from.z * b.to.z > 0.0;
                let gap = |z: f32| (0..5).map(|k| (b.at((late(b) + 4 * k).saturating_sub(8)).z - z).abs()).fold(f32::MAX, f32::min).min(4.0) - (z - self.z).abs() * 0.1;
                let rows = [2.0, 3.4, 4.8, 6.2, 7.6].into_iter().flat_map(|z| [z * side, if twin { z * side } else { -z * side }]);
                rows.max_by(|a, b| gap(*a).total_cmp(&gap(*b))).expect("줄은 열이다")
            }
            None if (FORK..belfry::SPINE.0[1]).contains(&self.x) => side * 4.6,
            None if self.x < belfry::YARD[1] + 4.0 || self.x > belfry::ARCH.0 - 18.0 || (95.0..150.0).contains(&self.x) => self.b.lane * 1.5,
            None => self.z.clamp(-3.0, 3.0),
        };
        let waits = (88.0..belfry::HINGE).contains(&self.x) && self.floor.sets[self.floor.clock.peal.plank].value < 0.97;
        if waits && !self.air {
            return self.b.walk(self.at(96.0, 0.0, z));
        }
        let edge = SLOPES.windows(2).any(|s| (0.2..1.4).contains(&(s[0][2].0 - self.x))) && self.x > belfry::HINGE + belfry::PLANK;
        let sill = belfry::SILLS.iter().any(|s| (0.4..2.4).contains(&(s - self.x)));
        let deep = p.vel.y < -4.0 && w.level.ground_below(p.pos).is_none_or(|g| g.dist > 8.0);
        Input { jump: self.b.hop(edge || sill) || self.again(deep), ..self.b.walk(Vec3::new(p.pos.x + 12.0, 0.0, z)) }
    }
}

/// 짝도 제단의 동쪽 바닥에 있는지.
fn with_mate(w: &World, i: usize, east: f32) -> bool {
    w.players[1 - i].as_ref().is_some_and(|p| p.pos.x > at(BELT, east, 0.0, 0.0).x && p.stood < ALTAR.1 - 0.5)
}

const PLANE_Z: f32 = belfry::PLANE;
/// 셋째 지붕에서 두 홈으로 갈라서기 시작하는 자리.
const FORK: f32 = belfry::SPINE.0[0] - 12.0;

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;
    use crate::DT;
    use crate::castle::{Blade, Place, walk};
    use crate::level::{Switch, SwitchKind};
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
            let own = [HOOK, PLUG].contains(&s.group) && at.y > 20.0 || s.group == TOLL && at.x > SPANS[BELFRY][0] + 50.0;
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
        for (weapon, start, coin) in [(TIDE, v(173.5, 3.0, -3.3), v(176.4, 8.8, -6.7)), (GUST, v(62.0, 0.5, -1.0), v(62.4, 0.7, -6.9))] {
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
                    &[(v(62.4, 0.5, -1.0), v(62.4, 0.0, -6.8))]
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

    /// 앞마당의 남쪽 길은 능력 없이도 테라스까지 가서 큰길로 다시 만난다.
    #[test]
    fn the_southern_way_meets_the_main_way_again() {
        for i in 0..2 {
            let mut w = World::new(level());
            w.join(i);
            w.level.enemies.clear();
            w.players[i].as_mut().unwrap().seat(at(YARD, 27.0, 0.5, 8.0), Vec3::X);
            for [x, y, z] in [[31.5, 1.6, 13.0], [35.5, 3.2, 16.5], [39.5, 4.8, 13.5], [43.6, 6.4, 16.5], [49.0, 7.5, 13.5], [60.0, 7.5, 0.0]] {
                let (goal, end) = (at(YARD, x, y, z), w.tick + 60 * 12);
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

    /// 구슬을 얻기 전에는 사슬이 벽감에서 멎고, 다음 방의 문은 갈고리를 배워야 열린다.
    #[test]
    fn the_well_teaches_its_hook_before_asking_for_it() {
        let l = level();
        let orb = l.switches.iter().find(|s| s.kind == SwitchKind::Orb(Skill::Hook)).unwrap().pos;
        assert!((orb.y - 1.4 - NICHE).abs() < 0.1, "{orb}");
        let mut w = from_camp(&[0], camps().iter().position(|c| c.x > SPANS[SHAFT][0]).unwrap());
        let pans = w.level.floor_mut().clock.well.pans;
        // 혼자서는 멈춤쇠 때문에 번갈아 오르므로, 두 접시를 벽감 가까이에 놓고 마저 올린다.
        for k in 1..=100 {
            w.settle_sets();
            pans.iter().for_each(|&n| assert!(w.turn(n, 12.0 * k as f32 / 100.0 / TRAVEL)));
        }
        w.players[0].as_mut().unwrap().seat(at(SHAFT, PANS[0], REST + 12.0 + RADIUS, 0.0), Vec3::X);
        (0..900).for_each(|_| w.step([Input { spell: true, ..Input::IDLE }, Input::IDLE]));
        assert!((w.pans()[0] - NICHE).abs() < 0.01, "{:?} {:?}", w.pans(), w.players[0]);
        assert_eq!(w.level.floor.as_ref().unwrap().passages[SHAFT].skill, Some(Skill::Hook));
    }

    /// 한 스위치가 떨어진 것들을 열면 컷을 나눠 저마다 가까이서 비춘다.
    #[test]
    fn far_apart_gates_get_their_own_shots() {
        use crate::cinema::tests::{each_part_gets_a_shot, visit};
        each_part_gets_a_shot(visit(Place::Clock), 1, 330.0, 2);
    }
}
