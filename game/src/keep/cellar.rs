//! 방4 "지하실"의 모습. 자리와 규칙은 `sim::keep::cellar`, 모형은 `assets/scans/kee_cellar.py`가 정한다.
//! 돛천과 들창과 빗장은 `Works`의 틱만으로 움직인다. 말하느라 규칙이 멈춘 동안에도 그 틱은 흐른다.

use std::f32::consts::{FRAC_PI_2, PI};

use glam::{Mat4, Quat, Vec3};
use sim::World;
use sim::folk::Who;
use sim::keep::cellar::{ANTE, BARHEAD, BARS, BEDS, BORE, BORED, CANVAS, CLIMB, EARS, HALF, HALLWAY, HATCH, HIGH, LANDING, LINED, LINTEL, OPENED, OPENING, PORCH, PRIED, RAMP, ROOM, SPIRAL, TOP, UNDER_FLAGS, WELL, WRECK, boarded, gate, lamps, porch};
use sim::keep::tale::{MARKS, RISE, SNAPS, TUB};
use sim::keep::{AXIS, CELLAR, DOOR, beside, turn};
use sim::level::Switch;
use sim::spell::Spell;
use sim::story::Scene;

use super::{bored, panels, paved};

use crate::devices::cord;
use crate::fx;
use crate::glass::{along, beam, boards, facing, rail};
use crate::hall::{Lamp, Mood, Tone};
use crate::models::hex;
use crate::render::Instance;
use crate::roof::put;
use crate::shapes::Shape::{self, *};
use crate::folk::Folk;
use crate::sound::{Effect, IRON, Note, TAIKO, WIND, WOOD};
use crate::weather::Weather;

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[
    (CelMarks, "CelMarks"),
    (CelVeil0, "CelVeil0"),
    (CelVeil1, "CelVeil1"),
    (CelVeil2, "CelVeil2"),
    (CelHeap, "CelHeap"),
    (CelBed, "CelBed"),
    (CelBedFull, "CelBedFull"),
    (CelPeg0, "CelPeg0"),
    (CelPeg1, "CelPeg1"),
    (CelSplints, "CelSplints"),
    (CelStool, "CelStool"),
    (CelTier1, "CelTier1"),
    (CelTier2, "CelTier2"),
    (CelTier3, "CelTier3"),
    (CelSled, "CelSled"),
    (CelRamp, "CelRamp"),
    (CelRail, "CelRail"),
    (CelFrame, "CelFrame"),
    (CelHatch, "CelHatch"),
    (CelLeafL, "CelLeafL"),
    (CelLeafR, "CelLeafR"),
    (CelBar, "CelBar"),
    (CelLime0, "CelLime0"),
    (CelLime1, "CelLime1"),
    (CelLime2, "CelLime2"),
    (CelChunk, "CelChunk"),
    (CelTorch, "CelTorch"),
    (CelStaple, "CelStaple"),
    (CelSprig, "CelSprig"),
    (CelRose, "CelRose"),
    (CelTub, "CelTub"),
];

/// 들창의 틈으로 내다보는 밤. 불가와 등불 말고는 거의 보이지 않는다.
pub static NIGHT: Weather = Weather {
    tone: Tone { low: [0.022, 0.026, 0.036], high: [0.095, 0.120, 0.165], key: [0.10, 0.13, 0.19], mist: [0.008, 0.011, 0.016], density: 0.0065, wet: 1.0 },
    sun: [0.40, 0.78, -0.48],
    far: 620.0,
    horizon: [0.011, 0.014, 0.020],
    zenith: [0.003, 0.004, 0.007],
    shade: [0.007, 0.009, 0.013],
    crest: [0.014, 0.018, 0.026],
    glow: [0.0; 3],
    disc: [0.0; 4],
    rim: [0.40, 0.50, 0.64, 1.0],
    stars: 0.0,
    cover: 0.95,
    wind: 1.2,
    rain: 1.0,
    bolts: false,
};

fn eased(p: f32) -> f32 {
    let p = p.clamp(0.0, 1.0);
    p * p * (3.0 - 2.0 * p)
}

/// 네모난 방의 돌바닥과 널 천장. 자리는 밑둥의 축에서 잰 서쪽과 동쪽, 북쪽과 남쪽 끝이다.
fn chamber(out: &mut Vec<Instance>, [[west, east], [north, south]]: [[f32; 2]; 2], high: f32) {
    let c = AXIS[CELLAR];
    let z = (north + south) / 2.0;
    paved(out, &[c + Vec3::new(west, 0.0, z), c + Vec3::new(east, 0.0, z)], (south - north) / 2.0);
    let count = ((east - west) / 1.0).round();
    for n in 0..count as usize {
        let x = west + (east - west) * (n as f32 + 0.5) / count;
        for k in 0..2 {
            let at = north + (south - north) * (k as f32 + 0.5) / 2.0;
            put(out, if (n + k) % 2 == 0 { GlaPlank0 } else { GlaPlank1 }, c + Vec3::new(x, high + 0.05, at), Quat::from_rotation_y(FRAC_PI_2) * Quat::from_rotation_z(PI), Vec3::new((south - north) / 2.0, 1.0, 2.2));
        }
        if n % 3 == 1 {
            beam(out, c + Vec3::new(x, high - 0.15, north), c + Vec3::new(x, high - 0.15, south), 1.0);
        }
    }
}

/// 돌판 밑에 깐 널. 돌판보다 `UNDER_FLAGS`만큼 낮다.
fn under(out: &mut Vec<Instance>, road: &[Vec3], half: f32) {
    boards(out, &road.iter().map(|p| *p - Vec3::Y * UNDER_FLAGS).collect::<Vec<_>>(), half);
}

