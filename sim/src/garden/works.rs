//! 정원과 새 방의 장치. 기억할 것과 틱마다 하는 일과 몸짓에 답하는 일을 여기에 적는다.

use super::maze::{self, Seed};
use super::wall;
use super::meadow::{FLOWN, overture};
use crate::World;
use crate::camera::View;
use crate::castle::Place;
use crate::works::Deed;

/// `Floor::garden`에 놓인다. 저장하지 않으므로 다시 이을 때는 켜진 스위치에서 되살린다.
#[derive(Clone, Default, Debug)]
pub struct Works {
    /// 비행의 첫머리를 보여 주었는지.
    opened: bool,
    /// 마지막 바람길에서 언덕이 솟는 것을 보여 주었는지.
    pub risen: bool,
    /// 엉겅퀴밭이 있는 방의 서쪽 끝과, 갓털에 매달린 사람마다의 비행.
    pub course: Option<f32>,
    /// 등불이 다 켜질 때까지 엉겅퀴밭의 마당을 나누는, 보이지 않는 막.
    pub veils: Vec<usize>,
    pub seeds: [Option<Seed>; 2],
}

pub(crate) fn step(w: &mut World) {
    maze::step(w);
    let calm = usize::from(w.calm);
    let Some(floor) = &mut w.level.floor else { return };
    let (at, opened) = (floor.place, floor.garden.opened);
    if at != Place::Garden {
        return;
    }
    for zone in &mut floor.zones {
        if let View::Chase { shot, .. } = &mut zone.view && *shot == FLOWN[1 - calm] {
            *shot = FLOWN[calm];
        }
    }
    if !w.level.floor_mut().garden.risen && w.room() == Some(5) && wall::rise(w) {
        w.level.floor_mut().garden.risen = true;
    }
    if !opened && overture(w) {
        w.level.floor_mut().garden.opened = true;
    }
}

/// 갓털을 쥔 손으로는 아무것도 들거나 걸지 못한다.
pub(crate) fn deed(w: &mut World, i: usize, deed: Deed) -> bool {
    matches!(deed, Deed::Special) && w.level.floor_mut().garden.seeds[i].is_some()
}
