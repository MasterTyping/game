//! 바닥이 꺼진 가장 오래된 홀. 벽은 검은 구덩이에서 솟고, 폭풍은 무너진 틈으로만 보인다.

use super::*;

const TORN: Hall = Hall { shut: 0.6, pit: -8.0, ..HALL };

/// 안뜰, 홀, 갱, 뒤집힌 방, 고리, 기억, 눈, 길, 무대.
pub const HALLS: [Hall; 9] = [
    Hall { sections: &[section(0.0, END, 23.0, 31.0, 2, Kind::Broken)], ..TORN },
    Hall { sections: &[section(0.0, END, 16.0, 24.0, 2, Kind::Broken)], ..TORN },
    Hall { sections: &[section(0.0, END, 58.0, 66.0, 1, Kind::Broken)], ..TORN },
    Hall { sections: &[section(0.0, END, 32.0, 42.0, 2, Kind::Broken)], lights: 0.0, ..TORN },
    Hall { sections: &[section(0.0, END, 20.0, 30.0, 2, Kind::Broken)], out: [10.0; 4], ..TORN },
    Hall { sections: &[section(0.0, END, 17.0, 25.0, 2, Kind::Broken)], ..TORN },
    Hall { sections: &[section(0.0, END, 58.0, 68.0, 2, Kind::Broken)], out: [14.0; 4], ..TORN },
    Hall { sections: &[section(0.0, END, 18.0, 26.0, 1, Kind::Broken)], step: 14.0, ..TORN },
    Hall { plan: Plan::Round { center: Vec3::ZERO, radius: 66.0, sides: 16 }, sections: &[section(0.0, END, 30.0, 44.0, 1, Kind::Open)], moon: Moon::Oculus { at: Vec2::ZERO, radius: 40.0 }, lights: 0.0, ..TORN },
];