/// 침상과 눈금과 비계가 있는 방.
fn sickroom(out: &mut Vec<Instance>) {
    let v = |x: f32, y: f32, z: f32| AXIS[CELLAR] + Vec3::new(x, y, z);
    let [[west, east], [north, south]] = ROOM;
    let edge = RAMP[0] + RAMP[1] + 0.4;
    chamber(out, [[CANVAS + 0.2, east], [ANTE, south]], HIGH);
    chamber(out, [[edge, CANVAS + 0.2], [north, south]], HIGH);
    paved(out, &[v(west + 1.7, 0.0, north), v(west + 1.7, 0.0, CLIMB[0] + 0.4)], 1.7);
    // 돌판은 널을 깐 흙 위에 놓였다. 벌어진 줄눈으로 허공이 아니라 널이 보인다.
    under(out, &[v(west, 0.0, (north + south) / 2.0), v(east, 0.0, (north + south) / 2.0)], (south - north) / 2.0);
    panels(out, v(west, 0.0, north), v(west, 0.0, south), Vec3::X, HIGH);
    panels(out, v(west, 0.0, north), v(CANVAS, 0.0, north), Vec3::Z, HIGH);
    panels(out, v(CANVAS + 0.4, 0.0, ANTE), v(east, 0.0, ANTE), Vec3::Z, HIGH);
    panels(out, v(west, 0.0, south), v(CANVAS, 0.0, south), Vec3::NEG_Z, HIGH);
    panels(out, v(CANVAS + 0.4, 0.0, south), v(east, 0.0, south), Vec3::NEG_Z, HIGH);
    panels(out, v(east, 0.0, ANTE), v(east, 0.0, -28.8), Vec3::NEG_X, HIGH);
    panels(out, v(east, 0.0, -25.2), v(east, 0.0, south), Vec3::NEG_X, HIGH);
    // 굴의 천장이 방보다 낮다. 그 위는 도리로 막았다.
    let stack = |out: &mut Vec<Instance>, from: Vec3, to: Vec3, [low, high]: [f32; 2]| {
        let count = ((high - low) / 0.36).round();
        (0..count as usize).for_each(|n| beam(out, from + Vec3::Y * (low + 0.36 * (n as f32 + 0.5)), to + Vec3::Y * (low + 0.36 * (n as f32 + 0.5)), 1.22));
    };
    stack(out, v(east, 0.0, -28.9), v(east, 0.0, -25.1), [BORE - 0.1, HIGH]);
    // 돛천을 건 어귀의 두 벽과 인방.
    for (from, to) in [(ANTE, OPENING[0]), (OPENING[1], south)] {
        panels(out, v(CANVAS + 0.4, 0.0, from), v(CANVAS + 0.4, 0.0, to), Vec3::X, HIGH);
    }
    for (from, to) in [(north, OPENING[0]), (OPENING[1], south)] {
        panels(out, v(CANVAS, 0.0, from), v(CANVAS, 0.0, to), Vec3::NEG_X, HIGH);
    }
    stack(out, v(CANVAS + 0.2, 0.0, OPENING[0] - 0.4), v(CANVAS + 0.2, 0.0, OPENING[1] + 0.4), [LINTEL, HIGH]);
    for z in OPENING {
        beam(out, v(CANVAS + 0.2, 0.0, z), v(CANVAS + 0.2, LINTEL, z), 1.35);
    }
    // 비탈 위는 마을의 땅까지 나무로 짠 우물이다.
    for (from, to) in [(v(edge, 0.0, north), v(edge, 0.0, south)), (v(west, 0.0, north), v(west, 0.0, south)), (v(west, 0.0, south), v(edge, 0.0, south)), (v(west, 0.0, north), v(edge, 0.0, north))] {
        stack(out, from, to, [HIGH - 0.1, HATCH.y + 0.1]);
    }
    let middle = (west + edge) / 2.0;
    for [a, b] in [[north, HATCH.z - 1.0], [HATCH.z + 1.0, south]] {
        boards(out, &[v(middle, HATCH.y - 0.02, a), v(middle, HATCH.y - 0.02, b)], (edge - west) / 2.0);
    }
    for x in [[west, HATCH.x - 0.95], [HATCH.x + 0.95, edge]] {
        let middle = (x[0] + x[1]) / 2.0;
        boards(out, &[v(middle, HATCH.y - 0.02, HATCH.z - 1.1), v(middle, HATCH.y - 0.02, HATCH.z + 1.1)], (x[1] - x[0]) / 2.0);
    }
    put(out, CelFrame, v(HATCH.x, HATCH.y, HATCH.z), Quat::IDENTITY, Vec3::ONE);
    let foot = v(RAMP[0], 0.0, CLIMB[0]);
    put(out, CelRamp, foot, Quat::IDENTITY, Vec3::ONE);
    put(out, CelRail, foot, Quat::IDENTITY, Vec3::ONE);

    let from_wall = facing(Vec3::NEG_Z);
    put(out, CelMarks, AXIS[CELLAR] + MARKS - Vec3::Z * 0.10, from_wall, Vec3::ONE);
    for (k, x) in BEDS.into_iter().enumerate() {
        put(out, [CelPeg0, CelPeg1][k], v(x, 0.0, south), from_wall, Vec3::ONE);
    }
    put(out, CelStool, v((BEDS[0] + BEDS[1]) / 2.0, 0.0, south - 0.75), Quat::from_rotation_y(0.4), Vec3::ONE);
    put(out, CelSplints, v(CANVAS, 0.0, -30.4), facing(Vec3::NEG_X), Vec3::ONE);
    // 부러진 세 단을 벽에 기대 모아 두었다. 막내가 치우지 못했다.
    let step = (WRECK[1] - WRECK[0]) / 3.0;
    for (n, tier) in [CelTier1, CelTier2, CelTier3].into_iter().enumerate() {
        let spin = Quat::from_rotation_y([0.10, -0.07, 0.05][n]) * Quat::from_rotation_x([-0.10, -0.13, -0.09][n]);
        put(out, tier, v(WRECK[1] - step * (n as f32 + 0.5), 0.0, north + 0.72), spin, Vec3::ONE);
    }
    put(out, CelSled, v(-109.6, 0.0, -24.6), Quat::from_rotation_y(PI - 0.35), Vec3::ONE);
}

