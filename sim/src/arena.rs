//! 보스 무대의 땅. 조각마다 모양이 있고, 보스의 단계에 따라 돌고, 솟고, 꺼진다.
//! 상태는 모두 단계에서 나오므로 다시 싸우면 저절로 처음으로 돌아간다.

use std::f32::consts::{FRAC_PI_8, PI, TAU};
use std::ops::Range;

use glam::{Quat, Vec2, Vec3};

use crate::boss::HazardKind;
use crate::camera::View;
use crate::castle::DEPTH;
use crate::level::{Block, Level, Look};
use crate::{DT, Player, RADIUS, World};

/// 꺼지기 전에 흔들려 알리는 틱과, 그 뒤 다 떨어질 때까지의 틱.
pub const SHAKE: u32 = 150;
const SINK: u32 = 90;
/// 새 조각이 다 자리를 잡는 틱.
const COME: u32 = 120;
/// 조각이 솟는 빠르기(한 틱).
const LIFT: f32 = 0.018;
/// 들이받힌 기둥이 박히는 깊이와, 다시 솟을 때까지의 틱.
const SUNK: f32 = 5.4;
const FELLED: u32 = 900;
/// 물 높이가 한 틱에 바뀌는 만큼.
const TIDE: f32 = 0.03;
/// 물에 뜬 사람이 떠오르는 빠르기와 헤엄치는 빠르기.
const FLOAT: f32 = 4.0;
const SWIM: f32 = 8.0;
/// 떨어진 사람을 땅의 끝에서 이만큼 안쪽으로 돌려보낸다.
const INLAND: f32 = 1.5;

/// 앞 자리에 남은 사람을 방울이 데려올 때까지, 땅을 딛고 있던 틱. 동료가 먼저 가 있을 때와 아무도 못 갔을 때다.
const LATE: [u32; 2] = [600, crate::heart::AWAIT];

/// 기둥 뒤로 바람이 닿지 않는 거리.
pub const LEE: f32 = 12.0;

pub const ALWAYS: Range<u32> = 0..u32::MAX;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shape {
    /// 가운데에서 `hole`부터 `radius`까지.
    Round { radius: f32, hole: f32 },
    /// 고리의 한 토막. `way` 쪽(라디안)에서 양쪽으로 `half`만큼이다.
    Arc { radius: f32, hole: f32, way: f32, half: f32 },
    /// x와 z로 뻗은 반쪽.
    Box(Vec2),
}

/// 사람이 서고 물건이 떨어질 수 있는 땅.
#[derive(Clone, Debug)]
pub struct Plot {
    /// 윗면의 가운데.
    pub top: Vec3,
    pub shape: Shape,
    /// 있는 단계.
    pub phases: Range<u32>,
    /// 이 땅을 싣고 도는 조각. 위에 놓인 것도 함께 간다.
    pub piece: Option<usize>,
}

impl Plot {
    /// `margin`만큼 안쪽에서 `p`에 가장 가까운 윗면.
    fn near(&self, p: Vec3, margin: f32) -> Vec3 {
        let to = (p - self.top).with_y(0.0);
        self.top + match self.shape {
            Shape::Round { radius, hole } => {
                let low = if hole > 0.0 { hole + margin } else { 0.0 };
                // 한가운데에서 구멍 밖으로 나갈 때는 아무 쪽이나 고른다.
                to.normalize_or(if low > 0.0 { Vec3::X } else { Vec3::ZERO }) * to.length().clamp(low, (radius - margin).max(low))
            }
            Shape::Arc { radius, hole, way, half } => {
                let far = to.length().clamp(hole + margin, radius - margin);
                let most = (half - margin / far).max(0.0);
                let turn = ((-to.z).atan2(to.x) - way + PI).rem_euclid(TAU) - PI;
                Quat::from_rotation_y(way + turn.clamp(-most, most)) * Vec3::X * far
            }
            Shape::Box(half) => {
                let half = Vec3::new((half.x - margin).max(0.0), 0.0, (half.y - margin).max(0.0));
                to.clamp(-half, half)
            }
        }
    }
}

/// 단계마다 싸우는 자리. 보스와 공격은 이 자리의 가운데에서 잰 좌표로 움직이므로 어디에 어떤 높이로 떠 있어도 된다.
#[derive(Clone, Debug)]
pub struct Field {
    pub phases: Range<u32>,
    /// 윗면의 가운데.
    pub mid: Vec3,
    /// 안에서 잰 x가 향하는 쪽(라디안). 네모는 90도씩만 돈다.
    pub turn: f32,
    pub shape: Shape,
    /// 땅에 선 사람을 떠미는 속도. 기둥 뒤에는 닿지 않는다.
    pub flow: Vec3,
    /// 없으면 둘레를 도는 화면이다.
    pub view: Option<View>,
    /// 앞 자리에서 오는 길들. 가까운 길을 따라간다.
    pub paths: Vec<Vec<Vec3>>,
}

