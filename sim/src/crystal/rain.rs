//! 빗물 수로. 물에 잠긴 골짜기 위로 S자로 굽이치며 떨어지는 무너진 고가 수로를 처음부터 끝까지 달린다. 거울도 눈도 없다.
//!
//! 앞의 물길은 말라 가시로 메워져 공을 타고 지나고, 둥근 물집을 막은 수정을 대시로 깨면 갇혔던 물이 쏟아져 뒤의 물길을 타고 내려간다.

use glam::{Quat, Vec3};

use super::floor::{RAIN, SPANS, along, at, base, coins, drape, fan, reach};
use super::works;
use crate::camera::{Shot, View, Way, smooth};
use crate::castle::HEDGE;
use crate::level::{Block, EnemyKind, Lesson, Level, Look, Sign};
use crate::rooms::Bot;
use crate::{DT, Input, World};
use std::f32::consts::TAU;

/// 문간의 높이와, 물집의 가운데와 반지름, 물길이 닿는 못가의 단.
pub const TOP: f32 = 26.0;
pub const PORCH: (Vec3, f32) = (Vec3::new(8.0, TOP, 0.0), 11.0);
pub const CISTERN: (Vec3, f32) = (Vec3::new(89.0, 21.5, 0.0), 10.0);
pub const POOL: (Vec3, f32) = (Vec3::new(217.0, 0.0, 0.0), 12.0);
/// 방의 남북 끝과 물의 바닥, 물길의 반폭. 바닥은 물낯보다 넉넉히 낮아야 바람 그물이 먼저 받는다.
pub const WIDE: [f32; 2] = [-20.0, 20.0];
const BED: f32 = -11.0;
pub const HALF: f32 = 4.4;
/// 둑을 이룬 수정과, 물길을 가로막고 언 물.
pub const DAM: f32 = 97.8;
const FROZEN: f32 = 156.0;
/// 무너지지 않고 남은 물길. 앞의 둘은 마른 물길이고, 뒤의 셋에 물이 쏟아진다.
pub const SOLID: [[f32; 2]; 5] = [[18.0, 47.6], [50.0, 80.0], [98.4, 131.0], [137.5, 170.0], [177.0, 206.0]];
/// 가시로 메워진 데.
const THORNS: [[f32; 2]; 2] = [[22.6, 47.6], [50.0, 75.6]];
/// 쏟아진 물의 앞머리와, 사람을 떠미는 빠르기.
const FRONT: f32 = 24.0;
const SWEEP: f32 = 4.5;

/// 물길의 가운데. 높이는 x만으로 정해져, 굽은 조각들이 한 비탈에 놓이고 이음매에 턱이 없다.
pub fn course(x: f32) -> Vec3 {
    let wave = |[from, to]: [f32; 2], [high, low]: [f32; 2], turns: f32, wide: f32| {
        let s = ((x - from) / (to - from)).clamp(0.0, 1.0);
        let ease = smooth((s.min(1.0 - s) / 0.2).min(1.0));
        Vec3::new(x, high + (low - high) * s, (s * turns * TAU).sin() * wide * ease)
    };
    if x < CISTERN.0.x { wave([18.0, 80.0], [TOP, CISTERN.0.y], 1.0, -7.5) } else { wave([98.0, 206.0], [CISTERN.0.y, 0.0], 1.5, 9.5) }
}

fn spot(p: Vec3) -> Vec3 {
    at(RAIN, p.x, p.y, p.z)
}

/// `a`에서 `b`까지 비탈을 따라 놓인 조각의 자리와 기울기.
pub fn lie(a: Vec3, b: Vec3) -> (Vec3, Quat, f32) {
    let line = b - a;
    let tilt = Quat::from_rotation_z((line.y / line.x).atan());
    let flat = tilt.inverse() * line;
    (a.midpoint(b), tilt * Quat::from_rotation_y(f32::atan2(-flat.z, flat.x)), line.length())
}

/// 남은 물길을 3m쯤으로 나눈 조각의 두 끝.
pub fn pieces() -> impl Iterator<Item = [Vec3; 2]> {
    SOLID.into_iter().flat_map(|[from, to]| {
        let count = ((to - from) / 3.0).round();
        (0..count as u32).map(move |n| [n, n + 1].map(|n| course(from + (to - from) * n as f32 / count)))
    })
}