/// 말없이 오간 자취. 들어갈 때 왼손의 벽에는 손 닿는 쪽만 반들거리는 밧줄이, 나올 때 보이는 벽에는 해마다 하나씩 새로 그을린 횃불 자국 일곱이 있다.
fn traces(out: &mut Vec<Instance>) {
    let rope: Vec<Vec3> = along(&beside(&BORED[7..], HALF[1] - 0.22), 2.4).into_iter().map(|p| p.0 + Vec3::Y * 1.02).collect();
    for (n, p) in rope.windows(2).enumerate() {
        let sag = p[0].midpoint(p[1]) - Vec3::Y * 0.09;
        cord(out, CordRope, p[0], sag, 0.9);
        cord(out, CordRope, sag, p[1], 0.9);
        let way = (p[1] - p[0]).normalize();
        put(out, CelStaple, p[0] + way.cross(Vec3::Y) * -0.2, facing(way.cross(Vec3::Y)), Vec3::splat(1.0 + 0.05 * (n % 2) as f32));
    }
    for (at, dir) in along(&beside(&BORED[10..38], -HALF[1]), 5.0).into_iter().take(7) {
        put(out, CelTorch, at + Vec3::Y * 1.25, facing(dir.cross(Vec3::NEG_Y)), Vec3::ONE);
    }
}

/// 움직이지 않는 것.
pub fn decor(out: &mut Vec<Instance>) {
    let c = AXIS[CELLAR];
    paved(out, &SPIRAL, HALF[0]);
    rail(out, &beside(&SPIRAL, HALF[0] - 0.1));
    // 디딤길은 벽에 박은 짧은 도리에 얹혔다. 기둥을 세우면 밑의 바퀴를 뚫고 내려온다.
    for (at, _) in along(&SPIRAL, 2.2).into_iter().filter(|(p, _)| p.y > 1.0) {
        let outward = (at - c - WELL).with_y(0.0).normalize();
        let under = at - Vec3::Y * 0.5;
        beam(out, under - outward * (HALF[0] - 0.1), under + outward * 2.2, 1.0);
        beam(out, under - outward * 0.5, under + outward * 1.9 - Vec3::Y * 1.6, 0.7);
    }
    for n in 0..4 {
        for k in 0..8 {
            let (a, y) = (45.0 * k as f32, 10.0 * n as f32);
            // 어귀의 동쪽 귀까지 막게 한 칸을 돌려 세우고, 어귀는 널 천장 위부터 막는다.
            let (a, y, tall) = match (n, k) { (0, 7) => (340.0, y, 1.0), (0, 6) => (a, DOOR, 1.0 - DOOR / 10.0), _ => (a, y, 1.0) };
            if (n, k) != (3, 1) {
                put(out, KeeLining, c + WELL + Vec3::Y * y, turn(a), Vec3::new(8.8 / 13.0, tall, 8.8 / 13.0));
            }
        }
    }
    assert!(TOP == 30.0);
    // 윗문의 문간. 네 벽과 널 바닥, 널 천장이 있고, 그 위는 나선의 속벽이 이어진다.
    let walls = porch();
    let inside = walls.iter().map(|w| w[0]).sum::<Vec3>() / 4.0;
    for [from, to] in walls {
        let ahead = (to - from).cross(Vec3::Y).normalize();
        panels(out, from, to, if ahead.dot(inside - from) > 0.0 { ahead } else { -ahead }, PORCH);
    }
    let (floor, half) = boarded();
    boards(out, &floor, half);
    boards(out, &floor.map(|p| p + Vec3::Y * (PORCH + UNDER_FLAGS)), half);
    put(out, KeeLining, c + WELL + Vec3::Y * (TOP + PORCH), turn(45.0), Vec3::new(8.8 / 13.0, 1.0 - PORCH / 10.0, 8.8 / 13.0));
    chamber(out, HALLWAY, DOOR);
    let v = |x: f32, z: f32| c + Vec3::new(x, 0.0, z);
    let [[west, east], [north, south]] = HALLWAY;
    // 나선의 밑과 앞칸과 두 굴에도 돌판 밑에 널이 있다.
    under(out, &[v(WELL.x - LINED[0], WELL.z), v(WELL.x + LINED[0], WELL.z)], LINED[0]);
    under(out, &[v(west, (north + south) / 2.0), v(east, (north + south) / 2.0)], (south - north) / 2.0);
    under(out, &BORED, HALF[1]);
    under(out, &gate(), HALF[2]);
    panels(out, v(east, north), v(east, south), Vec3::NEG_X, DOOR);
    panels(out, v(west, -24.2), v(west, -19.8), Vec3::X, DOOR);
    panels(out, v(west + 2.0, south), v(-49.3, south), Vec3::NEG_Z, DOOR);
    // 어귀의 귀는 두 쪽에서 다 보인다.
    for ear in EARS {
        let [from, to] = ear.map(|[x, z]| v(x, z));
        let ahead = (to - from).cross(Vec3::Y).normalize();
        panels(out, from + ahead * 0.15, to + ahead * 0.15, ahead, DOOR);
        panels(out, to - ahead * 0.15, from - ahead * 0.15, -ahead, DOOR);
    }
    let lid: Vec<Vec3> = BORED[1..9].iter().map(|p| *p + Vec3::Y * (BORE + 0.2)).collect();
    boards(out, &lid, 2.9);
    // 어귀 위의 인방. 앞칸의 천장이 굴보다 높다.
    for n in 0..3 {
        let y = Vec3::Y * (BORE + 0.35 + 0.42 * n as f32);
        beam(out, v(-56.3, -20.4) + y, v(-54.6, -15.6) + y, 2.0);
    }
    paved(out, &BORED, HALF[1]);
    bored(out, &BORED[6..], HALF[1], BORE);
    paved(out, &gate(), HALF[2]);
    bored(out, &gate()[8..], HALF[2], BORE);
    // 빗장 문 위의 인방.
    for n in 0..4 {
        let y = BARHEAD + 0.18 + 0.36 * n as f32;
        beam(out, v(BARS[0] - 0.3, HALLWAY[1][1] + 0.2) + Vec3::Y * y, v(BARS[1] + 0.3, HALLWAY[1][1] + 0.2) + Vec3::Y * y, 1.22);
    }
    // 인방과 굴의 첫 천장 사이도 널로 덮었다.
    let porch: Vec<Vec3> = gate()[3..11].iter().map(|p| *p + Vec3::Y * (BORE + 0.16)).collect();
    boards(out, &porch, HALF[2] + 0.9);
    // 나선의 빈 가운데에 건 두레박의 도리와 말뚝.
    let middle = c + WELL;
    for z in [-0.35, 0.35] {
        beam(out, middle + Vec3::new(-9.4, TOP + 6.2, z), middle + Vec3::new(9.4, TOP + 6.2, z), 1.2);
    }
    beam(out, STAKE - Vec3::Y * 0.3, STAKE + Vec3::Y * 0.62, 0.7);
    sickroom(out);
    traces(out);
}

