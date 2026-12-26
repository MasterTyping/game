//! 뒤집히는 방. 저택 한 토막이 바퀴가 되어 갱에 매달려 있다. 네 면이 모두 지붕이고, 그 속의 예배실과 서재와 부엌과 침실은 구를 때마다 벽이 바닥이 된다.
//!
//! 1P가 찍을 자리는 청동 바닥쇠, 2P가 맬 자리는 네 칸을 나눈 들보의 고리다. 앞에 매단 난간길의 큰 등은 그리로 가는 비탈을 한 번 걸면 켜져 꺼지지 않는다.

use glam::{Quat, Vec3};
use sim::World;
use sim::heart::layout::{SHAFT, TUMBLE};
use sim::heart::slam::{Cradle, DEEP, SLAB};
use sim::heart::tumble::{self, AT, EAST, FACE, HALF, NEST, STONES, STRIKE, WALKS, WEST};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_6, PI};

use super::stump::{EMBER, calls, candle, near, path, stone};
use super::THEME;
use crate::dressing::{gothic, heart as relics};
use crate::models::{Rig, hex, instance};
use crate::render::{BRICK, GLAZED, GLOW, Instance, PLAIN, RUNE};
use crate::shapes::Shape::{self, *};
use crate::{devices, forms::tinted, fx};

/// 네 칸의 가운데. 굴대에서 잰다.
const CELL: f32 = (HALF + SLAB) / 2.0;
/// 쇠 활과 바늘은 앞마당의 것을 키워 쓴다.
const RAIL: f32 = 1.4;
/// 갱의 천장. 매단 사슬이 여기서 사라진다.
const VAULT: f32 = 62.0;
/// 서쪽과 동쪽이 들린 톱니의 등이 달린 난간길의 끝
const LANTERNS: [Vec3; 2] = [Vec3::new(SHAFT + 16.6, WEST, 5.0), Vec3::new(SHAFT + 61.4, EAST, 5.0)];

/// 카메라를 보는 탑의 겉면. x의 범위와 높이의 범위를 층으로 나눠 채운다.
fn flank(out: &mut Vec<Instance>, [a, b]: [f32; 2], [low, high]: [f32; 2], z: f32) {
    let (wide, tall) = (((b - a) / 4.0).round().max(1.0), ((high - low) / 6.0).round().max(1.0));
    for i in 0..wide as u32 {
        for k in 0..tall as u32 {
            let at = Vec3::new(SHAFT + a + (i as f32 + 0.5) * (b - a) / wide, low + k as f32 * (high - low) / tall, z);
            stone(out, ShaftFlank, at, Quat::IDENTITY, Vec3::new((b - a) / wide / 4.0, (high - low) / tall / 6.0, 1.0));
        }
    }
}

