//! 물에 잠긴 왕실 예배당. 방의 번호는 지나는 차례가 아니라 놓인 자리의 차례다.

use super::*;

/// 장미, 비, 지하 묘실, 달, 유리 갱, 커튼, 폭포, 앞마당, 무도회장.
pub const HALLS: [Hall; 9] = [
    // 낮은 문간을 지나면 천장이 솟는다. 동쪽 끝에는 창 대신 큰 장미창을 건다(`crystal::decor`). 화면의 눈이 그 벽까지 물러나므로 낮은 진짜 벽의 뒤에 세운다.
    Hall { sections: &[section(0.0, 22.0, 20.0, 28.0, 2, Kind::Vault), section(22.0, 112.0, 37.0, 43.0, 2, Kind::Broken), section(112.0, END, 56.0, 63.0, 2, Kind::Broken)], over: [false, true, false, false], glass: [1.0, 0.0, 1.0, 1.0], shine: 1.5, pit: -12.0, ..HALL },
    // 천장이 무너져 비가 들이친다. 물길을 따라 천장도 한 번 내려간다.
    Hall { sections: &[section(0.0, 99.0, 45.0, 53.0, 2, Kind::Broken), section(99.0, END, 45.0, 52.0, 2, Kind::Broken)], pit: -12.0, ..HALL },
    // 위의 갱은 좁고 밑의 호수는 넓어, 남쪽 벽은 호수의 벽 뒤로 물리고, 그 틈은 서쪽 벽이 막는다. 호수 위의 천장은 `whale::decor`가 얹는다.
    Hall { sections: &[section(0.0, 81.0, 66.5, 73.0, 1, Kind::Vault), section(81.0, END, 38.0, 44.0, 1, Kind::Vault)], out: [0.0, 0.0, 0.0, 9.0], bare: [false, true, true, false], over: [true, false, false, true], glass: [0.0, 1.0, 1.0, 1.0], moon: Moon::Dark, lights: 0.0, pit: -11.0, ..HALL },
    // 둥근 방. 무너진 천장의 구멍이 가운데의 거울 바로 위에 뚫려 있다.
    Hall { plan: Plan::Round { center: Vec3::new(28.0, 0.0, 0.0), radius: 17.8, sides: 16 }, sections: &[section(0.0, END, 15.0, 24.0, 1, Kind::Broken)], moon: Moon::Oculus { at: Vec2::new(28.0, 0.0), radius: 7.5 }, lights: 0.0, ..HALL },
    // 벽머리(50)에 선 사람의 자리까지 비운다.
    Hall { sections: &[section(0.0, END, 54.0, 60.0, 1, Kind::Vault)], lights: 0.0, ..HALL },
    Hall { sections: &[section(0.0, 128.0, 26.0, 34.0, 3, Kind::Vault), section(128.0, END, 34.0, 42.0, 3, Kind::Vault)], glass: [0.0, 1.0, 1.0, 0.35], ..HALL },
    // 물을 따라 천장도 내려간다. 남쪽 끝의 창이 길의 끝이다.
    Hall { plan: Plan::Deep, sections: &[section(0.0, 56.0, 42.0, 50.0, 1, Kind::Vault), section(56.0, 98.0, 32.0, 40.0, 1, Kind::Vault), section(98.0, END, 21.0, 29.0, 1, Kind::Vault)], moon: Moon::East, glass: [1.0; 4], ..HALL },
    Hall { sections: &[section(0.0, 38.0, 14.0, 20.0, 1, Kind::Vault), section(38.0, END, 19.0, 26.0, 1, Kind::Vault)], ..HALL },
    // 천장은 `ballroom::decor`가 제 창의 간격에 맞춰 얹는다.
    Hall { sections: &[section(0.0, END, 16.0, 21.0, 1, Kind::Open)], bare: [true; 4], lights: 0.0, ..HALL },
];
