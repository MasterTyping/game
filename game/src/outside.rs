//! 방 바깥의 성. 바닥에서 구름바다까지 내려가는 축대와 벼랑, 떠 있는 바닥의 부서진 밑면, 안개 속의 먼 성을 놓는다.
//!
//! 모두 방의 자리에서 규칙으로 정하고 부딪치지 않는다. 하늘과 구름바다는 셰이더의 `outside`가 그린다.

use glam::{Quat, Vec3};
use sim::castle::{Floor, Place};
use sim::level::{Block, Level, Look};
use std::f32::consts::{FRAC_PI_2, PI};

use crate::dressing::gothic;
use crate::hall::Hall;
use crate::models::{Rig, hex, instance, random, theme};
use crate::render::{BRICK, FAR, Instance, STONE};
use crate::shapes::Shape::{self, *};

/// 구름바다의 높이. 셰이더의 `SEA`와 같아야 한다.
const SEA: f32 = -25.0;
/// `outside.py`가 만든 축대의 너비와 키, 그리고 모형을 줄인 배율
const STEP: f32 = 8.0;
const TALL: f32 = 42.0;
const FOOT: f32 = 10.0;
const DISTANT: f32 = 25.0;
/// 이보다 얇은 바닥은 허공에 떠 있는 것이다.
const THIN: f32 = 0.9;
/// 두께의 절반이 이보다 얇으면 탑이 아니라 벽이다.
const THICK: f32 = 1.3;

/// 먼 성의 도형, 방의 가장자리에서 동쪽과 남쪽으로 떨어진 거리, 도는 각도, 크기. 북쪽에 본성이 서고 다리와 성벽이 좌우로 이어진다.
const CASTLE: [(Shape, [f32; 2], f32, f32); 11] = [
    (FarKeep, [70.0, -300.0], -0.12, 1.0),
    (FarBridge, [-48.0, -286.0], 0.06, 1.0),
    (FarWall, [-140.0, -262.0], 0.22, 1.0),
    (FarBridge, [190.0, -272.0], -0.30, 1.0),
    (FarTower, [236.0, -240.0], 0.4, 1.15),
    (FarTower, [-215.0, -190.0], 1.0, 1.2),
    (FarWall, [210.0, -60.0], -1.35, 1.0),
    (FarWall, [-190.0, 40.0], 1.75, 1.0),
    (FarTower, [150.0, 130.0], 2.6, 1.0),
    (FarBridge, [40.0, 210.0], 3.05, 1.1),
    (FarTower, [-70.0, 190.0], 3.6, 1.2),
];

/// 방을 가까이 두른 성이 방의 가장자리에서 떨어진 거리와 서로의 간격
const NEAR: f32 = 125.0;
const APART: f32 = 105.0;

fn put(out: &mut Vec<Instance>, shape: Shape, at: Vec3, turn: Quat, size: Vec3) {
    out.push(Instance { form: FAR, ..instance(shape, at, turn, size, glam::Vec4::ONE, BRICK) });
}

/// 허공에 뜬 것의 부서진 밑면. `at`은 윗면의 가운데다.
pub fn belly(out: &mut Vec<Instance>, at: Vec3, size: Vec3) {
    put(out, Broken, at, Quat::IDENTITY, size);
}

