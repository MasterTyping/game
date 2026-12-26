//! 큰 홀의 소품. 놓는 법은 정원과 같고 무리만 다르다.

use super::Spots;
use super::garden::{self, Piece};
use crate::render::Instance;
use crate::shapes::Shape::*;

// 벽 밑의 무리. 높이는 GLB에서 잰 것이다.
const GUARD: &[Piece] = &[(HoodedStatue, 0.0, 0.55, 1.05, 2.53), (Rubble, 1.1, 0.7, 0.8, 0.2)];
const SHRINE: &[Piece] = &[(KnightBust, 0.0, 0.5, 1.0, 2.2), (Candles, 0.8, 0.5, 1.0, 0.37), (Candles, -0.75, 0.6, 0.8, 0.37), (Rubble, -1.3, 0.7, 0.9, 0.2)];
const ARCHIVE: &[Piece] = &[(Bookcase, 0.0, 0.05, 0.85, 4.07), (BookStacks, 1.9, 0.5, 0.9, 1.3), (Candles, -1.6, 0.5, 1.0, 0.37)];
const STORE: &[Piece] = &[(Barrels, 0.0, 0.5, 1.0, 1.8), (Sacks, 1.7, 0.6, 0.9, 1.4), (CrateStack, -1.9, 0.05, 0.9, 1.74)];
const WRECK: &[Piece] = &[(FallenChandelier, 0.0, 0.95, 0.9, 0.84), (CrackedPillar, 1.8, 0.55, 0.85, 3.13), (Rubble, -1.2, 0.7, 1.0, 0.2)];

pub fn dress(out: &mut Vec<Instance>, spots: &Spots) {
    // 꼭대기로 가는 계단의 발치는 벽과의 사이로 돌아 드는 길이라 비운다.
    let mut spots = spots.clone();
    spots.feet.retain(|s| !((94.0..102.5).contains(&s.at.x) && (s.at.y - 24.0).abs() < 0.5));
    garden::dress(out, &spots, &[GUARD, SHRINE, STORE, GUARD, ARCHIVE, WRECK], false);
}
