//! 방 2 "빗물 물길"(h 11 → 0). 한 사람은 짐배를 타고 물 위로, 한 사람은 난간길로 나란히 내려간다.
//!
//! 규칙은 하나다: 앞이 열려야 배가 간다. 웅덩이마다 물막이가 물길을 막았고, 난간길에서 쐐기를 쳐야 물속으로 떨어진다. 배의 뱃머리는 물 위의 고리를 밀어 난간길의 널다리를 눕힌다.
//! 마지막 웅덩이 곁의 물탑에는 빗물이 찬 큰 창이 있다. 깨면 쏟아진 물이 물문을 밀어 열고, 모두 탄 배가 그 물을 타고 끝까지 내려간다.
//! 자리는 모두 물길을 따라 온 거리(`far`)와 거기서 가는 쪽의 왼손으로 잰 거리로 적는다.

use std::sync::LazyLock;

use glam::{Quat, Vec3};

use super::{AXIS, FLUME, cross, lane, line, pane, rail, stairs, stop};
use crate::camera::{Shot, View, Way, Zone, nearest};
use crate::level::{Block, Level, Look, SwitchKind};
use crate::roof::board;
use crate::rooms::Bot;
use crate::{DT, Event, Input, Player, RADIUS, World};

pub const ROOM: usize = FLUME;

/// 이 방의 장치가 기억하는 것. 이정표와 켜진 쐐기에서 되살린다.
#[derive(Clone, Default, Debug)]
pub struct Works {
    /// 배를 이루는 상자. 첫째가 바닥이고 나머지는 앞, 뒤, 양옆의 난간이다.
    pub hull: [usize; 5],
    /// 배의 가운데가 물길을 따라 온 거리와 빠르기, 누가 탄 뒤로 흐른 틱.
    pub gone: f32,
    pub speed: f32,
    pub laden: u32,
    /// 아무도 타지 않은 배가 앞서간 사람을 따라 떠내려가는 중인지.
    pub adrift: bool,
    /// 물막이마다 물속으로 가라앉은 정도(0~1).
    pub arms: [f32; 3],
    /// 널다리의 상자와, 고리가 밀린 뒤로 흐른 틱. 0이면 아직 서 있다.
    pub leaves: [usize; 2],
    pub fell: [u32; 2],
    /// 물탑의 창과 물문의 문짝, 창이 깨진 뒤로 흐른 틱. 0이면 아직 막혀 있다.
    pub pane: usize,
    pub bars: [usize; 2],
    pub flood: u32,
    /// 배가 물문에서 짝을 기다린 틱과, 끝에 닿은 뒤로 흐른 틱.
    pub late: u32,
    pub ashore: u32,
    /// 이 방에 처음 든 틱에 되살렸는지.
    awake: bool,
}

/// 첫 웅덩이의 바닥과 그 반지름, 거기로 떨어지기 시작하는 높이.
pub const POOL: f32 = 10.7;
pub const BASIN: f32 = 3.6;
const DROP: f32 = 17.0;
/// 물길의 반폭, 둑의 두께와 높이.
pub const HALF: f32 = 2.4;
pub const BANK: [f32; 2] = [0.5, 0.35];
/// 난간길의 자리(물의 가운데에서 왼손으로)와 물에서 잰 높이와 반폭.
pub const WALK: [f32; 3] = [4.3, 0.6, 1.3];
/// 배의 반쪽 길이와 폭, 물에서 잰 바닥의 높이, 난간의 높이.
pub const BARGE: [f32; 4] = [1.5, 1.2, 0.35, 0.9];
/// 타고 나서 떠나기까지의 틱, 물길과 쏟아지는 물에서의 빠르기.
pub const WAIT: u32 = 30;
pub const PACE: [f32; 2] = [7.0, 10.0];
/// 물막이 셋의 자리와, 그 앞에 멎는 배의 가운데까지의 거리.
pub const ARMS: [f32; 3] = [7.7, 33.0, 57.0];
const HOLD: f32 = 2.4;
/// 배가 처음 매인 자리.
pub const BERTH: f32 = ARMS[0] - HOLD;
/// 물막이가 다 가라앉기까지의 틱.
pub const SINK: f32 = 30.0;
/// 뱃머리가 미는 고리 둘과, 그 고리가 눕히는 널다리가 놓일 끊긴 데.
pub const RINGS: [f32; 2] = [11.0, 30.6];
pub const GAPS: [[f32; 2]; 2] = [[25.4, 30.0], [45.6, 50.0]];
/// 널다리가 눕기까지의 틱.
pub const FALL: u32 = 26;
/// 물문의 자리와, 쏟아진 물이 물문을 미는 데까지의 틱, 문과 물탑의 담이 물에서 솟은 높이.
pub const WEIR: f32 = 81.4;
pub const SURGE: u32 = 40;
pub const TALL: f32 = 8.2;
/// 난간길의 문짝이 얕은 물에 천천히 밀려 사람이 지날 만큼 열리는 데까지의 틱. 그동안 배가 곁에 와 닿는다.
pub const EBB: u32 = 290;
/// 마지막 웅덩이에서 배가 매이는 자리.
pub const LAST: f32 = WEIR - 3.4;
/// 물탑의 가운데에서 잰 겉의 반지름, 창이 있는 데의 `far`, 창의 반폭과 높이.
pub const TOWER: f32 = 3.7;
pub const SIGHT: f32 = 78.0;
pub const GLASS: [f32; 2] = [1.7, 3.8];
/// 물탑의 등 뒤에서 북쪽으로 뻗은 옛 성벽의 길이와, 물탑의 바닥에서 솟은 높이. 둘째 굽이에서 물문 너머로 날아드는 사람을 막는다.
pub const CURTAIN: [f32; 2] = [11.0, 9.0];
/// 배가 짝을 기다리는 틱. 지나면 등의 줄이 데려온다.
const PATIENCE: u32 = 300;
/// 끝의 바닥. 배의 바닥과 높이가 같아 걸어서 내린다.
pub const END: f32 = BARGE[2];
/// 쐐기의 번호.
pub const WEDGES: usize = 50;

/// `Event::Cue`의 번호: 쐐기가 튀고 걸쇠가 꺾인다, 물막이가 홈에 박힌다, 고리가 밀린다, 널다리가 눕는다, 물탑이 터진다, 물문이 열린다, 배가 뭍에 닿는다, 덮개에 맞고 튄다.
pub mod cue {
    pub const WEDGE: u8 = 0;
    pub const LOCKED: u8 = 1;
    pub const RING: u8 = 2;
    pub const LEAF: u8 = 3;
    pub const BURST: u8 = 4;
    pub const BARS: u8 = 5;
    pub const ASHORE: u8 = 6;
    pub const CLANK: u8 = 7;
}

/// `turns`(반지름, 도)대로 굽어 가는 선. `high`의 앞에서 뒤까지 고르게 내려간다.
fn snake(from: Vec3, heading: f32, turns: &[f32], r: f32, high: [f32; 2]) -> (Vec<Vec3>, f32) {
    const PARTS: usize = 40;
    let (mut h, mut road) = (heading.to_radians(), vec![from.with_y(high[0])]);
    let count = turns.len() * PARTS;
    for turn in turns {
        let by = turn.to_radians() / PARTS as f32;
        for _ in 0..PARTS {
            let last = road[road.len() - 1];
            let y = high[0] + (high[1] - high[0]) * road.len() as f32 / count as f32;
            road.push((last + Vec3::new((h + by / 2.0).cos(), 0.0, (h + by / 2.0).sin()) * r * by.abs()).with_y(y));
            h += by;
        }
    }
    (road, h.to_degrees())
}

/// 물길의 가운데 선(물낯)과, 거기서 이어 쏟아지는 물.
pub static CHANNEL: LazyLock<Vec<Vec3>> = LazyLock::new(|| snake(AXIS[FLUME], 70.0, &[-140.0, 140.0, -140.0], 11.0, [11.0, 4.0]).0);
pub static SPILL: LazyLock<Vec<Vec3>> = LazyLock::new(|| snake(*CHANNEL.last().expect("물길에는 점이 있다"), -70.0, &[100.0], 10.0, [4.0, 0.0]).0);
/// 물 위의 길 전부와 점마다 온 거리.
static COURSE: LazyLock<(Vec<Vec3>, Vec<f32>)> = LazyLock::new(|| {
    let road = [&CHANNEL[..], &SPILL[1..]].concat();
    let mut far = vec![0.0];
    road.windows(2).for_each(|p| far.push(far[far.len() - 1] + p[0].distance(p[1])));
    (road, far)
});

