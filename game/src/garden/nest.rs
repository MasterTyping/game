//! 너새의 무대. 마을 위로 솟은 둥근 탑의 지붕과, 너새의 손에서 바퀴와 바람기둥과 팔 끝을 지나 그물을 붙든 줄.
//! 줄이 이 싸움의 알림이다. 팽팽하면 머리 위 높이 뻗고, 늘어지면 바람기둥 속으로 처지고, 끊기면 두 끝이 늘어진다.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use glam::{Mat4, Quat, Vec3, Vec4};
use sim::{DT, World};
use sim::boss::{Boss, Hazard, Prop, PropKind, STEPS};
use sim::castle::Floor;
use sim::garden::hill::{self, CORE, DECK, DECKS, DRAFT, RIM, SAIL, TOWER, spot, toward};
use sim::arena::Stage;
use sim::crystal::BITE;
use sim::garden::nest::{self as rule, AIM, ARM, BUNDLE, FALL, FURL, HEAP, SLACK, STACK, THROW, TIGHTEN, TILE, WHEEL, ballast, columns};
use sim::garden::{BLOW, CLIMB, LANE_HALF, PASS, act, lane, rushed};
use sim::level::Level;

use super::hill::ring;
use crate::devices;
use crate::dressing::gothic;
use crate::fx;
use crate::models::{Rig, hex, instance, random};
use crate::render::{Instance, PLAIN, STONE, WHOLE};
use crate::shapes::Shape::{self, *};
use crate::theatre::stone;

const WALL: u32 = 0x868c90;
const TRIM: u32 = 0xb4b8ba;
const PAVE: u32 = 0x8f9698;
const SLATE: [u32; 3] = [0x7d8894, 0x8d98a3, 0x6d7883];
const ROOF: u32 = 0x3e464f;
/// 저녁 하늘과 잿빛 지붕 앞에서 또렷한, 볕에 바랜 밧줄의 빛.
const HEMP: Vec3 = Vec3::new(2.6, 2.3, 1.8);
/// 매듭에 묶은 천의 빛. 붉지 않고 돌바닥보다 밝다.
const CLOTH: Vec3 = Vec3::new(1.15, 0.95, 0.66);
/// 탑이 마을 바닥에서 솟은 높이.
const HIGH: f32 = 45.0;
/// 줄이 탑을 떠나는 거리와, 그물의 안팎 둘레.
const RIMMED: f32 = TOWER[0] + 0.7;
const NET: [f32; 2] = [CORE + 0.6, RIM + 2.8];
/// 손에 쥔 기와의 배율과, 손을 떠나 하늘까지 솟는 틱.
const GRASP: f32 = 0.55;
const SOAR: u32 = 30;
/// 기와가 손을 떠나 바닥에 닿을 때까지보다 긴 틱.
pub const ALOFT: u32 = 90;
/// 끊긴 매듭이 다 풀리는 틱.
const UNTIE: f32 = 20.0;
/// 처져 있을 때와, 바깥 지붕이 떨어진 뒤 끌어올린 그물의 높이.
const LOW: f32 = -12.0;
const DRAWN: f32 = -4.2;

/// 장대. `VilPost`는 길이가 4다.
fn pole(out: &mut Vec<Instance>, shape: Shape, from: Vec3, to: Vec3, wide: f32) {
    let way = to - from;
    out.push(instance(shape, from, Quat::from_rotation_arc(Vec3::Y, way.normalize_or(Vec3::Y)), Vec3::new(wide, way.length() / 4.0, wide), Vec3::ONE.extend(1.0), PLAIN));
}

/// 두 점을 잇는 줄. 조각의 길이는 `step`이다. 가늘어서 사람을 가리지 않으므로 사람 앞에서도 비우지 않는다.
fn rope(out: &mut Vec<Instance>, from: Vec3, to: Vec3, (thick, step): (f32, f32), color: Vec3) {
    let way = to - from;
    let count = (way.length() / step).ceil().max(1.0);
    let turn = Quat::from_rotation_arc(Vec3::Y, way.normalize_or(Vec3::Y));
    let size = Vec3::new(thick, way.length() / count, thick);
    out.extend((0..count as u32).map(|i| Instance { form: WHOLE, ..instance(CordRope, from + way * i as f32 / count, turn, size, color.extend(1.0), PLAIN) }));
}

/// 가운데가 `dip`만큼 늘어진 줄.
fn hang(out: &mut Vec<Instance>, from: Vec3, to: Vec3, dip: f32, thick: f32) {
    let at = |s: f32| from.lerp(to, s) - Vec3::Y * dip * 4.0 * s * (1.0 - s);
    let count = if dip < 0.05 { 1 } else { 10 };
    (0..count).for_each(|n| rope(out, at(n as f32 / count as f32), at((n + 1) as f32 / count as f32), (thick, 1.0), HEMP));
}

fn center(level: &Level) -> Option<Vec3> {
    level.floor.as_ref()?.stage.center
}

