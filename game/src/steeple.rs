//! 새 5층 "볕뉘의 첨탑"의 모습. 자리와 규칙은 `sim::steeple`, 모형은 `assets/scans/steeple.py`가 정한다.
//!
//! 여기에는 모든 방이 함께 쓰는 것만 둔다: 회칠한 벽과 문, 벽등, 널을 깐 길과 밧줄 난간, 볕뉘의 흰 등, 바깥의 성과 마을. 방의 모습은 저마다의 파일에 있다. 들보와 기둥은 유리홀의 연장(`glass`)을 쓴다.

pub mod board;
pub mod hush;
pub mod stage;
pub mod stair;
pub mod wind;

use std::f32::consts::{FRAC_PI_2, TAU};

use glam::{Mat3, Quat, Vec3};
use sim::World;
use sim::castle::{Floor, Place};
use sim::level::{Level, Switch};
use sim::steeple::{AXIS, BOARD, HUSH, RISE, SPANS, STAGE, STAIR, WIND, amber, goal, lamps, polar, spot};

use crate::belfry::lamp;
use crate::devices::cord;
use crate::glass::{along, beam, facing};
use crate::hall;
use crate::models::{hex, instance, random};
use crate::render::{GLOW, Instance, PLAIN};
use crate::roof::{FLAME, RIDGES, put};
use crate::shapes::Shape::{self, *};
use crate::sound::Note;
use crate::works::Works;
use crate::{byeotnwi, fx, throne, worn};

const KIT: &[(Shape, &str)] = &[
    (SteWall0, "SteWall0"),
    (SteWall1, "SteWall1"),
    (SteWall2, "SteWall2"),
    (SteDoor, "SteDoor"),
    (SteSconce, "SteSconce"),
    (SteSheave, "SteSheave"),
    (SteBoard, "SteBoard"),
    (SteRail, "SteRail"),
];

/// `shapes::PACKS`에 드는 첨탑의 묶음. 맨 앞이 그림을 가진 함께 쓰는 GLB이고, 나머지는 그 그림을 재질의 이름으로 빌린다. 차례는 `Shape`의 칸과 같다.
pub const FILES: &[(&[u8], &[(Shape, &str)])] = &[
    (include_bytes!("../assets/scans/steeple.glb"), KIT),
    (include_bytes!("../assets/scans/ste_board.glb"), board::PARTS),
    (include_bytes!("../assets/scans/ste_stair.glb"), stair::PARTS),
    (include_bytes!("../assets/scans/ste_hush.glb"), hush::PARTS),
    (include_bytes!("../assets/scans/ste_wind.glb"), wind::PARTS),
    (include_bytes!("../assets/scans/ste_stage.glb"), stage::PARTS),
];

/// 모형은 `FILES`에 있어 `kits`는 비었다. 알림의 번호: 0부터 40까지는 짝의 바닥을 놓는 걸음(`sim::throne::steps`), 56부터 등의 방, 64부터 무대, 72부터 볕뉘와의 싸움이다.
pub const WORKS: Works = Works { kits: &[], standing: &[], plain: &[], jutting: &[], scene, cue, sounds: &SOUNDS };

/// 가장 큰 값과 음표.
pub type Sound = (f32, &'static [Note]);
pub const QUIET: Sound = (0.0, &[]);
/// 걸음의 알림이 끝나는 번호와 온 알림의 수.
const STEPS: usize = 41;
const CUES: usize = 80;

static SOUNDS: [Sound; CUES] = {
    let (mut all, mut n) = ([QUIET; CUES], 0);
    while n < STEPS {
        all[n] = if n < 5 { throne::works::WORKS.sounds[n] } else { stair::SOUNDS[n - 5] };
        n += 1;
    }
    n = 0;
    while n < 5 {
        all[n] = board::SOUNDS[n];
        n += 1;
    }
    n = 0;
    while n < 8 {
        (all[56 + n], all[64 + n], all[72 + n]) = (hush::SOUNDS[n], stage::SOUNDS[n], byeotnwi::SOUNDS[n]);
        n += 1;
    }
    all
};

fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    match n {
        // 계단에서는 널이 쉴 새 없이 놓인다. 먼지구름 대신 톱밥만 튄다.
        0..=4 if at.x > SPANS[STAIR][0] => stair::cue(out, at, n, age, seed),
        0..=4 => board::cue(out, at, n, age, seed),
        5..=40 => stair::cue(out, at, n - 5, age, seed),
        56..=63 => hush::cue(out, at, n - 56, age, seed),
        64..=71 => stage::cue(out, at, n - 64, age, seed),
        72..=79 => byeotnwi::cue(out, at, n - 72, age, seed),
        _ => {}
    }
}

