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
/// 일터와 첨탑의 벽 사이에 짐을 쌓은 시렁의 가운데가 축에서 떨어진 거리.
pub const STORES: f32 = 12.25;
/// 떨어진 사람을 그 단으로 오르는 길의 첫 점에 내려놓는 단계.
pub const BELOW: std::ops::Range<u32> = 3..8;

/// 디딘 데보다 이만큼 낮아지면 떨어진 것이다.
const DROP: f32 = 1.5;

/// 이 방이 기억하는 것.
#[derive(Clone, Default, Debug)]
pub struct Works {
    /// 한 단 아래로 떨어진 횟수. 볕뉘의 말이 차례로 나온다.
    pub(crate) fallen: usize,
    falling: [bool; 2],
    /// 이긴 뒤 누군가 들창에 닿아 짝을 기다린 틱.
    pub(crate) waited: u32,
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
        // 비탈이나 뜰에서 뛴 것은 떨어진 것이 아니다. 디딘 데보다 낮아져야 하고, 한 번 떨어진 것은 한 번만 센다.
        for (p, falling) in w.players.iter_mut().zip(&mut floor.steeple.stage.falling) {
            let p = p.as_mut().filter(|p| p.active() && p.ground.is_none() && p.pos.y < top - DROP && p.pos.y - RADIUS < p.stood - DROP);
            fell |= p.is_some() && !*falling;
            *falling = p.is_some();
            if let Some(p) = p {
                p.safe = foot;
            }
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
    if beaten {
        // 들창에 닿은 사람은 가만히 있는 짝을 오래 기다리지 않는다.
        let end = w.level.length() - 2.0;
        let out = w.players.iter().flatten().any(|p| p.active() && w.level.progress(p.pos) >= end);
        let waited = &mut w.level.floor_mut().steeple.stage.waited;
        *waited = if out { *waited + 1 } else { 0 };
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

#[cfg(test)]
mod tests {
    use super::super::tests::{CAMPS, wake};
    use super::*;

    fn phase(w: &World) -> u32 {
        w.level.floor.as_ref().unwrap().stage.phase
    }

    /// 자리를 옮기며 뛰는 것은 떨어진 것이 아니고, 단에서 떨어지면 한 번만 센다.
    #[test]
    fn only_a_fall_is_a_fall() {
        let mut w = wake(&[0], CAMPS - 1, 0.0);
        while phase(&w) < 5 {
            let mut input = w.bot(0);
            input.jump |= w.tick % 40 < 12 && w.level.floor_mut().boss.as_ref().is_some_and(|b| b.act == crate::throne::act::CHANGE);
            w.step([input; 2]);
            assert!(w.time() < 60 * 400);
        }
        assert_eq!(w.level.floor_mut().steeple.stage.fallen, 0);
        let out = w.level.floor_mut().stage.field(5).unwrap().mid + Vec3::Y * RADIUS;
        w.players[0].as_mut().unwrap().seat(out, Vec3::X);
        w.step([Input::IDLE; 2]);
        let p = w.players[0].as_mut().unwrap();
        // 단 밖의 허공으로 밀어낸다.
        p.pos += (out - AXIS[STAGE]).with_y(0.0).normalize() * 12.0;
        p.ground = None;
        (0..40).for_each(|_| w.step([Input::IDLE; 2]));
        assert_eq!(w.level.floor_mut().steeple.stage.fallen, 1);
    }

    /// 이긴 뒤 짝이 가만히 있어도, 들창에 닿은 사람이 잠깐 기다리면 층이 끝난다.
    #[test]
    fn an_idle_partner_does_not_hold_the_hatch() {
        let mut w = wake(&[0, 1], CAMPS - 1, 0.0);
        while w.level.floor_mut().boss.as_ref().unwrap().hp > 0.0 {
            w.step([w.bot(0), w.bot(1)]);
            assert!(w.time() < 60 * 400);
        }
        let from = w.tick;
        while w.finished.is_none() {
            w.step([w.bot(0), Input::IDLE]);
            assert!(w.tick - from < 60 * 20);
        }
    }
}
