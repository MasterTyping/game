//! 방5 "종탑과 지붕 내리막"의 모습. 자리와 규칙은 `sim::belfry::peal`과 `slope`, 모형은 `assets/scans/bel_peal.py`가 정한다.
//!
//! 오르는 종은 저마다 지렛대 끝에 매달렸고, 지렛대의 안쪽 끝에서 오른 사슬이 마당 밑의 큰 바퀴 하나에 물린 도르래에 감긴다. 그래서 하나가 오르면 이웃이 내린다.
//! 큰 종을 멘 멍에의 밧줄이 덧문도 물고 있다. 멍에가 부러지면 밧줄이 풀려 덧문이 넘어진다.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use glam::{Quat, Vec3};
use sim::World;
use sim::belfry::peal::{BELLS, DRAWN, EDGE, HATCH, KEYS, LIP, MOUTH, PIVOT, SADDLE, TONGUE, angle, bracket, docked, lean, pivot, seat};
use sim::belfry::slope::{self, ARCH, CRASH, GAPS, GLASS, Great, LEAF, PLATE, SHUTTER, SILLS, SKY, at, lie, way};
use sim::belfry::{AXIS, CROWN, OUTER, PEAL, SHAFT, WALL, WIDE, polar, spot, turn};

use super::{beam, lamp};
use crate::devices::cord;
use crate::models::{hex, instance, random};
use crate::render::{GLOW, Instance, LEADED, PLAIN};
use crate::roof::put;
use crate::shapes::Shape::{self, *};
use crate::sound::{HISS, IRON, Note, TAIKO, WOOD};
use crate::fx;

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[
    (SloRoof, "SloRoof"),
    (SloRoofB, "SloRoofB"),
    (SloHead, "SloHead"),
    (SloPier, "SloPier"),
    (PeaSaddle, "PeaSaddle"),
    (PeaArm, "PeaArm"),
    (PeaBracket, "PeaBracket"),
    (PeaRail, "PeaRail"),
    (PeaPale, "PeaPale"),
    (PeaBar, "PeaBar"),
    (PeaGate, "PeaGate"),
    (PeaFrame, "PeaFrame"),
    (PeaYoke, "PeaYoke"),
    (PeaYokeB, "PeaYokeB"),
    (PeaShutter, "PeaShutter"),
    (PeaJamb, "PeaJamb"),
    (PeaHooks, "PeaHooks"),
    (PeaLouvre, "PeaLouvre"),
    (SloSill, "SloSill"),
    (SloStack, "SloStack"),
    (SloGlass, "SloGlass"),
    (SloPane, "SloPane"),
    (SloLeaf, "SloLeaf"),
    (SloMast, "SloMast"),
    (SloPlate, "SloPlate"),
    (SloArch, "SloArch"),
];

/// 기둥이 선 땅의 깊이와, 지붕을 인 기둥이 선 거리.
const DEEP: f32 = -13.5;
const PIERS: [f32; 15] = [13.0, 24.5, 40.0, 52.0, 63.0, 72.5, 82.0, 98.0, 110.0, 122.0, 134.0, 156.0, 168.0, 180.0, 190.0];
/// 지렛대의 축에서 안장의 윗면까지와, 지렛대의 안쪽 끝까지.
const SEAT: f32 = 0.70;
const TAIL: f32 = 2.5;
/// 지렛대마다의 도르래가 걸린 높이와 그 반지름. 마지막 종은 마당에 닿아 있어 사슬을 밑에서 당긴다.
const WHEEL: [f32; BELLS] = [41.75, 41.75, 41.75, 41.75, 39.6];
const PULLEY: f32 = 0.55;
/// 큰 종의 크기와, 종의 가운데에서 고리까지, 멍에가 걸린 높이, 그 밧줄이 틀을 떠나는 자리의 반폭.
const GREAT: f32 = 4.0;
const RING: f32 = 3.4;
const YOKE: f32 = 10.62;
/// 덧문 기둥의 도르래의 높이와 옆.
const JAMB: [f32; 2] = [5.75, 5.45];
/// 널다리의 줄이 넘어가는 기둥의 도르래의 높이.
const MAST: f32 = 4.75;

