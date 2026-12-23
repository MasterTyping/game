//! 새 방의 모습. 정원의 재료와 소품을 그대로 쓴다.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use glam::{Quat, Vec3};
use sim::castle::{Blade, Drop};
use sim::level::{Level, Look};

use crate::fx;
use crate::garden::THEME;
use crate::models::{Rig, Theme, hex, instance, prop, random};
use crate::render::{BUBBLE, ENERGY, GLOW, GRASS, Instance, PLAIN, STONE, WOOD};
use crate::shapes::Shape::{Ball, Box, Bush, Cone, Cylinder, Flower, Gear, Guidepost, Pinwheel, Ring, Rock};

const LEAVES: [u32; 3] = [0x4f9e3c, 0x5fae45, 0x3f8f58];
const PETALS: [u32; 3] = [0xff8fb0, 0xf7f4ff, 0xffd84a];

pub fn decor(out: &mut Vec<Instance>, level: &Level) {
    dress(out, level, &THEME);
    // 갈림길마다 갈 쪽을 가리킨다. 1번 방의 가운데 단만 서쪽으로 간다. 마지막 것은 우물 바닥에서 둥지를 가리킨다.
    for (x, y, west) in [(9.0, 0.0, false), (126.5, 0.0, false), (196.0, 12.0, true), (121.0, 12.0, true), (116.0, 24.0, false), (323.0, 0.0, false)] {
        let turn = Quat::from_rotation_y(if west { PI } else { 0.0 });
        prop(out, Guidepost, Vec3::new(x, y, if x < 240.0 { -7.2 } else { -4.2 }), turn, 1.3);
    }
    for x in [36.0, 72.0] {
        prop(out, Pinwheel, Vec3::new(x, 3.0, -7.4), Quat::IDENTITY, 1.2);
    }
}

