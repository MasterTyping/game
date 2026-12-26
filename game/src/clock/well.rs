//! 저울 우물의 그림. 자리는 모두 `sim::clock::well`의 수에서 잰다.

use glam::{Quat, Vec3};
use sim::World;
use sim::clock::arbor::COCKED;
use sim::clock::well::{HOOP, LEAD, MIDDLE, NICHE, PANS, PLUG, PLUG_AT, REST, SAWS, TOP, TRAVEL, rider};
use sim::clock::{SHAFT, SPANS};
use std::f32::consts::{FRAC_PI_2, PI};

use super::wind::{cinder, flow, key as wound, lamp, laid, sand, strip};
use super::{THEME, at, gear};
use crate::fx;
use crate::hud::COLORS;
use crate::models::{Rig, hex, instance, random};
use crate::render::{BRICK, GLOW, Instance, PLAIN};
use crate::shapes::Shape::*;

const SAND: u32 = 0xc9a468;
/// 사슬이 감기는 두 바퀴의 축과 반지름.
const AXLE: f32 = 56.4;
const WHEEL: f32 = 1.9;
/// 접시의 윗면에서 줄이 모이는 멍에까지.
const YOKE: f32 = 3.9;

/// 방의 가운데를 축으로 동쪽에 되풀이하는 것의 회전.
fn sides() -> [(f32, Quat); 2] {
    [(-1.0, Quat::IDENTITY), (1.0, Quat::from_rotation_y(PI))]
}

