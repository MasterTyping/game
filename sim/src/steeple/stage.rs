//! 방 4 "볕뉘의 무대"(y 0 → 26). 짓다 만 곁탑의 마루에서 벽에 내민 세 단을 지나 첨탑의 꼭대기까지 쫓아 오른다. 자리와 크기는 옛 `throne::spire`의 것 그대로다.
//! 단에서 떨어진 사람은 다치지 않고 한 단 아래에서 다시 오른다.

use glam::{Quat, Vec3};

use super::{AXIS, STAGE, tale};
use crate::camera::{Shot, View, Way};
use crate::castle::Place;
use crate::keep::tale::call;
use crate::rooms::Bot;
use crate::level::{Block, Level, Look};
use crate::throne::spire::{self, GATE, LANDINGS, OUT, PADS, RAMPS, ROOF};
use crate::{Event, Input, RADIUS, World};

/// 이긴 뒤 여기까지 오면 층이 끝난다. 지붕 동쪽의 들창이다.
pub const EXIT: f32 = AXIS[STAGE].x + OUT;
pub const HATCH: Vec3 = Vec3::new(22.0, ROOF, 0.0);
/// 일터와 첨탑의 벽 사이에 짐을 쌓은 시렁의 가운데가 축에서 떨어진 거리.
pub const STORES: f32 = 12.25;
/// 들마루의 가장자리 밖에 내민 발판들. 지붕에 쓰려던 짐이 남았다. 각은 `keep::around`의 것이다.
pub const STAGING: [f32; 3] = [33.75, 101.25, 168.75];
pub const STAGED: f32 = 25.85;
/// 떨어진 사람을 그 단으로 오르는 길의 첫 점에 내려놓는 단계.
pub const BELOW: std::ops::Range<u32> = 3..8;

/// 디딘 데보다 이만큼 낮아지면 떨어진 것이다.
const DROP: f32 = 1.5;
/// 열리는 들창의 짝이 한 틱에 사람을 미는 거리. 달리는 사람보다 빠르다.
const TIP: f32 = 0.16;

/// 길이 화면에 들 때까지 널이 기다리는 가장 긴 틱.
const UNSEEN: u32 = 90;

/// 널이 살을 타고 구르기 시작한다, 길의 널이 제자리에 물린다, 들마루가 제 높이로 올라앉는다.
pub const ROLL: u8 = 64;
pub const LAID: u8 = 65;
pub const SEATED: u8 = 66;

/// 이 방이 기억하는 것.
#[derive(Clone, Default, Debug)]
pub struct Works {
    /// 한 단 아래로 떨어진 횟수. 볕뉘의 말이 차례로 나온다.
    pub(crate) fallen: usize,
    falling: [bool; 2],
    /// 이긴 뒤 누군가 들창에 닿아 짝을 기다린 틱.
    pub(crate) waited: u32,
    /// 이긴 뒤 들창이 다 열렸는지. 위에 선 사람이 비켜난 다음이다.
    opened: bool,
    /// 바로 앞 틱에 길의 널과 들마루가 옮겨 가 있던 정도.
    parts: Vec<f32>,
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
    // 시렁에 쌓은 짐은 지나갈 수 없고, 지붕의 밑까지 막혀 그 위에 올라설 수도 없다.
    for (at, _) in LANDINGS {
        let away = at.with_y(0.0).normalize();
        let half = away.abs() * 0.75 + away.cross(Vec3::Y).abs() * 4.4;
        let mid = c + away * STORES;
        l.wall(mid - half + Vec3::Y * (at.y - 0.3), mid + half + Vec3::Y * (ROOF - 3.0), Look::Barrier);
    }
    for a in STAGING {
        let center = c + crate::keep::around(STAGED, a, ROOF + 6.0);
        l.blocks.push(Block { center, half: Vec3::new(0.75, 6.3, 4.4), rot: Quat::from_rotation_y(a.to_radians()), look: Look::Barrier });
    }
    l.fruits.clear();
    crate::keep::duel::quarry(l);
    l.floor_mut().camps.push(super::camp(c + GATE + Vec3::Z * 1.6));
}

/// `Stage::pieces`의 `n`번째가 물리는 자리. 들마루 여덟, 비탈, 이음마루의 차례다.
fn joint(n: usize) -> Vec3 {
    AXIS[STAGE] + match n {
        0..8 => crate::keep::around(21.0, 11.25 + 45.0 * n as f32, ROOF),
        8..13 => RAMPS[n - 8].0,
        _ => PADS[n - 13].0,
    }
}

