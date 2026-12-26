//! 시계탑의 속. 문루에서 톱니의 신자석과 사슬 우물을 지나 종탑까지 오른다.

use super::*;

const fn vault(from: f32, to: f32, spring: f32, crown: f32, rows: u8) -> Section {
    section(from, to, spring, crown, rows, Kind::Vault)
}

/// 추의 방은 가운데만 북쪽으로 깊고 높다. 끝의 회랑은 남쪽 벽이 굽어 그만큼 깊다.
const PENDULUM: &[Section] = &[vault(0.0, 85.0, 26.0, 34.0, 1).narrow(10.0, 5.45), vault(85.0, 141.0, 39.0, 48.0, 2).narrow(0.0, 5.45), vault(141.0, END, 26.0, 34.0, 1).narrow(10.0, 0.0)];

/// 앞마당은 낮은 문간을 지나 높고 둥근 안뜰로 트인다. 문간의 남쪽은 새로 두른 벽까지만 깊다.
const COURT: &[Section] = &[vault(0.0, 14.0, 9.0, 13.0, 1).narrow(0.0, 14.0), vault(14.0, 56.0, 22.0, 32.0, 1), vault(56.0, END, 19.0, 27.0, 1).narrow(0.0, 14.0)];
/// 두 큰 톱니의 신자석, 가시밭의 낮은 회랑, 구덩이의 둥근 방, 톱니벽 앞의 현관.
const NAVE: &[Section] = &[vault(0.0, 56.0, 27.0, 38.0, 2), vault(56.0, 154.0, 14.0, 21.0, 2), vault(154.0, 189.0, 24.0, 34.0, 1), vault(189.0, END, 18.0, 27.0, 2)];

/// 앞마당, 홀, 갱, 시계판, 추의 방, 오르골, 되풀이되는 방, 종탑, 무대.
pub const HALLS: [Hall; 9] = [
    Hall { sections: COURT, ..HALL },
    Hall { sections: NAVE, lights: 21.0, ..HALL },
    Hall { sections: &[section(0.0, END, 56.0, 64.0, 1, Kind::Vault)], lights: 0.0, ..HALL },
    Hall { sections: &[section(0.0, END, 34.0, 42.0, 1, Kind::Vault)], lights: 0.0, ..HALL },
    Hall { sections: PENDULUM, glass: [1.0, 1.0, 1.0, 0.0], ..HALL },
    // 오르골은 둥근 탑이다. 천장의 둥근 창으로 달빛이 통을 따라 내려온다.
    Hall { plan: Plan::Round { center: Vec3::new(20.0, 0.0, 0.0), radius: 20.0, sides: 16 }, sections: &[section(0.0, END, 47.0, 57.0, 1, Kind::Vault)], step: 7.8, moon: Moon::Oculus { at: Vec2::new(27.0, 9.0), radius: 9.0 }, lights: 0.0, ..HALL },
    Hall { sections: &[vault(0.0, END, 42.0, 50.0, 1)], lights: 0.0, ..HALL },
    // 종탑의 벽은 규칙이 세우고, 그 밖은 성의 지붕 위의 트인 밤이다.
    Hall { sections: &[section(0.0, END, 60.0, 70.0, 1, Kind::Open)], bare: [true; 4], moon: Moon::Open, shine: 0.55, shut: 0.0, pit: -1000.0, lights: 0.0, ..HALL },
    Hall { plan: Plan::Round { center: Vec3::ZERO, radius: 46.0, sides: 16 }, sections: &[section(0.0, END, 45.0, 60.0, 1, Kind::Ribs)], moon: Moon::Oculus { at: Vec2::new(31.5, 32.25), radius: 33.0 }, pit: -24.0, lights: 0.0, ..HALL },
];
