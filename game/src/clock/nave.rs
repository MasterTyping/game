//! 톱니 현관의 맞물린 두 톱니와 구덩이를 도는 발판의 그림. 자리는 모두 `sim::clock::nave`의 수에서 잰다.

use glam::{Quat, Vec3};
use sim::World;
use sim::clock::nave::{AXIS, COGS, CROWN, HUB, OPEN, PANELS, PINCH, PLATE, SHORES, SPOKE, WIDE, aboard, mouth, panel};
use sim::clock::{GALLERY, HALL, SPANS, WHEEL};
use std::f32::consts::{PI, TAU};

use super::court::key;
use super::{THEME, at};
use crate::fx;
use crate::hud::COLORS;
use crate::models::{Rig, hex};
use crate::render::{BRICK, GLOW, Instance, PLAIN};
use crate::shapes::Shape::*;

pub fn decor(out: &mut Vec<Instance>) {
    let mut rig = Rig { material: BRICK, ..Rig::new(out, at(HALL, [0.0; 3]), Quat::IDENTITY) };
    let stone = hex(THEME.trim) * 1.15;
    let pinch = (PINCH[0] + PINCH[1]) / 2.0;
    // 벽의 안쪽 끝이 방의 벽에, 바깥쪽 끝이 문에 닿는다.
    rig.turned(NavePier, Vec3::new(pinch, 0.0, -2.85), Quat::IDENTITY, Vec3::ONE, stone);
    rig.turned(NaveStub, Vec3::new(pinch, 0.0, 16.85), Quat::from_rotation_y(PI), Vec3::ONE, stone);
    for x in [SHORES[0] + 0.4, pinch, SHORES[1] - 0.4] {
        rig.turned(NaveSill, Vec3::new(x, -0.03, AXIS), Quat::IDENTITY, Vec3::ONE, stone);
    }
    rig.turned(FerryHub, HUB, Quat::IDENTITY, Vec3::ONE, stone);
    // 골의 바닥에 바퀴까지 깔린 놋쇠 길. 공이 갈 데를 가리킨다.
    rig.material = PLAIN;
    for side in [-1.0, 1.0] {
        for k in 0..6 {
            rig.turned(Box, Vec3::new(189.5 + k as f32 * 4.0, 0.02, side * 3.6 + 1.0), Quat::IDENTITY, Vec3::new(3.8, 0.05, 0.22), hex(0x9a7434));
        }
    }
    // 단의 가장자리에 두른 돌띠
    rig.material = BRICK;
    let [from, to, front, high] = GALLERY;
    for k in 0..6 {
        let long = (to - from) / 6.0;
        rig.turned(Box, Vec3::new(from + long * (k as f32 + 0.5), high + 0.02, front - 0.02), Quat::IDENTITY, Vec3::new(long - 0.06, 0.22, 0.34), stone);
    }
}

pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let Some(floor) = &world.level.floor else { return };
    let nave = &floor.clock.nave;
    let west = SPANS[HALL][0];
    let v = |x: f32, y: f32, z: f32| Vec3::new(west + x, y, z);
    let pinch = (PINCH[0] + PINCH[1]) / 2.0;
    let spun = floor.sets[nave.cogs[0]].value;
    let mut rig = Rig::new(out, Vec3::ZERO, Quat::IDENTITY);

    // 다음에 조일 태엽: 뭍에 남았거나 동쪽 톱니에 탄 사람은 1P의, 서쪽 톱니에 탄 사람은 2P의 태엽을 기다린다.
    let near: Vec<_> = world.players.iter().flatten().filter(|p| (west - 1.0..west + SHORES[1]).contains(&p.pos.x)).collect();
    let ashore = near.iter().any(|p| p.pos.x < west + SHORES[0] + 1.0);
    let first = near.iter().any(|p| aboard(p.pos) == Some(0));
    let calls = [!near.is_empty() && (ashore || !first) && spun < 1.0, !ashore && first && spun > 0.0];
    let turning = if nave.by > 0.0 { Some(0) } else if nave.by < 0.0 { Some(1) } else { None };

    for n in 0..2 {
        let (set, mid) = (&floor.sets[nave.cogs[n]], v(COGS[n], 0.0, AXIS));
        let spot = |off: Vec3, rot: Quat| set.place(t, (mid + off, rot));
        let (at, turn) = spot(Vec3::ZERO, Quat::IDENTITY);
        rig.turned(NaveCog, at + Vec3::Y * 0.01, turn, Vec3::ONE, Vec3::new(0.80, 0.80, 0.84));
        for k in 0..PANELS {
            let rot = Quat::from_rotation_y(panel(n, k));
            rig.turned(CogFence, at, spot(Vec3::ZERO, rot).1, Vec3::ONE, Vec3::new(0.92, 0.90, 0.88));
        }
        // 트인 곳: 양옆의 등과 바닥에 깔린 빛. 지금 맞추려는 태엽의 빛깔이다.
        let i = turning.unwrap_or(usize::from(first && !ashore));
        let own = hex(COLORS[i]);
        let blink = if turning.is_some() { 1.0 } else { 0.6 + 0.25 * (time * 5.0).sin() };
        let ring = (CROWN.0[0] + CROWN.0[1]) / 2.0;
        for side in [-1.0, 1.0] {
            let rot = Quat::from_rotation_y(side * (OPEN - 0.6).to_radians());
            let (foot, face) = spot(rot * mouth(n) * ring, rot);
            rig.turned(CogJamb, foot, face, Vec3::ONE, Vec3::ONE);
            fx::light(rig.out, Ball, foot + Vec3::Y * 5.7, Quat::IDENTITY, Vec3::splat(0.62), (own * (0.5 + 1.1 * blink), 1.0), (GLOW, 0));
            fx::sprite(rig.out, foot + Vec3::Y * 5.9, 2.8, (own, 0.6 * blink), (0, 0.0, 0.0));
        }
        for k in 0..5 {
            let rot = Quat::from_rotation_y((k as f32 - 2.0) * 0.16);
            let (foot, face) = spot(rot * mouth(n) * (WIDE - 0.45), rot * Quat::from_rotation_y(if n == 0 { 0.0 } else { PI }));
            fx::light(rig.out, Box, foot + Vec3::Y * 0.05, face, Vec3::new(0.34, 0.05, 1.5), (own * (0.4 + 1.0 * blink), 1.0), (GLOW, 0));
        }
        // 트인 곳이 다음에 갈 데까지, 톱니의 테를 따라 빛의 점이 흐른다.
        let goal = if i == 0 { 1.0 } else { 0.0 };
        let left = goal - set.value;
        if left.abs() > 0.02 && !near.is_empty() {
            let dots = (left.abs() * 14.0).ceil() as u32;
            for k in 0..dots {
                let part = (k as f32 + (time * 1.6).fract()) / dots as f32;
                let foot = set.at(set.value + left * part, (mid + mouth(n) * (WIDE + 0.15), Quat::IDENTITY)).0;
                fx::sprite(rig.out, foot + Vec3::Y * 0.4, 0.9, (own, 0.9 * (1.0 - part * 0.4)), (0, 0.0, 0.0));
            }
        }
    }
    // 높은 화면에서도 사람이 톱니의 무늬에 묻히지 않게 발밑에 제 빛깔을 깐다.
    for (i, p) in world.players.iter().enumerate().filter_map(|(i, p)| Some((i, p.as_ref()?))).filter(|(_, p)| !world.paused() && p.pos.y > -1.0 && (west..west + SHORES[1] + 2.0).contains(&p.pos.x)) {
        let foot = p.prev_pos.lerp(p.pos, t).with_y(0.10);
        fx::floor(rig.out, foot, 3.4, (hex(COLORS[i]), 1.1), (3, 0.0));
        fx::sprite(rig.out, foot + Vec3::Y * 0.5, 3.2, (hex(COLORS[i]), 0.55), (0, 0.0, 0.0));
    }
    // 뭍의 문턱은 1P의, 맞물린 가운데는 2P의 빛깔이다. 트인 곳이 맞으면 환해진다.
    for (x, i, met) in [(SHORES[0] - 0.7, 0, spun > 0.97), (SHORES[1] + 0.7, 0, spun > 0.97), (pinch, 1, spun < 0.03)] {
        for side in [-1.0, 1.0] {
            fx::light(rig.out, Box, v(x, 0.04, AXIS + side * 3.6), Quat::IDENTITY, Vec3::new(0.24, 0.06, 1.9), (hex(COLORS[i]) * if met { 1.7 } else { 0.5 }, 1.0), (GLOW, 0));
        }
        if met {
            fx::floor(rig.out, v(x, 0.12, AXIS), 7.0, (hex(COLORS[i]), 0.6), (3, 0.0));
        }
    }
    // 높은 화면을 올려다보는 큰 열쇠. 1P의 것은 두 뭍에, 2P의 것은 가운데 벽 위에 있다.
    let face = Quat::from_rotation_x(-0.95);
    for (x, y, z, i, size) in [(4.0, 1.7, 15.6, 0, 1.25), (61.5, 1.7, 15.2, 0, 1.25), (pinch, 4.0, 16.4, 1, 1.25)] {
        rig.turned(CogJamb, v(x, y - 1.75, z - 0.3), Quat::IDENTITY, Vec3::new(1.2, 0.3, 1.2), Vec3::ONE);
        key(rig.out, (v(x, y, z), face, size), i, &nave.arbor, calls[i], (spun * 9.0, time));
    }

    // 공이 낄 자리. 바퀴가 멎을 때까지 바닥의 화살이 그리로 흐른다.
    if !world.level.group_on(WHEEL, world.tick) && world.players.iter().flatten().any(|p| (west + 184.0..west + 217.0).contains(&p.pos.x)) {
        let beat = 0.7 + 0.3 * (time * 5.0).sin();
        fx::floor(rig.out, v(212.6, 0.1, 0.0), 4.2, (hex(0xffc865), beat), (1, 0.0));
        for k in 0..6 {
            let part = (k as f32 + (time * 1.2).fract()) / 6.0;
            for side in [-1.0, 1.0] {
                let spot = v(206.0 + 5.0 * part, 0.08, side * 0.55);
                fx::light(rig.out, Box, spot, Quat::from_rotation_y(side * 0.7), Vec3::new(1.5, 0.05, 0.24), (hex(0xffc865) * (0.5 + part), 1.0), (GLOW, 0));
            }
        }
    }

    // 구덩이를 도는 발판
    let hub = v(HUB.x, HUB.y, HUB.z);
    let ferry = &floor.sets[nave.ferry];
    // 한 바퀴씩 세던 값이 처음으로 돌아가는 틱에는 지난 자리와 잇지 않는다.
    let place = |off: Vec3, rot: Quat| if ferry.was > ferry.value { ferry.at(ferry.value, (hub + off, rot)) } else { ferry.place(t, (hub + off, rot)) };
    let (at, turn) = place(Vec3::ZERO, Quat::IDENTITY);
    rig.turned(FerryArms, at, turn, Vec3::ONE, Vec3::ONE);
    for k in 0..3 {
        let rot = Quat::from_rotation_y(TAU * k as f32 / 3.0);
        let (at, turn) = place(rot * Vec3::X * SPOKE, rot);
        rig.turned(FerryPlate, at + Vec3::Y * 0.01, turn, Vec3::ONE, Vec3::ONE);
        for side in [-1.0, 1.0] {
            fx::light(rig.out, Box, at + turn * Vec3::new(side * (PLATE + 0.02), -0.12, 0.0), turn, Vec3::new(0.05, 0.12, 3.4), (hex(0xffd68a) * 0.9, 1.0), (GLOW, 0));
        }
    }
}
