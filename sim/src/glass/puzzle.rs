//! 방 1 "조각 맞추는 방"(h 15 → 떨어짐). 둥근 바닥은 물집의 덮개다. 벽의 빛추 넷이 덮개를 매단 사슬을 하나씩 풀고, 넷째가 풀리면 둘이 함께 떨어진다.
// shortcut: 빛추 넷 대신 가운데의 스위치 하나가 덮개를 연다, 고리와 거울을 지을 때 `level`의 `KEY` 스위치를 `lock` 넷으로 바꾼다

use std::sync::LazyLock;

use glam::Vec3;

use super::{AXIS, PUZZLE, SPANS, flume, line, shell, spot};
use crate::camera::View;
use crate::level::{Level, Look, SwitchKind};
use crate::{Input, RADIUS, World};

/// 이 방의 장치가 기억하는 것.
#[derive(Clone, Default, Debug)]
pub struct Works {
    /// 덮개를 이루는 상자들.
    pub lid: Vec<usize>,
    /// 네 사슬이 다 풀린 틱.
    pub loosed: Option<u32>,
    /// 덮개가 갈라져 바닥이 없다.
    pub open: bool,
}

/// 네 빛추가 함께 푸는 번호.
pub const KEY: usize = 30;
/// 바닥의 높이.
pub const FLOOR: f32 = 15.0;
/// 가운데 단, 고리의 안팎, 둘레의 안쪽, 한 단 높은 자리의 안쪽, 벽의 반지름. 옛 `crystal::moon`과 같다.
pub const DAIS: f32 = 4.4;
pub const RING: [f32; 2] = [4.7, 8.8];
pub const RIM: f32 = 10.3;
pub const TIER: f32 = 13.6;
pub const WALL: f32 = 17.2;
/// 한 단 높은 자리와 서쪽 문턱의 높이.
pub const STEP: f32 = 0.9;
pub const SILL: f32 = 1.4;
/// 사슬이 풀리고 덮개가 갈라지기까지 서로 쳐다볼 틈.
pub const HUSH: u32 = 40;
/// 이보다 낮아지면 물집으로 넘어간다. 모두가 앞의 높이를 지나거나, 한 사람이라도 뒤의 높이에 닿았을 때다.
const UNDER: [f32; 2] = [7.0, 4.0];

pub static LINES: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| vec![line(vec![spot(PUZZLE, 15.4, 180.0, FLOOR + SILL), spot(PUZZLE, 13.3, 180.0, FLOOR + SILL), spot(PUZZLE, 10.6, 180.0, FLOOR), AXIS[PUZZLE] + Vec3::Y * FLOOR])]);
pub static ROAD: LazyLock<&'static [Vec3]> = LazyLock::new(|| &LINES[0][0]);

pub(super) fn enter() -> (Vec3, Vec3) {
    (spot(PUZZLE, 16.4, 180.0, FLOOR + SILL), Vec3::X)
}

/// 덮개의 구멍. 걸어서 지나는 문이 아니라 `step`이 넘긴다.
pub(super) fn out() -> (Vec3, Vec3) {
    (AXIS[PUZZLE] + Vec3::Y * UNDER[0], Vec3::X)
}

pub(crate) fn camps() -> Vec<Vec3> {
    vec![spot(PUZZLE, 14.8, 180.0, FLOOR + SILL)]
}

pub(crate) fn lanterns() -> Vec<Vec3> {
    vec![spot(PUZZLE, 15.6, 173.5, FLOOR + SILL)]
}

pub(crate) fn lamps() -> Vec<Vec3> {
    // 빛추의 곁이고, 넷 다 벽에 붙어 덮개가 꺼져도 남는다.
    [140.0, 60.0, -40.0, -140.0].map(|a| spot(PUZZLE, 16.4, a, FLOOR + STEP)).into()
}

pub(crate) fn level(l: &mut Level) {
    let middle = AXIS[PUZZLE] + Vec3::Y * FLOOR;
    shell(l, PUZZLE, [WALL, WALL + 1.0], [2.0, 32.0], &[]);
    let mut lid = l.disc(middle, TIER + 0.3, 0.0, 0.5);
    lid.extend(l.disc(middle + Vec3::Y * STEP, WALL + 0.4, TIER, 1.4));
    // 서쪽 문턱과 안으로 내려가는 네 단.
    for n in 0..4 {
        let (low, k) = (n as f32 * 0.35, n as f32 * 0.7);
        let edge = [spot(PUZZLE, if n == 0 { WALL } else { 13.9 - k }, 180.0, 0.0), spot(PUZZLE, 13.2 - k, 180.0, 0.0)];
        lid.push(l.wall(edge[0].with_y(FLOOR - 0.4) - Vec3::Z * 2.0, edge[1].with_y(FLOOR + SILL - low) + Vec3::Z * 2.0, Look::Stage));
    }
    l.switch(SwitchKind::Touch, KEY, middle + Vec3::Y * 0.5);
    // 덮개가 갈라지는 것은 이 방의 화면이 그대로 보고 있다.
    l.beat(KEY, 0, View::fixed(middle, middle + Vec3::X));
    l.floor_mut().glass.puzzle.lid = lid;
    let [west, east] = SPANS[PUZZLE];
    let v = Vec3::new;
    // 한 화면으로 판을 통째로 내려다본다. 옛 달의 방과 같은 눈이다.
    l.both(v(west - 6.0, -20.0, -30.0), v(east + 6.0, 60.0, 30.0), View::fixed(middle + v(0.0, 29.0, 21.0), middle + v(0.0, 0.0, -0.8)));
}

