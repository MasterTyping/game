//! 정원의 새 방. 앞뜰의 문으로 들어가고, `--rooms`로 따로 열 수도 있다. 지금은 층층 화단의 아래 두 단, 마른 우물, 층층 화단의 윗단이 차례로 이어진다.
//! 자리와 장면의 번호는 `docs/LEVEL_DESIGN.md` 5장의 것이다.

use glam::{Quat, Vec2, Vec3};

use crate::ball::BALL_RADIUS;
use crate::camera::{FOLLOW, Shot, View, Way};
use crate::castle::{Blade, Door, Drop, HEDGE, Lamp, Place, Swap, walk};
use crate::current::Current;
use crate::level::{Block, EnemyKind, Gate, Level, Look, Switch, SwitchKind};
use crate::rpg::{Element, Skill};
use crate::spell::Spell;
use crate::story::{Line, Speaker::{One, Two}, say};
use crate::{DT, GRAVITY, Input, JUMP_SPEED, Player, RADIUS, RUN_SPEED, World};

/// 층층 화단은 x 0에서 시작하고, 우물의 자리는 모두 이만큼 동쪽이다.
pub const WELL: f32 = 282.0;
/// 우물의 바위 턱마다 서쪽 끝과 동쪽 끝(우물에서 잰 x), 윗면.
pub const WELL_SHELVES: [([f32; 2], f32); 7] = [([8.6, 28.0], 12.0), ([36.0, 84.0], 12.0), ([36.0, 79.4], 24.0), ([4.0, 28.0], 24.0), ([8.6, 28.0], 36.0), ([36.0, 84.0], 36.0), ([3.8, 33.6], 48.0)];
/// 우물의 기운 목: 두 벽이 시작하는 x와 높이, 동쪽으로 기운 각. 문은 `NECK_GATE`까지이고 그 위는 바위다. 모형은 `assets/dressing/drywell.py`의 것이다.
pub const NECK: ([f32; 2], f32, f32) = ([28.0, 36.0], 36.0, 25.0 * std::f32::consts::PI / 180.0);
pub const NECK_GATE: f32 = 43.0;
pub const SPANS: [[f32; 2]; 2] = [[0.0, 240.0], [WELL, WELL + 88.0]];
const DEEP: [f32; 2] = [-8.0, 8.0];
/// 1번 방의 북쪽 벽. 길과 벽 사이는 높은 회랑이다.
pub const HALL: f32 = -26.0;
/// 회랑에 놓인 단의 서쪽 끝, 동쪽 끝, 윗면과, 남북 끝.
pub const STEPS: [[f32; 3]; 1] = [[84.0, 95.0, 1.6]];
pub const STEPS_DEEP: [f32; 2] = [-21.0, -13.0];
/// 회랑의 큰 기둥이 선 x와 z.
pub const COLUMNS: [f32; 2] = [8.0, 97.0];
pub const COLUMN_Z: f32 = -10.5;
/// 무너진 둥근 극장의 가운데. 남쪽이 트인 반원이고, 각은 동쪽에서 북쪽으로 잰다(도).
pub const BOWL_AXIS: Vec3 = Vec3::new(44.0, 0.0, 6.0);
/// 단의 안팎 반지름, 윗면, 동쪽 끝과 서쪽 끝의 각. 서쪽 A, 동쪽 A, B, C의 차례다.
pub const TIERS: [([f32; 2], f32, [f32; 2]); 4] = [([22.5, 28.3], 0.0, [142.0, 184.0]), ([22.5, 28.3], 0.0, [-4.0, 60.0]), ([16.0, 22.0], 4.0, [76.0, 120.0]), ([9.0, 15.0], 10.0, [0.0, 62.0])];
/// 객석이 남은 각과, 줄마다의 안쪽 반지름과 윗면. 마지막은 바깥벽이다.
pub const SEATS: [f32; 2] = [30.0, 150.0];
pub const ROWS: [[f32; 2]; 4] = [[28.3, 1.5], [29.2, 2.4], [30.1, 3.3], [31.0, 60.0]];
/// 토막 하나의 각.
pub const WEDGE: f32 = 10.0;
/// 극장의 양옆에 남은 바닥이 끝나는 x.
pub const APRON: [f32; 2] = [21.5, 66.5];
/// 넷째 바람길이 들이받는 벽의 토막. 윗면 가운데와 절반 크기다.
pub const STUMP: (Vec3, Vec2) = (Vec3::new(33.4, 11.0, -1.9), Vec2::new(0.9, 2.7));
/// 이 사이에서는 북쪽의 곧은 벽을 비운다.
pub const BEYOND: [f32; 2] = [14.5, 73.5];
/// 바람길의 벽과 나가는 문이 선 x.
pub const EXIT: f32 = 82.0;
const NARROW: [f32; 2] = [-5.0, 5.0];
/// 셋째 종이 튕겨 오는 벽의 겉면.
const CHIME_WALL: f32 = 230.6;
/// 극장의 동쪽, 허공을 반원으로 두른 큰 회랑. 두 단의 안팎 반지름과 윗면이고, 각은 극장처럼 동쪽에서 북쪽으로 잰다.
pub const GALLERY_AXIS: Vec3 = Vec3::new(150.0, 0.0, 0.0);
pub const RINGS: [([f32; 2], f32); 2] = [([41.0, 53.0], 12.0), ([53.0, 64.0], 24.0)];
/// 단이 남은 각. 둘 사이의 큰 틈은 위아래가 함께 무너진 자리다.
pub const MID_SPANS: [[f32; 2]; 2] = [[20.0, 80.0], [110.0, 180.0]];
pub const TOP_SPANS: [[f32; 2]; 3] = [[60.0, 80.0], [110.0, 130.0], [150.0, 170.0]];
/// 두 단 사이의 옹벽이 윗단의 밑까지 온전한 각은 `TOP_SPANS`고, 여기서는 이 높이까지 무너졌다.
pub const TORN_SPANS: [[f32; 2]; 2] = [[20.0, 60.0], [130.0, 150.0]];
pub const TORN: f32 = 14.0;
/// 허공을 건너는 땅길의 둥근 보루 둘. 윗면의 가운데와 반지름이다.
pub const BASTIONS: [Vec3; 2] = [Vec3::new(115.5, 0.0, -2.5), Vec3::new(203.0, 0.0, -2.5)];
pub const BASTION: f32 = 10.5;
/// 공의 뜰을 이루는 둥근 바닥들: 가운데와 반지름. 둘은 남쪽 허공으로 불거지고, 마지막은 북쪽으로 물러난 반원 벽감이다.
pub const COURT: [(Vec3, f32); 3] = [(Vec3::new(131.4, 0.0, 0.0), 8.6), (Vec3::new(147.6, 0.0, 1.0), 7.0), (Vec3::new(133.5, 0.0, -8.0), 6.4)];
/// 뜰의 서쪽 끝과 동쪽 끝, 네모난 바닥의 남쪽 끝.
const YARD: [f32; 3] = [125.0, 152.0, 4.5];
/// 둑의 북쪽 끝에 무너진 채 선 둥근 탑의 가운데와 반지름, 그리고 높이.
pub const TURRET: (Vec3, f32, f32) = (Vec3::new(123.3, 0.0, -8.4), 4.2, 9.0);
/// 가시 다리의 서쪽 끝, 동쪽 끝, 폭의 절반.
pub const VIADUCT: [f32; 3] = [152.0, 194.0, 5.0];
/// 큰 틈의 밑에 홀로 남은 탑. 윗면의 가운데와 절반 폭이다. 회랑보다 낮아 실려 가는 사람을 가리지도, 디딤돌이 되지도 않는다.
pub fn lone_tower() -> (Vec3, f32) {
    (gallery(44.0, 102.5, 6.0), 2.2)
}
/// 두 길이 나뉘는 각과, 두 길을 나누는 반지름.
pub const LANES: [f32; 2] = [126.0, 162.0];
pub const DIVIDE: f32 = 47.0;
/// 윗단의 첫 바람길의 차례.
const TOP: usize = 7;
/// 회랑의 방에서 북쪽 끝의 벽과, 극장 쪽의 벽이 끝나는 x.
const DEEP_HALL: f32 = -72.0;
const WING: f32 = 84.0;
/// 종을 치면 나오는 것이 숨어 있는, 북쪽 벽 뒤까지의 거리.
const BEHIND: f32 = 12.0;

// 스위치의 번호. 같은 색으로 그린다.
const WEIGHT: usize = 0;
const SOUTH_LANE: usize = 1;
const NORTH_LANE: usize = 2;
const DOWN: usize = 3;
const CHIMES: usize = 4;
const LOOK_BACK: usize = 5;
pub(crate) const ORB: usize = 6;
const WHEEL: usize = 7;
const WINDOW: usize = 8;
const UP: usize = 9;
/// 바람의 구슬, 둑 위의 문, 가시밭의 문.
const WIND: usize = 10;
const BANK: usize = 11;
const HURDLE: usize = 12;
/// 우물 바닥의 구덩이, 우물의 둑 위.
const PIT: usize = 14;
const DAM: usize = 15;
/// 무게 문을 먼저 지난 사람이 뒷사람에게 내려 주는 옆벽.
const BACK: usize = 17;

/// 넷째 바람길이 끝에 닿으면 나가는 문이 열리고 끊긴 A단이 떠올라 이어진다.
pub const DELIVERED: usize = 18;
/// 둘째와 넷째 바람길을 돌리는 바람개비, B단과 C단의 착지 자리.
const TURN_B: usize = 19;
const TURN_OUT: usize = 20;
const LAND_B: usize = 21;
const LAND_C: usize = 22;
/// 회랑의 물길들: 땅에서 가운데 단으로, 큰 틈을 건너, 윗단의 셋.
const LAND_MID: usize = 23;
const TURN_GAP: usize = 24;
const LAND_GAP: usize = 25;
const TURN_FIRST: usize = 26;
const LAND_FIRST: usize = 27;
const LAND_SECOND: usize = 28;
const TURN_LAST: usize = 29;
const LAND_LAST: usize = 30;
const TURN_WELL: usize = 31;
const LAND_WELL: usize = 32;
/// 바람개비가 물길을 돌려 두는 틱. 처음 하는 사람도 불고 나서 천천히 걸어가 탄다.
pub(crate) const TURNED: u32 = 1200;

/// 회오리는 오를 벽에서 이만큼 앞에 세운다.
const NEAR: f32 = 1.8;
/// 돌풍을 기다리는 높은 바람개비.
const HIGH_VANE: Vec3 = Vec3::new(117.0, 5.1, -6.3);
/// 무게 발판을 가둔 우리의 서쪽 면과, 발판의 가운데. 회오리는 `CATCH`에 선다.
const CAGE: f32 = 137.0;
const LOAD: Vec3 = Vec3::new(139.4, 0.0, 5.2);
const CATCH: f32 = 138.9;
/// 가시밭 서쪽 둑의 단에 놓인 발판. 짝이 공을 타는 동안 밟고 선다. 공은 단에 오르지 못한다.
const SHORE: Vec3 = Vec3::new(148.5, 1.2, -5.5);
/// 두 길의 바깥쪽 높은 턱이 시작하고 끝나는 각과, 안쪽 반지름과, 윗면.
pub const SHELF: ([f32; 2], f32, f32) = ([134.0, 138.0], 49.8, 17.0);
/// 우물 바닥의 구덩이. 회오리에 떠도 못 건너는 폭이다.
const HOLE: [f32; 2] = [WELL + 43.0, WELL + 63.0];
/// 회오리를 타야 보이는 높은 종과, 앞을 가린 난간.
const PARAPET: [f32; 2] = [228.0, 29.1];

pub(crate) fn level() -> Level {
    let mut l = Level::rooms(Place::Rooms, &SPANS, SPANS[1][1]);
    terraces(&mut l);
    gallery_mid(&mut l);
    well(&mut l);
    // 뒤의 물길에 닿으면 앞의 것이 모두 멎으므로, 물길은 가는 차례대로 놓는다.
    gallery_top(&mut l);
    let v = Vec3::new;
    // 두 방을 잇는 문은 하나다. 우물에서 나오면 굴뚝 바로 옆에 선다.
    l.passage([(v(96.0, 12.0, -6.6), Vec3::Z), (v(WELL + 24.0, 48.0, 0.0), Vec3::X)], None, Some(DOWN));
    l.floor_mut().last = Some(LOOK_BACK);
    l
}

/// 정원으로 돌아가는 문.
pub(crate) fn way_back() -> Door {
    Door { to: Place::Garden, pos: Vec3::new(12.0, 0.0, -4.6), hidden: None }
}

/// 1번 방: 무너진 극장을 지나 허공 위의 땅길을 동쪽으로 간 뒤, 바람을 타고 둥근 회랑의 가운데 단에 올라 서쪽으로 되돌아오고, 굴뚝을 올라 윗단의 끊긴 자리 셋을 이어 타고 동쪽 끝의 종으로 간다.
fn terraces(l: &mut Level) {
    let v = Vec3::new;
    let [north, south] = DEEP;
    l.ground([0.0, APRON[0]], [HALL, south]);
    l.ground([APRON[1], 100.0], [HALL, south]);
    let fence = l.blocks.len();
    l.fence(SPANS[0], [DEEP_HALL, south], [12.0, HEDGE, 34.0, HEDGE]);
    // 극장과 회랑은 남쪽이 트여 있어 허공 위에는 울타리를 두지 않는다. 남쪽 벽은 `fence`가 여섯째 다음에 놓는다.
    let hedge = l.blocks[fence + 6].clone();
    l.blocks[fence + 6].look = Look::Unseen;
    for [west, east] in [[SPANS[0][0] - 1.0, APRON[0]], [APRON[1], 100.0]] {
        l.wall(v(west, -2.0, south + 0.01), v(east, HEDGE, south + 1.0), hedge.look);
    }
    // 북쪽의 곧은 벽은 극장의 양옆에만 있다. 객석의 뒤에서는 비우고, 회랑에서는 훨씬 멀리 물러난다.
    l.blocks[fence + 4].look = Look::Unseen;
    for ([west, east], look) in [([SPANS[0][0] - 1.0, BEYOND[0]], Look::Prop), ([BEYOND[1], WING], Look::Prop), (BEYOND, Look::Unseen)] {
        l.wall(v(west, -2.0, HALL - 1.0), v(east, 34.0, HALL - 0.01), look);
    }
    l.wall(v(SPANS[0][0] - 1.0, 34.0, HALL - 1.0), v(WING, 60.0, HALL - 0.01), Look::Unseen);
    l.wall(v(WING - 1.0, -30.0, DEEP_HALL), v(WING, 60.0, HALL), Look::Unseen);
    for [west, east, top] in STEPS {
        l.wall(v(west, 0.0, STEPS_DEEP[0]), v(east, top, STEPS_DEEP[1]), Look::Prop);
    }
    for x in COLUMNS {
        l.wall(v(x - 0.7, 0.0, COLUMN_Z - 0.7), v(x + 0.7, 26.0, COLUMN_Z + 0.7), Look::Stage);
    }
    // 우물의 문이 기대는 벽
    l.wall(v(92.0, 11.3, north - 0.8), v(100.0, 19.0, north), Look::Prop);

    // 1 무너진 극장. 낮은 굴뚝 C1과 선반 SH는 나중에 온다.
    theatre(l);
    l.wall(v(84.6, 0.0, north), v(85.4, 0.8, south), Look::Hedge);
    l.wall(v(0.0, 0.0, -8.0), v(0.3, 10.0, -5.0), Look::Prop);
    l.wall(v(5.2, 3.0, -8.0), v(5.6, 9.0, -5.0), Look::Prop);
    l.rough(0.5, 1.0, [0.0, 9.0], [-8.0, -5.0]);
    l.rough(5.0, -1.0, [3.0, 9.0], [-8.0, -5.0]);
    l.slab(v(7.5, 9.0, -6.5), Vec2::new(5.0, 3.0), Look::Prop);
    l.slab(v(17.0, 5.5, -6.5), Vec2::new(6.0, 3.0), Look::Prop);

    // 2 바람의 구슬
    l.switch(SwitchKind::Orb(Skill::Wind), WIND, v(8.0, 1.4, 0.0));

    // 허공 위의 땅길: 둥근 보루, 네모난 길, 가시 다리, 둥근 보루. 좁은 턱이 가장자리를 따라간다.
    for top in BASTIONS {
        l.disc(top, BASTION, 0.0, 2.0);
    }
    let [west, east, half] = VIADUCT;
    l.wall(v(west, -2.0, -half), v(east, 0.0, half), Look::Stage);
    for z in [-half, half - 0.4] {
        l.wall(v(west, 0.0, z), v(east, HEDGE, z + 0.4), Look::Stage);
    }
    court(l);
    // 문이 난 벽은 허공 쪽으로 돌아가거나 넘어갈 수 없다. 틈이 아니라 문이 길을 막는다.
    let shut = |l: &mut Level, x: f32, top: f32, [from, to]: [f32; 2]| {
        l.wall(v(x - 0.4, -30.0, HALL), v(x + 0.4, SEAL, from), Look::Unseen);
        l.wall(v(x - 0.4, -30.0, from), v(x + 0.4, -2.0, to), Look::Unseen);
        l.wall(v(x - 0.4, top, from), v(x + 0.4, SEAL, to), Look::Unseen);
        // 남쪽으로 불거진 바닥에서 뛰어 돌아가지도 못한다.
        l.wall(v(x - 0.4, -30.0, to), v(x + 0.4, SEAL, south + 6.0), Look::Unseen);
        // 회랑의 가운데 단 밑으로도 이어진다.
        l.wall(v(x - 0.4, -30.0, -42.0), v(x + 0.4, 10.6, HALL), Look::Unseen);
        l.wall(v(x - 0.4, -30.0, DEEP_HALL), v(x + 0.4, 6.0, -42.0), Look::Unseen);
    };

    // 3 떠서 부는 돌풍: 화분 속의 바람개비는 회오리에 떠야 보이고, 돌리면 둑 위의 문이 내려가고 디딤판이 솟는다.
    pot(l, HIGH_VANE - Vec3::Y * 1.75, 1.75, 1.4);
    l.switches.push(Switch { kind: SwitchKind::Vane, ..bell(BANK, HIGH_VANE, None) });
    // 4 둑. 둥근 보루의 북쪽 끝까지 막는다.
    let (bank, way) = (-12.0, [-4.6, 3.2]);
    l.wall(v(122.0, -2.0, bank), v(125.0, 4.0, south), Look::Stage);
    let gate = l.wall(v(123.1, 4.0, way[0]), v(123.9, 8.0, way[1]), Look::Gate(BANK));
    slide(l, BANK, gate, Vec3::NEG_Y * 4.1, true);
    shut(l, 123.5, 8.0, way);
    // 북쪽은 둥근 탑이, 남쪽은 부러진 벽이 문을 문다. 남쪽은 남쪽에서 보는 눈앞이라 얇다.
    l.disc(TURRET.0 + Vec3::Y * TURRET.2, TURRET.1, 0.0, TURRET.2 + 2.0);
    l.wall(v(123.0, 4.0, way[1]), v(124.0, 6.0, south), Look::Stage);
    let step = l.slab(v(121.0, -0.05, (way[0] + way[1]) / 2.0), Vec2::new(2.0, 6.6), Look::Prop);
    slide(l, BANK, step, Vec3::Y * 2.05, true);

    // 5 공은 무게: 발판에 공이 있는 동안만 열린다. 우리 밑으로는 공만 지나고, 굴러온 공은 회오리가 붙들어야 선다.
    l.add_nest(EnemyKind::Chaser, v(128.5, 0.6, 1.0), Vec3::Z);
    let side = l.blocks.len();
    door(l, 143.0, 0.0, [6.4, HEDGE], (WEIGHT, false));
    shut(l, 143.0, 6.4, DEEP);
    // 문은 공이 달아나면 닫히므로, 누구든 지나면 문 옆의 벽이 영영 내려간다.
    l.switch(SwitchKind::Touch, BACK, v(145.5, 1.2, 0.0));
    plate(l, WEIGHT, LOAD, Some(1));
    // 회오리는 가만히 있는 공도 끌어오므로, 1P가 불어야 도는 바람개비를 함께 둔다.
    l.switches.push(Switch { kind: SwitchKind::Vane, ..bell(WEIGHT, v(138.3, 1.75, 7.2), None) });
    for (low, high, from) in [(v(CAGE - 0.2, 0.0, 2.3), v(142.6, 4.0, 2.5), 0.0), (v(CAGE - 0.2, 0.0, 2.5), v(CAGE, 4.0, south), 1.6)] {
        l.wall(low.with_y(from), high, Look::Barrier);
        l.wall(low.with_y(4.0), high.with_y(11.3), Look::Unseen);
    }
    l.bramble([CAGE, CAGE + 1.0], [2.5, south], 0.0);
    // 우리의 지붕. 공 대신 돌기둥이 발판에 솟지 못한다.
    l.wall(v(CAGE, 3.6, 2.5), v(142.6, 3.8, south), Look::Barrier);

    // 6 첫 공 타기
    l.add_nest(EnemyKind::Chaser, v(149.0, 0.6, 4.0), Vec3::Z);
    let [_, _, half] = VIADUCT;
    l.bramble([VIADUCT[0], VIADUCT[1]], [-half, half], 0.0);
    // 한 사람이 둑의 발판을 밟는 동안 한 사람이 공을 타고 가며 바람개비를 분다. 공 위의 둘은 늘 같은 자리라, 공에서 다 닿는 장치로는 일을 나눌 수 없다. 놓치면 공이 문 앞에 멎는다.
    let gate = l.wall(v(182.6, 0.0, -half), v(183.4, 4.0, half), Look::Gate(HURDLE));
    slide(l, HURDLE, gate, Vec3::NEG_Y * 4.1, true);
    shut(l, 183.0, 4.0, [-half, half]);
    // 불고 돌아와 밟거나, 밟고 나서 타고 가서는 늦는다.
    l.switches.push(Switch { kind: SwitchKind::Vane, ..bell(HURDLE, v(177.0, 1.75, -3.0), Some(60)) });
    l.wall(SHORE - v(1.5, SHORE.y, 1.5), SHORE + v(1.5, 0.0, 1.5), Look::Prop);
    plate(l, HURDLE, SHORE, None);
    stubs(l, SHORE);

    // 7 바람을 띄워 오르기: 그대로 두면 다리 곁을 돌아 되돌아오고, 띄우면 회랑의 가운데 단에 내린다.
    let mouth = [v(208.0, 1.1, 1.0), v(208.2, 1.1, -2.5), v(207.4, 1.1, -6.0)];
    let low = [v(204.8, 2.4, -13.4), v(200.2, 2.6, -21.4), v(193.4, 2.6, -25.0), v(187.4, 2.6, -21.0), v(187.2, 2.3, -13.6), v(192.6, 1.5, -8.2), v(200.4, 0.65, -4.4)];
    let g = gallery;
    let high = [v(206.8, 3.6, -12.0), g(61.0, 19.0, 7.2), g(61.4, 26.0, 11.6), g(59.6, 33.0, 15.2), g(55.0, 39.0, 16.4), g(49.6, 44.0, 14.4), g(47.0, 50.0, 12.65)];
    l.current(Current { speed: 13.0, lift: Some(v(207.9, 0.0, -4.4)), arrive: Some(LAND_MID), ..Current::new(&[&[&mouth[..], &low].concat(), &[&mouth[..], &high].concat()]) });

    let deep = [DEEP_HALL, south];
    for top in [-4.0, 7.0] {
        l.net([83.0, 240.0], deep, top);
    }
    l.net([80.0, 240.0], deep, 20.0);
    let floor = l.floor_mut();
    floor.coins = [(6.5, 10.0, -6.5, 1), (16.5, 6.5, -6.5, 1), (97.0, 13.0, 4.4, 2), (88.0, 2.6, -17.0, 1)]
        .into_iter()
        .flat_map(|(x, y, z, count)| (0..count).map(move |n| v(x + n as f32 * 1.6, y, z)))
        // 극장과 회랑의 동전은 바람길 위에 있어, 실려 가며 줍는다. 하나는 객석에 있다.
        .chain([v(34.0, -0.9, 3.4), v(44.0, -1.8, 3.4), v(54.0, -0.3, 2.2), v(36.0, 6.0, 4.6), v(25.4, 5.9, -2.8), round(17.0, 61.0, 11.0), v(32.0, 16.5, -1.0), v(25.8, 16.4, -12.0), v(47.0, 13.2, -20.6), v(63.8, 8.0, -11.6), round(28.7, 145.0, 2.5)])
        .chain([g(61.0, 19.0, 7.2), g(59.6, 33.0, 15.2), g(56.0, 88.0, 16.5), g(57.0, 97.0, 17.0), g(58.5, 140.0, 21.5), g(41.0, 106.0, 29.5), g(36.0, 97.0, 31.0), v(166.0, 30.5, -18.0), v(182.0, 30.0, 1.0)])
        .collect();
    floor.camps = [v(4.0, 0.0, 3.0), v(110.0, 0.0, 3.0), v(128.0, 0.0, 5.0), v(208.0, 0.0, -7.0), g(43.4, 36.0, 12.0), g(43.4, 119.0, 12.0), v(92.0, 24.0, 5.0), g(61.6, 117.0, 24.0), v(226.0, 24.0, -3.0)].into();
    for (at, big) in [(v(75.0, 0.8, -17.0), false), (v(114.0, 0.8, -6.0), false), (v(134.0, 0.8, -6.0), false), (g(47.0, 170.0, 12.8), false), (g(47.0, 22.5, 12.8), true), (v(18.5, 6.3, -6.5), true)] {
        l.add_fruit(at, big);
    }

    // 카메라가 뒤로 물러서는 서쪽 끝과 굴뚝의 바깥벽은 울타리로만 보인다.
    l.lower(v(-0.5, 1.0, 0.0), HEDGE);
    // 문 앞에서 기다리는 동안 문틀이 화면의 위쪽 절반을 덮지 않게 한다.
    l.lower(v(143.0, 2.0, -5.0), 4.8);
    l.blocks[side].look = Look::Gate(BACK);
    slide(l, BACK, side, Vec3::NEG_Y * 6.7, true);
    l.lower(v(143.0, 5.0, 0.0), 4.8);

    // 땅길은 남쪽의 허공에서 본다. 길 너머로 회랑의 두 단이 늘 함께 보인다. 둑을 넘은 뒤에는 곧게 북쪽을 보아 둑의 뒤에 선 사람이 가리지 않는다.
    l.shot(v(125.0, -20.0, DEEP_HALL), v(151.0, 11.0, south), over(Vec3::NEG_Z, 16.0, 6.5, 62.0));
    l.shot(v(103.0, -20.0, DEEP_HALL), v(151.0, 11.0, south), over(v(0.35, 0.0, -1.0), 16.0, 6.5, 62.0));
    l.shot(v(151.0, -20.0, -6.0), v(191.0, 11.0, south), over(v(1.0, 0.0, -0.75), 14.5, 6.5, 62.0));
    l.shot(v(151.0, -20.0, DEEP_HALL), v(240.0, 11.0, south), over(v(-0.4, 0.0, -1.0), 17.0, 7.0, 62.0));
    // 낮은 굴뚝과 선반은 옆에서 보아야 벽 사이가 보인다.
    for (low, high) in [(v(-1.0, -1.0, north), v(5.6, 14.0, -4.9)), (v(5.6, 3.0, north), v(21.0, 14.0, -4.9))] {
        l.zone(low, high, View::follow(Vec3::NEG_Z));
    }
    // 처음 들어서면 무너진 극장을 굽어보다가 잠든 석수 쪽으로 내려온다.
    l.floor_mut().reveals.push((0, View::glide([v(62.0, 19.0, 13.0), v(33.0, 8.0, 12.0)], [v(38.0, 2.0, -12.0), v(46.0, 4.0, -12.0)])));
}

