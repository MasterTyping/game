//! 태엽 탑의 배치. 앞마당에서 종탑까지 방 여덟과 째깍의 무대. 자리는 방마다 서쪽 끝에서 잰다.

use std::f32::consts::FRAC_PI_2;

use glam::{Quat, Vec2, Vec3};

use super::face;
use crate::camera::{BEHIND, CLIMB, FOLLOW, ORBIT, SECTION, Shot, TILTED, View, Way};
use crate::castle::{Arm, Blade, Drop, HEDGE, Place, Wind};
use crate::level::{Block, Board, EnemyKind, Gate, Hook, Lesson, Level, Look, Sign, Switch, SwitchKind};
use crate::rooms::{bell, plate, sign, sign_to, slide};
use crate::rpg::{Element, FAN, HOPPER, Skill, Ware};

/// 방마다 서쪽과 동쪽 끝. 장식도 이 자리를 본다.
pub const SPANS: [[f32; 2]; 9] = [
    [0.0, 70.0],
    [112.0, 342.0],
    [384.0, 444.0],
    [486.0, 534.0],
    [576.0, 774.0],
    [816.0, 856.0],
    [898.0, 1018.0],
    [1060.0, 1356.0],
    [1398.0, 1398.0 + face::WIDE],
];
pub const YARD: usize = 0;
pub const HALL: usize = 1;
pub const SHAFT: usize = 2;
pub const DIAL: usize = 3;
pub const PENDULUM: usize = 4;
pub const ORGEL: usize = 5;
pub const BELT: usize = 6;
pub const BELFRY: usize = 7;
pub const STAGE: usize = 8;
/// 닿으면 층이 끝나는 자리.
pub(super) const EXIT: f32 = SPANS[STAGE][1] - 4.0;

const NARROW: [f32; 2] = [-5.0, 5.0];
/// 앞마당과 톱니 현관은 남쪽으로 더 넓고, 종탑의 비탈은 양쪽으로 넓다.
pub const DEEP: [f32; 2] = [-8.0, 22.0];
pub const BROAD: [f32; 2] = [-15.0, 15.0];
const TOWER: [f32; 2] = [-8.0, 8.0];
/// 추의 방은 예전 방의 깊이 그대로다.
const OLD: [f32; 2] = [-7.0, 7.0];

// 스위치의 번호. 같은 색으로 그린다.
pub(super) const FRONT: usize = 0;
pub(super) const WHEEL: usize = 1;
pub(super) const FACE: usize = 2;
pub(super) const WIND: usize = 3;
pub(super) const PAIR: usize = 4;
pub(super) const SONG: usize = 5;
pub(super) const TOLL: usize = 6;
pub(super) const COG: usize = 9;
const POUND: usize = 10;
/// 조립 벨트 3층의 고리 둘을 켜는 자리.
const RINGS: usize = 12;
/// 큰 추를 크게 흔드는 분동과, 건너편에서 그대로 붙드는 종.
pub(super) const SWAY: usize = 13;
pub(super) const ACROSS: usize = 14;
pub(super) const HOOK: usize = 11;

/// 새가 바람을 타야 닿는 난간과, 그 너머의 높은 단.
pub(super) const BALCONY: f32 = 9.0;
pub(super) const PERCH: f32 = 8.0;
/// 추의 방의 톱니문이 놓인 자리.
pub(super) const COG_AT: f32 = 174.0;
/// 오르골의 통. 가운데에서 벽까지와 높이.
pub const DRUM: (f32, f32) = (7.0, 40.0);
/// 통을 감고 오르는 빗살. 계단마다 이만큼 높아진다.
pub const RISE: f32 = 2.5;

/// 종탑의 비탈이 꺾이는 윗면의 자리. 이웃한 짝 사이가 비탈이나 평지다.
pub const SLOPES: [[(f32, f32); 3]; 4] = [
    [(46.0, 48.0), (90.0, 36.0), (98.0, 36.0)],
    [(104.0, 36.0), (148.0, 24.0), (156.0, 24.0)],
    [(162.0, 24.0), (206.0, 12.0), (214.0, 12.0)],
    [(220.0, 12.0), (264.0, 0.0), (264.0, 0.0)],
];

/// `room`의 서쪽 끝에서 잰 자리.
pub(super) fn at(room: usize, x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(SPANS[room][0] + x, y, z)
}

/// 통을 감는 `n`번째 계단의 윗면 가운데. 열둘이면 한 바퀴고, 남서쪽 귀퉁이에서 남쪽으로 돈다.
pub fn tooth(n: usize) -> Vec3 {
    let along = (n % 3) as f32 * 7.0 - 10.5;
    let turn = Quat::from_rotation_y((n / 3) as f32 * FRAC_PI_2);
    turn * Vec3::new(along, 0.0, 10.5) + at(ORGEL, 20.0, (n + 1) as f32 * RISE, 0.0)
}

pub(crate) fn level() -> Level {
    let mut l = Level::rooms(Place::Clock, &SPANS, EXIT);
    yard(&mut l);
    hall(&mut l);
    shaft(&mut l);
    dial(&mut l);
    pendulum(&mut l);
    orgel(&mut l);
    belt(&mut l);
    belfry(&mut l);
    wide(&mut l);
    car(&mut l);
    face::build(&mut l, SPANS[STAGE][0]);
    // 방마다 나가는 문과 다음 방의 들어서는 자리. 뒤는 열리는 데 필요한 것이다.
    let ways = [
        (at(YARD, 67.5, 7.5, 0.0), Vec3::NEG_X, at(HALL, 2.5, 0.0, 0.0), Vec3::X, None, Some(FRONT)),
        (at(HALL, 227.0, 0.0, 0.0), Vec3::NEG_X, at(SHAFT, 2.5, 0.0, 0.0), Vec3::X, None, Some(WHEEL)),
        (at(SHAFT, 21.5, 50.0, 0.0), Vec3::NEG_X, at(DIAL, 2.5, 0.0, 0.0), Vec3::X, Some(Skill::Hook), None),
        (at(DIAL, 24.0, 27.0, -3.4), Vec3::Z, at(PENDULUM, 2.5, 0.0, 0.0), Vec3::X, None, Some(FACE)),
        (at(PENDULUM, 195.5, 0.0, 0.0), Vec3::NEG_X, at(ORGEL, 2.5, 0.0, 16.0), Vec3::X, None, None),
        (at(ORGEL, 25.0, DRUM.1, -5.2), Vec3::Z, at(BELT, 2.5, 0.0, 0.0), Vec3::X, None, Some(SONG)),
        (at(BELT, 115.0, 26.0, 0.0), Vec3::NEG_X, at(BELFRY, 2.5, 0.0, 0.0), Vec3::X, None, None),
        (at(BELFRY, 292.5, 0.0, 0.0), Vec3::NEG_X, at(STAGE, 4.0, 0.0, 4.5), Vec3::NEG_Z, None, Some(TOLL)),
    ];
    for (from, back, to, out, skill, group) in ways {
        l.passage([(from, back), (to, out)], skill, group);
    }
    l
}

fn blade(from: Vec3, to: Vec3, seconds: f32, phase: f32, radius: f32) -> Blade {
    Blade { from, to, period: (seconds * 60.0) as u32, phase, radius, lamp: None, frost: Default::default() }
}

/// 천장에서 되풀이해 떨어지는 망치. `turn`은 한 바퀴 가운데 늦게 시작하는 비율이다.
fn hammer(l: &mut Level, top: Vec3, floor: f32, turn: f32) {
    let period = 200;
    l.floor_mut().drops.push(Drop { top, floor, period, late: (period as f32 * turn) as u32, lamp: false, when: None, on: true, frost: Default::default() });
}