/// 움직이지 않는 것.
pub fn decor(out: &mut Vec<Instance>) {
    for (n, ([from, to], half)) in slope::boards().into_iter().enumerate() {
        put(out, if n % 3 == 1 { SloRoofB } else { SloRoof }, from.midpoint(to), lie((to - from).normalize()), Vec3::new(1.0, 1.0, half / slope::HALF));
    }
    // 골짜기의 바닥에서 쌓은 기둥이 지붕을 인다.
    for s in PIERS {
        let wide = if (SKY[0]..SKY[1]).contains(&s) { 1.45 } else { 1.0 };
        put(out, SloHead, at(s, 0.0) - Vec3::Y * 0.55, flat(s), Vec3::new(1.0, 1.0, wide));
        pier(out, s, 0.0, 3.2);
    }
    for side in [-1.0, 1.0] {
        pier(out, ARCH[0], side * (ARCH[1] + 0.7), 2.9);
    }
    put(out, SloArch, at(ARCH[0], 0.0), flat(ARCH[0]), Vec3::ONE);
    // 내려앉은 데의 두 끝에는 부러진 들보가 비죽이 남았다.
    for (n, [from, to]) in GAPS.into_iter().enumerate() {
        for k in 0..6u32 {
            let luck = |m: u32| random(n as u32 * 41 + k * 7 + m + 18200);
            let (end, ahead) = if k % 2 == 0 { (from - 0.6, 1.0) } else { (to + 0.6, -1.0) };
            let root = at(end, -2.6 + k as f32 * 1.04) - Vec3::Y * 0.27;
            beam(out, root, root + way(end) * ahead * (1.1 + 0.8 * luck(0)) - Vec3::Y * 0.35 * luck(1), 0.5);
        }
    }
    for (n, s) in SILLS.into_iter().enumerate() {
        put(out, if n == 2 { SloStack } else { SloSill }, at(s, 0.0), lie(way(s)), Vec3::ONE);
    }
    // 천창
    for k in 0..6 {
        let s = SKY[0] + 0.6 + (SKY[1] - SKY[0] - 0.6) * (k as f32 + 0.5) / 6.0;
        put(out, SloGlass, at(s, 0.0), lie(way(s)), Vec3::ONE);
        // 등불빛으로 다 칠하면 벽돌 상자로 읽힌다. 때 낀 유리에 흐린 하늘이 비친다.
        let sky = Vec3::new(0.80, 0.90, 0.88) * (1.2 + 0.5 * random(k + 18300));
        out.push(Instance { form: LEADED, ..instance(SloPane, at(s, 0.0), lie(way(s)), Vec3::ONE, sky.extend(0.72), GLOW) });
    }
    for lane in [-1.0, 1.0] {
        put(out, SloMast, mast(lane), flat(LEAF[0]) * Quat::from_rotation_y(if lane > 0.0 { PI } else { 0.0 }), Vec3::ONE);
    }
}

/// 거리 `s`에서 길의 앞을 보되 눕지 않은 채 선다.
fn flat(s: f32) -> Quat {
    lie(way(s).with_y(0.0).normalize())
}

/// 길의 옆에 선 널다리의 기둥의 발치.
fn mast(lane: f32) -> Vec3 {
    at(LEAF[0], lane * 4.62)
}

fn pier(out: &mut Vec<Instance>, s: f32, side: f32, below: f32) {
    let foot = at(s, side);
    if polar(PEAL, foot)[0] < OUTER + 1.5 {
        return;
    }
    let mut top = foot.y - below;
    while top > DEEP {
        put(out, SloPier, foot.with_y(top), flat(s), Vec3::ONE);
        top -= 8.0;
    }
}

/// 둘레를 따라 두른 난간.
fn ring(out: &mut Vec<Instance>, shape: Shape, room: usize, r: f32, [from, to]: [f32; 2], y: f32) {
    let count = ((to - from).to_radians() * r / 1.2).round().max(1.0);
    for k in 0..count as u32 {
        let [a, b] = [0.0, 1.0].map(|t| spot(room, r, from + (to - from) * (k as f32 + t) / count, y));
        put(out, shape, a.midpoint(b), lie((b - a).normalize()), Vec3::new(a.distance(b), 1.0, 1.0));
    }
}

