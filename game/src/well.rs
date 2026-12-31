//! 새 층들을 잇는 우물 마당의 모습. 자리와 부딪히는 것은 `sim::well`이, 모형의 크기는 `assets/scans/well.py`가 정한다.
//!
//! 덮개마다 그 층의 식구가 놓지 않는 밧줄이 매였다. 지면 밧줄을 놓아 덮개가 떨어지고, 첫 덮개의 밧줄은 두레박도 붙들고 있었다.

use std::f32::consts::{PI, TAU};
use std::sync::LazyLock;

use glam::{Mat4, Quat, Vec3};
use sim::World;
use sim::boss::Boss;
use sim::castle::Place;
use sim::folk::Who;
use sim::tale::HANDS;
use sim::well::{AXIS, BENCH, BUCKET, BUNK, CROWN, FALL, INNER, LANDING, LEAF, LEAVES, LIFT, LOGS, PILE, POT, RIM, SINK, STALL, STOREY, SUN, TABLE, TAUT, WALL, WIDE, balcony, lamps, peg, spot, turn};

use crate::dangmok;
use crate::devices;
use crate::folk::{kit, read};
use crate::hall::{Lamp, Mood};
use crate::models::{hex, instance, random};
use crate::puppet::{Hands, Look, Pose, Stage};
use crate::render::{DRY, EARTH, GLOW, Instance, PLAIN};
use crate::roof::{FLAME, RIDGES, put};
use crate::shapes::Shape::{self, *};
use crate::sound::{HISS, Note, TAIKO, WOOD};
use crate::works::Works;
use crate::{fx, worn};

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
];
const _: () = assert!(WellClapper as usize - WellWall0 as usize + 1 == PARTS.len());

pub const WORKS: Works = Works {
    kits: &[(include_bytes!("../assets/scans/well.glb"), PARTS)],
    standing: &[],
    plain: &[],
    jutting: &[],
    scene,
    cue,
    // `sim::well`의 SLAM과 LOOSE와 LAID: 떨어진 덮개가 제 돌쩌귀에 매달려 멎고, 두레박의 도르래가 돌기 시작하고, 매달렸던 셋째 계단이 들보에 내려앉는다.
    sounds: &[
        (0.62, &[Note::new(&HISS, 0.0, 0.5, 420.0, 1200.0, 0.5), Note::new(&TAIKO, 0.0, 0.7, 70.0, 38.0, 1.4), Note::new(&WOOD, 0.02, 0.16, 190.0, 110.0, 1.0), Note::new(&WOOD, 0.24, 0.12, 230.0, 150.0, 0.6)]),
        (0.35, &[Note::new(&WOOD, 0.3, 0.07, 280.0, 210.0, 0.6), Note::new(&WOOD, 0.55, 0.07, 300.0, 220.0, 0.6), Note::new(&WOOD, 0.8, 0.07, 290.0, 215.0, 0.6)]),
        (0.55, &[Note::new(&TAIKO, 0.0, 0.6, 80.0, 42.0, 1.2), Note::new(&WOOD, 0.0, 0.22, 200.0, 110.0, 1.0), Note::new(&WOOD, 0.16, 0.12, 260.0, 160.0, 0.7), Note::new(&WOOD, 0.34, 0.10, 300.0, 190.0, 0.4)]),
    ],
};

/// 솥불의 자리. 상에서 잰다.
pub const HEARTH: Vec3 = Vec3::new(POT.x - TABLE.0.x, 1.2, POT.z - TABLE.0.z);

/// 바람에 도는 빨랫줄(각과 모형), 두레박의 추가 매달린 각, 불 켜진 나무 방의 창(각과 바닥). 방과 홈통의 자리는 `well.py`의 `ORIELS`, `PIPES`와 같다.
const WASH: [(f32, Shape); 6] = [(33.0, WellWashA), (-32.0, WellWashB), (-52.0, WellWashA), (87.0, WellWashB), (108.0, WellWashA), (-104.0, WellWashB)];
const WEIGHT: f32 = 222.0;
const ROOMS: [[f32; 2]; 6] = [[37.0, 15.6], [-46.0, 16.6], [128.0, 21.4], [-124.0, 20.2], [62.0, 26.6], [-50.0, 27.4]];
const SPOUTS: [f32; 5] = [60.0, -64.0, 118.0, -112.0, 163.0];

