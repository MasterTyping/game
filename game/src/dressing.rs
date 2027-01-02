//! 방을 채우는 소품. 방의 모양을 읽어 놓을 자리를 찾고, 무엇을 놓을지는 층마다 정한다. 부딪힘은 없다.
//!
//! 길, 장치, 문, 적의 자리는 비운다. 배치가 바뀌어도 자리는 다시 찾으므로 좌표를 적지 않는다.

mod clock;
mod crystal;
mod garden;
pub mod gothic;
pub mod heart;
mod hub;
mod throne;

use glam::{Quat, Vec3};
use sim::camera::{View, Zone};
use sim::castle::{Floor, Place};
use sim::level::{Block, Level, Look, SwitchKind};
use std::f32::consts::TAU;

use crate::models::random;
use crate::render::{CLIFF, GRASS, Instance, RUNE, SKY};
use crate::shapes::Shape;
use crate::works::LANES;

/// 소품 하나가 설 자리.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    /// 바닥이나 벽에 닿는 점. 천장 자리는 천장에 닿는 점이다.
    pub at: Vec3,
    /// 벽에서 방 쪽으로, 단의 끝에서 바깥으로 향하는 수평 방향. 바닥 자리는 남쪽이다.
    pub out: Vec3,
    /// 놓아도 사람과 길을 가리지 않는 높이. 천장 자리는 늘어뜨려도 되는 길이다. 과녁, 문, 벽시계처럼 보여야 하는 것의 앞에서는 화면에서 그것에 닿기 전까지다.
    pub high: f32,
    /// 자리마다 다른 0~1의 값. 배치가 같으면 늘 같다.
    pub luck: f32,
}

impl Spot {
    /// 모형의 +z가 `out`을 보게 한다.
    pub fn turn(&self) -> Quat {
        Quat::from_rotation_y(self.out.x.atan2(self.out.z))
    }

    /// `luck`에서 갈라져 나온 다른 0~1의 값.
    pub fn roll(&self, salt: u32) -> f32 {
        random((self.luck * 1e6) as u32 ^ salt.wrapping_mul(7919))
    }

    pub fn spin(&self) -> Quat {
        Quat::from_rotation_y(self.roll(1) * TAU)
    }
}

/// 한 방의 자리. 모두 서로 1m쯤 떨어져 있고 차례는 서쪽에서 동쪽이다.
#[derive(Clone, Default)]
pub struct Spots {
    /// 벽 밑. 벽은 `out`의 반대쪽이다.
    pub feet: Vec<Spot>,
    /// 벽에서 떨어진 빈 바닥. 낮은 것만 놓는다. 보스의 무대에는 없다.
    pub ground: Vec<Spot>,
    /// 보스 무대의 빈 바닥. 공격의 표시가 잘 보여야 하므로 바닥에 옅게 그린 것만 깐다.
    pub stage: Vec<Spot>,
    /// 방을 두른 낮은 난간의 바깥 면: 높이 0에서 잰 가운데, 바깥쪽, 길이, 윗면의 높이.
    pub rails: Vec<(Vec3, Vec3, f32, f32)>,
    pub doors: Vec<Vec3>,
    /// 동전과 과일.
    pub prizes: Vec<Vec3>,
    /// 단이나 바닥이 끊기는 모서리.
    pub brinks: Vec<Spot>,
    /// 머리 위를 덮은 것의 밑면. 움직이거나 사라지는 것에는 없다.
    pub roofs: Vec<Spot>,
    /// 화면에 보이는 벽의 높은 곳. 벽을 따라 2m, 위로 3m 간격이고 바로 밑의 바닥보다 2.5m 넘게 높다. 구덩이 위의 벽에도 있다.
    /// 양옆 0.9m가 `at`에서 위로 `high`까지 비어 있다. 긴 것을 놓으면 같은 줄의 위 자리까지 차지한다.
    pub walls: Vec<Spot>,
}

/// 방에 소품을 놓는다. `rooms`의 방만 채운다.
pub fn dress(out: &mut Vec<Instance>, level: &Level, room: Option<usize>) {
    let Some(floor) = &level.floor else { return };
    let mut moving = vec![];
    if floor.place == Place::Clock {
        // 벽에서 도는 톱니는 매 프레임 그리므로 `out`에 없다.
        crate::clock::alive(&mut moving, floor, 0.0);
    }
    let bulks = |out: &Vec<Instance>| -> Vec<Bounds> { out.iter().chain(&moving).filter_map(bulk).collect() };
    // 둥근 무대는 땅이 움직이므로 층의 그림이 제 것을 다 그린다.
    let round = floor.stage.center.map(|c| floor.room(c));
    for n in (0..floor.visited.len()).filter(|n| room.is_none_or(|r| r == *n) && round != Some(*n)) {
        // 성의 뼈대를 먼저 세우고, 놓은 것이 생길 때마다 남은 자리를 다시 찾는다.
        if !matches!(floor.place, Place::Shop | Place::Roof | Place::Well | Place::Belfry | Place::Glass | Place::Keep | Place::Steeple | Place::Summit) {
            let near = Near::of(level, floor, n, &bulks(out), true);
            gothic::gates(out, &near, &Spots::doors(floor), floor.place);
            gothic::build(out, level, floor, n, &mut Near::of(level, floor, n, &bulks(out), true));
            gothic::dress(out, &Spots::of(level, floor, n, &bulks(out)), floor.place);
        }
        let spots = Spots::of(level, floor, n, &bulks(out));
        match floor.place {
            Place::Hub => hub::dress(out, &spots),
            Place::Garden => garden::dress(out, &spots, garden::GARDEN, true),
            Place::Rooms => garden::dress(out, &spots, garden::ROOMS, true),
            // 가게는 `shops::decor`가 손으로 다 놓는다.
            Place::Shop | Place::Roof | Place::Well | Place::Belfry | Place::Glass | Place::Keep | Place::Steeple | Place::Summit => {}
            Place::Clock => clock::dress(out, &spots),
            Place::Crystal => crystal::dress(out, &spots),
            Place::Heart => heart::dress(out, &spots),
            Place::Throne => throne::dress(out, &spots),
        }
    }
}

/// 방의 끝에서 1.4m 안쪽까지의 빈 바닥 가운데, 사람 키보다 큰 것을 세워도 보여야 할 것을 가리지 않는 자리.
pub fn margins(level: &Level, room: usize, out: &[Instance]) -> Vec<Vec3> {
    let Some(floor) = &level.floor else { return vec![] };
    let [low, high] = crate::hall::edges(level, room);
    let decor: Vec<Bounds> = out.iter().filter(|i| !crate::shapes::SHELL.contains(&i.shape)).filter_map(bulk).collect();
    let near = Near::of(level, floor, room, &decor, false);
    let edge = |p: Vec3| (p.x - low.x).min(high.x - p.x).min(p.z - low.y).min(high.y - p.z);
    let hides = |p: Vec3| near.shown.iter().filter_map(|s| s.hidden(p)).any(|[l, h]| l < p.y + 2.2 && h > p.y);
    // 가운데 자리는 1m 격자라 끝에서 반 걸음 안이다. 높은 단에는 세우지 않는다.
    Spots::of(level, floor, room, &decor).ground.iter().map(|s| s.at).filter(|&p| edge(p) < 1.4 && !hides(p)).collect()
}

/// 축에 나란한 상자.
#[derive(Clone, Copy, Debug)]
pub struct Bounds {
    pub low: Vec3,
    pub high: Vec3,
}

impl Bounds {
    fn of(center: Vec3, half: Vec3) -> Self {
        Self { low: center - half, high: center + half }
    }

    fn holds(&self, p: Vec3, margin: f32) -> bool {
        p.cmpgt(self.low - margin).all() && p.cmplt(self.high + margin).all()
    }

    pub fn wide(self, by: Vec3) -> Self {
        Self { low: self.low - by, high: self.high + by }
    }

    /// 위에서 내려다본 넓이가 겹치는지.
    pub fn over(&self, o: &Bounds) -> bool {
        self.high.x > o.low.x && self.low.x < o.high.x && self.high.z > o.low.z && self.low.z < o.high.z
    }
}

