//! 새 3층 "반짝의 유리홀"의 모습. 자리와 규칙은 `sim::glass`, 모형은 `assets/scans/glass.py`가 정한다.
//!
//! 여기에는 모든 방이 함께 쓰는 것만 둔다: 납틀 유리, 유리막, 빛추, 거울과 달빛, 벽과 널길. 방의 모습은 저마다의 파일에 있다. 무대는 옛 온실의 그림을 그대로 쓴다.

pub mod cascade;
pub mod flume;
pub mod gallery;
pub mod puzzle;
pub mod rose;

use std::f32::consts::{FRAC_PI_2, TAU};

use glam::{Mat3, Quat, Vec3};
use sim::World;
use sim::castle::Place;
use sim::crystal::light::{self, Lamp};
use sim::glass::{AXIS, CASCADE, FLUME, GALLERY, PUZZLE, ROSE, STAGE, lamps, turn};
use sim::level::{Look, Switch, SwitchKind};

use crate::belfry::lamp;
use crate::crystal::light::{MOONLIGHT, ray, rime};
use crate::hall;
use crate::models::{hex, instance, random};
use crate::render::{GLOW, Instance, LEADED, RUNNING};
use crate::roof::{FLAME, RIDGES, gutter, put};
use crate::shapes::Shape::{self, *};
use crate::sound::{BELL, IRON, Note, TAIKO, WIND, WOOD};
use crate::works::Works;
use crate::{crystal, devices, fx, worn};

const KIT: &[(Shape, &str)] = &[
    (GlaWindowA, "GlaWindowA"),
    (GlaWindowB, "GlaWindowB"),
    (GlaWindowC, "GlaWindowC"),
    (GlaPaneA, "GlaPaneA"),
    (GlaPaneB, "GlaPaneB"),
    (GlaPaneC, "GlaPaneC"),
    (GlaLeaf, "GlaLeaf"),
    (GlaLeafGlass, "GlaLeafGlass"),
    (GlaWreck, "GlaWreck"),
    (GlaWreckGlass, "GlaWreckGlass"),
    (GlaHeapA, "GlaHeapA"),
    (GlaHeapGlassA, "GlaHeapGlassA"),
    (GlaHeapB, "GlaHeapB"),
    (GlaHeapGlassB, "GlaHeapGlassB"),
    (GlaRose, "GlaRose"),
    (GlaRoseGlass, "GlaRoseGlass"),
    (GlaLock, "GlaLock"),
    (GlaLens, "GlaLens"),
    (GlaPlate, "GlaPlate"),
    (GlaLatch, "GlaLatch"),
    (GlaWeight, "GlaWeight"),
    (GlaStand, "GlaStand"),
    (GlaMirror, "GlaMirror"),
    (GlaSilver, "GlaSilver"),
    (GlaGrille, "GlaGrille"),
    (GlaRail, "GlaRail"),
    (GlaGrate, "GlaGrate"),
    (GlaLintel, "GlaLintel"),
    (GlaBay0, "GlaBay0"),
    (GlaBay1, "GlaBay1"),
    (GlaBay2, "GlaBay2"),
    (GlaTower, "GlaTower"),
    (GlaCap, "GlaCap"),
    (GlaDoor, "GlaDoor"),
    (GlaPlank0, "GlaPlank0"),
    (GlaPlank1, "GlaPlank1"),
    (GlaTimber, "GlaTimber"),
    (GlaBarge, "GlaBarge"),
];

/// `shapes::PACKS`에 드는 유리홀의 묶음. 맨 앞이 그림을 가진 함께 쓰는 GLB이고, 나머지는 그 그림을 재질의 이름으로 빌린다. 차례는 `Shape`의 칸과 같다.
pub const FILES: &[(&[u8], &[(Shape, &str)])] = &[
    (include_bytes!("../assets/scans/glass.glb"), KIT),
    (include_bytes!("../assets/scans/gla_gallery.glb"), gallery::PARTS),
    (include_bytes!("../assets/scans/gla_puzzle.glb"), puzzle::PARTS),
    (include_bytes!("../assets/scans/gla_flume.glb"), flume::PARTS),
    (include_bytes!("../assets/scans/gla_cascade.glb"), cascade::PARTS),
    (include_bytes!("../assets/scans/gla_rose.glb"), rose::PARTS),
];

