//! 방 0의 위쪽: 벽 위 받침목에 깐 마루, 마감돌이 들어갈 테, 거중기의 기둥, 안의 계단으로 드는 돌집.

use std::f32::consts::PI;
use std::sync::LazyLock;

use glam::{Quat, Vec3};

use super::{AXIS, CRANE, DECK, SPANS, WALL, beside, curve, lane, line, polar, rail, ramp, spot};
use crate::camera::View;
use crate::glass::turn;
use crate::keep::deck;
use crate::level::{Block, Level, Look};

/// 마루의 부채의 두 끝(도)과 바깥 끝, 테 둘레의 끝.
pub const FAN: [f32; 3] = [180.0, 310.0, 10.6];
pub const INNER: f32 = 5.0;
/// 테 둘레의 받침틀.
pub const COLLAR: f32 = 1.35;
/// 돌집의 문이 선 각과 반지름, 그 문의 반폭과 높이, 집의 깊이.
pub const HEAD: [f32; 2] = [186.0, 9.0];
pub const DOOR: [f32; 2] = [1.3, 2.9];
pub const DEEP: f32 = 2.6;
/// 깨어나는 자리.
pub(super) const CAMP: Vec3 = Vec3::new(AXIS[CRANE].x - 4.267, DECK, 8.376);

/// 들머리에서 저마다의 물레까지.
pub static LINES: LazyLock<[[Vec<Vec3>; 2]; 2]> = LazyLock::new(|| {
    let up: Vec<Vec3> = ramp::arrive().into_iter().chain(ramp::helix().into_iter().skip(1)).collect();
    paths().map(|on| line(up.iter().copied().chain(on).collect()))
});

/// 물레에서 저마다의 줄까지. 돌을 세워 두고 비계로 내려간 사람도 돌아오게, 온 길부터 잇는다.
pub static CLOSE: LazyLock<[[Vec<Vec3>; 2]; 2]> = LazyLock::new(|| {
    onto(&LINES, [&[(8.5, 290.0), (5.5, 285.0), (2.6, 274.0)], &[(8.8, 213.0), (5.5, 220.0), (2.6, 230.0)]])
});

/// 줄에서 돌집의 문까지. 역시 온 길부터다.
pub static HOME: LazyLock<[[Vec<Vec3>; 2]; 2]> = LazyLock::new(|| {
    onto(&CLOSE, [&[(2.6, 274.0), (3.0, 245.0), (4.6, 214.0), (6.8, 198.0), (9.0, 190.0)], &[(2.6, 230.0), (4.6, 204.0), (6.8, 188.0), (9.0, 182.0)]])
});

/// 두 길의 끝에 마루의 자리(반지름과 각)들을 둥글게 잇는다.
fn onto(roads: &[[Vec<Vec3>; 2]; 2], more: [&[(f32, f32)]; 2]) -> [[Vec<Vec3>; 2]; 2] {
    [0, 1].map(|i| {
        let way = curve(&more[i].iter().map(|&(r, a)| spot(CRANE, r, a, DECK)).collect::<Vec<_>>(), 6);
        line(roads[i][0].iter().copied().chain(way.into_iter().skip(1)).collect())
    })
}

/// 비계의 끝에서 안으로 굽어 저마다의 물레에 닿는 길. 셈은 `layout.py`의 `one`과 `two`이다.
fn paths() -> [Vec<Vec3>; 2] {
    let end = ramp::ENDS[1];
    let arc = |r: f32, by: f32, count: usize| (1..=count).map(move |k| spot(CRANE, ramp::ROUND - r, end, DECK) + crate::keep::around(r, end + by * k as f32 / count as f32, 0.0));
    let mut one: Vec<Vec3> = arc(5.2, 80.0, 14).collect();
    let (from, to) = (one[13], spot(CRANE, 8.5, 290.0, DECK));
    let way = (from - one[12]).normalize() * from.distance(to) / 3.0;
    let [r, a] = polar(CRANE, from.lerp(to, 2.0 / 3.0));
    let (b, c) = (from + way, spot(CRANE, r - 0.4, a, DECK));
    one.extend((1..=10).map(|k| { let t = k as f32 / 10.0; let u = 1.0 - t; from * u * u * u + b * 3.0 * t * u * u + c * 3.0 * t * t * u + to * t * t * t }));
    let two = arc(3.3, 178.0, 20).chain([1, 2].map(|k| spot(CRANE, 8.6 + 0.1 * k as f32, 227.8 - 7.4 * k as f32, DECK))).collect();
    [one, two]
}

/// 돌집의 문. 사람은 가운데 쪽에서 다가온다.
pub fn out() -> (Vec3, Vec3) {
    (spot(CRANE, HEAD[1], HEAD[0], DECK), -crate::keep::around(1.0, HEAD[0], 0.0))
}

/// 마루에 두른 난간들. 들어서는 길의 바깥쪽과 안쪽, 마루의 둘레다.
pub fn edges() -> Vec<Vec<Vec3>> {
    let arc = |r: f32, from: f32, to: f32| { let n = ((to - from).abs() / 8.0).ceil() as usize; (0..=n).map(move |k| spot(CRANE, r, from + (to - from) * k as f32 / n as f32, DECK)).collect::<Vec<_>>() };
    let outer: Vec<Vec3> = [ramp::at(ramp::ENDS[1] - 0.5)].into_iter().chain(paths()[0].iter().copied()).collect();
    let outer: Vec<Vec3> = beside(&outer, -1.6).into_iter().take_while(|p| polar(CRANE, *p)[0] > FAN[2] - 0.1).collect();
    let joins = polar(CRANE, outer[outer.len() - 1])[1];
    vec![
        outer,
        arc(WALL[1] + 0.2, 208.0, 222.0),
        vec![spot(CRANE, WALL[1] + 0.2, 208.0, DECK), spot(CRANE, FAN[2] - 0.1, 208.0, DECK)],
        arc(FAN[2] - 0.1, 195.0, 208.0),
        arc(FAN[2] - 0.1, joins, FAN[1]),
        vec![spot(CRANE, FAN[2] - 0.1, FAN[1], DECK), spot(CRANE, INNER, FAN[1], DECK)],
        arc(INNER - 0.1, FAN[1], FAN[0] + 360.0),
        vec![spot(CRANE, INNER, FAN[0], DECK), spot(CRANE, HEAD[1], FAN[0], DECK)],
    ]
}

