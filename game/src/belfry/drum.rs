//! 방3 "돌 켜는 통"의 모습. 자리와 규칙은 `sim::belfry::drum`, 모형은 `assets/scans/bel_drum.py`가 정한다.

use std::f32::consts::{PI, TAU};

use glam::{Quat, Vec3};
use sim::World;
use sim::belfry::drum::{
    BARREL, BEAT, CLEAR, CLOTH, COMBS, CRACK, CREAK, DECK, FLOOR, HIT, MAST, MAUL, MISS, NOTES, PERCHES, READY, SPRUNG, STONE, TEETH, angle, crest, due, height, open, tip, tooth,
};
use sim::belfry::{AXIS, DRUM, WALL, spot, turn};
#[cfg(test)]
use sim::belfry::{SHAFT, polar};

use crate::devices;
use crate::fx;
use crate::hall::{Lamp, Mood};
use crate::models::{hex, instance, random};
use crate::render::{GLOW, Instance};
use crate::roof::put;
use crate::shapes::Shape::{self, *};
use crate::sound::{HISS, IRON, Note, TAIKO, WOOD};
use crate::worn;

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[
    (DruBarrel, "DruBarrel"),
    (DruTooth, "DruTooth"),
    (DruToothB, "DruToothB"),
    (DruShelf, "DruShelf"),
    (DruComb, "DruComb"),
    (DruRail, "DruRail"),
    (DruWeight, "DruWeight"),
    (DruCloth, "DruCloth"),
    (DruClothB, "DruClothB"),
    (DruSill, "DruSill"),
    (DruStoneL, "DruStoneL"),
    (DruStoneR, "DruStoneR"),
    (DruChisel, "DruChisel"),
    (DruMaul, "DruMaul"),
    (DruPost, "DruPost"),
    (DruShutter, "DruShutter"),
    (DruTrack, "DruTrack"),
    (DruStool, "DruStool"),
    (DruStoolNew, "DruStoolNew"),
    (DruChips, "DruChips"),
    (DruLantern, "DruLantern"),
];

/// 태엽의 기둥 넷. 앞의 둘은 다리에, 뒤의 둘은 돌 옆에 있고 둘씩 1P와 2P의 것이다. (반지름, 각, 높이)
const KEYS: [[f32; 3]; 4] = [[18.6, 170.2, 14.0], [18.6, 189.8, 14.0], [18.6, 13.0, FLOOR], [18.6, -13.0, FLOOR]];
/// 메의 굴대가 걸린 높이와, 다 쳐들었을 때와 정에 닿았을 때의 각.
const PIVOT: f32 = 2.95;
const SWING: [f32; 2] = [0.95, -0.02];
/// 이웃 방에서 본 통이 멎은 자리.
const IDLE: f32 = 0.17;
/// 숙소 마루의 밑, 구멍의 가장자리를 따라 매단 등의 각. 이와 통의 바깥 낯을 비추며 오르는 길을 따라 돈다.
const EAVES: [f32; 6] = [158.0, 202.0, 238.0, 298.0, 330.0, 20.0];
/// 등을 매단 이.
const HUNG: [usize; 5] = [1, 3, 5, 7, 9];
const DUST: u32 = 0x8a7f6c;
/// 벽의 창(`BelWall2`) 가운데 이 방에서 보이는 것의 각과 높이. 맨 앞은 문의 위, 나머지는 통의 둘레다. 안개 낀 낮빛이 든다.
const WINDOWS: [[f32; 2]; 5] = [[0.0, 31.7], [135.0, 17.7], [225.0, 17.7], [315.0, 17.7], [45.0, 17.7]];
const DAY: u32 = 0xc4d2dc;

