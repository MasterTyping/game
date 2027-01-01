//! 방0 "먹줄 마당"의 모습. 자리와 규칙은 `sim::keep::court`, 모형은 `assets/scans/kee_court.py`가 정한다.
//!
//! 두 장치는 같은 얼개다: 내려간 쪽의 건너편 끝이 걸쇠를 치고, 풀린 추가 떨어지며 도르래 너머의 창살을 끌어 올린다. 추와 창살은 한 줄에 매여 같은 만큼 움직인다.

use std::f32::consts::{FRAC_PI_2, TAU};

use glam::{Mat4, Quat, Vec3};
use sim::World;
use sim::heart::slam::{CATCH, CREAK, LOOSE, SLAM, SNAG};
use sim::keep::court::{AXLE, BANK, EAVES, GATE, GRATES, HALF, HUNG, LANDING, LEDGE, PLANKED, PLATES, SHADOW, SILL, THROW, TILT, part, pivot};
use sim::keep::{AXIS, COURT, beside};
use sim::level::Switch;

use super::{brackets, paved, work_lamp};
use crate::devices;
use crate::fx;
use crate::glass::{beam, boards, rail};
use crate::hall::{Lamp, Mood};
use crate::models::{hex, random};
use crate::render::Instance;
use crate::roof::put;
use crate::shapes::Shape::{self, *};
use crate::sound::{IRON, Note, TAIKO, WIND, WOOD};
use crate::worn;

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[
    (CouCross, "CouCross"),
    (CouLeaf, "CouLeaf"),
    (CouTrip, "CouTrip"),
    (CouWeight, "CouWeight"),
    (CouFace0, "CouFace0"),
    (CouFace1, "CouFace1"),
    (CouBack, "CouBack"),
    (CouCradle, "CouCradle"),
    (CouRoller, "CouRoller"),
    (CouHall, "CouHall"),
    (CouFrame, "CouFrame"),
    (CouPawl, "CouPawl"),
    (CouChalk, "CouChalk"),
];

/// 널의 끝이 치는 걸쇠의 굴대. 가로벽에서 내민 까치발에 얹혔다.
const TRIP: Vec3 = Vec3::new(-9.0, 61.75, 22.2);
/// 매달린 방의 쇠뿔이 치는 걸쇠의 굴대.
const PAWL: Vec3 = Vec3::new(-17.0, 77.6, -21.8);
/// 추의 고리가 매달린 자리와 그 위의 도르래. 가로벽의 것과 회랑의 것.
const HOOKS: [[Vec3; 2]; 2] = [[Vec3::new(-10.68, 71.6, 21.6), Vec3::new(-10.68, 72.9, 21.6)], [Vec3::new(-17.6, 76.6, -17.0), Vec3::new(-17.6, 79.08, -17.0)]];

