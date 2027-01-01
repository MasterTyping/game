//! 저장할 것과, 저장한 것을 되살리는 방법. 파일은 `game`이 다룬다.

use glam::Vec3;
use serde::{Deserialize, Serialize};

use crate::{World, castle, chat, rooms, summit};
use crate::castle::{Place, Swap};
use crate::level::{Level, Look, Switch, SwitchKind};
use crate::rpg::{Hero, Party, WEAPONS, Ware};
use crate::story::{Scene, Speaker};

/// 저장 형식이 바뀌면 올린다. 다른 판의 파일은 읽지 않는다. 층의 배치는 `Floor::stamp`가 가려낸다.
const VERSION: u32 = 3;

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Save {
    version: u32,
    pub tick: u32,
    pub progress: Progress,
}

/// 시간만 흘렀는지 가려내려고 시각과 나눠 둔다.
#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub struct Progress {
    party: Party,
    heroes: [Hero; 2],
    drain: bool,
    #[serde(default)]
    faints: u32,
    told: Vec<Scene>,
    /// 이어서 할 층.
    place: Place,
    /// 층을 깼으면 없다. 다음 곳에서 이어 한다.
    floor: Option<Floor>,
    /// 정원과 새 방 가운데 지금 있지 않은 쪽의 상태.
    #[serde(default)]
    away: Option<Floor>,
}

/// 목록은 모두 `Level::of(place)`에서의 순서나 자리로 가리킨다.
#[derive(Clone, Default, PartialEq, Serialize, Deserialize, Debug)]
pub(crate) struct Floor {
    /// 도장이 없던 때의 파일은 0이다.
    #[serde(default)]
    stamp: u64,
    coins: Vec<[f32; 3]>,
    key: bool,
    finds: Vec<usize>,
    visited: Vec<bool>,
    camp: Option<usize>,
    alive: Vec<bool>,
    /// 이미 보상을 준 적. 둥지의 적은 다시 나와도 또 주지 않는다.
    #[serde(default)]
    paid: Vec<bool>,
    /// 찾아낸 숨은 발판과 치운 벽.
    opened: Vec<usize>,
    /// 계속 켜져 있는 스위치.
    lit: Vec<bool>,
    /// 열린 채로 남는 문.
    gates: Vec<bool>,
    boss: bool,
    /// 보스 뒤의 등롱에서 상을 받았다.
    #[serde(default)]
    signed: bool,
}

impl World {
    pub fn save(&self) -> Save {
        // 새 방을 끝냈으면 정원에서, 심장을 깼으면 옥좌에서, 새로 짓는 층을 깼으면 우물 마당에서, 다른 층을 깼으면 안뜰에서 이어 한다.
        let (place, floor, away) = match self.finished {
            // 상점에서는 멈춰 있는 바깥 층을 저장한다.
            None => (self.main_level().floor.as_ref().map_or(Place::Hub, |f| f.place), Floor::of(self.main_level()), self.away.clone()),
            Some(_) if self.place() == Place::Rooms => (self.place().next(), self.away.clone(), None),
            // 이름이 올라가는 동안 꺼도 걸어 내려온 바닥의 문에서 이어 한다. 마당의 상태가 없으면 마지막 잎의 장면을 다시 본다.
            Some(_) if self.place() == Place::Summit => {
                let mut yard = Level::of(Place::Well);
                crate::well::arrive(&mut yard, Place::Summit, true);
                (Place::Well, Floor::of(&yard), None)
            }
            Some(_) => (self.place().next(), None, None),
        };
        let mut heroes = self.heroes.clone();
        // 체력은 쉴 새 없이 바뀐다. 이어서 할 때는 가득 찬 채로 시작한다.
        heroes.iter_mut().for_each(|h| h.hp = h.max_hp());
        // 막 마친 층을 맨 뒤에 적어, 되살릴 때 어느 문으로 돌아오는지 안다.
        let mut party = self.party.clone();
        if self.finished.is_some() && let Some(n) = party.cleared.iter().position(|&p| p == self.place()) {
            let last = party.cleared.remove(n);
            party.cleared.push(last);
        }
        // 지하실의 토막과 밥상의 밤은 끝까지 들어야 들은 것이다. 듣다 끄면 처음부터 다시 듣는다.
        let unheard = |s: Scene| matches!(s, Scene::Cellar(_) | Scene::Supper) && self.talk.as_ref().is_some_and(|t| t.scene == s);
        // 이름이 올라가는 동안 꺼도 끝까지 본 것과 같다.
        let over = self.finished.is_some() && self.place() == Place::Summit;
        let told = self.told.iter().copied().filter(|s| !unheard(*s) && !(over && summit::tale::fades(*s))).collect();
        let progress = Progress { party, heroes, drain: self.drain, faints: self.faints, told, place, floor, away };
        Save { version: VERSION, tick: self.tick, progress }
    }

