//! 방 1 "되쌓는 계단"(y 0 → 24 → 30). 탑을 받치는 기둥 하나를 두 나선이 감아 오르고, 한 바퀴를 돌면 기둥 속에서 엇갈려 짝이 오르던 쪽을 오른다.
//! 기둥과 계단은 옛 오르간(`throne::organ`)의 것이고, 꼭대기에서 벽 층계로 건너는 길만 새것이다.

use glam::Vec3;

use super::{AXIS, IN, Lines, SPANS, STAIR, along, around, cross, curve, lane, line, polar, shell, spot};
use crate::camera::{Shot, View, Way};
use crate::level::{Level, Look};
use crate::throne::organ::{BRIDGE, self, stair_at};
use crate::throne::steps::CELL;
use crate::World;

/// 기둥 속의 다리와 꼭대기와 벽 층계가 끝나는 높이.
pub const HEART: f32 = organ::HEART;
pub const CROWN: f32 = organ::CROWN;
pub const TOP: f32 = 30.0;
/// 둥근 벽의 안쪽과 바깥쪽, 그 꼭대기.
pub const WALL: [f32; 2] = [21.5, 22.5];
pub const TALL: f32 = 44.0;
/// 해가 드는 세로 홈의 각과 반폭(도).
pub const CLEFT: [f32; 2] = [27.0, 5.0];
/// 벽 층계의 반지름과, 처음과 끝의 각, 폭의 반.
pub const LEDGE: f32 = 19.5;
pub const CLIMB: [f32; 2] = [216.6, 151.0];
pub const HALF: f32 = 1.8;
/// 기둥 꼭대기의 들보에 걸린 볕뉘의 등.
pub const LAMP: Vec3 = Vec3::new(AXIS[STAIR].x, CROWN + 8.0, 0.0);
/// 한 바퀴의 길이와, 한 사람이 계단에서 걷는 거리.
const LAP: f32 = CELL * 8.0;
pub const LONG: f32 = LAP * 2.0 + CELL * 2.0;

/// 계단의 바깥과 벽 사이로 도는 반지름.
const OUTSIDE: f32 = 17.0;

/// 이 방의 장치가 기억하는 것.
#[derive(Clone, Default, Debug)]
pub struct Works {}

/// 계단의 `s`에서의 자리.
fn tread(side: usize, s: f32) -> Vec3 {
    stair_at(AXIS[STAIR], side, s).0
}

/// 꼭대기에서 벽 층계를 지나 문까지.
pub static BRIDGED: std::sync::LazyLock<Vec<Vec3>> = std::sync::LazyLock::new(|| {
    let flat = [[3.0, 238.3], [8.0, 238.9], [13.0, 241.3], [17.2, 232.4]].map(|[r, a]| spot(STAIR, r, a, CROWN));
    let climb = (0..=6).map(|k| { let t = k as f32 / 6.0; spot(STAIR, LEDGE, CLIMB[0] + (CLIMB[1] - CLIMB[0]) * t, CROWN + (TOP - CROWN) * t) });
    curve(&flat.into_iter().chain(climb).collect::<Vec<_>>(), 6)
});

pub static LINES: Lines = Lines::new(|| {
    (0..2).map(|side| {
        let c = AXIS[STAIR];
        // 2P의 계단은 건너편에서 시작한다. 계단 밖으로 크게 돌아 들어간다.
        let mut road = if side == 0 {
            curve(&[enter().0, spot(STAIR, 17.4, 176.0, 0.0), spot(STAIR, 13.9, 150.0, 0.0), spot(STAIR, 11.4, 128.0, 0.0), tread(0, 0.5), tread(0, 2.0)], 6)
        } else {
            let round = (0..6).map(|k| spot(STAIR, 14.6, 196.0 + k as f32 * 18.4, 0.0));
            curve(&[enter().0, spot(STAIR, 16.4, 181.0, 0.0)].into_iter().chain(round).chain([spot(STAIR, 13.8, 303.0, 0.0), spot(STAIR, 11.6, 305.0, 0.0), tread(1, 0.4), tread(1, 2.0)]).collect::<Vec<_>>(), 6)
        };
        let run = |from: f32, to: f32, side: usize| { let n = ((to - from) / 1.0) as usize; (0..=n).map(move |k| tread(side, from + (to - from) * k as f32 / n as f32)) };
        road.extend(run(3.0, LAP + 1.0, side));
        // 단의 가운데에서 꺾어 기둥 속으로 들어가, 저마다 왼쪽의 다리로 건넌다.
        let z = [-1.0, 1.0][side];
        let x = [-BRIDGE, BRIDGE][side];
        // 문설주에 걸리지 않게 바깥쪽으로 돌아 문의 한가운데로 든다.
        let pass = [6.6, 3.0, -3.0, -6.6].map(|far| c + Vec3::new(x, HEART, z * far));
        let wide = |side: usize, s: f32, by: f32| { let (at, turn) = stair_at(c, side, s); at - turn * Vec3::Z * by };
        let mid = [wide(side, LAP + 1.4, 0.8), wide(side, LAP + 2.8, 0.7)].into_iter().chain(pass).chain([wide(1 - side, LAP + 5.2, 0.7), wide(1 - side, LAP + 6.6, 0.4)]).collect::<Vec<_>>();
        road.extend(curve(&mid, 6));
        let end = LAP * 2.0 + CELL;
        road.extend(run(LAP + 7.0, end, 1 - side));
        if side == 0 {
            road.extend(curve(&[tread(1, end + 0.6), spot(STAIR, 11.4, 238.5, CROWN), BRIDGED[13]], 5));
            road.extend(&BRIDGED[14..]);
        } else {
            road.extend(curve(&[tread(0, end + 0.6), tread(0, end + 2.2), spot(STAIR, 7.4, 32.0, CROWN), spot(STAIR, 2.0, 45.0, CROWN), BRIDGED[3]], 5));
            road.extend(&BRIDGED[4..]);
        }
        line(road)
    }).collect()
});

