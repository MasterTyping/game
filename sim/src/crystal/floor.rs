//! 수정 온실의 배치: 앞마당과 일곱 방과 반짝의 무대. 방마다 자리는 그 방의 서쪽 끝에서 잰다.
//!
//! 앞마당 → 계단 폭포 → 커튼 회랑 → 네 유리 갱 → 달과 해의 집 → 바닥 밑의 바닥 → 빗물 수로 → 장미 다리 → 앞마당 → 무대

use std::f32::consts::FRAC_PI_2;

use glam::{Quat, Vec2, Vec3};

use super::{ballroom, whale};
use crate::camera::{BEHIND, FALL, FRONT, SECTION, Shot, TILTED, View, Way};
use crate::castle::{Blade, Drop, HEDGE, Place, Wind};
use crate::level::{Block, EnemyKind, Hook, Lesson, Level, Look, SwitchKind};
use crate::rooms::{Bot, bell, plate, sign, sign_to, slide};
use crate::rpg::{Element, Skill, Ware};
use crate::{Input, World};

/// 앞마당은 무대 바로 서쪽이고, 나머지 방은 가는 차례대로 더 서쪽에 있다.
pub const SPANS: [[f32; 2]; 9] = [
    [-1060.0, -894.0],
    [-852.0, -682.0],
    [-640.0, -500.0],
    [-458.0, -402.0],
    [-360.0, -304.0],
    [-262.0, -112.0],
    [-70.0, -42.0],
    [0.0, 108.0],
    ballroom::SPAN,
];
/// `SPANS`에서 방의 번호.
pub const ROSE: usize = 0;
pub const RAIN: usize = 1;
pub const UNDER: usize = 2;
pub const MOON: usize = 3;
pub const GLASS: usize = 4;
pub const CURTAIN: usize = 5;
pub const FALLS: usize = 6;
pub const YARD: usize = 7;
pub const STAGE: usize = 8;

const WIDE: [f32; 2] = [-8.0, 8.0];
const NARROW: [f32; 2] = [-5.0, 5.0];
/// 빗물 수로와 장미 다리.
pub const BROAD: [f32; 2] = [-13.0, 13.0];
/// 커튼 회랑의 아래층. 위층은 그 위에 매달린 좁은 다리다.
pub const NAVE: [f32; 2] = [-14.0, 14.0];
/// 달과 해의 집과 계단 폭포의 남북 끝.
const HOUSE: [f32; 2] = [-24.0, 24.0];
const LONG: [f32; 2] = [-78.0, 78.0];

// 스위치의 번호. 같은 색으로 그린다.
const WIND: usize = 0;
/// 앞마당의 동쪽과 무대로 가는 문.
const CROWN: usize = 1;
/// 두 유리 갱의 뚜껑. 저마다 옆 갱에서 연다.
const LIDS: [usize; 2] = [2, 3];
/// 밟으면 한동안 달이 뜨는 두 발판. 뒤의 것은 첫 종을 울린 다음에야 듣는다.
const DIALS: [usize; 2] = [6, 10];
/// 해문의 색.
const SUN: usize = 4;
const KEY: usize = 5;
const PANE: usize = 9;
const DASH: usize = 20;
const HOOK: usize = 21;
/// 장미 다리의 꽃잎. 앞의 발판이 두 장 뒤의 꽃잎을 피운다.
const PETALS: usize = 30;
const RUN: usize = 5;
const PETAL: f32 = 8.0;
/// 지면 가라앉는 깊이. 그물보다 넉넉히 낮아야 그물이 떨어진 사람을 받는다.
const SUNK: f32 = 7.0;
/// 꽃잎이 피어 있는 틱.
const BLOOM_TICKS: u32 = 240;
/// 달이 떠 있는 틱.
const MOON_TICKS: u32 = 600;

/// 새싹의 방, 자리, 다 자란 높이.
const BUDS: [(usize, Vec3, f32); 9] = [
    (YARD, Vec3::new(17.0, 0.4, 0.0), 5.0),
    (FALLS, Vec3::new(14.0, 24.4, -33.0), 29.0),
    (FALLS, Vec3::new(9.0, 0.4, 67.0), 3.2),
    (CURTAIN, Vec3::new(80.5, 12.4, 0.0), 17.0),
    (GLASS, Vec3::new(23.5, 12.4, 0.0), 21.8),
    (GLASS, Vec3::new(32.5, 12.4, 0.0), 21.8),
    (ROSE, Vec3::new(15.0, 0.4, 0.0), 5.0),
    (ROSE, Vec3::new(33.0, 7.6, 0.0), 12.2),
    (ROSE, Vec3::new(51.0, 14.8, 0.0), 19.4),
];
/// 장미 다리에서 새싹이 있어야 오르는 화단의 서쪽 끝, 동쪽 끝, 높이.
const STEPS: [[f32; 3]; 3] = [[18.0, 30.0, 7.2], [36.0, 48.0, 14.4], [54.0, 62.0, 21.6]];
const BRIDGE: f32 = 21.6;
/// 공을 타고 달릴 때. 넓은 렌즈가 빠르게 느끼게 하고, 조금 높아 앞의 구멍과 톱니가 보인다.
const RACE: Shot = Shot { up: 5.2, lens: 70.0, ..BEHIND };
/// 꽃잎 다섯 장이 시작하는 두 곳.
const RUNS: [f32; 2] = [62.0, 112.0];

/// 방의 서쪽 끝에서 잰 자리.
pub fn at(room: usize, x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(SPANS[room][0] + x, y, z)
}

fn along(room: usize, [west, east]: [f32; 2]) -> [f32; 2] {
    [SPANS[room][0] + west, SPANS[room][0] + east]
}

pub(crate) fn level() -> Level {
    let mut l = Level::rooms(Place::Crystal, &SPANS, ballroom::EXIT);
    yard(&mut l);
    falls(&mut l);
    curtains(&mut l);
    glass(&mut l);
    moon(&mut l);
    under(&mut l);
    rain(&mut l);
    rose(&mut l);
    // 구역이 없어 보스를 비추는 화면을 쓴다.
    ballroom::build(&mut l);
    for (room, low, high) in BUDS {
        l.sprout(at(room, low.x, low.y, low.z), high, Vec2::splat(3.2));
    }

    let (east, west, south) = (Vec3::X, Vec3::NEG_X, Vec3::Z);
    for (from, to, group) in [
        ((at(YARD, 60.0, 0.0, -6.6), south), (at(FALLS, 14.0, 30.0, -76.6), south), None),
        ((at(FALLS, 26.6, 0.0, 70.0), west), (at(CURTAIN, 3.0, 0.0, 0.0), east), None),
        ((at(CURTAIN, 8.0, 12.0, -1.6), south), (at(GLASS, 3.0, 0.0, 0.0), east), None),
        ((at(GLASS, 28.0, 36.0, -1.6), south), (at(MOON, 3.0, 0.0, 0.0), east), None),
        ((at(MOON, 38.0, 0.0, -2.4), Vec3::NEG_Z), (at(UNDER, 5.0, 36.0, -1.6), south), Some(KEY)),
        ((at(UNDER, 135.5, 0.0, -1.6), south), (at(RAIN, 7.5, 0.0, -5.6), south), None),
        ((at(RAIN, 167.0, 0.0, 0.0), west), (at(ROSE, 7.0, 0.0, -5.6), south), None),
        ((at(ROSE, 163.0, BRIDGE, 0.0), west), (at(YARD, 94.0, 12.0, -6.6), south), None),
        ((at(YARD, 104.0, 0.0, -6.6), south), (ballroom::door(), south), Some(CROWN)),
    ] {
        l.passage([from, to], None, group);
    }
    l
}

const fn chase(dir: Vec3, shot: Shot) -> View {
    View::Chase { way: Way::Line(dir), shot }
}

/// 바닥부터 `top`까지 메운 화단. 떨어진 사람이 속으로 들어가지 않게 얹지 않고 채운다.
fn bed(l: &mut Level, [west, east]: [f32; 2], [north, south]: [f32; 2], top: f32) {
    l.blocks.push(Block {
        center: Vec3::new((west + east) / 2.0, top / 2.0 - 1.0, (north + south) / 2.0),
        half: Vec3::new((south - north) / 2.0, top / 2.0 + 1.0, (east - west) / 2.0),
        rot: Quat::from_rotation_y(-FRAC_PI_2),
        look: Look::Floor,
    });
}

fn deck(l: &mut Level, [west, east]: [f32; 2], [north, south]: [f32; 2], y: f32) {
    l.slab(Vec3::new((west + east) / 2.0, y, (north + south) / 2.0), Vec2::new(east - west, south - north), Look::Prop);
}

/// 남북을 모두 막는 수정 커튼과, 깨진 뒤에도 남아 넘어가지 못하게 하는 위쪽. 넓으면 부딪힌 폭만 깨진다.
fn curtain(l: &mut Level, x: f32, [north, south]: [f32; 2], [low, high, sky]: [f32; 3]) {
    let folds = ((south - north) / 10.0).ceil();
    let wide = (south - north) / folds / 2.0;
    for n in 0..folds as u32 {
        l.blocks.push(Block {
            center: Vec3::new(x, (low + high) / 2.0, north + wide * (n as f32 * 2.0 + 1.0)),
            half: Vec3::new(wide, (high - low) / 2.0, 0.5),
            rot: Quat::from_rotation_y(FRAC_PI_2),
            look: Look::Crystal,
        });
    }
    l.wall(Vec3::new(x - 0.4, high, north), Vec3::new(x + 0.4, sky, south), Look::Unseen);
}

fn coins(l: &mut Level, from: Vec3, step: Vec3, count: u32) {
    l.floor_mut().coins.extend((0..count).map(|i| from + step * i as f32));
}

fn blade(l: &mut Level, from: Vec3, to: Vec3, period: u32, phase: f32, radius: f32) {
    l.floor_mut().blades.push(Blade { from, to, period, phase, radius, lamp: None, frost: Default::default() });
}

fn stone(l: &mut Level, top: Vec3, floor: f32, late: u32) {
    l.floor_mut().drops.push(Drop { top, floor, period: 240, late, lamp: false, when: None, on: false, frost: Default::default() });
}

