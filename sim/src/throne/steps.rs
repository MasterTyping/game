//! 짝의 바닥을 놓는 발걸음. 놋쇠로 발자국을 박은 길을 걸으면 걸은 만큼 짝의 앞에 바닥이 이어지고, 되돌아 걸으면 물러난다.
//! 1P의 무거운 걸음은 돌판을 움직이고, 2P의 가벼운 걸음은 사슬에 매달린 의자를 움직인다. 끝까지 걸은 길이 놓은 바닥은 그대로 굳는다.
//!
//! 0번 방인 긴 만찬장도 여기에 있다. 두 식탁이 어둠 위로 나란히 놓인다. 첫 칸만 성하고, 그 뒤의 발자국은 짝이 놓아 준 바닥에 박혀 있다.
//! 끝의 두 골은 짝이 판에 태워 건네준다. 앞의 것은 태우고 앞으로 걷고, 뒤의 것은 판을 데려왔다가 되돌아 걸어야 건너간다.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use glam::{Quat, Vec3};

use super::{PORCH, SPANS, ferry};
use crate::camera::{Shot, View, Way};
use crate::level::{Level, Look, SwitchKind};
use crate::rooms::Bot;
use crate::turn::{Motion, Set};
use crate::{Event, Input, Player, RADIUS, World};

/// 식탁이 시작하고 끝나는 x. 그 앞과 뒤는 온전한 바닥이다.
pub const FIRST: f32 = PORCH + 6.0;
pub const LAST: f32 = FIRST + 52.0;
/// 식탁의 가운데 z(북쪽은 음수)와 폭. 두 식탁 사이는 한 번에 뛰어 건넌다.
pub const TABLE: f32 = 4.3;
pub const WIDE: f32 = 5.2;
/// 처음부터 성한 식탁. 어느 쪽인지와, `FIRST`에서 잰 서쪽 끝과 동쪽 끝이다.
pub const WHOLE: [(f32, f32, f32); 5] = [(-TABLE, 0.0, CELL), (TABLE, 0.0, CELL), (-TABLE, 24.0, 40.0), (TABLE, 24.0, 26.0), (TABLE, 38.0, 52.0)];
/// 한 길이 놓는 바닥의 길이와, 조각 하나의 길이.
pub const CELL: f32 = 8.0;
pub const PART: f32 = 2.0;
/// 판이 오가는 골의 길이와 판의 길이. 남쪽 골은 돌판이, 북쪽 골은 의자가 건넌다.
pub const GULF: f32 = 12.0;
pub const RAFT: f32 = PART * 2.0;
pub const GULFS: [(f32, f32); 2] = [(TABLE, 26.0), (-TABLE, 40.0)];
/// 앞뒤 바닥과 방의 남북 끝.
pub const FLOOR: f32 = 9.0;
pub const DEEP: [f32; 2] = [-17.0, 13.0];
/// 돌판이 잠겨 있는 깊이. 그물에서 4m보다 밑이라야 그물이 떨어진 사람을 받는다. 의자는 이 높이에 매달려 이 각만큼 북쪽으로 물러나 있다.
pub const SUNK: f32 = 8.2;
pub const PIVOT: f32 = 14.0;
pub const SWING: f32 = 0.6;
/// 의자 줄의 남북 끝(식탁의 가운데에서)과, 등받이의 높이.
pub const SEATS: [f32; 2] = [-1.9, 2.6];
pub const BACK: f32 = 1.7;
/// 여섯 길을 모두 걸으면 켜진다.
pub const WALKED: usize = 0;
/// 나가는 문.
pub const DOOR: Vec3 = Vec3::new(SPANS[0][1] - 2.4, 0.0, 0.0);

/// 발자국을 박은 길의 폭. 그 옆은 걸어도 아무 일이 없어 되돌아올 수 있다.
pub const LANE: f32 = 2.6;
/// 빛이 발걸음을 쫓아가는 거리(m/틱). 판도 이 빠르기로 가서 한 틱에 0.3m를 넘지 않는다.
const PACE: f32 = 0.29;
/// 발이 빛의 끝에서 이만큼 안에 있어야 빛을 이끌기 시작한다. 길의 끝에 내려서기만 해서는 아무것도 켜지지 않는다.
const NEAR: f32 = 2.0;
/// 이끄는 사람이 길의 앞뒤로 이만큼 지나쳐도 그 끝에 선 것으로 친다. 달려들며 뛰어도, 돌진해 끝을 넘어도 빛이 마저 따라온다.
const SPILL: f32 = 6.0;
/// 길의 끝에서 이만큼 앞까지만 걸으면 다 걸은 것이다.
const END: f32 = 1.0;
/// 나란히 휜 두 상에서는 널이 끊긴 데를 막은 줄 앞에 선 것도 다 걸은 것이다.
const ROPED: f32 = 1.5;
/// 길을 떠난 뒤 그대로 있는 틱: 둘일 때와 혼자일 때. 그 뒤에는 이만큼(m/틱)씩 풀린다.
const HOLD: [u32; 2] = [120, 600];
const EBB: f32 = CELL / 180.0;
/// 짝이 떠나 판 위에 혼자 남은 사람은 기다리지 않고 이 빠르기로 뭍에 닿는다.
const HOME: f32 = 0.1;
/// 조각 하나가 다 오는 틱과, 골의 끝에서 끝까지 판이 가는 가장 짧은 틱.
const COME: u32 = 30;
const CROSS: u32 = 28;

/// `Event::Cue`의 번호. 그림과 소리가 이 차례를 본다. 앞의 둘은 조각이 제자리에 닿은 것이다.
pub const SET: [u8; 2] = [0, 1];
pub const DONE: u8 = 2;
/// 걷는 사람의 발밑에서 길이 켜진다.
pub const TREAD: [u8; 2] = [3, 4];
/// 오르간이 걸음마다 내는 음의 첫 번호와 수.
pub const PIPES: [u8; 2] = [5, 5 + SCALE];
pub const SCALE: u8 = 18;

/// 오르간을 감아 오르는 길의 반지름. 한 바퀴가 여덟 칸이다.
pub const ROUND: f32 = CELL * 8.0 / TAU;
/// 감아 오르는 길에서 한 층으로 치는 높이.
const STOREY: f32 = 4.0;
/// 메아리가 걷는 빠르기(m/틱)와, 남은 사람보다 앞서 가는 거리.
const ECHO: f32 = 0.21;
const AHEAD: f32 = 4.0;

/// 발자국을 박은 길 하나와, 그 길이 움직이는 바닥.
#[derive(Clone, Debug)]
pub struct Lane {
    /// 둘일 때 이 길이 듣는 사람. 혼자면 누구의 걸음이든 듣는다.
    pub owner: usize,
    pub from: Vec3,
    pub way: Vec3,
    pub long: f32,
    /// 둥근 길이면 감아 오르는 축. 그때 `from`은 첫 발자국의 자리다.
    pub coil: Option<Coil>,
    /// 발자국이 박힌 조각들. 비었거나 `None`이면 성한 바닥이다.
    pub under: Vec<Option<usize>>,
    /// 놓는 조각의 벌 번호와, 다 왔을 때 윗면의 가운데와 놓인 각도. 길의 처음부터 차례로 온다. 판이 있으면 판이 짝을 건네준 뒤에 온다.
    pub parts: Vec<(usize, Vec3, Quat)>,
    pub raft: Option<Raft>,
    /// 탈 사람이 오를 때까지 기다렸다가, 길을 다 걸은 만큼 그를 건네주는 판. `raft` 대신이다.
    pub ferry: Option<ferry::Ferry>,
    /// 뒤에 다시 걷을 계단이면, 다 걸은 뒤 조각이 머물 값이다(1이면 놓인 채, 0이면 걷힌 채). 벌에서 풀지 않아 값을 바꾸면 따라 움직인다. `None`이면 굳는다.
    pub folds: Option<f32>,
    /// 주인이 잇따라 걷는 길에서 몇째인지. 있으면 짝이 없을 때 메아리가 이 길을 걷는다.
    pub rank: Option<usize>,
    /// 다 걸으면 켜지는 스위치의 자리.
    pub switch: usize,
    /// 켜진 데까지의 거리와, 걷는 사람이 떠난 뒤 흐른 틱.
    pub lit: f32,
    pub idle: u32,
    /// 빛을 이끄는 사람. 빛의 끝에 발을 디뎌 얻고, 길에서 벗어나면 잃는다. 그 사이에는 뛰든 돌진하든 빛이 쫓아간다.
    pub(crate) lead: Option<usize>,
}

/// 축을 감아 도는 길.
#[derive(Clone, Copy, Debug)]
pub struct Coil {
    /// 길의 처음 높이에서 축의 자리.
    pub axis: Vec3,
    /// 처음의 각도(동쪽이 0이고 남쪽이 π/2)와 1m마다 오르는 높이와, 길의 가운데의 반지름.
    pub start: f32,
    pub rise: f32,
    pub round: f32,
    /// 거리를 재는 가운데 선에서 밖으로 비켜 걷는 만큼과, 도는 쪽(1이면 시계 방향, -1이면 그 반대). 나란한 두 길이 굽이에서도 같은 거리를 간다.
    pub side: f32,
    pub hand: f32,
}

/// 걷는 만큼 골을 건너는 판. 짝을 태우고 골의 동쪽 끝에 닿아야 길이 끝난다.
#[derive(Clone, Debug)]
pub struct Raft {
    pub set: usize,
    /// 값이 0일 때 윗면의 가운데.
    pub at: Vec3,
    /// 짝이 타는 서쪽 끝에 판이 있을 때의 `lit`과, 다 건넜을 때의 벌의 값.
    board: f32,
    end: f32,
    /// 서쪽 끝에서 탄 짝이 아직 타고 있는지.
    pub aboard: bool,
}

