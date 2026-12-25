//! 성의 심장의 배치. 방마다 서쪽 끝을 0으로 잡고 적는다.
//!
//! 부서진 앞마당 | 세 원소의 홀 | 구슬 갱 | 거꾸로 선 성 | 갈라진 고리 | 기억의 방들 | 눈의 둘레 | 돌아가는 길 | 원소 도둑의 무대

use glam::{Quat, Vec2, Vec3};

use super::{drum, isles};
use crate::camera::{BEHIND, FALL as DIVE, FOLLOW, ORBIT, Pose, Shot, TILTED, View, Way};
use crate::castle::{Blade, DEPTH, DOOR_HEIGHT, Drop, HEDGE, Place, WALL_HEIGHT, Wind};
use crate::level::{Block, EnemyKind, Gate, Hook, Level, Look, Switch, SwitchKind};
use crate::rooms::{bell, slide};
use crate::rpg::{Element, Ware};

/// 방마다 서쪽 끝.
pub const COURT: f32 = 0.0;
pub const HALL: f32 = 154.0;
pub const SHAFT: f32 = 320.0;
pub const INVERT: f32 = 438.0;
pub const RING: f32 = 648.0;
pub const MEMORY: f32 = 758.0;
pub const EYE: f32 = 925.0;
pub const WAY: f32 = 1019.0;
pub const ARENA: f32 = 1491.0;
pub(super) const SPANS: [[f32; 2]; 9] = [
    [COURT, COURT + 112.0],
    [HALL, HALL + 124.0],
    [SHAFT, SHAFT + 76.0],
    [INVERT, INVERT + 168.0],
    [RING, RING + 68.0],
    [MEMORY, MEMORY + 125.0],
    [EYE, EYE + 52.0],
    [WAY, WAY + 430.0],
    [ARENA, ARENA + isles::WIDE],
];
/// 태엽 다리, 두 탑, 두 갈래 길은 예전 층의 x에 이만큼을 더한 자리다.
pub const OLD: f32 = MEMORY - 3.0;
const SKY: f32 = 60.0;
/// 허공의 벽이 시작되는 높이.
const PIT: f32 = -14.0;
/// 앞마당과 기억의 정원에서 남쪽으로 떨어져 나간 뜰의 끝.
pub const YARDS_END: f32 = 30.0;
const DEEP: [f32; 2] = [-8.0, 8.0];
const NARROW: [f32; 2] = [-5.0, 5.0];
/// 옆에서 보는 갱. 북쪽 벽이 가까워야 문에 손이 닿는다.
const PLATE: [f32; 2] = [-3.0, 5.0];

/// 앞마당의 숨은 다락과 위 테라스.
pub(super) const LOFT: f32 = 8.0;
pub(super) const TERRACE: f32 = 12.6;
/// 물의 팔 끝에 선 벼랑.
pub(super) const CLIFF: f32 = 7.5;
/// 거꾸로 선 성의 윗길.
pub(super) const EAVES: f32 = 22.0;
/// 태엽 다리의 탑, 두 탑, 씨앗 선반의 높이. 모두 2단 점프로는 닿지 않는다.
pub(super) const DAM: f32 = 7.5;
pub(super) const LOW_TOWER: f32 = 7.0;
pub(super) const HIGH_TOWER: f32 = 12.0;
pub(super) const SHELF: f32 = 7.5;
/// 눈의 둘레에서 처음 선 높이와 모퉁이마다 떨어지는 높이, 바람이 받쳐 주는 깊이.
pub const TOP: f32 = 56.0;
pub const FALL: f32 = 6.0;
pub(super) const CATCH: f32 = 4.6;
/// 눈의 둘레는 모퉁이를 일곱 번 돈다.
pub(super) const TURNS: usize = 7;
/// 폭풍 한가운데 뜬 섬.
pub(super) const ISLE: f32 = 2.0;
/// 돌아가는 길에서 오르는 무너진 탑.
pub(super) const RUIN: f32 = 14.0;

// 스위치의 번호. 같은 색으로 그린다.
pub(super) const SOUTH: usize = 0;
pub(super) const RINGS: usize = 1;
pub(super) const NORTH: usize = 2;
pub(super) const LIFT: usize = 3;
pub(super) const TOWERS: usize = 4;
pub(super) const YARD: usize = 5;
pub(super) const LAMPS: usize = 6;
pub(super) const WINDOW: usize = 7;
/// 고리의 빗장. 서쪽 첫째와 둘째, 동쪽 첫째와 둘째이고 저마다 반대쪽 발판이 연다.
pub(super) const WEST: [usize; 2] = [8, 9];
pub(super) const EAST: [usize; 2] = [10, 11];
pub(super) const MEET: usize = 12;
/// 구르는 방의 두 닻.
pub(super) const SPIN: usize = 13;

/// 홀의 세 등불: 바람, 불, 물의 팔.
pub(super) const LAMP: [Vec3; 3] = [Vec3::new(HALL + 6.6, 2.4, 0.0), Vec3::new(HALL + 117.4, 2.4, 0.0), Vec3::new(HALL + 62.0, CLIFF + 2.4, -59.4)];

pub(crate) fn level() -> Level {
    let mut l = Level::rooms(Place::Heart, &SPANS, isles::EXIT);
    let v = Vec3::new;
    court(&mut l);
    hall(&mut l);
    shaft(&mut l);
    invert(&mut l);
    ring(&mut l);
    memory(&mut l);
    eye(&mut l);
    way(&mut l);
    isles::build(&mut l);
    for (from, to, group) in [
        ((v(COURT + 29.0, TERRACE, -6.9), Vec3::Z), (v(HALL + 70.5, 0.0, -9.0), Vec3::Z), Some(YARD)),
        ((v(HALL + 53.5, 0.0, -9.0), Vec3::Z), (v(SHAFT + 8.0, 0.0, -2.0), Vec3::Z), Some(LAMPS)),
        ((v(SHAFT + 60.0, 48.0, -2.0), Vec3::Z), (v(INVERT + 5.0, EAVES, -4.6), Vec3::Z), None),
        ((v(INVERT + 6.0, 0.0, -4.6), Vec3::Z), (v(RING + 34.0, 0.0, 23.4), Vec3::Z), None),
        ((v(RING + 34.0, 0.0, -32.6), Vec3::Z), (v(MEMORY + 5.0, 0.0, -5.6), Vec3::Z), Some(MEET)),
        ((v(OLD + 125.0, 0.0, -5.6), Vec3::Z), (v(EYE + 5.0, TOP, 16.0), Vec3::Z), None),
        ((v(EYE + 6.0, 0.0, -7.0), Vec3::NEG_Z), (v(WAY + 5.0, 0.0, -6.6), Vec3::Z), None),
        ((v(WAY + 427.6, 0.0, 0.0), Vec3::NEG_X), (isles::DOOR, Vec3::X), None),
    ] {
        l.passage([from, to], None, group);
    }
    l
}

/// 보이지 않는 벽.
fn unseen(l: &mut Level, from: Vec3, to: Vec3) {
    l.wall(from, to, Look::Unseen);
}

/// 허공에 뜬 방의 둘레. 보이는 벽이 없어 폭풍이 그대로 보인다.
fn rim(l: &mut Level, [west, east]: [f32; 2], [north, south]: [f32; 2]) {
    let v = Vec3::new;
    for (from, to) in [
        (v(west - 1.0, PIT, north), v(west, SKY, south)),
        (v(east, PIT, north), v(east + 1.0, SKY, south)),
        (v(west - 1.0, PIT, north - 1.0), v(east + 1.0, SKY, north)),
        (v(west - 1.0, PIT, south), v(east + 1.0, SKY, south + 1.0)),
    ] {
        unseen(l, from, to);
    }
}

/// 방금 둘러친 울타리의 남쪽을 `open` 구간에서 `far`까지 튼다. 울타리만 남아 넘어가면 뜰의 조각들로 갈 수 있다.
fn yard(l: &mut Level, [west, east]: [f32; 2], [near, far]: [f32; 2], open: [f32; 2]) {
    let v = Vec3::new;
    let wall = l.blocks.pop().expect("울타리의 남쪽 벽");
    assert!(wall.look == Look::Unseen && wall.center.z > near);
    for (from, to) in [
        (v(west - 1.0, HEDGE, near), v(open[0], SKY, near + 1.0)),
        (v(open[1], HEDGE, near), v(east + 1.0, SKY, near + 1.0)),
        (v(open[0] - 1.0, PIT, near + 1.0), v(open[0], SKY, far)),
        (v(open[1], PIT, near + 1.0), v(open[1] + 1.0, SKY, far)),
        (v(open[0] - 1.0, PIT, far), v(open[1] + 1.0, SKY, far + 1.0)),
    ] {
        unseen(l, from, to);
    }
}