/// 벽등의 불빛. 가는 데를 가리킨다.
pub const EMBER: u32 = 0xffa040;
/// `SteSconce`의 원점에서 불꽃까지.
pub const WICK: Vec3 = Vec3::new(0.0, -0.52, 0.92);
/// 볕뉘의 등만 희다.
pub const WHITE: u32 = 0xfff0d8;

/// 지금 방의 빛을 고친다.
pub fn mood(world: &World, t: f32, mood: &mut hall::Mood, glows: &mut Vec<hall::Lamp>) {
    let Some(room) = world.room().filter(|_| world.place() == Place::Steeple) else { return };
    if matches!(room, BOARD | STAIR | HUSH) {
        // 벽 안이다. 무너진 데와 세로 홈으로 새벽빛이 조금 든다.
        mood.key *= 0.7;
        mood.density *= 0.6;
        // 고인 물은 하늘을 비춘다. 지붕 밑에서는 구멍으로 보인다.
        mood.wet = 0.0;
    } else {
        // 높은 데라 안개가 발밑에 깔렸다. 골짜기의 마을과 건너편 북탑까지 보인다.
        mood.density *= 0.3;
        mood.far = 2200.0;
    }
    if let Some(at) = goal(&world.level, room).map(|at| at + Vec3::Y * (board::wound(world, room) + hush::wound(world, room))) {
        // 볕뉘의 등은 방의 어디서나 읽히는 하나뿐인 흰 빛이다.
        glows.push(hall::Lamp { at, radius: 22.0, color: hex(WHITE) * 34.0, seed: 3.0 });
    }
    [board::mood, stair::mood, hush::mood, wind::mood, stage::mood][room](world, t, mood, glows);
}

pub fn decor(out: &mut Vec<Instance>, level: &Level) {
    board::decor(out, level);
    stair::decor(out, level);
    hush::decor(out, level);
    wind::decor(out, level);
    stage::decor(out, level);
    for room in BOARD..=STAGE {
        // 계단의 등은 기둥의 등걸이에 걸려 있어 방이 그린다.
        lamps(room).iter().filter(|_| room != STAIR).for_each(|&at| lamp(out, at));
        if let Some((sill, inward)) = amber(room) {
            let (foot, ahead) = frame(room, sill, inward);
            sconce(out, foot + ahead.cross(Vec3::Y) * 2.95 + Vec3::Y * 3.35 + ahead * 0.4, ahead);
        }
    }
}

fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let Some(room) = world.room() else { return };
    for (n, &at) in lamps(room).iter().enumerate() {
        worn::fire(out, at + FLAME - Vec3::Y * 0.05, 0.22, 1.0, time, n as u32 * 7);
    }
    if let Some((sill, inward)) = amber(room) {
        let (foot, ahead) = frame(room, sill, inward);
        worn::fire(out, foot + ahead.cross(Vec3::Y) * 2.95 + Vec3::Y * 3.35 + ahead * 0.4 + facing(ahead) * (WICK - Vec3::Y * 0.1), 0.24, 1.0, time, 3);
    }
    if let Some(at) = goal(&world.level, room).map(|at| at + Vec3::Y * (board::wound(world, room) + hush::wound(world, room))) {
        white(out, at, time);
    }
    doors(out, world, room);
    [board::scene, stair::scene, hush::scene, wind::scene, stage::scene][room](out, world, time, t);
}

/// 스위치의 그림. 방의 `gear`가 그린다. `age`는 켜진 뒤의 틱이고 꺼져 있으면 없다.
pub fn gear(out: &mut Vec<Instance>, world: &World, s: &Switch, age: Option<f32>, time: f32) {
    if let Some(room) = world.room() {
        [board::gear, stair::gear, hush::gear, wind::gear, stage::gear][room](out, world, s, age, time);
    }
}

