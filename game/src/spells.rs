//! 원소 스킬이 만든 것과 그 장치의 모습. 규칙은 `sim/src/spell.rs`에 있고, 모형은 `assets/devices.py`가 굽는다.

use glam::{EulerRot, Quat, Vec3, Vec4};
use sim::castle::Place;
use sim::level::SwitchKind;
use sim::rpg::Element;
use sim::spell::{BASIN, OIL_FLIGHT, OIL_RADIUS, PILLAR_HALF, Spell, TREMBLE, Trail, WHIRL_HEIGHT, WHIRL_RADIUS};
use sim::{DT, World};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::devices;
use crate::forms;
use crate::fx::{self, Bulk, Style};
use crate::models::{Rig, hex, instance, random};
use crate::render::{BUBBLE, CRYSTAL, GLOW, Instance, PLAIN, RUNE, RUNNING, SOFT, SOLID, STONE};
use crate::shapes::Shape::*;

/// 땅속에서 막 솟은 돌에 밴 흙과 습기.
const STAIN: u32 = 0xa39c98;

/// 돌기둥. 스러지기 전에는 떨린다.
pub fn pillar(rig: &mut Rig, world: &World) {
    let Some(p) = world.level.floor.as_ref().and_then(|f| f.spells.pillar.as_ref()) else { return };
    let left = p.until.saturating_sub(world.tick);
    let time = world.tick as f32 * DT;
    let shake = if left < TREMBLE { Vec3::new((time * 50.0).sin(), 0.0, (time * 43.0).cos()) * 0.035 } else { Vec3::ZERO };
    rig.turned(Menhir, shake, Quat::IDENTITY, Vec3::ONE, hex(STAIN));
    // 남은 만큼만 빛나, 언제 스러질지 미리 안다.
    let light = if left < TREMBLE { 0.35 + 0.65 * (time * 14.0).sin().abs() } else { 0.85 + 0.15 * (time * 2.3).sin() };
    rig.material = GLOW;
    rig.turned(MenhirRune, shake, Quat::IDENTITY, Vec3::ONE, hex(0xff8a2c) * light);
}

/// 덩굴 다리. 시들기 전에는 출렁인다.
pub fn vine(rig: &mut Rig, half: Vec3, world: &World) {
    let Some(v) = world.level.floor.as_ref().and_then(|f| f.spells.vine.as_ref()) else { return };
    let dying = v.until.saturating_sub(world.tick) < TREMBLE;
    let time = world.tick as f32 * DT;
    if world.place() == Place::Keep {
        return ladder(rig, half, if dying { time } else { 0.0 });
    }
    let count = (half.x).round().max(1.0);
    for n in 0..count as u32 {
        let x = ((n as f32 * 2.0 + 1.0) / count - 1.0) * half.x;
        let bob = if dying { (time * 22.0 + x).sin() * 0.04 } else { 0.0 };
        let color = if dying { hex(0x6a5638) } else { hex(0x8c8468) };
        rig.lucent(VineDeck, Vec3::new(x, bob, 0.0), Quat::from_rotation_y((n % 2) as f32 * PI), Vec3::new(half.x / count, half.y / 0.175, half.z / 1.2), color);
    }
}

/// 옛 성의 줄다리: 삼밧줄 두 가닥에 널을 끼웠다. 두 끝에서 가닥이 한 매듭으로 모인다. `shake`가 0이 아니면 풀리기 전이라 떨린다.
fn ladder(rig: &mut Rig, half: Vec3, shake: f32) {
    let (at, rot) = (rig.at, rig.rot);
    let [far, wide, y] = [(half.x - 0.45).max(0.1), half.z - 0.14, half.y - 0.05];
    let bob = |x: f32| (shake * 22.0 + x).sin() * if shake > 0.0 { 0.04 } else { 0.0 };
    for z in [-wide, wide] {
        for (from, to) in [([-half.x, 0.0], [-far, z]), ([-far, z], [far, z]), ([far, z], [half.x, 0.0])] {
            let [from, to] = [from, to].map(|[x, z]| at + rot * Vec3::new(x, y + bob(x), z));
            devices::cord(rig.out, CordRope, from, to, 1.5);
        }
    }
    let count = (far / 0.27).round().max(1.0) as u32;
    for n in 0..count {
        let (x, luck) = (((n * 2 + 1) as f32 / count as f32 - 1.0) * far, |k: u32| random(n * 13 + k));
        let turn = Quat::from_rotation_y(FRAC_PI_2 + (luck(0) - 0.5) * 0.09) * Quat::from_rotation_z((luck(1) - 0.5) * 0.05);
        rig.turned(if luck(2) < 0.5 { GlaPlank0 } else { GlaPlank1 }, Vec3::new(x, half.y + bob(x) - 0.02 * luck(3), (luck(4) - 0.5) * 0.08), turn, Vec3::new(2.0 * half.z - 0.1 * luck(5), 0.7, 0.86), Vec3::splat(1.15));
    }
}

