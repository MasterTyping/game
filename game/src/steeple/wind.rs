//! 방 3 "바깥 나선"의 모습. 자리와 규칙은 `sim::steeple::wind`, 모형은 `assets/scans/ste_wind.py`가 정한다.

use glam::Vec3;
use sim::World;
use sim::level::{Level, Switch};
use sim::steeple::wind::{HALF, LAMP, ROAD, SKIN, TOWER};
use sim::steeple::{AXIS, WIND, beside, polar, spot};

use super::{Hole, TIER, deck, leaf, ring, rope};
use crate::glass::{along, beam, pillar};
use crate::hall::{Lamp, Mood};
use crate::render::Instance;
use crate::shapes::Shape;


/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[];

/// 움직이지 않는 것.
// shortcut: 길과 탑의 벽만 공통 연장으로 세운 바탕이다, 바깥 나선을 짓는 갈래가 비계와 탑의 바깥 낯을 제 모형으로 바꾼다
pub fn decor(out: &mut Vec<Instance>, _level: &Level) {
    let low = -TIER * (-SKIN[0] / TIER).round();
    ring(out, WIND, TOWER[1], (low, ((SKIN[1] - low) / TIER).round() as usize), &[Hole { at: [29.0, leaf(TOWER[1])], sill: Some(0.0) }], true);
    // 첨탑의 뾰족지붕. 살만 섰다.
    let tip = LAMP + Vec3::Y * 12.0;
    for a in (0..18).map(|k| k as f32 * 20.0) {
        let top = SKIN[1] + 0.9;
        beam(out, spot(WIND, TOWER[1] + 0.8, a, top), tip, 1.7);
        beam(out, spot(WIND, TOWER[1] + 0.4, a, top), spot(WIND, TOWER[1] + 0.4, a + 20.0, top), 2.2);
    }
    deck(out, &ROAD, HALF);
    for side in [-HALF, HALF] {
        rope(out, &beside(&ROAD[3..ROAD.len() - 3], side));
    }
    // 들보 구멍마다 박은 받침이 길을 진다. 탑을 떠난 뒤에는 밑에서 올라온 기둥이 진다.
    for (at, dir) in along(&ROAD, 3.2) {
        let [r, a] = polar(WIND, at);
        let side = dir.with_y(0.0).normalize().cross(Vec3::Y);
        beam(out, at - side * (HALF + 0.3) - Vec3::Y * 0.45, at + side * (HALF + 0.3) - Vec3::Y * 0.45, 1.1);
        if (at - AXIS[WIND]).z < 8.0 {
            beam(out, spot(WIND, TOWER[1] - 0.4, a, at.y - 0.6), spot(WIND, r + HALF + 0.4, a, at.y - 0.55), 1.3);
            beam(out, spot(WIND, TOWER[1] - 0.2, a, at.y - 5.5), spot(WIND, r + 0.6, a, at.y - 0.7), 1.2);
        } else {
            for s in [-HALF + 0.3, HALF - 0.3] {
                beam(out, at + side * s - Vec3::Y * 34.0, at + side * s - Vec3::Y * 0.5, 1.3);
            }
            beam(out, at - side * 1.5 - Vec3::Y * 6.0, at + side * 1.5 - Vec3::Y * 1.0, 0.8);
        }
    }
    // 길이 가닿는 곁탑. 그 문은 `doors`가 그린다.
    let end = ROAD[ROAD.len() - 1];
    pillar(out, end + Vec3::new(0.0, -0.3, 9.6), 9.0, 44.0);
}

/// 매 프레임 그리는 장치.
pub fn scene(_: &mut Vec<Instance>, _: &World, _: f32, _: f32) {}

/// 스위치 `s`에 딸린 이 방의 그림.
pub fn gear(_: &mut Vec<Instance>, _: &World, _: &Switch, _: Option<f32>, _: f32) {}

/// 이 방의 장치가 바꾸는 빛. 매 프레임 불리고, 방의 날씨에서 처음 값이 온다.
pub fn mood(_: &World, _: f32, _: &mut Mood, _: &mut Vec<Lamp>) {}

/// 방의 구역 밖에 보이는 것. `decor`와 달리 방의 자리에서 잘리지 않는다. 성과 마을과 산은 `steeple::surround`가 이미 그린다.
pub fn beyond(_: &mut Vec<Instance>) {}

/// 시험이 이 방의 길로 치는 모형과, 방이 제 모습으로 이미 그린 바닥이라 널을 깔지 않는 데.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[];
#[cfg(test)]
pub fn bare(_: Vec3) -> bool {
    false
}
