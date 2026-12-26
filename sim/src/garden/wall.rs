//! 성벽 위의 이어달리기. 무너진 성벽이 큰 탑 셋을 감고 돌며 하늘로 오르고, 끊긴 여섯 자리를 바람길이 잇는다. x는 방의 서쪽 끝부터 잰다.
//!
//! 들머리 | 첫째 굽이(틈 둘) | 바람개비 탑 | 둘째 굽이(틈 둘) | 덩굴 벼랑 | 셋째 굽이(틈 둘) | 문 앞
//!
//! 틈마다 규칙은 하나다: 제 바람은 저를 싣지 않는다. 1P가 바람개비를 불면 2P가 돌아가는 길로, 2P가 회오리를 세우면 1P가 넘어가는 길로 건넌다.
//! 바람개비와 바람구멍은 틈의 양쪽에 다 있어, 먼저 내린 사람이 곧 남은 짝의 바람이 된다. 혼자면 제 바람에 실린다.
//! 걸어서도 날아서도 틈을 넘지 못하게 가운데를 보이지 않는 막이 막고, 바람길에 실린 사람만 그 막을 지난다.

use glam::{Quat, Vec2, Vec3};

use super::WALL;
use super::tree::spring;
use crate::camera::{BEHIND, Shot, View, Way};
use crate::castle::sees_enemy;
use crate::current::Current;
use crate::level::{EnemyKind, Lesson, Level, Look, Sign, Switch, SwitchKind};
use crate::rooms::{Bot, beasts, bell, plate, slide};
use crate::rpg::{Element, STAR};
use crate::spell::Spell;
#[cfg(test)]
use crate::RADIUS;
use crate::{Input, World};

pub const WIDE: f32 = 530.0;
/// 앞마당에서 들어서는 자리와, 무대로 나가는 문.
pub(super) const ENTER: (Vec3, Vec3) = (Vec3::new(12.0, 0.0, -4.6), Vec3::Z);
pub(super) const LEAVE: Vec3 = Vec3::new(526.0, 24.0, 0.0);
const DEEP: [f32; 2] = [-60.0, 66.0];
const SKY: f32 = 60.0;

/// 성벽이 감고 도는 원. 축의 x와 z, 가운데 선의 반지름, 서쪽 끝의 각(도, 정남이 0이고 동쪽으로 커진다).
pub const ARCS: [([f32; 2], f32, f32); 3] = [([102.0, -75.13], 100.0, -41.3), ([265.0, -43.99], 72.0, -52.34), ([419.07, -31.27], 74.0, -65.0)];
/// 성벽의 성한 토막: 굽이의 번호, 둘레를 따라 잰 처음과 끝, 고르게 나눈 마디마다의 윗면.
pub const STATIONS: [(usize, [f32; 2], &[f32]); 9] = [
    (0, [0.0, 26.0], &[0.0, 0.0, 0.8, 0.8]), (0, [55.0, 86.0], &[2.6, 2.6, 4.2, 4.2]), (0, [115.0, 144.2], &[5.0, 5.0, 6.0, 6.0]),
    (1, [0.0, 24.0], &[6.0, 6.4, 6.4]), (1, [52.0, 80.0], &[8.8, 8.8, 10.4, 10.4]), (1, [108.0, 131.5], &[12.6, 12.6, 12.0]),
    (2, [0.0, 22.0], &[24.0, 24.6, 24.6]), (2, [50.0, 79.0], &[27.2, 27.2, 28.6, 28.6]), (2, [108.0, 129.15], &[25.2, 25.2, 24.0]),
];
/// 성벽 길의 반폭. 가장자리의 성가퀴는 그 안쪽에 선다.
pub const HALF: f32 = 5.0;
/// 끊긴 자리의 서쪽 토막. 동쪽 토막은 그다음이다.
pub const GAPS: [usize; 6] = [0, 1, 3, 4, 6, 7];
/// 평평한 자리: 서쪽 끝, 동쪽 끝, 윗면, 남북의 반폭. 들머리, 바람개비 탑, 덩굴 벼랑의 밑 셋과 위, 문 앞.
pub const FLATS: [([f32; 2], f32, f32); 7] = [([-1.0, 40.0], 0.0, 9.0), ([164.0, 211.0], 6.0, 7.0), ([318.0, 324.8], 12.0, 7.0), ([324.8, 329.0], 11.5, 7.0), ([329.0, 342.0], 11.0, 7.0), ([342.0, 357.0], 24.0, 7.0), ([499.0, 530.0], 24.0, 9.0)];
/// 마지막 굽이에서 문 앞까지 곧게 뻗은 다리의 두 끝.
pub const BRIDGE: [Vec3; 2] = [Vec3::new(459.0, 24.0, 31.1), Vec3::new(504.0, 24.0, -0.4)];

// 스위치의 번호. 틈의 바람개비는 `TURN`부터 떠나는 쪽의 여섯, 내리는 쪽의 여섯이다.
pub const VANE: usize = WALL + 5;
/// 벼랑의 말뚝을 깨우는 발판과, 먼저 오른 사람이 짝에게 내놓는 계단.
const PAD: usize = WALL + 8;
const STAIR: usize = WALL + 9;
pub const TURN: usize = WALL + 10;

/// 바람개비 탑을 가로막는 문틀의 x와, 문의 남북 끝.
pub const GATE: f32 = 192.0;
pub const DOOR: [f32; 2] = [2.6, 6.0];
/// 회오리에서 한 번 더 뛰어야 보이는 바람개비.
pub const HIGH: Vec3 = Vec3::new(190.6, 13.7, 0.0);
/// 바람개비 밑의 화로. 1P가 돌기둥이나 장화로 혼자 떠올라도 2P가 불을 켜야 문이 열린다.
const FLAME: Vec3 = Vec3::new(189.6, 6.9, 0.0);
/// 두 번 뛰어야 닿는 북쪽 창턱.
pub const SILL: Vec3 = Vec3::new(176.0, 11.6, -7.2);
/// 벼랑의 발판과 꼭대기의 말뚝. 말뚝은 벼랑의 끝에 맞춰야 다리의 끝이 턱이 되지 않는다. 바닥에서는 너무 가팔라 덩굴이 붙지 않고, 발판에 솟은 돌기둥 위에서만 닿는다.
const FOOT: Vec3 = Vec3::new(327.6, 11.5, 0.0);
const STAKE: Vec3 = Vec3::new(342.0, 24.0, 0.0);
/// 먼저 오른 사람이 짝에게 내놓는 디딤판의 윗면.
const STEPS: [Vec3; 2] = [Vec3::new(335.0, 16.0, 0.0), Vec3::new(339.6, 20.0, 0.0)];

/// `arc`번 굽이를 둘레로 `s`만큼 돌아, 가운데 선에서 축의 바깥쪽으로 `out`만큼 떨어진 높이 `y`의 자리.
pub fn spot(arc: usize, s: f32, out: f32, y: f32) -> Vec3 {
    let ([x, z], r, from) = ARCS[arc];
    let (sin, cos) = (from.to_radians() + s / r).sin_cos();
    Vec3::new(x + (r + out) * sin, y, z + (r + out) * cos)
}

/// `station`번 토막에서 둘레로 `s`인 자리의 윗면.
pub fn top(station: usize, s: f32) -> f32 {
    let (_, [from, to], tops) = STATIONS[station];
    let at = ((s - from) / (to - from)).clamp(0.0, 1.0) * (tops.len() - 1) as f32;
    let n = (at as usize).min(tops.len() - 2);
    tops[n] + (tops[n + 1] - tops[n]) * (at - n as f32)
}

/// 토막을 이루는 곧은 조각마다 가운데 선의 두 끝.
pub fn pieces(station: usize) -> impl Iterator<Item = [Vec3; 2]> {
    let (arc, [from, to], tops) = STATIONS[station];
    let at = move |n: usize| { let s = from + (to - from) * n as f32 / (tops.len() - 1) as f32; spot(arc, s, 0.0, tops[n]) };
    (1..tops.len()).map(move |n| [at(n - 1), at(n)])
}

/// 틈의 한쪽에서 짝을 돕거나 바람을 타는 자리들. 앞의 것은 떠나는 쪽, 뒤의 것은 내리는 쪽이다.
struct Side {
    vane: Vec3,
    hole: Vec3,
    /// 바람개비를 불 자리와 회오리를 세울 자리.
    blow: Vec3,
    raise: Vec3,
}

