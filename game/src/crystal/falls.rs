//! 계단 폭포: 달빛 등과 거울, 폭포와 언 빛, 떠다니는 연잎, 눈을 뜨면 입을 벌리는 두 외눈의 얼굴, 물미끄럼.
//!
//! 손대는 거울은 놋쇠와 붉은 손잡이, 빛은 흰 달빛, 눈과 문은 같은 물빛이다. 그 밖의 것은 모두 물에 젖은 잿빛 돌이다.

use glam::{Quat, Vec3};
use sim::World;
use sim::crystal::falls::{BANK, BASIN, CROSSED, DECK, DOOR, EYES, FALL, FAR, GATES, ISLES, LEDGE, MIRRORS, NEAR, OPENED, SHELVES, SLUICE, SOURCES, SPLASH, STAIRS, STELE, STONES, TERRACE, pupil, slope, spot};
use sim::crystal::floor::FALLS;
use sim::crystal::light::{self, AFTERGLOW, cue};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::STONES as CUT;
use super::light::{FROST, SIGHT, eyeball, mirror};
use crate::dressing::gothic;
use crate::forms::tinted;
use crate::fx;
use crate::models::{Rig, hex, instance, random};
use crate::render::{CRYSTAL, BRICK, GLOW, Instance, LUCENT, PILLAR, PLAIN};
use crate::shapes::Shape::{self, *};

/// 물빛. 단단한 돌보다 어둡고 푸르다.
const DEEP: u32 = 0x3f8f98;
/// 언 폭포의 문이 물을 막는 높이.
const ROOF: f32 = DECK + 5.6;
/// 골짜기 바닥에 고인 물의 높이. 떨어진 사람을 받는 높이 바로 밑이다.
const POOLS: [f32; 2] = [15.2, 10.2];
/// 벽의 사자 머리와 거기서 쏟아지는 물: 서쪽인지, 입의 높이, z, 물이 닿는 높이. 다리와 디딤돌의 위는 비킨다.
const SPOUTS: [(bool, f32, f32, f32); 7] = [
    (true, 33.0, -54.5, POOLS[0]),
    (false, 34.5, -62.5, POOLS[0]),
    (true, 27.5, -21.0, POOLS[0]),
    (false, 26.5, -24.0, POOLS[0]),
    (true, 25.0, 4.5, POOLS[1]),
    (false, 25.5, 0.0, POOLS[1]),
    (false, 23.5, 7.5, POOLS[1]),
];

pub fn stone(out: &mut Vec<Instance>, shape: Shape, at: Vec3, turn: Quat, shade: f32) {
    out.push(instance(shape, at, turn, Vec3::ONE, (hex(super::THEME.trim) * shade).extend(1.0), BRICK));
}

/// 두 얼굴은 북쪽을 본다.
fn faced() -> Quat {
    Quat::from_rotation_y(PI)
}

