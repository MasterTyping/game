//! 방 0 "높은 회랑"(h 18 → 21, 돌아와서 21 → 16). 빈 빛우물을 사이에 두고 갈라져 오르며, 제 앞의 유리를 깨어 짝의 창살을 연다.
//!
//! φ는 서쪽 갈래에서 제 비탈을 따라 잰 각이고(도), `side`는 북쪽 비탈이 1, 남쪽이 -1이다. 두 비탈은 거울상이다.
//! 유리막 뒤의 거울이 늘 달빛을 우물 너머로 보내고 있다. 유리가 막고 선 동안 빛은 거기서 멎는다. 깨지면 건너편 빛추까지 나아가 그쪽 창살을 연다.

use std::sync::LazyLock;

use glam::Vec3;

use super::{CATCH, GALLERY, IN, LAST, ROSE, arc, beside, cross, curve, deck, fixed, grate, lane, line, lock, pane, polar, rail, shell, spot, stairs, stop, turn};
use crate::level::{Level, Look, SwitchKind};
use crate::rooms::Bot;
use crate::rpg::Skill;
use crate::{Input, World};

/// 이 방의 장치가 기억하는 것.
#[derive(Clone, Default, Debug)]
pub struct Works {
    /// 되던지는 거울 넷이 `Floor::crystal::lamps`에서 시작하는 차례.
    pub first: usize,
}

/// 비탈의 가운데 반지름과 반폭, 우물 쪽 격자의 반지름과 높이, 바깥벽의 안팎.
pub const RAMP: f32 = 14.0;
pub const HALF: f32 = 2.0;
/// 격자는 두 번 뛴 높이보다 1 높다. 낮추면 우물로 뛰어 유리와 창살을 돌아간다.
pub const LATTICE: [f32; 2] = [12.0, 7.0];
pub const WALL: [f32; 2] = [16.4, 17.4];
/// 서쪽 갈래에서 격자가 트인 φ.
pub const OPEN: f32 = 14.0;
/// 유리막과 창살의 높이. 그 위는 홍예의 돌이 막는다.
pub const HIGH: f32 = 5.0;
/// 짝마다 유리막, 거울, 건너편 빛추, 창살의 φ.
pub const PAIRS: [[f32; 4]; 2] = [[30.0, 36.0, 62.0, 67.0], [105.0, 99.0, 147.0, 152.0]];
/// 빛이 꺾이는 데와 빛추의 바닥에서 잰 높이와 반지름.
pub const MIRROR: [f32; 2] = [15.4, 1.3];
pub const EYE: [f32; 2] = [11.6, 1.7];
/// 빛추와 창살의 번호. `LOCKS + 2 * 짝 + (남쪽이면 1)`이다.
pub const LOCKS: usize = 10;
const ORB: usize = 20;
/// 돌아온 쪽에서만 열리는 창살의 번호와 각.
pub const INNER: usize = 21;
pub const BARS: f32 = 10.8;
/// 발코니의 안팎 반지름과 남북 끝의 각.
pub const BALCONY: [f32; 2] = [17.0, 21.0];
/// 돌아온 층계의 두 끝의 각.
pub const RETURN: [f32; 2] = [19.0, 62.0];

/// 비탈의 높이. 갈래에서는 회랑과, 홍예 앞에서는 발코니와 같은 높이로 편평하다. 비탈의 옆모서리가 턱이 되면 몸이 걸린다.
pub fn height(phi: f32) -> f32 {
    18.0 + 3.0 * ((phi - FORK) / (FLAT - FORK)).clamp(0.0, 1.0)
}

pub fn at(side: f32, phi: f32, r: f32, up: f32) -> Vec3 {
    spot(GALLERY, r, 180.0 - side * phi, height(phi) + up)
}

pub fn group(pair: usize, side: f32) -> usize {
    LOCKS + 2 * pair + usize::from(side < 0.0)
}