/// 땅길의 문을 넘지 못하게 막는 높이. 회오리에 떠서 두 번 뛰어도 닿지 않는다.
const SEAL: f32 = 22.0;

/// 허공 너머에서 `dir`를 향해 멀찍이 따라가는 화면. 벽에 가려도 다가가지 않는다.
fn over(dir: Vec3, back: f32, up: f32, lens: f32) -> View {
    View::Chase { way: Way::Line(dir.normalize()), shot: Shot { back, up, ahead: 3.0, aim: 1.2, lens, solid: false } }
}

/// 회랑의 허공 가운데 쪽에서 단을 마주 보는 화면. `lead`(라디안)만큼 가는 쪽으로 튼다.
fn inside(lead: f32, back: f32, up: f32, lens: f32) -> View {
    View::Chase { way: Way::Round { axis: GALLERY_AXIS, turn: std::f32::consts::PI + lead }, shot: Shot { back, up, ahead: 2.0, aim: 1.4, lens, solid: false } }
}

/// 회랑의 단 위를 각을 따라 가로막는 벽. 두께는 0.8이다.
fn across(l: &mut Level, a: f32, [inner, outer]: [f32; 2], [low, high]: [f32; 2], look: Look) -> usize {
    let half = Vec3::new((outer - inner) / 2.0, (high - low) / 2.0, 0.4);
    l.blocks.push(Block { center: gallery((inner + outer) / 2.0, a, (low + high) / 2.0), half, rot: Quat::from_rotation_y(a.to_radians()), look });
    l.blocks.len() - 1
}

/// 회랑의 가운데 단: 큰 틈을 건너는 바람길, 저마다 상대의 문을 여는 두 길, 우물로 가는 종.
fn gallery_mid(l: &mut Level) {
    let (v, g) = (Vec3::new, gallery);
    let [north, south] = DEEP;
    let [([inner, outer], y), ([_, rim], top)] = RINGS;
    for at in MID_SPANS.into_iter().flat_map(wedges) {
        ring(l, [inner, outer], [y - 1.2, y], at, Look::Stage);
        ring(l, [inner, inner + 0.4], [y, y + 0.8], at, Look::Stage);
    }
    for at in TOP_SPANS.into_iter().flat_map(wedges) {
        ring(l, [outer, rim], [top - 1.2, top], at, Look::Stage);
    }
    for (spans, high) in [(&TOP_SPANS[..], top - 1.2), (&TORN_SPANS, TORN)] {
        for at in spans.iter().copied().flat_map(wedges) {
            ring(l, [outer, outer + 2.0], [y - 1.2, high], at, Look::Stage);
        }
    }
    // 회랑의 바깥은 닫혀 있다.
    for at in wedges([10.0, 170.0]) {
        ring(l, [rim + 1.0, rim + 2.0], [-30.0, 60.0], at, Look::Unseen);
    }
    // 허공 쪽의 보이지 않는 난간. 땅길에서 떠올라 두 길을 건너뛰지 못하고, 두 길의 문을 허공으로 돌아가지도 못한다.
    for at in wedges([LANES[0] - 2.0, MID_SPANS[1][1]]) {
        ring(l, [inner - 0.3, inner], [y - 6.0, y + 20.0], at, Look::Unseen);
    }

    // 8 큰 틈: 그대로 두면 제자리를 돌고, 돌리기만 하면 틈 밑으로 잠겼다가 되돌아온다. 돌고 뜨면 틈을 건넌다.
    let mouth = [g(47.0, 62.0, 13.1), g(47.0, 66.0, 13.1), g(47.0, 70.0, 13.2)];
    let idle = |rise: f32| [g(46.0, 78.0, 14.0 + rise * 0.6), g(39.0, 84.0, 13.6 + rise), g(30.0, 82.0, 13.6 + rise), g(27.0, 70.0, 13.8 + rise), g(32.0, 58.5, 14.4 + rise * 0.8), g(40.0, 54.0, 14.6 + rise * 0.3), g(46.8, 52.5, 12.65)];
    let sunk = [g(48.4, 78.0, 14.4), g(55.0, 86.5, 12.2), g(55.4, 93.0, 10.4), g(49.6, 97.0, 9.4), g(42.0, 94.5, 9.4), g(33.0, 87.0, 11.4), g(29.0, 73.0, 13.4), g(32.5, 59.0, 14.8), g(40.0, 54.0, 14.6), g(46.8, 52.5, 12.65)];
    let out = [g(49.0, 78.0, 14.4), g(55.0, 86.0, 16.4), g(57.0, 95.0, 17.0), g(53.0, 104.0, 15.6), g(48.0, 111.0, 13.6), g(47.0, 117.5, 12.65)];
    let lines = [idle(0.0).to_vec(), sunk.to_vec(), idle(4.0).to_vec(), out.to_vec()].map(|l| [&mouth[..], &l].concat());
    l.current(Current { speed: 13.0, turn: Some(TURN_GAP), lift: Some(g(47.0, 66.5, y)), arrive: Some(LAND_GAP), ..Current::new(&[&lines[0], &lines[1], &lines[2], &lines[3]]) });
    l.switches.push(Switch { kind: SwitchKind::Vane, ..bell(TURN_GAP, g(52.0, 75.0, y + 1.75), Some(TURNED)) });
    beasts(l, 4);

    // 9 두 길: 저마다 상대의 문을 열고, 서쪽 끝의 문은 제 길의 장치가 연다. 그래서 어느 길로 나가든 두 장치가 다 켜져 있어야 한다. 허공 쪽은 돌풍으로, 벽 쪽은 회오리로 높은 턱에 올라서. 혼자면 한 길에서 켜고 돌아 나와 다른 길로 간다.
    let count = ((LANES[1] - LANES[0]) / 6.0).round();
    for n in 0..count as u32 {
        let at = [LANES[0] + (n as f32 + 0.5) * 6.0, 6.0];
        ring(l, [DIVIDE - 0.2, DIVIDE + 0.2], [y, y + 4.0], at, Look::Barrier);
        // 회오리를 타고 울타리나 문을 넘지 못한다.
        ring(l, [DIVIDE - 0.2, DIVIDE + 0.2], [y + 4.0, y + 20.0], at, Look::Unseen);
    }
    l.switches.push(Switch { kind: SwitchKind::Vane, ..bell(SOUTH_LANE, g(43.6, 152.6, y + 1.75), None) });
    let ([from, to], near, high) = SHELF;
    ring(l, [near, outer], [y, high], [(from + to) / 2.0, to - from], Look::Stage);
    plate(l, NORTH_LANE, g(51.4, (from + to) / 2.0, high), None);
    let [first, second] = [[inner, DIVIDE], [DIVIDE, outer]];
    for (a, group, lane) in [(139.6, SOUTH_LANE, second), (155.4, NORTH_LANE, first), (162.0, NORTH_LANE, second), (162.0, SOUTH_LANE, first)] {
        across(l, a, lane, [y + 4.0, y + 20.0], Look::Unseen);
        let block = across(l, a, lane, [y, y + 4.0], Look::Gate(group));
        slide(l, group, block, Vec3::NEG_Y * 4.2, true);
    }

    // 10 우물로 가는 종과 문
    let deck = |l: &mut Level, [west, east]: [f32; 2], y: f32, [from, to]: [f32; 2]| {
        l.wall(v(west, y - 0.7, from), v(east, y, to), Look::Prop);
    };
    deck(l, [84.0, 104.0], y, DEEP);
    l.wall(v(83.0, 11.3, north - 0.3), v(97.0, 23.3, north), Look::Unseen);
    l.wall(v(103.6, y, 0.5), v(104.0, y + 0.8, south), Look::Hedge);
    l.wall(v(103.6, y + 0.8, 0.5), v(104.0, y + 20.0, south), Look::Unseen);
    l.add_enemy(EnemyKind::Chaser, g(47.0, 172.0, y + 0.6), Vec3::Z);
    l.add_enemy(EnemyKind::Chaser, g(47.0, 44.0, y + 0.6), Vec3::Z);
    l.switches.push(bell(DOWN, v(91.5, 14.4, -6.8), None));

    // 윗단 1 다시 온 굴뚝
    l.wall(v(83.0, 11.3, north), v(83.8, 30.0, south), Look::Prop);
    l.wall(v(88.8, 15.0, north), v(89.4, 23.3, south), Look::Prop);
    l.rough(84.0, 1.0, [12.0, 24.0], DEEP);
    l.rough(88.6, -1.0, [15.0, 23.3], DEEP);
    l.lower(v(83.4, 20.0, 0.0), 24.8);

    // 두 길은 높은 데서 나란히 내려다보고, 나머지는 허공 쪽에서 단을 마주 본다.
    l.shot(v(100.0, 11.0, -48.0), v(124.0, 22.8, -9.5), inside(0.2, 12.0, 11.0, 60.0));
    l.shot(v(100.0, 11.0, DEEP_HALL), v(215.0, 22.8, -9.5), inside(0.32, 16.0, 6.5, 64.0));
    l.shot(v(151.0, 11.0, -40.0), v(215.0, 22.8, south), inside(0.32, 16.0, 6.5, 64.0));
}

/// 회랑의 윗단: 끊긴 자리 셋을 이어 탄다. 돌리고, 띄우고, 마지막은 둘을 함께. 그 끝에서 종 셋을 한 호흡에 울린다.
fn gallery_top(l: &mut Level) {
    let (v, g) = (Vec3::new, gallery);
    let [north, south] = DEEP;
    let y = RINGS[1].1;
    let deck = |l: &mut Level, [west, east]: [f32; 2], from: f32| {
        l.wall(v(west, y - 0.7, from), v(east, y, south), Look::Prop);
        if from == north {
            l.wall(v(west, y - 0.7, north), v(east, y + 0.6, north + 0.3), Look::Hedge);
        }
    };
    deck(l, [89.0, 100.0], -12.0);
    deck(l, [203.0, 221.6], -12.0);
    deck(l, [221.6, 240.0], north);
    // 단의 모퉁이마다 바깥이 닫혀 있다.
    for (low, high) in [(v(83.0, 23.3, north - 0.3), v(89.4, 60.0, north)), (v(85.4, 23.0, -12.6), v(89.4, 60.0, -12.0)), (v(88.6, 23.0, -12.6), v(89.0, 60.0, north)), (v(212.0, 23.0, -12.6), v(222.0, 60.0, -12.0)), (v(221.6, 23.0, -12.6), v(222.0, 60.0, north)), (v(221.6, 24.6, north - 0.3), v(240.0, 60.0, north))] {
        l.wall(low, high, Look::Unseen);
    }
    // 2 구르는 밀대
    for (x, phase) in [(98.0, 0.0), (216.0, 0.5)] {
        let (from, to) = (v(x, y + 0.9, -6.0), v(x, y + 0.9, 6.0));
        l.floor_mut().blades.push(Blade { from, to, period: 240, phase, radius: 1.1, lamp: None, frost: Default::default() });
    }
    // 3 돌리기: 그대로 두면 끊긴 자리에서 맴돌아 되돌아온다. 돌리면 무너진 옹벽 속으로 내리꽂혔다가 솟는다.
    let mouth = [g(54.9, 163.0, 25.1), g(54.9, 159.5, 25.1), g(55.0, 156.0, 25.1)];
    let dead = [g(54.88, 150.96, 25.8), g(53.61, 146.63, 26.2), g(54.29, 143.82, 26.4), g(56.43, 142.03, 26.4), g(59.31, 141.86, 26.4), g(61.44, 142.93, 26.4), g(62.79, 144.81, 26.4), g(63.12, 146.87, 26.3), g(62.28, 151.28, 26.1), g(62.7, 157.0, 25.4), g(62.4, 162.0, 24.65)];
    let across = [g(55.6, 151.0, 26.6), g(57.2, 145.2, 24.4), g(58.5, 140.0, 21.5), g(59.6, 134.0, 23.6), g(61.0, 129.0, 25.6), g(61.3, 122.5, 24.65)];
    l.current(Current { speed: 13.0, turn: Some(TURN_FIRST), arrive: Some(LAND_FIRST), ..Current::new(&[&[&mouth[..], &dead].concat(), &[&mouth[..], &across].concat()]) });
    l.switches.push(Switch { kind: SwitchKind::Vane, ..bell(TURN_FIRST, g(59.6, 151.4, y + 1.75), Some(TURNED)) });
    // 4 띄우기: 그대로 두면 홀로 남은 탑을 감아 되돌아오고, 띄우면 탑을 넘는다.
    let mouth = [g(56.6, 127.0, 25.1), g(56.0, 123.0, 25.1), g(54.2, 119.2, 25.1)];
    let low = [g(49.0, 114.0, 24.7), g(39.5, 112.0, 22.6), g(31.0, 105.0, 21.4), g(32.0, 94.0, 21.4), g(42.0, 90.0, 22.6), g(52.0, 94.5, 24.6), g(58.0, 103.0, 26.0), g(60.0, 113.5, 24.65)];
    let high = [g(49.0, 113.0, 26.4), g(41.0, 106.0, 29.4), g(37.0, 96.0, 31.0), g(40.0, 86.0, 30.0), g(50.0, 80.5, 27.4), g(60.5, 76.0, 24.65)];
    l.current(Current { speed: 13.0, lift: Some(g(55.2, 121.0, y)), arrive: Some(LAND_SECOND), ..Current::new(&[&[&mouth[..], &low].concat(), &[&mouth[..], &high].concat()]) });
    let (at, wide) = lone_tower();
    l.wall(v(at.x - wide, -30.0, at.z - wide), v(at.x + wide, at.y, at.z + wide), Look::Stage);
    // 꼭대기에서는 다시 오를 길이 없다. 그물은 바로 밑에 디딜 데가 있으면 받지 않으므로, 가시가 받아 돌려보낸다.
    l.bramble([at.x - wide, at.x + wide], [at.z - wide, at.z + wide], at.y);
    // 5 함께: 허공의 한가운데를 크게 돌아 동쪽 끝의 단에 내린다.
    let mouth = [g(57.4, 70.0, 25.1), g(57.0, 66.8, 25.1), g(55.5, 63.6, 25.2)];
    let idle = |rise: f32| [g(48.0, 58.0, 25.6 + rise * 0.6), g(39.0, 57.0, 25.6 + rise), g(31.5, 65.0, 25.6 + rise), g(33.0, 78.0, 25.6 + rise), g(42.0, 84.5, 25.8 + rise * 0.8), g(52.0, 82.0, 26.4 + rise * 0.2), g(59.6, 76.5, 24.65)];
    let sunk = [g(48.0, 57.0, 23.8), g(38.0, 50.0, 20.6), g(28.0, 53.0, 18.6), g(24.0, 72.0, 18.8), g(32.0, 86.0, 21.4), g(43.0, 87.0, 24.6), g(53.0, 82.5, 26.6), g(59.6, 76.5, 24.65)];
    let out = [g(48.0, 57.5, 26.4), v(168.0, 28.8, -33.0), v(166.0, 30.5, -18.0), v(171.5, 30.8, -5.0), v(182.0, 30.0, 1.0), v(193.0, 28.0, 1.6), v(202.0, 25.9, 0.0), v(210.0, 24.65, -1.5)];
    let lines = [idle(0.0).to_vec(), sunk.to_vec(), idle(4.0).to_vec(), out.to_vec()].map(|l| [&mouth[..], &l].concat());
    l.current(Current { speed: 14.0, turn: Some(TURN_LAST), lift: Some(g(56.1, 64.6, y)), arrive: Some(LAND_LAST), ..Current::new(&[&lines[0], &lines[1], &lines[2], &lines[3]]) });
    l.switches.push(Switch { kind: SwitchKind::Vane, ..bell(TURN_LAST, g(62.9, 71.5, y + 1.75), Some(TURNED)) });
    beasts(l, l.floor.as_ref().map_or(0, |f| f.currents.len()) - 3);

    // 6 한 호흡에 셋: 한 사람이 울타리 뒤의 물받이를 채우는 동안 한 사람은 회오리에 떠서 난간 너머의 종 둘을 친다.
    door(l, CHIME_WALL + 0.4, 24.0, [32.0; 2], (CHIMES, true));
    l.wall(v(226.0, 24.0, 4.0), v(226.4, 28.0, south), Look::Hedge);
    l.wall(v(CHIME_WALL - 0.6, 32.0, north), v(CHIME_WALL + 1.4, 60.0, south), Look::Unseen);
    let [edge, rail] = PARAPET;
    l.wall(v(edge, rail - 1.6, -5.0), v(CHIME_WALL, rail - 1.2, 5.0), Look::Prop);
    l.wall(v(edge, rail - 1.2, -5.0), v(edge + 0.3, rail, 5.0), Look::Prop);
    for z in [-5.0, 4.7] {
        l.wall(v(edge + 0.3, rail - 1.2, z), v(CHIME_WALL, rail, z + 0.3), Look::Prop);
    }
    for z in [-2.0, 2.0] {
        l.switches.push(bell(CHIMES, v(229.9, rail, z), Some(180)));
    }
    // 혼자면 먼저 채우고 종으로 간다.
    l.switches.push(Switch { kind: SwitchKind::Basin, ..bell(CHIMES, v(228.2, 25.0, 6.2), Some(720)) });
    // 7 돌아보기
    l.switches.push(bell(LOOK_BACK, v(237.5, 26.0, -4.5), None));
    l.add_fruit(g(57.0, 111.6, y + 0.8), true);

    // 마지막 바람길은 허공의 가운데를 미끄러지는 눈이 좇는다.
    l.shot(v(160.0, 23.0, -47.0), v(202.0, 45.0, south), View::rail([v(176.0, 0.0, -48.0), v(200.0, 0.0, 0.0)], [v(158.0, 36.0, -18.0), v(181.0, 35.0, 17.0)], [v(174.0, 26.0, -46.0), v(201.0, 25.0, -8.0)]));
    l.shot(v(86.0, 23.0, DEEP_HALL), v(202.0, 45.0, -9.0), inside(-0.32, 16.0, 6.5, 64.0));
    // 갱에서는 깊이를 맞춰 준다. 위로 나와 단에 내려설 때까지 옆에서 본다.
    for (low, high) in [(v(83.0, 11.0, north), v(88.8, 23.0, south)), (v(83.0, 23.0, north), v(91.0, 32.0, south))] {
        l.zone(low, high, View::side(Vec3::NEG_Z, Vec3::ZERO));
    }
    // 굴뚝 벽 밑을 지나기 전에 미리 돌아서야 화면이 벽 뒤에 갇히지 않는다.
    l.zone(v(88.8, 11.0, north), v(95.0, 23.0, south), View::follow(Vec3::NEG_Z));
    // 굴뚝에서 나오면 북쪽으로 굽은 회랑의 윗단이 앞에 펼쳐진다.
    l.shot(v(91.0, 23.0, -13.0), v(104.0, 45.0, south), over(v(0.25, 0.0, -1.0), 14.0, 6.5, 62.0));
    // 돌아보기는 종 벽 너머로 지나온 정원을 내려다본다.
    l.zone(v(CHIME_WALL + 1.5, 23.0, north), v(240.0, 60.0, south), View::far(Vec3::NEG_X, 20.0, 22.0, -2.0));
    for (y, dir) in [(23.0, Vec3::X), (11.0, Vec3::NEG_X), (-20.0, Vec3::X)] {
        l.zone(v(-1.0, y, DEEP_HALL), v(241.0, 60.0, south), View::behind(dir));
    }
}

/// `from`번부터의 물길마다 그 뒤에서 석수가 입을 벌리고 있다.
pub(crate) fn beasts(l: &mut Level, from: usize) {
    for n in from..l.floor_mut().currents.len() {
        let (at, turn) = maw(&l.floor_mut().currents[n]);
        l.blocks.push(Block { center: at + turn * Vec3::new(0.0, 0.0, -1.6), half: Vec3::new(1.4, 1.1, 1.2), rot: turn, look: Look::Stage });
    }
}

/// 회랑의 축에서 `r`만큼, 각 `a`(도)로 떨어진 높이 `y`의 자리.
pub fn gallery(r: f32, a: f32, y: f32) -> Vec3 {
    round(r, a, y) - BOWL_AXIS + GALLERY_AXIS
}

/// 회랑의 축에서 본 각(도). 동쪽 끝에서 0, 서쪽 끝에서 180이고 남쪽으로 넘어가면 더 커진다.
fn angle(p: Vec3) -> f32 {
    let to = p - GALLERY_AXIS;
    let a = (-to.z).atan2(to.x).to_degrees();
    if a < -90.0 { a + 360.0 } else { a }
}

/// 회랑의 축을 둘러싼 토막.
fn ring(l: &mut Level, deep: [f32; 2], high: [f32; 2], at: [f32; 2], look: Look) -> usize {
    let n = wedge(l, deep, high, at, look);
    l.blocks[n].center += GALLERY_AXIS - BOWL_AXIS;
    n
}

/// 극장의 축에서 `r`만큼, 각 `a`(도)로 떨어진 높이 `y`의 자리.
pub fn round(r: f32, a: f32, y: f32) -> Vec3 {
    let (sin, cos) = a.to_radians().sin_cos();
    BOWL_AXIS + Vec3::new(r * cos, y, -r * sin)
}

/// 바람길을 뿜는 석수의 입과, +z를 물길 쪽으로 돌리는 각도.
pub fn maw(c: &Current) -> (Vec3, Quat) {
    let way = c.way(0, 0.0).with_y(0.0).normalize();
    (c.at(0, 0.0) - way * 0.5, Quat::from_rotation_y(way.x.atan2(way.z)))
}

/// 각 `at`을 가운데로 `wide`도를 채우는, 축을 둘러싼 토막. 이웃과 바깥쪽 모서리가 맞닿는다.
fn wedge(l: &mut Level, [inner, outer]: [f32; 2], [low, high]: [f32; 2], [at, wide]: [f32; 2], look: Look) -> usize {
    let half = Vec3::new((outer - inner) / 2.0, (high - low) / 2.0, outer * (wide / 2.0).to_radians().tan());
    l.blocks.push(Block { center: round((inner + outer) / 2.0, at, (low + high) / 2.0), half, rot: Quat::from_rotation_y(at.to_radians()), look });
    l.blocks.len() - 1
}

/// 각 `from`에서 `to`까지를 `WEDGE`에 가까운 토막들로 나눈 가운데와 너비.
pub fn wedges([from, to]: [f32; 2]) -> impl Iterator<Item = [f32; 2]> {
    let count = ((to - from) / WEDGE).round().max(1.0);
    (0..count as usize).map(move |n| [from + (to - from) * (n as f32 + 0.5) / count, (to - from) / count])
}

