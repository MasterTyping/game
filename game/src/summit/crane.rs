//! 방 0의 위쪽: 갈비와 테, 마루, 돌집, 거중기와 마감돌. 자리와 규칙은 `sim::summit::{crane, hoist}`, 모형은 `assets/scans/sum_crane.py`가 정한다.
//! 돌의 높이와 흔들림은 규칙의 것이고, 밧줄과 바퀴는 여기서 그에 맞춰 그린다.

use std::f32::consts::TAU;

use glam::{Quat, Vec3};
use sim::World;
use sim::level::Level;
use sim::summit::crane::{DOOR, FAN, HEAD, edges, out as doorway};
use sim::summit::hoist::{self, HELD, HIGH, Stage, hang, mast, rope as letting, winches};
use sim::summit::{AXIS, CRANE, DECK, lamps, polar};

use super::{Sound, works};
use crate::devices::cord;
use crate::glass::{beam, facing};
use crate::hall::{Lamp, Mood};
use crate::models::{hex, instance};
use crate::render::{GLOW, Instance, PRICED};
use crate::roof::{FLAME, put};
use crate::shapes::Shape::{self, *};
use crate::sound::{IRON, MOAN, Note, TAIKO, WIND, WOOD};
use crate::steeple::{deck, rope};
use crate::{fx, smooth, well, worn};

pub const PARTS: &[(Shape, &str)] = &[
    (SumRib, "SumRib"),
    (SumRing, "SumRing"),
    (SumCentre, "SumCentre"),
    (SumStrut, "SumStrut"),
    (SumDeck, "SumDeck"),
    (SumHead, "SumHead"),
    (SumMast, "SumMast"),
    (SumArm, "SumArm"),
    (SumWinch, "SumWinch"),
    (SumPawl, "SumPawl"),
    (SumWeight, "SumWeight"),
    (SumStone, "SumStone"),
    (SumBasket, "SumBasket"),
    (SumLeaf, "SumLeaf"),
];

/// 밧줄의 굵기. 무게를 지는 줄이라 손가락 셋쯤이다.
const ROPE: f32 = 0.55;
/// 팔의 높이(마루에서)와 물레의 굴대의 높이.
const JIB: f32 = 7.7;
const AXLE: f32 = 0.95;
/// 돌이 테에 물리는 깊이. 규칙의 높이는 마루에 얹힌 것으로 세고, 그림은 내리는 동안 이만큼 더 내려간다.
const SUNK: f32 = 1.05;
/// 두 줄이 바람에 흔들리는 주기(초). 함께 멎지 않는다.
const SWINGS: [f32; 2] = [5.0, 5.6];

/// `PRICED`는 비우지 않는 대신 제 빛을 더하므로, 그만큼 어둡게 물들여야 둘레의 것과 밝기가 맞는다.
const DIM: f32 = 0.6;

fn priced(i: &mut Instance) {
    (i.form, i.color) = (PRICED, (i.color.truncate() * DIM).extend(i.color.w));
}

/// 사람의 바로 앞에 있어도 비우지 않는 것. 손에 쥔 장치와 돌이 눈앞에서 사라지지 않는다.
fn solid(out: &mut Vec<Instance>, shape: Shape, at: Vec3, turn: Quat) {
    put(out, shape, at, turn, Vec3::ONE);
    out.last_mut().into_iter().for_each(priced);
}

/// 돌집의 틀. +x가 안으로 드는 쪽이다.
fn head() -> (Vec3, Quat) {
    (doorway().0, Quat::from_rotation_y(HEAD[0].to_radians()))
}

pub fn decor(out: &mut Vec<Instance>, _: &Level) {
    let top = AXIS[CRANE] + Vec3::Y * DECK;
    for a in super::ramp::sides() {
        // 갈비는 여덟모의 귀에서 솟고, 그 사이를 홍예틀이 덮는다.
        put(out, SumRib, top, Quat::from_rotation_y((a + 22.5).to_radians()), Vec3::ONE);
        put(out, SumCentre, top, Quat::from_rotation_y(a.to_radians()), Vec3::ONE);
    }
    put(out, SumRing, top, Quat::IDENTITY, Vec3::ONE);
    put(out, SumDeck, top, Quat::IDENTITY, Vec3::ONE);
    edges().iter().for_each(|edge| rope(out, edge));
    // 비계의 끝에서 벽을 넘는 널.
    for way in 0..2 {
        let over: Vec<Vec3> = sim::summit::crane::LINES[way][0].iter().copied().skip_while(|p| p.y < DECK - 0.01).take_while(|p| polar(CRANE, *p)[0] > FAN[2] - 0.6).map(|p| p - Vec3::Y * 0.01 * way as f32).collect();
        deck(out, &over, 1.5);
    }
    let (foot, rot) = head();
    put(out, SumHead, foot, rot, Vec3::ONE);
    put(out, SumMast, mast(), facing(AXIS[CRANE] - mast().with_y(0.0)), Vec3::ONE);
    let first = out.len();
    for (at, away) in winches() {
        let (axle, side) = (at + away * 1.05, away.cross(Vec3::Y));
        for s in [-0.86, 0.86] {
            for lean in [-0.42, 0.42] {
                beam(out, axle + side * s + away * lean, axle + side * s + Vec3::Y * (AXLE + 0.12), 0.42);
            }
        }
        beam(out, axle - side * 1.0 + Vec3::Y * 0.10, axle + side * 1.0 + Vec3::Y * 0.10, 0.4);
    }
    out[first..].iter_mut().for_each(priced);
}

