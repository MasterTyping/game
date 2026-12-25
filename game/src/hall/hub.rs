//! 안뜰은 성의 큰 홀이고, 상점은 그 밑의 지하실이다.

use super::*;

/// 달빛은 남동쪽 위에서 비껴 들어 샘에 내린다. `at`은 천장 높이에서 잰 자리라 방 밖이다.
/// 동서의 벽에는 `garden::hub`가 큰 장미창을 달므로 맨 위의 창만 낸다.
pub const HUB: [Hall; 1] = [Hall { sections: &[section(0.0, END, 50.5, 62.5, 2, Kind::Vault)], moon: Moon::Oculus { at: Vec2::new(102.8, 38.6), radius: 10.0 }, lights: 0.0, step: 14.0, glass: [0.35, 0.35, 1.0, 0.35], ..HALL }];

/// 남쪽은 늘 카메라의 등 뒤라 벽도 촛대도 세우지 않고, 천장만 카메라 뒤까지 잇는다.
pub const SHOP: [Hall; 1] = [Hall { sections: &[section(0.0, END, 6.0, 9.5, 1, Kind::Vault)], bare: [false, false, false, true], out: [0.0, 0.0, 0.0, 8.0], moon: Moon::Dark, lights: 0.0, ..HALL }];
