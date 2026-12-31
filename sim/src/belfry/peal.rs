//! 방5의 오르기 "종탑"(구역 4, y 28 → 44). 번갈아 오르내리는 다섯 종을 갈아타고 꼭대기 마당에 선다. 마당에서 바깥으로 내려가는 길은 `slope`에 있다.
// shortcut: 종이 멎은 나선이고 큰 종은 매달린 채다, 종을 지을 때 바꾼다

use std::sync::LazyLock;

use glam::Vec3;

use super::{CROWN, IN, PEAL, SHAFT, WALL, bridge, curve, deck, line, shell, slope, spiral, spiral_road, spot, stairs};
use crate::camera::{Shot, View, Way};
use crate::level::Level;
use crate::{Input, World};

/// 이 방의 장치가 기억하는 것. 내리막의 것도 여기에 둔다.
#[derive(Clone, Default, Debug)]
pub struct Works {}

/// 종을 타는 반지름과 반폭과, 감아 오르는 각과 높이.
pub const BELLS: [f32; 2] = [8.0, 1.8];
pub const WIND: [[f32; 2]; 2] = [[194.0, 468.0], [28.0, CROWN]];
/// 마당에 올라서는 아귀의 각. 한 바퀴 뒤의 눈이 바닥을 뚫지 않고 따라 올라올 만큼 비어 있다.
pub const HATCH: [f32; 2] = [-14.0, 108.0];
/// 마당의 바닥이 비어 있는 안팎의 반지름.
pub const MOUTH: [f32; 2] = [5.6, 13.2];

/// 종탑을 올라 마당을 돌고 지붕 길을 내려와 윗문까지. 한 줄로 이어진다.
pub static LINES: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| {
    let mut road = vec![spot(PEAL, WALL, 180.0, 28.0), spot(PEAL, 12.4, 180.0, 28.0), spot(PEAL, 9.2, 187.0, 28.0)];
    road.extend(spiral_road(PEAL, BELLS[0], WIND[0], WIND[1]));
    // 큰 종을 왼쪽에 두고 돌아 덧문으로 나간다. 도는 쪽이 오르던 쪽과 같다.
    road.extend(curve(&[[8.6, 116.0], [10.0, 150.0], [11.0, 190.0], [11.5, 230.0], [11.5, 270.0], [11.6, 305.0], [13.2, 335.0], [slope::LINE_FROM, 0.0]].map(|[r, a]| spot(PEAL, r, a, CROWN)), 5));
    road.extend(slope::LINE.iter().skip(1));
    vec![line(road)]
});
pub static ROAD: LazyLock<&'static [Vec3]> = LazyLock::new(|| &LINES[0][0]);

/// 통 건너편의 종까지 보이게 조금 물러선다.
const SHOT: Shot = Shot { back: 7.6, up: 3.6, ..IN };

/// 7은 M4, 8은 마당, 나머지는 내리막의 것이다.
pub(crate) fn camps() -> Vec<Vec3> {
    [spot(PEAL, 14.4, 180.0, 28.0), spot(PEAL, 14.6, 346.0, CROWN)].into_iter().chain(slope::camps()).collect()
}

pub(crate) fn lanterns() -> Vec<Vec3> {
    [spot(PEAL, 20.0, 190.5, 28.0), spot(PEAL, 17.8, 338.0, CROWN)].into_iter().chain(slope::lanterns()).collect()
}

pub(crate) fn lamps() -> Vec<Vec3> {
    [(20.3, 169.5, 28.0), (19.6, 32.0, CROWN), (19.6, 150.0, CROWN), (19.6, 262.0, CROWN)].map(|(r, a, y)| spot(PEAL, r, a, y)).into()
}

pub(crate) fn level(l: &mut Level) {
    // 덧문이 넘어진 데만 난간이 없다.
    shell(l, PEAL, &[], |a| if super::between(a, slope::SHUTTER) < slope::OPEN { CROWN - 2.0 } else { CROWN + 1.2 });
    bridge(l, PEAL, 4, BELLS[0] - BELLS[1]);
    spiral(l, PEAL, BELLS[0], BELLS[1], WIND[0], WIND[1]);
    deck(l, PEAL, [0.0, MOUTH[0]], [0.0, 360.0], CROWN);
    deck(l, PEAL, [MOUTH[1], WALL + 0.5], [0.0, 360.0], CROWN);
    // 네모난 널의 안쪽 귀가 비탈 위로 나오지 않게 조금 물린다.
    deck(l, PEAL, MOUTH, [HATCH[1] + 2.0, HATCH[0] + 360.0], CROWN);
    let [west, east] = super::SPANS[PEAL];
    // 마당부터는 바깥이라 화면이 물러선다. 마당의 바닥 밑에서는 종탑의 화면이다.
    l.shot(Vec3::new(west - 6.0, 27.0, -SHAFT), Vec3::new(east + 6.0, CROWN - 1.2, SHAFT).min(spot(PEAL, SHAFT, 0.0, CROWN - 1.2).with_z(SHAFT)), View::Chase { way: Way::Stairs(&LINES), shot: SHOT });
    stairs(l, PEAL, &LINES, slope::SHOT);
}

pub(crate) fn step(_: &mut World) {}

pub(crate) fn bot(_: &World, _: usize) -> Option<Input> {
    None
}

/// 앞만 누르는 사람이 여기서 장치를 기다리는지. 태엽이나 짝이 있어야 지나는 데를 지으면 그 앞에 선 동안 `true`다.
#[cfg(test)]
pub(crate) fn waits(_: &World, _: usize) -> bool {
    false
}
