//! 방 3 "모형 성". 그렝이가 고쳐 지을 때마다 먼저 깎아 본 9분의 1 모형을 지난다. 자리는 옛 `heart/model.rs`의 것 그대로 방의 서쪽 끝에서 잰다. 규칙의 바닥은 y 0이고 문을 넘을 때만 높이가 바뀐다.
// shortcut: 다섯 물건은 비켜 있고 나가는 문은 열려 있다, 장치를 지을 때 D 갈래가 `heart::model::settle`과 맨 앞의 `stairs`를 빼고 `heart::model::step`과 `heart::bot::model`을 부른다

use std::sync::LazyLock;

use glam::Vec3;

use super::{AXIS, MODEL, along, begin, cross, curve, end, line, stairs};
use crate::camera::{Shot, View, Way};
use crate::heart::model as old;
use crate::level::Level;
use crate::{Input, World};

/// 이 방의 장치가 기억하는 것.
#[derive(Clone, Default, Debug)]
pub struct Works {}

/// 문에서 첫 탁자를 비켜 모형 속을 지나 건너편 문까지. 방의 서쪽 끝에서 잰 x와 z다.
const WAY: [[f32; 2]; 29] = [
    [16.0, -13.4], [17.2, -10.6], [20.6, -8.4], [24.0, -4.4], [27.4, -0.6], [31.0, 0.0], [36.0, 0.2], [43.0, 1.2], [48.6, 0.2], [52.0, 0.0], [56.6, 1.6], [59.8, -1.6],
    [60.0, -5.0], [60.8, -8.6], [65.6, -9.4], [70.0, -8.5], [74.2, -7.4], [75.25, -3.0], [75.25, 2.0], [77.0, 6.4], [82.4, 8.8], [88.0, 8.5], [100.6, 8.4], [106.0, 8.2], [112.0, 8.2], [116.6, 5.6], [118.8, 0.6], [117.2, -5.4], [113.0, -9.6],
];

pub static LINES: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| {
    let at = |[x, z]: [f32; 2]| AXIS[MODEL] + Vec3::new(x, 0.0, z);
    vec![line(curve(&WAY.into_iter().chain([[110.0, -13.4]]).map(at).collect::<Vec<_>>(), 6))]
});

pub(super) fn enter() -> (Vec3, Vec3) {
    begin(&LINES[0][0])
}

pub(super) fn out() -> (Vec3, Vec3) {
    end(&LINES[0][0])
}

pub(crate) fn camps() -> Vec<Vec3> {
    [[20.6, -8.4], [60.0, -8.4], [106.0, 8.2]].map(|[x, z]| AXIS[MODEL] + Vec3::new(x, 0.0, z)).into()
}

pub(crate) fn lanterns() -> Vec<Vec3> {
    [[22.6, -10.4], [57.0, -8.0], [107.0, 11.2]].map(|[x, z]| AXIS[MODEL] + Vec3::new(x, 0.0, z)).into()
}

pub(crate) fn lamps() -> Vec<Vec3> {
    along(&LINES[0][0], 8.6, 1.7)
}

const SHOT: Shot = Shot { back: 7.0, up: 4.4, ahead: 4.0, aim: 1.0, lens: 62.0, solid: false };

/// 둥근 도면실에서는 벽 안에 든다.
const STUDY: Shot = Shot { back: 5.4, up: 3.4, solid: true, ..SHOT };

pub(crate) fn level(l: &mut Level) {
    for [low, high] in [[0.0, 30.0], [96.0, 126.0]] {
        l.shot(AXIS[MODEL] + Vec3::new(low, -4.0, -18.0), AXIS[MODEL] + Vec3::new(high, 40.0, 18.0), View::Chase { way: Way::Stairs(&LINES), shot: STUDY });
    }
    stairs(l, MODEL, &LINES, SHOT);
    let own = l.floor_mut().zones.len();
    old::build(l, MODEL);
    // 함께 보는 옛 화면은 장치가 켜질 때 같이 켠다.
    l.floor_mut().zones.truncate(own);
    old::settle(l);
}

pub(crate) fn step(w: &mut World) {
    cross(w, MODEL);
}

pub(crate) fn bot(_: &World, _: usize) -> Option<Input> {
    None
}

#[cfg(test)]
pub(crate) fn waits(_: &World, _: usize) -> bool {
    false
}
