//! 보스전의 공통 규칙. 공격 순서는 층마다 `clock.rs` 같은 파일의 `attack`이 정한다.

use glam::{Quat, Vec2, Vec3};

use crate::arena::{self, Shape, Stage};
use crate::castle::{Floor, Place};
use crate::level::SwitchKind;
use crate::rpg::{Element, Event, Skill};
use crate::story::Scene;
use crate::belfry::dial;
use crate::keep::duel;
use crate::{DT, Input, Player, RADIUS, Special, World, clock, crystal, garden, heart, throne};

/// 몸으로 부딪친 피해. 방울보다 세지만 한 번에 쓰러지지는 않는다.
const SMASH: f32 = 30.0;
/// 부딪친 사람이 다치지 않는 틱. 길면 계속 들이받기만 해도 이긴다.
const SMASH_GRACE: u32 = 35;
/// 약점을 맞히면 피해가 두 배다.
const WEAK: f32 = 2.0;
/// 둘이 싸우면 피해를 이만큼 나눈다. 싸우는 중에 들고 나도 맞는다.
const DUO: f32 = 1.8;
/// 나타난 뒤 첫 공격까지 숨을 고르는 틱.
const WAKE_TICKS: u32 = 90;
/// 지키는 중에 받는 피해의 비율. 0이 아니라서 장치를 풀지 못해도 언젠가는 이긴다.
const GUARDED: f32 = 0.25;
/// 단계가 바뀔 때 다치지 않는 틱.
pub(crate) const TURN_TICKS: u32 = 80;
/// 물건이 보스에게 날아가는 빠르기와, 맞은 보스가 비틀거리는 틱.
const FLING_SPEED: f32 = 22.0;
const FLING_DAZE: u32 = 70;
/// 한 번 건드린 물건을 다시 건드릴 때까지의 틱.
const PROP_REST: u32 = 12;
/// 붙들린 동안과 풀려난 직후 다치지 않는 틱. 피할 수 없는 때에 맞지 않게 한다. 깜박이면 붙들린 모습이 안 보이므로 몸이 보이는 값으로 둔다.
const HELD_GRACE: u32 = 26;
/// 보스가 모습을 바꿀 때 돌려받는 체력의 비율.
const BREATHER: f32 = 0.35;
/// 격추된 보스가 비틀거리는 틱.
const FALL_DAZE: u32 = 200;
/// 비틀거리는 보스가 땅에 떨어졌다고 알리는 `Event::Crash`의 크기. 던지는 것은 이보다 작다.
pub const SLAM: f32 = 1.5;
/// 한 틱에 이보다 많이(m) 내려오다 멎으면 떨어진 것이다.
const SINK: f32 = 0.08;
/// 단계의 첫 동작을 하기 전에 비틀거리는 틱.
const GET_UP: u32 = 40;
pub(crate) const REWARD: (u32, u32) = (120, 10);
const ROCK_HEIGHT: f32 = 14.0;
pub(crate) const ROCK_SPEED: f32 = 26.0;
/// 바닥을 훑는 고리는 이보다 높이 뛰면 피한다.
const RING_HEIGHT: f32 = 1.1;
/// 고리의 한가운데에서 안팎으로 맞는 폭.
pub const RING_WIDTH: f32 = 0.55;
pub const TWISTER_HEIGHT: f32 = 3.4;

#[derive(Clone, Debug)]
pub struct Boss {
    pub kind: Place,
    pub home: Vec3,
    pub pos: Vec3,
    pub prev_pos: Vec3,
    pub facing: Vec3,
    pub radius: f32,
    pub hp: f32,
    pub max: f32,
    pub awake: bool,
    /// 지금 하는 동작의 번호와 시작한 뒤의 틱. 뜻은 층마다 다르고 그림도 이것을 본다.
    pub act: u32,
    pub ticks: u32,
    /// 지금까지 바꾼 동작의 수.
    pub round: u32,
    /// 다치지 않는 남은 틱.
    pub shield: u32,
    /// 방금 맞은 뒤 남은 틱. 21보다 크면 하얗게 그린다.
    pub flash: u32,
    /// 체력이 줄며 거친 단계. 0부터 센다.
    pub phase: u32,
    /// 장치로 스스로를 지키는 중. 피해를 조금만 받는다.
    pub guard: bool,
    /// 비틀거리는 남은 틱. 움직이지 못하고 피해를 두 배로 받는다.
    pub dazed: u32,
    /// 사슬로 보스를 붙든 발판의 자리. 그림이 사슬을 잇는다.
    pub chain: Option<Vec3>,
    /// 이 단계에서 벌인 동작의 수. 다음에 할 것을 고른다.
    pub beat: u32,
    /// 지금 동작의 세기(1~3)와 겹친 동작들.
    pub level: u32,
    pub over: Vec<Layer>,
    /// 나는 동안 버티는 힘과 그 처음 값. 다 깎이면 떨어져 비틀거린다. 0이면 격추할 수 없다.
    pub grip: f32,
    pub grip_max: f32,
    /// 지금 동작이 노리는 자리. 그림이 미리 알린다.
    pub mark: Vec3,
    /// 이 단계의 새 동작을 보인 정도. 보이다가 끊기면 1이고, 다 보였거나 두 번 끊기면 2다. 너새와 당목은 2가 되어야 다음 단계로 넘어간다.
    pub shown: u32,
    /// 지금까지 그물을 던진 수. 겨눌 사람을 번갈아 고른다.
    pub nets: u32,
}

/// 보스마다 거치는 단계의 수. 성 전체로는 다섯 보스가 1부터 50까지 이어진다.
pub const STEPS: u32 = 10;

/// 한 번에 벌이는 동작과 세기(1~3). 첫째는 몸으로 하고 나머지는 무대에 겹친다.
pub(crate) type Beat = &'static [(u32, u32)];

/// 몸의 동작과 겹쳐 무대에서 벌어지는 동작.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Layer {
    pub act: u32,
    pub level: u32,
    pub ticks: u32,
}

/// 성 전체의 `n`번째 단계가 가져야 할 복잡도. 첫 보스의 마지막 단계가 10이고 N·log N으로 자란다.
#[cfg(test)]
pub(crate) fn goal(n: u32) -> f32 {
    (n as f32 * (n as f32).log10()).max(1.0)
}

/// 한 단계의 복잡도. 동작의 무게에 세기를 곱하고, 겹치는 만큼 더 친다.
#[cfg(test)]
pub(crate) fn score(beats: &[Beat], weight: fn(u32) -> f32) -> f32 {
    let beat = |b: &Beat| b.iter().map(|&(act, level)| weight(act) * level as f32).sum::<f32>() * (1.0 + 0.25 * (b.len() - 1) as f32);
    beats.iter().map(beat).sum()
}

/// 보스가 만든 물건. 무엇으로 건드리면 어떻게 되는지는 층마다 `touch`가 정한다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum PropKind {
    /// 팔랑의 건초 뭉치.
    Bale,
    /// 보스를 지키는 바람개비.
    Pinwheel,
    /// 째깍의 태엽 폭탄.
    Bomb,
    /// 밟고 있으면 사슬이 보스를 붙드는 발판.
    Plate,
    /// 바닥을 구르는 톱니.
    Gear,
    /// 반짝의 수정 기둥.
    Pillar,
    /// 보스를 지키는 거울.
    Mirror,
    /// 골렘의 가짜.
    Double,
    /// 사람을 붙드는 수정 덫.
    Bud,
    /// 도둑이 원소를 가둔 유리구슬.
    Orbit(Element),
}

#[derive(Clone, Debug)]
pub struct Prop {
    pub kind: PropKind,
    pub pos: Vec3,
    pub prev_pos: Vec3,
    pub vel: Vec3,
    pub size: f32,
    pub ticks: u32,
    /// 사라지는 틱.
    pub life: u32,
    /// 남은 내구. 뜻은 층이 정한다.
    pub hp: f32,
    /// 멈추거나 눌려 있는 남은 틱. 둘을 함께 멈추는 장치가 쓴다.
    pub down: u32,
    /// 보스에게 날아가는 중이면 부딪칠 때의 피해.
    pub flung: Option<f32>,
    /// 붙들고 있는 사람.
    pub holds: Option<usize>,
    /// 다시 건드릴 수 있을 때까지 남은 틱.
    rest: u32,
}

/// 물건을 건드린 방법.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Touch {
    /// 방울의 피해와 원소.
    Bubble(f32, Option<Element>),
    Pound,
    Dash,
    Roll,
    /// 갈고리로 날아와 부딪쳤다. `PropKind::hooks`인 것에만 걸 수 있다.
    Hook,
    /// 위에서 밟았다.
    Stomp,
    /// 그냥 닿아 있다. 매 틱 온다.
    Bump,
}

impl PropKind {
    /// 갈고리를 걸 수 있는지.
    pub fn hooks(self) -> bool {
        matches!(self, PropKind::Bomb | PropKind::Mirror)
    }

    /// 보스를 지키는지. 모두 함께 멈춰야 보호가 풀린다.
    pub fn guards(self) -> bool {
        matches!(self, PropKind::Pinwheel | PropKind::Mirror)
    }

    /// 걸어서는 지나갈 수 없는지.
    fn solid(self) -> bool {
        matches!(self, PropKind::Pillar | PropKind::Mirror)
    }
}

impl Prop {
    pub(crate) fn new(kind: PropKind, pos: Vec3, size: f32, hp: f32, life: u32) -> Self {
        Self { kind, pos, prev_pos: pos, vel: Vec3::ZERO, size, ticks: 0, life, hp, down: 0, flung: None, holds: None, rest: 0 }
    }