/// 매 프레임 그리는 장치.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let works = &world.level.floor.as_ref().expect("층 안이다").fort.cellar;
    // 멈춘 동안에도 틱이 흐르는 것이라 두 틱 사이를 잇는다.
    let since = |n: u32| if n == 0 { 0.0 } else { n as f32 + t };
    // 눈앞의 천장이 비켜 비워져도 하늘이 아니라 그 위의 마루가 보인다.
    let [[west, east], [north, south]] = HALLWAY;
    let over = AXIS[CELLAR] + Vec3::new((west + east) / 2.0, DOOR + 0.6, 0.0);
    boards(out, &[over + Vec3::Z * north, over + Vec3::Z * (south + 0.4)], (east - west) / 2.0);
    canvas(out, since(works.veil));
    barred(out, since(works.pry), time);
    let v = |x: f32, y: f32, z: f32| AXIS[CELLAR] + Vec3::new(x, y, z);
    // 웅크린 힘에 한 번 들썩이고, 두 번째에 손바닥만큼 열린다. 위에 쌓은 장작이 구른다.
    let n = since(works.hatch);
    let lift = if n < 26.0 { 0.05 * (n / 26.0 * PI).sin() } else { 0.05 * eased((n - 26.0) / 8.0) + 0.17 * eased((n - 30.0) / 26.0) };
    let hinge = v(HATCH.x - 0.78, HATCH.y + 0.44, HATCH.z);
    put(out, CelHatch, hinge, Quat::from_rotation_z(lift), Vec3::ONE);
    let roll = eased((n - 30.0) / 40.0);
    for (k, (x, z, far)) in [(0.35, -0.3, 0.0), (0.75, 0.1, 0.0), (1.05, -0.1, 0.55), (1.35, 0.25, 0.9), (0.95, 0.05, 1.4)].into_iter().enumerate() {
        let high = if k == 4 { 0.27 } else { 0.10 };
        let x = x + far * roll;
        // 문 밖으로 구른 것은 땅에 눕는다.
        let y = if x > 1.6 { 0.12 } else { high * (1.0 - 0.6 * roll * f32::from(far > 0.0)) + x * lift.sin() + 0.08 };
        let spin = Quat::from_rotation_y(FRAC_PI_2 + 0.2 * (k as f32 - 2.0) + roll * far * 0.4) * Quat::from_rotation_x(-roll * far * 9.0);
        beam(out, hinge + Vec3::new(x, y, z) - spin * Vec3::X * 0.42, hinge + Vec3::new(x, y, z) + spin * Vec3::X * 0.42, 0.52);
    }
    // 침상. 혼자 온 사람의 짝은 아직 제 것에 누워 있다.
    let asleep = world.sleeper();
    for (k, x) in BEDS.into_iter().enumerate() {
        put(out, if asleep == Some(k) { CelBedFull } else { CelBed }, v(x, 0.0, ROOM[1][1] - 0.14), facing(Vec3::NEG_Z), Vec3::ONE);
    }
    crate::worn::fire(out, candle(), 0.10, 0.9, time, 3);
    lift_tub(out, world);
    if let Some((n, part)) = world.beckons() {
        // 오래 서 있으면 다음 것 곁의 등이 한 번 크게 너울거린다.
        let all = lamps();
        let at = all[all.len() - 1 - n] + crate::roof::FLAME;
        crate::worn::fire(out, at, 0.22 + 0.30 * (part * PI).sin(), 1.0, time, 5);
        fx::sprite(out, at, 2.6, (hex(0xffb25c), 0.7 * (part * PI).sin()), (0, 0.0, 0.0));
    }
    if world.peering() {
        village(out, time);
    }
}

/// 두레박을 묶어 두는 말뚝의 밑.
const STAKE: Vec3 = Vec3::new(AXIS[CELLAR].x - 53.0, 0.0, AXIS[CELLAR].z - 32.4);
/// 돌짐이 매달린 가닥이 두레박에서 비켜난 만큼과, 두 가닥의 길이의 합.
const ACROSS: Vec3 = Vec3::new(-1.35, 0.0, -0.5);
const SPAN: f32 = 26.0;

/// 나선의 빈 가운데로 사람을 올리던 두레박과, 그 무게를 받는 돌짐. 짐이 더 무거워, 말뚝에 맨 끈을 풀면 짐이 내려오고 두레박이 오른다.
fn lift_tub(out: &mut Vec<Instance>, world: &World) {
    let middle = AXIS[CELLAR] + WELL;
    let high = if world.parted() { SPAN - 1.0 } else { world.hoisted().map_or(0.0, |feet| feet.y - middle.y - TUB).max(0.0) };
    let (tub, load) = (middle + Vec3::Y * high, middle + ACROSS + Vec3::Y * (SPAN - high));
    put(out, CelTub, tub, Quat::from_rotation_y(0.3 + 0.03 * high), Vec3::ONE);
    put(out, VilLoad, load, Quat::from_rotation_y(0.4), Vec3::ONE);
    let top = (TOP + 6.2) * Vec3::Y;
    cord(out, CordRope, tub + Vec3::Y * 2.3, middle + top, 1.3);
    cord(out, CordRope, load + Vec3::Y * 0.9, middle + ACROSS + top, 1.3);
    cord(out, CordRope, middle + top, middle + ACROSS + top, 1.3);
    if high < 0.01 {
        cord(out, CordRope, tub + (STAKE - middle).normalize() * 0.55 + Vec3::Y * 0.62, STAKE + Vec3::Y * 0.45, 0.8);
    }
}