/// 층계참과 굴뚝, 사슬에 매단 난간길, 쇠 활.
pub fn decor(out: &mut Vec<Instance>) {
    let v = Vec3::new;
    let still = Quat::IDENTITY;
    let [north, south] = tumble::DEEP;
    for (n, ([a, b], [low, high])) in STONES.into_iter().enumerate() {
        let back = if n == 2 { FACE } else { north };
        let (x, z) = (SHAFT + a.midpoint(b), back.midpoint(south));
        let count = ((b - a) / 5.0).round().max(1.0);
        for k in 0..count as u32 {
            let at = v(SHAFT + a + (k as f32 + 0.5) * (b - a) / count, high, z);
            path(out, Causeway, at, Quat::from_rotation_y(if k % 2 == 0 { 0.0 } else { PI }), v((b - a) / count / 4.83, 1.0, (south - back) / 13.6));
        }
        // 돌로 쌓은 몸통. 얇은 것은 밑에 돌이 매달려 있어 몸통이 없다.
        if high - low > 1.1 {
            let mut rig = Rig { material: BRICK, ..Rig::new(out, v(x, 0.0, z), still) };
            rig.part(Box, [0.0, (low + high) / 2.0 - 0.4, 0.0], [b - a - 0.1, high - low - 0.8, south - back - 0.3], THEME.wall.1);
            if high - low > 4.5 {
                flank(out, [a, b], [low, high - 0.3], south - 0.15);
            } else {
                stone(out, HallArcade, v(x, low - 0.1, south - 0.2), still, v((b - a) / 8.0, (high - low) / 4.0, 0.9));
            }
        }
    }
    for ([a, b], y) in WALKS {
        let deep = if y == tumble::MIDDLE { 4.4 } else { south };
        let count = ((b - a) / 4.0).round();
        for k in 0..count as u32 {
            let at = v(SHAFT + a + (k as f32 + 0.5) * (b - a) / count, y, (FACE + deep) / 2.0);
            out.push(instance(ManorWalk, at, still, v((b - a) / count / 4.0, 1.0, (deep - FACE) / 4.2), Vec3::splat(1.25).extend(1.0), PLAIN));
        }
        // 난간길을 매단 가는 사슬. 앞 가장자리에만 있어 사람을 거의 가리지 않는다.
        let hung = ((b - a) / 10.0).round().max(1.0);
        for k in 0..=hung as u32 {
            let at = v(SHAFT + a + 0.3 + (b - a - 0.6) * k as f32 / hung, y - 0.3, deep - 0.1);
            devices::cord(out, CordChain, at, at.with_y(VAULT), 1.1);
        }
    }
    // 서쪽 굴뚝의 두 벽. 무너진 탑의 속벽이라 벽돌이 드러나 있다.
    for (a, b, low, high) in [(0.0, 3.7, WEST, NEST + 6.0), (8.85, 9.6, WEST + 3.2, NEST - 1.0)] {
        let mut rig = Rig { material: BRICK, ..Rig::new(out, v(SHAFT + (a + b) / 2.0, (low + high) / 2.0, (north + south) / 2.0), still) };
        rig.part(Box, [0.0; 3], [b - a, high - low, south - north], THEME.wall.1);
        if b - a > 2.0 {
            flank(out, [a, b], [low, high], south);
        } else {
            for k in 0..((high - low) / 3.0) as u32 {
                stone(out, Buttress, v(SHAFT + (a + b) / 2.0, low + 3.0 * k as f32, south - 0.1), still, v((b - a) / 1.1, 1.0, 0.8));
            }
        }
        path(out, BankDeck, v(SHAFT + (a + b) / 2.0, high + 0.05, (north + south) / 2.0), still, v((b - a) / 4.0, 0.3, (south - north) / 6.7));
    }
    for x in [9.2] {
        for z in [-5.0, 4.6] {
            devices::cord(out, CordChain, v(SHAFT + x, WEST + 3.2, z), v(SHAFT + x, WEST, z), 1.6);
        }
    }
    // 두 끝벽은 높은 갱의 옆구리다. 층마다 불 켜진 창과 돌띠가 돈다.
    for (x, turn) in [(-0.03, FRAC_PI_2), (76.03, -FRAC_PI_2)] {
        for (n, y) in [-6.0, 8.0, 22.0, 36.0].into_iter().enumerate() {
            super::bank(out, SHAFT + x, y, turn, v(1.2, 1.7, 1.2), &[2.0, 10.0, 18.0]);
            for z in [-2.0, 6.0, 14.0, 22.0] {
                relics::lamp(out, v(SHAFT + x + turn.signum() * 0.9, y + 5.0, z), Quat::from_rotation_y(turn), 1.3);
                if n > 0 {
                    stone(out, HallArcade, v(SHAFT + x, y - 4.6, z), Quat::from_rotation_y(turn), v(1.0, 0.8, 0.8));
                }
            }
        }
    }
    // 서쪽 벽의 쌓은 탑. 층계참들이 여기서 나온다.
    gothic::window(out, v(SHAFT + 11.0, 14.0, north - 0.35), still, [3.4, 6.0], super::VEIL, Some(hex(0x8a9ae0)));
    gothic::window(out, v(SHAFT + 69.0, 32.0, north - 0.35), still, [3.4, 6.0], super::VEIL, Some(hex(0xd08a4a)));
    gothic::window(out, v(SHAFT + 69.0, 6.0, north - 0.35), still, [3.4, 6.0], super::VEIL, Some(hex(0x8a9ae0)));
    for (x, y) in [(1.2, 0.0), (8.2, 0.0), (73.0, EAST), (70.2, 22.0), (66.0, tumble::MIDDLE), (3.0, WEST), (14.0, NEST), (24.0, tumble::PEAK), (61.6, tumble::PEAK), (70.4, tumble::PEAK)] {
        candle(out, v(SHAFT + x, y, north + 1.0));
    }
    let hub = AT + Vec3::Z * 0.1;
    out.push(instance(ToothRail, hub, still, v(RAIL, RAIL, 1.0), Vec3::splat(1.5).extend(1.0), PLAIN));
    for a in [-44.0f32, -15.0, 15.0, 44.0] {
        let from = hub + Quat::from_rotation_z(-a.to_radians()) * Vec3::Y * 16.9 * RAIL + Vec3::Z * 1.35;
        devices::cord(out, CordChain, from, from.with_y(VAULT), 3.0);
    }
    for foot in LANTERNS {
        out.push(instance(IronCandelabrum, foot, still, Vec3::splat(1.5), Vec3::splat(1.7).extend(1.0), PLAIN));
    }
    for (x, y) in [(24.0, -9.0), (33.0, -12.0), (44.0, -10.0), (53.0, -13.0)] {
        gothic::window(out, v(SHAFT + x, y, north - 0.35), still, [3.0, 5.0], super::VEIL, Some(hex(0xd08a4a)));
    }
    for (x, y) in [(5.4, 27.0), (56.0, 8.0), (71.4, 44.0), (64.6, 15.0)] {
        relics::lamp(out, v(SHAFT + x, y, -4.8), still, 1.5);
        devices::cord(out, CordChain, v(SHAFT + x, y, -4.8), v(SHAFT + x, (y + 16.0).min(VAULT), -4.8), 1.0);
    }
}

pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let Some(floor) = &world.level.floor else { return };
    let c = floor.heart.cradle(TUMBLE);
    if near(world, c) {
        manor(out, c, world, floor.sets[c.set].place(t, (c.at, Quat::IDENTITY)).1, time);
    }
}

fn manor(out: &mut Vec<Instance>, c: &Cradle, world: &World, turn: Quat, time: f32) {
    let v = Vec3::new;
    let still = Quat::IDENTITY;
    let warm = hex(EMBER);
    let spin = |face: usize| Quat::from_rotation_z(face as f32 * FRAC_PI_2);
    let up = |face: usize| (turn * spin(face) * Vec3::Y).y;
    let mut rig = Rig::new(out, c.at, turn);
    for face in 0..4 {
        rig.turned(ManorShell, Vec3::ZERO, spin(face), Vec3::ONE, v(1.12, 1.06, 1.0));
        // 박공의 작은 창에는 아직 불이 켜져 있다.
        for (k, x) in [-3.6f32, 0.0, 3.6].into_iter().enumerate() {
            let at = c.at + turn * spin(face) * v(x, -18.35, 1.53);
            rig.out.push(Instance { form: GLAZED, ..instance(Box, at, turn * spin(face), v(1.15, 1.7, 0.05), (hex(0xffb868) * [1.0, 0.75, 0.9][(face + k) % 3]).extend(1.0), GLOW) });
        }
    }
    rig.turned(ManorCross, Vec3::ZERO, still, Vec3::ONE, Vec3::splat(1.2));
    rig.turned(StumpHorns, Vec3::ZERO, still, v(RAIL, RAIL, 1.0), Vec3::splat(1.3));
    for (k, r) in c.rings().enumerate() {
        rig.lucent(VineRing, turn.inverse() * (world.level.anchors[r].pos - c.at), Quat::from_rotation_z(k as f32 * 1.3), Vec3::ONE, Vec3::splat(1.3));
    }
    // 네 칸: 가운데의 자리와 뒷벽
    let cells = [(-1.0, -HALF, ManorLibrary), (1.0, -HALF, ManorKitchen), (-1.0, SLAB, ManorChapel), (1.0, SLAB, ManorChamber)];
    for (x, foot, wall) in cells {
        rig.turned(wall, v(x * CELL, foot, 0.0), still, Vec3::ONE, Vec3::splat(1.25));
    }
    let window = v(-CELL, SLAB + 3.6, DEEP[0] - 0.5);
    rig.turned(Lancet, window, still, v(1.45, 1.35, 1.0), Vec3::splat(1.15));
    rig.material = GLOW;
    rig.turned(LancetGlass, window + Vec3::Z * 0.01, still, v(1.45, 1.35, 1.0), hex(0xa8c8ff));
    rig.material = PLAIN;
    // 칸마다 네 면이 다 바닥이다. 마루의 결은 그 칸의 것을 따른다.
    for face in 0..4 {
        for (x, y) in [(-CELL, -HALF), (CELL, -HALF), (-CELL, SLAB), (CELL, SLAB)] {
            let at = spin(face) * v(x, y, 0.0);
            let inside = spin(face) * v(x, y + 3.0, 0.0);
            let (floor, tint): (Shape, f32) = match (inside.x > 0.0, inside.y > 0.0) {
                (false, true) => (StumpFlags, 1.35),
                (true, false) => (StumpFlags, 1.05),
                (false, false) => (StumpPlanks, 1.5),
                (true, true) => (StumpPanels, 1.6),
            };
            rig.turned(floor, at, spin(face), v((HALF - SLAB) / 20.0, 1.0, 1.0), Vec3::splat(tint));
        }
    }
    let pulse = 0.55 + 0.25 * (time * 3.0).sin();
    // 바닥쇠는 밟을 수 있는 면에만 드러난다.
    for face in (0..4).filter(|&f| up(f) > 0.3) {
        for y in [-HALF, SLAB] {
            for x in [-STRIKE, STRIKE] {
                let local = spin(face) * v(x, y, -1.0);
                rig.lucent(StrikeDisc, local, spin(face), Vec3::ONE, Vec3::splat(1.1));
                fx::light(rig.out, Box, c.at + turn * (local + spin(face) * Vec3::Y * 0.09), turn * spin(face), v(4.4, 0.01, 4.4), (warm, pulse), (RUNE, tinted(3, 0, 0.0)));
            }
        }
    }
    // 칸마다의 불. 불꽃은 방이 구르는 동안에도 위로 탄다.
    let spot = |p: Vec3| c.at + turn * p;
    let sconces = [(-CELL - 5.2, 4.3), (-CELL + 5.2, 4.3), (CELL - 6.6, 5.0), (CELL + 6.6, 5.0), (-CELL - 4.4, -10.0), (-CELL + 4.4, -10.0), (CELL - 6.2, -11.8), (CELL + 6.2, -11.8)];
    for (n, (x, y)) in sconces.into_iter().enumerate() {
        let z = DEEP[0] + if y < -9.0 && x < 0.0 { 0.65 } else { 0.1 };
        rig.turned(Sconce, v(x, y, z), still, Vec3::splat(1.1), Vec3::splat(1.6));
        let at = spot(v(x, y, z + 0.4));
        fx::flame(rig.out, at + Vec3::Y * 0.25, 0.75, 1.0, n as u32 * 7);
        fx::sprite(rig.out, at + Vec3::Y * 0.3, 6.0, (warm, 0.32 + 0.05 * (time * 7.0 + n as f32 * 2.0).sin()), (0, 0.0, 0.0));
    }
    let hearth = spot(v(CELL, -HALF + 0.55, DEEP[0] + 0.1));
    fx::flame(rig.out, hearth, 2.6, 1.0, 91);
    fx::sprite(rig.out, hearth + Vec3::Y * 0.8, 10.0, (warm, 0.5), (0, 0.0, 0.0));
    fx::sprite(rig.out, spot(window + v(0.0, 2.6, 1.0)), 9.0, (hex(0xa8c8ff), 0.24), (0, 0.0, 0.0));
    calls(rig.out, c, world, time);
    // 쇠 활의 두 등과 그 비탈이 닿는 난간길의 큰 등은 함께 켜져 꺼지지 않는다.
    for (n, side) in [1.0, -1.0].into_iter().enumerate() {
        let lit = c.lamps[n].is_some_and(|s| world.level.switches[s].on_until > 0);
        let at = c.at + Quat::from_rotation_z(-side * FRAC_PI_6) * Vec3::Y * 17.3 * RAIL + Vec3::Z * 1.7;
        rig.out.push(instance(Ball, at, still, Vec3::splat(1.1), (if lit { warm * 3.0 } else { hex(0x6a5a48) }).extend(1.0), if lit { GLOW } else { PLAIN }));
        fx::sprite(rig.out, at, if lit { 8.0 } else { 3.4 }, (warm, if lit { 0.9 } else { 0.22 + 0.12 * (time * 3.0).sin() }), (0, 0.0, 0.0));
        let foot = LANTERNS[n];
        if lit {
            fx::flame(rig.out, foot + Vec3::Y * 2.6, 1.6, 1.0, 17 + n as u32);
            fx::floor(rig.out, foot.with_z(3.4) + v(side * 3.0, 0.1, 0.0), 3.6, (warm, 0.5), (3, 0.0));
        }
        fx::sprite(rig.out, foot + Vec3::Y * 2.8, if lit { 7.5 } else { 3.0 }, (warm, if lit { 0.7 } else { 0.2 + 0.1 * (time * 3.0).sin() }), (0, 0.0, 0.0));
    }
    // 걸린 비탈 위로 불씨가 줄지어 올라 이어진 난간길을 가리킨다. 동쪽이 들리면 아래 칸의, 서쪽이 들리면 위 칸의 바닥이 길이다.
    if c.caught() {
        let face = (0..4).max_by(|&a, &b| up(a).total_cmp(&up(b))).unwrap_or(0);
        let lie = turn * spin(face);
        let (y, from, to) = if c.westward() { (SLAB, -1.0, -14.0) } else { (-HALF, -1.0, 14.0) };
        for k in 0..6 {
            let p = (k as f32 / 6.0 + time * 0.22).fract();
            fx::light(rig.out, Box, c.at + lie * v(from + (to - from) * p, y + 0.12, 0.3), lie, v(1.6, 0.01, 1.6), (warm, 1.2 * (p * PI).sin()), (RUNE, tinted(3, 0, 0.0)));
        }
        let edge = c.at + lie * v(to, y + 1.2, 0.3);
        fx::sprite(rig.out, edge, 4.5, (warm, 0.35 + 0.1 * (time * 4.0).sin()), (0, 0.0, 0.0));
    }
}
