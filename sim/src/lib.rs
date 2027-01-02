//! 게임 규칙. 창, GPU, 음향에 의존하지 않는다.

pub mod arena;
pub mod ball;
pub mod belfry;
pub mod boss;
pub mod camera;
pub mod castle;
pub mod chat;
pub mod cinema;
pub mod clock;
pub mod crystal;
pub mod current;
pub mod folk;
pub mod garden;
pub mod glass;
pub mod heart;
pub mod keep;
pub mod throne;
pub mod hub;
pub mod level;
pub mod rooms;
pub mod roof;
pub mod rpg;
pub mod save;
pub mod shop;
pub mod sign;
#[cfg(test)]
mod solo;
/// 처음부터 다시 만든 일곱 곳. 층마다 지켜야 할 규칙을 보는 시험이 이 차례로 돈다.
#[cfg(test)]
pub(crate) const FLOORS: [Place; 7] = [Place::Roof, Place::Well, Place::Belfry, Place::Glass, Place::Keep, Place::Steeple, Place::Summit];
pub mod spell;
pub mod steeple;
pub mod story;
pub mod summit;
pub mod tale;
pub mod tips;
pub mod turn;
pub mod well;
pub mod works;

use glam::{Quat, Vec2, Vec3};
use ball::{BALL_RADIUS, BALL_TICKS};
pub use camera::Camera;
use camera::View;
use castle::Place;
use rpg::{Bubble, Element, Event, Hero, Notice, Party, Skill, WEAPONS, Ware};
use spell::Spell;
use story::{Scene, Talk};
use level::{EnemyKind, Gate, Level, Look, Switch, SwitchKind};
use shop::Way;
use works::Deed;

pub const DT: f32 = 1.0 / 60.0;
pub const RADIUS: f32 = 0.5;

// 이동감 조절값. 단위는 m, s.
const RUN_SPEED: f32 = 12.0;
const MAX_SPEED: f32 = 20.0;
const ACCEL: f32 = RUN_SPEED / 1.2;
const BRAKE: f32 = 30.0;
const TURN: f32 = 30.0;
const ROLL_TURN: f32 = 12.0;
const STOP: f32 = 18.0;
const AIR_STOP: f32 = 4.0;
const OVERSPEED_DRAG: f32 = 1.5;
const ROLL_DRAG: f32 = 0.8;
const RUN_SLOPE: f32 = 0.4;
const GRAVITY: f32 = 30.0;
const JUMP_SPEED: f32 = 13.4; // 높이 약 3m
/// 공을 굴리려고 발을 구르는 모습을 보여 주는 시간.
pub const STOMP_TICKS: u32 = 25;
/// 구른 발이 땅에 닿을 때까지의 틱.
pub const STOMP_HIT: u32 = 6;
/// 2단 점프로 구르는 모습을 보여 주는 시간.
pub const FLIP_TICKS: u32 = 22;
const FALL_SPEED: f32 = 30.0;
const GRACE_TICKS: u32 = 6; // 코요테 타임과 점프 버퍼
const FLOOR_NORMAL_Y: f32 = 0.7;
const SNAP: f32 = 0.4;

// 전투 조절값.
const AIM_RANGE: f32 = 25.0;
const AIM_COS: f32 = 0.6; // 정면에서 약 53도까지 자동으로 겨눈다
const POUND_SPEED: f32 = 28.0;
/// 내려찍어 맞히는 반지름.
pub const POUND_RADIUS: f32 = 3.5;
const BOUNCE_SPEED: f32 = 10.0;
const ROLL_KILL_SPEED: f32 = 8.0;
/// 체력이 저절로 줄어드는 빠르기(초당).
const DRAIN: f32 = 0.6;
/// 새 방은 길어서 천천히 준다.
const ROOMS_DRAIN: f32 = 0.3;
const FRUIT: f32 = 10.0;
/// 마당에서 산 바구니의 한 끼가 채우는 체력의 몫.
const MEAL: f32 = 0.5;
const BIG_FRUIT: f32 = 30.0;
pub const FRUIT_TICKS: u32 = 1200;
const FRUIT_REACH: f32 = 1.3;
/// 알림을 화면에 남겨 두는 틱.
pub const NOTICE_TICKS: u32 = 60;
/// 무기를 바꾼 뒤 고리를 보여 주는 틱.
pub const RING_TICKS: u32 = 50;
/// 원소를 바꾼 몸이 변신하는 틱. 그동안 아무 조작도 듣지 않는다.
pub const MORPH_TICKS: u32 = 45;
/// 움켜쥔 가슴을 펼치며 포효하는 틱. 이때 옷이 바뀐다.
pub const MORPH_BURST: u32 = 18;
/// 고리를 빠르게 돌리는 동안 변신하지 않게, 이만큼 머물러야 바뀐다.
const SETTLE_TICKS: u32 = 12;
/// 이보다 오래 누르고 있으면 스틱으로 고른다.
pub const RING_HOLD: u32 = 12;
/// 고리가 돌 때 틱마다 남는 각도의 비율.
const RING_EASE: f32 = 0.8;
const STUN_TICKS: u32 = 20;
pub const INVULNERABLE_TICKS: u32 = 90;
const ENEMY_RADIUS: f32 = 0.6;
const ENEMY_SPEED: f32 = 4.0;
const ENEMY_SIGHT: f32 = 10.0;
const ENEMY_LEASH: f32 = 3.0;

// 특수 동작 조절값.
pub const GRAB_RADIUS: f32 = 2.2;
pub(crate) const CRATE_RADIUS: f32 = 0.6;
const CRATE_RETURN_TICKS: u32 = 240;
const THROW_RANGE: f32 = 22.0;
const THROW_TIME: f32 = 0.9;
const TOSS_DISTANCE: f32 = 7.0;
const HOOK_RANGE: f32 = 18.0;
const HOOK_SPEED: f32 = 24.0;
const HOOK_TICKS: u32 = 60;
const GLIDE_FALL: f32 = 3.0;
/// 중력을 이기고 활공을 밀어 올리는 바람.
const WIND_LIFT: f32 = 75.0;
const WIND_SPEED: f32 = 9.0;
/// 누구나 띄우는 바람기둥이 올리는 빠르기.
const HOIST_SPEED: f32 = 11.0;
/// 고리에 닿은 뒤에도 이만큼은 점프로 튀어 나갈 수 있다.
const LAUNCH_TICKS: u32 = 15;
const LAUNCH_RISE: f32 = 12.0;
const DASH_SPEED: f32 = 34.0;
/// 대시가 끝나도 적어도 이 속력은 남는다.
const DASH_EXIT_SPEED: f32 = 16.0;
pub const DASH_TICKS: u32 = 10;
const DASH_COOLDOWN: u32 = 40;
/// 벽에 붙어 미끄러지는 빠르기.
const SLIDE_SPEED: f32 = 3.0;
const KICK_RISE: f32 = 12.5; // 높이 약 2.6m. 장화를 신어도 갱의 크기에 맞게 그대로다.
/// 벽 쪽으로 기울인 채 차면 가까이, 아니면 멀리 뛴다.
const KICK_NEAR: f32 = 6.0;
const KICK_FAR: f32 = 9.0;
/// 찬 뒤 조작이 멈추는 틱과, 그 뒤 방향을 빨리 바꿀 수 있는 틱.
const KICK_LOCK: u32 = 8;
const KICK_RETURN: u32 = 26;
/// 거친 벽의 꼭대기가 이보다 가까우면 벽 쪽으로 미는 것만으로 짚고 올라선다.
const LEDGE_REACH: f32 = 1.4;
const LEDGE_RISE: f32 = 9.6; // 약 1.5m

// 협동 조절값.
const FALL_DEPTH: f32 = 12.0;
/// 그물 아래 이만큼 안에 바닥이 있으면 일부러 내려가는 것으로 본다.
const NET_DROP: f32 = 4.0;
/// 이보다 높은 데서 떨어진 사람은 받지 않는다. 우물에 들어온 사람은 동료가 있는 바닥까지 떨어져야 한다.
const NET_REACH: f32 = 10.0;
/// 그물에 실려 돌아가는 틱.
const NET_TICKS: u32 = 45;
/// 방 문을 지날 때 어두워졌다 밝아지는 틱.
/// 동료가 쏴 주지 않으면 이만큼 기다린다.
const BUBBLE_TICKS: u32 = 180;
const SOLO_BUBBLE_TICKS: u32 = 60;
const LAG_DISTANCE: f32 = 100.0;
/// 쉬던 사람이 이만큼 누르고 있으면 깨어난 것이고, 이만큼 가까우면 다시 만난 것이다.
const WAKING: u32 = 30;
const MEETING: f32 = 4.0;
/// 한 사람이 두 발판을 번갈아 밟을 수 없을 만큼 짧다.
const PLATE_TICKS: u32 = 30;
const SOLO_PLATE_TICKS: u32 = 600;
const PLATE_RADIUS: f32 = 1.6;
const ORB_REACH: f32 = 1.8;
/// 바퀴의 가운데에서 이 안에 든 공이 바퀴를 멈춘다. 바퀴는 방의 깊이만큼 길어 깊이는 보지 않는다.
const WEDGE_REACH: f32 = 1.2;
const GATE_TICKS: f32 = 40.0;
const TOUCH_RADIUS: f32 = 3.0;
/// 층을 깬 뒤 다음 곳으로 가기까지. 마지막 층은 엔딩을 오래 보여 준다.
const LEAVE_TICKS: u32 = 240;
const ENDING_TICKS: u32 = 1500;

#[derive(Clone, Copy, Default, Debug)]
pub struct Input {
    /// 화면 기준. x는 오른쪽, y는 앞쪽.
    pub stick: Vec2,
    /// 이번 틱에 화면을 돌린 만큼(라디안). x는 오른쪽, y는 위쪽.
    pub look: Vec2,
    /// 돌려 둔 화면을 구역의 방향으로 되돌린다.
    pub center: bool,
    pub jump: bool,
    pub roll: bool,
    pub attack: bool,
    pub special: bool,
    pub dash: bool,
    /// 다음 무기로 바꾼다. 누르고 있으면 고리가 열려 스틱으로 고른다.
    pub swap: bool,
    /// 설정 메뉴를 여닫는다. 여는 동안 게임은 멈춘다.
    pub menu: bool,
    /// 능력치와 가방의 창을 여닫는다. 메뉴처럼 게임이 멈춘다.
    pub sheet: bool,
    /// 고른 원소의 스킬. 물줄기는 누르는 동안 나온다.
    pub spell: bool,
    /// 혼자일 때 짝의 스킬.
    pub other: bool,
    /// 배운 다음 원소로 바꾼다.
    pub next: bool,
    /// 바로 고른 원소.
    pub pick: Option<Element>,
    /// 고른 원소로 변신하느라 멈추지 않는다. 지름길이 없는지 가장 날랜 사람으로 잴 때 쓴다.
    #[cfg(test)]
    pub swift: bool,
}

impl Input {
    /// 모든 버튼을 누르고 있는 모습. 들어올 때 누른 버튼에 무슨 동작이 들어 있든 새로 눌린 것으로 보지 않게 한다.
    const GRIP: Self = Self { jump: true, roll: true, attack: true, special: true, dash: true, swap: true, menu: true, sheet: true, spell: true, other: true, next: true, ..Self::IDLE };
    /// 아무것도 누르지 않은 모습.
    pub const IDLE: Self = Self { stick: Vec2::ZERO, look: Vec2::ZERO, center: false, jump: false, roll: false, attack: false, special: false, dash: false, swap: false, menu: false, sheet: false, spell: false, other: false, next: false, pick: None, #[cfg(test)] swift: false };
}

/// 메뉴의 줄. 소리와 화면은 규칙이 모르므로 `World::wishes`로 넘긴다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Choice {
    Stat(rpg::Stat),
    Drain,
    Music,
    Effects,
    Screen,
    /// 컨트롤러의 연결을 보고 버튼을 바꾸는 화면을 연다.
    Pads,
    /// 구역마다 바뀌는 화면을 쓰지 않고 뒤에서만 따라간다.
    Calm,
    /// 안뜰로 돌아간다. 층에서 한 일은 사라진다.
    Home,
    Quit,
}

/// 화면이 바뀌는 새 방에서만 마지막 줄까지 보인다. `World::rows`를 쓴다.
pub const MENU: [Choice; 8] = [
    Choice::Drain,
    Choice::Music,
    Choice::Effects,
    Choice::Screen,
    Choice::Pads,
    Choice::Home,
    Choice::Quit,
    Choice::Calm,
];

/// 능력치 창의 줄.
pub const SHEET: [Choice; 3] = [Choice::Stat(rpg::Stat::Power), Choice::Stat(rpg::Stat::Vigor), Choice::Stat(rpg::Stat::Breath)];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    Active,
    /// 안전한 자리로 돌아가는 중.
    Bubble { ticks: u32 },
}

/// 캐릭터별 특수 동작. 걸 수 있는 고리가 있으면 둘 다 갈고리가 먼저다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Special {
    /// 1P: 땅에서는 상자를 들고 던진다. 공중에서는 내려찍어 주변의 적을 모두 쓰러뜨린다.
    /// 대시로 적을 들이받는다.
    Strength,
    /// 2P: 공중에서 누르고 있으면 활공한다. 대시로 적을 통과한다.
    Glide,
}

#[derive(Clone, Debug)]
pub struct Player {
    pub pos: Vec3,
    pub prev_pos: Vec3,
    pub vel: Vec3,
    pub facing: Vec3,
    /// 밟고 있는 면의 법선.
    pub ground: Option<Vec3>,
    pub rolling: bool,
    pub state: State,
    pub special: Special,
    /// 내려찍는 중.
    pub pounding: bool,
    /// 날아가고 있는 고리와 걸린 시간.
    pub hook: Option<(Vec3, u32)>,
    pub gliding: bool,
    /// 고리에서 점프로 튀어 나갈 수 있는 남은 틱.
    pub launch_window: u32,
    /// 튀어 나간 뒤 잔상을 그리는 남은 틱.
    pub launched: u32,
    /// 대시가 끝날 때까지 남은 틱.
    pub dash: u32,
    /// 공중에서는 땅이나 고리에 닿을 때까지 한 번만 쓴다.
    dash_ready: bool,
    dash_cooldown: u32,
    /// 대시가 끝나면 돌아갈 속력.
    dash_from: f32,
    pub invulnerable: u32,
    held: Input,
    coyote: u32,
    jump_buffer: u32,
    /// 2단 점프가 남아 있는지.
    air_jump: bool,
    pub flip: u32,
    /// 마지막으로 닿은 거친 벽의 법선과 아직 찰 수 있는 틱.
    wall: Option<(Vec3, u32)>,
    /// 붙어서 미끄러지고 있는 벽의 법선.
    pub sliding: Option<Vec3>,
    /// 벽을 찬 뒤 조작이 온전히 돌아올 때까지 남은 틱.
    pub kick: u32,
    /// 잠긴 버튼이나 매끈한 벽을 다시 알릴 때까지 남은 틱.
    refused: u32,
    /// 지금 닿아 있는 이정표의 번호.
    camp: Option<usize>,
    /// 밟고 선 공이 구르는 속도.
    pub ride: Option<Vec3>,
    /// 실려 가는 바람길과, 내린 뒤 다시 실리지 않는 남은 틱.
    pub stream: Option<current::Ride>,
    /// 정원의 활주로를 타고 있으면 그 자세.
    pub grind: Option<Grind>,
    pub(crate) adrift: u32,
    /// 건너편에 닿는 바람길에서 끝나기 전에 내렸으면, 땅을 디딜 때까지 그 착지 자리의 번호.
    pub(crate) bound: Option<usize>,
    /// 밀고 있는 공의 가운데까지. 공이 막혀 움직이지 않아도 버티고 있으면 있다.
    pub push: Option<Vec3>,
    /// 공을 굴리려고 발을 구른 뒤 남은 틱. 동작에만 쓴다.
    pub stomp: u32,
    /// 스틱을 기울인 쪽. 공을 밀고 튼다.
    wish: Vec3,
    /// 점프 버튼을 떼면 상승을 끊을 수 있는 상태.
    jump_rising: bool,
    pub stun: u32,
    /// 다시 쏠 수 있을 때까지 남은 틱.
    pub cooldown: u32,
    /// 무기 고리를 보여 줄 남은 틱.
    pub ring: u32,
    /// 고리가 열린 뒤 흐른 틱.
    pub ring_age: u32,
    /// 고리가 아직 덜 돈 칸 수. 0이면 고른 무기가 맨 앞에 와 있다.
    spin: f32,
    /// 무기 바꾸기를 누르고 있는 틱. `RING_HOLD`를 넘으면 스틱으로 고른다.
    pub swapping: u32,
    /// 고리를 돌리는 스틱이 기운 쪽.
    tilt: i32,
    /// 변신이 끝날 때까지 남은 틱.
    pub morph: u32,
    /// 원소를 새로 골랐으면 그 전에 입던 것과, 변신하기까지 남은 틱.
    dress: Option<(Option<Element>, u32)>,
    /// 이번 틱에 움직이는 상자가 싣고 간 만큼. 그림이 상자와 함께 움직이게 `prev_pos`에서 뺀다.
    borne: Vec3,
    /// 떨어지면 돌아올 자리.
    safe: Vec3,
    /// 마지막으로 디딘 땅의 높이.
    stood: f32,
    /// 원소 스킬을 다시 쓸 수 있을 때까지 남은 틱.
    pub spell_wait: u32,
    /// 마지막으로 쓴 스킬과 그 틱. 동작에만 쓴다.
    pub cast: Option<(Spell, u32)>,
    /// 뿜고 있는 물줄기의 끝.
    pub jet: Option<Vec3>,
    /// 날려져서 스틱이 듣지 않는 남은 틱.
    pub thrown: u32,
    /// 땅을 떠난 뒤 돌풍과 폭발에 이미 날려졌는지. 되풀이해 끝없이 오르지 못하게 한 번씩만 듣는다.
    pub(crate) flung: [bool; 2],
}

/// 레일을 타는 몸. `on`은 두 발이 레일에 닿아 있는지, `lean`은 옮겨 가는 쪽으로 기운 정도(-1~1)다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Grind {
    pub on: bool,
    pub duck: bool,
    pub lean: f32,
    /// 옆 가닥으로 넘어가는 공중제비에서 지난 틱과 이번 틱에 남은 바퀴. 오른쪽이 +다.
    pub flip: [f32; 2],
}

impl Player {
    fn new(pos: Vec3, facing: Vec3, special: Special) -> Self {
        let pos = pos + Vec3::Y * RADIUS;
        Self {
            pos,
            prev_pos: pos,
            vel: Vec3::ZERO,
            facing,
            ground: None,
            rolling: false,
            state: State::Active,
            special,
            pounding: false,
            hook: None,
            gliding: false,
            launch_window: 0,
            launched: 0,
            dash: 0,
            dash_ready: true,
            dash_cooldown: 0,
            dash_from: 0.0,
            invulnerable: 0,
            held: Input::default(),
            coyote: 0,
            jump_buffer: 0,
            air_jump: true,
            flip: 0,
            wall: None,
            sliding: None,
            kick: 0,
            refused: 0,
            camp: None,
            ride: None,
            stream: None,
            grind: None,
            adrift: 0,
            bound: None,
            push: None,
            stomp: 0,
            wish: Vec3::ZERO,
            jump_rising: false,
            stun: 0,
            cooldown: 0,
            ring: 0,
            ring_age: 0,
            spin: 0.0,
            swapping: 0,
            tilt: 0,
            morph: 0,
            dress: None,
            borne: Vec3::ZERO,
            safe: pos,
            stood: pos.y - RADIUS,
            spell_wait: 0,
            cast: None,
            jet: None,
            thrown: 0,
            flung: [false; 2],
        }
    }

    /// 고리가 덜 돈 칸 수. `t`는 두 틱 사이의 위치다.
    pub fn ring_spin(&self, t: f32) -> f32 {
        let before = self.spin / RING_EASE;
        before + (self.spin - before) * t
    }

    pub fn active(&self) -> bool {
        self.state == State::Active
    }

    pub fn speed(&self) -> f32 {
        self.vel.with_y(0.0).length()
    }

    /// 벽을 박차고 나가는 중.
    pub fn kicking(&self) -> bool {
        self.kick > KICK_RETURN
    }

    /// 고른 옷으로 곧 갈아입는지.
    pub fn dressing(&self) -> bool {
        self.dress.is_some()
    }

    fn let_go(&mut self) {
        (self.wall, self.sliding, self.kick, self.ride, self.stream, self.grind) = (None, None, 0, None, None, None);
    }

    fn enter_bubble(&mut self) {
        self.let_go();
        self.morph = 0;
        self.state = State::Bubble { ticks: 0 };
        self.vel = Vec3::ZERO;
        self.ground = None;
        self.rolling = false;
        self.pounding = false;
        self.hook = None;
        self.dash = 0;
        self.gliding = false;
        (self.jet, self.thrown, self.flung) = (None, 0, [false; 2]);
    }

    /// 그물처럼 잠깐만 싸는 방울.
    fn catch(&mut self, solo: bool) {
        self.enter_bubble();
        self.state = State::Bubble { ticks: if solo { SOLO_BUBBLE_TICKS } else { BUBBLE_TICKS } - NET_TICKS };
    }

    fn leave_bubble(&mut self) {
        self.state = State::Active;
        self.invulnerable = INVULNERABLE_TICKS;
        self.pos = self.safe;
        self.stood = self.safe.y - RADIUS;
        (self.coyote, self.jump_buffer, self.stun) = (0, 0, 0);
    }

