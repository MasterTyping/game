//! 성의 모든 층이 함께 쓰는 것. 층은 방을 가로로 잇고 남쪽을 틔워, 카메라가 늘 북쪽을 본다.

use glam::{Quat, Vec2, Vec3};
use serde::{Deserialize, Serialize};

use crate::arena::Stage;
use crate::boss::{Boss, Hazard, Prop};
use crate::camera::{Act, View, Zone};
use crate::chat::Folk;
use crate::garden::wheel::Wheel;
use crate::level::{Block, Course, Gate, Level, Look, Switch, SwitchKind};
use crate::sign::Sign;
use crate::spell::{Frost, Pool, Spells};
use crate::rpg::{Element, Event, GUST, FLAME, Party, Skill, TIDE, Ware};
use crate::{DT, GRAVITY, Input, World, clock, crystal, garden, heart, throne, hub, rooms, shop};

/// 방의 남북 절반 길이.
pub const DEPTH: f32 = 7.0;
pub const WALL_HEIGHT: f32 = 10.0;
pub const DOOR_HEIGHT: f32 = 4.5;
pub(crate) const HEDGE: f32 = 0.8;
/// 새 방의 보이지 않는 벽 높이와, 이웃한 방 사이의 빈 거리.
const TALL: f32 = 60.0;
pub(crate) const APART: f32 = 42.0;
/// 적이 떨어뜨리는 동전.
pub const BOUNTY: u32 = 2;
const CAMP_REACH: f32 = 2.4;
const REACH: f32 = 1.3;
const SHOP_REACH: f32 = 2.0;
pub(crate) const DOOR_REACH: f32 = 2.6;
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
    /// 정원 앞뜰의 문으로 이어진 새 방. 벽차기와 2단 점프를 배운다.
    Rooms,
    /// 숨은 상점. 어느 층에서 들어왔든 나가면 그 층이다.
    Shop,
    /// 성의 심장 위. 아리 공주가 기다리는 마지막 무대다.
    Throne,
    /// 새로 짓는 1층. 다 될 때까지 실행 인자로만 연다.
    Roof,
    /// 새 층들을 잇는 우물 마당. 이것도 실행 인자로만 연다.
    Well,
    /// 새로 짓는 2층. 우물 마당의 둘째 문이나 실행 인자로 연다.
    Belfry,
    /// 새로 짓는 3층. 2층을 이기면 우물 마당에서, 아니면 실행 인자로 연다.
    Glass,
    /// 새로 짓는 4층. 3층을 이기면 우물 마당에서, 아니면 실행 인자로 연다.
    Keep,
    /// 새로 짓는 5층. 4층을 이기면 우물 마당에서, 아니면 실행 인자로 연다.
    Steeple,
    /// 새로 짓는 끝 층. 5층을 이기면 우물 마당에서, 아니면 실행 인자로 연다.
    Summit,
}

/// 다시 만든 곳 모두. 가는 차례이고 마당은 첫 층 다음이다.
pub const FLOORS: [Place; 7] = [Place::Roof, Place::Well, Place::Belfry, Place::Glass, Place::Keep, Place::Steeple, Place::Summit];

/// 안뜰에서 오갈 수 있는 층과 안뜰.
pub const PLACES: [Place; 6] = [Place::Hub, Place::Garden, Place::Clock, Place::Crystal, Place::Heart, Place::Throne];

impl Place {
    pub fn name(self) -> &'static str {
        match self {
            Place::Hub => "성의 안뜰",
            Place::Garden => "바람의 정원",
            Place::Clock => "태엽 탑",
            Place::Crystal => "수정 온실",
            Place::Heart => "성의 심장",
            Place::Rooms => "층층 화단과 마른 우물",
            Place::Shop => "모리의 상점",
            Place::Throne => "무지개 옥좌",
            Place::Roof => "너새의 지붕",
            Place::Well => "우물 마당",
            Place::Belfry => "당목의 종탑",
            Place::Glass => "반짝의 유리홀",
            Place::Keep => "그렝이의 옛 성",
            Place::Steeple => "볕뉘의 첨탑",
            Place::Summit => "남탑 꼭대기",
        }
    }

    /// 보스를 이기면 얻는 무기.
    pub fn prize(self) -> Option<usize> {
        match self {
            Place::Garden | Place::Roof => Some(GUST),
            Place::Clock | Place::Belfry => Some(FLAME),
            Place::Crystal | Place::Glass => Some(TIDE),
            Place::Hub | Place::Heart | Place::Rooms | Place::Shop | Place::Throne | Place::Well | Place::Keep | Place::Steeple | Place::Summit => None,
        }
    }

    /// 이곳을 끝낸 사람이 반드시 갖고 있는 능력. 탑과 온실은 순서가 자유라 갈고리가 양쪽에 있다.
    pub fn skills(self) -> &'static [Skill] {
        match self {
            Place::Rooms => &[Skill::WallKick, Skill::DoubleJump, Skill::Wind, Skill::Water],
            Place::Garden => &[Skill::WallKick, Skill::DoubleJump, Skill::Beast, Skill::Wind, Skill::Water, Skill::Earth, Skill::Fire],
            Place::Roof => &[Skill::WallKick, Skill::Wind, Skill::DoubleJump, Skill::Beast],
            Place::Clock => &[Skill::Pound, Skill::Hook],
            Place::Belfry => &[Skill::Hook],
            Place::Crystal => &[Skill::Hook, Skill::Dash],
            Place::Glass => &[Skill::Dash, Skill::Water],
            Place::Keep => &[Skill::Pound, Skill::Earth],
            Place::Hub | Place::Heart | Place::Shop | Place::Throne | Place::Well | Place::Steeple | Place::Summit => &[],
        }
    }

    /// 이곳에 처음 올 때까지 끝낸 층.
    pub(crate) fn before(self) -> &'static [Place] {
        match self {
            Place::Garden | Place::Rooms | Place::Shop | Place::Roof | Place::Well => &[],
            Place::Hub | Place::Clock | Place::Crystal => &[Place::Garden],
            Place::Belfry => &[Place::Roof],
            Place::Glass => &[Place::Roof, Place::Belfry],
            Place::Keep => &[Place::Roof, Place::Belfry, Place::Glass],
            Place::Steeple => &[Place::Roof, Place::Belfry, Place::Glass, Place::Keep],
            Place::Summit => &[Place::Roof, Place::Belfry, Place::Glass, Place::Keep, Place::Steeple],
            Place::Heart => &[Place::Garden, Place::Clock, Place::Crystal],
            Place::Throne => &[Place::Garden, Place::Clock, Place::Crystal, Place::Heart],
        }
    }

    /// 처음부터 다시 만드는 곳인지. 옛 층의 색유리와 원소의 옷 대신 돌과 나무와 사람의 모습 그대로다.
    pub fn remade(self) -> bool {
        matches!(self, Place::Roof | Place::Well | Place::Belfry | Place::Glass | Place::Keep | Place::Steeple | Place::Summit)
    }

    /// 이곳을 끝내면 가는 곳. 저장한 것을 이어 할 때도 같다.
    pub(crate) fn next(self) -> Place {
        match self {
            Place::Rooms => Place::Garden,
            // 도둑을 이기면 안뜰에 들르지 않고 옥좌로 올라간다.
            Place::Heart => Place::Throne,
            _ if self.remade() => Place::Well,
            _ => Place::Hub,
        }
    }

    /// 이야기가 끝나는 곳인지. 이름이 올라가는 동안 머문다.
    pub fn last(self) -> bool {
        matches!(self, Place::Throne | Place::Summit)
    }

    /// 이곳에 처음 올 때 가진 능력. 그 층에서 바로 시작할 때 쓴다.
    pub(crate) fn known(self) -> Vec<Skill> {
        self.before().iter().flat_map(|p| p.skills()).copied().collect()
    }

    /// 성의 심장은 세 층을 모두 깨야 열리고, 옥좌는 심장까지 깨야 열린다.
    pub fn open(self, party: &Party) -> bool {
        match self {
            Place::Heart => [Place::Garden, Place::Clock, Place::Crystal].iter().all(|p| party.cleared.contains(p)),
            Place::Throne => party.cleared.contains(&Place::Heart),
            Place::Belfry => party.cleared.contains(&Place::Roof),
            Place::Glass => party.cleared.contains(&Place::Belfry),
            Place::Keep => party.cleared.contains(&Place::Glass),
            Place::Steeple => party.cleared.contains(&Place::Keep),
            Place::Summit => party.cleared.contains(&Place::Steeple),
            _ => true,
        }
    }
}

