//! 오르골의 그림: 도는 놋쇠 통과 그 이, 벽에서 뻗은 빗, 꼭대기의 열두 종. 자리는 모두 `sim::clock::tune`의 수에서 잰다.

use glam::{Quat, Vec3};
use sim::World;
use sim::clock::tune::{AXIS, BEAT, COMBS, DRUM, LEDGES, NOTES, READY, RECOIL, RIM, TEETH, TINE, angle, around, atop, blocked, due, gathered, height, rests, tooth};
use sim::clock::{ORGEL, SONG};
use std::f32::consts::{PI, TAU};

use super::court::key;
use super::{THEME, at};
use crate::fx;
use crate::hud::COLORS;
use crate::models::{Rig, hex};
use crate::render::{GLOW, Instance, PLAIN, STONE};
use crate::shapes::Shape::*;

const GOLD: u32 = 0xffc865;
/// 열두 종이 걸린 활의 가운데와 반지름.
const ARCH: (Vec3, f32) = (Vec3::new(20.0, DRUM.1 + 1.5, -6.2), 4.5);

fn spin(degrees: f32) -> Quat {
    Quat::from_rotation_y(degrees.to_radians())
}

/// `n`번 종이 걸린 자리. 왼쪽에서 오른쪽으로 활을 그린다. 박 사이의 자리도 잴 수 있다.
fn bell(n: f32) -> Vec3 {
    let turn = PI * (1.06 - 1.12 * n / 11.0);
    at(ORGEL, ARCH.0.to_array()) + Vec3::new(turn.cos(), turn.sin(), 0.0) * ARCH.1
}