/// 나무가 제자리에 물리며 이는 먼지와 나뭇조각.
pub fn knock(out: &mut Vec<Instance>, at: Vec3, wide: f32, age: f32, seed: u32) {
    let part = age / 44.0;
    if part < 1.0 {
        for k in 0..5 {
            let way = Quat::from_rotation_y(k as f32 * TAU / 5.0 + seed as f32) * Vec3::X;
            fx::puff(out, at + way * (wide + 0.8 * part.sqrt()) + Vec3::Y * 0.1, 0.55, Vec3::new(0.40, 0.35, 0.29), (seed + k, part));
        }
        fx::rubble(out, at, age, (4, 0.09), 0x6a5040, seed);
    }
}

/// 이 방에서 움직이는 바닥: 짝이 놓는 널. 윗면의 가운데와 각도와 (길이, 폭)이다. 굳은 널은 벌에서 풀려 다 온 자리에 있다.
pub fn moving(floor: &Floor, room: usize, [long, wide]: [f32; 2], t: f32) -> Vec<(Vec3, Quat, [f32; 2])> {
    let [west, east] = SPANS[room];
    floor.throne.lanes.iter().flat_map(|l| &l.parts).filter(|p| (west..east).contains(&p.1.x)).map(|&(set, at, turn)| {
        let half = Vec3::Y * sim::steeple::board::THICK / 2.0;
        match floor.sets[set].blocks.first() {
            Some(&(_, middle, rot)) => { let (at, turn) = floor.sets[set].place(t, (middle, rot)); (at + turn * half, turn, [long, wide]) }
            None => (at, turn, [long, wide]),
        }
    }).collect()
}

// --- 벽과 문 -----------------------------------------------------------------------

/// 벽 한 칸의 폭과 높이. `steeple.py`의 `WIDE`와 `TALL`이다.
pub const BAY: f32 = 7.66;
pub const TIER: f32 = 9.0;

fn pick(n: usize, tier: usize) -> Shape {
    [SteWall0, SteWall0, SteWall0, SteWall1, SteWall1, SteWall2, SteWall2][(n * 3 + tier * 5) % 7]
}

/// 곧은 벽. 밑의 `from`에서 `to`까지 `tiers`단을 쌓고, 낯은 `ahead`를 본다.
pub fn row(out: &mut Vec<Instance>, [from, to]: [Vec3; 2], ahead: Vec3, tiers: usize) {
    let long = from.distance(to);
    let count = (long / BAY).round().max(1.0);
    for (n, tier) in (0..count as usize).flat_map(|n| (0..tiers).map(move |tier| (n, tier))) {
        put(out, pick(n, tier), from.lerp(to, (n as f32 + 0.5) / count) + Vec3::Y * TIER * tier as f32, facing(ahead), Vec3::new(long / count / BAY, 1.0, 1.0));
    }
}

/// 둥근 벽에 뚫린 데. 문이면 문지방의 높이가 있고, 없으면 위아래로 트인 홈이다.
pub struct Hole {
    /// 각과 반폭(도).
    pub at: [f32; 2],
    pub sill: Option<f32>,
}

/// 문 한 칸이 둥근 벽에서 차지하는 각의 반(도).
pub fn leaf(r: f32) -> f32 {
    (BAY / 2.0 / r).atan().to_degrees()
}

