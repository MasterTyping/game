use glam::{Quat, Vec3};
use sim::castle::Place;
use sim::level::Level;

use super::{Spot, Spots};
use crate::models::{Rig, hex, instance};
use crate::render::{GLOW, Instance, PLAIN};
use crate::shapes::Shape::{self, *};

/// 무리의 크기. 카메라가 멀어 실제 크기대로 두면 벽 밑의 가는 줄로만 보인다.
const BIG: f32 = 1.2;

/// 함께 놓는 소품 하나: 모형, 벽을 따라 떨어진 거리, 벽에서 나온 거리, 크기, 모형의 높이.
type Piece = (Shape, f32, f32, f32, f32);

const GROVE: &[Piece] = &[
    (OakTree, 0.0, 0.66, 1.0, 4.05),
    (Boulder, 1.7, 0.6, 0.85, 0.85),
    (Shrub, -1.35, 0.5, 1.15, 0.9),
    (ToadstoolRing, -0.75, 0.95, 0.8, 0.55),
    (FernClump, 0.95, 0.85, 0.85, 0.65),
    (MossyLog, -2.9, 0.5, 0.9, 0.9),
    (Wildflowers, 2.5, 0.8, 1.0, 0.5),
    (FernClump, -2.2, 0.45, 1.1, 0.65),
];
const RUIN: &[Piece] = &[
    (BrokenColumn, 0.0, 0.5, 1.15, 1.85),
    (StoneLantern, 1.75, 0.5, 1.0, 1.75),
    (Boulder, -1.75, 0.55, 0.9, 0.85),
    (Shrub, 0.95, 0.35, 0.95, 0.9),
    (FernClump, -0.95, 0.8, 0.9, 0.65),
    (FernClump, 2.5, 0.55, 1.1, 0.65),
    (Wildflowers, 1.15, 0.9, 1.0, 0.5),
    (Shrub, -2.7, 0.45, 1.1, 0.9),
    (BrokenColumn, -3.9, 0.5, 0.8, 1.85),
];
const SHED: &[Piece] = &[
    (Barrels, 0.0, 0.5, 1.1, 1.8),
    (ClayPots, 1.65, 0.6, 1.05, 0.95),
    (PicketFence, -1.75, 0.25, 1.1, 1.15),
    (Wildflowers, -1.2, 0.65, 1.1, 0.5),
    (Wildflowers, -2.0, 0.6, 1.2, 0.5),
    (Shrub, 2.75, 0.45, 1.0, 0.9),
    (FernClump, 0.85, 0.35, 0.9, 0.65),
];
const HARVEST: &[Piece] = &[
    (HayCart, 0.0, 0.62, 1.0, 1.9),
    (Barrels, -1.95, 0.5, 1.0, 1.8),
    (ClayPots, 2.0, 0.6, 1.0, 0.95),
    (Wildflowers, 1.3, 1.0, 1.0, 0.5),
    (Shrub, -3.1, 0.45, 1.05, 0.9),
    (Shrub, 3.0, 0.4, 0.9, 0.9),
];
const APIARY: &[Piece] = &[
    (BeeHive, 0.0, 0.42, 1.15, 1.65),
    (PicketFence, 1.6, 0.25, 1.05, 1.15),
    (Shrub, -1.0, 0.45, 1.1, 0.9),
    (ClayPots, -2.1, 0.6, 0.9, 0.95),
    (Wildflowers, 0.75, 0.75, 1.2, 0.5),
    (Wildflowers, 1.45, 0.65, 1.1, 0.5),
    (Wildflowers, 2.2, 0.7, 1.25, 0.5),
    (Wildflowers, -0.6, 0.95, 1.0, 0.5),
];
const FALLEN: &[Piece] = &[
    (MossyLog, 0.0, 0.5, 1.1, 0.9),
    (ToadstoolRing, 1.45, 0.65, 0.95, 0.55),
    (FernClump, -1.35, 0.5, 1.15, 0.65),
    (Boulder, 2.4, 0.5, 0.65, 0.85),
    (FernClump, 0.6, 0.35, 1.1, 0.65),
    (Wildflowers, -0.7, 0.9, 1.0, 0.5),
];
const LANTERN: &[Piece] = &[
    (StoneLantern, 0.0, 0.5, 1.1, 1.75),
    (Shrub, 0.95, 0.45, 0.95, 0.9),
    (Boulder, -1.15, 0.5, 0.6, 0.85),
    (FernClump, 0.45, 0.85, 0.7, 0.65),
    (Wildflowers, -0.5, 0.85, 1.0, 0.5),
];

