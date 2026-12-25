//! 잠긴 성채. 닫힌 회랑을 지나면 거대한 둥근 옥좌의 방이다. 둥근 방의 `center`는 첫 무대인 앞뜰에서 잰다.

use super::*;

/// 회랑, 첨탑. 회랑의 북쪽 벽은 아치 기둥의 뒤로 물러나고, 칸은 아치의 간격을 따른다. 첨탑의 달은 뜰에 반쯤 걸치고 오르는 길을 모두 비춘다.
pub const HALLS: [Hall; 2] = [
    Hall { sections: &[section(0.0, END, 9.0, 14.0, 1, Kind::Vault)], step: 10.0, out: [0.0, 0.0, 1.2, 0.0], ..HALL },
    Hall { plan: Plan::Round { center: Vec3::new(0.0, 0.0, -40.0), radius: 92.0, sides: 24 }, sections: &[section(0.0, END, 50.0, 80.0, 1, Kind::Ribs)], step: 16.0, moon: Moon::Oculus { at: Vec2::new(36.0, -2.0), radius: 52.0 }, pit: -30.0, lights: 0.0, ..HALL },
];