fn hook(l: &mut Level, pos: Vec3) {
    l.hooks.push(Hook { pos, group: None });
}

/// 서쪽 끝에서 동쪽으로 늘어놓은 동전.
fn coins(l: &mut Level, room: usize, rows: &[(f32, f32, f32, u32)]) {
    let row = |&(x, y, z, count): &(f32, f32, f32, u32)| (0..count).map(move |n| at(room, x + n as f32 * 1.6, y, z));
    l.floor_mut().coins.extend(rows.iter().flat_map(row));
}

fn fruits(l: &mut Level, room: usize, spots: &[(f32, f32, f32, bool)]) {
    spots.iter().for_each(|&(x, y, z, big)| l.add_fruit(at(room, x, y + 0.8, z), big));
}

fn camps(l: &mut Level, room: usize, spots: &[(f32, f32, f32)]) {
    l.floor_mut().camps.extend(spots.iter().map(|&(x, y, z)| at(room, x, y, z)));
}

fn chaser(l: &mut Level, foot: Vec3) {
    l.add_enemy(EnemyKind::Chaser, foot + Vec3::Y * 0.6, Vec3::Z);
}

fn spiky(l: &mut Level, foot: Vec3) {
    l.add_enemy(EnemyKind::Spiky, foot + Vec3::Y * 0.6, Vec3::Z);
}

/// 방의 처음부터 끝까지 한 화면으로 보는 구역.
fn zone(l: &mut Level, room: usize, [west, east]: [f32; 2], view: View) {
    l.zone(at(room, west, -20.0, -30.0), at(room, east, 60.0, 30.0), view);
}

/// 동쪽으로 가는 사람의 뒤에서, 거리와 렌즈만 바꾼 화면.
fn east(shot: Shot) -> View {
    View::Chase { way: Way::Line(Vec3::X), shot }
}

/// 방에 막 들어선 사람은 문을 등지고 있어, 뒤에서 보면 문에 가린다. 문을 벗어날 때까지는 비스듬히 옆에서 본다.
fn entry(l: &mut Level, room: usize, east: f32) {
    zone(l, room, [-1.0, east], View::follow(Vec3::new(0.26, 0.0, -0.966).normalize()));
}

/// 방의 남북을 다 채우는 단. 윗면이 `y`다.
fn deck(l: &mut Level, room: usize, [west, east]: [f32; 2], y: f32, deep: [f32; 2]) {
    l.slab(at(room, (west + east) / 2.0, y, 0.0), Vec2::new(east - west, deep[1] - deep[0]), Look::Prop);
}

/// 남북을 다 채우는 벽.
fn wall(l: &mut Level, room: usize, [west, east]: [f32; 2], [low, high]: [f32; 2], deep: [f32; 2]) {
    l.wall(at(room, west, low, deep[0]), at(room, east, high, deep[1]), Look::Prop);
}

/// 앞마당: 승강기를 배우고, 테라스에서 문의 종을 친다.
fn yard(l: &mut Level) {
    let v = |x, y, z| at(YARD, x, y, z);
    l.chamber(SPANS[YARD], DEEP, [HEDGE, 24.0, 12.0, HEDGE]);
    wall(l, YARD, [16.0, 28.0], [0.0, 2.4], DEEP);
    wall(l, YARD, [46.0, 70.0], [0.0, 7.5], DEEP);
    l.mover(v(43.8, 0.3, 0.0), v(43.8, 7.6, 0.0), Vec2::splat(3.8), 7.0, 0.0);
    // 받침대에서 돌아보면 보이는 동전 선반
    l.wall(v(26.0, 7.5, -8.0), v(35.0, 8.0, -4.8), Look::Prop);
    l.switches.push(bell(FRONT, v(61.0, 10.8, -5.5), None));
    chaser(l, v(36.0, 0.0, 3.0));
    spiky(l, v(54.0, 7.5, 0.0));
    camps(l, YARD, &[(4.0, 0.0, 3.0), (49.0, 7.5, -4.0)]);
    coins(l, YARD, &[(12.0, 0.9, 0.0, 1), (19.0, 3.3, 0.0, 3), (28.0, 9.0, -6.4, 4), (43.8, 4.5, 0.0, 1), (54.0, 8.4, 4.0, 3)]);
    fruits(l, YARD, &[(34.0, 0.0, -5.0, false), (64.0, 7.5, 5.5, false)]);
    // 승강기 앞에서는 올려다본다. 테라스에 올라서면 다시 뒤에서 따라간다.
    l.zone(v(34.0, -20.0, -30.0), v(45.9, 6.0, 30.0), View::climb(Vec3::X));
    zone(l, YARD, [-1.0, 71.0], View::behind(Vec3::X));
    l.floor_mut().reveals.push((YARD, View::fixed(v(-9.0, 15.0, 27.0), v(40.0, 9.0, -4.0))));
}