/// 돌의 밑면의 한가운데. 흔들림과, 테에 물리며 더 내려가는 만큼을 더했다.
fn stone(w: &World, t: f32, time: f32) -> Vec3 {
    let works = works(w);
    let y = works.was + (works.y - works.was) * t;
    let sunk = if works.stage >= Stage::Lower { ((HIGH - y) / (HIGH - HELD)).clamp(0.0, 1.0) * SUNK } else { 0.0 };
    let way = Quat::from_rotation_y(0.5 * (time * 0.23).sin()) * (hang(works.arm) - mast()).with_y(0.0).normalize().cross(Vec3::Y);
    hang(works.arm).with_y(y - sunk) + way * works.sway * (time * TAU / 3.4).sin()
}

pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let works = works(world);
    lights(out, world, time);
    let (base, tip) = (mast(), hang(works.arm).with_y(DECK + JIB));
    let way = (tip - base).with_y(0.0).normalize();
    let turn = Quat::from_rotation_y((-way.z).atan2(way.x));
    put(out, SumArm, base + Vec3::Y * JIB, turn, Vec3::ONE);
    let tail = base + Vec3::Y * (JIB + 0.2) - way * 3.1;
    put(out, SumWeight, tail, turn, Vec3::ONE);
    let at = stone(world, t, time);
    // 도르래는 기둥의 빈 걸이에 건다.
    let hook = base + way * 0.55 + Vec3::Y * 1.9;
    beam(out, base + Vec3::Y * 2.0, hook + way * 0.15 + Vec3::Y * 0.1, 0.35);
    if works.rigged[0] {
        well::lent(out, GrengPulley, hook - Vec3::Y * 0.1 - well::PULLEY, Quat::IDENTITY);
    }
    solid(out, SumStone, at, Quat::from_rotation_y(works.arm * 1.4));
    // 바구니는 돌이 테에 닿기 전에 위로 벗겨져 팔 끝에 걸린다.
    let bare = smooth(((HELD + 1.6 - works.y) / 1.5).clamp(0.0, 1.0) * f32::from(u8::from(works.stage >= Stage::Lower)));
    // 등이 꺼지면 팔 끝까지 마저 올라간다. 테 위에는 놓는 줄 둘만 남는다.
    let basket = at + Vec3::Y * (3.4 * bare + 3.1 * smooth((works.set as f32 / 120.0).min(1.0)));
    put(out, SumBasket, basket, Quat::from_rotation_y(works.arm * 1.4), Vec3::ONE);
    if works.rigged[1] {
        cord(out, CordRope, basket + Vec3::Y * 2.55, tip - Vec3::Y * 0.15, ROPE);
        cord(out, CordRope, tip + Vec3::Y * 0.45, base + way * 0.2 + Vec3::Y * (JIB + 0.45), ROPE);
        cord(out, CordRope, base + way * 0.3 + Vec3::Y * (JIB + 0.4), hook, ROPE);
        let [one, two] = winches().map(|(at, away)| at + away * 1.05 + Vec3::Y * (AXLE + 0.25));
        cord(out, CordRope, hook - Vec3::Y * 0.5, one, ROPE);
        if works.stage <= Stage::Lower {
            // 2P의 당김줄. 잡으면 팽팽하고 놓으면 처진다.
            well::slack(out, two, basket + Vec3::Y * 1.0, if works.work[1] || works.stage == Stage::Lower { 0.05 } else { 0.9 });
        }
    } else {
        // 바구니에 아직 줄이 없다. 팔 끝의 헌 줄만 바람에 흔들린다.
        cord(out, CordRope, tip - Vec3::Y * 1.8, tip - Vec3::Y * 0.15, ROPE);
    }
    winch(out, world, t);
    lines(out, world, (tip, at), time);
    door(out, works.set as f32 + t);
}

