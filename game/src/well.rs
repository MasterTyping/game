//! 새 층들을 잇는 우물 마당의 모습. 자리와 부딪히는 것은 `sim::well`이, 모형의 크기는 `assets/scans/well.py`가 정한다.
//!
//! 덮개마다 그 층의 식구가 놓지 않는 밧줄이 매였다. 지면 밧줄을 놓아 덮개가 떨어지고, 첫 덮개의 밧줄은 두레박도 붙들고 있었다. 셋째 덮개에는 두레박의 추를 더 내려가지 못하게 잡은 멈춤줄이 매였다.

use std::f32::consts::{PI, TAU};
use std::sync::LazyLock;

use glam::{Mat4, Quat, Vec3};
use sim::World;
use sim::boss::Boss;
use sim::castle::Place;
use sim::folk::Who;
use sim::keep::supper::MOTHER;
use sim::rpg::Ware;
use sim::tale::HANDS;
use sim::well::{AXIS, BENCH, BUCKET, BUNK, CROWN, FALL, INNER, LANDING, LAST, LEAF, LEAVES, LIFT, LOGS, BOULDER, LAID_OUT, NIGHT as FOURTH, OUTER, PILE, POT, RACK, RIM, SINK, STALL, STOREY, SUN, SWING, TABLE, TAUT, TOP, WALL, WIDE, WINCH, WINDOW, balcony, lamps, peg, spot, turn};

use crate::dangmok;
use crate::devices;
use crate::folk::{kit, read};
use crate::glass::glass;
use crate::hall::{Lamp, Mood, Tone};
use crate::keep::cellar::NIGHT;
use crate::models::{hex, instance, random, text};
use crate::puppet::{Hands, Look, Pose, Stage};
use crate::render::{DRY, EARTH, GLOW, Instance, PLAIN, PRICED, SCAN};
use crate::roof::{FLAME, RIDGES, put};
use crate::shapes::Shape::{self, *};
use crate::sound::{HISS, IRON, Note, TAIKO, WOOD};
use crate::weather::{WELL, Weather};
use crate::works::Works;
use crate::{fx, worn};

pub mod supper;

use supper::SMALL;

const PARTS: &[(Shape, &str)] = &[
    (WellWall0, "WellWall0"),
    (WellWall1, "WellWall1"),
    (WellWall2, "WellWall2"),
    (WellWall3, "WellWall3"),
    (WellWindow, "WellWindow"),
    (WellFloor, "WellFloor"),
    (WellFlight, "WellFlight"),
    (WellFlightB, "WellFlightB"),
    (WellWalk, "WellWalk"),
    (WellWalkB, "WellWalkB"),
    (WellBalconyA, "WellBalconyA"),
    (WellBalconyB, "WellBalconyB"),
    (WellGallery, "WellGallery"),
    (WellCrown, "WellCrown"),
    (WellCover, "WellCover"),
    (WellTable, "WellTable"),
    (WellBowl, "WellBowl"),
    (WellFull, "WellFull"),
    (WellStall, "WellStall"),
    (CastleSouth, "CastleSouth"),
    (CastleNorth, "CastleNorth"),
    (CastleNave, "CastleNave"),
    (CastleCrane, "CastleCrane"),
    (CastleLights, "CastleLights"),
    (WellLife0, "WellLife0"),
    (WellLife1, "WellLife1"),
    (WellLife2, "WellLife2"),
    (WellLife3, "WellLife3"),
    (WellPanes, "WellPanes"),
    (WellCoat, "WellCoat"),
    (WellWashA, "WellWashA"),
    (WellWashB, "WellWashB"),
    (WellBunk, "WellBunk"),
    (WellBench, "WellBench"),
    (WellPool, "WellPool"),
    (WellWeight, "WellWeight"),
    (WellBar, "WellBar"),
    (WellClimb, "WellClimb"),
    (WellClimbB, "WellClimbB"),
    (WellRests, "WellRests"),
    (WellRestsB, "WellRestsB"),
    (WellBalconyC, "WellBalconyC"),
    (WellCoverB, "WellCoverB"),
    (WellClapper, "WellClapper"),
    (WellBalconyD, "WellBalconyD"),
    (WellReach, "WellReach"),
    (WellReachB, "WellReachB"),
    (WellStays, "WellStays"),
    (WellStaysB, "WellStaysB"),
    (WellCoverC, "WellCoverC"),
    (WellMendLead, "WellMendLead"),
    (WellMendGlass, "WellMendGlass"),
    (WellTeeth, "WellTeeth"),
    (WellGiftLead, "WellGiftLead"),
    (WellGiftGlass, "WellGiftGlass"),
    (WellTread, "WellTread"),
    (WellHolds, "WellHolds"),
    (WellHoldsB, "WellHoldsB"),
    (WellCoverD, "WellCoverD"),
    (WellShut, "WellShut"),
    (WellAjar, "WellAjar"),
    (WellHood, "WellHood"),
    (WellDish, "WellDish"),
    (WellSoup, "WellSoup"),
    (WellSpoon, "WellSpoon"),
    (WellLadle, "WellLadle"),
    (WellCoverE, "WellCoverE"),
    (WellGate, "WellGate"),
    (WellRack, "WellRack"),
    (WellTag, "WellTag"),
    (WellLoaf, "WellLoaf"),
    (WellCreel, "WellCreel"),
    (WellLift, "WellLift"),
    (WellWinch, "WellWinch"),
    (WellWrap, "WellWrap"),
];
const _: () = assert!(WellWrap as usize - WellWall0 as usize + 1 == PARTS.len());

pub const WORKS: Works = Works {
    kits: &[(include_bytes!("../assets/scans/well.glb"), PARTS)],
    standing: &[],
    plain: &[],
    jutting: &[],
    scene,
    cue,
    // `sim::well`의 SLAM과 LOOSE와 LAID와 TAP: 떨어진 덮개가 제 돌쩌귀에 매달려 멎고, 두레박의 도르래가 돌기 시작하고, 매달렸던 위의 계단이 들보에 내려앉고, 바닥의 문 밑에서 누가 돌을 쫀다. CREAK는 끝 층의 문 너머에서 짐칸의 줄이 삐걱이는 것이고, TAKE와 UNLATCH는 상의 덮개를 집는 것과 그 문이 열리는 것이다.
    sounds: &[
        (0.62, &[Note::new(&HISS, 0.0, 0.5, 420.0, 1200.0, 0.5), Note::new(&TAIKO, 0.0, 0.7, 70.0, 38.0, 1.4), Note::new(&WOOD, 0.02, 0.16, 190.0, 110.0, 1.0), Note::new(&WOOD, 0.24, 0.12, 230.0, 150.0, 0.6)]),
        (0.35, &[Note::new(&WOOD, 0.3, 0.07, 280.0, 210.0, 0.6), Note::new(&WOOD, 0.55, 0.07, 300.0, 220.0, 0.6), Note::new(&WOOD, 0.8, 0.07, 290.0, 215.0, 0.6)]),
        (0.55, &[Note::new(&TAIKO, 0.0, 0.6, 80.0, 42.0, 1.2), Note::new(&WOOD, 0.0, 0.22, 200.0, 110.0, 1.0), Note::new(&WOOD, 0.16, 0.12, 260.0, 160.0, 0.7), Note::new(&WOOD, 0.34, 0.10, 300.0, 190.0, 0.4)]),
        (0.2, &[Note::new(&IRON, 0.0, 0.12, 820.0, 780.0, 0.4), Note::new(&WOOD, 0.01, 0.12, 260.0, 190.0, 0.5)]),
        (0.22, &[Note::new(&WOOD, 0.0, 0.55, 150.0, 205.0, 0.5), Note::new(&IRON, 0.10, 0.5, 410.0, 360.0, 0.12), Note::new(&WOOD, 0.75, 0.6, 190.0, 140.0, 0.5)]),
        (0.3, &[Note::new(&HISS, 0.0, 0.16, 900.0, 500.0, 0.5), Note::new(&WOOD, 0.05, 0.08, 320.0, 240.0, 0.5)]),
        (0.5, &[Note::new(&IRON, 0.0, 0.14, 520.0, 430.0, 0.5), Note::new(&WOOD, 0.08, 0.7, 120.0, 175.0, 0.8), Note::new(&WOOD, 0.80, 0.14, 180.0, 110.0, 0.9)]),
    ],
};

/// 솥불의 자리. 상에서 잰다.
pub const HEARTH: Vec3 = Vec3::new(POT.x - TABLE.0.x, 1.2, POT.z - TABLE.0.z);

