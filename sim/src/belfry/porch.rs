//! 방1 "벙어리 종의 현관"(구역 0, y 0 → 7)과, 꼭대기를 돌아 윗문으로 돌아온 길.
//!
//! 무너진 둑길을 갈고리로 건너 탑에 든다. 종을 사이에 두고 두 계단이 갈라져 오르고 M1에서 만난다.
//! 돌아와서는 `R` 윗마루로 내려서서 그 계단을 내려가, 바닥을 가로질러 큰 문으로 간다.
// shortcut: 두 계단이 처음부터 다 서 있고 종은 내려앉은 채 움직이지 않는다, 접히는 계단을 지을 때 바꾼다

use std::sync::LazyLock;

use glam::Vec3;

use super::{AXIS, FLIGHT, HALF, IN, LANE, PEAL, PORCH, SHAFT, UPPER, WALL, arc, bridge, cross, curve, deck, flight, flights, lanes, line, meet, shell, spot, stairs, turn};
use crate::camera::{Act, Shot, View, Way, Zone};
use crate::level::{Hook, Level, Look, SwitchKind};
use crate::roof::board;
use crate::rpg::Skill;
use crate::{Input, RADIUS, World};

/// 이 방의 장치가 기억하는 것.
#[derive(Clone, Default, Debug)]
pub struct Works {
    /// 꼭대기를 돌아온 뒤의 화면으로 바꿨다.
    back: bool,
}

/// 갈고리를 배우는 구슬의 스위치 번호.
const ORB: usize = 0;
/// 회랑(각, 각, 높이)과 계단이 시작하는 각과 높이. 오른쪽 나선의 것이다.
pub const LANES: [[f32; 3]; 1] = [[270.0, 360.0, 7.0]];
pub const FLIGHTS: [[f32; 2]; 1] = [[222.0, 0.0]];
/// 윗문 밑에서 회랑이 벽까지 넓은 데의 두 각.
pub const BROAD: [f32; 2] = [285.0, 330.0];
/// 둑길의 반폭과, 끊긴 데의 두 끝과, 그 사이의 고리.
pub const BANK: f32 = 2.4;
const NEAR: Vec3 = Vec3::new(-53.0, 0.0, 8.0);
const FAR: Vec3 = Vec3::new(-29.5, 0.0, -1.5);
pub const RING: Vec3 = Vec3::new(-39.5, 6.5, 2.5);

/// 둑길의 두 토막. 끊긴 데의 바깥과 안쪽이다.
pub static BANKS: LazyLock<[Vec<Vec3>; 2]> = LazyLock::new(|| {
    let on = |points: &[Vec3]| curve(&points.iter().map(|p| AXIS[PORCH] + *p).collect::<Vec<_>>(), 6);
    let v = Vec3::new;
    [on(&[v(-62.0, 0.0, 17.5), v(-58.5, 0.0, 12.0), NEAR]), on(&[FAR, v(-26.0, 0.0, -1.7), v(-22.0, 0.0, -0.5), v(-18.0, 0.0, 0.0)])]
});

/// 둑길에서 갈려 오르는 두 길. 혼자면 왼쪽으로 간다.
pub static LINES: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| {
    let [out, near] = &*BANKS;
    [-1.0, 1.0].map(|side| {
        let a = |a: f32| side * a;
        let up = flight(PORCH, side, FLIGHTS[0][0], 0.0);
        let mut road = [out.clone(), near.clone()].concat();
        // 문에서 곧장 들어선 다음에 갈라져야 벽 속에서 화면이 돌지 않는다.
        road.extend(curve(&[[16.0, 180.0], [14.2, 181.2], [12.9, 186.0], [12.8, 193.0], [13.7, 204.0], [15.2, 214.0], [LANE, FLIGHTS[0][0] - 1.0]].map(|[r, at]| spot(PORCH, r, a(at), 0.0)), 5));
        road.extend(up);
        road.extend(arc(PORCH, LANE, [a(FLIGHTS[0][0] + FLIGHT + 2.0), a(346.0)], [7.0; 2]));
        road.push(spot(PORCH, WALL, 0.0, 7.0));
        line(road)
    }).into()
});
pub static ROAD: LazyLock<&'static [Vec3]> = LazyLock::new(|| &LINES[0][0]);

