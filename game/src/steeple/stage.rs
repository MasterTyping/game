//! 방 4 "볕뉘의 무대"의 모습. 자리와 규칙은 `sim::steeple::stage`, 모형은 `assets/scans/ste_stage.py`가 정한다.
//!
//! 짓다 만 첨탑의 둘레에 길의 뼈대가 미리 서 있다. 볕뉘가 걷어 둔 널은 위쪽 마루 밑에 말려 있다가, 자리를 옮길 때 살을 타고 미끄러져 내려와 길이 되고 지나면 도로 감겨 올라간다.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use glam::{Mat3, Quat, Vec3};
use sim::World;
use sim::keep::around;
use sim::level::{Level, Switch};
use sim::steeple::stage::{HATCH, STAGED, STAGING, STORES};
use sim::steeple::{AXIS, RISE, STAGE};
use sim::throne::spire::{COURT, COURT_ROUND, CROWN, LANDING, LANDINGS, PADS, PORCH, RAMP, RAMPS, ROOF, SPIRE};

use super::{EMBER, QUIET, Sound};
use crate::devices::cord;
use crate::fx;
use crate::glass::{self, beam, facing};
use crate::hall::{Lamp, Mood};
use crate::keep::foot::sills;
use crate::models::{hex, instance};
use crate::render::{Instance, PLAIN};
use crate::roof::put;
use crate::shapes::Shape::{self, *};
use crate::sound::{Note, TAIKO, WIND, WOOD};

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[
    (SteCourt, "SteCourt"),
    (SteTower0, "SteTower0"),
    (SteTower1, "SteTower1"),
    (SteTower2, "SteTower2"),
    (SteSpire0, "SteSpire0"),
    (SteSpire1, "SteSpire1"),
    (SteSpire2, "SteSpire2"),
    (SteSpire3, "SteSpire3"),
    (SteSpireGlass, "SteSpireGlass"),
    (SteRib, "SteRib"),
    (SteLand0, "SteLand0"),
    (SteLand1, "SteLand1"),
    (SteLand2, "SteLand2"),
    (SteStore0, "SteStore0"),
    (SteStore1, "SteStore1"),
    (SteStore2, "SteStore2"),
    (SteSpan0, "SteSpan0"),
    (SteSpan1, "SteSpan1"),
    (SteRoof, "SteRoof"),
    (SteWing, "SteWing"),
    (SteWingHatch, "SteWingHatch"),
    (SteLid, "SteLid"),
    (SteSteps, "SteSteps"),
    (SteTurret, "SteTurret"),
    (SteNet, "SteNet"),
];

/// 첨탑의 한 단과 그 맨 밑, 곁탑의 한 단. `ste_stage.py`의 `TIER`와 `tower`의 높이다.
const TIER: f32 = 8.8;
const FOOT: f32 = ROOF - 0.6 - TIER * 3.0;
const COURSE: f32 = 9.0;
/// 첨탑의 낯마다 밑에서 위로 세 단의 모형. 동쪽부터 45도씩 북쪽으로 돈다. 일터의 뒤에는 창이 온다.
const FACES: [[Shape; 3]; 8] = [
    [SteSpire2, SteSpire2, SteSpire0],
    [SteSpire1, SteSpire2, SteSpire2],
    [SteSpire2, SteSpire2, SteSpire0],
    [SteSpire2, SteSpire0, SteSpire2],
    [SteSpire2, SteSpire0, SteSpire1],
    [SteSpire0, SteSpire1, SteSpire2],
    [SteSpire1, SteSpire0, SteSpire0],
    [SteSpire0, SteSpire2, SteSpire1],
];
/// 널 한 칸의 길이와, 밀려 나오는 널이 마루 밑에 숨는 깊이.
const LINK: f32 = 1.03;
const STOWED: f32 = 0.42;
/// 지붕이 넓어지며 들마루가 나오는 거리.
const DRAWN: f32 = 8.0;
/// 그물 한 폭. 규칙의 그물은 마루의 3.9 밑이다.
const NET: [f32; 2] = [6.0, 4.0];
const CAUGHT: f32 = 3.6;

