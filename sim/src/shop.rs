//! 숨은 상점과, 문으로 장면을 바꾸는 연출. 상점은 바깥 층과 따로 있는 방이고, 그동안 바깥은 멈춘 채 남아 있다.

use glam::Vec3;

use crate::camera::View;
use crate::castle::{Door, Floor, Good, HEDGE, Place};
use crate::cinema::{GRACE, pressed};
use crate::level::Level;
use crate::rpg::Ware;
use crate::{Camera, DT, Input, Player, RADIUS, Special, State, World, chat};

/// 어두워지기 시작하고, 다 어두워지고, 장면이 바뀌고, 어둠 속의 문이 열리기 시작하고, 그 문을 다 지나고, 화면이 자리를 잡아 놓아주는 틱.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Beats {
    pub dim: u32,
    pub shut: u32,
    pub swap: u32,
    pub open: u32,
    pub clear: u32,
    pub done: u32,
}

/// 층을 옮길 때와, 상점을 드나들 때. 문이 다 드러나 멎은 뒤에 장면을 바꿔 새 층을 만드느라 멈칫해도 보이지 않는다.
pub(crate) const GRAND: Beats = Beats { dim: 34, shut: 60, swap: 90, open: 134, clear: 206, done: 236 };
const LIGHT: Beats = Beats { dim: 28, shut: 48, swap: 56, open: 74, clear: 132, done: 156 };
/// 자주 드나드는 방 문은 짧다.
pub(crate) const ROOM: Beats = Beats { dim: 24, shut: 38, swap: 42, open: 52, clear: 102, done: 126 };
/// 문으로 걸어 들어가는 가장 빠른 빠르기와, 함께 걷는 거리.
const STROLL: f32 = 4.5;
pub(crate) const NEAR: f32 = 7.0;
/// 문턱에서 멎는 자리와, 나란히 지나는 폭의 반. 문짝 사이는 2.4m다.
const SILL: f32 = 0.7;
const ASIDE: f32 = 0.55;
/// 새 방의 문턱에서 걸어 나오는 거리.
const EMERGE: f32 = 1.3;
/// 바깥으로 돌아온 뒤 다치지 않는 틱.
const SAFE: u32 = 90;
const EXIT: Vec3 = Vec3::new(2.6, 0.0, -5.4);