/// 윗면이 `y`인 떠 있는 바닥. 밑에 바위가 매달린다.
fn isle(l: &mut Level, [west, east]: [f32; 2], [north, south]: [f32; 2], y: f32) {
    let (wide, deep) = (east - west, south - north);
    let center = Vec3::new((west + east) / 2.0, y - 0.5, (north + south) / 2.0);
    let (half, turn) = if wide > deep { (Vec3::new(deep / 2.0, 0.5, wide / 2.0), -std::f32::consts::FRAC_PI_2) } else { (Vec3::new(wide / 2.0, 0.5, deep / 2.0), 0.0) };
    l.blocks.push(Block { center, half, rot: Quat::from_rotation_y(turn), look: Look::Floor });
}

/// `foot`을 가운데로 길을 막는 수정 커튼. `along`은 지나가는 쪽이다.
fn curtain(l: &mut Level, foot: Vec3, along: Vec3, [wide, high]: [f32; 2]) {
    l.blocks.push(Block {
        center: foot + Vec3::Y * high / 2.0,
        half: Vec3::new(wide / 2.0, high / 2.0, 0.4),
        rot: if along.x != 0.0 { Quat::from_rotation_y(std::f32::consts::FRAC_PI_2) } else { Quat::IDENTITY },
        look: Look::Crystal,
    });
}

/// 바닥이 `y`인 길을 가로막는 벽과 가운데에 난 문. 남쪽은 카메라를 가리지 않게 낮다. `beam`은 문 위의 들보로, 뒤에서 따라가는 곳에서는 보이지 않게 한다.
fn doorway(l: &mut Level, x: f32, [north, south]: [f32; 2], y: f32, high: f32, beam: Look) {
    let v = Vec3::new;
    let middle = (north + south) / 2.0;
    let (a, b) = (x - 0.5, x + 0.5);
    let base = if y > 0.0 { y } else { -2.0 };
    l.wall(v(a, base, north), v(b, y + high, middle - 2.0), Look::Prop);
    l.wall(v(a, y + DOOR_HEIGHT, middle - 2.0), v(b, y + DOOR_HEIGHT + 0.7, middle + 2.0), beam);
    l.wall(v(a, base, middle + 2.0), v(b, y + HEDGE, south), Look::Hedge);
    unseen(l, v(a, y + high, north), v(b, SKY, middle - 2.0));
    unseen(l, v(a, y + DOOR_HEIGHT + 0.7, middle - 2.0), v(b, SKY, middle + 2.0));
    unseen(l, v(a, y + HEDGE, middle + 2.0), v(b, SKY, south));
}

/// `doorway`의 문을 막은 봉인.
fn sealed(l: &mut Level, x: f32, y: f32, z: f32, element: Element) {
    l.seal(Vec3::new(x - 0.7, y, z - 2.0), Vec3::new(x + 0.7, y + DOOR_HEIGHT, z + 2.0), element);
}

/// 윗면 가운데가 `top`인 발판으로 자랄 씨앗.
fn seed(l: &mut Level, top: Vec3) {
    l.seal(top - Vec3::new(1.2, 0.7, 1.2), top + Vec3::new(1.2, 0.0, 1.2), Element::Water);
}

fn blade(l: &mut Level, from: Vec3, to: Vec3, seconds: f32, phase: f32, radius: f32) {
    l.floor_mut().blades.push(Blade { from, to, period: (seconds * 60.0) as u32, phase, radius, lamp: None, frost: Default::default() });
}

/// 되풀이해 떨어지는 돌.
fn stone(l: &mut Level, top: Vec3, floor: f32, late: u32) {
    l.floor_mut().drops.push(Drop { top, floor, period: 200, late: late % 200, lamp: false, when: None, on: false, frost: Default::default() });
}

fn wind(l: &mut Level, pos: Vec3, radius: f32, height: f32, group: Option<usize>) {
    l.floor_mut().winds.push(Wind { pos, radius, height, group, on: false, anyone: false });
}

fn hook(l: &mut Level, pos: Vec3, group: Option<usize>) {
    l.hooks.push(Hook { pos, group });
}

/// 첫 자리와 다음 동전까지의 걸음.
fn coins(l: &mut Level, from: Vec3, step: Vec3, count: usize) {
    l.floor_mut().coins.extend((0..count).map(|i| from + step * i as f32));
}

/// 앞마당: 부서져 떠다니는 안뜰. 동쪽으로 달려 탑 조각을 밟고 오른 뒤, 위 테라스로 되돌아온다.
fn court(l: &mut Level) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(COURT + x, y, z);
    let [north, south] = DEEP;
    let back = [north, -1.0];
    l.ground([COURT, COURT + 34.0], DEEP);
    l.ground([COURT + 47.0, COURT + 112.0], DEEP);
    l.fence(SPANS[0], DEEP, [10.0, 10.0, 2.0, HEDGE]);
    // 남쪽으로 떨어져 나간 뜰. 울타리를 넘어 조각을 밟고 오르면 탑 조각의 꼭대기로 이어진다.
    yard(l, SPANS[0], [south, YARDS_END], [COURT + 23.5, COURT + 110.0]);
    for ([west, east], z, y) in [([26.0, 34.0], [10.5, 19.0], 1.4), ([38.5, 45.0], [13.0, 21.0], 3.4), ([49.0, 66.0], [12.0, 27.0], 5.2), ([86.0, 97.0], [3.6, 15.0], 9.0)] {
        isle(l, [COURT + west, COURT + east], z, y);
    }
    l.wall(v(56.0, 5.2, 17.5), v(61.0, 8.0, 22.5), Look::Prop);
    l.mover(v(69.5, 5.2, 16.0), v(82.5, 9.0, 11.0), Vec2::splat(4.0), 9.0, 0.0);
    // 먹구름 문. 씨앗 둘을 키우면 숨은 다락에 오른다.
    doorway(l, COURT + 22.0, DEEP, 0.0, 10.0, Look::Unseen);
    sealed(l, COURT + 22.0, 0.0, 0.0, Element::Wind);
    l.wall(v(9.6, LOFT - 0.6, north), v(15.4, LOFT, -3.8), Look::Prop);
    seed(l, v(4.8, 1.35, -4.8));
    seed(l, v(7.6, 3.55, -4.8));
    // 떨어져 나간 바닥
    isle(l, [COURT + 36.0, COURT + 39.5], [-1.0, 5.0], 0.7);
    isle(l, [COURT + 41.5, COURT + 45.0], [-5.0, 1.0], 1.4);
    // 탑 조각. 마지막 것은 테라스까지 2단 점프로 오른다.
    l.wall(v(100.0, 0.0, north), v(108.0, 4.2, -1.0), Look::Prop);
    l.wall(v(91.5, 0.0, north), v(98.5, 8.4, -1.0), Look::Prop);
    // 위 테라스. 가운데가 무너졌고, 끝은 쇠문이 막는다.
    for [from, to] in [[62.0, 88.0], [24.0, 50.0]] {
        l.wall(v(from, TERRACE - 0.7, back[0]), v(to, TERRACE, back[1]), Look::Prop);
    }
    isle(l, [COURT + 54.0, COURT + 58.0], [-6.5, -2.0], TERRACE + 1.0);
    blade(l, v(76.0, TERRACE + 0.9, -7.0), v(76.0, TERRACE + 0.9, -2.0), 3.6, 0.0, 0.9);
    l.switches.push(bell(YARD, v(66.0, TERRACE + 2.2, -7.0), None));
    doorway(l, COURT + 36.0, back, TERRACE, 6.0, Look::Prop);
    unseen(l, v(35.5, TERRACE - 0.7, -1.0), v(36.5, SKY, south));
    sealed(l, COURT + 36.0, TERRACE, -4.5, Element::Fire);
    for (n, x) in [46.5, 42.0].into_iter().enumerate() {
        stone(l, v(x, TERRACE + 9.0, -4.5), TERRACE, n as u32 * 100);
    }
    l.net([COURT + 24.0, COURT + 90.0], DEEP, 8.6);

    l.add_enemy(EnemyKind::Chaser, v(13.0, 0.6, 2.5), Vec3::Z);
    l.add_enemy(EnemyKind::Chaser, v(62.0, 0.6, 2.0), Vec3::Z);
    l.add_enemy(EnemyKind::Spiky, v(80.0, 0.6, 1.0), Vec3::Z);
    for (at, big) in [(v(8.0, 0.8, 4.5), false), (v(14.2, LOFT + 0.8, -5.6), true), (v(52.0, 0.8, -5.0), false), (v(94.0, 9.2, -3.0), false), (v(31.5, TERRACE + 0.8, -3.0), true)] {
        l.add_fruit(at, big);
    }
    coins(l, v(5.5, 0.7, 0.8), Vec3::X * 1.7, 4);
    coins(l, v(10.6, LOFT + 0.7, -5.4), Vec3::X, 3);
    coins(l, v(37.7, 1.9, 2.0), v(5.5, 0.7, -4.0) - v(0.0, 0.0, 0.0), 2);
    coins(l, v(104.0, 5.0, -3.0), Vec3::X * 1.4, 2);
    coins(l, v(57.3, 8.7, 20.0), Vec3::X * 1.2, 3);
    coins(l, v(41.8, 4.1, 15.0), Vec3::Z * 2.0, 3);
    coins(l, v(91.5, 9.7, 6.0), Vec3::Z * 2.5, 3);
    coins(l, v(60.5, TERRACE + 2.5, -4.2), v(-2.2, 0.0, 0.0) - v(0.0, 0.0, 0.0), 3);
    l.floor_mut().camps.extend([v(4.0, 0.0, -3.0), v(51.0, 0.0, 3.0), v(84.0, TERRACE, -5.5)]);
    // 카메라가 등 뒤로 물러설 서쪽 끝은 울타리로만 보인다.
    l.lower(v(-0.5, 1.0, 0.0), HEDGE);
    // 첫 문을 지날 때 북쪽 벽이 화면의 절반을 메우지 않게 한다.
    l.lower(v(22.0, 2.0, -5.0), 2.4);
    // 탑 조각 앞에서 북쪽으로 돌아 뛰어오르고, 조각을 밟으면 서쪽으로 돌아 테라스 끝의 문까지 간다.
    let terrace = View::along(&[v(108.0, 0.0, -4.5), v(29.5, 0.0, -4.5), v(29.5, 0.0, -8.0)]);
    l.zone(v(90.0, 4.0, north), v(109.0, SKY, -1.4), terrace);
    l.zone(v(23.0, 8.5, north), v(90.0, SKY, south), terrace);
    l.zone(v(98.0, -20.0, north), v(113.0, SKY, south + 1.0), View::follow(Vec3::NEG_Z));
    l.zone(v(-1.0, -20.0, north), v(112.0, SKY, YARDS_END), View::behind(Vec3::X));
    l.floor_mut().reveals.push((0, View::fixed(v(-10.0, 24.0, 30.0), v(56.0, 3.0, 3.0))));
}