/// 해에 바랜 마루. 벽의 나무보다 밝아 발밑의 붉은 금과 사람이 잘 보인다.
fn bleached(out: &mut Vec<Instance>, shape: Shape, at: Vec3, rot: Quat, size: Vec3) {
    out.push(instance(shape, at, rot, size, Vec3::new(1.65, 1.56, 1.45).extend(1.0), PLAIN));
}

fn flat(a: f32) -> Vec3 {
    around(1.0, a, 0.0)
}

/// 널이 깔릴 살: 널이 말려 있는 위쪽 끝과 아래쪽 끝, 폭. `Stage::pieces`에서 들마루 여덟의 다음 차례와 같다.
fn rails() -> impl Iterator<Item = (Vec3, Vec3, f32)> {
    let pads = PADS.iter().enumerate().map(|(n, (mid, half, _))| match n {
        0 => (Vec3::X * half.x, -Vec3::X * half.x, 2.0 * half.y, *mid),
        3 => (Vec3::new(0.0, -0.02, 1.2 - half.y), Vec3::Z * half.y, 2.0 * half.x, *mid),
        _ => (-Vec3::X * half.x, Vec3::X * half.x, 2.0 * half.y, *mid),
    });
    RAMPS.iter().map(|(from, to, _)| (*to, *from, RAMP)).chain(pads.map(|(a, b, wide, mid)| (mid + a, mid + b, wide)))
}

/// 길을 따라 엮은 널. `part`만큼은 아직 위쪽 마루 밑에 말려 있다.
fn laid(out: &mut Vec<Instance>, [top, foot]: [Vec3; 2], wide: f32, part: f32) {
    let (long, way) = (top.distance(foot), (foot - top).normalize());
    let side = Vec3::Y.cross(way).normalize();
    let rot = Quat::from_mat3(&Mat3::from_cols(side, way.cross(side), way));
    let count = (long / LINK).round();
    for k in 0..count as u32 {
        let s = (k as f32 + 0.5) * long / count - part * (long + 0.5);
        if s > 0.0 {
            // 마루의 테 밑으로 나와 살 위로 올라앉는다.
            let rise = STOWED * (1.0 - s / 1.6).max(0.0) * part.min(0.05) * 20.0;
            let flip = Quat::from_rotation_y(if k % 3 == 0 { 0.0 } else { TAU / 2.0 });
            bleached(out, [SteSpan0, SteSpan1][k as usize % 2], top + way * s - Vec3::Y * rise, rot * flip, Vec3::new(wide / RAMP, 1.0, long / count / LINK));
        }
    }
}

