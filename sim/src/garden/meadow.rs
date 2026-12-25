//! 정원의 긴 풀밭. 자리는 `docs/LEVEL_DESIGN.md` 5장의 것이고, x는 방의 서쪽 끝부터 잰다.
//! 북쪽의 단(z -12~5)으로 나갔다가, 남쪽의 내리막(z 5~12)으로 돌아온다. x가 0보다 작은 곳은 `wheel`의 골짜기다.
//! 처음 풀밭의 북쪽(z -34~-12)은 언덕과 나무 위 길이다. 큰길의 것을 하나씩 비켜 가고 굴뚝 앞에서 다시 만난다.

use glam::{Quat, Vec2, Vec3};

use super::{MEADOW, wheel};
use super::tree::{post, spring};
use crate::camera::{BEHIND, Shot, View, Way};
use crate::castle::{Blade, HEDGE, Wind};
use crate::level::{Block, EnemyKind, Lesson, Level, Look, Sign, Switch, SwitchKind};
use crate::rooms::{Bot, bell, plate, slide};
use crate::rpg::Skill;
use crate::{Input, RADIUS, World};

/// 풀밭의 길이와, 골짜기를 더한 방의 길이.
const LONG: f32 = 345.0;
pub(super) const WIDE: f32 = wheel::WIDE + LONG;
const DEEP: [f32; 2] = [-12.0, 12.0];
/// 나가는 단과 돌아오는 내리막을 가르는 울타리의 남쪽 면.
const HALF: f32 = 5.0;
const NORTH: [f32; 2] = [DEEP[0], HALF];
/// 넓은 북쪽의 끝과, 거기서 큰길로 다시 모이는 벽의 x.
const FAR: f32 = -34.0;
const MEET: f32 = 206.0;
/// 북쪽 언덕의 서쪽 끝, 동쪽 끝, 북쪽 끝, 남쪽 끝, 윗면. 한 단씩 올라 T1과 같은 높이가 된다.
pub const HILLS: [[f32; 5]; 4] = [[52.0, 66.0, -30.0, -18.0, 2.4], [70.0, 84.0, -33.0, -21.0, 4.8], [86.0, 100.0, -27.0, -15.0, 6.8], [100.0, 120.0, FAR, -12.0, 5.2]];
/// 가시 이랑 위로 놓인 나무 꼭대기의 가운데와 윗면(x, y, z), 그리고 폭.
pub const CROWNS: [[f32; 3]; 7] = [[137.5, 6.0, -17.0], [148.0, 7.6, -22.0], [159.0, 9.4, -26.0], [170.0, 10.6, -21.0], [181.0, 10.6, -26.0], [191.5, 9.0, -21.0], [202.0, 7.0, -16.5]];
pub const CROWN: f32 = 6.4;
/// 내리막의 가운데.
const LANE: f32 = 8.5;
/// 들어서는 자리와 나오는 쪽.
pub(super) const ENTER: (Vec3, Vec3) = (Vec3::new(5.0, 0.0, -6.6), Vec3::Z);
/// 끝난 뒤 앞마당으로 나가는 문의 자리와 나오는 쪽. 벼랑 위에 있다.
pub(super) const LEAVE: (Vec3, Vec3) = (Vec3::new(wheel::WIDE + 33.0, 12.4, -11.0), Vec3::Z);

const ORB: usize = MEADOW + 1;
/// 밟고 나서 5초 동안 덧문이 열린다.
const ROPE: usize = MEADOW + 2;
const LATCH: usize = MEADOW + 3;
const ROOT: usize = MEADOW + 4;
/// 벼랑 밑 구멍의 발판은 바람을, 벼랑 위의 발판은 디딤돌을 부른다.
const GUST: usize = MEADOW + 5;
const STEPS: usize = MEADOW + 6;

/// 내리막의 꺾이는 자리(x, y). 서쪽으로 내려가고, 사이가 빈 두 곳은 굴러야 뛰어넘는다.
const SLIDES: [&[[f32; 2]]; 3] = [
    &[[345.0, 20.8], [322.0, 20.8], [304.0, 16.0], [300.0, 16.0]],
    &[[277.0, 14.0], [262.0, 14.0], [250.0, 12.8], [238.0, 12.8], [222.0, 8.2], [206.0, 8.2], [192.0, 4.4], [189.0, 4.4]],
    &[[167.0, 2.6], [150.0, 2.6], [132.0, 1.4], [100.0, 1.4], [80.0, 0.0]],
];
const GAPS: [[f32; 2]; 2] = [[277.0, 300.0], [167.0, 189.0]];
/// 고양이가 구르기 시작해 뛸 때까지.
const CHUTES: [[f32; 2]; 2] = [[299.0, 323.0], [188.0, 207.0]];

const GHOST: Vec3 = Vec3::new(232.0, 11.0, -3.5);
const HOP: Vec3 = Vec3::new(283.0, 15.6, 1.0);
const SOAR: Vec3 = Vec3::new(330.0, 20.8, 0.0);
const RISE: Vec3 = Vec3::new(19.0, 0.0, -9.0);
/// 이 높이를 넘어야 울타리를 지난다.
const OVER: f32 = 32.8;

