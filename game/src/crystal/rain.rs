//! 빗물 수로: 굽은 물길을 받친 홍예 다리와, 둑이 터지면 흘러내리는 물과, 무너진 천장으로 들이치는 비.

use glam::{Mat3, Mat4, Quat, Vec3};
use sim::World;
use sim::crystal::floor::{RAIN, SPANS, at};
use sim::crystal::rain::{CISTERN, DAM, HALF, PORCH, POOL, SOLID, TOP, course, flood, lie, pieces, spills};
use std::f32::consts::{FRAC_PI_2, PI};

use super::falls::{sheet, stream};
use super::{LionSpout, THEME, piece};
use crate::dressing::gothic;
use crate::fx;
use crate::models::{Rig, hex, instance, random};
use crate::render::{BRICK, GLOW, Instance};
use crate::shapes::Shape::{self, *};
use sim::castle::Place;

/// 골짜기에 고인 물의 높이.
const POOLED: f32 = -6.4;
/// `mason.py`의 홍예 한 칸의 너비와 기둥 한 토막의 높이, 물길 바닥의 두께.
const BAY: f32 = 8.0;
const PIER: f32 = 4.2;
const BED: f32 = 1.3;
/// 물집 위의 벽에서 물을 쏟는 사자의 입.
const SPOUTS: [(f32, f32, f32); 7] = [(34.0, 34.0, -1.0), (56.0, 33.0, 1.0), (84.0, 33.0, -1.0), (112.0, 30.0, 1.0), (140.0, 25.0, -1.0), (166.0, 22.0, 1.0), (192.0, 18.0, -1.0)];

fn spot(p: Vec3) -> Vec3 {
    at(RAIN, p.x, p.y, p.z)
}

fn put(out: &mut Vec<Instance>, shape: Shape, model: Mat4) {
    let mut stone = instance(shape, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, (hex(THEME.trim) * 2.0).extend(1.0), BRICK);
    stone.model = model;
    out.push(stone);
}

/// `a`에서 `b`로 흐르는 비탈에 누운 물의 방향.
fn along(rot: Quat) -> Quat {
    let (flow, up) = (rot * Vec3::X, rot * Vec3::Y);
    Quat::from_mat3(&Mat3::from_cols((-flow).cross(up), -flow, up))
}

pub fn decor(out: &mut Vec<Instance>) {
    for [from, to] in SOLID {
        let count = ((to - from) / BAY).round();
        let ends: Vec<Vec3> = (0..=count as u32).map(|n| spot(course(from + (to - from) * n as f32 / count)) - Vec3::Y * BED).collect();
        for pair in ends.windows(2) {
            // 기둥은 곧게 서고 홍예만 물길을 따라 기운다.
            let line = (pair[1] - pair[0]) / BAY;
            put(out, RainBay, Mat4::from_cols(line.extend(0.0), Vec3::Y.extend(0.0), line.cross(Vec3::Y).normalize().extend(0.0), pair[0].midpoint(pair[1]).extend(1.0)));
        }
        for (n, foot) in ends.iter().enumerate() {
            let (a, b) = (ends[n.max(1) - 1], ends[(n + 1).min(ends.len() - 1)]);
            let turn = Quat::from_rotation_y(f32::atan2(a.z - b.z, b.x - a.x));
            let inside = [PORCH, CISTERN, POOL].iter().any(|(c, r)| (spot(*c) - *foot).with_y(0.0).length() < r - 1.0);
            let mut top = foot.y;
            while !inside && top > POOLED {
                put(out, RainPier, Mat4::from_rotation_translation(turn, foot.with_y(top)));
                top -= PIER;
            }
        }
    }
    let mut rig = Rig::new(out, Vec3::ZERO, Quat::IDENTITY);
    for (x, y, side) in SPOUTS {
        piece(&mut rig, LionSpout, at(RAIN, x, y, side * 19.9), Quat::from_rotation_y(if side > 0.0 { PI } else { 0.0 }), Vec3::splat(1.8), Vec3::ONE);
    }
    for (shape, x, y, z, turn) in [(HoodedStatue, 3.4, TOP, -5.8, FRAC_PI_2), (BrokenColumn, 1.8, TOP, 6.8, 0.4), (HoodedStatue, 86.4, CISTERN.0.y, -7.4, 0.3), (KnightBust, 91.4, CISTERN.0.y, 7.5, PI), (HoodedStatue, 219.0, 0.0, -8.6, 0.0), (BrokenColumn, 214.6, 0.0, 9.0, 0.8)] {
        crate::dressing::heart::put(rig.out, shape, at(RAIN, x, y, z), Quat::from_rotation_y(turn), 1.5);
    }
    let lamp = hex(gothic::style(Place::Crystal).lamp);
    for (x, y, z) in [(12.0, TOP, -7.4), (12.0, TOP, 7.4), (81.6, CISTERN.0.y, 4.6), (96.4, CISTERN.0.y, -4.4), (209.0, 0.0, 6.6), (224.0, 0.0, -5.2), (224.0, 0.0, 5.2)] {
        gothic::candelabrum(rig.out, at(RAIN, x, y, z), Quat::IDENTITY, lamp);
    }
}