/// 움직이지 않는 것.
pub fn decor(out: &mut Vec<Instance>, _level: &Level) {
    let c = AXIS[STAGE];
    let v = Vec3::new;
    // 곁탑: 회바닥과, 마당까지 내려가는 벽.
    put(out, SteCourt, c + COURT, Quat::IDENTITY, Vec3::ONE);
    for tier in 0..(RISE[STAGE] / COURSE).ceil() as usize {
        for k in 0..18 {
            let kind = if tier > 2 { SteTower2 } else { [SteTower0, SteTower1, SteTower0][(k * 2 + tier) % 3] };
            put(out, kind, c + COURT - Vec3::Y * (0.5 + COURSE * (tier + 1) as f32), Quat::from_rotation_y((k as f32 * 20.0 + tier as f32 * 7.0).to_radians()), Vec3::ONE);
        }
    }
    // 첨탑: 여덟 낯과 여덟 버팀기둥.
    let deep = ((RISE[STAGE] + FOOT) / TIER).ceil() as i32;
    for n in 0..8 {
        let (away, corner) = (flat(45.0 * n as f32), flat(45.0 * n as f32 + 22.5));
        for tier in -deep..3 {
            let y = FOOT + TIER * tier as f32;
            let kind = if tier < 0 { SteSpire3 } else { FACES[n][tier as usize] };
            put(out, kind, c + away * SPIRE + Vec3::Y * y, facing(away), Vec3::ONE);
            put(out, SteRib, c + corner * (SPIRE / 22.5f32.to_radians().cos() - 0.25) + Vec3::Y * y, facing(corner), Vec3::ONE);
            if kind == SteSpire0 {
                // 해는 동쪽에 낮다. 빈 탑 속을 지나온 볕이 그늘진 서쪽의 창으로 샌다.
                let lit = 0.75 - 0.45 * away.x;
                glass::glass(out, SteSpireGlass, c + away * SPIRE + Vec3::Y * y, facing(away), Vec3::ONE, lit, 0.95);
            }
        }
    }
    // 벽에 내민 세 일터와 벽가의 시렁.
    for (n, (at, _)) in LANDINGS.into_iter().enumerate() {
        let away = at.with_y(0.0).normalize();
        let side = away.cross(Vec3::Y);
        bleached(out, [SteLand0, SteLand1, SteLand2][n], c + at, facing(away), Vec3::ONE);
        let shelf = c + away * STORES + Vec3::Y * at.y;
        put(out, [SteStore0, SteStore1, SteStore2][n], shelf, facing(away), Vec3::ONE);
        if n == 1 {
            // 짚을 깐 궤짝마다 실어 올리다 만 유리가 남았다.
            [-3.2, -0.9, 2.9].into_iter().enumerate().for_each(|(k, s)| glass::heap(out, k, shelf + side * s + Vec3::Y * 0.68, facing(away)));
        }
        for s in [-4.0, 0.0, 4.0] {
            beam(out, shelf + side * s - away * 0.7 - Vec3::Y * 1.9, shelf + side * s + away * 0.5 - Vec3::Y * 0.3, 0.7);
        }
        for s in [-0.86, -0.3, 0.3, 0.86] {
            let edge = c + at + side * s * LANDING.x - Vec3::Y * 0.95;
            beam(out, edge - away * 8.6 - Vec3::Y * 8.0, edge + away * 3.6, 1.8);
            beam(out, edge - away * 8.6, edge + away * (LANDING.y - 0.3), 1.6);
            beam(out, edge - away * 8.6 - Vec3::Y * 4.0, edge - away * 2.6, 1.2);
        }
        // 그물은 바깥과 두 옆에 걸렸다. 마루 밑의 팔이 네 귀를 든다.
        let low = at - Vec3::Y * CAUGHT;
        for s in [-9.0, -3.0, 3.0, 9.0] {
            put(out, SteNet, c + low + away * (LANDING.y + 2.1) + side * s, facing(away), Vec3::ONE);
        }
        for s in [-1.0, 1.0] {
            for f in [-4.0, 2.0] {
                put(out, SteNet, c + low + away * f + side * s * (LANDING.x + 2.1), facing(side), Vec3::ONE);
            }
            for f in [-7.0, -1.0, 5.0] {
                arm(out, c + at + away * f + side * s * (LANDING.x - 2.5), side * s, 6.6);
            }
        }
        for s in [-12.0, -6.0, 0.0, 6.0, 12.0] {
            arm(out, c + at + away * (LANDING.y - 2.5) + side * s * 0.92, away, 6.6);
        }
    }
    for a in (0..24).map(|k| 15.0 * k as f32) {
        net(out, c + COURT, flat(a), COURT_ROUND + 3.0, 1.0);
    }
    for a in NETTED {
        net(out, c + Vec3::Y * ROOF, flat(a), CROWN + 10.6, 1.0);
    }
    for (top, foot, wide) in rails() {
        let way = (foot - top).normalize();
        let side = Vec3::Y.cross(way).normalize();
        let drop = Vec3::Y * 0.42;
        for s in [-1.0, 0.0, 1.0] {
            let by = side * s * (wide / 2.0 - 0.45) - drop;
            beam(out, c + top + by, c + foot + by, 1.35);
        }
        for s in [0.18, 0.5, 0.82] {
            let at = c + top.lerp(foot, s) - drop - Vec3::Y * 0.3;
            beam(out, at - side * wide * 0.48, at + side * wide * 0.48, 1.0);
        }
        // 두 끝의 가로대가 길의 옆으로 내밀어 도르래를 인다.
        for end in [top, foot] {
            let at = c + end - Vec3::Y * 0.72;
            beam(out, at - side * (wide / 2.0 + 0.55), at + side * (wide / 2.0 + 0.55), 1.0);
            for s in [-1.0, 1.0] {
                wheel(out, c + end + side * s * (wide / 2.0 + ASIDE) - Vec3::Y * LOW, way);
            }
        }
    }
    props(out);
    // 지붕과, 들마루가 나올 자리의 뼈대.
    bleached(out, SteRoof, c + Vec3::Y * ROOF, Quat::IDENTITY, Vec3::ONE);
    for k in (0..16).filter(|k| !SLID.contains(k)) {
        spoke(out, k, 0.0);
    }
    // 들마루가 나올 자리의 밖에 내민 발판. 끝내 올리지 못한 첨탑에 쓰려던 짐이 그대로 남았다.
    for (n, a) in STAGING.into_iter().enumerate() {
        let (away, at) = (flat(a), c + around(STAGED, a, ROOF));
        for r in [-0.6, 0.55] {
            let (mid, side) = (at + away * r - Vec3::Y * 0.5, away.cross(Vec3::Y) * 5.1);
            beam(out, mid - side, mid + side, 1.2);
        }
        put(out, [SteStore2, SteStore0, SteStore1][n], at, facing(-away), Vec3::ONE);
        if n == 2 {
            [-3.2, -0.9, 2.9].into_iter().enumerate().for_each(|(k, s)| glass::heap(out, k, at - away.cross(Vec3::Y) * s + Vec3::Y * 0.68, facing(-away)));
        }
    }
    // 문간: 층계탑의 밑과 곁탑으로 건너는 널.
    let (sill, [mid, half]) = (c + PORCH[0] - Vec3::Z * 3.3, PORCH);
    for (away, wide, far) in [(Vec3::Z, 7.66, 0.15), (Vec3::NEG_Z, 7.66, 7.0), (Vec3::X, 7.0, 3.83), (Vec3::NEG_X, 7.0, 3.83)] {
        for tier in 1..=(RISE[STAGE] / TIER).ceil() as i32 {
            let foot = sill + away * far - if away.z == 0.0 { Vec3::Z * 3.4 } else { Vec3::ZERO };
            put(out, SteSpire3, foot - Vec3::Y * (TIER * tier as f32 + 0.35), facing(away), Vec3::new(wide / 9.53, 1.0, 1.0));
        }
    }
    let [west, east] = [mid - Vec3::X * half.x, mid + Vec3::X * half.x];
    laid(out, [c + west, c + east], 2.0 * half.z, 0.0);
    laid(out, [c + east, c + east + Vec3::X * 2.6], 5.0, 0.0);
    for z in [-3.3, 0.0, 3.3] {
        beam(out, c + west + v(0.0, -0.45, z), c + east + v(if z == 0.0 { 3.0 } else { 0.0 }, -0.45, z), 1.6);
        beam(out, c + mid + v(-3.0 + z.abs(), -6.5, -3.4), c + mid + v(2.6, -0.6, z), 1.4);
    }
}