impl Coil {
    /// 처음에서 `far`만큼 간 자리와, 그쪽을 보는 각도. 놓인 것의 +x는 갈 쪽이고, +z는 `hand`가 1이면 축 쪽, -1이면 바깥쪽이다.
    pub fn at(&self, far: f32) -> (Vec3, Quat) {
        let (angle, round) = (self.start + self.hand * far / self.round, self.round + self.side);
        let (sin, cos) = angle.sin_cos();
        let turn = Quat::from_rotation_y(-angle - self.hand * FRAC_PI_2) * Quat::from_rotation_z(self.rise.atan());
        (self.axis + Vec3::new(cos * round, self.rise * far, sin * round), turn)
    }
}

impl Lane {
    /// 아직 아무도 걷지 않은 길. 놓을 것과 박힌 데는 지은 뒤에 적는다.
    pub(crate) fn new(owner: usize, from: Vec3, way: Vec3, long: f32, switch: usize) -> Self {
        Self { owner, from, way, long, coil: None, under: vec![], parts: vec![], raft: None, ferry: None, folds: None, rank: None, switch, lit: 0.0, idle: 0, lead: None }
    }

    /// 길의 처음에서 `far`만큼 간 자리와 그쪽을 보는 각도.
    pub fn at(&self, far: f32) -> (Vec3, Quat) {
        self.coil.map_or_else(|| (self.from + self.way * far, Quat::from_rotation_y((-self.way.z).atan2(self.way.x))), |c| c.at(far))
    }

    /// `p`가 길을 따라 온 거리와, 옆으로 벗어난 거리와, 길에서 뜬 높이.
    pub(super) fn measure(&self, p: Vec3) -> (f32, f32, f32) {
        let feet = p - Vec3::Y * RADIUS;
        let Some(c) = &self.coil else {
            let off = feet - self.from;
            let far = off.dot(self.way);
            return (far, (off - self.way * far).with_y(0.0).length(), off.y);
        };
        let off = feet - c.axis;
        // 길의 한가운데에서 재어 반 바퀴 안쪽의 각도로 본다.
        let turned = c.hand * ((off.z.atan2(off.x) - c.start - c.hand * self.long / 2.0 / c.round + PI).rem_euclid(TAU) - PI);
        let far = turned * c.round + self.long / 2.0;
        (far, (off.with_y(0.0).length() - c.round - c.side).abs(), off.y - c.rise * far.max(0.0))
    }

    /// 짝의 바닥이 `far`에 오고 있거나 와 있는지.
    fn laid(&self, far: f32, sets: &[Set]) -> bool {
        far < 0.0 || self.under.get((far / PART) as usize).copied().flatten().is_none_or(|n| sets[n].value > 0.0)
    }

    /// 길 위에 있는 사람이 온 거리. 뛰는 동안은 식탁의 폭 안이면 된다. 짝의 바닥이 아직 오지 않은 데를 뛰어넘는 것은 걸은 것이 아니다.
    pub(super) fn foot(&self, p: &Player, sets: &[Set]) -> Option<f32> {
        let (far, side, up) = self.measure(p.pos);
        // 감아 오르는 길은 위층에서 뛰는 사람까지 듣지 않는다.
        let sky = if self.coil.is_some() { STOREY } else { f32::MAX };
        // 휘어 나란한 두 상에서는 앞만 눌러도 걷도록 상의 폭이 모두 길이다.
        let wide = if self.curved() { WIDE } else { LANE };
        let on = if p.ground.is_some() { up.abs() < 0.4 && side < wide / 2.0 } else { (-0.4..sky).contains(&up) && side < WIDE / 2.0 };
        let end = if self.curved() { ROPED } else { END };
        let at = if far > self.long - end { self.long } else if far < END && self.raft.is_some() { 0.0 } else { far.max(0.0) };
        (p.active() && on && self.laid(far, sets) && (-SPILL..=self.long + SPILL).contains(&far)).then_some(at)
    }

    /// 나란히 휜 두 상의 길인지. 누구든 이 상에 선 사람이 걷는다.
    fn curved(&self) -> bool {
        self.coil.is_some_and(|c| c.side != 0.0)
    }

    /// 만찬장의 곧은 길인지.
    pub fn straight(&self) -> bool {
        self.rank.is_none() && self.coil.is_none()
    }

    pub fn done(&self, w: &World) -> bool {
        w.level.switches[self.switch].on_until > w.tick
    }
}

/// 두 상을 걷는 사람과, 그 상을 그림자가 걸어야 하는지. 상을 바꾸어 섰으면 일도 바꾸고, 둘 다 한 상에 섰으면 빈 상은 그림자가 걷는다.
fn seats(w: &World, lanes: &[Lane], away: [bool; 2]) -> ([usize; 2], [bool; 2]) {
    if let Some(i) = w.players.iter().position(Option::is_some).filter(|&i| w.players[1 - i].is_none()) {
        return ([i; 2], away);
    }
    let on = |i: usize, side: usize| w.players[i].as_ref().is_some_and(|p| lanes.iter().any(|l| l.owner == side && l.curved() && {
        let (far, by, _) = l.measure(p.pos);
        // 판이 오가는 골에는 그 상의 길이 없어, 앞 칸에서 이어 잰다.
        by < WIDE / 2.0 && (0.0..l.long * 4.0).contains(&far)
    }));
    let who = if on(0, 1) && on(1, 0) { [1, 0] } else { [0, 1] };
    (who, [0, 1].map(|side| away[who[side]] || on(0, 1 - side) && on(1, 1 - side)))
}

/// 길마다 한 틱. 사람보다 먼저 움직인다.
pub(crate) fn step(w: &mut World) {
    let solo = w.solo();
    let away = ferry::away(w);
    let works = &mut w.level.floor_mut().throne;
    let first = !std::mem::replace(&mut works.ready, true);
    // 짝이 떠나면 걸린 것이 모두 처음부터 다시 버텨 남은 사람이 갇히지 않는다.
    let left = solo && !works.alone;
    works.alone = solo;
    for (echo, p) in works.echo.iter_mut().zip(&w.players) {
        *echo |= p.is_none();
    }
    let echo = works.echo;
    let mut lanes = std::mem::take(&mut works.lanes);
    let rest = away;
    let (who, away) = seats(w, &lanes, away);
    // 오래 멎은 사람이 걷지 않고 뛰어 지나친 길. 그의 그림자가 대신 걷는다. 그러지 않으면 앞만 누르는 사람이 줄 앞에서 영영 기다린다.
    let skipped = |lane: &Lane| lane.curved() && (0..2).any(|i| rest[i] && w.players[i].as_ref().is_some_and(|p| lanes.iter().any(|l| l.curved() && l.owner == lane.owner && l.rank >= lane.rank && {
        let (far, by, _) = l.measure(p.pos);
        by < WIDE / 2.0 && (if l.rank == lane.rank { lane.lit + 0.5 } else { 0.0 }..l.long * 4.0).contains(&far)
    })));
    // 이번 틱에 메아리가 가도 되는 데. 앞의 길이 끝났으면 같은 차례의 길을 걷는 사람보다 조금 앞서 간다.
    let bound: Vec<Option<f32>> = lanes.iter().map(|lane| {
        // 혼자면 첫 칸도 함께 걸어, 첫걸음부터 제 앞의 계단이 놓인다.
        let skipped = skipped(lane);
        let rank = lane.rank.filter(|&n| solo || n > 0 && echo[lane.owner] || away[lane.owner] || skipped)?;
        let group = |l: &Lane| w.level.switches[l.switch].group;
        let find = |owner: usize, rank: usize| lanes.iter().find(|l| l.owner == owner && l.rank == Some(rank) && group(l) == group(lane)).expect("두 사람의 길은 칸마다 짝을 이룬다");
        let mate = find(1 - lane.owner, rank);
        ((rank == 0 || find(lane.owner, rank - 1).done(w)) && (skipped || mate.done(w) || mate.lead.is_some())).then_some(if skipped || mate.done(w) { lane.long } else { mate.lit + AHEAD })
    }).collect();
    for (lane, bound) in lanes.iter_mut().zip(bound) {
        if lane.done(w) {
            lane.lit = lane.long;
            settle(w, lane, first);
            continue;
        }
        if lane.ferry.is_some() {
            if ferry::step(w, lane, who, away) {
                finish(w, lane);
            }
            continue;
        }
        let sets = &w.level.floor.as_ref().expect("옥좌다").sets;
        let foot = |i: usize| w.players[i].as_ref().filter(|_| solo || i == lane.owner || lane.curved() || lane.folds.is_some()).and_then(|p| lane.foot(p, sets));
        let fresh = |&i: &usize| w.players[i].as_ref().is_some_and(|p| p.ground.is_some()) && foot(i).is_some_and(|f| (f - lane.lit).abs() < NEAR);
        // 오래 쉬는 사람은 빛을 붙들고 있지 않는다. 그의 그림자가 마저 걷는다.
        let lead = lane.lead.filter(|&i| foot(i).is_some()).or_else(|| (0..2).find(fresh)).filter(|&i| solo || !rest[i]);
        let foot = lead.and_then(foot);
        lane.lead = lead;
        let was = lane.lit;
        // 짝이 없으면 끊긴 데부터 짝의 메아리가 걷는다. 바닥이 있는 데까지만 간다.
        let echo = bound.filter(|&to| lead.is_none() && to > lane.lit && lane.laid(lane.lit + ECHO, sets)).map(|to| to.min(lane.long).min(lane.lit + ECHO));
        let foot = foot.or(echo);
        lane.idle = if foot.is_some() || left { 0 } else { lane.idle + 1 };
        // 짝이 떠난 판에 혼자 탄 사람은 곧바로 뭍으로 간다. 누가 선 조각이 있으면 풀리지 않는다.
        let adrift = solo && lane.raft.as_ref().is_some_and(|r| w.riding(r.set));
        let held = lane.idle <= if adrift { 0 } else { HOLD[usize::from(solo)] } || lane.parts.iter().any(|p| w.riding(p.0));
        match foot {
            Some(foot) if (foot - lane.lit).abs() <= PACE => lane.lit = foot,
            Some(foot) => lane.lit += PACE * (foot - lane.lit).signum(),
            None if !held => lane.lit = (lane.lit - if adrift { HOME } else { EBB }).max(0.0),
            None => {}
        }
        let walked = if let Some(raft) = &mut lane.raft {
            let there = w.turn_to(raft.set, lane.lit / lane.long, CROSS);
            let blocks = &w.level.floor.as_ref().expect("옥좌다").sets[raft.set].blocks;
            let mate = w.players[1 - lane.owner].as_ref().filter(|p| p.active());
            let rides = mate.is_some_and(|p| p.ground.is_some() && blocks.iter().any(|b| w.level.blocks[b.0].holds(p.pos)));
            // 판 위에서 뛰어도 탄 것이고, 다른 바닥에 서면 내린 것이다.
            raft.aboard = rides && there && lane.lit == raft.board || raft.aboard && mate.is_some_and(|p| rides || p.ground.is_none());
            there && if solo { lane.lit == lane.long } else { rides && raft.aboard && lane.lit == lane.long - raft.board }
        } else {
            let mut full = true;
            for (k, &(n, ..)) in lane.parts.iter().enumerate() {
                // 조각은 한 조각 앞서 온다. 그래서 둘이 나란히 달려도 바닥이 먼저 놓인다.
                let goal = (lane.lit / PART - k as f32 + 1.0).clamp(0.0, 1.0) * f32::from(lane.lit > 0.0);
                // 떨어지다 올라선 사람도 끝까지 데려다준다. 덜 온 조각에 갇히지 않는다.
                full &= bring(w, lane.owner, n, if w.riding(n) { 1.0 } else { goal }, COME);
            }
            // 뛰어서 끝낸 길은 내려선 뒤에 끝난다. 뜬 사람이 있으면 문이 열리는 것을 비추지 못한다.
            let landed = lane.coil.is_none() || lead.is_none_or(|i| w.players[i].as_ref().is_some_and(|p| p.ground.is_some()));
            full && lane.lit == lane.long && landed
        };
        if foot.is_some() && (lane.lit / STRIDE) as u32 != (was / STRIDE) as u32 {
            let step = (lane.lit / STRIDE) as usize;
            // 오르간의 계단에서는 걸음마다 오르간이 한 음을 낸다. 오를수록 높아진다.
            let sings = lane.rank.filter(|_| lane.coil.is_none_or(|c| c.rise > 0.0));
            let cue = sings.map_or(TREAD[lane.owner], |n| PIPES[lane.owner] + (n + [0, 2, 4, 1, 3][step % 5]).min(SCALE as usize - 1) as u8);
            w.notify(Event::Cue(cue), lane.at(lane.lit).0);
        }
        if walked {
            // 돌아온 사람이 제 길 하나를 끝까지 걸으면 메아리는 할 일을 다 했다. 스치기만 한 것은 세지 않는다.
            if lane.rank.is_some() && lead == Some(lane.owner) {
                w.level.floor_mut().throne.echo[lane.owner] = false;
            }
            finish(w, lane);
        }
    }
    w.level.floor_mut().throne.lanes = lanes;
}