/// 성 안으로 닫힌 방에서는 밑만 남기고, 조금 트인 방에서는 멀리 선 성만 보인다.
pub fn surround(out: &mut Vec<Instance>, level: &Level, room: Option<usize>, hall: Option<&Hall>) {
    if level.floor.as_ref().is_some_and(|f| f.place == Place::Roof) {
        // 너새의 무대가 선 탑과 골짜기는 방의 폭보다 넓어 `only`가 지나간 뒤에 놓는다.
        return if room == Some(sim::garden::nest::ROOM) { crate::garden::nest::decor(out, level) } else { crate::roof::surround(out, room) };
    }
    if level.floor.as_ref().is_some_and(|f| f.place == Place::Well) {
        return crate::well::surround(out);
    }
    if level.floor.as_ref().is_some_and(|f| f.place == Place::Belfry) {
        return room.into_iter().for_each(|n| crate::belfry::surround(out, n));
    }
    if level.floor.as_ref().is_some_and(|f| f.place == Place::Glass) && room != Some(sim::glass::STAGE) {
        return room.into_iter().for_each(|n| crate::glass::surround(out, n));
    }
    if level.floor.as_ref().is_some_and(|f| f.place == Place::Keep) {
        return room.into_iter().for_each(|n| crate::keep::surround(out, n));
    }
    if level.floor.as_ref().is_some_and(|f| f.place == Place::Steeple) {
        return room.into_iter().for_each(|n| crate::steeple::surround(out, n));
    }
    if level.floor.as_ref().is_some_and(|f| f.place == Place::Summit) {
        return room.into_iter().for_each(|n| crate::summit::surround(out, n));
    }
    let shut = hall.map_or(0.0, |h| h.shut);
    let ends = level.floor.as_ref().zip(room).map(|(f, n)| f.span(n));
    let inside = |b: &&Block| ends.is_none_or(|[west, east]| (west - 1.5..east + 1.5).contains(&b.center.x));
    let blocks: Vec<&Block> = level.blocks.iter().filter(|b| b.half.y > 0.0 && b.look != Look::Unseen).filter(inside).collect();
    // 안뜰의 북쪽은 층층이 선 성이 막아, 그 너머에는 아무것도 놓지 않는다.
    let hub = level.floor.as_ref().is_some_and(|f| f.place == Place::Hub);
    for b in blocks.iter().filter(|b| matches!(b.look, Look::Floor | Look::Slope)) {
        under(out, &blocks, b, hub);
    }
    // 바닥 없이 허공에 선 탑과 단도 밑이 비어 보이지 않게 한다.
    for b in blocks.iter().filter(|b| b.look == Look::Prop && b.half.x.min(b.half.z) > THICK && below(&blocks, b) == f32::MIN) {
        under(out, &blocks, b, hub);
    }
    if let Some((floor, ends)) = level.floor.as_ref().zip(ends).filter(|_| !hub) {
        if shut < 1.0 {
            turrets(out, &blocks, floor, ends);
        }
        let color = hex(theme(floor.place).wall.1);
        blocks.iter().filter(|b| b.half.x.min(b.half.z) <= THICK).for_each(|b| sink(out, &blocks, b, color));
        if floor.place != Place::Shop {
            blocks.iter().filter(|b| matches!(b.look, Look::Prop | Look::Low(_))).for_each(|b| trim(out, &blocks, b, hex(theme(floor.place).trim)));
        }
    }
    if level.floor.as_ref().is_some_and(|f| f.place == Place::Shop) {
        wings(out, &blocks);
    }
    quoins(out, &blocks, hex(level.floor.as_ref().map_or(0xb8a294, |f| theme(f.place).trim)));
    if shut >= 1.0 {
        return;
    }
    // 흙바닥 없이 단만으로 된 방은 모든 상자에서 끝을 잰다.
    let soil = |b: &Block| matches!(b.look, Look::Floor | Look::Stage);
    let bare = !blocks.iter().any(|b| soil(b));
    let lands = || blocks.iter().filter(|b| bare || soil(b));
    let low = lands().map(|b| b.center - reach(b)).fold(Vec3::INFINITY, Vec3::min);
    let high = lands().map(|b| b.center + reach(b)).fold(Vec3::NEG_INFINITY, Vec3::max);
    let [west_end, east_end] = ends.map_or([low.x, high.x], |[west, east]| [low.x.min(west), high.x.max(east)]);
    for (shape, [east, south], turn, size) in CASTLE.into_iter().filter(|c| !hub || c.1[1] > -200.0) {
        // 방이 길어도 가운데에서 보이는 북쪽의 본성은 가운데를 지키고, 옆의 것은 방의 끝에서 떨어뜨린다.
        let x = west_end.midpoint(east_end) + east + if east.abs() > 100.0 { (east_end - west_end) / 2.0 * east.signum() } else { 0.0 };
        let z = if south < 0.0 { low.z } else { high.z } + south;
        put(out, shape, Vec3::new(x, SEA, z), Quat::from_rotation_y(turn), Vec3::splat(DISTANT * size));
    }
    if shut == 0.0 {
        ring(out, [west_end, east_end], [low.z, high.z], hub);
    }
}

