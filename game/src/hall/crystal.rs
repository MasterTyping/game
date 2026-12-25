//! 물에 잠긴 왕실 예배당. 방의 번호는 지나는 차례가 아니라 놓인 자리의 차례다.

use super::*;

/// 장미, 비, 지하 묘실, 달, 유리 갱, 커튼, 폭포, 앞마당, 무도회장.
pub const HALLS: [Hall; 9] = [
    // 낮은 문간을 지나면 천장이 솟는다.
    Hall { sections: &[section(0.0, 22.0, 20.0, 28.0, 2, Kind::Vault), section(22.0, END, 37.0, 43.0, 2, Kind::Vault)], moon: Moon::East, ..HALL },
    // 진짜 벽이 12m라 홍예는 그 바로 위에서 시작한다. 공을 탄 화면은 8m까지 오른다.
    Hall { sections: &[section(0.0, END, 13.0, 19.5, 2, Kind::Vault)], ..HALL },
    // 껍데기는 없고 호수 위의 천장은 `whale::decor`가 얹는다. 높이는 어둠이 시작하는 자리라 맨 위층(36)보다 높다.
    Hall { sections: &[section(0.0, END, 42.0, 50.0, 1, Kind::Open)], bare: [true; 4], moon: Moon::Dark, lights: 0.0, ..HALL },
    // 무너진 둥근 구멍으로 든 달빛이 미로의 가운데에 고인다.
    Hall { sections: &[section(0.0, END, 18.0, 26.0, 3, Kind::Broken)], moon: Moon::Oculus { at: Vec2::new(41.6, 14.0), radius: 24.0 }, ..HALL },
    // 벽머리(50)에 선 사람의 자리까지 비운다.
    Hall { sections: &[section(0.0, END, 54.0, 60.0, 1, Kind::Vault)], lights: 0.0, ..HALL },
    Hall { sections: &[section(0.0, 128.0, 26.0, 34.0, 3, Kind::Vault), section(128.0, END, 34.0, 42.0, 3, Kind::Vault)], ..HALL },
    // 물을 따라 천장도 내려간다. 남쪽 끝의 창이 길의 끝이다.
    Hall { plan: Plan::Deep, sections: &[section(0.0, 56.0, 42.0, 50.0, 1, Kind::Vault), section(56.0, 98.0, 32.0, 40.0, 1, Kind::Vault), section(98.0, END, 21.0, 29.0, 1, Kind::Vault)], moon: Moon::East, glass: [1.0; 4], ..HALL },
    Hall { sections: &[section(0.0, 38.0, 14.0, 20.0, 1, Kind::Vault), section(38.0, END, 19.0, 26.0, 1, Kind::Vault)], ..HALL },
    // 천장은 `ballroom::decor`가 제 창의 간격에 맞춰 얹는다.
    Hall { sections: &[section(0.0, END, 16.0, 21.0, 1, Kind::Open)], bare: [true; 4], moon: Moon::Dark, lights: 0.0, ..HALL },
];