impl Field {
    pub(crate) fn rot(&self) -> Quat {
        Quat::from_rotation_y(self.turn)
    }

    /// 가운데가 0인 좌표로 본 무대.
    pub(crate) fn local(&self, posts: &[(Vec3, f32)]) -> Stage {
        let back = self.rot().inverse();
        let center = matches!(self.shape, Shape::Round { .. }).then_some(Vec3::ZERO);
        let plots = vec![Plot { top: Vec3::ZERO, shape: self.shape, phases: ALWAYS, piece: None }];
        Stage { center, plots, posts: posts.iter().map(|&(at, radius)| (back * (at - self.mid), radius)).collect(), ..Stage::default() }
    }

    /// 길이 닿는 끝에서 안쪽으로 들어온 자리.
    pub(crate) fn start(&self) -> Vec3 {
        let from = self.paths.first().and_then(|p| p.last()).copied().unwrap_or(self.mid);
        self.mid + self.rot() * self.local(&[]).land(self.rot().inverse() * (from - self.mid), 3.0)
    }

    /// 이 자리에 올라섰는지.
    pub(crate) fn holds(&self, p: Vec3) -> bool {
        let at = self.rot().inverse() * (p - self.mid);
        at.y.abs() < 4.0 && self.local(&[]).holds(at, 0.5)
    }
}

/// 함께 움직이는 상자들. 제 단계가 아니면 닿지 않고 `away`만큼 옮겨 간 모습만 보인다. 무대의 가운데를 초당 `turn`만큼 돈다.
#[derive(Clone, Debug)]
pub struct Piece {
    /// 번호와 처음 자리.
    pub(crate) blocks: Vec<(usize, Vec3, Quat)>,
    pub phases: Range<u32>,
    pub(crate) away: Vec3,
    pub(crate) turn: f32,
    /// 도는 가운데. 없으면 무대의 가운데다.
    pub(crate) hub: Option<Vec3>,
    /// 단계가 바뀐 뒤 늦게 움직이기 시작하는 틱.
    pub(crate) late: u32,
    /// 이 단계들에는 밟을 수 있는 채로 이만큼 솟아 있다.
    pub rise: Option<(Range<u32>, f32)>,
    /// 기둥이면 `Stage::posts`의 번호와, 들이받혀 바닥에 박혀 있을 남은 틱.
    pub post: Option<(usize, u32)>,
    /// 바뀐 뒤의 틱.
    ticks: u32,
    here: bool,
    /// 지금 솟은 높이.
    pub up: f32,
    /// 이번 틱에 돌고 솟은 만큼.
    moved: (f32, f32),
    /// 옮겨 간 정도(0이면 제자리)와 돈 각도. 그림도 이것을 본다.
    pub part: f32,
    pub angle: f32,
}

impl Piece {
    /// 지금 자리로 옮기는 회전과 이동. 무대의 가운데가 기준이다.
    pub fn place(&self) -> (Quat, Vec3) {
        (Quat::from_rotation_y(self.angle), self.away * self.part + Vec3::Y * self.up)
    }

    /// 떨어지는 조각은 밟을 수 없으므로 상자를 멀리 치운다.
    fn gone(&self) -> Vec3 {
        if self.here || self.part == 0.0 { Vec3::ZERO } else { Vec3::NEG_Y * 1000.0 }
    }

    /// 지금 보이는 자리의 상자들.
    pub fn boxes<'a>(&'a self, level: &'a Level) -> impl Iterator<Item = Block> + 'a {
        self.blocks.iter().map(|b| Block { center: level.blocks[b.0].center - self.gone(), ..level.blocks[b.0] })
    }

    /// 곧 떨어진다고 알리는 중.
    pub fn shakes(&self) -> bool {
        !self.here && self.ticks > 0 && self.part == 0.0
    }

    /// 떨어지기까지 버틴 정도(0~1). 틈이 이만큼 벌어진다.
    pub fn strain(&self) -> f32 {
        if self.shakes() { (self.ticks as f32 / (self.late + SHAKE) as f32).min(1.0) } else { 0.0 }
    }