/// 방을 가까이 두른 성. 방이 길면 그만큼 이어져 어디를 달려도 옆에 성이 있고, 달려가는 동쪽과 떠나온 서쪽의 가운데에는 본성이 선다.
fn ring(out: &mut Vec<Instance>, [west, east]: [f32; 2], [north, south]: [f32; 2], hub: bool) {
    let center = Vec3::new(west.midpoint(east), SEA, north.midpoint(south));
    let (wide, deep) = (east - west, south - north);
    // 도형의 앞은 +z다. 남, 동, 북, 서의 차례로 돌며 앞이 방을 보게 놓는다.
    for (side, (long, gap)) in [(wide, deep), (deep, wide), (wide, deep), (deep, wide)].into_iter().enumerate() {
        if hub && side == 2 {
            continue;
        }
        let ends = side % 2 == 1;
        let turn = Quat::from_rotation_y(side as f32 * FRAC_PI_2);
        let long = long + NEAR * 2.0;
        let count = (long / APART).round() as u32;
        // 본성이 한가운데에 오도록 두 끝은 홀수로 나눈다.
        let count = if ends { count | 1 } else { count };
        for i in 0..count {
            let seed = side as u32 * 31 + i;
            let keep = ends && i == count / 2;
            let shape = if keep { FarKeep } else { [FarWall, FarTower, FarBridge][(i as usize + side) % 3] };
            let back = gap / 2.0 + NEAR + if keep { 60.0 } else { random(seed) * 45.0 };
            let along = long * ((i as f32 + 0.5) / count as f32 - 0.5);
            let face = turn * Quat::from_rotation_y(PI + (random(seed + 7) - 0.5) * 0.5);
            put(out, shape, center + turn * Vec3::new(along, 0.0, back), face, Vec3::splat(DISTANT * (0.85 + random(seed + 13) * 0.3)));
        }
    }
}

/// 북쪽 벽의 두 끝을 감싼 탑. 벽이 무대 그림처럼 잘려 보이지 않는다. 벽 뒤로 물러서 있어 옆에서 보는 화면을 가리지 않는다.
fn turrets(out: &mut Vec<Instance>, blocks: &[&Block], floor: &Floor, [west, east]: [f32; 2]) {
    let north = |b: &&&Block| b.look == Look::Prop && b.center.x == (west + east) / 2.0 && b.half.x > (east - west) / 2.0 && b.center.z < 0.0 && b.center.y + b.half.y >= 6.0;
    let Some(wall) = blocks.iter().find(north) else { return };
    let (face, top) = (wall.center.z + wall.half.z, wall.center.y + wall.half.y);
    let color = hex(theme(floor.place).wall.1);
    for (n, side) in [-1.0, 1.0].into_iter().enumerate() {
        let wide = 4.6 + random(n as u32 + west as u32) * 0.8;
        let x = wall.center.x + side * (wall.half.x + wide / 2.0 - 0.8);
        // 성가퀴보다 높이 솟아야 벽의 끝으로 보인다.
        let head = top + 2.6 + random(n as u32 * 3 + east as u32) * 2.0;
        let foot = Vec3::new(x, SEA - 8.0, face - wide / 2.0 - 0.2);
        let mut rig = Rig { material: STONE, ..Rig::new(out, foot, Quat::IDENTITY) };
        let tall = head - foot.y;
        rig.turned(Cylinder, Vec3::Y * tall / 2.0, Quat::IDENTITY, Vec3::new(wide, tall, wide), color);
        for (y, much) in [(tall - 0.35, 1.16), (tall - 0.95, 1.08), (tall - 5.0, 1.05), (-2.0 - foot.y, 1.08)] {
            rig.turned(Cylinder, Vec3::Y * y, Quat::IDENTITY, Vec3::new(wide * much, 0.6, wide * much), color * 0.8);
        }
        gothic::roof(out, foot + Vec3::Y * tall, wide * 1.3, wide * 1.9, 0xffffff);
    }
}