/// 1번 방의 앞 82m. 바람길 넷이 끊긴 단들을 잇는다: 실려 가기, 돌리기, 띄우기, 둘을 함께.
fn theatre(l: &mut Level) {
    let v = Vec3::new;
    for (deep, top, span) in TIERS {
        for at in wedges(span) {
            wedge(l, deep, [top - 1.2, top], at, Look::Stage);
        }
    }
    for at in wedges(SEATS) {
        for (n, [inner, top]) in ROWS.into_iter().enumerate() {
            let outer = ROWS.get(n + 1).map_or(32.0, |r| r[0]);
            wedge(l, [inner, outer], [-1.2, top], at, if n + 1 < ROWS.len() { Look::Stage } else { Look::Unseen });
        }
    }
    let (top, wide) = STUMP;
    l.wall(v(top.x - wide.x, -14.0, top.z - wide.y), v(top.x + wide.x, top.y, top.z + wide.y), Look::Stage);

    // 나가는 문. 틈이 아니라 이 문이 길을 막으므로, 바람길에 실려 와야만 지난다.
    let (a, b, [_, south]) = (EXIT - 0.4, EXIT + 0.4, DEEP);
    for (z, y, look) in [([HALL, -4.0], [0.0, 11.3], Look::Stage), ([4.0, south], [0.0, 11.3], Look::Stage), ([-4.0, 4.0], [7.0, 11.3], Look::Stage), ([HALL, south], [11.3, 60.0], Look::Unseen)] {
        l.wall(v(a, y[0], z[0]), v(b, y[1], z[1]), look);
    }
    let gate = l.wall(v(a, 0.0, -4.0), v(b, 7.0, 4.0), Look::Gate(DELIVERED));
    slide(l, DELIVERED, gate, Vec3::NEG_Y * 7.1, true);
    // 끊긴 A단의 토막들이 어둠에서 떠올라 이어진다. 걸어서 처음으로 돌아가는 길이다.
    for at in wedges([TIERS[1].2[1], TIERS[0].2[0]]) {
        let piece = wedge(l, TIERS[0].0, [-31.2, -30.0], at, Look::Stage);
        slide(l, DELIVERED, piece, Vec3::Y * 30.0, true);
    }

    let p = round;
    // 1 실려 가기: A 서쪽에서 가운데로 내리꽂혔다가 A 동쪽으로 솟는다. 구슬을 얻기 전에는 잠들어 있어, 바람 없이 건너가 갇히지 않는다.
    l.current(Current { speed: 13.0, wakes: Some(WIND), ..Current::new(&[&[v(17.4, 1.1, -6.6), v(17.4, 1.1, -4.0), v(18.3, 1.1, -1.4), v(20.6, 1.1, 0.7), v(25.5, 1.3, 2.0), v(34.0, -0.9, 3.6), v(44.0, -1.8, 3.4), v(54.0, -0.3, 2.2), v(61.0, 1.6, 1.5), v(68.0, 0.65, 1.0)]]) });
    // 2 돌리기: 그대로 두면 빈 벽감에 부딪혀 되돌아온다. 돌리면 극장을 크게 돌아 B로 간다. 바람개비는 내려선 자리와 물길의 입 사이에 있어, 물길에 다가가기 전에 먼저 만난다.
    let mouth = [p(26.2, 38.0, 1.1), p(26.2, 44.0, 1.1), p(25.7, 50.0, 1.2)];
    let dead = [p(25.2, 62.0, 1.8), p(25.2, 71.0, 2.0), p(24.0, 81.0, 1.0), p(20.4, 89.0, -1.4), p(15.4, 90.0, -2.4), p(11.0, 74.0, -2.0), p(11.0, 46.0, -0.4), v(57.6, 1.0, -2.6), v(63.0, 1.6, -3.4), v(68.2, 0.65, -3.0)];
    let across = [p(23.4, 57.5, 2.2), p(18.6, 62.5, 3.4), v(48.0, 4.6, -4.6), v(42.6, 5.5, 1.2), v(36.0, 6.0, 4.6), v(29.4, 6.0, 2.6), v(25.4, 5.9, -2.8), v(26.8, 5.6, -8.4), v(31.2, 5.3, -11.9), p(18.8, 113.0, 4.95), p(18.4, 104.0, 4.65)];
    l.current(Current { speed: 13.0, turn: Some(TURN_B), arrive: Some(LAND_B), ..Current::new(&[&[&mouth[..], &dead].concat(), &[&mouth[..], &across].concat()]) });
    l.switches.push(Switch { kind: SwitchKind::Vane, ..bell(TURN_B, p(27.4, 22.0, 1.75), Some(TURNED)) });
    // 3 띄우기: 그대로 두면 C단의 6m 밑을 지나 되돌아온다.
    let mouth = [p(20.6, 100.0, 5.1), p(20.6, 95.0, 5.1), p(20.6, 88.0, 5.2)];
    let under = [p(20.2, 78.0, 5.0), p(18.5, 68.0, 4.8), p(15.8, 51.0, 4.6), p(14.0, 29.0, 4.6), v(54.8, 4.6, 3.3), v(50.6, 4.6, 4.8), v(46.0, 4.6, 3.2), v(41.8, 4.8, -0.4), v(38.6, 5.4, -4.8), v(37.0, 4.65, -10.8)];
    let over = [p(20.4, 80.0, 6.6), p(19.4, 70.0, 9.0), p(17.0, 61.0, 11.0), p(14.0, 53.0, 11.5), p(11.6, 41.0, 10.65)];
    l.current(Current { lift: Some(p(20.6, 92.0, 4.0)), arrive: Some(LAND_C), ..Current::new(&[&[&mouth[..], &under].concat(), &[&mouth[..], &over].concat()]) });
    // 4 함께: 돌리기만 하면 무너진 벽을 들이받고, 띄우기만 하면 제자리를 돈다. 둘을 함께 걸면 벽을 넘어 극장을 한 바퀴 돈다.
    let mouth = [v(57.4, 11.1, 2.9), v(54.9, 11.1, 2.6), v(52.4, 11.2, 2.2)];
    let idle = |rise: f32| [v(47.2, 11.4 + rise * 0.6, 1.2), v(43.4, 11.6 + rise, 0.0), v(41.0, 11.6 + rise, -2.9), v(40.8, 11.6 + rise, -6.6), v(43.2, 11.6 + rise, -9.6), v(47.0, 11.5 + rise * 0.6, -10.2), v(51.0, 11.3, -7.2), v(52.6, 10.65, -2.4)];
    let back = [v(46.6, 9.8, 2.2), v(41.6, 8.2, 1.2), v(38.2, 7.2, -1.2), v(37.2, 6.9, -5.0), v(39.6, 8.0, -8.8), v(44.0, 10.0, -9.8), v(48.4, 11.4, -8.2), v(51.4, 11.2, -5.2), v(52.6, 10.65, -2.4)];
    let out = [v(46.0, 13.0, 2.0), v(38.6, 15.2, 0.8), v(32.0, 16.5, -1.0), v(26.4, 16.7, -5.4), v(25.8, 16.4, -12.0), v(30.6, 15.6, -17.6), v(38.4, 14.6, -20.2), v(47.0, 13.2, -20.6), v(56.0, 11.2, -17.6), v(63.8, 8.0, -11.6), v(69.6, 4.0, -5.4), v(73.4, 1.7, -2.4), v(77.4, 0.65, -1.2)];
    let lines = [idle(0.0).to_vec(), back.to_vec(), idle(4.0).to_vec(), out.to_vec()].map(|l| [&mouth[..], &l].concat());
    l.current(Current { speed: 13.0, turn: Some(TURN_OUT), lift: Some(v(54.9, 10.0, 2.6)), arrive: Some(DELIVERED), ..Current::new(&[&lines[0], &lines[1], &lines[2], &lines[3]]) });
    l.switches.push(Switch { kind: SwitchKind::Vane, ..bell(TURN_OUT, v(53.6, 11.75, -5.3), Some(TURNED)) });

    beasts(l, 0);

    // 화면: 단마다 허공 너머를 멀찍이 보고, 마지막 바람길은 극장 안쪽을 미끄러지는 눈이 좇는다.
    let far = |dir: Vec3, back: f32, up: f32, lens: f32| View::Chase { way: Way::Line(dir.normalize()), shot: Shot { back, up, ahead: 3.0, aim: 1.2, lens, solid: false } };
    let rail = View::rail([v(24.0, 0.0, -8.0), v(72.0, 0.0, -4.0)], [v(37.0, 19.5, 8.0), v(71.0, 18.5, 10.0)], [v(29.0, 14.0, -12.0), v(72.0, 3.5, -7.0)]);
    l.shot(v(20.0, 12.4, HALL), v(60.0, 30.0, south), rail);
    l.shot(v(55.0, 3.0, HALL), v(72.5, 30.0, -4.6), rail);
    l.shot(v(46.0, 9.3, -11.0), v(63.0, 16.0, south), far(v(-0.2, 0.0, -1.0), 15.0, 6.5, 62.0));
    l.shot(v(13.0, -12.0, -16.0), v(27.0, 3.8, south), far(v(1.0, 0.0, -0.12), 14.0, 5.0, 60.0));
    // C단의 밑을 지나는 동안에는 눈을 그 밑으로 낮춘다.
    l.shot(v(43.0, -4.0, HALL), v(56.0, 3.4, -9.0), far(v(0.35, 0.0, -1.0), 14.0, 2.0, 62.0));
    l.shot(v(56.0, -12.0, HALL), v(72.5, 3.0, south), far(v(-0.2, 0.0, -1.0), 15.0, 6.5, 60.0));
    // B단의 착지 자리에서는 무너진 벽이 눈앞을 막지 않게 동쪽으로 비켜 본다.
    l.shot(v(36.5, 3.0, -17.0), v(40.0, 9.0, -9.0), far(v(-0.08, 0.0, -1.0), 16.5, 6.0, 64.0));
    l.shot(v(20.0, -12.0, HALL), v(72.0, 12.4, south), far(v(0.22, 0.0, -1.0), 16.5, 6.0, 64.0));
    // 열리는 문을 내린 사람의 뒤에서 비춘다. 곧장 문으로 달려가도 문 너머까지 화면에 남는다.
    l.beat(DELIVERED, 90, View::glide([v(65.0, 10.0, 5.0), v(68.0, 8.0, 2.0)], [v(82.0, 1.8, -1.0), v(86.0, 1.4, -0.6)]));

    // 떨어지면 마지막으로 선 단으로 돌아간다. A단에서는 아래 그물이, B와 C단에서는 위 그물이 받는다.
    for top in [-4.0, 2.0] {
        l.net(APRON, [HALL, south], top);
    }
}

/// 2번 방: 마른 우물. 48m를 떨어져서 옆에서 보며 다시 오른다.
fn well(l: &mut Level) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(WELL + x, y, z);
    let [north, south] = NARROW;
    let wall = |l: &mut Level, [west, east]: [f32; 2], [low, high]: [f32; 2]| l.wall(v(west, low, north), v(east, high, south), Look::Prop);
    let deck = |l: &mut Level, [west, east]: [f32; 2], y: f32, look: Look| {
        l.slab(v((west + east) / 2.0, y, 0.0), Vec2::new(east - west, 10.0), look);
    };
    let rough = |l: &mut Level, x: f32, out: f32, high: [f32; 2]| l.rough(WELL + x, out, high, NARROW);
    l.ground([SPANS[1][0], HOLE[0]], NARROW);
    l.ground([HOLE[1], SPANS[1][1]], NARROW);
    l.fence(SPANS[1], NARROW, [HEDGE, HEDGE, 52.0, HEDGE]);
    // 북쪽은 바위를 깎은 굴 벽이다. 울타리는 서, 동, 북, 남의 차례로 막는 벽과 그 위의 보이지 않는 벽을 짝지어 넣는다.
    let north_wall = l.blocks.len() - 4;
    l.blocks[north_wall].look = Look::Stage;
    // 거친 면이 벽보다 조금 앞에 오게 벽은 안쪽으로 물린다.
    l.wall(v(0.0, 0.0, north), v(3.8, 48.0, south), Look::Stage);
    l.wall(v(84.2, 0.0, north), v(88.0, 52.0, south), Look::Stage);
    for (span, y) in WELL_SHELVES {
        deck(l, span, y, Look::Stage);
    }

    // 1 긴 추락: 구슬이 터지기 전에는 가운데 갱에서 옆 단으로 나갈 수 없다.
    for (x, high) in [(27.8, [12.0, 23.3]), (27.8, [24.0, 35.3]), (36.2, [12.0, 23.3]), (36.2, [24.0, 35.3])] {
        let block = l.wall(v(x - 0.2, high[0], north), v(x + 0.2, high[1], south), Look::Gate(ORB));
        slide(l, ORB, block, Vec3::NEG_Z * BEHIND, true);
    }
    // 우물의 목은 기울어, 뛰어든 사람은 바위를 타고 미끄러지다 넓은 굴로 떨어진다. 밑동의 두 문이 열리면 단이 이어지고 바람길이 이 목으로 솟는다.
    let (feet, foot, lean) = NECK;
    let turn = Quat::from_rotation_z(-lean);
    let mut leaning = |x: f32, side: f32, [low, high]: [f32; 2], thick: f32, look: Look| {
        let [low, high] = [low, high].map(|y| (y - foot) / lean.cos());
        let center = v(x, foot, 0.0) + turn * Vec3::new(side * thick / 2.0, (low + high) / 2.0, 0.0);
        l.blocks.push(Block { center, half: Vec3::new(thick / 2.0, (high - low) / 2.0, south), rot: turn, look });
        l.blocks.len() - 1
    };
    let [west, east] = feet;
    let gates = [leaning(west, -1.0, [foot + 0.2, NECK_GATE], 0.4, Look::Gate(ORB)), leaning(east, 1.0, [foot + 0.2, NECK_GATE], 0.4, Look::Gate(ORB))];
    leaning(west, -1.0, [NECK_GATE, 47.2], 1.5, Look::Stage);
    leaning(east, 1.0, [NECK_GATE, 52.0], 1.5, Look::Stage);
    gates.into_iter().for_each(|block| slide(l, ORB, block, Vec3::NEG_Z * BEHIND, true));
    // 2 구슬 둘. 벽차기와 물을 다 배워야 옆 단이 열린다.
    l.switch(SwitchKind::Orb(Skill::WallKick), ORB, v(32.0, 1.4, 0.0));
    l.switch(SwitchKind::Orb(Skill::Water), ORB, v(38.0, 1.4, 0.0));
    for top in [9.5, 18.5, 32.5] {
        l.net([WELL + 28.0, WELL + 36.0], NARROW, top);
        l.floor_mut().nets.last_mut().expect("방금 넣었다").group = Some(ORB);
    }

    // 2-1 얼음 길: 물받이가 차면 구덩이에 물이 고이고, 얼려야 딛는다. 공을 타고 올 때도 얼려야 한다.
    l.net(HOLE, NARROW, -2.0);
    l.pool(v(53.0, 0.0, 0.0), Vec2::new(HOLE[1] - HOLE[0], 10.0), 1.6, Some(PIT));
    l.switches.push(Switch { kind: SwitchKind::Basin, ..bell(PIT, v(42.0, 1.0, -1.8), None) });

    // 3 마른 수차: 공이 끼면 그 위로 들려 멈춘다.
    l.add_nest(EnemyKind::Chaser, v(70.0, 0.6, 0.0), Vec3::X);
    l.switch(SwitchKind::Wedge, WHEEL, v(13.2, 0.0, 0.0));
    let wheel = l.wall(v(9.4, 0.0, north), v(12.4, 3.0, south), Look::Wheel(WHEEL));
    slide(l, WHEEL, wheel, Vec3::Y * 2.6, true);
    // 수차가 멈추면 구덩이가 덮인다. 얼릴 사람이 먼저 올라가 버려도 건너편에 남은 사람이 돌아온다.
    let cover = l.slab(v(53.0, 0.02, -BEHIND), Vec2::new(HOLE[1] - HOLE[0], 10.0), Look::Prop);
    slide(l, WHEEL, cover, Vec3::Z * BEHIND, true);
    // 4 첫 갱
    wall(l, [8.8, 9.4], [3.0, 11.3]);
    rough(l, 4.0, 1.0, [0.0, 12.0]);
    rough(l, 8.6, -1.0, [3.0, 11.3]);
    l.slab(v(4.5, 6.0, 0.0), Vec2::new(1.0, 3.0), Look::Prop);
    // 5 떠서 뿌리는 물: 둑 위의 물받이는 테에 가려 회오리에 떠야 닿는다. 차면 둑 위의 문이 내려가고 디딤판이 솟는다.
    wall(l, [16.0, 19.0], [12.0, 16.0]);
    wall(l, [16.0, 16.3], [16.0, 17.0]);
    l.switches.push(Switch { kind: SwitchKind::Basin, ..bell(DAM, v(17.3, 17.0, 0.0), None) });
    let gate = l.wall(v(18.4, 16.0, north), v(19.0, 19.4, south), Look::Gate(DAM));
    slide(l, DAM, gate, Vec3::NEG_Y * 3.6, true);
    wall(l, [18.4, 19.0], [19.4, 23.3]);
    let step = l.slab(v(14.9, 11.95, 0.0), Vec2::new(2.2, 10.0), Look::Prop);
    slide(l, DAM, step, Vec3::Y * 2.05, true);
    // 7 벽 하나
    wall(l, [44.2, 48.0], [12.0, 18.0]);
    rough(l, 44.0, -1.0, [12.0, 18.0]);
    // 8 돌 떨어지는 갱
    wall(l, [78.6, 79.2], [15.0, 23.3]);
    rough(l, 79.4, 1.0, [15.0, 23.3]);
    rough(l, 84.0, -1.0, [12.0, 24.0]);
    // 돌이 닿지 않는 쪽의 쉴 턱. 예고를 보고 여기서 기다린다.
    l.slab(v(83.5, 18.0, 0.0), Vec2::new(1.0, 3.0), Look::Prop);
    let mut drop = |x: f32, [top, floor]: [f32; 2], late, lamp, when| {
        l.floor_mut().drops.push(Drop { top: v(x, top, 0.0), floor, period: 240, late, lamp, when, on: false, frost: Default::default() });
    };
    drop(80.2, [23.6, 12.0], 0, false, None);
    // 14 끝에 달린 종: 갈 때는 돌이, 올 때는 등불이 떨어진다.
    for (n, x) in [50.0, 60.0, 70.0].into_iter().enumerate() {
        drop(x, [46.0, 36.0], n as u32 * 80, false, Some((UP, false)));
        drop(x - 5.0, [46.0, 36.0], 160 - n as u32 * 80, true, Some((UP, true)));
    }
    // 9 밀대 복도
    for (from, to, phase) in [(46.0, 56.0, 0.0), (62.0, 72.0, 0.5)] {
        l.floor_mut().blades.push(Blade { from: v(from, 24.9, 0.0), to: v(to, 24.9, 0.0), period: 240, phase, radius: 0.9, lamp: None, frost: Default::default() });
    }
    // 두 톱니 사이는 쉴 자리로 비우고, 가시형은 톱니를 다 지난 곳에서 짧게 오간다.
    l.add_nest(EnemyKind::Spiky, v(41.5, 24.6, 0.0), Vec3::X * 0.5);
    // 10 두레박: 서쪽 단의 턱이 높아 8m를 그냥 건너뛸 수는 없다.
    l.mover(v(32.0, 20.5, 0.0), v(32.0, 26.5, 0.0), Vec2::splat(4.0), 5.0, 0.0);
    l.floor_mut().movers.last_mut().expect("방금 넣었다").group = Some(ORB);
    wall(l, [27.0, 28.0], [24.0, 26.8]);
    // 11 창 너머의 물받이: 한 사람이 발판을 밟는 동안 한 사람이 문 위의 창으로 물을 뿜는다.
    let gate = l.wall(v(11.6, 24.0, north), v(12.4, 26.6, south), Look::Gate(WINDOW));
    slide(l, WINDOW, gate, Vec3::NEG_Y * 2.8, true);
    l.wall(v(11.8, 26.6, north), v(12.2, 29.6, south), Look::Barrier);
    wall(l, [11.6, 12.4], [29.6, 35.3]);
    l.slab(v(10.4, 27.4, 0.0), Vec2::new(2.0, 2.4), Look::Prop);
    l.switches.push(Switch { kind: SwitchKind::Basin, ..bell(WINDOW, v(10.4, 28.4, 0.0), Some(5)) });
    // 발판에서는 물줄기가 닿지 않는다. 혼자면 발판이 4초 동안 눌려 있어, 밟고 달려가 채운다.
    let far = v(25.8, 24.0, 0.0);
    plate(l, WINDOW, far, Some(1));
    let n = l.switches.len() - 1;
    l.floor_mut().swaps.push(Swap::Hold(n, Some(240)));
    stubs(l, far);
    // 12 톱니 갱
    wall(l, [8.8, 9.4], [27.0, 35.3]);
    rough(l, 4.0, 1.0, [24.0, 36.0]);
    rough(l, 8.6, -1.0, [27.0, 35.3]);
    l.floor_mut().blades.push(Blade { from: v(4.8, 30.0, 0.0), to: v(7.8, 30.0, 0.0), period: 180, phase: 0.0, radius: 0.7, lamp: None, frost: Default::default() });
    // 13 흔들리는 등불
    l.floor_mut().blades.push(Blade { from: v(30.0, 37.0, 0.0), to: v(34.0, 37.0, 0.0), period: 210, phase: 0.0, radius: 0.8, lamp: Some(Lamp { from: ORB, until: UP, lit: false }), frost: Default::default() });
    l.switches.push(bell(UP, v(82.5, 38.0, 0.0), None));
    // 15 우물 밖으로: 종이 울리면 가운데가 이어지고 서쪽 단의 석수가 깨어난다. 회오리로 물길을 띄우고 바람개비로 되감아야 우물 밖으로 나간다.
    let first = l.blocks.len();
    deck(l, [28.0, 36.0], 36.0, Look::Prop);
    l.blocks[first].center.z -= BEHIND;
    slide(l, UP, first, Vec3::Z * BEHIND, true);
    let mouth = [v(14.5, 37.1, -2.0), v(18.0, 37.1, -2.0), v(21.5, 37.3, -2.0)];
    // 그대로 두면 건너편 단에, 되감기만 하면 떠난 단에, 띄우기만 하면 등불 사이에 내린다.
    let flat = [v(26.0, 38.2, -1.6), v(31.0, 39.0, -0.8), v(36.0, 38.4, -0.2), v(41.0, 36.65, 0.0)];
    let back = [v(26.5, 39.6, -2.4), v(27.8, 42.3, -1.5), v(27.0, 44.6, 0.3), v(24.0, 45.4, 2.2), v(17.5, 41.9, 2.6), v(15.5, 38.8, 2.3), v(13.2, 36.6, 3.2)];
    let over_gap = [v(26.0, 38.6, -1.8), v(31.5, 39.6, -1.2), v(38.0, 39.6, -0.6), v(44.0, 39.6, 0.0), v(47.5, 38.6, 0.0), v(50.5, 36.65, 0.0)];
    let out = [v(26.4, 37.7, -2.0), v(31.6, 39.6, -1.8), v(34.9, 43.4, -1.4), v(37.4, 48.2, -1.0), v(37.0, 52.4, -0.6), v(33.4, 55.0, -0.2), v(28.6, 54.6, 0.0), v(23.6, 52.0, 0.0), v(19.0, 48.65, 0.0)];
    let lines = [&flat[..], &back, &over_gap, &out].map(|l| [&mouth[..], l].concat());
    l.current(Current { speed: 12.0, wakes: Some(UP), turn: Some(TURN_WELL), lift: Some(v(20.0, 36.0, -2.0)), arrive: Some(LAND_WELL), ..Current::new(&[&lines[0], &lines[1], &lines[2], &lines[3]]) });
    l.switches.push(Switch { kind: SwitchKind::Vane, ..bell(TURN_WELL, v(24.4, 37.75, -4.2), Some(TURNED)) });
    beasts(l, l.floor.as_ref().map_or(0, |f| f.currents.len()) - 1);

    let floor = l.floor_mut();
    floor.coins.extend([(32.0, 40.0), (32.0, 30.0), (32.0, 20.0), (6.3, 6.0), (81.6, 18.0), (6.3, 30.0), (60.0, 37.0), (61.6, 37.0)].map(|(x, y)| v(x, y, 0.0)));
    // 첫 이정표는 구슬과 떨어뜨려 두 알림이 겹치지 않게 한다.
    floor.camps.extend([(38.0, 0.0), (23.0, 12.0), (40.0, 12.0), (74.0, 24.0), (22.0, 24.0), (12.0, 36.0), (40.0, 36.0), (22.0, 48.0)].map(|(x, y)| v(x, y, 2.0)));
    for (at, big) in [(v(24.0, 0.8, 0.0), false), (v(56.0, 12.8, 0.0), false), (v(18.0, 24.8, 0.0), true), (v(44.0, 36.8, 0.0), false)] {
        l.add_fruit(at, big);
    }
    // 들어서면 굴을 내려다보고, 아무것도 없는 가운데 단은 등 뒤에서 달린다. 나머지는 우물의 단면이고, 장치도 모두 한 면에서 움직인다.
    l.zone(v(-1.0, 46.0, north), v(31.0, 60.0, south), View::Chase { way: Way::Line(Vec3::NEG_Z), shot: Shot { up: 14.0, ..FOLLOW } });
    l.zone(v(50.0, 11.5, north), v(67.0, 22.0, south), View::behind(Vec3::X));
    // 석수의 단에서는 단면을 벗어나 물길의 앞뒤를 오간다. 물길이 우물을 감아 오르는 동안에도 한눈에 담는다.
    l.shot(v(8.7, 35.4, north), v(42.0, 60.0, south), over(Vec3::NEG_Z, 17.0, 5.0, 62.0));
    l.zone(v(-1.0, -20.0, north), v(89.0, 60.0, south), View::side(Vec3::NEG_Z, Vec3::ZERO));
    // 구슬이 다 터지면 물러서며 우물의 단면이 드러난다. 두 사람은 바닥에 그대로 보인다.
    l.beat(ORB, 90, View::glide([v(36.0, 5.0, 13.0), v(39.0, 13.0, 27.0)], [v(35.0, 1.6, 0.0), v(37.0, 9.0, 0.0)]));
    // 첫눈에 기운 목을 타고 내려가며 물러나, 뛰어들 길과 그 밑의 넓은 굴을 차례로 보인다.
    l.floor_mut().reveals.push((1, View::glide([v(30.0, 53.0, 17.0), v(44.0, 27.0, 62.0)], [v(38.0, 46.0, 0.0), v(43.0, 25.0, 0.0)])));
}