/// `n`번째 틈의 떠나는 쪽과 내리는 쪽.
fn ends(n: usize) -> [Side; 2] {
    let (arc, [_, e], _) = STATIONS[GAPS[n]];
    let far = STATIONS[GAPS[n] + 1].1[0];
    let near = |s: f32, out: f32, y: f32| spot(arc, e + s, out, top(GAPS[n], e + s) + y);
    let over = |s: f32, out: f32, y: f32| spot(arc, far + s, out, top(GAPS[n] + 1, far + s) + y);
    [
        Side { vane: near(-6.5, -3.5, 1.5), hole: near(-2.0, 0.8, 0.0), blow: near(-11.5, -3.3, 0.0), raise: near(-2.0, -1.7, 0.0) },
        Side { vane: over(3.0, -3.6, 1.5), hole: over(7.5, 1.0, 0.0), blow: over(8.2, -3.3, 0.0), raise: over(7.5, -1.5, 0.0) },
    ]
}

/// 틈의 가운데에 홀로 남은 성벽의 심: 둘레로 잰 자리(틈의 몇 분의 몇), 바깥으로 벗어난 거리, 두 단 가운데보다 높은 만큼.
pub const STUMPS: [&[[f32; 3]]; 6] = [&[[0.5, 0.0, 5.0]], &[[0.5, 0.0, 6.5]], &[[0.5, 0.5, 6.0]], &[[0.52, -0.5, 4.5]], &[[0.5, 0.0, 8.0]], &[[0.5, 0.0, 6.0]]];
/// 돌린 바람이 심을 비켜 가는 길: 바깥으로 크게, 성벽의 밑으로 잠겼다가, 탑과 성벽의 사이로, 탑 쪽으로 넘어 들며, 허공으로 멀리, 언덕을 보며 길게 내려간다. 단위는 `STUMPS`와 같다.
const ROUND: [&[[f32; 3]]; 6] = [
    &[[0.24, 5.5, 3.4], [0.5, 9.5, 4.6], [0.78, 7.0, 4.2]],
    &[[0.24, 6.5, 1.2], [0.5, 10.0, -1.8], [0.77, 7.2, 1.6]],
    &[[0.24, -4.5, 4.0], [0.5, -9.0, 5.0], [0.74, -6.6, 4.2]],
    &[[0.22, 5.4, 3.0], [0.5, 8.4, 4.6], [0.76, 3.6, 7.0]],
    &[[0.2, 8.0, 3.6], [0.5, 14.0, 6.5], [0.8, 8.5, 5.0]],
    &[[0.22, 7.0, 5.0], [0.5, 12.0, 6.0], [0.8, 8.0, 4.0]],
];
/// 띄운 바람이 심을 넘는 높이.
const OVER: [f32; 6] = [11.0, 12.5, 12.0, 13.0, 15.0, 13.0];

/// `n`번째 틈의 물길 셋: 심에 부딪혀 되돌아오는 길, 돌린 길, 띄운 길. 뒤의 둘은 서로 다른 자리에 내려, 넘어온 사람이 먼저 내린 짝의 머리 위를 지나 다음 틈 앞에 선다.
fn lines(n: usize) -> [Vec<Vec3>; 3] {
    let (arc, [_, e], _) = STATIONS[GAPS[n]];
    let far = STATIONS[GAPS[n] + 1].1[0];
    let (low, high) = (top(GAPS[n], e), top(GAPS[n] + 1, far));
    let near = |s: f32, out: f32, y: f32| spot(arc, e + s, out, top(GAPS[n], e + s) + y);
    let mid = |[t, out, y]: [f32; 3]| spot(arc, e + (far - e) * t, out, low + (high - low) * t + y);
    let over = |s: f32, out: f32, y: f32| spot(arc, far + s, out, top(GAPS[n] + 1, far + s) + y);
    let mouth = [near(-9.5, 0.8, 1.1), near(-5.0, 0.8, 1.2), near(-0.5, 0.8, 2.0)];
    let back = [near(4.5, 0.6, 3.6), near(8.4, -1.6, 5.2), near(9.0, -7.0, 6.4), near(4.0, -11.4, 6.8), near(-4.0, -10.6, 6.0), near(-10.0, -6.2, 4.3), near(-14.2, -3.2, 1.7), near(-18.0, -2.4, 0.65)];
    let side = if n == 2 || n == 3 { -1.0 } else { 1.0 };
    let turned = ROUND[n].iter().map(|&p| mid(p)).chain([over(0.5, 2.6 * side, 2.3), over(6.0, -0.8, 0.65)]);
    let lifted = [[0.16, 1.4, 5.2], [0.42, 0.0, OVER[n]], [0.7, -1.0, OVER[n] + 0.5]].map(mid).into_iter().chain([over(2.0, -1.8, 7.6), over(8.0, -2.4, 3.0), over(13.4, -2.5, 0.65)]);
    [mouth.into_iter().chain(back).collect(), mouth.into_iter().chain(turned).collect(), mouth.into_iter().chain(lifted).collect()]
}

/// 두 점을 지나는, 윗면이 비스듬한 상자. `drop`만큼 두껍고 `wide`의 폭이다.
fn plank(l: &mut Level, [a, b]: [Vec3; 2], [from, to]: [f32; 2], [low, high]: [f32; 2], over: f32) {
    let way = (b - a).normalize();
    let side = way.cross(Vec3::Y).normalize();
    let up = side.cross(way);
    let block = l.wall(Vec3::ZERO, Vec3::new(a.distance(b) + over * 2.0, high - low, to - from), Look::Stage);
    let block = &mut l.blocks[block];
    block.center = a.midpoint(b) + side * (from + to) / 2.0 + up * (low + high) / 2.0;
    block.rot = Quat::from_mat3(&glam::Mat3::from_cols(way, up, side));
}