/// 널이 움직이기 시작하고 물리는 것을 알린다.
fn boards(w: &mut World) {
    let floor = w.level.floor_mut();
    let parts: Vec<f32> = floor.stage.pieces.iter().map(|p| p.part).collect();
    let before = std::mem::replace(&mut floor.steeple.stage.parts, parts.clone());
    for (n, (was, now)) in before.into_iter().zip(parts).enumerate() {
        let event = match (was, now) {
            (0.0 | 1.0, _) if was != now => ROLL,
            (_, 0.0) if was > 0.0 => if n < 8 { SEATED } else { LAID },
            _ => continue,
        };
        w.notify(Event::Cue(event), joint(n));
    }
}

/// 새 길의 널은 그 길이 누군가의 화면에 든 다음에 구른다. 길이 생기는 순간을 놓치지 않는다.
fn hold(w: &mut World) {
    let floor = w.level.floor.as_ref().expect("층 안이다");
    let phase = floor.stage.phase;
    let Some((from, to, _)) = RAMPS.iter().find(|r| r.2.contains(&phase)) else { return };
    let mid = AXIS[STAGE] + from.midpoint(*to);
    let seen = w.cameras.iter().zip(&w.players).any(|(c, p)| p.as_ref().is_some_and(|p| p.active()) && c.pose().frames(mid));
    for p in &mut w.level.floor_mut().stage.pieces[8..] {
        if !p.phases.contains(&phase) {
            p.late = 0;
        } else if !seen && p.part > 0.99 && p.late < UNSEEN {
            p.late += 1;
        }
    }
}