/// 들창 위의 마을. 1층의 배치 그대로이고, 들창은 거기 장작더미의 밑이다. 틈으로 내다볼 때만 그린다. 땅에 구멍이 없어 밑에서 보면 들창을 덮는다.
fn village(out: &mut Vec<Instance>, time: f32) {
    let pile = placed(sim::roof::Kind::Woodpile);
    let up = AXIS[CELLAR] + HATCH + PILED;
    put(out, VilYard, up - Vec3::Y * 0.05, Quat::IDENTITY, Vec3::new(1.2, 1.0, 1.2));
    for thing in sim::roof::things().into_iter().filter(|k| (1.0..30.0).contains(&k.at.distance(pile))) {
        put(out, crate::roof::shape(&thing), up + (thing.at - pile), Quat::from_rotation_y(thing.turn), Vec3::ONE);
    }
    // 하늘의 비는 밤하늘에 묻히므로, 불빛을 받는 굵은 줄기를 틈 앞에 따로 내린다.
    for n in 0..180u32 {
        let luck = |k: u32| crate::models::random(n * 13 + k);
        let (far, side) = (1.6 + 9.0 * luck(1), luck(2) * 2.0 - 1.0);
        let drop = (luck(3) + time * (1.7 + 0.5 * luck(4))).fract();
        let at = AXIS[CELLAR] + HATCH + Vec3::new(far, 5.4 - 5.0 * drop, -0.34 * far + side * (0.6 + 0.75 * far));
        fx::trail(out, at, Vec3::new(0.10, -1.0, 0.04), (0.008 + 0.0011 * far, 0.60), (hex(0xa9b6c8) * 0.7, 0.32), n);
    }
    // 우리가 깬 자리의 모닥불은 아직 타고 있다.
    crate::worn::fire(out, up + hearth() + Vec3::Y * 0.25, 0.75, 1.0, time, 11);
    fx::sprite(out, up + hearth() + Vec3::Y * 0.6, 5.0, (hex(0xff9a48), 0.35), (0, 0.0, 0.0));
}

fn placed(kind: sim::roof::Kind) -> Vec3 {
    sim::roof::things().into_iter().find(|k| k.kind == kind).expect("마을에 있는 것").at
}

/// 들창에서 잰, 그 위에 쌓은 장작더미의 가운데. 들창은 더미의 북쪽 끝에 있어 담에 가리지 않고 불가가 보인다.
const PILED: Vec3 = Vec3::new(0.0, 0.4, 0.8);

/// 장작더미에서 잰 모닥불의 자리.
fn hearth() -> Vec3 {
    (placed(sim::roof::Kind::Campfire) - placed(sim::roof::Kind::Woodpile)).with_y(0.0)
}

/// 걸상 위의 촛불.
fn candle() -> Vec3 {
    AXIS[CELLAR] + Vec3::new((BEDS[0] + BEDS[1]) / 2.0, 0.575, ROOM[1][1] - 0.75) + Quat::from_rotation_y(0.4) * Vec3::X * 0.10
}

/// 어귀에 건 돛천. `n`은 건드린 뒤의 틱이다. 삭은 고리가 가운데부터 뜯어져 폭마다 차례로 주저앉는다.
fn canvas(out: &mut Vec<Instance>, n: f32) {
    let top = AXIS[CELLAR] + Vec3::new(CANVAS + 0.2, LINTEL, 0.0);
    let rot = facing(Vec3::NEG_X);
    let wide = (OPENING[1] - OPENING[0]) / 5.0;
    beam(out, top + Vec3::new(-0.24, 0.05, OPENING[0]), top + Vec3::new(-0.24, 0.05, OPENING[1]), 0.3);
    let mut down = 0.0;
    for k in 0..5 {
        let late = [14.0, 5.0, 0.0, 8.0, 19.0][k];
        let age = if n == 0.0 { 0.0 } else { (n - late).max(0.0) / 60.0 };
        let left = 1.0 - (4.2 * age * age / LINTEL).min(1.0);
        down += (1.0 - left) / 5.0;
        if left > 0.03 {
            let at = top + Vec3::new(-0.24, LINTEL * (left - 1.0), OPENING[0] + wide * (k as f32 + 0.5));
            put(out, [CelVeil0, CelVeil1, CelVeil2][k % 3], at, rot * Quat::from_rotation_x(0.5 * (1.0 - left)), Vec3::new(1.0, left * LINTEL / 3.05, 1.0 + 1.5 * (1.0 - left)));
        }
    }
    if down > 0.02 {
        put(out, CelHeap, top - Vec3::Y * LINTEL + Vec3::new(-0.25, 0.0, (OPENING[0] + OPENING[1]) / 2.0), Quat::from_rotation_y(FRAC_PI_2), Vec3::new(1.0, 0.2 + 0.8 * down, 0.4 + 0.6 * down));
    }
}

