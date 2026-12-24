use glam::{Quat, Vec3, Vec3Swizzles};
use std::collections::HashSet;
use std::f32::consts::{FRAC_PI_2, TAU};

use super::{Spot, Spots};
use crate::fx;
use crate::forms::tinted;
use crate::models::{Rig, hex, instance, prop, random};
use crate::render::{BUBBLE, GLAZED, GLOW, Instance, PLAIN, RUNE, SPRITE, STONE};
use crate::shapes::Shape::{self, *};

/// 물건 하나. 벽을 등지고 볼 때 오른쪽이 +x, 벽에서 나오는 쪽이 +z다. 뒤의 둘은 도는 각도와 크기.
type Item = (Shape, [f32; 3], f32, f32);

/// 도둑이 모아 둔 자리들. 벽을 따라 차지하는 폭(m)이 앞에 온다. 큰 것 하나에 중간 둘, 작은 것 여럿을 포갠다.
const HOARDS: [(usize, &[Item]); 12] = [
    (5, &[(CrackedPillar, [-1.75, 0.0, 0.55], 10.0, 1.05), (TreasureHeap, [-0.35, 0.0, 0.62], 6.0, 1.1), (Candelabra, [0.95, 0.0, 0.40], 20.0, 1.05), (GildedUrn, [1.75, 0.0, 0.48], -14.0, 0.95), (CloudTuft, [-1.35, 0.0, 0.85], 12.0, 0.6), (CloudTuft, [1.35, 0.0, 0.85], 170.0, 0.45)]),
    (5, &[(BookStacks, [-1.7, 0.0, 0.42], 8.0, 1.25), (MirrorFrame, [-0.35, 0.0, 0.20], 6.0, 1.25), (GildedUrn, [0.95, 0.0, 0.45], -5.0, 1.0), (Candelabra, [2.0, 0.0, 0.50], 50.0, 1.0), (ElementJars, [-0.45, 0.0, 0.78], -10.0, 0.62)]),
    (4, &[(ToyPile, [-0.95, 0.0, 0.55], 10.0, 1.25), (MusicBox, [0.45, 0.0, 0.42], -12.0, 1.15), (GildedUrn, [1.45, 0.0, 0.42], 30.0, 0.9), (CloudTuft, [0.55, 0.0, 0.92], 190.0, 0.5)]),
    (5, &[(KnightBust, [-1.9, 0.0, 0.45], 14.0, 1.1), (TreasureHeap, [-0.55, 0.0, 0.55], -8.0, 1.0), (MusicBox, [0.85, 0.0, 0.42], 8.0, 1.05), (KnightBust, [2.0, 0.0, 0.45], -14.0, 1.1), (BookStacks, [0.65, 0.0, 0.85], 24.0, 0.55)]),
    (4, &[(ElementJars, [-0.9, 0.0, 0.50], 8.0, 1.25), (CrackedPillar, [0.55, 0.0, 0.52], 60.0, 0.9), (ElementJars, [1.45, 0.0, 0.60], -24.0, 0.8), (CloudTuft, [0.1, 0.0, 0.88], 20.0, 0.55)]),
    (4, &[(MirrorFrame, [-1.1, 0.0, 0.20], 12.0, 1.15), (ToyPile, [0.15, 0.0, 0.50], -10.0, 1.05), (Candelabra, [1.15, 0.0, 0.42], 10.0, 1.1), (BookStacks, [-1.2, 0.0, 0.72], -16.0, 0.7), (CloudTuft, [1.35, 0.0, 0.80], 0.0, 0.5)]),
    (4, &[(GildedUrn, [-1.4, 0.0, 0.42], 0.0, 1.15), (BookStacks, [-0.35, 0.0, 0.42], -8.0, 1.15), (KnightBust, [0.95, 0.0, 0.42], -10.0, 1.05), (MusicBox, [1.55, 0.0, 0.80], -26.0, 0.65)]),
    (3, &[(TreasureHeap, [-0.45, 0.0, 0.55], 10.0, 1.05), (Candelabra, [0.75, 0.0, 0.42], 0.0, 1.0), (CloudTuft, [0.6, 0.0, 0.85], 180.0, 0.5)]),
    (3, &[(ElementJars, [-0.4, 0.0, 0.50], -12.0, 1.05), (GildedUrn, [0.8, 0.0, 0.42], 20.0, 1.0), (CloudTuft, [-0.5, 0.0, 0.90], 0.0, 0.5)]),
    (2, &[(CrackedPillar, [0.0, 0.0, 0.52], 40.0, 0.85), (CloudTuft, [0.35, 0.0, 0.80], 10.0, 0.6)]),
    (2, &[(BookStacks, [-0.1, 0.0, 0.42], 14.0, 1.05), (Candelabra, [0.75, 0.0, 0.45], 30.0, 0.95)]),
    (1, &[(GildedUrn, [0.0, 0.0, 0.42], 0.0, 1.0), (CloudTuft, [0.3, 0.0, 0.62], 30.0, 0.4)]),
];