/// 각 `a`를 따라 놓인 난간.
fn spoke(out: &mut Vec<Instance>, shape: Shape, room: usize, [near, far]: [f32; 2], a: f32, y: f32) {
    let count = ((far - near) / 1.2).ceil();
    let long = (far - near) / count;
    (0..count as u32).for_each(|k| put(out, shape, spot(room, near + long * (k as f32 + 0.5), a, y), turn(a), Vec3::new(long, 1.0, 1.0)));
}

/// 축이 `swing`까지 간 다섯 종과 그 지렛대. `was`는 지난 틱의 것이다.
fn bells(out: &mut Vec<Instance>, room: usize, swing: f32) {
    let off = AXIS[room] - AXIS[PEAL];
    for k in 0..BELLS {
        let (a, tilt) = (turn(angle(k)), Quat::from_rotation_z(lean(k, swing).to_radians()));
        let (hub, top) = (pivot(k) + off - Vec3::Y * SEAT, seat(k, swing) + off);
        put(out, PeaArm, hub, a * tilt, Vec3::ONE);
        put(out, PeaSaddle, top, a, Vec3::ONE);
        // 종은 안장보다 늦게 따라 기운다.
        put(out, BelBell, top - Vec3::Y * 0.80, a * Quat::from_rotation_z(-lean(k, swing).to_radians() * 0.10), Vec3::splat(1.55));
        // 앞의 가로대. 다음 종이 다가오면 들린다.
        let next = if k + 1 < BELLS { seat(k + 1, swing).y } else { CROWN };
        let open = ((1.5 - (next + off.y - top.y)) / 1.1).clamp(0.0, 1.0);
        let post = top + a * Vec3::new(-SADDLE[0] + 0.06, 0.0, -SADDLE[1] - 0.02);
        beam(out, post - Vec3::Y * 0.2, post + Vec3::Y * 1.05, 0.36);
        put(out, PeaBar, post + Vec3::Y * 0.94 + a * Vec3::NEG_Z * 0.12, a * Quat::from_rotation_z(open * 1.35), Vec3::ONE);
        // 지렛대의 안쪽 끝에서 오른 사슬이 도르래에 감긴다.
        let hook = hub + a * Vec3::NEG_X * TAIL;
        let wheel = spot(room, PIVOT - TAIL - PULLEY, angle(k), WHEEL[k]);
        cord(out, CordChain, hook, wheel + a * Vec3::X * PULLEY, 1.0);
        put(out, BelWheel, wheel, a * Quat::from_rotation_z(-lean(k, swing).to_radians() * TAIL / PULLEY), Vec3::new(PULLEY, PULLEY, 0.9));
    }
    // 다섯 도르래를 함께 무는 큰 바퀴
    put(out, BelWheel, spot(room, 0.0, 0.0, WHEEL[0] - PULLEY), Quat::from_rotation_y(swing * 2.0) * Quat::from_rotation_x(FRAC_PI_2), Vec3::new(1.75, 1.75, 1.5));
}

/// 벽에 까치발로 내건 등의 각과 높이. 오르는 사람의 맞은편 벽을 차례로 밝힌다.
const SCONCES: [(f32, f32); 12] = [(214.0, 29.6), (238.0, 31.4), (258.0, 33.0), (284.0, 33.6), (302.0, 35.6), (328.0, 35.4), (344.0, 37.6), (14.0, 38.2), (32.0, 39.4), (58.0, 38.4), (76.0, 39.8), (106.0, 38.6)];

/// 디딜 수 없는 데 걸린 등: 지렛대의 받침과 벽이다.
fn hung(room: usize) -> impl Iterator<Item = Vec3> {
    (0..BELLS).map(move |k| bracket(k) + AXIS[room] - AXIS[PEAL]).chain(SCONCES.map(|(a, y)| spot(room, WALL - 1.1, a, y)))
}

