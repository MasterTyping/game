//! 방을 성 안으로 닫는 껍데기와 그 안의 빛. 벽을 천장까지 잇고, 창과 벽기둥과 둥근 천장을 얹고, 달과 촛불이 비추는 쪽을 정한다.
//!
//! 껍데기는 안쪽에서만 보인다(`shapes::SHELL`). 바깥이나 위에서 보는 화면은 벽과 천장을 그대로 지나쳐 본다. 부딪힘은 없다.
//! 방마다의 모양은 층마다 한 파일에 적는다. 길이는 방의 서쪽 끝(`Deep`이면 북쪽 끝)에서 잰다.

mod clock;
mod crystal;
mod garden;
mod heart;
mod hub;
mod ramparts;
mod roof;
mod shops;
mod throne;

use glam::{Quat, Vec2, Vec3, Vec4};
use sim::castle::{Floor, Place};
use sim::level::{Block, Level, Look};
use std::f32::consts::{FRAC_PI_2, TAU};

use crate::dressing::gothic::{self, grid};
use crate::dressing::{self, Bounds, bounds};
use crate::models::{hex, instance, theme};
use crate::render::{BRICK, GLAZED, GLOW, Instance, PLAIN, SKY, STONE};
use crate::shapes::Shape::{self, *};
use crate::weather::{self, Weather};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Vault,
    /// 군데군데 판이 빠진 천장.
    Broken,
    /// 갈비뼈만 남은 천장.
    Ribs,
    Open,
}

/// 천장의 높이가 같은 한 토막.
#[derive(Clone, Copy, Debug)]
pub struct Section {
    pub from: f32,
    pub to: f32,
    /// 홍예가 벽에서 시작하는 높이와 꼭대기.
    pub spring: f32,
    pub crown: f32,
    /// 방을 가로질러 나란한 천장의 수.
    pub rows: u8,
    pub kind: Kind,
    /// 북쪽과 남쪽 벽을 안쪽으로 당기는 거리. 방의 한 토막만 좁을 때 쓴다(`Plan::Long`만).
    pub inset: [f32; 2],
}

const fn section(from: f32, to: f32, spring: f32, crown: f32, rows: u8, kind: Kind) -> Section {
    Section { from, to, spring, crown, rows, kind, inset: [0.0; 2] }
}

impl Section {
    #[allow(dead_code, reason = "좁은 토막이 있는 방의 표가 쓴다")]
    const fn narrow(self, north: f32, south: f32) -> Self {
        Section { inset: [north, south], ..self }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Plan {
    /// 칸이 동서로 이어진다.
    Long,
    /// 칸이 남북으로 이어진다.
    Deep,
    /// `center`는 보스 무대의 가운데(없으면 방의 서쪽 끝)에서 잰다.
    Round { center: Vec3, radius: f32, sides: u32 },
}

/// 달빛이 드는 곳.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Moon {
    North,
    East,
    /// 천장의 둥근 구멍. `at`은 `Plan::Round`의 `center`와 같은 자리에서 잰 x와 z다.
    Oculus { at: Vec2, radius: f32 },
    Dark,
    /// 뚫린 하늘에서 창살 없이 고루 든다.
    #[allow(dead_code, reason = "지붕이 없는 방의 표가 쓴다")]
    Open,
}

#[derive(Clone, Copy, Debug)]
pub struct Hall {
    pub plan: Plan,
    pub sections: &'static [Section],
    /// 칸의 길이. 벽을 나누는 `gothic`의 간격과 같아야 창과 천장이 맞는다.
    pub step: f32,
    /// 벽을 바깥으로 더 물리는 거리: 서, 동, 북, 남.
    pub out: [f32; 4],
    /// 벽을 세우지 않는 쪽.
    pub bare: [bool; 4],
    pub moon: Moon,
    /// 달빛의 세기에 곱하는 값. 바닥이 넓게 드러난 방에서는 줄여야 돌이 하얗게 타지 않는다.
    pub shine: f32,
    /// 고루 비추는 빛에 곱하는 값. 날씨가 있는 층에서 지붕 밑의 방만 줄이고, 1보다 작으면 바닥도 말랐다.
    pub dim: f32,
    /// 하늘이 막힌 정도. 1이면 바깥이 보이지 않는다.
    pub shut: f32,
    /// 벽이 내려가는 깊이. 그 밑은 어둠에 잠긴다.
    pub pit: f32,
    /// 샹들리에 사이의 거리. 0이면 없다.
    pub lights: f32,
    /// 바닥에 달빛을 드리우는 창이 있는 토막. 없으면 벽의 첫 칸을 따른다.
    pub lit: Option<usize>,
    /// 낮은 진짜 벽을 무시하고 그 뒤에 껍데기를 세우는 쪽: 서, 동, 북, 남.
    pub over: [bool; 4],
    /// 창에 비친 빛의 세기: 서, 동, 북, 남. 1보다 작으면 맨 위의 창만 내고, 0이면 창과 막힌 홍예를 내지 않는다.
    pub glass: [f32; 4],
}

/// 마지막 토막은 방이 아무리 길어도 끝까지 간다.
const END: f32 = f32::MAX;

const HALL: Hall = Hall { plan: Plan::Long, sections: &[], step: 7.0, out: [0.0; 4], bare: [false; 4], moon: Moon::North, shine: 1.0, dim: 1.0, shut: 1.0, pit: -4.0, lights: 28.0, lit: None, over: [false; 4], glass: [1.0, 1.0, 1.0, 0.35] };

/// 셰이더에 넘기는 방의 빛깔.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Mood {
    /// 아래와 위에서 고루 비추는 빛, 달빛, 안개.
    pub low: Vec3,
    pub high: Vec3,
    pub key: Vec3,
    pub mist: Vec3,
    /// 안개의 1m마다의 짙기.
    pub density: f32,
    /// 달이 있는 쪽.
    pub sun: Vec3,
    pub shut: f32,
    /// 하늘이 트인 방에서 먼 것이 하늘빛에 다 잠기는 거리(m). 안개는 그 5분의 1쯤에서 시작한다.
    pub far: f32,
    /// 날씨표를 따르는 층의 날씨와, 지금 번개가 비추는 밝기.
    pub weather: Option<&'static Weather>,
    pub flash: f32,
    /// 이 위로는 어두워진다.
    pub spring: f32,
    pub pit: f32,
    pub wet: f32,
    /// 촛불이 흔들리는 폭.
    pub flicker: f32,
    /// 달빛이 드는 창. 셰이더의 `Scene::panes`와 같다.
    pub window: [Vec4; 2],
    /// 창이 난 벽의 처음과 끝. 그 밖에는 달빛이 들지 않는다.
    pub ends: Vec2,
    pub kind: u32,
}

impl Mood {
    /// 층이 아닌 곳과 시작 화면의 빛.
    pub const OPEN: Mood = Mood {
        low: Vec3::new(0.19, 0.20, 0.28),
        high: Vec3::new(0.29, 0.37, 0.50),
        key: Vec3::splat(0.62),
        mist: Vec3::ZERO,
        density: 0.0,
        sun: Vec3::new(0.42, 0.80, 0.43),
        shut: 0.0,
        far: 320.0,
        weather: None,
        flash: 0.0,
        spring: 1000.0,
        pit: -1000.0,
        wet: 0.0,
        flicker: 0.08,
        window: [Vec4::ZERO; 2],
        ends: Vec2::ZERO,
        kind: 0,
    };

