//! 풀이 차지한 수도원. 앞마당은 회랑, 나무 방은 참사회당, 풍차 방은 종탑이고, 새 방은 신자석과 우물이다.

use super::*;

/// 앞마당, 나무, 풀밭, 엉겅퀴밭, 풍차, 성벽, 무대.
pub const HALLS: [Hall; 7] = [
    // 달은 남쪽 높은 데로 들어 안뜰 가운데에 내린다. 북쪽 벽은 안내판 뒤로 물린다.
    Hall { sections: &[section(0.0, END, 36.0, 46.0, 2, Kind::Broken)], step: 9.4, out: [8.0, 8.0, 4.6, 0.0], over: [false, false, true, false], moon: Moon::Oculus { at: Vec2::new(72.2, 30.7), radius: 14.0 }, shine: 0.8, lights: 0.0, glass: [0.0, 0.0, 1.0, 0.35], ..HALL },
    // 천장은 꼭대기 단에 선 사람의 눈보다 높아, 늘어진 이맛돌이 화면을 가리지 않는다.
    Hall { sections: &[section(0.0, END, 66.0, 75.0, 3, Kind::Vault)], step: 9.2, out: [8.0; 4], lights: 0.0, ..HALL },
    ramparts::MEADOW,
    ramparts::MAZE,
    // 풍차는 밤하늘에 홀로 선 탑이라 두르는 벽이 없다. 뒷벽의 창과 빠진 지붕널 사이로 하늘이 보인다.
    Hall { sections: &[section(0.0, END, 53.0, 60.0, 1, Kind::Open)], bare: [true; 4], moon: Moon::Open, shine: 0.55, shut: 0.0, pit: -14.0, lights: 0.0, glass: [0.0; 4], ..HALL },
    ramparts::WALL,
    Hall { plan: Plan::Round { center: Vec3::ZERO, radius: 58.0, sides: 16 }, sections: &[section(0.0, END, 30.0, 42.0, 1, Kind::Broken)], moon: Moon::Oculus { at: Vec2::new(22.0, 22.6), radius: 27.0 }, shine: 0.6, shut: 0.6, pit: -10.0, lights: 0.0, ..HALL },
];

/// 층층 화단과 마른 우물. 화단의 앞은 천장이 뚫린 둥근 극장이라 북쪽 벽을 객석 너머로 멀리 물리고 밑을 깊이 판다.
pub const ROOMS: [Hall; 2] = [
    Hall { sections: &[section(0.0, 14.0, 36.5, 44.5, 2, Kind::Vault).narrow(44.9, 0.0), section(14.0, 72.0, 36.5, 44.5, 2, Kind::Broken).narrow(31.0, -14.0), section(72.0, 84.0, 36.5, 44.5, 2, Kind::Vault).narrow(44.9, -14.0), section(84.0, END, 56.0, 68.0, 3, Kind::Broken).narrow(0.0, -14.0)], step: 14.0, pit: -15.0, lights: 56.0, glass: [1.0, 0.0, 1.0, 0.0], ..HALL },
    Hall { sections: &[section(0.0, END, 58.0, 64.0, 1, Kind::Broken)], out: [6.0, 6.0, 6.0, 0.0], over: [false, false, false, true], glass: [0.0; 4], lights: 0.0, ..HALL },
];
