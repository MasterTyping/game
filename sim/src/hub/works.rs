//! 안뜰의 장치. 기억할 것과 틱마다 하는 일과 몸짓에 답하는 일을 여기에 적는다.
//! 층을 하나 깰 때마다 그 층이 빌려 간 의자가 샘가의 제자리로 돌아온다.

use glam::Vec3;

use super::{FLOORS, POOL, chair};
use crate::camera::View;
use crate::castle::Place;
use crate::works::Deed;
use crate::{Event, World};

/// 아직 돌아오지 않은 의자의 상자가 묻힌 깊이.
pub(super) const BURIED: f32 = 50.0;
/// 의자가 내려앉는 데 걸리는 틱. 화면이 문으로 돌아서기 전에 앉는다.
pub const LANDING: u32 = 34;

/// `Floor::hub`에 놓인다. 저장하지 않으므로 다시 이을 때는 켜진 스위치에서 되살린다.
#[derive(Clone, Default, Debug)]
pub struct Works {
    /// 의자마다의 상자.
    pub(super) chairs: Vec<usize>,
    /// 방금 나온 층.
    pub(super) from: Option<Place>,
    /// 지금 내려앉는 의자와 그 틱. 방금 깬 층의 것이다.
    pub landing: Option<(usize, u32)>,
}

pub(crate) fn step(w: &mut World) {
    let blocks = w.level.floor_mut().hub.chairs.clone();
    for (n, block) in blocks.into_iter().enumerate().filter(|(n, _)| w.party.cleared.contains(&FLOORS[*n])) {
        let at = chair(n).0 + Vec3::Y * 1.4;
        // 그 자리에 선 사람이 비킨 뒤에 단단해진다.
        if w.level.blocks[block].center.y < 0.0 && w.players.iter().flatten().all(|p| p.pos.distance(at) > 2.4) {
            w.level.blocks[block].center = at;
        }
    }
    let last = w.party.cleared.last().copied();
    let hub = &mut w.level.floor_mut().hub;
    let Some(n) = hub.from.take().filter(|&f| Some(f) == last).and_then(|f| FLOORS.iter().position(|p| *p == f)) else { return };
    hub.landing = Some((n, w.tick));
    let (at, _) = chair(n);
    w.notify(Event::Cue(0), at);
    if !w.calm {
        // 돌아온 의자에서 눈을 들어, 이제 불이 켜지는 그 층의 문을 본다.
        let out = (at - POOL).normalize();
        let door = w.level.floor_mut().doors.iter().find(|d| d.to == FLOORS[n]).expect("층마다 문이 있다").pos;
        let eye = at + out * 5.0;
        w.reveal = Some((View::glide([eye + Vec3::Y * 1.8, eye + out * 9.0 + Vec3::Y * 5.0], [at + Vec3::Y * 1.2, at.lerp(door, 0.7) + Vec3::Y * 5.0]), 0, [LANDING + 8, 130]));
    }
}

pub(crate) fn deed(_w: &mut World, _i: usize, _deed: Deed) -> bool {
    false
}
