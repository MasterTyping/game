//! 바닥이 꺼진 가장 오래된 홀. 벽은 검은 구덩이에서 솟고, 폭풍은 무너진 틈으로만 보인다.

use super::*;

const TORN: Hall = Hall { shut: 0.6, pit: -8.0, ..HALL };

/// 안뜰, 홀, 갱, 뒤집힌 방, 고리, 기억, 눈, 길, 무대.
pub const HALLS: [Hall; 9] = [
    // 북쪽 곁복도의 바닥이 꺼졌다. 동쪽 끝의 창은 `heart::ROSES`가 낸다.
    Hall { sections: &[section(0.0, END, 28.0, 37.0, 4, Kind::Broken)], out: [0.0, 0.0, 7.0, 4.0], glass: [1.0, 0.0, 1.0, 0.35], ..TORN },
    // 가운데 천장이 무너져 달빛이 네거리에 떨어진다. 빛이 비스듬해 구멍은 네거리보다 동남쪽이다.
    Hall { sections: &[section(0.0, 60.0, 20.0, 29.0, 6, Kind::Broken), section(60.0, 94.0, 20.0, 29.0, 6, Kind::Open), section(94.0, END, 20.0, 29.0, 6, Kind::Broken)], step: 9.5, moon: Moon::Oculus { at: Vec2::new(77.2, 15.6), radius: 9.0 }, lights: 40.0, glass: [0.0, 0.0, 1.0, 0.35], ..TORN },
    Hall { sections: &[section(0.0, END, 58.0, 66.0, 1, Kind::Broken)], ..TORN },
    // 구르는 방은 z ±19.5까지라 벽이 그 밖에 선다.
    Hall { sections: &[section(0.0, END, 34.0, 44.0, 2, Kind::Broken)], out: [0.0, 0.0, 14.0, 14.0], lights: 0.0, ..TORN },
    Hall { sections: &[section(0.0, 38.0, 20.0, 30.0, 6, Kind::Broken), section(38.0, 58.0, 20.0, 30.0, 6, Kind::Open), section(58.0, END, 20.0, 30.0, 6, Kind::Broken)], step: 10.0, out: [3.0, 3.0, 10.0, 10.0], moon: Moon::Oculus { at: Vec2::new(49.75, -7.9), radius: 10.0 }, ..TORN },
    Hall { sections: &[section(0.0, 70.0, 22.0, 31.0, 3, Kind::Broken), section(70.0, END, 31.0, 41.0, 3, Kind::Broken)], out: [0.0, 0.0, 0.0, 9.5], glass: [1.0, 0.0, 1.0, 0.35], ..TORN },
    // 네모난 길을 두른 둥근 탑. 달빛이 가운데로 비스듬히 내려가 나가는 문에 닿는다.
    Hall { plan: Plan::Round { center: Vec3::new(26.0, 0.0, 0.0), radius: 41.0, sides: 12 }, sections: &[section(0.0, END, 62.0, 72.0, 1, Kind::Ribs)], moon: Moon::Oculus { at: Vec2::new(46.1, 20.55), radius: 9.0 }, shine: 0.7, shut: 0.85, lights: 0.0, ..TORN },
    Hall { sections: &[section(0.0, 222.0, 18.1, 26.1, 1, Kind::Broken), section(222.0, 305.0, 26.0, 34.0, 1, Kind::Broken), section(305.0, 346.0, 18.1, 26.1, 1, Kind::Broken), section(346.0, 388.0, 18.1, 26.1, 1, Kind::Open), section(388.0, END, 18.1, 26.1, 1, Kind::Broken)], step: 14.0, out: [0.0, 0.0, 7.0, 0.0], glass: [1.0, 0.0, 1.0, 0.35], ..TORN },
    // `center`는 바람 섬에서 잰다. 네 섬의 가운데는 거기서 (29, 24)다. 달을 그대로 들이면 섬의 바닥이 하얗게 타 예고가 묻힌다.
    Hall { plan: Plan::Round { center: Vec3::new(29.0, 0.0, 24.0), radius: 66.0, sides: 16 }, step: 16.0, sections: &[section(0.0, END, 30.0, 44.0, 1, Kind::Broken)], moon: Moon::Dark, lights: 0.0, pit: -14.0, ..TORN },
];
