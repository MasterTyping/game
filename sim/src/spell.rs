//! 원소 스킬. 한 사람이 네 원소를 언제든 바꿔 쓰고, 같은 원소라도 1P와 2P가 다른 것을 한다.
//! 값과 까닭은 `docs/ELEMENTS.md`에 있다.

use glam::{Quat, Vec2, Vec3};

use crate::ball::BALL_RADIUS;
use crate::boss::HazardKind;
use crate::castle::Wind;
use crate::level::{Block, Level, Look, SwitchKind};
use crate::rpg::{self, ELEMENTS, Element, Event, Skill};
use crate::{AIM_COS, FLOOR_NORMAL_Y, Input, NOTICE_TICKS, RADIUS, World};

/// 다시 쓸 수 있을 때까지의 틱.
const WAIT: u32 = 42;
const OIL_WAIT: u32 = 30;
/// 듣지 않은 스킬은 금방 다시 써 볼 수 있다.
const FIZZLE_WAIT: u32 = 15;
/// 사라지기 전에 떨리는 틱.
pub const TREMBLE: u32 = 90;

pub const GUST_RANGE: f32 = 9.0;
/// 좌우 35도.
const GUST_COS: f32 = 0.819;
const GUST_SPEED: f32 = 20.0;
const GUST_RISE: f32 = 11.0;
const RECOIL: f32 = 14.0;
/// 날려진 사람의 스틱이 듣지 않는 틱.
const THROWN_TICKS: u32 = 26;
const GUST_DAMAGE: f32 = 8.0;

pub const WHIRL_RADIUS: f32 = 1.6;
pub const WHIRL_HEIGHT: f32 = 4.5;
const WHIRL_TICKS: [u32; 2] = [540, 360];
const PULL_RANGE: f32 = 8.0;
const PULL_SPEED: f32 = 4.0;
/// 이보다 빠르면 상자가 날아가는 것으로 보아 적을 친다.
const CRATE_PULL: f32 = 3.0;

pub const PILLAR_HALF: Vec3 = Vec3::new(1.1, 1.5, 1.1);
const PILLAR_RISE: f32 = 0.2;
const PILLAR_TICKS: [u32; 2] = [900, 600];
/// 발판을 보고 쓰면 정확히 그 위에 솟는다.
const PLATE_HELP: f32 = 6.0;

const VINE_RANGE: f32 = 18.0;
const VINE_HALF: Vec2 = Vec2::new(0.175, 1.2);
/// 틱마다 자라는 길이.
const VINE_GROW: f32 = 0.5;
const VINE_TICKS: [u32; 2] = [720, 480];
/// 이보다 가파르면 딛고 설 수 없다.
const VINE_SLOPE: f32 = 0.7;

const JET_RANGE: f32 = 13.0;
const JET_REACH: f32 = 1.0;
const JET_BEAT: u32 = 20;
const JET_DAMAGE: f32 = 5.0;
/// 보스에게는 약하다. 누르고만 있어도 이기면 짝지을 까닭이 없다.
const BOSS_JET: f32 = 1.5;
const BOSS_EMBER: f32 = 6.0;
/// 물받이가 다 차는 값. 뿌리는 동안 틱마다 2씩 차고, 그치면 1씩 샌다.
pub const BASIN: u32 = 180;

const FROST_RANGE: f32 = 14.0;
const FROST_TICKS: [u32; 2] = [480, 300];
const FROST_DAMAGE: f32 = 6.0;

const OIL_RANGE: f32 = 9.0;
const OIL_THROW: f32 = 5.0;
const OIL_MOST: usize = 3;
const OIL_TICKS: u32 = 1800;
/// 던진 기름이 닿기까지의 틱.
pub const OIL_FLIGHT: u32 = 18;
pub const OIL_RADIUS: f32 = 1.6;

const EMBER_RANGE: f32 = 16.0;
const EMBER_DAMAGE: f32 = 14.0;
const BLAST_RADIUS: f32 = 3.5;
const BLAST_RISE: f32 = 12.0;
const BLAST_DAMAGE: f32 = 40.0;
/// 불이 옆의 기름으로 옮겨 붙는 거리와 틱.
const FUSE_REACH: f32 = 5.0;
const FUSE_TICKS: u32 = 12;

/// 웅덩이가 다 차거나 빠지는 빠르기.
const POOL_SPEED: f32 = 1.0 / 90.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Spell {
    Gust,
    Whirl,
    Pillar,
    Vine,
    Jet,
    Frost,
    Oil,
    Ember,
}

impl Spell {
    /// `player`(0은 1P)가 이 원소로 쓰는 스킬.
    pub fn of(element: Element, player: usize) -> Self {
        let pair = match element {
            Element::Wind => [Spell::Gust, Spell::Whirl],
            Element::Earth => [Spell::Pillar, Spell::Vine],
            Element::Water => [Spell::Jet, Spell::Frost],
            Element::Fire => [Spell::Oil, Spell::Ember],
        };
        pair[player]
    }

    pub fn element(self) -> Element {
        match self {
            Spell::Gust | Spell::Whirl => Element::Wind,
            Spell::Pillar | Spell::Vine => Element::Earth,
            Spell::Jet | Spell::Frost => Element::Water,
            Spell::Oil | Spell::Ember => Element::Fire,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Spell::Gust => "돌풍",
            Spell::Whirl => "회오리",
            Spell::Pillar => "돌기둥",
            Spell::Vine => "덩굴 다리",
            Spell::Jet => "물줄기",
            Spell::Frost => "얼리기",
            Spell::Oil => "기름",
            Spell::Ember => "불씨",
        }
    }
}

/// 언 동안 제 시계만 멈춘다. 녹으면 멈춘 데서 이어 간다.
#[derive(Clone, Copy, Default, Debug)]
pub struct Frost {
    from: u32,
    until: u32,
    /// 지금까지 얼어 있던 틱.
    lag: u32,
    /// 층의 장치가 시계를 쥐고 있다. 얼리기의 표적이 되지 않는다.
    pub driven: bool,
}

impl Frost {
    /// 이번 틱에 시계를 멈춘다. 틱마다 부르는 동안 기계는 그 자리에 서 있다.
    pub fn halt(&mut self) {
        (self.lag, self.driven) = (self.lag + 1, true);
    }

    pub(crate) fn clock(&self, tick: u32) -> u32 {
        tick.saturating_sub(self.lag + tick.saturating_sub(self.from).min(self.until - self.from))
    }

    pub fn holds(&self, tick: u32) -> bool {
        (self.from..self.until).contains(&tick)
    }

    /// 녹기까지 남은 틱.
    pub fn left(&self, tick: u32) -> u32 {
        if self.holds(tick) { self.until - tick } else { 0 }
    }

    pub(crate) fn freeze(&mut self, now: u32, ticks: u32) {
        self.lag += now.saturating_sub(self.from).min(self.until - self.from);
        (self.from, self.until) = (now, now + ticks);
    }
}

/// 채우고 얼려서 건너는 웅덩이.
#[derive(Clone, Debug)]
pub struct Pool {
    pub(crate) block: usize,
    /// 다 찼을 때 수면의 가운데.
    pub top: Vec3,
    pub wide: Vec2,
    pub deep: f32,
    pub group: Option<usize>,
    /// 0은 마름, 1은 다 참.
    pub level: f32,
    /// 얼어 있는 틱의 끝.
    pub until: u32,
}

impl Pool {
    pub fn frozen(&self, tick: u32) -> bool {
        self.until > tick
    }

    pub(crate) fn full(&self) -> bool {
        self.level >= 0.9
    }
}

/// 돌기둥이나 덩굴 다리. 둘 다 하나씩만 있다.
#[derive(Clone, Debug)]
pub struct Raised {
    /// 밑동. 덩굴은 걸기 시작한 자리다.
    pub foot: Vec3,
    /// 꼭대기의 가운데. 덩굴은 닿는 자리다.
    pub tip: Vec3,
    pub born: u32,
    pub until: u32,
}

#[derive(Clone, Debug)]
pub struct Whirl {
    pub wind: Wind,
    pub born: u32,
    pub until: u32,
}

#[derive(Clone, Debug)]
pub struct Oil {
    pub from: Vec3,
    pub at: Vec3,
    pub normal: Vec3,
    pub born: u32,
    pub until: u32,
    /// 터질 틱.
    pub fuse: Option<u32>,
}

/// 곧바로 닿는 스킬이 지나간 자리. 그림에만 쓴다.
#[derive(Clone, Copy, Debug)]
pub struct Trail {
    pub spell: Spell,
    pub from: Vec3,
    pub to: Vec3,
    pub tick: u32,
}