/// 앞마당. 새싹을 타고 담을 넘어 첫 문으로 가고, 장미 다리에서 테라스로 돌아와 동쪽을 연다.
fn yard(l: &mut Level) {
    let v = Vec3::new;
    let [north, south] = WIDE;
    l.chamber(SPANS[YARD], WIDE, [14.0, 14.0, 14.0, HEDGE]);
    bed(l, [20.0, 24.5], WIDE, 7.2);
    // 숨은 발판으로 오르는 동전 선반
    l.wall(v(1.0, 6.4, north), v(5.5, 6.9, -5.2), Look::Prop);
    l.slab(v(7.7, 1.4, -6.2), Vec2::splat(2.2), Look::Ghost);
    coins(l, v(1.7, 7.7, -6.6), Vec3::X * 1.1, 4);
    coins(l, v(21.0, 8.0, 0.0), Vec3::X * 1.3, 3);
    // 금빛 문의 단서: 벽 앞에서 끝나는 동전 줄
    l.hidden_shop(v(33.0, 0.0, -6.8), &[(Ware::Lens, 5), (Ware::Boots, 10), (Ware::Basket, 15), (Ware::Cake, 30)]);
    coins(l, v(33.0, 0.8, 1.5), Vec3::NEG_Z * 1.8, 4);
    l.add_enemy(EnemyKind::Chaser, v(29.0, 0.6, 3.0), Vec3::Z);

    // 보물: 유리 상자 안의 발판에는 던진 상자만 닿고, 그 바람을 새가 탄다. 나중에는 고리로도 오른다.
    let case = v(43.0, 0.0, -6.0);
    for (from, to) in [
        (v(-1.9, 0.0, 1.7), v(1.9, 7.5, 1.9)),
        (v(-1.9, 0.0, -2.0), v(-1.7, 7.5, 1.7)),
        (v(1.7, 0.0, -2.0), v(1.9, 7.5, 1.7)),
        // 날던 2P가 빠지면 나올 수 없으므로 뚜껑을 덮는다.
        (v(-1.9, 7.3, -2.0), v(1.9, 7.5, 1.9)),
    ] {
        l.wall(case + from, case + to, Look::Barrier);
    }
    l.switch(SwitchKind::Plate, WIND, case);
    l.add_crate(WIND, v(38.5, 0.6, 4.5));
    l.floor_mut().winds.push(Wind { pos: v(43.5, 0.0, 1.5), radius: 2.0, height: 14.0, group: Some(WIND), on: false, anyone: false });
    l.wall(v(47.0, 9.5, north), v(54.5, 10.0, -4.5), Look::Prop);
    l.hooks.push(Hook { pos: v(50.5, 14.0, -3.0), group: None });
    coins(l, v(48.5, 10.8, -6.0), Vec3::X * 1.5, 4);
    l.add_fruit(v(53.8, 10.8, -7.0), true);

    // 동쪽은 테라스에서 종을 울려야 이어진다.
    let gate = |l: &mut Level, from: Vec3, to: Vec3, look| l.wall(from, to, look);
    gate(l, v(67.6, 0.0, north), v(68.4, 14.0, -2.0), Look::Prop);
    gate(l, v(67.6, 4.0, -2.0), v(68.4, 14.0, 2.0), Look::Prop);
    gate(l, v(67.6, 0.0, 2.0), v(68.4, HEDGE, south), Look::Hedge);
    gate(l, v(67.6, HEDGE, 2.0), v(68.4, 14.0, south), Look::Unseen);
    gate(l, v(67.6, 14.0, north), v(68.4, 60.0, south), Look::Unseen);
    let block = gate(l, v(67.6, 0.0, -2.0), v(68.4, 4.0, 2.0), Look::Gate(CROWN));
    slide(l, CROWN, block, Vec3::NEG_Y * 4.2, true);
    deck(l, [80.0, 100.0], [north, -2.0], 12.0);
    l.switches.push(bell(CROWN, v(76.5, 13.6, -5.0), None));
    coins(l, v(78.0, 9.0, -4.0), v(-1.0, -2.4, 0.6), 4);
    l.add_enemy(EnemyKind::Spiky, v(88.0, 0.6, 2.0), Vec3::Z);

    for (x, z, big) in [(12.0, 5.5, false), (57.0, 5.0, true), (74.0, 5.0, false), (100.0, 5.5, true)] {
        l.add_fruit(v(x, 0.8, z), big);
    }
    sign_to(l, Lesson::Shoot, v(19.6, 5.4, 0.0), Vec3::X);
    l.floor_mut().camps.extend([v(5.0, 0.0, 3.0), v(56.0, 0.0, -3.0), v(97.0, 12.0, -4.5), v(101.0, 0.0, 2.0)]);
    l.lower(v(-0.5, 1.0, 0.0), HEDGE);
    // 동전 선반은 옆에서 보아야 숨은 발판과의 사이가 보인다.
    l.zone(v(-1.0, -20.0, north), v(9.5, 60.0, -4.9), View::follow(Vec3::NEG_Z));
    // 테라스에서는 종을 보고 서쪽으로 간다. 종 밑에 내려선 다음에야 북쪽의 문을 본다.
    l.zone(v(68.0, -20.0, north), v(80.0, 60.0, south), View::behind(Vec3::NEG_X));
    l.zone(v(80.0, 10.0, north), v(109.0, 60.0, south), View::behind(Vec3::NEG_X));
    l.zone(v(53.0, -20.0, north), v(109.0, 60.0, south), View::follow(Vec3::NEG_Z));
    l.zone(v(-1.0, -20.0, north), v(53.0, 60.0, south), View::behind(Vec3::X));
}

/// 계단 폭포. 북쪽 꼭대기에서 화면 쪽으로 30m를 내려온다.
fn falls(l: &mut Level) {
    let v = |x: f32, y: f32, z: f32| at(FALLS, x, y, z);
    let span = SPANS[FALLS];
    l.fence(span, LONG, [38.0, 38.0, 42.0, HEDGE]);
    l.ground(span, [60.0, 78.0]);
    for (from, to, top) in [(-78.0, -58.0, 30.0), (-58.0, -46.0, 27.0), (-46.0, -28.0, 24.0), (-28.0, -8.0, 20.0), (6.0, 20.0, 16.0)] {
        bed(l, span, [from, to], top);
    }
    for (y, z) in [(30.0, -66.0), (27.0, -52.0)] {
        l.wall(v(0.0, y, z - 0.4), v(28.0, y + 0.8, z + 0.4), Look::Hedge);
    }
    // 유리 둑: 앞이 비쳐 보이고, 새싹이 있어야 넘는다.
    l.wall(v(0.0, 24.0, -29.0), v(28.0, 31.2, -28.0), Look::Barrier);
    l.add_enemy(EnemyKind::Spiky, v(14.0, 24.6, -40.0), Vec3::X);
    // 물보라와 함께 떨어지는 돌. 하나씩 어긋나 늘 한 줄은 비어 있다.
    for (n, x) in [7.0, 14.0, 21.0].into_iter().enumerate() {
        stone(l, v(x, 31.0, -17.0), 20.0, n as u32 * 80);
    }
    // 끊어진 물길. 연잎이 좌우로 오간다.
    l.mover(v(8.0, 18.0, -1.0), v(20.0, 18.0, -1.0), Vec2::splat(5.0), 6.0, 0.0);
    l.net(span, [-8.0, 6.0], 12.5);
    l.add_enemy(EnemyKind::Chaser, v(14.0, 16.6, 13.0), Vec3::X);
    // 물미끄럼: 달리면 저절로 빨라진다.
    let (drop, run) = (16.0f32, 40.0f32);
    let lean = Quat::from_rotation_x((drop / run).atan());
    l.blocks.push(Block { center: v(14.0, drop / 2.0, 40.0) - lean * Vec3::Y, half: Vec3::new(14.0, 1.0, drop.hypot(run) / 2.0), rot: lean, look: Look::Slope });
    let slope = |z: f32| drop * (1.0 - (z - 20.0) / run);
    for (z, phase) in [(33.0, 0.0), (47.0, 0.5)] {
        blade(l, v(4.0, slope(z) + 0.9, z), v(24.0, slope(z) + 0.9, z), 260, phase, 1.1);
    }
    for (x, z) in [(6.0, 26.0), (22.0, 38.0), (6.0, 50.0)] {
        coins(l, v(x, slope(z) + 1.0, z), Vec3::new(0.8, -1.0, 2.5), 3);
    }
    // 수련 연못: 자란 새싹에서만 닿는 선반
    l.wall(v(0.0, 6.5, 63.5), v(2.6, 7.0, 70.5), Look::Prop);
    coins(l, v(1.2, 7.8, 64.8), Vec3::Z * 1.5, 4);
    coins(l, v(12.0, 30.8, -62.0), Vec3::X * 2.0, 3);
    for (x, y, z, big) in [(24.0, 30.8, -70.0, false), (4.0, 20.8, -12.0, false), (24.0, 16.8, 16.0, false), (23.0, 0.8, 75.0, true)] {
        l.add_fruit(v(x, y, z), big);
    }
    sign_to(l, Lesson::Shoot, v(7.0, 28.6, -29.6), Vec3::Z);
    l.floor_mut().camps.extend([(30.0, -72.0), (24.0, -44.0), (20.0, -25.0), (16.0, 8.5)].map(|(y, z)| v(12.0, y, z)));
    l.floor_mut().camps.push(v(14.0, 0.0, 65.0));
    l.lower(v(14.0, 31.0, LONG[0] - 0.5), 30.8);
    // 다 내려오면 폭포를 돌아본다. 문이 있는 쪽으로 조금 튼다.
    l.zone(v(-1.0, -20.0, 63.0), v(29.0, 12.0, 79.0), View::far(Vec3::new(0.34, 0.0, -0.94).normalize(), 16.0, 5.5, 4.0));
    // 물미끄럼은 바닥이 기운 만큼 높이 떠서 끝까지 내려다본다.
    l.zone(v(-1.0, -20.0, 16.0), v(29.0, 60.0, 63.0), chase(Vec3::Z, Shot { up: 7.5, aim: -3.0, ..RACE }));
    // 문에서 막 나오면 눈이 문 너머에 있으므로, 문 위로 넘겨다본다.
    l.zone(v(-1.0, -20.0, LONG[0]), v(29.0, 60.0, -71.0), chase(Vec3::Z, Shot { back: 6.0, up: 12.0, ahead: 4.0, ..BEHIND }));
    // 단이 3m씩 꺼지므로 다음 단이 보이게 더 높이 선다.
    l.zone(v(-1.0, -20.0, LONG[0]), v(29.0, 60.0, 16.0), chase(Vec3::Z, Shot { back: 11.0, up: 6.5, aim: -1.0, ..BEHIND }));
}