fn put(out: &mut Vec<Instance>, shape: Shape, s: &Spot, at: Vec3, turn: Quat, size: f32) {
    // 같은 모형이 나란히 서도 볕에 바랜 정도가 다르다.
    let (sun, warm) = (0.90 + s.roll(shape as u32 + 11) * 0.2, (s.roll(shape as u32 + 12) - 0.5) * 0.10);
    let color = Vec3::new(sun + warm, sun, sun - warm).extend(1.0);
    out.push(instance(shape, at, turn, Vec3::splat(size), color, PLAIN));
    if shape == StoneLantern {
        // 창 안의 불빛
        let mut rig = Rig { material: GLOW, ..Rig::new(out, at, turn) };
        rig.turned(Ball, Vec3::Y * 1.04 * size, Quat::IDENTITY, Vec3::new(0.345, 0.27, 0.345) * size, hex(0xffd878));
    }
}

/// `s`에서 벽을 따라 `along`만큼 간 곳의 자리. 벽이 끊기거나 문 앞이면 없다.
fn beside<'a>(feet: &'a [Spot], s: &Spot, along: f32) -> Option<&'a Spot> {
    let at = s.at + s.out.cross(Vec3::Y) * along;
    feet.iter().find(|f| f.out == s.out && f.at.distance_squared(at) < 0.36)
}