/// 바람기둥 위를 지나는 줄의 두 끝: 탑의 바퀴와 팔 끝.
fn ends(center: Vec3, n: usize) -> [Vec3; 2] {
    let turn = DECKS[n] + DRAFT;
    [center + spot(turn, RIMMED) + Vec3::Y * WHEEL, center + spot(turn, ARM[0]) + Vec3::Y * ARM[1]]
}

/// 줄이 걸린 바퀴. 면이 줄을 따라 선다. 모형은 땅에 닿은 데가 원점이라 굴대가 0.74 위에 있다.
fn wheel(out: &mut Vec<Instance>, at: Vec3, turn: f32, size: f32) {
    out.push(instance(VilWheel, at - Vec3::Y * 0.74 * size * 2.0, Quat::from_rotation_y(turn), Vec3::splat(size), Vec3::ONE.extend(1.0), PLAIN));
}

/// 움직이지 않는 것: 탑과 안쪽 지붕, 부벽 끝의 돌단과 줄을 받친 팔, 저 아래 떠나온 마을.
pub fn decor(out: &mut Vec<Instance>, level: &Level) {
    let Some(center) = center(level) else { return };
    let mut rig = Rig { material: STONE, ..Rig::new(out, center, Quat::IDENTITY) };
    let wide = CORE * 2.02;
    rig.part(Cylinder, [0.0, -0.45, 0.0], [wide, 0.9, wide], PAVE);
    // 마을까지 내려가는 탑의 몸.
    for (y, tall, thin, color) in [(-1.3, 0.8, 0.985, TRIM), (-HIGH / 2.0 - 1.0, HIGH - 1.0, 0.95, WALL), (-9.0, 0.7, 0.97, TRIM), (-19.0, 0.7, 0.97, TRIM)] {
        rig.part(Cylinder, [0.0, y, 0.0], [wide * thin, tall, wide * thin], color);
    }
    // 바람이 솟는 굴뚝. 바깥 지붕이 떨어지면 드러난다.
    for foot in columns(center) {
        rig.part(Cylinder, (foot - center - Vec3::Y * (HIGH / 2.0 + 0.15)).to_array(), [3.8, HIGH, 3.8], WALL);
        rig.part(Cylinder, (foot - center - Vec3::Y * 1.4).to_array(), [4.2, 0.5, 4.2], TRIM);
    }
    let [thick, high] = TOWER;
    rig.part(Cylinder, [0.0, high / 2.0, 0.0], [thick * 2.0, high, thick * 2.0], WALL);
    for (y, grow) in [(0.3, 0.7), (6.6, 0.3), (high, 0.8)] {
        rig.part(Cylinder, [0.0, y, 0.0], [thick * 2.0 + grow, 0.6, thick * 2.0 + grow], TRIM);
    }
    for n in 0..4 {
        let turn = Quat::from_rotation_y(n as f32 * FRAC_PI_2 + 0.4);
        gothic::window(out, center + turn * Vec3::Z * (thick - 0.05) + Vec3::Y * 4.0, turn, [1.1, 2.6], TRIM, None);
        let side = turn * Quat::from_rotation_y(PI / 4.0);
        gothic::pillar(out, center + side * Vec3::Z * (thick - 0.1), side, 8.5, false, TRIM);
    }
    gothic::roof(out, center + Vec3::Y * (high + 0.3), thick * 2.5, 7.0, ROOF);

    let [far, top, half] = DECK;
    for (n, turn) in DECKS.into_iter().enumerate() {
        let at = center + spot(turn, far) + Vec3::Y * top;
        stone(out, HillDeck, at, Quat::IDENTITY, Vec3::new(half / 2.6, 1.0, half / 2.6));
        // 밑에서 올라온 부벽의 네 모서리. 바깥 지붕이 떨어져도 돌단은 여기에 선다.
        let mut rig = Rig { material: STONE, ..Rig::new(out, at, Quat::IDENTITY) };
        for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            rig.part(Box, [x * (half - 0.35), -(top + HIGH) / 2.0 - 0.3, z * (half - 0.35)], [0.6, top + HIGH, 0.6], WALL);
        }
        let [reel, tip] = ends(center, n);
        // 돌단에 선 장대가 바람기둥 바깥으로 팔을 뻗어 줄을 받친다.
        let foot = center + spot(turn + 0.1, 20.6) + Vec3::Y * top;
        let head = foot + Vec3::Y * (ARM[1] - top + 0.5);
        pole(out, VilPost, foot, head, 1.5);
        // 바깥으로 뻗은 것은 눈앞을 스치면 통째로 비운다. 장대는 돌단에 그대로 서 있다.
        let first = out.len();
        pole(out, VilPost, head - Vec3::Y * 0.3 - (tip - head).normalize() * 0.6, tip + Vec3::Y * 0.2, 1.3);
        pole(out, VilBrace, foot.lerp(head, 0.6), head.lerp(tip, 0.45), 1.2);
        wheel(out, tip, turn + DRAFT, 0.34);
        out[first..].iter_mut().for_each(|i| i.form = WHOLE);
        pole(out, VilPost, center + spot(turn + DRAFT, thick - 0.3) + Vec3::Y * (WHEEL - 0.3), center + spot(turn + DRAFT, RIMMED + 0.3) + Vec3::Y * (WHEEL - 0.3), 1.3);
        wheel(out, reel, turn + DRAFT, 0.45);
    }

    // 떠나온 마을이 탑의 발치에 펼쳐진다.
    let first = out.len();
    crate::roof::decor(out, level);
    crate::roof::surround(out, Some(0));
    let away = Mat4::from_translation(center - Vec3::Y * HIGH - sim::roof::AXIS.with_y(0.0));
    out[first..].iter_mut().for_each(|i| i.model = away * i.model);
}

