//! 방 3 "계단 폭포"(h 0 → 5). 물탑 하나를 감아 오르는 외길이고, 두 군데가 끊겨 폭포가 떨어진다.
//!
//! 빛은 길이거나 열쇠다. 얼리면 물을 가르며 건널 길이 되고, 건너편의 거울을 비틀면 길이 깨지며 빛이 그 거울까지 흘러들어 추를 떨어뜨린다. 추 하나는 물문을 닫고 하나는 나가는 창살을 든다.
//! 얼린 빛만이 물속의 몸을 지킨다. 뛰든 날든 돌다리를 딛든 물에 든 몸은 곧장 쓸려 내려간다.
//!
//! 거울의 차례(`light::of(w, CASCADE)`에서): 첫 단의 붙박이, 둘째 단의 쥐는 거울, 둘째 단 끝의 붙박이, 셋째 단의 쥐는 거울.

use std::sync::LazyLock;

use glam::{Quat, Vec3};

use super::{AXIS, CASCADE, across, arc, cross, curve, grate, lane, line, lock, polar, rail, shell, spot, stairs, stop, turn};
use crate::camera::{Shot, View};
use crate::crystal::falls::{breathe, swing};
use crate::crystal::light::{self, Lamp, SKIM};
use crate::level::{Block, Level, Look, SwitchKind};
use crate::rooms::{Bot, slide};
use crate::rpg::{Element, Event, Skill};
use crate::{DT, Input, Player, World};

/// 이 방의 장치가 기억하는 것. 켜진 빛추에서 되살아난다.
#[derive(Clone, Default, Debug)]
pub struct Works {
    /// 첫 폭포가 마른 만큼(0~1).
    pub ebb: f32,
    /// 마르는 폭포를 비췄다.
    shown: bool,
    /// 나가는 창살이 열린 뒤로 지난 틱.
    open: u32,
}

/// 길의 가운데 반지름과 반폭, 물탑의 반지름과 꼭대기.
pub const ROAD_AT: f32 = 16.0;
pub const HALF: f32 = 2.5;
pub const TOWER: [f32; 2] = [9.0, 14.6];
/// 첫 폭포와 둘째 폭포가 끊은 단의 높이.
pub const LOW: f32 = 3.2;
pub const TOP: f32 = 5.0;
/// 끊긴 두 군데의 각과 높이.
pub const GAPS: [[f32; 3]; 2] = [[270.0, 315.0, LOW], [385.0, 430.0, TOP]];
/// 물탑에서 바깥의 받침까지 건너지른 홈통의 각과 밑면의 높이. 물은 그 두 옆으로 쏟아진다.
pub const TROUGHS: [[f32; 2]; 2] = [[292.5, 11.2], [407.5, 12.6]];
/// 물이 떨어지는 반지름과 홈통의 가운데에서 잰 반폭.
pub const SHEET: [f32; 3] = [9.0, 21.7, 2.8];
/// 네 거울의 반지름과 각. 앞의 둘과 뒤의 둘이 폭포를 사이에 두고 마주 선다.
pub const MIRROR_AT: f32 = 17.6;
pub const MIRRORS: [f32; 4] = [259.0, 324.0, 371.0, 437.0];
/// 두 빛추. 첫 것은 물문을 닫으며 둘째 단의 창살을 들고, 다음 것은 나가는 창살을 든다.
pub const LOCKS: [usize; 2] = [41, 43];
/// 널문을 드는 물통.
pub const TUB: usize = 42;
const ORB: usize = 40;
/// 두 창살의 각.
pub const BARS: [f32; 2] = [336.0, 492.0];
/// 두 창살의 높이와, 첫 창살의 양옆을 막은 격자의 높이. 첫 것은 뒤따르는 눈이 그 밑으로 지날 만큼 높다.
pub const HIGH: [f32; 3] = [6.4, 5.0, 7.0];
/// 두 창살과 격자와 문의 집 위로 사람을 막는 높이. 벽을 차며 올라도 그 위에 서지 못한다.
const SKY: f32 = 15.0;
/// 허물어진 바깥벽의 안쪽 반지름과 두 끝의 각과 꼭대기.
pub const WALL: f32 = 21.84;
pub const WALLED: [f32; 2] = [258.75, 427.5];
pub const CREST: f32 = 8.0;
/// 마른 물길에 드러나는 돌다리의 토막: 홈통의 가운데에서 떨어진 거리와 반폭들, 끊긴 단에서 내려앉은 깊이.
pub const STUBS: f32 = 1.9;
pub const STUB: Vec3 = Vec3::new(0.9, 0.3, 1.1);
const SUNK: f32 = 0.4;
/// 널문이 거울 앞에 선 거리와 반폭들, 들리는 높이.
const AHEAD: f32 = 1.5;
pub const SHUTTER: Vec3 = Vec3::new(0.7, 0.8, 0.08);
pub const LIFT: f32 = 1.35;
/// 어귀와 나가는 문의 각.
const DOORS: [f32; 2] = [223.0, 501.5];
const BEYOND: f32 = 512.0;

