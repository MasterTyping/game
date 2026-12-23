use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, TAU};

use glam::{Quat, Vec3};

use super::{Spot, Spots};
use crate::models::{Rig, hex, prop};
use crate::render::{GLOW, Instance, PLAIN, WOOD};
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
    piece(CoalPile, 1.6, 1.4, 0.8, 1.05, 0.0),
];
const SMALL: [Piece; 3] = [
    piece(BrassVases, 1.2, 1.1, 0.44, 1.15, 0.32),
    piece(SpringCoils, 1.5, 1.05, 0.46, 1.1, 0.0),
    piece(OilCans, 0.85, 0.62, 0.7, 1.3, 0.24),
];

const OAK: u32 = 0x7a4a2c;
const SHADE: u32 = 0x50301f;
const PALE: u32 = 0xd2a468;
const BRASS: u32 = 0xc09040;
const COPPER: u32 = 0xb4643c;
const IRON: u32 = 0x4c4854;
const FACE: u32 = 0xe6d6ae;
/// 깃발과 깔개. 빨강은 위험의 색이라 쓰지 않는다.
const CLOTHS: [(u32, u32); 4] = [(0x2f7672, 0xd2a050), (0x34557e, 0xd8c08a), (0xb07434, 0x2f5a60), (0x4c6a44, 0xd2b070)];

pub fn dress(out: &mut Vec<Instance>, spots: &Spots) {
    slopes(out);
    // 큰 것, 중간 것, 작은 것, 벽에 거는 것의 차례. 놓을 때마다 다음 모형으로 넘어가야 한 화면에 여러 가지가 보인다.
    let mut turns = spots.feet.first().map_or([0; 4], |s| [2, 3, 4, 18].map(|n| (s.roll(n) * 30.0) as usize));
    for wall in walls(&spots.feet) {
        line(out, &wall, &mut turns);
    }
    for face in faces(spots) {
        hangings(out, face, &mut turns[3]);
    }
    floors(out, &spots.ground);
    skirts(out, spots);
    let mut last = Vec3::INFINITY;
    for s in &spots.ground {
        // 벽에서 굴러 나온 듯 가까이에만 두고 길 한가운데는 비운다.
        if s.luck < 0.16 && spots.feet.iter().any(|f| f.at.distance(s.at) < 2.3) && s.at.distance(last) > 3.0 {
            last = s.at;
            let (shape, size) = [(GearHeap, 0.34), (OilCans, 0.7), (SpringCoils, 0.42), (CableSpool, 0.40)][(s.roll(5) * 4.0) as usize % 4];
            prop(out, shape, s.at - s.out * 0.3, s.spin(), size);
        }
    }
    for edge in walls(&spots.brinks) {
        // 끝을 놋쇠로 둘러 어디까지 디딜 수 있는지 보이고, 옆면에는 마루를 받친 들보의 끝을 낸다.
        let long = edge.len() as f32;
        let mut rig = Rig::new(out, edge[0].at, edge[0].turn());
        rig.part(Box, [long / 2.0 - 0.5, 0.03, -0.07], [long, 0.05, 0.14], BRASS);
        rig.material = WOOD;
        for i in (0..edge.len()).step_by(2) {
            rig.part(Box, [i as f32, -0.36, 0.06], [0.24, 0.26, 0.2], SHADE);
        }
        // 밑의 바닥은 1.2m보다 깊다는 것만 안다.
        for s in edge.iter().filter(|s| s.luck < 0.05) {
            hang(out, s.at + s.out * 0.1, s.turn(), 0.62);
        }
    }
    let mut last = Vec3::INFINITY;
    for s in spots.roofs.iter().filter(|s| s.high > 1.3) {
        if s.luck < 0.12 && s.at.distance(last) > 6.5 {
            last = s.at;
            hang(out, s.at, Quat::from_rotation_y(s.roll(6) - 0.5), (s.high / 1.8).min(1.1));
        }
    }
}

// ---- 높은 벽

/// 한 평면의 벽에서 이어진 자리. 좌표는 벽을 따라 잰 거리와 높이다.
struct Face {
    /// 거리와 높이가 0인 점
    root: Vec3,
    turn: Quat,
    seed: Spot,
    /// 폭 2m인 줄마다 가운데의 거리와 비어 있는 높이들
    columns: Vec<(f32, Vec<[f32; 2]>)>,
    /// 이미 무언가 놓인 곳: 거리의 처음과 끝, 높이의 처음과 끝
    taken: Vec<[f32; 4]>,
}

impl Face {
    /// `apart`는 이미 놓인 것에서 더 띄우는 거리다.
    fn fits(&self, [from, to, low, high]: [f32; 4], apart: f32) -> bool {
        let under: Vec<_> = self.columns.iter().filter(|c| c.0 + 0.9 > from && c.0 - 0.9 < to).collect();
        let (Some(first), Some(last)) = (under.first(), under.last()) else { return false };
        first.0 - 1.0 < from + 0.05
            && last.0 + 1.0 > to - 0.05
            && under.iter().all(|c| c.1.iter().any(|[l, h]| *l <= low && *h >= high))
            && !self.taken.iter().any(|t| t[0] - apart < to && t[1] + apart > from && t[2] - apart < high && t[3] + apart > low)
    }

    /// 가운데가 `x`, 밑이 `y`인 자리가 비었으면 차지한다.
    fn take(&mut self, x: f32, y: f32, [wide, tall]: [f32; 2], apart: f32) -> bool {
        let spot = [x - wide / 2.0, x + wide / 2.0, y, y + tall];
        let free = self.fits(spot, apart);
        if free {
            self.taken.push([spot[0] - 0.25, spot[1] + 0.25, spot[2] - 0.3, spot[3] + 0.3]);
        }
        free
    }

    fn at(&self, x: f32, y: f32) -> Vec3 {
        self.root + self.turn * Vec3::X * x + Vec3::Y * y
    }
}