impl Trail {
    pub const TICKS: u32 = 24;
    /// 던진 불씨가 닿는 틱.
    pub const LANDS: u32 = 9;
}

#[derive(Clone, Default, Debug)]
pub struct Spells {
    pub pillar: Option<Raised>,
    pub vine: Option<Raised>,
    /// 젖은 회오리를 얼린 기둥. 돌기둥처럼 딛고 막는다.
    pub ice: Option<Raised>,
    pub whirl: Option<Whirl>,
    pub oils: Vec<Oil>,
    pub trails: Vec<Trail>,
    /// 한 번 만든 상자를 다시 쓴다. 층의 배치에 넣으면 저장한 층의 도장이 달라진다.
    pillar_block: Option<usize>,
    vine_block: Option<usize>,
    ice_block: Option<usize>,
}

impl Spells {
    /// 세워 둔 기둥들의 자리와 반지름. 바람과 공을 막는다.
    pub(crate) fn columns(&self) -> impl Iterator<Item = (Vec3, f32)> {
        self.pillar.iter().chain(&self.ice).map(|p| (p.foot, PILLAR_HALF.x))
    }

    /// 딛고 있던 땅이 무너지면 만든 것도 함께 사라진다.
    pub(crate) fn crumble(&mut self) {
        [&mut self.pillar, &mut self.ice, &mut self.vine].into_iter().flatten().for_each(|r| r.until = 0);
        self.whirl = None;
        self.oils.clear();
    }

    pub(crate) fn whirls(&self, p: Vec3) -> bool {
        self.whirl.as_ref().is_some_and(|w| w.wind.lifts(p))
    }

    /// 회오리가 `p`의 물건을 끄는 쪽과, 이미 가운데에 붙들렸는지.
    pub(crate) fn pull(&self, p: Vec3) -> Option<(Vec3, bool)> {
        let to = self.whirl.as_ref()?.wind.pos - p;
        let flat = to.with_y(0.0);
        (flat.length() < PULL_RANGE && to.y.abs() < 2.5).then(|| (flat.clamp_length_max(1.0) * PULL_SPEED, flat.length() < WHIRL_RADIUS))
    }
}

/// 스킬이 겨누는 것. 번호는 저마다의 목록에서의 자리다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mark {
    Enemy(usize),
    Boss,
    Switch(usize),
    /// 봉인이나 금 간 벽.
    Block(usize),
    Sprout(usize),
    Mover(usize),
    Blade(usize),
    Drop(usize),
    Pool(usize),
    Oil(usize),
    /// 보스가 부른 회오리.
    Twister(usize),
    Anchor(usize),
    /// 덩굴이 붙는 돌기둥의 꼭대기.
    Post,
}

impl Block {
    /// `p`에서 가장 가까운 겉면의 점.
    pub(crate) fn nearest(&self, p: Vec3) -> Vec3 {
        let local = self.rot.inverse() * (p - self.center);
        self.center + self.rot * local.clamp(-self.half, self.half)
    }
}

impl Level {
    /// 사람이나 덩굴이 `from`에서 `to`까지 막히지 않고 가는지. 방울과 달리 막도 지나지 못한다.
    fn open_way(&self, from: Vec3, to: Vec3) -> bool {
        let solid = |b: &&Block| b.solid() && !b.look.fleeting() && !matches!(b.look, Look::Ball(_));
        !self.blocks.iter().filter(solid).any(|b| b.ray(from, to - from).is_some_and(|(t, _)| t < 1.0))
    }

    /// `foot`에 돌기둥이 솟고 그 위에 사람이 설 자리가 있는지. 움직이는 것이 지나는 자리도 비운다.
    fn room_for_pillar(&self, foot: Vec3) -> bool {
        let fixed = |b: &&Block| b.solid() && !b.look.fleeting() && !matches!(b.look, Look::Ball(_));
        let spots = [-0.55, 0.55].into_iter().flat_map(|x| [-0.55, 0.55].map(|z| (x, z))).flat_map(|(x, z)| [0.65, 1.5, 2.5, 3.45].map(|y| foot + Vec3::new(x, y, z)));
        if spots.into_iter().any(|at| self.blocks.iter().filter(fixed).any(|b| b.overlap(at, 0.5).is_some())) {
            return false;
        }
        if self.sweeps(foot + Vec3::new(-PILLAR_HALF.x, 0.1, -PILLAR_HALF.z), foot + Vec3::new(PILLAR_HALF.x, 4.0, PILLAR_HALF.z)) {
            return false;
        }
        let floor = self.floor.as_ref();
        let movers = floor.iter().flat_map(|f| &f.movers).map(|m| match &m.arm {
            Some(a) => (m.block, a.pivot - Vec3::splat(a.long), a.pivot + Vec3::splat(a.long).with_y(0.0)),
            None => (m.block, m.from.min(m.to), m.from.max(m.to)),
        });
        let gates = self.gates.iter().filter(|g| !(g.latch && g.t >= 1.0)).map(|g| (g.block, g.closed.min(g.open), g.closed.max(g.open)));
        let sprouts = floor.iter().flat_map(|f| &f.sprouts).map(|s| (s.block, s.low.min(s.high), s.low.max(s.high)));
        let (low, high) = (foot + Vec3::new(-PILLAR_HALF.x, 0.1, -PILLAR_HALF.z), foot + Vec3::new(PILLAR_HALF.x, 4.0, PILLAR_HALF.z));
        !movers.chain(gates).chain(sprouts).any(|(block, from, to)| {
            let half = self.blocks[block].half;
            (from - half).cmplt(high).all() && (to + half).cmpgt(low).all()
        })
    }
}

impl World {
    /// `i`번 사람이 선 방에서 원소 스킬이 듣는지. 나머지 방의 퍼즐은 스킬 없이 만든 것이라 새로 만들 때까지 듣지 않는다.
    pub fn casts(&self, i: usize) -> bool {
        self.level.floor.as_ref().zip(self.players[i].as_ref()).is_some_and(|(f, p)| f.casts.contains(&f.room(p.pos)))
    }

    /// `i`번 사람이 지금 쓸 수 있는 원소. 고르는 차례다.
    pub fn elements(&self, i: usize) -> impl Iterator<Item = Element> {
        let only = self.level.floor.as_ref().and_then(|f| f.only);
        ELEMENTS.into_iter().filter(move |e| self.casts(i) && self.party.skills.contains(&e.skill()) && only.is_none_or(|o| o == *e))
    }

    /// 지금 고른 원소. 아직 배우지 않은 것을 가리키면 배운 것 가운데 첫째다.
    pub fn element(&self, i: usize) -> Option<Element> {
        let chosen = self.heroes[i].element;
        self.elements(i).find(|&e| e == chosen).or_else(|| self.elements(i).next())
    }

    pub fn spell(&self, i: usize) -> Option<Spell> {
        Some(Spell::of(self.element(i)?, i))
    }

    /// 혼자면 길고 둘이면 짧다.
    fn lasts(&self, ticks: [u32; 2]) -> u32 {
        self.tick + ticks[usize::from(!self.lone())]
    }

    /// 원소를 고르고 스킬을 쓴다. `before`는 지난 틱에 누르고 있던 것이다.
    pub(crate) fn step_cast(&mut self, i: usize, input: Input, before: Input) {
        if !self.casts(i) {
            return;
        }
        let mut locked = None;
        let was = self.element(i);
        if self.level.floor.as_ref().is_some_and(|f| f.only.is_some()) {
            // 한 원소만 쓰는 층에서는 고를 것이 없고, 다른 층에서 고른 것도 그대로 남는다.
        } else if let Some(pick) = input.pick.filter(|_| input.pick != before.pick) {
            if self.elements(i).any(|e| e == pick) { self.heroes[i].element = pick } else { locked = Some(pick.skill()) }
        } else if input.next && !before.next {
            let known: Vec<Element> = self.elements(i).collect();
            let now = known.iter().position(|&e| Some(e) == self.element(i));
            if let Some(now) = now {
                self.heroes[i].element = known[(now + 1) % known.len()];
            }
        }
        if self.element(i) != was {
            self.dress(i, was, 0);
            #[cfg(test)]
            if let Some(p) = self.players[i].as_mut().filter(|_| input.swift) {
                p.dress = None;
            }
        }
        let other = input.other && self.covers(i);
        let fresh = input.spell && !before.spell || other && !before.other;
        if let Some(element) = self.element(i) {
            let spell = Spell::of(element, if other { 1 - i } else { i });
            if spell == Spell::Jet {
                if input.spell || other {
                    self.spray(i);
                }
                if fresh && let Some(p) = &mut self.players[i] {
                    p.cast = Some((spell, self.tick));
                    let at = p.pos;
                    self.notify(Event::Cast(spell), at);
                }
            } else if fresh && self.players[i].as_ref().is_some_and(|p| p.active() && p.spell_wait == 0) {
                let done = self.cast(i, spell);
                let Some(p) = &mut self.players[i] else { return };
                p.spell_wait = match (done, spell) {
                    (false, _) => FIZZLE_WAIT,
                    (_, Spell::Oil) => OIL_WAIT,
                    _ => WAIT,
                };
                if done {
                    p.cast = Some((spell, self.tick));
                }
                let at = p.pos;
                self.notify(if done { Event::Cast(spell) } else { Event::Fizzle }, at);
            }
        } else if fresh {
            locked = Some(Skill::Wind);
        }
        if let Some(skill) = locked
            && let Some(p) = self.players[i].as_mut().filter(|p| p.refused == 0)
        {
            p.refused = NOTICE_TICKS;
            let at = p.pos;
            self.notify(Event::Locked(skill), at);
        }
    }