    /// `time`(초)의 빛. 화면을 차분하게 두면 촛불이 흔들리지 않고 번개도 치지 않는다.
    /// `still`이면 메뉴가 열려 시각이 멈춘 것이라, 번쩍이던 순간에 굳지 않게 번개만 끈다.
    pub fn at(self, time: f32, calm: bool, still: bool) -> Mood {
        if calm {
            return Mood { flicker: 0.0, ..self };
        }
        let flash = self.weather.filter(|_| !still).map_or(0.0, |w| w.flash(time));
        let bolt = Vec3::new(0.62, 0.74, 1.0) * flash;
        Mood { flash, low: self.low + bolt * 0.35, high: self.high + bolt * 0.80, mist: self.mist + bolt * 0.22, ..self }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Lamp {
    pub at: Vec3,
    pub radius: f32,
    /// 세기를 곱한 빛깔.
    pub color: Vec3,
    pub seed: f32,
}

/// 층의 빛깔: 아래, 위, 달, 안개, 안개의 짙기, 바닥의 물기.
#[derive(PartialEq, Debug)]
pub struct Tone {
    pub low: [f32; 3],
    pub high: [f32; 3],
    pub key: [f32; 3],
    pub mist: [f32; 3],
    pub density: f32,
    pub wet: f32,
}

fn tone(place: Place) -> &'static Tone {
    match place {
        Place::Hub | Place::Shop => &Tone { low: [0.076, 0.085, 0.112], high: [0.190, 0.218, 0.285], key: [1.45, 1.80, 2.60], mist: [0.036, 0.050, 0.080], density: 0.008, wet: 0.5 },
        Place::Garden | Place::Rooms => &Tone { low: [0.062, 0.074, 0.082], high: [0.150, 0.178, 0.198], key: [1.45, 1.90, 2.30], mist: [0.036, 0.052, 0.060], density: 0.009, wet: 0.4 },
        Place::Roof | Place::Well | Place::Belfry | Place::Keep | Place::Steeple | Place::Summit => unreachable!("날씨표를 따른다"),
        Place::Clock => &Tone { low: [0.064, 0.071, 0.092], high: [0.145, 0.165, 0.215], key: [1.45, 1.80, 2.60], mist: [0.036, 0.050, 0.080], density: 0.009, wet: 0.35 },
        // 새 3층에서는 무대만 이 표를 쓴다.
        Place::Crystal | Place::Glass => &Tone { low: [0.058, 0.078, 0.086], high: [0.150, 0.203, 0.225], key: [1.25, 1.95, 2.10], mist: [0.030, 0.054, 0.062], density: 0.009, wet: 0.5 },
        Place::Heart => &Tone { low: [0.068, 0.064, 0.096], high: [0.155, 0.146, 0.225], key: [1.30, 1.28, 1.95], mist: [0.043, 0.041, 0.078], density: 0.009, wet: 0.4 },
        Place::Throne => &Tone { low: [0.070, 0.065, 0.080], high: [0.155, 0.150, 0.185], key: [1.25, 1.35, 1.80], mist: [0.088, 0.070, 0.110], density: 0.009, wet: 0.35 },
    }
}

/// 촛불의 빛깔.
pub fn candle(floor: &Floor) -> u32 {
    if floor.place == Place::Shop { crate::shops::flame(floor.keep) } else { gothic::style(floor.place).lamp }
}

/// 층의 방마다의 모양. 순서는 층의 `SPANS`와 같다.
fn halls(floor: &Floor) -> &'static [Hall] {
    match floor.place {
        Place::Hub => &hub::HUB,
        Place::Shop => shops::of(floor.keep),
        Place::Garden => &garden::HALLS,
        Place::Rooms => &garden::ROOMS,
        Place::Roof => &roof::HALLS,
        Place::Well => &roof::WELL,
        Place::Belfry => &roof::BELFRY,
        Place::Glass => &roof::GLASS,
        Place::Keep => &roof::KEEP,
        Place::Steeple => &roof::STEEPLE,
        Place::Summit => &roof::SUMMIT,
        Place::Clock => &clock::HALLS,
        Place::Crystal => &crystal::HALLS,
        Place::Heart => &heart::HALLS,
        Place::Throne => &throne::HALLS,
    }
}

pub fn of(level: &Level, room: Option<usize>) -> Option<&'static Hall> {
    let (floor, room) = level.floor.as_ref().zip(room)?;
    halls(floor).get(room)
}

/// 방을 두른 울타리의 안쪽 면. 바닥이 울타리까지 닿지 않는 방에서는 `Level::deep`보다 넓다.
pub fn edges(level: &Level, room: usize) -> [Vec2; 2] {
    let [west, east] = level.floor.as_ref().map_or([0.0; 2], |f| f.span(room));
    let long = |b: &&Block| b.half.z < 0.6 && b.half.x > (east - west) / 2.0 && (b.center.x - west.midpoint(east)).abs() < 0.1 && b.half.y > 1.0;
    let [mut north, mut south] = level.deep(room);
    for b in level.blocks.iter().filter(long) {
        if b.center.z < 0.0 {
            north = north.min(b.center.z + b.half.z);
        } else {
            south = south.max(b.center.z - b.half.z);
        }
    }
    [Vec2::new(west, north), Vec2::new(east, south)]
}

/// 판이 울타리의 바깥 면에서 떨어진 거리까지 더한, 방의 끝에서 물러난 거리.
const BACK: f32 = 1.05;
/// 벽이 `pit` 밑으로 더 내려가는 깊이. 셰이더의 `sunken`이 이만큼에 걸쳐 어둠에 묻는다.
const SINK: f32 = 19.0;
/// 무너진 둥근 벽의 쪽마다의 높이.
const CUT: [f32; 16] = [1.0, 0.93, 1.0, 0.6, 0.47, 0.8, 1.0, 1.0, 0.87, 1.0, 0.7, 1.0, 1.0, 0.47, 0.4, 0.73];
/// 둥근 방의 `step`이 이보다 길면 쪽마다 발밑에서 천장 밑까지 오는 큰 창을 하나씩 낸다.
const GREAT: f32 = 15.0;
/// 이보다 높은 벽은 껍데기를 따로 세우지 않고 그 위로만 잇는다.
const REAL: f32 = 6.0;

/// 방의 한쪽 벽. 안에서 마주 볼 때 왼쪽 끝이 `foot`이고 오른쪽으로 뻗는다.
struct Side {
    foot: Vec3,
    /// 방 안쪽.
    way: Vec3,
    long: f32,
    /// 물러난 거리와, 왼쪽과 오른쪽 이웃이 물러난 거리.
    back: f32,
    next: [f32; 2],
    bare: bool,
    over: bool,
    /// `Section::inset`에서 이 벽의 것.
    tuck: Option<usize>,
}

impl Side {
    fn turn(&self) -> Quat {
        Quat::from_rotation_y(self.way.x.atan2(self.way.z))
    }

    /// 왼쪽 끝에서 `x`, 높이 `y`, 벽 너머로 `back`.
    fn at(&self, x: f32, y: f32, back: f32) -> Vec3 {
        (self.foot + self.turn() * Vec3::X * x - self.way * back).with_y(y)
    }
}

/// 벽 하나의 한 칸.
struct Bay<'a> {
    from: f32,
    to: f32,
    /// 창이 서는 자리.
    middle: f32,
    /// 이미 서 있는 높은 벽의 윗면.
    real: Option<f32>,
    back: f32,
    section: &'a Section,
}

/// 서, 동, 북, 남.
fn sides(hall: &Hall, [low, high]: [Vec2; 2]) -> [Side; 4] {
    let back = hall.out.map(|out| BACK + out);
    let v = |x: f32, z: f32| Vec3::new(x, 0.0, z);
    let length = hall.plan == Plan::Long;
    let side = |n: usize, foot, way, long, [left, right]: [usize; 2]| Side { foot, way, long, back: back[n], next: [back[left], back[right]], bare: hall.bare[n], over: hall.over[n], tuck: n.checked_sub(2).filter(|_| length) };
    // 끝 토막이 좁으면 끝벽도 그만큼 짧다.
    let [west, east] = if length { [&hall.sections[0], &hall.sections[hall.sections.len() - 1]].map(|s| s.inset) } else { [[0.0; 2]; 2] };
    [
        side(0, v(low.x, high.y - west[1]), Vec3::X, high.y - low.y - west[0] - west[1], [3, 2]),
        side(1, v(high.x, low.y + east[0]), Vec3::NEG_X, high.y - low.y - east[0] - east[1], [2, 3]),
        side(2, v(low.x, low.y), Vec3::Z, high.x - low.x, [0, 1]),
        side(3, v(high.x, high.y), Vec3::NEG_Z, high.x - low.x, [1, 0]),
    ]
}

/// `side`를 칸으로 나눈다. 칸의 금은 `gothic`이 벽에 세우는 기둥과 같은 자리다.
fn bays<'a>(level: &Level, hall: &'a Hall, side: &Side, low: Vec2) -> Vec<Bay<'a>> {
    let [first, step] = grid(side.long, hall.step);
    let count = ((side.long - first * 2.0) / step).round() as u32;
    (0..count)
        .map(|n| {
            let middle = first + (n as f32 + 0.5) * step;
            let from = if n == 0 { -side.next[0] } else { first + n as f32 * step };
            let to = if n + 1 == count { side.long + side.next[1] } else { first + (n + 1) as f32 * step };
            let inside = side.at(middle, 0.0, -0.5);
            let along = if hall.plan == Plan::Deep { inside.z - low.y } else { inside.x - low.x };
            let section = hall.sections.iter().find(|s| (s.from..s.to).contains(&along)).unwrap_or(&hall.sections[hall.sections.len() - 1]);
            let tuck = side.tuck.map_or(0.0, |n| section.inset[n]);
            let past = side.at(middle, 0.0, 0.5 - tuck);
            let over = |b: &&Block| { let b = bounds(b); (b.low.x..b.high.x).contains(&past.x) && (b.low.z..b.high.z).contains(&past.z) };
            let top = level.blocks.iter().filter(|b| matches!(b.look, Look::Prop | Look::Hedge | Look::Low(_))).filter(over).map(|b| bounds(b).high.y).fold(f32::MIN, f32::max);
            let real = (top >= REAL && !side.over).then_some(top);
            Bay { from, to, middle, real, back: if real.is_some() { -tuck } else { side.back - tuck }, section }
        })
        .collect()
}