/// 세 원소의 홀: 폭풍 위로 뻗은 세 팔. 팔마다 등불이 하나이고 순서는 자유다.
fn hall(l: &mut Level) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(HALL + x, y, z);
    let span = |from: f32, to: f32| [HALL + from, HALL + to];
    let arm = NARROW;
    let (north, south) = (-64.0, 12.0);
    rim(l, SPANS[1], [north, south]);
    l.ground(span(50.0, 74.0), [-10.0, 10.0]);
    for at in LAMP {
        l.switches.push(bell(LAMPS, at, None));
    }

    // 바람의 팔: 2P가 먼저 날아가 과녁을 맞히면 1P의 고리가 켜진다.
    l.ground(span(38.0, 50.0), arm);
    l.ground(span(3.0, 14.0), arm);
    // 불의 팔: 쇠문 뒤로 톱니와 흔들리는 승강기
    l.ground(span(74.0, 91.0), arm);
    l.ground(span(104.0, 121.0), arm);
    for (x, element) in [(46.0, Element::Wind), (78.0, Element::Fire)] {
        doorway(l, HALL + x, arm, 0.0, 7.0, Look::Prop);
        sealed(l, HALL + x, 0.0, 0.0, element);
        for [from, to] in [[north, arm[0]], [arm[1], south]] {
            unseen(l, v(x - 0.5, PIT, from), v(x + 0.5, SKY, to));
        }
    }
    let solo_pos = v(39.6, 3.6, -4.4);
    l.switches.push(Switch { solo_pos, ..bell(RINGS, v(11.0, 2.2, -4.4), None) });
    for x in [31.0, 22.0] {
        hook(l, v(x, 6.2, 0.0), Some(RINGS));
    }
    wind(l, v(30.5, -4.0, -3.2), 2.2, 14.0, None);
    wind(l, v(21.5, -4.0, 3.2), 2.2, 14.0, None);
    blade(l, v(85.0, 0.9, -4.2), v(85.0, 0.9, 4.2), 4.0, 0.0, 0.9);
    l.mover(v(97.5, 0.6, -3.0), v(97.5, 0.6, 3.0), Vec2::splat(4.0), 5.0, 0.0);
    blade(l, v(109.0, 0.9, -4.2), v(109.0, 0.9, 4.2), 3.6, 0.5, 0.9);
    // 쇠상자 속에 동전이 숨어 있다.
    l.seal(v(112.4, 0.0, -4.8), v(114.6, 2.2, -2.6), Element::Fire);

    // 물의 팔: 씨앗을 키워 벼랑에 오른다.
    isle(l, span(57.0, 67.0), [-32.0, -10.0], 0.0);
    seed(l, v(61.0, 1.35, -26.4));
    seed(l, v(61.0, 3.55, -29.4));
    l.wall(v(57.0, -3.0, -44.0), v(67.0, CLIFF, -32.0), Look::Prop);
    isle(l, span(58.0, 66.0), [-62.0, -50.5], CLIFF);
    isle(l, span(60.0, 64.0), [-49.0, -46.0], CLIFF + 0.8);

    l.add_enemy(EnemyKind::Spiky, v(62.0, CLIFF + 0.6, -38.0), Vec3::X);
    l.add_enemy(EnemyKind::Chaser, v(9.0, 0.6, 3.0), Vec3::Z);
    for (at, big) in [(v(71.5, 0.8, 6.5), true), (v(7.0, 0.8, -3.5), false), (v(118.5, 0.8, 3.2), false), (v(64.5, CLIFF + 0.8, -53.0), true)] {
        l.add_fruit(at, big);
    }
    coins(l, v(30.5, 5.0, -3.2), Vec3::Y * 1.6, 2);
    coins(l, v(21.5, 5.0, 3.2), Vec3::Y * 1.6, 2);
    coins(l, v(113.5, 0.7, -4.2), Vec3::Z * 0.4, 4);
    coins(l, v(62.0, CLIFF + 2.4, -47.5), Vec3::X * 1.2, 2);
    l.floor_mut().camps.extend([v(55.0, 0.0, 6.0), v(10.0, 0.0, 2.6), v(116.0, 0.0, 2.6), v(59.5, CLIFF, -35.0)]);

    // 바람과 불의 팔은 갔던 길을 되돌아온다. 비스듬히 보아야 가는 쪽도 오는 쪽도 다음 발판이 보인다.
    let aslant = |x: f32| View::Chase { way: Way::Line(Vec3::new(x, 0.0, -0.7).normalize()), shot: Shot { back: 15.0, up: 8.0, ahead: 1.0, ..FOLLOW } };
    let north_arm = |l: &mut Level, low: Vec3, high: Vec3, shot: Shot| l.zone(low, high, View::Chase { way: Way::Line(Vec3::NEG_Z), shot });
    l.zone(v(-1.0, -20.0, -12.0), v(50.0, SKY, 12.0), aslant(-0.7));
    l.zone(v(74.0, -20.0, -12.0), v(125.0, SKY, 12.0), aslant(0.7));
    // 물의 팔: 벼랑은 밑에서 올려다보고, 위에서는 뒤에서 넘겨다본다.
    north_arm(l, v(50.0, 7.0, -65.0), v(74.0, SKY, -31.0), Shot { back: 12.0, up: 6.0, ..FOLLOW });
    l.zone(v(50.0, -20.0, -65.0), v(74.0, SKY, -17.0), View::climb(Vec3::NEG_Z));
    north_arm(l, v(50.0, -20.0, -17.0), v(74.0, SKY, 12.0), Shot { back: 16.0, up: 8.0, lens: 60.0, ..FOLLOW });
    l.floor_mut().reveals.push((1, View::Fixed(Pose { eye: v(62.0, 38.0, 34.0), target: v(62.0, 0.0, -20.0), lens: 75.0 })));
}