    /// 들을 자리가 아니면 `false`.
    fn cast(&mut self, i: usize, spell: Spell) -> bool {
        match spell {
            Spell::Gust => self.gust(i),
            Spell::Whirl => self.whirl(i),
            Spell::Pillar => self.pillar(i),
            Spell::Vine => self.vine(i),
            Spell::Jet => true,
            Spell::Frost => self.frost(i),
            Spell::Oil => self.oil(i),
            Spell::Ember => self.ember(i),
        }
    }

    /// 이 스킬이 지금 겨누는 것과 그 자리. 화면의 표시도 이것을 쓴다.
    pub fn mark(&self, i: usize, spell: Spell) -> Option<(Vec3, Mark)> {
        let p = self.players[i].as_ref().filter(|p| p.active())?;
        let from = p.pos;
        let level = &self.level;
        let floor = level.floor.as_ref()?;
        let spells = &floor.spells;
        let mut marks: Vec<(Vec3, Mark)> = vec![];
        let on = |g: Option<usize>| g.is_none_or(|g| level.group_on(g, self.tick));
        let switches = |kind| level.switches.iter().enumerate().filter(move |(_, s)| s.kind == kind && s.on_until != u32::MAX).map(|(n, s)| (s.pos, Mark::Switch(n)));
        let twisters = |wet: bool| floor.hazards.iter().enumerate().filter(move |(_, h)| h.kind == HazardKind::Twister && (h.reach <= 0.0) == wet).map(|(n, h)| (h.pos + Vec3::Y, Mark::Twister(n)));
        let blocks = |look| level.blocks.iter().enumerate().filter(move |(_, b)| b.look == look && b.half.y > 0.0).map(|(n, b)| (b.nearest(from), Mark::Block(n)));
        if matches!(spell, Spell::Jet | Spell::Frost | Spell::Ember) {
            marks.extend(level.enemies.iter().enumerate().filter(|(_, e)| e.alive && !(spell == Spell::Frost && e.frozen > self.tick)).map(|(n, e)| (e.pos, Mark::Enemy(n))));
            marks.extend(floor.fighting().map(|b| (b.pos, Mark::Boss)));
        }
        let range = match spell {
            Spell::Jet => {
                marks.extend(switches(SwitchKind::Basin));
                marks.extend(blocks(Look::Sealed(Element::Water)));
                marks.extend(floor.sprouts.iter().enumerate().map(|(n, s)| (level.blocks[s.block].nearest(from), Mark::Sprout(n))));
                marks.extend(twisters(false));
                JET_RANGE
            }
            Spell::Frost => {
                let fresh = |f: &Frost| !f.holds(self.tick) && !f.driven;
                marks.extend(floor.movers.iter().enumerate().filter(|(_, m)| on(m.group) && fresh(&m.frost)).map(|(n, m)| (level.blocks[m.block].nearest(from), Mark::Mover(n))));
                marks.extend(floor.blades.iter().enumerate().filter(|(_, b)| fresh(&b.frost) && b.lamp.is_none_or(|l| l.lit)).map(|(n, b)| (b.at(self.tick), Mark::Blade(n))));
                marks.extend(floor.drops.iter().enumerate().filter(|(_, d)| fresh(&d.frost)).filter_map(|(n, d)| Some((d.at(self.tick)?.0, Mark::Drop(n)))));
                let half = |p: &Pool| Vec3::new(p.wide.x / 2.0, 0.0, p.wide.y / 2.0);
                marks.extend(floor.pools.iter().enumerate().filter(|(_, p)| p.full() && !p.frozen(self.tick)).map(|(n, p)| (from.clamp(p.top - half(p), p.top + half(p)), Mark::Pool(n))));
                marks.extend(twisters(true));
                FROST_RANGE
            }
            Spell::Ember => {
                marks.extend(switches(SwitchKind::Brazier));
                marks.extend(blocks(Look::Sealed(Element::Fire)));
                marks.extend(spells.oils.iter().enumerate().filter(|(_, o)| o.fuse.is_none()).map(|(n, o)| (o.at, Mark::Oil(n))));
                EMBER_RANGE
            }
            Spell::Oil => {
                marks.extend(blocks(Look::Cracked));
                OIL_RANGE
            }
            Spell::Vine => {
                marks.extend(level.anchors.iter().enumerate().filter(|(_, a)| on(a.group)).map(|(n, a)| (a.pos, Mark::Anchor(n))));
                // 돌기둥에는 이쪽 가장자리에 걸친다.
                let post = spells.pillar.as_ref().filter(|p| self.tick - p.born > (PILLAR_HALF.y * 2.0 / PILLAR_RISE) as u32);
                marks.extend(post.map(|p| (p.tip + (from - p.tip).with_y(0.0).clamp_length_max(PILLAR_HALF.x - 0.3), Mark::Post)));
                let feet = from - Vec3::Y * RADIUS;
                marks.retain(|(at, _)| {
                    let to = *at - feet;
                    to.length() > 3.0 && to.y.abs() <= VINE_SLOPE * to.with_y(0.0).length() && level.open_way(from + Vec3::Y * 0.4, *at + Vec3::Y * 0.9)
                });
                VINE_RANGE
            }
            _ => return None,
        };
        let ahead = |to: Vec3| {
            let flat = to.with_y(0.0);
            if flat.length() < RADIUS { 1.0 } else { flat.normalize().dot(p.facing) }
        };
        let seen = |at: Vec3| spell == Spell::Vine || level.same_room(at, from);
        // 큰 보스가 뒤에 있어도 앞의 기름이나 회오리를 먼저 겨눈다.
        let cost = |m: &(Vec3, Mark)| (m.0 - from).length() * 0.3 - ahead(m.0 - from) * 60.0 + if m.1 == Mark::Boss { 12.0 } else { 0.0 };
        marks.into_iter().filter(|m| (m.0 - from).length() < range && ahead(m.0 - from) > AIM_COS && seen(m.0)).min_by(|a, b| cost(a).total_cmp(&cost(b)))
    }

    /// 앞쪽 바닥. 움직이는 것과 가시 이랑 위에는 아무것도 세울 수 없다.
    fn ahead<const N: usize>(&self, i: usize, reach: [f32; N]) -> Option<Vec3> {
        let p = self.players[i].as_ref().filter(|p| p.ground.is_some())?;
        reach.into_iter().find_map(|far| {
            let over = p.pos + p.facing * far + Vec3::Y * 0.4;
            let g = self.level.ground_below(over).filter(|_| self.level.open_way(p.pos, over))?;
            let at = over - Vec3::Y * g.dist;
            let still = matches!(g.look, Look::Floor | Look::Slope | Look::Prop | Look::Stage | Look::Goal);
            (still && g.dist < 2.0 && g.normal.y > FLOOR_NORMAL_Y && !self.level.afloat(at + Vec3::Y * RADIUS) && !self.level.snagged(at, 0.3)).then_some(at)
        })
    }

    /// 돌풍이나 폭발에 날린다. 옆에서 보는 곳에서는 그 면을 벗어나지 않는다.
    pub(crate) fn fling(&mut self, i: usize, vel: Vec3, kind: usize) {
        let Some(p) = self.players[i].as_mut().filter(|p| p.active() && !p.flung[kind] && p.stream.is_none()) else { return };
        let mut vel = vel;
        if let Some((dir, _)) = self.level.floor.as_ref().and_then(|f| f.plane(p.pos)) {
            vel -= dir * vel.dot(dir);
        }
        p.let_go();
        p.vel = vel;
        (p.ground, p.hook, p.dash, p.pounding) = (None, None, 0, false);
        (p.coyote, p.jump_rising) = (0, false);
        p.flung[kind] = true;
        p.thrown = THROWN_TICKS;
    }