fn faces(spots: &Spots) -> Vec<Face> {
    let mut list = spots.walls.clone();
    let key = |s: &Spot| [s.out.x, s.out.z, s.at.dot(s.out), s.at.dot(along(s)), s.at.y].map(|v| (v * 20.0).round() as i32);
    list.sort_by_key(key);
    // 줄 사이가 2m보다 벌어지면 기둥이나 구멍이 있다.
    list.chunk_by(|a, b| key(a)[..3] == key(b)[..3] && key(b)[3] - key(a)[3] < 42)
        .map(|wall| {
            let mut columns: Vec<(f32, Vec<[f32; 2]>)> = vec![];
            for s in wall {
                let (x, free) = (s.at.dot(along(s)), [s.at.y, s.at.y + s.high]);
                if columns.last().is_none_or(|c| (c.0 - x).abs() > 0.1) {
                    columns.push((x, vec![]));
                }
                let rows = &mut columns.last_mut().unwrap().1;
                match rows.last_mut() {
                    Some(r) if r[1] >= free[0] => r[1] = r[1].max(free[1]),
                    _ => rows.push(free),
                }
            }
            let s = &wall[0];
            // 벽 밑에 세운 것의 머리 위부터 건다.
            let feet = spots.feet.iter().filter(|f| f.out == s.out && (f.at - s.at).dot(s.out).abs() < 0.1);
            let taken = feet.map(|f| (f.at.dot(along(s)), f.at.y)).map(|(x, y)| [x - 0.5, x + 0.5, y, y + 3.6]).collect();
            Face { root: s.out * s.at.dot(s.out), turn: s.turn(), seed: *s, columns, taken }
        })
        .collect()
}

type Maker = fn(&mut Rig, &Spot);
/// 한 칸의 가운데에 거는 큰 것: 폭과 높이, 만드는 함수.
const GREAT: [([f32; 2], Maker); 6] = [([3.4, 3.4], gauge), ([2.8, 4.4], window), ([3.8, 3.4], timber), ([1.7, 3.9], tank), ([2.8, 4.4], window), ([2.6, 1.9], vent)];
/// 그 양옆에 거는 좁은 것.
const SLIM: [([f32; 2], Maker); 6] = [([1.7, 3.6], banner), ([1.6, 1.4], valve), ([1.7, 3.9], tank), ([1.6, 3.4], weights), ([1.7, 3.6], banner), ([1.7, 3.6], pipes)];

/// 벽 하나를 층층이 나누어, 층마다 가운데의 큰 것과 양옆의 좁은 것을 걸고 그 사이로 관이나 전선을 두른다.
fn hangings(out: &mut Vec<Instance>, mut face: Face, turn: &mut usize) {
    let (west, east) = (face.columns[0].0 - 1.0, face.columns[face.columns.len() - 1].0 + 1.0);
    let ends = |f: fn(f32, f32) -> f32, k: usize, start: f32| face.columns.iter().flat_map(|c| &c.1).map(|r| r[k]).fold(start, f);
    let (low, high) = (ends(f32::min, 0, f32::INFINITY), ends(f32::max, 1, f32::NEG_INFINITY));
    let s = face.seed;
    let mut y = low + 0.2;
    let mut story = 0;
    while y < high - 1.2 {
        let salt = 200 + story * 17;
        run(out, &mut face, [west, east], y + s.roll(salt) * 0.5, *turn);
        let base = y + 1.0;
        // 가운데에서 바깥으로 가며 놓는다. 넓은 벽에는 큰 것과 좁은 것이 번갈아 온다.
        let middle = west.midpoint(east) + (s.roll(salt + 1) - 0.5) * 1.6;
        let mut far = 0.0;
        let mut great = true;
        while far < (east - west) / 2.0 {
            for side in if far == 0.0 { &[1.0][..] } else { &[-1.0, 1.0] } {
                let deck = if great { &GREAT } else { &SLIM };
                *turn += 1;
                let lift = s.roll(salt + 2 + far as u32) * 0.7;
                let x = middle + side * far;
                let mut choice = (0..6).map(|n| deck[(*turn + n) % 6]).chain((s.roll(salt + 60 + far as u32) < 0.4).then_some(([1.6, 1.4], valve as Maker)));
                if let Some((size, make)) = choice.find(|(size, _)| face.take(x, base + lift, *size, 0.0) || face.take(x, base - 0.8, *size, 0.0)) {
                    let foot = face.taken[face.taken.len() - 1][2] + 0.3;
                    make(&mut Rig::new(out, face.at(x, foot + size[1] / 2.0), face.turn), &Spot { luck: s.roll(salt + 40 + *turn as u32 % 97), ..s });
                }
            }
            far += 3.3;
            great = !great;
        }
        y += 6.4 + s.roll(salt + 3) * 1.0;
        story += 1;
    }
    // 고리나 톱니를 피하느라 층이 어긋나 넓게 남은 곳을 메운다.
    for n in 0..face.columns.len() {
        let (x, rows) = face.columns[n].clone();
        for [low, high] in rows {
            let mut y = low + 0.6;
            while y < high - 1.5 {
                *turn += 1;
                let mut choice = (0..6).map(|n| GREAT[(*turn + n) % 6]).chain((0..6).map(|n| SLIM[(*turn + n) % 6]));
                if let Some((size, make)) = choice.find(|(size, _)| face.take(x, y, *size, 1.1)) {
                    make(&mut Rig::new(out, face.at(x, y + size[1] / 2.0), face.turn), &Spot { luck: s.roll(700 + *turn as u32 % 97), ..s });
                }
                y += 1.3;
            }
        }
    }
}

/// 비어 있는 만큼 옆으로 길게 두르는 관이나 전선 다발.
fn run(out: &mut Vec<Instance>, face: &mut Face, [west, east]: [f32; 2], y: f32, turn: usize) {
    let mut x = west;
    while x + 4.0 <= east {
        let mut to = x;
        while to + 2.0 <= east + 0.05 && face.fits([x, to + 2.0, y, y + 0.9], 0.0) {
            to += 2.0;
        }
        if to - x < 3.9 {
            x += 2.0;
            continue;
        }
        let (long, from) = (to - x - 0.5, x + 0.25);
        face.take(from + long / 2.0, y, [long, 0.9], 0.0);
        let mut rig = Rig::new(out, face.at(from, y), face.turn);
        if (turn + x as i32 as usize).is_multiple_of(3) { cables(&mut rig, long) } else { conduit(&mut rig, long, turn) }
        x = to + 2.0;
    }
}

fn rod(rig: &mut Rig, from: Vec3, to: Vec3, wide: f32, color: u32) {
    let way = to - from;
    rig.turned(Cylinder, from.midpoint(to), Quat::from_rotation_arc(Vec3::Y, way.normalize()), Vec3::new(wide, way.length(), wide), hex(color));
}

