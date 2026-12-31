//! 방1 "조각 맞추는 방"의 모습. 자리와 규칙은 `sim::glass::puzzle`, 모형은 `assets/scans/gla_puzzle.py`가 정한다.

use std::f32::consts::{FRAC_PI_2, TAU};

use glam::{Quat, Vec3};
use sim::World;
use sim::crystal::light;
use sim::glass::puzzle::{CHAINS, EYE, EYES, FLOOR, GOODS, RIM, RING, SHELF, SILL, STEP, TIER, WALL, Works, awake, eye, sunk};
use sim::glass::{AXIS, PUZZLE, lamps, polar, spot, turn};
use sim::level::Switch;

use super::{FACE, beam, facing, glass, pool, round, tangent};
use crate::crystal::light::MOONLIGHT;
use crate::devices;
use crate::fx;
use crate::hall::{Lamp, Mood};
use crate::models::{hex, instance, random};
use crate::render::{GLOW, Instance};
use crate::roof::{gutter, put};
use crate::shapes::Shape::{self, *};
use crate::sound::{BELL, HISS, IRON, Note, TAIKO, WOOD};

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[
    (PuzDais, "PuzDais"),
    (PuzRing, "PuzRing"),
    (PuzLeafA, "PuzLeafA"),
    (PuzLeafB, "PuzLeafB"),
    (PuzAnchor, "PuzAnchor"),
    (PuzShelf, "PuzShelf"),
    (PuzShards0, "PuzShards0"),
    (PuzShards1, "PuzShards1"),
    (PuzShards2, "PuzShards2"),
    (PuzShards3, "PuzShards3"),
    (PuzBench, "PuzBench"),
    (PuzBenchGlass, "PuzBenchGlass"),
    (PuzPicture, "PuzPicture"),
    (PuzPictureGlass, "PuzPictureGlass"),
    (PuzCrate, "PuzCrate"),
    (PuzCrateGlass, "PuzCrateGlass"),
    (PuzWheel, "PuzWheel"),
    (PuzSlot, "PuzSlot"),
    (PuzSpout, "PuzSpout"),
];

/// 사슬을 문 까치발의 거리와 높이, 덮개에 박힌 고리의 거리.
const ARM: [f32; 2] = [16.7, 6.2];
const HOLD: f32 = 12.6;
/// 켜진 뒤 추가 떨어져 걸쇠를 당기기까지의 틱.
const PULL: f32 = 20.0;
/// 물바퀴의 굴대 높이와 반지름.
const AXLE: f32 = FLOOR + STEP - 0.95;
/// 덮개 밑에서 올라오는 물빛.
const DEEP: u32 = 0x7fb4bc;
const DUST: u32 = 0x8a7f6c;

/// 벽의 칸. 북동쪽은 무너져 가운데 거울에 달이 들고, 화면 쪽인 남쪽은 낮게 무너졌다. 문의 자리는 비운다.
fn kind(a: f32) -> Option<usize> {
    [Some(1), Some(1), Some(1), Some(2), Some(1), Some(0), Some(1), Some(0), Some(1), Some(1), Some(1), None, None, Some(1), Some(0), Some(1), Some(2), Some(2), Some(2), Some(1), Some(1), Some(0), Some(1), Some(0)][a as usize / 15]
}

