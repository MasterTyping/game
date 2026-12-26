//! 옥좌의 장치. 기억할 것과 틱마다 하는 일과 몸짓에 답하는 일을 여기에 적는다.

use super::steps::{self, Lane};
use crate::World;
use crate::works::Deed;

/// `Floor::throne`에 놓인다. 저장하지 않으므로 다시 이을 때는 켜진 스위치에서 되살린다.
#[derive(Clone, Default, Debug)]
pub struct Works {
    pub lanes: Vec<Lane>,
    /// 켜진 스위치를 한 번이라도 본 뒤인지와, 지난 틱에 혼자였는지.
    pub(super) ready: bool,
    pub(super) alone: bool,
}

pub(crate) fn step(w: &mut World) {
    steps::step(w);
}

pub(crate) fn deed(_w: &mut World, _i: usize, _deed: Deed) -> bool {
    false
}