/// 굵은 관과 가는 관. 양 끝은 벽으로 꺾여 들어간다.
fn conduit(rig: &mut Rig, long: f32, turn: usize) {
    let v = Vec3::new;
    let colors = [COPPER, 0x3e7470, IRON];
    for (n, (y, z, wide)) in [(0.24, 0.3, 0.36), (0.66, 0.22, 0.18)].into_iter().enumerate() {
        let color = colors[(turn + n) % 3];
        let (from, to) = (0.2 + n as f32 * 0.5, long - 0.2 - n as f32 * 0.8);
        rod(rig, v(from, y, z), v(to, y, z), wide, color);
        for x in [from, to] {
            rig.turned(Ball, v(x, y, z), Quat::IDENTITY, Vec3::splat(wide * 1.06), hex(color));
            rod(rig, v(x, y, 0.0), v(x, y, z), wide, color);
            rod(rig, v(x, y, 0.0), v(x, y, 0.06), wide * 1.6, BRASS);
        }
        // 이음매
        let joints = (long / 3.2) as u32;
        for i in 1..joints {
            let x = from + (to - from) * i as f32 / joints as f32;
            rod(rig, v(x - 0.07, y, z), v(x + 0.07, y, z), wide * 1.4, BRASS);
        }
    }
    for i in 0..=(long / 3.0) as u32 {
        rig.part(Box, [0.7 + i as f32 * 3.0 * (long - 1.4) / ((long / 3.0).floor() * 3.0), 0.45, 0.06], [0.14, 0.95, 0.1], IRON);
    }
}

/// 까치발 사이로 늘어진 전선 두 가닥.
fn cables(rig: &mut Rig, long: f32) {
    let spans = (long / 2.6).round().max(1.0);
    let step = (long - 0.4) / spans;
    for i in 0..=spans as u32 {
        let x = 0.2 + i as f32 * step;
        rig.part(Box, [x, 0.6, 0.07], [0.22, 0.6, 0.12], SHADE);
        rig.part(Box, [x, 0.62, 0.24], [0.12, 0.12, 0.4], IRON);
        rig.part(Ball, [x, 0.68, 0.42], [0.2; 3], BRASS);
    }
    for (n, color) in [IRON, COPPER].into_iter().enumerate() {
        for i in 0..spans as u32 {
            let point = |k: u32| {
                let t = k as f32 / 4.0;
                let sag = (0.32 + n as f32 * 0.2) * 4.0 * t * (1.0 - t);
                Vec3::new(0.2 + (i as f32 + t) * step, 0.62 - sag, 0.18 + n as f32 * 0.14)
            };
            (0..4).for_each(|k| rod(rig, point(k), point(k + 1), 0.11, color));
        }
    }
}

const FRONT: Quat = Quat::from_xyzw(std::f32::consts::FRAC_1_SQRT_2, 0.0, 0.0, std::f32::consts::FRAC_1_SQRT_2);

/// 압력계. 벽시계와 헷갈리지 않게 눈금이 위쪽에만 있고 바늘은 하나다.
fn gauge(rig: &mut Rig, s: &Spot) {
    let v = Vec3::new;
    rig.material = WOOD;
    for turn in [0.0, FRAC_PI_4] {
        rig.turned(Box, v(0.0, 0.0, 0.05), Quat::from_rotation_z(turn), v(2.7, 2.7, 0.1), hex(SHADE));
    }
    rig.material = PLAIN;
    rig.turned(Cylinder, v(0.0, 0.0, 0.14), FRONT, v(2.7, 0.16, 2.7), hex(FACE));
    rig.turned(Ring, v(0.0, 0.0, 0.2), FRONT, v(3.0, 1.6, 3.0), hex(BRASS) * 0.8);
    for i in 0..13 {
        let turn = Quat::from_rotation_z(2.1 - i as f32 * 0.35);
        let color = if i < 5 { 0x3e7470 } else if i < 10 { 0x9a7a3c } else { IRON };
        rig.turned(Box, turn * Vec3::Y * 1.02 + Vec3::Z * 0.23, turn, v(0.33, 0.12, 0.03), hex(color));
        if i % 3 == 0 {
            rig.turned(Box, turn * Vec3::Y * 0.8 + Vec3::Z * 0.23, turn, v(0.06, 0.26, 0.03), hex(IRON));
        }
    }
    let needle = Quat::from_rotation_z(1.6 - s.roll(1) * 2.6);
    rig.turned(Cone, needle * Vec3::Y * 0.36 + Vec3::Z * 0.28, needle, v(0.16, 1.1, 0.06), hex(IRON));
    rig.turned(Cylinder, v(0.0, 0.0, 0.28), FRONT, v(0.34, 0.14, 0.34), hex(COPPER));
    rig.part(Box, [0.0, -0.62, 0.24], [0.8, 0.26, 0.04], BRASS);
    for i in 0..4 {
        let turn = Quat::from_rotation_z(i as f32 * FRAC_PI_2 + FRAC_PI_4);
        rig.turned(Ball, turn * Vec3::Y * 1.27 + Vec3::Z * 0.32, Quat::IDENTITY, v(0.14, 0.14, 0.1), hex(IRON));
    }
    rod(rig, v(0.0, -1.4, 0.2), v(0.0, -1.7, 0.2), 0.3, COPPER);
}

/// 불 켜진 아치 창. 유리는 등불보다 어두워 종이나 구슬로 보이지 않는다.
fn window(rig: &mut Rig, s: &Spot) {
    let v = Vec3::new;
    rig.part(Box, [0.0, -0.45, 0.04], [2.2, 3.1, 0.08], SHADE);
    rig.turned(Cylinder, v(0.0, 1.1, 0.04), FRONT, v(2.2, 0.08, 2.2), hex(SHADE));
    rig.material = GLOW;
    for i in 0..6 {
        let [x, y] = [-0.62 + (i % 3) as f32 * 0.62, -1.18 + (i / 3) as f32 * 1.46];
        let warm = 0.52 + s.roll(20 + i) * 0.3;
        rig.turned(Box, v(x, y, 0.1), Quat::IDENTITY, v(0.54, 1.4, 0.04), hex(if i % 5 == 1 { 0xd8884a } else { 0xe0a856 }) * warm);
    }
    for i in 0..3 {
        let turn = Quat::from_rotation_z((i as f32 - 1.0) * 0.95);
        rig.turned(Box, v(0.0, 1.12, 0.1) + turn * Vec3::Y * 0.55, turn, v(0.7, 0.75, 0.04), hex(0xe0a856) * (0.5 + s.roll(40 + i) * 0.25));
    }
    rig.material = WOOD;
    for x in [-1.12, 1.12] {
        rig.part(Box, [x, -0.45, 0.14], [0.26, 3.1, 0.28], OAK);
    }
    for i in 0..7 {
        let turn = Quat::from_rotation_z((i as f32 - 3.0) * 0.5);
        rig.turned(Box, v(0.0, 1.1, 0.14) + turn * Vec3::Y * 1.12, turn, v(0.62, 0.26, 0.28), hex(if i == 3 { BRASS } else { OAK }));
    }
    rig.part(Box, [0.0, -2.0, 0.2], [2.7, 0.24, 0.4], SHADE);
    rig.material = PLAIN;
    for x in [-0.31, 0.31] {
        rig.part(Box, [x, -0.45, 0.16], [0.07, 3.0, 0.08], IRON);
    }
    [-1.18, -0.45, 0.28, 1.08].into_iter().for_each(|y| rig.part(Box, [0.0, y, 0.16], [2.0, 0.08, 0.08], IRON));
    rig.turned(Cylinder, v(0.0, 1.12, 0.17), FRONT, v(0.5, 0.1, 0.5), hex(BRASS));
}