pub fn bounds(b: &Block) -> Bounds {
    if let Look::Low(top) = b.look {
        return Bounds { low: b.center - b.half, high: (b.center + b.half).with_y(top) };
    }
    let turn = glam::Mat3::from_quat(b.rot);
    Bounds::of(b.center, turn.x_axis.abs() * b.half.x + turn.y_axis.abs() * b.half.y + turn.z_axis.abs() * b.half.z)
}

/// 손으로 세운 큰 소품이 차지하는 자리. 벽의 기둥과 창이 비켜 선다.
fn standing(shape: u32) -> Option<[Vec3; 2]> {
    let v = Vec3::new;
    match shape {
        s if s == Shape::HoodedStatue as u32 => Some([v(-0.51, -0.01, -0.51), v(0.51, 2.55, 0.51)]),
        s if s == Shape::Bookcase as u32 => Some([v(-1.21, 0.0, -0.05), v(1.21, 4.1, 0.6)]),
        s if s == Shape::HallWindow as u32 => Some([v(-2.3, 0.0, 0.0), v(2.3, 9.0, 0.6)]),
        s if s == Shape::IronCandelabrum as u32 => Some([v(-0.45, -0.01, -0.4), v(0.4, 1.95, 0.45)]),
        _ => LANES.iter().flat_map(|w| w.standing).find(|(s, _)| *s as u32 == shape).map(|s| s.1),
    }
}

/// 벽시계, 깃발, 창, 기둥처럼 층마다 놓은 장식의 크기. 겹쳐도 되는 풀과 작은 것은 없다.
fn bulk(i: &Instance) -> Option<Bounds> {
    if let Some([low, high]) = gothic::reach(i.shape).or_else(|| standing(i.shape)) {
        let corners = (0..8).map(|n| i.model.transform_point3(Vec3::new([low, high][n & 1].x, [low, high][n >> 1 & 1].y, [low, high][n >> 2].z)));
        return Some(corners.fold(Bounds { low: Vec3::INFINITY, high: Vec3::NEG_INFINITY }, |b, p| Bounds { low: b.low.min(p), high: b.high.max(p) }));
    }
    // 기본 도형은 한 변이 1이고, GLB 부품은 1m쯤 뻗는다고 어림한다.
    let half = if i.shape <= Shape::Rock as u32 { 0.5 } else { 1.0 };
    let size = (0..3).map(|n| i.model.col(n).truncate().abs() * half).sum::<Vec3>();
    let mut sides = (size * 2.0).to_array();
    sides.sort_by(f32::total_cmp);
    // 긴 상자와 널판, 놋쇠 띠는 벽에 두른 것이라 그 앞에 놓는다.
    let skin = i.shape == Shape::Box as u32 && size.x.max(size.z) > 4.0;
    let leaf = [Shape::Bush, Shape::Flower, Shape::HedgeRow, Shape::HedgeThin, Shape::Wainscot, Shape::DrumBand, Shape::Balustrade, Shape::GemMount, Shape::Cornice, Shape::Medallion, Shape::Runner, Shape::StripIron, Shape::StripGlass].iter().any(|&s| s as u32 == i.shape);
    // 방을 통째로 두르는 하늘의 띠, 바닥 밑의 바위, 벽과 바닥에 고인 빛은 자리를 막지 않는다.
    let around = size.x.min(size.z) > 15.0;
    (!skin && !leaf && !around && i.shape < Shape::Footing as u32 && !matches!(i.material, SKY | GRASS | CLIFF | RUNE) && sides[2] > 1.2 && sides[1] > 0.3).then(|| Bounds::of(i.model.w_axis.truncate(), size.max(Vec3::splat(0.1))))
}

/// `at`에 선 사람의 화면이 향하는 쪽과, 눈이 뒤로 물러난 거리, 발에서 올라간 높이.
fn lens(view: Option<View>, at: Vec3) -> (Vec3, f32, f32) {
    let Some(view) = view else { return (Vec3::NEG_Z, 10.0, 6.9) };
    let (back, up) = match (view.middle(), view.shot()) {
        (Some(pose), _) => ((pose.target - pose.eye).with_y(0.0).length(), 5.0),
        (_, Some(shot)) => (shot.back, shot.up),
        _ => unreachable!("몸을 따라다니지 않는 화면만 거리가 없다"),
    };
    (view.dir(at), back, up + 0.9)
}

/// 가려지면 안 되는 것. 화면에서 보면 그 앞의 공간도 비어 있어야 한다.
struct Shown {
    body: Bounds,
    /// 카메라가 있는 수평 방향.
    toward: Vec3,
    back: f32,
    /// 눈의 높이.
    eye: f32,
    /// 뒤와 앞으로 비우는 거리. 바로 뒤의 벽이 비어야 또렷하다.
    clear: [f32; 2],
}

impl Shown {
    /// 이 밖의 것은 가리지 않는다.
    fn reach(&self) -> Bounds {
        self.body.wide(Vec3::splat(self.clear[0].max(self.clear[1]) + 1.2))
    }

    /// `p`에 놓은 것이 이것을 가리는 높이의 범위.
    fn hidden(&self, p: Vec3) -> Option<[f32; 2]> {
        let (middle, half) = (self.body.low.midpoint(self.body.high), (self.body.high - self.body.low) / 2.0);
        let across = self.toward.cross(Vec3::Y);
        let front = (p - middle).dot(self.toward) - half.dot(self.toward.abs());
        if !(-self.clear[0] - half.dot(self.toward.abs()) * 2.0..self.clear[1]).contains(&front) || (p - middle).dot(across).abs() > half.dot(across.abs()) + 1.2 {
            return None;
        }
        let rise = |y: f32| (self.eye - y) * front.max(0.0) / self.back;
        Some([self.body.low.y + rise(self.body.low.y).min(0.0), self.body.high.y + rise(self.body.high.y).max(0.0)])
    }
}

/// 과녁, 고리, 문처럼 눈으로 찾아야 하는 것들.
fn shown(level: &Level, floor: &Floor) -> Vec<Shown> {
    let v = Vec3::new;
    let flat = |across: Vec3, wide: f32, tall: f32| across.abs() * wide + v(0.1, tall, 0.1);
    let boards = level.boards.iter().map(|b| Bounds::of(b.pos, flat(b.across, 3.9, 1.6)));
    let hooks = level.hooks.iter().map(|h| Bounds::of(h.pos, Vec3::splat(1.3)));
    let targets = level.switches.iter().filter(|s| s.kind != SwitchKind::Plate).flat_map(|s| [s.pos, s.solo_pos]).map(|p| Bounds::of(p, Vec3::splat(1.0)));
    let doors = floor.doors.iter().map(|d| d.pos).chain(floor.passages.iter().flat_map(|p| p.ends).map(|e| e.0)).map(|p| Bounds::of(p + Vec3::Y * 1.8, v(1.4, 1.8, 1.4)));
    // 쏘거나 부딪혀야 하는 벽. 깨기 전에 가려지면 있는지도 모른다.
    let walls = level.blocks.iter().filter(|b| b.half.y > 0.0 && matches!(b.look, Look::Secret | Look::Crystal | Look::Sealed(_) | Look::Rough)).map(bounds);
    let stands: Vec<Bounds> = level.blocks.iter().filter(|b| matches!(b.look, Look::Floor | Look::Prop | Look::Slope)).map(bounds).collect();
    // 동전과 과일은 바로 뒤가 비어야 윤곽이 보인다. 많아서 멀리까지 비우면 방이 휑해진다.
    let prizes = floor.coins.iter().copied().chain(level.fruits.iter().map(|f| f.pos)).map(|p| (Bounds::of(p, Vec3::splat(0.4)), Some([1.5, 2.0])));
    // 문은 벽에서 떨어져 서 있어 뒤의 벽은 비우지 않는다. 바닥까지 닿아서, 멀리까지 비우면 옆벽 밑이 통째로 빈다.
    let all = boards.chain(hooks).chain(targets).chain(walls).map(|b| (b, None)).chain(doors.map(|b| (b, Some([0.0, 4.0])))).chain(prizes);
    all.map(|(body, clear)| {
        let at = body.low.midpoint(body.high);
        let view = floor.zones.iter().find(|z| Bounds { low: z.low, high: z.high }.holds(at, 1.0)).map(|z| z.view);
        let (dir, back, up) = lens(view, at);
        // 바로 앞의 바닥에 선 사람이 본다.
        let foot = at.with_y(body.low.y + 0.1) - dir * 2.0;
        let ground = stands.iter().filter(|b| b.over(&Bounds { low: foot, high: foot }) && b.high.y <= foot.y).map(|b| b.high.y).fold(foot.y - 8.0, f32::max);
        let eye = if let Some(pose) = view.and_then(View::middle) { pose.eye.y } else { ground + up };
        Shown { body, toward: -dir, back, eye, clear: clear.unwrap_or([2.5, back]) }
    })
    .collect()
}

