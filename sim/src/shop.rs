//! 숨은 상점과, 문으로 장면을 바꾸는 연출. 상점은 바깥 층과 따로 있는 방이고, 그동안 바깥은 멈춘 채 남아 있다.

use glam::Vec3;

use crate::camera::View;
use crate::castle::{Door, Floor, Good, HEDGE, Place};
use crate::level::Level;
use crate::rpg::Ware;
use crate::{Camera, DT, Input, Player, RADIUS, State, World, camera, chat};

/// 방 문을 지날 때 어두워졌다가 밝아지는 틱.
pub(crate) const FADE_TICKS: u32 = 15;
/// 문짝이 다 닫히고, 장면이 바뀌고, 다시 열리기 시작하고, 끝나는 틱.
pub const SHUT: u32 = 22;
const SWAP: u32 = 28;
const OPENING: u32 = 34;
const DONE: u32 = 56;
/// 문으로 걸어 들어가는 빠르기와, 함께 걷는 거리.
const STROLL: f32 = 4.5;
const NEAR: f32 = 7.0;
/// 바깥으로 돌아온 뒤 다치지 않는 틱.
const SAFE: u32 = 90;
const EXIT: Vec3 = Vec3::new(2.6, 0.0, -5.4);

/// 상점 안. 화면 하나에 다 들어온다.
pub(crate) fn level(wares: &[(Ware, u32)]) -> Level {
    let mut l = Level::rooms(Place::Shop, &[[0.0, 20.0]], 18.0);
    let v = Vec3::new;
    l.chamber([0.0, 20.0], [-7.0, 4.5], [11.0, 11.0, 11.0, HEDGE]);
    let view = View::Fixed { eye: v(10.0, 6.4, 12.6), target: v(10.0, 2.9, -4.0) };
    l.zone(v(-1.0, -5.0, -8.0), v(21.0, 60.0, 8.0), view);
    l.floor_mut().shared.push((0, view));
    let spots = [16.2, 13.4, 10.6, 7.8].map(|x| v(x, 0.5, -3.5));
    let goods = wares.iter().zip(spots).map(|(&(ware, price), pos)| Good { ware, pos, price }).collect();
    let floor = l.floor_mut();
    *floor = Floor { goods, doors: vec![Door { to: Place::Shop, pos: EXIT, hidden: None }], folks: chat::keeper(v(6.0, 0.0, -1.6)), ..floor.clone() };
    l
}

/// 문을 지나 가는 곳.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Way {
    /// 같은 층의 방 문과 나갈 쪽.
    Passage(usize, usize),
    Floor(Place),
    Shop,
    Back,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Fade {
    ticks: u32,
    pub(crate) way: Way,
    /// 두드린 문의 자리.
    door: Vec3,
}

/// 멈춘 채 기다리는 바깥.
pub(crate) struct Outside {
    pub(crate) level: Level,
    /// 각자 돌아갈 자리와 바라보던 쪽.
    spots: [Option<(Vec3, Vec3)>; 2],
    tick: u32,
    entered: u32,
    ways: Vec<bool>,
}

/// 화면을 덮는 문짝.
#[derive(Clone, Copy, Debug)]
pub struct Curtain {
    /// 1이면 화면을 다 덮었다.
    pub shut: f32,
    pub ticks: u32,
    /// 가는 곳의 이름과 보이는 정도.
    pub name: &'static str,
    pub shown: f32,
}

impl World {
    pub(crate) fn go(&mut self, way: Way, door: Vec3) {
        if self.fade.is_none() {
            self.fade = Some(Fade { ticks: 0, way, door });
        }
    }

    /// 문을 지나는 중이면 `true`. 화면이 다 가려졌을 때 옮긴다.
    pub(crate) fn step_fade(&mut self, inputs: [Input; 2]) -> bool {
        let Some(fade) = &mut self.fade else { return false };
        fade.ticks += 1;
        let Fade { ticks, way, door } = *fade;
        self.hold(inputs);
        let (swap, end) = if let Way::Passage(..) = way { (FADE_TICKS.div_ceil(2), FADE_TICKS) } else { (SWAP, DONE) };
        if ticks < SHUT && swap == SWAP {
            self.stroll(door);
        }
        if ticks == swap {
            match way {
                Way::Passage(door, side) => self.pass(door, side),
                Way::Floor(place) if place == Place::Rooms || self.place() == Place::Rooms && place == Place::Garden => self.cross(place),
                Way::Floor(place) => self.enter(place),
                Way::Shop => self.go_in(),
                Way::Back => self.go_out(),
            }
            // 새 층을 열면 하던 전환이 지워진다.
            self.fade = Some(Fade { ticks, way, door });
        } else if ticks >= end {
            self.fade = None;
        }
        true
    }

