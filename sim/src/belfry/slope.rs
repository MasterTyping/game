//! 방5의 내리막(구역 4, y 44 → 9). 덧문에서 시작해 탑을 감아 내려오는 비탈 회랑의 지붕 길이다. 길은 `LINE` 하나이고 모든 것을 거기서 잰 거리로 둔다.
//!
//! 떨어진 큰 종이 뒤처진 사람을 쫓아 구른다. 종도 사람도 `(거리, 옆)`으로만 재므로 굽은 데에서도 앞뒤가 뒤집히지 않는다.
//! 가운데의 천창이 지붕을 둘로 가른다. 발판을 밟으면 줄이 천창을 건너가 짝 앞의 널다리를 눕힌다.

use std::f32::consts::FRAC_PI_2;
use std::sync::LazyLock;

use glam::{Mat3, Quat, Vec3};

use super::peal::TOLL;
use super::{CROWN, IN, LOOP, PEAL, SPANS, UPPER, between, cross, curve, polar, spot, turn};
use crate::camera::{Shot, View, nearest};
use crate::level::{Block, Level, Look};
use crate::roof::board;
use crate::rpg::Event;
use crate::turn::Motion;
use crate::{Input, RADIUS, World};

/// 길의 반폭.
pub const HALF: f32 = 3.2;
/// 길이 벽을 넘는 각과, 난간이 비는 각의 반폭.
pub const SHUTTER: f32 = 7.5;
pub const OPEN: f32 = 14.0;
/// 내려앉아 뛰어 건너는 데. 길에서 잰 거리다.
pub const GAPS: [[f32; 2]; 3] = [[30.0, 35.0], [88.0, 93.0], [146.0, 151.0]];
/// 뛰어넘는 것: 물막이 돌턱 둘과, 무너져 가로누운 굴뚝.
pub const SILLS: [f32; 3] = [48.0, 104.0, 163.0];
pub const SILL: [f32; 2] = [0.35, 0.9];
/// 천창이 가르는 데와, 갈라진 두 길의 가운데와 반폭.
pub const SKY: [f32; 2] = [60.0, 78.0];
pub const LANE: [f32; 2] = [2.7, 1.5];
/// 천창의 반폭과 높이.
pub const GLASS: [f32; 2] = [1.05, 1.3];
/// 두 길에 하나씩 있는 발판과, 선 채로 막고 있다가 눕는 널다리의 두 끝.
pub const PLATE: f32 = 68.5;
pub const LEAF: [f32; 2] = [74.0, 78.0];
const LOWER: u32 = 45;
/// 종이 걸리는 홍예의 자리, 트인 폭의 절반, 트인 높이. 종은 지름이 8이다.
pub const ARCH: [f32; 3] = [176.0, 3.9, 6.8];

/// 쓰러진 덧문이 놓이는 거리. 앞의 것이 경첩이다.
pub const PLANK: [f32; 2] = [6.1, 11.3];
/// 덧문의 반폭.
pub const WIDE: f32 = 5.0;
/// 종이 부딪친 뒤 덧문이 넘어지는 틱.
const TOPPLE: u32 = 60;

/// 구를 때의 반지름과, 매달렸다 떨어진 자리(길에서 잰 거리. 마당의 한가운데다).
pub const ROUND: f32 = 4.0;
pub const LANDS: f32 = -28.85;
/// 큰 종의 틀이 트인 쪽. 오르는 아귀가 덧문과 큰 종 사이에 뚫려 있어, 종은 이쪽으로 나와 마당을 돌아 덧문으로 간다.
pub const FACE: f32 = -46.0;
/// 멍에가 부러져 부딪칠 때까지와, 구르기 시작할 수 있을 때까지의 틱.
pub const CRASH: u32 = 74;
pub const FALL: u32 = 150;
/// 모두 이만큼 달아나야 구르기 시작한다.
const AWAY: f32 = 14.0;
/// 뒤처진 사람에게서 이만큼 뒤를 지키고, 멈춘 사람에게는 이 빠르기(틱마다 m)로 다가온다.
pub const BEHIND: f32 = 18.0;
const CREEP: f32 = 0.075;
const FAST: f32 = 0.3;

/// 큰 종이 어디까지 왔는지.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum Great {
    #[default]
    Hung,
    /// 멍에가 부러진 지 흐른 틱.
    Falling(u32),
    /// 길에서 잰 거리.
    Rolling(f32),
    /// 홍예에 걸렸다.
    Stuck,
}

/// 덧문을 지나 지붕에 올라설 때까지의 (반지름, 각, 높이). 벽을 똑바로 넘어 왼쪽으로 꺾는다.
const START: [[f32; 3]; 6] = [[17.0, SHUTTER, CROWN], [23.1, SHUTTER, 43.9], [28.3, 8.0, 43.0], [32.7, 12.6, 41.7], [35.4, 20.5, 40.2], [36.2, 31.0, 38.9]];
/// 각마다의 반지름과 높이. 사이는 매끄럽게 잇는다. 앞쪽은 `START`가 대신한다.
const RADII: [[f32; 2]; 12] = [[28.0, 36.0], [44.0, 35.7], [60.0, 36.0], [95.0, 31.0], [130.0, 33.0], [165.0, 38.5], [200.0, 37.0], [235.0, 31.0], [265.0, 32.5], [290.0, 30.0], [306.0, 25.5], [315.0, 21.0]];
const RISE: [[f32; 2]; 10] = [[40.0, 37.6], [62.0, 35.5], [95.0, 30.0], [120.0, 28.0], [155.0, 22.5], [180.0, 20.5], [215.0, 15.5], [245.0, 13.2], [280.0, 9.8], [315.0, 9.0]];
/// `START`가 끝나고 두 표가 이어받는 각.
const JOIN: f32 = 44.0;