/// 움직이지 않는 것.
pub fn decor(out: &mut Vec<Instance>) {
    let c = AXIS[COURT];
    for (from, to, roll) in PLATES {
        let (road, first) = (&part(0)[from..=to], out.len());
        paved(out, road, HALF[0]);
        // 돌판은 `sim`의 바닥과 같은 각으로 길의 금을 축으로 기운다.
        for i in &mut out[first..] {
            let at = i.model.w_axis.truncate();
            let (leg, foot) = sim::camera::nearest(road, at);
            let turn = Quat::from_axis_angle((road[leg + 1] - road[leg]).normalize(), roll.to_radians());
            i.model = Mat4::from_translation(foot) * Mat4::from_quat(turn) * Mat4::from_translation(-foot) * i.model;
        }
        brackets(out, COURT, road, HALF[0], 4.2);
    }
    paved(out, &part(1)[..28], HALF[1]);
    brackets(out, COURT, part(1), HALF[1], 4.2);
    // 회랑의 바닥은 널이다. 어귀까지의 턱은 돌이다.
    paved(out, &part(3)[..=EAVES], HALF[2]);
    boards(out, &part(3)[EAVES..], HALF[2] + 0.1);
    brackets(out, COURT, part(3), HALF[2], 3.4);
    let deck = |[[west, east], [north, south]]: [[f32; 2]; 2], y: f32| ([c + Vec3::new(west, y, (north + south) / 2.0), c + Vec3::new(east, y, (north + south) / 2.0)], (south - north) / 2.0);
    let (road, half) = deck(SILL, LEDGE);
    paved(out, &road, half);
    let (road, half) = deck(LANDING, BANK);
    boards(out, &road, half);
    // 마루를 받친 까치발은 난간길의 것에 잇댄다.
    for x in [LANDING[0][0] + 0.5, 0.0, LANDING[0][1] - 0.4] {
        let end = c + Vec3::new(x, BANK - 0.35, LANDING[1][1]);
        beam(out, c + Vec3::new(x, BANK - 0.45, LANDING[1][0]), end, 1.1);
        beam(out, c + Vec3::new(x, 51.3, -21.6), end - Vec3::new(0.0, 0.15, 0.6), 1.0);
    }
    for side in [1.0, -1.0] {
        rail(out, &beside(&part(3)[8..=EAVES], side * (HALF[2] - 0.12)));
    }
    for shape in [CouCross, CouCradle, CouHall, CouFrame] {
        put(out, shape, c, Quat::IDENTITY, Vec3::ONE);
    }
    work_lamp(out, c + GATE_LAMP, Vec3::X);
    work_lamp(out, c + HALL_LAMP, Vec3::X);
    // 찍을 자리를 비추는 등대. 마루의 동쪽 끝에 서서 도는 방 앞까지 팔을 내밀었다.
    let top = Vec3::new(LANDING[0][1] - 0.25, STRIKE_LAMP.y - 0.05, LANDING[1][1] - 0.3);
    let arm = (STRIKE_LAMP - top).with_y(0.0).normalize();
    beam(out, c + top.with_y(BANK - 0.4), c + top + Vec3::Y * 0.4, 0.9);
    beam(out, c + top - arm * 0.6, c + STRIKE_LAMP - Vec3::Y * 0.05, 0.7);
    beam(out, c + top - Vec3::Y * 1.8, c + top.lerp(STRIKE_LAMP, 0.6) - Vec3::Y * 0.1, 0.5);
    work_lamp(out, c + STRIKE_LAMP, arm);
    put(out, CouChalk, c + THROW + Vec3::Y * 0.05, Quat::from_rotation_y(1.25), Vec3::ONE);
    // 널다리의 굴대를 받친 두 들보. 아성의 벽에서 나왔다.
    let (hub, flat, _) = pivot();
    let across = (flat * Vec3::Z).with_y(0.0).normalize();
    for by in [-0.62, 0.62] {
        let low = hub + flat * Vec3::X * by - Vec3::Y * 0.52;
        let (tip, wall) = (low - across * 3.4, low + across * (sim::keep::WALL[0] - (hub - c).with_y(0.0).length() + 0.7));
        beam(out, wall, tip, 1.7);
        beam(out, wall - Vec3::Y * 9.0, tip + across * 1.2 - Vec3::Y * 0.3, 1.4);
    }
    // 걸쇠를 받친 까치발
    beam(out, c + Vec3::new(-11.5, TRIP.y - 0.35, TRIP.z), c + TRIP - Vec3::Y * 0.30 + Vec3::X * 0.4, 0.9);
    beam(out, c + Vec3::new(-11.5, TRIP.y - 2.2, TRIP.z), c + TRIP - Vec3::Y * 0.42, 0.8);
}