    /// 저장한 층을 만들어 되살린다. 맞지 않는 파일이면 손대지 않고 `false`.
    /// 층의 상태만 맞지 않으면 그 층을 처음부터 시작한다.
    pub fn restore(&mut self, save: &Save) -> bool {
        let Progress { party, heroes, drain, faints, told, place, floor: saved, away } = &save.progress;
        let owned = |w: &usize| *w < WEAPONS.len() && party.weapons.contains(w);
        // 케이크와 등롱에서 얻은 만큼은 레벨보다 더 자랄 수 있다.
        let most = party.level as usize + 1 + party.wares.iter().filter(|w| **w == Ware::Cake).count() + party.signs.len();
        // 레벨이 지나치게 크면 다음 경험치를 셈하다 넘친다.
        let fits = save.version == VERSION
            && party.weapons.iter().all(owned)
            && party.wares.iter().all(|w| !matches!(w, Ware::Weapon(_)))
            && heroes.iter().all(|h| owned(&h.weapon) && h.stats.iter().all(|&s| s as usize <= most))
            && (1..=9999).contains(&party.level)
            && party.xp < party.goal()
            && party.purse < 1_000_000
            && save.tick < u32::MAX / 2
            && place.open(party);
        if !fits {
            return false;
        }
        self.party = party.clone();
        // 능력을 배우지 않던 때의 기록도 깬 층의 능력은 갖는다.
        party.cleared.iter().for_each(|&p| self.party.clear(p));
        // 새 방에서 저장했으면 돌아갈 정원이 있다. 빈 상태는 어느 배치와도 맞지 않아 처음부터 시작한다.
        self.away = away.clone().or_else(|| (*place == Place::Rooms).then(Floor::default));
        // 옥좌가 없던 때의 기록은 심장에서 엔딩을 봤다. 옥좌를 깨면 새 엔딩이 나오고, 다시 쓴 아리의 이야기도 처음부터 듣는다.
        let old = party.cleared.contains(&Place::Heart) && !party.cleared.contains(&Place::Throne);
        self.told = told.iter().copied().filter(|s| !(old && matches!(s, Scene::Ending | Scene::Chat(Speaker::Princess, _)))).collect();
        self.level = build(*place, saved.as_ref(), self.away.is_some(), &self.party, &self.told);
        // 층을 마치자마자 저장한 기록은 마당의 상태가 없다. 이기고 돌아온 자리에서 창과 덮개부터 본다.
        if *place == Place::Well && saved.is_none() {
            let from = self.party.cleared.iter().rev().find(|p| crate::well::LEAVES.contains(p));
            crate::well::arrive(&mut self.level, from.copied().unwrap_or(Place::Roof), true);
        }
        (self.tick, self.entered, self.finished) = (save.tick, save.tick, None);
        (self.away_time, self.outside) = (0, None);
        (self.drain, self.faints) = (*drain, *faints);
        self.heroes = heroes.clone();
        self.heroes.iter_mut().for_each(|h| h.hp = h.max_hp());
        let camera = crate::Camera::new(self.level.at(3.0), self.level.view(3.0));
        (self.cameras, self.prev_cameras) = ([camera; 2], [camera; 2]);
        true
    }
}

