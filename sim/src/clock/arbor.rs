//! 앞뒤로 도는 태엽 축. 1P의 태엽은 앞으로 감고 2P의 태엽은 두 배로 빨리 풀며, 둘을 함께 조이면 멎는다.
//! 조인 채 버티다 놓으면 모인 힘이 망치를 친다. 태엽 탑의 방마다 축 하나가 제 장치를 돌린다.

use glam::Vec3;

use crate::{Input, World};

/// 이만큼 함께 조여야 망치가 끝까지 젖혀진다.
pub const COCKED: u32 = 45;
/// 푸는 태엽은 감는 태엽보다 이만큼 빠르다.
const BACK: f32 = 2.0;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum Turn {
    #[default]
    Still,
    /// 이번 틱에 축이 갈 만큼. 앞이 양수다.
    By(f32),
    /// 망치를 쳤다.
    Strike,
}

#[derive(Clone, Default, Debug)]
pub struct Arbor {
    /// 지금 조이고 있는 태엽. 1P의 것과 2P의 것이다.
    pub keys: [bool; 2],
    /// 혼자일 때 손을 떼도 조여 있게 걸어 둔 짝의 태엽.
    pub latch: Option<usize>,
    /// 둘을 함께 조인 틱. `COCKED`에서 멈춘다.
    pub taut: u32,
    /// 상자 안에서 짝의 버튼을 놓고 있었는지. 막 들어선 사람은 다 쥐고 있는 것으로 치므로 놓았다 눌러야 듣는다.
    open: [bool; 2],
}

impl Arbor {
    /// 한 틱의 버튼을 읽는다. `held`는 놋쇠 상자 안에 있는 사람만 있고, `ticks`는 처음부터 끝까지 감는 데 걸리는 틱이다.
    pub(crate) fn read(&mut self, held: [Option<Input>; 2], solo: bool, ticks: u32) -> Turn {
        // 짝이 들어오면 제 태엽은 제가 잡는다. 상자를 나가면 걸쇠도 풀린다.
        self.latch = self.latch.filter(|&n| solo && held[1 - n].is_some());
        for i in 0..2 {
            let other = held[i].is_some_and(|h| h.other);
            if other && self.open[i] && solo {
                self.latch = if self.latch.is_some() { None } else { Some(1 - i) };
            }
            self.open[i] = held[i].is_some_and(|h| !h.other);
        }
        self.keys = std::array::from_fn(|i| held[i].is_some_and(|h| h.spell) || self.latch == Some(i));
        match self.keys {
            [true, true] => {
                self.taut = (self.taut + 1).min(COCKED);
                Turn::Still
            }
            _ if std::mem::take(&mut self.taut) == COCKED => {
                self.latch = None;
                Turn::Strike
            }
            [true, false] => Turn::By(1.0 / ticks as f32),
            [false, true] => Turn::By(-BACK / ticks as f32),
            _ => Turn::Still,
        }
    }
}

/// 상자 안에서 저마다 조이는 것. 방울에 든 사람의 손은 닿지 않는다.
pub(super) fn hands(w: &World, [low, high]: [Vec3; 2]) -> [Option<Input>; 2] {
    std::array::from_fn(|i| w.players[i].as_ref().filter(|p| p.active() && p.pos.cmpge(low).all() && p.pos.cmple(high).all()).map(|p| p.held))
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: Input = Input::IDLE;
    const SPELL: Input = Input { spell: true, ..Input::IDLE };
    const OTHER: Input = Input { other: true, ..Input::IDLE };

    #[test]
    fn two_keys_wind_unwind_hold_and_strike() {
        let mut a = Arbor::default();
        assert_eq!(a.read([Some(SPELL), Some(NONE)], false, 100), Turn::By(0.01));
        assert_eq!(a.read([Some(NONE), Some(SPELL)], false, 100), Turn::By(-0.02));
        // 덜 젖힌 망치는 치지 않는다.
        for (long, end) in [(COCKED - 1, Turn::By(0.01)), (COCKED, Turn::Strike), (COCKED * 3, Turn::Strike)] {
            (0..long).for_each(|_| assert_eq!(a.read([Some(SPELL); 2], false, 100), Turn::Still));
            assert_eq!(a.read([Some(SPELL), Some(NONE)], false, 100), end);
            assert_eq!(a.read([Some(NONE); 2], false, 100), Turn::Still);
        }
        // 둘일 때는 짝의 태엽을 걸 수 없고, 혼자라도 들어설 때부터 쥐고 있던 버튼은 듣지 않는다.
        assert_eq!(Arbor::default().read([Some(OTHER), None], true, 100), Turn::Still);
        assert_eq!(a.read([Some(OTHER), Some(NONE)], false, 100), Turn::Still);
    }

    #[test]
    fn one_player_latches_the_partners_key() {
        for i in 0..2 {
            let hands = |input: Input| { let mut h = [None; 2]; h[i] = Some(input); h };
            let own = if i == 0 { 0.01 } else { -0.02 };
            let mate = if i == 0 { -0.02 } else { 0.01 };
            let mut a = Arbor::default();
            a.read(hands(NONE), true, 100);
            // 누르고 있어도 한 번만 걸린다.
            (0..9).for_each(|_| assert_eq!(a.read(hands(OTHER), true, 100), Turn::By(mate)));
            assert_eq!(a.read(hands(NONE), true, 100), Turn::By(mate));
            (0..COCKED).for_each(|_| assert_eq!(a.read(hands(SPELL), true, 100), Turn::Still));
            // 치고 나면 걸쇠도 풀려 축이 멋대로 돌지 않는다.
            assert_eq!(a.read(hands(NONE), true, 100), Turn::Strike);
            assert_eq!(a.read(hands(NONE), true, 100), Turn::Still);
            assert_eq!(a.read(hands(SPELL), true, 100), Turn::By(own));
            // 짝이 돌아오거나 상자를 나가면 풀린다.
            for gone in [false, true] {
                a.read(hands(NONE), true, 100);
                a.read(hands(OTHER), true, 100);
                assert!(a.latch.is_some());
                a.read(if gone { [None; 2] } else { hands(OTHER) }, gone, 100);
                assert!(a.latch.is_none());
            }
        }
    }
}