/// 굳은 빗장 문. `n`은 석회를 깨기 시작한 뒤의 틱이다. 석회가 세 번에 걸쳐 떨어지고, 빗장이 빠져 벽에 기대지고, 두 문짝이 저쪽으로 젖혀진다.
fn barred(out: &mut Vec<Instance>, n: f32, time: f32) {
    let c = AXIS[CELLAR];
    let z = HALLWAY[1][1];
    let swing = eased((n - PRIED as f32 - 14.0) / (OPENED - PRIED - 14) as f32);
    let leaf = |x: f32, by: f32| (c + Vec3::new(x, 0.0, z + 0.12), Quat::from_rotation_y(PI + by * swing));
    for (shape, (at, rot)) in [(CelLeafR, leaf(BARS[0], -1.05)), (CelLeafL, leaf(BARS[1], 1.72))] {
        put(out, shape, at, rot, Vec3::ONE);
    }
    let middle = c + Vec3::new((BARS[0] + BARS[1]) / 2.0, 1.32, z - 0.10);
    // 벗긴 빗장은 왼쪽 벽 밑에 내려놓는다.
    let off = eased((n - PRIED as f32) / 16.0);
    let rest = c + Vec3::new(-51.4, 0.10, z - 0.42);
    let arc = Vec3::new(0.0, 0.0, -0.5 * (off * PI).sin());
    put(out, CelBar, middle.lerp(rest, off) + arc, Quat::from_rotation_y(PI + 0.06 * off) * Quat::from_rotation_x(1.4 * off), Vec3::ONE);
    for (k, shape) in [CelLime0, CelLime1, CelLime2].into_iter().enumerate() {
        let age = (n - [22.0, 2.0, 43.0][k]).max(0.0);
        let drop = 4.9 * (age / 60.0).powi(2);
        if drop < 1.15 {
            put(out, shape, middle - Vec3::Y * drop, Quat::from_rotation_y(PI) * Quat::from_rotation_z(0.25 * drop), Vec3::ONE);
        } else {
            // 떨어진 데 그대로 남은 조각.
            let x = [1.15, 0.0, -1.15][k];
            for m in 0..5 {
                let luck = |i: u32| crate::models::random(m * 7 + k as u32 * 31 + i) - 0.5;
                put(out, CelChunk, (middle + Vec3::new(x + luck(1) * 1.1, 0.0, -0.35 + luck(2) * 0.7)).with_y(0.06), Quat::from_rotation_y(luck(3) * 6.0) * Quat::from_rotation_x(luck(4)), Vec3::splat(0.8 + luck(5)));
            }
        }
        if (0.5..46.0).contains(&age) {
            fx::puff(out, middle + Vec3::new([1.15, 0.0, -1.15][k], -0.2 - 0.02 * age, -0.3), 0.9, hex(0xc9bda0), (k as u32, age / 46.0));
        }
    }
    // 문 뒤의 불빛이 벌어지는 틈으로 샌다.
    if n < OPENED as f32 {
        let glow = 0.30 + 0.05 * (time * 5.0).sin() + swing;
        fx::sprite(out, middle.with_y(c.y + 0.12) + Vec3::Z * 0.1, 0.9, (hex(0xffa84e), 0.4 * glow), (0, 0.0, 0.0));
    }
}

/// 1P의 오른손이 꽃을 쥔 자리와, 꽃을 맞출 줄기의 밑, 손을 뻗은 몫. 줄기는 문지기의 손가락에 있다. 혼자 온 사람이 2P면 1P의 그림자가 건넨다.
pub fn rose(world: &World, folk: &Folk, t: f32) -> Option<(Vec3, Vec3, f32)> {
    let talk = world.talk.as_ref().filter(|k| k.scene == Scene::Cellar(0) && k.at() == 2)?;
    let stem = folk.pinch(Who::Jangyeo, "L", t)? - Vec3::Y * 0.03;
    let (feet, facing) = world.players[0].as_ref().map(|p| (p.pos - Vec3::Y * sim::RADIUS, p.facing)).or_else(|| world.shade().map(|s| (s.feet, s.facing)))?;
    let (left, after) = (talk.wait as f32 - t, if talk.wait > 0 { 0.0 } else { talk.age as f32 + t });
    let from = feet + facing * 0.32 + facing.cross(Vec3::Y) * 0.14 + Vec3::Y * 0.92;
    let hand = from.lerp(stem + Vec3::Y * (STEM - HELD[1]) - facing * HELD[0], eased((62.0 - left) / 44.0));
    Some((hand, stem, eased((84.0 - left) / 22.0) * (1.0 - eased((after - 6.0) / 24.0))))
}
/// 줄기의 밑에서 꽃이 물리는 데까지.
const STEM: f32 = 0.20;
/// 손목에서 쥔 꽃까지 앞과 위로 나온 만큼.
const HELD: [f32; 2] = [0.11, 0.03];

/// 문지기가 내민 양철 줄기와, 거기 맞춘 꽃. 막내가 만들기로 한 줄기와 버팀이 품고 다닌 꽃이 한 송이가 된다.
pub fn sprig(out: &mut Vec<Instance>, world: &World, folk: &Folk, t: f32) {
    let Some(talk) = world.talk.as_ref().filter(|k| k.scene == Scene::Cellar(0) && k.at() >= 2) else { return };
    let (Some(stem), Some(s)) = (folk.pinch(Who::Jangyeo, "L", t).map(|p| p - Vec3::Y * 0.03), world.folk.iter().find(|s| s.who == Who::Jangyeo)) else { return };
    let left = if talk.at() == 2 { talk.wait as f32 - t } else { 0.0 };
    if left > 80.0 {
        return;
    }
    let tilt = facing(s.facing);
    put(out, CelSprig, stem, tilt, Vec3::splat(STEM / 0.24));
    // 꽃은 1P의 손이 품에서 나온 다음부터 보인다.
    let at = rose(world, folk, t).filter(|_| left > 18.0).map_or(stem + Vec3::Y * STEM, |r| r.0 - s.facing * HELD[0] + Vec3::Y * HELD[1]);
    if left < 64.0 {
        put(out, CelRose, at, tilt, Vec3::splat(1.35));
    }
}