/// 마지막 종이 닿아야 허공 쪽으로 열리는, 마당에 오르는 문.
fn landing(out: &mut Vec<Instance>, room: usize, open: f32) {
    let hinge = spot(room, MOUTH[1], LIP, CROWN) + turn(LIP) * Vec3::Z * EDGE;
    put(out, PeaGate, hinge, turn(LIP) * Quat::from_rotation_y(PI - open * 1.75), Vec3::ONE);
}

/// 첫 종으로 나가는 문. 종이 내려와 닿으면 허공 쪽으로 열린다.
fn gate(out: &mut Vec<Instance>, room: usize, open: f32) {
    let a = 180.0 + WIDE + 0.9;
    let hinge = spot(room, 10.2, a, 28.0);
    let long = (10.2 - TONGUE) / 7.6;
    put(out, PeaGate, hinge, turn(a) * Quat::from_rotation_y(PI + open * 1.75), Vec3::new(long, 0.62, 1.0));
}

/// 태엽 손잡이 둘. 어느 것을 돌려도 한 축이 돈다.
fn keys(out: &mut Vec<Instance>, room: usize, wound: f32) {
    for (n, [r, a, y]) in KEYS.into_iter().enumerate() {
        let foot = spot(room, r, a, y);
        let face = turn(a) * Quat::from_rotation_y(if n == 0 { 0.0 } else { FRAC_PI_2 });
        put(out, BelKey, foot, face, Vec3::ONE);
        put(out, BelCrank, foot + Vec3::Y, face * Quat::from_rotation_z(wound), Vec3::ONE);
        // 다리의 사슬은 마루 밑으로 내려가 굴대에 감기고, 마당의 사슬은 큰 종의 틀로 간다.
        let drum = foot + Vec3::Y * 1.12;
        if n == 0 {
            let under = drum - Vec3::Y * 2.1;
            cord(out, CordChain, drum, under, 0.9);
            cord(out, CordChain, under, spot(room, 0.6, a, under.y), 0.9);
        } else {
            cord(out, CordChain, drum, spot(room, 0.0, 0.0, CROWN + 10.3) + turn(slope::FACE) * Vec3::new(0.6, 0.0, -4.4), 0.9);
        }
    }
}

/// 큰 종과, 그것을 메고 덧문을 문 멍에와 밧줄. `drawn`은 당긴 만큼(0..1)이다.
fn great(out: &mut Vec<Instance>, room: usize, state: Great, drawn: f32, time: f32) {
    let off = AXIS[room] - AXIS[PEAL];
    let (middle, spun) = slope::center(state);
    let face = turn(slope::FACE);
    let rot = match state {
        Great::Hung => face * Quat::from_rotation_x(0.012 * drawn * (time * 23.0).sin()),
        // 한쪽이 먼저 빠져 기울었다가 바로 떨어진다.
        Great::Falling(t) => face * Quat::from_rotation_x(0.26 * (t as f32 / 40.0).min(1.0) * (1.0 - ((t as f32 - 40.0) / 34.0).clamp(0.0, 1.0))),
        Great::Rolling(s) => {
            let tip = ((s - slope::LANDS) / 6.0).clamp(0.0, 1.0);
            // 입이 머리보다 넓어 누우면 머리 쪽이 숙는다.
            flat(s) * Quat::from_rotation_x(tip * tip * (3.0 - 2.0 * tip) * 1.80) * Quat::from_rotation_y(-spun)
        }
        Great::Stuck => flat(ARCH[0] - 3.4) * Quat::from_rotation_x(1.80) * Quat::from_rotation_y(-spun),
    };
    put(out, BelBell, middle + off + rot * Vec3::Y * RING, rot, Vec3::splat(GREAT));
    // 멍에. 당기면 휘고, 부러지면 두 쪽이 늘어진다.
    let broken = match state {
        Great::Hung => 0.0,
        Great::Falling(t) => (t as f32 / 40.0).min(1.0),
        _ => 1.0,
    };
    let sag = 0.035 * drawn + 0.95 * broken * broken;
    let top = spot(room, 0.0, 0.0, CROWN + YOKE);
    for (shape, side) in [(PeaYoke, 1.0), (PeaYokeB, -1.0)] {
        // 틀에 걸린 바깥 끝을 축으로 처진다.
        let hold = top + face * Vec3::Z * side * 4.6;
        let rot = face * Quat::from_rotation_x(-side * sag);
        put(out, shape, hold - rot * Vec3::Z * side * 4.6, rot, Vec3::ONE);
    }
    // 종의 고리를 멍에에 동인 밧줄과, 멍에에서 덧문 기둥을 넘어 덧문의 귀를 문 밧줄
    if broken < 1.0 {
        for z in [-0.5, 0.5] {
            cord(out, CordRope, middle + off + rot * Vec3::new(0.0, RING - 0.3, z), top + face * Vec3::new(0.0, -0.2 - 4.4 * (sag - 0.02).max(0.0), z), 2.2);
        }
    }
    let gate = turn(SHUTTER);
    let post = |side: f32| spot(room, 22.0, SHUTTER, CROWN) + gate * Vec3::new(0.0, JAMB[0], side * JAMB[1]);
    for side in [-1.0, 1.0] {
        let from = top + face * Vec3::new(0.3, -0.1 - 3.0 * broken, side * 2.6);
        if broken < 1.0 {
            cord(out, CordRope, from, post(side), 1.6);
        }
        let wheel = post(side) + gate * Vec3::new(0.0, -0.1, -side * 0.35);
        put(out, BelWheel, wheel, gate * Quat::from_rotation_z(broken * 9.0), Vec3::new(0.34, 0.34, 0.8));
    }
}