/// 낮은 담 밑에는 눕거나 깔린 것만 놓는다.
const LOW: [(usize, &[Item]); 4] = [
    (3, &[(CloudTuft, [-0.6, 0.0, 0.42], 0.0, 1.0), (CloudTuft, [0.55, -0.05, 0.38], 170.0, 0.75)]),
    (2, &[(BookStacks, [-0.1, 0.0, 0.36], 4.0, 0.6)]),
    (2, &[(CloudTuft, [-0.2, 0.0, 0.40], 180.0, 0.85), (BookStacks, [0.6, 0.0, 0.35], -10.0, 0.36)]),
    (1, &[(TreasureHeap, [0.0, 0.0, 0.34], 0.0, 0.46)]),
];

/// 촛대의 초 끝. assets/dressing/heart.py의 CANDLES와 같다.
const FLAMES: [f32; 5] = [0.17, 0.24, 0.12, 0.20, 0.15];
/// 단지의 바닥, 옆으로 누운 각도, 반지름, 빛. assets/dressing/heart.py의 element_jars와 같다.
const JARS: [([f32; 3], f32, f32, u32); 4] = [([-0.18, 0.33, -0.10], 0.0, 0.30, 0x74dcc0), ([0.44, 0.0, 0.14], 0.0, 0.225, 0xff8a34), ([0.02, 0.0, 0.40], 0.0, 0.165, 0x5cb0ff), ([-0.72, 0.17, 0.20], 1.326, 0.17, 0x9ade5a)];
/// 등의 유리창 가운데.
const GLASS: f32 = -1.42;

/// 이보다 낮은 북쪽 벽은 창턱이다.
const SILL: f32 = 1.3;

const CANDLE: u32 = 0xffb24a;

pub fn dress(out: &mut Vec<Instance>, spots: &Spots) {
    repaint(out);
    // 방의 북쪽 끝은 낮은 창턱뿐이지만 그 앞은 높아도 아무도 가리지 않는다.
    // 옆벽에 기댄 자리는 북쪽 끝에서 반 칸쯤 떨어져 있다. 북쪽 벽 밑이 모두 막힌 방은 그것으로 어림한다.
    let north = spots.feet.iter().map(|s| if s.out == Vec3::Z { s.at.z } else { s.at.z - 0.5 }).fold(f32::MAX, f32::min);
    // 북쪽에 높은 벽이 선 방에는 하늘이 없다.
    let open = !spots.walls.iter().any(|s| s.out == Vec3::Z && s.at.z < north + 1.2);
    for mut wall in walls(&spots.feet) {
        let window = wall[0].out == Vec3::Z && wall[0].at.z < north + 0.5 && wall[0].high < SILL;
        if window {
            wall.iter_mut().for_each(|s| s.high = 3.4);
        }
        furnish(out, &wall);
        if window && open && !spots.ground.is_empty() {
            // 보스의 무대에서는 창밖의 공주를 가리지 않는다.
            float(out, &wall);
        }
    }
    // 구덩이 위의 창에도 이어서 단다.
    let edge = |way: Vec3| spots.brinks.iter().filter(move |s| s.out == way && s.at.z < north + 1.2);
    for from in edge(Vec3::X).filter(|_| open) {
        // 층이 겹친 방에서는 같은 층의 맞은편 모서리만 짝이 된다.
        let Some(to) = edge(Vec3::NEG_X).filter(|to| to.at.x > from.at.x && (to.at - from.at).yz().abs().max_element() < 0.1).min_by(|a, b| a.at.x.total_cmp(&b.at.x)) else { continue };
        let over = (1..(to.at.x - from.at.x) as u32).map(|k| Spot { at: Vec3::new(from.at.x + k as f32, from.at.y, north + 0.2), out: Vec3::Z, high: 3.4, luck: from.roll(k + 40) });
        float(out, &over.collect::<Vec<_>>());
    }
    spread(out, &spots.ground);
    chart(out, &spots.stage);
    // 톱니와 색유리 앞에 걸개가 겹치면 둘 다 읽히지 않는다.
    let behind = |i: &&Instance| i.shape == Gear as u32 || i.material == GLOW && i.form == GLAZED;
    let behind: Vec<(Vec3, Vec3)> = out.iter().filter(behind).map(|i| (i.model.w_axis.truncate(), (0..3).map(|n| i.model.col(n).truncate().abs()).sum::<Vec3>())).collect();
    let clear = |s: &Spot| !behind.iter().any(|(at, size)| ((s.at - Vec3::Y * 1.45 - at).abs() - *size).cmplt(Vec3::new(0.6, 1.2, 6.0)).all());
    gallery(out, spots);
    // 바로 밑에 사람이 다니는 층이 있으면 늘어뜨린 것이 사람을 가린다.
    let over = |s: &Spot, deep: f32| spots.ground.iter().chain(&spots.feet).any(|g| (0.5..deep).contains(&(s.at.y - g.at.y)) && (s.at + s.out - g.at).with_y(0.0).length() < 1.8);
    for s in &spots.brinks {
        // 모서리를 따라 5m마다 한 번 되풀이해 줄을 맞춘다. 가장자리가 어디인지 보여야 하므로 윗면에는 아무것도 얹지 않는다.
        match s.at.dot(s.turn() * Vec3::X).floor().rem_euclid(5.0) as u32 {
            0 if s.luck < 0.7 && !over(s, 6.0) && clear(s) => rug(out, s.at + s.out * 0.06 - Vec3::Y * 1.45, s.turn() * Quat::from_rotation_x(FRAC_PI_2), 0.62, s.roll(3)),
            2 if s.luck < 0.4 && !over(s, 6.0) => lamp(out, s.at + s.out * 0.32 - Vec3::Y * 0.02, s.turn(), 0.8),
            // 발판으로 보이지 않게 한참 밑에 띄운다.
            3 if open && s.luck < 0.2 && !over(s, 60.0) => prop(out, FloatingRocks, s.at + s.out * 0.9 - Vec3::Y * (4.0 + s.roll(5) * 2.0), s.spin(), 0.7 + s.roll(2) * 0.5),
            _ => {}
        }
    }
    for s in &spots.roofs {
        if s.luck < 0.04 && s.high > 1.3 {
            lamp(out, s.at, s.spin(), (s.high / 2.05).min(0.9 + s.roll(2) * 0.3));
        } else if s.luck < 0.065 && s.high > 1.1 {
            prop(out, StarMobile, s.at, s.spin(), (s.high / 1.75).min(0.8 + s.roll(2) * 0.4));
        }
    }
}