    /// 문 가까이 있는 사람은 문으로 걸어 들어간다.
    fn stroll(&mut self, door: Vec3) {
        for p in self.players.iter_mut().flatten().filter(|p| p.active() && p.ground.is_some()) {
            let way = (door - p.pos).with_y(0.0);
            p.prev_pos = p.pos;
            if way.length() < 0.2 || way.length() > NEAR || (door.y - p.pos.y).abs() > 1.5 {
                p.vel = Vec3::ZERO;
                continue;
            }
            p.facing = way.normalize();
            p.vel = p.facing * STROLL;
            p.pos += (p.vel * DT).clamp_length_max(way.length());
        }
    }

    /// 문으로 걸어 들어가는 중인지. 규칙은 멈췄지만 몸은 움직인다.
    pub fn strolling(&self) -> bool {
        self.fade.is_some_and(|f| f.ticks < SHUT && !matches!(f.way, Way::Passage(..)))
    }

    /// 방 문을 지나느라 어두워진 정도. 1이면 아무것도 보이지 않는다.
    pub fn dark(&self) -> f32 {
        let middle = FADE_TICKS.div_ceil(2) as f32;
        let passing = self.fade.filter(|f| matches!(f.way, Way::Passage(..)));
        passing.map_or(0.0, |f| 1.0 - (f.ticks as f32 - middle).abs() / middle)
    }

    /// 다른 장면으로 가는 중이면 화면을 덮은 문짝.
    pub fn curtain(&self) -> Option<Curtain> {
        let Fade { ticks, way, .. } = self.fade?;
        let name = match way {
            Way::Passage(..) => return None,
            Way::Floor(place) => place.name(),
            Way::Shop => Place::Shop.name(),
            Way::Back => self.outside.as_ref().map_or(self.place(), |o| o.level.floor.as_ref().expect("성의 층이다").place).name(),
        };
        let shut = if ticks < SHUT {
            // 닫힐 때는 점점 빨라져 쿵 부딪친다.
            (ticks as f32 / SHUT as f32).powi(3)
        } else {
            camera::smooth(1.0 - ticks.saturating_sub(OPENING) as f32 / (DONE - OPENING) as f32)
        };
        let shown = if (SHUT..DONE).contains(&ticks) { ((ticks - SHUT) as f32 / 5.0).min(1.0) * shut } else { 0.0 };
        Some(Curtain { shut, ticks, name, shown })
    }

    fn go_in(&mut self) {
        let wares = self.level.floor.as_ref().map_or(vec![], |f| f.wares.clone());
        self.level.crates.iter_mut().for_each(|c| c.held = false);
        let spots = self.players.each_ref().map(|p| p.as_ref().map(|p| (if p.active() { p.pos } else { p.safe }, p.facing)));
        let level = std::mem::replace(&mut self.level, level(&wares));
        self.outside = Some(Outside { level, spots, tick: self.tick, entered: self.entered, ways: std::mem::take(&mut self.ways) });
        self.clean();
        for (p, side) in self.players.iter_mut().zip([-0.9, 0.9]) {
            if let Some(p) = p {
                p.seat(EXIT + Vec3::new(side, RADIUS, 1.6), Vec3::Z);
            }
        }
        self.reset_cameras();
    }

    fn go_out(&mut self) {
        let Some(outside) = self.outside.take() else { return };
        (self.level, self.tick, self.entered, self.ways) = (outside.level, outside.tick, outside.entered, outside.ways);
        self.clean();
        let mut new = vec![];
        for (i, spot) in outside.spots.into_iter().enumerate() {
            match (&mut self.players[i], spot) {
                (Some(p), Some((at, facing))) => {
                    p.seat(at, facing);
                    p.invulnerable = SAFE;
                }
                // 상점에서 들어온 사람은 바깥에 자리가 없다.
                (Some(_), None) => new.push(i),
                _ => {}
            }
        }
        new.iter().for_each(|&i| self.players[i] = None);
        new.into_iter().for_each(|i| self.join(i));
        self.reset_cameras();
    }

    /// 떠나온 곳의 방울과 알림을 지운다.
    fn clean(&mut self) {
        self.shots.clear();
        self.notices.clear();
        self.show = None;
    }

