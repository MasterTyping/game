//! 성의 모든 층이 함께 쓰는 것. 층은 방을 가로로 잇고 남쪽을 틔워, 카메라가 늘 북쪽을 본다.

use glam::{Quat, Vec2, Vec3};
use serde::{Deserialize, Serialize};

use crate::boss::{Boss, Hazard};
use crate::chat::Folk;
use crate::level::{Block, Course, Gate, Level, Look, Switch, SwitchKind};
use crate::rpg::{Element, GUST, FLAME, Party, TIDE, Ware};
use crate::{Input, World, clock, crystal, garden, heart, hub};

/// 방의 남북 절반 길이.
pub const DEPTH: f32 = 7.0;
pub const WALL_HEIGHT: f32 = 10.0;
/// 보이지 않는 벽까지의 높이. 성벽을 넘어가지 못한다.
const SKY: f32 = 45.0;
pub const DOOR_HEIGHT: f32 = 4.5;
const HEDGE: f32 = 0.8;
/// 적이 떨어뜨리는 동전.
pub const BOUNTY: u32 = 2;
const CAMP_REACH: f32 = 2.4;
const REACH: f32 = 1.3;
const SHOP_REACH: f32 = 2.0;
const DOOR_REACH: f32 = 2.6;
/// 새싹이 다 자라고 다시 움츠러들 때까지의 틱.
const SPROUT_TICKS: u32 = 480;
const SPROUT_SPEED: f32 = 0.12;

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum Place {
    /// 층을 고르는 중앙 정원.
    Hub,
    Garden,
    Clock,
    Crystal,
    Heart,
}

pub const PLACES: [Place; 5] = [Place::Hub, Place::Garden, Place::Clock, Place::Crystal, Place::Heart];

impl Place {
    pub fn name(self) -> &'static str {
        match self {
            Place::Hub => "성의 안뜰",
            Place::Garden => "바람의 정원",
            Place::Clock => "태엽 탑",
            Place::Crystal => "수정 온실",
            Place::Heart => "성의 심장",
        }
    }

    /// 보스를 이기면 얻는 무기.
    pub fn prize(self) -> Option<usize> {
        match self {
            Place::Garden => Some(GUST),
            Place::Clock => Some(FLAME),
            Place::Crystal => Some(TIDE),
            Place::Hub | Place::Heart => None,
        }
    }

    /// 성의 심장은 세 층을 모두 깨야 열린다.
    pub fn open(self, party: &Party) -> bool {
        self != Place::Heart || [Place::Garden, Place::Clock, Place::Crystal].iter().all(|p| party.cleared.contains(p))
    }
}

#[derive(Clone, Debug)]
pub struct Floor {
    pub place: Place,
    /// 서쪽 끝, 방을 나누는 벽들, 동쪽 끝의 x 좌표. 문은 모두 z = 0에 있다.
    pub edges: Vec<f32>,
    /// 체력이 줄지 않는 방.
    pub rest: Option<usize>,
    /// 아직 줍지 않은 동전.
    pub coins: Vec<Vec3>,
    /// 놓여 있는 열쇠. 주우면 `None`이 된다. 열쇠가 없는 층도 `None`이다.
    pub key: Option<Vec3>,
    pub goods: Vec<Good>,
    /// 놓여 있는 무기와 자리.
    pub finds: Vec<(Vec3, usize)>,
    pub winds: Vec<Wind>,
    pub movers: Vec<Mover>,
    pub blades: Vec<Blade>,
    pub sprouts: Vec<Sprout>,
    pub doors: Vec<Door>,
    /// 저장하는 이정표. 불이 들어온 곳에서 다시 시작한다.
    pub camps: Vec<Vec3>,
    /// 마지막으로 불을 켠 이정표의 번호.
    pub camp: Option<usize>,
    /// 한 번이라도 들어가 본 방. 지도에 그린다.
    pub visited: Vec<bool>,
    /// 말을 걸 수 있는 이웃.
    pub folks: Vec<Folk>,
    pub boss: Option<Boss>,
    pub hazards: Vec<Hazard>,
}