/// 움직이지 않는 것.
pub fn decor(out: &mut Vec<Instance>) {
    let at = |r: f32, a: f32, y: f32| spot(DRUM, r, a, y);
    for [a, y] in PERCHES {
        put(out, DruSill, at(20.2, a, y), turn(a), Vec3::ONE);
    }
    let (_, [low, _], [from, to]) = CLOTH;
    for k in 0..((to - from) / 15.0) as u32 {
        put(out, if k % 2 == 0 { DruCloth } else { DruClothB }, at(0.0, 0.0, low), turn(from + 15.0 * (k as f32 + 0.5)), Vec3::ONE);
    }
    // 삼베의 마지막 자락을 맨 기둥
    let last = |y: f32| at(CLOTH.0 + 0.14, to, y);
    super::beam(out, last(FLOOR - 0.15), last(CLOTH.1[1] + 0.1), 0.38);
    for a in EAVES {
        put(out, DruLantern, eave(a) + Vec3::Y * 0.52, turn(a), Vec3::splat(1.3));
    }
    for [a, y] in WINDOWS {
        out.push(instance(Box, at(WALL + 0.2, a, y), turn(a) * Quat::from_rotation_y(PI / 2.0), Vec3::new(1.2, 2.1, 0.02), (hex(DAY) * 1.1).extend(1.0), GLOW));
    }
    for [r, a, y] in KEYS {
        put(out, BelKey, at(r, a, y), turn(a) * Quat::from_rotation_y(PI / 2.0), Vec3::ONE);
    }
    put(out, DruTrack, at(20.55, 0.0, FLOOR), Quat::IDENTITY, Vec3::ONE);
    for side in [1.0, -1.0] {
        let foot = at(STONE.0, 0.0, FLOOR) + Vec3::Z * side * MAUL;
        put(out, DruPost, foot, Quat::IDENTITY, Vec3::ONE);
        // 메가 칠 때 밀리지 않게 뒤의 벽에 괸 버팀목
        for y in [0.9, 2.3] {
            super::beam(out, foot + Vec3::Y * y, foot + Vec3::new(1.5, y, 0.0), 0.5);
        }
    }
    // 석공 여섯의 자리. 문에서 먼 넷은 오래 비었고 가까운 둘에는 새 자루가 놓였다.
    for (n, a) in [34.0, 49.0, 66.0, -34.0, -50.0, -68.0].into_iter().enumerate() {
        let fresh = n % 3 == 0;
        put(out, if fresh { DruStoolNew } else { DruStool }, at(18.9 + 0.5 * random(n as u32), a, FLOOR), turn(a) * Quat::from_rotation_y(PI + 0.7 * random(n as u32 + 9)), Vec3::ONE);
        put(out, DruChips, at(18.3, a + 4.5, FLOOR), turn(a * 3.0), Vec3::splat(0.55 + 0.3 * random(n as u32 + 20)));
    }
    for (r, a, size) in [(18.4, 6.6, 0.9), (18.3, -6.4, 0.8), (20.0, 197.0, 1.0), (16.9, 192.5, 0.5)] {
        put(out, DruChips, at(r, a, if a > 90.0 { 14.0 } else { FLOOR }), turn(a * 5.0), Vec3::splat(size));
    }
}

/// 통과 이, 긁개와 돌추. `lift`는 긁개가 튀어 오른 높이다.
fn machine(out: &mut Vec<Instance>, room: usize, value: f32, combs: [f32; 2]) {
    let axis = AXIS[room];
    put(out, DruBarrel, axis + Vec3::Y * BARREL.1[0], turn(angle(0, value)), Vec3::ONE);
    put(out, DruShelf, axis + Vec3::Y * DECK, turn(angle(0, value)), Vec3::ONE);
    for n in 0..TEETH {
        put(out, if n % 2 == 0 { DruTooth } else { DruToothB }, axis + Vec3::Y * height(n), turn(angle(n, value)), Vec3::ONE);
    }
    let (r, [foot, top]) = MAST;
    for (a, tip) in COMBS.into_iter().zip(combs) {
        put(out, DruRail, axis + Vec3::Y * foot, turn(a), Vec3::ONE);
        put(out, DruComb, axis + Vec3::Y * tip, turn(a), Vec3::ONE);
        // 긁개에서 도르래를 넘어 돌추까지 한 줄이다. 긁개가 오르면 돌추가 내린다.
        let side = turn(a) * Vec3::Z;
        let (pulley, ring) = (spot(room, r, a, top + 0.12) + side * 0.62, spot(room, r, a, tip + 2.9) + side * 0.42);
        let load = spot(room, r, a, top - 0.9 - (tip - DECK - CLEAR)) + side * 0.86;
        put(out, BelWheel, pulley, turn(a) * Quat::from_rotation_y(PI / 2.0) * Quat::from_rotation_z(tip / 0.24), Vec3::new(0.24, 0.24, 0.7));
        devices::cord(out, CordChain, ring, pulley - side * 0.2, 0.7);
        devices::cord(out, CordChain, load, pulley + side * 0.24, 0.7);
        put(out, DruWeight, load, turn(a), Vec3::ONE);
    }
}