    /// 방울이 알아서 겨누는지.
    fn lures(&self) -> bool {
        match self.kind {
            PropKind::Mirror | PropKind::Pinwheel => self.down == 0,
            PropKind::Bomb | PropKind::Bale | PropKind::Gear | PropKind::Orbit(_) => self.flung.is_none(),
            PropKind::Double => self.hp > 0.0,
            PropKind::Bud => self.holds.is_some(),
            _ => false,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum HazardKind {
    /// 날아가는 공. 방울로 터뜨릴 수 있다.
    Orb,
    /// 바닥을 훑으며 커지는 고리. 뛰어서 피한다.
    Ring,
    /// 그림자로 자리를 알리고 떨어지는 것.
    Rock,
    /// `pos`에서 `way`까지 뻗은 빛줄기. `wait`틱 동안 가늘게 알린 뒤 다친다. 수정 기둥이 가로막는다.
    Beam,
    /// 바닥을 한쪽으로 쓸고 가는 곧은 물결. `pos`에서 양쪽으로 `way`만큼 뻗는다. 뛰어서 피한다.
    Wave,
    /// 떠도는 회오리. `wait`틱 동안 제자리에서 자란 뒤 `way`로 간다. 뛰어서는 넘지 못한다.
    Twister,
    /// `pos`를 가운데로 반쪽이 `size`인 네모난 바닥이 달아오르다가 `wait`틱 뒤에 탄다. 뛰어서 넘을 수 있다. `way`가 있으면 그쪽으로 `way`만큼 뻗은 60도 쪽이고 `size`는 비워 둔 가운데의 반지름이다.
    Flame,
}

/// 보스가 만든 위험한 것.
#[derive(Clone, Debug)]
pub struct Hazard {
    pub kind: HazardKind,
    pub pos: Vec3,
    pub prev_pos: Vec3,
    pub vel: Vec3,
    pub size: f32,
    /// 고리가 커지는 빠르기.
    pub grow: f32,
    pub ticks: u32,
    /// 사라지는 틱. 떨어지는 것은 떨어지기 시작하는 틱이다.
    pub life: u32,
    /// 빛줄기의 끝이나 물결의 반쪽, 초당 도는 각도, 다치기 시작하는 틱, 가로막히지 않은 비율. 회오리의 `reach`는 아직 마른 만큼이다.
    pub way: Vec3,
    pub turn: f32,
    pub wait: u32,
    pub reach: f32,
}

impl Hazard {
    /// 떨어지는 것이 바닥에서 떠 있는 높이.
    pub fn height(&self) -> f32 {
        ROCK_HEIGHT - self.ticks.saturating_sub(self.life) as f32 * DT * ROCK_SPEED
    }

    /// 떨어지는 것이 생겨서 바닥에 닿을 때까지 지난 몫(0~1). `t`는 두 틱 사이다.
    pub fn sunk(&self, t: f32) -> f32 {
        ((self.ticks as f32 + t) / (self.life as f32 + ROCK_HEIGHT / ROCK_SPEED / DT)).min(1.0)
    }

    /// 이번 틱에 바닥에 닿는다.
    pub(crate) fn lands(&self) -> bool {
        self.height() <= DT * ROCK_SPEED
    }

    /// 떨어진 자리에 남을 물건. 크기로 가려내고, 그림은 떨어질 때부터 이것을 보인다.
    pub fn seed(&self) -> Option<Prop> {
        let (kind, size, hp) = match self.size {
            _ if self.kind != HazardKind::Rock => return None,
            garden::LAST_SEED => (PropKind::Bale, garden::BALE, garden::BALE_HP),
            garden::nest::HEAP => (PropKind::Bale, garden::nest::STACK, garden::nest::STACK_HP),
            // 낱장은 깨질 뿐 남지 않는다. `land`가 `Bale`만 남긴다.
            garden::nest::TILE => (PropKind::Pinwheel, garden::nest::TILE, 1.0),
            clock::BOMB_SEED => (PropKind::Bomb, clock::BOMB, clock::BOMB_HP),
            crystal::SEED => (PropKind::Pillar, crystal::PILLAR, crystal::PILLAR_HP),
            size => {
                let (_, element) = heart::MARBLES.into_iter().find(|m| m.0 == size)?;
                (PropKind::Orbit(element), heart::MARBLE, heart::MARBLE_HP)
            }
        };
        // 다 자란 모습으로 떨어진다.
        Some(Prop { ticks: 60, ..Prop::new(kind, self.pos + Vec3::Y * size, size, hp, u32::MAX) })
    }

    pub(crate) fn touches(&self, p: Vec3) -> bool {
        let flat = (p - self.pos).with_y(0.0).length();
        // 한 층 아래에 있는 사람 위로는 지나간다.
        let low = |high: f32| (-2.0..high).contains(&(p.y - self.pos.y));
        match self.kind {
            HazardKind::Orb => p.distance(self.pos) < self.size + RADIUS,
            HazardKind::Ring => (flat - self.size).abs() < RING_WIDTH && low(RING_HEIGHT),
            HazardKind::Beam => self.ticks >= self.wait && self.gap(p).length() < self.size + RADIUS * 0.6,
            HazardKind::Wave => self.gap(p).with_y(0.0).length() < RING_WIDTH && low(RING_HEIGHT),
            HazardKind::Rock => flat < self.size + RADIUS * 0.6 && (p.y - self.pos.y - self.height()).abs() < self.size + RADIUS,
            HazardKind::Flame => self.ticks >= self.wait && self.tile(p) < RADIUS * 0.6 && p.y - self.pos.y < RING_HEIGHT,
            HazardKind::Twister => self.ticks >= self.wait && flat < self.size + RADIUS * 0.6 && p.y - self.pos.y < TWISTER_HEIGHT,
        }
    }

    /// 타는 바닥의 가장자리에서 `p`까지. 안에 있으면 0보다 작다.
    pub(crate) fn tile(&self, p: Vec3) -> f32 {
        let to = (p - self.pos).with_y(0.0);
        if self.way != Vec3::ZERO {
            // 쪽의 옆 모서리는 가운데 선에서 30도 벗어난 데다.
            let (long, far) = (self.way.length(), to.length());
            let along = to.dot(self.way) / long;
            let side = (to - self.way / long * along).length();
            return (side * 0.866 - along * 0.5).max(far - long).max(self.size - far);
        }
        to.x.abs().max(to.z.abs()) - self.size
    }

    /// 빛줄기나 물결의 가장 가까운 곳에서 `p`까지.
    pub(crate) fn gap(&self, p: Vec3) -> Vec3 {
        let (from, to) = match self.kind {
            HazardKind::Wave => (self.pos - self.way, self.pos + self.way),
            _ => (self.pos, self.pos + self.way * self.reach),
        };
        let along = to - from;
        p - from - along * ((p - from).dot(along) / along.length_squared().max(1e-6)).clamp(0.0, 1.0)
    }

    /// `p`에 닿기까지 남은 초. 멀어지는 중이면 `None`.
    pub(crate) fn soon(&self, p: Vec3) -> Option<f32> {
        let gap = self.gap(p).with_y(0.0);
        let speed = match self.kind {
            HazardKind::Beam => (Vec3::Y * self.turn).cross((p - self.pos).with_y(0.0)),
            _ => self.vel,
        };
        let closing = speed.dot(gap.normalize_or_zero());
        // 느린 빛줄기는 굵기만큼 먼저 닿는다.
        let wide = if self.kind == HazardKind::Beam { self.size + RADIUS * 0.6 } else { 0.0 };
        (closing > 0.1).then(|| (gap.length() - wide).max(0.0) / closing)
    }

    fn done(&self) -> bool {
        match self.kind {
            HazardKind::Rock => self.height() <= 0.0,
            _ => self.ticks >= self.life,
        }
    }
}

/// 보스가 공격을 고를 때 보는 것.
pub(crate) struct Arena<'a> {
    /// 싸우고 있는 사람들. 비어 있지 않다.
    pub prey: Vec<Vec3>,
    pub hazards: &'a mut Vec<Hazard>,
    pub props: &'a mut Vec<Prop>,
    /// 혼자 싸우는 중. 둘이 함께 하는 장치는 시간을 넉넉히 준다.
    pub solo: bool,
    /// 이번 틱에 땅에 선 사람들을 미는 속도(초당 미터).
    pub push: Vec3,
    /// 방의 서쪽과 동쪽 끝.
    pub west: f32,
    pub east: f32,
    /// 지금 있는 땅.
    pub stage: &'a Stage,
}

impl Arena<'_> {
    pub fn nearest(&self, from: Vec3) -> Vec3 {
        let mut prey = self.prey.iter().copied();
        let first = prey.next().unwrap_or(from);
        prey.fold(first, |best, p| if p.distance(from) < best.distance(from) { p } else { best })
    }

    /// 땅에 선 물건을 놓는다. `pos`는 물건의 가운데다.
    pub fn prop(&mut self, kind: PropKind, pos: Vec3, size: f32, hp: f32, life: u32) {
        self.props.push(Prop::new(kind, pos, size, hp, life));
    }

    /// 이번 틱에 떨어진 것을 물건으로 남긴다. `most`개가 넘으면 가장 오래된 것이 줄어들며 사라진다.
    pub fn land(&mut self, kind: PropKind, most: usize, life: u32) {
        let fallen: Vec<Prop> = self.hazards.iter().filter(|h| h.lands()).filter_map(Hazard::seed).filter(|p| p.kind == kind).collect();
        for p in fallen {
            if self.count(kind) >= most
                && let Some(old) = self.props.iter_mut().find(|p| p.kind == kind && p.flung.is_none())
            {
                old.life = old.life.min(old.ticks + 40);
            }
            self.prop(kind, p.pos, p.size, p.hp, life);
        }
    }

    /// 지키는 장치가 모두 멈춰 있으면 치우고 보스를 `ticks` 동안 비틀거리게 한다. 거울과 바람개비도 짝이 된다.
    pub fn unlock(&mut self, b: &mut Boss, ticks: u32) {
        if self.props.iter().all(|p| !p.kind.guards() || p.down > 0) {
            self.props.iter_mut().filter(|p| p.kind.guards()).for_each(|p| p.life = 0);
            b.daze(ticks);
        }
    }

    pub fn count(&self, kind: PropKind) -> usize {
        self.props.iter().filter(|p| p.kind == kind).count()
    }

    fn add(&mut self, kind: HazardKind, pos: Vec3, vel: Vec3, size: f32, grow: f32, life: u32) {
        self.hazards.push(Hazard { kind, pos, prev_pos: pos, vel, size, grow, ticks: 0, life, way: Vec3::ZERO, turn: 0.0, wait: 0, reach: 1.0 });
    }

    pub fn orb(&mut self, pos: Vec3, vel: Vec3, size: f32) {
        self.add(HazardKind::Orb, pos, vel, size, 0.0, 240);
    }

    /// `at`에서 초당 `speed`로 퍼지는 고리.
    pub fn ring(&mut self, at: Vec3, speed: f32) {
        self.add(HazardKind::Ring, at, Vec3::ZERO, 0.5, speed, (22.0 / speed * 60.0) as u32);
    }

    /// `at`에서 `way`까지 뻗어 `wait`틱 동안 알린 뒤 초당 `turn`만큼 돌다가 `life`틱에 사라진다.
    pub fn beam(&mut self, at: Vec3, way: Vec3, turn: f32, wait: u32, life: u32) {
        self.add(HazardKind::Beam, at, Vec3::ZERO, 0.3, 0.0, life);
        if let Some(h) = self.hazards.last_mut() {
            (h.way, h.turn, h.wait) = (way, turn, wait);
        }
    }

    /// `at`에서 양쪽으로 `half`만큼 뻗어 `vel`로 바닥을 쓸고 간다.
    pub fn wave(&mut self, at: Vec3, vel: Vec3, half: Vec3) {
        self.add(HazardKind::Wave, at.with_y(0.0), vel, RING_WIDTH, 0.0, (32.0 / vel.length().max(1.0) * 60.0) as u32);
        if let Some(h) = self.hazards.last_mut() {
            h.way = half;
        }
    }

    /// `at`에서 `wait`틱 동안 자란 뒤 `way`로 떠나는 회오리. 벽에서 돌아서는 것은 층이 정한다.
    pub fn twister(&mut self, at: Vec3, way: Vec3, wait: u32, life: u32) {
        self.add(HazardKind::Twister, at.with_y(0.0), Vec3::ZERO, 0.9, 0.0, life);
        if let Some(h) = self.hazards.last_mut() {
            (h.way, h.wait) = (way, wait);
        }
    }

    /// `at`을 가운데로 반쪽이 `half`인 바닥이 `wait`틱 뒤에 타기 시작해 `life`틱에 꺼진다.
    pub fn flame(&mut self, at: Vec3, half: f32, wait: u32, life: u32) {
        self.add(HazardKind::Flame, at.with_y(0.0), Vec3::ZERO, half, 0.0, life);
        if let Some(h) = self.hazards.last_mut() {
            h.wait = wait;
        }
    }

    /// `at`에서 `way`만큼 뻗은 60도 쪽이 `wait`틱 뒤에 타기 시작해 `life`틱에 꺼진다. 가운데의 `hole`은 비운다.
    pub fn sector(&mut self, at: Vec3, way: Vec3, hole: f32, wait: u32, life: u32) {
        self.flame(at, hole, wait, life);
        if let Some(h) = self.hazards.last_mut() {
            h.way = way;
        }
    }

    /// 싸우는 사람이 모두 지금 자리에 올라섰는지.
    pub fn gathered(&self) -> bool {
        self.prey.iter().all(|&p| p.y.abs() < 4.0 && self.stage.holds(p, 0.5))
    }

    /// `wait`틱 뒤 `at`에 떨어진다.
    pub fn rock(&mut self, at: Vec3, size: f32, wait: u32) {
        self.add(HazardKind::Rock, at.with_y(self.stage.land(at, 0.0).y), Vec3::ZERO, size, 0.0, wait);
    }
}

impl Boss {
    pub fn new(kind: Place, home: Vec3, radius: f32, hp: f32) -> Self {
        Self {
            kind,
            home,
            pos: home,
            prev_pos: home,
            facing: Vec3::NEG_X,
            radius,
            hp,
            max: hp,
            awake: false,
            act: 0,
            ticks: 0,
            round: 0,
            shield: 0,
            flash: 0,
            phase: 0,
            guard: false,
            dazed: 0,
            chain: None,
            beat: 0,
            level: 1,
            over: vec![],
            grip: 0.0,
            grip_max: 0.0,
            mark: home,
            shown: 0,
            nets: 0,
        }
    }

