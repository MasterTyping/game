//! 기본 적인 원소의 정령 열여섯. 뼈대와 모형은 `assets/critters/`의 스크립트가 만들고, 저마다의 동작과 장식은 층마다의 파일이 정한다.
//!
//! 규칙은 적의 자리와 살아 있는지만 알려 주므로, 놀라고 덤비고 움찔하는 때는 여기서 틱마다 지켜보고 알아낸다.

mod clock;
mod crystal;
mod face;
mod garden;
mod heart;
pub mod sheet;

use glam::{EulerRot, Mat4, Quat, Vec3};
use sim::castle::Place;
use sim::level::EnemyKind;
use sim::rpg::Event;
use sim::{DT, World};
use std::f32::consts::{PI, TAU};

use crate::anim::FILM_RISE;
use crate::fx;
use crate::models::{hex, instance, random, shadow};
use crate::puppet::{Bones, Hands, JUMP, Look, Pose, SPIN, Stage, Sway, around, trail, yaw};
use crate::render::{GLOW, Instance, MAX_BONES, SPIRIT};
use crate::shapes::{CRITTERS, Shape};

/// 층마다 넷이다. 앞의 둘은 쫓아오는 적이라 둥글고, 뒤의 둘은 밟으면 안 되는 적이라 뾰족하다. 차례는 `shapes::CRITTERS`와 같다.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Species {
    Nature,
    FreshWater,
    Electricity,
    Energy,
    WarmFire,
    Steam,
    WildFire,
    Magma,
    SeaWater,
    Sand,
    Ice,
    Mineral,
    Air,
    Earth,
    Storm,
    Fog,
}

const ALL: [Species; 16] = {
    use Species::*;
    [Nature, FreshWater, Electricity, Energy, WarmFire, Steam, WildFire, Magma, SeaWater, Sand, Ice, Mineral, Air, Earth, Storm, Fog]
};

/// `nth`는 같은 종류의 적 가운데 몇 번째인지다. 저장하지 않으므로 배치가 바뀌면 함께 바뀐다.
pub fn pick(place: Place, kind: EnemyKind, nth: usize) -> Species {
    let floor = match place {
        Place::Hub | Place::Garden | Place::Rooms | Place::Shop => 0,
        Place::Clock => 1,
        Place::Crystal => 2,
        Place::Heart | Place::Throne => 3,
    };
    match kind {
        EnemyKind::Chaser | EnemyKind::Spiky => ALL[floor * 4 + usize::from(kind == EnemyKind::Spiky) * 2 + nth % 2],
        EnemyKind::Rusher => [Species::Electricity, Species::Energy][nth % 2],
        EnemyKind::Thrower => [Species::Steam, Species::FreshWater][nth % 2],
        EnemyKind::Elder => [Species::Earth, Species::Mineral, Species::Nature, Species::Magma, Species::Storm][nth % 5],
    }
}

impl Species {
    fn act(self) -> &'static Act {
        &[&garden::ACTS, &clock::ACTS, &crystal::ACTS, &heart::ACTS][self as usize / 4][self as usize % 4]
    }

    fn shape(self) -> Shape {
        CRITTERS[self as usize / 4].1[self as usize % 4].0
    }

    fn bones(self) -> Bones {
        let (glb, parts) = &CRITTERS[self as usize / 4];
        Bones::load(glb, parts[self as usize % 4].1)
    }
}

/// 배역 하나. 층마다의 파일이 채운다.
struct Act {
    /// 몸을 뒤늦게 따라가는 뼈.
    sways: &'static [Sway],
    /// 한 틱의 자세. 깨어날 때 커지고 죽을 때 납작해지는 것은 여기서 하지 않아도 된다.
    pose: fn(&Mood, &mut Hands),
    /// 몸 위에 덧그리는 눈, 빛, 방울.
    draw: fn(&mut Stage, &Look, &Mood),
    coat: Coat,
    /// 죽을 때 흩어지는 조각. `fx::sprite`의 그림 번호와 색이다.
    burst: (u32, u32),
}

/// `SPIRIT` 재질의 손잡이. 모두 0~1이다.
#[derive(Clone, Copy)]
struct Coat {
    /// 그늘에서도 스스로 밝은 정도.
    glow: f32,
    /// 윤곽을 두르는 빛.
    rim: f32,
    /// 속이 비치는 정도.
    clear: f32,
    /// 젖은 듯한 윤기.
    gloss: f32,
    flow: f32,
    kind: Flow,
}

/// 몸속에서 흐르는 무늬.
#[derive(Clone, Copy)]
enum Flow {
    Fire,
    Water,
    Glint,
    Smoke,
}

