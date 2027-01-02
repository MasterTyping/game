//! 한 사람이 층의 모든 것을 얻는지 보는 시험 도구. 층마다의 시험이 `everything`을 부른다.

use glam::Vec3;

use crate::castle::FLOORS;
use crate::castle::Place;
use crate::level::{Level, SwitchKind};
use crate::rpg::Skill;
use crate::{Input, RADIUS, World};

/// 층 하나를 끝내는 데 넉넉한 틱.
const LIMIT: u32 = 60 * 900;
/// 길은 사람이 디뎌 본 땅에서 이만큼 안에서 시작한다. 몸의 지름이라 닫힌 문이나 벽 너머는 언제나 이보다 멀다.
const NEAR: f32 = 2.0 * RADIUS;

/// 완주하는 자동 입력이 지나치는 것을 얻으러 가는 짧은 길.
pub(crate) struct Route {
    pub name: &'static str,
    /// 발이 놓이는 자리. 완주나 앞의 길에서 디딘 땅이어야 한다.
    pub from: Vec3,
    /// 이곳에서 배우거나 이곳에 오기 전에 배운 것 말고 더 갖고 있는 능력.
    pub needs: &'static [Skill],
    pub wand: Option<usize>,
    /// 이미 푼 스위치의 묶음. 발판은 켜진 채 남지 않으므로 그 묶음의 남는 문만 열린다.
    pub lit: &'static [usize],
    /// 사람의 번호와 길을 떠난 뒤의 틱.
    pub play: fn(&World, usize, u32) -> Input,
    pub ticks: u32,
}

/// 줍거나 켜거나 여는 것 하나. 과일은 되풀이해 열리는 회복이라 세지 않는다.
#[derive(Clone, Copy, Debug)]
enum Thing {
    Coin(Vec3),
    /// 자리와 무기.
    Find(Vec3, usize),
    /// 자리와 스위치의 번호.
    Orb(Vec3, usize),
    /// 자리와 이정표의 번호.
    Camp(Vec3, usize),
    /// 자리와 숨은 상점 문의 번호.
    Shop(Vec3, usize),
}

impl Thing {
    fn all(level: &Level) -> Vec<Self> {
        let floor = level.floor.as_ref().expect("성의 층이다");
        let coins = floor.coins.iter().map(|&c| Thing::Coin(c));
        let finds = floor.finds.iter().map(|&(at, weapon)| Thing::Find(at, weapon));
        let orbs = level.switches.iter().enumerate().filter(|(_, s)| matches!(s.kind, SwitchKind::Orb(_))).map(|(n, s)| Thing::Orb(s.pos, n));
        let camps = floor.camps.iter().enumerate().map(|(n, &c)| Thing::Camp(c, n));
        let shops = floor.doors.iter().enumerate().filter(|(_, d)| d.hidden.is_some()).map(|(n, d)| Thing::Shop(d.pos, n));
        coins.chain(finds).chain(orbs).chain(camps).chain(shops).collect()
    }

    fn taken(self, level: &Level) -> bool {
        let floor = level.floor.as_ref().expect("성의 층이다");
        match self {
            Thing::Coin(at) => !floor.coins.contains(&at),
            Thing::Find(_, weapon) => !floor.finds.iter().any(|f| f.1 == weapon),
            Thing::Orb(_, n) => level.switches[n].on_until == u32::MAX,
            Thing::Camp(_, n) => floor.camp == Some(n),
            Thing::Shop(_, n) => level.shown(&floor.doors[n]),
        }
    }
}

/// 지금까지 한 일.
struct Tour {
    place: Place,
    who: usize,
    left: Vec<Thing>,
    /// 디딘 땅.
    trod: Vec<Vec3>,
    /// 한 번이라도 켠 묶음.
    solved: Vec<usize>,
}

impl Tour {
    fn step(&mut self, w: &mut World, input: Input) {
        let mut inputs = [Input::IDLE; 2];
        inputs[self.who] = input;
        w.step(inputs);
        // 상점이나 다른 층의 것은 이 층의 것이 아니다.
        if w.place() != self.place {
            return;
        }
        self.left.retain(|t| !t.taken(&w.level));
        let p = w.players[self.who].as_ref().expect("혼자 있다");
        let feet = p.pos - Vec3::Y * RADIUS;
        if p.active() && p.ground.is_some() && self.trod.last().is_none_or(|t| t.distance(feet) > 1.0) {
            self.trod.push(feet);
        }
        for s in &w.level.switches {
            if s.on_until >= w.tick && !self.solved.contains(&s.group) && w.level.group_on(s.group, w.tick) {
                self.solved.push(s.group);
            }
        }
    }