pub(super) fn enter() -> (Vec3, Vec3) {
    (spot(STAIR, 20.5, 180.0, 0.0), Vec3::X)
}

pub(super) fn out() -> (Vec3, Vec3) {
    super::end(&BRIDGED)
}

pub(crate) fn camps() -> Vec<Vec3> {
    vec![enter().0 + Vec3::X * 4.4, AXIS[STAIR] + Vec3::new(-BRIDGE, HEART, -5.4), spot(STAIR, 6.0, 238.6, CROWN)]
}

pub(crate) fn lanterns() -> Vec<Vec3> {
    vec![spot(STAIR, 17.6, 171.0, 0.0), AXIS[STAIR] + Vec3::new(-2.9, HEART, -4.6), spot(STAIR, 6.0, 215.0, CROWN)]
}

pub(crate) fn lamps() -> Vec<Vec3> {
    // 계단의 등은 기둥의 등걸이에 걸려 발치가 계단의 안쪽 가장자리다. 두 나선에 네 걸음씩 어긋나게 둔다.
    let hooks = (0..2).flat_map(|side| [5.0, 19.0, 33.0, 47.0, 61.0, 77.0, 91.0, 105.0, 119.0, 133.0].map(|s| { let (at, turn) = stair_at(AXIS[STAIR], side, s); at + turn * Vec3::Z * 1.7 }));
    let heart = [AXIS[STAIR] + Vec3::new(2.9, HEART, 4.6)];
    let foot = [150.0, 210.0, 250.0, 290.0, 320.0].map(|a| spot(STAIR, 17.4, a, 0.0));
    let wall = along(&BRIDGED[18..], 8.0, -HALF + 0.3);
    hooks.chain(heart).chain(foot).chain([spot(STAIR, 6.6, 60.0, CROWN)]).chain(wall).collect()
}

pub(crate) fn level(l: &mut Level) {
    let c = AXIS[STAIR];
    l.disc(c, WALL[1], 0.0, 1.0);
    shell(l, c, WALL, [-1.0, TALL], &[]);
    organ::core(l, c);
    organ::heart(l, c);
    // 기둥 속의 길 옆은 한 걸음 꺼져 있었다. 바닥을 맞추어 발이 빠지지 않게 한다.
    // 낮은 옆벽 위에는 올라서지 못한다.
    for (from, to) in [(-7.2, -3.3), (3.3, 7.2)] {
        l.wall(c + Vec3::new(from, HEART + 2.2, -4.6), c + Vec3::new(to, CROWN - 1.0, 4.6), Look::Unseen);
    }
    for (x, z) in [(-1.0f32, -1.0f32), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
        let (a, b) = (c + Vec3::new(x * 3.3, HEART - 1.0, z * 4.6), c + Vec3::new(x * 5.6, HEART, z * 6.8));
        l.wall(a.min(b), a.max(b), Look::Stage);
    }
    organ::flights(l, c, STAIR, false);
    // shortcut: 두 사람의 길을 모두 걸은 모습으로 세운다, 계단을 짓는 갈래가 이 줄을 지우고 뒤의 널이 물러나게 한다
    l.switches.iter_mut().filter(|s| s.group == STAIR).for_each(|s| s.on_until = u32::MAX);
    lane(l, &BRIDGED[6..], HALF);
    let [west, east] = SPANS[STAIR];
    let low = |y: f32| Vec3::new(west - 1.0, y, -24.0);
    // 머리 위로 짝의 계단이 지난다. 눈이 그 밑에 들게 낮춘다. 기둥 속과 꼭대기에서는 가까이 붙는다.
    let close = Shot { back: 5.4, up: 2.2, ..IN };
    l.shot(c + Vec3::new(-4.6, HEART - 1.0, -7.4), c + Vec3::new(4.6, HEART + 6.0, 7.4), View::Chase { way: Way::Stairs(&LINES), shot: close });
    // 단에서 뛰어올라도 여섯 길 위의 짝의 계단을 따라 돌지 않게 단 높이의 길만 본다.
    for z in [-1.0f32, 1.0] {
        l.shot(c + Vec3::new(-4.6, HEART - 0.6, (z * 10.0) - 3.5), c + Vec3::new(4.6, HEART + 5.6, (z * 10.0) + 3.5), View::Chase { way: Way::Stairs(&LANDINGS), shot: Shot { back: 6.8, up: 2.7, ..IN } });
    }
    l.shot(low(-2.0), Vec3::new(east + 1.0, 60.0, 24.0), View::Chase { way: Way::Stairs(&LINES), shot: Shot { back: 6.8, up: 2.7, ..IN } });
    // 홈의 빛을 따라 기둥 꼭대기의 흰 등까지 올려다본다.
    l.floor_mut().reveals.push((STAIR, View::Rail { run: [Vec3::ZERO; 2], eye: [c + around(17.0, 200.0, 9.0), c + around(20.0, 183.0, 4.0)], look: [LAMP - Vec3::Y * 2.0, c + Vec3::Y * 9.0], lens: 64.0 }));
}