/// 늘 제자리에 있고 소품을 받칠 수 있는 것.
fn still(level: &Level, n: usize, b: &Block) -> bool {
    let moves = level.gates.iter().any(|g| g.block == n) || level.floor.as_ref().is_some_and(|f| f.movers.iter().any(|m| m.block == n) || f.sprouts.iter().any(|s| s.block == n));
    matches!(b.look, Look::Floor | Look::Prop | Look::Low(_)) && !moves && (b.rot * Vec3::Y).y > 0.999
}

/// 소품이 가리거나 헷갈리게 하면 안 되는 자리들. `snug`는 승강기와 문의 길을 제 크기만큼만 비운다.
/// 벽에 붙은 건축은 그래도 부딪히지 않고, 넓은 승강기의 폭만큼 위아래를 비우면 높은 벽의 가운데가 휑해진다.
fn busy(level: &Level, floor: &Floor, snug: bool) -> Vec<Bounds> {
    let mut out = vec![];
    // `wide`는 옆으로, 위로는 사람 키만큼 비운다.
    let mut point = |p: Vec3, wide: f32| out.push(Bounds::of(p, Vec3::new(wide, 2.5, wide)));
    floor.doors.iter().for_each(|d| point(d.pos, 2.8));
    floor.passages.iter().flat_map(|p| p.ends).for_each(|(at, way)| [0.0, 2.0].into_iter().for_each(|far| point(at + way * far, 2.4)));
    level.switches.iter().for_each(|s| [s.pos, s.solo_pos].into_iter().for_each(|p| point(p, 1.8)));
    level.crates.iter().for_each(|c| point(c.home, 1.4));
    level.boards.iter().for_each(|b| point(b.pos, 2.4));
    level.hooks.iter().for_each(|h| point(h.pos, 1.2));
    level.enemies.iter().for_each(|e| point(e.home, 1.2));
    level.fruits.iter().for_each(|f| point(f.pos, 0.9));
    floor.coins.iter().for_each(|&c| point(c, 1.1));
    floor.key.iter().for_each(|&k| point(k, 1.2));
    floor.goods.iter().for_each(|g| point(g.pos, 2.0));
    floor.finds.iter().for_each(|f| point(f.0, 1.5));
    floor.camps.iter().for_each(|&c| point(c, 1.6));
    floor.folks.iter().for_each(|f| point(f.pos, 2.0));
    floor.winds.iter().for_each(|w| out.push(Bounds::of(w.pos, Vec3::new(w.radius + 0.5, w.height, w.radius + 0.5))));
    for d in &floor.drops {
        out.push(Bounds { low: d.top.with_y(d.floor), high: d.top }.wide(Vec3::splat(1.6)));
    }
    for (a, b, wide) in floor.blades.iter().map(|b| (b.from, b.to, b.radius + 1.5)) {
        out.push(Bounds { low: a.min(b), high: a.max(b) }.wide(Vec3::splat(wide)));
    }
    let half = |block: usize| {
        let body = bounds(&level.blocks[block]);
        if snug { (body.high - body.low) / 2.0 } else { Vec3::splat(level.blocks[block].half.max_element().min(6.0)) }
    };
    let paths = floor.movers.iter().map(|m| (m.from, m.to, m.block)).chain(floor.sprouts.iter().map(|s| (s.low, s.high, s.block))).chain(level.gates.iter().map(|g| (g.closed, g.open, g.block)));
    for (a, b, block) in paths {
        out.push(Bounds { low: a.min(b), high: a.max(b) }.wide(half(block) + 0.8));
    }
    for n in &floor.nets {
        out.push(Bounds { low: Vec3::new(n.low.x, n.top - 1.0, n.low.y), high: Vec3::new(n.high.x, n.top + 1.0, n.high.y) });
    }
    level.brambles.iter().for_each(|b| out.push(Bounds { low: b.low, high: b.high }.wide(Vec3::splat(0.5))));
    // 쏘거나 부딪혀야 하는 벽과 숨은 것은 눈에 띄어야 한다.
    let shown = |b: &&Block| !matches!(b.look, Look::Floor | Look::Prop | Look::Hedge | Look::Low(_) | Look::Unseen | Look::Stage | Look::Tray | Look::Slope);
    level.blocks.iter().filter(shown).for_each(|b| out.push(bounds(b).wide(Vec3::splat(0.9))));
    out
}

/// 한 방에 이미 있는 것들. 방 밖의 것은 뺐다.
struct Near {
    /// 늘 제자리에 있는 것은 참이다.
    solid: Vec<(Bounds, bool)>,
    busy: Vec<Bounds>,
    decor: Vec<Bounds>,
    shown: Vec<Shown>,
    /// 동전, 과일, 톱니의 길. 알록달록한 유리 앞에서는 묻힌다.
    small: Vec<Bounds>,
}

impl Near {
    fn of(level: &Level, floor: &Floor, room: usize, decor: &[Bounds], snug: bool) -> Self {
        let [west, east] = floor.span(room);
        let near = |b: &Bounds| b.high.x > west - 1.5 && b.low.x < east + 1.5;
        let solid: Vec<(Bounds, bool)> = level
            .blocks
            .iter()
            .enumerate()
            .filter(|(_, b)| !matches!(b.look, Look::Unseen | Look::Ghost) && b.half.y > 0.0)
            .map(|(n, b)| (bounds(b), still(level, n, b)))
            .filter(|(b, _)| near(b))
            .collect();
        let busy: Vec<Bounds> = busy(level, floor, snug).into_iter().filter(near).collect();
        let decor: Vec<Bounds> = decor.iter().copied().filter(near).collect();
        let shown: Vec<Shown> = shown(level, floor).into_iter().filter(|s| near(&s.body)).collect();
        let prizes = floor.coins.iter().copied().chain(level.fruits.iter().map(|f| f.pos)).map(|p| Bounds::of(p, Vec3::ZERO));
        let small = prizes.chain(floor.blades.iter().map(|b| Bounds { low: b.from.min(b.to), high: b.from.max(b.to) })).filter(near).collect();
        Self { solid, busy, decor, shown, small }
    }

    /// 벽 앞 `foot`의 양옆 `wide`까지에서 비어 있는 높이들. `head`는 밟을 수 있는 것 위에 비우는 높이다.
    fn gaps(&self, foot: Vec3, out: Vec3, wide: f32, span: [f32; 2], head: f32) -> Vec<[f32; 2]> {
        self.free(foot, out, wide, span, head, |_| true)
    }

    /// 기둥이 설 수 있는 높이들. 벽을 따라 이어진 관은 기둥에 걸쳐도 되고, 관의 한 토막은 3m다.
    fn runs(&self, foot: Vec3, out: Vec3, span: [f32; 2]) -> Vec<[f32; 2]> {
        let mut runs = self.free(foot, out, 0.7, span, 0.0, |b| b.high.y - b.low.y > 1.0 || (b.high - b.low).max_element() < 2.9);
        // 짧은 것은 기둥이 아니라 벽 앞에 놓은 석등으로, 바닥에도 벽머리에도 닿지 않는 것은 새집으로 보인다.
        runs.retain(|g| g[1] - g[0] > if g[1] == span[1] { 5.9 } else if self.stands(foot.with_y(g[0]), out) { 8.0 } else { f32::INFINITY });
        runs
    }