pub(super) fn build(l: &mut Level, at: f32) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(at + x, y, z);
    let here = Vec3::X * at;
    let [north, south] = DEEP;
    for (from, to) in [(v(-1.0, -30.0, north), v(0.0, SKY, south)), (v(WIDE, -30.0, north), v(WIDE + 1.0, SKY, south)), (v(-1.0, -30.0, north - 1.0), v(WIDE + 1.0, SKY, north)), (v(-1.0, -30.0, south), v(WIDE + 1.0, SKY, south + 1.0))] {
        l.wall(from, to, Look::Unseen);
    }
    for ([west, east], y, deep) in FLATS {
        l.wall(v(west, y - 14.0, -deep), v(east, y, deep), Look::Stage);
    }
    // 성벽 길과 양옆의 성가퀴. 안쪽이 높고, 카메라가 넘겨다보는 바깥쪽은 낮다.
    for n in 0..STATIONS.len() {
        for ends in pieces(n) {
            let ends = ends.map(|p| p + here);
            plank(l, ends, [-HALF, HALF], [-6.0, 0.0], 0.15);
            plank(l, ends, [-HALF, 0.55 - HALF], [0.0, 1.5], 0.0);
            plank(l, ends, [HALF - 0.45, HALF], [0.0, 0.8], 0.0);
        }
    }
    let bridge = BRIDGE.map(|p| p + here);
    plank(l, bridge, [-4.5, 4.5], [-6.0, 0.0], 0.0);
    plank(l, bridge, [-4.5, -4.0], [0.0, 1.5], 0.0);
    plank(l, bridge, [4.05, 4.5], [0.0, 0.8], 0.0);

    // 여섯 틈
    let first = l.floor_mut().currents.len();
    for n in 0..GAPS.len() {
        let [near, far] = ends(n);
        let lines = lines(n).map(|line| line.into_iter().map(|p| p + here).collect::<Vec<_>>());
        l.current(Current { speed: 13.0, turn: Some(TURN + n), lift: Some(near.hole + here), relay: Some((TURN + 6 + n, far.hole + here)), ..Current::new(&[&lines[0], &lines[1], &lines[2]]) });
        for (group, vane) in [(TURN + n, near.vane), (TURN + 6 + n, far.vane)] {
            l.switches.push(Switch { kind: SwitchKind::Vane, ..bell(group, vane + here, Some(480)) });
        }
        let (arc, [_, e], _) = STATIONS[GAPS[n]];
        let far = STATIONS[GAPS[n] + 1].1[0];
        let (low, high) = (top(GAPS[n], e), top(GAPS[n] + 1, far));
        for &[t, out, up] in STUMPS[n] {
            let foot = spot(arc, e + (far - e) * t, out, 0.0);
            let y = low.midpoint(high) + up;
            let block = l.wall(here + foot + Vec3::new(-2.1, y - 40.0, -2.1), here + foot + Vec3::new(2.1, y, 2.1), Look::Stage);
            l.blocks[block].rot = Quat::from_rotation_y((foot.x - ARCS[arc].0[0]).atan2(foot.z - ARCS[arc].0[1]));
        }
        // 틈의 가운데를 막는 막. 물길에 실린 사람만 지난다.
        let ([x, z], r, _) = ARCS[arc];
        let veil = l.wall(v(x - 0.3, -30.0, z + 5.0), v(x + 0.3, SKY, z + r + 60.0), Look::Unseen);
        let turn = Quat::from_rotation_y(middle_angle(n));
        l.blocks[veil].rot = turn;
        l.blocks[veil].center = v(x, 0.0, z) + turn * (l.blocks[veil].center - v(x, 0.0, z));
    }
    beasts(l, first);

    // 바람개비 탑: 2P가 화로를 켜고 회오리를 세우면, 1P가 떠올라 한 번 더 뛰어 높은 바람개비를 분다.
    let [a, b] = [GATE - 0.4, GATE + 0.4];
    for ([from, to], [low, high], look) in [([-7.0, DOOR[0]], [6.0, 17.0], Look::Stage), ([DOOR[1], 7.0], [6.0, 17.0], Look::Stage), ([DOOR[0], DOOR[1]], [10.0, 17.0], Look::Stage), ([-7.0, 7.0], [17.0, SKY], Look::Unseen), ([north, -7.0], [-30.0, SKY], Look::Unseen), ([7.0, south], [-30.0, SKY], Look::Unseen)] {
        l.wall(v(a, low, from), v(b, high, to), look);
    }
    let gate = l.wall(v(a, 6.0, DOOR[0]), v(b, 10.0, DOOR[1]), Look::Gate(VANE));
    slide(l, VANE, gate, Vec3::NEG_Y * 4.2, true);
    let [west, east] = [HIGH.x - 3.0, HIGH.x + 1.0];
    l.wall(v(west, 10.6, -2.2), v(east, 11.0, 2.2), Look::Stage);
    l.wall(v(west + 0.4, 11.0, -2.2), v(east, 16.0, -1.8), Look::Stage);
    // 밑에서도 바람개비가 비쳐 보인다. 막은 스킬을 지나 보내므로 돌풍은 그 뒤의 보이지 않는 벽이 막는다.
    for (from, to) in [((west, -2.2), (west + 0.2, 2.2)), ((west + 0.2, 2.0), (east, 2.2))] {
        l.wall(v(from.0, 11.0, from.1), v(to.0, 13.6, to.1), Look::Barrier);
    }
    for (from, to) in [((west + 0.2, -2.2), (west + 0.4, 2.0)), ((west + 0.4, 1.8), (east, 2.0))] {
        l.wall(v(from.0, 11.0, from.1), v(to.0, 13.6, to.1), Look::Unseen);
    }
    l.switches.push(Switch { kind: SwitchKind::Vane, ..bell(VANE, here + HIGH, None) });
    l.switches.push(Switch { kind: SwitchKind::Brazier, ..bell(VANE, here + FLAME, Some(900)) });
    l.slab(here + SILL, Vec2::new(5.0, 1.6), Look::Stage);

    // 덩굴 벼랑: 발판에 선 2P를 1P가 돌기둥으로 올려 주면, 2P가 꼭대기의 말뚝까지 다리를 놓는다.
    for [from, to] in [[north, -7.0], [7.0, south]] {
        l.wall(v(342.0, -30.0, from), v(342.6, SKY, to), Look::Unseen);
    }
    plate(l, PAD, here + FOOT, None);
    l.anchor(here + STAKE, Some(PAD));
    // 한 사람이 오르면 계단이 나타나, 뒤처진 짝도 두 번 뛰어 오른다.
    l.switches.push(Switch { kind: SwitchKind::Touch, ..bell(STAIR, v(345.0, 24.5, 0.0), None) });
    for top in STEPS.map(|step| here + step) {
        l.mover(top, top, Vec2::new(3.6, 8.0), 4.0, 0.0);
        l.floor_mut().movers.last_mut().expect("방금 놓았다").group = Some(STAIR);
    }
    // 문 앞에서
    l.wall(v(527.6, 10.0, -9.0), v(WIDE, 44.0, 9.0), Look::Stage);
    l.switches.push(bell(WALL, v(519.0, 26.4, 0.0), None));

    for ([west, east], y) in [([-1.0, 192.0], -7.0), ([192.0, 342.0], 0.0), ([342.0, WIDE + 1.0], 13.0)] {
        l.net([at + west, at + east], DEEP, y);
    }
    // 내려서는 자리에서 기다리는 적. 바람길이 한 번에 하나씩 데려가므로 많지 않다.
    for (station, s, kind) in [(1, 17.0, EnemyKind::Chaser), (4, 15.0, EnemyKind::Spiky), (7, 15.5, EnemyKind::Chaser)] {
        let (arc, [from, _], _) = STATIONS[station];
        l.add_enemy(kind, here + spot(arc, from + s, -1.0, top(station, from + s) + 0.6), Vec3::ZERO);
    }
    let on = |station: usize, s: f32, out: f32, y: f32| {
        let (arc, [from, _], _) = STATIONS[station];
        here + spot(arc, from + s, out, top(station, from + s) + y)
    };
    // 바람길의 가운데마다 놓인 동전이 어디로 가는 길인지 알린다.
    for n in 0..GAPS.len() {
        let coins: Vec<Vec3> = [1, 2].into_iter().flat_map(|line| { let c = &l.floor_mut().currents[first + n]; [0.42, 0.62].map(|t| c.at(line, c.length(line) * t)) }).collect();
        l.floor_mut().coins.extend(coins);
    }
    let floor = l.floor_mut();
    floor.coins.extend([v(24.0, 1.0, 3.0), v(27.0, 1.0, 3.0), v(172.0, 7.0, -4.0), v(334.0, 20.0, 0.0), v(470.0, 25.0, 23.4), v(480.0, 25.0, 16.4)]);
    // 꼬마별 대롱은 창턱에서 반짝인다.
    floor.finds.push((here + SILL + Vec3::new(1.0, 0.8, 0.2), STAR));
    floor.camps.extend([v(6.5, 0.0, 3.0), on(1, 15.0, 3.2, 0.0), v(170.0, 6.0, 4.0), v(199.0, 6.0, 1.0), on(4, 14.0, 3.2, 0.0), v(321.5, 12.0, 2.0), v(345.0, 24.0, -3.0), on(7, 14.5, 3.2, 0.0), v(508.0, 24.0, 3.0)]);
    for (spot, big) in [(on(0, 8.0, 3.4, 0.8), false), (on(2, 20.0, -3.4, 0.8), false), (v(206.0, 6.8, 4.6), false), (on(5, 19.0, -3.4, 0.8), false), (v(349.0, 24.8, -5.4), false), (v(514.0, 24.8, 5.0), true)] {
        l.add_fruit(spot, big);
    }
    // 첫 틈과 탑과 벼랑에서만 무엇을 쓸지 알린다. 나머지 틈은 같은 규칙이다.
    let along = spot(0, 21.0, 0.0, 0.0) - spot(0, 20.0, 0.0, 0.0);
    for (player, element, pos, across) in [
        (0, Element::Wind, here + spot(0, 17.6, -5.8, 4.4), along), (1, Element::Wind, here + spot(0, 23.4, -5.8, 4.4), along),
        (0, Element::Wind, v(181.0, 11.4, -6.6), Vec3::X), (1, Element::Fire, v(185.4, 11.4, -6.6), Vec3::X),
        (0, Element::Earth, v(331.0, 15.8, -8.6), Vec3::X), (1, Element::Earth, v(336.4, 15.8, -8.6), Vec3::X),
    ] {
        l.signs.push(Sign { lesson: Lesson::Cast(element), player, pos, across });
    }
    views(l, at);
}

