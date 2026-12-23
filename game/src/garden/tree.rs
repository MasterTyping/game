//! 쌍둥이 나선 나무의 껍질과 가지와 잎.

use glam::{Quat, Vec3};
use sim::level::{Level, Look};
use std::f32::consts::{FRAC_PI_2, TAU};

use super::{LEAVES, PETALS, turf};
use crate::models::{Rig, hex, random};
use crate::render::{GRASS, Instance, PLAIN, WOOD};
use crate::shapes::Shape::*;

const BARK: [u32; 3] = [0x9a6b43, 0x865a38, 0xa97a4e];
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
        for i in 0..7 {
            let seed = side * 7 + i;
            let wide = 1.5 + random(seed) * 0.7;
            let spot = turn * Vec3::new(i as f32 * 1.6 - 4.8, TALL / 2.0, TRUNK - 0.35);
            rig.turned(Cylinder, spot, turn, Vec3::new(wide, TALL, 1.2 + random(seed + 40) * 0.3), hex(BARK[seed as usize % 3]));
        }
        // 땅으로 뻗은 뿌리. 밟히지 않게 낮다.
        for i in 0..3 {
            let way = turn * Quat::from_rotation_y((i as f32 - 1.0) * 0.45);
            rig.turned(Cone, way * Vec3::new(0.0, 0.0, 8.0), way * Quat::from_rotation_x(FRAC_PI_2), Vec3::new(1.5, 6.5, 0.5), hex(BARK[i % 3]));
        }
    }
    // 줄기를 감아 오르는 덩굴
    rig.material = GRASS;
    for i in 0..220 {
        let up = i as f32 / 220.0;
        let turn = up * TAU * 4.0;
        // 네모난 둘레를 따라 돈다.
        let round = Vec3::new(turn.sin(), 0.0, turn.cos());
        let spot = round * (TRUNK + 0.35) / round.x.abs().max(round.z.abs()) + Vec3::Y * (1.0 + up * 46.0);
        let size = 0.6 + random(i) * 0.5;
        rig.turned(Bush, spot, Quat::from_rotation_y(turn + i as f32), Vec3::splat(size), hex(LEAVES[i as usize % 3]));
        if i % 9 == 0 {
            rig.turned(Flower, spot + round * 0.45, Quat::from_rotation_y(turn), Vec3::splat(0.6), hex(PETALS[i as usize / 9 % 3]));
        }
    }
    // 꼭대기를 받치는 잎 뭉치
    for i in 0..64 {
        let turn = i as f32 / 32.0 * TAU;
        let far = if i < 32 { 6.6 } else { 5.2 };
        let size = 2.6 + random(i + 300) * 1.4;
        rig.turned(Bush, Quat::from_rotation_y(turn) * Vec3::Z * far + Vec3::Y * if i < 32 { 47.9 } else { 46.6 }, Quat::from_rotation_y(i as f32), Vec3::new(size, size * 0.6, size), hex(LEAVES[i as usize % 3]));
    }
    for b in level.blocks.iter().filter(|b| b.look == Look::Prop && b.half.y < 1.0 && b.center.y > 1.0 && (at..at + AXIS * 2.0).contains(&b.center.x)) {
        let to = b.center - Vec3::Y * b.half.y - axis;
        let flat = to.with_y(0.0);
        // 줄기에서 자리 밑으로 뻗은 가지
        if flat.length() > 1.0 {
            let from = flat.normalize() * TRUNK * 0.8 + Vec3::Y * (to.y - 2.6);
            let tip = to + flat.normalize() * b.half.min_element() - Vec3::Y * 0.3;
            for (n, wide) in [1.5, 1.0].into_iter().enumerate() {
                let end = from.lerp(tip, [0.6, 1.0][n]);
                rig.material = WOOD;
                rig.turned(Cylinder, from.midpoint(end), Quat::from_rotation_arc(Vec3::Y, (end - from).normalize()), Vec3::new(wide, from.distance(end), wide), hex(BARK[n]));
            }
        }
        turf(&mut rig, b.center + Vec3::Y * b.half.y - axis, b.half.x, b.half.z);
    }
    // 마른 그루터기와, 높은 곳의 구멍
    rig.material = WOOD;
    let stump = Vec3::new(-16.5, 0.0, 12.0);
    rig.turned(Ring, stump + Vec3::Y * 0.35, Quat::IDENTITY, Vec3::new(5.4, 2.6, 5.4), hex(BARK[1]));
    for i in 0..7 {
        let way = Quat::from_rotation_y(i as f32 / 7.0 * TAU);
        rig.turned(Cone, stump + way * Vec3::new(0.0, 0.1, 3.2), way * Quat::from_rotation_x(FRAC_PI_2), Vec3::new(0.8, 2.0, 0.4), hex(BARK[i % 3]));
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