/// 매듭 사이를 기울기까지 이어 읽는다.
fn read(knots: &[[f32; 2]], x: f32) -> f32 {
    let last = knots.len() - 1;
    let tilt = |n: usize| { let (a, b) = (knots[n.saturating_sub(1)], knots[(n + 1).min(last)]); (b[1] - a[1]) / (b[0] - a[0]) };
    let n = knots.partition_point(|k| k[0] < x).clamp(1, last) - 1;
    let ([x0, y0], [x1, y1]) = (knots[n], knots[n + 1]);
    let (d, t) = (x1 - x0, ((x - x0) / (x1 - x0)).clamp(0.0, 1.0));
    let (t2, t3) = (t * t, t * t * t);
    (2.0 * t3 - 3.0 * t2 + 1.0) * y0 + (t3 - 2.0 * t2 + t) * d * tilt(n) + (3.0 * t2 - 2.0 * t3) * y1 + (t3 - t2) * d * tilt(n + 1)
}

/// 덧문에서 윗문까지. 점 사이는 1.2m 안팎이다.
pub static LINE: LazyLock<Vec<Vec3>> = LazyLock::new(|| {
    let on = |a: f32| spot(PEAL, read(&RADII, a), a, read(&RISE, a));
    let knots: Vec<Vec3> = START.iter().map(|&[r, a, y]| spot(PEAL, r, a, y)).chain([on(JOIN), on(JOIN + 9.0)]).collect();
    let bend = curve(&knots, 40);
    let fine: Vec<Vec3> = bend[..40 * START.len()].iter().copied().chain((0..=1100).map(|k| on(JOIN + (UPPER[0] - JOIN) * k as f32 / 1100.0))).collect();
    let mut line = vec![fine[0]];
    for p in &fine {
        // 매듭 사이가 살짝 솟는 데를 눌러 내려가기만 하게 한다.
        let last: Vec3 = line[line.len() - 1];
        let p = p.with_y(p.y.min(last.y));
        if p.distance(last) >= 1.2 {
            line.push(p);
        }
    }
    line.push(fine[fine.len() - 1]);
    line
});

/// 큰 종이 마당의 한가운데에서 아귀를 비켜 덧문까지 구르는 길. 뒤의 것이 `LINE`의 처음이다.
static COURT: LazyLock<Vec<Vec3>> = LazyLock::new(|| curve(&[[0.0, FACE], [6.0, FACE], [12.0, -43.0], [16.2, -31.0], [17.2, -16.0], [16.6, -3.0], [17.0, SHUTTER]].map(|[r, a]| spot(PEAL, r, a, CROWN)), 12));

/// 길의 점마다 처음에서 잰 거리.
static FAR: LazyLock<Vec<f32>> = LazyLock::new(|| {
    let mut far = 0.0;
    [0.0].into_iter().chain(LINE.windows(2).map(|p| { far += p[0].distance(p[1]); far })).collect()
});

pub fn length() -> f32 {
    FAR[FAR.len() - 1]
}

/// 길에서 잰 거리 `s`의 자리와 앞쪽. 0보다 작으면 종이 구르는 마당의 길이다.
fn on(s: f32) -> (Vec3, Vec3) {
    if s < 0.0 {
        let mut left = -s;
        for p in COURT.windows(2).rev() {
            let long = p[0].distance(p[1]);
            if left <= long {
                return (p[1].lerp(p[0], left / long), (p[1] - p[0]).normalize());
            }
            left -= long;
        }
        return (COURT[0], (COURT[1] - COURT[0]).normalize());
    }
    let n = FAR.partition_point(|f| *f <= s).clamp(1, LINE.len() - 1);
    let ahead = (LINE[n] - LINE[n - 1]).normalize();
    (LINE[n - 1] + ahead * (s - FAR[n - 1]).min(FAR[n] - FAR[n - 1]), ahead)
}

/// 길에서 잰 거리 `s`의 앞쪽. 비탈을 따라 기운다.
pub fn way(s: f32) -> Vec3 {
    on(s).1
}

/// 길에서 잰 거리 `s`에서 오른쪽으로 `side`만큼 비킨 자리.
pub fn at(s: f32, side: f32) -> Vec3 {
    let (p, ahead) = on(s);
    p + ahead.with_y(0.0).normalize().cross(Vec3::Y) * side
}

/// `p`가 길의 어디쯤인지: 처음에서 잰 거리와 오른쪽으로 비킨 만큼.
pub fn along(p: Vec3) -> [f32; 2] {
    let (n, on) = nearest(&LINE, p);
    let right = (LINE[n + 1] - LINE[n]).with_y(0.0).normalize().cross(Vec3::Y);
    [FAR[n] + LINE[n].distance(on), (p - on).dot(right)]
}