/// 난간길의 높이를 재는 `far`. 물탑의 창 앞은 편평하다.
fn grade(far: f32) -> f32 {
    let [a, b, c, d] = [69.0, 74.0, 82.0, 87.0];
    match far {
        f if f <= a || f >= d => f,
        f if f < b => a + (f - a) * (SIGHT - a) / (b - a),
        f if f <= c => SIGHT,
        f => SIGHT + (f - c) * (d - SIGHT) / (d - c),
    }
}

/// 난간길. 첫 웅덩이의 가운데에서 비탈로 올라서서 끝의 문까지 이어진다. 끊긴 데는 곧게 건넌다.
pub static RAIL: LazyLock<Vec<Vec3>> = LazyLock::new(|| {
    let mut road = vec![AXIS[FLUME] + Vec3::Y * POOL];
    let mut fars: Vec<f32> = (0..).map(|n| 5.0 + n as f32).take_while(|f| *f < long()[1] - 0.5).filter(|f| !GAPS.iter().any(|g| (g[0] - 0.5..g[1] + 0.5).contains(f))).chain(GAPS.concat()).collect();
    fars.sort_by(f32::total_cmp);
    road.extend(fars.into_iter().map(shore_at));
    let (door, inward) = out();
    road.push(door + inward * 3.4);
    road
});
pub static LINES: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| {
    let mut road = RAIL.clone();
    let (door, inward) = out();
    road.extend([door, door - inward]);
    vec![line(road)]
});
/// 화면이 따르는 길. 배를 탄 사람의 화면은 물의 가운데 선을 따른다.
static SIGHTS: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| {
    let (door, inward) = out();
    let water = COURSE.0.iter().skip(12).step_by(4).copied().chain([door + inward * 3.4, door]).collect();
    vec![LINES[0].clone(), line(water)]
});

/// 물탑의 창이 막힌 동안의 길. 난간길에서 고르게 휘어 들어가 창 앞에서 비스듬히 끝난다.
static TOWARD: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| {
    let (foot, face) = sluice();
    let (from, to) = (shore_at(68.0), foot + face * 0.8);
    let (way, last) = (along(68.0).1, (along(SIGHT).1 * 0.4 - face).normalize());
    // 두 끝에서 그은 접선이 만나는 데.
    let knee = from + way * ((to - from).cross(last).y / way.cross(last).y);
    let bend = (0..=12).map(|k| k as f32 / 12.0).map(|t| from.lerp(knee, t).lerp(knee.lerp(to, t), t));
    vec![line((50..68).map(|f| shore_at(f as f32)).chain(bend).chain([to + last * 3.0]).collect())]
});

/// 창이 깨진 동안 잠깐 비추는 화면의 눈과 바라보는 곳.
const BURSTING: [[Vec3; 2]; 2] = [[Vec3::new(-120.5, 10.6, 16.0), Vec3::new(-123.0, 9.6, 14.0)], [Vec3::new(-134.0, 5.0, 1.0), Vec3::new(-132.0, 5.2, 0.6)]];
const SHOT: Shot = Shot { back: 8.0, up: 4.2, ahead: 5.0, aim: 0.6, lens: 62.0, solid: true };
/// 물탑의 창 앞에서는 창과 물문과 배를 함께 담게 조금 물러서고, 쏟아지는 물에서는 더 낮게 따라간다.
const LANDING: Shot = Shot { back: 9.0, up: 4.4, aim: 1.2, ..SHOT };
const RAPID: Shot = Shot { back: 10.0, up: 3.6, ..SHOT };

/// 물길을 따라 `far`만큼 온 물낯과 거기서 흐르는 쪽.
pub fn along(far: f32) -> (Vec3, Vec3) {
    let (road, dist) = &*COURSE;
    let n = dist.partition_point(|s| *s < far).clamp(1, road.len() - 1);
    let part = ((far - dist[n - 1]) / (dist[n] - dist[n - 1])).clamp(0.0, 1.0);
    // 토막마다 꺾이지 않게 두 토막의 쪽을 잇는다.
    let way = |k: usize| (road[(k + 1).min(road.len() - 1)] - road[k.saturating_sub(1)]).with_y(0.0).normalize();
    (road[n - 1].lerp(road[n], part), way(n - 1).lerp(way(n), part).normalize())
}

/// 물길과 쏟아지는 물의 길이.
pub fn long() -> [f32; 2] {
    let far = &COURSE.1;
    [far[CHANNEL.len() - 1], far[far.len() - 1]]
}

/// 배가 멎는 자리.
pub fn quay() -> f32 {
    long()[1] - BARGE[0]
}

/// 배의 가운데(물낯)와 뱃머리가 보는 쪽으로 돌린 각.
pub fn afloat(far: f32) -> (Vec3, Quat) {
    let (at, way) = along(far);
    (at, Quat::from_rotation_y(f32::atan2(-way.z, way.x)))
}

/// 배의 가운데에서 잰 상자들의 자리와 반쪽 크기. 바닥과, 앞뒤와 양옆의 난간이다.
fn hull() -> [(Vec3, Vec3); 5] {
    let [long, wide, top, high] = BARGE;
    let v = Vec3::new;
    let up = top + high / 2.0;
    [
        (v(0.0, top - 0.2, 0.0), v(long, 0.2, wide)),
        (v(long - 0.06, up, 0.0), v(0.06, high / 2.0, wide)),
        (v(0.06 - long, up, 0.0), v(0.06, high / 2.0, wide)),
        (v(0.0, up, wide - 0.06), v(long, high / 2.0, 0.06)),
        (v(0.0, up, 0.06 - wide), v(long, high / 2.0, 0.06)),
    ]
}

pub(super) fn enter() -> (Vec3, Vec3) {
    let (_, way) = along(0.0);
    (AXIS[FLUME] + Vec3::Y * DROP - way * 1.4, way)
}

pub fn out() -> (Vec3, Vec3) {
    let (at, way) = along(long()[1]);
    (at + way * 6.4 + Vec3::Y * END, -way)
}

pub(crate) fn camps() -> Vec<Vec3> {
    // 난간길에서 첫 웅덩이와 셋째 웅덩이의 곁. 다시 서는 사람의 등 뒤가 물집의 벽에서 떨어져 있다.
    [6.0, 54.0].map(shore_at).into()
}

/// 난간길의 바깥 난간 앞에 선 등의 발.
fn lit(far: f32) -> Vec3 {
    shore_at(far) + left(far) * 0.95
}

pub(crate) fn lanterns() -> Vec<Vec3> {
    [5.6, 52.6].map(lit).into()
}

pub(crate) fn lamps() -> Vec<Vec3> {
    // 물막이 둘(첫 것은 이정표의 등이 밝힌다), 널다리 둘의 앞, 셋째 굽이, 물탑의 창으로 꺾는 데, 끝.
    let quay = out().0 + out().1.cross(Vec3::Y) * 2.6;
    [23.6, 34.6, 58.6, 65.6, 72.4].map(lit).into_iter().chain([quay]).collect()
}

/// `far`에서 물길의 왼손.
pub fn left(far: f32) -> Vec3 {
    -along(far).1.cross(Vec3::Y)
}

/// 물길을 `far`만큼 온 데의 난간길 가운데. 끝에서는 배의 바닥과 높이가 같아진다.
pub fn shore_at(far: f32) -> Vec3 {
    let water = along(grade(far)).0.y;
    (along(far).0 + left(far) * WALK[0]).with_y(water + WALK[1] - (WALK[1] - END) * (1.0 - water / 2.0).clamp(0.0, 1.0))
}

/// 물길을 `far`만큼 온 데에서 왼손으로 `by`, 물에서 `up`만큼 떨어진 자리.
pub fn off_course(far: f32, by: f32, up: f32) -> Vec3 {
    along(far).0 + left(far) * by + Vec3::Y * up
}