/// 넓은 층이면 어디나 두르는 장식. 단마다 `theme`의 바닥을 깔고 북쪽 벽에 기둥을 세운다. 푸른 층에는 풀, 꽃, 담쟁이가 자란다.
pub fn dress(out: &mut Vec<Instance>, level: &Level, theme: &Theme) {
    let mut seed = 7000;
    let mut next = || {
        seed += 1;
        random(seed)
    };
    // 밟는 윗면. 벽처럼 얇은 것과 방을 두르는 벽은 빼고, 종이 울려야 나오는 바닥도 뺀다.
    let deck = |b: &&sim::level::Block| b.look == Look::Prop && b.half.x > 1.3 && b.half.z > 1.3 && b.half.z < 9.0 && b.center.z.abs() < 8.0;
    for b in level.blocks.iter().filter(deck) {
        let top = b.center + Vec3::Y * b.half.y;
        let mut rig = Rig { material: theme.floor.0, ..Rig::new(out, top, Quat::IDENTITY) };
        let (wide, deep) = (b.half.x, b.half.z);
        rig.turned(Box, Vec3::NEG_Y * 0.1, Quat::IDENTITY, Vec3::new(wide * 2.0 + 0.1, 0.24, deep * 2.0 + 0.1), hex(theme.floor.1));
        rig.material = GRASS;
        for i in 0..if theme.green { (wide * 2.0 / 1.1) as u32 } else { 0 } {
            let x = -wide + 0.5 + i as f32 * 1.1 + next() * 0.3;
            for z in [-deep + 0.25, deep - 0.05] {
                let size = 0.3 + next() * 0.3;
                let color = LEAVES[(next() * 3.0) as usize % 3];
                // 남쪽 가장자리는 발밑을 가리지 않게 밖으로 늘어뜨린다.
                let y = if z < 0.0 { size * 0.3 } else { -0.2 };
                rig.turned(Bush, Vec3::new(x, y, z), Quat::from_rotation_y(i as f32), Vec3::new(size * 1.6, size, size), hex(color));
                if next() < 0.35 {
                    let petal = PETALS[(next() * 3.0) as usize % 3];
                    rig.turned(Flower, Vec3::new(x + 0.3, y + size * 0.4, z + 0.12), Quat::from_rotation_x(-0.5), Vec3::splat(0.32), hex(petal));
                }
            }
        }
    }
    for b in level.blocks.iter().filter(|b| b.look == Look::Barrier) {
        lattice(out, b.center, b.half);
    }
    let floor = level.floor.as_ref().expect("방 안이다");
    for room in 0..floor.visited.len() {
        let [west, east] = floor.span(room);
        // 방마다 북쪽 벽의 겉면과 높이
        let Some(wall) = level.blocks.iter().find(|b| b.look == Look::Prop && b.center.x == (west + east) / 2.0 && b.half.x > (east - west) / 2.0 && b.center.z < 0.0) else { continue };
        let (z, top) = (wall.center.z + wall.half.z, wall.center.y + wall.half.y);
        let mut rig = Rig::new(out, Vec3::ZERO, Quat::IDENTITY);
        let step = if room == 0 { 16.0 } else { 14.0 };
        for i in 0..=((east - west) / step) as u32 {
            let x = west + 1.0 + i as f32 * step;
            rig.material = STONE;
            rig.turned(Box, Vec3::new(x, top / 2.0, z + 0.05), Quat::IDENTITY, Vec3::new(1.4, top, 0.5), hex(theme.trim) * 0.82);
            rig.turned(Box, Vec3::new(x + step / 2.0, top + 0.5, z - 0.5), Quat::IDENTITY, Vec3::new(step * 0.5, 1.0, 1.0), hex(theme.trim));
            rig.material = PLAIN;
            for n in 0..if theme.green { (top / 0.8) as u32 } else { 0 } {
                let size = 0.5 + next() * 0.6;
                let at = Vec3::new(x + (next() - 0.5) * 1.8, n as f32 * 0.8 + 0.3, z + 0.35);
                rig.turned(Bush, at, Quat::from_rotation_z(n as f32), Vec3::new(size, size, size * 0.4), hex(LEAVES[n as usize % 3]));
            }
        }
    }
    // 바닥 없이 매달린 바구니는 천장에 밧줄로 묶는다.
    for e in level.enemies.iter().filter(|e| e.nest && e.home.y > 1.0) {
        let under = |b: &&sim::level::Block| b.look == Look::Prop && ((e.home - b.center).abs() - b.half).with_y(0.0).max_element() <= 0.0;
        let gap = |b: &sim::level::Block| b.center.y - b.half.y - e.home.y;
        let hangs = !level.blocks.iter().any(|b| ((e.home - b.center).abs() - b.half).max_element() < 1.0 && b.center.y < e.home.y);
        if let Some(ceiling) = level.blocks.iter().filter(under).map(gap).filter(|&g| g > 0.0).min_by(f32::total_cmp).filter(|_| hangs) {
            let mut rig = Rig::new(out, e.home - Vec3::Y * 0.4, Quat::IDENTITY);
            [-1.1, 1.1].into_iter().for_each(|x| rope(&mut rig, Vec3::X * x, ceiling + 0.4));
        }
    }
}

/// 방울만 지나는 나무 격자.
fn lattice(out: &mut Vec<Instance>, center: Vec3, half: Vec3) {
    let mut rig = Rig { material: WOOD, ..Rig::new(out, center, Quat::IDENTITY) };
    let side = half.x < half.z;
    let long = if side { half.z } else { half.x };
    if side {
        rig.rot = Quat::from_rotation_y(FRAC_PI_2);
    }
    let posts = (long / 0.9) as u32;
    for i in 0..=posts {
        let x = -long + i as f32 * long * 2.0 / posts as f32;
        rig.turned(Box, Vec3::X * x, Quat::IDENTITY, Vec3::new(0.12, half.y * 2.0, 0.12), hex(0xb98a5a));
    }
    for y in [-1.0, 0.0, 1.0] {
        rig.turned(Box, Vec3::Y * y * (half.y - 0.08), Quat::IDENTITY, Vec3::new(long * 2.0, 0.14, 0.18), hex(0x8a5a34));
    }
}

