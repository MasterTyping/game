//! 가게들의 방. 모리의 가게는 안뜰 밑의 지하실이다.

use super::*;

pub fn of(keep: Place) -> &'static [Hall] {
    match keep {
        Place::Garden => &WELL,
        // 모리의 지하실과 한결의 홀은 벽과 천장을 `crate::shops`가 통째로 짓는다.
        _ => &BUILT,
    }
}

const BUILT: [Hall; 1] = [Hall { sections: &[section(0.0, END, 8.0, 12.0, 1, Kind::Open)], bare: [true; 4], moon: Moon::Dark, lights: 0.0, glass: [0.0; 4], ..HALL }];

/// 달래의 우물방. 여덟 벽이 마른 우물을 두르고, 천장의 둥근 구멍으로 든 달빛이 우물에 내린다.
const WELL: [Hall; 1] = [Hall { plan: Plan::Round { center: Vec3::new(10.0, 0.0, 0.0), radius: 6.6, sides: 8 }, sections: &[section(0.0, END, 7.0, 11.0, 1, Kind::Ribs)], step: 9.0, moon: Moon::Oculus { at: Vec2::new(15.5, 6.0), radius: 2.6 }, lights: 0.0, ..HALL }];
