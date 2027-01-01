//! 방 0의 앞쪽: 짐칸이 서는 턱과, 여덟모의 바깥을 감아 오르는 비계(y 0 → 20).
//! 부러졌던 단 셋은 볕뉘가 한 번씩 받아 준 자리다. 새 널로 평평하게 이었고, 빈틈 쪽으로 부러진 들보가 그대로 나와 있어 돌이 지나는 문 셋이 된다.

use glam::Vec3;

use super::{AXIS, CRANE, DECK, TOP, WALL, beside, curve, feet, lane, polar, rail, spot};
use crate::keep::{along, deck, shell};
use crate::level::Level;
use crate::{DT, Event, World};

/// 비계의 반지름과 반폭, 처음과 끝의 각(도), 난간의 높이.
pub const ROUND: f32 = 15.2;
pub const HALF: f32 = 1.8;
pub const ENDS: [f32; 2] = [277.0, 587.0];
pub const RAIL: f32 = 0.9;
/// 부러졌던 단의 높이와 그 평평한 길이(m).
pub const TIERS: [f32; 3] = [4.5, 9.0, 14.4];
pub const REST: f32 = 3.0;
/// 턱의 두 끝(도)과 바깥 끝, 하역 널의 두 끝과 바깥 끝. 나머지 둘레에는 턱이 없어 비계가 벽에만 매달렸다.
pub const LEDGE: [f32; 3] = [196.0, 279.0, 17.0];
pub const BAY: [f32; 3] = [240.0, 264.0, 17.8];

/// 둘째 부러진 단의 이정표 등이 선 반지름과 각(도). 난간 밖에 내민 까치발이라, 따라오는 눈이 지나도 길을 덮지 않는다.
pub const SHRINE: [f32; 2] = [18.0, 53.0];

/// `Event::Cue`의 번호. 비계의 것은 12부터다: 새로 이은 널이 휜다, 그 널을 동인 줄이 조인다, 모서리를 도는 바람.
pub const BOARD: u8 = 12;
pub const LASH: u8 = 13;
pub const GUST: u8 = 14;
/// 바람이 벽 모서리를 돌아 나오는 데(도). 부러졌던 단과 겹치지 않는 북쪽과 서쪽의 모서리다.
const CORNERS: [f32; 3] = [364.5, 454.5, 544.5];

/// 길을 걷다 소리가 나는 각과 그 알림.
fn marks() -> impl Iterator<Item = (f32, u8)> {
    let angle = |far: f32| ENDS[0] + (far / ROUND).to_degrees();
    let steep = DECK / ((ENDS[1] - ENDS[0]).to_radians() * ROUND - REST * 3.0);
    let tiers = TIERS.into_iter().enumerate().flat_map(move |(n, tier)| {
        let from = tier / steep + REST * n as f32;
        [(angle(from + 0.3), BOARD), (angle(from + REST), LASH)]
    });
    tiers.chain(CORNERS.map(|a| (a, GUST)))
}

/// 비계를 오르는 사람이 지나는 데마다 널과 줄과 바람이 운다. 한 자리의 것이 아직 울고 있으면 겹쳐 울지 않는다.
pub(crate) fn step(w: &mut World) {
    let turn = |p: Vec3| ENDS[0] + (polar(CRANE, p)[1] - ENDS[0]).rem_euclid(360.0);
    let passed: Vec<_> = w.players.iter().flatten().filter(|p| p.active() && p.ground.is_some()).flat_map(|p| {
        let (now, was) = (turn(p.pos), turn(p.pos - p.vel * DT));
        let on = polar(CRANE, p.pos)[0] > WALL[1] && feet(p).distance(at(now.min(ENDS[1]))) < HALF + 0.3;
        marks().filter(move |&(a, _)| on && was < a && a <= now).map(|(a, n)| (n, at(a)))
    }).collect();
    for (n, at) in passed {
        if !w.notices.iter().any(|b| b.event == Event::Cue(n) && b.pos == at) {
            w.notify(Event::Cue(n), at);
        }
    }
}

/// 비계의 처음에서 `far`만큼 간 데의 높이.
pub fn rise(far: f32) -> f32 {
    let steep = DECK / ((ENDS[1] - ENDS[0]).to_radians() * ROUND - REST * 3.0);
    let (mut y, mut left) = (0.0, far);
    for tier in TIERS {
        let need = (tier - y) / steep;
        if left <= need {
            return y + left * steep;
        }
        left -= need;
        y = tier;
        if left <= REST {
            return y;
        }
        left -= REST;
    }
    (y + left * steep).min(DECK)
}

/// 각 `a`(277..587)에서 비계의 길.
pub fn at(a: f32) -> Vec3 {
    spot(CRANE, ROUND, a, rise((a - ENDS[0]).to_radians() * ROUND))
}

/// 짐칸에서 비계 밑까지. 바구니와 벽 사이를 지난다.
pub fn arrive() -> Vec<Vec3> {
    curve(&[(14.8, 205.0), (14.6, 222.0), (14.0, 240.0), (14.0, 252.0), (14.2, 264.0), (ROUND, ENDS[0])].map(|(r, a)| spot(CRANE, r, a, 0.0)), 5)
}

/// 비계의 한가운데.
pub fn helix() -> Vec<Vec3> {
    (0..=124).map(|k| at(ENDS[0] + (ENDS[1] - ENDS[0]) * k as f32 / 124.0)).collect()
}

pub(crate) fn camps() -> [Vec3; 2] {
    [spot(CRANE, 14.6, 222.0, 0.0), spot(CRANE, ROUND, 53.0, TIERS[1])]
}

pub(crate) fn lamps() -> Vec<Vec3> {
    [spot(CRANE, 16.5, 209.0, 0.0), spot(CRANE, 13.2, 262.0, 0.0)].into_iter().chain(along(&helix(), 8.8, -1.7)).chain([spot(CRANE, 10.2, 277.0, DECK), spot(CRANE, 9.9, 201.0, DECK)]).collect()
}

/// 턱의 바깥 난간. 하역 널은 그만큼 나가 두른다.
pub fn edge() -> Vec<Vec3> {
    let arc = |from: f32, to: f32, r: f32| (0..=6).map(move |k| spot(CRANE, r, from + (to - from) * k as f32 / 6.0, 0.0));
    [spot(CRANE, WALL[1], LEDGE[0] + 0.5, 0.0)].into_iter().chain(arc(LEDGE[0] + 0.5, BAY[0], LEDGE[2] - 0.1)).chain(arc(BAY[0], BAY[1], BAY[2] - 0.1)).chain(arc(BAY[1], ENDS[0], LEDGE[2] - 0.1)).collect()
}

pub(crate) fn level(l: &mut Level) {
    let c = AXIS[CRANE];
    shell(l, c, WALL, [-6.0, TOP], &[]);
    deck(l, c, [WALL[0], LEDGE[2]], [LEDGE[0], LEDGE[1]], 0.0);
    deck(l, c, [LEDGE[2] - 0.2, BAY[2]], [BAY[0], BAY[1]], 0.0);
    // 이정표 등의 까치발에 깐 널.
    deck(l, c, [17.2, 18.7], [SHRINE[1] - 2.7, SHRINE[1] + 2.7], TIERS[1]);
    rail(l, &edge(), RAIL);
    let road = helix();
    lane(l, &road, HALF);
    for side in [-HALF, HALF] {
        rail(l, &beside(&road, side), RAIL);
    }
}