pub(crate) fn level(l: &mut Level) {
    let c = AXIS[CRANE];
    deck(l, c, [COLLAR, FAN[2]], [FAN[0], FAN[1]], DECK);
    deck(l, c, [COLLAR, INNER], [FAN[1], FAN[0] + 360.0], DECK);
    // 비계가 벽을 넘어 드는 데.
    deck(l, c, [FAN[2] - 0.2, WALL[1] + 0.3], [208.0, 246.0], DECK);
    let ways = paths();
    for way in &ways {
        lane(l, &[ramp::at(ramp::ENDS[1] - 1.0)].into_iter().chain(way.iter().copied().filter(|p| polar(CRANE, *p)[0] > FAN[2] - 1.0)).collect::<Vec<_>>(), 1.5);
    }
    edges().iter().for_each(|edge| rail(l, edge, ramp::RAIL));
    rail(l, &(0..=12).map(|k| spot(CRANE, COLLAR, k as f32 * 30.0, DECK)).collect::<Vec<_>>(), 0.8);
    // 돌집: 문을 가운데로 낸 세 벽과 지붕.
    let (at, rot) = (out().0, turn(HEAD[0]));
    let mut part = |x: [f32; 2], y: [f32; 2], z: [f32; 2], look: Look| {
        let mid = |v: [f32; 2]| (v[0] + v[1]) / 2.0;
        let half = |v: [f32; 2]| (v[1] - v[0]) / 2.0;
        l.blocks.push(Block { center: at + rot * Vec3::new(mid(x), mid(y), mid(z)), half: Vec3::new(half(x), half(y), half(z)), rot, look });
        l.blocks.len() - 1
    };
    let [wide, tall] = DOOR;
    for z in [[-wide - 0.6, -wide], [wide, wide + 0.6]] {
        part([0.0, DEEP], [-0.4, tall + 0.9], z, Look::Stage);
    }
    part([0.0, DEEP], [tall, tall + 0.9], [-wide, wide], Look::Stage);
    part([DEEP - 0.3, DEEP], [-0.4, tall], [-wide, wide], Look::Stage);
    part([0.0, DEEP], [-0.5, 0.0], [-wide - 0.6, wide + 0.6], Look::Stage);
    let door = part([0.05, 0.35], [0.0, tall], [-wide, wide], Look::Stage);
    // 문을 막은 버팀목. 돌이 놓이면 빠진다. 타고 넘지 못하게 지붕까지 막는다.
    let strut = part([-2.45, 0.05], [0.0, tall + 2.0], [-0.95, 0.95], Look::Unseen);
    // 지붕으로 뛰어 올라가 넘어가지 못한다.
    part([0.0, DEEP], [tall + 0.9, tall + 9.0], [-wide - 0.6, wide + 0.6], Look::Unseen);
    // 테에 놓인 돌. 그전에는 빈 구멍이라, 받침틀을 뛰어넘은 사람은 빠지고 그물이 받는다.
    l.blocks.push(Block { center: c - Vec3::Y * 200.0, half: Vec3::new(0.95, 0.5, 0.95), rot: Quat::IDENTITY, look: Look::Unseen });
    let plug = l.blocks.len() - 1;
    let hoist = &mut l.floor_mut().summit.hoist;
    (hoist.door, hoist.strut, hoist.plug) = (door, strut, plug);
    // 거중기의 기둥과 두 물레. 물레의 틀은 사람보다 높아 화면도 비켜 간다.
    l.blocks.push(Block { center: super::hoist::mast().with_y(DECK + 2.0), half: Vec3::new(0.35, 6.0, 0.35), rot: Quat::IDENTITY, look: Look::Unseen });
    for (at, out_) in super::hoist::winches() {
        l.blocks.push(Block { center: at + out_ * 1.05 + Vec3::Y, half: Vec3::new(0.4, 1.0, 0.7), rot: Quat::from_rotation_y((-out_.z).atan2(out_.x) + if out_.length() > 0.0 { 0.0 } else { PI }), look: Look::Unseen });
    }
    let [west, east] = SPANS[CRANE];
    // 빈 테와 거중기의 팔에서 부러진 단 셋을 훑고 내려와 두 사람에게 온다.
    let eye = [spot(CRANE, 34.0, 236.0, 29.0), spot(CRANE, 23.0, 203.0, 6.5)];
    l.floor_mut().reveals.push((CRANE, View::Rail { run: [Vec3::ZERO; 2], eye, look: [spot(CRANE, 2.0, 250.0, 19.0), spot(CRANE, 14.6, 226.0, 1.5)], lens: 56.0 }));
    l.shot(Vec3::new(west - 20.0, -12.0, -40.0), Vec3::new(east + 20.0, 60.0, 40.0), View::Chase { way: crate::camera::Way::Road(&LINES[0][0]), shot: super::CHASE });
}