    /// 단계가 바뀌는 체력의 비율.
    pub fn turns(&self) -> &'static [f32] {
        &[0.9, 0.8, 0.7, 0.6, 0.5, 0.4, 0.3, 0.2, 0.1]
    }

    /// 단계의 새 동작을 다 보여야 다음 단계로 넘어가는 보스인지.
    fn shows(&self) -> bool {
        matches!(self.kind, Place::Roof | Place::Belfry)
    }

    /// 이번 단계에서 깎일 수 있는 데까지의 체력. 새 동작을 아직 보이지 않은 너새와 당목은 다음 단계의 몫까지 깎인다. 막아 두면 때려도 0만 뜬다.
    fn floor_hp(&self) -> f32 {
        let (turns, next) = (self.turns(), self.phase as usize);
        let next = if self.shows() && self.shown < 2 && next + 1 < turns.len() { next + 1 } else { next };
        turns.get(next).map_or(0.0, |t| self.max * t)
    }

    /// 크게 모습을 바꾸는 단계들. 이때는 숨을 고르고 무대를 치운다.
    pub fn changes(&self) -> &'static [u32] {
        match self.kind {
            Place::Garden | Place::Roof => &[5],
            // 마지막 토막은 층의 장치를 모두 섞는 마무리다.
            Place::Heart | Place::Throne | Place::Keep | Place::Steeple => &[3, 6, 8],
            _ => &[3, 6],
        }
    }

    /// 지금까지 크게 바꾼 모습의 수.
    pub fn form(&self) -> u32 {
        self.changes().iter().filter(|&&n| self.phase >= n).count() as u32
    }

    /// 성 전체에서 몇 번째 단계인지. 1부터 50까지다.
    pub fn rank(&self) -> u32 {
        let before = match self.kind {
            Place::Garden | Place::Roof => 0,
            Place::Clock | Place::Belfry => 1,
            Place::Crystal => 2,
            Place::Throne | Place::Steeple => 4,
            _ => 3,
        };
        before * STEPS + self.phase.min(STEPS - 1) + 1
    }

    /// 동작 사이에 숨을 고르는 틱. 뒤로 갈수록 짧다.
    pub(crate) fn pause(&self) -> u32 {
        80 - self.rank() * 5 / 4
    }

    /// 맞은 사람이 잃는 체력.
    pub fn harm(&self) -> f32 {
        match self.kind {
            Place::Garden | Place::Roof => 15.0,
            Place::Clock | Place::Belfry => 18.0,
            Place::Crystal => 20.0,
            Place::Throne | Place::Steeple => 24.0,
            _ => 22.0,
        }
    }

    /// 단계의 다음 동작을 겹친 것까지 함께 시작한다.
    pub(crate) fn begin(&mut self, beats: &[Beat]) {
        let beat = beats[self.beat as usize % beats.len()];
        self.beat += 1;
        self.act(beat[0].0);
        self.level = beat[0].1;
        self.over = beat[1..].iter().map(|&(act, level)| Layer { act, level, ticks: 0 }).collect();
    }

    /// 겹친 동작을 한 틱 보내고 돌려준다. 끝난 것은 층이 `over`에서 뺀다.
    pub(crate) fn layers(&mut self) -> Vec<Layer> {
        self.over.iter_mut().for_each(|l| l.ticks += 1);
        self.over.clone()
    }

    /// 날아올라 `grip`만큼 맞으면 떨어진다. 내려앉으면 0으로 부른다.
    pub(crate) fn fly(&mut self, grip: f32) {
        (self.grip, self.grip_max) = (grip, grip);
    }

    /// 하얗게 번쩍인다. 이어서 맞아도 1초에 세 번 넘게 번쩍이지 않는다. 눈이 예민한 사람에게 위험하다.
    fn flash(&mut self) {
        self.flash = if self.flash == 0 { 24 } else { self.flash };
    }

    /// 지키던 것이 무너져 `ticks` 동안 비틀거린다.
    pub(crate) fn daze(&mut self, ticks: u32) {
        (self.guard, self.dazed) = (false, self.dazed.max(ticks));
        self.fly(0.0);
        self.over.clear();
    }

    pub fn name(&self) -> &'static str {
        match self.kind {
            Place::Garden => "바람의 정령 팔랑",
            Place::Throne => "무지개 공주 아리",
            Place::Clock => "불꽃 시계 째깍",
            Place::Crystal => "수정 골렘 반짝",
            Place::Heart | Place::Hub | Place::Rooms | Place::Shop | Place::Well | Place::Glass | Place::Summit => "원소 방랑자 사락",
            Place::Roof => "지붕장이 너새",
            Place::Belfry => "종지기 당목",
            Place::Keep => "석공 그렝이",
            Place::Steeple => "등지기 볕뉘",
        }
    }

    pub fn weakness(&self) -> Element {
        match self.kind {
            Place::Throne | Place::Steeple => throne::weakness(self),
            Place::Garden | Place::Roof => Element::Water,
            Place::Clock | Place::Belfry => Element::Wind,
            Place::Crystal => Element::Fire,
            Place::Heart | Place::Hub | Place::Rooms | Place::Shop | Place::Well | Place::Glass | Place::Summit => heart::weakness(self),
            Place::Keep => duel::weakness(self),
        }
    }

    /// 무엇으로 맞혀도 약점인 때. 태엽이 풀려 어지러운 동안도 그렇다.
    pub fn open(&self) -> bool {
        !self.guard && (self.dazed > 0 || matches!(self.kind, Place::Clock | Place::Belfry) && self.act == clock::act::DIZZY)
    }

    /// 체력이 절반 아래면 공격이 빨라진다.
    pub fn rage(&self) -> bool {
        self.hp < self.max / 2.0
    }

    /// 다음 동작을 시작한다.
    pub(crate) fn act(&mut self, act: u32) {
        (self.act, self.ticks) = (act, 0);
        self.round += 1;
    }

    pub(crate) fn face(&mut self, at: Vec3) {
        self.facing = (at - self.pos).with_y(0.0).normalize_or(self.facing);
    }
}

/// 보스와 보스가 만든 것을 다른 좌표로 옮긴다. `at`은 자리를, `way`는 방향을 바꾼다.
fn shift(b: &mut Boss, floor: &mut Floor, at: impl Fn(Vec3) -> Vec3, way: impl Fn(Vec3) -> Vec3) {
    [&mut b.home, &mut b.pos, &mut b.prev_pos, &mut b.mark].into_iter().for_each(|p| *p = at(*p));
    b.facing = way(b.facing);
    for h in &mut floor.hazards {
        (h.pos, h.prev_pos, h.vel, h.way) = (at(h.pos), at(h.prev_pos), way(h.vel), way(h.way));
    }
    for p in &mut floor.props {
        (p.pos, p.prev_pos, p.vel) = (at(p.pos), at(p.prev_pos), way(p.vel));
    }
}

impl World {
    /// 확인용. 이 층의 능력을 모두 배운 채 보스의 방에서 시작한다. `phase`단계(0부터) 직전까지 깎아 둔다.
    pub fn face_boss(&mut self, phase: usize) {
        self.learn_floor();
        let Some(floor) = &mut self.level.floor else { return };
        let Some(boss) = &mut floor.boss else { return };
        if let Some(turn) = phase.checked_sub(1).and_then(|n| boss.turns().get(n)) {
            // 문턱보다 조금 위에 둬서 단계가 바뀌는 모습부터 보인다.
            boss.phase = phase as u32 - 1;
            boss.hp = boss.max * turn + 1.0;
        }
        let home = boss.home;
        let room = floor.room(home);
        floor.key = None;
        let west = floor.span(room)[0];
        if let Some(last) = floor.camps.last_mut().filter(|_| floor.stage.center.is_none()) {
            *last = Vec3::new(west + 1.5, 0.0, 2.0);
        }
        // 옮겨 다니는 무대에서는 그 단계의 자리에서 시작한다.
        if let Some((last, at)) = floor.camps.last_mut().zip(floor.stage.field(phase.max(1) as u32 - 1).filter(|_| phase > 0)) {
            *last = at.start();
            if let Some(boss) = floor.boss.as_mut().filter(|b| b.kind == Place::Keep) {
                duel::seat(boss, at);
            }
        }
        floor.camp = floor.camps.len().checked_sub(1);
    }