pub fn decor(out: &mut Vec<Instance>) {
    let mut rig = Rig { material: BRICK, ..Rig::new(out, at(SHAFT, [MIDDLE, 0.0, 0.0]), Quat::IDENTITY) };
    let (up, stone) = (Vec3::Y * 30.0, hex(THEME.trim) * 1.25);
    for (side, turn) in sides() {
        rig.turned(WellSide, up, turn, Vec3::ONE, stone);
        rig.turned(if side < 0.0 { WellPorch } else { WellFoot }, Vec3::ZERO, turn, Vec3::ONE, stone);
        rig.turned(WellShelf, Vec3::new(side * 18.5, TOP + 0.02, 0.0), turn, Vec3::new(13.0 / 14.0, 1.0, 1.0), stone);
    }
    for (side, turn) in sides() {
        rig.turned(WellShelf, Vec3::new(side * 15.5, NICHE + 0.02, 0.0), turn, Vec3::ONE, stone);
    }
    rig.material = PLAIN;
    rig.turned(WellBack, up - Vec3::Z * 4.96, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    rig.turned(SandDune, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    // 접시가 오르내리는 길을 벽의 레일이 처음부터 끝까지 보여 준다.
    for x in PANS {
        for n in 0..13 {
            rig.turned(ScaleRail, Vec3::new(x - MIDDLE, 0.4 + n as f32 * 4.0, -4.86), Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
        }
    }
    // 목으로 새어 우물 밑에 쌓인 모래
    for (x, z, wide, tall) in [(0.0, -1.2, 1.9, 0.5), (0.4, -4.0, 7.5, 1.5), (-9.0, -4.2, 5.0, 0.9), (-19.0, 4.2, 3.4, 0.5)] {
        rig.turned(SandHeap, Vec3::new(x, 0.0, z), Quat::from_rotation_y(x), Vec3::new(wide, tall, if z < -3.0 { 1.9 } else { 1.5 }), Vec3::ONE);
    }
    rig.turned(SandHeap, Vec3::new(-13.0, NICHE, -3.9), Quat::IDENTITY, Vec3::new(4.0, 0.9, 2.0), Vec3::ONE);
    // 톱날이 오가는 홈
    for (pan, y, side, _) in SAWS {
        rig.turned(StripIron, Vec3::new(PANS[pan] - MIDDLE + side * 2.25, y, -4.86), Quat::IDENTITY, Vec3::new(1.5, 3.4, 6.0), Vec3::ONE);
    }
    rig.material = GLOW;
    for (shape, dim) in [(GlassBowl, 0.15), (GlassNeck, 0.10), (GlassCrown, 0.17)] {
        rig.turned(shape, up - Vec3::Z * 4.98, Quat::IDENTITY, Vec3::ONE, hex(0x6f92d0) * dim);
    }
}

/// 사슬이 간 만큼 도는 벽의 톱니: x, y, z, 지름, 빛깔, 도는 쪽과 빠르기.
const TRAIN: [([f32; 3], f32, usize, f32); 12] = [
    ([22.8, 10.2, -4.4], 6.0, 1, 0.16),
    ([22.6, 5.2, -4.3], 3.8, 0, -0.26),
    ([44.5, 9.6, -4.4], 9.0, 0, -0.11),
    ([50.6, 5.6, -4.3], 5.6, 2, 0.18),
    ([19.0, 26.6, -4.0], 5.0, 0, 0.21),
    ([41.2, 28.4, -4.0], 5.6, 1, -0.19),
    ([44.8, 24.4, -4.2], 4.0, 2, 0.26),
    ([15.4, 41.0, -4.4], 8.0, 0, -0.13),
    ([21.0, 45.6, -4.3], 5.0, 2, 0.20),
    ([44.6, 42.0, -4.4], 9.4, 1, 0.11),
    ([38.6, 46.6, -4.3], 5.2, 0, -0.20),
    ([30.0, 53.4, -4.4], 6.4, 0, 0.16),
];

pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let Some(floor) = &world.level.floor else { return };
    let west = SPANS[SHAFT][0];
    let well = &floor.clock.well;
    let highs = well.pans.map(|n| (floor.sets[n].was + (floor.sets[n].value - floor.sets[n].was) * t) * TRAVEL);
    let mut rig = Rig::new(out, Vec3::X * west, Quat::IDENTITY);
    for ([x, y, z], wide, metal, speed) in TRAIN {
        gear(&mut rig, Vec3::new(x, y, z), Quat::from_rotation_z((highs[0] + highs[1]) * speed * 1.6), wide, metal);
    }
    let keys = well.arbor.keys;
    let solo = world.solo();
    let pans = world.pans();
    // 멈춤쇠에 걸린 접시. 둘이면 그 위의 태엽이 돌 차례이고, 혼자면 다른 접시로 건너뛸 차례다.
    let caught = |n: usize| pans[n] > pans[1 - n] + LEAD - 0.05;
    // 접시는 탈 사람의 빛깔이고, 그 위의 열쇠는 그 사람의 태엽이다. 돌리면 짝의 접시가 오른다.
    let key = |n: usize| Vec3::new(PANS[n], REST + highs[n] + YOKE + 0.75, 0.55);
    for (n, x) in PANS.into_iter().enumerate() {
        let i = rider(world, n);
        let own = hex(COLORS[i]);
        let calls = caught(if solo { 1 - n } else { n });
        let top = Vec3::new(x, REST + highs[n], 0.0);
        rig.turned(ScalePan, top + Vec3::Y * 0.02, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
        // 접시에서 축까지의 사슬. 마지막 토막은 바퀴 뒤에서 끊는다.
        let foot = top.y + YOKE;
        for k in 0..((AXLE - foot) / 2.0).ceil().max(0.0) as u32 {
            let y = foot + k as f32 * 2.0;
            rig.turned(ScaleChain, top.with_y(y), Quat::IDENTITY, Vec3::new(1.0, ((AXLE - y) / 2.0).min(1.0), 1.0), Vec3::ONE);
        }
        let way = if n == 0 { 1.0 } else { -1.0 };
        let turn = Quat::from_rotation_z(highs[n] / WHEEL * way);
        gear(&mut rig, Vec3::new(x, AXLE, -0.7), turn, WHEEL * 2.4, 0);
        gear(&mut rig, Vec3::new(x, AXLE, 0.7), turn, WHEEL * 2.4, 0);
        // 쥐고 있는 동안 환해지고, 짝의 접시가 오르는 만큼 돈다.
        let held = if solo { keys != [false; 2] && world.aboard(n, i) } else { keys[i] };
        let lit = if held { 1.0 } else if calls { 0.75 + 0.25 * (time * 8.0).sin() } else { 0.35 + 0.1 * (time * 3.0).sin() };
        wound(rig.out, (Vec3::X * west + key(n) - Vec3::Z * 0.45, Quat::IDENTITY, 0.87), i, [held, calls], (highs[if solo { n } else { 1 - n }] * 1.4 * way, time));
        let spot = Vec3::X * west + top;
        fx::floor(rig.out, spot + Vec3::Y * 0.10, 4.2, (own, 0.9 * lit), (3, 0.0));
        // 접시의 앞 가장자리에도 같은 빛깔의 띠를 둘러 옆에서도 누구의 것인지 보인다.
        strip(rig.out, spot + Vec3::new(0.0, -0.18, 3.0), Quat::IDENTITY, [4.6, 0.24], own, lit.max(0.5));
        // 홈을 오가는 톱니. 솟는 동안에는 아직 맞지 않는다.
        let cog = &well.cogs[n];
        rig.turned(StripIron, top + Vec3::Y * 0.02, laid(false), Vec3::new(2.4, 3.4, 0.2), Vec3::ONE);
        if cog.up > 0.0 {
            let run = cog.x(if cog.up == 1.0 { t - 1.0 } else { 0.0 });
            let at = top + Vec3::new(run, 0.1 - 1.1 * (1.0 - cog.up), 0.0);
            rig.turned(SawIron, at, Quat::from_rotation_z(-run / HOOP), Vec3::new(HOOP, HOOP, 1.0), Vec3::ONE);
            fx::sprite(rig.out, Vec3::X * west + at + Vec3::Z * 0.5, 1.7, (hex(fx::DANGER), 0.45 * cog.up), (0, 0.0, 0.0));
        }
    }
    // 돌리는 열쇠에서 오르는 접시로 빛이 건너가, 누구의 태엽이 누구를 올리는지 보인다.
    // 혼자 멈춤쇠에 걸리면 건너뛸 접시로 흐른다.
    let hop = (0..2).find(|&n| solo && caught(1 - n) && world.aboard(1 - n, rider(world, n)));
    if let Some(n) = well.hauls.or(hop) {
        let (i, from) = (if solo { rider(world, n) } else { rider(world, 1 - n) }, if solo && hop.is_none() { n } else { 1 - n });
        let to = Vec3::new(PANS[n], REST + highs[n] + if hop.is_some() { 0.6 } else { -0.7 }, 1.4);
        flow(rig.out, Vec3::X * west + key(from) + Vec3::Z * 0.6, Vec3::X * west + to, i, time);
        // 끌려 오르는 접시의 네 귀에서도 불씨가 진다.
        for k in 0..if hop.is_none() { 6 } else { 0 } {
            let p = (time * 0.9 + k as f32 / 6.0).fract();
            cinder(rig.out, Vec3::X * west + Vec3::new(PANS[n] - 2.2 + k as f32 * 0.88, to.y - p * 1.6, 2.9), 0.5, hex(COLORS[i]), 1.0 - p);
        }
    }
    rig.turned(SwingAxle, Vec3::new(MIDDLE, AXLE, 0.0), Quat::from_rotation_y(FRAC_PI_2), Vec3::new(0.45, 0.45, 12.0), Vec3::ONE);

    let on = world.level.group_on(PLUG, world.tick);
    for g in world.level.gates.iter().filter(|g| g.group == PLUG) {
        let b = &world.level.blocks[g.block];
        // 다 물러난 짝은 유리의 어깨 뒤에 들어간다.
        let turn = Quat::from_rotation_y(if b.center.x > west + MIDDLE { PI } else { 0.0 });
        rig.turned(SandPlug, b.center + Vec3::Y * 0.3 - Vec3::X * west, turn, Vec3::ONE, Vec3::ONE);
    }
    if !on {
        // 막힌 목에 고인 모래와, 틈으로 새는 가는 줄기
        for (x, z, wide, tall) in [(MIDDLE, -1.0, 4.4, 1.1), (24.4, 2.4, 4.0, 0.9), (36.0, -2.6, 4.4, 1.3), (MIDDLE, 3.4, 3.0, 0.7)] {
            rig.turned(SandHeap, Vec3::new(x, PLUG_AT + 0.3, z), Quat::from_rotation_y(x), Vec3::new(wide, tall, wide * 0.7), Vec3::ONE);
        }
        sand(&mut rig, Vec3::new(MIDDLE, 0.3, -1.2), PLUG_AT - 0.6, 0.18, time);
        sand(&mut rig, Vec3::new(MIDDLE, 1.2, -4.0), PLUG_AT - 1.5, 0.34, time);
    } else {
        sand(&mut rig, Vec3::new(MIDDLE, 1.2, -4.2), 26.8, 0.5, time);
    }
    let since = world.tick.saturating_sub(well.struck) as f32 + t;
    let drawn = well.arbor.taut as f32 / COCKED as f32;
    // 지금 칠 망치만 당겨진다. 목의 것은 빗장을, 꼭대기의 것은 종을 친다.
    for (first, pivot, size) in [(true, Vec3::new(MIDDLE - 1.0, PLUG_AT + 6.3, -3.9), 0.95), (false, Vec3::new(23.7, 57.6, -3.2), 0.8)] {
        let mine = first != on;
        let back = if !mine { 0.0 } else if drawn > 0.0 { drawn * 1.25 } else if well.struck > 0 && since < 30.0 { 1.25 * (1.0 - since / 5.0).max(0.0) - 0.12 * (since * 0.6).sin().max(0.0) * (1.0 - since / 30.0) } else { 0.0 };
        // 꼭대기의 것은 안내판을 가리지 않게 종의 동쪽에서 친다.
        let turn = Quat::from_rotation_y(if first { 0.0 } else { PI }) * Quat::from_rotation_z(-back);
        rig.turned(WellHammer, pivot, turn, Vec3::splat(size), Vec3::ONE);
        // 두 사람의 등. 때릴 자리 바로 곁에 있어 접시에서도 보인다. 둘 다 켜져 있는 동안 망치가 당겨진다.
        let lamps = if first { Vec3::new(MIDDLE, PLUG_AT - 1.0, 0.6) } else { Vec3::new(21.2, TOP + 3.0, -2.6) };
        for n in (0..2).filter(|_| mine) {
            // 목의 것은 저마다 탄 접시 쪽에 있다.
            let left = if first && !solo { rider(world, 0) == n } else { n == 0 };
            let spot = lamps + Vec3::X * if left { -0.75 } else { 0.75 };
            lamp(rig.out, Vec3::X * west + spot, 0.8, hex(COLORS[n]), if keys[n] { 1.0 } else { 0.5 }, time);
        }
        if mine && drawn > 0.0 {
            let head = Vec3::X * west + pivot + turn * Vec3::NEG_Y * 5.9 * size;
            fx::sprite(rig.out, head + Vec3::Z * 0.9, 2.4 + 2.2 * drawn, (hex(0xffd68a), 0.8 * drawn), (0, 0.0, 0.0));
        }
    }
    // 어두운 유리 앞의 사람 뒤에 저마다의 빛깔을 옅게 깐다. 가까이서 말하는 장면에서는 얼굴을 덮으므로 끈다.
    for (n, p) in world.players.iter().enumerate().filter_map(|(n, p)| Some((n, p.as_ref()?))).filter(|(_, p)| !world.paused() && (west..SPANS[SHAFT][1]).contains(&p.pos.x)) {
        fx::sprite(rig.out, p.prev_pos.lerp(p.pos, t) - Vec3::Z * 0.6, 3.4, (hex(COLORS[n]), 0.85), (0, 0.0, 0.0));
    }
    // 목의 빗장
    if !on {
        rig.turned(IronCrate, Vec3::new(MIDDLE, PLUG_AT + 0.75, -3.9), Quat::IDENTITY, Vec3::new(0.7, 0.85, 0.7), Vec3::ONE);
    }
    // 꼭대기의 종. 울린 뒤에는 잦아들며 흔들린다.
    let rung = if on && world.level.group_on(sim::clock::well::CHIME, world.tick) { (-since / 70.0).exp() * (since * 0.12).sin() * 0.5 } else { 0.0 };
    let (bell, turn) = (Vec3::new(21.2, 55.6, -3.2), Quat::from_rotation_z(rung));
    rig.turned(GreatBell, bell, turn, Vec3::new(1.25, 1.5, 1.25), Vec3::ONE);
}

pub fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    let ring = |out: &mut Vec<Instance>, wide, color, long: f32| {
        if age < long {
            fx::ring(out, at, wide, color, Some(age / long));
        }
    };
    match n {
        0 if age < 18.0 => fx::sparks(out, at + Vec3::new(0.0, 0.2, 3.0), age, (3, 2.0), seed),
        1 => ring(out, 5.0, 0xffd68a, 20.0),
        2 => {
            ring(out, 4.0, 0xfff0c8, 24.0);
            fx::sparks(out, at + Vec3::Y * 0.2, age, (10, 5.0), seed);
        }
        3 if age < 40.0 => fx::sparks(out, at, age, (6, 4.0), seed),
        4 => {
            ring(out, 12.0, 0xffe2a0, 30.0);
            fx::sparks(out, at, age, (16, 7.0), seed);
            // 쏟아지는 모래 줄기. 머리가 먼저 떨어지고 꼬리가 뒤따르며 가루를 날린다.
            for i in 0..15 {
                let pick = |n: u32| random(seed.wrapping_mul(31).wrapping_add(i * 7 + n));
                let fell = |late: f32| -14.0 * ((age - pick(0) * 10.0 - late).max(0.0) / 34.0).powi(2);
                let (head, tail) = (fell(0.0).max(-22.0), fell(12.0).max(-22.0));
                if tail - head > 0.1 && age < 52.0 {
                    let (wide, drop) = (0.12 + 0.3 * pick(1), Vec3::new((i as f32 - 7.0) * 0.6, head.midpoint(tail) - 0.4, (pick(2) - 0.5) * 7.0));
                    let long = tail - head;
                    out.push(instance(SandVeil, at + drop - Vec3::Y * long / 2.0, Quat::from_rotation_y(i as f32), Vec3::new(wide * 2.0, long, wide * 2.0), Vec3::ONE.extend(1.0), PLAIN));
                    for k in 0..3 {
                        fx::puff(out, at + drop + Vec3::new(pick(k + 3) - 0.5, (k as f32 - 1.0) * long / 2.5, 0.3), 1.0 + 1.2 * pick(k + 4), hex(SAND) * 0.8, (i * 3 + k, (age / 52.0).max(0.25)));
                    }
                }
            }
        }
        5 => {
            ring(out, 9.0, 0xffe9a8, 40.0);
            if age > 14.0 && age < 54.0 {
                fx::ring(out, at, 14.0, 0xffd68a, Some((age - 14.0) / 40.0));
            }
        }
        // 제 태엽으로 저를 올리려 하거나 두 사람이 탄 접시는 버틴다. 위험의 빛깔로 내리라고 알린다.
        6 => {
            ring(out, 5.4, fx::DANGER, 28.0);
            if age < 40.0 {
                fx::sparks(out, at + Vec3::Y * 3.6, age, (4, 2.0), seed);
            }
        }
        _ => {}
    }
}
