//! 태엽 탑의 배치. 앞마당에서 종탑까지 방 여덟과 째깍의 무대. 자리는 방마다 서쪽 끝에서 잰다.

use std::f32::consts::FRAC_PI_2;

use glam::{Quat, Vec2, Vec3};

use super::{belfry, court, dial, echo, face, nave, sway, tune, well};
use crate::camera::{FOLLOW, Shot, View, Way};
use crate::castle::{Blade, Drop, HEDGE, Place};
use crate::level::{Block, EnemyKind, Hook, Lesson, Level, Look, SwitchKind};
use crate::rooms::{sign_to, slide};
use crate::rpg::{Element, Skill};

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

pub(super) const NARROW: [f32; 2] = [-5.0, 5.0];
/// 앞마당과 톱니 현관은 남쪽으로 더 넓고, 종탑의 비탈은 양쪽으로 넓다.
pub const DEEP: [f32; 2] = [-8.0, 22.0];
pub const BROAD: [f32; 2] = [-15.0, 15.0];

// 스위치의 번호. 같은 색으로 그린다.
pub const FRONT: usize = 0;
pub const WHEEL: usize = 1;
pub const FACE: usize = 2;
pub const SONG: usize = 5;
pub const TOLL: usize = 6;
const POUND: usize = 10;
/// 되풀이되는 방의 세 저울이 울리는 정각.
pub const HOUR: usize = 12;
pub(super) const HOOK: usize = 11;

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

pub(crate) fn level() -> Level {
    let mut l = Level::rooms(Place::Clock, &SPANS, EXIT);
    yard(&mut l);
    hall(&mut l);
    well::build(&mut l);
    dial::build(&mut l);
    sway::build(&mut l);
    tune::build(&mut l);
    echo::build(&mut l);
    belfry::build(&mut l);
    sway::car(&mut l);
    curve(&mut l);
    face::build(&mut l, SPANS[STAGE][0]);
    // 방마다 나가는 문과 다음 방의 들어서는 자리. 뒤는 열리는 데 필요한 것이다.
    let ways = [
        (at(YARD, 67.5, court::TERRACE, 0.0), Vec3::NEG_X, at(HALL, 2.5, 0.0, 0.0), Vec3::X, None, Some(FRONT)),
        (at(HALL, 227.0, 0.0, 0.0), Vec3::NEG_X, at(SHAFT, 2.5, 0.0, 0.0), Vec3::X, None, Some(WHEEL)),
        (at(SHAFT, 8.0, well::TOP, 0.0), Vec3::X, at(DIAL, 2.5, 0.0, 0.0), Vec3::X, Some(Skill::Hook), Some(well::CHIME)),
        (at(DIAL, 24.0, dial::NOON, -3.4), Vec3::Z, at(PENDULUM, 2.5, 0.0, 0.0), Vec3::X, None, Some(FACE)),
        (at(PENDULUM, 195.5, 0.0, 0.0), Vec3::NEG_X, at(ORGEL, 2.5, tune::RIM.1, 0.0), Vec3::X, None, None),
        (at(ORGEL, 20.0, tune::DRUM.1, -4.6), Vec3::Z, at(BELT, 2.5, 0.0, 0.0), Vec3::X, None, Some(SONG)),
        (at(BELT, 115.0, echo::HIGH, 0.0), Vec3::NEG_X, at(BELFRY, 2.5, 0.0, 0.0), Vec3::X, None, Some(HOUR)),
        (at(BELFRY, 292.5, 0.0, 0.0), Vec3::NEG_X, at(STAGE, 4.0, 0.0, 4.5), Vec3::NEG_Z, None, Some(TOLL)),
    ];
    for (from, back, to, out, skill, group) in ways {
        l.passage([(from, back), (to, out)], skill, group);
    }
    l
}

pub(super) fn blade(from: Vec3, to: Vec3, seconds: f32, phase: f32, radius: f32) -> Blade {
    Blade { from, to, period: (seconds * 60.0) as u32, phase, radius, lamp: None, frost: Default::default() }
}

/// 천장에서 되풀이해 떨어지는 망치. `turn`은 한 바퀴 가운데 늦게 시작하는 비율이다.
pub(super) fn hammer(l: &mut Level, top: Vec3, floor: f32, turn: f32) {
    let period = 200;
    l.floor_mut().drops.push(Drop { top, floor, period, late: (period as f32 * turn) as u32, lamp: false, when: None, on: true, frost: Default::default() });
}