/// 모형은 `FILES`에 있어 `kits`는 비었다. 알림의 번호: 0에서 7까지는 빛(`sim::crystal::light::cue`)이고, 방 n은 8(n + 1)부터 여덟 개다.
pub const WORKS: Works = Works { kits: &[], standing: &[], plain: &[], jutting: &[], scene, cue, sounds: SOUNDS.as_flattened() };

/// 가장 큰 값과 음표.
type Sound = (f32, &'static [Note]);
const QUIET: Sound = (0.0, &[]);
/// 언 빛, 깨진 얼음, 켜진 빛추, 쥔 거울.
const LIGHT: [Sound; 8] = [
    (0.5, &[Note::new(&BELL, 0.0, 0.5, 1400.0, 2100.0, 0.5), Note::new(&BELL, 0.07, 0.5, 1870.0, 2800.0, 0.35), Note::new(&WIND, 0.0, 0.5, 900.0, 2400.0, 0.5)]),
    (0.5, &[Note::new(&IRON, 0.0, 0.2, 2600.0, 1500.0, 0.6), Note::new(&BELL, 0.03, 0.3, 3100.0, 2300.0, 0.4), Note::new(&BELL, 0.11, 0.3, 2350.0, 1700.0, 0.35)]),
    // 걸쇠가 풀리고, 사슬이 달리고, 추가 바닥을 친다.
    (0.6, &[Note::new(&IRON, 0.0, 0.10, 900.0, 700.0, 0.5), Note::new(&IRON, 0.10, 0.08, 480.0, 470.0, 0.25), Note::new(&IRON, 0.19, 0.08, 520.0, 500.0, 0.25), Note::new(&IRON, 0.28, 0.08, 500.0, 480.0, 0.25), Note::new(&TAIKO, 0.42, 0.5, 82.0, 52.0, 0.7), Note::new(&WOOD, 0.42, 0.2, 210.0, 170.0, 0.5)]),
    (0.3, &[Note::new(&IRON, 0.0, 0.15, 420.0, 380.0, 0.6), Note::new(&IRON, 0.06, 0.12, 610.0, 590.0, 0.3)]),
    QUIET,
    QUIET,
    QUIET,
    QUIET,
];
static SOUNDS: [[Sound; 8]; 6] = [LIGHT, gallery::SOUNDS, puzzle::SOUNDS, flume::SOUNDS, cascade::SOUNDS, rose::SOUNDS];

fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    let rooms = [gallery::cue, puzzle::cue, flume::cue, cascade::cue, rose::cue];
    match n / 8 {
        // 빛추는 제 몸이 움직인다. 유리에 번쩍 맺히는 빛만 더한다.
        0 if n == light::cue::EYE => fx::sprite(out, at, 2.4 * (1.0 - age / 30.0).max(0.0), (MOONLIGHT, (1.0 - age / 30.0).max(0.0)), (0, 0.0, 0.0)),
        0 => crystal::falls::bloom(out, at, n, age, seed),
        room => if let Some(own) = rooms.get(usize::from(room) - 1) { own(out, at, n % 8, age, seed) },
    }
}

/// 지금 방의 빛을 고친다. 방의 장치가 여닫는 달빛과, 거기서 번지는 빛이다. 무대는 옛 빛 그대로다.
pub fn mood(world: &World, t: f32, mood: &mut hall::Mood, glows: &mut Vec<hall::Lamp>) {
    let rooms = [gallery::mood, puzzle::mood, flume::mood, cascade::mood, rose::mood];
    if let Some(own) = world.room().filter(|_| ours(world)).and_then(|room| rooms.get(room)) {
        own(world, t, mood, glows);
    }
}

/// 새로 그리는 다섯 방인지. 무대에서는 옛 온실의 그림이 그대로 나온다.
pub fn ours(world: &World) -> bool {
    world.place() == Place::Glass && world.room() != Some(STAGE)
}

pub fn decor(out: &mut Vec<Instance>) {
    gallery::decor(out);
    puzzle::decor(out);
    flume::decor(out);
    cascade::decor(out);
    rose::decor(out);
    for room in GALLERY..=ROSE {
        lamps(room).iter().for_each(|&at| lamp(out, at));
    }
    crystal::ballroom::decor(out);
}

fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let Some(room) = world.room() else { return };
    crystal::light::aims(out, world);
    if room == STAGE {
        return;
    }
    for (n, &at) in lamps(room).iter().enumerate() {
        worn::fire(out, at + FLAME - Vec3::Y * 0.05, 0.22, 1.0, time, n as u32 * 7);
    }
    doors(out, world, room);
    let beams = light::of(world, room);
    for b in world.level.blocks.iter().filter(|b| b.look == Look::Crystal && b.half.y > 0.0) {
        pane(out, b.center - Vec3::Y * b.half.y, b.rot, [b.half.x, b.half.y * 2.0], beams.1);
    }
    // 조각 방의 거울은 판과 함께 물에 잠긴다.
    for lamp in beams.1.iter().filter(|l| room != PUZZLE || l.foot.y > puzzle::WATER) {
        mirror(out, world, lamp, lamp.feed.map(|k| beams.1[k - beams.0].glass()), time);
    }
    match room {
        GALLERY => gallery::scene(out, world, time, t),
        PUZZLE => puzzle::scene(out, world, time, t),
        FLUME => flume::scene(out, world, time, t),
        CASCADE => cascade::scene(out, world, time, t),
        _ => rose::scene(out, world, time, t),
    }
}

/// 방의 문들. 들어선 사람의 등 뒤에 선 눈이 문을 넘어가 있으면 그 문은 그리지 않는다. 문의 등짝이 화면을 덮는다.
fn doors(out: &mut Vec<Instance>, world: &World, room: usize) {
    let floor = world.level.floor.as_ref().expect("층 안이다");
    for (n, door) in floor.passages.iter().enumerate() {
        for (at, inward) in door.ends {
            let behind = |i: usize| {
                let off = world.cameras[i].pose().eye - at;
                world.players[i].is_some() && off.dot(inward) < 0.0 && off.length() < 16.0
            };
            // 조각 방의 덮개와 물집의 천장은 문이 아니라 떨어지는 데다.
            if n != PUZZLE && floor.room(at) == room && !(0..2).any(behind) {
                put(out, GlaDoor, at - inward * 0.7, facing(inward), Vec3::ONE);
            }
        }
    }
}

// --- 유리와 빛 ---------------------------------------------------------------------

/// 납틀에 끼운 헌 유리. 조각의 빛깔은 모형의 정점에 있다. `moon`은 받는 달빛(0.15에서 1까지), `cover`는 뒤를 가리는 정도다.
pub fn glass(out: &mut Vec<Instance>, shape: Shape, at: Vec3, rot: Quat, size: Vec3, moon: f32, cover: f32) {
    out.push(Instance { form: LEADED, ..instance(shape, at, rot, size, Vec3::splat(moon).extend(cover), GLOW) });
}

/// 납틀 창 한 짝. `at`은 창턱의 가운데이고 +z가 안이다.
pub fn window(out: &mut Vec<Instance>, kind: usize, at: Vec3, rot: Quat, moon: f32) {
    let (frame, pane) = [(GlaWindowA, GlaPaneA), (GlaWindowB, GlaPaneB), (GlaWindowC, GlaPaneC)][kind % 3];
    put(out, frame, at, rot, Vec3::ONE);
    glass(out, pane, at, rot, Vec3::ONE, moon, 0.88);
}

/// 유리막의 모형(반폭, 높이)을 규칙의 크기로 늘이는 배율. `glass.py`의 `LEAF`와 같다.
fn sized([half, high]: [f32; 2]) -> Vec3 {
    Vec3::new(half / 2.2, high / 5.0, 1.0)
}

/// 선 유리막. `size`는 규칙의 `pane`에 준 반폭과 높이다. 빛이 여기서 멎고 있으면 유리 전체가 흐리게 밝다. 때가 앉아 막힌 데서 번진다.
pub fn pane(out: &mut Vec<Instance>, foot: Vec3, rot: Quat, size: [f32; 2], beams: &[Lamp]) {
    let plane = rot * Vec3::Z;
    let held = beams.iter().filter(|l| l.lit).map(|l| l.end).find(|end| { let off = *end - foot; off.dot(plane).abs() < 1.0 && off.y.abs() < size[1] && (off - plane * off.dot(plane)).with_y(0.0).length() < size[0] });
    put(out, GlaLeaf, foot, rot, sized(size));
    glass(out, GlaLeafGlass, foot, rot, sized(size), if held.is_some() { 1.0 } else { 0.45 }, 0.86);
    if let Some(end) = held {
        for (size, strength) in [(5.4, 0.30), (2.6, 0.45), (0.9, 0.7)] {
            fx::sprite(out, end, size, (MOONLIGHT, strength), (0, 0.0, 0.0));
        }
    }
}