/// 덧문과 널다리는 제 상자를 그대로 따른다. 모형의 원점이 밑의 돌쩌귀다.
fn hinged(out: &mut Vec<Instance>, world: &World, shape: Shape, set: usize) -> [Vec3; 2] {
    let set = &world.level.floor.as_ref().expect("방 안이다").sets[set];
    let b = &world.level.blocks[set.blocks[0].0];
    let up = b.rot * Vec3::Y * b.half.y;
    put(out, shape, b.center - up, b.rot, Vec3::ONE);
    [b.center - up, b.center + up]
}

/// 이 방의 길과 장치가 멎은 모습. 탑의 다섯 방(`room`)에 저마다 한 번씩 그려, 이웃 방에서도 보인다. 제 방에서 움직이는 것은 `room`이 제 방이면 빼고 `scene`에서 그린다.
pub fn still(out: &mut Vec<Instance>, room: usize) {
    for k in 0..BELLS {
        let hub = pivot(k) + AXIS[room] - AXIS[PEAL] - Vec3::Y * SEAT;
        put(out, PeaBracket, hub, turn(angle(k)), Vec3::ONE);
        // 굴대에서 뻗어 도르래를 문 두 들보
        let wheel = spot(room, PIVOT - TAIL - PULLEY, angle(k), WHEEL[k]);
        for z in [-0.16, 0.16] {
            let side = turn(angle(k)) * Vec3::Z * z;
            beam(out, spot(room, 0.3, angle(k), WHEEL[k]) + side, wheel + side + turn(angle(k)) * Vec3::X * 0.15, 0.24);
        }
    }
    // 첫 종으로 나가는 마루의 난간
    ring(out, PeaRail, room, TONGUE + 0.1, [180.0 - WIDE, 180.0 + WIDE], 28.0);
    spoke(out, PeaRail, room, [TONGUE, SHAFT], 180.0 - WIDE + 0.6, 28.0);
    spoke(out, PeaRail, room, [10.2, SHAFT], 180.0 + WIDE + 0.9, 28.0);
    for at in hung(room) {
        lamp(out, at);
    }
    // 벽의 등을 인 까치발
    for (a, y) in SCONCES {
        let foot = spot(room, WALL - 1.1, a, y);
        beam(out, spot(room, WALL + 0.2, a, y - 0.1), foot - turn(a) * Vec3::X * 0.35 - Vec3::Y * 0.1, 0.42);
        beam(out, spot(room, WALL + 0.1, a, y - 1.4), foot - Vec3::Y * 0.2, 0.34);
    }
    // 소리가 나가던 살창. 바깥의 안개 낀 낮빛이 든다.
    for (a, y) in [(225.0, 30.2), (270.0, 31.4), (315.0, 38.4), (0.0, 35.0), (45.0, 37.2), (90.0, 37.8), (135.0, 32.0), (315.0, 30.2), (0.0, 29.0), (45.0, 30.6)] {
        let face = turn(a) * Quat::from_rotation_y(-FRAC_PI_2);
        let at = spot(room, WALL - 0.12, a, y);
        put(out, PeaLouvre, at, face, Vec3::ONE);
        out.push(instance(Box, at + Vec3::Y * 1.95 + turn(a) * Vec3::X * 0.10, face, Vec3::new(2.4, 3.8, 0.02), (hex(0xc4d2dc) * 1.05).extend(1.0), GLOW));
    }
    // 마당에 올라서는 아귀의 난간
    ring(out, PeaPale, room, MOUTH[1] + 0.2, HATCH, CROWN);
    ring(out, PeaPale, room, MOUTH[0] - 0.2, HATCH, CROWN);
    spoke(out, PeaRail, room, MOUTH, HATCH[0] - 1.0, CROWN);
    put(out, PeaFrame, spot(room, 0.0, 0.0, CROWN), turn(slope::FACE), Vec3::ONE);
    for side in [-1.0, 1.0] {
        put(out, PeaJamb, spot(room, 22.0, SHUTTER, CROWN) + turn(SHUTTER) * Vec3::Z * side * JAMB[1], turn(SHUTTER), Vec3::ONE);
    }
    put(out, PeaHooks, spot(room, WALL - 0.12, 33.0, CROWN + 1.05), turn(33.0) * Quat::from_rotation_y(-FRAC_PI_2), Vec3::ONE);
    if room != PEAL {
        bells(out, room, 0.0);
        gate(out, room, 1.0);
        landing(out, room, 1.0);
        keys(out, room, 0.4);
        great(out, room, Great::Hung, 0.0, 0.0);
        put(out, PeaShutter, spot(room, OUTER + 0.1, SHUTTER, CROWN - 0.2), turn(SHUTTER), Vec3::ONE);
    }
}