/// 바람에 도는 빨랫줄(각과 모형), 두레박의 추가 매달린 각, 불 켜진 나무 방의 창(각과 바닥). 방과 홈통의 자리는 `well.py`의 `ORIELS`, `PIPES`와 같다.
const WASH: [(f32, Shape); 6] = [(33.0, WellWashA), (-32.0, WellWashB), (-52.0, WellWashA), (87.0, WellWashB), (108.0, WellWashA), (-104.0, WellWashB)];
const WEIGHT: f32 = 222.0;
const ROOMS: [[f32; 2]; 6] = [[37.0, 15.6], [-46.0, 16.6], [128.0, 21.4], [-124.0, 20.2], [106.0, 39.2], [-104.0, 39.4]];
const SPOUTS: [f32; 5] = [60.0, -64.0, 118.0, -112.0, 163.0];

/// 각 `a`에서 널길의 높이.
fn walk(a: f32) -> f32 {
    STOREY * (1.0 + (a.abs() - WIDE) / (LANDING - WIDE))
}

/// 이정표의 등. 다니는 길을 비켜 벽 가까이 세운다.
pub fn shrine(n: usize, at: Vec3) -> Vec3 {
    [spot(16.4, 172.0, 0.0), spot(16.4, 12.5, STOREY), spot(16.4, 180.0, STOREY * 2.0), spot(16.4, 0.0, STOREY * 3.0), spot(16.4, 180.0, TOP), spot(16.4, 0.0, STOREY * 5.0)].get(n).copied().unwrap_or(at)
}

pub fn decor(out: &mut Vec<Instance>) {
    let up = |y: f32| AXIS + Vec3::Y * y;
    for (shape, y) in [(WellWall0, 24.0), (WellWall1, 24.0), (WellWall2, 24.0), (WellWall3, 24.0), (WellWindow, 16.0), (WellFloor, 0.0), (WellFlight, 4.0), (WellFlightB, 4.0), (WellWalk, 12.0), (WellWalkB, 12.0), (WellRests, 20.0), (WellRestsB, 20.0), (WellStays, 28.0), (WellStaysB, 28.0), (WellHolds, 36.0), (WellHoldsB, 36.0)] {
        put(out, shape, up(y), Quat::IDENTITY, Vec3::ONE);
    }
    for (n, shape) in [WellBalconyA, WellBalconyB, WellBalconyC, WellBalconyD, WellGallery].into_iter().enumerate() {
        let [a, y, _] = balcony(n);
        // 기둥이 땅까지 내려간 둘은 원점이 가운데 높이다.
        put(out, shape, up(if n < 2 { y / 2.0 } else { y }), turn(a), Vec3::ONE);
    }
    put(out, WellCrown, up(CROWN), turn(SUN), Vec3::ONE);

    lived(out);

    let (top, _) = TABLE;
    put(out, WellTable, top.with_y(0.0), Quat::IDENTITY, Vec3::ONE);
    for (n, at) in bowls().into_iter().enumerate().skip(2) {
        put(out, WellBowl, at, laid(n), Vec3::splat(1.5));
    }
    put(out, WellBowl, TABLE.0 + Vec3::new(1.38, 0.0, -0.30), Quat::from_rotation_y(2.5), Vec3::splat(1.5));
    put(out, WellRack, spot(RACK[1], RACK[0], 0.0), inward(RACK[0]), Vec3::ONE);
    let [r, a] = STALL;
    put(out, WellStall, spot(r - 1.0, a, 0.0), turn(a) * Quat::from_rotation_y(-PI / 2.0), Vec3::ONE);
    put(out, VilCampfire, POT, Quat::IDENTITY, Vec3::ONE);
    put(out, VilPot, POT + Vec3::Y * 0.28, Quat::from_rotation_y(0.7), Vec3::ONE);
    for (at, n) in [(spot(16.3, 196.0, 0.0), 0.0), (spot(16.2, 199.6, 0.0), 2.0), (spot(16.4, -40.0, 0.0), 1.0), (spot(16.2, 38.0, 0.0), 3.0), (spot(15.2, 41.0, 0.0), 4.0)] {
        put(out, VilBarrel, at, Quat::from_rotation_y(n), Vec3::ONE);
    }
    put(out, VilWoodpile, spot(16.2, -152.0, 0.0), turn(-152.0) * Quat::from_rotation_y(PI / 2.0), Vec3::ONE);
    // 끝 층의 문 옆의 등은 덮개를 챙겨야 켜진다. `lift`가 그린다.
    for (_, at) in lamps().into_iter().enumerate().filter(|(n, _)| *n != LAST_LAMP) {
        put(out, VilLamp, at, Quat::from_rotation_y(at.x), Vec3::ONE);
        out.push(instance(VilLampGlass, at, Quat::from_rotation_y(at.x), Vec3::ONE, (hex(0xffb060) * 1.8).extend(1.0), GLOW));
    }
}

/// 벽에 붙은 것이 가운데를 보게 돌린다. x는 각이 커지는 쪽이다.
fn inward(a: f32) -> Quat {
    turn(a) * Quat::from_rotation_y(-PI / 2.0)
}

/// 여러 해 자고 먹은 살림. 벽에 붙은 것은 `well.py`의 `life`가 자리까지 정하고, 여기서는 땅과 널길 밑의 것을 놓는다.
fn lived(out: &mut Vec<Instance>) {
    let up = AXIS + Vec3::Y * 24.0;
    for shape in [WellLife0, WellLife1, WellLife2, WellLife3, WellCoat] {
        put(out, shape, up, Quat::IDENTITY, Vec3::ONE);
    }
    out.push(instance(WellPanes, up, Quat::IDENTITY, Vec3::ONE, Vec3::splat(1.5).extend(1.0), GLOW));
    put(out, WellBunk, AXIS, turn(BUNK), Vec3::ONE);
    put(out, WellBench, spot(WALL - 0.12, BENCH, 0.0), inward(BENCH), Vec3::ONE);
    put(out, RidgePile, spot(PILE[0], PILE[1], 0.0), inward(PILE[1]), Vec3::ONE);
    put(out, VilWoodpile, spot(LOGS[0], LOGS[1], 0.0), turn(LOGS[1]) * Quat::from_rotation_y(PI / 2.0), Vec3::ONE);
    // 널길의 안쪽 들보에 걸어 말리는 그물
    for a in [66.0, -72.0] {
        out.push(instance(LoftScreen, spot(13.35, a, walk(a) - 0.62), inward(a), Vec3::new(1.0, 0.85, 1.0), Vec3::splat(1.35).extend(1.0), PLAIN));
    }
    for (n, a) in SPOUTS.into_iter().enumerate() {
        put(out, VilBarrel, spot(16.8, a, 0.0), Quat::from_rotation_y(n as f32 * 1.7), Vec3::ONE);
        // 통이 넘쳐 앞의 바닥에 고인 물. 높은 돌은 물 위로 드러난다.
        out.push(Instance { form: EARTH, ..instance(WellPool, spot(15.2, a, 0.05), inward(a + 180.0 * (n % 2) as f32), Vec3::new(1.0 + 0.12 * n as f32, 1.0, 1.0), Vec3::ONE.extend(2.0), PLAIN) });
        // 홈통이 새는 둘레는 늘 젖어 담쟁이와 고사리가 벽을 탄다.
        for k in 0..7u32 {
            let luck = |m: u32| random(n as u32 * 61 + k * 13 + m + 16100);
            let (at, size) = (a + 13.0 * (luck(0) - 0.5), 1.5 + 0.9 * luck(1));
            put(out, VilIvy, spot(WALL - 0.13, at, (walk(a) - 0.9 - 2.0 * size) * luck(2) * luck(3)), inward(at), Vec3::new(size, size, 1.0));
        }
        for k in 0..5u32 {
            let luck = |m: u32| random(n as u32 * 47 + k * 11 + m + 16700);
            put(out, VilWeeds, spot(17.1 - 0.5 * luck(0), a + 11.0 * (luck(1) - 0.5), 0.0), Quat::from_rotation_y(luck(2) * TAU), Vec3::splat(0.40 + 0.35 * luck(3)));
        }
    }
    // 돌계단 옆의 담쟁이 두 그루. 볕이 드는 두 데에서만 뿌리에서 벌어져 디딤돌 밑까지 타고 오른다.
    for (root, tall, n) in [(39.0f32, 4.6, 8u32), (-67.0, 2.6, 5)] {
        for k in 0..n {
            let luck = |m: u32| random(root.to_bits() % 97 * 31 + k * 17 + m + 17300);
            let high = k as f32 / n as f32;
            let size = 1.15 - 0.45 * high + 0.35 * luck(0);
            let a = root + (3.0 + 17.0 * high) * (luck(1) - 0.35);
            let lean = Quat::from_rotation_z((luck(2) - 0.5) * 1.1);
            put(out, VilIvy, spot(INNER[0] - INNER[1] - 0.16 - 0.03 * luck(3), a, tall * high * (0.75 + 0.25 * luck(4))), inward(a) * lean, Vec3::new(if k % 2 == 0 { size } else { -size }, size, 1.0));
        }
    }
}

