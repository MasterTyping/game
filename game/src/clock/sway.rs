//! 추의 방의 그림: 큰 시계판 앞을 가로지르는 추와, 폭을 재는 눈금 활과, 추가 치는 징과, 굽은 회랑의 큰 톱니. 자리는 모두 `sim::clock::sway`의 수에서 잰다.

use glam::{Quat, Vec3};
use sim::World;
use sim::clock::arbor::COCKED;
use sim::clock::sway::{ARM, CAR_HALF, DAIS, GAP, GONG, GREAT, TOCK, VAST, WIDE, eastward, landed};
use sim::clock::{PENDULUM, SPANS};
use std::f32::consts::{PI, TAU};

use super::court::{flow, key};
use super::{THEME, at, dial, hand};
use crate::dressing::gothic;
use crate::fx;
use crate::hud::COLORS;
use crate::models::{Rig, hex};
use crate::render::{BRICK, GLOW, Instance, PLAIN};
use crate::shapes::Shape::*;

const MIDDLE: f32 = (GAP[0] + GAP[1]) / 2.0;
/// 북쪽 벽의 큰 시계판의 가운데 높이와 지름.
const FACE: (f32, f32) = (13.5, 25.0);
/// 눈금 활이 걸린 깊이와, 등이 놓인 반지름.
const GAUGE: (f32, f32) = (-4.6, 19.8);
/// 두 뭍에서 두 사람의 열쇠가 선 자리. 추를 붙드는 것은 하나이고 어느 쪽 뭍에서나 닿는다.
pub const KEYS: [[f32; 2]; 2] = [[90.8, 95.2], [132.8, 137.2]];
const GOLD: u32 = 0xffc865;
/// 회랑의 큰 톱니의 가운데.
const ESCAPE: Vec3 = Vec3::new(DAIS[1].0 + 9.0, 10.6, -6.3);