    /// 한 틱 움직인다. `snap`이면 제 단계의 자리로 바로 가고, `still`이면 돌지 않는다. `held`면 제 단계가 지난 조각도 아직 꺼지지 않는다.
    fn step(&mut self, phase: u32, snap: bool, [still, held]: [bool; 2]) {
        let turn = if still { 0.0 } else { self.turn * DT };
        let here = self.phases.contains(&phase);
        self.ticks = if held && !here { 0 } else if here == self.here { self.ticks.saturating_add(1) } else { 1 };
        self.here = here;
        let since = self.ticks.saturating_sub(self.late);
        let goal = match () {
            _ if snap => if here { 0.0 } else { 1.0 },
            _ if here => 1.0 - crate::camera::smooth((since as f32 / COME as f32).min(1.0)),
            _ => (since.saturating_sub(SHAKE) as f32 / SINK as f32).min(1.0).powi(2),
        };
        self.part = if here { self.part.min(goal) } else { self.part.max(goal) };
        self.angle = (self.angle + turn) % TAU;
        let mut goal = self.rise.as_ref().filter(|r| r.0.contains(&phase)).map_or(0.0, |r| r.1);
        let mut step = LIFT;
        if let Some((_, down)) = &mut self.post {
            *down = if snap { 0 } else { down.saturating_sub(1) };
            if *down > 0 {
                (goal, step) = (-SUNK, LIFT * 8.0);
            }
        }
        let up = if snap { goal } else { self.up + (goal - self.up).clamp(-step, step) };
        self.moved = (turn, up - self.up);
        self.up = up;
    }
}

/// 물에 뜨는 발판. 물이 `deep`이면 윗면이 `high`이고, 물이 없으면 `low`에 가라앉아 있다.
#[derive(Clone, Copy, Debug)]
pub struct Raft {
    pub block: usize,
    pub low: f32,
    pub high: f32,
    pub deep: f32,
}

impl Raft {
    /// 물이 `water`일 때 윗면의 높이.
    pub fn top(&self, water: f32) -> f32 {
        (self.low + water / self.deep * (self.high - self.low)).max(self.low)
    }
}

/// 보스 무대.
#[derive(Clone, Debug, Default)]
pub struct Stage {
    /// 둥근 무대의 가운데. 있으면 화면이 이 둘레를 돈다. 없으면 북쪽을 보는 옛 무대다.
    pub center: Option<Vec3>,
    /// 동서로 긴 홀. 화면이 둘레를 도는 대신 홀을 따라 보스를 본다.
    pub hall: bool,
    pub plots: Vec<Plot>,
    pub pieces: Vec<Piece>,
    /// 바람과 공을 막는 기둥의 자리와 반지름.
    pub posts: Vec<(Vec3, f32)>,
    /// 단계마다의 물 높이와 지금 높이. 물은 1m 넘게 잠긴 사람을 띄운다.
    pub tide: Vec<(Range<u32>, f32)>,
    pub water: Option<f32>,
    /// 단계마다 옮겨 다니는 무대의 자리들.
    pub fields: Vec<Field>,
    /// 조각이 돌지 않고 멎어 있는지. 당목이 세는 동안과 이긴 뒤다.
    pub still: bool,
    /// 지난 자리의 조각이 아직 꺼지지 않고 버티는지. 그렝이가 다음 자리로 걸어 건너는 동안이다.
    pub held: bool,
    /// 이긴 뒤의 단계.
    pub rest: u32,
    /// 자리의 바닥에서 보스가 떠 있는 높이.
    pub hover: f32,
    /// 나가는 문의 자리. 없으면 길의 끝이다.
    pub gate: Option<Vec3>,
    pub rafts: Vec<Raft>,
    /// 사람마다 다음 자리로 가지 않고 앞 자리를 딛고 있던 틱.
    late: [u32; 2],
    /// 지금 단계.
    pub phase: u32,
}

impl Stage {
    /// 서쪽 끝에서 동쪽 끝까지 평평한 옛 무대.
    pub(crate) fn strip(west: f32, east: f32) -> Self {
        let half = Vec2::new((east - west) / 2.0, DEPTH);
        let plots = vec![Plot { top: Vec3::X * (west + half.x), shape: Shape::Box(half), phases: ALWAYS, piece: None }];
        Self { plots, ..Self::default() }
    }

    /// 지금 있는 땅에서 `p`에 가장 가까운 자리. 끝에서 `margin`만큼 안쪽이고, 겹친 땅에서는 발밑의 가장 높은 것이다.
    pub fn land(&self, p: Vec3, margin: f32) -> Vec3 {
        let flat = |at: Vec3| (at - p).with_y(0.0).length();
        self.nearest(p, margin, flat).map_or(p, |s| s.0)
    }

    /// `land`의 답과 그 땅.
    fn nearest(&self, p: Vec3, margin: f32, flat: impl Fn(Vec3) -> f32) -> Option<(Vec3, &Plot)> {
        let center = self.center.unwrap_or_default();
        let spot = |l: &Plot| {
            let Some(piece) = l.piece.map(|n| &self.pieces[n]) else { return l.near(p, margin) };
            let turn = Quat::from_rotation_y(piece.angle);
            center + turn * (l.near(center + turn.inverse() * (p - center), margin) - center) + Vec3::Y * piece.up
        };
        let spots = || self.plots.iter().filter(|l| l.phases.contains(&self.phase)).map(|l| (spot(l), l));
        let near = |a: &(Vec3, &Plot), b: &(Vec3, &Plot)| (flat(a.0) - a.0.y * 1e-3).total_cmp(&(flat(b.0) - b.0.y * 1e-3));
        spots().filter(|s| s.0.y < p.y + RADIUS).min_by(near).or_else(|| spots().min_by(near))
    }