    fn gust(&mut self, i: usize) -> bool {
        let Some(p) = &self.players[i] else { return false };
        let (from, dir) = (p.pos, p.facing);
        // 바람에 실린 사람의 돌풍은 물길을 타고 멀리 간다. 걷는 사람의 거리로는 스쳐 지나는 사이에 닿지 않는다.
        let reach = if p.stream.is_some() { GUST_RANGE * 2.0 } else { GUST_RANGE };
        let tick = self.tick;
        let level = &self.level;
        let blown = |at: Vec3| {
            let to = at - from;
            let flat = to.with_y(0.0);
            to.length() < reach && (flat.length() < 1.2 || flat.normalize().dot(dir) > GUST_COS) && level.same_room(at, from)
        };
        let friend = self.players[1 - i].as_ref().is_some_and(|f| f.active() && blown(f.pos));
        let lit = level.switches.iter().any(|s| s.kind == SwitchKind::Brazier && s.on_until >= tick && blown(s.pos));
        let turned = |s: &crate::level::Switch| s.on_until < tick.max(1) && (s.kind == SwitchKind::Vane || lit && s.kind == SwitchKind::Brazier);
        let struck: Vec<usize> = level.switches.iter().enumerate().filter(|(_, s)| turned(s) && blown(s.pos)).map(|(n, _)| n).collect();
        let hit: Vec<usize> = level.enemies.iter().enumerate().filter(|(_, e)| e.alive && blown(e.pos)).map(|(n, _)| n).collect();
        let balls: Vec<usize> = level.enemies.iter().enumerate().filter(|(_, e)| e.ball.is_some() && blown(e.pos)).map(|(n, _)| n).collect();
        let crates: Vec<usize> = level.crates.iter().enumerate().filter(|(_, c)| !c.held && blown(c.pos)).map(|(n, _)| n).collect();
        let seals: Vec<usize> = level.blocks.iter().enumerate().filter(|(_, b)| b.look == Look::Sealed(Element::Wind) && b.half.y > 0.0 && blown(b.nearest(from))).map(|(n, _)| n).collect();
        let thing = |at: Vec3| blown(at.with_y(from.y));
        let hazards: Vec<usize> = level.floor.iter().flat_map(|f| f.hazards.iter().enumerate()).filter(|(_, h)| thing(h.pos)).map(|(n, _)| n).collect();
        let bales: Vec<usize> = level.floor.iter().flat_map(|f| f.props.iter().enumerate()).filter(|(_, p)| thing(p.pos)).map(|(n, _)| n).collect();
        let boss = level.floor.as_ref().and_then(|f| f.fighting()).filter(|b| blown(b.pos - (b.pos - from).normalize_or_zero() * b.radius.min(b.pos.distance(from)))).map(|b| b.pos);

        if friend {
            self.fling(1 - i, dir * GUST_SPEED + Vec3::Y * GUST_RISE, 0);
        }
        // 떠 있을 때 불면 제 몸이 뒤로 밀린다.
        if self.level.floor.as_ref().is_some_and(|f| f.spells.whirls(from)) {
            self.fling(i, -dir * RECOIL + Vec3::Y * GUST_RISE, 0);
        }
        struck.into_iter().for_each(|n| self.hit_target(n));
        for n in balls {
            if let Some(ball) = &mut self.level.enemies[n].ball {
                (ball.roll, ball.bounces) = (Some(dir), 0);
            }
        }
        hit.into_iter().for_each(|n| self.strike(n, GUST_DAMAGE, true));
        crates.into_iter().for_each(|n| self.level.crates[n].vel = dir * 10.0 + Vec3::Y * 6.0);
        seals.into_iter().for_each(|n| self.unseal(n, 0));
        self.return_seeds(&hazards, &bales);
        if let Some(at) = boss {
            self.strike_boss(GUST_DAMAGE, Some(Element::Wind), at);
        }
        true
    }

    fn whirl(&mut self, i: usize) -> bool {
        let Some(at) = self.ahead(i, [2.5, 1.2, 0.0]) else { return false };
        let until = self.lasts(WHIRL_TICKS);
        let born = self.tick;
        let wind = Wind { pos: at, radius: WHIRL_RADIUS, height: WHIRL_HEIGHT, group: None, on: true, anyone: true };
        self.level.floor_mut().spells.whirl = Some(Whirl { wind, born, until });
        true
    }

    fn pillar(&mut self, i: usize) -> bool {
        let Some(p) = self.players[i].as_ref().filter(|p| p.ground.is_some()) else { return false };
        let (from, facing) = (p.pos, p.facing);
        // 발판을 보고 있으면 그 위에 솟는다. 막 너머의 발판도 된다.
        let plates = self.level.switches.iter().filter(|s| s.kind == SwitchKind::Plate).map(|s| s.pos).filter(|&at| {
            let to = at - from;
            let flat = to.with_y(0.0);
            flat.length() > PILLAR_HALF.x + RADIUS && flat.length() < PLATE_HELP && to.y.abs() < 1.5 && flat.normalize().dot(facing) > AIM_COS && self.level.same_room(at + Vec3::Y * 0.5, from)
        });
        let plate = plates.min_by(|a, b| a.distance(from).total_cmp(&b.distance(from)));
        let Some(foot) = plate.or_else(|| self.ahead(i, [2.6, 1.8])).filter(|&at| self.level.room_for_pillar(at)) else { return false };
        let (post, shape) = self.column(foot);
        self.level.floor_mut().spells.pillar = Some(post);
        let made = self.level.floor_mut().spells.pillar_block;
        self.level.floor_mut().spells.pillar_block = Some(self.lay(made, shape));
        true
    }

    /// `foot`에서 막 솟기 시작하는 기둥.
    fn column(&self, foot: Vec3) -> (Raised, Block) {
        let post = Raised { foot, tip: foot + Vec3::Y * PILLAR_HALF.y * 2.0, born: self.tick, until: self.lasts(PILLAR_TICKS) };
        (post, Block { center: foot - Vec3::Y * PILLAR_HALF.y, half: PILLAR_HALF, rot: Quat::IDENTITY, look: Look::Pillar(true) })
    }

    /// `foot`에 얼음 기둥을 세운다.
    pub(crate) fn raise_ice(&mut self, foot: Vec3) {
        let (post, shape) = self.column(foot);
        self.level.floor_mut().spells.ice = Some(post);
        let made = self.level.floor_mut().spells.ice_block;
        self.level.floor_mut().spells.ice_block = Some(self.lay(made, shape));
    }

    fn vine(&mut self, i: usize) -> bool {
        let Some(p) = self.players[i].as_ref().filter(|p| p.ground.is_some()) else { return false };
        let feet = p.pos - Vec3::Y * RADIUS;
        let Some((tip, _)) = self.mark(i, Spell::Vine) else { return false };
        let until = self.lasts(VINE_TICKS);
        let vine = Raised { foot: feet, tip, born: self.tick, until };
        let shape = deck(&vine, self.tick);
        self.level.floor_mut().spells.vine = Some(vine);
        let made = self.level.floor_mut().spells.vine_block;
        self.level.floor_mut().spells.vine_block = Some(self.lay(made, shape));
        true
    }

    /// 전에 쓰던 상자가 있으면 그 자리에 다시 놓는다.
    fn lay(&mut self, made: Option<usize>, shape: Block) -> usize {
        let at = made.unwrap_or(self.level.blocks.len());
        if made.is_some() { self.level.blocks[at] = shape } else { self.level.blocks.push(shape) }
        at
    }

    fn trail(&mut self, spell: Spell, from: Vec3, to: Vec3) {
        let tick = self.tick;
        self.level.floor_mut().spells.trails.push(Trail { spell, from, to, tick });
    }

    /// 겨눈 것이 없을 때 앞으로 곧게 가서 닿는 곳.
    fn straight(&self, from: Vec3, dir: Vec3, range: f32) -> Vec3 {
        let wall = |b: &&Block| b.solid() && !matches!(b.look, Look::Barrier | Look::Ball(_));
        let hit = self.level.blocks.iter().filter(wall).filter_map(|b| b.ray(from, dir)).map(|h| h.0).fold(range, f32::min);
        from + dir * hit
    }