    /// 확인용. 이 층의 능력을 모두 배운 채 `room`번 방의 첫 이정표에서 시작한다. 이정표가 없는 방이면 `false`다.
    pub fn start_in(&mut self, room: usize) -> bool {
        self.learn_floor();
        let Some(floor) = &mut self.level.floor else { return false };
        if floor.place.remade() {
            // 그 방이나 뒤의 방에서 배우는 기술을 알고 시작하면 앞 방의 턱을 건너뛴다.
            let late = |skill: &Skill| self.level.switches.iter().any(|s| s.kind == SwitchKind::Orb(*skill) && floor.room(s.pos) >= room);
            self.party.skills.retain(|s| !late(s));
        }
        let camp = floor.camps.iter().position(|c| floor.room(*c) == room);
        floor.camp = camp.or(floor.camp);
        camp.is_some()
    }

    fn learn_floor(&mut self) {
        let place = self.place();
        if place == Place::Garden {
            // 빗장 안내가 나오지 않게 새 방을 끝낸 것으로 친다.
            self.party.clear(Place::Rooms);
        }
        for &skill in place.skills() {
            if !self.can(skill) {
                self.party.skills.push(skill);
            }
        }
    }

    pub(crate) fn step_boss(&mut self) {
        let solo = self.solo();
        let Some(floor) = &mut self.level.floor else { return };
        let Some(mut boss) = floor.boss.take() else { return };
        let room = floor.room(boss.home);
        let [west, east] = floor.span(room);
        let active = || self.players.iter().enumerate().filter_map(|(i, p)| Some((i, p.as_ref().filter(|p| p.active())?)));
        // 문에서 떨어진 다음에 시작한다. 시작한 뒤에는 문 앞도 안전하지 않다.
        let door = if boss.awake { 0.0 } else if boss.kind == Place::Belfry { crate::belfry::dial::WAKE } else if floor.stage.center.is_some() { 6.0 } else { 2.0 };
        let first = floor.stage.field(boss.phase).filter(|_| !boss.awake);
        // 옮겨 다니는 무대에서는 첫 자리에 올라서야 시작한다.
        let prey: Vec<Vec3> = active().map(|(_, p)| p.pos).filter(|&p| first.map_or(p.x > west + door && p.x < east, |f| f.holds(p))).collect();
        let mut woke = false;
        let mut touched = vec![];
        let mut smashed = false;
        let mut dived = false;
        let mut broke = false;
        let mut landed = false;
        let mut changed = false;
        let mut push = Vec3::ZERO;
        let mut cues = vec![];
        if boss.hp > 0.0 && !prey.is_empty() {
            if !boss.awake {
                woke = true;
                boss.awake = true;
                boss.shield = WAKE_TICKS;
            }
            let sinking = boss.prev_pos.y - boss.pos.y;
            boss.prev_pos = boss.pos;
            boss.shield = boss.shield.saturating_sub(1);
            boss.flash = boss.flash.saturating_sub(1);
            let below = boss.turns().iter().filter(|&&t| boss.hp <= boss.max * t).count() as u32;
            // 이들은 새 동작을 보이는 동안에도 깎이므로 두 단계의 몫이 깎였을 수 있다. 그래도 한 단계씩 간다.
            let below = if boss.shows() { below.min(boss.phase + 1) } else { below };
            // 새 동작이 한 번 끊긴 채 두 단계의 몫이 다 깎이면 되풀이하지 않는다.
            let ready = boss.shown > 1 || boss.shown > 0 && boss.hp <= boss.floor_hp();
            if below > boss.phase && (!boss.shows() || ready) {
                let form = boss.form();
                // 자리를 옮길 때도 앞의 것을 치운다.
                let moved = floor.stage.field(below).is_some_and(|f| !f.phases.contains(&boss.phase));
                (boss.phase, boss.beat, boss.shown) = (below, 0, 0);
                if boss.form() > form || moved {
                    // 앞에서 만든 것을 치우고 새로 시작한다.
                    (boss.guard, boss.dazed, boss.shield) = (false, 0, TURN_TICKS);
                    boss.fly(0.0);
                    boss.over.clear();
                    boss.act(0);
                    floor.hazards.clear();
                    floor.props.clear();
                    floor.spells.crumble();
                    floor.stage.phase = boss.phase;
                    changed = boss.form() > form;
                }
            }
            if boss.beat == 0 || boss.shows() && boss.shown < 2 && boss.hp <= boss.floor_hp() {
                // 단계의 새 동작을 보이기 전에는 오래 비틀거리지 않는다.
                boss.dazed = boss.dazed.min(GET_UP);
            }
            if boss.dazed == 1 {
                // 숨을 고르는 것부터 다시 해서 공격이 예고 없이 이어지지 않게 한다.
                boss.ticks = 0;
            }
            boss.dazed = boss.dazed.saturating_sub(1);
            // 옮겨 다니는 무대에서는 지금 자리의 가운데에서 잰 좌표로 싸운다.
            let field = floor.stage.field(boss.phase).map(|f| (f.mid, f.rot(), f.local(&floor.stage.posts)));
            let mut prey = prey;
            let (mut west, mut east) = (west, east);
            if let Some((mid, rot, stage)) = &field {
                boss.home = *mid + Vec3::Y * floor.stage.hover;
                let back = rot.inverse();
                prey.iter_mut().for_each(|p| *p = back * (*p - *mid));
                shift(&mut boss, floor, |p| back * (p - *mid), |v| back * v);
                (west, east) = match stage.plots[0].shape {
                    Shape::Round { radius, .. } | Shape::Arc { radius, .. } => (-radius, radius),
                    Shape::Box(half) => (-half.x, half.x),
                };
            }
            let stage = field.as_ref().map_or(&floor.stage, |f| &f.2);
            let mut arena = Arena { prey, hazards: &mut floor.hazards, props: &mut floor.props, solo, push: Vec3::ZERO, west, east, stage };
            if boss.dazed == 0 {
                boss.ticks += 1;
            }
            let dazed = boss.dazed;
            match boss.kind {
                // 비틀거리고 나면 하던 공격은 끝난다. 다시 하면 그 공격이 세운 장치를 되풀이해 부술 수 있다.
                Place::Throne | Place::Steeple if dazed > 0 => throne::slump(&mut boss, &mut arena),
                Place::Garden if dazed > 0 => garden::slump(&mut boss, &mut arena),
                Place::Clock if dazed > 0 => clock::slump(&mut boss, &mut arena),
                Place::Crystal if dazed > 0 => crystal::slump(&mut boss, &mut arena),
                Place::Heart | Place::Hub | Place::Rooms | Place::Shop if dazed > 0 => heart::slump(&mut boss),
                Place::Roof if dazed > 0 => garden::nest::slump(&mut boss, &mut arena),
                Place::Keep if dazed > 0 => duel::slump(&mut boss),
                Place::Belfry if dazed > 0 => dial::slump(&mut boss, &mut arena),
                Place::Throne => throne::attack(&mut boss, &mut arena, &throne::PHASES),
                Place::Steeple => crate::steeple::duel::attack(&mut boss, &mut arena),
                Place::Garden => garden::attack(&mut boss, &mut arena),
                Place::Clock => clock::attack(&mut boss, &mut arena),
                Place::Crystal => crystal::attack(&mut boss, &mut arena),
                Place::Heart | Place::Hub | Place::Rooms | Place::Shop | Place::Well | Place::Glass | Place::Summit => heart::attack(&mut boss, &mut arena),
                Place::Keep => duel::attack(&mut boss, &mut arena),
                Place::Roof => garden::nest::attack(&mut boss, &mut arena),
                Place::Belfry => dial::attack(&mut boss, &mut arena),
            }
            if boss.kind == Place::Garden {
                garden::hill::crash(&mut boss, &mut floor.spells);
            }
            broke = boss.dazed > dazed;
            push = arena.push;
            if boss.kind == Place::Roof {
                cues = garden::nest::cues(&boss, arena.props);
            }
            if let Some((mid, rot, _)) = &field {
                shift(&mut boss, floor, |p| *mid + *rot * p, |v| *rot * v);
            }
            landed = boss.dazed > 0 && sinking > SINK && boss.prev_pos.y - boss.pos.y <= SINK;
            if broke {
                boss.flash();
                // 종 기둥은 들이받혀도 박혀 내려가지 않는다. 당목이 거기에 매달려 있다.
                if boss.kind != Place::Belfry {
                    floor.stage.fell(boss.pos, boss.radius + 0.4);
                }
            }
            for (i, p) in active().filter(|(_, p)| p.pos.distance(boss.pos) < boss.radius + RADIUS) {
                if p.dash > 0 && p.special == Special::Glide {
                    continue;
                }
                // 돌풍에 던져진 사람은 몸으로 덮친다. 부딪쳐 튕기는 동안에는 다시 세지 않는다.
                let dive = p.flung[0] && p.ground.is_none() && p.stun == 0;
                dived |= dive;
                let ram = p.pounding || p.hook.is_some() || p.dash > 0 || dive;
                // 비틀거리는 보스나 떠다니는 도둑과 공주는 스쳐도 다치지 않는다. 둘은 빨라서 덮치거나 찍을 때만 위험하다.
                if !ram && (boss.dazed > 0 || boss.kind == Place::Heart && !heart::rams(&boss) || boss.kind == Place::Keep && !duel::rams(&boss) || matches!(boss.kind, Place::Throne | Place::Steeple) && !throne::rams(&boss)) {
                    continue;
                }
                smashed |= ram;
                touched.push((i, ram));
            }
        } else {
            boss.prev_pos = boss.pos;
            // 골렘이 멈추면 자리를 바꾸던 가짜도 멈춘다.
            floor.props.iter_mut().filter(|p| p.kind == PropKind::Double).for_each(|p| p.vel = Vec3::ZERO);
            // 방 밖에서 쏘아 이길 수 없게 한다.
            boss.shield = boss.shield.max(2);
        }
        let at = boss.pos;
        floor.boss = Some(boss);
        let (dir, speed) = (push.normalize_or_zero(), push.length());
        for p in self.players.iter_mut().flatten().filter(|p| speed > 0.0 && p.active() && p.ground.is_some() && p.pos.x > west && p.pos.x < east) {
            // 벽을 뚫지 않게 속도로 민다. 땅에서는 마찰이 크므로 매 틱 더하되 `push`보다 빨라지지 않는다.
            if p.pos.x > west + 1.0 && p.pos.x < east - 1.0 && !floor.stage.sheltered(p.pos, dir) && !floor.spells.columns().any(|c| arena::behind(c, p.pos, dir)) {
                p.vel += dir * (speed * DT * 8.0).min((speed - p.vel.dot(dir)).max(0.0));
            }
            // 바람에 등을 돌리지 않고, 버티면서도 겨눈 쪽을 쏠 수 있게 한다.
            p.facing = p.wish.normalize_or(-dir);
        }
        if broke {
            self.notify(Event::Broken, at + Vec3::Y);
        }
        for (event, at) in cues {
            self.notify(event, at);
        }
        if landed && let Some(g) = self.level.ground_below(at) {
            self.notify(Event::Crash(SLAM), at - Vec3::Y * g.dist);
        }
        if changed {
            // 긴 싸움이라 모습을 바꿀 때마다 숨을 돌리게 한다.
            for i in 0..2 {
                let Some(pos) = self.players[i].as_ref().filter(|p| p.active()).map(|p| p.pos) else { continue };
                let healed = self.heroes[i].heal(self.heroes[i].max_hp() * BREATHER);
                if healed >= 1.0 {
                    self.notify(Event::Heal(healed), pos);
                }
            }
        }
        if woke {
            if self.tell(Scene::Boss(self.place())) && self.place().remade() {
                self.meet();
            }
        }
        for (i, smash) in touched {
            if smash {
                self.knock(i, at);
                if let Some(p) = &mut self.players[i] {
                    p.invulnerable = SMASH_GRACE;
                }
            } else {
                self.hurt(i, at);
            }
        }
        if smashed {
            self.strike_boss(SMASH, None, at);
        }
        if dived {
            self.topple(at);
        }
        self.step_props();
        self.carry_things();
        self.lure_shots();
    }