/// 서쪽 회랑. 끝이 갈래다.
pub static HALL: LazyLock<Vec<Vec3>> = LazyLock::new(|| curve(&[[-383.0, 11.0], [-376.5, 10.0], [-369.5, 6.2], [-364.5, 1.6], [-360.0, 0.0]].map(|[x, z]| Vec3::new(x, 18.0, z)), 6));

fn ramp(side: f32, r: f32, [from, to]: [f32; 2]) -> Vec<Vec3> {
    let count = ((to - from) / 4.0).ceil() as usize;
    (0..=count).map(|k| at(side, from + (to - from) * k as f32 / count as f32, r, 0.0)).collect()
}

pub static LINES: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| {
    [1.0, -1.0].map(|side| {
        // 갈래에서 두 길이 차츰 벌어져야 화면이 어느 쪽으로든 부드럽게 따라 돈다.
        let mut road: Vec<Vec3> = HALL.iter().copied().filter(|p| p.x < -364.0).collect();
        road.extend([[-362.5, 0.6 - 0.9 * side], [-360.9, -2.4 * side]].map(|[x, z]| Vec3::new(x, 18.0, z)));
        road.extend(ramp(side, RAMP, [16.0, 172.0]));
        // 홍예의 한가운데를 똑바로 지난 다음에 꺾는다.
        road.extend([[14.2, 5.5 * side], [15.0, 2.2 * side], [16.2, 0.0], [17.4, -0.8], [18.4, -2.8]].map(|[r, a]| spot(GALLERY, r, a, 21.0)));
        road.extend(arc(GALLERY, 19.0, [-6.0, -22.0], [21.0; 2]));
        line(road)
    }).into()
});
/// 북문으로 돌아와 층계를 내려가 무대까지.
pub static BACKWARD: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| {
    let mut road = arc(GALLERY, 19.0, [12.0, RETURN[0]], [21.0; 2]);
    road.extend(arc(GALLERY, 19.0, RETURN, [21.0, 16.0]).into_iter().skip(1));
    road.push(spot(GALLERY, 19.0, 68.0, 16.0));
    vec![line(road)]
});
pub static ROAD: LazyLock<&'static [Vec3]> = LazyLock::new(|| &LINES[0][0]);

/// 동쪽 홍예: 걸어 지나는 데의 반각과 트인 데의 반각. 그 사이는 창살이 막아 화면은 넓고 돌아온 쪽으로 새지는 못한다.
pub const ARCH: [f32; 2] = [10.8, 20.0];

/// 갈래의 남쪽 귀퉁이를 메운 바닥의 반지름과 각.
pub const CORNER: [[f32; 2]; 2] = [[15.4, 18.4], [178.0, 196.0]];

/// 여기까지와 여기서부터 편평한 φ.
const FORK: f32 = 16.0;
const FLAT: f32 = 168.0;

/// 층계를 따라 각이 커지는 쪽.
fn along(a: f32) -> Vec3 {
    turn(a) * Vec3::NEG_Z
}

/// 문의 바닥과 방으로 들어가는 쪽.
pub(super) fn out() -> (Vec3, Vec3) {
    (spot(GALLERY, 19.0, -26.0, 21.0), along(-26.0))
}
pub(super) fn back() -> (Vec3, Vec3) {
    (spot(GALLERY, 19.0, 13.0, 21.0), along(13.0))
}
pub(super) fn down() -> (Vec3, Vec3) {
    (spot(GALLERY, 19.0, 68.0, 16.0), -along(68.0))
}

pub(crate) fn camps() -> Vec<Vec3> {
    vec![Vec3::new(-379.0, 18.0, 10.4), at(1.0, 166.0, RAMP, 0.0), spot(GALLERY, 19.0, 17.0, 21.0)]
}

pub(crate) fn lanterns() -> Vec<Vec3> {
    vec![Vec3::new(-380.4, 18.0, 12.4), at(1.0, 170.0, 15.8, 0.0), spot(GALLERY, 17.9, 13.5, 21.0)]
}

