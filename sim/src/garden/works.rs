//! 정원과 새 방의 장치. 기억할 것과 틱마다 하는 일과 몸짓에 답하는 일을 여기에 적는다.

use super::maze::{self, Seed};
use super::rail::{self, Trip};
use super::scramble::{self, Bout};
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
    /// 나무를 감고 내려가는 활주와, 풀밭의 별씨 다툼.
    pub trip: Option<Trip>,
    pub bout: Option<Bout>,
    /// 짝을 기다리며 부르는 놀이.
    pub calls: [Option<Stand>; 2],
}

/// 정원에서 청할 수 있는 놀이.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stand {
    Rail,
    Duel,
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
    w.step_trip();
    w.step_bout();
    w.step_calls();
}

/// 갓털을 쥔 손으로는 아무것도 들거나 걸지 못한다.
pub(crate) fn deed(w: &mut World, i: usize, deed: Deed) -> bool {
    if deed == Deed::Special && let Some(stand) = w.stand_by(i) {
        let call = &mut w.level.floor_mut().garden.calls[i];
        *call = if *call == Some(stand) { None } else { Some(stand) };
        w.step_calls();
        return true;
    }
    matches!(deed, Deed::Special) && w.level.floor_mut().garden.seeds[i].is_some()
}

impl World {
    /// `i`가 지금 청할 수 있는 놀이.
    pub fn stand_by(&self, i: usize) -> Option<Stand> {
        let p = self.players[i].as_ref().filter(|p| p.active() && p.ground.is_some() && self.place() == Place::Garden && self.trip().is_none())?;
        scramble::beside(self, p.pos).or_else(|| rail::beside(self, p.pos).filter(|_| self.bout().is_none()))
    }

    /// 짝을 기다리며 부르고 있는지.
    pub fn calling(&self, i: usize) -> bool {
        self.level.floor.as_ref().is_some_and(|f| f.garden.calls[i].is_some())
    }

    /// 자리를 뜨면 부르기를 그치고, 모두가 같은 것을 부르면 시작한다. 처음 타는 활주는 문처럼 한 사람이 불러도 함께 떠난다.
    fn step_calls(&mut self) {
        let here = [0, 1].map(|i| self.stand_by(i));
        let calls = &mut self.level.floor_mut().garden.calls;
        for (call, here) in calls.iter_mut().zip(here) {
            *call = call.filter(|c| here == Some(*c));
        }
        let calls = *calls;
        let all = |stand| stand == Stand::Rail && rail::untried(self) || (0..2).filter(|&i| self.players[i].is_some()).all(|i| calls[i] == Some(stand));
        let Some(stand) = calls.into_iter().flatten().next().filter(|&s| all(s)) else { return };
        self.level.floor_mut().garden.calls = [None; 2];
        match stand {
            Stand::Rail => self.embark(&rail::COURSE, rail::PLATFORM.0),
            Stand::Duel => self.challenge(),
        }
    }
}
