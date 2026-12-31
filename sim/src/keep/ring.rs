//! 방 2 "갈라진 고리"(y 42 → 30). 갱의 둘레를 두 쪽으로 갈라 내려가 건너편에서 만나고, 지붕 있는 다리로 모형 방에 간다. 쉬는 방이다.
// shortcut: 도개교 둘은 내려와 있다, 다리를 지을 때 C 갈래가 `World::turn_to`로 내린다. 화면도 뒤를 따를 뿐이라, 갱 건너가 늘 드는 `Way::Round` 화면은 C가 짓는다

use std::sync::LazyLock;

use glam::Vec3;

use super::{AXIS, RING, WALL, along, beside, cross, curve, deck, end, lane, line, rail, shell, spot, stairs};
use crate::camera::{Shot, View, Way};
use crate::level::Level;
use crate::{Input, World};

/// 이 방의 장치가 기억하는 것.
#[derive(Clone, Default, Debug)]
pub struct Works {}

pub const TOP: f32 = 42.0;
pub const LOW: f32 = 30.0;
/// 들어온 문과 만나는 문의 각, 두 끝의 돌바닥이 두 쪽으로 뻗은 각.
pub const DOORS: [f32; 2] = [215.0, 35.0];
pub const APART: f32 = 14.0;
/// 고리의 한가운데 반지름, 길과 다리의 반폭, 갱 쪽 난간의 높이.
pub const ROUND: f32 = 26.0;
pub const HALF: [f32; 2] = [3.0, 2.0];
pub const RAIL: f32 = 0.9;
/// 돌바닥의 안쪽과 바깥쪽.
pub const PAVED: [f32; 2] = [22.8, 34.0];
/// 비 치는 다리의 바닥에서 지붕까지. 지붕은 `BRIDGE`의 이 점부터 덮는다.
pub const ROOF: f32 = 3.9;
pub const EAVES: usize = 12;
/// 비 치는 다리. 아성의 가운데에서 잰 x와 z다.
pub const COVERED: [[f32; 2]; 7] = [[21.3, -14.9], [29.0, -20.3], [37.0, -23.0], [43.0, -27.5], [44.5, -34.0], [42.0, -40.0], [41.5, -46.0]];

/// 한쪽 길. `side`가 1이면 솟는 쪽이고 -1이면 가라앉는 쪽이다. `t`는 갈림에서 도개교까지 0..1이다.
pub fn at(side: f32, t: f32) -> Vec3 {
    let wave = std::f32::consts::PI * t;
    spot(RING, ROUND + 2.4 * (3.0 * wave).sin(), DOORS[0] + side * (APART + 136.0 * t), TOP - 12.0 * t + side * 5.0 * wave.sin())
}

pub fn run(side: f32) -> Vec<Vec3> {
    (0..=40).map(|k| at(side, k as f32 / 40.0)).collect()
}

/// 도개교의 두 끝.
pub fn leaf(side: f32) -> [Vec3; 2] {
    [at(side, 1.0), spot(RING, ROUND, DOORS[1] - side * APART, LOW)]
}

pub static BRIDGE: LazyLock<Vec<Vec3>> = LazyLock::new(|| curve(&COVERED.map(|[x, z]| AXIS[RING] + Vec3::new(x, LOW, z)), 8));

pub static LINES: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| [1.0, -1.0].map(|side| {
    let door = |r: f32, a: f32| spot(RING, r, DOORS[0] + side * a, TOP);
    let mut road = curve(&[door(34.6, 0.0), door(32.5, 0.4), door(29.0, 3.4), door(26.6, 8.8), at(side, 0.0)], 4);
    road.extend(run(side));
    let [_, end] = leaf(side);
    road.extend(curve(&[end, spot(RING, 27.4, DOORS[1] - side * 6.5, LOW), BRIDGE[8]], 4));
    road.extend(&BRIDGE[9..]);
    line(road)
}).into());

pub(super) fn enter() -> (Vec3, Vec3) {
    let a = DOORS[0];
    (spot(RING, 34.6, a, TOP), super::around(-1.0, a, 0.0))
}

pub fn out() -> (Vec3, Vec3) {
    end(&BRIDGE)
}

pub(crate) fn camps() -> Vec<Vec3> {
    vec![spot(RING, 30.0, DOORS[0], TOP), AXIS[RING] + Vec3::new(43.0, LOW, -27.5)]
}

pub(crate) fn lanterns() -> Vec<Vec3> {
    vec![spot(RING, 31.6, 226.0, TOP), AXIS[RING] + Vec3::new(41.6, LOW, -28.7)]
}