/// 매 프레임 그리는 장치.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let Some(floor) = world.level.floor.as_ref() else { return };
    let Some(cradle) = floor.heart.cradles.first() else { return };
    let c = AXIS[COURT];
    let gate = |group: usize| world.level.gates.iter().find(|g| g.group == group && g.block > 0).map_or(0.0, |g| g.t);

    // 널다리와, 그 끝이 치는 걸쇠
    let (hub, flat, _) = pivot();
    let leaf = &floor.sets[floor.fort.court.leaf];
    let (at, rot) = leaf.place(t, (hub, flat * Quat::from_rotation_z(-TILT)));
    put(out, CouLeaf, at, rot, Vec3::ONE);
    let tip = 0.62 - 0.72 * (leaf.was + (leaf.value - leaf.was) * t);
    let arm = Quat::from_rotation_y(-FRAC_PI_2) * Quat::from_rotation_z(-tip);
    put(out, CouTrip, c + TRIP, arm, Vec3::ONE);

    // 방의 네 면과 안벽. 굴대는 그대로이고 방만 돈다.
    let turn = floor.sets[cradle.set].place(t, (c + AXLE, Quat::IDENTITY)).1;
    for n in 0..4 {
        put(out, [CouFace0, CouFace1][n % 2], c + AXLE, turn * Quat::from_rotation_z(n as f32 * FRAC_PI_2), Vec3::ONE);
    }
    put(out, CouBack, c + AXLE, turn, Vec3::ONE);
    let roll = turn.to_axis_angle();
    let angle = roll.0.z.signum() * roll.1;
    for (x, z) in [(-5.87, 1.55), (5.87, 1.55), (-5.87, -4.52), (5.87, -4.52)] {
        put(out, CouRoller, c + AXLE + Vec3::new(x, 53.25 - AXLE.y, z), Quat::from_rotation_z(-angle * 15.5 / 0.76), Vec3::ONE);
    }
    // 굴대 끝에 걸린 등. 방이 굴러도 곧게 드리운다.
    let lantern = c + LANTERN;
    devices::cord(out, CordChain, lantern + Vec3::Y * 0.1, c + AXLE + Vec3::new(0.0, -0.3, -3.35), 0.8);
    worn::fire(out, lantern - Vec3::Y * 0.45, 0.3, 1.0, time, 5);
    put(out, KeeAmber, lantern - Vec3::new(0.0, 0.0, 0.95), Quat::IDENTITY, Vec3::ONE);

    // 쇠뿔이 지나면 걸쇠의 끝이 들리고, 물리면 홈에 앉는다.
    let near = 1.0 - ((angle.rem_euclid(FRAC_PI_2) - FRAC_PI_2 / 1.5).abs() / 0.14).min(1.0);
    let pawl = Quat::from_rotation_z(-0.50 + 0.22 * near.max(gate(HUNG)));
    put(out, CouPawl, c + PAWL, pawl, Vec3::ONE);

    // 창살과 추
    let tails = [c + TRIP + arm * Vec3::new(-1.25, 0.18, 0.0), c + PAWL + pawl * Vec3::new(-1.42, 0.28, 0.0)];
    for (n, group) in [PLANKED, HUNG].into_iter().enumerate() {
        let k = gate(group);
        let drop = k * k * (GATE[1] - 0.3);
        let (foot, [hook, sheave]) = (c + GRATES[n] + Vec3::Y * drop, HOOKS[n].map(|p| c + p));
        put(out, KeeGrate, foot, Quat::from_rotation_y(FRAC_PI_2), Vec3::new([1.0, 0.76][n], 1.0, 1.0));
        put(out, CouWeight, hook - Vec3::Y * drop, Quat::from_rotation_y([FRAC_PI_2, 0.0][n]), Vec3::ONE);
        devices::cord(out, CordChain, hook - Vec3::Y * (drop + 0.05), sheave, 1.6);
        // 추에서 도르래를 넘어 창살의 머리까지 한 줄이다.
        let over = if n == 0 { c + Vec3::new(-11.7, 73.0, sheave.z - c.z) } else { c + GRATES[1].with_y(sheave.y) };
        devices::cord(out, CordChain, sheave, over, 1.6);
        if n == 1 {
            devices::cord(out, CordChain, over, foot + Vec3::Y * 4.7, 1.6);
        }
        // 추를 붙들고 있던 걸쇠의 줄. 풀리면 늘어진다.
        let latch = if n == 0 { hook + Vec3::new(-0.5, 0.1, -0.2) } else { sheave - Vec3::new(0.55, 0.0, 0.0) };
        devices::cord(out, CordRope, tails[n], latch, 0.8);
    }
    // 혼자면 난간길에 선 그림자가 낮은 쪽 고리에 줄을 걸어 당긴다.
    if world.shade().is_some() && (cradle.caught() || cradle.speed != 0.0 && cradle.angle.rem_euclid(FRAC_PI_2) > 0.8) {
        let ring = |n: usize| c + AXLE + turn * Vec3::new([-9.3, 9.3][n & 1], [-9.3, 9.3][n >> 1], 1.2);
        let low = (0..4).map(ring).filter(|r| r.x < c.x - 5.0).min_by(|a, b| a.y.total_cmp(&b.y));
        if let Some(low) = low {
            devices::cord(out, CordRope, c + SHADOW + Vec3::new(-0.4, 1.25, -0.35), low, 1.1);
        }
    }
}

