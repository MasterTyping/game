//! 쌍둥이 나선 나무의 껍질과 가지와 잎.

use glam::{Quat, Vec3};
use sim::level::{Block, Level, Look};
use sim::World;
use sim::rooms::maw;
use std::f32::consts::{FRAC_PI_2, TAU};

use super::{LEAVES, SPANS};
use crate::fx;
use crate::rooms::candles;
use crate::models::{Rig, hex, instance, random};
use crate::theatre::{self, PROUD, stone};
use crate::render::{CLIFF, GRASS, Instance};
use crate::shapes::Shape::{self, *};

/// 줄기의 가운데와 반지름, 꼭대기.
const AXIS: f32 = 24.0;
const TRUNK: f32 = 5.0;
/// 말라 죽은 참나무의 잿빛. 모형도 바위 그림도 적갈색이라 붉은 쪽보다 푸른 쪽을 크게 올려야 잿빛이 된다.
const DEAD: Vec3 = Vec3::new(3.5, 8.0, 18.0);
/// 줄기에서 뻗은 가지 끝의 촛대. 오르내리는 길을 비킨다.
const PERCHES: [[f32; 3]; 9] = [[-6.2, 7.0, -1.0], [-1.5, 25.0, -6.4], [-6.2, 31.0, -4.4], [-3.4, 32.6, 6.4], [-10.8, 35.6, 4.2], [3.2, 36.0, 11.6], [8.0, 39.6, 8.4], [12.6, 43.0, -4.2], [-6.6, 39.2, -5.6]];

