use glam::{Quat, Vec3};

use super::{Spot, Spots};
use crate::models::{Rig, hex, prop};
use crate::render::{GLOW, Instance};
use crate::shapes::Shape::{self, *};

/// 벽 밑에 놓는 모형.
struct Piece {
    shape: Shape,
    wide: f32,
    high: f32,
    /// 낮은 자리에 맞추어 이만큼까지 줄여도 어색하지 않다.
    least: f32,
    /// 넓은 자리에서 키우는 정도. 벽에서 1.2m쯤을 넘지 않는 데까지다.
    most: f32,
    /// 원점을 벽에서 떼는 거리. 뒤가 z=0인 것은 0이다.
    off: f32,
}

const fn piece(shape: Shape, wide: f32, high: f32, least: f32, most: f32, off: f32) -> Piece {
    Piece { shape, wide, high, least, most, off }
}

const BIG: [Piece; 6] = [
    piece(SteamBoiler, 1.45, 2.85, 0.9, 1.1, -0.08),
    piece(PartsShelf, 1.6, 2.55, 0.9, 1.4, 0.0),
    piece(WorkBench, 2.0, 1.95, 0.95, 1.25, 0.0),
    piece(ClockCase, 0.9, 2.8, 0.9, 1.5, 0.0),
    piece(CrateStack, 1.75, 1.75, 0.7, 1.2, 0.05),
    piece(PipeCluster, 1.3, 3.0, 0.95, 1.5, 0.0),
];
const MIDDLE: [Piece; 5] = [
    piece(GearHeap, 1.7, 1.2, 0.38, 1.1, 0.0),
    piece(LampPost, 1.05, 2.65, 0.9, 1.4, 0.0),
    piece(CableSpool, 1.65, 1.05, 0.44, 1.1, 0.0),
    piece(DrawingEasel, 1.2, 1.7, 0.9, 1.3, 0.0),
    piece(CoalPile, 1.6, 1.35, 0.8, 1.05, 0.0),
];
const SMALL: [Piece; 3] = [
    piece(BrassVases, 1.2, 1.1, 0.44, 1.15, 0.32),
    piece(SpringCoils, 1.5, 1.0, 0.46, 1.1, 0.0),
    piece(OilCans, 0.85, 0.62, 0.7, 1.3, 0.24),
];

/// 벽에 건 것 위로는 안내판이 걸리는 높이다.
// shortcut: 자리에는 안내판의 위치가 없어 북쪽 벽의 이 띠를 통째로 비운다, Spot이 가려진 높이를 알려 주면 채운다
const SIGNS: [f32; 2] = [4.0, 8.0];

pub fn dress(out: &mut Vec<Instance>, spots: &Spots) {
    // 큰 것, 중간 것, 작은 것, 벽에 거는 것의 차례. 놓을 때마다 다음 모형으로 넘어가야 한 화면에 여러 가지가 보인다.
    let mut turns = spots.feet.first().map_or([0; 4], |s| [2, 3, 4, 18].map(|n| (s.roll(n) * 30.0) as usize));
    for wall in walls(&spots.feet) {
        line(out, &wall, &mut turns);
        climb(out, &wall, &mut turns[3]);
    }
    let mut last = Vec3::INFINITY;
    for s in &spots.ground {
        // 벽에서 굴러 나온 듯 가까이에만 두고 길 한가운데는 비운다.
        if s.luck < 0.16 && spots.feet.iter().any(|f| f.at.distance(s.at) < 2.3) && s.at.distance(last) > 3.0 {
            last = s.at;
            let (shape, size) = [(GearHeap, 0.34), (OilCans, 0.7), (SpringCoils, 0.42), (CableSpool, 0.40)][(s.roll(5) * 4.0) as usize % 4];
            prop(out, shape, s.at - s.out * 0.3, s.spin(), size);
        }
    }
    for s in &spots.brinks {
        // 밑의 바닥은 1.2m보다 깊다는 것만 안다.
        if s.luck < 0.10 {
            hang(out, s.at + s.out * 0.1, s.turn(), 0.62);
        }
    }
    let mut last = Vec3::INFINITY;
    for s in spots.roofs.iter().filter(|s| s.high > 1.3) {
        if s.luck < 0.12 && s.at.distance(last) > 3.0 {
            last = s.at;
            hang(out, s.at, Quat::from_rotation_y(s.roll(6) - 0.5), (s.high / 1.8).min(1.1));
        }
    }
}