    fn bounce(&mut self) {
        self.vel.y = BOUNCE_SPEED;
        self.ground = None;
    }

    /// `climbs`면 거친 벽을 찬다. 발동한 내려찍기가 이번 틱에 땅에 닿으면 `true`.
    fn step(&mut self, input: Input, wish: Vec3, level: &Level, climbs: bool) -> bool {
        let special_pressed = input.special && !self.held.special;
        self.coyote = if self.ground.is_some() { GRACE_TICKS } else { self.coyote.saturating_sub(1) };
        self.rolling = input.roll;
        self.kick = self.kick.saturating_sub(1);
        self.stomp = self.stomp.saturating_sub(1);

        let mut flat = self.vel.with_y(0.0);
        // 구르는 공이 몸을 옮기므로 그 위에서는 서 있다. 뛰어내릴 때만 공의 속도를 이어받는다.
        if let Some(ride) = self.ride.take() {
            flat = if self.jump_buffer > 0 { ride } else { Vec3::ZERO };
            self.facing = ride.normalize();
        }
        let steering = wish.length() > 0.1;
        if let Some(n) = self.ground
            && (steering || self.rolling)
        {
            let pull = if self.rolling { 1.0 } else { RUN_SLOPE };
            flat += n.with_y(0.0) * n.y * GRAVITY * pull * DT;
        }
        self.thrown = self.thrown.saturating_sub(1);
        if self.kicking() || self.thrown > 0 {
            // 차자마자 벽 쪽으로 기울인 스틱이 튀어 나가는 힘을 지우지 않게 한다. 날려진 사람도 같다.
        } else if steering {
            let dir = wish.normalize();
            let goal = RUN_SPEED * wish.length();
            let mut along = flat.dot(dir);
            let side = flat - dir * along;
            let turn = if self.rolling { ROLL_TURN } else { TURN };
            let side = side.move_towards(Vec3::ZERO, turn * DT);
            if self.rolling {
                along -= along.signum() * (ROLL_DRAG * DT).min(along.abs());
            } else if along < goal {
                let accel = if along < 0.0 || self.kick > 0 { BRAKE } else { ACCEL };
                along = (along + accel * DT).min(goal);
            } else {
                along = (along - OVERSPEED_DRAG * DT).max(goal);
            }
            flat = dir * along + side;
        } else {
            let drag = match (self.rolling, self.ground) {
                (true, _) => ROLL_DRAG,
                (false, Some(_)) => STOP,
                (false, None) => AIR_STOP,
            };
            flat = flat.move_towards(Vec3::ZERO, drag * DT);
        }
        flat = flat.clamp_length_max(MAX_SPEED);
        // 넉백으로 밀릴 때는 돌아보지 않는다.
        if flat.length() > 0.5 && self.stun == 0 {
            self.facing = flat.normalize();
        }

        let was_grounded = self.ground.take();
        self.sliding = None;
        let beside = (climbs && was_grounded.is_none()).then(|| level.wall_beside(self.pos)).flatten().filter(|w| w.1);
        self.wall = match beside {
            Some((n, _)) => Some((n, GRACE_TICKS)),
            None => self.wall.and_then(|(n, left)| (left > 1).then_some((n, left - 1))),
        };
        let mut up = self.vel.y;
        let jumped = self.jump_buffer > 0 && self.coyote > 0;
        if jumped {
            up = JUMP_SPEED * level.spring;
            self.jump_buffer = 0;
            self.coyote = 0;
            self.jump_rising = true;
        } else if let Some(n) = was_grounded {
            up = -(n.x * flat.x + n.z * flat.z) / n.y;
        } else {
            up = (up - GRAVITY * DT).max(-FALL_SPEED);
            if self.jump_rising && !input.jump && up > 0.0 {
                up *= 0.5;
                self.jump_rising = false;
            }
            let busy = self.hook.is_some() || self.launch_window > 0 || self.pounding || self.dash > 0;
            if let Some((n, _)) = self.wall.filter(|_| !busy && !self.kicking()) {
                let toward = wish.dot(-n) > 0.3;
                if self.jump_buffer > 0 {
                    flat += n * (if toward { KICK_NEAR } else { KICK_FAR } - flat.dot(n));
                    up = KICK_RISE;
                    self.facing = flat.normalize();
                    self.wall = None;
                    self.kick = KICK_LOCK + KICK_RETURN;
                    self.jump_buffer = 0;
                    // 짧게 두드려도 같은 높이로 솟는다. 깎이면 벽 하나를 되풀이해 차서는 오르지 못한다.
                    self.jump_rising = false;
                } else if toward && beside.is_some() && up < 0.0 {
                    let over = self.pos - n + Vec3::Y * (LEDGE_REACH - RADIUS);
                    let ledge = level.ground_below(over).is_some_and(|g| (0.05..LEDGE_REACH).contains(&g.dist));
                    up = if ledge { LEDGE_RISE } else { up.max(-SLIDE_SPEED) };
                    self.sliding = (!ledge).then_some(n);
                }
            }
            // 착지 직전이면 2단 점프를 쓰지 않고 땅 점프로 아껴 둔다.
            let landing = up < 0.0
                && level.ground_below(self.pos).is_some_and(|g| g.dist < RADIUS - up * DT * GRACE_TICKS as f32);
            let free = self.hook.is_none() && self.launch_window == 0 && !self.pounding;
            if self.jump_buffer > 0 && self.air_jump && free && !landing {
                up = JUMP_SPEED * level.spring;
                self.jump_buffer = 0;
                self.air_jump = false;
                self.jump_rising = true;
                self.flip = FLIP_TICKS;
            }
            self.pounding |= special_pressed && self.special == Special::Strength && self.hook.is_none();
        }
        let pounding = self.pounding;
        if pounding {
            flat = Vec3::ZERO;
            up = -POUND_SPEED;
        }
        let wind = level.floor.as_ref().is_some_and(|f| f.lifts(self.pos));
        let whirled = level.floor.as_ref().is_some_and(|f| f.spells.whirls(self.pos));
        let hoisted = !pounding && self.hook.is_none() && (whirled || level.floor.as_ref().is_some_and(|f| f.hoists(self.pos)));
        self.gliding = self.special == Special::Glide && was_grounded.is_none() && input.special && (up < 0.0 || wind);
        if self.gliding {
            up = if wind { (up + WIND_LIFT * DT).min(WIND_SPEED) } else { up.max(-GLIDE_FALL) };
            // 날려진 채로 날개를 펴면 그 빠르기를 이어 간다.
            flat = flat.clamp_length_max(if self.flung[0] { MAX_SPEED } else { RUN_SPEED });
        } else if hoisted {
            // 스킬로 만든 회오리는 뛴 힘을 더해 주지 않고 2단 점프도 돌려주지 않는다. 혼자 높은 갱을 건너뛰지 못하게 한다.
            up = (up + WIND_LIFT * DT).min(if whirled { HOIST_SPEED } else { HOIST_SPEED.max(up) });
            self.jump_rising = false;
            self.air_jump |= !whirled;
        }
        self.vel = flat.with_y(up);
        self.launch_window = self.launch_window.saturating_sub(1);
        self.launched = self.launched.saturating_sub(1);
        self.flip = self.flip.saturating_sub(1);
        if let Some((at, ticks)) = &mut self.hook {
            let to = *at - self.pos;
            *ticks += 1;
            if to.length() < 1.3 || *ticks > HOOK_TICKS {
                // 고리에서 앞으로 튀어 올라 다음 고리를 노릴 수 있다.
                self.vel = self.facing * RUN_SPEED + Vec3::Y * BOUNCE_SPEED;
                self.dash_ready = true;
                self.air_jump = true;
                self.hook = None;
                self.launch_window = LAUNCH_TICKS;
            } else {
                self.vel = to.normalize() * HOOK_SPEED;
                self.facing = to.with_y(0.0).normalize_or(self.facing);
                // 날아가는 동안 누른 점프는 고리에 닿을 때까지 기억한다.
                if self.jump_buffer > 0 {
                    self.jump_buffer = GRACE_TICKS;
                }
            }
        }
        if self.launch_window > 0 && self.jump_buffer > 0 {
            self.vel = (self.facing * MAX_SPEED).with_y(LAUNCH_RISE);
            self.jump_buffer = 0;
            self.launch_window = 0;
            self.launched = 25;
        }

        self.dash_cooldown = self.dash_cooldown.saturating_sub(1);
        if input.dash && !self.held.dash && self.dash_ready && self.dash_cooldown == 0 && !pounding && self.hook.is_none()
        {
            self.dash = DASH_TICKS;
            self.dash_ready = false;
            self.dash_cooldown = DASH_COOLDOWN;
            self.dash_from = flat.length().max(DASH_EXIT_SPEED);
        }
        if self.dash > 0 {
            self.dash -= 1;
            let speed = if self.dash == 0 { self.dash_from } else { DASH_SPEED };
            let flat = self.facing * speed;
            // 땅에서는 경사를 따라가고 공중에서는 높이를 지킨다.
            self.vel = flat.with_y(match was_grounded {
                // 모서리에 닿으면 가파른 땅으로 보인다. 점프보다 빨리 솟지는 않게 한다.
                Some(n) if !jumped => (-(n.x * flat.x + n.z * flat.z) / n.y).min(JUMP_SPEED),
                _ => self.vel.y.max(0.0),
            });
        }

        // 한 번에 반지름의 절반 넘게 움직이지 않아 얇은 상자를 뚫지 않는다.
        let rise = self.vel.y;
        let steps = (self.vel.length() * DT / (RADIUS * 0.5)).ceil().max(1.0);
        let mut rises = false;
        for _ in 0..steps as u32 {
            self.pos += self.vel * DT / steps;
            for block in &level.blocks {
                let Some((n, depth)) = block.push_out(self.pos, RADIUS) else { continue };
                self.pos += n * depth;
                let into = self.vel.dot(n);
                if into <= 0.0 {
                    self.vel -= n * into;
                    if n.y > FLOOR_NORMAL_Y {
                        self.ground = Some(n);
                        rises |= n.y < 0.99 && n.dot(block.rot * Vec3::Y) > 0.999 && wish.dot(n) < 0.0;
                    }
                }
            }
        }

        // 대시로 턱에 부딪힌 힘이 위로 바뀌어 날아오르지 않게 한다.
        if self.dash > 0 {
            self.vel.y = self.vel.y.min(rise.max(0.0));
        }

        // 내리막과 언덕마루에서 발이 뜨지 않게 바닥에 붙인다.
        // 비탈의 발치에서 오르기 시작한 사람은 그대로 둔다. 도로 붙이면 달려오지 않은 사람이 발치에 갇힌다. 옛 층은 그대로다.
        let rises = rises && self.vel.with_y(0.0).length() < RUN_SPEED * 0.5 && level.floor.as_ref().is_some_and(|f| f.place.remade());
        let snap = if was_grounded.is_some() { SNAP } else { 0.03 };
        if !jumped
            && !rises
            && !hoisted
            && self.hook.is_none()
            && (was_grounded.is_some() || self.vel.y <= 0.0)
            && let Some(g) = level.ground_below(self.pos)
            && g.normal.y > FLOOR_NORMAL_Y
            && g.dist <= RADIUS / g.normal.y + snap
            // 가파른 덩굴에 첫발을 올린 사람을 평지로 도로 붙이면 덩굴에 묻혀 제자리에 갇힌다.
            && (g.look == Look::Vine || !level.blocks.iter().any(|b| b.look == Look::Vine && b.push_out(self.pos + Vec3::Y * (RADIUS / g.normal.y - g.dist), RADIUS + 0.02).is_some()))
        {
            self.pos.y += RADIUS / g.normal.y - g.dist;
            self.ground = Some(g.normal);
        }
        if self.ground.is_some() {
            self.jump_rising = false;
            self.pounding = false;
            self.dash_ready = true;
            self.air_jump = true;
            self.flip = 0;
            self.let_go();
            (self.thrown, self.flung) = (0, [false; 2]);
            // 곧 사라질 것 위의 높이는 세지 않는다. 그러지 않으면 떨어질 때 그물이 받지 않는다.
            if !level.ground_below(self.pos).is_some_and(|g| g.look.fleeting()) {
                self.stood = self.pos.y - RADIUS;
            }
            if level.firm(self.pos - Vec3::Y * RADIUS) {
                self.safe = self.pos;
            }
        }
        pounding && self.ground.is_some()
    }
}

#[derive(Clone, Debug)]
pub struct Shot {
    pub pos: Vec3,
    pub prev_pos: Vec3,
    pub owner: usize,
    pub bubble: &'static Bubble,
    damage: f32,
    vel: Vec3,
    pub ticks: u32,
    bounces: u32,
    /// 뚫고 지나간 적은 다시 맞지 않는다.
    hit: Vec<usize>,
}

pub struct World {
    pub level: Level,
    pub players: [Option<Player>; 2],
    /// 1층과 2층에서 둘 가운데 아무것도 누르지 않고 쉬는 틱. 3층부터는 방의 장치가 저마다 센다.
    rest: [u32; 2],
    /// 쉬는 것으로 친 사람과, 1층에서 쉬다 깨어났지만 아직 짝과 떨어져 있는지.
    gone: [bool; 2],
    apart: bool,
    pub cameras: [Camera; 2],
    pub prev_cameras: [Camera; 2],
    /// 두 사람이 한 화면을 보는지. 거리가 아니라 방과 구역이 정한다.
    pub one_screen: bool,
    /// 켜면 옆에서 보는 곳을 빼고 늘 뒤에서 따라간다.
    pub calm: bool,
    /// 문을 지나는 중.
    fade: Option<shop::Fade>,
    /// 상점에 있는 동안 멈춰 있는 바깥.
    outside: Option<shop::Outside>,
    /// 규칙을 멈추고 보여 주는 연출.
    cinema: cinema::Cinema,
    /// 그림이 세운, 눈앞을 가리는 것. 규칙에는 닿지 않고 연출의 눈만 비켜 간다.
    pub clutter: Vec<level::Block>,
    /// 놀이 위에 잠깐 덮어 비추는 화면과 지난 틱과, 움직일 때와 가만히 있을 때 그치는 틱.
    reveal: Option<(View, u32, [u32; 2])>,
    /// 지난 틱에 열려 있던 방 문. 막 불러온 층의 문을 새로 열린 것으로 보지 않게 한다.
    ways: Vec<bool>,
    pub shots: Vec<Shot>,
    pub tick: u32,
    /// 이 층에 들어온 틱.
    entered: u32,
    /// 층을 깨는 데 걸린 틱.
    pub finished: Option<u32>,
    pub falls: u32,
    pub faints: u32,
    pub kills: u32,
    pub heroes: [Hero; 2],
    pub party: Party,
    pub notices: Vec<Notice>,
    pub talk: Option<Talk>,
    /// 메뉴나 능력치 창이 열려 있으면 각자 고르고 있는 `rows`의 줄.
    pub menu: Option<[usize; 2]>,
    /// 열린 것이 설정 메뉴가 아니라 능력치와 가방의 창인지.
    pub sheet: bool,
    /// 능력치 창에서 가방을 펴 놓았으면 각자 고르고 있는 칸. 창을 닫았다 열어도 보던 장이 나온다.
    pub bag: [Option<usize>; 2],
    /// 되돌릴 수 없는 줄을 한 번 누른 사람. 다시 누르면 실행한다.
    pub sure: [bool; 2],
    /// 창과 소리를 다루는 쪽에서 처리할 일. 값은 늘리면 1, 줄이면 -1이다.
    pub wishes: Vec<(Choice, i32)>,
    /// 끄면 체력이 저절로 줄지 않는다.
    pub drain: bool,
    /// 켜면 정해진 곳에서 대화가 시작된다.
    pub story: bool,
    /// 지금 장면에 나와 있는 식구들.
    pub folk: Vec<folk::Stand>,
    told: Vec<Scene>,
    /// 놀이가 멈췄다 막 돌아왔다. 그동안 뗀 손은 뗀 것이 아니다(`summit::hoist`).
    stalled: bool,
    /// 정원과 새 방 가운데 지금 있지 않은 쪽의 상태. 새 방에 있는데 없으면 시험 방이다.
    away: Option<save::Floor>,
    /// 그쪽에서 보낸 틱. 층의 시간처럼 저장하지 않는다.
    away_time: u32,
}

impl World {
    pub fn new(level: Level) -> Self {
        let camera = Camera::new(level.at(3.0), level.view(3.0));
        let skills = level.floor.as_ref().map_or(vec![], |f| f.place.known());
        Self {
            level,
            players: [None, None],
            rest: [0; 2],
            gone: [false; 2],
            apart: false,
            cameras: [camera; 2],
            prev_cameras: [camera; 2],
            one_screen: false,
            calm: false,
            fade: None,
            outside: None,
            cinema: Default::default(),
            clutter: vec![],
            reveal: None,
            ways: vec![],
            shots: vec![],
            tick: 0,
            entered: 0,
            finished: None,
            falls: 0,
            faints: 0,
            kills: 0,
            heroes: Default::default(),
            party: Party { skills, ..Party::default() },
            notices: vec![],
            talk: None,
            menu: None,
            sheet: false,
            bag: [None; 2],
            sure: [false; 2],
            wishes: vec![],
            drain: true,
            story: false,
            folk: vec![],
            told: vec![],
            stalled: false,
            away: None,
            away_time: 0,
        }
    }

    /// 이 능력을 쓸 수 있는지. 시험 코스는 처음부터 모두 준다.
    pub fn can(&self, skill: Skill) -> bool {
        self.level.floor.is_none() || self.party.skills.contains(&skill)
    }

    pub fn solo(&self) -> bool {
        self.players.iter().flatten().count() < 2
    }

    /// `i`가 없거나, 1층이나 2층에서 오래 쉬어 짝이 그 몫까지 하는지.
    pub fn absent(&self, i: usize) -> bool {
        self.players[i].is_none() || self.gone[i]
    }

    /// `i`가 짝의 스킬까지 쓰는지. 짝이 없거나 쉬거나, 쉬다 깨어난 짝과 다시 만나기 전이다.
    pub fn covers(&self, i: usize) -> bool {
        self.absent(1 - i) || self.apart
    }

    /// 한 사람이 두 사람의 몫을 하는지.
    pub fn lone(&self) -> bool {
        self.covers(0) || self.covers(1)
    }

    /// `i`는 쉬는 것이 아니라 제 차례를 기다리고 있었다.
    pub(crate) fn stays(&mut self, i: usize) {
        (self.rest[i], self.gone[i]) = (0, false);
    }

    /// 모두 `there`에 왔는지. 오래 쉬는 짝은 기다리지 않는다.
    pub(crate) fn met(&self, there: impl Fn(&Player) -> bool) -> bool {
        let here = |i: usize| self.players[i].as_ref().is_some_and(&there);
        (0..2).any(here) && (0..2).all(|i| here(i) || self.absent(i))
    }

    /// 쉬는 틱을 센다. 한번 쉬기 시작하면 스치듯 누른 버튼으로는 깨지 않는다. 누가 쉬거나 깨어나면 층의 판도 그 수에 맞춘다.
    fn step_rest(&mut self, inputs: [Input; 2]) {
        let counts = !self.solo() && matches!(self.place(), Place::Roof | Place::Belfry);
        let was = self.lone();
        for (i, h) in inputs.into_iter().enumerate() {
            let still = h.stick.length() < 0.1 && h.look == Vec2::ZERO && h.pick.is_none() && ![h.jump, h.roll, h.attack, h.special, h.dash, h.spell, h.other, h.next, h.swap, h.center, h.menu, h.sheet].contains(&true);
            if !counts {
                self.stays(i);
            } else if !self.players[i].as_ref().is_some_and(Player::active) {
                // 방울에 든 사람의 손은 세지 않는다.
            } else if still {
                self.rest[i] = (self.rest[i] + 1).min(glass::PATIENCE);
                self.gone[i] |= self.rest[i] == glass::PATIENCE;
            } else {
                self.rest[i] = if self.gone[i] { self.rest[i].saturating_sub(glass::PATIENCE / WAKING) } else { 0 };
                self.gone[i] &= self.rest[i] > 0;
            }
        }
        // 1층의 바람은 둘이 나누어 부른다. 짝이 쉬는 사이 앞서간 사람과 뒤에 남은 사람은 다시 만날 때까지 저마다 둘의 몫을 한다.
        let met = || matches!(&self.players, [Some(p), Some(q)] if (p.pos - q.pos).with_y(0.0).length() < MEETING && (p.pos.y - q.pos.y).abs() < 2.0);
        self.apart = counts && self.place() == Place::Roof && (self.apart || self.gone.contains(&true)) && !met();
        if self.lone() != was {
            self.recrew();
        }
    }

