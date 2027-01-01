//! 방 1 "내려오는 길"의 모습. 자리와 규칙은 `sim::summit::stair`, 모형은 `assets/scans/sum_stair.py`가 정한다.
//! 켜진 등은 없다. 창으로 든 아침과, 마감돌의 둘레로 새어 내려오는 한 줄기뿐이다.

use std::f32::consts::TAU;

use glam::{Mat4, Quat, Vec3};
use sim::folk::Who;
use sim::level::Level;
use sim::summit::stair::{BOUND, DOOR, ENDS, GATE, Gesture, HALF, HIGH, SPLINT, STEPS, STOPS, Works, door, fall, gesture};
use sim::summit::{AXIS, DECK, DOWN, WALL, beside, spot};
use sim::{Player, World};

use super::{QUIET, Sound};
use crate::anim::{Animator, Cast};
use crate::folk::Folk;
use crate::folk::duo::{self, Deed};
use crate::fx::{self, Style};
use crate::glass::facing;
use crate::hall::{Lamp, Mood};
use crate::models::{hex, instance, posture};
use crate::render::{CRYSTAL, FACET, Instance, KEPT};
use crate::roof::put;
use crate::shapes::Shape::{self, *};
use crate::smooth;
use crate::sound::{IRON, Note, TOLL, WOOD};
use crate::steeple::rope;

pub const PARTS: &[(Shape, &str)] = &[
    (SumStep0, "SumStep0"),
    (SumStep1, "SumStep1"),
    (SumStep2, "SumStep2"),
    (SumStep3, "SumStep3"),
    (SumBay0, "SumBay0"),
    (SumBay1, "SumBay1"),
    (SumBay2, "SumBay2"),
    (SumBay3, "SumBay3"),
    (SumBay4, "SumBay4"),
    (SumBay5, "SumBay5"),
    (SumBay6, "SumBay6"),
    (SumNook0, "SumNook0"),
    (SumNook1, "SumNook1"),
    (SumPier, "SumPier"),
    (SumProp, "SumProp"),
    (SumFloor, "SumFloor"),
    (SumGate, "SumGate"),
    (SumPort, "SumPort"),
    (SumSlit, "SumSlit"),
    (SumDome, "SumDome"),
    (SumDoor, "SumDoor"),
    (SumPack, "SumPack"),
    (SumKit, "SumKit"),
    (SumNet, "SumNet"),
];

/// 벽 한 칸의 높이와 각, 디딤돌 하나의 각(도). `sum_stair.py`의 `TALL`, `BAY`, `STEP`과 맞는다.
const TIER: f32 = 5.4;
const SIDE: f32 = 22.5;
const STEP: f32 = 4.4;
/// 벽이 둥근 천장에 묻히는 높이.
const WALL_TOP: f32 = 16.5;
/// 디딤돌의 밑면까지.
const THICK: f32 = 0.40;
/// 아침 해가 있는 쪽(도). 이쪽으로 난 창으로만 볕이 바로 든다.
const SUN: f32 = 320.0;

/// 벽의 칸에 난 것. 식구가 앉은 큰 창은 몇째 사람의 것인지를 함께 적는다.
#[derive(Clone, Copy, PartialEq)]
enum Hole {
    None,
    Slit,
    Nook(usize),
}

/// 벽의 칸들: 각, 밑의 높이, 난 것. 큰 창은 식구의 발밑에, 좁은 창은 그 사이를 한 칸씩 걸러 계단이 지나는 높이에 맞춰 낸다.
/// 칸을 계단의 높이에 맞춰 쌓으므로 이웃한 칸의 이음이 한 줄로 서지 않는다.
fn walls() -> impl Iterator<Item = (f32, f32, Hole)> {
    (0..16usize).flat_map(|n| {
        let a = DOOR[0] - n as f32 * SIDE;
        let stop = STOPS.iter().position(|&s| (s - a).abs() < 0.1);
        // 이 칸을 지나는 계단의 높이들.
        let over: Vec<f32> = [a, a - 360.0].into_iter().filter(|a| (ENDS[1]..ENDS[0]).contains(a)).map(fall).collect();
        let base = match stop { Some(k) => fall(STOPS[k]), None => over[0].rem_euclid(TIER) };
        (-3..4).map(move |k| (a, base + TIER * k as f32)).filter(move |(_, y)| *y < WALL_TOP && *y > if n == 0 { 1.0 } else { -TIER }).map(move |(a, y)| {
            let hole = match stop {
                Some(k) if (y - base).abs() < 0.1 => Hole::Nook(k),
                None if matches!(n, 2 | 3 | 7 | 10 | 14) && over.iter().any(|f| (f - y).abs() < 0.9) => Hole::Slit,
                _ => Hole::None,
            };
            (a, y, hole)
        }).collect::<Vec<_>>()
    })
}