/// 탑의 벽을 넘어 지붕 길에 나선 사람이 선 `along`. 마당과 탑 속과, 길에서 까마득히 높은 허공에 있으면 없다.
pub(crate) fn outside(p: Vec3) -> Option<[f32; 2]> {
    let [r, _] = polar(PEAL, p);
    (r > 23.0 && r < 60.0 && p.x > SPANS[PEAL][0] - 1.0 && p.y - nearest(&LINE, p).1.y < 14.0).then(|| along(p))
}

/// `lane`(왼쪽이 0) 길이 거리 `s`에서 가운데에서 비킨 만큼. 천창에서 가장 벌어진다.
fn side(lane: usize, s: f32) -> f32 {
    let ease = |from: f32, to: f32| crate::camera::smooth(((s - from) / (to - from)).clamp(0.0, 1.0));
    let wide = 1.1 * ease(2.0, 14.0) + (LANE[0] - 1.1) * (ease(50.0, 60.0) - ease(79.0, 89.0));
    wide * (1.0 - ease(length() - 14.0, length() - 2.0)) * (lane as f32 * 2.0 - 1.0)
}

/// 갈라졌다 다시 만나는 두 길.
pub(crate) fn road(lane: usize) -> Vec<Vec3> {
    let count = (length() / 1.2) as usize;
    (0..=count).map(|k| k as f32 / count as f32 * length()).map(|s| at(s, side(lane, s))).collect()
}

/// 지붕을 이루는 널마다의 두 끝과 반폭. 끊긴 데는 비었고, 천창에서는 두 줄이다. 첫 널은 쓰러진 덧문이 닿는 데다.
pub fn boards() -> Vec<([Vec3; 2], f32)> {
    let mut all = vec![];
    for (n, pair) in LINE.windows(2).enumerate() {
        let middle = (FAR[n] + FAR[n + 1]) / 2.0;
        if middle < PLANK[1] - 0.9 || GAPS.iter().any(|g| (g[0]..g[1]).contains(&middle)) {
            continue;
        }
        if !(SKY[0]..SKY[1]).contains(&middle) {
            all.push(([pair[0], pair[1]], HALF));
        } else if middle < LEAF[0] {
            all.extend([-LANE[0], LANE[0]].map(|side| ([at(FAR[n], side), at(FAR[n + 1] - 1e-3, side)], LANE[1])));
        }
    }
    all
}

/// 지붕 위에 있는 사람 밑의 길 높이. 마당에서 덧문 아닌 데로 흉벽을 넘은 사람에게는 없다.
pub(crate) fn under(p: &crate::Player) -> Option<f32> {
    let over = p.stood > CROWN - 0.2 && between(polar(PEAL, p.pos)[1], SHUTTER) > 35.0;
    outside(p.pos).filter(|_| !over).map(|_| nearest(&LINE, p.pos).1.y)
}

/// 화면이 종의 뒤로 물러나는 굽이. 눈은 몸이 아니라 몸과 종 사이를 본다.
const BEND: [f32; 2] = [107.0, 134.0];
pub(crate) const CHASED: Shot = Shot { back: 27.0, up: 12.0, ahead: -6.0, ..SHOT };

/// 그 굽이를 품은 상자. 마당의 바닥보다 낮다.
pub(crate) fn bend() -> (Vec3, Vec3) {
    let ends = (BEND[0] as u32..=BEND[1] as u32).map(|s| at(s as f32, 0.0));
    let (low, high) = ends.fold((Vec3::MAX, Vec3::MIN), |(low, high), p| (low.min(p), high.max(p)));
    (low - Vec3::new(1.0, 3.0, 1.0), high + Vec3::new(1.0, 8.0, 1.0))
}

pub(crate) const SHOT: Shot = Shot { back: 10.0, up: 5.2, ahead: 7.0, aim: 0.8, lens: 66.0, ..IN };

pub(crate) fn camps() -> Vec<Vec3> {
    [52.0, 110.0, 157.0].map(|s| at(s, 0.0)).into()
}

pub(crate) fn lanterns() -> Vec<Vec3> {
    [51.0, 109.0, 156.0].map(|s| at(s, 2.8)).into()
}

pub(crate) fn lamps() -> Vec<Vec3> {
    vec![at(length() - 1.5, 2.6), at(length() - 1.5, -2.6)]
}

/// x가 `way`를, z가 그 오른쪽을 보게 돌린다.
pub fn lie(way: Vec3) -> Quat {
    let z = way.cross(Vec3::Y).normalize();
    Quat::from_mat3(&Mat3::from_cols(way, z.cross(way), z))
}

/// 길을 가로질러 서는 상자. 가운데가 거리 `s`, 옆 `side`, 길에서 `up` 위이고, `half`는 앞뒤, 위아래, 옆의 절반이다.
fn across(l: &mut Level, [s, side, up]: [f32; 3], half: Vec3, look: Look) -> usize {
    l.blocks.push(Block { center: at(s, side) + Vec3::Y * up, half, rot: lie(way(s).with_y(0.0).normalize()), look });
    l.blocks.len() - 1
}