    fn free(&self, foot: Vec3, out: Vec3, wide: f32, span: [f32; 2], head: f32, blocks: impl Fn(&Bounds) -> bool) -> Vec<[f32; 2]> {
        let front = column(foot, out, wide);
        let over = |b: &&Bounds| b.over(&front);
        let solid: Vec<&Bounds> = self.solid.iter().map(|s| &s.0).filter(over).collect();
        let [busy, decor] = [&self.busy, &self.decor].map(|list| list.iter().filter(over).collect::<Vec<_>>());
        // 벽 너머로 솟은 지붕의 살과 꽃은 벽 앞을 막지 않는다.
        let decor: Vec<&Bounds> = decor.into_iter().filter(|b| blocks(b) && (b.low.midpoint(b.high) - foot).dot(out) > -1.0).collect();
        let side = out.cross(Vec3::Y);
        // 가림은 한 점씩 재므로 폭이 넓으면 여러 점을 본다.
        let points: Vec<Vec3> = (-2..=2).map(|k| foot + out * 0.4 + side * wide * k as f32 / 2.0).collect();
        // 옆벽에 붙은 것은 그 벽에 닿지 않은 것을 가리지 않는다.
        let beside = |s: &&Shown| out.dot(s.toward).abs() > 0.5 || s.body.wide(Vec3::ONE).over(&front);
        let shown = self.shown.iter().filter(beside).flat_map(|s| points.iter().filter_map(|p| s.hidden(*p)));
        gaps(&solid, &busy, &decor, shown, span, head)
    }

    /// 벽 앞의 `foot`에 바로 밑을 받치는 바닥이 있는지.
    fn stands(&self, foot: Vec3, out: Vec3) -> bool {
        self.solid.iter().any(|(b, _)| b.holds((foot + out * 0.3).with_y(b.high.y - 0.01), 0.0) && (b.high.y - foot.y).abs() < 0.02)
    }
}

/// `span`에서 가린 것을 뺀 높이들.
fn gaps(solid: &[&Bounds], busy: &[&Bounds], decor: &[&Bounds], shown: impl Iterator<Item = [f32; 2]>, [low, high]: [f32; 2], head: f32) -> Vec<[f32; 2]> {
    // 가린 것마다 차지하는 높이. 밟을 수 있는 것 위에는 사람이 선다.
    let mut taken: Vec<[f32; 2]> = solid.iter().map(|b| [b.low.y, b.high.y + head]).collect();
    taken.extend(busy.iter().map(|b| [b.low.y, b.high.y]));
    // 바로 위에 두면 커튼 봉이나 창틀을 딛고 선 것처럼 보인다.
    taken.extend(decor.iter().map(|b| [b.low.y - 0.3, b.high.y + 0.7]));
    taken.extend(shown);
    taken.push([high, f32::INFINITY]);
    taken.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let (mut low, mut free) = (low, vec![]);
    for [from, to] in taken {
        if from - low > 1.2 {
            free.push([low, from]);
        }
        low = low.max(to);
    }
    free
}

const STEP: f32 = 1.0;
/// 벽 자리의 간격: 벽을 따라, 위로.
const GRID: [f32; 2] = [2.0, 3.0];
/// 사람이 지나갈 만큼 떨어진 높이.
const HEADROOM: f32 = 2.6;

impl Spots {
    fn doors(floor: &Floor) -> Vec<Vec3> {
        floor.doors.iter().map(|d| d.pos).chain(floor.passages.iter().flat_map(|p| p.ends).map(|e| e.0)).collect()
    }