/// 깨진 유리막. 틀에는 이 빠진 조각이, 발밑에는 쏟아진 조각이 남는다.
pub fn wreck(out: &mut Vec<Instance>, foot: Vec3, rot: Quat, size: [f32; 2]) {
    put(out, GlaWreck, foot, rot, sized(size));
    glass(out, GlaWreckGlass, foot, rot, sized(size), 0.6, 0.9);
    heap(out, 0, foot + rot * Vec3::new(-0.41 * size[0], 0.0, 0.5), rot);
    heap(out, 1, foot + rot * Vec3::new(0.36 * size[0], 0.0, -0.5), rot);
}

/// 떨어진 조각 더미.
pub fn heap(out: &mut Vec<Instance>, kind: usize, at: Vec3, rot: Quat) {
    let (lead, bits) = [(GlaHeapA, GlaHeapGlassA), (GlaHeapB, GlaHeapGlassB)][kind % 2];
    put(out, lead, at, rot, Vec3::ONE);
    glass(out, bits, at, rot, Vec3::ONE, 0.5, 0.95);
}

/// 거울 하나와 거기로 드는 달빛, 거기서 나가는 빛. 붙박이로 되던지는 거울은 삼발이 없이 작다.
fn mirror(out: &mut Vec<Instance>, world: &World, lamp: &Lamp, fed: Option<Vec3>, time: f32) {
    let (ahead, at) = (lamp.ray(), lamp.glass());
    let toward = (fed.unwrap_or(lamp.source) - at).normalize_or(Vec3::X);
    let normal = (ahead + toward).normalize_or(ahead);
    let rot = Quat::from_rotation_y(normal.x.atan2(normal.z)) * Quat::from_rotation_x(-normal.y.asin());
    let small = fed.is_some() && lamp.fixed();
    let size = if small { 0.55 } else { 1.0 };
    if !small {
        put(out, GlaStand, at, Quat::from_rotation_y(normal.x.atan2(normal.z)), Vec3::ONE);
    }
    put(out, GlaMirror, at, rot, Vec3::splat(size));
    glass(out, GlaSilver, at, rot, Vec3::splat(size), if lamp.lit { 1.0 } else { 0.3 }, 1.0);
    if fed.is_none() {
        ray(out, lamp.source, at, 0.17, 0.5, time);
    }
    if let Some(ice) = &lamp.ice {
        rime(out, world, ice, time);
    }
    if lamp.lit {
        fx::sprite(out, at + normal * 0.12, 1.2, (MOONLIGHT, 0.7), (1, 0.0, 0.0));
        ray(out, at, lamp.ice.as_ref().map_or(lamp.end, |ice| ice.from + Vec3::Y * 0.3), 0.15, 0.7, time);
    }
}

/// 추가 다 떨어지기까지의 틱.
const DROP: f32 = 26.0;

/// 빛추 하나. `at`은 둥근 유리의 가운데이고 `to`는 빛이 오는 쪽이다. 빛이 유리 뒤의 은 판을 밀면 판이 걸쇠를 들고, 걸쇠가 놓은 쇠추가 떨어지며 사슬을 당긴다. `age`는 켜진 뒤의 틱이다. 사슬이 나가는 도르래의 자리를 돌려준다.
pub fn lock(out: &mut Vec<Instance>, at: Vec3, to: Vec3, age: Option<f32>, time: f32) -> Vec3 {
    let rot = facing(to);
    let spot = |x: f32, y: f32, z: f32| at + rot * Vec3::new(x, y, z);
    let part = |from: f32, long: f32| age.map_or(0.0, |a| ((a - from) / long).clamp(0.0, 1.0));
    let (pushed, lifted, fell) = (part(0.0, 5.0), part(3.0, 6.0), part(7.0, DROP - 7.0).powi(2));
    put(out, GlaLock, at, rot, Vec3::ONE);
    put(out, GlaPlate, spot(0.0, 0.0, -0.06 - 0.16 * pushed), rot, Vec3::ONE);
    put(out, GlaLatch, spot(0.04, 0.0, -0.40), rot * Quat::from_rotation_z(0.42 * lifted), Vec3::ONE);
    let top = spot(0.70, 0.10 - 1.05 * fell, -0.20);
    put(out, GlaWeight, top, rot, Vec3::ONE);
    let wheel = spot(0.70, 0.86, -0.20);
    devices::cord(out, CordChain, top, wheel, 0.8);
    glass(out, GlaLens, at, rot, Vec3::ONE, if age.is_some() { 1.0 } else { 0.55 }, if age.is_some() { 0.9 } else { 0.62 });
    if age.is_some() {
        // 켜진 유리는 빛이 떠난 뒤에도 갇힌 달빛으로 숨 쉰다.
        fx::sprite(out, spot(0.0, 0.0, 0.1), 1.6, (MOONLIGHT, 0.5 + 0.06 * (time * 1.7).sin()), (0, 0.0, 0.0));
    }
    wheel
}