pub(crate) fn lamps() -> Vec<Vec3> {
    // 북쪽 비탈의 끝은 이정표의 등이 밝힌다. 이정표는 두 비탈의 같은 데서 함께 켜진다.
    let ramps = [(1.0, 80.0), (-1.0, 80.0), (-1.0, 164.0)].map(|(side, phi)| at(side, phi, 15.8, 0.0)).into_iter();
    ramps.chain([Vec3::new(-362.6, 18.0, 2.7), spot(GALLERY, 20.5, -20.0, 21.0), spot(GALLERY, 20.5, 66.0, 16.0)]).collect()
}

pub(crate) fn level(l: &mut Level) {
    lane(l, &HALL, 2.6);
    // 회랑의 양옆과 등 뒤의 벽. 갈래에서는 우물의 바깥벽으로 이어진다.
    let v = Vec3::new;
    // 남쪽 벽은 비탈로 드는 어귀를 비워 먼저 끝난다.
    for (side, short) in [(3.1, 3), (-3.1, 5)] {
        for pair in beside(&HALL[..HALL.len() - short], side).windows(2) {
            let n = crate::roof::board(l, [pair[0], pair[1]], 0.4, 0.15, Look::Stage);
            (l.blocks[n].center.y, l.blocks[n].half.y) = (21.5, 4.5);
        }
    }
    l.wall(v(-386.0, 17.6, 8.0), v(-382.8, 18.0, 14.2), Look::Stage);
    l.wall(v(-387.0, 17.0, 7.0), v(-386.0, 24.0, 15.0), Look::Stage);
    // 남쪽은 비스듬히 드는 회랑의 벽까지 튼다. 남겨 두면 그 구석에 사람이 걸린다.
    shell(l, GALLERY, WALL, [12.0, 31.0], &[[180.0, 9.0, 25.5], [192.5, 1.0, 25.5], [0.0, ARCH[1], 26.0]]);

    // 회랑의 남쪽 모서리와 비탈 사이에 비는 귀퉁이.
    deck(l, GALLERY, CORNER[0], CORNER[1], 18.0);
    for side in [1.0, -1.0] {
        lane(l, &ramp(side, RAMP, [0.0, 180.0]), HALF);
        rail(l, &ramp(side, LATTICE[0], [OPEN, 176.0]), LATTICE[1]);
    }
    rail(l, &arc(GALLERY, LATTICE[0], [180.0 - OPEN, 180.0 + OPEN], [18.0; 2]), 0.95);
    rail(l, &arc(GALLERY, LATTICE[0], [-5.0, 5.0], [21.0; 2]), LATTICE[1]);
    deck(l, GALLERY, [12.0, 17.2], [-8.0, 8.0], 21.0);
    deck(l, GALLERY, [16.9, BALCONY[1]], [-32.0, 20.0], 21.0);
    // 낮추면 두 번 뛰고 대시해서 바깥으로 창살을 돌아 층을 건너뛴다.
    rail(l, &arc(GALLERY, BALCONY[1], [-32.0, 19.0], [21.0; 2]), LATTICE[1]);
    for side in [1.0, -1.0] {
        // 홍예의 문턱. 비탈과 발코니 사이가 비지 않게 비탈을 따라 오른다.
        lane(l, &ramp(side, 16.5, [180.0 - ARCH[1], 180.0]), 0.6);
        rail(l, &arc(GALLERY, (WALL[0] + WALL[1]) / 2.0, ARCH.map(|a| a * side), [21.0; 2]), 5.0);
    }
    let flight = arc(GALLERY, 19.0, RETURN, [21.0, 16.0]);
    lane(l, &flight, 1.7);
    rail(l, &beside(&flight, -1.8), 1.1);
    deck(l, GALLERY, [17.2, BALCONY[1]], [61.0, 74.0], 16.0);

    stop(l, out(), 2.0);
    stop(l, down(), 2.0);

    let base = l.floor_mut().crystal.lamps.len();
    let (mut mirrors, mut returns) = (vec![], vec![]);
    for (n, [glass, mirror, eye, gate]) in PAIRS.into_iter().enumerate() {
        for side in [1.0, -1.0] {
            let middle = (LATTICE[0] + WALL[0]) / 2.0;
            for (phi, half) in [(glass, 2.2), (gate, 2.2)] {
                over(l, at(side, phi, middle, HIGH), 180.0 - side * phi, half);
            }
            pane(l, at(side, glass, middle, 0.0), 180.0 - side * glass, 2.2, HIGH);
            grate(l, group(n, side), at(side, gate, middle, 0.0), 180.0 - side * gate, 2.2, HIGH);
            lock(l, group(n, side), at(side, eye, EYE[0], EYE[1]));
            // 거울의 가운데는 밑동에서 `light::SKIM` 위다.
            let foot = at(side, mirror, MIRROR[0], MIRROR[1] - crate::crystal::light::SKIM);
            let far = at(-side, eye, EYE[0], EYE[1]);
            let from = base + mirrors.len();
            mirrors.push(fixed(moon(n, side), foot, None, (group(n, -side), far)));
            // 건너편 빛추에 달려, 혼자일 때 고개를 들어 제 쪽 빛추로 되던지는 작은 거울.
            returns.push(fixed(foot, far - Vec3::Y * crate::crystal::light::SKIM, Some(from), (group(n, side), at(side, eye, EYE[0], EYE[1]))));
        }
    }
    let first = base + mirrors.len();
    l.floor_mut().glass.gallery.first = first;
    l.floor_mut().crystal.lamps.extend(mirrors.into_iter().chain(returns));

    // 둘 다 배워야 하므로 갈래에 들기 앞의 좁은 데에 둔다.
    l.switch(SwitchKind::Orb(Skill::Dash), ORB, HALL[HALL.len() - 8] + Vec3::Y * 1.2);
    grate(l, INNER, spot(GALLERY, 19.0, BARS, 21.0), BARS, 2.0, HIGH);
    over(l, spot(GALLERY, 19.0, BARS, 21.0 + HIGH), BARS, 2.0);
    l.switch(SwitchKind::Touch, INNER, spot(GALLERY, 19.0, 22.5, 21.2));
    stairs(l, GALLERY, &LINES, IN);
}