/// 매 프레임 바뀌는 것: 떨어지는 지붕과 내려오는 부채, 줄과 그물, 달려올 길의 두 가장자리.
pub fn scene(out: &mut Vec<Instance>, world: &World, floor: &Floor, boss: &Boss, time: f32) {
    let Some(center) = center(&world.level) else { return };
    ring(out, world, center, time, false);
    let [_, long, half] = SAIL;
    for b in floor.stage.pieces.iter().filter(|p| p.phases.start > 0).flat_map(|p| p.boxes(&world.level).map(move |b| (b, p.part))) {
        // 사람을 가리지 않게 탑에 접혀 서 있다가, 버팀줄이 묶인 바깥 지붕이 떨어지면 제 무게로 펴지며 눕는다.
        let (b, part) = b;
        // 접힌 채 탑을 타고 미끄러진 다음 도개교처럼 눕는다. 화면의 눈높이에서 펴지면 너새를 가린다.
        let folded = (part * 2.0).clamp(0.0, 1.0);
        let lie = b.center.with_y(center.y);
        let way = (b.center - center).with_y(0.0).normalize_or(Vec3::X);
        let stand = center + way * RIMMED + Vec3::Y * (5.0 + 2.6 * (part * 2.0 - 1.0).clamp(0.0, 1.0));
        // 사람의 머리 위로 넘어간다.
        let at = lie.lerp(stand, folded) + Vec3::Y * 3.0 * (folded * PI).sin();
        let turn = b.rot * Quat::from_rotation_z(folded * FRAC_PI_2);
        // 정원의 날개보다 비바람에 바랜 잿빛 나무다.
        out.push(instance(HillSail, at, turn, Vec3::new(long / 4.6, 1.0, half / 2.2), Vec4::new(1.0, 1.25, 1.3, 1.0), PLAIN));
        // 탑 꼭대기에서 바깥 끝을 매단 사슬. 이야기의 낮은 화면에서는 얼굴을 가로지르므로 뺀다.
        if world.cinema(1.0).is_none() {
            let first = out.len();
            devices::cord(out, CordChain, at + turn * Vec3::X * (long - 0.3), center + way * TOWER[0] + Vec3::Y * (WHEEL - 0.6), 0.8);
            out[first..].iter_mut().for_each(|c| c.form = WHOLE);
        }
    }

    // 쉬는 화면에서는 `time`이 앞서가므로 한 틱에서 멈춘다.
    let t = (time / DT - world.tick as f32).clamp(0.0, 1.0);
    // 바깥 지붕의 마지막 조각이 떨어지는 동안, 밑에 처져 있던 그물을 끌어올린다.
    let gone = floor.stage.pieces.iter().filter(|p| p.phases.start == 0).map(|p| p.part).fold(1.0, f32::min);
    let knots: Vec<&Prop> = floor.props.iter().filter(|p| p.kind == PropKind::Plate).collect();
    // 끊긴 줄은 너새가 일어나는 동안 끌어올린다.
    let down = (boss.dazed as f32 / TIGHTEN as f32).min(1.0);
    let slack = |p: &Prop| {
        if p.hp <= 0.0 {
            return down;
        }
        // 제 무게로 점점 빨리 떨어져, 다 처진 데서 한 번 출렁인다.
        let part = (p.ticks as f32 + t) / FALL as f32;
        let drop = if part < 1.0 { part * part } else { 1.0 + 0.16 * (-(part - 1.0) * 1.1).exp() * ((part - 1.0) * 4.0).sin() };
        drop.min((p.life as f32 - p.ticks as f32 - t) / TIGHTEN as f32).max(0.0)
    };
    let beaten = boss.hp <= 0.0;
    let most = if beaten { 1.0 } else { knots.iter().map(|p| slack(p)).fold(0.0, f32::max) };
    let net = LOW + (DRAWN - LOW) * gone - 1.2 * most;
    web(out, center, net, time);

    for n in 0..3 {
        let [reel, tip] = ends(center, n);
        let edge = center + spot(DECKS[n] + DRAFT, NET[1]) + Vec3::Y * net;
        let over = center + spot(DECKS[n] + DRAFT, DECK[0]);
        let near = |p: &&&Prop| (p.pos - over).with_y(0.0).length() < 1.0;
        let taut = reel.lerp(tip, (DECK[0] - RIMMED) / (ARM[0] - RIMMED));
        match knots.iter().find(near) {
            _ if beaten => {
                // 손을 놓은 줄은 바퀴를 타고 빠져나가 팔 끝에만 늘어져 있다.
                hang(out, tip, tip - Vec3::Y * 5.0 + spot(DECKS[n] + DRAFT, -0.6), 0.3, 1.8);
            }
            Some(p) if p.hp <= 0.0 => {
                // 매듭은 감긴 것이 끝에서부터 풀리며 탑 쪽 줄에 딸려 간다. 끊긴 두 끝이 저마다 매인 데로 튕겨 올랐다가 늘어져 흔들린다. 일어나며 끌어올려 다시 건다.
                let age = p.ticks as f32 + t;
                let away = spot(DECKS[n] + DRAFT, 1.0);
                for (post, side, long) in [(reel, 1.6f32, 7.0), (tip, -0.8, 5.6)] {
                    let sway = (age * 0.12).cos() * 2.6 * (-age / 45.0).exp() * side.signum();
                    let loose = post + away * (side + sway) - Vec3::Y * long;
                    let leap = (age / 26.0).min(1.0);
                    let end = p.pos.lerp(loose, leap) + ((post - p.pos) * 0.25 + Vec3::Y * 1.2) * (leap * PI).sin();
                    let end = taut.lerp(end, down);
                    hang(out, post, end, 1.4 * (leap * PI).sin() * down, 1.8);
                    if post == reel && age < UNTIE {
                        bind(out, end, (tip - reel).normalize(), age / UNTIE, time);
                    }
                }
            }
            found => {
                let s = found.map_or(0.0, |p| slack(p));
                // 되감기기 전 1초는 줄이 떤다.
                let left = found.map_or(f32::MAX, |p| p.life as f32 - p.ticks as f32);
                let shake = if left < 60.0 { Vec3::Y * (time * 60.0).sin() * 0.12 } else { Vec3::ZERO };
                let knot = taut.lerp(over + Vec3::Y * SLACK, s) + shake * s;
                hang(out, reel, knot, 0.9 * s, 1.8);
                hang(out, knot, tip, 0.5 * s, 1.8);
                if s > 0.0 {
                    bind(out, knot, (tip - reel).normalize(), 0.0, time);
                    lift(out, over.with_y(center.y), s.min(1.0), time);
                }
            }
        }
        // 팔 끝을 넘은 줄이 지붕 밖의 그물을 붙든다.
        hang(out, tip, edge, 0.0, 1.8);
    }
    if beaten {
        return;
    }
    // 세 바퀴는 탑을 두른 한 줄로 이어지고, 그 끝은 `reel`이 너새의 손에 잇는다.
    for n in 0..20 {
        let at = |n: i32| center + spot(n as f32 * TAU / 20.0, RIMMED) + Vec3::Y * WHEEL;
        rope(out, at(n), at(n + 1), (1.8, 1.4), HEMP);
    }
    if boss.act == act::GALE && (20..BLOW.end).contains(&boss.ticks) && boss.dazed == 0 {
        super::gale(out, boss, time);
    }
    if let Some(path) = lane(boss) {
        // 달려올 길은 다 칠하지 않고 두 가장자리만 가늘게 알린다.
        // 다 지나온 끝에서 짧은 토막이 몸 밑에 남지 않게 한다.
        if rushed(boss) > 0.9 {
            return;
        }
        let from = path.from + (path.to - path.from) * rushed(boss);
        for side in [-LANE_HALF, LANE_HALF] {
            fx::bend(out, path.center, (path.radius + side, 0.09), [from, path.to], false);
        }
    }
}