    /// 동료가 있으면 동료 옆길에서, 없으면 출발점에서 시작한다.
    pub fn join(&mut self, i: usize) {
        let (s, lane) = match &self.players[1 - i] {
            Some(other) => (self.level.progress(other.pos), -self.level.lane_of(other.pos)),
            None => (3.0, if i == 0 { -1.0 } else { 1.0 }),
        };
        let special = if i == 0 { Special::Strength } else { Special::Glide };
        let mut p = Player::new(self.level.firm_spot(s, lane), self.level.dir(s), special);
        // 저장한 이정표가 있으면 그 옆에서, 가게라면 문 앞에서 시작한다. 벽이 비스듬한 가게도 있다.
        let floor = self.level.floor.as_ref().filter(|_| self.players[1 - i].is_none());
        let door = |f: &castle::Floor| f.doors.first().filter(|_| self.place() == Place::Shop).map(|d| d.pos + Vec3::new(0.0, RADIUS, 1.6));
        if let Some(at) = floor.and_then(|f| f.camp.map(|c| f.camps[c] + Vec3::new(1.4, RADIUS, 1.0)).or_else(|| door(f))) {
            (p.pos, p.prev_pos, p.safe, p.stood) = (at, at, at, at.y - RADIUS);
        }
        // 높은 층에서는 동료가 마지막으로 디딘 단에, 고래를 탄 동료에게는 그 등에 선다. 나루에 서면 고래가 되돌아온다.
        let whale = self.level.floor.as_ref().and_then(|f| f.whale);
        if let Some(other) = self.players[1 - i].as_ref().filter(|o| self.level.tall() || whale.is_some_and(|k| k.bears(o.safe))) {
            let up = Vec3::Y * RADIUS;
            let at = self.level.beside(other.safe - up) + up;
            (p.pos, p.prev_pos, p.safe, p.stood) = (at, at, at, at.y - RADIUS);
        }
        // 들어올 때 누른 버튼이 메뉴를 열거나 대사를 넘기지 않게 한다.
        p.held = Input::GRIP;
        // 둥근 마당에서는 가운데를, 감아 오르는 탑에서는 길이 가는 쪽을 보고 시작해야 길이 가는 쪽으로 돈다.
        let ahead = match self.place() {
            Place::Well => well::inward(p.pos),
            Place::Belfry => belfry::ahead(self.level.floor_mut(), p.pos),
            Place::Glass => glass::ahead(self.level.floor_mut(), p.pos),
            Place::Keep => keep::ahead(self.level.floor_mut(), p.pos),
            Place::Steeple => steeple::ahead(self.level.floor_mut(), p.pos),
            Place::Summit => summit::ahead(&self.level, p.pos),
            _ => self.level.view(s),
        };
        if matches!(self.place(), Place::Belfry | Place::Glass | Place::Keep | Place::Steeple | Place::Summit) {
            p.facing = ahead;
        }
        self.cameras[i] = Camera::new(p.pos, ahead);
        self.prev_cameras[i] = self.cameras[i];
        self.players[i] = Some(p);
        if self.place() == Place::Keep {
            keep::part(self);
        }
        if self.place() == Place::Steeple {
            steeple::part(self);
        }
        if let Some(room) = self.room() {
            self.reveal(room);
        }
        self.heroes[i].recover();
        // 1P가 먼저 들어와 대화가 열렸으면 2P의 대사를 넣어 다시 시작한다.
        if !self.solo() && self.talk.as_ref().is_some_and(|t| t.scene == Scene::Start) {
            self.talk = Some(Talk::new(Scene::Start, false));
        }
        self.recrew();
    }

    /// 사람 수에 맞는 판으로 바꾼다. 상점에 있으면 멈춰 있는 바깥도 바꾼다.
    fn recrew(&mut self) {
        let solo = self.lone();
        self.level.recrew(solo);
        if let Some(outside) = &mut self.outside {
            outside.level.recrew(solo);
        }
    }

    /// 지금 있는 층. 시험 코스는 층이 아니다.
    pub fn place(&self) -> Place {
        self.level.floor.as_ref().map_or(Place::Hub, |f| f.place)
    }

    /// 층을 깬 뒤 흐른 초.
    pub fn since(&self, finished: u32) -> f32 {
        (self.tick - self.entered - finished) as f32 * DT
    }

    /// 이 층에서 보낸 틱.
    pub fn time(&self) -> u32 {
        self.finished.unwrap_or(self.tick - self.entered)
    }

    /// 다른 층을 처음 모습으로 만들어 들어간다. 이미 가진 무기는 놓여 있지 않다.
    pub fn enter(&mut self, place: Place) {
        (self.away, self.away_time) = (None, 0);
        self.open(place, None, false);
    }

    /// `--rooms`로 연 시험 방인지. 정원과 이어져 있지 않고 저장하지 않는다.
    pub fn trial(&self) -> bool {
        self.place() == Place::Rooms && self.away.is_none()
    }

    /// 정원과 새 방 사이를 오간다. 떠나는 쪽의 상태를 남겨 두고, 다 끝낸 방은 다음에 처음부터 한다.
    fn cross(&mut self, to: Place) {
        let here = save::Floor::of(&self.level).filter(|_| self.finished.is_none());
        let time = if here.is_some() { self.time() } else { 0 };
        let there = self.away.take();
        self.open(to, there.as_ref(), true);
        self.entered = self.tick - self.away_time;
        (self.away, self.away_time) = (here, time);
        let door = self.level.floor.as_ref().and_then(|f| f.doors.iter().find(|d| d.to == Place::Rooms)).map(|d| d.pos);
        for (i, side) in [(0, -0.9), (1, 0.9)] {
            let Some(p) = &mut self.players[i] else { continue };
            // 누르고 있던 버튼으로 문을 다시 지나지 않게 한다.
            p.held.special = true;
            if let Some(door) = door {
                p.pos = door + Vec3::new(side, RADIUS, 1.4);
                (p.prev_pos, p.safe) = (p.pos, p.pos);
                self.cameras[i] = Camera::new(p.pos, self.level.view(self.level.progress(p.pos)));
                self.prev_cameras[i] = self.cameras[i];
            }
        }
        self.cut_cameras();
    }

    fn open(&mut self, place: Place, saved: Option<&save::Floor>, linked: bool) {
        // 이긴 뒤 층을 마치기 전에 메뉴로 나와도 이긴 것이다.
        let (from, won) = (self.place(), self.finished.is_some() || self.level.floor.as_ref().and_then(|f| f.boss.as_ref()).is_some_and(|b| b.hp <= 0.0));
        self.level = save::build(place, saved, linked, &self.party, &self.told);
        if place == Place::Hub {
            hub::arrive(&mut self.level, from);
            let trove = &self.party.trove;
            self.level.floor_mut().coins.retain(|c| !trove.contains(&c.round().as_ivec3().to_array()));
        }
        if from.remade() && !place.remade() {
            // 옛 층의 이야기는 새 층의 사람들 것이 아니다.
            self.story = false;
        }
        if place == Place::Well {
            well::arrive(&mut self.level, from, won);
        }
        self.folk.clear();
        self.shots.clear();
        self.notices.clear();
        self.finished = None;
        self.entered = self.tick;
        (self.menu, self.fade, self.reveal, self.outside) = (None, None, None, None);
        self.cinema = Default::default();
        self.ways.clear();
        let joined = self.players.each_ref().map(Option::is_some);
        self.players = [None, None];
        for i in (0..2).filter(|&i| joined[i]) {
            self.join(i);
            self.heroes[i].hp = self.heroes[i].max_hp();
        }
        // 문이 열릴 때나 들어서자마자 대화가 열릴 때 화면은 이미 제자리에 있다.
        self.cut_cameras();
    }

    /// 패드가 빠지거나 창을 떠나면 멈춘다.
    pub fn pause(&mut self) {
        if self.menu.is_none() && self.players.iter().any(Option::is_some) {
            (self.menu, self.sheet, self.sure) = (Some([0; 2]), false, [false; 2]);
        }
    }

    /// 다시 이은 패드의 첫 버튼이 메뉴를 누르지 않게 한다.
    pub fn regrip(&mut self, i: usize) {
        if let Some(p) = &mut self.players[i] {
            p.held = Input::GRIP;
        }
    }

    pub fn leave(&mut self, i: usize) {
        self.players[i] = None;
        self.recrew();
    }

    pub fn step(&mut self, inputs: [Input; 2]) {
        self.prev_cameras = self.cameras;
        if self.players.iter().all(Option::is_none) {
            return;
        }
        self.land();
        if self.step_fade(inputs) || self.step_talk(inputs) || self.step_reel(inputs) || self.step_menu(inputs) {
            return;
        }
        // 우물 마당의 이긴 장면이나 유리홀의 장미창을 보는 동안에는 화면에 없는 몸이 걷지 않는다.
        let inputs = if self.level.floor.as_ref().is_some_and(|f| f.well.holds() || f.glass.gallery.holds()) { [Input::IDLE; 2] } else { inputs };
        self.unfilm();
        self.tick += 1;
        self.fly_home();
        self.notices.retain(|n| self.tick - n.tick < n.event.ticks());
        self.level.spring = if self.party.has(Ware::Boots) { 1.2 } else { 1.0 };
        self.step_rest(inputs);
        self.step_devices();
        for (i, input) in inputs.into_iter().enumerate() {
            self.step_player(i, input);
        }
        self.step_shop();
        self.step_floor();
        self.step_crates();
        self.step_balls();
        self.step_nests();
        self.step_enemies();
        self.step_boss();
        self.step_hazards();
        self.step_shots();
        self.step_health();
        self.step_sign();
        self.pull_up_straggler();

        let end = self.level.length() - 2.0;
        let ready = self.level.floor.as_ref().is_none_or(|f| !matches!(f.place, Place::Hub | Place::Shop | Place::Well) && f.boss.as_ref().is_none_or(|b| b.hp <= 0.0 && f.signed));
        // 받은 상을 읽기 전에 완주 판이 가리지 않게 한다.
        let ready = ready && !self.notices.iter().any(|n| matches!(n.event, Event::Prize(..)));
        let here = |p: &Player| p.active() && self.level.progress(p.pos) >= end;
        let people = || self.players.iter().flatten();
        // 새 층에서는 끝에 닿은 사람이 가만히 있는 짝을 오래 기다리지 않는다.
        let held = self.place().remade() && people().any(here) && people().all(|p| here(p) || glass::resting(p));
        let waited = self.level.floor.as_ref().map_or(0, |f| if held { f.waited + 1 } else { 0 });
        let all = self.met(here) || waited > glass::PATIENCE;
        if let Some(floor) = &mut self.level.floor {
            floor.waited = waited;
        }
        let arrived = match self.level.floor.as_ref().and_then(|f| f.last) {
            Some(bell) => self.level.group_on(bell, self.tick),
            // 옥좌의 마지막 문은 가만히 서야 열린다.
            None if self.place() == Place::Throne => self.level.floor.as_ref().is_some_and(|f| f.throne.still >= throne::spire::HUSH),
            // 옛 성은 두레박이 사람을 싣고 올라야 끝난다.
            None if self.place() == Place::Keep => self.level.floor.as_ref().is_some_and(|f| f.fort.foot.lift >= 1.0),
            None => all || self.level.floor.as_ref().is_some_and(|f| f.steeple.stage.waited > steeple::PATIENCE),
        };
        // 출구에 선 채로 보스를 이기면, 진 보스의 말이 끝난 뒤에 층을 마친다. 그러지 않으면 마지막 대화가 사라진다.
        if ready && self.finished.is_none() && self.talk.is_none() && arrived {
            self.finished = Some(self.tick - self.entered);
            if self.place() == Place::Rooms {
                // 마지막 종이 바람을 돌려준다.
                self.clear(Place::Rooms, Vec3::ZERO);
            }
            if self.place() == Place::Throne {
                self.tell(Scene::Ending);
            } else if self.place() == Place::Garden && ![Place::Clock, Place::Crystal].iter().any(|p| self.party.cleared.contains(p)) {
                // 출구 대신 메뉴로 돌아갔다면, 불이나 물을 찾은 뒤에는 어울리지 않는 말이다.
                self.tell(Scene::Exit);
            }
        }
        if let Some(time) = self.finished
            && self.level.floor.is_some()
        {
            let wait = match self.place() { Place::Throne => ENDING_TICKS, Place::Summit => summit::CREDITS, _ => LEAVE_TICKS };
            if self.talk.is_none() && self.tick - self.entered > time + wait {
                if self.trial() {
                    // 시험 방은 배운 것과 센 것까지 지우고 처음부터 다시 한다.
                    (self.party, self.heroes) = Default::default();
                    (self.falls, self.faints, self.kills) = (0, 0, 0);
                    self.enter(Place::Rooms);
                } else {
                    if self.place() == Place::Summit {
                        // 다시 오르면 처음부터 다시 묻고 답한다.
                        self.told.retain(|s| !summit::tale::fades(*s));
                    }
                    let end = self.level.length() - 1.0;
                    self.go(Way::Floor(self.place().next()), self.level.at(end), -self.level.dir(end));
                }
                return;
            }
        }
        self.step_cameras();
    }

    /// 성에서 처음 겪는 일이면 대화를 시작하고 `true`.
    fn tell(&mut self, scene: Scene) -> bool {
        let new = self.story && self.level.floor.is_some() && self.talk.is_none() && !self.told.contains(&scene);
        let new = new && Talk::any(scene, self.solo());
        if new {
            self.told.push(scene);
            self.talk = Some(Talk::new(scene, self.solo()));
        }
        new
    }

    /// 대화 중이면 `true`. 점프나 공격으로 넘기고 대시로 건너뛴다.
    fn step_talk(&mut self, inputs: [Input; 2]) -> bool {
        self.hand_over();
        keep::tale::perform(self);
        keep::supper::perform(self);
        if self.talk.is_some() {
            steeple::duel::after(self);
        }
        let Some(talk) = &mut self.talk else { return false };
        // 변신하다 말이 시작되면 말이 끝난 뒤까지 묶어 두지 않는다.
        self.players.iter_mut().flatten().for_each(|p| p.morph = 0);
        if talk.wait > 0 {
            let beaten = matches!(talk.scene, Scene::Won(Place::Roof | Place::Belfry | Place::Glass));
            let struck = beaten && talk.fallen() == Some(0);
            let relit = talk.scene == Scene::Sight(Place::Roof, 0);
            talk.wait -= 1;
            let landed = beaten && talk.wait == 0 && talk.opening();
            let leaving = talk.leaving().is_some();
            let averting = talk.scene == Scene::Won(Place::Belfry) && tale::pause(talk.scene, talk.at()) > 0;
            if talk.over() && (talk.wait == 0 || leaving && cinema::pressed(&self.players, inputs)) {
                self.talk = None;
            }
            if leaving {
                self.fly_home();
            }
            if averting {
                self.avert();
            }
            if landed {
                // 내려서는 것을 멀리서 보았으니, 말하는 얼굴은 다가가서 본다.
                self.unfilm();
            }
            if struck {
                self.gather();
            }
            if relit {
                // 수문이 마저 열리는 동안 등이 도로 붙는다. 꺼진 것을 알아볼 만큼 늦춘다.
                let slow = self.talk.as_ref().is_some_and(|t| t.wait % 3 == 0);
                self.step_gates(|_, g| slow && g.group == roof::gutter::LOW);
            }
            self.hold(inputs);
            self.roll(1);
            self.frame_talk();
            return true;
        }
        talk.ticks += 1;
        talk.age += 1;
        let (mut next, mut skip) = (false, false);
        let mut presses = [false; 2];
        for ((p, input), press) in self.players.iter().zip(inputs).zip(&mut presses) {
            let Some(p) = p else { continue };
            *press = input.jump && !p.held.jump || input.attack && !p.held.attack;
            // 지하실의 토막과 밥상의 밤은 건너뛰지 못한다. 대시도 다음 말로 넘긴다.
            let dash = input.dash && !p.held.dash;
            let whole = matches!(talk.scene, Scene::Cellar(_) | Scene::Supper);
            *press |= dash && whole;
            next |= *press;
            skip |= dash && !whole;
        }
        // 서로의 등을 건네는 대사는 저마다 제 단추를 눌러야 넘어간다.
        next = talk.give(self.players.each_ref().map(Option::is_some), presses).unwrap_or(next);
        if skip || next && !talk.advance() {
            self.talk = None;
        } else if talk.over() && let [Some(a), Some(b)] = &mut self.players {
            // 남은 침묵에서 둘은 서로를 본다.
            let way = (b.pos - a.pos).with_y(0.0).normalize_or(a.facing);
            (a.facing, b.facing) = (way, -way);
        }
        self.hold(inputs);
        self.roll(1);
        self.frame_talk();
        true
    }

    /// 새 방에서는 정원으로 돌아간다. 안뜰을 찾기 전에는 안뜰로 돌아갈 수 없다.
    pub fn can_go_home(&self) -> bool {
        // 돌을 놓고 나면 걸어 내려올 길뿐이다.
        if self.place() == Place::Summit {
            return !self.level.group_on(summit::SET, self.tick);
        }
        // 새로 짓는 층은 옛 정원을 끝냈는지와 상관없이 우물 마당으로 돌아간다.
        matches!(self.place(), Place::Roof | Place::Belfry | Place::Glass | Place::Keep | Place::Steeple) || self.place() == Place::Rooms && !self.trial() || !matches!(self.place(), Place::Rooms | Place::Hub | Place::Shop | Place::Well) && self.level.floor.is_some() && self.party.cleared.contains(&Place::Garden)
    }

    /// 메뉴나 능력치 창이 열려 있으면 `true`.
    fn step_menu(&mut self, inputs: [Input; 2]) -> bool {
        // 끝 층의 이름을 넘기는 Start가 메뉴까지 열어 이름을 멈추지 않는다. 패드가 빠져 이미 열린 것은 닫을 수 있다.
        if self.menu.is_none() && self.finished.is_some() && self.place() == Place::Summit {
            return false;
        }
        let tapped = |button: fn(&Input) -> bool| self.players.iter().zip(&inputs).any(|(p, input)| p.as_ref().is_some_and(|p| button(input) && !button(&p.held)));
        // Select를 모르는 컨트롤러도 메뉴에서 무기 바꾸기를 눌러 능력치 창으로 건너갈 수 있다.
        let sheet = tapped(|i| i.sheet) || self.menu.is_some() && !self.sheet && tapped(|i| i.swap);
        if sheet || tapped(|i| i.menu) {
            // 설정을 보다가 능력치 버튼을 누르면 닫지 않고 창만 바꾼다.
            let open = self.menu.is_none() || sheet && !self.sheet;
            (self.menu, self.sheet, self.sure) = (open.then_some([0; 2]), sheet, [false; 2]);
            // 여닫는 틱에도 멈춰 있어야 메뉴 버튼이 다음 틱에 다시 눌린 것으로 보이지 않는다.
            self.hold(inputs);
            return true;
        }
        let choices = self.rows();
        let Some(rows) = &mut self.menu else { return false };
        let mut home = false;
        let mut taken = [None; 2];
        for i in 0..2 {
            let Some(held) = self.players[i].as_ref().map(|p| p.held) else { continue };
            let tilt = |v: f32| if v.abs() > 0.5 { v.signum() as i32 } else { 0 };
            let (now, before) = (inputs[i].stick, held.stick);
            if self.sheet && inputs[i].swap && !held.swap {
                self.bag[i] = if self.bag[i].is_some() { None } else { Some(0) };
                continue;
            }
            if let Some(cell) = self.bag[i].as_mut().filter(|_| self.sheet) {
                let step = |now: f32, before: f32| if tilt(now) != tilt(before) { tilt(now) } else { 0 };
                let (wide, high) = (rpg::BAG_WIDE as i32, (rpg::BAG_CELLS / rpg::BAG_WIDE) as i32);
                let (x, y) = (*cell as i32 % wide + step(now.x, before.x), *cell as i32 / wide - step(now.y, before.y));
                *cell = (y.rem_euclid(high) * wide + x.rem_euclid(wide)) as usize;
                if inputs[i].jump && !held.jump
                    && let Some(&rpg::Ware::Weapon(weapon)) = rpg::BAG.get(*cell)
                    && self.party.weapons.contains(&weapon)
                {
                    taken[i] = Some(weapon);
                }
                continue;
            }
            if tilt(now.y) != tilt(before.y) && tilt(now.y) != 0 {
                rows[i] = (rows[i] as i32 - tilt(now.y)).rem_euclid(choices.len() as i32) as usize;
                self.sure[i] = false;
            }
            let turned = if tilt(now.x) != tilt(before.x) { tilt(now.x) } else { 0 };
            let pressed = inputs[i].jump && !held.jump;
            let choice = choices[rows[i]];
            match choice {
                Choice::Music | Choice::Effects if pressed || turned != 0 => self.wishes.push((choice, if pressed { 1 } else { turned })),
                _ if !pressed => {}
                Choice::Stat(stat) => _ = self.heroes[i].raise(stat),
                Choice::Drain => self.drain = !self.drain,
                Choice::Home | Choice::Quit if !self.sure[i] => self.sure[i] = true,
                Choice::Home => home = true,
                _ => self.wishes.push((choice, 1)),
            }
        }
        for (i, weapon) in taken.into_iter().enumerate() {
            if let Some(weapon) = weapon {
                self.wield(i, weapon);
            }
        }
        if home && self.can_go_home() {
            // 심장에서 그만두면 옥좌가 아니라 안뜰이다.
            let home = if self.place() == Place::Heart { Place::Hub } else { self.place().next() };
            // 문 없이 떠나므로 걸어갈 자리도 없다.
            self.go(Way::Floor(home), Vec3::INFINITY, Vec3::Z);
            self.menu = None;
        }
        self.hold(inputs);
        true
    }

