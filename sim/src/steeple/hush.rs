//! 방 2 "등의 방"(y 0, 아랫길 -2.4). 늙은 일꾼들의 등을 바람을 피해 들여 건 둥근 방이다. 한 사람이 쇠판에 서서 줄을 당기는 동안 짝이 등 밑을 지나고, 가운데 층계에서 위아래를 바꾼다.
//! 두 길과 층계와 놓이는 널은 옛 듣는 방(`throne::listen`)의 것이다. 거기의 노래와 의자는 가져오지 않는다.

use glam::{Quat, Vec3};

use super::{AXIS, HUSH, IN, Lines, SPANS, along, cross, curve, east, line, polar, shell, spot};
use crate::camera::{Shot, View, Way};
use crate::level::{Block, Level, Look};
use crate::throne::listen::{self, LOW, PIT, TREAD, UPPER};
use crate::World;

/// 둥근 벽의 안쪽과 바깥쪽, 그 꼭대기.
pub const WALL: [f32; 2] = [21.9, 22.9];
pub const TALL: f32 = 15.0;
/// 들어오는 문과 나가는 문의 각.
pub const DOORS: [f32; 2] = [151.0, 29.0];
/// 한가운데의 쇠받침에 걸린 볕뉘의 등.
pub const LAMP: Vec3 = Vec3::new(AXIS[HUSH].x, 1.2, AXIS[HUSH].z);
/// 천장에서 하늘빛이 드는 구멍의 반지름.
pub const EYE: f32 = 3.0;

/// 층계에 걸리지 않고 아랫길을 도는 반지름.
const FOOT: f32 = 12.2;

/// 이 방의 장치가 기억하는 것.
#[derive(Clone, Default, Debug)]
pub struct Works {}

/// 1P는 윗길로 가다 가운데 층계에서 내려가고, 2P는 아랫길로 가다 거기서 올라온다.
pub static LINES: Lines = Lines::new(|| {
    let at = |r: f32, a: f32, y: f32| spot(HUSH, r, a, y);
    let arc = |r: f32, from: f32, to: f32, y: f32| { let n = ((to - from).abs() / 6.0).ceil() as usize; (0..=n).map(move |k| spot(HUSH, r, from + (to - from) * k as f32 / n as f32, y)) };
    // 층계의 옆모습을 그대로 따른다.
    let down = |a: f32| listen::RISE.iter().rev().map(move |&(r, y)| spot(HUSH, r, a, y));
    let door = at(20.9, DOORS[0], 0.0);
    let out = [at(UPPER, 31.5, 0.0), at(20.9, DOORS[1], 0.0)];
    let first = [door, at(UPPER, 147.0, 0.0)].into_iter().chain(arc(UPPER, 141.0, 95.0, 0.0)).chain(down(90.0)).chain([at(TREAD - 1.6, 86.0, LOW)]).chain(arc(TREAD, 80.0, 44.0, LOW)).chain([at(TREAD - 1.2, 39.0, LOW)]).chain(down(36.0).collect::<Vec<_>>().into_iter().rev()).chain(out);
    let second = [door, at(UPPER - 0.4, 147.0, 0.0)].into_iter().chain(down(144.0)).chain([at(TREAD - 1.6, 140.0, LOW)]).chain(arc(TREAD, 134.0, 100.0, LOW)).chain([at(TREAD - 1.4, 94.0, LOW)]).chain(down(90.0).collect::<Vec<_>>().into_iter().rev()).chain([at(UPPER - 0.6, 86.0, 0.0)]).chain(arc(UPPER, 80.0, 38.0, 0.0)).chain(out);
    vec![line(curve(&first.collect::<Vec<_>>(), 3)), line(curve(&second.collect::<Vec<_>>(), 3))]
});

/// 화면이 보는 길. 층계의 꺾인 모퉁이를 비스듬히 질러가서, 둥근 벽에 등을 대고 돌지 않는다.
static VIEWS: Lines = Lines::new(|| {
    [
        &[(20.9, 151.0), (19.0, 142.0), (19.4, 120.0), (18.4, 101.0), (14.6, 88.0), (13.0, 72.0), (13.4, 52.0), (16.6, 39.0), (20.9, 29.0)],
        &[(20.9, 151.0), (17.6, 143.0), (13.6, 130.0), (13.0, 112.0), (14.6, 94.0), (18.4, 79.0), (19.4, 58.0), (19.4, 40.0), (20.9, 29.0)],
    ].map(|spots: &[(f32, f32); 9]| line(curve(&spots.map(|(r, a)| spot(HUSH, r, a, 0.0)), 4))).into()
});

pub(super) fn enter() -> (Vec3, Vec3) {
    (spot(HUSH, 20.9, DOORS[0], 0.0), -super::around(1.0, DOORS[0], 0.0))
}