pub(super) fn hook(l: &mut Level, pos: Vec3) {
    l.hooks.push(Hook { pos, group: None });
}

/// 서쪽 끝에서 동쪽으로 늘어놓은 동전.
pub(super) fn coins(l: &mut Level, room: usize, rows: &[(f32, f32, f32, u32)]) {
    let row = |&(x, y, z, count): &(f32, f32, f32, u32)| (0..count).map(move |n| at(room, x + n as f32 * 1.6, y, z));
    l.floor_mut().coins.extend(rows.iter().flat_map(row));
}

pub(super) fn fruits(l: &mut Level, room: usize, spots: &[(f32, f32, f32, bool)]) {
    spots.iter().for_each(|&(x, y, z, big)| l.add_fruit(at(room, x, y + 0.8, z), big));
}

pub(super) fn camps(l: &mut Level, room: usize, spots: &[(f32, f32, f32)]) {
    l.floor_mut().camps.extend(spots.iter().map(|&(x, y, z)| at(room, x, y, z)));
}

pub(super) fn chaser(l: &mut Level, foot: Vec3) {
    l.add_enemy(EnemyKind::Chaser, foot + Vec3::Y * 0.6, Vec3::Z);
}

pub(super) fn spiky(l: &mut Level, foot: Vec3) {
    l.add_enemy(EnemyKind::Spiky, foot + Vec3::Y * 0.6, Vec3::Z);
}

/// 방의 처음부터 끝까지 한 화면으로 보는 구역.
pub(super) fn zone(l: &mut Level, room: usize, [west, east]: [f32; 2], view: View) {
    l.zone(at(room, west, -20.0, -30.0), at(room, east, 60.0, 30.0), view);
}

/// 동쪽으로 가는 사람의 뒤에서, 거리와 렌즈만 바꾼 화면.
pub(super) fn east(shot: Shot) -> View {
    View::Chase { way: Way::Line(Vec3::X), shot }
}

/// 방에 막 들어선 사람은 문을 등지고 있어, 뒤에서 보면 문에 가린다. 문을 벗어날 때까지는 비스듬히 옆에서 본다.
pub(super) fn entry(l: &mut Level, room: usize, east: f32) {
    zone(l, room, [-1.0, east], View::follow(Vec3::new(0.26, 0.0, -0.966).normalize()));
}

/// 방의 남북을 다 채우는 단. 윗면이 `y`다.
pub(super) fn deck(l: &mut Level, room: usize, [west, east]: [f32; 2], y: f32, deep: [f32; 2]) {
    l.slab(at(room, (west + east) / 2.0, y, 0.0), Vec2::new(east - west, deep[1] - deep[0]), Look::Prop);
}

/// 남북을 다 채우는 벽.
pub(super) fn wall(l: &mut Level, room: usize, [west, east]: [f32; 2], [low, high]: [f32; 2], deep: [f32; 2]) {
    l.wall(at(room, west, low, deep[0]), at(room, east, high, deep[1]), Look::Prop);
}

/// 방 안에 새로 두른 남쪽 벽이 지나는 점들. 이웃한 두 점을 반지름 `BEND`의 활이 남쪽으로 부풀며 잇고, `false`면 곧게 잇는다. 그림은 `bays`로 나눠 세운다.
pub const BEND: f32 = 22.0;
pub const ARCS: [(usize, bool, &[[f32; 2]]); 6] = [
    (YARD, false, &[[0.0, 8.0], [14.5, 8.0]]),
    (YARD, true, &[[14.5, 8.0], [55.5, 8.0]]),
    (YARD, false, &[[55.5, 8.0], [70.0, 8.0]]),
    (HALL, true, &[[58.0, 22.0], [78.0, 12.0], [102.0, 12.0], [126.0, 12.0], [150.0, 12.0], [186.6, 12.0], [214.0, 8.0]]),
    (HALL, false, &[[214.0, 8.0], [230.0, 8.0]]),
    (PENDULUM, true, &[[140.5, 7.0], [169.0, 7.0], [197.5, 7.0]]),
];

