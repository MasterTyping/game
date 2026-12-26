//! 잠긴 성채. 닫힌 회랑을 지나면 거대한 둥근 옥좌의 방이다. 둥근 방의 `center`는 첫 무대인 앞뜰에서 잰다.

use super::*;

/// 만찬장의 네 칸. 북쪽의 둘째 칸은 악사의 다락으로 물러나고, 남쪽의 셋째 칸은 궁륭째 무너졌다. 금은 `throne::banquet::BAYS`와 같다.
const BANQUET: [Section; 4] = [
    section(0.0, 16.0, 14.0, 22.5, 1, Kind::Vault).narrow(7.0, 8.0),
    section(16.0, 31.0, 14.0, 22.5, 1, Kind::Vault).narrow(0.0, 8.0),
    section(31.0, 47.0, 14.0, 22.5, 1, Kind::Broken).narrow(7.0, 0.0),
    section(47.0, END, 14.0, 22.5, 1, Kind::Vault).narrow(7.0, 8.0),
];

/// 긴 만찬장, 오르간 계단, 듣는 방, 첨탑. 만찬장의 벽은 식탁 밑의 어둠까지 내려가고, 의자를 매단 사슬이 높은 궁륭에서 내려온다. 첨탑의 달은 뜰에 반쯤 걸치고 오르는 길을 모두 비춘다.
pub const HALLS: [Hall; 4] = [
    Hall { sections: &BANQUET, step: 14.0, out: [0.0, 0.0, 7.0, 8.0], pit: -16.0, lights: 20.0, ..HALL },
    // 오르간이 홀로 선 둥근 우물. 달은 뚫린 천장에서 지붕의 관을 지나 비스듬히 내려온다.
    Hall { plan: Plan::Round { center: Vec3::new(21.5, 0.0, 0.0), radius: 27.0, sides: 16 }, sections: &[section(0.0, END, 46.0, 58.0, 1, Kind::Ribs)], step: 10.0, moon: Moon::Oculus { at: Vec2::new(41.5, 20.0), radius: 14.0 }, shine: 0.55, pit: -24.0, lights: 0.0, ..HALL },
    // 듣는 방. 창을 바라보는 둥근 객석이고, 달은 창 곁의 뚫린 천장에서 물과 길에 비스듬히 든다.
    Hall { plan: Plan::Round { center: Vec3::new(21.0, 0.0, 9.0), radius: 29.0, sides: 16 }, sections: &[section(0.0, END, 18.0, 30.0, 1, Kind::Ribs)], step: 10.0, moon: Moon::Oculus { at: Vec2::new(28.0, 14.0), radius: 12.0 }, shine: 0.7, pit: -14.0, lights: 0.0, ..HALL },
    Hall { plan: Plan::Round { center: Vec3::new(0.0, 0.0, -40.0), radius: 92.0, sides: 24 }, sections: &[section(0.0, END, 50.0, 80.0, 1, Kind::Ribs)], step: 16.0, moon: Moon::Oculus { at: Vec2::new(36.0, -2.0), radius: 52.0 }, pit: -30.0, lights: 0.0, ..HALL },
];