/// 1번 방: 톱니 현관. 쓸고 지나는 톱니, 큰 톱니 사이를 공으로, 움직이는 발판, 톱니바퀴에 공 끼우기.
fn hall(l: &mut Level) {
    let v = |x, y, z| at(HALL, x, y, z);
    let west = SPANS[HALL][0];
    l.ground([west, west + 160.0], DEEP);
    l.ground([west + 176.5, west + 230.0], DEEP);
    l.fence(SPANS[HALL], DEEP, [12.0, 12.0, 12.0, HEDGE]);
    l.switch(SwitchKind::Orb(Skill::Pound), POUND, v(9.0, 1.4, 0.0));

    // 아래는 쓸고 지나가는 톱니, 위는 난간 길. 난간 밑은 바람의 대롱으로 연다.
    l.wall(v(14.0, 3.6, -8.0), v(32.0, 4.2, -5.0), Look::Prop);
    for x in [20.0, 26.0] {
        l.wall(v(x - 0.4, 0.0, -8.0), v(x + 0.4, 3.6, -5.0), Look::Prop);
    }
    l.seal(v(20.4, 0.0, -5.7), v(25.6, 3.6, -5.1), Element::Wind);
    let sweep = |x, seconds, phase| blade(v(x, 0.9, -3.4), v(x, 0.9, 6.6), seconds, phase, 1.1);
    // 길을 따라 구르는 톱니 셋 사이의 두 길
    let along = |z, phase| blade(v(42.0, 0.9, z), v(60.0, 0.9, z), 5.0, phase, 1.1);
    // 가시 이랑에 비스듬히 박힌 큰 톱니. 빈 쪽으로 공을 튼다.
    let great = |x, z: f32| blade(v(x, 0.6, z - 0.7), v(x, 0.6, z + 0.7), 3.0, 0.0, 3.0);
    l.floor_mut().blades.extend([
        sweep(18.0, 4.0, 0.0),
        sweep(24.5, 3.6, 0.35),
        sweep(31.0, 3.2, 0.7),
        blade(v(16.5, 4.9, -6.5), v(29.5, 4.9, -6.5), 6.0, 0.0, 0.8),
        along(-4.8, 0.0),
        along(0.0, 0.5),
        along(4.8, 0.0),
        great(94.0, -2.8),
        great(114.0, 2.8),
        great(134.0, -2.8),
    ]);
    l.add_nest(EnemyKind::Chaser, v(70.0, 0.6, 3.0), Vec3::Z);
    l.bramble([west + 78.0, west + 150.0], DEEP, 0.0);

    // 태엽 건널목: 옆으로, 엇갈려 옆으로, 위아래로 움직이는 발판
    l.mover(v(163.3, 0.2, -3.6), v(163.3, 0.2, 3.6), Vec2::splat(3.8), 6.0, 0.0);
    l.mover(v(168.3, 0.2, 3.6), v(168.3, 0.2, -3.6), Vec2::splat(3.6), 6.0, 0.0);
    l.mover(v(173.3, -0.6, 0.0), v(173.3, 1.4, 0.0), Vec2::splat(3.6), 4.0, 0.0);
    // 씨앗을 키워야 오르는 선반
    l.wall(v(174.0, 7.6, -8.0), v(179.9, 8.1, -5.2), Look::Prop);
    l.seal(v(176.2, 2.9, -4.4), v(178.4, 3.6, -2.2), Element::Water);

    // 공을 끼우면 들려서 멈추는 톱니바퀴
    l.add_nest(EnemyKind::Chaser, v(196.0, 0.6, 3.0), Vec3::Z);
    wall(l, HALL, [214.0, 217.0], [3.0, 12.0], DEEP);
    l.wall(v(214.0, 0.0, 8.0), v(217.0, 3.0, 22.0), Look::Prop);
    let wheel = l.wall(v(214.0, 0.0, -8.0), v(217.0, 3.0, 8.0), Look::Wheel(WHEEL));
    slide(l, WHEEL, wheel, Vec3::Y * 2.6, true);
    l.switch(SwitchKind::Wedge, WHEEL, v(213.2, 0.0, 0.0));

    spiky(l, v(37.0, 0.0, 0.0));
    chaser(l, v(182.0, 0.0, 4.0));
    camps(l, HALL, &[(5.0, 0.0, 3.0), (64.0, 0.0, -4.0), (154.5, 0.0, -4.0), (188.0, 0.0, -4.0)]);
    coins(l, HALL, &[
        (16.5, 4.9, -6.5, 4),
        (21.2, 0.7, -6.9, 3),
        (27.8, 0.7, 1.0, 1),
        (48.0, 0.7, 2.4, 3),
        (92.4, 1.9, 4.4, 3),
        (112.4, 1.9, -4.4, 3),
        (132.4, 1.9, 4.4, 3),
        (163.3, 2.4, 0.0, 1),
        (168.3, 2.4, 0.0, 1),
        (173.3, 2.8, 0.0, 1),
        (174.8, 8.8, -6.7, 3),
        (205.0, 0.9, 0.0, 3),
    ]);
    fruits(l, HALL, &[(35.0, 0.0, -6.0, false), (62.0, 0.0, 5.0, false), (179.0, 8.1, -6.6, true), (156.0, 0.0, 5.0, false), (208.0, 0.0, -6.0, false), (221.0, 0.0, -5.5, true)]);
    // 재우고 타는 차례대로 위아래에 건다.
    for (lesson, x, y) in [(Lesson::Wrap, 74.0, 8.9), (Lesson::Ride, 74.0, 5.9), (Lesson::KickBall, 213.4, 6.4)] {
        sign_to(l, lesson, v(x, y, 0.0), Vec3::X);
    }
    entry(l, HALL, 9.0);
    // 공으로 큰 톱니 사이를 지날 때만 위에서 본다. 어느 화면이든 동쪽이 앞이라 스틱은 그대로다.
    zone(l, HALL, [74.0, 152.5], View::top(Vec3::X));
    zone(l, HALL, [152.5, 180.0], View::follow(Vec3::X));
    zone(l, HALL, [-1.0, 231.0], View::behind(Vec3::X));
    l.lower(v(-0.5, 1.0, 0.0), HEDGE);
}

/// 앞마당과 톱니 현관의 넓은 남쪽. 능력 없이 지나고 큰길과 이어진다. 발판의 순서를 지키려고 다른 방을 다 놓은 뒤에 부른다.
fn wide(l: &mut Level) {
    // 앞마당: 승강기를 타지 않고 태엽 더미를 밟아 테라스로 오른다.
    for (n, (x, z)) in [(31.5, 13.0), (35.5, 16.5), (39.5, 13.5), (43.2, 16.5)].into_iter().enumerate() {
        let top = 1.6 * (n + 1) as f32;
        l.wall(at(YARD, x - 1.9, 0.0, z - 1.9), at(YARD, x + 1.9, top, z + 1.9), Look::Prop);
    }
    coins(l, YARD, &[(31.5, 2.5, 13.0, 1), (35.5, 4.1, 16.5, 1), (39.5, 5.7, 13.5, 1), (52.0, 8.4, 17.0, 5)]);
    let v = |x, y, z| at(HALL, x, y, z);
    // 톱니 현관: 남쪽에도 같은 박자의 톱니와 발판이 있고, 마루 끝을 따라 높은 길이 난다.
    let sweep = |x, seconds, phase| blade(v(x, 0.9, 9.4), v(x, 0.9, 15.4), seconds, phase, 1.1);
    let along = |z, phase| blade(v(42.0, 0.9, z), v(60.0, 0.9, z), 5.0, phase, 1.1);
    let great = |x, z: f32| blade(v(x, 0.6, z - 0.7), v(x, 0.6, z + 0.7), 3.0, 0.0, 3.0);
    l.floor_mut().blades.extend([
        sweep(18.0, 3.2, 0.5),
        sweep(31.0, 3.2, 0.2),
        along(10.6, 0.5),
        along(15.4, 0.0),
        great(94.0, 12.0),
        great(114.0, 17.0),
        great(134.0, 12.0),
    ]);
    for (x, top) in [(14.0, 1.7), (18.5, 3.4), (24.0, 3.4), (29.5, 3.4), (35.0, 1.7)] {
        l.wall(v(x - 2.0, 0.0, 17.6), v(x + 2.0, top, 22.0), Look::Prop);
    }
    l.mover(v(163.3, 0.2, 10.4), v(163.3, 0.2, 17.6), Vec2::splat(3.8), 6.0, 0.5);
    l.mover(v(168.3, 0.2, 17.6), v(168.3, 0.2, 10.4), Vec2::splat(3.6), 6.0, 0.5);
    l.mover(v(173.3, -0.6, 14.0), v(173.3, 1.4, 14.0), Vec2::splat(3.6), 4.0, 0.0);
    coins(l, HALL, &[(17.5, 4.3, 19.8, 2), (23.2, 4.3, 19.8, 2), (28.7, 4.3, 19.8, 2), (48.0, 0.7, 13.0, 3), (163.3, 2.4, 14.0, 1), (168.3, 2.4, 14.0, 1), (186.0, 0.7, 16.0, 5)]);
}