#[derive(Clone, Debug)]
pub struct Good {
    pub ware: Ware,
    pub pos: Vec3,
    pub price: u32,
}

/// 같은 번호의 발판이 눌려 있는 동안 활공하는 2P를 띄우는 바람.
#[derive(Clone, Debug)]
pub struct Wind {
    pub pos: Vec3,
    pub radius: f32,
    pub height: f32,
    /// 없으면 늘 분다.
    pub group: Option<usize>,
    pub on: bool,
}

/// 두 자리를 오가는 발판. 위에 선 사람을 태우고 간다.
#[derive(Clone, Debug)]
pub struct Mover {
    pub block: usize,
    pub from: Vec3,
    pub to: Vec3,
    /// 한 번 다녀오는 틱과, 그 가운데 시작하는 때(0~1).
    pub period: u32,
    pub phase: f32,
}

/// 두 자리를 오가는 톱니. 닿으면 다친다. 쓰러뜨릴 수 없다.
#[derive(Clone, Debug)]
pub struct Blade {
    pub from: Vec3,
    pub to: Vec3,
    pub period: u32,
    pub phase: f32,
    pub radius: f32,
}

/// 방울을 맞히면 한동안 `low`에서 `high`로 자라는 발판.
#[derive(Clone, Debug)]
pub struct Sprout {
    pub block: usize,
    pub low: Vec3,
    pub high: Vec3,
    pub until: u32,
}

/// 안뜰에서 다른 층으로 가는 문.
#[derive(Clone, Debug)]
pub struct Door {
    pub to: Place,
    pub pos: Vec3,
}

/// 0에서 1로 갔다가 돌아온다. 양 끝에서 느려진다.
fn swing(tick: u32, period: u32, phase: f32) -> f32 {
    let turn = (tick % period) as f32 / period as f32 + phase;
    (1.0 - (turn * std::f32::consts::TAU).cos()) / 2.0
}

impl Mover {
    pub(crate) fn at(&self, tick: u32) -> Vec3 {
        self.from.lerp(self.to, swing(tick, self.period, self.phase))
    }
}

impl Blade {
    pub fn at(&self, tick: u32) -> Vec3 {
        self.from.lerp(self.to, swing(tick, self.period, self.phase))
    }
}

impl Sprout {
    pub(crate) fn wake(&mut self, tick: u32) {
        self.until = tick + SPROUT_TICKS;
    }

    pub(crate) fn next(&self, now: Vec3, tick: u32) -> Vec3 {
        now.move_towards(if self.until > tick { self.high } else { self.low }, SPROUT_SPEED)
    }
}

impl Wind {
    /// 바람이 띄워 주는 자리인지.
    pub fn lifts(&self, p: Vec3) -> bool {
        let to = p - self.pos;
        self.on && to.with_y(0.0).length() < self.radius && (0.0..self.height).contains(&to.y)
    }
}

impl Floor {
    pub fn west(&self) -> f32 {
        self.edges[0]
    }

    pub fn east(&self) -> f32 {
        self.edges[self.edges.len() - 1]
    }

    /// 방을 나누는 안쪽 벽.
    pub fn walls(&self) -> &[f32] {
        &self.edges[1..self.edges.len() - 1]
    }

    /// 몇 번째 방인지.
    pub fn room(&self, p: Vec3) -> usize {
        self.walls().iter().filter(|&&x| p.x > x).count()
    }

    pub fn lifts(&self, p: Vec3) -> bool {
        self.winds.iter().any(|w| w.lifts(p))
    }

    /// 다른 이정표에 닿아 불이 옮겨 붙었으면 그 자리.
    pub(crate) fn light(&mut self, p: Vec3) -> Option<Vec3> {
        let near = self.camps.iter().position(|c| c.distance(p) < CAMP_REACH)?;
        (self.camp.replace(near) != Some(near)).then_some(self.camps[near])
    }

