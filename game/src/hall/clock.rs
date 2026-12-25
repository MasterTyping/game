//! 시계탑의 속. 문루에서 톱니의 신자석과 사슬 우물을 지나 종탑까지 오른다.

use super::*;

const fn vault(from: f32, to: f32, spring: f32, crown: f32, rows: u8) -> Section {
    section(from, to, spring, crown, rows, Kind::Vault)
}

/// 추의 방은 가운데만 넓고 높다.
const PENDULUM: &[Section] = &[vault(0.0, 85.0, 26.0, 34.0, 1).narrow(10.0, 9.25), vault(85.0, 141.0, 39.0, 48.0, 2), vault(141.0, END, 26.0, 34.0, 1).narrow(10.0, 9.25)];

/// 종탑의 천장은 내려가는 비탈마다 두 번 낮아진다. 토막의 끝은 14m 칸의 금이다.
const CASCADE: &[Section] = &[
    vault(0.0, 43.0, 57.0, 67.0, 1),
    vault(43.0, 57.0, 55.0, 65.0, 1),
    vault(57.0, 99.0, 51.0, 61.0, 1),
    vault(99.0, 113.0, 43.0, 53.0, 1),
    vault(113.0, 155.0, 39.0, 49.0, 1),
    vault(155.0, 169.0, 31.0, 41.0, 1),
    vault(169.0, 211.0, 27.0, 37.0, 1),
    vault(211.0, 225.0, 19.0, 29.0, 1),
    vault(225.0, 267.0, 15.0, 25.0, 1),
    vault(267.0, END, 11.0, 20.0, 1),
];

/// 앞마당, 홀, 갱, 시계판, 추의 방, 오르골, 컨베이어, 종탑, 무대.
pub const HALLS: [Hall; 9] = [
    Hall { sections: &[vault(0.0, END, 18.0, 25.0, 2)], ..HALL },
    Hall { sections: &[section(0.0, 210.0, 12.4, 19.4, 2, Kind::Vault), section(210.0, END, 18.0, 27.0, 2, Kind::Vault)], lights: 21.0, ..HALL },
    Hall { sections: &[section(0.0, END, 56.0, 64.0, 1, Kind::Vault)], lights: 0.0, ..HALL },
    Hall { sections: &[section(0.0, END, 34.0, 42.0, 1, Kind::Vault)], lights: 0.0, ..HALL },
    Hall { sections: PENDULUM, glass: [1.0, 1.0, 1.0, 0.0], ..HALL },
    Hall { sections: &[vault(0.0, END, 46.0, 56.0, 1)], out: [6.0; 4], pit: -10.0, lights: 0.0, ..HALL },
    Hall { sections: &[vault(0.0, END, 42.0, 50.0, 1)], lights: 0.0, ..HALL },
    Hall { sections: CASCADE, step: 14.0, out: [0.0, 0.0, 2.0, 2.0], ..HALL },
    Hall { plan: Plan::Round { center: Vec3::ZERO, radius: 46.0, sides: 16 }, sections: &[section(0.0, END, 45.0, 60.0, 1, Kind::Ribs)], moon: Moon::Oculus { at: Vec2::new(31.5, 32.25), radius: 33.0 }, pit: -24.0, lights: 0.0, ..HALL },
];