    /// 보스가 만든 물건을 움직이고, 닿은 사람을 층의 `touch`에 넘긴다.
    fn step_props(&mut self) {
        let Some(floor) = self.level.floor.as_mut().filter(|f| !f.props.is_empty()) else { return };
        let Some(target) = floor.fighting().map(|b| (b.pos, b.radius)) else {
            floor.props.clear();
            return;
        };
        let mut hits = vec![];
        for prop in &mut floor.props {
            prop.prev_pos = prop.pos;
            prop.ticks += 1;
            prop.down = prop.down.saturating_sub(1);
            prop.rest = prop.rest.saturating_sub(1);
            if let Some(power) = prop.flung {
                prop.vel = (target.0 - prop.pos).normalize_or(Vec3::Y) * FLING_SPEED;
                if prop.pos.distance(target.0) < target.1 + prop.size {
                    hits.push((power, prop.pos));
                    prop.life = 0;
                }
            }
            prop.pos += prop.vel * DT;
        }
        floor.props.retain(|p| p.ticks < p.life);
        for q in &mut floor.props {
            let Some(i) = q.holds else { continue };
            // 나갔다가 다른 자리로 들어온 사람은 붙들지 않는다.
            let near = |p: &&mut Player| p.active() && (p.pos - q.pos).with_y(0.0).length() < q.size + 1.0;
            let Some(p) = self.players[i].as_mut().filter(near) else {
                // 너새의 그물은 사람이 지붕에서 떨어지면 빈 채로 손에 걷힌다.
                if garden::nest::net(q) { garden::nest::furl(q) } else { q.life = 0 }
                continue;
            };
            p.stun = p.stun.max(2);
            p.invulnerable = p.invulnerable.max(HELD_GRACE);
            // 너새의 그물은 사람을 끌고 가며 턱에서도 함께 내려간다. 수정 덫은 움직이지 않는다.
            (p.vel.x, p.vel.z) = (q.vel.x, q.vel.z);
            // 곁에 선 동료가 아니라 붙들린 사람을 감싼다. 너새의 그물은 튀지 않고 끌려오며 오므라든다.
            if garden::nest::net(q) {
                q.pos = q.prev_pos.move_towards(p.pos, 0.12);
            } else {
                q.pos = p.pos.with_y(q.pos.y);
                q.prev_pos = q.pos;
            }
        }
        for p in self.players.iter_mut().flatten().filter(|p| p.active() && p.dash == 0 && p.hook.is_none()) {
            for q in floor.props.iter().filter(|q| q.kind.solid() && q.flung.is_none()) {
                let to = p.pos - q.pos;
                // 기와 더미는 네모나서 건초보다 넓게 밀어낸다. 쓰러진 사람 위에 떨어져도 몸이 끼어 있지 않다.
                let tiles = q.size == garden::nest::STACK;
                let deep = q.size * if tiles { 0.9 } else { 0.6 } + RADIUS - to.with_y(0.0).length();
                if deep > 0.0 && to.y < q.size + RADIUS {
                    p.pos += to.with_y(0.0).normalize_or(-p.facing) * if tiles { deep.min(0.2) } else { deep };
                }
            }
        }
        let mut touches = vec![];
        for (i, p) in self.players.iter().enumerate() {
            let Some(p) = p.as_ref().filter(|p| p.active()) else { continue };
            let how = match () {
                _ if p.dash > 0 => Touch::Dash,
                _ if p.hook.is_some() => Touch::Hook,
                // 내려찍기는 땅에 닿을 때 둘레를 한꺼번에 친다.
                _ if p.pounding => continue,
                _ if p.rolling && p.speed() > crate::ROLL_KILL_SPEED => Touch::Roll,
                _ if p.vel.y < -1.0 => Touch::Stomp,
                _ => Touch::Bump,
            };
            let near = |q: &Prop| {
                let to = p.pos - q.pos;
                let how = if how == Touch::Stomp && to.y < 0.2 { Touch::Bump } else { how };
                (q.flung.is_none() && to.length() < q.size + RADIUS + 0.1 && (q.rest == 0 || how == Touch::Bump)).then_some(how)
            };
            touches.extend(floor.props.iter().enumerate().filter_map(|(n, q)| Some((n, near(q)?, i))));
        }
        for (power, at) in hits {
            let guard = self.level.floor.as_mut().and_then(|f| f.boss.as_mut()).map(|b| std::mem::take(&mut b.guard));
            self.strike_boss(power, None, at);
            if let Some(boss) = self.level.floor.as_mut().and_then(|f| f.boss.as_mut()).filter(|b| b.hp > 0.0) {
                // 날아온 물건은 지키는 것을 넘어 들어가지만 지키는 장치를 부수지는 않는다.
                boss.guard = guard.unwrap_or(false);
                boss.dazed = boss.dazed.max(FLING_DAZE);
            }
            self.notify(Event::Pop(1.2), at);
        }
        for (n, how, who) in touches {
            self.touch(n, how, who);
        }
        if let Some(floor) = &mut self.level.floor {
            floor.props.retain(|p| p.ticks < p.life);
        }
    }

    /// 물건 하나를 건드린다. 사라질 물건은 `life`를 0으로 만들어 번호가 밀리지 않는다.
    pub(crate) fn touch(&mut self, n: usize, how: Touch, who: usize) {
        let solo = self.solo();
        let Some(floor) = &mut self.level.floor else { return };
        let Some(mut boss) = floor.boss.take() else { return };
        let room = floor.room(boss.home);
        let [west, east] = floor.span(room);
        let Some(at) = floor.props.get(n).filter(|p| p.life > 0).map(|p| p.pos) else {
            floor.boss = Some(boss);
            return;
        };
        let before = (boss.guard, boss.dazed);
        let held = floor.props[n].holds.is_some();
        let prey = self.players.iter().flatten().filter(|p| p.active()).map(|p| p.pos).collect();
        let mut arena = Arena { prey, hazards: &mut floor.hazards, props: &mut floor.props, solo, push: Vec3::ZERO, west, east, stage: &floor.stage };
        let hurts = match boss.kind {
            Place::Throne | Place::Steeple => throne::touch(&mut boss, &mut arena, n, how, who),
            Place::Garden => garden::touch(&mut boss, &mut arena, n, how, who),
            Place::Clock | Place::Belfry => clock::touch(&mut boss, &mut arena, n, how, who),
            Place::Crystal => crystal::touch(&mut boss, &mut arena, n, how, who),
            Place::Heart | Place::Hub | Place::Rooms | Place::Shop | Place::Well | Place::Glass | Place::Summit => heart::touch(&mut boss, &mut arena, n, how, who),
            Place::Keep => duel::touch(&mut boss, &mut arena, n, how, who),
            Place::Roof => garden::nest::touch(&mut boss, &mut arena, n, how, who),
        };
        // 너새는 지키는 장치 없이 줄이 끊겨 넘어진다.
        let broke = (before.0 && !boss.guard || boss.kind == Place::Roof) && boss.dazed > before.1;
        let gone = arena.props[n].life == 0 || held && arena.props[n].holds.is_none();
        if how != Touch::Bump {
            arena.props[n].rest = PROP_REST;
        }
        let from = boss.pos;
        // 끊긴 줄과 튕기는 손이 먼저 보이게 너새는 번쩍이지 않는다.
        let snapped = boss.kind == Place::Roof;
        if broke && !snapped {
            boss.flash();
        }
        floor.boss = Some(boss);
        if broke {
            let (event, spot) = if snapped { (Event::Snapped, at) } else { (Event::Broken, from + Vec3::Y) };
            self.notify(event, spot);
        }
        if gone {
            self.notify(Event::Pop(1.0), at);
        }
        if hurts {
            self.hurt(who, at);
        }
    }

    /// `at`에서 땅을 내려찍어 둘레의 물건을 친다.
    pub(crate) fn pound_props(&mut self, at: Vec3, reach: f32, who: usize) {
        let props = self.level.floor.iter().flat_map(|f| &f.props).enumerate();
        let near: Vec<usize> = props.filter(|(_, p)| p.flung.is_none() && p.pos.distance(at) < reach + p.size).map(|(n, _)| n).collect();
        near.into_iter().for_each(|n| self.touch(n, Touch::Pound, who));
    }

    /// 방울이 물건에 맞았으면 `true`.
    pub(crate) fn shoot_prop(&mut self, at: Vec3, radius: f32, damage: f32, element: Option<Element>, who: usize) -> bool {
        // 발판과 아직 아무도 물지 않은 수정 덫은 방울이 지나간다.
        let open = |p: &Prop| p.kind == PropKind::Plate || p.kind == PropKind::Bud && p.holds.is_none();
        let hit = |p: &Prop| !open(p) && p.life > 0 && p.flung.is_none() && p.pos.distance(at) < p.size + radius;
        let Some(n) = self.level.floor.as_ref().and_then(|f| f.props.iter().position(hit)) else { return false };
        self.touch(n, Touch::Bubble(damage, element), who);
        true
    }