/// 매 프레임 그리는 장치.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let Some(floor) = world.level.floor.as_ref() else { return };
    let works = &floor.belfry.peal;
    let swing = works.was + (works.swing - works.was) * t;
    let drawn = works.drawn as f32 / DRAWN as f32;
    bells(out, PEAL, swing);
    gate(out, PEAL, ((1.5 - (seat(0, swing).y - 28.0)) / 1.1).clamp(0.0, 1.0) * if docked(swing) { 1.0 } else { 0.96 });
    landing(out, PEAL, ((1.5 - (CROWN - seat(BELLS - 1, swing).y)) / 1.1).clamp(0.0, 1.0));
    for (n, at) in hung(PEAL).enumerate() {
        crate::worn::fire(out, at + crate::roof::FLAME - Vec3::Y * 0.05, 0.22, 1.0, time, n as u32 * 7 + 400);
    }
    keys(out, PEAL, swing * 14.0 + drawn * 5.0);
    great(out, PEAL, works.great, drawn, time);
    let [foot, end] = hinged(out, world, PeaShutter, works.shutter);
    if matches!(works.great, Great::Hung) || matches!(works.great, Great::Falling(t) if t < CRASH) {
        let face = turn(SHUTTER);
        for side in [-1.0, 1.0] {
            let post = spot(PEAL, 22.0, SHUTTER, CROWN) + face * Vec3::new(0.0, JAMB[0], side * JAMB[1]);
            cord(out, CordRope, post, foot.lerp(end, 0.93) + face * Vec3::Z * side * 3.0, 1.6);
        }
    }
    for lane in 0..2 {
        let side = lane as f32 * 2.0 - 1.0;
        let [_, end] = hinged(out, world, SloLeaf, works.leaves[lane]);
        let arm = mast(side) + Vec3::Y * MAST + flat(LEAF[0]) * Vec3::NEG_Z * side * 0.75;
        put(out, BelWheel, arm, flat(LEAF[0]) * Quat::from_rotation_z(floor.sets[works.leaves[lane]].value * 8.0), Vec3::new(0.30, 0.30, 0.8));
        cord(out, CordRope, arm, end, 0.8);
        // 발판을 밟으면 줄이 천창을 건너 짝의 널다리를 놓아준다.
        let spot = at(PLATE, side * slope::LANE[0]);
        let down = if works.pressed[lane] { 0.11 } else { 0.0 };
        put(out, SloPlate, spot - Vec3::Y * down, lie(way(PLATE)), Vec3::ONE);
        let eye = at(PLATE, side * (GLASS[0] + 0.12)) + Vec3::Y * (GLASS[1] + 0.25);
        let other = mast(-side) + Vec3::Y * MAST + flat(LEAF[0]) * Vec3::Z * side * 0.75;
        cord(out, CordRope, spot + flat(PLATE) * Vec3::NEG_Z * side * 0.72 - Vec3::Y * down, eye, 0.6);
        cord(out, CordRope, eye - Vec3::Y * down, other, 0.6);
    }
    // 구르는 종에 튄 돌이 달리는 사람을 앞지른다. 등 뒤의 종이 얼마나 가까운지 알린다.
    if let Great::Rolling(s) = works.great {
        for k in 0..14u32 {
            let turnover = time * 0.8 + random(k + 18400);
            let (life, luck) = (turnover.fract(), |n: u32| random(k * 17 + n + turnover as u32 * 101));
            let far = s + 3.0 + life * (9.0 + 10.0 * luck(0));
            if far < 0.0 || far > slope::length() || GAPS.iter().any(|g| (g[0]..g[1]).contains(&far)) {
                continue;
            }
            let hop = (life * (4.0 + 3.0 * luck(1)) * PI).sin().abs() * 0.7 * (1.0 - life);
            let size = (0.05 + 0.11 * luck(2)) * (1.0 - life * life);
            let gray = hex(0x5a5850) * (0.7 + 0.5 * luck(4));
            out.push(instance(Rock, at(far, (luck(3) - 0.5) * 5.4) + Vec3::Y * (hop + 0.05), Quat::from_rotation_z(-life * 20.0) * Quat::from_rotation_y(luck(5) * TAU), Vec3::splat(size), gray.extend(1.0), PLAIN));
        }
    }
}