/// 모형의 +x가 향하는 쪽. 벽을 따라간다.
fn along(s: &Spot) -> Vec3 {
    s.turn() * Vec3::X
}

/// 끊기지 않고 이어진 벽 밑끼리 묶는다.
fn walls(feet: &[Spot]) -> Vec<Vec<Spot>> {
    let mut feet = feet.to_vec();
    let key = |s: &Spot| [s.out.x, s.out.z, s.at.dot(s.out), s.at.y, s.at.dot(along(s))].map(|v| (v * 20.0).round() as i32);
    feet.sort_by_key(key);
    feet.chunk_by(|a, b| key(a)[..4] == key(b)[..4] && key(b)[4] - key(a)[4] < 25).map(<[Spot]>::to_vec).collect()
}

/// 벽 밑을 따라 큰 것 하나에 중간 것과 작은 것을 붙여 무더기를 만들고, 무더기 사이는 비운다.
fn line(out: &mut Vec<Instance>, wall: &[Spot], turns: &mut [usize; 4]) {
    let (first, side) = (wall[0], along(&wall[0]));
    let end = wall.len() as f32;
    let mut x = 0.0;
    let mut beat = (first.roll(7) * 4.0) as usize;
    while x < end {
        let s = wall[x as usize];
        let deck: &[&[Piece]] = match beat % 5 {
            0 | 3 => &[&MIDDLE, &SMALL],
            1 => &[&BIG, &MIDDLE, &SMALL],
            2 => &[&SMALL, &MIDDLE],
            _ => {
                beat += 1;
                x += 0.4 + s.roll(8) * 1.0;
                continue;
            }
        };
        beat += 1;
        let fits = |p: &&Piece| {
            let to = x + p.wide * p.least;
            to <= end + 0.1 && wall[x as usize..(to.ceil() as usize).min(wall.len())].iter().all(|s| s.high >= p.high * p.least)
        };
        let found = deck.iter().find_map(|pieces| {
            let kind = [&BIG[..], &MIDDLE, &SMALL].iter().position(|d| std::ptr::eq(d.as_ptr(), pieces.as_ptr()))?;
            let n = (0..pieces.len()).map(|n| (turns[kind] + n) % pieces.len()).find(|n| fits(&&pieces[*n]))?;
            turns[kind] = n + 1;
            Some(&pieces[n])
        });
        let Some(p) = found else {
            x += 1.0;
            continue;
        };
        let room = wall[x as usize..((x + p.wide).ceil() as usize).min(wall.len())].iter().map(|s| s.high).fold(f32::INFINITY, f32::min);
        let size = (p.most * (0.86 + s.roll(9) * 0.14)).min(room / p.high).min((end + 0.1 - x) / p.wide).max(p.least);
        let at = first.at + side * (x + p.wide * size / 2.0 - 0.5);
        // 벽에 붙는 가구는 반듯하게, 무더기는 조금씩 틀어 놓는다.
        let sway = if p.least < 0.85 { (s.roll(10) - 0.5) * 0.3 } else { 0.0 };
        place(out, p, at, s.turn() * Quat::from_rotation_y(sway), size);
        // 얕은 가구 앞에는 작은 것을 겹친다.
        if matches!(p.shape, PartsShelf | ClockCase | PipeCluster) && s.roll(11) < 0.7 {
            let small = if s.roll(12) < 0.5 { OilCans } else { BrassVases };
            prop(out, small, at + s.out * 0.84 + side * (s.roll(13) - 0.5) * p.wide * 0.7, s.turn() * Quat::from_rotation_y(s.roll(14) - 0.5), 0.72);
        }
        // 낮은 무더기 뒤의 빈 벽에는 관이나 도르래를 건다.
        if p.high < 1.4 && room > 3.4 && s.roll(16) < 0.75 {
            turns[3] += 1;
            match turns[3] % 3 {
                0 => prop(out, PipeCluster, at, s.turn(), 1.1),
                1 => prop(out, ValveWheel, at + Vec3::Y * 1.75, s.turn(), 1.2),
                _ => hang(out, at + Vec3::Y * 3.8 + s.out * 0.4, s.turn(), 1.15),
            }
        }
        // 이웃과 살짝 겹쳐야 한 무더기로 보인다.
        x += p.wide * size * 0.93;
    }
}

