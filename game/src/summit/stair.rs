//! 방 1 "내려오는 길"의 모습. 자리와 규칙은 `sim::summit::stair`, 모형은 `assets/scans/sum_stair.py`가 정한다.
//! 켜진 등은 없다. 창으로 든 아침과, 마감돌의 둘레로 새어 내려오는 한 줄기뿐이다.

use std::f32::consts::TAU;

use glam::{Quat, Vec3};
use sim::World;
use sim::level::Level;
use sim::summit::stair::{DOOR, ENDS, HALF, STOPS, door, enter, fall};
use sim::summit::{AXIS, DECK, DOWN, WALL, beside, spot};

use super::{QUIET, Sound};
use crate::fx::{self, Style};
use crate::glass::facing;
use crate::hall::{Lamp, Mood};
use crate::models::{hex, instance};
use crate::render::{GLOW, Instance};
use crate::roof::put;
use crate::shapes::Shape::{self, *};
use crate::sound::{IRON, Note, TOLL, WOOD};
use crate::smooth;
use crate::steeple::rope;

pub const PARTS: &[(Shape, &str)] = &[
    (SumStep0, "SumStep0"),
    (SumStep1, "SumStep1"),
    (SumBay0, "SumBay0"),
    (SumBay1, "SumBay1"),
    (SumBay2, "SumBay2"),
    (SumSlit, "SumSlit"),
    (SumDome, "SumDome"),
    (SumDoor, "SumDoor"),
    (SumPack, "SumPack"),
    (SumCup, "SumCup"),
    (SumNet, "SumNet"),
];

/// 벽 한 칸의 높이와 각, 디딤돌 하나의 각(도). `sum_stair.py`의 `TALL`, `BAY`, `STEP`과 맞는다.
const TIER: f32 = 5.4;
const SIDE: f32 = 22.5;
const STEP: f32 = 3.4;
/// 첫 층참이 길의 처음보다 뒤로 더 난 각.
const BEHIND: f32 = 13.0;
/// `SteDoor`의 폭과 이 방의 벽에 맞춘 크기.
const GATE: f32 = 7.66;

/// 창이 난 칸: 계단이 그 밑을 지나는 데마다 하나씩이다. 벽의 각, 칸의 밑, 창인지.
fn walls() -> impl Iterator<Item = (f32, f32, bool)> {
    (0..16).flat_map(|n| {
        let a = DOOR[0] - n as f32 * SIDE;
        // 이 칸을 지나는 계단의 높이들. 첫째에 맞춰 칸을 쌓는다.
        let over: Vec<f32> = [a, a - 360.0].into_iter().filter(|a| (ENDS[1]..ENDS[0]).contains(a)).map(fall).collect();
        let base = if n == 0 { 0.0 } else { over[0].rem_euclid(TIER) };
        (-1..4).map(move |k| (a, base + TIER * k as f32)).filter(|(_, y)| *y < WALL_TOP && *y > -TIER).map(move |(a, y)| (a, y, over.iter().any(|f| (f - y).abs() < 0.9))).collect::<Vec<_>>()
    })
}
/// 벽이 둥근 천장에 묻히는 높이.
const WALL_TOP: f32 = 16.5;

/// 둥근 벽의 낯까지. 칸의 귀가 벽에 닿는다.
fn flat() -> f32 {
    WALL[0] * (SIDE / 2.0).to_radians().cos()
}

pub fn decor(out: &mut Vec<Instance>, _: &Level) {
    let c = AXIS[DOWN];
    let count = ((ENDS[0] + BEHIND - ENDS[1]) / STEP) as u32;
    for n in 0..=count {
        let a = ENDS[0] + BEHIND - n as f32 * STEP;
        put(out, [SumStep0, SumStep1, SumStep0][n as usize % 3], c + Vec3::Y * fall(a.clamp(ENDS[1], ENDS[0])), Quat::from_rotation_y(a.to_radians()), Vec3::ONE);
    }
    // 바닥은 디딤돌을 한 겹 깔고 그 가운데를 닳은 판돌로 메웠다.
    for n in 0..106 {
        put(out, SumStep0, c - Vec3::Y * 0.02, Quat::from_rotation_y((n as f32 * STEP).to_radians()), Vec3::ONE);
    }
    for ring in 1..6 {
        let size = 0.52f32.powi(ring);
        for n in 0..24 {
            put(out, SumStep1, c - Vec3::Y * (0.02 + 0.01 * ring as f32), Quat::from_rotation_y((n as f32 * 15.0 + 7.0 * ring as f32).to_radians()), Vec3::new(size, 1.0, size * 4.3));
        }
    }
    for (n, (a, y, window)) in walls().enumerate() {
        let foot = spot(DOWN, flat(), a, y);
        let inward = facing((c - foot).with_y(0.0));
        if a == DOOR[0] && y == 0.0 {
            // 아래 문. 첨탑의 문 칸을 이 벽의 폭에 맞춘다.
            put(out, SteDoor, foot, inward, Vec3::new(4.56 / GATE, TIER / 9.0, 0.7));
            continue;
        }
        put(out, if window { SumBay1 } else { [SumBay0, SumBay2, SumBay0][n % 3] }, foot, inward, Vec3::ONE);
        if window {
            put(out, SumSlit, foot, inward, Vec3::ONE);
        }
    }
    for n in 0..8 {
        put(out, SumDome, c + Vec3::Y * DECK, Quat::from_rotation_y((n as f32 * 45.0).to_radians()), Vec3::ONE);
    }
    put(out, SumStone, c + Vec3::Y * (DECK - 1.05), Quat::from_rotation_y(1.4), Vec3::ONE);
    // 들어선 문.
    let (at, dir) = enter();
    let back = at - dir * 1.75;
    put(out, SteDoor, back.with_y(at.y), facing(dir), Vec3::new(5.6 / GATE, 0.72, 0.5));
    let steps = &sim::summit::stair::ROAD[..=144];
    rope(out, &beside(steps, -HALF + 0.05));
    // 창가의 물건: 너새의 걷은 그물, 그렝이의 지게, 서기의 잔.
    let sill = |n: usize, r: f32, by: f32| spot(DOWN, r, STOPS[n] + by, fall(STOPS[n]));
    put(out, SumNet, sill(0, 10.9, 3.5), facing(c - sill(0, 10.9, 3.5).with_y(0.0)), Vec3::ONE);
    put(out, SumPack, sill(1, 11.0, -7.0), facing(c - sill(1, 11.0, -7.0).with_y(0.0)), Vec3::ONE);
    put(out, SumCup, sill(3, 11.1, 0.0) + Vec3::Y * 0.9, Quat::IDENTITY, Vec3::ONE);
}