/// 지도가 단색으로 놓은 창과 구름에 결을 준다. 납작한 공을 겹친 구름은 눈사람처럼 보이므로 가장자리가 풀어지는 그림으로 바꾸고, 바닥보다 낮은 것은 어둡게 가라앉힌다.
fn repaint(out: &mut Vec<Instance>) {
    // 벽에 붙인 단색 깃발: 네모난 천과 그 끝의 뾰족한 조각
    let near = |size: [f32; 3], of: [f32; 3]| size.iter().zip(of).all(|(a, b)| (a - b).abs() < 0.05);
    out.retain(|i| i.shape != Cone as u32 || i.material != PLAIN || !near([0, 1, 2].map(|n| i.model.col(n).truncate().length()), [1.3, 0.9, 0.08]));
    for (n, i) in out.iter_mut().enumerate() {
        let size = [0, 1, 2].map(|n| i.model.col(n).truncate().length());
        if i.shape == Box as u32 && i.material == PLAIN && near(size, [1.3, 2.6, 0.08]) {
            let dye = Vec3::ONE.lerp(i.color.truncate() * 3.0, 0.45);
            *i = instance(RugRolls, i.model.w_axis.truncate(), Quat::from_rotation_x(FRAC_PI_2), Vec3::splat(0.8), dye.extend(1.0), PLAIN);
        }
        if i.material != GLOW {
            continue;
        }
        if i.shape == Ball as u32 && size[0] > 4.0 && size[1] < size[0] * 0.6 {
            let at = i.model.w_axis.truncate();
            let deep = if at.y < 0.0 { 0.62 } else { 1.0 };
            let roll = random(n as u32);
            *i = Instance { form: tinted(11, (roll * 24.0) as u32, 0.0), ..instance(Box, at, Quat::IDENTITY, Vec3::new(size[0] * 1.25, size[1] * 1.7, 1.0), (i.color.truncate() * deep).extend(0.75), SPRITE) };
        } else if matches!(i.shape, s if s == Box as u32 || s == Ball as u32) && size[2] < 0.2 && size[0] > 1.0 && size[1] > 1.0 {
            i.form = GLAZED;
        }
    }
}

