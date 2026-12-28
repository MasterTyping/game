//! 종탑과 지붕의 그림: 축에 걸려 흔들리는 종과 그 발판, 떨어져 구르는 큰 종, 납과 기와를 입힌 성의 지붕. 자리는 모두 `sim::clock::belfry`의 수에서 잰다.

use glam::{Quat, Vec3};
use sim::World;
use sim::clock::belfry::{ARCH, ARM, BEHINDS, BELLS, BRIDGE, DECK, DRAWN, FOOT, GREAT, Great, HINGE, LIFT, ROLL, ROUND, SAWS, SILLS, SNAP, SPINE, TOP, WEDGE, YARD, center, deck, lean, lowest, pivot, ready, roof};
use sim::clock::{BELFRY, SLOPES, TOLL};
use sim::level::Level;
use sim::rpg::Event;
use std::f32::consts::{FRAC_PI_2, PI};

use super::wind::{GOLD, cinder, flow, key, lamp, strip};
use super::{THEME, at, lone};
use crate::fx;
use crate::hud::COLORS;
use crate::models::{Rig, hex, instance, random};
use crate::render::{Instance, PLAIN, STONE, WOOD};
use crate::shapes::Shape::{self, *};

/// 흔들리는 종과 그 팔이 도는 면. 발판의 뒤다.
const HUNG: f32 = -5.7;
const LEVER: f32 = -4.05;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    at(BELFRY, [x, y, z])
}