/// 유리와 창살 위를 막은 홍예의 돌. 두 번 뛰어도 넘어가지 못한다.
fn over(l: &mut Level, foot: Vec3, a: f32, half: f32) {
    l.blocks.push(crate::level::Block { center: foot + Vec3::Y * 2.0, half: Vec3::new(half, 2.0, 0.35), rot: turn(a), look: Look::Stage });
}

/// 거울에 달빛을 주는 바깥벽의 높은 창.
pub fn moon(pair: usize, side: f32) -> Vec3 {
    at(side, PAIRS[pair][1], WALL[0], 4.6)
}

pub(crate) fn step(w: &mut World) {
    aim(w);
    if !w.level.floor_mut().visited[ROSE] {
        return cross(w, GALLERY);
    }
    turn_back(w);
    // 앞쪽의 이정표를 다시 스쳐도 돌아온 자리에서 이어 한다.
    let camp = &mut w.level.floor_mut().camp;
    *camp = (*camp).max(Some(super::RETURN));
    cross(w, LAST);
}

/// 장미창 방에 들어선 다음부터 이 방의 화면은 돌아오는 길을 본다. 문을 지나는 순간에 이미 바뀌어 있어야 등지고 서지 않는다.
pub(crate) fn turn_back(w: &mut World) {
    let floor = w.level.floor_mut();
    let back = |z: &crate::camera::Zone| matches!(z.view, crate::camera::View::Chase { way: crate::camera::Way::Stairs(lines), .. } if std::ptr::eq(lines.as_ptr(), BACKWARD.as_ptr()));
    if floor.zones.first().is_some_and(back) {
        return;
    }
    let count = floor.zones.len();
    stairs(&mut w.level, GALLERY, &BACKWARD, IN);
    w.level.floor_mut().zones.rotate_right(1);
    debug_assert_eq!(w.level.floor_mut().zones.len(), count + 1);
    w.cameras.iter_mut().for_each(|c| (c.zone, c.cut) = (None, true));
}

