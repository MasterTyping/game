//! 너새의 지붕. 산이 두른 마을이라 벽도 천장도 없다.

use super::*;

pub const HALLS: [Hall; 2] = [OPEN; 2];

// 물러난 거리는 `models::only`가 방의 끝 너머로 남기는 폭이기도 하다.
const OPEN: Hall = Hall { sections: &[section(0.0, END, 70.0, 80.0, 1, Kind::Open)], step: 10.0, out: [30.0; 4], bare: [true; 4], moon: Moon::Open, shut: 0.0, pit: -40.0, lights: 0.0, glass: [0.0; 4], ..HALL };