/// 보스 무대에 새긴 바랜 별자리판. 공격의 표시가 묻히지 않게 바닥의 돌과 비슷한 빛깔만 쓴다.
fn chart(out: &mut Vec<Instance>, stage: &[Spot]) {
    let Some((middle, far)) = super::center(stage) else { return };
    let mut rig = Rig { material: STONE, ..Rig::new(out, middle, Quat::IDENTITY) };
    let line = |rig: &mut Rig, from: Vec3, to: Vec3, wide: f32, color: u32| {
        let way = to - from;
        rig.turned(Box, from.midpoint(to) + Vec3::Y * 0.012, Quat::from_rotation_arc(Vec3::X, way.normalize()), Vec3::new(way.length() + wide, 0.024, wide), hex(color));
    };
    let on = |part: f32, turn: f32| Vec3::new(turn.sin(), 0.0, turn.cos()) * far * part;
    for (part, wide, color) in [(0.94, 0.34, 0xd8c8ff), (0.88, 0.14, 0xe0b768), (0.56, 0.18, 0xd8c8ff)] {
        (0..32).for_each(|k| line(&mut rig, on(part, k as f32 * TAU / 32.0), on(part, (k + 1) as f32 * TAU / 32.0), wide, color));
    }
    for k in 0..24 {
        let turn = k as f32 * TAU / 24.0;
        line(&mut rig, on(if k % 6 == 0 { 0.74 } else { 0.82 }, turn), on(0.88, turn), 0.16, 0xe0b768);
    }
    // 가운데의 여덟 모 별
    for k in 0..8 {
        let turn = Quat::from_rotation_y(k as f32 * TAU / 8.0);
        let long = far * if k % 2 == 0 { 0.50 } else { 0.32 };
        rig.turned(Cone, turn * Vec3::new(0.0, 0.012 + (k % 2) as f32 * 0.004, -long / 2.0), turn * Quat::from_rotation_x(-FRAC_PI_2), Vec3::new(far * 0.14, long, 0.03), hex(if k % 2 == 0 { 0xe0b768 } else { 0x9a86d8 }));
    }
    // 둘레를 도는 별자리 넷
    for k in 0..4 {
        let star = |n: u32| on(0.62 + random(k * 9 + n + 70) * 0.16, (k as f32 + n as f32 * 0.17 + 0.16) * TAU / 4.0);
        (0..4).for_each(|n| line(&mut rig, star(n), star(n + 1), 0.10, 0xd8c8ff));
        for n in 0..5 {
            rig.turned(Box, star(n) + Vec3::Y * 0.016, Quat::from_rotation_y(n as f32), Vec3::new(0.26, 0.028, 0.26), hex(0xf0d08a));
        }
    }
}

/// 바닥의 한가운데를 따라 별을 새기고 양탄자를 한 줄로 깐 뒤, 남은 칸에 종이와 깃털을 흩뜨린다.
fn spread(out: &mut Vec<Instance>, ground: &[Spot]) {
    let cell = |p: Vec3| [p.x, p.y * 10.0, p.z].map(|v| v.floor() as i32);
    let floor: HashSet<[i32; 3]> = ground.iter().map(|s| cell(s.at)).collect();
    let area = |at: Vec3, [x, z]: [i32; 2]| (-x..=x).flat_map(move |a| (-z..=z).map(move |b| cell(at + Vec3::new(a as f32, 0.0, b as f32))));
    // 칸마다 가운데에서 벗어난 거리와, 길이 동서로 뻗었는지
    let run = |s: &Spot, way: Vec3| (1..12).take_while(|&k| floor.contains(&cell(s.at + way * k as f32))).count() as i32;
    let mut order: Vec<(i32, bool, &Spot)> = ground
        .iter()
        .map(|s| {
            let [e, w, n, t] = [Vec3::X, Vec3::NEG_X, Vec3::NEG_Z, Vec3::Z].map(|way| run(s, way));
            let along = e + w >= n + t;
            (if along { (n - t).abs() } else { (e - w).abs() }, along, s)
        })
        .collect();
    order.sort_by_key(|o| o.0);
    let mut free = floor.clone();
    // 앞뒤로 한 칸을 띄우고, 옆으로는 나란히 놓지 않는다.
    let mut row = HashSet::new();
    let mut stars: Vec<Vec3> = vec![];
    // 별, 큰 양탄자, 작은 양탄자의 차례로 길이 방향의 절반(칸)과 크기
    for (half, size) in [([3, 3], 0.0), ([4, 1], 2.0), ([3, 1], 1.55)] {
        for &(aside, along, s) in &order {
            let swap = |[long, wide]: [i32; 2]| if along { [long, wide] } else { [wide, long] };
            let star = size == 0.0;
            if aside > 5 || (star && stars.iter().any(|p| p.distance(s.at) < 24.0)) || !area(s.at, swap(half)).all(|c| free.contains(&c) && !row.contains(&c)) {
                continue;
            }
            area(s.at, swap(half)).for_each(|c| _ = free.remove(&c));
            row.extend(area(s.at, swap([half[0] + 1, 9])));
            if star {
                stars.push(s.at);
                inlay(out, s.at);
                continue;
            }
            let turn = Quat::from_rotation_y(if along { FRAC_PI_2 } else { 0.0 });
            rug(out, s.at + Vec3::Y * 0.03, turn, size, s.roll(3) * 0.66);
            // 양탄자의 한쪽 귀에 초를 세워 길을 비춘다. 빛이 허공으로 넘치는 자리는 건너뛴다.
            let corner = s.at + turn * Vec3::new(size, 0.02, size * 1.75 * if s.roll(4) < 0.5 { -1.0 } else { 1.0 });
            if area(corner, [1, 1]).all(|c| floor.contains(&c)) {
                candles(out, corner, s);
            }
        }
    }
    for s in ground.iter().filter(|s| free.contains(&cell(s.at))) {
        match s.luck {
            l if l < 0.035 => sheets(out, s),
            l if l < 0.075 => feather(out, s),
            l if l < 0.095 => prop(out, CloudTuft, s.at, s.spin(), 0.7 + s.roll(2) * 0.4),
            _ => {}
        }
    }
}