/// 널을 끄는 줄이 길의 옆으로 비켜난 거리와 윗면보다 낮은 깊이, 추가 오르내리는 거리. 겹도르래라 추는 널보다 훨씬 조금 움직인다.
const ASIDE: f32 = 0.32;
const LOW: f32 = 0.14;
const SUNK: f32 = 1.7;
/// 들마루를 끄는 도르래가 축에서 떨어진 거리.
const DRAG: f32 = 26.3;

/// 가로대 위에 거꾸로 세운 도르래. `at`이 바퀴의 가운데고 줄은 `way`로 지난다.
fn wheel(out: &mut Vec<Instance>, at: Vec3, way: Vec3) {
    put(out, SteSheave, at - Vec3::Y * 0.50, facing(way.with_y(0.0).normalize()) * Quat::from_rotation_z(PI), Vec3::splat(0.8));
}

/// 바퀴 `at`의 바깥쪽으로 넘어가 매달린 추. `down`만큼 내려가 있다.
fn load(out: &mut Vec<Instance>, at: Vec3, way: Vec3, down: f32) {
    let over = at + way.with_y(0.0).normalize() * 0.24;
    let hook = over - Vec3::Y * (0.55 + SUNK * down);
    cord(out, CordRope, hook, over, 0.8);
    put(out, DruWeight, hook, facing(way.with_y(0.0).normalize()), Vec3::ONE);
}