/// 움직이지 않는 것.
pub fn decor(out: &mut Vec<Instance>) {
    let v = |x: f32, y: f32, z: f32| spot(Vec3::new(x, y, z));
    for (shape, at) in [(FallBasin, BASIN.0), (FallTerrace, TERRACE.0), (FallDeck, NEAR.0), (FallLanding, FAR.0), (FallLedge, LEDGE.0), (FallLanding, BANK.0)] {
        stone(out, shape, spot(at), Quat::IDENTITY, 1.9);
    }
    stone(out, FallSluice, v(0.0, DECK, (FALL[0] + FALL[1]) / 2.0), Quat::IDENTITY, 1.7);
    STAIRS.iter().for_each(|&foot| stone(out, FallStair, spot(foot), Quat::IDENTITY, 1.9));
    stone(out, FallShelf, spot(SHELVES[0]), faced(), 1.9);
    stone(out, FallShelf, spot(SHELVES[1]), Quat::IDENTITY, 1.9);
    stone(out, FallStele, spot(STELE), Quat::IDENTITY, 2.0);
    for source in SOURCES {
        stone(out, FallLantern, spot(source) - Vec3::Y * 3.9, Quat::IDENTITY, 2.0);
    }
    MIRRORS[..4].iter().for_each(|&foot| stone(out, FallMirrorBase, spot(foot), Quat::IDENTITY, 2.0));
    for (n, [x, z]) in ISLES.into_iter().enumerate() {
        stone(out, FallIsle, v(x, slope(z), z), Quat::from_rotation_y(n as f32 * FRAC_PI_2), 1.8);
    }
    for (y, z) in GATES {
        stone(out, FallGateWall, v(0.0, y, z), Quat::IDENTITY, 1.7);
        // 문 양옆의 창. 앞뒤가 다 보인다.
        for (n, x) in [3.0, 8.0, 20.1, 25.1].into_iter().enumerate() {
            for side in [-1.0f32, 1.0] {
                let turn = if side < 0.0 { faced() } else { Quat::IDENTITY };
                gothic::window(out, v(x, y + 2.6, z + side * 0.46), turn, [1.7, 4.2], CUT, Some(hex(super::PANES[n % 3]) * 0.8));
            }
        }
    }
    let mut rig = Rig::new(out, Vec3::ZERO, Quat::IDENTITY);
    for (west, y, z, _) in SPOUTS {
        let turn = Quat::from_rotation_y(if west { FRAC_PI_2 } else { -FRAC_PI_2 });
        super::piece(&mut rig, LionSpout, v(if west { 0.06 } else { 27.94 }, y, z), turn, Vec3::splat(1.5), Vec3::ONE);
    }
    // 둘째 문 뒤에서 솟아 물미끄럼으로 흐르는 물
    for x in [5.5, 22.6] {
        super::piece(&mut rig, LionSpout, v(x, 20.6, GATES[1].1 + 0.5), Quat::IDENTITY, Vec3::splat(1.3), Vec3::ONE);
    }
}

/// 움직이는 것과 빛나는 것.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, _t: f32) {
    let (base, lamps) = light::of(world, FALLS);
    let slid = |group: usize| world.level.gates.iter().find(|g| g.group == group).map_or(0.0, |g| g.t);
    let bridge = slid(CROSSED);

    // 다리의 돌은 제 상자를 따라 솟는다.
    for (g, [_, _, turn]) in world.level.gates.iter().filter(|g| g.group == CROSSED).zip(STONES) {
        let b = &world.level.blocks[g.block];
        if bridge > 0.0 {
            stone(out, FallStone, b.center + Vec3::Y * b.half.y, Quat::from_rotation_y(turn.to_radians()), 1.9);
        }
    }
    let done = |group: usize| world.level.switches.iter().any(|s| s.group == group && s.on_until == u32::MAX);
    for (n, lamp) in lamps.iter().enumerate() {
        if let Some((block, _)) = lamp.ride {
            let b = &world.level.blocks[block];
            stone(out, FallLily, b.center + Vec3::Y * b.half.y, Quat::IDENTITY, 2.0);
            stone(out, FallMirrorBase, lamp.foot, Quat::IDENTITY, 2.0);
            // 연잎이 끌고 가는 물결
            fx::floor(out, (b.center).with_y(POOLS[1] + 0.12), 9.0, (hex(0xa8d4da), 0.35), (3, 0.0));
        }
        let over = done(if n == 0 { usize::MAX } else { EYES[n / 3] }) || n == 0 && lamp.ice.as_ref().is_some_and(|ice| ice.until == u32::MAX);
        mirror(out, world, lamp, lamp.feed.map(|k| lamps[k - base].glass()), over, time);
    }
    for (n, group) in EYES.into_iter().enumerate() {
        eye(out, world, n, slid(group), time);
    }
    falls(out, world, time, 1.0 - bridge);
    water(out, time);
}