/// 금 간 벽. 둘레의 벽보다 어둡고, 양쪽 겉면에 금이 벌어졌으며 발치에 떨어진 돌이 쌓였다.
pub fn cracked(rig: &mut Rig, world: &World, half: Vec3, (material, color): (u32, Vec3)) {
    rig.material = material;
    rig.turned(Box, Vec3::ZERO, Quat::IDENTITY, half * 2.0, color * 0.82);
    let (turn, [wide, tall, thick]) = devices::flat(half);
    for (n, face) in [0.0, PI].into_iter().enumerate() {
        let side = turn * Quat::from_rotation_y(face);
        // 벽의 재질로 그려야 비스듬히 볼 때 틈이 허옇게 뜨지 않는다.
        for (i, (at, size)) in devices::cells([wide, tall], [4.0, 4.0]).enumerate() {
            let flip = |k: u32| if random(i as u32 * 7 + n as u32 + k) < 0.5 { -1.0 } else { 1.0 };
            rig.turned(Crack, side * (at + Vec3::Z * thick / 2.0), side, size * Vec3::new(flip(0), flip(40), 1.0), color);
        }
        // 모형에 칠한 누런빛을 되돌려야 벽과 같은 돌로 보인다.
        let stone = color * Vec3::new(2.7, 3.4, 4.5);
        for i in 0..(wide * 2.5) as u32 {
            let luck = |k: u32| random(i * 11 + n as u32 * 5 + k);
            let chip = 0.14 + 0.34 * luck(0) * luck(1);
            let at = Vec3::new((luck(2) - 0.5) * wide * 0.94, chip * 0.2 - tall / 2.0, thick / 2.0 + 0.05 + 0.4 * luck(3));
            // 밑이 빈 벽도 있다. 받칠 바닥이 없는 자리의 돌은 떠 보이므로 뺀다.
            if world.level.ground_below(rig.at + rig.rot * (side * at) + Vec3::Y * 0.2).is_none_or(|g| g.dist > 0.6) {
                continue;
            }
            let lean = Quat::from_euler(EulerRot::YXZ, luck(4) * TAU, (luck(6) - 0.5) * 1.2, (luck(7) - 0.5) * 1.2);
            rig.turned(Debris, side * at, lean, Vec3::new(chip * 1.5, chip * 0.8, chip), stone * (0.85 + 0.35 * luck(5)));
        }
    }
}