/// 움직이지 않는 것.
pub fn decor(out: &mut Vec<Instance>) {
    let axis = AXIS[PUZZLE];
    round(out, axis, WALL, |_| FLOOR + STEP, kind);
    // 문의 양옆을 메우는 좁은 칸
    for a in [167.8, 192.2] {
        put(out, GlaBay1, axis + Vec3::Y * (FLOOR + STEP), turn(a), Vec3::new(WALL / FACE, 1.0, 0.44));
    }
    for n in 1..3 {
        round(out, axis, WALL, |_| FLOOR + STEP - 12.0 * n as f32, |_| Some(1));
    }
    pool(out, axis + Vec3::Y * 2.0, WALL + 0.8);
    // 무너진 지붕의 서까래. 북쪽 벽에만 남았다.
    for (n, a) in [15.0, 34.0, 75.0, 90.0, 105.0, 135.0, 150.0].into_iter().enumerate() {
        let long = [2.6, 1.6, 3.4, 5.2, 2.4, 4.4, 1.8][n];
        beam(out, spot(PUZZLE, WALL + 0.2, a, FLOOR + 11.5), spot(PUZZLE, WALL - long, a, FLOOR + 11.5 + long * 0.5), 1.0);
    }
    // 덮개가 꺼져도 벽에 남는 것의 받침: 빛추와 등과 물바퀴의 굴대
    for at in (0..4).map(eye).chain(lamps(PUZZLE).iter().copied()) {
        let [_, a] = polar(PUZZLE, at);
        let y = FLOOR + STEP - 0.16;
        beam(out, spot(PUZZLE, WALL + 0.2, a, y), spot(PUZZLE, EYE[0] - 0.6, a, y), 1.2);
        beam(out, spot(PUZZLE, WALL + 0.1, a, y - 1.7), spot(PUZZLE, EYE[0] - 0.3, a, y - 0.1), 0.8);
    }
    let (r, a, _) = GOODS[2];
    for side in [-1.0, 1.0] {
        beam(out, spot(PUZZLE, WALL + 0.2, a + side * 1.2, AXLE - 0.3), spot(PUZZLE, r - 0.8, a + side * 0.4, AXLE - 0.3), 1.0);
    }
    put(out, PuzSpout, spout(), facing(turn(a) * Vec3::NEG_X), Vec3::ONE);
    // 사슬의 까치발
    for a in CHAINS {
        let at = |r: f32, y: f32| spot(PUZZLE, r, a, FLOOR + y);
        beam(out, at(WALL + 0.3, ARM[1] + 0.45), at(ARM[0] - 0.5, ARM[1] + 0.45), 1.3);
        beam(out, at(WALL + 0.1, ARM[1] - 1.3), at(ARM[0] - 0.2, ARM[1] + 0.35), 0.9);
        beam(out, at(WALL - 0.1, STEP), at(WALL - 0.1, ARM[1] + 0.9), 1.0);
    }
}

/// 물이 쏟아지는 홈통의 끝. 바퀴의 한쪽으로 치우쳐, 물의 무게가 바퀴를 민다.
fn spout() -> Vec3 {
    let (r, a, _) = GOODS[2];
    spot(PUZZLE, r - 0.1, a + 3.4, FLOOR + STEP + 2.7)
}

/// 덮개에 놓인 것이 덮개와 함께 움직인 자리. 가운데의 판은 통째로 지고, 둘레의 열두 쪽은 벽의 돌쩌귀에 매달려 밑으로 접힌다. `tilt`는 사슬이 풀려 기운 것이다.
fn carried(fell: f32, tilt: Quat, (at, rot): (Vec3, Quat)) -> (Vec3, Quat) {
    let middle = AXIS[PUZZLE] + Vec3::Y * FLOOR;
    let [r, a] = polar(PUZZLE, at);
    if r < RIM {
        let lean = tilt * Quat::from_axis_angle(Vec3::new(0.8, 0.0, 0.6), 0.03 * fell);
        return (middle + lean * (at - middle) - Vec3::Y * sunk(fell), lean * rot);
    }
    let a = (a / 30.0).round() * 30.0;
    let hinge = spot(PUZZLE, WALL, a, FLOOR + STEP);
    let t = (fell - 0.10 * random(a as u32 + 5)).max(0.0) / 0.46;
    // 벽에 부딪치고 두어 번 되튄다.
    let down = if t < 1.0 { t * t } else { 1.0 - 0.16 * (-(t - 1.0) * 0.9).exp() * ((t - 1.0) * 3.4).sin().abs() };
    let swing = Quat::from_axis_angle(turn(a) * Vec3::Z, down * 1.36);
    let lean = swing * tilt;
    (hinge + swing * (middle + tilt * (at - middle) - hinge), lean * rot)
}