    /// 도는 땅에 놓인 `p`가 이번 틱에 실려 가는 회전과 높이.
    fn drift(&self, p: Vec3) -> Option<(Quat, f32)> {
        let flat = |at: Vec3| (at - p).with_y(0.0).length();
        let (_, plot) = self.nearest(p, 0.0, flat).filter(|s| flat(s.0) < 1e-3)?;
        let (turn, up) = self.pieces[plot.piece?].moved;
        Some((Quat::from_rotation_y(turn), up))
    }

    /// 둘레 `margin`까지 땅이다. 이웃한 땅은 이어진 것으로 본다.
    pub(crate) fn inside(&self, p: Vec3, margin: f32) -> bool {
        [Vec3::ZERO, Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z].iter().all(|&side| self.holds(p + side * margin, 0.0))
    }

    /// 가운데에서 가장 먼 땅까지.
    pub(crate) fn rim(&self) -> f32 {
        self.plots.iter().fold(0.0, |far, l| match l.shape {
            Shape::Round { radius, .. } | Shape::Arc { radius, .. } => far.max(radius),
            Shape::Box(_) => far,
        })
    }

    /// `p`에서 몸의 반지름이 `radius`인 것이 닿는 기둥.
    pub fn post(&self, p: Vec3, radius: f32) -> Option<usize> {
        self.posts.iter().position(|(at, wide)| (at - p).with_y(0.0).length() < radius + wide)
    }

    /// 들이받힌 기둥은 바닥에 박혔다가 한참 뒤에 다시 솟는다.
    pub(crate) fn fell(&mut self, p: Vec3, radius: f32) {
        let hit = self.post(p, radius);
        for (n, down) in self.pieces.iter_mut().filter_map(|p| p.post.as_mut()) {
            if Some(*n) == hit {
                *down = FELLED;
            }
        }
    }

    /// `p`의 밑이 지금 있는 땅의 끝에서 `margin`만큼 안쪽인지.
    pub fn holds(&self, p: Vec3, margin: f32) -> bool {
        (self.land(p, margin) - p).with_y(0.0).length() < 1e-3
    }

    /// 물이 아직 차거나 빠지는 중인지.
    pub fn flows(&self) -> bool {
        let goal = self.tide.iter().find(|t| t.0.contains(&self.phase)).map(|t| t.1);
        goal.zip(self.water).is_some_and(|(goal, now)| goal != now)
    }

    /// `dir`로 부는 바람이 기둥에 막혀 닿지 않는 자리인지.
    pub fn sheltered(&self, p: Vec3, dir: Vec3) -> bool {
        self.posts.iter().any(|&post| behind(post, p, dir))
    }

    /// 지금 싸우는 자리의 높이. 바닥의 표시를 그릴 때 본다.
    pub fn ground(&self) -> f32 {
        self.field(self.phase).map_or(0.0, |f| f.mid.y)
    }

    pub fn field(&self, phase: u32) -> Option<&Field> {
        self.fields.iter().find(|f| f.phases.contains(&phase))
    }

    /// 지금 자리에서 벗어난 사람이 걸어갈 다음 점.
    pub(crate) fn guide(&self, p: Vec3) -> Option<Vec3> {
        let field = self.field(self.phase).filter(|f| !f.holds(p))?;
        let legs = field.paths.iter().flat_map(|path| (1..path.len()).map(move |n| (path, n)));
        let near = |(path, n): (&'_ Vec<Vec3>, usize)| {
            let (from, leg) = (path[n - 1], path[n] - path[n - 1]);
            let part = ((p - from).dot(leg) / leg.length_squared().max(1e-6)).clamp(0.0, 1.0);
            (from + leg * part, p.distance(from + leg * part))
        };
        let (path, n) = legs.min_by(|a, b| near(*a).1.total_cmp(&near(*b).1))?;
        let (at, off) = near((path, n));
        // 길에서 벗어나 있으면 길부터 찾는다.
        let (mut at, mut left) = (at, (4.0 - off).max(0.0));
        for next in path[n..].iter().chain([&field.mid]) {
            let leg = *next - at;
            if leg.length() >= left {
                return Some(at + leg.normalize_or_zero() * left);
            }
            left -= leg.length();
            at = *next;
        }
        Some(at)
    }

    /// 가운데에 구멍이 있는지. 한 자리의 좌표에서만 쓴다.
    pub(crate) fn hollow(&self) -> bool {
        matches!(self.plots[0].shape, Shape::Round { hole, .. } if hole > 0.0)
    }

