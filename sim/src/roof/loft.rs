//! 셋째 방 "그물 짓는 다락". 둥근 돌탑을 그물 짓는 데로 쓰던 자리이고, 둘은 벽을 따라 오른쪽으로 돌아 오른 다음 한가운데의 큰 그물로 뛰어내린다.
//!
//! 처음부터 보이는 것은 건너편 벽 높이 난, 해가 드는 문이다. 장치의 규칙은 하나다: 그물 뭉치가 매달리면 그물이 팽팽해지고, 팽팽한 그물은 사람을 던진다. 던져진 다음 한 번 더 뛴다.
//! 자리는 탑의 가운데 `AXIS`에서 잰다. 각은 앞의 두 방과 같이 재지만 길은 각이 작아지는 쪽으로 오른다. 문은 `G` 쪽에 있고, 고리의 자리는 길을 따라 잰 거리 `s`로 적는다.

use std::sync::LazyLock;

use glam::{Quat, Vec3};

use super::gutter::{self, dry};
use super::{HALF, SHOT, SPANS, THICK, UNDER, board, camp, face};
use crate::camera::{Shot, View, Way};
use crate::level::{Block, Level, Look, SwitchKind};
use crate::rooms::{Bot, slide};
use crate::rpg::{Event, Skill};
use crate::spell::Spell;
use crate::{FLIP_TICKS, GRACE_TICKS, GRAVITY, Input, JUMP_SPEED, Player, RADIUS, World};

pub const AXIS: Vec3 = Vec3::new(224.0, 30.0, 0.0);
/// 문이 난 쪽(156도)과 그 왼쪽. `at`의 `g`와 `lat`이 이 둘을 따라 잰 거리다. 모형의 +z와 +x이기도 하다.
pub const G: Vec3 = Vec3::new(-0.913_545_5, 0.0, -0.406_736_64);
pub const SIDE: Vec3 = Vec3::new(-0.406_736_64, 0.0, 0.913_545_5);
/// 벽 안쪽의 반지름과, 바닥과 벽머리의 높이.
pub const WALL: f32 = 27.0;
pub const PIT: f32 = -6.0;
pub const HEAD: f32 = 32.0;

pub const LOOPS: usize = 11;
/// 큰 그물의 뭉치. 걸려 넘어가면 그물이 팽팽해진다.
pub const BALE: usize = 12;
/// 회오리가 뭉치를 들어 올린 정도.
pub const LIFT: usize = 13;
pub(super) const DOOR: usize = 14;

/// 큰 그물이 놓인 `g`와 반폭, 늘어졌을 때와 팽팽할 때의 높이.
pub const NET: [f32; 2] = [3.5, 13.5];
pub const WIDE: f32 = 4.0;
pub const SLACK: f32 = 12.2;
pub const TAUT: f32 = 13.6;
/// 길의 폭을 채운 작은 그물이 놓인 `s`. 뭉치가 처음부터 매달려 늘 팽팽하다.
pub const MINI: [f32; 2] = [76.0, 81.0];
/// 문턱의 높이와, 문 앞 마루의 끝과 문 안 바닥의 끝의 `g`.
pub const SILL: f32 = 23.1;
pub const DOORWAY: [f32; 2] = [27.0, 32.0];
/// 뭉치가 얹힌 받침의 `g`와, 회오리가 들어 올리는 높이와 뭉치의 반지름.
pub const CUP: f32 = 14.9;
pub const RISE: f32 = 1.6;
pub const BULK: f32 = 0.8;
/// 장갑 일곱 켤레가 걸린 들보의 `g`와 높이.
pub const RAIL: [f32; 2] = [13.9, 17.8];
/// 옆 막의 꼭대기. 이보다 높으면 딛고 문턱까지 오르는 계단이 된다.
pub const SCREEN: f32 = 15.2;
/// 뛰어내리는 마루의 끝의 `g`와 높이.
pub const DIVE: [f32; 2] = [-11.2, 14.6];

/// 작은 그물과 큰 그물이 던지는 빠르기.
const THROW: [f32; 2] = [15.0, 23.5];
/// 이보다 느려져야 두 번째 뜀이 듣는다. 먼저 누른 것은 그때까지 기억한다.
const SLOW: f32 = 10.0;
/// 이만큼 내려서는 것은 떨어진 것이 아니다.
const DROP: f32 = 4.8;
/// 떨어진 사람이 끝에서 이만큼 물러나 다시 선다. 달려가 뛸 자리다.
const RUN_UP: f32 = 7.0;

/// 그물이 던진 자리와 뭉치가 넘어간 자리에서 나는 `Event::Cue`의 번호.
pub const THROWN: u8 = 0;
pub const DROPPED: u8 = 1;

/// 각과 그 자리의 길 가운데의 반지름.
const KEY: [[f32; 2]; 8] = [[-358.0, 18.0], [-300.0, 15.0], [-250.0, 18.0], [-204.0, 18.5], [-158.0, 15.0], [-108.0, 14.5], [-39.0, 17.2], [-8.0, 19.0]];
/// 고리의 길 토막마다의 두 끝의 `s`와 높이. 다섯째가 작은 그물이고, 끝은 `LINE`의 끝에서 자른다.
const DECKS: [[f32; 4]; 7] = [[0.0, 9.0, 0.0, 0.0], [9.0, 19.0, 3.4, 3.4], [32.5, 60.0, 3.8, 4.6], [65.0, 76.0, 8.2, 8.2], [MINI[0], MINI[1], 8.2, 8.2], [81.0, 91.0, 12.2, DIVE[1]], [91.0, 110.0, DIVE[1], DIVE[1]]];

pub fn spot(r: f32, a: f32, y: f32) -> Vec3 {
    super::spot(r, a, y) - super::AXIS + AXIS
}

pub fn at(g: f32, lat: f32, y: f32) -> Vec3 {
    AXIS + G * g + SIDE * lat + Vec3::Y * y
}

/// `at`을 거꾸로 푼 `(lat, y, g)`.
pub fn local(p: Vec3) -> Vec3 {
    let d = p - AXIS;
    Vec3::new(d.dot(SIDE), d.y, d.dot(G))
}

/// 모형의 +z가 문을 보게 돌린다.
pub fn turn() -> Quat {
    Quat::from_rotation_y(face(G))
}

/// 각 `a`(-8도에서 -358도)에서 길 가운데의 반지름.
pub fn rad(a: f32) -> f32 {
    let n = KEY.partition_point(|k| k[0] < a).clamp(1, KEY.len() - 1);
    let [[from, r], [to, far]] = [KEY[n - 1], KEY[n]];
    r + (far - r) * crate::camera::smooth(((a - from) / (to - from)).clamp(0.0, 1.0))
}

/// 고리의 가운데 선. `s`와 그 자리다. 끝은 오른쪽으로 굽어 문을 바라본다.
static LINE: LazyLock<Vec<(f32, Vec3)>> = LazyLock::new(|| {
    const BEND: f32 = 5.5;
    let on = |k: usize| { let a = -39.0 - k as f32 * 0.4; spot(rad(a), a, 0.0) };
    // 거기서부터 굽으면 문의 축에 꼭 맞게 닿는 데까지 돈다.
    let lands = |k: usize| k as f32 * 0.4 > 289.0 && -local(on(k)).x <= BEND * (1.0 - G.dot((on(k + 1) - on(k)).normalize()));
    let mut line: Vec<Vec3> = (0..).take_while(|&k| !lands(k)).map(on).collect();
    let last = line[line.len() - 1];
    let way = (last - line[line.len() - 2]).normalize();
    let middle = last + way.cross(Vec3::Y) * BEND;
    line.extend((1..=24).map(|k| middle + Quat::from_rotation_y(-way.angle_between(G) * k as f32 / 24.0) * (last - middle)));
    let mut s = 0.0;
    let gone = std::iter::once(0.0).chain(line.windows(2).map(|w| { s += w[0].distance(w[1]); s })).collect::<Vec<_>>();
    gone.into_iter().zip(line).map(|(s, p)| (s, p + Vec3::Y * height(s))).collect()
});

/// `s`에서 길의 높이. 끊긴 데는 앞 토막의 높이다.
pub fn height(s: f32) -> f32 {
    let [from, to, low, high] = DECKS.into_iter().rev().find(|d| s >= d[0]).unwrap_or(DECKS[0]);
    low + (high - low) * ((s - from) / (to - from)).clamp(0.0, 1.0)
}

/// 고리의 길이.
pub fn end() -> f32 {
    LINE[LINE.len() - 1].0
}

/// `s`에서 길 가운데의 윗면.
pub fn on(s: f32) -> Vec3 {
    let n = LINE.partition_point(|p| p.0 < s).clamp(1, LINE.len() - 1);
    let ((from, a), (to, b)) = (LINE[n - 1], LINE[n]);
    a.lerp(b, ((s - from) / (to - from)).clamp(0.0, 1.0)).with_y(AXIS.y + height(s))
}

/// `s`에서 오르는 사람의 앞과, 벽 쪽인 왼쪽.
pub fn ways(s: f32) -> [Vec3; 2] {
    let front = (on(s + 0.1) - on(s - 0.1)).with_y(0.0).normalize();
    [front, Vec3::Y.cross(front)]
}