/// 길 하나가 끝났다. 묶음의 마지막 것이면 문이 열리는 것을 비춘다.
fn finish(w: &mut World, lane: &Lane) {
    w.level.switches[lane.switch].on_until = u32::MAX;
    w.notify(Event::Cue(DONE), w.level.switches[lane.switch].pos);
    let group = w.level.switches[lane.switch].group;
    if w.level.group_on(group, w.tick) {
        w.show_off(group);
    }
}

/// 켜지는 소리가 나는 걸음의 폭.
pub const STRIDE: f32 = 1.6;

/// 조각을 `goal`로 옮기고, 제자리에 닿으면 알린다. 제자리에 다 와 있으면 `true`.
fn bring(w: &mut World, owner: usize, n: usize, goal: f32, ticks: u32) -> bool {
    let value = w.level.floor_mut().sets[n].value;
    let there = w.turn_to(n, goal, ticks) && goal == 1.0;
    if there && value < 1.0 && ticks > 1 {
        let b = &w.level.blocks[w.level.floor.as_ref().expect("옥좌다").sets[n].blocks[0].0];
        w.notify(Event::Cue(SET[owner]), b.center + Vec3::Y * b.half.y);
    }
    there
}

/// 다 걸은 길. 판은 건너편에 서고 남은 골도 조각이 메운다. 이어서 할 때(`first`)는 처음부터 놓여 있다.
fn settle(w: &mut World, lane: &Lane, first: bool) {
    let speed = |ticks: u32| if first { 1 } else { ticks };
    if lane.raft.as_ref().is_some_and(|r| !w.turn_to(r.set, r.end, speed(CROSS * 2))) {
        return;
    }
    let mut there = lane.ferry.as_ref().is_none_or(|f| f.dock(w, speed(CROSS * 2)));
    for &(n, ..) in &lane.parts {
        there &= bring(w, lane.owner, n, lane.folds.unwrap_or(1.0), speed(COME));
    }
    // 다시는 움직이지 않으니 벌에서 푼다. 그래야 떨어진 사람이 돌아올 단단한 바닥이 된다.
    for n in lane.parts.iter().map(|p| p.0).chain(lane.raft.as_ref().map(|r| r.set)).chain(lane.ferry.as_ref().map(|f| f.set)).filter(|_| lane.folds.is_none()) {
        let set = &mut w.level.floor_mut().sets[n];
        if there && set.value == set.was {
            set.blocks.clear();
        }
    }
}

/// 긴 만찬장. 앞뒤의 바닥과 두 식탁, 걸으면 오는 조각들이다.
pub(super) fn banquet(l: &mut Level) {
    let v = Vec3::new;
    let [west, east] = SPANS[0];
    let [north, south] = DEEP;
    l.ground([west, FIRST], [-FLOOR, FLOOR]);
    l.ground([LAST, east], [-FLOOR, FLOOR]);
    // 벽은 껍데기가 그린다. 어둠 위에 떠 보이지 않게 눈에 보이는 벽을 두지 않는다.
    for (from, to) in [(v(west - 1.0, -12.0, north), v(west, 60.0, south)), (v(east, -12.0, north), v(east + 1.0, 60.0, south)), (v(west - 1.0, -12.0, north - 1.0), v(east + 1.0, 60.0, north)), (v(west - 1.0, -12.0, south), v(east + 1.0, 60.0, south + 1.0))] {
        l.wall(from, to, Look::Unseen);
    }
    for (z, a, b) in WHOLE {
        l.wall(v(FIRST + a, -1.0, z - WIDE / 2.0), v(FIRST + b, 0.0, z + WIDE / 2.0), Look::Stage);
    }
    // 두 식탁의 첫 칸이 서로의 다음 칸을 놓고, 놓인 칸을 걸으면 그다음 칸이 놓인다.
    let mut lanes: Vec<Lane> = vec![];
    for (k, owner) in (0..2).flat_map(|k| [(k, 0), (k, 1)]) {
        let (x, z) = (FIRST + k as f32 * CELL, [-TABLE, TABLE][owner]);
        // 조각이 지나지 않는, 같은 식탁의 바로 앞 자리.
        let refuge = v(FIRST + CELL - 1.5, 0.0, -z);
        let parts = (0..(CELL / PART) as usize).map(|n| part(l, owner, v(x + CELL + (n as f32 + 0.5) * PART, 0.0, -z), refuge)).collect();
        let under = if k == 0 { vec![] } else { lanes[1 - owner].parts.iter().map(|p| Some(p.0)).collect() };
        l.switch(SwitchKind::Landing, WALKED, v(x + CELL - END, 0.0, z));
        lanes.push(Lane { under, parts, ..Lane::new(owner, v(x, 0.0, z), Vec3::X, CELL, l.switches.len() - 1) });
        // 짝이 놓아 준 바닥 위의 동전이 갈 길을 보인다.
        l.floor_mut().coins.push(v(x + CELL * 1.5, 0.8, -z));
    }
    for (owner, (z, gulf)) in GULFS.into_iter().enumerate() {
        let x = FIRST + gulf;
        let refuge = v(x - 1.0, 0.0, z);
        // 돌판은 짝의 곁에서 떠나고, 의자는 건너편에 있어 먼저 데려와야 한다.
        let far = GULF - RAFT;
        let at = v(x + RAFT / 2.0 + far * owner as f32, 0.0, z);
        let blocks: Vec<_> = [-0.5, 0.5].into_iter().flat_map(|n| tread_of(l, owner, at + Vec3::X * n * PART)).collect();
        let set = l.turning(&blocks, Motion::Slide(Vec3::X * far * [1.0, -1.0][owner]), refuge);
        let parts = (0..(far / PART) as usize).map(|n| part(l, owner, v(x + (n as f32 + 0.5) * PART, 0.0, z), refuge)).collect();
        let (from, way) = [(v(x, 0.0, -z), Vec3::X), (v(x + GULF, 0.0, -z), Vec3::NEG_X)][owner];
        l.switch(SwitchKind::Landing, WALKED, v(x + GULF - END, 0.0, -z));
        let raft = Raft { set, at, board: GULF * owner as f32, end: 1.0 - owner as f32, aboard: false };
        lanes.push(Lane { parts, raft: Some(raft), ..Lane::new(owner, from, way, GULF, l.switches.len() - 1) });
        l.floor_mut().coins.push(v(x + GULF / 2.0, 0.8, z));
    }
    l.floor_mut().throne.lanes = lanes;
    // 두 식탁 사이를 뛰어야 닿는 동전.
    l.floor_mut().coins.extend([5.0, 13.0, 21.0, 39.0].map(|x| v(FIRST + x, 1.2, 0.0)));
    l.net(SPANS[0], DEEP, -3.9);
    for x in [west + 3.0, LAST + 1.4] {
        l.add_fruit(v(x, 0.8, 7.4), true);
    }
    // 내 발밑과 짝의 빈자리가 함께 보여야 무엇이 무엇을 움직이는지 안다. 그래서 둘이 한 화면을 본다.
    let shot = Shot { back: 11.5, up: 6.6, ahead: 6.5, aim: 0.4, lens: 60.0, solid: false };
    l.both(v(west - 1.0, -20.0, north), v(east + 1.0, 60.0, south), View::Chase { way: Way::Line(Vec3::X), shot });
    // 빈 의자 하나에서 시작해 만찬장 전체로 물러난다.
    let chair = v(FIRST + CELL + 1.0, 3.6, -TABLE - 8.0);
    l.floor_mut().reveals.push((0, View::glide([chair + v(-2.6, 1.0, 4.2), v(west - 3.0, 9.5, 2.5)], [chair, v(west + 24.0, 0.0, -2.0)])));
    // 마지막 길을 걸은 사람과 건너온 짝의 등 너머로 문이 열린다.
    l.beat(WALKED, 90, View::glide([v(LAST - 29.0, 10.0, 0.0), v(LAST - 24.5, 8.6, 0.0)], [v(LAST - 4.0, 0.0, 0.0), DOOR + Vec3::Y * 1.0]));
}