    /// 둘 다 방 문의 `side` 쪽 앞에 세운다. 버블에 싸인 사람은 그대로 싸인 채 옮긴다.
    fn pass(&mut self, door: usize, side: usize) {
        let door = &mut self.level.floor_mut().passages[door];
        door.used = true;
        let (at, out) = door.ends[side];
        // 상자는 그 방의 퍼즐이므로 두고 간다.
        self.level.crates.iter_mut().for_each(|c| c.held = false);
        self.level.floor_mut().garden.trip = None;
        // 너새의 층계에서는 옆에서 보아도 겹치지 않게 앞뒤로 엇갈려 오른다.
        let stage = at == garden::nest::START;
        for (p, way) in self.players.iter_mut().zip([-1.0, 1.0]) {
            let Some(p) = p else { continue };
            p.grind = None;
            p.seat(at + out * if stage { 1.6 - way * 0.5 } else { 1.2 } + out.cross(Vec3::Y) * way * 0.9 + Vec3::Y * RADIUS, out);
        }
        // 보던 쪽으로 앞을 정하는 화면이 떠난 방의 쪽을 이어받아 뒤를 보지 않게 한다.
        self.cameras.iter_mut().for_each(|c| c.dir = out);
        // 앞 방에서 비출 것은 두고 간다.
        self.cinema.drop_cues();
        self.cut_cameras();
    }

    /// 규칙이 멈춰 있는지. 두 틱 사이를 그리면 떨린다.
    pub fn paused(&self) -> bool {
        self.talk.is_some() || self.menu.is_some() || self.fade.is_some() || self.cinema.filming()
    }