pub(crate) fn level(l: &mut Level) {
    // 벽머리의 문턱
    board(l, [at(4.2, 0.0), at(PLANK[0], 0.0)], WIDE, 0.0, Look::Stage);
    for (ends, half) in boards() {
        board(l, ends, half, 0.25, Look::Stage);
    }
    for s in SILLS {
        across(l, [s, 0.0, SILL[1] / 2.0 - 0.2], Vec3::new(SILL[0], SILL[1] / 2.0 + 0.2, HALF), Look::Stage);
    }
    // 천창. 비탈을 따라 기운 한 토막씩이다.
    for k in 0..6 {
        let ends = [0.0, 1.0].map(|t| at(SKY[0] + 0.6 + (SKY[1] - SKY[0] - 0.6) * (k as f32 + t) / 6.0, 0.0) + Vec3::Y * GLASS[1]);
        let n = board(l, ends, GLASS[0], 0.0, Look::Stage);
        let b = &mut l.blocks[n];
        (b.center, b.half.y) = (b.center - b.rot * Vec3::Y * 0.5, b.half.y + 0.5);
    }
    // 덧문. 선 채로 길을 막고 있다가 바깥으로 넘어진다.
    let (foot, out) = (at(PLANK[0], 0.0) - Vec3::Y * 0.1, turn(SHUTTER) * Vec3::X);
    let long = PLANK[1] - PLANK[0];
    l.blocks.push(Block { center: foot + Vec3::Y * long / 2.0, half: Vec3::new(0.1, long / 2.0, WIDE), rot: turn(SHUTTER), look: Look::Stage });
    let shutter = l.blocks.len() - 1;
    let down = (at(PLANK[0], 0.0).y - at(PLANK[1], 0.0).y).atan2(long);
    let refuge = at(3.0, 0.0);
    let shutter = l.turning(&[shutter], Motion::Turn { at: foot, axis: Vec3::Y.cross(out), angle: FRAC_PI_2 + down }, refuge);
    let stop = across(l, [4.4, 0.0, 5.0], Vec3::new(0.1, 6.0, WIDE + 0.8), Look::Barrier);
    let mut leaves = [0; 2];
    let mut locks = [0; 2];
    for (lane, middle) in [-LANE[0], LANE[0]].into_iter().enumerate() {
        let (foot, end) = (at(LEAF[0], middle), at(LEAF[1], middle));
        let (long, ahead) = (foot.distance(end), (end - foot).normalize());
        let flat = ahead.with_y(0.0).normalize();
        l.blocks.push(Block { center: foot + Vec3::Y * long / 2.0 + flat * 0.1, half: Vec3::new(0.1, long / 2.0, LANE[1]), rot: lie(flat), look: Look::Stage });
        let n = l.blocks.len() - 1;
        leaves[lane] = l.turning(&[n], Motion::Turn { at: foot, axis: Vec3::Y.cross(flat), angle: FRAC_PI_2 - ahead.y.asin() }, at(PLATE - 4.0, middle));
        // 유리 위로도 기둥 밖으로도 돌아가지 못한다.
        locks[lane] = across(l, [LEAF[0] - 0.1, middle.signum() * 3.3, 5.0], Vec3::new(0.1, 6.0, 3.3), Look::Barrier);
    }
    // 홍예의 두 기둥과 이마돌
    let [s, half, high] = ARCH;
    for side in [-1.0, 1.0] {
        across(l, [s, side * (half + 0.7), high / 2.0 - 1.0], Vec3::new(0.9, high / 2.0 + 1.0, 0.7), Look::Unseen);
    }
    across(l, [s, 0.0, high + 0.8], Vec3::new(0.9, 0.8, half + 1.4), Look::Unseen);
    let works = &mut l.floor_mut().belfry.peal;
    (works.shutter, works.stop, works.leaves, works.locks) = (shutter, stop, leaves, locks);
}

/// 뛰어내릴 데도 부딪힐 것도 없는, `s`에서 가장 가까운 앞자리.
fn stand(s: f32) -> f32 {
    let clear = GAPS.into_iter().chain([[LEAF[0] - 4.0, LEAF[1]]]).chain(SILLS.map(|s| [s, s]));
    let s = clear.into_iter().find(|g| (g[0] - 2.0..g[1] + 1.5).contains(&s)).map_or(s, |g| g[1] + 2.5);
    if s > ARCH[0] - 5.0 { ARCH[0] + 4.0 } else { s }
}

/// 큰 종의 가운데와, 구르며 돈 각(라디안).
pub fn center(great: Great) -> (Vec3, f32) {
    let rest = at(LANDS, 0.0) + Vec3::Y * ROUND * 0.86;
    match great {
        Great::Hung => (at(LANDS, 0.0) + Vec3::Y * HANG, 0.0),
        // 한쪽 고리가 먼저 빠져 매달린 채 기울다가 떨어지고, 한 번 튀어 내려앉는다.
        Great::Falling(t) => {
            let t = t as f32;
            let drop = ((t - 40.0) / (CRASH as f32 - 40.0)).clamp(0.0, 1.0);
            let hop = ((t - CRASH as f32) / 36.0).clamp(0.0, 1.0);
            (rest + Vec3::Y * ((HANG - ROUND * 0.86) * (1.0 - drop * drop) + (hop * std::f32::consts::PI).sin() * 0.9), 0.0)
        }
        Great::Rolling(s) => (at(s, 0.0) + Vec3::Y * ROUND * 0.86, (s - LANDS) / ROUND),
        Great::Stuck => (at(ARCH[0] - 3.4, 0.0) + Vec3::Y * ROUND * 0.86, (ARCH[0] - 3.4 - LANDS) / ROUND),
    }
}
/// 매달린 종의 가운데가 마당에서 솟은 높이.
pub const HANG: f32 = 6.4;