/// 벽을 버티는 나무틀과 빗장.
fn timber(rig: &mut Rig, s: &Spot) {
    let v = Vec3::new;
    rig.material = WOOD;
    for i in 0..7 {
        rig.turned(Box, v(-1.5 + i as f32 * 0.5, 0.0, 0.05), Quat::IDENTITY, v(0.47, 3.0, 0.08), hex([SHADE, 0x63402a, 0x5a3624][(s.roll(i) * 3.0) as usize % 3]));
    }
    for side in [-1.0, 1.0] {
        rig.part(Box, [side * 1.72, 0.0, 0.14], [0.3, 3.3, 0.26], OAK);
        rig.part(Box, [0.0, side * 1.5, 0.15], [3.7, 0.3, 0.26], OAK);
        rig.turned(Box, v(0.0, 0.0, 0.12 + side * 0.02), Quat::from_rotation_z(side * 0.71), v(4.0, 0.24, 0.14), hex(PALE) * 0.72);
    }
    rig.material = PLAIN;
    for (x, y) in [(-1.72, -1.5), (1.72, -1.5), (-1.72, 1.5), (1.72, 1.5), (0.0, 0.0)] {
        rig.part(Box, [x, y, 0.28], [0.44, 0.44, 0.06], IRON);
        rig.part(Ball, [x, y, 0.32], [0.16, 0.16, 0.12], BRASS);
    }
}

/// 벽에 반쯤 묻힌 구리 통.
fn tank(rig: &mut Rig, s: &Spot) {
    let v = Vec3::new;
    let color = if s.roll(1) < 0.5 { COPPER } else { 0x3e7470 };
    rig.turned(Cylinder, v(0.0, 0.0, 0.1), Quat::IDENTITY, v(1.3, 2.7, 1.3), hex(color));
    for side in [-1.0, 1.0] {
        rig.turned(Ball, v(0.0, side * 1.35, 0.1), Quat::IDENTITY, v(1.3, 0.8, 1.3), hex(color) * 0.9);
        rod(rig, v(0.0, side * 1.7, 0.2), v(0.0, side * 1.95, 0.2), 0.3, BRASS);
    }
    for y in [-1.1, 0.0, 1.1] {
        rig.turned(Cylinder, v(0.0, y, 0.1), Quat::IDENTITY, v(1.38, 0.12, 1.38), hex(BRASS) * 0.85);
        for i in 0..3 {
            let turn = Quat::from_rotation_y((i as f32 - 1.0) * 0.7);
            rig.turned(Ball, v(0.0, y, 0.1) + turn * Vec3::Z * 0.7, Quat::IDENTITY, Vec3::splat(0.08), hex(IRON));
        }
    }
    // 물 높이를 보는 대롱
    rig.part(Box, [0.3, 0.0, 0.72], [0.2, 0.6, 0.06], IRON);
    rig.part(Box, [0.3, -0.06, 0.76], [0.08, 0.44, 0.04], 0x9ac0b4);
}

/// 김이 빠지는 쇠살문.
fn vent(rig: &mut Rig, _: &Spot) {
    rig.part(Box, [0.0, 0.0, 0.03], [2.3, 1.6, 0.06], 0x1e1a24);
    for side in [-1.0, 1.0] {
        rig.part(Box, [side * 1.18, 0.0, 0.13], [0.2, 1.8, 0.24], IRON);
        rig.part(Box, [0.0, side * 0.82, 0.13], [2.5, 0.2, 0.24], IRON);
        for y in [-0.82, 0.82] {
            rig.part(Ball, [side * 1.18, y, 0.27], [0.13; 3], BRASS);
        }
    }
    for i in 0..5 {
        rig.turned(Box, Vec3::new(0.0, -0.56 + i as f32 * 0.28, 0.14), Quat::from_rotation_x(0.7), Vec3::new(2.2, 0.24, 0.04), hex(if i % 2 == 0 { COPPER } else { 0x9a5a3a }));
    }
}

/// 주름진 깃발. 톱니 무늬를 달았다.
fn banner(rig: &mut Rig, s: &Spot) {
    let v = Vec3::new;
    let (cloth, trim) = CLOTHS[(s.roll(1) * 4.0) as usize % 4];
    rig.turned(Cylinder, v(0.0, 1.66, 0.26), Quat::from_rotation_z(FRAC_PI_2), v(0.1, 1.7, 0.1), hex(BRASS));
    for side in [-1.0, 1.0] {
        rig.part(Ball, [side * 0.85, 1.66, 0.26], [0.2; 3], BRASS);
        rig.part(Box, [side * 0.6, 1.66, 0.12], [0.08, 0.12, 0.26], IRON);
    }
    for i in 0..5 {
        let x = -0.62 + i as f32 * 0.31;
        // 아래쪽 끝은 제비 꼬리처럼 갈라진다.
        let long = 2.6 + (x.abs() / 0.62) * 0.5;
        let fold = Quat::from_rotation_y(if i % 2 == 0 { 0.4 } else { -0.4 });
        rig.turned(Box, v(x, 1.6 - long / 2.0, 0.2), fold, v(0.35, long, 0.04), hex(cloth) * if i % 2 == 0 { 1.0 } else { 0.84 });
        rig.turned(Box, v(x, 1.66 - long, 0.21), fold, v(0.355, 0.14, 0.05), hex(trim));
    }
    let middle = v(0.0, 0.35, 0.32);
    rig.turned(Ring, middle, FRONT, v(0.95, 0.4, 0.95), hex(trim));
    for i in 0..4 {
        rig.turned(Box, middle, Quat::from_rotation_z(i as f32 * FRAC_PI_4), v(0.14, 1.12, 0.03), hex(trim));
    }
    rig.turned(Cylinder, middle, FRONT, v(0.5, 0.06, 0.5), hex(cloth));
    rig.turned(Cylinder, middle, FRONT, v(0.2, 0.09, 0.2), hex(trim));
}

fn weights(rig: &mut Rig, _: &Spot) {
    hang(rig.out, rig.at + rig.rot * Vec3::new(0.0, 1.7, 0.42), rig.rot, 1.75);
}