/// 구슬 갱: 48m를 갈지자로 오른다. 틈마다 수정 커튼이 있어 뛰면서 대시로 뚫는다.
fn shaft(l: &mut Level) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(SHAFT + x, y, z);
    let [north, south] = PLATE;
    let wall = |l: &mut Level, [west, east]: [f32; 2], [low, high]: [f32; 2]| _ = l.wall(v(west, low, north), v(east, high, south), Look::Prop);
    let rough = |l: &mut Level, x: f32, out: f32, high: [f32; 2]| l.rough(SHAFT + x, out, high, PLATE);
    l.chamber(SPANS[2], PLATE, [HEDGE, HEDGE, 54.0, HEDGE]);
    wall(l, [0.0, 3.8], [0.0, 54.0]);
    wall(l, [72.2, 76.0], [0.0, 54.0]);
    for (y, spans) in [
        (12.0, &[[3.8, 30.0], [42.0, 67.6]][..]),
        (24.0, &[[8.6, 20.0], [52.0, 72.2]]),
        (36.0, &[[3.8, 32.0], [40.5, 49.5], [58.0, 67.6]]),
        (48.0, &[[8.6, 72.2]]),
    ] {
        spans.iter().for_each(|&span| wall(l, span, [y - 0.7, y]));
    }
    // 갱 넷. 동쪽과 서쪽을 번갈아 오른다.
    for (y, east) in [(0.0, true), (12.0, false), (24.0, true), (36.0, false)] {
        let (outer, inner, lip, out) = if east { (72.0, 67.6, [66.8, 67.4], -1.0) } else { (4.0, 8.6, [8.8, 9.4], 1.0) };
        wall(l, lip, [y + 3.0, y + 11.3]);
        rough(l, outer, out, [y, y + 12.0]);
        rough(l, inner, -out, [y + 3.0, y + 11.3]);
    }
    // 커튼: 땅에서 하나, 틈에서 하나, 잇달아 둘
    for (x, y, high) in [(22.0, 0.0, 11.3), (36.0, 8.4, 14.9), (53.8, 32.4, 14.9), (36.2, 32.4, 14.9)] {
        curtain(l, v(x, y, 1.0), Vec3::X, [8.0, high]);
    }
    for (n, x) in [34.0, 43.0, 52.0].into_iter().enumerate() {
        stone(l, v(x, 10.6, 0.0), 0.0, n as u32 * 66);
    }
    blade(l, v(50.0, 12.9, 0.0), v(60.0, 12.9, 0.0), 4.4, 0.0, 0.8);
    blade(l, v(14.0, 12.9, 0.0), v(24.0, 12.9, 0.0), 4.4, 0.5, 0.8);
    for x in [27.5, 36.5, 45.5] {
        hook(l, v(x, 30.4, 0.0), None);
    }
    stone(l, v(69.9, 46.0, 0.0), 24.0, 0);
    for top in [8.0, 20.0, 32.0] {
        l.net(SPANS[2], PLATE, top);
    }
    l.add_enemy(EnemyKind::Spiky, v(62.0, 24.6, 0.0), Vec3::X * 0.5);
    l.add_enemy(EnemyKind::Chaser, v(24.0, 36.6, 0.0), Vec3::X);
    for (at, big) in [(v(28.0, 0.8, 0.0), false), (v(27.0, 12.8, 0.0), true), (v(56.0, 24.8, 0.0), false), (v(45.0, 36.8, 0.0), true), (v(30.0, 48.8, 0.0), true)] {
        l.add_fruit(at, big);
    }
    for (from, step, count) in [
        (v(70.0, 5.0, 0.0), Vec3::Y * 2.0, 2),
        (v(40.0, 14.6, 0.0), Vec3::X * -4.0, 2),
        (v(24.0, 27.6, 0.0), Vec3::X * 9.0, 4),
        (v(55.6, 38.6, 0.0), Vec3::X * -3.6, 2),
        (v(38.2, 38.6, 0.0), Vec3::X * -4.0, 2),
        (v(38.0, 48.8, 0.0), Vec3::X * 2.0, 3),
    ] {
        coins(l, from, step, count);
    }
    l.floor_mut().camps.extend([v(13.0, 0.0, 2.0), v(63.5, 12.0, 2.0), v(13.0, 24.0, 2.0), v(63.5, 36.0, 2.0), v(20.0, 48.0, 2.0)]);
    // 땅과 첫 층과 꼭대기는 등 뒤에서 달리고, 갱을 차고 오르고 고리로 나는 가운데는 옆에서 자른 단면으로 본다.
    l.lower(v(1.9, 30.0, 0.0), HEDGE);
    l.zone(v(10.0, 47.5, north), v(77.0, SKY, south), View::along(&[v(0.0, 0.0, 0.0), v(60.0, 0.0, 0.0), v(60.0, 0.0, -4.0)]));
    l.zone(v(12.0, 7.5, north), v(63.0, 23.0, south), View::behind(Vec3::NEG_X));
    l.zone(v(-1.0, -20.0, north), v(62.0, 7.5, south), View::behind(Vec3::X));
    l.zone(v(-1.0, -20.0, north), v(77.0, SKY, south), View::side(Vec3::NEG_Z, Vec3::ZERO));
}

/// 거꾸로 선 성: 뒤집힌 앞마당의 발코니 밑을 걷고, 동쪽 끝의 구르는 방에 떨어져 방을 뒤집은 다음 매달린 첨탑 밑으로 돌아온다.
fn invert(l: &mut Level) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(INVERT + x, y, z);
    let depth = [-6.0, 6.0];
    let [north, south] = depth;
    let y = EAVES;
    l.ground([INVERT, INVERT + 74.0], depth);
    l.ground([INVERT + 88.0, INVERT + 136.0], depth);
    let first = l.blocks.len();
    l.fence([INVERT, INVERT + 136.0], depth, [34.0, 34.0, 34.0, HEDGE]);
    // 동쪽 벽은 구르는 방의 문이 난 벽이 대신한다.
    l.blocks.drain(first + 2..first + 4);
    drum::build(l);
    // 윗길은 속이 꽉 찬 덩어리이고, 사이의 골에는 가시가 깔려 있다.
    for [from, to] in [[0.0, 14.0], [17.5, 30.0], [33.5, 40.0], [60.0, 74.0], [86.0, 136.0]] {
        l.wall(v(from, y - 5.4, north), v(to, y, south), Look::Prop);
    }
    for [from, to] in [[14.0, 17.5], [30.0, 33.5], [40.0, 60.0], [74.0, 86.0]] {
        l.wall(v(from, y - 5.4, north), v(to, y - 4.7, south), Look::Prop);
        l.bramble([INVERT + from, INVERT + to], depth, y - 4.7);
    }
    // 머리 위의 발코니. 크게 뛰면 머리를 부딪친다.
    l.wall(v(10.0, y + 3.0, north), v(37.0, y + 4.0, south), Look::Prop);
    for x in [47.5, 56.0] {
        hook(l, v(x, y + 6.2, 0.0), None);
    }
    l.mover(v(80.0, y, -3.4), v(80.0, y, 3.4), Vec2::splat(4.6), 5.0, 0.0);
    // 창살 너머의 종. 문 위의 창으로 방울만 지난다.
    let gate = l.wall(v(99.6, y, north), v(100.4, y + 3.0, south), Look::Gate(WINDOW));
    slide(l, WINDOW, gate, Vec3::NEG_Y * 3.2, true);
    l.wall(v(99.8, y + 3.0, north), v(100.2, y + 6.6, south), Look::Barrier);
    l.wall(v(99.6, y + 6.6, north), v(100.4, 34.0, south), Look::Prop);
    unseen(l, v(99.6, 34.0, north), v(100.4, SKY, south));
    l.switches.push(bell(WINDOW, v(103.0, y + 4.4, 0.0), None));
    // 아랫길: 첨탑에서 떨어지는 돌, 끊어진 다리, 커튼
    for (n, x) in [112.0, 104.0, 96.0].into_iter().enumerate() {
        stone(l, v(x, 15.6, 0.0), 0.0, n as u32 * 66);
    }
    l.mover(v(86.0, 0.0, 1.6), v(76.0, 0.0, 1.6), Vec2::splat(4.4), 6.0, 0.0);
    curtain(l, v(56.0, 0.0, 0.0), Vec3::X, [12.0, 16.6]);
    blade(l, v(44.0, 0.9, -5.0), v(44.0, 0.9, 5.0), 3.6, 0.0, 1.0);
    blade(l, v(34.0, 0.9, -5.0), v(34.0, 0.9, 5.0), 3.6, 0.5, 1.0);
    // 벽 앞에 혼자 놓인 동전들이 숨은 가게를 가리킨다.
    l.hidden_shop(v(21.0, 0.0, -4.9), &[(Ware::Lens, 5), (Ware::Boots, 10), (Ware::Basket, 15), (Ware::Cake, 30)]);
    coins(l, v(21.0, 0.7, -0.6), Vec3::NEG_Z * 1.2, 3);

    l.add_enemy(EnemyKind::Spiky, v(68.0, y + 0.6, 0.0), Vec3::Z);
    l.add_enemy(EnemyKind::Chaser, v(93.0, y + 0.6, 0.0), Vec3::Z);
    l.add_enemy(EnemyKind::Chaser, v(66.0, 0.6, 0.0), Vec3::Z);
    for (at, big) in [(v(37.0, y + 0.8, -4.0), false), (v(110.0, y + 0.8, 3.0), true), (v(118.0, 0.8, 4.0), true), (v(50.0, 0.8, 4.0), false), (v(14.0, 0.8, 3.0), true)] {
        l.add_fruit(at, big);
    }
    coins(l, v(15.8, y + 1.0, 0.0), Vec3::X * 16.0, 2);
    coins(l, v(47.5, y + 4.4, 0.0), Vec3::X * 4.2, 3);
    coins(l, v(139.0, 18.0, 0.0), Vec3::NEG_Y * 3.0, 3);
    coins(l, v(142.0, 0.7, 0.0), Vec3::X * 2.0, 4);
    l.floor_mut().camps.extend([v(11.0, y, 3.0), v(63.0, y, 3.0), v(117.0, y, 3.0), v(122.0, 0.0, 3.0), v(62.0, 0.0, 3.0)]);
    // 카메라가 물러서는 두 끝은 울타리로만 보인다.
    l.lower(v(-0.5, 5.0, 0.0), y + HEDGE);
    // 발코니 밑은 카메라가 들어갈 틈이 없어 낮게 비스듬히 들여다본다. 고리를 지나면 여느 때처럼 뒤에서, 동쪽 끝에서는 뛰어내릴 바닥을 내려다본다.
    let under = Shot { back: 14.0, up: 0.8, ahead: 3.0, aim: 1.4, lens: 58.0, solid: true };
    l.zone(v(-1.0, 14.0, north), v(62.5, SKY, south), View::Chase { way: Way::Line(Vec3::new(0.6, 0.0, -0.8)), shot: under });
    l.zone(v(62.5, 14.0, north), v(136.0, SKY, south), View::behind(Vec3::X));
    // 구르는 방은 방 안에서 동쪽 창을 보고 따라간다. 벽 앞에서는 다가가고 올라가 창살 밖으로 나가지 않는다.
    let inside = Shot { back: 12.0, up: 5.5, ahead: 5.0, aim: 1.5, lens: 72.0, solid: true };
    l.zone(v(136.0, -8.0, -20.0), v(168.0, 34.0, 20.0), View::Chase { way: Way::Line(Vec3::X), shot: inside });
    // 돌아오는 길은 낮은 데서, 매달린 성이 머리 위로 지나가게.
    let beneath = Shot { back: 11.0, up: 3.0, aim: 2.4, lens: 62.0, ..BEHIND };
    let home = std::array::from_fn(|n| [v(137.0, 0.0, 0.0), v(6.0, 0.0, 0.0), v(6.0, 0.0, -5.0)][n.min(2)]);
    l.zone(v(-1.0, -20.0, north), v(136.0, 14.0, south), View::Chase { way: Way::Path(home), shot: beneath });
    l.floor_mut().reveals.push((3, View::fixed(v(20.0, 6.0, 26.0), v(74.0, 18.0, -2.0))));
}