/// 2번 방: 사슬 수직갱. 옆에서 보며 50m를 오른다. 벽차기, 갈고리, 고리에서 벽으로, 고리에서 승강기로.
fn shaft(l: &mut Level) {
    let v = |x, y| at(SHAFT, x, y, 0.0);
    let west = SPANS[SHAFT][0];
    l.chamber(SPANS[SHAFT], NARROW, [HEDGE, HEDGE, 56.0, HEDGE]);
    let block = |l: &mut Level, x, y| wall(l, SHAFT, x, y, NARROW);
    let rough = |l: &mut Level, x: f32, out: f32, high| l.rough(west + x, out, high, NARROW);
    // 거친 면이 벽보다 조금 앞에 오게 벽은 안쪽으로 물린다.
    block(l, [58.2, 60.0], [0.0, 56.0]);
    block(l, [0.0, 3.8], [14.0, 56.0]);
    for (span, y) in [([3.8, 27.0], 14.0), ([36.0, 53.4], 14.0), ([25.0, 46.0], 23.5), ([24.0, 53.4], 41.0), ([11.0, 24.0], 50.0)] {
        deck(l, SHAFT, span, y, NARROW);
    }
    // 첫 갱
    block(l, [52.6, 53.2], [3.0, 13.3]);
    rough(l, 53.4, 1.0, [3.0, 13.3]);
    rough(l, 58.0, -1.0, [0.0, 14.0]);
    l.slab(v(57.5, 7.0), Vec2::new(1.0, 3.0), Look::Prop);
    l.floor_mut().blades.extend([
        blade(v(30.0, 0.9), v(44.0, 0.9), 4.0, 0.0, 0.9),
        blade(v(31.5, 11.5), v(31.5, 18.5), 3.4, 0.0, 0.9),
        blade(v(33.0, 24.4), v(43.0, 24.4), 4.0, 0.0, 0.8),
    ]);
    // 갈고리의 구슬과 첫 고리
    l.switch(SwitchKind::Orb(Skill::Hook), HOOK, v(10.0, 15.4));
    hook(l, v(20.0, 23.5));
    // 고리에서 거친 벽으로
    hook(l, v(55.7, 29.5));
    block(l, [52.6, 53.2], [31.0, 40.3]);
    rough(l, 53.4, 1.0, [31.0, 40.3]);
    rough(l, 58.0, -1.0, [26.0, 41.0]);
    // 고리에서 승강기로
    hammer(l, v(45.0, 49.0), 41.0, 0.0);
    hammer(l, v(37.0, 49.0), 41.0, 0.5);
    hook(l, v(16.0, 45.5));
    l.mover(v(7.0, 42.0), v(7.0, 50.1), Vec2::new(5.0, 6.0), 7.0, 0.0);
    l.net([west + 27.0, west + 36.0], NARROW, 9.0);
    l.net([west + 3.8, west + 24.0], NARROW, 40.5);

    chaser(l, v(16.0, 0.0));
    chaser(l, v(43.0, 14.0));
    camps(l, SHAFT, &[(5.0, 0.0, 2.0), (17.0, 14.0, 2.0), (28.0, 23.5, 2.0), (50.0, 41.0, 2.0), (13.0, 50.0, 2.0)]);
    coins(l, SHAFT, &[(22.0, 0.9, 0.0, 2), (55.7, 5.0, 0.0, 1), (55.7, 10.0, 0.0, 1), (30.7, 18.0, 0.0, 1), (17.0, 20.5, 0.0, 1), (22.0, 25.0, 0.0, 1), (38.0, 26.0, 0.0, 2), (55.7, 35.0, 0.0, 2), (40.0, 41.9, 0.0, 2), (11.0, 46.0, 0.0, 2)]);
    fruits(l, SHAFT, &[(48.0, 0.0, 0.0, false), (6.0, 14.0, 0.0, false), (44.0, 23.5, 0.0, true), (28.0, 41.0, 0.0, false)]);
    sign(l, Lesson::WallKick, at(SHAFT, 48.0, 5.4, -4.2));
    sign(l, Lesson::Hook, at(SHAFT, 11.5, 19.4, -4.2));
    sign(l, Lesson::Launch, at(SHAFT, 29.0, 46.4, -4.2));
    // 톱니와 망치가 한 면에서 움직이는 단면이라 옆에서 본다. 두 갱에서는 낮은 데서 올려다본다.
    let up = View::Side { dir: Vec3::NEG_Z, at: Vec3::ZERO, shot: Shot { up: 2.0, aim: 6.0, lens: 60.0, ..SECTION } };
    l.zone(at(SHAFT, 49.0, -1.0, -30.0), at(SHAFT, 61.0, 14.5, 30.0), up);
    l.zone(at(SHAFT, 52.0, 24.0, -30.0), at(SHAFT, 61.0, 41.5, 30.0), up);
    zone(l, SHAFT, [-1.0, 61.0], View::side(Vec3::NEG_Z, Vec3::ZERO));
    l.floor_mut().reveals.push((SHAFT, View::fixed(v(14.0, 12.0) + Vec3::Z * 52.0, v(30.0, 27.0))));
}

/// 3번 방: 시계판. 한 화면에 선 시계의 숫자를 밟고 양쪽 종을 친 뒤 열두 시에서 만난다.
fn dial(l: &mut Level) {
    let v = |x, y| at(DIAL, x, y, 0.0);
    let west = SPANS[DIAL][0];
    l.chamber(SPANS[DIAL], NARROW, [34.0, 34.0, 34.0, HEDGE]);
    // 가운데에서 잰 숫자의 자리. 왼쪽과 오른쪽이 같다.
    for side in [-1.0, 1.0] {
        for (x, y, wide) in [(7.5, 4.5, 5.0), (12.5, 9.5, 5.0), (20.25, 15.0, 7.5), (6.2, 22.0, 5.0)] {
            l.slab(v(24.0 + side * x, y), Vec2::new(wide, 10.0), Look::Prop);
        }
        hook(l, v(24.0 + side * 12.0, 22.0));
        l.switches.push(bell(FACE, v(24.0 + side * 22.4, 18.2), None));
    }
    l.slab(v(24.0, 27.0), Vec2::new(6.0, 10.0), Look::Prop);
    // 바닥을 쓰는 분침과, 열두 시 밑을 오가는 시침
    l.floor_mut().blades.extend([blade(v(8.0, 0.9), v(40.0, 0.9), 6.0, 0.0, 1.0), blade(v(17.0, 22.9), v(31.0, 22.9), 4.5, 0.0, 0.8)]);
    l.net([west, west + 48.0], NARROW, 13.4);
    l.net([west + 14.0, west + 34.0], NARROW, 18.0);
    chaser(l, v(24.0, 0.0));
    camps(l, DIAL, &[(4.0, 0.0, 3.0), (24.0, 27.0, 3.0)]);
    coins(l, DIAL, &[(23.2, 5.0, 0.0, 2), (11.0, 11.0, 0.0, 1), (36.5, 11.0, 0.0, 1), (12.0, 24.4, 0.0, 1), (36.0, 24.4, 0.0, 1), (23.2, 16.0, 0.0, 2)]);
    fruits(l, DIAL, &[(5.0, 15.0, 3.0, false), (43.0, 15.0, 3.0, false), (43.0, 0.0, 2.0, true)]);
    let view = View::fixed(at(DIAL, 24.0, 19.0, 42.0), at(DIAL, 24.0, 17.2, 0.0));
    zone(l, DIAL, [-1.0, 49.0], view);
    l.floor_mut().shared.push((DIAL, view));
}

/// 4번 방: 추의 방. 추 사이로 높은 길을 걷고, 고리를 이어 구덩이를 넘고, 상자와 바람으로 톱니문을 연다.
/// 큰 시계추가 건너는 틈의 서쪽과 동쪽 끝, 그 방의 끝, 방의 깊이.
pub const GAP: [f32; 2] = [97.0, 131.0];
pub const GREAT: [f32; 2] = [89.0, 139.0];
pub const VAST: [f32; 2] = [-17.0, 17.0];
/// 추에 매단 발판의 반지름과 팔의 길이.
pub const CAR_HALF: f32 = 3.4;
pub const ARM: f32 = 30.0;

/// 틈의 남쪽 양 끝에 매달린 분동의 윗면. 동전이 있다. 두 번 뛰면 21 m를 날므로 가운데로 더 뻗으면 추 없이 건너게 된다.
pub const WEIGHTS: [(f32, f32, f32); 4] = [(99.8, 1.0, 10.0), (101.5, 2.4, 13.5), (129.0, 2.4, 13.5), (129.0, 1.0, 10.0)];