fn valve(rig: &mut Rig, s: &Spot) {
    flipped(rig, ValveWheel, -0.7, 1.2, s);
}

fn pipes(rig: &mut Rig, s: &Spot) {
    flipped(rig, PipeCluster, -1.8, 1.18, s);
}

/// 좌우와 빛깔을 바꾸어 같은 모형이 되풀이되어 보이지 않게 한다.
fn flipped(rig: &mut Rig, shape: Shape, y: f32, size: f32, s: &Spot) {
    let tint = [Vec3::ONE, Vec3::new(1.1, 0.95, 0.8), Vec3::new(0.82, 1.0, 1.02)][(s.roll(3) * 3.0) as usize % 3];
    rig.turned(shape, Vec3::Y * y, Quat::IDENTITY, Vec3::new(if s.roll(2) < 0.5 { size } else { -size }, size, size), tint);
}

// ---- 바닥

/// 긴 쪽과 짧은 쪽(m), 만드는 함수. 모두 바닥과 거의 같은 높이라 밟고 지나간다. 둥근 것은 발판 스위치로 보이므로 만들지 않는다.
const BROAD: [([f32; 2], Maker); 6] = [([7.0, 5.0], inlay), ([8.0, 2.0], strip), ([4.0, 4.0], chalk), ([5.0, 3.0], rug), ([4.0, 3.0], plates), ([5.0, 3.0], shavings)];
const NARROW: [([f32; 2], Maker); 4] = [([3.0, 2.0], grate), ([3.0, 3.0], shavings), ([3.0, 2.0], patches), ([2.0, 2.0], hatch)];

/// 넓은 마루의 가운데를 채운다. 큰 것을 띄엄띄엄 놓은 다음, 남은 곳에 작은 것을 더 성기게 놓는다.
fn floors(out: &mut Vec<Instance>, ground: &[Spot]) {
    // 층의 장식이 이미 바닥에 그린 것(악보, 톱니의 홈, 벨트의 이음매)은 덮지 않는다.
    let drawn = |i: &Instance| {
        let half = (0..3).map(|n| i.model.col(n).truncate().abs() / 2.0).sum::<Vec3>();
        (matches!(i.shape, 0..=4) && half.y < 0.05 && half.x.max(half.z) > 0.4).then(|| (i.model.w_axis.truncate(), half))
    };
    let drawn: Vec<(Vec3, Vec3)> = out.iter().filter_map(drawn).collect();
    let bare = |s: &&Spot| !drawn.iter().any(|(at, half)| (s.at - *at).abs().cmplt(*half + Vec3::new(0.6, 0.15, 0.6)).all());
    let ground: Vec<Spot> = ground.iter().filter(bare).copied().collect();
    let mut order: Vec<&Spot> = ground.iter().collect();
    order.sort_by(|a, b| a.luck.total_cmp(&b.luck));
    let mut taken: Vec<(Vec3, [f32; 2], usize)> = vec![];
    // 뒤의 둘은 서로 띄우는 거리와, 같은 것끼리 띄우는 거리다.
    for (first, kinds, apart, alike) in [(0, &BROAD[..], 1.4, 15.0), (10, &NARROW[..], 1.6, 9.0)] {
        let mut turn = 0;
        for s in &order {
            let ways = (0..kinds.len() * 2).map(|n| ((turn + n / 2) % kinds.len(), (n % 2 == 0) == (s.roll(2) < 0.6)));
            let found = ways.map(|(kind, long)| (kind, long, if long { kinds[kind].0 } else { [kinds[kind].0[1], kinds[kind].0[0]] })).find(|&(kind, _, size)| {
                // 홀수 폭은 칸의 가운데, 짝수 폭은 칸의 모서리에 맞춘다.
                let at = s.at + even(size);
                let within = |p: Vec3, more: [f32; 2]| (p.y - at.y).abs() < 0.1 && (p.x - at.x).abs() < size[0] / 2.0 + more[0] && (p.z - at.z).abs() < size[1] / 2.0 + more[1];
                !taken.iter().any(|(p, other, k)| within(*p, other.map(|v| v / 2.0 + apart)) || *k == first + kind && p.distance(at) < alike)
                    && ground.iter().filter(|g| within(g.at, [0.0; 2])).count() as f32 > size[0] * size[1] - 0.5
            });
            if let Some((kind, long, size)) = found {
                turn = kind + 1;
                let at = s.at + even(size);
                taken.push((at, size, first + kind));
                (kinds[kind].1)(&mut Rig::new(out, at + Vec3::Y * 0.03, Quat::from_rotation_y(if long { 0.0 } else { FRAC_PI_2 })), s);
            }
        }
    }
}

fn even(size: [f32; 2]) -> Vec3 {
    let shift = |v: f32| if v % 2.0 == 0.0 { 0.5 } else { 0.0 };
    Vec3::new(shift(size[0]), 0.0, shift(size[1]))
}

/// 테두리 네 변.
fn border(rig: &mut Rig, [wide, deep]: [f32; 2], y: f32, thick: f32, color: u32) {
    for side in [-1.0, 1.0] {
        rig.part(Box, [0.0, y, side * (deep - thick) / 2.0], [wide, 0.03, thick], color);
        rig.part(Box, [side * (wide - thick) / 2.0, y, 0.0], [thick, 0.03, deep], color);
    }
}

/// 짙고 옅은 나무를 마름모로 짜 넣고 놋쇠 줄을 두른 마루.
fn inlay(rig: &mut Rig, _: &Spot) {
    rig.material = WOOD;
    rig.part(Box, [0.0, -0.005, 0.0], [6.6, 0.03, 4.6], 0xa8703f);
    for x in [-2.0, 0.0, 2.0] {
        for (n, wide) in [2.5, 1.7, 0.9].into_iter().enumerate() {
            rig.turned(Box, Vec3::new(x, n as f32 * 0.008, 0.0), Quat::from_rotation_y(FRAC_PI_4), Vec3::new(wide / 1.42, 0.03, wide / 1.42), hex([0x7c4c2c, PALE, 0x8a5430][n]));
        }
        for z in [-1.7, 1.7] {
            rig.turned(Box, Vec3::new(x, 0.0, z), Quat::from_rotation_y(FRAC_PI_4), Vec3::new(0.55, 0.03, 0.55), hex(0x7c4c2c));
        }
    }
    rig.material = PLAIN;
    border(rig, [6.6, 4.6], 0.005, 0.1, BRASS);
    border(rig, [6.1, 4.1], 0.005, 0.05, BRASS);
}