/// `at`은 방의 서쪽 끝 x다. 풀밭의 자리는 골짜기의 동쪽 끝부터 잰다.
pub(super) fn build(l: &mut Level, at: f32) {
    let at = at + wheel::WIDE;
    wheel::build(l, at);
    let v = |x: f32, y: f32, z: f32| Vec3::new(at + x, y, z);
    // 넓은 도랑과 골짜기에는 바닥이 없다.
    l.ground([at - wheel::WIDE, at - wheel::VALLEY], NORTH);
    l.ground([at, at + 120.0], [FAR, DEEP[1]]);
    l.ground([at + 134.0, at + 220.0], NORTH);
    l.ground([at + 244.0, at + LONG], NORTH);
    edges(l, at);
    north(l, at);
    for (west, east, top) in [(100.0, 120.0, 5.2), (134.0, 206.0, 5.2), (206.0, 220.0, 10.4), (244.0, 262.0, 10.4), (264.0, 298.0, 15.6), (298.0, 345.0, 20.8)] {
        l.wall(v(west, -2.0, NORTH[0]), v(east, top, NORTH[1] - 0.4), Look::Prop);
    }
    fences(l, at);
    slopes(l, at);

    // 1 풀밭의 무리: 공 하나를 굴리면 넷이 함께 쓰러진다.
    l.add_nest(EnemyKind::Chaser, v(44.0, 0.6, -1.0), Vec3::X);
    for (x, z) in [(60.0, -4.0), (65.0, -1.0), (70.0, -5.0), (76.0, -2.0)] {
        l.add_enemy(EnemyKind::Chaser, v(x, 0.6, z), Vec3::Z);
    }
    for x in [86.0, 93.0] {
        l.wall(v(x - 0.4, 0.0, NORTH[0]), v(x + 0.4, 0.8, NORTH[1] - 0.4), Look::Hedge);
    }
    // 4 가시 이랑: 밀대 셋이 서로 다른 쪽을 비운다. 공을 틀어 사이로 빠진다.
    l.add_nest(EnemyKind::Chaser, v(138.0, 5.8, -5.0), Vec3::Z);
    l.bramble([at + 142.0, at + 198.0], [NORTH[0], NORTH[1] - 0.4], 5.2);
    let blade = |l: &mut Level, x: f32, y: f32, [north, south]: [f32; 2], radius: f32, phase: f32| {
        let (from, to) = (v(x, y + 0.9, north), v(x, y + 0.9, south));
        l.floor_mut().blades.push(Blade { from, to, period: 210, phase, radius, lamp: None, frost: Default::default() });
    };
    for (x, ends, phase) in [(156.0, [-10.8, -2.5], 0.0), (174.0, [-4.0, 3.4], 0.3), (191.0, [-10.8, -2.5], 0.6)] {
        blade(l, x, 5.2, ends, 1.1, phase);
    }
    l.add_enemy(EnemyKind::Chaser, v(202.0, 5.8, -7.0), Vec3::Z);
    // 5 아무것도 없는 곳: 24m 골짜기 가운데에 숨은 발판이 있다.
    l.add_enemy(EnemyKind::Spiky, v(213.0, 11.0, -3.5), Vec3::Z);
    l.slab(GHOST + Vec3::X * at, Vec2::splat(4.0), Look::Ghost);
    // 6 울타리 굴뚝
    l.wall(v(256.4, 13.4, NORTH[0]), v(257.0, 19.3, NORTH[1] - 0.4), Look::Prop);
    l.wall(v(262.2, 0.0, NORTH[0]), v(264.0, 19.3, NORTH[1] - 0.4), Look::Hedge);
    // 꼭대기는 거친 면과 나란해야 손이 닿는다.
    l.wall(v(262.0, 19.3, NORTH[0]), v(264.0, 20.0, NORTH[1] - 0.4), Look::Hedge);
    l.rough(at + 257.2, 1.0, [13.4, 19.3], [NORTH[0], NORTH[1] - 0.4]);
    l.rough(at + 262.0, -1.0, [10.4, 19.3], [NORTH[0], NORTH[1] - 0.4]);
    // 7 구슬, 8 밑으로 위로: 13m 울타리의 작은 구멍과, 넘어가는 바람
    l.switch(SwitchKind::Orb(Skill::Beast), ORB, v(272.0, 17.0, -3.5));
    for (from, to) in [((15.6, NORTH[0]), (29.0, -7.2)), ((15.6, -4.8), (29.0, NORTH[1] - 0.4)), ((17.2, -7.2), (29.0, -4.8))] {
        l.wall(v(288.0, from.0, from.1), v(290.0, to.0, to.1), Look::Hedge);
    }
    let hatch = l.wall(v(288.5, 15.6, -7.2), v(289.5, 17.2, -4.8), Look::Gate(ORB));
    slide(l, ORB, hatch, Vec3::NEG_Y * 1.8, true);
    // 10 밧줄과 덧문. 새는 바람을 타고 울타리를 넘는다.
    plate(l, ROPE, v(303.0, 20.8, -9.0), Some(300));
    // 12 뿌리 문: 안쪽 종을 쳐야 처음의 풀밭으로 열린다. 두 종 앞의 담은 울타리 너머에서 쏘는 방울을 막는다.
    for (group, x, y, [west, east]) in [(LATCH, 343.8, 20.8, [338.0, 345.0]), (ROOT, 1.2, 0.0, [0.0, 8.0])] {
        l.wall(v(west, y, 9.6), v(east, y + 4.5, 10.0), Look::Prop);
        l.switches.push(bell(group, v(x, y + 1.8, 11.0), None));
    }
    cliff(l, at);

    // 구슬을 얻으면 바람 둘이 울타리를 넘겨 주고, 내리막의 빈틈에서는 새를 하늘길로 올린다.
    for (pos, radius, height, group) in [(HOP, 2.2, 16.0, Some(ORB)), (SOAR, 2.2, 17.0, Some(ORB)), (RISE, 2.4, 15.0, Some(GUST)), (Vec3::new(287.0, 9.0, LANE), 3.2, 25.0, None), (Vec3::new(176.5, -1.0, LANE), 3.2, 23.0, None)] {
        l.floor_mut().winds.push(Wind { pos: pos + Vec3::X * at, radius, height, group, on: false, anyone: false });
    }
    for (x, y, phase) in [(244.0, 12.8, 0.0), (125.0, 1.4, 0.0), (104.0, 1.4, 0.5)] {
        blade(l, x, y, [6.4, 10.6], 0.9, phase);
    }

    let north = NORTH;
    l.net([at + 120.0, at + 134.0], north, -1.0);
    l.net([at + 220.0, at + 244.0], north, 4.0);
    for ([west, east], top) in GAPS.into_iter().zip([8.0, -1.0]) {
        l.net([at + west, at + east], [HALF, DEEP[1]], top);
    }

    let floor = l.floor_mut();
    let sky = |[from, to]: [f32; 2], y: f32| (0..6).map(move |n| Vec3::new(from + (to - from) * n as f32 / 5.0, y - 6.0 * n as f32 / 5.0, LANE));
    let coins = [(52.0, 1.5, -3.0), (90.0, 2.5, -3.0), (127.0, 9.5, -3.5), (148.0, 7.8, 2.0), (174.0, 7.8, -8.0), (232.0, 12.5, -3.5), (226.0, 13.0, -3.5), (238.0, 13.0, -3.5), (259.6, 15.0, -3.5), (289.0, 30.0, 1.0), (314.0, 19.6, LANE), (308.0, 18.0, LANE), (230.0, 11.4, LANE), (200.0, 7.5, LANE), (140.0, 2.9, LANE), (40.0, 9.4, -9.0)];
    floor.coins.extend(coins.map(|(x, y, z)| Vec3::new(x, y, z)).into_iter().chain(sky([276.0, 244.0], 31.0)).chain(sky([168.0, 140.0], 19.0)).map(|c| c + Vec3::X * at));
    // 문서의 자리에서 조금씩 옮겼다. 넓은 방의 이정표는 깊이를 보지 않으므로 나란한 두 길의 것이 서로 닿지 않아야 한다.
    floor.camps.extend([(8.0 - wheel::WIDE, 0.0, -1.0), (8.0, 0.0, 0.0), (18.0, 0.0, -1.0), (106.0, 5.2, 0.0), (136.5, 5.2, 1.0), (208.0, 10.4, 0.0), (249.0, 10.4, -3.0), (281.0, 15.6, -8.0), (301.5, 20.8, 0.0), (214.0, 8.2, LANE), (110.0, 1.4, LANE), (29.2, 12.4, -10.6)].map(|(x, y, z)| v(x, y, z)));
    for (spot, big) in [(v(22.0, 0.8, 3.0), false), (v(112.0, 6.0, 2.0), false), (v(250.0, 11.2, 2.0), false), (v(343.0, 21.6, -10.0), true), (v(294.0, 16.4, -9.0), false), (v(218.0, 9.0, 11.0), false), (v(144.0, 3.2, 11.0), false)] {
        l.add_fruit(spot, big);
    }
    post(l, Lesson::Ride, v(148.0, 11.1, -3.5), Vec3::Z);
    post(l, Lesson::Shoot, v(226.0, 16.8, -3.5), Vec3::Z);
    post(l, Lesson::WallKick, v(255.8, 15.2, -3.5), Vec3::Z);
    for (pos, across) in [(HOP + Vec3::new(0.0, 6.0, -3.0), Vec3::X), (SOAR + Vec3::new(0.0, 6.0, 4.0), Vec3::NEG_X), (RISE + Vec3::new(0.0, 5.0, -2.5), Vec3::X)] {
        l.signs.push(Sign { lesson: Lesson::Glide, player: 1, pos: pos + Vec3::X * at, across });
    }

    let line = |dir: Vec3, shot: Shot| View::Chase { way: Way::Line(dir), shot };
    // 공을 타거나 굴러 내려갈 때는 낮고 넓게, 하늘길을 나는 새는 밑의 고양이가 함께 보이게 높이서 본다.
    let ride = Shot { back: 11.0, up: 5.5, lens: 68.0, ..BEHIND };
    let roll = Shot { back: 8.5, up: 3.8, lens: 70.0, ..BEHIND };
    let sky = Shot { back: 13.0, up: 8.0, ahead: 7.0, aim: -3.0, lens: 66.0, solid: true };
    let zones = [
        // 남쪽에서 보면 내리막이 굴뚝을 가린다.
        (v(248.0, 9.0, -12.0), v(262.4, 27.0, 4.8), View::side(Vec3::Z, v(0.0, 0.0, -3.5))),
        // 벼랑 위에서는 지나온 풀밭을 내다본다.
        (v(23.5, 12.0, -12.0), v(36.5, 60.0, -5.5), View::far(Vec3::X, 14.0, 8.0, -1.0)),
        (v(14.0, -20.0, -12.0), v(56.0, 60.0, -4.8), line(Vec3::NEG_Z, Shot { back: 8.5, ..BEHIND })),
        // 동쪽 끝에서는 울타리 너머의 내리막을, 넘은 다음에는 그대로 위로 올라가 담 뒤의 종과 돌아가는 문을 함께 본다.
        (v(327.0, -20.0, -12.0), v(346.0, 60.0, 4.8), View::far(Vec3::Z, 17.0, 7.0, 0.5)),
        (v(328.0, -20.0, 4.8), v(346.0, 60.0, 13.0), View::top(Vec3::Z)),
        (v(134.0, -20.0, -12.0), v(200.0, 60.0, 4.8), line(Vec3::X, ride)),
        // 땅에서 두 번 뛰어서는 닿지 않는 높이다.
        (v(225.0, 23.5, 4.8), v(300.0, 60.0, 13.0), line(Vec3::NEG_X, sky)),
        (v(125.0, 11.8, 4.8), v(187.0, 60.0, 13.0), line(Vec3::NEG_X, sky)),
        (v(-1.0, -20.0, 4.8), v(LONG + 1.0, 60.0, 13.0), line(Vec3::NEG_X, roll)),
        (v(-1.0, -20.0, FAR), v(LONG + 1.0, 60.0, 4.8), View::behind(Vec3::X)),
    ];
    zones.into_iter().for_each(|(low, high, view)| l.zone(low, high, view));
    l.floor_mut().reveals.push((2, View::fixed(v(-wheel::WIDE - 22.0, 24.0, 34.0), v(-20.0, 0.0, -10.0))));
}