/// 길의 널을 끄는 것: 두 옆의 줄이 널 끝의 가로대를 문 채 두 끝의 도르래에 걸렸다. 내려올 때는 아래의 추가 내려앉고 걷힐 때는 위의 추가 내려앉는다. 어느 쪽으로 기울지는 볕뉘가 쥔 줄이 정한다.
fn hauled(out: &mut Vec<Instance>, [top, foot]: [Vec3; 2], wide: f32, part: f32, hand: Option<Vec3>) {
    let way = (foot - top).normalize();
    let side = Vec3::Y.cross(way).normalize();
    for s in [-1.0, 1.0] {
        let off = side * s * (wide / 2.0 + ASIDE) - Vec3::Y * (LOW - 0.24);
        cord(out, CordRope, top + off, foot + off, 0.8);
        load(out, top + off - Vec3::Y * 0.24, -way, part);
        load(out, foot + off - Vec3::Y * 0.24, way, 1.0 - part);
        if let Some(hand) = hand {
            cord(out, CordRope, hand, top + off, 0.8);
        }
    }
    let lead = top.lerp(foot, (1.0 - part).clamp(0.02, 0.985)) + Vec3::Y * 0.09;
    beam(out, lead - side * (wide / 2.0 + 0.45), lead + side * (wide / 2.0 + 0.45), 0.55);
}

/// 지붕의 밑에서 밖으로 내민 들보 하나와 다음 들보까지의 띠장. `back`만큼 지붕 밑으로 들어가 낮게 놓여 있다가, 다 나온 다음에 제 높이로 올라앉는다.
fn spoke(out: &mut Vec<Instance>, k: usize, back: f32) {
    let (a, next) = (flat(22.5 * k as f32), flat(22.5 * (k + 1) as f32));
    let under = ROOF - 0.60;
    let c = AXIS[STAGE] - a * back - Vec3::Y * back.min(0.7);
    beam(out, c + a * 11.0 + Vec3::Y * under, c + a * 26.9 + Vec3::Y * under, 1.5);
    wheel(out, c + a * DRAG + Vec3::Y * (ROOF - LOW), a);
    for r in [CROWN + 0.25, 21.0, 24.9] {
        beam(out, c + a * r + Vec3::Y * (under - 0.34), c + next * r + Vec3::Y * (under - 0.34), 1.1);
    }
    if k % 2 == 1 {
        beam(out, c + a * 12.6 + Vec3::Y * (ROOF - 9.0), c + a * 22.6 + Vec3::Y * (under - 0.4), 2.0);
        beam(out, c + a * 12.6 + Vec3::Y * (ROOF - 4.6), c + a * 17.4 + Vec3::Y * (under - 0.3), 1.4);
    }
}

/// 동쪽 일터에서 지붕으로 오르는 길 위의 들보. 눈과 사람 사이를 가로지르므로 들마루와 함께 밀려 나온다.
const SLID: [usize; 5] = [12, 13, 14, 15, 0];

/// 마루 밑에서 그물의 귀로 내민 팔.
fn arm(out: &mut Vec<Instance>, root: Vec3, way: Vec3, long: f32) {
    let tip = root + way * long - Vec3::Y * (CAUGHT - 0.1);
    beam(out, root - Vec3::Y * 1.0, tip, 0.75);
    beam(out, root - way * 0.4 - Vec3::Y * 4.6, tip - way * 2.2 - Vec3::Y * 0.1, 0.6);
    beam(out, root - way * 0.4 - Vec3::Y * 4.8, root - way * 0.4 - Vec3::Y * 0.9, 0.7);
}

