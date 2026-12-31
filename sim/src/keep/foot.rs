//! 방 5 "밑둥"(y 0). 갱의 바로 밑, 물 고인 저수조 위에 네 군데로 남은 첫 성의 기초다. 자리와 크기는 옛 `heart/isles.rs`의 것 그대로다.
// shortcut: 자리도 다리도 옛 섬의 것이다, F 갈래가 그림을, G 갈래가 싸움을 바꾼다

use glam::Vec3;

use super::{AXIS, FOOT};
use crate::heart::isles;
use crate::level::Level;
use crate::rooms::Bot;
use crate::works::Deed;
use crate::{Input, World};

/// 이 방의 장치가 기억하는 것.
#[derive(Clone, Default, Debug)]
pub struct Works {}

/// 주춧돌 동쪽 단의 두레박. 여기까지 오면 층이 끝난다.
pub const EXIT: f32 = AXIS[FOOT].x + 20.0;
/// 싸움의 몸이 땅을 걸을 때 그 가운데의 높이. 몸의 반지름과 같다.
pub const STANCE: f32 = 1.5;

pub(super) fn enter() -> (Vec3, Vec3) {
    (AXIS[FOOT] + Vec3::new(-45.4, 0.0, 2.0), Vec3::X)
}

/// 도르래와 먹줄. 싸움의 `PAIR`에서 둘이 하나씩 붙든다.
pub fn perch() -> [Vec3; 2] {
    [-10.0, 10.0].map(|x| AXIS[FOOT] + Vec3::X * x)
}

pub(crate) fn lamps() -> Vec<Vec3> {
    // 문간의 두 귀퉁이. 싸우는 자리의 큰 작업등은 F가 단계마다 켠다.
    [[-45.8, -5.8], [-37.2, 3.8]].map(|[x, z]| AXIS[FOOT] + Vec3::new(x, 0.0, z)).into()
}

pub(crate) fn level(l: &mut Level) {
    isles::build(l, AXIS[FOOT], STANCE);
    super::duel::level(l);
}

pub(crate) fn step(w: &mut World) {
    super::duel::step(w);
}

pub(crate) fn deed(_: &mut World, _: usize, _: Deed) -> bool {
    false
}

/// 싸움은 `boss::bot`이 한다. 이긴 뒤에는 두레박으로 간다.
pub(crate) fn bot(w: &World, i: usize) -> Option<Input> {
    let (p, floor) = (w.players[i].as_ref()?, w.level.floor.as_ref()?);
    // 첫 자리에 올라서야 싸움이 시작된다.
    if let Some(goal) = floor.stage.guide(p.pos).filter(|_| floor.boss.as_ref().is_some_and(|b| b.hp > 0.0)) {
        return Some(crate::boss::travel(w, i, goal));
    }
    let b = Bot::new(w, i, p);
    Some(b.walk(Vec3::new(EXIT + 1.0, 0.0, b.lane)))
}