/// 추의 방의 벽과, 좁은 길 끝에 열리는 큰 시계추의 방. 하나가 분동을 밟는 동안 다른 하나가 추를 타고 건너 종을 친다.
fn sway(l: &mut Level) {
    let v = |x, y, z| at(PENDULUM, x, y, z);
    let side = |l: &mut Level, [from, to]: [f32; 2], [north, south]: [f32; 2], high: f32| {
        l.wall(v(from, -2.0, north - 1.0), v(to, high, north), Look::Prop);
        l.wall(v(from, high, north - 1.0), v(to, 60.0, north), Look::Unseen);
        l.wall(v(from, -2.0, south), v(to, HEDGE, south + 1.0), Look::Hedge);
        l.wall(v(from, HEDGE, south), v(to, 60.0, south + 1.0), Look::Unseen);
    };
    let [from, to] = GREAT;
    for x in [-1.0, 198.0] {
        l.wall(v(x, -2.0, OLD[0]), v(x + 1.0, 22.0, OLD[1]), Look::Prop);
        l.wall(v(x, 22.0, OLD[0]), v(x + 1.0, 60.0, OLD[1]), Look::Unseen);
    }
    side(l, [-1.0, from], OLD, 22.0);
    side(l, GREAT, VAST, 34.0);
    side(l, [to, 199.0], OLD, 22.0);
    // 큰 방의 어깨. 남쪽은 화면을 가리지 않게 낮다.
    for x in [from - 1.0, to] {
        l.wall(v(x, -2.0, VAST[0]), v(x + 1.0, 34.0, OLD[0]), Look::Prop);
        l.wall(v(x, 34.0, VAST[0]), v(x + 1.0, 60.0, OLD[0]), Look::Unseen);
        l.wall(v(x, -2.0, OLD[1]), v(x + 1.0, HEDGE, VAST[1]), Look::Hedge);
        l.wall(v(x, HEDGE, OLD[1]), v(x + 1.0, 60.0, VAST[1]), Look::Unseen);
    }
    let west = SPANS[PENDULUM][0];
    l.ground([west + from, west + GAP[0]], VAST);
    l.ground([west + GAP[1], west + to], VAST);
    l.net([west + GAP[0], west + GAP[1]], VAST, -7.0);
    plate(l, SWAY, v(93.0, 0.0, -9.0), None);
    l.switches.push(bell(ACROSS, v(135.0, 3.0, -10.0), None));
    for (x, y, z) in WEIGHTS {
        l.slab(v(x, y, z), Vec2::splat(3.4), Look::Prop);
    }
    coins(l, PENDULUM, &[(100.7, 3.3, 13.5, 2), (128.2, 3.3, 13.5, 2), (129.0, 1.9, 10.0, 1)]);
}

fn pendulum(l: &mut Level) {
    let v = |x, y, z| at(PENDULUM, x, y, z);
    let west = SPANS[PENDULUM][0];
    let wide = Vec2::splat;
    for [from, to] in [[0.0, 69.0], [GREAT[1], 163.0], [168.0, 198.0]] {
        l.ground([west + from, west + to], OLD);
    }
    sway(l);

    // 시계추 탑: 승강기, 쉼터, 톱니가 지키는 비스듬한 승강기, 추가 흔들리는 높은 길
    l.mover(v(10.0, 0.3, 1.0), v(10.0, 7.1, 1.0), wide(3.6), 7.0, 0.0);
    l.wall(v(12.0, 6.3, -5.0), v(15.2, 7.0, 3.0), Look::Prop);
    l.mover(v(17.4, 6.4, 3.4), v(17.4, 12.1, -2.6), wide(3.6), 7.0, 0.5);
    wall(l, PENDULUM, [20.0, 48.0], [0.0, 12.0], OLD);
    deck(l, PENDULUM, [58.0, 65.0], 12.0, OLD);
    let swing = |x, seconds, phase| blade(v(x, 13.0, -6.0), v(x, 13.0, 6.0), seconds, phase, 1.1);
    // 고리를 타고 넘거나, 빠른 발판과 큰 톱니 사이를 뛰어 건너는 구덩이
    for (x, z) in [(72.0, 3.8), (79.0, -3.8), (86.0, 3.8)] {
        l.mover(v(x, 0.2, z), v(x, 0.2, -z), wide(3.6), 4.5, 0.0);
    }
    hook(l, v(75.0, 6.5, 0.0));
    hook(l, v(84.0, 6.5, 0.0));
    let cog = COG_AT;
    l.floor_mut().blades.extend([
        blade(v(17.4, 10.6, -5.0), v(17.4, 10.6, 5.0), 3.5, 0.0, 0.8),
        swing(27.0, 3.5, 0.0),
        swing(34.0, 3.1, 0.3),
        swing(41.0, 2.8, 0.6),
        blade(v(71.0, 0.2, 0.0), v(87.0, 0.2, 0.0), 8.0, 0.0, 1.8),
    ]);

    // 조용한 벽: 동전이 벽을 가리킨다.
    l.hidden_shop(v(143.0, 0.0, -5.8), &[(Ware::Basket, 15), (Ware::Cake, 30), (Ware::Weapon(FAN), 6), (Ware::Weapon(HOPPER), 8)]);

    // 두 사람의 톱니문: 상자가 바람을 일으키고, 새가 난간의 발판으로 문을 내린다.
    l.wall(v(163.9, -2.0, 2.0), v(167.1, 0.0, 5.2), Look::Prop);
    plate(l, WIND, v(165.5, 0.0, 3.6), None);
    l.add_crate(WIND, v(159.5, 0.6, 4.5));
    l.wall(v(163.5, BALCONY - 0.7, -7.0), v(170.0, BALCONY, -3.6), Look::Prop);
    let twin = |group, pos, solo_pos| Switch { kind: SwitchKind::Plate, solo_pos, ..bell(group, pos, None) };
    l.switches.push(twin(COG, v(168.0, BALCONY, -5.3), v(170.5, 0.0, 3.5)));
    // 한 번 다 내려가면 그대로 있으므로 저장해도 갇히지 않는다.
    let block = l.wall(v(cog - 0.5, 0.0, -7.0), v(cog + 0.5, BALCONY, 7.0), Look::Gate(COG));
    let closed = l.blocks[block].center;
    let (from, to) = (west + cog - 0.5, west + cog + 0.5);
    l.gates.push(Gate { group: COG, block, closed, open: closed - Vec3::Y * (BALCONY + 0.2), t: 0.0, latch: true, from, to, lane: 0.0 });
    // 어느 쪽에 혼자 남아도 돌아올 수 있게, 문 동쪽에만 디딤돌을 둔다.
    l.wall(v(174.6, 0.0, -7.0), v(177.2, 4.5, -4.0), Look::Prop);
    l.wall(v(182.0, 0.0, -7.0), v(185.4, PERCH, -3.8), Look::Prop);
    l.switches.push(twin(PAIR, v(183.7, PERCH, -5.4), v(179.0, 0.0, 1.5)));
    plate(l, PAIR, v(184.5, 0.0, 3.6), None);
    // 방 끝의 벽과 문짝
    l.wall(v(188.0, 0.0, -7.0), v(189.0, 22.0, -2.0), Look::Prop);
    l.wall(v(188.0, 4.5, -2.0), v(189.0, 22.0, 2.0), Look::Prop);
    l.wall(v(188.0, 0.0, 2.0), v(189.0, HEDGE, 7.0), Look::Hedge);
    l.wall(v(188.0, 22.0, -7.0), v(189.0, 60.0, 2.0), Look::Unseen);
    l.wall(v(188.0, HEDGE, 2.0), v(189.0, 60.0, 7.0), Look::Unseen);
    l.shut(west + 188.5, PAIR);
    l.floor_mut().winds.extend([
        Wind { pos: v(160.6, 0.0, -3.4), radius: 2.0, height: 13.0, group: Some(WIND), on: false, anyone: false },
        Wind { pos: v(179.0, 0.0, -4.0), radius: 2.0, height: 12.0, group: None, on: true, anyone: false },
    ]);

    chaser(l, v(64.0, 0.0, 2.0));
    chaser(l, v(152.0, 0.0, -2.0));
    chaser(l, v(171.0, 0.0, -2.0));
    spiky(l, v(180.5, 0.0, 0.0));
    camps(l, PENDULUM, &[(5.0, 0.0, -3.0), (22.5, 12.0, -4.0), (67.0, 0.0, -4.0), (91.5, 0.0, 6.0), (136.5, 0.0, 6.0), (155.0, 0.0, -4.0)]);
    coins(l, PENDULUM, &[
        (13.0, 7.7, -3.0, 1),
        (30.5, 12.7, 0.0, 1),
        (37.5, 12.7, 0.0, 1),
        (53.0, 15.0, 0.0, 1),
        (60.0, 12.7, 0.0, 2),
        (74.0, 8.0, 0.0, 2),
        (83.0, 8.0, 0.0, 2),
        // 줄에서 하나만 벽 쪽으로 어긋나 있다.
        (138.2, 0.7, -2.0, 3),
        (143.0, 0.7, -3.4, 1),
        (144.6, 0.7, -2.0, 3),
        (164.6, BALCONY + 0.7, -5.3, 2),
        (183.0, PERCH + 0.7, -5.4, 1),
    ]);
    fruits(l, PENDULUM, &[(13.6, 7.0, -3.5, false), (46.0, 12.0, 5.0, false), (134.0, 0.0, 4.5, true), (172.0, 0.0, 5.0, false), (186.5, 0.0, -5.0, false)]);
    for (lesson, player, x) in [(Lesson::Hook, 0, 75.0), (Lesson::Launch, 1, 75.0), (Lesson::Throw, 0, 162.8), (Lesson::Glide, 1, 162.8)] {
        l.signs.push(Sign { lesson, player, pos: v(x, 7.0, player as f32 * 5.4 - 2.7), across: Vec3::Z });
    }
    // 끝의 문을 지날 때 벽과 문틀이 화면을 메우지 않게 한다.
    l.lower(v(188.5, 2.0, -4.0), 5.2);
    l.lower(v(188.5, 12.0, 0.0), 5.2);
    entry(l, PENDULUM, 7.0);
    // 승강기 탑은 올려다보고, 구덩이는 물러나 발판이 다 보이게 한다. 나머지는 바로 뒤에서 간다.
    l.zone(v(-1.0, -20.0, -30.0), v(19.0, 11.0, 30.0), east(Shot { back: 7.5, up: 3.0, aim: 3.0, ..CLIMB }));
    // 상자를 옮기는 사람은 뒤에서, 바람을 탄 새는 내릴 난간이 보이게 위에서 본다. 북쪽 벽이 화면의 왼쪽을 가리지 않게 남쪽으로 비켜선다.
    let aside = Way::Line(Vec3::new(1.0, 0.0, -0.4).normalize());
    l.zone(v(155.0, 6.0, -30.0), v(187.0, 60.0, 30.0), View::Chase { way: aside, shot: TILTED });
    l.zone(v(65.0, -20.0, -30.0), v(90.0, 60.0, 30.0), east(Shot { up: 7.0, ..FOLLOW }));
    // 큰 추의 방은 높고 멀리서 건너편과 팔이 다 보이게 한다.
    // 구덩이의 마지막 고리가 화면을 가리지 않게, 틈의 끝에 설 때까지는 바짝 붙는다.
    zone(l, PENDULUM, [90.0, 95.0], east(Shot { back: 5.0, up: 4.5, ahead: 5.0, aim: 2.5, lens: 66.0, ..FOLLOW }));
    zone(l, PENDULUM, [95.0, 138.0], east(Shot { back: 10.0, up: 7.5, ahead: 5.0, aim: 3.0, lens: 66.0, ..FOLLOW }));
    zone(l, PENDULUM, [-1.0, 199.0], View::behind(Vec3::X));
    l.lower(v(-0.5, 1.0, 0.0), HEDGE);
}