    fn reset_cameras(&mut self) {
        for i in 0..2 {
            let Some(p) = &self.players[i] else { continue };
            self.cameras[i] = Camera::new(p.pos, self.level.view(self.level.progress(p.pos)));
            self.prev_cameras[i] = self.cameras[i];
        }
        self.cut_cameras();
    }

    /// 확인용. 모두 `at`에 발을 딛고 북쪽을 보고 선다.
    pub fn stand(&mut self, at: Vec3) {
        for (p, side) in self.players.iter_mut().zip([-0.8, 0.8]) {
            if let Some(p) = p {
                p.seat(at + Vec3::new(side, RADIUS, 0.0), Vec3::NEG_Z);
            }
        }
        self.reset_cameras();
    }

    /// 상점에 있으면 멈춰 있는 바깥 층, 아니면 지금 층.
    pub(crate) fn main_level(&self) -> &Level {
        self.outside.as_ref().map_or(&self.level, |o| &o.level)
    }
}

impl Player {
    /// 하던 일을 모두 멈추고 `at`에 세운다. 버블에 싸인 사람은 그대로 싸인 채 옮긴다.
    pub(crate) fn seat(&mut self, at: Vec3, facing: Vec3) {
        if self.active() {
            self.enter_bubble();
            self.state = State::Active;
        }
        (self.pos, self.prev_pos, self.safe, self.stood, self.facing) = (at, at, at, at.y - RADIUS, facing);
        (self.launch_window, self.launched, self.stun, self.flip) = (0, 0, 0, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::castle::{BOUNTY, PLACES};
    use crate::level::Look;
    use crate::rpg::FAN;
    use crate::story::Scene;

    const IDLE: Input = Input { stick: glam::Vec2::ZERO, jump: false, roll: false, attack: false, special: false, dash: false, swap: false, menu: false };
    const PRESS: Input = Input { special: true, ..IDLE };

    fn run(w: &mut World, ticks: u32, inputs: [Input; 2]) {
        (0..ticks).for_each(|_| w.step(inputs));
    }

    fn shop_door(w: &World) -> Option<Door> {
        w.level.floor.as_ref().unwrap().doors.iter().find(|d| d.to == Place::Shop).cloned()
    }

    /// 드러난 상점 문 앞에 모두 선다.
    fn at_door(place: Place, players: usize) -> World {
        let mut w = World::new(Level::of(place));
        w.drain = false;
        (0..players).for_each(|i| w.join(i));
        let door = shop_door(&w).unwrap();
        door.hidden.into_iter().for_each(|b| w.level.blocks[b].reveal());
        for (i, p) in w.players.iter_mut().flatten().enumerate() {
            p.seat(door.pos + Vec3::new(i as f32 - 0.5, RADIUS, 1.2), Vec3::NEG_Z);
        }
        w.level.enemies.clear();
        run(&mut w, 5, [IDLE; 2]);
        w
    }

    #[test]
    fn shop_keeps_the_outside_exactly_as_it_was() {
        for place in PLACES {
            let probe = World::new(Level::of(place));
            if shop_door(&probe).is_none() {
                continue;
            }
            for players in [1, 2] {
                let mut w = at_door(place, players);
                let (tick, saved) = (w.tick, serde_json::to_value(w.save().progress).unwrap());
                w.step([PRESS, IDLE]);
                run(&mut w, DONE + 2, [IDLE; 2]);
                assert_eq!(w.place(), Place::Shop, "{place:?}");
                assert_eq!(serde_json::to_value(w.save().progress).unwrap(), saved);
                run(&mut w, 300, [IDLE; 2]);
                assert!(!w.paused() && w.finished.is_none());
                w.step([PRESS, IDLE]);
                run(&mut w, DONE + 1, [IDLE; 2]);
                assert!(w.place() == place && w.tick <= tick + 5 && w.outside.is_none(), "{place:?}");
                assert_eq!(serde_json::to_value(w.save().progress).unwrap(), saved);
                let door = shop_door(&w).unwrap().pos;
                assert!(w.players.iter().flatten().all(|p| p.pos.distance(door) < 2.5));
            }
        }
    }

    /// 화면이 다 가려진 다음에야 장면이 바뀐다.
    #[test]
    fn scene_changes_only_behind_shut_doors() {
        let mut w = at_door(Place::Hub, 2);
        w.step([PRESS, IDLE]);
        let (mut before, mut last) = (w.place(), 0.0);
        while let Some(c) = w.curtain() {
            if w.place() != before {
                assert!(last == 1.0 && c.shut == 1.0 && c.shown > 0.9);
                before = w.place();
            }
            last = c.shut;
            w.step([IDLE; 2]);
        }
        assert_eq!(before, Place::Shop);
    }

    /// 벽을 쏘기 전에는 문이 없다.
    #[test]
    fn hidden_doors_appear_when_shot() {
        for place in PLACES {
            let mut w = World::new(Level::of(place));
            // 앞의 층을 깨야 열리는 층의 기록도 불러올 수 있다.
            PLACES.into_iter().filter(|&p| p != place).for_each(|p| w.party.clear(p));
            w.join(0);
            let Some(Door { pos, hidden: Some(block), .. }) = shop_door(&w) else { continue };
            w.level.enemies.iter_mut().for_each(|e| e.alive = false);
            w.players[0].as_mut().unwrap().seat(pos + Vec3::new(0.0, RADIUS, 1.5), Vec3::NEG_Z);
            run(&mut w, 5, [IDLE; 2]);
            assert!(w.level.door(pos + Vec3::Y).is_none() && w.level.blocks[block].look == Look::Secret, "{place:?}");
            w.players[0].as_mut().unwrap().facing = Vec3::NEG_Z;
            w.step([Input { attack: true, ..IDLE }, IDLE]);
            run(&mut w, 60, [IDLE; 2]);
            assert!(w.level.door(pos + Vec3::Y).is_some(), "{place:?}");
            // 저장했다 불러와도 드러난 채다.
            let mut again = World::new(Level::of(place));
            assert!(again.restore(&w.save()) && again.level.door(pos + Vec3::Y).is_some());
        }
    }

    /// 정원의 상점에 들어간 한 사람. 첫 이야기는 이미 들었다.
    fn inside(story: bool) -> World {
        let mut w = at_door(Place::Garden, 1);
        w.story = story;
        w.told = vec![Scene::Start];
        w.step([PRESS, IDLE]);
        run(&mut w, DONE + 2, [IDLE; 2]);
        w
    }

    #[test]
    fn shop_takes_exactly_the_price() {
        let mut w = inside(false);
        let at = |w: &World, ware: Ware| w.level.floor.as_ref().unwrap().goods.iter().find(|g| g.ware == ware).unwrap().pos;
        let mut buy = |ware: Ware, purse: u32| {
            w.party.purse = purse;
            let spot = at(&w, ware).with_y(RADIUS) + Vec3::Z * 1.3;
            w.players[0].as_mut().unwrap().seat(spot, Vec3::NEG_Z);
            run(&mut w, 5, [IDLE; 2]);
            w.step([PRESS, IDLE]);
            (w.party.has(ware), w.party.purse, w.heroes[0].weapon)
        };
        assert_eq!(buy(Ware::Boots, 9), (false, 9, 0));
        assert_eq!(buy(Ware::Boots, 12), (true, 2, 0));
        assert_eq!(buy(Ware::Boots, 12), (true, 12, 0));
        assert_eq!(buy(Ware::Weapon(FAN), 6), (true, 0, FAN));
    }

    /// 동전을 다 모으고 적을 다 쓰러뜨리면 그 층의 물건을 모두 살 수 있다.
    #[test]
    fn every_shop_is_affordable() {
        for place in PLACES.into_iter().filter(|p| *p != Place::Hub) {
            let l = Level::of(place);
            let f = l.floor.as_ref().unwrap();
            let all = f.coins.len() as u32 + BOUNTY * l.enemies.len() as u32;
            assert!(all >= f.wares.iter().map(|w| w.1).sum(), "{place:?} {all}");
        }
    }

    #[test]
    fn keeper_says_hello_the_first_time() {
        let w = inside(true);
        assert_eq!(w.talk.as_ref().map(|t| t.scene), Some(Scene::Shop));
    }

    #[test]
    fn someone_who_joins_or_faints_in_the_shop_comes_out_too() {
        let mut w = at_door(Place::Garden, 1);
        w.step([PRESS, IDLE]);
        run(&mut w, DONE + 2, [IDLE; 2]);
        w.join(1);
        run(&mut w, 5, [IDLE; 2]);
        w.players[0].as_mut().unwrap().seat(EXIT + Vec3::new(0.0, RADIUS, 1.2), Vec3::Z);
        run(&mut w, 5, [IDLE; 2]);
        w.step([PRESS, IDLE]);
        run(&mut w, DONE + 5, [IDLE; 2]);
        assert_eq!(w.place(), Place::Garden);
        assert!(w.players.iter().flatten().filter(|p| p.active()).count() == 2);
    }
}