/// 놋쇠 줄 사이에 짙은 널을 길이로 깐 띠. 가로대가 있으면 사다리로 보이므로 두지 않는다.
fn strip(rig: &mut Rig, s: &Spot) {
    rig.material = WOOD;
    for i in 0..3 {
        for side in [-1.0, 1.0] {
            let cut = (s.roll(3 + i) - 0.5) * 1.6;
            let long = 3.8 - side * cut;
            rig.part(Box, [side * 3.8 - side * long / 2.0, 0.0, (i as f32 - 1.0) * 0.42], [long - 0.04, 0.03, 0.39], [0x8a5836, 0x7a4a2c, 0x9c6840][(i as usize + (side > 0.0) as usize) % 3]);
        }
    }
    rig.material = PLAIN;
    for z in [-0.72, 0.72] {
        rig.part(Box, [0.0, 0.006, z], [7.7, 0.04, 0.12], BRASS);
    }
    for x in [-3.85, 3.85] {
        rig.part(Box, [x, 0.01, 0.0], [0.22, 0.045, 1.6], IRON);
        for z in [-0.6, 0.0, 0.6] {
            rig.part(Box, [x, 0.02, z], [0.09, 0.045, 0.09], BRASS);
        }
    }
}

/// 구리와 쇠를 엇갈려 이은 바닥판.
fn plates(rig: &mut Rig, s: &Spot) {
    for i in 0..6 {
        let (x, z) = ((i % 3) as f32 * 1.2 - 1.2, (i / 3) as f32 * 1.2 - 0.6);
        let color = [0x8a7c68, 0xa0714c, 0x74706e][(i as usize + (s.roll(1) * 3.0) as usize) % 3];
        rig.part(Box, [x, 0.0, z], [1.16, 0.03, 1.16], color);
        // 미끄럼을 막는 줄무늬
        for k in [-0.24, 0.24] {
            rig.turned(Box, Vec3::new(x + k, 0.006, z), Quat::from_rotation_y(if i % 2 == 0 { FRAC_PI_4 } else { -FRAC_PI_4 }), Vec3::new(0.5, 0.034, 0.07), hex(color) * 1.2);
        }
    }
    border(rig, [3.76, 2.56], 0.006, 0.1, BRASS);
}

/// 술이 달린 깔개.
fn rug(rig: &mut Rig, s: &Spot) {
    let (wide, deep) = (4.6, 2.6);
    let (cloth, trim) = CLOTHS[(s.roll(1) * 4.0) as usize % 4];
    rig.rot *= Quat::from_rotation_y((s.roll(2) - 0.5) * 0.14);
    rig.part(Box, [0.0, 0.0, 0.0], [wide, 0.04, deep], cloth);
    border(rig, [wide - 0.24, deep - 0.24], 0.01, 0.14, trim);
    border(rig, [wide - 0.7, deep - 0.7], 0.008, 0.06, trim);
    for i in 0..3 {
        let x = (i as f32 - 1.0) * 1.1;
        for (n, size) in [0.78, 0.5, 0.22].into_iter().enumerate() {
            rig.turned(Box, Vec3::new(x, 0.006 + n as f32 * 0.007, 0.0), Quat::from_rotation_y(FRAC_PI_4), Vec3::new(size, 0.035, size), hex([trim, cloth, trim][n]) * 0.9);
        }
    }
    for i in 0..7 {
        for side in [-1.0, 1.0] {
            rig.turned(Box, Vec3::new(side * (wide / 2.0 + 0.08), 0.0, i as f32 * 0.39 - 1.17), Quat::IDENTITY, Vec3::new(0.2, 0.02, 0.18), hex(FACE) * 0.85);
        }
    }
}

/// 밑이 들여다보이는 쇠살.
fn grate(rig: &mut Rig, _: &Spot) {
    rig.part(Box, [0.0, -0.012, 0.0], [2.6, 0.03, 1.6], 0x17141c);
    for i in 0..11 {
        rig.part(Box, [-1.15 + i as f32 * 0.23, 0.0, 0.0], [0.08, 0.035, 1.6], IRON);
    }
    rig.part(Box, [0.0, 0.002, 0.0], [2.6, 0.035, 0.08], IRON);
    border(rig, [2.8, 1.8], 0.006, 0.16, BRASS);
    for (x, z) in [(-1.3, -0.8), (1.3, -0.8), (-1.3, 0.8), (1.3, 0.8)] {
        rig.part(Box, [x, 0.012, z], [0.2, 0.035, 0.2], IRON);
    }
}

/// 마루에 낸 문짝. 경첩과 널의 결이 보여 스위치와 다르다.
fn hatch(rig: &mut Rig, s: &Spot) {
    rig.rot *= Quat::from_rotation_y((s.roll(1) * 4.0).floor() * FRAC_PI_2);
    rig.part(Box, [0.0, -0.01, 0.0], [1.8, 0.03, 1.8], 0x2a1c18);
    rig.material = WOOD;
    for i in 0..5 {
        rig.turned(Box, Vec3::new(-0.66 + i as f32 * 0.33, 0.002, 0.0), Quat::IDENTITY, Vec3::new(0.3, 0.035, 1.62), hex(if i % 2 == 0 { OAK } else { 0x8c5836 }));
    }
    rig.material = PLAIN;
    for z in [-0.5, 0.5] {
        rig.part(Box, [-0.2, 0.012, z], [1.35, 0.035, 0.14], IRON);
        rig.part(Box, [-0.88, 0.012, z], [0.14, 0.05, 0.3], BRASS);
    }
    rig.part(Box, [0.6, 0.014, 0.0], [0.12, 0.035, 0.36], BRASS);
}