    /// 가운데에서 `x`만큼 간 곳의 땅이 양쪽으로 뻗은 z. 한 자리의 좌표에서만 쓴다.
    pub(crate) fn deep(&self, x: f32) -> f32 {
        match self.plots[0].shape {
            Shape::Round { radius, .. } | Shape::Arc { radius, .. } => (radius * radius - x * x).max(0.0).sqrt(),
            Shape::Box(half) => half.y,
        }
    }

    /// 가운데의 둘레를 돌아 `goal`로 한 틱 간다. 가운데에 선 것을 지나지 않는다.
    pub(crate) fn circle(&self, from: Vec3, goal: Vec3, step: f32) -> Vec3 {
        let Some(center) = self.center else { return from.move_towards(goal, step) };
        let (a, b) = ((from - center).with_y(0.0), (goal - center).with_y(0.0));
        let turn = a.cross(b).y.atan2(a.dot(b));
        let far = a.length().max(1.0);
        // 멀리 돌 때는 거의 둘레로만, 다 왔으면 곧장 간다.
        if (turn * far).abs() < step * 2.0 {
            return from.move_towards(goal, step);
        }
        let around = Quat::from_rotation_y(turn.signum() * (step * 0.9 / far).min(turn.abs())) * a;
        let out = around.normalize_or(Vec3::X) * (far + (b.length() - far).clamp(-step * 0.4, step * 0.4));
        (center + out).with_y(from.y + (goal.y - from.y).clamp(-step, step))
    }
}

/// `p`가 `dir`로 부는 바람을 막는 기둥의 바로 뒤인지.
pub(crate) fn behind((post, radius): (Vec3, f32), p: Vec3, dir: Vec3) -> bool {
    let to = (p - post).with_y(0.0);
    let along = to.dot(dir);
    (0.0..LEE).contains(&along) && (to - dir * along).length() < radius + 0.4
}

impl Level {
    /// 무대를 짓는 동안의 땅.
    pub(crate) fn stage_mut(&mut self) -> &mut Stage {
        &mut self.floor_mut().stage
    }

    /// 돌린 상자를 겹친 둥근 땅. 윗면의 가운데가 `top`이고 `hole`이 있으면 고리다. 놓은 상자의 번호를 돌려준다.
    /// 모습은 층의 그림이 그린다.
    pub(crate) fn disc(&mut self, top: Vec3, radius: f32, hole: f32, thick: f32) -> Vec<usize> {
        let count = if hole > 0.0 { 16 } else { 8 };
        let wide = radius * (PI / 16.0).tan();
        let slab = |n: usize| {
            let rot = Quat::from_rotation_y(n as f32 * FRAC_PI_8);
            let (out, deep) = if hole > 0.0 { ((radius + hole) / 2.0, (radius - hole) / 2.0) } else { (0.0, radius) };
            Block { center: top + rot * Vec3::X * out - Vec3::Y * thick / 2.0, half: Vec3::new(deep, thick / 2.0, wide), rot, look: Look::Stage }
        };
        let first = self.blocks.len();
        self.blocks.extend((0..count).map(slab));
        (first..first + count).collect()
    }

    /// 이미 놓은 상자들을 함께 움직이게 한다.
    pub(crate) fn piece(&mut self, blocks: &[usize], phases: Range<u32>, away: Vec3, turn: f32, late: u32) {
        let blocks = blocks.iter().map(|&n| (n, self.blocks[n].center, self.blocks[n].rot)).collect();
        let here = phases.contains(&0);
        let piece = Piece { blocks, phases, away, turn, hub: None, late, rise: None, post: None, ticks: 0, here, up: 0.0, moved: (0.0, 0.0), part: if here { 0.0 } else { 1.0 }, angle: 0.0 };
        self.stage_mut().pieces.push(piece);
    }

    /// 싸우는 자리와 그 땅을 함께 놓는다.
    pub(crate) fn field(&mut self, field: Field) {
        let shape = match field.shape {
            Shape::Box(half) if field.turn != 0.0 => Shape::Box(Vec2::new(half.y, half.x)),
            shape => shape,
        };
        self.plot(field.mid, shape, field.phases.clone());
        self.stage_mut().fields.push(field);
    }

    pub(crate) fn plot(&mut self, top: Vec3, shape: Shape, phases: Range<u32>) {
        self.stage_mut().plots.push(Plot { top, shape, phases, piece: None });
    }

    /// 마지막에 만든 조각이 싣고 도는 땅.
    pub(crate) fn turning_plot(&mut self, top: Vec3, shape: Shape, phases: Range<u32>) {
        self.plot(top, shape, phases);
        let stage = self.stage_mut();
        stage.plots.last_mut().unwrap().piece = Some(stage.pieces.len() - 1);
    }
}