/// 공이 구르는 골의 북쪽 단: 처음과 끝의 x, 앞의 z, 높이. 남쪽은 굽은 벽에서 나온 깊이와 높이다.
pub const GALLERY: [f32; 4] = [189.0, 212.0, -4.8, 2.4];
pub const TIERS: [(f32, f32); 2] = [(4.4, 1.1), (2.2, 2.2)];

/// 굽은 벽의 한 칸: 안쪽 면 가운데의 바닥 자리, +z를 방 안쪽으로 돌리는 각도, 너비, 활의 끝에서 센 차례.
pub fn bays() -> impl Iterator<Item = (Vec3, f32, f32, usize)> {
    ARCS.iter().flat_map(|&(room, bent, points)| points.windows(2).map(move |p| (room, bent, p[0], p[1]))).flat_map(|(room, bent, a, b)| {
        let [a, b] = [a, b].map(|[x, z]| at(room, x, 0.0, z));
        let (half, along) = (a.distance(b) / 2.0, (b - a).normalize());
        let mid = a.midpoint(b) + along.cross(Vec3::Y) * -(BEND * BEND - half * half).sqrt();
        let [from, to] = [a, b].map(|p| (p.z - mid.z).atan2(p.x - mid.x));
        let count = (if bent { (from - to) * BEND } else { half * 2.0 } / 3.84).round() as usize;
        let wide = (from - to) / count as f32;
        (0..count).map(move |n| {
            if !bent {
                return (a.lerp(b, (n as f32 + 0.5) / count as f32), std::f32::consts::PI, half * 2.0 / count as f32, n);
            }
            let turn = from - wide * (n as f32 + 0.5);
            let out = Vec3::new(turn.cos(), 0.0, turn.sin());
            (mid + out * BEND, (-out.x).atan2(-out.z), 2.0 * BEND * (wide / 2.0).tan(), n)
        })
    })
}

/// 굽은 벽은 카메라를 막지 않는다. 안에서 보이는 면만 그린다.
fn curve(l: &mut Level) {
    for (foot, turn, wide, _) in bays() {
        let rot = Quat::from_rotation_y(turn);
        l.blocks.push(Block { center: foot - rot * Vec3::Z * 0.6 + Vec3::Y * 29.0, half: Vec3::new(wide / 2.0 + 0.05, 31.0, 0.6), rot, look: Look::Unseen });
    }
}

/// 0번 방: 앞마당. 접히는 계단으로 테라스에 올라 문의 종을 울린다.
fn yard(l: &mut Level) {
    let v = |x, y, z| at(YARD, x, y, z);
    // 굽은 벽 너머에는 바닥도 두지 않는다. 문간의 천장을 받치는 벽이 그리로 내려온다.
    for (from, to, south) in [(0.0, 14.3, 8.0), (14.3, 55.7, DEEP[1]), (55.7, 70.0, 8.0)] {
        l.ground([SPANS[YARD][0] + from, SPANS[YARD][0] + to], [DEEP[0], south]);
    }
    l.fence(SPANS[YARD], DEEP, [HEDGE, 24.0, 12.0, HEDGE]);
    wall(l, YARD, [47.0, 55.7], [0.0, court::TERRACE], DEEP);
    wall(l, YARD, [55.7, 70.0], [0.0, court::TERRACE], [DEEP[0], 8.0]);
    court::build(l);
    // 계단을 타지 않고 태엽 더미를 밟아 테라스로 오른다. 종은 그래도 두 태엽이 울린다.
    for (n, (x, z)) in [(31.5, 13.0), (35.5, 16.5), (39.5, 13.5), (43.6, 16.5)].into_iter().enumerate() {
        let top = 1.6 * (n + 1) as f32;
        l.wall(v(x - 1.9, 0.0, z - 1.9), v(x + 1.9, top, z + 1.9), Look::Prop);
    }
    chaser(l, v(25.0, 0.0, 8.0));
    // 테라스에서는 둘이 멈춰 서서 종을 울리므로 적을 두지 않는다.
    spiky(l, v(41.0, 0.0, 13.0));
    camps(l, YARD, &[(4.0, 0.0, 3.0), (33.4, court::LANDING, -2.4), (50.0, 7.5, -4.0)]);
    coins(l, YARD, &[(12.0, 0.9, 0.0, 1), (22.0, 4.6, -2.4, 4), (33.0, 4.6, 0.8, 2), (38.4, 8.4, -2.4, 4), (56.0, 8.4, 4.0, 3)]);
    coins(l, YARD, &[(31.5, 2.5, 13.0, 1), (35.5, 4.1, 16.5, 1), (39.5, 5.7, 13.5, 1), (49.0, 8.4, 13.0, 2)]);
    fruits(l, YARD, &[(28.0, 0.0, 16.0, false), (64.0, 7.5, 5.5, false)]);
    zone(l, YARD, [-1.0, 71.0], View::behind(Vec3::X));
}