/// 이 자리가 다른 판에서는 어떤지. 지은 그대로의 층은 2인용이므로 1인용의 값을 적는다.
#[derive(Clone, Debug)]
pub(crate) enum Swap {
    /// `Floor::winds`의 번호와 `anyone`.
    Wind(usize, bool),
    /// `Level::switches`의 번호와 `hold`.
    Hold(usize, Option<u32>),
    /// 동전이 지금 있는 자리와 다른 판에서의 자리.
    Coin(Vec3, Vec3),
}

#[derive(Clone, Debug)]
pub struct Floor {
    pub place: Place,
    /// 지금 1인용인지. 사람 수를 따르고 저장하지 않는다.
    pub solo: bool,
    /// 1인용과 2인용이 다른 곳.
    pub(crate) swaps: Vec<Swap>,
    /// 상점이면 누구의 가게인지. `shop::SHOPS`의 줄을 가리킨다.
    pub keep: Place,
    /// 상점의 놀이. 저장하지 않고, 가게를 나서면 처음으로 돌아간다.
    pub trick: Option<shop::Trick>,
    /// 서로 떨어진 높은 방들로 이루어졌다. 여러 단으로 쌓여 있어 겨누기, 안전한 자리, 그리기의 규칙이 다르다.
    pub tall: bool,
    /// 배치의 도장. 저장한 층의 상태가 이 배치의 것인지 가려낸다.
    pub(crate) stamp: u64,
    /// 새 층의 끝에 한 사람이 닿았는데 짝이 가만히 있은 틱.
    pub(crate) waited: u32,
    /// 서쪽 끝, 방을 나누는 벽들, 동쪽 끝의 x 좌표. 문은 모두 z = 0에 있다.
    pub edges: Vec<f32>,
    /// 아직 줍지 않은 동전.
    pub coins: Vec<Vec3>,
    /// 놓여 있는 열쇠. 주우면 `None`이 된다. 열쇠가 없는 층도 `None`이다.
    pub key: Option<Vec3>,
    pub goods: Vec<Good>,
    /// 이 층의 상점에서 파는 것과 값.
    pub wares: Vec<(Ware, u32)>,
    /// 놓여 있는 무기와 자리.
    pub finds: Vec<(Vec3, usize)>,
    pub winds: Vec<Wind>,
    /// 사람을 태우고 흐르는 바람길.
    pub currents: Vec<crate::current::Current>,
    pub movers: Vec<Mover>,
    pub blades: Vec<Blade>,
    pub drops: Vec<Drop>,
    pub sprouts: Vec<Sprout>,
    /// 바닥 밑의 호수를 건네주는 고래.
    pub whale: Option<crate::crystal::whale::Whale>,
    pub doors: Vec<Door>,
    /// 같은 층의 방과 방을 잇는 문.
    pub passages: Vec<Passage>,
    pub nets: Vec<Net>,
    pub zones: Vec<Zone>,
    /// 둘이면 한 화면을 함께 보는 방의 번호와 그 화면. 나머지 방은 늘 나눠 본다.
    pub(crate) shared: Vec<(usize, View)>,
    /// 나눈 화면을 위아래로 놓는 방. 나머지는 왼쪽과 오른쪽이다.
    pub(crate) stacked: Vec<usize>,
    /// 처음 들어설 때 잠깐 보여 주는 방의 번호와 그 화면.
    pub(crate) reveals: Vec<(usize, View)>,
    /// 열릴 때 놀이를 멈추지 않고 비추는 장치의 묶음 번호와, 그 화면과 틱.
    pub(crate) beats: Vec<(usize, View, u32)>,
    /// 저장하는 이정표. 불이 들어온 곳에서 다시 시작한다.
    pub camps: Vec<Vec3>,
    /// 마지막으로 불을 켠 이정표의 번호.
    pub camp: Option<usize>,
    /// 켜지면 층이 끝나는 스위치의 번호. 없으면 길 끝에 닿아야 끝난다.
    pub last: Option<usize>,
    /// 한 번이라도 들어가 본 방. 지도에 그린다.
    pub visited: Vec<bool>,
    /// 말을 걸 수 있는 이웃.
    pub folks: Vec<Folk>,
    pub boss: Option<Boss>,
    /// 보스가 있는 방의 땅.
    pub stage: Stage,
    /// 심장의 구르는 방.
    pub drum: Option<crate::heart::drum::Drum>,
    /// 타고 건너는 큰 물레바퀴.
    pub wheel: Option<Wheel>,
    pub hazards: Vec<Hazard>,
    /// 보스가 만든, 건드릴 수 있는 물건.
    pub props: Vec<Prop>,
    /// 보스를 이긴 뒤 떨어지는 등롱과, 박혀서 상을 줬는지.
    pub sign: Option<Sign>,
    pub signed: bool,
    /// 원소 스킬로 만들어져 곧 사라질 것들.
    pub spells: Spells,
    /// 채우고 얼려서 건너는 웅덩이.
    pub pools: Vec<Pool>,
    /// 원소 스킬이 듣는 방. 옛 층의 방은 스킬 없이 푸는 것이라 새로 지을 때 `Level::casting`으로 켠다. 보스방은 켜지 않는다.
    pub casts: Vec<usize>,
    /// 이 층에서 쓰는 한 원소. 없으면 배운 것을 골라 쓴다.
    pub only: Option<Element>,
    /// 값 하나로 함께 움직이는 상자들.
    pub sets: Vec<crate::turn::Set>,
    /// 사람마다 화면을 옆으로 기울일 각도(라디안). 12도를 넘지 않고, 흔들림이 적은 설정에서는 기울지 않는다.
    pub bank: [f32; 2],
    /// 층마다의 장치. 제 층의 것만 쓴다. 새 방은 정원의 것을 쓴다.
    pub garden: garden::works::Works,
    pub clock: clock::works::Works,
    pub crystal: crystal::works::Works,
    pub heart: heart::works::Works,
    pub throne: throne::works::Works,
    pub hub: hub::works::Works,
    pub well: crate::well::Works,
    pub belfry: crate::belfry::Works,
    pub glass: crate::glass::Works,
    /// `keep`은 가게 주인의 층이라 다른 이름을 쓴다.
    pub fort: crate::keep::Works,
    /// 첨탑의 방들이 기억하는 것.
    pub steeple: crate::steeple::Works,
    /// 끝 층의 거중기와 아래 문.
    pub summit: crate::summit::Works,
    /// 놀이를 멈추지 않고 화면 밑에 뜨는 말. 새 층들이 함께 쓴다.
    pub(crate) calls: crate::keep::tale::Calls,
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
    /// 날개가 없어도, 아무것도 누르지 않아도 띄운다.
    pub anyone: bool,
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
    /// 이 번호의 스위치가 켜져야 나타난다.
    pub group: Option<usize>,
    /// 있으면 `from`과 `to` 대신 축에 매달려 흔들린다.
    pub arm: Option<Arm>,
    pub frost: Frost,
}