pub(crate) fn lamps() -> Vec<Vec3> {
    // 바깥 가장자리에 선다. 오르는 각으로 도는 길에서는 오른손이 바깥이다.
    [along(&run(1.0), 8.6, -2.6), along(&run(-1.0), 8.6, 2.6), along(&BRIDGE[8..], 8.6, 1.7), [22.5, 47.5].map(|a| spot(RING, 32.0, a, LOW)).into()].concat()
}

const SHOT: Shot = Shot { back: 9.0, up: 4.5, ahead: 5.0, aim: 1.0, lens: 62.0, solid: true };

pub(crate) fn level(l: &mut Level) {
    let c = AXIS[RING];
    shell(l, c, WALL, [22.0, 62.0], &[[DOORS[0], 5.0, TOP], [DOORS[1], 5.0, LOW]]);
    let [a, b] = DOORS;
    deck(l, c, [PAVED[0], PAVED[1] + 3.0], [a - APART, a + APART], TOP);
    deck(l, c, [PAVED[0], PAVED[1] + 3.0], [b - APART, b + APART], LOW);
    for side in [1.0, -1.0] {
        let road = run(side);
        lane(l, &road, HALF[0]);
        lane(l, &leaf(side), HALF[0]);
        rail(l, &beside(&road, side * (HALF[0] - 0.12)), RAIL);
        rail(l, &leaf(side).map(|p| p - (p - c).with_y(0.0).normalize() * (HALF[0] - 0.12)), RAIL);
    }
    for (a, y) in [(a, TOP), (b, LOW)] {
        let edge: Vec<Vec3> = (0..=6).map(|k| spot(RING, PAVED[0] + 0.3, a - APART + APART * k as f32 / 3.0, y)).collect();
        rail(l, &edge, RAIL);
    }
    lane(l, &BRIDGE, HALF[1]);
    for side in [1.0, -1.0] {
        rail(l, &beside(&BRIDGE[12..], side * (HALF[1] - 0.12)), RAIL);
    }
    // 지붕 밑에서는 낮게 따라간다. 화면이 지붕 위로 나가면 사람이 널에 가린다.
    lane(l, &BRIDGE[EAVES..].iter().map(|p| *p + Vec3::Y * ROOF).collect::<Vec<_>>(), HALF[1] + 0.5);
    super::doorway(l, &LINES, enter());
    let shot = Shot { back: 5.4, up: 1.5, ahead: 4.0, aim: 1.1, lens: 66.0, solid: true };
    l.shot(c + Vec3::new(31.0, LOW - 2.0, -50.0), c + Vec3::new(50.0, LOW + 3.6, -19.0), View::Chase { way: Way::Stairs(&LINES), shot });
    stairs(l, RING, &LINES, SHOT);
    // 갱 건너의 호박빛 문을 보고 등 뒤로 온다.
    let (at, inward) = enter();
    let goal = spot(RING, WALL[0], DOORS[1], LOW + 3.0);
    l.floor_mut().reveals.push((RING, View::Rail { run: [Vec3::ZERO; 2], eye: [at + inward * 9.0 + Vec3::Y * 5.0, at - inward * 2.4 + Vec3::Y * 2.0], look: [goal, goal], lens: 50.0 }));
}

pub(crate) fn step(w: &mut World) {
    // 갱 건너편에서 그림자가 같은 걸음으로 걷는다.
    if let Some(p) = w.players.iter().flatten().next().filter(|p| p.pos.x < BRIDGE[8].x) {
        let [r, a] = super::polar(RING, p.pos);
        let turned = (a - DOORS[0] + 180.0).rem_euclid(360.0) - 180.0;
        if turned.abs() > APART && r < WALL[0] {
            let (side, t) = (turned.signum(), (turned.abs() - APART) / 136.0);
            let feet = at(-side, t.min(1.0));
            let ahead = (at(-side, (t + 0.02).min(1.02)) - feet).with_y(0.0).normalize_or(Vec3::X);
            let still = p.speed() < 0.5;
            let facing = if still { (p.pos - feet).with_y(0.0).normalize_or(ahead) } else { ahead };
            super::shade(w, feet, facing, if still { crate::folk::Pose::Look } else { crate::folk::Pose::Walk });
        }
    }
    cross(w, RING);
}

pub(crate) fn bot(_: &World, _: usize) -> Option<Input> {
    None
}

#[cfg(test)]
pub(crate) fn waits(_: &World, _: usize) -> bool {
    false
}
