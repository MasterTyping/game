//! 태엽 탑의 장치. 기억할 것과 틱마다 하는 일과 몸짓에 답하는 일을 여기에 적는다.

use super::belfry::{self, Peal};
use super::court::{self, Court};
use super::dial::{self, Dial};
use super::echo::{self, Echo};
use super::nave::{self, Nave};
use super::sway::{self, Sway};
use super::tune::{self, Tune};
use super::well::{self, Well};
use crate::World;
use crate::works::Deed;

/// `Floor::clock`에 놓인다. 저장하지 않으므로 다시 이을 때는 켜진 스위치에서 되살린다.
#[derive(Clone, Default, Debug)]
pub struct Works {
    pub court: Court,
    pub nave: Nave,
    pub well: Well,
    pub dial: Dial,
    pub sway: Sway,
    pub tune: Tune,
    pub echo: Echo,
    pub peal: Peal,
}

pub(crate) fn step(w: &mut World) {
    court::step(w);
    nave::step(w);
    well::step(w);
    dial::step(w);
    sway::step(w);
    tune::step(w);
    echo::step(w);
    belfry::step(w);
}

pub(crate) fn deed(_w: &mut World, _i: usize, _deed: Deed) -> bool {
    false
}