/// 스위치의 그림. 빛추와, 집거나 닿는 것은 여기서 그리고, 나머지(쐐기, 물통)와 빛추의 추가 당기는 것은 방의 `gear`가 그린다.
pub fn gear(out: &mut Vec<Instance>, world: &World, s: &Switch, (on, age): (bool, Option<f32>), time: f32) {
    // 처음부터 켜져 있던 것은 오래전에 켜진 것으로 친다. 추가 이미 바닥에 있다.
    let age = on.then(|| age.unwrap_or(f32::MAX));
    let mut wheel = None;
    match s.kind {
        SwitchKind::Landing => {
            let lamps = &world.level.floor.as_ref().expect("층 안이다").crystal.lamps;
            let from = lamps.iter().find(|l| l.eyes.iter().any(|e| e.1.distance(s.pos) < 0.1)).map_or(s.pos + Vec3::X, Lamp::glass);
            wheel = Some(lock(out, s.pos, from - s.pos, age, time));
        }
        SwitchKind::Orb(_) => crate::roof::gear(out, s.pos, on, time),
        SwitchKind::Touch => {
            let turned = worn::cranked(age.unwrap_or(0.0));
            worn::winch(out, (VilPost, VilWheel), (s.pos - Vec3::Y * 0.5, Quat::IDENTITY), (Vec3::new(0.0, 1.05, 0.26), 0.8), (turned, on), time);
        }
        _ => {}
    }
    let rooms = [gallery::gear, puzzle::gear, flume::gear, cascade::gear, rose::gear];
    if let Some(own) = world.room().and_then(|room| rooms.get(room)) {
        own(out, world, s, age, wheel, time);
    }
}

// --- 벽과 길 -----------------------------------------------------------------------

/// +z가 `to`를 보게 세운다.
pub fn facing(to: Vec3) -> Quat {
    Quat::from_rotation_y(to.x.atan2(to.z))
}

/// 벽 한 칸(15도, 폭 4.3)의 안쪽 반지름. `glass.py`의 `FACE`와 같다.
pub const FACE: f32 = 16.4;

/// 벽 한 칸. `foot`은 안쪽 면의 밑이고 `away`가 밖이다. 0은 창, 1은 회칠, 2는 무너져 하늘이 보이는 데다. `wide`는 반지름이 다른 둥근 벽에 맞추는 배율이다.
pub fn bay(out: &mut Vec<Instance>, kind: usize, foot: Vec3, away: Vec3, wide: f32) {
    let rot = Quat::from_rotation_y((-away.z).atan2(away.x));
    put(out, [GlaBay0, GlaBay1, GlaBay2][kind], foot - away * FACE * wide, rot, Vec3::new(wide, 1.0, wide));
    if kind == 0 {
        let luck = (random((foot.x * 7.0 + foot.z * 13.0) as i32 as u32) * 3.0) as usize;
        // 유리는 벽의 두께 가운데에 끼웠다.
        window(out, luck, foot + away * 0.38 + Vec3::Y * 2.5, facing(-away), 0.75);
    }
}

/// 둥근 벽 한 바퀴. 각마다의 칸은 `kind`가 고르고 없으면 비운다. `foot`은 그 각의 바닥이다.
pub fn round(out: &mut Vec<Instance>, axis: Vec3, r: f32, foot: impl Fn(f32) -> f32, kind: impl Fn(f32) -> Option<usize>) {
    for k in 0..24 {
        let a = 7.5 + 15.0 * k as f32;
        if let Some(kind) = kind(a) {
            let away = turn(a) * Vec3::X;
            bay(out, kind, (axis + away * r).with_y(foot(a)), away, r / FACE);
        }
    }
}