/// 지붕의 그물이 늘 걸려 있는 각. 나머지는 길이 지나가거나 동쪽 일터를 내려다보는 화면을 가려, 그 길을 다 쓴 뒤에 편다.
const NETTED: [f32; 9] = [60.0, 75.0, 105.0, 120.0, 150.0, 165.0, 195.0, 210.0, 240.0];
const SPREAD: [f32; 9] = [45.0, 30.0, 15.0, 0.0, -15.0, -30.0, -45.0, -60.0, -75.0];

/// 둥근 마루의 테 밑에 걸린 그물 한 폭과 그 팔. `open`만큼 펼쳐졌다.
fn net(out: &mut Vec<Instance>, mid: Vec3, away: Vec3, r: f32, open: f32) {
    // 접힌 팔은 지붕 밑으로 당겨 두어 오르는 길을 꿰지 않는다.
    let root = mid + away * (r - 3.2 - 7.0 * (1.0 - open)) - Vec3::Y * CAUGHT;
    put(out, SteNet, root + away * (1.0 + NET[1] / 2.0 * open), facing(away), Vec3::new((r + 1.0) * 15f32.to_radians() / NET[0], 1.0, open));
    let side = away.cross(Vec3::Y) * r * 7.5f32.to_radians();
    beam(out, root + side - away * 1.6 - Vec3::Y * 1.6, root + side + away * (0.2 + 5.2 * open), 0.7);
}

/// 길의 뼈대를 받친 버팀목. 첨탑의 버팀기둥과 일터의 밑과 곁탑의 벽에서 나온다.
fn props(out: &mut Vec<Instance>) {
    let c = AXIS[STAGE];
    let v = Vec3::new;
    for (from, to) in [
        // 곁탑에서 서쪽 일터로
        (v(-18.3, -9.0, 32.0), v(-18.3, 0.7, 29.5)),
        (v(-13.7, -9.0, 31.0), v(-13.7, 0.7, 29.5)),
        (v(-18.3, -3.0, 8.0), v(-18.3, 3.2, 19.0)),
        (v(-13.7, -3.0, 8.0), v(-13.7, 3.2, 19.0)),
        // 서쪽 일터에서 북쪽 일터로
        (v(-22.3, -1.6, -8.0), v(-22.3, 8.2, -18.0)),
        (v(-17.7, -1.6, -8.0), v(-17.7, 8.2, -18.0)),
        (v(-9.5, 2.0, -10.0), v(-20.5, 11.0, -27.0)),
        (v(-9.0, 4.0, -23.0), v(-19.5, 11.1, -30.5)),
        // 북쪽 일터에서 동쪽 일터로
        (v(9.5, 2.0, -10.0), v(20.5, 11.0, -27.0)),
        (v(9.0, 4.0, -23.0), v(19.5, 11.1, -30.5)),
        (v(17.7, 9.0, -8.0), v(17.7, 15.2, -18.0)),
        (v(22.3, 9.0, -8.0), v(22.3, 15.2, -18.0)),
        // 동쪽 일터에서 지붕으로
        (v(17.7, 9.0, 8.0), v(17.7, 19.5, 15.5)),
        (v(22.3, 9.0, 8.0), v(22.3, 19.5, 15.5)),
        (v(9.5, 9.0, 10.0), v(18.5, 21.1, 22.5)),
        (v(9.5, 9.0, 10.0), v(22.5, 21.1, 27.0)),
        (v(5.0, 13.0, 12.0), v(11.5, 23.2, 26.6)),
        (v(4.6, 15.0, 12.2), v(4.6, 25.2, 26.6)),
        (v(-4.6, 15.0, 12.2), v(-1.8, 25.2, 26.6)),
    ] {
        beam(out, c + from, c + to, 1.5);
    }
}

