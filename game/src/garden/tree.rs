//! 쌍둥이 나선 나무의 껍질과 가지와 잎.

use glam::{Quat, Vec3};
use sim::level::{Level, Look};
use std::f32::consts::{FRAC_PI_2, TAU};

use super::{LEAVES, turf};
use crate::rooms::candles;
use crate::models::{Rig, hex, random};
use crate::render::{CLIFF, GRASS, Instance};
use crate::shapes::Shape::*;

/// 줄기의 가운데와 반지름, 꼭대기.
const AXIS: f32 = 24.0;
const TRUNK: f32 = 5.0;
const TALL: f32 = 49.3;
/// 말라 죽은 참나무의 잿빛. 모형도 바위 그림도 적갈색이라 붉은 쪽보다 푸른 쪽을 크게 올려야 잿빛이 된다.
const DEAD: Vec3 = Vec3::new(3.5, 8.0, 18.0);
/// 줄기에서 뻗은 가지 끝의 촛대. 안내판과 오르내리는 길을 비킨다.
const PERCHES: [[f32; 3]; 9] = [[-6.2, 7.0, -1.0], [-1.5, 25.0, -6.4], [-6.2, 31.0, -4.4], [-3.4, 32.6, 6.4], [-10.8, 35.6, 4.2], [3.2, 36.0, 11.6], [8.0, 39.6, 8.4], [12.6, 43.0, -4.2], [-6.6, 39.2, -5.6]];

pub fn decor(out: &mut Vec<Instance>, level: &Level, at: f32) {
    let axis = Vec3::X * (at + AXIS);
    // 널의 결이 보이지 않게 바위의 결을 입힌다.
    let mut rig = Rig { material: CLIFF, ..Rig::new(out, axis, Quat::IDENTITY) };
    // 줄기의 네 면을 덮는 껍질
    for side in 0..4 {
        let turn = Quat::from_rotation_y(side as f32 * FRAC_PI_2);
        // 껍질 한 폭은 높이가 7이다. 이웃한 폭끼리 어긋나게 쌓는다.
        for i in 0..40 {
            let (column, row) = (i % 5, i / 5);
            let shift = if column % 2 == 0 { 0.0 } else { -3.5 };
            let y = (row as f32 * 7.0 + 3.5 + shift).min(TALL - 3.5);
            let spot = turn * Vec3::new((column as f32 - 2.0) * 2.25, y, TRUNK - 0.25);
            rig.turned(Bark, spot, turn, Vec3::new(3.5, 3.5, 3.5 * (0.9 + random(side * 5 + column) * 0.5)), DEAD * (0.85 + random(side * 5 + column + 40) * 0.25));
        }
        // 땅으로 뻗은 뿌리. 밟히지 않게 낮다.
        for x in [-2.7, 2.2] {
            rig.turned(Root, turn * Vec3::new(x, 0.0, TRUNK + 0.2), turn, Vec3::new(if x < 0.0 { 1.0 } else { -1.0 }, 0.8, 1.0), DEAD);
        }
    }
    // 줄기를 감아 오르는 덩굴
    rig.material = GRASS;
    for i in 0..60 {
        let up = i as f32 / 60.0;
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
    }
    // 꼭대기를 받치는 잎 뭉치
    for i in 0..28 {
        let turn = i as f32 / 14.0 * TAU;
        let far = if i < 14 { 6.6 } else { 5.2 };
        let size = 2.6 + random(i + 300) * 1.4;
        rig.turned(Bower, Quat::from_rotation_y(turn) * Vec3::Z * far + Vec3::Y * if i < 14 { 47.7 } else { 46.4 }, Quat::from_rotation_y(i as f32), Vec3::new(size, size * 0.6, size) * 0.44, hex(0x8a9c80));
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
                rig.material = CLIFF;
                rig.turned(Bough, from, Quat::from_rotation_arc(Vec3::Y, (end - from).normalize()), Vec3::new(wide, from.distance(end), wide), DEAD);
            }
        }
        turf(&mut rig, b.center + Vec3::Y * b.half.y - axis, b.half.x, b.half.z);
    }
    // 마른 그루터기와, 높은 곳의 구멍
    rig.material = CLIFF;
    let stump = Vec3::new(-16.5, 0.0, 12.0);
    for i in 0..8 {
        let way = Quat::from_rotation_y(i as f32 / 8.0 * TAU);
        rig.turned(Bark, stump + way * Vec3::Z * 2.05 + Vec3::Y * 0.42, way, Vec3::new(2.6, 0.55 + random(i + 80) * 0.12, 1.6), DEAD);
        rig.turned(Root, stump + way * Vec3::Z * 2.3, way, Vec3::new(0.4, 0.5, 0.25), DEAD);
    }
    // 숨었다가 나오는 가지에는 불을 둘 수 없어, 그 곁의 줄기에서 뻗은 마른 가지에 촛대를 세운다.
    for [x, y, z] in PERCHES {
        let tip = Vec3::new(x, y - 0.25, z);
        let from = tip.with_y(0.0).normalize() * TRUNK * 0.8 + Vec3::Y * (y - 1.6);
        rig.turned(Bough, from, Quat::from_rotation_arc(Vec3::Y, (tip - from).normalize()), Vec3::new(1.0, from.distance(tip), 1.0), DEAD);
    }
    candles(out, at + AXIS, &PERCHES);
    candles(out, at + AXIS, &[
        // 뿌리 사이와 네 귀퉁이의 길가
        [-7.6, 0.0, 7.6], [7.6, 0.0, 7.6], [7.6, 0.0, -7.6], [-7.6, 0.0, -7.6], [-14.0, 0.0, -2.0], [15.0, 0.0, 2.0],
        // 가지 위
        [-10.2, 12.4, 16.2], [12.8, 12.4, 13.8], [19.2, 20.4, -3.2], [-16.0, 27.0, -13.8], [-19.3, 28.0, 5.8], [12.6, 20.4, 3.4], [-18.8, 29.4, 17.6], [22.4, 31.6, 15.9], [3.5, 40.4, -18.5], [5.2, 50.0, -5.2], [-5.2, 50.0, -5.2], [5.2, 50.0, 1.6],
    ]);
}
