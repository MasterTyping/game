//! 수정 온실의 장치. 기억할 것과 틱마다 하는 일과 몸짓에 답하는 일을 여기에 적는다.

use super::floor::SPANS;
use super::{curtain, falls, glass, light, moon, rain, rose, well, yard};
use crate::World;
use crate::camera::View;
use crate::works::Deed;

/// `Floor::crystal`에 놓인다. 저장하지 않으므로 다시 이을 때는 켜진 스위치에서 되살린다.
#[derive(Clone, Default, Debug)]
pub struct Works {
    pub lamps: Vec<light::Lamp>,
    pub moon: moon::Dial,
    /// 이미 비춘 놀이 중의 화면. 커튼 회랑에 쏟아지는 빛 둘, 앞마당과 폭포에 들어설 때, 물미끄럼의 끝, 유리 갱에 들어설 때와 빛이 윗눈에 닿을 때, 장미 다리에 들어설 때, 물길의 둑이 터질 때, 고래에 다가갈 때와 고래가 솟을 때, 장미창 앞에 설 때, 유리 갱의 밑뚜껑과 윗뚜껑이 열릴 때이다.
    pub shown: [bool; 15],
    /// 빗물 수로의 둑이 깨진 틱.
    pub burst: Option<u32>,
}

pub(crate) fn step(w: &mut World) {
    // 도는 고리가 먼저 돌아야 빛이 옮긴 거울에 닿는다.
    moon::step(w);
    rose::step(w);
    light::step(w);
    falls::step(w);
    curtain::step(w);
    yard::step(w);
    glass::step(w);
    rain::step(w);
    well::step(w);
}

/// `n`번 화면을 한 번만 비춘다. `now`인데 못 비추면 다음 틱에 다시 본다.
pub(super) fn once(w: &mut World, n: usize, now: bool, view: View, ticks: u32) {
    if now && !w.level.floor_mut().crystal.shown[n] && w.moment(view, ticks) {
        w.level.floor_mut().crystal.shown[n] = true;
    }
}

/// `room`번 방에서 `low`보다 밑으로 떨어진 사람을 마지막에 섰던 데로 돌려보낸다. 그물은 날던 사람과 높은 데서 뛰어내린 사람을 지나치고, 그 밑의 바닥에서는 나올 길이 없다.
pub(super) fn dredge(w: &mut World, room: usize, low: f32) {
    let (solo, [west, east]) = (w.solo(), SPANS[room]);
    w.players.iter_mut().flatten().filter(|p| p.active() && (west..east).contains(&p.pos.x) && p.pos.y < low).for_each(|p| p.catch(solo));
}

pub(crate) fn deed(w: &mut World, i: usize, deed: Deed) -> bool {
    deed == Deed::Special && light::grip(w, i)
}