/// 분필로 그린 톱니의 설계도.
fn chalk(rig: &mut Rig, s: &Spot) {
    let v = Vec3::new;
    let white = hex(0xf2e8d2);
    rig.rot *= Quat::from_rotation_y(s.roll(1) * TAU);
    let mut stroke = |from: Vec3, to: Vec3| {
        let way = to - from;
        rig.turned(Box, from.midpoint(to), Quat::from_rotation_arc(Vec3::X, way.normalize()), v(way.length() + 0.03, 0.012, 0.045), white);
    };
    let ring = |r: f32, a: f32| v(r * a.cos(), 0.0, r * a.sin());
    // 큰 톱니의 이와 바퀴통
    for i in 0..10 {
        let a = |t: f32| (i as f32 + t) * TAU / 10.0;
        for (p, q) in [((1.15, 0.0), (1.15, 0.45)), ((1.15, 0.45), (1.42, 0.55)), ((1.42, 0.55), (1.42, 0.9)), ((1.42, 0.9), (1.15, 1.0))] {
            stroke(ring(p.0, a(p.1)), ring(q.0, a(q.1)));
        }
        if i % 2 == 0 {
            stroke(ring(0.42, a(0.0)), ring(0.42, a(2.0)));
        }
    }
    // 가운뎃줄은 끊어 긋는다.
    for i in 0..4 {
        let x = -1.7 + i as f32 * 0.92;
        stroke(v(x, 0.0, 0.0), v(x + 0.64, 0.0, 0.0));
        stroke(v(0.0, 0.0, x), v(0.0, 0.0, x + 0.64));
    }
    // 치수와 휘갈긴 글씨
    stroke(v(-1.42, 0.0, 1.8), v(1.42, 0.0, 1.8));
    for x in [-1.42, 1.42] {
        stroke(v(x, 0.0, 1.65), v(x, 0.0, 1.95));
    }
    for i in 0..4 {
        let x = 1.15 + i as f32 * 0.16;
        stroke(v(x, 0.0, -1.6), v(x + 0.08, 0.0, -1.38 - (i % 2) as f32 * 0.12));
    }
}

/// 대팻밥과 톱밥, 흘린 못. 다가가야 보이는 잔 것이다.
fn shavings(rig: &mut Rig, s: &Spot) {
    for i in 0..18 {
        let (a, far) = (s.roll(300 + i) * TAU, s.roll(400 + i).sqrt() * 1.35);
        let curl = Quat::from_rotation_y(s.roll(500 + i) * TAU);
        let at = Vec3::new(a.cos() * far, 0.0, a.sin() * far * 0.8);
        let long = 0.12 + s.roll(600 + i) * 0.24;
        rig.turned(Box, at, curl * Quat::from_rotation_z(0.25), Vec3::new(long, 0.012, 0.08), hex([0xf0d49a, 0xe2b878, 0xc99a5c][i as usize % 3]));
        if i % 6 == 0 {
            rig.turned(Box, at + Vec3::X * 0.2, curl, Vec3::new(0.16, 0.025, 0.025), hex(IRON));
        }
    }
    // 켜다 만 널과 자
    rig.material = WOOD;
    rig.turned(Box, Vec3::new(0.1, 0.03, 0.2), Quat::from_rotation_y(0.5), Vec3::new(1.9, 0.06, 0.26), hex(PALE));
    rig.turned(Box, Vec3::new(-0.1, 0.03, -0.35), Quat::from_rotation_y(0.32), Vec3::new(1.4, 0.05, 0.2), hex(OAK));
}

/// 못질해 덧댄 널과 쇠판.
fn patches(rig: &mut Rig, s: &Spot) {
    rig.rot *= Quat::from_rotation_y((s.roll(1) - 0.5) * 0.3);
    rig.part(Box, [0.1, 0.0, 0.5], [1.5, 0.03, 1.0], 0x7a6a58);
    for (x, z) in [(-0.55, 0.1), (0.75, 0.1), (-0.55, 0.9), (0.75, 0.9)] {
        rig.part(Ball, [x, 0.015, z], [0.09, 0.03, 0.09], IRON);
    }
    rig.material = WOOD;
    for i in 0..3 {
        rig.turned(Box, Vec3::new(-0.05, 0.002, -1.05 + i as f32 * 0.3), Quat::from_rotation_y((s.roll(5 + i) - 0.5) * 0.12), Vec3::new(1.7, 0.035, 0.26), hex([OAK, 0x966038, SHADE][i as usize]));
    }
}

/// 방을 두른 낮은 난간의 바깥 면. 남쪽을 등진 화면에서는 맨 앞에 크게 보인다. 난간은 두께 1m이고 -2m에서 0.8m까지 선다.
fn skirts(out: &mut Vec<Instance>, spots: &Spots) {
    for way in [Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z] {
        let level = || spots.ground.iter().chain(&spots.feet).filter(|s| s.at.y.abs() < 0.1);
        let rim = level().map(|s| s.at.dot(way)).fold(f32::NEG_INFINITY, f32::max);
        // 벽 밑이나 끊긴 모서리가 더 바깥에 있으면 난간이 아니다.
        let open = |s: &&Spot| s.at.y.abs() < 0.1 && s.at.dot(way) > rim - 0.2;
        if !rim.is_finite() || spots.brinks.iter().filter(open).any(|s| s.out == way) || spots.feet.iter().filter(open).any(|s| s.out == -way) {
            continue;
        }
        let turn = Quat::from_rotation_y(way.x.atan2(way.z));
        let side = turn * Vec3::X;
        // 문 앞에는 자리가 없으므로 바닥 전체의 끝에서 끝까지 잰다.
        let along = level().map(|s| s.at.dot(side));
        let (from, to) = along.fold((f32::INFINITY, f32::NEG_INFINITY), |(l, h), x| (l.min(x), h.max(x)));
        if to - from < 8.0 {
            continue;
        }
        let (from, to) = (from - 0.5, to + 0.5);
        let (long, bays) = (to - from, ((to - from) / 4.0).round());
        let mut rig = Rig::new(out, way * (rim + 1.5) + side * from, turn);
        rig.part(Box, [long / 2.0, 0.62, 0.05], [long, 0.14, 0.1], BRASS);
        rig.part(Box, [long / 2.0, -1.72, 0.05], [long, 0.2, 0.1], IRON);
        for i in 0..=bays as u32 {
            let x = long * i as f32 / bays;
            rig.material = WOOD;
            rig.part(Box, [x, -0.6, 0.1], [0.34, 2.7, 0.24], SHADE);
            rig.material = PLAIN;
            for y in [-1.72, 0.62] {
                rig.part(Box, [x, y, 0.2], [0.46, 0.34, 0.1], BRASS);
                rig.part(Ball, [x, y, 0.27], [0.15, 0.15, 0.1], IRON);
            }
            if i as f32 >= bays {
                break;
            }
            let (x, wide) = (x + long / bays / 2.0, long / bays - 0.8);
            match i % 4 {
                // 쇠살
                1 => {
                    rig.part(Box, [x, -0.55, 0.02], [wide * 0.6, 1.3, 0.06], 0x1e1a24);
                    (0..5).for_each(|k| rig.turned(Box, Vec3::new(x, -1.03 + k as f32 * 0.24, 0.07), Quat::from_rotation_x(0.7), Vec3::new(wide * 0.6, 0.2, 0.04), hex(COPPER) * 0.85));
                }
                // 길게 지나는 관
                3 => {
                    rod(&mut rig, Vec3::new(x - wide / 2.0, -0.35, 0.16), Vec3::new(x + wide / 2.0, -0.35, 0.16), 0.24, COPPER);
                    rod(&mut rig, Vec3::new(x - wide / 2.0, -0.85, 0.12), Vec3::new(x + wide / 2.0, -0.85, 0.12), 0.14, 0x3e7470);
                    [-0.25, 0.25].into_iter().for_each(|k| rig.part(Box, [x + wide * k, -0.6, 0.18], [0.12, 0.9, 0.24], IRON));
                }
                // 빗장
                _ => {
                    rig.material = WOOD;
                    let slant = (2.0 / wide).atan() * if i % 4 == 0 { 1.0 } else { -1.0 };
                    rig.turned(Box, Vec3::new(x, -0.55, 0.05), Quat::from_rotation_z(slant), Vec3::new(wide * 1.12, 0.22, 0.12), hex(OAK));
                    rig.material = PLAIN;
                }
            }
        }
    }
}