/// 둥근 덮개: 가운데 단과 고리, 둘레의 열두 쪽, 문턱에서 내려오는 단, 그 위의 살림. `spin`은 고리가 돈 만큼이고, `fell`은 갈라진 뒤의 초다.
fn deck(out: &mut Vec<Instance>, spin: Quat, tilt: Quat, fell: f32) {
    let middle = AXIS[PUZZLE] + Vec3::Y * FLOOR;
    let mut lay = |shape: Shape, at: Vec3, rot: Quat, size: Vec3| {
        let (at, rot) = carried(fell, tilt, (at, rot));
        put(out, shape, at, rot, size);
    };
    lay(PuzDais, middle, Quat::IDENTITY, Vec3::ONE);
    lay(PuzRing, middle, spin, Vec3::ONE);
    // 문턱의 단. 널을 가로로 깔았다.
    for (step, low) in [(0.0, 0.0), (1.0, 0.35), (2.0, 0.7), (3.0, 1.05)] {
        let ends = if step == 0.0 { [WALL, 13.2] } else { [13.9 - step * 0.7, 13.2 - step * 0.7] };
        let count = ((ends[0] - ends[1]) / 0.44f32).ceil();
        for k in 0..count as u32 {
            let r = ends[0] + (ends[1] - ends[0]) * (k as f32 + 0.5) / count;
            lay(if (k + step as u32) % 2 == 0 { GlaPlank0 } else { GlaPlank1 }, spot(PUZZLE, r, 180.0, FLOOR + SILL - low), tangent(180.0), Vec3::new(4.0, 1.0, 1.0));
        }
        let r = ends[1] + 0.03;
        for k in [0.12, 0.26] {
            lay(GlaPlank1, spot(PUZZLE, r, 180.0, FLOOR + SILL - low - k - 0.06), tangent(180.0) * Quat::from_rotation_x(FRAC_PI_2), Vec3::new(4.0, 1.0, 0.36));
        }
    }
    for (n, a) in EYES.into_iter().enumerate() {
        lay(PuzShelf, spot(PUZZLE, SHELF.0, a, FLOOR), turn(a), Vec3::ONE);
        lay(PuzAnchor, spot(PUZZLE, HOLD, CHAINS[n], FLOOR), turn(CHAINS[n]), Vec3::ONE);
    }
    let goods = |n: usize| { let (r, a, _) = GOODS[n]; (spot(PUZZLE, r, a, FLOOR + STEP), facing(turn(a) * Vec3::NEG_X)) };
    for (shape, n) in [(PuzBench, 0), (PuzPicture, 1), (PuzCrate, 3), (PuzCrate, 4)] {
        lay(shape, goods(n).0, goods(n).1, Vec3::ONE);
    }
    lay(PuzSlot, goods(2).0, goods(2).1, Vec3::ONE);
    let (r, a) = (RIM - 0.15, GOODS[2].1);
    lay(PuzSlot, spot(PUZZLE, r + 0.12, a, FLOOR), goods(2).1, Vec3::new(0.38, 1.0, 0.42));
    // 쪽은 저마다 벽의 돌쩌귀에서 접히므로 제 각의 자리로 옮긴다.
    for k in 0..12 {
        let a = 30.0 * k as f32;
        let (at, rot) = carried(fell, tilt, (spot(PUZZLE, WALL, a, FLOOR), turn(a)));
        put(out, if k % 2 == 0 { PuzLeafA } else { PuzLeafB }, at - rot * Vec3::X * WALL, rot, Vec3::new(1.0, 1.0, if k % 4 < 2 { 1.0 } else { -1.0 }));
    }
    // 유리는 달을 받는 정도가 자리마다 다르다.
    let mut pane = |shape: Shape, (at, rot): (Vec3, Quat), moon: f32| {
        let (at, rot) = carried(fell, tilt, (at, rot));
        glass(out, shape, at, rot, Vec3::ONE, moon, 0.66);
    };
    for (n, a) in EYES.into_iter().enumerate() {
        pane([PuzShards0, PuzShards1, PuzShards2, PuzShards3][n], (spot(PUZZLE, SHELF.0, a, FLOOR), turn(a)), 0.45);
    }
    for (shape, n) in [(PuzBenchGlass, 0), (PuzPictureGlass, 1), (PuzCrateGlass, 3), (PuzCrateGlass, 4)] {
        pane(shape, goods(n), 0.55);
    }
}

/// 떨어지기 앞과 떨어지는 동안의 덮개. 걷는 면을 재는 시험이 부른다.
#[cfg(test)]
pub(super) fn lid(out: &mut Vec<Instance>, fell: f32) {
    deck(out, Quat::IDENTITY, Quat::IDENTITY, fell);
}