/// 처진 줄의 매듭. 같은 새끼줄로 줄을 빽빽이 감고, 그 위를 비스듬히 엇갈려 동여맸다. 지름이 `KNOT`의 두 배쯤이라 보이는 데가 닿는 데다. `loose`가 0에서 1로 가면 헐거워지며 다 풀린다.
fn bind(out: &mut Vec<Instance>, knot: Vec3, along: Vec3, loose: f32, time: f32) {
    let turn = Quat::from_rotation_arc(Vec3::X, along);
    // 줄에서 잰 거리와 감은 각도와, 줄을 따라 간 거리.
    let at = |far: f32, angle: f32, x: f32| knot + turn * Vec3::new(x, far * angle.cos(), far * angle.sin()) * (1.0 + 0.7 * loose);
    let mut coil = |thick: f32, parts: usize, path: &dyn Fn(f32) -> Vec3| {
        for n in 0..(parts as f32 * (1.0 - loose)).ceil() as usize {
            let [a, b] = [n, n + 1].map(|n| path(n as f32 / parts as f32));
            // 꺾이는 데가 벌어지지 않게 조금씩 겹친다.
            let lap = (b - a) * 0.12;
            rope(out, a - lap, b + lap, (thick, 2.0), HEMP * (0.86 + 0.14 * random(n as u32)));
        }
    };
    // 속은 줄에 나란히 네 바퀴 반 감고 가운데가 불룩하다. 조각이 짧으면 꼬임이 뭉개져 바구니처럼 보인다.
    coil(2.3, 29, &|s| at(0.32 + 0.14 * (s * PI).sin(), s * 4.5 * TAU, 1.25 * (s - 0.5)));
    // 겉은 엇갈려 비스듬히 두 줄씩 조인다.
    for (side, x) in [(1.0, -0.14), (1.0, 0.14), (-1.0, -0.14), (-1.0, 0.14)] {
        coil(2.1, 8, &|s| at(0.62 + 0.03 * side, s * TAU, x + 0.46 * side * (s * TAU + 0.7).cos()));
    }
    // 동여매고 남은 짧은 끄트머리. 끝은 올이 풀렸다.
    for (side, long) in [(-1.0, 0.75), (1.0, 0.55)] {
        let from = at(0.55, PI + side * 0.5, side * 0.3);
        let sway = (time * 2.3 + side).sin() * 0.05;
        let to = from + Vec3::new(0.12 * side + sway, -long, 0.1 * side) * (1.0 - loose);
        rope(out, from, to, (2.0, 2.0), HEMP);
        for n in 0..7 {
            let spread = spot(n as f32 * TAU / 7.0, 0.05 + 0.05 * random(n));
            rope(out, to + spread * 0.4, to + spread - Vec3::Y * (0.14 + 0.1 * random(n + 9)), (0.4, 2.0), HEMP);
        }
    }
    // 매듭에 물린 해진 천 두 자락. 바람기둥 속에서 비스듬히 위로 나부끼고, 끝은 길이가 다른 올로 풀렸다.
    const PARTS: usize = 16;
    for n in 0..8u32 {
        let (strip, thread) = ((n / 4) as f32, (n % 4) as f32 - 1.5);
        let turn = 0.6 + strip * 0.5;
        let (side, across) = (spot(turn, 1.0), spot(turn - FRAC_PI_2, 1.0));
        let long = (1.5 - 0.5 * strip - 0.4 * random(n * 5)) * (1.0 - loose);
        let at = |k: usize| {
            let s = long * k as f32 / PARTS as f32;
            let wave = |fast: f32, seed: f32| (time * fast - s * 6.5 + seed + strip * 2.5).sin() * 0.3 * s;
            // 매듭을 타고 넘은 다음에 바람을 받는다.
            knot + Vec3::Y.cross(side) * (0.3 * strip) + side * (0.25 + 0.3 * s + wave(7.0, 0.0)) + across * (thread * (0.045 + 0.05 * (s - 0.6).max(0.0)) + 0.35 * s + wave(5.0, 1.0)) + Vec3::Y * (0.5 + 0.8 * s + 0.4 * wave(6.0, 2.0))
        };
        for k in 0..PARTS {
            let (from, way) = (at(k), at(k + 1) - at(k));
            let turn = Quat::from_rotation_arc(Vec3::Y, way.normalize_or(Vec3::Y)) * Quat::from_rotation_y(turn);
            let size = Vec3::new(0.01, way.length() * 1.2, 0.05 * (1.0 - 0.5 * k as f32 / PARTS as f32));
            out.push(Instance { form: WHOLE, ..instance(Box, from + way / 2.0, turn, size, (CLOTH * (0.94 + 0.04 * thread)).extend(1.0), PLAIN) });
        }
    }
}