pub fn decor(out: &mut Vec<Instance>) {
    let west = SPANS[PENDULUM][0];
    let mut rig = Rig::new(out, Vec3::X * west, Quat::IDENTITY);
    let north = VAST[0];
    let stone = hex(THEME.trim);
    dial(&mut rig, Vec3::new(MIDDLE, FACE.0, north + 0.55), FACE.1, Quat::IDENTITY);
    rig.material = BRICK;
    for x in [GAP[0] + 0.4, GAP[1] - 0.4] {
        rig.turned(NavePier, Vec3::new(x, -8.0, north + 1.0), Quat::IDENTITY, Vec3::new(1.1, 2.3, 1.1), stone * 0.9);
    }
    // 열쇠를 받친 기둥
    for x in KEYS.into_iter().flatten() {
        rig.turned(CogJamb, Vec3::new(x, 0.0, -7.6), Quat::IDENTITY, Vec3::new(1.0, 0.42, 1.0), stone);
    }
    // 톱니 회랑의 단을 지키는 석상
    for (x, z, turn) in [(DAIS[1].0 + 1.0, 9.6, PI * 0.85), (DAIS[2].0 - 1.0, 9.6, -PI * 0.85)] {
        rig.turned(HoodedStatue, Vec3::new(x, 0.0, z), Quat::from_rotation_y(turn), Vec3::splat(1.5), stone);
    }
    rig.material = PLAIN;
    // 추의 축을 받치는 두 들보
    let top = pivot();
    for z in [-3.0, 3.0] {
        for k in 0..11 {
            rig.turned(SwayTruss, Vec3::new(GREAT[0] + k as f32 * 5.0, top - 0.2, z), Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
        }
    }
    rig.turned(SwayGauge, Vec3::new(MIDDLE, top, GAUGE.0), Quat::IDENTITY, Vec3::ONE, Vec3::splat(0.8));
    rig.turned(SwayGong, Vec3::new(GONG.x, GONG.y, 0.0), Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    for x in [GREAT[0] + 0.9, GREAT[1] - 1.2] {
        gothic::lamp(rig.out, Vec3::new(west + x, 3.6, north + 0.1), Quat::IDENTITY, 0.0, 0xff9a3c);
    }
}

/// 추를 매단 축의 높이.
fn pivot() -> f32 {
    ARM * (((GAP[1] - GAP[0]) / 2.0 - CAR_HALF - 0.4) / ARM).asin().cos()
}

pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let Some(floor) = &world.level.floor else { return };
    let sway = &floor.clock.sway;
    let m = &floor.movers[sway.car];
    let Some(arm) = &m.arm else { return };
    let west = SPANS[PENDULUM][0];
    let v = |x: f32, y: f32, z: f32| Vec3::new(west + x, y, z);
    let done = world.level.group_on(TOCK, world.tick);
    let block = &world.level.blocks[m.block];
    let car = block.center + Vec3::Y * block.half.y;
    let rod = car - arm.pivot;
    let turn = Quat::from_rotation_arc(Vec3::NEG_Y, rod.normalize());
    let since = world.tick.saturating_sub(sway.struck) as f32;
    let all = landed(world);
    let ready = all && !done && sway.power >= WIDE;
    let here = world.room() == Some(PENDULUM);
    let mut rig = Rig::new(out, arm.pivot, Quat::IDENTITY);
    rig.turned(SwayArm, Vec3::ZERO, turn, Vec3::ONE, Vec3::ONE);
    // 축에 물린 두 톱니. 추가 흔들리는 만큼 되감긴다.
    for (z, wide, metal) in [(-2.4, 9.0, 0), (2.4, 6.4, 1)] {
        super::gear(&mut rig, Vec3::Z * z, Quat::from_rotation_z(turn.to_scaled_axis().z * 2.0), wide, metal);
    }
    let clamp = turn * Vec3::NEG_Y * ARM * 0.87;
    for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let (foot, head) = (rod + Vec3::new(x * 3.25, 0.4, z * 3.25), clamp + Vec3::Z * z * 1.7);
        rig.turned(Cylinder, head.midpoint(foot), Quat::from_rotation_arc(Vec3::Y, (head - foot).normalize()), Vec3::new(0.13, head.distance(foot), 0.13), hex(super::IRON));
    }
    rig.turned(SwayCar, rod, Quat::IDENTITY, Vec3::ONE, Vec3::splat(1.25));
    rig.turned(SwayBob, rod - Vec3::Y * 3.55, turn, Vec3::splat(0.92), Vec3::ONE);
    // 딛고 설 앞머리의 빛 줄. 뭍에 닿을 만큼 흔들리면 금빛이 된다.
    let wide = sway.power >= WIDE;
    let edge = if wide { hex(GOLD) * (1.2 + 0.3 * (time * 6.0).sin()) } else { Vec3::new(0.75, 0.86, 1.0) * 0.9 };
    for z in [-3.45, 3.45] {
        fx::light(rig.out, Box, car + Vec3::new(0.0, 0.03, z), Quat::IDENTITY, Vec3::new(6.4, 0.1, 0.08), (edge, 1.0), (GLOW, 0));
    }

    // 눈금 활의 등: 지금 폭까지 켜지고, 뭍에 닿는 폭의 끝은 금빛으로 기다린다. 추의 빛이 활을 따라 미끄러진다.
    let far = arm.lean.max(0.01);
    let most = (((GAP[1] - GAP[0]) / 2.0 - CAR_HALF - 0.4) / ARM).asin();
    let own = |east: bool| hex(COLORS[usize::from(!east)]);
    let spot = |angle: f32| arm.pivot + Vec3::new(angle.sin() * GAUGE.1, -angle.cos() * GAUGE.1, GAUGE.0 + 0.25);
    for k in -12i32..=12 {
        let angle = most * k as f32 / 12.0;
        let last = k.abs() == 12;
        // 흔들림이 가는 쪽의 등은 그쪽을 미는 사람의 빛깔이다.
        let lit = angle.abs() <= far + 0.01;
        let color = if last { hex(GOLD) * if wide { 1.7 } else { 0.7 + 0.25 * (time * 4.0).sin() } } else if lit { own(k > 0) * 1.3 } else { Vec3::splat(0.14) };
        fx::light(rig.out, Ball, spot(angle), Quat::IDENTITY, Vec3::splat(if last { 0.8 } else { 0.42 }), (color, 1.0), (GLOW, 0));
        if last || lit {
            fx::sprite(rig.out, spot(angle) + Vec3::Z * 0.2, if last { 2.6 } else { 1.2 }, (color, 0.45), (0, 0.0, 0.0));
        }
    }
    let lean = rod.x.atan2(-rod.y);
    let east = eastward(sway.beat);
    if here && !done && !ready && sway.arbor.taut == 0 {
        // 추에서 가는 쪽으로 화살이 흐른다. 빛깔이 지금 밀 사람을 알린다.
        let way = if east { 1.0 } else { -1.0 };
        for k in 0..5 {
            let part = (k as f32 / 5.0 + time * 1.3).fract();
            let a = lean + way * (0.05 + part * 0.16);
            fx::sprite(rig.out, spot(a) + Vec3::Z * 0.5, 1.5 - part * 0.7, (own(east), 0.95 * (1.0 - part * 0.6)), (0, 0.0, 0.0));
        }
    }

    // 두 뭍의 열쇠. 지금 밀 사람의 것이 뛴다.
    let calls = [here && !done && (ready || !all && east || all && !wide && east), here && !done && (ready || !all && !east || all && !wide && !east)];
    for (side, spots) in KEYS.into_iter().enumerate() {
        for (i, x) in spots.into_iter().enumerate() {
            let near = v(x, 4.6, -6.7);
            key(rig.out, (near, Quat::IDENTITY, 1.45), i, &sway.arbor, calls[i], (lean * 3.0, time));
            if let Some((by, right)) = sway.push.filter(|p| p.0 == i) && right && (car.x < west + MIDDLE) == (side == 0) {
                flow(rig.out, near + Vec3::Z, car + Vec3::Y * 0.4, by, time);
            }
        }
    }
    if let Some((i, false)) = sway.push {
        // 거꾸로 밀면 추가 김을 뿜으며 버틴다.
        let part = (time * 2.2).fract();
        fx::sprite(rig.out, car + Vec3::new(if i == 0 { 3.6 } else { -3.6 }, 0.4 + part * 1.4, 1.0), 1.6 + part * 2.2, (Vec3::splat(0.75), 0.8 * (1.0 - part)), (4, 0.0, 0.0));
    }

    // 징: 모두 건너면 금빛 고리가 부르고, 맞으면 번쩍이고 울린다.
    let gong = v(GONG.x - 0.4, GONG.y, 0.0);
    if ready {
        let drawn = sway.arbor.taut as f32 / COCKED as f32;
        fx::sprite(rig.out, gong + Vec3::Z * 3.0, 6.0 + 1.0 * (time * 5.0).sin(), (hex(GOLD), 0.55 + 0.4 * drawn), (0, 0.0, 0.0));
        for k in 0..8 {
            let part = (k as f32 / 8.0 + time * 0.6).fract();
            fx::sprite(rig.out, spot(most * (1.0 - 2.0 * part)) + Vec3::Z * 0.6, 1.0, (hex(GOLD), 0.9), (0, 0.0, 0.0));
        }
    }
    let rung = since - sim::clock::sway::SLAM as f32;
    if done {
        fx::sprite(rig.out, gong + Vec3::Z * 2.6, 5.0, (hex(GOLD), 0.4), (0, 0.0, 0.0));
        if sway.struck > 0 && (0.0..40.0).contains(&rung) {
            for k in 0..3 {
                let age = (rung - k as f32 * 7.0) / 26.0;
                if (0.0..1.0).contains(&age) {
                    fx::sprite(rig.out, gong + Vec3::Z * 3.2, 4.0 + age * 14.0, (hex(GOLD), 1.0 - age), (1, 0.0, age));
                }
            }
            fx::sparks(rig.out, gong + Vec3::new(-0.6, 1.0, 1.0), rung, (22, 9.0), sway.struck);
        }
    }
    // 큰 시계판의 바늘은 추가 한 번 갈 때마다 한 눈금씩 뛴다.
    let mut rig = Rig::new(rig.out, Vec3::ZERO, Quat::IDENTITY);
    let face = v(MIDDLE, FACE.0, VAST[0] + 0.9);
    hand(&mut rig, DialHour, face, Quat::IDENTITY, time / 60.0 + 1.0, FACE.1 * 0.30);
    hand(&mut rig, DialMinute, face + Vec3::Z * 0.15, Quat::IDENTITY, time / 12.0, FACE.1 * 0.44);

    // 회랑의 큰 톱니. 닻이 까딱일 때마다 이 하나만큼 돈다.
    let beat = time * 0.9;
    let (n, part) = (beat.floor(), beat.fract());
    let step = TAU / 15.0;
    let rock = 0.10 * ((beat * PI).cos() * 3.0).clamp(-1.0, 1.0);
    let hub = at(PENDULUM, ESCAPE.to_array());
    rig.turned(EscapeWheel, hub, Quat::from_rotation_z(-(n + (part * 5.0).min(1.0)) * step), Vec3::splat(1.35), Vec3::ONE);
    rig.turned(EscapeAnchor, hub + Vec3::new(0.0, 7.0, 0.35), Quat::from_rotation_z(rock), Vec3::splat(1.2), Vec3::ONE);
    rig.turned(CaseBob, hub + Vec3::new(0.0, 7.0, 0.7), Quat::from_rotation_z(-rock * 1.6), Vec3::new(2.6, 3.4, 1.6), Vec3::ONE);
    for (x, wide, way) in [(-9.4, 5.2, 1.0), (9.0, 4.6, -1.0)] {
        super::gear(&mut rig, hub + Vec3::new(x, 1.6, -0.2), Quat::from_rotation_z(way * time * 0.7), wide, 0);
    }

    // 단의 바닥에 박혀 천천히 도는 톱니. 넓은 바닥에서 갈 길의 가운데를 짚는다.
    for (x, wide, way) in [(0.0, 7.6, 1.0), (-6.1, 4.4, -1.72), (6.1, 4.4, -1.72)] {
        let turn = Quat::from_rotation_y(way * time * 0.3) * Quat::from_rotation_x(-PI / 2.0);
        rig.turned(CogArched, v(ESCAPE.x + x, DAIS[1].1, 0.4), turn, Vec3::new(wide * 0.58, wide * 0.58, 0.07), hex(super::AGED[0]) * 1.1);
    }

    // 옆에서 멀리 보는 동안 두 사람을 발밑의 제 빛깔로 알아보게 한다.
    for (i, p) in world.players.iter().enumerate().filter_map(|(i, p)| Some((i, p.as_ref()?))).filter(|(_, p)| !world.paused() && (GREAT[0]..GREAT[1]).contains(&(p.pos.x - west))) {
        let body = p.prev_pos.lerp(p.pos, t);
        fx::sprite(rig.out, body + Vec3::new(0.0, 0.1, -1.0), 3.8, (hex(COLORS[i]), 0.75), (0, 0.0, 0.0));
        fx::sprite(rig.out, body + Vec3::new(0.0, 0.1, -0.9), 2.5, (hex(COLORS[i]), 0.8), (1, 0.0, 0.0));
    }
}