fn place(out: &mut Vec<Instance>, p: &Piece, at: Vec3, turn: Quat, size: f32) {
    let at = at + turn * Vec3::Z * p.off * size;
    prop(out, p.shape, at, turn, size);
    match p.shape {
        SteamBoiler => glow(out, at, turn, size, [0.0, 0.36, 1.105], [0.33, 0.29, 0.03]),
        LampPost => glow(out, at, turn, size, [0.42, 1.865, 0.34], [0.30, 0.35, 0.30]),
        CrateStack => glow(out, at, turn, size, [0.55, 0.82, 0.34], [0.23, 0.27, 0.23]),
        _ => {}
    }
}

/// 높은 벽에는 관과 도르래를 드문드문 걸어 올린다. 위로 갈수록 성기다.
fn climb(out: &mut Vec<Instance>, wall: &[Spot], turn: &mut usize) {
    for s in wall.iter().skip((wall[0].roll(15) * 2.0) as usize).step_by(3) {
        let mut y = 3.3;
        for n in 0.. {
            let (shape, tall) = [(PipeCluster, 3.0), (ValveWheel, 0.9), (HangingChains, 1.8)][*turn % 3];
            *turn += 1;
            if y + tall > s.high {
                break;
            }
            let hidden = s.out == Vec3::Z && y + tall > SIGNS[0] && y < SIGNS[1];
            if !hidden && s.roll(60 + n) < 0.55 / (1.0 + y * 0.08) {
                let at = s.at + Vec3::Y * y;
                match shape {
                    HangingChains => hang(out, at + Vec3::Y * tall + s.out * 0.36, s.turn(), 1.0),
                    _ => prop(out, shape, at, s.turn(), 1.0),
                }
            }
            y += tall + 0.4 + s.roll(100 + n) * 1.5;
        }
    }
}

fn hang(out: &mut Vec<Instance>, at: Vec3, turn: Quat, size: f32) {
    prop(out, HangingChains, at, turn, size);
    glow(out, at, turn, size, [0.30, -1.332, 0.0], [0.24, 0.28, 0.24]);
}

/// 창 안의 불빛
fn glow(out: &mut Vec<Instance>, at: Vec3, turn: Quat, size: f32, center: [f32; 3], wide: [f32; 3]) {
    let mut rig = Rig { material: GLOW, ..Rig::new(out, at, turn) };
    rig.turned(Ball, Vec3::from(center) * size, Quat::IDENTITY, Vec3::from(wide) * size, hex(0xffd070));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 표의 크기가 GLB와 다르면 가구가 벽을 뚫거나 길로 튀어나온다.
    #[test]
    fn pieces_match_their_models_and_stay_near_the_wall() {
        let meshes = crate::shapes::build();
        for p in BIG.iter().chain(&MIDDLE).chain(&SMALL) {
            let range = &meshes.ranges[p.shape as usize];
            let points = meshes.vertices[range.start as usize..range.end as usize].iter().map(|v| v.position);
            let (low, high) = points.fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(l, h), p| (l.min(p), h.max(p)));
            assert!(high.y <= p.high && high.y > p.high - 0.15, "{:?} 높이 {}", p.shape, high.y);
            assert!((high.x - low.x - p.wide).abs() < 0.2, "{:?} 폭 {}", p.shape, high.x - low.x);
            assert!((high.z + p.off) * p.most < 1.27 && low.z + p.off > -0.11, "{:?} 깊이 {} {}", p.shape, low.z, high.z);
        }
    }
}