/// 덮개가 갈라져 모두 떨어지는 중인지. 그동안에는 등의 줄이 받지 않는다.
pub(crate) fn open(w: &World) -> bool {
    w.room() == Some(PUZZLE) && w.level.floor.as_ref().is_some_and(|f| f.glass.puzzle.open)
}

pub(crate) fn step(w: &mut World) {
    let tick = w.tick;
    let on = w.level.group_on(KEY, tick);
    let works = &mut w.level.floor_mut().glass.puzzle;
    if on && works.loosed.is_none() {
        works.loosed = Some(tick);
    }
    if !works.open && works.loosed.is_some_and(|t| tick >= t + HUSH) {
        works.open = true;
        let lid = works.lid.clone();
        lid.into_iter().for_each(|n| w.level.blocks[n].remove());
        // 돌아올 바닥이 없으므로 아래의 첫 이정표를 자리로 삼는다.
        for (p, side) in w.players.iter_mut().zip([-0.8, 0.8]) {
            let Some(p) = p else { continue };
            p.safe = flume::camps()[0] + Vec3::new(side, RADIUS, 0.0);
        }
    }
    if !w.level.floor_mut().glass.puzzle.open {
        return;
    }
    let mut feet = w.players.iter().flatten().filter(|p| p.active()).map(|p| p.pos.y).collect::<Vec<_>>();
    feet.sort_by(f32::total_cmp);
    if feet.last().is_some_and(|y| *y < UNDER[0]) || feet.first().is_some_and(|y| *y < UNDER[1]) {
        w.go(crate::shop::Way::Passage(PUZZLE, 1), Vec3::INFINITY, Vec3::X);
    }
}

pub(crate) fn bot(_: &World, _: usize) -> Option<Input> {
    None
}

/// 앞만 누르는 사람이 여기서 장치를 기다리는지. 멎은 화면이라 앞이 길이 아니므로 방 전체가 장치다.
#[cfg(test)]
pub(crate) fn waits(_: &World, _: usize) -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::glass::tests::{ALL, wake};

    /// 바닥이 꺼지는 순간 어디에 있었든(가운데, 둘레, 벽 끝, 문턱, 허공) 열 셈 안에 모두 물집에 선다. 떨어진 것으로 세지 않는다.
    #[test]
    fn everyone_falls_together() {
        let spots = [spot(PUZZLE, 1.0, 0.0, FLOOR), spot(PUZZLE, 12.0, 90.0, FLOOR), spot(PUZZLE, 16.4, 45.0, FLOOR + STEP), spot(PUZZLE, 16.0, 180.0, FLOOR + SILL), spot(PUZZLE, 9.0, 270.0, FLOOR + 3.0)];
        for who in ALL {
            for (n, from) in spots.into_iter().enumerate() {
                for hold in [Input::IDLE, Input { jump: true, special: true, ..Input::IDLE }] {
                    let mut w = wake(who, 2, 0.0);
                    w.level.switches.iter_mut().filter(|s| s.group == KEY).for_each(|s| s.on_until = u32::MAX);
                    (0..HUSH).for_each(|_| w.step([Input::IDLE; 2]));
                    for (k, &i) in who.iter().enumerate() {
                        let at = if k == 0 { from } else { spots[(n + 2) % spots.len()] };
                        w.players[i].as_mut().unwrap().seat(at + Vec3::Y * RADIUS, Vec3::X);
                    }
                    let mut ticks = 0;
                    while w.room() != Some(flume::ROOM) || w.fade.is_some() {
                        w.step([0, 1].map(|i| if who.contains(&i) { hold } else { Input::IDLE }));
                        ticks += 1;
                        assert!(ticks < 600, "{who:?} {n} {:?}", w.players.iter().flatten().map(|p| p.pos).collect::<Vec<_>>());
                        assert!(w.players.iter().flatten().all(|p| p.active()), "{who:?} {n} 등의 줄이 받았다 {ticks} {:?}", w.players.iter().flatten().map(|p| p.pos).collect::<Vec<_>>());
                    }
                    (0..90).for_each(|_| w.step([Input::IDLE; 2]));
                    for &i in who {
                        let p = w.players[i].as_ref().unwrap();
                        assert!(p.active() && p.ground.is_some() && p.pos.distance(AXIS[flume::ROOM] + Vec3::Y * flume::POOL) < 5.0, "{who:?} {n} {}", p.pos);
                    }
                    assert_eq!((w.falls, w.faints), (0, 0));
                }
            }
        }
    }

    /// 꺼진 바닥 위로 되돌아오는 사람이 없다. 방울에 싸여 있던 사람도 물집의 이정표에서 깬다.
    #[test]
    fn nobody_is_put_back_on_the_missing_floor() {
        let mut w = wake(&[0, 1], 2, 0.0);
        w.level.switches.iter_mut().filter(|s| s.group == KEY).for_each(|s| s.on_until = u32::MAX);
        (0..HUSH - 5).for_each(|_| w.step([Input::IDLE; 2]));
        w.players[1].as_mut().unwrap().catch(false);
        (0..300).for_each(|_| w.step([Input::IDLE; 2]));
        assert!(w.players.iter().flatten().all(|p| p.active() && p.ground.is_some() && p.pos.x > SPANS[flume::ROOM][0]), "{:?}", w.players.iter().flatten().map(|p| p.pos).collect::<Vec<_>>());
    }
}
