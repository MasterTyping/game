//! 추의 방 한가운데, 높은 방을 가로지르는 큰 시계추와 그것을 돌리는 시계.

use glam::{Quat, Vec3};
use sim::castle::{Floor, Place};
use sim::clock::{ARM, CAR_HALF, GAP, GREAT, PENDULUM, SPANS, VAST, WEIGHTS};
use std::f32::consts::{FRAC_PI_2, TAU};

use super::{AGED, BRASS, IRON, THEME, dial, gear};
use crate::dressing::gothic;
use crate::models::{DARK, Rig, hex};
use crate::render::{Instance, PLAIN, STONE};
use crate::shapes::Shape::*;

const MIDDLE: f32 = (GAP[0] + GAP[1]) / 2.0;
const FACE_AT: f32 = 17.0;

pub fn decor(out: &mut Vec<Instance>) {
    let mut rig = Rig::new(out, Vec3::X * SPANS[PENDULUM][0], Quat::IDENTITY);
    let [north, south] = VAST;
    // 북쪽 벽을 거의 채우는 시계판. 방에 들어서면 추 너머로 보인다.
    dial(&mut rig, Vec3::new(MIDDLE, FACE_AT, north + 0.5), 24.0, Quat::IDENTITY);
    rig.material = STONE;
    for x in [GREAT[0] + 3.0, GAP[0] + 1.6, GAP[1] - 1.6, GREAT[1] - 3.0] {
        rig.part(Box, [x, 15.0, north + 0.7], [2.0, 38.0, 1.4], THEME.wall.1);
        for y in [0.4, 9.0, 33.0] {
            rig.part(Box, [x, y, north + 0.8], [2.5, 0.8, 1.9], THEME.trim);
        }
    }
    rig.material = PLAIN;
    // 건너편 어깨벽의 큰 창. 추를 타는 내내 앞에 보인다.
    let style = gothic::style(Place::Clock);
    let at = Vec3::new(SPANS[PENDULUM][0] + GREAT[1], 4.0, north + 5.0);
    crate::hall::window(rig.out, at, Quat::from_rotation_y(-FRAC_PI_2), Vec3::new(1.7, 2.2, 1.0), hex(style.stone), hex(style.panes[0]));
    // 추의 축을 받치는 두 들보와 다리
    let top = ARM - 3.0;
    for z in [-3.2, 3.2] {
        rig.part(Box, [MIDDLE, top + 1.4, z], [GREAT[1] - GREAT[0], 0.9, 0.9], IRON);
        rig.part(Box, [MIDDLE, top + 1.95, z], [GREAT[1] - GREAT[0], 0.2, 1.2], BRASS);
        for x in [GREAT[0] + 1.0, GREAT[1] - 1.0] {
            rig.part(Cylinder, [x, top / 2.0, z * 4.6], [1.0, top + 2.6, 1.0], IRON);
            rig.part(Box, [x, top + 1.4, z * 2.8], [1.0, 0.9, z.abs() * 3.8], IRON);
            rig.part(Cylinder, [x, 0.5, z * 4.6], [1.7, 1.0, 1.7], BRASS);
        }
    }
    for x in [GREAT[0] + 6.0, GREAT[1] - 6.0] {
        gothic::lamp(rig.out, Vec3::new(SPANS[PENDULUM][0] + x, 3.4, north + 0.1), Quat::IDENTITY, 0.0, 0xff9a3c);
    }
    // 틈 옆에 매달린 분동의 사슬
    for (x, y, z) in WEIGHTS {
        for (dx, dz) in [(-1.5, -1.5), (1.5, 1.5)] {
            rig.part(Cylinder, [x + dx, y + 15.0, z + dz], [0.14, 30.0, 0.14], IRON);
        }
        rig.part(Cylinder, [x, y - 1.6, z], [2.4, 1.8, 2.4], BRASS);
    }
    rig.part(Box, [MIDDLE, 32.0, south - 5.0], [GREAT[1] - GREAT[0], 0.7, 0.7], IRON);
}

pub fn scene(out: &mut Vec<Instance>, floor: &Floor, level: &sim::level::Level, time: f32) {
    let front = Quat::from_rotation_x(FRAC_PI_2);
    for m in &floor.movers {
        let Some(arm) = &m.arm else { continue };
        let car = level.blocks[m.block].center;
        let rod = car - arm.pivot;
        let lean = Quat::from_rotation_arc(Vec3::NEG_Y, rod.normalize());
        let mut rig = Rig::new(out, arm.pivot, Quat::IDENTITY);
        // 축과 그 양쪽의 톱니. 추가 흔들리는 만큼 되감긴다.
        rig.turned(Cylinder, Vec3::ZERO, front, Vec3::new(1.6, 8.0, 1.6), hex(BRASS));
        for (z, wide, metal) in [(-2.0, 9.0, 0), (2.0, 7.0, 1)] {
            gear(&mut rig, Vec3::Z * z, Quat::from_rotation_z(lean.to_scaled_axis().z * 2.0), wide, metal);
        }
        for z in [-1.5, 1.5] {
            // 사람이 지나는 가운데는 비우고 양쪽 두 가닥으로 매단다.
            let side = Vec3::Z * z;
            rig.turned(Cylinder, rod * 0.45 + side, lean, Vec3::new(0.34, ARM * 0.9, 0.34), hex(AGED[1]));
        }
        rig.turned(Cylinder, rod * 0.86, front, Vec3::new(0.5, 3.6, 0.5), hex(IRON));
        for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let foot = car - arm.pivot + Vec3::new(x, 0.1, z) * (CAR_HALF - 0.2);
            let head = rod * 0.86 + Vec3::Z * z * 1.6;
            let turn = Quat::from_rotation_arc(Vec3::Y, (head - foot).normalize());
            rig.turned(Cylinder, head.midpoint(foot), turn, Vec3::new(0.16, head.distance(foot), 0.16), hex(IRON));
        }
        // 발판 밑의 큰 추
        rig.turned(Cylinder, car - arm.pivot - Vec3::Y * 3.15, front, Vec3::new(5.4, 1.4, 5.4), hex(AGED[0]) * 0.6);
        rig.turned(Cylinder, car - arm.pivot - Vec3::Y * 3.15, front, Vec3::new(4.0, 1.6, 4.0), hex(AGED[1]) * 0.7);
        // 시계판의 바늘
        let face = Vec3::new(0.0, FACE_AT, 0.0) + Vec3::Y * -arm.pivot.y + Vec3::Z * (VAST[0] + 0.7);
        for (long, thick, turn) in [(9.0, 0.8, time * TAU / 24.0), (6.0, 1.1, time * TAU / 288.0 + 2.0)] {
            let turn = Quat::from_rotation_z(-turn);
            rig.turned(Box, face + turn * Vec3::Y * long * 0.42, turn, Vec3::new(thick, long, 0.2), hex(DARK));
        }
    }
}