pub fn dress(out: &mut Vec<Instance>, spots: &Spots, place: Place) {
    let shop = place == Place::Shop;
    // 안뜰과 상점은 손질한 곳이고, 새 방들은 버려진 곳이다.
    let sets: &[&[Piece]] = match place {
        Place::Shop => &[SHED, HARVEST],
        Place::Hub => &[APIARY, GROVE, SHED, LANTERN, HARVEST],
        Place::Rooms => &[GROVE, RUIN, FALLEN, LANTERN, RUIN],
        _ => &[GROVE, SHED, RUIN, APIARY, HARVEST, FALLEN, LANTERN],
    };
    // 벽에 걸린 안내판은 바닥보다 높아 자리를 고를 때 걸러지지 않는다. 키 큰 것과 덩굴이 피해야 한다.
    let signs: Vec<Vec3> = Level::of(place).signs.iter().map(|s| s.pos).collect();
    let hides = |at: Vec3, wide: f32, low: f32, high: f32| signs.iter().any(|p| (p.x - at.x).abs() < wide + 1.9 && p.y + 1.3 > low && p.y - 1.3 < high);
    // 아주 넓은 방에서는 같은 양을 더 넓게 편다. 그대로 두면 방 하나가 삼각형 예산을 넘는다.
    let (vast, open) = ((spots.feet.len() as f32 / 220.0).max(1.0), (800.0 / spots.ground.len() as f32).min(1.0));
    let mut centers: Vec<Vec3> = vec![];
    // 이미 놓은 것과, 겹쳐도 되는 거리
    let mut taken: Vec<(Vec3, f32)> = vec![];
    for s in spots.feet.iter().filter(|s| s.high > 0.6) {
        // 무리와 무리 사이는 쉬어 간다.
        let rest = if shop { 4.0 } else { (6.5 + s.roll(4) * 3.0) * vast };
        if centers.iter().any(|c| c.distance(s.at) < rest) || [-1.0, 1.0].iter().any(|&along| beside(&spots.feet, s, along).is_none()) {
            continue;
        }
        let first = centers.len();
        let Some(set) = (0..sets.len()).map(|n| sets[(first + n) % sets.len()]).find(|set| {
            let tall = set[0].4 * set[0].3 * BIG;
            tall <= s.high && !(tall > 2.5 && hides(s.at, 1.8, s.at.y, s.at.y + tall))
        }) else { continue };
        centers.push(s.at);
        let mirror = if s.roll(5) < 0.5 { -1.0 } else { 1.0 };
        for (n, &(shape, along, far, size, tall)) in set.iter().enumerate() {
            let along = along * mirror * BIG;
            let Some(foot) = beside(&spots.feet, s, along) else { continue };
            let size = size * BIG * if n == 0 { 1.0 } else { 0.9 + foot.roll(6) * 0.2 };
            let at = s.at + s.out.cross(Vec3::Y) * along + s.out * far * (0.5 + BIG / 2.0);
            let wide = match shape {
                OakTree | HayCart | MossyLog | BrokenColumn | Barrels | PicketFence | Boulder | ClayPots => 0.75,
                _ => 0.35,
            } * size;
            if tall * size > foot.high || taken.iter().any(|(p, r)| p.distance(at) < r + wide) {
                continue;
            }
            // 바르게 선 것은 벽을 등지고, 풀과 돌은 아무 쪽이나 본다.
            let turn = match shape {
                Shrub | FernClump | Wildflowers | ToadstoolRing => foot.spin(),
                PicketFence | HayCart | OakTree => s.turn() * Quat::from_rotation_y((foot.roll(7) - 0.5) * 0.12),
                _ => s.turn() * Quat::from_rotation_y((foot.roll(7) - 0.5) * 0.7),
            };
            put(out, shape, foot, at, turn, size);
            taken.push((at, wide * 0.8));
        }
    }

    for s in &spots.feet {
        let side = s.out.cross(Vec3::Y);
        let along = s.at.dot(side);
        // 몇 m에 걸쳐 우거졌다 성글어지는 정도
        let thick = 0.5 + 0.5 * (along * 0.55 + s.at.y + s.out.x * 2.0).sin();
        let lush = thick / vast.sqrt();
        for n in 0..if thick > 0.35 * vast { 3 } else { 2 } {
            // 상점 바닥은 마루라서 화분만 놓는다.
            let (shape, tall, size) = match s.roll(20 + n) {
                _ if shop && n > 0 => continue,
                _ if shop => (ClayPots, 0.95, 0.9),
                r if r < 0.15 * lush => (Shrub, 0.9, 1.1),
                r if r < 0.36 * lush => (FernClump, 0.65, 1.0),
                r if r < 0.36 * lush + 0.18 => (Wildflowers, 0.5, 1.2),
                r if r < 0.92 => (GrassTuft, 0.52, 1.25),
                _ => continue,
            };
            let size = (size * (0.75 + s.roll(30 + n) * 0.5)).min(s.high / tall);
            let deep = if matches!(shape, Shrub | ClayPots) { 0.4 } else { 0.14 };
            let at = s.at + side * (s.roll(40 + n) - 0.5) + s.out * (deep + s.roll(50 + n) * 0.5);
            let wide = if shape == ClayPots { 0.7 } else { 0.1 };
            if shape == GrassTuft || taken.iter().all(|(p, r)| p.distance(at) > r + wide) {
                put(out, shape, s, at, Quat::from_rotation_y(s.roll(60 + n) * 6.3), size);
                if shape == ClayPots {
                    taken.push((at, wide));
                }
            }
        }
        // 벽을 타고 늘어진 덩굴. 몇 자리씩 이어져 한 자락이 되고, 높은 벽에서는 위로 갈수록 드물게 되풀이한다.
        if s.high > 3.4 && s.out != Vec3::NEG_Z {
            for n in 0..4 {
                let y = 3.3 + n as f32 * 3.1 + s.roll(70 + n) * 0.9;
                let size = 0.95 + s.roll(80 + n) * 0.65;
                let run = (along * 0.62 / vast + n as f32 * 2.3 + s.at.y + s.out.x).sin();
                if y < s.high && run > 1.0 - (0.5 - n as f32 * 0.14) / vast.powi(3) && s.roll(90 + n) < 0.85 && !hides(s.at, 0.8 * size, s.at.y + y - 2.1 * size, s.at.y + y) {
                    put(out, VineCurtain, s, s.at + Vec3::Y * y + s.out * 0.03, s.turn(), size);
                }
            }
        }
    }

    for s in spots.ground.iter().filter(|_| !shop) {
        // 벽 밑에서 길로 나올수록 성글어지고, 길 한가운데에는 작은 풀밭만 군데군데 남는다.
        let wall = spots.feet.iter().filter(|f| (f.at.y - s.at.y).abs() < 0.1).map(|f| f.at.distance_squared(s.at)).fold(36.0, f32::min).sqrt();
        let patch = (s.at.x * 0.83 + (s.at.z * 0.6).sin() * 1.7).sin() * (s.at.z * 0.94 + s.at.x * 0.31).cos();
        let many = (0.8 * open.sqrt() * (1.0 - wall / 4.0)).max(if patch > 0.86 - 0.36 * open { 0.7 } else { 0.04 * open });
        for n in 0..2 {
            let shape = match s.roll(20 + n) / many {
                r if r < 0.20 => Wildflowers,
                r if r < 1.0 => GrassTuft,
                _ => continue,
            };
            let at = s.at + Vec3::new(s.roll(40 + n) - 0.5, 0.0, s.roll(50 + n) - 0.5) * 0.9;
            put(out, shape, s, at, Quat::from_rotation_y(s.roll(60 + n) * 6.3), 0.6 + s.roll(30 + n) * 0.27);
        }
    }

    for s in &spots.brinks {
        let size = 0.42 + s.roll(2) * 0.14;
        // 단의 끝은 안내판보다 앞에 있어 겹치면 글자를 가린다.
        if s.luck < 0.34 / (vast * vast) && !hides(s.at, 1.0, s.at.y - 3.0, s.at.y + 1.0) {
            put(out, VineCurtain, s, s.at + s.out * 0.02, s.turn(), size);
        }
        if s.roll(3) < 0.55 / vast {
            put(out, if s.roll(4) < 0.25 { Wildflowers } else { GrassTuft }, s, s.at - s.out * 0.18, s.spin(), 0.5 + s.roll(5) * 0.25);
        }
    }

    // 넓은 천장이 덩굴로 다 덮이면 위 단의 길이 보이지 않는다.
    for s in spots.roofs.iter().filter(|s| s.luck < (35.0 / spots.roofs.len() as f32).min(0.14)) {
        put(out, VineCurtain, s, s.at, s.spin(), (s.high / 2.2).min(0.8 + s.roll(2) * 0.4));
    }
}