/// `n`째 그릇이 돌아앉은 쪽.
fn laid(n: usize) -> Quat {
    Quat::from_rotation_y(if n % 2 == 0 { 0.4 } else { PI - 0.3 } + 0.35 * n as f32)
}

/// 상에 놓인 여섯 그릇. 일곱째는 `gift`가, 여덟째는 `mason`이, 아홉째인 서기의 것은 `decor`가 놓는다. 앞의 둘은 `supper`가 그린다.
pub fn bowls() -> [Vec3; 6] {
    std::array::from_fn(|n| TABLE.0 + Vec3::new(-2.5 + 2.3 * (n / 2) as f32, 0.0, (if n < 2 { 0.33 } else { 0.29 }) * if n % 2 == 0 { -1.0 } else { 1.0 }))
}

/// 골짜기의 바닥과, 멀어서 크게 세운 마을의 등의 크기.
const LOW: f32 = -14.0;
const LAMP: f32 = 1.9;

/// 마을의 `n`째 집의 자리와, 집 앞에 등을 세웠으면 그 발. 골짜기는 성 쪽으로 오르막이다.
fn home(n: u32) -> (Vec3, Option<Vec3>) {
    let luck = |k: u32| random(n * 19 + k + 14100);
    let z = 72.0 + 52.0 * luck(2);
    let at = AXIS + Vec3::new(-62.0 + 4.8 * n as f32 + 3.0 * luck(0), slope(z), -z);
    (at, (n % 5 != 3).then(|| at + Vec3::new(3.0 * (luck(5) - 0.5), 0.0, 6.5)))
}

fn slope(z: f32) -> f32 {
    LOW + (z - 85.0).max(0.0) * 0.16
}

/// 덮개를 쓴 몫이 `hid`인 등의 불빛과 덮개. 덮여도 천의 틈으로 조금 샌다. 켜져 있다.
fn hooded(out: &mut Vec<Instance>, foot: Vec3, size: f32, glow: f32, hid: f32) {
    out.push(instance(VilLampGlass, foot, Quat::IDENTITY, Vec3::splat(size), (hex(0xffb060) * 2.4 * (1.0 - 0.9 * hid)).extend(1.0), GLOW));
    fx::sprite(out, foot + FLAME * size, glow * size / LAMP * (1.0 - 0.6 * hid), (hex(0xffa448), 0.75 - 0.60 * hid), (0, 0.0, 0.0));
}

/// 덮개. 비에 젖고 바랜 천이다.
pub fn hood(out: &mut Vec<Instance>, at: Vec3, rot: Quat, size: f32) {
    out.push(instance(WellHood, at, rot, Vec3::splat(size), Vec3::new(0.46, 0.42, 0.37).extend(1.0), PLAIN));
}

/// 창밖의 마을에서 달라지는 것: 등마다의 불빛과 덮개. 밥상의 밤에 한 집씩 덮인 뒤로는 늘 덮여 있다.
pub fn village(out: &mut Vec<Instance>, world: &World, time: f32) {
    let over = |from: u32, now: u32| ((now as f32 - from as f32) / 16.0).clamp(0.0, 1.0).powi(2);
    let lit: Vec<Vec3> = (0..26).filter_map(|n| home(n).1).collect();
    for (n, foot) in lit.iter().enumerate() {
        // 이웃한 등이 차례로 덮이지 않게 섞는다. 하나, 여럿, 거의 모두다.
        let k = ((n + 9) * 8 % lit.len()) as u32;
        let from = match k { 0 => 70, 1..7 => 130 + 9 * k, _ => 215 + 5 * k };
        let hid = if world.hooded() { 1.0 } else { world.asking().map_or(0.0, |t| over(from, t)) };
        hooded(out, *foot, LAMP, if world.asking().is_some() { 5.5 } else { 2.6 }, hid);
        if hid > 0.0 {
            hood(out, foot + FLAME * LAMP + Vec3::Y * (1.0 - hid) * 0.9 * LAMP, Quat::from_rotation_y(foot.x), LAMP);
        }
    }
    // 마을 끝의 집. 서기의 어머니의 등이 맨 나중에 덮인다.
    let hid = world.covering().map_or(f32::from(u8::from(world.hooded())), |t| supper::hid(t as f32));
    hooded(out, MOTHER, SMALL, 2.6, hid);
    if let Some((at, rot)) = supper::shroud(world) {
        hood(out, at, rot, SMALL);
    }
    worn::fire(out, MOTHER + (FLAME - Vec3::Y * 0.05) * SMALL, 0.16 * (1.0 - hid), 1.0, time, 401);
}

/// 창밖: 기중기가 멈춘 성과, 그 밑 골짜기에 등을 켠 마을과 산. 창턱에 가려 가까운 바닥은 보이지 않는다.
pub fn surround(out: &mut Vec<Instance>) {
    let far = |x: f32, y: f32, z: f32| AXIS + Vec3::new(x, y, z);
    put(out, VilYard, far(0.0, LOW, -110.0), Quat::IDENTITY, Vec3::new(4.6, 1.0, 4.6));
    for ridge in RIDGES {
        put(out, ridge, far(0.0, LOW - 4.0, -90.0), Quat::from_rotation_y(2.1), Vec3::new(210.0, 78.0, 210.0));
    }
    let (at, way, size) = (far(5.0, 35.0, -172.0), Quat::from_rotation_y(-0.42), 2.9);
    for (x, z, s) in [(0.0, 6.0, 3.4), (-24.0, 2.0, 2.6), (24.0, 4.0, 2.8)] {
        put(out, VilCastleCrag, at.with_y(LOW - 2.0) + Vec3::new(x, 0.0, z), Quat::from_rotation_y(x), Vec3::new(s, 1.0, s));
    }
    for shape in [CastleSouth, CastleNorth, CastleNave, CastleCrane] {
        put(out, shape, at, way, Vec3::splat(size));
    }
    out.push(instance(CastleLights, at, way, Vec3::splat(size), (hex(0xffb878) * 1.0).extend(1.0), GLOW));
    // 마을 끝의 집은 가까이서도 본다.
    put(out, VilCottage, MOTHER + Vec3::new(-0.6, 0.0, -4.6), Quat::from_rotation_y(0.25), Vec3::ONE);
    put(out, VilLamp, MOTHER, Quat::IDENTITY, Vec3::splat(SMALL));
    for n in 0..26u32 {
        let luck = |k: u32| random(n * 19 + k + 14100);
        let (at, lamp) = home(n);
        put(out, [VilHouseFar, VilCottageFar, VilBarnFar, VilCottageFar, VilStableFar][n as usize % 5], at, Quat::from_rotation_y(luck(3) * TAU), Vec3::splat(1.1));
        put(out, VilBoulder, at - Vec3::Y * 4.4, Quat::from_rotation_y(luck(4) * TAU), Vec3::splat(4.6));
        if let Some(foot) = lamp {
            put(out, VilLamp, foot, Quat::IDENTITY, Vec3::splat(LAMP));
        }
    }
    for n in 0..110u32 {
        let luck = |k: u32| random(n * 23 + k + 14900);
        let z = 112.0 + 50.0 * luck(1);
        let at = far(-90.0 + 180.0 * luck(0), slope(z) - 0.4, -z);
        put(out, [VilTreeFar, VilTreeBFar, VilDeadTree][n as usize % 3], at, Quat::from_rotation_y(luck(2) * TAU), Vec3::splat(1.1 + 0.8 * luck(3)));
    }
}

/// 큰 창으로 내다보이지 않는 마을의 집과 나무를 뺀다. 벽에 가려도 그리는 값은 마당만큼 든다. 산과 성은 늘 둔다.
pub fn behind(out: &mut Vec<Instance>, eyes: &[Vec3]) {
    // 어느 집이나 나무도 넘지 않는 반지름.
    const REACH: f32 = 13.0;
    let [_, low, high, half] = WINDOW;
    let pane = AXIS.z - WALL;
    // 마을로 나간 눈은 다 본다.
    if eyes.iter().any(|e| (*e - AXIS).with_y(0.0).length() > WALL - 0.5) {
        return;
    }
    out.retain(|i| {
        let at = i.model.w_axis.truncate();
        let village = at.z < AXIS.z - 50.0 && i.model.x_axis.truncate().length() < 20.0 && ![CastleSouth, CastleNorth, CastleNave, CastleCrane, CastleLights, VilCastleCrag, VilYard].iter().any(|s| *s as u32 == i.shape);
        !village || eyes.iter().any(|eye| {
            let part = (pane - eye.z) / (at.z - eye.z);
            let (through, slack) = (eye.lerp(at, part), 1.0 + REACH * part);
            (through.x - AXIS.x).abs() < half + slack && (low - slack..high + 1.0 + slack).contains(&through.y)
        })
    });
}