/// 커튼 회랑. 아래층을 동쪽으로 뚫고 가서 위층을 서쪽으로 되돌아온다.
fn curtains(l: &mut Level) {
    let v = |x: f32, y: f32, z: f32| at(CURTAIN, x, y, z);
    let o = SPANS[CURTAIN][0];
    let [north, south] = NARROW;
    l.fence(SPANS[CURTAIN], NAVE, [30.0, 30.0, 34.0, HEDGE]);
    for span in [[0.0, 42.0], [52.0, 80.0], [89.0, 96.0], [104.0, 150.0]] {
        l.ground(along(CURTAIN, span), NAVE);
    }
    // 매달린 위층의 난간. 옆으로는 떨어지지 않는다. 갱은 예전처럼 좁다.
    for side in [-1.0f32, 1.0] {
        let wall = |l: &mut Level, x: [f32; 2], y: [f32; 2], z: [f32; 2], look: Look| {
            let z = z.map(|z| z * side);
            l.wall(v(x[0], y[0], z[0].min(z[1])), v(x[1], y[1], z[0].max(z[1])), look);
        };
        wall(l, [-1.0, 131.0], [11.4, 60.0], [5.0, 5.4], Look::Unseen);
        // 옆에서 볼 때 앞을 가리는 남쪽 것은 낮게만 보인다.
        wall(l, [131.0, 131.8], [0.0, 30.0], [5.0, 14.0], if side < 0.0 { Look::Prop } else { Look::Low(2.0) });
        wall(l, [131.0, 151.0], [0.0, 60.0], [5.0, 5.4], Look::Unseen);
        if side < 0.0 {
            wall(l, [131.8, 151.0], [0.0, 30.0], [5.0, 6.0], Look::Prop);
        }
        for x in [18.0, 29.0, 39.5, 56.0, 76.0, 107.0] {
            wall(l, [x - 0.6, x + 0.6], [0.0, 11.3], [4.6, 5.8], Look::Prop);
        }
        // 옆 복도의 높은 선반. 동전만 있고, 끝에서 가운데 길로 내려온다.
        let x = if side < 0.0 { [54.0, 78.0] } else { [105.0, 127.0] };
        wall(l, x, [0.0, 3.0], [10.5, 14.0], Look::Prop);
        coins(l, v(x[0] + 4.0, 3.8, side * 12.0), Vec3::X * 2.4, 7);
        blade(l, v(58.0, 0.9, side * 8.0), v(74.0, 0.9, side * 8.0), 260, 0.5, 0.9);
        for (n, x) in [116.0, 123.0].into_iter().enumerate() {
            stone(l, v(x, 10.4, side * 8.0), 0.0, n as u32 * 80 + 40);
        }
    }
    // 대시를 배우고 바로 뚫는다. 다음 것은 빈틈 위에 있다.
    l.switch(SwitchKind::Orb(Skill::Dash), DASH, v(14.0, 1.4, 0.0));
    for x in [22.0, 34.0, 47.0, 85.5, 100.5] {
        curtain(l, o + x, NAVE, [if (40.0..100.0).contains(&x) { -1.0 } else { 0.0 }, 11.0, 11.3]);
    }
    blade(l, v(58.0, 0.9, 0.0), v(74.0, 0.9, 0.0), 260, 0.0, 0.9);
    l.add_enemy(EnemyKind::Chaser, v(107.0, 0.6, 0.0), Vec3::X);
    for (n, x) in [113.0, 120.0, 127.0].into_iter().enumerate() {
        stone(l, v(x, 10.4, 0.0), 0.0, n as u32 * 80);
    }
    // 갱. 동쪽의 쇠문 뒤에는 숨은 방이 있다.
    l.wall(v(131.0, 3.0, north), v(131.8, 11.3, south), Look::Prop);
    l.rough(o + 132.0, 1.0, [3.0, 11.3], NARROW);
    l.wall(v(137.2, 3.2, north), v(138.0, 24.0, south), Look::Prop);
    l.wall(v(137.2, 24.0, north), v(138.0, 60.0, south), Look::Unseen);
    l.rough(o + 137.0, -1.0, [3.2, 16.0], NARROW);
    l.seal(v(137.2, 0.0, north), v(137.8, 3.2, south), Element::Fire);
    for y in [0.8, 1.9] {
        coins(l, v(141.0, y, 0.0), Vec3::X * 1.2, 3);
    }
    l.add_fruit(v(146.0, 0.8, 0.0), true);

    // 위층
    for span in [[91.0, 132.0], [30.0, 58.0], [0.0, 20.0]] {
        deck(l, along(CURTAIN, span), NARROW, 12.0);
    }
    l.wall(v(58.0, 11.3, north), v(72.0, 19.2, south), Look::Prop);
    // 짧은 숨으로 셋을 잇달아 깬다.
    for (x, low) in [(122.0, 12.0), (114.0, 12.0), (106.0, 12.0), (86.5, 11.3), (25.0, 9.0)] {
        curtain(l, o + x, NARROW, [low, 20.0, 60.0]);
    }
    for (span, top) in [([72.0, 91.0], 6.0), ([20.0, 30.0], 6.0)] {
        l.net(along(CURTAIN, span), NARROW, top);
    }
    for span in [[42.0, 52.0], [80.0, 89.0], [96.0, 104.0]] {
        l.net(along(CURTAIN, span), NAVE, -3.5);
    }
    // 갈고리는 탑보다 먼저 온 사람을 위한 것이다. 고리는 보물에만 쓴다.
    l.switch(SwitchKind::Orb(Skill::Hook), HOOK, v(52.0, 13.4, 0.0));
    l.hooks.push(Hook { pos: v(43.0, 21.0, 0.0), group: None });
    l.slab(v(36.5, 21.0, 0.0), Vec2::new(7.0, 10.0), Look::Prop);
    coins(l, v(34.0, 21.8, 0.0), Vec3::X * 1.4, 4);
    l.add_enemy(EnemyKind::Spiky, v(35.5, 12.6, 0.0), Vec3::X * 0.8);

    coins(l, v(45.4, 3.2, 0.0), Vec3::X * 1.6, 3);
    coins(l, v(62.0, 20.0, 0.0), Vec3::X * 1.6, 4);
    for (x, y, big) in [(39.0, 0.8, false), (77.0, 0.8, false), (129.0, 0.8, true), (98.0, 12.8, false), (16.0, 12.8, true)] {
        l.add_fruit(v(x, y, 0.0), big);
    }
    sign_to(l, Lesson::Dash, v(21.0, 5.9, 0.0), Vec3::X);
    sign_to(l, Lesson::Hook, v(44.0, 17.4, 0.0), Vec3::NEG_X);
    l.floor_mut().camps.extend([(6.5, 0.0), (54.5, 0.0), (105.5, 0.0), (127.5, 12.0), (55.0, 12.0), (14.0, 12.0)].map(|(x, y)| v(x, y, 2.0)));
    l.lower(v(-0.5, 1.0, 0.0), HEDGE);
    // 갱만 옆에서 본다. 뒤에서 다가가면 갱의 벽이 앞을 막으므로 아래층에서는 미리 돈다.
    l.zone(v(122.5, -20.0, NAVE[0]), v(128.5, 11.0, NAVE[1]), View::side(Vec3::NEG_Z, Vec3::ZERO));
    l.zone(v(128.5, -20.0, NAVE[0]), v(151.0, 60.0, NAVE[1]), View::side(Vec3::NEG_Z, Vec3::ZERO));
    l.zone(v(-1.0, 11.0, NAVE[0]), v(16.0, 60.0, NAVE[1]), View::follow(Vec3::NEG_Z));
    // 등 뒤의 문이 몸을 가리지 않게 옆에서 들어선다.
    l.zone(v(-1.0, -20.0, NAVE[0]), v(10.5, 11.0, NAVE[1]), chase(Vec3::NEG_Z, Shot { back: 9.0, up: 4.0, ..BEHIND }));
    l.zone(v(-1.0, 11.0, NAVE[0]), v(128.5, 60.0, NAVE[1]), View::behind(Vec3::NEG_X));
    // 위층에서 떨어진 사람을 받아 올리는 그물까지는 위층이다. 아래층에서 두 번 뛰어서는 닿지 않는 높이다.
    for gap in [[19.0, 31.0], [71.0, 92.0]] {
        l.zone(v(gap[0], 7.0, north), v(gap[1], 11.0, south), View::behind(Vec3::NEG_X));
    }
    l.zone(v(-1.0, -20.0, NAVE[0]), v(128.5, 11.0, NAVE[1]), View::behind(Vec3::X));
}

/// 네 유리 갱. 유리 한 장을 사이에 두고 나란히 36m를 오른다. 저마다 옆 사람의 뚜껑을 열고 새싹을 키운다.
fn glass(l: &mut Level) {
    let v = |x: f32, y: f32, z: f32| at(GLASS, x, y, z);
    let o = SPANS[GLASS][0];
    let [north, south] = NARROW;
    l.chamber(SPANS[GLASS], NARROW, [50.0, 50.0, 50.0, HEDGE]);
    l.wall(v(27.8, 3.0, north), v(28.2, 35.3, south), Look::Barrier);
    for (n, way) in [-1.0f32, 1.0].into_iter().enumerate() {
        // 유리에서 잰 거리로 두 갱을 마주 보게 놓는다.
        let x = |far: f32| 28.0 + way * far;
        let span = |a: f32, b: f32| [x(a).min(x(b)), x(a).max(x(b))];
        let wall = |l: &mut Level, a: f32, b: f32, [low, high]: [f32; 2], look| {
            let [west, east] = span(a, b);
            l.wall(v(west, low, north), v(east, high, south), look)
        };
        wall(l, 18.2, 19.2, [3.0, 50.0], Look::Prop);
        for high in [[3.0, 15.0], [24.0, 39.0]] {
            l.rough(o + x(18.0), -way, high, NARROW);
        }
        for high in [[3.0, 11.3], [27.0, 35.3]] {
            wall(l, 12.0, 12.8, high, Look::Prop);
            l.rough(o + x(13.0), way, high, NARROW);
        }
        for (a, b, y) in [(0.2, 13.0, 12.0), (8.0, 18.0, 24.0)] {
            deck(l, along(GLASS, span(a, b)), NARROW, y);
        }
        // 뚜껑. 둘이면 옆 갱의 종만 듣고, 혼자면 이쪽에도 같은 종이 있다.
        let lid = wall(l, 13.05, 17.95, [8.0, 8.6], Look::Gate(LIDS[n]));
        slide(l, LIDS[n], lid, Vec3::NEG_Z * 12.0, true);
        l.switches.push(bell(LIDS[n], v(x(-3.0), 4.8, 0.0), None));
        l.switches.last_mut().expect("방금 넣었다").solo_pos = v(x(3.0), 4.8, 0.0);
        blade(l, v(x(14.2), 31.0, 0.0), v(x(17.0), 31.0, 0.0), 180, n as f32 * 0.5, 0.7);
        coins(l, v(x(15.5), 4.0, 0.0), Vec3::Y * 2.0, 2);
        coins(l, v(x(4.5), 16.0, 0.0), Vec3::Y * 2.5, 2);
        l.add_fruit(v(x(22.0), 0.8, 0.0), n == 1);
        l.add_fruit(v(x(16.0), 24.8, 0.0), n == 0);
        l.floor_mut().camps.extend([v(x(10.5), 12.0, 2.0), v(x(10.5), 24.0, 2.0)]);
    }
    deck(l, along(GLASS, [15.0, 41.0]), NARROW, 36.0);
    l.floor_mut().camps.push(v(6.0, 0.0, 2.0));
    sign(l, Lesson::WallKick, v(5.0, 4.6, -4.2));
    // 유리 양쪽의 두 갱을 함께 자른 단면이다. 오를 곳이 보이게 몸을 화면 아래쪽에 둔다.
    l.zone(v(-1.0, -20.0, north), v(57.0, 60.0, south), View::Side { dir: Vec3::NEG_Z, at: Vec3::ZERO, shot: Shot { up: 1.5, aim: 3.5, ..SECTION } });
}