/// 방의 깊이만큼 긴 수차. `turn`은 돈 각도다.
pub fn wheel(rig: &mut Rig, half: Vec3, turn: f32) {
    rig.material = WOOD;
    let spin = Quat::from_rotation_z(turn);
    for z in [-0.92, 0.0, 0.92] {
        rig.turned(Gear, Vec3::Z * z * half.z, spin, Vec3::new(1.05, 1.05, 0.5), hex(0x8a5a34));
    }
    for i in 0..8 {
        let out = spin * Quat::from_rotation_z(i as f32 * TAU / 8.0);
        rig.turned(Box, out * Vec3::Y * 1.0, out, Vec3::new(0.16, 0.95, half.z * 1.9), hex(if i % 2 == 0 { 0xc98f4e } else { 0xe0a868 }));
    }
    rig.turned(Cylinder, Vec3::ZERO, Quat::from_rotation_x(FRAC_PI_2), Vec3::new(0.5, half.z * 2.0, 0.5), hex(0x5d6b78));
}

/// 쏘는 종. 울리면 흔들리고 환해진다.
pub fn bell(out: &mut Vec<Instance>, at: Vec3, on: bool, color: Vec3, time: f32) {
    let sway = if on { (time * 5.0).sin() * 0.25 } else { 0.0 };
    let mut rig = Rig { material: GLOW, ..Rig::new(out, at + Vec3::Y * 0.7, Quat::from_rotation_z(sway)) };
    let body = hex(if on { 0xfff6c8 } else { 0xf2b632 });
    rig.turned(Ring, Vec3::Y * 0.12, Quat::from_rotation_x(FRAC_PI_2), Vec3::splat(0.4), body * 0.7);
    rig.turned(Ball, Vec3::NEG_Y * 0.42, Quat::IDENTITY, Vec3::new(0.95, 0.95, 0.95), body);
    rig.turned(Cylinder, Vec3::NEG_Y * 0.72, Quat::IDENTITY, Vec3::new(1.1, 0.6, 1.1), body);
    rig.turned(Cylinder, Vec3::NEG_Y * 1.02, Quat::IDENTITY, Vec3::new(1.5, 0.2, 1.5), if on { Vec3::ONE } else { color });
    rig.turned(Ball, Vec3::NEG_Y * 1.2, Quat::IDENTITY, Vec3::splat(0.36), hex(0x5a4030));
    // 같은 색의 리본이 어느 문의 종인지 알려 준다.
    for side in [-1.0, 1.0] {
        rig.turned(Cone, Vec3::new(side * 0.32, 0.1, 0.1), Quat::from_rotation_z(side * FRAC_PI_2), Vec3::new(0.4, 0.5, 0.2), color);
    }
}

/// 능력이 든 유리구슬. 막은 나중에 그리는 `orb_film`이 덮는다.
pub fn orb(out: &mut Vec<Instance>, at: Vec3, time: f32) {
    let mut rig = Rig { material: GLOW, ..Rig::new(out, at, Quat::from_rotation_y(time * 1.6)) };
    for i in 0..18 {
        let far = i as f32 / 18.0;
        let turn = Quat::from_rotation_y(far * TAU * 2.0);
        rig.turned(Ball, turn * Vec3::X * (0.15 + 0.4 * (far * PI).sin()) + Vec3::Y * (far - 0.5) * 1.1, turn, Vec3::new(0.12, 0.08, 0.26), hex([0xe8fbff, 0x9fe08a, 0xffe27a][i % 3]));
    }
}

pub fn orb_film(out: &mut Vec<Instance>, at: Vec3, time: f32) {
    let size = 1.7 + (time * 2.4).sin() * 0.06;
    out.push(instance(Ball, at, Quat::IDENTITY, Vec3::splat(size), hex(0xbff3ff).extend(0.35), BUBBLE));
}

/// 가운데의 높은 못에 매달려 오가는 등불.
pub fn lantern(out: &mut Vec<Instance>, blade: &Blade, at: Vec3) {
    let nail = blade.from.midpoint(blade.to) + Vec3::Y * 8.0;
    let rope = nail - at;
    Rig::new(out, at + rope / 2.0, Quat::from_rotation_arc(Vec3::Y, rope.normalize())).part(Cylinder, [0.0; 3], [0.09, rope.length(), 0.09], 0x4a3524);
    lamp(out, at, Quat::from_rotation_arc(Vec3::Y, rope.normalize()), blade.radius);
}