/// 밧줄이 풀린 지 `age`(다 떨어질 때까지를 1로 친다)만큼 지난 것이 돈 각. 끝까지 떨어지고 나서 `bounce`만큼 한 번 튀고 멎는다.
fn drop(age: f32, down: f32, bounce: f32) -> f32 {
    if age < 1.0 { down * age * age } else { down + bounce * ((age - 1.0) * 4.2).sin().abs() * (-(age - 1.0) * 1.9).exp() }
}

/// `n`째 위의 계단이 제자리에서 떠 있는 높이. 내려앉으면 0이다.
fn aloft(world: &World, n: usize, t: f32) -> f32 {
    let freed = world.level.floor.as_ref().filter(|f| f.well.leaf == n + 1).and_then(|f| f.well.freed);
    if !world.party.cleared.contains(&LEAVES[n + 1]) || freed.is_some_and(|f| world.tick <= f) {
        return LIFT;
    }
    LIFT - drop(freed.map_or(1e4, |f| (world.tick - f) as f32 + t) / SINK as f32, LIFT, -0.12)
}

/// `n`째 덮개가 열린 각(라디안). 떨어져 돌쩌귀에 매달린 뒤 한 번 튀고 멎는다.
fn hang(world: &World, n: usize, t: f32) -> f32 {
    let fell = world.level.floor.as_ref().filter(|f| f.well.leaf == n).and_then(|f| f.well.fell);
    if !world.party.cleared.contains(&LEAVES[n]) || fell.is_some_and(|f| world.tick <= f) {
        return 0.0;
    }
    drop(fell.map_or(1e4, |f| (world.tick - f) as f32 + t) / FALL as f32, 1.64, 0.34)
}

/// 밥상의 밤이 지난 뒤의 마당. 비가 갠 아침이라 같은 해라도 빛이 맑고, 구름이 얇다.
static MORNING: Weather = Weather {
    tone: Tone { low: [0.520, 0.490, 0.470], high: [0.840, 0.850, 0.890], key: [3.90, 2.95, 2.05], mist: [0.44, 0.42, 0.43], density: 0.0020, wet: 0.95 },
    horizon: [0.74, 0.58, 0.48],
    zenith: [0.130, 0.215, 0.390],
    shade: [0.230, 0.225, 0.280],
    crest: [0.88, 0.68, 0.56],
    glow: [0.50, 0.30, 0.13],
    cover: 0.40,
    wind: 0.7,
    ..WELL
};

/// `mood`의 날씨를 바꾼다. 마당이 제 몫으로 고친 밝기는 그대로 곱한다.
fn wear(mood: &mut Mood, sky: &'static Weather) {
    let part = |own: Vec3, from: [f32; 3], to: [f32; 3]| own / Vec3::from(from) * Vec3::from(to);
    (mood.low, mood.high, mood.key, mood.mist) = (part(mood.low, WELL.tone.low, sky.tone.low), part(mood.high, WELL.tone.high, sky.tone.high), part(mood.key, WELL.tone.key, sky.tone.key), sky.tone.mist.into());
    (mood.density, mood.weather) = (sky.tone.density, Some(sky));
}

/// 이긴 뒤 열린 데로 하늘빛이 든다. 마당 전체가 조금 밝아지고, 열린 자리에서 가까운 위쪽 벽과 발코니일수록 더 밝다.
pub fn daylight(world: &World, t: f32, mood: &mut Mood, lamps: &mut Vec<Lamp>) {
    if world.place() == Place::Well {
        if world.night() {
            wear(mood, &NIGHT);
            if world.asking().is_none() && world.covering().is_none() {
                // 마당에는 등이 많아 얼굴이 읽힌다.
                (mood.low, mood.high) = (mood.low * 5.0, mood.high * 2.2);
                // 상 위의 솥불이 마주 앉은 얼굴들을 비춘다.
                lamps.push(Lamp { at: TABLE.0 + Vec3::new(-1.3, 1.5, 0.0), radius: 7.0, color: hex(0xffb870) * 5.0, seed: 3.0 });
            } else if let Some(t) = world.covering() {
                let hid = supper::hid(t as f32);
                lamps.push(Lamp { at: MOTHER + FLAME * SMALL + Vec3::Z * 0.3, radius: 6.0, color: hex(0xffb060) * (9.0 - 7.5 * hid), seed: 2.0 });
            }
        } else if world.party.cleared.contains(&Place::Keep) {
            wear(mood, &MORNING);
            // 볕이 드는 낮에는 솥불이 곁에 선 사람의 낯빛을 덮지 않는다.
            lamps.iter_mut().filter(|l| l.at.distance(TABLE.0.with_y(0.0) + HEARTH) < 0.1).for_each(|l| l.color *= 0.3);
            // 덮개 넷이 다 열려, 마당이 생기고 처음으로 볕이 상에 닿는다.
            lamps.push(Lamp { at: TABLE.0 + Vec3::new(1.2, 3.4, 1.6), radius: 6.0, color: Vec3::new(1.0, 0.83, 0.58) * 110.0 * hang(world, FOURTH, t).min(1.0), seed: 0.0 });
        }
        if swung(world, t) == 1.0 {
            lamps.push(Lamp { at: sim::well::lamps()[LAST_LAMP] + FLAME, radius: 9.0, color: hex(0xffb060) * 7.0, seed: 18.0 });
        }
        lamps.extend(ROOMS.map(|[a, y]| Lamp { at: spot(15.4, a, y + 1.3), radius: 9.0, color: Vec3::new(1.0, 0.66, 0.32) * 7.0, seed: a }));
    }
    for (n, open) in (0..LEAVES.len()).filter(|_| world.place() == Place::Well).map(|n| (n, hang(world, n, t).min(1.0))).filter(|o| o.1 > 0.0) {
        // 셋째가 열리면 셋째 발코니의 벽에 볕이 바로 든다. 벽이 하얗게 날아가지 않게 둘째의 빛을 거둔다.
        let dark = if world.night() { 0.0 } else { 1.0 };
        let near = [190.0, 190.0 * (1.0 - 0.75 * hang(world, 2, t).clamp(0.0, 1.0)), 15.0, 30.0, 60.0][n] * dark;
        let all = [0.45, 0.45, 0.05, 0.05, 0.25][n] * dark;
        (mood.low, mood.high) = (mood.low * (1.0 + all * open), mood.high * (1.0 + all * open));
        // 다음 덮개의 빛은 한 층 더 내려온다.
        let at = AXIS + Vec3::Y * (CROWN - 14.0 - STOREY * n.min(3) as f32) + turn(SUN) * Vec3::X * (WALL - LEAF * (n + 1) as f32);
        lamps.push(Lamp { at, radius: 44.0, color: Vec3::new(1.0, 0.86, 0.70) * near * open, seed: 0.0 });
    }
}

/// 종추를 내준 당목의 몸과, 편 왼손의 손바닥 위와, 허리에 찬 종추의 가운데. 자리는 기본 자세의 모형 좌표다.
const UNARMED: [Shape; 5] = [DangmokHead, Dangmok, DangmokGear, DangmokHammer, DangmokPlates];
const PALM: Vec3 = Vec3::new(-0.88, 0.70, 0.24);
const CLAPPER: Vec3 = Vec3::new(-0.33, 0.51, -0.34);

/// 진 뒤 종추를 내미는 손이 다 나온 정도. 내밀지 않으면 없다.
fn giving(b: &Boss) -> Option<f32> {
    (b.act == HANDS && b.hp <= 0.0).then(|| (b.ticks as f32 / 26.0).min(1.0)).map(|x| x * x * (3.0 - 2.0 * x))
}

/// 무릎을 꿇은 채 왼손을 앞으로 펴고 고개를 든다.
pub fn offer(b: &Boss, h: &mut Hands) {
    const REACH: &str = include_str!("../assets/folk/dangmok-give.txt");
    static GIVE: LazyLock<Pose> = LazyLock::new(|| read(&kit(Who::Dangmok).bones, REACH, |joint, by| Some((joint.to_owned(), by))));
    if let Some(out) = giving(b) {
        h.pose = h.pose.mix(&GIVE, out);
    }
}