/// 달과 해의 집. 발판을 밟고 있는 동안 달이 떠서, 달문은 열리고 해문은 닫힌다.
fn moon(l: &mut Level) {
    let v = |x: f32, y: f32, z: f32| at(MOON, x, y, z);
    l.chamber(SPANS[MOON], HOUSE, [3.0, 3.0, 3.0, HEDGE]);
    let hedge = |l: &mut Level, from: Vec3, to: Vec3| {
        l.wall(from, to.with_y(3.0), Look::Prop);
        l.wall(from.with_y(3.0), to.with_y(60.0), Look::Unseen);
    };
    // 남북으로 선 벽과, 문이 난 자리
    for (x, spans) in [(14.0, &[[-24.0, -18.0], [-14.0, 24.0]][..]), (32.0, &[[-24.0, 14.0], [18.0, 24.0]]), (24.0, &[[7.0, 24.0]]), (44.0, &[[-17.0, 0.0]])] {
        spans.iter().for_each(|s| hedge(l, v(x - 0.4, 0.0, s[0]), v(x + 0.4, 0.0, s[1])));
    }
    // 동서로 선 벽
    for (z, spans) in [(0.0, &[[14.4, 24.0], [28.0, 46.0], [50.0, 56.0]][..]), (9.0, &[[0.0, 9.0]]), (-9.0, &[[5.0, 14.0]]), (-12.0, &[[20.0, 32.0]]), (11.0, &[[36.0, 50.0]])] {
        spans.iter().for_each(|s| hedge(l, v(s[0], 0.0, z - 0.4), v(s[1], 0.0, z + 0.4)));
    }
    // 문의 자리, 벽을 따라 비키는 쪽, 여닫는 발판, 달문인지
    for (x, z, by, dial, moonlit) in
        [(14.0, -16.0, Vec3::Z, DIALS[0], true), (26.0, 0.0, Vec3::NEG_X, DIALS[0], false), (32.0, 16.0, Vec3::NEG_Z, DIALS[1], true), (48.0, 0.0, Vec3::NEG_X, DIALS[1], false)]
    {
        let half = if by.x == 0.0 { Vec3::new(0.35, 0.0, 2.0) } else { Vec3::new(2.0, 0.0, 0.35) };
        let from = v(x, 0.0, z) + if moonlit { Vec3::ZERO } else { by * 4.1 };
        let block = l.wall(from - half, from + half + Vec3::Y * 2.9, Look::Gate(if moonlit { dial } else { SUN }));
        slide(l, dial, block, if moonlit { by } else { -by } * 4.1, false);
        l.wall(v(x, 2.95, z) - half, v(x, 60.0, z) + half, Look::Unseen);
    }
    for (dial, x) in DIALS.into_iter().zip([4.5, 18.5]) {
        plate(l, dial, v(x, 0.0, 17.5), Some(MOON_TICKS));
    }
    l.switches.push(bell(DIALS[1], v(27.0, 1.5, -20.0), None));
    l.switches.push(bell(KEY, v(53.0, 1.5, 20.0), None));
    blade(l, v(3.0, 0.9, 2.0), v(12.0, 0.9, 2.0), 260, 0.0, 1.0);
    blade(l, v(26.0, 0.9, 11.0), v(30.0, 0.9, 11.0), 200, 0.0, 0.8);
    for (kind, x, z) in [(EnemyKind::Chaser, 20.0, -5.0), (EnemyKind::Spiky, 52.0, 6.0), (EnemyKind::Chaser, 50.0, -12.0), (EnemyKind::Spiky, 38.0, -20.0)] {
        l.add_enemy(kind, v(x, 0.6, z), Vec3::X * 0.6);
    }
    coins(l, v(2.0, 0.8, 12.0), Vec3::X * 2.0, 3);
    coins(l, v(17.0, 0.8, -20.0), Vec3::X * 2.2, 4);
    coins(l, v(40.0, 0.8, 14.0), Vec3::X * 2.2, 4);
    coins(l, v(48.0, 0.8, -20.0), Vec3::Z * 2.2, 4);
    for (x, z, big) in [(10.0, 21.0, false), (29.0, -4.0, false), (22.0, 21.0, true), (53.0, 3.0, false), (53.0, -21.0, true)] {
        l.add_fruit(v(x, 0.8, z), big);
    }
    l.floor_mut().camps.extend([v(6.0, 0.0, -3.0), v(17.5, 0.0, -14.0), v(35.5, 0.0, 14.0)]);
    l.zone(v(-1.0, -20.0, HOUSE[0]), v(57.0, 60.0, HOUSE[1]), chase(Vec3::NEG_Z, Shot { back: 10.0, up: 24.0, lens: 48.0, ..TILTED }));
    // 소개 장면은 미로와 북쪽의 창과 천장을 함께 담는다. 비스듬히 보아야 동쪽 문으로 되돌아온 사람이 문에 가리지 않는다.
    l.floor_mut().reveals.push((MOON, View::fixed(v(12.0, 17.0, 22.0), v(33.0, 3.0, -8.0))));
}

/// 바닥 밑의 바닥. 얇은 수정 바닥을 대시로 깨며 여섯 층을 내려간다.
fn under(l: &mut Level) {
    let v = |x: f32, y: f32, z: f32| at(UNDER, x, y, z);
    let o = SPANS[UNDER][0];
    let [north, south] = NARROW;
    // 여섯 층의 북쪽과 남쪽, 서쪽의 벽. 밑은 `whale`이 짓는다.
    for (from, to, high, look) in [
        (v(-1.0, 5.3, north), v(0.0, 0.0, south), 46.0, Look::Low(36.8)),
        (v(-1.0, 5.3, north - 1.0), v(81.0, 0.0, north), 46.0, Look::Prop),
        (v(-1.0, 5.3, south), v(81.0, 0.0, south + 1.0), 6.0 + HEDGE, Look::Hedge),
    ] {
        l.wall(from, to.with_y(high), look);
        l.wall(from.with_y(high), to.with_y(60.0), Look::Unseen);
    }
    super::whale::build(l);
    for (y, spans, thin) in [
        (36.0, &[[0.0, 64.0], [70.0, 80.0]][..], 64.0),
        (30.0, &[[0.0, 4.0], [10.0, 80.0]], 4.0),
        (24.0, &[[0.0, 30.0], [36.0, 70.0], [76.0, 80.0]], 70.0),
        (18.0, &[[0.0, 6.0], [12.0, 80.0]], 6.0),
        (12.0, &[[0.0, 20.0], [34.0, 40.0], [56.0, 70.0], [76.0, 80.0]], 70.0),
        (6.0, &[[0.0, 6.0], [12.0, 80.0]], 6.0),
    ] {
        spans.iter().for_each(|&s| deck(l, along(UNDER, s), NARROW, y));
        l.wall(v(thin, y - 0.7, north), v(thin + 6.0, y, south), Look::Crystal);
    }
    // 1 커튼 둘 다음의 얇은 바닥
    for x in [24.0, 46.0] {
        curtain(l, o + x, NARROW, [36.0, 44.0, 60.0]);
    }
    l.add_enemy(EnemyKind::Chaser, v(34.0, 36.6, 0.0), Vec3::X);
    // 2 낮은 천장 밑의 톱니
    for (from, to, phase) in [(26.0, 36.0, 0.0), (44.0, 54.0, 0.5)] {
        blade(l, v(from, 30.9, 0.0), v(to, 30.9, 0.0), 240, phase, 0.9);
    }
    // 3 유리 바닥 밑의 종이 문을 연다.
    l.wall(v(30.0, 23.3, north), v(36.0, 24.0, south), Look::Barrier);
    let pane = l.wall(v(49.6, 24.0, north), v(50.4, 29.3, south), Look::Gate(PANE));
    slide(l, PANE, pane, Vec3::NEG_Z * 12.0, true);
    l.switches.push(bell(PANE, v(41.5, 21.0, 0.0), None));
    l.add_enemy(EnemyKind::Spiky, v(60.0, 24.6, 0.0), Vec3::X);
    // 4 가시 이랑은 공으로
    l.add_nest(EnemyKind::Chaser, v(65.0, 18.6, 0.0), Vec3::X);
    l.bramble(along(UNDER, [24.0, 58.0]), NARROW, 18.0);
    // 5 징검다리
    l.mover(v(24.0, 12.0, 0.0), v(30.0, 12.0, 0.0), Vec2::new(4.0, 6.0), 5.0, 0.0);
    l.mover(v(48.0, 11.3, 0.0), v(48.0, 14.0, 0.0), Vec2::new(4.0, 6.0), 5.0, 0.0);
    l.net(along(UNDER, [20.0, 56.0]), NARROW, 10.4);
    // 6 떨어지는 유리 조각
    for (n, x) in [54.0, 44.0, 34.0, 24.0].into_iter().enumerate() {
        stone(l, v(x, 10.8, 0.0), 6.0, n as u32 * 60);
    }

    coins(l, v(28.0, 37.2, 0.0), Vec3::X * 1.6, 3);
    coins(l, v(15.0, 31.2, 0.0), Vec3::X * 1.6, 3);
    coins(l, v(54.0, 25.2, 0.0), Vec3::X * 1.6, 3);
    coins(l, v(30.0, 21.0, 0.0), Vec3::X * 5.0, 5);
    coins(l, v(26.0, 15.5, 0.0), Vec3::X * 10.8, 3);
    // 7 호수: 고래의 등에서 뛰어 줍는다.
    for x in [27.0, 60.5, 68.5, 92.5, 100.5] {
        coins(l, v(x, whale::LOW + 2.6, 0.0), Vec3::X * 1.5, 2);
    }
    for (x, y, big) in [(56.0, 36.8, false), (62.0, 30.8, false), (24.0, 24.8, true), (15.5, 18.8, false), (37.0, 12.8, false), (72.0, 6.8, false), (4.0, whale::LOW + 0.8, false), (138.0, 0.8, true)] {
        l.add_fruit(v(x, y, 0.0), big);
    }
    sign_to(l, Lesson::Dash, v(57.5, 41.9, 0.0), Vec3::X);
    l.floor_mut().camps.extend([(9.0, 36.0), (69.0, 30.0), (12.5, 24.0), (74.5, 18.0), (12.5, 12.0), (68.0, 6.0), (11.0, whale::LOW), (133.0, 0.0)].map(|(x, y)| v(x, y, 2.0)));
    // 처음 깨는 바닥은 위에서 내려다보고, 깨지면 떨어지는 동안 옆으로 돌아 나와 겹친 층을 단면으로 본다.
    // 눈이 몸보다 조금 앞에 있어야 떨어진 몸을 남은 바닥이 가리지 않는다.
    l.zone(v(59.0, 35.5, north), v(81.0, 60.0, south), chase(Vec3::X, Shot { back: -2.0, ahead: 4.0, ..FALL }));
    l.zone(v(-1.0, 35.0, north), v(59.0, 60.0, south), View::behind(Vec3::X));
    // 공을 타는 층은 뒤에서. 떨어져 내리는 두 끝은 단면으로 둔다. 천장이 낮아 눈도 낮다.
    l.zone(v(16.0, 17.5, north), v(67.0, 23.2, south), chase(Vec3::NEG_X, Shot { up: 2.6, ..RACE }));
    // 호수. 낮은 굴에서는 고래의 뒤에서, 큰 방에서는 물러나 넓게 본다.
    let sail = |back, up, lens| chase(Vec3::X, Shot { back, up, ahead: 8.0, aim: 0.0, lens, solid: false });
    let wide = whale::WIDE;
    l.zone(v(74.0, -20.0, -wide), v(141.0, 60.0, wide), sail(17.0, 8.0, 66.0));
    // 얇은 바닥이 깨지자마자 몸을 따라 굴 안으로 들어온다. 옆에 남으면 위층의 바닥이 화면을 지나간다.
    l.zone(v(-1.0, -20.0, -wide), v(74.0, 6.2, wide), chase(Vec3::X, Shot { back: 14.0, up: 6.5, ahead: 8.0, aim: 0.0, lens: 64.0, solid: true }));
    l.zone(v(-1.0, -20.0, north), v(81.0, 60.0, south), View::side(Vec3::NEG_Z, Vec3::ZERO));
}