/// 폭포에 쓸리는 빠르기(m/s)와, 이만큼 마르면 더는 쓸지 않는 정도, 다 마르는 틱.
const WASH: f32 = 15.0;
const SPENT: f32 = 0.6;
const DRAIN: f32 = 180.0;
/// 쏟아지는 물의 바람이 끊긴 가장자리에서 걷는 사람을 붙드는 거리.
const GUST: f32 = 2.4;
/// 물소리를 겹쳐 잇는 틱과, 물소리가 들리는 거리.
const SURGE: u32 = 72;
const EARSHOT: f32 = 30.0;
/// 남은 사람의 길이 다시 어는 틱.
const KEEP: u32 = 90;

/// `Event::Cue`의 번호: 쓸린 몸, 닫힌 물문, 가라앉은 물통, 멎은 물, 쏟아지는 물.
pub mod cue {
    pub const SPLASH: u8 = 32;
    pub const SHUT: u8 = 33;
    pub const TUB: u8 = 34;
    pub const HUSH: u8 = 35;
    /// 쏟아지는 물의 소리. 여기부터 넷이고 뒤로 갈수록 멀다.
    pub const ROAR: u8 = 36;
}

const SHOT: Shot = Shot { back: 8.5, up: 3.8, ahead: 5.0, aim: 1.0, lens: 62.0, solid: true };

/// `n`번 거울의 밑동.
pub fn mirror(n: usize) -> Vec3 {
    spot(CASCADE, MIRROR_AT, MIRRORS[n], if n < 2 { LOW } else { TOP })
}

/// `n`번 폭포를 건너는 곧은 빛이 각 `a`에서 지나는 자리. `out`만큼 바깥으로 비킨다.
pub fn beam(n: usize, a: f32, out: f32) -> Vec3 {
    let [from, to] = [MIRRORS[2 * n], MIRRORS[2 * n + 1]];
    let near = MIRROR_AT * ((to - from) / 2.0).to_radians().cos();
    spot(CASCADE, near / (a - (from + to) / 2.0).to_radians().cos() + out, a, GAPS[n][2])
}

/// 두 빛추의 유리.
pub fn eye(n: usize) -> Vec3 {
    if n == 0 { spot(CASCADE, 9.7, 314.0, LOW + 4.0) } else { spot(CASCADE, 14.0, 488.5, TOP + 1.7) }
}

/// 물에 잠긴 돌다리의 두 토막: 윗면의 가운데와, x가 길을 따르는 돌림.
pub fn stubs() -> [(Vec3, Quat); 2] {
    let way = (mirror(1) - mirror(0)).normalize();
    let middle = beam(0, TROUGHS[0][0], 0.0) - Vec3::Y * SUNK;
    [-STUBS, STUBS].map(|by| (middle + way * by, Quat::from_rotation_y((-way.z).atan2(way.x))))
}

/// 널문의 밑과, z가 빛이 가는 쪽인 돌림.
pub fn shutter() -> (Vec3, Quat) {
    let way = (mirror(3) - mirror(2)).normalize();
    (mirror(2) + way * AHEAD, Quat::from_rotation_y(way.x.atan2(way.z)))
}

/// 비었을 때 물통의 가운데. 널문의 바깥쪽에 매달려 있다.
pub fn tub() -> Vec3 {
    let (at, rot) = shutter();
    let side = rot * Vec3::X;
    at + side * 1.35 * side.dot(turn(MIRRORS[2]) * Vec3::X).signum() + Vec3::Y * 1.75
}

/// 어귀의 다리와 끊긴 세 단의 가운데 줄.
pub static ROADS: LazyLock<[Vec<Vec3>; 3]> = LazyLock::new(|| {
    let mut first = curve(&[[30.1, DOORS[0], 0.0], [26.4, 217.0, 0.4], [22.4, 213.5, 0.9], [18.7, 217.5, 1.5], [16.6, 228.5, 2.2], [ROAD_AT, 239.0, 2.75], [ROAD_AT, 250.0, LOW], [ROAD_AT, 256.0, LOW]].map(|[r, a, y]| spot(CASCADE, r, a, y)), 5);
    let ring = |a: [f32; 2], y: [f32; 2]| arc(CASCADE, ROAD_AT, a, y).into_iter();
    first.extend(ring([256.0, GAPS[0][0]], [LOW; 2]).skip(1));
    let second = ring([GAPS[0][1], 338.0], [LOW; 2]).chain(ring([338.0, 367.0], [LOW, TOP]).skip(1)).chain(ring([367.0, GAPS[1][0]], [TOP; 2]).skip(1)).collect();
    [first, second, ring([GAPS[1][1], BEYOND], [TOP; 2]).collect()]
});

pub static LINES: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| {
    let at = |r: f32, a: f32, y: f32| spot(CASCADE, r, a, y);
    // 빛은 곧지만 그 위의 걸음은 폭 안에서 조금 휜다. 화면이 멎지 않고 따라 돈다.
    let over = |n: usize| { let [from, to, _] = GAPS[n]; (0..=8).map(move |k| { let t = k as f32 / 8.0; beam(n, from + (to - from) * t, 0.3 * (t * std::f32::consts::PI).sin()) }) };
    let inside = |road: &[Vec3], [from, to]: [f32; 2]| road.iter().copied().filter(|p| { let a = (polar(CASCADE, *p)[1] + 160.0).rem_euclid(360.0) + 200.0; (from..to).contains(&a) }).collect::<Vec<_>>();
    let [first, second, third] = &*ROADS;
    // 거울은 안쪽으로 비켜 간다.
    let mut road = inside(first, [200.0, 251.0]);
    road.extend([(15.7, 255.0), (15.4, 260.0), (15.6, 265.5)].map(|(r, a)| at(r, a, LOW)));
    road.extend(over(0));
    road.extend([(15.9, 319.0), (15.4, 324.0), (15.7, 329.0)].map(|(r, a)| at(r, a, LOW)));
    road.extend(inside(second, [332.0, 364.0]));
    road.extend([(15.5, 367.0), (14.9, 372.0), (14.7, 377.0), (15.1, 381.5)].map(|(r, a)| at(r, a, TOP)));
    road.extend(over(1));
    road.extend([(15.7, 435.0), (15.5, 440.0), (15.8, 445.0)].map(|(r, a)| at(r, a, TOP)));
    road.extend(inside(third, [448.0, 505.0]));
    vec![line(road)]
});
pub static ROAD: LazyLock<&'static [Vec3]> = LazyLock::new(|| &LINES[0][0]);