/// 둥근 벽의 낯까지. 칸의 귀가 벽에 닿는다.
fn flat() -> f32 {
    WALL[0] * (SIDE / 2.0).to_radians().cos()
}

/// 벽기둥이 선 각. 한 칸 걸러 이음에 서고, 그 위에서 천장의 갈비가 나간다.
fn piers() -> impl Iterator<Item = f32> {
    (0..8).map(|n| DOOR[0] - SIDE / 2.0 - n as f32 * SIDE * 2.0)
}

fn turned(a: f32) -> Quat {
    Quat::from_rotation_y(a.to_radians())
}

pub fn decor(out: &mut Vec<Instance>, _: &Level) {
    let c = AXIS[DOWN];
    let inward = |at: Vec3| facing((c - at).with_y(0.0));
    let mixed = |n: usize| (n * 7 + n * n) % 4;
    let first = out.len();
    for n in 0..=((GATE + 2.0 - ENDS[1]) / STEP) as usize {
        let a = GATE + 2.0 - n as f32 * STEP;
        put(out, [SumStep0, SumStep1, SumStep2, SumStep3][mixed(n)], c + Vec3::Y * fall(a.clamp(ENDS[1], ENDS[0])), turned(a), Vec3::ONE);
    }
    // 디딤돌은 벽기둥에서 뻗은 버팀대가 괸다. 바닥에 가까운 데에는 없다.
    for a in piers().flat_map(|a| [a, a - 360.0]).chain([GATE - 5.0]).filter(|a| (ENDS[1]..GATE).contains(a)) {
        let y = fall(a.min(ENDS[0])) - THICK;
        if y > 3.9 {
            let at = spot(DOWN, 10.95, a, y);
            put(out, SumProp, at, inward(at), Vec3::ONE);
        }
    }
    put(out, SumFloor, c - Vec3::Y * 0.02, turned(DOOR[0]), Vec3::ONE);
    for (n, (a, y, hole)) in walls().enumerate() {
        let foot = spot(DOWN, flat(), a, y);
        let shape = match hole {
            Hole::Slit => SumBay1,
            Hole::Nook(k) => [SumNook0, SumNook1][k % 2],
            // 밑은 다듬은 큰 돌과 젖은 돌, 가운데는 막돌과 참나무 띠, 위는 서둘러 올린 데라 비계 구멍이 남았다.
            Hole::None => match (y / TIER) as i32 {
                ..=0 => [SumBay0, SumBay2, SumBay5, SumBay2, SumBay6][n * 3 % 5],
                1 => [SumBay3, SumBay6, SumBay3, SumBay2, SumBay5][n * 3 % 5],
                _ => [SumBay4, SumBay0, SumBay4, SumBay3, SumBay6][n * 3 % 5],
            },
        };
        // 뒤집은 칸도 섞어 같은 흠이 되풀이되지 않는다.
        // 아래 문의 칸 위에 얹힌 칸은 그 사이가 뜨지 않게 조금 높다.
        let over = if a == DOOR[0] && y < TIER * 1.5 { y - TIER + 0.04 } else { 0.0 };
        put(out, shape, foot - Vec3::Y * over, inward(foot), Vec3::new(if n * 5 % 3 == 0 { -1.0 } else { 1.0 }, 1.0 + over / TIER, 1.0));
        let high = (y / 14.0).clamp(0.0, 1.0);
        out.last_mut().into_iter().for_each(|i| i.color = Vec3::new(0.80, 0.84, 0.74).lerp(Vec3::new(1.05, 1.0, 0.94), high).extend(1.0));
        if hole == Hole::Slit {
            put(out, SumSlit, foot, inward(foot), Vec3::ONE);
        }
    }
    let foot = spot(DOWN, flat(), DOOR[0], 0.0);
    put(out, SumPort, foot, inward(foot), Vec3::new(1.0, 1.0, 1.0));
    for (n, a) in piers().enumerate() {
        let at = spot(DOWN, 11.05, a, 0.0);
        put(out, SumPier, at, inward(at), Vec3::new(if n % 2 == 0 { 1.0 } else { -1.0 }, 1.0, 1.0));
        // 천장의 한 낯은 갈비가 -22.5도에 있다.
        put(out, SumDome, c + Vec3::Y * DECK, turned(a + 22.5), Vec3::ONE);
    }
    put(out, SumStone, c + Vec3::Y * (DECK - 1.05), Quat::from_rotation_y(1.4), Vec3::ONE);
    put(out, SumGate, c + Vec3::Y * HIGH, turned(GATE), Vec3::ONE);
    out[first..].iter_mut().for_each(|i| i.form = KEPT);
    // 마감돌 속의 수정. 반짝의 불은 위에서 꺼졌다.
    let heart = (hex(0x8fb4c0) * 0.1).extend(1.0);
    out.push(Instance { form: FACET, ..instance(SumHeart, c + Vec3::Y * (DECK - 1.05), Quat::from_rotation_y(1.4), Vec3::ONE, heart, CRYSTAL) });
    rope(out, &beside(&STEPS, -HALF + 0.05));
    outside(out);
    // 창가의 물건: 너새의 걷은 그물, 그렝이의 지게, 볕뉘의 바구니.
    let mut lay = |shape: Shape, n: usize, r: f32, by: f32, up: f32| {
        let at = spot(DOWN, r, STOPS[n] + by, fall(STOPS[n]) + up);
        put(out, shape, at, inward(at), Vec3::ONE);
    };
    lay(SumNet, 0, 10.6, 9.2, 0.0);
    lay(SumPack, 1, 10.72, -9.0, 0.0);
    lay(SumKit, 2, 10.75, -1.0, 0.0);
    // 첫 층참의 이정표. 돌이 놓인 뒤라 불이 없다.
    let at = sim::summit::shrine(3, Vec3::ZERO);
    put(out, VilShrine, at, turned(at.x.to_degrees()), Vec3::splat(1.5));
}