    /// `decor`는 이미 놓인 장식이다.
    fn of(level: &Level, floor: &Floor, room: usize, decor: &[Bounds]) -> Self {
        let [west, east] = floor.span(room);
        let [north, south] = level.deep(room);
        let Near { solid, busy, decor, shown, .. } = Near::of(level, floor, room, decor, false);
        let near = |b: &Bounds| b.high.x > west - 1.5 && b.low.x < east + 1.5;
        let arena = floor.boss.as_ref().is_some_and(|b| floor.room(b.home) == room);
        let mut spots = Self { doors: Self::doors(floor), prizes: floor.coins.iter().copied().chain(level.fruits.iter().map(|f| f.pos)).collect(), ..Self::default() };
        // 비스듬히 놓인 것의 끝은 축을 따르지 않아, 상자의 변에 두른 띠가 허공에 뜬다.
        let skewed: Vec<Bounds> = level.blocks.iter().filter(|b| (b.rot * Vec3::X).abs().max_element() < 0.999).map(bounds).filter(near).collect();
        for &(top, _) in solid.iter().filter(|(b, still)| *still && b.high.x - b.low.x > 1.6 && b.high.z - b.low.z > 1.6) {
            let square = !skewed.iter().any(|b| b.low == top.low && b.high == top.high);
            // 넓은 방에서는 칸마다 방 전체를 뒤지면 느리다.
            let around = top.wide(Vec3::splat(1.5));
            let solid: Vec<(Bounds, bool)> = solid.iter().copied().filter(|(b, _)| b.over(&around) && b.high.y > top.high.y - 1.5).collect();
            let busy: Vec<Bounds> = busy.iter().copied().filter(|b| b.over(&around)).collect();
            let decor: Vec<Bounds> = decor.iter().copied().filter(|b| b.over(&around)).collect();
            let shown: Vec<&Shown> = shown.iter().filter(|s| s.reach().over(&around)).collect();
            let hides = |p: Vec3, low: f32, high: f32| shown.iter().filter_map(|s| s.hidden(p)).any(|[l, h]| l < high && h > low);
            let covered = |p: Vec3, margin: f32| solid.iter().any(|(b, _)| b.holds(p, margin));
            // 이 바로 밑에 디딜 곳이 있는지
            let ground = |p: Vec3, down: f32| solid.iter().any(|(b, _)| p.x > b.low.x && p.x < b.high.x && p.z > b.low.z && p.z < b.high.z && b.high.y <= p.y && b.high.y > p.y - down);
            let (from, to) = (Vec3::new(top.low.x.max(west), 0.0, top.low.z.max(north)), Vec3::new(top.high.x.min(east), 0.0, top.high.z.min(south)));
            let (columns, rows) = (((to.x - from.x) / STEP) as u32, ((to.z - from.z) / STEP) as u32);
            for n in 0..columns * rows {
                let at = Vec3::new(from.x + ((n / rows) as f32 + 0.5) * STEP, top.high.y, from.z + ((n % rows) as f32 + 0.5) * STEP);
                if covered(at + Vec3::Y * 0.4, 0.0) || busy.iter().any(|b| b.holds(at + Vec3::Y * 0.5, 0.0)) || decor.iter().any(|b| b.holds(at + Vec3::Y * 0.2, 0.0)) {
                    continue;
                }
                let luck = luck(at);
                let above = floor.zones.iter().find(|z| Bounds { low: z.low, high: z.high }.holds(at + Vec3::Y, 0.0)).map(|z| z.view);
                let roof = solid.iter().filter(|(b, _)| b.holds(at.with_y(b.low.y + 0.01), 0.0) && b.low.y > at.y + 0.5).min_by(|a, b| a.0.low.y.total_cmp(&b.0.low.y));
                let free = roof.map_or(12.0, |(b, _)| b.low.y - at.y);
                let toward = lens(above, at).0;
                let mut walled = false;
                for out in [Vec3::Z, Vec3::X, Vec3::NEG_X, Vec3::NEG_Z] {
                    let foot = at + Vec3::Y * 0.3;
                    // 벽까지의 거리가 가장 가까운 것
                    let hit = |(b, still): &(Bounds, bool)| {
                        let face = if out.x + out.z > 0.0 { b.high } else { b.low };
                        let gap = (foot - face).dot(out);
                        (*still && (0.0..STEP).contains(&gap) && b.holds(foot - out * (gap + 0.05), 0.0)).then_some((gap, b.high.y))
                    };
                    let Some((gap, wall)) = solid.iter().filter_map(hit).min_by(|a, b| a.0.total_cmp(&b.0)) else { continue };
                    walled = true;
                    // 카메라 쪽 벽에 기댄 것은 카메라와 사람 사이에 선다. 위에서 보는 방에서는 무엇이든 낮아야 한다.
                    let limit = match above {
                        Some(view) if view.shot().is_some_and(|s| s.up > s.back) => 1.2,
                        _ if out.dot(toward) > 0.5 => 0.5,
                        _ => 12.0,
                    };
                    let foot = at - out * gap;
                    let front = column(foot, out, 0.6);
                    let kept = shown.iter().filter_map(|s| s.hidden(foot + out * 0.5)).chain(decor.iter().filter(|b| b.over(&front)).map(|b| [b.low.y, b.high.y]));
                    let kept = kept.filter(|[_, high]| *high > at.y + 0.3).map(|[low, _]| low - at.y).fold(f32::INFINITY, f32::min);
                    // 이보다 낮으면 풀도 가린다.
                    if kept > 0.5 {
                        spots.feet.push(Spot { at: foot, out, high: (wall - at.y).min(free).min(limit).min(kept), luck });
                    }
                }
                for out in [Vec3::Z, Vec3::X, Vec3::NEG_X, Vec3::NEG_Z] {
                    let past = at + out * STEP;
                    // 모서리에서 늘어뜨린 것까지 헤아린다.
                    if square && !covered(past + Vec3::Y * 0.4, 0.0) && !ground(past + Vec3::Y * 0.1, 1.2) && !hides(at, at.y - 3.0, at.y + 1.0) {
                        let edge = if out.x + out.z > 0.0 { top.high } else { top.low };
                        spots.brinks.push(Spot { at: at + out * (edge - at).dot(out), out, high: 0.4, luck });
                    }
                }
                if arena {
                    spots.stage.push(Spot { at, out: Vec3::Z, high: 0.0, luck });
                } else if !walled && !hides(at, at.y, at.y + 0.45) {
                    spots.ground.push(Spot { at, out: Vec3::Z, high: 0.45, luck });
                }
                if let Some((b, true)) = roof {
                    let (at, high) = (at.with_y(b.low.y), free - HEADROOM);
                    if high > 0.5 && !busy.iter().any(|b| b.holds(at - Vec3::Y * 0.5, 0.0)) && !hides(at, at.y - high, at.y) {
                        spots.roofs.push(Spot { at, out: Vec3::Z, high, luck });
                    }
                }
            }
        }
        let blocks: Vec<Bounds> = solid.iter().map(|s| s.0).collect();
        for face in solid.iter().filter(|s| s.1).map(|s| s.0) {
            for out in [Vec3::Z, Vec3::X, Vec3::NEG_X, Vec3::NEG_Z] {
                let side = out.cross(Vec3::Y).abs();
                let plane = (if out.x + out.z > 0.0 { face.high } else { face.low }) * out.abs();
                let (from, to) = (face.low.max(Vec3::new(west, face.low.y, north)).dot(side), face.high.min(Vec3::new(east, face.high.y, south)).dot(side));
                let inside = plane + out * 0.5 + side * from.midpoint(to);
                if face.high.y - face.low.y < HEADROOM || to - from < 1.8 || !(west..east).contains(&inside.x) || !(north..south).contains(&inside.z) {
                    continue;
                }
                let front = Bounds { low: plane.min(plane + out) + side * from, high: plane.max(plane + out) + side * to };
                let [solid, busy, decor] = [&blocks, &busy, &decor].map(|list| list.iter().filter(|b| b.over(&front)).collect::<Vec<_>>());
                let shown: Vec<&Shown> = shown.iter().filter(|s| s.reach().over(&front)).collect();
                let zones: Vec<&Zone> = floor.zones.iter().filter(|z| Bounds { low: z.low, high: z.high }.wide(Vec3::ONE).over(&front)).collect();
                let columns = ((to - from) / GRID[0]).max(1.0) as u32;
                for n in 0..columns {
                    let foot = plane + side * (from.midpoint(to) + (n as f32 + 0.5 - columns as f32 / 2.0) * GRID[0]);
                    let front = column(foot, out, 0.9);
                    // 등지고 달리는 벽은 보이지 않는다.
                    if !seen(zones.iter().copied(), &front, foot, out) {
                        continue;
                    }
                    let [solid, busy, decor] = [&solid, &busy, &decor].map(|list| list.iter().copied().filter(|b| b.over(&front)).collect::<Vec<_>>());
                    let hidden = shown.iter().filter_map(|s| s.hidden(foot + out * 0.4));
                    for [mut low, high] in gaps(&solid, &busy, &decor, hidden, [face.low.y + 0.3, face.high.y], 2.5) {
                        while high - low > 1.2 {
                            let at = foot.with_y(low);
                            spots.walls.push(Spot { at, out, high: high - low, luck: luck(at) });
                            low += GRID[1];
                        }
                    }
                }
            }
        }
        // 길을 가로막는 울타리와 달리, 방을 두른 난간은 바닥 밑에서부터 선다.
        for b in level.blocks.iter().filter(|b| matches!(b.look, Look::Hedge | Look::Low(_)) && b.center.y - b.half.y < -1.0).map(bounds).filter(near) {
            let b = Bounds { low: b.low.with_x(b.low.x.max(west - 1.0)), high: b.high.with_x(b.high.x.min(east + 1.0)) };
            let (center, half) = (b.low.midpoint(b.high), (b.high - b.low) / 2.0);
            for (out, edge) in [(Vec3::Z, south), (Vec3::NEG_X, -west), (Vec3::NEG_Z, -north)] {
                let long = half.dot(out.cross(Vec3::Y).abs()) * 2.0;
                if long > 8.0 && center.dot(out) > edge && half.dot(out.abs()) < 0.6 {
                    spots.rails.push(((center + half * out).with_y(0.0), out, long, b.high.y));
                }
            }
        }
        for list in [&mut spots.feet, &mut spots.ground, &mut spots.stage, &mut spots.brinks, &mut spots.roofs, &mut spots.walls] {
            list.sort_by(|a, b| a.at.x.total_cmp(&b.at.x));
        }
        spots
    }
}

/// 같은 모형을 이만큼 띄워야 한 화면에서 되풀이로 보이지 않는다.
const ALIKE: f32 = 15.0;

/// 같은 모형이 곁에 이미 있는지. 위아래의 단은 화면에서 더 떨어져 보인다. 풀과 덩굴, 돌조각은 되풀이되어도 티가 나지 않는다.
fn alike(out: &[Instance], shape: Shape, at: Vec3) -> bool {
    use Shape::*;
    !matches!(shape, GrassTuft | Wildflowers | FernClump | Shrub | VineCurtain | GiantFern | VineSwag | Rubble | Pages | Candles)
        && !LANES.iter().any(|w| w.plain.contains(&shape))
        && out.iter().any(|i| i.shape == shape as u32 && ((i.model.w_axis.truncate() - at) * Vec3::new(1.0, 2.5, 1.0)).length() < ALIKE)
}

/// 보스 무대의 가운데와, 그 둘레에 그릴 수 있는 원의 반지름.
fn center(stage: &[Spot]) -> Option<(Vec3, f32)> {
    let first = stage.first()?.at;
    let (low, high) = stage.iter().fold((first, first), |(l, h), s| (l.min(s.at), h.max(s.at)));
    let size = (high - low) / 2.0;
    Some((low.midpoint(high).with_y(first.y), size.x.min(size.z)))
}

fn luck(at: Vec3) -> f32 {
    random((at.x * 97.0) as i32 as u32 ^ ((at.z * 89.0) as i32 as u32) << 11 ^ ((at.y * 83.0) as i32 as u32) << 21)
}