impl Coat {
    fn form(self, seed: u32) -> u32 {
        let dials = [self.glow, self.rim, self.clear, self.gloss, self.flow];
        let dials = dials.iter().enumerate().fold(0, |sum, (i, d)| sum | ((d * 15.0).round() as u32).min(15) << (4 * i));
        dials | (self.kind as u32) << 20 | (seed & 255) << 22
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    Idle,
    /// 사람을 처음 보고 놀라 뛴다.
    Notice,
    Run,
    Attack,
    Flinch,
    /// 방울 공 안에서 잔다.
    Sleep,
    Death,
    /// 둥지에서 다시 나온다.
    Wake,
}

/// 납작해지는 시간. 그 뒤로는 조각만 흩어진다.
const SQUASH: f32 = 0.18;
/// 방울 공 안에서 줄어드는 크기.
const CURLED: f32 = 0.78;

impl State {
    /// 끝까지 보여 주는 길이(초). 0이면 사정이 바뀔 때까지 이어진다.
    const fn long(self) -> f32 {
        match self {
            State::Idle | State::Run | State::Sleep => 0.0,
            State::Notice => 0.5,
            State::Attack => 0.6,
            State::Flinch => 0.4,
            State::Death => 0.75,
            State::Wake => 0.5,
        }
    }
}

/// 자세를 정하는 사정.
#[derive(Clone)]
struct Mood {
    pub state: State,
    /// 지금 상태로 바뀐 뒤 흐른 초.
    pub since: f32,
    /// 늘 흐르는 초. 적마다 다른 때에서 시작한다.
    pub clock: f32,
    pub seed: u32,
    /// 걷는 정도. 0이면 서 있고 1이면 다 걷는다.
    pub run: f32,
    /// 앞으로 나아간 거리(m). 걸음은 이것으로만 넘겨야 발이 미끄러지지 않는다.
    pub stride: f32,
    /// 왼쪽으로 도는 빠르기(초당 라디안).
    pub turn: f32,
    /// 사람이 보이는 쪽. 몸을 기준으로 왼쪽이 +이고 1라디안을 넘지 않는다.
    pub look: f32,
    /// 사람을 보고 있는 정도(0~1).
    pub alert: f32,
    /// 방금 맞은 정도. 1에서 0으로 준다.
    pub flash: f32,
    speed: f32,
}

impl Mood {
    /// 걸음의 어디쯤인지(0~1). `length`는 한 걸음에 나아가는 거리다.
    fn cycle(&self, length: f32) -> f32 {
        (self.stride / length).rem_euclid(1.0)
    }

    /// `clock`으로 출렁이는 값(-1~1). `beat`는 1초에 되풀이하는 수다.
    fn wave(&self, beat: f32, late: f32) -> f32 {
        ((self.clock * beat - late) * TAU).sin()
    }