/// 굽이마다 성벽에서 20m 떨어진 허공에서 큰 탑을 마주 보고 함께 돈다. 스틱의 오른쪽이 늘 앞으로 가는 쪽이다.
fn views(l: &mut Level, at: f32) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(at + x, y, z);
    let line = |x: f32, z: f32, shot: Shot| View::Chase { way: Way::Line(Vec3::new(x, 0.0, z).normalize()), shot };
    let [north, south] = DEEP;
    // 벼랑은 옆에서, 탑은 바람개비가 비쳐 보이는 남서쪽 위에서 본다.
    l.shot(v(323.5, -20.0, -9.0), v(342.4, SKY, 9.0), View::side(Vec3::NEG_Z, Vec3::ZERO));
    l.shot(v(172.0, -20.0, -9.0), v(208.0, SKY, 9.0), line(0.75, -0.66, Shot { back: 14.0, up: 9.0, ahead: 3.0, aim: 2.4, lens: 58.0, solid: false }));
    for (n, [from, to]) in [[-1.0, 172.0], [208.0, 323.5], [342.4, 464.0]].into_iter().enumerate() {
        let ([x, z], ..) = ARCS[n];
        l.both(v(from, -30.0, north), v(to, SKY, south), View::Chase { way: Way::Round { axis: v(x, 0.0, z), turn: 0.0 }, shot: SPAN });
    }
    l.shot(v(464.0, -30.0, north), v(505.0, SKY, south), line(0.62, -0.78, Shot { back: 13.0, up: 6.0, ahead: 4.0, aim: 1.6, lens: 58.0, solid: false }));
    l.shot(v(505.0, -30.0, north), v(WIDE + 1.0, SKY, south), line(1.0, 0.0, BEHIND));
    l.beat(VANE, 70, View::glide([v(180.0, 13.0, 15.0), v(183.0, 11.5, 13.0)], [v(191.0, 8.5, 3.0); 2]));
    // 첫눈에, 탈 바람길을 따라 허공을 미끄러지며 탑을 감아 오르는 성벽을 본다.
    l.floor_mut().reveals.push((5, View::glide([v(4.0, 9.0, 24.0), v(62.0, 13.0, 52.0)], [v(34.0, 2.0, 2.0), v(98.0, 5.0, 14.0)])));
}
/// 허공에서 성벽을 마주 보는 화면.
const SPAN: Shot = Shot { back: 17.0, up: 8.0, ahead: 2.0, aim: 1.8, lens: 56.0, solid: false };

/// 마지막 바람이 언덕을 드러내기 시작하는, 길의 몇 분의 몇과 그 틱.
const RISE: (f32, u32) = (0.5, 90);

/// 마지막 틈을 건너는 동안 눈이 성벽의 높이로 잠기고, 무대의 언덕이 화면으로 솟아오른다. 비추었으면 `true`.
pub(super) fn rise(w: &mut World) -> bool {
    let Some(floor) = &w.level.floor else { return false };
    let last = floor.currents.len() - 1;
    let Some(c) = floor.currents.last().filter(|c| c.relay.is_some()) else { return false };
    let far = |p: &crate::Player| p.stream.filter(|r| r.current == last && r.line > 0).is_some_and(|r| r.far > c.length(r.line) * RISE.0);
    if !w.players.iter().flatten().any(far) {
        return false;
    }
    let at = super::SPANS[5][0];
    let v = |x: f32, y: f32, z: f32| Vec3::new(at + x, y, z);
    w.moment(View::track([v(430.0, 33.0, 68.0), v(437.0, 26.5, 66.0)], [v(456.0, 27.0, 30.0), v(462.0, 27.0, 26.0)]), RISE.1)
}

/// 틈의 한가운데를 축에서 본 각(라디안).
fn middle_angle(n: usize) -> f32 {
    let (arc, [_, e], _) = STATIONS[GAPS[n]];
    ARCS[arc].2.to_radians() + e.midpoint(STATIONS[GAPS[n] + 1].1[0]) / ARCS[arc].1
}

/// `p`까지 오며 지난 틈의 수. 걸어서 이어진 자리에 있는 두 사람은 이 수가 같다.
fn past(p: Vec3) -> usize {
    let arc = if p.x < 188.0 { 0 } else if p.x < 335.0 { 1 } else { 2 };
    let [x, z] = ARCS[arc].0;
    let a = (p.x - x).atan2(p.z - z);
    (0..GAPS.len()).filter(|&n| STATIONS[GAPS[n]].0 < arc || STATIONS[GAPS[n]].0 == arc && middle_angle(n) < a).count()
}

pub(super) fn goal(w: &World) -> &'static str {
    let at = super::SPANS[5][0];
    let on = |group| w.level.group_on(group, w.tick);
    let open = |group| w.level.gates.iter().any(|g| g.group == group && g.t >= 1.0);
    let mut spots: Vec<Vec3> = w.players.iter().flatten().map(|p| if p.active() { p.pos } else { p.safe } - Vec3::X * at).collect();
    spots.sort_by(|a, b| a.x.total_cmp(&b.x));
    let Some((&back, &front)) = spots.first().zip(spots.last()) else { return "" };
    match past(back) {
        _ if on(WALL) => "팔랑의 무대로 가자",
        6 => "성벽 끝의 종을 울리자",
        n if n < past(front) => "남은 짝의 바람길을 건너편에서 이어 주자",
        2 if front.x < GATE && !open(VANE) && back.x > 160.0 => "화로를 켜고 떠올라 바람개비를 불자",
        4 if back.x > 318.0 && back.x < 342.0 && back.y < 23.0 => "돌기둥에 올라 덩굴 다리를 놓자",
        _ if w.solo() => "바람개비를 불거나 회오리를 세워, 바람길을 타고 건너자",
        _ => "제 바람은 저를 싣지 못한다. 짝의 바람을 타고 건너자",
    }
}

/// 성벽 길 위의 `p`가 있는 굽이와, 둘레로 잰 자리와, 가운데 선에서 벗어난 거리.
fn around(p: Vec3) -> Option<(usize, f32, f32)> {
    ARCS.iter().enumerate().find_map(|(n, &([x, z], r, from))| {
        let off = Vec2::new(p.x - x, p.z - z);
        let (s, out) = ((off.x.atan2(off.y) - from.to_radians()) * r, off.length() - r);
        let end = STATIONS[n * 3 + 2].1[1];
        (out.abs() < HALF + 1.0 && (-0.5..end + 0.5).contains(&s)).then_some((n, s, out))
    })
}