impl Floor {
    /// 1인용이어도 2인용의 자리로 적는다. 혼자 하던 기록을 둘이, 둘이 하던 기록을 혼자 이어 한다.
    pub(crate) fn of(level: &Level) -> Option<Self> {
        let duo = |f: &castle::Floor, c: Vec3| {
            f.swaps.iter().filter(|_| f.solo).find_map(|s| match s {
                Swap::Coin(here, there) if *here == c => Some(*there),
                _ => None,
            }).unwrap_or(c)
        };
        level.floor.as_ref().map(|f| Self {
            stamp: f.stamp,
            coins: f.coins.iter().map(|&c| duo(f, c).to_array()).collect(),
            key: f.key.is_some(),
            finds: f.finds.iter().map(|f| f.1).collect(),
            visited: f.visited.clone(),
            camp: f.camp,
            alive: level.enemies.iter().map(|e| e.alive).collect(),
            paid: level.enemies.iter().map(|e| e.paid).collect(),
            opened: level.opened(),
            lit: level.switches.iter().map(|s| s.on_until == u32::MAX).collect(),
            // 한 스위치의 문은 늦게 열리는 것도 함께 열린 것으로 적는다. 하나만 열린 채 이어 하면 길이 막혀 보인다.
            gates: level.gates.iter().map(|g| g.latch && level.gates.iter().any(|o| o.group == g.group && o.latch && o.t >= 1.0)).collect(),
            boss: f.boss.as_ref().is_some_and(|b| b.hp > 0.0),
            signed: f.signed,
        })
    }
}

/// 층을 만들고, 배치가 맞으면 `saved`의 상태로 되돌린다. `linked`면 새 방에 정원으로 돌아가는 문이 있다.
pub(crate) fn build(place: Place, saved: Option<&Floor>, linked: bool, party: &Party, told: &[Scene]) -> Level {
    let mut level = Level::of(place);
    let floor = level.floor.as_mut().expect("성의 층이다");
    let hidden = |i: &usize| level.blocks.get(*i).is_some_and(|b| matches!(b.look, Look::Ghost | Look::Secret | Look::Sealed(_) | Look::Cracked));
    let same = |s: &&Floor| {
        [0, floor.stamp].contains(&s.stamp)
            && s.visited.len() == floor.visited.len()
            && s.alive.len() == level.enemies.len()
            && s.lit.len() == level.switches.len()
            && s.gates.len() == level.gates.len()
            && s.camp.is_none_or(|c| c < floor.camps.len())
            && s.opened.iter().all(hidden)
    };
    if let Some(s) = saved.filter(same) {
        floor.coins.retain(|c| s.coins.contains(&c.to_array()));
        floor.key = floor.key.filter(|_| s.key);
        floor.finds.retain(|f| s.finds.contains(&f.1));
        floor.visited.clone_from(&s.visited);
        floor.camp = s.camp;
        floor.signed = s.signed;
        if let Some(boss) = floor.boss.as_mut().filter(|_| !s.boss) {
            boss.hp = 0.0;
            // 옮겨 다니는 무대에서는 앞 자리로 가는 길이 사라졌으므로 이긴 자리에서 이어 한다. 잠든 채면 땅이 곧바로 놓인다.
            let won = floor.stage.rest.checked_sub(1).and_then(|n| floor.stage.field(n)).map(|f| f.start());
            boss.awake = won.is_none();
            if let Some((last, at)) = floor.camps.last_mut().zip(won) {
                *last = at;
                floor.camp = Some(floor.camps.len() - 1);
            }
        }
        level.enemies.iter_mut().zip(&s.alive).for_each(|(e, &alive)| e.alive = alive);
        level.enemies.iter_mut().zip(&s.paid).for_each(|(e, &paid)| e.paid = paid);
        level.switches.iter_mut().zip(&s.lit).filter(|(_, lit)| **lit).for_each(|(s, _)| s.on_until = u32::MAX);
        level.gates.iter_mut().zip(&s.gates).filter(|(_, open)| **open).for_each(|(g, _)| g.t = 1.0);
        s.opened.iter().for_each(|&i| level.blocks[i].reveal());
    }
    floor_ready(&mut level, party, told);
    if linked && place == Place::Rooms {
        level.floor_mut().doors.push(rooms::way_back());
    }
    level
}