/// `Event::Cue(8 * 방 + n)`의 소리. 사슬이 감김, 멈춤쇠, 멍에가 휨, 멍에가 부러짐, 큰 종이 부딪침, 종이 구름, 널이 떨어짐, 발판.
/// 종은 입이 묶여 있어 울지 않는다. 쇠와 나무의 둔한 소리만 난다.
pub const SOUNDS: [super::Sound; 8] = [
    (0.32, &[Note::new(&IRON, 0.0, 0.05, 420.0, 380.0, 0.5), Note::new(&WOOD, 0.01, 0.06, 180.0, 150.0, 0.7), Note::new(&IRON, 0.09, 0.04, 500.0, 450.0, 0.3)]),
    (0.6, &[Note::new(&IRON, 0.0, 0.10, 260.0, 230.0, 0.8), Note::new(&WOOD, 0.0, 0.10, 140.0, 95.0, 1.2), Note::new(&WOOD, 0.13, 0.08, 220.0, 170.0, 0.6)]),
    (0.55, &[Note::new(&WOOD, 0.0, 0.09, 95.0, 130.0, 1.0), Note::new(&WOOD, 0.10, 0.09, 120.0, 165.0, 0.9), Note::new(&HISS, 0.04, 0.22, 700.0, 1100.0, 0.30), Note::new(&WOOD, 0.22, 0.09, 140.0, 190.0, 0.8)]),
    (0.7, &[Note::new(&WOOD, 0.0, 0.16, 300.0, 70.0, 1.5), Note::new(&HISS, 0.0, 0.20, 2600.0, 500.0, 0.9), Note::new(&WOOD, 0.07, 0.12, 210.0, 60.0, 1.2), Note::new(&IRON, 0.12, 0.20, 210.0, 170.0, 0.5)]),
    (0.7, &[Note::new(&TAIKO, 0.0, 0.8, 62.0, 34.0, 1.5), Note::new(&IRON, 0.0, 0.5, 118.0, 104.0, 0.8), Note::new(&HISS, 0.0, 0.5, 1200.0, 200.0, 0.7), Note::new(&WOOD, 0.05, 0.14, 130.0, 60.0, 1.0)]),
    (0.55, &[Note::new(&TAIKO, 0.0, 0.35, 48.0, 40.0, 1.0), Note::new(&HISS, 0.02, 0.30, 500.0, 280.0, 0.5), Note::new(&IRON, 0.14, 0.12, 130.0, 112.0, 0.3)]),
    (0.62, &[Note::new(&TAIKO, 0.0, 0.35, 90.0, 50.0, 1.1), Note::new(&WOOD, 0.0, 0.14, 170.0, 80.0, 1.3), Note::new(&HISS, 0.01, 0.25, 1500.0, 400.0, 0.5)]),
    (0.55, &[Note::new(&IRON, 0.0, 0.12, 300.0, 240.0, 0.9), Note::new(&WOOD, 0.02, 0.08, 150.0, 110.0, 0.8), Note::new(&HISS, 0.08, 0.35, 900.0, 1700.0, 0.35)]),
];