/// 발판을 매단 긴 팔. 스위치 하나라도 켜져 있으면 크게, 아니면 작게 흔들린다.
#[derive(Clone, Debug)]
pub struct Arm {
    pub pivot: Vec3,
    pub long: f32,
    pub groups: [usize; 2],
    /// 지금 기우는 각과 작고 큰 끝.
    pub lean: f32,
    pub leans: [f32; 2],
}

/// 두 자리를 오가는 톱니. 닿으면 다친다. 쓰러뜨릴 수 없다.
#[derive(Clone, Debug)]
pub struct Blade {
    pub from: Vec3,
    pub to: Vec3,
    pub period: u32,
    pub phase: f32,
    pub radius: f32,
    /// 톱니 대신 흔들리는 등불.
    pub lamp: Option<Lamp>,
    pub frost: Frost,
}

/// `from`이 켜지면 나타나고 `until`이 켜지면 없어지는 등불.
#[derive(Clone, Copy, Debug)]
pub struct Lamp {
    pub from: usize,
    pub until: usize,
    pub lit: bool,
}

/// 천장에서 되풀이해 떨어지는 돌이나 등불. 흔들려 알린 뒤에 떨어진다.
#[derive(Clone, Debug)]
pub struct Drop {
    pub top: Vec3,
    /// 부서지는 바닥의 높이.
    pub floor: f32,
    pub period: u32,
    /// 늦게 시작하는 틱.
    pub late: u32,
    pub lamp: bool,
    /// 이 번호의 스위치가 켜졌는지가 값과 같을 때만 떨어진다.
    pub when: Option<(usize, bool)>,
    pub on: bool,
    pub frost: Frost,
}

/// 방울을 맞히면 한동안 `low`에서 `high`로 자라는 발판.
#[derive(Clone, Debug)]
pub struct Sprout {
    pub block: usize,
    pub low: Vec3,
    pub high: Vec3,
    pub until: u32,
}

/// 다른 층이나 상점으로 가는 문.
#[derive(Clone, Debug)]
pub struct Door {
    pub to: Place,
    pub pos: Vec3,
    /// 문을 덮은 `Look::Secret`의 번호. 쏴서 치우기 전에는 문이 없는 것과 같다.
    pub hidden: Option<usize>,
}

/// 떨어져 있는 두 방을 잇는 문. 둘이 늘 함께 지난다.
#[derive(Clone, Debug)]
pub struct Passage {
    /// 양쪽 문의 바닥 자리와 나오는 쪽.
    pub ends: [(Vec3, Vec3); 2],
    /// 열리는 데 필요한 능력과 스위치의 번호.
    pub skill: Option<Skill>,
    pub group: Option<usize>,
    /// 한 번이라도 지났다.
    pub used: bool,
    /// 새 층에서 한 사람이 문 앞에 섰는데 짝이 가만히 있은 틱.
    pub(crate) waited: u32,
}

/// 높은 곳에서 떨어진 사람을 받는 바람 그물.
#[derive(Clone, Copy, Debug)]
pub struct Net {
    /// 북서쪽과 남동쪽 귀퉁이의 x와 z.
    pub low: Vec2,
    pub high: Vec2,
    pub top: f32,
    /// 이 번호의 스위치가 켜져야 생긴다.
    pub group: Option<usize>,
}

impl Net {
    /// 발이 이번 틱에 `feet`의 앞 높이에서 뒤 높이로 윗면을 지나 내려갔는지.
    pub(crate) fn crossed(&self, p: Vec3, feet: [f32; 2]) -> bool {
        let at = Vec2::new(p.x, p.z);
        at.cmpge(self.low).all() && at.cmple(self.high).all() && feet[0] > self.top && feet[1] <= self.top
    }
}

/// 0에서 1로 갔다가 돌아온다. 양 끝에서 느려진다.
fn swing(tick: u32, period: u32, phase: f32) -> f32 {
    let turn = (tick % period) as f32 / period as f32 + phase;
    (1.0 - (turn * std::f32::consts::TAU).cos()) / 2.0
}

impl Mover {
    pub(crate) fn at(&self, tick: u32) -> Vec3 {
        let tick = self.frost.clock(tick);
        if let Some(a) = &self.arm {
            let turn = -a.lean * ((tick as f32 / self.period as f32 + self.phase) * std::f32::consts::TAU).cos();
            return a.pivot + Vec3::new(turn.sin(), -turn.cos(), 0.0) * a.long;
        }
        self.from.lerp(self.to, swing(tick, self.period, self.phase))
    }
}

impl Blade {
    pub fn at(&self, tick: u32) -> Vec3 {
        self.from.lerp(self.to, swing(self.frost.clock(tick), self.period, self.phase))
    }
}

impl Drop {
    /// 떨어지기 전에 흔들리는 틱과 크기.
    pub const WARN: u32 = 50;
    pub const RADIUS: f32 = 0.7;