/// 두 길에서 기둥 속의 다리와 그 앞뒤의 단만.
static LANDINGS: Lines = Lines::new(|| LINES.iter().map(|[road, _]| line(road.iter().copied().filter(|p| (p.y - HEART).abs() < 1.5).collect())).collect());

pub(crate) fn step(w: &mut World) {
    crate::throne::steps::step(w);
    // 짝은 기둥의 건너편에서 같은 높이를 오른다.
    super::beside_me(w, STAIR);
    // shortcut: 뒤의 계단은 아직 접히지 않는다, 계단을 짓는 갈래가 첫 칸이 접히는 틱으로 이 말을 옮긴다
    if w.players.iter().flatten().any(|p| p.ground.is_some() && p.pos.y > 3.0) {
        crate::keep::tale::call(w, super::tale::FOLDS);
    }
    cross(w, STAIR);
}

/// 계단 밖의 마루에 내려선 사람이 첫 단의 발치로 돌아가는 쪽. 오르는 계단의 옆구리를 밀지 않게 계단 밖으로 돌아간다.
pub(super) fn back(road: &[Vec3], feet: Vec3) -> Option<Vec3> {
    let flat = &road[..road.iter().take_while(|p| p.y < 0.05).count()];
    let (n, near) = crate::camera::nearest(flat, feet);
    if feet.y > 0.05 || flat.len() == road.len() || near.distance(feet) < 0.5 || crate::glass::on_level(road, feet).0 < 0.5 {
        return None;
    }
    let ([r, a], [_, b]) = (polar(STAIR, feet), polar(STAIR, near));
    let turn = (b - a + 180.0).rem_euclid(360.0) - 180.0;
    if turn.abs() < 12.0 {
        // 멀리 겨누면 모퉁이를 질러 층계의 옆구리로 든다. 한 걸음 앞만 겨눈다.
        let ahead = flat[n + 1..].iter().find(|p| p.distance(near) > 1.0).unwrap_or(&flat[flat.len() - 1]);
        return (*ahead - feet).with_y(0.0).try_normalize();
    }
    let out = around(1.0, a, 0.0);
    (Vec3::Y.cross(out) * turn.signum() + out * ((OUTSIDE - r) * 0.5).clamp(-1.0, 1.0)).try_normalize()
}

#[cfg(test)]
mod tests {
    use super::super::tests::{places, run, wake};
    use super::*;

    /// 마루의 어디에 섰든 앞만 눌러 첫 단에 오른다. 계단의 옆구리를 끝없이 밀지 않는다.
    #[test]
    fn forward_alone_finds_the_first_step() {
        for (me, a, r) in (0..2).flat_map(|i| (0..36).flat_map(move |a| [12.7, 13.5, 17.0].map(|r| (i, a as f32 * 10.0, r)))) {
            let mut w = wake(&[me], 2, 0.0);
            w.reveal = None;
            let at = spot(STAIR, r, a, crate::RADIUS);
            if w.level.blocks.iter().any(|b| b.solid() && b.push_out(at + Vec3::Y * 0.1, 0.4).is_some()) {
                continue;
            }
            w.players[me].as_mut().unwrap().seat(at, Vec3::X);
            w.cut_cameras();
            assert!(run(&mut w, 60 * 20, |_, _| super::super::forward(), |w| w.players[me].as_ref().unwrap().pos.y > 2.0), "{me} {a} {r} {:?}", places(&w));
        }
    }

    /// 접는 길은 다 걸은 뒤에도 값을 따라 움직이고, 굳는 길은 그렇지 않다.
    #[test]
    fn a_folding_cell_follows_its_value() {
        let mut w = wake(&[0], 2, 0.0);
        let lanes = &mut w.level.floor_mut().throne.lanes;
        let n = lanes.iter().position(|l| l.rank == Some(3) && l.coil.is_some_and(|c| c.rise > 0.0)).unwrap();
        lanes[n].folds = Some(1.0);
        let set = lanes[n].parts[0].0;
        for goal in [1.0, 0.0, 1.0] {
            w.level.floor_mut().throne.lanes[n].folds = Some(goal);
            (0..90).for_each(|_| w.step([crate::Input::IDLE; 2]));
            assert_eq!(w.level.floor_mut().sets[set].value, goal);
        }
    }
}
