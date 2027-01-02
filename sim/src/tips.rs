//! 지금 손댈 장치와 거기에 쓸 스킬. 글 없이 표와 버튼 그림으로만 알린다. 규칙은 바꾸지 않고 화면만 읽는다.

use glam::Vec3;

use crate::castle::Place;
use crate::level::{Level, SwitchKind};
use crate::spell::Spell;
use crate::{World, garden, rooms};

/// `at`에 있는 것에 `spell`을 쓴다. 스킬로 하는 일이 아니면 `None`이다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Tip {
    pub at: Vec3,
    pub spell: Option<Spell>,
}

/// 이보다 가까운 장치만 알린다. 옆으로, 위아래로.
const NEAR: [f32; 2] = [12.0, 8.0];

impl World {
    /// 이 사람이 제 손으로 쓸 수 있는 스킬인지. 혼자거나 짝이 쉬면 짝의 것도 쓴다.
    pub fn own(&self, i: usize, spell: Spell) -> bool {
        self.covers(i) || Spell::of(spell.element(), i) == spell
    }

    /// `i`번 사람에게 지금 알릴 것. 제가 할 일이 있으면 짝의 일보다 먼저다.
    pub fn tip(&self, i: usize) -> Option<Tip> {
        let p = self.players[i].as_ref().filter(|p| p.active() && p.stream.is_none())?;
        let floor = self.level.floor.as_ref()?;
        if !self.casts(i) || floor.fighting().is_some() || self.trip().is_some() || self.bout().is_some() {
            return None;
        }
        let room = floor.room(p.pos);
        let mine = |t: &Tip| t.spell.is_none_or(|s| self.own(i, s));
        // 나무를 마친 뒤에는 거기에 남은 장치가 없다.
        if floor.place == Place::Garden && room == 1 {
            return garden::tree::tip(self, i);
        }
        let close = |t: &Tip| {
            let gap = t.at - p.pos;
            gap.with_y(0.0).length() < NEAR[0] && gap.y.abs() < NEAR[1] && floor.room(t.at) == room
        };
        let cost = |t: &Tip| (!mine(t), t.at.distance(p.pos));
        let known = |t: &Tip| t.spell.is_none_or(|s| self.can(s.element().skill()));
        let tips = devices(self).into_iter().filter(|t| close(t) && known(t));
        tips.min_by(|a, b| cost(a).partial_cmp(&cost(b)).expect("거리는 수다"))
    }
}

