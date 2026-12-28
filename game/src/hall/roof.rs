//! 너새의 지붕. 첫 방은 큰 문이 북쪽에 난 둥근 지하실이고, 뚫린 궁륭으로 저녁빛이 비스듬히 든다.

use super::*;

pub const HALLS: [Hall; 1] = [
    Hall { plan: Plan::Round { center: Vec3::new(24.0, 0.0, 0.0), radius: 23.5, sides: 16 }, sections: &[section(0.0, END, 34.0, 45.0, 1, Kind::Ribs)], step: 10.0, moon: Moon::Oculus { at: Vec2::new(33.0, 15.0), radius: 12.0 }, shine: 0.75, pit: -4.0, lights: 0.0, ..HALL },
];