/// 윗문으로 돌아와 큰 문까지.
pub static BACK: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| {
    let at = |[r, a]: [f32; 2]| spot(PORCH, r, a, 0.0);
    let [foot, top] = flight(PORCH, 1.0, FLIGHTS[0][0], 0.0);
    // 턱에서 벽을 따라 옆으로 내려선다. 통 쪽으로 곧장 나서면 등이 벽에 닿아 화면이 발밑만 본다.
    let mut road = vec![spot(PORCH, 20.0, UPPER[0], UPPER[1]), spot(PORCH, 19.8, 310.4, UPPER[1]), spot(PORCH, 19.6, 308.0, 7.0), spot(PORCH, 18.7, 299.0, 7.0), spot(PORCH, 17.0, 290.0, 7.0)];
    road.extend(arc(PORCH, LANE, [283.0, 272.0], [7.0; 2]));
    road.extend([top, foot]);
    road.extend(curve(&[[16.3, 215.0], [15.5, 206.0], [13.4, 194.0], [10.8, 172.0], [9.5, 125.0], [12.0, 60.0], [15.5, 20.0], [21.0, 0.0]].map(at), 6));
    vec![line(road)]
});

/// 처음부터 끊긴 데까지는 멀찍이 물러서서 고리와 건너편과 종을 함께 담는다.
const ACROSS: Shot = Shot { back: 9.6, up: 4.7, ..IN };

/// 0은 둑길, 1은 갈림, 마지막은 돌아온 윗문이다.
pub(crate) fn camps() -> Vec<Vec3> {
    vec![AXIS[PORCH] + Vec3::new(-60.0, 0.0, 15.0), spot(PORCH, 15.1, 180.0, 0.0), spot(PORCH, 16.6, 302.0, 7.0)]
}

pub(crate) fn lanterns() -> Vec<Vec3> {
    vec![AXIS[PORCH] + Vec3::new(-61.6, 0.0, 12.8), spot(PORCH, 19.8, 191.0, 0.0), spot(PORCH, 20.3, 292.0, 7.0)]
}

/// 켜진 등의 발. 두 문의 양옆과 갈림이다.
pub(crate) fn lamps() -> Vec<Vec3> {
    let doors = [(-10.0, 7.0), (10.0, 7.0), (-9.0, 0.0), (9.0, 0.0), (170.0, 0.0)];
    doors.map(|(a, y)| spot(PORCH, 20.3, a, y)).into()
}