/// 발이 `p`인 사람에게 가장 가까운 `s`와, 길 가운데에서 옆으로 벗어난 거리.
pub(crate) fn along(p: Vec3) -> (f32, f32) {
    let near = LINE.iter().min_by(|a, b| a.1.distance_squared(p).total_cmp(&b.1.distance_squared(p))).expect("비지 않았다");
    (near.0, (near.1 - p).with_y(0.0).length())
}

/// 고리의 토막 하나를 널 길이로 나눈 점들.
fn run([from, to, low, high]: [f32; 4]) -> Vec<Vec3> {
    let to = to.min(end());
    let count = ((to - from) / 1.6).ceil();
    let on = |t: f32| on(from + (to - from) * t).with_y(AXIS.y + low + (high - low) * t);
    (0..=count as usize).map(|k| on(k as f32 / count)).collect()
}

/// 홍예에서 고리까지 왼쪽으로 굽는 길.
fn porch() -> [Vec<Vec3>; 2] {
    const BEND: f32 = 6.0;
    let (first, [way, left]) = (LINE[0].1, { let way = (LINE[1].1 - LINE[0].1).normalize(); [way, Vec3::Y.cross(way)] });
    let middle = first + left * BEND;
    let bend: Vec<Vec3> = (0..=10).rev().map(|k| middle + Quat::from_rotation_y(-way.angle_between(G) * k as f32 / 10.0) * (first - middle)).collect();
    [vec![at(-38.0, 0.0, 0.0), bend[0]], bend]
}

/// 이어진 널길의 토막들. 반폭은 `HALF`다. 작은 그물은 빠졌다.
pub fn decks() -> Vec<Vec<Vec3>> {
    porch().into_iter().chain(DECKS.into_iter().filter(|d| d[0] != MINI[0]).map(run)).collect()
}

/// 작은 그물의 가운데 선. 반폭은 `HALF`다.
pub fn mini() -> Vec<Vec3> {
    run(DECKS[4])
}

/// 긴 틈의 건너편에서 벽 쪽 반만 더 길게 나온 널의 두 끝과 반폭. 벽 쪽으로 돌아가는 사람의 틈이 더 길지 않게 한다.
pub fn plank() -> ([Vec3; 2], f32) {
    ([30.5, 32.8].map(|s| (on(s) + ways(32.0)[1] * HALF / 2.0).with_y(AXIS.y + DECKS[2][2])), HALF / 2.0)
}

/// 매끈한 턱의 밑동 가운데와 높이와 오르는 쪽.
pub fn steps() -> [(Vec3, f32, Vec3); 3] {
    [(9.0, -1.0, 3.4), (65.0, 3.0, 8.2), (81.0, 7.5, 12.2)].map(|(s, low, high)| (on(s).with_y(AXIS.y + low), high - low, ways(s + 0.2)[0]))
}

/// 홍예에서 문 안까지의 길. 곧게 선 마디에서 던져진 사람도 앞을 본다.
pub static ROAD: LazyLock<Vec<Vec3>> = LazyLock::new(|| {
    let mut road: Vec<Vec3> = porch().into_iter().chain(DECKS.map(run)).flatten().collect();
    road.extend([at(NET[0], 0.0, TAUT), at(10.5, 0.0, TAUT), at(10.55, 0.0, SILL), at(31.0, 0.0, SILL)]);
    road.dedup_by(|a, b| a.distance(*b) < 0.01);
    road
});

/// 그물의 앞과 두 옆에 늘어뜨린 막의 가운데와 반(`lat`, y, `g`). 돌려 놓는 각은 `turn`이다.
pub fn screens() -> [(Vec3, Vec3); 3] {
    let middle = NET[0].midpoint(NET[1]);
    let side = |lat: f32| (at(middle, lat, SLACK.midpoint(SCREEN)), Vec3::new(0.15, (SCREEN - SLACK) / 2.0, (NET[1] - NET[0]) / 2.0));
    [(at(NET[1] + 0.15, 0.0, 17.35), Vec3::new(WIDE, 5.15, 0.15)), side(WIDE + 0.15), side(-WIDE - 0.15)]
}

/// 큰 그물의 뭉치가 받침에 얹혔을 때의 가운데.
pub fn bale() -> Vec3 {
    at(CUP, 0.0, SLACK + BULK)
}

/// 처음부터 매달린 작은 뭉치의 가운데와, 그 줄을 넘긴 기둥의 발과 머리. 길의 안쪽 허공이라 달려오며 내내 보인다.
pub fn small_bale() -> (Vec3, [Vec3; 2]) {
    let (middle, out) = (on(80.0).with_y(AXIS.y), -ways(80.0)[1]);
    (middle + out * 3.4 + Vec3::Y * 11.0, [PIT, 14.0].map(|y| middle + out * 4.8 + Vec3::Y * y))
}

/// 큰 그물을 매고 문턱 앞을 받친 기둥 넷의 발과 머리. 앞의 둘은 그물에 선 사람을 가리지 않게 그물 높이에서 멈추고, 뒤의 둘은 문 앞 마루까지 선다. 그 사이에 멈춘 꼭대기가 있으면 딛고 오른다.
pub fn frame() -> [[Vec3; 2]; 4] {
    [(NET[0], 1.0, TAUT + 0.2), (NET[0], -1.0, TAUT + 0.2), (RAIL[0], 1.0, SILL - 0.6), (RAIL[0], -1.0, SILL - 0.6)].map(|(g, side, top)| [PIT, top].map(|y| at(g, side * 4.4, y)))
}

/// 틀의 가로장 넷의 두 끝: 장갑이 걸린 들보, 그물 앞을 묶은 것, 그물의 두 옆. 옆의 둘은 돌아보는 화면을 가리지 않게 낮다.
pub fn ties() -> [[Vec3; 2]; 4] {
    let across = |[g, y]: [f32; 2]| [-4.4, 4.4].map(|lat| at(g, lat, y));
    let side = |lat: f32| [NET[0], RAIL[0]].map(|g| at(g, lat, 12.6));
    [across(RAIL), across([NET[0], 11.2]), side(4.4), side(-4.4)]
}

/// 널길을 받친 기둥의 발과 머리. 뛰어내리는 마루의 바깥쪽은 들어오는 화면이 지나는 데라, 벽으로 건너간 들보가 받친다.
pub fn posts() -> impl Iterator<Item = [Vec3; 2]> {
    let spots = [0.6, 6.0, 12.0, 18.4, 33.2, 39.0, 45.0, 51.0, 59.4, 65.8, 71.0, 75.8, 82.0, 88.0, 94.0, 98.5];
    let feet = spots.into_iter().flat_map(|s| [1.0, -1.0].map(|side| (s, side))).filter(|&(s, side)| s < 91.0 || side < 0.0);
    let feet = feet.map(|(s, side)| on(s) + ways(s)[1] * side * (HALF - 0.2) - Vec3::Y * (THICK + 0.05));
    feet.map(|top| [top.with_y(AXIS.y + PIT), top])
}

/// 널길에서 벽으로 건너간 들보와, 문 앞 마루를 벽에 받친 버팀목의 두 끝. 들보는 널 밑에 있어 딛을 턱이 되지 않는다.
pub fn beams() -> impl Iterator<Item = [Vec3; 2]> {
    let ring = [6.0, 12.0, 18.4, 39.0, 45.0, 51.0, 59.4, 65.8, 71.0, 75.8, 82.0, 88.0, 94.0, 98.5].into_iter().map(|s| {
        let from = on(s) + ways(s)[1] * (HALF - 0.4) - Vec3::Y * (THICK + 0.12);
        let out = (from - AXIS).with_y(0.0);
        [from, from + out.normalize() * (WALL + 0.2 - out.length())]
    });
    ring.chain([3.6, -3.6].map(|lat| [at(15.0, lat, SILL - 0.75), at(WALL - 0.4, lat, 14.8)]))
}

/// 이정표의 등이 선 자리. 길의 벽 쪽 옆이다.
pub fn lanterns() -> [Vec3; 3] {
    [at(-30.0, 2.3, 0.0), on(38.0) + ways(38.0)[1] * 2.0, on(94.0) + ways(94.0)[1] * 2.0]
}

/// 이정표 말고 등이 걸린 자리의 발치: 홍예의 둘, 장갑의 들보, 뭉치의 받침.
pub fn lamps() -> [Vec3; 4] {
    [at(-26.4, 3.4, 0.0), at(-26.4, -3.4, 0.0), at(RAIL[0], 3.2, RAIL[1]), at(15.9, 1.45, SLACK)]
}

/// 큰 그물이 팽팽한 정도. 작은 그물은 늘 1이다.
pub fn tight(l: &Level) -> f32 {
    dry(l, BALE)
}

/// 뭉치가 받침에서 들린 정도.
pub fn lift(l: &Level) -> f32 {
    dry(l, LIFT)
}

fn road(shot: Shot) -> View {
    View::Chase { way: Way::Road(&ROAD), shot }
}

/// 두 끝을 잇는 굵기 `half`의 기둥.
fn pole(l: &mut Level, [a, b]: [Vec3; 2], half: f32) {
    l.blocks.push(Block { center: a.midpoint(b), half: Vec3::new(half, a.distance(b) / 2.0, half), rot: Quat::from_rotation_arc(Vec3::Y, (b - a).normalize()), look: Look::Unseen });
}