/// 상점의 열린 앞면 양옆을 잇는 어두운 벽. 아주 넓은 창에서도 방이 하늘에 뜬 상자로 보이지 않는다.
fn wings(out: &mut Vec<Instance>, blocks: &[&Block]) {
    const WIDE: f32 = 40.0;
    for side in [-1.0f32, 1.0] {
        let Some(wall) = blocks.iter().filter(|b| b.half.z > b.half.x && b.half.y > 4.0).max_by(|a, b| (a.center.x * side).total_cmp(&(b.center.x * side))) else { return };
        let edge = wall.center + Vec3::new(side * (wall.half.x + WIDE / 2.0 - 0.1), 0.0, wall.half.z - 1.0);
        out.push(instance(Box, edge.with_y(0.0), Quat::IDENTITY, Vec3::new(WIDE, 60.0, 1.0), Vec3::new(0.16, 0.12, 0.10).extend(1.0), BRICK));
    }
}

/// 허공에 드러난 높은 벽의 모서리에 엇갈려 쌓은 귀돌. 벽이 칼로 자른 판자처럼 끝나지 않는다.
fn quoins(out: &mut Vec<Instance>, blocks: &[&Block], color: Vec3) {
    const COURSE: f32 = 0.62;
    // `Low`는 이 높이 위로는 보이지 않는다.
    let head = |b: &Block| if let Look::Low(top) = b.look { top } else { b.center.y + b.half.y };
    for b in blocks.iter().filter(|b| matches!(b.look, Look::Prop | Look::Low(_)) && b.rot == Quat::IDENTITY && b.half.x.min(b.half.z) > 0.4) {
        let (top, foot) = (head(b), b.center.y - b.half.y);
        if top - foot < 4.8 {
            continue;
        }
        for (x, z) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
            let corner = b.center + Vec3::new(x * b.half.x, 0.0, z * b.half.z);
            let near = [Vec3::new(x, 0.0, z), Vec3::new(x, 0.0, -z), Vec3::new(-x, 0.0, z)].map(|d| corner + d * 0.3);
            let around: Vec<&&Block> = blocks.iter().filter(|o| near.iter().any(|&p| holds(o, p.with_y(o.center.y)))).collect();
            for n in 0..((top - foot.max(-4.0)) / COURSE) as u32 {
                let y = top - (n as f32 + 0.5) * COURSE;
                if around.iter().any(|o| (o.center.y - o.half.y - COURSE / 2.0..head(o) + COURSE / 2.0).contains(&y)) {
                    continue;
                }
                let [long, short] = [0.95, 0.5].map(|s: f32| [s.min(b.half.x), s.min(b.half.z)]);
                let (wide, deep) = if n % 2 == 0 { (long[0], short[1]) } else { (short[0], long[1]) };
                let at = corner.with_y(y) - Vec3::new(x * (wide / 2.0 - 0.05), 0.0, z * (deep / 2.0 - 0.05));
                out.push(instance(Box, at, Quat::IDENTITY, Vec3::new(wide, COURSE - 0.03, deep), color.extend(1.0), STONE));
            }
        }
    }
}

/// 돌아간 덩어리를 감싼 상자의 절반
fn reach(b: &Block) -> Vec3 {
    let turn = glam::Mat3::from_quat(b.rot);
    turn.x_axis.abs() * b.half.x + turn.y_axis.abs() * b.half.y + turn.z_axis.abs() * b.half.z
}

fn holds(b: &Block, p: Vec3) -> bool {
    ((b.rot.inverse() * (p - b.center)).abs() - b.half).max_element() < 0.0
}

/// `holds`와 같지만, 낮게 보이는 벽은 보이는 높이까지만 친다.
fn fills(blocks: &[&Block], p: Vec3) -> bool {
    blocks.iter().any(|b| holds(b, p) && !matches!(b.look, Look::Low(top) if p.y > top))
}

/// 바로 밑에 있는 것의 가장 높은 윗면. 없으면 `f32::MIN`이다.
fn below(blocks: &[&Block], b: &Block) -> f32 {
    let foot = b.center.y - b.half.y;
    let over = |o: &&&Block| {
        let gap = (o.center - b.center).abs() - reach(o) - reach(b);
        gap.x < 0.0 && gap.z < 0.0 && o.center.y + o.half.y < foot + 0.1
    };
    blocks.iter().filter(over).map(|o| o.center.y + o.half.y).fold(f32::MIN, f32::max)
}