/// 껍데기의 부재가 차지하는 자리. `assets/dressing/hall.py`와 같다. 판과 천장은 없다.
fn reach(shape: Shape) -> [Vec3; 2] {
    let v = Vec3::new;
    match shape {
        HallBase => [v(-0.67, 0.0, 0.0), v(0.67, 0.9, 0.7)],
        HallShaft => [v(-0.55, 0.0, 0.0), v(0.55, 3.0, 0.53)],
        HallCapital => [v(-0.72, -0.9, 0.0), v(0.72, 0.0, 0.75)],
        HallCorbel => [v(-0.6, -1.4, 0.0), v(0.6, 0.0, 0.6)],
        HallWindow => [v(-2.3, 0.0, 0.0), v(2.3, 9.0, 0.6)],
        HallArcade => [v(-4.0, 0.0, 0.0), v(4.0, 4.0, 0.45)],
        HallTriforium => [v(-4.0, 0.0, 0.0), v(4.0, 3.0, 0.32)],
        HallPendant => [v(-0.7, -6.7, -0.7), v(0.7, -4.5, 0.7)],
        HallGreatChandelier => [v(-1.6, -6.8, -1.6), v(1.6, 0.0, 1.6)],
        _ => unreachable!("{shape:?}은 자리를 재지 않는다"),
    }
}

/// `HallGlass`의 유리: 반폭, 턱, 홍예가 시작하는 높이, 끝.
const GLASS: [f32; 4] = [1.5, 0.9, 6.0, 8.2];
/// 벽의 뾰족창 `Lancet`의 유리와, 위로 되풀이되는 간격.
const LANCET: [f32; 4] = [0.96, 0.35, 3.7, 5.4];
const LANCETS: f32 = 6.5;

/// 한 칸의 창: 첫 턱의 높이, 크기, 위로 되풀이되는 간격과 수.
struct Lights {
    foot: f32,
    size: Vec2,
    storey: f32,
    count: u32,
}

/// `low`에서 `high`까지 `wide`의 벽에 내는 창. 낮으면 없다.
fn lights(low: f32, high: f32, wide: f32) -> Option<Lights> {
    let gap = high - low;
    if gap < 5.0 {
        return None;
    }
    let count = (gap / 18.0).round().max(1.0);
    let storey = gap / count;
    let tall = ((storey - 0.6) / 9.0).min(1.7);
    let wide = ((wide - 1.4) / 4.2).min(1.25).min(tall * 1.2);
    Some(Lights { foot: low + (storey - tall * 9.0) / 2.0, size: Vec2::new(wide, tall), storey, count: count as u32 })
}

/// 껍데기에서 창이 시작하는 높이. 온전히 새로 세운 벽은 막힌 홍예를 먼저 두른다.
fn sill(bay: &Bay) -> f32 {
    match bay.real {
        Some(top) => top + 0.2,
        None if bay.section.spring >= 10.0 => 4.1,
        None => 0.0,
    }
}

/// 사람과 장치가 지나는 자리. 벽과 천장의 부재는 여기에 놓지 않는다.
fn ways(level: &Level, floor: &Floor, room: usize) -> Vec<Bounds> {
    let [low, high] = edges(level, room);
    let mut out = vec![];
    let inside = |b: &Bounds| b.high.x > low.x && b.low.x < high.x && b.high.z > low.y && b.low.z < high.y;
    let stand = |b: Bounds| Bounds { high: b.high + Vec3::Y * 4.0, ..b };
    out.extend(level.blocks.iter().filter(|b| b.half.y > 0.0 && !matches!(b.look, Look::Unseen | Look::Barrier)).map(bounds).filter(|b| inside(b)).map(stand));
    let half = |n: usize| { let b = bounds(&level.blocks[n]); (b.high - b.low) / 2.0 };
    let paths = floor.movers.iter().map(|m| (m.from, m.to, m.block)).chain(floor.sprouts.iter().map(|s| (s.low, s.high, s.block)));
    out.extend(paths.map(|(a, b, n)| stand(Bounds { low: a.min(b), high: a.max(b) }.wide(half(n)))));
    out.extend(floor.winds.iter().map(|w| stand(Bounds { low: w.pos - Vec3::new(w.radius, 0.0, w.radius), high: w.pos + Vec3::new(w.radius, w.height, w.radius) })));
    out.extend(floor.blades.iter().map(|b| Bounds { low: b.from.min(b.to), high: b.from.max(b.to) }.wide(Vec3::splat(b.radius + 0.5))));
    out.extend(floor.drops.iter().map(|d| Bounds { low: d.top.with_y(d.floor), high: d.top }.wide(Vec3::splat(1.6))));
    out.extend(level.hooks.iter().map(|h| Bounds { low: h.pos, high: h.pos }.wide(Vec3::splat(1.5))));
    out.retain(inside);
    out
}

/// 껍데기의 큰 창. 원점은 턱의 가운데이고 폭 4.6, 높이 9에 `size`를 곱한다.
pub fn window(out: &mut Vec<Instance>, at: Vec3, turn: Quat, size: Vec3, stone: Vec3, pane: Vec3) {
    out.push(instance(HallWindow, at, turn, size, stone.extend(1.0), BRICK));
    out.push(Instance { form: GLAZED, ..instance(HallGlass, at, turn, size, pane.extend(1.0), GLOW) });
}

struct Mason<'a> {
    out: &'a mut Vec<Instance>,
    ways: Vec<Bounds>,
    wall: Vec3,
    stone: Vec3,
    panes: [Vec3; 2],
    candle: Vec3,
}