pub(crate) fn step(w: &mut World) {
    super::duel::step(w);
    hold(w);
    boards(w);
    let floor = w.level.floor_mut();
    let beaten = floor.boss.as_ref().is_some_and(|b| b.hp <= 0.0);
    if !beaten && BELOW.contains(&floor.stage.phase) && let Some(field) = floor.stage.field(floor.stage.phase) {
        let (top, foot) = (field.mid.y, field.paths[0][0] + Vec3::Y * RADIUS);
        // 길이 아직 내려오는 동안 서둘러 뛴 사람은 받아 주기만 한다.
        let laid = floor.stage.pieces[8..].iter().all(|p| p.part == 0.0 || !p.phases.contains(&floor.stage.phase));
        let mut fell = false;
        // 비탈이나 뜰에서 뛴 것은 떨어진 것이 아니다. 디딘 데보다 낮아져야 하고, 한 번 떨어진 것은 한 번만 센다.
        for (p, falling) in w.players.iter_mut().zip(&mut floor.steeple.stage.falling) {
            let p = p.as_mut().filter(|p| p.active() && p.ground.is_none() && p.pos.y < top - DROP && p.pos.y - RADIUS < p.stood - DROP);
            fell |= laid && p.is_some() && !*falling;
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
    if beaten {
        open(w);
    }
}

/// 들리는 두 짝이 위에 선 사람을 저마다의 쪽으로 밀어낸다. 다 비켜난 뒤에야 속이 열리고, 그 위의 허공은 뛰어도 딛지 못한다.
fn open(w: &mut World) {
    let (at, half) = (AXIS[STAGE] + HATCH, Vec3::new(1.5, 0.0, 1.35));
    let works = &mut w.level.floor.as_mut().expect("층 안이다").steeple.stage;
    if works.opened {
        return;
    }
    works.opened = true;
    for p in w.players.iter_mut().flatten() {
        let off = p.pos - at;
        if off.x.abs() < half.x + RADIUS && off.z.abs() < half.z + RADIUS && off.y > -1.0 {
            p.pos.z += TIP.copysign(off.z);
            works.opened = false;
        }
    }
    if works.opened {
        w.level.wall(at - half - Vec3::Y * 0.5, at + half + Vec3::Y * 12.0, Look::Barrier);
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
        // 새 길이 다 내려온 다음이다.
        (0..240).for_each(|_| w.step([Input::IDLE; 2]));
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

    /// 싸움이 끝날 때까지 길과 들마루가 저마다 한 번씩 소리 내며 물리고, 새 길은 화면에 든 채로 내려온다.
    #[test]
    fn every_board_is_heard_to_seat() {
        let mut w = wake(&[0], CAMPS - 1, 0.0);
        let mut heard = vec![];
        while w.level.floor_mut().boss.as_ref().unwrap().hp > 0.0 {
            w.step([w.bot(0); 2]);
            heard.extend(w.notices.iter().filter(|n| n.tick == w.tick).filter_map(|n| match n.event { Event::Cue(c @ (LAID | SEATED)) => Some(c), _ => None }));
            let stage = &w.level.floor.as_ref().unwrap().stage;
            if let Some(n) = RAMPS.iter().position(|r| r.2.contains(&stage.phase)) && (0.4..0.9).contains(&stage.pieces[8 + n].part) {
                assert!(w.cameras[0].pose().frames(AXIS[STAGE] + RAMPS[n].0.midpoint(RAMPS[n].1)), "{n}");
            }
            assert!(w.time() < 60 * 400);
        }
        assert_eq!([LAID, SEATED].map(|c| heard.iter().filter(|h| **h == c).count()), [RAMPS.len() + PADS.len(), 8]);
    }

    /// 일터의 벽가에 쌓은 짐 위로는 두 번 뛰고 대시해도 올라서지 못한다.
    #[test]
    fn nobody_stands_on_the_goods() {
        for (n, (at, _)) in LANDINGS.into_iter().enumerate() {
            let mut w = wake(&[0], CAMPS - 1, 0.0);
            w.face_boss(3 + n);
            let inward = -at.with_y(0.0).normalize();
            let mut near = f32::MAX;
            for side in [-4.0, -2.0, 0.0, 2.0, 4.0] {
                w.players[0].as_mut().unwrap().seat(AXIS[STAGE] + at - inward * 2.0 + inward.cross(Vec3::Y) * side + Vec3::Y * RADIUS, inward);
                for t in 0..90 {
                    let cam = w.cameras[0].dir;
                    let stick = glam::Vec2::new(inward.dot(cam.cross(Vec3::Y)), inward.dot(cam));
                    w.step([Input { stick, jump: t % 24 < 12, dash: t == 40, ..Input::IDLE }, Input::IDLE]);
                    let p = w.players[0].as_ref().unwrap();
                    assert!(p.ground.is_none() || p.pos.y < AXIS[STAGE].y + at.y + 1.5, "{n} {side} {}", p.pos - AXIS[STAGE]);
                    near = near.min((p.pos - AXIS[STAGE]).dot(-inward));
                }
            }
            // 짐에 닿기는 한다.
            assert!(near < STORES + 1.4, "{n} {near}");
        }
    }

    /// 닫힌 들창 위에 선 채로 이겨도 짝에 밀려 비켜나고, 열린 속의 위에는 뛰어도 서지 못한다.
    #[test]
    fn the_hatch_swallows_nobody() {
        for off in [Vec3::ZERO, Vec3::new(1.0, 0.0, -0.6), Vec3::new(-1.2, 0.0, 1.0)] {
            let mut w = wake(&[0, 1], CAMPS - 1, 0.0);
            w.face_boss(9);
            (0..240).for_each(|_| w.step([Input::IDLE; 2]));
            let at = AXIS[STAGE] + HATCH;
            w.players[0].as_mut().unwrap().seat(at + off + Vec3::Y * RADIUS, Vec3::X);
            w.level.floor_mut().boss.as_mut().unwrap().hp = 0.0;
            for t in 0..900 {
                if w.finished.is_some() {
                    break;
                }
                // 반은 가만히 있고, 그다음에는 들창 쪽으로 뛰어 본다.
                let cam = w.cameras[0].dir;
                let to = if t < 60 { Vec3::ZERO } else { (at - w.players[0].as_ref().unwrap().pos).with_y(0.0).normalize_or_zero() };
                let stick = glam::Vec2::new(to.dot(cam.cross(Vec3::Y)), to.dot(cam));
                w.step([Input { stick, jump: t > 60 && t % 24 < 12, ..Input::IDLE }, Input::IDLE]);
                let p = w.players[0].as_ref().unwrap();
                assert!(p.pos.y > at.y && (p.ground.is_none() || p.pos.y < at.y + 1.0), "{t} {}", p.pos - at);
                assert!(t < 60 || (p.pos - at).x.abs() > 1.4 || (p.pos - at).z.abs() > 1.2, "{t} {}", p.pos - at);
            }
            assert!(w.finished.is_some(), "{off}");
        }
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