    /// 지금 있는 자리와 떨어지는 중인지. 부서진 뒤에는 없다.
    pub fn at(&self, tick: u32) -> Option<(Vec3, bool)> {
        let tick = self.frost.clock(tick);
        let age = (tick + self.period - self.late) % self.period;
        let fallen = age.saturating_sub(Self::WARN) as f32 * DT;
        let at = self.top - Vec3::Y * GRAVITY / 2.0 * fallen * fallen;
        (self.on && at.y > self.floor + Self::RADIUS * 0.5).then_some((at, age > Self::WARN))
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

    /// 닿으면 다치는 것들의 자리와 반지름.
    pub(crate) fn sharp(&self, tick: u32) -> impl Iterator<Item = (Vec3, f32)> {
        let drops = self.drops.iter().filter(move |d| !d.frost.holds(tick)).filter_map(move |d| d.at(tick)).filter(|d| d.1).map(|d| (d.0, Drop::RADIUS));
        let blades = self.blades.iter().filter(move |b| !b.frost.holds(tick) && b.lamp.is_none_or(|l| l.lit));
        blades.map(move |b| (b.at(tick), b.radius)).chain(drops)
    }

    /// 몇 번째 방인지.
    pub fn room(&self, p: Vec3) -> usize {
        self.walls().iter().filter(|&&x| p.x > x).count()
    }

    /// 방의 서쪽과 동쪽 끝. 넓은 층은 `edges`를 가운데로 두고 서로 떨어져 있다.
    pub fn span(&self, room: usize) -> [f32; 2] {
        let gap = if self.tall { APART / 2.0 } else { 0.0 };
        // 층의 양 끝은 벽이 있는 자리 그대로다.
        let inner = |n: usize| if n == 0 || n + 1 == self.edges.len() { 0.0 } else { gap };
        [self.edges[room] + inner(room), self.edges[room + 1] - inner(room + 1)]
    }

    pub fn lifts(&self, p: Vec3) -> bool {
        self.winds.iter().any(|w| w.lifts(p)) || self.spells.whirls(p)
    }

    pub(crate) fn hoists(&self, p: Vec3) -> bool {
        self.winds.iter().any(|w| w.anyone && w.lifts(p))
    }

    /// 다른 이정표에 막 닿아 불이 옮겨 붙었으면 그 자리. `touched`는 그 사람이 지난 틱에 닿아 있던 이정표다.
    pub(crate) fn light(&mut self, p: Vec3, touched: &mut Option<usize>) -> Option<Vec3> {
        // 새 방은 길이 넓어 이정표 옆을 그냥 지나치기 쉬우므로, 방의 깊이는 따지지 않는다.
        // 종탑과 옛 성은 한 탑을 감고 돌아, 깊이를 아주 버리면 탑의 다른 쪽을 지나면서도 켜진다.
        let deep = if matches!(self.place, Place::Belfry | Place::Keep | Place::Summit) { 0.2 } else if self.tall { 0.0 } else { 1.0 };
        let near = self.camps.iter().position(|&c| ((p - c) * Vec3::new(1.0, 1.0, deep)).length() < CAMP_REACH);
        // 두 이정표에 따로 선 둘이 불을 서로 빼앗지 않게, 새로 닿을 때만 켠다.
        if std::mem::replace(touched, near) == near {
            return None;
        }
        let near = near?;
        (self.camp.replace(near) != Some(near)).then_some(self.camps[near])
    }

    /// 손이 닿는 물건 가운데 가장 가까운 것. 이미 가진 것은 팔지 않는다.
    pub fn offer(&self, p: Vec3, party: &Party) -> Option<&Good> {
        let near = self.goods.iter().filter(|g| !party.has(g.ware) && g.pos.distance(p) < SHOP_REACH);
        near.min_by(|a, b| a.pos.distance(p).total_cmp(&b.pos.distance(p)))
    }

    pub fn price(&self, good: &Good, party: &Party) -> u32 {
        shop::price(self, good, party)
    }

    /// 손이 닿는 방 문의 번호와 이쪽 끝.
    pub fn passage(&self, p: Vec3) -> Option<(usize, usize)> {
        // 새 층에서는 둘이 다 건너면 저절로 지나고, 돌아오지 않는다.
        if self.place.remade() {
            return None;
        }
        let ends = self.passages.iter().enumerate().flat_map(|(n, d)| [(n, 0, d.ends[0].0), (n, 1, d.ends[1].0)]);
        ends.map(|(n, side, at)| (n, side, at.distance(p))).filter(|d| d.2 < DOOR_REACH).min_by(|a, b| a.2.total_cmp(&b.2)).map(|d| (d.0, d.1))
    }

    /// 손이 닿는 동전, 열쇠, 무기를 줍는다. 주운 무기를 돌려주고, 동전과 열쇠가 있던 자리는 `taken`에 적는다.
    pub(crate) fn collect(&mut self, p: Vec3, party: &mut Party, taken: &mut Vec<(Event, Vec3)>) -> Option<usize> {
        if self.place == Place::Hub {
            party.trove.extend(self.coins.iter().filter(|c| c.distance(p) <= REACH).map(|c| c.round().as_ivec3().to_array()));
        }
        let coins = self.coins.extract_if(.., |c| c.distance(p) <= REACH);
        taken.extend(coins.map(|c| (Event::Coin, c)).inspect(|_| party.purse += 1));
        taken.extend(self.key.take_if(|k| k.distance(p) <= REACH).map(|k| (Event::Key, k)));
        let found = self.finds.iter().position(|(at, _)| at.distance(p) < REACH)?;
        Some(self.finds.swap_remove(found).1)
    }

    /// 싸우는 중인 보스.
    pub fn fighting(&self) -> Option<&Boss> {
        self.boss.as_ref().filter(|b| b.awake && b.hp > 0.0)
    }
}

impl Level {
    /// 확인용. `keep` 층에서 들어가는 가게.
    pub fn shop(keep: Place) -> Self {
        shop::level(keep, &Level::of(keep).floor_mut().wares)
    }

    pub fn of(place: Place) -> Self {
        let mut level = match place {
            Place::Hub => hub::level(),
            Place::Garden => garden::level(),
            Place::Clock => clock::level(),
            Place::Crystal => crystal::level(),
            Place::Heart => heart::level(),
            Place::Throne => throne::level(),
            Place::Rooms => rooms::level(),
            Place::Roof => crate::roof::level(),
            Place::Well => crate::well::level(),
            Place::Belfry => crate::belfry::level(),
            Place::Glass => crate::glass::level(),
            Place::Keep => crate::keep::level(),
            Place::Steeple => crate::steeple::level(),
            Place::Summit => crate::summit::level(),
            Place::Shop => shop::level(Place::Hub, &[]),
        };
        let floor = level.floor_mut();
        if let Some(room) = floor.boss.as_ref().filter(|_| floor.stage.plots.is_empty()).map(|b| floor.room(b.home)) {
            let [west, east] = floor.span(room);
            floor.stage = Stage::strip(west, east);
        }
        level.floor_mut().stamp = level.stamp();
        level
    }

    /// 1인용과 2인용을 바꾼다. 상자, 스위치, 문, 적, 이정표의 자리와 차례는 두 판이 같다.
    pub(crate) fn recrew(&mut self, solo: bool) {
        let Some(floor) = self.floor.as_mut().filter(|f| f.solo != solo) else { return };
        floor.solo = solo;
        for swap in &mut floor.swaps {
            match swap {
                Swap::Wind(n, anyone) => std::mem::swap(&mut floor.winds[*n].anyone, anyone),
                Swap::Hold(n, hold) => std::mem::swap(&mut self.switches[*n].hold, hold),
                Swap::Coin(here, there) => {
                    // 이미 주운 동전은 돌아오지 않는다.
                    floor.coins.iter_mut().filter(|c| **c == *here).for_each(|c| *c = *there);
                    std::mem::swap(here, there);
                }
            }
        }
    }

    /// 저장 파일이 차례로 가리키는 것들의 자리를 섞은 값(FNV-1a). PC마다 소수 끝자리가 달라도 같게 밀리미터로 센다.
    fn stamp(&self) -> u64 {
        let blocks = self.blocks.iter().flat_map(|b| [b.center, b.half]);
        let things = self.enemies.iter().map(|e| e.home).chain(self.switches.iter().map(|s| s.pos));
        let camps = self.floor.iter().flat_map(|f| f.camps.iter().copied());
        let numbers = blocks.chain(things).chain(camps).flat_map(|p| p.to_array());
        numbers.fold(0xcbf2_9ce4_8422_2325, |hash, x| (hash ^ (x * 1000.0).round() as i64 as u64).wrapping_mul(0x100_0000_01b3))
    }

    /// 방 바닥의 북쪽과 남쪽 끝. 지도에 쓴다.
    pub fn deep(&self, room: usize) -> [f32; 2] {
        let [west, east] = self.floor.as_ref().map_or([0.0; 2], |f| f.span(room));
        let grounds = self.blocks.iter().filter(|b| b.look == Look::Floor && (west..=east).contains(&b.center.x));
        let ends = grounds.fold([f32::MAX, f32::MIN], |[n, s], b| [n.min(b.center.z - b.half.x), s.max(b.center.z + b.half.x)]);
        if ends[0] < ends[1] {
            return ends;
        }
        // 바닥을 층이 직접 그리는 방은 그 상자들의 끝에서 잰다.
        let wide = |b: &Block| (b.rot * Vec3::X * b.half.x).z.abs() + (b.rot * Vec3::Y * b.half.y).z.abs() + (b.rot * Vec3::Z * b.half.z).z.abs();
        let stages = self.blocks.iter().filter(|b| b.look == Look::Stage && (west..=east).contains(&b.center.x));
        let ends = stages.fold([f32::MAX, f32::MIN], |[n, s], b| [n.min(b.center.z - wide(b)), s.max(b.center.z + wide(b))]);
        if ends[0] < ends[1] { ends } else { [-DEPTH, DEPTH] }
    }

