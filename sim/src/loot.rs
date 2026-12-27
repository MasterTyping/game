//! 궤와 자물쇠와, 뜰에서 받는 부탁. 모두 스위치의 한 갈래라 저장과 문은 스위치의 규칙을 그대로 따른다.

use glam::Vec3;

use crate::World;
use crate::castle::Place;
use crate::level::{Switch, SwitchKind};
use crate::rpg::{Event, Loot, Party, Ware};
use crate::story::{Scene, Speaker};

/// 궤에 손이 닿는 거리와, 열쇠를 든 사람이 자물쇠를 여는 거리.
const REACH: f32 = 2.2;
const LOCK_REACH: f32 = 4.0;
/// 모리가 잃어버린 노래꽃 씨앗의 묶음.
pub const SEEDS: usize = 40;
/// 씨앗을 모두 찾아 준 값.
const THANKS: (u32, u32) = (60, 25);

impl World {
    /// `p`에서 열 수 있는 궤의 번호. 지키는 무리가 남아 있으면 열리지 않는다.
    pub fn chest(&self, p: Vec3) -> Option<usize> {
        self.level.switches.iter().position(|s| {
            matches!(s.kind, SwitchKind::Chest { after, .. } if after.is_none_or(|g| self.level.group_on(g, self.tick))) && s.on_until == 0 && s.pos.distance(p) < REACH
        })
    }

    pub(crate) fn open_chest(&mut self, i: usize) -> bool {
        let Some(p) = &self.players[i] else { return false };
        let Some(n) = self.chest(p.pos) else { return false };
        let s = &mut self.level.switches[n];
        s.on_until = u32::MAX;
        let (kind, at) = (s.kind, s.pos + Vec3::Y);
        let SwitchKind::Chest { loot, .. } = kind else { return false };
        match loot {
            Loot::Coins(n) => self.party.purse += n,
            Loot::Weapon(n) => {
                self.party.own(n);
                self.heroes[i].weapon = n;
            }
            Loot::Ware(ware) => self.party.keep(ware),
            Loot::Key => {}
        }
        self.notify(Event::Found(loot), at);
        true
    }

    /// 열쇠를 든 사람이 다가가면 자물쇠가 풀리고, 씨앗은 스치면 줍는다.
    pub(crate) fn step_locks(&mut self) {
        let near = |s: &Switch, far: f32| self.players.iter().flatten().any(|p| p.active() && p.pos.distance(s.pos) < far);
        let held = |key: usize| self.level.group_on(key, self.tick);
        let hits: Vec<usize> = self.level.switches.iter().enumerate().filter(|(_, s)| s.on_until == 0 && match s.kind {
            SwitchKind::Lock(key) => held(key) && near(s, LOCK_REACH),
            SwitchKind::Seed => near(s, 1.6),
            _ => false,
        }).map(|(n, _)| n).collect();
        for n in hits {
            let s = &mut self.level.switches[n];
            s.on_until = u32::MAX;
            let (at, event) = (s.pos, if s.kind == SwitchKind::Seed { Event::Pick } else { Event::Kick });
            self.notify(event, at);
        }
    }

    /// 들고 있는 열쇠의 수. 이미 쓴 것은 세지 않는다.
    pub fn keys(&self) -> usize {
        let on = |s: &&Switch| s.on_until > 0;
        let used = |key: usize| self.level.switches.iter().filter(on).any(|s| s.kind == SwitchKind::Lock(key));
        self.level.switches.iter().filter(on).filter(|s| matches!(s.kind, SwitchKind::Chest { loot: Loot::Key, .. }) && !used(s.group)).count()
    }

    /// 주운 씨앗과 모두의 수. 부탁을 듣기 전이거나 이미 돌려주었으면 없다.
    pub fn seeds(&self) -> Option<[usize; 2]> {
        let seeds = || self.level.switches.iter().filter(|s| s.kind == SwitchKind::Seed);
        (self.told.contains(&Scene::Quest(0)) && !self.told.contains(&Scene::Quest(2)) && self.place() == Place::Garden).then(|| [seeds().filter(|s| s.on_until > 0).count(), seeds().count()])
    }

    /// 앞뜰의 모리는 씨앗을 부탁하고, 다 찾아 주면 외투를 내준다.
    pub(crate) fn quest(&mut self, who: Speaker, pos: Vec3) -> Option<bool> {
        if self.place() != Place::Garden || who != Speaker::Keeper {
            return None;
        }
        let all = self.level.switches.iter().filter(|s| s.kind == SwitchKind::Seed).all(|s| s.on_until > 0);
        if self.told.contains(&Scene::Quest(2)) {
            return Some(self.again(Scene::Quest(3)));
        }
        if !all {
            return Some(self.again(Scene::Quest(usize::from(self.told.contains(&Scene::Quest(0))))));
        }
        self.party.keep(Ware::Cloak);
        self.party.purse += THANKS.1;
        self.notify(Event::Found(Loot::Ware(Ware::Cloak)), pos + Vec3::Y);
        self.gain(THANKS.0);
        self.told.retain(|s| *s != Scene::Quest(0));
        self.told.push(Scene::Quest(0));
        Some(self.again(Scene::Quest(2)))
    }
}

impl Party {
    /// 공짜로 얻은 물건을 챙긴다. 이미 있으면 그대로다.
    pub(crate) fn keep(&mut self, ware: Ware) {
        if !self.has(ware) {
            self.wares.push(ware);
        }
    }
}