/// 침상에 누운 짝. `out`의 `first`부터 서 있는 몸으로 그려 둔 것을 통째로 눕힌다. 숨은 그 몸이 쉰다.
pub fn lie(out: &mut Vec<Instance>, first: usize, bed: usize) {
    let bedside = |x: f32, y: f32, z: f32| AXIS[CELLAR] + Vec3::new(BEDS[bed] + x, y, ROOM[1][1] - z);
    // 모형의 한 점(`from`)이 `at`에 오게 놓는다.
    let set = |model: Mat4, from: Vec3, rot: Quat, at: Vec3| Mat4::from_rotation_translation(rot, at) * Mat4::from_translation(-model.transform_point3(from)) * model;
    for part in out.split_off(first) {
        let Some(shape) = [(One, OneHead), (Two, TwoHead)].into_iter().find(|s| part.shape == s.0 as u32).map(|s| s.1) else { continue };
        out.push(Instance { model: set(part.model, HEAD, Quat::from_rotation_x(FRAC_PI_2), bedside(0.0, 0.64, 0.50)), shape: shape as u32, ..part });
        if shape == TwoHead {
            // 벗은 모자는 발치의 기둥에 걸어 두었다.
            out.push(Instance { model: set(part.model, HAT, Quat::from_rotation_z(0.12), bedside(-0.48, 0.60, 2.19)), shape: TwoHat as u32, ..part });
        }
    }
}
/// 두 사람의 모형에서 머리의 가운데와, 2P의 모자의 가운데.
const HEAD: Vec3 = Vec3::new(0.03, 0.78, 0.02);
const HAT: Vec3 = Vec3::new(0.01, 0.95, -0.02);

/// 말하는 동안에만 나는 소리. 규칙이 멈춰 `Event::Cue`를 부를 수 없다. 등을 바꿔 든 침묵에서는 바람과 줄 끊기는 소리와 부러지는 소리 셋이 나고, 땅에 닿는 소리는 끝내 없다.
pub fn heard(world: &World) -> Option<Effect> {
    let cue = |n: usize| Effect::Cue(crate::works::lane(world.place()), n);
    let works = &world.level.floor.as_ref()?.fort.cellar;
    match world.quiet() {
        Some(20) => return Some(Effect::Cast(Spell::Gust)),
        Some(SNAPS) => return Some(Effect::Snap),
        Some(n) if [SNAPS + 9, SNAPS + 20, SNAPS + 33].contains(&n) => return Some(cue(37)),
        _ => {}
    }
    let talk = world.talk.as_ref()?;
    match talk.scene {
        Scene::Cellar(0) if (talk.at(), talk.wait) == (2, 18) => Some(cue(38)),
        Scene::Cellar(1) if works.veil == 2 => Some(cue(32)),
        Scene::Cellar(1) if world.faltering() == Some(30) => Some(Effect::Land(1)),
        Scene::Cellar(3) if works.hatch == 30 => Some(cue(39)),
        // 끈을 풀자 도르래가 돌기 시작한다.
        Scene::Cellar(4 | 5) if talk.over() && talk.wait == RISE - 24 => Some(cue(35)),
        _ => None,
    }
}

/// 스위치 `s`에 딸린 이 방의 그림. `age`는 켜진 뒤의 틱이고 꺼져 있으면 없다.
pub fn gear(_: &mut Vec<Instance>, _: &World, _: &Switch, _: Option<f32>, _: f32) {}

/// 이 방의 장치가 바꾸는 빛. 매 프레임 불리고, 방의 날씨에서 처음 값이 온다.
pub fn mood(world: &World, _: f32, mood: &mut Mood, glows: &mut Vec<Lamp>) {
    let Some(floor) = &world.level.floor else { return };
    let works = &floor.fort.cellar;
    let v = |x: f32, y: f32, z: f32| AXIS[CELLAR] + Vec3::new(x, y, z);
    glows.push(Lamp { at: candle() + Vec3::Y * 0.25, radius: 8.5, color: hex(0xffb668) * 3.6, seed: 9.0 });
    if works.hatch > 26 {
        // 틈으로 드는 비 오는 밤의 푸른 빛.
        glows.push(Lamp { at: v(HATCH.x + 0.5, HATCH.y - 0.5, HATCH.z), radius: 5.0, color: hex(0x7fa6d8) * 2.2 * eased((works.hatch as f32 - 26.0) / 40.0), seed: -1.0 });
    }
    if world.peering() {
        mood.weather = Some(&NIGHT);
        let tone = &NIGHT.tone;
        (mood.low, mood.high, mood.key, mood.mist) = (tone.low.into(), tone.high.into(), tone.key.into(), tone.mist.into());
        // 우리가 깬 자리의 모닥불과 그 곁의 가로등은 아직 켜져 있다.
        let fire = AXIS[CELLAR] + HATCH + PILED + hearth();
        glows.push(Lamp { at: fire + Vec3::Y * 1.1, radius: 12.0, color: hex(0xff9a48) * 22.0, seed: 2.0 });
        glows.push(Lamp { at: fire + Vec3::new(1.6, 2.6, 2.8), radius: 10.0, color: hex(0xffb060) * 12.0, seed: 4.0 });
    }
    if let Some((n, part)) = world.beckons() {
        let all = lamps();
        glows.push(Lamp { at: all[all.len() - 1 - n] + crate::roof::FLAME, radius: 9.0, color: hex(0xffb25c) * 9.0 * (part * PI).sin(), seed: 6.0 });
    }
    if let Some(feet) = world.hoisted() {
        // 두레박에 탄 사람의 허리에도 등이 있다.
        glows.push(Lamp { at: feet + Vec3::new(0.3, 1.0, 1.0), radius: 7.0, color: hex(0xffc98a) * 5.0, seed: 5.0 });
    }
    if works.back && world.talk.is_none() && let Some(s) = world.folk.iter().find(|s| s.who == Who::Jangyeo) {
        // 앞서가는 장여의 등이 길을 비춘다.
        glows.push(Lamp { at: s.feet + s.facing * 0.5 + Vec3::Y * 1.0, radius: 8.0, color: hex(0xffc98a) * 4.0, seed: 5.0 });
    }
    if world.talk.as_ref().is_some_and(|k| k.scene == Scene::Cellar(3)) && !world.peering() {
        // 널문을 미는 두 사람의 등이 그 밑낯을 비춘다.
        glows.push(Lamp { at: v(HATCH.x - 0.2, LANDING + 1.15, HATCH.z - 0.9), radius: 4.5, color: hex(0xffc98a) * 5.0, seed: 7.0 });
    }
    if world.talk.as_ref().is_some_and(|k| k.scene == Scene::Cellar(2)) {
        // 부러진 단에 등을 들이댄다.
        glows.push(Lamp { at: v(-106.6, 1.9, -31.9), radius: 8.0, color: hex(0xffc98a) * 15.0, seed: 7.0 });
    }
    // 마주 선 이들의 허리에 달린 등이 서로의 얼굴을 비춘다.
    if world.talk.is_some() && let Some(s) = world.folk.iter().find(|s| s.who == Who::Jangyeo) && world.players.iter().flatten().any(|p| p.pos.distance(s.feet) < 12.0) {
        glows.push(Lamp { at: s.feet + s.facing * 1.3 + Vec3::Y * 1.3, radius: 6.0, color: hex(0xffc98a) * 3.4, seed: 5.0 });
    }
}

