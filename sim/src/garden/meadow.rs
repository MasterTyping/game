//! 정원의 긴 풀밭. 자리는 `docs/LEVEL_DESIGN.md` 5장의 것이고, x는 방의 서쪽 끝부터 잰다.
//! 파도처럼 솟은 바닥을 넘어 북쪽의 단(z -12~5)으로 나갔다가, 남쪽의 내리막(z 5~12)을 구르고, 끝에서 바람을 타고 처음 풀밭까지 난다. x가 0보다 작은 곳은 `wheel`의 골짜기다.
//! 처음 풀밭의 북쪽(z -34~-12)은 나무 위 길로 이어진다. 큰길의 것을 하나씩 비켜 가고 굴뚝 앞에서 다시 만난다.

use glam::{Quat, Vec2, Vec3};

use super::{MEADOW, wheel};
use super::tree::{post, spring};
use crate::camera::{BEHIND, Shot, View, Way};
use crate::castle::{Blade, HEDGE, Wind};
use crate::current::Current;
use crate::level::{Block, EnemyKind, Lesson, Level, Look, Sign, Switch, SwitchKind};
use crate::rooms::{Bot, bell, plate, slide};
use crate::rpg::{Element, Skill};
use crate::spell::Spell;
use crate::{Input, Player, RADIUS, World};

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
/// 땅이 밀어 올린 바닥의 물결이 시작하는 자리의 x(z -11에서)와, 물마루가 큰길에 비스듬히 누운 각도.
const SWELL: (f32, f32) = (47.0, 13.0);
/// 물결을 가로질러 잰 거리와 높이. 이 점들 사이를 부드럽게 잇는다. 마지막 높이는 T1과 같아 턱 없이 이어진다.
const WAVES: [[f32; 2]; 5] = [[0.0, -0.1], [11.5, 4.8], [23.0, 0.9], [34.0, 6.0], [40.5, 5.2]];
/// 물마루 사이를 나눈 판의 수.
const FLATS: usize = 7;
/// 가시 이랑 위로 놓인 나무 꼭대기의 가운데와 윗면(x, y, z), 그리고 폭.
pub const CROWNS: [[f32; 3]; 7] = [[137.5, 6.0, -17.0], [148.0, 7.6, -22.0], [159.0, 9.4, -26.0], [170.0, 10.6, -21.0], [181.0, 10.6, -26.0], [191.5, 9.0, -21.0], [202.0, 7.0, -16.5]];
pub const CROWN: f32 = 6.4;
/// 비행을 따라가는 화면과, 흔들림이 적은 설정에서 더 가까이 따라가는 화면.
pub(super) const FLOWN: [Shot; 2] = [
    Shot { back: 16.0, up: 7.0, ahead: 5.0, aim: 0.0, lens: 70.0, solid: true },
    Shot { back: 9.0, up: 4.4, ahead: 5.0, aim: 0.0, lens: 70.0, solid: true },
];
/// 내리막의 가운데.
const LANE: f32 = 8.5;
/// 들어서는 자리와 나오는 쪽.
pub(super) const ENTER: (Vec3, Vec3) = (Vec3::new(5.0, 0.0, -6.6), Vec3::Z);
/// 끝난 뒤 앞마당으로 나가는 문의 자리와 나오는 쪽. 벼랑 위에 있다.
pub(super) const LEAVE: (Vec3, Vec3) = (Vec3::new(wheel::WIDE + 33.0, 12.4, -11.0), Vec3::Z);

/// 둘이 하나씩 켜는 장치가 켜져 있는 틱. 혼자서도 둘 다 켤 만큼 길다.
const BOTH: u32 = 660;

const ORB: usize = MEADOW + 1;
/// 밟고 나서 5초 동안 덧문이 열린다.
const ROPE: usize = MEADOW + 2;
const LATCH: usize = MEADOW + 3;
/// 비행을 마치고 처음 풀밭에 닿으면 벼랑 밑이 열린다.
pub const ROOT: usize = MEADOW + 4;
/// 벼랑 밑 구멍의 발판은 바람을, 벼랑 위의 발판은 디딤돌을 부른다.
const GUST: usize = MEADOW + 5;
const STEPS: usize = MEADOW + 6;
/// 24m 골짜기의 물과 건너편 수문. 1P가 채우고 2P가 얼린다. 그 앞의 셋은 바퀴의 빗장이다.
const FILL: usize = MEADOW + 10;
/// 덧문 앞의 울타리 문. 1P의 돌기둥이 우리 속 발판을 누르고 2P가 화로를 켠다.
const TWIN: usize = MEADOW + 11;
/// 비행의 네 갈래. 홀수째는 1P의 돌풍이 돌리는 바람개비, 짝수째는 덧문의 종이다. 놓치면 한 바퀴를 더 돈다.
pub const FORKS: [(Vec3, f32, usize); 4] = [
    (Vec3::new(183.0, 22.0, -8.0), 1.0, MEADOW + 12), (Vec3::new(147.0, 19.5, -15.0), -1.0, MEADOW + 13),
    (Vec3::new(111.0, 16.5, -8.0), 1.0, MEADOW + 14), (Vec3::new(76.0, 13.5, -15.0), -1.0, MEADOW + 15),
];
/// 갈래가 열려 있는 틱. 뒤따르는 짝도 지난다.
const OPEN: u32 = 480;
/// 한 바퀴 도는 고리의 반지름과 솟는 높이.
const LOOP: [f32; 2] = [12.0, 3.0];

/// 내리막의 꺾이는 자리(x, y). 서쪽으로 내려가고, 사이가 빈 곳은 굴러야 뛰어넘는다.
const SLIDES: [&[[f32; 2]]; 2] = [
    &[[345.0, 20.8], [322.0, 20.8], [304.0, 16.0], [300.0, 16.0]],
    &[[277.0, 14.0], [262.0, 14.0], [250.0, 12.8], [238.0, 12.8], [222.0, 8.2], [204.0, 8.2]],
];
const GAP: [f32; 2] = [277.0, 300.0];
/// 고양이가 구르기 시작해 뛸 때까지.
const CHUTE: [f32; 2] = [299.0, 323.0];