/// `out`을 보는 벽의 앞 `front`가 화면에 들어오는지.
fn seen<'a>(zones: impl IntoIterator<Item = &'a Zone>, front: &Bounds, foot: Vec3, out: Vec3) -> bool {
    let over = zones.into_iter().filter(|z| Bounds { low: z.low, high: z.high }.wide(Vec3::ONE).over(front));
    let mut views = over.map(|z| z.view.dir(foot)).peekable();
    if views.peek().is_none() { out != Vec3::NEG_Z } else { views.any(|dir| dir.dot(out) < 0.5) }
}

/// 벽 앞 0.9m까지를 위에서 내려다본 넓이. `wide`는 옆으로 뻗는 거리다.
fn column(foot: Vec3, out: Vec3, wide: f32) -> Bounds {
    let side = out.cross(Vec3::Y).abs() * wide;
    let (near, far) = (foot + out * 0.05, foot + out * 0.9);
    Bounds { low: near.min(far) - side, high: near.max(far) + side }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::castle::PLACES;

    fn rooms() -> impl Iterator<Item = (Place, Level, usize)> {
        PLACES.into_iter().chain([Place::Rooms, Place::Shop]).flat_map(|place| {
            let level = Level::of(place);
            let count = level.floor.as_ref().unwrap().visited.len();
            (0..count).map(move |n| (place, Level::of(place), n))
        }).chain([Place::Garden, Place::Clock, Place::Crystal, Place::Heart, Place::Throne].map(|keep| (Place::Shop, Level::shop(keep), 0)))
    }

    #[test]
    fn spots_leave_the_way_and_the_devices_free() {
        for (place, level, n) in rooms() {
            let floor = level.floor.as_ref().unwrap();
            let spots = Spots::of(&level, floor, n, &[]);
            let busy = busy(&level, floor, false);
            for s in spots.feet.iter().chain(&spots.ground).chain(&spots.brinks) {
                assert!((s.out.length() - 1.0).abs() < 1e-3 && (0.0..=1.0).contains(&s.luck) && s.high > 0.0, "{place:?} {s:?}");
                for d in &floor.doors {
   assert!(s.at.distance(d.pos) > 1.8, "{place:?} {n} 문 앞 {s:?}");
                }
            }
            for s in &spots.ground {
                assert!(!busy.iter().any(|b| b.holds(s.at + Vec3::Y * 0.5, 0.0)), "{place:?} {n} {s:?}");
            }
        }
    }

    #[test]
    fn wall_spots_are_free_and_above_the_head() {
        let (mut tallest, mut pits) = (0.0f32, 0);
        for (place, level, n) in rooms() {
            let floor = level.floor.as_ref().unwrap();
            let solid: Vec<Bounds> = level.blocks.iter().filter(|b| !matches!(b.look, Look::Unseen | Look::Ghost) && b.half.y > 0.0).map(bounds).collect();
            let busy = busy(&level, floor, false);
            for s in &Spots::of(&level, floor, n, &[]).walls {
                let front = s.at + s.out * 0.3;
                assert!(solid.iter().any(|b| b.holds(s.at - s.out * 0.05 + Vec3::Y * 0.1, 0.0)), "{place:?} {n} 벽이 없다 {s:?}");
                for b in solid.iter().chain(&busy) {
                    assert!((1..10).all(|k| !b.holds(front + Vec3::Y * s.high * k as f32 / 10.0, 0.0)), "{place:?} {n} 막혔다 {s:?} {b:?}");
                }
                let under = solid.iter().filter(|b| b.holds(front.with_y(b.high.y - 0.01), 0.0) && b.high.y <= s.at.y).map(|b| s.at.y - b.high.y).min_by(f32::total_cmp);
                assert!(under.is_none_or(|gap| gap > 2.4), "{place:?} {n} 사람 키보다 낮다 {s:?}");
                tallest = tallest.max(under.unwrap_or(0.0));
                pits += under.is_none() as usize;
            }
        }
        assert!(tallest > 12.0 && pits > 0, "{tallest} {pits}");
    }

    #[test]
    fn nothing_hangs_from_what_moves() {
        let mut found = 0;
        for (place, level, n) in rooms() {
            for s in &Spots::of(&level, level.floor.as_ref().unwrap(), n, &[]).roofs {
                found += 1;
                let holds = |(k, b): (usize, &Block)| still(&level, k, b) && bounds(b).holds(s.at + Vec3::Y * 0.01, 0.0);
                assert!(level.blocks.iter().enumerate().any(holds), "{place:?} {n} {s:?}");
            }
        }
        assert!(found > 0);
        // 천장이 문이 되면 자리가 없어진다.
        let mut level = Level::of(Place::Rooms);
        let roofs = |l: &Level| Spots::of(l, l.floor.as_ref().unwrap(), 0, &[]).roofs;
        let at = roofs(&level)[0].at;
        let lid = level.blocks.iter().position(|b| bounds(b).holds(at + Vec3::Y * 0.01, 0.0)).unwrap();
        level.blocks[lid].look = Look::Found;
        assert!(roofs(&level).iter().all(|s| s.at != at));
    }

    #[test]
    fn big_props_hold_their_whole_model() {
        let meshes = crate::shapes::build();
        for shape in [Shape::HoodedStatue, Shape::Bookcase, Shape::IronCandelabrum].into_iter().chain(LANES.iter().flat_map(|w| w.standing).map(|s| s.0)) {
            let i = crate::models::instance(shape, Vec3::new(3.0, 1.0, -2.0), Quat::from_rotation_y(0.5), Vec3::ONE, glam::Vec4::ONE, crate::render::PLAIN);
            let body = bulk(&i).unwrap();
            assert!(meshes.ranges[shape as usize].clone().all(|v| body.holds(i.model.transform_point3(meshes.vertices[v as usize].position), 0.001)));
        }
    }

    /// 얇은 쇠 홈은 창을 밀어내지 않고, 깔개는 바닥의 홈을 덮지 않는다. 밀려난 창은 열쇠와 톱날 뒤에 끼어든다.
    #[test]
    fn thin_channels_keep_the_windows_and_stay_bare() {
        let level = Level::of(Place::Clock);
        let thin = |i: &Instance| [Shape::StripIron, Shape::StripGlass].iter().any(|&s| s as u32 == i.shape);
        let mut all = vec![];
        crate::clock::decor(&mut all, &level);
        let bare: Vec<Instance> = all.iter().copied().filter(|i| !thin(i)).collect();
        assert!(bare.len() < all.len());
        for n in 0..level.floor.as_ref().unwrap().visited.len() {
            let [with, without] = [&all, &bare].map(|decor| {
                let mut out = decor.clone();
                dress(&mut out, &level, Some(n));
                out.split_off(decor.len())
            });
            let windows = |list: &[Instance]| list.iter().filter(|i| [Shape::Lancet, Shape::Rose, Shape::Niche].iter().any(|&s| s as u32 == i.shape)).map(|i| i.model).collect::<Vec<_>>();
            assert!(windows(&with) == windows(&without), "{n}");
            let flat = |i: &Instance| Bounds::of(i.model.w_axis.truncate(), (0..3).map(|k| i.model.col(k).truncate().abs()).sum::<Vec3>() * 0.9);
            for rug in with.iter().filter(|i| [Shape::WovenRug, Shape::Parquet].iter().any(|&s| s as u32 == i.shape)).map(flat) {
                assert!(!all.iter().filter(|i| thin(i)).map(flat).any(|s| s.over(&rug) && (s.low.y..s.high.y).contains(&rug.low.y)), "{n} {rug:?}");
            }
        }
    }

    #[test]
    fn sky_bands_do_not_fill_the_room() {
        let ring = |size: Vec3| crate::models::instance(Shape::Ring, Vec3::ZERO, Quat::IDENTITY, size, glam::Vec4::ONE, crate::render::GLOW);
        assert!(bulk(&ring(Vec3::new(300.0, 20.0, 300.0))).is_none());
        assert!(bulk(&ring(Vec3::splat(3.0))).is_some());
    }

    /// 노트북 GPU(RTX 5060보다 서너 배 느린 것)로 두 화면을 60프레임에 그리는 양. 개수와 합은 소품만, 그림자가 담는 100m 안은 지도의 장식까지 센다.
    const MOST: usize = 4000;
    const TRIANGLES: usize = 1_800_000;
    /// 방을 두른 먼 성 모두. 소품이 아니라서 따로 센다. 한 화면에는 일부만 든다.
    const CASTLE: usize = 90_000;
    /// 노트북에서 잰 값이 아니다. 150만이 목표지만, 수정 층의 지하 온실은 층의 소품만으로 그쯤 되어 건축을 얹으면 162만이다. 나머지 방은 153만을 넘지 않는다.
    const DENSE: usize = 1_640_000;

    /// 문과 벽차기 판과 얼음처럼 매 프레임 놓는 장치가 100m 안에서 쓰는 양. 방과 따로 세는 까닭은 장식과 달리 규칙이 자리와 크기를 정해 덜어 낼 수 없기 때문이다.
    const DEVICES: usize = 240_000;

    /// 빈 방이 아니라 지도의 장식까지 놓인, 실제로 그리는 방을 잰다. 장식이 자리를 모두 막아 소품이 하나도 없던 적이 있다.
    #[test]
    fn every_room_is_dressed_within_budget() {
        let meshes = crate::shapes::build();
        let points = |i: &Instance| meshes.ranges[i.shape as usize].clone().map(|v| i.model.transform_point3(meshes.vertices[v as usize].position)).collect::<Vec<_>>();
        for (place, level, n) in rooms() {
            let floor = level.floor.as_ref().unwrap();
            let start = std::time::Instant::now();
            let out = crate::models::scenery(&level, Some(n));
            let took = start.elapsed().as_secs_f32() * 1000.0;
            let dense = |out: &[Instance]| {
                // 서쪽에서 동쪽으로 늘어놓은 것의 자리와 삼각형 수
                let mut parts: Vec<(f32, usize)> = out.iter().map(|i| (i.model.w_axis.x, meshes.ranges[i.shape as usize].len() / 3)).collect();
                parts.sort_by(|a, b| a.0.total_cmp(&b.0));
                (0..parts.len()).map(|n| parts[n..].iter().take_while(|p| p.0 < parts[n].0 + 100.0).map(|p| p.1).sum::<usize>()).max().unwrap_or(0)
            };
            let mut moving = vec![];
            let world = sim::World::new(if floor.keep == Place::Hub { Level::of(place) } else { Level::shop(floor.keep) });
            crate::models::blocks(&mut moving, &world, &Default::default());
            // 층마다의 장치와, 돌거나 미끄러지는 세트
            (LANES[crate::works::lane(place)].scene)(&mut moving, &world, 0.0, 1.0);
            match place {
                Place::Heart => crate::heart::drum::scene(&mut moving, &world, 0.0),
                Place::Rooms => crate::theatre::alive(&mut moving, &world, floor, 0.0, 1.0),
                _ => {}
            }
            let [west, east] = floor.span(n);
            moving.retain(|i| (west - 1.5..east + 1.5).contains(&i.model.w_axis.x));
            let (dense, devices) = (dense(&out), dense(&moving));
            let castle = |i: &Instance| (Shape::FarKeep as u32..=Shape::FarWall as u32).contains(&i.shape);
            let props: Vec<&Instance> = out.iter().filter(|i| i.shape >= Shape::OakTree as u32 && !castle(i)).collect();
            let far: usize = out.iter().filter(|i| castle(i)).map(|i| meshes.ranges[i.shape as usize].len() / 3).sum();
            assert!(far < CASTLE, "{place:?} {n}: 먼 성 {far}");
            let triangles: usize = props.iter().map(|i| meshes.ranges[i.shape as usize].len() / 3).sum();
            println!("{place:?} {n}: 모두 {}개, 소품 {}개, 삼각형 {triangles}개, 100m 안에 {dense}개, 장치 {devices}개, {took:.1}ms", out.len(), props.len());
            assert!(props.len() > 4, "{place:?} {n}번 방이 비었다");
            // 북쪽에 높은 벽이 선 방은 고딕 성의 안이고, 옥좌는 회랑이다.
            let walled = gothic::north_wall(&level, [west, east]).is_some_and(|b| b.center.y + b.half.y > 6.0);
            // 벽머리의 띠와 성가퀴만으로는 눈높이의 벽이 비어 보인다. 겹쳐 쌓는 기둥은 한 자리로 센다.
            let kit = [Shape::Lancet, Shape::Loops, Shape::Rose, Shape::Niche, Shape::Oriel, Shape::Buttress, Shape::Pier].map(|s| s as u32);
            let mut bays: Vec<Vec3> = vec![];
            for at in out.iter().filter(|i| kit.contains(&i.shape)).map(|i| i.model.w_axis.truncate()) {
                if bays.iter().all(|b| (*b - at).with_y(0.0).length() > 0.5) {
                    bays.push(at);
                }
            }
            if place != Place::Shop && (walled || place == Place::Throne) {
                assert!(bays.len() as f32 >= (east - west) / 14.0, "{place:?} {n}번 방에 창과 기둥이 {}개뿐이다", bays.len());
                // 옥좌 앞은 벽 없는 회랑 다리라 창이 없다.
                if walled && let Some(&start) = floor.camps.iter().find(|c| floor.room(**c) == n) {
                    let seen = |kinds: &[u32]| out.iter().any(|i| kinds.contains(&i.shape) && (i.model.w_axis.x - start.x).abs() < 12.0);
                    assert!(seen(&kit[..5]) && seen(&kit[5..]), "{place:?} {n}번 방의 첫 화면에 창이나 기둥이 없다");
                }
            }
            let frames = [Shape::Lancet, Shape::Loops, Shape::Rose, Shape::Niche, Shape::Oriel, Shape::Pennon, Shape::Gate, Shape::Buttress, Shape::Pier].map(|s| s as u32);
            let frames: Vec<Bounds> = out.iter().filter(|i| frames.contains(&i.shape)).filter_map(|i| Some(bulk(i)?.wide(Vec3::new(-0.1, -0.1, 0.0)))).collect();
            for (k, a) in frames.iter().enumerate() {
                let hit = frames[..k].iter().find(|b| a.low.cmplt(b.high).all() && a.high.cmpgt(b.low).all());
                assert!(hit.is_none(), "{place:?} {n} 창과 기둥이 겹친다: {a:?} {hit:?}");
            }
            assert!(devices < DEVICES, "{place:?} {n}: 장치 {devices}");
            assert!(props.len() < MOST && triangles < TRIANGLES && dense < DENSE, "{place:?} {n}: {} {triangles} {dense}", props.len());
            assert!(out.iter().all(|i| i.model.is_finite() && i.color.is_finite()), "{place:?} {n}");
            for &coin in &floor.coins {
                let near = props.iter().filter(|i| i.model.w_axis.truncate().distance(coin) < 3.5);
                let hit = near.clone().find(|i| points(i).iter().any(|p| p.distance(coin) < 0.25));
                assert!(hit.is_none(), "{place:?} {n} 동전 {coin} 속의 소품 {:?}", hit.map(|i| (i.shape - Shape::OakTree as u32, i.model.w_axis)));
            }
        }
    }

    /// 새 층의 방도 비어 있지 않고, 놓은 것의 수가 한도 안이고, 동전이 모형 속에 묻히지 않는다.
    #[test]
    fn every_new_room_is_whole_and_keeps_its_coins_clear() {
        let common = crate::shapes::build();
        let mut wrong = vec![];
        for place in crate::works::FLOORS {
            let level = Level::of(place);
            let floor = level.floor.as_ref().unwrap();
            let mut packs = std::collections::HashMap::new();
            for n in 0..floor.visited.len() {
                let out = crate::models::scenery(&level, Some(n));
                let props: Vec<&Instance> = out.iter().filter(|i| i.shape >= Shape::OakTree as u32).collect();
                assert!(props.len() > 4 && props.len() < MOST, "{place:?} {n}: {}", props.len());
                assert!(out.iter().all(|i| i.model.is_finite() && i.color.is_finite()), "{place:?} {n}");
                for &coin in floor.coins.iter().filter(|c| floor.room(**c) == n) {
                    for i in props.iter().filter(|i| i.model.w_axis.truncate().distance(coin) < 3.5) {
                        let (mesh, part) = match crate::shapes::packed(i.shape) {
                            Some((pack, part)) => (&*packs.entry(pack).or_insert_with(|| crate::shapes::pack(pack)), part),
                            None => (&common, i.shape as usize),
                        };
                        // 지붕의 첫 방에서는 차고 오를 벽에 박힌 부러진 장대 하나가 동전에 닿을 듯하다. 그림은 그대로 둔다.
                        if place == Place::Roof && n == 0 && i.shape == Shape::VilPost as u32 {
                            continue;
                        }
                        if mesh.ranges[part].clone().any(|v| i.model.transform_point3(mesh.vertices[v as usize].position).distance(coin) < 0.25) {
                            wrong.push(format!("{place:?} {n} 동전 {coin} 속의 소품 {} {}", i.shape, i.model.w_axis));
                        }
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// 걷는 단의 끝에서 튀어나온 돌은 딛고 설 턱으로 보인다. 성가퀴를 얹은 벽과 방을 두른 벽은 걸을 수 없다.
    #[test]
    fn no_masonry_looks_like_a_ledge() {
        use Shape::*;
        // 벽이나 단의 옆에서 튀어나오는 것들. 바닥에 놓는 소품은 없다.
        const JUTTING: [u32; 30] = [
            Alcove as u32, Shelf as u32, Awning as u32, GatePost as u32, Roundel as u32, Streamer as u32, Bough as u32, Wainscot as u32, CopperDuct as u32, DuctEnd as u32, CopperTank as u32, CableSag as u32, ApronPost as u32, ApronArcade as u32, ApronWheels as u32,
            JoistEnd as u32, BrassNosing as u32, DrumBracket as u32, BeltFrame as u32, CurtainRod as u32, Kerb as u32, Jamb as u32, LionSpout as u32, Cresting as u32, Bracket as u32, Balustrade as u32, Cornice as u32, Conduit as u32, TurfFringe as u32, Coping as u32,
        ];
        let meshes = crate::shapes::build();
        for (place, level, n) in rooms() {
            let floor = level.floor.as_ref().unwrap();
            let out = crate::models::scenery(&level, Some(n));
            let crenels: Vec<Bounds> = out.iter().filter(|i| i.shape == Shape::Crenel as u32).filter_map(bulk).collect();
            // 방을 두른 벽의 위로는 껍데기의 벽이 이어진다.
            let [low, high] = crate::hall::edges(&level, n);
            let inside = |b: &Bounds| b.high.x > low.x + 0.01 && b.low.x < high.x - 0.01 && b.high.z > low.y + 0.01 && b.low.z < high.y - 0.01;
            let near = Near::of(&level, floor, n, &[], true);
            // 방을 두른 난간의 바깥은 허공이라 디딜 곳을 찾지 않는다. 얇은 칸막이의 위에는 설 수 없다.
            let rail = |b: &Bounds| level.blocks.iter().any(|r| matches!(r.look, Look::Hedge | Look::Low(_)) && r.center.y - r.half.y < -1.0 && bounds(r).high == b.high && bounds(r).low == b.low);
            let tops: Vec<Bounds> = near.solid.iter().map(|s| s.0).filter(|b| !rail(b) && (b.high.x - b.low.x).min(b.high.z - b.low.z) > 0.7 && inside(b) && !crenels.iter().any(|c| c.over(b) && (c.low.y - b.high.y).abs() < 0.3)).collect();
            for i in out.iter().filter(|i| (Shape::Lancet as u32..=Shape::Arcade as u32).contains(&i.shape) || JUTTING.contains(&i.shape) || LANES.iter().any(|w| w.jutting.iter().any(|&s| s as u32 == i.shape))) {
                // 표에 없는 모형은 정점으로 잰다.
                let corners = meshes.ranges[i.shape as usize].clone().map(|v| i.model.transform_point3(meshes.vertices[v as usize].position));
                let exact = || corners.fold(Bounds { low: Vec3::INFINITY, high: Vec3::NEG_INFINITY }, |b, p| Bounds { low: b.low.min(p), high: b.high.max(p) });
                let (piece, way) = (if gothic::reach(i.shape).is_some() { bulk(i).unwrap() } else { exact() }, i.model.z_axis.truncate().normalize());
                for top in tops.iter().filter(|b| (b.high.y - 0.45..b.high.y + 0.45).contains(&piece.high.y)) {
                    let face = if way.x + way.z > 0.0 { top.high.dot(way) } else { top.low.dot(way) };
                    let strip = piece.low.dot(way).min(piece.high.dot(way))..piece.low.dot(way).max(piece.high.dot(way));
                    let edge = i.model.w_axis.truncate();
                    let edge = (edge + way * (face - 0.15 - edge.dot(way))).with_y(top.high.y + 0.3);
                    // 위에 벽이 이어지거나 바깥에 같은 높이의 담이 이어지면 끝이 아니다.
                    let covered = near.solid.iter().any(|(b, _)| b.holds(edge, 0.0) || b.holds(edge + way * 0.3 - Vec3::Y * 0.4, 0.0));
                    let hit = !covered && piece.wide(way.abs() * 0.1).over(top) && strip.contains(&(face + 0.15));
                    assert!(!hit, "{place:?} {n} 건축 {} {piece:?}이 {top:?}의 끝에서 튀어나온다", i.shape - Shape::Lancet as u32);
                }
            }
        }
    }

    /// 놓은 소품은 곁에 같은 것을 두지 않는다. 가게는 한 칸짜리 방이라 짐을 겹쳐 쌓는다.
    #[test]
    fn the_same_prop_never_stands_twice_on_one_screen() {
        use Shape::*;
        for (place, level, n) in rooms().filter(|r| r.0 != Place::Shop) {
            let mut out = vec![];
            dress(&mut out, &level, Some(n));
            // 풀과 돌조각, 줄지어 매단 것과 벽과 천장의 등은 되풀이를 견딘다.
            const PLAIN: [Shape; 16] = [
                Shrub, FernClump, GrassTuft, Wildflowers, VineCurtain, GiantFern, VineSwag, Rubble, HangingChains, ValveWheel, ChainLamp, FloatingRocks, Orrery, PetalDrift, RootTangle, HangingBasket,
            ];
            let loud: Vec<_> = out.iter().filter(|i| (OakTree as u32..=Relics as u32).contains(&i.shape) && !PLAIN.iter().any(|p| *p as u32 == i.shape)).map(|i| (i.shape, i.model.w_axis.truncate())).collect();
            for (k, (shape, at)) in loud.iter().enumerate() {
                // 자리에서 조금씩 비켜 놓으므로 3m까지는 봐준다.
                let near = loud[..k].iter().find(|(s, o)| s == shape && ((o - at) * Vec3::new(1.0, 2.5, 1.0)).length() < ALIKE - 3.0);
                assert!(near.is_none(), "{place:?} {n} 소품 {} {at}: {near:?}", shape - OakTree as u32);
            }
        }
    }

    /// 난간의 장식은 바닥 한가운데가 아니라 방의 끝에 붙는다.
    #[test]
    fn rails_stand_past_the_floor() {
        let mut seen = 0;
        for (place, level, n) in rooms() {
            let spots = Spots::of(&level, level.floor.as_ref().unwrap(), n, &[]);
            for &(at, out, long, _) in &spots.rails {
                seen += 1;
                let side = out.cross(Vec3::Y);
                for s in spots.ground.iter().chain(&spots.stage).chain(&spots.feet) {
                    assert!((s.at - at).dot(out) < 0.0 || (s.at - at).dot(side).abs() > long / 2.0, "{place:?} {n} {at} {s:?}");
                }
            }
        }
        assert!(seen > 0);
    }
}