/// 양탄자. 같은 것이 늘어서지 않게 물감을 조금씩 달리한다.
fn rug(out: &mut Vec<Instance>, at: Vec3, turn: Quat, size: f32, luck: f32) {
    let dye = [[1.0, 1.0, 1.0], [0.72, 1.0, 1.05], [1.5, 0.72, 0.72]][(luck * 2.99) as usize];
    out.push(instance(RugRolls, at, turn, Vec3::splat(size), Vec3::from(dye).extend(1.0), PLAIN));
}

/// 돌바닥에 새긴 별. 발판의 둥근 빛과 헷갈리지 않게 빛나지 않고 모가 났다.
fn inlay(out: &mut Vec<Instance>, at: Vec3) {
    let mut rig = Rig { material: STONE, ..Rig::new(out, at, Quat::IDENTITY) };
    for k in 0..8 {
        let turn = Quat::from_rotation_y(k as f32 * TAU / 8.0);
        rig.turned(Box, turn * Vec3::new(0.0, 0.02, 2.95), turn, Vec3::new(2.55, 0.04, 0.22), hex(0xc9a862));
        rig.turned(Box, turn * Vec3::new(0.0, 0.02, 2.62), turn, Vec3::new(2.2, 0.03, 0.10), hex(0x5a4b96));
    }
    for (k, long, color) in (0..8).map(|k| (k, 1.75, 0x6f5fb4)).chain((0..4).map(|k| (k * 2, 2.45, 0xd9cdf0))) {
        let turn = Quat::from_rotation_y((k as f32 + if long < 2.0 { 0.5 } else { 0.0 }) * TAU / 8.0);
        let high = if long < 2.0 { 0.025 } else { 0.035 };
        for (wide, long, color, up) in [(0.95, long, color, 0.0), (0.42, long * 0.84, if long < 2.0 { 0x4b3d8c } else { 0xc9a862 }, 0.006)] {
            rig.turned(Cone, turn * Vec3::new(0.0, high + up, -long / 2.0), turn * Quat::from_rotation_x(-FRAC_PI_2), Vec3::new(wide, long, 0.04), hex(color));
        }
    }
}

/// 굵기가 다른 초 셋과 그 둘레의 바닥에 번진 빛.
fn candles(out: &mut Vec<Instance>, at: Vec3, s: &Spot) {
    for k in 0..3 {
        let foot = at + Quat::from_rotation_y(s.roll(30) * TAU + k as f32 * 2.1) * Vec3::Z * 0.13;
        let tall = 0.14 + s.roll(31 + k) * 0.20;
        out.push(instance(Cylinder, foot + Vec3::Y * tall / 2.0, Quat::IDENTITY, Vec3::new(0.11, tall, 0.11), hex(0xf0dfc0).extend(1.0), PLAIN));
        out.push(instance(Cone, foot + Vec3::Y * (tall + 0.06), Quat::IDENTITY, Vec3::new(0.05, 0.12, 0.05), hex(0xffe08a).extend(1.0), GLOW));
        flame(out, foot + Vec3::Y * (tall + 0.05), 0.7);
    }
    pool(out, at, 4.2);
}

/// 바닥에 번진 따뜻한 빛.
fn pool(out: &mut Vec<Instance>, at: Vec3, wide: f32) {
    fx::light(out, Box, at + Vec3::Y * 0.07, Quat::IDENTITY, Vec3::new(wide, 0.01, wide), (hex(CANDLE), 0.55), (RUNE, tinted(3, 0, 0.0)));
}

/// 흩어진 악보와 편지.
pub(super) fn sheets(out: &mut Vec<Instance>, s: &Spot) {
    for k in 0..3 + (s.roll(5) * 3.0) as u32 {
        let own = |n: u32| s.roll(n + k * 7);
        let mut rig = Rig::new(out, s.at + Vec3::new((own(40) - 0.5) * 1.3, 0.035 + k as f32 * 0.006, (own(41) - 0.5) * 1.3), Quat::from_rotation_y(own(42) * TAU));
        rig.part(Box, [0.0; 3], [0.30, 0.012, 0.42], [0xe6d6b4, 0xd6c6c8, 0xf0e4c8][k as usize % 3]);
        for line in 0..3 {
            rig.part(Box, [0.0, 0.002, (line as f32 - 1.0) * 0.11], [0.21, 0.012, 0.028], 0x6a5a86);
        }
    }
}

fn feather(out: &mut Vec<Instance>, s: &Spot) {
    let mut rig = Rig::new(out, s.at + Vec3::Y * 0.045, s.spin());
    let color = [0x2a8f88, 0x7d5ac0, 0xcfc4e6][(s.roll(6) * 2.99) as usize];
    for side in [-1.0, 1.0] {
        rig.turned(Cone, Vec3::new(side * 0.035, 0.0, -0.05), Quat::from_rotation_y(side * 0.06) * Quat::from_rotation_x(-FRAC_PI_2), Vec3::new(0.12, 0.52, 0.02), hex(color));
    }
    rig.part(Box, [0.0, 0.008, 0.03], [0.014, 0.012, 0.62], 0xe8dcc0);
}

