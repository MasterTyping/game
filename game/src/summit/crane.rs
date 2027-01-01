//! 방 0의 위쪽: 갈비와 테, 마루, 돌집, 거중기와 마감돌. 자리와 규칙은 `sim::summit::{crane, hoist}`, 모형은 `assets/scans/sum_crane.py`가 정한다.
//! 돌의 높이와 흔들림은 규칙의 것이고, 밧줄과 바퀴는 여기서 그에 맞춰 그린다.

use std::f32::consts::TAU;

use glam::{Quat, Vec3, Vec4};
use sim::World;
use sim::castle::Place;
use sim::level::Level;
use sim::summit::crane::{DOOR, FAN, HEAD, edges, out as doorway};
use sim::summit::hoist::{self, HELD, HIGH, REACH, Stage, hang, mast, rope as letting, winches};
use sim::summit::{AXIS, CRANE, DECK, lamps, polar, spot};

use super::{Sound, works};
use crate::devices::cord;
use crate::folk::duo::Deed;
use crate::glass::facing;
use crate::hall::{Lamp, Mood};
use crate::models::{hex, instance};
use crate::render::{CRYSTAL, FACET, GLOW, Instance, PRICED};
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
    (SumSpool, "SumSpool"),
    (SumCrank, "SumCrank"),
    (SumReel, "SumReel"),
    (SumCrab, "SumCrab"),
    (SumTrestle, "SumTrestle"),
    (SumCoil, "SumCoil"),
    (SumPawl, "SumPawl"),
    (SumWeight, "SumWeight"),
    (SumStone, "SumStone"),
    (SumHeart, "SumHeart"),
    (SumBasket, "SumBasket"),
    (SumLeaf, "SumLeaf"),
];

/// 밧줄의 굵기. 무게를 지는 줄이라 손가락 셋쯤이다.
const ROPE: f32 = 0.8;
/// 팔의 높이(마루에서)와 물레의 굴대의 높이.
const JIB: f32 = 7.7;
const AXLE: f32 = 0.95;
/// 손잡이의 굴대의 높이와 그 팔, 통의 굴대에서 사람 쪽으로 나온 거리. 모형과 `folk::duo`의 몸짓이 이 값에 맞춰 있다.
const SHAFT: f32 = 0.90;
const THROW: f32 = 0.16;
const FORE: f32 = 1.05 - hoist::WINCH;
/// 통에 감긴 줄 한 바퀴의 폭과, 감긴 줄의 반지름. 도르래의 걸이는 통에서 (앞으로, 위로) 이만큼이다.
const PITCH: f32 = 0.096;
const COIL: f32 = 0.215;
const HOOK: [f32; 2] = [0.40, 1.84];
/// 걸이에 늘어진 끈의 길이와 당겨 쥔 각, 손을 놓는 몫.
const SLING: f32 = 0.26;
const PULL: f32 = 1.22;
const LET: f32 = 0.6;
/// 그렝이의 모형에서 도르래의 윗고리가 있는 자리와 바퀴의 굴대 쪽.
const EYELET: Vec3 = Vec3::new(-0.40, 0.40, -0.67);
const SHEAVE: Vec3 = Vec3::new(0.938, 0.0, 0.347);
/// 1P의 통에 처음부터 감긴 바퀴와 돌이 팔 끝까지 오르는 동안 더 감기는 바퀴. 2P의 통에는 그동안 따라 감겼다가, 돌을 내리는 동안 그만큼 풀린다.
const WOUND: [f32; 2] = [1.2, 6.2];
const PAID: [f32; 3] = [1.4, 5.2, 1.7];
/// 2P의 물레 뒤에 세운 가위다리의 도르래. 줄이 사람의 머리 위로 지나가게 높이 달았다. 통에서 (뒤로, 위로) 이만큼이다.
const SHEARS: [f32; 2] = [0.42, 3.05];
/// 마루에 쥐는 줄의 굵기.
const LINE: f32 = 0.36;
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