/// 처진 매듭 밑에서 세지는 바람. 가는 자락이 굴뚝에서 매듭까지 감아 오른다.
fn lift(out: &mut Vec<Instance>, foot: Vec3, strength: f32, time: f32) {
    for n in 0..14 {
        let seed = n as f32 * 0.618;
        let rise = (time * (0.9 + (seed * 3.7).fract() * 0.5) + seed).fract();
        let turn = seed * TAU + rise * 3.5;
        let at = foot + spot(turn, 0.5 + 0.9 * (seed * 5.3).fract()) + Vec3::Y * rise * (SLACK + 1.5);
        fx::trail(out, at, Vec3::Y * 2.2 + spot(turn + FRAC_PI_2, 1.0), (0.24, 2.6), (hex(0xbff4ff), 0.8 * strength * (rise * PI).sin()), n * 17);
    }
}

/// 너새의 손에 쥔 얼레와, 거기서 탑의 바퀴로 이어진 줄. 자세를 따르게 몸을 그리는 쪽에서 부른다.
pub fn reel(out: &mut Vec<Instance>, boss: &Boss, hand: Vec3, body: Quat, slack: f32) {
    if boss.hp <= 0.0 {
        return;
    }
    let center = hill::center(boss);
    let post = center + spot(toward(hand - center), RIMMED) + Vec3::Y * WHEEL;
    // 단계마다 감긴 줄이 한 바퀴씩 풀린다. 줄은 맨 위의 바퀴에서 풀려 나간다.
    let turn = body * Quat::from_rotation_z(0.25);
    let at = |n: f32| hand + turn * (spot(n * TAU, 0.17) + Vec3::Y * (n - 4.5) * 0.075);
    let left = STEPS - boss.phase.min(STEPS - 1);
    Rig::new(out, hand, turn).part(Cylinder, [0.0; 3], [0.14, 1.0, 0.14], 0x4a3524);
    (0..left * 8).for_each(|n| rope(out, at(n as f32 / 8.0), at((n + 1) as f32 / 8.0), (1.8, 1.0), HEMP));
    hang(out, at(left as f32), post, 0.25 + 3.0 * slack, 1.8);
}