/// 고리의 길을 가로막는 빗장. `z`는 가운데이고, 위로도 넘지 못한다.
fn bar(l: &mut Level, group: usize, [west, east]: [f32; 2], z: f32) {
    let v = Vec3::new;
    let block = l.wall(v(west, 0.0, z - 0.4), v(east, 2.6, z + 0.4), Look::Gate(group));
    slide(l, group, block, Vec3::NEG_Y * 2.9, true);
    unseen(l, v(west, 2.6, z - 0.4), v(east, SKY, z + 0.4));
}

/// 갈라진 고리: 둘이 반대로 출발해, 서로의 빗장을 열어 주며 폭풍의 눈을 돌아 만난다.
fn ring(l: &mut Level) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(RING + x, y, z);
    let span = |from: f32, to: f32| [RING + from, RING + to];
    l.ground(span(0.0, 68.0), [22.0, 34.0]);
    // 북쪽 길의 두 틈
    for [from, to] in [[0.0, 14.0], [20.0, 48.0], [54.0, 68.0]] {
        l.ground(span(from, to), [-34.0, -22.0]);
    }
    for [from, to] in [[0.0, 12.0], [56.0, 68.0]] {
        isle(l, span(from, to), [-22.0, 22.0], 0.0);
    }
    l.fence(SPANS[4], [-34.0, 34.0], [2.4, 2.4, 2.4, HEDGE]);
    // 눈을 두르는 난간
    for (from, to) in [(v(12.0, -1.0, -22.0), v(13.0, HEDGE, 22.0)), (v(55.0, -1.0, -22.0), v(56.0, HEDGE, 22.0)), (v(12.0, -1.0, -22.0), v(56.0, HEDGE, -21.0)), (v(12.0, -1.0, 21.0), v(56.0, HEDGE, 22.0))] {
        l.wall(from, to, Look::Hedge);
        unseen(l, from.with_y(PIT), to.with_y(-1.0));
        unseen(l, from.with_y(HEDGE), to.with_y(SKY));
    }
    // 저마다 반대쪽의 빗장을 연다. 혼자면 둘째 발판이 동쪽에 하나 더 있다.
    let plate = |group: usize, pos: Vec3, solo_pos: Vec3| Switch { kind: SwitchKind::Plate, solo_pos, ..bell(group, pos, None) };
    let (west, east) = (v(6.0, 0.0, 15.0), v(62.0, 0.0, 15.0));
    l.switches.push(plate(EAST[0], west, west));
    l.switches.push(plate(WEST[0], east, east));
    l.switches.push(plate(EAST[1], v(6.0, 0.0, -3.0), v(62.0, 0.0, -8.0)));
    l.switches.push(plate(WEST[1], v(62.0, 0.0, -3.0), v(62.0, 0.0, -3.0)));
    for n in 0..2 {
        let z = 6.0 - 18.0 * n as f32;
        bar(l, WEST[n], span(0.0, 12.0), z);
        bar(l, EAST[n], span(56.0, 68.0), z);
    }
    // 만나는 자리: 두 발판을 6초 안에 함께 밟는다.
    for x in [25.0, 43.0] {
        l.switches.push(Switch { kind: SwitchKind::Plate, ..bell(MEET, v(x, 0.0, -28.0), Some(360)) });
    }
    // 서쪽은 톱니, 동쪽은 커튼과 가시
    blade(l, v(20.0, 0.9, 23.5), v(20.0, 0.9, 32.5), 4.0, 0.0, 1.0);
    blade(l, v(12.0, 0.9, 27.0), v(12.0, 0.9, 32.8), 3.4, 0.5, 0.9);
    curtain(l, v(46.0, 0.0, 28.0), Vec3::X, [12.0, 7.0]);
    unseen(l, v(45.6, 7.0, 22.0), v(46.4, SKY, 34.0));
    l.add_enemy(EnemyKind::Spiky, v(52.0, 0.6, 28.0), Vec3::Z);
    l.add_enemy(EnemyKind::Spiky, v(6.0, 0.6, -17.0), Vec3::X);
    l.add_enemy(EnemyKind::Chaser, v(62.0, 0.6, -18.0), Vec3::X);
    for (at, big) in [(v(28.0, 0.8, 32.0), false), (v(2.5, 0.8, 30.5), true), (v(65.5, 0.8, 30.5), true), (v(34.0, 0.8, -25.0), true)] {
        l.add_fruit(at, big);
    }
    coins(l, v(6.0, 0.7, 2.0), Vec3::NEG_Z * 1.4, 2);
    coins(l, v(62.0, 0.7, 2.0), Vec3::NEG_Z * 1.4, 2);
    coins(l, v(17.0, 2.6, -28.0), Vec3::X * 34.0, 2);
    // 이정표는 깊이를 보지 않으므로, 남쪽 길에 하나만 두어야 건너편에서 켜지지 않는다.
    l.floor_mut().camps.push(v(34.0, 0.0, 30.0));
    // 저마다 제 길을 비스듬히 뒤에서 보며 돈다. 눈 너머로 짝과 짝의 빗장이 보인다. 헤어지고 만나는 가운데에서는 북쪽을 본다.
    let half = |turn: f32| View::Chase { way: Way::Round { axis: v(34.0, 0.0, 0.0), turn }, shot: Shot { back: 13.0, up: 7.0, ahead: 4.0, lens: 60.0, ..ORBIT } };
    l.zone(v(18.0, -20.0, -35.0), v(50.0, SKY, 35.0), View::follow(Vec3::NEG_Z));
    l.zone(v(-1.0, -20.0, -35.0), v(34.0, SKY, 35.0), half(1.1));
    l.zone(v(34.0, -20.0, -35.0), v(69.0, SKY, 35.0), half(-1.1));
    l.floor_mut().reveals.push((4, View::fixed(v(34.0, 44.0, 52.0), v(34.0, 0.0, 0.0))));
}