/// 끊긴 데 `n`에 놓이는 널다리의 두 끝.
pub fn leaf(n: usize) -> [Vec3; 2] {
    GAPS[n].map(shore_at)
}

/// `n`번 쐐기의 자리. 난간길의 물 쪽 모서리에 선 기둥에 박혀 있다.
pub fn wedge(n: usize) -> Vec3 {
    shore_at(ARMS[n]) - left(ARMS[n]) * (WALK[2] - 0.15) + Vec3::Y * 1.1
}

/// 물탑의 가운데. 셋째 굽이의 한가운데이고 높이는 그 앞 난간길의 바닥이다.
pub fn tower() -> Vec3 {
    // 난간길은 셋째 굽이의 안쪽을 돈다.
    shore_at(SIGHT) + left(SIGHT) * (11.0 - WALK[0])
}

/// 물탑의 창의 발과, 거기서 난간길로 나오는 쪽.
pub fn sluice() -> (Vec3, Vec3) {
    let out = -left(SIGHT);
    (tower() + out * TOWER, out)
}

/// 옛 성벽이 선 줄의 두 끝. 밑은 물탑의 바닥과 높이가 같다.
pub fn curtain() -> [Vec3; 2] {
    let from = tower() - Vec3::Z * (TOWER - 0.4);
    [from, from - Vec3::Z * CURTAIN[0]]
}

/// 끝의 둥근 뭍에서 물길과 난간길과 문이 없는 두 가장자리.
pub fn brink() -> [Vec<Vec3>; 2] {
    let (door, inward) = out();
    [[-52.0f32, -132.0], [84.0, 132.0]].map(|[from, to]| (0..=7).map(|k| door + inward * 2.4 + Quat::from_rotation_y((from + (to - from) * k as f32 / 7.0).to_radians()) * inward * 4.4).collect())
}

/// 길이 지나지만 처음에는 바닥이 없는 자리.
pub fn gap(p: Vec3) -> bool {
    (0..2).any(|n| { let [a, b] = leaf(n); let way = b - a; (-0.2..1.2).contains(&((p - a).dot(way) / way.length_squared())) && (p - a).dot(left(GAPS[n][0])).abs() < WALK[2] + 0.4 })
}

/// `p`에서 가장 가까운 물 위의 거리.
fn beside_water(p: Vec3) -> f32 {
    let (road, dist) = &*COURSE;
    let near = |n: &usize| (road[*n] - p).with_y((road[*n].y - p.y) * 3.0).length_squared();
    dist[(0..road.len()).min_by(|a, b| near(a).total_cmp(&near(b))).unwrap_or(0)]
}

/// 난간이 선 줄. 바깥 난간은 물탑의 창 앞에서 트였고, 그 앞은 물탑의 벽까지 꺾어 막았다. 창 앞의 마루는 물 쪽도 막고 배가 닿는 데만 텄다.
pub fn rails() -> [Vec<Vec3>; 5] {
    let lining = |from: f32, to: f32, side: f32| (0..=((to - from) / 1.1) as usize).map(|n| from + n as f32 * 1.1).chain([to]).map(|f| shore_at(f) + left(f) * WALK[2] * side).collect::<Vec<_>>();
    let edge = |from: f32, to: f32| lining(from, to, 1.0);
    let end = shore_at(SIGHT - OPEN) + left(SIGHT - OPEN) * WALK[2];
    [edge(5.0, SIGHT - OPEN), vec![end, tower() + (end - tower()).normalize() * (TOWER - 0.2)], edge(WEIR, long()[1]), lining(69.0, LAST - 1.7, -0.95), lining(LAST + 1.7, WEIR - 0.4, -0.95)]
}

/// 배가 닿는 데에서 둑과 한 뼘 높은 난간길을 잇는 비탈널의 두 끝과 반폭. 둑에 내려선 사람이 걸어서 돌아온다.
pub fn gangway() -> ([Vec3; 2], f32) {
    ([off_course(LAST, HALF - 0.05, BANK[1] + 0.02), shore_at(LAST) - left(LAST) * (WALK[2] - 0.15)], 1.5)
}

/// 물막이가 가로막은 데에서 배의 가운데가 멎는 자리.
fn berth(n: usize) -> f32 {
    ARMS[n] - HOLD
}

/// 눕기 전의 널다리를 숨겨 두는 깊이.
const AWAY: f32 = 80.0;

/// 물길을 가로지르는 문짝이나 담. 왼손으로 `from`에서 `to`까지이고 밑은 물 밑이다.
fn barred(l: &mut Level, from: f32, to: f32, thick: f32, look: Look) -> usize {
    let (at, way) = along(WEIR);
    // 문 위에는 들보가 걸려 문짝보다 조금 높다.
    let high = TALL + 1.0;
    let center = at + left(WEIR) * (from + to) / 2.0 + Vec3::Y * (high - 2.0) / 2.0;
    l.blocks.push(Block { center, half: Vec3::new(thick, (high + 2.0) / 2.0, (to - from) / 2.0), rot: Quat::from_rotation_y(f32::atan2(-way.z, way.x)), look });
    l.blocks.len() - 1
}

pub(crate) fn level(l: &mut Level) {
    let axis = AXIS[FLUME];
    l.disc(axis + Vec3::Y * POOL, BASIN, 0.0, 1.0);
    let whole = |p: &[Vec3]| !(0..2).any(|n| leaf(n)[0].distance(p[0]) < 0.01);
    let decks: Vec<&[Vec3]> = RAIL.windows(2).collect();
    decks.iter().filter(|p| whole(p)).for_each(|p| lane(l, p, WALK[2]));
    let leaves = [0, 1].map(|n| {
        let block = board(l, leaf(n), WALK[2], 0.12, Look::Stage);
        l.blocks[block].center.y -= AWAY;
        block
    });
    let road: Vec<f32> = (0..(long()[1] / 2.2) as usize).map(|n| 5.2 + n as f32 * 2.2).take_while(|f| *f < long()[1]).chain([long()[1]]).collect();
    for side in [1.0, -1.0] {
        let bank: Vec<Vec3> = road.iter().map(|f| off_course(*f, side * (HALF + BANK[0] / 2.0), BANK[1])).collect();
        lane(l, &bank, BANK[0] / 2.0);
    }
    let (ends, half) = gangway();
    board(l, ends, half, 0.05, Look::Stage);
    rails().iter().chain(&brink()).for_each(|edge| rail(l, edge, 0.95));
    let [from, to] = curtain();
    l.wall(from.min(to) + Vec3::new(-0.45, -12.0, 0.0), from.max(to) + Vec3::new(0.45, CURTAIN[1], 0.0), Look::Stage);
    let (door, inward) = out();
    l.disc(door + inward * 2.4, 4.6, 0.0, 1.0);
    stop(l, out(), 4.0);
    // 물탑과 그 앞의 마루. 창이 있는 데만 비었다.
    let (hub, (foot, face)) = (tower(), sluice());
    let turned = |a: f32| Quat::from_rotation_y(a) * face;
    for n in 0..16 {
        let a = std::f32::consts::TAU * n as f32 / 16.0;
        let shut = !(n == 0 || n == 1 || n == 15);
        let [low, high] = [if shut { -12.0 } else { GLASS[1] }, TOWER_HIGH];
        let away = turned(a);
        let half = Vec3::new(0.35, (high - low) / 2.0, TOWER * (std::f32::consts::PI / 16.0).tan() + 0.02);
        l.blocks.push(Block { center: hub + away * (TOWER - 0.4) + Vec3::Y * (low + high) / 2.0, half, rot: Quat::from_rotation_arc(Vec3::X, away), look: Look::Stage });
    }
    for a in [-18.0f32, 0.0, 18.0] {
        let away = turned(a.to_radians());
        l.blocks.push(Block { center: hub + away * (TOWER + 1.0) - Vec3::Y * 0.35, half: Vec3::new(1.1, 0.35, 0.95), rot: Quat::from_rotation_arc(Vec3::X, away), look: Look::Stage });
    }
    let glass = pane(l, foot, (-face.z).atan2(face.x).to_degrees() + 90.0, GLASS[0], GLASS[1]);
    // 창 뒤는 물이라 깨진 다음에도 들어갈 수 없다.
    l.blocks.push(Block { center: foot - face * 0.6 + Vec3::Y * GLASS[1] / 2.0, half: Vec3::new(0.2, GLASS[1] / 2.0, GLASS[0] + 0.3), rot: Quat::from_rotation_arc(Vec3::X, face), look: Look::Barrier });
    // 물문: 물 위의 두 짝과 난간길의 한 짝, 사이의 기둥과 양옆의 담. 물탑이 왼쪽 담이다.
    let bars = [barred(l, -HALF, HALF, 0.1, Look::Barrier), barred(l, HALF + BANK[0], WALK[0] + WALK[2], 0.1, Look::Barrier)];
    barred(l, HALF, HALF + BANK[0], 0.3, Look::Stage);
    barred(l, WALK[0] + WALK[2], 11.0 - TOWER + 0.4, 0.35, Look::Stage);
    barred(l, -HALF - 5.6, -HALF, 0.45, Look::Stage);
    let (at, rot) = afloat(BERTH);
    let first = l.blocks.len();
    for (n, (off, half)) in hull().into_iter().enumerate() {
        l.blocks.push(Block { center: at + rot * off, half, rot, look: if n == 0 { Look::Stage } else { Look::Barrier } });
    }
    (0..3).for_each(|n| l.switch(SwitchKind::Target, WEDGES + n, wedge(n)));
    l.floor_mut().glass.flume = Works { hull: std::array::from_fn(|n| first + n), gone: BERTH, leaves, pane: glass, bars, ..Works::default() };
    // 들어서면 맨 밑의 물문을 먼저 비추고, 물길을 거슬러 올라와 사람들이 떨어질 웅덩이에서 멎는다.
    let v = Vec3::new;
    l.floor_mut().reveals.push((FLUME, View::track([v(-137.0, 13.0, 19.0), v(-196.0, 20.5, -13.0)], [v(-131.0, 5.0, -3.0), v(-178.0, 9.0, 3.0)])));
    // 물탑의 창이 막힌 동안 그 앞의 화면은 창과 물문 사이를 본다. 앞만 눌러도 창에 닿는다.
    let (low, high) = around(&[(66.0, 6.0), (72.0, 7.0), (72.0, -2.6), (76.0, -2.6), (WEIR, 7.0), (WEIR, -2.6)].map(|(far, by)| off_course(far, by, 0.0)));
    l.shot(low, high, View::Chase { way: Way::Stairs(&TOWARD), shot: LANDING });
    let (low, high) = around(&[86.0, 90.0, 94.0, long()[1]].map(|far| off_course(far, 0.0, 0.0)));
    l.both(low - v(0.0, 2.0, 5.0), high + v(8.0, 0.0, 5.0), View::Chase { way: Way::Stairs(&SIGHTS), shot: RAPID });
    stairs(l, FLUME, &SIGHTS, SHOT);
}

