//! 안뜰은 성의 큰 홀이고, 상점은 그 밑의 지하실이다.

use super::*;

/// 달빛은 남동쪽 위에서 비껴 들어 샘에 내린다. `at`은 천장 높이에서 잰 자리라 방 밖이다.
/// 동서의 벽에는 `garden::hub`가 큰 장미창을 달므로 맨 위의 창만 낸다.
pub const HUB: [Hall; 1] = [Hall { sections: &[section(0.0, END, 50.5, 62.5, 2, Kind::Vault)], moon: Moon::Oculus { at: Vec2::new(102.8, 38.6), radius: 10.0 }, lights: 0.0, step: 14.0, glass: [0.35, 0.35, 1.0, 0.35], ..HALL }];

/// 남쪽은 늘 카메라의 등 뒤라 벽도 촛대도 세우지 않고, 천장만 카메라 뒤까지 잇는다.
pub const SHOP: [Hall; 1] = [Hall { sections: &[section(0.0, END, 6.0, 9.5, 1, Kind::Vault)], bare: [false, false, false, true], out: [0.0, 0.0, 0.0, 8.0], moon: Moon::Dark, lights: 0.0, ..HALL }];

/// 달래의 우물방. 여덟 벽이 마른 우물을 두르고, 천장의 둥근 구멍으로 든 달빛이 우물에 내린다.
pub const WELL: [Hall; 1] = [Hall { plan: Plan::Round { center: Vec3::new(10.0, 0.0, 0.0), radius: 6.6, sides: 8 }, sections: &[section(0.0, END, 7.0, 11.0, 1, Kind::Ribs)], step: 9.0, moon: Moon::Oculus { at: Vec2::new(15.5, 6.0), radius: 2.6 }, lights: 0.0, ..HALL }];