/// `foot`에서 구름까지 내려갈 축대의 배율
fn depth(foot: f32) -> f32 {
    ((foot - SEA + 14.0) / TALL).max(0.75) * FOOT
}

/// 바닥이 끊긴 자리를 건너는 울타리와 허공에 선 얇은 벽을 구름 속까지 내린다. 울타리의 바깥에는 바닥의 것과 같은 축대를 잇는다.
fn sink(out: &mut Vec<Instance>, blocks: &[&Block], b: &Block, color: Vec3) {
    let foot = b.center.y - b.half.y;
    let (along, side, long, thick) = if b.half.x > b.half.z { (Vec3::X, Vec3::Z, b.half.x, b.half.z) } else { (Vec3::Z, Vec3::X, b.half.z, b.half.x) };
    if !matches!(b.look, Look::Prop | Look::Hedge | Look::Low(_)) || foot > 0.1 || b.half.y < 1.0 || below(blocks, b) > f32::MIN {
        return;
    }
    let count = (long * 2.0 / STEP).round().max(1.0);
    let bare = |at: Vec3| [-1.0, 1.0].iter().all(|s| !blocks.iter().any(|o| o.look == Look::Floor && holds(o, at + side * s * (thick + 0.5) - Vec3::Y * 0.5)));
    let spots: Vec<Vec3> = (0..count as u32).map(|i| b.center.with_y(-0.5) + along * long * (2.0 * (i as f32 + 0.5) / count - 1.0)).filter(|&p| bare(p)).collect();
    if spots.is_empty() {
        return;
    }
    let deep = foot - SEA + 8.0;
    Rig { material: STONE, ..Rig::new(out, b.center.with_y(foot - deep / 2.0), Quat::IDENTITY) }.turned(Box, Vec3::ZERO, Quat::IDENTITY, (b.half * 2.0).with_y(deep), color);
    for p in spots.into_iter().filter(|_| along == Vec3::X && foot < -1.0) {
        let way = Vec3::Z * b.center.z.signum();
        put(out, Footing, p.with_y(foot) + way * thick, Quat::from_rotation_y(way.x.atan2(way.z)), Vec3::new(long * 2.0 / count / STEP * FOOT, depth(foot), FOOT));
    }
}

/// 벽과 탑의 마감: 드러난 윗면의 갓돌, 허공에 걸린 밑면의 인방돌.
fn trim(out: &mut Vec<Instance>, blocks: &[&Block], b: &Block, color: Vec3) {
    let low = b.center - b.half;
    let high = if let Look::Low(top) = b.look { (b.center + b.half).with_y(top) } else { b.center + b.half };
    let (tall, thin) = (high.y - low.y, b.half.x.min(b.half.z) <= THICK);
    let mut rig = Rig { material: STONE, ..Rig::new(out, Vec3::ZERO, Quat::IDENTITY) };
    if tall < 2.5 {
        return;
    }
    let sides = [(Vec3::Z, Vec3::X), (Vec3::X, Vec3::Z), (Vec3::NEG_Z, Vec3::X), (Vec3::NEG_X, Vec3::Z)];
    let head = b.center.with_y(high.y);
    // 방을 두른 높은 벽의 머리에는 `hall`이 세운 벽이 이어진다.
    if !(thin && low.y < -1.0 && tall > 6.0) && (thin || tall > 6.0) {
        for (way, along) in sides {
            let (deep, long) = (b.half.dot(way.abs()), b.half.dot(along));
            let count = (long * 2.0).round().max(1.0);
            let at = |x: f32| head + way * deep + along * (x / count * 2.0 - 1.0) * long;
            let open = |n: u32| {
                let p = at(n as f32 + 0.5);
                !fills(blocks, p + way * 0.3 - Vec3::Y * 0.3) && !fills(blocks, p - way * 0.2 + Vec3::Y * 0.2)
            };
            let mut from = 0;
            for n in 0..=count as u32 {
                if n < count as u32 && open(n) {
                    continue;
                }
                if n > from {
                    let (a, z) = (at(from as f32), at(n as f32));
                    let wide = 0.5f32.min(deep + 0.12);
                    rig.turned(Box, a.midpoint(z) + way * (0.12 - wide / 2.0) - Vec3::Y * 0.1, Quat::IDENTITY, along * (a.distance(z) + 0.24) + way.abs() * wide + Vec3::Y * 0.34, color);
                }
                from = n + 1;
            }
        }
    }
    if thin && low.y > 1.0 && !fills(blocks, b.center.with_y(low.y - 0.3)) {
        rig.turned(Box, b.center.with_y(low.y + 0.12), Quat::IDENTITY, (b.half * 2.0 + 0.2).with_y(0.4), color);
    }
}