/// 제자리에서 윗면의 가운데가 `at`인 돌판이나 의자 하나의 상자들.
fn tread_of(l: &mut Level, owner: usize, at: Vec3) -> Vec<usize> {
    let v = Vec3::new;
    let half = PART / 2.0;
    if owner == 0 {
        return vec![l.wall(at + v(-half, -0.8, -WIDE / 2.0), at + v(half, 0.0, WIDE / 2.0), Look::Stage)];
    }
    let seat = l.wall(at + v(-half, -0.5, SEATS[0]), at + v(half, 0.0, SEATS[1]), Look::Stage);
    let back = l.wall(at + v(-half, -0.5, SEATS[0] - 0.3), at + v(half, BACK, SEATS[0]), Look::Stage);
    vec![seat, back]
}

/// 걸으면 `at`으로 오는 조각 하나. 돌판은 잠겨 있고 의자는 북쪽 위로 물러나 있다.
fn part(l: &mut Level, owner: usize, at: Vec3, refuge: Vec3) -> (usize, Vec3, Quat) {
    let blocks = tread_of(l, owner, at);
    let motion = if owner == 0 {
        l.blocks[blocks[0]].center.y -= SUNK;
        Motion::Slide(Vec3::Y * SUNK)
    } else {
        // 다 왔을 때의 자리로 짓고 거꾸로 돌려 매단다.
        let (pivot, away) = (at.with_y(PIVOT), Quat::from_rotation_x(SWING));
        for &n in &blocks {
            let block = &mut l.blocks[n];
            (block.center, block.rot) = (pivot + away * (block.center - pivot), away);
        }
        Motion::Turn { at: pivot, axis: Vec3::X, angle: -SWING }
    };
    let set = l.turning(&blocks, motion, refuge);
    l.floor_mut().sets[set].steady = true;
    (set, at, Quat::IDENTITY)
}

/// 제 길을 걷고, 짝의 판을 타고, 문으로 간다. 혼자면 두 식탁을 오가며 모두 걷는다.
pub(super) fn bot(b: &Bot) -> Input {
    guide(b, false)
}

/// `shun`이면 걸음이 놓은 바닥을 없는 것으로 친다.
fn guide(b: &Bot, shun: bool) -> Input {
    let (w, feet) = (b.w, b.feet());
    let floor = w.level.floor.as_ref().expect("옥좌다");
    let next = floor.throne.lanes.iter().filter(|l| l.straight()).find(|l| !l.done(w) && (w.solo() || l.owner == b.i || l.raft.is_some()));
    // 둘 다 다 걸었으면 문 앞의 바닥으로 모인다.
    let Some(lane) = next else {
        let goal = Vec3::new(DOOR.x - 1.2, 0.0, DOOR.z + b.lane);
        return if feet.x < LAST + 0.6 { path(b, Vec3::new(LAST + 1.0, 0.0, TABLE.copysign(feet.z)), shun) } else { b.walk(goal) };
    };
    if let Some(raft) = lane.raft.as_ref().filter(|_| !w.solo() && lane.owner != b.i) {
        let set = &floor.sets[raft.set];
        let at = set.place(1.0, (raft.at, Quat::IDENTITY)).0;
        // 서쪽 끝에 온 판에 타고, 탄 뒤에는 가만히 선다.
        return if raft.aboard { b.walk(b.p.pos) } else if lane.lit == raft.board { path(b, at, shun) } else { path(b, Vec3::new(lane.from.x.min(lane.from.x + lane.way.x * GULF) - 1.0, 0.0, at.z), shun) };
    }
    let (a, z) = (lane.from + lane.way * 0.4, lane.from + lane.way * (lane.long - 0.4));
    if lane.lead != Some(b.i) {
        // 빛이 멈춘 데부터 이어 걷는다.
        return path(b, lane.from + lane.way * lane.lit.clamp(0.4, lane.long - 0.4), shun);
    }
    let back = lane.raft.as_ref().is_some_and(|r| !w.solo() && r.aboard == (r.board > 0.0));
    path(b, if back { a } else { z }, shun)
}

/// 두 식탁을 1m씩 나눈 칸을 이어 `goal`로 간다. 끊긴 데는 돌아가고, 돌 데가 없으면 그 앞에서 기다린다.
fn path(b: &Bot, goal: Vec3, shun: bool) -> Input {
    const LONG: usize = SPANS[0][1] as usize;
    let (level, feet) = (&b.w.level, b.feet());
    let solid = |x: f32, z: f32| {
        let p = Vec3::new(x, RADIUS, z);
        level.ground_below(p).is_some_and(|g| g.dist < RADIUS + 0.4) && !(shun && built(b.w, p))
    };
    let on = [-TABLE, TABLE].map(|z| std::array::from_fn::<bool, LONG, _>(|x| solid(x as f32 + 0.5, z)));
    let cell = |p: Vec3| (usize::from(p.z > 0.0), (p.x.max(0.0) as usize).min(LONG - 1));
    let mut cost = [[1e6f32; LONG]; 2];
    let (to, at) = (cell(goal), cell(feet));
    cost[to.0][to.1] = 0.0;
    let along = |s: usize, x: usize| if on[s][x] { 1.0 } else { 60.0 };
    // 한 번 뛰어 건너는 데마다 한 바퀴면 되고, 건너는 자리는 몇 없다.
    for _ in 0..6 {
        for s in 0..2 {
            (1..LONG).for_each(|x| cost[s][x] = cost[s][x].min(cost[s][x - 1] + along(s, x - 1)));
            (0..LONG - 1).rev().for_each(|x| cost[s][x] = cost[s][x].min(cost[s][x + 1] + along(s, x + 1)));
        }
        for x in (0..LONG).filter(|&x| on[0][x] && on[1][x]) {
            let [n, s] = [cost[0][x], cost[1][x]];
            (cost[0][x], cost[1][x]) = (n.min(s + 6.0), s.min(n + 6.0));
        }
    }
    let side = |s: usize| [-TABLE, TABLE][s];
    if b.p.ground.is_none() {
        // 뛰어 건너는 중이면 가던 쪽으로 내려선다.
        let z = if b.p.vel.z.abs() > 3.0 { b.p.vel.z.signum() * TABLE } else { side(at.0) };
        let x = if b.p.vel.x < -6.0 { feet.x - 6.0 } else { feet.x };
        return Input { jump: b.hop(false), ..b.walk(Vec3::new(x, 0.0, z)) };
    }
    if at == to {
        return tread(b, goal, shun);
    }
    let (s, x) = at;
    let over = on[0][x] && on[1][x] && cost[1 - s][x] + 6.0 <= cost[s][x] + 0.01;
    if over {
        let gap = !solid(feet.x, 0.0);
        let there = Vec3::new(x as f32 + 0.5, 0.0, side(1 - s));
        return if gap { Input { jump: b.hop(feet.z.abs() < 2.4), ..b.walk(there) } } else { tread(b, there, shun) };
    }
    // 앞뒤 바닥에서는 식탁의 줄에 먼저 선다. 비스듬히 가면 식탁 사이로 떨어진다.
    if (feet.z - side(s)).abs() > 2.0 {
        return tread(b, Vec3::new(feet.x, 0.0, side(s)), shun);
    }
    // 곧은 길은 끝까지 내다보고 달린다.
    let step = |x: usize| [x.wrapping_sub(1), x + 1].into_iter().filter(|&n| n < LONG).find(|&n| (cost[s][n] + along(s, n) - cost[s][x]).abs() < 0.01);
    let mut end = x;
    for _ in 0..8 {
        let Some(n) = step(end).filter(|&n| on[s][n] || end == x) else { break };
        end = n;
    }
    // 앞질러 온 사람은 되돌아 뛰어넘는다. 앞의 빈자리는 짝이 메워 준다.
    if end < x && !shun && (end.saturating_sub(2)..end + 1).any(|n| !on[s][n]) {
        return Input { jump: b.hop(!solid(feet.x - 0.8, feet.z)), ..b.walk(Vec3::new(feet.x - 6.0, 0.0, side(s))) };
    }
    tread(b, if (s, end) == to { goal } else { Vec3::new(end as f32 + 0.5, 0.0, side(s)) }, shun)
}