/// 각 `a`에서 널길의 높이.
fn walk(a: f32) -> f32 {
    STOREY * (1.0 + (a.abs() - WIDE) / (LANDING - WIDE))
}

/// 이정표의 등. 다니는 길을 비켜 벽 가까이 세운다.
pub fn shrine(n: usize, at: Vec3) -> Vec3 {
    [spot(16.4, 172.0, 0.0), spot(16.4, 12.5, STOREY), spot(16.4, 180.0, STOREY * 2.0), spot(16.4, 0.0, STOREY * 3.0)].get(n).copied().unwrap_or(at)
}

pub fn decor(out: &mut Vec<Instance>) {
    let up = |y: f32| AXIS + Vec3::Y * y;
    for (shape, y) in [(WellWall0, 24.0), (WellWall1, 24.0), (WellWall2, 24.0), (WellWall3, 24.0), (WellWindow, 16.0), (WellFloor, 0.0), (WellFlight, 4.0), (WellFlightB, 4.0), (WellWalk, 12.0), (WellWalkB, 12.0), (WellRests, 20.0), (WellRestsB, 20.0)] {
        put(out, shape, up(y), Quat::IDENTITY, Vec3::ONE);
    }
    for (n, shape) in [WellBalconyA, WellBalconyB, WellBalconyC, WellGallery, WellGallery].into_iter().enumerate() {
        let [a, y, _] = balcony(n);
        // 기둥이 땅까지 내려간 둘은 원점이 가운데 높이다.
        put(out, shape, up(if n < 2 { y / 2.0 } else { y }), turn(a), Vec3::ONE);
    }
    put(out, WellCrown, up(CROWN), turn(SUN), Vec3::ONE);

    lived(out);

    let (top, _) = TABLE;
    put(out, WellTable, top.with_y(0.0), Quat::IDENTITY, Vec3::ONE);
    for (n, at) in bowls().into_iter().enumerate() {
        put(out, if n < 2 { WellFull } else { WellBowl }, at, Quat::from_rotation_y(if n % 2 == 0 { 0.4 } else { PI - 0.3 } + 0.35 * n as f32), Vec3::splat(1.5));
    }
    let [r, a] = STALL;
    put(out, WellStall, spot(r - 1.0, a, 0.0), turn(a) * Quat::from_rotation_y(-PI / 2.0), Vec3::ONE);
    put(out, VilCampfire, POT, Quat::IDENTITY, Vec3::ONE);
    put(out, VilPot, POT + Vec3::Y * 0.28, Quat::from_rotation_y(0.7), Vec3::ONE);
    for (at, n) in [(spot(16.3, 196.0, 0.0), 0.0), (spot(16.2, 199.6, 0.0), 2.0), (spot(16.4, -40.0, 0.0), 1.0), (spot(16.2, 38.0, 0.0), 3.0), (spot(15.2, 41.0, 0.0), 4.0)] {
        put(out, VilBarrel, at, Quat::from_rotation_y(n), Vec3::ONE);
    }
    put(out, VilWoodpile, spot(16.2, -152.0, 0.0), turn(-152.0) * Quat::from_rotation_y(PI / 2.0), Vec3::ONE);
    for at in lamps() {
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

/// 상에 놓인 여섯 그릇. 앞의 둘은 아무도 손대지 않았는데 늘 따뜻하다.
fn bowls() -> [Vec3; 6] {
    std::array::from_fn(|n| TABLE.0 + Vec3::new(-2.5 + 2.3 * (n / 2) as f32, 0.0, if n % 2 == 0 { -0.29 } else { 0.29 }))
}

/// 창밖: 기중기가 멈춘 성과, 그 밑 골짜기에 등을 켠 마을과 산. 창턱에 가려 가까운 바닥은 보이지 않는다.
pub fn surround(out: &mut Vec<Instance>) {
    const LOW: f32 = -14.0;
    const LAMP: f32 = 1.9;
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
    // 골짜기는 성 쪽으로 오르막이다.
    let slope = |z: f32| LOW + (z - 85.0).max(0.0) * 0.16;
    for n in 0..26u32 {
        let luck = |k: u32| random(n * 19 + k + 14100);
        let z = 72.0 + 52.0 * luck(2);
        let at = far(-62.0 + 4.8 * n as f32 + 3.0 * luck(0), slope(z), -z);
        put(out, [VilHouse, VilCottage, VilBarn, VilCottage, VilStable][n as usize % 5], at, Quat::from_rotation_y(luck(3) * TAU), Vec3::splat(1.1));
        put(out, VilBoulder, at - Vec3::Y * 4.4, Quat::from_rotation_y(luck(4) * TAU), Vec3::splat(4.6));
        if n % 5 != 3 {
            // 집 앞의 기둥에 건 등이다. 멀어서 크게 세운다.
            let foot = at + Vec3::new(3.0 * (luck(5) - 0.5), 0.0, 6.5);
            put(out, VilLamp, foot, Quat::IDENTITY, Vec3::splat(LAMP));
            out.push(instance(VilLampGlass, foot, Quat::IDENTITY, Vec3::splat(LAMP), (hex(0xffb060) * 2.4).extend(1.0), GLOW));
            fx::sprite(out, foot + FLAME * LAMP, 2.6, (hex(0xffa448), 0.75), (0, 0.0, 0.0));
        }
    }
    for n in 0..110u32 {
        let luck = |k: u32| random(n * 23 + k + 14900);
        let z = 112.0 + 50.0 * luck(1);
        let at = far(-90.0 + 180.0 * luck(0), slope(z) - 0.4, -z);
        put(out, [VilTree, VilTreeB, VilDeadTree][n as usize % 3], at, Quat::from_rotation_y(luck(2) * TAU), Vec3::splat(1.1 + 0.8 * luck(3)));
    }
}

/// 밧줄이 풀린 지 `age`(다 떨어질 때까지를 1로 친다)만큼 지난 것이 돈 각. 끝까지 떨어지고 나서 `bounce`만큼 한 번 튀고 멎는다.
fn drop(age: f32, down: f32, bounce: f32) -> f32 {
    if age < 1.0 { down * age * age } else { down + bounce * ((age - 1.0) * 4.2).sin().abs() * (-(age - 1.0) * 1.9).exp() }
}

/// 셋째 계단이 제자리에서 떠 있는 높이. 내려앉으면 0이다.
fn aloft(world: &World, t: f32) -> f32 {
    let freed = world.level.floor.as_ref().and_then(|f| f.well.freed);
    if !world.party.cleared.contains(&Place::Belfry) || freed.is_some_and(|f| world.tick <= f) {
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

/// 이긴 뒤 열린 데로 하늘빛이 든다. 마당 전체가 조금 밝아지고, 열린 자리에서 가까운 위쪽 벽과 발코니일수록 더 밝다.
pub fn daylight(world: &World, t: f32, mood: &mut Mood, lamps: &mut Vec<Lamp>) {
    if world.place() == Place::Well {
        lamps.extend(ROOMS.map(|[a, y]| Lamp { at: spot(15.4, a, y + 1.3), radius: 9.0, color: Vec3::new(1.0, 0.66, 0.32) * 7.0, seed: a }));
    }
    for (n, open) in (0..LEAVES.len()).filter(|_| world.place() == Place::Well).map(|n| (n, hang(world, n, t).min(1.0))).filter(|o| o.1 > 0.0) {
        (mood.low, mood.high) = (mood.low * (1.0 + 0.45 * open), mood.high * (1.0 + 0.45 * open));
        // 다음 덮개의 빛은 한 층 더 내려온다.
        let at = AXIS + Vec3::Y * (CROWN - 14.0 - STOREY * n as f32) + turn(SUN) * Vec3::X * (WALL - LEAF * (n + 1) as f32);
        lamps.push(Lamp { at, radius: 44.0, color: Vec3::new(1.0, 0.86, 0.70) * 190.0 * open, seed: 0.0 });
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

/// 처진 밧줄.
fn slack(out: &mut Vec<Instance>, from: Vec3, to: Vec3, deep: f32) {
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
    // 셋째 문의 것은 마주 보는 자리에 있고, 셋째 계단이 내려앉을 때 걷힌다.
    if !world.party.cleared.contains(&Place::Belfry) {
        put(out, WellBar, AXIS + Vec3::Y * STOREY * 3.0, Quat::from_rotation_y(PI), Vec3::ONE);
    }
    stairs(out, world, t);
    let sunward = turn(SUN);
    let on = |x: f32, y: f32, z: f32| AXIS + Vec3::Y * (CROWN + y) + sunward * Vec3::new(x, 0.0, z);
    let angle = hang(world, 0, t);
    let hinge = on(WALL - LEAF, 0.0, 0.0);
    let swing = sunward * Quat::from_rotation_z(-angle);
    put(out, WellCover, hinge, swing, Vec3::ONE);
    let ring = hinge + swing * Vec3::new(LEAF - 1.0, -0.5, 0.0);
    let second = (on(WALL - LEAF * 2.0, 0.0, 0.0), sunward * Quat::from_rotation_z(-hang(world, 1, t)));
    put(out, WellCoverB, second.0, second.1, Vec3::ONE);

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
        // 난간의 줄은 두레박이 매달려 있는 동안에만 팽팽하다. 바닥에 닿으면 넷 모두, 발코니에 닿으면 마주 선 둘이 처져 길을 터 준다.
        let [a, _, half, low, high] = BUCKET;
        let deck = block.center.y + block.half.y;
        let sag = |gap: f32| 0.03 + 0.78 * (1.0 - (gap / TAUT).clamp(0.0, 1.0));
        let open = world.party.cleared.contains(&Place::Roof) && floor.is_some_and(|f| f.well.fell.is_none_or(|n| world.tick > n.saturating_add(FALL)));
        let on_deck = |x: f32, z: f32, y: f32| block.center.with_y(deck + y) + block.rot * Vec3::new(x, 0.0, z) * (half - 0.08);
        let corners = [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)];
        for (x, z) in corners {
            put(out, VilPost, on_deck(x, z, 0.0), block.rot, Vec3::new(0.55, 0.31, 0.55));
        }
        let docked = if open { high - deck } else { TAUT };
        for (n, from) in corners.into_iter().enumerate() {
            let (to, gap) = (corners[(n + 1) % 4], if n == 3 { (deck - low).min(docked) } else { deck - low });
            slack(out, on_deck(from.0, from.1, 0.9), on_deck(to.0, to.1, 0.9), sag(gap));
        }
        let gate = [a - 5.4, a + 5.4].map(|a| spot(RIM + 0.2, a, high + 0.92));
        slack(out, gate[0], gate[1], sag(docked));
        ends.iter().for_each(|at| wheel(out, *at, top.y * 1.4));
    }
    // 빈 두레박을 도로 끌어 올리는 추. 두레박이 내려간 만큼 올라간다.
    let hook = spot(BUCKET[1], WEIGHT, CROWN - 0.75);
    let down = floor.and_then(|f| f.movers.first()).map_or(0.0, |m| BUCKET[4] - world.level.blocks[m.block].center.y - world.level.blocks[m.block].half.y);
    let load = hook.with_y(4.6 + down);
    rope(out, ends[0], hook);
    rope(out, hook, load);
    wheel(out, hook, -down * 1.4);
    put(out, WellWeight, load, turn(WEIGHT), Vec3::ONE);
    // 빨래는 안마당에 도는 바람에 조금 흔들린다. 줄은 널길을 따라 기운다.
    for (n, (a, shape)) in WASH.into_iter().enumerate() {
        let rise = Mat4::from_cols_array_2d(&[[1.0, a.signum() * STOREY / ((LANDING - WIDE).to_radians() * 13.4), 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]]);
        let sway = 0.06 * (time * 0.9 + n as f32 * 1.9).sin() + 0.03 * (time * 2.1 + n as f32).sin();
        let mut line = instance(shape, spot(13.4, a, walk(a) - 0.72), inward(a), Vec3::ONE, Vec3::splat(1.6).extend(1.0), PLAIN);
        line.model = line.model * rise * Mat4::from_rotation_x(sway);
        out.push(line);
    }
    slack(out, ends[0], ends[1], 0.35);
    rope(out, ends[1], ring);
    // 층의 식구가 놓지 않는 밧줄. 덮개의 끝에서 그 층의 문 옆 말뚝까지 팽팽하다. 놓은 것은 덮개에 매달려 늘어진다.
    for n in 0..5 {
        let [_, y, _] = balcony(n);
        let foot = spot(WALL - 0.35, peg(n), y + 1.0);
        let post = foot + turn(peg(n)) * Vec3::X * 0.4;
        put(out, VilPost, post - (post - foot).normalize() * 0.75, Quat::from_rotation_arc(Vec3::Y, (post - foot).normalize()), Vec3::new(0.8, 0.24, 0.8));
        if n == 0 {
            let edge = hinge + swing * Vec3::new(LEAF - 0.6, -0.3, -6.5);
            if angle == 0.0 { rope(out, foot, edge) } else { rope(out, edge, edge - Vec3::Y * 9.0) }
        } else if n == 1 {
            let edge = second.0 + second.1 * Vec3::new(LEAF - 1.0, -0.4, 6.0);
            if second.1 == sunward { rope(out, foot, edge) } else { rope(out, edge, edge - Vec3::Y * 9.0) }
        } else {
            let top = on(WALL - LEAF * (n as f32 + 1.0) + LEAF * 0.5, -0.7, if n % 2 == 0 { -7.0 } else { 6.0 });
            rope(out, foot, top);
        }
    }

    for (n, at) in lamps().into_iter().enumerate() {
        worn::fire(out, at + FLAME - Vec3::Y * 0.05, 0.22, 1.0, time, n as u32 * 7);
    }
    // 불은 솥 밑의 둘레로만 샌다. 국물 위로 솟지 않는다.
    for k in 0..7u32 {
        let q = k as f32 / 7.0 * TAU;
        worn::fire(out, POT + Vec3::new(0.34 * q.cos(), 0.10, 0.34 * q.sin()), 0.30, 1.0, time, 90 + k * 5);
    }
    // 솥과, 손대지 않은 두 그릇의 김.
    let steam = |out: &mut Vec<Instance>, at: Vec3, size: f32, seed: u32| {
        for k in 0..5u32 {
            let life = (time * 0.32 + k as f32 / 5.0 + random(seed)).fract();
            let sway = Vec3::new((time * 0.9 + k as f32 * 2.0).sin(), 0.0, (time * 0.7 + k as f32 * 3.0).cos()) * 0.10 * life * size;
            fx::sprite(out, at + Vec3::Y * life * 1.1 * size + sway, (0.22 + 0.5 * life) * size, (hex(0xd8d4cc), 0.20 * (life * PI).sin()), (0, 0.0, 0.0));
        }
    };
    bowls().into_iter().take(2).enumerate().for_each(|(n, at)| steam(out, at + Vec3::Y * 0.12, 0.55, n as u32));
    steam(out, POT + Vec3::Y * 1.3, 1.4, 7);
    // 첫 문 안의 층계참에 등이 켜져 있다. 마당에 들어서면 가장 먼저 보이는 목적지다.
    fx::sprite(out, lamps()[12] + FLAME, 3.4, (hex(0xffa850), 0.5 * (0.93 + 0.07 * (time * 2.3).sin())), (0, 0.0, 0.0));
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

/// 셋째 계단의 가로대에 밧줄을 맨 각과, 그 밧줄이 모이는 높이와, 도르래를 단 팔의 높이. `well.py`의 `HUNG`, `JIB`와 같다.
const HUNG: [f32; 4] = [148.0, 118.0, 76.0, 30.0];
const KNOT: f32 = 5.0;
const JIB: f32 = 5.9;

/// 셋째 계단 둘과 그것을 매단 밧줄. 벽에서 뻗은 팔의 도르래를 지나 벽을 타고 내려와, 덮개의 밧줄과 함께 당목의 문 옆 말뚝에 매였다.
fn stairs(out: &mut Vec<Instance>, world: &World, t: f32) {
    let up = aloft(world, t);
    let held = up == LIFT;
    let post = spot(WALL - 0.35, peg(1), STOREY * 2.0 + 1.0);
    let ends = [165.4, 194.6].map(|a| spot(WALL - 0.28, a, STOREY * 2.0 + 4.9));
    let wheel = |out: &mut Vec<Instance>, at: Vec3, a: f32, spin: f32, size: f32| put(out, GutWheel, at, turn(a) * Quat::from_rotation_y(PI / 2.0) * Quat::from_rotation_z(spin), Vec3::splat(size));
    let line = |out: &mut Vec<Instance>, from: Vec3, to: Vec3| slack(out, from, to, if held { 0.05 } else { 0.7 });
    for (n, (side, shape)) in [(1.0, WellClimb), (-1.0, WellClimbB)].into_iter().enumerate() {
        put(out, shape, AXIS + Vec3::Y * (20.0 + up), Quat::IDENTITY, Vec3::ONE);
        let mut last = ends[n];
        wheel(out, last, [165.4, 194.6][n], 0.0, 0.30);
        for a in HUNG {
            let foot = STOREY * (2.0 + (LANDING - a) / (LANDING - WIDE));
            let (a, high) = (side * a, foot + LIFT + JIB - 0.55);
            let (tip, wall, knot) = (spot(INNER[0], a, high), spot(WALL - 0.35, a, high), spot(INNER[0], a, foot + up + KNOT));
            wheel(out, tip, a + 90.0, up * 1.4, 0.36);
            wheel(out, wall, a, up * 1.4, 0.30);
            devices::cord(out, CordRope, tip, knot, 1.0);
            for s in [-1.0, 1.0] {
                devices::cord(out, CordRope, knot, spot(INNER[0] + s * (INNER[1] + 0.15), a, foot + up), 0.6);
            }
            line(out, tip, wall);
            line(out, last, wall);
            last = wall;
        }
        // 매달려 있는 동안 발코니의 끝을 막은 줄. 계단이 내려앉으면 풀려 바깥 기둥에 늘어진다.
        let gate = [-1.0, 1.0].map(|s| spot(INNER[0] + s * (INNER[1] - 0.10), side * (LANDING + 0.3), STOREY * 2.0));
        gate.iter().for_each(|&at| put(out, VilPost, at, turn(side * LANDING), Vec3::new(0.6, 0.34, 0.6)));
        for high in [0.92, 0.50] {
            let [near, far] = gate.map(|at| at + Vec3::Y * high);
            if up < 0.5 { devices::cord(out, CordRope, far, far.with_y(gate[1].y + 0.04), 0.8) } else { slack(out, near, far, 0.05) }
        }
    }
    line(out, ends[0], ends[1]);
    if held {
        devices::cord(out, CordRope, ends[0], post, 1.0);
    } else {
        devices::cord(out, CordRope, ends[0], ends[0] - Vec3::Y * 2.6, 1.0);
    }
    if world.party.cleared.contains(&Place::Belfry) {
        // 이기고 받은 종추. 상에서 보이는 첫 돌계단의 회벽에 걸었다.
        let a = -27.0;
        put(out, WellClapper, spot(INNER[0] - INNER[1] - 0.05, a, 2.7), turn(a) * Quat::from_rotation_y(-PI / 2.0), Vec3::ONE);
    }
}

/// 0은 덮개가 떨어져 매달리는 것, 1은 두레박이 풀리는 것, 2는 셋째 계단이 내려앉는 것이다.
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