/// 스킬로 켜는 스위치. `color`는 함께 움직이는 문의 색이다. `age`는 켜진 뒤의 틱이고 `light`는 곧 꺼질 때 줄어드는 빛이다.
pub fn switch(out: &mut Vec<Instance>, world: &World, s: &sim::level::Switch, at: Vec3, turn: Quat, color: Vec3, time: f32, (age, light): (Option<f32>, f32)) {
    // 막 맞은 힘. 곧 스러진다.
    let struck = age.map_or(0.0, |age| (-age / 14.0).exp());
    // 0은 꺼진 것이다. 이어 하는 첫 틱에도 켜져 보이지 않게 한다.
    let on = s.on_until >= world.tick.max(1);
    // 바닥에 놓은 것은 바닥에 세우고, 허공의 것은 매단 듯 그 높이에 그린다.
    let tall = match s.kind {
        SwitchKind::Vane => 1.75,
        _ => 1.0,
    };
    let ground = world.level.ground_below(at).filter(|g| g.dist < tall + 1.4);
    let foot = at - Vec3::Y * ground.as_ref().map_or(tall, |g| g.dist);
    // 다닥다닥 붙은 것은 새김돌과 사슬이 서로 뚫으므로 그릇만 나란히 세운다.
    let packed = world.level.switches.iter().any(|o| matches!(o.kind, SwitchKind::Vane | SwitchKind::Basin | SwitchKind::Brazier) && (0.01..2.5).contains(&o.pos.distance(at)));
    let mut rig = Rig::new(out, foot, turn);
    let shape = match s.kind {
        SwitchKind::Vane => VanePost,
        SwitchKind::Basin => WaterBasin,
        _ => FireBowl,
    };
    rig.lucent(shape, Vec3::ZERO, Quat::IDENTITY, if packed { Vec3::new(0.84, 1.0, 0.84) } else { Vec3::ONE }, Vec3::splat(0.75));
    // 문이 아니라 물길을 트는 바람개비는 글자도 바람빛이다.
    let color = if world.level.floor.as_ref().is_some_and(|f| f.steers(s.group)) { hex(0x76ccba) } else { color };
    let element = match s.kind {
        SwitchKind::Vane => Element::Wind,
        SwitchKind::Basin => Element::Water,
        _ => Element::Fire,
    };
    // 같은 색의 글자가 어느 문을 여는지, 가운데의 진이 어느 원소를 기다리는지 알려 준다.
    if !packed {
        rig.lucent(SealRing, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, Vec3::splat(0.75));
        devices::inlay(&mut rig, SealRune, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, color, if on { 1.0 } else { 0.85 + 0.1 * (time * 1.8 + at.x).sin() });
    }
    fx::sigil(rig.out, foot + Vec3::Y * 0.04, if packed { 1.1 } else { 1.9 }, element, if on { 0.95 * light } else { 0.4 });
    fx::sprite(rig.out, foot + Vec3::Y * 0.3, 3.4, (color, if on { 0.5 * light + 0.5 * struck } else { 0.22 }), (0, 0.0, 0.0));
    if ground.is_none() && !packed {
        // 허공의 것은 향로처럼 사슬에 매단다.
        let top = foot + Vec3::Y * 4.6;
        for n in 0..3 {
            let side = turn * Quat::from_rotation_y((n as f32 + 0.5) * TAU / 3.0) * Vec3::Z * 1.12;
            devices::cord(rig.out, CordChain, foot + side, top, 0.8);
        }
        devices::cord(rig.out, CordChain, top, top + Vec3::Y * 9.0, 1.4);
    }
    let seed = (at.x * 7.0 + at.z * 13.0) as i32 as u32;
    match s.kind {
        SwitchKind::Vane => {
            let spin = Quat::from_rotation_z(if on { time * 14.0 - struck * 9.0 } else { (time * 0.8 + at.x).sin() * 0.12 });
            for face in [0.0, PI] {
                let side = Quat::from_rotation_y(face);
                rig.lucent(WindWheel, Vec3::Y * 1.75 + side * Vec3::Z * 0.22, side * spin, Vec3::splat(1.15 + 0.25 * struck), Vec3::ONE);
            }
            if on {
                let hub = foot + Vec3::Y * 1.75;
                fx::swirl(rig.out, hub, turn * Quat::from_rotation_x(FRAC_PI_2), 1.3 + 1.2 * struck, 1.3, 0.7 * light);
                for n in 0..4u32 {
                    // 날 끝에서 뜯겨 나가는 바람 자락
                    let spin = turn * Quat::from_rotation_z(time * 9.0 + n as f32 * TAU / 4.0);
                    fx::trail(rig.out, hub + spin * Vec3::X * 1.2, spin * Vec3::Y, (0.12, 1.5), (hex(0x76ccba), 0.5), n * 23);
                }
            }
        }
        SwitchKind::Basin => {
            let full = if on { 1.0 } else { s.fill as f32 / BASIN as f32 };
            let top = Vec3::Y * (0.62 + 0.40 * full);
            if full > 0.02 {
                rig.material = GLOW;
                let wide = (0.76 + 0.08 * full) * 2.0;
                rig.turned(Cylinder, top, Quat::IDENTITY, Vec3::new(wide, 0.02, wide), hex(0x2c5866));
                rig.out.last_mut().expect("방금 놓았다").form = RUNNING;
            }
            if !on && s.fill > 0 {
                // 차오르는 동안 물이 튄다.
                (0..2).for_each(|n| fx::splash(rig.out, foot + top, 0.9, (seed + n, (time * 1.9 + n as f32 / 2.0).fract())));
            }
            for n in 0..if on { 7 } else { 0 } {
                // 넘친 물이 입술에서 방울져 떨어진다.
                let p = (time * 1.1 + random(seed + n)).fract();
                let way = Quat::from_rotation_y((n as f32 + 0.3 * random(n)) * TAU / 7.0) * Vec3::X;
                fx::sprite(rig.out, foot + way * (1.02 + 0.08 * p) + Vec3::Y * (1.08 - 1.0 * p * p), 0.08, (Vec3::ONE, (1.0 - p) * 3.0), (5, random(n), 0.0));
            }
            if on {
                fx::sprite(rig.out, foot + Vec3::Y * 1.15, 2.6, (hex(0x52a4d4), 0.42 * light + 0.5 * struck), (0, 0.0, 0.0));
                fx::puff(rig.out, foot + Vec3::Y * 1.25, 1.5, hex(COLD) * 0.5, (seed, (time * 0.25).fract()));
            }
        }
        _ if on => {
            fx::embers(rig.out, foot + Vec3::Y * 1.08, 1.2, light, true);
            fx::flame(rig.out, foot + Vec3::Y * 1.0, 1.9 * (light + 0.8 * struck), 1.0, seed);
            fx::sprite(rig.out, foot + Vec3::Y * 1.6, 4.0 + 2.0 * struck, (hex(forms::color(Some(Element::Fire))), 0.45 * light + 0.3 * struck), (0, 0.0, 0.0));
        }
        // 꺼진 숯에서도 불씨를 기다리는 빛이 옅게 난다.
        _ => fx::embers(rig.out, foot + Vec3::Y * 1.07, 1.0, 0.16, true),
    }
}