impl Mason<'_> {
    fn put(&mut self, shape: Shape, at: Vec3, turn: Quat, size: Vec3, color: Vec3, material: u32) {
        self.out.push(instance(shape, at, turn, size, color.extend(1.0), material));
    }

    /// `from`에서 `to`까지, `low`에서 `high`까지의 벽.
    fn sheet(&mut self, from: Vec3, to: Vec3, [low, high]: [f32; 2], turn: Quat) {
        if high - low > 0.05 {
            self.put(HallSheet, from.midpoint(to).with_y(low.midpoint(high)), turn, Vec3::new(from.distance(to), high - low, 1.0), self.wall, STONE);
        }
    }

    fn free(&self, shape: Shape, at: Vec3, turn: Quat, size: Vec3) -> bool {
        let [low, high] = reach(shape).map(|p| p * size);
        let corners = [low, high, low.with_x(high.x), high.with_x(low.x)].map(|p| at + turn * p);
        let body = Bounds { low: corners.into_iter().reduce(Vec3::min).unwrap(), high: corners.into_iter().reduce(Vec3::max).unwrap() };
        !self.ways.iter().any(|w| w.over(&body) && w.high.y > body.low.y && w.low.y < body.high.y)
    }

    /// 돌 부재. 사람이 다니는 자리면 놓지 않는다.
    fn stone(&mut self, shape: Shape, at: Vec3, turn: Quat, size: Vec3) -> bool {
        let free = self.free(shape, at, turn, size);
        if free {
            self.put(shape, at, turn, size, self.stone, BRICK);
        }
        free
    }

    /// `at`(벽의 `low` 높이)에 선 창들.
    fn windows(&mut self, at: Vec3, turn: Quat, lights: &Lights, tint: f32) {
        // 등진 벽은 좀처럼 보이지 않아 맨 위의 창만 낸다.
        for n in if tint < 1.0 { lights.count - 1 } else { 0 }..lights.count {
            let (at, size) = (at.with_y(lights.foot + n as f32 * lights.storey), lights.size.extend(1.0));
            if self.free(HallWindow, at, turn, size) {
                window(self.out, at, turn, size, self.stone, self.panes[n as usize % 2] * tint);
            }
        }
    }

    /// 벽에 붙은 다발기둥. `hung`이면 까치발에 얹혀 허공에서 시작한다.
    fn shaft(&mut self, foot: Vec3, turn: Quat, spring: f32, hung: bool, size: Vec3) {
        let tall = spring - foot.y;
        // 매끈한 기둥은 늘여도 티가 나지 않아, 길게 이어 수를 아낀다.
        let count = (tall / 9.0).ceil();
        self.stone(if hung { HallCorbel } else { HallBase }, foot, turn, size);
        for n in 0..count as u32 {
            self.stone(HallShaft, foot + Vec3::Y * n as f32 * tall / count, turn, size * Vec3::new(1.0, tall / count / 3.0, 1.0));
        }
        self.stone(HallCapital, foot.with_y(spring), turn, size);
    }

    /// 벽 하나: 판, 막힌 홍예와 창, 기둥, 천장이 벽에 닿는 뾰족한 자리.
    fn wall(&mut self, hall: &Hall, side: &Side, bays: &[Bay], ends: bool, tint: f32) {
        let turn = side.turn();
        for (n, bay) in bays.iter().enumerate() {
            let Section { spring, crown, rows, kind, .. } = *bay.section;
            self.sheet(side.at(bay.from, 0.0, bay.back), side.at(bay.to, 0.0, bay.back), [bay.real.unwrap_or(hall.pit - SINK), spring], turn);
            let (low, wide) = (sill(bay), bays[0].middle * 2.0 - 2.0);
            let at = |y: f32| side.at(bay.middle, y, bay.back);
            if tint > 0.0 && bay.real.is_none() && low > 0.0 {
                self.stone(HallArcade, at(0.0), turn, Vec3::new(wide / 8.0, 1.0, 1.0));
            }
            if tint == 0.0 {
            } else if let Some(lights) = lights(low, spring, wide) {
                self.windows(at(0.0), turn, &lights, tint);
            } else if spring - low > 3.0 {
                self.stone(HallTriforium, at(low + 0.1), turn, Vec3::new(wide / 8.0, (spring - low - 0.3) / 3.0, 1.0));
            }
            // 끝벽은 칸이 아니라 천장의 줄을 따라 닫힌다.
            if !ends && matches!(kind, Kind::Vault | Kind::Broken) {
                let middle = side.at(bay.from.midpoint(bay.to), spring, bay.back - 0.02);
                self.put(HallLunette, middle, turn, Vec3::new((bay.to - bay.from) / 8.0, (crown - spring) / 4.5, 1.0), self.wall, STONE);
            } else if ends && n == 0 && matches!(kind, Kind::Vault | Kind::Broken) {
                let (from, to) = (bays[0].from, bays[bays.len() - 1].to);
                let row = (to - from) / rows as f32;
                for k in 0..rows {
                    self.put(HallLunette, side.at(from + (k as f32 + 0.5) * row, spring, bay.back - 0.02), turn, Vec3::new(row / 8.0, (crown - spring) / 4.5, 1.0), self.wall, STONE);
                }
            }
            let Some(next) = bays.get(n + 1) else { continue };
            // 물러난 정도가 다른 칸 사이는 옆면으로 잇는다. 물러난 쪽에서 보인다.
            if bay.back != next.back {
                let (a, b) = (side.at(bay.to, 0.0, bay.back), side.at(bay.to, 0.0, next.back));
                let way = if bay.back > next.back { -FRAC_PI_2 } else { FRAC_PI_2 };
                // 홍예의 위까지 닿아야 좁은 토막의 천장 옆이 비지 않는다.
                let top = spring.max(next.section.spring).max(crown.min(next.section.crown));
                self.sheet(a, b, [hall.pit - SINK, top], turn * Quat::from_rotation_y(way));
            }
            let (spring, top) = (spring.min(next.section.spring), bay.real.into_iter().chain(next.real).reduce(f32::max));
            match top {
                Some(top) => {
                    let foot = (spring - 3.0).max(top + 1.5);
                    if spring - foot > 1.5 {
                        self.shaft(side.at(bay.to, foot, bay.back.min(next.back)), turn, spring, true, Vec3::ONE);
                    }
                }
                None => self.shaft(side.at(bay.to, 0.0, bay.back), turn, spring, false, Vec3::ONE),
            }
        }
    }

    /// 천장. `bays`는 방의 긴 쪽을 따라간 벽의 칸이고, `far`는 마주 보는 벽의 칸을 같은 차례로 늘어놓은 것이다.
    fn roof(&mut self, hall: &Hall, side: &Side, wide: f32, bays: &[Bay], far: &[Bay]) {
        let turn = side.turn();
        let mut last = f32::MIN;
        for (n, (bay, other)) in bays.iter().zip(far).enumerate() {
            let Section { spring, crown, rows, kind, .. } = *bay.section;
            let (from, to) = (-bay.back, wide + other.back);
            let (row, long) = ((to - from) / rows as f32, bay.to - bay.from);
            let size = Vec3::new(long / 8.0, (crown - spring) / 4.5, row / 12.0);
            let at = |x: f32, k: f32| side.at(x, crown, -(from + k * row));
            for k in 0..rows {
                let at = at(bay.from.midpoint(bay.to), k as f32 + 0.5);
                match kind {
                    Kind::Open => {}
                    Kind::Broken if n % 5 == 4 => {}
                    // 판과 갈비뼈가 한 모형이라 판의 빛깔을 1.8분의 1로 구워 두었다.
                    Kind::Broken if n % 3 == 2 => self.put(HallBroken, at, turn, size, self.wall * 1.8, STONE),
                    _ => {
                        self.put(HallRibs, at, turn, size, self.stone, BRICK);
                        if kind != Kind::Ribs {
                            self.put(HallWeb, at, turn, size, self.wall, STONE);
                        }
                    }
                }
            }
            let Some(next) = bays.get(n + 1) else { continue };
            if kind != Kind::Open && next.section.crown == crown {
                for k in 1..rows {
                    self.stone(HallPendant, at(bay.to, k as f32), turn, Vec3::new(1.0, size.y, 1.0));
                }
            }
            // 높이가 바뀌는 자리의 위쪽은 높은 토막에서만 보인다.
            if next.section.crown != crown {
                // 두 토막 가운데 넓은 쪽만큼 막는다.
                let (a, b) = (side.at(bay.to, 0.0, -from.min(-next.back)), side.at(bay.to, 0.0, -to.max(wide + far[n + 1].back)));
                let way = if next.section.crown > crown { FRAC_PI_2 } else { -FRAC_PI_2 };
                self.sheet(a, b, [crown.min(next.section.crown), crown.max(next.section.crown)], turn * Quat::from_rotation_y(way));
                // 낮은 토막의 홍예와 그 꼭대기 사이의 모서리도 막는다.
                let (low, back, wide) = if next.section.crown > crown { (bay.section, from, to - from) } else { (next.section, -next.back, wide + far[n + 1].back + next.back) };
                if low.kind != Kind::Open {
                    let row = wide / low.rows as f32;
                    for k in 0..low.rows {
                        self.put(HallSpandrel, side.at(bay.to, low.spring, -(back + (k as f32 + 0.5) * row)), turn * Quat::from_rotation_y(way), Vec3::new(row / 8.0, (low.crown - low.spring) / 4.5, 1.0), self.wall, STONE);
                    }
                }
            }
            // 샹들리에는 줄마다 한가운데에 건다. 뚫린 천장에는 걸 데가 없다.
            let whole = match kind {
                Kind::Vault | Kind::Ribs => true,
                Kind::Broken => n % 5 != 4 && n % 3 != 2,
                Kind::Open => false,
            };
            if hall.lights > 0.0 && whole && bay.middle - last >= hall.lights {
                let mut hung = false;
                for k in 0..rows {
                    hung |= self.chandelier(at(bay.from.midpoint(bay.to), k as f32 + 0.5), turn);
                }
                if hung {
                    last = bay.middle;
                }
            }
        }
    }

    fn chandelier(&mut self, at: Vec3, turn: Quat) -> bool {
        let free = self.free(HallGreatChandelier, at, turn, Vec3::ONE);
        if free {
            self.put(HallGreatChandelier, at, turn, Vec3::ONE, Vec3::ONE, PLAIN);
            gothic::flames(self.out, HallGreatFlames, at, turn, Vec3::ONE, self.candle);
        }
        free
    }

    /// 둥근 방. 벽을 `sides`쪽으로 두르고 갈비뼈가 가운데의 하늘로 모인다.
    fn round(&mut self, hall: &Hall, center: Vec3, radius: f32, count: u32) {
        let Section { spring, crown, kind, .. } = hall.sections[0];
        let wide = 2.0 * radius * (TAU / count as f32 / 2.0).tan();
        for n in 0..count {
            let turn = Quat::from_rotation_y(n as f32 * TAU / count as f32);
            let at = |x: f32, y: f32| (center + turn * Vec3::new(x, 0.0, -radius)).with_y(y);
            let top = if kind == Kind::Broken { spring * CUT[n as usize % CUT.len()] } else { spring };
            self.sheet(at(-wide / 2.0, 0.0), at(wide / 2.0, 0.0), [hall.pit - SINK, top], turn);
            let across = (wide / hall.step.max(9.0)).round().max(1.0);
            // 지름 46m의 장미창은 그만큼 높은 벽에만 걸린다. 심장의 보스방처럼 낮은 벽은 큰 창만 낸다.
            let roses = hall.step >= GREAT && top >= 45.0;
            if roses && n % 8 == 0 {
                // 세 곳에는 큰 장미창을 내어, 어느 쪽을 보아도 눈이 머물 데가 하나 있다. 양옆의 벽까지 걸치므로 그만큼 앞에 선다.
                let rose = at(0.0, 21.0) + turn * Vec3::Z * 3.6;
                self.put(Cylinder, rose - turn * Vec3::Z * 1.05, turn * Quat::from_rotation_x(FRAC_PI_2), Vec3::new(45.0, 2.0, 45.0), self.wall, STONE);
                self.put(Rose, rose, turn, Vec3::splat(10.0), self.stone, BRICK);
                self.put(RoseGlass, rose, turn, Vec3::splat(10.0), Vec3::splat(0.95), GLOW);
            } else if roses && matches!(n % 8, 1 | 7) {
                // 장미창의 테가 걸치는 자리라 비운다.
            } else if hall.step >= GREAT {
                // 층층이 되풀이한 작은 창은 멀리서 물방울무늬로 보인다.
                let size = Vec3::new(wide * 0.6 / 4.2, (top + 1.0) / 9.0, 2.5);
                if self.stone(HallWindow, at(0.0, -5.0), turn, size) {
                    self.out.push(Instance { form: GLAZED, ..instance(HallGlass, at(0.0, -5.0), turn, size, (self.panes[0] * 1.4).extend(1.0), GLOW) });
                }
            } else if let Some(lights) = lights(4.1, top, wide / across) {
                for k in 0..across as u32 {
                    self.windows(at(((k as f32 + 0.5) / across - 0.5) * wide, 0.0), turn, &lights, 1.0);
                }
            }
            if !matches!(kind, Kind::Open | Kind::Broken) {
                let corner = turn * Quat::from_rotation_y(TAU / count as f32 / 2.0);
                let far = radius / (TAU / count as f32 / 2.0).cos();
                self.put(HallRing, center.with_y(crown), corner, Vec3::new(3.0, (crown - spring) / 6.0, far / 6.0), self.stone, BRICK);
                // 갈비뼈의 발을 받친다.
                self.shaft((center - corner * Vec3::Z * far).with_y(hall.pit), corner, spring, false, Vec3::new(3.0, 1.0, 2.5));
            }
        }
    }
}

