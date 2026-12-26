//! 코스 중심선, 상자, 협동 장치, 적으로 이루어진 레벨.

use glam::{Quat, Vec3};

use crate::RADIUS;
use crate::castle::{DOOR_REACH, Door, Floor};
use crate::rpg::{self, Element, Skill};

/// 갈라진 구간에서 중심선부터 각 길 가운데까지의 거리.
pub const LANE: f32 = 7.0;
const LANE_WIDTH: f32 = 8.0;
const RUN_UP: u32 = 12;
/// 점프로는 오를 수 없고 갈고리로만 오르는 탑의 높이.
const TOWER: f32 = 8.0;
const LONG_GAP: f32 = 52.0;
const SHARED_WIDTH: f32 = 22.0;
/// 가시 이랑의 그물 높이. 공 위의 발은 1.4m라 지나간다.
const NET: f32 = 1.2;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Look {
    Floor,
    Slope,
    Prop,
    Goal,
    /// 두 길 사이의 막. 플레이어는 막고 탄환은 통과시킨다.
    Barrier,
    /// 대시로 부딪히면 깨지는 벽.
    Crystal,
    /// 같은 번호의 스위치로 움직이는 문이나 다리.
    Gate(usize),
    /// 정원의 낮은 울타리.
    Hedge,
    /// 보이지 않는 벽.
    Unseen,
    /// 보스 무대의 땅과 벽. 층의 그림이 모습을 따로 그린다.
    Stage,
    /// 이 높이(층의 y)까지만 울타리로 보이고 그 위는 보이지 않는 벽.
    Low(f32),
    /// 숨은 문을 덮은 벽. 쏘면 사라지고 문이 드러난다.
    Secret,
    /// 쏘기 전에는 보이지도 닿지도 않는 발판.
    Ghost,
    /// 쏴서 드러난 발판.
    Found,
    /// 두 자리를 오가는 발판.
    Mover,
    /// 방울을 맞히면 한동안 자라는 발판.
    Sprout,
    /// 같은 원소의 방울로만 열린다. 씨앗은 그 전에는 닿지 않는다.
    Sealed(Element),
    /// 벽차기가 되는 거친 판. 얇은 쪽의 두 면만 거칠고 위와 옆은 매끈하다.
    Rough,
    /// 잠든 적이 든 방울 공. `true`면 위에서만 단단하다.
    Ball(bool),
    /// 갱의 입구를 막고 도는 수차. 같은 번호의 스위치가 켜지면 들려서 멈춘다.
    Wheel(usize),
    /// 폭발로만 무너지는 금 간 벽.
    Cracked,
    /// 스킬로 세운 돌기둥. `true`면 위에서만 단단하다.
    Pillar(bool),
    /// 스킬로 놓은 덩굴 다리. 위에서만 단단하다.
    Vine,
    /// 언 웅덩이. 위에서만 단단하다.
    Ice,
    /// 층이 직접 그리는, 위에서만 단단한 판.
    Tray,
}

impl Look {
    /// 곧 사라질 발판인지. 되돌아올 자리로 삼지 않는다.
    pub fn fleeting(self) -> bool {
        matches!(self, Look::Pillar(_) | Look::Vine | Look::Ice)
    }
}

#[derive(Clone, Debug)]
pub struct Block {
    pub center: Vec3,
    pub half: Vec3,
    pub rot: Quat,
    pub look: Look,
}

impl Block {
    /// 숨은 발판은 나타나고 숨은 문을 덮은 것은 사라진다.
    pub(crate) fn reveal(&mut self) {
        if !self.solid() {
            self.look = Look::Found;
        } else {
            self.remove();
        }
    }

    /// 구가 겹쳐 있으면 밀어낼 방향과 깊이를 돌려준다.
    pub fn push_out(&self, center: Vec3, radius: f32) -> Option<(Vec3, f32)> {
        if self.solid() && !self.passes(center, radius) { self.overlap(center, radius) } else { None }
    }

    /// 위에서만 단단한 것을 옆이나 밑에서 만났는지. 이 규칙이 없으면 머리에 떨어진 공이 사람을 바닥 속으로 민다.
    fn passes(&self, center: Vec3, radius: f32) -> bool {
        let thin = matches!(self.look, Look::Ball(true) | Look::Pillar(true) | Look::Vine | Look::Ice | Look::Tray);
        thin && (self.rot.inverse() * (center - self.center)).y - radius < self.half.y - 0.3
    }

    /// 몸의 가운데가 `p`인 사람이 윗면에 서 있는지.
    pub(crate) fn holds(&self, p: Vec3) -> bool {
        self.ray_down(p).is_some_and(|(dist, _)| dist < RADIUS + 0.15)
    }

    /// 아직 드러나지 않은 발판은 없는 것과 같다.
    pub(crate) fn solid(&self) -> bool {
        !matches!(self.look, Look::Ghost | Look::Sealed(Element::Water))
    }

    /// 이 속성의 방울로 드러나거나 무너지는지.
    pub(crate) fn opens(&self, element: Option<Element>) -> bool {
        match self.look {
            Look::Ghost | Look::Secret => true,
            Look::Sealed(needs) => element == Some(needs),
            _ => false,
        }
    }