impl World {
    /// 무대의 조각과 물을 한 틱 움직인다. 위에 선 사람은 함께 옮기고, 꺼진 땅으로 돌아갈 사람은 남은 땅으로 보낸다.
    pub(crate) fn step_stage(&mut self) {
        let solo = self.solo();
        let Some(floor) = self.level.floor.as_mut() else { return };
        let Some(room) = floor.boss.as_ref().map(|b| floor.room(b.home)) else { return };
        // 잠든 보스의 무대는 처음 모습이고, 이기면 땅이 돌아온다.
        let snap = floor.boss.as_ref().is_none_or(|b| !b.awake);
        let mut stage = std::mem::take(&mut floor.stage);
        let phase = floor.boss.as_ref().filter(|b| b.hp > 0.0).map_or(stage.rest, |b| b.phase);
        stage.phase = phase;
        stage.center = stage.field(phase).map(|f| f.mid).or(stage.center);
        let here: [bool; 2] = std::array::from_fn(|i| self.players[i].as_ref().is_some_and(|p| floor.room(p.pos) == room));
        let center = stage.center.unwrap_or_default();
        for piece in &mut stage.pieces {
            let center = piece.hub.unwrap_or(center);
            let (was, off) = piece.place();
            piece.step(phase, snap, [stage.still, stage.held]);
            let (turn, to) = piece.place();
            let spin = turn * was.inverse();
            let riders = self.players.iter_mut().flatten().filter(|p| p.active() && p.ground.is_some());
            for p in riders.filter(|p| piece.blocks.iter().any(|b| self.level.blocks[b.0].holds(p.pos))) {
                p.pos = center + to + spin * (p.pos - center - off);
                p.facing = spin * p.facing;
            }
            let gone = piece.gone();
            for &(n, at, rot) in &piece.blocks {
                let block = &mut self.level.blocks[n];
                (block.center, block.rot) = (center + turn * (at - center) + to + gone, turn * rot);
            }
            if let Some((n, down)) = piece.post {
                let at = piece.blocks[0].1;
                // 박힌 기둥은 아무것도 막지 않는다.
                stage.posts[n].0 = if down > 0 { Vec3::splat(1e5) } else { center + turn * (at - center) + to };
            }
        }
        if let Some((_, goal)) = stage.tide.iter().find(|t| t.0.contains(&phase)) {
            let now = stage.water.filter(|_| !snap).unwrap_or(*goal);
            let water = now + (goal - now).clamp(-TIDE, TIDE);
            stage.water = Some(water);
            for raft in &stage.rafts {
                let block = &mut self.level.blocks[raft.block];
                let by = raft.top(water) - block.half.y - block.center.y;
                self.players.iter_mut().flatten().filter(|p| p.active() && p.ground.is_some() && block.holds(p.pos)).for_each(|p| p.pos.y += by);
                block.center.y += by;
            }
        }
        for (_, p) in self.players.iter_mut().enumerate().filter(|(i, _)| here[*i]).filter_map(|(i, p)| Some((i, p.as_mut()?))) {
            if stage.water.is_some_and(|w| p.active() && p.pos.y < w - RADIUS) {
                // 물 위로 떠오르고, 물에서도 뛰어오를 수 있다.
                // 바닥에 선 몸은 붙잡혀 있으므로 먼저 뗀다.
                p.ground = None;
                p.vel.y = (p.vel.y + 60.0 * DT).min(FLOAT);
                let flat = p.vel.with_y(0.0).clamp_length_max(if p.dash > 0 { f32::MAX } else { SWIM });
                p.vel = flat.with_y(p.vel.y);
                p.coyote = 2;
            }
            if let Some(f) = stage.field(phase).filter(|f| f.flow != Vec3::ZERO && p.active() && p.ground.is_some() && f.holds(p.pos)) {
                // 땅에서는 속도로 밀면 마찰에 지워진다. 움직이는 발판처럼 싣고 간다.
                if !stage.sheltered(p.pos, f.flow.normalize()) {
                    p.pos += f.flow * DT;
                }
            }
            if !snap && !stage.holds(p.safe, 0.0) {
                p.safe = stage.land(p.safe, INLAND) + Vec3::Y * RADIUS;
            }
        }
        // 앞 자리는 무너지지 않으므로, 끝내 건너오지 않은 사람은 방울이 데려온다.
        if let Some(field) = stage.field(phase).filter(|f| !snap && f.phases.start > 0 && phase != stage.rest) {
            let come = |p: &Player| p.pos.y > stage.land(p.pos, 0.0).y - 2.0 && stage.holds(p.pos, -1.0);
            let ahead = self.players.iter().flatten().any(|p| p.active() && come(p));
            let mut late = stage.late;
            for (i, (p, late)) in self.players.iter_mut().zip(&mut late).enumerate() {
                let Some(p) = p.as_mut().filter(|p| p.active() && p.ground.is_some()) else { continue };
                *late = if come(p) { 0 } else { *late + 1 };
                if *late > LATE[usize::from(!ahead)] {
                    *late = 0;
                    p.catch(solo);
                    // 그렝이의 층에서는 함께 늦은 둘이 한 점에 겹쳐 서지 않는다.
                    let beside = if floor.place == crate::Place::Keep { Vec3::X * 1.4 * i as f32 } else { Vec3::ZERO };
                    p.safe = field.start() + beside + Vec3::Y * RADIUS;
                }
            }
            stage.late = late;
        } else {
            stage.late = [0; 2];
        }
        self.level.floor_mut().stage = stage;
    }