/// 빗물 수로. 뒤에서 따라가며 공을 타고 두 번 달린다.
fn rain(l: &mut Level) {
    let v = |x: f32, y: f32, z: f32| at(RAIN, x, y, z);
    let o = SPANS[RAIN][0];
    l.fence(SPANS[RAIN], BROAD, [16.0, 16.0, 12.0, 12.0]);
    for span in [[0.0, 32.0], [35.0, 48.0], [51.0, 108.0], [111.0, 170.0]] {
        l.ground(along(RAIN, span), BROAD);
    }
    l.add_nest(EnemyKind::Chaser, v(11.0, 0.6, 3.0), Vec3::Z);
    l.bramble(along(RAIN, [18.0, 62.0]), BROAD, 0.0);
    curtain(l, o + 73.0, BROAD, [0.0, 7.0, 60.0]);
    l.add_nest(EnemyKind::Chaser, v(82.0, 0.6, 3.0), Vec3::Z);
    l.bramble(along(RAIN, [90.0, 146.0]), BROAD, 0.0);
    for (x, phase) in [(121.0, 0.0), (134.0, 0.5)] {
        blade(l, v(x, 0.9, -4.2), v(x, 0.9, 2.0), 240, phase, 1.1);
        blade(l, v(x, 0.9, -11.6), v(x, 0.9, -6.0), 240, phase, 1.1);
    }
    // 가시밭의 섬. 공에서 뛰어내려 동전을 줍고 지나가는 공으로 돌아온다.
    for (n, x) in [30.0, 44.0, 57.0, 98.0, 116.0, 140.0].into_iter().enumerate() {
        let z = [-9.5, 9.5][n % 2];
        l.slab(v(x, 1.2, z), Vec2::new(5.0, 4.0), Look::Prop);
        coins(l, v(x - 1.4, 2.0, z), Vec3::X * 1.4, 3);
    }
    l.add_enemy(EnemyKind::Spiky, v(155.0, 0.6, 0.0), Vec3::Z);
    // 공 위에서만 닿는 동전이 갈 줄을 보여 준다.
    for (x, z) in [(24.0, -3.0), (38.0, 3.0), (53.0, 0.0), (96.0, 0.0), (114.0, 4.6), (126.0, 4.6)] {
        coins(l, v(x, 2.6, z), Vec3::X * 2.0, 3);
    }
    for (x, z, big) in [(15.0, -5.0, false), (67.0, 5.0, true), (87.0, -5.0, false), (152.0, 5.0, true)] {
        l.add_fruit(v(x, 0.8, z), big);
    }
    for (lesson, x) in [(Lesson::Wrap, 20.0), (Lesson::Stand, 28.0), (Lesson::Ride, 36.0)] {
        for (player, z) in [(0, -4.5), (1, 4.5)] {
            l.signs.push(crate::level::Sign { lesson, player, pos: v(x, 5.4, z), across: Vec3::Z });
        }
    }
    l.floor_mut().camps.extend([(5.5, 3.5), (66.0, -3.5), (77.5, -3.5), (150.0, -3.5)].map(|(x, z)| v(x, 0.0, z)));
    l.lower(v(-0.5, 1.0, 0.0), HEDGE);
    // 가시밭에서는 빠르게 달리는 화면, 내려서 쉬는 곳에서는 보통 화면이다.
    for race in [[14.0, 65.0], [86.0, 149.0]] {
        l.zone(v(race[0], -20.0, BROAD[0]), v(race[1], 60.0, BROAD[1]), chase(Vec3::X, RACE));
    }
    l.zone(v(-1.0, -20.0, BROAD[0]), v(171.0, 60.0, BROAD[1]), View::behind(Vec3::X));
}

/// 장미 다리. 새싹 셋으로 오른 뒤, 앞에서 피고 뒤에서 지는 꽃잎 위를 달린다.
fn rose(l: &mut Level) {
    let v = |x: f32, y: f32, z: f32| at(ROSE, x, y, z);
    l.fence(SPANS[ROSE], BROAD, [36.0, 36.0, 36.0, HEDGE]);
    l.ground(along(ROSE, [0.0, 12.0]), BROAD);
    for [west, east, top] in STEPS.into_iter().chain([[102.0, 112.0, BRIDGE], [152.0, 166.0, BRIDGE]]) {
        bed(l, along(ROSE, [west, east]), BROAD, top);
    }
    for (span, top) in [([12.0, 18.0], -3.5), ([30.0, 36.0], 3.0), ([48.0, 54.0], 10.0), ([62.0, 102.0], 14.0), ([112.0, 152.0], 14.0)] {
        l.net(along(ROSE, span), BROAD, top);
    }
    l.add_enemy(EnemyKind::Chaser, v(25.0, 7.8, 0.0), Vec3::Z);
    // 넓은 화단의 양 끝에는 한 단 높은 꽃자리가 있다. 동전만 있다.
    for (n, [west, east, top]) in STEPS.into_iter().enumerate() {
        let z = [-11.0, 11.0][n % 2];
        l.slab(v((west + east) / 2.0, top + 2.6, z), Vec2::new(6.0, 4.0), Look::Prop);
        coins(l, v((west + east) / 2.0 - 1.4, top + 3.4, z), Vec3::X * 1.4, 3);
    }
    blade(l, v(43.0, 15.3, -5.0), v(43.0, 15.3, 5.0), 220, 0.0, 1.0);
    for (run, start) in RUNS.into_iter().enumerate() {
        for n in 0..RUN {
            let group = PETALS + run * RUN + n;
            // 첫 다리는 좌우로 굽이치고, 옆에서 보는 둘째 다리는 곧다.
            let z = |n: usize| if run == 0 { [0.0, 1.4, -1.4][n % 3] } else { 0.0 };
            let west = start + n as f32 * PETAL;
            // 옆에서 보는 다리에서는 깊이로 걸어 나갈 수 없으므로, 질 때 북쪽으로 빠져 사람을 그물에 떨군다.
            let shut = Vec3::new(0.0, -SUNK, [0.0, -8.0][run]);
            let petal = l.wall(v(west + 0.1, BRIDGE - 0.7, z(n) - 2.6) + shut, v(west + PETAL - 0.1, BRIDGE, z(n) + 2.6) + shut, Look::Gate(group));
            slide(l, group, petal, -shut, false);
            let (x, side) = match n {
                0 => (start - 5.6, 0.0),
                1 => (start - 2.2, 0.0),
                _ => (west - PETAL * 2.0 + 1.6, z(n - 2)),
            };
            plate(l, group, v(x, BRIDGE, side), Some(BLOOM_TICKS));
        }
    }
    for (n, x) in [(0, 132.0), (1, 140.0)] {
        stone(l, v(x, BRIDGE + 10.0, 0.0), BRIDGE, n * 120);
    }
    l.add_enemy(EnemyKind::Spiky, v(158.0, BRIDGE + 0.6, 0.0), Vec3::Z);

    coins(l, v(21.0, 8.2, -3.0), Vec3::X * 2.0, 3);
    coins(l, v(66.0, BRIDGE + 0.9, 0.0), Vec3::X * 8.0, 5);
    coins(l, v(116.0, BRIDGE + 0.9, 0.0), Vec3::X * 8.0, 5);
    for (x, y, z, big) in [(9.0, 0.8, 5.0, false), (27.0, 8.0, 5.0, false), (46.0, 15.2, 5.0, true), (107.0, BRIDGE + 0.8, 5.0, true), (155.0, BRIDGE + 0.8, 5.0, false)] {
        l.add_fruit(v(x, y, z), big);
    }
    l.floor_mut().camps.extend([(6.5, 0.0, 4.5), (22.0, 7.2, -4.5), (39.0, 14.4, -4.5), (57.0, BRIDGE, -4.5), (105.0, BRIDGE, -4.5), (156.0, BRIDGE, -4.5)].map(|(x, y, z)| v(x, y, z)));
    l.lower(v(-0.5, 1.0, 0.0), HEDGE);
    l.lower(v(166.5, 1.0, 0.0), BRIDGE + HEDGE);
    // 둘째 다리는 앞에서 본다. 뒤에서 지는 꽃잎에 쫓겨 화면 쪽으로 달린다.
    l.zone(v(104.5, 0.0, BROAD[0]), v(155.0, 60.0, BROAD[1]), chase(Vec3::NEG_X, Shot { back: 11.0, up: 6.0, ..FRONT }));
    l.zone(v(-1.0, -20.0, BROAD[0]), v(167.0, 60.0, BROAD[1]), View::behind(Vec3::X));
    // 꽃잎 다리와 그 끝의 장미창을 함께 담는다.
    l.floor_mut().reveals.push((ROSE, View::fixed(v(46.0, 29.0, 10.0), v(110.0, 23.5, 0.0))));
}

/// 할 일 줄에 적을 다음 목표. 무대에서는 없다.
pub(crate) fn goal(w: &World) -> Option<&'static str> {
    let on = |group| w.level.group_on(group, w.tick);
    let floor = w.level.floor.as_ref()?;
    let been = |room: usize| floor.visited[room];
    Some(match w.room()? {
        YARD if on(CROWN) => "골렘의 문으로",
        YARD if been(ROSE) => "테라스의 종을 치자",
        YARD => "새싹을 타고 담을 넘자",
        FALLS => "폭포를 따라 내려가자",
        CURTAIN if !w.can(Skill::Dash) => "빛나는 구슬을 잡자",
        CURTAIN => "커튼을 대시로 뚫자",
        GLASS if !LIDS.into_iter().any(on) => "유리 너머 종을 치자",
        GLASS => "유리 갱 위로 오르자",
        MOON if on(KEY) => "북쪽 방의 문으로",
        MOON => "달을 띄워 종을 찾자",
        UNDER if w.players.iter().flatten().any(|p| p.active() && p.pos.y < 4.0) => "고래를 타고 호수를 건너자",
        UNDER => "얇은 바닥을 대시로 깨자",
        RAIN => "공을 타고 수로를 건너자",
        ROSE => "꽃잎이 지기 전에 달리자",
        _ => return None,
    })
}

/// 온실을 끝까지 푸는 자동 입력. 자리와 높이만 보고 정하므로 어느 이정표에서 시작해도 된다.
pub(crate) fn bot(w: &World, i: usize) -> Input {
    let (Some(p), Some(floor)) = (&w.players[i], &w.level.floor) else { return Input::default() };
    // 문은 둘을 함께 옮긴다. 온 길로 되돌아가지는 않는다.
    let way_on = floor.passage(p.pos).is_some_and(|(n, side)| side == 0 && w.passable(&floor.passages[n]));
    if way_on && p.ground.is_some() {
        return Input { special: !p.held.special, ..Default::default() };
    }
    let b = Bot::new(w, i, p);
    let room = floor.room(p.pos);
    let x = p.pos.x - floor.span(room)[0];
    match room {
        YARD => to_stage(&b, x),
        FALLS => down_falls(&b),
        CURTAIN => through_curtains(&b, x),
        GLASS => up_glass(&b, x),
        MOON => around_house(&b, x),
        UNDER => down_under(&b, x),
        RAIN => down_rain(&b, x),
        ROSE => over_rose(&b, x),
        _ => b.walk(Vec3::new(ballroom::EXIT + 1.0, 0.0, b.lane)),
    }
}

/// `goal`로 간다. 모자라면 한 번 더 뛰고, 앞을 막은 수정은 대시로 깬다.
fn reach(b: &Bot, goal: Vec3) -> Input {
    let (level, p) = (&b.w.level, b.p);
    let way = (goal - p.pos).with_y(0.0);
    let mut input = b.go(goal.x, goal.y, goal.z);
    if p.ground.is_none() {
        let low = goal.y > p.stood + 0.6 && b.feet().y < goal.y + 0.4 && way.length() > 1.0;
        let pit = goal.y > b.feet().y - 3.0 && level.ground_below(p.pos).is_none_or(|g| g.dist > 3.5);
        input.jump = p.vel.y > 0.0 || (low || pit) && !p.held.jump;
    }
    let ahead = |far: f32| p.pos + way.normalize_or_zero() * far;
    let shut = level.blocks.iter().any(|c| c.look == Look::Crystal && c.half.y > 1.0 && [0.6, 1.4, 2.2].into_iter().any(|far| c.overlap(ahead(far), 0.6).is_some()));
    input.dash = shut && b.w.can(Skill::Dash) && !p.held.dash && p.vel.dot(way) > -0.5;
    input
}

/// 새싹에 올라타 발밑에 방울을 불고, 다 자라면 `to`로 건너간다.
fn ride(b: &Bot, bud: usize, to: Vec3) -> Input {
    let (w, p) = (b.w, b.p);
    let (_, low, high) = BUDS[bud];
    let block = &w.level.blocks[w.level.floor.as_ref().expect("층 안이다").sprouts[bud].block];
    let top = block.center + Vec3::Y * block.half.y;
    let feet = b.feet().y;
    let flat = (top - p.pos).with_y(0.0);
    let on = flat.abs().max_element() < 1.7 && (feet - top.y).abs() < 0.3;
    // 모서리에 걸쳐 멈췄으면 내려와서 다시 탄다.
    let hung = p.ground.is_none() && p.vel.length() < 0.5;
    if on && top.y < high - 0.1 {
        // 바로 앞을 보고 불어야 발밑의 새싹에 닿는다.
        Input { attack: true, ..Default::default() }
    } else if on || p.ground.is_none() && !hung && p.stood > high - 0.5 {
        reach(b, to)
    } else if top.y > feet + 5.0 {
        // 혼자 자라 버렸으면 다시 움츠러들 때까지 밑에서 기다린다.
        b.walk(low.with_x(top.x - 2.8))
    } else {
        reach(b, top)
    }
}

