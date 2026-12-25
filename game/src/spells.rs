//! 원소 스킬이 만든 것과 그 장치의 모습. 규칙은 `sim/src/spell.rs`에 있고, 모형은 `assets/devices.py`가 굽는다.

use glam::{Quat, Vec3, Vec4};
use sim::level::SwitchKind;
use sim::rpg::Element;
use sim::spell::{BASIN, OIL_FLIGHT, OIL_RADIUS, PILLAR_HALF, Spell, TREMBLE, Trail, WHIRL_HEIGHT, WHIRL_RADIUS};
use sim::{DT, World};
use std::f32::consts::{PI, TAU};

use crate::devices;
use crate::forms;
use crate::fx::{self, Bulk, Style};
use crate::models::{Rig, hex, instance, random};
use crate::render::{BUBBLE, CRYSTAL, GLOW, Instance, LUCENT, PLAIN, RUNE, RUNNING, SOFT, STONE};
use crate::shapes::Shape::*;

const WATER: u32 = 0x2f86ad;

/// 돌기둥. 스러지기 전에는 떨린다.
pub fn pillar(rig: &mut Rig, world: &World) {
    let Some(p) = world.level.floor.as_ref().and_then(|f| f.spells.pillar.as_ref()) else { return };
    let left = p.until.saturating_sub(world.tick);
    let time = world.tick as f32 * DT;
    let shake = if left < TREMBLE { Vec3::new((time * 50.0).sin(), 0.0, (time * 43.0).cos()) * 0.035 } else { Vec3::ZERO };
    rig.turned(Menhir, shake, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    // 남은 만큼만 빛나, 언제 스러질지 미리 안다.
    let light = if left < TREMBLE { 0.35 + 0.65 * (time * 14.0).sin().abs() } else { 1.0 };
    rig.material = GLOW;
    rig.turned(MenhirRune, shake, Quat::IDENTITY, Vec3::ONE, hex(forms::color(Some(Element::Earth))) * light);
}

/// 덩굴 다리. 시들기 전에는 출렁인다.
pub fn vine(rig: &mut Rig, half: Vec3, world: &World) {
    let Some(v) = world.level.floor.as_ref().and_then(|f| f.spells.vine.as_ref()) else { return };
    let dying = v.until.saturating_sub(world.tick) < TREMBLE;
    let time = world.tick as f32 * DT;
    let count = (half.x).round().max(1.0);
    for n in 0..count as u32 {
        let x = ((n as f32 * 2.0 + 1.0) / count - 1.0) * half.x;
        let bob = if dying { (time * 22.0 + x).sin() * 0.04 } else { 0.0 };
        let color = if dying { hex(0xc9b27a) } else { Vec3::ONE };
        rig.lucent(VineDeck, Vec3::new(x, bob, 0.0), Quat::from_rotation_y((n % 2) as f32 * PI), Vec3::new(half.x / count, half.y / 0.175, half.z / 1.2), color);
    }
}

/// 금 간 벽. 둘레의 벽보다 어둡고, 양쪽 겉면에 금이 벌어져 있다.
pub fn cracked(rig: &mut Rig, half: Vec3, (material, color): (u32, Vec3)) {
    rig.material = material;
    rig.turned(Box, Vec3::ZERO, Quat::IDENTITY, half * 2.0, color * 0.82);
    let (turn, [wide, tall, thick]) = devices::flat(half);
    for (n, face) in [0.0, PI].into_iter().enumerate() {
        let side = Quat::from_rotation_y(face);
        for (i, (at, size)) in devices::cells([wide, tall], [2.0, 2.0]).enumerate() {
            let flip = if random(i as u32 * 7 + n as u32) < 0.5 { -1.0 } else { 1.0 };
            rig.lucent(Crack, turn * side * (at + Vec3::Z * (thick / 2.0 + 0.01)), turn * side, size * Vec3::new(flip, 1.0, 1.0), Vec3::ONE);
        }
    }
}

/// 스킬로 켜는 스위치. `color`는 함께 움직이는 문의 색이다.
pub fn switch(out: &mut Vec<Instance>, world: &World, s: &sim::level::Switch, at: Vec3, turn: Quat, color: Vec3, time: f32) {
    // 0은 꺼진 것이다. 이어 하는 첫 틱에도 켜져 보이지 않게 한다.
    let on = s.on_until >= world.tick.max(1);
    // 바닥에 놓은 것은 바닥에 세우고, 허공의 것은 매단 듯 그 높이에 그린다.
    let tall = match s.kind {
        SwitchKind::Vane => 1.75,
        _ => 1.0,
    };
    let foot = world.level.ground_below(at).filter(|g| g.dist < tall + 1.4).map_or(at - Vec3::Y * tall, |g| at - Vec3::Y * g.dist);
    let mut rig = Rig::new(out, foot, turn);
    let shape = match s.kind {
        SwitchKind::Vane => VanePost,
        SwitchKind::Basin => WaterBasin,
        _ => FireBowl,
    };
    rig.lucent(shape, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    // 극장의 바람개비는 쇠로 벼린 바람바퀴다. 문이 아니라 물길을 트니 고리도 바람빛이다.
    let iron = world.level.floor.as_ref().is_some_and(|f| f.steers(s.group));
    let color = if iron { hex(forms::color(Some(Element::Wind))) * 0.7 } else { color };
    // 같은 색의 고리가 어느 문을 여는지 알려 준다.
    rig.material = GLOW;
    rig.turned(Ring, Vec3::Y * 0.05, Quat::IDENTITY, Vec3::new(2.5, 0.7, 2.5), if on { color.lerp(Vec3::ONE, 0.6) } else { color * 0.8 });
    rig.material = PLAIN;
    let seed = (at.x * 7.0 + at.z * 13.0) as i32 as u32;
    match s.kind {
        SwitchKind::Vane => {
            let spin = Quat::from_rotation_z(if on { time * 14.0 } else { (time * 0.8 + at.x).sin() * 0.12 });
            for face in [0.0, PI] {
                let side = Quat::from_rotation_y(face);
                rig.lucent(if iron { WindWheel } else { Pinwheel }, Vec3::Y * 1.75 + side * Vec3::Z * 0.22, side * spin, Vec3::splat(1.15), Vec3::ONE);
            }
            if on {
                fx::sprite(rig.out, foot + Vec3::Y * 1.75, 3.0, (hex(forms::color(Some(Element::Wind))), 0.5), (0, 0.0, 0.0));
            }
        }
        SwitchKind::Basin => {
            let full = if on { 1.0 } else { s.fill as f32 / BASIN as f32 };
            if full > 0.02 {
                rig.material = GLOW;
                let wide = (0.76 + 0.08 * full) * 2.0;
                rig.turned(Cylinder, Vec3::Y * (0.62 + 0.40 * full), Quat::IDENTITY, Vec3::new(wide, 0.02, wide), hex(if on { 0x6fd0ff } else { WATER }));
            }
            if on {
                fx::sprite(rig.out, foot + Vec3::Y * 1.2, 2.6, (hex(forms::color(Some(Element::Water))), 0.45), (0, 0.0, 0.0));
            }
        }
        _ if on => {
            fx::embers(rig.out, foot + Vec3::Y * 1.08, 1.2, 1.0, true);
            fx::flame(rig.out, foot + Vec3::Y * 1.0, 1.9, 1.0, seed);
            fx::sprite(rig.out, foot + Vec3::Y * 1.6, 4.0, (hex(forms::color(Some(Element::Fire))), 0.45), (0, 0.0, 0.0));
        }
        // 꺼진 숯에서도 불씨를 기다리는 빛이 옅게 난다.
        _ => fx::embers(rig.out, foot + Vec3::Y * 1.07, 1.0, 0.16, true),
    }
}

/// 말뚝, 웅덩이, 회오리, 기름, 날아가는 물과 불, 언 것의 서리.
pub fn draw(out: &mut Vec<Instance>, world: &World, t: f32, time: f32) {
    let Some(floor) = &world.level.floor else { return };
    let tick = world.tick;
    for a in &world.level.anchors {
        let ready = a.group.is_none_or(|g| world.level.group_on(g, tick));
        // 딛는 길을 막지 않게 다리 폭의 양옆에 하나씩 세운다.
        let mut rig = Rig::new(out, a.pos, Quat::IDENTITY);
        for (n, z) in [-1.45, 1.45].into_iter().enumerate() {
            rig.lucent(Stake, Vec3::Z * z, Quat::from_rotation_y(n as f32 * 2.0), Vec3::ONE, if ready { Vec3::ONE } else { Vec3::splat(0.45) });
        }
        if ready {
            fx::floor(out, a.pos + Vec3::Y * 0.06, 3.0, (hex(forms::color(Some(Element::Earth))), 0.5 + 0.2 * (time * 2.0).sin()), (3, 0.0));
        }
    }
    for p in &floor.pools {
        let size = Vec3::new(p.wide.x, 0.0, p.wide.y);
        let mut rig = Rig { material: STONE, ..Rig::new(out, p.top, Quat::IDENTITY) };
        // 물이 찰 자리를 두른 갓돌
        for side in [-1.0, 1.0] {
            rig.turned(Box, Vec3::new(0.0, 0.02, side * (size.z / 2.0 + 0.14)), Quat::IDENTITY, Vec3::new(size.x + 0.56, 0.16, 0.28), hex(0xa9c2d2));
            rig.turned(Box, Vec3::new(side * (size.x / 2.0 + 0.14), 0.02, 0.0), Quat::IDENTITY, Vec3::new(0.28, 0.16, size.z), hex(0xa9c2d2));
        }
        if p.level > 0.02 && !p.frozen(tick) {
            rig.material = GLOW;
            let y = -p.deep * (1.0 - p.level) - 0.06;
            rig.turned(Box, Vec3::Y * y, Quat::IDENTITY, size.with_y(0.06), hex(0x26454f));
            // 고인 물은 어둡게 깔리고 빛그물이 일렁인다.
            rig.out.last_mut().expect("방금 놓았다").form = RUNNING;
        }
    }
    let ends = |born: u32, until: u32| ((tick - born) as f32 / 14.0).min(1.0).min((until.saturating_sub(tick)) as f32 / 20.0);
    if let Some(w) = &floor.spells.whirl {
        let grown = ends(w.born, w.until);
        let (wide, tall) = (WHIRL_RADIUS * 2.5 * grown, WHIRL_HEIGHT * (0.3 + 0.7 * grown));
        let at = w.wind.pos;
        let color = hex(forms::color(Some(Element::Wind)));
        fx::floor(out, at + Vec3::Y * 0.06, WHIRL_RADIUS * 2.6 * grown, (color, 0.8), (3, 0.0));
        fx::bulk(out, (Bulk::Twister, Style::Of(Element::Wind)), at + Vec3::Y * (tall / 2.0 + 0.03), Quat::IDENTITY, Vec3::new(wide, tall, wide), 0.75, (w.born, 0.0));
        let mut rig = Rig::new(out, at, Quat::IDENTITY);
        for n in 0..12 {
            let up = (time * 0.7 + n as f32 / 12.0).fract();
            let turn = Quat::from_rotation_y(-time * 7.0 + n as f32 * TAU / 3.5);
            rig.turned(Petal, turn * Vec3::X * wide / 2.0 * (0.4 + 0.55 * up) + Vec3::Y * (0.2 + up * tall), turn * Quat::from_rotation_x(time * 6.0 + n as f32), Vec3::splat(0.3 * grown * (up * 6.0).min(1.0).min((1.0 - up) * 6.0)), hex([0xe6fff4, 0x8fd8a8][n % 2]));
        }
    }
    for (n, o) in floor.spells.oils.iter().enumerate() {
        let gone = ((tick - o.born) as f32 + t) / OIL_FLIGHT as f32;
        if gone < 1.0 {
            let at = o.from.lerp(o.at, gone) + Vec3::Y * (gone * PI).sin() * 1.4;
            for (k, back) in [0.0, 0.06, 0.12].into_iter().enumerate() {
                let g = (gone - back).max(0.0);
                let at = if k == 0 { at } else { o.from.lerp(o.at, g) + Vec3::Y * (g * PI).sin() * 1.4 };
                out.push(instance(Ball, at, Quat::IDENTITY, Vec3::splat(0.5 - 0.13 * k as f32), hex(0x4a2c10).extend(1.0), CRYSTAL));
            }
            continue;
        }
        let spread = ((gone - 1.0) * 2.0).min(1.0).sqrt() * OIL_RADIUS * 2.0;
        let turn = Quat::from_rotation_arc(Vec3::Y, o.normal);
        // 둥근 웅덩이 하나면 접시로 보이므로 크고 작은 얼룩을 겹친다.
        for k in 0..7u32 {
            let far = if k == 0 { 0.0 } else { 0.24 + 0.14 * random(k + n as u32 * 9) };
            let size = spread * if k == 0 { 0.8 } else { 0.24 + 0.22 * random(k + 60) };
            let at = o.at + o.normal * (0.02 + 0.003 * k as f32) + turn * Quat::from_rotation_y(k as f32 * 1.05) * Vec3::X * far * spread;
            out.push(Instance { form: SOFT, ..instance(Cylinder, at, turn, Vec3::new(size, 0.02, size), hex(0x0d0804).extend(0.72), PLAIN) });
        }
        // 어두운 데서도 어디 묻혔는지 보이게 테두리를 밝힌다.
        fx::light(out, Box, o.at + o.normal * 0.07, turn, Vec3::new(spread * 1.25, 0.01, spread * 1.25), (hex(0xd8892e), 0.55), (RUNE, forms::tinted(3, 0, 0.0)));
        if o.fuse.is_some() {
            fx::flame(out, o.at, 1.6, 1.0, n as u32);
        }
    }
    for tr in &floor.spells.trails {
        trail(out, tr, tick, t);
    }
    for (i, p) in world.players.iter().enumerate().filter_map(|(i, p)| Some((i, p.as_ref()?))) {
        let from = p.prev_pos.lerp(p.pos, t) + p.facing * 0.5 + Vec3::Y * 0.1;
        if let Some(to) = p.jet {
            jet(out, from, to, time, i as u32);
        }
        if let Some((Spell::Gust, at)) = p.cast {
            let age = ((tick - at) as f32 + t) / 26.0;
            if age < 1.0 {
                gust(out, from, p.facing, age);
            }
        }
    }
    let shell = |out: &mut Vec<Instance>, at: Vec3, size: f32, left: u32| {
        let shake = if left < TREMBLE { (time * 46.0).sin() * 0.05 } else { 0.0 };
        out.push(instance(Ball, at + Vec3::X * shake, Quat::IDENTITY, Vec3::splat(size), Vec4::new(0.62, 0.86, 1.0, 0.42), BUBBLE));
        for n in 0..9u32 {
            let turn = Quat::from_rotation_y(n as f32 * 2.4) * Quat::from_rotation_z(-1.0 + 2.0 * random(n + 11));
            let long = size * (0.22 + 0.16 * random(n + 31));
            let way = turn * Vec3::X;
            let shard = Vec3::new(size * 0.12, long, size * 0.12);
            out.push(instance(Splinter, at + way * size * 0.44 + Vec3::X * shake, Quat::from_rotation_arc(Vec3::Y, way), shard, hex(0xc4ecff).extend(1.0), CRYSTAL));
        }
    };
    for m in floor.movers.iter().filter(|m| m.frost.holds(tick)) {
        let b = &world.level.blocks[m.block];
        let mut rig = Rig::new(out, b.center, b.rot);
        devices::ice(&mut rig, b.half + 0.07);
    }
    for b in floor.blades.iter().filter(|b| b.frost.holds(tick)) {
        shell(out, b.at(tick), b.radius * 2.5, b.frost.left(tick));
    }
    for d in floor.drops.iter().filter(|d| d.frost.holds(tick)) {
        if let Some((at, _)) = d.at(tick) {
            shell(out, at, sim::castle::Drop::RADIUS * 2.6, d.frost.left(tick));
        }
    }
    for e in world.level.enemies.iter().filter(|e| e.alive && e.frozen > tick) {
        shell(out, e.pos, 1.9, e.frozen - tick);
    }
}

/// 물줄기. 살짝 휘어 닿는 곳에서 튄다.
fn jet(out: &mut Vec<Instance>, from: Vec3, to: Vec3, time: f32, seed: u32) {
    let high = (to - from).length() * 0.05;
    let at = |p: f32| from.lerp(to, p) + Vec3::Y * (p * PI).sin() * high;
    const PARTS: u32 = 6;
    for n in 0..PARTS {
        let (a, b) = (n as f32 / PARTS as f32, (n + 1) as f32 / PARTS as f32);
        fx::beam(out, at(a), at(b), 0.13 + 0.10 * b, Style::Of(Element::Water), 0.9);
    }
    for n in 0..10 {
        let p = (time * 2.6 + n as f32 / 10.0).fract();
        let side = Vec3::new(random(n) - 0.5, random(n + 20) - 0.5, random(n + 40) - 0.5) * 0.35;
        out.push(Instance { form: LUCENT, ..instance(Ball, at(p) + side * p, Quat::IDENTITY, Vec3::splat(0.07 + 0.07 * random(n + 60)), hex(0xc8f0ff).extend(1.0), PLAIN) });
    }
    for n in 0..2 {
        let p = (time * 2.2 + n as f32 / 2.0).fract();
        fx::splash(out, to - Vec3::Y * 0.3, 1.5, (seed * 5 + n, p));
    }
}

/// 앞으로 벌어지며 밀려가는 바람.
fn gust(out: &mut Vec<Instance>, from: Vec3, way: Vec3, age: f32) {
    let color = hex(forms::color(Some(Element::Wind)));
    let turn = Quat::from_rotation_arc(Vec3::Z, way);
    let far = 1.0 - (1.0 - age).powi(2);
    for n in 0..3 {
        let gone = (far - n as f32 * 0.16).max(0.0) * 8.0;
        let wide = 0.9 + gone * 0.42;
        fx::bulk(out, (Bulk::Swirl, Style::Tint(color)), from + way * gone, turn * Quat::from_rotation_x(PI / 2.0), Vec3::new(wide, 0.9, wide), (1.0 - age) * 0.8, (n * 40, age));
    }
    for n in 0..9 {
        let lean = Quat::from_rotation_y((random(n) - 0.5) * 1.1) * way;
        let gone = far * (4.0 + 4.0 * random(n + 9));
        fx::trail(out, from + lean * gone + Vec3::Y * (random(n + 30) - 0.4) * 1.3, lean, (0.16, 1.7), (color, (1.0 - age) * 0.9), n * 30);
    }
}

/// 얼리는 숨과 날아가는 불씨.
fn trail(out: &mut Vec<Instance>, tr: &Trail, tick: u32, t: f32) {
    let age = ((tick - tr.tick) as f32 + t) / Trail::TICKS as f32;
    let way = tr.to - tr.from;
    match tr.spell {
        Spell::Frost => {
            fx::beam(out, tr.from, tr.to, 0.2, Style::Tint(hex(0xb8e8ff)), (1.0 - age) * 0.9);
            for n in 0..14 {
                let side = Vec3::new(random(n) - 0.5, random(n + 20) - 0.5, random(n + 40) - 0.5) * (0.5 + age);
                fx::sprite(out, tr.from + way * random(n + 60) + side, 0.3, (hex(0xd8f4ff), 1.0 - age), (1, random(n), 0.0));
            }
            fx::puff(out, tr.to, 1.8, hex(0xd8f0ff), (tr.tick, age));
        }
        _ => {
            // 맞는 것은 바로이고, 불덩이는 눈으로 좇을 만큼만 난다.
            let gone = (age * 2.6).min(1.0);
            if gone < 1.0 {
                fx::missile(out, Style::Of(Element::Fire), tr.from + way * gone, way, 0.26, (tr.tick, 0.0));
            } else {
                fx::sparks(out, tr.to, (age - 1.0 / 2.6) * Trail::TICKS as f32, (14, 5.0), tr.tick);
            }
        }
    }
}

/// 지금 고른 스킬이 겨누는 자리. 누르기 전에 무엇에 들을지 보인다.
pub fn aim(out: &mut Vec<Instance>, world: &World, time: f32) {
    if world.paused() {
        return;
    }
    for i in 0..2 {
        let Some(spell) = world.spell(i) else { continue };
        // 혼자면 짝의 스킬이 들을 자리도 보여 준다.
        let both = [spell, Spell::of(spell.element(), 1 - i)];
        for spell in &both[..if world.solo() { 2 } else { 1 }] {
            let Some((at, _)) = world.mark(i, *spell) else { continue };
            let color = hex(forms::color(Some(spell.element())));
            let beat = 1.0 + 0.1 * (time * 6.0).sin();
            fx::ringed(out, at, 1.5 * beat, color);
        }
    }
}

/// 돌기둥이 솟을 때와 무너질 때의 흙먼지.
pub fn dust(out: &mut Vec<Instance>, world: &World, t: f32) {
    let Some(floor) = &world.level.floor else { return };
    if let Some(p) = &floor.spells.pillar {
        let age = (world.tick - p.born) as f32 + t;
        fx::rubble(out, p.foot, age, (12, 0.26), 0x9a7a58, p.born);
        fx::burst(out, p.foot, PILLAR_HALF.x * 3.2, 0x9a7a58, (p.born, age / 40.0));
    }
}