    pub(crate) fn overlap(&self, center: Vec3, radius: f32) -> Option<(Vec3, f32)> {
        let local = self.rot.inverse() * (center - self.center);
        let delta = local - local.clamp(-self.half, self.half);
        let dist = delta.length();
        if dist >= radius {
            return None;
        }
        if dist > 1e-5 {
            return Some((self.rot * (delta / dist), radius - dist));
        }
        // 중심이 상자 안에 있으면 가장 가까운 면으로 내보낸다.
        let gap = self.half - local.abs();
        let axis = if gap.x <= gap.y && gap.x <= gap.z {
            Vec3::X
        } else if gap.y <= gap.z {
            Vec3::Y
        } else {
            Vec3::Z
        };
        Some((self.rot * (axis * local.signum()), gap.dot(axis) + radius))
    }

    /// 문이 상자 번호를 기억하므로 지우지 않고 닿지 않는 곳으로 치운다.
    pub(crate) fn remove(&mut self) {
        self.half = Vec3::ZERO;
        self.center.y -= 1000.0;
    }

    /// 법선이 `n`인 면을 찰 수 있는지. 모서리에 비스듬히 닿은 것은 치지 않는다.
    fn grips(&self, n: Vec3) -> bool {
        let thin = if self.half.x < self.half.z { Vec3::X } else { Vec3::Z };
        self.look == Look::Rough && (self.rot * thin).dot(n).abs() > 0.99
    }

    /// 바로 아래로 쏜 광선이 닿는 거리와 면의 법선.
    pub(crate) fn ray_down(&self, origin: Vec3) -> Option<(f32, Vec3)> {
        self.ray(origin, Vec3::NEG_Y)
    }

    /// `dir`로 쏜 광선이 닿는 곳(`dir`의 몇 배인지)과 면의 법선.
    pub(crate) fn ray(&self, origin: Vec3, dir: Vec3) -> Option<(f32, Vec3)> {
        let inv = self.rot.inverse();
        let o = inv * (origin - self.center);
        let d = inv * dir;
        let (mut near, mut far, mut normal) = (f32::NEG_INFINITY, f32::INFINITY, Vec3::ZERO);
        for axis in 0..3 {
            if d[axis].abs() < 1e-6 {
                if o[axis].abs() > self.half[axis] {
                    return None;
                }
                continue;
            }
            let a = (-self.half[axis] - o[axis]) / d[axis];
            let b = (self.half[axis] - o[axis]) / d[axis];
            if a.min(b) > near {
                near = a.min(b);
                normal = Vec3::ZERO;
                normal[axis] = -d[axis].signum();
            }
            far = far.min(a.max(b));
        }
        (near >= 0.0 && near <= far).then(|| (near, self.rot * normal))
    }
}

pub struct Ground {
    pub dist: f32,
    pub normal: Vec3,
    pub look: Look,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SwitchKind {
    /// 쏘면 계속 켜져 있다.
    Target,
    /// 밟는 동안 켜진다.
    Plate,
    /// 다가가면 켜져서 꺼지지 않는다.
    Touch,
    /// 능력이 든 유리구슬. 닿으면 터지고 둘이 함께 배운다.
    Orb(Skill),
    /// 공을 끼우면 영영 멈추는 바퀴의 밑.
    Wedge,
    /// 돌풍에 도는 바람개비.
    Vane,
    /// 물줄기로 채우는 물받이.
    Basin,
    /// 불씨로 켜는 화로.
    Brazier,
    /// 바람길의 끝. 실려 온 사람만 켠다.
    Landing,
}

impl SwitchKind {
    /// 맞히면 켜지는 것인지. `hold`가 지나면 꺼지고, 묶음을 다 켜면 꺼지지 않는다.
    pub(crate) fn struck(self) -> bool {
        matches!(self, SwitchKind::Target | SwitchKind::Vane | SwitchKind::Basin | SwitchKind::Brazier)
    }
}

#[derive(Clone, Debug)]
pub struct Switch {
    pub kind: SwitchKind,
    pub group: usize,
    pub pos: Vec3,
    /// 혼자일 때 추가로 쓰는 자리. 보통 반대쪽 길의 같은 곳이다.
    pub solo_pos: Vec3,
    pub on_until: u32,
    /// 켜져 있는 틱. 없으면 발판은 사람 수에 따라 정해지고 표적은 꺼지지 않는다.
    pub hold: Option<u32>,
    /// 순서 퍼즐이면 몇 번째로 쏴야 하는지.
    pub order: Option<usize>,
    /// 물받이에 찬 물. `spell::BASIN`이면 다 찼다.
    pub fill: u32,
}

/// 순서 퍼즐의 답을 보여 주는 판.
#[derive(Clone, Debug)]
pub struct Board {
    pub group: usize,
    pub pos: Vec3,
    pub across: Vec3,
}

/// 그 자리에서 처음 필요한 동작.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lesson {
    DoubleJump,
    Dash,
    Hook,
    /// 갈고리로 날아가는 중의 점프.
    Launch,
    Throw,
    Glide,
    /// 숨은 것을 쏴서 찾는다.
    Shoot,
    /// 적을 방울로 재운다.
    Wrap,
    /// 공 위에 올라선다.
    Stand,
    KickBall,
    Ride,
    WallKick,
    /// 그 원소로 쓰는 스킬.
    Cast(Element),
    /// 제 태엽을 조인다. 1P는 감고 2P는 푼다.
    Wind,
    /// 혼자일 때 짝의 태엽을 걸어 둔다.
    Latch,
    /// 둘을 함께 조였다 놓아 망치를 친다.
    Strike,
    /// 제 태엽으로 계단이나 톱니를 움직인다.
    Turn,
    /// 태엽을 쥐고 움직인 대로 되풀이할 놋쇠 분신을 남긴다.
    Echo,
    /// 태엽을 쥔 채 달리다 놓아, 그 길을 오가는 분신을 남긴다.
    Trace,
    /// 혼자일 때 짝의 분신을 남긴다.
    Mate,
    /// 거울의 손잡이를 잡고 돌린다.
    Grip,
    /// 빛을 얼린다. 2P의 스킬이라, 혼자인 1P는 짝의 스킬 버튼으로 쓴다.
    Freeze,
}