/// 물탑의 벽과 그 위의 널 깔때기가 그 앞 난간길에서 솟은 높이.
pub const TOWER_HIGH: f32 = 8.4;
/// 물탑의 창 앞에서 바깥 난간이 트인 `far`의 반폭.
const OPEN: f32 = 5.0;

/// 점들을 품는 상자. 위로는 두 번 뛴 사람까지 담는다.
fn around(points: &[Vec3]) -> (Vec3, Vec3) {
    let [low, high] = points.iter().fold([Vec3::MAX, Vec3::MIN], |[a, b], p| [a.min(*p), b.max(*p)]);
    (low - Vec3::Y * 2.0, high + Vec3::Y * 12.0)
}

/// 물집에 떨어지는 동안에는 물낯에서 떨어진 높이를 잰다.
pub(super) fn pour(p: &mut Player) {
    if (p.pos - AXIS[FLUME]).with_y(0.0).length() < BASIN + 1.0 && p.pos.y > POOL {
        p.stood = p.stood.min(POOL);
    }
}

fn ring_out(w: &mut World, n: u8, at: Vec3) {
    w.notify(Event::Cue(8 * (FLUME as u8 + 1) + n), at);
}

/// 처음 든 틱에 이정표와 켜진 쐐기에서 장치를 되살린다. 셋째 웅덩이의 이정표에서 다시 서면 배도 거기 있다.
fn wake(w: &mut World) {
    let later = w.level.floor_mut().camp == Some(4);
    for s in w.level.switches.iter_mut().filter(|s| later && [WEDGES, WEDGES + 1].contains(&s.group)) {
        s.on_until = u32::MAX;
    }
    let arms = std::array::from_fn(|n| f32::from(w.level.group_on(WEDGES + n, w.tick)));
    let works = &mut w.level.floor_mut().glass.flume;
    (works.awake, works.arms) = (true, arms);
    if later {
        works.gone = berth(2);
        works.fell = [FALL; 2];
        let (at, leaves) = (afloat(works.gone), works.leaves);
        moor(w, at);
        leaves.into_iter().for_each(|n| w.level.blocks[n].center.y += AWAY);
    }
}

pub(crate) fn step(w: &mut World) {
    if !w.level.floor_mut().glass.flume.awake {
        wake(w);
    }
    machines(w);
    sail(w);
    // 물에 빠진 사람은 지나온 자리 곁의 난간으로 돌아온다. 첫 웅덩이는 얕아 걸어 다닌다.
    let solo = w.solo();
    for p in w.players.iter_mut().flatten().filter(|p| p.active()) {
        if (p.pos - AXIS[FLUME]).with_y(0.0).length() < BASIN + 0.6 {
            continue;
        }
        let far = beside_water(p.pos);
        let (at, _) = along(far);
        if (p.pos - at).with_y(0.0).length() < HALF && p.pos.y - RADIUS < at.y - 0.3 && p.pos.y > at.y - 3.0 && p.ground.is_none() {
            p.safe = footing(far - 2.0) + Vec3::Y * RADIUS;
            p.catch(solo);
        }
    }
    cross(w, FLUME);
}

/// `far`의 곁에서 다시 설 만한 난간길. 끊긴 데와, 물문 바로 밑은 그 앞이다.
fn footing(far: f32) -> Vec3 {
    let gap = GAPS.iter().find(|g| (g[0] - 1.5..g[1] + 1.0).contains(&far)).map(|g| g[0] - 1.5);
    let weir = (WEIR - 1.5..WEIR + 1.5).contains(&far).then_some(WEIR - 1.5);
    shore_at(gap.or(weir).unwrap_or(far).max(5.0))
}

/// 배에 탄 자리. 난간 안이고, 뛰어오른 사람도 탄 것이다.
fn aboard(p: &Player, gone: f32) -> bool {
    let (at, rot) = afloat(gone);
    let off = rot.inverse() * (p.pos - at);
    p.active() && off.x.abs() < BARGE[0] && off.z.abs() < BARGE[1] && (BARGE[2]..BARGE[2] + 6.6).contains(&off.y)
}