/// 사슬마다 풀린 뒤의 초. 추가 다 떨어져 걸쇠를 당긴 때부터 잰다.
fn loose(works: &Works, tick: u32, t: f32) -> [Option<f32>; 4] {
    works.chains.map(|at| at.map(|at| ((tick - at) as f32 + t - PULL) / 60.0))
}

/// 풀린 사슬 쪽이 내려앉은 만큼. 툭 꺼졌다가 조금 되올라 멎는다.
fn sag(since: f32) -> f32 {
    if since <= 0.0 { 0.0 } else { (since / 0.12).min(1.0) * (1.0 + 1.6 * (-since * 5.0).exp() * (since * 17.0).cos()) }
}

/// 풀린 사슬들 때문에 덮개가 기운 것.
fn tilted(since: &[Option<f32>; 4]) -> Quat {
    let lean: Vec3 = since.iter().zip(CHAINS).filter_map(|(s, a)| Some(Vec3::Y.cross(turn(a) * Vec3::NEG_X) * sag((*s)?) * 0.0075)).sum();
    Quat::from_scaled_axis(-lean)
}

/// 까치발의 도르래를 넘어 덮개를 문 사슬 하나. `since`는 걸쇠가 놓은 뒤의 초다. 놓이면 도르래를 빠져나와 마루에 쏟아진다.
fn chain(out: &mut Vec<Instance>, n: usize, since: Option<f32>, tilt: Quat, fell: f32) {
    const LINKS: usize = 16;
    let a = CHAINS[n];
    let hold = spot(PUZZLE, HOLD, a, FLOOR + 0.27);
    let over = spot(PUZZLE, ARM[0] - 0.22, a, FLOOR + ARM[1] + 0.12);
    let pin = latch(n);
    let [first, second] = [hold.distance(over), over.distance(pin)];
    let taut = |k: usize| {
        let far = (first + second) * k as f32 / LINKS as f32;
        if far < first { hold.lerp(over, far / first) } else { over.lerp(pin, (far - first) / second) }
    };
    // 빈 마루 쪽으로 구불구불 눕는다. 문턱과 이웃한 사슬에서 멀어지는 쪽이다.
    let side = if n == 1 || n == 3 { 1.0 } else { -1.0 };
    let rest = |k: usize| {
        let far = k as f32;
        spot(PUZZLE, HOLD + 0.42 * (far * 1.9).sin() * (far / 3.0).min(1.0), a + side * far * 1.55, FLOOR + 0.05)
    };
    let s = since.unwrap_or(0.0).max(0.0);
    let point = |k: usize| {
        if since.is_none_or(|s| s <= 0.0) {
            return if k == 0 { carried(fell, tilt, (hold, tilt)).0 } else { taut(k) };
        }
        // 벽 쪽의 끝이 먼저 놓여 도르래를 달려 넘고, 덮개 쪽은 당기던 힘에 튕긴다.
        let (from, to) = (taut(k), rest(k));
        let p = (s / 0.62).min(1.0);
        let across = from.lerp(to, p * p * (3.0 - 2.0 * p));
        let y = (from.y - 9.0 * s * s).max(to.y);
        carried(fell, tilt, (across.with_y(y), Quat::IDENTITY)).0
    };
    let mut last = point(0);
    for k in 1..=LINKS {
        let next = point(k);
        devices::cord(out, CordChain, last, next, 1.5);
        last = next;
    }
    let wheel = turn(a) * Quat::from_rotation_z(s.min(0.5) * -30.0);
    put(out, BelWheel, spot(PUZZLE, ARM[0], a, FLOOR + ARM[1] - 0.12), wheel, Vec3::new(0.30, 0.30, 1.2));
}

/// 사슬의 끝을 문 벽의 걸쇠. 빛추의 추가 가는 사슬로 이것을 당긴다.
fn latch(n: usize) -> Vec3 {
    spot(PUZZLE, WALL - 0.42, CHAINS[n], FLOOR + 3.4)
}