/// 말뚝, 웅덩이, 회오리, 기름, 날아가는 물과 불, 언 것의 서리.
pub fn draw(out: &mut Vec<Instance>, world: &World, t: f32, time: f32) {
    let Some(floor) = &world.level.floor else { return };
    let tick = world.tick;
    // 구르는 방과 국자의 쇠고리는 `heart`가 그린다.
    let ladle = (floor.place == sim::castle::Place::Heart).then_some(floor.heart.arms.ring);
    for (_, a) in world.level.anchors.iter().enumerate().filter(|(n, _)| Some(*n) != ladle && !floor.heart.cradles.iter().any(|c| c.rings().contains(n)) && !floor.heart.road.rolls.iter().any(|r| r.rings().contains(n))) {
        let ready = a.group.is_none_or(|g| world.level.group_on(g, tick));
        // 딛는 길을 막지 않게 다리 폭의 양옆에 하나씩 세운다.
        let mut rig = Rig::new(out, a.pos, Quat::IDENTITY);
        for (n, z) in [-1.45, 1.45].into_iter().enumerate() {
            rig.lucent(Stake, Vec3::Z * z, Quat::from_rotation_y(n as f32 * 2.0), Vec3::ONE, if ready { Vec3::ONE } else { Vec3::splat(0.45) });
        }
        if ready {
            fx::sigil(out, a.pos + Vec3::Y * 0.06, 2.6, Element::Earth, 0.8 + 0.15 * (time * 2.0).sin());
        }
    }
    for p in &floor.pools {
        let size = Vec3::new(p.wide.x, 0.0, p.wide.y);
        let mut rig = Rig { material: STONE, ..Rig::new(out, p.top, Quat::IDENTITY) };
        // 물이 찰 자리를 두른 갓돌
        for side in [-1.0, 1.0] {
            rig.turned(Box, Vec3::new(0.0, 0.02, side * (size.z / 2.0 + 0.14)), Quat::IDENTITY, Vec3::new(size.x + 0.56, 0.16, 0.28), hex(0x7c868c));
            rig.turned(Box, Vec3::new(side * (size.x / 2.0 + 0.14), 0.02, 0.0), Quat::IDENTITY, Vec3::new(0.28, 0.16, size.z), hex(0x7c868c));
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
        if !world.place().remade() {
            fx::floor(out, at + Vec3::Y * 0.06, WHIRL_RADIUS * 2.6 * grown, (color, 0.55), (3, 0.0));
        }
        fx::bulk(out, (Bulk::Twister, Style::Of(Element::Wind)), at + Vec3::Y * (tall / 2.0 + 0.03), Quat::IDENTITY, Vec3::new(wide, tall, wide), 0.75, (w.born, 0.0));
        let mut rig = Rig::new(out, at, Quat::IDENTITY);
        // 감겨 오르는 돌조각과 마른 잎
        for n in 0..14 {
            let up = (time * 0.7 + n as f32 / 14.0).fract();
            let turn = Quat::from_rotation_y(-time * 7.0 + n as f32 * TAU / 3.5);
            let (shape, size, color) = if n % 3 == 0 { (Rock, 0.13, 0x4a443f) } else { (Petal, 0.24, [0x57503a, 0x2f3a34][n % 2]) };
            rig.turned(shape, turn * Vec3::X * wide / 2.0 * (0.4 + 0.55 * up) + Vec3::Y * (0.2 + up * tall), turn * Quat::from_rotation_x(time * 6.0 + n as f32), Vec3::splat(size * grown * (up * 6.0).min(1.0).min((1.0 - up) * 6.0)), hex(color));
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
        out.push(instance(Ball, at + Vec3::X * shake, Quat::IDENTITY, Vec3::splat(size), Vec4::new(0.34, 0.52, 0.62, 0.50), BUBBLE));
        for n in 0..16u32 {
            let turn = Quat::from_rotation_y(n as f32 * 2.4) * Quat::from_rotation_z(-1.0 + 2.0 * random(n + 11));
            let long = size * (0.22 + 0.16 * random(n + 31));
            let way = turn * Vec3::X;
            let shard = Vec3::new(size * 0.12, long, size * 0.12);
            out.push(instance(Splinter, at + way * size * 0.44 + Vec3::X * shake, Quat::from_rotation_arc(Vec3::Y, way), shard, hex(0x86aec2).extend(1.0), CRYSTAL));
        }
        // 언 것에서 찬 김이 가라앉는다.
        for n in 0..3u32 {
            let p = (time * 0.45 + n as f32 / 3.0).fract();
            let side = Quat::from_rotation_y(n as f32 * 2.1 + size) * Vec3::X * size * 0.4;
            fx::sprite(out, at + side * (1.0 + 0.5 * p) - Vec3::Y * size * (0.1 + 0.4 * p), size * (0.6 + 0.4 * p), (hex(COLD), 0.30 * (p * PI).sin()), (11, random(n), p * 0.6));
        }
    };
    for m in floor.movers.iter().filter(|m| m.frost.holds(tick)) {
        let b = &world.level.blocks[m.block];
        let mut rig = Rig::new(out, b.center, b.rot);
        devices::ice(&mut rig, b.half + 0.07, SOLID);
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
    let mut gone = 0.0;
    for n in 0..PARTS {
        let (a, b) = (at(n as f32 / PARTS as f32), at((n + 1) as f32 / PARTS as f32));
        // 토막의 이음매가 벌어지지 않게 조금 겹치고, 지나온 길이를 넘겨 물결이 이어지게 한다. 32는 셰이더와 같다.
        let lap = (b - a).normalize_or_zero() * 0.2;
        let wide = 0.17 + 0.13 * (n + 1) as f32 / PARTS as f32;
        fx::streak(out, (Bulk::Beam, Style::Of(Element::Water)), a - lap, b + lap, wide, (1.0, gone / 32.0));
        gone += (b - a).length();
    }
    for n in 0..12 {
        let p = (time * 2.6 + n as f32 / 12.0).fract();
        let side = Vec3::new(random(n) - 0.5, random(n + 20) - 0.7, random(n + 40) - 0.5) * 0.9;
        fx::sprite(out, at(p) + side * p, 0.10 + 0.12 * random(n + 60), (Vec3::ONE, 0.8), (5, random(n), 0.0));
    }
    for n in 0..3 {
        let p = (time * 2.2 + n as f32 / 3.0).fract();
        fx::splash(out, to - Vec3::Y * 0.3, 1.7, (seed * 5 + n, p));
        fx::puff(out, to + Vec3::Y * 0.2, 1.8, hex(COLD), (seed * 5 + n + 9, p));
    }
}

/// 물안개와 찬 김의 빛깔.
const COLD: u32 = 0xd3e4ec;

/// 앞으로 벌어지며 밀려가는 바람. 눌린 공기의 앞머리가 바닥의 먼지와 돌조각을 쓸고 간다.
fn gust(out: &mut Vec<Instance>, from: Vec3, way: Vec3, age: f32) {
    let far = 1.0 - (1.0 - age).powi(2);
    let left = (1.0 - age).powf(0.7);
    let across = Vec3::Y.cross(way);
    let head = 0.8 + far * 6.6;
    for (n, side) in [0.0, -1.0, 1.0].into_iter().enumerate() {
        let size = if n == 0 { 1.9 + 1.5 * far } else { 1.2 + 1.0 * far };
        let at = from + way * (head - n.min(1) as f32 * 0.9) + across * side * (0.3 + 1.3 * far) + Vec3::Y * 0.15;
        // 처음에는 쏜 사람을 감싸지 않게 짧다.
        let long = size * (1.0 + 0.9 * far);
        fx::bulk(out, (Bulk::Missile, Style::Of(Element::Wind)), at - way * (long - size) / 2.0, Quat::from_rotation_arc(Vec3::NEG_Z, way), Vec3::new(size, size, long), left * 0.85, (n as u32 * 70, 0.0));
    }
    // 앞머리를 감아 도는 바람의 활이 벌어지며 풀린다.
    fx::bulk(out, (Bulk::Orbit, Style::Of(Element::Wind)), from + way * head + Vec3::Y * 0.15, Quat::IDENTITY, Vec3::splat(2.6 + 2.6 * far), 1.0, (90, age.max(0.01)));
    for n in 0..12u32 {
        // 지나간 자리마다 먼지가 일었다 가라앉는다.
        let spot = (n as f32 + random(n)) / 12.0;
        let p = (age - spot * 0.45) / 0.55;
        if p > 0.0 && p < 1.0 {
            let at = from + way * spot * 7.0 * (1.0 + 0.2 * p) + across * (random(n + 9) - 0.5) * (0.8 + spot * 3.2) + Vec3::Y * (0.5 * p - 0.45);
            fx::puff(out, at, 1.3 + 1.1 * spot, hex(0xb3aba0), (n * 13, p));
        }
    }
    for n in 0..9u32 {
        let lean = Quat::from_rotation_y((random(n) - 0.5) * 1.0) * way;
        let at = from + lean * far * (3.5 + 4.5 * random(n + 9)) + Vec3::Y * (random(n + 30) * 1.2 - 0.4 + (age * PI).sin() * 0.4);
        let turn = Quat::from_rotation_y(n as f32 + age * 14.0) * Quat::from_rotation_x(age * 19.0);
        let (shape, size) = if n % 2 == 0 { (Rock, 0.10) } else { (Petal, 0.20) };
        out.push(instance(shape, at, turn, Vec3::splat(size * left), hex([0x4a443f, 0x57503a][n as usize % 2]).extend(1.0), PLAIN));
    }
}

/// 얼리는 숨과 날아가는 불씨.
fn trail(out: &mut Vec<Instance>, tr: &Trail, tick: u32, t: f32) {
    let age = ((tick - tr.tick) as f32 + t) / Trail::TICKS as f32;
    let way = tr.to - tr.from;
    match tr.spell {
        Spell::Frost => {
            // 저주받은 냉기의 심이 번쩍이고 나면, 그 길을 따라 찬 김과 얼음 조각이 남는다.
            fx::streak(out, (Bulk::Beam, Style::Tint(hex(0x8fd0ee))), tr.from, tr.to, 0.20, ((1.0 - age * 2.2).max(0.0), 1.0));
            let turn = Quat::from_rotation_arc(Vec3::X, way.normalize_or(Vec3::X));
            for n in 0..26u32 {
                let along = (n as f32 + random(n + 60)) / 26.0;
                let p = (age * 1.25 - along * 0.25).clamp(0.0, 1.0);
                let side = turn * Quat::from_rotation_x(n as f32 * 2.4) * Vec3::Y;
                let at = tr.from + way * along + side * (0.08 + 0.35 * p) - Vec3::Y * 0.5 * p * p;
                if n % 2 == 0 {
                    fx::puff(out, at, 1.2 + 1.1 * along, hex(COLD), (tr.tick + n, p.min(0.99)));
                } else {
                    let long = (0.45 + 0.45 * random(n)) * (1.0 - p).sqrt();
                    let lean = Quat::from_rotation_arc(Vec3::Y, (way.normalize_or(Vec3::X) + side * 0.5).normalize());
                    out.push(instance(Rock, at, lean, Vec3::new(0.11, long, 0.09) * (1.0 - p * p), hex(0x9fb4be).extend(1.0), CRYSTAL));
                }
            }
            // 닿은 자리에서 얼음이 가시처럼 돋는다.
            let grown = (age * 5.0).min(1.0) * (1.0 - age).sqrt();
            for n in 0..9u32 {
                let out_ = Quat::from_rotation_y(n as f32 * 2.4) * Vec3::new(1.0, 0.3 + random(n + 5), 0.0).normalize();
                let long = (0.35 + 0.45 * random(n + 70)) * grown;
                out.push(instance(Rock, tr.to + out_ * long * 0.4, Quat::from_rotation_arc(Vec3::Y, out_), Vec3::new(0.12 * grown, long, 0.12 * grown), hex(0x9fb4be).extend(1.0), CRYSTAL));
            }
            fx::bulk(out, (Bulk::Blast, Style::Tint(hex(0x8fd0ee))), tr.to, Quat::IDENTITY, Vec3::splat(2.2), 1.0, (tr.tick.wrapping_mul(37), age));
            fx::bulk(out, (Bulk::Orbit, Style::Tint(hex(0x8fd0ee))), tr.to, Quat::IDENTITY, Vec3::splat(1.6 + 1.4 * age), 1.0, (tr.tick.wrapping_mul(53), age.max(0.01)));
        }
        _ => {
            // 맞는 것은 바로이고, 불덩이는 눈으로 좇을 만큼만 난다.
            let gone = (age * 2.6).min(1.0);
            if gone < 1.0 {
                let at = tr.from + way * gone;
                fx::missile(out, Style::Of(Element::Fire), at, way, 0.34, (tr.tick, 0.0));
                fx::sprite(out, at, 2.4, (Vec3::new(1.0, 0.36, 0.08), 0.5), (0, 0.0, 0.0));
            } else {
                let p = (age - 1.0 / 2.6) * 2.6 / 1.6;
                fx::sparks(out, tr.to, (age - 1.0 / 2.6) * Trail::TICKS as f32, (22, 6.0), tr.tick);
                fx::bulk(out, (Bulk::Blast, Style::Of(Element::Fire)), tr.to, Quat::IDENTITY, Vec3::splat(2.6), 1.0, (tr.tick.wrapping_mul(37), p));
                fx::bulk(out, (Bulk::Orbit, Style::Of(Element::Fire)), tr.to, Quat::IDENTITY, Vec3::splat(1.8 + 1.4 * p), 1.0, (tr.tick.wrapping_mul(53), p.max(0.01)));
            }
            // 지나온 길에 그을음이 남아 흩어진다.
            for n in 0..7u32 {
                let along = (n as f32 + 0.5) / 7.0;
                let p = age - along / 2.6;
                if p > 0.0 && p < 1.0 {
                    fx::puff(out, tr.from + way * along + Vec3::Y * 0.5 * p, 0.7, hex(0x6b615c), (tr.tick + n, p));
                }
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
        // 혼자거나 짝이 쉬면 짝의 스킬이 들을 자리도 보여 준다.
        let both = [spell, Spell::of(spell.element(), 1 - i)];
        for spell in &both[..if world.covers(i) { 2 } else { 1 }] {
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
        fx::rubble(out, p.foot, age, (18, 0.28), 0x6e6258, p.born);
        fx::burst(out, p.foot, PILLAR_HALF.x * 3.8, 0xa3917e, (p.born, age / 44.0));
        // 솟은 자리의 바닥은 갈라져 있고, 먼지가 발치에 낮게 깔린다.
        for n in 0..5u32 {
            let q = age / 70.0 - n as f32 * 0.03;
            if q > 0.0 && q < 1.0 {
                let way = Quat::from_rotation_y(n as f32 * TAU / 5.0) * Vec3::X * PILLAR_HALF.x * (1.0 + 0.9 * q);
                fx::puff(out, p.foot + way + Vec3::Y * 0.4, 2.0, hex(0xa3917e), (p.born + n, q));
            }
        }
    }
}
