use glam::{Quat, Vec3};
use sim::castle::WALL_HEIGHT;

use super::{Spot, Spots};
use crate::fx;
use crate::models::{hex, instance, prop};
use crate::render::{BUBBLE, Instance};
use crate::shapes::Shape::{self, *};

/// 물건 하나. 벽을 등지고 볼 때 오른쪽이 +x, 벽에서 나오는 쪽이 +z다. 뒤의 둘은 도는 각도와 크기.
type Item = (Shape, [f32; 3], f32, f32);

/// 도둑이 모아 둔 자리들. 벽을 따라 차지하는 폭(m)이 앞에 온다. 큰 것 하나에 중간 둘, 작은 것 여럿을 포갠다.
const HOARDS: [(usize, &[Item]); 12] = [
    (5, &[(CrackedPillar, [-1.75, 0.0, 0.55], 10.0, 1.05), (TreasureHeap, [-0.35, 0.0, 0.62], 6.0, 1.1), (Candelabra, [0.95, 0.0, 0.40], 20.0, 1.05), (GildedUrn, [1.75, 0.0, 0.48], -14.0, 0.95), (CloudTuft, [-1.35, 0.0, 0.85], 12.0, 0.6), (CloudTuft, [1.35, 0.0, 0.85], 170.0, 0.45)]),
    (5, &[(BookStacks, [-1.7, 0.0, 0.42], 8.0, 1.25), (MirrorFrame, [-0.35, 0.0, 0.20], 6.0, 1.25), (RugRolls, [0.9, 0.0, 0.45], -5.0, 1.0), (Candelabra, [2.0, 0.0, 0.50], 50.0, 1.0), (ElementJars, [-0.45, 0.0, 0.78], -10.0, 0.62)]),
    (4, &[(ToyPile, [-0.95, 0.0, 0.55], 10.0, 1.25), (MusicBox, [0.45, 0.0, 0.42], -12.0, 1.15), (GildedUrn, [1.45, 0.0, 0.42], 30.0, 0.9), (CloudTuft, [0.55, 0.0, 0.92], 190.0, 0.5)]),
    (5, &[(KnightBust, [-1.9, 0.0, 0.45], 14.0, 1.1), (TreasureHeap, [-0.55, 0.0, 0.55], -8.0, 1.0), (RugRolls, [0.80, 0.0, 0.42], 4.0, 0.95), (KnightBust, [2.0, 0.0, 0.45], -14.0, 1.1), (BookStacks, [0.65, 0.0, 0.85], 24.0, 0.55)]),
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
    (2, &[(RugRolls, [0.0, 0.0, 0.34], 4.0, 0.78)]),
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
    // 방의 북쪽 끝은 낮은 창턱뿐이지만 그 앞은 높아도 아무도 가리지 않는다.
    // 옆벽에 기댄 자리는 북쪽 끝에서 반 칸쯤 떨어져 있다. 북쪽 벽 밑이 모두 막힌 방은 그것으로 어림한다.
    let north = spots.feet.iter().map(|s| if s.out == Vec3::Z { s.at.z } else { s.at.z - 0.5 }).fold(f32::MAX, f32::min);
    for mut wall in walls(&spots.feet) {
        let window = wall[0].out == Vec3::Z && wall[0].at.z < north + 0.5 && wall[0].high < SILL;
        if window {
            wall.iter_mut().for_each(|s| s.high = 3.4);
        }
        furnish(out, &wall);
        if !window {
            hang(out, &wall);
        } else if !spots.ground.is_empty() {
            // 보스의 무대에서는 창밖의 공주를 가리지 않는다.
            float(out, &wall);
        }
    }
    // 구덩이 위의 창에도 이어서 단다.
    let edge = |way: Vec3| spots.brinks.iter().filter(move |s| s.out == way && s.at.z < north + 1.2);
    for from in edge(Vec3::X) {
        let Some(to) = edge(Vec3::NEG_X).find(|to| to.at.x > from.at.x) else { continue };
        let over = (1..(to.at.x - from.at.x) as u32).map(|k| Spot { at: Vec3::new(from.at.x + k as f32, from.at.y, north + 0.2), out: Vec3::Z, high: 3.4, luck: from.roll(k + 40) });
        float(out, &over.collect::<Vec<_>>());
    }
    for s in &spots.ground {
        let (shape, size) = match s.luck {
            l if l < 0.035 => (CloudTuft, 0.75 + s.roll(2) * 0.3),
            l if l < 0.042 => (RugRolls, 0.75),
            _ => continue,
        };
        prop(out, shape, s.at, s.spin(), size);
    }
    for s in &spots.brinks {
        let side = s.turn() * Vec3::X * (s.roll(4) - 0.5) * 0.5;
        if s.luck < 0.14 {
            lamp(out, s.at + s.out * 0.32 - Vec3::Y * 0.02 + side, s.turn(), 0.8);
        } else if s.luck < 0.44 {
            // 모서리를 넘어 흘러내리는 구름
            prop(out, CloudTuft, s.at + s.out * 0.05 - Vec3::Y * 0.12 + side, s.turn(), 0.7 + s.roll(2) * 0.4);
            prop(out, CloudTuft, s.at + s.out * 0.30 - Vec3::Y * (0.6 + s.roll(5) * 0.5) + side * 2.0, s.turn(), 0.6);
        } else if s.luck < 0.62 {
            // 발판으로 보이지 않게 한참 밑에 띄운다.
            prop(out, FloatingRocks, s.at + s.out * 0.9 - Vec3::Y * (3.5 + s.roll(5) * 2.0), s.spin(), 0.6 + s.roll(2) * 0.4);
        }
    }
    for s in &spots.roofs {
        if s.luck < 0.13 && s.high > 1.3 {
            lamp(out, s.at, s.spin(), (s.high / 2.05).min(0.9 + s.roll(2) * 0.3));
        } else if s.luck < 0.24 && s.high > 1.1 {
            prop(out, StarMobile, s.at, s.spin(), (s.high / 1.75).min(0.8 + s.roll(2) * 0.4));
        }
    }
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

/// 트인 창 앞. 들보에 휘장을 치고, 등과 모빌은 떠 있는 돌에 매단다.
fn float(out: &mut Vec<Instance>, wall: &[Spot]) {
    let mut n = (wall[0].roll(10) * 2.0) as usize;
    while let Some(s) = wall.get(n) {
        let beam = WALL_HEIGHT - 1.0;
        if s.luck < 0.35 && beam > s.at.y + 5.0 {
            prop(out, VelvetDrape, s.at.with_y(beam) + s.out * 0.14, s.turn(), ((beam - s.at.y) / 4.4).min(2.0));
        } else {
            let at = s.at + Vec3::Y * (4.4 + s.roll(12) * 1.6) + s.out * 0.45;
            prop(out, FloatingRocks, at, s.turn() * Quat::from_rotation_y((s.roll(1) - 0.5) * 1.6), 0.75 + s.roll(2) * 0.35);
            // 쇠사슬이 돌 밑면에 박힌다.
            match s.roll(11) {
                p if p < 0.45 => lamp(out, at + Vec3::Y * 0.55, s.turn(), 0.9 + s.roll(3) * 0.3),
                p if p < 0.80 => prop(out, StarMobile, at + Vec3::Y * 0.50, s.spin(), 0.9 + s.roll(3) * 0.35),
                _ => prop(out, CloudTuft, at + Vec3::Y * 0.1, s.turn(), 0.8),
            }
        }
        n += 2 + (s.roll(14) * 3.0) as usize;
    }
}

/// 벽의 위쪽에 바로 건다. 높은 벽은 위로 갈수록 되풀이한다.
fn hang(out: &mut Vec<Instance>, wall: &[Spot]) {
    let mut n = (wall[0].roll(10) * 2.0) as usize;
    while let Some(s) = wall.get(n) {
        for high in (0..).map(|k| 3.2 + k as f32 * 6.5 + s.roll(12) * 0.8).take_while(|y| y + 2.6 < s.high) {
            let at = s.at + Vec3::Y * high;
            match s.roll(13 + high as u32) {
                p if p < 0.40 && wall.len() > 2 => prop(out, VelvetDrape, at + Vec3::Y * 2.4 + s.out * 0.02, s.turn(), 1.15 + s.roll(2) * 0.3),
                // 끊긴 벽 곁에는 과녁 같은 장치가 있어서 튀어나온 것을 달지 않는다.
                p if p < 0.70 || wall.len() < 5 => prop(out, MirrorFrame, at, s.turn() * Quat::from_rotation_z((s.roll(2) - 0.5) * 0.2), 1.0 + s.roll(3) * 0.3),
                _ => {
                    prop(out, FloatingRocks, at + s.out * 0.55, s.turn() * Quat::from_rotation_y((s.roll(1) - 0.5) * 1.6), 0.7 + s.roll(2) * 0.4);
                    lamp(out, at + s.out * 0.55 + Vec3::Y * 0.5, s.turn(), 0.9);
                }
            }
        }
        n += 2 + (s.roll(14) * 2.0) as usize;
    }
}

/// 소품의 키. 낮은 담과 천장 밑에 들어가는지 본다.
fn tall(shape: Shape) -> f32 {
    match shape {
        CloudTuft => 0.42,
        RugRolls => 0.60,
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
fn put(out: &mut Vec<Instance>, shape: Shape, at: Vec3, turn: Quat, size: f32) {
    prop(out, shape, at, turn, size);
    match shape {
        Candelabra => {
            for (k, tall) in FLAMES.into_iter().enumerate() {
                let arm = Quat::from_rotation_y(k as f32 * 72f32.to_radians()) * Vec3::Z * 0.44;
                flame(out, at + turn * (arm + Vec3::Y * (1.52 + tall)) * size, size);
            }
            flame(out, at + turn * Vec3::Y * 1.91 * size, size);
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
