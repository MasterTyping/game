//! 풀이 차지한 수도원. 앞마당은 회랑, 나무 방은 참사회당, 풍차 방은 종탑이고, 새 방은 신자석과 우물이다.

use super::*;

/// 앞마당, 나무, 풀밭, 미로, 풍차, 성벽, 무대.
pub const HALLS: [Hall; 7] = [
    Hall { sections: &[section(0.0, END, 36.0, 46.0, 2, Kind::Broken)], moon: Moon::Oculus { at: Vec2::new(45.0, 0.0), radius: 9.0 }, ..HALL },
    Hall { sections: &[section(0.0, END, 55.0, 66.0, 2, Kind::Vault)], out: [8.0; 4], ..HALL },
    ramparts::MEADOW,
    ramparts::MAZE,
    Hall { sections: &[section(0.0, END, 53.0, 60.0, 1, Kind::Vault)], lights: 0.0, ..HALL },
    ramparts::WALL,
    Hall { plan: Plan::Round { center: Vec3::ZERO, radius: 58.0, sides: 16 }, sections: &[section(0.0, END, 30.0, 42.0, 1, Kind::Open)], moon: Moon::Oculus { at: Vec2::ZERO, radius: 30.0 }, shut: 0.6, lights: 0.0, ..HALL },
];

/// 층층 화단과 마른 우물.
pub const ROOMS: [Hall; 2] = [
    Hall { sections: &[section(0.0, END, 36.5, 44.5, 2, Kind::Vault)], glass: [1.0, 1.0, 1.0, 0.0], ..HALL },
    Hall { sections: &[section(0.0, END, 56.0, 64.0, 1, Kind::Vault)], ..HALL },
];