fn lamp(out: &mut Vec<Instance>, at: Vec3, turn: Quat, radius: f32) {
    let mut rig = Rig { material: ENERGY, ..Rig::new(out, at, turn) };
    rig.turned(Ball, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(radius * 1.6), hex(0xffc04a) * 1.5);
    rig.material = PLAIN;
    let iron = hex(0x3a3548);
    for y in [-0.72, 0.72] {
        rig.turned(Cylinder, Vec3::Y * y * radius, Quat::IDENTITY, Vec3::new(1.3, 0.25, 1.3) * radius, iron);
    }
    rig.turned(Cone, Vec3::Y * radius * 1.05, Quat::IDENTITY, Vec3::new(1.4, 0.5, 1.4) * radius, iron);
    for i in 0..4 {
        let out = Quat::from_rotation_y(i as f32 * FRAC_PI_2 + 0.8);
        rig.turned(Box, out * Vec3::X * radius * 0.78, out, Vec3::new(0.12, 1.5 * radius, 0.12), iron);
    }
}

/// 떨어지는 돌과 등불. 흔들릴 때부터 바닥에 떨어질 자리를 보여 준다.
pub fn drops(out: &mut Vec<Instance>, drops: &[Drop], tick: u32, t: f32, time: f32) {
    for d in drops {
        let Some((at, falling)) = d.at(tick) else { continue };
        let at = d.at(tick.saturating_sub(1)).map_or(at, |before| before.0.lerp(at, t));
        let near = if falling { 1.0 } else { 0.45 };
        // 갱에서는 천장도 바닥도 화면 밖일 수 있으므로 떨어질 길 전체를 붉게 비추고 잔돌을 먼저 흘린다.
        let long = d.top.y - d.floor;
        fx::falling(out, d.top.with_y(d.floor), Drop::RADIUS * 2.6, long, near);
        for i in 0..12 {
            let down = (random(i) + time * 1.1).fract();
            let side = Vec3::new(random(i + 50) - 0.5, 0.0, random(i + 90) - 0.5) * Drop::RADIUS * 1.6;
            let grit = Vec3::splat(0.12 + 0.12 * random(i + 130));
            out.push(instance(Rock, d.top + side - Vec3::Y * down * down * long, Quat::from_rotation_y(time * 5.0), grit, hex(0xc9b08e).extend(1.0), PLAIN));
        }
        let shake = if falling { 0.0 } else { (time * 40.0).sin() * 0.09 };
        let at = at + Vec3::X * shake;
        if d.lamp {
            lamp(out, at, Quat::from_rotation_z(shake * 2.0), Drop::RADIUS);
        } else {
            out.push(instance(Rock, at, Quat::from_rotation_y(time * 3.0), Vec3::splat(Drop::RADIUS * 2.2), hex(0xa58f7a).extend(1.0), STONE));
        }
    }
}

/// 두레박: 판자 밑의 통과 위로 뻗은 밧줄. 옆은 뛰어내릴 수 있게 비워 둔다.
pub fn bucket(out: &mut Vec<Instance>, at: Vec3, half: Vec3) {
    let mut rig = Rig { material: WOOD, ..Rig::new(out, at, Quat::IDENTITY) };
    rig.turned(Cylinder, Vec3::NEG_Y * 1.0, Quat::IDENTITY, Vec3::new(half.x * 1.7, 1.5, half.z * 1.7), hex(0xa06a34));
    for y in [-0.5, -1.4] {
        rig.turned(Cylinder, Vec3::Y * y, Quat::IDENTITY, Vec3::new(half.x * 1.8, 0.2, half.z * 1.8), hex(0x5d6b78));
    }
    // 밧줄은 남쪽을 가리지 않게 북쪽 두 귀퉁이에만 맨다.
    for x in [-1.0, 1.0] {
        rope(&mut rig, Vec3::new(x * half.x * 0.9, 0.0, -half.z * 0.9), 9.0);
    }
}

fn rope(rig: &mut Rig, foot: Vec3, long: f32) {
    rig.turned(Cylinder, foot + Vec3::Y * long / 2.0, Quat::IDENTITY, Vec3::new(0.12, long, 0.12), hex(0xc9a468));
}