pub(crate) fn level(l: &mut Level) {
    let v = Vec3::new;
    let axis = AXIS[PORCH];
    shell(l, PORCH, &[[180.0, 0.0]], |_| 60.0);
    l.disc(axis, WALL + 0.5, 0.0, 2.0);
    // 내려앉은 큰 종
    l.disc(axis, 3.4, 5.4, 5.4);
    lanes(l, PORCH, &LANES);
    flights(l, PORCH, FLIGHTS[0]);
    bridge(l, PORCH, 1, SHAFT);
    // 윗문의 턱과, 거기서 내려서는 윗마루. 회랑이 벽까지 넓다.
    deck(l, PORCH, [LANE + HALF, WALL + 0.2], BROAD, 7.0);
    l.blocks.push(crate::level::Block { center: spot(PORCH, 20.2, UPPER[0], 8.0), half: v(1.2, 1.0, 1.9), rot: turn(UPPER[0]), look: Look::Stage });
    for bank in &*BANKS {
        for pair in bank.windows(2) {
            let n = board(l, [pair[0], pair[1]], BANK, 0.25, Look::Stage);
            // 둑은 골짜기 바닥에서부터 쌓여 있다.
            let b = &mut l.blocks[n];
            (b.half.y, b.center.y) = (6.0, -6.0);
        }
    }
    l.hooks.push(Hook { pos: axis + RING, group: None });
    l.switch(SwitchKind::Orb(Skill::Hook), ORB, axis + v(-58.0, 1.4, 11.3));
    // 고리를 타고 건너는 동안에는 눈이 둑길 뒤에 남아 고리와 건너편과 문을 함께 담는다. 몸을 따라가면 탑의 벽만 찬다.
    // 기중기의 기둥은 눈과 몸 사이에 들지 않게 왼쪽에 둔다. 보는 쪽이 곧 앞이라, 앞만 눌러도 건너편의 가운데로 떨어지는 쪽을 본다. 몸이 높이 뜨므로 위쪽 상태판에 숨지 않게 위를 넉넉히 비추고, 건너편에 발이 닿으면 다시 등 뒤로 온다.
    let away = |from: Vec3, to: Vec3, eye: [Vec3; 2], look: [Vec3; 2]| View::Rail { run: [axis + from, axis + to], eye: eye.map(|p| axis + p), look: look.map(|p| axis + p), lens: 66.0 };
    let swing = away(NEAR, FAR, [v(-62.5, 7.0, 13.5), v(-52.0, 9.0, 12.0)], [v(-30.0, 9.0, 0.0), v(-21.0, 15.5, 5.0)]);
    let fall = away(FAR, v(-23.0, 0.0, 0.0), [v(-52.0, 9.0, 12.0), v(-46.0, 7.5, 7.5)], [v(-21.0, 15.5, 5.0), v(-21.0, 6.0, 9.5)]);
    for (low, high, view) in [(v(-53.5, -6.0, -14.0), v(-30.5, 40.0, 20.0), swing), (v(-30.5, 1.6, -14.0), v(-21.0, 40.0, 14.0), fall)] {
        l.floor_mut().zones.push(Zone { low: axis + low, high: axis + high, view, act: Act::Keep });
    }
    meet(l, PORCH, 1);
    // 갈림에 들기 전에는 어느 쪽을 보고 있었든 탑 안이 앞이다.
    l.shot(axis + v(-24.0, -3.0, -3.0), axis + v(-14.6, 9.0, 3.0), View::Chase { way: Way::Line(Vec3::X), shot: IN });
    l.shot(v(-10.0, -12.0, -60.0), v(axis.x - WALL - 1.0, 60.0, 60.0), View::Chase { way: Way::Stairs(&LINES), shot: ACROSS });
    stairs(l, PORCH, &LINES, IN);

    // 묶인 문에서 켜진 문으로 눈을 들었다가 깨어난 사람의 등 뒤로 돌아온다.
    let wake = camps()[0] + Vec3::Y * RADIUS;
    let play = View::Chase { way: Way::Stairs(&LINES), shot: ACROSS };
    let play = play.pose(wake, play.dir(wake));
    l.floor_mut().reveals.push((PORCH, View::Rail { run: [Vec3::ZERO; 2], eye: [axis + v(-50.0, 7.5, 8.5), play.eye], look: [axis + v(-23.0, 5.0, 0.0), play.target], lens: play.lens }));
}

pub(crate) fn step(w: &mut World) {
    let floor = w.level.floor_mut();
    if !floor.visited[PEAL] {
        return cross(w, PORCH);
    }
    turn_back(w);
    // 앞쪽의 이정표를 다시 스쳐도 돌아온 자리에서 이어 한다.
    let camp = &mut w.level.floor_mut().camp;
    *camp = (*camp).max(Some(super::RETURN));
    cross(w, super::LAST);
}

