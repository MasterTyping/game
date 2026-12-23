//! 보스전의 공통 규칙. 공격 순서는 층마다 `clock.rs` 같은 파일의 `attack`이 정한다.

use glam::{Vec2, Vec3};

use crate::castle::Place;
use crate::rpg::{Element, Event};
use crate::story::Scene;
use crate::{DT, Input, RADIUS, Special, World, clock, crystal, garden, heart};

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
const REWARD: (u32, u32) = (120, 10);
const ROCK_HEIGHT: f32 = 14.0;
const ROCK_SPEED: f32 = 26.0;
/// 바닥을 훑는 고리는 이보다 높이 뛰면 피한다.
const RING_HEIGHT: f32 = 1.1;
const RING_WIDTH: f32 = 0.55;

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
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum HazardKind {
    /// 날아가는 공. 방울로 터뜨릴 수 있다.
    Orb,
    /// 바닥을 훑으며 커지는 고리. 뛰어서 피한다.
    Ring,
    /// 그림자로 자리를 알리고 떨어지는 것.
    Rock,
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
}

impl Hazard {
    /// 떨어지는 것이 바닥에서 떠 있는 높이.
    pub fn height(&self) -> f32 {
        ROCK_HEIGHT - self.ticks.saturating_sub(self.life) as f32 * DT * ROCK_SPEED
    }

    pub(crate) fn touches(&self, p: Vec3) -> bool {
        let flat = (p - self.pos).with_y(0.0).length();
        match self.kind {
            HazardKind::Orb => p.distance(self.pos) < self.size + RADIUS,
            HazardKind::Ring => (flat - self.size).abs() < RING_WIDTH && p.y - self.pos.y < RING_HEIGHT,
            HazardKind::Rock => flat < self.size + RADIUS * 0.6 && (p.y - self.pos.y - self.height()).abs() < self.size + RADIUS,
        }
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
    /// 방의 서쪽과 동쪽 끝.
    pub west: f32,
    pub east: f32,
}

impl Arena<'_> {
    pub fn nearest(&self, from: Vec3) -> Vec3 {
        let mut prey = self.prey.iter().copied();
        let first = prey.next().unwrap_or(from);
        prey.fold(first, |best, p| if p.distance(from) < best.distance(from) { p } else { best })
    }

    fn add(&mut self, kind: HazardKind, pos: Vec3, vel: Vec3, size: f32, grow: f32, life: u32) {
        self.hazards.push(Hazard { kind, pos, prev_pos: pos, vel, size, grow, ticks: 0, life });
    }

    pub fn orb(&mut self, pos: Vec3, vel: Vec3, size: f32) {
        self.add(HazardKind::Orb, pos, vel, size, 0.0, 240);
    }

    /// `at`에서 초당 `speed`로 퍼지는 고리.
    pub fn ring(&mut self, at: Vec3, speed: f32) {
        self.add(HazardKind::Ring, at, Vec3::ZERO, 0.5, speed, (22.0 / speed * 60.0) as u32);
    }

    /// `wait`틱 뒤 `at`에 떨어진다.
    pub fn rock(&mut self, at: Vec3, size: f32, wait: u32) {
        self.add(HazardKind::Rock, at.with_y(0.0), Vec3::ZERO, size, 0.0, wait);
    }
}