    /// 완주하는 자동 입력으로 처음부터 끝까지 간다.
    fn finish(&mut self) {
        let mut w = alone(self.place, self.who);
        while w.finished.is_none() && w.place() == self.place {
            assert!(w.time() < LIMIT, "{:?} {}P가 {:?}에서 멈췄다", self.place, self.who + 1, w.players[self.who].as_ref().map(|p| p.pos));
            let input = w.bot(self.who);
            self.step(&mut w, input);
        }
        assert!(w.finished.is_some() || self.place == Place::Hub, "{:?} 끝내지 않고 {:?}로 나갔다", self.place, w.place());
        assert!(self.place.skills().iter().all(|&s| w.can(s)), "{:?} {:?}", self.place, w.party.skills);
        assert!(self.place.prize().is_none_or(|weapon| w.party.weapons.contains(&weapon)), "{:?} 보스의 무기가 없다", self.place);
    }

    fn walk(&mut self, route: &Route) {
        let Route { name, from, needs, wand, lit, play, ticks } = *route;
        assert!(self.trod.iter().any(|t| t.distance(from) < NEAR), "{name}: {from}은 아직 디딘 적이 없는 땅이다");
        assert!(lit.iter().all(|g| self.solved.contains(g)), "{name}: {lit:?} 가운데 아직 풀지 않은 것이 있다");
        let places = || FLOORS.into_iter();
        assert!(needs.iter().all(|s| places().any(|p| p.skills().contains(s))), "{name}: {needs:?}를 주는 층이 없다");
        assert!(wand.is_none_or(|n| places().any(|p| p.prize() == Some(n))), "{name}: 무기 {wand:?}를 주는 보스가 없다");
        let mut w = alone(self.place, self.who);
        self.place.skills().iter().chain(needs).for_each(|&s| w.party.learn(s));
        if let Some(weapon) = wand {
            w.party.own(weapon);
            w.heroes[self.who].weapon = weapon;
        }
        let floor = w.level.floor.as_ref().expect("성의 층이다");
        // 저장한 층을 되살릴 때와 같다. 켜진 채 남지 않는 것은 켜지 않는다.
        let stays = |s: &&mut crate::level::Switch| lit.contains(&s.group) && s.kind != SwitchKind::Plate && !floor.steers(s.group);
        w.level.switches.iter_mut().filter(stays).for_each(|s| s.on_until = u32::MAX);
        w.level.gates.iter_mut().filter(|g| g.latch && lit.contains(&g.group)).for_each(|g| g.t = 1.0);
        w.players[self.who].as_mut().expect("혼자 있다").seat(from + Vec3::Y * RADIUS, Vec3::NEG_Z);
        w.cut_cameras();
        (0..30).for_each(|_| w.step([Input::IDLE; 2]));
        let p = w.players[self.who].as_ref().expect("혼자 있다");
        assert!(p.ground.is_some() && p.pos.distance(from + Vec3::Y * RADIUS) < 0.5, "{name}: {from}은 가만히 설 수 있는 땅이 아니다. {}", p.pos);
        // 떠나기 전부터 되어 있는 것은 이 길이 얻은 것이 아니다.
        let (given, left): (Vec<_>, Vec<_>) = self.left.iter().partition(|t| t.taken(&w.level));
        self.left = left;
        let before = self.left.len();
        for t in 0..ticks {
            let input = play(&w, self.who, t);
            self.step(&mut w, input);
        }
        println!("{name}: {}개", before - self.left.len());
        self.left.extend(given);
    }
}

/// 앞의 층을 끝내고 이곳에 처음 온 한 사람. 정원의 앞뜰은 새 방을 먼저 다녀오게 한다.
fn alone(place: Place, who: usize) -> World {
    let mut w = World::new(Level::of(place));
    let rooms = (place == Place::Garden).then_some(Place::Rooms);
    for &before in place.before().iter().chain(&rooms) {
        w.party.clear(before);
        if let Some(weapon) = before.prize() {
            w.party.own(weapon);
            w.heroes[who].weapon = weapon;
        }
    }
    w.join(who);
    w
}