/// 이 방의 길과 장치가 멎은 모습. 탑의 다섯 방(`room`)에 저마다 한 번씩 그려, 이웃 방에서도 보인다. 제 방에서 움직이는 것은 `room`이 제 방이면 빼고 `scene`에서 그린다.
pub fn still(out: &mut Vec<Instance>, room: usize) {
    if room != DRUM {
        machine(out, room, IDLE, COMBS.map(|a| crest(a, IDLE) + CLEAR));
    }
}

/// 매 프레임 그리는 장치.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let Some(floor) = &world.level.floor else { return };
    let works = &floor.belfry.drum;
    let slide = |n: usize| floor.sets[n].was + (floor.sets[n].value - floor.sets[n].was) * t;
    let value = slide(works.set);
    let combs = works.combs.map(|n| tip(slide(n)));
    machine(out, DRUM, value, combs);

    // 이의 밑에 매단 등. 낮은 데에서 올려다보아도 이가 감아 오르는 줄이 보인다.
    for n in HUNG {
        let at = lantern(n, value);
        put(out, DruLantern, at + Vec3::Y * 0.52, turn(angle(n, value)), Vec3::ONE);
        worn::fire(out, at - Vec3::Y * 0.04, 0.13, 1.0, time, n as u32 * 5 + 90);
    }
    for (n, a) in EAVES.into_iter().enumerate() {
        worn::fire(out, eave(a) - Vec3::Y * 0.12, 0.17, 1.0, time, n as u32 * 5 + 130);
    }
    // 긁개가 이를 훑는 동안 살의 끝에서 돌가루가 흘러내린다.
    for (k, (a, tip)) in COMBS.into_iter().zip(combs).enumerate() {
        let near = works.lift < 0.1 && works.pace > 0.05 && tip - crest(a, value) < 0.5;
        for n in 0..if near { 14u32 } else { 0 } {
            let luck = |i: u32| random(n * 17 + i + k as u32 * 300 + 17900);
            let life = (time * (0.7 + 0.5 * luck(0)) + luck(1)).fract();
            let at = spot(DRUM, 7.8 + 5.2 * luck(2), a - 1.5 - 3.0 * life * works.pace.min(1.5), tip - CLEAR + 0.05 + 0.25 * life - 1.6 * life * life);
            fx::puff(out, at, 0.55 + 0.4 * luck(3), hex(DUST) * 0.55, (n + 31, life));
        }
    }
    // 창에서 비스듬히 내리는 낮빛의 줄기
    for [a, y] in WINDOWS {
        for n in 0..12 {
            let p = n as f32 / 11.0;
            fx::sprite(out, spot(DRUM, WALL - 0.4 - 7.5 * p, a, y - 6.5 * p), 1.7 + 1.6 * p, (hex(DAY), 0.075 * (1.0 - 0.8 * p)), (0, 0.0, 0.0));
        }
    }
    // 태엽. 앞의 둘은 다리에, 뒤의 둘은 돌 옆에서 돈다.
    let rung = open(world);
    for (n, [r, a, y]) in KEYS.into_iter().enumerate() {
        let i = n % 2;
        let own = if world.solo() { world.players.iter().position(Option::is_some).unwrap_or(0) } else { i };
        let wound = if works.arbor.keys[own] { works.arbor.taut as f32 / sim::clock::arbor::COCKED as f32 } else { 0.0 };
        let struck = (-(world.tick.saturating_sub(works.struck[i]) as f32) / 9.0).exp();
        let spin = if n < 2 { value * TAU * if i == 0 { 4.0 } else { -4.0 } + wound * 2.4 } else { -1.6 * struck };
        put(out, BelCrank, spot(DRUM, r, a, y + 1.0), turn(a) * Quat::from_rotation_y(PI / 2.0) * Quat::from_rotation_z(spin), Vec3::ONE);
    }

    // 문을 누르는 돌과 정과 메
    let apart = slide(works.halves[0]) * STONE.2;
    let at = spot(DRUM, STONE.0, 0.0, FLOOR);
    let hits = works.hits.iter().filter(|h| **h == Some(true)).count() as f32 + if sim::belfry::drum::strikers(world).contains(&false) { 2.0 * due(works.beat).0 as f32 / 4.0 } else { 0.0 };
    let deep = (hits / 12.0).min(1.0);
    for (shape, side) in [(DruStoneR, 1.0), (DruStoneL, -1.0)] {
        // 정이 들어간 만큼 틈이 벌어지고, 갈라지면 두 쪽이 바깥으로 눕는다.
        put(out, shape, at + Vec3::Z * side * (0.62 + 0.10 * deep + apart), Quat::from_rotation_x(side * 0.22 * (apart / STONE.2)), Vec3::ONE);
    }
    let top = 2.0 * STONE.1.y;
    if !rung {
        put(out, DruChisel, at + Vec3::Y * (top - 0.32 - 0.62 * deep), Quat::IDENTITY, Vec3::ONE);
    }
    let head = top + 0.88 - 0.62 * deep;
    let beat = works.beat as f32 + if works.beat > 0 { t } else { 0.0 };
    let (now, left) = due(works.beat);
    for i in 0..2 {
        let side = if i == 0 { -1.0 } else { 1.0 };
        let mine = works.beat > 0 && !rung && NOTES[now] == i;
        // 제 박이 오면 메가 천천히 들리고, 태엽을 치면 떨어진다. 치지 않으면 든 채로 있다가 다음 박을 기다린다.
        let since = world.tick.saturating_sub(works.struck[i]) as f32 + t;
        let low = ((head + 0.42 - PIVOT) / 2.72).asin();
        let raised = if mine { ((beat - (READY + now as u32 * BEAT) as f32) / BEAT as f32 + 1.0).clamp(0.0, 1.0).powf(0.6) } else { 0.45 };
        let fall = (1.0 - since / 5.0).clamp(0.0, 1.0);
        let rest = (since / 26.0).clamp(0.0, 1.0);
        let up = low + (SWING[0] - low) * raised * if since < 26.0 { rest * rest } else { 1.0 } + (SWING[0] - low) * 0.5 * fall * fall;
        let pivot = at + Vec3::new(0.0, PIVOT, side * MAUL);
        let face = Quat::from_rotation_y(if i == 0 { 0.0 } else { PI });
        put(out, DruMaul, pivot, face * Quat::from_rotation_x(-up), Vec3::ONE);
        // 메의 꼬리에서 태엽까지 사슬
        let tail = pivot + face * Quat::from_rotation_x(-up) * Vec3::NEG_Z * 0.72;
        let [r, a, y] = KEYS[2 + usize::from(side > 0.0)];
        devices::cord(out, CordChain, spot(DRUM, r, a, y + 1.0), tail, 0.6);
        // 두 기름 접시. 두드릴 사람 쪽의 불이 크게 인다.
        let bright = if mine { 0.65 + 0.35 * (1.0 - left.unsigned_abs() as f32 / BEAT as f32) } else { 0.28 };
        let dish = at + Vec3::new(0.0, 3.5, side * MAUL);
        worn::fire(out, dish, if mine { 0.50 } else { 0.24 }, bright, time, 40 + i as u32);
        if mine {
            // 메의 머리가 떨어질 자리로 조여 오는 옅은 불빛
            fx::sprite(out, at + Vec3::Y * head, 1.0 + 1.6 * (left as f32 - t).max(0.0) / BEAT as f32, (hex(0xffb868), 0.55), (0, 0.0, 0.0));
        }
    }
    put(out, DruShutter, spot(DRUM, 20.6, 0.0, FLOOR + 3.45 * slide(works.shutter)), Quat::IDENTITY, Vec3::ONE);

    // 긁개 밑에 다다른 사람에게는 닿을 살의 끝이 달아올라 보인다.
    for p in world.players.iter().flatten().filter(|p| p.active()) {
        if tooth(value, p.pos).is_some() && works.lift < 0.5 {
            for (a, tip) in COMBS.into_iter().zip(combs) {
                let near = spot(DRUM, sim::belfry::polar(DRUM, p.pos)[0], a, tip + 0.1);
                let far = near.distance(p.pos.with_y(near.y));
                if far < 6.0 {
                    fx::sprite(out, near, 1.3, (hex(0xff7a30), 0.35 * (1.0 - far / 6.0)), (0, 0.0, 0.0));
                }
            }
        }
    }
}