/// 자리와 높이만 보고 정하므로 어느 이정표에서 시작해도 된다.
pub(super) fn bot(bot: &Bot, at: f32) -> Input {
    let (p, w) = (bot.p, bot.w);
    let here = Vec3::X * at;
    let (me, y) = (p.pos - here, bot.feet().y);
    if p.stream.is_some() {
        return Input::default();
    }
    // 껍데기 속에 든 적이나 석수에 막혀 서 있으면 넘어간다.
    let shell = w.level.blocks.iter().any(|b| matches!(b.look, Look::Ball(_)) && b.half != Vec3::ZERO && b.center.distance(p.pos) < 1.8) || p.vel.length() < 0.3;
    // 굽은 길을 따라, 갈 자리와 같은 만큼 바깥으로 벗어난 줄로 걷는다. 물길의 입을 비켜 간다.
    let to = |goal: Vec3| {
        let off = goal - me;
        let (mine, theirs) = (around(me), around(goal));
        let next = match (mine, theirs) {
            _ if off.with_y(0.0).length() < 4.0 => goal,
            (Some((arc, s, mine)), Some((same, end, out))) if arc == same => { let ahead = if out - mine > 0.6 { 1.0 } else { 4.0 }; spot(arc, s + (end - s).clamp(-ahead, ahead), out, 0.0) }
            (Some((arc, s, _)), _) => spot(arc, s + 4.0 * off.x.signum(), bot.lane, 0.0),
            _ if me.x > BRIDGE[0].x && me.x < BRIDGE[1].x => { let x = me.x + 4.0 * off.x.signum(); BRIDGE[0].lerp(BRIDGE[1], (x - BRIDGE[0].x) / (BRIDGE[1].x - BRIDGE[0].x)) + Vec3::Z * bot.lane }
            _ => Vec3::new(me.x + off.x.clamp(-5.0, 5.0), 0.0, bot.lane),
        };
        Input { jump: bot.hop(shell && off.with_y(0.0).length() > 1.0), ..bot.walk(next + here) }
    };
    let k = past(me);
    let mate = w.players[1 - bot.i].as_ref();
    let theirs = mate.map(|m| (past(if m.active() { m.pos } else { m.safe } - here), m));
    let first = w.level.floor.as_ref().expect("성벽이다").currents.len() - GAPS.len();
    let stream = |n: usize| &w.level.floor.as_ref().expect("성벽이다").currents[first + n];
    // 틈의 `side`쪽에서 바람을 이어 준다. 1P는 바람개비를, 2P는 회오리를 맡고, 혼자면 틈마다 번갈아 쓴다.
    let work = |n: usize, side: usize| {
        let s = &ends(n)[side];
        let gust = if w.solo() { n.is_multiple_of(2) } else { bot.i == 0 };
        let (stand, goal, spell, done) = if gust { (s.blow, s.vane, Spell::Gust, bot.on(TURN + n + side * 6)) } else { (s.raise, s.hole, Spell::Whirl, stream(n).line == 2) };
        if done || (stand - me).with_y(0.0).length() > 6.0 {
            return Input { attack: sees_enemy(w, bot.i), ..to(stand) };
        }
        if shell && (stand - me).with_y(0.0).length() > 0.7 {
            return Input { jump: bot.hop(true), ..bot.walk(stand + here) };
        }
        bot.stance(stand + here, (goal - stand).with_y(0.0).normalize(), spell)
    };
    let cross = |n: usize| {
        let c = stream(n);
        let (_, [_, e], _) = STATIONS[GAPS[n]];
        let arc = STATIONS[GAPS[n]].0;
        if c.line > 0 && c.swept >= 1.0 && w.carries(c, bot.i) {
            // 석수의 옆을 지나 물길로 들어선다.
            return if around(me).is_some_and(|(_, s, _)| s > e - 8.6) { bot.walk(c.at(0, 4.0)) } else { to(spot(arc, e - 8.0, 3.5, y)) };
        }
        if w.solo() { work(n, 0) } else { Input { attack: sees_enemy(w, bot.i), ..to(spot(arc, e - 8.0, 3.5, y)) } }
    };
    match theirs {
        // 뒤에 남은 짝부터 건네 온다. 실려 오는 동안에는 손을 뗀다.
        Some((n, m)) if n < k && n + 1 == k => if m.stream.is_some_and(|r| r.line > 0) { to(ends(n)[1].blow) } else { work(n, 1) },
        Some((n, _)) if n > k => cross(k),
        _ if k == 2 && (168.0..GATE + 1.0).contains(&me.x) && !(bot.open(VANE)) => gale(bot, at),
        _ if k == 2 && (168.0..GATE + 1.2).contains(&me.x) => {
            let z = DOOR[0].midpoint(DOOR[1]);
            if (me.z - z).abs() > 0.7 && me.x < GATE - 5.0 { bot.go(at + 184.0, 6.0, z) } else if me.x < GATE - 1.0 && (me.z - z).abs() > 1.0 { bot.go(at + me.x.min(185.0), 6.0, z) } else { bot.go(at + GATE + 3.0, 6.0, z) }
        }
        _ if k == 4 && (322.0..342.6).contains(&me.x) && y < 23.9 => cliff(bot, at),
        _ if k == 6 && me.x > 502.0 => {
            // 종 앞에서 동쪽을 보고 친다.
            let to = Vec3::new(at + 514.0, 24.0, bot.lane);
            let east = p.facing.x > 0.9;
            match () {
                _ if bot.on(WALL) => bot.go(at + LEAVE.x, 24.0, 0.0),
                _ if to.distance(p.pos) < 2.0 => Input { attack: east, ..bot.walk(p.pos + Vec3::X * if east { 0.0 } else { 0.5 }) },
                _ => bot.go(to.x, to.y, to.z),
            }
        }
        _ if k == 6 => to(Vec3::new(509.0, 24.0, 0.0)),
        // 둘이면 틈마다 먼저 건널 사람을 바꾼다.
        _ if w.solo() || bot.i != k % 2 => cross(k),
        _ => work(k, 0),
    }
}

/// 원소를 고르고 `to` 쪽으로 돌아선 뒤 스킬을 쓴다. 제 것이 아니면 혼자일 때 쓰는 짝의 버튼을 누른다.
fn cast(bot: &Bot, spell: Spell, to: Vec3) -> Input {
    let p = bot.p;
    let element = spell.element();
    if bot.w.element(bot.i) != Some(element) {
        return Input { pick: Some(element).filter(|_| p.held.pick != Some(element)), ..Input::default() };
    }
    let way = (to - p.pos).with_y(0.0).normalize_or(p.facing);
    let turned = p.facing.dot(way) > 0.98;
    let own = Spell::of(element, bot.i) == spell;
    let press = turned && (spell == Spell::Jet || p.spell_wait == 0 && !if own { p.held.spell } else { p.held.other });
    Input { spell: press && own, other: press && !own, ..bot.walk(p.pos + way * if turned { 0.0 } else { 0.35 }) }
}

/// 2P가 화로를 켜고 세운 회오리에 1P가 떠올라, 한 번 더 뛰어 높은 바람개비를 분다.
fn gale(bot: &Bot, at: f32) -> Input {
    let p = bot.p;
    let solo = bot.w.solo();
    let vane = Vec3::X * at + HIGH;
    let whirl = bot.w.level.floor.as_ref().and_then(|f| f.spells.whirl.as_ref()).filter(|w| w.until > bot.w.tick + 60);
    let stand = Vec3::new(at + 183.8, 6.0, bot.lane * -0.8);
    let lit = bot.w.level.switches.iter().any(|s| s.group == VANE && s.kind == SwitchKind::Brazier && s.on_until > bot.w.tick);
    let light = !lit && (solo || bot.i == 1);
    let Some(whirl) = whirl.filter(|_| !light).filter(|_| solo || bot.i == 0) else {
        return if (p.pos - stand).with_y(0.0).length() > 0.7 {
            bot.go(stand.x, stand.y, stand.z)
        } else if light {
            cast(bot, Spell::Ember, Vec3::X * at + FLAME)
        } else if whirl.is_none() && (solo || bot.i == 1) {
            cast(bot, Spell::Whirl, p.pos + Vec3::X)
        } else {
            Input::default()
        };
    };
    if p.pos.y > 13.9 {
        return Input { jump: p.vel.y > 0.0, ..cast(bot, Spell::Gust, vane) };
    }
    if p.ground.is_none() && !p.air_jump && p.vel.y < 0.0 {
        // 놓쳤으면 땅에 내려서야 다시 두 번 뛴다.
        return bot.walk(stand);
    }
    let jump = p.pos.y > 10.5 && p.vel.y < 1.0 && !p.held.jump || p.pos.y > 10.5 && p.held.jump && p.vel.y > 0.0;
    let to = (whirl.wind.pos - p.pos).with_y(0.0);
    Input { jump, ..if to.length() > 0.6 { bot.walk(whirl.wind.pos) } else if p.facing.x < 0.95 { bot.walk(p.pos + Vec3::X * 0.35) } else { Input::default() } }
}