/// `Event::Cue(8 * 방 + n)`이 난 자리에 피는 빛. `n`은 0에서 7까지다.
pub fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    let (chips, dust, wide) = match n {
        3 => ((26, 0.34), 5, 1.6),
        4 => ((30, 0.42), 18, 4.6),
        5 => ((5, 0.22), 3, 2.4),
        6 => ((10, 0.20), 9, 2.6),
        _ => return,
    };
    let floor = if n == 4 || n == 5 { at - Vec3::Y * 3.3 } else { at };
    fx::rubble(out, floor, age, chips, if n == 3 { 0x5a4630 } else { 0x57544c }, seed);
    let p = age / 40.0;
    if p < 1.0 {
        for k in 0..dust {
            let out_ = Quat::from_rotation_y((k as f32 + random(seed + k)) * TAU / dust as f32) * Vec3::X * wide * (0.45 + 0.9 * p.sqrt());
            fx::puff(out, floor + out_ + Vec3::Y * 0.3, 0.9 + wide * 0.16, hex(0x4a4843), (seed.wrapping_add(k), p));
        }
    }
}

/// 사람이 디디는 이 방의 모형. 발밑에 그림이 있는지 재는 시험이 읽는다.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[SloRoof, SloRoofB, BelParapet];

/// 길이 지나지만 `decor`와 `still`에 발판이 없는 자리. 일부러 끊은 데와 `scene`이 그리는 움직이는 발판이다.
#[cfg(test)]
pub fn bare(p: Vec3) -> bool {
    let [r, _] = polar(PEAL, p);
    if r < 9.7 {
        // 종을 갈아타는 허공
        return p.y > 27.9 && p.y < CROWN + 0.1;
    }
    let [s, _] = slope::along(p);
    // 쓰러진 덧문과, 내려앉은 데와, 천창의 널다리
    r > WALL && (s < slope::PLANK[1] || GAPS.iter().chain([&LEAF]).any(|g| (g[0] - 1.4..g[1] + 1.4).contains(&s)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::belfry::peal::ARM;

    /// 모형의 지렛대 끝이 규칙의 안장을 받치고, 사슬은 늘 도르래 밑에 있다.
    #[test]
    fn arms_carry_their_saddles() {
        for k in 0..BELLS {
            for swing in [0.0, 0.3, 1.0] {
                let tip = pivot(k) + turn(angle(k)) * Quat::from_rotation_z(lean(k, swing).to_radians()) * Vec3::X * ARM;
                assert!(tip.distance(seat(k, swing)) < 1e-3, "{k} {swing}");
            }
            let high = TAIL * 0.47 + 0.1;
            assert!((pivot(k).y - SEAT - WHEEL[k]).abs() > high, "{k}");
        }
    }
}