    /// 보스보다 물건을 더 똑바로 보고 불었으면 방울을 물건으로 돌린다. `aim`은 물건을 모른다.
    fn lure_shots(&mut self) {
        let Some(floor) = self.level.floor.as_ref().filter(|f| f.props.iter().any(Prop::lures)) else { return };
        let Some(boss) = floor.fighting() else { return };
        let mut turns = vec![];
        for (n, shot) in self.shots.iter().enumerate() {
            // 적을 따라가는 방울은 도중에 보스 쪽으로 휘므로 계속 바로잡는다.
            let (way, from) = match &self.players[shot.owner] {
                Some(p) if shot.ticks == 0 => (p.facing, self.aim(shot.owner, shot.pos, p.facing)),
                _ if shot.ticks > 0 && shot.bubble.homing > 0.0 => (shot.vel.normalize_or_zero(), shot.vel.normalize_or_zero()),
                _ => continue,
            };
            let ahead = |at: Vec3| (at - shot.pos).with_y(0.0).normalize_or_zero().dot(way);
            let near = floor.props.iter().filter(|p| p.lures()).map(|p| p.pos).max_by(|a, b| ahead(*a).total_cmp(&ahead(*b)));
            if let Some(at) = near.filter(|&at| ahead(at) > crate::AIM_COS.max(ahead(boss.pos))) {
                turns.push((n, Quat::from_rotation_arc(from, (at - shot.pos).normalize_or(from))));
            }
        }
        turns.into_iter().for_each(|(n, turn)| self.shots[n].vel = turn * self.shots[n].vel);
    }

    /// 보스에게 피해를 준다. 막혔으면 `false`.
    pub(crate) fn strike_boss(&mut self, damage: f32, element: Option<Element>, at: Vec3) -> bool {
        let share = if self.solo() { 1.0 } else { DUO };
        let Some(floor) = &mut self.level.floor else { return false };
        let place = floor.place;
        let Some(boss) = floor.boss.as_mut().filter(|b| b.awake && b.hp > 0.0 && b.shield == 0) else { return false };
        // 첨탑에는 원소가 없으므로 약점도 없다.
        let weak = element == Some(boss.weakness()) && boss.kind != Place::Steeple || boss.open();
        let guarded = boss.guard;
        // 한 방에 단계를 건너뛰지 않게 다음 단계의 문턱에서 멈춘다.
        let floor_hp = boss.floor_hp();
        let scale = if guarded { GUARDED } else if weak { WEAK } else { 1.0 };
        let dealt = (damage * scale).min((boss.hp - floor_hp).max(0.0) * share);
        boss.hp -= dealt / share;
        let held = boss.grip > 0.0;
        boss.grip = (boss.grip - damage * scale / share).max(0.0);
        let shot_down = held && boss.grip == 0.0 && boss.hp > 0.0;
        if shot_down {
            boss.daze(FALL_DAZE);
        }
        if !guarded {
            boss.flash();
        }
        let down = boss.hp <= 0.0;
        let middle = boss.pos;
        if down {
            boss.flash = 0;
            floor.hazards.clear();
            floor.props.clear();
        }
        self.notify(if guarded { Event::Guarded } else if weak { Event::Weak(dealt) } else { Event::Damage(dealt) }, at);
        if shot_down {
            self.notify(Event::Downed, at + Vec3::Y);
        }
        if down {
            self.kills += 1;
            self.notify(Event::Fanfare, middle);
            self.party.purse += REWARD.1;
            self.gain(REWARD.0);
            self.party.debt = 0;
            self.clear(place, at);
            if let Some(weapon) = place.prize().filter(|w| !self.party.weapons.contains(w)) {
                // 새 원소는 얻자마자 입는다.
                self.party.own(weapon);
                self.heroes.iter_mut().for_each(|h| h.weapon = weapon);
            }
            self.tell(Scene::Won(place));
            self.film_fall();
        }
        true
    }

    pub(crate) fn step_hazards(&mut self) {
        let tick = self.tick;
        let Some(floor) = &mut self.level.floor else { return };
        let mut struck = vec![];
        let blades: Vec<(Vec3, f32)> = floor.sharp(tick).collect();
        let mut crashed = vec![];
        let pillars = floor.props.iter().filter(|p| p.kind == PropKind::Pillar && p.flung.is_none()).map(|p| (p.pos, p.size));
        let pillars: Vec<(Vec3, f32)> = pillars.chain(floor.stage.posts.iter().copied()).collect();
        for h in &mut floor.hazards {
            h.prev_pos = h.pos;
            h.pos += h.vel * DT;
            h.size += h.grow * DT;
            h.ticks += 1;
            if h.kind == HazardKind::Beam {
                if h.ticks >= h.wait {
                    h.way = Quat::from_rotation_y(h.turn * DT) * h.way;
                }
                // 가장 가까운 기둥에서 멎는다.
                let long = h.way.with_y(0.0).length().max(1e-3);
                let blocked = pillars.iter().filter_map(|&(at, size)| {
                    let to = (at - h.pos).with_y(0.0);
                    let along = to.dot(h.way.with_y(0.0)) / long;
                    let off = (to.length_squared() - along * along).max(0.0).sqrt();
                    (along > 0.0 && off < size * 0.8).then_some(along / long)
                });
                h.reach = blocked.fold(1.0, f32::min);
            }
            if h.done() && h.kind == HazardKind::Rock {
                crashed.push((h.pos, h.size));
            }
        }
        for (i, p) in self.players.iter().enumerate() {
            let Some(p) = p.as_ref().filter(|p| p.active()) else { continue };
            // 2P의 대시는 위험한 것도 통과한다.
            if p.dash > 0 && p.special == Special::Glide {
                continue;
            }
            let hazard = floor.hazards.iter().find(|h| h.touches(p.pos)).map(|h| h.pos);
            let blade = blades.iter().find(|(at, radius)| at.distance(p.pos) < radius + RADIUS).map(|(at, _)| *at);
            struck.extend(hazard.or(blade).map(|at| (i, at)));
        }
        let posts: Vec<(Vec3, f32)> = floor.stage.posts.iter().copied().chain(floor.spells.columns()).collect();
        let stopped = |h: &Hazard| h.kind == HazardKind::Orb && posts.iter().any(|(at, radius)| (h.pos - at).with_y(0.0).length() < *radius);
        floor.hazards.retain(|h| !h.done() && !stopped(h));
        struck.into_iter().for_each(|(i, at)| self.hurt(i, at));
        crashed.into_iter().for_each(|(at, size)| self.notify(Event::Crash(size), at));
    }
}

/// 길을 따라 다음 자리로 가는 자동 입력. 앞이 비었거나 막혔으면 뛴다.
pub(crate) fn travel(w: &World, i: usize, goal: Vec3) -> Input {
    let Some(p) = &w.players[i] else { return Input::default() };
    // 널이 앉기 전의 차단목은 뛰어넘지 않고 기다린다.
    if w.place() == Place::Keep && w.level.floor.as_ref().is_some_and(|f| crate::keep::foot::halted(f, p.pos)) {
        return Input::default();
    }
    let wish = ((goal - p.pos).with_y(0.0) * 0.6).clamp_length_max(1.0);
    let ahead = p.pos + wish * 1.2;
    let jump = p.ground.is_none() && p.vel.y > 0.0 || w.level.ground_below(ahead + Vec3::Y * 2.0).is_none_or(|g| !(1.4..4.0).contains(&g.dist));
    let camera = w.cameras[i];
    Input { stick: Vec2::new(wish.dot(camera.right()), wish.dot(camera.heading)), jump, ..Default::default() }
}

/// 보스와 싸우는 자동 입력. 보스와 다른 방에 있으면 `None`.
pub(crate) fn fight(w: &World, i: usize, boss: &Boss) -> Option<Input> {
    let (p, floor) = (w.players[i].as_ref()?, w.level.floor.as_ref()?);
    let room = floor.room(boss.home);
    let [west, east] = floor.span(room);
    if p.pos.x < west + 1.5 {
        return None;
    }
    let flat = |v: Vec3| v.with_y(0.0);
    let to = flat(boss.pos - p.pos);
    let ahead = to.normalize_or(Vec3::X);
    let reach = boss.radius + 6.0;
    let mut wish = if to.length() > reach + 3.0 {
        ahead
    } else if to.length() < reach - 2.0 {
        -ahead
    } else {
        ahead * 0.12
    };
    if let Some(goal) = floor.stage.guide(p.pos) {
        return Some(travel(w, i, goal));
    }
    let mut jump = false;
    let helped = match boss.kind {
        Place::Throne | Place::Steeple => throne::aid(w, i, boss),
        Place::Garden => garden::aid(w, i, boss),
        Place::Clock => clock::aid(w, i, boss),
        Place::Crystal => crystal::aid(w, i, boss),
        Place::Heart | Place::Hub | Place::Rooms | Place::Shop | Place::Well | Place::Glass | Place::Summit => heart::aid(w, i, boss),
        Place::Keep => duel::aid(w, i, boss),
        Place::Roof => garden::nest::aid(w, i, boss),
        Place::Belfry => dial::aid(w, i, boss),
    };
    let mut aim = ahead;
    if let Some((goal, shoot)) = helped {
        let to = flat(goal - p.pos);
        aim = to.normalize_or(ahead);
        // 쏠 물건이면 적당히 떨어져 바라보고, 아니면 그 자리로 간다.
        wish = if shoot { aim * if to.length() > 9.0 { 1.0 } else { 0.12 } } else { (to * 0.8).clamp_length_max(1.0) };
    }
    for h in &floor.hazards {
        // 도둑과 공주의 공격은 겹쳐 오므로 옆으로 비킬 것은 `heart::aid`가 한꺼번에 본다. 남은 것과 도는 빛줄기는 뛰어넘는다.
        if matches!(boss.kind, Place::Heart | Place::Throne | Place::Keep | Place::Steeple) && !matches!(h.kind, HazardKind::Ring | HazardKind::Wave) && h.turn == 0.0 {
            jump |= h.kind == HazardKind::Orb && [0.12, 0.2, 0.28].iter().any(|s| flat(h.pos + h.vel * *s - p.pos - p.vel * *s).length() < h.size + RADIUS);
            continue;
        }
        let from = flat(p.pos - h.pos);
        match h.kind {
            HazardKind::Ring => jump |= (0.0..h.grow * 0.28 + 0.6).contains(&(from.length() - h.size)),
            HazardKind::Beam | HazardKind::Wave => jump |= h.ticks + 12 >= h.wait && h.gap(p.pos).y < 2.0 && h.soon(p.pos).is_some_and(|s| s < 0.24),
            HazardKind::Rock if from.length() < h.size + 1.6 => wish = from.normalize_or(Vec3::Z),
            HazardKind::Twister if h.ticks < h.wait && from.length() < h.size + 1.6 => wish = from.normalize_or(Vec3::Z),
            HazardKind::Orb | HazardKind::Twister => {
                // 공이 가장 가까이 지나갈 때 부딪칠 것 같으면 옆으로 비킨다.
                let speed = h.vel.length_squared().max(1e-3);
                let soon = (from.dot(flat(h.vel)) / speed).clamp(0.0, 0.7);
                let miss = from - flat(h.vel) * soon;
                if soon > 0.0 && miss.length() < h.size + 1.0 {
                    wish = miss.normalize_or(h.vel.cross(Vec3::Y).normalize_or(Vec3::Z));
                }
            }
            _ => {}
        }
    }
    if floor.stage.center.is_some() {
        // 땅의 끝이나 탑에 막히면 가던 쪽에 가까운 땅으로 돌아 나온다.
        let way = wish.normalize_or(ahead);
        // 물 위의 홀에서는 뜬 발판마다 뛰면 싸울 틈이 없으므로 턱을 보지 않는다.
        let step = if floor.stage.hall { 0.0 } else { 1.4 };
        let clear = |at: Vec3| {
            // 뛰어오를 만한 턱도 땅으로 본다.
            let next = p.pos + at * 2.5 + Vec3::Y * step;
            floor.stage.holds(next, 1.2) || step > 0.0 && floor.stage.inside(next, 1.2)
        };
        let turns = [0.0, 0.7, -0.7, 1.4, -1.4, 2.1, -2.1, 2.8].map(|turn| Quat::from_rotation_y(turn) * way);
        wish = turns.into_iter().find(|&at| clear(at)).unwrap_or_else(|| flat(floor.stage.land(p.pos, 4.0) - p.pos).normalize_or(way)) * wish.length();
        jump |= step > 0.0 && floor.stage.land(p.pos + wish.normalize_or_zero() * 1.6 + Vec3::Y * step, 0.0).y > p.pos.y - RADIUS + 0.4;
    } else if p.pos.x < west + 2.5 && wish.x < 0.0 || p.pos.x > east - 2.5 && wish.x > 0.0 {
        wish = Vec3::new(-wish.x * 0.3, 0.0, if p.pos.z > 0.0 { -1.0 } else { 1.0 });
    }
    if floor.stage.center.is_none() && p.pos.z.abs() > 5.5 {
        wish.z = -p.pos.z.signum() * wish.z.abs().max(0.4);
    }
    jump |= duel::barred(floor, p.pos, wish);
    let camera = w.cameras[i];
    let wish = wish.clamp_length_max(1.0);
    let stick = Vec2::new(wish.dot(camera.right()), wish.dot(camera.heading));
    // 누르고 있어야 높이 뛴다.
    let jump = jump || p.ground.is_none() && p.vel.y > 0.0;
    let input = Input { stick, jump, attack: p.facing.dot(aim) > 0.6, ..Default::default() };
    Some(if matches!(boss.kind, Place::Garden | Place::Roof) { garden::hill::conjure(w, i, boss, input) } else { input })
}

