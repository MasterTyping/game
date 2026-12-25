//! 안뜰은 성의 큰 홀이고, 상점은 그 밑의 지하실이다.

use super::*;

/// 분수 위의 천장이 둥글게 뚫려 달빛이 곧게 든다.
pub const HUB: [Hall; 1] = [Hall { sections: &[section(0.0, END, 48.0, 60.0, 2, Kind::Vault)], moon: Moon::Oculus { at: Vec2::new(70.0, 0.0), radius: 9.0 }, lights: 42.0, ..HALL }];

pub const SHOP: [Hall; 1] = [Hall { sections: &[section(0.0, END, 8.0, 12.0, 1, Kind::Vault)], moon: Moon::Dark, lights: 0.0, ..HALL }];