/// 쐐기와 물막이, 고리와 널다리, 물탑의 창과 물문.
fn machines(w: &mut World) {
    for n in 0..3 {
        let on = w.level.group_on(WEDGES + n, w.tick);
        let was = w.level.floor_mut().glass.flume.arms[n];
        if !on || was >= 1.0 {
            continue;
        }
        // 물 쪽은 쇠 덮개가 가렸다. 난간길에 선 사람이 곁에서 쳐야 빠진다.
        let gone = w.level.floor_mut().glass.flume.gone;
        let near = |p: &Player| p.active() && !aboard(p, gone) && p.pos.distance(wedge(n)) < 9.0;
        if was == 0.0 && !w.players.iter().flatten().any(near) {
            w.level.switches.iter_mut().filter(|s| s.group == WEDGES + n).for_each(|s| s.on_until = 0);
            ring_out(w, cue::CLANK, wedge(n));
            continue;
        }
        let now = (was + 1.0 / SINK).min(1.0);
        w.level.floor_mut().glass.flume.arms[n] = now;
        if was == 0.0 {
            ring_out(w, cue::WEDGE, wedge(n));
        }
        if now >= 1.0 {
            ring_out(w, cue::LOCKED, off_course(ARMS[n], 0.0, 0.0));
        }
    }
    for n in 0..2 {
        let works = &mut w.level.floor_mut().glass.flume;
        let pushed = works.gone + BARGE[0] > RINGS[n] + 0.6;
        let (was, block) = (works.fell[n], works.leaves[n]);
        if was > 0 || pushed {
            works.fell[n] = was.saturating_add(1);
        }
        if was == 0 && pushed {
            ring_out(w, cue::RING, off_course(RINGS[n], HALF, 1.2));
        }
        if was + 1 == FALL {
            w.level.blocks[block].center.y += AWAY;
            // 눕는 널 밑으로 떨어지던 사람은 널 위에 놓는다.
            let [a, b] = leaf(n);
            for p in w.players.iter_mut().flatten().filter(|p| gap(p.pos)) {
                let top = a.y.max(b.y) + RADIUS;
                if (top - 1.6..top).contains(&p.pos.y) {
                    (p.pos.y, p.vel.y) = (top, p.vel.y.max(0.0));
                }
            }
            ring_out(w, cue::LEAF, a.midpoint(b));
        }
    }
    let Works { pane, bars, flood, .. } = w.level.floor_mut().glass.flume;
    if flood == 0 && w.level.blocks[pane].half.y > 0.0 {
        return;
    }
    w.level.floor_mut().glass.flume.flood = flood.saturating_add(1);
    if flood == 0 {
        // 깬 사람은 쏟아진 물에 두어 걸음 밀릴 뿐이다. 달려들던 힘으로 벽에 튕기면 물길에 빠진다.
        let (foot, face) = sluice();
        for p in w.players.iter_mut().flatten().filter(|p| p.pos.distance(foot) < 4.0) {
            (p.dash, p.vel) = (0, face * 4.0);
        }
        ring_out(w, cue::BURST, foot + Vec3::Y * 1.6);
    }
    // 깨진 창과 물에 밀리는 물문을 물길 건너에서 함께 비춘다. 달려들던 발이 땅에 닿을 때까지 몇 틱을 준다.
    // 둘이면 윗물의 배에서 기다리는 짝에게는 가는 쪽을 등진 화면이라, 저마다의 화면을 그대로 둔다.
    if flood < 12 && w.solo() {
        w.moment(View::track(BURSTING[0], BURSTING[1]), 100);
    }
    if flood == EBB {
        w.level.blocks[bars[1]].remove();
    }
    // 쏟아지는 물은 창 앞에 선 사람을 난간길의 가운데로 밀어 낸다. 앞만 눌러도 창과 문 사이의 구석에 걸리지 않는다.
    if (1..=EBB).contains(&flood) {
        let (foot, face) = sluice();
        for p in w.players.iter_mut().flatten().filter(|p| p.active()) {
            let off = p.pos - foot;
            if (-0.5..2.6).contains(&off.dot(face)) && off.y.abs() < 2.0 && off.reject_from(face).with_y(0.0).length() < GLASS[0] + 0.6 {
                p.borne += face * 3.0 * DT;
                p.pos += face * 3.0 * DT;
            }
        }
    }
    if flood == SURGE {
        w.level.blocks[bars[0]].remove();
        ring_out(w, cue::BARS, off_course(WEIR, 0.0, 2.0));
        // 창 앞의 화면은 할 일을 마쳤다. 이제 물이 가는 쪽을 본다.
        let floor = w.level.floor_mut();
        let landing = |z: &Zone| matches!(z.view, View::Chase { shot, .. } if shot == LANDING);
        if let Some(n) = floor.zones.iter().position(landing) {
            floor.zones.remove(n);
            w.cameras.iter_mut().for_each(|c| c.zone = None);
        }
    }
}

/// 배가 앞으로 갈 수 있는 데까지. 닫힌 물막이 앞에서 멎고, 물문이 열려도 모두 타기 전에는 매여 있다.
fn limit(works: &Works, ready: bool) -> f32 {
    let arm = (0..3).find(|&n| works.arms[n] < 0.95 && works.gone < berth(n) + 0.05).map(berth);
    arm.or((!ready && works.gone < LAST + 0.05).then_some(LAST)).unwrap_or(quay())
}

/// 배의 상자를 `next`로 옮긴다.
fn moor(w: &mut World, next: (Vec3, Quat)) {
    let boxes = w.level.floor_mut().glass.flume.hull;
    for (n, (off, _)) in boxes.into_iter().zip(hull()) {
        (w.level.blocks[n].center, w.level.blocks[n].rot) = (next.0 + next.1 * off, next.1);
    }
}

/// 누가 타면 잠깐 뒤에 떠나고, 비면 멎는다. 모두 앞서 걸어갔으면 빈 배가 물살에 실려 따라간다. 상자의 자리를 틱마다 옮기고 난간 안의 사람을 함께 옮긴다. 뛰어오른 사람도 물살에 실려 배와 함께 간다.
fn sail(w: &mut World) {
    let works = w.level.floor_mut().glass.flume.clone();
    if works.ashore > 0 {
        w.level.floor_mut().glass.flume.ashore = works.ashore.saturating_add(1);
        return;
    }
    let now = afloat(works.gone);
    let fars: Vec<(bool, f32)> = w.players.iter().flatten().map(|p| (aboard(p, works.gone), if p.active() { beside_water(p.pos) } else { f32::MIN })).collect();
    let laden = fars.iter().any(|p| p.0);
    // 이미 물문을 걸어 지난 사람은 기다리지 않는다.
    let open = works.flood > SURGE;
    let ready = open && fars.iter().all(|p| p.0 || p.1 > WEIR + 1.0);
    let late = if open && laden && !ready && works.gone > LAST - 0.1 { works.late + 1 } else if ready { 0 } else { works.late };
    if late >= PATIENCE {
        let solo = w.solo();
        let deck = now.0 + Vec3::Y * (BARGE[2] + RADIUS);
        for p in w.players.iter_mut().flatten().filter(|p| p.active() && !aboard(p, works.gone) && beside_water(p.pos) < WEIR + 1.0) {
            p.safe = deck;
            p.catch(solo);
        }
    }
    let count = if laden { works.laden + 1 } else { 0 };
    let behind = if works.adrift { 1.0 } else { 8.0 };
    let adrift = !laden && fars.iter().all(|p| p.1 > works.gone + behind);
    let most = PACE[usize::from(works.gone > long()[0])];
    let left = limit(&works, ready || adrift && open) - works.gone;
    // 멎을 데 앞에서는 삿대로 버티듯 천천히 선다.
    let speed = if count < WAIT && !adrift { 0.0 } else { (works.speed + 0.12).min(most).min((18.0 * left.max(0.0)).sqrt() + 0.2).min(left.max(0.0) / DT) };
    let gone = works.gone + speed * DT;
    let next = afloat(gone);
    if speed > 0.0 {
        let turn = next.1 * now.1.inverse();
        for p in w.players.iter_mut().flatten().filter(|p| aboard(p, works.gone)) {
            let to = next.0 + turn * (p.pos - now.0);
            p.borne += to - p.pos;
            p.pos = to;
            // 배가 떠난 뒤에는 그 자리에 물뿐이다.
            p.safe = footing(gone) + Vec3::Y * RADIUS;
        }
        moor(w, next);
    }
    let works = &mut w.level.floor_mut().glass.flume;
    (works.gone, works.speed, works.laden, works.adrift, works.late) = (gone, speed, count, adrift, late);
    if gone > quay() - 0.02 {
        // 뱃머리의 문이 뭍에 부딪혀 앞으로 눕는다.
        works.ashore = 1;
        let bow = works.hull[1];
        w.level.blocks[bow].remove();
        ring_out(w, cue::ASHORE, next.0 + next.1 * Vec3::X * BARGE[0]);
    }
}

/// `n`번 물막이 앞에서 배에 탄 `i`를 도울 짝이 곁이나 뒤에 없는지. 짝이 멀리 앞서갔으면 스스로 내려서 친다.
fn unaided(w: &World, i: usize, n: usize) -> bool {
    let gone = w.level.floor.as_ref().map_or(0.0, |f| f.glass.flume.gone);
    !w.players[1 - i].as_ref().is_some_and(|p| p.active() && !aboard(p, gone) && beside_water(p.pos) < ARMS[n] + 12.0)
}