/// 꺾인 길을 `step`마다 짚은 자리와 가는 쪽.
pub fn along(road: &[Vec3], step: f32) -> Vec<(Vec3, Vec3)> {
    let long: f32 = road.windows(2).map(|p| p[0].distance(p[1])).sum();
    let count = (long / step).round().max(1.0);
    let step = long / count;
    let (mut out, mut far, mut next) = (vec![], 0.0, step / 2.0);
    for pair in road.windows(2) {
        let leg = pair[0].distance(pair[1]);
        while next <= far + leg && out.len() < count as usize {
            out.push((pair[0].lerp(pair[1], (next - far) / leg), (pair[1] - pair[0]) / leg));
            next += step;
        }
        far += leg;
    }
    out
}

/// 두 점 사이의 들보. `thick`이 1이면 폭이 0.3이다.
pub fn beam(out: &mut Vec<Instance>, from: Vec3, to: Vec3, thick: f32) {
    put(out, GlaTimber, from, Quat::from_rotation_arc(Vec3::Y, (to - from).normalize_or(Vec3::Y)), Vec3::new(thick, from.distance(to), thick));
}

/// 굽은 길에 가로로 깐 널과 그 밑의 두 도리. 윗면이 길의 점들을 지난다.
pub fn boards(out: &mut Vec<Instance>, road: &[Vec3], half: f32) {
    for (n, (at, dir)) in along(road, 0.46).into_iter().enumerate() {
        let luck = |k: u32| random(n as u32 * 31 + k + (at.x * 3.0).abs() as u32);
        let side = Vec3::Y.cross(dir).normalize_or(Vec3::X);
        let rot = Quat::from_mat3(&Mat3::from_cols(side, dir.cross(side), dir)) * Quat::from_rotation_y((luck(0) - 0.5) * 0.05);
        // 낡아 끝이 들쭉날쭉하고, 몇 장은 조금 내려앉았다.
        put(out, if luck(1) < 0.5 { GlaPlank0 } else { GlaPlank1 }, at + side * (luck(2) - 0.5) * 0.10 - Vec3::Y * 0.02 * luck(3), rot, Vec3::new(2.0 * half + 0.16 * luck(4), 1.0, 1.0));
    }
    for by in [half - 0.35, 0.35 - half] {
        let edge = sim::glass::beside(road, by);
        let mut last = edge[0];
        for p in edge.iter().skip(1) {
            if p.distance(last) > 1.8 || std::ptr::eq(p, &edge[edge.len() - 1]) {
                beam(out, last - Vec3::Y * 0.24, *p - Vec3::Y * 0.24, 0.85);
                last = *p;
            }
        }
    }
}

/// 길의 옆에 이어 세운 허리 높이의 쇠난간.
pub fn rail(out: &mut Vec<Instance>, road: &[Vec3]) {
    for (at, dir) in along(road, 1.6) {
        put(out, GlaRail, at, facing(dir.cross(Vec3::Y)), Vec3::ONE);
    }
}

/// 길을 받치는 기둥 한 쌍. `ground`까지 내려간다.
pub fn props(out: &mut Vec<Instance>, road: &[Vec3], half: f32, step: f32, ground: f32) {
    for (at, dir) in along(road, step).into_iter().filter(|(at, _)| at.y > ground + 0.8) {
        let side = dir.with_y(0.0).normalize().cross(Vec3::Y) * (half - 0.35);
        let tops = [at + side, at - side].map(|p| p - Vec3::Y * 0.40);
        tops.iter().for_each(|p| beam(out, p.with_y(ground), *p, 1.0));
        beam(out, tops[0] + (tops[0] - tops[1]) * 0.12, tops[1] + (tops[1] - tops[0]) * 0.12, 0.9);
        if at.y - ground > 3.0 {
            beam(out, tops[0] - Vec3::Y * 2.4, tops[1] - Vec3::Y * 0.2, 0.55);
        }
    }
}