/// `n`번 이의 바깥 귀 밑에 매단 등의 불. 이 위는 긁개가 훑고 지나므로 밑에 달았다.
fn lantern(n: usize, value: f32) -> Vec3 {
    spot(DRUM, 12.3, angle(n, value) + 8.0, height(n) - 0.9)
}

fn eave(a: f32) -> Vec3 {
    spot(DRUM, 14.25, a, FLOOR - 1.05)
}

/// 이 방의 떠도는 빛. 도는 등과, 문 위의 창에서 돌로 내리는 안개 낀 볕이다.
pub fn glow(world: &World, t: f32, mood: &mut Mood, lamps: &mut Vec<Lamp>) {
    let Some(floor) = world.level.floor.as_ref().filter(|_| world.place() == sim::castle::Place::Belfry && world.room() == Some(DRUM)) else { return };
    let set = &floor.sets[floor.belfry.drum.set];
    let value = set.was + (set.value - set.was) * t;
    // 창 다섯에서 드는 안개 낀 낮빛에 이웃 방보다 밝다.
    mood.low *= 1.7;
    mood.high *= 1.9;
    let warm = Vec3::new(1.0, 0.66, 0.32);
    lamps.extend(HUNG.map(|n| Lamp { at: lantern(n, value) - Vec3::Y * 0.2, radius: 12.0, color: warm * 16.0, seed: n as f32 }));
    lamps.extend(EAVES.map(|a| Lamp { at: eave(a) - Vec3::Y * 0.3, radius: 15.0, color: warm * 60.0, seed: a }));
    // 벽의 턱에 세운 등은 통을 비추라고 심지를 돋운 것이라 멀리까지 닿는다.
    lamps.extend(PERCHES.into_iter().chain([[169.5, 14.0]]).map(|[a, y]| Lamp { at: spot(DRUM, 18.6, a, y + 2.2), radius: 17.0, color: warm * 34.0, seed: a }));
    // 창의 낮빛. 문 앞에서는 등과 접시의 불이 이보다 세다.
    let day = Vec3::new(0.86, 0.90, 0.94);
    lamps.extend(WINDOWS.map(|[a, y]| Lamp { at: spot(DRUM, 17.0, a, y - 1.5), radius: 15.0, color: day * 24.0, seed: 0.0 }));
    lamps.extend([-1.0, 1.0].map(|side| Lamp { at: spot(DRUM, STONE.0 - 1.4, 0.0, FLOOR + 3.6) + Vec3::Z * side * MAUL, radius: 12.0, color: warm * 26.0, seed: side }));
}