/// 혼자이거나 둘이 같은 비탈로 올랐으면 되던지는 거울이 고개를 든다. 갈라지면 다시 눕는다.
fn aim(w: &mut World) {
    let sides: Vec<Option<f32>> = w.players.iter().flatten().map(|p| side_of(p.pos)).collect();
    let both = w.solo() || sides[0].is_some() && sides.iter().all(|s| *s == sides[0]);
    let first = w.level.floor_mut().glass.gallery.first;
    for lamp in &mut w.level.floor_mut().crystal.lamps[first..first + 4] {
        lamp.angle = lamp.toward(lamp.rests[0]) + if both { 0.0 } else { std::f32::consts::FRAC_PI_2 };
    }
}

/// 갈래에서 20도 넘게 오른 사람의 비탈.
fn side_of(p: Vec3) -> Option<f32> {
    let [r, a] = polar(GALLERY, p);
    let phi = (180.0 - a).abs();
    (r < WALL[0] && r > LATTICE[0] - 1.0 && phi > 20.0).then(|| if a < 180.0 { 1.0 } else { -1.0 })
}

/// 비탈에 선 사람의 φ와 쪽.
fn climbing(p: Vec3) -> Option<(f32, f32)> {
    let [r, a] = polar(GALLERY, p);
    ((LATTICE[0]..WALL[0]).contains(&r) && p.y > 18.0 - CATCH).then(|| if a < 180.0 { (180.0 - a, 1.0) } else { (a - 180.0, -1.0) })
}

/// 앞의 유리는 깨고, 닫힌 창살 앞에서는 기다린다.
pub(crate) fn bot(w: &World, i: usize) -> Option<Input> {
    let p = w.players[i].as_ref()?;
    let (phi, side) = climbing(p.pos)?;
    let b = Bot::new(w, i, p);
    // 돌아온 뒤에 처음의 비탈로 들어섰으면 홍예로 되돌아 나온다.
    if w.level.floor.as_ref().is_some_and(|f| f.visited[ROSE]) {
        return Some(b.walk(if phi < 170.0 { at(side, phi + 10.0, RAMP, 0.0) } else { spot(GALLERY, 19.0, 2.0, 21.0) }));
    }
    for (n, [glass, _, _, gate]) in PAIRS.into_iter().enumerate() {
        if (0.0..14.0).contains(&(glass - phi)) && standing(w, n, side) {
            let ahead = at(side, glass + 6.0, RAMP, 0.0);
            let near = (glass - phi).to_radians() * RAMP < 2.4;
            return Some(Input { dash: near && p.dash_ready && !p.held.dash, ..b.walk(ahead) });
        }
        if (0.0..6.0).contains(&(gate - phi)) && !b.on(group(n, side)) {
            return Some(Input::default());
        }
    }
    None
}

/// `n`번 짝의 `side` 쪽 유리가 아직 서 있는지.
pub fn standing(w: &World, n: usize, side: f32) -> bool {
    let at = at(side, PAIRS[n][0], (LATTICE[0] + WALL[0]) / 2.0, HIGH / 2.0);
    w.level.blocks.iter().any(|b| b.look == Look::Crystal && b.half.y > 0.0 && b.center.distance(at) < 0.1)
}