/// 이미 가진 무기는 놓여 있지 않고, 사귄 친구는 안뜰에 와 있다.
fn floor_ready(level: &mut Level, party: &Party, told: &[Scene]) {
    chat::gather(level, told);
    if level.floor_mut().place == Place::Keep {
        crate::keep::cellar::recall(level, told);
    }
    let floor = level.floor_mut();
    floor.finds.retain(|f| !party.weapons.contains(&f.1));
    // 이미 배운 능력의 구슬은 없다. 새 방의 구슬은 우물의 장치이기도 하다.
    if floor.place != Place::Rooms {
        let known = |s: &&mut Switch| matches!(s.kind, SwitchKind::Orb(skill) if party.skills.contains(&skill));
        level.switches.iter_mut().filter(known).for_each(|s| s.on_until = u32::MAX);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Input;
    use crate::castle::PLACES;
    use crate::level::Level;

    fn garden() -> World {
        let mut w = World::new(Level::of(Place::Garden));
        w.story = true;
        // 새 방에서 끊는 것은 rooms.rs의 시험이 본다.
        w.party.clear(Place::Rooms);
        w
    }

    /// 저장 파일을 거친 것처럼 글로 바꿨다가 되돌린다.
    fn reload(w: &World) -> World {
        let text = serde_json::to_string(&w.save()).unwrap();
        let mut again = garden();
        assert!(again.restore(&serde_json::from_str(&text).unwrap()));
        again
    }

    /// 옥좌가 없던 때 엔딩을 본 기록도 옥좌에 갈 수 있고, 옥좌를 깨기 전에는 엔딩을 보지 않은 것이 된다.
    #[test]
    fn old_endings_lead_to_the_throne() {
        let mut w = World::new(Level::of(Place::Hub));
        w.party.cleared = vec![Place::Garden, Place::Clock, Place::Crystal, Place::Heart];
        w.told = vec![Scene::Won(Place::Heart), Scene::Ending, Scene::Chat(Speaker::Princess, 0)];
        let mut again = reload(&w);
        assert!(again.told == [Scene::Won(Place::Heart)] && Place::Throne.open(&again.party));
        // 새 엔딩은 지우지 않는다.
        again.party.cleared.push(Place::Throne);
        again.told.push(Scene::Ending);
        assert!(reload(&again).told.contains(&Scene::Ending));
    }

    #[test]
    fn any_moment_can_be_saved_and_finished_later() {
        for players in [1, 2] {
            let mut w = garden();
            (0..players).for_each(|i| w.join(i));
            let mut steps = 0;
            while w.finished.is_none() {
                w.step([w.bot(0), w.bot(1)]);
                steps += 1;
                assert!(steps < 60 * 1200, "{players}인 완주 실패");
                // 대화도 전투도 도중에 끊어 본다.
                // 보스전은 처음부터 다시 하므로 그보다 드물게 끊는다. 모든 순간은 아래 시험이 본다.
                if steps % 9000 == 0 {
                    let before = w.save();
                    w = reload(&w);
                    assert_eq!((w.save().progress, w.tick), (before.progress, before.tick));
                    (0..players).for_each(|i| w.join(i));
                }
            }
            // 층을 깨면 안뜰에서 이어 한다.
            let next = reload(&w);
            assert_eq!((next.place(), next.party.purse), (Place::Hub, w.party.purse));
            assert_eq!((next.party.level, next.told.len()), (w.party.level, w.told.len()));
        }
    }

    /// 어느 순간에 끊어도 이어서 끝낼 수 있어야 한다. 층이 길어져도 처음부터 끝까지 고르게 끊는다.
    fn never_stuck(players: usize) {
        const MOMENTS: u32 = 24;
        let start = || {
            let mut w = garden();
            (0..players).for_each(|i| w.join(i));
            w
        };
        // 대화하는 동안에는 `time`이 멈추므로 걸린 틱은 따로 센다.
        let (mut whole, mut steps) = (start(), 0);
        while whole.finished.is_none() {
            assert!(whole.time() < 60 * 1200, "{players}인 완주 실패");
            whole.step([whole.bot(0), whole.bot(1)]);
            steps += 1;
        }
        let gap = whole.time() / MOMENTS;
        println!("{players}인 걸린 틱 {steps}, 대화를 뺀 틱 {}", whole.time());
        let (mut w, mut saves) = (start(), vec![]);
        for step in 0.. {
            if w.finished.is_some() {
                break;
            }
            if step % gap == 0 {
                saves.push((step, reload(&w)));
            }
            w.step([w.bot(0), w.bot(1)]);
        }
        // 끊은 자리마다 따로 이어 간다.
        let finish = |(step, mut again): (u32, World)| {
            (0..players).for_each(|i| again.join(i));
            for _ in 0..steps + 60 * 60 {
                if again.finished.is_some() {
                    return None;
                }
                again.step([again.bot(0), again.bot(1)]);
            }
            let at = again.players.iter().flatten().map(|p| p.pos).collect::<Vec<_>>();
            Some(format!("{step}틱 {:?} {at:?}", again.level.floor.as_ref().unwrap().camp))
        };
        let next = std::sync::Mutex::new(saves);
        let work = || std::iter::from_fn(|| { let save = next.lock().unwrap().pop(); save }).filter_map(finish).collect::<Vec<_>>();
        let stuck: Vec<String> = std::thread::scope(|s| [(); 4].map(|_| s.spawn(work)).into_iter().flat_map(|t| t.join().unwrap()).collect());
        assert!(stuck.is_empty(), "{players}인 {stuck:#?}");
    }

    #[test]
    fn no_save_leaves_you_stuck_alone() {
        never_stuck(1);
    }

    #[test]
    fn no_save_leaves_you_stuck_together() {
        never_stuck(2);
    }

    #[test]
    fn broken_saves_change_nothing() {
        let good = serde_json::to_value(garden().save()).unwrap();
        for (path, value) in [
            ("/version", 99.into()),
            ("/progress/party/level", 0.into()),
            ("/progress/party/xp", 4_000_000_000u32.into()),
            ("/progress/party/weapons", vec![77].into()),
            ("/progress/heroes/0/weapon", 3.into()),
            ("/progress/party/purse", 4_000_000_000u32.into()),
            ("/progress/place", "Heart".into()),
        ] {
            let mut bad = good.clone();
            *bad.pointer_mut(path).unwrap() = value;
            let mut w = garden();
            assert!(!w.restore(&serde_json::from_value(bad).unwrap()), "{path}");
            assert_eq!(w.save().progress, garden().save().progress);
        }
    }

    /// 배치가 바뀐 층만 처음부터 하고, 자란 것과 들은 이야기는 남는다.
    #[test]
    fn changed_floors_start_fresh_and_keep_the_party() {
        let mut w = garden();
        w.join(0);
        w.party.gain(100);
        w.party.purse = 33;
        w.party.skills.push(crate::rpg::Skill::Dash);
        w.heroes[0].points = 2;
        w.told.push(Scene::Key);
        w.level.enemies[0].alive = false;
        w.level.floor_mut().camp = Some(1);
        let good = serde_json::to_value(w.save()).unwrap();
        let load = |value: &serde_json::Value| {
            let mut again = garden();
            assert!(again.restore(&serde_json::from_value(value.clone()).unwrap()));
            again.save().progress
        };
        for (path, value) in [
            ("/stamp", 1.into()),
            ("/camp", 500.into()),
            ("/lit", vec![true].into()),
            ("/opened", vec![0].into()),
            ("/opened", vec![9999].into()),
        ] {
            let mut moved = good.clone();
            *moved.pointer_mut(&format!("/progress/floor{path}")).unwrap() = value;
            assert_eq!(load(&moved), Progress { floor: garden().save().progress.floor, ..w.save().progress }, "{path}");
        }
        // 도장과 능력이 없던 때의 파일은 층의 상태까지 그대로 읽는다.
        let mut old = good.clone();
        old["progress"]["floor"].as_object_mut().unwrap().remove("stamp");
        old["progress"]["party"].as_object_mut().unwrap().remove("skills");
        // 깬 층의 능력은 돌려받는다.
        w.party.skills = Place::Rooms.skills().into();
        assert_eq!(load(&old), w.save().progress);
    }

    /// 둥근 극장이 없던 때에 새 방에서 남긴 기록도 열린다. 방만 처음부터 하고 자란 것은 남는다.
    #[test]
    fn rooms_saved_before_the_bowl_start_over() {
        let mut w = World::new(Level::of(Place::Rooms));
        w.join(0);
        w.party.skills.push(crate::rpg::Skill::Wind);
        w.party.purse = 12;
        w.level.floor_mut().camp = Some(4);
        let good = serde_json::to_value(w.save()).unwrap();
        let theirs = w.level.floor_mut().currents.iter().map(|c| usize::from(c.turn.is_some()) + usize::from(c.arrive.is_some())).sum::<usize>();
        for stamp in [0u64, 0x1234_5678_9abc] {
            let mut old = good.clone();
            old["progress"]["floor"]["stamp"] = stamp.into();
            let lit = old["progress"]["floor"]["lit"].as_array_mut().unwrap();
            lit.truncate(lit.len() - theirs);
            let mut again = garden();
            assert!(again.restore(&serde_json::from_value(old).unwrap()));
            assert!(again.place() == Place::Rooms && again.level.floor_mut().camp.is_none() && again.party.purse == 12 && again.party.skills == w.party.skills);
        }
        // 지금의 기록은 이정표에서 이어진다.
        let mut again = garden();
        assert!(again.restore(&serde_json::from_value(good).unwrap()) && again.level.floor_mut().camp == Some(4));
    }

    #[test]
    fn lit_post_is_where_you_come_back() {
        let mut w = garden();
        w.story = false;
        w.join(0);
        let camp = w.level.floor.as_ref().unwrap().camps[2];
        w.players[0].as_mut().unwrap().pos = camp + glam::Vec3::new(1.0, 0.5, 0.5);
        w.step([Input::default(); 2]);
        assert_eq!(w.level.floor.as_ref().unwrap().camp, Some(2));
        let mut again = reload(&w);
        again.join(0);
        again.join(1);
        for p in again.players.iter().flatten() {
            assert!(p.pos.distance(camp) < 6.0, "{}", p.pos);
        }
    }

    /// 혼자 하던 기록을 둘이, 둘이 하던 기록을 혼자 이어 해도 남은 동전과 지갑이 같다.
    #[test]
    fn a_save_fits_any_crew() {
        for place in PLACES.into_iter().chain([Place::Rooms]) {
            for (before, after) in [(1, 1), (1, 2), (2, 1), (2, 2)] {
                let half = |level: &mut Level| {
                    let mut n = 0;
                    level.floor_mut().coins.retain(|_| (n += 1, n % 2 == 0).1);
                };
                let mut w = World::new(Level::of(place));
                [Place::Garden, Place::Clock, Place::Crystal, Place::Heart].into_iter().for_each(|p| w.party.clear(p));
                (0..before).for_each(|i| w.join(i));
                half(&mut w.level);
                w.party.purse = 7;
                let mut again = reload(&w);
                (0..after).for_each(|i| again.join(i));
                let mut whole = Level::of(place);
                half(&mut whole);
                whole.recrew(after == 1);
                assert_eq!(again.level.floor_mut().coins, whole.floor_mut().coins, "{place:?} {before} {after}");
                assert!(again.place() == place && again.party.purse == 7 && again.level.floor_mut().solo == (after == 1));
            }
        }
    }
}
