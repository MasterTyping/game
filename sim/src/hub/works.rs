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
/// 샘가의 의자부터 꼭대기의 문까지 한눈에 드는 자리.
const FAR: Vec3 = Vec3::new(70.0, 14.0, 42.0);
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
    /// 화면이 사람에게서 한참 떨어진 마당에 나가 있다.
    away: bool,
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
    if w.reveal.is_none() && std::mem::take(&mut w.level.floor_mut().hub.away) {
        // 마당의 바닥에서 꼭대기까지 날아 돌아오면 돌벽만 스친다. 바로 사람에게 돌아온다.
        w.cameras.iter_mut().for_each(|c| c.cut = true);
    }
    if let Some((n, _)) = w.level.floor_mut().hub.landing.filter(|l| w.tick == l.1 + LANDING) {
        w.notify(Event::Cue(1), chair(n).0);
    }
    let Some(from) = w.level.floor_mut().hub.from.take() else { return };
    // 깬 층을 다시 다녀와도 의자는 이미 앉아 있다.
    let fresh = std::mem::replace(&mut w.party.chairs, w.party.cleared.len()) < w.party.cleared.len();
    let Some(n) = FLOORS.iter().position(|&f| f == from && fresh && w.party.cleared.last() == Some(&f)) else { return };
    w.level.floor_mut().hub.landing = Some((n, w.tick));
    let (at, _) = chair(n);
    w.notify(Event::Cue(0), at);
    if !w.calm {
        // 돌아온 의자에서 눈을 들어, 이제 불이 켜지는 그 층의 문을 본다.
        let out = (at - POOL).normalize();
        let door = w.level.floor_mut().doors.iter().find(|d| d.to == FLOORS[n]).expect("층마다 문이 있다").pos;
        let eye = at + out * 5.0;
        let near = eye + Vec3::Y * 1.8;
        let hub = &mut w.level.floor_mut().hub;
        hub.away = door.y > 30.0;
        let view = if hub.away {
            // 꼭대기의 두 문은 바로 머리 위라 눈만 들면 의자가 사라진다. 남쪽 벽까지 물러나 의자와 문을 함께 담는다.
            View::glide([near, FAR], [at + Vec3::Y * 1.2, Vec3::new(door.x, 18.5, -14.0)])
        } else {
            View::glide([near, eye + out * 9.0 + Vec3::Y * 5.0], [at + Vec3::Y * 1.2, at.lerp(door, 0.7) + Vec3::Y * 5.0])
        };
        w.reveal = Some((view, 0, [LANDING + 8, 130]));
    }
}

pub(crate) fn deed(_w: &mut World, _i: usize, _deed: Deed) -> bool {
    false
}