/// 화면에 알릴 버튼.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Call {
    Strike,
    Dash,
    Hop,
}

/// `i`가 지금 할 일. 곁의 쐐기, 물이 찬 창, 앞이 열린 배의 차례다.
pub fn call(w: &World, i: usize) -> Option<Call> {
    let p = w.players[i].as_ref().filter(|p| p.active() && w.room() == Some(FLUME))?;
    let works = &w.level.floor.as_ref()?.glass.flume;
    let on = aboard(p, works.gone);
    let wedge = (0..3).find(|&n| !w.level.group_on(WEDGES + n, w.tick) && p.pos.distance(wedge(n)) < if on { 5.5 } else { 7.0 });
    if let Some(n) = wedge {
        // 혼자 탄 배가 닫힌 물막이 앞에 멎었으면 내려서 쳐야 한다.
        return if !on { Some(Call::Strike) } else { (unaided(w, i, n) && works.gone > berth(n) - 0.1).then_some(Call::Hop) };
    }
    if works.flood == 0 && !on && p.pos.distance(sluice().0) < 6.5 {
        return Some(Call::Dash);
    }
    let near = (p.pos - afloat(works.gone).0).with_y(0.0).length() < 5.5;
    (!on && near && works.ashore == 0 && works.speed < 1.0 && limit(works, works.flood > SURGE) > works.gone + 1.0).then_some(Call::Hop)
}

/// 둘이면 1P가 배를 타고 2P는 난간길로 간다. 혼자면 내려서 쐐기를 치고 다시 탄다.
pub(crate) fn bot(w: &World, i: usize) -> Option<Input> {
    let p = w.players[i].as_ref()?;
    // 윗방에서 웅덩이로 떨어지는 중에는 뛰지 않는다. 화면이 어두운 동안 떠 있는 자리를 턱으로 여겨 뛰면 화면 밖으로 솟는다.
    if p.pos.y > AXIS[FLUME].y + POOL + 5.0 && (p.pos - AXIS[FLUME]).with_y(0.0).length() < BASIN {
        return Some(Bot::new(w, i, p).walk(shore_at(6.0)));
    }
    // 둑은 난간길보다 조금 낮다. 둑에 선 사람은 뛰어야 길로 올라선다.
    let far = beside_water(p.pos);
    let by = (p.pos - along(far).0).dot(left(far));
    let low = p.ground.is_some() && (5.5..WEIR + 12.0).contains(&far) && (HALF - 0.1..WALK[0] - WALK[2]).contains(&by) && p.pos.y - RADIUS < shore_at(far).y - 0.12;
    // 웅덩이에서 오르는 비탈의 옆구리에 막혀도 뛴다.
    let ramp = nearest(&RAIL, p.pos).1;
    let under = p.ground.is_some() && (p.pos - AXIS[FLUME]).with_y(0.0).length() < BASIN + 0.3 && ramp.y > p.pos.y - RADIUS + 0.2;
    if low || under {
        let b = Bot::new(w, i, p);
        return Some(Input { jump: b.hop(true), ..b.walk(if low { shore_at(far) } else { shore_at(6.0) }) });
    }
    steer(w, i)
}

fn steer(w: &World, i: usize) -> Option<Input> {
    let p = w.players[i].as_ref()?;
    let works = &w.level.floor.as_ref()?.glass.flume;
    let b = Bot::new(w, i, p);
    let (at, _) = afloat(works.gone);
    let (on, far) = (aboard(p, works.gone), beside_water(p.pos));
    let near = (p.pos - at).with_y(0.0).length();
    let walks = !w.solo() && i > 0;
    let land = |far: f32| Input { jump: b.hop(true), ..b.walk(shore_at(far)) };
    if works.ashore > 0 {
        return on.then(|| b.walk(out().0));
    }
    // 먼저 뭍에 닿은 사람은 문 앞에서 뛰지 않고 짝을 기다린다.
    if !on && far > WEIR + 12.0 {
        return Some(b.walk(out().0));
    }
    // 물막이 앞에서 쐐기를 친다. 배에 탄 사람은 짝이 없을 때만 내린다.
    let shut = (0..3).find(|&n| !b.on(WEDGES + n) && far < ARMS[n] + 2.0);
    if let Some(n) = shut {
        let stand = shore_at(ARMS[n] - 1.0);
        if on {
            return Some(if unaided(w, i, n) && works.gone > berth(n) - 0.05 { land(ARMS[n] - 1.5) } else { b.walk(at) });
        }
        if (walks || unaided(w, i, n)) && far > ARMS[n] - 9.0 && (p.ground.is_none() || (p.pos - nearest(&RAIL, p.pos).1).with_y(0.0).length() < 2.2) {
            let to = (wedge(n) - p.pos).with_y(0.0);
            let faces = p.facing.dot(to.normalize_or_zero()) > 0.7;
            return Some(Input { attack: p.ground.is_some(), ..b.walk(if (stand - p.pos).with_y(0.0).length() > 1.2 { stand } else if faces { p.pos } else { p.pos + to.normalize_or_zero() }) });
        }
    }
    // 물탑의 창은 난간길에 선 사람이 깬다.
    if works.flood == 0 && far > 72.0 {
        if on {
            return Some(if w.solo() && works.gone > LAST - 0.05 { land(SIGHT) } else { b.walk(at) });
        }
        if walks || w.solo() || far > SIGHT - 4.0 {
            let (foot, face) = sluice();
            let front = foot + face * 3.0;
            let set = (p.pos - front).with_y(0.0).length() < 1.4;
            let to = if set { foot } else { front };
            let faces = p.facing.dot(-face) > 0.8;
            return Some(Input { dash: set && faces && p.dash_ready && !p.held.dash, ..b.walk(if set { to - face } else { to }) });
        }
    }
    if on {
        return Some(b.walk(at));
    }
    // 창이 깨지면 난간길에 남아 배를 기다렸다가 함께 쏟아진 물을 탄다.
    let mate = w.players[1 - i].as_ref().is_some_and(|p| aboard(p, works.gone));
    let comes = works.flood > 0 && far < WEIR && (works.gone > LAST - 0.1 || mate && limit(works, false) > LAST - 0.1);
    // 앞의 널다리가 곧 누울 때는 끊긴 데의 앞에서 기다린다.
    let soon = |n: usize| works.fell[n] < FALL && works.speed > 1.0 && (RINGS[n] - 14.0..RINGS[n] + 6.0).contains(&works.gone);
    if let Some(n) = (0..2).find(|&n| (GAPS[n][0] - 5.0..GAPS[n][0] + 0.2).contains(&far) && soon(n)).filter(|_| p.ground.is_some()) {
        return Some(b.walk(shore_at(GAPS[n][0] - 2.0)));
    }
    // 배가 곁에 멎어 있으면 나란히 서서 탄다. 난간길로 가는 사람은 쏟아진 물에서만 함께 탄다.
    let mine = !walks || works.flood > 0;
    let beside = (shore_at(works.gone) - p.pos).with_y(0.0).length() < 1.2 || p.ground.is_none() && near < 4.3;
    if mine && beside && works.speed < 0.1 {
        return Some(Input { jump: b.hop(true), ..b.walk(at) });
    }
    comes.then(|| b.walk(shore_at(LAST)))
}