/// 아래 문 밖: 여덟모의 발치를 두른 턱과 밧줄 난간, 꺼진 등 하나. 그 너머가 성과 골짜기의 아침이다.
fn outside(out: &mut Vec<Instance>) {
    for k in -3..=3 {
        put(out, SumLedge, AXIS[DOWN], turned(DOOR[0] + 10.3 * k as f32), Vec3::ONE);
    }
    let edge: Vec<Vec3> = (0..=14).map(|k| spot(DOWN, 16.6, DOOR[0] - 42.0 + 6.0 * k as f32, 0.0)).collect();
    rope(out, &edge);
    put(out, VilLamp, spot(DOWN, 15.9, 79.0, 0.0), turned(20.0), Vec3::ONE);
}

fn works(world: &World) -> &Works {
    &world.level.floor.as_ref().expect("층 안이다").summit.stair
}

pub fn scene(out: &mut Vec<Instance>, world: &World, _: f32, t: f32) {
    let works = works(world);
    let open = smooth(((works.open as f32 + t - 1.0) / 60.0).clamp(0.0, 1.0));
    let (foot, rot) = (door(), turned(DOOR[0]));
    for side in [1.0f32, -1.0] {
        // 문짝은 벽의 바깥 낯에 달려 밖으로 열린다.
        put(out, SumDoor, foot + rot * Vec3::new(0.95, 0.0, side * 1.34), rot * Quat::from_rotation_y(side * (1.0 - open * 1.15) * TAU / 4.0), Vec3::new(1.0, 1.0, side));
    }
    if open > 0.0 {
        // 문이 열리며 바깥의 볕이 번진다. 바깥이 보이게 옅다.
        fx::sprite(out, foot + rot * Vec3::new(1.2, 1.5, 0.0), 6.5, (hex(0xfff0d0), 0.14 * open), (0, 0.0, 0.0));
    }
    let c = AXIS[DOWN];
    for (a, y, hole) in walls().filter(|w| w.2 != Hole::None) {
        let wide = hole != Hole::Slit;
        fx::sprite(out, spot(DOWN, WALL[1] + 0.2, a, y + 2.4), if wide { 4.6 } else { 3.2 }, (hex(0xdfe8f2), if wide { 0.14 } else { 0.42 }), (0, 0.0, 0.0));
        if sunny(a) {
            // 해 쪽의 창에서는 볕이 비스듬히 내려 계단을 가로지른다.
            let from = spot(DOWN, WALL[0] + 0.5, a, y + 2.9);
            let way = (spot(DOWN, 1.0, SUN + 180.0, 0.0) - spot(DOWN, 1.0, SUN, 0.0)).normalize() * 0.73 - Vec3::Y * 0.68;
            fx::beam(out, from, from + way * 8.5, if wide { 0.85 } else { 0.42 }, Style::Tint(hex(0xffdca8)), 0.13);
        }
    }
    // 마감돌의 둘레로 새어 가운데를 내려오는 볕.
    fx::beam(out, c + Vec3::Y * 18.6, c + Vec3::Y * 0.1, 0.85, Style::Tint(hex(0xffe8c0)), 0.16);
    let much = gleam(works, t);
    if much > 0.0 {
        fx::sprite(out, c + Vec3::Y * 18.3, 4.4, (hex(0xffe2a0), 0.34 * much), (0, 0.0, 0.0));
    }
}