    /// 손이 닿는 물건 가운데 가장 가까운 것. 이미 가진 것은 팔지 않는다.
    pub fn offer(&self, p: Vec3, party: &Party) -> Option<&Good> {
        let near = self.goods.iter().filter(|g| !party.has(g.ware) && g.pos.distance(p) < SHOP_REACH);
        near.min_by(|a, b| a.pos.distance(p).total_cmp(&b.pos.distance(p)))
    }

    pub fn door(&self, p: Vec3) -> Option<&Door> {
        self.doors.iter().find(|d| d.pos.distance(p) < DOOR_REACH)
    }

    /// 손이 닿는 동전, 열쇠, 무기를 줍는다. 주운 무기를 돌려준다.
    pub(crate) fn collect(&mut self, p: Vec3, party: &mut Party) -> Option<usize> {
        let before = self.coins.len();
        self.coins.retain(|c| c.distance(p) > REACH);
        party.purse += (before - self.coins.len()) as u32;
        self.key = self.key.filter(|k| k.distance(p) > REACH);
        let found = self.finds.iter().position(|(at, _)| at.distance(p) < REACH)?;
        Some(self.finds.swap_remove(found).1)
    }

    /// 싸우는 중인 보스.
    pub fn fighting(&self) -> Option<&Boss> {
        self.boss.as_ref().filter(|b| b.awake && b.hp > 0.0)
    }
}

impl Level {
    pub fn of(place: Place) -> Self {
        match place {
            Place::Hub => hub::level(),
            Place::Garden => garden::level(),
            Place::Clock => clock::level(),
            Place::Crystal => crystal::level(),
            Place::Heart => heart::level(),
        }
    }

    pub(crate) fn floor_mut(&mut self) -> &mut Floor {
        self.floor.as_mut().expect("층을 만드는 중이다")
    }