/// `first`부터 그린 몸에서 허리의 종추를 떼고, 펴 든 왼손에 가로로 얹는다.
pub fn hand_over(s: &mut Stage, b: &Boss, look: &Look, first: usize) {
    if giving(b).is_none() {
        return;
    }
    let body = s.out.split_off(first);
    s.out.extend(body.into_iter().filter(|i| i.shape != DangmokClapper as u32));
    // 두 자 넘는 추의 가운데를 손바닥에 놓고 눕힌다. 뼈를 따르지 않게 기본 자세의 모형을 그대로 옮긴다.
    let lay = Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::NEG_Y, b.facing.cross(Vec3::Y).normalize_or(Vec3::X)), look.spot("HandL", PALM));
    s.out.push(Instance { model: lay * Mat4::from_translation(-CLAPPER), ..instance(DangmokClapper, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, Vec3::ONE.extend(1.0), PLAIN) });
}

/// 이긴 뒤 상 뒤에 무릎을 꿇고 앉은 당목. 종추는 내주고 없다. 가까이 온 사람 쪽으로 고개를 돌린다.
pub fn seated(s: &mut Stage, feet: Vec3, near: Option<Vec3>, time: f32) {
    let mut h = Hands { bones: &kit(Who::Dangmok).bones, pose: dangmok::stance("kneel").clone(), rates: [0.0; 2] };
    let breath = (time * 1.6).sin();
    h.size("Chest", 1.0 + breath * 0.004, 1.0 + breath * 0.006, 1.0 + breath * 0.008);
    // 졌을 때와 같은 자세에서 고개를 들고 허리를 폈다. 몸은 +z를 본다.
    let to = near.map_or(Vec3::Z * 9.0, |p| p - feet);
    let side = (to.x.atan2(to.z)).clamp(-0.9, 0.9).to_degrees() * ((6.0 - to.length()) / 2.5).clamp(0.0, 1.0);
    for (joint, up, part) in [("Chest", 7.0 + breath * 0.4, 0.15), ("Neck", 6.0, 0.35), ("Head", 11.0 - breath * 0.4, 0.5)] {
        h.turn(joint, up, side * part, 0.0);
    }
    let at = Mat4::from_rotation_translation(Quat::from_rotation_y(PI), feet + Vec3::Y * dangmok::HIGH);
    Look::new(h.bones, &h.pose, [0.0; 2], at).coat(s, &UNARMED, Vec3::ONE, (PLAIN, DRY));
}

/// 식구가 지니던 것을 마당에 놓는다. 마당의 것과 같은 결로 그려야 화면이 다가가도 비워지지 않는다.
pub(crate) fn lent(out: &mut Vec<Instance>, shape: Shape, at: Vec3, rot: Quat) {
    out.push(Instance { form: SCAN, ..instance(shape, at, rot, Vec3::ONE, Vec3::ONE.extend(1.0), PLAIN) });
}

/// 처진 밧줄.
pub(crate) fn slack(out: &mut Vec<Instance>, from: Vec3, to: Vec3, deep: f32) {
    let parts = (from.distance(to) / 0.5).ceil() as u32;
    let on = |k: u32| { let s = k as f32 / parts as f32; from.lerp(to, s) - Vec3::Y * deep * 4.0 * s * (1.0 - s) };
    (0..parts).for_each(|k| devices::cord(out, CordRope, on(k), on(k + 1), 1.0));
}

fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let rope = |out: &mut Vec<Instance>, from: Vec3, to: Vec3| devices::cord(out, CordRope, from, to, 1.0);
    // 둘째 문의 비계목은 첫 덮개가 떨어질 때 함께 걷힌다.
    if !world.party.cleared.contains(&Place::Roof) {
        put(out, WellBar, AXIS + Vec3::Y * STOREY * 2.0, Quat::IDENTITY, Vec3::ONE);
    }
    // 셋째와 넷째 문의 것은 저마다 마주 보는 자리에 있고, 위의 계단이 내려앉을 때 걷힌다.
    if !world.party.cleared.contains(&Place::Belfry) {
        put(out, WellBar, AXIS + Vec3::Y * STOREY * 3.0, Quat::from_rotation_y(PI), Vec3::ONE);
    }
    if !world.party.cleared.contains(&Place::Glass) {
        put(out, WellBar, AXIS + Vec3::Y * TOP, Quat::IDENTITY, Vec3::ONE);
    }
    // 바닥의 문은 장여가 안에서 올라와 빗장을 들어내고 열어 두었다.
    let keep = world.party.cleared.contains(&Place::Keep);
    put(out, if keep { WellAjar } else { WellShut }, AXIS, Quat::IDENTITY, Vec3::ONE);
    if keep {
        // 이제 지킬 문이 없어 세워 둔 장여의 빗장.
        lent(out, JangyeoBar, AXIS + Vec3::new(-17.45, 0.50, -2.55), Quat::from_rotation_z(0.16));
    }
    // 먼저 떨어진 두 덮개는 뜯어 다섯째 계단을 놓았다.
    let built = world.level.floor.as_ref().is_some_and(|f| f.well.laid[FOURTH - 1]);
    if !built {
        // 첨탑의 문을 막은 널도 그 밤에 걷어 계단에 썼다.
        put(out, WellBar, AXIS + Vec3::Y * STOREY * 5.0, Quat::from_rotation_y(PI), Vec3::ONE);
    }
    stairs(out, world, t);
    gift(out, world, time);
    stock(out, world);
    if keep {
        mason(out);
    }
    lift(out, world, t);
    for k in (0..2).filter(|&k| world.cover(k) == Some(false)) {
        out.push(Instance { form: DRY, ..instance([CoverRound, CoverSquare][k], LAID_OUT[k], Quat::from_rotation_y(0.5 - 1.1 * k as f32), Vec3::splat(1.7), Vec3::ONE.extend(1.0), PLAIN) });
    }
    let sunward = turn(SUN);
    let on = |x: f32, y: f32, z: f32| AXIS + Vec3::Y * (CROWN + y) + sunward * Vec3::new(x, 0.0, z);
    let angles: [f32; 5] = std::array::from_fn(|n| hang(world, n, t));
    let angle = angles[0];
    // 덮개마다의 돌쩌귀와 열린 쪽.
    let mut covers: [(Vec3, Quat); 5] = std::array::from_fn(|n| (on(WALL - LEAF * (n + 1) as f32, 0.0, 0.0), sunward * Quat::from_rotation_z(-angles[n])));
    // 마지막 것은 바깥이 둥근 벽이라 넷째와 같은 들보에서 반대쪽으로 열린다.
    covers[4] = (on(LEAF - WALL - 0.4, 0.0, 0.0), sunward * Quat::from_rotation_z(angles[4] * 0.91));
    for (shape, (hinge, swing)) in [WellCover, WellCoverB, WellCoverC, WellCoverD, WellCoverE].into_iter().zip(covers).skip(if built { 2 } else { 0 }) {
        put(out, shape, hinge, swing, Vec3::ONE);
    }
    let ring = covers[0].0 + covers[0].1 * Vec3::new(LEAF - 1.0, -0.5, 0.0);

    // 두레박에서 도르래 둘을 지나 첫 덮개의 고리까지 한 줄이다.
    let wheel = |out: &mut Vec<Instance>, at: Vec3, spin: f32| put(out, GutWheel, at, sunward * Quat::from_rotation_z(spin), Vec3::splat(0.42));
    let ends = [spot(BUCKET[1], BUCKET[0], CROWN - 0.75), on(WALL - LEAF - 0.6, -1.0, 0.0)];
    let floor = world.level.floor.as_ref();
    if let Some(m) = floor.and_then(|f| f.movers.first()) {
        let block = &world.level.blocks[m.block];
        let top = block.center + Vec3::Y * 2.4;
        for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            devices::cord(out, CordRope, block.center + block.rot * Vec3::new(x * block.half.x * 0.9, 0.3, z * block.half.z * 0.9), top, 0.8);
        }
        rope(out, top, ends[0]);
        if keep {
            // 그렝이에게서 받은 도르래를 두레박의 고리에 끼웠다.
            // 볕뉘가 제 것과 바꾸어 준 다음에는 상 위에서 끝 층을 기다리다, 덮개와 함께 떠난다.
            if world.readied() {
                wheel(out, top, top.y * 1.4);
            } else if world.traded() {
                wheel(out, top, top.y * 1.4);
                let lay = Quat::from_rotation_y(0.9) * Quat::from_rotation_arc(PULLEY_FLAT.normalize(), Vec3::Y);
                lent(out, GrengPulley, TABLE.0 + Vec3::new(-1.35, 0.14, 0.0) - lay * PULLEY_MIDDLE, lay);
            } else {
                lent(out, GrengPulley, top - PULLEY, Quat::IDENTITY);
            }
        }
        // 난간의 줄은 두레박이 매달려 있는 동안에만 팽팽하다. 바닥에 닿으면 넷 모두, 발코니에 닿으면 마주 선 둘이 처져 길을 터 준다.
        let [a, _, half, low, mid] = BUCKET;
        let deck = block.center.y + block.half.y;
        let sag = |gap: f32| 0.03 + 0.78 * (1.0 - (gap / TAUT).clamp(0.0, 1.0));
        let open = world.party.cleared.contains(&Place::Roof) && floor.is_some_and(|f| f.well.fell.is_none_or(|n| world.tick > n.saturating_add(FALL)));
        let on_deck = |x: f32, z: f32, y: f32| block.center.with_y(deck + y) + block.rot * Vec3::new(x, 0.0, z) * (half - 0.08);
        let corners = [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)];
        for (x, z) in corners {
            put(out, VilPost, on_deck(x, z, 0.0), block.rot, Vec3::new(0.55, 0.31, 0.55));
        }
        // 지나가는 발코니의 줄은 처지지 않는다.
        let docked = [mid, TOP].map(|y| if open && floor.is_some_and(|f| f.well.docks()) { (y - deck).abs() } else { TAUT });
        for (n, from) in corners.into_iter().enumerate() {
            let (to, gap) = (corners[(n + 1) % 4], if n == 3 { (deck - low).min(docked[0]).min(docked[1]) } else { deck - low });
            slack(out, on_deck(from.0, from.1, 0.9), on_deck(to.0, to.1, 0.9), sag(gap));
        }
        for (y, docked) in [mid, TOP].into_iter().zip(docked) {
            let gate = [a - 5.4, a + 5.4].map(|a| spot(RIM + 0.2, a, y + 0.92));
            slack(out, gate[0], gate[1], sag(docked));
        }
        ends.iter().take(if built { 1 } else { 2 }).for_each(|at| wheel(out, *at, top.y * 1.4));
    }
    // 빈 두레박을 도로 끌어 올리는 추. 두레박이 내려간 만큼 올라간다. 셋째 덮개에 맨 멈춤줄이 붙들어, 그것이 떨어지기 전에는 둘째 발코니의 높이에서 더 내려가지 못한다.
    let hook = spot(BUCKET[1], WEIGHT, CROWN - 0.75);
    let down = floor.and_then(|f| f.movers.first()).map_or(0.0, |m| TOP - world.level.blocks[m.block].center.y - world.level.blocks[m.block].half.y);
    let load = hook.with_y(4.6 + down);
    rope(out, ends[0], hook);
    rope(out, hook, load);
    wheel(out, hook, -down * 1.4);
    put(out, WellWeight, load, turn(WEIGHT), Vec3::ONE);
    if angles[2] == 0.0 {
        let (top, low) = (covers[2].0 + sunward * Vec3::new(1.2, -0.4, -2.5), load + Vec3::Y * 0.1);
        let [far, long] = [top.distance(low), top.distance(low.with_y(4.6 + TOP - BUCKET[4]))];
        slack(out, low, top, (0.375 * far * (long - far).max(0.0)).sqrt() + 0.05);
    }
    // 빨래는 안마당에 도는 바람에 조금 흔들린다. 줄은 널길을 따라 기운다.
    for (n, (a, shape)) in WASH.into_iter().enumerate() {
        let rise = Mat4::from_cols_array_2d(&[[1.0, a.signum() * STOREY / ((LANDING - WIDE).to_radians() * 13.4), 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]]);
        let sway = 0.06 * (time * 0.9 + n as f32 * 1.9).sin() + 0.03 * (time * 2.1 + n as f32).sin();
        let mut line = instance(shape, spot(13.4, a, walk(a) - 0.72), inward(a), Vec3::ONE, Vec3::splat(1.6).extend(1.0), PLAIN);
        line.model = line.model * rise * Mat4::from_rotation_x(sway);
        out.push(line);
    }
    if !built {
        slack(out, ends[0], ends[1], 0.35);
        rope(out, ends[1], ring);
    }
    // 층의 식구가 놓지 않는 밧줄. 덮개의 끝에서 그 층의 문 옆 말뚝까지 팽팽하다. 놓은 것은 덮개에 매달려 늘어진다.
    for n in 0..5 {
        let [_, y, _] = balcony(n);
        let foot = spot(WALL - 0.35, peg(n), y + 1.0);
        let post = foot + turn(peg(n)) * Vec3::X * 0.4;
        put(out, VilPost, post - (post - foot).normalize() * 0.75, Quat::from_rotation_arc(Vec3::Y, (post - foot).normalize()), Vec3::new(0.8, 0.24, 0.8));
        if built && n < 2 { continue }
        let (hinge, swing) = covers[n];
        let edge = hinge + swing * [Vec3::new(LEAF - 0.6, -0.3, -6.5), Vec3::new(LEAF - 1.0, -0.4, 6.0), Vec3::new(LEAF - 1.0, -0.4, -7.0), Vec3::new(LEAF - 1.0, -0.4, 6.0), Vec3::new(1.2 - LEAF, -0.4, 0.0)][n];
        // 마지막 것은 넷째 발코니 위라 짧게 늘어진다.
        if angles[n] == 0.0 { rope(out, foot, edge) } else { rope(out, edge, edge - Vec3::Y * if n == 4 { 4.0 } else { 9.0 }) }
    }

    for (n, at) in lamps().into_iter().enumerate().filter(|(n, _)| *n != LAST_LAMP || swung(world, t) == 1.0) {
        worn::fire(out, at + FLAME - Vec3::Y * 0.05, 0.22, 1.0, time, n as u32 * 7);
    }
    // 불은 솥 밑의 둘레로만 샌다. 국물 위로 솟지 않는다.
    for k in 0..7u32 {
        let q = k as f32 / 7.0 * TAU;
        worn::fire(out, POT + Vec3::new(0.34 * q.cos(), 0.10, 0.34 * q.sin()), 0.30, 1.0, time, 90 + k * 5);
    }
    supper::steam(out, time, POT + Vec3::Y * 1.3, 1.4, 7);
    // 첫 문 안의 층계참에 등이 켜져 있다. 마당에 들어서면 가장 먼저 보이는 목적지다.
    fx::sprite(out, lamps()[12] + FLAME, 3.4, (hex(0xffa850), 0.5 * (0.93 + 0.07 * (time * 2.3).sin())), (0, 0.0, 0.0));
    if angles[FOURTH] > 0.5 && !world.night() {
        // 마지막으로 열린 데서 상까지 비스듬히 드는 볕 한 줄기.
        let (top, foot) = (on(WALL - LEAF * 3.5, 0.0, 0.0), TABLE.0);
        for k in 0..36u32 {
            let s = k as f32 / 35.0;
            fx::sprite(out, top.lerp(foot, s), 3.4, (hex(0xffdfae), 0.6 * angles[FOURTH].min(1.0) * (0.35 + 0.65 * s)), (0, 0.0, 0.0));
        }
        for k in 0..40u32 {
            let luck = |n: u32| random(k * 13 + n + 18100);
            let life = (time * 0.04 * (0.6 + luck(0)) + luck(1)).fract();
            let at = foot.lerp(top, 0.16 * (1.0 - life)) + Vec3::new(luck(2) - 0.5, 0.0, luck(3) - 0.5) * 2.6;
            fx::sprite(out, at, 0.035 + 0.03 * luck(4), (hex(0xffe6bc), 0.8 * (life * PI).sin()), (0, 0.0, 0.0));
        }
    }
    if angle > 0.5 {
        // 열린 데로 드는 볕에 먼지가 떠다닌다. 볕은 벽의 맨 위 한 층까지만 닿는다.
        for k in 0..70u32 {
            let luck = |n: u32| random(k * 13 + n + 15300);
            let life = (time * 0.035 * (0.6 + luck(0)) + luck(1)).fract();
            let at = on(WALL - LEAF + 0.5 + 6.0 * luck(2) * (1.0 - life * 0.4) + life * 0.6, -life * STOREY, 18.0 * (luck(3) - 0.5));
            fx::sprite(out, at, 0.10 + 0.08 * luck(4), (hex(0xffd9a0), 0.8 * (life * PI).sin()), (0, 0.0, 0.0));
        }
    }
}

/// 위의 두 계단의 가로대에 밧줄을 맨 각과 거기서 도르래를 단 팔까지의 높이, 그 밧줄이 모이는 높이. `well.py`의 `HUNG`과 같다.
const HUNG: [[[f32; 2]; 4]; 2] = [[[148.0, 5.9], [118.0, 14.4], [76.0, 12.6], [30.0, 5.9]], [[150.0, 5.9], [94.0, 5.9], [72.0, 5.9], [38.0, 5.9]]];
const KNOT: f32 = 5.0;