/// 매 프레임 그리는 장치: 밀려 나오고 감기는 널과 들마루, 바닥에서 솟은 턱, 이긴 뒤에 열리는 들창.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, _: f32) {
    let floor = world.level.floor.as_ref().expect("층 안이다");
    let c = AXIS[STAGE];
    let won = floor.boss.as_ref().filter(|b| b.hp <= 0.0).map(|b| sim::camera::smooth((b.ticks as f32 / 70.0).min(1.0)));
    let (wings, roads) = floor.stage.pieces.split_at(8);
    let shaken = |p: &sim::arena::Piece, n: usize| if p.shakes() { Vec3::new((time * 71.0 + n as f32).sin(), (time * 93.0).sin(), (time * 83.0).cos()) * 0.05 } else { Vec3::ZERO };
    for (n, p) in wings.iter().enumerate() {
        let rot = Quat::from_rotation_y((11.25 + 45.0 * n as f32).to_radians());
        // 이웃과 번갈아 위아래로 겹쳐 있다가, 다 나온 다음에 제 높이로 올라앉는다.
        let low = (STOWED + 0.20 * (n % 2) as f32) * (p.part * 8.0).min(1.0);
        let at = c + Vec3::Y * (ROOF - low) - rot * Vec3::X * DRAWN * p.part + shaken(p, n);
        bleached(out, if n == 0 { SteWingHatch } else { SteWing }, at, rot, Vec3::ONE);
        if n == 0 {
            let hatch = at + HATCH.with_y(0.0);
            put(out, SteSteps, hatch, Quat::IDENTITY, Vec3::ONE);
            for s in [-1.0, 1.0] {
                bleached(out, SteLid, hatch + Vec3::Z * s * 1.35, Quat::from_rotation_y(s * FRAC_PI_2) * Quat::from_rotation_z(2.0 * won.unwrap_or(0.0)), Vec3::ONE);
            }
        }
    }
    let hand = floor.boss.as_ref().filter(|b| b.awake).map(|b| b.pos + b.facing * 0.5 + Vec3::Y * 0.5);
    for (n, ((top, foot, wide), p)) in rails().zip(roads).enumerate() {
        let off = c + shaken(p, n);
        // 비탈의 널은 볕뉘가 위에서 줄을 풀어 내린다.
        let pays = n < RAMPS.len() && p.phases.contains(&floor.stage.phase) && p.part > 0.0;
        hauled(out, [top + off, foot + off], wide, p.part, hand.filter(|_| pays));
        if p.part < 1.0 {
            laid(out, [top + off, foot + off], wide, p.part);
        }
    }
    // 들마루도 뼈대의 끝에 걸린 추가 끌어낸다.
    for k in 0..16 {
        let (away, p) = (flat(22.5 * k as f32), &wings[k / 2]);
        let back = if SLID.contains(&k) { 10.6 * p.part } else { 0.0 };
        if SLID.contains(&k) {
            spoke(out, k, back);
        }
        let (lip, at) = (c + away * (25.3 - DRAWN * p.part) + Vec3::Y * (ROOF - 0.3), c + away * (DRAG - back) + Vec3::Y * (ROOF - LOW - back.min(0.7)));
        cord(out, CordRope, lip, at + Vec3::Y * 0.24, 0.8);
        load(out, at, away, 1.0 - p.part);
    }
    if wings[0].part < 1.0 {
        SPREAD.iter().for_each(|&a| net(out, c + Vec3::Y * ROOF, flat(a), CROWN + 10.6, 1.0 - wings[0].part));
    }
    sills(out, floor);
    // 층계탑은 눈과 사람 사이에 들면 그리지 않는다. 문의 벽도 같은 때에 걷힌다.
    let door = c + PORCH[0] - Vec3::Z * 3.3;
    let hides = |i: usize| world.players[i].as_ref().is_some_and(|p| {
        let (eye, head) = (world.cameras[i].pose().eye, p.pos + Vec3::Y * 0.6);
        eye.distance(head) < 30.0 && (0..=24).any(|k| { let off = eye.lerp(head, k as f32 / 24.0) - door; off.x.abs() < 5.2 && (-8.6..0.5).contains(&off.z) && (-2.0..16.0).contains(&off.y) })
    });
    if !(0..2).any(hides) {
        put(out, SteTurret, door, Quat::IDENTITY, Vec3::ONE);
    }
    if let Some(open) = won {
        let at = c + HATCH + Vec3::new(0.9, -1.1, 0.0);
        fx::sprite(out, at, 3.2, (hex(EMBER), 0.55 * open), (0, 0.0, 0.0));
    }
}