impl Boss {
    pub(crate) fn new(kind: Place, home: Vec3, radius: f32, hp: f32) -> Self {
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
        }
    }

    pub fn name(&self) -> &'static str {
        match self.kind {
            Place::Garden => "바람개비 허수아비 팔랑",
            Place::Clock => "태엽 두꺼비 째깍",
            Place::Crystal => "수정꽃 여왕 반짝",
            Place::Heart | Place::Hub | Place::Rooms => "원소 도둑",
        }
    }

    pub fn weakness(&self) -> Element {
        match self.kind {
            Place::Garden => Element::Water,
            Place::Clock => Element::Wind,
            Place::Crystal => Element::Fire,
            Place::Heart | Place::Hub | Place::Rooms => heart::weakness(self),
        }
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

impl World {
    pub(crate) fn step_boss(&mut self) {
        let Some(floor) = &mut self.level.floor else { return };
        let Some(mut boss) = floor.boss.take() else { return };
        let room = floor.room(boss.home);
        let (west, east) = (floor.edges[room], floor.edges[room + 1]);
        let active = || self.players.iter().enumerate().filter_map(|(i, p)| Some((i, p.as_ref().filter(|p| p.active())?)));
        // 문에서 떨어진 다음에 시작한다. 시작한 뒤에는 문 앞도 안전하지 않다.
        let door = if boss.awake { 0.0 } else { 2.0 };
        let prey: Vec<Vec3> = active().map(|(_, p)| p.pos).filter(|p| p.x > west + door && p.x < east).collect();
        let mut woke = false;
        let mut touched = vec![];
        let mut smashed = false;
        if boss.hp > 0.0 && !prey.is_empty() {
            if !boss.awake {
                woke = true;
                boss.awake = true;
                boss.shield = WAKE_TICKS;
            }
            boss.prev_pos = boss.pos;
            boss.shield = boss.shield.saturating_sub(1);
            boss.flash = boss.flash.saturating_sub(1);
            boss.ticks += 1;
            let mut arena = Arena { prey, hazards: &mut floor.hazards, west, east };
            match boss.kind {
                Place::Garden => garden::attack(&mut boss, &mut arena),
                Place::Clock => clock::attack(&mut boss, &mut arena),
                Place::Crystal => crystal::attack(&mut boss, &mut arena),
                Place::Heart | Place::Hub | Place::Rooms => heart::attack(&mut boss, &mut arena),
            }
            for (i, p) in active().filter(|(_, p)| p.pos.distance(boss.pos) < boss.radius + RADIUS) {
                if p.dash > 0 && p.special == Special::Glide {
                    continue;
                }
                let ram = p.pounding || p.hook.is_some() || p.dash > 0;
                // 도둑은 빠르게 떠다녀서 피할 틈이 없다. 떠다닐 때는 스쳐도 다치지 않는다.
                if !ram && boss.kind == Place::Heart && boss.act % 10 == heart::act::DRIFT {
                    continue;
                }
                smashed |= ram;
                touched.push((i, ram));
            }
        } else {
            boss.prev_pos = boss.pos;
            // 방 밖에서 쏘아 이길 수 없게 한다.
            boss.shield = boss.shield.max(2);
        }
        let at = boss.pos;
        floor.boss = Some(boss);
        if woke {
            self.tell(Scene::Boss(self.place()));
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
    }

    /// 보스에게 피해를 준다. 막혔으면 `false`.
    pub(crate) fn strike_boss(&mut self, damage: f32, element: Option<Element>, at: Vec3) -> bool {
        let share = if self.solo() { 1.0 } else { DUO };
        let Some(floor) = &mut self.level.floor else { return false };
        let place = floor.place;
        let Some(boss) = floor.boss.as_mut().filter(|b| b.awake && b.hp > 0.0 && b.shield == 0) else { return false };
        // 태엽이 풀려 어지러운 동안에는 무엇으로 맞혀도 약점이다.
        let dizzy = boss.kind == Place::Clock && boss.act == clock::act::DIZZY;
        let weak = element == Some(boss.weakness()) || dizzy;
        let dealt = (damage * if weak { WEAK } else { 1.0 }).min(boss.hp * share);
        boss.hp -= dealt / share;
        // 이어서 맞아도 1초에 세 번 넘게 번쩍이지 않는다. 눈이 예민한 사람에게 위험하다.
        boss.flash = if boss.flash == 0 { 24 } else { boss.flash };
        let down = boss.hp <= 0.0;
        if down {
            boss.flash = 0;
            floor.hazards.clear();
        }
        self.notify(if weak { Event::Weak(dealt) } else { Event::Damage(dealt) }, at);
        if down {
            self.kills += 1;
            self.notify(Event::Fanfare, at);
            self.party.purse += REWARD.1;
            self.gain(REWARD.0);
            if !self.party.cleared.contains(&place) {
                self.party.cleared.push(place);
            }
            if let Some(weapon) = place.prize().filter(|w| !self.party.weapons.contains(w)) {
                // 새 원소는 얻자마자 입는다.
                self.party.own(weapon);
                self.heroes.iter_mut().for_each(|h| h.weapon = weapon);
            }
            self.tell(Scene::Won(place));
        }
        true
    }

    pub(crate) fn step_hazards(&mut self) {
        let tick = self.tick;
        let Some(floor) = &mut self.level.floor else { return };
        let mut struck = vec![];
        let blades: Vec<(Vec3, f32)> = floor.sharp(tick).collect();
        let mut popped = vec![];
        for h in &mut floor.hazards {
            h.prev_pos = h.pos;
            h.pos += h.vel * DT;
            h.size += h.grow * DT;
            h.ticks += 1;
            if h.done() && h.kind == HazardKind::Rock {
                popped.push(h.pos);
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
        floor.hazards.retain(|h| !h.done());
        struck.into_iter().for_each(|(i, at)| self.hurt(i, at));
        popped.into_iter().for_each(|at| self.notify(Event::Pop(1.0), at));
    }
}

/// 보스와 싸우는 자동 입력. 보스와 다른 방에 있으면 `None`.
pub(crate) fn fight(w: &World, i: usize, boss: &Boss) -> Option<Input> {
    let (p, floor) = (w.players[i].as_ref()?, w.level.floor.as_ref()?);
    let room = floor.room(boss.home);
    let (west, east) = (floor.edges[room], floor.edges[room + 1]);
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
    let mut jump = false;
    for h in &floor.hazards {
        let from = flat(p.pos - h.pos);
        match h.kind {
            HazardKind::Ring => jump |= (0.0..h.grow * 0.28 + 0.6).contains(&(from.length() - h.size)),
            HazardKind::Rock if from.length() < h.size + 1.6 => wish = from.normalize_or(Vec3::Z),
            HazardKind::Orb => {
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
    // 구석에 몰리면 가운데로 돌아 나온다.
    if p.pos.x < west + 2.5 && wish.x < 0.0 || p.pos.x > east - 2.5 && wish.x > 0.0 {
        wish = Vec3::new(-wish.x * 0.3, 0.0, if p.pos.z > 0.0 { -1.0 } else { 1.0 });
    }
    if p.pos.z.abs() > 5.5 {
        wish.z = -p.pos.z.signum() * wish.z.abs().max(0.4);
    }
    let camera = w.cameras[i];
    let wish = wish.clamp_length_max(1.0);
    let stick = Vec2::new(wish.dot(camera.right()), wish.dot(camera.heading));
    // 누르고 있어야 높이 뛴다.
    let jump = jump || p.ground.is_none() && p.vel.y > 0.0;
    Some(Input { stick, jump, attack: p.facing.dot(ahead) > 0.6, ..Default::default() })
}