/// 각이 커지는 쪽.
fn along(a: f32) -> Vec3 {
    turn(a) * Vec3::NEG_Z
}

/// 들어온 문 앞의 곧은 토막.
pub fn porch() -> [Vec3; 2] {
    let (at, inward) = enter();
    [at - inward * 3.0, at]
}

pub(super) fn enter() -> (Vec3, Vec3) {
    let road = &ROADS[0];
    (road[0], (road[3] - road[0]).with_y(0.0).normalize())
}

pub(super) fn out() -> (Vec3, Vec3) {
    (spot(CASCADE, ROAD_AT, DOORS[1], TOP), -along(DOORS[1]))
}

pub(crate) fn camps() -> Vec<Vec3> {
    vec![ROADS[0][3], spot(CASCADE, 15.8, 328.0, LOW)]
}

pub(crate) fn lanterns() -> Vec<Vec3> {
    vec![super::beside(&ROADS[0], 0.5 - HALF)[5], spot(CASCADE, 14.0, 329.0, LOW)]
}

pub(crate) fn lamps() -> Vec<Vec3> {
    [(18.0, 243.0, 2.9), (14.0, 266.5, LOW), (18.0, 350.0, 3.94), (14.0, 367.0, TOP), (14.0, 434.0, TOP), (18.0, 470.0, TOP), (18.0, 487.0, TOP)].map(|(r, a, y)| spot(CASCADE, r, a, y)).into()
}

/// 빛을 내보내는 붙박이 거울. 물탑 꼭대기의 거울이 달빛을 받아 내려보낸다.
pub fn source(n: usize) -> Vec3 {
    spot(CASCADE, 8.5, [251.0, 379.0][n], TOWER[1] + 2.4)
}

pub(crate) fn level(l: &mut Level) {
    l.disc(AXIS[CASCADE] + Vec3::Y * TOWER[1], TOWER[0], 0.0, TOWER[1] + 4.0);
    for road in &*ROADS {
        lane(l, road, HALF);
        rail(l, &super::beside(road, 0.12 - HALF), 0.9);
    }
    lane(l, &porch(), HALF);
    // 바깥벽. 그 위와 끝 너머는 사람만 막는다. 틔우면 폭포를 밖으로 돌아 날아간다.
    let middle = (WALLED[0] + WALLED[1]) / 2.0 + 180.0;
    shell(l, CASCADE, [WALL, WALL + 0.8], [-4.0, CREST], &[[middle, 180.0 - (WALLED[1] - WALLED[0]) / 2.0, CREST]]);
    rail(l, &arc(CASCADE, WALL - 0.1, [250.0, 455.0], [-4.0; 2]), 24.0);
    for [a, y] in TROUGHS {
        // 화면까지 막으면 그 밑에서 높이 뛴 사람에게 눈이 달라붙는다.
        l.blocks.push(Block { center: spot(CASCADE, 15.4, a, y + 0.5), half: Vec3::new(6.6, 0.5, 1.7), rot: turn(a), look: Look::Barrier });
    }
    for (top, rot) in stubs() {
        l.blocks.push(Block { center: top - Vec3::Y * STUB.y, half: STUB, rot, look: Look::Tray });
    }

    // 두 창살과 그 위의 돌, 옆을 막은 격자. 돌은 뒤따르는 눈이 걸리지 않게 사람만 막는다. 둘째 창살은 문의 집에 물려 있다.
    for (n, (a, y)) in [(BARS[0], LOW), (BARS[1], TOP)].into_iter().enumerate() {
        let foot = spot(CASCADE, ROAD_AT, a, y);
        grate(l, LOCKS[n], foot, a, HALF, HIGH[n]);
        l.blocks.push(Block { center: foot + Vec3::Y * (HIGH[n] + SKY / 2.0), half: Vec3::new(HALF + 0.5, SKY / 2.0, 0.35), rot: turn(a), look: Look::Barrier });
    }
    for [r0, r1] in LATTICES {
        across(l, spot(CASCADE, (r0 + r1) / 2.0, BARS[0], LOW - 1.0), BARS[0], (r1 - r0) / 2.0, HIGH[2] + SKY, Look::Barrier);
    }
    let a = (BARS[1] + BEYOND) / 2.0;
    l.blocks.push(Block { center: spot(CASCADE, ROAD_AT, a, TOP + 7.0 + SKY / 2.0), half: Vec3::new(3.2, SKY / 2.0, 3.2), rot: turn(a), look: Look::Barrier });
    for r in HOUSE {
        l.blocks.push(Block { center: spot(CASCADE, r, a, TOP + 3.0), half: Vec3::new(0.2, 4.0, 3.0), rot: turn(a), look: Look::Stage });
    }
    stop(l, out(), HALF);

    // 이 방에서 물의 쌍을 배운다. 좁은 길목이라 그냥 지나칠 수 없다.
    l.switch(SwitchKind::Orb(Skill::Water), ORB, spot(CASCADE, ROAD_AT, 244.0, 4.0));
    lights(l);
    stairs(l, CASCADE, &LINES, SHOT);
}

