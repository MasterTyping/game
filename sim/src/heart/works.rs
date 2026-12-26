//! 심장의 장치. 기억할 것과 틱마다 하는 일과 몸짓에 답하는 일을 여기에 적는다.

use super::slam::{self, Cradle, Kind};
use super::{arms, court, model, upside, way, well};
use crate::World;
use crate::works::Deed;

/// `Floor::heart`에 놓인다. 저장하지 않으므로 다시 이을 때는 켜진 스위치에서 되살린다.
#[derive(Clone, Default, Debug)]
pub struct Works {
    /// 내려찍어 굴리는 방들.
    pub cradles: Vec<Cradle>,
    /// 앞마당의 널.
    pub leaf: court::Leaf,
    /// 뒤집히는 방은 처음 들어설 때 아직 돌고 있다.
    met: bool,
    /// 홀의 세 팔.
    pub arms: arms::Arms,
    /// 고리의 두 도개교를 움직이는 벌.
    pub leaves: Vec<usize>,
    /// 모형 성과 두 탁자.
    pub model: model::Model,
    /// 돌아가는 길의 돌판과 탑과 본당.
    pub road: way::Road,
}

impl Works {
    /// `group`을 켜는 방.
    pub fn cradle(&self, group: usize) -> &Cradle {
        self.cradles.iter().find(|c| c.group == group).expect("그 번호로 매단 방이 있다")
    }
}

pub(crate) fn step(w: &mut World) {
    if !w.level.floor_mut().heart.met && w.room() == Some(2) {
        w.level.floor_mut().heart.met = true;
        let n = w.level.floor_mut().heart.cradles.iter().position(|c| c.kind == Kind::Wheel).expect("뒤집히는 방이 있다");
        // 끊었다가 방 안에서 이었으면 돌리지 않는다.
        if !w.players.iter().flatten().any(|p| p.pos.y > 1.5) {
            slam::wind(&mut w.level, n);
        }
    }
    court::step(w);
    arms::step(w);
    slam::step(w);
    upside::step(w);
    well::step(w);
    model::step(w);
    way::step(w);
}

pub(crate) fn deed(w: &mut World, i: usize, deed: Deed) -> bool {
    court::deed(w, i, deed);
    arms::deed(w, i, deed);
    slam::deed(w, i, deed);
    way::deed(w, i, deed);
    false
}