/// 두 물레의 통과 톱니. 1P의 것은 돌이 오르고 팔이 도는 만큼, 2P의 것은 내리는 만큼 돈다.
fn winch(out: &mut Vec<Instance>, world: &World, t: f32) {
    let works = works(world);
    let y = works.was + (works.y - works.was) * t;
    let low = works.stage >= Stage::Lower;
    let spins = [if low { HIGH * 2.6 } else { y * 2.6 } + works.arm * 24.0, if low { (HIGH - y) * 6.0 } else { works.sway }];
    for ((at, away), spin) in winches().into_iter().zip(spins) {
        let side = away.cross(Vec3::Y);
        let (axle, turn) = (at + away * 1.05 + Vec3::Y * AXLE, Quat::from_rotation_arc(Vec3::X, side) * Quat::from_rotation_x(spin));
        solid(out, SumWinch, axle, turn);
        solid(out, SumPawl, axle + side * 0.74, turn);
    }
}

/// 놓는 줄 두 가닥. 돌이 내려오는 동안 팔 끝에서 함께 내려오고, 돌이 놓인 뒤로는 빈 채로 흔들린다.
fn lines(out: &mut Vec<Instance>, world: &World, (tip, at): (Vec3, Vec3), time: f32) {
    let works = works(world);
    if works.stage < Stage::Lower {
        return;
    }
    let down = smooth(((HIGH - works.y) / (HIGH - HELD)).clamp(0.0, 1.0));
    for (i, period) in SWINGS.into_iter().enumerate() {
        let to = letting(i);
        let away = (to - AXIS[CRANE]).with_y(0.0).normalize();
        let top = tip + away * 0.28 - Vec3::Y * 0.1;
        let held = works.work[i] || works.hands.tight > 0;
        let sway = if held { 0.0 } else { (time * TAU / period).sin() * if works.set > 0 { 0.22 } else { 0.08 } };
        // 쥔 손의 높이까지 비스듬히 오고 그 밑으로는 곧게 늘어진다.
        let hand = (to + Vec3::Y * 1.15 + (away.cross(Vec3::Y) + away * 0.3) * sway).lerp(top, 1.0 - down);
        if held || works.set == 0 { cord(out, CordRope, top, hand, ROPE) } else { well::slack(out, top, hand, 0.12) }
        let end = (to + Vec3::Y * 0.12 + away.cross(Vec3::Y) * sway * 1.6).lerp(top, 1.0 - down);
        if hand.distance(end) > 0.2 {
            cord(out, CordRope, end, hand, ROPE);
        }
        if works.set == 0 {
            // 줄의 다른 쪽은 돌의 어깨를 문다.
            cord(out, CordRope, at + away * 0.8 + Vec3::Y * 1.2, top, ROPE);
        }
    }
}

/// 돌집의 문짝 둘과 그것을 막은 버팀목. 돌이 놓여 갈비가 제 힘으로 서면 버팀목이 빠지고 문이 안으로 열린다.
fn door(out: &mut Vec<Instance>, set: f32) {
    let (foot, rot) = head();
    let fall = smooth(((set - hoist::OPEN as f32) / 34.0).clamp(0.0, 1.0));
    let aside = Vec3::new(-0.4 * fall, 0.25 * (fall * TAU / 2.0).sin(), 2.9 * fall);
    let first = out.len();
    put(out, SumStrut, foot + rot * aside, rot * Quat::from_rotation_y(0.5 * fall) * Quat::from_rotation_z(-0.35 * fall), Vec3::new(1.0, 1.0 - 0.86 * fall, 1.0));
    out[first..].iter_mut().for_each(priced);
    let open = smooth(((set - hoist::OPEN as f32 - 24.0) / 40.0).clamp(0.0, 1.0));
    for side in [1.0f32, -1.0] {
        put(out, SumLeaf, foot + rot * Vec3::new(0.34, 0.0, side * DOOR[0]), rot * Quat::from_rotation_y(side * (1.0 - open * 0.94) * TAU / 4.0), Vec3::new(1.0, 1.0, side));
    }
}

/// 아직 켜져 있는 등과 그 자리. 돌이 놓이면 위에서부터 꺼진다.
fn burning(world: &World) -> impl Iterator<Item = (Vec3, bool)> {
    let (all, works) = (lamps(CRANE), works(world));
    all.iter().map(move |&at| (at, works.lit(all.iter().filter(|o| o.y > at.y + 0.01).count())))
}

fn lights(out: &mut Vec<Instance>, world: &World, time: f32) {
    for (n, (at, lit)) in burning(world).enumerate() {
        let turn = Quat::from_rotation_y(at.x + at.z);
        put(out, VilLamp, at, turn, Vec3::ONE);
        out.push(instance(VilLampGlass, at, turn, Vec3::ONE, (hex(0xffb060) * if lit { 1.8 } else { 0.06 }).extend(1.0), GLOW));
        worn::fire(out, at + FLAME - Vec3::Y * 0.05, 0.22, f32::from(u8::from(lit)), time, n as u32 * 7);
    }
}