pub(super) fn level(l: &mut Level) {
    let v = Vec3::new;
    // `g`와 `lat`의 폭과 높이로 놓는 상자.
    let boxed = |l: &mut Level, [near, far]: [f32; 2], [right, left]: [f32; 2], [low, high]: [f32; 2], look: Look| {
        let half = v((left - right) / 2.0, (high - low) / 2.0, (far - near) / 2.0);
        l.blocks.push(Block { center: at(near.midpoint(far), right.midpoint(left), low.midpoint(high)), half, rot: turn(), look });
        l.blocks.len() - 1
    };
    let both = |half: f32| [-half, half];

    for run in decks().into_iter().chain([mini()]) {
        for (n, ends) in run.windows(2).enumerate() {
            // 비탈에서 겹친 널은 발에 걸리는 턱이 된다. 굽은 데만 겹친다.
            let over = if n == 0 || (ends[0].y - ends[1].y).abs() > 0.15 { 0.0 } else { 0.2 };
            board(l, [ends[0], ends[1]], HALF, over, Look::Stage);
        }
    }
    let (ends, half) = plank();
    board(l, ends, half, 0.0, Look::Stage);
    for (foot, high, way) in steps() {
        l.blocks.push(Block { center: foot + way * 0.12 + Vec3::Y * (high / 2.0 - 0.01), half: v(HALF, high / 2.0, 0.3), rot: Quat::from_rotation_y(face(way)), look: Look::Stage });
    }

    let net = boxed(l, NET, both(WIDE), [SLACK - 0.2, SLACK], Look::Stage);
    slide(l, BALE, net, Vec3::Y * (TAUT - SLACK), true);
    boxed(l, [13.8, 16.2], both(1.6), [SLACK - 0.3, SLACK], Look::Stage);
    let load = boxed(l, [CUP - BULK, CUP + BULK], both(BULK), [SLACK, SLACK + BULK * 2.0], Look::Unseen);
    slide(l, LIFT, load, Vec3::Y * RISE, false);
    for (center, half) in screens() {
        l.blocks.push(Block { center, half, rot: turn(), look: Look::Barrier });
    }
    boxed(l, [NET[1], DOORWAY[0]], both(WIDE), [SILL - 0.6, SILL], Look::Stage);
    boxed(l, DOORWAY, both(3.0), [SILL - 0.6, SILL], Look::Stage);
    // 문 밖 돌계단참의 난간. 먼저 온 사람이 앞을 눌러도 떨어지지 않는다.
    boxed(l, [31.7, 32.0], both(3.0), [SILL, 31.5], Look::Barrier);

    // 돌탑. 홍예와 문이 난 데만 뚫렸다.
    for a in (0..60).map(|n| n as f32 * 6.0 + 3.0) {
        let mut wall = |low: f32, high: f32| l.blocks.push(Block { center: spot(WALL + 0.5, a, low.midpoint(high)), half: v(0.5, (high - low) / 2.0, (WALL + 1.0) * 3f32.to_radians().tan()), rot: Quat::from_rotation_y(a.to_radians()), look: Look::Stage });
        let hole = [([333.0, 339.0], -0.4, 8.0), ([153.0, 159.0], SILL - 0.6, 31.5)].into_iter().find(|h| h.0.contains(&a));
        let Some((_, low, high)) = hole else { wall(PIT, HEAD); continue };
        wall(PIT, low);
        wall(high, HEAD);
    }
    l.disc(AXIS + Vec3::Y * PIT, WALL, 0.0, 1.0);
    for (r, y) in [(27.0, HEAD), (20.0, 35.0), (13.0, 38.0)] {
        for a in (0..30).map(|n| n as f32 * 12.0 + 6.0) {
            l.blocks.push(Block { center: spot(r - 3.5, a, y + 0.5), half: v(3.6, 0.5, r * 6f32.to_radians().tan()), rot: Quat::from_rotation_y(a.to_radians()), look: Look::Stage });
        }
    }
    boxed(l, both(7.0), both(7.0), [41.0, 42.0], Look::Stage);
    for lat in [[-3.9, -2.9], [2.9, 3.9]] {
        boxed(l, [-41.0, -27.0], lat, [-2.2, 8.2], Look::Stage);
    }
    boxed(l, [-41.0, -27.0], both(4.0), [8.0, 8.7], Look::Stage);
    boxed(l, [-32.8, -32.5], both(2.9), [0.0, 8.0], Look::Barrier);

    let (small, post) = small_bale();
    posts().for_each(|p| pole(l, p, 0.12));
    beams().for_each(|p| pole(l, p, 0.12));
    frame().into_iter().for_each(|p| pole(l, p, 0.2));
    ties().into_iter().for_each(|p| pole(l, p, 0.12));
    pole(l, post, 0.12);
    l.wall(small - Vec3::splat(0.55), small + Vec3::splat(0.55), Look::Unseen);

    l.switch(SwitchKind::Orb(Skill::DoubleJump), LOOPS, on(3.0) + Vec3::Y * 1.2);
    l.switch(SwitchKind::Landing, BALE, at(CUP, 0.0, SLACK));
    l.switch(SwitchKind::Landing, LIFT, at(CUP, 0.0, SLACK));
    l.switch(SwitchKind::Landing, DOOR, at(30.0, 0.0, SILL));

    l.passage([(gutter::AXIS + v(-14.0, 30.0, 9.0), Vec3::NEG_Z), (at(-31.0, 0.0, 0.0), G)], None, Some(gutter::DOOR));
    l.casting(2);
    let floor = l.floor_mut();
    floor.coins.extend(coins());
    floor.camps.extend([at(-31.0, 0.0, 0.0), on(37.0), on(93.0)].map(camp));

    let zone = |l: &mut Level, middle: Vec3, half: Vec3, view: View| l.shot(middle - half, middle + half, view);
    zone(l, at(-32.0, 0.0, 3.0) + Vec3::X * 2.0, v(7.0, 4.0, 4.0), road(Shot { up: 0.9, aim: 2.6, ..UNDER }));
    // 그물에 선 사람에게 앞의 막 너머로 문턱까지 보인다. 이보다 높이면 뛰어내리는 도중에 화면이 홱 바뀐다.
    zone(l, at(8.5, 0.0, 12.75), v(6.0, 1.25, 6.0), road(Shot { back: 13.0, up: 2.0, aim: 4.5, ..SHOT }));
    // 문턱에서 두 번 뛰어도 화면이 지붕을 뚫지 않는다.
    zone(l, at(23.0, 0.0, 27.0), v(9.0, 4.0, 6.0), road(Shot { up: 1.8, ..SHOT }));
    // 부서진 계단 위에서 두 번 뛰면 그물의 길이 더 가까워져 화면이 뒤로 돈다. 고리만 본다.
    let ring = View::Chase { way: Way::Road(&ROAD[..ROAD.len() - 4]), shot: SHOT };
    l.shot(AXIS + v(-16.0, -8.0, -26.0), AXIS + v(14.0, 21.0, -10.5), ring);
    l.shot(v(SPANS[2][0] - 5.0, 20.0, -45.0), v(SPANS[2][1] + 5.0, 80.0, 45.0), road(SHOT));
    [gutter::DOOR, BALE, DOOR].into_iter().for_each(|group| l.beat(group, 0, road(SHOT)));
    // 해가 드는 문을 마주 본 다음, 뛰어내리는 마루의 옆을 지나 홍예에 선 두 사람의 등 뒤로 물러난다. 더 낮거나 먼 데서는 문턱이 문을 가린다.
    let play = road(Shot { up: 0.9, aim: 2.6, ..UNDER }).pose(at(-29.8, 0.0, RADIUS), G);
    l.floor_mut().reveals.push((2, View::Rail { run: [Vec3::ZERO; 2], eye: [at(4.0, 6.5, 24.0), play.eye], look: [at(27.0, 0.0, 25.5), play.target], lens: play.lens }));
}

/// 동전은 두 번 뛰는 때를 그린다. 첫 뜀의 꼭대기와 그 위, 틈 위의 두 고개, 던져진 다음의 모서리다.
fn coins() -> [Vec3; 8] {
    let over = |s: f32, y: f32| on(s).with_y(AXIS.y + y);
    // 뛰면 굽은 길을 곧게 가로지르므로 틈 위의 넷은 길의 안쪽에 있다.
    let inner = |s: f32, y: f32, off: f32| over(s, y) - ways(s)[1] * off;
    [over(8.2, 3.2), over(9.6, 5.4), inner(21.4, 6.4, 0.3), inner(24.0, 7.4, 0.7), inner(26.7, 9.3, 0.8), inner(29.3, 10.0, 0.6), over(81.0, 13.2), at(13.0, 0.0, 24.6)]
}

/// 떨어지는 것이 아니라 바로 밑의 길로 내려서는 중인지. 기둥과 들보는 길이 아니다.
pub(super) fn lands(l: &Level, p: Vec3, from: f32) -> bool {
    (SPANS[2][0]..SPANS[3][0]).contains(&p.x) && l.ground_below(p).is_some_and(|g| g.look == Look::Stage && p.y - g.dist > from - DROP)
}