/// 둥근 방과 둥근 구멍의 자리를 재는 곳.
fn origin(level: &Level, room: usize) -> Vec3 {
    let Some(floor) = &level.floor else { return Vec3::ZERO };
    // `stage.center`는 보스의 단계마다 옮겨 가므로 첫 무대를 잰다.
    floor.stage.field(0).map(|f| f.mid).or(floor.stage.center).filter(|c| floor.room(*c) == room).unwrap_or(Vec3::X * floor.span(room)[0])
}

/// 껍데기에 가려 보이지 않을 것. 벽 너머의 탑과 지붕이다.
pub fn hides(level: &Level, room: usize, hall: &Hall) -> impl Fn(&Instance) -> bool + use<> {
    let [low, high] = edges(level, room);
    let (out, bare, plan, center) = (hall.out, hall.bare, hall.plan, origin(level, room));
    let shut = hall.shut >= 1.0;
    move |i| {
        let at = i.model.w_axis.truncate();
        if !shut || i.material == SKY {
            return false;
        }
        if let Plan::Round { center: by, radius, .. } = plan {
            return (at - center - by).with_y(0.0).length() > radius + 1.0;
        }
        // 울타리의 바깥 면에 붙은 것까지는 남긴다.
        [low.x - at.x, at.x - high.x, low.y - at.z, at.z - high.y].into_iter().enumerate().any(|(n, past)| !bare[n] && past > BACK + out[n] + 0.4)
    }
}

pub fn build(out: &mut Vec<Instance>, level: &Level, room: usize, hall: &Hall) {
    let Some(floor) = &level.floor else { return };
    let style = gothic::style(floor.place);
    let mut mason = Mason {
        ways: ways(level, floor, room),
        out,
        wall: hex(theme(floor.place).wall.1),
        stone: hex(style.stone),
        panes: style.panes.map(hex),
        candle: hex(candle(floor)),
    };
    if let Plan::Round { center, radius, sides } = hall.plan {
        mason.round(hall, origin(level, room) + center, radius, sides);
        return;
    }
    let around = edges(level, room);
    let sides = sides(hall, around);
    let cut = sides.each_ref().map(|s| bays(level, hall, s, around[0]));
    let long = hall.plan == Plan::Long;
    for (n, side) in sides.iter().enumerate().filter(|(_, s)| !s.bare) {
        mason.wall(hall, side, &cut[n], (n < 2) == long, hall.glass[n]);
    }
    // 천장은 서쪽에서 동쪽으로, 또는 북쪽에서 남쪽으로 잇는다.
    let (near, far) = if long { (2, 3) } else { (1, 0) };
    let mut cut = cut;
    cut[far].reverse();
    mason.roof(hall, &sides[near], if long { around[1].y - around[0].y } else { around[1].x - around[0].x }, &cut[near], &cut[far]);
    // 껍데기 쪽의 바닥에는 촛대를 세운다. 벽에 단 등은 벽이 사라질 때 허공에 남는다.
    let candle = mason.candle;
    let mut last: Vec<Vec3> = vec![];
    for at in dressing::margins(level, room, out) {
        let side = [at.x - around[0].x, around[1].x - at.x, at.z - around[0].y, around[1].y - at.z].into_iter().enumerate().min_by(|a, b| a.1.total_cmp(&b.1)).map_or(0, |s| s.0);
        let shell = !hall.bare[side] && !hall.over[side] && cut[side].iter().all(|b| b.real.is_none());
        // 저장하는 곳에서는 이야기를 나누는 얼굴을 촛대가 가린다.
        let talk = floor.camps.iter().any(|c| c.distance(at) < 5.0);
        if shell && !talk && last.iter().all(|l| l.distance(at) > hall.step * 2.0) {
            last.push(at);
            gothic::candelabrum(out, at, Quat::IDENTITY, candle);
        }
    }
}

pub fn mood(level: &Level, room: Option<usize>) -> Mood {
    let Some(((floor, room), hall)) = level.floor.as_ref().zip(room).zip(of(level, room)) else { return Mood::OPEN };
    shine(level, floor, room, hall)
}

/// 방의 날씨표. 새 3층의 무대는 옛 온실의 것을 그대로 옮겨 와 날씨를 따르지 않는다.
pub fn sky(floor: &Floor, room: usize) -> Option<&'static Weather> {
    weather::of(floor.place).filter(|_| floor.place != Place::Glass || room != sim::glass::STAGE)
}