pub(crate) fn step(w: &mut World) {
    cross(w, LOOP);
    if w.room() != Some(PEAL) {
        return;
    }
    // 지붕의 이정표에서 다시 섰으면 종은 벌써 떨어졌다.
    if w.level.floor_mut().camp.is_some_and(|n| (9..=11).contains(&n)) {
        w.level.switches.iter_mut().filter(|s| s.group == TOLL).for_each(|s| s.on_until = u32::MAX);
    }
    if !w.level.group_on(TOLL, w.tick) {
        // 덧문이 서 있는 동안 흉벽을 넘은 사람은 밑의 지붕에 닿기 전에 마당으로 돌아온다.
        let solo = w.solo();
        w.players.iter_mut().flatten().filter(|p| p.active() && p.pos.y < CROWN - 1.0 && polar(PEAL, p.pos)[0] > 23.0).for_each(|p| p.catch(solo));
        return;
    }
    topple(w);
    bridges(w);
    roll(w);
    follow(w);
}

/// 종이 부딪친 힘에 덧문의 빗장이 빠져 바깥으로 넘어진다. 다시 이은 층이면 이미 넘어져 있다.
fn topple(w: &mut World) {
    let works = &w.level.floor_mut().belfry.peal;
    let (n, stop, great) = (works.shutter, works.stop, works.great);
    let part = match great {
        Great::Falling(t) => t.saturating_sub(CRASH) as f32 / TOPPLE as f32,
        _ => 1.0,
    }
    .min(1.0);
    let was = w.level.floor_mut().sets[n].value;
    if was < 1.0 && w.turn(n, part * part) && part == 1.0 {
        w.level.blocks[stop].remove();
        if matches!(great, Great::Falling(_)) {
            w.notify(Event::Cue(THUD), at(PLANK[1] - 1.0, 0.0));
        }
    }
}

/// 발판을 밟으면 천창 건너 짝의 널다리가 눕는다. 건너편 길에 아무도 없으면 제 것이 눕는다.
fn bridges(w: &mut World) {
    let on: Vec<(usize, bool)> = w.players.iter().flatten().filter(|p| p.active()).filter_map(|p| {
        let [s, side] = outside(p.pos)?;
        let plate = at(PLATE, LANE[0].copysign(side));
        // 천창의 유리 위에 선 사람은 발판보다 높다.
        let treads = p.ground.is_some() && (s - PLATE).abs() < 1.0 && (side.abs() - LANE[0]).abs() < LANE[1] && p.stood - plate.y < 0.6;
        (SKY[0] - 8.0..SKY[1]).contains(&s).then_some((usize::from(side > 0.0), treads))
    }).collect();
    for &(lane, treads) in &on {
        let works = &mut w.level.floor_mut().belfry.peal;
        if !treads || works.pressed[lane] {
            continue;
        }
        works.pressed[lane] = true;
        let other = if on.iter().any(|o| o.0 != lane) { 1 - lane } else { lane };
        works.sent[lane] = other;
        w.notify(Event::Cue(TREAD), at(PLATE, (lane as f32 * 2.0 - 1.0) * LANE[0]));
    }
    for lane in 0..2 {
        let works = &w.level.floor_mut().belfry.peal;
        // 저마다 제 발판만 밟고 둘이 한 길로 모였어도 밟은 만큼은 눕는다.
        let mine = works.pressed[lane] && on.iter().all(|o| o.0 == lane);
        let down = mine || (0..2).any(|from| works.pressed[from] && works.sent[from] == lane);
        let (n, lock) = (works.leaves[lane], works.locks[lane]);
        if down && w.level.floor_mut().sets[n].value < 1.0 && w.turn_to(n, 1.0, LOWER) {
            w.level.blocks[lock].remove();
            w.notify(Event::Cue(THUD), at(LEAF[1], (lane as f32 * 2.0 - 1.0) * LANE[0]));
        }
    }
}