/// 첫 창살 곁의 작업등이 벽에 박힌 자리. 첫 장치가 여는 문과 그 추를 비춘다.
const GATE_LAMP: Vec3 = Vec3::new(-11.4, 67.6, 22.2);
/// 회랑의 추틀에 박힌 작업등. 창살과, 그것을 끌어 올리며 내려오는 추를 비춘다.
const HALL_LAMP: Vec3 = Vec3::new(-17.38, 70.9, -17.93);
/// 굴대 끝에 걸린 등이 매달린 자리.
const LANTERN: Vec3 = Vec3::new(0.0, AXLE.y - 1.5, AXLE.z - 3.35);

/// 찍을 자리를 비추는 작업등이 팔에 박힌 자리. 방이 쓸고 가는 데보다 남쪽이다.
const STRIKE_LAMP: Vec3 = Vec3::new(6.4, BANK + 4.4, -20.2);

/// 스위치 `s`에 딸린 이 방의 그림. `age`는 켜진 뒤의 틱이고 꺼져 있으면 없다.
pub fn gear(_: &mut Vec<Instance>, _: &World, _: &Switch, _: Option<f32>, _: f32) {}

/// 이 방의 장치가 바꾸는 빛. 매 프레임 불리고, 방의 날씨에서 처음 값이 온다.
pub fn mood(_: &World, _: f32, _: &mut Mood, glows: &mut Vec<Lamp>) {
    glows.push(Lamp { at: AXIS[COURT] + LANTERN + Vec3::new(0.0, -0.6, 1.6), radius: 17.0, color: hex(0xffb060) * 32.0, seed: 5.0 });
    glows.push(Lamp { at: AXIS[COURT] + STRIKE_LAMP + Vec3::new(1.0, -0.6, -0.8), radius: 13.0, color: hex(0xffb060) * 30.0, seed: 7.0 });
    glows.push(Lamp { at: AXIS[COURT] + HALL_LAMP + Vec3::new(1.8, 0.2, 0.3), radius: 11.0, color: hex(0xffb060) * 20.0, seed: 8.0 });
    glows.push(Lamp { at: AXIS[COURT] + GATE_LAMP + Vec3::new(1.6, 0.3, 0.6), radius: 14.0, color: hex(0xffb060) * 22.0, seed: 6.0 });
}

/// 방의 구역 밖에 보이는 것. `decor`와 달리 방의 자리에서 잘리지 않는다. 아성의 벽과 갱과 밧줄은 `keep::surround`가 이미 그린다.
pub fn beyond(_: &mut Vec<Instance>) {}