/// 날면서 던지는 기와가 손을 떠나는 틱에서 지난 틱(0~19)과 그 기와의 크기. 던질 것이 없으면 `None`.
fn dropping(boss: &Boss) -> Option<(u32, f32)> {
    let t = (boss.ticks + 19).checked_sub(CLIMB + 1)?;
    let (row, since) = (t / 20 * 20 % PASS, t % 20);
    // `since`가 19이면 손을 떠난다. 처음 가로지를 때의 넷째가 뭉치다.
    (row < PASS - 45).then_some(((since + 1) % 20, if t < PASS && row == 60 { STACK } else { TILE }))
}

/// 오른손에 쥔 기와나 그물 뭉치. 허리에서 꺼내 던질 때까지 쥐고 있다. 손을 떠난 다음은 `thrown`과 `bundle`이 잇는다.
pub fn held(out: &mut Vec<Instance>, boss: &Boss, hand: Mat4) {
    let first = out.len();
    let (size, grown) = match boss.act {
        BUNDLE => {
            if boss.ticks >= THROW {
                return;
            }
            let grown = (boss.ticks as f32 / 14.0).min(1.0);
            // 접은 그물이 뭉치를 감싸고 밑으로 늘어진다.
            mesh(out, Vec3::Y * 0.1, Vec3::ZERO, |s| (0.1 + 0.5 * (s * PI).sin(), 0.62 - 1.75 * s), grown);
            (STACK, grown)
        }
        act::BOMBER => match dropping(boss) {
            Some((since, size)) if since >= 11 => (size, ((since - 10) as f32 / 4.0).min(1.0)),
            _ => return,
        },
        _ => {
            let (n, since) = (boss.ticks / 22, boss.ticks % 22);
            let count = boss.level * 2 + 1;
            if n >= count || since < 9 {
                return;
            }
            (if n + 1 == count { STACK } else { TILE }, ((since - 8) as f32 / 4.0).min(1.0))
        }
    };
    tiles(out, (size, false), Vec3::ZERO, GRASP * grown, 0.0);
    out[first..].iter_mut().for_each(|i| i.model = hand * i.model);
}

/// 이번 틱에 기와가 너새의 손을 떠난다.
pub fn throws(boss: &Boss) -> bool {
    if boss.act == act::BOMBER {
        return dropping(boss).is_some_and(|d| d.0 == 0);
    }
    boss.ticks % 22 == 0 && (1..=boss.level * 2 + 1).contains(&(boss.ticks / 22))
}

/// 둥글게 엮은 그물. `shape`는 꼭대기(0)에서 가장자리(1)까지의 반지름과 높이이고, 꼭대기가 `lean`만큼 끌려가 기운다.
fn mesh(out: &mut Vec<Instance>, foot: Vec3, lean: Vec3, shape: impl Fn(f32) -> (f32, f32), scale: f32) {
    const RAYS: usize = 12;
    const RINGS: usize = 5;
    let at = |ray: usize, ring: usize| {
        let s = ring as f32 / (RINGS - 1) as f32;
        let (wide, high) = shape(s);
        let turn = (ray as f32 + if ring % 2 == 1 { 0.5 } else { 0.0 }) * TAU / RAYS as f32;
        foot + (spot(turn, wide) + Vec3::Y * high + lean * (1.0 - s).powi(2)) * scale
    };
    for ray in 0..RAYS {
        for ring in 0..RINGS - 1 {
            let odd = ring % 2 == 1;
            for to in [ray + usize::from(odd), if odd { ray } else { ray + RAYS - 1 }] {
                rope(out, at(ray, ring), at(to, ring + 1), (0.42, 4.0), HEMP);
            }
        }
        // 가장자리는 굵은 줄로 돌린다.
        rope(out, at(ray, RINGS - 1), at(ray + 1, RINGS - 1), (0.8, 4.0), HEMP);
    }
}