#[cfg(test)]
pub(crate) mod tests {
    use crate::story::FALL;
    use super::*;
    use crate::level::Level;
    use crate::State;

    /// 보스 방에서 시작하는 세상. `who`는 들어올 사람이다.
    pub(crate) fn arena(place: Place, phase: usize, who: &[usize]) -> World {
        let mut w = World::new(Level::of(place));
        w.story = false;
        w.face_boss(phase);
        who.iter().for_each(|&i| w.join(i));
        w
    }

    /// `phase`단계의 자리에서 막 `act`를 시작한 세상. 사람들은 다치지 않고 서쪽에 서 있다. 옮겨 다니는 무대의 것이다.
    pub(crate) fn staged(place: Place, phase: u32, (act, level): (u32, u32), who: &[usize]) -> World {
        let mut w = arena(place, 0, who);
        let b = w.level.floor_mut().boss.as_mut().unwrap();
        (b.phase, b.hp) = (phase, b.max * (1.0 - phase as f32 / 10.0));
        for i in 0..2 {
            let at = spot(&w, Vec3::new(-8.0, 0.5, 4.0 - 2.0 * i as f32));
            if let Some(p) = &mut w.players[i] {
                (p.pos, p.safe, p.invulnerable) = (at, at, 10000);
            }
        }
        w.step([Input::default(); 2]);
        let at = spot(&w, Vec3::new(8.0, w.level.floor.as_ref().unwrap().stage.hover, 0.0));
        let b = w.level.floor_mut().boss.as_mut().unwrap();
        assert!(b.awake);
        (b.pos, b.prev_pos, b.beat, b.shield) = (at, at, 1, 0);
        b.act(act);
        b.level = level;
        w
    }

    pub(crate) fn field(w: &World) -> &crate::arena::Field {
        let floor = w.level.floor.as_ref().unwrap();
        floor.stage.field(floor.boss.as_ref().unwrap().phase).unwrap()
    }

    /// 싸우는 자리의 가운데에서 잰 좌표를 세상의 좌표로 옮긴다.
    pub(crate) fn spot(w: &World, at: Vec3) -> Vec3 {
        field(w).mid + field(w).rot() * at
    }

    pub(crate) fn inside(w: &World, at: Vec3) -> Vec3 {
        field(w).rot().inverse() * (at - field(w).mid)
    }

    /// `x`가 여러 곳인 자리 가운데 땅이 있는 곳.
    pub(crate) fn footing(w: &World) -> Vec<Vec3> {
        (-3..=3).map(|n| spot(w, Vec3::new(n as f32 * 4.2, 0.5, 1.0))).filter(|&at| field(w).holds(at)).collect()
    }

    /// 다음 자리로 옮겨 갈 사람을 바로 데려다 놓는다.
    pub(crate) fn carry(w: &mut World) {
        let at = field(w).start() + Vec3::Y * 0.5;
        if !field(w).holds(w.players[0].as_ref().unwrap().pos) {
            let p = w.players[0].as_mut().unwrap();
            (p.pos, p.prev_pos, p.vel) = (at, at, Vec3::ZERO);
        }
    }

    /// 자동 입력끼리 붙인 싸움. (걸린 초, 맞은 횟수, 쓰러진 횟수)
    fn duel(place: Place, who: &[usize]) -> (f32, u32, u32) {
        let mut w = arena(place, 0, who);
        let (mut hits, mut downs) = (0, 0);
        for tick in 0..60 * 600 {
            if w.level.floor_mut().boss.as_ref().unwrap().hp <= 0.0 {
                return (tick as f32 / 60.0, hits, downs);
            }
            let before: Vec<_> = (0..2).map(|i| (w.heroes[i].hp, w.players[i].as_ref().map(|p| p.state))).collect();
            w.step([w.bot(0), w.bot(1)]);
            for i in 0..2 {
                hits += u32::from(w.heroes[i].hp < before[i].0 - 5.0);
                downs += u32::from(before[i].1 == Some(State::Active) && w.players[i].as_ref().is_some_and(|p| p.state != State::Active));
            }
        }
        panic!("{place:?} {who:?}: 600초 안에 이기지 못했다");
    }

    /// 혼자서도 둘이서도 이긴다. 시험끼리 나란히 돌게 보스마다 나눈다.
    fn beaten_by_anyone(place: Place) {
        for who in [&[0][..], &[1], &[0, 1]] {
            let (time, hits, downs) = duel(place, who);
            println!("{place:?} {who:?}: {time:.0}초, 맞음 {hits}, 쓰러짐 {downs}");
        }
    }

    #[test]
    fn garden_can_be_beaten_by_anyone() {
        beaten_by_anyone(Place::Garden);
    }

    #[test]
    fn roof_can_be_beaten_by_anyone() {
        beaten_by_anyone(Place::Roof);
    }

    #[test]
    fn clock_can_be_beaten_by_anyone() {
        beaten_by_anyone(Place::Clock);
    }

    #[test]
    fn belfry_can_be_beaten_by_anyone() {
        beaten_by_anyone(Place::Belfry);
    }

    #[test]
    fn crystal_can_be_beaten_by_anyone() {
        beaten_by_anyone(Place::Crystal);
    }

    #[test]
    fn glass_can_be_beaten_by_anyone() {
        beaten_by_anyone(Place::Glass);
    }

    #[test]
    fn keep_can_be_beaten_by_anyone() {
        beaten_by_anyone(Place::Keep);
    }

    #[test]
    fn steeple_can_be_beaten_by_anyone() {
        beaten_by_anyone(Place::Steeple);
    }

    #[test]
    fn heart_can_be_beaten_by_anyone() {
        beaten_by_anyone(Place::Heart);
    }

    #[test]
    fn throne_can_be_beaten_by_anyone() {
        beaten_by_anyone(Place::Throne);
    }

    /// 단계마다 복잡도가 N·log N 곡선에서 15% 안에 있고 늘 자란다. `before`는 앞 보스들의 단계 수다.
    pub(crate) fn follows_the_curve(phases: &[&[Beat]; STEPS as usize], weight: fn(u32) -> f32, before: u32) {
        let mut last = 0.0;
        for (n, beats) in phases.iter().enumerate() {
            let (is, want) = (score(beats, weight), goal(before + n as u32 + 1));
            assert!((is / want - 1.0).abs() <= 0.15 && is > last, "{}단계: {is:.1}, 곡선은 {want:.1}", n + 1);
            last = is;
        }
    }

