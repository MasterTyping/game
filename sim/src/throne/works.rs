//! 옥좌의 장치. 기억할 것과 틱마다 하는 일과 몸짓에 답하는 일을 여기에 적는다.

use super::listen::{self, Hall};
use super::organ;
use super::spire;
use super::steps::{self, Lane};
use crate::World;
use crate::works::Deed;

/// `Floor::throne`에 놓인다. 저장하지 않으므로 다시 이을 때는 켜진 스위치에서 되살린다.
#[derive(Clone, Default, Debug)]
pub struct Works {
    pub lanes: Vec<Lane>,
    /// 켜진 스위치를 한 번이라도 본 뒤인지와, 지난 틱에 혼자였는지.
    pub(crate) ready: bool,
    pub(super) alone: bool,
    /// 이 사람이 없는 동안 메아리가 그의 길을 걷는다. 돌아온 사람이 제 길 하나를 다 걸을 때까지 이어진다.
    pub(super) echo: [bool; 2],
    /// 아무것도 누르지 않고 서 있은 틱. 새 층에서만 센다.
    pub(super) rest: [u32; 2],
    /// 듣는 방의 노래와 의자들.
    pub hall: Hall,
    /// 싸움이 끝난 뒤 모두가 마지막 문 앞에 가만히 선 틱.
    pub still: u32,
    /// 싸움에서 이겨 화면이 나가는 문 쪽으로 돌아섰는지.
    pub(crate) leaving: bool,
}

pub(crate) fn step(w: &mut World) {
    steps::step(w);
    organ::step(w);
    listen::step(w);
    spire::step(w);
}

pub(crate) fn deed(_w: &mut World, _i: usize, _deed: Deed) -> bool {
    false
}