/// `n`번째 문의 눈. 남은 시간만큼 뜨여 있다가 천천히 감긴다. 눈이 뜨이면 그 빛이 입으로 흘러내려 문이 벌어진다.
fn eye(out: &mut Vec<Instance>, world: &World, n: usize, gate: f32, time: f32) {
    let sight = hex(SIGHT);
    let left = world.level.switches.iter().find(|s| s.group == EYES[n]).map_or(0.0, |s| if s.on_until == u32::MAX { 1.0 } else { s.on_until.saturating_sub(world.tick) as f32 / AFTERGLOW[usize::from(!world.solo())] as f32 }).min(1.0);
    let wake = eyeball(out, pupil(n) + Vec3::Z * 0.42, faced(), 1.5, left, time);
    // 뺨을 타고 입가로 내리는 눈물 자국의 수정. 눈이 뜨이면 빛이 문 쪽으로 달린다.
    let (y, z) = GATES[n];
    for side in [-1.0f32, 1.0] {
        for k in 0..6 {
            let far = k as f32 / 5.0;
            let bead = spot(Vec3::new(14.0 + side * (1.35 + 1.75 * (far * FRAC_PI_2).sin()), y + 5.7 - 3.6 * far * far, z - 1.76 + 0.14 * far));
            let glint = (1.0 - ((far * 0.8 - time * 0.9).rem_euclid(1.0) * 4.0).min(1.0)) * wake;
            let color = hex(0x1d4a5c).lerp(sight * 1.25, wake) + sight * glint * 1.4;
            out.push(instance(Gem, bead, Quat::from_rotation_z(side * (1.0 - far) * 1.1), Vec3::new(0.22, 0.52, 0.22), color.extend(1.0), GLOW));
        }
    }
    if gate > 0.0 {
        let door = spot(Vec3::new((DOOR.0[0] + DOOR.0[1]) / 2.0, y + 0.08, z));
        fx::floor(out, door, 5.6, (sight, 0.6 * gate), (3, 0.0));
        fx::sprite(out, door + Vec3::new(0.0, 2.0, 0.6), 5.0, (sight, 0.35 * gate), (0, 0.0, 0.0));
    }
}

/// 떨어지는 물 한 장. `top`은 위쪽 가운데고 +z로 `turn`을 본다.
pub fn sheet(out: &mut Vec<Instance>, top: Vec3, turn: Quat, [wide, tall]: [f32; 2], strength: f32, seed: u32) {
    let size = Vec3::new(wide, tall, 0.01);
    fx::light(out, Box, top - Vec3::Y * tall / 2.0, turn, size, (hex(DEEP), strength), (PILLAR, tinted(4, seed * 37 % 256, 0.62 + 0.3 * random(seed))));
}

/// 덮고 흐르는 물. `turn`의 +z가 위고 -y가 흘러가는 쪽이다. 떨어지는 물보다 어두워 사람과 단이 먼저 보인다.
pub fn stream(out: &mut Vec<Instance>, at: Vec3, turn: Quat, [wide, long]: [f32; 2], pace: f32, kind: u32) {
    fx::light(out, Box, at, turn, Vec3::new(wide, long, 0.01), (hex(DEEP) * 0.5, 1.0), (PILLAR, tinted(kind, 0, pace)));
}