/// 상점 안. 화면 하나에 다 들어온다.
pub(crate) fn level(wares: &[(Ware, u32)]) -> Level {
    let mut l = Level::rooms(Place::Shop, &[[0.0, 20.0]], 18.0);
    let v = Vec3::new;
    l.chamber([0.0, 20.0], [-7.0, 4.5], [11.0, 11.0, 11.0, HEDGE]);
    let view = View::fixed(v(10.0, 6.4, 12.6), v(10.0, 2.9, -4.0));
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
    /// 두드린 문의 자리와 나오는 쪽.
    door: Vec3,
    out: Vec3,
    /// 버튼을 새로 눌러 서두른다.
    hurry: bool,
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

/// 문을 지나는 동안 화면을 덮는 어둠과 그 속의 문.
#[derive(Clone, Copy, Debug)]
pub struct Curtain {
    pub ticks: u32,
    /// 지난 틱의 `ticks`. 서두르면 한 번에 두 틱을 간다.
    pub before: u32,
    pub beats: Beats,
    /// 가는 곳.
    pub to: Place,
    /// 같은 층의 다른 방으로 간다.
    pub room: bool,
}

impl Curtain {
    /// 화면을 다 덮었다.
    pub fn covers(&self) -> bool {
        (self.beats.shut..=self.beats.open).contains(&self.ticks)
    }
}

impl Way {
    fn beats(self) -> Beats {
        match self {
            Way::Passage(..) => ROOM,
            Way::Floor(_) => GRAND,
            Way::Shop | Way::Back => LIGHT,
        }
    }
}

impl World {
    pub(crate) fn go(&mut self, way: Way, door: Vec3, out: Vec3) {
        if self.fade.is_none() {
            self.fade = Some(Fade { ticks: 0, way, door, out, hurry: false });
            let take = self.walk_in(door, out, way.beats().shut);
            self.film(take);
        }
    }

    /// 어둠 속의 문이 열리며 지금 층이 나오게 한다. 시작 화면이 다 어두워진 다음에 쓴다.
    pub fn unveil(&mut self) {
        self.fade = Some(Fade { ticks: GRAND.swap, way: Way::Floor(self.place()), door: Vec3::INFINITY, out: Vec3::Z, hurry: false });
        self.cut_cameras();
        self.settle();
        self.arrive(GRAND);
    }

    /// 확인용. 문 앞에 서지 않고 다른 장면으로 떠난다. 지금 있는 곳을 적으면 `door`번 방 문으로 들어간다.
    pub fn depart(&mut self, to: Place, door: usize) {
        let way = match to {
            Place::Shop if self.place() == Place::Shop => Way::Back,
            Place::Shop => Way::Shop,
            _ if to == self.place() => Way::Passage(door, 1),
            _ => Way::Floor(to),
        };
        self.go(way, Vec3::INFINITY, Vec3::Z);
    }

    /// 문을 지나는 중이면 `true`. 화면이 다 가려졌을 때 옮긴다.
    pub(crate) fn step_fade(&mut self, inputs: [Input; 2]) -> bool {
        let Some(Fade { ticks: before, way, door, out, hurry }) = self.fade else { return false };
        let beats = way.beats();
        let hurry = hurry || before > GRACE && pressed(&self.players, inputs);
        let ticks = before + if hurry { 2 } else { 1 };
        // 서둘러도 장면을 바꾸는 틱은 건너뛰지 않는다.
        let ticks = if before < beats.swap { ticks.min(beats.swap) } else { ticks };
        self.fade = Some(Fade { ticks, way, door, out, hurry });
        self.hold(inputs);
        self.roll(ticks - before);
        if ticks <= beats.shut {
            self.stroll(door, out, beats.shut + 1 - ticks);
        }
        if ticks == beats.swap {
            let paused = self.menu;
            match way {
                Way::Passage(door, side) => self.pass(door, side),
                Way::Floor(place) if place == Place::Rooms || self.place() == Place::Rooms && place == Place::Garden => self.cross(place),
                Way::Floor(place) => self.enter(place),
                Way::Shop => self.go_in(door),
                Way::Back => self.go_out(),
            }
            // 새 층을 열면 하던 전환과 그사이 창을 떠나 멈춘 것이 지워진다. 새로 선 사람에게도 누르고 있던 버튼을 알린다.
            self.menu = paused;
            self.fade = Some(Fade { ticks, way, door, out, hurry });
            self.hold(inputs);
            self.settle();
        }
        // 그림이 새 자리의 소품을 세운 다음 틱에 눈의 자리를 고른다. 아직 어둡다.
        if before == beats.swap {
            self.arrive(beats);
        }
        if ticks > beats.swap && !matches!(way, Way::Floor(_)) {
            self.emerge(1.0 - ((ticks as f32 - beats.open as f32) / (beats.clear - beats.open) as f32).clamp(0.0, 1.0));
        }
        if ticks >= beats.done {
            self.fade = None;
        }
        true
    }

    /// 새 자리의 문에서 나와 놀던 화면으로 물러나는 컷을 건다.
    fn arrive(&mut self, beats: Beats) {
        let late = beats.open - beats.swap + 8;
        let take = self.walk_out(late, beats.done - beats.swap - late);
        self.film(take);
    }

    /// 새 자리에 조금 떠서 선 사람을 땅에 내려놓는다. 멈춘 동안 비추므로 떨어지는 모습으로 굳으면 안 된다.
    fn settle(&mut self) {
        for p in self.players.iter_mut().flatten().filter(|p| p.active()) {
            let Some(ground) = self.level.ground_below(p.pos).filter(|g| g.dist < 2.0) else { continue };
            p.pos.y += RADIUS - ground.dist;
            (p.prev_pos, p.vel, p.ground) = (p.pos, Vec3::ZERO, Some(ground.normal));
        }
    }

    /// 문턱에서 제자리까지 걸어 나온다. `left`는 남은 길의 비율이다. 상점 문에서 멀리 있던 사람은 그대로 선다.
    fn emerge(&mut self, left: f32) {
        let floor = self.level.floor.as_ref();
        let ends: Vec<Vec3> = floor.iter().flat_map(|f| f.passages.iter().flat_map(|d| d.ends.map(|e| e.0)).chain(f.doors.iter().map(|d| d.pos))).collect();
        for p in self.players.iter_mut().flatten().filter(|p| p.active() && ends.iter().any(|e| e.distance(p.safe) < 2.5)) {
            p.prev_pos = p.pos;
            p.pos = p.safe - p.facing * EMERGE * left;
            p.ground = Some(Vec3::Y);
            p.vel = if left > 0.0 { p.facing * 2.0 } else { Vec3::ZERO };
        }
    }

    /// 문 가까이 있는 사람은 `left`틱 동안 문으로 걸어 들어간다.
    fn stroll(&mut self, door: Vec3, out: Vec3, left: u32) {
        for p in self.players.iter_mut().flatten().filter(|p| p.active() && p.ground.is_some()) {
            let across = out.cross(Vec3::Y);
            let sill = door - out * SILL + across * (p.pos - door).dot(across).clamp(-ASIDE, ASIDE);
            let way = (sill - p.pos).with_y(0.0);
            p.prev_pos = p.pos;
            if way.length() < 0.05 || way.length() > NEAR || (door.y - p.pos.y).abs() > 1.5 {
                p.vel = Vec3::ZERO;
                continue;
            }
            p.facing = way.normalize();
            p.vel = p.facing * (way.length() / (left as f32 * DT)).min(STROLL);
            p.pos += (p.vel * DT).clamp_length_max(way.length());
        }
        // 들고 있던 상자도 함께 간다.
        if let Some(p) = self.players.iter().flatten().find(|p| p.special == Special::Strength && p.active()) {
            for c in self.level.crates.iter_mut().filter(|c| c.held) {
                (c.prev_pos, c.pos) = (c.pos, p.pos + Vec3::Y * 1.3);
            }
        }
    }

    /// 문으로 걸어 들어가거나 나오는 중인지. 규칙은 멈췄지만 몸은 움직인다.
    pub fn strolling(&self) -> bool {
        self.fade.is_some_and(|f| f.ticks <= f.way.beats().shut || f.ticks > f.way.beats().swap)
    }

    /// 문을 지나는 중이면 화면을 덮은 것. 같은 층의 방 문도 들어간다.
    pub fn curtain(&self) -> Option<Curtain> {
        let Fade { ticks, way, hurry, .. } = self.fade?;
        let beats = way.beats();
        let to = match way {
            Way::Passage(..) => self.place(),
            Way::Floor(place) => place,
            Way::Back => self.main_level().floor.as_ref()?.place,
            _ => Place::Shop,
        };
        Some(Curtain { ticks, before: ticks.saturating_sub(if hurry { 2 } else { 1 }), beats, to, room: matches!(way, Way::Passage(..)) })
    }

    fn go_in(&mut self, door: Vec3) {
        let wares = self.level.floor.as_ref().map_or(vec![], |f| f.wares.clone());
        self.level.crates.iter_mut().for_each(|c| c.held = false);
        // 문으로 걸어 들어온 사람은 나올 때 그 문 앞에 선다.
        let spots = std::array::from_fn(|i| {
            let p = self.players[i].as_ref()?;
            let front = door + Vec3::new([-0.9, 0.9][i], RADIUS, 1.2);
            Some(if !p.active() { (p.safe, p.facing) } else if p.pos.distance(door) < 1.5 { (front, Vec3::Z) } else { (p.pos, p.facing) })
        });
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
        self.cinema.drop_cues();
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

    const IDLE: Input = Input { stick: glam::Vec2::ZERO, look: glam::Vec2::ZERO, center: false, jump: false, roll: false, attack: false, special: false, dash: false, swap: false, menu: false };
    const PRESS: Input = Input { special: true, ..IDLE };

    fn run(w: &mut World, ticks: u32, inputs: [Input; 2]) {
        (0..ticks).for_each(|_| w.step(inputs));
    }

    /// 문이 열리는 동안 보이던 화면이 다 열린 다음에 다른 곳으로 건너뛰지 않는다.
    #[test]
    fn opening_doors_already_show_the_first_view() {
        for (place, title) in PLACES.map(|p| (p, false)).into_iter().chain([(Place::Garden, true)]) {
            let mut w = World::new(Level::of(if title { place } else { Place::Rooms }));
            w.join(0);
            if title { w.unveil() } else { w.depart(place, 0) }
            while w.curtain().is_none_or(|c| c.ticks < GRAND.done - 1) {
                w.step([IDLE; 2]);
            }
            let seen = w.cameras[0].eye();
            run(&mut w, 4, [IDLE; 2]);
            assert!(w.cameras[0].eye().distance(seen) < 1.5, "{place:?} {seen} {}", w.cameras[0].eye());
        }
    }

    /// 화면이 어두워지는 동안 창을 떠나도 새 층은 멈춘 채로 열린다.
    #[test]
    fn a_pause_during_the_doors_holds_on_the_other_side() {
        for ticks in [1, GRAND.swap - 1, GRAND.swap + 1] {
            let mut w = World::new(Level::of(Place::Hub));
            w.join(0);
            w.depart(Place::Garden, 0);
            run(&mut w, ticks, [IDLE; 2]);
            w.pause();
            run(&mut w, GRAND.done + 5, [IDLE; 2]);
            assert!(w.place() == Place::Garden && w.menu.is_some() && w.curtain().is_none(), "{ticks}");
        }
    }

    /// 문을 지나는 동안 한 사람이 떠나도 남은 사람이 건너편에서 이어 간다.
    #[test]
    fn a_partner_leaving_during_the_doors_does_not_hold_them() {
        for ticks in [1, ROOM.swap - 1, ROOM.swap + 1, ROOM.open + 1] {
            for gone in 0..2 {
                let mut w = World::new(Level::of(Place::Garden));
                w.join(0);
                w.join(1);
                let end = w.level.floor.as_ref().unwrap().passages[0].ends[1].0;
                w.depart(Place::Garden, 0);
                run(&mut w, ticks, [IDLE; 2]);
                w.leave(gone);
                run(&mut w, ROOM.done, [IDLE; 2]);
                let left = w.players[1 - gone].as_ref().unwrap();
                assert!(w.curtain().is_none() && left.pos.distance(end) < 4.0, "{ticks} {gone} {}", left.pos);
            }
        }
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
                run(&mut w, LIGHT.done + 2, [IDLE; 2]);
                assert_eq!(w.place(), Place::Shop, "{place:?}");
                assert_eq!(serde_json::to_value(w.save().progress).unwrap(), saved);
                run(&mut w, 300, [IDLE; 2]);
                assert!(!w.paused() && w.finished.is_none());
                w.step([PRESS, IDLE]);
                run(&mut w, LIGHT.done + 1, [IDLE; 2]);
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
        let (mut before, mut last) = (w.place(), false);
        while let Some(c) = w.curtain() {
            if w.place() != before {
                assert!(last && c.covers() && c.to == w.place());
                before = w.place();
            }
            last = c.covers();
            w.step([IDLE; 2]);
        }
        assert_eq!(before, Place::Shop);
    }

    /// 새 층이 준비된 뒤에 새로 누른 버튼만 문을 빨리 열고, 그 버튼은 아무 일도 하지 않는다.
    #[test]
    fn a_fresh_press_hurries_only_the_opening() {
        let held = [Input { jump: true, special: true, ..IDLE }; 2];
        let ticks = |inputs: &dyn Fn(u32) -> [Input; 2]| {
            let mut w = at_door(Place::Hub, 2);
            w.depart(Place::Garden, 0);
            let n = (1..).find(|&n| {
                w.step(inputs(n));
                w.curtain().is_none()
            });
            w.step(inputs(n.unwrap()));
            assert!(w.place() == Place::Garden && w.players.iter().flatten().all(|p| p.vel.y <= 0.0) && w.shots.is_empty());
            n.unwrap()
        };
        assert_eq!(ticks(&|_| [IDLE; 2]), GRAND.done);
        assert_eq!(ticks(&|_| held), GRAND.done, "누르고 있던 버튼");
        assert_eq!(ticks(&|n| if n < GRAND.swap - 5 { held } else { [IDLE; 2] }), GRAND.done, "어두워지는 동안 누른 버튼");
        let fast = ticks(&|n| if n > GRAND.swap + 5 { held } else { [IDLE; 2] });
        assert!((GRAND.swap + 40..GRAND.done - 30).contains(&fast), "{fast}");
    }

    /// 시작 화면의 어둠을 이어받아, 다 열린 다음에야 이야기가 시작된다.
    #[test]
    fn the_first_story_waits_until_the_doors_are_open() {
        let mut w = World::new(Level::of(Place::Garden));
        w.story = true;
        w.join(0);
        w.unveil();
        assert!(w.curtain().is_some_and(|c| c.covers() && c.to == Place::Garden));
        while w.curtain().is_some() {
            assert!(w.talk.is_none() && w.tick == 0);
            w.step([IDLE; 2]);
        }
        run(&mut w, 3, [IDLE; 2]);
        assert!(w.talk.is_some());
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
        run(&mut w, LIGHT.done + 2, [IDLE; 2]);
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
        run(&mut w, LIGHT.done + 2, [IDLE; 2]);
        w.join(1);
        run(&mut w, 5, [IDLE; 2]);
        w.players[0].as_mut().unwrap().seat(EXIT + Vec3::new(0.0, RADIUS, 1.2), Vec3::Z);
        run(&mut w, 5, [IDLE; 2]);
        w.step([PRESS, IDLE]);
        run(&mut w, LIGHT.done + 5, [IDLE; 2]);
        assert_eq!(w.place(), Place::Garden);
        assert!(w.players.iter().flatten().filter(|p| p.active()).count() == 2);
    }
}