fn shine(level: &Level, floor: &Floor, room: usize, hall: &Hall) -> Mood {
    // 서리와 그믐의 가게에는 제 층의 빛이 든다.
    let weather = sky(floor, room);
    let tone = weather.map_or_else(|| tone(if matches!(floor.keep, Place::Crystal | Place::Heart) { floor.keep } else { floor.place }), |w| &w.tone);
    let [low, _] = edges(level, room);
    let spring = hall.sections.iter().map(|s| s.spring).fold(0.0, f32::max);
    let sides = sides(hall, edges(level, room));
    let mut key = Vec3::from(tone.key) * hall.shine;
    let mut ends = Vec2::ZERO;
    let (sun, kind, window) = match hall.moon {
        Moon::North | Moon::East => {
            let side = &sides[if hall.moon == Moon::North { 2 } else { 1 }];
            let bays = bays(level, hall, side, low);
            let lit: Vec<&Bay> = bays.iter().filter(|b| hall.lit.is_some_and(|n| std::ptr::eq(b.section, &hall.sections[n]))).collect();
            let pool = if lit.is_empty() { bays.iter().collect() } else { lit };
            let real = pool.iter().filter(|b| b.real.is_some()).count() * 2 >= pool.len();
            let bay = pool.iter().find(|b| b.real.is_some() == real).expect("벽에는 칸이 있다");
            // 진짜 벽의 창은 `gothic`의 간격을 따른다.
            let [first, step] = grid(side.long, if real { gothic::style(floor.place).step } else { hall.step });
            let plane = side.at(0.0, 0.0, bay.back);
            let from = side.at(first, 0.0, 0.0);
            let (plane, from) = if hall.moon == Moon::North { (plane.z, from.x) } else { (plane.x, from.z) };
            ends = Vec2::new(from, from + side.long - first * 2.0);
            let glass = |[half, sill, spring, tip]: [f32; 4], foot: f32, size: Vec2, storey: f32| [Vec4::new(plane, from, step, half * size.x), Vec4::new(foot + sill * size.y, foot + spring * size.y, foot + tip * size.y, storey)];
            let window = match lights(sill(bay), bay.section.spring, step).filter(|_| !real) {
                Some(l) => glass(GLASS, l.foot, l.size, if l.count > 1 { l.storey } else { 0.0 }),
                None => glass(LANCET, 0.0, Vec2::ONE, LANCETS),
            };
            if hall.moon == Moon::North { (Vec3::new(0.30, 0.62, -0.72), 1, window) } else { (Vec3::new(0.72, 0.62, 0.30), 3, window) }
        }
        Moon::Oculus { at, radius } => {
            let center = origin(level, room);
            let crown = hall.sections.iter().map(|s| s.crown).fold(0.0, f32::max);
            (Vec3::new(0.42, 0.80, 0.43), 2, [Vec4::new(center.x + at.x, center.z + at.y, crown, radius), Vec4::ZERO])
        }
        Moon::Open => (weather.map_or(Vec3::new(0.42, 0.80, 0.43), |w| w.sun.into()), 0, [Vec4::ZERO; 2]),
        Moon::Dark => {
            // 창이 없으면 달빛도 거의 들지 않는다.
            key *= 0.3;
            (Vec3::new(0.42, 0.80, 0.43), 0, [Vec4::ZERO; 2])
        }
    };
    // 보스 무대의 젖은 바닥은 붉은 예고를 흐린다.
    let arena = floor.boss.as_ref().is_some_and(|b| floor.room(b.home) == room);
    // 팔랑의 무대는 바깥 고리가 무너지면 밑이 허공이라, 밝혀야 높이와 발밑이 보인다.
    // 당목의 무대도 트인 하늘 밑이라, 안개 속에서도 짙은 갈색 몸이 읽히게 밝힌다.
    let lift = if arena && matches!(floor.place, Place::Garden | Place::Belfry) { 1.5 } else { hall.dim };
    Mood {
        low: Vec3::from(tone.low) * lift,
        high: Vec3::from(tone.high) * lift,
        key,
        mist: Vec3::from(tone.mist) * lift,
        density: tone.density,
        sun,
        shut: hall.shut,
        far: weather.map_or(Mood::OPEN.far, |w| w.far),
        weather,
        spring,
        pit: hall.pit,
        wet: if arena || hall.dim < 1.0 { 0.0 } else { tone.wet },
        window,
        ends,
        kind,
        // 번진 볕까지 촛불처럼 떨리지 않게 한다.
        flicker: if hall.dim < 1.0 { 0.0 } else { Mood::OPEN.flicker },
        ..Mood::OPEN
    }
}