/// 방의 둘레. 골짜기와 나무 위 길의 남쪽은 트여 있다.
fn edges(l: &mut Level, at: f32) {
    let mut side = |[west, north]: [f32; 2], [east, south]: [f32; 2], low: f32, high: f32| {
        if high > low {
            l.wall(Vec3::new(at + west, low - 2.0, north), Vec3::new(at + east, high, south), Look::Hedge);
        }
        l.wall(Vec3::new(at + west, high, north), Vec3::new(at + east, 60.0, south), Look::Unseen);
    };
    let (far, bank) = (-wheel::WIDE, -wheel::VALLEY);
    side([far - 1.0, NORTH[0] - 1.0], [far, NORTH[1] + 1.0], 0.0, HEDGE);
    for [north, south] in [[NORTH[0] - 1.0, NORTH[0]], [NORTH[1], NORTH[1] + 1.0]] {
        side([far, north], [bank, south], 0.0, HEDGE);
        side([bank, north], [0.0, south], -20.0, -20.0);
    }
    // 바퀴에서 내리는 자리만 열린 서쪽 끝
    side([-1.0, FAR - 1.0], [0.0, wheel::MIDDLE - 4.0], 0.0, HEDGE);
    side([-1.0, wheel::MIDDLE + 4.0], [0.0, DEEP[1]], 0.0, HEDGE);
    side([-1.0, FAR - 1.0], [MEET, FAR], 0.0, HEDGE);
    side([-1.0, DEEP[1]], [LONG + 1.0, DEEP[1] + 1.0], 0.0, HEDGE);
    side([LONG, DEEP[0]], [LONG + 1.0, DEEP[1]], 0.0, HEDGE);
    // 두 길이 모인 다음부터는 큰길 하나다.
    side([MEET, FAR - 1.0], [MEET + 1.0, DEEP[0]], 0.0, HEDGE);
    side([MEET, DEEP[0] - 1.0], [LONG + 1.0, DEEP[0]], 0.0, HEDGE);
    // 공이 이랑의 북쪽으로 굴러 나가지 않는다.
    l.wall(Vec3::new(at + 142.0, 3.0, DEEP[0] - 0.6), Vec3::new(at + 198.0, 6.0, DEEP[0]), Look::Hedge);
}