    /// 벽과 바닥만 있는 층. `pits`는 바닥이 없는 x 구간이고, `exit`에 닿으면 층이 끝난다.
    pub(crate) fn shell(place: Place, edges: &[f32], pits: &[[f32; 2]], exit: f32) -> Self {
        let mut c = Course::new();
        c.yaw = -std::f32::consts::FRAC_PI_2;
        // 끝나기 2m 앞에서 완주로 친다.
        c.gap(exit + 2.0, 0.0);
        let mut l = c.level;
        let v = Vec3::new;
        let (west, east) = (edges[0], edges[edges.len() - 1]);

        let mut from = west;
        for [start, end] in pits.iter().copied().chain([[east, east]]) {
            // 바닥은 진행 방향으로 길게 놓아야 밑의 바위와 풀이 제대로 붙는다.
            l.blocks.push(Block {
                center: v((from + start) / 2.0, -1.0, 0.0),
                half: v(DEPTH + 0.2, 1.0, (start - from) / 2.0),
                rot: Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2),
                look: Look::Floor,
            });
            from = end;
        }
        l.wall(v(west, -2.0, -DEPTH - 1.0), v(east, WALL_HEIGHT, -DEPTH), Look::Prop);
        l.wall(v(west, WALL_HEIGHT, -DEPTH - 1.0), v(east, SKY, -DEPTH), Look::Unseen);
        // 카메라가 있는 남쪽은 낮은 울타리만 보인다.
        l.wall(v(west, -2.0, DEPTH), v(east, HEDGE, DEPTH + 1.0), Look::Hedge);
        l.wall(v(west, HEDGE, DEPTH), v(east, SKY, DEPTH + 1.0), Look::Unseen);
        // 방을 나누는 벽도 카메라 쪽은 낮은 울타리로 두어 지나가는 플레이어를 가리지 않는다.
        for (n, &x) in edges.iter().enumerate() {
            let (a, b) = (x - 0.5, x + 0.5);
            l.wall(v(a, -2.0, -DEPTH), v(b, WALL_HEIGHT, -2.0), Look::Prop);
            l.wall(v(a, WALL_HEIGHT, -DEPTH), v(b, SKY, -2.0), Look::Unseen);
            l.wall(v(a, -2.0, 2.0), v(b, HEDGE, DEPTH), Look::Hedge);
            l.wall(v(a, HEDGE, 2.0), v(b, SKY, DEPTH), Look::Unseen);
            if n > 0 && n + 1 < edges.len() {
                l.wall(v(a, DOOR_HEIGHT, -2.0), v(b, DOOR_HEIGHT + 0.7, 2.0), Look::Prop);
                l.wall(v(a, DOOR_HEIGHT + 0.7, -2.0), v(b, SKY, 2.0), Look::Unseen);
            } else {
                l.wall(v(a, -2.0, -2.0), v(b, WALL_HEIGHT, 2.0), Look::Prop);
                l.wall(v(a, WALL_HEIGHT, -2.0), v(b, SKY, 2.0), Look::Unseen);
            }
        }
        l.floor = Some(Floor {
            place,
            edges: edges.into(),
            rest: None,
            coins: vec![],
            key: None,
            goods: vec![],
            finds: vec![],
            winds: vec![],
            movers: vec![],
            blades: vec![],
            sprouts: vec![],
            doors: vec![],
            camps: vec![],
            camp: None,
            visited: vec![false; edges.len() - 1],
            folks: vec![],
            boss: None,
            hazards: vec![],
        });
        l
    }

    /// 두 귀퉁이로 상자를 놓고 번호를 돌려준다.
    pub(crate) fn wall(&mut self, from: Vec3, to: Vec3, look: Look) -> usize {
        self.blocks.push(Block { center: from.midpoint(to), half: (to - from) / 2.0, rot: Quat::IDENTITY, look });
        self.blocks.len() - 1
    }

    /// 윗면 가운데가 `top`인 발판.
    pub(crate) fn slab(&mut self, top: Vec3, wide: Vec2, look: Look) -> usize {
        let half = Vec3::new(wide.x / 2.0, 0.0, wide.y / 2.0);
        self.wall(top - half - Vec3::Y * 0.7, top + half, look)
    }

    /// `x`의 벽에 난 문을 막는 문짝. 같은 번호의 스위치가 모두 켜지면 내려가고 다시 닫히지 않는다.
    pub(crate) fn shut(&mut self, x: f32, group: usize) {
        let v = Vec3::new;
        let block = self.wall(v(x - 0.4, 0.0, -2.0), v(x + 0.4, DOOR_HEIGHT, 2.0), Look::Gate(group));
        let closed = self.blocks[block].center;
        let open = closed - Vec3::Y * (DOOR_HEIGHT + 0.2);
        self.gates.push(Gate { group, block, closed, open, t: 0.0, latch: true, from: x - 0.5, to: x + 0.5, lane: 0.0 });
    }

    pub(crate) fn switch(&mut self, kind: SwitchKind, group: usize, pos: Vec3) {
        self.switches.push(Switch { kind, group, pos, solo_pos: pos, on_until: 0, order: None });
    }

    /// 윗면이 `from`과 `to`를 오가는 발판.
    pub(crate) fn mover(&mut self, from: Vec3, to: Vec3, wide: Vec2, seconds: f32, phase: f32) {
        let block = self.slab(from, wide, Look::Mover);
        let (from, to) = (from - Vec3::Y * 0.35, to - Vec3::Y * 0.35);
        self.floor_mut().movers.push(Mover { block, from, to, period: (seconds * 60.0) as u32, phase });
    }

    /// 맞히면 윗면이 `low`에서 `high`로 자라는 발판.
    pub(crate) fn sprout(&mut self, low: Vec3, high: f32, wide: Vec2) {
        let block = self.slab(low, wide, Look::Sprout);
        let low = low - Vec3::Y * 0.35;
        self.floor_mut().sprouts.push(Sprout { block, low, high: low.with_y(high - 0.35), until: 0 });
    }

    /// 같은 원소의 방울로만 열리는 것. 씨앗은 발판이 되고 나머지는 사라진다.
    pub(crate) fn seal(&mut self, from: Vec3, to: Vec3, element: Element) -> usize {
        self.wall(from, to, Look::Sealed(element))
    }
}