/// 방의 구역 밖에 보이는 것. `decor`와 달리 방의 자리에서 잘리지 않는다. 아성의 벽과 갱과 밧줄은 `keep::surround`가 이미 그린다.
pub fn beyond(out: &mut Vec<Instance>) {
    // 깔린 돌판 밑의 다진 흙. 계단 밑과 굴의 어귀에서 허공이 보이지 않게 한다.
    put(out, VilYard, AXIS[CELLAR] + WELL - Vec3::Y * 1.3, Quat::IDENTITY, Vec3::new(1.2, 1.0, 1.2));
    // 불빛이 들지 않는 흙이다. 사람을 가린 벽이 비워질 때 밝은 마당이 비치지 않는다.
    out.last_mut().expect("방금 넣은 흙").color = Vec3::splat(0.10).extend(1.0);
}

/// `Event::Cue(8 * 4 + n)`의 소리.
pub const SOUNDS: [super::Sound; 8] = [
    // 삭은 천이 고리에서 뜯어져 바닥에 주저앉는다.
    (0.5, &[Note::new(&WIND, 0.0, 0.5, 700.0, 260.0, 0.6), Note::new(&WOOD, 0.02, 0.08, 520.0, 400.0, 0.25), Note::new(&WOOD, 0.12, 0.08, 480.0, 380.0, 0.2), Note::new(&WIND, 0.5, 0.5, 300.0, 120.0, 0.8)]),
    // 쇠지레가 석회를 깨고, 조각이 떨어진다.
    (0.55, &[Note::new(&IRON, 0.0, 0.2, 760.0, 700.0, 0.5), Note::new(&WOOD, 0.02, 0.2, 240.0, 150.0, 0.7), Note::new(&WOOD, 0.34, 0.14, 170.0, 110.0, 0.5), Note::new(&WOOD, 0.45, 0.1, 210.0, 150.0, 0.3)]),
    // 빗장이 꺾쇠에서 빠져 돌바닥에 놓인다.
    (0.6, &[Note::new(&IRON, 0.0, 0.3, 300.0, 250.0, 0.6), Note::new(&IRON, 0.26, 0.6, 190.0, 160.0, 0.7), Note::new(&TAIKO, 0.26, 0.3, 90.0, 55.0, 0.5)]),
    // 일곱 해 닫혔던 돌쩌귀가 돈다.
    (0.5, &[Note::new(&IRON, 0.0, 0.9, 120.0, 190.0, 0.4), Note::new(&WOOD, 0.1, 0.8, 95.0, 70.0, 0.6), Note::new(&TAIKO, 0.85, 0.4, 70.0, 42.0, 0.6)]),
    // 문 안쪽에서 느리게 돌을 쫀다.
    (0.3, &[Note::new(&IRON, 0.0, 0.12, 900.0, 860.0, 0.4), Note::new(&WOOD, 0.01, 0.1, 300.0, 220.0, 0.3)]),
    // 비계 한 단이 부러진다.
    (0.6, &[Note::new(&WOOD, 0.0, 0.12, 420.0, 160.0, 0.9), Note::new(&WOOD, 0.03, 0.2, 180.0, 90.0, 0.7), Note::new(&TAIKO, 0.02, 0.3, 90.0, 45.0, 0.5)]),
    // 꽃이 줄기에 물린다.
    (0.35, &[Note::new(&IRON, 0.0, 0.06, 1500.0, 1450.0, 0.5), Note::new(&IRON, 0.05, 0.25, 2100.0, 2080.0, 0.25)]),
    // 널문이 들리고 장작이 구른다.
    (0.55, &[Note::new(&WOOD, 0.0, 0.5, 90.0, 120.0, 0.6), Note::new(&WOOD, 0.35, 0.12, 260.0, 190.0, 0.6), Note::new(&WOOD, 0.52, 0.12, 300.0, 210.0, 0.5), Note::new(&WOOD, 0.74, 0.12, 240.0, 180.0, 0.4), Note::new(&WIND, 0.3, 0.9, 500.0, 420.0, 0.3)]),
];

/// `Event::Cue(8 * 4 + n)`이 난 자리에 피는 빛. `n`은 0에서 7까지다.
pub fn cue(_: &mut Vec<Instance>, _: Vec3, _: u8, _: f32, _: u32) {}

/// 사람이 디디는 이 방의 모형. 발밑에 그림이 있는지 재는 시험이 읽는다.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[];

/// 길이 지나지만 `decor`에 발판이 없는 자리. 일부러 끊은 데와 `scene`이 그리는 움직이는 발판이다.
#[cfg(test)]
pub fn bare(p: Vec3) -> bool {
    // 비탈은 돌판이 아니라 통으로 쌓은 `CelRamp`다.
    let off = p - AXIS[CELLAR];
    off.y < LANDING + 0.1 && (off.x - RAMP[0]).abs() < RAMP[1] && off.z > CLIMB[0] - 0.4 && off.z < ROOM[1][1]
}
