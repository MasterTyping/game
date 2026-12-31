//! 방 1 "천장 위"(y 64 → 42). 3층 본당의 둥근 천장 위를 걸어 통의 윗문으로 떨어지고, 아랫문으로 나와 고리에 닿는다.
// shortcut: 통은 두 번 다 구른 채로 멎어 있다, 장치를 지을 때 B 갈래가 `drum::settle`을 빼고 봇에 `heart::bot::drum`을 쓴다. 구르는 일은 `World::step_drum`이 이미 한다

use std::sync::LazyLock;

use glam::Vec3;

use super::{ATTIC, AXIS, along, begin, cross, curve, end, lane, line, spot, stairs};
use crate::camera::{Shot, View, Way};
use crate::heart::drum;
use crate::level::Level;
use crate::{Input, World};

/// 이 방의 장치가 기억하는 것.
#[derive(Clone, Default, Debug)]
pub struct Works {}

/// 다락과 아랫길의 높이, 길의 반폭: 궁륭의 등, 골에 걸친 널, 아랫길.
pub const HIGH: f32 = 64.0;
pub const LOW: f32 = 42.0;
pub const HALF: [f32; 3] = [3.0, 0.8, 2.4];
/// 궁륭의 수, 가운데가 가라앉은 깊이, 사이의 골.
pub const VAULTS: usize = 5;
pub const SAG: f32 = 1.0;
pub const GAP: f32 = 3.5;
/// 본당이 내려다보이는 구멍의 각과 반지름.
pub const HOLE: [f32; 2] = [193.0, 51.0];
/// 그 구멍으로 보이는 본당 바닥의 높이.
pub const FLOOR: f32 = 48.0;
/// 통의 서쪽 끝 바닥의 가운데. 아성의 가운데에서 잰다.
pub const WEST: Vec3 = Vec3::new(-15.0, LOW, 57.5);
/// 두 닻의 번호. 이 방은 10..20을 쓴다.
pub const SPIN: usize = 10;
const TOP: [[f32; 2]; 11] = [[145.0, 35.2], [152.0, 42.5], [163.0, 48.5], [175.0, 48.0], [187.0, 42.5], [199.0, 41.0], [211.0, 46.0], [222.0, 52.0], [234.0, 56.0], [245.0, 59.0], [255.4, 59.4]];
const DOWN: [[f32; 2]; 7] = [[250.5, 63.0], [244.5, 62.5], [239.0, 57.0], [233.5, 54.0], [228.0, 51.0], [222.5, 43.0], [215.0, 36.0]];

/// 다락의 길. 궁륭마다 가운데가 가라앉고 골에서는 반듯하다.
pub static UPPER: LazyLock<Vec<Vec3>> = LazyLock::new(|| {
    let flat = curve(&TOP.map(|[a, r]| spot(ATTIC, r, a, HIGH)), 12);
    let long = length(&flat);
    let mut s = 0.0;
    (0..flat.len()).map(|n| {
        s += if n > 0 { flat[n].distance(flat[n - 1]) } else { 0.0 };
        flat[n] - Vec3::Y * SAG * vault(s, long).map_or(0.0, |u| (u * std::f32::consts::PI).sin().powi(2))
    }).collect()
});

fn length(road: &[Vec3]) -> f32 {
    road.windows(2).map(|p| p[0].distance(p[1])).sum()
}

/// 길을 `s`만큼 간 데가 궁륭의 등이면 그 위에서의 0..1, 골이면 `None`.
fn vault(s: f32, long: f32) -> Option<f32> {
    let wide = (long - GAP * (VAULTS - 1) as f32) / VAULTS as f32;
    let at = s.rem_euclid(wide + GAP);
    (at < wide).then_some(at / wide)
}

/// 아랫문에서 고리까지.
pub static LOWER: LazyLock<Vec<Vec3>> = LazyLock::new(|| {
    let from = [AXIS[ATTIC] + WEST + Vec3::X * 2.0, AXIS[ATTIC] + WEST];
    curve(&from.into_iter().chain(DOWN.map(|[a, r]| spot(ATTIC, r, a, LOW))).collect::<Vec<_>>(), 10)
});