pub(super) fn out() -> (Vec3, Vec3) {
    (spot(HUSH, 20.9, DOORS[1], 0.0), -super::around(1.0, DOORS[1], 0.0))
}

pub(crate) fn camps() -> Vec<Vec3> {
    vec![spot(HUSH, UPPER - 0.4, 142.0, 0.0), spot(HUSH, UPPER, 106.0, 0.0)]
}

pub(crate) fn lanterns() -> Vec<Vec3> {
    vec![spot(HUSH, 21.1, 142.0, 0.0), spot(HUSH, 21.1, 101.0, 0.0)]
}

pub(crate) fn lamps() -> Vec<Vec3> {
    // 쇠판 둘의 곁과 층계 셋의 발치, 나가는 문.
    let plates = listen::GRATES.map(|[a, b]| spot(HUSH, 21.2, east((a + b) / 2.0), 0.0));
    let foot = listen::STAIRS.map(|s| spot(HUSH, PIT[0] + 0.4, east(s), LOW));
    plates.into_iter().chain(foot).chain([spot(HUSH, 21.2, 40.0, 0.0), spot(HUSH, PIT[1] - 0.6, 118.0, LOW), spot(HUSH, PIT[1] - 0.6, 62.0, LOW)]).collect()
}

pub(crate) fn level(l: &mut Level) {
    let c = AXIS[HUSH];
    // 아랫길은 둥근 바닥으로 이어져 가운데의 등을 에워싼다.
    l.disc(c + Vec3::Y * LOW, WALL[1], 0.0, 1.0);
    shell(l, c, WALL, [LOW - 1.0, TALL], &[]);
    listen::tiers(l, c);
    listen::lanes(l, c, HUSH);
    // 층계의 밑은 속이 찼다. 옆에서 그 밑으로 들어가 갇히지 않는다.
    for (at, k) in listen::STAIRS.iter().flat_map(|s| (0..4).map(move |k| (east(*s), k as f32))) {
        let (r, high) = (13.6 + k * 0.95, 0.2 + k * 0.48);
        l.blocks.push(Block { center: spot(HUSH, r + 0.475, at, LOW + high / 2.0), half: Vec3::new(0.475, high / 2.0, listen::HALF), rot: Quat::from_rotation_y(at.to_radians()), look: Look::Unseen });
    }
    // shortcut: 두 아랫길을 모두 걸은 모습으로 세운다, 등의 방을 짓는 갈래가 이 줄을 지우고 쇠판과 등을 잇는다
    l.switches.iter_mut().filter(|s| s.group == HUSH).for_each(|s| s.on_until = u32::MAX);
    let [west, east] = SPANS[HUSH];
    let shot = Shot { back: 7.0, up: 3.0, ..IN };
    l.shot(Vec3::new(west - 1.0, -12.0, -15.0), Vec3::new(east + 1.0, 60.0, 33.0), View::Chase { way: Way::Stairs(&VIEWS), shot });
    // 가운데의 덮지 않은 등에서 물러나 문 안에 선다.
    l.floor_mut().reveals.push((HUSH, View::Rail { run: [Vec3::ZERO; 2], eye: [c + super::around(7.0, 140.0, 2.6), c + super::around(20.0, 150.0, 4.4)], look: [LAMP, c + super::around(6.0, 75.0, 0.0)], lens: 62.0 }));
}

/// 올라갈 층계의 옆 구석에 선 사람이 그 발치로 돌아가는 쪽. 층계의 옆구리를 밀지 않는다.
pub(super) fn back(road: &[Vec3], feet: Vec3) -> Option<Vec3> {
    let [r, a] = polar(HUSH, feet);
    if feet.y > LOW + 0.2 || r < FOOT {
        return None;
    }
    let near = crate::camera::nearest(road, feet).0;
    let up = polar(HUSH, *road[near..].iter().find(|p| p.y > feet.y + 0.3)?)[1];
    let aside = r * (up - a).to_radians().sin().abs();
    (1.2..4.0).contains(&aside).then(|| (spot(HUSH, FOOT - 0.8, up, LOW) - feet).with_y(0.0).normalize_or_zero())
}

pub(crate) fn step(w: &mut World) {
    crate::throne::steps::step(w);
    super::beside_me(w, HUSH);
    cross(w, HUSH);
}

/// 아랫길에서 등에 가까이 걸린 줄의 자리들. 방을 짓는 갈래가 덮인 등을 여기에 건다.
pub fn rows() -> [Vec<Vec3>; 2] {
    listen::LANES.map(|(from, _)| along(&(0..=8).map(|k| spot(HUSH, TREAD + 1.0, east(from + 35.3 * k as f32 / 8.0), 0.8)).collect::<Vec<_>>(), 1.1, 0.0))
}