fn devices(w: &World) -> Vec<Tip> {
    let level: &Level = &w.level;
    let Some(floor) = &level.floor else { return vec![] };
    let on = |g: usize| level.group_on(g, w.tick);
    let whirled = |at: Vec3| floor.spells.whirl.as_ref().is_some_and(|c| (c.wind.pos - at).with_y(0.0).length() < 4.0);
    let mut tips = vec![];
    for s in level.switches.iter().filter(|s| s.on_until < w.tick.max(1) && !on(s.group)) {
        // 이미 건너간 바람길은 다시 돌릴 일이 없다.
        if floor.currents.iter().any(|c| c.turn == Some(s.group) && c.arrive.is_some_and(on)) {
            continue;
        }
        let spell = match s.kind {
            // 떠올라야 닿는 것은 회오리가 먼저다.
            SwitchKind::Vane | SwitchKind::Basin if floor.place == Place::Rooms && rooms::raised(s.group) && !whirled(s.pos) => Some(Spell::Whirl),
            SwitchKind::Vane => Some(Spell::Gust),
            SwitchKind::Basin => Some(Spell::Jet),
            SwitchKind::Brazier => Some(Spell::Ember),
            SwitchKind::Target | SwitchKind::Plate | SwitchKind::Orb(_) | SwitchKind::Wedge => None,
            SwitchKind::Touch | SwitchKind::Landing => continue,
        };
        tips.push(Tip { at: s.pos, spell });
    }
    for pool in floor.pools.iter().filter(|p| p.full() && !p.frozen(w.tick)) {
        tips.push(Tip { at: pool.top, spell: Some(Spell::Frost) });
    }
    for a in level.anchors.iter().filter(|a| a.group.is_none_or(on) && !crate::keep::court::tied(w)) {
        tips.push(Tip { at: a.pos, spell: Some(Spell::Vine) });
    }
    for c in floor.currents.iter().filter(|c| !c.flight && c.relay.is_none() && c.stop.is_none() && c.wakes.is_none_or(on) && !c.arrive.is_some_and(on)) {
        if c.delivers() {
            tips.push(Tip { at: c.at(c.line, 0.5), spell: None });
        } else if let Some(at) = c.lift.filter(|at| !whirled(*at)) {
            tips.push(Tip { at, spell: Some(Spell::Whirl) });
        }
    }
    tips
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::{Block, Look};
    use crate::rpg::Skill;
    use crate::Input;

    fn world(place: Place, players: &[usize]) -> World {
        let mut w = World::new(Level::of(place));
        w.story = false;
        players.iter().for_each(|&i| w.join(i));
        w
    }

    /// 자동 입력으로 나무를 끝낼 때까지, 땅에 선 사람에게는 늘 할 일이 보인다. 알린 스킬은 배운 것이다.
    #[test]
    fn the_tree_always_says_what_is_next() {
        for players in [&[0][..], &[0, 1]] {
            let mut w = world(Place::Garden, players);
            assert!(w.start_in(1));
            w.enter(Place::Garden);
            w.start_in(1);
            let (at, _) = garden::tree::ENTER;
            w.stand(at + Vec3::X * garden::SPANS[1][0]);
            let mut lit = 0;
            let mut said = std::collections::BTreeSet::new();
            while w.trip().is_none() {
                w.step([w.bot(0), w.bot(1)]);
                assert!(w.tick < 60 * 400, "{players:?} {said:?}");
                for &i in players {
                    if let Some((top, _)) = garden::tree::step(&w, i) {
                        let foot = w.players[i].as_ref().unwrap().pos;
                        assert!(top.distance(foot) < 40.0, "{top} {foot}");
                        lit += 1;
                    }
                    if let Some(t) = w.tip(i) {
                        said.insert(format!("{:?} {}", t.spell, t.at.round()));
                    }
                }
            }
            assert!(said.len() >= 11 && lit > 600, "{players:?} {lit} {said:?}");
        }
    }

    /// 발판 끝을 조금 빗나갈 뜀은 안쪽으로 틀고, 세기는 그대로 둔다. 멀거나 반대로 가는 뜀은 두고 본다.
    #[test]
    fn near_misses_bend_toward_the_branch() {
        let mut l = Level::shell(Place::Roof, &[-40.0, 40.0], &[], 50.0);
        let (top, wide) = (Vec3::Y * 3.0, Vec3::new(2.0, 0.5, 2.0));
        l.blocks.push(Block { center: top - Vec3::Y * wide.y, half: wide, rot: glam::Quat::IDENTITY, look: Look::Stage });
        let bend = |side: f32, way: f32| {
            let feet = top + Vec3::new(-6.0 - wide.x, 0.5, wide.z + side);
            let vel = Vec3::new(way * 8.0, 11.0, 0.0);
            (l.landing(feet, vel, Vec3::X * way), Vec3::X * way)
        };
        let (bent, wish) = bend(1.0, 1.0);
        assert!(bent.z < -0.05 && (bent.length() - wish.length()).abs() < 1e-4, "{bent}");
        for (side, way) in [(6.0, 1.0), (1.0, -1.0)] {
            let (bent, wish) = bend(side, way);
            assert_eq!(bent, wish);
        }
    }

    /// 지붕의 바람개비가 가까워지면 둘 다에게 돌풍을 알리고, 돌린 뒤에는 그 바람개비를 다시 알리지 않는다.
    #[test]
    fn a_vane_names_the_gust_until_it_turns() {
        let mut w = world(Place::Roof, &[0, 1]);
        assert!(w.start_in(1));
        w.party.learn(Skill::Wind);
        while w.tip(0).is_none_or(|t| t.spell.is_none()) || w.tip(1).is_none_or(|t| t.spell.is_none()) {
            w.step([w.bot(0), w.bot(1)]);
            assert!(w.tick < 60 * 120);
        }
        let at = w.tip(0).unwrap().at;
        for i in [0, 1] {
            assert_eq!(w.tip(i), Some(Tip { at, spell: Some(Spell::Gust) }));
            assert_eq!(w.own(i, Spell::Gust), i == 0);
        }
        let vane = w.level.switches.iter().position(|s| s.pos == at).unwrap();
        assert!(w.level.switches[vane].kind == SwitchKind::Vane);
        w.level.switches[vane].on_until = u32::MAX;
        assert!((0..2).all(|i| w.tip(i).is_none_or(|t| t.at != at)));
    }

    /// 첫 스테이지의 바람개비 앞에서는 1P에게 돌풍을, 짝에게도 같은 것을 알리고, 돌린 뒤에는 바람길을 알린다.
    #[test]
    fn the_first_vane_names_the_gust_then_the_stream() {
        let mut w = world(Place::Rooms, &[0, 1]);
        w.party.learn(Skill::Wind);
        w.level.switches.iter_mut().filter(|s| s.kind == SwitchKind::Orb(Skill::Wind)).for_each(|s| s.on_until = u32::MAX);
        let c = w.level.floor.as_ref().unwrap().currents[1].clone();
        let vane = w.level.switches.iter().position(|s| Some(s.group) == c.turn).unwrap();
        w.stand(w.level.switches[vane].pos.with_y(0.0) + Vec3::new(-1.0, 0.0, 2.0));
        (0..60).for_each(|_| w.step([Input::IDLE; 2]));
        for i in [0, 1] {
            assert_eq!(w.tip(i).unwrap().spell, Some(Spell::Gust));
            assert_eq!(w.own(i, Spell::Gust), i == 0);
        }
        w.level.switches[vane].on_until = w.tick + 600;
        w.step([Input::IDLE; 2]);
        let tip = w.tip(0).unwrap();
        assert!(tip.spell.is_none() && tip.at.distance(c.at(1, 0.5)) < 0.1, "{tip:?}");
    }
}