    /// 메뉴나 능력치 창에 보이는 줄.
    pub fn rows(&self) -> &'static [Choice] {
        if self.sheet {
            &SHEET
        } else if self.level.tall() { &MENU } else { &MENU[..MENU.len() - 1] }
    }

    /// 두 사람이 있는 방. 방이 하나로 이어진 예전 층에서는 가리지 않는다.
    pub fn room(&self) -> Option<usize> {
        let floor = self.level.floor.as_ref().filter(|_| self.level.tall())?;
        self.players.iter().flatten().next().map(|p| floor.room(p.pos))
    }

    /// 방 문이 열려 있는지. 한 번 지난 문은 다시 닫히지 않아 돌아올 길이 남는다.
    pub fn passable(&self, door: &castle::Passage) -> bool {
        door.used || door.skill.is_none_or(|s| self.can(s)) && door.group.is_none_or(|g| self.level.group_on(g, self.tick))
    }

    /// 멈춘 동안 누른 버튼이 끝나자마자 점프나 공격이 되지 않게 한다.
    fn hold(&mut self, inputs: [Input; 2]) {
        self.stalled = true;
        for (p, input) in self.players.iter_mut().zip(inputs) {
            let Some(p) = p else { continue };
            p.held = input;
            p.swapping = 0;
            p.jump_buffer = 0;
            p.cooldown = p.cooldown.max(10);
        }
    }

    /// 층을 끝내고, 건너뛴 능력을 마저 배웠다고 알린다.
    fn clear(&mut self, place: Place, at: Vec3) {
        let known = self.party.skills.len();
        self.party.clear(place);
        for skill in self.party.skills[known..].to_vec() {
            self.notify(Event::Learned(skill), at);
        }
    }

    fn notify(&mut self, event: Event, pos: Vec3) {
        match event {
            Event::Learned(_) => self.cue(cinema::Cue::Learned),
            Event::Secret => self.cue(cinema::Cue::Secret(pos)),
            _ => {}
        }
        self.notices.push(Notice { event, pos, tick: self.tick });
    }

    /// 적에게 피해를 준다. 쓰러지면 경험치와 동전을 얻는다. `soft`면 넓은 층에서는 쓰러지는 대신 잠든다.
    fn strike(&mut self, enemy: usize, damage: f32, soft: bool) {
        let e = &mut self.level.enemies[enemy];
        if !e.alive {
            return;
        }
        let dealt = damage.min(e.hp);
        e.hp -= dealt;
        e.alive = e.hp > 0.0;
        let (pos, alive, kind) = (e.pos, e.alive, e.kind);
        // 몸의 한가운데가 아니라 때린 사람을 향한 겉에서 번쩍인다.
        let near = self.players.iter().flatten().map(|p| p.pos).min_by(|a, b| a.distance(pos).total_cmp(&b.distance(pos)));
        let skin = near.map_or(Vec3::ZERO, |p| (p - pos).clamp_length_max(ENEMY_RADIUS));
        self.notify(Event::Damage(dealt), pos + skin);
        if alive {
            return;
        }
        if soft && self.level.tall() {
            self.lull(enemy);
        }
        // 둥지에서 다시 나온 적은 아무것도 주지 않는다.
        if std::mem::replace(&mut self.level.enemies[enemy].paid, true) {
            return;
        }
        self.kills += 1;
        if self.level.floor.is_some() {
            self.party.purse += castle::BOUNTY;
            (0..castle::BOUNTY).for_each(|_| self.notify(Event::Coin, pos));
        }
        self.gain(rpg::enemy(kind).1);
    }

    fn gain(&mut self, xp: u32) {
        let levels = self.party.gain(xp);
        if levels > 0 {
            for hero in &mut self.heroes {
                hero.points += levels;
                hero.hp = hero.max_hp();
            }
            let at: Vec<Vec3> = self.players.iter().flatten().map(|p| p.pos).collect();
            at.into_iter().for_each(|pos| self.notify(Event::LevelUp, pos));
        }
    }

    /// 과일, 저절로 줄어드는 체력, 기절.
    fn step_health(&mut self) {
        let tick = self.tick;
        let drain = if self.level.tall() { ROOMS_DRAIN } else { DRAIN };
        let basket = if self.party.has(Ware::Basket) { 1.5 } else { 1.0 };
        // 외상을 갚을 때까지 과일은 반만 듣는다.
        let owed = if self.party.debt > 0 { 0.5 } else { 1.0 };
        for i in 0..2 {
            let Some(p) = self.players[i].as_mut().filter(|p| p.active()) else { continue };
            let pos = p.pos;
            let hero = &mut self.heroes[i];
            // 안뜰과 상점에서는 쉬어 갈 수 있고, 보스전에서는 서두르지 않아도 된다.
            let calm = |f: &castle::Floor| matches!(f.place, Place::Hub | Place::Shop | Place::Well | Place::Summit) || f.fighting().is_some();
            let resting = self.finished.is_some() || self.level.floor.as_ref().is_some_and(calm);
            if self.drain && !resting {
                hero.hp -= drain * DT;
            }
            if hero.hp <= 0.0 {
                hero.hp = 0.0;
                p.enter_bubble();
                // 성에서는 물러난 자리가 벽 너머일 수 있다.
                if self.level.floor.is_none() {
                    p.safe = self.level.run_up(p.safe - Vec3::Y * RADIUS) + Vec3::Y * RADIUS;
                }
                self.faints += 1;
                self.notify(Event::Faint, pos);
                continue;
            }
            let full = hero.hp >= hero.max_hp() - 1.0;
            let ripe = |f: &&mut level::Fruit| !full && f.ripe_at <= tick && f.pos.distance(pos) < FRUIT_REACH;
            if let Some(fruit) = self.level.fruits.iter_mut().find(ripe) {
                fruit.ripe_at = tick + FRUIT_TICKS;
                let healed = hero.heal(if fruit.big { BIG_FRUIT } else { FRUIT } * basket * owed);
                self.notify(Event::Heal(healed), pos);
            }
        }
    }

    fn step_devices(&mut self) {
        self.step_spells();
        let solo = self.solo();
        let alone = [0, 1].map(|i| self.covers(i));
        let post = self.level.floor.as_ref().and_then(|f| f.spells.pillar.as_ref()).map(|p| p.foot + Vec3::Y * 0.5);
        let hold = if solo { SOLO_PLATE_TICKS } else { PLATE_TICKS };
        for switch in self.level.switches.iter_mut().filter(|s| s.kind == SwitchKind::Plate) {
            // 쉬는 짝의 곁에 있는 사람에게만 혼자 밟는 자리가 하나 더 듣는다.
            let steps = |(p, alone): (&Option<Player>, bool)| p.as_ref().is_some_and(|p| p.ground.is_some() && spots(switch, alone).any(|at| on_plate(p.pos, at)));
            let pressed = self.players.iter().zip(alone).any(steps) || spots(switch, solo).any(|at| {
                post.is_some_and(|p| on_plate(p, at))
                    || self.level.crates.iter().any(|c| !c.held && on_plate(c.pos, at))
                    // 굴러 지나가는 공은 무게가 실리지 않는다. 짝이 멈춰 세워야 한다.
                    || self.level.enemies.iter().any(|e| e.ball.as_ref().is_some_and(|b| b.grounded && b.roll.is_none()) && on_plate(e.pos, at))
            });
            if pressed {
                switch.on_until = self.tick + switch.hold.unwrap_or(hold);
            }
        }
        let timed = |s: &&mut Switch| s.kind.struck() && s.hold.is_some() && s.on_until < self.tick;
        self.level.switches.iter_mut().filter(timed).for_each(|s| s.on_until = 0);
        self.step_orbs();
        self.step_currents();
        let mut fresh: Vec<usize> = self.level.gates.iter().filter(|g| g.latch && g.t == 0.0 && self.level.group_on(g.group, self.tick)).map(|g| g.group).collect();
        // 발판을 밟는 동안만 열리는 방 문은 밟을 때마다 비추지 않는다.
        let ways: Vec<bool> = self.level.floor.iter().flat_map(|f| &f.passages).map(|d| d.group.is_some_and(|g| self.level.group_on(g, u32::MAX))).collect();
        let doors = self.level.floor.iter().flat_map(|f| &f.passages);
        fresh.extend(ways.iter().zip(&self.ways).zip(doors).filter(|((now, before), _)| **now && !**before).filter_map(|(_, d)| d.group));
        self.ways = ways;
        fresh.into_iter().for_each(|group| self.show_off(group));
        // 비출 문은 화면이 간 다음에 움직인다.
        let held: Vec<bool> = self.level.gates.iter().map(|g| self.cinema.holds(g)).collect();
        self.step_gates(|n, _| !held[n]);
        let Some(floor) = &mut self.level.floor else { return };
        for m in &mut floor.movers {
            let Some(arm) = &mut m.arm else { continue };
            // 타고 건너는 동안에는 멎지 않아 한가운데에 갇히지 않는다.
            let deck = &self.level.blocks[m.block];
            let rides = |p: &Player| p.ground.is_some() && (p.pos.y - deck.center.y - deck.half.y - RADIUS).abs() < 0.4 && deck.overlap(p.pos, RADIUS + 0.2).is_some();
            let ridden = arm.lean > arm.leans[1] * 0.6 && self.players.iter().flatten().any(rides);
            let on = ridden || arm.groups.iter().any(|g| self.level.switches.iter().any(|s| s.group == *g && s.on_until >= self.tick));
            let goal = arm.leans[usize::from(on)];
            arm.lean += (goal - arm.lean).clamp(-0.005, 0.005);
        }
        let Some(floor) = &self.level.floor else { return };
        // 아직 나타나지 않은 발판은 닿지 않는 곳에 둔다.
        let away = |m: &castle::Mover| if m.group.is_none_or(|g| self.level.group_on(g, self.tick)) { 0.0 } else { 1000.0 };
        let movers = floor.movers.iter().map(|m| (m.block, m.at(self.tick) - Vec3::Y * away(m)));
        let sprouts = floor.sprouts.iter().map(|s| (s.block, s.next(self.level.blocks[s.block].center, self.tick)));
        let moved: Vec<_> = movers.chain(sprouts).collect();
        moved.into_iter().for_each(|(block, to)| self.carry(block, to));
        self.step_whale();
        self.step_stage();
        self.step_drum();
        self.step_wheel();
        self.step_works();
        // 구르거나 떠 있거나 사람과 겹친 공은 위에서만 단단하다.
        for e in &self.level.enemies {
            let Some(ball) = &e.ball else { continue };
            let block = &mut self.level.blocks[ball.block];
            let inside = self.players.iter().flatten().any(|p| block.overlap(p.pos, RADIUS - 0.02).is_some());
            block.look = Look::Ball(ball.roll.is_some() || !ball.grounded || inside);
        }
    }

    fn step_gates(&mut self, moves: impl Fn(usize, &Gate) -> bool) {
        for i in 0..self.level.gates.len() {
            let on = self.level.group_on(self.level.gates[i].group, self.tick);
            let gate = &mut self.level.gates[i];
            if !moves(i, gate) {
                continue;
            }
            let open = on || (gate.latch && gate.t >= 1.0);
            let step = if open { 1.0 } else { -1.0 } / GATE_TICKS;
            gate.t = (gate.t + step).clamp(0.0, 1.0);
            self.level.blocks[gate.block].center = gate.closed.lerp(gate.open, gate.t);
        }
    }

    /// 구슬에 닿으면 배우고, 바퀴 밑에 공이 끼면 멈춘다.
    fn step_orbs(&mut self) {
        let mut learned = vec![];
        for s in self.level.switches.iter_mut().filter(|s| s.on_until == 0) {
            let on = match s.kind {
                SwitchKind::Orb(_) => self.players.iter().flatten().any(|p| p.active() && p.pos.distance(s.pos) < ORB_REACH),
                SwitchKind::Wedge => self.level.enemies.iter().any(|e| {
                    let way = e.pos - s.pos;
                    e.ball.is_some() && way.x.abs() < WEDGE_REACH && (0.0..1.5).contains(&way.y)
                }),
                _ => false,
            };
            if on {
                s.on_until = u32::MAX;
                learned.extend(if let SwitchKind::Orb(skill) = s.kind { Some((skill, s.pos)) } else { None });
            }
        }
        for (skill, at) in learned {
            // 다시 온 방에서는 이미 배운 것일 수 있다.
            self.party.learn(skill);
            self.notify(Event::Learned(skill), at);
        }
    }

    /// 발판을 옮기고 위에 선 사람도 함께 옮긴다.
    fn carry(&mut self, block: usize, to: Vec3) {
        let b = &mut self.level.blocks[block];
        let by = to - b.center;
        for p in self.players.iter_mut().flatten().filter(|p| p.active() && p.ground.is_some()) {
            if b.holds(p.pos) {
                p.pos += by;
            }
        }
        // 발판이나 다른 공 위에 놓인 공도 옮긴다.
        let loaded = |p: Vec3| b.ray_down(p).is_some_and(|(dist, _)| (dist - BALL_RADIUS).abs() < 0.1);
        let load: Vec<_> = self.level.enemies.iter().filter_map(|e| Some((e.ball.as_ref()?.block, e.pos))).filter(|l| loaded(l.1)).collect();
        b.center = to;
        for (block, at) in load {
            self.carry(block, at + by);
        }
        if let Some(e) = self.level.enemies.iter_mut().find(|e| e.ball.as_ref().is_some_and(|b| b.block == block)) {
            e.pos = to;
        }
    }

    fn step_player(&mut self, i: usize, input: Input) {
        let solo = self.solo();
        let camera = self.cameras[i];
        let side = camera.zone.and_then(|n| self.view(n));
        let [kicks, doubles, beast, hooks, dashes, pounds] =
            [Skill::WallKick, Skill::DoubleJump, Skill::Beast, Skill::Hook, Skill::Dash, Skill::Pound].map(|s| self.can(s));
        let Some(p) = &mut self.players[i] else { return };
        p.refused = p.refused.saturating_sub(1);
        p.spell_wait = p.spell_wait.saturating_sub(1);
        p.jet = None;
        let before = p.held;
        p.prev_pos = p.pos - p.borne;
        p.invulnerable = p.invulnerable.saturating_sub(1);
        p.cooldown = p.cooldown.saturating_sub(1);
        if let State::Bubble { ticks } = &mut p.state {
            *ticks += 1;
            let done = *ticks >= if solo { SOLO_BUBBLE_TICKS } else { BUBBLE_TICKS };
            p.pos = p.pos.lerp(p.safe + Vec3::Y * 2.0, 0.08);
            p.held = input;
            (p.ring, p.swapping) = (0, 0);
            if done {
                let at = p.pos;
                p.leave_bubble();
                self.heroes[i].recover();
                self.notify(Event::Pop(1.0), at);
            }
            return;
        }
        if self.grind(i, input) {
            return;
        }
        let input = self.spar(i, input);
        self.step_morph(i);
        // 꼭대기의 계단은 나란히 걸어 내려온다. 뛰지도 구르지도 않는다.
        let pace = summit::pace(self, i);
        let input = pace.map_or(input, |by| Input { stick: input.stick.clamp_length_max(1.0) * by, jump: false, roll: false, dash: false, ..input });
        let Some(p) = &mut self.players[i] else { return };
        if let Some(by) = pace {
            // 내리막이 미는 만큼 빨라지지 않는다.
            p.vel = p.vel.with_y(0.0).clamp_length_max(RUN_SPEED * by).with_y(p.vel.y);
        }
        p.grind = None;

        let pressed = input.jump && !p.held.jump;
        p.jump_buffer = if pressed { GRACE_TICKS } else { p.jump_buffer.saturating_sub(1) };
        let control = if p.stun > 0 {
            if pressed && let Some(floor) = &mut self.level.floor {
                garden::nest::wriggle(floor, i);
            }
            p.stun -= 1;
            p.jump_buffer = 0;
            Input::default()
        } else if p.morph > 0 {
            p.jump_buffer = 0;
            Input::default()
        } else {
            input
        };
        let mut control = control;
        let mut locked = if control.dash && !p.held.dash && !dashes {
            Some(Skill::Dash)
        } else {
            (control.roll && !p.held.roll && !beast).then_some(Skill::Beast)
        };
        control.dash &= dashes;
        control.roll &= beast;
        p.air_jump &= doubles;
        // 하나뿐이면 고를 것이 없으니 걸음을 멈추지 않는다.
        control.swap &= self.party.weapons.len() > 1;
        p.ring = p.ring.saturating_sub(1);
        p.ring_age = if p.ring > 0 { p.ring_age + 1 } else { 0 };
        // 멈추거나 비틀거리는 동안 누르고 있던 것은 새로 누른 것으로 치지 않는다.
        let pressed = control.swap && !p.held.swap;
        p.swapping = if pressed { 1 } else if control.swap && p.swapping > 0 { p.swapping + 1 } else { 0 };
        let mut by = i32::from(pressed);
        if p.swapping > RING_HOLD {
            // 고르는 동안에는 스틱이 고리를 돌리고 몸은 선다.
            let tilt = |v: f32| if v.abs() > 0.5 { v.signum() as i32 } else { 0 };
            by = if tilt(control.stick.x) != p.tilt { tilt(control.stick.x) } else { 0 };
            p.tilt = tilt(control.stick.x);
            control.stick = Vec2::ZERO;
        } else {
            // 달리던 채로 열어도 저절로 돌지 않는다.
            p.tilt = if control.stick.x.abs() > 0.5 { control.stick.x.signum() as i32 } else { 0 };
        }
        if p.swapping > 0 {
            p.ring = RING_TICKS;
        }
        if by != 0 {
            p.spin += by as f32;
            self.wield(i, self.party.turn(self.heroes[i].weapon, by));
        }
        let Some(p) = &mut self.players[i] else { return };
        p.spin *= RING_EASE;
        let stick = control.stick.clamp_length_max(1.0);
        let mut wish = camera.right() * stick.x + camera.heading * stick.y;
        if let Some(View::Side { dir, at, .. }) = side {
            // 갱에서는 스틱이 조금만 어긋나도 옆으로 크게 밀리므로 깊이는 규칙이 맞춘다.
            let depth = ((at - p.pos).dot(dir) * 0.5).clamp(-0.5, 0.5);
            wish = (wish + dir * (depth - wish.dot(dir))).clamp_length_max(1.0);
        }
        // 다른 층의 길은 이 도움 없이 맞춰 놓아, 켜면 엉뚱한 발판으로 틀기도 한다.
        let garden = self.level.floor.as_ref().is_some_and(|f| f.place == Place::Garden);
        if garden && p.ground.is_none() && side.is_none() && p.hook.is_none() && p.ride.is_none() && p.stream.is_none() && !p.gliding {
            wish = self.level.landing(p.pos - Vec3::Y * RADIUS, p.vel, wish);
        }
        p.wish = wish;
        if p.ride.is_some() {
            wish = Vec3::ZERO;
        }
        if control.special && !p.held.special {
            let (pos, facing, grounded) = (p.pos, p.facing, p.ground.is_some());
            let free = p.hook.is_none();
            let strong = p.special == Special::Strength;
            let own = if strong { pounds } else { beast };
            let bought = grounded && self.buy(i, pos);
            if grounded && self.knock_door(pos) {
                return;
            }
            // 화면 안내와 같은 차례로 하나만 한다.
            // 마당의 상에서는 덮개를 챙기는 것이 곁에 앉은 식구와의 이야기보다 먼저다.
            let talked = !bought && grounded && well::grasp(self, i).is_none() && (self.haggle(pos) || self.chat(pos));
            // 놀이를 청할 자리에서는 문보다 놀이가 먼저다.
            let door = !bought && !talked && grounded && self.stand_by(i).is_none() && self.knock_passage(pos);
            let used = !bought && !talked && !door && self.deed(i, Deed::Special);
            let ahead = self.ball_near(pos, facing).is_some_and(|b| !b.1);
            let kicked = !bought && !talked && !door && !used && grounded && self.kick_ball(pos, facing);
            if kicked && ahead && let Some(p) = &mut self.players[i] {
                p.stomp = STOMP_TICKS;
            }
            if bought || talked || door || used || kicked || strong && self.lift_or_throw(pos, facing, grounded) {
                control.special = false;
            } else if free && hooks && let Some(hook) = self.pick_hook(pos, facing) {
                control.special = false;
                if let Some(p) = &mut self.players[i] {
                    p.hook = Some((hook, 0));
                    // 걸기 전에 누른 점프는 세지 않고, 날아가며 누른 점프가 땅 점프로 쓰이지 않게 한다.
                    p.jump_buffer = 0;
                    p.coyote = 0;
                    p.ground = None;
                    p.pounding = false;
                    p.dash = 0;
                    p.let_go();
                }
            } else {
                // 고리를 보고 눌렀으면 갈고리를 쓰려던 것이다.
                let missing = if !hooks && self.pick_hook(pos, facing).is_some() && (grounded || !own) {
                    Some(Skill::Hook)
                } else {
                    (!own).then_some(if strong { Skill::Pound } else { Skill::Beast })
                };
                locked = locked.or(missing);
            }
        }
        let Some(p) = &mut self.players[i] else { return };
        // 상자를 든 손으로는 벽을 차거나 쏠 수 없다.
        let carrying = p.special == Special::Strength && self.level.crates.iter().any(|c| c.held);
        control.special &= if p.special == Special::Strength { pounds } else { beast };
        let riding = self.step_ride(i, control, wish);
        let Some(p) = &mut self.players[i] else { return };
        let fall = p.ground.is_none().then_some(-p.vel.y);
        let landed = !riding && p.step(control, wish, &self.level, kicks && !carrying);
        if p.dash > 0 {
            let reach = RADIUS + 0.4;
            for b in &mut self.level.blocks {
                if b.look == Look::Crystal && b.push_out(p.pos, reach).is_some() {
                    let event = Event::Shatter { middle: b.center, half: b.half, rot: b.rot, way: p.vel.normalize_or(p.facing) };
                    self.notices.push(Notice { event, pos: b.nearest(p.pos), tick: self.tick });
                    b.remove();
                }
            }
        }
        let fall = fall.filter(|_| p.ground.is_some());
        p.held = input;
        // 쓰이지 못하고 사라지는 점프만 알린다. 땅이나 벽에 닿기 직전에 누른 것은 기다렸다 쓴다.
        let wasted = p.jump_buffer == 1 && p.ground.is_none() && p.hook.is_none() && p.kick == 0;
        let refusal = match wasted.then(|| self.level.wall_beside(p.pos)).flatten() {
            _ if let Some(skill) = locked => Some((Event::Locked(skill), p.pos)),
            // 거친 벽이 없는 층에서는 벽차기를 떠올릴 일이 없다.
            Some((n, false)) if kicks && self.level.blocks.iter().any(|b| b.look == Look::Rough) => Some((Event::Slip, p.pos - n * RADIUS)),
            Some((_, true)) if !kicks => Some((Event::Locked(Skill::WallKick), p.pos)),
            // 두 번 뛰기를 가르치지 않는 새 층에서는 잠긴 기술이 있다고 알리지 않는다.
            _ => (wasted && !doubles && self.level.floor.as_ref().is_none_or(|f| f.only.is_none())).then_some((Event::Locked(Skill::DoubleJump), p.pos)),
        };
        let refusal = refusal.filter(|_| p.refused == 0);
        if refusal.is_some() {
            p.refused = NOTICE_TICKS;
        }
        let pos = p.pos;
        // 가시 이랑은 공 위에 선 사람만 지난다.
        let snagged = self.level.snagged(pos - Vec3::Y * RADIUS, 0.0)
            && !(p.ground.is_some() && self.level.ground_below(pos).is_some_and(|g| matches!(g.look, Look::Ball(_))));
        if snagged || pos.y < self.level.at(self.level.progress(pos)).y - FALL_DEPTH {
            p.enter_bubble();
            p.safe = self.level.run_up(p.safe - Vec3::Y * RADIUS) + Vec3::Y * RADIUS;
            self.falls += 1;
            return;
        }
        // 떨어진 사람을 받아 마지막 안전한 자리로 돌려보낸다. 밑에서 뛰어오르거나 일부러 내려가는 사람은 지나친다.
        let feet = [p.prev_pos.y - RADIUS, pos.y - RADIUS];
        let caught = |n: &castle::Net| {
            n.group.is_none_or(|g| self.level.group_on(g, self.tick)) && n.crossed(pos, feet) && (0.0..NET_REACH).contains(&(p.stood - n.top)) && self.level.ground_below(pos.with_y(n.top)).is_none_or(|g| g.dist > NET_DROP)
        };
        // 회오리에 뛰어내리는 사람은 회오리가 받는다.
        let whirled = riding || self.level.floor.as_ref().is_some_and(|f| f.spells.whirls(pos));
        if !p.gliding && p.hook.is_none() && !whirled && self.level.floor.iter().flat_map(|f| &f.nets).any(caught) {
            p.catch(solo);
            return;
        }
        let fire = control.attack && p.cooldown == 0 && !carrying;
        if fire {
            p.cooldown = self.heroes[i].cooldown();
        }
        let facing = p.facing;
        if let Some((event, at)) = refusal {
            self.notify(event, at);
        }
        if let Some(speed) = fall {
            self.deed(i, Deed::Land(speed));
        }
        if landed {
            self.deed(i, Deed::Pound);
            self.pound_props(pos, POUND_RADIUS, i);
            for e in 0..self.level.enemies.len() {
                if self.level.enemies[e].pos.distance(pos) < POUND_RADIUS {
                    self.strike(e, rpg::SMASH, false);
                    if let Some(ball) = &mut self.level.enemies[e].ball {
                        ball.left = 0;
                    }
                }
            }
        }
        if fire {
            let dir = self.aim(i, pos, facing);
            let bubble = &WEAPONS[self.heroes[i].weapon].bubble;
            for n in 0..bubble.count {
                let turn = (n as f32 - (bubble.count - 1) as f32 / 2.0) * bubble.spread;
                let dir = Quat::from_rotation_y(turn) * dir;
                // 벽에 붙어서 불어도 방울이 벽 속에서 생기지 않게 몸 가운데서 시작한다.
                let from = pos;
                self.shots.push(Shot {
                    pos: from,
                    prev_pos: from,
                    owner: i,
                    bubble,
                    damage: self.heroes[i].damage(),
                    vel: dir * bubble.speed,
                    ticks: 0,
                    // 새 방의 표적은 벽에 튕겨 맞히기도 한다.
                    bounces: bubble.bounces.max(u32::from(self.level.tall())),
                    hit: vec![],
                });
            }
        }
        if !carrying && !(control.spell && !before.spell && self.deed(i, Deed::Spell)) {
            self.step_cast(i, control, before);
        }
    }

    /// 입을 옷. 원소 스킬을 쓰는 곳에서는 고른 원소이고, 나머지에서는 무기의 원소다.
    pub fn worn(&self, i: usize) -> Option<Element> {
        // 새 층에서는 무엇을 배우고 얻든 사람의 모습 그대로다.
        if self.place().remade() {
            return None;
        }
        self.element(i).or(WEAPONS[self.heroes[i].weapon].bubble.element)
    }

    fn wield(&mut self, i: usize, weapon: usize) {
        let was = self.worn(i);
        self.heroes[i].weapon = weapon;
        self.dress(i, was, SETTLE_TICKS);
    }

    /// `was`를 입고 있다가 다른 원소를 골랐다. 이어서 또 고르면 처음 입던 것만 기억한다.
    pub(crate) fn dress(&mut self, i: usize, was: Option<Element>, wait: u32) {
        if let Some(p) = &mut self.players[i] {
            p.dress = Some((p.dress.map_or(was, |d| d.0), wait));
        }
    }

    /// 고른 원소로 변신한다. 땅에 서 있지 않거나 상자를 들었으면 옷만 갈아입고 멈추지 않는다.
    fn step_morph(&mut self, i: usize) {
        let worn = self.worn(i);
        let carrying = i == 0 && self.level.crates.iter().any(|c| c.held);
        let Some(p) = &mut self.players[i] else { return };
        // 디딘 땅이 사라지면 떨어지면서까지 묶어 두지 않는다.
        p.morph = if p.coyote == 0 { 0 } else { p.morph.saturating_sub(1) };
        let Some((was, wait)) = p.dress.filter(|_| p.swapping == 0) else { return };
        p.dress = (wait > 0).then(|| (was, wait - 1));
        let stands = p.ground.is_some() && p.ride.is_none() && p.stream.is_none() && p.hook.is_none() && p.stun == 0 && p.thrown == 0;
        if wait == 0 && stands && !carrying && worn.is_some() && worn != was {
            p.morph = MORPH_TICKS;
            (p.vel, p.dash) = (Vec3::ZERO, 0);
        }
    }

    /// 앞에 있는 물건을 샀으면 `true`.
    fn buy(&mut self, i: usize, pos: Vec3) -> bool {
        let good = self.level.floor.as_ref().and_then(|f| f.offer(pos, &self.party));
        let Some((ware, list, price)) = good.zip(self.level.floor.as_ref()).map(|(g, f)| (g.ware, g.price, f.price(g, &self.party))) else { return false };
        if !self.party.buy(ware, price) {
            return false;
        }
        self.sold(list, price);
        match ware {
            Ware::Weapon(weapon) => self.wield(i, weapon),
            Ware::Cake => self.heroes.iter_mut().for_each(|h| h.points += 1),
            _ => {}
        }
        self.notify(Event::Bought, pos);
        true
    }

    /// 열린 문 앞이면 둘 다 그 층으로 간다.
    fn knock_door(&mut self, pos: Vec3) -> bool {
        let door = self.level.door(pos).map(|d| (d.to, d.pos));
        let Some((to, at)) = door.filter(|d| d.0.open(&self.party)) else { return false };
        let way = match to {
            Place::Shop if self.outside.is_some() => Way::Back,
            Place::Shop => Way::Shop,
            _ => Way::Floor(to),
        };
        // 둥근 마당의 문은 저마다 가운데를 본다.
        self.go(way, at, if self.place() == Place::Well { well::inward(at) } else { Vec3::Z });
        true
    }

    /// 방 문 앞이면 `true`. 열려 있으면 둘 다 건너편으로 간다.
    fn knock_passage(&mut self, pos: Vec3) -> bool {
        let Some(floor) = &self.level.floor else { return false };
        let Some((door, side)) = floor.passage(pos) else { return false };
        if self.passable(&floor.passages[door]) {
            let (at, out) = floor.passages[door].ends[side];
            self.go(Way::Passage(door, 1 - side), at, out);
        }
        true
    }

    /// 앞쪽에서 가장 가까운 켜진 고리. 막 너머의 고리는 걸 수 없다.
    pub fn pick_hook(&self, from: Vec3, facing: Vec3) -> Option<Vec3> {
        let level = &self.level;
        level
            .hooks
            .iter()
            .filter(|h| h.group.is_none_or(|g| level.group_on(g, self.tick)))
            .map(|h| h.pos)
            .chain(level.floor.iter().flat_map(|f| &f.props).filter(|p| p.kind.hooks() && p.flung.is_none()).map(|p| p.pos))
            .filter(|&h| level.shared(level.progress(h)) || level.lane_of(h) == level.lane_of(from))
            .filter(|&h| {
                let to = h - from;
                (3.0..HOOK_RANGE).contains(&to.length()) && to.with_y(0.0).normalize_or_zero().dot(facing) > AIM_COS
            })
            .min_by(|a, b| a.distance(from).total_cmp(&b.distance(from)))
    }

    /// 상자를 들거나 던졌으면 `true`.
    fn lift_or_throw(&mut self, pos: Vec3, facing: Vec3, grounded: bool) -> bool {
        let solo = self.solo();
        let level = &mut self.level;
        let placed: Vec<Vec3> = level.crates.iter().filter(|c| !c.held).map(|c| c.pos).collect();
        if let Some(c) = level.crates.iter_mut().find(|c| c.held) {
            // 앞쪽에 상자가 없는 발판이 있으면 정확히 그 위에 떨어뜨린다. 동료가 밟고 있어도 대신해 준다.
            let to = level
                .switches
                .iter()
                .filter(|s| s.kind == SwitchKind::Plate)
                .flat_map(|s| spots(s, solo))
                .filter(|&at| !placed.iter().any(|&c| on_plate(c, at)))
                .map(|at| at + Vec3::Y * CRATE_RADIUS - c.pos)
                .filter(|to| to.length() < THROW_RANGE)
                .filter(|to| to.with_y(0.0).normalize_or_zero().dot(facing) > AIM_COS)
                .min_by(|a, b| a.length().total_cmp(&b.length()))
                .unwrap_or(facing * TOSS_DISTANCE - Vec3::Y);
            c.vel = to / THROW_TIME + Vec3::Y * GRAVITY * THROW_TIME / 2.0;
            c.held = false;
            let at = c.pos;
            self.notify(Event::Heave, at);
            return true;
        }
        let near = |c: &&mut level::Crate| c.pos.distance(pos) < GRAB_RADIUS;
        match level.crates.iter_mut().find(near) {
            Some(c) if grounded => {
                c.held = true;
                let at = c.pos;
                self.notify(Event::Heave, at);
                true
            }
            _ => false,
        }
    }

    /// 바람, 줍기, 이정표와 층의 대화.
    fn step_floor(&mut self) {
        let Some(floor) = &mut self.level.floor else { return };
        let switches = &mut self.level.switches;
        for wind in &mut floor.winds {
            let on = |group| switches.iter().filter(|s| s.group == group).all(|s| s.on_until >= self.tick);
            wind.on = wind.group.is_none_or(on);
        }
        let on = |group| switches.iter().filter(|s| s.group == group).all(|s| s.on_until >= self.tick);
        floor.drops.iter_mut().for_each(|d| d.on = d.when.is_none_or(|(g, lit)| on(g) == lit));
        floor.blades.iter_mut().filter_map(|b| b.lamp.as_mut()).for_each(|l| l.lit = on(l.from) && !on(l.until));
        let (place, keep) = (floor.place, floor.keep);
        let (mut earth, mut lit, mut taken) = (false, None, vec![]);
        for (p, hero) in self.players.iter_mut().zip(&mut self.heroes) {
            let Some(p) = p.as_mut().filter(|p| p.active()) else { continue };
            let room = floor.room(p.pos);
            floor.visited[room] = true;
            if let Some(weapon) = floor.collect(p.pos, &mut self.party, &mut taken) {
                self.party.own(weapon);
                hero.weapon = weapon;
                earth |= weapon == rpg::BOULDER;
                taken.push((Event::Pick, p.pos));
            }
            // 떠서 스쳐 지나는 이정표는 켜지지 않는다. 아직 닿지 못한 단에서 이어 하면 되돌아갈 길이 없다.
            if p.ground.is_some() {
                lit = floor.light(p.pos, &mut p.camp).or(lit);
            }
        }
        // 반쪽 열쇠 둘을 들고 앞마당에 돌아오면 하나로 맞물린다.
        let joined = place == Place::Garden && on(garden::HALVES) && self.players.iter().flatten().any(|p| p.active() && floor.room(p.pos) == 0);
        for p in self.players.iter().flatten().filter(|p| p.active()) {
            let near = |s: &&mut Switch| s.kind == SwitchKind::Touch && s.pos.distance(p.pos) < TOUCH_RADIUS;
            switches.iter_mut().filter(near).for_each(|s| s.on_until = u32::MAX);
        }
        taken.into_iter().for_each(|(event, at)| self.notify(event, at));
        if let Some(at) = lit {
            self.notify(Event::Saved, at + Vec3::Y * 2.0);
            // 새 층에는 과일이 거의 없다. 마당에서 산 바구니는 등을 새로 켤 때마다 한 끼가 된다.
            if place.remade() && self.party.has(Ware::Basket) {
                for (p, hero) in self.players.iter().zip(&mut self.heroes) {
                    let Some(p) = p.as_ref().filter(|p| p.active()) else { continue };
                    let healed = hero.heal(hero.max_hp() * MEAL);
                    if healed > 0.0 {
                        self.notices.push(Notice { event: Event::Heal(healed), pos: p.pos, tick: self.tick });
                    }
                }
            }
        }
        if earth {
            // 보스에게서 얻는 원소처럼 둘이 함께 입는다.
            self.heroes.iter_mut().for_each(|h| h.weapon = rpg::BOULDER);
            self.tell(Scene::Earth);
        }
        // 이미 두 번 뛰는 사람은 새 방에서 몸이 무겁다고 하지 않는다.
        if place == Place::Roof {
            tale::step(self);
        } else if place == Place::Glass {
            // 사람들이 움직인 다음이라야, 말을 꺼내며 세운 사람이 같은 틱에 도로 뛰지 않는다.
            glass::tale::step(self);
        } else if place != Place::Summit && (place != Place::Rooms || !self.can(Skill::DoubleJump)) {
            self.tell(match place {
                Place::Garden => Scene::Start,
                _ => Scene::Enter(place),
            });
        }
        if joined {
            self.tell(Scene::Key);
        }
        // 방을 한 번 둘러본 다음에 말을 건다.
        if place == Place::Shop && self.reveal.is_none() {
            // 바람이 이미 돌아왔으면 도둑과 잃은 바람을 묻지 않는다. 한 가지 인사만 한다.
            let late = self.party.cleared.contains(&keep) && !self.told.contains(&Scene::Meet(keep));
            self.tell(if late { Scene::Late(keep) } else { Scene::Meet(keep) });
        }
    }

    fn step_crates(&mut self) {
        let solo = self.solo();
        let level = &mut self.level;
        let (mut struck, mut landed) = (vec![], vec![]);
        for c in &mut level.crates {
            c.prev_pos = c.pos - c.borne;
            if c.held {
                let holder = self.players.iter().flatten().find(|p| p.special == Special::Strength);
                if let Some(p) = holder.filter(|p| p.active() && p.stun == 0) {
                    c.pos = p.pos + Vec3::Y * 1.3;
                    c.vel = Vec3::ZERO;
                    c.idle = 0;
                    continue;
                }
                c.held = false;
            }
            c.vel.y = (c.vel.y - GRAVITY * DT).max(-FALL_SPEED);
            let flying = c.vel.with_y(0.0).length() > 3.0;
            let steps = (c.vel.length() * DT / (CRATE_RADIUS * 0.5)).ceil().max(1.0);
            for _ in 0..steps as u32 {
                c.pos += c.vel * DT / steps;
                for block in level.blocks.iter().filter(|b| b.look != Look::Barrier) {
                    let Some((n, depth)) = block.push_out(c.pos, CRATE_RADIUS) else { continue };
                    c.pos += n * depth;
                    if n.y > FLOOR_NORMAL_Y {
                        if c.vel.y < -4.0 {
                            landed.push((c.pos - Vec3::Y * CRATE_RADIUS, -c.vel.y));
                        }
                        c.vel = Vec3::ZERO;
                    } else {
                        c.vel -= n * c.vel.dot(n).min(0.0);
                    }
                }
            }
            struck.extend((0..level.enemies.len()).filter(|&e| flying && level.enemies[e].pos.distance(c.pos) < 1.4));
            // 2P는 상자를 들 수 없으므로 잘못 던진 상자는 제자리로 돌려보낸다.
            let settled = on_any_plate(&level.switches, c.pos, solo);
            c.idle = if settled || c.pos.distance(c.home) < 0.5 { 0 } else { c.idle + 1 };
            if c.idle > CRATE_RETURN_TICKS {
                (c.pos, c.prev_pos, c.vel, c.idle) = (c.home, c.home, Vec3::ZERO, 0);
            }
        }
        landed.into_iter().for_each(|(at, fast)| self.notify(Event::Thud(fast), at));
        struck.into_iter().for_each(|e| self.strike(e, rpg::SMASH, false));
    }

    /// 앞쪽의 적, 꺼진 표적, 동료의 버블 가운데 가장 가깝고 정면인 것을 겨눈다.
    fn aim(&self, i: usize, from: Vec3, facing: Vec3) -> Vec3 {
        let solo = self.solo();
        let enemies = self.level.enemies.iter().filter(|e| e.alive).map(|e| e.pos);
        let targets = self
            .level
            .switches
            .iter()
            .filter(|s| s.kind == SwitchKind::Target && s.on_until < self.tick.max(1))
            .flat_map(|s| spots(s, solo));
        let friend = self.players[1 - i].iter().filter(|p| !p.active()).map(|p| p.pos);
        let boss = self.level.floor.iter().filter_map(|f| f.fighting()).map(|b| b.pos);
        // 높은 방의 적은 머리 바로 위까지 따라온다. 그때는 앞뒤를 따지지 않는다.
        let ahead = |to: &Vec3| {
            let flat = to.with_y(0.0);
            if self.level.tall() && flat.length() < RADIUS { 1.0 } else { flat.normalize_or_zero().dot(facing) }
        };
        enemies
            .chain(targets)
            .chain(friend)
            .chain(boss)
            // 성에서는 벽 너머를 겨누지 않는다.
            .filter(|&at| self.level.same_room(at, from))
            .map(|at| at - from)
            .filter(|to| to.length() < AIM_RANGE && ahead(to) > AIM_COS)
            .min_by(|a, b| {
                // 나란한 표적은 바라보는 쪽을 고른다.
                let cost = |to: &Vec3| to.length() * 0.3 - ahead(to) * 60.0;
                cost(a).total_cmp(&cost(b))
            })
            .map_or(facing, Vec3::normalize)
    }

    fn step_enemies(&mut self) {
        if self.at_play() {
            return;
        }
        let mut struck = vec![];
        let mut hurt = vec![];
        for (n, e) in self.level.enemies.iter_mut().enumerate().filter(|(_, e)| e.alive) {
            e.prev_pos = e.pos;
            // 언 적은 움직이지도 다치게 하지도 않는다.
            if e.frozen > self.tick {
                continue;
            }
            match e.kind {
                EnemyKind::Spiky => {
                    e.pos = e.home + e.across * (self.tick as f32 * DT * 1.5).sin() * ENEMY_LEASH;
                }
                EnemyKind::Chaser => {
                    let prey = self
                        .players
                        .iter()
                        .flatten()
                        .filter(|p| p.active() && p.pos.distance(e.home) < ENEMY_SIGHT)
                        .min_by(|a, b| a.pos.distance(e.pos).total_cmp(&b.pos.distance(e.pos)));
                    // 바닥 밖으로 나가지 않게 집 주변만 쫓는다.
                    let goal = prey.map_or(Vec3::ZERO, |p| (p.pos - e.home).with_y(0.0));
                    let goal = e.home + goal.clamp_length_max(ENEMY_LEASH);
                    e.pos = e.pos.move_towards(goal, ENEMY_SPEED * DT);
                }
            }
            // 옆에서 보는 곳에서는 사람이 깊이로 비킬 수 없으므로 적도 같은 면에서만 움직인다.
            if let Some((dir, at)) = self.level.floor.as_ref().and_then(|f| f.plane(e.home)) {
                e.pos -= dir * (e.pos - at).dot(dir);
            }
            for (i, p) in self.players.iter_mut().enumerate() {
                let Some(p) = p.as_mut().filter(|p| p.active()) else { continue };
                if p.pos.distance(e.pos) > RADIUS + ENEMY_RADIUS {
                    continue;
                }
                let on_top = p.vel.y < -1.0 && p.pos.y > e.pos.y + 0.2;
                let chaser = e.kind == EnemyKind::Chaser;
                // 2P의 대시는 적을 그대로 통과한다.
                if p.dash > 0 && p.special == Special::Glide {
                    continue;
                }
                if p.pounding || p.hook.is_some() || p.dash > 0 || chaser && (on_top || p.rolling && p.speed() > ROLL_KILL_SPEED) {
                    // 고양이의 돌진은 재운다.
                    let charge = p.rolling && p.special == Special::Strength && !on_top && !p.pounding && p.hook.is_none() && p.dash == 0;
                    struck.push((n, charge));
                    if on_top && !p.pounding && p.hook.is_none() && p.dash == 0 {
                        p.bounce();
                    }
                    break;
                }
                if p.invulnerable == 0 {
                    hurt.push((i, e.pos));
                }
            }
        }
        struck.into_iter().for_each(|(e, charge)| self.strike(e, rpg::SMASH, charge));
        hurt.into_iter().for_each(|(i, from)| self.hurt(i, from));
    }

    /// `from`에서 튕겨 나간다. 바로 뒤에는 다치지 않는다.
    fn knock(&mut self, i: usize, from: Vec3) {
        let Some(p) = &mut self.players[i] else { return };
        let mut away = (p.pos - from).with_y(0.0).normalize_or(-p.facing);
        if let Some((dir, _)) = self.level.floor.as_ref().and_then(|f| f.plane(p.pos)) {
            let along = dir.cross(Vec3::Y);
            away = along * 1f32.copysign(away.dot(along));
        }
        p.vel = away * 8.0 + Vec3::Y * 6.0;
        p.ground = None;
        p.pounding = false;
        p.hook = None;
        p.dash = 0;
        p.let_go();
        p.morph = 0;
        p.stun = STUN_TICKS;
        p.invulnerable = INVULNERABLE_TICKS;
    }

    fn hurt(&mut self, i: usize, from: Vec3) {
        let Some(p) = self.players[i].as_ref().filter(|p| p.active() && p.invulnerable == 0) else { return };
        let pos = p.pos;
        self.knock(i, from);
        let harm = self.level.floor.as_ref().and_then(|f| f.fighting()).map_or(rpg::HIT, |b| b.harm());
        self.heroes[i].hp -= harm;
        self.notify(Event::Hurt(harm), pos);
    }

    fn step_shots(&mut self) {
        let solo = self.solo();
        let mut shots = std::mem::take(&mut self.shots);
        shots.retain_mut(|shot| {
            let bubble = shot.bubble;
            let spent = Event::Spent { who: shot.owner, radius: bubble.radius, element: bubble.element };
            shot.prev_pos = shot.pos;
            if bubble.homing > 0.0 {
                self.steer(shot);
            }
            shot.pos += shot.vel * DT;
            shot.vel *= 1.0 - bubble.drag * DT;
            shot.ticks += 1;
            let at = shot.pos;
            let enemies = &self.level.enemies;
            let reach = 0.75 + bubble.radius;
            if let Some(e) =
                (0..enemies.len()).find(|e| enemies[*e].alive && !shot.hit.contains(e) && enemies[*e].pos.distance(at) < reach)
            {
                self.strike(e, shot.damage, true);
                shot.hit.push(e);
                if !bubble.pierce {
                    self.notify(spent, at);
                    return false;
                }
            }
            // 방울은 공을 되살리고 지나친다.
            for e in &mut self.level.enemies {
                if let Some(ball) = e.ball.as_mut().filter(|_| e.pos.distance(at) < BALL_RADIUS + bubble.radius) {
                    ball.left = BALL_TICKS;
                }
            }
            if let Some(floor) = &mut self.level.floor {
                let orb = |h: &boss::Hazard| h.kind == boss::HazardKind::Orb && h.pos.distance(at) < h.size + bubble.radius;
                let before = floor.hazards.len();
                floor.hazards.retain(|h| !orb(h));
                let popped = floor.hazards.len() < before;
                let hit = floor.fighting().is_some_and(|b| b.pos.distance(at) < b.radius + bubble.radius + 0.2);
                // 보스는 크므로 뚫는 방울도 한 번만 맞고 터진다.
                if hit {
                    self.strike_boss(shot.damage, bubble.element, at);
                }
                if hit || popped && !bubble.pierce {
                    self.notify(spent, at);
                    return false;
                }
            }
            if self.shoot_prop(at, bubble.radius, shot.damage, bubble.element, shot.owner) {
                self.notify(spent, at);
                return false;
            }
            if self.treat(at, &bubble) {
                self.notify(spent, at);
                return false;
            }
            if let Some(hit) = self.level.switches.iter().position(|s| {
                s.kind == SwitchKind::Target && s.on_until == 0 && spots(s, solo).any(|p| p.distance(at) < 0.85 + bubble.radius)
            }) {
                self.notify(spent, at);
                self.hit_target(hit);
                return false;
            }
            if let Some(friend) = &mut self.players[1 - shot.owner]
                && !friend.active()
                && friend.pos.distance(at) < 1.4
            {
                friend.leave_bubble();
                let (hero, home) = (&mut self.heroes[1 - shot.owner], friend.pos);
                let before = hero.hp;
                hero.recover();
                let healed = hero.hp - before;
                self.notify(Event::Pop(1.0), at);
                if healed > 0.0 {
                    self.notify(Event::Heal(healed), home);
                }
                return false;
            }
            let hidden = |b: &level::Block| b.opens(bubble.element) && b.overlap(at, 0.05 + bubble.radius).is_some();
            if let Some(n) = self.level.blocks.iter().position(hidden) {
                self.unseal(n, 0);
                return false;
            }
            if let Some(floor) = &mut self.level.floor {
                let bud = |s: &&mut castle::Sprout| self.level.blocks[s.block].overlap(at, 0.4 + bubble.radius).is_some();
                if let Some(sprout) = floor.sprouts.iter_mut().find(bud) {
                    sprout.wake(self.tick);
                    self.notify(spent, at);
                    return false;
                }
            }
            // 큰 방울이 바닥에 쓸려 터지지 않게 벽에는 작은 심지만 닿는다.
            let wall = |b: &level::Block| if matches!(b.look, Look::Barrier | Look::Ball(_)) { None } else { b.push_out(at, 0.15) };
            let mut alive = shot.ticks < bubble.ticks;
            if let Some((normal, depth)) = self.level.blocks.iter().find_map(wall) {
                alive &= shot.bounces > 0;
                shot.bounces = shot.bounces.saturating_sub(1);
                shot.pos += normal * depth;
                shot.vel -= normal * 2.0 * shot.vel.dot(normal).min(0.0);
            }
            if !alive {
                self.notify(spent, at);
            }
            alive
        });
        self.shots = shots;
    }

    /// 같은 방에서 가장 가까운 적 쪽으로 조금씩 돈다.
    fn steer(&self, shot: &mut Shot) {
        let enemies = self.level.enemies.iter().filter(|e| e.alive).map(|e| e.pos);
        let boss = self.level.floor.iter().filter_map(|f| f.fighting()).map(|b| b.pos);
        let to = enemies.chain(boss).filter(|&at| self.level.same_room(at, shot.pos)).map(|at| at - shot.pos);
        let Some(to) = to.filter(|to| to.length() < AIM_RANGE / 2.0).min_by(|a, b| a.length().total_cmp(&b.length())) else { return };
        let angle = shot.vel.angle_between(to);
        if angle > 1e-3 {
            let turn = (shot.bubble.homing * DT / angle).min(1.0);
            let aim = shot.vel.normalize().lerp(to.normalize(), turn).normalize_or(to.normalize());
            shot.vel = aim * shot.vel.length();
        }
    }

    /// 숨은 발판을 드러내고, 벽이나 봉인을 걷는다. 던진 것은 `wait`틱 뒤에 닿는다.
    fn unseal(&mut self, n: usize, wait: u32) {
        let level::Block { look, center, half, .. } = self.level.blocks[n];
        self.level.blocks[n].reveal();
        match look {
            Look::Secret => self.notify(Event::Secret, center),
            Look::Sealed(element) => self.notify(Event::Unseal { element, half, wait }, center),
            _ => {}
        }
    }

    fn hit_target(&mut self, hit: usize) {
        let Switch { group, order, pos, .. } = self.level.switches[hit];
        if order.is_some_and(|order| order != self.sequence_done(group)) {
            // 순서가 틀리면 처음부터 다시 쏜다.
            for s in self.level.switches.iter_mut().filter(|s| s.group == group) {
                s.on_until = 0;
            }
            self.notify(Event::Fizzle, pos);
        } else {
            self.notify(Event::Struck, pos);
            let s = &mut self.level.switches[hit];
            s.on_until = s.hold.map_or(u32::MAX, |hold| self.tick + hold);
            s.fill = 0;
            // 때맞춰 다 울린 종은 다시 꺼지지 않는다.
            if self.level.group_on(group, self.tick) && !self.level.floor.as_ref().is_some_and(|f| f.steers(group)) {
                let bells = |s: &&mut Switch| s.group == group && s.kind.struck();
                self.level.switches.iter_mut().filter(bells).for_each(|s| s.on_until = u32::MAX);
            }
        }
    }

    /// 순서 퍼즐에서 지금까지 맞힌 개수.
    pub fn sequence_done(&self, group: usize) -> usize {
        self.level.switches.iter().filter(|s| s.group == group && s.on_until > 0).count()
    }

    /// 너무 뒤처지면 동료의 옆길로 데려온다.
    fn pull_up_straggler(&mut self) {
        // 자기 길 위로 되돌아오는 층에서는 진행 거리로 앞뒤를 가릴 수 없다.
        if self.level.tall() {
            return;
        }
        let [Some(a), Some(b)] = &self.players else { return };
        let (sa, sb) = (self.level.progress(a.pos), self.level.progress(b.pos));
        let (behind, ahead, s) = if sa < sb { (0, b, sb) } else { (1, a, sa) };
        if (sa - sb).abs() < LAG_DISTANCE || !ahead.active() {
            return;
        }
        let safe = self.level.firm_spot(s, -self.level.lane_of(ahead.pos)) + Vec3::Y * RADIUS;
        if let Some(p) = &mut self.players[behind] {
            if p.active() {
                p.enter_bubble();
            }
            p.safe = safe;
        }
    }

    /// 코스를 따라 달리는 자동 입력. 완주 시험과 시연에 쓴다.
    pub fn bot(&self, i: usize) -> Input {
        if self.level.floor.is_some() {
            return castle::bot(self, i);
        }
        let Some(p) = &self.players[i] else { return Input::default() };
        if !p.active() {
            return Input::default();
        }
        let level = &self.level;
        let s = level.progress(p.pos);
        // 혼자 합쳐진 길에 있어도 원래 맡은 길로 간다.
        let lane = if i == 0 { -1.0 } else { 1.0 };
        let mine = |at: Vec3| level.lane_of(at) == lane;
        let solo = self.solo();
        let mut goal = level.lane_at(s + 5.0, lane);
        let mut attack = level
            .enemies
            .iter()
            .any(|e| e.alive && e.pos.distance(p.pos) < 14.0 && (e.pos - p.pos).dot(p.facing) > 0.0);

        // 닫힌 문이나 내려간 다리 앞에서 기다린다.
        if level.gates.iter().any(|g| {
            (g.lane == 0.0 || g.lane == lane) && g.t < 1.0 && (0.0..6.0).contains(&(g.from - s))
        }) {
            goal = p.pos;
        }
        let friend = self.players[1 - i].as_ref().map(|f| f.pos);
        let near = |at: Vec3| (-6.0..18.0).contains(&(level.progress(at) - s));
        for switch in level.switches.iter().filter(|s| s.kind == SwitchKind::Target && s.on_until < self.tick.max(1)) {
            let Some(at) = spots(switch, solo).find(|&at| mine(at) && near(at)) else { continue };
            match switch.order {
                None => attack = true,
                Some(order) if order == self.sequence_done(switch.group) => {
                    let to = (at - p.pos).with_y(0.0);
                    attack = p.facing.dot(to.normalize()) > 0.99;
                    // 돌아서기만 하고 다가가지 않는다.
                    goal = p.pos + to.normalize() * if attack { 0.0 } else { 0.6 };
                }
                Some(_) => {}
            }
        }
        // 갈라진 길에서는 내 길의 발판, 합쳐진 길에서는 비어 있는 발판을 맡는다.
        let mut plates: Vec<_> = level
            .switches
            .iter()
            .filter(|w| w.kind == SwitchKind::Plate)
            .filter_map(|w| Some((w, spots(w, solo).find(|&at| near(at) && (mine(at) || level.shared(s)))?)))
            .filter(|(w, at)| {
                let taken = level.crates.iter().any(|c| !c.held && on_plate(c.pos, *at))
                    || friend.is_some_and(|f| on_plate(f, *at));
                let waiting = level.gates.iter().any(|g| {
                    let passed = friend.is_none_or(|f| (g.lane != 0.0 && g.lane == lane) || level.progress(f) > g.to + 1.0);
                    g.group == w.group && !(g.latch && g.t >= 1.0) && !passed
                });
                !taken && if solo { w.on_until < self.tick } else { waiting }
            })
            .collect();
        if i == 1 {
            plates.reverse();
        }
        if let Some((_, at)) = plates.first()
            && level.progress(*at) - s < 12.0
        {
            goal = *at;
        }
        let climb = plates.first().is_some_and(|(_, at)| at.y > p.pos.y + 3.0);
        // 꺼진 고리 앞에서는 동료가 켜 줄 때까지 기다린다.
        let cliff = level.ground_below(p.pos + p.facing * (2.0 + p.speed().powi(2) / 30.0)).is_none_or(|g| g.dist > 6.0);
        if cliff
            && p.ground.is_some()
            && level.hooks.iter().any(|h| {
                let ahead = level.progress(h.pos) - s;
                mine(h.pos) && (0.0..20.0).contains(&ahead) && h.group.is_some_and(|g| !level.group_on(g, self.tick))
            })
        {
            goal = p.pos;
        }
        let mut special = false;
        let press = self.tick % 4 < 2;
        if i == 0
            && !solo
            && let Some(c) = level.crates.iter().find(|c| near(c.pos) && (c.held || c.pos.distance(c.home) < 0.5))
        {
            let plate = level.switches.iter().rfind(|w| {
                w.group == c.group && !level.crates.iter().any(|c| !c.held && on_plate(c.pos, w.pos))
            });
            if !c.held && plate.is_some() {
                goal = c.pos;
                special = press && c.pos.distance(p.pos) < 1.5;
            } else if c.held && let Some(plate) = plate {
                goal = p.pos + (plate.pos - p.pos).with_y(0.0).normalize() * 2.0;
                special = press && p.facing.dot((goal - p.pos).normalize()) > 0.95;
            }
        }

        let to = (goal - p.pos).with_y(0.0);
        let wish = (to / 4.0).clamp_length_max(1.0);
        let dir = wish.normalize_or_zero();
        let edge = p.pos + dir * (0.6 + p.speed() * 0.08);
        let no_floor = level.ground_below(edge).is_none_or(|g| g.dist > 3.0);
        // 탑의 발판 바로 위까지 왔으면 뒤의 고리를 다시 잡지 않고 내려앉는다.
        let above = p.ground.is_none() && to.length() < 4.0 && goal.y < p.pos.y;
        let hooking =
            !above && self.pick_hook(p.pos, p.facing).is_some() && (no_floor || climb || p.ground.is_none());
        if hooking {
            special = press && p.hook.is_none();
        } else if i == 1 {
            special = no_floor && p.vel.y < 0.0;
        }
        // 6m 앞에도 바닥이 없을 때만 멀리 뛴다. 가까운 발판은 지나치기 때문이다.
        let far = p.ground.is_none()
            && p.vel.y < 0.0
            && !hooking
            && p.hook.is_none()
            && level.ground_below(p.pos + dir * 6.0).is_none_or(|g| g.dist > 14.0);
        let crystal = level.blocks.iter().any(|b| b.look == Look::Crystal && b.push_out(p.pos + dir * 3.0, 1.0).is_some());
        Input {
            stick: Vec2::new(wish.dot(self.cameras[i].right()), wish.dot(self.cameras[i].heading)),
            jump: if p.ground.is_some() { no_floor && p.speed() > 4.0 && !hooking } else if p.hook.is_some() {
                // 시연에서 튀어 나가기를 보여 준다. 탑에서는 지나치므로 쓰지 않는다.
                i == 0 && press && !level.shared(s)
            } else {
                p.vel.y > 0.0 || far && p.air_jump
            },
            attack,
            special,
            dash: far && !p.air_jump || crystal,
            ..Default::default()
        }
    }
}