    /// 눈을 감은 정도. 이따금 깜박이고, 자거나 맞으면 감는다.
    fn shut(&self) -> f32 {
        match self.state {
            State::Sleep => (self.since * 4.0).min(1.0),
            State::Death => 1.0,
            State::Flinch => ((self.state.long() - self.since) * 8.0).clamp(0.0, 1.0),
            _ => (1.0 - (self.clock % 3.7 - 0.1).abs() / 0.1).clamp(0.0, 1.0),
        }
    }
}

/// 걷는 발의 앞뒤 자리(m, 앞이 -)와 든 높이(0~1). `phase`가 `contact`보다 작은 동안은 바닥에 붙어, 몸이 나아가는 만큼 뒤로 밀린다.
/// `length`는 `Mood::cycle`에 준 것과 같아야 한다.
fn step(phase: f32, contact: f32, length: f32) -> (f32, f32) {
    let (p, half) = (phase.rem_euclid(1.0), contact * length / 2.0);
    if p < contact {
        return (half * (2.0 * p / contact - 1.0), 0.0);
    }
    let q = (p - contact) / (1.0 - contact);
    // 반올림한 PI의 사인은 0보다 조금 작을 수 있다.
    (half * (1.0 - 2.0 * smooth(q)), (q * PI).sin().max(0.0))
}

/// 규칙에서 읽은 적의 한 순간.
#[derive(Clone, Default)]
struct Fact {
    at: Vec3,
    alive: bool,
    asleep: bool,
    hp: f32,
    /// 보이는 사람의 자리.
    prey: Option<Vec3>,
    /// 방금 다치게 한 사람의 자리.
    hurt: Option<Vec3>,
    /// 무리의 몸짓(`Enemy::stage`)과 겨눈 쪽.
    stage: f32,
    aim: Vec3,
    /// 보통 적보다 큰 정도.
    bulk: f32,
}

#[derive(Clone)]
struct Frame {
    pose: Pose,
    yaw: f32,
}

/// 적 하나의 동작 상태. 규칙(sim)에는 영향을 주지 않는다.
struct Actor {
    species: Species,
    at: Vec3,
    hp: f32,
    /// 이미 놀란 뒤 더 보고 있는 초. 0이면 다음에 볼 때 다시 놀란다.
    wary: f32,
    /// 섞기 시작한 자세와 남은 틱, 출렁임을 더하기 전의 지금 자세.
    from: Pose,
    fade: u32,
    steady: Pose,
    tips: Vec<(Vec3, Vec3)>,
    mood: Mood,
    /// 몸짓의 어느 토막인지와, 웅크린 정도의 지난 틱과 지금. 늘어나면 0보다 작다.
    part: u32,
    strain: [f32; 2],
    bulk: f32,
    now: Frame,
    before: Frame,
}

const FADE: u32 = 7;
/// 놓친 뒤 이만큼 지나야 다시 놀란다(초).
const FORGET: f32 = 2.0;

impl Actor {
    fn new(species: Species, bones: &Bones, seed: u32, heading: f32, f: &Fact) -> Self {
        // 저장한 것을 불러오거나 멀리서 다가오면, 이미 자거나 죽은 적이 새로 그러는 것처럼 보이지 않게 한다.
        let (state, since) = if f.asleep { (State::Sleep, 9.0) } else if f.alive { (State::Idle, 0.0) } else { (State::Death, 9.0) };
        let mood = Mood { state, since, clock: random(seed) * 40.0, seed, run: 0.0, stride: 0.0, turn: 0.0, look: 0.0, alert: 0.0, flash: 0.0, speed: 0.0 };
        let mut hands = Hands { bones, pose: bones.rest(), rates: [0.0; 2] };
        (species.act().pose)(&mood, &mut hands);
        let frame = Frame { pose: hands.pose, yaw: heading };
        Self { species, at: f.at, hp: f.hp, wary: 0.0, from: frame.pose.clone(), fade: 0, steady: frame.pose.clone(), tips: vec![], mood, part: 0, strain: [0.0; 2], bulk: f.bulk, now: frame.clone(), before: frame }
    }