pub fn mood(world: &World, _: f32, _: &mut Mood, glows: &mut Vec<Lamp>) {
    glows.extend(burning(world).filter(|l| l.1).map(|(at, _)| Lamp { at: at + FLAME, radius: 8.0, color: hex(0xffb060) * 4.5, seed: at.x }));
}

/// `Event::Cue(n)`의 소리. 차례는 `hoist`의 번호와 같다.
pub const SOUNDS: [Sound; 12] = [
    // 도르래가 걸이에 물린다.
    (0.45, &[Note::new(&IRON, 0.0, 0.3, 520.0, 500.0, 0.8), Note::new(&WOOD, 0.02, 0.16, 210.0, 130.0, 0.9)]),
    // 줄이 바퀴를 타고 넘어와 두 번 당겨진다.
    (0.35, &[Note::new(&WIND, 0.0, 0.4, 700.0, 300.0, 0.5), Note::new(&WOOD, 0.34, 0.1, 190.0, 130.0, 0.9), Note::new(&WOOD, 0.52, 0.1, 180.0, 120.0, 0.8)]),
    // 톱니가 문다.
    (0.28, &[Note::new(&IRON, 0.0, 0.05, 900.0, 840.0, 0.5), Note::new(&WOOD, 0.0, 0.05, 340.0, 220.0, 1.0)]),
    // 밧줄이 운다.
    (0.30, &[Note::new(&MOAN, 0.0, 0.7, 190.0, 240.0, 0.9), Note::new(&MOAN, 0.3, 0.6, 260.0, 210.0, 0.5)]),
    // 바구니가 들보에 비빈다.
    (0.35, &[Note::new(&WIND, 0.0, 0.3, 420.0, 260.0, 0.8), Note::new(&WOOD, 0.04, 0.12, 150.0, 110.0, 0.7), Note::new(&WOOD, 0.17, 0.1, 170.0, 120.0, 0.6)]),
    // 홍예틀이 내려앉고 버팀목이 빠져 문이 열린다.
    (0.55, &[Note::new(&TAIKO, 0.0, 0.5, 72.0, 44.0, 1.0), Note::new(&WOOD, 0.3, 0.2, 170.0, 90.0, 0.9), Note::new(&WOOD, 0.44, 0.16, 210.0, 110.0, 0.7), Note::new(&MOAN, 0.55, 0.8, 130.0, 190.0, 0.5)]),
    // 멈춤쇠.
    (0.45, &[Note::new(&IRON, 0.0, 0.16, 640.0, 600.0, 0.9), Note::new(&TAIKO, 0.0, 0.24, 120.0, 80.0, 0.7)]),
    // 가죽과 놋쇠.
    (0.25, &[Note::new(&WIND, 0.0, 0.16, 500.0, 260.0, 0.7), Note::new(&IRON, 0.14, 0.08, 1100.0, 1050.0, 0.35)]),
    // 줄을 쥔다.
    (0.22, &[Note::new(&WIND, 0.0, 0.2, 340.0, 240.0, 0.9)]),
    // 무게가 두 줄로 다 옮겨 왔다.
    (0.28, &[Note::new(&MOAN, 0.0, 0.5, 110.0, 100.0, 0.9), Note::new(&WOOD, 0.0, 0.1, 120.0, 90.0, 0.6)]),
    // 돌이 되올라가 기다린다.
    (0.25, &[Note::new(&WOOD, 0.0, 0.1, 180.0, 210.0, 0.8), Note::new(&WOOD, 0.16, 0.1, 200.0, 230.0, 0.6)]),
    // 놓인다. 낮은 울림 하나뿐이다.
    (0.60, &[Note::new(&TAIKO, 0.0, 1.6, 52.0, 38.0, 1.0), Note::new(&WIND, 0.02, 0.7, 130.0, 80.0, 0.35)]),
];

/// `Event::Cue(n)`이 난 자리에 이는 먼지.
pub fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    match n {
        hoist::SCRAPE => fx::rubble(out, at + Vec3::Y * 1.2, age, (3, 0.06), 0x6a5040, seed),
        hoist::UNSEAL => crate::steeple::knock(out, at, 0.8, age, seed),
        hoist::LAND => {
            // 테를 따라 회반죽 먼지가 한 바퀴 인다.
            let part = age / 56.0;
            if part < 1.0 {
                for k in 0..10 {
                    let way = Quat::from_rotation_y(k as f32 * TAU / 10.0) * Vec3::X;
                    fx::puff(out, at.with_y(DECK + 0.15) + way * (1.1 + 0.9 * part.sqrt()), 0.8, Vec3::new(0.62, 0.57, 0.48), (seed + k, part));
                }
            }
        }
        _ => {}
    }
}