    pub(crate) fn floor_mut(&mut self) -> &mut Floor {
        self.floor.as_mut().expect("층을 만드는 중이다")
    }

    /// 떨어져 있는 방들로 이루어진 층. `spans`는 방마다 서쪽과 동쪽 끝이고, 벽과 바닥은 `chamber`로 놓는다.
    pub(crate) fn rooms(place: Place, spans: &[[f32; 2]], exit: f32) -> Self {
        assert!(spans.windows(2).all(|w| w[1][0] - w[0][1] == APART), "방 사이는 {APART}m여야 한다");
        let between = spans.windows(2).map(|w| w[0][1] + APART / 2.0);
        let edges: Vec<f32> = [spans[0][0]].into_iter().chain(between).chain([spans[spans.len() - 1][1]]).collect();
        let mut level = Level::bare(place, &edges, exit);
        level.floor_mut().tall = true;
        level
    }

    /// 바닥 하나를 네 벽으로 두른 방. `high`는 서, 동, 북, 남쪽 벽이 보이는 높이고 그 위는 보이지 않게 막는다.
    pub(crate) fn chamber(&mut self, [west, east]: [f32; 2], [north, south]: [f32; 2], high: [f32; 4]) {
        self.ground([west, east], [north, south]);
        self.fence([west, east], [north, south], high);
    }

    /// 윗면이 0인 바닥.
    pub(crate) fn ground(&mut self, [west, east]: [f32; 2], [north, south]: [f32; 2]) {
        // 바닥은 진행 방향으로 길게 놓아야 밑의 바위와 풀이 제대로 붙는다.
        self.blocks.push(Block {
            center: Vec3::new((west + east) / 2.0, -1.0, (north + south) / 2.0),
            half: Vec3::new((south - north) / 2.0, 1.0, (east - west) / 2.0),
            rot: Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2),
            look: Look::Floor,
        });
    }

    /// 방을 두르는 네 벽. `high`는 `chamber`와 같다.
    pub(crate) fn fence(&mut self, [west, east]: [f32; 2], [north, south]: [f32; 2], high: [f32; 4]) {
        let v = Vec3::new;
        let sides = [
            (v(west - 1.0, 0.0, north), v(west, 0.0, south)),
            (v(east, 0.0, north), v(east + 1.0, 0.0, south)),
            (v(west - 1.0, 0.0, north - 1.0), v(east + 1.0, 0.0, north)),
            (v(west - 1.0, 0.0, south), v(east + 1.0, 0.0, south + 1.0)),
        ];
        for ((from, to), high) in sides.into_iter().zip(high) {
            self.wall(from.with_y(-2.0), to.with_y(high), if high > HEDGE { Look::Prop } else { Look::Hedge });
            self.wall(from.with_y(high), to.with_y(TALL), Look::Unseen);
        }
    }

    pub(crate) fn zone(&mut self, low: Vec3, high: Vec3, view: View) {
        self.floor_mut().zones.push(Zone { low, high, view, act: Act::Near });
    }

    /// 적은 화면을 그대로 쓰는 구역. 먼저 적은 구역이 이기므로 방을 덮는 구역보다 앞에 적는다.
    pub fn shot(&mut self, low: Vec3, high: Vec3, view: View) {
        assert!(view.steady(), "눈이 미끄러지는 동안 화면이 스틱의 방향에서 35도 넘게 돈다: {view:?}");
        self.floor_mut().zones.push(Zone { low, high, view, act: Act::Keep });
    }

    /// 둘이 다 이 안에 있는 동안 한 화면을 함께 보는 구역. 6m 벗어나면 나눈다. 혼자면 `shot`과 같다. 보스방에는 두지 않는다.
    pub fn both(&mut self, low: Vec3, high: Vec3, view: View) {
        assert!(!matches!(view, View::Rail { .. }), "둘을 함께 담을 수 없는 화면이다: {view:?}");
        self.floor_mut().zones.push(Zone { low, high, view, act: Act::Both });
    }

    /// `group`의 문이나 다리가 열릴 때 놀이를 멈추는 대신 `ticks`(60~90)동안 이 화면을 비춘다. 눈을 떼면 위험한 때에는 멈추는 연출로 돌아간다.
    pub fn beat(&mut self, group: usize, ticks: u32, view: View) {
        self.floor_mut().beats.push((group, view, ticks));
    }

    /// `room`번 방에서 원소 스킬이 듣게 한다.
    pub fn casting(&mut self, room: usize) {
        self.floor_mut().casts.push(room);
    }

    /// `inside`를 품은 벽을 `top`까지만 보이는 울타리로 바꾼다. 카메라가 그 너머에 서는 벽에 쓴다. 자리는 그대로라 저장한 층도 이어진다.
    pub(crate) fn lower(&mut self, inside: Vec3, top: f32) {
        let wall = self.blocks.iter_mut().find(|b| b.look == Look::Prop && ((inside - b.center).abs() - b.half).max_element() < 0.0);
        wall.unwrap_or_else(|| panic!("{inside}에 벽이 없다")).look = Look::Low(top);
    }

    /// 양 끝의 벽을 낮게 보인다. 사람의 등 뒤가 벽 너머일 때도 카메라가 물러설 수 있다.
    #[allow(dead_code, reason = "양 끝이 막힌 방이 쓴다")]
    pub(crate) fn sides_low(&mut self, [west, east]: [f32; 2]) {
        [west - 0.5, east + 0.5].into_iter().for_each(|x| self.lower(Vec3::new(x, 1.0, 0.0), HEDGE));
    }

    /// `foot`(북쪽 벽 바로 앞의 바닥)에 숨은 상점의 문을 둔다. 앞을 덮은 벽을 쏘면 드러난다.
    pub(crate) fn hidden_shop(&mut self, foot: Vec3, wares: &[(Ware, u32)]) {
        let block = self.wall(foot + Vec3::new(-1.7, 0.0, -0.9), foot + Vec3::new(1.7, 3.9, -0.2), Look::Secret);
        let floor = self.floor_mut();
        floor.doors.push(Door { to: Place::Shop, pos: foot, hidden: Some(block) });
        floor.wares = wares.into();
    }

    /// 두 방을 잇는 문. 끝마다 바닥 자리와 나오는 쪽을 적는다.
    pub(crate) fn passage(&mut self, ends: [(Vec3, Vec3); 2], skill: Option<Skill>, group: Option<usize>) {
        self.floor_mut().passages.push(Passage { ends, skill, group, used: false, waited: 0 });
    }

    /// 윗면이 `top`인 바람 그물.
    pub(crate) fn net(&mut self, [west, east]: [f32; 2], [north, south]: [f32; 2], top: f32) {
        self.floor_mut().nets.push(Net { low: Vec2::new(west, north), high: Vec2::new(east, south), top, group: None });
    }

    /// 벽과 바닥만 있는 층. `pits`는 바닥이 없는 x 구간이고, `exit`에 닿으면 층이 끝난다.
    #[cfg(test)]
    pub(crate) fn shell(place: Place, edges: &[f32], pits: &[[f32; 2]], exit: f32) -> Self {
        let mut l = Level::bare(place, edges, exit);
        const SKY: f32 = 45.0;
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
        l
    }