/// 스위치 `s`에 딸린 이 방의 그림.
pub fn gear(_: &mut Vec<Instance>, _: &World, _: &Switch, _: Option<f32>, _: f32) {}

/// 단계마다 해가 조금씩 세진다. 그늘진 서쪽 일터에는 탑의 창으로 새는 볕이 든다.
pub fn mood(world: &World, _: f32, mood: &mut Mood, glows: &mut Vec<Lamp>) {
    let Some(floor) = world.level.floor.as_ref() else { return };
    mood.key *= match floor.stage.phase { 0..3 => 0.85, 3..6 => 1.0, 6..8 => 1.15, _ => 1.3 };
    let c = AXIS[STAGE];
    glows.push(Lamp { at: c + Vec3::new(-15.5, 11.0, 0.0), radius: 20.0, color: hex(0xffc078) * 30.0, seed: 11.0 });
    if floor.boss.as_ref().is_some_and(|b| b.hp <= 0.0) {
        glows.push(Lamp { at: c + HATCH + Vec3::Y * 0.9, radius: 11.0, color: hex(EMBER) * 15.0, seed: 12.0 });
    }
}

/// 방의 구역 밖에 보이는 것. `decor`와 달리 방의 자리에서 잘리지 않는다. 성과 마을과 산은 `steeple::surround`가 이미 그린다.
pub fn beyond(_: &mut Vec<Instance>) {}

/// `Event::Cue(64 + n)`의 소리.
pub const SOUNDS: [Sound; 8] = [
    // 널이 살을 타고 구른다: 마디마다 덜그럭거리며 점점 빨라진다.
    (0.35, &[Note::new(&WIND, 0.0, 1.3, 150.0, 210.0, 0.5), Note::new(&WOOD, 0.0, 0.16, 170.0, 120.0, 0.8), Note::new(&WOOD, 0.26, 0.14, 190.0, 130.0, 0.7), Note::new(&WOOD, 0.48, 0.14, 176.0, 124.0, 0.7), Note::new(&WOOD, 0.66, 0.12, 200.0, 140.0, 0.6), Note::new(&WOOD, 0.81, 0.12, 184.0, 130.0, 0.6), Note::new(&WOOD, 0.94, 0.1, 210.0, 146.0, 0.5), Note::new(&WOOD, 1.06, 0.1, 196.0, 138.0, 0.5)]),
    // 널의 끝이 턱에 물린다.
    (0.55, &[Note::new(&TAIKO, 0.0, 0.4, 84.0, 46.0, 1.0), Note::new(&WOOD, 0.01, 0.2, 210.0, 104.0, 0.9), Note::new(&WOOD, 0.10, 0.14, 150.0, 92.0, 0.5)]),
    // 들마루 한 쪽이 올라앉는다. 여덟이 잇달아 나므로 짧다.
    (0.45, &[Note::new(&TAIKO, 0.0, 0.22, 98.0, 60.0, 0.9), Note::new(&WOOD, 0.0, 0.14, 240.0, 126.0, 1.0)]),
    QUIET,
    QUIET,
    QUIET,
    QUIET,
    QUIET,
];

/// `Event::Cue(64 + n)`이 난 자리에 피는 빛. `n`은 0에서 7까지다.
pub fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    if n < 3 {
        super::knock(out, at, [0.4, 2.0, 2.6][n as usize], age, seed);
    }
}

/// 시험이 이 방의 길로 치는 모형과, 방이 제 모습으로 이미 그린 바닥이라 널을 깔지 않는 데.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[];