/// 달그락거리는 이음매와 쪽 사이에서 이는 먼지. `p`는 0에서 1까지다.
fn dust(out: &mut Vec<Instance>, a: f32, wide: f32, p: f32, seed: u32) {
    if !(0.0..1.0).contains(&p) {
        return;
    }
    for k in 0..9u32 {
        let luck = |n: u32| random(seed * 97 + k * 13 + n);
        let at = spot(PUZZLE, RIM + (WALL - RIM) * luck(0), a + wide * (luck(1) - 0.5), FLOOR + 0.3 + 1.1 * p * luck(2) + STEP * f32::from(luck(0) > 0.55));
        fx::puff(out, at, 1.5 + luck(3), hex(DUST) * 0.55, (seed + k, p));
    }
}

/// 매 프레임 그리는 장치.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let Some(floor) = &world.level.floor else { return };
    let works = &floor.glass.puzzle;
    let fell = works.fell.map_or(0.0, |ticks| (ticks as f32 + t) / 60.0);
    let since = loose(works, world.tick, t);
    let tilt = tilted(&since);
    let spin = floor.sets[works.ring].place(t, (Vec3::ZERO, Quat::IDENTITY)).1;
    deck(out, spin, tilt, fell);
    for (n, s) in since.into_iter().enumerate() {
        chain(out, n, s, tilt, fell);
        dust(out, CHAINS[n], 46.0, s.map_or(-1.0, |s| s / 1.1), n as u32);
        // 이음매가 벌어져 밑의 물빛이 샌다. 풀린 사슬이 늘수록 밝다.
        if let Some(s) = s.filter(|_| fell == 0.0) {
            for d in [-45.0, -15.0, 15.0] {
                let a = ((CHAINS[n] + d) / 30.0).round() * 30.0 + 15.0;
                // 널의 끝이 고르지 않아 군데군데 굵기가 다르게 샌다.
                for k in 0..7u32 {
                    let luck = |n: u32| random(a as i32 as u32 * 31 + k * 7 + n);
                    let long = (TIER - RIM) / 7.0;
                    let size = Vec3::new(long * 1.02, 0.004, 0.010 + 0.030 * luck(1));
                    out.push(instance(Box, spot(PUZZLE, RIM + long * (k as f32 + 0.5), a, FLOOR + 0.012), turn(a), size, (hex(DEEP) * (0.15 + 0.30 * luck(2)) * sag(s).clamp(0.0, 1.0)).extend(1.0), GLOW));
                }
            }
        }
    }
    machine(out, spin, time);
    if world.solo() && let [hub, rider] = light::of(world, PUZZLE).1 && hub.faces(rider.glass()) && !hub.grips.contains(&true) && fell == 0.0 {
        // 혼자 놓은 가운데 거울은 고리의 거울에 건 끈이 끌고 돈다.
        devices::cord(out, CordRope, hub.glass() - Vec3::Y * 0.62, rider.glass() - Vec3::Y * 0.62, 0.4);
    }
    if fell > 0.0 {
        for k in 0..12 {
            dust(out, 30.0 * k as f32, 30.0, fell / 1.3, k + 20);
        }
        // 떨어져 나간 널 조각
        for k in 0..34u32 {
            let luck = |n: u32| random(k * 23 + n + 700);
            let at = spot(PUZZLE, 9.6 * luck(0).sqrt(), 360.0 * luck(1), FLOOR - 0.2 - sunk((fell - 0.12 * luck(2)).max(0.0)));
            put(out, if k % 2 == 0 { GlaPlank0 } else { GlaPlank1 }, at, Quat::from_scaled_axis(Vec3::new(luck(3) - 0.5, luck(4) * 2.0, luck(5) - 0.5) * (3.0 + 5.0 * fell)), Vec3::new(0.7 + 1.6 * luck(6), 1.0, 0.7));
        }
        // 판이 물에 닿는 0.93초에 둘레를 따라 물이 솟는다.
        for k in 0..26u32 {
            let at = spot(PUZZLE, 7.4 + 3.2 * random(k + 40), 13.8 * k as f32 + 24.0 * random(k + 80), 2.1);
            let p = (fell - 0.93 - 0.10 * random(k + 60)) / 0.7;
            if p > 0.0 {
                fx::splash(out, at, 3.0 + 5.0 * random(k + 120).powi(2), (k, p));
                gutter::mist(out, at + Vec3::Y * 0.8, 4.5, 0.4 * (1.0 - p).max(0.0), (k, p.min(1.0)));
            }
        }
    }
}