/// 가는 쪽을 보고 서서 쏜다.
fn shoot(b: &Bot, stand: Vec3, way: Vec3) -> Input {
    let p = b.p;
    if (p.pos - stand).with_y(0.0).length() > 1.0 {
        return reach(b, stand);
    }
    let turned = p.facing.dot(way) > 0.95;
    Input { attack: turned, ..b.walk(p.pos + way * if turned { 0.0 } else { 0.5 }) }
}

fn to_stage(b: &Bot, x: f32) -> Input {
    let v = Vec3::new;
    let y = b.feet().y;
    match x {
        68.0.. if !b.on(CROWN) => shoot(b, if y > 11.0 { v(83.0, 12.0, -5.0) } else { v(83.0, 0.0, 0.0) }, Vec3::NEG_X),
        68.0.. if y > 11.0 => b.go(75.0, 0.0, 1.0),
        68.0.. => reach(b, v(104.0, 0.0, -5.0)),
        ..20.2 if y < 7.0 => ride(b, 0, v(22.0, 7.2, 0.0)),
        _ => reach(b, v(60.0, 0.0, -5.4 + b.lane * 0.4)),
    }
}

fn down_falls(b: &Bot) -> Input {
    let v = |y: f32, z: f32| at(FALLS, 14.0 + b.lane, y, z);
    let (y, z) = (b.feet().y, b.p.pos.z);
    match z {
        ..-45.0 => reach(b, v(24.0, z + 10.0)),
        ..-29.0 if y < 31.0 => ride(b, 1, v(31.2, -28.5)),
        ..-8.0 => reach(b, if z > -22.0 { v(16.0, 10.0) } else { v(20.0, -14.0) }),
        ..8.0 => reach(b, v(16.0, 10.0)),
        ..60.5 => reach(b, v(0.0, z + 10.0)),
        _ => reach(b, at(FALLS, 25.4, 0.0, 70.0)),
    }
}

fn through_curtains(b: &Bot, x: f32) -> Input {
    let v = |x: f32, y: f32| at(CURTAIN, x, y, 0.0);
    let y = b.feet().y;
    let grounded = b.p.ground.is_some();
    match y {
        ..11.8 if x > 131.6 => if x > 135.8 && grounded { b.go(v(134.0, 0.0).x, 0.0, 0.0) } else { b.climb(1.0) },
        ..8.0 => reach(b, v(if x > 126.0 { 134.0 } else { x + 9.0 }, 0.0)),
        _ => match x {
            91.0.. => reach(b, v(x - 9.0, 12.0)),
            72.0.. => ride(b, 3, v(68.0, 19.2)),
            58.0.. => reach(b, v(50.0, 12.0)),
            31.0.. => reach(b, v(x - 9.0, 12.0)),
            _ => reach(b, v(8.0, 12.0)),
        },
    }
}

fn up_glass(b: &Bot, x: f32) -> Input {
    let y = b.feet().y;
    // 둘이면 1P가 서쪽, 2P가 동쪽을 맡는다. 유리 위로는 이미 들어선 갱을 지킨다.
    let way = if y > 3.0 { (x - 28.0).signum() } else if b.w.solo() || b.i == 0 { -1.0 } else { 1.0 };
    let far = (x - 28.0) * way;
    let v = |far: f32, y: f32| at(GLASS, 28.0 + way * far, y, 0.0);
    let grounded = b.p.ground.is_some();
    let climb = |b: &Bot| if grounded && !(13.8..17.2).contains(&far) { reach(b, v(15.5, y)) } else { b.climb(way) };
    match y {
        35.0.. => reach(b, v(0.0, 36.0)),
        23.0.. if far > 13.0 || grounded => climb(b),
        23.0.. => reach(b, v(10.0, 24.0)),
        11.5.. if far < 13.2 => ride(b, if way < 0.0 { 4 } else { 5 }, v(10.0, 24.0)),
        // 이쪽 종은 옆 갱의 뚜껑을 연다. 혼자면 두 종이 함께 있다.
        ..3.0 if grounded && !LIDS.into_iter().all(|n| b.on(n)) => shoot(b, v(9.0, 0.0), Vec3::NEG_X * way),
        _ => climb(b),
    }
}

fn around_house(b: &Bot, x: f32) -> Input {
    let w = b.w;
    let v = |x: f32, z: f32| at(MOON, x, 0.0, z);
    let z = b.p.pos.z;
    let sunlit = |n: usize| w.level.gates.iter().filter(|g| g.group == DIALS[n]).nth(1).is_some_and(|g| g.t <= 0.0);
    // 남은 시간이 넉넉할 때만 떠난다.
    let left = |n: usize| w.level.switches.iter().find(|s| s.group == DIALS[n]).map_or(0, |s| s.on_until.saturating_sub(w.tick));
    let go = |x: f32, z: f32| reach(b, v(x, z));
    match x {
        // 발판을 밟고 북쪽 달문까지 뛴다. 늦었으면 다시 밟으러 간다.
        ..14.0 => match z {
            ..-9.0 if left(0) > 20 => if x < 4.5 && z > -11.0 { go(2.5, -14.0) } else { go(17.5, -16.0) },
            ..-9.0 => if x > 4.0 { go(2.5, -13.0) } else { go(2.5, -5.0) },
            ..9.0 if left(0) > 180 => if x > 4.0 { go(2.5, z.min(5.0)) } else { go(2.5, -14.0) },
            ..9.0 => if x < 10.0 { go(11.8, z.max(-6.0)) } else { go(11.8, 15.0) },
            _ if left(0) > 400 => if x < 10.0 { go(11.8, 15.0) } else { go(11.8, 5.0) },
            _ => go(4.5, 17.5),
        },
        ..32.0 if z < 0.5 && !(24.4..27.6).contains(&x) || x < 32.0 && z < -1.0 => {
            let rung = w.level.switches.iter().any(|s| s.group == DIALS[1] && s.kind == SwitchKind::Target && s.on_until > 0);
            if !rung {
                if z > -12.5 && x > 18.5 { go(17.0, z.max(-8.0)) } else { shoot(b, v(21.0, -20.0), Vec3::X) }
            } else if z < -11.0 {
                if x > 18.5 { go(17.0, -16.0) } else { go(17.0, -5.0) }
            } else if sunlit(0) {
                if (25.2..26.8).contains(&x) { go(26.0, 3.0) } else { go(26.0, -3.0) }
            } else {
                go(26.0, -4.5)
            }
        }
        ..32.0 => match z {
            6.6.. if x < 24.0 => if left(1) > 400 { go(20.0, 3.5) } else { go(18.5, 17.5) },
            6.6.. if left(1) > 30 => if z < 14.3 { go(28.0, 17.0) } else { go(35.5, 16.0) },
            _ if left(1) > 150 => if x < 27.0 { go(30.0, 4.0) } else { go(28.0, 14.0) },
            _ => if x > 20.5 { go(17.5, 4.0) } else { go(18.5, 15.0) },
        },
        _ if z > 0.5 || (46.2..49.8).contains(&x) && z > -2.0 => {
            if !b.on(KEY) {
                if x < 35.0 && z < 17.0 { go(34.5, 19.0) } else { shoot(b, v(47.0, 19.5), Vec3::X) }
            } else if z > 10.0 {
                if x < 51.5 { go(53.0, 17.0) } else { go(53.0, 7.0) }
            } else if sunlit(1) {
                if (47.2..48.8).contains(&x) { go(48.0, -4.0) } else { go(48.0, 3.0) }
            } else {
                go(48.0, 4.5)
            }
        }
        _ if x > 44.5 => if z > -18.5 { go(48.0, -20.5) } else { go(41.0, -20.5) },
        _ if z < -18.0 && x > 42.0 => go(39.0, -20.5),
        _ => go(38.0, -3.6),
    }
}

/// 층마다 얇은 바닥으로 가서 대시한다.
fn down_under(b: &Bot, x: f32) -> Input {
    let v = |x: f32, y: f32| at(UNDER, x, y, 0.0);
    let y = b.feet().y;
    let p = b.p;
    let on = [36.0, 30.0, 24.0, 18.0, 12.0, 6.0, 0.0].into_iter().find(|top| y > top - 0.8).unwrap_or(0.0);
    let (thin, way) = match on {
        36.0 => (67.0, 1.0),
        24.0 | 12.0 => (73.0, 1.0),
        30.0 => (7.0, -1.0),
        _ => (9.0, -1.0),
    };
    if on < 1.0 {
        return on_whale(b, x);
    }
    if on == 18.0 && x > 23.5 {
        let o = SPANS[UNDER][0];
        return b.ride([o + 58.0, o + 72.0], v(69.0, 18.0), [o + 58.5, o + 23.0], 0.0);
    }
    if on == 24.0 && !b.on(PANE) && x < 50.0 {
        return shoot(b, v(32.0, 24.0), Vec3::X);
    }
    if on == 12.0 && (19.0..56.5).contains(&x) {
        return over_steps(b, x);
    }
    let past = (x - thin) * way;
    if past > -4.4 {
        // 바닥이 깨지면 그대로 떨어진다. 지나쳤으면 되돌아와 다시 대시한다.
        let broken = !b.w.level.blocks.iter().any(|c| c.look == Look::Crystal && c.half.y < 1.0 && c.overlap(v(thin, on), 0.5).is_some());
        let ready = (-2.8..1.5).contains(&past) && p.facing.x * way > 0.9 && p.ground.is_some();
        let goal = if broken { 0.0 } else if past > 1.5 { -2.0 } else { 3.0 };
        return Input { dash: ready && !broken && !p.held.dash, ..b.walk(v(thin + way * goal, on)) };
    }
    reach(b, v(x + way * 9.0, on))
}

/// 고래를 기다려 타고, 문 앞에서 제 쪽 종부터 울리고, 톱니를 뛰어넘는다.
fn on_whale(b: &Bot, x: f32) -> Input {
    let p = b.p;
    let whale = b.w.level.floor.as_ref().expect("층 안이다").whale.expect("호수의 고래다");
    if x > whale::LEDGE - 0.5 || whale.done() {
        return reach(b, at(UNDER, 135.5, 0.0, 0.0));
    }
    if !whale.bears(p.pos) {
        // 고래가 나루에 닿아 있을 때만 건너탄다.
        let home = whale.along() < whale::FROM + 0.5;
        return if home || p.ground.is_none() { reach(b, whale.pos) } else { b.walk(at(UNDER, 11.0, whale::LOW, b.lane)) };
    }
    let side = if b.i == 0 { -1.0 } else { 1.0 };
    let dumb = |z: &f32| b.w.level.switches.iter().any(|s| s.on_until < b.w.tick && s.pos.z == z * 10.0 && (s.pos.x - whale.pos.x).abs() < 2.0);
    if let Some(z) = [side, -side].into_iter().find(dumb) {
        return shoot(b, whale.pos + Vec3::new(1.0, 0.0, z * 1.5), Vec3::Z * z);
    }
    let sharp = b.w.level.floor.iter().flat_map(|f| f.sharp(b.w.tick + 14)).any(|(at, _)| {
        let to = at - p.pos;
        (0.0..5.0).contains(&to.x) && to.z.abs() < 3.0 && to.y.abs() < 2.0
    });
    Input { jump: b.hop(sharp), ..b.walk(whale.pos + Vec3::Z * b.lane) }
}