/// `low`에서 `tiers`단 쌓은 둥근 벽. 문의 칸은 `doors`가 그리고 여기서는 그 위아래만 쌓는다. `out_`이면 낯이 바깥을 본다.
pub fn ring(out: &mut Vec<Instance>, room: usize, r: f32, (low, tiers): (f32, usize), holes: &[Hole], out_: bool) {
    // 폭이 다른 칸끼리도 모서리에서 만나게, 칸의 두 끝을 한 원에 둔다.
    let edge = r / leaf(r).to_radians().cos();
    let mut column = |a: f32, half: f32, from: f32, tiers: usize, n: usize| for tier in 0..tiers {
        let (long, wide) = (edge * half.to_radians().cos(), 2.0 * edge * half.to_radians().sin() + 0.04);
        let away = (spot(room, r, a, 0.0) - AXIS[room]).normalize();
        put(out, pick(n, tier), spot(room, long, a, from + TIER * tier as f32), facing(if out_ { away } else { -away }), Vec3::new(wide / BAY, 1.0, 1.0));
    };
    let mut all: Vec<&Hole> = holes.iter().collect();
    all.sort_by(|a, b| a.at[0].total_cmp(&b.at[0]));
    for (n, hole) in all.iter().enumerate() {
        let next = all[(n + 1) % all.len()];
        let from = hole.at[0] + hole.at[1];
        // 뚫린 데가 하나뿐이면 한 바퀴다.
        let gap = if all.len() == 1 { 360.0 - 2.0 * hole.at[1] } else { (next.at[0] - next.at[1] - from).rem_euclid(360.0) };
        let count = (gap / leaf(r) / 2.0).round().max(1.0);
        for k in 0..count as usize {
            column(from + gap * (k as f32 + 0.5) / count, gap / count / 2.0, low, tiers, n * 4 + k);
        }
        if let Some(sill) = hole.sill {
            let below = ((sill - low) / TIER).ceil().max(0.0);
            column(hole.at[0], hole.at[1], sill - TIER * below, below as usize, n);
            let top = low + TIER * tiers as f32;
            column(hole.at[0], hole.at[1], sill + TIER, ((top - sill) / TIER - 1.0).round().max(0.0) as usize, n + 2);
        }
    }
}

/// 문이 선 벽의 밑과 그 낯이 보는 쪽.
fn frame(room: usize, at: Vec3, inward: Vec3) -> (Vec3, Vec3) {
    let [r, a] = polar(room, at);
    match room {
        STAIR | HUSH => { let foot = spot(room, 21.72, a, at.y); (foot, (AXIS[room] - foot).with_y(0.0).normalize()) }
        WIND if r < 25.0 => { let foot = spot(room, 22.0, a, at.y); (foot, (foot - AXIS[room]).with_y(0.0).normalize()) }
        BOARD => (Vec3::new(if inward.x > 0.0 { 0.0 } else { SPANS[BOARD][1] }, at.y, at.z), inward),
        _ => (at - inward * 0.7, inward),
    }
}

/// 방의 문들. 들어선 사람의 등 뒤에 선 눈이 문을 넘어가 있으면 그 문은 그리지 않는다. 문의 등짝이 화면을 덮는다.
fn doors(out: &mut Vec<Instance>, world: &World, room: usize) {
    let floor = world.level.floor.as_ref().expect("층 안이다");
    let entrance = [(sim::steeple::board::DOOR[0], Vec3::X)];
    for (at, inward) in floor.passages.iter().flat_map(|d| d.ends).chain(entrance).filter(|e| floor.room(e.0) == room) {
        let (foot, ahead) = frame(room, at, inward);
        let behind = |i: usize| {
            let off = world.cameras[i].pose().eye - foot;
            // 둥근 두 방은 벽이 막혀 있어 눈이 넘어가지 않는다.
            world.players[i].is_some() && !matches!(room, STAIR | HUSH) && off.dot(ahead) < 0.4 && off.length() < 60.0
        };
        if !(0..2).any(behind) {
            put(out, SteDoor, foot, facing(ahead), Vec3::ONE);
        }
    }
}

/// 벽등. `at`은 벽에 박힌 자리이고 `ahead`로 팔이 나온다. 불꽃은 방의 `scene`이 피운다.
pub fn sconce(out: &mut Vec<Instance>, at: Vec3, ahead: Vec3) {
    put(out, SteSconce, at, facing(ahead), Vec3::ONE);
    fx::sprite(out, at + facing(ahead) * WICK, 2.6, (hex(EMBER), 0.55), (0, 0.0, 0.0));
}

/// 줄에 매달린 볕뉘의 등.
fn white(out: &mut Vec<Instance>, at: Vec3, time: f32) {
    hoisted(out, at, 9.0, time);
}