    /// 겹친 공격에도 늘 빠져나갈 길이 있다. 1초마다 그때 서 있던 자리에서 뛰지 않고 달리기만 해서 3초를 버티는 길을 찾는다.
    /// 물결과 고리, 골렘이 돌리는 빛은 뛰어넘는 것이라 보지 않는다. 처음 40틱 안에 막힌 길은 이미 알린 공격 앞에 서 있던 것이라 세지 않는다.
    pub(crate) fn leaves_a_way_out(place: Place, rams: fn(&Boss) -> bool) {
        const CELL: f32 = 0.5;
        let (mut trapped, mut done) = (vec![], 0);
        // 무대를 덮는 칸의 수. 땅이 없는 칸은 늘 막혀 있다.
        let floor = Level::of(place).floor.unwrap();
        let [low, high] = floor.span(floor.room(floor.boss.as_ref().unwrap().home));
        let hall = floor.stage.hall;
        let (mut columns, mut rows, north) = if hall { (((high - low) / CELL) as usize, 52, -13.0) } else if floor.stage.center.is_some() { (((high - low) / CELL) as usize, ((high - low) / CELL) as usize, (low - high) / 2.0) } else { (53, 25, -6.0) };
        for phase in 0..10 {
            // 싸우는 바닥의 높이
            let mut base = 0.0;
            let mut w = arena(place, 0, &[0]);
            let floor = w.level.floor_mut();
            // 옛 무대는 방 사이의 가운데부터 센다.
            let west = if floor.stage.center.is_some() { low } else { floor.edges[floor.edges.len() - 2] };
            let b = floor.boss.as_mut().unwrap();
            (b.phase, b.hp) = (phase as u32, b.max * (0.999 - phase as f32 / 10.0));
            // 숨을 고르는 동작에서 시작한다.
            b.act(1);
            // 단계마다 자리가 다른 무대는 그 자리만 덮는다.
            let (mut west, mut north) = (west, north);
            if let Some(field) = floor.stage.field(phase as u32) {
                let half = match field.shape {
                    Shape::Round { radius, .. } | Shape::Arc { radius, .. } => Vec2::splat(radius),
                    Shape::Box(half) if field.turn == 0.0 => half,
                    Shape::Box(half) => Vec2::new(half.y, half.x),
                };
                (columns, rows) = ((half.x * 2.0 / CELL) as usize, (half.y * 2.0 / CELL) as usize);
                (west, north, base) = (field.mid.x - half.x - 0.25, field.mid.z - half.y + 0.25, field.mid.y);
                w.players[0].as_mut().unwrap().pos = field.start() + Vec3::Y * RADIUS;
            } else if let Some(center) = floor.stage.center {
                // 땅이 무너지는 예고는 따로 재므로 늘 남는 안쪽에서 시작한다.
                w.players[0].as_mut().unwrap().pos = center + Vec3::new(-9.0, RADIUS, 6.0);
            }
            let cells = columns * rows;
            // 길마다 태어난 틱과 갈 수 있는 자리
            let mut runs: Vec<(u32, Vec<bool>)> = vec![];
            let at = |n: usize, base: f32| Vec3::new(west + 0.5 + (n % columns) as f32 * CELL, base + 0.5, (n / columns) as f32 * CELL + north);
            for tick in 0..60 * 40 {
                let b = w.level.floor_mut().boss.as_mut().unwrap();
                (b.phase, b.hp) = (phase as u32, b.max * (0.999 - phase as f32 / 10.0));
                // 물이 차고 빠지는 홀에서는 싸우는 바닥의 높이가 바뀌면 새로 잰다.
                if hall && b.home.y - 1.7 != base {
                    base = b.home.y - 1.7;
                    runs.clear();
                }
                let p = w.players[0].as_mut().unwrap();
                p.invulnerable = 100;
                if tick % 60 == 0 {
                    let near = (0..cells).min_by(|a, b| at(*a, base).distance(p.pos).total_cmp(&at(*b, base).distance(p.pos))).unwrap();
                    runs.push((tick, (0..cells).map(|n| n == near).collect()));
                }
                w.step([w.bot(0), Input::default()]);
                let floor = w.level.floor.as_ref().unwrap();
                let b = floor.boss.as_ref().unwrap();
                // 골렘이 돌리는 낮은 빛도, 당목이 낮게 후리는 밧줄도 뛰어넘는 것이다. 당목은 도는 고리에 실려 가서 밧줄의 밑동이 한 틱 늦게 따라온다.
                let spun = matches!(place, Place::Crystal | Place::Glass) && b.act == crystal::act::CAROUSEL || place == Place::Belfry && b.act == clock::act::TONGUE;
                let hot: Vec<bool> = (0..cells).map(|n| {
                    let body = rams(b) && (b.pos - at(n, base)).length() < b.radius + RADIUS;
                    let void = floor.stage.center.is_some() && (!floor.stage.holds(at(n, base), 0.3) || hall && (floor.stage.land(at(n, base), 0.0).y - base).abs() > 0.5);
                    body || void || floor.hazards.iter().any(|h| !matches!(h.kind, HazardKind::Wave | HazardKind::Ring) && !(spun && h.kind == HazardKind::Beam && h.pos.with_y(b.pos.y).distance(b.pos) < 0.1) && h.touches(at(n, base)))
                }).collect();
                runs.retain_mut(|(born, cells)| {
                    // 멈춰 있다가 초당 10으로 빨라져 6m/s로 달린다.
                    let age = tick - *born;
                    if [19, 27, 33, 38].contains(&age) || age > 38 && age % 5 == 3 {
                        let old = cells.clone();
                        for (n, _) in old.iter().enumerate().filter(|c| *c.1) {
                            let (x, z) = (n % columns, n / columns);
                            for (x, z) in (z.max(1) - 1..=(z + 1).min(rows - 1)).flat_map(|z| (x.max(1) - 1..=(x + 1).min(columns - 1)).map(move |x| (x, z))) {
                                cells[z * columns + x] = true;
                            }
                        }
                    }
                    cells.iter_mut().zip(&hot).for_each(|(c, h)| *c &= !h);
                    let alive = cells.contains(&true);
                    if !alive && age >= 40 {
                        trapped.push(format!("{}단계 {}틱 act{} {:?}", phase + 1, age, b.act, b.over.iter().map(|l| l.act).collect::<Vec<_>>()));
                    }
                    done += u32::from(alive && age == 180);
                    alive && age < 180
                });
            }
        }
        assert!(trapped.is_empty() && done > 300, "{done} {trapped:#?}");
    }

    /// 장치를 하나도 풀지 않아도 막히지 않고, 한 방에 단계를 건너뛰지 않는다.
    #[test]
    fn guard_softens_and_every_phase_is_seen() {
        let mut w = arena(Place::Glass, 0, &[0]);
        let boss = |w: &mut World| w.level.floor_mut().boss.clone().unwrap();
        w.step([Input::default(); 2]);
        let b = w.level.floor_mut().boss.as_mut().unwrap();
        (b.shield, b.guard) = (0, true);
        let at = b.pos;
        assert!(w.strike_boss(100.0, None, at));
        assert_eq!(boss(&mut w).hp, boss(&mut w).max - 100.0 * GUARDED);
        w.level.floor_mut().boss.as_mut().unwrap().guard = false;
        w.strike_boss(1e6, None, at);
        let b = boss(&mut w);
        assert_eq!((b.hp, b.phase), (b.max * b.turns()[0], 0));
        w.step([Input::default(); 2]);
        // 물이 차고 빠지는 몇 틱의 보호는 숨 고르기가 아니다.
        assert!(boss(&mut w).phase == 1 && boss(&mut w).shield < GET_UP);
        // 모습이 크게 바뀔 때만 숨을 고른다.
        for _ in 1..boss(&mut w).changes()[0] {
            w.level.floor_mut().boss.as_mut().unwrap().shield = 0;
            w.strike_boss(1e6, None, at);
            assert!(boss(&mut w).shield < GET_UP);
            w.step([Input::default(); 2]);
        }
        assert!(boss(&mut w).shield > GET_UP);
    }

    /// 어느 층의 보스든 진 틱부터 `FALL`틱 동안 화면에 남고, 들은 말이든 처음 듣는 말이든 그 뒤에 이어서 끝난다.
    #[test]
    fn every_boss_falls_on_screen() {
        for place in [Place::Roof, Place::Belfry, Place::Glass, Place::Keep, Place::Steeple] {
            for told in [false, true] {
                let mut w = arena(place, 9, &[0, 1]);
                let press = Input { attack: true, jump: true, dash: true, ..Input::default() };
                w.step([Input::default(); 2]);
                (w.story, w.told) = (true, if told { vec![Scene::Won(place)] } else { vec![] });
                let b = w.level.floor_mut().boss.as_mut().unwrap();
                (b.awake, b.phase, b.shield, b.hp) = (true, 9, 0, 1.0);
                let at = b.pos;
                assert!(w.strike_boss(1e6, None, at) && w.talk.is_some() != told, "{place:?} {told}");
                for n in 0..FALL {
                    assert_eq!(w.falling(), Some(n), "{place:?} {told}");
                    let pose = w.cinema(1.0).unwrap();
                    let way = (at - pose.eye).normalize().dot((pose.target - pose.eye).normalize());
                    assert!(way > 0.8, "{place:?} {told} {n}: {way}");
                    w.step([if n % 2 == 0 { press } else { Input::default() }; 2]);
                }
                assert_eq!(w.falling(), None);
                for n in 0..6000 {
                    if !w.paused() {
                        break;
                    }
                    w.step([Input { jump: n % 40 == 0, ..Input::default() }, Input::default()]);
                }
                assert!(!w.paused() && w.party.cleared.contains(&place), "{place:?} {told}");
            }
        }
    }

    /// 튕겨 보낸 물건은 보호를 넘어 피해를 주고 비틀거리게 하지만 보호를 없애지는 않는다.
    #[test]
    fn flung_things_hit_through_the_guard() {
        let mut w = arena(Place::Roof, 0, &[0]);
        w.step([Input::default(); 2]);
        let floor = w.level.floor_mut();
        let b = floor.boss.as_mut().unwrap();
        (b.shield, b.guard, b.beat) = (0, true, 1);
        let (at, hp) = (b.pos, b.hp);
        let from = at - Vec3::X * 6.0;
        floor.props.push(Prop { flung: Some(40.0), ..Prop::new(PropKind::Bale, from, 1.0, 1.0, 600) });
        (0..60).for_each(|_| w.step([Input::default(); 2]));
        let b = w.level.floor_mut().boss.as_ref().unwrap();
        assert!(b.hp <= hp - 40.0 && b.dazed > 0 && b.guard, "{b:?}");
        assert!(w.level.floor_mut().props.iter().all(|p| p.flung.is_none() && p.kind != PropKind::Bale));
    }

    /// 화면은 `open`을 보고 몰아치라고 알린다. 지키는 동안에는 비틀거려도 약점이 아니다.
    #[test]
    fn a_guarded_boss_is_never_open() {
        let mut b = Boss::new(Place::Belfry, Vec3::ZERO, 1.5, 100.0);
        assert!(!b.open());
        b.act = clock::act::DIZZY;
        assert!(b.open());
        (b.act, b.dazed) = (0, 70);
        assert!(b.open());
        b.guard = true;
        assert!(!b.open());
    }

    /// 떨어지는 동안 보인 물건은 자리가 다 찼어도 꼭 남는다.
    #[test]
    fn what_falls_is_what_stays() {
        for (size, kind) in [(garden::LAST_SEED, PropKind::Bale), (clock::BOMB_SEED, PropKind::Bomb), (crystal::SEED, PropKind::Pillar)] {
            let (mut hazards, mut props) = (vec![], vec![]);
            let mut a = Arena { prey: vec![], hazards: &mut hazards, props: &mut props, solo: true, push: Vec3::ZERO, west: 0.0, east: 20.0, stage: &crate::arena::Stage::strip(0.0, 20.0) };
            for x in 1..4 {
                a.rock(Vec3::X * x as f32, size, 0);
                a.hazards[0].ticks = 32;
                assert_eq!(a.hazards[0].seed().map(|p| p.kind), Some(kind));
                a.land(kind, 2, 500);
                a.hazards.clear();
                assert_eq!((a.props.len(), a.props[x - 1].pos.x), (x, x as f32));
            }
            assert_eq!(a.props.iter().map(|p| p.life).collect::<Vec<_>>(), [40, 500, 500]);
            a.rock(Vec3::ZERO, 0.9, 0);
            assert!(a.hazards[0].seed().is_none());
        }
    }
}