pub const POOL: Vec3 = Vec3::new(232.0, 10.4, -3.5);
/// 골짜기를 덮는 물의 x, z 폭.
pub const WATER: Vec2 = Vec2::new(24.0, 9.0);
const BASIN: Vec3 = Vec3::new(218.0, 11.9, 2.4);
/// 물과 그 위를 덮은 보이지 않는 벽의 사이.
const CEILING: f32 = 3.5;
pub const SLUICE: f32 = 246.0;
/// 두 칸막이의 문이 난 z.
const DOOR: [f32; 2] = [-6.0, -1.0];
/// 우리에 갇힌 발판과, 맞은편의 화로와, 둘이 여는 문.
const CAGE: Vec3 = Vec3::new(312.0, 20.8, 2.0);
const BRAZIER: Vec3 = Vec3::new(312.0, 22.0, -9.8);
pub const TWINS: f32 = 318.0;
/// 가시 이랑의 양옆에 선 기둥의 x와 남은 높이. 북쪽과 남쪽이 어긋난다.
pub const PIERS: [[[f32; 2]; 4]; 2] = [[[147.0, 11.0], [161.0, 2.8], [175.0, 11.0], [189.0, 11.0]], [[143.4, 2.8], [154.0, 11.0], [180.0, 11.0], [194.0, 2.8]]];
/// 내려앉은 천장이 쌓인 더미의 가운데(x, 바닥, z). 앞의 둘은 가시 이랑에 있어 공의 길을 휜다.
pub const MOUNDS: [[f32; 3]; 3] = [[168.4, 5.2, 2.9], [183.6, 5.2, -10.2], [306.0, 20.8, 2.9]];
const MOUND: Vec3 = Vec3::new(4.0, 2.3, 3.2);
/// 반원 계단의 단마다의 반지름과, 윗단에서 내려간 높이. 원점은 성가대석의 서쪽 끝이다.
pub const TREADS: [[f32; 2]; 3] = [[7.6, 3.9], [5.8, 2.6], [4.0, 1.3]];
pub const CHOIR: Vec3 = Vec3::new(206.0, 10.4, -3.7);
/// 높은 단에 기대어 쓰러진 벽의 길이, 폭과, 비스듬히 누운 각도.
const FALLEN: [f32; 3] = [9.4, 7.0, 0.05];
/// 부러진 성가대 자리의 서쪽과 동쪽 끝.
pub const STALLS: [f32; 2] = [266.0, 279.0];
const HOP: Vec3 = Vec3::new(283.0, 15.6, 1.0);
const SOAR: Vec3 = Vec3::new(330.0, 20.8, 0.0);
const RISE: Vec3 = Vec3::new(19.0, 0.0, -9.0);
/// 벼랑 위의 마지막 바람개비. 벼랑의 가장자리 밖에서는 손이 닿지 않는다.
const BELL: Vec3 = Vec3::new(33.5, 13.4, -9.2);
/// 이 높이를 넘어야 울타리를 지난다.
const OVER: f32 = 32.8;
const WINDOW: [f32; 2] = [327.0, 333.0];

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
    for (west, east, top) in [(134.0, 206.0, 5.2), (206.0, 220.0, 10.4), (244.0, 262.0, 10.4), (264.0, 298.0, 15.6), (298.0, 345.0, 20.8)] {
        l.wall(v(west, -2.0, NORTH[0]), v(east, top, NORTH[1] - 0.4), Look::Stage);
    }
    ruins(l, at);
    l.wall(v(100.0, -2.0, FAR), v(120.0, 5.2, DEEP[1]), Look::Stage);
    downs(l, at);
    fences(l, at);
    slopes(l, at);
    flight(l, at);

    // 1 풀밭의 무리: 공 하나를 굴리면 넷이 함께 쓰러진다.
    l.add_nest(EnemyKind::Chaser, v(44.0, 0.6, -1.0), Vec3::X);
    for (x, z) in [(60.0, -4.0), (65.0, -1.0), (70.0, -5.0), (76.0, -2.0)] {
        l.add_enemy(EnemyKind::Chaser, v(x, swell(x, z) + 0.6, z), Vec3::Z);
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
    l.add_enemy(EnemyKind::Chaser, v(202.0, 7.1, -7.0), Vec3::Z);
    // 5 빈 골짜기: 1P가 물받이를 채우면 수문이 열리며 물이 차고, 2P가 얼린 동안 건넌다.
    // 남쪽의 내리막에서 멀리 두어, 비행의 첫머리를 보여 줄 때 가까운 적으로 치지 않는다.
    l.add_enemy(EnemyKind::Spiky, v(213.0, 11.0, -8.0), Vec3::Z);
    l.pool(POOL + Vec3::X * at, WATER, 3.0, Some(FILL));
    l.switches.push(Switch { kind: SwitchKind::Basin, ..bell(FILL, BASIN + Vec3::X * at, Some(BOTH)) });
    let door = hurdle(l, at + SLUICE, 10.4, DOOR, NORTH[1] - 0.4, Look::Gate(FILL));
    slide(l, FILL, door, Vec3::NEG_Y * 4.2, true);
    // 얼리지 않고 돌기둥이나 장화로 뛰어 건너지 못하게 물 위를 낮게 덮는다.
    l.wall(v(220.0, 10.4 + CEILING, NORTH[0]), v(244.0, 60.0, NORTH[1] - 0.4), Look::Unseen);
    // 6 울타리 굴뚝
    l.wall(v(256.4, 13.4, NORTH[0]), v(257.0, 19.3, NORTH[1] - 0.4), Look::Stage);
    l.wall(v(262.2, 0.0, NORTH[0]), v(264.0, 19.3, NORTH[1] - 0.4), Look::Stage);
    // 꼭대기는 거친 면과 나란해야 손이 닿는다.
    l.wall(v(262.0, 19.3, NORTH[0]), v(264.0, 20.0, NORTH[1] - 0.4), Look::Stage);
    l.rough(at + 257.2, 1.0, [13.4, 19.3], [NORTH[0], NORTH[1] - 0.4]);
    l.rough(at + 262.0, -1.0, [10.4, 19.3], [NORTH[0], NORTH[1] - 0.4]);
    // 7 구슬, 8 밑으로 위로: 13m 울타리의 작은 구멍과, 넘어가는 바람
    l.switch(SwitchKind::Orb(Skill::Beast), ORB, v(272.0, 17.0, -3.5));
    for (from, to) in [((15.6, NORTH[0]), (29.0, -7.2)), ((15.6, -4.8), (29.0, NORTH[1] - 0.4)), ((17.2, -7.2), (29.0, -4.8))] {
        l.wall(v(288.0, from.0, from.1), v(290.0, to.0, to.1), Look::Stage);
    }
    let hatch = l.wall(v(288.5, 15.6, -7.2), v(289.5, 17.2, -4.8), Look::Gate(ORB));
    slide(l, ORB, hatch, Vec3::NEG_Y * 1.8, true);
    // 변신하기 전에는 위로도 넘지 못한다.
    lid(l, ORB, v(288.0, 29.0, NORTH[0]), v(290.0, 60.0, NORTH[1] - 0.4));
    // 9 두 사람의 문: 우리 속 발판은 돌기둥으로만 눌린다.
    plate(l, TWIN, CAGE + Vec3::X * at, None);
    for (from, to) in [((-2.2, -2.0), (-2.0, 2.6)), ((2.0, -2.0), (2.2, 2.6)), ((-2.2, -2.2), (2.2, -2.0))] {
        for (low, high, look) in [(0.0, 4.0, Look::Barrier), (4.0, 39.2, Look::Unseen)] {
            l.wall(CAGE + v(from.0, low, from.1), CAGE + v(to.0, high, to.1), look);
        }
    }
    l.switches.push(Switch { kind: SwitchKind::Brazier, ..bell(TWIN, BRAZIER + Vec3::X * at, Some(BOTH)) });
    let door = hurdle(l, at + TWINS, 20.8, DOOR, NORTH[1] - 0.4, Look::Gate(TWIN));
    slide(l, TWIN, door, Vec3::NEG_Y * 4.2, true);
    // 10 밧줄과 덧문. 새는 바람을 타고 울타리를 넘는다.
    plate(l, ROPE, v(303.0, 20.8, -9.0), Some(300));
    // 12 안쪽 종: 덧문이 열린 채로 남고 비행의 바람이 깨어난다. 앞의 담은 울타리 너머에서 쏘는 방울을 막는다.
    l.wall(v(338.0, 20.8, 9.6), v(345.0, 25.3, 10.0), Look::Prop);
    l.switches.push(bell(LATCH, v(343.8, 22.6, 11.0), None));
    cliff(l, at);

    // 구슬을 얻으면 바람 둘이 울타리를 넘겨 주고, 내리막의 빈틈에서는 새를 하늘길로 올린다.
    for (pos, radius, height, group) in [(HOP, 2.2, 16.0, Some(ORB)), (SOAR, 2.2, 17.0, Some(ORB)), (RISE, 2.4, 15.0, Some(GUST)), (Vec3::new(287.0, 9.0, LANE), 3.2, 25.0, None)] {
        l.floor_mut().winds.push(Wind { pos: pos + Vec3::X * at, radius, height, group, on: false, anyone: false });
    }
    blade(l, 244.0, 12.8, [6.4, 10.6], 0.9, 0.0);

    let north = NORTH;
    l.net([at + 120.0, at + 134.0], north, -1.0);
    l.net([at + 220.0, at + 244.0], north, 4.0);
    l.net([at + GAP[0], at + GAP[1]], [HALF, DEEP[1]], 8.0);
    l.net([at + 120.0, at + 204.0], [HALF, DEEP[1]], -1.0);

    let floor = l.floor_mut();
    let sky = |[from, to]: [f32; 2], y: f32| (0..6).map(move |n| Vec3::new(from + (to - from) * n as f32 / 5.0, y - 6.0 * n as f32 / 5.0, LANE));
    let coins = [(58.0, 6.3, -3.0), (82.0, 7.5, -3.0), (127.0, 9.5, -3.5), (148.0, 7.8, 2.0), (174.0, 7.8, -8.0), (232.0, 11.6, -3.5), (226.0, 11.6, -3.5), (238.0, 11.6, -3.5), (259.6, 15.0, -3.5), (289.0, 30.0, 1.0), (314.0, 19.6, LANE), (308.0, 18.0, LANE), (230.0, 11.4, LANE), (40.0, 9.4, -9.0)];
    floor.coins.extend(coins.map(|(x, y, z)| Vec3::new(x, y, z)).into_iter().chain(sky([276.0, 244.0], 31.0)).map(|c| c + Vec3::X * at));
    // 문서의 자리에서 조금씩 옮겼다. 넓은 방의 이정표는 깊이를 보지 않으므로 나란한 두 길의 것이 서로 닿지 않아야 한다.
    floor.camps.extend([(8.0 - wheel::WIDE, 0.0, -1.0), (8.0, 0.0, 0.0), (18.0, 0.0, -1.0), (106.0, 5.2, 0.0), (136.5, 5.2, 1.0), (208.0, 10.4, 0.0), (249.0, 10.4, -3.0), (281.0, 15.6, -8.0), (301.5, 20.8, 0.0), (214.0, 8.2, 10.8), (27.0, 12.4, -10.6)].map(|(x, y, z)| v(x, y, z)));
    for (spot, big) in [(v(22.0, 0.8, 3.0), false), (v(112.0, 6.0, 2.0), false), (v(250.0, 11.2, 2.0), false), (v(343.0, 21.6, -10.0), true), (v(294.0, 16.4, -9.0), false), (v(218.0, 9.0, 11.0), false), (v(112.0, 6.0, 9.5), false)] {
        l.add_fruit(spot, big);
    }
    post(l, Lesson::Ride, v(148.0, 11.1, -3.5), Vec3::Z);
    pair(l, [Element::Water; 2], v(226.0, 16.8, -3.5), Vec3::Z);
    pair(l, [Element::Earth, Element::Fire], v(TWINS, 28.6, -3.7), Vec3::Z);
    post(l, Lesson::WallKick, v(255.8, 15.2, -3.5), Vec3::Z);
    for (pos, across) in [(HOP + Vec3::new(0.0, 6.0, -3.0), Vec3::X), (SOAR + Vec3::new(0.0, 6.0, 4.0), Vec3::NEG_X), (RISE + Vec3::new(0.0, 5.0, -2.5), Vec3::X)] {
        l.signs.push(Sign { lesson: Lesson::Glide, player: 1, pos: pos + Vec3::X * at, across });
    }

    let line = |dir: Vec3, shot: Shot| View::Chase { way: Way::Line(dir), shot };
    // 공을 타거나 굴러 내려갈 때는 낮고 넓게, 하늘길을 나는 새는 밑의 고양이가 함께 보이게 높이서 본다.
    let ride = Shot { back: 11.0, up: 5.5, lens: 68.0, ..BEHIND };
    let roll = Shot { back: 8.5, up: 3.8, lens: 70.0, ..BEHIND };
    let sky = Shot { back: 13.0, up: 8.0, ahead: 7.0, aim: -3.0, lens: 66.0, solid: true };
    // 비행: 남쪽 뒤에서 솟는 물길을 보다가, 장미창 앞에서 북쪽으로 넘어가고, 마지막 홍예에서 다시 남쪽으로 넘어와 벼랑 쪽으로 돌아선다.
    // 비스듬히 뒤에 있어야 매달린 바람개비와 종이 눈앞을 가리지 않는다. 경계는 도는 고리가 지나지 않는 데에만 둔다.
    // 높이는 저마다 그 밑의 땅에서 두 번 뛰어서는 닿지 않는다.
    for (low, high, z) in [
        (v(196.0, 9.8, 5.0), v(226.0, 20.5, 13.0), -0.55),
        (v(165.0, 17.2, FAR), v(212.0, 60.0, 13.0), -0.4),
        (v(131.0, 17.2, FAR), v(165.0, 60.0, 13.0), 0.5),
        (v(94.0, 12.8, FAR), v(131.0, 60.0, 13.0), 0.5),
        (v(74.0, 12.8, FAR), v(94.0, 60.0, 13.0), -0.4),
        (v(63.0, 11.4, FAR), v(74.0, 60.0, 13.0), -0.4),
        (v(53.5, 11.4, FAR), v(63.0, 60.0, 13.0), -0.75),
        (v(38.0, 6.8, -13.5), v(56.0, 60.0, -4.8), -1.25),
    ] {
        l.shot(low, high, line(Vec3::new(-1.0, 0.0, z).normalize(), FLOWN[0]));
    }
    let zones = [
        // 남쪽에서 보면 내리막이 굴뚝을 가린다.
        (v(248.0, 9.0, -12.0), v(262.4, 27.0, 4.8), View::side(Vec3::Z, v(0.0, 0.0, -3.5))),
        // 벼랑 위에서는 지나온 풀밭을 내다본다.
        (v(23.5, 12.0, -12.0), v(36.5, 60.0, -5.5), View::far(Vec3::X, 14.0, 8.0, -1.0)),
        (v(14.0, -20.0, -13.5), v(56.0, 60.0, -4.8), line(Vec3::NEG_Z, Shot { back: 8.5, ..BEHIND })),
        // 동쪽 끝에서는 울타리 너머의 내리막을, 넘은 다음에는 그대로 위로 올라가 담 뒤의 종과 돌아가는 문을 함께 본다.
        (v(327.0, -20.0, -12.0), v(346.0, 60.0, 4.8), View::far(Vec3::Z, 17.0, 7.0, 0.5)),
        (v(328.0, -20.0, 4.8), v(346.0, 60.0, 13.0), View::top(Vec3::Z)),
        (v(134.0, -20.0, -12.0), v(200.0, 60.0, 4.8), line(Vec3::X, ride)),
        // 땅에서 두 번 뛰어서는 닿지 않는 높이다.
        (v(225.0, 23.5, 4.8), v(300.0, 60.0, 13.0), line(Vec3::NEG_X, sky)),
        (v(204.0, -20.0, 4.8), v(LONG + 1.0, 60.0, 13.0), line(Vec3::NEG_X, roll)),
        (v(-1.0, -20.0, FAR), v(LONG + 1.0, 60.0, 13.0), View::behind(Vec3::X)),
    ];
    zones.into_iter().for_each(|(low, high, view)| l.zone(low, high, view));
    // 불빛은 바라보는 자리의 둘레만 밝히므로 가까이를 본다. 서쪽 둑에 선 사람에게 돌아올 때 바퀴를 뚫고 지나지 않게 둑 위에 선다.
    l.floor_mut().reveals.push((2, View::fixed(v(-95.0, 10.5, 0.5), v(-79.6, 6.4, -1.8))));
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
    l.wall(Vec3::new(at + 142.0, 3.0, DEEP[0] - 0.6), Vec3::new(at + 198.0, 6.0, DEEP[0]), Look::Stage);
}