/// 폭포와 물보라. 언 빛 위에서는 물이 얼어 문처럼 갈라진다. `flow`는 남은 물이다.
fn falls(out: &mut Vec<Instance>, world: &World, time: f32, flow: f32) {
    if flow <= 0.0 {
        return;
    }
    let middle = (FALL[0] + FALL[1]) / 2.0;
    let lamp = &light::of(world, FALLS).1[1];
    let gap = lamp.ice.as_ref().and_then(|ice| {
        let line = ice.to - ice.from;
        let far = (spot(Vec3::Z * middle).z - ice.from.z) / line.z;
        (line.z > 0.5 && (0.0..1.0).contains(&far)).then(|| (ice, ice.from + line * far, line))
    });
    // 물이 그칠 때는 위에서부터 끊겨 떨어진다.
    let (foot, top) = (POOLS[0], SLUICE + 2.1);
    let top = foot + (top - foot) * flow;
    // 물목마다 굵은 물줄기 하나가 턱을 넘고, 그 뒤로 새는 물이 겹친다. 문의 얼굴이 비쳐야 하는 가운데는 성기다.
    for k in 0..21 {
        let (n, layer) = (k / 3, k % 3);
        let thin = (2..4).contains(&n);
        // 가운데의 양옆은 얼굴에서 비켜선다.
        let aside = match n { 1 => -1.1, 4 => 1.3, _ => 0.0 };
        let x = 4.0 * n as f32 + 2.0 + aside + if layer == 0 { 0.0 } else { (random(k) - 0.5) * 2.0 };
        if thin && layer == 1 {
            continue;
        }
        let at = spot(Vec3::new(x, 0.0, FALL[0] - 0.75 + layer as f32 * 1.6 + random(k + 5) * 0.4));
        let low = gap.as_ref().filter(|(_, c, _)| (c.x - at.x).abs() < 3.6).map_or(foot, |_| ROOF);
        let high = top - if layer == 0 { 0.0 } else { 1.4 + random(k + 70) * 0.9 };
        if high - low < 0.6 {
            continue;
        }
        let wide = [2.7, 3.2, 3.8][layer as usize] * (0.8 + random(k + 9) * 0.4);
        let strength = if !thin { 0.9 } else if layer == 0 { 0.42 } else { 0.22 };
        sheet(out, at.with_y(high), Quat::IDENTITY, [wide, high - low], strength, k + 40);
        sheet(out, at.with_y(high), faced(), [wide, high - low], strength, k);
        if layer != 1 {
            fx::puff(out, at.with_y(low + 0.5), if low > DECK { 1.7 } else { 4.6 }, hex(0xa8ccd2) * 0.7, (k * 7, (time * 0.7 + random(k + 30)).fract()));
        }
    }
    if let Some((ice, at, line)) = gap {
        let grown = ((world.tick - ice.born.min(world.tick)) as f32 / 14.0).min(1.0);
        let turn = Quat::from_rotation_y(line.x.atan2(line.z));
        let size = Vec3::new(1.0, 0.25 + 0.75 * grown, 1.0);
        out.push(Instance { form: LUCENT, ..instance(FallIcicles, at, turn, size, hex(0xd8f2ff).extend(1.0), PLAIN) });
        fx::sprite(out, at + Vec3::Y * 2.4, 5.0, (hex(FROST), 0.18), (0, 0.0, 0.0));
    }
}