/// 난간이 무너져 물이 넘치는 조각인지. `side`는 북쪽이 음수다.
pub fn spills(n: usize, side: f32) -> bool {
    (n * 5 + if side > 0.0 { 2 } else { 0 }) % 9 == 3
}

pub(super) fn build(l: &mut Level) {
    let v = |x: f32, y: f32, z: f32| at(RAIN, x, y, z);
    let end = SPANS[RAIN][1] - SPANS[RAIN][0];
    l.casting(RAIN);
    l.fence(SPANS[RAIN], WIDE, [40.0, 40.0, 40.0, 40.0]);
    base(l, RAIN, WIDE, BED);
    for (top, radius) in [PORCH, CISTERN, POOL] {
        l.disc(spot(top), radius, 0.0, 1.5);
        l.disc(spot(top) - Vec3::Y * 1.5, radius - 1.0, 0.0, 1.2);
        l.disc(spot(top) - Vec3::Y * 2.7, radius - 2.2, 0.0, top.y - 2.7 - BED);
    }
    for (n, [a, b]) in pieces().enumerate() {
        let (middle, rot, long) = lie(spot(a), spot(b));
        // 바깥쪽이 벌어지지 않게 조금씩 겹친다.
        let mut put = |z: f32, y: [f32; 2], wide: f32, more: f32| l.blocks.push(Block { center: middle + rot * Vec3::new(0.0, (y[0] + y[1]) / 2.0, z), half: Vec3::new(long / 2.0 + more, (y[1] - y[0]) / 2.0, wide), rot, look: Look::Stage });
        put(0.0, [-1.3, 0.0], HALF + 0.7, 0.45);
        for side in [-1.0, 1.0] {
            if !spills(n, side) {
                put(side * (HALF + 0.35), [0.0, 0.85 + 0.75 * (n as f32 * 1.9 + side).sin().abs()], 0.35, 0.12);
            }
        }
    }
    // 물집을 두른 담. 물길이 드나드는 동서만 트였다.
    for [from, to] in [[34.0, 150.0], [210.0, 326.0]] {
        let wall = spot(CISTERN.0);
        for n in 0..6 {
            let a = from + (to - from) * n as f32 / 6.0;
            let high = [2.4, 1.3, 3.2, 1.8, 0.9, 2.7][n];
            fan(l, wall + Vec3::Y * high, [CISTERN.1 - 1.0, CISTERN.1], [a, a + (to - from) / 6.0], 1, high);
        }
    }
    for side in [-1.0f32, 1.0] {
        let z = [side * 4.9, side * 9.0];
        l.wall(v(DAM - 0.8, CISTERN.0.y - 1.4, z[0].min(z[1])), v(DAM + 0.8, CISTERN.0.y + 6.4, z[0].max(z[1])), Look::Stage);
    }
    drape(l, SPANS[RAIN][0] + DAM, [-4.9, 4.9], [CISTERN.0.y, CISTERN.0.y + 5.6, 60.0]);
    let (middle, rot, _) = lie(spot(course(FROZEN - 0.4)), spot(course(FROZEN + 0.4)));
    l.blocks.push(Block { center: middle + Vec3::Y * 2.2, half: Vec3::new(0.4, 2.4, HALF), rot, look: Look::Crystal });

    // 떨어지면 곧 바람 그물이 받는다.
    for n in 0..19 {
        let x = 18.0 + n as f32 * 10.0;
        let low = course(x + 10.0).y - 5.0;
        l.net(along(RAIN, [x, x + 10.0]), WIDE, low.max(-5.6));
    }

    l.add_nest(EnemyKind::Chaser, v(12.5, TOP + 0.6, 2.0), Vec3::Z);
    for [from, to] in THORNS {
        let count = ((to - from) / 2.2).round();
        for n in 0..count as u32 {
            let ends = [n, n + 1].map(|n| from + (to - from) * n as f32 / count);
            let middle = course((ends[0] + ends[1]) / 2.0);
            l.bramble(along(RAIN, ends), [middle.z - HALF, middle.z + HALF], middle.y);
        }
    }
    // 동전이 굽은 물길의 달릴 줄을 보여 준다. 공 위에서는 조금 높다.
    for (x, up, side) in [(26.0, 2.6, 0.0), (37.0, 2.6, 1.6), (56.0, 2.6, -1.6), (68.0, 2.6, 0.0), (106.0, 1.0, 0.0), (120.0, 1.0, -2.0), (143.0, 1.0, 1.8), (163.0, 1.0, 0.0), (184.0, 1.0, -1.6), (198.0, 1.0, 0.0)] {
        for k in 0..3 {
            let p = course(x + k as f32 * 2.0);
            coins(l, spot(p) + Vec3::new(0.0, up, side), Vec3::ZERO, 1);
        }
    }
    // 끊긴 데는 뛰어넘는 포물선을 따라 떠 있다.
    for [from, to] in [[131.0, 137.5], [170.0, 177.0]] {
        for part in [0.25, 0.5, 0.75] {
            coins(l, spot(course(from + (to - from) * part)) + Vec3::Y * (1.2 + 8.0 * part * (1.0 - part)), Vec3::ZERO, 1);
        }
    }
    for (p, big) in [(Vec3::new(3.6, TOP, 5.0), false), (Vec3::new(84.0, CISTERN.0.y, 5.4), true), (Vec3::new(93.0, CISTERN.0.y, -5.6), false), (Vec3::new(219.0, 0.0, 6.0), true)] {
        l.add_fruit(spot(p) + Vec3::Y * 0.8, big);
    }
    for (lesson, x) in [(Lesson::Wrap, 20.0), (Lesson::Stand, 28.0), (Lesson::Ride, 36.0)] {
        for (player, z) in [(0, -4.5), (1, 4.5)] {
            // 한 줄로 걸어야 앞의 판을 지난 뒤에 다음 판이 펴진다.
            l.signs.push(Sign { lesson, player, pos: v(x, course(x).y + 4.6, course(28.0).z + z), across: Vec3::Z });
        }
    }
    l.floor_mut().camps.extend([v(4.0, TOP, 3.0), v(85.0, CISTERN.0.y, -3.4), v(212.0, 0.0, -4.0)]);
    l.lower(v(-0.5, 1.0, 0.0), TOP + HEDGE);
    l.lower(v(end + 0.5, 1.0, 0.0), HEDGE);

    // 굽이마다 화면이 물길을 따라 돈다. 둘이 나란히 달리므로 온 화면을 함께 본다. 구역의 이음매는 둘이 멈추어 모이는 못 하나뿐이다. 앞의 굽이와 그 밑의 다음 굽이가 함께 보이게 높이 물러선다.
    let path = |[from, to]: [f32; 2]| Way::Path(std::array::from_fn(|n| spot(course(from + (to - from) * n as f32 / 7.0))));
    let low = v(-1.0, -20.0, WIDE[0]);
    l.both(low, v(79.0, 70.0, WIDE[1]), View::Chase { way: path([12.0, 86.0]), shot: Shot { back: 10.0, up: 5.6, ahead: 8.0, aim: -0.6, lens: 70.0, solid: true } });
    l.both(low.with_x(v(79.0, 0.0, 0.0).x), v(end + 1.0, 70.0, WIDE[1]), View::Chase { way: path([97.0, 208.0]), shot: Shot { back: 8.6, up: 4.6, ahead: 9.0, aim: -1.6, lens: 74.0, solid: true } });
}