/// 머리 위의 벽. 큰 것과 작은 것을 번갈아 걸고, 층마다 엇갈리게 쌓는다. 벽마다 가운데에서 같은 간격으로 벌어진다.
///
/// 고르게 늘어놓으면 벽지처럼 보이므로 셋씩 모으고, 무리 사이의 벽은 비운다.
fn gallery(out: &mut Vec<Instance>, all: &Spots) {
    let along = |s: &Spot| s.at.dot(s.turn() * Vec3::X);
    let face = |s: &Spot| [s.out.x, s.out.z, s.at.dot(s.out)].map(|v| (v * 10.0).round() as i32);
    let mut spots = all.walls.clone();
    spots.sort_by(|a, b| face(a).cmp(&face(b)).then(along(a).total_cmp(&along(b))).then(a.at.y.total_cmp(&b.at.y)));
    for wall in spots.chunk_by(|a, b| face(a) == face(b)) {
        for (n, column) in wall.chunk_by(|a, b| along(b) - along(a) < 0.5).enumerate() {
            let mut from = f32::MIN;
            for s in column {
                // 위의 자리는 바로 밑의 것이 다 쓰지 않았을 때만 쓴다.
                if s.at.y < from {
                    continue;
                }
                let tier = (s.at.y / 8.0).floor() as i32;
                let turn = n as i32 + tier * 5;
                let kind = (n as i32 / 10 + tier) as u32;
                // 동전 곁의 등불은 동전과 헷갈린다.
                let lamps = all.prizes.iter().all(|p| p.distance(s.at + Vec3::Y * 1.2) > 4.0);
                let tall = match turn.rem_euclid(10) {
                    3 => grand(out, s, kind, lamps),
                    1 | 5 => small(out, s, kind, lamps),
                    _ => continue,
                };
                from = s.at.y + tall + 3.0;
            }
        }
    }
}

/// 벽을 이끄는 큰 것. 차지한 높이를 돌려준다.
fn grand(out: &mut Vec<Instance>, s: &Spot, kind: u32, lamps: bool) -> f32 {
    let top = |tall: f32| s.at + Vec3::Y * tall;
    match kind.wrapping_mul(2) + (s.roll(50) * 2.0) as u32 {
        k if k % 3 == 0 && s.high > 4.3 => {
            rug(out, top(2.2) + s.out * 0.03, s.turn() * Quat::from_rotation_x(FRAC_PI_2), 1.15, s.roll(3));
            4.3
        }
        k if k % 3 == 1 && s.high > 3.6 => {
            window(out, s.at, s.turn());
            3.6
        }
        _ if s.high > 3.7 => {
            prop(out, VelvetDrape, top(3.6) + s.out * 0.02, s.turn(), 1.18);
            3.7
        }
        _ => small(out, s, kind, lamps),
    }
}

/// 큰 것 사이의 작은 것.
fn small(out: &mut Vec<Instance>, s: &Spot, kind: u32, lamps: bool) -> f32 {
    match kind.wrapping_add((s.roll(51) * 3.0) as u32) % 3 {
        0 if s.high > 2.4 && lamps => {
            // 벽에 박은 팔에 사슬등을 건다.
            let mut rig = Rig::new(out, s.at + Vec3::Y * 2.3, s.turn());
            rig.part(Box, [0.0, 0.0, 0.03], [0.22, 0.46, 0.06], 0xb8842e);
            rig.part(Box, [0.0, 0.10, 0.30], [0.07, 0.07, 0.60], 0xb8842e);
            rig.turned(Box, Vec3::new(0.0, -0.08, 0.20), Quat::from_rotation_x(-0.75), Vec3::new(0.05, 0.05, 0.46), hex(0x86602e));
            lamp(out, s.at + Vec3::Y * 2.36 + s.out * 0.52, s.turn(), 1.0);
            2.4
        }
        1 if s.high > 2.7 => {
            niche(out, s);
            2.7
        }
        // 낮은 벽에 거울만 늘어서지 않게 작은 걸개와 섞는다.
        _ if s.high > 2.4 && s.roll(53) < 0.5 => {
            rug(out, s.at + Vec3::Y * 1.2 + s.out * 0.03, s.turn() * Quat::from_rotation_x(FRAC_PI_2), 0.6, s.roll(3));
            2.4
        }
        _ if s.high > 2.2 => {
            prop(out, MirrorFrame, s.at, s.turn() * Quat::from_rotation_z((s.roll(2) - 0.5) * 0.16), 1.05);
            2.2
        }
        _ => 0.0,
    }
}

/// 위가 둥근 판. 벽에서 `deep`만큼 나온다.
fn arch(rig: &mut Rig, foot: f32, [wide, tall]: [f32; 2], deep: f32, color: u32) {
    rig.part(Box, [0.0, foot + tall / 2.0, deep / 2.0], [wide, tall, deep], color);
    rig.turned(Cylinder, Vec3::new(0.0, foot + tall, deep / 2.0), Quat::from_rotation_x(FRAC_PI_2), Vec3::new(wide, deep, wide), hex(color));
}

