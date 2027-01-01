//! 너새의 지붕. 산이 두른 마을이라 벽도 천장도 없다. 셋째 방의 탑은 `roof::loft`가 모형으로 세운다.

use super::*;

pub const HALLS: [Hall; 6] = [OPEN, OPEN, LOFT, OPEN, OPEN, CROWN];

// 물러난 거리는 `models::only`가 방의 끝 너머로 남기는 폭이기도 하다.
const OPEN: Hall = Hall { sections: &[section(0.0, END, 70.0, 80.0, 1, Kind::Open)], step: 10.0, out: [30.0; 4], bare: [true; 4], moon: Moon::Open, shut: 0.0, pit: -25.0, lights: 0.0, glass: [0.0; 4], ..HALL };
// 볕은 문으로만 들고 비도 들이치지 않아 마른 나무다.
const LOFT: Hall = Hall { dim: 0.78, ..OPEN };
// 달려온 골짜기가 1.5배로 멀어져 발밑에 있으니(`roof::crown`) 구름바다도 그만큼 내려간다: (-25 - 81) * 1.5.
const CROWN: Hall = Hall { pit: -159.0, ..OPEN };

/// 당목의 종탑. 벽은 `belfry`가 모형으로 세운다.
pub const BELFRY: [Hall; 6] = [OPEN, INSIDE, INSIDE, INSIDE, OPEN, OPEN];
// 탑 속이라 볕은 틈으로만 든다.
const INSIDE: Hall = Hall { dim: 0.7, ..OPEN };

/// 우물 마당. 볕은 열린 덮개와 창으로만 든다.
pub const WELL: [Hall; 1] = [Hall { dim: 0.95, ..OPEN }];

/// 반짝의 유리홀. 앞의 다섯 방은 `glass`가 모형으로 세우고, 무대는 옛 온실의 무도회장이다.
pub const GLASS: [Hall; 6] = [MOONLIT, MOONLIT, MOONLIT, MOONLIT, MOONLIT, crystal::HALLS[8]];
// 달밤이라 온 빛이 약하다. 사람과 벽의 결이 읽힐 만큼 올린다.
// 옆방의 등은 보이지 않게 방 밖의 것은 바싹 자른다.
const MOONLIT: Hall = Hall { dim: 1.9, out: [2.0, 2.0, 30.0, 30.0], ..OPEN };

/// 그렝이의 옛 성. 벽은 `keep`이 모형으로 세운다. 마당만 하늘이 트였고, 지하실에는 두 사람의 등 말고는 빛이 거의 없다.
pub const KEEP: [Hall; 6] = [WALLED, WALLED, WALLED, WALLED, DEEP, WALLED];
/// 볕뉘의 첨탑. 벽은 `steeple`이 모형으로 세운다. 앞의 세 방은 탑 속이고 나머지는 새벽 하늘 밑이다.
pub const STEEPLE: [Hall; 5] = [TOWER, TOWER, TOWER, Hall { pit: -116.0, ..OPEN }, Hall { pit: -130.0, ..OPEN }];
// 성의 높은 데라 구름바다는 골짜기의 마을 밑에 있다(`sim::steeple::RISE`).
/// 남탑 꼭대기. 바깥은 첨탑보다 한 층 더 높고, 내려오는 길은 창으로 든 아침뿐이다.
pub const SUMMIT: [Hall; 2] = [Hall { pit: -152.0, ..OPEN }, Hall { dim: 1.5, ..TOWER }];
const TOWER: Hall = Hall { pit: -116.0, dim: 1.9, ..OPEN };
const WALLED: Hall = Hall { dim: 1.6, ..OPEN };
const DEEP: Hall = Hall { dim: 1.1, ..OPEN };