/// 떨어지고 구르는 큰 종.
fn roll(w: &mut World) {
    let floor = w.level.floor.as_ref().expect("방 안이다");
    let works = &floor.belfry.peal;
    let lowering = works.leaves.iter().any(|&n| (0.01..0.99).contains(&floor.sets[n].value));
    // 방울에 싸인 사람은 돌아갈 자리에 있는 것으로 본다. 마당과 탑에 남은 사람은 종보다 뒤에 있지 않게 0이다.
    let slow = w.players.iter().flatten().map(|p| outside(if p.active() { p.pos } else { p.safe }).map_or(0.0, |o| o[0])).fold(f32::MAX, f32::min);
    let moving = w.players.iter().flatten().any(|p| p.speed() > 2.0);
    let next = match works.great {
        Great::Stuck => return,
        // 다시 이은 층이다. 마당이면 떨어진 채 있고, 지붕이면 뒤에 멎어 있다가 누가 걷기 시작하면 온다.
        Great::Hung if slow < AWAY => Great::Falling(FALL),
        Great::Hung if slow > ARCH[0] => Great::Stuck,
        Great::Hung => Great::Rolling((slow - BEHIND).max(LANDS)),
        Great::Falling(t) if t < FALL => Great::Falling(t + 1),
        Great::Falling(t) if slow < AWAY => Great::Falling(t),
        Great::Falling(_) => Great::Rolling(LANDS),
        Great::Rolling(s) => {
            let held = works.asleep || works.wait > 0 || lowering || slow < s || w.players.iter().flatten().any(|p| !p.active());
            let gap = slow - s;
            let pace = if held { 0.0 } else if gap > BEHIND { (0.12 + (gap - BEHIND) * 0.03).min(FAST) } else { CREEP };
            if s + pace >= ARCH[0] - 3.4 { Great::Stuck } else { Great::Rolling(s + pace) }
        }
    };
    let (moved, tick) = (next != works.great, w.tick);
    let works = &mut w.level.floor_mut().belfry.peal;
    works.asleep = (works.asleep || works.great == Great::Hung) && !moving;
    (works.great, works.wait) = (next, works.wait.saturating_sub(1));
    let (at_, _) = center(next);
    match next {
        Great::Falling(t) if moved && t == CRASH => w.notify(Event::Cue(WEDGE), at_),
        Great::Rolling(_) if moved && tick.is_multiple_of(24) => w.notify(Event::Cue(ROLL), at_),
        Great::Stuck => w.notify(Event::Cue(WEDGE), at_),
        _ => {}
    }
    let solo = w.solo();
    let Great::Rolling(s) = next else { return };
    for i in 0..2 {
        let Some(p) = w.players[i].as_mut().filter(|p| p.active()) else { continue };
        let Some([far, side]) = outside(p.pos) else { continue };
        let lane = if side > 0.0 { LANE[0] } else { -LANE[0] };
        // 끊긴 데에 빠진 사람은 종이 오는 뒤쪽이 아니라 건너편에서 다시 선다.
        if p.ground.is_none() && GAPS.iter().any(|g| (g[0]..g[1]).contains(&far)) {
            p.safe = at(stand(far), lane.signum() * 1.1) + Vec3::Y * RADIUS;
        }
        // 나란히 달리던 사람까지 함께 앞으로 보내야 종이 그 사람을 다시 치지 않는다.
        if far < s + ROUND {
            let to = stand(s + BEHIND);
            let off = if (SKY[0] - 1.0..SKY[1] + 1.0).contains(&to) { lane } else { lane.signum() * 1.1 };
            w.hurt(i, at_);
            let Some(p) = &mut w.players[i] else { continue };
            p.safe = at(to, off) + Vec3::Y * RADIUS;
            p.catch(solo);
            w.level.floor_mut().belfry.peal.wait = 90;
        }
    }
}

/// 종이 바짝 다가오면 눈이 종 속에 들지 않게 몸 쪽으로 당긴다.
fn follow(w: &mut World) {
    let floor = w.level.floor.as_ref().expect("방 안이다");
    let works = &floor.belfry.peal;
    let slow = w.players.iter().flatten().filter_map(|p| outside(p.pos)).map(|o| o[0]).fold(f32::MAX, f32::min);
    let want = match works.great {
        Great::Rolling(s) if slow < f32::MAX => (slow - s - ROUND - 1.5).clamp(4.5, SHOT.back),
        _ => SHOT.back,
    };
    // 이 방의 마지막 구역이 지붕 길의 화면이다. 돌아오는 화면이 앞에 끼어들므로 번호로 적어 두지 않는다.
    let [west, east] = SPANS[PEAL];
    let zone = w.level.floor_mut().zones.iter_mut().rfind(|z| z.low.x > west - 7.0 && z.high.x < east + 7.0);
    if let Some(View::Chase { shot, .. }) = zone.map(|z| &mut z.view) {
        let back = shot.back + (want - shot.back).clamp(-0.1, 0.1);
        (shot.back, shot.up) = (back, SHOT.up * (0.4 + 0.6 * back / SHOT.back));
    }
}

/// 알림: 멍에가 부러짐, 큰 종이 부딪침, 종이 구름, 널이 바닥에 떨어짐, 발판을 밟음.
pub const SNAP: u8 = 35;
pub const WEDGE: u8 = 36;
pub const ROLL: u8 = 37;
pub const THUD: u8 = 38;
pub const TREAD: u8 = 39;

pub(crate) fn bot(_: &World, _: usize) -> Option<Input> {
    None
}

#[cfg(test)]
mod tests {
    use super::super::tests::{ALL, run, wake};
    use super::*;

    fn great(w: &World) -> Great {
        w.level.floor.as_ref().unwrap().belfry.peal.great
    }

    fn far(w: &World, i: usize) -> f32 {
        w.players[i].as_ref().map_or(f32::MAX, |p| along(if p.active() { p.pos } else { p.safe })[0])
    }