/// 둑이 깨졌으면 물을 쏟고, 물길에 선 사람을 물살로 떠민다.
pub(super) fn step(w: &mut World) {
    let here = |p: Vec3| (SPANS[RAIN][0]..SPANS[RAIN][1]).contains(&p.x);
    if !w.players.iter().flatten().any(|p| here(p.pos)) {
        return;
    }
    works::dredge(w, RAIN, BED + 4.0);
    let dam = spot(Vec3::new(DAM, 0.0, 0.0)).x;
    let shut = w.level.blocks.iter().any(|b| b.look == Look::Crystal && b.half.y > 0.0 && (b.center.x - dam).abs() < 0.5);
    let tick = w.tick;
    let burst = &mut w.level.floor_mut().crystal.burst;
    if shut {
        *burst = None;
        return;
    }
    let since = tick - *burst.get_or_insert(tick);
    works::once(w, 8, since < 20, View::track([spot(Vec3::new(74.0, 31.0, 5.5)), spot(Vec3::new(76.0, 32.5, 6.5))], [spot(Vec3::new(122.0, 14.0, 2.0)), spot(Vec3::new(138.0, 9.0, 0.0))]), 70);
    let front = DAM + since as f32 * DT * FRONT;
    for p in w.players.iter_mut().flatten().filter(|p| p.active() && p.ground.is_some() && here(p.pos)) {
        let x = p.pos.x - SPANS[RAIN][0];
        let mid = course(x);
        if (SOLID[2][0]..SOLID[4][1]).contains(&x) && x < front && (p.pos.y - mid.y).abs() < 1.4 {
            // 화면은 물살에 실린 만큼도 이어 그린다.
            let by = (course(x + 0.5) - course(x - 0.5)).normalize() * SWEEP * DT;
            p.pos += by;
            p.borne += by;
        }
    }
}

