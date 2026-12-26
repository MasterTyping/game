//! 시계판의 그림: 등 뒤에서 빛나는 유리 시계와, 검은 윤곽으로 도는 두 바늘과 그 끝의 발판. 자리는 모두 `sim::clock::dial`의 수에서 잰다.

use glam::{Quat, Vec3};
use sim::World;
use sim::clock::arbor::COCKED;
use sim::clock::dial::{DECK, HOPS, HOURS, HUB, LONG, NOON, aboard, aligned, manned, next, rung, tip};
use sim::clock::{DIAL, SPANS};
use std::f32::consts::{PI, TAU};

use super::court::{flow, key};
use super::{THEME, at};
use crate::fx;
use crate::hud::COLORS;
use crate::models::{DARK, Rig, hex};
use crate::render::{BRICK, GLOW, Instance, PLAIN};
use crate::shapes::Shape::*;

/// 유리의 자리와, 바늘이 도는 면. 바늘은 탄 사람의 등 뒤를 지난다.
const GLASS: f32 = -4.85;
const HANDS: f32 = -1.62;
/// 모형은 분침의 길이를 11.6으로 만들었다.
const SIZE: Vec3 = Vec3::splat(LONG[0] / 11.6);
/// 불꽃과 종의 금빛.
const GOLD: u32 = 0xffc865;

pub fn decor(out: &mut Vec<Instance>) {
    let mut rig = Rig::new(out, at(DIAL, [HUB.x, HUB.y, 0.0]), Quat::IDENTITY);
    rig.material = GLOW;
    rig.turned(DialGlass, Vec3::Z * GLASS, Quat::IDENTITY, SIZE, Vec3::new(0.50, 0.49, 0.52));
    rig.material = PLAIN;
    rig.turned(DialTrace, Vec3::Z * (GLASS + 0.35), Quat::IDENTITY, SIZE, Vec3::splat(0.5));
    rig.material = BRICK;
    let stone = hex(THEME.trim) * 1.05;
    rig.turned(DialRim, Vec3::Z * (GLASS + 0.05), Quat::IDENTITY, SIZE, stone);
    rig.turned(DialPorch, Vec3::Y * LONG[0], Quat::IDENTITY, Vec3::ONE, stone);
    for side in [-1.0, 1.0] {
        rig.turned(DialStand, Vec3::new(side * 14.6, -2.6, -2.95), Quat::IDENTITY, Vec3::ONE, stone);
        // 종을 치는 석상. 시계 쪽으로 반쯤 돌아섰다.
        rig.turned(HoodedStatue, Vec3::new(side * 15.4, -2.6, -3.2), Quat::from_rotation_y(-side * 0.7), Vec3::splat(1.35), stone);
    }
}

pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let Some(floor) = &world.level.floor else { return };
    let dial = &floor.clock.dial;
    let west = SPANS[DIAL][0];
    let v = |x: f32, y: f32, z: f32| Vec3::new(west + x, y, z);
    let set = &floor.sets[dial.hands[0]];
    let value = set.was + (set.value - set.was) * t;
    let (bells, goal) = (rung(world), next(world).filter(|_| world.room() == Some(DIAL)));
    let mut rig = Rig::new(out, v(HUB.x, HUB.y, 0.0), Quat::IDENTITY);

    // 유리와 살 사이에서 도는 톱니. 빛 앞의 그림자로만 보인다.
    for (k, (x, y, wide)) in [(-4.6, -3.2, 7.6), (4.2, 3.4, 6.4)].into_iter().enumerate() {
        let way = if k % 2 == 0 { 1.0 } else { -1.0 };
        let turn = Quat::from_rotation_z(way * (value * 60.0 + time * 0.8) / wide);
        rig.turned(CogArched, Vec3::new(x, y, GLASS + 0.18), turn, Vec3::new(wide * 0.58, wide * 0.58, 0.12), hex(DARK));
    }
    // 바늘과 발판. 가리킨 시각이 맞으면 발판의 등이 금빛으로 바뀐다.
    let now = aligned(value).filter(|&n| !bells[n]);
    for (n, (hand, deck)) in [(DialLong, DialCradle), (DialShort, DialPerch)].into_iter().enumerate() {
        let foot = tip(n, value);
        let arm = foot - v(HUB.x, HUB.y, 0.0);
        rig.turned(hand, Vec3::Z * (HANDS - n as f32 * 0.35), Quat::from_rotation_arc(Vec3::Y, arm.normalize()), SIZE, Vec3::splat(0.75));
        rig.turned(deck, arm, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
        // 윗면 앞의 빛 줄이 어두운 윤곽 속에서 딛고 설 데를 알린다.
        let edge = if now.is_some() { hex(GOLD) * (1.3 + 0.4 * (time * 7.0).sin()) } else { Vec3::new(0.75, 0.86, 1.0) * 1.15 };
        fx::light(rig.out, Box, foot + Vec3::new(0.0, -0.05, 1.33), Quat::IDENTITY, Vec3::new(DECK[n] * 2.0, 0.12, 0.06), (edge, 1.0), (GLOW, 0));
        for side in [-1.0, 1.0] {
            let lamp = foot + Vec3::new(side * DECK[n], 0.36, 1.24);
            fx::light(rig.out, Ball, lamp, Quat::IDENTITY, Vec3::splat(0.26), (edge * 1.3, 1.0), (GLOW, 0));
            fx::sprite(rig.out, lamp, 1.5, (edge, 0.5), (0, 0.0, 0.0));
        }
    }
    // 아직 치지 않은 시각에 발판이 멎을 자리. 네 귀의 금빛 꺾쇠가 기다린다.
    let hint = |out: &mut Vec<Instance>, n: usize, hour: f32, color: Vec3| {
        let spot = tip(n, hour);
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let corner = spot + Vec3::new(x * (DECK[n] + 0.45), 0.9 + y * 1.5, -1.0);
            fx::light(out, Box, corner - Vec3::X * x * 0.35, Quat::IDENTITY, Vec3::new(0.8, 0.12, 0.08), (color, 1.0), (GLOW, 0));
            fx::light(out, Box, corner - Vec3::Y * y * 0.35, Quat::IDENTITY, Vec3::new(0.12, 0.8, 0.08), (color, 1.0), (GLOW, 0));
        }
    };
    let pulse = 0.8 + 0.35 * (time * 4.0).sin();
    for n in (0..3).filter(|&n| !bells[n] && (n < 2 || bells[0] && bells[1])) {
        let near = goal.is_some_and(|g| (g - HOURS[n]).abs() < 0.01);
        let color = hex(GOLD) * if near { 1.1 * pulse } else { 0.55 };
        hint(rig.out, 0, HOURS[n], color);
        if !world.solo() && n < 2 {
            hint(rig.out, 1, HOURS[n], color * 0.8);
        }
    }
    // 다음에 감을 쪽으로 테를 따라 빛의 점이 흐른다. 빛깔이 누구의 태엽인지 알린다.
    let (done, off) = (bells[2], goal.map_or(0.0, |g| g - value));
    if off.abs() > 0.012 {
        let i = usize::from(off < 0.0);
        let dots = (off.abs() * 40.0).ceil() as u32;
        for k in 0..dots {
            let part = (k as f32 + (time * 1.5).fract()) / dots as f32;
            let turn = TAU * (value + off * part);
            let spot = v(HUB.x, HUB.y, -3.6) - Vec3::new(turn.sin(), turn.cos(), 0.0) * (LONG[0] + 2.3);
            if spot.y > 0.4 {
                fx::sprite(rig.out, spot, 1.15, (hex(COLORS[i]), 1.0 - part * 0.35), (0, 0.0, 0.0));
            }
        }
    }
    // 둘이 한 바늘에 몰려 있으면 건너뛸 자리를 두 발판 사이의 점으로 잇는다.
    let on = [aboard(world, 0), aboard(world, 1)];
    let crowd = if world.solo() { on.contains(&Some(1)) } else { on[0].is_some() && on[0] == on[1] && !(bells[0] && bells[1]) };
    if crowd && let Some(hop) = goal.filter(|g| HOPS.iter().any(|h| (h - g).abs() < 0.01)) {
        let (from, to) = (tip(usize::from(on.contains(&Some(1))), hop), tip(usize::from(!on.contains(&Some(1))), hop));
        for k in 0..8 {
            let part = (k as f32 / 8.0 + time * 0.7).fract();
            let spot = from.lerp(to, part) + Vec3::Y * (1.0 + 2.2 * (part * PI).sin());
            fx::sprite(rig.out, spot, 0.8, (hex(GOLD), 0.95), (0, 0.0, 0.0));
        }
    }

    // 두 열쇠. 1P의 것은 서쪽, 2P의 것은 동쪽 벽에 있다.
    let strike = now.is_some_and(|n| manned(world, n));
    let calls = [!done && (strike || off > 0.012), !done && (strike || off < -0.012)];
    let spots = [v(4.8, 8.1, -3.6), v(43.2, 8.1, -3.6)];
    for i in 0..2 {
        key(rig.out, (spots[i], Quat::IDENTITY, 1.75), i, &dial.arbor, calls[i], (value * 24.0, time));
        if dial.by != 0.0 && (dial.by > 0.0) == (i == 0) {
            flow(rig.out, spots[i] + Vec3::Z, v(HUB.x, HUB.y, HANDS + 0.6), i, time);
        }
    }
    // 아홉 시와 세 시의 석상 앞에 걸린 종과, 열두 시의 큰 종.
    let (struck, last) = dial.struck;
    let since = world.tick.saturating_sub(struck) as f32 + t;
    let drawn = if strike { dial.arbor.taut as f32 / COCKED as f32 } else { 0.0 };
    for (n, (x, y, size)) in [(HUB.x - 15.5, HUB.y + 3.7, 1.05), (HUB.x + 15.5, HUB.y + 3.7, 1.05), (HUB.x, NOON + 5.6, 1.35)].into_iter().enumerate() {
        let (spot, side) = (v(x, y, -2.6), if n == 1 { -1.0 } else { 1.0 });
        let swung = if last == Some(n) { (-since / 80.0).exp() * (since * 0.13).sin() * 0.5 } else { 0.0 };
        let out = &mut *rig.out;
        let mut rig = Rig::new(out, Vec3::ZERO, Quat::IDENTITY);
        rig.turned(GreatBell, spot, Quat::from_rotation_z(swung), Vec3::splat(size), if bells[n] { Vec3::new(1.5, 1.35, 1.0) } else { Vec3::splat(0.8) });
        // 다 당겨진 망치는 놓는 순간 종을 치고 천천히 돌아온다.
        let hit = last == Some(n) && struck > 0 && since < 30.0;
        let back = if now == Some(n) && drawn > 0.0 { drawn * 1.2 } else if hit { 1.2 * (1.0 - since / 5.0).max(0.0) } else { 0.35 };
        rig.turned(WellHammer, spot + Vec3::new(-side * 2.3 * size, 0.5, 0.0), Quat::from_rotation_y(if side < 0.0 { PI } else { 0.0 }) * Quat::from_rotation_z(-back), Vec3::splat(0.45 * size), Vec3::ONE);
        if bells[n] {
            fx::sprite(rig.out, spot + Vec3::new(0.0, 0.2, 1.0), 5.5 * size, (hex(GOLD), 0.55 + 0.1 * (time * 2.0 + n as f32).sin()), (0, 0.0, 0.0));
        }
        if hit {
            fx::sprite(rig.out, spot + Vec3::Z * 1.2, 4.0 + since * 0.5, (hex(GOLD), 1.0 - since / 30.0), (1, 0.0, since / 30.0));
            fx::sparks(rig.out, spot, since, (18, 7.0), struck);
        }
    }
    // 빛 앞에서 검은 윤곽이 되는 사람을 발밑의 제 빛깔로 알아보게 한다.
    for (i, p) in world.players.iter().enumerate().filter_map(|(i, p)| Some((i, p.as_ref()?))).filter(|(_, p)| !world.paused() && floor.room(p.pos) == DIAL) {
        let body = p.prev_pos.lerp(p.pos, t);
        fx::sprite(rig.out, body + Vec3::new(0.0, 0.1, -1.1), 4.6, (hex(COLORS[i]), 1.0), (0, 0.0, 0.0));
        fx::sprite(rig.out, body + Vec3::new(0.0, 0.1, -1.0), 2.9, (hex(COLORS[i]), 0.9), (1, 0.0, 0.0));
    }
}