/// 떨어진 사람이 다시 설 자리를 달려 뛸 만큼 물린다. 그물에서는 가운데의, 팽팽해져도 그 위인 높이다.
pub(super) fn retreat(p: &mut Player) {
    let safe = local(p.safe);
    if (11.0..SILL).contains(&safe.y) && (0.0..16.0).contains(&safe.z) {
        p.safe = at(8.5, 0.0, TAUT + RADIUS);
        return;
    }
    let (s, _) = along(p.safe - Vec3::Y * RADIUS);
    let edge = [9.0, 19.0, 60.0, MINI[1], end()].into_iter().find(|e| s <= *e).unwrap_or(end());
    if s > edge - RUN_UP && (p.safe.y - RADIUS - on(s).y).abs() < 1.0 {
        p.safe = on(edge - RUN_UP) + Vec3::Y * RADIUS;
    }
}

/// 큰 그물 위의 허공인지. 높이는 보지 않는다.
fn over(p: Vec3) -> bool {
    let p = local(p);
    (p.z - 8.5).abs() < 5.4 && p.x.abs() < 4.3
}

/// 아직 던지지 않는 큰 그물에 선 사람인지.
pub(super) fn waits(l: &Level, p: Vec3) -> bool {
    tight(l) < 1.0 && over(p) && (SLACK - 0.1..TAUT + 1.0).contains(&(local(p).y - RADIUS))
}

pub(super) fn step(w: &mut World) {
    if w.room() != Some(2) {
        return;
    }
    let (tick, solo, doubles) = (w.tick, w.lone(), w.can(Skill::DoubleJump));
    let (lifted, t) = (lift(&w.level), tight(&w.level));
    let cup = at(CUP, 0.0, TAUT);
    let mut lit = w.level.group_on(BALE, tick);
    if !lit {
        // 그물 둘레의 회오리는 뭉치 밑으로 미끄러져 간다. 이미 들고 있던 뭉치에는 새 회오리가 바로 붙는다.
        let mut held = false;
        let near = |p: Vec3| { let p = local(p); (0.0..17.0).contains(&p.z) && p.x.abs() < 8.0 && (11.0..20.0).contains(&p.y) };
        if let Some(x) = w.level.floor_mut().spells.whirl.as_mut().filter(|x| near(x.wind.pos)) {
            let to = cup - x.wind.pos;
            x.wind.pos += if lifted > 0.0 || to.length() < 0.15 { to } else { to * 0.25 };
            held = x.wind.pos.distance(cup) < 0.5;
        }
        let light = |l: &mut Level, group: usize, until: u32| l.switches.iter_mut().filter(|s| s.group == group).for_each(|s| s.on_until = until);
        if held {
            light(&mut w.level, LIFT, tick + 1);
        }
        // 다 들린 뭉치만 돌풍에 받침을 넘는다. 아래층에서 분 것은 닿지 않고, 막에 기댄 사람은 옆을 보고 있기도 하다.
        let blows = |p: &Player| {
            let to = (cup - p.pos).with_y(0.0);
            p.active() && p.cast.is_some_and(|(s, at)| s == Spell::Gust && at + 1 >= tick) && to.length() < 10.0 && (p.pos.y - cup.y).abs() < 3.0 && to.normalize().dot(p.facing) > -0.2
        };
        if held && lifted >= 1.0 && w.players.iter().flatten().any(blows) {
            light(&mut w.level, BALE, u32::MAX);
            w.level.floor_mut().spells.whirl = None;
            w.notify(Event::Cue(DROPPED), bale());
            lit = true;
        }
    }

    // 팽팽해진 그물 밑에 남은 자리로는 아무도 돌아오지 않는다. 함께하는 짝도 여기에 선다.
    if lit {
        for p in w.players.iter_mut().flatten().filter(|p| over(p.safe) && (SLACK..TAUT + RADIUS).contains(&local(p.safe).y)) {
            p.safe.y = AXIS.y + TAUT + RADIUS;
        }
    }

    let mut thrown = vec![];
    for p in w.players.iter_mut().flatten().filter(|p| p.active()) {
        let feet = p.pos.y - RADIUS - AXIS.y;
        // 뭉치가 넘어가기 전에는 바람을 어떻게 이어 타도 문턱 밑에서 멎는다. 뛰기만 해서는 이 높이에 닿지 않는다.
        if !lit && feet < SILL - 0.1 {
            p.vel.y = p.vel.y.min((2.0 * GRAVITY * (SILL - 0.6 - feet).max(0.0)).sqrt());
        }
        if over(p.pos) && !lit && feet < SLACK + 0.6 {
            // 늘어진 그물은 튀는 힘을 삼킨다. 뜨면 2P의 회오리가 설 땅을 잃는다. 막이 없는 뒤로도 밀리지 않는다.
            if p.flung[0] {
                p.vel.y = p.vel.y.min(0.0);
                p.vel -= G * p.vel.dot(G).min(0.0);
            }
            // 혼자서는 한 손으로 두 바람을 번갈아 부른다.
            if solo {
                p.spell_wait = p.spell_wait.min(8);
            }
        }
        let top = SLACK + (TAUT - SLACK) * t;
        if over(p.pos) && lit && t < 1.0 && p.vel.y <= 0.5 && feet < top + 0.05 {
            let by = Vec3::Y * (top - feet);
            p.pos += by;
            p.borne += by;
        }
        if p.ground.is_some() {
            let small = || { let (s, off) = along(p.pos - Vec3::Y * RADIUS); (feet - DECKS[4][2]).abs() < 0.1 && (MINI[0]..=MINI[1]).contains(&s) && off < HALF + 0.05 };
            let speed = if t >= 1.0 && over(p.pos) && (feet - TAUT).abs() < 0.2 { THROW[1] } else if small() { THROW[0] } else { 0.0 };
            if speed > 0.0 {
                p.vel.y = speed;
                (p.ground, p.coyote, p.jump_rising, p.flung[1]) = (None, 0, false, true);
                thrown.push(p.pos);
            }
        }
        if p.flung[1] {
            p.air_jump = doubles && p.vel.y <= SLOW;
            p.flung[1] = p.vel.y > SLOW;
            if p.flung[1] && p.jump_buffer > 0 {
                p.jump_buffer = GRACE_TICKS;
            } else if p.air_jump && p.jump_buffer > 0 {
                // 버튼은 벌써 떼었기 쉬우므로, 뗀 버튼에 깎이지 않게 여기서 뛴다.
                p.vel.y = JUMP_SPEED * w.level.spring;
                (p.jump_buffer, p.air_jump, p.jump_rising, p.flip) = (0, false, false, FLIP_TICKS);
            }
        }
    }
    thrown.into_iter().for_each(|at| w.notify(Event::Cue(THROWN), at));

    // 고리를 뛰어넘어도 두 번 뛰기는 배운다. 그러지 않으면 첫 턱 앞에서 되돌아와야 한다.
    if w.players.iter().flatten().any(|p| p.active() && along(p.pos).0 > 6.0)
        && let Some(s) = w.level.switches.iter_mut().find(|s| s.group == LOOPS && s.on_until == 0)
    {
        s.on_until = u32::MAX;
        let at = s.pos;
        w.party.learn(Skill::DoubleJump);
        w.notify(Event::Learned(Skill::DoubleJump), at);
    }
    if w.met(|p| { let at = local(p.pos); p.active() && at.z > 28.5 && at.y > 22.0 }) {
        w.level.switches.iter_mut().filter(|s| s.group == DOOR).for_each(|s| s.on_until = u32::MAX);
        w.go(crate::shop::Way::Passage(2, 1), Vec3::INFINITY, Vec3::Z);
    }
}