/// 혼자 입구에서 출구까지 간 다음 `routes`를 차례로 간다. 얻지 못한 것이 남으면 그 목록을 대며 실패한다.
pub(crate) fn everything(place: Place, who: usize, routes: &[Route]) {
    let w = alone(place, who);
    let mut tour = Tour { place, who, left: Thing::all(&w.level), trod: vec![], solved: vec![] };
    let all = tour.left.len();
    tour.finish();
    println!("{place:?} {}P: 완주하며 {} / {all}", who + 1, all - tour.left.len());
    routes.iter().for_each(|r| tour.walk(r));
    let floor = w.level.floor.as_ref().expect("성의 층이다");
    let at = |t: &Thing| match *t {
        Thing::Coin(at) | Thing::Find(at, _) | Thing::Orb(at, _) | Thing::Camp(at, _) | Thing::Shop(at, _) => floor.room(at),
    };
    let left: Vec<_> = tour.left.iter().map(|t| format!("{}번 방 {t:?}", at(t))).collect(); // 번역 안 함
    assert!(left.is_empty(), "{place:?} {}P가 얻지 못한 것 {}개:\n{}", who + 1, left.len(), left.join("\n"));
}

mod tests {
    use super::*;
    use crate::rooms::Bot;

    /// 유리홀을 완주하며 지나치는 이정표와, 거기서 가장 가까운 디딘 땅.
    const TOP: Vec3 = Vec3::new(77.337, 15.6, -5.459);
    const POST: Vec3 = Vec3::new(71.186, 15.6, -5.586);

    fn route(from: Vec3, lit: &'static [usize], play: fn(&World, usize, u32) -> Input) -> Route {
        Route { name: "시험", from, needs: &[], wand: None, lit, play, ticks: 120 }
    }

    /// 제 발로 가서 닿은 것만 얻은 것으로 치고, 처음부터 닿아 있던 것은 치지 않는다.
    #[test]
    fn a_route_takes_only_what_it_reaches() {
        let all = Thing::all(&Level::of(Place::Glass));
        let mut tour = Tour { place: Place::Glass, who: 0, left: all, trod: vec![], solved: vec![] };
        tour.finish();
        let left = tour.left.len();
        let post = |t: &Thing| matches!(t, Thing::Camp(at, _) if at.distance(POST) < 0.5);
        assert!(tour.left.iter().any(post));
        tour.walk(&route(TOP, &[], |_, _, _| Input::IDLE));
        assert_eq!(tour.left.len(), left);
        tour.walk(&route(TOP, &[], |w, i, _| Bot::new(w, i, w.players[i].as_ref().unwrap()).walk(POST)));
        assert!(tour.left.len() == left - 1 && !tour.left.iter().any(post));
        tour.left = Thing::all(&Level::of(Place::Glass));
        let there = *tour.trod.last().unwrap();
        tour.walk(&route(there, &[], |_, _, _| Input::IDLE));
        assert!(tour.left.iter().any(post));
    }

    /// 4층부터는 혼자 끝까지 가기만 해도 모두 얻는다. 첨탑의 넷째 이정표만은 2P의 계단에서 비켜 있다.
    #[test]
    fn one_player_unlocks_the_upper_floors() {
        for (place, who) in [(Place::Keep, 0), (Place::Keep, 1), (Place::Steeple, 0), (Place::Summit, 0), (Place::Summit, 1)] {
            everything(place, who, &[]);
        }
    }

    #[test]
    #[should_panic(expected = "얻지 못한 것")]
    fn whatever_is_left_fails() {
        everything(Place::Glass, 0, &[]);
    }

    #[test]
    #[should_panic(expected = "디딘 적이 없는")]
    fn a_route_starts_where_someone_stood() {
        // 완주하며 지나친 이정표다.
        everything(Place::Glass, 0, &[route(POST, &[], |_, _, _| Input::IDLE)]);
    }

    #[test]
    #[should_panic(expected = "아직 풀지 않은")]
    fn a_route_lights_only_what_was_solved() {
        everything(Place::Glass, 0, &[route(TOP, &[999], |_, _, _| Input::IDLE)]);
    }
}