/// `p`가 걸음이 놓은 바닥 위인지. 굳은 조각은 벌에서 풀려 있어 자리로 본다.
fn built(w: &World, p: Vec3) -> bool {
    let whole = WHOLE.iter().any(|&(z, a, b)| (p.z - z).abs() <= WIDE / 2.0 && (FIRST + a..=FIRST + b).contains(&p.x));
    (FIRST..LAST).contains(&p.x) && !whole && w.level.ground_below(p).is_some_and(|g| g.dist < RADIUS + 0.4)
}

/// 앞이 비었으면 멈춰 기다리며 걷는다.
fn tread(b: &Bot, goal: Vec3, shun: bool) -> Input {
    let to = (goal - b.p.pos).with_y(0.0);
    let ahead = b.p.pos + to.normalize_or_zero() * to.length().min(0.9 + b.p.vel.with_y(0.0).length() * 0.12);
    let hole = b.w.level.ground_below(ahead).is_none_or(|g| g.dist > RADIUS + 0.4) || shun && built(b.w, ahead);
    if hole { b.walk(b.p.pos) } else { b.walk(goal) }
}

#[cfg(test)]
pub(super) mod tests {
    use glam::Vec2;

    use super::*;
    use crate::castle::Place;
    use crate::level::Level;
    use crate::rpg::{Element, Skill, Ware};

    const IDLE: Input = Input::IDLE;
    const LANES: usize = 6;

    pub(in crate::throne) fn world(players: &[usize]) -> World {
        let mut w = World::new(Level::of(Place::Throne));
        // 아무 버튼이나 누르는 봇이 가게로 새면 만찬장을 재지 못한다. 가게 문은 `shop.rs`가 따로 본다.
        w.level.floor_mut().doors.clear();
        w.party.skills = vec![Skill::Wind, Skill::Water, Skill::Earth, Skill::Fire, Skill::WallKick, Skill::DoubleJump, Skill::Beast, Skill::Hook, Skill::Dash, Skill::Pound];
        players.iter().for_each(|&i| w.join(i));
        w.step([IDLE; 2]);
        w
    }

    fn floor(w: &World) -> &crate::castle::Floor {
        w.level.floor.as_ref().unwrap()
    }

    fn lane(w: &World, k: usize) -> &Lane {
        &floor(w).throne.lanes[k]
    }

    fn who(w: &World, i: usize) -> &Player {
        w.players[i].as_ref().unwrap()
    }

    fn put(w: &mut World, i: usize, feet: Vec3) {
        w.players[i].as_mut().unwrap().seat(feet + Vec3::Y * RADIUS, Vec3::X);
        w.step([IDLE; 2]);
    }

    fn wait(w: &mut World, ticks: u32) {
        (0..ticks).for_each(|_| w.step([IDLE; 2]));
    }

    fn values(w: &World, k: usize) -> Vec<f32> {
        lane(w, k).parts.iter().map(|p| floor(w).sets[p.0].value).collect()
    }

    fn finish(w: &mut World, k: impl IntoIterator<Item = usize>) {
        for k in k {
            let n = lane(w, k).switch;
            w.level.switches[n].on_until = u32::MAX;
        }
        wait(w, 200);
    }

    /// `way`로 스틱을 기울인다.
    fn lean(w: &World, i: usize, way: Vec3) -> Input {
        let c = &w.cameras[i];
        Input { stick: Vec2::new(way.dot(c.right()), way.dot(c.heading)), ..IDLE }
    }

    /// `x`까지 스틱을 `speed`만큼 기울여 간다.
    fn stroll(w: &mut World, i: usize, x: f32, speed: f32) {
        let way = (x - who(w, i).pos.x).signum();
        for _ in 0..1200 {
            if (x - who(w, i).pos.x) * way <= 0.0 { return }
            let mut inputs = [IDLE; 2];
            inputs[i] = lean(w, i, Vec3::X * way * speed);
            w.step(inputs);
        }
        panic!("{x}에 닿지 못했다: {}", who(w, i).pos);
    }

    /// 씨앗 하나로 굴리는 주사위.
    pub(in crate::throne) fn dice(seed: u32) -> impl FnMut(u32) -> u32 {
        let mut n = seed * 7919 + 1;
        move |sides| { n ^= n << 13; n ^= n >> 17; n ^= n << 5; n % sides }
    }

    /// 가진 능력을 아무렇게나 쓰며 `way`쪽으로 치우쳐 뛰어다니는 입력.
    pub(in crate::throne) fn wild(w: &World, i: usize, roll: &mut impl FnMut(u32) -> u32, way: Vec3) -> Input {
        let a = roll(63) as f32 * 0.1;
        let pick = [Element::Wind, Element::Water, Element::Earth, Element::Fire][roll(4) as usize];
        Input { jump: roll(2) == 0, dash: roll(4) == 0, special: roll(3) == 0, roll: roll(9) == 0, spell: roll(4) == 0, other: roll(4) == 0, attack: roll(5) == 0, pick: Some(pick), swift: true, ..lean(w, i, (Vec3::new(a.cos(), 0.0, a.sin()) + way).normalize()) }
    }

    /// 1P만, 2P만, 둘이, 그리고 한 사람이 떠났다 돌아와도 만찬장을 지난다. 멈춰 기다리는 시간은 짧고, 몸은 늘 화면 안에 있고, 문이 열리는 것을 본다.
    #[test]
    fn the_banquet_is_crossed_by_anyone() {
        // 떠나는 사람과 그 틱. 돌아오는 것은 8초 뒤다.
        let runs = [(&[0][..], None), (&[1], None), (&[0, 1], None)].into_iter().chain([0, 1].into_iter().flat_map(|i| [60, 120, 180, 240, 300, 360, 420, 480, 540, 600, 660].map(|t| (&[0, 1][..], Some((i, t))))));
        for (who, gone) in runs {
            let mut w = world(who);
            let (mut still, mut longest) = ([0u32; 2], 0);
            let mut hidden = [[0u32; 4]; 2];
            let mut seen = false;
            while w.room() == Some(0) {
                if let Some((i, t)) = gone {
                    if w.time() == t { w.leave(i) }
                    if w.time() == t + 480 { w.join(i) }
                }
                w.step([w.bot(0), w.bot(1)]);
                seen |= w.level.group_on(WALKED, w.tick) && w.reveal.is_some() && !w.paused();
                let at: Vec<_> = w.players.iter().flatten().map(|p| p.pos).collect();
                assert!(w.time() < 60 * 90, "{who:?} {gone:?} {at:.1?} {:?}", (0..LANES).map(|k| (lane(&w, k).lit, lane(&w, k).done(&w))).collect::<Vec<_>>());
                for (i, p) in w.players.iter().enumerate().filter_map(|(i, p)| Some((i, p.as_ref()?))) {
                    if w.paused() || w.room() != Some(0) { continue }
                    still[i] = if (p.pos - p.prev_pos).with_y(0.0).length() < 0.02 { still[i] + 1 } else { 0 };
                    longest = longest.max(still[i]);
                    // 들어서는 바닥에서는 사람이 아니라 방을 먼저 비춘다.
                    if p.pos.x < FIRST { continue }
                    let (c, head) = (&w.cameras[i], p.pos + Vec3::Y * 0.5);
                    let out = !crate::camera::report::sees([c.eye(), c.target()], c.pose().lens, if w.solo() || w.one_screen { 16.0 / 9.0 } else { 637.0 / 720.0 }, p.pos);
                    let shut = out || w.level.blocks.iter().filter(|b| b.solid() && b.look != Look::Unseen).any(|b| b.ray(head, c.eye() - head).is_some_and(|(t, _)| t < 1.0));
                    let [all, bad, run, most] = &mut hidden[i];
                    (*all, *bad, *run) = (*all + 1, *bad + u32::from(shut), if shut { *run + 1 } else { 0 });
                    *most = (*run).max(*most);
                }
            }
            println!("{who:?} {gone:?} {:.1}초, 가장 오래 선 틱 {longest}, 떨어진 수 {}, 가림 {hidden:?}, 문이 열리는 화면 {seen}", w.time() as f32 / 60.0, w.falls);
            assert!(w.falls == 0 && longest < 300 && seen, "{who:?} {gone:?} {longest} {} {seen}", w.falls);
            assert!(hidden.iter().all(|[all, bad, _, most]| bad * 100 <= *all && *most <= 20), "{who:?} {gone:?} {hidden:?}");
        }
    }

    /// 놓인 바닥을 밟지 않으면, 두 식탁 사이를 마음껏 뛰어도 문이 열리지 않는다.
    #[test]
    fn nobody_gets_through_without_the_floor_the_steps_bring() {
        for who in [&[0][..], &[1], &[0, 1]] {
            let mut w = world(who);
            for _ in 0..60 * 40 {
                let play = |i: usize| w.players[i].as_ref().map_or(IDLE, |p| guide(&Bot::new(&w, i, p), true));
                w.step([play(0), play(1)]);
                assert!(w.players.iter().flatten().all(|p| p.ground.is_none() || !built(&w, p.pos)));
            }
            let done: Vec<_> = (0..LANES).map(|k| lane(&w, k).done(&w)).collect();
            assert!(done[..2] == [true; 2] && !done[2] && !done[3] && !w.level.group_on(WALKED, w.tick), "{who:?} {done:?}");
        }
        // 놓인 칸의 발자국 밑에는 다른 바닥이 없다.
        let l = Level::of(Place::Throne);
        let lanes = &l.floor.as_ref().unwrap().throne.lanes;
        for (at, long) in [2, 3].map(|k| (lanes[k].from, lanes[k].long)) {
            assert!((1..long as i32).all(|x| l.ground_below(at + Vec3::new(x as f32, RADIUS, 0.0)).is_none_or(|g| g.dist > 2.0)));
        }
    }