/// 둘째 발코니의 계단 둘과 셋째 발코니의 계단 둘, 그것을 매단 밧줄. 벽에서 뻗은 팔의 도르래를 지나 벽을 타고 내려와, 덮개의 밧줄과 함께 그 층의 문 옆 말뚝에 매였다.
fn stairs(out: &mut Vec<Instance>, world: &World, t: f32) {
    // 이어지기 전까지 발코니의 끝을 막은 줄. 계단이 놓이면 풀려 바깥 기둥에 늘어진다.
    let gate = |out: &mut Vec<Instance>, side: f32, (at, [middle, half]): (f32, [f32; 2]), low: f32, open: bool| {
        let gate = [-1.0, 1.0].map(|s| spot(middle + s * (half - 0.10), side * at, low));
        gate.iter().for_each(|&foot| put(out, VilPost, foot, turn(side * at), Vec3::new(0.6, 0.34, 0.6)));
        for high in [0.92, 0.50] {
            let [near, far] = gate.map(|at| at + Vec3::Y * high);
            if open { devices::cord(out, CordRope, far, far.with_y(gate[1].y + 0.04), 0.8) } else { slack(out, near, far, 0.05) }
        }
    };
    // 다섯째 계단은 매단 적이 없다. 떨어진 덮개의 널로 밤새 놓았다.
    let built = world.level.floor.as_ref().is_some_and(|f| f.well.laid[FOURTH - 1]);
    for (side, shape) in [(1.0, WellClimb), (-1.0, WellClimbB)] {
        if built {
            put(out, shape, AXIS + Vec3::Y * (TOP + STOREY / 2.0), Quat::IDENTITY, Vec3::ONE);
        }
        gate(out, side, (LANDING + 0.3, INNER), TOP, built);
    }
    for n in 0..2 {
        let up = aloft(world, n, t);
        let held = up == LIFT;
        let low = STOREY * (2 + n) as f32;
        let post = spot(WALL - 0.35, peg(n + 1), low + 1.0);
        let corner = [165.4, 14.6][n];
        let ends = [1.0, -1.0].map(|side| spot(WALL - 0.28, side * corner, low + 4.9));
        let wheel = |out: &mut Vec<Instance>, at: Vec3, a: f32, spin: f32, size: f32| put(out, GutWheel, at, turn(a) * Quat::from_rotation_y(PI / 2.0) * Quat::from_rotation_z(spin), Vec3::splat(size));
        let line = |out: &mut Vec<Instance>, from: Vec3, to: Vec3| slack(out, from, to, if held { 0.05 } else { 0.7 });
        // 벽을 타는 줄은 벽처럼 휜다. 곧게 그으면 벽 쪽의 계단을 꿰뚫는다.
        let along = |out: &mut Vec<Instance>, [a0, y0]: [f32; 2], [a1, y1]: [f32; 2]| {
            let parts = ((a1 - a0).abs() / 6.0).ceil() as u32;
            let sag = if held { 0.05 } else { 0.5 };
            let on = |k: u32| { let s = k as f32 / parts as f32; spot(WALL - 0.16, a0 + (a1 - a0) * s, y0 + (y1 - y0) * s - sag * 4.0 * s * (1.0 - s)) };
            (0..parts).for_each(|k| devices::cord(out, CordRope, on(k), on(k + 1), 1.0));
        };
        // 안쪽과 벽 쪽의 쇠고리가 달린 반지름. 벽을 따라 도는 계단의 것은 널과 벽 사이에 있다.
        let (r, hoops) = if n == 0 { (INNER[0], [INNER[0] - INNER[1] - 0.15, INNER[0] + INNER[1] + 0.15]) } else { (OUTER[0], [OUTER[0] - OUTER[1] - 0.15, WALL - 0.28]) };
        for (k, (side, shape)) in [[(1.0, WellClimb), (-1.0, WellClimbB)], [(1.0, WellReach), (-1.0, WellReachB)]][n].into_iter().enumerate() {
            put(out, shape, AXIS + Vec3::Y * (low + STOREY / 2.0 + up), Quat::IDENTITY, Vec3::ONE);
            let mut last = [side * corner, low + 4.9];
            wheel(out, ends[k], side * corner, 0.0, 0.30);
            let mut hung = HUNG[n];
            hung.sort_by(|p, q| (p[0] - corner).abs().total_cmp(&(q[0] - corner).abs()));
            // 셋째 계단을 매달았던 줄은 다섯째 계단의 길을 가로지르므로, 그것을 놓을 때 걷었다.
            for [a, jib] in hung.into_iter().take(if built && n == 0 { 0 } else { 4 }) {
                let rise = (a - WIDE) / (LANDING - WIDE);
                let foot = low + STOREY * if n == 0 { 1.0 - rise } else { rise };
                let (a, high) = (side * a, foot + LIFT + jib - 0.55);
                let (tip, wall, knot) = (spot(r, a, high), spot(WALL - 0.35, a, high), spot(r, a, foot + up + KNOT));
                wheel(out, tip, a + 90.0, up * 1.4, 0.36);
                wheel(out, wall, a, up * 1.4, 0.30);
                devices::cord(out, CordRope, tip, knot, 1.0);
                for r in hoops {
                    devices::cord(out, CordRope, knot, spot(r, a, foot + up), 0.6);
                }
                line(out, tip, wall);
                along(out, last, [a, high]);
                last = [a, high];
            }
            gate(out, side, if n == 0 { (LANDING + 0.3, INNER) } else { (WIDE - 0.3, OUTER) }, low, up < 0.5);
        }
        line(out, ends[0], ends[1]);
        // 문 옆의 말뚝에 가까운 쪽 끝이다.
        if held {
            devices::cord(out, CordRope, ends[n], post, 1.0);
        } else {
            devices::cord(out, CordRope, ends[n], ends[n] - Vec3::Y * 2.6, 1.0);
        }
    }
    if world.party.cleared.contains(&Place::Belfry) {
        // 이기고 받은 종추. 상에서 보이는 첫 돌계단의 회벽에 걸었다.
        let a = -27.0;
        put(out, WellClapper, spot(INNER[0] - INNER[1] - 0.05, a, 2.7), turn(a) * Quat::from_rotation_y(-PI / 2.0), Vec3::ONE);
    }
}

/// 반짝이 내려와 고쳐 놓은 것. 큰 창의 오른쪽 칸은 이 빠진 유리만 남았다가, 마당의 깨진 창에서 주워 맞춘 조각으로 메워진다. 상에는 같은 조각으로 만든 그의 그릇이 놓인다.
/// 5층을 이기면 그는 거중기의 바구니로 가고, 자리에는 김이 오르는 그릇만 남는다.
fn gift(out: &mut Vec<Instance>, world: &World, time: f32) {
    const LIGHT: f32 = -80.8;
    let (sill, turned) = (spot(WALL + 0.52, LIGHT, 13.6), inward(LIGHT));
    if !world.party.cleared.contains(&Place::Glass) {
        return glass(out, WellTeeth, sill, turned, Vec3::ONE, 0.6, 0.8);
    }
    put(out, WellMendLead, sill, turned, Vec3::ONE);
    glass(out, WellMendGlass, sill, turned, Vec3::ONE, 0.9, 0.72);
    let (at, size) = (TABLE.0 + Vec3::new(2.85, 0.0, 0.12), Vec3::splat(1.5));
    put(out, WellGiftLead, at, Quat::IDENTITY, size);
    glass(out, WellGiftGlass, at, Quat::IDENTITY, size, 0.7, 0.85);
    if world.party.cleared.contains(&Place::Steeple) {
        supper::steam(out, time, at + Vec3::Y * 0.16, 0.9, 11);
    }
}

/// `lamps`에서 끝 층의 문 옆에 선 것.
const LAST_LAMP: usize = 18;

/// 끝 층의 문이 열린 몫. 다 열리면 등이 켜진다.
fn swung(world: &World, t: f32) -> f32 {
    if !world.readied() {
        return 0.0;
    }
    let from = world.level.floor.as_ref().and_then(|f| f.well.swung);
    from.map_or(1.0, |from| sim::camera::smooth(((world.tick as f32 + t - from as f32) / SWING as f32).clamp(0.0, 1.0)))
}