/// 앞만 누르는 사람이 여기서 장치를 기다리는지. 유리와 창살 앞이다.
#[cfg(test)]
pub(crate) fn waits(w: &World, i: usize) -> bool {
    let Some((phi, side)) = w.players[i].as_ref().and_then(|p| climbing(p.pos)) else { return false };
    PAIRS.iter().enumerate().any(|(n, [glass, _, _, gate])| {
        (0.0..5.0).contains(&(glass - phi)) && standing(w, n, side) || (0.0..5.0).contains(&(gate - phi)) && !w.level.group_on(group(n, side), w.tick)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::glass::tests::{ALL, run, wake};
    use crate::Input;

    fn break_pane(w: &mut World, n: usize, side: f32) {
        let at = at(side, PAIRS[n][0], (LATTICE[0] + WALL[0]) / 2.0, HIGH / 2.0);
        w.level.blocks.iter_mut().find(|b| b.look == Look::Crystal && b.center.distance(at) < 0.1).unwrap().remove();
    }

    fn stand(w: &mut World, i: usize, side: f32, phi: f32) {
        w.players[i].as_mut().unwrap().seat(at(side, phi, RAMP, crate::RADIUS), Vec3::X);
    }

    /// 선 유리는 빛을 막고, 깨지면 빛이 우물을 건너 건너편 빛추를 채워 그쪽 창살만 연다. 격자와 창살은 빛을 막지 않는다.
    #[test]
    fn a_broken_pane_opens_the_other_side() {
        for (n, side) in [(0, 1.0), (0, -1.0), (1, 1.0), (1, -1.0)] {
            let mut w = wake(&[0, 1], 0, 0.0);
            stand(&mut w, 0, 1.0, 23.0);
            stand(&mut w, 1, -1.0, 23.0);
            assert!(!run(&mut w, 120, |_, _| Input::IDLE, |w| (0..2).any(|n| [1.0, -1.0].iter().any(|s| w.level.group_on(group(n, *s), w.tick)))), "유리가 섰는데 켜졌다");
            break_pane(&mut w, n, side);
            assert!(run(&mut w, 240, |_, _| Input::IDLE, |w| w.level.group_on(group(n, -side), w.tick)), "{n} {side}");
            (0..60).for_each(|_| w.step([Input::IDLE; 2]));
            assert!(!w.level.group_on(group(n, side), w.tick), "둘이 갈라졌는데 제 쪽도 열렸다");
        }
    }

    /// 혼자이거나 둘이 한 비탈로 올랐으면 되던진 빛이 제 쪽도 연다.
    #[test]
    fn the_mirror_answers_whoever_is_alone() {
        for who in ALL {
            let mut w = wake(who, 0, 0.0);
            who.iter().for_each(|&i| stand(&mut w, i, 1.0, 23.0));
            break_pane(&mut w, 0, 1.0);
            assert!(run(&mut w, 300, |_, _| Input::IDLE, |w| w.level.group_on(group(0, 1.0), w.tick)), "{who:?}");
            stand(&mut w, who[0], 1.0, 62.0);
            assert!(run(&mut w, 200, |w, i| if i == who[0] { let p = w.players[i].as_ref().unwrap(); Bot::new(w, i, p).walk(at(1.0, 80.0, RAMP, 0.0)) } else { Input::IDLE }, |w| climbing(w.players[who[0]].as_ref().unwrap().pos).is_some_and(|c| c.0 > 74.0)), "창살이 막았다");
        }
    }

    /// 돌아올 길의 창살은 앞에서 닿을 수 없고, 돌아온 쪽에서는 열린다.
    #[test]
    fn the_inner_bars_open_from_behind_only() {
        let mut w = wake(&[0], 0, 0.0);
        w.players[0].as_mut().unwrap().seat(spot(GALLERY, 19.0, 0.0, 21.5), Vec3::X);
        run(&mut w, 240, |w, i| if i > 0 { Input::IDLE } else { Input { jump: w.tick % 40 < 20, dash: w.tick % 60 < 3, ..Bot::new(w, i, w.players[i].as_ref().unwrap()).walk(spot(GALLERY, 19.0, 25.0, 21.0)) } }, |_| false);
        let p = w.players[0].as_ref().unwrap().pos;
        let a = (polar(GALLERY, p)[1] + 180.0) % 360.0 - 180.0;
        assert!(!w.level.group_on(INNER, w.tick) && a < BARS, "{a} {p}");
        w.players[0].as_mut().unwrap().seat(spot(GALLERY, 19.0, 22.5, 21.5), Vec3::X);
        assert!(run(&mut w, 10, |_, _| Input::IDLE, |w| w.level.group_on(INNER, w.tick)));
    }
}