    fn step(&mut self, bones: &Bones, f: &Fact) {
        let m = &mut self.mood;
        m.clock += DT;
        m.since += DT;
        let moved = (f.at - self.at).with_y(0.0);
        let far = self.at.distance(f.at) > JUMP;
        self.at = f.at;
        m.speed += (if far { 0.0 } else { moved.length() / DT } - m.speed) * 0.25;

        let first = f.prey.is_some() && self.wary == 0.0;
        self.wary = if f.prey.is_some() { FORGET } else { (self.wary - DT).max(0.0) };
        let hit = f.hp < self.hp;
        self.hp = f.hp;
        // 웅크리며 겨누고, 길게 늘어나며 덮치고, 지치면 처져서 헐떡인다.
        let part = if f.alive { f.stage.ceil() as u32 } else { 0 };
        let turned = part != self.part;
        self.part = part;
        let press = match part {
            0 => 0.0,
            1 => 0.30 * f.stage + (m.clock * 60.0).sin() * 0.02 * f.stage,
            2 => -0.22,
            _ => 0.15 + (m.clock * 9.0).sin() * 0.04,
        };
        self.strain = [self.strain[1], self.strain[1] + (press - self.strain[1]) * if part == 2 { 0.45 } else { 0.22 }];
        let (next, again) = match m.state {
            _ if f.asleep => (State::Sleep, false),
            _ if !f.alive => (State::Death, false),
            State::Sleep | State::Death => (State::Wake, false),
            _ if f.hurt.is_some() => (State::Attack, true),
            _ if turned && part > 0 => ([State::Notice, State::Attack, State::Flinch][part.min(3) as usize - 1], true),
            _ if hit => (State::Flinch, true),
            now if m.since < now.long() => (now, false),
            _ if first => (State::Notice, false),
            _ => (if m.speed > 0.4 { State::Run } else { State::Idle }, false),
        };
        if next != m.state || again {
            // 공이 터지면 몸은 이미 없으므로 조각만 흩어진다.
            m.since = if next == State::Death && m.state == State::Sleep { SQUASH } else { 0.0 };
            m.state = next;
            // 잠들면 출렁임이 바로 멎으므로, 늘어진 끝이 튀지 않게 출렁이던 자세에서 섞기 시작한다.
            (self.from, self.fade) = (if next == State::Sleep { self.now.pose.clone() } else { self.steady.clone() }, FADE);
        }
        if m.state == State::Death && m.since > SQUASH {
            self.before = self.now.clone();
            return;
        }

        let still = matches!(m.state, State::Sleep | State::Death);
        let to = |p: Vec3| yaw(p - f.at);
        let aim = match f.hurt.or(f.prey) {
            _ if still => self.now.yaw,
            _ if (1..3).contains(&part) => yaw(f.aim),
            Some(p) if m.state == State::Attack => to(p),
            // 걷는 동안에는 나아가는 쪽을, 서면 사람을 본다.
            _ if m.speed > 0.4 && moved != Vec3::ZERO => yaw(moved),
            Some(p) if m.speed < 0.2 => to(p),
            _ => self.now.yaw,
        };
        let left = around(self.now.yaw, aim);
        let turn = if far { left } else { (left * 0.25).clamp(-SPIN, SPIN) };
        let heading = self.now.yaw + turn;
        m.turn += (turn / DT - m.turn) * 0.3;
        if !far {
            m.stride += moved.dot(Quat::from_rotation_y(heading) * Vec3::NEG_Z) / f.bulk;
        }
        // 규칙의 적은 한 틱에 제 빠르기가 된다. 몸은 몇 틱에 걸쳐 걷기 시작한다.
        m.run += ((m.speed / 0.8).min(1.0) - m.run) * 0.18;
        if m.run < 0.02 {
            // 첫걸음은 늘 디딘 발에서 시작한다.
            m.stride = 0.0;
        }
        let sees = f.prey.filter(|_| !still);
        m.look += (sees.map_or(0.0, |p| around(heading, to(p)).clamp(-1.0, 1.0)) - m.look) * 0.15;
        m.alert += (f32::from(u8::from(sees.is_some())) - m.alert) * 0.1;
        m.flash = if hit { 1.0 } else { m.flash * 0.86 };

        let mut hands = Hands { bones, pose: bones.rest(), rates: [0.0; 2] };
        (self.species.act().pose)(m, &mut hands);
        let mut pose = hands.pose;
        if self.fade > 0 {
            self.fade -= 1;
            pose = self.from.mix(&pose, smooth(1.0 - self.fade as f32 / FADE as f32));
        }
        self.steady = pose.clone();
        if m.state == State::Sleep {
            // 구르는 공 안에서 늘어진 끝이 막을 뚫고 나가지 않게 한다.
            self.tips.clear();
        } else {
            let root = Mat4::from_rotation_translation(Quat::from_rotation_y(heading), f.at);
            trail(bones, self.species.act().sways, &mut pose, root, &mut self.tips, far);
        }
        self.before = std::mem::replace(&mut self.now, Frame { pose, yaw: heading });
    }