/// 바닥이 `foot`이고 둘레의 턱이 `high`인 화분. 밑에서는 속이 보이지 않는다.
fn pot(l: &mut Level, foot: Vec3, high: f32, half: f32) {
    let wide = Vec3::new(half, 0.0, half);
    l.wall(foot - wide - Vec3::Y * 0.4, foot + wide, Look::Prop);
    for side in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
        let (at, along) = (foot + side * (half - 0.1), Vec3::new(side.z.abs(), 0.0, side.x.abs()) * half + side.abs() * 0.1);
        l.wall(at - along, at + along + Vec3::Y * high, Look::Prop);
    }
}

/// 발판 `at`의 네 귀퉁이에 세운 말뚝. 사람은 사이로 밟지만 돌기둥은 솟을 자리가 없다.
fn stubs(l: &mut Level, at: Vec3) {
    for (x, z) in [(-1.05, -1.05), (-1.05, 1.05), (1.05, -1.05), (1.05, 1.05)] {
        let foot = at + Vec3::new(x, 0.0, z);
        l.wall(foot - Vec3::new(0.15, 0.0, 0.15), foot + Vec3::new(0.15, 0.6, 0.15), Look::Prop);
    }
}

/// 공의 뜰: 두 둥근 바닥이 허공으로 불거지고, 북쪽은 반원으로 물러나 부서진 홍예 벽이 두른다. 가장자리의 낮은 턱이 공을 붙든다.
fn court(l: &mut Level) {
    let v = Vec3::new;
    let ([west, east, south], north, edge) = (YARD, DEEP[0], DEEP[1]);
    l.wall(v(west, -2.0, north), v(east, 0.0, south), Look::Stage);
    l.wall(v(CAGE - 0.2, -2.0, south), v(143.4, 0.0, edge), Look::Stage);
    for (center, radius) in COURT {
        l.disc(center, radius, 0.0, 2.0);
    }
    // 턱은 가장자리의 바로 안쪽을 따라 돈다. 남쪽이 90도다.
    let mut rim = |(center, radius): (Vec3, f32), [from, to]: [f32; 2], high: f32| {
        let count = ((to - from) / 15.0_f32).ceil();
        let half = (radius * ((to - from) / count / 2.0).to_radians().tan()).max(0.1);
        for n in 0..count as u32 {
            let turn = Quat::from_rotation_y(-(from + (to - from) * (n as f32 + 0.5) / count).to_radians());
            l.blocks.push(Block { center: center + turn * Vec3::X * (radius - 0.2) + Vec3::Y * high / 2.0, half: Vec3::new(0.2, high / 2.0, half), rot: turn, look: Look::Stage });
        }
    };
    rim(COURT[0], [52.0, 138.0], HEDGE);
    rim(COURT[1], [35.0, 127.0], HEDGE);
    rim(COURT[2], [178.0, 362.0], 4.2);
    for (from, to) in [((west, north), (127.2, north + 0.4)), ((139.8, north), (east, north + 0.4)), ((CAGE - 0.2, edge - 0.4), (143.4, edge)), ((143.0, 6.4), (143.4, edge))] {
        l.wall(v(from.0, 0.0, from.1), v(to.0, HEDGE, to.1), Look::Stage);
    }
}

/// 회오리에 떠야 닿는 장치인지.
pub(crate) fn raised(group: usize) -> bool {
    [BANK, DAM].contains(&group)
}

/// 쏘는 종.
pub(crate) fn bell(group: usize, pos: Vec3, hold: Option<u32>) -> Switch {
    Switch { kind: SwitchKind::Target, group, pos, solo_pos: pos, on_until: 0, hold, order: None, fill: 0 }
}

pub(crate) fn plate(l: &mut Level, group: usize, pos: Vec3, hold: Option<u32>) {
    l.switches.push(Switch { kind: SwitchKind::Plate, ..bell(group, pos, hold) });
}

/// 같은 번호의 스위치가 켜지면 상자를 `by`만큼 옮긴다.
pub(crate) fn slide(l: &mut Level, group: usize, block: usize, by: Vec3, latch: bool) {
    let closed = l.blocks[block].center;
    l.gates.push(Gate { group, block, closed, open: closed + by, t: 0.0, latch, from: 0.0, to: 0.0, lane: 0.0 });
}

/// 바닥이 `y`인 1번 방을 가로막는 벽과, 가운데에 난 문. `high`는 벽의 윗면과 남쪽에서 보이는 높이다.
fn door(l: &mut Level, x: f32, y: f32, [high, seen]: [f32; 2], (group, latch): (usize, bool)) {
    let v = Vec3::new;
    let (a, b) = (x - 0.4, x + 0.4);
    l.wall(v(a, y, DEEP[0]), v(b, high, -2.0), Look::Prop);
    l.wall(v(a, y + 4.0, -2.0), v(b, high, 2.0), Look::Prop);
    l.wall(v(a, y, 2.0), v(b, seen, DEEP[1]), if seen < high { Look::Hedge } else { Look::Prop });
    l.wall(v(a, seen, 2.0), v(b, high, DEEP[1]), Look::Unseen);
    let block = l.wall(v(a, y, -2.0), v(b, y + 4.0, 2.0), Look::Gate(group));
    slide(l, group, block, Vec3::NEG_Y * 4.2, latch);
}

/// 처음 들어섰을 때.
pub(crate) const ENTER: &[Line] = &[
    say(One, "이곳에는 바람이 거의 닿지 않는다. 한 번밖에 뛰지 못하겠구나."),
    say(One, "바닥돌이 움푹 닳았다. 옛사람들은 노래를 들으러 이 길을 걸어서 올랐겠다."),
    say(Two, "우리는 이부자리에 누워 들었다."),
    say(One, "종은 맨 위에 있다. 무기는 그대로 쓸 수 있으니, 걸어서 올라가자."),
];

/// 방의 처음부터 끝까지 가는 자동 입력. 자리와 높이만 보고 정하므로 어느 이정표에서 시작해도 된다.
pub(crate) fn bot(w: &World, i: usize) -> Input {
    let (Some(p), Some(floor)) = (&w.players[i], &w.level.floor) else { return Input::default() };
    // 문은 둘을 함께 옮기므로 한 사람만 누른다. 온 길로 되돌아가지는 않는다.
    let up = w.level.group_on(UP, w.tick);
    let way_on = floor.passage(p.pos).is_some_and(|(n, side)| w.passable(&floor.passages[n]) && if side == 0 { !up } else { up });
    if way_on && p.ground.is_some() && (i == 0 || w.solo()) {
        return Input { special: !p.held.special, ..Default::default() };
    }
    let bot = Bot::new(w, i, p);
    if floor.room(p.pos) == 0 { bot.terraces(up) } else { bot.well(up) }
}

pub(crate) struct Bot<'a> {
    pub(crate) w: &'a World,
    pub(crate) i: usize,
    pub(crate) p: &'a Player,
    /// 둘이면 서로 비켜서 다닌다. 혼자면 0이다.
    pub(crate) lane: f32,
}

impl<'a> Bot<'a> {
    pub(crate) fn new(w: &'a World, i: usize, p: &'a Player) -> Self {
        Self { w, i, p, lane: if w.solo() { 0.0 } else { i as f32 * 2.0 - 1.0 } }
    }

    pub(crate) fn on(&self, group: usize) -> bool {
        self.w.level.group_on(group, self.w.tick)
    }

    pub(crate) fn feet(&self) -> Vec3 {
        self.p.pos - Vec3::Y * RADIUS
    }

    /// `goal`로 걷는다.
    pub(crate) fn walk(&self, goal: Vec3) -> Input {
        Input { stick: walk(self.w, self.i, goal), ..Default::default() }
    }

    /// 뛰어오르는 동안 버튼을 놓지 않는다.
    pub(crate) fn hop(&self, now: bool) -> bool {
        if self.p.ground.is_some() { now && !self.p.held.jump } else { self.p.vel.y > 0.0 }
    }

    /// `from`에서 `vel`로 `ticks` 동안 가면 위험한 것에 닿는지. `arc`면 뛰어서 간다.
    pub(crate) fn struck(&self, from: Vec3, vel: Vec3, ticks: [u32; 2], arc: bool) -> bool {
        let floor = self.w.level.floor.as_ref().expect("방 안이다");
        (0..=ticks[1] - ticks[0]).step_by(3).any(|t| {
            let s = t as f32 * DT;
            let rise = if arc { JUMP_SPEED * s - GRAVITY * s * s / 2.0 } else { 0.0 };
            let at = from + vel * s + Vec3::Y * rise;
            floor.sharp(self.w.tick + ticks[0] + t).any(|(b, radius)| b.distance(at) < radius + RADIUS + 0.35)
        })
    }

    /// 낮은 것과 틈을 뛰어넘고 위험한 것을 기다리며 `goal`로 간다.
    pub(crate) fn go(&self, x: f32, y: f32, z: f32) -> Input {
        let (level, p) = (&self.w.level, self.p);
        let goal = Vec3::new(x, y, z);
        let way = (goal - p.pos).with_y(0.0);
        let dir = way.normalize_or_zero();
        let feet = self.feet();
        let edge = level.ground_below(p.pos + dir * (0.6 + p.speed() * 0.04)).is_none_or(|g| g.dist > RADIUS + 1.2);
        let hit = |up: f32, ahead: f32| level.blocks.iter().any(|b| !matches!(b.look, Look::Ball(_)) && b.push_out(feet + Vec3::Y * up + dir * ahead, 0.25).is_some());
        let knee = hit(0.4, 0.7 + p.speed() * 0.12) && !hit(3.3, 0.7 + p.speed() * 0.12);
        let rise = y > feet.y + 0.4 && way.length() < 4.4;
        let foe = level.enemies.iter().any(|e| e.alive && (e.pos.y - p.pos.y).abs() < 1.0 && {
            let to = (e.pos - p.pos).with_y(0.0);
            to.length() < 3.4 && to.normalize_or_zero().dot(dir) > 0.8
        });
        let run = dir * RUN_SPEED;
        if p.ground.is_some() && way.length() > 2.0 && self.struck(p.pos, run, [0, 40], false) {
            // 달려오는 톱니는 코앞에서 뛰어넘고, 그럴 수 없으면 기다린다.
            let fast = p.vel.dot(dir) > 7.0;
            if fast && !self.struck(p.pos, dir * 11.0, [0, 54], true) {
                return Input { jump: self.hop(self.struck(p.pos, run, [0, 16], false)), ..self.walk(goal) };
            }
            if !self.struck(p.pos, run, [0, 22], false) {
                return self.walk(goal);
            }
            // 가만히 있어도 맞을 자리면 물러선다.
            let back = self.struck(p.pos, Vec3::ZERO, [0, 40], false);
            return if back { self.walk(p.pos - dir * 3.0) } else { Input::default() };
        }
        Input { jump: self.hop(edge || knee || rise || foe), ..self.walk(goal) }
    }

    /// `edge`의 `z`에서 `goal` 쪽으로 힘껏 달려 뛴다. 앞의 `room`보다 달릴 자리가 모자라면 물러선다.
    pub(crate) fn leap(&self, [edge, z, room]: [f32; 3], goal: Vec3) -> Input {
        let p = self.p;
        let dir = Vec3::X * (goal.x - edge).signum();
        let left = (Vec3::X * edge - p.pos).dot(dir);
        let speed = p.vel.dot(dir);
        if p.ground.is_none() || left < -0.6 {
            return Input { jump: self.hop(false), ..self.walk(goal) };
        }
        let line = Vec3::new(edge, p.pos.y, z);
        if left < room && speed < (14.0 * (room - left)).sqrt() || left < 3.0 && speed < 1.0 {
            return self.walk(line - dir * 9.0);
        }
        // 뛰어 있는 동안 등불에 닿을 때면 달리지 않고 기다린다.
        let soon = if speed > 6.0 { (left / 11.0 * 60.0) as u32 } else { 66 };
        if left > 5.0 && self.struck(line, dir * 11.5, [soon, soon + 48], true) {
            return self.walk(line - dir * 8.0);
        }
        Input { jump: self.hop(left < 0.5), ..self.walk(line + dir * 6.0) }
    }

    /// 두 거친 면 사이를 오른다. 처음에는 `first` 쪽으로 뛴다.
    pub(crate) fn climb(&self, first: f32) -> Input {
        let p = self.p;
        let way = if p.vel.x.abs() > 0.5 { p.vel.x.signum() } else { p.wall.map_or(first, |(n, _)| n.x) };
        // 바로 위를 지나는 것이 있으면 벽에 붙어 미끄러지며 기다린다.
        let wait = self.struck(p.pos, Vec3::new(way * 6.0, 6.0, 0.0), [0, 24], false) && !self.struck(p.pos, Vec3::NEG_Y * 3.0, [0, 24], false);
        let jump = if p.wall.is_some() || p.ground.is_some() { !p.held.jump && !wait } else { p.vel.y > 0.0 };
        let stick = p.wall.filter(|_| wait).map_or(way, |(n, _)| -n.x);
        // 스틱을 기울인 채 구역을 넘으면 위쪽이 아직 예전 방향이다.
        let camera = self.w.cameras[self.i];
        Input { stick: Vec2::new(camera.right().x, camera.heading.x) * stick, jump, ..Default::default() }
    }

    /// 이 스킬을 쓸 사람인지. 혼자면 짝의 것도 쓴다.
    pub(crate) fn casts(&self, spell: Spell) -> bool {
        self.w.absent(1 - self.i) || Spell::of(spell.element(), self.i) == spell
    }

    /// 이 스킬의 원소로 바꾸는 버튼. 배우기 전에 눌렀으면 놓았다가 다시 누른다.
    fn pick(&self, spell: Spell) -> Option<Element> {
        let element = Some(spell.element());
        element.filter(|_| self.w.element(self.i) != element && self.p.held.pick != element)
    }

    /// 원소를 고르고 `now`면 스킬을 쓴다. 물줄기는 누르고 있는다.
    pub(crate) fn cast(&self, spell: Spell, now: bool) -> Input {
        let (own, held) = (Spell::of(spell.element(), self.i) == spell, self.p.held);
        let ready = now && self.w.element(self.i) == Some(spell.element());
        let press = |before: bool| ready && (spell == Spell::Jet || self.p.spell_wait == 0 && !before);
        Input { pick: self.pick(spell), spell: own && press(held.spell), other: !own && press(held.other), ..Default::default() }
    }

    /// `stand`에 서서 `dir`를 보고 스킬을 쓴다.
    pub(crate) fn stance(&self, stand: Vec3, dir: Vec3, spell: Spell) -> Input {
        let off = (stand - self.p.pos).with_y(0.0);
        let turned = self.p.facing.dot(dir) > 0.99;
        let aside = off - dir * off.dot(dir);
        if off.length() > 0.7 || aside.length() > 0.35 {
            return Input { pick: self.pick(spell), ..self.go(stand.x, stand.y, stand.z) };
        }
        // 걸어야 돌아서므로, 지나쳤으면 물러섰다가 앞으로 걷는다.
        let step = if turned { 0.0 } else if off.dot(dir) < -0.15 && self.p.vel.dot(dir) < 0.05 { -1.0 } else { 2.0 };
        let stick = self.walk(self.p.pos + dir * step).stick;
        Input { stick, ..self.cast(spell, turned && self.p.ground.is_some()) }
    }

    /// `at` 가까이에 선 회오리의 가운데. 곧 사라질 것은 세지 않는다.
    pub(crate) fn whirl(&self, at: Vec3) -> Option<Vec3> {
        let whirl = self.w.level.floor.as_ref()?.spells.whirl.as_ref()?;
        (whirl.wind.pos.distance(at) < 1.2 && whirl.until > self.w.tick + 50).then_some(whirl.wind.pos)
    }

    /// `at`에 회오리를 세워 타고 `dir`쪽의 턱으로 오른다. 회오리는 턱에서 `NEAR`만큼 앞에 세운다.
    pub(crate) fn hoist(&self, at: Vec3, dir: Vec3) -> Input {
        if self.p.ground.is_none() && (self.p.pos - at).with_y(0.0).length() < 3.0 || self.whirl(at).is_some() {
            let aside = (self.p.pos - at).with_y(0.0);
            // 회오리에 들 때까지는 가운데로 간다.
            let inside = (aside - dir * aside.dot(dir)).length() < 1.0 && aside.dot(dir) > -1.4;
            return Input { jump: false, ..self.walk(if inside { self.p.pos + dir * 5.0 } else { at }) };
        }
        let stand = at - dir * 2.5;
        if self.casts(Spell::Whirl) { self.stance(stand, dir, Spell::Whirl) } else { self.go(stand.x - dir.x, stand.y, stand.z + self.lane) }
    }

    /// 회오리를 `at`에 세우고 한 사람이 떠서 `dir`를 보고 `spell`을 쓴다. 둘이면 2P가 띄운다.
    fn float(&self, at: Vec3, dir: Vec3, spell: Spell, high: f32) -> Input {
        let stand = at - dir * 2.5;
        let rider = self.casts(spell);
        if !rider {
            return if self.whirl(at).is_some() { self.walk(stand) } else {
                let mate = self.w.players[1 - self.i].as_ref().is_some_and(|m| (m.pos - at).with_y(0.0).length() < 0.5);
                let stance = self.stance(stand, dir, Spell::Whirl);
                Input { spell: stance.spell && mate, other: stance.other && mate, ..stance }
            };
        }
        let off = (at - self.p.pos).with_y(0.0);
        if self.whirl(at).is_none() && self.w.solo() && self.p.ground.is_some() {
            return self.stance(stand, dir, Spell::Whirl);
        }
        let turned = self.p.facing.dot(dir) > 0.97;
        let near = off.length() < if self.p.ground.is_some() { 0.3 } else { 0.8 };
        let to = if !near { at } else if turned { self.p.pos } else { self.p.pos + dir * 0.6 };
        Input { stick: self.walk(to).stick, ..self.cast(spell, turned && self.p.pos.y > high) }
    }

    pub(crate) fn open(&self, group: usize) -> bool {
        self.w.level.gates.iter().any(|g| g.group == group && g.t >= 1.0)
    }

    /// x의 두 값 사이에 잠든 공.
    pub(crate) fn ball(&self, [west, east]: [f32; 2]) -> Option<Vec3> {
        let here = |at: &Vec3| (west..east).contains(&at.x) && (at.y - self.p.pos.y).abs() < 8.0;
        self.w.level.enemies.iter().filter(|e| e.ball.is_some()).map(|e| e.pos).find(here)
    }

    pub(crate) fn on_ball(&self, p: &Player) -> bool {
        p.ground.is_some() && self.w.level.enemies.iter().any(|e| e.ball.as_ref().is_some_and(|b| self.w.level.blocks[b.block].holds(p.pos)))
    }

    /// `stand`에 서서 x의 두 값 사이에 있는 적을 재운다.
    pub(crate) fn wrap(&self, stand: Vec3, [west, east]: [f32; 2]) -> Input {
        let p = self.p;
        let Some(e) = self.w.level.enemies.iter().find(|e| e.alive && (west..east).contains(&e.pos.x) && (e.pos.y - p.pos.y).abs() < 6.0) else {
            return self.go(stand.x, stand.y, stand.z);
        };
        if (stand - p.pos).with_y(0.0).length() > 1.2 {
            return self.go(stand.x, stand.y, stand.z);
        }
        let to = (e.pos - p.pos).with_y(0.0).normalize_or_zero();
        let turned = p.facing.dot(to) > 0.8;
        Input { attack: turned, ..self.walk(p.pos + to * if turned { 0.0 } else { 0.6 }) }
    }

    /// 공 위로 뛰어오른다.
    pub(crate) fn mount(&self, ball: Vec3) -> Input {
        let p = self.p;
        let way = (ball - p.pos).with_y(0.0);
        let above = p.pos.y > ball.y + BALL_RADIUS + RADIUS || way.length() > 1.6;
        let jump = self.hop(way.length() < 2.6);
        // 바로 옆이면 조금 물러섰다가 뛴다.
        if p.ground.is_some() && way.length() < 1.5 {
            return self.walk(p.pos - way.normalize_or(Vec3::X) * 3.0);
        }
        Input { jump, ..if above { self.walk(ball) } else { Input::default() } }
    }

    /// 공에 함께 올라타 `end`까지 굴러가서 뛰어내린다. 공은 `shore`를 넘기 전에 탄다. `lane`은 달릴 z.
    pub(crate) fn ride(&self, nest: [f32; 2], stand: Vec3, [shore, end]: [f32; 2], lane: f32) -> Input {
        let p = self.p;
        let dir = Vec3::X * (end - shore).signum();
        let past = |x: f32| (p.pos - Vec3::X * x).dot(dir) > 0.0;
        if p.ride.is_some() || past(shore) {
            let goal = Vec3::new(p.pos.x + dir.x * 10.0, p.pos.y, lane);
            return Input { jump: self.hop(past(end)), ..self.walk(goal) };
        }
        let mate = self.w.players[1 - self.i].as_ref().filter(|m| m.pos.distance(p.pos) < 16.0 && (shore - m.pos.x) * dir.x > 0.0);
        if self.on_ball(p) {
            // 가는 쪽을 보고 서서 동료를 기다린다.
            let ready = (self.i == 0 || mate.is_none()) && mate.is_none_or(|m| self.on_ball(m));
            let turned = p.facing.dot(dir) > 0.95;
            let input = self.walk(p.pos + dir * if turned { 0.0 } else { 0.5 });
            return Input { special: ready && turned && !p.held.special, ..input };
        }
        match self.ball(nest) {
            Some(ball) => self.mount(ball),
            None => self.wrap(stand, nest),
        }
    }

    fn terraces(&self, up: bool) -> Input {
        let (p, w, lane) = (self.p, self.w, self.lane);
        let (x, y) = (p.pos.x, self.feet().y);
        let v = Vec3::new;
        // 문이 열린 뒤에도 뒤에 남은 짝은 멎어 있는 바람길로 따라온다.
        if x < EXIT - 0.4 && self.on(WIND) && (!self.open(DELIVERED) || y > 2.0 || x < 60.0) {
            return self.streams();
        }
        if p.stream.is_some() {
            return Input::default();
        }
        // 회랑에서는 축을 둘러싼 각으로 자리를 안다.
        let g = gallery;
        let a = angle(p.pos);
        if y > 22.0 {
            return match x {
                ..90.5 => self.go(x + 8.0, 24.0, -4.0 + lane),
                ..112.0 if p.pos.z > -12.0 => self.go(91.6, 24.0, -13.8),
                202.0..222.0 => self.go(x + 8.0, 24.0, lane),
                222.0..230.6 if !self.on(CHIMES) => self.chimes(),
                222.0..231.6 => self.go(234.0, 24.0, lane * 0.8),
                231.6.. => Input { attack: p.facing.z < -0.5, ..self.walk(if p.pos.z > -1.0 { v(236.5, 24.0, -2.0) } else { v(237.5, 24.0, -3.5) }) },
                _ if a > 145.0 => self.sail(TOP, Some(g(59.2, 157.6, 24.0)), None, g(60.0, 164.6, 24.0)),
                _ if a > 100.0 => self.sail(TOP + 1, None, Some(g(57.6, 121.6, 24.0)), g(60.4, 117.0, 24.0)),
                _ => self.sail(TOP + 2, Some(g(62.3, 66.0, 24.0)), Some(g(58.0, 62.9, 24.0)), g(62.6, 74.4, 24.0)),
            };
        }
        if x < 89.5 && y > 11.0 && up {
            // 굴뚝 안이다.
            return if x > 88.0 && p.ground.is_some() { self.go(86.5, 12.0, lane) } else { self.climb(-1.0) };
        }
        if y > 11.0 {
            return match x {
                // 우물의 문이 기대는 벽을 돌아 문 앞에 서거나 굴뚝으로 간다.
                ..104.0 if p.pos.z < -8.0 => self.go(102.2, 12.0, if x > 100.8 { -4.0 } else { -9.8 }),
                ..104.0 if up => self.go(86.0, 12.0, lane),
                ..104.0 if !self.on(DOWN) => Input { attack: p.facing.x < 0.0, ..self.go(if x < 95.0 { x - 0.5 } else { 95.0 }, 12.0, if x < 95.0 { p.pos.z - 1.0 } else { -3.0 + lane }) },
                ..104.0 => self.go(96.0, 12.0, -5.4 + lane * 0.3),
                _ if a > 105.0 => self.lanes(a),
                _ if a < 57.0 => self.along(a, 50.6),
                _ => self.sail(5, Some(g(51.3, 69.6, 12.0)), Some(g(49.6, 66.2, 12.0)), g(51.0, 63.0, 12.0)),
            };
        }
        match x {
            _ if !self.on(WIND) => self.go(8.0, 0.0, 0.0),
            ..105.5 => self.go(x + 10.0, 0.0, if x < 70.0 { p.pos.z } else { lane * 1.5 }),
            ..122.0 if !self.on(BANK) => if x < 112.0 { self.go(114.0, 0.0, lane) } else { self.float(HIGH_VANE.with_y(0.0) + Vec3::Z * 6.3, Vec3::NEG_Z, Spell::Gust, HIGH_VANE.y + 0.1) },
            ..125.0 if y < 1.9 => self.go(121.0, 2.0, lane),
            ..125.0 if y < 3.9 => self.go(123.5, 4.0, lane),
            ..125.0 => self.go(128.5, 0.0, lane),
            ..143.6 => self.weight(),
            ..195.0 => {
                let out = self.ride([143.0, 152.0], v(144.6, 0.0, -2.5), [151.0, 195.5], 0.0);
                let shut = !self.open(HURDLE) && x < 182.6;
                let pressed = |s: &&Switch| s.group == HURDLE && s.kind == SwitchKind::Plate && s.on_until > w.tick + 300;
                // 둘이면 2P가 둑의 발판을 밟고, 혼자면 공을 재워 놓고 밟은 뒤에 탄다.
                let hold = if w.solo() { self.ball([143.0, 152.0]).is_some() && !w.level.switches.iter().any(|s| pressed(&s)) } else { !self.casts(Spell::Gust) };
                if x < 144.0 && self.on(WEIGHT) {
                    self.go(145.0, 0.0, 0.0)
                } else if shut && hold && p.ride.is_none() && x < 152.0 {
                    self.go(SHORE.x, SHORE.y, SHORE.z)
                } else if shut && p.ride.is_some() {
                    Input { stick: out.stick, jump: out.jump, ..self.cast(Spell::Gust, x > 169.6 && self.casts(Spell::Gust)) }
                } else if shut && x > 152.0 {
                    // 닫힌 문 앞에 멎었으면 가시에 걸려 둑으로 돌아간다.
                    self.walk(p.pos - Vec3::X * 5.0)
                } else if shut && x < 151.0 && self.on_ball(p) {
                    // 짝을 기다리지 않고 혼자 떠난다.
                    let turned = p.facing.x > 0.95;
                    Input { special: turned && !p.held.special, ..self.walk(p.pos + Vec3::X * if turned { 0.0 } else { 0.5 }) }
                } else {
                    out
                }
            }
            _ => self.sail(4, None, Some(v(205.4, 0.0, -4.4)), v(202.0, 0.0, 1.0)),
        }
    }

