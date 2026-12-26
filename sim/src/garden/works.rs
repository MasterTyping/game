//! 정원과 새 방의 장치. 기억할 것과 틱마다 하는 일과 몸짓에 답하는 일을 여기에 적는다.

use crate::World;
use crate::works::Deed;

/// `Floor::garden`에 놓인다. 저장하지 않으므로 다시 이을 때는 켜진 스위치에서 되살린다.
#[derive(Clone, Default, Debug)]
pub struct Works {}

pub(crate) fn step(_w: &mut World) {}

pub(crate) fn deed(_w: &mut World, _i: usize, _deed: Deed) -> bool {
    false
}