/// 기억의 방들: 정원, 태엽 탑, 온실에서 겪은 일을 그때 없던 능력으로 다시 지난다.
fn memory(l: &mut Level) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(MEMORY + x, y, z);
    let depth = [-DEPTH, DEPTH];
    // 정원의 틈, 태엽 다리의 틈
    let mut from = MEMORY;
    for [start, end] in [[MEMORY + 14.0, MEMORY + 22.0], [OLD + 61.0, OLD + 68.0], [SPANS[5][1]; 2]] {
        l.ground([from, start], depth);
        from = end;
    }
    l.fence(SPANS[5], depth, [WALL_HEIGHT, WALL_HEIGHT, WALL_HEIGHT, HEDGE]);
    // 정원의 남쪽 비탈: 화단을 계단처럼 밟아, 고리를 쓰지 않고도 담을 돌아 넘는다.
    yard(l, SPANS[5], [DEPTH, YARDS_END], [MEMORY + 1.0, MEMORY + 43.0]);
    for ([west, east], z, y) in [([4.0, 13.0], [10.0, 24.0], 1.4), ([17.0, 24.0], [12.0, 21.0], 3.6), ([27.5, 34.5], [10.0, 22.0], 5.8), ([37.5, 42.5], [9.6, 18.0], 2.6)] {
        isle(l, [MEMORY + west, MEMORY + east], z, y);
    }
    // 정원: 공을 밟고 오르던 화단을 이제는 고리로 넘는다.
    l.wall(v(28.0, 0.0, -DEPTH), v(33.0, 7.6, DEPTH), Look::Prop);
    hook(l, v(30.0, 11.4, 0.0), None);
    l.mover(v(18.0, 0.0, -4.0), v(18.0, 0.0, 4.0), Vec2::splat(4.0), 5.0, 0.0);
    l.add_enemy(EnemyKind::Chaser, v(25.0, 0.6, 3.5), Vec3::Z);
    l.add_fruit(v(37.0, 0.8, 4.0), true);
    coins(l, v(29.5, 8.4, -3.0), Vec3::X * 1.4, 3);
    coins(l, v(20.5, 4.3, 14.5), Vec3::Z * 2.0, 3);
    coins(l, v(31.0, 6.5, 13.0), Vec3::Z * 2.0, 4);
    l.add_fruit(v(8.0, 2.2, 20.0), true);
    doorway(l, MEMORY + 44.0, depth, 0.0, WALL_HEIGHT, Look::Prop);
    bridge(l);
    towers(l);
    lanes(l);
    for x in [73.0, 100.0] {
        doorway(l, OLD + x, depth, 0.0, WALL_HEIGHT, Look::Prop);
    }
    let old = |x: f32, y: f32, z: f32| Vec3::new(OLD + x, y, z);
    l.floor_mut().camps.extend([v(10.0, 0.0, 3.0), v(40.0, 0.0, 3.0), old(70.2, 0.0, 4.4), old(76.0, 0.0, 0.8), old(103.0, 0.0, -5.4), old(121.0, 0.0, 4.5)]);
    let (low, high) = (|x: f32| v(x, -20.0, -DEPTH), |x: f32| v(x, SKY, DEPTH));
    l.lower(v(-0.5, 1.0, 0.0), HEDGE);
    // 정원은 등 뒤에서, 고리로 넘는 화단은 올려다보며. 태엽 다리는 비스듬히, 두 탑은 무대처럼 앞에서, 온실의 두 갈래 길은 지도처럼.
    l.zone(low(23.0), high(28.6), View::climb(Vec3::X));
    l.zone(low(-1.0), high(46.0).with_z(YARDS_END), View::behind(Vec3::X));
    l.zone(low(46.0), high(71.0), View::Chase { way: Way::Line(Vec3::new(0.75, 0.0, -0.66).normalize()), shot: Shot { back: 14.0, up: 7.0, ahead: 3.0, ..FOLLOW } });
    l.zone(low(71.0), high(97.0), View::far(Vec3::NEG_Z, 17.0, 6.0, 3.0));
    l.zone(low(97.0), high(126.0), View::Chase { way: Way::Line(Vec3::NEG_Z), shot: Shot { ahead: 2.5, ..TILTED } });
}

/// 태엽 다리. 승강기로 탑에 올라 톱니를 피하고 크게 뛰어내린다.
fn bridge(l: &mut Level) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(OLD + x, y, z);
    l.wall(v(57.0, 0.0, -DEPTH), v(61.0, DAM, 3.0), Look::Prop);
    l.wall(v(57.0, -2.0, 3.0), v(61.0, 0.8, DEPTH), Look::Hedge);
    unseen(l, v(57.0, 0.8, 3.0), v(61.0, SKY, DEPTH));
    l.mover(v(54.8, 0.3, 0.6), v(54.8, 6.0, 0.6), Vec2::splat(3.2), 7.0, 0.0);
    l.mover(v(52.4, 0.3, -4.6), v(55.0, 6.0, -4.6), Vec2::splat(2.6), 7.0, 0.5);
    blade(l, v(50.6, 0.9, -5.5), v(50.6, 0.9, 5.5), 4.0, 0.0, 0.9);
    blade(l, v(59.0, DAM + 0.9, -5.6), v(59.0, DAM + 0.9, 1.8), 3.4, 0.0, 0.8);
    sealed(l, OLD + 73.0, 0.0, 0.0, Element::Fire);
    l.add_fruit(v(48.8, 0.8, 5.0), false);
    coins(l, v(62.4, 10.4, 0.0), Vec3::new(1.6, -0.9, 0.0), 4);
}

/// 두 탑. 1P는 새싹으로, 2P는 상자가 켠 바람으로 올라 함께 밟는다.
fn towers(l: &mut Level) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(OLD + x, y, z);
    l.wall(v(78.0, 0.0, -DEPTH), v(82.0, LOW_TOWER, -3.0), Look::Prop);
    l.wall(v(92.0, 0.0, -DEPTH), v(96.0, HIGH_TOWER, -3.0), Look::Prop);
    l.sprout(v(76.2, 0.4, -4.6), 5.0, Vec2::splat(2.4));
    l.switch(SwitchKind::Plate, LIFT, v(77.0, 0.0, 3.6));
    l.add_crate(LIFT, v(84.5, 0.6, 4.2));
    wind(l, v(88.0, 0.0, 0.5), 2.0, 17.0, Some(LIFT));
    l.switch(SwitchKind::Plate, TOWERS, v(80.0, LOW_TOWER, -5.0));
    let solo_pos = v(96.5, 0.0, 3.4);
    l.switches.push(Switch { kind: SwitchKind::Plate, solo_pos, ..bell(TOWERS, v(94.0, HIGH_TOWER, -5.0), None) });
    l.shut(OLD + 100.0, TOWERS);
    l.add_enemy(EnemyKind::Chaser, v(87.0, 0.6, -3.5), Vec3::Z);
    l.add_fruit(v(90.0, 0.8, 5.0), true);
    coins(l, v(81.3, LOW_TOWER + 0.7, -6.2), Vec3::Z * 1.2, 2);
    coins(l, v(92.8, HIGH_TOWER + 0.7, -6.2), Vec3::X * 1.2, 3);
}

/// 두 갈래 길. 막 너머의 문을 서로 열어 준다.
fn lanes(l: &mut Level) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(OLD + x, y, z);
    l.wall(v(104.0, 0.0, -0.1), v(120.0, WALL_HEIGHT, 0.1), Look::Barrier);
    unseen(l, v(104.0, WALL_HEIGHT, -0.1), v(120.0, SKY, 0.1));
    for x in [108.0, 118.0] {
        lane_doors(l, OLD + x);
    }
    l.seal(v(107.4, 0.0, -5.0), v(108.6, DOOR_HEIGHT, -2.0), Element::Wind);
    lane_gate(l, OLD + 108.0, 1.5, SOUTH);
    lane_gate(l, OLD + 118.0, -5.0, NORTH);
    l.seal(v(117.4, 0.0, 1.5), v(118.6, DOOR_HEIGHT, 4.5), Element::Fire);
    l.wall(v(110.0, SHELF - 0.6, -DEPTH), v(116.6, SHELF, -4.4), Look::Prop);
    seed(l, v(111.0, 1.35, -2.4));
    seed(l, v(114.2, 3.55, -2.4));
    l.switch(SwitchKind::Plate, SOUTH, v(114.6, SHELF, -5.8));
    l.switch(SwitchKind::Plate, NORTH, v(113.5, 0.0, 3.6));
    l.add_enemy(EnemyKind::Chaser, v(114.5, 0.6, 3.8), Vec3::Z);
    l.add_fruit(v(103.5, 0.8, 5.0), false);
    l.add_fruit(v(121.0, 0.8, -5.0), true);
    coins(l, v(111.0, SHELF + 0.7, -5.8), Vec3::X * 1.4, 2);
}