    /// 길과 방의 경계만 있는 빈 층.
    fn bare(place: Place, edges: &[f32], exit: f32) -> Self {
        let mut c = Course::new();
        c.yaw = -std::f32::consts::FRAC_PI_2;
        // 끝나기 2m 앞에서 완주로 친다.
        c.gap(exit + 2.0, 0.0);
        let mut l = c.level;
        l.floor = Some(Floor {
            place,
            solo: false,
            swaps: vec![],
            keep: Place::Hub,
            trick: None,
            tall: place == Place::Rooms,
            stamp: 0,
            waited: 0,
            edges: edges.into(),
            coins: vec![],
            key: None,
            goods: vec![],
            wares: vec![],
            finds: vec![],
            winds: vec![],
            currents: vec![],
            movers: vec![],
            blades: vec![],
            whale: None,
            drops: vec![],
            sprouts: vec![],
            doors: vec![],
            passages: vec![],
            nets: vec![],
            zones: vec![],
            shared: vec![],
            stacked: vec![],
            reveals: vec![],
            beats: vec![],
            camps: vec![],
            camp: None,
            last: None,
            visited: vec![false; edges.len() - 1],
            folks: vec![],
            boss: None,
            stage: Stage::default(),
            drum: None,
            wheel: None,
            hazards: vec![],
            props: vec![],
            sign: None,
            signed: false,
            spells: Spells::default(),
            pools: vec![],
            only: None,
            casts: if matches!(place, Place::Garden | Place::Rooms) { (0..edges.len() - 1).collect() } else { vec![] },
            sets: vec![],
            bank: [0.0; 2],
            garden: Default::default(),
            clock: Default::default(),
            crystal: Default::default(),
            heart: Default::default(),
            throne: Default::default(),
            hub: Default::default(),
            well: Default::default(),
            belfry: Default::default(),
            glass: Default::default(),
            fort: Default::default(),
            steeple: Default::default(),
            summit: Default::default(),
            calls: Default::default(),
        });
        l
    }

    /// 덩굴이 붙는 말뚝. `at`은 다리가 닿을 바닥이고, 번호가 있으면 그 스위치가 켜져야 붙는다.
    pub(crate) fn anchor(&mut self, at: Vec3, group: Option<usize>) {
        self.anchors.push(crate::level::Hook { pos: at, group });
    }

    /// 다 차면 수면 가운데가 `top`인 웅덩이. 번호가 있으면 그 스위치가 켜진 동안만 찬다.
    /// 얼지 않은 물은 몸을 받치지 않으므로 밑에 바닥이나 그물을 둔다.
    pub(crate) fn pool(&mut self, top: Vec3, wide: Vec2, deep: f32, group: Option<usize>) {
        let block = self.slab(top, wide, Look::Ice);
        self.blocks[block].center.y -= 1000.0;
        self.floor_mut().pools.push(Pool { block, top, wide, deep, group, level: if group.is_none() { 1.0 } else { 0.0 }, until: 0 });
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
        self.switches.push(Switch { kind, group, pos, solo_pos: pos, on_until: 0, hold: None, order: None, fill: 0 });
    }

    /// 윗면이 `from`과 `to`를 오가는 발판.
    pub(crate) fn mover(&mut self, from: Vec3, to: Vec3, wide: Vec2, seconds: f32, phase: f32) {
        let block = self.slab(from, wide, Look::Mover);
        let (from, to) = (from - Vec3::Y * 0.35, to - Vec3::Y * 0.35);
        self.floor_mut().movers.push(Mover { block, from, to, period: (seconds * 60.0) as u32, phase, group: None, arm: None, frost: Default::default() });
    }

    /// 맞히면 윗면이 `low`에서 `high`로 자라는 발판.
    pub(crate) fn sprout(&mut self, low: Vec3, high: f32, wide: Vec2) {
        let block = self.slab(low, wide, Look::Sprout);
        let low = low - Vec3::Y * 0.35;
        self.floor_mut().sprouts.push(Sprout { block, low, high: low.with_y(high - 0.35), until: 0 });
    }

