//! 저장할 것과, 저장한 것을 되살리는 방법. 파일은 `game`이 다룬다.

use serde::{Deserialize, Serialize};

use crate::World;
use crate::garden::{CAMPS, Ware};
use crate::level::Look;
use crate::rpg::{Hero, Party, WEAPONS};
use crate::story::Scene;

/// 저장 형식이나 정원의 배치가 바뀌면 올린다. 다른 판의 파일은 읽지 않는다.
const VERSION: u32 = 1;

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
    told: Vec<Scene>,
    /// 완주했으면 없다. 자란 채로 정원을 처음부터 다시 한다.
    garden: Option<Garden>,
}

/// 목록은 모두 `Level::garden()`에서의 순서나 자리로 가리킨다.
#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
struct Garden {
    coins: Vec<[f32; 3]>,
    purse: u32,
    key: bool,
    sold: Vec<bool>,
    finds: Vec<usize>,
    visited: Vec<bool>,
    camp: Option<usize>,
    alive: Vec<bool>,
    /// 찾아낸 숨은 발판과 무너진 벽.
    opened: Vec<usize>,
}

impl World {
    pub fn save(&self) -> Save {
        let garden = self.level.garden.as_ref().filter(|_| self.finished.is_none()).map(|g| Garden {
            coins: g.coins.iter().map(|c| c.to_array()).collect(),
            purse: g.purse,
            key: g.key.is_some(),
            sold: g.goods.iter().map(|g| g.sold).collect(),
            finds: g.finds.iter().map(|f| f.1).collect(),
            visited: g.visited.to_vec(),
            camp: g.camp,
            alive: self.level.enemies.iter().map(|e| e.alive).collect(),
            opened: self.level.opened(),
        });
        let mut heroes = self.heroes.clone();
        // 체력은 쉴 새 없이 바뀐다. 이어서 할 때는 가득 찬 채로 시작한다.
        heroes.iter_mut().for_each(|h| h.hp = h.max_hp());
        let progress = Progress { party: self.party.clone(), heroes, drain: self.drain, told: self.told.clone(), garden };
        Save { version: VERSION, tick: if self.finished.is_some() { 0 } else { self.tick }, progress }
    }