/// 다 내려온 사람들이 올려다볼 때 돌과 그 테가 한 번 환해지는 세기.
fn gleam(works: &Works, t: f32) -> f32 {
    (((works.look as f32 + t - 90.0) / 60.0).clamp(0.0, 1.0) * TAU / 2.0).sin()
}

/// 볕이 바로 드는 쪽의 창인지.
fn sunny(a: f32) -> bool {
    ((a - SUN + 180.0).rem_euclid(360.0) - 180.0).abs() < 40.0
}

/// 창마다 드는 아침빛과, 가운데로 내려온 볕이 바닥에서 되비친 빛.
pub fn mood(world: &World, t: f32, mood: &mut Mood, glows: &mut Vec<Lamp>) {
    // 벽 안이다.
    mood.wet = 0.0;
    glows.extend(walls().filter(|w| w.2 != Hole::None).map(|(a, y, _)| {
        let (color, much) = if sunny(a) { (0xffd9a0, 15.0) } else { (0xd3e2f2, 10.0) };
        Lamp { at: spot(DOWN, WALL[0] - 1.4, a, y + 2.4), radius: 9.5, color: hex(color) * much, seed: 0.0 }
    }));
    glows.extend([3.0, 9.0, 15.0].map(|y| Lamp { at: AXIS[DOWN] + Vec3::Y * y, radius: 12.0, color: hex(0xffe8c0) * 9.0, seed: 0.0 }));
    // 마감돌과 그것을 문 테의 낯.
    glows.push(Lamp { at: AXIS[DOWN] + Vec3::Y * 17.2, radius: 5.5, color: hex(0xffe8c4) * (8.0 + 13.0 * gleam(works(world), t)), seed: 0.0 });
    // 아래 문의 볕. 닫혀 있어도 널의 틈으로 새어 문지방 앞이 환하다.
    let open = world.level.floor.as_ref().is_some_and(|f| f.summit.stair.open > 20);
    glows.push(Lamp { at: spot(DOWN, WALL[0] - 1.1, DOOR[0], 0.9), radius: if open { 11.0 } else { 7.0 }, color: hex(0xfff0d0) * if open { 20.0 } else { 12.0 }, seed: 0.0 });
}

/// `i`가 이 방에서 손으로 하는 일.
pub fn deed(world: &World, i: usize) -> Option<Deed> {
    gesture(world, i).map(|g| match g { Gesture::Lend(at) => Deed::Lend(at), Gesture::Bow => Deed::Bow })
}

/// 볕뉘가 버팀의 굳은 손에 맨 부목과, 매는 동안 감기는 무명. 사람의 몸 다음에 그린다.
pub fn bandage(out: &mut Vec<Instance>, bones: &mut Vec<Mat4>, world: &World, (i, p): (usize, &Player), (cast, animator, folk): (&Cast, &Animator, &Folk), t: f32) {
    if i != 0 || super::shown(world) != Some(DOWN) || world.place() != sim::castle::Place::Summit || works(world).bound < SPLINT {
        return;
    }
    let look = animator.look(cast, t);
    let model = posture(world, (i, p), t, &look);
    duo::splint(out, bones, &cast.kid, &look, model);
    if let Some(hand) = folk.pinch(Who::Byeotnwi, "R", t).filter(|_| works(world).bound < BOUND - 12) {
        duo::linen(out, hand, (model * cast.kid.wrist(&look.bones, "L")).w_axis.truncate());
    }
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