/// 돌로 쌓은 둥근 기둥. `top`은 꼭대기의 가운데다.
pub fn pillar(out: &mut Vec<Instance>, top: Vec3, r: f32, deep: f32) {
    const HIGH: f32 = 5.0;
    for n in 0..(deep / HIGH).ceil() as u32 {
        for k in 0..8 {
            put(out, GlaTower, top - Vec3::Y * (0.06 + HIGH * (n + 1) as f32), turn(45.0 * k as f32 + 17.0 * n as f32), Vec3::new(r / 9.0, 1.0, r / 9.0));
        }
    }
    // 한 겹 밑에 돌려 깐 돌이 벌어진 줄눈을 메운다.
    for (down, a) in [(0.0, 0.0), (0.04, 11.0)] {
        put(out, GlaCap, top - Vec3::Y * down, turn(top.x * 7.0 + a), Vec3::new(r / 1.02, 1.6, r / 1.02));
    }
}

/// 고인 물.
pub fn pool(out: &mut Vec<Instance>, at: Vec3, r: f32) {
    out.push(Instance { form: RUNNING, ..instance(Cylinder, at, Quat::IDENTITY, Vec3::new(2.0 * r, 0.05, 2.0 * r), hex(WATER).extend(0.92), GLOW) });
}
/// 흐르는 물 한 자락. 속이 비치지 않는 물 위에 흐르는 결을 옅게 얹는다. `bend`와 `far`는 `gutter::flow`의 것이고, `quick`은 물살의 세기(0~1)다.
pub fn stream(out: &mut Vec<Instance>, [from, to]: [Vec3; 2], wide: f32, bend: f32, far: f32, quick: f32) {
    let ahead = (to - from).normalize();
    let side = Vec3::Y.cross(ahead).normalize();
    let rot = Quat::from_mat3(&Mat3::from_cols(side, ahead.cross(side), ahead));
    // 굽은 데의 바깥쪽이 벌어지지 않을 만큼 길다.
    let long = from.distance(to) * (1.0 + bend.abs() * wide / 2.0) + 0.02;
    // 두께가 있으면 옆면의 흰 물거품이 자락마다 금으로 선다.
    out.push(Instance { form: RUNNING, ..instance(Box, from.midpoint(to) - Vec3::Y * 0.06, rot, Vec3::new(wide, 1e-5, long), hex(WATER).extend(1.0), GLOW) });
    gutter::flow(out, [from, to], wide, bend, far, (WATER, 0.5 * quick));
}

/// 물의 빛깔.
pub const WATER: u32 = 0x1c2f30;

/// 집 바깥의 달밤. 산과 숲이다.
pub fn surround(out: &mut Vec<Instance>, room: usize) {
    [gallery::beyond, puzzle::beyond, flume::beyond, cascade::beyond, rose::beyond][room](out);
    let ground = [-14.0, -20.0, -8.0, -9.0, -12.0][room];
    let foot = AXIS[room] + Vec3::Y * ground;
    put(out, VilYard, foot, Quat::IDENTITY, Vec3::new(5.0, 1.0, 5.0));
    for ridge in RIDGES {
        put(out, ridge, foot - Vec3::Y * 4.0, Quat::from_rotation_y(0.7 + room as f32), Vec3::new(170.0, 66.0, 170.0));
    }
    let [west, east] = sim::glass::SPANS[room];
    for n in 0..90u32 {
        let luck = |k: u32| random(n * 29 + k + 26100 + room as u32 * 700);
        let (a, r) = (TAU * luck(0), (east - west) / 2.0 + 14.0 + 44.0 * luck(1));
        let at = Vec3::new((west + east) / 2.0 + r * a.cos(), ground - 0.3, r * a.sin());
        let (shape, size) = [(VilTree, 1.3), (VilDeadTree, 1.4), (VilTreeB, 1.3), (VilBoulder, 1.6), (VilDeadTree, 1.1), (VilTree, 1.6)][n as usize % 6];
        put(out, shape, at, Quat::from_rotation_y(luck(2) * TAU), Vec3::splat(size * (0.8 + 0.6 * luck(3))));
    }
}

/// 상자의 x처럼 바깥을 보는 각에서, x가 각이 커지는 쪽이고 z가 밖인 모형을 세운다.
pub fn tangent(a: f32) -> Quat {
    turn(a) * Quat::from_rotation_y(FRAC_PI_2)
}

#[cfg(test)]
mod tests;