/// 사람의 바로 앞에 있어도 비우지 않는 줄. 가는 만큼 꼬임도 잘다.
fn held(out: &mut Vec<Instance>, from: Vec3, to: Vec3, thick: f32) {
    let first = out.len();
    let parts = (from.distance(to) / thick).ceil().max(1.0) as u32;
    (0..parts).for_each(|k| cord(out, CordRope, from.lerp(to, k as f32 / parts as f32), from.lerp(to, (k + 1) as f32 / parts as f32), thick));
    out[first..].iter_mut().for_each(priced);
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
    // 돌 너머에서 두 사람을 볼 때 받침틀이 반쯤 비워지지 않는다.
    solid(out, SumRing, top, Quat::IDENTITY);
    put(out, SumDeck, top, Quat::IDENTITY, Vec3::ONE);
    // 일곱 해의 볕에 바랜 널이라 사람의 어두운 옷보다 밝다.
    out.last_mut().into_iter().for_each(|i| i.color = Vec4::new(1.75, 1.70, 1.60, 1.0));
    edges().iter().for_each(|edge| rope(out, edge));
    // 비계의 끝에서 벽을 넘는 널.
    for way in 0..2 {
        let over: Vec<Vec3> = sim::summit::crane::LINES[way][0].iter().copied().skip_while(|p| p.y < DECK - 0.01).take_while(|p| polar(CRANE, *p)[0] > FAN[2] - 0.6).map(|p| p - Vec3::Y * 0.01 * way as f32).collect();
        deck(out, &over, 1.5);
    }
    let (foot, rot) = head();
    put(out, SumHead, foot, rot, Vec3::ONE);
    put(out, SumMast, mast(), facing(AXIS[CRANE] - mast().with_y(0.0)), Vec3::ONE);
    for (s, shape) in [SumCrab, SumTrestle].into_iter().enumerate() {
        let (foot, turn) = frame(s);
        solid(out, shape, foot, turn);
    }
}

/// `s`번째 물레의 통 밑의 마루와 그 틀. x가 굴대이고 +z에 사람이 선다.
fn frame(s: usize) -> (Vec3, Quat) {
    let (at, away) = winches()[s];
    (at + away * 1.05, Quat::from_rotation_y((-away.x).atan2(-away.z)))
}

/// 두 손잡이가 돈 각. 1P의 것은 감고 돌리는 만큼이고 2P의 것은 쥐고 있는 동안 센 것이다.
fn handles(w: &World, t: f32) -> [f32; 2] {
    let works = works(w);
    [-2.0 * TAU * turns(works, t)[0] - works.arm * 26.0, works.reel[0] + (works.reel[1] - works.reel[0]) * t]
}

/// 두 통에 감긴 바퀴.
fn turns(works: &hoist::Works, t: f32) -> [f32; 2] {
    let y = works.was + (works.y - works.was) * t;
    let risen = (y - hoist::LOW) / (HIGH - hoist::LOW);
    let hauled = if works.stage >= Stage::Lower { ((HIGH - y) / (HIGH - HELD)).clamp(0.0, 1.0) } else { 0.0 };
    [WOUND[0] + WOUND[1] * risen, PAID[0] + PAID[1] * if hauled > 0.0 { 1.0 } else { risen } - PAID[2] * hauled]
}

/// `s`번째 손잡이의 나무 자루의 가운데.
fn knob(w: &World, s: usize, t: f32) -> Vec3 {
    let (foot, turn) = frame(s);
    foot + turn * (Vec3::new(0.0, SHAFT, FORE) + Quat::from_rotation_x(handles(w, t)[s]) * Vec3::Y * THROW)
}

/// 걸이에 늘어진 짧은 끈의 끝. 도르래를 걸 때는 사람이 앞으로 당겨 쥐고, 놓으면 흔들리다 곧게 선다.
fn sling(works: &hoist::Works) -> Vec3 {
    let (foot, turn) = frame(0);
    let r = rigging(works, 0);
    let free = (r - LET) * (hoist::RIG - REACH) as f32;
    let lean = PULL * if works.rig[0] >= hoist::RIG { 0.0 } else if r < LET { smooth(((r - 0.3) / 0.15).clamp(0.0, 1.0)) } else { (-free / 9.0).exp() * (free / 4.0).cos() };
    foot + turn * Vec3::new(0.0, HOOK[1] - SLING * lean.cos(), HOOK[0] + SLING * lean.sin())
}

