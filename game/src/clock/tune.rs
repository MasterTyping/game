//! 오르골의 그림: 도는 놋쇠 통과 그 이, 벽에서 뻗은 빗, 꼭대기의 열두 종. 자리는 모두 `sim::clock::tune`의 수에서 잰다.

use glam::{Quat, Vec3};
use sim::World;
use sim::clock::tune::{AXIS, BEAT, COMBS, DRUM, LEDGES, NOTES, READY, RECOIL, RIM, TEETH, TINE, angle, around, atop, blocked, due, gathered, height, rests, tooth};
use sim::clock::{ORGEL, SONG};
use std::f32::consts::{PI, TAU};

use super::wind::{GOLD, cinder, heart, key, laid, strip, waiting};
use super::{THEME, at, lone};
use crate::fx;
use crate::hud::COLORS;
use crate::models::{Rig, hex};
use crate::render::{Instance, PLAIN, STONE};
use crate::shapes::Shape::*;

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
        rig.turned(RackBar, a, Quat::from_rotation_arc(Vec3::Y, (b - a).normalize()), Vec3::new(0.2, a.distance(b) + 0.03, 0.2), Vec3::ONE);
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
    // 다음 이보다 눈에 띄지 않게 낮춘 달빛
    let (moon, still) = waiting(time);
    let calm = (moon * 0.55, still);
    for n in 0..TEETH {
        let (rest, turn) = (rests(n), spin(angle(n, value)));
        let top = turn * Vec3::X * 9.85 + Vec3::Y * height(n);
        rig.turned(if rest { ChimeRest } else { ChimeTread }, top, turn, Vec3::ONE, Vec3::ONE);
        let next = on.iter().find(|(_, m)| m + 1 == n).map(|(i, _)| (hex(COLORS[*i]), if (time * 1.6).fract() < 0.6 { 1.0 } else { 0.8 }));
        // 이는 저마다 은은한 색유리의 코를 달고, 쉬는 이는 금빛 테를 두른다.
        let ((nose, heat), wide) = (next.unwrap_or(if rest { (hex(GOLD), 0.8) } else { calm }), if rest { 2.3 } else { 1.7 });
        strip(rig.out, mid + top + turn * Vec3::new(3.16, -0.1, 0.0), turn * Quat::from_rotation_y(PI / 2.0), [wide * 2.0, 0.2], nose, heat);
        if rest || next.is_some() {
            for s in [-1.0, 1.0] {
                strip(rig.out, mid + top + turn * Vec3::new(0.0, 0.0, s * (wide - 0.1)), turn * laid(false), [6.2, 0.18], nose, heat);
            }
        }
        if let Some((own, _)) = next {
            crate::devices::motes(rig.out, mid + top + turn * Vec3::X * 1.2 + Vec3::Y * 0.1, 1.6, own, time, n as u32 * 9, 6);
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
            // 빗의 이는 밑과 앞날에 붉은 유리를 물었다. 위험하면 끓으며 불티를 떨군다.
            let (red, heat) = (hex(fx::DANGER), if danger { 1.0 } else { 0.5 });
            strip(rig.out, low + turn * Vec3::X * 3.3, turn * Quat::from_rotation_x(PI / 2.0), [6.2, 0.5], red, heat);
            if danger {
                fx::sprite(rig.out, low + turn * Vec3::X * 2.0, 3.6, (red, 0.55), (0, 0.0, 0.0));
                for k in 0..8 {
                    let p = (time * 1.1 + k as f32 * 0.37).fract();
                    cinder(rig.out, low + turn * Vec3::X * (0.4 + k as f32 * 0.75) - Vec3::Y * p * p * 1.8, 0.45, red, 1.0 - p);
                }
            }
        }
    }

    // 열쇠 한 쌍이 토막마다 통에 박혀 함께 돈다. 이에 선 사람의 바로 눈앞이다.
    let climbs = on.iter().any(|(_, n)| !rests(*n) && *n < TEETH - 1);
    let waits = on.iter().any(|(_, n)| *n < TEETH - 1 && blocked(world, *n));
    let calls = if world.solo() { lone(world, ORGEL, here && !up && climbs) } else { [here && !up && waits && !climbs, here && !up && climbs] };
    let high = world.players.iter().flatten().map(|p| p.pos.y).fold(0.0, f32::max);
    for n in [0, 3, 5, 8, 10, 13] {
        for i in 0..2 {
            let turn = angle(n, value) + if i == 0 { 12.5 } else { -12.5 };
            let spot = around(turn, DRUM.0 + 0.1, height(n) + 3.5);
            key(rig.out, (spot, spin(turn) * Quat::from_rotation_y(PI / 2.0), 0.95), i, [tune.arbor.keys[i], calls[i]], (value * 40.0, time));
        }
    }
    // 재촉하면 통을 두른 빛이 앞으로 달리고, 붙들면 그 자리에 멈춰 선다.
    if here && !up && tune.arbor.keys != [false; 2] {
        let i = usize::from(if world.solo() { world.players[0].is_none() } else { tune.arbor.keys[1] });
        for k in 0..16 {
            let degrees = k as f32 * 22.5 - value * 360.0;
            cinder(rig.out, around(degrees, DRUM.0 + 0.35, high + 2.6), 1.2, hex(COLORS[i]), 1.0);
        }
    }

    // 열두 종. 두드릴 사람의 빛깔을 속에 켜고, 맞힌 것은 금빛으로, 놓친 것과 혼자일 때의 쉬는 박은 꺼진 채 남는다.
    let beat = tune.beat as f32 + if up && !open { t } else { 0.0 };
    let (now, left) = due(tune.beat);
    for n in 0..12 {
        let spot = bell(n as f32);
        let own = hex(COLORS[NOTES[n]]);
        let hit = tune.hits[n];
        let dark = hit == Some(false) || world.players[NOTES[n]].is_none();
        let since = beat - (READY + n as u32 * BEAT) as f32;
        let sway = if hit == Some(true) && since < 60.0 { (-since.max(0.0) / 18.0).exp() * (since * 0.5).sin() * 0.5 } else { 0.0 };
        let next = up && !open && n == now && hit.is_none() && !dark;
        let size = 0.85 * if next { 1.25 } else { 1.0 };
        rig.turned(ChimeNote, spot - mid, Quat::from_rotation_z(sway), Vec3::splat(size), if dark { Vec3::splat(0.35) } else { Vec3::ONE });
        let (color, glow) = match hit {
            _ if open => (hex(GOLD), 0.7),
            Some(true) => (hex(GOLD), 0.9),
            _ if dark => (own * 0.1, 0.0),
            _ => (own, if next { 1.0 } else if up { 0.5 } else { 0.3 }),
        };
        let mouth = spot - Vec3::Y * 1.25 * size;
        heart(rig.out, mouth, 0.8 * size, color, if next || hit == Some(true) { 1.0 } else { 0.4 + glow }, time);
        // 칠 때가 되면 조여 오는 고리가 종과 겹친다.
        if next && left > -12 {
            let wide = 1.7 + (left as f32 - t).max(0.0) * 0.075;
            fx::ringed(rig.out, mouth + Vec3::Z * 0.8, wide * 1.4, own);
        }
    }
    // 활을 따라 미끄러지는 망치. 종을 치는 순간이 박이다.
    if up && !open {
        let along = ((beat - READY as f32) / BEAT as f32).clamp(-1.0, 11.4);
        let rail = bell(along) + Vec3::new(0.0, 0.12, 0.35);
        let turn = Quat::from_rotation_arc(Vec3::Y, (bell(along) - at(ORGEL, ARCH.0.to_array())).normalize());
        // 활을 문 톱니 수레의 두 기둥 사이에서 들렸다가 박마다 떨어진다. 머리는 떨어질수록 달아오른다.
        let lift = (along.rem_euclid(1.0) * PI).sin();
        let spot = rail + turn * Vec3::Y * (0.55 + 1.0 * lift);
        rig.turned(CogFine, rail - mid, Quat::from_rotation_z(-along * 3.2), Vec3::new(0.46, 0.46, 0.2), hex(0xc79a48));
        for side in [-0.5, 0.5] {
            rig.turned(RackBar, rail - mid + turn * Vec3::X * side, turn, Vec3::new(0.12, 2.0, 0.12), Vec3::ONE);
        }
        rig.turned(WellHammer, spot - mid + turn * Vec3::Y * 1.77, turn, Vec3::splat(0.3), Vec3::new(2.2, 1.5, 0.9).lerp(Vec3::ONE, lift));
        heart(rig.out, spot + Vec3::Z * 0.3, 0.45, hex(GOLD), if lift < 0.6 { 1.0 } else { 0.9 }, time);
        fx::sprite(rig.out, spot + Vec3::Z * 0.4, 2.8, (hex(GOLD), 0.95 - 0.4 * lift), (0, 0.0, 0.0));
        if along >= 0.0 && along.fract() < 0.5 {
            fx::sparks(rig.out, spot, along.fract() * BEAT as f32, (7, 3.0), along as u32);
        }
        // 발밑의 두 원이 지금 누구 차례인지 다시 알린다.
        for p in world.players.iter().enumerate().filter_map(|(i, p)| Some((i, p.as_ref()?))).filter(|(i, p)| atop(p.pos) && NOTES[now] == *i && left.abs() < BEAT as i32 / 2) {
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