pub fn decor(out: &mut Vec<Instance>, level: &Level, at: f32) {
    let axis = Vec3::X * (at + AXIS);
    // 네 토막을 쌓은 줄기. 끝은 네 쪽이 같아 90도씩 돌려 같은 결이 되풀이되지 않는다.
    for (n, shape) in [TreeFoot, TreeMid, TreeMid, TreeTop].into_iter().enumerate() {
        bark(out, shape, axis + Vec3::Y * n as f32 * 13.0, Quat::from_rotation_y(n as f32 * FRAC_PI_2), Vec3::ONE);
    }
    for b in level.blocks.iter().filter(|b| ours(b, axis) && !level.gates.iter().any(|g| level.blocks[g.block].center == b.center)) {
        branch(out, axis, b);
    }
    let current = level.floor.iter().flat_map(|f| &f.currents).find(|c| c.stop.is_some());
    if let Some(c) = current {
        // 바람이 새어 나오는 옹이와, 기둥이 부러져 나간 자리
        let (spot, turn) = maw(c);
        bark(out, TreeKnot, spot - turn * Vec3::Z * 0.2, turn, Vec3::splat(0.62));
    }
    // 방을 두른 참사회의 돌의자. 울타리 너머라 밟지 않는다.
    for side in 0..4 {
        let turn = Quat::from_rotation_y(side as f32 * FRAC_PI_2);
        for k in -3..=3 {
            let shape = if (k + side) % 3 == 0 { TreeBenchTorn } else { TreeBench };
            stone(out, shape, axis + turn * Vec3::new(4.6, 0.0, k as f32 * 7.0), turn, Vec3::ONE);
        }
    }
    for (x, z) in [(0.0, 11.0), (-13.0, -9.0), (12.0, -12.0), (15.0, 9.0), (-9.0, 17.0)] {
        stone(out, TreeHeave, axis + Vec3::new(x, 0.0, z), Quat::from_rotation_y(x), Vec3::ONE);
    }
    let mut rig = Rig { material: CLIFF, ..Rig::new(out, axis, Quat::IDENTITY) };
    // 줄기를 감아 오르는 덩굴
    rig.material = GRASS;
    for i in 0..60 {
        let up = i as f32 / 60.0;
        let turn = up * TAU * 4.0;
        // 네모난 둘레를 따라 돈다.
        let round = Vec3::new(turn.sin(), 0.0, turn.cos());
        let spot = round * (TRUNK + 0.35) / round.x.abs().max(round.z.abs()) + Vec3::Y * (1.0 + up * 46.0);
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

/// 산 껍질을 입힌 모형.
fn bark(out: &mut Vec<Instance>, shape: Shape, at: Vec3, turn: Quat, size: Vec3) {
    out.push(instance(shape, at, turn, size, Vec3::new(4.0, 6.6, 11.0).extend(1.0), CLIFF));
}

/// 가지가 떠받친 돌바닥인지.
fn ours(b: &Block, axis: Vec3) -> bool {
    b.look == Look::Stage && b.half.y < 0.5 && (b.center - axis).x.abs() < AXIS
}

/// 줄기에서 뻗은 가지와 그것이 움켜쥔 돌바닥. 줄기 속에 숨은 것은 나오는 만큼 가지가 자란다.
fn branch(out: &mut Vec<Instance>, axis: Vec3, b: &Block) {
    let top = b.center + Vec3::Y * b.half.y;
    let to = top - axis;
    let flat = to.with_y(0.0);
    let wide = b.half * 2.0;
    let (shape, size) = match wide.x.max(wide.z) {
        w if w > 11.5 => (TreeCrown, Vec3::new(12.0, 1.0, 12.0)),
        w if w > 5.5 && (to.y * 7.0) as i32 % 2 == 0 => (TreeDeckA, Vec3::new(7.5, 1.0, 7.0)),
        w if w > 5.5 => (TreeDeckB, Vec3::new(7.5, 1.0, 7.0)),
        _ => (TreeDeckS, Vec3::new(5.0, 1.0, 5.0)),
    };
    let scale = Vec3::new(wide.x / size.x, (wide.min_element() / 2.5).clamp(0.55, 1.0), wide.z / size.z);
    stone(out, shape, top + Vec3::Y * PROUD, Quat::IDENTITY, scale);
    // 줄기에 붙은 것에는 가지가 보이지 않는다.
    let out_by = flat.length() - b.half.x.min(b.half.z);
    if flat.length() < TRUNK + 0.5 || out_by < 1.0 {
        return;
    }
    let way = flat / flat.length();
    let side = way.cross(Vec3::Y);
    let thick = (wide.x * wide.z).sqrt() / 7.0;
    for (n, sway) in [(0, -0.9), (1, 1.1)] {
        let from = axis + way * TRUNK * 0.75 + side * sway * 1.6 * thick + Vec3::Y * (to.y - 3.4 - n as f32 * 1.3);
        let tip = top - Vec3::Y * 1.5 * scale.y + side * sway * thick - way * 0.6 * thick;
        let size = (1.5 - 0.45 * n as f32) * thick.max(0.6);
        bark(out, TreeLimb, from, Quat::from_rotation_arc(Vec3::Y, (tip - from).normalize()), Vec3::new(size, from.distance(tip), size));
    }
}

/// 나오고 있는 가지들과 줄기를 감는 바람길.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let Some(floor) = &world.level.floor else { return };
    let Some(c) = floor.currents.iter().find(|c| c.stop.is_some()) else { return };
    let axis = Vec3::X * (SPANS[1][0] + AXIS);
    for g in &world.level.gates {
        let b = &world.level.blocks[g.block];
        if ours(b, axis) && (g.t > 0.0 || (b.center - axis).with_y(0.0).length() > TRUNK) {
            branch(out, axis, b);
            // 바람길을 막을 자리는 그 가지와 함께 나온다.
            let snag = c.stop.unwrap_or_default();
            if ((snag - b.center).abs() - b.half).max_element() < 0.1 && g.t >= 1.0 {
                stone(out, TreeSocket, snag + Vec3::Y * PROUD * 2.0, Quat::IDENTITY, Vec3::ONE);
            }
        }
    }
    // 다음에 뛰어오를 가지를 밝힌다. 두 사람의 길이 같으면 한 번만 그린다.
    let mut steps: Vec<_> = (0..2).filter_map(|i| sim::garden::tree::step(world, i)).collect();
    steps.dedup();
    for (top, wide) in steps {
        let beat = 0.5 + 0.5 * (time * 3.0).sin();
        fx::floor(out, top + Vec3::Y * 0.09, wide.min_element() * (0.7 + 0.12 * beat), (hex(0xffd98a), 0.55 + 0.35 * beat), (3, 0.0));
        fx::sprite(out, top + Vec3::Y * 1.2, 1.6, (hex(0xffd98a), 0.5 + 0.2 * beat), (0, 0.0, 0.0));
    }
    theatre::winds(out, world, floor, Some(1), time, t);
}
