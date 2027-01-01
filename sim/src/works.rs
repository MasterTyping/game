//! 층마다 저만의 장치를 붙이는 자리. 기억할 것은 `Floor`의 제 칸에 두고, 하는 일은 저마다의 `works.rs`에 적는다.
//!
//! 층을 짓는 사람은 제 층의 `works.rs`만 고친다. 그래서 여기와 `lib.rs`와 `castle.rs`는 층마다 달라지지 않는다.

use crate::World;
use crate::castle::Place;
use crate::{clock, crystal, garden, heart, hub, throne};

/// 층의 장치에게 먼저 물어보는 몸짓. 장치가 썼으면 `true`를 돌려주고, 그러면 원래의 일은 일어나지 않는다.
/// 누르고 있는 동안의 일은 `step`에서 `Player::held`를 본다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Deed {
    /// 특수 버튼을 새로 눌렀다. 물건과 문과 말 걸 사람이 먼저다.
    Special,
    /// 원소 스킬 버튼을 새로 눌렀다. 스킬이 듣지 않는 방에서도 온다.
    Spell,
    /// 내려찍어 땅에 닿았다. 돌려주는 값은 보지 않는다.
    Pound,
    /// 떨어져 땅에 닿았다. 값은 닿기 전에 내려오던 빠르기(m/s)다. 돌려주는 값은 보지 않는다.
    Land(f32),
}

impl World {
    /// 층의 장치가 한 틱 움직인다. 사람보다 먼저라 `held`는 지난 틱에 누르던 것이다.
    pub(crate) fn step_works(&mut self) {
        self.settle_sets();
        match self.place() {
            Place::Garden | Place::Rooms => garden::works::step(self),
            Place::Clock => clock::works::step(self),
            Place::Crystal => crystal::works::step(self),
            Place::Heart => heart::works::step(self),
            Place::Throne => throne::works::step(self),
            Place::Hub => hub::works::step(self),
            // 가게의 놀이는 `shop.rs`의 `step_shop`이 움직인다.
            Place::Shop => {}
            // 너새의 무대에는 마을의 장치가 없다.
            Place::Roof if garden::nest::here(self) => {}
            Place::Roof => crate::roof::step(self),
            Place::Well => crate::well::step(self),
            Place::Belfry => crate::belfry::step(self),
            Place::Glass => crate::glass::step(self),
            Place::Keep => crate::keep::step(self),
            Place::Steeple => crate::steeple::step(self),
            Place::Summit => crate::summit::step(self),
        }
    }

    pub(crate) fn deed(&mut self, i: usize, deed: Deed) -> bool {
        match self.place() {
            Place::Garden | Place::Rooms => garden::works::deed(self, i, deed),
            Place::Clock => clock::works::deed(self, i, deed),
            Place::Crystal | Place::Glass => crystal::works::deed(self, i, deed),
            Place::Heart => heart::works::deed(self, i, deed),
            Place::Throne => throne::works::deed(self, i, deed),
            Place::Hub => hub::works::deed(self, i, deed),
            Place::Shop => self.shop_deed(i, deed),
            Place::Keep => crate::keep::deed(self, i, deed),
            Place::Summit => crate::summit::deed(self, i, deed),
            Place::Well => crate::well::deed(self, i, deed),
            Place::Roof | Place::Belfry | Place::Steeple => false,
        }
    }
}