/// 앞만 누르는 사람이 여기서 장치를 기다리는지. 난간길은 물탑의 창 앞까지 이어져 있고, 창이 깨져 물문이 열리면 끝까지 이어진다.
#[cfg(test)]
pub(crate) fn waits(w: &World, i: usize) -> bool {
    let Some(p) = &w.players[i] else { return false };
    w.level.floor.as_ref().is_some_and(|f| f.glass.flume.flood <= EBB + 60) && (74.0..WEIR + 1.0).contains(&beside_water(p.pos))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::glass::tests::{ALL, run, run_room, wake};
    use crate::glass::{CASCADE, forward};
    use glam::Vec2;

    fn works(w: &World) -> &Works {
        &w.level.floor.as_ref().unwrap().glass.flume
    }

    fn off(w: &World, i: usize) -> Vec3 {
        let (at, rot) = afloat(works(w).gone);
        rot.inverse() * (w.players[i].as_ref().unwrap().pos - at)
    }

    /// 물막이가 모두 가라앉은 채 배에 탄 사람들.
    fn embark(who: &[usize]) -> World {
        let mut w = wake(who, 3, 0.0);
        w.level.floor_mut().glass.flume.arms = [1.0; 3];
        let (at, rot) = afloat(BERTH);
        for (k, &i) in who.iter().enumerate() {
            w.players[i].as_mut().unwrap().seat(at + rot * Vec3::new(0.6 - 1.2 * k as f32, BARGE[2] + RADIUS, 0.0), Vec3::X);
        }
        w
    }

    fn stand(w: &mut World, i: usize, far: f32) {
        w.players[i].as_mut().unwrap().seat(shore_at(far) + Vec3::Y * RADIUS, along(far).1);
    }

    fn smash(w: &mut World) {
        let pane = works(w).pane;
        w.level.blocks[pane].remove();
    }

    fn there(w: &World, i: usize) -> f32 {
        beside_water(w.players[i].as_ref().unwrap().pos)
    }

    /// 물에 빠져 방울에 싸인 사람은 `World::falls`에 세지 않으므로 따로 본다.
    fn dry(w: &World) -> bool {
        assert!(w.players.iter().flatten().all(Player::active), "물에 빠졌다 {:?}", [0, 1].map(|i| w.players[i].as_ref().map(|p| p.pos)));
        true
    }

    /// 혼자서도 둘이서도 봇은 물에 한 번도 빠지지 않고, 둘이면 쏟아진 물을 한 배로 탄다.
    #[test]
    fn everyone_rides_the_flood_dry() {
        for camp in [3, 4] {
            for who in ALL {
                let mut w = wake(who, camp, 0.0);
                assert!(run(&mut w, 60 * 60, |w, i| if dry(w) { w.bot(i) } else { Input::IDLE }, |w| works(w).ashore > 0), "{camp} {who:?} {:?}", works(&w));
                assert!(who.iter().all(|&i| aboard(w.players[i].as_ref().unwrap(), quay())), "{camp} {who:?}");
                assert!(run(&mut w, 60 * 10, |w, i| if dry(w) { w.bot(i) } else { Input::IDLE }, |w| w.room() == Some(CASCADE)), "{camp} {who:?}");
            }
        }
    }

    /// 초속 7로 굽은 물길 80을 가고 쏟아지는 물까지 타는 동안, 가만히 서 있든 걷고 구르든 제자리에서 뛰든 두 사람이 난간 안에 있다.
    #[test]
    fn the_barge_spills_nobody() {
        for who in [&[0][..], &[1], &[0, 1]] {
            for mash in 0..3 {
                let mut w = embark(who);
                smash(&mut w);
                let mut seed = 77u32;
                let mut now = [Input::IDLE; 2];
                let (mut most, mut top, mut ticks) = (0f32, 0f32, 0);
                while works(&w).gone < quay() - 0.05 {
                    if mash > 0 && ticks % 12 == 0 {
                        now = [0, 1].map(|_| { seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); let n = seed >> 16; Input { stick: if mash == 1 { Vec2::from_angle(n as f32) } else { Vec2::ZERO }, roll: mash == 1 && n & 3 == 0, jump: mash == 2 && n & 1 == 0, ..Input::IDLE } });
                    }
                    let before = works(&w).gone;
                    w.step(now);
                    ticks += 1;
                    let gone = works(&w).gone;
                    if gone < long()[0] {
                        top = top.max((gone - before) / DT);
                    }
                    for &i in who {
                        let off = off(&w, i);
                        most = most.max((off.x.abs() - BARGE[0]).max(off.z.abs() - BARGE[1]));
                        assert!(off.x.abs() < BARGE[0] && off.z.abs() < BARGE[1] && off.y > BARGE[2] + RADIUS - 0.1, "{who:?} {mash} {gone:.1} {off}");
                    }
                    assert!(ticks < 60 * 30, "{who:?} {mash}");
                }
                println!("{who:?} 마구 {mash}: {ticks}틱, 빠르기 {top:.2}, 난간까지 {most:.2}");
                assert!(top > PACE[0] - 0.05 && w.falls == 0);
            }
        }
    }

    /// 곁에 사람이 서 있기만 하면 빈 배는 매여 있고, 모두 멀리 앞서가면 닫힌 물막이 앞까지 따라 떠내려온다.
    #[test]
    fn an_empty_barge_stays() {
        let mut w = wake(&[0], 3, 0.0);
        w.level.floor_mut().glass.flume.arms = [1.0, 0.0, 0.0];
        (0..200).for_each(|_| w.step([Input::IDLE; 2]));
        assert_eq!(works(&w).gone, BERTH);
        stand(&mut w, 0, 44.0);
        assert!(run(&mut w, 600, |_, _| Input::IDLE, |w| works(w).gone > berth(1) - 0.05));
        (0..60).for_each(|_| w.step([Input::IDLE; 2]));
        assert!((works(&w).gone - berth(1)).abs() < 0.05, "닫힌 물막이를 지났다 {}", works(&w).gone);
    }

    /// 난간의 짝이 앞의 물막이를 모두 먼저 열어, 한번 떠난 배가 마지막 웅덩이까지 멎지 않는다. 널다리는 배가 눕힌다.
    #[test]
    fn the_walker_opens_every_board_first() {
        let mut w = wake(&[0, 1], 3, 0.0);
        let mut left = false;
        while works(&w).gone < LAST - 2.0 {
            w.step([w.bot(0), w.bot(1)]);
            left |= works(&w).speed > 5.0;
            assert!(!left || works(&w).speed > 4.0, "{} 앞에서 멎었다", works(&w).gone);
            assert!(w.time() < 60 * 40, "{:?}", works(&w));
        }
        assert!(works(&w).fell.iter().all(|f| *f >= FALL) && w.falls == 0);
    }

    /// 물 쪽에서는 쐐기가 맞아도 빠지지 않는다. 난간길에서 치면 빠진다.
    #[test]
    fn the_wedge_yields_to_the_walkway_only() {
        let mut w = wake(&[0], 3, 0.0);
        let (at, rot) = afloat(BERTH);
        w.players[0].as_mut().unwrap().seat(at + rot * Vec3::new(0.0, BARGE[2] + RADIUS, 0.0), (wedge(0) - at).with_y(0.0).normalize());
        (0..180).for_each(|_| w.step([Input { attack: true, ..Input::IDLE }, Input::IDLE]));
        assert!(works(&w).arms[0] == 0.0 && w.notices.iter().any(|n| n.event == Event::Cue(8 * 3 + cue::CLANK)));
        stand(&mut w, 0, 6.0);
        assert!(run(&mut w, 120, |_, i| Input { attack: i == 0, ..Input::IDLE }, |w| works(w).arms[0] == 1.0));
    }

    /// 창이 깨져도 배는 둘이 다 탈 때까지 기다리고, 오래 오지 않으면 등의 줄이 데려온다. 이미 물문을 걸어 지난 짝은 기다리지 않는다.
    #[test]
    fn the_flood_waits_for_both() {
        for away in [SIGHT, 60.0, 90.0] {
            let mut w = embark(&[0, 1]);
            w.level.floor_mut().glass.flume.gone = LAST;
            moor(&mut w, afloat(LAST));
            let (at, _) = afloat(LAST);
            w.players[0].as_mut().unwrap().seat(at + Vec3::Y * (BARGE[2] + RADIUS), Vec3::X);
            stand(&mut w, 1, away);
            smash(&mut w);
            (0..200).for_each(|_| w.step([Input::IDLE; 2]));
            assert_eq!((works(&w).gone - LAST).abs() < 0.05, away < WEIR, "{away} {}", works(&w).gone);
            assert!(run(&mut w, 60 * 12, |_, _| Input::IDLE, |w| works(w).ashore > 0), "{away} {}", works(&w).gone);
            assert!(away > WEIR || (0..2).all(|i| aboard(w.players[i].as_ref().unwrap(), quay())), "{away}");
        }
    }

    /// 배도 쐐기도 건드리지 않고 난간길로만 가도 끝에 닿는다. 창만 깨면 된다.
    #[test]
    fn the_walkway_alone_reaches_the_end() {
        for camp in [3, 4] {
            let mut w = wake(&[0], camp, 0.0);
            let press = |w: &World, i: usize| if i > 0 { Input::IDLE } else { Input { dash: dry(w) && works(w).flood == 0 && w.players[0].as_ref().unwrap().pos.distance(sluice().0) < 2.4 && w.tick.is_multiple_of(50), ..forward(w, 0) } };
            assert!(run(&mut w, 60 * 40, press, |w| w.room() == Some(CASCADE)), "{camp} {}", there(&w, 0));
            assert_eq!(w.falls, 0);
        }
    }

    /// 어느 쪽에서 달려들어 창을 깨도 물길로 튕겨 나가지 않는다.
    #[test]
    fn the_burst_spares_the_breaker() {
        for turn in [-0.6f32, -0.3, 0.0, 0.3, 0.6] {
            for far in [1.6, 2.6] {
                let mut w = wake(&[0], 4, 0.0);
                let (foot, face) = sluice();
                let way = Quat::from_rotation_y(turn) * -face;
                w.players[0].as_mut().unwrap().seat(foot - way * far + Vec3::Y * RADIUS, way);
                for t in 0..180 {
                    w.step([Input { dash: t == 8, ..Input::IDLE }, Input::IDLE]);
                }
                let p = w.players[0].as_ref().unwrap();
                assert!(works(&w).flood > 0 && w.falls == 0 && p.active() && p.ground.is_some() && p.pos.y > shore_at(SIGHT).y, "{turn} {far} {} {}", works(&w).flood, p.pos);
            }
        }
    }

    /// 먼저 뭍에 닿은 봇은 짝이 올 때까지 뛰어넘지 않고 뭍에 선다.
    #[test]
    fn the_first_ashore_waits() {
        let mut w = embark(&[0, 1]);
        stand(&mut w, 1, WEIR + 10.0);
        smash(&mut w);
        for _ in 0..300 {
            let press = [Input::IDLE, w.bot(1)];
            w.step(press);
            assert!(w.players[1].as_ref().unwrap().pos.y < shore_at(WEIR + 10.0).y + 2.0);
        }
        assert!(w.falls == 0 && there(&w, 1) > WEIR + 14.0, "{}", there(&w, 1));
    }

    /// 창이 막힌 동안에는 뛰고 달려들고 물탑이나 둑을 돌아도 물문을 넘지 못한다.
    #[test]
    fn nobody_leaps_the_water_gate() {
        for from in [70.0, 76.0, 79.5] {
            for by in [-2.6, 2.65, WALK[0]] {
                for turn in -6..=6 {
                    for late in [6, 14, 26] {
                        let mut w = wake(&[0], 4, 0.0);
                        let at = off_course(from, by, 1.6);
                        let way = Quat::from_rotation_y(turn as f32 * 0.2) * along(WEIR).1;
                        w.players[0].as_mut().unwrap().seat(at, way);
                        for t in 0..90 {
                            // 창 쪽으로는 달려들지 않는다.
                            let heading = w.cameras[0].heading;
                            let stick = Vec2::new(way.dot(heading.cross(Vec3::Y)), way.dot(heading));
                            w.step([Input { stick, jump: t < 20 || (22..50).contains(&t), dash: t == late + 20, ..Input::IDLE }, Input::IDLE]);
                            if works(&w).flood > 0 {
                                break;
                            }
                            let p = w.players[0].as_ref().unwrap();
                            assert!(!p.active() || p.ground.is_none() || there(&w, 0) < WEIR + 0.8, "{from} {by} {turn} {late} {t} {}", p.pos);
                        }
                    }
                }
            }
        }
    }

    /// 둘째 굽이의 난간길에서 물탑 뒤로 뛰고 달려들어도, 닫힌 물문 너머에는 서지 못한다.
    #[test]
    fn nobody_leaps_behind_the_tower() {
        // 물탑 위에 올라섰다가 다시 뛰는 것까지 본다.
        let leap = |w: &mut World, way: Vec3, second: u32, dash: u32| {
            for t in 0..150 {
                let heading = w.cameras[0].heading;
                let stick = Vec2::new(way.dot(heading.cross(Vec3::Y)), way.dot(heading));
                w.step([Input { stick, jump: t < 20 || (second..second + 20).contains(&t) || t > 100, dash: t == dash, ..Input::IDLE }, Input::IDLE]);
                let p = w.players[0].as_ref().unwrap();
                if !p.active() || works(w).flood > 0 {
                    return None;
                }
                if p.ground.is_some() && there(w, 0) > WEIR + 0.8 {
                    return Some(p.pos);
                }
            }
            None
        };
        let over: Vec<_> = std::thread::scope(|all| {
            let parts: Vec<_> = (0..3).map(|part| all.spawn(move || {
                let mut over = vec![];
                for (from, turn) in (32 + 2 * part..=68).step_by(6).flat_map(|from| (0..24).map(move |turn| (from, turn))) {
                    let way = Quat::from_rotation_y(turn as f32 * std::f32::consts::TAU / 24.0) * Vec3::X;
                    for (second, dash) in [(26, 8), (26, 24), (30, 34), (34, 20), (34, 42)] {
                        let mut w = wake(&[0], 4, 0.0);
                        w.players[0].as_mut().unwrap().seat(shore_at(from as f32) + Vec3::Y * RADIUS, way);
                        over.extend(leap(&mut w, way, second, dash).map(|at| (from, turn, second, dash, at)));
                    }
                }
                over
            })).collect();
            parts.into_iter().flat_map(|part| part.join().unwrap()).collect()
        });
        assert!(over.is_empty(), "{} {over:?}", over.len());
    }

    /// 끊긴 데에 어떻게 서 있거나 뛰는 중이어도, 누운 널다리 속에 갇히지 않는다.
    #[test]
    fn the_leaf_buries_nobody() {
        for n in 0..2 {
            for up in [0.2, 0.0, -0.4, -0.9, 1.5] {
                let mut w = wake(&[0], 3, 0.0);
                w.level.floor_mut().glass.flume.fell[n] = FALL - 1;
                let [a, b] = leaf(n);
                w.players[0].as_mut().unwrap().seat(a.midpoint(b) + Vec3::Y * (RADIUS + up), Vec3::X);
                (0..200).for_each(|_| w.step([Input::IDLE; 2]));
                let p = w.players[0].as_ref().unwrap();
                assert!(p.active() && p.ground.is_some() && (p.pos.y - RADIUS - shore_at(beside_water(p.pos)).y).abs() < 0.5, "{n} {up} {}", p.pos);
            }
        }
    }

    /// 셋째 웅덩이의 이정표에서 다시 서면 배도 거기 매여 있고, 지나온 물막이는 열려 있다.
    #[test]
    fn the_barge_waits_at_the_second_camp() {
        let w = wake(&[0], 4, 0.0);
        assert!(works(&w).gone == berth(2) && works(&w).arms == [1.0, 1.0, 0.0]);
        assert!(w.level.ground_below(leaf(1)[0].midpoint(leaf(1)[1]) + Vec3::Y).is_some_and(|g| g.dist < 1.3));
        for who in [&[0][..], &[0, 1]] {
            run_room(FLUME, who);
        }
    }

    /// 물에 빠지면 곁의 난간으로 돌아온다. 끊긴 데로는 돌아오지 않는다.
    #[test]
    fn the_water_gives_back() {
        for far in [12.0, 29.0, 40.0, 49.0, 75.0, 90.0] {
            let mut w = wake(&[0], 3, 0.0);
            w.players[0].as_mut().unwrap().seat(along(far).0 + Vec3::Y * 1.0, Vec3::X);
            (0..240).for_each(|_| w.step([Input::IDLE; 2]));
            let p = w.players[0].as_ref().unwrap();
            assert!(p.active() && p.ground.is_some() && p.pos.distance(shore_at(far)) < 9.0, "{far} {}", p.pos);
        }
    }
}