/// 오가는 발판이 다가올 때 건넌다.
fn over_steps(b: &Bot, x: f32) -> Input {
    let v = |x: f32| at(UNDER, x, 12.0, 0.0);
    let p = b.p;
    let boat = |n: usize, later: u32| b.w.level.floor.as_ref().expect("층 안이다").movers[n].at(b.w.tick + later);
    let o = SPANS[UNDER][0];
    let hop = |goal: f32| reach(b, v(goal));
    let grounded = p.ground.is_some();
    if x < 34.0 {
        let near = boat(1, 25).x - o;
        return match grounded {
            true if x < 20.5 => if near < 25.5 { hop(25.0) } else { b.walk(v(18.4)) },
            true if near > 28.5 || x > 29.0 => hop(36.5),
            true => b.walk(v(boat(1, 6).x - o)),
            _ => hop(if x > 27.0 { 36.5 } else { boat(1, 6).x - o }),
        };
    }
    match grounded {
        true if x < 45.5 => hop(48.0),
        true => hop(58.0),
        _ => hop(if x > 50.5 || p.vel.y > 0.0 && x > 47.0 { 58.0 } else { 48.0 }),
    }
}

fn down_rain(b: &Bot, x: f32) -> Input {
    let o = SPANS[RAIN][0];
    let v = |x: f32, z: f32| at(RAIN, x, 0.0, z);
    match x {
        ..63.0 => b.ride([o, o + 18.0], v(7.0, 0.0), [o + 17.5, o + 63.5], 0.0),
        ..75.5 => reach(b, v(x + 9.0, 0.0)),
        ..147.5 => b.ride([o + 75.0, o + 90.0], v(78.0, 0.0), [o + 89.5, o + 147.5], 4.6),
        _ => reach(b, v(166.0, b.lane * 0.6)),
    }
}