/// 돌기둥에 올라 말뚝까지 덩굴을 놓고 오른다. 짝이 먼저 올랐으면 솟은 계단으로 간다.
fn cliff(bot: &Bot, at: f32) -> Input {
    let p = bot.p;
    let solo = bot.w.solo();
    let v = |x: f32, y: f32| Vec3::new(at + x, y, 0.0);
    let (pad, stake) = (Vec3::X * at + FOOT, Vec3::X * at + STAKE);
    let y = bot.feet().y;
    let spells = &bot.w.level.floor.as_ref().expect("성벽이다").spells;
    let vine = spells.vine.as_ref().is_some_and(|r| r.tip.distance(stake) < 0.1 && r.until > bot.w.tick + 80);
    let post = spells.pillar.as_ref().is_some_and(|r| r.foot.distance(pad) < 0.1 && r.until > bot.w.tick + 80);
    if y > 14.1 && vine {
        return bot.walk(v(346.0, 24.0));
    }
    if bot.on(STAIR) {
        return match y {
            // 디딤판의 밑이나 동쪽에서는 머리를 부딪치므로 서쪽으로 나와서 뛴다.
            ..15.9 if p.ground.is_some() && p.pos.x > at + 332.0 => bot.walk(v(329.0, 11.0)),
            ..15.9 => spring(bot, Vec3::X * at + STEPS[0], Vec2::new(3.6, 8.0)),
            ..19.9 => spring(bot, Vec3::X * at + STEPS[1], Vec2::new(3.6, 8.0)),
            _ => spring(bot, v(344.4, 24.0), Vec2::new(4.6, 12.0)),
        };
    }
    if y > 14.1 {
        return if p.ground.is_some() && (solo || bot.i == 1) { cast(bot, Spell::Vine, stake) } else { bot.walk(pad) };
    }
    if post {
        // 솟는 동안에는 위에 실려 간다.
        let on = (p.pos - pad).with_y(0.0).length() < 1.0;
        return if on { Input::default() } else if solo || bot.i == 1 || vine { spring(bot, pad + Vec3::Y * 3.0, Vec2::splat(2.2)) } else { bot.go(at + 325.4, FOOT.y, 0.0) };
    }
    let near = |p: &crate::Player, to: Vec3| p.ground.is_some() && (p.pos - to).with_y(0.0).length() < 0.6;
    let stand = if solo || bot.i == 0 { v(325.4, FOOT.y) } else { pad };
    match () {
        _ if !near(p, stand) => bot.go(stand.x, stand.y, stand.z),
        _ if solo || bot.i == 0 && bot.w.players[1].as_ref().is_some_and(|m| near(m, pad)) => cast(bot, Spell::Pillar, pad),
        _ => Input::default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::castle::Place;
    use crate::rpg::{Skill, Ware};

    const AT: f32 = super::super::SPANS[5][0];
    const IDLE: [Input; 2] = [Input::IDLE; 2];
    /// 탑의 문과 벼랑: 시작하는 자리와, 풀지 않으면 넘을 수 없는 x.
    const SCENES: [([f32; 2], f32); 2] = [([183.4, 6.0], GATE), ([325.6, FOOT.y], 342.0)];

    /// 원소를 다 배우고 성벽의 `x`, `y`에 선 사람들.
    fn world(who: &[usize], [x, y]: [f32; 2]) -> World {
        let mut l = super::super::level();
        let camps = &mut l.floor_mut().camps;
        // 앞마당에서 옮겨 오면 화면이 한참을 따라온다.
        let first = camps.iter().position(|c| c.x > AT);
        l.floor_mut().camp = first;
        let mut w = World::new(l);
        w.drain = false;
        w.party.clear(Place::Garden);
        w.party.cleared = vec![Place::Rooms];
        who.iter().for_each(|&i| w.join(i));
        for &i in who {
            put(&mut w, i, Vec3::new(x, y, 0.0));
        }
        w.level.floor_mut().visited[5] = true;
        w.step(IDLE);
        w
    }

    fn put(w: &mut World, i: usize, feet: Vec3) {
        let p = w.players[i].as_mut().unwrap();
        p.pos = feet + Vec3::new(AT, RADIUS, 0.0);
        (p.prev_pos, p.safe, p.vel) = (p.pos, p.pos, Vec3::ZERO);
    }

    fn x(w: &World, i: usize) -> f32 {
        w.players[i].as_ref().map_or(0.0, |p| p.pos.x - AT)
    }

    fn spot_of(w: &World, i: usize) -> Vec3 {
        w.players[i].as_ref().unwrap().pos - Vec3::X * AT
    }

    /// 틈 `n`의 떠나는 쪽에 선 사람들. 적은 없다.
    fn before(n: usize, who: &[usize]) -> World {
        let mut w = world(who, [10.0, 0.0]);
        w.level.enemies.clear();
        let (arc, [_, e], _) = STATIONS[GAPS[n]];
        for &i in who {
            put(&mut w, i, spot(arc, e - 13.0, i as f32 * 3.0 - 3.0, top(GAPS[n], e - 13.0) + 0.1));
        }
        (0..80).for_each(|_| w.step(IDLE));
        w
    }

    fn stream(w: &World, n: usize) -> &Current {
        let all = &w.level.floor.as_ref().unwrap().currents;
        &all[all.len() - GAPS.len() + n]
    }

    fn turn(w: &mut World, n: usize) {
        let vane = w.level.switches.iter().position(|s| s.group == TURN + n).unwrap();
        w.hit_target(vane);
    }

    /// 바람구멍에 세운 회오리. `side`가 1이면 건너편의 것이다.
    fn whirl(w: &mut World, n: usize, side: usize) {
        let wind = crate::castle::Wind { pos: ends(n)[side].hole + Vec3::X * AT, radius: 1.6, height: 4.5, group: None, on: true, anyone: true };
        let (born, until) = (w.tick, w.tick + 300);
        w.level.floor_mut().spells.whirl = Some(crate::spell::Whirl { wind, born, until });
    }

    /// 길마다 벽과 심에서 떨어져 부드럽게 굽고, 디딜 바닥에서 끝난다. 뒤의 두 길은 건너편에, 첫 길은 떠난 토막에 내린다.
    #[test]
    fn every_stream_is_clear_and_ends_on_firm_ground() {
        let w = world(&[0], [10.0, 0.0]);
        let mut bad = vec![];
        for n in 0..GAPS.len() {
            let c = stream(&w, n);
            for (m, line) in c.lines.iter().enumerate() {
                let end = *line.last().unwrap();
                let floor = w.level.ground_below(end).map_or(9.0, |g| g.dist);
                if !(0.4..0.95).contains(&floor) || past(end - Vec3::X * AT) != n + usize::from(m > 0) {
                    bad.push(format!("{n}-{m} 끝 {end} {floor}"));
                }
                let bend = |k: usize| (line[k + 8] - line[k + 4]).angle_between(line[k + 4] - line[k]);
                let sharp = (0..line.len() - 8).max_by(|&a, &b| bend(a).total_cmp(&bend(b))).unwrap();
                println!("{n}-{m}: {:.0}m {:.1}초, 갈림 {:.1}, 반지름 {:.1}", c.length(m), c.length(m) / c.speed, c.fork, 1.0 / bend(sharp));
                bad.extend((bend(sharp) > 1.0 / 3.4).then(|| format!("{n}-{m} 반지름 {:.1} {:.1}", 1.0 / bend(sharp), line[sharp + 4] - Vec3::X * AT)));
                let mut worst: Option<(f32, String)> = None;
                for (k, at) in line.iter().enumerate() {
                    let room = if k < 48 || line.len() - k < 48 { 0.5 } else { 1.7 };
                    for b in w.level.blocks.iter().filter(|b| b.look != Look::Unseen) {
                        if let Some((_, depth)) = b.push_out(*at, room).filter(|h| worst.as_ref().is_none_or(|w| w.0 < h.1)) {
                            worst = Some((depth, format!("{n}-{m} {:.1}m/{:.1} {:.1} 깊이 {depth:.2} {:?} {:.1} {:.1}", k as f32 * 0.25, c.length(m), *at - Vec3::X * AT, b.look, b.center - Vec3::X * AT, b.half)));
                        }
                    }
                }
                bad.extend(worst.map(|w| w.1));
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// 틈마다, 짝이 이어 준 바람만 사람을 싣는다. 혼자면 어느 것이든 싣고, 그대로 둔 바람은 떠난 토막으로 되돌린다.
    #[test]
    fn only_the_partners_wind_carries() {
        for n in 0..GAPS.len() {
            for (who, i, line, side) in [(&[0, 1][..], 0, 1, 0), (&[0, 1], 1, 1, 0), (&[0, 1], 0, 2, 0), (&[0, 1], 1, 2, 1), (&[0, 1], 0, 2, 1), (&[0], 0, 1, 0), (&[1], 1, 2, 0), (&[0], 0, 0, 0), (&[0, 1], 1, 0, 0)] {
                let mut w = before(n, who);
                match line {
                    1 => turn(&mut w, n),
                    2 => whirl(&mut w, n, side),
                    _ => {}
                }
                (0..45).for_each(|_| w.step(IDLE));
                assert_eq!(stream(&w, n).line, line);
                let from = stream(&w, n).at(line, 0.5) - Vec3::new(AT, RADIUS, 0.0);
                put(&mut w, i, from);
                w.step(IDLE);
                let rides = line == 0 || who.len() == 1 || (line == 1) == (i == 1);
                assert_eq!(w.players[i].as_ref().unwrap().stream.is_some(), rides, "{n} {who:?} {i} {line}");
                // 옆으로 비키지 않고 바람에 기대어도 끝까지 실려 가지 못한다.
                for _ in 0..500 {
                    let p = w.players[i].as_ref().unwrap();
                    let bot = Bot::new(&w, i, p);
                    let input = if rides { Input::IDLE } else { bot.walk(p.pos + stream(&w, n).way(line, 4.0) * 4.0) };
                    let mut inputs = IDLE;
                    inputs[i] = input;
                    w.step(inputs);
                    if !rides && w.level.floor.as_ref().unwrap().spells.whirl.is_none() && line == 2 {
                        break;
                    }
                }
                println!("{n} {who:?} {i} {line} {}", spot_of(&w, i));
                assert_eq!(past(spot_of(&w, i)), n + usize::from(rides && line > 0), "{n} {who:?} {i} {line} {}", x(&w, i));
                assert!(!rides || w.falls == 0 && w.players[i].as_ref().unwrap().ground.is_some(), "{n} {who:?} {i} {line}");
            }
        }
    }

    /// 모든 능력과 장화가 있어도 돌풍과 회오리 없이는, 또 둘이면 짝이 돕지 않고는 어느 틈도 넘지 못한다.
    #[test]
    fn nobody_crosses_a_gap_unhelped() {
        for (n, alone) in (0..GAPS.len()).flat_map(|n| [(n, true), (n, false)]) {
            for (i, seed) in (0..2).flat_map(|i| (0..10u32).map(move |s| (i, s))) {
                let mut w = before(n, if alone { if i == 0 { &[0] } else { &[1] } } else { &[0, 1] });
                w.party.skills = vec![Skill::Wind, Skill::Water, Skill::Earth, Skill::Fire, Skill::WallKick, Skill::DoubleJump, Skill::Beast, Skill::Hook, Skill::Dash, Skill::Pound];
                w.party.wares.push(Ware::Boots);
                let ahead = stream(&w, n).way(0, 0.0);
                let mut dice = seed * 7919 + i as u32 * 31 + n as u32 * 977 + 1;
                let mut roll = |n: u32| { dice ^= dice << 13; dice ^= dice >> 17; dice ^= dice << 5; dice % n };
                let mut input = Input::IDLE;
                for t in 0..60 * 40 {
                    if t % 12 == 0 {
                        let way = Quat::from_rotation_y(roll(9) as f32 * 0.35 - 1.4) * ahead * if roll(6) == 0 { -1.0 } else { 1.0 };
                        let camera = w.cameras[i];
                        let pick = [Element::Wind, Element::Water, Element::Earth, Element::Fire][roll(4) as usize];
                        input = Input { stick: Vec2::new(way.dot(camera.right()), way.dot(camera.heading)), jump: roll(3) > 0, dash: roll(4) == 0, special: roll(4) == 0, roll: roll(9) == 0, spell: roll(4) == 0, other: roll(4) == 0, attack: roll(5) == 0, pick: Some(pick), ..Input::IDLE };
                    }
                    let wind = alone && (input.pick == Some(Element::Wind) || w.element(i) == Some(Element::Wind));
                    let mut inputs = IDLE;
                    inputs[i] = Input { spell: input.spell && !wind, other: input.other && !wind, ..input };
                    w.step(inputs);
                    let p = w.players[i].as_ref().unwrap();
                    assert!(past(spot_of(&w, i)) == n || !p.active() || p.ground.is_none() && p.pos.y < top(GAPS[n], 0.0) - 5.0, "{n} 혼자 {alone} {i} {seed} {t} {}", p.pos - Vec3::X * AT);
                    if n > 0 && past(spot_of(&w, i)) < n {
                        break;
                    }
                }
            }
        }
    }

    /// 어디에서 허공으로 뛰어내려도 3초 안에 떠난 토막으로 돌아온다.
    #[test]
    fn a_fall_returns_nearby() {
        for (n, (arc, [from, to], _)) in STATIONS.into_iter().enumerate() {
            for (s, out) in (if n == 0 { [5.0, 7.0] } else { [0.0, 3.0] }).into_iter().flat_map(|s| [9.0f32, -9.0].map(|out| (from.midpoint(to) + s, out))) {
                let mut w = world(&[0], [10.0, 0.0]);
                w.level.enemies.clear();
                let start = spot(arc, s, out.signum() * 3.5, top(n, s) + 0.1);
                put(&mut w, 0, start);
                (0..200).for_each(|_| w.step(IDLE));
                let home = w.players[0].as_ref().unwrap().safe;
                let mut low = f32::MAX;
                for t in 0..320 {
                    let p = w.players[0].as_ref().unwrap();
                    low = low.min(p.pos.y);
                    let out = Bot::new(&w, 0, p).walk(spot(arc, s, out * 4.0, 0.0) + Vec3::X * AT);
                    // 그물에 닿으면 손을 놓는다.
                    let input = if low < start.y - 4.0 { Input::IDLE } else { Input { jump: t % 30 < 20, ..out } };
                    w.step([input, Input::IDLE]);
                }
                assert!(low < start.y - 4.0, "{n} {s} {out} 뛰어내리지 못했다");
                let p = w.players[0].as_ref().unwrap();
                assert!(p.ground.is_some() && p.pos.distance(home) < 12.0, "{n} {s} {out}: {} {home}", p.pos);
            }
        }
    }

    /// 사람이 성벽의 화면에서 가려지거나 벗어나지 않고, 혼자서는 5초 넘게 서서 기다리지 않는다.
    #[test]
    fn the_run_is_seen_and_never_stalls() {
        for who in [&[0][..], &[1], &[0, 1]] {
            let mut w = world(who, [12.0, 0.0]);
            // 화면을 벗어난 틱의 수와 가장 긴 것, 가만히 선 가장 긴 것
            let (mut out, mut still, mut worst) = ([[0u32; 3]; 2], [[0u32; 2]; 2], [Vec3::ZERO; 2]);
            let mut risen = false;
            while w.room() == Some(5) {
                assert!(w.tick < 60 * 200, "{who:?} {:?} {}", w.players.iter().flatten().map(|p| (p.pos - Vec3::X * AT, p.facing, p.vel, p.held.stick, p.stream)).collect::<Vec<_>>(), goal(&w));
                w.step([w.bot(0), w.bot(1)]);
                risen |= w.level.floor_mut().garden.risen;
                if w.paused() {
                    continue;
                }
                for &i in who {
                    let p = w.players[i].as_ref().unwrap();
                    let c = &w.cameras[i];
                    let wide = if w.solo() || w.one_screen { 16.0 / 9.0 } else { 637.0 / 720.0 };
                    let lost = !crate::camera::report::sees([c.eye(), c.target()], c.pose().lens, wide, p.pos);
                    let [all, run, most] = &mut out[i];
                    (*all, *run) = (*all + u32::from(lost), if lost { *run + 1 } else { 0 });
                    if run > most {
                        (*most, worst[i]) = (*run, p.pos - Vec3::X * AT);
                    }
                    let [run, most] = &mut still[i];
                    *run = if p.stream.is_none() && p.pos.distance(p.prev_pos) < 0.02 { *run + 1 } else { 0 };
                    *most = (*run).max(*most);
                }
            }
            println!("{who:?}: {:.0}초, 화면 밖 {out:?} {worst:.0?}, 멈춤 {still:?}, 떨어짐 {}, 언덕 {risen}", w.tick as f32 / 60.0, w.falls);
            assert!(w.falls == 0 && out.iter().all(|o| o[2] <= 30), "{who:?}");
            assert!(who.len() == 2 || risen && still.iter().all(|s| s[1] < 300), "{who:?}");
        }
    }

    /// `casts`가 아닌 사람은 스킬을 쓰지 않는다.
    fn steps(w: &mut World, ticks: u32, casts: [bool; 2], done: impl Fn(&World) -> bool) -> bool {
        (0..ticks).any(|_| {
            let input = |i: usize| if casts[i] { w.bot(i) } else { Input { spell: false, other: false, ..w.bot(i) } };
            let inputs = [input(0), input(1)];
            w.step(inputs);
            done(w)
        })
    }

    #[test]
    fn nobody_passes_a_scene_without_spells() {
        for (from, end) in SCENES {
            for i in 0..2 {
                assert!(!steps(&mut world(&[i], from), 900, [false; 2], |w| x(w, i) > end + 1.2), "{end} {i}P가 스킬 없이 지났다");
                // 장화를 신고 동쪽으로 밀며 자꾸 두 번 뛰고, 2P는 날개도 편다.
                for z in [-9.0, -5.0, -3.0, 0.0, 3.0, 5.0, 9.0] {
                    let mut w = world(&[i], from);
                    w.party.wares.push(Ware::Boots);
                    for t in 0..900 {
                        let p = w.players[i].as_ref().unwrap();
                        let bot = Bot::new(&w, i, p);
                        let to = p.pos + Vec3::new(8.0, 0.0, (z - p.pos.z).clamp(-6.0, 6.0));
                        let input = Input { jump: t % 50 < 24 || (25..49).contains(&(t % 50)), special: i == 1 && t % 50 == 49, attack: true, ..bot.walk(to) };
                        let mut inputs = IDLE;
                        inputs[i] = input;
                        w.step(inputs);
                        assert!(x(&w, i) < end + 1.2, "{end} {i}P가 z {z}에서 뛰어넘었다");
                    }
                }
            }
        }
    }

    /// 둘이면 한 사람의 스킬만으로는 풀리지 않는다.
    #[test]
    fn each_scene_needs_both_partners() {
        for (from, end) in SCENES {
            let past = |w: &World| (0..2).any(|i| x(w, i) > end + 1.2);
            for casts in [[true, false], [false, true]] {
                assert!(!steps(&mut world(&[0, 1], from), 1500, casts, past), "{end} {casts:?}");
            }
            let mut w = world(&[0, 1], from);
            assert!(steps(&mut w, 1500, [true; 2], |w| (0..2).all(|i| x(w, i) > end + 1.2)), "{end} {} {}", x(&w, 0), x(&w, 1));
            println!("{end}: 둘이서 {:.1}초", w.tick as f32 / 60.0);
        }
    }

    fn spun(w: &World) -> bool {
        w.level.switches.iter().any(|s| s.kind == SwitchKind::Vane && s.group == VANE && s.on_until > 0)
    }

    /// 높은 바람개비는 회오리 없이는 어디에서 두 번 뛰며 불어도 돌지 않는다.
    #[test]
    fn the_high_vane_needs_the_whirl() {
        for (x, z) in [181.5, 183.5, 185.5, 187.5, 189.0, 190.5].into_iter().flat_map(|x| [-4.0, -3.0, 0.0, 3.0, 4.0].map(|z| (x, z))) {
            for wait in [20, 28, 36, 44] {
                let mut w = world(&[0], [x, 6.0]);
                put(&mut w, 0, Vec3::new(x, 6.0, z));
                w.heroes[0].element = Element::Wind;
                for t in 0..90 {
                    // 누르고, 놓았다 다시 뛰고, 그 뒤의 어느 때에 분다.
                    w.step([Input { jump: t < 20 || t > 21, ..Input::default() }, Input::default()]);
                    if t == wait {
                        let input = cast(&Bot::new(&w, 0, w.players[0].as_ref().unwrap()), Spell::Gust, Vec3::X * AT + HIGH);
                        w.step([Input { jump: true, spell: true, ..input }, Input::default()]);
                    }
                }
                assert!(!spun(&w), "{x} {z} {wait}");
            }
        }
    }

    /// 가만히 있는 짝과 함께 `x`, `y`에 선 1P. 장화를 신을 수 있다.
    fn alone(at: [f32; 2], boots: bool) -> World {
        let mut w = world(&[0, 1], at);
        if boots {
            w.party.wares.push(Ware::Boots);
        }
        w
    }

    fn ledge(w: &World, x: f32, z: f32) -> Vec3 {
        let from = Vec3::new(x, 14.0, z);
        from - Vec3::Y * w.level.ground_below(Vec3::X * AT + from).expect("바닥이 있다").dist
    }

    /// 1P가 `foot`을 보고 돌기둥을 세우고 그 위에 선다. `ticks`가 짧으면 아직 솟는 중이다.
    fn mount(w: &mut World, foot: Vec3, ticks: u32) {
        w.heroes[0].element = Element::Earth;
        let stand = ledge(w, foot.x - 2.6, foot.z);
        put(w, 0, stand);
        w.players[0].as_mut().unwrap().facing = Vec3::X;
        for t in 0..ticks {
            let input = cast(&Bot::new(w, 0, w.players[0].as_ref().unwrap()), Spell::Pillar, Vec3::X * AT + foot);
            w.step([Input { spell: input.spell && t < 20, ..input }, Input::default()]);
        }
        let post = w.level.floor.as_ref().unwrap().spells.pillar.as_ref().unwrap_or_else(|| panic!("돌기둥이 솟는다 {foot} {ticks}"));
        let block = w.level.blocks.iter().find(|b| matches!(b.look, Look::Pillar(_)) && b.center.distance(post.foot) < 4.0).unwrap();
        let tip = post.foot.with_y(block.center.y + block.half.y);
        put(w, 0, tip - Vec3::X * AT);
    }

    /// 돌기둥이나 장화로 높은 바람개비까지 혼자 떠올라도, 2P의 화로가 꺼져 있으면 문은 닫힌 채다.
    #[test]
    fn the_high_vane_alone_does_not_open_the_gate() {
        let mut reached = 0;
        for (boots, post) in [(true, false), (false, true), (true, true)] {
            for wait in (16..60).step_by(4) {
                let mut w = alone([183.4, 6.0], boots);
                put(&mut w, 1, Vec3::new(182.0, 6.0, -4.0));
                if post {
                    mount(&mut w, Vec3::new(186.0, 6.0, 0.0), 40);
                }
                w.heroes[0].element = Element::Wind;
                for t in 0..100 {
                    let input = cast(&Bot::new(&w, 0, w.players[0].as_ref().unwrap()), Spell::Gust, Vec3::X * AT + HIGH);
                    w.step([Input { jump: t < 24 || t > 25, spell: t == wait, ..input }, Input::default()]);
                }
                reached += u32::from(spun(&w));
                assert!(!w.level.group_on(VANE, w.tick), "장화 {boots} 돌기둥 {post} {wait}");
            }
        }
        assert!(reached > 0, "바람개비에 닿는 길을 재지 못했다");
    }

    /// 장화를 신고 돌기둥에서 두 번 뛰어도 덩굴 없이는 벼랑에 오르지 못한다.
    #[test]
    fn the_cliff_needs_the_vine() {
        let mut best = 0.0f32;
        for (x0, z) in [(327.6, 0.0), (328.9, 0.0), (330.2, 0.0), (336.4, 4.6), (339.6, 0.0), (340.6, 0.0)] {
            for (again, wait) in (18..38).step_by(4).flat_map(|a| [8, 40].map(|w| (a, w))) {
                for (far, pounce) in [(1.5, 99), (1.5, 6)] {
                    let mut w = alone([326.0, 12.0], true);
                    put(&mut w, 1, Vec3::new(325.6, FOOT.y, -4.0));
                    let foot = ledge(&w, x0, z);
                    mount(&mut w, foot, wait);
                    let edge = x(&w, 0) + far - 0.8;
                    let mut start = None;
                    for t in 0..120 {
                        let p = w.players[0].as_ref().unwrap();
                        if x(&w, 0) >= edge && start.is_none() {
                            start = Some(t);
                        }
                        let since = start.map_or(0, |s| t - s + 1);
                        let input = Input { jump: since > 0 && since != again, special: since == again + pounce, ..Bot::new(&w, 0, p).walk(p.pos + Vec3::X * 8.0) };
                        w.step([input, Input::default()]);
                        best = best.max(w.players[0].as_ref().unwrap().pos.y - RADIUS);
                        assert!(x(&w, 0) < 342.0 && !w.level.group_on(STAIR, w.tick), "{x0} {z} {again} {wait} {far} {pounce}");
                    }
                }
            }
        }
        println!("가장 높이 {best:.2}");
        assert!(best < STAKE.y - 0.5, "{best}");
    }

    /// 짝이 먼저 올라가 버려도 나타난 발판으로 따라간다.
    #[test]
    fn whoever_is_left_below_the_cliff_can_follow() {
        for (first, last) in [(0, 1), (1, 0)] {
            let mut w = world(&[0, 1], [326.0, 12.0]);
            put(&mut w, first, Vec3::new(345.0, 24.0, 0.0));
            assert!(steps(&mut w, 600, [false; 2], |w| x(w, last) > 343.0), "{} {}", x(&w, 0), x(&w, 1));
        }
        // 올랐다가 혼자 떨어진 사람도 밑의 어디에서든 솟은 계단으로 다시 오른다.
        for i in 0..2 {
            for from in [322.0, 326.0, 330.0, 333.0, 335.0, 337.3, 338.5, 341.0] {
                let mut w = world(&[i], [from, 14.0]);
                w.level.switches.iter_mut().filter(|s| s.group == STAIR).for_each(|s| s.on_until = u32::MAX);
                assert!(steps(&mut w, 900, [false; 2], |w| x(w, i) > 343.0), "{i} {from} {}", spot_of(&w, i));
            }
        }
    }
}
