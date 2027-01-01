//! 짝을 기다렸다 건네주는 판. 옛 만찬장의 판(`Raft`)은 태우러 되돌아 걸어야 하지만, 이것은 탈 사람의 발 앞에서 떠난다.
//! 걷는 사람이 먼저 다 걸어 두었어도 탄 다음에 떠난다. 걸을 사람이 없거나 오래 쉬면 그의 그림자가 걷고, 탈 사람이 없으면 빈 판이 간다.

use super::steps::{Lane, WIDE};
use crate::World;

/// 판이 떠나고 돌아오는 빠르기(m/틱)와, 걷던 데서 이보다 멀리 건너뛴 걸음은 세지 않는 거리.
const PACE: f32 = 0.24;
const NEAR: f32 = 2.0;
/// 골의 끝에서 끝까지 판이 가는 가장 짧은 틱.
const CROSS: u32 = 30;
/// 이만큼(틱) 한자리에 서 있으면 쉬는 것으로 본다. 막힌 문을 밀고 선 사람도 마찬가지다.
pub const REST: u32 = 180;

#[derive(Clone, Debug)]
pub struct Ferry {
    pub set: usize,
    /// 앞으로 걸어 나가지 못하게 판의 앞을 막은 줄. 건너편에 닿으면 풀린다.
    pub rope: usize,
    /// 걷는 사람이 닿은 데.
    pub far: f32,
    pub aboard: bool,
}

impl Ferry {
    /// 건너편에 대고 앞의 줄을 푼다. 다 닿았으면 `true`.
    pub(super) fn dock(&self, w: &mut World, ticks: u32) -> bool {
        let there = w.turn_to(self.set, 1.0, ticks);
        if there {
            w.level.blocks[self.rope].center.y = SUNK;
        }
        there
    }
}

/// 푼 줄의 상자가 묻히는 깊이.
const SUNK: f32 = -200.0;

/// 그 사람의 길을 그림자가 대신 걸어야 하는지: 없거나, 새 층에서 오래 쉬고 있다.
pub(super) fn away(w: &mut World) -> [bool; 2] {
    let counts = w.level.floor_mut().place.remade();
    let still: [bool; 2] = std::array::from_fn(|i| w.players[i].as_ref().is_some_and(|p| counts && p.speed() < 0.5));
    let rest = &mut w.level.floor_mut().throne.rest;
    for (n, still) in rest.iter_mut().zip(still) {
        *n = if still { *n + 1 } else { 0 };
    }
    let rest = *rest;
    std::array::from_fn(|i| w.players[i].is_none() || rest[i] > REST)
}

/// 오래 쉬고 있는 사람. `away`가 세어 둔 것을 읽기만 한다.
pub(crate) fn resting(w: &World) -> [bool; 2] {
    w.level.floor.as_ref().expect("층 안이다").throne.rest.map(|n| n > REST)
}

/// 한 틱. 다 건넸으면 `true`.
pub(super) fn step(w: &mut World, lane: &mut Lane, who: [usize; 2], away: [bool; 2]) -> bool {
    let Some(mut f) = lane.ferry.take() else { return false };
    // 혼자면 어느 상에 섰든 걷는 사람이 되고, 판에 오르면 타는 사람이 된다.
    let (owner, mate, solo) = (who[lane.owner], who[1 - lane.owner], who[0] == who[1]);
    let sets = &w.level.floor.as_ref().expect("층 안이다").sets;
    // 두 사람이 상을 바꾸어 서는 중이라도, 걷는 상에 선 사람의 걸음이면 듣는다.
    let foot = [owner, mate].into_iter().filter_map(|i| lane.foot(w.players[i].as_ref()?, sets)).filter(|&at| at <= f.far + NEAR).reduce(f32::max);
    lane.lead = foot.map(|_| owner);
    f.far = f.far.max(foot.unwrap_or(0.0));
    let on = w.riding(f.set);
    let rides = on && w.players[mate].as_ref().is_some_and(|p| p.ground.is_some() && sets[f.set].blocks.iter().any(|b| w.level.blocks[b.0].holds(p.pos)));
    // 판 위에서 뛰어도 탄 것이다.
    f.aboard = rides || f.aboard && w.players[mate].as_ref().is_some_and(|p| p.ground.is_none());
    // 골을 뛰어넘어 이미 건너편에 선 사람은 기다리지 않는다.
    let past = |i: usize| w.players[i].as_ref().is_some_and(|p| p.ground.is_some() && lane.measure(p.pos).0 > lane.long);
    let beyond = !rides && past(mate);
    let empty = solo || away[1 - lane.owner] || beyond;
    // 걷다 만 판의 앞에 탈 사람이 와서 섰는데 걸을 사람이 없으면 판이 데리러 돌아온다.
    let waits = !f.aboard && (solo || away[lane.owner]) && w.players[mate].as_ref().is_some_and(|p| {
        let (far, by, _) = lane.measure(p.pos);
        p.ground.is_some() && (-NEAR * 1.5..0.5).contains(&far) && by > WIDE
    });
    let goal = match (f.aboard || empty && !waits, solo && f.aboard || away[lane.owner]) {
        (false, _) => 0.0,
        (true, true) if f.aboard || beyond || past(owner) => lane.long,
        // 쉬는 사람의 앞에서 판이 저 혼자 떠나지 않는다.
        (true, _) => f.far,
    };
    lane.lit += (goal - lane.lit).clamp(-PACE, PACE);
    let (set, carried) = (f.set, f.aboard || empty);
    let there = w.turn_to(set, lane.lit / lane.long, CROSS);
    lane.ferry = Some(f);
    there && carried && lane.lit == lane.long
}