/// 층을 끝까지 푸는 자동 입력. 완주 시험과 시연에 쓴다.
pub(crate) fn bot(w: &World, i: usize) -> Input {
    if let Some(talk) = &w.talk {
        // 시연을 보는 사람이 읽을 틈을 둔다.
        return Input { jump: talk.typed() && talk.ticks % 60 < 2, ..Default::default() };
    }
    let (Some(p), Some(floor)) = (&w.players[i], &w.level.floor) else { return Input::default() };
    if !p.active() {
        return Input::default();
    }
    if let Some(input) = floor.fighting().and_then(|b| crate::boss::fight(w, i, b)) {
        return input;
    }
    match floor.place {
        Place::Hub => hub::bot(w, i),
        Place::Garden => garden::bot(w, i),
        Place::Clock => clock::bot(w, i),
        Place::Crystal => crystal::bot(w, i),
        Place::Heart => heart::bot(w, i),
    }
}

/// `goal`로 가는 스틱. 다른 방이면 사이에 있는 문을 똑바로 지난다.
pub(crate) fn walk(w: &World, i: usize, goal: Vec3) -> Vec2 {
    let (Some(p), Some(floor)) = (&w.players[i], &w.level.floor) else { return Vec2::ZERO };
    let mut goal = goal;
    let (here, there) = (floor.room(p.pos), floor.room(goal));
    if here != there {
        let x = floor.walls()[if there > here { here } else { here - 1 }];
        let way = (there as f32 - here as f32).signum();
        goal = if p.pos.z.abs() > 1.2 { Vec3::new(x - way * 2.0, 0.0, 0.0) } else { Vec3::new(x + way * 1.5, 0.0, 0.0) };
    }
    let wish = ((goal - p.pos).with_y(0.0) * 0.5 - p.vel.with_y(0.0) * 0.12).clamp_length_max(1.0);
    let camera = w.cameras[i];
    Vec2::new(wish.dot(camera.right()), wish.dot(camera.dir))
}