/// 늘어진 그물에서 앞을 누른 채 쓰는 스킬. 뭉치가 다 들렸을 때만 분다.
pub(super) fn spells(w: &World, i: usize) -> Input {
    let Some(p) = w.players[i].as_ref().filter(|p| p.active() && p.ground.is_some() && waits(&w.level, p.pos)) else { return Input::default() };
    let b = Bot::new(w, i, p);
    let whirl = w.level.floor.as_ref().and_then(|f| f.spells.whirl.as_ref()).is_some_and(|x| over(x.wind.pos) || x.wind.pos.distance(at(CUP, 0.0, TAUT)) < 1.0);
    if b.on(BALE) {
        Input::default()
    } else if b.casts(Spell::Whirl) && !whirl {
        b.cast(Spell::Whirl, true)
    } else if b.casts(Spell::Gust) && lift(&w.level) >= 1.0 {
        b.cast(Spell::Gust, true)
    } else {
        Input::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camera::nearest;
    use crate::castle::Place;
    use glam::Vec2;

    const AHEAD: Input = Input { stick: Vec2::Y, ..Input::IDLE };

    /// 이정표 `camp`(7부터)에서 깨어난 사람들. 첫 화면은 이미 보았다.
    fn enter(players: &[usize], camp: usize) -> World {
        let mut w = World::new(Level::of(Place::Roof));
        w.story = false;
        w.level.floor_mut().camp = Some(camp);
        w.level.floor_mut().visited = vec![true; 4];
        w.party.learn(Skill::Wind);
        players.iter().for_each(|&i| w.join(i));
        w.cut_cameras();
        w
    }

    /// 두 번 뛰기를 이미 배운 사람들.
    fn learned(players: &[usize]) -> World {
        let mut w = enter(players, 7);
        w.party.learn(Skill::DoubleJump);
        w.level.switches.iter_mut().filter(|s| s.group == LOOPS).for_each(|s| s.on_until = u32::MAX);
        w
    }

    fn seat(w: &mut World, i: usize, foot: Vec3, to: Vec3) {
        w.players[i].as_mut().unwrap().seat(foot + Vec3::Y * (RADIUS + 0.02), to);
    }

    /// 고리의 `s`에 벽 쪽으로 `off`만큼 비켜 세운다.
    fn ring(w: &mut World, i: usize, s: f32, off: f32) {
        let [front, left] = ways(s);
        seat(w, i, on(s) + left * off, front);
    }

    fn body(w: &World, i: usize) -> Vec3 {
        local(w.players[i].as_ref().unwrap().pos)
    }

    fn feet(w: &World, i: usize) -> f32 {
        body(w, i).y - RADIUS
    }

    fn player(w: &World, i: usize) -> &Player {
        w.players[i].as_ref().unwrap()
    }

    fn stands(w: &World, i: usize) -> bool {
        player(w, i).ground.is_some()
    }

    /// 길에서 오른쪽으로 `off`만큼 비켜 앞으로 가는 스틱.
    fn steer(w: &World, i: usize, off: f32) -> Vec2 {
        let p = player(w, i);
        let have = (p.pos - nearest(&ROAD, p.pos).1).dot(w.cameras[i].right());
        Vec2::new(((off - have) * 0.35).clamp(-0.5, 0.5), 1.0)
    }

    /// `to` 쪽으로 끝까지 기울인 스틱.
    fn toward(w: &World, i: usize, to: Vec3) -> Vec2 {
        let (to, c) = (to.with_y(0.0).clamp_length_max(1.0), &w.cameras[i]);
        Vec2::new(to.dot(c.right()), to.dot(c.heading))
    }

    fn released(w: &World) -> bool {
        w.level.group_on(BALE, w.tick.max(1))
    }

    fn release(w: &mut World) {
        w.level.switches.iter_mut().filter(|s| s.group == BALE).for_each(|s| s.on_until = u32::MAX);
        w.level.gates.iter_mut().filter(|g| g.group == BALE).for_each(|g| g.t = 1.0);
        w.step([Input::IDLE; 2]);
    }

    struct Luck(u32);

    impl Luck {
        fn new(seed: u32) -> Self {
            let mut luck = Self(seed * 92_821 + 7);
            (0..5).for_each(|_| _ = luck.below(9));
            luck
        }

        fn below(&mut self, most: u32) -> u32 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 17;
            self.0 ^= self.0 << 5;
            self.0 % most
        }
    }

    /// 앞을 누르고, 첫 뜀에서 `tau`틱 뒤에 다시 누르는 손. `mash`면 던져진 다음에는 되는 대로 두드린다.
    struct Hand {
        off: f32,
        tau: u32,
        mash: bool,
        leapt: u32,
        twice: bool,
    }

    impl Hand {
        fn new(off: f32, tau: u32, mash: bool) -> Self {
            Self { off, tau, mash, leapt: 0, twice: false }
        }

        fn input(&mut self, w: &World, i: usize) -> Input {
            let (p, at) = (player(w, i), body(w, i));
            let stick = steer(w, i, self.off);
            if waits(&w.level, p.pos) {
                return Input { stick: Vec2::Y, ..spells(w, i) };
            }
            let hole = |far: f32| w.level.ground_below(p.pos + w.cameras[i].heading * far).is_none_or(|g| g.dist > RADIUS + 1.2);
            let face = w.level.blocks.iter().any(|b| b.look == Look::Stage && b.ray(p.pos + Vec3::Y * 0.6, w.cameras[i].heading).is_some_and(|(far, _)| far < 1.6));
            let gone = w.tick - self.leapt;
            let jump = if p.flung[1] || p.ground.is_none() && at.y > TAUT + 0.5 && (0.0..NET[1]).contains(&at.z) {
                if self.mash { w.tick % 20 < 12 } else { !p.flung[1] && p.vel.y < 3.0 }
            } else if p.ground.is_some() {
                let now = !p.held.jump && (hole(0.6) || face);
                if now {
                    // 좁은 틈은 한 번에 넘는다.
                    self.twice = face || (3..29).map(|k| k as f32 * 0.25).all(hole);
                    self.leapt = w.tick;
                }
                now
            } else if self.twice && gone >= self.tau {
                gone > self.tau
            } else {
                p.vel.y > 0.0
            };
            Input { stick, jump, ..Input::IDLE }
        }
    }

    /// 앞과 뛰기와 바람만으로 어느 이정표에서든, 누구로든, 길의 어느 쪽에서든 끝난다. 두 번째 뜀을 서둘러 눌러도 늦게 눌러도 떨어지지 않는다.
    #[test]
    fn running_jumping_and_blowing_reach_the_door() {
        let mut slow = 0;
        for camp in 7..10 {
            for players in [&[0][..], &[1], &[0, 1]] {
                for off in [-1.7, 0.0, 1.7] {
                    for (n, tau) in [6, 8, 11, 15, 20, 25, 30, 35, 40, 45].into_iter().enumerate() {
                        let mut w = enter(players, camp);
                        if camp > 7 {
                            w.party.learn(Skill::DoubleJump);
                        }
                        let mut hands = [Hand::new(off, tau, n % 2 == 0), Hand::new(-off * 0.6, tau, n % 2 == 0)];
                        while w.room() == Some(2) {
                            assert!(w.time() < 60 * 40, "{camp} {players:?} {off} {tau} {:?}", players.iter().map(|&i| body(&w, i)).collect::<Vec<_>>());
                            let mut inputs = [Input::IDLE; 2];
                            players.iter().for_each(|&i| inputs[i] = hands[i].input(&w, i));
                            w.step(inputs);
                            for &i in players {
                                assert!(player(&w, i).active(), "{camp} {players:?} {off} {tau} {}틱 {}", w.tick, body(&w, i));
                            }
                        }
                        slow = slow.max(w.time());
                    }
                }
            }
        }
        println!("가장 느린 판 {:.1}초", slow as f32 / 60.0);
    }

    /// 한 번만 뛰어서는 길의 어느 쪽에서도 긴 틈을 건너지 못한다. 벽 쪽의 긴 널에도 닿지 않는다.
    #[test]
    fn one_jump_never_crosses_the_hole() {
        for off in [-2.3, -1.7, -0.8, 0.0, 0.8, 1.7, 2.3] {
            for lead in [0.0, 0.2, 0.5] {
                let mut w = learned(&[0]);
                ring(&mut w, 0, 10.0, -off);
                w.cut_cameras();
                let mut leapt = false;
                for _ in 0..240 {
                    let [front, _] = ways(18.0);
                    leapt |= (on(19.0) - player(&w, 0).pos).dot(front) < lead;
                    let stick = steer(&w, 0, off);
                    w.step([Input { stick, jump: leapt, ..Input::IDLE }, Input::IDLE]);
                    assert!(!stands(&w, 0) || along(player(&w, 0).pos).0 < 25.0, "{off} {lead} {}", body(&w, 0));
                    if !player(&w, 0).active() {
                        break;
                    }
                }
                assert!(leapt && !player(&w, 0).active(), "{off} {lead} {}", body(&w, 0));
            }
        }
    }

    /// 첫 턱은 짧게 두 번 두드리면 넘는다. 두 번째가 빠르든 늦든(29틱부터는 착지 직전이라 땅에서 뛴다), 4m 앞에서 서둘러 뛰었든 마찬가지다.
    #[test]
    fn two_taps_clear_the_first_step() {
        for lead in [1.0, 2.0, 3.0, 4.0] {
            for tau in 8..=28 {
                let mut w = learned(&[0]);
                ring(&mut w, 0, 1.0, 0.0);
                w.cut_cameras();
                let mut leapt = None;
                for t in 0..200 {
                    if stands(&w, 0) && feet(&w, 0) > 3.3 {
                        break;
                    }
                    if leapt.is_none() && 9.0 - along(player(&w, 0).pos).0 < lead {
                        leapt = Some(t);
                    }
                    let gone = leapt.map(|at| t - at);
                    let jump = gone.is_some_and(|t| (0..7).contains(&t) || (tau..tau + 7).contains(&t));
                    let stick = steer(&w, 0, 0.0);
                    w.step([Input { stick, jump, ..Input::IDLE }, Input::IDLE]);
                }
                assert!(player(&w, 0).active() && feet(&w, 0) > 3.3, "{lead} {tau} {}", body(&w, 0));
            }
        }
    }

    /// 두 그물에서 다시 누르지 않으면 제자리에서 튈 뿐, 떨어지지도 오르지도 않는다.
    #[test]
    fn a_throw_alone_goes_nowhere() {
        for off in [-1.7, 0.0, 1.7] {
            let mut w = learned(&[0]);
            ring(&mut w, 0, 68.0, off);
            w.cut_cameras();
            let mut top = 0f32;
            for _ in 0..60 * 15 {
                let stick = steer(&w, 0, -off);
                w.step([Input { stick, ..Input::IDLE }, Input::IDLE]);
                assert!(player(&w, 0).active() && feet(&w, 0) < 12.1 && along(player(&w, 0).pos).0 < 81.5, "{off} {}", body(&w, 0));
                top = top.max(feet(&w, 0));
            }
            assert!(top > 11.5, "{top}");
        }
        for (g, lat) in [(4.5, 0.0), (8.5, 3.2), (12.9, 0.0), (12.9, 3.4), (12.9, -3.4)] {
            let mut w = learned(&[0]);
            release(&mut w);
            seat(&mut w, 0, at(g, lat, TAUT), G);
            w.cut_cameras();
            let mut top = 0f32;
            for _ in 0..60 * 15 {
                w.step([AHEAD, Input::IDLE]);
                assert!(player(&w, 0).active() && feet(&w, 0) < SILL - 0.2 && body(&w, 0).z < NET[1], "{g} {lat} {}", body(&w, 0));
                top = top.max(feet(&w, 0));
            }
            assert!(top > 22.0, "{top}");
        }
    }

    /// 큰 그물이 던진 다음에는 1초 안의 어느 때에 짧게 눌러도 문턱에 오른다. 서둘러 누른 것도 버리지 않는다.
    #[test]
    fn any_tap_after_the_great_throw_reaches_the_sill() {
        for lat in [-3.0, 0.0, 3.0] {
            for tap in 0..=60 {
                let mut w = learned(&[0]);
                release(&mut w);
                seat(&mut w, 0, at(12.9, lat, TAUT), G);
                w.cut_cameras();
                let mut thrown = None;
                for t in 0..140 {
                    thrown = thrown.or((player(&w, 0).vel.y > 20.0).then_some(t));
                    let jump = thrown.is_some_and(|at| (at + tap..at + tap + 10).contains(&t));
                    w.step([Input { jump, ..AHEAD }, Input::IDLE]);
                }
                assert!(stands(&w, 0) && feet(&w, 0) > SILL - 0.1, "{lat} {tap} {}", body(&w, 0));
            }
        }
    }

    /// 뭉치를 넘기지 않고는 막을 딛고 뛰어도, 떠오르고 날려져도 문턱에 오르지 못한다.
    #[test]
    fn the_slack_net_never_reaches_the_sill() {
        let climbs = [-1.0f32, 1.0].into_iter().flat_map(|side| [4.0f32, 7.0, 9.0, 11.0, 12.8].into_iter().flat_map(move |g| [18, 24, 28].into_iter().flat_map(move |tau| [5, 30].map(move |wait| (side, g, tau, wait)))));
        for (side, g, tau, wait) in climbs {
            let mut w = learned(&[0]);
            seat(&mut w, 0, at(g, 2.0 * side, SLACK), SIDE * side);
            w.cut_cameras();
            let (mut go, mut stood) = (5, false);
            for t in 0..500 {
                let (p, y) = (body(&w, 0), feet(&w, 0));
                assert!(y < SILL - 0.2, "{side} {g} {tau} {wait} {p}");
                if stands(&w, 0) && y > SCREEN - 0.2 && !stood {
                    (stood, go) = (true, t + wait);
                }
                // 막 위에 오른 다음에는 문턱으로 몸을 던진다.
                let lat = SIDE * side * ((4.15 - p.x * side) * 2.0).clamp(-1.0, 1.0);
                let want = if !stood { if y > SCREEN - 0.3 || !stands(&w, 0) { lat } else { SIDE * side * 0.3 } } else if t < go { lat } else { G - SIDE * side * 0.25 };
                let jump = t >= go && (t - go < tau - 2 || (tau..tau + 30).contains(&(t - go)));
                let stick = toward(&w, 0, want);
                w.step([Input { stick, jump, ..Input::IDLE }, Input::IDLE]);
            }
        }
        for seed in 1..=60 {
            let mut luck = Luck::new(seed);
            let players: &[usize] = if seed % 2 == 0 { &[0, 1] } else { &[0] };
            // 한 판에서는 한 바람만 부른다. 둘이 다 불면 뭉치가 넘어간다.
            let (whirls, gusts) = (seed % 3 == 0, seed % 3 == 1);
            let mut w = learned(players);
            for &i in players {
                let way = i as f32 * 2.0 - 1.0;
                let foot = match seed % 4 { 0 | 1 => at(9.0, way, SLACK), 2 => at(9.0, way * 4.15, SCREEN), _ => at(-12.0, way, DIVE[1]) };
                seat(&mut w, i, foot, G);
            }
            w.cut_cameras();
            let mut inputs = [Input::IDLE; 2];
            for t in 0..60 * 40 {
                for &i in players.iter().filter(|&&i| t % 9 == i as u32 * 4) {
                    let p = player(&w, i).pos;
                    let want = match luck.below(5) { 0 => at(8.0, 4.15, 0.0) - p, 1 => at(8.0, -4.15, 0.0) - p, 2 => SIDE * (luck.below(3) as f32 - 1.0), _ => G };
                    let (now, jump) = (luck.below(4) == 0, luck.below(3) > 0);
                    let (gust, whirl) = (now && gusts, now && whirls);
                    let (spell, other) = if i == 0 { (gust, whirl) } else { (whirl, gust) };
                    inputs[i] = Input { stick: toward(&w, i, want), jump, spell, other, ..Input::IDLE };
                }
                w.step(inputs);
                for &i in players {
                    assert!(!player(&w, i).active() || feet(&w, i) < SILL - 0.2 || body(&w, i).z < NET[1], "{seed} {t} {}", body(&w, i));
                }
            }
            assert!(!released(&w), "{seed}");
        }
    }

    /// 두 바람을 이어 타도 뭉치를 넘기지 않고는 문턱에 오르지 못한다. 마루의 회오리에서 날려지거나 옆 막 위에서 날려져 한 번 더 뛰면 오르던 때가 있다.
    #[test]
    fn chained_winds_never_reach_the_sill() {
        let fly = |mut w: World, gust: usize, jumps: &dyn Fn(usize) -> bool, whirl: bool, glide: bool, aim: &dyn Fn(Vec3, usize) -> Vec3| {
            w.cut_cameras();
            for t in 0..240 {
                let stick = toward(&w, 1, aim(body(&w, 1), t));
                w.step([Input { spell: t == gust, ..Input::IDLE }, Input { stick, jump: jumps(t), spell: whirl && t == 2, special: glide && t > gust, ..Input::IDLE }]);
                assert!(feet(&w, 1) < SILL - 0.2 && !released(&w), "{gust} {whirl} {glide} {t} {}", body(&w, 1));
            }
        };
        for back in [1.0, 3.0] {
            for gust in (50..130).step_by(10) {
                for wait in [18, 26, 36, 44] {
                    for glide in [false, true] {
                        let mut w = learned(&[0, 1]);
                        seat(&mut w, 1, at(-13.2, 0.0, DIVE[1]), G);
                        seat(&mut w, 0, at(-13.2 - back, 0.0, DIVE[1]), G);
                        fly(w, gust, &|t| t >= gust + wait, true, glide, &|p, t| if t < 3 { Vec3::ZERO } else if t > gust { G } else { G * ((-11.4 - p.z) * 1.5).clamp(-1.0, 1.0) });
                    }
                }
            }
        }
        for g in [4.5, 6.0, 8.0] {
            for out in [0.05, 0.15, 0.3] {
                for gust in [22, 25, 28] {
                    for wait in [21, 24, 27] {
                        let mut w = learned(&[0, 1]);
                        seat(&mut w, 1, at(g, 4.15, SCREEN), G);
                        seat(&mut w, 0, at((g - 1.0).max(3.8), 3.4, SLACK), (G + SIDE * out).normalize());
                        fly(w, gust, &|t| (2..gust + wait - 4).contains(&t) || t >= gust + wait, false, false, &|p, t| if t <= gust { Vec3::ZERO } else if p.z < 14.2 { G } else { G * 0.2 - SIDE });
                    }
                }
            }
        }
    }

    /// 바람 하나로는 뭉치가 넘어가지 않는다. 둘을 함께 쓰면 막에 기대 옆을 보고 있어도 넘어가지만, 밑의 길에서 분 돌풍은 닿지 않는다.
    #[test]
    fn the_bale_needs_both_winds_from_the_net() {
        for (gust, whirl) in [(true, false), (false, true)] {
            for players in [&[0][..], &[0, 1]] {
                let mut w = learned(players);
                players.iter().for_each(|&i| seat(&mut w, i, at(11.0, i as f32 * 2.0 - 1.0, SLACK), G));
                w.cut_cameras();
                let mut most = 0f32;
                for t in 0..60 * 30 {
                    let now = t % 50 < 3;
                    let duo = players.len() > 1;
                    w.step([Input { spell: now && gust, other: now && whirl && !duo, ..AHEAD }, Input { spell: now && whirl, ..AHEAD }]);
                    most = most.max(lift(&w.level));
                    assert!(!released(&w), "{gust} {players:?} {t}");
                }
                assert_eq!(most == 1.0, whirl, "{players:?}");
            }
        }
        let blow = |foot: Vec3, to: Vec3, other: Vec3| {
            let mut w = learned(&[0, 1]);
            seat(&mut w, 0, foot, to);
            seat(&mut w, 1, other, G);
            w.cut_cameras();
            for t in 0..120 {
                w.step([Input { spell: t == 70, ..Input::IDLE }, Input { spell: t == 2, ..Input::IDLE }]);
            }
            assert!(lift(&w.level) > 0.9 || released(&w), "{foot}");
            released(&w)
        };
        for lat in [-3.4, 0.0, 3.4] {
            for to in [G, SIDE, -SIDE].into_iter().filter(|to| to.dot(SIDE) * lat <= 0.0) {
                assert!(blow(at(12.9, lat, SLACK), to, at(9.0, 0.0, SLACK)), "{lat} {to}");
            }
        }
        // 뭉치를 등진 사람의 바람은 닿지 않는다.
        for (lat, to) in [(3.4, SIDE), (-3.4, -SIDE), (0.0, -G)] {
            assert!(!blow(at(12.9, lat, SLACK), to, at(9.0, 0.0, SLACK)), "{lat} {to}");
        }
        for s in 33..60 {
            let [front, left] = ways(s as f32);
            for to in [front, left, -front, -left] {
                assert!(!blow(on(s as f32), to, at(12.0, 0.0, SLACK)), "{s} {to}");
            }
        }
    }

    /// 되는 대로 두드려도 5초 안에 넘어간다. 1P가 50틱, 2P가 60틱마다 누르면 서로 막아 영영 걸리던 적이 있다.
    #[test]
    fn any_rhythm_releases_the_bale() {
        let start = |players: &[usize]| {
            let mut w = learned(players);
            players.iter().for_each(|&i| seat(&mut w, i, at(8.5, if players.len() > 1 { i as f32 * 2.0 - 1.0 } else { 0.0 }, SLACK), G));
            w.cut_cameras();
            w
        };
        let mut slow = 0;
        for phase in 0..50 {
            let mut w = start(&[0, 1]);
            let took = (0..300).position(|t| { w.step([Input { spell: (t + phase) % 50 < 3, ..AHEAD }, Input { spell: t % 60 < 3, ..AHEAD }]); released(&w) });
            slow = slow.max(took.unwrap_or_else(|| panic!("{phase}")));
        }
        for seed in 1..=200 {
            for players in [&[0][..], &[1], &[0, 1]] {
                let mut luck = Luck::new(seed);
                let mut w = start(players);
                let (mut next, mut turn) = ([luck.below(20), luck.below(20)], false);
                let took = (0..300).position(|t| {
                    let mut inputs = [Input::IDLE; 2];
                    for &i in players {
                        // 혼자서는 두 바람을 번갈아 누르고, 두 번에 한 바퀴다.
                        let one = players.len() == 1;
                        if t >= next[i] + 5 {
                            next[i] = t + if one { 10 + luck.below(35) } else { 10 + luck.below(75) };
                            turn = !turn;
                        }
                        let now = t >= next[i];
                        inputs[i] = Input { spell: now && (!one || turn), other: now && one && !turn, ..AHEAD };
                    }
                    w.step(inputs);
                    released(&w)
                });
                slow = slow.max(took.unwrap_or_else(|| panic!("{seed} {players:?} {}", lift(&w.level))));
            }
        }
        println!("가장 오래 걸린 손 {:.1}초", slow as f32 / 60.0);
    }

    /// 늘어진 그물에서 짝의 돌풍을 맞아도 그물 밖으로 밀려나지 않고, 회오리를 부를 땅도 잃지 않는다.
    #[test]
    fn a_gust_on_the_slack_net_only_nudges_the_partner() {
        for (g, lat) in [(5.0, 0.0), (8.5, 0.0), (8.5, 3.2), (8.5, -3.2), (12.8, 0.0)] {
            for way in [G, -G, SIDE, -SIDE] {
                let mut w = learned(&[0, 1]);
                seat(&mut w, 1, at(g, lat, SLACK), G);
                seat(&mut w, 0, at(g, lat, SLACK) - way * 0.9, way);
                w.cut_cameras();
                let mut casts = 0;
                for t in 0..200 {
                    // 돌풍 뒤마다 2P가 회오리를 부른다.
                    w.step([Input { spell: t % 50 < 3, ..Input::IDLE }, Input { spell: (8..11).contains(&(t % 50)), ..Input::IDLE }]);
                    casts += u32::from(player(&w, 1).cast == Some((Spell::Whirl, w.tick)));
                    assert!(player(&w, 1).active() && over(player(&w, 1).pos), "{g} {lat} {way} {t} {}", body(&w, 1));
                    if released(&w) {
                        break;
                    }
                }
                assert!(casts > 0 && w.falls == 0, "{g} {lat} {way} {casts}");
            }
        }
    }

    /// 팽팽해진 그물은 탄 사람을 모두 같은 틱에 던진다. 방울에 싸여 돌아오던 짝도 그물 밑이 아니라 위에 내린다.
    #[test]
    fn the_net_throws_both_at_once() {
        for (a, b) in [((5.0, -3.0), (12.8, 3.0)), ((8.5, 1.0), (8.5, -1.0)), ((12.9, 0.0), (4.0, 0.0))] {
            let mut w = learned(&[0, 1]);
            for (i, (g, lat)) in [a, b].into_iter().enumerate() {
                seat(&mut w, i, at(g, lat, SLACK), G);
            }
            (0..5).for_each(|_| w.step([Input::IDLE; 2]));
            w.level.switches.iter_mut().filter(|s| s.group == BALE).for_each(|s| s.on_until = u32::MAX);
            let thrown = (0..60).find_map(|_| { w.step([Input::IDLE; 2]); let up = [0, 1].map(|i| player(&w, i).vel.y > 20.0); (up != [false; 2]).then_some(up) });
            assert_eq!(thrown, Some([true; 2]), "{a:?} {b:?}");
        }
        for wait in (0..90).step_by(5) {
            let mut w = learned(&[0, 1]);
            seat(&mut w, 0, at(12.0, 0.0, SLACK), G);
            seat(&mut w, 1, at(4.6, 0.0, SLACK), -G);
            w.cut_cameras();
            (0..5).for_each(|_| w.step([Input::IDLE; 2]));
            while player(&w, 1).active() {
                assert!(w.time() < 400, "{}", body(&w, 1));
                let stick = toward(&w, 1, -G);
                w.step([Input::IDLE, Input { stick, ..Input::IDLE }]);
            }
            (0..wait).for_each(|_| w.step([Input::IDLE; 2]));
            w.level.switches.iter_mut().filter(|s| s.group == BALE).for_each(|s| s.on_until = u32::MAX);
            for _ in 0..200 {
                w.step([Input::IDLE; 2]);
                assert!(!player(&w, 1).active() || feet(&w, 1) > SLACK - 0.1, "{wait} {}", body(&w, 1));
            }
            assert!(player(&w, 1).active() && w.falls == 0, "{wait}");
        }
    }

    /// 그물이 죄이고 던지는 동안 함께한 짝도, 늘어진 그물에서 기절했다 깨어난 사람도 그물 위에 선다. 밑에 서면 구덩이에서 나오지 못한다.
    #[test]
    fn nobody_is_left_under_the_taut_net() {
        for who in 0..2 {
            for wait in (0..200).step_by(4) {
                let mut w = learned(&[who]);
                seat(&mut w, who, at(12.9, 0.0, SLACK), G);
                w.cut_cameras();
                (0..20).for_each(|_| w.step([AHEAD; 2]));
                w.level.switches.iter_mut().filter(|s| s.group == BALE).for_each(|s| s.on_until = u32::MAX);
                (0..wait).for_each(|_| w.step([AHEAD; 2]));
                w.join(1 - who);
                for _ in 0..200 {
                    w.step([Input::IDLE; 2]);
                    assert!(player(&w, 1 - who).active() && feet(&w, 1 - who) > SLACK - 0.1, "{who} {wait} {}", body(&w, 1 - who));
                }
            }
        }
        for wait in (0..180).step_by(12) {
            let mut w = learned(&[0, 1]);
            seat(&mut w, 0, at(10.0, -1.0, SLACK), G);
            seat(&mut w, 1, at(8.0, 1.0, SLACK), G);
            (0..20).for_each(|_| w.step([Input::IDLE; 2]));
            w.heroes[1].hp = 0.001;
            (0..=wait).for_each(|_| w.step([Input::IDLE; 2]));
            assert!(!player(&w, 1).active(), "{wait}");
            w.level.switches.iter_mut().filter(|s| s.group == BALE).for_each(|s| s.on_until = u32::MAX);
            for _ in 0..300 {
                w.step([Input::IDLE; 2]);
                assert!(!player(&w, 1).active() || feet(&w, 1) > SLACK - 0.1, "{wait} {}", body(&w, 1));
            }
            assert!(player(&w, 1).active() && w.falls == 0, "{wait}");
        }
    }

    /// 먼저 온 사람은 앞을 누른 채 짝을 기다려도 떨어지지 않고, 짝이 다 와야 다음 방으로 간다. 짝이 쉬면 함께 데려간다.
    #[test]
    fn the_first_at_the_door_waits_safely() {
        for lat in [-2.5, 0.0, 2.5] {
            let mut w = learned(&[0, 1]);
            seat(&mut w, 0, at(20.0, lat, SILL), G);
            w.cut_cameras();
            for t in 0..600 {
                w.step([Input { jump: t % 40 < 20, ..AHEAD }, Input { jump: t % 60 == 0, ..Input::IDLE }]);
                assert!(player(&w, 0).active() && w.room() == Some(2) && feet(&w, 0) > SILL - 0.1, "{lat} {t} {}", body(&w, 0));
            }
            if lat == 0.0 {
                seat(&mut w, 1, at(29.5, 0.0, SILL), G);
                (0..120).for_each(|_| w.step([Input::IDLE; 2]));
            } else {
                (0..300).for_each(|_| w.step([AHEAD, Input::IDLE]));
            }
            assert_eq!(w.room(), Some(3));
        }
    }

    /// 고리를 뛰어넘거나 옆으로 지나쳐도 두 번 뛰기를 배우고, 그 전에는 모른다.
    #[test]
    fn whoever_passes_the_loops_learns_to_jump_twice() {
        let mut w = enter(&[0], 7);
        (0..60).for_each(|_| w.step([Input::IDLE; 2]));
        assert!(!w.can(Skill::DoubleJump));
        ring(&mut w, 0, 6.5, -2.0);
        w.step([Input::IDLE; 2]);
        assert!(w.can(Skill::DoubleJump));
    }

    /// `--room=N`으로 시작하면 앞의 방에서 배운 것만 안다.
    #[test]
    fn a_room_starts_with_what_the_rooms_before_taught() {
        for (room, known) in [vec![], vec![Skill::WallKick], vec![Skill::WallKick, Skill::Wind]].into_iter().enumerate() {
            let mut w = World::new(Level::of(Place::Roof));
            assert!(w.start_in(room));
            assert_eq!(w.party.skills, known, "{room}");
        }
    }

    /// 둘째 방의 문을 다 지나면 홍예에 나란히 서고, 둘째 방의 물과 바람과 문은 여기서 아무 일도 하지 않는다.
    #[test]
    fn the_second_room_ends_here_and_stays_behind() {
        let mut w = enter(&[0, 1], 7);
        for i in 0..2 {
            seat(&mut w, i, gutter::AXIS + Vec3::new(-14.5 + i as f32, 30.0, 6.0), Vec3::Z);
        }
        w.cut_cameras();
        let mut fades = 0;
        for _ in 0..400 {
            let before = w.fade.is_some();
            w.step([if w.room() == Some(1) { AHEAD } else { Input::IDLE }; 2]);
            fades += u32::from(w.fade.is_some() && !before);
        }
        assert!(w.room() == Some(2) && fades == 1 && w.finished.is_none());
        assert!((0..2).all(|i| stands(&w, i) && player(&w, i).facing.dot(G) > 0.99 && (body(&w, i).z + 29.8).abs() < 0.1), "{} {}", body(&w, 0), body(&w, 1));

        let mut w = World::new(Level::of(Place::Roof));
        w.level.floor_mut().camp = Some(9);
        w.join(0);
        for s in [0.0, 40.0, 95.0] {
            ring(&mut w, 0, s, 0.0);
            (0..5).for_each(|_| w.step([Input::IDLE; 2]));
            assert!(!w.can(Skill::Wind) && !gutter::lands(&w.level, player(&w, 0).pos, player(&w, 0).pos.y) && !w.level.group_on(gutter::DOOR, 1) && w.fade.is_none(), "{s}");
        }
    }

    /// 이음매에 걸리지 않고 길에 틈이 없다. 느리게 걸어도 비탈의 첫머리에서 멈추지 않는다.
    #[test]
    fn the_decks_have_no_lips_or_holes() {
        let mut w = learned(&[0]);
        for run in decks().into_iter().chain([mini()]) {
            for ends in run.windows(2) {
                let left = Vec3::Y.cross((ends[1] - ends[0]).with_y(0.0).normalize());
                for (k, off) in (1..8).flat_map(|k| [0.2 - HALF, 0.0, HALF - 0.2].map(|off| (k, off))) {
                    let at = ends[0].lerp(ends[1], k as f32 / 8.0) + left * off;
                    let dist = w.level.ground_below(at + Vec3::Y * 0.5).map(|g| g.dist);
                    assert!(dist.is_some_and(|d| (d - 0.5).abs() < 0.12), "{} {off} {dist:?}", local(at));
                }
            }
        }
        for off in [-1.7, 0.0, 1.7] {
            ring(&mut w, 0, 81.6, off);
            w.cut_cameras();
            (0..60 * 5).for_each(|_| { let stick = steer(&w, 0, -off) * 0.4; w.step([Input { stick, ..Input::IDLE }, Input::IDLE]) });
            assert!(feet(&w, 0) > 14.4, "{off} {}", body(&w, 0));
        }
    }

    /// 떨어진 사람은 다시 달려 뛸 만큼 물러나 선다. 앞으로 옮겨지지는 않는다.
    #[test]
    fn whoever_falls_is_back_with_room_to_run() {
        for (edge, s) in [(19.0, 18.5), (19.0, 11.0), (60.0, 59.0), (60.0, 40.0), (end(), end() - 1.0)] {
            let mut w = learned(&[0]);
            ring(&mut w, 0, s, 0.0);
            (0..5).for_each(|_| w.step([Input::IDLE; 2]));
            let [front, left] = ways(s);
            let out = if s + 2.0 > edge { front * 3.0 } else { -left * 3.4 };
            w.players[0].as_mut().unwrap().pos += out;
            let caught = (0..60).any(|_| { w.step([Input::IDLE; 2]); !player(&w, 0).active() });
            (0..90).for_each(|_| w.step([Input::IDLE; 2]));
            let back = along(player(&w, 0).pos - Vec3::Y * RADIUS).0;
            assert!(caught && stands(&w, 0) && (back - s.min(edge - RUN_UP)).abs() < 0.3, "{s} {back}");
        }
        // 문턱에서 옆으로 떨어진 사람은 그물이 아니라 문턱으로 돌아간다.
        for g in [14.5, 15.5, 20.0] {
            let mut w = learned(&[0]);
            release(&mut w);
            seat(&mut w, 0, at(g, 2.0, SILL), SIDE);
            w.cut_cameras();
            let caught = (0..90).any(|_| { let stick = toward(&w, 0, SIDE); w.step([Input { stick, ..Input::IDLE }, Input::IDLE]); !player(&w, 0).active() });
            (0..90).for_each(|_| w.step([Input::IDLE; 2]));
            assert!(caught && stands(&w, 0) && feet(&w, 0) > SILL - 0.1, "{g} {}", body(&w, 0));
        }
    }

    /// 두 번 뛰기를 배우는 장면에서 둘은 한 줄로 겹치지 않는다. 뒤의 사람이 앞의 사람에게 가리면 누가 배웠는지 모른다.
    #[test]
    fn both_heroes_show_in_the_learning_scene() {
        let mut w = enter(&[0, 1], 7);
        while w.cinema(1.0).is_none() {
            assert!(w.time() < 60 * 6);
            let inputs = [0, 1].map(|i| w.bot(i));
            w.step(inputs);
        }
        let mut seen = 0;
        while let Some(pose) = w.cinema(1.0) {
            let [a, b] = [0, 1].map(|i| player(&w, i).pos);
            let off = (b - a).with_y(0.0).reject_from((pose.eye - a).with_y(0.0)).length();
            assert!(off > 0.6, "{seen} {off} {}", a.distance(b));
            seen += 1;
            w.step([Input::IDLE; 2]);
        }
        assert!(seen > 90);
    }

    /// 첫 화면은 아무것도 뚫지 않고 물러나 놀이의 화면에서 끝난다.
    #[test]
    fn the_opening_glides_through_open_air() {
        let mut w = enter(&[0], 7);
        w.level.floor_mut().visited[2] = false;
        w.cut_cameras();
        let start = w.tick;
        while w.tick < start + 300 {
            w.step([Input::IDLE; 2]);
            let (new, old) = (w.cameras[0].pose(), w.prev_cameras[0].pose());
            assert!(w.level.blocks.iter().all(|b| b.look == Look::Barrier || b.push_out(new.eye, 0.4).is_none()), "{} {}", w.tick, local(new.eye));
            assert!((new.target - new.eye).angle_between(old.target - old.eye) < 0.08 && new.eye.distance(old.eye) < 0.5, "{} {} {}", w.tick, local(new.eye), local(old.eye));
            assert!(w.revealing() || w.tick > start + 250);
        }
        assert!(w.cameras[0].eye().distance(player(&w, 0).pos) < 12.0);
    }

    /// 달려가는 동안 동전을 하나도 빠뜨리지 않는다. 동전이 두 번 뛰는 때를 가르친다.
    #[test]
    fn the_coins_lie_on_the_way_of_a_clean_run() {
        let mut w = enter(&[0], 7);
        let left = |w: &World| w.level.floor.as_ref().unwrap().coins.iter().filter(|c| (SPANS[2][0]..SPANS[3][0]).contains(&c.x)).copied().collect::<Vec<_>>();
        assert_eq!(left(&w).len(), 8);
        while w.room() == Some(2) {
            assert!(w.time() < 60 * 40);
            let input = w.bot(0);
            w.step([input, Input::IDLE]);
        }
        assert!(left(&w).is_empty(), "{:?}", left(&w).into_iter().map(local).collect::<Vec<_>>());
    }
}
