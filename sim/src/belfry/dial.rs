//! 당목의 무대(구역 5, y 0). 큰 문 앞마당에 누운 시계판이다.
// shortcut: 당목이 없어 가운데에 닿으면 이긴 것이 된다, 싸움을 얹을 때 `level`의 `END`와 `step`의 셈을 걷어 낸다

use std::sync::LazyLock;

use glam::Vec3;

use super::{AXIS, DIAL, IN, SPANS, line};
use crate::camera::{Shot, View, Way};
use crate::castle::Place;
use crate::level::{Level, SwitchKind};
use crate::{Input, World};

/// 이 방의 장치가 기억하는 것.
#[derive(Clone, Default, Debug)]
pub struct Works {}

/// 시계판의 반지름과 현관의 반폭. `clock::face`와 같다.
pub const RIM: f32 = 30.0;
pub const PORCH: f32 = 6.0;
/// 층을 끝내는 스위치의 번호.
const END: usize = 90;

pub static LINES: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| vec![line(vec![AXIS[DIAL] - Vec3::X * 37.6, AXIS[DIAL] - Vec3::X * 20.0, AXIS[DIAL]])]);
pub static ROAD: LazyLock<&'static [Vec3]> = LazyLock::new(|| &LINES[0][0]);

const SHOT: Shot = Shot { back: 13.0, up: 6.0, aim: 1.6, ..IN };

pub(crate) fn camps() -> Vec<Vec3> {
    vec![AXIS[DIAL] - Vec3::X * 30.5]
}

pub(crate) fn lanterns() -> Vec<Vec3> {
    vec![AXIS[DIAL] + Vec3::new(-34.0, 0.0, 4.9)]
}

pub(crate) fn lamps() -> Vec<Vec3> {
    [(-36.8, -4.9), (-31.0, -5.2), (-31.0, 5.2)].map(|(x, z)| AXIS[DIAL] + Vec3::new(x, 0.0, z)).into()
}

pub(crate) fn level(l: &mut Level) {
    let axis = AXIS[DIAL];
    let v = Vec3::new;
    l.disc(axis, RIM, 0.0, 2.0);
    l.wall(axis + v(-39.0, -2.0, -PORCH), axis + v(-28.0, 0.0, PORCH), crate::level::Look::Stage);
    // 나온 탑. 눈이 그 속으로 물러나지 않게 막는다.
    l.wall(axis + v(-62.0, -2.0, -23.0), axis + v(-39.0, 45.0, 23.0), crate::level::Look::Stage);
    l.switch(SwitchKind::Touch, END, axis + v(0.0, 0.6, 0.0));
    let floor = l.floor_mut();
    floor.last = Some(END);
    let [west, east] = SPANS[DIAL];
    l.shot(v(west - 6.0, -12.0, -60.0), v(east + 6.0, 90.0, 60.0), View::Chase { way: Way::Hub(axis + Vec3::X * 24.0), shot: SHOT });
}

pub(crate) fn step(w: &mut World) {
    let there = |p: &crate::Player| p.pos.distance(AXIS[DIAL]) < 6.0;
    if w.players.iter().flatten().any(there) && !w.party.cleared.contains(&Place::Belfry) {
        w.clear(Place::Belfry, AXIS[DIAL]);
    }
}

pub(crate) fn bot(_: &World, _: usize) -> Option<Input> {
    None
}

/// 앞만 누르는 사람이 여기서 장치를 기다리는지. 태엽이나 짝이 있어야 지나는 데를 지으면 그 앞에 선 동안 `true`다.
#[cfg(test)]
pub(crate) fn waits(_: &World, _: usize) -> bool {
    false
}

/// 무대에 든 봇이 층을 끝내기까지 기다려 주는 틱.
#[cfg(test)]
pub(crate) const FIGHT: u32 = 60 * 20;