    /// 갓 만든 정원에 저장한 것을 되살린다. 맞지 않는 파일이면 손대지 않고 `false`.
    pub fn restore(&mut self, save: &Save) -> bool {
        let Progress { party, heroes, drain, told, garden: saved } = &save.progress;
        let owned = |w: &usize| *w < WEAPONS.len() && party.weapons.contains(w);
        // 레벨이 지나치게 크면 다음 경험치를 셈하다 넘친다.
        let fits = save.version == VERSION
            && party.weapons.iter().all(owned)
            && heroes.iter().all(|h| owned(&h.weapon) && h.stats.iter().all(|&s| s <= party.level))
            && (1..=9999).contains(&party.level)
            && party.xp < party.goal();
        let level = &mut self.level;
        let Some(garden) = level.garden.as_mut().filter(|_| fits) else { return false };
        if let Some(s) = saved {
            let hidden = |i: &usize| level.blocks.get(*i).is_some_and(|b| matches!(b.look, Look::Ghost | Look::Cracked));
            if s.sold.len() != garden.goods.len()
                || s.visited.len() != garden.visited.len()
                || s.alive.len() != level.enemies.len()
                || s.camp.is_some_and(|c| c >= CAMPS.len())
                || !s.opened.iter().all(hidden)
            {
                return false;
            }
            garden.coins.retain(|c| s.coins.contains(&c.to_array()));
            garden.purse = s.purse;
            garden.key = garden.key.filter(|_| s.key);
            garden.goods.iter_mut().zip(&s.sold).for_each(|(g, &sold)| g.sold = sold);
            garden.finds.retain(|f| s.finds.contains(&f.1));
            garden.visited.copy_from_slice(&s.visited);
            garden.camp = s.camp;
            level.enemies.iter_mut().zip(&s.alive).for_each(|(e, &alive)| e.alive = alive);
            s.opened.iter().for_each(|&i| level.blocks[i].reveal());
        } else {
            // 이미 가진 무기를 다시 사거나 줍지 않게 한다.
            garden.finds.retain(|f| !party.weapons.contains(&f.1));
            for good in &mut garden.goods {
                good.sold = matches!(good.ware, Ware::Weapon(w) if party.weapons.contains(&w));
            }
        }
        (self.tick, self.drain) = (save.tick, *drain);
        self.party = party.clone();
        self.heroes = heroes.clone();
        self.heroes.iter_mut().for_each(|h| h.hp = h.max_hp());
        self.told = told.clone();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Input;
    use crate::level::Level;

    fn garden() -> World {
        let mut w = World::new(Level::garden());
        w.story = true;
        w
    }

    /// 저장 파일을 거친 것처럼 글로 바꿨다가 되돌린다.
    fn reload(w: &World) -> World {
        let text = serde_json::to_string(&w.save()).unwrap();
        let mut again = garden();
        assert!(again.restore(&serde_json::from_str(&text).unwrap()));
        again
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
                assert!(steps < 60 * 400, "{players}인 완주 실패");
                // 대화도 전투도 도중에 끊어 본다.
                if steps % 600 == 0 {
                    let before = w.save();
                    w = reload(&w);
                    assert_eq!((w.save().progress, w.tick), (before.progress, before.tick));
                    (0..players).for_each(|i| w.join(i));
                }
            }
            // 완주하면 자란 것만 남고 정원은 처음으로 돌아간다.
            let next = reload(&w);
            let g = next.level.garden.as_ref().unwrap();
            assert_eq!((next.tick, g.purse, g.key.is_some(), g.camp), (0, 0, true, None));
            assert_eq!((next.party.level, next.told.len()), (w.party.level, w.told.len()));
        }
    }

    /// 어느 순간에 끊어도 이어서 끝낼 수 있어야 한다.
    #[test]
    fn no_save_leaves_you_stuck() {
        let mut stuck = vec![];
        for players in [1, 2] {
            let mut w = garden();
            (0..players).for_each(|i| w.join(i));
            for step in 0.. {
                if w.finished.is_some() {
                    break;
                }
                if step % 30 == 0 {
                    let mut again = reload(&w);
                    (0..players).for_each(|i| again.join(i));
                    let mut left = 60 * 120;
                    while again.finished.is_none() && left > 0 {
                        again.step([again.bot(0), again.bot(1)]);
                        left -= 1;
                    }
                    if left == 0 {
                        let at = again.players.iter().flatten().map(|p| p.pos).collect::<Vec<_>>();
                        stuck.push(format!("{players}인 {step}틱 {:?} {at:?}", again.level.garden.as_ref().unwrap().camp));
                    }
                }
                w.step([w.bot(0), w.bot(1)]);
            }
        }
        assert!(stuck.is_empty(), "{stuck:#?}");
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
            ("/progress/garden/camp", 50.into()),
            ("/progress/garden/sold", vec![true].into()),
            ("/progress/garden/opened", vec![0].into()),
            ("/progress/garden/opened", vec![9999].into()),
        ] {
            let mut bad = good.clone();
            *bad.pointer_mut(path).unwrap() = value;
            let mut w = garden();
            assert!(!w.restore(&serde_json::from_value(bad).unwrap()), "{path}");
            assert_eq!(w.save().progress, garden().save().progress);
        }
    }

    #[test]
    fn lit_post_is_where_you_come_back() {
        let mut w = garden();
        w.story = false;
        w.join(0);
        w.players[0].as_mut().unwrap().pos = CAMPS[2] + glam::Vec3::new(1.0, 0.5, 0.5);
        w.step([Input::default(); 2]);
        assert_eq!(w.level.garden.as_ref().unwrap().camp, Some(2));
        let mut again = reload(&w);
        again.join(0);
        again.join(1);
        for p in again.players.iter().flatten() {
            assert!(p.pos.distance(CAMPS[2]) < 6.0, "{}", p.pos);
        }
    }
}