/// 같은 방의 앞쪽에 쏠 적이 있는지.
pub(crate) fn sees_enemy(w: &World, i: usize) -> bool {
    let (Some(p), Some(floor)) = (&w.players[i], &w.level.floor) else { return false };
    w.level.enemies.iter().any(|e| {
        let to = e.pos - p.pos;
        e.alive && floor.room(e.pos) == floor.room(p.pos) && to.length() < 14.0 && to.dot(p.facing) > 0.0
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boss::HazardKind;

    /// 새 게임에서 엔딩까지 간다.
    #[test]
    fn whole_castle_can_be_finished_alone_and_together() {
        for players in [1, 2] {
            let mut w = World::new(Level::of(Place::Garden));
            w.story = true;
            (0..players).for_each(|i| w.join(i));
            let mut order = vec![Place::Garden];
            while w.finished.is_none() || w.place() != Place::Heart {
                w.step([w.bot(0), w.bot(1)]);
                if order.last() != Some(&w.place()) {
                    order.push(w.place());
                }
                let at: Vec<_> = w.players.iter().flatten().map(|p| p.pos).collect();
                assert!(w.time() < 60 * 400, "{players}인 {:?} {at:?}", w.place());
            }
            use Place::*;
            assert_eq!(order, [Garden, Hub, Clock, Hub, Crystal, Hub, Heart]);
            assert_eq!(w.party.cleared.len(), 4);
            println!("{players}인 전체 {:.0}초, 레벨 {}, 기절 {}", w.tick as f32 / 60.0, w.party.level, w.faints);
        }
    }

    #[test]
    fn heart_stays_shut_until_three_floors_are_cleared() {
        let mut w = World::new(Level::of(Place::Hub));
        w.join(0);
        let heart = w.level.floor.as_ref().unwrap().doors[3].pos;
        let press = Input { special: true, ..Default::default() };
        for cleared in [vec![], vec![Place::Garden, Place::Clock], vec![Place::Garden, Place::Clock, Place::Crystal]] {
            let open = cleared.len() == 3;
            w.party.cleared = cleared;
            w.step([Input::default(); 2]);
            w.players[0].as_mut().unwrap().pos = heart + Vec3::Y * 0.5;
            (0..5).for_each(|_| w.step([Input::default(); 2]));
            w.step([press, Input::default()]);
            assert_eq!(w.place() == Place::Heart, open);
        }
    }

    #[test]
    fn mover_carries_whoever_stands_on_it() {
        let mut l = Level::shell(Place::Hub, &[-6.0, 40.0], &[], 36.0);
        l.mover(Vec3::new(10.0, 2.0, 0.0), Vec3::new(20.0, 5.0, 0.0), Vec2::splat(3.0), 4.0, 0.0);
        let mut w = World::new(l);
        w.join(0);
        w.step([Input::default(); 2]);
        w.players[0].as_mut().unwrap().pos = Vec3::new(10.0, 2.6, 0.0);
        for _ in 0..600 {
            w.step([Input::default(); 2]);
            let top = w.level.blocks[w.level.blocks.len() - 1].center + Vec3::Y * 0.85;
            let p = w.players[0].as_ref().unwrap().pos;
            assert!(w.tick < 10 || p.distance(top) < 0.6, "{} {p} {top}", w.tick);
        }
    }

    #[test]
    fn sprout_grows_when_shot_and_shrinks_again() {
        let mut l = Level::shell(Place::Hub, &[-6.0, 40.0], &[], 36.0);
        l.sprout(Vec3::new(10.0, 0.4, 0.0), 4.0, Vec2::splat(2.0));
        let mut w = World::new(l);
        w.join(0);
        w.step([Input::default(); 2]);
        let p = w.players[0].as_mut().unwrap();
        (p.pos, p.facing) = (Vec3::new(5.0, 0.5, 0.0), Vec3::X);
        w.step([Input { attack: true, ..Default::default() }, Input::default()]);
        let top = |w: &World| w.level.blocks[w.level.blocks.len() - 1].center.y + 0.35;
        (0..100).for_each(|_| w.step([Input::default(); 2]));
        assert!((top(&w) - 4.0).abs() < 0.01, "{}", top(&w));
        (0..500).for_each(|_| w.step([Input::default(); 2]));
        assert!((top(&w) - 0.4).abs() < 0.01, "{}", top(&w));
    }

    #[test]
    fn seals_open_only_to_their_own_element() {
        for (element, weapon) in [(Element::Wind, GUST), (Element::Fire, FLAME), (Element::Water, TIDE)] {
            for used in [0, GUST, FLAME, TIDE] {
                let mut l = Level::shell(Place::Hub, &[-6.0, 40.0], &[], 36.0);
                let block = l.seal(Vec3::new(10.0, 0.0, -2.0), Vec3::new(11.0, 2.0, 2.0), element);
                let mut w = World::new(l);
                w.join(0);
                w.step([Input::default(); 2]);
                w.heroes[0].weapon = used;
                let p = w.players[0].as_mut().unwrap();
                (p.pos, p.facing) = (Vec3::new(5.0, 0.5, 0.0), Vec3::X);
                w.step([Input { attack: true, ..Default::default() }, Input::default()]);
                (0..90).for_each(|_| w.step([Input::default(); 2]));
                assert_eq!(w.level.opened().contains(&block), used == weapon, "{element:?} {used}");
            }
        }
    }

    #[test]
    fn ring_hurts_on_the_ground_and_misses_a_jump() {
        for (jump, hurt) in [(false, true), (true, false)] {
            let mut w = World::new(Level::of(Place::Garden));
            w.join(0);
            let floor = w.level.floor_mut();
            let mut arena = crate::boss::Arena { prey: vec![], hazards: &mut floor.hazards, west: 0.0, east: 20.0 };
            arena.ring(Vec3::new(10.0, 0.0, 0.0), 8.0);
            w.level.enemies.clear();
            w.players[0].as_mut().unwrap().pos = Vec3::new(5.0, 0.5, 0.0);
            for _ in 0..90 {
                let near = w.level.floor_mut().hazards.iter().any(|h| h.kind == HazardKind::Ring && h.size > 3.0);
                w.step([Input { jump: jump && near, ..Default::default() }, Input::default()]);
            }
            assert_eq!(w.heroes[0].hp < 90.0, hurt);
        }
    }
}