/// 1번 방: 톱니 현관. 맞물린 두 큰 톱니를 건너, 큰 톱니 사이를 공으로, 구덩이를 도는 발판, 톱니바퀴에 공 끼우기.
fn hall(l: &mut Level) {
    let v = |x, y, z| at(HALL, x, y, z);
    let west = SPANS[HALL][0];
    // 톱니벽 너머의 현관은 남쪽 벽까지만 깊다. 거기서는 눈이 벽 너머에 선다.
    for (from, to, south) in [(0.0, nave::SHORES[0], DEEP[1]), (nave::SHORES[1], 160.0, DEEP[1]), (176.5, 214.0, DEEP[1]), (214.0, 230.0, 8.0)] {
        l.ground([west + from, west + to], [DEEP[0], south]);
    }
    l.fence(SPANS[HALL], DEEP, [12.0, 12.0, 12.0, HEDGE]);
    l.switch(SwitchKind::Orb(Skill::Pound), POUND, v(5.6, 1.4, 4.4));
    nave::build(l);

    // 바람의 대롱으로 여는 벽감
    l.wall(v(58.0, 3.6, -8.0), v(67.0, 4.2, -5.0), Look::Prop);
    for x in [59.0, 66.0] {
        l.wall(v(x - 0.4, 0.0, -8.0), v(x + 0.4, 3.6, -5.0), Look::Prop);
    }
    l.seal(v(59.4, 0.0, -5.7), v(65.6, 3.6, -5.1), Element::Wind);
    // 가시 이랑에 비스듬히 박힌 큰 톱니. 빈 쪽으로 공을 튼다.
    let great = |x, z: f32| blade(v(x, 0.6, z - 0.7), v(x, 0.6, z + 0.7), 3.0, 0.0, 3.0);
    l.floor_mut().blades.extend([great(94.0, -2.8), great(114.0, 2.8), great(134.0, -2.8), great(90.0, 12.0), great(138.0, 12.0), great(204.0, -1.6)]);
    l.add_nest(EnemyKind::Chaser, v(70.0, 0.6, 3.0), Vec3::Z);
    l.bramble([west + 78.0, west + 150.0], DEEP, 0.0);

    // 씨앗을 키워야 오르는 선반
    l.wall(v(174.0, 7.6, -8.0), v(179.9, 8.1, -5.2), Look::Prop);
    l.seal(v(176.2, 2.9, -4.4), v(178.4, 3.6, -2.2), Element::Water);

    // 공이 굴러갈 골을 사이에 두고 북쪽은 곧은 단, 남쪽은 굽은 벽을 따라 두 층으로 솟는다.
    for n in 0..3 {
        wall(l, HALL, [GALLERY[0] - 3.6 + n as f32 * 1.2, GALLERY[0] - 2.4 + n as f32 * 1.2], [0.0, 0.6 * (n + 1) as f32], [DEEP[0], GALLERY[2]]);
    }
    wall(l, HALL, [GALLERY[0], GALLERY[1]], [0.0, GALLERY[3]], [DEEP[0], GALLERY[2]]);
    for (foot, turn, wide, n) in bays().filter(|b| (at(HALL, 187.0, 0.0, 0.0).x..at(HALL, 213.0, 0.0, 0.0).x).contains(&b.0.x)) {
        let rot = Quat::from_rotation_y(turn);
        for (deep, high) in TIERS {
            // 이웃한 칸의 겹친 윗면이 서로 다투지 않게 번갈아 조금 낮춘다.
            let high = high - (n % 2) as f32 * 0.02;
            l.blocks.push(Block { center: foot + rot * Vec3::Z * (deep / 2.0 - 0.1) + Vec3::Y * high / 2.0, half: Vec3::new(wide / 2.0, high / 2.0, deep / 2.0 + 0.1), rot, look: Look::Prop });
        }
    }
    // 공을 끼우면 들려서 멈추는 톱니바퀴
    l.add_nest(EnemyKind::Chaser, v(196.0, 0.6, 3.0), Vec3::Z);
    wall(l, HALL, [214.0, 217.0], [3.0, 12.0], [DEEP[0], 8.0]);
    let wheel = l.wall(v(214.0, 0.0, -8.0), v(217.0, 3.0, 8.0), Look::Wheel(WHEEL));
    slide(l, WHEEL, wheel, Vec3::Y * 2.6, true);
    l.switch(SwitchKind::Wedge, WHEEL, v(213.2, 0.0, 0.0));

    chaser(l, v(182.0, 0.0, 4.0));
    camps(l, HALL, &[(3.5, 0.0, 5.0), (64.0, 0.0, 0.0), (154.5, 0.0, -4.0), (188.0, 0.0, -4.0)]);
    coins(l, HALL, &[
        (16.0, 0.9, 3.0, 5),
        (30.6, 0.9, 7.0, 3),
        (41.0, 0.9, 11.0, 5),
        (60.8, 0.7, -6.9, 3),
        (92.4, 1.9, 4.4, 3),
        (112.4, 1.9, -4.4, 3),
        (132.4, 1.9, 4.4, 3),
        (163.0, 2.4, 2.0, 1),
        (168.3, 2.4, 7.2, 1),
        (173.5, 2.4, 2.0, 1),
        (174.8, 8.8, -6.7, 3),
        (192.0, TIERS[1].1 + 0.9, 13.0, 5),
        (205.0, 0.9, 0.0, 3),
    ]);
    fruits(l, HALL, &[(3.0, 0.0, 12.0, false), (62.0, 0.0, 9.0, false), (179.0, 8.1, -6.6, true), (156.0, 0.0, 5.0, false), (208.0, GALLERY[3], -6.6, false), (221.0, 0.0, -5.5, true)]);
    // 재우고 타는 차례대로 건다. 공으로 가는 사람의 앞을 가리지 않게 북쪽 벽에 붙인다.
    for (lesson, x, y) in [(Lesson::Wrap, 73.0, 7.6), (Lesson::Ride, 73.0, 4.6), (Lesson::KickBall, 213.4, 5.0)] {
        sign_to(l, lesson, v(x, y, if x < 100.0 { -4.6 } else { 1.5 }), Vec3::X);
    }
    // 구덩이의 둥근 방은 도는 발판이 한 바퀴 다 보이게 물러나 굽어본다.
    zone(l, HALL, [152.5, 180.0], east(Shot { back: 13.5, up: 9.5, ahead: 6.0, aim: 0.0, solid: false, ..FOLLOW }));
    // 골을 비스듬히 굽어보다가, 톱니벽에서는 벽을 자른 옆모습으로 본다. 바퀴의 날개와 끼울 자리와 그 너머의 문이 한 화면에 든다.
    let gully = View::Chase { way: Way::Line(Vec3::new(0.86, 0.0, -0.51).normalize()), shot: Shot { back: 12.0, up: 8.0, ahead: 5.0, aim: 0.6, lens: 60.0, solid: false } };
    let cut = View::Chase { way: Way::Line(Vec3::new(0.2, 0.0, -0.98).normalize()), shot: Shot { back: 13.5, up: 5.2, ahead: 0.0, aim: 2.0, lens: 60.0, solid: false } };
    l.both(v(180.0, -20.0, -30.0), v(203.0, 60.0, 30.0), gully);
    l.both(v(203.0, -20.0, -30.0), v(231.0, 60.0, 30.0), cut);
    zone(l, HALL, [-1.0, 231.0], View::behind(Vec3::X));
    l.lower(v(-0.5, 1.0, 0.0), HEDGE);
}

/// 윗면이 `from`에서 `to`로 이어지는, 남북으로 `half`씩 뻗은 비탈.
pub(super) fn ramp(l: &mut Level, from: Vec3, to: Vec3, half: f32) {
    let way = to - from;
    let tilt = Quat::from_rotation_z(way.y.atan2(way.x));
    l.blocks.push(Block {
        center: from.midpoint(to) - tilt * Vec3::Y,
        half: Vec3::new(half, 1.0, way.length() / 2.0),
        rot: tilt * Quat::from_rotation_y(-FRAC_PI_2),
        look: Look::Slope,
    });
}