fn over_rose(b: &Bot, x: f32) -> Input {
    let v = |x: f32, y: f32, z: f32| at(ROSE, x, y, z);
    let y = b.feet().y;
    let p = b.p;
    if y < BRIDGE - 0.5 && x < 54.2 {
        // 새싹 앞에서는 새싹을, 화단 위에서는 다음 화단 끝을 본다.
        let n = if y < 7.0 { 0 } else if y < 14.2 { 1 } else { 2 };
        let [west, _, top] = STEPS[n];
        return if x < west - 9.0 { reach(b, v(x + 9.0, if n == 0 { 0.0 } else { STEPS[n - 1][2] }, 0.0)) } else { ride(b, 6 + n, v(west + 2.0, top, 0.0)) };
    }
    let Some(start) = RUNS.into_iter().find(|s| x < s + 40.0) else { return reach(b, v(162.0, BRIDGE, b.lane * 0.6)) };
    // 발판을 차례로 밟는다. 앞의 꽃잎이 아직 피지 않았으면 발판 위에서 기다린다.
    let run = RUNS.iter().position(|&s| s == start).expect("찾은 다리다");
    let group = |n: usize| PETALS + run * RUN + n;
    let risen = |n: usize| b.w.level.gates.iter().any(|g| g.group == group(n) && g.t >= 1.0);
    let plate = |n: usize| b.w.level.switches.iter().find(|s| s.group == group(n)).expect("꽃잎의 발판이다");
    if p.ground.is_none() {
        return b.walk(v(x + 6.0, BRIDGE, p.pos.z));
    }
    let here = ((x - start) / PETAL).floor();
    if here < 0.0 {
        // 첫 두 장을 차례로 피우고, 둘째 발판 위에서 첫 장이 다 오르기를 기다린다.
        let left = |n: usize| plate(n).on_until.saturating_sub(b.w.tick);
        return match (left(0), left(1)) {
            (..150, _) => b.walk(plate(0).pos),
            (_, 200..) if risen(0) => b.walk(v(start + 3.0, BRIDGE, 0.0)),
            _ => b.walk(plate(1).pos),
        };
    }
    let here = here as usize;
    let next = here + 1;
    let own = (here + 2 < RUN).then(|| plate(here + 2));
    if let Some(own) = own.filter(|s| s.on_until < b.w.tick + BLOOM_TICKS - 60) {
        return b.walk(own.pos + Vec3::X * 2.0);
    }
    if next < RUN && !risen(next) {
        return b.walk(v(start + here as f32 * PETAL + PETAL - 2.0, BRIDGE, 0.0));
    }
    b.walk(v(x + 8.0, BRIDGE, if next < RUN && run == 0 { [0.0, 1.4, -1.4][next % 3] } else { 0.0 }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::castle::walk;
    use crate::rpg::{FLAME, GUST};
    use crate::{DT, RADIUS, State};
    use std::f32::consts::TAU;

    const IDLE: Input = Input::IDLE;
    const NAMES: [&str; 9] = ["장미 다리", "빗물 수로", "바닥 밑의 바닥", "달과 해의 집", "네 유리 갱", "커튼 회랑", "계단 폭포", "앞마당", "무대"];

    fn greenhouse(players: &[usize]) -> World {
        let mut w = World::new(level());
        players.iter().for_each(|&i| w.join(i));
        w
    }

    /// `camp`에서 다시 시작한다. 거기까지 오는 동안 켰을 것은 켜 둔다.
    fn from_camp(players: &[usize], camp: usize) -> World {
        let mut w = World::new(level());
        let floor = w.level.floor_mut();
        floor.camp = Some(camp);
        let spot = floor.camps[camp];
        let room = floor.room(spot);
        let done = room < CURTAIN || room == CURTAIN && camp != 9 || room == YARD && spot.x > 68.0 || room == STAGE;
        let on = |g: usize| done && [DASH, HOOK].contains(&g) || room == YARD && spot.y < 1.0 && spot.x > 68.0 && g == CROWN;
        w.level.switches.iter_mut().filter(|s| on(s.group)).for_each(|s| s.on_until = u32::MAX);
        if done {
            w.party.learn(Skill::Dash);
        }
        players.iter().for_each(|&i| w.join(i));
        w
    }

    fn spots(w: &World) -> Vec<Vec3> {
        let floor = w.level.floor.as_ref().unwrap();
        w.players.iter().flatten().map(|p| p.pos - Vec3::X * floor.span(floor.room(p.pos))[0]).collect()
    }

    /// 시든 꽃잎에 남아도 걸어 나가면 바람 그물이 다리로 되돌린다.
    #[test]
    fn wilted_petals_never_trap_anyone() {
        for i in 0..2 {
            for (start, side) in RUNS.into_iter().zip([1.0, -1.0]) {
                let mut w = greenhouse(&[i]);
                w.drain = false;
                w.level.enemies.clear();
                let seat = at(ROSE, start - 5.6, BRIDGE, 0.0);
                w.players[i].as_mut().unwrap().seat(seat + Vec3::Y * RADIUS, Vec3::X);
                // 핀 꽃잎까지 가서 질 때까지 서 있다가, 옆으로 걸어 나간다.
                let mut low = f32::MAX;
                let up = (0..1200).any(|t| {
                    let p = w.players[i].as_ref().unwrap();
                    let to = match t {
                        0..60 => p.pos,
                        60..500 => at(ROSE, start + PETAL / 2.0, BRIDGE, 0.0),
                        _ => p.pos.with_z(side * 9.0),
                    };
                    let input = Bot::new(&w, i, p).walk(to);
                    w.step([input; 2]);
                    let p = w.players[i].as_ref().unwrap();
                    low = low.min(p.pos.y);
                    low < BRIDGE - 3.0 && p.ground.is_some() && p.pos.y > BRIDGE
                });
                assert!(up, "{i} {start} {}", w.players[i].as_ref().unwrap().pos);
            }
        }
    }

    /// 두 분 안에 다음 방에 들어서거나 층을 끝내는지.
    fn next_room(w: &mut World) -> bool {
        let start = w.room();
        (0..240 * 60).any(|_| {
            w.step([w.bot(0), w.bot(1)]);
            w.room() != start || w.finished.is_some()
        })
    }

    /// 끝까지 가며 방마다 걸린 초와, 한 사람이 걸은 거리를 적는다.
    fn tour(w: &mut World, limit: u32) -> f32 {
        let (mut walked, mut spent, mut falls) = ([0.0f32; 9], [0.0f32; 9], [0; 9]);
        while w.finished.is_none() {
            let room = w.room().unwrap();
            let state = || w.players.iter().flatten().map(|p| (p.state, p.vel)).collect::<Vec<_>>();
            assert!(w.tick < limit * 60, "{limit}초 안에 못 끝냈다: {} {:?} {:?}", NAMES[room], spots(w), state());
            let before = w.players.iter().flatten().filter(|p| p.state == State::Active).count();
            w.step([w.bot(0), w.bot(1)]);
            falls[room] += before.saturating_sub(w.players.iter().flatten().filter(|p| p.state == State::Active).count());
            let steps: Vec<f32> = w.players.iter().flatten().map(|p| p.pos.distance(p.prev_pos).min(1.0)).collect();
            walked[room] += steps.iter().sum::<f32>() / steps.len().max(1) as f32;
            spent[room] += DT;
        }
        for room in [YARD, FALLS, CURTAIN, GLASS, MOON, UNDER, RAIN, ROSE, STAGE] {
            print!("{} {:.0}초 {:.0}m 떨어짐 {} | ", NAMES[room], spent[room], walked[room], falls[room]);
        }
        let far = walked[..STAGE].iter().sum();
        println!("무대 빼고 {:.0}초 {far:.0}m, 기절 {}", spent[..STAGE].iter().sum::<f32>(), w.faints);
        far
    }

    fn whole_run(players: &[usize]) {
        print!("{players:?}: ");
        assert!(tour(&mut greenhouse(players), 520) > 1200.0);
    }

    /// 이정표마다 그 방을 끝내고 다음 방에 들어서는지 본다. 방을 이어서 끝내는 것은 `whole_run`이 본다.
    fn every_camp(players: &[usize]) {
        let camps = greenhouse(players).level.floor_mut().camps.len();
        for camp in 0..camps {
            let mut w = from_camp(players, camp);
            let start = w.room().unwrap();
            assert!(next_room(&mut w), "{players:?} {camp} {} {:?}", NAMES[start], spots(&w));
            println!("{players:?} {camp} {} {}초", NAMES[start], w.tick / 60);
        }
    }

    #[test]
    fn first_player_finishes_alone() {
        whole_run(&[0]);
        every_camp(&[0]);
    }

    #[test]
    fn second_player_finishes_alone() {
        whole_run(&[1]);
        every_camp(&[1]);
    }

    #[test]
    fn both_finish_together() {
        whole_run(&[0, 1]);
        every_camp(&[0, 1]);
    }

    /// 한 사람이 내내 남고 다른 사람은 `every`틱마다 들어오거나 나간다. 어느 방에서든 막히지 않는다.
    #[test]
    fn joining_or_leaving_never_blocks_the_way() {
        for every in [370, 610, 950, 1500] {
            for (players, i) in [(&[0, 1][..], 0), (&[0, 1], 1)] {
                let mut w = greenhouse(players);
                while w.finished.is_none() {
                    assert!(w.tick < 600 * 60, "{every} {i} {} {:?}", NAMES[w.room().unwrap()], spots(&w));
                    if w.tick % every == every - 1 {
                        if w.players[i].is_some() { w.leave(i) } else { w.join(i) }
                    }
                    w.step([w.bot(0), w.bot(1)]);
                }
            }
        }
    }

    #[test]
    fn greenhouse_can_be_finished_with_and_without_the_story() {
        for players in [&[0][..], &[0, 1]] {
            for story in [false, true] {
                let mut w = greenhouse(players);
                w.story = story;
                tour(&mut w, 520);
                assert!(w.party.cleared.contains(&Place::Crystal) && w.faints < 6 * players.len() as u32, "{}", w.faints);
            }
        }
    }

    /// 어느 순간에 끊어도 다음 방으로 가거나 층을 끝낼 수 있어야 한다.
    fn cut_anywhere(players: &[usize]) {
        let mut stuck = vec![];
        let mut w = greenhouse(players);
        while w.finished.is_none() {
            if w.tick.is_multiple_of(300) {
                let mut again = World::new(level());
                assert!(again.restore(&w.save()));
                players.iter().for_each(|&i| again.join(i));
                if !next_room(&mut again) {
                    stuck.push(format!("{players:?} {}틱 {:?} -> {:?}", w.tick, spots(&w), spots(&again)));
                }
            }
            w.step([w.bot(0), w.bot(1)]);
        }
        assert!(stuck.is_empty(), "{stuck:#?}");
    }

    #[test]
    fn no_save_leaves_one_stuck() {
        cut_anywhere(&[0]);
    }

    #[test]
    fn no_save_leaves_two_stuck() {
        cut_anywhere(&[0, 1]);
    }

    fn put(w: &mut World, i: usize, feet: Vec3, facing: Vec3) {
        w.players[i].as_mut().unwrap().seat(feet + Vec3::Y * RADIUS, facing);
    }

    #[test]
    fn every_door_and_camp_stands_on_firm_ground() {
        let mut w = greenhouse(&[0, 1]);
        let floor = w.level.floor_mut().clone();
        let free = |w: &World, p: Vec3| w.level.blocks.iter().all(|b| b.push_out(p, RADIUS - 0.01).is_none());
        for (n, door) in floor.passages.iter().enumerate() {
            for (side, (at, _)) in door.ends.into_iter().enumerate() {
                w.pass(n, side);
                for i in 0..2 {
                    let p = w.players[i].as_ref().unwrap().pos;
                    assert!(w.level.firm(p - Vec3::Y * RADIUS) && free(&w, p), "문 {n} {side}");
                    // 무대만 구역이 없다.
                    assert_eq!(w.cameras[i].zone.is_some(), floor.room(at) != STAGE, "문 {n} {side}");
                }
            }
        }
        for (n, camp) in floor.camps.iter().enumerate() {
            let start = *camp + Vec3::new(1.4, RADIUS, 1.0);
            assert!(w.level.firm(start - Vec3::Y * RADIUS) && free(&w, start), "이정표 {n}");
            let doors = floor.passages.iter().flat_map(|d| d.ends).map(|e| e.0).chain(floor.doors.iter().map(|d| d.pos));
            assert!(doors.map(|d| d.distance(*camp)).fold(f32::MAX, f32::min) > 1.8, "이정표 {n}이 문 위에 있다");
            assert!(w.level.switches.iter().all(|s| s.pos.distance(*camp) > 1.6), "이정표 {n}");
        }
        for f in &w.level.fruits {
            assert!(free(&w, f.pos), "묻힌 과일 {}", f.pos);
        }
        for c in &floor.coins {
            assert!(w.level.blocks.iter().filter(|b| b.look != Look::Crystal).all(|b| b.push_out(*c, 0.2).is_none()), "묻힌 동전 {c}");
        }
    }

    /// 무대의 문은 테라스의 종으로만 열리고, 종은 동쪽에서만 맞힌다.
    #[test]
    fn nobody_reaches_the_stage_before_the_last_bell() {
        for i in 0..2 {
            let mut w = greenhouse(&[i]);
            w.level.enemies.clear();
            [Skill::Hook, Skill::Dash, Skill::Pound].into_iter().for_each(|s| w.party.learn(s));
            for t in 0..60 * 60 {
                let turn = t as f32 * 0.013;
                let goal = Vec3::new(66.0, 0.0, turn.sin() * 7.0);
                let mut input = Input { stick: walk(&w, i, goal), jump: t % 50 < 30, dash: t % 70 < 2, attack: true, special: i == 1 && t % 50 > 30, ..IDLE };
                if w.players[i].as_ref().unwrap().pos.x < 25.0 {
                    input = w.bot(i);
                }
                w.step([input; 2]);
                assert!(!w.level.group_on(CROWN, w.tick) && w.players[i].as_ref().unwrap().pos.x < 68.0);
            }
        }
    }

    #[test]
    fn magnet_opens_the_iron_door_and_its_treasure_can_be_taken() {
        for (weapon, taken) in [(0, 0), (FLAME, 6)] {
            let mut w = greenhouse(&[0]);
            w.party.own(weapon);
            w.heroes[0].weapon = weapon;
            w.level.enemies.clear();
            put(&mut w, 0, at(CURTAIN, 134.0, 0.0, 0.0), Vec3::X);
            let purse = w.party.purse;
            for t in 0..240 {
                let near = at(CURTAIN, if t % 120 < 60 { 140.0 } else { 145.0 }, 0.0, 0.0);
                w.step([Input { stick: walk(&w, 0, near), attack: true, jump: t % 40 < 3, ..IDLE }, IDLE]);
            }
            assert_eq!(w.party.purse - purse, taken);
        }
    }

    /// 새싹 없이는 어떤 두 번 점프로도 담과 화단과 유리 둑을 넘지 못한다.
    #[test]
    fn beds_are_too_high_without_a_bud() {
        let mut walls = vec![(YARD, Vec3::new(20.0, 7.2, 5.5), 0.0, Vec3::X), (FALLS, Vec3::new(5.0, 31.2, -29.0), 24.0, Vec3::Z)];
        let mut base = 0.0;
        for [west, _, top] in STEPS {
            walls.push((ROSE, Vec3::new(west, top, 5.5), base, Vec3::X));
            base = top;
        }
        for (room, edge, base, way) in walls {
            for again in 15..45 {
                let mut w = greenhouse(&[0]);
                w.level.enemies.clear();
                w.level.floor_mut().blades.clear();
                w.step([IDLE; 2]);
                let back = if room == ROSE { 7.5 } else { 2.0 };
                put(&mut w, 0, at(room, edge.x, base, edge.z) - way * back, way);
                w.step([IDLE; 2]);
                for t in 0..90 {
                    let goal = w.players[0].as_ref().unwrap().pos + way * 5.0;
                    w.step([Input { stick: walk(&w, 0, goal), jump: t != again, ..IDLE }, IDLE]);
                    let p = w.players[0].as_ref().unwrap();
                    assert!(p.pos.y < edge.y || p.ground.is_none(), "{} {edge} {}", NAMES[room], p.pos);
                }
            }
        }
    }

    #[test]
    fn only_a_thrown_crate_reaches_the_glass_case() {
        let mut w = greenhouse(&[0, 1]);
        let case = w.level.switches.iter().find(|s| s.group == WIND).unwrap().pos;
        for turn in 8..=16 {
            let way = Quat::from_rotation_y(turn as f32 * TAU / 16.0) * Vec3::X;
            put(&mut w, 0, case + way * (2.45 / way.abs().max_element()), -way);
            for t in 0..90 {
                w.step([Input { stick: walk(&w, 0, case), jump: t != 30, ..IDLE }, IDLE]);
            }
        }
        assert!(!w.level.group_on(WIND, w.tick));
        // 상자를 던져 넣으면 바람이 불고, 새가 선반까지 오른다.
        w.level.crates[0].pos = case + Vec3::Y * 0.7;
        let wind = w.level.floor_mut().winds[0].pos;
        put(&mut w, 1, wind, Vec3::X);
        let shelf = Vec3::new(50.0, 0.0, -6.0);
        for t in 0..300 {
            let high = w.players[1].as_ref().unwrap().pos.y > 11.5;
            let goal = if high || t > 200 { shelf } else { wind };
            let grounded = w.players[1].as_ref().unwrap().ground.is_some();
            w.step([IDLE, Input { stick: walk(&w, 1, goal), jump: t > 5, special: !grounded, ..IDLE }]);
        }
        let p = w.players[1].as_ref().unwrap().pos;
        assert!(p.y > 10.0 && p.distance(shelf) < 12.0, "{p}");
    }

    /// 날던 2P가 유리 상자 위에 내려도 빠지지 않는다.
    #[test]
    fn nobody_falls_into_the_glass_case() {
        let mut w = greenhouse(&[1]);
        let case = w.level.switches.iter().find(|s| s.group == WIND).unwrap().pos;
        put(&mut w, 1, case + Vec3::Y * 10.0, Vec3::X);
        (0..180).for_each(|_| w.step([IDLE; 2]));
        let p = w.players[1].as_ref().unwrap().pos;
        assert!(p.y > 7.0, "{p}");
    }

    #[test]
    fn coin_shelves_need_the_hidden_step_and_the_grown_bud() {
        // 선반의 동전, 뛰어오를 자리, 숨은 발판을 드러낼지, 키울 새싹, 닿는지
        for (shelf, from, ghost, bud, reached) in [
            (Vec3::new(3.9, 7.7, -6.6), Vec3::new(7.7, 1.5, -6.2), true, None, true),
            (Vec3::new(3.9, 7.7, -6.6), Vec3::new(7.7, 0.0, -6.2), false, None, false),
            (at(FALLS, 1.2, 7.8, 66.3), at(FALLS, 8.5, 3.3, 67.0), false, Some(2), true),
            (at(FALLS, 1.2, 7.8, 66.3), at(FALLS, 8.5, 0.5, 67.0), false, Some(2), false),
        ] {
            let mut taken = false;
            for again in 18..45 {
                let mut w = greenhouse(&[0]);
                w.step([IDLE; 2]);
                if ghost {
                    w.level.blocks.iter_mut().filter(|b| b.look == Look::Ghost).for_each(|b| b.reveal());
                }
                if let Some(n) = bud.filter(|_| reached) {
                    let bud = &w.level.floor_mut().sprouts[n];
                    let (block, high) = (bud.block, bud.high);
                    w.level.blocks[block].center = high;
                    w.level.floor_mut().sprouts[n].wake(0);
                }
                put(&mut w, 0, from, Vec3::NEG_X);
                w.step([IDLE; 2]);
                for t in 0..90 {
                    let stick = if t > 15 { walk(&w, 0, shelf) } else { Vec2::ZERO };
                    w.step([Input { stick, jump: t != again && t > 2, ..IDLE }, IDLE]);
                }
                taken |= !w.level.floor_mut().coins.iter().any(|c| c.distance(shelf) < 1.0);
            }
            assert_eq!(taken, reached, "{shelf} {from}");
        }
    }

    /// 어느 대롱을 들고 언제 도착해도 새싹을 타고 올라간다.
    #[test]
    fn buds_grow_for_every_weapon() {
        for (weapon, late) in [(0, 0), (GUST, 20), (FLAME, 0), (FLAME, 45), (FLAME, 90)] {
            let mut w = greenhouse(&[0]);
            w.party.own(weapon);
            w.heroes[0].weapon = weapon;
            (0..late).for_each(|_| w.step([IDLE; 2]));
            while w.room() != Some(STAGE) {
                assert!(w.tick < 300 * 60, "{weapon} {late} {} {:?}", NAMES[w.room().unwrap()], spots(&w));
                w.step([w.bot(0), w.bot(1)]);
            }
        }
    }

    /// 한 스위치가 떨어진 것들을 열면 컷을 나눠 저마다 가까이서 비춘다.
    #[test]
    fn far_apart_gates_get_their_own_shots() {
        use crate::cinema::tests::{each_part_gets_a_shot, visit};
        each_part_gets_a_shot(visit(crate::castle::Place::Crystal), 1, 80.0, 2);
    }
}
