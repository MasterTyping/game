//! 쌍둥이 나선 나무의 껍질과 가지와 잎.

use glam::{Quat, Vec3};
use sim::level::{Level, Look};
use std::f32::consts::{FRAC_PI_2, TAU};

use super::{LEAVES, PETALS, turf};
use crate::models::{Rig, hex, random};
use crate::render::{GRASS, Instance, PLAIN, WOOD};
use crate::shapes::Shape::*;

/// 줄기의 가운데와 반지름, 꼭대기.
const AXIS: f32 = 24.0;
const TRUNK: f32 = 5.0;
const TALL: f32 = 49.3;

pub fn decor(out: &mut Vec<Instance>, level: &Level, at: f32) {
    let axis = Vec3::X * (at + AXIS);
    let mut rig = Rig { material: WOOD, ..Rig::new(out, axis, Quat::IDENTITY) };
    // 줄기의 네 면을 덮는 껍질
    for side in 0..4 {
        let turn = Quat::from_rotation_y(side as f32 * FRAC_PI_2);
        // 껍질 한 폭은 높이가 7이다. 이웃한 폭끼리 어긋나게 쌓는다.
        for i in 0..40 {
            let (column, row) = (i % 5, i / 5);
            let shift = if column % 2 == 0 { 0.0 } else { -3.5 };
            let y = (row as f32 * 7.0 + 3.5 + shift).min(TALL - 3.5);
            let spot = turn * Vec3::new((column as f32 - 2.0) * 2.25, y, TRUNK - 0.25);
            rig.turned(Bark, spot, turn, Vec3::new(3.5, 3.5, 3.5 * (0.9 + random(side * 5 + column) * 0.5)), Vec3::splat(0.85 + random(side * 5 + column + 40) * 0.25));
        }
        // 땅으로 뻗은 뿌리. 밟히지 않게 낮다.
        for x in [-2.7, 2.2] {
            rig.turned(Root, turn * Vec3::new(x, 0.0, TRUNK + 0.2), turn, Vec3::new(if x < 0.0 { 1.0 } else { -1.0 }, 0.8, 1.0), Vec3::ONE);
        }
    }
    // 줄기를 감아 오르는 덩굴
    rig.material = GRASS;
    for i in 0..150 {
        let up = i as f32 / 150.0;
        let turn = up * TAU * 4.0;
        // 네모난 둘레를 따라 돈다.
        let round = Vec3::new(turn.sin(), 0.0, turn.cos());
        let spot = round * (TRUNK + 0.35) / round.x.abs().max(round.z.abs()) + Vec3::Y * (1.0 + up * 46.0);
        // 안내판의 글자를 덩굴이 가리지 않게 비워 둔다.
        if level.signs.iter().any(|s| (axis + spot - s.pos).y.abs() < 3.2 && (axis + spot - s.pos).with_y(0.0).length() < 4.5) {
            continue;
        }
        let size = 0.9 + random(i) * 0.5;
        // 네모난 줄기의 어느 면인지에 따라 그 바깥을 본다.
        let face = Quat::from_rotation_y((turn / FRAC_PI_2).round() * FRAC_PI_2);
        rig.turned(Trail, spot + face * Vec3::Z * 0.45, face * Quat::from_rotation_z(-0.28), Vec3::new(size, size, 1.0), hex(LEAVES[i as usize % 3]));
        if i % 9 == 0 {
            rig.turned(Flower, spot + round * 0.6, Quat::from_rotation_y(turn), Vec3::splat(0.6), hex(PETALS[i as usize / 9 % 3]));
        }
    }
    // 꼭대기를 받치는 잎 뭉치
    for i in 0..64 {
        let turn = i as f32 / 32.0 * TAU;
        let far = if i < 32 { 6.6 } else { 5.2 };
        let size = 2.6 + random(i + 300) * 1.4;
        rig.turned(Bower, Quat::from_rotation_y(turn) * Vec3::Z * far + Vec3::Y * if i < 32 { 47.9 } else { 46.6 }, Quat::from_rotation_y(i as f32), Vec3::new(size, size * 0.6, size) * 0.55, hex(LEAVES[i as usize % 3]));
    }
    for b in level.blocks.iter().filter(|b| b.look == Look::Prop && b.half.y < 1.0 && b.half.min_element() > 0.15 && b.center.y > 1.0 && (at..at + AXIS * 2.0).contains(&b.center.x)) {
        let to = b.center - Vec3::Y * b.half.y - axis;
        let flat = to.with_y(0.0);
        // 줄기에서 자리 밑으로 뻗은 가지
        if flat.length() > 1.0 {
            let from = flat.normalize() * TRUNK * 0.8 + Vec3::Y * (to.y - 2.6);
            // 얇은 자리에서는 가지가 윗면 곁으로 삐져나오지 않게 더 내린다.
            let tip = to + flat.normalize() * b.half.min_element() - Vec3::Y * (0.3 + (0.5 - b.half.y).max(0.0));
            for (n, wide) in [2.0, 1.4].into_iter().enumerate() {
                let end = from.lerp(tip, [0.6, 1.0][n]);
                rig.material = WOOD;
                rig.turned(Bough, from, Quat::from_rotation_arc(Vec3::Y, (end - from).normalize()), Vec3::new(wide, from.distance(end), wide), Vec3::ONE);
            }
        }
        turf(&mut rig, b.center + Vec3::Y * b.half.y - axis, b.half.x, b.half.z);
    }
    // 마른 그루터기와, 높은 곳의 구멍
    rig.material = WOOD;
    let stump = Vec3::new(-16.5, 0.0, 12.0);
    for i in 0..8 {
        let way = Quat::from_rotation_y(i as f32 / 8.0 * TAU);
        rig.turned(Bark, stump + way * Vec3::Z * 2.05 + Vec3::Y * 0.42, way, Vec3::new(2.6, 0.55 + random(i + 80) * 0.12, 1.6), Vec3::ONE);
        rig.turned(Root, stump + way * Vec3::Z * 2.3, way, Vec3::new(0.4, 0.5, 0.25), Vec3::ONE);
    }
    // 바닥의 꽃밭
    rig.material = PLAIN;
    for i in 0..90 {
        let turn = i as f32 * 2.4;
        let far = 9.0 + random(i + 500) * 13.0;
        let spot = Quat::from_rotation_y(turn) * Vec3::Z * far;
        rig.turned(Flower, spot + Vec3::Y * 0.2, Quat::from_rotation_y(turn) * Quat::from_rotation_x(-0.9), Vec3::splat(0.4 + random(i + 600) * 0.3), hex(PETALS[i as usize % 3]));
    }
}