impl Lesson {
    /// 배워야 할 수 있는 동작이면 그 능력.
    pub fn skill(self) -> Option<Skill> {
        match self {
            Lesson::DoubleJump => Some(Skill::DoubleJump),
            Lesson::Dash => Some(Skill::Dash),
            Lesson::Hook | Lesson::Launch => Some(Skill::Hook),
            Lesson::Glide => Some(Skill::Beast),
            Lesson::Cast(element) => Some(element.skill()),
            _ => None,
        }
    }
}

/// 새 동작이 처음 필요한 자리. 화면에는 그리지 않는다.
#[derive(Clone, Debug)]
pub struct Sign {
    pub lesson: Lesson,
    pub player: usize,
    pub pos: Vec3,
    pub across: Vec3,
}

/// 갈고리가 걸리는 고리. 번호가 있으면 그 스위치가 켜진 동안만 걸 수 있다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Hook {
    pub pos: Vec3,
    pub group: Option<usize>,
}

/// 1P가 들어 던지는 상자. 발판에 올려 두면 계속 눌린다.
#[derive(Clone, Debug)]
pub struct Crate {
    /// 같은 색 발판의 번호.
    pub group: usize,
    pub home: Vec3,
    pub pos: Vec3,
    pub prev_pos: Vec3,
    pub vel: Vec3,
    pub held: bool,
    /// 발판이 아닌 곳에 놓여 있던 시간.
    pub idle: u32,
    /// `Player::borne`과 같다.
    pub(crate) borne: Vec3,
}

/// 묶음의 스위치가 모두 켜지면 `closed`에서 `open`으로 움직이는 상자.
#[derive(Clone, Debug)]
pub struct Gate {
    pub group: usize,
    pub block: usize,
    pub closed: Vec3,
    pub open: Vec3,
    /// 0은 닫힘, 1은 열림.
    pub t: f32,
    /// 한 번 열리면 닫히지 않는다.
    pub latch: bool,
    /// 막는 구간의 진행 거리와 길. 길이 0이면 양쪽 모두 막는다.
    pub from: f32,
    pub to: f32,
    pub lane: f32,
}

