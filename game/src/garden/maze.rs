//! 산울타리 미로의 잎과 꽃, 길을 알리는 돌과 팻말.

use glam::{Quat, Vec3};
use sim::level::{Level, Look, SwitchKind};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::LEAVES;
use crate::models::{Rig, guidepost, hex, random};
use crate::render::{GRASS, Instance, PLAIN, STONE};
use crate::shapes::Shape::*;

/// 남서, 북서, 북동, 남동 뜰과 달아나는 길의 꽃. 어느 뜰에 있는지 색으로 안다.
const PETALS: [u32; 5] = [0xb04c66, 0x5c7cb4, 0xb88c34, 0x8462ac, 0xb8b0b4];

/// `at`은 방의 서쪽 끝 x다.
pub fn decor(out: &mut Vec<Instance>, level: &Level, at: f32) {
    let west = at;
    let mut seed = 9000;
    let mut next = || {
        seed += 1;
        random(seed)
    };
    let yard = |x: f32, z: f32| match (x < 32.0, z < 0.0) {
        _ if x > 65.0 => 4,
        (true, false) => 0,
        (true, true) => 1,
        (false, true) => 2,
        (false, false) => 3,
    };
    for b in level.blocks.iter().filter(|b| b.look == Look::Hedge && super::maze(b.center.x)) {
        let side = b.half.x < b.half.z;
        let (long, thick) = if side { (b.half.z, b.half.x) } else { (b.half.x, b.half.z) };
        let top = b.center.y + b.half.y;
        let turn = b.rot * Quat::from_rotation_y(if side { FRAC_PI_2 } else { 0.0 });
        let mut rig = Rig::new(out, b.center.with_y(0.0), turn);
        // 창턱처럼 높은 울타리는 쌓는다.
        let (count, rows) = (long.round().max(1.0), (top / 3.0).ceil());
        for n in 0..(count * rows) as u32 {
            let (x, y) = ((n as f32 % count * 2.0 + 1.0 - count) * long / count, (n as f32 / count).floor() * top / rows);
            let flip = Quat::from_rotation_y(if next() < 0.5 { PI } else { 0.0 });
            rig.turned(HedgeRow, Vec3::new(x, y, 0.0), flip, Vec3::new((long + 0.03) / count, top / rows / 2.2, thick * 2.0 + 0.06), hex(LEAVES[(next() * 3.0) as usize % 3]));
            // 어느 뜰인지 알리는 꽃
            for face in [-1.0, 1.0] {
                if next() < 0.75 && top > 1.0 {
                    let at = Vec3::new(x + (next() - 0.5) * 1.6, y + 0.6 + next() * 1.3, face * (thick + 0.12));
                    let turn = Quat::from_rotation_y(if face < 0.0 { PI } else { 0.0 }) * Quat::from_rotation_x(-0.4);
                    rig.turned(Flower, at, turn, Vec3::splat(0.5), hex(PETALS[yard(b.center.x - west, b.center.z)]));
                }
            }
        }
        // 양 끝을 막는 돌기둥. 울타리 속에 묻혀 있어 길을 좁히지 않는다.
        if (top - 2.2).abs() < 0.01 && long > 2.0 {
            rig.material = STONE;
            for end in [-1.0, 1.0] {
                rig.turned(GatePost, Vec3::X * end * (long - thick), Quat::IDENTITY, Vec3::new(thick * 2.0 + 0.14, 1.0, thick * 2.0 + 0.14), Vec3::ONE);
            }
        }
    }

    // 잔디에 흩어 핀 꽃
    let mut rig = Rig { material: GRASS, ..Rig::new(out, Vec3::X * at, Quat::IDENTITY) };
    for n in 0..460 {
        let (x, z) = if n < 320 { (1.0 + next() * 62.0, -31.0 + next() * 62.0) } else { (66.0 + next() * 102.0, (next() - 0.5) * 11.0) };
        let floor = level.ground_below(Vec3::new(at + x, 6.0, z));
        if floor.is_none_or(|g| (g.dist - 6.0).abs() > 0.1) {
            continue;
        }
        let turn = Quat::from_rotation_y(next() * TAU) * Quat::from_rotation_x(-FRAC_PI_2 + 0.3);
        rig.turned(Flower, Vec3::new(x, 0.12, z), turn, Vec3::splat(0.4 + next() * 0.3), hex(PETALS[yard(x, z)]));
    }

    // 십자 길에만 돌을 깔아 뜰과 구별한다.
    rig.material = STONE;
    for n in 0..29 {
        let far = -30.0 + n as f32 * 2.1;
        for (x, z) in [(32.0, far), (32.0 + far, 0.0)] {
            if x > 1.0 && (x - 32.0).abs().max(z.abs()) > 2.8 {
                let wide = 1.5 + next() * 0.4;
                rig.turned(Setts, Vec3::new(x + (next() - 0.5) * 0.7, 0.01, z + (next() - 0.5) * 0.7), Quat::IDENTITY, Vec3::new(wide * 1.15, 1.0, wide), Vec3::ONE);
            }
        }
    }

    // 뜰로 들어가는 길목의 팻말. 길 가장자리에 둔다.
    for (x, z, turn) in [(28.9, 7.2, PI), (13.6, -3.2, FRAC_PI_2), (35.1, -25.4, 0.0), (45.4, 3.2, -FRAC_PI_2), (55.0, 3.2, -FRAC_PI_2), (62.6, -3.6, 0.0)] {
        guidepost(out, Vec3::new(at + x, 0.0, z), Quat::from_rotation_y(turn), 1.2);
    }
    // 높이 건 화로를 받치는 돌 선반
    let mut rig = Rig { material: STONE, ..Rig::new(out, Vec3::ZERO, Quat::IDENTITY) };
    for s in level.switches.iter().filter(|s| s.kind == SwitchKind::Brazier && s.pos.y > 2.0 && super::maze(s.pos.x)) {
        let foot = s.pos - Vec3::Y;
        rig.turned(Box, foot - Vec3::Y * 0.15, Quat::IDENTITY, Vec3::new(1.32, 0.3, 1.3), Vec3::ONE);
        rig.turned(Box, (foot - Vec3::Y * 0.3) * Vec3::new(1.0, 0.5, 1.0), Quat::IDENTITY, Vec3::new(0.4, foot.y - 0.3, 0.4), Vec3::ONE);
    }
    // 달아나는 길의 큰 꽃. 끝이 가까울수록 촘촘하다.
    let mut rig = Rig { material: PLAIN, ..Rig::new(out, Vec3::X * at, Quat::IDENTITY) };
    for (n, x) in [72.0, 86.0, 104.0, 112.0, 128.0, 142.0, 150.0, 156.0, 161.0, 165.0].into_iter().enumerate() {
        for side in [-1.0, 1.0] {
            // 달려오는 쪽을 비스듬히 본다.
            let turn = Quat::from_rotation_y(if side < 0.0 { -0.8 } else { 0.8 - PI });
            rig.turned(Bloom, Vec3::new(x, 1.9, side * 5.5), turn, Vec3::splat(0.9), hex(PETALS[n % 4]));
        }
    }
}