    /// 둘이 처음부터 나란히 온 힘으로 달려도 바닥이 먼저 놓인다. 식탁의 섬에서 둘째 칸까지다.
    #[test]
    fn the_floor_is_there_for_two_who_run_side_by_side() {
        for late in [0, 8, 16] {
            for (first, speed) in [(0, 1.0), (1, 1.0), (0, 0.6)] {
                let mut w = world(&[0, 1]);
                for i in 0..2 { put(&mut w, i, Vec3::new(FIRST - 3.0, 0.0, [-TABLE, TABLE][i])) }
                let from = w.tick;
                while w.players.iter().flatten().any(|p| p.pos.x < FIRST + 25.0) {
                    let go = |i: usize| if who(&w, i).pos.x < FIRST + 25.0 && (i == first || w.tick - from >= late) { lean(&w, i, Vec3::X * speed) } else { IDLE };
                    w.step([go(0), go(1)]);
                    assert!(w.falls == 0 && w.tick - from < 60 * 12, "{late} {first} {speed} {:?}", w.players.iter().flatten().map(|p| p.pos).collect::<Vec<_>>());
                }
            }
        }
    }

    /// 길의 어디에서든, 달려들기 전에도, 한 번 뛰거나 돌진하며 달리면 빛이 끝까지 따라온다.
    #[test]
    fn one_jump_or_one_dash_never_stops_the_light() {
        for (k, act) in (0..LANES).flat_map(|k| (0..3).map(move |act| (k, act))) {
            for at in [-3.0f32, -1.0, 0.5, 1.0, 3.0, 5.0, 7.0] {
                // 혼자서 앞의 길을 다 걸어 둔다. 의자는 짝 없이도 온다.
                let mut w = world(&[k % 2]);
                finish(&mut w, 0..k);
                let (i, from, way, long) = (k % 2, lane(&w, k).from, lane(&w, k).way, lane(&w, k).long);
                put(&mut w, i, from - way * 4.5);
                let far = |w: &World| (who(w, i).pos - from).dot(way);
                let mut began = None;
                while far(&w) < long + 1.0 {
                    if far(&w) >= at && began.is_none() { began = Some(w.tick) }
                    let since = began.map_or(u32::MAX, |t| w.tick - t);
                    let mut inputs = [IDLE; 2];
                    inputs[i] = Input { jump: act < 2 && since < [2, 30][act.min(1)], dash: act == 2 && since < 2, ..lean(&w, i, way) };
                    w.step(inputs);
                    assert!(w.tick < 60 * 30, "{k} {act} {at}");
                }
                wait(&mut w, 40);
                assert!(lane(&w, k).done(&w) && w.falls == 0, "{k} {act} {at} {}", lane(&w, k).lit);
            }
        }
    }

    /// 옆에서 뛰어들거나, 짝의 바닥이 없는 데를 두 번 뛰어 건너거나, 길을 벗어났다 앞질러 돌아온 것은 걸은 것이 아니다.
    #[test]
    fn leaping_past_the_light_does_not_walk_the_lane() {
        for i in 0..2 {
            for far in [3.0, 5.0, 7.5] {
                let mut w = world(&[i]);
                let (from, across) = (lane(&w, i).from, Vec3::NEG_Z * lane(&w, i).from.z.signum());
                put(&mut w, i, from + across * 6.0 + Vec3::X * far);
                for t in 0..90 {
                    let mut inputs = [IDLE; 2];
                    let off = from.z - who(&w, i).pos.z;
                    inputs[i] = Input { jump: t < 30, ..lean(&w, i, Vec3::Z * (off * 0.25).clamp(-1.0, 1.0)) };
                    w.step(inputs);
                }
                let p = who(&w, i);
                assert!(p.ground.is_some() && (p.pos.z - from.z).abs() < 1.3 && lane(&w, i).lit == 0.0, "{i} {far} {} {}", p.pos, lane(&w, i).lit);
            }
            // 켜던 길에서 옆으로 벗어나 앞질러 와도 빛은 멈춘 데에 있다.
            let mut w = world(&[i]);
            let from = lane(&w, i).from;
            put(&mut w, i, from + Vec3::X * 0.2);
            stroll(&mut w, i, from.x + 2.0, 0.5);
            let lit = lane(&w, i).lit;
            for spot in [Vec3::new(2.0, 0.0, 2.0), Vec3::new(6.0, 0.0, 2.0), Vec3::X * 6.0] {
                for _ in 0..60 {
                    let mut inputs = [IDLE; 2];
                    inputs[i] = Bot::new(&w, i, who(&w, i)).walk(from + spot);
                    w.step(inputs);
                }
            }
            assert!((who(&w, i).pos - from).with_y(0.0).distance(Vec3::X * 6.0) < 0.6);
            assert!((lane(&w, i).lit - lit).abs() < 0.4, "{i} {lit} {}", lane(&w, i).lit);
            // 놓이지 않은 바닥 위를 온 힘으로 뛰어 지난다.
            let k = i + 2;
            for dash in [false, true] {
                let mut w = world(&[0, 1]);
                let from = lane(&w, k).from;
                put(&mut w, i, from - Vec3::X * 5.0);
                let mut most = 0.0f32;
                for _ in 0..180 {
                    let p = who(&w, i);
                    let edge = p.pos.x > from.x - 0.2 && p.ground.is_some();
                    let mut inputs = [IDLE; 2];
                    inputs[i] = Input { jump: edge || p.ground.is_none() && p.vel.y > 0.5, dash: dash && p.pos.x > from.x + 1.0, ..lean(&w, i, Vec3::X) };
                    w.step(inputs);
                    most = most.max(lane(&w, k).lit);
                }
                assert!(most < 1.0, "{k} {dash} {most}");
            }
        }
    }

    /// 사람처럼 달리다 말고 뛰고 돌진해도, 곧게만 달릴 때보다 조금 더 걸릴 뿐이다.
    #[test]
    fn hops_and_dashes_on_the_way_cost_little() {
        for who in [&[0][..], &[1], &[0, 1]] {
            let mut took = vec![];
            for seed in 0..18u32 {
                let mut w = world(who);
                let mut roll = dice(seed);
                let mut held = [(0u32, false, Vec2::ZERO); 2];
                while w.room() == Some(0) {
                    let mut inputs = [w.bot(0), w.bot(1)];
                    // 첫 씨앗은 곧게만 달린다.
                    for (i, p) in w.players.iter().enumerate().filter_map(|(i, p)| Some((i, p.as_ref()?))).filter(|_| seed > 0) {
                        let runs = p.ground.is_some() && p.vel.with_y(0.0).length() > 6.0;
                        if held[i].0 == 0 && runs && roll(70) == 0 { held[i] = (1 + roll(20), roll(2) == 0, inputs[i].stick) }
                        if held[i].0 > 0 {
                            held[i].0 -= 1;
                            if held[i].1 { inputs[i].dash = true } else { inputs[i].jump = true }
                        }
                        // 사람은 뛴 뒤에도 가던 쪽으로 스틱을 민다.
                        if p.ground.is_none() && held[i].2 != Vec2::ZERO { inputs[i].stick = held[i].2 } else if held[i].0 == 0 { held[i].2 = Vec2::ZERO }
                    }
                    w.step(inputs);
                    assert!(w.time() < 60 * 90, "{who:?} {seed} {:?}", (0..LANES).map(|k| (lane(&w, k).lit, lane(&w, k).done(&w))).collect::<Vec<_>>());
                }
                took.push(w.time() as f32 / 60.0);
            }
            println!("{who:?} {took:.1?}");
            assert!(took.iter().all(|t| *t < took[0] * 1.5), "{who:?} {took:.1?}");
        }
    }

    /// 길의 끝이나 가운데에 내려서서 기다리기만 해서는 켜지지 않는다.
    #[test]
    fn standing_on_a_lane_does_not_walk_it() {
        for (k, far) in (0..2).flat_map(|k| [2.5, 5.0, 7.4].map(|far| (k, far))).chain([(4, 11.4), (5, 11.4)]) {
            let mut w = world(&[k % 2]);
            finish(&mut w, 0..if k > 3 { 4 } else { 0 });
            let at = lane(&w, k).from + lane(&w, k).way * far;
            put(&mut w, k % 2, at);
            wait(&mut w, 300);
            assert_eq!(lane(&w, k).lit, 0.0, "{k} {far}");
        }
    }

    /// 앞으로 걸으면 차례로 오고 되돌아 걸으면 모두 물러난다. 둘이면 제 걸음만 듣는다.
    #[test]
    fn walking_back_undoes_the_walk() {
        for i in 0..2 {
            let mut w = world(&[0, 1]);
            let at = lane(&w, i).from;
            put(&mut w, 1 - i, at + Vec3::X * 0.2);
            stroll(&mut w, 1 - i, at.x + 5.0, 0.5);
            assert_eq!(values(&w, i), [0.0; 4], "남의 길 {i}");
            put(&mut w, 1 - i, Vec3::new(PORCH + 3.0, 0.0, 0.0));
            put(&mut w, i, at + Vec3::X * 0.2);
            stroll(&mut w, i, at.x + 4.0, 0.4);
            let half = values(&w, i);
            assert!(half[..2] == [1.0; 2] && half[3] == 0.0, "{half:?}");
            stroll(&mut w, i, at.x + 0.4, 0.4);
            wait(&mut w, 60);
            assert!(values(&w, i)[2..].iter().all(|&v| v == 0.0) && !lane(&w, i).done(&w), "{:?}", values(&w, i));
        }
    }