    /// 겉면이 `x`에 있고 `out`(1이나 -1) 쪽을 보는 거친 판. 두께는 벽 속으로 묻는다.
    pub(crate) fn rough(&mut self, x: f32, out: f32, [low, high]: [f32; 2], [north, south]: [f32; 2]) {
        let back = x - out * 0.2;
        self.wall(Vec3::new(x.min(back), low, north), Vec3::new(x.max(back), high, south), Look::Rough);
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
        Place::Throne => throne::bot(w, i),
        Place::Rooms => rooms::bot(w, i),
        Place::Roof if garden::nest::here(w) => garden::nest::bot(w, i),
        Place::Roof => crate::roof::bot(w, i),
        Place::Well => crate::well::bot(w, i),
        Place::Belfry => crate::belfry::bot(w, i),
        Place::Glass => crate::glass::bot(w, i),
        Place::Keep => crate::keep::bot(w, i),
        Place::Steeple => crate::steeple::bot(w, i),
        Place::Summit => crate::summit::bot(w, i),
        Place::Shop => crate::shop::bot(w, i),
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
    Vec2::new(wish.dot(camera.right()), wish.dot(camera.heading))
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
            while w.finished.is_none() || w.place() != Place::Throne {
                w.step([w.bot(0), w.bot(1)]);
                if order.last() != Some(&w.place()) {
                    order.push(w.place());
                }
                let at: Vec<_> = w.players.iter().flatten().map(|p| p.pos).collect();
                assert!(w.time() < 60 * 900, "{players}인 {:?} {at:?}", w.place());
            }
            use Place::*;
            assert_eq!(order, [Garden, Rooms, Garden, Hub, Clock, Hub, Crystal, Hub, Heart, Throne]);
            assert_eq!(w.party.cleared, [Rooms, Garden, Clock, Crystal, Heart, Throne]);
            println!("{players}인 전체 {:.0}초, 레벨 {}, 기절 {}", w.tick as f32 / 60.0, w.party.level, w.faints);
        }
    }

    /// 새 게임에서 끝 층까지 간다. 혼자 1P, 혼자 2P, 둘이 같은 차례로 지나고 같은 것을 배운다.
    #[test]
    fn new_castle_can_be_finished_alone_and_together() {
        for players in [&[0][..], &[1], &[0, 1]] {
            let mut w = World::new(Level::of(Place::Roof));
            w.story = true;
            players.iter().for_each(|&i| w.join(i));
            let mut order = vec![Place::Roof];
            while w.finished.is_none() || w.place() != Place::Summit {
                w.step([w.bot(0), w.bot(1)]);
                if order.last() != Some(&w.place()) {
                    println!("{players:?} {:?} {}", w.place(), w.tick);
                    order.push(w.place());
                }
                let at: Vec<_> = w.players.iter().flatten().map(|p| p.pos).collect();
                assert!(w.time() < 60 * 1200, "{players:?} {:?} {at:?}", w.place());
            }
            use Place::*;
            assert_eq!(order, [Roof, Well, Belfry, Well, Glass, Well, Keep, Well, Steeple, Well, Summit]);
            assert_eq!(w.party.cleared, crate::well::LEAVES);
            println!("{players:?} 전체 {}틱, 레벨 {}, 기절 {}, 지갑 {}, {:?} {:?}", w.tick, w.party.level, w.faints, w.party.purse, w.party.skills, w.party.weapons);
        }
    }

    /// 방에 막 들어선 사람과 카메라 사이에 문이 서지 않는다.
    #[test]
    fn doors_never_hide_who_just_came_in() {
        let mut hidden = vec![];
        // 끝 층의 계단은 문 없이 떨어져 든다.
        for place in FLOORS.into_iter().filter(|p| *p != Place::Summit) {
            for n in 0..Level::of(place).floor_mut().passages.len() {
                // 나온 자리에서 등 뒤의 문까지. 시계판으로 나온 문만은 현관 밖의 탑에 있다.
                let back = if (place, n) == (Place::Belfry, 5) { 6.0 } else { 0.8 };
                // 새 층에서는 돌아가지 않으므로 나오는 쪽만 본다.
                for side in [1] {
                    let mut w = World::new(Level::of(place));
                    w.join(0);
                    w.step([Input::default(); 2]);
                    w.pass(n, side);
                    (0..30).for_each(|_| w.step([Input::default(); 2]));
                    let (at, way) = w.level.floor_mut().passages[n].ends[side];
                    let (door, p, eye) = (at - way * back + Vec3::Y * 1.95, w.players[0].as_ref().unwrap().pos, w.cameras[0].eye());
                    // 이 층들의 그림은 눈이 넘어가 있는 문을 거둔다. `doors`가 재는 거리 가운데 가장 짧은 것이다.
                    let folds = matches!(place, Place::Glass | Place::Keep | Place::Steeple) && eye.distance(at) < 16.0;
                    // 문의 면을 눈과 사람을 잇는 선이 지나는 자리
                    let t = (door - eye).dot(way) / (p - eye).dot(way);
                    if (0.0..1.0).contains(&t) && eye.lerp(p, t).distance(door) < 1.9 && !folds {
                        hidden.push((place, n, side, at));
                    }
                }
            }
        }
        assert!(hidden.is_empty(), "{hidden:#?}");
    }

    /// 새 층은 앞의 층을 모두 끝내야 열리고, 끝낼 때마다 정해진 능력이 는다.
    #[test]
    fn new_floors_open_and_teach_in_turn() {
        let mut party = World::new(Level::of(Place::Roof)).party;
        assert!(party.skills.is_empty());
        for (n, place) in crate::well::LEAVES.into_iter().enumerate() {
            for later in crate::well::LEAVES.into_iter().skip(n + 1).chain([Place::Summit]) {
                assert!(!later.open(&party), "{place:?} {later:?}");
            }
            assert!(place.open(&party) && !place.skills().iter().any(|&s| party.skills.contains(&s)), "{place:?}");
            party.clear(place);
            assert!(place.skills().iter().all(|&s| party.skills.contains(&s)), "{place:?}");
            assert_eq!(party.skills.len(), [4, 5, 7, 9, 9][n]);
        }
        assert!(Place::Summit.open(&party));
    }

    /// 새 게임은 능력 없이 시작하고, 층을 끝낼 때마다 정해진 능력이 는다. 탑과 온실은 어느 쪽부터 가도 된다.
    #[test]
    fn skills_come_one_floor_at_a_time_in_either_order() {
        use Place::*;
        assert!(World::new(Level::of(Garden)).party.skills.is_empty());
        for order in [[Clock, Crystal], [Crystal, Clock]] {
            for players in [1, 2] {
                let mut w = World::new(Level::of(Hub));
                w.party.clear(Garden);
                (0..players).for_each(|i| w.join(i));
                for place in order {
                    let before = w.party.skills.len();
                    w.enter(place);
                    while w.finished.is_none() {
                        w.step([w.bot(0), w.bot(1)]);
                        let at: Vec<_> = w.players.iter().flatten().map(|p| (p.pos, p.state)).collect();
                        assert!(w.time() < 60 * 900, "{players}인 {order:?} {place:?} {at:?}");
                    }
                    assert!(place.skills().iter().all(|&s| w.can(s)) && w.party.skills.len() > before, "{place:?} {:?}", w.party.skills);
                }
                assert_eq!(w.party.skills.len(), 10);
            }
        }
    }

    /// 능력을 배우지 않던 때의 기록도 깬 층의 능력을 갖고 이어 한다.
    #[test]
    fn old_saves_get_the_skills_of_cleared_floors() {
        let mut old = World::new(Level::of(Place::Well));
        old.party.skills.clear();
        old.party.cleared = vec![Place::Roof, Place::Glass];
        let mut w = World::new(Level::of(Place::Roof));
        assert!(w.restore(&old.save()));
        assert!([Place::Roof, Place::Glass].iter().flat_map(|p| p.skills()).all(|&s| w.can(s)) && !w.can(Skill::Pound));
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
            (0..crate::shop::GRAND.done).for_each(|_| w.step([Input::default(); 2]));
            assert_eq!(w.place() == Place::Heart, open);
        }
    }

    #[test]
    fn mover_carries_whoever_stands_on_it() {
        let mut l = Level::shell(Place::Roof, &[-6.0, 40.0], &[], 36.0);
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
        let mut l = Level::shell(Place::Roof, &[-6.0, 40.0], &[], 36.0);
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
                let mut l = Level::shell(Place::Roof, &[-6.0, 40.0], &[], 36.0);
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
            let mut w = World::new(Level::shell(Place::Roof, &[-6.0, 40.0], &[], 36.0));
            w.join(0);
            let floor = w.level.floor_mut();
            let mut arena = crate::boss::Arena { prey: vec![], hazards: &mut floor.hazards, props: &mut floor.props, solo: true, push: Vec3::ZERO, west: 0.0, east: 20.0, stage: &crate::arena::Stage::strip(0.0, 20.0) };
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

    /// 두 판에서 다를 수 있는 것 전부.
    fn edition(l: &Level) -> (Vec<bool>, Vec<Option<u32>>, Vec<Vec3>) {
        let f = l.floor.as_ref().unwrap();
        (f.winds.iter().map(|w| w.anyone).collect(), l.switches.iter().map(|s| s.hold).collect(), f.coins.clone())
    }

    /// 1인용과 2인용은 같은 지도다. 바람, 버티는 시간, 동전의 자리만 다르고 보스방에서는 그것도 같다.
    #[test]
    fn both_editions_are_one_map() {
        for place in FLOORS {
            let (duo, mut l) = (Level::of(place), Level::of(place));
            l.recrew(true);
            assert_eq!((l.stamp(), l.floor_mut().stamp), (duo.stamp(), duo.stamp()), "{place:?}");
            let (one, two) = (edition(&l), edition(&duo));
            assert_eq!((one.0.len(), one.1.len(), one.2.len()), (two.0.len(), two.1.len(), two.2.len()));
            let floor = l.floor.as_ref().unwrap();
            let arena = floor.boss.as_ref().map(|b| floor.room(b.home));
            // 지붕의 첫 돌판만은 혼자서 뛰어넘어 와도 다리 앞에서 걸린다.
            assert!(l.switches.iter().enumerate().all(|(n, s)| s.solo_pos == s.pos || place == Place::Roof && n == 0), "{place:?} 혼자만 쓰는 스위치 자리는 두지 않는다");
            let mut coins = two.2.clone();
            for swap in &floor.swaps {
                let at = match swap {
                    Swap::Wind(n, _) => floor.winds[*n].pos,
                    Swap::Hold(n, _) => l.switches[*n].pos,
                    Swap::Coin(at, from) => {
                        assert!(place != Place::Well, "마당의 동전은 자리로 기억한다");
                        assert!(two.2.contains(from) && floor.coins.contains(at), "{place:?} {from} {at}");
                        assert!(!l.blocks.iter().any(|b| b.solid() && b.overlap(*at, 0.01).is_some()), "{place:?} {at}이 돌 속에 있다");
                        coins.push(*at);
                        *at
                    }
                };
                assert!(Some(floor.room(at)) != arena, "{place:?} 보스방 {swap:?}");
            }
            let twice: Vec<_> = coins.iter().enumerate().filter(|(n, c)| coins[..*n].contains(c)).collect();
            assert!(twice.is_empty(), "{place:?} 겹친 동전 {twice:?}");
            l.recrew(false);
            assert_eq!(edition(&l), two, "{place:?}");
        }
    }

    /// 저장한 층이 이어지려면 이 값이 그대로여야 한다. 층의 내용을 일부러 바꾸었을 때만 함께 고친다.
    #[test]
    fn stamps_are_what_old_saves_carry() {
        let stamps = [
            (Place::Roof, 0xb37c_1f75_e289_073a),
            (Place::Well, 0xcea0_0afe_fb76_7f32),
            (Place::Belfry, 0x15b7_82a0_d5c6_c34f),
            (Place::Glass, 0xbd06_5846_a891_ff28),
            (Place::Keep, 0x2f2a_5883_6b8f_5199),
            (Place::Steeple, 0xf535_acb3_65ab_de72),
            (Place::Summit, 0x6072_380b_a282_af5d),
        ];
        for (place, stamp) in stamps {
            assert_eq!(Level::of(place).floor_mut().stamp, stamp, "{place:?}");
        }
    }

    /// 바람, 발판, 동전 둘이 다른 층. 시험할 때마다 층의 처음 것들에 적는다.
    fn swapped(place: Place) -> Level {
        let mut l = Level::of(place);
        let plate = l.switches.iter().position(|s| s.kind == SwitchKind::Plate).unwrap();
        let floor = l.floor_mut();
        floor.winds[0].anyone = false;
        let coins = [floor.coins[0], floor.coins[1]].map(|c| Swap::Coin(c, c + Vec3::Y * 40.0));
        floor.swaps = [Swap::Wind(0, true), Swap::Hold(plate, Some(77))].into_iter().chain(coins).collect();
        l
    }

    /// 두 번 바꾸면 처음과 같고, 주운 동전은 돌아오지 않으며, 저장하는 모습은 어느 판이든 같다.
    #[test]
    fn a_swap_comes_back_but_a_taken_coin_does_not() {
        let mut l = swapped(Place::Roof);
        let first = edition(&l);
        l.recrew(false);
        assert_eq!(edition(&l), first);
        l.recrew(true);
        let solo = edition(&l);
        assert!(solo.0 != first.0 && solo.1.contains(&Some(77)) && solo.2[1] == first.2[1] + Vec3::Y * 40.0);
        l.recrew(false);
        assert_eq!(edition(&l), first);
        l.recrew(true);
        l.floor_mut().coins.remove(0);
        let saved = crate::save::Floor::of(&l);
        l.recrew(false);
        assert_eq!(l.floor_mut().coins, first.2[1..]);
        assert!(crate::save::Floor::of(&l) == saved);
    }

    /// 한꺼번에 주워도 동전 하나와 열쇠마다 있던 자리가 하나씩 남는다.
    #[test]
    fn every_coin_and_key_tells_where_it_was() {
        let mut l = swapped(Place::Roof);
        let (floor, mut party, mut taken) = (l.floor_mut(), Party::default(), vec![]);
        let near = [Vec3::ZERO, Vec3::X * 0.3];
        floor.coins = vec![near[0], Vec3::X * 50.0, near[1]];
        floor.key = Some(Vec3::Y * 0.2);
        floor.finds.clear();
        floor.collect(Vec3::ZERO, &mut party, &mut taken);
        assert_eq!(taken, [(Event::Coin, near[0]), (Event::Coin, near[1]), (Event::Key, Vec3::Y * 0.2)]);
        assert!(party.purse == 2 && floor.coins == [Vec3::X * 50.0] && floor.key.is_none());
    }

    fn map(w: &World) -> (bool, (Vec<bool>, Vec<Option<u32>>, Vec<Vec3>)) {
        (w.main_level().floor.as_ref().unwrap().solo, edition(w.main_level()))
    }

    /// 들고 난다. 지도만 바뀌어야 한다.
    fn flip(w: &mut World, about: &str) {
        // 사람, 스위치, 문, 보스, 지갑
        let rest = |w: &World| {
            let l = w.main_level();
            let p = w.players[0].as_ref().unwrap();
            let gates: Vec<_> = l.gates.iter().map(|g| (g.t, l.blocks[g.block].center)).collect();
            let lit: Vec<_> = l.switches.iter().map(|s| s.on_until).collect();
            let boss = l.floor.as_ref().unwrap().boss.as_ref().map(|b| (b.hp, b.pos, b.awake, b.phase));
            format!("{:?}", (p.pos, p.vel, w.heroes[0].hp, w.tick, w.party.purse, lit, gates, boss))
        };
        let (alone, still) = (map(w), rest(w));
        assert!(alone.0, "{about}");
        w.join(1);
        assert!(rest(w) == still && !map(w).0 && map(w).1 != alone.1, "{about}");
        w.leave(1);
        assert!(rest(w) == still && map(w) == alone, "{about}");
    }

    /// 방 한가운데와 보스와 싸우는 중에 본다.
    #[test]
    fn coming_and_going_changes_only_the_map() {
        let mut w = World::new(swapped(Place::Roof));
        w.join(0);
        (0..60 * 40).for_each(|_| w.step([w.bot(0), Input::IDLE]));
        assert!(w.party.purse > 0 && w.level.switches.iter().any(|s| s.on_until == u32::MAX));
        flip(&mut w, "방");

        let mut w = World::new(swapped(Place::Roof));
        w.face_boss(1);
        w.join(0);
        while w.level.floor_mut().fighting().is_none_or(|b| b.hp > b.max * 0.6) {
            w.step([w.bot(0), Input::IDLE]);
            assert!(w.tick < 60 * 90);
        }
        flip(&mut w, "보스");
    }

    /// 상점 안에서도 같다. 상점과 함께 지운다.
    #[test]
    fn coming_and_going_in_a_shop_changes_only_the_map() {
        const IDLE: [Input; 2] = [Input::IDLE; 2];
        // 상점에서 들고 나면 멈춰 있는 바깥도 바뀌어, 나왔을 때 맞는 판이다.
        for stays in [false, true] {
            let mut w = World::new(swapped(Place::Crystal));
            w.join(0);
            w.level.enemies.clear();
            let door = w.level.floor_mut().doors.iter().find(|d| d.to == Place::Shop).unwrap().clone();
            door.hidden.into_iter().for_each(|b| w.level.blocks[b].reveal());
            w.players[0].as_mut().unwrap().seat(door.pos + Vec3::new(0.0, crate::RADIUS, 1.2), Vec3::NEG_Z);
            (0..5).for_each(|_| w.step(IDLE));
            w.step([Input { special: true, ..Input::IDLE }, Input::IDLE]);
            (0..600).for_each(|_| w.step(IDLE));
            assert_eq!(w.place(), Place::Shop);
            flip(&mut w, "상점");
            if stays {
                w.join(1);
            }
            let limit = w.tick + 60 * 30;
            while w.place() == Place::Shop {
                w.step([w.bot(0), w.bot(1)]);
                assert!(w.tick < limit);
            }
            assert!(w.outside.is_none() && map(&w).0 != stays && w.players[1].is_some() == stays);
        }
    }
}