/// 끝 층의 문. 두 문짝 안에 남탑의 비계까지 오르내리는 짐칸이 있고, 그 줄은 문 위의 도르래 둘을 지나 장여가 잡은 물레에 감긴다.
fn lift(out: &mut Vec<Instance>, world: &World, t: f32) {
    let ([a, y], open) = (LAST[0], swung(world, t));
    let (sill, turned) = (spot(WALL, a, y), inward(a));
    let on = |x: f32, y: f32, z: f32| sill + turned * Vec3::new(x, y, z);
    put(out, WellGate, on(-1.27, 0.0, -0.50), turned * Quat::from_rotation_y(1.5 * open), Vec3::new(1.0, 1.0, -1.0));
    put(out, WellGate, on(1.27, 0.0, -0.50), turned * Quat::from_rotation_y(PI - 1.5 * open), Vec3::ONE);
    put(out, WellLift, on(0.0, 0.17, -1.82), turned, Vec3::ONE);
    devices::cord(out, CordRope, on(0.0, 2.80, -1.82), on(0.0, 3.46, -1.82), 1.0);
    let lamp = lamps()[LAST_LAMP];
    put(out, VilLamp, lamp, Quat::from_rotation_y(lamp.x), Vec3::ONE);
    let glow = if open == 1.0 { hex(0xffb060) * 1.8 } else { Vec3::splat(0.05) };
    out.push(instance(VilLampGlass, lamp, Quat::from_rotation_y(lamp.x), Vec3::ONE, glow.extend(1.0), if open == 1.0 { GLOW } else { PLAIN }));
    if !world.party.cleared.contains(&Place::Steeple) {
        return;
    }
    // 물레의 굴대가 벽 쪽으로 눕는다.
    let (foot, way) = (spot(WINCH[1], WINCH[0], y), turn(WINCH[0]));
    let axle = foot + Vec3::Y * 0.80;
    let spin = way * Quat::from_rotation_x(open * 7.0);
    put(out, WellWinch, axle, spin, Vec3::ONE);
    for s in [-0.46, 0.46] {
        put(out, VilPost, foot + way * Vec3::X * s, way, Vec3::new(0.75, 0.23, 0.75));
    }
    put(out, VilPost, foot + way * Vec3::new(-0.62, 0.07, 0.0), way * Quat::from_rotation_z(-PI / 2.0), Vec3::new(0.8, 0.31, 0.8));
    let wheels = [WINCH[0] - 1.2, a].map(|a| (spot(WALL - 0.42, a, y + 4.35), a));
    for (at, a) in wheels {
        put(out, VilPost, at + turn(a) * Vec3::new(0.5, 0.17, 0.0), turn(a) * Quat::from_rotation_z(PI / 2.0), Vec3::new(0.7, 0.17, 0.7));
        put(out, GutWheel, at, turn(a) * Quat::from_rotation_y(PI / 2.0) * Quat::from_rotation_z(open * 7.0), Vec3::splat(0.30));
    }
    devices::cord(out, CordRope, axle + Vec3::Y * 0.15, wheels[0].0, 0.8);
    devices::cord(out, CordRope, wheels[0].0 + Vec3::Y * 0.12, wheels[1].0 + Vec3::Y * 0.12, 0.8);
    devices::cord(out, CordRope, wheels[1].0, wheels[1].0 + turn(a) * Vec3::new(0.7, -0.35, 0.0), 0.8);
}

/// 좌판과 걸대에 내놓은 살림. 산 것은 값패까지 거둔다.
fn stock(out: &mut Vec<Instance>, world: &World) {
    let Some(floor) = &world.level.floor else { return };
    for good in floor.goods.iter().filter(|g| !world.party.has(g.ware)) {
        let hung = matches!(good.ware, Ware::Weapon(_));
        let rot = inward(if hung { RACK[0] } else { STALL[1] });
        let on = |x: f32, y: f32, z: f32| good.pos + rot * Vec3::new(x, y, z);
        let tag = match good.ware {
            Ware::Weapon(weapon) => {
                let first = out.len();
                crate::arms::pair(out, good.pos, rot, weapon);
                // 여러 해 걸려 있던 것이라 날과 자루를 천으로 감싸 두었다. 손잡이와 지팡이의 머리만 때가 탄 채 나와 있다.
                let [sword, staff] = [first, first + 2].map(|n| out[n].model);
                out.remove(first + 1);
                for i in &mut out[first..] {
                    let own = i.color.truncate();
                    (i.form, i.color) = (SCAN, (Vec3::splat(own.element_sum() / 3.0).lerp(own, 0.3) * Vec3::new(0.24, 0.20, 0.16)).extend(1.0));
                }
                // 날은 끝으로 갈수록 등 쪽으로 휜다.
                for (held, low, lean, flat) in [(sword, 0.0, -0.075, PI / 2.0), (staff, -1.68, 0.0, 0.0)] {
                    let model = held * Mat4::from_translation(Vec3::Y * low) * Mat4::from_rotation_x(lean) * Mat4::from_rotation_y(flat) * Mat4::from_scale(Vec3::splat(1.0 / crate::arms::PAIR));
                    out.push(Instance { form: SCAN, model, ..instance(WellWrap, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, Vec3::ONE.extend(1.0), PLAIN) });
                }
                for s in [-0.10, 0.10] {
                    devices::cord(out, CordRope, on(s, 0.66, 0.0), on(0.3 * s, 0.02, 0.0), 0.35);
                }
                on(0.0, -0.40, 0.14)
            }
            ware => {
                lent(out, if ware == Ware::Basket { WellCreel } else { WellLoaf }, good.pos, rot);
                // 상판의 앞 모서리에 건다.
                on(0.0, -0.33, 0.52)
            }
        };
        lent(out, WellTag, tag, rot);
        let price = floor.price(good, &world.party);
        let ink = if world.party.purse < price { 0x8a2416 } else { 0x2a1a0e };
        let first = out.len();
        text(out, &price.to_string(), tag + rot * Vec3::new(0.05, -0.005, 0.0), rot * Vec3::X, 0.15, ink);
        // 글자의 두께는 늘 같아서 패에 얇게 눕힌다.
        out[first..].iter_mut().for_each(|i| *i = Instance { form: PRICED, model: i.model * Mat4::from_scale(Vec3::new(1.0, 1.0, 0.08)), ..*i });
        out.push(Instance { form: PRICED, ..instance(Coin, tag + rot * Vec3::new(-0.125, 0.0, 0.01), rot, Vec3::splat(0.17), Vec3::ONE.extend(1.0), PLAIN) });
    }
}

/// 바닥의 문 곁에 그렝이가 걸터앉은 바위와, 그 옆의 낮은 돌에 놓인 여덟째 그릇.
fn mason(out: &mut Vec<Instance>) {
    put(out, VilBoulder, BOULDER - Vec3::Y * 0.12, Quat::from_rotation_y(0.8), Vec3::new(0.95, 0.80, 0.95));
    let side = BOULDER + Vec3::new(1.05, 0.0, 0.85);
    put(out, VilBoulder, side - Vec3::Y * 0.10, Quat::from_rotation_y(2.3), Vec3::splat(0.42));
    put(out, WellBowl, side + Vec3::Y * 0.36, Quat::from_rotation_y(1.1), Vec3::splat(1.5));
}
/// 그렝이의 모형에서 도르래의 고리가 있는 자리.
pub(crate) const PULLEY: Vec3 = Vec3::new(-0.444, -0.20, -0.68);
/// 상에 눕힐 때 쓰는 그 가운데와, 바퀴의 납작한 쪽.
const PULLEY_MIDDLE: Vec3 = Vec3::new(-0.436, 0.136, -0.731);
const PULLEY_FLAT: Vec3 = Vec3::new(0.909, -0.244, 0.337);

/// 0은 덮개가 떨어져 매달리는 것, 1은 두레박이 풀리는 것, 2는 위의 계단이 내려앉는 것이다.
fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    let p = age / 48.0;
    if p >= 1.0 || n > 2 {
        return;
    }
    let (count, wide, size) = if n == 0 { (26, 11.0, 2.4) } else { (8, 1.6, 0.8) };
    for k in 0..count {
        let luck = |m: u32| random(seed.wrapping_add(k * 11 + m));
        let off = turn(SUN) * Vec3::new((luck(0) - 0.5) * 2.0, 0.0, (luck(1) - 0.5) * 2.0 * wide) - Vec3::Y * p * (1.0 + 4.0 * luck(2));
        fx::puff(out, at + off, size * (0.5 + p), hex(0x5a554b), (seed.wrapping_add(k), p));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 바닥에서는 마을을 그리지 않고, 큰 창 앞과 마을에 나간 눈에는 다 그린다.
    #[test]
    fn the_village_is_drawn_only_through_the_window() {
        let mut all = vec![];
        surround(&mut all);
        let left = |eye: Vec3| { let mut out = all.clone(); behind(&mut out, &[eye]); out.len() };
        assert!(left(AXIS + Vec3::Y * 2.0) < 30);
        assert!(left(Vec3::new(24.0, 16.8, -12.4)) > all.len() * 2 / 5);
        assert_eq!(left(MOTHER + Vec3::new(0.0, 1.5, 3.0)), all.len());
    }
}