/// 큰 추에 매단 발판. 자동 입력이 순서로 찾으므로 다른 발판 뒤에 놓는다.
fn car(l: &mut Level) {
    let middle = (GAP[0] + GAP[1]) / 2.0;
    // 크게 흔들리면 끝이 양쪽 바닥에 닿을 듯하고 윗면이 바닥과 나란하다.
    let lean = (((GAP[1] - GAP[0]) / 2.0 - CAR_HALF - 0.4) / ARM).asin();
    let rise = ARM * lean.cos();
    let foot = at(PENDULUM, middle, rise - ARM, 0.0);
    l.mover(foot, foot, Vec2::splat(CAR_HALF * 2.0), 8.0, 0.0);
    let m = l.floor_mut().movers.last_mut().expect("방금 넣었다");
    m.arm = Some(Arm { pivot: m.from + Vec3::Y * ARM, long: ARM, groups: [SWAY, ACROSS], lean: lean * 0.3, leans: [lean * 0.3, lean] });
}

/// 5번 방: 거대한 오르골. 통을 감고 오르는 동안 화면도 통을 돈다. 꼭대기에서 곡의 차례대로 음을 친다.
fn orgel(l: &mut Level) {
    let v = |x, y, z| at(ORGEL, x, y, z);
    let west = SPANS[ORGEL][0];
    let (half, high) = DRUM;
    let deep = [-20.0, 20.0];
    l.chamber(SPANS[ORGEL], deep, [HEDGE; 4]);
    l.wall(v(20.0 - half, 0.0, -half), v(20.0 + half, high, half), Look::Prop);
    let side = |n: usize| Quat::from_rotation_y((n / 3) as f32 * FRAC_PI_2);
    for n in 0..15 {
        let top = tooth(n);
        // 통에서 바깥쪽을 보는 방향과, 그쪽으로 본 폭
        let out = side(n) * Vec3::Z;
        let wide = if n % 3 == 0 { Vec2::splat(6.0) } else if out.z.abs() > 0.5 { Vec2::new(5.0, 6.0) } else { Vec2::new(6.0, 5.0) };
        match n {
            // 빗살은 통 속으로 들어갔다 나온다. 다 들어가도 발 디딜 만큼은 남는다.
            4 | 5 => l.mover(top, top - out * 4.0, wide, 4.0, if n == 4 { 0.0 } else { 0.5 }),
            13 | 14 => l.mover(top, top - out * 4.0, wide, 3.0, if n == 13 { 0.0 } else { 0.5 }),
            10 => l.mover(top - Vec3::Y * 2.4, top + Vec3::Y * 2.4, wide, 5.0, 0.0),
            _ => _ = l.slab(top, wide, Look::Prop),
        }
    }
    // 북쪽에는 빗살 대신 망치가 음을 친다.
    for (n, turn) in [(7, 0.0), (8, 0.5)] {
        hammer(l, tooth(n) + Vec3::Y * 9.0, tooth(n).y, turn);
    }
    // 귀퉁이를 지나는 작은 톱니
    let corner = tooth(3) + Vec3::Y * 0.9;
    l.floor_mut().blades.push(blade(corner + Vec3::new(-2.0, 0.0, 3.5), corner + Vec3::new(2.0, 0.0, 3.5), 3.0, 0.0, 0.7));
    for top in [9.5, 20.0, 30.5] {
        l.net([west, west + 40.0], deep, top);
    }
    // 꼭대기의 음 셋. 판에 적힌 차례로 친다.
    for (order, x) in [(1, 14.5), (2, 17.5), (0, 20.5)] {
        l.switches.push(Switch { order: Some(order), ..bell(SONG, v(x, high + 1.4, -6.0), None) });
    }
    l.boards.push(Board { group: SONG, pos: v(17.5, high + 5.6, -6.4), across: Vec3::X });

    chaser(l, v(33.0, 0.0, 0.0));
    camps(l, ORGEL, &[(5.0, 0.0, 12.0), (30.5, 17.5, -10.0), (9.5, 25.0, -10.0), (15.5, high, 3.0)]);
    coins(l, ORGEL, &[(4.0, 0.9, -16.0, 3), (32.0, 0.9, -16.0, 3)]);
    let floor = l.floor_mut();
    floor.coins.extend([1, 2, 4, 5, 7, 8, 11, 13, 14].map(|n| tooth(n) + Vec3::Y * 1.0));
    fruits(l, ORGEL, &[(33.0, 0.0, 16.0, true), (25.0, high, 4.0, false)]);
    l.add_fruit(tooth(6) + Vec3::new(1.5, 0.8, 0.0), false);
    l.add_fruit(tooth(12) + Vec3::new(-1.5, 0.8, 0.0), false);
    // 통을 바라보며 함께 돈다. 꼭대기에 오르면 북쪽을 본다.
    l.zone(v(12.9, high, -7.1), v(27.1, 60.0, 7.1), View::follow(Vec3::NEG_Z));
    zone(l, ORGEL, [-1.0, 41.0], View::Chase { way: Way::Round { axis: v(20.0, 0.0, 0.0), turn: 0.0 }, shot: Shot { back: 16.0, up: 7.0, ..ORBIT } });
    l.floor_mut().reveals.push((ORGEL, View::fixed(v(-14.0, 8.0, 46.0), v(18.0, 21.0, 0.0))));
}