/// 첫 창살의 양옆을 막은 격자의 두 끝과, 문의 집 두 벽의 반지름.
pub const LATTICES: [[f32; 2]; 2] = [[9.0, 13.5], [18.5, 21.8]];
pub const HOUSE: [f32; 2] = [13.0, 19.0];

fn lights(l: &mut Level) {
    let base = l.floor_mut().crystal.lamps.len();
    // 쥐는 거울은 처음에 엉뚱한 데를 비춘다.
    let start = |way: Vec3| way.x.atan2(way.z).to_degrees();
    for n in 0..2 {
        let [foot, far] = [mirror(2 * n), mirror(2 * n + 1)];
        let a = start(far - foot);
        let mut fixed = Lamp::new(source(n), foot, [a; 2], a);
        fixed.rests = vec![far + Vec3::Y * SKIM];
        // 짝에게 남기는 길(`keep`)이 건너편 거울에서 멎게 한다. 스위치가 없는 번호다.
        fixed.eyes = vec![(usize::MAX, far + Vec3::Y * SKIM)];
        let idle = if n == 0 { turn(MIRRORS[1]) * Vec3::X } else { AXIS[CASCADE] - far };
        let mut held = Lamp::relay(far, [-180.0, 180.0], start(idle), base + 2 * n, &[(LOCKS[n], eye(n))]);
        held.keeps = light::DWELL;
        l.floor_mut().crystal.lamps.extend([fixed, held]);
        lock(l, LOCKS[n], eye(n));
    }
    // 삼발이는 사람만 막는다.
    for n in 0..4 {
        l.blocks.push(Block { center: mirror(n) + Vec3::Y * 0.6, half: Vec3::new(0.35, 0.6, 0.35), rot: turn(MIRRORS[n]), look: Look::Barrier });
    }
    let (foot, rot) = shutter();
    l.blocks.push(Block { center: foot + Vec3::Y * 1.4, half: Vec3::new(SHUTTER.x + 0.15, 1.4, 0.15), rot, look: Look::Barrier });
    l.blocks.push(Block { center: foot + Vec3::Y * SHUTTER.y, half: SHUTTER, rot, look: Look::Stage });
    slide(l, TUB, l.blocks.len() - 1, Vec3::Y * LIFT, true);
    l.beat(TUB, 0, View::fixed(foot, foot + Vec3::X));
    l.switch(SwitchKind::Basin, TUB, tub());
}

fn beams(w: &World) -> &[Lamp] {
    light::of(w, CASCADE).1
}

/// 어귀에서 문까지 200에서 560까지로 잰 각.
fn angle(p: Vec3) -> f32 {
    (polar(CASCADE, p)[1] + 160.0).rem_euclid(360.0) + 200.0
}

/// `n`번 폭포가 아직 사람을 쓸어내리는지.
pub fn runs(w: &World, n: usize) -> bool {
    n == 1 || w.level.floor.as_ref().is_some_and(|f| f.glass.cascade.ebb < SPENT)
}

/// `n`번 폭포 위의 언 빛이 건너편까지 닿았는지.
pub fn whole(w: &World, n: usize) -> bool {
    beams(w)[2 * n].ice.as_ref().is_some_and(|ice| angle(ice.to) > GAPS[n][1] - 0.5)
}

/// `p`가 쏟아지는 물속에 있는 폭포의 번호. 언 빛 위는 물이 갈라져 있다.
fn soaked(w: &World, p: Vec3) -> Option<usize> {
    (0..2).find(|&n| {
        let [a, top] = TROUGHS[n];
        let off = turn(a).inverse() * (p - AXIS[CASCADE]);
        runs(w, n) && (SHEET[0]..SHEET[1]).contains(&off.x) && off.z.abs() < SHEET[2] && p.y < top && !beams(w).iter().any(|l| l.bears(p))
    })
}

/// 가장 가까운 사람에게 들리는 물소리(0이 가장 크다). 마르는 폭포는 그만큼 멀어진다.
fn roar(w: &World) -> Option<u8> {
    let heard = |n: usize| {
        let left = if n == 0 { 1.0 - w.level.floor.as_ref().map_or(0.0, |f| f.glass.cascade.ebb) } else { 1.0 };
        let far = w.players.iter().flatten().map(|p| (p.pos - beam(n, TROUGHS[n][0], 0.0)).with_y(0.0).length()).fold(EARSHOT, f32::min);
        left * (1.0 - far / EARSHOT)
    };
    let loud = heard(0).max(heard(1));
    (loud > 0.0).then_some(((1.0 - loud) * 4.0) as u8)
}