/// 쏟아진 물이 닿은 데까지의 x. 둑이 서 있으면 없다.
pub fn flood(w: &World) -> Option<f32> {
    let burst = w.level.floor.as_ref()?.crystal.burst?;
    Some(DAM + (w.tick - burst) as f32 * DT * FRONT)
}

pub(super) fn bot(b: &Bot, x: f32) -> Input {
    let (o, p) = (SPANS[RAIN][0], b.p);
    let ahead = |by: f32| spot(course(x + by));
    match x {
        ..79.0 if p.ride.is_some() || x > 19.0 => Input { jump: b.hop(x > 76.5), ..b.walk(ahead(6.0)) },
        ..79.0 => b.ride([o, o + 19.0], spot(Vec3::new(7.0, TOP, 0.0)), [o + 19.0, o + 79.0], 0.0),
        ..98.0 => reach(b, ahead(8.0).with_z(b.lane * 0.6)),
        ..206.0 => reach(b, ahead(7.0) + Vec3::Z * b.lane * 0.7),
        _ => reach(b, spot(Vec3::new(226.5, 0.0, b.lane * 0.4))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RADIUS;
    use crate::castle::Place;
    use crate::rpg::Skill;

    fn channel(i: usize, x: f32) -> World {
        let mut w = World::new(Level::of(Place::Crystal));
        w.story = false;
        w.drain = false;
        w.level.enemies.clear();
        w.party.learn(Skill::Dash);
        w.join(i);
        w.players[i].as_mut().unwrap().seat(spot(course(x)) + Vec3::Y * RADIUS, Vec3::X);
        w
    }

    fn place(w: &World, i: usize) -> f32 {
        w.players[i].as_ref().unwrap().pos.x - SPANS[RAIN][0]
    }

    /// 물길의 어디에서 떨어져도 바람 그물이 가까운 물길로 되돌린다.
    #[test]
    fn whoever_falls_comes_back_nearby() {
        for (x, side) in [103.0f32, 118.0, 129.0, 140.0, 153.0, 168.0, 179.0, 192.0, 204.0].into_iter().flat_map(|x| [(x, -1.0f32), (x, 1.0)]) {
            let i = usize::from(side > 0.0);
            let mut w = channel(i, x);
            (0..20).for_each(|_| w.step([Input::default(); 2]));
            w.players[i].as_mut().unwrap().pos.z += side * 7.0;
            (0..300).for_each(|_| w.step([Input::default(); 2]));
            let p = w.players[i].as_ref().unwrap();
            assert!(p.active() && p.ground.is_some() && (place(&w, i) - x).abs() < 12.0 && p.pos.y > course(x).y - 3.0, "{x} {side} {:?}", p.pos - spot(Vec3::ZERO));
        }
    }

    /// 둑이 터지면 가만히 있어도 밀려 내려가지만, 달려서 거슬러 오를 수 있다. 둑이 서 있으면 물살이 없다.
    #[test]
    fn the_flood_sweeps_down_but_never_traps() {
        for (i, broken) in [(0, false), (0, true), (1, true)] {
            let mut w = channel(i, 112.0);
            if broken {
                let dam = spot(Vec3::X * DAM).x;
                w.level.blocks.iter_mut().filter(|b| b.look == Look::Crystal && (b.center.x - dam).abs() < 0.5).for_each(|b| b.half = Vec3::ZERO);
            }
            (0..90).for_each(|_| w.step([Input::default(); 2]));
            assert_eq!(place(&w, i) > 114.0, broken, "{i} {}", place(&w, i));
            let back = (0..400).any(|_| {
                let input = Bot::new(&w, i, w.players[i].as_ref().unwrap()).walk(spot(course(place(&w, i) - 4.0)));
                w.step([input; 2]);
                place(&w, i) < 102.0
            });
            assert!(back, "{i} {broken} {}", place(&w, i));
        }
    }
}