    /// 내려가기만 하고, 덧문에서 시작해 윗문의 턱에서 끝난다. 굽이는 달리는 사람이 돌 수 있을 만큼 너르다.
    #[test]
    fn the_line_only_goes_down() {
        assert!(LINE.windows(2).all(|p| p[1].y <= p[0].y + 1e-3), "{:?}", LINE.windows(2).find(|p| p[1].y > p[0].y + 1e-3).map(|p| polar(PEAL, p[0])));
        println!("길이 {}", length());
        assert!(LINE[0].distance(spot(PEAL, 17.0, SHUTTER, CROWN)) < 0.1 && LINE[LINE.len() - 1].distance(spot(PEAL, 21.0, UPPER[0], UPPER[1])) < 0.1);
        for s in (4..length() as u32 - 4).map(|s| s as f32) {
            let bend = way(s + 1.5).with_y(0.0).angle_between(way(s - 1.5).with_y(0.0)) / 3.0;
            let ahead = way(s);
            if s as u32 % 6 == 0 {
                println!("{s} {:?} y {:.1} 비탈 {:.0}도 굽이 {:.0}", polar(PEAL, at(s, 0.0)).map(f32::round), at(s, 0.0).y, ahead.y.asin().to_degrees(), 1.0 / bend.max(1e-3));
            }
            assert!(bend < 1.0 / 6.0 && ahead.y > -0.4, "{s} {bend} {}", ahead.y);
            let [back, side] = along(at(s, 2.0));
            assert!((back - s).abs() < 0.8 && (side - 2.0).abs() < 0.2, "{s} {back} {side}");
        }
    }

    /// 떨어진 종은 마당의 한가운데에서 나와, 오르는 아귀에 빠지지도 틀의 다리에 걸리지도 않고 덧문에 이른다.
    #[test]
    fn the_bell_rolls_round_the_hatch() {
        use super::super::peal::{HATCH, MOUTH, posts};
        let long: f32 = COURT.windows(2).map(|p| p[0].distance(p[1])).sum();
        assert!((long + LANDS).abs() < 0.3 && COURT[COURT.len() - 1].distance(LINE[0]) < 0.1, "{long}");
        for s in (0..=28).map(|s| -s as f32) {
            // 누운 종은 옆으로 길다. 바닥에 닿는 것은 그 가운데의 줄이다.
            for side in [-2.8, 0.0, 2.8] {
                let p = at(s, side);
                let [r, a] = polar(PEAL, p);
                let hole = (MOUTH[0]..MOUTH[1]).contains(&r) && (HATCH[0]..HATCH[1]).contains(&((a + 180.0).rem_euclid(360.0) - 180.0));
                assert!(!hole && r < 21.0, "{s} {side} {r} {a}");
                assert!(posts().iter().all(|q| q.with_y(0.0).distance(p.with_y(0.0)) > 0.6), "{s} {side}");
            }
        }
    }

    /// 달리면 한 번도 치이지 않고, 종은 늘 뒤처진 사람의 뒤에 있으며 뒤로 가지 않고, 홍예에 걸린다.
    #[test]
    fn runners_outrun_the_bell() {
        for players in ALL {
            let mut w = wake(players, 9, 0.0);
            let (mut last, mut nearest) = (LANDS, f32::MAX);
            while w.room() == Some(PEAL) {
                w.step([w.bot(0), w.bot(1)]);
                assert!(w.time() < 60 * 40, "{players:?} {:?} {}", great(&w), far(&w, players[0]));
                assert!(w.players.iter().flatten().all(|p| p.active()), "{players:?} {:?} {} {}", great(&w), far(&w, 0), far(&w, 1));
                if let (Great::Rolling(s), Some(PEAL)) = (great(&w), w.room()) {
                    assert!(s >= last, "{s} {last}");
                    nearest = nearest.min(far(&w, 0).min(far(&w, 1)) - s);
                    last = s;
                }
            }
            println!("{players:?} {}틱, 가장 가까이 {nearest:.1}, 마지막 {last:.0}", w.time());
            assert!(nearest > ROUND + 5.0 && last > ARCH[0] - 60.0, "{players:?} {nearest} {last}");
        }
    }

    /// 멈춘 사람은 몇 번이고 앞에서 다시 서고, 0.6배로 달려도 끝까지 간다.
    #[test]
    fn the_bell_carries_whoever_dawdles_to_the_door() {
        for (players, slow, pace) in [(&[0][..], 0, 0.0), (&[0], 0, 0.6), (&[1], 1, 0.6), (&[0, 1], 0, 0.6), (&[0, 1], 1, 0.0)] {
            let mut w = wake(players, 9, 0.0);
            // 자던 종을 깨운다.
            (0..30).for_each(|_| w.step([w.bot(0), w.bot(1)]));
            let mut hits = 0;
            while w.room() == Some(PEAL) && great(&w) != Great::Stuck {
                let mut inputs = [w.bot(0), w.bot(1)];
                inputs[slow].stick *= pace;
                inputs[slow].jump &= pace > 0.0;
                let was = w.players[slow].as_ref().unwrap().active();
                w.step(inputs);
                hits += u32::from(was && !w.players[slow].as_ref().unwrap().active());
                w.heroes.iter_mut().for_each(|h| h.hp = 100.0);
                assert!(w.time() < 60 * 150, "{players:?} {pace} {:?} {}", great(&w), far(&w, slow));
            }
            println!("{players:?} {slow} {pace}: {}초, 받아 옮김 {hits}", w.time() / 60);
            assert!(run(&mut w, 60 * 40, |w, i| w.bot(i), |w| w.room() != Some(PEAL)), "{players:?} {pace}");
        }
    }

