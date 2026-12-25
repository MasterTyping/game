//! 시계탑의 속. 문루에서 톱니의 신자석과 사슬 우물을 지나 종탑까지 오른다.

use super::*;

/// 종탑의 천장은 내려가는 경사를 따라 층층이 낮아진다.
/// 앞마당, 홀, 갱, 시계판, 추의 방, 오르골, 컨베이어, 종탑, 무대.
pub const HALLS: [Hall; 9] = [
    Hall { sections: &[section(0.0, END, 14.0, 20.0, 2, Kind::Vault)], ..HALL },
    Hall { sections: &[section(0.0, 210.0, 12.4, 19.4, 2, Kind::Vault), section(210.0, END, 18.0, 27.0, 2, Kind::Vault)], lights: 21.0, ..HALL },
    Hall { sections: &[section(0.0, END, 56.0, 64.0, 1, Kind::Vault)], lights: 0.0, ..HALL },
    Hall { sections: &[section(0.0, END, 34.0, 42.0, 1, Kind::Vault)], lights: 0.0, ..HALL },
    Hall { sections: &[section(0.0, 84.0, 26.0, 34.0, 2, Kind::Vault), section(84.0, 148.0, 39.0, 48.0, 2, Kind::Vault), section(148.0, END, 26.0, 34.0, 2, Kind::Vault)], glass: [1.0, 1.0, 1.0, 0.0], ..HALL },
    Hall { sections: &[section(0.0, END, 46.0, 56.0, 1, Kind::Vault)], out: [6.0; 4], ..HALL },
    Hall { sections: &[section(0.0, END, 42.0, 50.0, 1, Kind::Vault)], ..HALL },
    Hall { sections: &[section(0.0, 42.0, 59.0, 67.0, 2, Kind::Vault), section(42.0, 98.0, 53.0, 61.0, 2, Kind::Vault), section(98.0, 154.0, 41.0, 49.0, 2, Kind::Vault), section(154.0, 210.0, 29.0, 37.0, 2, Kind::Vault), section(210.0, 266.0, 17.0, 25.0, 2, Kind::Vault), section(266.0, END, 11.0, 18.0, 2, Kind::Vault)], glass: [1.0, 1.0, 1.0, 0.0], ..HALL },
    Hall { plan: Plan::Round { center: Vec3::ZERO, radius: 46.0, sides: 16 }, sections: &[section(0.0, END, 45.0, 60.0, 1, Kind::Ribs)], moon: Moon::Oculus { at: Vec2::ZERO, radius: 24.0 }, lights: 0.0, ..HALL },
];