/// 6번 방: 조립 벨트. 공장을 잘라 놓은 듯 옆에서 보며 동쪽, 서쪽, 다시 동쪽으로 달린다. 망치 밑, 달려오는 톱니, 고리 사슬.
fn belt(l: &mut Level) {
    let v = |x, y| at(BELT, x, y, 0.0);
    let west = SPANS[BELT][0];
    for [from, to] in [[0.0, 34.0], [42.0, 70.0], [90.0, 120.0]] {
        l.ground([west + from, west + to], NARROW);
    }
    l.fence(SPANS[BELT], NARROW, [HEDGE, HEDGE, 44.0, HEDGE]);
    let block = |l: &mut Level, x, y| wall(l, BELT, x, y, NARROW);
    block(l, [0.0, 3.8], [13.0, 40.0]);
    block(l, [118.2, 120.0], [0.0, 40.0]);
    // 1층: 망치 밑으로 달린다.
    for (n, x) in [16.0, 22.0, 28.0, 50.0, 56.0, 62.0, 97.0, 103.0].into_iter().enumerate() {
        hammer(l, v(x, 11.5), 0.0, n as f32 * 0.33 % 1.0);
    }
    l.mover(v(74.5, 0.0), v(85.5, 0.0), Vec2::new(5.0, 6.0), 6.0, 0.0);
    l.mover(v(115.6, 0.3), v(115.6, 13.1), Vec2::new(4.6, 6.0), 8.0, 0.0);
    // 2층: 톱니가 거슬러 달려온다.
    for span in [[88.0, 113.2], [44.0, 72.0], [3.8, 36.0]] {
        deck(l, BELT, span, 13.0, NARROW);
    }
    l.mover(v(83.5, 13.0), v(76.5, 13.0), Vec2::new(5.0, 6.0), 5.0, 0.0);
    l.floor_mut().blades.extend([
        blade(v(92.0, 13.9), v(106.0, 13.9), 4.0, 0.0, 0.9),
        blade(v(46.0, 13.9), v(57.0, 13.9), 3.4, 0.0, 0.9),
        blade(v(61.0, 13.9), v(70.0, 13.9), 3.4, 0.5, 0.9),
        blade(v(14.0, 13.9), v(26.0, 13.9), 3.6, 0.0, 0.9),
    ]);
    // 서쪽 끝의 갱
    block(l, [8.8, 9.4], [16.0, 25.3]);
    l.rough(west + 4.0, 1.0, [13.0, 26.0], NARROW);
    l.rough(west + 8.6, -1.0, [16.0, 25.3], NARROW);
    l.slab(v(4.5, 19.0), Vec2::new(1.0, 3.0), Look::Prop);
    // 3층: 고리 사슬과 마지막 망치
    for span in [[8.6, 30.0], [66.0, 84.0], [92.0, 118.2]] {
        deck(l, BELT, span, 26.0, NARROW);
    }
    // 2층에서 바로 걸고 오르지 못하게, 3층의 서쪽에 다다라야 켜진다.
    l.switch(SwitchKind::Touch, RINGS, v(22.0, 27.0));
    l.hooks.extend([41.0, 54.0].map(|x| Hook { pos: v(x, 32.0), group: Some(RINGS) }));
    for (x, turn) in [(72.0, 0.0), (78.0, 0.4), (98.0, 0.2), (104.0, 0.6)] {
        hammer(l, v(x, 38.0), 26.0, turn);
    }
    l.floor_mut().blades.push(blade(v(88.0, 23.0), v(88.0, 31.0), 3.2, 0.0, 0.9));
    for (span, top) in [([72.0, 88.0], 8.0), ([36.0, 44.0], 8.0), ([30.0, 66.0], 20.0), ([84.0, 92.0], 20.0)] {
        l.net([west + span[0], west + span[1]], NARROW, top);
    }

    chaser(l, v(45.5, 0.0));
    chaser(l, v(31.0, 13.0));
    chaser(l, v(20.0, 26.0));
    spiky(l, v(110.0, 0.0));
    camps(l, BELT, &[(5.0, 0.0, 2.0), (66.0, 0.0, 2.0), (110.0, 13.0, 2.0), (33.0, 13.0, 2.0), (12.0, 26.0, 2.0), (69.0, 26.0, 2.0)]);
    coins(l, BELT, &[(18.0, 0.9, 0.0, 1), (24.0, 0.9, 0.0, 1), (37.2, 3.0, 0.0, 2), (52.0, 0.9, 0.0, 1), (58.0, 0.9, 0.0, 1), (79.2, 2.6, 0.0, 2), (98.4, 16.0, 0.0, 2), (79.2, 15.5, 0.0, 2), (50.0, 16.0, 0.0, 2), (6.3, 20.0, 0.0, 1), (6.3, 23.0, 0.0, 1), (46.8, 33.0, 0.0, 2), (74.2, 26.9, 0.0, 2), (100.2, 26.9, 0.0, 2)]);
    fruits(l, BELT, &[(68.0, 0.0, 0.0, false), (108.0, 13.0, 0.0, false), (11.0, 13.0, 0.0, false), (24.0, 26.0, 0.0, false), (109.0, 26.0, 0.0, true)]);
    // 망치와 톱니가 한 면에서 움직이는 단면이라 옆에서 본다. 고리 사슬만 뒤에서 따라 날아간다.
    l.zone(at(BELT, 20.5, 24.5, -30.0), at(BELT, 69.0, 60.0, 30.0), View::behind(Vec3::X));
    // 위아래로 나눈 화면은 낮아서, 서쪽 끝의 갱에서는 물러나야 오를 벽이 보인다.
    l.zone(at(BELT, -1.0, 12.5, -30.0), at(BELT, 9.4, 25.5, 30.0), View::Side { dir: Vec3::NEG_Z, at: Vec3::ZERO, shot: Shot { back: 21.0, aim: 4.0, ..SECTION } });
    zone(l, BELT, [-1.0, 121.0], View::side(Vec3::NEG_Z, Vec3::ZERO));
    let floor = l.floor_mut();
    floor.stacked.push(BELT);
    floor.reveals.push((BELT, View::fixed(at(BELT, -14.0, 34.0, 44.0), at(BELT, 40.0, 13.0, 0.0))));
}