/// 너새가 던진 그물. 손에서 펴지며 날아가 사람을 덮고, 팽팽한 줄에 끌려오고, 열리면 빈 채로 손에 돌아온다.
pub fn bundle(out: &mut Vec<Instance>, net: &Prop, at: Vec3, (boss, hand): (&Boss, Vec3), stage: &Stage, t: f32) {
    let ticks = net.ticks as f32 + t;
    let ground = at - Vec3::Y * 0.5;
    let near = |x: f32| x.clamp(0.0, 1.0).powi(2) * (3.0 - 2.0 * x.clamp(0.0, 1.0));
    if net.holds.is_none() && net.hp > 0.0 && net.ticks <= BITE {
        fx::mark(out, ground, (rule::NET + 0.5) * 2.0, ticks / BITE as f32);
    }
    let load = ballast(stage, at, boss.pos) + Vec3::Y * STACK;
    let toward = (boss.pos - at).with_y(0.0).normalize_or(Vec3::X);
    let gone = (THROW - AIM) as f32;
    if net.hp <= 0.0 {
        // 빈 그물은 오므라들며 손으로 끌려간다.
        let s = near((FURL as f32 - (net.life as f32 - ticks)) / FURL as f32);
        let foot = ground.lerp(hand, s) + Vec3::Y * (s * PI).sin() * 0.8;
        let wide = rule::NET * (1.0 - 0.75 * s);
        mesh(out, foot, Vec3::ZERO, |r| (0.1 + wide * r, 0.5 * (1.0 - r)), 1.0);
        hang(out, foot + Vec3::Y * 0.5, hand, 0.3 * (1.0 - s), 1.6);
        if net.life - FURL < BITE && s < 1.0 {
            // 내려앉기 전에 걷힌 그물은 매단 뭉치까지 끌고 돌아간다.
            tiles(out, (STACK, false), foot - Vec3::Y * 0.2, GRASP * (1.0 - s * s), 0.0);
        }
        return;
    }
    if ticks < gone {
        return;
    }
    if net.holds.is_none() {
        let s = ((ticks - gone) / (BITE as f32 - gone)).min(1.0);
        // 뭉치가 앞장서고 그물은 뒤에서 펴지다가 사람의 머리 위로 내려앉는다.
        let high = Vec3::Y * (s * PI).sin() * 2.4;
        let open = near((s - 0.25) / 0.65);
        let flat = near((ticks - BITE as f32) / 7.0);
        let foot = hand.lerp(ground, s) + high + Vec3::Y * 1.3 * near(s * 2.0) * (1.0 - near((s - 0.7) / 0.3));
        let (wide, tall) = (0.3 + (rule::NET - 0.3) * open, 0.5 + 1.5 * open * (1.0 - flat));
        mesh(out, foot, Vec3::ZERO, |r| (0.08 + wide * r.sqrt() * r.sqrt(), 0.05 + tall * (1.0 - r * r) * (1.0 - 0.85 * flat)), 1.0);
        let weight = hand.lerp(load, s) + high;
        // 지붕에 닿으면 `Bale`이 이어받는다.
        if net.ticks <= BITE {
            tiles(out, (STACK, false), weight, GRASP + (1.0 - GRASP) * s, 0.0);
            hang(out, foot + (load - at).with_y(0.0).normalize_or(Vec3::X) * wide + Vec3::Y * 0.05, weight, 0.1, 0.9);
        }
        hang(out, foot + Vec3::Y * tall, hand, 0.9 * (s * PI).sin().max(0.35), 1.8);
        return;
    }
    // 걸린 사람 위로 자루처럼 오므라든다. 몸부림치면 들썩인다.
    let shake = net.down as f32 / 8.0 * (ticks * 2.4).sin();
    let grip = near((ticks - BITE as f32) / 10.0);
    let lean = toward * (0.45 * grip + 0.12 * shake) + Vec3::Y * 0.08 * shake;
    let belly = 0.72 + 0.08 * shake;
    mesh(out, ground, lean, |r| (0.06 + belly * (r * PI * 0.62).sin() * (1.0 + 0.35 * (1.0 - grip) * r), 2.15 * (1.0 - r).powf(0.8) + 0.05), 1.0);
    let top = ground + lean + Vec3::Y * 2.2;
    for n in 0..4 {
        // 목을 조인 줄 몇 바퀴.
        let ring = |k: f32| top - Vec3::Y * (0.1 + 0.05 * n as f32) + spot(k * TAU / 6.0, 0.13);
        (0..6).for_each(|k| rope(out, ring(k as f32), ring(k as f32 + 1.0), (1.4, 1.0), HEMP));
    }
    hang(out, top, hand, 0.06 + 0.5 * (1.0 - grip), 1.8);
}

/// 바람에 실어 던진 낱장. 돌며 날고 뒤에 바람 자락이 남는다. 맞는 크기를 다 덮는다.
pub fn slate(out: &mut Vec<Instance>, at: Vec3, vel: Vec3, seed: u32, time: f32) {
    let turn = Quat::from_rotation_arc(Vec3::X, vel.normalize_or(Vec3::X)) * Quat::from_rotation_x(0.5 + random(seed)) * Quat::from_rotation_y(time * 16.0);
    let mut rig = Rig { material: STONE, ..Rig::new(out, at, turn) };
    rig.turned(Box, Vec3::ZERO, Quat::IDENTITY, Vec3::new(1.02, 0.09, 0.9), hex(SLATE[seed as usize % 3]));
    rig.turned(Box, Vec3::new(0.12, 0.09, 0.0), Quat::from_rotation_y(0.4), Vec3::new(0.7, 0.07, 0.6), hex(SLATE[(seed as usize + 1) % 3]));
    for n in 0..3 {
        let side = spot(n as f32 * TAU / 3.0 + time * 6.0, 0.35);
        fx::trail(out, at + side.with_y(side.x * 0.8), vel, (0.26, 2.6), (hex(0xdff6ff), 0.8), seed + n * 31);
    }
}