pub fn scene(out: &mut Vec<Instance>, world: &World, _: f32, t: f32) {
    let works = &world.level.floor.as_ref().expect("층 안이다").summit.stair;
    let open = smooth(((works.open as f32 + t - 1.0) / 60.0).clamp(0.0, 1.0));
    let (foot, rot) = (door(), Quat::from_rotation_y((DOOR[0]).to_radians()));
    let hinge = 1.34;
    for side in [1.0f32, -1.0] {
        put(out, SumDoor, foot + rot * Vec3::new(-0.45, 0.0, side * hinge), rot * Quat::from_rotation_y(side * (1.0 - open * 1.1) * TAU / 4.0), Vec3::new(1.0, 0.84, side));
    }
    // 문 밖은 눈부신 아침이다. 닫혀 있는 동안에도 널의 틈과 문지방으로 샌다.
    out.push(instance(Shape::Box, foot + rot * Vec3::new(-0.24, 1.45, 0.0), rot, Vec3::new(0.04, 2.9, 2.7), (hex(0xfff0d4) * 1.5).extend(1.0), GLOW));
    if open > 0.0 {
        // 문이 열리며 바깥의 볕이 찬다.
        fx::sprite(out, foot + rot * Vec3::new(0.1, 1.3, 0.0), 8.0, (hex(0xfff0d0), 0.6 * open), (0, 0.0, 0.0));
    }
    // 창마다 바깥의 아침이 어린다.
    for (a, y, _) in walls().filter(|w| w.2) {
        fx::sprite(out, spot(DOWN, WALL[0] + 1.4, a, y + 2.3), 4.6, (hex(0xdfe8f2), 0.8), (0, 0.0, 0.0));
    }
    // 마감돌의 둘레로 새어 가운데를 내려오는 볕.
    let c = AXIS[DOWN];
    fx::beam(out, c + Vec3::Y * 18.6, c + Vec3::Y * 0.1, 0.85, Style::Tint(hex(0xffe8c0)), 0.16);
}

/// 창마다 드는 아침빛과, 가운데로 내려온 볕이 바닥에서 되비친 빛.
pub fn mood(world: &World, _: f32, mood: &mut Mood, glows: &mut Vec<Lamp>) {
    // 벽 안이다.
    mood.wet = 0.0;
    let pane = |a: f32, y: f32| Lamp { at: spot(DOWN, WALL[0] - 1.4, a, y + 2.4), radius: 9.5, color: hex(0xdfe8f2) * 11.0, seed: 0.0 };
    glows.extend(walls().filter(|w| w.2).map(|(a, y, _)| pane(a, y)));
    glows.extend([3.0, 9.0, 15.0].map(|y| Lamp { at: AXIS[DOWN] + Vec3::Y * y, radius: 12.0, color: hex(0xffe8c0) * 9.0, seed: 0.0 }));
    // 아래 문의 볕. 닫혀 있어도 문지방 앞이 환해 어디로 가는지 보인다.
    let open = world.level.floor.as_ref().is_some_and(|f| f.summit.stair.open > 20);
    let inside = spot(DOWN, WALL[0] - 1.1, DOOR[0], 0.9);
    glows.push(Lamp { at: inside, radius: if open { 12.0 } else { 7.0 }, color: hex(0xfff0d0) * if open { 30.0 } else { 12.0 }, seed: 0.0 });
}

/// `Event::Cue(16 + n)`의 소리: 북탑의 종, 아래 문.
pub const SOUNDS: [Sound; 8] = [
    (0.45, &[Note::new(&TOLL, 0.0, 3.2, 146.8, 146.8, 1.0), Note::new(&TOLL, 0.0, 2.6, 73.4, 73.4, 0.6)]),
    (0.45, &[Note::new(&IRON, 0.0, 0.14, 560.0, 520.0, 0.6), Note::new(&WOOD, 0.1, 0.2, 140.0, 90.0, 1.0), Note::new(&WOOD, 0.5, 0.16, 120.0, 84.0, 0.7)]),
    QUIET,
    QUIET,
    QUIET,
    QUIET,
    QUIET,
    QUIET,
];

pub fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    if n == 1 {
        crate::steeple::knock(out, at - Vec3::Y * 1.4, 0.8, age, seed);
    }
}