impl Gate {
    /// 여닫는 것이 보이는 자리. 벽 뒤에서 나오는 것은 나온 자리다.
    pub fn spot(&self) -> Vec3 {
        if self.open.z.abs() < self.closed.z.abs() { self.open } else { self.closed }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum EnemyKind {
    /// 가까운 플레이어를 쫓는다. 밟을 수 있다.
    Chaser,
    /// 좌우로 순찰한다. 가시가 있어 밟을 수 없다.
    Spiky,
}

#[derive(Clone, Debug)]
pub struct Enemy {
    pub kind: EnemyKind,
    pub home: Vec3,
    /// 순찰 방향.
    pub across: Vec3,
    pub pos: Vec3,
    pub prev_pos: Vec3,
    pub alive: bool,
    pub hp: f32,
    /// 잠들었으면 몸을 감싼 공. 자리는 `pos`다.
    pub ball: Option<Ball>,
    /// 경험치와 동전을 이미 주었다.
    pub paid: bool,
    /// 바구니에서 다시 나오는 적.
    pub nest: bool,
    /// 공까지 없어진 뒤 흐른 틱.
    pub gone: u32,
    /// 얼어 있는 틱의 끝.
    pub frozen: u32,
    /// `Player::borne`과 같다.
    pub(crate) borne: Vec3,
}

/// 밀고 차고 타는 공. 몸은 구처럼 움직이고, 사람은 윗면이 납작한 상자에 닿는다.
#[derive(Clone, Debug)]
pub struct Ball {
    pub(crate) block: usize,
    pub(crate) vel: Vec3,
    /// 구르는 방향. 없으면 쉬고 있다.
    pub roll: Option<Vec3>,
    /// 밀리고 구른 만큼 돌아간 자세.
    pub turn: Quat,
    /// 지난 틱의 `turn`.
    pub prev_turn: Quat,
    pub(crate) bounces: u32,
    /// 터지기까지 남은 틱.
    pub left: u32,
    pub(crate) grounded: bool,
    /// 태어난 방. 벗어나면 터진다.
    pub(crate) room: usize,
}

/// 가시 이랑. 단단한 바닥 위에 그물이 깔려 있어 공 위에 선 사람만 지난다.
#[derive(Clone, Copy, Debug)]
pub struct Bramble {
    /// 바닥의 북서쪽 귀퉁이와 그물의 남동쪽 귀퉁이.
    pub low: Vec3,
    pub high: Vec3,
}

impl Bramble {
    /// 발이 그물에 걸리는 자리인지. `margin`만큼 넓혀서 본다.
    fn snags(&self, feet: Vec3, margin: f32) -> bool {
        let wide = Vec3::new(margin, 0.5, margin);
        feet.cmpgt(self.low - wide).all() && feet.cmplt(self.high + wide.with_y(0.0)).all()
    }
}

/// 먹으면 체력을 회복하고, 시간이 지나면 다시 열린다.
#[derive(Clone, Debug)]
pub struct Fruit {
    pub pos: Vec3,
    pub big: bool,
    /// 다시 열리는 틱.
    pub ripe_at: u32,
}

pub struct Level {
    pub blocks: Vec<Block>,
    pub switches: Vec<Switch>,
    pub gates: Vec<Gate>,
    pub enemies: Vec<Enemy>,
    pub crates: Vec<Crate>,
    pub boards: Vec<Board>,
    pub hooks: Vec<Hook>,
    /// 덩굴이 붙는 말뚝. 자리는 다리가 닿을 바닥이다.
    pub anchors: Vec<Hook>,
    pub signs: Vec<Sign>,
    pub fruits: Vec<Fruit>,
    pub brambles: Vec<Bramble>,
    /// 성의 층이면 방과 숨은 것과 보스가 있다.
    pub floor: Option<Floor>,
    /// 점프 속도에 곱하는 값. 장화를 사면 커진다.
    pub spring: f32,
    path: Vec<Vec3>,
    /// `path`의 각 점까지 누적 거리.
    distance: Vec<f32>,
    /// 각 구간이 두 길로 갈라져 있는지.
    split: Vec<bool>,
}

impl Level {
    pub fn length(&self) -> f32 {
        self.distance[self.distance.len() - 1]
    }

    /// 코스 중심선에서 가장 가까운 지점의 진행 거리.
    // shortcut: 코스 전체에서 찾으므로 코스가 위아래로 겹치면 잘못된 층을 고른다, 겹치는 코스를 만들 때 이전 위치 주변만 찾도록 바꾼다
    pub fn progress(&self, p: Vec3) -> f32 {
        let mut best = (f32::INFINITY, 0.0);
        for (i, seg) in self.path.windows(2).enumerate() {
            let line = seg[1] - seg[0];
            let t = ((p - seg[0]).dot(line) / line.length_squared()).clamp(0.0, 1.0);
            let gap = p.distance_squared(seg[0] + line * t);
            if gap < best.0 {
                best = (gap, self.distance[i] + line.length() * t);
            }
        }
        best.1
    }

    fn segment(&self, s: f32) -> usize {
        self.distance.partition_point(|&d| d < s).clamp(1, self.path.len() - 1) - 1
    }

    /// 진행 거리에 해당하는 중심선 위의 점.
    pub fn at(&self, s: f32) -> Vec3 {
        let s = s.clamp(0.0, self.length());
        let i = self.segment(s);
        let (from, to) = (self.distance[i], self.distance[i + 1]);
        self.path[i].lerp(self.path[i + 1], (s - from) / (to - from))
    }

    /// 앞뒤를 고르게 본 진행 방향.
    pub fn dir(&self, s: f32) -> Vec3 {
        (self.at(s + 6.0) - self.at(s - 8.0)).with_y(0.0).normalize()
    }

    /// 드러난 숨은 자리의 번호.
    pub(crate) fn opened(&self) -> Vec<usize> {
        let open = |b: &Block| b.look == Look::Found || b.half.y <= 0.0 && matches!(b.look, Look::Secret | Look::Sealed(_) | Look::Cracked);
        self.blocks.iter().enumerate().filter(|(_, b)| open(b)).map(|(i, _)| i).collect()
    }

    /// 손이 닿는 문. 아직 숨은 문은 없는 것과 같다.
    pub fn door(&self, p: Vec3) -> Option<&Door> {
        self.floor.as_ref()?.doors.iter().find(|d| d.pos.distance(p) < DOOR_REACH && self.shown(d))
    }

    /// 드러난 문인지.
    pub fn shown(&self, door: &Door) -> bool {
        door.hidden.is_none_or(|b| self.blocks[b].half.y <= 0.0)
    }

    /// 여러 단으로 쌓인 층인지. 예전 층은 바닥이 한 높이에 있다.
    pub(crate) fn tall(&self) -> bool {
        self.floor.as_ref().is_some_and(|f| f.tall)
    }

    /// `from`에서 벽이나 바닥으로 나뉘지 않은 자리인지. 시험 코스에는 방이 없다.
    pub(crate) fn same_room(&self, at: Vec3, from: Vec3) -> bool {
        self.floor.as_ref().is_none_or(|f| f.room(at) == f.room(from)) && (!self.tall() || self.clear(from, at))
    }

    /// 방울이 `from`에서 `to`까지 막히지 않는지. 벽에 붙은 표적도 맞힐 수 있게 끝의 0.8m는 보지 않는다.
    fn clear(&self, from: Vec3, to: Vec3) -> bool {
        let way = to - from;
        let near = 1.0 - 0.8 / way.length().max(0.8);
        !self.blocks.iter().filter(|b| b.solid() && !matches!(b.look, Look::Barrier | Look::Ball(_))).any(|b| b.ray(from, way).is_some_and(|(t, _)| t < near))
    }

    /// 몸이 닿은 옆면의 법선과 거친지. 거친 면이 먼저다.
    pub(crate) fn wall_beside(&self, p: Vec3) -> Option<(Vec3, bool)> {
        let mut walls = self.blocks.iter().filter(|b| !matches!(b.look, Look::Unseen | Look::Ball(_))).filter_map(|b| {
            let (n, _) = b.push_out(p, RADIUS + 0.1)?;
            (n.y.abs() < 0.2).then(|| (n, b.grips(n)))
        });
        let first = walls.next()?;
        Some(if first.1 { first } else { walls.find(|w| w.1).unwrap_or(first) })
    }

    /// 카메라가 보는 방향. 성에서는 방의 안쪽을 본다.
    pub fn view(&self, s: f32) -> Vec3 {
        if self.floor.is_some() { Vec3::NEG_Z } else { self.dir(s) }
    }

    fn right(&self, s: f32) -> Vec3 {
        let i = self.segment(s);
        (self.path[i + 1] - self.path[i]).with_y(0.0).normalize().cross(Vec3::Y)
    }

    /// 왼쪽 길이면 -1, 오른쪽 길이면 1.
    pub fn lane_of(&self, p: Vec3) -> f32 {
        let s = self.progress(p);
        if (p - self.at(s)).dot(self.right(s)) < 0.0 { -1.0 } else { 1.0 }
    }

    /// 두 길이 합쳐진 구간인지.
    pub fn shared(&self, s: f32) -> bool {
        !self.split[self.segment(s)]
    }

    /// 해당 길의 가운데. 합쳐진 구간에서는 중심선 옆이다.
    pub fn lane_at(&self, s: f32, lane: f32) -> Vec3 {
        let offset = if self.split[self.segment(s)] { LANE } else { 1.5 };
        self.at(s) + self.right(s) * offset * lane
    }

    /// 아래쪽에서 가장 가까운 바닥.
    pub fn ground_below(&self, p: Vec3) -> Option<Ground> {
        self.blocks
            .iter()
            .filter(|b| b.solid() && !b.passes(p, RADIUS))
            .filter_map(|b| b.ray_down(p).map(|(dist, normal)| Ground { dist, normal, look: b.look }))
            .min_by(|a, b| a.dist.total_cmp(&b.dist))
    }

    /// 주변까지 움직이지 않는 바닥이라 되돌려 놓아도 안전한 자리.
    pub fn firm(&self, p: Vec3) -> bool {
        !self.snagged(p, 1.0) && !self.afloat(p + Vec3::Y * RADIUS) && [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z].iter().all(|&side| {
            let from = p + side * 0.8 + Vec3::Y * 0.5;
            // 공의 모서리에 걸친 발은 그물보다 높아도 그 밑은 그물일 수 있다.
            self.ground_below(from)
                .is_some_and(|g| g.dist < 2.0 && !self.snagged(from - Vec3::Y * g.dist, 0.0) && (matches!(g.look, Look::Floor | Look::Slope) || self.tall() && matches!(g.look, Look::Prop | Look::Stage)))
        })
    }

    /// 발이 가시 이랑의 그물에 걸리는 자리인지.
    pub(crate) fn snagged(&self, feet: Vec3, margin: f32) -> bool {
        self.brambles.iter().any(|b| b.snags(feet, margin))
    }

    /// 벽에 묻히는 자리인지. 벽 안에서도 그 아래 바닥은 보이므로 따로 본다.
    fn buried(&self, p: Vec3) -> bool {
        self.blocks.iter().any(|b| b.push_out(p + Vec3::Y * 0.5, 0.4).is_some())
    }

    /// `at`에 선 사람 곁의 같은 높이. 곁이 좁으면 같은 자리다.
    pub(crate) fn beside(&self, at: Vec3) -> Vec3 {
        let up = Vec3::Y * 0.5;
        let level = |p: Vec3| self.ground_below(p + up).is_some_and(|g| (g.dist - 0.5).abs() < 0.1);
        let sides = [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z].map(|side| at + side * 1.4);
        sides.into_iter().find(|&p| self.firm(p) && level(p) && !self.buried(p) && self.clear(at + up, p + up)).unwrap_or(at)
    }

    /// 진행 거리 `s`나 그 뒤쪽에서 가장 가까운 안전한 자리.
    pub fn firm_spot(&self, s: f32, lane: f32) -> Vec3 {
        let mut s = s;
        while s > 3.0 {
            let p = self.lane_at(s, lane);
            if self.firm(p) && !self.buried(p) {
                return p;
            }
            s -= 1.0;
        }
        self.lane_at(3.0, lane)
    }

    /// 이어진 바닥을 따라 뒤로 물러난 자리. 틈 앞에서 복귀해도 도움닫기를 할 수 있다.
    pub fn run_up(&self, from: Vec3) -> Vec3 {
        // 높은 단에서 물러나면 중심선이 있는 맨 아래 바닥으로 내려가 버린다.
        if self.tall() {
            return from;
        }
        let s = self.progress(from);
        let lane = self.lane_of(from);
        (1..=RUN_UP)
            .map(|back| self.lane_at(s - back as f32, lane))
            .take_while(|&p| {
                let gate = |b: &Block| {
                    matches!(b.look, Look::Gate(_)) && b.push_out(p + Vec3::Y * 0.6, 0.5).is_some()
                };
                self.firm(p) && !self.blocks.iter().any(gate)
            })
            .last()
            .unwrap_or(from)
    }

    pub(crate) fn add_enemy(&mut self, kind: EnemyKind, home: Vec3, across: Vec3) {
        let hp = rpg::enemy(kind).0;
        self.enemies.push(Enemy { kind, home, across, pos: home, prev_pos: home, alive: true, hp, ball: None, paid: false, nest: false, gone: 0, frozen: 0, borne: Vec3::ZERO });
    }

    /// 없어져도 다시 나오는 적. 공이 꼭 필요한 곳에 둔다.
    pub(crate) fn add_nest(&mut self, kind: EnemyKind, home: Vec3, across: Vec3) {
        self.add_enemy(kind, home, across);
        self.enemies.last_mut().expect("방금 넣었다").nest = true;
    }

    /// 윗면이 `y`인 바닥에 가시 이랑을 깐다.
    pub(crate) fn bramble(&mut self, [west, east]: [f32; 2], [north, south]: [f32; 2], y: f32) {
        self.brambles.push(Bramble { low: Vec3::new(west, y, north), high: Vec3::new(east, y + NET, south) });
    }

    pub(crate) fn add_fruit(&mut self, pos: Vec3, big: bool) {
        self.fruits.push(Fruit { pos, big, ripe_at: 0 });
    }

    pub(crate) fn add_crate(&mut self, group: usize, home: Vec3) {
        let (pos, prev_pos) = (home, home);
        self.crates.push(Crate { group, home, pos, prev_pos, vel: Vec3::ZERO, held: false, idle: 0, borne: Vec3::ZERO });
    }

    pub fn group_on(&self, group: usize, tick: u32) -> bool {
        self.switches.iter().filter(|s| s.group == group).all(|s| s.on_until >= tick)
    }

    /// 갈라진 길, 협동 장치, 적을 검증하는 코스.
    // shortcut: 코스를 코드로 만든다, 스테이지를 병렬로 만들기 전에 RON 파일로 옮긴다
    pub fn greybox() -> Self {
        use EnemyKind::*;
        use SwitchKind::*;
        let (left, right) = (-1.0, 1.0);
        let mut c = Course::new();
        // 소개: 넓은 길에서 적을 만난다
        c.run(35.0, 0.0);
        c.enemy(Chaser, 12.0, -4.0);
        c.enemy(Spiky, 8.0, 5.0);

        // 한 번 점프로는 못 건너고 2단 점프로 닿는 거리
        c.gap(13.5, 0.0);
        c.run(20.0, 0.0);
        for lane in [left, right] {
            c.sign(Lesson::DoubleJump, 26.0, lane);
        }

        // 응용: 표적을 쏴서 상대의 문을 연다
        c.split = true;
        c.run(60.0, 0.0);
        for lane in [left, right] {
            c.sign(Lesson::Dash, 50.0, lane);
            c.block(54.0, lane * LANE, 0.0, Vec3::new(LANE_WIDTH / 2.0, 4.5, 0.4), Look::Crystal);
        }
        c.enemy(Chaser, 45.0, -LANE);
        c.enemy(Spiky, 45.0, LANE);
        c.switch(Target, 0, 36.0, left);
        c.door(0, 28.0, right, true);
        c.switch(Target, 1, 16.0, right);
        c.door(1, 8.0, left, true);
        c.run(60.0, -16.0);
        c.run(25.0, 0.0);
        c.enemy(Spiky, 6.0, -LANE);
        c.enemy(Chaser, 6.0, LANE);
        c.split = false;
        c.run(18.0, 0.0);
        c.turn(-40.0);
        c.run(18.0, 0.0);
        c.enemy(Chaser, 6.0, 0.0);

        // 결합: 발판을 밟아 주면 상대의 다리가 올라온다
        c.split = true;
        c.run(25.0, 0.0);
        c.switch(Plate, 2, 4.0, left);
        // 2P가 2단 점프, 활공, 대시를 모두 써도 건널 수 없는 거리.
        c.gap(LONG_GAP, 0.0);
        c.bridge(2, right, false);
        c.bridge(3, left, false);
        c.run(35.0, 0.0);
        c.switch(Plate, 3, 30.0, right);
        // 혼자면 건너편 발판에 닿을 수 없으므로 다리 앞의 발판이 이 다리도 올린다.
        let [.., near, far] = &mut c.level.switches[..] else { unreachable!() };
        far.solo_pos = near.pos;
        c.enemy(Chaser, 12.0, -LANE);
        c.enemy(Spiky, 12.0, LANE);
        for rise in [1.0, -1.0] {
            c.gap(6.0, rise);
            c.run(10.0, 0.0);
        }
        c.run(40.0, 8.0);
        c.run(15.0, 0.0);

        c.split = false;
        c.run(18.0, 0.0);
        c.turn(45.0);
        c.run(18.0, 0.0);
        c.enemy(Spiky, 6.0, -4.0);
        c.enemy(Chaser, 6.0, 4.0);

        // 퍼즐 1 무게: 2P가 발판을 떠나면 문이 닫힌다. 1P가 막 너머로 상자를 던져 준다
        c.split = true;
        c.run(60.0, 0.0);
        c.crate_at(5, 52.0, -LANE);
        c.sign(Lesson::Throw, 44.0, left);
        c.switch(Plate, 5, 42.0, right);
        c.door(5, 30.0, left, false);
        c.door(5, 16.0, right, false);
        // 퍼즐 2 릴레이: 먼저 건넌 쪽이 표적을 쏴서 상대의 고리를 켠다
        c.run(10.0, 0.0);
        c.gap(LONG_GAP, 0.0);
        for back in [39.0, 25.0, 11.0] {
            c.hook(None, back, LANE, 6.0);
            c.hook(Some(6), back, -LANE, 6.0);
        }
        c.run(25.0, 0.0);
        for lane in [left, right] {
            c.sign(Lesson::Hook, 25.0 + LONG_GAP, lane);
            c.sign(Lesson::Launch, 57.0, lane);
        }
        c.switch(Target, 6, 14.0, right);
        c.solo_spot(31.0 + LONG_GAP);
        c.switch(Target, 8, 10.0, left);
        c.gap(LONG_GAP, 0.0);
        for back in [39.0, 25.0, 11.0] {
            c.hook(Some(8), back, LANE, 6.0);
            c.hook(Some(9), back, -LANE, 6.0);
        }
        c.run(30.0, 0.0);
        c.sign(Lesson::Glide, 34.0, right);
        c.switch(Target, 9, 16.0, right);
        c.solo_spot(36.0 + LONG_GAP);
        // 퍼즐 3 순서: 1P 쪽 판에 적힌 순서대로 2P가 쏜다
        c.run(45.0, 0.0);
        c.sequence(7, 22.0, [1, 2, 0]);
        c.door(7, 8.0, left, true);
        c.door(7, 8.0, right, true);
        // 퍼즐 4 두 탑: 상자가 고리를 켜 두면 둘이 각자 탑으로 날아올라 함께 밟는다
        c.split = false;
        c.run(62.0, 0.0);
        c.crate_at(10, 56.0, -4.0);
        c.switch(Plate, 10, 44.0, 0.0);
        for side in [left, right] {
            c.block(10.0, side * LANE, 0.0, Vec3::new(3.0, TOWER / 2.0, 6.0), Look::Floor);
            c.hook(Some(10), 17.5, side * LANE, TOWER + 2.0);
            c.switch(Plate, 4, 9.0, side);
            let plate = c.level.switches.last_mut().unwrap();
            plate.pos.y += TOWER;
            plate.solo_pos = plate.pos;
        }
        // 혼자면 왼쪽 탑의 발판 하나가 둘을 대신한다.
        let [.., one, other] = &mut c.level.switches[..] else { unreachable!() };
        other.solo_pos = one.pos;
        c.door(4, 1.0, 0.0, true);
        c.run(18.0, 0.0);
        c.turn(-30.0);
        c.run(18.0, 0.0);

        // 절정: 긴 내리막의 속도 그대로 고리 넷을 타고 나란히 난다
        c.split = true;
        c.run(90.0, -24.0);
        c.run(20.0, 0.0);
        c.gap(70.0, -4.0);
        for back in [57.0, 42.0, 27.0, 12.0] {
            c.hook(None, back, -LANE, 8.0);
            c.hook(None, back, LANE, 8.0);
        }
        c.run(45.0, 0.0);
        c.enemy(Chaser, 15.0, -LANE);
        c.enemy(Chaser, 15.0, LANE);
        c.split = false;
        c.run(25.0, 0.0);
        c.block(2.0, 0.0, 5.0, Vec3::new(11.0, 0.5, 0.5), Look::Goal);
        // 동료를 기다리다 떨어지지 않게 막는다.
        c.block(-0.5, 0.0, 0.0, Vec3::new(11.0, 5.0, 0.5), Look::Prop);
        // 체력이 다 닳기 전에 하나는 만나게 두 길에 고르게 둔다.
        for i in 1..(c.level.length() / 90.0) as u32 {
            for lane in [left, right] {
                let at = c.level.firm_spot(i as f32 * 90.0, lane);
                c.level.add_fruit(at + Vec3::Y * 0.8, i % 3 == 0);
            }
        }
        c.level
    }
}

/// 펜을 앞으로 움직이며 코스를 그린다.
pub(crate) struct Course {
    pub level: Level,
    pos: Vec3,
    pub yaw: f32,
    split: bool,
}

impl Course {
    pub fn new() -> Self {
        Self {
            level: Level {
                blocks: vec![],
                switches: vec![],
                gates: vec![],
                enemies: vec![],
                crates: vec![],
                boards: vec![],
                hooks: vec![],
            anchors: vec![],
                signs: vec![],
                fruits: vec![],
                brambles: vec![],
                floor: None,
                spring: 1.0,
                path: vec![Vec3::ZERO],
                distance: vec![0.0],
                split: vec![],
            },
            pos: Vec3::ZERO,
            yaw: 0.0,
            split: false,
        }
    }

    fn heading(&self) -> Quat {
        Quat::from_rotation_y(self.yaw)
    }

    /// 현재 위치에서 `back`만큼 뒤, `side`만큼 오른쪽, `lift`만큼 위.
    fn spot(&self, back: f32, side: f32, lift: f32) -> Vec3 {
        self.pos + self.heading() * Vec3::new(side, lift, back)
    }

    /// 바닥 없이 전진한다.
    pub fn gap(&mut self, length: f32, rise: f32) {
        let start = self.pos;
        let next = self.spot(-length, 0.0, rise);
        self.level.distance.push(self.level.length() + start.distance(next));
        self.level.path.push(next);
        self.level.split.push(self.split);
        self.pos = next;
        if self.split {
            self.slab(start, 0.0, 0.3, 9.0, 7.0, Look::Barrier);
        }
    }

    /// `start`부터 현재 위치까지 이어지는 상자.
    fn slab(&mut self, start: Vec3, side: f32, width: f32, half_height: f32, lift: f32, look: Look) {
        let line = self.pos - start;
        let rot = self.heading() * Quat::from_rotation_x((line.y / line.with_y(0.0).length()).atan());
        self.level.blocks.push(Block {
            center: start.midpoint(self.pos) + rot * Vec3::new(side, lift, 0.0),
            half: Vec3::new(width / 2.0, half_height, line.length() / 2.0),
            rot,
            look,
        });
    }

    fn run(&mut self, length: f32, rise: f32) {
        let start = self.pos;
        self.gap(length, rise);
        let look = if rise == 0.0 { Look::Floor } else { Look::Slope };
        if self.split {
            self.slab(start, -LANE, LANE_WIDTH, 1.0, -1.0, look);
            self.slab(start, LANE, LANE_WIDTH, 1.0, -1.0, look);
        } else {
            self.slab(start, 0.0, SHARED_WIDTH, 1.0, -1.0, look);
        }
    }

    /// 왼쪽이 양수. 앞뒤가 합쳐진 평지인 곳에서만 쓴다.
    fn turn(&mut self, degrees: f32) {
        // 바깥쪽 모서리에 틈이 생기지 않게 정사각형 바닥을 덧댄다.
        let half = Vec3::new(SHARED_WIDTH / 2.0, 1.0, SHARED_WIDTH / 2.0);
        self.block(0.0, 0.0, -2.0, half, Look::Floor);
        self.yaw += degrees.to_radians();
    }

    fn block(&mut self, back: f32, side: f32, lift: f32, half: Vec3, look: Look) {
        self.level.blocks.push(Block {
            center: self.spot(back, side, lift + half.y),
            half,
            rot: self.heading(),
            look,
        });
    }

    fn enemy(&mut self, kind: EnemyKind, back: f32, side: f32) {
        let home = self.spot(back, side, 0.6);
        let across = self.heading() * Vec3::X;
        self.level.add_enemy(kind, home, across);
    }

    fn switch(&mut self, kind: SwitchKind, group: usize, back: f32, lane: f32) {
        // 표적은 달리는 길을 막지 않게 바깥쪽 위에 띄운다.
        let (side, lift) = match kind {
            SwitchKind::Target => (LANE + 3.0, 1.8),
            _ => (LANE, 0.0),
        };
        self.level.switches.push(Switch {
            kind,
            group,
            pos: self.spot(back, side * lane, lift),
            solo_pos: self.spot(back, -side * lane, lift),
            on_until: 0,
            hold: None,
            order: None, fill: 0,
        });
    }

    /// 왼쪽 길에는 1P, 오른쪽 길에는 2P의 버튼을 보여 준다.
    fn sign(&mut self, lesson: Lesson, back: f32, lane: f32) {
        // 카메라보다 높아 지나갈 때 플레이어를 가리지 않는다.
        let pos = self.spot(back, lane * LANE, 9.5);
        let across = self.heading() * Vec3::X;
        self.level.signs.push(Sign { lesson, player: usize::from(lane > 0.0), pos, across });
    }

    fn hook(&mut self, group: Option<usize>, back: f32, side: f32, lift: f32) {
        let pos = self.spot(back, side, lift);
        self.level.hooks.push(Hook { pos, group });
    }

    fn crate_at(&mut self, group: usize, back: f32, side: f32) {
        let home = self.spot(back, side, 0.6);
        self.level.add_crate(group, home);
    }

    /// 왼쪽 길의 바깥에 답을, 오른쪽에 표적 셋을 둔다. `orders`는 왼쪽 표적부터의 순서.
    fn sequence(&mut self, group: usize, back: f32, orders: [usize; 3]) {
        let across = self.heading() * Vec3::X;
        self.level.boards.push(Board { group, pos: self.spot(back, -LANE - 8.5, 3.0), across });
        for (order, offset) in orders.into_iter().zip([-3.0, 0.0, 3.0]) {
            self.level.switches.push(Switch {
                kind: SwitchKind::Target,
                group,
                pos: self.spot(back, LANE + offset, 2.2),
                solo_pos: self.spot(back, -LANE + offset, 2.2),
                on_until: 0,
                hold: None,
                order: Some(order), fill: 0,
            });
        }
    }

    /// 마지막 스위치를 혼자일 때는 왼쪽 길의 `back`만큼 뒤에서도 쏠 수 있게 한다.
    fn solo_spot(&mut self, back: f32) {
        let at = self.spot(back, -LANE - 3.0, 1.8);
        self.level.switches.last_mut().expect("스위치를 먼저 놓는다").solo_pos = at;
    }

    /// `travel`이 음수면 내려가며, 양수면 올라오며 열린다.
    fn gate(&mut self, group: usize, travel: f32, latch: bool, from: f32, to: f32, lane: f32) {
        let block = self.level.blocks.len() - 1;
        let start = self.level.blocks[block].center;
        let (closed, open) = if travel < 0.0 { (0.0, travel) } else { (-travel, 0.0) };
        let (closed, open) = (start + Vec3::Y * closed, start + Vec3::Y * open);
        self.level.blocks[block].center = closed;
        self.level.gates.push(Gate { group, block, closed, open, t: 0.0, latch, from, to, lane });
    }

    /// `lane`이 0이면 합쳐진 길 전체를 막는다.
    fn door(&mut self, group: usize, back: f32, lane: f32, latch: bool) {
        let width = if lane == 0.0 { SHARED_WIDTH } else { LANE_WIDTH };
        // 점프로는 넘을 수 없는 높이.
        // 탑 위에서 뛰어도 넘지 못하게 넓은 문은 더 높다.
        let half_height = if lane == 0.0 { 8.5 } else { 4.5 };
        self.block(back, lane * LANE, 0.0, Vec3::new(width / 2.0, half_height, 0.5), Look::Gate(group));
        let at = self.level.length() - back;
        self.gate(group, -2.0 * half_height - 0.5, latch, at - 0.5, at + 0.5, lane);
    }

    /// 바로 앞에서 만든 틈을 잇는다.
    fn bridge(&mut self, group: usize, lane: f32, latch: bool) {
        let start = self.level.path[self.level.path.len() - 2];
        self.slab(start, lane * LANE, LANE_WIDTH - 2.0, 0.5, -0.5, Look::Gate(group));
        let to = self.level.length();
        self.gate(group, 9.0, latch, to - start.distance(self.pos), to, lane);
    }
}