    /// 회랑의 단을 각 `a`에서 `r`을 지키며 서쪽으로 돈다.
    fn along(&self, a: f32, r: f32) -> Input {
        let to = gallery(r, a + 6.0, self.feet().y);
        self.go(to.x, to.y, to.z)
    }

    /// `n`번 바람길을 건너편으로 맞춰 놓고 탄다. 바람개비를 불 자리와 회오리를 세울 자리에서 저마다 맡은 것을 하고, 할 일이 없으면 `wait`에 선다.
    fn sail(&self, n: usize, gust: Option<Vec3>, whirl: Option<Vec3>, wait: Vec3) -> Input {
        let p = self.p;
        if p.stream.is_some() || p.ground.is_none() {
            return Input::default();
        }
        let c = &self.w.level.floor.as_ref().expect("방 안이다").currents[n];
        let stands = |at: Vec3, to: Vec3, spell: Spell| self.stance(at, (to - at).with_y(0.0).normalize(), spell);
        let lifted = c.lift.is_none_or(|at| self.whirl(at).is_some());
        let vane = || self.w.level.switches.iter().find(|s| s.kind == SwitchKind::Vane && Some(s.group) == c.turn).map(|s| s.pos);
        if c.delivers() {
            return self.walk(c.at(0, 2.5));
        }
        match (whirl, gust) {
            (Some(at), _) if !lifted && self.casts(Spell::Whirl) => stands(at, c.lift.expect("띄우는 물길이다"), Spell::Whirl),
            // 회오리가 선 뒤에 분다.
            (_, Some(at)) if lifted && self.casts(Spell::Gust) => stands(at, vane().expect("돌리는 물길이다"), Spell::Gust),
            _ => self.go(wait.x, wait.y, wait.z),
        }
    }

    /// 무너진 극장. 단마다 물길을 맞춰 놓고 탄다. 둘이면 1P가 돌리고 2P가 띄운다.
    fn streams(&self) -> Input {
        let v = Vec3::new;
        let p = self.p;
        if p.stream.is_some() || p.ground.is_none() {
            return Input::default();
        }
        let set = |n: usize| self.w.level.floor.as_ref().expect("방 안이다").currents[n].delivers();
        let stands = |at: Vec3, to: Vec3, spell: Spell| self.stance(at, (to - at).with_y(0.0).normalize(), spell);
        match self.feet().y {
            9.0.. if set(3) => self.go(56.8, 10.0, 2.8),
            9.0.. if self.casts(Spell::Whirl) && self.whirl(v(54.0, 10.0, 2.0)).is_none() => stands(v(54.0, 10.0, -0.5), v(54.0, 10.0, 2.0), Spell::Whirl),
            // 회오리가 선 뒤에 분다. 먼저 불면 막 내려선 짝이 날려 떨어진다.
            9.0.. if self.casts(Spell::Gust) && self.whirl(v(54.0, 10.0, 2.0)).is_some() => stands(v(52.6, 10.0, -2.2), v(53.6, 10.0, -5.3), Spell::Gust),
            9.0.. => self.go(54.0, 10.0, -0.5),
            3.0.. if set(2) => self.walk(round(20.6, 98.0, 4.0)),
            3.0.. if self.casts(Spell::Whirl) => stands(round(18.1, 92.0, 4.0), round(20.6, 92.0, 4.0), Spell::Whirl),
            3.0.. => self.go(39.0, 4.0, -10.6),
            _ if p.pos.x < BOWL_AXIS.x => self.go(18.0, 0.0, -2.4),
            // 석수의 뒤에서는 안쪽으로 돌아 든다.
            _ if p.pos.z < -4.0 && (p.pos - BOWL_AXIS).with_y(0.0).length() > 24.8 && p.pos.x > 62.0 => self.walk(round(24.0, 20.0, 0.0)),
            _ if set(1) && p.pos.z > -8.6 => self.walk(round(23.8, 39.0, 0.0)),
            _ if set(1) => self.walk(round(26.2, 40.5, 0.0)),
            _ if self.casts(Spell::Gust) => stands(round(24.6, 14.0, 0.0), round(27.4, 22.0, 0.0), Spell::Gust),
            _ => self.go(65.0, 0.0, -4.0),
        }
    }

    /// `n`번 웅덩이가 앞으로 `ticks` 동안 얼어 있는지.
    fn iced(&self, n: usize, ticks: u32) -> bool {
        self.w.level.floor.as_ref().is_some_and(|f| f.pools[n].until > self.w.tick + ticks)
    }

    /// `stand`에서 `n`번 웅덩이를 채우고 얼린다.
    fn fill(&self, n: usize, group: usize, stand: Vec3) -> Input {
        let pool = &self.w.level.floor.as_ref().expect("방 안이다").pools[n];
        let spell = if self.on(group) { Spell::Frost } else { Spell::Jet };
        if !self.casts(spell) || spell == Spell::Frost && (pool.level < 0.95 || pool.frozen(self.w.tick)) {
            return self.go(stand.x, stand.y, stand.z);
        }
        let to = if spell == Spell::Frost { pool.top } else { self.w.level.switches.iter().find(|s| s.group == group).expect("물받이가 있다").pos };
        // 옆에서 보는 우물에서는 깊이로 돌아설 수 없다.
        let dir = if stand.x > WELL { Vec3::X } else { (to - stand).with_y(0.0).normalize() };
        self.stance(stand, dir, spell)
    }

    /// 한 사람은 회오리를 세우고 한 사람은 공을 불어 보낸다. 공이 발판에 멎으면 문을 지난다.
    fn weight(&self) -> Input {
        let target = Vec3::new(CATCH, 0.0, LOAD.z);
        if self.open(BACK) {
            return self.go(if self.p.pos.z > -4.0 { self.p.pos.x.min(139.0) } else { 146.0 }, 0.0, -5.0);
        }
        let vane = self.w.level.switches.iter().any(|s| s.group == WEIGHT && s.kind == SwitchKind::Vane && s.on_until == 0);
        if vane && self.casts(Spell::Gust) && self.p.pos.x < 142.0 {
            return self.stance(Vec3::new(133.5, 0.0, 6.0), Vec3::X, Spell::Gust);
        }
        let ball = self.ball([125.0, 142.6]);
        if self.p.pos.x > 142.0 || ball.is_some_and(|b| (b - LOAD).with_y(0.0).length() < 1.5) && (self.whirl(target).is_none() || self.on(WEIGHT)) {
            return if self.p.pos.z > 1.8 { self.walk(Vec3::new(self.p.pos.x.min(135.8), 0.0, 0.0)) } else { self.go(146.0, 0.0, 0.0) };
        }
        let caught = self.whirl(target).is_some();
        if (ball.is_some() || !self.w.solo()) && !caught && self.casts(Spell::Whirl) {
            // 우리에 바짝 붙어 선다. 조금만 물러서도 회오리가 가시에 걸린다.
            return self.stance(target - Vec3::X * 2.0, Vec3::X, Spell::Whirl);
        }
        if !self.casts(Spell::Gust) {
            return self.go(CAGE - 0.4, 0.0, 6.6);
        }
        match ball {
            Some(ball) if ball.x < CAGE - 0.7 => {
                let dir = (target - ball).with_y(0.0).normalize();
                let to = (self.p.pos - ball).with_y(0.0);
                let aside = to - dir * to.dot(dir);
                if to.dot(dir) > -1.4 {
                    // 공에 걸리지 않게 옆으로 비켜 돌아간다.
                    return self.walk(ball - dir * 2.2 + aside.normalize_or(dir.cross(Vec3::Y)) * 2.2);
                }
                let gust = self.stance(ball - dir * 2.0, dir, Spell::Gust);
                Input { spell: gust.spell && caught, other: gust.other && caught, jump: false, ..gust }
            }
            Some(_) => self.go(133.0, 0.0, 0.0),
            None => self.wrap(Vec3::new(133.5, 0.0, 1.0), [125.0, 142.6]),
        }
    }

    /// 1P는 안쪽 길에서 바람개비를 불고 2P는 바깥쪽 길의 높은 발판에 오른다. 혼자면 불고 나서 되돌아 나와 바깥쪽 길로 간다. `a`는 지금 선 각이다.
    fn lanes(&self, a: f32) -> Input {
        let (at, g) = (self.p.pos, gallery);
        let r = (at - GALLERY_AXIS).with_y(0.0).length();
        let [south, north] = [SOUTH_LANE, NORTH_LANE].map(|n| self.open(n));
        let past = |p: &Player| angle(p.pos) > LANES[1] + 0.8;
        // 짝이 먼저 지나갔으면 안쪽 문을 열어 줄 사람이 없으니 혼자일 때처럼 간다.
        let solo = self.w.solo() || south && self.w.players[1 - self.i].as_ref().is_some_and(past);
        let mine = if solo { !south } else { self.i == 0 };
        let side = if mine { 44.0 } else { 48.6 };
        let to = |r: f32, a: f32| { let to = g(r, a, 12.0); self.go(to.x, to.y, to.z) };
        if past(self.p) {
            return to(47.0, 178.0);
        }
        if a > LANES[0] - 1.0 && (r - DIVIDE) * (side - DIVIDE) < 0.0 {
            // 두 길을 나누는 울타리의 동쪽 끝을 돈다.
            return to(r.clamp(43.4, 48.6), a - 6.0);
        }
        if a > LANES[0] - 4.0 && a < LANES[0] && (r - DIVIDE) * (side - DIVIDE) < 0.5 {
            // 끝에 어깨가 걸리지 않게 곧장 건너간 뒤에 돈다.
            return to(side, LANES[0] - 3.0);
        }
        if a < LANES[0] - 1.0 || south && north {
            return to(side, a + 5.0);
        }
        if mine {
            let (stand, vane) = (g(44.6, 146.5, 12.0), g(43.6, 152.6, 12.0));
            return if south { to(side, 146.5) } else if a < 143.0 { to(side, a + 5.0) } else { self.stance(stand, (vane - stand).normalize(), Spell::Gust) };
        }
        let ([from, _], _, top) = SHELF;
        let (foot, way) = (g(51.4, from - (NEAR / 51.4).to_degrees(), 12.0), Quat::from_rotation_y((from - 1.5).to_radians()) * Vec3::NEG_Z);
        if at.y > top { self.walk(g(51.4, 136.0, top)) } else if north { to(side, a + 5.0) } else if a > from { to(48.6, a - 5.0) } else { self.hoist(foot, way) }
    }

    /// 한 사람은 울타리 뒤의 물받이를 채우고, 한 사람은 회오리에 떠서 종 둘을 친다. 혼자면 채우고 나서 친다.
    fn chimes(&self) -> Input {
        let v = Vec3::new;
        let basin = self.w.level.switches.iter().find(|s| s.group == CHIMES && s.kind == SwitchKind::Basin).expect("물받이가 있다");
        if if self.w.solo() { basin.on_until < self.w.tick + 200 } else { self.i == 0 } {
            let stand = v(228.2, 24.0, 3.4);
            return if self.p.pos.x < 226.8 && self.p.pos.z > 3.0 { self.go(224.0, 24.0, 0.0) } else { self.stance(stand, Vec3::Z, Spell::Jet) };
        }
        let at = v(225.4, 24.0, 0.0);
        let Some(_) = self.whirl(at) else { return self.stance(at - Vec3::X * 2.5, Vec3::X, Spell::Whirl) };
        let near = (at - self.p.pos).with_y(0.0).length() < 0.8;
        let turned = self.p.facing.x > 0.95;
        Input { attack: turned && self.p.pos.y > PARAPET[1], ..self.walk(if !near { at } else if turned { self.p.pos } else { self.p.pos + Vec3::X * 0.6 }) }
    }

    fn well(&self, up: bool) -> Input {
        let p = self.p;
        let v = |x: f32, y: f32| Vec3::new(WELL + x, y, 0.0);
        let go = |x: f32, y: f32| self.go(WELL + x, y, 0.0);
        let (x, y) = (p.pos.x - WELL, self.feet().y);
        let falling = p.ground.is_none();
        match y {
            47.0.. if !up || !falling || x < 33.8 => if up { go(24.0, 48.0) } else { go(37.0, 48.0) },
            _ if !self.on(ORB) => {
                let orb = self.w.level.switches.iter().find(|s| s.group == ORB && s.on_until == 0);
                self.go(orb.map_or(WELL + 32.0, |s| s.pos.x), 0.0, 0.0)
            }
            35.0.. if p.stream.is_some() => Input::default(),
            35.0.. if up && x < 30.0 => self.sail(TOP - 1, Some(Vec3::new(WELL + 24.4, 36.0, 1.4)), Some(Vec3::new(WELL + 20.0, 36.0, 0.6)), Vec3::new(WELL + 17.0, 36.0, 2.6 + self.lane * 0.3)),
            35.0.. if !up => match x {
                ..8.8 => self.climb(1.0),
                ..16.0 => self.go(WELL + 17.0, 36.0, 2.6),
                ..28.5 => self.leap([WELL + 28.0, 0.0, 6.0], v(40.0, 36.0)),
                _ => Input { attack: x > 64.0, ..go(78.0, 36.0) },
            },
            35.0.. => self.go(WELL + 27.0, 36.0, 2.4),
            // 서쪽 단: 창을 지나 톱니 갱으로 간다.
            23.0.. if x < 28.5 => match x {
                ..9.0 if y > 24.5 || x < 7.5 => self.climb(1.0),
                ..11.6 => go(6.3, 24.0),
                _ => self.window(),
            },
            23.0.. if x < 35.7 => self.bucket(),
            23.0.. => if x > 79.0 && falling { self.climb(-1.0) } else if x < 41.0 { self.bucket() } else { go(38.5, 24.0) },
            _ if y > 18.5 && x < 36.0 && x > 28.0 => self.bucket(),
            11.0.. => match x {
                ..8.8 => self.climb(-1.0),
                ..16.0 if !self.on(DAM) => self.float(v(13.4, 12.0), Vec3::X, Spell::Jet, 17.1),
                ..19.0 if y < 13.9 => go(14.9, 14.0),
                ..19.0 if y < 15.9 => go(17.3, 17.0),
                ..19.5 => go(22.0, 12.0),
                ..28.6 => self.leap([WELL + 28.0, 0.0, 6.0], v(38.0, 12.0)),
                ..48.0 if y < 17.9 || falling => self.scale(),
                ..52.0 if y > 14.0 => self.walk(v(54.0, 12.0)),
                ..79.0 if y < 12.5 || !falling => go(if x > 72.0 { 82.0 } else { 80.0 }, 12.0),
                _ => self.climb(1.0),
            },
            _ if x < 8.8 => if falling || x < 7.6 { self.climb(-1.0) } else { go(6.3, 0.0) },
            _ if self.on(WHEEL) => go(if x > 14.5 { 9.0 } else { 6.0 }, 0.0),
            _ if x < 62.8 && p.ride.is_none() && !(x < 43.0 && self.ball([WELL + 8.0, WELL + 43.0]).is_some()) => if p.ground.is_some() && x < 42.8 && !self.iced(0, 200) { self.fill(0, PIT, v(37.5, 0.0)) } else { go(66.0, 0.0) },
            _ => {
                let out = self.ride([WELL + 60.0, WELL + 82.0], v(76.5, 0.0), [WELL + 64.0, WELL + 5.0], 0.0);
                // 공은 언 물 위로 지나간다.
                let thaw = x > 43.0 && !self.iced(0, 130) && (p.ride.is_some() || self.on_ball(p));
                if thaw { Input { special: false, ..if self.casts(Spell::Frost) { Input { stick: out.stick, ..self.cast(Spell::Frost, p.facing.x < -0.9) } } else { out } } } else { out }
            }
        }
    }

    /// 거친 면이 하나뿐인 벽을 되풀이해 찬다.
    fn scale(&self) -> Input {
        let p = self.p;
        let jump = if p.vel.y > 0.0 { true } else { !p.held.jump && (p.wall.is_some() || p.ground.is_some() && p.pos.x > WELL + 41.5) };
        Input { jump, ..self.walk(Vec3::new(WELL + 47.0, 12.0, 0.0)) }
    }

    fn window(&self) -> Input {
        let open = self.open(WINDOW);
        let step = |x: f32| self.go(WELL + x, 24.0, 0.0);
        if open {
            return step(9.0);
        }
        // 둘이면 1P가 뿜고 2P가 밟고, 혼자면 밟은 발판이 눌려 있는 동안 뿜는다.
        let held = self.w.level.switches.iter().any(|s| s.group == WINDOW && s.kind == SwitchKind::Plate && s.on_until >= self.w.tick);
        if self.casts(Spell::Jet) && (held || !self.w.solo()) {
            self.stance(Vec3::new(WELL + 18.0, 24.0, 0.0), Vec3::NEG_X, Spell::Jet)
        } else {
            step(25.8)
        }
    }