    /// 길을 떠나면 둘일 때 120틱, 혼자면 600틱 버틴다. 버티는 사이에 짝이 떠나면 처음부터 600틱이다. 누가 선 조각은 물러나지 않는다.
    #[test]
    fn a_half_walked_floor_waits_and_never_leaves_its_rider() {
        let held = |who: &[usize], leaves: bool, k: usize| {
            let mut w = world(who);
            let i = if who.len() > 1 { k % 2 } else { who[0] };
            let at = lane(&w, k).from;
            put(&mut w, i, at + Vec3::X * 0.2);
            stroll(&mut w, i, at.x + 4.5, 0.5);
            wait(&mut w, 40);
            put(&mut w, i, Vec3::new(PORCH + 3.0, 0.0, 0.0));
            let (from, lit) = (w.tick, lane(&w, k).lit);
            let mut ticks = 0;
            while lane(&w, k).lit == lit {
                if leaves && ticks == 100 { w.leave(1 - i) }
                w.step([IDLE; 2]);
                ticks = w.tick - from;
                assert!(ticks < 900);
            }
            ticks
        };
        for k in 0..2 {
            assert!((118..=123).contains(&held(&[0, 1], false, k)));
            assert!((698..=703).contains(&held(&[0, 1], true, k)));
            for i in 0..2 {
                assert!((598..=603).contains(&held(&[i], false, k)));
            }
        }
        for i in 0..2 {
            let mut w = world(&[0, 1]);
            let (at, on) = (lane(&w, i).from, lane(&w, i).parts[0].1);
            put(&mut w, i, at + Vec3::X * 0.2);
            stroll(&mut w, i, at.x + 4.5, 0.5);
            wait(&mut w, 40);
            put(&mut w, 1 - i, on);
            put(&mut w, i, Vec3::new(PORCH + 3.0, 0.0, 0.0));
            for _ in 0..1200 {
                w.step([IDLE; 2]);
                assert!(who(&w, 1 - i).pos.y > RADIUS - 0.1 && values(&w, i)[0] == 1.0);
            }
            put(&mut w, 1 - i, Vec3::new(PORCH + 3.0, 0.0, 2.0));
            wait(&mut w, 400);
            assert_eq!(values(&w, i), [0.0; 4]);
        }
    }

    /// 짝을 태우지 않고 걸은 판은 길을 끝내지 않는다. 데려와 태우고 건네야 끝나고, 그러면 골이 메워진다.
    #[test]
    fn a_gulf_is_crossed_only_on_the_partners_steps() {
        for k in [4, 5] {
            let (walker, mate) = (k % 2, 1 - k % 2);
            let mut w = world(&[0, 1]);
            finish(&mut w, 0..k);
            let (from, way, raft) = (lane(&w, k).from, lane(&w, k).way, lane(&w, k).raft.clone().unwrap());
            let west = Vec3::new(FIRST + GULFS[walker].1, 0.0, GULFS[walker].0);
            let [board, end] = [raft.board, GULF - raft.board].map(|far| from.x + way.x * far.clamp(0.4, GULF - 0.4));
            let start = |w: &mut World| put(w, walker, from + way * 0.3);
            // 태우지 않고 두 번 오간다.
            put(&mut w, mate, west - Vec3::X * 1.0);
            start(&mut w);
            for x in [from.x + way.x * 11.6, from.x + way.x * 0.4, from.x + way.x * 11.6, from.x + way.x * 0.4] { stroll(&mut w, walker, x, 0.8) }
            wait(&mut w, 60);
            assert!(!lane(&w, k).done(&w), "빈 판 {k}");
            // 건너편에서 올라타기만 해도 끝나지 않는다.
            stroll(&mut w, walker, end, 0.8);
            wait(&mut w, 60);
            put(&mut w, mate, west + Vec3::X * (GULF - RAFT / 2.0));
            wait(&mut w, 60);
            assert!(w.riding(raft.set) && !lane(&w, k).done(&w), "동쪽에서 탐 {k}");
            put(&mut w, mate, west - Vec3::X * 1.0);
            stroll(&mut w, walker, board, 0.8);
            wait(&mut w, 60);
            // 태우고 걸으면 실려 간다. 가운데서 멈추면 함께 멈추고, 뛰어도 탄 것이다.
            stroll(&mut w, mate, west.x + RAFT / 2.0, 0.6);
            wait(&mut w, 30);
            assert!(w.riding(raft.set) && lane(&w, k).raft.as_ref().unwrap().aboard);
            stroll(&mut w, walker, from.x + way.x * 6.0, 0.6);
            wait(&mut w, 30);
            let rest = who(&w, mate).pos;
            assert!(rest.x - west.x > 4.0 && rest.y > RADIUS - 0.1 && !lane(&w, k).done(&w), "{k} {rest}");
            let mut hop = [IDLE; 2];
            hop[mate] = Input { jump: true, ..IDLE };
            w.step(hop);
            stroll(&mut w, walker, end, 0.6);
            wait(&mut w, 200);
            assert!(lane(&w, k).done(&w) && who(&w, mate).pos.x > west.x + GULF - RAFT && w.falls == 0, "{k} {}", who(&w, mate).pos);
            assert!((0..12).all(|x| w.level.firm(west + Vec3::X * (x as f32 + 0.5)) || x == 0 || x == 11), "메워지지 않은 골 {k}");
        }
    }

    /// 짝이 떠나거나 길을 버려도 판에 탄 사람은 5초 안에 뭍에 닿고, 혼자서 끝까지 간다.
    #[test]
    fn nobody_is_left_on_a_raft() {
        for (k, leaves) in [(4, true), (5, true), (4, false), (5, false)] {
            let (walker, mate) = (k % 2, 1 - k % 2);
            let mut w = world(&[0, 1]);
            finish(&mut w, 0..k);
            let (from, way, board) = (lane(&w, k).from, lane(&w, k).way, lane(&w, k).raft.as_ref().unwrap().board);
            put(&mut w, walker, from + way * 0.3);
            stroll(&mut w, walker, from.x + way.x * (GULF - 0.6), 0.8);
            stroll(&mut w, walker, from.x + way.x * board.clamp(0.4, GULF - 0.4), 0.8);
            wait(&mut w, 40);
            put(&mut w, mate, Vec3::new(FIRST + GULFS[walker].1 + 2.0, 0.0, GULFS[walker].0));
            wait(&mut w, 5);
            stroll(&mut w, walker, from.x + way.x * 6.0, 0.6);
            if leaves { w.leave(walker) } else { put(&mut w, walker, Vec3::new(FIRST + 25.0, 0.0, from.z)) }
            let mut ticks = 0;
            while lane(&w, k).lit > 0.0 && !lane(&w, k).done(&w) {
                w.step([IDLE; 2]);
                ticks += 1;
                assert!(ticks < if leaves { 150 } else { 420 }, "{k} {leaves} {}", lane(&w, k).lit);
            }
            wait(&mut w, 30);
            let p = who(&w, mate).pos;
            assert!(p.y > RADIUS - 0.1 && w.falls == 0, "{p}");
            while w.room() == Some(0) {
                w.step([w.bot(0), w.bot(1)]);
                ticks += 1;
                assert!(ticks < 60 * 30, "{k} {leaves}");
            }
        }
    }

    /// 다 걸은 길은 저장했다 이어도 놓여 있다.
    #[test]
    fn finished_lanes_are_there_when_the_castle_is_opened_again() {
        for n in 0..=LANES {
            let mut w = world(&[0]);
            w.level.switches.iter_mut().take(n).for_each(|s| s.on_until = u32::MAX);
            w.level.floor_mut().throne.ready = false;
            // 모두 걸었으면 문이 열리는 화면 동안 멈춘다.
            wait(&mut w, 300);
            for k in 0..LANES {
                assert!(values(&w, k).iter().all(|&v| v == f32::from(k < n)), "{n} {k}");
                assert!(k >= n || lane(&w, k).parts.iter().all(|p| w.level.firm(p.1)), "{n} {k} {:?}", lane(&w, k).parts.iter().map(|p| w.level.firm(p.1)).collect::<Vec<_>>());
            }
        }
    }

    /// 어디서 떨어져도 가까운 식탁이나 바닥으로 돌아온다.
    #[test]
    fn a_fall_returns_nearby() {
        // 서 있던 자리와, 거기서 떨어지는 자리.
        let falls = [(0, 7.0, -1.0), (0, 7.0, 1.0), (2, 15.0, -1.0), (2, 15.0, 1.0), (4, 25.0, -1.0), (4, 25.0, 1.0), (5, 39.0, -1.0), (5, 39.0, 1.0)];
        for (i, (done, x, side)) in (0..2).flat_map(|i| falls.map(|f| (i, f))) {
            for (dx, dz) in [(3.0, 0.0), (0.0, -side * TABLE)] {
                let mut w = world(&[0, 1]);
                finish(&mut w, 0..done);
                put(&mut w, i, Vec3::new(FIRST + x, 0.0, side * TABLE));
                wait(&mut w, 10);
                let p = w.players[i].as_mut().unwrap();
                p.pos += Vec3::new(dx, 0.5, dz);
                p.ground = None;
                let from = p.pos;
                // 성한 데가 있으면 떨어지지 않는다.
                if w.level.ground_below(from).is_some_and(|g| g.dist < 3.0) { continue }
                let mut ticks = 0;
                while { let p = who(&w, i); !p.active() || p.ground.is_none() } {
                    w.step([IDLE; 2]);
                    ticks += 1;
                    assert!(ticks < 60 * 6);
                }
                let at = who(&w, i).pos;
                assert!(at.distance(from) < 6.0 && at.y > 0.0, "{i} {done} {from} {at}");
            }
        }
    }