/// 비탈에는 놓을 자리를 찾아 주지 않으므로, 먼저 가로질러 놓인 판자를 읽어 그 사이를 꾸민다.
fn slopes(out: &mut Vec<Instance>) {
    let tilted = |i: &&Instance| {
        let [x, _, z] = [0, 1, 2].map(|n| i.model.col(n).truncate());
        i.shape == Box as u32 && z.length() > 8.0 && x.y.abs() > 0.05 * x.length() && x.y.abs() < 0.6 * x.length() && x.length() < 1.0
    };
    let planks: Vec<(Vec3, Vec3, f32)> = out.iter().filter(tilted).map(|i| (i.model.w_axis.truncate(), i.model.x_axis.truncate().normalize(), i.model.z_axis.length() / 2.0)).collect();
    for (n, pair) in planks.windows(2).enumerate() {
        let [(at, down, half), (next, ..)] = [pair[0], pair[1]];
        let gap = at.distance(next);
        if gap > 5.0 || (next - at).normalize().dot(down) < 0.99 {
            continue;
        }
        let mut rig = Rig::new(out, at.midpoint(next), Quat::from_rotation_arc(Vec3::X, down));
        let long = gap - 0.34;
        for side in [-1.0, 1.0] {
            // 양옆은 짙은 널로 깔고 놋쇠 줄로 갈라, 가운데가 달리는 길로 보인다.
            rig.material = WOOD;
            rig.part(Box, [0.0, 0.01, side * (half - 0.9)], [long, 0.04, 1.6], if n % 2 == 0 { 0x8c5a36 } else { 0x7c4c2e });
            rig.material = PLAIN;
            rig.part(Box, [0.0, 0.02, side * (half - 1.8)], [gap, 0.05, 0.12], BRASS);
            rig.part(Box, [0.0, 0.03, side * (half - 0.9)], [0.3, 0.05, 1.6], if n % 3 == 0 { BRASS } else { IRON });
        }
        rig.material = WOOD;
        // 내려가는 쪽을 가리키는 화살 무늬
        if n % 2 == 0 {
            for side in [-1.0, 1.0] {
                rig.turned(Box, Vec3::new(0.0, 0.012, side * 1.05), Quat::from_rotation_y(side * 0.62), Vec3::new(0.5, 0.04, 2.6), hex(0xa8703f));
            }
        }
        // 난간 밖에 세운 등불과, 옆면에 늘어뜨린 깃발
        let upright = |side: f32, y: f32| at.midpoint(next) + Vec3::new(0.0, y, side * (half + 0.75));
        if n % 4 == 1 {
            for side in [-1.0, 1.0] {
                let mut post = Rig::new(out, upright(side, 0.0), Quat::IDENTITY);
                post.part(Cylinder, [0.0, 0.4, 0.0], [0.2, 4.4, 0.2], IRON);
                post.part(Box, [0.0, -0.4, -side * 0.3], [0.3, 0.3, 0.9], SHADE);
                post.part(Cylinder, [0.0, 2.5, 0.0], [0.4, 0.16, 0.4], BRASS);
                post.part(Cone, [0.0, 3.4, 0.0], [0.8, 0.4, 0.8], 0x3e7470);
                post.part(Ball, [0.0, 3.66, 0.0], [0.16; 3], BRASS);
                for (x, z) in [(-0.22, -0.22), (0.22, -0.22), (-0.22, 0.22), (0.22, 0.22)] {
                    post.part(Box, [x, 2.9, z], [0.05, 0.7, 0.05], IRON);
                }
                post.material = GLOW;
                post.part(Ball, [0.0, 2.88, 0.0], [0.34, 0.5, 0.34], 0xffd070);
            }
        }
    }
}

// ---- 벽 밑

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
                _ => hang(out, at + Vec3::Y * 3.5 + s.out * 0.4, s.turn(), 1.0),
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

fn hang(out: &mut Vec<Instance>, at: Vec3, turn: Quat, size: f32) {
    prop(out, HangingChains, at, turn, size);
    glow(out, at, turn, size, [0.30, -1.332, 0.0], [0.30, 0.36, 0.30]);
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

    /// 만든 것이 적어 둔 자리를 넘으면 벽에서는 이웃과 겹치고, 바닥에서는 발에 걸릴 듯 보인다.
    #[test]
    fn makers_stay_inside_their_places() {
        let meshes = crate::shapes::build();
        let bounds = |make: Maker, luck: f32| {
            let mut out = vec![];
            make(&mut Rig::new(&mut out, Vec3::ZERO, Quat::IDENTITY), &Spot { at: Vec3::ZERO, out: Vec3::Z, high: 1.0, luck });
            let points = out.iter().flat_map(|i| {
                let range = &meshes.ranges[i.shape as usize];
                meshes.vertices[range.start as usize..range.end as usize].iter().map(|v| i.model.transform_point3(v.position))
            });
            points.fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(l, h), p| (l.min(p), h.max(p)))
        };
        for luck in [0.1, 0.37, 0.64, 0.93] {
            for (n, ([wide, tall], make)) in GREAT.into_iter().chain(SLIM).enumerate() {
                let (low, high) = bounds(make, luck);
                assert!(high.x.max(-low.x) < wide / 2.0 + 0.3 && high.y.max(-low.y) < tall / 2.0 + 0.3 && high.z < 1.1, "벽 {n} {low} {high}");
            }
            for (n, ([long, short], make)) in BROAD.into_iter().chain(NARROW).enumerate() {
                let (low, high) = bounds(make, luck);
                // 분필 그림은 아무 쪽으로나 돌려 그린다.
                assert!(high.x.max(-low.x) < long / 2.0 + 0.6 && high.z.max(-low.z) < short / 2.0 + 0.6 && high.y < 0.1, "바닥 {n} {low} {high}");
            }
        }
    }
}
