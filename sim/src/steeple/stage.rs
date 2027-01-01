//! 방 4 "볕뉘의 무대"(y 0 → 26). 짓다 만 곁탑의 마루에서 벽에 내민 세 단을 지나 첨탑의 꼭대기까지 쫓아 오른다. 자리와 크기는 옛 `throne::spire`의 것 그대로다.
//! 단에서 떨어진 사람은 다치지 않고 한 단 아래에서 다시 오른다.

use glam::Vec3;

use super::{AXIS, STAGE, tale};
use crate::camera::{Shot, View, Way};
use crate::castle::Place;
use crate::keep::tale::call;
use crate::level::Level;
use crate::rooms::Bot;
use crate::throne::spire::{self, GATE, OUT, ROOF};
use crate::{Input, RADIUS, World};

/// 이긴 뒤 여기까지 오면 층이 끝난다. 지붕 동쪽의 들창이다.
pub const EXIT: f32 = AXIS[STAGE].x + OUT;
pub const HATCH: Vec3 = Vec3::new(22.0, ROOF, 0.0);
/// 떨어진 사람을 그 단으로 오르는 길의 첫 점에 내려놓는 단계.
pub const BELOW: std::ops::Range<u32> = 3..8;

/// 이 방이 기억하는 것.
#[derive(Clone, Default, Debug)]
pub struct Works {
    /// 한 단 아래로 떨어진 횟수. 볕뉘의 말이 차례로 나온다.
    pub(crate) fallen: usize,
}

pub(super) fn enter() -> (Vec3, Vec3) {
    (AXIS[STAGE] + GATE, Vec3::Z)
}

pub(crate) fn lamps() -> Vec<Vec3> {
    // 문간 하나와, 그늘진 서쪽 단의 셋.
    [[-28.6, 0.0, 47.8], [-26.0, 6.0, -5.0], [-26.0, 6.0, 5.0], [-14.2, 6.0, 9.6]].map(|[x, y, z]| AXIS[STAGE] + Vec3::new(x, y, z)).into()
}

pub(crate) fn level(l: &mut Level) {
    let c = AXIS[STAGE];
    spire::build(l, c, Place::Steeple, STAGE);
    l.fruits.clear();
    crate::keep::duel::quarry(l);
    l.floor_mut().camps.push(super::camp(c + GATE + Vec3::Z * 1.6));
}

pub(crate) fn step(w: &mut World) {
    super::duel::step(w);
    let floor = w.level.floor_mut();
    let beaten = floor.boss.as_ref().is_some_and(|b| b.hp <= 0.0);
    if !beaten && BELOW.contains(&floor.stage.phase) && let Some(field) = floor.stage.field(floor.stage.phase) {
        let (top, foot) = (field.mid.y, field.paths[0][0] + Vec3::Y * RADIUS);
        let mut fell = false;
        for p in w.players.iter_mut().flatten().filter(|p| p.active() && p.ground.is_none() && p.pos.y < top - 1.5) {
            fell |= p.safe != foot;
            p.safe = foot;
        }
        if fell {
            let fallen = &mut w.level.floor_mut().steeple.stage.fallen;
            *fallen += 1;
            let said = *fallen - 1;
            if let Some(lines) = tale::BELOW.get(said) {
                call(w, lines);
            }
        }
    }
    if beaten && !std::mem::replace(&mut w.level.floor_mut().throne.leaving, true) {
        // 이기고 나면 지붕 어디서든 나가는 들창을 마주 본다.
        let c = AXIS[STAGE];
        let out = Shot { back: 13.0, up: 6.5, ahead: 5.0, aim: 1.8, lens: 62.0, solid: false };
        w.level.both(c + Vec3::new(-30.0, ROOF - 3.0, -30.0), c + Vec3::new(30.0, ROOF + 30.0, 30.0), View::Chase { way: Way::Line(Vec3::X), shot: out });
    }
}

/// 싸우지 않는 동안: 무대로 나아가고, 이긴 뒤에는 들창으로 간다.
pub(super) fn bot(b: &Bot) -> Input {
    let w = b.w;
    let guide = w.level.floor.as_ref().and_then(|f| f.stage.guide(b.p.pos));
    match guide {
        Some(at) => crate::boss::travel(w, b.i, at),
        None => b.walk(Vec3::new(EXIT + 1.0, 0.0, AXIS[STAGE].z + b.lane)),
    }
}