pub fn decor(out: &mut Vec<Instance>) {
    let mid = at(ORGEL, AXIS.to_array());
    let mut rig = Rig::new(out, mid, Quat::IDENTITY);
    for k in 0..16 {
        rig.turned(ChimeRim, Vec3::Y * RIM.1, spin(k as f32 * 22.5), Vec3::ONE, Vec3::ONE);
    }
    rig.turned(ChimeLid, Vec3::Y * DRUM.1, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    // 단과 통 사이의 바닥. 놋쇠 고리 다섯이 오선이다.
    rig.material = STONE;
    rig.turned(Cylinder, Vec3::Y * 0.02, Quat::IDENTITY, Vec3::new(30.4, 0.04, 30.4), hex(THEME.floor.1) * 0.5);
    rig.material = PLAIN;
    for k in 0..5 {
        for n in 0..60 {
            let far = 9.6 + k as f32 * 0.85;
            let turn = spin(n as f32 * 6.0);
            rig.turned(Box, turn * Vec3::X * far + Vec3::Y * 0.05, turn, Vec3::new(0.07, 0.05, far * TAU / 60.0 + 0.02), hex(0x8a7a50));
        }
    }
    for k in 0..12u32 {
        let (far, turn) = (9.6 + (k * 7 % 9) as f32 * 0.43, spin(k as f32 * 30.0 + 8.0));
        rig.turned(InlaidNote, turn * Vec3::X * far + Vec3::Y * 0.04, turn, Vec3::new(1.0, 0.05, 1.0), Vec3::splat(0.55));
    }
    for (turn, n) in LEDGES {
        rig.turned(ChimeLedge, spin(turn) * Vec3::X * 16.6 + Vec3::Y * height(n), spin(turn), Vec3::ONE, Vec3::ONE);
    }
    // 종을 거는 활
    for k in 0..22 {
        let [a, b] = [k, k + 1].map(|k| bell(k as f32 / 2.0) + Vec3::Y * 0.12 - mid);
        rig.turned(Box, a.midpoint(b), Quat::from_rotation_arc(Vec3::X, (b - a).normalize()), Vec3::new(a.distance(b) + 0.06, 0.2, 0.2), hex(0x6a5a38));
    }
}

pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let Some(floor) = &world.level.floor else { return };
    let tune = &floor.clock.tune;
    let slide = |n: usize| { let set = &floor.sets[n]; set.was + (set.value - set.was) * t };
    let value = slide(tune.set);
    let mid = at(ORGEL, AXIS.to_array());
    let (here, open) = (world.room() == Some(ORGEL), world.level.group_on(SONG, world.tick));
    let up = here && gathered(world);
    let mut rig = Rig::new(out, mid, Quat::IDENTITY);

    // 통은 토막마다 돌기의 무늬가 다르게 돌려 쌓는다.
    let turned = Quat::from_rotation_y(-TAU * value);
    for k in 0..5 {
        rig.turned(ChimeBarrel, Vec3::Y * 7.88 * k as f32, turned * spin(k as f32 * 67.5), Vec3::ONE, Vec3::ONE);
    }
    rig.turned(ChimeCrown, Vec3::ZERO, turned, Vec3::ONE, Vec3::ONE);
    // 통을 돌리는 태엽통과 빠르기를 고르는 바람개비
    for (k, degrees) in [70.0, 180.0, 290.0].into_iter().enumerate() {
        let spot = spin(degrees) * Vec3::X * 10.65;
        rig.turned(ChimeSpring, spot, Quat::from_rotation_y(TAU * value * 48.0 / 36.0 + k as f32), Vec3::new(1.0, 0.8, 1.0), Vec3::ONE);
    }
    rig.turned(ChimeFly, spin(125.0) * Vec3::X * 12.6, Quat::from_rotation_y(TAU * value * 24.0), Vec3::splat(0.75), Vec3::ONE);

    // 지금 사람이 선 이와 그다음 이. 다음 이의 코가 제 빛깔로 숨 쉰다.
    let on: Vec<(usize, usize)> = (0..2).filter_map(|i| Some((i, tooth(world, world.players[i].as_ref().filter(|p| p.active())?.pos)?))).collect();
    for n in 0..TEETH {
        let (rest, turn) = (rests(n), spin(angle(n, value)));
        let top = turn * Vec3::X * 9.85 + Vec3::Y * height(n);
        rig.turned(if rest { ChimeRest } else { ChimeTread }, top, turn, Vec3::ONE, Vec3::ONE);
        let next = on.iter().find(|(_, m)| m + 1 == n).map(|(i, _)| hex(COLORS[*i]) * (1.5 + 0.6 * (time * 6.0).sin()));
        // 이는 저마다 은은한 코를 달고, 쉬는 이는 금빛 테를 두른다.
        let (nose, wide) = (next.unwrap_or(if rest { hex(GOLD) * 1.1 } else { Vec3::new(0.62, 0.72, 0.9) * 0.55 }), if rest { 2.3 } else { 1.7 });
        fx::light(rig.out, Box, mid + top + turn * Vec3::new(3.18, -0.1, 0.0), turn, Vec3::new(0.06, 0.12, wide * 2.0), (nose, 1.0), (GLOW, 0));
        if rest || next.is_some() {
            for s in [-1.0, 1.0] {
                fx::light(rig.out, Box, mid + top + turn * Vec3::new(0.0, 0.02, s * (wide - 0.06)), turn, Vec3::new(6.2, 0.05, 0.08), (nose * 0.8, 1.0), (GLOW, 0));
            }
        }
    }

    // 빗. 사람이 탄 이가 곧 지나갈 빗의 이는 붉게 달아오른다.
    for (k, degrees) in COMBS.into_iter().enumerate() {
        let (turn, back) = (spin(degrees), slide(tune.combs[k]) * RECOIL);
        let first = k * 5 + 1;
        // 튕긴 빗은 잠깐 떤다.
        let shiver = if back > 0.1 && tune.folded > 200 { (time * 70.0).sin() * 0.05 } else { 0.0 };
        rig.turned(ChimeComb, turn * Vec3::new(back, 0.0, shiver) + Vec3::Y * height(first), turn, Vec3::ONE, Vec3::ONE);
        for n in first..first + 4 {
            let danger = on.iter().any(|(_, m)| *m + 1 >= n && *m <= n) && blocked(world, n);
            let low = around(degrees, 7.3 + back, height(n) + TINE.0 + 0.12);
            let color = if danger { hex(fx::DANGER) * (1.3 + 0.5 * (time * 8.0).sin()) } else { hex(fx::DANGER) * 0.45 };
            fx::light(rig.out, Box, low + turn * Vec3::X * 3.3, turn, Vec3::new(6.2, 0.07, 0.5), (color, 1.0), (GLOW, 0));
            if danger {
                fx::sprite(rig.out, low + turn * Vec3::X * 2.0, 3.6, (hex(fx::DANGER), 0.55), (0, 0.0, 0.0));
            }
        }
    }

    // 열쇠 한 쌍이 토막마다 통에 박혀 함께 돈다. 이에 선 사람의 바로 눈앞이다.
    let climbs = on.iter().any(|(_, n)| !rests(*n) && *n < TEETH - 1);
    let waits = on.iter().any(|(_, n)| *n < TEETH - 1 && blocked(world, *n));
    let calls = [here && !up && waits && !climbs, here && !up && climbs];
    let high = world.players.iter().flatten().map(|p| p.pos.y).fold(0.0, f32::max);
    for n in [0, 3, 5, 8, 10, 13] {
        for i in 0..2 {
            let turn = angle(n, value) + if i == 0 { 12.5 } else { -12.5 };
            let spot = around(turn, DRUM.0 + 0.1, height(n) + 3.5);
            key(rig.out, (spot, spin(turn) * Quat::from_rotation_y(PI / 2.0), 0.95), i, &tune.arbor, calls[i], (value * 40.0, time));
        }
    }
    // 재촉하면 통을 두른 빛이 앞으로 달리고, 붙들면 그 자리에 멈춰 선다.
    if here && !up && tune.arbor.keys != [false; 2] {
        let i = usize::from(tune.arbor.keys[1]);
        for k in 0..16 {
            let degrees = k as f32 * 22.5 - value * 360.0;
            fx::sprite(rig.out, around(degrees, DRUM.0 + 0.35, high + 2.6), 0.9, (hex(COLORS[i]), 0.9), (0, 0.0, 0.0));
        }
    }

    // 열두 종. 두드릴 사람의 빛깔을 속에 켜고, 맞힌 것은 금빛으로, 놓친 것은 꺼진 채 남는다.
    let beat = tune.beat as f32 + if up && !open { t } else { 0.0 };
    let (now, left) = due(tune.beat);
    for n in 0..12 {
        let spot = bell(n as f32);
        let own = hex(COLORS[NOTES[n]]);
        let hit = tune.hits[n];
        let since = beat - (READY + n as u32 * BEAT) as f32;
        let sway = if hit == Some(true) && since < 60.0 { (-since.max(0.0) / 18.0).exp() * (since * 0.5).sin() * 0.5 } else { 0.0 };
        let next = up && !open && n == now && hit.is_none();
        let size = 0.85 * if next { 1.25 } else { 1.0 };
        rig.turned(ChimeNote, spot - mid, Quat::from_rotation_z(sway), Vec3::splat(size), if hit == Some(false) { Vec3::splat(0.35) } else { Vec3::ONE });
        let (color, glow) = match hit {
            _ if open => (hex(GOLD), 0.7),
            Some(true) => (hex(GOLD), 0.9),
            Some(false) => (own * 0.1, 0.0),
            None => (own, if next { 1.0 } else if up { 0.5 } else { 0.3 }),
        };
        let mouth = spot - Vec3::Y * 1.25 * size;
        fx::light(rig.out, Ball, mouth, Quat::IDENTITY, Vec3::splat(0.62 * size), (color * (0.5 + glow), 1.0), (GLOW, 0));
        fx::sprite(rig.out, mouth + Vec3::Z * 0.6, 1.6 + glow * 1.6, (color, glow * 0.7), (0, 0.0, 0.0));
        // 칠 때가 되면 조여 오는 고리가 종과 겹친다.
        if next && left > -12 {
            let wide = 1.7 + (left as f32 - t).max(0.0) * 0.075;
            fx::sprite(rig.out, mouth + Vec3::Z * 0.8, wide * 1.4, (own, 1.0), (1, 0.0, 0.0));
        }
    }
    // 활을 따라 미끄러지는 추. 종에 닿는 순간이 박이다.
    if up && !open {
        let along = ((beat - READY as f32) / BEAT as f32).clamp(-1.0, 11.4);
        let spot = bell(along) + Vec3::new(0.0, 0.62, 0.3);
        rig.turned(Ball, spot - mid, Quat::IDENTITY, Vec3::splat(0.42), hex(GOLD));
        fx::sprite(rig.out, spot + Vec3::Z * 0.2, 1.8, (hex(GOLD), 0.95), (0, 0.0, 0.0));
        // 발밑의 두 원이 지금 누구 차례인지 다시 알린다.
        for p in world.players.iter().enumerate().filter_map(|(i, p)| Some((i, p.as_ref()?))).filter(|(i, p)| atop(p.pos) && (NOTES[now] == *i || world.solo()) && left.abs() < BEAT as i32 / 2) {
            let own = hex(COLORS[NOTES[now]]);
            fx::sprite(rig.out, p.1.prev_pos.lerp(p.1.pos, t) + Vec3::new(0.0, 1.9, 0.0), 1.5, (own, 1.0), (0, 0.0, 0.0));
        }
    }
}

/// 통이 튕기는 음과 어긋난 음의 빛.
pub fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32) {
    if age < 24.0 {
        let color = if n == sim::clock::tune::WRONG { 0x8890a0 } else { GOLD };
        fx::ring(out, at, 2.4, color, Some(age / 24.0));
    }
}