/// 위로 `long`만큼 떨어진 데에 매달린 볕뉘의 등.
fn hoisted(out: &mut Vec<Instance>, at: Vec3, long: f32, time: f32) {
    let sway = Quat::from_rotation_z(0.03 * (time * 0.9).sin()) * Quat::from_rotation_x(0.02 * (time * 0.7).cos());
    let foot = at - sway * FLAME;
    put(out, VilLamp, foot, sway, Vec3::ONE);
    out.push(instance(VilLampGlass, foot, sway, Vec3::ONE, (hex(WHITE) * 3.0).extend(1.0), GLOW));
    cord(out, CordRope, foot + sway * Vec3::Y * 2.3, at + Vec3::Y * long, 1.0);
    for (size, strength) in [(6.5, 0.45), (2.0, 0.9)] {
        fx::sprite(out, at, size, (hex(WHITE), strength), (0, 0.0, 0.0));
    }
}

// --- 널과 밧줄 ---------------------------------------------------------------------

/// `SteBoard`의 길이와 폭.
pub const PLANK: [f32; 2] = [2.62, 0.49];

/// 가로로 깐 널 한 판. `top`은 윗면의 가운데이고 +x가 가는 쪽이다. 널마다 길이와 높이가 조금씩 다르다.
pub fn slab(out: &mut Vec<Instance>, top: Vec3, rot: Quat, [long, wide]: [f32; 2]) {
    let count = (long / PLANK[1]).round().max(1.0);
    for n in 0..count as u32 {
        let luck = |k: u32| random(n * 31 + k + ((top.x * 3.0 + top.z * 5.0).abs() as u32));
        let at = top + rot * Vec3::new(long * ((n as f32 + 0.5) / count - 0.5), -0.02 * luck(0), 0.06 * (luck(1) - 0.5));
        let flip = if luck(2) < 0.5 { FRAC_PI_2 } else { -FRAC_PI_2 };
        put(out, SteBoard, at, rot * Quat::from_rotation_y(flip + 0.02 * (luck(3) - 0.5)), Vec3::new((wide + 0.10 * luck(4)) / PLANK[0], 1.0, long / count / PLANK[1] * 0.985));
    }
    for z in [0.36, -0.36] {
        beam(out, top + rot * Vec3::new(-long / 2.0, -0.24, z * wide), top + rot * Vec3::new(long / 2.0, -0.24, z * wide), 0.8);
    }
}

/// 굽은 길에 깐 널. 윗면이 길의 점들을 지난다.
pub fn deck(out: &mut Vec<Instance>, road: &[Vec3], half: f32) {
    for (at, dir) in along(road, 1.0) {
        let side = dir.cross(Vec3::Y).normalize_or(Vec3::Z);
        slab(out, at, Quat::from_mat3(&Mat3::from_cols(dir, side.cross(dir), side)), [1.04, 2.0 * half]);
    }
}

/// 둥근 마루. 가운데 `c`에서 `r`까지이고 `hole` 안은 비운다.
pub fn floorboards(out: &mut Vec<Instance>, c: Vec3, [hole, r]: [f32; 2]) {
    const SIZE: f32 = 1.6;
    // 이웃 널과 조금 겹쳐 틈이 나지 않는다.
    let (long, wide) = (PLANK[0] * SIZE, PLANK[1] * SIZE * 0.95);
    // 널의 틈으로 하늘이 비치지 않게 밑에 어두운 널빤지를 댄다.
    out.push(instance(Cylinder, c - Vec3::Y * 0.16, Quat::IDENTITY, Vec3::new(2.0 * r, 0.06, 2.0 * r), hex(0x2a221b).extend(1.0), PLAIN));
    for row in 0..(2.0 * r / wide) as u32 {
        let z = -r + wide * (row as f32 + 0.5);
        let half = (r * r - z * z).max(0.0).sqrt() + 0.15;
        let mut from = -half - long * random(row * 7 + 3) * 0.8;
        while from < half {
            // 줄의 두 끝에서는 둥근 가장자리에 맞추어 자른다.
            let [a, b] = [from.max(-half), (from + long).min(half)];
            let x = (a + b) / 2.0;
            if x.hypot(z) > hole - (b - a) / 2.0 {
                put(out, SteBoard, c + Vec3::new(x, -0.03 * random(row * 13 + x.abs() as u32), z), Quat::IDENTITY, Vec3::splat(SIZE).with_x(SIZE * 0.995 * (b - a) / long));
            }
            from += long;
        }
    }
}