/// 달밤이 비치는 창.
fn window(out: &mut Vec<Instance>, at: Vec3, turn: Quat) {
    let mut rig = Rig { material: STONE, ..Rig::new(out, at, turn) };
    arch(&mut rig, 0.14, [1.96, 2.2], 0.14, 0xb3a3e0);
    rig.part(Box, [0.0, 0.10, 0.17], [2.3, 0.20, 0.34], 0xc3b2ee);
    rig.part(Box, [0.0, 3.34, 0.13], [0.34, 0.42, 0.26], 0xc3b2ee);
    rig.material = GLOW;
    arch(&mut rig, 0.30, [1.54, 2.04], 0.18, 0x2f3f92);
    // 아래로 갈수록 밝은 하늘과 구름, 달
    rig.part(Box, [0.0, 0.75, 0.10], [1.54, 0.90, 0.17], 0x4a5cb4);
    let disc = Quat::from_rotation_x(FRAC_PI_2);
    for (x, y, size, color) in [(-0.42, 0.62, 0.66, 0x7f8fd6), (0.12, 0.52, 0.52, 0x95a3e2), (0.50, 0.66, 0.50, 0x7f8fd6), (0.26, 2.12, 0.58, 0xe9f0ff)] {
        rig.turned(Cylinder, Vec3::new(x, y, 0.10), disc, Vec3::new(size, 0.18 + size * 0.01, size), hex(color));
    }
    rig.turned(Cylinder, Vec3::new(0.38, 2.20, 0.10), disc, Vec3::new(0.46, 0.20, 0.46), hex(0x2f3f92));
    rig.material = PLAIN;
    for x in [-0.39, 0.0, 0.39] {
        rig.part(Box, [x, 1.56, 0.20], [0.055, if x == 0.0 { 3.0 } else { 2.7 }, 0.05], 0x2c2352);
    }
    for y in [1.0, 1.7, 2.4] {
        rig.part(Box, [0.0, y, 0.20], [1.54, 0.05, 0.05], 0x2c2352);
    }
    fx::sprite(out, at + turn * Vec3::new(0.1, 1.9, 0.35), 4.4, (hex(0x8ea6ff), 0.30), (0, 0.0, 0.0));
}

/// 벽을 파고 훔친 것 하나를 모셔 둔 감실. 선반처럼 튀어나오지 않아 디딜 곳으로 보이지 않는다.
fn niche(out: &mut Vec<Instance>, s: &Spot) {
    let mut rig = Rig { material: STONE, ..Rig::new(out, s.at, s.turn()) };
    arch(&mut rig, 0.10, [1.70, 1.70], 0.12, 0xa595d4);
    rig.part(Box, [0.0, 0.09, 0.15], [1.80, 0.18, 0.30], 0xc3b2ee);
    rig.material = PLAIN;
    arch(&mut rig, 0.18, [1.34, 1.62], 0.15, 0x2a1a48);
    let (shape, size) = [(ElementJars, 0.62), (GildedUrn, 0.88), (KnightBust, 0.90), (MusicBox, 1.05), (BookStacks, 0.78)][(s.roll(52) * 4.99) as usize];
    let at = s.at + Vec3::Y * 0.18 + s.out * 0.22;
    fx::sprite(out, s.at + Vec3::Y * 1.1 + s.out * 0.5, 2.6, (hex(CANDLE), 0.35), (0, 0.0, 0.0));
    put(out, shape, at, s.turn(), size);
}

/// 같은 벽에 잇달아 선 자리들.
fn walls(feet: &[Spot]) -> Vec<Vec<Spot>> {
    let along = |s: &Spot| s.at.dot(s.turn() * Vec3::X);
    let face = |s: &Spot| [s.out.x, s.out.z, s.at.y, s.at.dot(s.out)].map(|v| (v * 10.0).round() as i32);
    let mut feet = feet.to_vec();
    feet.sort_by(|a, b| face(a).cmp(&face(b)).then(along(a).total_cmp(&along(b))));
    feet.chunk_by(|a, b| face(a) == face(b) && along(b) - along(a) < 1.5).map(<[Spot]>::to_vec).collect()
}

