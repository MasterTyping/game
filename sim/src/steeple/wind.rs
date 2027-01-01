//! 방 3 "바깥 나선"(y 0 → 14). 돌을 실은 노새가 오르던 비계 길이 첨탑의 밖을 감아 남쪽의 곁탑으로 간다. 장치가 없는 쉬는 길이다.
//! 노새가 쉬던 데마다 길이 밖으로 불룩하다. 서쪽 단의 밑을 지나지만 두 번 뛰어도 거기로 오르지 못한다.

use glam::Vec3;

use super::{AXIS, Lines, SPANS, WIND, along, beside, cross, curve, lane, line, rail, shell, spot};
use crate::camera::{Shot, View, Way};
use crate::level::Level;
use crate::World;

/// 탑의 안쪽과 바깥쪽 벽, 길의 폭의 반, 밧줄 난간의 높이.
pub const TOWER: [f32; 2] = [21.0, 22.0];
pub const HALF: f32 = 1.8;
pub const ROPE: f32 = 1.1;
/// 탑의 벽이 내려가고 올라간 높이.
pub const SKIN: [f32; 2] = [-30.0, 26.0];
/// 볕뉘의 등이 앞서가는 거리(m)와 한 틱에 끌려가는 가장 먼 거리, 줄이 끝나는 데에서 문까지.
const LEAD: f32 = 22.0;
const HAUL: f32 = 0.5;
pub const SHORT: f32 = 4.0;

/// 길 위에 친 줄을 타고 앞서 끌려가는 볕뉘의 등. 길의 처음에서 잰 거리이고, 뒤의 것은 지난 틱의 것이다. 되돌아가도 따라오지 않는다.
#[derive(Clone, Default, Debug)]
pub struct Works {
    pub lamp: f32,
    pub was: f32,
}
/// 탑을 감는 동안의 각과 반지름, 그다음의 점들.
const ROUND: [[f32; 2]; 15] = [[29.0, 24.0], [30.1, 26.3], [32.6, 28.3], [36.2, 29.5], [41.0, 30.0], [50.0, 29.4], [62.0, 27.8], [76.0, 27.6], [90.0, 29.6], [105.0, 29.8], [119.0, 27.8], [133.0, 27.6], [147.0, 29.4], [160.0, 29.8], [171.0, 29.4]];
const LAST: [Vec3; 6] = [Vec3::new(-29.6, 13.0, 5.0), Vec3::new(-31.2, 13.3, 14.0), Vec3::new(-30.2, 13.6, 23.0), Vec3::new(-27.2, 13.8, 31.0), Vec3::new(-25.8, 14.0, 37.5), Vec3::new(-26.0, 14.0, 43.4)];

pub static ROAD: std::sync::LazyLock<Vec<Vec3>> = std::sync::LazyLock::new(|| {
    let round = ROUND.map(|[a, r]| spot(WIND, r, a, 12.6 * (a - 29.0) / 145.0));
    curve(&round.into_iter().chain(LAST.map(|p| AXIS[WIND] + p)).collect::<Vec<_>>(), 8)
});

pub static LINES: Lines = Lines::new(|| vec![line(ROAD.clone())]);

pub(super) fn enter() -> (Vec3, Vec3) {
    super::begin(&ROAD)
}

pub(super) fn out() -> (Vec3, Vec3) {
    super::end(&ROAD)
}

pub(crate) fn camps() -> Vec<Vec3> {
    vec![ROAD[12]]
}

pub(crate) fn lanterns() -> Vec<Vec3> {
    vec![beside(&ROAD, 1.5)[14]]
}

pub(crate) fn lamps() -> Vec<Vec3> {
    along(&ROAD, 9.0, 1.55)
}

pub(crate) fn level(l: &mut Level) {
    let c = AXIS[WIND];
    shell(l, c, TOWER, SKIN, &[[29.0, 5.0, 0.0]]);
    lane(l, &ROAD, HALF);
    for side in [-HALF, HALF] {
        // 난간은 문틀에서 시작해 곁탑의 문에서 끝난다.
        rail(l, &beside(&ROAD[3..ROAD.len() - 3], side), ROPE);
    }
    let [west, east] = SPANS[WIND];
    let shot = Shot { back: 8.2, up: 3.6, ahead: 5.0, aim: 1.2, lens: 64.0, solid: true };
    l.shot(Vec3::new(west - 1.0, -12.0, -60.0), Vec3::new(east + 1.0, 90.0, 60.0), View::Chase { way: Way::Stairs(&LINES), shot });
    // 문간의 남쪽 위에서 두 사람을 내려다보다가, 감겨 오르는 길과 앞서가는 흰 등을 올려다본다. 난간의 말뚝보다 높다.
    l.floor_mut().reveals.push((WIND, View::Rail { run: [Vec3::ZERO; 2], eye: [c + super::around(29.5, 14.0, 9.4), c + super::around(28.0, 17.0, 6.0)], look: [c + super::around(26.0, 42.0, 1.8), c + super::around(28.0, 62.0, 5.5)], lens: 64.0 }));
}

pub(crate) fn step(w: &mut World) {
    let far = w.players.iter().flatten().filter(|p| p.active()).map(|p| gone(p.pos)).fold(0.0, f32::max);
    let works = &mut w.level.floor_mut().steeple.wind;
    works.was = works.lamp;
    let ahead = (far + LEAD).min(gone(out().0) - SHORT);
    // 이정표에서 이어서 하면 처음부터 그 앞에 있다.
    works.lamp = if works.lamp == 0.0 { ahead } else { works.lamp.max(ahead.min(works.lamp + HAUL)) };
    super::beside_me(w, WIND);
    cross(w, WIND);
}

/// 길의 처음에서 `p`의 곁까지의 거리.
fn gone(p: Vec3) -> f32 {
    let (n, near) = crate::camera::nearest(&ROAD, p);
    ROAD[..=n].windows(2).map(|p| p[0].distance(p[1])).sum::<f32>() + ROAD[n].distance(near)
}

/// 흰 등은 걷는 사람보다 늘 앞에 있고, 뒤로 가지 않고, 문 앞에서 멎는다.
#[cfg(test)]
#[test]
fn the_white_lamp_leads_the_way() {
    use crate::steeple::tests::{ALL, wake};
    for players in ALL {
        let mut w = wake(players, 7, 0.0);
        w.reveal = None;
        let mut last = 0.0;
        while w.room() == Some(WIND) && w.fade.is_none() {
            w.step([super::forward(); 2]);
            assert!(w.time() < 60 * 40);
            let lamp = w.level.floor.as_ref().unwrap().steeple.wind.lamp;
            let far = players.iter().map(|&i| gone(w.players[i].as_ref().unwrap().pos)).fold(0.0, f32::max);
            assert!(lamp >= last && (lamp > far + 10.0 || lamp > gone(out().0) - SHORT - 0.1), "{players:?} {lamp} {far}");
            last = lamp;
        }
    }
}