/// 길의 옆에 이어 세운 밧줄 난간.
pub fn rope(out: &mut Vec<Instance>, road: &[Vec3]) {
    for (at, dir) in along(road, 2.0) {
        let side = dir.cross(Vec3::Y).normalize_or(Vec3::Z);
        put(out, SteRail, at, Quat::from_mat3(&Mat3::from_cols(dir, side.cross(dir), side)), Vec3::ONE);
    }
}

// --- 바깥 --------------------------------------------------------------------------

/// 바깥으로 나온 두 방에서 보이는 것: 북쪽의 본당 지붕과 다 지은 북탑, 그 사이 마당의 열린 우물 덮개, 서쪽 골짜기의 마을, 산. 방마다 `RISE`만큼 높은 데서 본다.
pub fn surround(out: &mut Vec<Instance>, room: usize) {
    if !matches!(room, WIND | STAGE) {
        return;
    }
    let ground = -RISE[room];
    let far = |x: f32, y: f32, z: f32| AXIS[room] + Vec3::new(x, ground + y, z);
    put(out, VilYard, far(0.0, 0.0, 0.0), Quat::IDENTITY, Vec3::new(9.0, 1.0, 9.0));
    for ridge in RIDGES {
        put(out, ridge, far(0.0, -6.0, 0.0), Quat::from_rotation_y(2.1), Vec3::new(330.0, 150.0, 330.0));
    }
    // 성의 모형은 한 단위가 7.6이다. 본당은 우리보다 낮아 지붕이 내려다보인다.
    let side = Quat::from_rotation_y(-FRAC_PI_2);
    put(out, CastleNave, far(20.0, 62.0, -92.0), side, Vec3::new(5.0, 4.6, 5.0));
    put(out, CastleNorth, far(-60.0, 99.0, -190.0) + side * Vec3::new(2.6, 0.0, -7.6) * 7.6, side, Vec3::splat(7.6));
    // 우물은 마당의 한가운데 있다. 네 덮개가 다 열렸다.
    let well = far(-34.0, 0.6, -48.0);
    for (n, shape) in [WellCover, WellCoverB, WellCoverC, WellCoverB].into_iter().enumerate() {
        let turn = Quat::from_rotation_y(n as f32 * FRAC_PI_2);
        put(out, shape, well + turn * Vec3::X * 13.0, turn * Quat::from_rotation_z(-2.6), Vec3::splat(0.8));
    }
    put(out, GlaCap, well, Quat::IDENTITY, Vec3::new(13.0, 1.0, 13.0));
    // 등을 덮고 잠든 마을. 집마다 덮은 등 하나가 흐리게 켜져 있다.
    for n in 0..44u32 {
        let luck = |k: u32| random(n * 19 + k + 21100);
        let (a, r) = (0.72 * std::f32::consts::PI + 1.5 * luck(0), 78.0 + 120.0 * luck(1));
        let at = far(r * a.cos(), 0.0, -r * a.sin());
        put(out, [VilHouse, VilCottage, VilBarn, VilCottage, VilStable][n as usize % 5], at, Quat::from_rotation_y(luck(3) * TAU), Vec3::splat(1.25));
        fx::sprite(out, at + Vec3::new(4.5 * (luck(4) - 0.5), 2.6, 4.6), 2.2, (hex(0xffb060), 0.5), (0, 0.0, 0.0));
    }
    for n in 0..150u32 {
        let luck = |k: u32| random(n * 23 + k + 22900);
        let (a, r) = (TAU * luck(0), 60.0 + 190.0 * luck(1));
        let at = far(r * a.cos(), -0.4, -r * a.sin());
        if at.with_y(0.0).distance(well.with_y(0.0)) > 30.0 && (at.z > AXIS[room].z - 40.0 || r > 170.0) {
            put(out, [VilTree, VilTreeB, VilDeadTree][n as usize % 3], at, Quat::from_rotation_y(luck(2) * TAU), Vec3::splat(1.1 + 0.8 * luck(3)));
        }
    }
    if room == WIND { wind::beyond(out) } else { stage::beyond(out) }
}

#[cfg(test)]
mod tests;