/// 처음 풀밭의 북쪽. 언덕을 밟아 T1로 오르고, 나무 꼭대기를 건너 이랑의 끝에 내린다.
fn north(l: &mut Level, at: f32) {
    for [west, east, north, south, top] in HILLS {
        l.wall(Vec3::new(at + west, -2.0, north), Vec3::new(at + east, top, south), Look::Prop);
    }
    for [x, y, z] in CROWNS {
        l.slab(Vec3::new(at + x, y, z), Vec2::splat(CROWN), Look::Prop);
    }
    l.net([at + 120.0, at + MEET], [FAR, DEEP[0]], 1.0);
    l.add_nest(EnemyKind::Chaser, Vec3::new(at + 34.0, 0.6, -24.0), Vec3::X);
    l.add_enemy(EnemyKind::Spiky, Vec3::new(at + 108.0, 5.8, -22.0), Vec3::Z);
    for (x, y, z, big) in [(77.0, 5.6, -27.0, false), (170.0, 11.4, -21.0, true)] {
        l.add_fruit(Vec3::new(at + x, y, z), big);
    }
    let coins = [[59.0, 3.4, -24.0], [77.0, 5.8, -24.0], [93.0, 7.8, -21.0], [142.7, 9.4, -19.5], [153.5, 11.2, -24.0], [164.5, 13.0, -23.5], [175.5, 13.6, -23.5], [186.2, 12.6, -23.5], [196.7, 10.8, -18.8]];
    l.floor_mut().coins.extend(coins.map(|[x, y, z]| Vec3::new(at + x, y, z)));
}