/// 플레이어나 상자가 발판 위에 있는지.
fn on_plate(pos: Vec3, plate: Vec3) -> bool {
    let gap = pos - plate;
    gap.with_y(0.0).length() < PLATE_RADIUS && (0.0..1.5).contains(&gap.y)
}

fn on_any_plate(switches: &[Switch], pos: Vec3, solo: bool) -> bool {
    switches.iter().filter(|s| s.kind == SwitchKind::Plate).any(|s| spots(s, solo).any(|at| on_plate(pos, at)))
}

/// 스위치가 있는 자리. 혼자일 때는 하나가 더 있다.
pub fn spots(switch: &Switch, solo: bool) -> impl Iterator<Item = Vec3> + use<> {
    [Some(switch.pos), solo.then_some(switch.solo_pos)].into_iter().flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    const IDLE: Input = Input::IDLE;
    const JUMP: Input = Input { jump: true, ..IDLE };
    const SPECIAL: Input = Input { special: true, ..IDLE };
    const DASH: Input = Input { dash: true, ..IDLE };
    const ATTACK: Input = Input { attack: true, ..IDLE };

    fn world(players: usize) -> World {
        let mut w = World::new(Level::greybox());
        for i in 0..players {
            w.join(i);
        }
        for _ in 0..10 {
            w.step([IDLE; 2]);
        }
        w
    }

    fn player(w: &World, i: usize) -> &Player {
        w.players[i].as_ref().unwrap()
    }

    /// 새 층에서는 비탈의 발치 어디에 멎어 섰다가 앞으로만 밀어도 오른다.
    #[test]
    fn a_ramp_lets_go_of_anyone_who_starts_at_its_foot() {
        let mut l = Level::shell(Place::Roof, &[-10.0, 60.0], &[], 55.0);
        let rot = Quat::from_rotation_z(26f32.to_radians());
        l.blocks.push(level::Block { center: rot * Vec3::new(10.0, -0.5, 0.0), half: Vec3::new(10.0, 0.5, 3.0), rot, look: Look::Stage });
        for n in 0..30 {
            let mut p = Player::new(Vec3::X * (-1.2 + n as f32 * 0.05), Vec3::X, Special::Strength);
            for t in 0..150 {
                p.step(IDLE, if t < 30 { Vec3::ZERO } else { Vec3::X }, &l, false);
            }
            assert!(p.pos.y > 3.0, "{n} {}", p.pos);
        }
    }

    fn put(w: &mut World, i: usize, pos: Vec3) {
        w.players[i].as_mut().unwrap().pos = pos;
    }

    fn put_on(w: &mut World, i: usize, pos: Vec3) {
        put(w, i, pos + Vec3::Y * RADIUS);
        w.step([IDLE; 2]);
    }

    fn highest(w: &mut World, i: usize, ticks: u32, input: impl Fn(u32) -> Input) -> f32 {
        let floor = player(w, i).pos.y;
        let mut top = floor;
        for t in 0..ticks {
            let mut inputs = [IDLE; 2];
            inputs[i] = input(t);
            w.step(inputs);
            top = top.max(player(w, i).pos.y);
        }
        assert!(player(w, i).ground.is_some(), "착지해야 한다");
        top - floor
    }

    fn run_bots(players: usize) -> World {
        let mut w = world(players);
        while w.finished.is_none() && w.tick < 60 * 200 {
            let falls = w.falls;
            w.step([w.bot(0), w.bot(1)]);
            if w.falls > falls {
                let at: Vec<_> = w.players.iter().flatten().map(|p| (w.level.progress(p.pos), p.active(), p.safe)).collect();
                println!("추락 {players}인 틱 {} {at:?}", w.tick);
            }
        }
        let at: Vec<_> = w.players.iter().flatten().map(|p| w.level.progress(p.pos)).collect();
        println!("{players}인: {}초, 추락 {}, 처치 {}, 위치 {at:?}", w.tick / 60, w.falls, w.kills);
        w
    }

    #[test]
    fn a_held_swap_button_never_counts_twice() {
        let swap = Input { swap: true, ..IDLE };
        // 비틀거림, 버블, 메뉴, 대화 동안 계속 누르고 있어도 한 번만 바뀐다.
        let stops: [fn(&mut World); 4] = [
            |w| w.players[0].as_mut().unwrap().stun = STUN_TICKS,
            |w| w.players[0].as_mut().unwrap().enter_bubble(),
            |w| w.menu = Some([0; 2]),
            |w| w.talk = Some(Talk::new(Scene::Enter(Place::Roof), true)),
        ];
        for (n, stop) in stops.into_iter().enumerate() {
            let mut w = world(1);
            [rpg::GUST, rpg::FLAME, rpg::TIDE].into_iter().for_each(|weapon| w.party.own(weapon));
            (0..5).for_each(|_| w.step([swap, IDLE]));
            stop(&mut w);
            (0..90).for_each(|_| w.step([swap, IDLE]));
            (w.menu, w.talk) = (None, None);
            (0..90).for_each(|_| w.step([swap, IDLE]));
            assert_eq!(w.heroes[0].weapon, rpg::GUST, "{n}");
            w.step([IDLE; 2]);
            w.step([swap, IDLE]);
            assert_eq!(w.heroes[0].weapon, rpg::FLAME, "{n}");
        }
    }

    #[test]
    fn holding_swap_turns_the_ring_with_the_stick() {
        let mut w = world(1);
        [rpg::GUST, rpg::FLAME, rpg::TIDE].into_iter().for_each(|weapon| w.party.own(weapon));
        let swap = |x| Input { swap: true, stick: Vec2::new(x, 0.0), ..IDLE };
        // 누르면 바로 다음 것으로 바뀌고, 누르고 있는 것만으로는 더 돌지 않는다.
        (0..40).for_each(|_| w.step([swap(0.0), IDLE]));
        assert_eq!(w.heroes[0].weapon, rpg::GUST);
        let at = player(&w, 0).pos;
        (0..20).for_each(|_| w.step([swap(1.0), IDLE]));
        assert_eq!(w.heroes[0].weapon, rpg::FLAME);
        w.step([swap(0.0), IDLE]);
        (0..20).for_each(|_| w.step([swap(-1.0), IDLE]));
        assert_eq!(w.heroes[0].weapon, rpg::GUST);
        assert!(player(&w, 0).pos.distance(at) < 0.1, "고르는 동안 걸었다");
        assert!(player(&w, 0).ring > 0);
        (0..RING_TICKS + 1).for_each(|_| w.step([IDLE; 2]));
        assert_eq!((w.heroes[0].weapon, player(&w, 0).ring), (rpg::GUST, 0));
    }

    #[test]
    fn ring_turns_smoothly_to_the_new_weapon() {
        let mut w = world(1);
        let swap = Input { swap: true, ..IDLE };
        w.step([swap, IDLE]);
        assert_eq!(player(&w, 0).ring, 0, "하나뿐이면 고리가 열리지 않는다");
        w.step([IDLE; 2]);
        [rpg::GUST, rpg::FLAME, rpg::TIDE].into_iter().for_each(|weapon| w.party.own(weapon));
        // 돌던 중에 또 눌러도 화면에 보이는 자리(고른 칸 - 덜 돈 칸)는 튀지 않고 끝내 맞는다.
        let mut seen = 0.0;
        for tick in 0..60 {
            w.step([if tick == 0 || tick == 4 { swap } else { IDLE }, IDLE]);
            let turns = if tick < 4 { 1.0 } else { 2.0 };
            let (before, now) = (turns - player(&w, 0).ring_spin(0.0), turns - player(&w, 0).ring_spin(1.0));
            assert!((before - seen).abs() < 1e-4 && now > before - 1e-6, "{tick}: {seen} {before} {now}");
            seen = now;
        }
        assert!((seen - 2.0).abs() < 1e-3);
        assert_eq!(w.heroes[0].weapon, rpg::FLAME);
    }

    #[test]
    fn jump_height_depends_on_hold() {
        let tap = highest(&mut world(1), 0, 90, |t| if t < 3 { JUMP } else { IDLE });
        let full = highest(&mut world(1), 0, 90, |_| JUMP);
        assert!((2.7..3.2).contains(&full), "최대 점프 {full}");
        assert!(tap < full * 0.6, "짧은 점프 {tap}");
    }

    /// 적 하나만 남긴 세계에서 1P가 그 적을 바라본다.
    fn duel(weapon: usize, distance: f32) -> World {
        let mut w = world(1);
        let spot = w.level.firm_spot(20.0, -1.0) + Vec3::Y * 0.6;
        let dir = w.level.dir(20.0);
        w.level.enemies.truncate(1);
        let e = &mut w.level.enemies[0];
        (e.kind, e.home, e.pos, e.hp) = (EnemyKind::Chaser, spot, spot, 1000.0);
        w.heroes[0].weapon = weapon;
        put_on(&mut w, 0, spot - dir * distance - Vec3::Y * 0.6);
        w.players[0].as_mut().unwrap().facing = dir;
        w.players[0].as_mut().unwrap().invulnerable = 100_000;
        w
    }

    #[test]
    fn weapons_behave_as_described() {
        // 어느 무기로 불어도 가까운 적은 맞는다.
        for (n, weapon) in WEAPONS.iter().enumerate() {
            let mut w = duel(n, 7.0);
            w.step([ATTACK, IDLE]);
            assert_eq!(w.shots.len(), weapon.bubble.count as usize, "{}", weapon.title);
            (0..90).for_each(|_| w.step([IDLE; 2]));
            assert!(w.level.enemies[0].hp <= 1000.0 - weapon.damage, "{}", weapon.title);
            assert!(w.shots.iter().all(|s| s.bubble.pierce || s.bubble.count > 1), "{}", weapon.title);
        }
        // 뚫고 지나가도 같은 적은 한 번만 다친다.
        let mut w = duel(rpg::BOULDER, 5.0);
        w.step([ATTACK, IDLE]);
        (0..90).for_each(|_| w.step([IDLE; 2]));
        assert_eq!(w.level.enemies[0].hp, 1000.0 - WEAPONS[rpg::BOULDER].damage);
        // 옆으로 불어도 따라가는 것은 꼬마별뿐이다.
        for (weapon, hits) in [(0, false), (rpg::STAR, true)] {
            let mut w = duel(weapon, 6.0);
            let p = w.players[0].as_mut().unwrap();
            p.facing = p.facing.cross(Vec3::Y);
            w.step([ATTACK, IDLE]);
            (0..90).for_each(|_| w.step([IDLE; 2]));
            assert_eq!(w.level.enemies[0].hp < 1000.0, hits);
        }
    }

    #[test]
    fn hopper_bounces_three_times_then_pops() {
        let mut w = duel(rpg::HOPPER, 5.0);
        w.level.enemies.clear();
        w.step([ATTACK, IDLE]);
        // 발밑의 바닥으로 곧장 던진다.
        w.shots[0].vel = Vec3::NEG_Y * 20.0;
        let ceiling = w.shots[0].pos + Vec3::Y * 2.0;
        w.level.blocks.push(level::Block { center: ceiling, half: Vec3::new(2.0, 0.2, 2.0), rot: Quat::IDENTITY, look: Look::Prop });
        let mut turns = 0;
        while let Some(shot) = w.shots.first() {
            let up = shot.vel.y > 0.0;
            w.step([IDLE; 2]);
            turns += u32::from(w.shots.first().is_some_and(|s| (s.vel.y > 0.0) != up));
        }
        assert_eq!(turns, 3);
        assert!(w.notices.iter().any(|n| matches!(n.event, Event::Spent { who: 0, .. })));
    }

    #[test]
    fn hunger_faints_and_fruit_heals() {
        let mut w = world(1);
        let before = w.heroes[0].hp;
        (0..60).for_each(|_| w.step([IDLE; 2]));
        assert!((before - w.heroes[0].hp - DRAIN).abs() < 0.01);

        w.heroes[0].hp = 50.0;
        let fruit = w.level.fruits[0].clone();
        put(&mut w, 0, fruit.pos);
        w.step([IDLE; 2]);
        let gain = if fruit.big { BIG_FRUIT } else { FRUIT };
        assert!((w.heroes[0].hp - 50.0 - gain).abs() < 0.1);
        // 다시 열릴 때까지는 또 먹을 수 없다.
        w.step([IDLE; 2]);
        assert!(w.heroes[0].hp < 50.0 + gain);

        w.heroes[0].hp = 0.001;
        w.step([IDLE; 2]);
        assert!(!player(&w, 0).active() && w.faints == 1);
        (0..=SOLO_BUBBLE_TICKS).for_each(|_| w.step([IDLE; 2]));
        assert!(player(&w, 0).active() && w.heroes[0].hp > 49.0 && w.heroes[0].hp <= 50.0);
    }

    /// 울타리의 턱에 대시로 부딪혀도 그냥 뛴 것보다 별로 높지 않다.
    #[test]
    fn dashing_into_a_ledge_is_no_rocket() {
        for wait in 0..3 {
            let mut l = Level::shell(Place::Roof, &[-10.0, 60.0], &[], 55.0);
            l.wall(Vec3::new(0.0, 0.0, 5.0), Vec3::new(16.0, 1.2, 7.0), Look::Stage);
            let mut w = World::new(l);
            w.party.learn(Skill::Dash);
            w.join(0);
            put(&mut w, 0, Vec3::new(8.0, RADIUS, 2.0));
            let south = Input { stick: Vec2::NEG_Y, ..IDLE };
            (0..60).for_each(|_| w.step([south, IDLE]));
            let (mut top, mut dashed) = (0.0f32, false);
            for t in 0..60 {
                w.step([Input { jump: true, dash: t >= wait, ..south }, IDLE]);
                top = top.max(w.players[0].as_ref().unwrap().pos.y);
                dashed |= w.players[0].as_ref().unwrap().dash > 0;
            }
            assert!(dashed && top > 2.0, "{wait} {dashed} {top}");
            assert!(top < 4.5, "{wait}틱 뒤 대시로 {top:.1}m");
        }
    }

    /// 보스를 깨운 뒤 문밖으로 물러나 쏘아서는 이길 수 없다.
    #[test]
    fn bosses_cannot_be_shot_from_outside() {
        for place in [Place::Roof, Place::Belfry, Place::Glass, Place::Keep, Place::Steeple] {
            let mut w = World::new(Level::of(place));
            w.join(0);
            let floor = w.level.floor_mut();
            let boss = floor.boss.as_mut().unwrap();
            boss.awake = true;
            let (at, hp) = (boss.pos, boss.hp);
            put(&mut w, 0, Vec3::new(8.0, RADIUS, 0.0));
            w.step([IDLE; 2]);
            assert!(!w.strike_boss(10.0, None, at));
            assert_eq!(w.level.floor_mut().boss.as_ref().unwrap().hp, hp);
        }
    }

    /// 둘이면 같은 방울이 덜 아프고, 한 사람이 나가면 바로 원래대로다.
    #[test]
    fn two_players_share_boss_damage() {
        let mut w = World::new(Level::of(Place::Roof));
        w.join(0);
        w.join(1);
        w.level.floor_mut().boss.as_mut().unwrap().awake = true;
        let lost = |w: &mut World| {
            let before = w.level.floor_mut().boss.as_ref().unwrap().hp;
            assert!(w.strike_boss(18.0, None, Vec3::ZERO));
            before - w.level.floor_mut().boss.as_ref().unwrap().hp
        };
        assert!((lost(&mut w) - 10.0).abs() < 0.01);
        w.leave(1);
        assert!((lost(&mut w) - 18.0).abs() < 0.01);
    }

    #[test]
    fn cakes_and_breath_have_sane_limits() {
        let mut w = World::new(Level::of(Place::Roof));
        w.join(0);
        w.party.purse = 1000;
        for _ in 0..5 {
            assert!(!w.party.has(Ware::Cake) && w.party.buy(Ware::Cake, 30));
        }
        w.heroes[0].points = 5;
        let raised = (0..5).filter(|_| w.heroes[0].raise(rpg::Stat::Breath)).count();
        assert_eq!((raised, w.heroes[0].points), (4, 1));
        w.heroes[0] = Hero { points: 6, ..Default::default() };
        assert!((0..6).all(|_| w.heroes[0].raise(rpg::Stat::Power)));
        w.faints = 7;
        let save = w.save();
        let mut again = World::new(Level::of(Place::Roof));
        assert!(again.restore(&save), "케이크로 더 자란 기록을 읽지 못한다");
        assert_eq!(again.faints, 7);
    }

    #[test]
    fn nobody_joins_inside_a_wall() {
        let level = Level::greybox();
        for s in 3..level.length() as u32 {
            for lane in [-1.0, 1.0] {
                let p = level.firm_spot(s as f32, lane);
                let buried = level.blocks.iter().any(|b| b.push_out(p + Vec3::Y * 0.5, 0.4).is_some());
                assert!(!buried, "{s}m의 {p}");
            }
        }
        // 새 층에서는 켜 둔 이정표 옆과, 먼저 온 사람의 곁에서 들어온다.
        for place in FLOORS {
            for (camp, first) in (0..Level::of(place).floor_mut().camps.len()).flat_map(|c| [(c, 0), (c, 1)]) {
                let mut w = World::new(Level::of(place));
                w.level.floor_mut().camp = Some(camp);
                [first, 1 - first].into_iter().for_each(|i| w.join(i));
                for p in w.players.iter().flatten() {
                    let foot = p.pos - Vec3::Y * RADIUS;
                    // 너새의 지붕의 둘째 이정표는 완만한 비탈 위라 발이 조금 잠긴 채 들어와 바로 떠오른다.
                    let wall = w.level.blocks.iter().filter_map(|b| b.push_out(foot + Vec3::Y * 0.5, 0.4)).find(|(n, deep)| n.y < 0.95 || *deep > 0.2);
                    assert!(wall.is_none(), "{place:?} {camp}번 이정표의 {} {wall:?}", p.pos);
                }
            }
        }
    }

    #[test]
    fn menu_asks_twice_before_leaving() {
        let row = |choice| MENU.iter().position(|&c| c == choice).unwrap();
        let mut w = World::new(Level::of(Place::Roof));
        w.join(0);
        w.step([IDLE; 2]);
        let press = |w: &mut World, choice| {
            w.menu = Some([row(choice); 2]);
            w.step([Input { jump: true, ..IDLE }, IDLE]);
            w.step([IDLE; 2]);
        };
        press(&mut w, Choice::Quit);
        assert!(w.wishes.is_empty());
        press(&mut w, Choice::Quit);
        assert_eq!(w.wishes, [(Choice::Quit, 1)]);
        // 돌을 놓은 꼭대기에서는 마당으로 갈 수 없다.
        w.enter(Place::Summit);
        w.step([IDLE; 2]);
        w.level.switches.iter_mut().filter(|s| s.group == summit::SET).for_each(|s| s.on_until = u32::MAX);
        w.sure = [false; 2];
        for _ in 0..3 {
            press(&mut w, Choice::Home);
        }
        assert!(w.place() == Place::Summit && w.fade.is_none());
        w.enter(Place::Roof);
        w.step([IDLE; 2]);
        w.sure = [false; 2];
        press(&mut w, Choice::Home);
        assert!(w.fade.is_none(), "한 번에 떠났다");
        press(&mut w, Choice::Home);
        (0..shop::GRAND.done).for_each(|_| w.step([IDLE; 2]));
        assert_eq!((w.place(), w.menu), (Place::Well, None));
    }

    #[test]
    fn menu_pauses_and_spends_points() {
        const MENU: Input = Input { menu: true, ..IDLE };
        const SHEET: Input = Input { sheet: true, ..IDLE };
        const DOWN: Input = Input { stick: Vec2::NEG_Y, ..IDLE };
        let mut w = world(2);
        w.heroes[1].points = 1;
        w.step([IDLE, SHEET]);
        let tick = w.tick;
        // 버튼을 누르고 있어도 다시 닫히지 않는다.
        w.step([IDLE, SHEET]);
        assert_eq!((w.menu, w.rows()), (Some([0, 0]), &crate::SHEET[..]));
        // 능력치 창에서 2P가 둘째 줄의 체력을 올린다.
        w.step([IDLE, DOWN]);
        w.step([JUMP; 2]);
        w.step([JUMP; 2]);
        assert_eq!((w.menu, w.drain, w.heroes[1].max_hp(), w.heroes[1].points), (Some([0, 1]), true, 115.0, 0));
        assert_eq!(w.tick, tick);
        // 창을 닫지 않고 설정으로 건너갈 수는 없고, 설정에서는 능력치로 바로 건너간다.
        w.step([MENU, IDLE]);
        assert_eq!(w.menu, None);
        w.step([IDLE; 2]);
        w.step([MENU, IDLE]);
        assert!(w.menu.is_some() && !w.sheet && !w.rows().iter().any(|c| matches!(c, Choice::Stat(_))));
        w.step([SHEET, IDLE]);
        assert!(w.menu.is_some() && w.sheet);
        w.step([IDLE; 2]);
        w.step([SHEET, IDLE]);
        assert_eq!(w.menu, None);
        w.step([IDLE; 2]);
        // 설정에서 1P가 체력 감소를 끈다.
        w.step([MENU, IDLE]);
        let tick = w.tick;
        w.step([JUMP, IDLE]);
        assert!(!w.drain);
        w.step([MENU, IDLE]);
        assert_eq!((w.menu, w.tick), (None, tick));
        w.step([MENU, IDLE]);
        assert_eq!((w.menu, w.tick), (None, tick + 1));
        let hp = w.heroes[0].hp;
        (0..60).for_each(|_| w.step([IDLE; 2]));
        assert_eq!(w.heroes[0].hp, hp);
    }

    /// 가방에서는 가진 무기만 들 수 있고, 메뉴의 줄은 움직이지 않는다. 짝의 장은 그대로다.
    #[test]
    fn the_bag_hands_over_only_what_is_owned() {
        const SWAP: Input = Input { swap: true, ..IDLE };
        let mut w = world(2);
        w.party.weapons = vec![0, rpg::GUST];
        w.step([Input { sheet: true, ..IDLE }, IDLE]);
        let tap = |w: &mut World, input: Input| {
            w.step([input, IDLE]);
            w.step([IDLE; 2]);
        };
        tap(&mut w, SWAP);
        assert_eq!(w.bag, [Some(0), None]);
        let stick = |x, y| Input { stick: Vec2::new(x, y), ..IDLE };
        // 가지지 않은 옆 칸, 아랫줄의 바람, 맨 끝의 동전 주머니
        tap(&mut w, stick(1.0, 0.0));
        tap(&mut w, JUMP);
        assert_eq!((w.bag[0], w.heroes[0].weapon), (Some(1), 0));
        tap(&mut w, stick(0.0, -1.0));
        tap(&mut w, JUMP);
        assert_eq!((w.heroes[0].weapon, w.heroes[1].weapon), (rpg::GUST, 0));
        for input in [stick(0.0, -1.0), stick(-1.0, 0.0), stick(-1.0, 0.0), JUMP] {
            tap(&mut w, input);
        }
        assert_eq!((w.bag[0], w.menu, w.heroes[0].weapon), (Some(rpg::BAG_CELLS - 1), Some([0; 2]), rpg::GUST));
        // 보던 장은 남지만, 설정 메뉴에서는 가방이 움직이지 않는다.
        for input in [Input { menu: true, ..IDLE }, Input { menu: true, ..IDLE }, stick(0.0, -1.0)] {
            tap(&mut w, input);
        }
        assert_eq!((w.bag[0], w.menu, w.sheet), (Some(rpg::BAG_CELLS - 1), Some([1, 0]), false));
        // 메뉴에서 무기 바꾸기를 누르면 능력치 창으로 건너가고, 한 번 더 누르면 장을 넘긴다.
        tap(&mut w, SWAP);
        assert!(w.sheet && w.bag[0].is_some());
        tap(&mut w, SWAP);
        assert_eq!(w.bag, [None; 2]);
        // 가방에는 모든 무기가 한 번씩 있다.
        assert!((0..rpg::WEAPONS.len()).all(|n| rpg::BAG.iter().filter(|&&b| b == rpg::Ware::Weapon(n)).count() == 1) && rpg::BAG_CELLS % rpg::BAG_WIDE == 0);
    }

    /// 버튼을 바꾸면 들어올 때 누르는 A가 대시나 공격일 수 있다.
    #[test]
    fn joining_with_any_button_keeps_the_story() {
        for press in [Input { dash: true, ..IDLE }, Input { attack: true, ..IDLE }] {
            let mut w = World::new(Level::of(Place::Roof));
            w.story = true;
            w.join(0);
            while w.talk.as_ref().is_none_or(|t| t.wait > 0) {
                w.step([IDLE; 2]);
                assert!(w.tick < 600, "깨어나서 말이 없다");
            }
            let line = |w: &World| w.talk.as_ref().map(|t| t.line().text);
            let first = line(&w);
            assert!(first.is_some());
            w.join(1);
            w.step([IDLE, press]);
            assert_eq!(line(&w), first);
            w.step([IDLE; 2]);
            w.step([IDLE, Input { dash: true, ..IDLE }]);
            assert_eq!(line(&w), None);
        }
    }

    #[test]
    fn joining_press_does_not_choose_anything() {
        let mut w = world(1);
        w.heroes[1].points = 1;
        (w.menu, w.sheet) = (Some([0; 2]), true);
        w.join(1);
        w.step([IDLE, JUMP]);
        assert_eq!(w.heroes[1].points, 1);
        w.step([IDLE; 2]);
        w.step([IDLE, JUMP]);
        assert_eq!(w.heroes[1].points, 0);
    }

    #[test]
    fn winning_fights_levels_both_up() {
        let mut w = world(2);
        w.heroes[1].hp = 10.0;
        for e in 0..3 {
            w.strike(e, rpg::SMASH, false);
        }
        assert!(w.party.level >= 2 && w.kills == 3);
        assert_eq!(w.heroes[0].points, w.party.level - 1);
        assert_eq!((w.heroes[1].points, w.heroes[1].hp), (w.party.level - 1, 100.0));
        // 이미 쓰러진 적에게서는 더 얻지 못한다.
        let xp = (w.party.level, w.party.xp);
        w.strike(0, rpg::SMASH, false);
        assert_eq!((w.party.level, w.party.xp), xp);
    }

    #[test]
    fn course_can_be_finished_alone_and_together() {
        for players in [1, 2] {
            let w = run_bots(players);
            assert!(w.finished.is_some(), "{players}인 완주 실패");
            assert_eq!((w.falls, w.faints), (0, 0), "체력 {:?}", w.heroes);
            assert!(w.kills > 0);
        }
    }

    #[test]
    fn neither_can_finish_without_the_other() {
        for i in 0..2 {
            let mut w = world(2);
            for _ in 0..60 * 60 {
                let mut inputs = [IDLE; 2];
                // 뒤처진 동료가 끌려오지 않도록 출발점에 남은 상황만 본다.
                inputs[i] = w.bot(i);
                w.step(inputs);
            }
            assert!(w.finished.is_none(), "{}P 혼자 완주했다", i + 1);
        }
    }

    #[test]
    fn same_input_gives_same_result() {
        let (a, b) = (run_bots(2), run_bots(2));
        assert_eq!(a.finished, b.finished);
        assert_eq!(player(&a, 1).pos, player(&b, 1).pos);
    }

    #[test]
    fn rolling_downhill_beats_running() {
        let mut w = world(1);
        let top_of_slope = w.level.lane_at(130.0, -1.0);
        put_on(&mut w, 0, top_of_slope);
        let mut top: f32 = 0.0;
        for _ in 0..240 {
            let on_slope = player(&w, 0).ground.is_some_and(|n| n.y < 0.99);
            w.step([Input { roll: on_slope, ..w.bot(0) }, IDLE]);
            top = top.max(player(&w, 0).speed());
        }
        assert!(top > RUN_SPEED + 4.0, "최고 속도 {top}");
        assert!(top <= MAX_SPEED + 0.1);
    }

    #[test]
    fn only_second_player_glides() {
        let airtime = |i: usize| {
            let mut w = world(2);
            w.level.enemies.clear();
            let mut inputs = [IDLE; 2];
            for t in 0..240 {
                inputs[i] = Input { jump: true, special: t > 26, ..IDLE };
                w.step(inputs);
                if t > 5 && player(&w, i).ground.is_some() {
                    return t;
                }
            }
            panic!("착지해야 한다");
        };
        assert!(airtime(0) < 45, "내려찍기 {}", airtime(0));
        assert!(airtime(1) > 75, "활공 {}", airtime(1));
    }

    /// 고리 앞 여러 거리, 좌우 위치, 높이에서 걸어 본다.
    #[test]
    fn hooks_catch_from_many_positions() {
        let level = Level::greybox();
        let mut tried = 0;
        for hook in level.hooks {
            for back in [6.0, 9.0, 13.0] {
                for side in [-2.5, 0.0, 2.5] {
                    for lift in [0.5, 3.0] {
                        let mut w = world(2);
                        for s in &mut w.level.switches {
                            s.on_until = u32::MAX;
                        }
                        let i = usize::from(w.level.lane_of(hook.pos) > 0.0);
                        let s = w.level.progress(hook.pos);
                        let dir = w.level.dir(s);
                        let ground = hook.pos.with_y(w.level.at(s).y);
                        put(&mut w, i, ground - dir * back + dir.cross(Vec3::Y) * side + Vec3::Y * lift);
                        w.players[i].as_mut().unwrap().facing = dir;
                        // 동료가 뒤처졌다고 끌려오지 않게 곁에 둔다.
                        let mate = w.level.firm_spot(s, if i == 0 { 1.0 } else { -1.0 });
                        put(&mut w, 1 - i, mate + Vec3::Y * RADIUS);
                        let mut inputs = [IDLE; 2];
                        inputs[i] = SPECIAL;
                        w.step(inputs);
                        let mut nearest = f32::INFINITY;
                        for _ in 0..HOOK_TICKS {
                            w.step([IDLE; 2]);
                            nearest = nearest.min(player(&w, i).pos.distance(hook.pos));
                        }
                        assert!(nearest < 1.7, "{hook:?} 뒤 {back} 옆 {side} 위 {lift}: {nearest}");
                        tried += 1;
                    }
                }
            }
        }
        println!("갈고리 {tried}가지");
    }

    #[test]
    fn unlit_hook_and_hook_beyond_barrier_do_not_catch() {
        let w = world(2);
        let lit = w.level.hooks.iter().position(|h| h.group.is_none()).unwrap();
        let unlit = w.level.hooks.iter().position(|h| h.group.is_some()).unwrap();
        let from = |i: usize| w.level.hooks[i].pos - w.level.dir(w.level.progress(w.level.hooks[i].pos)) * 10.0;
        let dir = w.level.dir(w.level.progress(from(lit)));
        assert!(w.pick_hook(from(lit), dir).is_some());
        // 꺼진 고리는 막 너머 켜진 고리의 맞은편에 있다.
        assert!(w.pick_hook(from(unlit), dir).is_none());
    }

    /// 날아가는 동안 언제 눌러도, 고리에 닿은 직후에 눌러도 튀어 나간다.
    #[test]
    fn launch_is_forgiving() {
        let launch = |press: Option<u32>| {
            let mut w = world(2);
            let hook = w.level.hooks[0].pos;
            let edge = w.level.firm_spot(w.level.progress(hook) - 13.0, 1.0);
            let beside = w_side(&w, edge);
            put(&mut w, 0, beside);
            put_on(&mut w, 1, edge);
            w.step([IDLE, SPECIAL]);
            let (mut arrived, mut top) = (None, 0.0_f32);
            for t in 0..70 {
                w.step([IDLE, if press == Some(t) { JUMP } else { IDLE }]);
                let p = player(&w, 1);
                if p.hook.is_none() {
                    arrived = arrived.or(Some(t));
                    top = top.max(p.speed());
                }
            }
            (arrived.unwrap(), top)
        };
        let (arrived, plain) = launch(None);
        assert!(plain < RUN_SPEED + 1.0, "점프하지 않은 속력 {plain}");
        for press in 1..arrived + LAUNCH_TICKS - 1 {
            let (_, speed) = launch(Some(press));
            assert!(speed > MAX_SPEED - 1.0, "도착 {arrived}틱, 누름 {press}틱: {speed}");
        }
        println!("튀어 나가기 입력 여유 {}틱", arrived + LAUNCH_TICKS - 2);
    }

    #[test]
    fn first_gap_needs_double_jump_and_crystal_needs_dash() {
        let run = |jump: bool, dash: bool| {
            let mut w = world(1);
            w.level.enemies.clear();
            for _ in 0..60 * 8 {
                if !jump {
                    w.players[0].as_mut().unwrap().air_jump = false;
                }
                let bot = w.bot(0);
                w.step([Input { dash: dash && bot.dash && jump, ..bot }, IDLE]);
            }
            (w.falls, w.level.progress(player(&w, 0).pos))
        };
        assert!(run(false, false).0 > 0, "한 번 점프로 건넜다");
        let (falls, stuck) = run(true, false);
        assert!(falls == 0 && stuck < 75.0, "대시 없이 {stuck}까지 갔다");
        assert!(run(true, true).1 > 75.0);
    }

    #[test]
    fn double_jump_works_once_and_stays_below_doors() {
        let mut w = world(1);
        let top = highest(&mut w, 0, 200, |t| Input { jump: t != 26 && t != 52, ..IDLE });
        let door = w.level.blocks[w.level.gates[0].block].half.y * 2.0;
        assert!((5.5..6.5).contains(&top), "2단 점프 높이 {top}");
        assert!(top + RADIUS < door);
    }

    #[test]
    fn dash_is_short_and_once_per_jump() {
        let mut w = world(1);
        w.level.enemies.clear();
        let start = player(&w, 0).pos;
        for _ in 0..DASH_TICKS {
            w.step([DASH, IDLE]);
        }
        let moved = player(&w, 0).pos.distance(start);
        assert!((4.5..6.5).contains(&moved), "대시 거리 {moved}");
        for _ in 0..60 {
            w.step([IDLE; 2]);
        }
        let mut dashes = 0;
        for t in 0..50 {
            let before = player(&w, 0).dash;
            w.step([Input { jump: true, dash: t % 2 == 0, ..IDLE }, IDLE]);
            let p = player(&w, 0);
            dashes += u32::from(p.dash > before && p.ground.is_none());
        }
        assert_eq!(dashes, 1);
    }

    #[test]
    fn first_player_rams_and_second_passes_through() {
        for i in 0..2 {
            let mut w = world(2);
            let e = w.level.enemies.iter().position(|e| e.kind == EnemyKind::Spiky).unwrap();
            let at = w.level.enemies[e].pos;
            w.players[i].as_mut().unwrap().facing = Vec3::NEG_Z;
            put(&mut w, i, at.with_y(RADIUS) + Vec3::Z * 2.5);
            let mut inputs = [IDLE; 2];
            inputs[i] = DASH;
            for _ in 0..DASH_TICKS {
                w.step(inputs);
            }
            assert_eq!(w.level.enemies[e].alive, i == 1);
            assert_eq!(player(&w, i).invulnerable, 0);
        }
    }

    /// 활공과 대시를 모두 써도 다리나 고리 없이는 건널 수 없어야 퍼즐이 성립한다.
    #[test]
    fn best_leap_cannot_skip_a_puzzle() {
        for i in 0..2 {
            let mut best: f32 = 0.0;
            for (air, dash_at) in [15, 26, 40, 50].into_iter().flat_map(|a| [20, 45, 70, 100, 140].map(|d| (a, d))) {
                let mut w = world(2);
                w.level.hooks.clear();
                let lane = if i == 0 { -1.0 } else { 1.0 };
                let gate = w.level.gates.iter().find(|g| g.group == if i == 0 { 3 } else { 2 }).unwrap().clone();
                let start = w.level.lane_at(gate.from - 1.0, lane);
                put_on(&mut w, i, start);
                let dir = w.level.dir(gate.from);
                w.cameras[i] = Camera::new(start, dir);
                w.players[i].as_mut().unwrap().vel = dir * (RUN_SPEED + 2.0);
                let mut reach: f32 = 0.0;
                for t in 0..300 {
                    let mut inputs = [IDLE; 2];
                    inputs[i] = Input {
                        stick: Vec2::Y,
                        jump: t != air,
                        special: i == 1 && t > air + 26,
                        dash: t == dash_at,
                        ..IDLE
                    };
                    w.step(inputs);
                    let p = player(&w, i);
                    if !p.active() || p.pos.y < start.y - 0.5 {
                        break;
                    }
                    reach = w.level.progress(p.pos) - gate.from;
                }
                best = best.max(reach);
                assert!(reach < gate.to - gate.from - 1.0, "{}P가 {reach}m를 건넌다", i + 1);
            }
            println!("{}P 최대 도약 {best}m", i + 1);
        }
    }

    fn w_side(w: &World, at: Vec3) -> Vec3 {
        w.level.firm_spot(w.level.progress(at), -1.0) + Vec3::Y * RADIUS
    }

    /// 상자가 놓인 길의 여러 자리에서 막 너머 발판으로 던져 본다.
    #[test]
    fn crate_lands_on_the_plate_from_many_positions() {
        // 동료가 발판 뒤에서 기다리거나, 이미 밟고 있거나.
        for (mate_back, along) in [0.0, 8.0].into_iter().flat_map(|m| [-8.0, -4.0, 0.0, 4.0, 8.0].map(|a| (m, a))) {
            for side in [-3.0, 0.0, 3.0] {
                for turn in [-0.6_f32, 0.0, 0.6] {
                    let mut w = world(2);
                    let plate = w.level.switches.iter().find(|s| s.group == 5).unwrap().pos;
                    let s = w.level.progress(plate);
                    let dir = w.level.dir(s);
                    let mate = w.level.firm_spot(s - mate_back, 1.0);
                    put(&mut w, 1, mate + Vec3::Y * RADIUS);
                    let from = w.level.lane_at(s + along, -1.0) + dir.cross(Vec3::Y) * side;
                    put_on(&mut w, 0, from);
                    w.level.crates[0].held = true;
                    w.step([IDLE; 2]);
                    let aim = (plate - from).with_y(0.0).normalize();
                    w.players[0].as_mut().unwrap().facing = glam::Quat::from_rotation_y(turn) * aim;
                    w.step([SPECIAL, IDLE]);
                    for _ in 0..CRATE_RETURN_TICKS + 90 {
                        w.step([IDLE; 2]);
                    }
                    let c = &w.level.crates[0];
                    assert!(on_plate(c.pos, plate), "앞뒤 {along} 옆 {side} 각도 {turn}: {c:?}");
                    assert!(w.level.gates.iter().filter(|g| g.group == 5).all(|g| g.t == 1.0));
                }
            }
        }
    }

    /// 수정은 부딪힌 자리와 돌진한 쪽을 알리고, 상자는 떨어질 때만 쿵 하고 놓여 있을 때는 조용하다.
    #[test]
    fn breaking_and_landing_are_told_once() {
        let mut w = world(1);
        w.level.enemies.clear();
        let mut broken = vec![];
        for _ in 0..60 * 12 {
            let bot = w.bot(0);
            w.step([bot, IDLE]);
            let at = player(&w, 0).pos;
            broken.extend(w.notices.iter().filter(|n| n.tick + 1 == w.tick).filter_map(|n| match n.event {
                Event::Shatter { half, way, .. } => Some((n.pos.distance(at), half, way)),
                _ => None,
            }));
        }
        assert!(!broken.is_empty(), "수정이 깨지지 않았다");
        assert!(broken.iter().all(|(far, half, way)| *far < 3.0 && half.min_element() > 0.0 && way.length() > 0.5), "{broken:?}");

        let mut w = world(2);
        let mut thuds = |drop: f32| {
            w.level.crates[0].pos.y += drop;
            let mut heard = 0;
            for _ in 0..90 {
                w.step([IDLE; 2]);
                heard += w.notices.iter().filter(|n| n.tick + 1 == w.tick && matches!(n.event, Event::Thud(_))).count();
            }
            heard
        };
        assert_eq!((thuds(0.0), thuds(4.0)), (0, 1));
    }

    #[test]
    fn misthrown_crate_comes_home() {
        let mut w = world(2);
        w.level.crates[0].pos += Vec3::X * 40.0;
        for _ in 0..CRATE_RETURN_TICKS + 30 {
            w.step([IDLE; 2]);
        }
        assert!(w.level.crates[0].pos.distance(w.level.crates[0].home) < 0.1);
    }

    #[test]
    fn wrong_order_resets_the_sequence() {
        let mut w = world(2);
        let at = |w: &World, order| w.level.switches.iter().position(|s| s.order == Some(order)).unwrap();
        let (a, b, c) = (at(&w, 0), at(&w, 1), at(&w, 2));
        w.hit_target(a);
        assert_eq!(w.notices.last().unwrap().event, Event::Struck);
        w.hit_target(c);
        assert_eq!(w.notices.last().unwrap().event, Event::Fizzle);
        assert_eq!(w.sequence_done(7), 0);
        for hit in [a, b, c] {
            w.hit_target(hit);
        }
        assert!(w.level.group_on(7, w.tick));
    }

    #[test]
    fn pound_hits_everything_around() {
        let mut w = world(1);
        let spiky = w.level.enemies.iter().position(|e| e.kind == EnemyKind::Spiky).unwrap();
        let beside = w.level.enemies[spiky].home + Vec3::Y * 4.0;
        put(&mut w, 0, beside);
        w.step([IDLE; 2]);
        for _ in 0..30 {
            w.step([SPECIAL, IDLE]);
        }
        assert!(!w.level.enemies[spiky].alive);
        assert_eq!(player(&w, 0).invulnerable, 0, "맞지 않아야 한다");
    }

    #[test]
    fn stomp_beats_chaser_but_not_spiky() {
        for (kind, dies) in [(EnemyKind::Chaser, true), (EnemyKind::Spiky, false)] {
            let mut w = world(1);
            let e = w.level.enemies.iter().position(|e| e.kind == kind).unwrap();
            for _ in 0..60 {
                let above = w.level.enemies[e].pos.with_y(player(&w, 0).pos.y);
                if w.kills == 0 && player(&w, 0).invulnerable == 0 {
                    let high = above.with_y(if w.tick == 10 { 3.0 } else { above.y });
                    put(&mut w, 0, high);
                }
                w.step([IDLE; 2]);
            }
            assert_eq!(!w.level.enemies[e].alive, dies, "{kind:?}");
            assert_eq!(w.kills, u32::from(dies));
        }
    }

    #[test]
    fn target_opens_the_partners_door_for_good() {
        let mut w = world(2);
        let target = w.level.switches[0].pos;
        let from = w.level.firm_spot(w.level.progress(target) - 8.0, -1.0);
        w.level.enemies.clear();
        put_on(&mut w, 0, from);
        for _ in 0..90 {
            w.step([ATTACK, IDLE]);
        }
        assert_eq!(w.level.gates[0].lane, 1.0);
        assert_eq!(w.level.gates[0].t, 1.0);
        assert_eq!(w.level.gates[1].t, 0.0);
    }

    #[test]
    fn plate_holds_the_partners_bridge_only_while_pressed() {
        let mut w = world(2);
        let plate = w.level.switches.iter().find(|s| s.group == 2).unwrap().pos;
        let bridge = w.level.gates.iter().position(|g| g.group == 2).unwrap();
        let beside = w.level.firm_spot(w.level.progress(plate), 1.0);
        put(&mut w, 1, beside + Vec3::Y * RADIUS);
        put_on(&mut w, 0, plate);
        for _ in 0..60 {
            w.step([IDLE; 2]);
        }
        assert_eq!(w.level.gates[bridge].t, 1.0);
        let off_plate = plate - w.level.dir(w.level.progress(plate)) * 8.0;
        put_on(&mut w, 0, off_plate);
        for _ in 0..PLATE_TICKS + 60 {
            w.step([IDLE; 2]);
        }
        assert_eq!(w.level.gates[bridge].t, 0.0);
    }

    #[test]
    fn fallen_player_returns_and_partner_can_speed_it_up() {
        for rescue in [false, true] {
            let mut w = world(2);
            w.level.enemies.clear();
            let home = w.level.at(25.0) + Vec3::Y * RADIUS;
            put_on(&mut w, 1, home - Vec3::Y * RADIUS);
            put(&mut w, 1, home - Vec3::Y * (FALL_DEPTH + 2.0));
            w.step([IDLE; 2]);
            assert!(!player(&w, 1).active());
            // 동료가 버블 뒤에서 앞을 보고 쏜다.
            let behind = home - player(&w, 0).facing * 18.0;
            put(&mut w, 0, behind);
            let mut ticks = 0;
            while !player(&w, 1).active() {
                w.step([Input { attack: rescue && ticks > 60, ..IDLE }, IDLE]);
                ticks += 1;
                assert!(ticks <= BUBBLE_TICKS);
            }
            let back = player(&w, 1).pos.distance(home);
            assert!((5.0..15.0).contains(&back), "도움닫기 거리 {back}");
            assert_eq!(ticks < 100, rescue, "{ticks}틱");
        }
    }

    #[test]
    fn straggler_is_brought_beside_the_leader() {
        let mut w = world(2);
        let far = w.level.firm_spot(170.0, -1.0);
        put_on(&mut w, 0, far);
        for _ in 0..BUBBLE_TICKS + 30 {
            w.step([IDLE; 2]);
        }
        let p = player(&w, 1);
        assert!(p.active() && p.ground.is_some());
        assert!(p.pos.distance(player(&w, 0).pos) < 20.0);
        assert_ne!(w.level.lane_of(p.pos), w.level.lane_of(far));
    }

    #[test]
    fn enemies_and_switches_stand_on_firm_floor() {
        let level = Level::greybox();
        for e in &level.enemies {
            for side in [-ENEMY_LEASH, 0.0, ENEMY_LEASH] {
                assert!(level.firm(e.home - Vec3::Y * 0.6 + e.across * side), "{e:?}");
            }
        }
        for s in level.switches.iter().filter(|s| s.kind == SwitchKind::Plate) {
            assert!(level.firm(s.pos) && level.firm(s.solo_pos), "{s:?}");
        }
    }
}