/// `Event::Cue(8 * 0 + n)`의 소리.
pub const SOUNDS: [super::Sound; 8] = [
    // 내려찍음: 두꺼운 널이 울리고 이음이 삐걱인다.
    (0.6, &[Note::new(&TAIKO, 0.0, 0.5, 70.0, 38.0, 1.0), Note::new(&WOOD, 0.02, 0.2, 180.0, 90.0, 0.8), Note::new(&WOOD, 0.12, 0.3, 120.0, 84.0, 0.4)]),
    // 걸쇠가 물리고, 풀린 추가 떨어지며 사슬이 창살을 감아 올린다.
    (0.55, &[Note::new(&IRON, 0.0, 0.25, 220.0, 210.0, 1.0), Note::new(&TAIKO, 0.02, 0.3, 82.0, 55.0, 0.8), Note::new(&IRON, 0.18, 0.07, 480.0, 460.0, 0.4), Note::new(&IRON, 0.30, 0.07, 510.0, 490.0, 0.4), Note::new(&IRON, 0.42, 0.07, 490.0, 470.0, 0.4), Note::new(&TAIKO, 0.60, 0.3, 96.0, 58.0, 0.7)]),
    // 굴대가 풀려 큰 나무가 앓는 소리를 내며 돈다.
    (0.4, &[Note::new(&WOOD, 0.0, 0.5, 150.0, 82.0, 1.0), Note::new(&WIND, 0.03, 0.7, 180.0, 90.0, 0.6), Note::new(&WOOD, 0.35, 0.4, 118.0, 74.0, 0.6)]),
    // 살살 밟힘: 한 번 삐걱거린다.
    (0.3, &[Note::new(&WOOD, 0.0, 0.18, 140.0, 105.0, 1.0), Note::new(&IRON, 0.06, 0.2, 260.0, 235.0, 0.35)]),
    // 헛걸림: 녹슨 쇠만 둔하게 물린다.
    (0.4, &[Note::new(&IRON, 0.0, 0.16, 130.0, 104.0, 1.0), Note::new(&WOOD, 0.03, 0.2, 110.0, 70.0, 0.8)]),
    super::QUIET,
    super::QUIET,
    super::QUIET,
];

/// `Event::Cue(8 * 0 + n)`이 난 자리에 피는 빛. `n`은 0에서 7까지다.
pub fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    let part = age / 44.0;
    if part >= 1.0 {
        return;
    }
    let dust = Vec3::new(0.40, 0.35, 0.29);
    match n {
        // 찍은 사람이 가려지지 않게 먼지는 몸에서 비켜난 둘레로 낮게 퍼진다.
        SLAM => (0..8).for_each(|k| {
            let way = Quat::from_rotation_y(k as f32 * TAU / 8.0) * Vec3::X;
            fx::puff(out, at + way * (1.7 + 1.6 * part.sqrt()) + Vec3::Y * 0.1, 0.7, dust, (seed + k, part));
            fx::rubble(out, at + way * 0.9, age, (1, 0.14), 0x6a5040, seed + k);
        }),
        CATCH => {
            fx::sparks(out, at, age, (18, 6.0), seed);
            fx::rubble(out, at, age, (7, 0.16), 0x6a5040, seed);
        }
        // 이음새마다 묵은 회가루가 흘러내린다.
        LOOSE => (0..7).for_each(|k| {
            let side = Vec3::new(random(seed + k) - 0.5, 0.2 * random(seed + k * 3) - 0.1, 0.3) * 9.0;
            fx::puff(out, at + side - Vec3::Y * 4.0 * part * part, 1.3, dust, (seed + k, part));
        }),
        SNAG | CREAK => fx::rubble(out, at, age, (4, 0.12), 0x6a5040, seed),
        _ => {}
    }
}

/// 사람이 디디는 이 방의 모형. 발밑에 그림이 있는지 재는 시험이 읽는다.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[];

/// 길이 지나지만 `decor`에 발판이 없는 자리: 널다리와, 매달린 방이 도는 자리다. 둘 다 `scene`이 그린다.
#[cfg(test)]
pub fn bare(p: Vec3) -> bool {
    use sim::keep::court::SPAN;
    part(0)[SPAN[0]..=SPAN[1]].iter().any(|q| q.distance(p) < 1.0) || (p - AXIS[COURT] - AXLE).with_z(0.0).length() < 15.6 && (-35.0..-13.0).contains(&(p.z - AXIS[COURT].z))
}