/// 7번 방: 종탑과 강하. 올려다보며 48m를 오르고, 큰 종을 친 뒤 추 사이로 200m를 달려 내려온다.
fn belfry(l: &mut Level) {
    let v = |x, y, z| at(BELFRY, x, y, z);
    let west = SPANS[BELFRY][0];
    l.ground([west, west + 30.0], BROAD);
    l.ground([west + 264.0, west + 296.0], BROAD);
    l.fence(SPANS[BELFRY], BROAD, [HEDGE; 4]);
    // 종탑의 뒷벽과 옆벽
    l.wall(v(0.0, 0.0, -15.0), v(30.0, 54.0, -8.0), Look::Prop);
    l.wall(v(-0.6, 0.0, -8.0), v(0.0, 54.0, 3.0), Look::Prop);
    let step = |l: &mut Level, x, y, z, wide| _ = l.slab(v(x, y, z), wide, Look::Prop);
    step(l, 9.0, 4.5, -3.0, Vec2::splat(6.0));
    step(l, 17.0, 9.0, -3.0, Vec2::splat(6.0));
    l.mover(v(24.5, 9.0, -2.0), v(24.5, 20.0, -2.0), Vec2::splat(4.4), 7.0, 0.0);
    step(l, 16.0, 20.0, -2.0, Vec2::splat(8.0));
    hook(l, v(8.0, 28.2, -2.0));
    step(l, 3.0, 28.0, -2.0, Vec2::new(6.0, 9.0));
    step(l, 11.5, 32.5, -3.0, Vec2::splat(6.0));
    step(l, 19.5, 37.0, -2.0, Vec2::splat(6.0));
    l.mover(v(26.8, 37.0, -2.0), v(26.8, 48.0, -2.0), Vec2::splat(4.4), 7.0, 0.0);
    deck(l, BELFRY, [30.0, 46.0], 48.0, BROAD);
    l.switches.push(bell(TOLL, v(38.0, 50.6, -5.0), None));
    l.net([west, west + 30.0], TOWER, 15.0);
    l.net([west, west + 30.0], TOWER, 24.0);
    l.net([west, west + 30.0], TOWER, 33.0);
    l.net([west + 22.0, west + 30.0], TOWER, 41.0);
    // 탑 안은 좁게 둔다. 그물이 화면 앞까지 나오지 않는다.
    l.wall(v(0.0, 0.0, TOWER[1]), v(30.0, HEDGE, TOWER[1] + 1.0), Look::Hedge);
    l.wall(v(0.0, HEDGE, TOWER[1]), v(30.0, 60.0, TOWER[1] + 1.0), Look::Unseen);

    // 강하: 비탈 넷과 그 사이의 틈 셋
    for [a, b, c] in SLOPES {
        for (from, to) in [(a, b), (b, c)] {
            if from.0 < to.0 {
                ramp(l, v(from.0, from.1, 0.0), v(to.0, to.1, 0.0));
            }
        }
    }
    for pair in SLOPES.windows(2) {
        let ((from, y), (to, _)) = (pair[0][2], pair[1][0]);
        l.net([west + from, west + to], BROAD, y - 6.0);
    }
    let down = |x: f32| SLOPES.iter().find(|s| x < s[1].0).map_or(0.0, |s| s[0].1 - (x - s[0].0) * 12.0 / 44.0);
    let swing = |x: f32, seconds: f32, phase| blade(v(x, down(x) + 1.3, -11.0), v(x, down(x) + 1.3, 11.0), seconds * 1.5, phase, 1.4);
    l.floor_mut().blades.extend([
        blade(v(15.6, 35.6, -6.5), v(15.6, 35.6, 3.0), 3.2, 0.0, 1.0),
        swing(126.0, 4.5, 0.0),
        swing(176.0, 4.0, 0.2),
        swing(194.0, 4.0, 0.7),
        swing(230.0, 3.6, 0.0),
        swing(242.0, 3.6, 0.33),
        swing(254.0, 3.6, 0.66),
    ]);

    chaser(l, v(14.0, 0.0, 3.0));
    chaser(l, v(94.0, 36.0, 0.0));
    chaser(l, v(152.0, 24.0, 2.0));
    spiky(l, v(210.0, 12.0, 0.0));
    camps(l, BELFRY, &[(4.0, 0.0, 4.0), (17.5, 20.0, 0.0), (33.0, 48.0, 4.0), (95.0, 36.0, -5.0), (211.0, 12.0, -5.0), (284.0, 0.0, 4.0)]);
    coins(l, BELFRY, &[(16.2, 10.0, -3.0, 2), (11.5, 27.0, -2.0, 1), (10.7, 33.5, -3.0, 2), (34.0, 49.0, 0.0, 3)]);
    let line = |l: &mut Level, from: f32, z: f32| {
        let spots = (0..4).map(|n| from + n as f32 * 3.0).map(|x| v(x, down(x) + 0.9, z));
        l.floor_mut().coins.extend(spots);
    };
    for (x, z) in [(56.0, -4.0), (72.0, 4.0), (110.0, -4.0), (132.0, 4.0), (180.0, 0.0), (233.0, 0.0), (64.0, 12.0), (118.0, -12.0), (184.0, 12.0), (246.0, -12.0)] {
        line(l, x, z);
    }
    fruits(l, BELFRY, &[(23.0, 0.0, 5.0, false), (18.0, 20.0, -4.0, false), (43.0, 48.0, 5.5, true), (153.0, 24.0, -5.5, false), (272.0, 0.0, -5.5, true), (280.0, 0.0, 5.5, false)]);
    // 종탑은 낮은 데서 올려다보고, 종 옆에서는 물러나 내려갈 비탈을 다 보여 준다. 달릴 때는 넓은 렌즈로 바짝 따라간다.
    l.zone(v(-1.0, -20.0, -16.0), v(33.5, 60.0, 16.0), View::Chase { way: Way::Line(Vec3::NEG_Z), shot: Shot { back: 17.0, up: 4.0, ahead: 0.0, aim: 4.5, lens: 60.0, solid: false } });
    zone(l, BELFRY, [33.5, 42.0], View::far(Vec3::X, 15.0, 9.0, -1.0));
    zone(l, BELFRY, [42.0, 264.0], east(Shot { back: 8.5, lens: 72.0, ..BEHIND }));
    zone(l, BELFRY, [264.0, 297.0], View::behind(Vec3::X));
    l.floor_mut().reveals.push((BELFRY, View::fixed(v(12.0, 4.0, 44.0), v(20.0, 27.0, 0.0))));
}

/// 윗면이 `from`에서 `to`로 이어지는, 방의 남북을 채우는 비탈.
fn ramp(l: &mut Level, from: Vec3, to: Vec3) {
    let way = to - from;
    let tilt = Quat::from_rotation_z(way.y.atan2(way.x));
    l.blocks.push(Block {
        center: from.midpoint(to) - tilt * Vec3::Y,
        half: Vec3::new(BROAD[1], 1.0, way.length() / 2.0),
        rot: tilt * Quat::from_rotation_y(-FRAC_PI_2),
        look: Look::Slope,
    });
}