/// 막으로 나뉜 두 길을 가로막는 벽. 남쪽은 카메라를 가리지 않게 낮다.
fn lane_doors(l: &mut Level, x: f32) {
    let v = Vec3::new;
    let (a, b) = (x - 0.4, x + 0.4);
    for (from, to) in [(-DEPTH, -5.0), (-2.0, 0.0)] {
        l.wall(v(a, 0.0, from), v(b, WALL_HEIGHT, to), Look::Prop);
    }
    l.wall(v(a, DOOR_HEIGHT, -5.0), v(b, WALL_HEIGHT, -2.0), Look::Prop);
    unseen(l, v(a, WALL_HEIGHT, -DEPTH), v(b, SKY, 0.0));
    for (from, to) in [(0.0, 1.5), (4.5, DEPTH)] {
        l.wall(v(a, 0.0, from), v(b, 0.8, to), Look::Hedge);
        unseen(l, v(a, 0.8, from), v(b, SKY, to));
    }
    unseen(l, v(a, DOOR_HEIGHT, 1.5), v(b, SKY, 4.5));
}

/// 한쪽 길의 문. 한 번 열리면 닫히지 않는다.
fn lane_gate(l: &mut Level, x: f32, z: f32, group: usize) {
    let v = Vec3::new;
    let block = l.wall(v(x - 0.3, 0.0, z), v(x + 0.3, DOOR_HEIGHT, z + 3.0), Look::Gate(group));
    let closed = l.blocks[block].center;
    let open = closed - Vec3::Y * (DOOR_HEIGHT + 0.2);
    l.gates.push(Gate { group, block, closed, open, t: 0.0, latch: true, from: x - 0.5, to: x + 0.5, lane: 0.0 });
}

/// 눈의 둘레에서 `turn`번째 변의 자리. `s`는 모퉁이에서 간 거리(0~52), `w`는 길 가운데에서 바깥쪽으로의 거리다.
pub(super) fn round(turn: usize, s: f32, w: f32, y: f32) -> Vec3 {
    let [x, z] = [[s, 46.0 + w], [46.0 + w, 52.0 - s], [52.0 - s, 6.0 - w], [6.0 - w, s]][turn % 4];
    Vec3::new(EYE + x, y, z - 26.0)
}

/// `turn`번째 변을 달리는 쪽.
pub(super) fn heading(turn: usize) -> Vec3 {
    [Vec3::X, Vec3::NEG_Z, Vec3::NEG_X, Vec3::Z][turn % 4]
}

pub(super) fn ledge(turn: usize) -> f32 {
    if turn >= TURNS { 0.0 } else { TOP - FALL * turn as f32 }
}

/// 눈의 둘레: 폭풍의 눈을 돌며 모퉁이마다 뛰어내린다. 마지막 모퉁이에서는 20m를 떨어진다.
fn eye(l: &mut Level) {
    rim(l, SPANS[6], [-26.0, 26.0]);
    let v = |x: f32, y: f32, z: f32| Vec3::new(EYE + x, y, z);
    unseen(l, v(12.0, PIT, -14.0), v(40.0, SKY, 14.0));
    let place = |l: &mut Level, turn: usize, [from, to]: [f32; 2]| {
        let (a, b) = (round(turn, from, -6.0, 0.0), round(turn, to, 6.0, 0.0));
        isle(l, [a.x.min(b.x), a.x.max(b.x)], [a.z.min(b.z), a.z.max(b.z)], ledge(turn));
    };
    for (turn, spans) in [
        &[[0.0, 40.0]][..],
        &[[0.0, 14.0], [20.0, 26.0], [32.0, 40.0]],
        &[[0.0, 20.0], [30.0, 40.0]],
        &[[0.0, 40.0]],
        &[[0.0, 13.0], [34.0, 40.0]],
        &[[0.0, 14.0], [31.0, 40.0]],
        &[[0.0, 40.0]],
        &[[0.0, 22.0]],
    ]
    .into_iter()
    .enumerate()
    {
        let y = ledge(turn);
        spans.iter().for_each(|&span| place(l, turn, span));
        if turn < TURNS {
            // 소용돌이가 발밑을 받친다. 떨어져도 뛰어 돌아온다.
            let (a, b) = (round(turn, 12.0, -6.0, y - CATCH - 0.5), round(turn, 40.0, 6.0, y - CATCH));
            unseen(l, a.min(b), a.max(b));
            l.net([a.x.min(b.x), a.x.max(b.x)], [a.z.min(b.z), a.z.max(b.z)], y - CATCH + 0.02);
        }
    }
    // 온 쪽으로 거꾸로 나가면 세 바퀴 아래의 길로 떨어진다. 모퉁이의 턱과 받치는 바닥의 뒤끝을 막는다.
    for turn in 0..TURNS {
        let catch = ledge(turn) - CATCH - 0.5;
        for (s, low, high) in [(11.4, catch, ledge(turn) - 0.5), (39.4, ledge(turn + 1) - 1.0, catch)] {
            let (a, b) = (round(turn, s, -6.0, low), round(turn, s + 0.6, 6.0, high));
            l.wall(a.min(b), a.max(b), Look::Prop);
        }
    }
    // 처음 모퉁이에는 온 길이 없다.
    let (a, b) = (round(3, 39.4, -6.0, TOP - 1.0), round(3, 40.0, 6.0, TOP));
    l.wall(a.min(b), a.max(b).with_y(TOP + 0.8), Look::Hedge);
    unseen(l, a.min(b).with_y(TOP + 0.8), a.max(b).with_y(SKY));
    let up = |turn: usize, s: f32, w: f32, rise: f32| round(turn, s, w, ledge(turn) + rise);
    for (turn, s, seconds, phase) in [(0, 26.0, 4.2, 0.0), (6, 18.0, 3.8, 0.0), (6, 29.0, 3.8, 0.5)] {
        blade(l, up(turn, s, -4.8, 0.9), up(turn, s, 4.8, 0.9), seconds, phase, 1.0);
    }
    curtain(l, up(2, 25.0, 0.0, -CATCH), heading(2), [12.0, 13.0]);
    for (n, s) in [18.0, 25.0, 32.0].into_iter().enumerate() {
        for w in [-3.0, 3.0] {
            stone(l, up(3, s, w, 9.0), ledge(3), n as u32 * 66 + if w > 0.0 { 100 } else { 0 });
        }
    }
    for s in [20.0, 28.5] {
        hook(l, up(4, s, 0.0, 6.0), None);
    }
    l.mover(up(5, 18.0, 0.0, 0.0), up(5, 27.0, 0.0, 0.0), Vec2::splat(4.4), 6.0, 0.0);
    l.add_enemy(EnemyKind::Chaser, up(0, 16.0, 2.0, 0.6), Vec3::Z);
    l.add_enemy(EnemyKind::Spiky, up(5, 36.0, 0.0, 0.6), Vec3::X);
    for (turn, s, big) in [(1, 6.0, false), (3, 5.0, true), (5, 5.0, false), (6, 8.0, true), (7, 5.0, true)] {
        l.add_fruit(up(turn, s, 3.0, 0.8), big);
    }
    for (turn, s, rise, count) in [(1, 17.0, 2.6, 1), (1, 29.0, 2.6, 1), (2, 23.0, 2.6, 2), (4, 17.0, 4.6, 3), (5, 21.0, 2.8, 2)] {
        coins(l, up(turn, s, 0.0, rise), heading(turn) * 4.0, count);
    }
    coins(l, up(7, 6.0, 0.0, 14.0), Vec3::NEG_Y * 3.0, 4);
    l.floor_mut().camps.extend([up(0, 9.0, 3.0, 0.0), up(2, 7.0, 3.0, 0.0), up(4, 6.0, 3.0, 0.0), up(6, 7.0, 3.0, 0.0), up(7, 9.0, 3.0, 0.0)]);
    // 폭풍의 눈을 안쪽에 두고 뒤에서 따라 돈다. 마지막에는 20m 아래를 내려다보며 떨어진다.
    l.zone(v(-1.0, 4.0, -27.0), v(18.0, 26.0, -13.0), View::Chase { way: Way::Line(Vec3::Z), shot: Shot { back: 6.0, up: 8.0, ..DIVE } });
    l.zone(v(-1.0, -20.0, -27.0), v(13.0, 4.0, 1.0), View::behind(Vec3::Z));
    l.zone(v(-1.0, -20.0, -27.0), v(53.0, SKY, 27.0), View::Chase { way: Way::Round { axis: v(26.0, 0.0, 0.0), turn: -0.85 }, shot: Shot { back: 13.0, up: 5.5, lens: 62.0, solid: false, ..ORBIT } });
}