/// 막 던진 기와를 너새의 `hand`에서 떨어질 자리의 하늘까지 솟게 옮긴다. `parts`는 하늘에 그린 모습이다. 겹친 동작으로 던진 것은 하늘에서 생긴다.
pub fn thrown(parts: &mut [Instance], hand: Vec3, (rock, sky): (&Hazard, Vec3), t: f32) {
    // 규칙은 던진 틱에 벌써 1까지 센다.
    let s = ((rock.ticks as f32 + t - 1.0) / SOAR as f32).min(1.0);
    // 높이 날면서 던진 것은 솟지 않고 손에서 자리까지 곧장 떨어진다.
    let part = rock.sunk(t);
    let at = if hand.y > rock.pos.y + 5.0 { hand.lerp(rock.pos, part).with_y(hand.y + (rock.pos.y + 0.5 - hand.y) * part * part) } else { hand.lerp(sky, s) };
    let away = Mat4::from_translation(at) * Mat4::from_scale(Vec3::splat(GRASP + (1.0 - GRASP) * s)) * Mat4::from_translation(-sky);
    parts.iter_mut().for_each(|i| i.model = away * i.model);
}

/// 탑을 두른 그물. 성기게 엮고 고리 사이마다 처진다.
fn web(out: &mut Vec<Instance>, center: Vec3, y: f32, time: f32) {
    const RAYS: usize = 48;
    const RINGS: usize = 7;
    let at = |ray: usize, ring: usize| {
        let s = ring as f32 / (RINGS - 1) as f32;
        let turn = (ray as f32 + if ring % 2 == 1 { 0.5 } else { 0.0 }) * TAU / RAYS as f32;
        let dip = 1.1 * 4.0 * s * (1.0 - s) + 0.08 * (time * 1.3 + turn * 3.0).sin();
        center + spot(turn, NET[0] + (NET[1] - NET[0]) * s) + Vec3::Y * (y - dip)
    };
    for ray in 0..RAYS {
        for ring in 0..RINGS - 1 {
            // 엇갈리게 이어 마름모꼴의 코를 만든다.
            let odd = ring % 2 == 1;
            let next = [ray + usize::from(odd), if odd { ray } else { ray + RAYS - 1 }];
            for to in next {
                rope(out, at(ray, ring), at(to, ring + 1), (1.1, 4.0), HEMP * 0.8);
            }
        }
        for ring in [0, RINGS - 1] {
            rope(out, at(ray, ring), at(ray + 1, ring), (1.8, 4.0), HEMP);
        }
    }
}

/// 던진 기와와 거기서 남은 더미. `turning`이면 날면서 돈다. 너새의 것이 아니면 `false`.
pub(super) fn tiles(out: &mut Vec<Instance>, (big, turning): (f32, bool), at: Vec3, grown: f32, time: f32) -> bool {
    let first = out.len();
    let turn = if turning { Quat::from_rotation_y(time * 5.0) * Quat::from_rotation_x(time * 9.0) } else { Quat::from_rotation_y((at.x * 3.0).floor()) };
    let mut rig = Rig { material: STONE, ..Rig::new(out, at, turn) };
    if big == TILE {
        // 낱장 셋이 겹쳐 떨어진다.
        for n in 0..3 {
            rig.turned(Box, Vec3::new(0.1 * n as f32, 0.13 * n as f32 - 0.13, 0.0), Quat::from_rotation_y(n as f32 * 0.5), Vec3::new(1.15, 0.08, 0.85) * grown, hex(SLATE[n]));
        }
        return true;
    }
    if big != HEAP && big != STACK {
        return false;
    }
    // 새끼줄로 묶은 기와 더미. 아래가 넓다.
    for n in 0..10u32 {
        let luck = |k: u32| random(n * 13 + k) - 0.5;
        let y = -big + 0.1 + n as f32 * 0.17;
        let wide = 1.5 - 0.045 * n as f32;
        rig.turned(Box, Vec3::new(luck(0) * 0.1, y, luck(1) * 0.1) * grown, Quat::from_rotation_y(luck(2) * 0.24), Vec3::new(wide, 0.13, wide * 0.8) * grown, hex(SLATE[n as usize % 3]));
    }
    // 가는 새끼줄 두 줄씩이 앞뒤와 양옆에서 더미를 감아 바닥으로 돈다.
    for (side, across, wide) in [(Vec3::X, Vec3::Z, 1.0), (Vec3::Z, Vec3::X, 0.82)] {
        for off in [-0.06, 0.06] {
            let path = [(-0.78, -0.93), (-0.58, 0.75), (0.58, 0.75), (0.78, -0.93), (-0.78, -0.93)].map(|(x, y)| at + turn * (side * x * wide + across * off + Vec3::Y * y) * grown);
            path.windows(2).for_each(|p| rope(out, p[0], p[1], (0.75 * grown, 4.0), HEMP));
        }
    }
    // 기와와 줄은 눈앞에서 함께 비운다. 기와만 점점이 비우면 줄로 된 문틀이 남는다.
    out[first..].iter_mut().for_each(|i| i.form = WHOLE);
    true
}