/// 쓰러진 벽의 윗면 가운데와 돌아선 쪽. 밑은 성가대석에, 끝은 높은 단에 걸친다.
pub fn fallen() -> (Vec3, Quat) {
    let [long, _, yaw] = FALLEN;
    (Vec3::new(294.6, 18.25, 0.9), Quat::from_rotation_y(yaw) * Quat::from_rotation_z((5.5 / long).asin()))
}

/// 길 위에 무너져 내린 것들: 이랑의 기둥과 천장 더미, 반원 계단, 부러진 자리, 비탈이 된 벽.
fn ruins(l: &mut Level, at: f32) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(at + x, y, z);
    for (row, z) in PIERS.into_iter().zip([NORTH[0] - 1.0, NORTH[1] - 0.2]) {
        for [x, high] in row {
            l.wall(v(x - 0.58, -2.0, z - 0.58), v(x + 0.58, 5.2 + high, z + 0.58), Look::Stage);
        }
    }
    for [x, y, z] in MOUNDS {
        let half = (MOUND / 2.0).with_y(0.0);
        l.wall(v(x, y, z) - half, v(x, y + MOUND.y, z) + half, Look::Stage);
        // 가시 한가운데의 더미에 내려서면 빠져나올 길이 없으므로 꼭대기에도 가시가 덮였다.
        if y < 10.0 {
            l.bramble([at + x - half.x, at + x + half.x], [z - half.z, z + half.z], y + MOUND.y);
        }
    }
    for [radius, down] in TREADS {
        l.disc(CHOIR + v(0.0, -down, 0.0), radius, 0.0, 1.3);
    }
    l.wall(v(STALLS[0], 15.6, NORTH[0]), v(STALLS[1], 16.25, NORTH[0] + 2.0), Look::Stage);
    let (top, rot) = fallen();
    l.blocks.push(Block { center: top + Vec3::X * at - rot * Vec3::Y * 0.5, half: Vec3::new(FALLEN[0] / 2.0, 0.5, FALLEN[1] / 2.0), rot, look: Look::Stage });
    l.wall(v(344.2, 20.8, NORTH[0]), v(LONG, 22.8, NORTH[1] - 0.4), Look::Stage);
}

/// 큰길을 가로막는 울타리와 거기 난 문짝. 어떤 스킬로도 넘지 못하게 위는 끝까지 막는다. 문짝의 번호를 돌려준다.
pub(super) fn hurdle(l: &mut Level, x: f32, y: f32, [from, to]: [f32; 2], south: f32, door: Look) -> usize {
    // 성가대석의 칸막이는 층이 그린다.
    let screen = if door == Look::Cracked { Look::Hedge } else { Look::Stage };
    let mut part = |[low, high]: [f32; 2], [north, south]: [f32; 2], look: Look| l.wall(Vec3::new(x, low, north), Vec3::new(x + 0.8, high, south), look);
    part([y, y + 5.0], [NORTH[0], from], screen);
    // 둑은 남쪽에서 옆으로 보므로 앞을 가리지 않게 낮게 보인다.
    part([y, y + 5.0], [to, south], if door == Look::Cracked { Look::Low(y + 0.8) } else { screen });
    part([y + 4.0, y + 5.0], [from, to], screen);
    part([y + 5.0, 60.0], [NORTH[0], south], Look::Unseen);
    part([y, y + 4.0], [from, to], door)
}

/// `group`이 켜질 때까지 지름길을 막는 보이지 않는 벽.
fn lid(l: &mut Level, group: usize, from: Vec3, to: Vec3) {
    let block = l.wall(from, to, Look::Unseen);
    slide(l, group, block, Vec3::Y * 60.0, true);
}

/// 두 사람이 저마다 쓸 원소의 안내판.
pub(super) fn pair(l: &mut Level, elements: [Element; 2], at: Vec3, across: Vec3) {
    for (player, side) in [(0, -2.7), (1, 2.7)] {
        l.signs.push(Sign { lesson: Lesson::Cast(elements[player]), player, pos: at + across * side, across });
    }
}