const fn note(voice: &'static crate::sound::Voice, at: f32, len: f32, from: f32, to: f32, gain: f32) -> Note {
    Note::new(voice, at, len, from, to, gain)
}

/// `Event::Cue(8 * 방 + n)`의 소리.
pub const SOUNDS: [super::Sound; 8] = [
    // 통이 이 하나만큼 돌며 삐걱인다
    (0.22, &[note(&WOOD, 0.0, 0.10, 150.0, 120.0, 0.7), note(&HISS, 0.02, 0.30, 700.0, 420.0, 0.25), note(&WOOD, 0.13, 0.08, 118.0, 104.0, 0.5)]),
    // 되튄 긁개가 기둥을 타고 튀어 오른다
    (0.65, &[note(&IRON, 0.0, 0.30, 220.0, 260.0, 0.6), note(&HISS, 0.0, 0.35, 1800.0, 4200.0, 0.45), note(&TAIKO, 0.02, 0.30, 90.0, 62.0, 0.7), note(&IRON, 0.18, 0.25, 330.0, 300.0, 0.4)]),
    // 멈춤쇠
    (0.40, &[note(&IRON, 0.0, 0.08, 620.0, 600.0, 0.5), note(&WOOD, 0.01, 0.08, 260.0, 220.0, 0.6)]),
    // 메가 정을 때린다
    (0.60, &[note(&IRON, 0.0, 0.22, 480.0, 470.0, 0.6), note(&TAIKO, 0.0, 0.26, 120.0, 70.0, 0.8), note(&HISS, 0.01, 0.10, 3000.0, 2000.0, 0.35)]),
    // 빗맞은 메가 돌을 긁는다
    (0.35, &[note(&WOOD, 0.0, 0.12, 170.0, 120.0, 0.7), note(&HISS, 0.0, 0.16, 1300.0, 700.0, 0.4)]),
    // 돌이 갈라져 두 쪽으로 눕는다
    (0.70, &[note(&HISS, 0.0, 0.30, 4200.0, 900.0, 0.7), note(&TAIKO, 0.02, 0.5, 95.0, 40.0, 0.9), note(&TAIKO, 0.30, 0.5, 70.0, 36.0, 0.8), note(&WOOD, 0.42, 0.2, 140.0, 80.0, 0.6), note(&IRON, 0.62, 0.3, 300.0, 280.0, 0.3)]),
    // 정이 튀어나와 처음부터
    (0.45, &[note(&IRON, 0.0, 0.2, 520.0, 380.0, 0.5), note(&WOOD, 0.12, 0.12, 200.0, 140.0, 0.6), note(&WOOD, 0.26, 0.12, 150.0, 110.0, 0.5)]),
    // 저 위에서 누가 나무를 한 번 두드린다
    (0.45, &[note(&TAIKO, 0.0, 0.7, 74.0, 60.0, 0.6), note(&WOOD, 0.0, 0.20, 96.0, 84.0, 0.8), note(&WOOD, 0.34, 0.16, 92.0, 80.0, 0.25)]),
];

