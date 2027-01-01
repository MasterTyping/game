//! 앞뒤로 도는 태엽 축. 1P의 태엽은 앞으로 감고 2P의 태엽은 두 배로 빨리 풀며, 둘을 함께 조이면 멎는다.
//! 조인 채 버티다 놓으면 모인 힘이 망치를 친다. 태엽 탑의 방마다 축 하나가 제 장치를 돌린다.
//! 혼자면 태엽도 하나다. 쥐면 감기고, 놓으면 방마다 정한 만큼 저절로 풀리고, 칠 것 앞에서는 그 하나로 망치를 젖힌다.

use glam::Vec3;

use crate::{Input, World};

/// 이만큼 함께 조여야 망치가 끝까지 젖혀진다.
pub const COCKED: u32 = 45;
/// 푸는 태엽은 감는 태엽보다 이만큼 빠르다.
pub(super) const BACK: f32 = 2.0;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum Turn {
    #[default]
    Still,
    /// 이번 틱에 축이 갈 만큼. 앞이 양수다.
    By(f32),
    /// 망치를 쳤다.
    Strike,
}

/// 한 사람이 태엽 하나로 다 할 때의 규칙.
#[derive(Clone, Copy, Debug)]
pub struct Lone {
    /// 손을 놓으면 감는 빠르기의 몇 배로 저절로 도는지. 음수면 풀리고 0이면 그대로 있다.
    pub slack: f32,
    /// 지금 쥐면 축을 붙들고 망치를 젖힌다.
    pub cock: bool,
}

#[derive(Clone, Default, Debug)]
pub struct Arbor {
    /// 지금 조이고 있는 태엽. 1P의 것과 2P의 것이다.
    pub keys: [bool; 2],
    /// 둘을 함께 조인 틱. `COCKED`에서 멈춘다.
    pub taut: u32,
}

impl Arbor {
    /// 한 틱의 버튼을 읽는다. `held`는 놋쇠 상자 안에 있는 사람만 있고, `ticks`는 처음부터 끝까지 감는 데 걸리는 틱이다.
    pub(crate) fn read(&mut self, held: [Option<Input>; 2], lone: Option<Lone>, ticks: u32) -> Turn {
        let by = |pace: f32| Turn::By(pace / ticks as f32);
        if let Some(Lone { slack, cock }) = lone {
            // 방울에 들었거나 나갔으면 축은 그 자리에서 기다린다.
            let Some(i) = held.iter().position(Option::is_some) else {
                *self = Self::default();
                return Turn::Still;
            };
            let on = held[i].is_some_and(|h| h.spell);
            self.keys = std::array::from_fn(|n| on && (cock || n == i));
            return match on {
                true if cock => {
                    self.taut = (self.taut + 1).min(COCKED);
                    Turn::Still
                }
                true => {
                    self.taut = 0;
                    by(1.0)
                }
                false if std::mem::take(&mut self.taut) == COCKED => Turn::Strike,
                false if slack == 0.0 => Turn::Still,
                false => by(slack),
            };
        }
        self.keys = held.map(|h| h.is_some_and(|h| h.spell));
        match self.keys {
            [true, true] => {
                self.taut = (self.taut + 1).min(COCKED);
                Turn::Still
            }
            _ if std::mem::take(&mut self.taut) == COCKED => Turn::Strike,
            [true, false] => by(1.0),
            [false, true] => by(-BACK),
            _ => Turn::Still,
        }
    }
}

fn inside(p: Vec3, [low, high]: [Vec3; 2]) -> bool {
    p.cmpge(low).all() && p.cmple(high).all()
}

/// 상자 안에서 저마다 조이는 것. 방울에 든 사람과 오래 쉬는 사람의 손은 닿지 않는다.
pub(crate) fn hands(w: &World, area: [Vec3; 2]) -> [Option<Input>; 2] {
    std::array::from_fn(|i| w.players[i].as_ref().filter(|p| p.active() && !w.absent(i) && inside(p.pos, area)).map(|p| p.held))
}

/// 상자 안에 한 사람뿐인지. 방울에 든 짝은 곧 돌아오므로 함께 있는 것으로 친다.
pub(crate) fn alone(w: &World, area: [Vec3; 2]) -> bool {
    (0..2).any(|i| w.absent(i) || !w.players[i].as_ref().is_some_and(|p| inside(p.pos, area)))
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
        assert_eq!(a.read([Some(SPELL), Some(NONE)], None, 100), Turn::By(0.01));
        assert_eq!(a.read([Some(NONE), Some(SPELL)], None, 100), Turn::By(-0.02));
        // 덜 젖힌 망치는 치지 않는다.
        for (long, end) in [(COCKED - 1, Turn::By(0.01)), (COCKED, Turn::Strike), (COCKED * 3, Turn::Strike)] {
            (0..long).for_each(|_| assert_eq!(a.read([Some(SPELL); 2], None, 100), Turn::Still));
            assert_eq!(a.read([Some(SPELL), Some(NONE)], None, 100), end);
            assert_eq!(a.read([Some(NONE); 2], None, 100), Turn::Still);
        }
        // 짝의 버튼은 태엽을 쥐지 못한다.
        assert_eq!(a.read([Some(OTHER), Some(NONE)], None, 100), Turn::Still);
    }

    /// 혼자면 하나로 감고 풀고 붙들고 친다. 짝의 버튼은 혼자여도 듣지 않는다.
    #[test]
    fn one_key_winds_lets_go_and_strikes() {
        for i in 0..2 {
            let hands = |input: Input| { let mut h = [None; 2]; h[i] = Some(input); h };
            let lone = |slack: f32, cock: bool| Some(Lone { slack, cock });
            let mut a = Arbor::default();
            assert_eq!(a.read(hands(SPELL), lone(-BACK, false), 100), Turn::By(0.01));
            assert_eq!(a.keys, [i == 0, i == 1]);
            for input in [NONE, OTHER] {
                assert_eq!(a.read(hands(input), lone(-BACK, false), 100), Turn::By(-0.02));
                assert_eq!(a.read(hands(input), lone(0.0, true), 100), Turn::Still);
                assert_eq!(a.keys, [false; 2]);
            }
            for (long, end) in [(COCKED - 1, Turn::By(-0.02)), (COCKED, Turn::Strike), (COCKED * 3, Turn::Strike)] {
                (0..long).for_each(|_| assert_eq!(a.read(hands(SPELL), lone(-BACK, true), 100), Turn::Still));
                assert_eq!(a.keys, [true; 2]);
                assert_eq!(a.read(hands(NONE), lone(-BACK, true), 100), end);
                assert_eq!(a.read(hands(NONE), lone(-BACK, true), 100), Turn::By(-0.02));
            }
            // 칠 것이 사라졌거나 방울에 들었으면 젖힌 망치도 풀린다.
            for (gone, cock) in [(hands(SPELL), false), ([None; 2], true)] {
                (0..COCKED).for_each(|_| _ = a.read(hands(SPELL), lone(0.0, true), 100));
                a.read(gone, lone(0.0, cock), 100);
                assert_eq!(a.read(hands(NONE), lone(0.0, true), 100), Turn::Still);
            }
            (0..9).for_each(|_| assert_eq!(a.read([None; 2], lone(-BACK, false), 100), Turn::Still));
        }
    }
}