    /// 모든 능력과 장화가 있어도 한 줄이라도 덜 걸으면 문이 열리지 않는다. 혼자서도, 둘이 함께 꾀를 내도 그렇다.
    #[test]
    fn nothing_opens_the_door_but_walking_every_lane() {
        for skipped in 0..LANES {
            for (who, seed) in [&[0][..], &[1], &[0, 1]].into_iter().flat_map(|who| (0..12u32).map(move |s| (who, s))) {
                let mut w = world(who);
                w.party.wares.push(Ware::Boots);
                let n = lane(&w, skipped).switch;
                w.level.switches.iter_mut().enumerate().filter(|(k, _)| *k != n).for_each(|(_, s)| s.on_until = u32::MAX);
                wait(&mut w, 100);
                let l = lane(&w, skipped).clone();
                for &i in who {
                    let at = [Vec3::new(LAST + 1.0, 0.0, 2.0), l.from + l.way * 4.5 + Vec3::Z * 2.0, l.from - Vec3::X * 0.5][(seed as usize + i) % 3];
                    put(&mut w, i, at);
                }
                let mut roll = dice(seed + skipped as u32 * 101 + 1);
                let mut inputs = [IDLE; 2];
                // 빛이 지나간 데와, 짝이 판에 실려 간 거리.
                let (mut lit, mut borne) = (0.0f32, 0.0);
                for t in 0..60 * 20 {
                    if t % 12 == 0 {
                        for &i in who {
                            let way = Vec3::X * if roll(3) == 0 { -0.6 } else { 0.6 };
                            inputs[i] = wild(&w, i, &mut roll, way);
                        }
                    }
                    let was = lane(&w, skipped).lit;
                    w.step(inputs);
                    let now = lane(&w, skipped);
                    if now.done(&w) {
                        assert!(l.long - lit < 0.6 || l.raft.is_some(), "{skipped} {who:?} {seed} {lit}");
                        assert!(l.raft.is_none() || who.len() < 2 || borne > 6.0, "{skipped} {seed} 실려 간 거리 {borne}");
                        break;
                    }
                    assert!((now.lit - was).abs() <= PACE + 1e-3 && w.room() == Some(0) && !w.level.group_on(WALKED, w.tick), "{skipped} {who:?} {seed}");
                    lit = lit.max(now.lit);
                    let aboard = now.raft.as_ref().is_some_and(|r| r.aboard);
                    borne = if aboard { borne + (now.lit - was).abs() } else { 0.0 };
                }
            }
        }
    }

    /// 아무렇게나 뛰어다닌 뒤에도, 짝이 떠난 뒤에도 끝까지 갈 수 있다.
    #[test]
    fn no_mess_ever_locks_the_room() {
        let mut worst = 0;
        for seed in 1..60u32 {
            let mut w = world(&[0, 1]);
            let mut roll = dice(seed);
            let mut inputs = [IDLE; 2];
            for t in 0..60 * 25 {
                if t % 12 == 0 {
                    inputs = [0, 1].map(|i| wild(&w, i, &mut roll, Vec3::X * 0.5));
                }
                w.step(inputs);
            }
            if seed.is_multiple_of(3) { w.leave(seed as usize % 2) }
            let from = w.tick;
            while w.room() == Some(0) {
                w.step([w.bot(0), w.bot(1)]);
                assert!(w.tick - from < 60 * 60, "{seed} {:.1?} {:?}", w.players.iter().flatten().map(|p| p.pos).collect::<Vec<_>>(), (0..LANES).map(|k| (lane(&w, k).lit, lane(&w, k).done(&w))).collect::<Vec<_>>());
            }
            worst = worst.max(w.tick - from);
        }
        println!("가장 오래 걸린 마무리 {:.1}초", worst as f32 / 60.0);
    }

    /// 첨탑의 밥집에 선 사람들. 걸음의 규칙은 거기에서도 같다.
    fn hall(players: &[usize]) -> World {
        let mut w = crate::steeple::tests::wake(players, 0, 0.0);
        w.reveal = None;
        w
    }

    /// 밥집의 길 가운데 `owner`의 `rank`번째 칸.
    fn cell(w: &World, owner: usize, rank: usize) -> usize {
        floor(w).throne.lanes.iter().position(|l| w.level.switches[l.switch].group == crate::steeple::BOARD && l.owner == owner && l.rank == Some(rank)).unwrap()
    }

    fn far(w: &World, i: usize, k: usize) -> f32 {
        lane(w, k).measure(who(w, i).pos).0
    }

    /// 휜 길을 따라 `to`까지 `speed`만큼 기울여 간다. 틱마다 `also`를 함께 누른다.
    fn bend(w: &mut World, i: usize, k: usize, to: f32, speed: f32, also: impl Fn(f32) -> Input) {
        let sign = (to - far(w, i, k)).signum();
        for _ in 0..600 {
            let at = far(w, i, k);
            if (to - at) * sign <= 0.0 { return }
            let way = (lane(w, k).at(at + sign * 1.5).0 - who(w, i).pos).with_y(0.0).normalize() * speed;
            let mut inputs = [IDLE; 2];
            inputs[i] = Input { stick: lean(w, i, way).stick, ..also(at) };
            w.step(inputs);
        }
        panic!("{to}에 닿지 못했다: {}", far(w, i, k));
    }

    /// 휜 상에서도 한 번 뛰거나 돌진하며 달려도 빛이 끝까지 따라온다.
    #[test]
    fn one_jump_or_one_dash_never_stops_the_light_on_the_boards() {
        for (i, act, from) in (0..2).flat_map(|i| (0..3).flat_map(move |act| [0.5f32, 1.0, 3.0, 5.0].map(|at| (i, act, at)))) {
            let mut w = hall(&[i]);
            let k = cell(&w, i, 0);
            let at = lane(&w, k).at(-3.0).0;
            put(&mut w, i, at);
            let leap = [0.6, 4.0, 1.0][act];
            bend(&mut w, i, k, CELL - 0.8, 1.0, |at| {
                let now = (from..from + leap).contains(&at);
                Input { jump: act < 2 && now, dash: act == 2 && now, ..IDLE }
            });
            wait(&mut w, 60);
            assert!(lane(&w, k).done(&w) && w.falls == 0, "{i} {act} {from} {}", lane(&w, k).lit);
        }
    }

    /// 휜 상의 가운데에 내려서서 기다리기만 해서는 켜지지 않는다. 쉬는 사람의 그림자가 걷기 전까지다.
    #[test]
    fn standing_on_a_board_does_not_walk_it() {
        for (i, far) in (0..2).flat_map(|i| [2.5, 4.0, 6.0].map(|far| (i, far))) {
            let mut w = hall(&[0, 1]);
            let k = cell(&w, i, 0);
            let at = lane(&w, k).at(far).0;
            put(&mut w, i, at);
            wait(&mut w, ferry::REST - 20);
            assert_eq!(lane(&w, k).lit, 0.0, "{i} {far}");
        }
    }

    /// 휜 상에서도 되돌아 걸으면 널이 물러나고, 떠나면 120틱 버틴 뒤에 물러난다. 누가 선 널은 그대로다.
    #[test]
    fn a_half_walked_board_follows_and_waits() {
        for i in 0..2 {
            let mut w = hall(&[0, 1]);
            let k = cell(&w, i, 0);
            let at = lane(&w, k).at(0.2).0;
            put(&mut w, i, at);
            bend(&mut w, i, k, 4.0, 0.4, |_| IDLE);
            let half = values(&w, k);
            assert!(half[..2] == [1.0; 2] && half[3] == 0.0, "{half:?}");
            bend(&mut w, i, k, 0.4, 0.4, |_| IDLE);
            wait(&mut w, 60);
            assert!(values(&w, k)[2..].iter().all(|&v| v == 0.0) && !lane(&w, k).done(&w), "{:?}", values(&w, k));
            for rider in [false, true] {
                let mut w = hall(&[0, 1]);
                put(&mut w, i, at);
                bend(&mut w, i, k, 4.5, 0.5, |_| IDLE);
                wait(&mut w, 40);
                if rider {
                    let on = lane(&w, k).parts[0].1;
                    put(&mut w, 1 - i, on);
                }
                let door = crate::steeple::board::DOOR[0] + Vec3::X;
                put(&mut w, i, door);
                let (from, lit) = (w.tick, lane(&w, k).lit);
                while lane(&w, k).lit == lit && w.tick - from < 130 { wait(&mut w, 1) }
                assert!(if rider { lane(&w, k).lit == lit && values(&w, k)[0] == 1.0 } else { (118..=123).contains(&(w.tick - from)) }, "{i} {rider} {}", w.tick - from);
            }
        }
    }

    /// 짝의 널이 아직 오지 않은 데를 떠서 지난 것은 걸은 것이 아니다.
    #[test]
    fn flying_over_missing_boards_does_not_walk_them() {
        for (i, laid) in (0..2).flat_map(|i| [false, true].map(|laid| (i, laid))) {
            let mut w = hall(&[0, 1]);
            let (k, mate) = (cell(&w, i, 1), cell(&w, 1 - i, 0));
            if laid { finish(&mut w, [mate]) }
            for t in 0..60 {
                let at = lane(&w, k).at(0.2 + t as f32 * 0.1).0;
                let p = w.players[i].as_mut().unwrap();
                (p.pos, p.vel, p.ground) = (at + Vec3::Y * (RADIUS + 1.0), Vec3::ZERO, None);
                w.step([IDLE; 2]);
            }
            assert_eq!(lane(&w, k).lit > 3.0, laid, "{i} {}", lane(&w, k).lit);
        }
    }
}