/// 나가는 길과 돌아오는 길을 가르는, 비치는 울타리. 동쪽 끝만 바람으로 넘을 수 있다.
fn fences(l: &mut Level, at: f32) {
    let [north, south] = [HALF - 0.4, HALF];
    let v = |x: f32, y: f32, z: f32| Vec3::new(at + x, y, z);
    let mut lattice = |[west, east]: [f32; 2], [low, high]: [f32; 2]| {
        l.wall(v(west, low, north), v(east, high, south), Look::Barrier);
        if high < OVER {
            l.wall(v(west, high, north), v(east, 60.0, south), Look::Unseen);
        }
        l.wall(v(west, -2.0, north), v(east, low, south), Look::Unseen);
    };
    for (span, high) in [
        ([0.0, 10.0], [0.0, 4.0]),
        ([10.0, 13.0], [4.0, 4.6]),
        ([13.0, 100.0], [0.0, 4.0]),
        ([100.0, 142.0], [5.2, 8.7]),
        ([142.0, 206.0], [5.2, 10.0]),
        ([206.0, 244.0], [10.4, 14.4]),
        ([244.0, 264.0], [10.4, 17.0]),
        ([264.0, 298.0], [15.6, 19.2]),
        ([298.0, 322.0], [20.8, 24.8]),
        ([322.0, 333.0], [20.8, OVER]),
        ([333.0, 337.0], [24.8, OVER]),
        ([337.0, 339.0], [20.8, OVER]),
        ([339.0, 342.0], [24.8, OVER]),
        ([342.0, 345.0], [20.8, OVER]),
    ] {
        lattice(span, high);
    }
    // 구멍 밑의 보이지 않는 벽은 문짝이 대신한다.
    for (group, [west, east], low, latch) in [(ROOT, [10.0, 13.0], 0.0, true), (ROPE, [333.0, 337.0], 20.8, false), (LATCH, [339.0, 342.0], 20.8, true)] {
        let hole = l.blocks.iter().rposition(|b| b.look == Look::Unseen && (b.center.x - at - (west + east) / 2.0).abs() < 0.1 && b.center.y < low + 4.0).expect("방금 놓았다");
        l.blocks[hole] = Block { center: v((west + east) / 2.0, (low - 2.0) / 2.0, (north + south) / 2.0), half: Vec3::new((east - west) / 2.0, (low + 2.0) / 2.0, 0.2), rot: Quat::IDENTITY, look: Look::Unseen };
        let block = l.wall(v(west, low, north), v(east, low + 4.0, south), Look::Gate(group));
        slide(l, group, block, Vec3::NEG_Y * 4.2, latch);
    }
}

/// 11 긴 내리막. 평평한 자리에만 밀대와 울타리가 있다.
fn slopes(l: &mut Level, at: f32) {
    for part in SLIDES {
        for way in part.windows(2) {
            let [from, to] = [way[0], way[1]].map(|[x, y]| Vec3::new(at + x, y, LANE));
            let dir = (to - from).normalize();
            let rot = Quat::from_rotation_arc(Vec3::NEG_X, dir) * Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2);
            let half = Vec3::new((DEEP[1] - HALF) / 2.0, 1.0, from.distance(to) / 2.0);
            let look = if dir.y == 0.0 { Look::Floor } else { Look::Slope };
            l.blocks.push(Block { center: from.midpoint(to) - rot * Vec3::Y, half, rot, look });
        }
    }
    for (x, y) in [(267.0, 14.0), (155.0, 2.6), (114.0, 1.4)] {
        l.wall(Vec3::new(at + x - 0.4, y, HALF), Vec3::new(at + x + 0.4, y + 0.8, DEEP[1]), Look::Hedge);
    }
}