    fn bucket(&self) -> Input {
        let p = self.p;
        let boat = |later: u32| self.w.level.floor.as_ref().expect("방 안이다").movers[0].at(self.w.tick + later).y + 0.35;
        let (x, y) = (p.pos.x - WELL, self.feet().y);
        let to = |x: f32| self.walk(Vec3::new(WELL + x, 0.0, 0.0));
        if x > 35.6 {
            let come = boat(30) < 24.0 && boat(30) < boat(24);
            return Input { jump: self.hop(come && x < 37.0), ..to(if come { 33.0 } else { 36.8 }) };
        }
        let high = boat(0) > 25.4;
        if p.ground.is_none() && y > 24.3 && x < 30.8 {
            return Input { jump: self.hop(false), ..to(25.0) };
        }
        Input { jump: self.hop(high && x < 31.0), ..to(if high { 25.0 } else { 32.5 + self.lane * 0.6 }) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::garden::TREE;
    use crate::rpg::{Event, Skill, Ware};
    use crate::castle::{Place, WALL_HEIGHT};
    use crate::{Choice, DASH_COOLDOWN, KICK_LOCK, NOTICE_TICKS, Player};

    /// 능력마다 규칙을 시험하는 옛 방 셋.
    /// 방마다 서쪽과 동쪽 끝, 그리고 남북 끝.
    const YARD: [[f32; 2]; 3] = [[-6.0, 90.0], [132.0, 166.0], [208.0, 262.0]];
    /// 갱의 두 거친 면과 올라설 턱의 높이.
    const SHAFT: [f32; 2] = [15.4, 20.0];
    const CLIFF: f32 = 12.0;
    /// 공을 내주는 둥지와, 그 공을 타고 건너는 가시 이랑.
    const NEST: f32 = 38.0;
    const THORNS: [f32; 2] = [48.0, 74.0];
    /// 셋째 방의 높은 단 사이. 밑에 바람 그물이 있다.
    const GAP: [f32; 2] = [222.0, 229.0];
    const LAST: f32 = 256.0;
    const DEEP: [f32; 2] = [-7.0, 7.0];

    fn yard() -> Level {
        let mut l = Level::rooms(Place::Rooms, &YARD, LAST);
        let v = Vec3::new;
        let [first, maze, high] = YARD;
        // 카메라가 서는 쪽은 낮은 울타리만 둔다.
        l.chamber(first, DEEP, [WALL_HEIGHT, WALL_HEIGHT, WALL_HEIGHT, 0.8]);
        l.chamber(maze, DEEP, [3.0, 3.0, 3.0, 0.8]);
        l.chamber(high, DEEP, [0.8, WALL_HEIGHT, WALL_HEIGHT, 0.8]);

        // 서쪽 벽은 밑이 트여 있어 걸어 들어간다.
        l.wall(v(SHAFT[0] - 1.0, 3.0, -7.0), v(SHAFT[0], CLIFF, 7.0), Look::Prop);
        l.wall(v(SHAFT[1], 0.0, -7.0), v(30.0, CLIFF, 7.0), Look::Prop);
        l.rough(SHAFT[0], 1.0, [3.0, CLIFF], DEEP);
        l.rough(SHAFT[1], -1.0, [0.0, CLIFF], DEEP);
        l.add_nest(EnemyKind::Chaser, v(NEST, 0.6, 0.0), Vec3::Z);
        l.bramble(THORNS, DEEP, 0.0);
        l.floor_mut().camps = vec![v(2.0, 0.0, 3.0)];

        // 위에서 보는 방. 표적을 맞혀야 다음 문이 열린다.
        l.wall(v(142.0, 0.0, -7.0), v(143.0, 2.5, 3.0), Look::Prop);
        l.wall(v(150.0, 0.0, -3.0), v(151.0, 2.5, 7.0), Look::Prop);
        l.switch(SwitchKind::Target, 0, v(160.0, 1.2, -4.0));

        l.wall(v(high[0], 0.0, -7.0), v(GAP[0], CLIFF, 7.0), Look::Prop);
        l.wall(v(GAP[1], 0.0, -7.0), v(238.0, CLIFF, 7.0), Look::Prop);
        l.net(GAP, DEEP, 7.0);

        l.passage([(v(88.0, 0.0, 0.0), Vec3::NEG_X), (v(134.0, 0.0, 0.0), Vec3::X)], Some(Skill::WallKick), None);
        l.passage([(v(164.0, 0.0, 0.0), Vec3::NEG_X), (v(212.0, CLIFF, -5.5), Vec3::Z)], None, Some(0));

        let mut zone = |[west, east]: [f32; 2], view| l.zone(v(west, -20.0, DEEP[0]), v(east, 60.0, DEEP[1]), view);
        zone([first[0], 12.0], View::follow(Vec3::NEG_Z));
        zone([12.0, 37.0], View::side(Vec3::NEG_Z, Vec3::ZERO));
        zone([37.0, first[1]], View::follow(Vec3::X));
        zone(maze, View::top(Vec3::NEG_Z));
        zone([high[0], 242.0], View::follow(Vec3::X));
        zone([242.0, high[1]], View::fixed(v(251.0, 7.0, 15.0), v(251.0, 1.0, 0.0)));
        l
    }

    /// 갱을 오르고, 공을 타고, 문 둘을 지나 출구까지 간다.
    fn yard_bot(w: &World, i: usize) -> Input {
        let (Some(p), Some(floor)) = (&w.players[i], &w.level.floor) else { return Input::default() };
        let side = if i == 0 { -1.0 } else { 1.0 };
        let to = |x: f32, z: f32| walk(w, i, Vec3::new(x, 0.0, z));
        let lead = i == 0 || w.solo();
        match floor.room(p.pos) {
            // 문은 둘을 함께 옮기므로 한 사람만 누른다.
            _ if lead && floor.passage(p.pos).is_some_and(|(n, end)| end == 0 && w.passable(&floor.passages[n])) => {
                Input { special: !p.held.special, ..Default::default() }
            }
            0 if p.pos.x < SHAFT[0] + 0.4 => Input { stick: to(18.0, side), ..Default::default() },
            0 if p.pos.y > CLIFF + 0.4 || p.pos.x > SHAFT[1] => ride(w, i, NEST, THORNS[0] - 2.0, 88.0),
            0 => {
                let jump = if p.wall.is_some() || p.ground.is_some() { !p.held.jump } else { p.vel.y > 0.0 };
                Input { stick: Vec2::X * if p.vel.x < 0.0 { -1.0 } else { 1.0 }, jump, ..Default::default() }
            }
            1 => {
                let unlit = !w.level.group_on(0, w.tick);
                let stick = match p.pos.x {
                    ..144.0 => to(144.5, 5.0),
                    ..152.0 => to(152.5, -5.0),
                    // 표적을 바라보고 다가간다.
                    ..157.0 if unlit => to(157.5, -4.0),
                    _ => to(164.0, side),
                };
                Input { stick, attack: unlit && p.pos.x > 152.0, ..Default::default() }
            }
            _ => {
                let edge = p.pos.y > CLIFF && (GAP[0] - 2.0..GAP[0] + 1.0).contains(&p.pos.x);
                Input { stick: to(LAST + 2.0, side), jump: edge && p.ground.is_some() || p.ground.is_none() && p.vel.y > 0.0, ..Default::default() }
            }
        }
    }

    /// `nest`의 적을 재우고, 다 함께 올라타 `goal`까지 굴러간다. 공은 `shore`를 넘기 전에 탄다.
    fn ride(w: &World, i: usize, nest: f32, shore: f32, goal: f32) -> Input {
        let Some(p) = &w.players[i] else { return Input::default() };
        let to = |x: f32| walk(w, i, Vec3::new(x, 0.0, if i == 0 { -1.0 } else { 1.0 }));
        let on = |p: &Player| p.ground.is_some() && w.level.enemies.iter().any(|e| e.ball.as_ref().is_some_and(|b| w.level.blocks[b.block].holds(p.pos)));
        if p.ride.is_some() || p.pos.x > shore {
            return Input { stick: to(goal), ..Default::default() };
        }
        if on(p) {
            // 동쪽을 보고 서서 동료를 기다린다.
            let ready = i == 0 || w.solo();
            let together = w.players.iter().flatten().all(on);
            let stick = if p.facing.x < 0.95 { Vec2::X * 0.3 } else { Vec2::ZERO };
            return Input { stick, special: ready && together && stick == Vec2::ZERO && !p.held.special, ..Default::default() };
        }
        let Some(ball) = w.level.enemies.iter().find(|e| e.ball.is_some()).map(|e| e.pos) else {
            // 적이 나오기를 기다렸다가 물러서서 쏜다.
            let near = p.pos.y < 1.0 && p.facing.x > 0.9;
            return Input { stick: to(nest - 6.5), attack: near && w.level.enemies.iter().any(|e| e.alive), ..Default::default() };
        };
        let way = (ball - p.pos).with_y(0.0);
        let jump = if p.ground.is_some() { way.length() < 2.6 } else { p.vel.y > 0.0 };
        let above = p.pos.y > ball.y + BALL_RADIUS + RADIUS || way.length() > 1.6;
        Input { stick: if above { walk(w, i, ball) } else { Vec2::ZERO }, jump, ..Default::default() }
    }

    const IDLE: Input = Input::IDLE;

    fn world(level: Level, players: usize, skills: &[Skill]) -> World {
        let mut w = World::new(level);
        w.party.skills = skills.into();
        (0..players).for_each(|i| w.join(i));
        w.step([IDLE; 2]);
        w
    }

    fn player_active(w: &World, i: usize) -> bool {
        w.players[i].as_ref().is_some_and(Player::active)
    }

    fn put(w: &mut World, i: usize, feet: Vec3) {
        w.players[i].as_mut().unwrap().pos = feet + Vec3::Y * RADIUS;
        w.step([IDLE; 2]);
    }

    fn player(w: &World, i: usize) -> &Player {
        w.players[i].as_ref().unwrap()
    }

    /// 40초 동안 갱에서 닿은 가장 높은 발밑과, 끝냈으면 걸린 틱.
    fn climb(level: Level, players: usize, skills: &[Skill]) -> (f32, Option<u32>) {
        let mut w = world(level, players, skills);
        let mut top = 0.0f32;
        while w.time() < 60 * 40 && w.finished.is_none() {
            w.step([0, 1].map(|i| if player_active(&w, i) { yard_bot(&w, i) } else { IDLE }));
            top = w.players.iter().flatten().fold(top, |top, p| top.max(p.pos.y - RADIUS));
        }
        (top, w.finished)
    }

    /// 바깥 문이 열리면 끊긴 단이 이어져, 누구든 걸어서 처음의 문으로 돌아갔다가 다시 온다.
    #[test]
    fn the_risen_ring_leads_back() {
        for i in 0..2 {
            let mut w = World::new(super::level());
            w.level.enemies.clear();
            w.level.switches.iter_mut().filter(|s| s.group == DELIVERED).for_each(|s| s.on_until = u32::MAX);
            w.join(i);
            put(&mut w, i, Vec3::new(77.0, 0.0, 0.0));
            (0..60 * 4).for_each(|_| w.step([Input::default(); 2]));
            // 둘째 석수의 안쪽으로 돌아 들어선다.
            let ring = [16.0, 40.0, 60.0, 80.0, 100.0, 120.0, 140.0, 160.0].map(|a| round(23.6, a, 0.0));
            let back = ring.into_iter().rev().chain([Vec3::new(72.0, 0.0, 0.0), Vec3::new(97.0, 0.0, 0.0)]);
            for goal in ring.into_iter().chain([way_back().pos + Vec3::Z]).chain(back) {
                let start = w.tick;
                while (player(&w, i).pos - goal).with_y(0.0).length() > 1.0 {
                    assert!(w.tick - start < 900 && w.falls == 0 && player(&w, i).pos.y < 4.0, "{i} {goal} {}", player(&w, i).pos);
                    let mut inputs = [Input::default(); 2];
                    inputs[i] = Bot::new(&w, i, player(&w, i)).go(goal.x, goal.y, goal.z);
                    w.step(inputs);
                }
            }
        }
    }

    #[test]
    fn shaft_needs_the_wall_kick_and_rough_walls() {
        for players in [1, 2] {
            let (top, finished) = climb(yard(), players, &[Skill::WallKick]);
            assert!(top > CLIFF && finished.is_some(), "{players}인 {top}");
            println!("{players}인 갱 {:.1}초", finished.unwrap() as f32 / 60.0);
        }
        // 못 배웠으면 모든 것을 다 가져도 못 오른다.
        let others = [Skill::DoubleJump, Skill::Beast, Skill::Hook, Skill::Dash, Skill::Pound];
        let (top, finished) = climb(yard(), 2, &others);
        assert!(top < 7.0 && finished.is_none(), "{top}");
        // 매끈한 벽에서는 배웠어도 안 된다.
        let mut smooth = yard();
        smooth.blocks.iter_mut().filter(|b| b.look == Look::Rough).for_each(|b| b.look = Look::Prop);
        let (top, finished) = climb(smooth, 1, &[Skill::WallKick]);
        assert!(top < 3.5 && finished.is_none(), "{top}");
    }

    /// 매끈한 턱은 벽차기를 배워도 전과 같은 높이까지만 열린다.
    #[test]
    fn smooth_gates_hold_against_the_wall_kick() {
        for (gate, skills) in [(3.7, &[Skill::WallKick][..]), (7.0, &[Skill::WallKick, Skill::DoubleJump, Skill::Dash])] {
            for second in (6..60).step_by(4) {
                for third in (second + 4..76).step_by(6) {
                    let mut l = Level::shell(Place::Rooms, &[-6.0, 50.0], &[], 46.0);
                    l.wall(Vec3::new(10.0, 0.0, -7.0), Vec3::new(20.0, gate, 7.0), Look::Prop);
                    // 옆면이 아닌 곳이 거친 판도 도움이 되지 않는다.
                    l.wall(Vec3::new(9.0, 0.0, -0.1), Vec3::new(10.0, gate, 0.1), Look::Rough);
                    let mut w = world(l, 1, skills);
                    put(&mut w, 0, Vec3::new(7.5, 0.0, 0.0));
                    for t in 0..100 {
                        let jump = t != second && t != third;
                        w.step([Input { stick: Vec2::X, jump, dash: t == third, ..IDLE }, IDLE]);
                        let p = player(&w, 0);
                        assert!(p.ground.is_none() || p.pos.y < 1.0, "{gate}m 턱에 올라섰다: {second} {third}");
                    }
                }
            }
        }
    }

    #[test]
    fn only_the_wide_faces_are_rough() {
        let mut l = Level::shell(Place::Rooms, &[-6.0, 50.0], &[], 46.0);
        l.rough(10.0, -1.0, [2.0, 8.0], [-2.0, 2.0]);
        for (at, rough) in [
            (Vec3::new(9.45, 5.0, 0.0), Some(true)),
            (Vec3::new(10.75, 5.0, 0.0), Some(true)),
            // 남쪽 옆면, 모서리, 윗면, 그리고 0.1m보다 먼 곳
            (Vec3::new(10.1, 5.0, 2.55), Some(false)),
            (Vec3::new(9.7, 5.0, 2.4), Some(false)),
            (Vec3::new(10.1, 8.55, 0.0), None),
            (Vec3::new(9.35, 5.0, 0.0), None),
        ] {
            assert_eq!(l.wall_beside(at).map(|w| w.1), rough, "{at}");
        }
    }

    #[test]
    fn kick_locks_the_stick_and_refills_nothing() {
        let mut w = world(yard(), 1, &[Skill::WallKick, Skill::DoubleJump, Skill::Dash]);
        let toward = Input { stick: Vec2::X, ..IDLE };
        put(&mut w, 0, Vec3::new(19.4, 6.0, 0.0));
        let p = w.players[0].as_mut().unwrap();
        (p.air_jump, p.dash_ready) = (false, false);
        // 벽 쪽으로 기울이면 천천히 미끄러진다.
        (0..40).for_each(|_| w.step([toward, IDLE]));
        assert_eq!(player(&w, 0).sliding, Some(Vec3::NEG_X));
        assert!((player(&w, 0).vel.y + 3.0).abs() < 0.01);
        w.step([Input { jump: true, ..toward }, IDLE]);
        for _ in 1..KICK_LOCK {
            assert!(player(&w, 0).kicking() && (player(&w, 0).vel.x + 6.0).abs() < 0.01, "{}", player(&w, 0).vel);
            w.step([Input { jump: true, ..toward }, IDLE]);
        }
        (0..3).for_each(|_| w.step([Input { jump: true, ..toward }, IDLE]));
        let p = player(&w, 0);
        assert!(!p.kicking() && p.kick > 0 && p.vel.x > -6.0);
        assert!(!p.air_jump && !p.dash_ready && p.sliding.is_none());
        // 스틱을 놓고 차면 멀리 뛴다.
        let p = w.players[0].as_mut().unwrap();
        p.let_go();
        p.vel = Vec3::ZERO;
        put(&mut w, 0, Vec3::new(19.45, 6.0, 0.0));
        w.step([Input { jump: true, ..IDLE }, IDLE]);
        assert!((player(&w, 0).vel.x + 9.0).abs() < 0.01, "{}", player(&w, 0).vel);
    }

    #[test]
    fn locked_buttons_answer_once_and_do_nothing() {
        let heard = |w: &World, event| w.notices.iter().filter(|n| n.event == event && n.tick == w.tick).count();
        let buttons = [Input { roll: true, ..IDLE }, Input { dash: true, ..IDLE }, Input { special: true, ..IDLE }, Input { jump: true, ..IDLE }];
        for (i, input) in (0..2).flat_map(|i| buttons.map(|b| (i, b))) {
            for (skills, times) in [(&[][..], 1), (&[Skill::DoubleJump, Skill::Beast, Skill::Dash, Skill::Pound], 0)] {
                let mut w = world(yard(), 2, skills);
                put(&mut w, i, Vec3::new(5.0, 6.0, 0.0));
                let (mut answers, mut acted) = (0, false);
                // 떠 있는 0.6초 동안 버튼을 연달아 누른다.
                for t in 0..36 {
                    let mut inputs = [IDLE; 2];
                    inputs[i] = if t % 12 < 6 { input } else { IDLE };
                    w.step(inputs);
                    let missing = if input.dash { Skill::Dash } else if input.jump { Skill::DoubleJump } else if input.special && i == 0 { Skill::Pound } else { Skill::Beast };
                    answers += heard(&w, Event::Locked(missing));
                    let p = player(&w, i);
                    acted |= p.rolling || p.dash > 0 || p.pounding || p.gliding || p.flip > 0;
                }
                assert_eq!((answers, acted), (times, times == 0), "{i} {input:?}");
            }
        }
        // 매끈한 벽을 차려 하면 마른 소리만 난다.
        let mut w = world(yard(), 1, &[Skill::WallKick]);
        put(&mut w, 0, Vec3::new(30.5, 6.0, 0.0));
        let mut dry = 0;
        for t in 0..20 {
            w.step([Input { jump: t % 8 < 4, ..IDLE }, IDLE]);
            dry += heard(&w, Event::Slip);
            assert!(!w.notices.iter().any(|n| matches!(n.event, Event::Locked(_))));
        }
        assert_eq!(dry, 1);
        assert!(player(&w, 0).kick == 0 && NOTICE_TICKS > DASH_COOLDOWN);
    }

    /// 높은 단에서 떨어지거나 들어와도 맨 아래로 내려가지 않는다.
    #[test]
    fn tall_rooms_keep_you_on_your_own_floor() {
        let high = Vec3::new(25.0, CLIFF, 0.0);
        let mut w = world(yard(), 1, &[]);
        put(&mut w, 0, high);
        w.join(1);
        w.step([IDLE; 2]);
        let mate = player(&w, 1);
        assert!(mate.ground.is_some() && (0.5..2.0).contains(&mate.pos.distance(player(&w, 0).pos)), "{}", mate.pos);
        w.players[1].as_mut().unwrap().pos.y = -20.0;
        (0..crate::BUBBLE_TICKS + 30).for_each(|_| w.step([IDLE; 2]));
        assert!(player(&w, 1).active() && player(&w, 1).pos.y > CLIFF);
        // 멀리 떨어져도 끌려오지 않는다.
        let mut l = Level::shell(Place::Rooms, &[-6.0, 150.0], &[], 146.0);
        l.floor_mut().camps = vec![Vec3::ZERO];
        let mut w = world(l, 2, &[]);
        put(&mut w, 0, Vec3::new(140.0, 0.0, 0.0));
        (0..60).for_each(|_| w.step([IDLE; 2]));
        assert!(player(&w, 1).active() && player(&w, 1).pos.x < 10.0);
    }

    #[test]
    fn nobody_aims_through_a_floor() {
        for (deck, hit) in [(false, true), (true, false)] {
            // 겨누기와 따라가는 방울을 함께 본다.
            for weapon in [0, crate::rpg::STAR] {
                let mut l = Level::shell(Place::Rooms, &[-6.0, 50.0], &[], 46.0);
                if deck {
                    l.slab(Vec3::new(20.0, 5.0, 0.0), Vec2::new(14.0, 14.0), Look::Prop);
                }
                l.add_enemy(EnemyKind::Chaser, Vec3::new(20.0, 5.6, 0.0), Vec3::X);
                let mut w = world(l, 1, &[]);
                w.heroes[0].weapon = weapon;
                put(&mut w, 0, Vec3::new(14.5, 0.0, 0.0));
                w.players[0].as_mut().unwrap().facing = Vec3::X;
                w.step([Input { attack: true, ..IDLE }, IDLE]);
                assert_eq!(w.shots[0].vel.y > 1.0, hit, "{weapon}");
                (0..20).for_each(|_| w.step([IDLE; 2]));
                assert!(hit || w.shots.iter().all(|s| s.vel.y.abs() < 0.1), "{weapon}");
            }
        }
    }

    /// 문 하나로 이어진 두 방. 발판은 0번 스위치다.
    fn doors(skill: Option<Skill>, group: Option<usize>) -> Level {
        let mut l = Level::rooms(Place::Rooms, &[[0.0, 40.0], [82.0, 120.0]], 118.0);
        l.chamber([0.0, 40.0], DEEP, [3.0; 4]);
        l.chamber([82.0, 120.0], DEEP, [3.0; 4]);
        l.switch(SwitchKind::Plate, 0, Vec3::new(20.0, 0.0, 0.0));
        l.passage([(Vec3::new(38.0, 0.0, 0.0), Vec3::NEG_X), (Vec3::new(84.0, 0.0, 0.0), Vec3::X)], skill, group);
        l
    }

    fn knock(w: &mut World, i: usize) {
        let mut inputs = [IDLE; 2];
        inputs[i].special = true;
        w.step(inputs);
    }

    #[test]
    fn door_takes_both_wherever_the_partner_is() {
        for (i, bubble) in [(0, false), (1, false), (0, true)] {
            let mut w = world(doors(None, None), 2, &[]);
            put(&mut w, i, Vec3::new(37.0, 0.0, 1.0));
            put(&mut w, 1 - i, Vec3::new(3.0, 5.0, -4.0));
            if bubble {
                w.players[1 - i].as_mut().unwrap().enter_bubble();
            }
            knock(&mut w, i);
            let tick = w.tick;
            let mut dark = false;
            for t in 1..=crate::shop::ROOM.done {
                assert!(w.paused(), "{t}");
                let room = w.room().unwrap();
                assert!(room == 0 || dark, "밝을 때 옮겨졌다");
                w.step([IDLE; 2]);
                dark |= w.curtain().is_some_and(|c| c.covers());
            }
            assert!(!w.paused() && w.curtain().is_none() && w.tick == tick);
            assert_eq!(w.room(), Some(1));
            run(&mut w, 200);
            for n in 0..2 {
                let p = player(&w, n);
                assert!(p.active() && p.ground.is_some() && p.pos.distance(Vec3::new(85.2, 0.5, 0.0)) < 1.0, "{n} {}", p.pos);
            }
            assert_eq!((w.falls, w.faints), (0, 0));
            // 같은 문으로 돌아온다.
            knock(&mut w, 1 - i);
            run(&mut w, crate::shop::ROOM.done);
            assert_eq!(w.room(), Some(0));
        }
    }

    #[test]
    fn doors_wait_for_a_skill_or_a_switch() {
        let near = Vec3::new(37.0, 0.0, 0.0);
        for (skills, open) in [(&[][..], false), (&[Skill::Dash], false), (&[Skill::WallKick], true)] {
            let mut w = world(doors(Some(Skill::WallKick), None), 1, skills);
            put(&mut w, 0, near);
            knock(&mut w, 0);
            assert_eq!(w.paused(), open);
        }
        // 동료가 발판에서 끌려와도 한 번 지난 문은 닫히지 않는다.
        let mut w = world(doors(None, Some(0)), 2, &[]);
        put(&mut w, 0, near);
        knock(&mut w, 0);
        assert!(!w.paused());
        put(&mut w, 1, Vec3::new(20.0, 0.0, 0.0));
        run(&mut w, 30);
        knock(&mut w, 0);
        assert!(w.paused());
        run(&mut w, 200);
        assert!(w.room() == Some(1) && !w.level.group_on(0, w.tick));
        knock(&mut w, 0);
        run(&mut w, crate::shop::ROOM.done);
        assert_eq!(w.room(), Some(0));
    }

    fn run(w: &mut World, ticks: u32) {
        (0..ticks).for_each(|_| w.step([IDLE; 2]));
    }

    /// 그물이 받는 세 조건을 하나씩 어긴다.
    #[test]
    fn nets_catch_only_those_who_fall_from_above() {
        // 선 높이, 뛰어드는 자리의 바닥 높이, 활공하는지, 붙잡히는지
        for (from, below, glide, caught) in [
            (12.0, 0.0, false, true),
            (12.0, 2.0, false, true),
            // 그물 아래 4m 안에 바닥이 있으면 일부러 내려가는 것이다.
            (12.0, 3.5, false, false),
            (12.0, 0.0, true, false),
            // 그물보다 낮은 땅에서 뛰어올라 지났다가 떨어진다.
            (6.0, 0.0, false, false),
        ] {
            let mut l = Level::rooms(Place::Rooms, &[[0.0, 40.0]], 38.0);
            l.chamber([0.0, 40.0], DEEP, [3.0; 4]);
            l.wall(Vec3::new(0.0, 0.0, -7.0), Vec3::new(10.0, from, 7.0), Look::Prop);
            if below > 0.0 {
                l.wall(Vec3::new(10.0, 0.0, -7.0), Vec3::new(40.0, below, 7.0), Look::Prop);
            }
            l.net([0.0, 40.0], DEEP, 7.0);
            let mut w = world(l, 2, &[Skill::Beast]);
            let start = Vec3::new(8.0, from, 0.0);
            put(&mut w, 1, start);
            w.heroes[1].hp = 40.0;
            let (mut held, mut low) = (false, f32::MAX);
            for t in 0..360 {
                let p = player(&w, 1);
                let fly = Input { stick: Vec2::X, jump: t > 20, special: glide && p.pos.x > 10.5, ..IDLE };
                w.step([IDLE, if held || t < 20 { IDLE } else { fly }]);
                held |= !player(&w, 1).active();
                low = low.min(player(&w, 1).pos.y - RADIUS);
            }
            assert_eq!(held, caught, "{from} {below} {glide}");
            let p = player(&w, 1);
            if caught {
                assert!(low > 6.0 && p.active() && p.pos.distance(start) < 4.0 && p.pos.y > from, "{} {low}", p.pos);
            } else {
                assert!((p.pos.y - RADIUS - below).abs() < 0.1, "{}", p.pos);
            }
            // 떨어진 횟수로 세지 않고, 저절로 줄어든 것 말고는 체력도 그대로다.
            assert!(w.falls == 0 && w.faints == 0 && w.heroes[1].hp > 36.0);
        }
    }

    /// 큰 틈의 홀로 남은 탑에 내려서면 디디던 자리로 돌아온다. 혼자든 짝이 위에 있든 같다.
    #[test]
    fn nobody_is_left_on_the_lone_tower() {
        let (top, wide) = lone_tower();
        for count in 1..=2 {
            for i in 0..count {
                for (x, z) in [(0.0, 0.0), (wide - 0.2, 0.0), (0.0, 0.2 - wide)] {
                    let mut w = world(Level::of(Place::Rooms), count, &[]);
                    let start = gallery(58.0, 127.0, 24.0);
                    (0..count).for_each(|n| put(&mut w, n, start));
                    run(&mut w, 5);
                    w.players[i].as_mut().unwrap().pos = top + Vec3::new(x, 6.0, z);
                    run(&mut w, 400);
                    let p = player(&w, i);
                    assert!(p.active() && p.pos.distance(start) < 4.0, "{count} {i} {x} {z}: {}", p.pos);
                }
            }
        }
    }

    #[test]
    fn every_door_leads_to_firm_ground_inside_a_zone() {
        [yard(), level()].into_iter().for_each(doors_are_firm);
    }

    fn doors_are_firm(level: Level) {
        let mut w = world(level, 2, &[]);
        let floor = w.level.floor_mut().clone();
        for (n, door) in floor.passages.iter().enumerate() {
            for (side, (at, _)) in door.ends.into_iter().enumerate() {
                w.pass(n, side);
                for i in 0..2 {
                    let p = player(&w, i);
                    assert!(w.level.firm(p.pos - Vec3::Y * RADIUS) && w.level.blocks.iter().all(|b| b.push_out(p.pos, RADIUS - 0.01).is_none()), "{n} {side}");
                    assert!(w.cameras[i].zone.is_some(), "{n} {side}");
                }
                let [west, east] = floor.span(floor.room(at));
                assert!((west..east).contains(&at.x));
            }
        }
    }

    #[test]
    fn calm_row_shows_only_where_views_change() {
        assert!(world(level(), 1, &[]).rows().contains(&Choice::Calm));
        for place in crate::castle::PLACES {
            // 넓은 층은 방마다 시점이 바뀐다.
            let level = Level::of(place);
            let moves = !level.floor.as_ref().unwrap().zones.is_empty();
            assert_eq!(World::new(level).rows().contains(&Choice::Calm), moves, "{place:?}");
        }
        let mut w = world(yard(), 1, &[]);
        w.menu = Some([w.rows().len() - 1; 2]);
        w.step([Input { jump: true, ..IDLE }, IDLE]);
        assert_eq!(w.wishes, [(Choice::Calm, 1)]);
    }

    /// 이정표 `camp`에서 시작한다. 거기까지 오는 동안 켰을 것은 켜 둔다.
    fn from_camp(players: &[usize], camp: Option<usize>) -> World {
        let mut w = World::new(level());
        w.level.floor_mut().camp = camp;
        // 이정표는 층층 화단의 아홉 개 다음에 우물의 여덟 개가 있다. 화단의 6번부터는 우물을 나온 뒤다.
        let camp = camp.unwrap_or(0);
        let mut on = vec![];
        on.extend((camp >= 1).then_some(WIND));
        on.extend((camp >= 2).then_some(BANK));
        on.extend((camp >= 4).then_some(HURDLE));
        on.extend((camp >= 10).then_some(PIT));
        on.extend((camp >= 6).then_some(DOWN));
        on.extend((camp >= 6 && camp != 9).then_some(ORB));
        on.extend(((6..9).contains(&camp) || camp == 16).then_some([UP, LAND_WELL]).into_iter().flatten());
        w.level.switches.iter_mut().filter(|s| on.contains(&s.group)).for_each(|s| s.on_until = u32::MAX);
        w.party.skills = if on.contains(&ORB) { vec![Skill::Wind, Skill::WallKick, Skill::Water] } else if on.contains(&WIND) { vec![Skill::Wind] } else { vec![] };
        players.iter().for_each(|&i| w.join(i));
        w
    }

    /// 끝날 때까지 돌리고, `flip`의 틱에는 그 사람이 들어오거나 나간다.
    fn finish(w: &mut World, flip: Option<(u32, usize)>, seconds: u32) -> [f32; 2] {
        let (mut walked, mut spent) = (0.0, [0.0; 2]);
        while w.finished.is_none() {
            assert!(w.tick < seconds * 60, "{seconds}초 안에 못 끝냈다: {flip:?} {:?}", w.players.iter().flatten().map(|p| p.pos).collect::<Vec<_>>());
            if let Some((_, i)) = flip.filter(|f| f.0 == w.tick) {
                if w.players[i].is_some() { w.leave(i) } else { w.join(i) }
            }
            w.step([w.bot(0), w.bot(1)]);
            walked += w.players.iter().flatten().map(|p| p.pos.distance(p.prev_pos).min(1.0)).sum::<f32>();
            spent[w.room().unwrap()] += DT;
        }
        println!("화단 {:.0}초, 우물 {:.0}초, 걸은 거리 {walked:.0}m, 떨어짐 {}, 기절 {}", spent[0], spent[1], w.falls, w.faints);
        spent
    }

    fn whole_run(players: &[usize]) {
        for camp in [None].into_iter().chain((0..17).map(Some)) {
            print!("{players:?} {camp:?}: ");
            finish(&mut from_camp(players, camp), None, 240);
        }
    }

    #[test]
    fn first_player_finishes_alone_from_every_camp() {
        whole_run(&[0]);
    }

    #[test]
    fn second_player_finishes_alone_from_every_camp() {
        whole_run(&[1]);
    }

    #[test]
    fn both_finish_together_from_every_camp() {
        whole_run(&[0, 1]);
    }

    #[test]
    fn joining_or_leaving_never_blocks_the_way() {
        // 끝의 둘은 290틱 간격으로 훑어 찾은, 닫힌 문 앞과 구덩이 너머에 한 사람만 남는 순간이다.
        for tick in (400..9600).step_by(700).chain([1590, 4200]) {
            for (players, i) in [(&[0, 1][..], 0), (&[0, 1], 1), (&[0], 1), (&[1], 0)] {
                finish(&mut from_camp(players, None), Some((tick, i)), 300);
            }
        }
    }

    #[test]
    fn finished_run_starts_over_clean() {
        let mut w = from_camp(&[0, 1], Some(8));
        (w.falls, w.party.purse, w.heroes[0].points) = (3, 9, 2);
        finish(&mut w, None, 60);
        settle(&mut w);
        (0..crate::LEAVE_TICKS + 5).for_each(|_| w.step([IDLE; 2]));
        let floor = w.level.floor.as_ref().unwrap();
        assert!(w.finished.is_none() && w.party.skills.is_empty() && floor.camp == Some(0) && !w.level.group_on(ORB, w.tick));
        assert_eq!((w.falls, w.party.purse, w.heroes[0].points, w.players.iter().flatten().count()), (0, 0, 0, 2));
        assert!(w.time() < 10 && player(&w, 0).pos.x < 10.0);
    }

    /// 구슬은 둘에게 벽차기를 주고, 그때부터 옆 단이 열리고 두레박과 그물이 생긴다.
    #[test]
    fn orb_teaches_both_and_opens_the_well() {
        let mut w = world(level(), 2, &[]);
        // 문으로 들어서야 화면도 우물에서 시작한다.
        w.pass(0, 1);
        let bucket = |w: &World| w.level.blocks[w.level.floor.as_ref().unwrap().movers[0].block].center.y;
        put(&mut w, 0, Vec3::new(WELL + 37.0, 47.0, 0.0));
        put(&mut w, 1, Vec3::new(WELL + 38.0, 0.0, 0.0));
        assert!(bucket(&w) < -900.0 && !w.can(Skill::WallKick));
        for _ in 0..600 {
            // 기운 목을 타고 미끄러진 뒤 가운데의 구슬로 내린다.
            let stick = walk(&w, 0, Vec3::new(WELL + 32.0, 0.0, 0.0));
            w.step([Input { stick, ..IDLE }, IDLE]);
            // 떨어지는 동안에도 화면은 바닥 밑을 비추지 않는다.
            assert!(w.cameras[0].target().y > 0.0);
        }
        assert!(w.can(Skill::WallKick) && w.can(Skill::Water) && player(&w, 0).pos.y < 1.0 && w.falls == 0);
        assert!(bucket(&w) > 20.0 && w.level.gates.iter().filter(|g| g.group == ORB).all(|g| g.t >= 1.0));
        // 단에서 떨어지면 받지만, 뒤늦게 우물에 들어온 사람은 바닥까지 떨어진다.
        put(&mut w, 0, Vec3::new(WELL + 27.0, 12.0, 0.0));
        put(&mut w, 1, Vec3::new(WELL + 32.7, 48.0, 0.0));
        let mut held = false;
        for _ in 0..140 {
            w.step([Input { stick: Vec2::X * 0.5, ..IDLE }; 2]);
            held |= !player(&w, 0).active();
            assert!(player(&w, 1).active());
        }
        assert!(held);
    }

    /// 번호가 `group`인 첫 문이 열린 만큼.
    fn gate(w: &World, group: usize) -> f32 {
        w.level.gates.iter().find(|g| g.group == group).unwrap().t
    }

    /// 발판이 비면 문은 혼자여도 1초 안에 닫힌다. 공을 올려 두면 열려 있다.
    #[test]
    fn weight_door_needs_a_weight() {
        let mut w = world(level(), 1, &[]);
        blown(&mut w);
        put(&mut w, 0, LOAD);
        run(&mut w, 60);
        assert_eq!(gate(&w, WEIGHT), 1.0);
        put(&mut w, 0, Vec3::new(140.0, 0.0, 0.0));
        run(&mut w, 60);
        assert_eq!(gate(&w, WEIGHT), 0.0);
        sleep_at(&mut w, LOAD);
        run(&mut w, crate::ball::BALL_TICKS + 60);
        assert_eq!(gate(&w, WEIGHT), 1.0);
    }

    /// 우리 속의 바람개비를 이미 돌린 것으로 한다.
    fn blown(w: &mut World) {
        w.level.switches.iter_mut().filter(|s| s.group == WEIGHT && s.kind == SwitchKind::Vane).for_each(|s| s.on_until = u32::MAX);
    }

    /// 무게 문의 둥지에서 나온 적을 `at`에 재운다.
    fn sleep_at(w: &mut World, at: Vec3) {
        let nest = w.level.enemies.iter().position(|e| e.home.x == 128.5).unwrap();
        w.level.enemies[nest].alive = false;
        w.level.enemies[nest].pos = at + Vec3::Y * 0.7;
        w.lull(nest);
    }

    /// 공을 차 넣기만 해서는 멎지 않고, 사람은 우리 속에 들어가지 못한다. 회오리가 있으면 붙든다.
    #[test]
    fn only_a_whirl_stops_the_ball_on_the_plate() {
        for (whirl, z) in [(false, 5.2), (false, 4.4), (false, 6.0), (true, 5.2), (true, 4.4), (true, 6.0)] {
            let mut w = world(level(), 2, &[Skill::Wind]);
            blown(&mut w);
            sleep_at(&mut w, Vec3::new(130.0, 0.0, z));
            put(&mut w, 0, Vec3::new(128.0, 0.0, z));
            put(&mut w, 1, Vec3::new(CATCH - 2.5, 0.0, LOAD.z));
            for p in w.players.iter_mut().flatten() {
                p.facing = Vec3::X;
            }
            let spell = Input { spell: true, ..IDLE };
            w.step([IDLE, if whirl { spell } else { IDLE }]);
            w.step([spell, IDLE]);
            run(&mut w, 200);
            assert_eq!(gate(&w, WEIGHT) == 1.0, whirl, "{whirl} {z}");
        }
        for (z, wait) in [(5.2, 0), (5.2, 12), (3.2, 6), (7.4, 9)] {
            let mut w = world(level(), 1, &[]);
            blown(&mut w);
            w.level.enemies.clear();
            put(&mut w, 0, Vec3::new(130.0, 0.0, z));
            for t in 0..200 {
                let input = Input { stick: toward(&w, 0, Vec2::X), jump: t > 20 + wait && t % 40 < 20, ..IDLE };
                w.step([input, IDLE]);
                assert!(player(&w, 0).pos.x < CAGE + 1.0 && gate(&w, WEIGHT) == 0.0, "{z} {wait} {}", player(&w, 0).pos);
            }
        }
    }

    /// 화분과 난간과 둑의 테 속은 장화를 신고 뛰어도 보이지 않고, 회오리에 뜨면 보인다.
    #[test]
    fn high_things_are_seen_only_from_a_whirl() {
        let spots = [(HIGH_VANE, 0.0, DEEP), (Vec3::new(229.9, PARAPET[1], 2.0), 24.0, DEEP), (Vec3::new(WELL + 17.3, 17.0, 0.0), 12.0, [0.0, 0.1])];
        let l = level();
        for (at, floor, [north, south]) in spots {
            let mut seen = 0;
            for x in (-24..=-4).map(|n| at.x + n as f32 * 0.5) {
                for z in (0..=((south - north) * 2.0) as i32).map(|n| (north + n as f32 * 0.5).clamp(-7.5, 7.5)) {
                    let see = |up: f32| l.same_room(at, Vec3::new(x, floor + up, z));
                    assert!(!see(RADIUS) && !see(3.6) && !see(4.85), "{at} {x} {z}");
                    seen += i32::from(see(6.3));
                }
            }
            assert!(seen > 10, "{at} {seen}");
        }
    }

    /// 봇이 그 스킬만 쓰지 않으면 그 자리의 문이 열리지 않는다.
    #[test]
    fn every_scene_needs_its_skill() {
        let cases = [
            (None, Spell::Gust, LAND_B), (None, Spell::Whirl, LAND_C), (None, Spell::Gust, DELIVERED), (None, Spell::Whirl, DELIVERED),
            (Some(1), Spell::Gust, BANK), (Some(1), Spell::Whirl, BANK),
            (Some(2), Spell::Whirl, WEIGHT), (Some(2), Spell::Gust, WEIGHT), (Some(2), Spell::Gust, HURDLE),
            (Some(3), Spell::Whirl, LAND_MID), (Some(4), Spell::Gust, LAND_GAP), (Some(4), Spell::Whirl, LAND_GAP),
            (Some(5), Spell::Gust, SOUTH_LANE), (Some(5), Spell::Whirl, NORTH_LANE),
            (Some(6), Spell::Gust, LAND_FIRST), (Some(7), Spell::Whirl, LAND_SECOND), (Some(7), Spell::Gust, LAND_LAST), (Some(7), Spell::Whirl, LAND_LAST),
            (Some(8), Spell::Jet, CHIMES), (Some(8), Spell::Whirl, CHIMES),
            (Some(9), Spell::Jet, PIT), (Some(9), Spell::Frost, WHEEL),
            (Some(9), Spell::Whirl, DAM), (Some(10), Spell::Jet, WINDOW), (Some(13), Spell::Jet, WINDOW), (Some(15), Spell::Gust, LAND_WELL), (Some(15), Spell::Whirl, LAND_WELL),
        ];
        for players in [&[0][..], &[1], &[0, 1]] {
            for (camp, spell, group) in cases {
                let mut w = from_camp(players, camp);
                for _ in 0..60 * 40 {
                    let inputs = [0, 1].map(|i| {
                        let input = w.bot(i);
                        let using = input.pick.or(w.element(i)) == Some(spell.element());
                        let own = Spell::of(spell.element(), i) == spell;
                        Input { spell: input.spell && !(using && own), other: input.other && !(using && !own), ..input }
                    });
                    w.step(inputs);
                    let opened = if group == WEIGHT { gate(&w, group) == 1.0 } else { w.level.group_on(group, w.tick) };
                    assert!(!opened, "{players:?} {camp:?} {spell:?}");
                }
            }
        }
    }

    /// 모든 능력과 장화가 있어도, 그 스킬을 쓰지 않고는 땅길의 문 셋과 두 길과 종 벽을 넘지 못한다.
    #[test]
    fn no_other_skill_slips_past_a_door() {
        let all = [Skill::Wind, Skill::Water, Skill::Earth, Skill::Fire, Skill::WallKick, Skill::DoubleJump, Skill::Beast, Skill::Hook, Skill::Dash, Skill::Pound];
        let v = Vec3::new;
        // 선 자리들, 쓰지 않는 스킬, 가진 능력, 갇혀 있을 곳. 회오리 대신 두 번 뛰거나 장화로 둑을 딛고 바람개비를 보는 것은 나중에 다시 온 사람의 길이라, 거기서는 그때까지 배운 것만 본다
        let cases: [(&str, &[Vec3], Spell, &[Skill], fn(Vec3) -> bool); 9] = [
            ("둑", &[v(110.0, 0.0, 0.0), v(119.0, 0.0, -9.0), v(119.0, 0.0, 5.0)], Spell::Gust, &all, |p| p.x < 124.2),
            ("둑", &[v(110.0, 0.0, 0.0), v(119.0, 0.0, 5.0)], Spell::Whirl, &all[..1], |p| p.x < 124.2),
            ("무게", &[v(130.0, 0.0, 0.0), v(141.0, 0.0, -6.0), v(140.0, 0.0, 1.0)], Spell::Gust, &all, |p| p.x < 143.6),
            ("가시", &[v(146.0, 0.0, 0.0), v(148.0, 0.0, 5.0), SHORE], Spell::Gust, &all, |p| p.x < 183.6),
            ("두 길", &[gallery(44.0, 146.0, 12.0), gallery(48.6, 131.0, 12.0), gallery(47.0, 118.0, 12.0)], Spell::Gust, &all, |p| p.y < 9.0 || angle(p) < 162.8),
            ("종", &[v(226.0, 24.0, 0.0), v(224.0, 24.0, 6.0), v(229.0, 24.0, -6.0)], Spell::Jet, &all, |p| p.y < 21.0 || p.x < CHIME_WALL + 1.0),
            ("종", &[v(226.0, 24.0, 0.0), v(228.5, 24.0, 6.0)], Spell::Whirl, &[Skill::Wind, Skill::WallKick, Skill::Water], |p| p.y < 21.0 || p.x < CHIME_WALL + 1.0),
            ("우물", &[v(WELL + 17.0, 36.0, 2.6), v(WELL + 24.0, 36.0, 1.0), v(WELL + 33.0, 36.0, 0.0)], Spell::Gust, &all, |p| p.y < 47.6 || p.x < SPANS[1][0]),
            ("우물", &[v(WELL + 17.0, 36.0, 2.6), v(WELL + 24.0, 36.0, 1.0), v(WELL + 33.0, 36.0, 0.0)], Spell::Whirl, &all, |p| p.y < 47.6 || p.x < SPANS[1][0]),
        ];
        for (name, starts, banned, skills, inside) in cases {
            for (i, seed) in (0..2).flat_map(|i| (0..12u32).map(move |s| (i, s))) {
                let mut w = world(level(), 0, skills);
                w.party.wares.extend((skills.len() > 3).then_some(Ware::Boots));
                w.level.switches.iter_mut().filter(|s| name == "우물" && [ORB, UP].contains(&s.group)).for_each(|s| s.on_until = u32::MAX);
                w.join(i);
                w.step([IDLE; 2]);
                put(&mut w, i, starts[seed as usize % starts.len()]);
                let mut dice = seed * 7919 + i as u32 * 31 + 1;
                let mut roll = |n: u32| { dice ^= dice << 13; dice ^= dice >> 17; dice ^= dice << 5; dice % n };
                let mut input = IDLE;
                for t in 0..60 * 30 {
                    if t % 12 == 0 {
                        let p = player(&w, i);
                        // 회랑에서는 단을 따라 돌고 나머지에서는 동쪽으로 간다. 이따금 아무 데로나 간다.
                        let on = if name == "두 길" { round_west(&w, i) } else { toward(&w, i, Vec2::X) };
                        let stick = Vec2::from_angle(if roll(4) == 0 { roll(12) as f32 * 0.52 } else { roll(9) as f32 * 0.35 - 1.4 }).rotate(on);
                        let pick = [Element::Wind, Element::Water, Element::Earth, Element::Fire][roll(4) as usize];
                        input = Input { stick, jump: roll(3) > 0, dash: roll(4) == 0, special: roll(4) == 0 && p.ground.is_none(), roll: roll(9) == 0, spell: roll(4) == 0, other: roll(4) == 0, attack: roll(5) == 0, pick: Some(pick), swift: true, ..IDLE };
                    }
                    let own = Spell::of(banned.element(), i) == banned;
                    let using = input.pick.or(w.element(i)) == Some(banned.element()) || w.element(i) == Some(banned.element());
                    let mut inputs = [IDLE; 2];
                    inputs[i] = Input { spell: input.spell && !(using && own), other: input.other && !(using && !own), ..input };
                    w.step(inputs);
                    let at = player(&w, i).pos;
                    assert!(inside(at), "{name} {banned:?} {i} {seed} {t} {at}");
                }
            }
        }
    }

    /// 두 길의 어느 장치 하나만으로는 누구도 서쪽으로 나가지 못한다. 장화를 신고 두 번 뛰어도 그렇다.
    #[test]
    fn one_lane_device_never_lets_anyone_out() {
        for (group, r) in [(SOUTH_LANE, 48.5), (SOUTH_LANE, 44.0), (NORTH_LANE, 48.5), (NORTH_LANE, 44.0)] {
            for beat in [0, 26, 40, 58] {
                let mut w = world(level(), 2, &[Skill::Wind, Skill::DoubleJump]);
                w.party.wares.push(Ware::Boots);
                w.level.switches.iter_mut().filter(|s| s.group == group).for_each(|s| s.on_until = u32::MAX);
                run(&mut w, 300);
                assert_eq!(gate(&w, group), 1.0);
                (0..2).for_each(|i| put(&mut w, i, gallery(r - 0.6 + i as f32 * 1.2, 131.0, 12.0)));
                for t in 0..300 {
                    let jump = beat > 0 && t % beat < beat / 2;
                    let sticks = [0, 1].map(|i| round_west(&w, i));
                    w.step(sticks.map(|stick| Input { stick, jump, ..IDLE }));
                    assert!(w.players.iter().flatten().all(|p| angle(p.pos) < LANES[1]), "{group} {r} {beat}");
                }
            }
        }
    }

    /// 2P가 회오리로 혼자 공을 끌어다 놓아도, 1P가 바람개비를 돌리지 않으면 무게 문은 열리지 않는다.
    #[test]
    fn a_whirl_alone_does_not_open_the_weight_door() {
        for (x, z) in [(133.0, 5.2), (132.0, 4.0), (131.2, 5.2), (134.0, 6.5), (133.0, 2.0), (134.0, 0.0)] {
            let mut w = world(level(), 2, &[Skill::Wind]);
            sleep_at(&mut w, Vec3::new(x, 0.0, z));
            put(&mut w, 0, Vec3::new(112.0, 0.0, 0.0));
            put(&mut w, 1, Vec3::new(CATCH - 2.5, 0.0, LOAD.z));
            w.players[1].as_mut().unwrap().facing = Vec3::X;
            w.step([IDLE, Input { spell: true, ..IDLE }]);
            for _ in 0..340 {
                w.step([IDLE; 2]);
                assert_eq!(gate(&w, WEIGHT), 0.0, "{x} {z}");
            }
        }
    }

    /// 다시 온 1P가 돌기둥으로 짝의 발판을 대신 누르지 못한다.
    #[test]
    fn pillars_do_not_hold_the_partners_plates() {
        for (n, s) in level().switches.iter().enumerate().filter(|(_, s)| s.kind == SwitchKind::Plate && s.group != NORTH_LANE) {
            for angle in (0..360).step_by(15) {
                for far in [2.0, 2.6, 3.4, 4.2, 5.0] {
                    let mut w = world(level(), 2, &[Skill::Wind, Skill::Earth]);
                    w.level.enemies.clear();
                    let way = Vec3::new((angle as f32).to_radians().cos(), 0.0, (angle as f32).to_radians().sin());
                    let from = s.pos - way * far;
                    if w.level.blocks.iter().any(|b| b.solid() && b.overlap(from + Vec3::Y * 0.6, 0.5).is_some()) {
                        continue;
                    }
                    put(&mut w, 0, from);
                    w.players[0].as_mut().unwrap().facing = way;
                    w.step([Input { pick: Some(Element::Earth), swift: true, ..IDLE }, IDLE]);
                    for t in 0..60 {
                        w.players[0].as_mut().unwrap().facing = way;
                        w.step([Input { spell: t == 20, ..IDLE }, IDLE]);
                    }
                    let post = w.level.floor.as_ref().unwrap().spells.pillar.as_ref().map(|p| p.foot);
                    assert!(post.is_none_or(|p| p.with_y(0.0).distance(s.pos.with_y(0.0)) > 1.6 || p.y < s.pos.y - 0.6), "{n} {angle} {far} {post:?}");
                }
            }
        }
    }

    /// 먼저 지난 사람 뒤에서 공이 달아나 무게 문이 닫혀도, 남은 사람의 길은 열려 있다.
    #[test]
    fn the_weight_door_leaves_a_way_for_the_one_behind() {
        for (first, z) in [(0, -1.5), (0, 0.0), (1, 0.0), (1, 1.5)] {
            let mut w = world(level(), 2, &[Skill::Wind]);
            blown(&mut w);
            sleep_at(&mut w, LOAD);
            put(&mut w, 1 - first, Vec3::new(134.0, 0.0, 3.0));
            put(&mut w, first, Vec3::new(140.0, 0.0, z));
            run(&mut w, 300);
            assert_eq!(gate(&w, WEIGHT), 1.0);
            // 옆벽이 내려가는 것을 뒷사람에게 비추는 동안은 멈춰 있다.
            for _ in 0..400 {
                let mut inputs = [IDLE; 2];
                inputs[first].stick = walk(&w, first, Vec3::new(147.0, 0.0, z));
                w.step(inputs);
            }
            assert!(player(&w, first).pos.x > 143.5);
            let n = w.level.enemies.iter().position(|e| e.ball.is_some()).unwrap();
            w.level.enemies[n].ball.as_mut().unwrap().left = 1;
            w.level.enemies[n].pos.x -= 6.0;
            run(&mut w, 300);
            assert_eq!(gate(&w, WEIGHT), 0.0);
            let i = 1 - first;
            for _ in 0..240 {
                let mut inputs = [IDLE; 2];
                let goal = Vec3::new(if player(&w, i).pos.z > -4.0 { 139.0 } else { 147.0 }, 0.0, -5.0);
                inputs[i].stick = walk(&w, i, goal);
                w.step(inputs);
            }
            assert!(player(&w, i).pos.x > 144.0, "{first} {z} {}", player(&w, i).pos);
        }
    }

    /// 혼자면 발판이 눌려 있는 동안 달려가 채운다. 밟지 않고는 열리지 않는다.
    #[test]
    fn the_window_needs_the_plate_even_for_one() {
        let run = |x: f32, plate: bool| {
            let mut w = world(level(), 1, &[Skill::Wind, Skill::WallKick, Skill::Water, Skill::DoubleJump, Skill::Dash]);
            if plate {
                put(&mut w, 0, Vec3::new(WELL + 25.8, 24.0, 0.0));
                (0..10).for_each(|_| w.step([IDLE; 2]));
            }
            put(&mut w, 0, Vec3::new(WELL + x, 24.0, 0.0));
            w.step([Input { pick: Some(Element::Water), swift: true, ..IDLE }, IDLE]);
            (0..400).any(|_| {
                w.players[0].as_mut().unwrap().facing = Vec3::NEG_X;
                w.step([Input { spell: true, ..IDLE }, IDLE]);
                w.level.group_on(WINDOW, w.tick)
            })
        };
        assert!(run(18.0, true));
        for x in (0..=16).map(|n| 16.0 + n as f32 * 0.5) {
            assert!(!run(x, false), "{x}");
        }
    }

    /// 한 사람이 이 층의 모든 것을 얻는다. 완주하며 지나친 것은 그 둘레에서 짧게 다녀온다.
    #[test]
    fn one_player_unlocks_everything() {
        use crate::solo::Route;
        let on = |name, from, play, ticks| Route { name, from, needs: &[], wand: None, lit: &[6, 7, 14, 15, 8], play, ticks };
        let v = Vec3::new;
        fn hero(w: &World, i: usize) -> Bot<'_> {
            Bot::new(w, i, w.players[i].as_ref().unwrap())
        }
        crate::solo::everything(Place::Rooms, 0, &[
            on("굴뚝", v(4.97, 0.0, -0.91), |w, i, t| {
                let bot = hero(w, i);
                let f = bot.feet();
                match () {
                    _ if (f.y > 8.8 || f.x > 5.8) && t < 260 => bot.go(6.8, 9.0, -6.5),
                    _ if f.y > 8.8 || f.x > 5.8 => bot.go(17.0, 5.5, -6.5),
                    _ if f.z > -6.0 && f.y < 0.5 => bot.go(2.7, 0.0, -6.5),
                    _ => bot.climb(1.0),
                }
            }, 420),
            on("객석", v(16.65, 0.0, -2.1), |w, i, _| hero(w, i).go(20.5, 1.6, -10.5), 240),
            on("탁자", v(94.2, 12.0, -4.07), |w, i, t| hero(w, i).go(if t < 120 { 97.0 } else { 98.6 }, 12.0, 4.4), 240),
            on("계단", v(93.0, 0.0, 0.0), |w, i, _| hero(w, i).go(88.3, 1.6, -17.0), 300),
            on("넷째 이정표", v(178.5, 12.0, -39.0), |w, i, _| hero(w, i).go(185.1, 12.0, -25.5), 240),
            on("일곱째 이정표", v(118.2, 24.0, -51.5), |w, i, _| hero(w, i).go(122.0, 24.0, -54.9), 120),
            on("두레박", v(WELL + 38.5, 24.0, 0.0), |w, i, _| {
                let bot = hero(w, i);
                if bot.p.pos.x > WELL + 35.6 { return w.bot(i) }
                Input { jump: bot.hop(bot.feet().y > 25.9), ..bot.walk(Vec3::new(WELL + 32.0, 0.0, 0.0)) }
            }, 900),
        ]);
    }

    /// 둘이 있으면 1P 혼자 발판과 물받이 사이를 오가며 창 너머의 문을 열지 못한다.
    #[test]
    fn the_window_needs_someone_else_on_the_plate() {
        let set = |x: f32| {
            let mut w = world(level(), 2, &[Skill::Wind, Skill::WallKick, Skill::Water, Skill::DoubleJump, Skill::Dash]);
            w.party.wares.push(Ware::Boots);
            put(&mut w, 1, Vec3::new(WELL + 16.0, 24.0, 0.0));
            put(&mut w, 0, Vec3::new(WELL + x, 24.0, 0.0));
            w.step([Input { pick: Some(Element::Water), swift: true, ..IDLE }, IDLE]);
            w
        };
        let spray = |w: &mut World, ticks| {
            for _ in 0..ticks {
                w.players[0].as_mut().unwrap().facing = Vec3::NEG_X;
                w.step([Input { spell: true, ..IDLE }, IDLE]);
                assert!(!w.level.group_on(WINDOW, w.tick), "{}", player(w, 0).pos);
            }
        };
        for x in (0..=20).map(|n| 16.0 + n as f32 * 0.5) {
            spray(&mut set(x), 200);
        }
        // 거의 다 채우고 발판을 밟았다가, 돌아와 뛰며 마저 채운다.
        for (x, jump, dash) in [20.5, 21.5, 22.5].into_iter().flat_map(|x| [(false, false), (true, false), (true, true), (false, true)].map(|(j, d)| (x, j, d))) {
            let mut w = set(x);
            spray(&mut w, 58);
            for east in [true, false] {
                let goal = WELL + if east { 26.0 } else { x };
                for t in 0..50 {
                    let at = player(&w, 0).pos.x;
                    let there = if east { at > WELL + 24.4 } else { at < goal };
                    if there {
                        break;
                    }
                    let stick = toward(&w, 0, if east { Vec2::X } else { Vec2::NEG_X });
                    w.step([Input { stick, jump: jump && !east, dash: dash && t == 1, spell: !east, ..IDLE }, IDLE]);
                    assert!(!w.level.group_on(WINDOW, w.tick), "{x} {jump} {dash} {}", player(&w, 0).pos);
                }
            }
            spray(&mut w, 100);
        }
    }

    /// 공을 타는 1P 혼자서는 가시밭의 문을 열지 못한다. 짝이 둑의 발판을 밟고 있어야 한다.
    #[test]
    fn the_thorn_door_needs_someone_on_the_shore() {
        let ride = |w: &mut World, x: f32| {
            let n = w.level.enemies.len();
            w.level.add_enemy(EnemyKind::Chaser, Vec3::new(x, BALL_RADIUS, 0.0), Vec3::Z);
            w.level.enemies[n].alive = false;
            w.lull(n);
            put(w, 0, Vec3::new(x, BALL_RADIUS * 2.0, 0.0));
            w.players[0].as_mut().unwrap().facing = Vec3::X;
            w.level.enemies[n].ball.as_mut().unwrap().roll = Some(Vec3::X);
            let mut blew = false;
            for t in 0..200 {
                blew |= w.level.switches.iter().any(|s| s.group == HURDLE && s.kind == SwitchKind::Vane && s.on_until > 0);
                w.step([Input { attack: true, spell: t % 50 == 0 || player(w, 0).pos.x > 169.0 && t % 2 == 0, ..IDLE }, IDLE]);
            }
            assert!(blew);
        };
        for helped in [false, true] {
            let mut w = world(level(), 2, &[Skill::Wind]);
            w.level.enemies.clear();
            // 발판에서 내리자마자 공이 가시밭 가장자리에 있다고 쳐도 늦는다.
            put(&mut w, 0, SHORE);
            put(&mut w, 1, if helped { SHORE } else { Vec3::new(112.0, 0.0, 0.0) });
            run(&mut w, 20);
            ride(&mut w, 151.0);
            assert_eq!(gate(&w, HURDLE) == 1.0, helped);
            // 불고 나서 돌아와 밟아도 늦는다. 공은 17m를 70틱보다 빨리 오지 못한다.
            run(&mut w, 70);
            put(&mut w, 0, SHORE);
            run(&mut w, 60);
            assert_eq!(gate(&w, HURDLE) == 1.0, helped);
        }
        // 공은 발판이 놓인 단에 오르지 못한다.
        let mut w = world(level(), 2, &[Skill::Wind]);
        put(&mut w, 0, Vec3::new(145.0, 0.0, -5.5));
        let n = w.level.enemies.iter().position(|e| e.home.x == 149.0).unwrap();
        w.level.enemies[n].alive = false;
        w.level.enemies[n].pos = Vec3::new(146.0, 0.7, -5.5);
        w.lull(n);
        for _ in 0..200 {
            let stick = toward(&w, 0, Vec2::X);
            w.step([Input { stick, ..IDLE }, IDLE]);
            assert!(!w.level.switches.iter().any(|s| s.group == HURDLE && s.on_until >= w.tick));
        }
    }

    /// 수차를 멈춘 뒤 구덩이 동쪽에 남은 사람도 건너온다. 짝이 먼저 올라갔어도 그렇다.
    #[test]
    fn the_one_left_beyond_the_pit_comes_back() {
        for (players, i) in [(&[0, 1][..], 0), (&[0, 1], 1), (&[0], 0), (&[1], 1)] {
            let mut w = from_camp(players, Some(9));
            w.party.skills = vec![Skill::Wind, Skill::WallKick, Skill::Water];
            w.level.switches.iter_mut().filter(|s| [ORB, PIT, WHEEL].contains(&s.group)).for_each(|s| s.on_until = u32::MAX);
            run(&mut w, 120);
            put(&mut w, i, Vec3::new(HOLE[1] + 2.0, 0.0, 0.0));
            if players.len() == 2 {
                put(&mut w, 1 - i, Vec3::new(WELL + 11.3, 12.0, 0.0));
            }
            finish(&mut w, None, 240);
        }
    }

    /// 종 셋은 3초 안에 모두 울려야 켜진 채로 남는다.
    #[test]
    fn chimes_must_ring_in_one_breath() {
        for (gap, opened) in [(60, true), (100, false)] {
            let mut w = world(level(), 1, &[]);
            let first = w.level.switches.iter().position(|s| s.group == CHIMES).unwrap();
            for n in 0..3 {
                w.hit_target(first + n);
                run(&mut w, gap);
            }
            run(&mut w, 200);
            assert_eq!(w.level.group_on(CHIMES, w.tick), opened, "{gap}");
        }
    }

    /// 도착한 단의 서쪽이 트여 있으면 구슬 없이 옆 단에 갇힌다.
    #[test]
    fn arriving_and_walking_either_way_never_traps() {
        for (players, way) in [(1, -1.0), (1, 1.0), (2, -1.0), (2, 1.0)] {
            let mut w = world(level(), players, &[]);
            w.pass(0, 1);
            let push = Input { stick: Vec2::X * way, ..IDLE };
            (0..480).for_each(|_| w.step([push; 2]));
            // 구덩이에 빠졌으면 돌아올 때까지 기다린다.
            run(&mut w, 200);
            assert!(w.players.iter().flatten().all(|p| p.pos.y > 48.0 || p.pos.y < 1.0), "{players}인 {way} {:?}", player(&w, 0).pos);
        }
    }

    /// 공의 둥근 모서리에 걸친 발은 그물보다 높지만, 거기로 되돌아오면 그물에 떨어지기를 되풀이한다.
    #[test]
    fn slipping_off_a_ball_never_saves_a_spot_in_the_brambles() {
        for angle in (0..360).step_by(5) {
            for tilt in [0.17, 0.26, 0.4] {
                let mut w = world(level(), 1, &[]);
                let ball = Vec3::new(170.0, BALL_RADIUS, 0.0);
                w.level.add_enemy(EnemyKind::Chaser, ball, Vec3::Z);
                let n = w.level.enemies.len() - 1;
                w.level.enemies[n].alive = false;
                w.lull(n);
                put(&mut w, 0, ball + Vec3::Y * BALL_RADIUS);
                run(&mut w, 5);
                let stick = Vec2::from_angle((angle as f32).to_radians()) * tilt;
                for _ in 0..90 {
                    w.step([Input { stick, ..IDLE }, IDLE]);
                    let safe = player(&w, 0).safe;
                    assert!(!(152.0..194.0).contains(&safe.x), "{angle} {tilt} {safe}");
                }
            }
        }
    }

    /// 화면이 어디를 보든 `x`쪽(동쪽이 +)과 `z`쪽(북쪽이 +)으로 기울인 스틱.
    fn toward(w: &World, i: usize, to: Vec2) -> Vec2 {
        let (to, camera) = (Vec3::new(to.x, 0.0, -to.y), &w.cameras[i]);
        Vec2::new(to.dot(camera.right()), to.dot(camera.heading))
    }

    /// 두 이정표에 따로 선 둘이 불을 서로 빼앗지 않는다.
    #[test]
    fn two_posts_do_not_steal_the_light_from_each_other() {
        let mut w = world(level(), 2, &[]);
        let camps = w.level.floor_mut().camps.clone();
        put(&mut w, 0, camps[0]);
        put(&mut w, 1, camps[1]);
        let mut lit = 0;
        let mut step = |w: &mut World, inputs| {
            w.step(inputs);
            lit += w.notices.iter().filter(|n| n.event == Event::Saved && n.tick == w.tick).count();
        };
        (0..60).for_each(|_| step(&mut w, [IDLE; 2]));
        assert_eq!(w.level.floor_mut().camp, Some(1));
        // 벗어났다가 돌아오면 다시 켜진다.
        for x in [1.0, -1.0] {
            (0..40).for_each(|_| {
                let stick = toward(&w, 0, Vec2::X * x);
                step(&mut w, [Input { stick, ..IDLE }, IDLE]);
            });
        }
        assert_eq!((w.level.floor_mut().camp, lit), (Some(0), 1));
    }

    #[test]
    fn a_door_knocked_on_the_last_tick_does_not_open_in_the_next_run() {
        let mut w = world(level(), 2, &[]);
        w.go(crate::shop::Way::Passage(0, 1), Vec3::ZERO, Vec3::Z);
        w.enter(Place::Rooms);
        run(&mut w, crate::shop::ROOM.done + 5);
        assert_eq!(w.room(), Some(0));
    }

    /// 스틱만으로 모든 과일에 닿는다. 옆에서 보는 곳은 깊이를 규칙이 맞춘다.
    #[test]
    fn every_fruit_is_within_reach() {
        let count = level().fruits.len();
        for n in 0..count {
            let mut w = world(level(), 1, &[]);
            w.level.enemies.clear();
            w.level.floor_mut().blades.clear();
            let at = w.level.fruits[n].pos;
            put(&mut w, 0, at - Vec3::new(2.5, 0.8, 0.0));
            run(&mut w, 60);
            w.heroes[0].hp = 40.0;
            for _ in 0..60 {
                let stick = walk(&w, 0, at);
                w.step([Input { stick, ..IDLE }, IDLE]);
            }
            assert!(w.level.fruits[n].ripe_at > 0, "{at} {}", player(&w, 0).pos);
        }
    }

    /// 첫 틈을 어디서 뛰어 건너도 그 뒤의 이정표가 켜진다.
    #[test]
    fn a_long_jump_still_lights_the_post_behind_the_gap() {
        for edge in (0..12).map(|n| 98.0 + n as f32 * 0.25) {
            let mut w = world(level(), 1, &[]);
            put(&mut w, 0, Vec3::new(87.0, 0.0, 0.0));
            while player(&w, 0).pos.x < 113.0 {
                assert!(w.falls == 0 && w.tick < 300, "{edge}");
                w.step([Input { stick: toward(&w, 0, Vec2::X), jump: player(&w, 0).pos.x > edge, ..IDLE }, IDLE]);
            }
            assert_eq!(w.level.floor_mut().camp, Some(1), "{edge}");
        }
    }

    /// 혼자여도 두 길의 문은 저절로 열리지 않는다.
    #[test]
    fn holding_left_does_not_pass_the_lanes() {
        for (i, r) in [(0, 44.0), (0, 50.0), (1, 44.0), (1, 50.0)] {
            let mut w = World::new(level());
            w.join(i);
            put(&mut w, i, gallery(r, 120.0, 12.0));
            for _ in 0..500 {
                let stick = round_west(&w, i);
                w.step([Input { stick, ..IDLE }; 2]);
            }
            assert!((130.0..156.0).contains(&angle(player(&w, i).pos)), "{i} {r} {}", player(&w, i).pos);
        }
    }

    /// 회랑의 단을 서쪽으로 도는 스틱.
    fn round_west(w: &World, i: usize) -> Vec2 {
        let out = (player(w, i).pos - GALLERY_AXIS).with_y(0.0).normalize();
        toward(w, i, Vec2::new(out.z, out.x))
    }

    /// 예고를 보고 기다린 사람이 다음 돌이 떨어지기 전에 지날 틈이 있어야 한다. 갱의 반은 2초쯤 걸린다.
    #[test]
    fn stones_leave_time_to_pass_and_a_place_to_wait() {
        let mut l = level();
        let ledge = Vec3::new(WELL + 83.4, 18.0 + RADIUS, 0.0);
        assert!(l.blocks.iter().any(|b| b.solid() && b.push_out(ledge - Vec3::Y * 0.1, RADIUS).is_some_and(|(n, _)| n.y > 0.9)));
        for d in &mut l.floor_mut().drops {
            d.on = true;
            let falling = |t: &u32| d.at(*t + 1000).is_some_and(|(_, falling)| falling);
            let clear = (0..d.period).filter(|t| !falling(t)).count();
            assert!(clear > 150, "{clear}");
            let reach = Drop::RADIUS + RADIUS;
            assert!((0..d.period).filter_map(|t| d.at(t)).all(|(at, _)| at.distance(ledge) > reach));
        }
    }

    /// 정원 앞뜰의 문 앞에서 시작해 새 방으로 들어간다.
    fn visit(players: &[usize]) -> World {
        let mut w = World::new(Level::of(Place::Garden));
        players.iter().for_each(|&i| w.join(i));
        // 나무의 종은 이미 울렸다.
        w.level.switches.iter_mut().filter(|s| s.group == TREE).for_each(|s| s.on_until = u32::MAX);
        let floor = w.level.floor_mut();
        floor.camp = Some(2);
        floor.coins.truncate(3);
        w.party.purse = 7;
        go_in(&mut w);
        w
    }

    /// 비추는 연출이 끝나기를 기다린다. 그동안에는 문도 떠나기까지의 시간도 멈춰 있다.
    fn settle(w: &mut World) {
        run(w, 2);
        while w.paused() {
            run(w, 1);
        }
    }

    fn go_in(w: &mut World) {
        let door = w.level.floor.as_ref().unwrap().doors[0].pos;
        let i = w.players.iter().position(Option::is_some).unwrap();
        put(w, i, door + Vec3::Z);
        w.step([IDLE; 2]);
        // 누르고 있어도 한 번만 지난다.
        let press = Input { special: true, ..IDLE };
        let to = w.level.floor.as_ref().unwrap().doors[0].to;
        settle(w);
        for t in 0..crate::shop::GRAND.done + 30 {
            w.step([press; 2]);
            assert!(t < crate::shop::GRAND.swap || w.place() == to);
        }
        w.step([IDLE; 2]);
    }

    fn reload(w: &World, players: &[usize]) -> World {
        let text = serde_json::to_string(&w.save()).unwrap();
        let mut again = World::new(Level::of(Place::Garden));
        assert!(again.restore(&serde_json::from_str(&text).unwrap()));
        players.iter().for_each(|&i| again.join(i));
        again
    }

    #[test]
    fn garden_and_rooms_remember_each_other() {
        for players in [&[0][..], &[1], &[0, 1]] {
            let mut w = visit(players);
            assert!(!w.trial() && w.can_go_home() && w.party.purse == 7 && !w.can(Skill::DoubleJump));
            w.level.floor_mut().camp = Some(4);
            w.level.switches[2].on_until = u32::MAX;
            let nest = w.level.enemies.iter().position(|e| e.nest).unwrap();
            w.level.enemies[nest].paid = true;
            w.tick += 100;
            for saved in [false, true] {
                if saved {
                    w = reload(&w, players);
                    assert!(!w.trial());
                }
                let time = w.time();
                go_in(&mut w);
                let garden = w.level.floor.as_ref().unwrap();
                assert!(w.level.group_on(TREE, w.tick) && garden.camp.is_some() && garden.coins.len() <= 3, "{players:?}");
                let door = garden.doors[0].pos;
                assert!(w.players.iter().flatten().all(|p| p.pos.distance(door) < 4.0));
                if saved {
                    w = reload(&w, players);
                }
                go_in(&mut w);
                assert_eq!(w.level.floor.as_ref().unwrap().camp, Some(4));
                assert!(w.level.switches[2].on_until == u32::MAX);
                // 드나들어도 둥지의 적이 보상을 또 주지 않고, 시계는 이어서 간다.
                assert!(w.level.enemies[nest].paid);
                assert!(saved || w.time() > time, "{} {time}", w.time());
            }
            // 메뉴로도 돌아간다.
            let row = crate::MENU.iter().position(|&c| c == Choice::Home).unwrap();
            for _ in 0..2 {
                w.menu = Some([row; 2]);
                w.step([Input { jump: true, ..IDLE }; 2]);
                w.step([IDLE; 2]);
            }
            run(&mut w, crate::shop::GRAND.done);
            assert_eq!((w.place(), w.party.purse), (Place::Garden, 7));
        }
    }

    /// 새 방의 어느 순간에 끊어도 이어서 끝내고, 정원으로 돌아와 정원까지 끝낸다.
    #[test]
    fn rooms_can_be_saved_and_lead_back_to_the_garden() {
        for players in [&[0][..], &[1], &[0, 1]] {
            let mut w = visit(players);
            let mut steps = 0;
            while w.finished.is_none() {
                steps += 1;
                assert!(steps < 60 * 900, "{players:?} {:?}", w.players.iter().flatten().map(|p| p.pos).collect::<Vec<_>>());
                w.step([w.bot(0), w.bot(1)]);
                if steps % 1700 == 0 {
                    w = reload(&w, players);
                }
            }
            let late = reload(&w, players);
            assert!(late.place() == Place::Garden && late.level.group_on(TREE, late.tick));
            let party = w.party.clone();
            settle(&mut w);
            (0..crate::LEAVE_TICKS + crate::shop::GRAND.done + 5).for_each(|_| w.step([IDLE; 2]));
            assert!(w.place() == Place::Garden && w.level.group_on(TREE, w.tick));
            assert!(w.party == party && w.can(Skill::WallKick));
            // 다시 가면 처음부터 하고, 이미 배운 것을 또 배우지 않는다.
            go_in(&mut w);
            assert!(w.place() == Place::Rooms && w.finished.is_none() && !w.level.group_on(ORB, w.tick));
            finish(&mut w, None, 60 * 60);
            assert!(w.party.skills.len() == Place::Rooms.skills().len() && Place::Rooms.skills().iter().all(|&s| w.can(s)));
            settle(&mut w);
            (0..crate::LEAVE_TICKS + crate::shop::GRAND.done + 5).for_each(|_| w.step([IDLE; 2]));
            // `visit`이 이미 울린 나무의 종은 흙을 배워야 울릴 수 있다.
            w.party.skills.push(Skill::Earth);
            let end = w.tick + 60 * 900;
            while w.finished.is_none() {
                assert!(w.tick < end, "{players:?} 정원을 못 끝냈다");
                w.step([w.bot(0), w.bot(1)]);
            }
            assert!(w.party.cleared.contains(&Place::Garden));
        }
    }

    /// 돌아갈 정원의 기록이 없거나 맞지 않아도 새 방이 시험 방으로 바뀌어 모은 것을 지우지 않는다.
    #[test]
    fn lost_garden_record_still_leads_home() {
        let mut save = serde_json::to_value(visit(&[0]).save()).unwrap();
        save["progress"].as_object_mut().unwrap().remove("away");
        let mut w = World::new(Level::of(Place::Garden));
        assert!(w.restore(&serde_json::from_value(save).unwrap()));
        w.join(0);
        assert!(!w.trial());
        go_in(&mut w);
        assert_eq!((w.place(), w.party.purse), (Place::Garden, 7));
    }

    /// 우물에서 벽차기를 배우고 수차를 멈춘 뒤, 한 사람을 이 자리에 세운다.
    fn in_shafts(feet: Vec3) -> World {
        let mut w = from_camp(&[0], Some(9));
        w.party.skills = vec![Skill::WallKick];
        w.level.switches.iter_mut().filter(|s| [WHEEL, ORB].contains(&s.group)).for_each(|s| s.on_until = u32::MAX);
        let floor = w.level.floor_mut();
        (floor.blades, floor.drops) = (vec![], vec![]);
        for n in 0..w.level.gates.len() {
            let Gate { group, block, open, .. } = w.level.gates[n];
            if [WHEEL, ORB].contains(&group) {
                (w.level.blocks[block].center, w.level.gates[n].t) = (open, 1.0);
            }
        }
        put(&mut w, 0, feet);
        w
    }

    /// 한쪽 벽만 차고 오르며 늦게 누르거나 짧게 두드리는 사람도 턱 위로 올라선다.
    #[test]
    fn slow_hands_still_climb_over_every_ledge() {
        // 벽에 붙은 자리와 턱의 높이, 벽 쪽
        for (x, top, side) in [(WELL + 8.1, 12.0, 1.0), (WELL + 79.9, 24.0, -1.0), (WELL + 8.1, 36.0, 1.0), (88.1, 24.0, 1.0), (WELL + 43.4, 18.0, 1.0)] {
            for (delay, tap) in [3, 6, 9, 12, 15, 20].into_iter().flat_map(|delay| [(delay, 18), (delay, 2)]) {
                let mut w = in_shafts(Vec3::new(x, top - 5.0, 0.0));
                let (mut waited, mut hold) = (0, 0);
                let up = (0..60 * 20).any(|_| {
                    let p = player(&w, 0);
                    waited = if p.wall.is_some() && !p.kicking() && p.vel.y < 6.0 { waited + 1 } else { 0 };
                    if (waited > delay || p.ground.is_some()) && !p.held.jump {
                        (waited, hold) = (0, tap);
                    }
                    hold -= i32::from(hold > 0);
                    let stick = walk(&w, 0, p.pos + Vec3::X * side * 3.0);
                    w.step([Input { stick, jump: hold > 0, ..IDLE }, IDLE]);
                    let p = player(&w, 0);
                    p.ground.is_some() && p.pos.y - RADIUS > top - 0.1
                });
                assert!(up, "x {x}, {top}m, {delay}틱 늦게 {tap}틱 동안: {}", player(&w, 0).pos);
            }
        }
    }

    /// 봇이 두 방을 지나는 동안 화면은 사람을 0.5초보다 오래 놓치지 않고, 혼자인 사람은 5초 넘게 서서 기다리지 않는다.
    #[test]
    fn the_camera_never_loses_anyone() {
        for players in [&[0][..], &[1], &[0, 1]] {
            let mut w = from_camp(players, None);
            let (mut lost, mut still) = ([0u32; 2], [0u32; 2]);
            while w.finished.is_none() {
                w.step([w.bot(0), w.bot(1)]);
                // 걸음을 떼어 첫눈의 화면을 끊으면, 멀리 있던 눈이 돌아오는 데 1초쯤 걸린다.
                if w.paused() || w.time() < 180 {
                    continue;
                }
                for (i, p) in w.players.iter().enumerate().filter_map(|(i, p)| Some((i, p.as_ref().filter(|p| p.active())?))) {
                    let (c, head) = (&w.cameras[i], p.pos + Vec3::Y * 0.5);
                    let shown = |b: &&Block| b.solid() && !matches!(b.look, Look::Unseen | Look::Low(_) | Look::Barrier | Look::Ball(_));
                    let shut = w.level.blocks.iter().filter(shown).any(|b| b.ray(head, c.eye() - head).is_some_and(|(t, _)| t < 1.0));
                    let seen = crate::camera::report::sees([c.eye(), c.target()], c.pose().lens, if w.solo() || w.one_screen { 16.0 / 9.0 } else { 637.0 / 720.0 }, p.pos);
                    lost[i] = if shut || !seen { lost[i] + 1 } else { 0 };
                    still[i] = if p.pos.distance(p.prev_pos) < 0.01 { still[i] + 1 } else { 0 };
                    assert!(lost[i] <= 30, "{players:?} {i} {:.1} 눈 {:.1}", p.pos, c.eye());
                    assert!(still[i] <= 300 || !w.solo(), "{players:?} {i} {:.1}", p.pos);
                }
            }
        }
    }
}