/// 물보라의 바람이 부는 가장자리에 걸어 온 사람: 가장자리까지의 거리와 물 쪽.
fn blown(w: &World, p: &Player) -> Option<(f32, Vec3)> {
    let [r, _] = polar(CASCADE, p.pos);
    let a = angle(p.pos);
    if p.ground.is_none() || (r - ROAD_AT).abs() > HALF + 0.3 {
        return None;
    }
    (0..2).filter(|&n| runs(w, n) && !whole(w, n)).find_map(|n| {
        let [from, to, y] = GAPS[n];
        let ends = [(from - a, along(a)), (a - to, -along(a))].map(|(by, way)| (by.to_radians() * r, way));
        ends.into_iter().find(|(far, _)| (0.0..GUST).contains(far) && (p.pos.y - y).abs() < 1.5)
    })
}

/// 물문이 내려오고 다리가 드러나는 것을 비추는 눈. 길이 가는 쪽을 보아 들리는 창살과, 거울을 쥔 사람과 건너편에 남은 짝이 함께 담긴다.
fn drained() -> View {
    let at = |r: f32, a: f32, y: f32| spot(CASCADE, r, a, y);
    View::glide([at(28.0, 241.0, 14.0), at(28.0, 243.0, 12.0)], [at(14.0, 294.0, 5.5), at(14.0, 295.0, 4.0)])
}

pub(crate) fn step(w: &mut World) {
    let tick = w.tick;
    let mut cues = vec![];
    let [shut, open] = LOCKS.map(|g| w.level.group_on(g, tick));
    // 이어 하는 사람에게는 이미 마른 물이다. 다 열린 창살은 저장되므로 물보다 먼저 열려 있으면 되살린 것이다.
    if shut && w.level.floor_mut().glass.cascade.ebb == 0.0 && w.level.gates.iter().any(|g| g.group == LOCKS[0] && g.t >= 1.0) {
        let works = &mut w.level.floor_mut().glass.cascade;
        (works.ebb, works.shown) = (1.0, true);
    }
    let was = w.level.floor_mut().glass.cascade.ebb;
    if shut && was < 1.0 {
        let now = (was + 1.0 / DRAIN).min(1.0);
        w.level.floor_mut().glass.cascade.ebb = now;
        cues.extend((was == 0.0).then(|| (cue::SHUT, spot(CASCADE, 10.0, TROUGHS[0][0], TROUGHS[0][1]))));
        cues.extend((now == 1.0).then(|| (cue::HUSH, beam(0, TROUGHS[0][0], 0.0))));
    }
    // 물문이 내려오고 물이 위에서부터 마르고 다리가 드러나는 것을, 남은 짝과 함께 바깥에서 본다.
    if shut && was < 0.3 && !w.level.floor_mut().glass.cascade.shown {
        let view = drained();
        w.level.floor_mut().glass.cascade.shown = w.moment(view, 170);
    }
    let first = light::of(w, CASCADE).0;
    for (n, _) in [shut, open].into_iter().enumerate().filter(|(_, on)| *on) {
        // 추를 떨어뜨린 거울은 다시 쥘 까닭이 없다.
        let lamp = &mut w.level.floor_mut().crystal.lamps[first + 2 * n + 1];
        lamp.arc = [lamp.angle; 2];
    }
    if open {
        let age = &mut w.level.floor_mut().glass.cascade.open;
        *age = age.saturating_add(1);
        // 건너편에 짝이 남지 않게 그 길을 다시 얼려 둔다. 빛은 할 일을 마쳤다.
        if *age > KEEP && beams(w)[2].ice.as_ref().is_none_or(|ice| ice.until != u32::MAX) {
            let mut lamp = beams(w)[2].clone();
            lamp.keep(&mut w.level, tick);
            w.level.floor_mut().crystal.lamps[first + 2] = lamp;
            cues.push((light::cue::FREEZE, beam(1, TROUGHS[1][0], 0.0)));
        }
    }
    // 빛이 건너편에 닿기 전에 언 토막은 길이 못 되고 곧 깨진다. 묶인 채로 기다리지 않게 한다.
    for n in 0..2 {
        let short = !whole(w, n);
        let mut lamp = beams(w)[2 * n].clone();
        if short && lamp.ice.as_ref().is_some_and(|ice| tick > ice.born + 20) && let Some(at) = lamp.thaw(&mut w.level) {
            w.level.floor_mut().crystal.lamps[first + 2 * n] = lamp;
            cues.push((light::cue::SHATTER, at));
        }
    }
    cues.extend(w.level.gates.iter().filter(|g| g.group == TUB && g.t > 0.0 && g.t < 0.05).map(|_| (cue::TUB, tub())));

    if tick.is_multiple_of(SURGE) {
        cues.extend(roar(w).map(|n| (cue::ROAR + n, beam(1, TROUGHS[1][0], 0.0))));
    }

    let wet: [Option<usize>; 2] = std::array::from_fn(|i| soaked(w, w.players[i].as_ref().filter(|p| p.active())?.pos));
    let gust: [Option<(f32, Vec3)>; 2] = std::array::from_fn(|i| blown(w, w.players[i].as_ref().filter(|p| p.active())?));
    for i in 0..2 {
        let Some(p) = &mut w.players[i] else { continue };
        if wet[i].is_some() {
            if p.vel.y > -WASH * 0.9 {
                cues.push((cue::SPLASH, p.pos));
            }
            // 뛰는 몸도 나는 몸도 돌을 디딘 몸도 똑같이 쓸린다.
            let off = if p.ground.is_some() { turn(polar(CASCADE, p.pos)[1]) * Vec3::X * 9.0 } else { Vec3::ZERO };
            (p.vel, p.thrown, p.coyote, p.jump_buffer, p.dash) = (off - Vec3::Y * WASH, 2, 0, 0, 0);
            (p.air_jump, p.dash_ready, p.hook, p.gliding) = (false, false, None, false);
            // 날개를 편 몸은 규칙이 느리게 내리므로 모자란 만큼 여기서 내린다.
            p.pos.y -= if p.held.special && p.ground.is_none() { (WASH - 3.0) * DT } else { 0.0 };
        } else if let Some((far, way)) = gust[i] {
            let by = p.vel.dot(way);
            p.vel -= way * (by - by.min((far - 0.9) * 6.0));
            p.dash = 0;
        }
    }
    cues.into_iter().for_each(|(n, at)| w.notify(Event::Cue(n), at));
    // 문의 집 바깥을 스쳐 떨어지는 사람이 문턱을 넘은 것으로 세지 않는다.
    if open {
        cross(w, CASCADE);
    }
}