/// 13, 14 벼랑: 고양이가 밑에서 바람을 켜면, 새가 날아올라 디딤돌을 내보낸다. 혼자면 밑의 발판이 둘 다 한다.
fn cliff(l: &mut Level, at: f32) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(at + x, y, z);
    l.wall(v(24.0, 0.0, -12.0), v(36.0, 11.7, -9.6), Look::Prop);
    l.wall(v(24.0, 0.0, -9.6), v(28.4, 11.7, -6.0), Look::Prop);
    l.wall(v(31.6, 0.0, -9.6), v(36.0, 11.7, -6.0), Look::Prop);
    l.wall(v(28.4, 2.4, -9.6), v(31.6, 11.7, -6.0), Look::Prop);
    l.slab(v(30.0, 12.4, -9.0), Vec2::new(12.0, 6.0), Look::Prop);
    // 구멍은 돌아온 뒤에 열린다. 먼저 열리면 풀밭을 건너뛸 수 있다.
    let door = l.wall(v(28.4, 0.0, -6.5), v(31.6, 2.4, -6.1), Look::Gate(ROOT));
    slide(l, ROOT, door, Vec3::NEG_Y * 2.6, true);
    let den = v(30.0, 0.0, -8.0);
    plate(l, GUST, den, None);
    l.switches.push(Switch { kind: SwitchKind::Plate, solo_pos: den, ..bell(STEPS, v(28.0, 12.4, -7.8), None) });
    for (x, y) in [(46.0, 4.4), (40.0, 8.4)] {
        // 벼랑 속에서 미끄러져 나온다.
        let block = l.slab(v(33.4, y, -9.0), Vec2::new(5.0, 4.0), Look::Floor);
        slide(l, STEPS, block, Vec3::X * (x - 33.4), true);
    }
    // 15 벼랑의 문
    l.switch(SwitchKind::Touch, MEADOW, v(35.0, 13.4, -7.0));
}

pub(super) fn goal(w: &World) -> &'static str {
    let on = |group| w.level.group_on(group, w.tick);
    let wheel = w.level.floor.as_ref().and_then(|f| f.wheel.as_ref());
    if !on(ORB) && wheel.is_some_and(|w| w.aboard.contains(&true) && w.gone < wheel::ROLL) {
        "종을 쏴 빗장을 내리자"
    } else if !on(ORB) && wheel.is_some_and(|w| w.gone == 0.0) {
        "큰 물레바퀴에 올라타자"
    } else if !on(ORB) {
        "동쪽 끝의 구슬을 찾자"
    } else if !on(LATCH) {
        "변신해 울타리를 지나자"
    } else if !on(ROOT) {
        "구르거나 날아서 내려가자"
    } else if !on(STEPS) {
        "벼랑 밑 발판을 밟자"
    } else {
        "벼랑 위의 바람개비로 가자"
    }
}