    /// 마당의 흉벽을 어디서 뛰어넘어도, 종을 떨어뜨리기 전에도 뒤에도 지붕 길의 아래쪽에 내려서지 못한다.
    #[test]
    fn nobody_leaps_the_parapet() {
        for tolled in [false, true] {
            for a in (0..24).map(|k| 7.5 + 15.0 * k as f32) {
                let mut w = wake(&[0, 1], 8, 0.0);
                if tolled {
                    w.level.switches.iter_mut().filter(|s| s.group == TOLL).for_each(|s| s.on_until = u32::MAX);
                }
                w.players[0].as_mut().unwrap().seat(spot(PEAL, 18.5, a, CROWN + RADIUS), turn(a) * Vec3::X);
                for _ in 0..400 {
                    let p = w.players[0].as_ref().unwrap();
                    let jump = polar(PEAL, p.pos)[0] > 19.0 && (p.ground.is_some() || p.vel.y > 0.0 || p.air_jump && !p.held.jump);
                    let input = Input { jump, ..crate::rooms::Bot::new(&w, 0, p).walk(spot(PEAL, 50.0, a, CROWN)) };
                    w.step([input, Input::IDLE]);
                    let p = w.players[0].as_ref().unwrap();
                    let far = outside(p.pos).filter(|_| p.ground.is_some()).map_or(0.0, |o| o[0]);
                    assert!(far < if tolled { 48.0 } else { PLANK[0] }, "{tolled} {a} {far}");
                }
                assert_eq!(w.level.group_on(TOLL, w.tick), tolled, "{a}");
            }
        }
    }

    /// 지붕을 내려가는 동안 이정표는 앞으로만 옮는다.
    #[test]
    fn camps_never_go_back() {
        for players in ALL {
            let mut w = wake(players, 7, 0.0);
            let mut seen = vec![7];
            while w.room() == Some(PEAL) {
                w.step([w.bot(0), w.bot(1)]);
                let camp = w.level.floor.as_ref().unwrap().camp.unwrap();
                if seen.last() != Some(&camp) {
                    seen.push(camp);
                }
                assert!(w.time() < 60 * 90, "{players:?} {seen:?}");
            }
            assert!(seen.starts_with(&[7, 8, 9, 10]) && seen.is_sorted(), "{players:?} {seen:?}");
        }
    }

    /// 종이 떨어진 뒤에 저장하고 마당에서 이으면 종은 매달려 있지 않고 떨어져 있다.
    #[test]
    fn the_bell_stays_down_after_a_rest() {
        let mut w = wake(&[0], 8, 0.0);
        w.level.switches.iter_mut().filter(|s| s.group == TOLL).for_each(|s| s.on_until = u32::MAX);
        w.step([Input::IDLE; 2]);
        assert_eq!(great(&w), Great::Falling(FALL));
        assert!(run(&mut w, 60 * 60, |w, i| w.bot(i), |w| w.room() != Some(PEAL)));
    }

    /// 유리 위로 걸어서는 발판이 눌리지도 널다리를 비켜 가지도 못한다.
    #[test]
    fn the_glass_is_no_way_round() {
        for hop in [62.0, 64.5, 65.5, 66.5, 71.0] {
            let mut w = wake(&[0, 1], 9, 0.0);
            w.players[0].as_mut().unwrap().seat(at(64.0, 0.0) + Vec3::Y * (GLASS[1] + RADIUS), way(64.0));
            for _ in 0..400 {
                let p = w.players[0].as_ref().unwrap();
                let s = along(p.pos)[0];
                let jump = s > hop && (p.ground.is_some() || p.vel.y > 0.0 || p.air_jump && !p.held.jump);
                let input = Input { jump, ..crate::rooms::Bot::new(&w, 0, p).walk(at(s + 4.0, 0.0)) };
                w.step([input, Input::IDLE]);
                let p = w.players[0].as_ref().unwrap();
                assert!(along(p.pos)[0] < LEAF[0] && w.level.floor.as_ref().unwrap().belfry.peal.pressed == [false; 2], "{hop} {:?}", along(p.pos));
            }
        }
    }

    /// 내 발판은 짝의 널다리를 눕히고, 혼자면 제 것을 눕힌다. 눕기 전에는 앞만 눌러도 그 앞에 선다.
    #[test]
    fn my_plate_lowers_the_other_leaf() {
        for (players, want) in [(&[0][..], [1.0, 0.0]), (&[0, 1], [0.0, 1.0])] {
            let mut w = wake(players, 9, 0.0);
            let stand = |s: f32, side: f32| at(s, side) + Vec3::Y * RADIUS;
            w.players[0].as_mut().unwrap().seat(stand(PLATE, -LANE[0]), way(PLATE));
            if let Some(p) = &mut w.players[1] {
                p.seat(stand(64.0, LANE[0]), way(64.0));
            }
            (0..LOWER + 20).for_each(|_| w.step([Input::IDLE; 2]));
            let floor = w.level.floor.as_ref().unwrap();
            assert_eq!(floor.belfry.peal.leaves.map(|n| floor.sets[n].value), want, "{players:?}");
        }
    }
}