/// 물통의 앞에 서서 물줄기를 겨눈다.
fn fill(b: &Bot) -> Input {
    let at = tub();
    let stand = spot(CASCADE, 15.6, 366.0, TOP);
    if (b.p.pos - stand).with_y(0.0).length() > 1.0 {
        return b.walk(stand);
    }
    let to = (at - b.p.pos).with_y(0.0).normalize_or(Vec3::X);
    if b.p.facing.dot(to) < 0.95 {
        return b.walk(b.p.pos + to * 0.6);
    }
    let own = b.i == 0;
    Input { pick: Some(Element::Water), spell: own, other: !own, ..Input::default() }
}

/// 1P가 먼저 건너가 거울을 비틀고 2P가 얼린다. 한 사람만 있는 단에서는 그 사람이 할 수 있는 것을 한다.
pub(crate) fn bot(w: &World, i: usize) -> Option<Input> {
    let p = w.players[i].as_ref()?;
    let b = Bot::new(w, i, p);
    let a = angle(p.pos);
    let lamps = beams(w);
    let friend = w.players[1 - i].as_ref().filter(|p| p.active()).map(|p| angle(p.pos));
    let solo = w.solo();
    // 얼음이 넉넉히 남았으면 건넌다.
    let road = |n: usize| whole(w, n) && lamps[2 * n].ice.as_ref().is_some_and(|ice| lamps[2 * n].bears(p.pos) || ice.until.saturating_sub(w.tick) > 130);
    let idle = Some(Input::default());
    let frost = |n: usize| if (solo || i == 1) && lamps[2 * n].end.distance(mirror(2 * n + 1) + Vec3::Y * SKIM) < 1.5 { breathe(&b, &lamps[2 * n]) } else { Input::default() };
    if a < GAPS[0][0] {
        if a < 262.0 || !w.party.skills.contains(&Skill::Water) || !runs(w, 0) {
            return None;
        }
        // 둘이면 한 사람만 먼저 건너고, 다른 사람은 물이 마르기를 기다린다.
        let first = solo || i == 0 && friend.is_some_and(|f| f < GAPS[0][0]);
        return if road(0) && first { None } else if lamps[0].ice.is_none() && friend.is_none_or(|f| f < GAPS[0][0]) { Some(frost(0)) } else { idle };
    }
    if a < GAPS[0][1] {
        return None;
    }
    if a < GAPS[1][0] {
        let here = |f: f32| (GAPS[0][1]..GAPS[1][0]).contains(&f);
        if w.revealing() {
            return idle;
        }
        if !b.on(LOCKS[0]) {
            return if solo || i == 0 || !friend.is_some_and(here) { Some(swing(&b, &lamps[1], eye(0))) } else { idle };
        }
        if a < 362.0 {
            return None;
        }
        if !b.on(TUB) {
            return if solo || i == 0 { Some(fill(&b)) } else { idle };
        }
        if a < 377.0 || road(1) {
            return None;
        }
        // 짝이 이 단에 올 때까지 기다렸다가 함께 건넌다.
        let near = friend.is_none_or(|f| f > 374.0);
        return if lamps[2].ice.is_none() && near && !b.on(LOCKS[1]) { Some(frost(1)) } else { idle };
    }
    if a >= GAPS[1][1] && !b.on(LOCKS[1]) {
        return if solo || i == 0 || friend.is_some_and(|f| f < GAPS[1][1]) { Some(swing(&b, &lamps[3], eye(1))) } else { idle };
    }
    None
}

/// 앞만 누르는 사람이 여기서 장치를 기다리는지. 물이 막은 가장자리와, 창살이 닫힌 두 단이다.
#[cfg(test)]
pub(crate) fn waits(w: &World, i: usize) -> bool {
    let Some(p) = w.players[i].as_ref().filter(|p| p.ground.is_some()) else { return false };
    let a = angle(p.pos);
    let on = |g| w.level.group_on(g, w.tick);
    let dry = |n: usize| !runs(w, n) || whole(w, n);
    (264.0..GAPS[0][0]).contains(&a) && !dry(0) || (GAPS[0][1]..BARS[0]).contains(&a) && !on(LOCKS[0]) || (363.0..GAPS[1][0]).contains(&a) && !(on(TUB) && dry(1)) || (GAPS[1][1]..BARS[1]).contains(&a) && !on(LOCKS[1])
}

