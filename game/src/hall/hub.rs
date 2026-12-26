//! 안뜰은 성의 큰 홀이다.

use super::*;

/// 달빛은 남동쪽 위에서 비껴 들어 샘에 내린다. `at`은 천장 높이에서 잰 자리라 방 밖이다.
/// 동서의 벽에는 `hub::decor`가 큰 장미창을 달므로 맨 위의 창만 낸다.
pub const HUB: [Hall; 1] = [Hall { sections: &[section(0.0, END, 50.5, 62.5, 2, Kind::Vault)], moon: Moon::Oculus { at: Vec2::new(102.8, 38.6), radius: 10.0 }, lights: 0.0, step: 14.0, glass: [0.35, 0.35, 1.0, 0.35], ..HALL }];