pub static LINES: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| {
    // 윗문에서 떨어진 사람은 돌아서서 그 밑의 아랫문으로 나간다.
    let west = AXIS[ATTIC] + WEST;
    let mut road = UPPER.clone();
    road.extend([west + Vec3::new(4.0, HIGH - LOW, -0.4), west + Vec3::new(9.0, 0.0, 0.0)]);
    road.extend(LOWER.iter().copied());
    vec![line(road)]
});

pub(super) fn enter() -> (Vec3, Vec3) {
    begin(&LINES[0][0])
}

pub(super) fn out() -> (Vec3, Vec3) {
    end(&LINES[0][0])
}

pub(crate) fn camps() -> Vec<Vec3> {
    vec![UPPER[10], LOWER[63]]
}

pub(crate) fn lanterns() -> Vec<Vec3> {
    vec![super::beside(&UPPER, 2.4)[7], super::beside(&LOWER, -1.9)[60]]
}

pub(crate) fn lamps() -> Vec<Vec3> {
    // 골에는 등을 세울 데가 없다.
    let long = length(&UPPER);
    let wide = (long - GAP * (VAULTS - 1) as f32) / VAULTS as f32;
    let part = |s: f32| UPPER.iter().scan((0.0, UPPER[0]), |a, p| { a.0 += p.distance(a.1); a.1 = *p; Some((a.0, *p)) }).position(|(at, _)| at >= s).unwrap_or(UPPER.len() - 1).max(1);
    let high = (0..VAULTS).flat_map(|n| [0.24, 0.72].map(|u| (n as f32 * (wide + GAP) + wide * u, if u < 0.5 { 2.5 } else { -2.5 }))).map(|(s, by)| super::beside(&UPPER, by)[part(s)]);
    high.chain(along(&LOWER, 8.6, 2.0)).collect()
}

const SHOT: Shot = Shot { back: 9.0, up: 3.4, ahead: 5.0, aim: 1.0, lens: 62.0, solid: true };

pub(crate) fn level(l: &mut Level) {
    let long = length(&UPPER);
    let mut s = 0.0;
    for pair in UPPER.windows(2) {
        let far = pair[0].distance(pair[1]);
        lane(l, pair, if vault(s + far / 2.0, long).is_some() { HALF[0] } else { HALF[1] });
        s += far;
    }
    lane(l, &LOWER[10..], HALF[2]);
    drum::build(l, AXIS[ATTIC] + WEST, SPIN);
    drum::settle(l);
    // 떨어지는 동안에는 뒤의 벽에 부딪히지 않게 조금씩 다가간다.
    let west = AXIS[ATTIC] + WEST;
    l.shot(west + Vec3::new(-3.0, 8.0, -14.0), west + Vec3::new(drum::LONG, 40.0, 14.0), View::Chase { way: Way::Road(&LINES[0][0]), shot: Shot { back: 6.0, up: 1.8, ..SHOT } });
    // 아랫문을 나선 다음에도 문틀에 부딪히지 않게 조금씩 다가간다.
    l.shot(west + Vec3::new(-14.0, -2.0, -8.0), west + Vec3::new(1.0, 8.0, 8.0), View::Chase { way: Way::Road(&LINES[0][0]), shot: Shot { back: 6.0, up: 2.0, ..SHOT } });
    // 내려선 사람은 나갈 아랫문을 본다. 통 속은 넓어서 벽을 살피지 않아도 눈이 안에 든다.
    l.shot(west + Vec3::new(1.0, -2.0, -14.0), west + Vec3::new(drum::LONG, 8.0, 14.0), View::Chase { way: Way::Line(Vec3::NEG_X), shot: Shot { back: 6.0, up: 1.8, solid: false, ..SHOT } });
    stairs(l, ATTIC, &LINES, SHOT);
}

/// 통의 윗문에서 떨어지는 것은 길이라 받지 않는다.
pub(super) fn plunges(p: Vec3) -> bool {
    let off = p - AXIS[ATTIC] - WEST;
    (-0.5..drum::LONG).contains(&off.x) && off.z.abs() < drum::HALF + 1.0
}

pub(crate) fn step(w: &mut World) {
    cross(w, ATTIC);
}

pub(crate) fn bot(_: &World, _: usize) -> Option<Input> {
    None
}

#[cfg(test)]
pub(crate) fn waits(_: &World, _: usize) -> bool {
    false
}