/// 일부러 끊은 두 군데인지. 길의 시험이 읽는다.
#[cfg(test)]
pub(crate) fn bare(p: Vec3) -> bool {
    super::SPANS[CASCADE][0] < p.x && p.x < super::SPANS[CASCADE][1] && GAPS.iter().any(|[from, to, _]| (*from..*to).contains(&angle(p)))
}

#[cfg(test)]
mod tests {
    use super::super::tests::{ALL, run, run_room, wake};
    use super::*;
    use crate::RADIUS;
    use crate::castle::Place;

    /// 두 폭포 앞까지 배울 것을 다 배운 사람을 `at`에 세운다.
    fn stand(who: &[usize], at: Vec3, to: Vec3) -> World {
        let mut w = wake(who, 5, 0.0);
        for skill in [Skill::Water, Skill::Hook, Skill::Beast] {
            w.party.learn(skill);
        }
        who.iter().for_each(|&i| w.players[i].as_mut().unwrap().seat(at + Vec3::Y * RADIUS, (to - at).with_y(0.0).normalize()));
        w.step([Input::IDLE; 2]);
        w
    }

    /// 여러 버릇으로 `to`를 향해 뛰고 난다.
    fn leap(w: &World, i: usize, to: Vec3, way: usize) -> Input {
        let Some(p) = w.players[i].as_ref() else { return Input::IDLE };
        let t = w.tick as usize;
        let tap = |every: usize| t % every == 0;
        Input {
            jump: way > 0 && tap([1, 40, 13, 25, 17, 9][way]),
            dash: way > 1 && tap([1, 1, 31, 26, 50, 21][way]),
            special: way == 3 && t % 90 > 25 || way == 5 && t % 60 > 30,
            attack: way == 4 && tap(29),
            ..Bot::new(w, i, p).walk(to)
        }
    }

    fn far(w: &World, i: usize) -> f32 {
        w.players[i].as_ref().filter(|p| p.active() && p.ground.is_some()).map_or(0.0, |p| angle(p.pos))
    }

    #[test]
    fn the_falls_drag_every_leap() {
        for n in 0..2 {
            let [from, to, y] = GAPS[n];
            for way in 0..6 {
                for r in [14.0, 16.0, 18.2] {
                    let goal = spot(CASCADE, r, to + 4.0, y);
                    let mut w = stand(&[0], spot(CASCADE, r, from - 7.0, y), goal);
                    let over = run(&mut w, 500, |w, i| leap(w, i, goal, way), |w| far(w, 0) >= to - 0.5);
                    assert!(!over, "{n} {way} {r}");
                    // 걷기만 하면 바람에 막혀 떨어지지도 않는다.
                    assert!(way > 0 || w.players[0].as_ref().unwrap().active());
                }
            }
        }
    }

    #[test]
    fn keys_cannot_be_leapt_over() {
        // 어귀와 첫 단에서 다른 단으로, 둘째 단에서 창살 너머로.
        let at = |r: f32, a: f32, y: f32| spot(CASCADE, r, a, y);
        let starts = [at(24.6, 214.0, 0.7), at(17.0, 228.0, 2.1), at(16.0, 250.0, LOW), at(17.8, 266.0, LOW), at(14.0, 318.0, LOW), at(18.0, 333.0, LOW)];
        for (k, from) in starts.into_iter().enumerate() {
            for (a, limit) in [(342.0, BARS[0]), (440.0, BARS[0]), (485.0, BARS[0]), (505.0, BARS[0])] {
                for way in 1..6 {
                    for r in [13.8, 18.4, 23.0] {
                        let goal = at(r, a, TOP + 6.0);
                        let mut w = stand(&[0], from, goal);
                        let over = run(&mut w, 420, |w, i| leap(w, i, goal, way), |w| far(w, 0) > limit + 1.0);
                        assert!(!over, "{k} {a} {way} {r}: {:?}", w.players[0].as_ref().unwrap().pos);
                    }
                }
            }
        }
    }

    #[test]
    fn the_exit_wants_its_weight() {
        for from in [434.0, 470.0, 488.0] {
            for way in 1..6 {
                for r in [13.8, 16.0, 18.4, 23.0] {
                    let goal = spot(CASCADE, r, 505.0, TOP + 6.0);
                    let mut w = stand(&[0], spot(CASCADE, ROAD_AT, from, TOP), goal);
                    let over = run(&mut w, 420, |w, i| leap(w, i, goal, way), |w| w.room() != Some(CASCADE) || far(w, 0) > BARS[1] + 1.0);
                    assert!(!over, "{from} {way} {r}: {:?} {:?}", w.room(), w.players[0].as_ref().map(|p| (polar(CASCADE, p.pos), p.pos)));
                }
            }
        }
    }