/// 바닥 하나의 밑. 아래가 비어 있으면 구름까지 축대를 내리고, 떠 있거나 밑에 길이 있으면 부서진 밑면을 단다.
fn under(out: &mut Vec<Instance>, blocks: &[&Block], b: &Block, hub: bool) {
    let foot = b.center.y - b.half.y;
    let (half, turn) = (b.half, Quat::from_rotation_y(b.rot.to_euler(glam::EulerRot::YXZ).0));
    let floor = below(blocks, b);
    if half.y < THIN || floor > SEA || b.look == Look::Slope {
        let (long, wide) = (half.z * 2.0, half.x * 2.0);
        let count = (long / wide.min(12.0)).round().max(1.0);
        let drop = (wide.min(long) * 0.42).min(3.6).min((foot - floor) * 0.3);
        for i in 0..count as u32 {
            let z = -half.z + long * (i as f32 + 0.5) / count;
            // 이웃한 것이 똑같아 보이지 않게 반 바퀴씩 돌린다.
            let flip = Quat::from_rotation_y(if random(i + foot as u32) < 0.5 { 0.0 } else { PI });
            put(out, Broken, b.center + b.rot * Vec3::new(0.0, -half.y, z), b.rot * flip, Vec3::new(wide, drop, long / count));
        }
        return;
    }
    // 바닥을 두른 벽은 바닥 바깥에 1m 두께로 서 있어, 축대도 그만큼 나온다.
    let sides = [0.0, 1.0, 2.0, 3.0].map(|n: f32| {
        let turn = turn * Quat::from_rotation_y(n * FRAC_PI_2);
        let (deep, long) = if n % 2.0 == 0.0 { (half.z, half.x * 2.0) } else { (half.x, half.z * 2.0) };
        let count = (long / STEP).round().max(1.0);
        let spots: Vec<Vec3> = (0..count as u32).map(|i| b.center.with_y(foot) + turn * Vec3::new(-long / 2.0 + long * (i as f32 + 0.5) / count, 0.0, deep)).collect();
        let out = turn * Vec3::Z;
        let walled = spots.iter().any(|&p| blocks.iter().any(|o| o.look != Look::Floor && holds(o, p + out * 0.5 + Vec3::Y * 0.3)));
        (turn, long, count, spots, if walled { 1.0 } else { 0.0 })
    });
    // 모자라면 늘리고, 구름 속에 잠기는 만큼은 남겨 둔다.
    let tall = depth(foot);
    for (n, (turn, long, count, spots, thick)) in sides.iter().enumerate() {
        let (out_way, next, last) = (*turn * Vec3::Z, &sides[(n + 1) % 4], &sides[(n + 3) % 4]);
        // 옆면의 벽 두께만큼 양 끝을 늘려야 모서리에 틈이 없다.
        let (wide, shift) = ((long + next.4 + last.4) / long, *turn * Vec3::X * (next.4 - last.4) / 2.0);
        if hub && out_way.z < -0.5 {
            continue;
        }
        for (i, &p) in spots.iter().enumerate() {
            // 이웃한 바닥에 붙은 쪽은 보이지 않는다.
            if blocks.iter().any(|o| matches!(o.look, Look::Floor | Look::Prop) && o.half.x.min(o.half.z) > THICK && holds(o, p + out_way * (thick + 0.6) + Vec3::Y * 0.3)) {
                continue;
            }
            let flip = if i % 2 == 0 { 1.0 } else { -1.0 };
            let along = *turn * Vec3::X * (i as f32 - (count - 1.0) / 2.0) * long / count * (wide - 1.0);
            // 위에서 보면 축대가 바닥에 가려, 산울타리만 구름에 얹힌 쟁반으로 보인다. 바깥에 돌턱을 두른다.
            // 좁고 긴 길에서는 턱이 또 하나의 길로 보이므로 넓은 뜰에만 둔다.
            if half.x.min(half.z) > 12.0 && blocks.iter().any(|o| o.look == Look::Hedge && holds(o, p + out_way * 0.5 + Vec3::Y * 0.3)) {
                let at = (p + out_way * (thick + 1.2) + shift + along).with_y(b.center.y + half.y - 0.9);
                out.push(instance(Box, at, *turn, Vec3::new(wide * long / count, 0.7, 2.6), Vec3::splat(0.6).extend(1.0), STONE));
            }
            put(out, Footing, p + out_way * *thick + shift + along, *turn, Vec3::new(flip * wide * long / count / STEP * FOOT, tall, FOOT));
        }
        // 이 면의 +x 끝이 다음 면(90도 더 돈 면)과 만나는 모서리다.
        let corner = b.center.with_y(foot) + *turn * Vec3::new(long / 2.0 + next.4, 0.0, 0.0) + out_way * ((spots[0] - b.center).dot(out_way) + thick);
        put(out, FootCorner, corner, *turn, Vec3::new(FOOT, tall, FOOT));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hall;

    /// 바닥이 끊긴 자리에 선 것도 밑이 허공으로 드러나지 않는다.
    #[test]
    fn towers_and_walls_over_a_gap_reach_the_clouds() {
        let level = Level::of(Place::Garden);
        let floor = level.floor.as_ref().unwrap();
        let blocks: Vec<&Block> = level.blocks.iter().collect();
        let hung = |b: &&Block| matches!(b.look, Look::Prop | Look::Hedge) && b.center.y - b.half.y < -1.0 && b.half.y >= 1.0 && b.half.x > b.half.z && below(&blocks, b) == f32::MIN;
        let mut seen = 0;
        for b in level.blocks.iter().filter(hung) {
            let mut out = vec![];
            surround(&mut out, &level, Some(floor.room(b.center)), None);
            let near = |i: &&Instance| i.shape == Footing as u32 && (i.model.w_axis.x - b.center.x).abs() < b.half.x + 1.0 && ((i.model.w_axis.z - b.center.z).abs() - b.half.z).abs() < 0.3;
            assert!(out.iter().any(|i| near(&i)), "{}의 밑이 비었다", b.center);
            seen += 1;
        }
        assert!(seen > 5, "{seen}");
    }

    /// 바깥의 것은 걷는 자리보다 낮거나 멀고, 눈과 사람 사이에 서지 않는다.
    #[test]
    fn the_outside_stays_out_of_the_way() {
        let (mut feet, mut seen) = (0, 0);
        for place in [Place::Glass, Place::Hub, Place::Garden, Place::Clock, Place::Crystal, Place::Heart, Place::Throne, Place::Rooms] {
            let level = Level::of(place);
            let floor = level.floor.as_ref().unwrap();
            let count = floor.visited.len();
            // 새 층은 저마다 제 바깥을 그리고, 유리홀의 무대만 여기서 두른다.
            for room in if place == Place::Glass { sim::glass::STAGE } else { 0 }..count {
                let mut out = vec![];
                let hall = hall::of(&level, Some(room));
                let shut = hall.map_or(0.0, |h| h.shut);
                surround(&mut out, &level, floor.tall.then_some(room), hall);
                let [west, east] = if floor.tall { floor.span(room) } else { [floor.edges[0], floor.edges[floor.edges.len() - 1]] };
                let [north, south] = level.deep(room);
                let far: Vec<Vec3> = out.iter().filter(|i| i.shape >= FarKeep as u32).map(|i| i.model.w_axis.truncate()).collect();
                assert_eq!(far.len() > 5, shut < 1.0, "{place:?} {room}");
                for &at in &far {
                    let gap = (west - at.x).max(at.x - east).max(north - at.z).max(at.z - south);
                    assert!(gap > 100.0, "{place:?} {room} 먼 성이 가깝다: {at} {gap}");
                }
                // 방의 어디에 서도 남쪽에 가까운 성이 있다. 북쪽은 안뜰만 비운다.
                // 껍데기가 없을 때만 두르므로 껍데기 없이 다시 놓아 본다.
                let mut open = vec![];
                surround(&mut open, &level, floor.tall.then_some(room), None);
                let around: Vec<Vec3> = open.iter().filter(|i| i.shape >= FarKeep as u32).map(|i| i.model.w_axis.truncate()).collect();
                let mut x = west;
                while x <= east {
                    for (z, way) in [(north, -1.0), (south, 1.0)].into_iter().skip(usize::from(place == Place::Hub)) {
                        let beside = |at: &&Vec3| (at.x - x).abs() < APART && (0.0..NEAR + 80.0).contains(&((at.z - z) * way));
                        assert!(around.iter().any(|at| beside(&at)), "{place:?} {room} {x}의 바깥이 비었다");
                    }
                    x += 10.0;
                }
                let near: Vec<(u32, glam::Mat4)> = out.iter().filter(|i| [Footing, FootCorner, Cylinder].map(|s| s as u32).contains(&i.shape)).map(|i| (i.shape, i.model.inverse())).collect();
                feet += near.len();
                let hit = |p: Vec3| {
                    near.iter().any(|(shape, m)| {
                        let q = m.transform_point3(p);
                        if *shape == Cylinder as u32 {
                            return q.y.abs() < 0.5 && q.x.hypot(q.z) < 0.5;
                        }
                        // 위에서 아래로 벌어지는 옆모습
                        let deep = 0.25 + (-q.y - 0.8).max(0.0) * 0.45;
                        let side = if *shape == FootCorner as u32 { (-0.2..deep).contains(&q.x) } else { q.x.abs() < 0.4 };
                        side && (-4.2..0.0).contains(&q.y) && (0.05..deep).contains(&q.z)
                    })
                };
                let lands = level.blocks.iter().filter(|b| matches!(b.look, Look::Floor | Look::Prop) && b.half.x.min(b.half.z) > 1.3 && (west..east).contains(&b.center.x));
                for b in lands {
                    let half = reach(b);
                    for (x, z) in [(-0.9, -0.9), (0.9, -0.9), (0.0, 0.0), (-0.9, 0.9), (0.9, 0.9)] {
                        let at = b.center + Vec3::new(x * half.x, b.half.y + 0.9, z * half.z);
                        let inside = |z: &&sim::camera::Zone| at.cmpge(z.low).all() && at.cmple(z.high).all();
                        let Some(view) = floor.zones.iter().find(inside).map(|z| z.view) else { continue };
                        let eye = match (view.middle(), view.shot()) {
                            (Some(pose), _) => pose.eye,
                            (_, Some(shot)) => at - view.dir(at) * shot.back + Vec3::Y * shot.up,
                            _ => unreachable!("몸을 따라다니지 않는 화면만 거리가 없다"),
                        };
                        seen += 1;
                        let bad = (0..100).map(|k| at.lerp(eye, k as f32 / 100.0)).find(|&p| hit(p));
                        assert!(bad.is_none(), "{place:?} {room} {at}에 선 사람을 가린다: {bad:?}");
                    }
                }
            }
        }
        assert!(feet > 300 && seen > 300, "{feet} {seen}");
    }

    /// 귀돌은 드러난 모서리에만 쌓고, 벽과 벽이 맞닿은 자리에는 쌓지 않는다.
    #[test]
    fn quoins_stand_only_on_free_corners() {
        let walls = [3.0, 9.0].map(|z| Block { center: Vec3::new(0.0, 4.0, z), half: Vec3::new(0.5, 4.0, 3.0), rot: Quat::IDENTITY, look: Look::Prop });
        let blocks: Vec<&Block> = walls.iter().collect();
        let mut out = vec![];
        quoins(&mut out, &blocks, Vec3::ONE);
        assert!(!out.is_empty());
        assert!(out.iter().all(|i| (i.model.w_axis.z - 6.0).abs() > 4.0));
    }
}