/// 종탑에 들어선 다음부터 이 방의 화면은 돌아오는 길을 본다. 윗문을 지나는 순간에 이미 바뀌어 있어야 등지고 서지 않는다.
pub(crate) fn turn_back(w: &mut World) {
    let floor = w.level.floor_mut();
    if std::mem::replace(&mut floor.belfry.porch.back, true) {
        return;
    }
    let [west, east] = super::SPANS[PORCH];
    floor.zones.insert(0, Zone { low: v3(west - 6.0, -12.0), high: v3(east + 6.0, 90.0), view: View::Chase { way: Way::Stairs(&BACK), shot: IN }, act: Act::Near });
    w.cameras.iter_mut().for_each(|c| (c.zone, c.cut) = (None, true));
}

fn v3(x: f32, y: f32) -> Vec3 {
    Vec3::new(x, y, if y < 0.0 { -60.0 } else { 60.0 })
}

/// 끊긴 데에서 고리에 걸 때인지. 배운 다음 끝에 가까이 와야 쏜다.
pub(crate) fn hooks(w: &World, i: usize) -> bool {
    let Some(p) = &w.players[i] else { return false };
    let edge = AXIS[PORCH] + NEAR;
    w.room() == Some(PORCH) && w.can(Skill::Hook) && !p.held.special && p.hook.is_none() && p.pos.x < edge.x + 2.0 && (p.pos - edge).length() < 3.0 && w.pick_hook(p.pos, p.facing).is_some()
}

pub(crate) fn bot(_: &World, _: usize) -> Option<Input> {
    None
}

/// 앞만 누르는 사람이 여기서 장치를 기다리는지. 태엽이나 짝이 있어야 지나는 데를 지으면 그 앞에 선 동안 `true`다.
#[cfg(test)]
pub(crate) fn waits(_: &World, _: usize) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::belfry::tests::{run, wake};

    /// 끊긴 데는 두 번 뛰어서는 건너지 못하고, 갈고리로는 점프 없이 건너편에 내려선다.
    #[test]
    fn only_the_hook_crosses_the_gap() {
        for hook in [false, true] {
            let mut w = wake(&[0], 0, 0.0);
            let crossed = run(&mut w, 60 * 14, |w, i| {
                let input = crate::belfry::forward(w, i);
                let over = w.players[i].as_ref().is_some_and(|p| p.pos.x > (AXIS[PORCH] + NEAR).x);
                Input { special: input.special && hook, jump: input.jump && !(hook && over), ..input }
            }, |w| w.players[0].as_ref().unwrap().pos.x > (AXIS[PORCH] + FAR).x + 1.0);
            assert_eq!(crossed, hook);
        }
    }

    /// 윗문으로 돌아온 사람은 앞의 이정표를 스쳐도 돌아온 자리를 잃지 않고, 저장하고 이어도 큰 문이 열려 있다.
    #[test]
    fn the_way_back_is_kept() {
        let mut w = wake(&[0, 1], crate::belfry::RETURN, 0.0);
        w.step([Input::IDLE; 2]);
        w.players[0].as_mut().unwrap().seat(camps()[1] + Vec3::Y * RADIUS, Vec3::X);
        (0..10).for_each(|_| w.step([Input::IDLE; 2]));
        assert_eq!(w.level.floor_mut().camp, Some(crate::belfry::RETURN));
        let mut again = World::new(Level::of(crate::castle::Place::Hub));
        w.party.cleared.push(crate::castle::Place::Roof);
        assert!(again.restore(&w.save()));
        (again.story, again.drain) = (false, false);
        (0..2).for_each(|i| again.join(i));
        assert!(run(&mut again, 60 * 30, |w, i| w.bot(i), |w| w.room() == Some(crate::belfry::DIAL)));
    }

    #[test]
    fn the_ring_is_in_reach_of_the_brink() {
        let off = AXIS[PORCH] + RING - (AXIS[PORCH] + NEAR + Vec3::Y * RADIUS);
        assert!(off.length() < 17.0, "{}", off.length());
    }
}