/// 벽 밑을 무리와 빈틈으로 나눈다.
fn furnish(out: &mut Vec<Instance>, wall: &[Spot]) {
    let mut n = 0;
    let mut last = usize::MAX;
    while n < wall.len() {
        let s = &wall[n];
        let low = s.high < SILL;
        let table: &[(usize, &[Item])] = if low { &LOW } else { &HOARDS };
        // 앞의 것과 다르고, 남은 자리에 들어가는 무리
        let fits: Vec<usize> = (0..table.len()).filter(|&k| k != last && table[k].0 <= wall.len() - n).collect();
        // 넓은 자리를 잘게 쪼개지 않는다.
        let wide = fits.iter().map(|&k| table[k].0).max().unwrap_or(1);
        let fits: Vec<usize> = fits.into_iter().filter(|&k| low || table[k].0 + 2 >= wide).collect();
        let Some(&k) = fits.get((s.roll(6) * fits.len() as f32) as usize) else { break };
        let (width, items) = table[k];
        last = k;
        let middle = (s.at + wall[n + width - 1].at) / 2.0;
        // 반은 좌우를 바꾼다.
        let flip = if s.roll(7) < 0.5 { -1.0 } else { 1.0 };
        for (i, &(shape, [x, y, z], turn, size)) in items.iter().enumerate() {
            let own = |salt: u32| s.roll(salt + i as u32 * 5);
            let size = size * (0.93 + own(20) * 0.14);
            if tall(shape) * size > s.high {
                continue;
            }
            let at = middle + s.turn() * Vec3::new(x * flip + (own(21) - 0.5) * 0.16, y, z);
            put(out, shape, at, s.turn() * Quat::from_rotation_y((turn * flip + (own(22) - 0.5) * 16.0).to_radians()), size);
        }
        let rest = 1 + (s.roll(8) * 1.9) as usize + low as usize * 2;
        // 빈틈에는 가끔 낮은 구름만 지나간다.
        if let Some(gap) = wall.get(n + width).filter(|g| g.roll(9) < 0.45) {
            prop(out, CloudTuft, gap.at + gap.out * 0.40, gap.turn(), 0.55 + gap.roll(2) * 0.35);
        }
        n += width + rest;
    }
}

/// 트인 창 앞. 허공에 떠 있는 돌에 등과 모빌을 매단다.
fn float(out: &mut Vec<Instance>, wall: &[Spot]) {
    let mut n = wall.first().map_or(0, |s| (s.roll(10) * 3.0) as usize);
    while let Some(s) = wall.get(n) {
        let at = s.at + Vec3::Y * (4.4 + s.roll(12) * 1.6) + s.out * 0.45;
        prop(out, FloatingRocks, at, s.turn() * Quat::from_rotation_y((s.roll(1) - 0.5) * 1.6), 0.75 + s.roll(2) * 0.35);
        // 쇠사슬이 돌 밑면에 박힌다.
        match s.roll(11) {
            p if p < 0.6 => lamp(out, at + Vec3::Y * 0.55, s.turn(), 0.9 + s.roll(3) * 0.3),
            _ => prop(out, StarMobile, at + Vec3::Y * 0.50, s.spin(), 0.9 + s.roll(3) * 0.35),
        }
        n += 4 + (s.roll(14) * 4.0) as usize;
    }
}

/// 소품의 키. 낮은 담과 천장 밑에 들어가는지 본다.
fn tall(shape: Shape) -> f32 {
    match shape {
        CloudTuft => 0.17,
        ToyPile => 0.86,
        MusicBox => 0.96,
        TreasureHeap => 1.04,
        ElementJars => 1.21,
        BookStacks => 1.33,
        Candelabra | MirrorFrame => 2.03,
        KnightBust | GildedUrn => 2.20,
        _ => 3.13,
    }
}

/// 빛나는 것에는 빛무리를, 단지에는 유리를 씌운다.
pub(super) fn put(out: &mut Vec<Instance>, shape: Shape, at: Vec3, turn: Quat, size: f32) {
    prop(out, shape, at, turn, size);
    match shape {
        Candelabra => {
            for (k, tall) in FLAMES.into_iter().enumerate() {
                let arm = Quat::from_rotation_y(k as f32 * 72f32.to_radians()) * Vec3::Z * 0.44;
                flame(out, at + turn * (arm + Vec3::Y * (1.52 + tall)) * size, size);
            }
            flame(out, at + turn * Vec3::Y * 1.91 * size, size);
            pool(out, at + turn * Vec3::Z * 0.5, 4.0 * size);
        }
        BookStacks => flame(out, at + turn * Vec3::new(-0.42, 1.27, 0.02) * size, size),
        ElementJars => {
            for (foot, lean, r, color) in JARS {
                let middle = at + turn * (Vec3::from(foot) + Quat::from_rotation_z(lean) * Vec3::Y * r * 1.18) * size;
                fx::sprite(out, middle, r * size * 3.6, (hex(color), 0.55), (0, 0.0, 0.0));
                out.push(instance(Ball, middle, turn, Vec3::splat(r * size * 1.98), hex(color).extend(0.10), BUBBLE));
            }
        }
        _ => {}
    }
}

fn flame(out: &mut Vec<Instance>, at: Vec3, size: f32) {
    fx::sprite(out, at, 0.62 * size, (hex(CANDLE), 0.7), (0, 0.0, 0.0));
}

fn lamp(out: &mut Vec<Instance>, at: Vec3, turn: Quat, size: f32) {
    prop(out, ChainLamp, at, turn, size);
    fx::sprite(out, at + Vec3::Y * GLASS * size, 1.7 * size, (hex(CANDLE), 0.6), (0, 0.0, 0.0));
}