/// 도르래를 들어 걸고 줄을 꿰는 몫. 걸어가는 동안은 0이다.
fn rigging(works: &hoist::Works, n: usize) -> f32 {
    ((works.rig[n] as f32 - REACH as f32) / (hoist::RIG - REACH) as f32).clamp(0.0, 1.0)
}

/// 도르래의 고리. 그 사람의 배 앞에서 당겨 쥔 끈까지 들려 오른다.
fn lifted(works: &hoist::Works) -> Vec3 {
    let (foot, turn) = frame(0);
    (foot + turn * Vec3::new(0.0, 1.45, 0.72)).lerp(sling(works), smooth((rigging(works, 0) / 0.45).min(1.0)))
}

/// `i`번째 사람이 두 손으로 하는 일. `rim`은 그가 씌울 덮개의 테다.
pub fn deed(world: &World, i: usize, rim: Vec3) -> Option<Deed> {
    if world.place() != Place::Summit || world.room() != Some(CRANE) {
        return None;
    }
    let works = works(world);
    match works.stage {
        Stage::Rig if works.hold[i] == Some(0) => (rigging(works, 0) < LET).then(|| Deed::Lift(lifted(works) - Vec3::Y * 0.46 - winches()[0].1 * 0.03)),
        Stage::Rig | Stage::Raise | Stage::Swing | Stage::Lower => works.hold[i].map(|s| Deed::Crank(knob(world, s, 1.0))),
        Stage::Cover => (1..hoist::COVER).contains(&works.covers[1 - i]).then_some(Deed::Cover(rim)),
        Stage::Grip if works.work[i] => Some(Deed::Rope(letting(i))),
        // 먼저 뗀 사람도 손을 내리지 않고 편 채 짝을 기다린다.
        Stage::Grip => (works.hands.off > 0).then(|| Deed::Open(letting(i))),
        // 걸어 나가면 손을 거둔다.
        Stage::After if works.set < hoist::FAR => {
            let p = world.players[i].as_ref();
            p.is_none_or(|p| p.pos.distance(p.prev_pos) < 0.02).then(|| Deed::Open(letting(i)))
        }
        _ => None,
    }
}

/// 줄을 놓은 1P의 왼손이 펴지지 않는 때. 볕뉘를 만날 때까지다.
pub fn stiff(world: &World) -> bool {
    let works = works(world);
    world.room() == Some(CRANE) && (works.set > 0 || works.hands.off > 0 && !works.work[0])
}