/// 돌아가는 길: 무너지는 안뜰을 400m 넘게 달린다. 가시밭은 공을 타야만 지난다.
fn way(l: &mut Level) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(WAY + x, y, z);
    let span = |from: f32, to: f32| [WAY + from, WAY + to];
    let [north, south] = DEEP;
    let mut from = 0.0;
    for [start, end] in [[72.0, 82.0], [146.0, 149.0], [165.0, 168.0], [208.0, 230.0], [352.0, 380.0], [430.0, 430.0]] {
        l.ground(span(from, start), DEEP);
        from = end;
    }
    l.fence(SPANS[7], DEEP, [10.0, 10.0, 1.4, HEDGE]);

    // 무너지는 안뜰: 울타리를 넘고 돌을 피한다.
    for x in [20.0, 34.0] {
        l.wall(v(x - 0.4, 0.0, north), v(x + 0.4, 0.8, south), Look::Hedge);
    }
    for (n, x) in [44.0, 52.0, 60.0].into_iter().enumerate() {
        for z in [-4.0, 0.0, 4.0] {
            stone(l, v(x, 13.0, z), 0.0, n as u32 * 50 + (z + 4.0) as u32 * 16);
        }
    }
    blade(l, v(92.0, 1.1, -6.0), v(92.0, 1.1, 6.0), 4.0, 0.0, 1.2);
    blade(l, v(102.0, 1.1, -6.0), v(102.0, 1.1, 6.0), 4.0, 0.5, 1.2);

    // 꼭 타야 하는 공
    l.add_nest(EnemyKind::Chaser, v(118.0, 0.6, 4.0), Vec3::Z);
    l.bramble(span(127.0, 183.0), DEEP, 0.0);

    // 폭풍: 고리로 날거나 발판을 타고 섬에 올라 수정을 깨고 나간다.
    isle(l, span(216.0, 225.0), [-3.5, 3.5], ISLE);
    l.mover(v(210.4, 0.0, 0.0), v(214.0, 1.4, 0.0), Vec2::splat(3.2), 6.0, 0.0);
    hook(l, v(213.0, 6.6, 0.0), None);
    hook(l, v(228.5, 8.0, 0.0), None);
    curtain(l, v(221.0, ISLE, 0.0), Vec3::X, [16.0, 14.0]);
    unseen(l, v(220.6, ISLE + 14.0, north), v(221.4, SKY, south));
    unseen(l, v(220.6, PIT, north), v(221.4, ISLE - 1.0, south));
    blade(l, v(227.2, -3.0, 0.0), v(227.2, 5.0, 0.0), 3.6, 0.0, 1.0);

    // 무너진 탑: 갱을 차고 올라 지붕에서 지붕으로 뛴다.
    l.wall(v(246.6, 3.0, north), v(247.2, RUIN - 0.7, south), Look::Prop);
    l.wall(v(236.0, RUIN - 0.7, north), v(247.4, RUIN, south), Look::Prop);
    unseen(l, v(246.6, RUIN, north), v(247.2, SKY, south));
    l.rough(WAY + 247.4, 1.0, [3.0, RUIN], DEEP);
    l.rough(WAY + 252.0, -1.0, [0.0, RUIN], DEEP);
    l.wall(v(252.2, 0.0, north), v(264.0, RUIN, south), Look::Prop);
    for (x, y) in [(273.0, RUIN - 2.5), (284.0, RUIN - 5.5), (295.0, RUIN - 9.0)] {
        l.slab(v(x, y, 0.0), Vec2::new(5.0, 16.0), Look::Prop);
    }
    blade(l, v(258.0, RUIN + 0.9, -5.0), v(258.0, RUIN + 0.9, 5.0), 3.6, 0.0, 0.9);

    // 마지막 질주: 달리면서 대롱을 바꿔 쇠문과 먹구름을 연다.
    for (x, element) in [(316.0, Element::Fire), (338.0, Element::Wind)] {
        doorway(l, WAY + x, DEEP, 0.0, 9.0, Look::Unseen);
        sealed(l, WAY + x, 0.0, 0.0, element);
    }
    for x in [358.5, 368.0] {
        hook(l, v(x, 6.4, 0.0), None);
    }
    curtain(l, v(392.0, 0.0, 0.0), Vec3::X, [16.0, 9.0]);
    unseen(l, v(391.6, 9.0, north), v(392.4, SKY, south));
    for (n, x) in [400.0, 407.0].into_iter().enumerate() {
        for z in [-3.0, 3.0] {
            stone(l, v(x, 13.0, z), 0.0, n as u32 * 60 + if z > 0.0 { 100 } else { 0 });
        }
    }

    for (kind, at) in [(EnemyKind::Chaser, v(28.0, 0.6, 2.0)), (EnemyKind::Spiky, v(238.0, 0.6, 0.0)), (EnemyKind::Spiky, v(326.0, 0.6, 0.0)), (EnemyKind::Chaser, v(385.0, 0.6, 3.0))] {
        l.add_enemy(kind, at, Vec3::Z);
    }
    for (x, y, z, big) in [
        (12.0, 0.8, 5.0, false),
        (68.0, 0.8, -3.0, false),
        (110.0, 0.8, -4.0, true),
        (190.0, 0.8, 2.0, false),
        (204.0, 0.8, 0.0, true),
        (262.0, RUIN + 0.8, 0.0, true),
        (306.0, 0.8, 3.0, true),
        (348.0, 0.8, -3.0, false),
        (416.0, 0.8, 0.0, true),
        (420.0, 0.8, -4.0, true),
    ] {
        l.add_fruit(v(x, y, z), big);
    }
    for (from, step, count) in [
        (v(46.0, 0.7, 2.0), Vec3::X * 7.0, 3),
        (v(77.0, 2.8, 0.0), Vec3::X * 1.6, 2),
        (v(136.0, 2.2, 0.0), Vec3::X * 9.0, 5),
        (v(249.7, 5.0, 0.0), Vec3::Y * 3.0, 3),
        (v(268.5, RUIN + 1.6, 0.0), Vec3::new(11.0, -2.8, 0.0), 3),
        (v(363.0, 6.6, 0.0), Vec3::X * 9.0, 2),
    ] {
        coins(l, from, step, count);
    }
    l.floor_mut().camps.extend([(9.0, 0.0, -3.0), (86.0, 0.0, 4.0), (112.0, 0.0, -5.0), (196.0, 0.0, 3.0), (243.0, 0.0, 3.0), (303.0, 0.0, 3.0), (345.0, 0.0, 4.0), (421.0, 0.0, 3.0)].map(|(x, y, z)| v(x, y, z)));
    let (low, high) = (|x: f32| v(x, -20.0, north), |x: f32| v(x, SKY, south));
    l.lower(v(-0.5, 1.0, 0.0), HEDGE);
    let dash = View::Chase { way: Way::Line(Vec3::X), shot: Shot { lens: 68.0, ..BEHIND } };
    // 공을 타는 동안은 조금 높은 데서 공 너머를 본다. 뒤의 들보를 지난 다음에 올라간다. 뒤쫓는 것은 없고, 뛰어넘을 틈이 앞에 있다.
    l.zone(low(125.0), high(186.0), View::Chase { way: Way::Line(Vec3::X), shot: Shot { back: 11.0, up: 6.5, aim: 0.0, lens: 68.0, ..BEHIND } });
    // 폭풍을 건너고 무너진 탑을 차고 오르는 동안만 옆에서 본다.
    // 지붕에서 지붕으로 뛰어내리는 동안은 높이 떠서, 등 뒤의 지붕이 사람을 가리지 않고 내려설 곳이 보인다.
    l.zone(low(264.0), v(298.0, 3.5, south), View::Chase { way: Way::Line(Vec3::X), shot: Shot { up: 2.4, ..BEHIND } });
    l.zone(v(253.5, -20.0, north), high(312.0), View::Chase { way: Way::Line(Vec3::X), shot: Shot { back: 10.0, up: 8.0, aim: 0.0, ..BEHIND } });
    l.zone(low(186.0), high(253.5), View::side(Vec3::NEG_Z, Vec3::ZERO));
    l.zone(low(-1.0), high(431.0), dash);
}