    /// 물줄기를 뿜는 한 틱.
    fn spray(&mut self, i: usize) {
        let Some(p) = self.players[i].as_ref().filter(|p| p.active()) else { return };
        let from = p.pos;
        let mark = self.mark(i, Spell::Jet);
        let to = mark.map_or_else(|| self.straight(from, p.facing, JET_RANGE), |m| m.0);
        if let Some(p) = &mut self.players[i] {
            p.jet = Some(to);
        }
        let line = to - from;
        let near = |at: Vec3| at.distance(from + line * ((at - from).dot(line) / line.length_squared().max(0.01)).clamp(0.0, 1.0)) < JET_REACH;
        for n in 0..self.level.switches.len() {
            let s = &mut self.level.switches[n];
            if s.kind != SwitchKind::Basin || s.on_until == u32::MAX || !near(s.pos) {
                continue;
            }
            if s.on_until >= self.tick {
                // 켜진 뒤에도 뿌리고 있으면 새지 않는다.
                s.on_until = self.tick + s.hold.unwrap_or(0);
                continue;
            }
            s.fill += 3;
            if s.fill >= BASIN {
                self.hit_target(n);
            }
        }
        let beat = self.tick % JET_BEAT == 0;
        match mark {
            Some((_, Mark::Sprout(n))) => {
                let tick = self.tick;
                self.level.floor_mut().sprouts[n].wake(tick);
            }
            Some((_, Mark::Block(n))) => self.unseal(n, 0),
            Some((_, Mark::Twister(n))) => self.soak_twister(n),
            Some((_, Mark::Enemy(n))) if beat => self.strike(n, JET_DAMAGE, true),
            Some((at, Mark::Boss)) if beat => _ = self.strike_boss(BOSS_JET, Some(Element::Water), at),
            _ => {}
        }
    }

    fn frost(&mut self, i: usize) -> bool {
        let Some(p) = &self.players[i] else { return false };
        let (from, facing, tick) = (p.pos, p.facing, self.tick);
        let ticks = self.lasts(FROST_TICKS) - tick;
        let mark = self.mark(i, Spell::Frost);
        let to = mark.map_or_else(|| self.straight(from, facing, FROST_RANGE), |m| m.0);
        self.trail(Spell::Frost, from, to);
        let floor = self.level.floor_mut();
        match mark.map(|m| m.1) {
            Some(Mark::Mover(n)) => floor.movers[n].frost.freeze(tick, ticks),
            Some(Mark::Blade(n)) => floor.blades[n].frost.freeze(tick, ticks),
            Some(Mark::Drop(n)) => floor.drops[n].frost.freeze(tick, ticks),
            Some(Mark::Pool(n)) => floor.pools[n].until = tick + ticks,
            Some(Mark::Enemy(n)) => self.level.enemies[n].frozen = tick + ticks,
            Some(Mark::Twister(n)) => self.freeze_twister(n),
            Some(Mark::Boss) => _ = self.strike_boss(FROST_DAMAGE, Some(Element::Water), to),
            _ => {}
        }
        true
    }

    fn oil(&mut self, i: usize) -> bool {
        let Some(p) = &self.players[i] else { return false };
        let (from, facing) = (p.pos, p.facing);
        let (at, normal) = if let Some((at, Mark::Block(n))) = self.mark(i, Spell::Oil) {
            let out = self.level.blocks[n].overlap(from, f32::MAX).map_or(-facing, |o| o.0);
            (at, out)
        } else {
            let far = self.straight(from, facing, OIL_THROW);
            let over = far - facing * 0.3;
            let Some(g) = self.level.ground_below(over).filter(|g| g.dist < 12.0) else { return false };
            let at = over - Vec3::Y * g.dist;
            // 가시 이랑과 곧 사라질 것에는 묻지 않는다.
            if self.level.snagged(at, 0.3) || g.look.fleeting() || self.level.afloat(at + Vec3::Y * RADIUS) {
                return false;
            }
            (at, g.normal)
        };
        let born = self.tick;
        let oils = &mut self.level.floor_mut().spells.oils;
        if oils.len() >= OIL_MOST {
            oils.remove(0);
        }
        oils.push(Oil { from, at, normal, born, until: born + OIL_TICKS, fuse: None });
        true
    }

    fn ember(&mut self, i: usize) -> bool {
        let Some(p) = &self.players[i] else { return false };
        let (from, facing) = (p.pos, p.facing);
        let mark = self.mark(i, Spell::Ember);
        let to = mark.map_or_else(|| self.straight(from, facing, EMBER_RANGE), |m| m.0);
        self.trail(Spell::Ember, from, to);
        match mark.map(|m| m.1) {
            Some(Mark::Switch(n)) => self.hit_target(n),
            Some(Mark::Oil(n)) => {
                // 아직 날아가는 기름은 닿은 뒤에 터진다.
                let tick = self.tick;
                let oil = &mut self.level.floor_mut().spells.oils[n];
                oil.fuse = Some(tick.max(oil.born + OIL_FLIGHT) + 4);
            }
            Some(Mark::Block(n)) => self.unseal(n, Trail::LANDS),
            Some(Mark::Enemy(n)) => self.strike(n, EMBER_DAMAGE, true),
            Some(Mark::Boss) => _ = self.strike_boss(BOSS_EMBER, Some(Element::Fire), to),
            _ => {}
        }
        true
    }

    fn blast(&mut self, at: Vec3) {
        self.notify(Event::Blast, at);
        self.level.blocks.iter_mut().filter(|b| b.look == Look::Cracked && b.overlap(at, BLAST_RADIUS).is_some()).for_each(Block::remove);
        let near = |p: Vec3| p.distance(at) < BLAST_RADIUS;
        let lit: Vec<usize> = self.level.switches.iter().enumerate().filter(|(_, s)| s.kind == SwitchKind::Brazier && s.on_until < self.tick && near(s.pos)).map(|(n, _)| n).collect();
        lit.into_iter().for_each(|n| self.hit_target(n));
        for i in 0..2 {
            let Some(vel) = self.players[i].as_ref().filter(|p| near(p.pos)).map(|p| p.vel) else { continue };
            self.fling(i, vel.with_y(vel.y.max(BLAST_RISE)), 1);
            // 위로만 띄우므로 스틱은 그대로 듣는다.
            if let Some(p) = &mut self.players[i] {
                p.thrown = 0;
            }
        }
        for n in 0..self.level.enemies.len() {
            let e = &mut self.level.enemies[n];
            if !near(e.pos) {
                continue;
            }
            if let Some(ball) = &mut e.ball {
                ball.roll = (e.pos - at).with_y(0.0).try_normalize();
            }
            self.strike(n, rpg::SMASH, false);
        }
        for c in self.level.crates.iter_mut().filter(|c| !c.held && near(c.pos)) {
            c.vel = (c.pos - at).with_y(0.0).normalize_or_zero() * 6.0 + Vec3::Y * 8.0;
        }
        let boss = self.level.floor.as_ref().and_then(|f| f.fighting()).filter(|b| b.pos.distance(at) < BLAST_RADIUS + b.radius).map(|b| b.pos);
        if let Some(to) = boss {
            self.strike_boss(BLAST_DAMAGE, Some(Element::Fire), to);
        }
        self.burn_hay(at, BLAST_RADIUS);
        let tick = self.tick;
        for oil in self.level.floor_mut().spells.oils.iter_mut().filter(|o| o.fuse.is_none() && o.at.distance(at) < FUSE_REACH) {
            oil.fuse = Some(tick.max(oil.born + OIL_FLIGHT) + FUSE_TICKS);
        }
    }