/// 방 안에 있고 아직 끝내지 않았을 때의 자동 입력. 끝낸 뒤 나가는 것은 `garden::bot`이 한다.
pub(super) fn bot(bot: &Bot, at: f32) -> Input {
    let at = at + wheel::WIDE;
    if bot.p.pos.x < at {
        return wheel::bot(bot, at);
    }
    let v = |x: f32, y: f32, z: f32| Vec3::new(at + x, y, z);
    let go = |x: f32, y: f32, z: f32| bot.go(at + x, y, z);
    let p = bot.p;
    let q = p.pos - Vec3::X * at;
    let (x, y) = (q.x, bot.feet().y);
    let on = |group| bot.on(group);
    let bird = bot.i == 1;
    let lane = -3.5 + bot.lane;
    if q.z > HALF {
        return homeward(bot, at);
    }
    if on(ROOT) && x < 99.0 {
        return cliffs(bot, at);
    }
    match x {
        ..100.0 if y < 5.0 => if x < 95.0 { go(x + 10.0, 0.0, lane) } else { spring(bot, v(110.0, 5.2, lane), Vec2::new(20.0, 16.0)) },
        ..134.0 => spring(bot, v(170.0, 5.2, lane), Vec2::new(72.0, 16.0)),
        ..199.0 if y < 9.0 => {
            // 밀대가 비운 쪽으로 미리 튼다.
            let way = match x { ..155.0 => 2.4, ..173.0 => -8.2, _ => 2.4 };
            bot.ride([at + 134.0, at + 142.0], v(136.0, 5.2, 0.0), [at + 141.0, at + 198.6], way)
        }
        ..206.5 if y < 10.0 => spring(bot, v(213.0, 10.4, lane), Vec2::new(14.0, 16.0)),
        ..230.0 if y > 9.0 && p.stood < 10.9 => {
            if bot.w.level.blocks.iter().any(|b| b.look == Look::Ghost) {
                let stand = v(217.5, 10.4, -3.5 + bot.lane * 0.7);
                let near = (stand - p.pos).with_y(0.0).length() < 0.8;
                let turned = p.facing.x > 0.99;
                return if near { Input { attack: turned, ..bot.walk(p.pos + Vec3::X * if turned { 0.0 } else { 0.4 }) } } else { bot.walk(stand) };
            }
            spring(bot, GHOST + Vec3::new(at, 0.0, bot.lane * 0.7), Vec2::splat(4.0))
        }
        ..244.0 => spring(bot, v(253.0, 10.4, lane), Vec2::new(18.0, 16.0)),
        262.0..264.5 if y > 18.0 => bot.walk(v(270.0, 15.6, lane)),
        257.2..262.5 if y > 10.6 || x > 259.0 => {
            // 스틱을 기울인 채 들어서면 화면이 돌아도 스틱의 방향은 그대로다.
            let camera = bot.w.cameras[bot.i];
            // 턱이 가까우면 동쪽 벽만 되풀이해 차고, 손이 닿으면 차지 않고 짚고 오른다.
            let kick = if p.vel.y > 0.0 { p.held.jump } else { y < 18.6 && p.wall.is_some() && !p.held.jump };
            let input = if y > 16.8 { Input { stick: Vec2::new(camera.right().x, camera.heading.x), jump: kick, ..Default::default() } } else { bot.climb(1.0) };
            input
        }
        ..262.5 => bot.walk(v(260.5, 10.4, lane)),
        _ if !on(ORB) => go(272.0, 15.6, -3.5),
        ..288.5 if bird => fly(bot, HOP + Vec3::X * at, v(296.0, 0.0, 0.0), 29.6),
        ..291.0 if y > 25.0 => fly(bot, HOP + Vec3::X * at, v(296.0, 0.0, 0.0), 29.6),
        ..291.0 => bot.walk(v(if (q.z + 6.0).abs() < 0.6 { 293.0 } else { 285.0 }, 0.0, -6.0)),
        ..298.0 => spring(bot, v(321.0, 20.8, lane), Vec2::new(46.0, 16.0)),
        _ if on(LATCH) => bot.walk(v(340.5, 0.0, if (x - 340.5).abs() < 0.8 { LANE } else { 2.5 })),
        _ if bird => fly(bot, SOAR + Vec3::X * at, v(330.0, 0.0, LANE), OVER + 0.3),
        // 밧줄을 놓자마자 덧문으로 달린다.
        _ if on(ROPE) => bot.walk(v(335.0, 0.0, if x > 334.0 { LANE } else { 2.5 })),
        _ => bot.walk(v(303.0, 0.0, -9.0)),
    }
}

/// 내리막을 굴러 서쪽으로 돌아온다. 새는 빈틈의 바람을 탄다.
fn homeward(bot: &Bot, at: f32) -> Input {
    let v = |x: f32, y: f32, z: f32| Vec3::new(at + x, y, z);
    let p = bot.p;
    let x = p.pos.x - at;
    let lane = LANE + bot.lane;
    // 담을 돌아 종 앞에 선다.
    for (group, wait, way) in [(LATCH, 335.0, 1.0), (ROOT, 11.5, -1.0)] {
        if !bot.on(group) && (x - wait) * way > -50.0 {
            let ready = (p.pos.z - 11.0).abs() < 0.4 && (x - wait) * way > -1.5;
            let turned = p.facing.x * way > 0.98;
            return Input { attack: ready && turned, ..bot.walk(if ready && !turned { p.pos + Vec3::X * way * 0.4 } else if ready { p.pos } else { v(wait, 0.0, 11.0) }) };
        }
    }
    if x < 60.0 {
        return bot.walk(v(11.5, 0.0, if (x - 11.5).abs() < 0.6 { 1.0 } else { LANE }));
    }
    let glide = bot.i == 1 && p.ground.is_none() && !p.air_jump;
    let glide = |input: Input| Input { special: glide, ..input };
    for ([west, east], chute) in GAPS.into_iter().zip(CHUTES) {
        if (west..chute[1] + 7.0).contains(&x) {
            let land = SLIDES.iter().map(|s| s[0]).find(|s| s[0] == west).expect("빈틈 뒤에는 바닥이 있다");
            let over = x < east + 2.0;
            let input = if over { spring(bot, v(west - 7.0, land[1], lane), Vec2::new(13.0, 6.0)) } else { bot.go(at + x - 10.0, 0.0, lane) };
            // 멈춘 채로는 구르지 못한다. 느리면 미끄럼 위로 돌아가 다시 달린다.
            let slow = p.vel.x > if x < east + 5.0 { -15.0 } else if x < chute[1] { -3.0 } else { 0.5 };
            if p.ground.is_some() && slow && !(bot.i == 1 && x < east + 5.0) {
                return bot.walk(v(x + 10.0, 0.0, lane));
            }
            return glide(Input { roll: p.vel.x < -9.0, stick: bot.walk(v(x - 10.0, 0.0, lane)).stick, ..input });
        }
    }
    glide(bot.go(at + x - 10.0, 0.0, lane))
}

