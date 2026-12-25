//! 정원의 무너진 쪽: 지붕이 반쯤 내려앉은 풀밭, 지하 서고인 미로, 성벽의 긴 회랑.

use super::*;

// 삼각형이 한도에 찬 방은 보이지 않는 쪽의 창부터 뺀다.
pub const MEADOW: Hall = Hall { sections: &[section(0.0, 110.0, 25.0, 34.0, 2, Kind::Broken), section(110.0, 250.0, 25.0, 34.0, 2, Kind::Open), section(250.0, END, 42.0, 52.0, 2, Kind::Broken)], step: 17.8, bare: [false, false, false, true], shut: 0.6, lights: 0.0, glass: [0.0, 0.0, 1.0, 0.0], ..HALL };
pub const MAZE: Hall = Hall { sections: &[section(0.0, END, 20.0, 28.0, 3, Kind::Vault)], moon: Moon::Dark, ..HALL };
pub const WALL: Hall = Hall { sections: &[section(0.0, 184.0, 14.0, 22.0, 2, Kind::Broken), section(184.0, 367.0, 25.0, 35.0, 2, Kind::Broken), section(367.0, END, 50.0, 60.0, 2, Kind::Broken)], step: 14.0, shut: 0.6, glass: [1.0, 1.0, 1.0, 0.0], ..HALL };