    /// 만든 것을 키우고, 때가 지난 것을 치우고, 웅덩이와 물받이의 물을 옮긴다.
    pub(crate) fn step_spells(&mut self) {
        let tick = self.tick;
        for s in self.level.switches.iter_mut().filter(|s| s.kind == SwitchKind::Basin) {
            s.fill = s.fill.saturating_sub(1);
        }
        let Some(floor) = &mut self.level.floor else { return };
        let spells = &mut floor.spells;
        spells.trails.retain(|t| tick - t.tick < Trail::TICKS);
        spells.whirl = spells.whirl.take().filter(|w| w.until > tick);
        spells.oils.retain(|o| o.until > tick || o.fuse.is_some());
        let (due, left): (Vec<Oil>, Vec<Oil>) = std::mem::take(&mut spells.oils).into_iter().partition(|o| o.fuse.is_some_and(|f| f <= tick));
        spells.oils = left;
        let (pillar, ice, vine) = (spells.pillar.clone(), spells.ice.clone(), spells.vine.clone());
        let (post, icicle, bridge) = (spells.pillar_block, spells.ice_block, spells.vine_block);

        for pool in &mut floor.pools {
            let frozen = pool.frozen(tick);
            let block = &mut self.level.blocks[pool.block];
            let low = if frozen { 0.0 } else { 1000.0 };
            block.center.y = pool.top.y - block.half.y - low;
            if !frozen {
                let on = pool.group.is_none_or(|g| self.level.switches.iter().filter(|s| s.group == g).all(|s| s.on_until >= tick));
                pool.level = (pool.level + if on { POOL_SPEED } else { -POOL_SPEED }).clamp(0.0, 1.0);
            }
        }
        for (n, (block, p)) in [post.zip(pillar), icicle.zip(ice)].into_iter().enumerate().filter_map(|(n, p)| Some((n, p?))) {
            if p.until <= tick {
                self.level.blocks[block].remove();
                let spells = &mut self.level.floor_mut().spells;
                *[&mut spells.pillar, &mut spells.ice][n] = None;
            } else {
                let risen = ((tick - p.born) as f32 * PILLAR_RISE).min(PILLAR_HALF.y * 2.0);
                let to = p.foot + Vec3::Y * (risen - PILLAR_HALF.y);
                if self.level.blocks[block].center != to {
                    self.carry(block, to);
                }
                let shape = &self.level.blocks[block];
                let people = self.players.iter().flatten().map(|p| (p.pos, RADIUS - 0.02));
                let things = self.level.crates.iter().map(|c| (c.pos, 0.55)).chain(self.level.enemies.iter().filter(|e| e.ball.is_some()).map(|e| (e.pos, BALL_RADIUS - 0.02)));
                let inside = people.chain(things).any(|(at, radius)| shape.overlap(at, radius).is_some());
                self.level.blocks[block].look = Look::Pillar(inside || risen < PILLAR_HALF.y * 2.0);
            }
        }
        if let Some((block, v)) = bridge.zip(vine) {
            if v.until <= tick {
                self.level.blocks[block].remove();
                self.level.floor_mut().spells.vine = None;
            } else {
                self.level.blocks[block] = deck(&v, tick);
            }
        }
        if let Some(floor) = &self.level.floor {
            for c in self.level.crates.iter_mut().filter(|c| !c.held) {
                if let Some((way, _)) = floor.spells.pull(c.pos) {
                    c.vel = (way / PULL_SPEED * CRATE_PULL).with_y(c.vel.y);
                    c.idle = 0;
                }
            }
        }
        due.into_iter().for_each(|o| self.blast(o.at));
    }
}