/// `who`가 찬 등에 덮개가 씌워진 몫.
pub fn cover(world: &World, who: usize) -> f32 {
    works(world).covers[who] as f32 / hoist::COVER as f32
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
    let (foot, turn) = frame(0);
    let hook = sling(works);
    held(out, foot + turn * Vec3::new(0.0, HOOK[1], HOOK[0]), hook, LINE);
    // 물레 앞에 닿아 꺼내 들기 전에는 보이지 않는다.
    if works.rig[0] >= REACH {
        let lay = turn * Quat::from_rotation_arc(SHEAVE, Vec3::X);
        well::lent(out, GrengPulley, lifted(works) - lay * EYELET, lay);
    }
    let lean = Quat::from_rotation_y(works.arm * 1.4);
    solid(out, SumStone, at, lean);
    // 반짝의 불은 두 사람의 등과 함께 꺼지고 수정만 남는다.
    let fire = 0.16 + 0.84 * (1.0 - smooth(((works.set as f32 + t - hoist::DARK as f32) / 24.0).clamp(0.0, 1.0)));
    out.push(Instance { form: FACET, ..instance(SumHeart, at, lean, Vec3::ONE, (hex(0x8fb4c0) * 0.62 * fire).extend(1.0), CRYSTAL) });
    // 바구니는 돌이 테에 닿기 전에 위로 벗겨져 팔 끝에 걸린다.
    let bare = smooth(((HELD + 1.6 - works.y) / 1.5).clamp(0.0, 1.0) * f32::from(u8::from(works.stage >= Stage::Lower)));
    // 팔 끝까지 걷혀 올라가, 줄 앞에 설 때는 테 위에 놓는 줄 둘만 남는다.
    let basket = at + Vec3::Y * 5.6 * bare;
    solid(out, SumBasket, basket, lean);
    let [one, two] = [0, 1].map(|s| {
        let (foot, turn) = frame(s);
        foot + turn * Vec3::new(coiled(turns(works, t)[s]), AXLE + COIL * 0.7, if s == 0 { COIL * 0.7 } else { -COIL * 0.7 })
    });
    // 줄은 통에서 도르래로, 기둥의 꼭대기로, 팔 끝으로, 바구니로 차례로 나아간다.
    let crown = base + way * 0.3 + Vec3::Y * (JIB + 0.42);
    let path = [one, hook - Vec3::Y * 0.53, crown, tip + Vec3::Y * 0.45 - way * 0.2, basket + Vec3::Y * 2.55];
    thread(out, &path, if works.rigged[1] { rigging(works, 1) } else { 0.0 }, 0.0);
    // 2P의 줄도 같은 팔 끝을 넘는다. 오르는 동안 따라 감기고, 쥐면 팽팽해져 흔들림을 잡고, 풀면 돌이 내려온다.
    let (foot, turn) = frame(1);
    let shears = foot + turn * Vec3::new(0.0, SHEARS[1], -SHEARS[0]);
    let aside = way.cross(Vec3::Y) * 0.20;
    let tight = works.work[1] || works.stage >= Stage::Lower;
    thread(out, &[two, shears, crown + aside, tip + Vec3::Y * 0.45 - way * 0.2 + aside, basket + Vec3::Y * 2.55], if works.rigged[1] { rigging(works, 1) } else { 0.0 }, if tight { 0.06 } else { 0.55 });
    if !works.rigged[1] || rigging(works, 1) < 1.0 {
        // 바구니에 아직 줄이 없다. 팔 끝의 헌 줄만 바람에 흔들린다.
        cord(out, CordRope, tip - Vec3::Y * 1.8, tip - Vec3::Y * 0.15, ROPE);
    }
    // 팔을 돌리는 줄. 물레의 작은 바퀴에서 기둥의 목에 누운 큰 바퀴로 올라가 한 바퀴 감고 내려온다.
    let (foot, rot) = frame(0);
    let low = foot + rot * Vec3::new(-0.78, 1.17, 0.0);
    let wheel = base + Vec3::Y * (JIB - 0.14);
    let side = (low - wheel).with_y(0.0).normalize().cross(Vec3::Y) * 0.74;
    for s in [1.0, -1.0] {
        cord(out, CordRope, low + rot * Vec3::Z * 0.10 * s, wheel + side * s, 0.34);
    }
    winch(out, world, t);
    lines(out, world, (tip, at), time);
    door(out, works.set as f32 + t);
}

/// 도르래들을 차례로 넘는 줄. `part`만큼 꿰였다. 가장 긴 것인 세 번째 도르래까지는 `sag`만큼 처진다.
fn thread(out: &mut Vec<Instance>, path: &[Vec3; 5], part: f32, sag: f32) {
    let long: f32 = path.windows(2).map(|p| p[0].distance(p[1])).sum();
    let mut left = long * part;
    for (n, pair) in path.windows(2).enumerate() {
        let far = pair[0].distance(pair[1]);
        let to = (left / far).min(1.0);
        if left > 0.05 && n == 1 {
            let on = |s: f32| pair[0].lerp(pair[1], s) - Vec3::Y * sag * 4.0 * s * (1.0 - s);
            (0..10).for_each(|k| held(out, on(to * k as f32 / 10.0), on(to * (k + 1) as f32 / 10.0), 0.5));
        } else if left > 0.05 {
            let to = pair[0].lerp(pair[1], to);
            held(out, pair[0], to, if n == 0 { 0.5 } else { ROPE });
        }
        left -= far;
    }
}

/// `n`바퀴째 줄이 통의 어디에 있는지.
fn coiled(n: f32) -> f32 {
    -0.36 + PITCH * n
}