/// 고리를 돌리는 물바퀴. 지붕에 고였던 빗물이 홈통에서 듣고, 바퀴의 굴대가 마루 밑을 지나 고리의 나무 이를 민다.
fn machine(out: &mut Vec<Instance>, spin: Quat, time: f32) {
    let (r, a, _) = GOODS[2];
    let across = turn(a) * Quat::from_rotation_y(FRAC_PI_2);
    put(out, PuzWheel, spot(PUZZLE, r, a, AXLE), across * Quat::from_rotation_z(-time * 1.1 % TAU), Vec3::ONE);
    let (axis, angle) = spin.to_axis_angle();
    put(out, BelWheel, spot(PUZZLE, RIM - 0.02, a, FLOOR - 0.28), across * Quat::from_rotation_z(-angle * axis.y.signum() * RING[1] / 0.5 % TAU), Vec3::new(0.5, 0.5, 2.6));
    let lip = spout();
    let toward = turn(a) * Vec3::NEG_X;
    super::stream(out, [lip - toward * 2.0 + Vec3::Y * 0.17, lip + Vec3::Y * 0.10], 0.28, 0.0, 0.0, 0.8);
    for (k, wide) in [(0.0, 0.46), (1.0, 0.28)] {
        gutter::fall(out, lip + toward * (0.05 + 0.05 * k) + Vec3::Y * 0.10, toward, [wide, 2.1], 3.0 * k, 1.6);
    }
    for k in 0..4 {
        let part = (time * 1.3 + k as f32 / 4.0).fract();
        gutter::mist(out, lip + toward * 0.2 - Vec3::Y * (1.9 - 0.4 * part), 0.9, 0.35, (k, part));
    }
}

/// 스위치 `s`에 딸린 이 방의 그림. 빛추의 추가 가는 사슬로 벽의 걸쇠를 당긴다. `age`는 켜진 뒤의 틱이고 꺼져 있으면 없다. `wheel`은 빛추에서만 오는, 사슬이 나가는 도르래의 자리다.
pub fn gear(out: &mut Vec<Instance>, _: &World, s: &Switch, age: Option<f32>, wheel: Option<Vec3>, time: f32) {
    let Some((n, wheel)) = (0..4).find(|&n| s.pos.distance(eye(n)) < 0.1).zip(wheel) else { return };
    let pin = latch(n);
    devices::cord(out, CordChain, wheel, pin, 0.7);
    // 켜진 빛추는 높은 데서 보아도 밝고, 꺼진 유리에도 달이 희미하게 맺힌다.
    let (size, glow) = if age.is_some() { (4.2, 0.75) } else { (1.7, 0.30 + 0.07 * (time * 1.4 + n as f32 * 1.7).sin()) };
    fx::sprite(out, s.pos + turn(EYES[n]) * Vec3::NEG_X * 0.35, size, (MOONLIGHT, glow), (0, 0.0, 0.0));
    // 걸쇠는 갈고리 하나다. 당기면 밑으로 젖혀진다.
    let open = age.map_or(0.0, |a| ((a - PULL + 4.0) / 5.0).clamp(0.0, 1.0));
    put(out, GlaLatch, pin, turn(CHAINS[n]) * Quat::from_rotation_z(1.2 - 1.9 * open), Vec3::new(0.6, 1.4, 1.6));
}

/// 이 방의 장치가 바꾸는 빛. 매 프레임 불리고, 방의 날씨에서 처음 값이 온다.
pub fn mood(world: &World, _: f32, mood: &mut Mood, glows: &mut Vec<Lamp>) {
    // 한 화면이 판을 통째로 내려다보므로 멀리서도 사람과 도안이 읽히게 달밤을 밝힌다.
    mood.low *= 1.5;
    mood.high *= 1.5;
    mood.key *= 1.7;
    for n in (0..4).filter(|&n| awake(world, n)) {
        glows.push(Lamp { at: spot(PUZZLE, EYE[0] - 1.2, EYES[n], FLOOR + EYE[1]), radius: 8.0, color: MOONLIGHT * 5.0, seed: 0.0 });
    }
    // 가운데 거울에 떨어진 달빛이 판에 번진다.
    let [hub, _] = light::of(world, PUZZLE).1 else { return };
    glows.push(Lamp { at: hub.glass() + Vec3::Y * 1.6, radius: 13.0, color: MOONLIGHT * 7.0, seed: 0.0 });
}