    /// 도는 땅에 놓인 보스와 물건과 예고를 함께 옮긴다. 그림이 매끄럽게 이어지게 저마다 움직인 다음에 부른다.
    pub(crate) fn carry_things(&mut self) {
        let Some(floor) = self.level.floor.as_mut() else { return };
        let stage = &floor.stage;
        let Some(center) = stage.center else { return };
        let ride = |p: Vec3| stage.drift(p).map(|(turn, up)| (center + turn * (p - center) + Vec3::Y * up, turn));
        if let Some(b) = &mut floor.boss {
            if let Some((to, turn)) = ride(b.pos).filter(|_| b.pos.y - stage.land(b.pos, 0.0).y < b.radius + 0.5) {
                (b.pos, b.facing) = (to, turn * b.facing);
            }
            b.mark = ride(b.mark).map_or(b.mark, |r| r.0);
        }
        for p in floor.props.iter_mut().filter(|p| p.flung.is_none() && p.vel == Vec3::ZERO) {
            p.pos = ride(p.pos).map_or(p.pos, |r| r.0);
        }
        for h in floor.hazards.iter_mut().filter(|h| matches!(h.kind, HazardKind::Rock | HazardKind::Beam)) {
            if let Some((to, turn)) = ride(h.pos) {
                (h.pos, h.way) = (to, turn * h.way);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boss::Boss;
    use crate::castle::Place;
    use crate::Input;

    fn stage(phase: u32) -> Stage {
        let round = |radius, hole, phases| Plot { top: Vec3::ZERO, shape: Shape::Round { radius, hole }, phases, piece: None };
        let high = Plot { top: Vec3::new(18.0, 5.0, 0.0), shape: Shape::Box(Vec2::splat(2.0)), phases: ALWAYS, piece: None };
        Stage { center: Some(Vec3::ZERO), plots: vec![round(15.0, 3.0, ALWAYS), round(25.0, 14.0, 0..5), high], phase, ..Stage::default() }
    }

    /// 어디를 물어도 답은 지금 있는 땅 위고, 높은 단은 그 위에 있는 사람에게만 답한다.
    #[test]
    fn land_is_always_ground_that_is_there() {
        for (phase, far) in [(0, 25.0), (5, 15.0)] {
            let s = stage(phase);
            for n in 0..400 {
                let p = Quat::from_rotation_y(n as f32 * 0.7) * Vec3::X * (n as f32 * 0.1);
                let at = s.land(p, 1.0);
                let r = at.length();
                assert!((3.9..=far - 0.9).contains(&r) && at.y == 0.0, "{phase} {p} {at}");
                assert_eq!(s.holds(p, 1.0), (at - p).length() < 1e-3);
            }
            assert_eq!(s.land(Vec3::new(18.5, 5.5, 0.0), 0.5).y, 5.0);
            assert_eq!(s.land(Vec3::new(19.0, 0.5, 0.0), 0.5).y, 0.0);
        }
    }

    /// 반대쪽으로 갈 때도 가운데를 지나지 않고 돌아서 닿는다.
    #[test]
    fn circling_never_crosses_the_middle() {
        let s = stage(0);
        let (mut at, goal) = (Vec3::new(13.0, 2.0, 0.0), Vec3::new(-12.0, 8.0, 0.5));
        for t in 0.. {
            let next = s.circle(at, goal, 0.3);
            assert!(next.distance(at) < 0.45 && next.with_y(0.0).length() > 9.0 && t < 400, "{t} {next}");
            at = next;
            if at.distance(goal) < 1e-3 {
                break;
            }
        }
    }

    /// 도는 고리와 꺼지는 고리가 있는 작은 무대.
    fn world() -> World {
        let mut l = Level::rooms(Place::Garden, &[[0.0, 80.0]], 78.0);
        let v = Vec3::new;
        let center = v(40.0, 0.0, 0.0);
        l.disc(center, 8.0, 0.0, 2.0);
        let ring = l.disc(center, 16.0, 8.0, 2.0);
        l.piece(&ring, 0..5, Vec3::NEG_Y * 40.0, 0.0, 0);
        let slab = l.wall(center + v(18.0, 0.0, -2.0), center + v(22.0, 1.0, 2.0), Look::Unseen);
        l.piece(&[slab], ALWAYS, Vec3::ZERO, 0.5, 0);
        l.plot(center, Shape::Round { radius: 8.0, hole: 0.0 }, ALWAYS);
        l.plot(center, Shape::Round { radius: 16.0, hole: 7.0 }, 0..5);
        l.net([0.0, 80.0], [-30.0, 30.0], -5.0);
        l.floor_mut().camps.push(center);
        l.floor_mut().boss = Some(Boss::new(Place::Garden, center + Vec3::Y * 2.0, 1.0, 1000.0));
        l.stage_mut().center = Some(center);
        l.stage_mut().tide = vec![(0..6, -30.0), (6..10, 1.5)];
        let mut w = World::new(l);
        w.story = false;
        w.join(0);
        w
    }

    fn run(w: &mut World, ticks: u32) {
        for _ in 0..ticks {
            // 보스는 가만히 두고 무대만 본다.
            let b = w.level.floor_mut().boss.as_mut().unwrap();
            (b.awake, b.dazed) = (true, 1000);
            w.heroes[0].hp = 100.0;
            w.step([Input::default(); 2]);
        }
    }

    /// 고리는 알린 뒤에 꺼지고, 그 위에 있던 사람은 남은 땅으로 돌아오며, 처음으로 돌리면 다시 선다.
    #[test]
    fn a_ring_warns_falls_and_comes_back() {
        let mut w = world();
        let out = Vec3::new(53.0, 0.5, 0.0);
        w.players[0].as_mut().unwrap().pos = out;
        run(&mut w, 30);
        let phase = |w: &mut World, n: u32| {
            let b = w.level.floor_mut().boss.as_mut().unwrap();
            (b.phase, b.hp) = (n, b.max * (0.99 - n as f32 / 10.0));
        };
        phase(&mut w, 5);
        run(&mut w, SHAKE - 5);
        assert!(w.players[0].as_ref().unwrap().pos.distance(out) < 0.2 && w.level.floor_mut().stage.pieces[0].shakes());
        run(&mut w, 240);
        let p = w.players[0].as_ref().unwrap();
        assert!(p.active() && p.ground.is_some() && (p.pos - Vec3::X * 40.0).length() < 8.0, "{}", p.pos);
        // 바람 그물이 받아 추락으로 세지 않는다.
        assert_eq!(w.falls, 0);
        phase(&mut w, 0);
        w.level.floor_mut().boss.as_mut().unwrap().awake = false;
        w.step([Input::default(); 2]);
        assert_eq!(w.level.floor_mut().stage.pieces[0].part, 0.0);
        assert!(w.level.ground_below(out).is_some_and(|g| g.dist < 0.6));
    }

    /// 도는 발판에 선 사람은 미끄러지지 않고 함께 돈다.
    #[test]
    fn turning_ground_carries_whoever_stands_on_it() {
        let mut w = world();
        run(&mut w, 1);
        let turn = |w: &mut World| Quat::from_rotation_y(w.level.floor_mut().stage.pieces[1].angle);
        let center = Vec3::X * 40.0;
        let at = center + turn(&mut w) * Vec3::new(20.0, 1.5, 0.0);
        w.players[0].as_mut().unwrap().pos = at;
        run(&mut w, 5);
        let local = |w: &mut World| turn(w).inverse() * (w.players[0].as_ref().unwrap().pos - center);
        let before = local(&mut w);
        run(&mut w, 300);
        let after = local(&mut w);
        assert!(before.distance(after) < 0.05 && w.players[0].as_ref().unwrap().pos.distance(at) > 10.0, "{before} {after}");
    }

    /// 물은 천천히 차오르고, 잠긴 사람을 띄우며, 물 위에서도 뛸 수 있다.
    #[test]
    fn rising_water_floats_people() {
        let mut w = world();
        run(&mut w, 1);
        let b = w.level.floor_mut().boss.as_mut().unwrap();
        (b.phase, b.hp) = (6, b.max * 0.35);
        w.level.floor_mut().stage.water = Some(-1.0);
        run(&mut w, 200);
        assert_eq!(w.level.floor_mut().stage.water, Some(1.5));
        let y = |w: &World| w.players[0].as_ref().unwrap().pos.y;
        assert!((0.8..1.6).contains(&y(&w)), "{}", y(&w));
        let mut top: f32 = 0.0;
        for _ in 0..30 {
            w.step([Input { jump: true, ..Input::default() }, Input::default()]);
            top = top.max(y(&w));
        }
        assert!(top > 3.0, "{top}");
    }
}