/// 두 물레의 통과 손잡이와 감긴 줄. 통이 도는 만큼 줄이 한 바퀴씩 늘고 준다.
fn winch(out: &mut Vec<Instance>, world: &World, t: f32) {
    let turned = handles(world, t);
    for (s, n) in turns(works(world), t).into_iter().enumerate() {
        let (foot, rot) = frame(s);
        let (axle, spin) = (foot + Vec3::Y * AXLE, Quat::from_rotation_x(if s == 0 { n * TAU } else { -n * TAU }));
        solid(out, [SumWinch, SumSpool][s], axle, rot * spin);
        solid(out, [SumCrank, SumReel][s], foot + rot * Vec3::new(0.0, SHAFT, FORE), rot * Quat::from_rotation_x(turned[s]));
        for k in 0..n.ceil() as u32 {
            // 마지막 바퀴는 감기는 만큼만 통에 눕는다.
            solid(out, SumCoil, axle + rot * Vec3::X * (coiled(k as f32).min(coiled(n - 1.0))), rot * spin);
        }
        if s == 0 {
            // 멈춤쇠가 역톱니를 하나씩 넘는다.
            let lift = (n * 16.0).fract() * 0.16;
            solid(out, SumPawl, axle + rot * Vec3::new(-0.50, 0.33, 0.24), rot * Quat::from_rotation_x(-0.1 + lift));
        }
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
        let tight = works.work[i];
        // 놓은 지 얼마나 됐는지. 무게에서 풀린 줄은 한 번 튀어 오르고, 흔들리다 바람에만 흔들린다.
        let loose = if works.set > 0 { works.set as f32 } else if tight { 0.0 } else { works.hands.off as f32 };
        let kick = if loose > 0.0 { 0.42 * (-loose / 26.0).exp() * (loose / 9.0).sin().abs() } else { 0.0 };
        // 놓은 줄은 팔 끝의 밑으로 돌아가 돌 위에서 흔들리다 선다. 한 손만 뗀 동안에는 조금 늦춰질 뿐이다.
        let back = if works.set > 0 { 1.0 - (-loose / 70.0).exp() * (loose / 24.0).cos() } else { 0.25 * (loose / 30.0).min(1.0) };
        let sway = if tight { 0.0 } else { (time * TAU / period).sin() * if works.set > 0 { 0.07 } else { 0.05 } };
        let to = to - away * 1.5 * back;
        // 쥔 손의 높이까지 비스듬히 오고 그 밑으로는 곧게 늘어진다.
        let hand = (to + Vec3::Y * (1.12 + kick) + (away.cross(Vec3::Y) + away * 0.3) * sway).lerp(top, 1.0 - down);
        let belly = top.lerp(hand, 0.5);
        held(out, top, belly, LINE);
        held(out, belly, hand, LINE);
        let end = (to + Vec3::Y * (if works.set > 0 { 0.12 + 0.55 * back.min(1.0) } else { 0.12 } + kick * 1.3) + away.cross(Vec3::Y) * sway * 1.6).lerp(top, 1.0 - down);
        if hand.distance(end) > 0.2 {
            held(out, end, hand, LINE);
        }
        if works.set == 0 {
            // 줄의 다른 쪽은 돌의 어깨를 문다.
            held(out, at + away * 0.8 + Vec3::Y * 1.2, top, LINE);
        }
    }
}

/// 돌집의 문짝 둘과 그것을 막은 버팀목. 돌이 놓여 갈비가 제 힘으로 서면 버팀목이 빠지고 문이 안으로 열린다.
fn door(out: &mut Vec<Instance>, set: f32) {
    let (foot, rot) = head();
    let fall = smooth(((set - hoist::OPEN as f32) / 34.0).clamp(0.0, 1.0));
    // 난간 밖으로 나가지 않게 물레 쪽의 마루에 눕는다.
    let aside = Vec3::new(0.0, 0.25 * (fall * TAU / 2.0).sin(), -2.1 * fall);
    let first = out.len();
    put(out, SumStrut, foot + rot * aside, rot * Quat::from_rotation_y(0.08 * fall), Vec3::new(1.0, 1.0 - 0.93 * fall, 1.0));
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
    // 널에 되비친 아침 볕. 일하는 손과 어두운 옷이 그늘에 묻히지 않는다.
    let works = works(world);
    if works.set >= hoist::FAR {
        return;
    }
    let spots = if works.stage >= Stage::Ask { [0, 1].map(|i| hoist::post(i).0 * 0.5 + AXIS[CRANE] * 0.5) } else { winches().map(|(at, _)| at.lerp(spot(CRANE, 9.0, 252.0, DECK), 0.28)) };
    glows.extend(spots.map(|at| Lamp { at: at.with_y(DECK + 1.9), radius: 6.0, color: hex(0xffe6c8) * 2.2, seed: 0.0 }));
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