/// 늘 흐르는 물: 벽의 물줄기와 골짜기에 고인 물, 물미끄럼과 연못.
fn water(out: &mut Vec<Instance>, time: f32) {
    let v = |x: f32, y: f32, z: f32| spot(Vec3::new(x, y, z));
    let flat = Quat::from_rotation_x(-FRAC_PI_2);
    for (n, (west, y, z, foot)) in SPOUTS.into_iter().enumerate() {
        let turn = Quat::from_rotation_y(if west { FRAC_PI_2 } else { -FRAC_PI_2 });
        let out_of = turn * Vec3::Z;
        for (k, (wide, far)) in [(1.5, 0.75), (1.0, 1.0)].into_iter().enumerate() {
            sheet(out, v(if west { 0.0 } else { 28.0 }, y - 0.1, z) + out_of * far, turn, [wide, y - foot], 0.95, (n * 2 + k + 80) as u32);
        }
        fx::puff(out, v(if west { 1.2 } else { 26.8 }, foot + 0.4, z), 2.8, hex(0xa8ccd2) * 0.7, (n as u32 * 13, (time * 0.8 + random(n as u32)).fract()));
    }
    // 고인 물은 폭포에서 남쪽 단 밑으로 흘러 나간다.
    for (y, from, to) in [(POOLS[0], -67.0, -15.4), (POOLS[1], -14.6, 14.6)] {
        stream(out, v(14.0, y, (from + to) / 2.0), flat, [28.4, to - from], 0.12, 5);
    }
    for k in 0..22 {
        let near = k < 16;
        let z = if near { -65.0 + random(k * 3 + 2) * 46.0 } else { -4.0 + random(k * 3 + 2) * 12.0 };
        let at = v(random(k * 3) * 28.0, POOLS[usize::from(!near)] + 0.6 + random(k * 3 + 1) * 1.4, z);
        fx::puff(out, at, 6.5, hex(0x7fa4ac) * 0.42, (k * 11, (time * 0.16 + random(k + 60)).fract()));
    }
    // 둘째 문 뒤의 두 샘이 넓은 물미끄럼이 되어 연못까지 달린다.
    let foot = GATES[1].0;
    for (k, x) in [5.5, 22.6].into_iter().enumerate() {
        sheet(out, v(x, 20.6, GATES[1].1 + 1.35), Quat::IDENTITY, [1.5, 20.6 - foot], 0.95, 100 + k as u32);
        fx::puff(out, v(x, foot + 0.3, GATES[1].1 + 1.5), 2.0, hex(0xa8ccd2) * 0.7, (k as u32 * 17, (time * 0.9 + k as f32 * 0.5).fract()));
    }
    stream(out, v(14.0, foot + 0.05, 18.1), flat, [26.0, 4.4], 0.35, 5);
    let lean = Quat::from_rotation_x((16.0f32 / 40.0).atan()) * flat;
    stream(out, v(14.0, slope(40.0) + 0.06, 40.0), lean, [25.0, 43.2], 0.9, 5);
    for (n, [x, z]) in ISLES.into_iter().enumerate() {
        // 물살이 밑동에 부딪쳐 희게 갈라진다.
        for k in 0..2 {
            fx::puff(out, v(x + k as f32 - 0.5, slope(z - 1.2) + 0.25, z - 1.2), 1.5, hex(0xbfdce0) * 0.8, ((n * 2 + k) as u32 * 19, (time * 1.3 + 0.5 * k as f32 + random(n as u32)).fract()));
        }
    }
    // 다 내려온 물은 바닥에 둥글게 퍼져 스러진다. 북쪽 절반은 비탈 밑에 묻힌다.
    stream(out, v(14.0, 0.05, 60.0), flat, [26.5, 9.0], 0.35, 6);
    stream(out, v(6.5, 0.06, 71.0), flat, [9.0, 11.0], 0.05, 6);
}

/// `sim::crystal::light::cue`의 차례에 폭포의 둘이 이어진다.
pub fn bloom(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    let p = age / 40.0;
    let run = (p < 1.0).then_some(p);
    if run.is_none() {
        return;
    }
    match n {
        cue::FREEZE => {
            fx::impact(out, at, 2.6, FROST, run, seed);
            fx::rising(out, at, FROST, run, (14, 1.6), seed);
        }
        cue::SHATTER => {
            fx::burst(out, at, 3.4, FROST, (seed, p));
            for k in 0..10 {
                let turn = Quat::from_rotation_y(k as f32 * TAU / 10.0 + random(seed + k));
                let to = turn * Vec3::X * (0.8 + 2.4 * random(seed + k * 3)) * p.sqrt() + Vec3::Y * (1.2 * p - 5.0 * p * p);
                out.push(instance(Gem, at + to, turn * Quat::from_rotation_z(p * 7.0 + k as f32), Vec3::new(0.16, 0.5, 0.16) * (1.0 - p), hex(FROST).extend(1.0), CRYSTAL));
                fx::sprite(out, at + to, 0.35, (hex(FROST), 1.0 - p), (1, random(seed + k), 0.0));
            }
        }
        cue::EYE => {
            fx::impact(out, at - Vec3::Z * 0.6, 4.2, SIGHT, run, seed);
            fx::sprite(out, at - Vec3::Z * 0.6, 7.0 * p.sqrt(), (hex(SIGHT), (1.0 - p) * 0.5), (0, 0.0, 0.0));
        }
        cue::GRIP => fx::impact(out, at, 1.1, 0xffb860, run, seed),
        SPLASH => fx::splash(out, at, 2.8, (seed, p)),
        OPENED => {
            for k in 0..8 {
                let off = Vec3::new((k as f32 - 3.5) * 1.4, -1.0 + 1.6 * p, (random(seed + k) - 0.5) * 6.0);
                fx::puff(out, at + off, 3.4, hex(0xb8d4da) * 0.8, (seed + k, p));
            }
        }
        _ => {}
    }
}