    /// 두 틱 사이의 `t`에서 그린다. `ball`은 자는 동안 공이 돌아간 자세다.
    fn draw(&self, bones: &Bones, s: &mut Stage, at: Vec3, ball: Quat, t: f32) {
        let act = self.species.act();
        let mood = Mood { since: self.mood.since + (t - 1.0) * DT, clock: self.mood.clock + (t - 1.0) * DT, ..self.mood.clone() };
        if mood.state == State::Death {
            burst(s.out, at, act.burst, mood.seed, (mood.since - SQUASH * 0.6) / (State::Death.long() - SQUASH * 0.6));
        }
        let Some(size) = swell(&mood) else { return };
        let press = self.strain[0] + (self.strain[1] - self.strain[0]) * t;
        let size = size * Vec3::new(1.0 + press * 0.45, 1.0 - press, 1.0 + press * if press < 0.0 { -0.9 } else { 0.45 });
        let heading = Quat::from_rotation_y(self.before.yaw + (self.now.yaw - self.before.yaw) * t);
        let model = if mood.state == State::Sleep {
            let curl = (mood.since * 5.0).clamp(0.0, 1.0);
            Mat4::from_scale_rotation_translation(Vec3::splat(self.bulk * (1.0 + (CURLED - 1.0) * curl)), ball * heading, at + Vec3::Y * FILM_RISE * curl)
        } else {
            // 발밑을 두고 커지고 납작해진다.
            Mat4::from_scale_rotation_translation(size * self.bulk, heading, at - Vec3::Y * FOOT * self.bulk * (1.0 - size.y))
        };
        let look = Look::new(bones, &self.before.pose.mix(&self.now.pose, t), [0.0; 2], model);
        look.coat(s, &[self.species.shape()], Vec3::splat(1.0 + 1.6 * mood.flash), (SPIRIT, act.coat.form(mood.seed)));
        (act.draw)(s, &look, &mood);
        if self.part > 2 {
            // 지친 머리 위를 도는 별. 지금이 되받아칠 때다.
            for n in 0..4 {
                let turn = Quat::from_rotation_y(mood.clock * 5.0 + n as f32 * TAU / 4.0);
                let star = at + Vec3::Y * (FOOT + 0.45) * self.bulk + turn * Vec3::X * 0.5 * self.bulk + Vec3::Y * (mood.clock * 6.0 + n as f32).sin() * 0.05;
                s.out.push(instance(Shape::Star, star, turn * Quat::from_rotation_y(TAU / 4.0), Vec3::splat(0.26 * self.bulk.sqrt()), Vec3::new(2.6, 1.9, 0.5).extend(1.0), GLOW));
            }
        }
    }
}

/// 적의 가운데에서 발밑까지의 거리.
const FOOT: f32 = 0.6;

/// 깨어나며 커지고 죽으며 납작해지는 배율. 몸이 사라졌으면 없다.
fn swell(m: &Mood) -> Option<Vec3> {
    match m.state {
        State::Wake => {
            let t = (m.since / 0.35).clamp(0.04, 1.0) - 1.0;
            Some(Vec3::splat(1.0 + 2.7 * t.powi(3) + 1.7 * t.powi(2)))
        }
        State::Death => {
            let p = m.since.max(0.0) / SQUASH;
            (p < 1.0).then(|| Vec3::new(1.0 + 0.45 * p, 1.0 - 0.88 * p * p, 1.0 + 0.45 * p))
        }
        _ => Some(Vec3::ONE),
    }
}

/// 원소의 조각으로 흩어진다. `p`는 0~1이다.
fn burst(out: &mut Vec<Instance>, at: Vec3, (kind, color): (u32, u32), seed: u32, p: f32) {
    if !(0.0..1.0).contains(&p) {
        return;
    }
    let (color, away) = (hex(color), 1.0 - (1.0 - p).powi(3));
    fx::sprite(out, at, 2.6, (color, 0.8 * (1.0 - p).powi(2)), (0, 0.0, 0.0));
    for i in 0..5 {
        let side = Quat::from_rotation_y(i as f32 * TAU / 5.0 + random(seed) * TAU) * Vec3::X;
        fx::puff(out, at + side * (0.25 + 0.5 * away) - Vec3::Y * (0.15 - 0.3 * p), 0.8, color, (seed + i, p));
    }
    for i in 0..12 {
        let (a, b) = (random(seed + i * 3), random(seed + i * 3 + 1));
        let way = Quat::from_rotation_y((i as f32 + a) * TAU / 12.0) * Vec3::new(0.55 + 0.6 * b, 0.0, 0.0);
        let up = (0.4 + 1.3 * a) * p - 1.1 * p * p;
        fx::sprite(out, at + way * away + Vec3::Y * up, 0.24 + 0.16 * b, (color, (1.0 - p).sqrt()), (kind, a, 0.0));
    }
}

/// 몸과 같은 재질의 작은 방울이나 조각.
fn bit(out: &mut Vec<Instance>, shape: Shape, at: Vec3, turn: Quat, size: Vec3, color: u32, coat: Coat) {
    out.push(Instance { form: coat.form(0), ..instance(shape, at, turn, size, hex(color).extend(1.0), SPIRIT) });
}

/// 두 점 사이를 튀는 꺾인 번개. `beat`가 바뀔 때마다 꼴이 바뀐다.
fn bolt(out: &mut Vec<Instance>, (shape, color): (Shape, u32), from: Vec3, to: Vec3, wide: f32, beat: u32) {
    const PARTS: u32 = 5;
    let point = |i: u32| {
        let shake = |n: u32| random(beat.wrapping_mul(31).wrapping_add(i * 3 + n)) - 0.5;
        let loose = if i.is_multiple_of(PARTS) { 0.0 } else { from.distance(to) * 0.33 };
        from.lerp(to, i as f32 / PARTS as f32) + Vec3::new(shake(0), shake(1), shake(2)) * loose
    };
    for i in 0..PARTS {
        let (a, b) = (point(i), point(i + 1));
        let turn = Quat::from_rotation_arc(Vec3::Y, (b - a).normalize_or(Vec3::Y));
        out.push(instance(shape, (a + b) / 2.0, turn, Vec3::new(wide, a.distance(b) * 1.15, wide), hex(color).extend(1.0), GLOW));
    }
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// 사람이나 작은 창이 비추는 곳에서 이보다 먼 적은 움직이지도 그리지도 않는다.
const FAR: f32 = 60.0;
/// 쫓아오는 적이 집에서 사람을 보는 거리. sim의 `ENEMY_SIGHT`와 같다.
const SIGHT: f32 = 10.0;
/// 사람과 보스의 뼈가 쓸 자리를 남긴다.
const SPARE: usize = 256;

/// 층에 있는 적 모두의 동작.
pub struct Critters {
    bones: Vec<Bones>,
    actors: Vec<Option<Actor>>,
    tick: u32,
}

impl Critters {
    pub fn load() -> Self {
        Self { bones: ALL.iter().map(|s| s.bones()).collect(), actors: vec![], tick: 0 }
    }

    /// 층을 옮기면 모두 잊는다.
    pub fn clear(&mut self) {
        self.actors.clear();
    }

    /// 규칙이 한 틱 나아간 뒤와, 대화나 문으로 멈춘 동안 틱마다 부른다.
    pub fn tick(&mut self, world: &World) {
        let enemies = &world.level.enemies;
        if world.tick < self.tick || self.actors.len() != enemies.len() {
            self.actors = enemies.iter().map(|_| None).collect();
        }
        // 규칙이 멈춘 동안에는 지난 틱의 알림이 그대로 남아 있다.
        let fresh = world.tick != self.tick;
        self.tick = world.tick;
        let people = || world.players.iter().flatten().filter(|p| p.active()).map(|p| p.pos);
        let focus: Vec<Vec3> = world.players.iter().flatten().map(|p| p.pos).chain(world.cinema(1.0).map(|pose| pose.target)).collect();
        let room = world.level.floor.as_ref().zip(world.room());
        let mut count = [0; 5];
        for (n, (e, slot)) in enemies.iter().zip(&mut self.actors).enumerate() {
            let nth = &mut count[e.kind as usize];
            let species = pick(world.place(), e.kind, *nth);
            *nth += 1;
            if room.is_some_and(|(floor, room)| floor.room(e.pos) != room) || !focus.iter().any(|p| p.distance(e.pos) < FAR) {
                *slot = None;
                continue;
            }
            let near = |from: Vec3, reach: f32| people().filter(|p| p.distance(from) < reach).min_by(|a, b| a.distance(e.pos).total_cmp(&b.distance(e.pos)));
            let mut hurt = world.notices.iter().filter(|n| fresh && n.tick == world.tick && matches!(n.event, Event::Hurt(_))).map(|n| n.pos);
            let fact = Fact {
                at: e.pos,
                alive: e.alive,
                asleep: e.ball.is_some(),
                hp: e.hp,
                prey: if e.kind.fights() { near(e.pos, SIGHT * 1.4) } else if e.kind == EnemyKind::Chaser { near(e.home, SIGHT) } else { near(e.pos, SIGHT * 0.7) },
                hurt: hurt.find(|p| p.distance(e.pos) < sim::RADIUS + FOOT * e.kind.bulk() + 0.1),
                stage: e.stage(),
                aim: e.aim,
                bulk: e.kind.bulk(),
            };
            let bones = &self.bones[species as usize];
            // 사람은 길의 뒤쪽에서 오므로 처음에는 그쪽을 본다.
            let heading = || yaw(-world.level.view(world.level.progress(e.pos)));
            slot.get_or_insert_with(|| Actor::new(species, bones, n as u32 * 17 + 3, heading(), &fact)).step(bones, &fact);
        }
    }

    /// 잠든 `n`번째 적이 몸을 만 정도(0~1). 막이 그만큼 조여든다.
    pub fn curl(&self, n: usize) -> f32 {
        self.actors.get(n).and_then(Option::as_ref).map_or(1.0, |a| (a.mood.since * 5.0).min(1.0))
    }

    pub fn draw(&self, s: &mut Stage, world: &World, t: f32) {
        for (e, actor) in world.level.enemies.iter().zip(&self.actors) {
            let Some(a) = actor else { continue };
            let bones = &self.bones[a.species as usize];
            // 넘치면 그리지 않는다. 뒤에 그릴 사람의 뼈가 모자라면 안 된다.
            if s.bones.len() + bones.names.len() + SPARE > MAX_BONES {
                return;
            }
            let at = e.prev_pos.lerp(e.pos, t);
            if e.alive || e.ball.is_some() {
                shadow(s.out, world, at, e.kind.bulk() * if e.alive { 1.1 } else { 1.5 });
            }
            a.draw(bones, s, at, e.ball.as_ref().map_or(Quat::IDENTITY, |b| b.prev_turn.slerp(b.turn, t)), t);
        }
    }
}

/// 도(度)로 적은 회전. 눈처럼 몸에 붙일 것을 기울일 때 쓴다.
fn tilt(x: f32, y: f32, z: f32) -> Quat {
    Quat::from_euler(EulerRot::YXZ, y.to_radians(), x.to_radians(), z.to_radians())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shapes::{Meshes, Vertex, build};
    use sim::castle::PLACES;

    /// 모형의 정점을 지금 자세로 옮긴다.
    fn posed(vertices: &[Vertex], look: &Look) -> Vec<Vec3> {
        let bent = |v: &Vertex| v.joints.iter().zip(v.weights).map(|(&j, w)| look.skin[usize::from(j)].transform_point3(v.position) * f32::from(w) / 255.0).sum();
        vertices.iter().map(bent).collect()
    }

    /// 뼈 이름과 동작이 모두 맞고, 서 있는 몸은 맞는 크기와 비슷하고, 자는 몸은 막 안에 든다.
    #[test]
    fn every_spirit_moves_and_fits() {
        let Meshes { vertices, ranges, .. } = build();
        for species in ALL {
            let bones = species.bones();
            let range = &ranges[species.shape() as usize];
            let mesh = &vertices[range.start as usize..range.end as usize];
            assert!(mesh.len() <= 9500 * 3 && bones.names.len() <= 20, "{species:?}: 삼각형 {}, 뼈 {}", mesh.len() / 3, bones.names.len());
            assert!(mesh.iter().all(|v| v.joints.iter().all(|&j| usize::from(j) < bones.names.len()) && v.weights.iter().map(|&w| u32::from(w)).sum::<u32>().abs_diff(255) < 4), "{species:?}");
            let shape = |a: &Actor| posed(mesh, &Look::new(&bones, &a.now.pose, [0.0; 2], Mat4::IDENTITY));

            let mut fact = Fact { alive: true, hp: 20.0, bulk: 1.0, ..Fact::default() };
            let mut a = Actor::new(species, &bones, 7, 0.0, &fact);
            let mut last: Option<Vec<Vec3>> = None;
            let mut go = |a: &mut Actor, fact: &mut Fact, state: State, ticks: u32| {
                for _ in 0..ticks {
                    a.step(&bones, fact);
                    fact.hurt = None;
                    let (mut out, mut skin) = (vec![], vec![]);
                    a.draw(&bones, &mut Stage { out: &mut out, bones: &mut skin }, fact.at, Quat::IDENTITY, 0.5);
                    assert!(out.iter().all(|i| i.model.is_finite() && i.color.is_finite()), "{species:?} {state:?}");
                    let now: Vec<Vec3> = bones.place(&a.now.pose).iter().map(|m| m.w_axis.truncate()).collect();
                    assert!(now.iter().all(|p| p.length() < 2.0), "{species:?} {state:?}: 뼈가 날아갔다");
                    if let Some(last) = &last {
                        let (n, far) = now.iter().zip(last).map(|(p, q)| p.distance(*q)).enumerate().max_by(|a, b| a.1.total_cmp(&b.1)).expect("뼈");
                        assert!(far < 0.35, "{species:?} {state:?}: {}가 한 틱에 {far:.2} 튀었다", bones.names[n]);
                    }
                    last = Some(now);
                    let low = shape(a).iter().map(|p| p.y).fold(0.0, f32::min);
                    assert!(low > -0.80, "{species:?} {state:?}: 바닥을 뚫는다 {low:.2}");
                }
                assert_eq!(a.mood.state, state, "{species:?}");
            };

            go(&mut a, &mut fact, State::Idle, 90);
            let stand = shape(&a);
            let (low, high) = stand.iter().fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(low, high), &p| (low.min(p), high.max(p)));
            assert!((-0.68..-0.2).contains(&low.y) && high.y > 0.35 && high.x - low.x > 0.95, "{species:?}: {low} {high}");
            assert!(stand.iter().all(|p| p.length() < 1.12), "{species:?}가 너무 멀리 뻗는다");

            fact.prey = Some(Vec3::Z * 6.0);
            go(&mut a, &mut fact, State::Notice, 10);
            for _ in 0..80 {
                fact.at += Vec3::Z * 4.0 * DT;
                let state = if a.mood.state == State::Notice && a.mood.since + DT < State::Notice.long() { State::Notice } else { State::Run };
                go(&mut a, &mut fact, state, 1);
            }
            go(&mut a, &mut fact, State::Run, 1);
            fact.hurt = Some(fact.at + Vec3::X);
            go(&mut a, &mut fact, State::Attack, 20);
            fact.hp = 5.0;
            go(&mut a, &mut fact, State::Flinch, 20);
            (fact.alive, fact.asleep, fact.hp) = (false, true, 0.0);
            for _ in 0..4 {
                go(&mut a, &mut fact, State::Sleep, 60);
                let far = shape(&a).iter().map(|p| p.length()).fold(0.0, f32::max);
                // 막은 출렁일 때 14%까지 눌린다.
                assert!(far * CURLED < crate::anim::FILM * 0.86, "{species:?}: 자는 몸이 막을 뚫는다 {far:.2}");
            }
            // 공이 터지면 몸 없이 조각만 흩어지고, 둥지에서 다시 나온다.
            fact.asleep = false;
            go(&mut a, &mut fact, State::Death, 1);
            assert!(swell(&a.mood).is_none());
            (fact.alive, fact.hp) = (true, 20.0);
            go(&mut a, &mut fact, State::Wake, 25);
            fact.alive = false;
            go(&mut a, &mut fact, State::Death, 60);
            let (mut out, mut skin) = (vec![], vec![]);
            a.draw(&bones, &mut Stage { out: &mut out, bones: &mut skin }, fact.at, Quat::IDENTITY, 1.0);
            // 저장한 것을 불러와도 다시 죽지 않는다.
            Actor::new(species, &bones, 7, 0.0, &fact).draw(&bones, &mut Stage { out: &mut out, bones: &mut skin }, fact.at, Quat::IDENTITY, 1.0);
            assert!(out.is_empty() && skin.is_empty(), "{species:?}가 죽은 뒤에도 남는다");
        }
    }

    #[test]
    fn every_place_has_two_of_each_kind() {
        for place in PLACES.into_iter().chain([Place::Rooms, Place::Shop]) {
            let [a, b, c, d] = [(EnemyKind::Chaser, 4), (EnemyKind::Chaser, 7), (EnemyKind::Spiky, 0), (EnemyKind::Spiky, 1)].map(|(kind, n)| pick(place, kind, n) as usize);
            assert_eq!([a % 4, b % 4, c % 4, d % 4], [0, 1, 2, 3], "{place:?}");
            assert!([b, c, d].iter().all(|n| n / 4 == a / 4));
        }
    }

    /// 디딘 발은 몸이 나아간 만큼 뒤로 밀려 바닥에서 미끄러지지 않는다.
    #[test]
    fn planted_feet_do_not_slide() {
        let spot = |gone: f32| step(gone / 1.5, 0.4, 1.5).0 - gone;
        (1..58).for_each(|i| assert!((spot(i as f32 * 0.01) - spot(0.0)).abs() < 1e-4));
        assert!((step(0.999, 0.4, 1.5).0 - step(0.0, 0.4, 1.5).0).abs() < 0.01);
        assert!(step(1.0 - f32::EPSILON / 2.0, 0.34, 1.0).1 >= 0.0);

        // 몸이 기울고 틀어지는 것까지 더해, 달리는 동안 바닥에 닿은 발바닥이 제자리에 있는지 본다.
        let Meshes { vertices, ranges, .. } = build();
        for species in ALL {
            let bones = species.bones();
            let range = &ranges[species.shape() as usize];
            let mesh = &vertices[range.start as usize..range.end as usize];
            let mut fact = Fact { alive: true, hp: 20.0, bulk: 1.0, ..Fact::default() };
            let mut a = Actor::new(species, &bones, 7, 0.0, &fact);
            let mut run = || {
                fact.at += Vec3::NEG_Z * 4.0 * DT;
                a.step(&bones, &fact);
                let model = Mat4::from_rotation_translation(Quat::from_rotation_y(a.now.yaw), fact.at);
                posed(mesh, &Look::new(&bones, &a.now.pose, [0.0; 2], Mat4::IDENTITY)).into_iter().map(|p| model.transform_point3(p)).collect()
            };
            let ran: Vec<Vec<Vec3>> = (0..210).map(|_| run()).skip(90).collect();
            for (n, name) in bones.names.iter().enumerate() {
                let own = |i: &usize| mesh[*i].position.y < -0.5 && mesh[*i].joints.iter().zip(mesh[*i].weights).any(|(&j, w)| usize::from(j) == n && w > 200);
                let foot: Vec<usize> = (0..mesh.len()).filter(own).collect();
                if !["Leg", "Hind", "Arm", "Fore", "Hand", "Foot", "Paw", "Hoof"].iter().any(|k| name.starts_with(k)) || foot.is_empty() {
                    continue;
                }
                let mut slid: Vec<f32> = vec![];
                for pair in ran.windows(2) {
                    let touch = foot.iter().filter(|&&i| pair[0][i].y.max(pair[1][i].y) < -0.585);
                    slid.extend(touch.map(|&i| (pair[1][i] - pair[0][i]).with_y(0.0).length() / DT / 4.0));
                }
                slid.sort_by(f32::total_cmp);
                let middle = slid.get(slid.len() / 2).copied().unwrap_or(0.0);
                assert!(middle < 0.15, "{species:?} {name}: 디딘 발이 달리는 빠르기의 {:.0}%로 미끄러진다", middle * 100.0);
            }
        }
    }
}