/// 배경에 놓인 불들.
pub fn lamps(scenery: &[Instance], tint: Vec3) -> Vec<Lamp> {
    let v = Vec3::new;
    scenery
        .iter()
        .filter_map(|i| {
            // 불꽃의 자리, 닿는 거리, 세기
            let (at, radius, power) = match i.shape {
                s if s == Sconce as u32 => (v(0.0, 0.1, 0.6), 8.0, 3.2),
                s if s == IronCandelabrum as u32 => (v(0.0, 2.0, 0.0), 10.0, 12.0),
                s if s == Candelabra as u32 => (v(0.0, 1.8, 0.0), 7.0, 4.0),
                s if s == Candles as u32 => (v(0.0, 0.6, 0.0), 4.0, 1.6),
                s if s == Brazier as u32 => (v(0.0, 1.3, 0.0), 9.0, 7.0),
                s if s == Chandelier as u32 => (v(0.0, -1.3, 0.0), 12.0, 9.0),
                s if s == HallGreatChandelier as u32 => (v(0.0, -5.0, 0.0), 20.0, 40.0),
                s if s == Tapers as u32 => (v(0.0, 1.5, 0.0), 9.0, 8.0),
                s if s == ChainLamp as u32 => (v(0.0, -1.2, 0.0), 6.0, 3.0),
                s if s == VilLamp as u32 => (crate::roof::FLAME, 9.0, 6.0),
                s if s == KeeAmberGlass as u32 => (crate::keep::AMBER, 17.0, 26.0),
                s if s == SteSconce as u32 => (crate::steeple::WICK, 12.0, 11.0),
                // 석수의 목에서 새는 바람빛과, 뚫린 천장에서 극장으로 내리는 달빛
                s if s == StoneBeast as u32 => (v(0.0, 0.3, 1.2), 9.0, 7.0),
                s if s == Orchestra as u32 => (v(0.0, 33.0, -5.0), 44.0, 420.0),
                // 문으로 든 볕이 마루에 부딪쳐 다락 안으로 번진다.
                s if s == LoftDoor as u32 => (v(0.0, 8.0, -14.0), 62.0, 520.0),
                // 창으로 든 볕이 그물 밑의 마루에서 되비친다.
                s if s == LoftWall2 as u32 => (v(-12.0, -5.5, -12.0), 16.0, 26.0),
                // 우물 마당의 솥불과, 큰 창으로 든 저녁 하늘빛
                s if s == WellTable as u32 => (crate::well::HEARTH, 13.0, 15.0),
                s if s == WellWindow as u32 => (v(0.0, 0.5, -14.0), 17.0, 22.0),
                // 종탑의 살창으로 드는 안개 낀 낮빛
                s if s == PeaLouvre as u32 => (v(0.0, 1.6, 3.4), 25.0, 78.0),
                // 종탑의 가마 입과, 홈통에 고인 쇳물
                s if s == ScaFurnace as u32 => (v(15.2, 9.6, 0.0), 19.0, 26.0),
                s if s == ScaMelt as u32 => (v(0.0, 0.7, 0.0), 7.0, 4.0),
                // 저울 우물의 창으로 드는 안개 낀 낮빛
                s if s == ScaWindow as u32 => (v(-3.0, 1.2, 0.0), 17.0, 26.0),
                // 숙소의 창으로 드는 안개 낀 낮빛과 난로의 불
                s if s == LodWindow as u32 => (v(18.0, 1.0, 0.0), 15.0, 34.0),
                s if s == LodStove as u32 => (v(0.9, 0.7, 0.0), 9.0, 9.0),
                // 거꾸로 선 성의 샹들리에, 모형 성의 서재와 거인의 촛불
                s if s == FlipTree as u32 => (v(0.0, 3.0, 0.0), 12.0, 9.0),
                s if s == StudyBooks as u32 => (v(0.0, 9.5, 0.0), 22.0, 60.0),
                s if s == GiantCandle as u32 => (v(0.0, 14.6, 0.0), 60.0, 420.0),
                _ => return None,
            };
            let tint = match i.shape {
                s if s == StoneBeast as u32 => v(0.30, 0.95, 0.78),
                s if s == Orchestra as u32 => v(0.56, 0.70, 0.95),
                s if s == PeaLouvre as u32 => v(0.66, 0.76, 0.86),
                s if s == LoftDoor as u32 || s == LoftWall2 as u32 || s == WellWindow as u32 => v(1.0, 0.80, 0.58),
                s if s == ScaFurnace as u32 || s == ScaMelt as u32 => v(1.0, 0.50, 0.20),
                s if s == ScaWindow as u32 => v(0.80, 0.80, 0.74),
                s if s == KeeAmberGlass as u32 || s == SteSconce as u32 => v(1.0, 0.56, 0.20),
                s if s == LodWindow as u32 => v(0.80, 0.80, 0.74),
                s if s == LodStove as u32 => v(1.0, 0.50, 0.20),
                _ => tint,
            };
            let at = i.model.transform_point3(at);
            Some(Lamp { at, radius, color: tint * power, seed: (at.x * 1.7 + at.z * 2.9).rem_euclid(TAU) })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shapes::{self, Meshes, ROOF, SHELL};

    #[test]
    fn calm_and_paused_screens_never_flash() {
        let mood = Mood { weather: Some(&crate::weather::STORM), ..Mood::OPEN };
        let bright = |calm, still| (0..2000).map(|n| mood.at(n as f32 * 0.05, calm, still)).filter(|m| m.flash > 0.0 || m.high != mood.high || m.low != mood.low).count();
        assert!(bright(false, false) > 0 && bright(true, false) == 0 && bright(false, true) == 0);
    }

    /// 온전한 천장을 얹은 긴 방.
    const VAULT: Hall = Hall { sections: &[section(0.0, END, 40.0, 48.0, 1, Kind::Vault)], ..HALL };

    /// 층의 모든 방을 `see`에 차례로 보여 준다.
    fn rooms(mut see: impl FnMut(&Level, &Floor, usize, &Hall)) {
        // 옛 층과 가게의 방은 껍데기와 함께 사라진다.
        let old = [Place::Hub, Place::Shop, Place::Garden, Place::Rooms, Place::Clock, Place::Crystal, Place::Heart, Place::Throne].map(Level::of);
        let shops = [Place::Garden, Place::Clock, Place::Crystal, Place::Heart, Place::Throne].map(Level::shop);
        for level in crate::works::FLOORS.map(Level::of).into_iter().chain(old).chain(shops) {
            let floor = level.floor.as_ref().unwrap();
            assert_eq!(halls(floor).len(), floor.visited.len(), "{:?}의 방마다 모양이 있어야 한다", floor.place);
            for (room, hall) in halls(floor).iter().enumerate() {
                see(&level, floor, room, hall);
            }
        }
    }

    /// 토막은 방의 처음부터 끝까지 빈 곳 없이 이어진다.
    #[test]
    fn every_room_has_a_hall_that_covers_it() {
        rooms(|level, floor, room, hall| {
            let [low, high] = edges(level, room);
            let long = if hall.plan == Plan::Deep { high.y - low.y } else { high.x - low.x };
            assert_eq!(hall.sections[0].from, 0.0);
            assert!(hall.sections.windows(2).all(|s| s[0].to == s[1].from), "{:?} {room}", floor.place);
            assert!(hall.sections.last().unwrap().to >= long, "{:?} {room}", floor.place);
            let step = gothic::grid(long, hall.step)[1];
            assert!((6.0..=18.0).contains(&step), "{:?} {room} {step}", floor.place);
        });
    }

    /// 껍데기는 사람과 장치가 지나는 자리를 비켜서고, 벽과 천장에 틈이 없다.
    #[test]
    fn the_shell_keeps_clear_and_closes_the_room() {
        let Meshes { vertices, ranges, .. } = shapes::build();
        let mut wrong = vec![];
        rooms(|level, floor, room, hall| {
            let mut out = vec![];
            build(&mut out, level, room, hall);
            let name = format!("{:?} {room}", floor.place);
            let ways = ways(level, floor, room);
            let mut worst: Option<(f32, String)> = None;
            for i in out.iter().filter(|i| SHELL.contains(&i.shape)) {
                assert!(i.model.determinant() > 0.0, "{name} 뒤집힌 {}", i.shape);
                if [HallSheet, HallLunette, HallSpandrel, HallGlass].map(|s| s as u32).contains(&i.shape) {
                    continue;
                }
                for v in &vertices[ranges[i.shape as usize].start as usize..ranges[i.shape as usize].end as usize] {
                    let p = i.model.transform_point3(v.position);
                    if let Some(w) = ways.iter().find(|w| p.cmpgt(w.low + 0.02).all() && p.cmplt(w.high - 0.02).all()) {
                        let deep = w.high.y - p.y;
                        if worst.as_ref().is_none_or(|w| w.0 < deep) {
                            worst = Some((deep, format!("{name} {} {p} {w:?}", i.shape)));
                        }
                    }
                }
            }
            wrong.extend(worst.map(|w| w.1));
            if matches!(hall.plan, Plan::Round { .. }) {
                return;
            }
            let walls = sides(hall, edges(level, room)).map(|s| (bays(level, hall, &s, edges(level, room)[0]), s));
            // 방의 긴 쪽을 따라 벽과 천장이 비는 자리를 찾는다.
            let [low, high] = edges(level, room);
            let deep = hall.plan == Plan::Deep;
            let side = |i: &Instance| { let z = i.model.z_axis.truncate(); if deep { z.x } else { z.z } };
            let covers = |i: &Instance, x: f32| {
                let (at, half) = (i.model.w_axis.truncate(), i.model.x_axis.truncate().abs() / 2.0 * if ROOF.contains(&i.shape) { 8.0 } else { 1.0 });
                let (at, half) = if deep { (at.z, half.z) } else { (at.x, half.x) };
                (at - x).abs() <= half + 0.01
            };
            let (from, to) = if deep { (low.y, high.y) } else { (low.x, high.x) };
            let mut x = from - 0.5;
            while x < to + 0.5 {
                let section = hall.sections.iter().find(|s| x - from < s.to).unwrap();
                // 북쪽(서쪽) 벽과 남쪽(동쪽) 벽
                for (way, n) in if deep { [(1.0, 0), (-1.0, 1)] } else { [(1.0, 2), (-1.0, 3)] } {
                    // 천장보다 높이 선 벽에는 이을 것이 없다.
                    let (cut, wall) = &walls[n];
                    let along = if way > 0.0 && !deep || way < 0.0 && deep { x - from } else { to - x };
                    let real = cut.iter().any(|b| (b.from..=b.to).contains(&along) && b.real.is_some_and(|top| top + 0.05 >= b.section.spring));
                    let shut = wall.bare || real || out.iter().any(|i| i.shape == HallSheet as u32 && side(i) * way > 0.5 && covers(i, x));
                    if !shut {
                        wrong.push(format!("{name} {x}의 벽이 비었다"));
                    }
                }
                if section.kind == Kind::Vault && !out.iter().any(|i| i.shape == HallWeb as u32 && covers(i, x)) {
                    wrong.push(format!("{name} {x}의 천장이 비었다"));
                }
                x += 1.0;
            }
        });
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    fn made(level: &Level, room: usize, hall: &Hall) -> Vec<Instance> {
        let mut out = vec![];
        build(&mut out, level, room, hall);
        out
    }

    /// `shape`의 자리, 크기, 앞쪽.
    fn parts(out: &[Instance], shape: Shape) -> Vec<[Vec3; 3]> {
        let part = |i: &Instance| { let (size, turn, at) = i.model.to_scale_rotation_translation(); [at, size, turn * Vec3::Z] };
        out.iter().filter(|i| i.shape == shape as u32).map(part).collect()
    }

    /// 좁은 토막과 넓은 토막 사이의 옆과 위가 막힌다.
    #[test]
    fn a_narrow_section_closes_its_sides() {
        const HALL4: Hall = Hall { sections: &[section(0.0, 85.0, 26.0, 34.0, 1, Kind::Vault).narrow(10.0, 9.25), section(85.0, 141.0, 39.0, 48.0, 2, Kind::Vault), section(141.0, END, 26.0, 34.0, 1, Kind::Vault).narrow(10.0, 9.25)], ..HALL };
        let level = Level::of(Place::Clock);
        let [low, high] = edges(&level, 4);
        let sheets = parts(&made(&level, 4, &HALL4), HallSheet);
        for [at, ..] in sheets.iter().filter(|s| s[2].z > 0.9) {
            let great = (85.0..141.0).contains(&(at.x - low.x));
            // 큰 방의 진짜 벽은 칸막이 뒤의 첫 칸에서 비어, 거기는 껍데기가 그 밖에 선다.
            assert!(if great { [-17.0, -17.0 - BACK] } else { [-7.0; 2] }.iter().any(|z| (at.z - z).abs() < 0.01), "{at}");
        }
        // 토막의 금은 칸의 금에 맞춰진다.
        for x in [85.0, 141.0] {
            let step: Vec<_> = sheets.iter().filter(|s| s[2].x.abs() > 0.9 && (s[0].x - low.x - x).abs() < 4.0).collect();
            assert!(step.iter().any(|[at, size, _]| at.z - size.x / 2.0 < -16.99 && (at.z + size.x / 2.0 + 7.0).abs() < 0.01 && at.y + size.y / 2.0 >= 34.0), "{x} {step:?}");
            assert!(step.iter().any(|[at, size, _]| size.x >= high.y - low.y - 0.01 && (at.y - size.y / 2.0 - 34.0).abs() < 0.01 && (at.y + size.y / 2.0 - 48.0).abs() < 0.01), "{x} {step:?}");
        }
        rooms(|_, floor, room, hall| assert!(hall.plan == Plan::Long || hall.sections.iter().all(|s| s.inset == [0.0; 2]), "{:?} {room}", floor.place));
    }

    #[test]
    fn the_lit_section_lights_the_floor() {
        const TWO: Hall = Hall { sections: &[section(0.0, 85.0, 12.0, 20.0, 1, Kind::Vault), section(85.0, END, 60.0, 68.0, 1, Kind::Vault)], over: [true; 4], ..HALL };
        let level = Level::of(Place::Glass);
        let see = |lit| shine(&level, level.floor.as_ref().unwrap(), sim::glass::FLUME, &Hall { lit, ..TWO }).window;
        assert_eq!(see(None), see(Some(0)));
        let l = lights(4.1, 60.0, see(None)[0].z).unwrap();
        assert!((see(Some(1))[1].x - l.foot - GLASS[1] * l.size.y).abs() < 1e-3 && see(Some(1)) != see(None));
        assert_eq!(see(Some(1))[0].truncate().truncate(), see(None)[0].truncate().truncate());
    }

    /// 낮은 진짜 벽 위에 얹지 않고, 그 뒤에서 바닥부터 새로 선다.
    #[test]
    fn a_shell_may_stand_behind_a_low_real_wall() {
        let hall = Hall { over: [false, false, true, false], out: [0.0, 0.0, 4.6, 0.0], ..VAULT };
        let level = Level::of(Place::Glass);
        let [low, _] = edges(&level, sim::glass::STAGE);
        let mut out = vec![];
        build(&mut out, &level, sim::glass::STAGE, &hall);
        let north: Vec<_> = parts(&out, HallSheet).into_iter().filter(|s| s[2].z > 0.9).collect();
        assert!(!north.is_empty());
        for [at, size, _] in north {
            assert!((at.z - low.y + BACK + 4.6).abs() < 0.01 && (at.y - size.y / 2.0 - hall.pit + SINK).abs() < 0.01, "{at} {size}");
        }
        assert!(parts(&out, IronCandelabrum).iter().all(|c| c[0].z > low.y + 1.4 || c[0].y < 1.0));
    }

    /// 보스가 단계를 넘겨 무대가 옮겨 가도 둥근 방은 제자리에 있다.
    #[test]
    fn the_round_hall_stays_when_the_stage_moves() {
        for place in [Place::Throne, Place::Heart] {
            let mut level = Level::of(place);
            let halls = halls(level.floor.as_ref().unwrap());
            let room = halls.len() - 1;
            let see = |level: &Level| (parts(&made(level, room, &halls[room]), HallSheet), mood(level, Some(room)));
            let was = see(&level);
            let floor = level.floor.as_mut().unwrap();
            let last = floor.stage.fields.last().unwrap().mid;
            assert!(floor.stage.field(0).unwrap().mid != last);
            floor.stage.center = Some(last);
            assert_eq!(see(&level), was, "{place:?}");
        }
    }

    /// 무너진 둥근 방은 벽머리가 들쭉날쭉하고 갈비뼈와 기둥이 없다. 온전한 방은 모퉁이마다 기둥이 갈비뼈를 받친다.
    #[test]
    fn a_broken_round_hall_has_no_ribs() {
        const PLAN: Plan = Plan::Round { center: Vec3::ZERO, radius: 46.0, sides: 16 };
        const BROKEN: Hall = Hall { plan: PLAN, sections: &[section(0.0, END, 45.0, 60.0, 1, Kind::Broken)], ..HALL };
        const RIBS: Hall = Hall { plan: PLAN, sections: &[section(0.0, END, 45.0, 60.0, 1, Kind::Ribs)], ..HALL };
        const OPEN: Hall = Hall { plan: PLAN, sections: &[section(0.0, END, 45.0, 60.0, 1, Kind::Open)], ..HALL };
        let level = Level::of(Place::Glass);
        for (hall, ribs) in [(&BROKEN, 0), (&RIBS, 16), (&OPEN, 0)] {
            let out = made(&level, sim::glass::STAGE, hall);
            assert_eq!([HallRing, HallCapital].map(|s| parts(&out, s).len()), [ribs; 2]);
            let tops: Vec<f32> = parts(&out, HallSheet).iter().map(|s| s[0].y + s[1].y / 2.0).collect();
            assert!(tops.len() == 16 && tops.iter().all(|t| (45.0 * 0.4 - 0.01..=45.01).contains(t)));
            assert_eq!(tops.iter().any(|t| *t < 44.0), hall.sections[0].kind == Kind::Broken);
        }
    }

    /// 0인 쪽에는 창도 막힌 홍예도 없다.
    #[test]
    fn a_dark_side_has_no_windows() {
        let level = Level::of(Place::Glass);
        let south = |glass| {
            let out = made(&level, sim::glass::STAGE, &Hall { glass, ..VAULT });
            [HallWindow, HallGlass, HallArcade, HallTriforium].map(|s| parts(&out, s).iter().filter(|p| p[2].z < -0.9).count())
        };
        assert_eq!(south([1.0, 1.0, 1.0, 0.0]), [0; 4]);
        assert!(south(HALL.glass)[0] > 0);
    }

    /// 천장의 높이가 바뀌는 자리마다 낮은 쪽 홍예의 모서리가 줄마다 막힌다.
    #[test]
    fn arch_corners_are_shut_where_the_crown_steps() {
        rooms(|level, floor, room, hall| {
            if matches!(hall.plan, Plan::Round { .. }) {
                return;
            }
            let steps: usize = hall.sections.windows(2).filter(|s| s[0].crown != s[1].crown).map(|s| if s[0].crown < s[1].crown { s[0] } else { s[1] }).filter(|s| s.kind != Kind::Open).map(|s| s.rows as usize).sum();
            assert_eq!(parts(&made(level, room, hall), HallSpandrel).len(), steps, "{:?} {room}", floor.place);
        });
    }

    /// 샹들리에는 온전한 천장에만 걸린다.
    #[test]
    fn chandeliers_hang_from_a_whole_vault() {
        rooms(|level, floor, room, hall| {
            let out = made(level, room, hall);
            let ribs = parts(&out, HallRibs);
            for [at, ..] in parts(&out, HallGreatChandelier) {
                assert!(ribs.iter().any(|r| r[0].distance(at) < 0.1), "{:?} {room} {at}", floor.place);
            }
        });
    }

    /// 창의 간격은 진짜 벽에서는 벽의 창을, 뚫린 하늘에서는 아무것도 따르지 않는다.
    #[test]
    fn moonlight_follows_the_real_windows() {
        let level = Level::of(Place::Clock);
        let see = |hall: &Hall| shine(&level, level.floor.as_ref().unwrap(), 1, hall);
        let wide = Hall { step: 14.0, ..clock::HALLS[1] };
        assert!((see(&wide).window[0].z - 7.0).abs() < 0.5);
        let open = see(&Hall { moon: Moon::Open, ..wide });
        assert!(open.kind == 0 && open.key == see(&wide).key);
    }

    /// 판이 보이는 덩어리를 가르면 그 속에서 벽이 튀어나온다. 두께가 1.1m가 안 되는 벽과 난간은 모퉁이에서 판의 끝을 품으므로 보지 않는다.
    #[test]
    fn no_sheet_cuts_a_block() {
        let mut wrong = vec![];
        rooms(|level, floor, room, hall| {
            let solid: Vec<&sim::level::Block> = level.blocks.iter().filter(|b| b.half.y > 0.0 && floor.room(b.center) == room && !matches!(b.look, Look::Unseen | Look::Ghost | Look::Barrier)).collect();
            // 둥근 방의 비스듬한 상자는 제 축으로 재야 닿지 않은 벽을 가른 것으로 치지 않는다.
            let inside = |b: &sim::level::Block, p: Vec3| {
                let around = bounds(b).wide(Vec3::new(-0.55, -0.1, -0.55));
                p.cmpgt(around.low).all() && p.cmplt(around.high).all() && ((b.rot * Vec3::Y).y < 0.999 || (b.rot.inverse() * (p - b.center)).abs().cmplt(b.half - Vec3::new(0.55, 0.1, 0.55)).all())
            };
            for i in made(level, room, hall).iter().filter(|i| i.shape == HallSheet as u32) {
                let size = i.model.to_scale_rotation_translation().0;
                let [across, up] = [size.x, size.y].map(|s| s.ceil() as i32);
                let mut points = (0..=across).flat_map(|x| (0..=up).map(move |y| Vec3::new(x as f32 / across as f32 - 0.5, y as f32 / up as f32 - 0.5, 0.0))).map(|p| i.model.transform_point3(p));
                if let Some((p, b)) = points.find_map(|p| Some((p, *solid.iter().find(|b| inside(b, p))?))) {
                    wrong.push(format!("{:?} {room} {p} {} {}", floor.place, b.center, b.half));
                }
            }
        });
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
}
