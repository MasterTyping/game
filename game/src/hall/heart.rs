//! 바닥이 꺼진 가장 오래된 홀. 벽은 검은 구덩이에서 솟고, 폭풍은 무너진 틈으로만 보인다.

use super::*;

const TORN: Hall = Hall { shut: 0.6, pit: -8.0, ..HALL };

/// 안뜰, 홀, 갱, 뒤집힌 방, 고리, 기억, 눈, 길, 무대.
pub const HALLS: [Hall; 9] = [
    // 북쪽 곁복도의 바닥이 꺼졌다. 동쪽 끝의 창은 `heart::ROSES`가 낸다. 매달린 방이 구르는 동쪽은 더 높고 깊다.
    Hall { pit: -16.0, sections: &[section(0.0, 70.0, 28.0, 37.0, 4, Kind::Broken), section(70.0, END, 35.0, 46.0, 4, Kind::Broken)], out: [0.0, 0.0, 7.0, 4.0], glass: [1.0, 0.0, 1.0, 0.35], ..TORN },
    // 가운데 천장이 무너져 달빛이 네거리에 떨어진다. 빛이 비스듬해 구멍은 네거리보다 동남쪽이다.
    Hall { pit: -22.0, sections: &[section(0.0, 47.0, 27.0, 36.0, 5, Kind::Broken), section(47.0, 78.0, 30.0, 41.0, 5, Kind::Open), section(78.0, END, 27.0, 36.0, 5, Kind::Broken)], step: 9.5, moon: Moon::Oculus { at: Vec2::new(77.2, 15.6), radius: 9.0 }, out: [0.0, 0.0, 0.0, 8.0], lights: 0.0, glass: [0.0, 0.0, 1.0, 0.35], ..TORN },
    // 저택 한 토막이 도는 갱. 카메라가 27m 남쪽에 서므로 양 끝의 벽을 그만큼 잇고, 뒤의 창은 맨 위만 밝혀 도는 방이 앞서 보인다.
    Hall { pit: -22.0, sections: &[section(0.0, END, 58.0, 66.0, 1, Kind::Broken)], out: [0.0, 0.0, 0.0, 26.0], glass: [0.35; 4], lights: 0.0, ..TORN },
    // 구르는 방은 z ±19.5까지라 벽이 그 밖에 선다. 아랫길의 밑은 깊은 구덩이다.
    Hall { pit: -22.0, sections: &[section(0.0, END, 34.0, 44.0, 2, Kind::Broken)], out: [0.0, 0.0, 14.0, 14.0], lights: 0.0, ..TORN },
    // 우물을 두른 둥근 탑. 달빛이 가운데 매달린 종을 스쳐 서쪽 길에 떨어진다.
    Hall { plan: Plan::Round { center: Vec3::new(34.0, 0.0, 0.0), radius: 42.0, sides: 14 }, sections: &[section(0.0, END, 32.0, 44.0, 1, Kind::Ribs)], moon: Moon::Oculus { at: Vec2::new(44.0, 10.0), radius: 9.0 }, pit: -22.0, lights: 0.0, ..TORN },
    // 거인의 서재. 벽이 멀고 높아 모형 속의 사람이 작아 보인다. 책상은 바닥보다 9m 낮다.
    Hall { pit: -22.0, sections: &[section(0.0, END, 40.0, 52.0, 1, Kind::Broken)], out: [0.0, 0.0, 38.0, 14.0], glass: [0.6; 4], lights: 0.0, ..TORN },
    // 매달린 예배당 여섯을 두른 둥근 탑. 맨 위의 예배당이 갈비 밑에서 돈다. 달빛이 가운데로 비스듬히 내려가 나가는 문에 닿는다.
    Hall { plan: Plan::Round { center: Vec3::new(26.0, 0.0, 0.0), radius: 41.0, sides: 12 }, sections: &[section(0.0, END, 73.0, 84.0, 1, Kind::Ribs)], moon: Moon::Oculus { at: Vec2::new(46.1, 20.55), radius: 9.0 }, shine: 0.7, shut: 0.85, lights: 0.0, ..TORN },
// 굽이치며 내려와, 구르는 탑 셋을 지나고, 통째로 구르는 본당에서 하늘이 열린다. 마지막 길의 위는 비어 있다.
    Hall { pit: -24.0, sections: &[section(0.0, 103.0, 38.0, 50.0, 1, Kind::Broken), section(103.0, 191.0, 24.0, 34.0, 1, Kind::Ribs), section(191.0, 306.0, 28.0, 38.0, 1, Kind::Broken), section(306.0, 392.0, 32.0, 42.0, 1, Kind::Ribs), section(392.0, END, 24.0, 34.0, 1, Kind::Open)], step: 14.0, out: [0.0, 0.0, 11.0, 11.0], glass: [1.0, 0.0, 1.0, 1.0], ..TORN },
    // `center`는 바람 섬에서 잰다. 네 섬의 가운데는 거기서 (29, 24)다. 달을 그대로 들이면 섬의 바닥이 하얗게 타 예고가 묻힌다.
    Hall { plan: Plan::Round { center: Vec3::new(29.0, 0.0, 24.0), radius: 66.0, sides: 16 }, step: 16.0, sections: &[section(0.0, END, 30.0, 44.0, 1, Kind::Broken)], moon: Moon::Dark, lights: 0.0, pit: -14.0, ..TORN },
];
