//! 바닥이 꺼진 가장 오래된 홀. 벽은 검은 구덩이에서 솟고, 폭풍은 무너진 틈으로만 보인다.

use super::*;

const TORN: Hall = Hall { shut: 0.6, pit: -8.0, ..HALL };

/// 안뜰, 홀, 갱, 뒤집힌 방, 고리, 기억, 눈, 길, 무대.
pub const HALLS: [Hall; 9] = [
    Hall { sections: &[section(0.0, END, 23.0, 31.0, 2, Kind::Broken)], out: [0.0, 0.0, 7.0, 4.0], ..TORN },
    Hall { sections: &[section(0.0, END, 16.0, 24.0, 2, Kind::Broken)], ..TORN },
    Hall { sections: &[section(0.0, END, 58.0, 66.0, 1, Kind::Broken)], ..TORN },
    Hall { sections: &[section(0.0, END, 34.0, 44.0, 2, Kind::Broken)], out: [0.0, 0.0, 14.0, 14.0], lights: 0.0, ..TORN },
    Hall { sections: &[section(0.0, END, 20.0, 30.0, 2, Kind::Broken)], out: [10.0; 4], ..TORN },
    Hall { sections: &[section(0.0, END, 17.0, 25.0, 2, Kind::Broken)], out: [0.0, 0.0, 0.0, 9.5], ..TORN },
    Hall { sections: &[section(0.0, END, 58.0, 68.0, 2, Kind::Broken)], out: [14.0; 4], ..TORN },
    Hall { sections: &[section(0.0, END, 18.1, 26.1, 1, Kind::Broken)], step: 14.0, ..TORN },
    // `center`는 바람 섬에서 잰다. 네 섬의 가운데는 거기서 (29, 24)다.
    Hall { plan: Plan::Round { center: Vec3::new(29.0, 0.0, 24.0), radius: 66.0, sides: 16 }, sections: &[section(0.0, END, 30.0, 44.0, 1, Kind::Open)], moon: Moon::Oculus { at: Vec2::new(29.0, 24.0), radius: 40.0 }, lights: 0.0, ..TORN },
];