/// 벼랑으로 오른다. 둘이면 1P가 구멍에 남고, 혼자인 새는 바람이 남아 있는 동안 난다.
fn cliffs(bot: &Bot, at: f32) -> Input {
    let v = |x: f32, y: f32, z: f32| Vec3::new(at + x, y, z);
    let p = bot.p;
    let (x, y, z) = (p.pos.x - at, bot.feet().y, p.pos.z);
    let on = |group| bot.on(group);
    let bird = bot.i == 1;
    if y > 11.5 && (23.5..36.5).contains(&x) && z < -5.5 {
        if !on(STEPS) {
            return bot.walk(v(28.0, 0.0, -7.8));
        }
        // 다음 방으로는 함께 가므로 둘 다 오른 뒤에 다가간다.
        let all = bot.w.players.iter().flatten().all(|p| p.ground.is_some() && p.pos.y > 12.4);
        return bot.walk(if all { v(34.8, 0.0, -7.4) } else { v(29.5, 0.0, -8.0) });
    }
    if bird && (on(GUST) || y > 3.0 && x < 24.0) && (p.ground.is_none() || x < 28.0 || z > -6.0) {
        if z > -6.5 && x > 24.0 && p.ground.is_some() {
            return bot.walk(v(21.0, 0.0, -4.5));
        }
        return fly(bot, RISE + Vec3::X * at, v(27.0, 0.0, -8.8), 12.7);
    }
    // 구멍에서 나온다.
    let den = (28.3..31.7).contains(&x) && z < -5.8 && y < 1.0;
    let out = bot.w.level.gates.iter().any(|g| g.group == STEPS && g.t >= 1.0);
    if out {
        return match y {
            _ if den => bot.walk(v(30.0, 0.0, -4.0)),
            _ if p.stood > 8.0 => spring(bot, v(33.0, 12.4, -9.0), Vec2::new(6.0, 6.0)),
            _ if p.stood > 4.0 => spring(bot, v(40.0, 8.4, -9.0), Vec2::new(5.0, 4.0)),
            _ if x < 46.0 && z < -4.8 || x < 43.0 => bot.walk(v(47.0, 0.0, -3.5)),
            _ => spring(bot, v(46.0, 4.4, -9.0), Vec2::new(5.0, 4.0)),
        };
    }
    if bird && !bot.w.solo() {
        return bot.walk(v(21.0, 0.0, -4.5));
    }
    bot.walk(if den || (x - 30.0).abs() < 0.6 && z < -3.0 { v(30.0, 0.0, -8.0) } else { v(30.0, 0.0, -4.0) })
}

/// 바람 기둥 `column`을 타고 발이 `over`를 넘으면 `out`으로 활공한다.
fn fly(bot: &Bot, column: Vec3, out: Vec3, over: f32) -> Input {
    let p = bot.p;
    let away = (column - p.pos).with_y(0.0).length();
    let high = p.pos.y - RADIUS;
    if p.ground.is_some() && high < over - 1.0 {
        return Input { jump: away < 0.8 && !p.held.jump, ..bot.walk(column) };
    }
    // 기둥을 벗어난 뒤에는 되돌아가지 않는다.
    let leave = high > over + if away < 2.0 { 1.0 } else { 0.0 };
    Input { special: true, jump: high < column.y + 1.5 && p.vel.y > 0.0, ..bot.walk(if leave || away > 3.5 { out } else { column }) }
}

#[cfg(test)]
mod tests {
    use super::super::tree::tests::{alone, finish};
    use super::*;
    use crate::castle::Place;

    fn from_camp(players: &[usize], camp: usize) -> World {
        let mut w = World::new(alone(WIDE, MEADOW, build));
        w.party.clear(Place::Rooms);
        w.level.floor_mut().camp = Some(camp);
        let on = &[ORB, LATCH, ROOT, STEPS][..[0, 0, 3, 0, 0, 0, 0, 0, 1, 2, 2, 4][camp]];
        w.level.switches.iter_mut().filter(|s| on.contains(&s.group)).for_each(|s| s.on_until = u32::MAX);
        if on.contains(&ORB) {
            w.party.learn(Skill::Beast);
        }
        players.iter().for_each(|&i| w.join(i));
        w
    }

    #[test]
    fn everyone_crosses_the_meadow_from_every_camp() {
        for players in [&[0][..], &[1], &[0, 1]] {
            for camp in 0..12 {
                print!("{players:?} {camp}: ");
                finish(&mut from_camp(players, camp), bot, MEADOW, None, 180);
            }
        }
    }

    #[test]
    fn joining_or_leaving_never_blocks_the_meadow() {
        for tick in (300..6000).step_by(300) {
            for (players, i) in [(&[0, 1][..], 0), (&[0, 1], 1), (&[0], 1), (&[1], 0)] {
                print!("{players:?} {tick}: ");
                finish(&mut from_camp(players, 0), bot, MEADOW, Some((tick, i)), 240);
            }
        }
    }
}