/// `Event::Cue(8 * 방 + n)`이 난 자리에 피는 빛. `n`은 0에서 7까지다.
pub fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    let puffs = |out: &mut Vec<Instance>, count: u32, wide: f32, size: f32, last: f32| {
        for i in 0..count {
            let luck = |k: u32| random(seed.wrapping_add(i * 13 + k));
            let part = age / last / (0.7 + 0.3 * luck(0));
            if part < 1.0 {
                let way = Quat::from_rotation_y(luck(1) * TAU) * Vec3::X;
                fx::puff(out, at + way * wide * (0.3 + part.sqrt()) + Vec3::Y * (luck(2) * 0.6 + part * 0.5), size, hex(DUST) * 0.5, (seed + i, part));
            }
        }
    };
    match n {
        CREAK => {
            // 삐걱일 때마다 두 긁개 밑에서 돌가루가 한 줌 쏟아진다.
            COMBS.into_iter().for_each(|a| fx::rubble(out, spot(DRUM, 10.0, a, at.y - 0.6), age, (5, 0.07), 0x9a907e, seed + a as u32));
        }
        SPRUNG => {
            for a in COMBS {
                fx::sparks(out, spot(DRUM, MAST.0 - 0.3, a, at.y + 0.04 * age), age, (12, 3.0), seed + a as u32);
            }
            puffs(out, 8, 1.4, 1.6, 50.0);
        }
        HIT => {
            fx::sparks(out, at + Vec3::Y * 0.6, age, (12, 3.4), seed);
            fx::rubble(out, at, age, (9, 0.09), 0xb8ae9a, seed);
            puffs(out, 4, 0.5, 0.9, 36.0);
        }
        MISS => puffs(out, 4, 0.5, 0.8, 30.0),
        CRACK => {
            fx::rubble(out, at - Vec3::Y * 0.8, age, (26, 0.22), 0xb8ae9a, seed);
            puffs(out, 18, 2.2, 2.4, 58.0);
        }
        _ => {}
    }
}

/// 사람이 디디는 이 방의 모형. 발밑에 그림이 있는지 재는 시험이 읽는다.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[DruTooth, DruToothB, DruShelf];

/// 길이 지나지만 `decor`와 `still`에 발판이 없는 자리. 통과 이는 `scene`이 그린다.
#[cfg(test)]
pub fn bare(p: Vec3) -> bool {
    polar(DRUM, p)[0] < SHAFT + 0.2
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 도는 이의 그림이 규칙의 발판과 같은 자리에 있다.
    #[test]
    fn the_teeth_are_drawn_where_they_carry() {
        let models = crate::shapes::pack(crate::shapes::BELFRY);
        let top = |shape: Shape| {
            let (_, n) = crate::shapes::packed(shape as u32).unwrap();
            let own = &models.vertices[models.ranges[n].start as usize..models.ranges[n].end as usize];
            own.iter().fold([f32::MAX, f32::MIN, f32::MIN], |[near, far, high], v| { let r = v.position.with_y(0.0).length(); [near.min(r), far.max(r), high.max(v.position.y)] })
        };
        for shape in [DruTooth, DruToothB, DruShelf] {
            let [near, far, high] = top(shape);
            assert!(near < sim::belfry::drum::REACH[0] && (far - sim::belfry::drum::REACH[1]).abs() < 0.25 && high.abs() < 0.08, "{near} {far} {high}");
        }
        assert!((top(DruComb)[1] - MAST.0).abs() < 0.6);
    }
}