/// 처음 풀밭의 북쪽. 언덕을 밟아 T1로 오르고, 나무 꼭대기를 건너 이랑의 끝에 내린다.
fn north(l: &mut Level, at: f32) {
    for [x, y, z] in CROWNS {
        l.slab(Vec3::new(at + x, y, z), Vec2::splat(CROWN), Look::Prop);
    }
    l.net([at + 120.0, at + MEET], [FAR, DEEP[0]], 1.0);
    l.add_nest(EnemyKind::Chaser, Vec3::new(at + 34.0, 0.6, -24.0), Vec3::X);
    l.add_enemy(EnemyKind::Spiky, Vec3::new(at + 108.0, 5.8, -22.0), Vec3::Z);
    for (x, y, z, big) in [(77.0, swell(77.0, -27.0) + 0.8, -27.0, false), (170.0, 11.4, -21.0, true)] {
        l.add_fruit(Vec3::new(at + x, y, z), big);
    }
    let coins = [[59.0, swell(59.0, -24.0) + 1.0, -24.0], [77.0, swell(77.0, -24.0) + 1.0, -24.0], [93.0, 6.2, -21.0], [142.7, 9.4, -19.5], [153.5, 11.2, -24.0], [164.5, 13.0, -23.5], [175.5, 13.6, -23.5], [186.2, 12.6, -23.5], [196.7, 10.8, -18.8]];
    l.floor_mut().coins.extend(coins.map(|[x, y, z]| Vec3::new(at + x, y, z)));
}