/// 물과 비.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32) {
    let flat = Quat::from_rotation_x(-FRAC_PI_2);
    let long = SPANS[RAIN][1] - SPANS[RAIN][0];
    stream(out, at(RAIN, long / 2.0, POOLED, 0.0), flat, [long, 40.0], 0.05, 6);
    for (n, (x, y, side)) in SPOUTS.into_iter().enumerate() {
        sheet(out, at(RAIN, x, y - 0.4, side * 18.9), Quat::from_rotation_y(if side > 0.0 { PI } else { 0.0 }), [1.7, y - 0.4 - POOLED], 0.6, n as u32);
        fx::sprite(out, at(RAIN, x, POOLED + 0.5, side * 18.4), 4.0, (hex(0xb8d8de), 0.3), (0, 0.0, 0.0));
    }
    // 둑이 가둔 물. 물집의 바닥을 얇게 덮고 있다.
    super::ballroom::stream(out, Cylinder, spot(CISTERN.0) + Vec3::Y * 0.03, Vec3::new(17.6, 0.05, 17.6), 1.0);
    if let Some(front) = flood(world) {
        for (n, [a, b]) in pieces().enumerate().filter(|(_, [a, _])| a.x > DAM && a.x < front) {
            let (middle, rot, far) = lie(spot(a), spot(b));
            stream(out, middle + rot * Vec3::Y * 0.09, along(rot), [HALF * 2.0, far + 0.5], 0.9, 5);
            for side in [-1.0f32, 1.0] {
                if spills(n, side) {
                    // 난간이 무너진 데로 넘친 물
                    let edge = middle + rot * Vec3::new(0.0, 0.06, side * (HALF + 0.75));
                    let away = rot * Vec3::Z * side;
                    sheet(out, edge, Quat::from_rotation_y(away.x.atan2(away.z)), [far, edge.y - POOLED], 0.75, n as u32);
                    fx::sprite(out, edge.with_y(POOLED + 0.6), 4.5, (hex(0xb8d8de), 0.35), (0, 0.0, 0.0));
                }
                // 난간에 부딪혀 이는 거품
                let t = (time * 1.6 + random(n as u32 * 2 + u32::from(side > 0.0))).fract();
                fx::sprite(out, spot(a.lerp(b, t)) + rot * Vec3::new(0.0, 0.25, side * (HALF - 0.3)), 0.9 + 0.5 * t, (hex(0xc8e4e8), 0.4 * (1.0 - t)), (0, 0.0, 0.0));
            }
        }
        // 끊긴 끝에서 쏟아지는 물
        for end in [SOLID[2][1], SOLID[3][1]].into_iter().filter(|x| *x < front) {
            let (lip, before) = (spot(course(end)), spot(course(end - 1.0)));
            let way = lip - before;
            sheet(out, lip + way * 0.4, Quat::from_rotation_y(way.x.atan2(way.z)), [HALF * 2.0, lip.y - POOLED], 1.0, end as u32);
            for i in 0..5 {
                fx::sprite(out, (lip + way * 1.2 + Vec3::Z * (i as f32 - 2.0) * 1.8).with_y(POOLED + 0.8), 5.0, (hex(0xc8e4e8), 0.45), (0, random(i), 0.0));
            }
        }
        // 달려 내려가는 앞머리의 흰 물결
        if front < SOLID[4][1] {
            for i in 0..18 {
                let x = front - random(i) * 5.0;
                fx::sprite(out, spot(course(x)) + Vec3::new(0.0, 0.5 + random(i + 40) * 1.6, (random(i + 80) - 0.5) * HALF * 1.8), 2.0 + random(i + 9) * 1.8, (hex(0xd8eef0), 0.7), (0, random(i), 0.0));
            }
        }
    }
    // 비는 사람의 둘레에만 온다. 앞을 가리지 않게 가늘고 흐리다.
    let mut rig = Rig { material: GLOW, ..Rig::new(out, Vec3::ZERO, Quat::IDENTITY) };
    for p in world.players.iter().flatten() {
        let cell = |v: f32, wide: f32, seed: f32| (seed * wide - v).rem_euclid(wide) - wide / 2.0;
        for i in 0..110 {
            let (x, z) = (p.pos.x + 7.0 + cell(p.pos.x, 34.0, random(i)), p.pos.z + cell(p.pos.z, 30.0, random(i + 200)));
            let y = p.pos.y + 3.0 + cell(p.pos.y + time * 24.0, 20.0, random(i + 400));
            rig.turned(Box, Vec3::new(x, y, z), Quat::from_rotation_z(0.08), Vec3::new(0.02, 0.9, 0.02), hex(0x7fa4b4) * 0.55);
        }
    }
}