/// 방 밖에 보이는 것. `decor`와 달리 방의 자리에서 잘리지 않는다.
pub fn beyond(_: &mut Vec<Instance>) {}

/// `Event::Cue(8 * (방 + 1) + n)`의 소리.
pub const SOUNDS: [super::Sound; 8] = [
    // 유리 음은 하나마다 한 음씩 높고, 이어서 사슬이 도르래를 달려 마루에 쏟아진다.
    loosed(&[Note::new(&BELL, 0.0, 0.9, 880.0, 880.0, 0.5), RUN[0], RUN[1], RUN[2], RUN[3], RUN[4]]),
    loosed(&[Note::new(&BELL, 0.0, 0.9, 988.0, 988.0, 0.5), RUN[0], RUN[1], RUN[2], RUN[3], RUN[4]]),
    loosed(&[Note::new(&BELL, 0.0, 0.9, 1175.0, 1175.0, 0.5), RUN[0], RUN[1], RUN[2], RUN[3], RUN[4]]),
    loosed(&[Note::new(&BELL, 0.0, 1.2, 1319.0, 1319.0, 0.5), RUN[0], RUN[1], RUN[2], RUN[3], RUN[4]]),
    // 덮개가 운다. 갈라지기 앞의 열두 틱은 고요하다.
    (0.55, &[Note::new(&WOOD, 0.0, 0.25, 130.0, 96.0, 0.6), Note::new(&WOOD, 0.14, 0.25, 104.0, 82.0, 0.5), Note::new(&IRON, 0.05, 0.3, 210.0, 170.0, 0.3)]),
    // 돌쩌귀가 꺾이고, 널이 벽을 치고, 가운데의 판이 물에 떨어진다.
    (0.65, &[Note::new(&TAIKO, 0.0, 0.7, 74.0, 38.0, 0.9), Note::new(&WOOD, 0.0, 0.2, 190.0, 120.0, 0.7), Note::new(&WOOD, 0.09, 0.2, 240.0, 150.0, 0.5), Note::new(&IRON, 0.05, 0.3, 380.0, 240.0, 0.4), Note::new(&WOOD, 0.46, 0.3, 120.0, 80.0, 0.8), Note::new(&WOOD, 0.55, 0.25, 150.0, 100.0, 0.5), Note::new(&TAIKO, 0.95, 0.8, 60.0, 34.0, 0.7), Note::new(&HISS, 0.95, 1.0, 900.0, 300.0, 0.7)]),
    super::QUIET,
    super::QUIET,
];

/// 풀린 사슬이 달리고 마루에 떨어지는 소리.
const RUN: [Note; 5] = [Note::new(&IRON, 0.34, 0.09, 520.0, 500.0, 0.35), Note::new(&IRON, 0.43, 0.09, 600.0, 560.0, 0.35), Note::new(&IRON, 0.52, 0.09, 480.0, 460.0, 0.35), Note::new(&IRON, 0.74, 0.2, 260.0, 200.0, 0.5), Note::new(&WOOD, 0.74, 0.25, 110.0, 78.0, 0.7)];

const fn loosed(notes: &'static [Note]) -> super::Sound {
    (0.6, notes)
}

/// `Event::Cue(8 * (방 + 1) + n)`이 난 자리에 피는 빛. `n`은 0에서 7까지다.
pub fn cue(_: &mut Vec<Instance>, _: Vec3, _: u8, _: f32, _: u32) {}

/// 사람이 디디는 이 방의 모형. 발밑에 그림이 있는지 재는 시험이 읽는다.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[PuzDais, PuzRing, PuzLeafA, PuzLeafB];

/// 길이 지나지만 `decor`에 발판이 없는 자리. 일부러 끊은 데와 `scene`이 그리는 움직이는 발판이다.
#[cfg(test)]
pub fn bare(_: Vec3) -> bool {
    false
}