pub fn decor(out: &mut Vec<Instance>, level: &Level) {
    let mut rig = Rig::new(out, Vec3::ZERO, Quat::IDENTITY);
    // 비탈마다 단면이 다르다: 패인 납 홈, 용마루의 돌길, 등이 가르는 두 홈, 넓은 골.
    let lay = |rig: &mut Rig, shape: Shape, from: (f32, f32), to: (f32, f32), edge: f32| {
        let (a, b) = (v(from.0, from.1, 0.0), v(to.0, to.1, 0.0));
        let (turn, count) = (Quat::from_rotation_arc(Vec3::X, (b - a).normalize()), (a.distance(b) / 4.0).round().max(1.0));
        let long = a.distance(b) / count;
        for k in 0..count as u32 {
            // 이웃한 토막은 앞뒤를 바꿔 같은 무늬가 이어지지 않는다.
            let flip = if k % 2 == 0 { Quat::IDENTITY } else { Quat::from_rotation_y(PI) };
            let mid = a.lerp(b, (k as f32 + 0.5) / count);
            rig.turned(shape, mid, turn * flip, Vec3::new(long / 4.0, 1.0, 1.0), Vec3::ONE);
            for side in [-1.0, 1.0] {
                let face = turn * Quat::from_rotation_y(if side < 0.0 { 0.0 } else { PI });
                rig.turned(RoofParapet, mid + turn * Vec3::new(0.0, edge, side * 9.0), face, Vec3::new(long / 4.0, 1.0, 1.0), Vec3::ONE);
            }
        }
        // 지붕을 받친 몸. 옆에서 보아도 종이처럼 얇지 않다.
        rig.material = STONE;
        rig.turned(Box, a.midpoint(b) - turn * Vec3::Y * 8.2, turn, Vec3::new(a.distance(b), 11.0, 17.0), hex(THEME.wall.1) * 0.55);
        rig.material = PLAIN;
    };
    for (n, [a, b, c]) in SLOPES.into_iter().enumerate() {
        let (shape, edge) = [(RoofGutter, 2.8), (RoofRidge, -2.6), (RoofBroad, 0.0), (RoofBroad, 0.0)][n];
        lay(&mut rig, shape, a, b, edge);
        if b.0 < c.0 {
            lay(&mut rig, RoofBroad, b, c, 0.0);
            rig.turned(RoofEnd, v(c.0 - 1.0, c.1 - 0.25, 0.0), Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
        }
        if n > 0 {
            rig.turned(RoofEnd, v(a.0 + 1.0, a.1 + edge - 0.25, 0.0), Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
            if edge < 0.0 {
                rig.turned(RoofEnd, v(a.0 + 1.0, a.1 - 0.25, 0.0), Quat::IDENTITY, Vec3::new(1.0, 1.0, 0.4), Vec3::ONE);
            }
        }
    }
    let pitch = |from: f32, to: f32| Quat::from_rotation_arc(Vec3::X, (v(to, roof(to), 0.0) - v(from, roof(from), 0.0)).normalize());
    let [from, to] = SPINE.0;
    let along = pitch(from, to);
    let count = 9;
    for k in 0..count {
        let x = from + (to - from) * (k as f32 + 0.5) / count as f32;
        let long = v(from, roof(from), 0.0).distance(v(to, roof(to), 0.0)) / count as f32;
        rig.turned(RoofSpine, v(x, roof(x), 0.0), along, Vec3::new(long / 4.0, 1.0, 1.0), Vec3::ONE);
    }
    for x in SILLS {
        rig.turned(RoofSill, v(x, roof(x) + 0.2, 0.0), pitch(x - 1.0, x + 1.0), Vec3::ONE, Vec3::ONE);
    }
    rig.turned(RoofArch, v(ARCH.0, 0.0, 0.0), Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    // 나란히 내려가는 이웃 지붕들. 성의 지붕 위를 달린다는 것을 알린다.
    let fall = pitch(YARD[1], 262.0);
    for side in [-1.0, 1.0] {
        for k in 0..18 {
            let x = 52.0 + k as f32 * 11.7;
            let seed = k + if side < 0.0 { 0 } else { 40 };
            let y = TOP * (1.0 - (x - YARD[1]) / 218.0) - 9.0 - 5.0 * random(seed / 3);
            rig.turned(RoofRidge, v(x, y, side * (33.0 + 6.0 * random(seed / 3 + 9))), fall, Vec3::splat(3.0), Vec3::splat(0.38));
        }
    }
    // 큰 종의 들보는 북쪽 벽머리의 두 기둥에서 탑 위로 뻗어 나온다.
    rig.material = STONE;
    for x in [-2.6, 2.6] {
        rig.turned(Box, v(GREAT.x + x, 59.0, -9.4), Quat::IDENTITY, Vec3::new(1.9, 12.0, 2.4), hex(THEME.trim) * 0.8);
        rig.turned(Box, v(GREAT.x + x, 65.2, -9.4), Quat::IDENTITY, Vec3::new(2.4, 0.6, 2.9), hex(THEME.trim));
    }
    rig.material = PLAIN;
    rig.turned(PealFrame, v(GREAT.x, GREAT.y + 7.1, GREAT.z - 1.6), Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    // 흔들리는 종의 축을 문 받침과, 톱날이 드나드는 쇠 길
    for k in 0..BELLS {
        let axle = pivot(k);
        rig.material = WOOD;
        rig.turned(Box, axle.with_z((HUNG - 2.2 - 8.0) / 2.0) + Vec3::Y * 0.1, Quat::IDENTITY, Vec3::new(1.0, 1.1, 8.0 + HUNG + 2.3), hex(0x4a3828));
        rig.material = PLAIN;
        rig.turned(SwingAxle, axle.with_z((LEVER - 8.0) / 2.0), Quat::IDENTITY, Vec3::new(0.4, 0.4, -LEVER / 2.0 + 0.3), Vec3::ONE);
    }
    for b in level.floor.as_ref().expect("성의 층이다").blades.iter().filter(|b| b.from.y > 5.0 && b.from.x < v(YARD[0], 0.0, 0.0).x && b.from.x > v(0.0, 0.0, 0.0).x).take(SAWS.len()) {
        let far = b.from.x + (b.from.x - b.to.x).signum() * 1.2;
        let (a, z) = (b.from.with_x(far), LEVER + 0.75);
        rig.turned(StripIron, a.midpoint(b.to).with_z(z), Quat::IDENTITY, Vec3::new(((a.x - b.to.x).abs() + 0.8) / 2.0, 2.0, 2.0), Vec3::ONE);
        for x in [a.x, b.to.x] {
            rig.turned(StripIron, Vec3::new(x - 0.12, a.y, (z - 8.0) / 2.0), Quat::from_rotation_y(FRAC_PI_2), Vec3::new((z + 8.0) / 2.0, 1.5, 4.8), Vec3::ONE);
        }
    }
}

pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let Some(floor) = &world.level.floor else { return };
    let peal = &floor.clock.peal;
    let slide = |n: usize| { let set = &floor.sets[n]; set.was + (set.value - set.was) * t };
    let (here, tolled) = (world.room() == Some(BELFRY), world.level.group_on(TOLL, world.tick));
    let swing = slide(peal.sets[0]);
    let all = here && ready(world);
    let mut rig = Rig::new(out, Vec3::ZERO, Quat::IDENTITY);

    // 가장 낮은 사람이 탄 종과, 그가 갈아탈 종
    let climbs = lowest(world).filter(|_| here);
    let on = climbs.and_then(|c| c.1);
    let east = on.is_some_and(|k| k % 2 == 0);
    let goal = if east { 1.0 } else { 0.0 };
    let meets = (swing - goal).abs() < 0.03;
    let next = climbs.map(|c| c.1.map_or(((c.0 - FOOT) / LIFT).round().max(0.0) as usize, |k| k + 1));
    for k in 0..BELLS {
        let (own, turn, foot) = (hex(COLORS[k % 2]), lean(k, swing), deck(k, swing));
        let lit = Quat::from_rotation_z(turn);
        rig.turned(PealBell, pivot(k).with_z(HUNG), lit, Vec3::ONE, Vec3::ONE);
        rig.turned(PealArm, pivot(k).with_z(LEVER), lit, Vec3::new(1.0, ARM / 5.5, 1.0), Vec3::ONE);
        rig.turned(DialCradle, foot, Quat::IDENTITY, Vec3::new(DECK[0] / 2.2, 1.0, DECK[1] / 1.3), Vec3::ONE);
        // 발판의 앞줄이 누구의 태엽으로 오르는지 알리고, 갈아탈 때가 되면 금빛으로 바뀐다.
        let calls = Some(k) == next && here;
        let (edge, heat) = if calls && meets { (hex(GOLD), 1.0) } else { (own, if Some(k) == on || calls { 0.99 } else { 0.6 }) };
        strip(rig.out, foot + Vec3::new(0.0, -0.06, DECK[1] + 0.01), Quat::IDENTITY, [DECK[0] * 2.0, 0.24], edge, heat);
        for side in [-1.0, 1.0] {
            lamp(rig.out, foot + Vec3::new(side * DECK[0], 0.42, DECK[1] - 0.08), 0.4, edge, heat, time);
        }
        // 발판이 지나는 활을 불씨로 긋는다. 지금 오르내릴 것은 갈 쪽으로 흐른다.
        let live = here && (Some(k) == on || calls && !meets);
        let up = if k % 2 == 0 { goal } else { 1.0 - goal };
        for n in 0..13 {
            let run = if live { (time * 0.35).fract() } else { 0.0 };
            let part = (n as f32 + run) / 13.0;
            let spot = deck(k, if (up > 0.5) == (k % 2 == 0) { part } else { 1.0 - part });
            cinder(rig.out, spot - Vec3::new(0.0, 0.2, 1.9), if live { 1.2 } else { 0.45 }, own, if live { 1.0 } else { 0.4 });
        }
    }

    // 뒷벽의 열쇠. 동쪽의 것이 동쪽 종을, 서쪽의 것이 서쪽 종을 들어 올린다. 층마다 되풀이해 늘 화면에 든다.
    let far = (swing - goal).abs() > 0.02;
    let calls = if peal.alone { lone(world, BELFRY, climbs.is_some() && east && far) } else { [climbs.is_some() && east && far, climbs.is_some() && !east && far] };
    let low = climbs.map_or(TOP, |c| c.0);
    for k in 0..BELLS {
        let y = FOOT + 5.0 + LIFT * k as f32;
        for i in 0..2 {
            let spot = v(if i == 0 { 17.4 } else { 12.6 }, y, -7.7);
            key(rig.out, (spot, Quat::IDENTITY, 1.35), i, [peal.arbor.keys[i], calls[i]], (swing * 24.0, time));
            // 열쇠에서 제가 드는 종의 축으로 빛이 흐른다.
            if here && peal.arbor.keys[i] && (y - low - 3.0).abs() < 5.0 {
                flow(rig.out, spot + Vec3::Z * 1.4, pivot(k / 2 * 2 + if peal.alone { 0 } else { i }).with_z(LEVER + 0.6), i, time);
            }
        }
    }
    // 꼭대기의 마당에서 큰 종을 당기는 두 열쇠
    let drawn = peal.drawn as f32 / DRAWN as f32;
    for i in 0..2 {
        let spot = v(34.6 + 6.4 * i as f32, TOP + 3.0, -7.4);
        rig.turned(CogJamb, spot - Vec3::Y * 3.0, Quat::IDENTITY, Vec3::new(1.0, 0.36, 1.0), Vec3::ONE);
        key(rig.out, (spot + Vec3::Z * 0.7, Quat::IDENTITY, 1.2), i, [peal.arbor.keys[i], all && !tolled && world.players[i].is_some()], (drawn * 14.0, time));
        if all && !tolled && peal.arbor.keys[i] {
            flow(rig.out, spot + Vec3::Z * 1.4, v(GREAT.x + 1.0, GREAT.y + 1.0, GREAT.z + 1.0), i, time);
        }
    }

    // 비탈을 막은 문
    if let Some(gate) = world.level.gates.iter().find(|g| g.group == TOLL) {
        rig.turned(PealGate, world.level.blocks[gate.block].center - Vec3::Y * 3.0, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    }
    great(&mut rig, world, time, t, drawn);
    // 첫 틈의 다리. 서 있다가 경첩을 축으로 눕는다.
    let value = slide(peal.plank);
    let turn = Quat::from_rotation_z(FRAC_PI_2 * (1.0 - value));
    let hinge = v(HINGE, roof(HINGE) - 0.4, 0.0);
    rig.turned(RoofBridge, hinge + turn * Vec3::Y * 0.4, turn, Vec3::ONE, Vec3::ONE);
    for z in [-8.4, 8.4] {
        let (tip, post) = (hinge + turn * Vec3::new(5.8, 0.4, z), v(HINGE - 1.4, roof(HINGE) + 6.4, z));
        rig.material = WOOD;
        rig.turned(Box, post - Vec3::Y * 3.2, Quat::IDENTITY, Vec3::new(0.7, 6.8, 0.7), hex(0x4a3828));
        rig.material = PLAIN;
        crate::devices::cord(rig.out, CordChain, post, tip, 1.6);
    }
}

/// 매달리고, 떨어지고, 구르고, 걸린 큰 종. 다시 이은 층에서는 이미 가고 없다.
fn great(rig: &mut Rig, world: &World, time: f32, t: f32, drawn: f32) {
    let floor = world.level.floor.as_ref().expect("성의 층이다");
    let now = floor.clock.peal.great;
    let tolled = world.level.group_on(TOLL, world.tick);
    let hook = v(GREAT.x, GREAT.y + 4.4, GREAT.z);
    // 부러진 멍에의 반쪽은 들보에 남는다.
    rig.turned(PealYoke, hook, Quat::from_rotation_x(if tolled { 0.35 } else { 0.0 }), Vec3::ONE, Vec3::ONE);
    let lying = |part: f32| Quat::from_rotation_x(FRAC_PI_2 * part);
    let (spot, turn) = match now {
        Great::Hung if tolled => return,
        // 당길수록 떨며 기운다.
        Great::Hung => (center(now), Quat::from_rotation_z(drawn * (0.10 + 0.02 * (time * 40.0).sin()) + 0.02 * (time * 0.8).sin())),
        Great::Falling(n) => {
            let n = n as f32 + t;
            (center(Great::Falling(n as u32)), Quat::from_rotation_z((n * 0.35).sin() * 0.16 * (1.0 - n / 60.0).max(0.0) - n / 150.0) * lying(((n - 34.0) / 50.0).clamp(0.0, 1.0)))
        }
        Great::Rolling(x) => (center(now), Quat::from_rotation_z(-1.0 - (x - 26.0) / ROUND) * lying(1.0)),
        Great::Stuck => (center(now), Quat::from_rotation_z(-1.0 - (ARCH.0 - 28.2) / ROUND) * lying(1.0)),
    };
    rig.turned(PealGreat, spot, turn, Vec3::ONE, Vec3::ONE);
    if matches!(now, Great::Rolling(_)) {
        // 구르는 종의 발밑에서 돌가루가 인다.
        for k in 0..10 {
            let age = (time * 1.8 + k as f32 * 0.37).fract();
            let z = (random(k + 7) - 0.5) * 6.0;
            fx::puff(rig.out, spot + Vec3::new(1.0 - age * 6.0, 0.5 + age * 1.8 - ROUND, z), 3.0, Vec3::new(0.36, 0.35, 0.36), (k, age));
        }
        let rolled = world.notices.iter().rev().find(|n| n.event == Event::Cue(ROLL)).map(|n| ((world.tick - n.tick) as f32 + t, n.tick)).filter(|(age, _)| *age < 24.0);
        // 화면에 종이 들지 않아도, 등 뒤의 붉은 빛이 다가온 만큼 커진다.
        for p in world.players.iter().flatten().filter(|p| p.active()) {
            let body = p.prev_pos.lerp(p.pos, t);
            let near = (1.0 - (body.x - spot.x - ROUND) / BEHINDS).clamp(0.0, 1.0);
            let beat = 0.7 + 0.3 * (time * (6.0 + near * 10.0)).sin();
            for k in 0..5 {
                let across = k as f32 - 2.0;
                let mark = body + Vec3::new(-2.6 + across.abs() * -0.5, -0.35, across * 0.75);
                fx::sprite(rig.out, mark, 1.6 + near * 1.4, (hex(fx::DANGER), (0.5 + 0.4 * near) * beat), (0, 0.0, 0.0));
                cinder(rig.out, mark + Vec3::Y * (time * 1.7 + k as f32 * 0.3).fract(), 0.6 + near * 0.8, hex(fx::DANGER), 0.6 + 0.4 * near);
            }
            // 종이 쿵 하고 구를 때마다(`ROLL`) 발밑의 기왓장이 튄다.
            if let Some((age, step)) = rolled.filter(|_| p.ground.is_some()) {
                let foot = body - Vec3::Y * sim::RADIUS;
                fx::rubble(rig.out, foot, age * 1.8, (6, 0.26 + 0.14 * near), 0x5c6068, step);
                fx::puff(rig.out, foot + Vec3::new(-0.8, 0.2, 0.0), 1.1 + near, Vec3::splat(0.34), (step, age / 24.0));
            }
        }
    }
}

/// 큰 종의 빛: 부러진 멍에의 불꽃과 나뭇조각, 구르는 종이 튀기는 돌, 부딪치며 이는 먼지. 지붕의 다리가 떨어지는 먼지도 여기서 그린다.
pub fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    let run = |late: f32, long: f32| Some((age - late) / long).filter(|p| (0.0..1.0).contains(p));
    match n {
        SNAP => {
            let yoke = at + Vec3::Y * 4.0;
            if age < 40.0 {
                fx::sparks(out, yoke, age, (26, 9.0), seed);
            }
            fx::impact(out, yoke + Vec3::Z, 5.0, GOLD, run(0.0, 16.0), seed);
            // 부러진 멍에의 조각이 탑 밑으로 떨어진다.
            for k in 0..if age < 56.0 { 14 } else { 0 } {
                let pick = |m: u32| random(seed.wrapping_mul(47).wrapping_add(k * 13 + m));
                let s = age / 60.0;
                let way = Vec3::new(pick(0) - 0.5, 0.3 + 0.5 * pick(1), pick(2) * 0.6) * 9.0;
                let turn = Quat::from_euler(glam::EulerRot::XYZ, age * 0.15 * pick(3), k as f32, age * 0.2 * pick(4));
                out.push(instance(Box, yoke + way * s - Vec3::Y * 11.0 * s * s, turn, Vec3::new(0.2, 0.7 + 1.2 * pick(5), 0.26), hex(0x5a4330).extend(1.0), WOOD));
            }
        }
        WEDGE => {
            let foot = at - Vec3::Y * (ROUND - 0.2);
            if age < 44.0 {
                fx::sparks(out, foot, age, (30, 8.0), seed);
            }
            fx::burst(out, foot, 9.0, 0x8a8078, (seed, age / 56.0));
            fx::rubble(out, foot, age, (22, 0.55), 0x7c746c, seed);
            fx::impact(out, foot + Vec3::Y, 7.0, GOLD, run(0.0, 14.0), seed);
            // 서쪽은 허공이라 먼지는 돌바닥이 있는 동쪽으로만 낮게 달려 나간다.
            for (k, p) in run(0.0, 40.0).into_iter().flat_map(|p| (0..11).map(move |k| (k, p))) {
                let way = Quat::from_rotation_y((k as f32 - 5.0) * 0.24) * Vec3::X;
                fx::puff(out, foot + way * (1.5 + 8.0 * p.sqrt()) + Vec3::Y * 0.5, 2.2, Vec3::splat(0.4), (seed + k, p));
            }
        }
        ROLL if age < 22.0 => fx::sparks(out, at - Vec3::Y * (ROUND - 0.3), age, (5, 4.0), seed),
        BRIDGE => {
            // 널의 끝을 따라 낮게 깔려, 이어 달릴 지붕을 가리지 않는다.
            for k in 0..13 {
                let spot = at + Vec3::Z * (k as f32 - 6.0) * 1.2;
                fx::burst(out, spot, 1.2 + 0.7 * random(seed + k), 0x7a6c5c, (seed + k, age / 28.0));
                fx::rubble(out, spot, age, (2, 0.3), 0x7a6c5c, seed + k);
            }
            fx::sparks(out, at, age, (24, 6.0), seed);
        }
        _ => {}
    }
}
