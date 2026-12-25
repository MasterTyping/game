//! 물에 잠긴 왕실 예배당. 방의 번호는 지나는 차례가 아니라 놓인 자리의 차례다.

use super::*;

/// 장미, 비, 지하 온실, 달, 유리 갱, 커튼, 폭포, 앞마당, 무도회장.
pub const HALLS: [Hall; 9] = [
    Hall { sections: &[section(0.0, END, 34.0, 40.0, 2, Kind::Vault)], moon: Moon::East, ..HALL },
    Hall { sections: &[section(0.0, END, 10.0, 15.0, 2, Kind::Vault)], ..HALL },
    // 이미 삼각형이 가득해 껍데기를 두르지 않는다.
    Hall { sections: &[section(0.0, END, 20.0, 28.0, 1, Kind::Open)], bare: [true; 4], moon: Moon::Dark, lights: 0.0, ..HALL },
    Hall { sections: &[section(0.0, END, 18.0, 26.0, 3, Kind::Vault)], ..HALL },
    Hall { sections: &[section(0.0, END, 54.0, 60.0, 1, Kind::Vault)], ..HALL },
    Hall { sections: &[section(0.0, 128.0, 26.0, 34.0, 2, Kind::Vault), section(128.0, END, 34.0, 42.0, 2, Kind::Vault)], ..HALL },
    Hall { plan: Plan::Deep, sections: &[section(0.0, END, 42.0, 50.0, 1, Kind::Vault)], moon: Moon::East, ..HALL },
    Hall { sections: &[section(0.0, END, 19.0, 26.0, 2, Kind::Vault)], ..HALL },
    Hall { sections: &[section(0.0, END, 16.0, 26.0, 2, Kind::Open)], bare: [true; 4], moon: Moon::Dark, lights: 0.0, ..HALL },
];