/// 나가는 길과 돌아오는 길을 가르는, 비치는 울타리. 동쪽 끝만 바람으로 넘을 수 있다.
fn fences(l: &mut Level, at: f32) {
    let [north, south] = [HALF - 0.4, HALF];
    let v = |x: f32, y: f32, z: f32| Vec3::new(at + x, y, z);
    let lattice = |l: &mut Level, [west, east]: [f32; 2], [low, high]: [f32; 2]| {
        l.wall(v(west, low, north), v(east, high, south), Look::Barrier);
        if west < 210.0 {
            // 비행이 시작되면 물길이 이 위를 지난다.
            lid(l, LATCH, v(west, high, north), v(east, 60.0, south));
        } else if high < OVER {
            l.wall(v(west, high, north), v(east, 60.0, south), Look::Unseen);
        } else {
            // 새가 바람을 타고 넘는 자리만 열어 둔다.
            for [from, to] in [[west, WINDOW[0]], [WINDOW[1], east]].map(|[from, to]| [from.max(west), to.min(east)]).into_iter().filter(|s| s[0] < s[1]) {
                l.wall(v(from, high, north), v(to, 60.0, south), Look::Unseen);
            }
        }
        l.wall(v(west, -2.0, north), v(east, low, south), Look::Unseen);
    };
    for (span, high) in [
        ([133.0, 142.0], [5.2, 8.7]),
        ([142.0, 206.0], [5.2, 10.0]),
        ([206.0, 220.0], [10.4, 11.6]),
        ([220.0, 244.0], [10.4, 14.4]),
        ([244.0, 264.0], [10.4, 17.0]),
        ([264.0, 298.0], [15.6, 19.2]),
        ([298.0, 322.0], [20.8, 24.8]),
        ([322.0, 333.0], [20.8, OVER]),
        ([333.0, 337.0], [24.8, OVER]),
        ([337.0, 339.0], [20.8, OVER]),
        ([339.0, 342.0], [24.8, OVER]),
        ([342.0, 345.0], [20.8, OVER]),
    ] {
        lattice(l, span, high);
    }
    // 구멍 밑의 보이지 않는 벽은 문짝이 대신한다.
    for (group, [west, east], low, latch) in [(ROPE, [333.0, 337.0], 20.8, false), (LATCH, [339.0, 342.0], 20.8, true)] {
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
    for (x, y) in [(267.0, 14.0), (204.4, 8.2)] {
        l.wall(Vec3::new(at + x - 0.4, y, HALF), Vec3::new(at + x + 0.4, y + 0.8, DEEP[1]), Look::Hedge);
    }
}

/// 물마루를 가로질러 잰 자리에서의 물결의 높이.
fn wave(s: f32) -> f32 {
    let n = WAVES.iter().rposition(|w| w[0] <= s).unwrap_or(0);
    let Some(&[to, high]) = WAVES.get(n + 1) else { return WAVES[n][1] };
    let t = ((s - WAVES[n][0]) / (to - WAVES[n][0])).max(0.0);
    WAVES[n][1] + (high - WAVES[n][1]) * (0.5 - 0.5 * (t * std::f32::consts::PI).cos())
}

/// 풀밭의 서쪽 끝부터 잰 자리에서 솟은 바닥의 높이.
pub fn swell(x: f32, z: f32) -> f32 {
    let (sin, cos) = SWELL.1.to_radians().sin_cos();
    wave((x - SWELL.0) * cos - (z + 11.0) * sin).max(0.0)
}

/// 땅이 물결처럼 밀어 올린 바닥. 물마루를 따라 긴 판을 잇는다. 그림은 층이 그린다.
fn downs(l: &mut Level, at: f32) {
    let rot = Quat::from_rotation_y(SWELL.1.to_radians());
    // 판마다 가운데를 방의 가운데에 두어야 비스듬히 누워도 양옆의 벽까지 닿고 벽 밖으로 길게 나가지 않는다.
    let cuts: Vec<f32> = WAVES.windows(2).flat_map(|w| (0..FLATS).map(move |k| w[0][0] + (w[1][0] - w[0][0]) * k as f32 / FLATS as f32)).chain((0..=8).map(|k| WAVES[4][0] + 2.7 * k as f32)).collect();
    for ends in cuts.windows(2) {
        let (long, rise) = (ends[1] - ends[0], wave(ends[1]) - wave(ends[0]));
        let turn = rot * Quat::from_rotation_z(rise.atan2(long));
        let top = Vec3::new(at + SWELL.0 + (ends[0] + ends[1]) / 2.0 / SWELL.1.to_radians().cos(), wave(ends[0]) + rise / 2.0, -11.0);
        l.blocks.push(Block { center: top - turn * Vec3::Y, half: Vec3::new(long.hypot(rise) / 2.0, 1.0, 24.3), rot: turn, look: Look::Stage });
    }
}

/// 갈래 `n`의 장치가 물길 위에 매달린 자리.
pub fn perch(n: usize) -> Vec3 {
    FORKS[n].0 + Vec3::new(1.0, 5.2, 0.0)
}

/// 12 비행: 넓은 바람 한 줄기가 부서진 지붕 밑을 지나 처음 풀밭까지 간다. 갈래마다 짧은 길을 열지 못하면 한 바퀴를 더 돌 뿐, 누구나 끝에 닿는다.
fn flight(l: &mut Level, at: f32) {
    let shift = Vec3::X * at;
    let west = Vec3::NEG_X;
    // 토막과 토막은 곧게 맞닿아야 꺾이지 않는다.
    let joint = |n: usize| {
        let (from, to) = (FORKS[n].0 + Vec3::new(-19.0, 0.0, -2.0 * FORKS[n].1), FORKS[n + 1].0 + Vec3::X * 8.0);
        let from = from.with_y(from.y + (to.y - from.y) * 0.6);
        [from, from + (to - from).normalize() * 4.0]
    };
    let launch = [Vec3::new(222.0, 9.3, LANE), Vec3::new(218.0, 9.9, LANE), Vec3::new(213.0, 12.8, 8.2), Vec3::new(206.0, 17.8, 5.2), Vec3::new(199.0, 21.0, -1.6)];
    // 벼랑의 문보다 남쪽에 내려야 열리는 문을 앞에서 비춘다.
    let land = [Vec3::new(59.0, 12.3, -13.1), Vec3::new(50.5, 7.8, -9.3), Vec3::new(41.0, 0.9, -5.5)];
    for (n, (fork, side, group)) in FORKS.into_iter().enumerate() {
        let mut shared = if n == 0 { launch.to_vec() } else { joint(n - 1).to_vec() };
        shared.extend([fork - west * 8.0, fork]);
        let out = Vec3::Z * -side;
        let center = fork + out * LOOP[0];
        let circle = (1..=8).map(|k| {
            let a = k as f32 * std::f32::consts::FRAC_PI_4;
            center + (west * a.sin() - out * a.cos()) * LOOP[0] + Vec3::Y * LOOP[1] * k as f32 / 8.0
        });
        let end = if n == 3 { land.to_vec() } else { let [from, to] = joint(n); vec![from * 2.0 - to, from] };
        let short = [fork + west * 11.0 - out * 1.8 - Vec3::Y * 1.6];
        let lines = [shared.iter().copied().chain(circle).chain(end.iter().copied()).map(|p| p + shift).collect::<Vec<_>>(), shared.iter().copied().chain(short).chain(end.iter().copied()).map(|p| p + shift).collect()];
        l.current(Current { speed: 14.0, wakes: Some(LATCH), turn: Some(group), arrive: (n == 3).then_some(ROOT), flight: true, ..Current::new(&[&lines[0], &lines[1]]) });
        let pos = perch(n) + shift;
        l.switches.push(if n % 2 == 0 { Switch { kind: SwitchKind::Vane, ..bell(group, pos, Some(OPEN)) } } else { bell(group, pos, Some(OPEN)) });
        // 짧은 길에만 동전이 있다.
        let c = l.floor_mut().currents.last().expect("방금 놓았다");
        let coins: Vec<Vec3> = (0..4).map(|k| c.at(1, c.fork + 9.5 + 2.0 * k as f32)).collect();
        l.floor_mut().coins.extend(coins);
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
    l.switch(SwitchKind::Touch, MEADOW, BELL + Vec3::X * at);
    // 돌아오기 전에는 밑에서 뛰어오르지 못한다.
    for (from, to) in [((23.6, -12.0), (24.0, -5.6)), ((36.0, -12.0), (36.4, -5.6)), ((24.0, -6.0), (36.0, -5.6))] {
        lid(l, ROOT, v(from.0, 12.0, from.1), v(to.0, 60.0, to.1));
    }
}

/// 내리막의 끝으로 모두 내려오면, 이제 탈 물길을 거슬러 따라가며 갈래까지 한 번 보여 준다. 비췄으면 `true`.
pub(super) fn overture(w: &mut World) -> bool {
    let Some(floor) = &w.level.floor else { return false };
    let Some(c) = floor.currents.iter().find(|c| c.flight && c.flow >= 1.0) else { return false };
    let at = Vec3::X * (c.at(0, 0.0).x - 222.0);
    let near = |p: &Player| { let q = p.pos - at; (198.0..247.0).contains(&q.x) && q.z > HALF - 1.0 };
    if !w.players.iter().flatten().all(|p| p.active() && near(p)) {
        return false;
    }
    let v = |x: f32, y: f32, z: f32| at + Vec3::new(x, y, z);
    w.moment(View::track([v(263.0, 19.0, 9.8), v(255.0, 21.5, 9.8)], [v(214.0, 10.0, 6.5), v(206.0, 13.0, 3.0)]), 60)
}

pub(super) fn goal(w: &World) -> &'static str {
    let on = |group| w.level.group_on(group, w.tick);
    let wheel = w.level.floor.as_ref().and_then(|f| f.wheel.as_ref());
    let past = |x: f32| w.players.iter().flatten().any(|p| p.pos.x > w.level.floor.as_ref().map_or(0.0, |f| f.span(f.room(p.pos))[0]) + wheel::WIDE + x);
    if !on(ORB) && !w.can(Skill::Fire) {
        "불 구슬을 얻자"
    } else if !on(ORB) && !past(wheel::WALL) {
        "기름을 묻히고 불씨로 벽을 부수자"
    } else if !on(ORB) && past(206.0) && !on(FILL) {
        "물받이에 물을 채우자"
    } else if !on(ORB) && past(206.0) && !past(SLUICE) {
        "물을 얼려 건너자"
    } else if on(ORB) && !on(LATCH) && past(298.0) && w.level.gates.iter().any(|g| g.group == TWIN && g.t < 1.0) {
        "돌기둥으로 발판을 누르고 화로를 켜자"
    } else if !on(ORB) && wheel.is_some_and(|w| w.aboard.contains(&true) && w.gone < wheel::ROLL) {
        match wheel.map(|w| w.gone) {
            _ if !on(wheel::KNOT) => "종을 쏴 빗장을 내리자",
            _ if !on(wheel::KNOT + 1) => "앞의 화로와 뒤의 바람개비를 함께 켜자",
            _ => "종을 쏴 빗장을 내리자",
        }
    } else if !on(ORB) && wheel.is_some_and(|w| w.gone == 0.0) {
        "큰 물레바퀴에 올라타자"
    } else if !on(ORB) {
        "동쪽 끝의 구슬을 찾자"
    } else if !on(LATCH) {
        "변신해 울타리를 지나자"
    } else if !on(ROOT) && w.players.iter().flatten().any(|p| p.stream.is_some()) {
        "갈래마다 돌풍을 불고 종을 쏘아 지름길을 열자"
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
    if p.stream.is_some() {
        return soaring(bot, at);
    }
    if q.z > HALF {
        return homeward(bot, at);
    }
    if on(ROOT) && x < 99.0 {
        return cliffs(bot, at);
    }
    match x {
        ..100.0 => go(x + 10.0, 0.0, lane),
        ..134.0 => spring(bot, v(170.0, 5.2, lane), Vec2::new(72.0, 16.0)),
        ..199.0 if y < 9.0 => {
            // 밀대가 비운 쪽으로 미리 튼다.
            let way = match x { ..155.0 => 2.4, ..173.0 => -8.2, _ => 2.4 };
            bot.ride([at + 134.0, at + 142.0], v(136.0, 5.2, 0.0), [at + 141.0, at + 198.6], way)
        }
        ..206.5 if y < 10.0 => spring(bot, v(213.0, 10.4, lane), Vec2::new(14.0, 16.0)),
        ..245.6 => strait(bot, at),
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
        ..TWINS if !bot.w.level.gates.iter().any(|g| g.group == TWIN && g.t >= 1.0) => twins(bot, at),
        // 덧문의 밧줄은 문의 서쪽에 있다.
        ..319.5 if bird || on(LATCH) || on(ROPE) => bot.walk(v(323.0, 0.0, -3.8)),
        _ if on(LATCH) => bot.walk(v(340.5, 0.0, if (x - 340.5).abs() < 0.8 { LANE } else { 2.5 })),
        _ if bird => fly(bot, SOAR + Vec3::X * at, v(330.0, 0.0, LANE), OVER + 0.3),
        // 밧줄을 놓자마자 덧문으로 달린다.
        _ if on(ROPE) => bot.walk(v(335.0, 0.0, if x > 334.0 { LANE } else { 2.5 })),
        _ => bot.walk(v(303.0, 0.0, -9.0)),
    }
}

/// 이 스킬을 맡은 사람인지. 혼자면 짝의 것도 쓴다.
pub(super) fn mine(bot: &Bot, spell: Spell) -> bool {
    bot.w.solo() || Spell::of(spell.element(), bot.i) == spell
}

/// `at`을 보고 스킬을 쓴다. 물줄기는 누르고 있는다.
pub(super) fn cast(bot: &Bot, spell: Spell, at: Vec3) -> Input {
    let p = bot.p;
    if bot.w.element(bot.i) != Some(spell.element()) {
        return Input { pick: p.held.pick.is_none().then_some(spell.element()), ..Default::default() };
    }
    let to = (at - p.pos).with_y(0.0).normalize_or(p.facing);
    if p.facing.dot(to) < 0.96 {
        return bot.walk(p.pos + to * 0.6);
    }
    let own = Spell::of(spell.element(), bot.i) == spell;
    let press = spell == Spell::Jet || p.spell_wait == 0 && !(if own { p.held.spell } else { p.held.other });
    Input { spell: press && own, other: press && !own, ..Default::default() }
}

/// `spot`까지 걸어가서 `then`을 한다.
pub(super) fn stand(bot: &Bot, spot: Vec3, then: impl Fn(&Bot) -> Input) -> Input {
    let away = (spot - bot.p.pos).with_y(0.0).length();
    let act = then(bot);
    // 돌아서는 틈을 준다. 늘 되돌아가면 가장자리에서 떨기만 한다.
    let back = away > 0.4 && act.stick != Vec2::ZERO && bot.w.tick % 60 < 20;
    if away > 1.8 || back { bot.walk(spot) } else { act }
}

/// 물을 채우고 얼려 골짜기를 건넌다. 먼저 건넌 2P는 돌아서서 남은 짝의 길을 다시 얼린다.
fn strait(bot: &Bot, at: f32) -> Input {
    let v = |x: f32, z: f32| Vec3::new(at + x, 10.4, z);
    let (w, lane) = (bot.w, bot.lane);
    let x = bot.p.pos.x - at;
    let pool = w.level.floor.as_ref().and_then(|f| f.pools.iter().find(|p| p.top == POOL + Vec3::X * at)).expect("골짜기에는 물이 있다");
    let mate = w.players[1 - bot.i].as_ref().map(|m| m.pos.x - at);
    let ready = pool.level >= 0.95 && !pool.frozen(w.tick);
    let far = v(253.0, -3.5 + lane);
    if x > 243.5 {
        let left = mate.is_some_and(|m| (206.0..243.5).contains(&m));
        return match () {
            _ if !left => bot.walk(far),
            _ if ready && mine(bot, Spell::Frost) => stand(bot, v(244.9, -3.5), |b| cast(b, Spell::Frost, v(232.0, -3.5))),
            _ => bot.walk(v(244.9, -3.5 + lane)),
        };
    }
    if x > 220.4 {
        return bot.walk(far);
    }
    if !bot.on(FILL) {
        return if mine(bot, Spell::Jet) { stand(bot, v(216.0, -0.6), |b| cast(b, Spell::Jet, BASIN + Vec3::X * at)) } else { bot.walk(v(218.4, -5.0)) };
    }
    // 녹기 전에 다 건널 수 있을 때만 나선다.
    if pool.until > w.tick + 200 {
        return bot.walk(far);
    }
    let gathered = mate.is_none_or(|m| m > 216.5);
    stand(bot, v(218.4, -3.5 + lane), |b| if ready && gathered && mine(b, Spell::Frost) { cast(b, Spell::Frost, v(232.0, -3.5 + lane)) } else { Input::default() })
}

/// 돌기둥으로 우리 속 발판을 누르고, 맞은편의 화로를 켠다.
fn twins(bot: &Bot, at: f32) -> Input {
    let w = bot.w;
    let lit = |kind| w.level.switches.iter().any(|s| s.group == TWIN && s.kind == kind && s.on_until >= w.tick);
    let v = |x: f32, z: f32| Vec3::new(at + x, 20.8, z);
    match () {
        _ if mine(bot, Spell::Ember) && !lit(SwitchKind::Brazier) => stand(bot, v(307.0, -5.0), |b| cast(b, Spell::Ember, BRAZIER + Vec3::X * at)),
        _ if mine(bot, Spell::Pillar) && !lit(SwitchKind::Plate) => stand(bot, v(308.4, 0.4), |b| cast(b, Spell::Pillar, CAGE + Vec3::X * at)),
        _ => bot.walk(v(314.5, -4.0 + bot.lane)),
    }
}

/// 내리막을 굴러 서쪽으로 돌아온다. 새는 빈틈의 바람을 탄다.
fn homeward(bot: &Bot, at: f32) -> Input {
    let v = |x: f32, y: f32, z: f32| Vec3::new(at + x, y, z);
    let p = bot.p;
    let x = p.pos.x - at;
    let lane = LANE + bot.lane;
    // 담을 돌아 종 앞에 선다.
    if !bot.on(LATCH) && x > 285.0 {
        let ready = (p.pos.z - 11.0).abs() < 0.4 && x > 333.5;
        let turned = p.facing.x > 0.98;
        return Input { attack: ready && turned, ..bot.walk(if ready && !turned { p.pos + Vec3::X * 0.4 } else if ready { p.pos } else { v(335.0, 0.0, 11.0) }) };
    }
    if x < 238.0 {
        return bot.walk(v(218.5, 0.0, LANE));
    }
    let glide = bot.i == 1 && p.ground.is_none() && !p.air_jump;
    let glide = |input: Input| Input { special: glide, ..input };
    {
        let ([west, east], chute) = (GAP, CHUTE);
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

/// 비행: 다가오는 갈래의 장치를 제 몫이면 연다. 혼자면 둘 다 한다.
fn soaring(bot: &Bot, at: f32) -> Input {
    let p = bot.p;
    let ahead = |n: &usize| {
        let to = perch(*n) + Vec3::X * at - p.pos;
        !bot.on(FORKS[*n].2) && to.length() < if n % 2 == 0 { 17.0 } else { 24.0 } && p.facing.dot(to.with_y(0.0).normalize_or_zero()) > 0.86
    };
    match (0..4).find(ahead) {
        Some(n) if n % 2 == 0 && mine(bot, Spell::Gust) => {
            if bot.w.element(bot.i) != Some(Element::Wind) {
                return Input { pick: p.held.pick.is_none().then_some(Element::Wind), ..Default::default() };
            }
            let own = Spell::of(Element::Wind, bot.i) == Spell::Gust;
            let press = p.spell_wait == 0 && !(if own { p.held.spell } else { p.held.other });
            Input { spell: press && own, other: press && !own, ..Default::default() }
        }
        Some(n) if n % 2 == 1 && (bot.w.solo() || bot.i == 1) => Input { attack: true, ..Default::default() },
        _ => Input::default(),
    }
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
        return bot.walk(if all { v(33.0, 0.0, -8.8) } else { v(29.5, 0.0, -8.0) });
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
            // 벼랑의 서쪽에서 들어온 짝은 먼저 벼랑의 앞으로 나온다.
            _ if x < 24.5 && z < -4.8 => bot.walk(v(22.0, 0.0, -3.5)),
            _ if x < 46.0 && z < -4.8 || x < 43.0 => bot.walk(v(47.0, 0.0, -3.5)),
            _ => spring(bot, v(46.0, 4.4, -9.0), Vec2::new(5.0, 4.0)),
        };
    }
    if bird && !bot.w.solo() {
        // 벼랑의 동쪽에 내렸으면 모서리를 돌아서 간다.
        return bot.walk(if x > 28.0 && z < -4.8 { v(x, 0.0, -3.5) } else { v(21.0, 0.0, -4.5) });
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
    use crate::rpg::Ware;

    fn from_camp(players: &[usize], camp: usize) -> World {
        let mut w = World::new(alone(WIDE, MEADOW, build));
        w.party.clear(Place::Rooms);
        w.party.learn(Skill::Earth);
        w.level.floor_mut().camp = Some(camp);
        if camp > 0 {
            w.party.learn(Skill::Fire);
            w.level.switches.iter_mut().filter(|s| s.kind == SwitchKind::Orb(Skill::Fire)).for_each(|s| s.on_until = u32::MAX);
        }
        let on = &[ORB, LATCH, ROOT, STEPS][..[0, 0, 3, 0, 0, 0, 0, 0, 1, 2, 4][camp]];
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
            for camp in 0..11 {
                print!("{players:?} {camp}: ");
                finish(&mut from_camp(players, camp), bot, MEADOW, None, 180);
            }
        }
    }

    #[test]
    fn joining_or_leaving_never_blocks_the_meadow() {
        for tick in (300..6000).step_by(300) {
            for (players, i) in [(&[0, 1][..], 0), (&[0, 1], 1), (&[0], 1), (&[1], 0)] {
                for ticks in [&[tick][..], &[tick, tick + 400]] {
                    print!("{players:?} {ticks:?}: ");
                    finish(&mut from_camp(players, 0), bot, MEADOW, Some((ticks, i)), 240);
                }
            }
        }
    }

    /// `without`를 쓰지 못하면 `limit`(방의 x)을 넘지 못하고, 쓰면 넘는다.
    fn passes(players: &[usize], camp: usize, limit: f32, without: Option<Spell>, ready: fn(&mut World)) -> bool {
        let mut w = from_camp(players, camp);
        ready(&mut w);
        for _ in 0..60 * 40 {
            let inputs = std::array::from_fn(|i| {
                let Some(p) = w.players[i].as_ref().filter(|p| p.active()) else { return Input::default() };
                let mut input = bot(&Bot::new(&w, i, p), 0.0);
                let banned = |who: usize| w.element(i).map(|e| Spell::of(e, who)) == without;
                input.spell &= without.is_none() || !banned(i);
                input.other &= without.is_none() || !banned(1 - i);
                input
            });
            w.step(inputs);
            if w.players.iter().flatten().any(|p| p.pos.x > wheel::WIDE + limit) {
                return true;
            }
        }
        false
    }

    fn breached(w: &mut World) {
        w.party.learn(Skill::Fire);
        w.level.switches.iter_mut().filter(|s| s.kind == SwitchKind::Orb(Skill::Fire)).for_each(|s| s.on_until = u32::MAX);
        w.level.blocks.iter_mut().filter(|b| b.look == Look::Cracked).for_each(Block::remove);
    }

    #[test]
    fn every_scene_needs_both_halves() {
        let scenes: [(usize, f32, [Spell; 2], fn(&mut World)); 4] = [
            (0, wheel::WALL + 0.8, [Spell::Oil, Spell::Ember], |_| {}),
            (0, -10.0, [Spell::Gust, Spell::Ember], breached),
            (5, SLUICE + 0.8, [Spell::Jet, Spell::Frost], |_| {}),
            (8, TWINS + 0.8, [Spell::Pillar, Spell::Ember], |_| {}),
        ];
        for (camp, limit, spells, ready) in scenes {
            for players in [&[0][..], &[1], &[0, 1]] {
                assert!(passes(players, camp, limit, None, ready), "{players:?} {limit}");
                for spell in spells {
                    assert!(!passes(players, camp, limit, Some(spell), ready), "{players:?} {limit} {spell:?} 없이 지나갔다");
                }
            }
        }
    }

    /// 장화를 신고 돌기둥이나 폭발로 떠올라도 넘을 틈이 없다.
    #[test]
    fn nothing_flies_over_the_gates() {
        let l = alone(WIDE, MEADOW, build);
        let shut = |from: Vec3, to: Vec3| l.blocks.iter().any(|b| b.solid() && b.ray(from + Vec3::X * wheel::WIDE, to - from).is_some_and(|(t, _)| t < 1.0));
        for (x, floor) in [(wheel::WALL, 0.0), (SLUICE, 10.4), (288.0, 15.6), (TWINS, 20.8)] {
            for y in 0..(59.0 - floor) as i32 * 2 {
                for z in -23..=9 {
                    let from = Vec3::new(x - 0.5, floor + 0.2 + y as f32 / 2.0, z as f32 / 2.0);
                    assert!(shut(from, from + Vec3::X * 3.0), "{from}");
                }
            }
        }
        // 동쪽 끝의 격자는 새가 넘는 창만 열려 있다.
        for x in (645..690).map(|x| x as f32 / 2.0) {
            for y in 21..60 {
                let from = Vec3::new(x, y as f32, 4.0);
                let window = (WINDOW[0]..WINDOW[1]).contains(&x) && from.y > OVER;
                assert!(window || shut(from, from + Vec3::Z * 1.5), "{from}");
            }
        }
        // 벼랑의 가장자리 밖에서는 마지막 바람개비에 닿지 않고, 돌아온 뒤에는 열린다.
        for (from, to) in [((29.0, -5.0), (29.0, -8.0)), ((23.0, -9.0), (26.0, -9.0)), ((37.0, -9.0), (34.0, -9.0))] {
            for y in 13..60 {
                assert!(shut(Vec3::new(from.0, y as f32, from.1), Vec3::new(to.0, y as f32, to.1)), "{from:?} {y}");
            }
        }
        assert!((36.4 + RADIUS - BELL.x).min(-5.6 + RADIUS - BELL.z) > crate::TOUCH_RADIUS);
    }

    /// 벼랑의 바람개비를 건드려도 불 구슬이 없으면 끝나지 않는다.
    #[test]
    fn the_meadow_never_ends_without_the_fire_orb() {
        let mut w = from_camp(&[0], 10);
        let orb = w.level.switches.iter().position(|s| s.kind == SwitchKind::Orb(Skill::Fire)).unwrap();
        w.level.switches[orb].on_until = 0;
        w.players[0].as_mut().unwrap().pos = BELL + Vec3::new(wheel::WIDE, -0.4, 0.0);
        (0..30).for_each(|_| w.step([Input::default(); 2]));
        assert!(w.level.switches.iter().any(|s| s.kind == SwitchKind::Touch && s.on_until == u32::MAX) && !w.level.group_on(MEADOW, w.tick));
    }

    /// 먼저 건넌 2P는 얼음이 녹은 뒤에도 돌아서서 짝을 건네준다.
    #[test]
    fn whoever_crosses_first_can_bring_the_other() {
        let mut w = from_camp(&[0, 1], 5);
        w.level.switches.iter_mut().filter(|s| s.group == FILL).for_each(|s| s.on_until = u32::MAX);
        (0..120).for_each(|_| w.step([Input::default(); 2]));
        let at = Vec3::new(wheel::WIDE + 244.9, 10.9, -3.5);
        let p = w.players[1].as_mut().unwrap();
        (p.pos, p.prev_pos, p.safe, p.vel) = (at, at, at, Vec3::ZERO);
        finish(&mut w, bot, ORB, None, 60);
        assert!(w.falls == 0);
    }

    /// 물이 차도 얼지 않으면 돌기둥과 장화와 2단 점프로 건너지 못한다.
    #[test]
    fn nobody_crosses_the_water_without_ice() {
        let spot = |x: f32| Vec3::new(wheel::WIDE + x, 10.4 + RADIUS, -3.5);
        for (i, boots, pillar) in [(0, false, true), (0, true, true), (0, true, false), (1, true, false)] {
            let mut w = from_camp(&[0, 1], 5);
            if boots {
                w.party.wares.push(Ware::Boots);
            }
            w.level.switches.iter_mut().filter(|s| s.group == FILL).for_each(|s| s.on_until = u32::MAX);
            (0..120).for_each(|_| w.step([Input::default(); 2]));
            w.level.enemies.clear();
            w.drain = false;
            let set = |w: &mut World, x: f32| {
                let p = w.players[i].as_mut().unwrap();
                (p.pos, p.prev_pos, p.safe, p.vel, p.state) = (spot(x), spot(x), spot(x), Vec3::ZERO, crate::State::Active);
            };
            let mut far = 0f32;
            // 물 밑까지 떨어졌다가 다시 솟는 것까지 본다.
            let over = [58, 62].into_iter().flat_map(|a| (24..52).step_by(4).flat_map(move |b| (40..68).step_by(4).map(move |c| [a, a + b, a + b + c])));
            let edge = (12..68).step_by(2).map(|b| [200, 200 + b, 400]);
            for [first, second, third] in over.filter(|_| pillar).chain(edge) {
                if pillar && w.level.floor.as_ref().unwrap().spells.pillar.is_none() {
                    set(&mut w, 216.2);
                    for _ in 0..60 {
                        let input = cast(&Bot::new(&w, i, w.players[i].as_ref().unwrap()), Spell::Pillar, spot(232.0));
                        w.step([input, Input::default()]);
                        if w.level.floor.as_ref().unwrap().spells.pillar.is_some() {
                            break;
                        }
                    }
                    assert!(w.level.floor.as_ref().unwrap().spells.pillar.is_some(), "물가에 돌기둥이 서야 한다");
                    (0..30).for_each(|_| w.step([Input::default(); 2]));
                }
                set(&mut w, 207.0);
                // 200이면 물가 끝까지 달린 다음에 뛴다.
                let mut start = (first < 200).then_some(0);
                for t in 0..240 {
                    let p = w.players[i].as_ref().unwrap();
                    if !p.active() || p.pos.y < 5.5 {
                        break;
                    }
                    let x = p.pos.x - wheel::WIDE;
                    // 둑보다 낮으면 벽에 닿을 뿐이다.
                    far = far.max(if p.pos.y > 10.4 { x } else { 0.0 });
                    assert!(x < 243.8, "{i} 장화 {boots} 돌기둥 {pillar}: {first} {second} {third}");
                    if start.is_none() && x > 219.4 {
                        start = Some(t);
                    }
                    let at = start.map_or(-1, |s| t - s);
                    let base = if first < 200 { 0 } else { 200 };
                    // 다음 점프 바로 앞까지 누르고 있어야 끝까지 솟는다.
                    let jump = at >= first - base && ![second - base, third - base].iter().any(|j| (j - 2..*j).contains(&at));
                    let mut inputs = [Input::default(); 2];
                    inputs[i] = Input { jump, ..Bot::new(&w, i, p).walk(p.pos + Vec3::X * 5.0) };
                    w.step(inputs);
                }
            }
            println!("{i} 장화 {boots} 돌기둥 {pillar}: {far:.1}");
        }
    }

    /// 비행의 물길은 굽이가 고르고 벽과 바닥에 닿지 않으며, 놓친 갈래는 6초쯤 더 돈다.
    #[test]
    fn the_flight_is_smooth_and_clear() {
        let mut l = alone(WIDE, MEADOW, build);
        for g in l.gates.iter().filter(|g| [LATCH, ROOT].contains(&g.group)) {
            l.blocks[g.block].center = g.open;
        }
        let currents = l.floor.take().unwrap().currents;
        let mut shortest = 0.0;
        for (n, c) in currents.iter().enumerate() {
            let [long, short] = [0, 1].map(|k| c.length(k));
            shortest += short;
            println!("{n}: {long:.0}m {short:.0}m 갈래 {:.0}m", c.fork);
            assert!((5.0..7.0).contains(&((long - short) / c.speed)), "{n} {long} {short}");
            for line in 0..2 {
                let count = (c.length(line) * 4.0) as usize;
                for k in 0..count {
                    let (far, at) = (k as f32 / 4.0, c.at(line, k as f32 / 4.0));
                    let bend = c.way(line, (far - 1.0).max(1.0)).angle_between(c.way(line, (far + 1.0).max(3.0))) / 2.0;
                    assert!(bend < 1.0 / 5.0, "{n} {line} {far}: 굽이 {bend}");
                    let near = if n == 0 && far < 22.0 || n == 3 && far > c.length(line) - 14.0 { 0.55 } else { 2.0 };
                    let hit = l.blocks.iter().find(|b| b.push_out(at, near).is_some());
                    assert!(hit.is_none(), "{n} {line} {far} {}: {hit:?}", at - Vec3::X * wheel::WIDE);
                }
            }
            if let Some(next) = currents.get(n + 1) {
                for (line, long) in [(0, long), (1, short)] {
                    let (gap, turn) = (c.at(line, long).distance(next.at(0, 0.0)), c.way(line, long).angle_between(next.way(0, 0.0)));
                    assert!(gap < 0.3 && turn < 0.2, "{n} {line}: 이은 자리 {gap} {turn}");
                }
            }
        }
        assert!((180.0..230.0).contains(&shortest), "{shortest}");
    }

    /// 한 사람만으로도, 아무것도 하지 않아도 끝에 닿는다. 뛰어도 내려지지 않고 떨어지지 않으며, 갈래를 열수록 빨리 닿는다.
    #[test]
    fn the_flight_always_arrives() {
        let fly = |players: &[usize], open: bool, act: fn(u32) -> Input| {
            let mut w = from_camp(players, 9);
            w.level.enemies.clear();
            (0..100).for_each(|_| w.step([Input::default(); 2]));
            for &i in players {
                let p = w.players[i].as_mut().unwrap();
                let at = Vec3::new(wheel::WIDE + 219.0, 9.0, LANE + i as f32);
                (p.pos, p.prev_pos, p.safe, p.vel) = (at, at, at, Vec3::ZERO);
            }
            let coins = w.level.floor.as_ref().unwrap().coins.len();
            let mut landed = [false; 2];
            for t in 0..60 * 60 {
                if open {
                    let tick = w.tick;
                    w.level.switches.iter_mut().filter(|s| FORKS.iter().any(|f| f.2 == s.group)).for_each(|s| s.on_until = tick + 9);
                }
                w.step([act(t); 2]);
                // 나는 동안에는 늘 비행의 화면이다. 넘나드는 데서 등 뒤의 화면으로 튀지 않는다.
                for &i in players {
                    let on = w.players[i].as_ref().unwrap().stream.is_some_and(|r| r.current > 0 || r.far > 12.0) && w.players[i].as_ref().unwrap().pos.y > 7.6;
                    assert!(!on || matches!(w.cameras[i].zone.map(|n| w.level.floor.as_ref().unwrap().zones[n].view), Some(View::Chase { shot, .. }) if shot == FLOWN[0]), "{} {:?}", w.players[i].as_ref().unwrap().pos - Vec3::X * wheel::WIDE, w.cameras[i].zone);
                }
                players.iter().for_each(|&i| landed[i] |= w.players[i].as_ref().unwrap().ground.is_some() && w.players[i].as_ref().unwrap().pos.x < wheel::WIDE + 60.0);
                let floor = w.level.floor.as_ref().unwrap();
                if players.iter().all(|&i| landed[i]) && w.level.group_on(ROOT, w.tick) {
                    assert!(w.falls == 0);
                    return (t, coins - floor.coins.len());
                }
            }
            panic!("{players:?} {open}: {:?}", w.players.iter().flatten().map(|p| p.pos).collect::<Vec<_>>());
        };
        let idle = |_: u32| Input::default();
        let wild = |t: u32| Input { jump: t % 9 < 4, special: t % 31 < 3, attack: t % 50 < 3, roll: t % 40 < 3, stick: Vec2::new((t as f32 * 0.05).sin(), (t as f32 * 0.03).cos()), ..Default::default() };
        for players in [&[0][..], &[1], &[0, 1]] {
            let (short, best) = fly(players, true, idle);
            let (long, least) = fly(players, false, idle);
            println!("{players:?}: {short}틱 동전 {best}, 놓치면 {long}틱 동전 {least}");
            assert!((13 * 60..19 * 60).contains(&short) && long > short + 18 * 60 && best >= least + 8);
            fly(players, false, wild);
        }
    }

    /// 혼자서도 둘이서도 네 갈래를 모두 제때 열 수 있다. 1P의 갈래는 돌풍으로만, 2P의 갈래는 종으로만 열린다.
    #[test]
    fn every_fork_can_be_opened_in_flight() {
        for (players, without) in [(&[0][..], None), (&[1], None), (&[0, 1], None), (&[0, 1], Some(0)), (&[0, 1], Some(1))] {
            let mut w = from_camp(players, 9);
            w.level.enemies.clear();
            // 앞의 장면에서 쓰던 원소를 든 채로 오른다.
            w.heroes.iter_mut().for_each(|h| h.element = Element::Earth);
            let mut opened = [false; 4];
            while !w.level.group_on(ROOT, w.tick) || w.tick < 2 {
                assert!(w.tick < 60 * 70, "{players:?}");
                let inputs = std::array::from_fn(|i| {
                    let input = w.players[i].as_ref().map_or(Input::default(), |p| bot(&Bot::new(&w, i, p), 0.0));
                    match without {
                        Some(0) => Input { spell: false, other: false, ..input },
                        Some(_) => Input { attack: false, ..input },
                        None => input,
                    }
                });
                w.step(inputs);
                (0..4).for_each(|n| opened[n] |= w.level.group_on(FORKS[n].2, w.tick) && w.tick > 2);
            }
            println!("{players:?} {without:?}: {opened:?} {}틱", w.tick);
            // 지나기 전에 열려야 짧은 길로 간다. 놓친 갈래마다 5초 넘게 더 걸린다.
            assert!((w.tick < 1300) == without.is_none(), "{players:?} {without:?} {}", w.tick);
            assert!(opened == std::array::from_fn(|n| without.is_none_or(|k| n % 2 != k)), "{players:?} {without:?} {opened:?}");
        }
    }

    /// 물결 바닥은 그려지는 높이 그대로 어디서나 디딜 수 있다.
    #[test]
    fn the_downs_can_be_walked_where_they_are_drawn() {
        let l = alone(WIDE, MEADOW, build);
        for (x, z) in (40..100).flat_map(|x| (-33..12).map(move |z| (x as f32, z as f32))) {
            let at = Vec3::new(wheel::WIDE + x, swell(x, z) + 1.0, z);
            let ground = l.ground_below(at).map(|g| g.dist - 1.0);
            assert!(ground.is_some_and(|d| d.abs() < 0.2), "{x} {z}: {ground:?}");
        }
    }

    /// 물길에 오르기 앞서 탈 길을 한 번 따라가 보여 준다. 흔들림이 적은 설정에서는 보여 주지 않고 더 가까이 따라간다.
    #[test]
    fn the_stream_is_shown_before_the_flight() {
        for (players, calm) in [(&[0][..], false), (&[1], false), (&[0, 1], false), (&[0, 1], true)] {
            let mut w = from_camp(players, 8);
            w.calm = calm;
            let (mut shown, mut before, mut long) = (0, false, 0);
            while !w.level.group_on(ROOT, w.tick) || w.tick < 2 {
                assert!(w.tick < 60 * 120, "{players:?}");
                let inputs = std::array::from_fn(|i| w.players[i].as_ref().filter(|p| p.active()).map_or(Input::default(), |p| bot(&Bot::new(&w, i, p), 0.0)));
                w.step(inputs);
                let now = w.reveal.is_some() && w.players.iter().flatten().all(|p| p.pos.z > 2.0);
                long += u32::from(now);
                (shown, before) = (shown + u32::from(now && !before), now);
                let flown = w.level.floor.as_ref().unwrap().zones.iter().filter(|z| matches!(z.view, View::Chase { shot, .. } if shot == FLOWN[usize::from(calm)])).count();
                assert!(flown == 8 && (!calm || !now));
            }
            // 화면을 벗어나 일찍 그치지 않는다.
            assert!(shown == u32::from(!calm) && (calm || long > 50), "{players:?} {calm} {shown} {long}");
        }
    }

    /// 비행을 마치지 않고는 벼랑 밑이 열리지 않는다. 처음 풀밭의 어디에서 뛰어도 벼랑 위에 오르지 못한다.
    #[test]
    fn the_cliff_waits_for_the_flight() {
        let mut w = from_camp(&[0, 1], 9);
        w.party.wares.push(Ware::Boots);
        w.level.enemies.clear();
        for skill in [Element::Wind, Element::Earth, Element::Fire, Element::Water] {
            for (n, x) in (20..46).step_by(2).enumerate() {
                for z in [-10.0, -4.4, -2.0] {
                    let at = Vec3::new(wheel::WIDE + x as f32, RADIUS, z);
                    if (23.0..37.0).contains(&(x as f32)) && z < -5.0 {
                        continue;
                    }
                    let face = Vec3::new(wheel::WIDE + 30.0, 0.0, -9.0) - at;
                    for i in 0..2 {
                        let p = w.players[i].as_mut().unwrap();
                        (p.pos, p.prev_pos, p.safe, p.vel, p.spell_wait, p.facing) = (at, at, at, Vec3::ZERO, 0, face.with_y(0.0).normalize());
                    }
                    for t in 0..150 {
                        let input = |i: usize| Input { pick: (t == 0).then_some(skill), spell: t % 40 == 5, special: t > 60 && n % 2 == 0, jump: t % 60 > 12 && t % 60 < 40 || t % 60 > 42, ..Bot::new(&w, i, w.players[i].as_ref().unwrap()).walk(Vec3::new(wheel::WIDE + 30.0, 0.0, -9.0)) };
                        let inputs = [input(0), input(1)];
                        w.step(inputs);
                        let up = w.players.iter().flatten().any(|p| p.pos.y > 12.4 && (24.0..36.0).contains(&(p.pos.x - wheel::WIDE)) && p.pos.z < -6.0);
                        assert!(!up && !w.level.group_on(ROOT, w.tick), "{skill:?} {x} {z}");
                    }
                }
            }
        }
    }

    /// 두 사람의 문이 열렸으면 문을 지나지 않았어도 다음 할 일을 알려 준다.
    #[test]
    fn the_goal_moves_on_once_the_twin_gate_is_open() {
        let mut w = from_camp(&[0], 8);
        w.step([Input::default(); 2]);
        let twins = goal(&w);
        w.level.switches.iter_mut().filter(|s| s.group == TWIN).for_each(|s| s.on_until = w.tick + 90);
        (0..200).for_each(|_| w.step([Input::default(); 2]));
        assert!(twins.contains("돌기둥") && goal(&w) == "변신해 울타리를 지나자", "{twins} {}", goal(&w));
    }

    /// 한 스위치가 떨어진 것들을 열면 컷을 나눠 저마다 가까이서 비춘다.
    #[test]
    fn far_apart_gates_get_their_own_shots() {
        use crate::cinema::tests::{each_part_gets_a_shot, visit};
        each_part_gets_a_shot(visit(Place::Garden), 81, 930.0, 3);
    }
}