    /// 창살 곁의 벽을 차며 올라도 그 위에 설 데가 없다. 씨앗은 전에 올라섰던 것들이다.
    #[test]
    fn nobody_stands_on_the_gates() {
        for n in [99u32, 258, 390, 505, 565, 569, 662, 722] {
            let mut seed = n.wrapping_mul(7919) + 91;
            let mut next = move || { seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); (seed >> 16) as f32 / 65536.0 };
            let mut w = wake(&[0], 5, 0.0);
            w.party.learn(Skill::Water);
            let exit = n % 2 == 1;
            let (a, y) = if exit { (486.0, TOP) } else { (331.0, LOW) };
            w.players[0].as_mut().unwrap().seat(spot(CASCADE, 14.0 + 4.0 * next(), a, y + 0.3) + Vec3::Y * RADIUS, Vec3::X);
            let lane = if exit { 19.5 } else { 9.5 + 12.0 * next() };
            let mut now = Input::IDLE;
            for t in 0..1200u32 {
                if t % 6 == 0 {
                    let goal = spot(CASCADE, lane + 2.0 * (next() - 0.5), a + 5.0 + 3.0 * next(), 12.0);
                    now = Input { jump: next() < 0.6, dash: next() < 0.15, ..Bot::new(&w, 0, w.players[0].as_ref().unwrap()).walk(goal) };
                }
                w.step([now, Input::IDLE]);
                let p = w.players[0].as_ref().unwrap();
                if p.active() && p.ground.is_some() && p.pos.y > 9.0 {
                    panic!("{n} t{t} a{:.1} r{:.1} y{:.1}", angle(p.pos), polar(CASCADE, p.pos)[0], p.pos.y);
                }
            }
        }
    }

    #[test]
    fn dry_stays_dry_when_resumed() {
        let mut w = wake(&[0], 5, 0.0);
        w.party.cleared.extend([Place::Roof, Place::Belfry]);
        let dry = |w: &World| w.level.floor.as_ref().unwrap().glass.cascade.ebb;
        assert!(run(&mut w, 60 * 40, |w, i| w.bot(i), |w| dry(w) >= 1.0));
        let mut again = World::new(Level::of(Place::Roof));
        assert!(again.restore(&w.save()));
        again.story = false;
        again.join(0);
        run(&mut again, 3, |_, _| Input::IDLE, |_| false);
        assert!(dry(&again) == 1.0 && again.reveal.is_none());
    }

    #[test]
    fn the_roar_fades_with_the_water() {
        let mut w = stand(&[0], spot(CASCADE, ROAD_AT, 324.0, LOW), mirror(1));
        let near = roar(&w).unwrap();
        w.level.floor_mut().glass.cascade.ebb = 1.0;
        assert!(near < roar(&w).unwrap(), "{near}");
        w.players[0].as_mut().unwrap().seat(spot(CASCADE, ROAD_AT, 380.0, TOP + RADIUS), Vec3::X);
        assert!(roar(&w).unwrap() <= near);
    }

    #[test]
    fn ice_parts_the_water() {
        let mut w = stand(&[0], mirror(0) - Vec3::X * 3.0, mirror(1));
        run(&mut w, 200, |_, _| Input::IDLE, |_| false);
        let middle = beam(0, TROUGHS[0][0], 0.0) + Vec3::Y * RADIUS;
        assert_eq!(soaked(&w, middle), Some(0));
        let mut lamp = beams(&w)[0].clone();
        let first = light::of(&w, CASCADE).0;
        lamp.freeze_now(&mut w.level, u32::MAX);
        w.level.floor_mut().crystal.lamps[first] = lamp;
        assert!(whole(&w, 0));
        assert_eq!((soaked(&w, middle), soaked(&w, middle + turn(TROUGHS[0][0]) * Vec3::X * 2.2)), (None, Some(0)));
    }

    #[test]
    fn the_bridge_is_there_before_the_water_stops() {
        let mut w = stand(&[0], spot(CASCADE, ROAD_AT, 250.0, LOW), mirror(1));
        for (top, _) in stubs() {
            assert!(w.level.ground_below(top + Vec3::Y).is_some_and(|g| (g.dist - 1.0).abs() < 0.1));
            assert_eq!(soaked(&w, top + Vec3::Y * RADIUS), Some(0));
        }
        w.level.floor_mut().glass.cascade.ebb = 1.0;
        assert_eq!(soaked(&w, stubs()[0].0 + Vec3::Y * RADIUS), None);
    }

    #[test]
    fn the_one_left_behind_gets_a_road() {
        // 1P가 혼자 건너 마지막 추를 떨어뜨리면, 남은 2P는 앞으로만 걸어도 건넌다.
        let mut w = stand(&[0, 1], spot(CASCADE, 15.0, 435.0, TOP), mirror(3));
        w.players[1].as_mut().unwrap().seat(spot(CASCADE, 14.8, 376.0, TOP) + Vec3::Y * RADIUS, Vec3::X);
        w.level.switches.iter_mut().filter(|s| s.group > ORB && s.group <= LOCKS[1]).for_each(|s| s.on_until = u32::MAX);
        assert!(run(&mut w, 60 * 15, |w, i| if i == 1 { super::super::forward(w, 1) } else { Input::IDLE }, |w| far(w, 1) > GAPS[1][1] + 3.0));
        assert_eq!(w.falls, 0);
    }

    #[test]
    fn every_party_sees_the_water_stop() {
        for who in ALL {
            assert!(run_room(CASCADE, who) > 60 * 10);
            let mut w = wake(who, 5, 0.0);
            assert!(run(&mut w, 60 * 40, |w, i| w.bot(i), |w| w.level.floor.as_ref().unwrap().glass.cascade.shown), "{who:?}");
            assert!(w.reveal.is_some());
        }
    }
}