/// `tick`까지 자란 덩굴 다리.
fn deck(v: &Raised, tick: u32) -> Block {
    let way = v.tip - v.foot;
    let dir = way.normalize();
    // 양 끝이 바닥에 조금 걸쳐야 틈에 빠지지 않는다.
    let long = ((tick - v.born + 1) as f32 * VINE_GROW).min(way.length() + 0.6);
    let rot = Quat::from_rotation_y(f32::atan2(-dir.z, dir.x)) * Quat::from_rotation_z(dir.y.asin());
    let half = Vec3::new(long / 2.0, VINE_HALF.x, VINE_HALF.y);
    Block { center: v.foot + dir * (long / 2.0 - 0.3) - rot * Vec3::Y * half.y, half, rot, look: Look::Vine }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::castle::{Blade, Drop, Place};
    use crate::level::EnemyKind;
    use crate::rooms::{bell, plate, slide};

    const SPELL: Input = Input { spell: true, ..Input::IDLE };
    const EAST: Input = Input { stick: Vec2::X, ..Input::IDLE };
    const ALL: [Skill; 4] = [Skill::Wind, Skill::Water, Skill::Earth, Skill::Fire];

    fn world(pits: &[[f32; 2]], players: usize, elements: [Element; 2]) -> World {
        let mut l = Level::shell(Place::Roof, &[-10.0, 90.0], pits, 88.0);
        l.floor_mut().tall = true;
        l.casting(0);
        let mut w = World::new(l);
        w.drain = false;
        w.party.skills = ALL.into();
        for i in 0..players {
            w.join(i);
            w.heroes[i].element = elements[i];
            put(&mut w, i, Vec3::new(-4.0, 0.0, i as f32 * 4.0));
        }
        w
    }

    fn put(w: &mut World, i: usize, feet: Vec3) {
        let p = w.players[i].as_mut().unwrap();
        (p.pos, p.prev_pos, p.vel, p.facing) = (feet + Vec3::Y * RADIUS, feet + Vec3::Y * RADIUS, Vec3::ZERO, Vec3::X);
        p.ground = Some(Vec3::Y);
    }

    fn pos(w: &World, i: usize) -> Vec3 {
        w.players[i].as_ref().unwrap().pos
    }

    fn run(w: &mut World, ticks: u32, inputs: [Input; 2]) {
        (0..ticks).for_each(|_| w.step(inputs));
    }

    fn cast(w: &mut World, i: usize) {
        let mut inputs = [Input::IDLE; 2];
        w.step(inputs);
        inputs[i] = SPELL;
        w.step(inputs);
    }

    fn spells(w: &World) -> &Spells {
        &w.level.floor.as_ref().unwrap().spells
    }

    #[test]
    fn elements_are_learned_then_swapped_freely() {
        let mut w = world(&[], 1, [Element::Wind; 2]);
        w.party.skills = vec![];
        cast(&mut w, 0);
        assert!(w.spell(0).is_none() && w.notices.iter().any(|n| n.event == Event::Locked(Skill::Wind)));
        w.party.skills = vec![Skill::Wind, Skill::Earth];
        let next = Input { next: true, swift: true, ..Input::IDLE };
        let mut seen = vec![];
        for _ in 0..3 {
            seen.push(w.spell(0).unwrap());
            run(&mut w, 1, [Input::IDLE; 2]);
            run(&mut w, 2, [next, Input::IDLE]);
        }
        assert_eq!(seen, [Spell::Gust, Spell::Pillar, Spell::Gust]);
        // 배우지 않은 것은 고를 수 없고, 같은 원소라도 2P는 다른 것을 쓴다.
        run(&mut w, 1, [Input { pick: Some(Element::Fire), ..Input::IDLE }, Input::IDLE]);
        assert_eq!(w.spell(0), Some(Spell::Pillar));
        w.join(1);
        w.heroes[1].element = Element::Earth;
        assert_eq!(w.spell(1), Some(Spell::Vine));
    }

    /// 원소를 바꾸면 변신이 끝날 때까지 아무 조작도 듣지 않고, 맞으면 끊긴다. 공중에서는 멈추지 않는다.
    #[test]
    fn changing_element_holds_the_body_still() {
        let all = Input { stick: Vec2::Y, jump: true, attack: true, dash: true, spell: true, pick: Some(Element::Water), ..Input::IDLE };
        // 원소의 옷은 옛 층에서만 갈아입는다.
        let dressed = || {
            let mut w = world(&[], 1, [Element::Wind; 2]);
            w.level.floor_mut().place = Place::Garden;
            w
        };
        let start = |ticks| {
            let mut w = dressed();
            run(&mut w, 30, [Input::IDLE; 2]);
            run(&mut w, 1, [Input { stick: Vec2::Y, jump: ticks > 0, pick: Some(Element::Fire), ..Input::IDLE }, Input::IDLE]);
            w
        };
        let mut w = start(0);
        w.step([all, Input::IDLE]);
        let at = w.players[0].as_ref().unwrap().pos;
        for t in 0..crate::MORPH_TICKS {
            let p = w.players[0].as_ref().unwrap();
            assert_eq!(p.morph, crate::MORPH_TICKS - t);
            assert!(p.pos.distance(at) < 0.01 && p.ground.is_some() && p.cast.is_none() && p.dash == 0, "{t}");
            assert!(w.shots.is_empty() && w.element(0) == Some(Element::Fire));
            w.step([all, Input::IDLE]);
        }
        run(&mut w, 10, [all, Input::IDLE]);
        assert!(w.players[0].as_ref().unwrap().pos.distance(at) > 0.1);

        let mut w = start(0);
        run(&mut w, 10, [Input::IDLE; 2]);
        w.hurt(0, at + Vec3::X);
        assert_eq!(w.players[0].as_ref().unwrap().morph, 0);

        // 돌진하다가 바꿔도 그 자리에 선다.
        let mut w = dressed();
        w.party.learn(Skill::Dash);
        run(&mut w, 30, [Input::IDLE; 2]);
        run(&mut w, 1, [Input { stick: Vec2::Y, dash: true, ..Input::IDLE }, Input::IDLE]);
        assert!(w.players[0].as_ref().unwrap().dash > 0);
        run(&mut w, 2, [Input { pick: Some(Element::Fire), ..Input::IDLE }, Input::IDLE]);
        let at = w.players[0].as_ref().unwrap().pos;
        run(&mut w, 20, [Input::IDLE; 2]);
        let p = w.players[0].as_ref().unwrap();
        assert!(p.morph > 0 && p.pos.distance(at) < 0.01, "{}", p.pos.distance(at));

        let mut w = start(1);
        run(&mut w, 5, [Input::IDLE; 2]);
        let p = w.players[0].as_ref().unwrap();
        assert!(p.ground.is_none() && p.morph == 0 && !p.dressing());
    }

    #[test]
    fn rooms_without_casting_ignore_spells() {
        let mut w = World::new(Level::of(Place::Belfry));
        w.party.skills = ALL.into();
        w.join(0);
        run(&mut w, 30, [Input::IDLE; 2]);
        cast(&mut w, 0);
        assert!(w.spell(0).is_none() && w.players[0].as_ref().unwrap().cast.is_none());
    }

    /// 층이 켠 방에서만 스킬이 듣고, 층의 장치가 시계를 쥔 기계는 얼리기의 표적이 되지 않는다.
    #[test]
    fn a_floor_chooses_its_casting_rooms_and_its_driven_machines() {
        let mut l = Level::of(Place::Belfry);
        l.casting(1);
        let [west, _] = l.floor_mut().span(1);
        let mut w = World::new(l);
        w.party.skills = ALL.into();
        w.join(0);
        assert!(!w.casts(0) && w.elements(0).next().is_none());
        w.players[0].as_mut().unwrap().pos.x = west + 3.0;
        assert!(w.casts(0) && w.elements(0).count() == ELEMENTS.len());

        let mut w = world(&[], 1, [Element::Water; 2]);
        put(&mut w, 0, Vec3::ZERO);
        w.level.mover(Vec3::new(4.0, 1.0, 0.0), Vec3::new(9.0, 1.0, 0.0), Vec2::splat(2.0), 4.0, 0.0);
        w.join(1);
        w.players[1].as_mut().unwrap().seat(Vec3::new(0.0, RADIUS, 1.5), Vec3::X);
        w.step([Input::IDLE; 2]);
        assert!(matches!(w.mark(1, Spell::Frost), Some((_, Mark::Mover(_)))));
        let at = w.level.blocks.last().unwrap().center;
        for _ in 0..90 {
            w.level.floor_mut().movers[0].frost.halt();
            w.step([Input::IDLE; 2]);
        }
        assert!(w.level.blocks.iter().any(|b| b.look == Look::Mover && b.center.distance(at) < 1e-4) && w.mark(1, Spell::Frost).is_none());
    }

    #[test]
    fn gust_throws_the_partner_once_per_flight() {
        let mut w = world(&[], 2, [Element::Wind; 2]);
        put(&mut w, 0, Vec3::ZERO);
        put(&mut w, 1, Vec3::new(3.0, 0.0, 0.0));
        cast(&mut w, 0);
        let (mut top, mut again) = (0f32, false);
        // 스틱을 거꾸로 기울여도 던져진 힘이 지워지지 않는다.
        for _ in 0..90 {
            w.step([Input::IDLE, Input { stick: Vec2::NEG_X, ..Input::IDLE }]);
            top = top.max(pos(&w, 1).y);
            if w.players[1].as_ref().unwrap().ground.is_some() {
                break;
            }
            if !again && pos(&w, 1).y < top - 0.5 {
                again = true;
                w.fling(1, Vec3::Y * 30.0, 0);
            }
        }
        println!("던져진 거리 {} 높이 {top}", pos(&w, 1).x - 3.0);
        assert!(again && (2.0..3.2).contains(&top) && pos(&w, 1).x > 10.0, "{} {top}", pos(&w, 1));
    }

    #[test]
    fn a_whirl_alone_does_not_climb_a_shaft() {
        for doubles in [false, true] {
            let mut w = world(&[], 1, [Element::Wind; 2]);
            if doubles {
                w.party.skills.push(Skill::DoubleJump);
            }
            put(&mut w, 0, Vec3::ZERO);
            run(&mut w, 1, [Input::IDLE; 2]);
            // 혼자면 짝의 스킬도 쓴다.
            run(&mut w, 1, [Input { other: true, ..Input::IDLE }, Input::IDLE]);
            let at = spells(&w).whirl.as_ref().unwrap().wind.pos;
            put(&mut w, 0, at);
            let (mut top, mut jump) = (0f32, true);
            for t in 0..200 {
                let up = w.players[0].as_ref().unwrap().vel.y;
                jump = t < 20 || pos(&w, 0).y > 6.0 && (jump || up < 1.0);
                w.step([Input { jump, ..Input::IDLE }, Input::IDLE]);
                top = top.max(pos(&w, 0).y - RADIUS);
            }
            println!("회오리 높이, 2단 점프 {doubles}: {top}");
            let most = if doubles { 9.6 } else { 6.6 };
            assert!((most - 1.8..most).contains(&top), "{top}");
        }
    }

    #[test]
    fn a_pillar_lifts_people_and_presses_plates() {
        let mut w = world(&[], 2, [Element::Earth; 2]);
        plate(&mut w.level, 7, Vec3::new(5.0, 0.0, 0.0), None);
        put(&mut w, 0, Vec3::ZERO);
        put(&mut w, 1, Vec3::new(5.0, 0.0, 0.0));
        cast(&mut w, 0);
        run(&mut w, 30, [Input::IDLE; 2]);
        assert!((pos(&w, 1).y - 3.0 - RADIUS).abs() < 0.05, "{}", pos(&w, 1));
        put(&mut w, 1, Vec3::new(20.0, 0.0, 0.0));
        run(&mut w, 60, [Input::IDLE; 2]);
        assert!(w.level.group_on(7, w.tick));
        // 다 솟은 뒤에는 옆으로도 막고, 때가 지나면 사라진다.
        run(&mut w, 90, [EAST, Input::IDLE]);
        assert!(pos(&w, 0).x < 4.0, "{}", pos(&w, 0));
        put(&mut w, 0, Vec3::new(30.0, 0.0, 0.0));
        run(&mut w, 600, [Input::IDLE; 2]);
        assert!(spells(&w).pillar.is_none() && !w.level.group_on(7, w.tick));
    }

    #[test]
    fn a_pillar_needs_room() {
        // 낮은 천장, 문이 내려올 자리, 가시 이랑
        let ceiling = |w: &mut World| _ = w.level.wall(Vec3::new(1.0, 3.5, -3.0), Vec3::new(5.0, 4.0, 3.0), Look::Prop);
        let gate = |w: &mut World| {
            let gate = w.level.wall(Vec3::new(2.0, 8.0, -2.0), Vec3::new(3.0, 12.0, 2.0), Look::Gate(9));
            w.level.switches.push(bell(9, Vec3::new(60.0, 1.0, 0.0), None));
            slide(&mut w.level, 9, gate, Vec3::NEG_Y * 8.0, true);
        };
        let bramble = |w: &mut World| w.level.bramble([1.0, 20.0], [-7.0, 7.0], 0.0);
        let nothing = |_: &mut World| {};
        let cases: [(&dyn Fn(&mut World), bool); 4] = [(&ceiling, false), (&gate, false), (&bramble, false), (&nothing, true)];
        for (n, (build, rises)) in cases.into_iter().enumerate() {
            let mut w = world(&[], 1, [Element::Earth; 2]);
            build(&mut w);
            put(&mut w, 0, Vec3::ZERO);
            cast(&mut w, 0);
            assert_eq!(spells(&w).pillar.is_some(), rises, "{n}");
            assert_eq!(w.notices.iter().any(|n| n.event == Event::Fizzle), !rises, "{n}");
        }
    }

    #[test]
    fn vines_bridge_gaps_and_pillars_are_stakes_too() {
        let mut w = world(&[[2.0, 14.0]], 2, [Element::Earth; 2]);
        w.level.anchor(Vec3::new(14.5, 0.0, 0.0), None);
        put(&mut w, 1, Vec3::new(1.0, 0.0, 0.0));
        cast(&mut w, 1);
        // 만들자마자 뛰어도 자라는 다리를 따라 건넌다.
        let mut low = 9f32;
        for _ in 0..130 {
            w.step([Input::IDLE, EAST]);
            low = low.min(pos(&w, 1).y);
        }
        assert!(pos(&w, 1).x > 15.0 && low > RADIUS - 0.2, "{} {low}", pos(&w, 1));

        let mut w = world(&[], 2, [Element::Earth; 2]);
        put(&mut w, 0, Vec3::new(8.0, 0.0, 0.0));
        put(&mut w, 1, Vec3::ZERO);
        cast(&mut w, 0);
        run(&mut w, 30, [Input::IDLE; 2]);
        cast(&mut w, 1);
        let mut top = 0f32;
        for _ in 0..160 {
            w.step([Input::IDLE, EAST]);
            top = top.max(pos(&w, 1).y);
        }
        assert!(top > 3.0, "{top}");
    }

    #[test]
    fn a_steep_vine_is_climbed_from_a_standstill() {
        let mut w = world(&[], 2, [Element::Earth; 2]);
        let ledge = w.level.wall(Vec3::new(14.0, 8.0, -3.0), Vec3::new(24.0, 9.2, 3.0), Look::Prop);
        w.level.anchor(Vec3::new(13.95, 9.2, 0.0), None);
        put(&mut w, 1, Vec3::ZERO);
        cast(&mut w, 1);
        // 자란 뒤에 서서 출발해도 첫발에서 막히지 않는다.
        run(&mut w, 60, [Input::IDLE; 2]);
        run(&mut w, 200, [Input::IDLE, EAST]);
        assert!(w.level.blocks[ledge].holds(pos(&w, 1)), "{}", pos(&w, 1));
    }

    #[test]
    fn a_steep_bridge_is_walked_from_a_standstill() {
        // 건 사람과, 그 조금 뒤에 붙어 선 짝
        for back in [0.0, 0.3, 0.6, 1.0] {
            let mut w = world(&[], 2, [Element::Earth; 2]);
            w.level.wall(Vec3::new(14.0, 0.0, -7.0), Vec3::new(20.0, 9.0, 7.0), Look::Prop);
            w.level.anchor(Vec3::new(14.0, 9.0, 0.0), None);
            put(&mut w, 1, Vec3::ZERO);
            put(&mut w, 0, Vec3::X * -back);
            cast(&mut w, 1);
            let up = |w: &World, i: usize| pos(w, i).x > 14.0 && pos(w, i).y > 9.0;
            while !(up(&w, 0) && up(&w, 1)) {
                assert!(w.tick < 300, "{back} {} {}", pos(&w, 0), pos(&w, 1));
                let input = [0, 1].map(|i| if up(&w, i) { Input::IDLE } else { EAST });
                run(&mut w, 1, input);
            }
        }
    }

    #[test]
    fn temporary_floors_are_never_the_way_back() {
        let mut w = world(&[[2.0, 14.0]], 2, [Element::Earth; 2]);
        w.level.anchor(Vec3::new(14.5, 0.0, 0.0), None);
        put(&mut w, 1, Vec3::new(1.0, 0.0, 0.0));
        cast(&mut w, 1);
        run(&mut w, 65, [Input::IDLE, EAST]);
        let x = pos(&w, 1).x;
        assert!((4.0..12.0).contains(&x), "{x}");
        // 다리가 사라지면 떨어졌다가 단단한 땅으로 돌아온다.
        run(&mut w, 900, [Input::IDLE; 2]);
        let p = w.players[1].as_ref().unwrap();
        assert!(p.active() && p.ground.is_some() && p.pos.x < 2.5 && p.pos.y > 0.4, "{}", p.pos);
    }

    #[test]
    fn water_fills_a_basin_and_the_pool_freezes_into_floor() {
        let mut w = world(&[[4.0, 12.0]], 2, [Element::Water; 2]);
        w.level.switches.push(crate::level::Switch { kind: SwitchKind::Basin, ..bell(33, Vec3::new(8.0, 1.5, 0.0), Some(600)) });
        w.level.pool(Vec3::new(8.0, 0.0, 0.0), Vec2::new(8.0, 14.0), 2.0, Some(33));
        put(&mut w, 0, Vec3::new(1.0, 0.0, 0.0));
        put(&mut w, 1, Vec3::new(1.0, 0.0, 3.0));
        cast(&mut w, 1);
        assert!(!w.level.floor.as_ref().unwrap().pools[0].frozen(w.tick), "마른 웅덩이가 얼었다");
        run(&mut w, 100, [SPELL, Input::IDLE]);
        assert!(w.level.group_on(33, w.tick), "{}", w.level.switches[0].fill);
        run(&mut w, 100, [Input::IDLE; 2]);
        cast(&mut w, 1);
        run(&mut w, 110, [EAST; 2]);
        assert!([0, 1].iter().all(|&i| pos(&w, i).x > 12.0 && pos(&w, i).y > 0.4), "{} {}", pos(&w, 0), pos(&w, 1));
    }

    #[test]
    fn frost_stops_a_blade_and_it_goes_on_from_there() {
        let mut w = world(&[], 2, [Element::Water; 2]);
        let blade = Blade { from: Vec3::new(6.0, 0.9, -5.0), to: Vec3::new(6.0, 0.9, 5.0), period: 200, phase: 0.0, radius: 1.0, lamp: None, frost: Frost::default() };
        let drop = Drop { top: Vec3::new(40.0, 9.0, 0.0), floor: 0.0, period: 200, late: 0, lamp: false, when: None, on: true, frost: Frost::default() };
        w.level.floor_mut().blades.push(blade);
        w.level.floor_mut().drops.push(drop);
        put(&mut w, 1, Vec3::ZERO);
        run(&mut w, 40, [Input::IDLE; 2]);
        cast(&mut w, 1);
        let at = |w: &World| w.level.floor.as_ref().unwrap().blades[0].at(w.tick);
        let still = at(&w);
        assert!(w.level.floor.as_ref().unwrap().sharp(w.tick).all(|(p, _)| p != still));
        run(&mut w, 200, [Input::IDLE; 2]);
        assert_eq!(at(&w), still);
        let mut far = 0f32;
        for _ in 0..400 {
            let from = at(&w);
            w.step([Input::IDLE; 2]);
            far = far.max(from.distance(at(&w)));
        }
        assert!(at(&w) != still && far > 0.0 && far < 0.2, "{far}");
    }

    #[test]
    fn oil_and_ember_break_cracked_walls_for_good() {
        let mut w = world(&[], 2, [Element::Fire; 2]);
        let wall = w.level.wall(Vec3::new(6.0, 0.0, -7.0), Vec3::new(7.0, 5.0, 7.0), Look::Cracked);
        put(&mut w, 0, Vec3::ZERO);
        put(&mut w, 1, Vec3::new(-3.0, 0.0, 0.0));
        cast(&mut w, 1);
        run(&mut w, 60, [Input::IDLE; 2]);
        assert!(w.level.blocks[wall].half.y > 0.0, "불씨만으로 무너졌다");
        cast(&mut w, 0);
        run(&mut w, 60, [Input::IDLE; 2]);
        cast(&mut w, 1);
        run(&mut w, 30, [Input::IDLE; 2]);
        assert!(w.level.blocks[wall].half.y == 0.0 && w.level.opened() == [wall]);
    }

    #[test]
    fn gust_rolls_balls_and_a_whirl_catches_them() {
        let mut w = world(&[], 2, [Element::Wind; 2]);
        w.level.add_enemy(EnemyKind::Chaser, Vec3::new(4.0, BALL_RADIUS, 0.0), Vec3::Z);
        w.strike(0, rpg::SMASH, true);
        put(&mut w, 0, Vec3::ZERO);
        put(&mut w, 1, Vec3::new(20.0, 0.0, 0.0));
        cast(&mut w, 1);
        let to = spells(&w).whirl.as_ref().unwrap().wind.pos;
        cast(&mut w, 0);
        run(&mut w, 160, [Input::IDLE; 2]);
        let at = w.level.enemies[0].pos;
        assert!(w.level.enemies[0].ball.is_some() && (at - to).with_y(0.0).length() < WHIRL_RADIUS, "{at} {to}");
    }

    #[test]
    fn falling_from_a_pillar_still_meets_the_net() {
        // 그물은 10m 안에서 떨어진 사람만 받는다. 기둥의 3m가 더해져도 받아야 한다.
        let mut w = world(&[[6.0, 40.0]], 1, [Element::Earth; 2]);
        w.level.net([6.0, 40.0], [-7.0, 7.0], -8.5);
        put(&mut w, 0, Vec3::new(2.0, 0.0, 0.0));
        cast(&mut w, 0);
        run(&mut w, 30, [Input::IDLE; 2]);
        put(&mut w, 0, Vec3::new(4.6, 3.0, 0.0));
        run(&mut w, 5, [Input::IDLE; 2]);
        assert!(pos(&w, 0).y > 3.0);
        let mut low = 9f32;
        for _ in 0..120 {
            w.step([EAST, Input::IDLE]);
            low = low.min(pos(&w, 0).y);
        }
        assert!(low < 0.0 && low > -9.0, "{low}");
    }

    #[test]
    fn broken_walls_and_the_chosen_element_are_kept() {
        let mut w = World::new(Level::of(Place::Keep));
        Place::Keep.before().iter().for_each(|&p| w.party.clear(p));
        w.party.skills = ALL.into();
        w.join(0);
        w.heroes[0].element = Element::Fire;
        let saved = w.save();
        let mut again = World::new(Level::of(Place::Roof));
        assert!(again.restore(&saved));
        again.join(0);
        // 층이 한 원소만 쓰게 해도 고른 것은 잊지 않는다.
        again.level.floor_mut().only = None;
        assert_eq!(again.spell(0), Some(Spell::Oil));
    }
}
