use std::collections::{HashMap, HashSet};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use glam::{Mat4, Quat, Vec3};
use sim::castle::Place;

use super::{Bounds, Spot, Spots};
use crate::models::{Rig, hex, instance, random};
use crate::render::{BLOSSOM, GLOW, GRASS, Instance, PLAIN, STONE, TERRAIN, WOOD};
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
    // 가는 풀잎은 멀리서 하늘빛에 바래 허옇게 뜬다.
    let tint = if shape == GrassTuft { Vec3::new(0.70, 0.80, 0.55) } else { Vec3::ONE };
    let color = (tint * Vec3::new(sun + warm, sun, sun - warm)).extend(1.0);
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
    forest(out, place);
    let old = Old::of(out);
    // 안뜰과 상점은 손질한 곳이고, 새 방들은 버려진 곳이다.
    let sets: &[&[Piece]] = match place {
        Place::Shop => &[SHED, HARVEST],
        Place::Hub => &[APIARY, GROVE, SHED, LANTERN, HARVEST],
        Place::Rooms => &[GROVE, RUIN, FALLEN, LANTERN, RUIN],
        _ => &[GROVE, SHED, RUIN, APIARY, HARVEST, FALLEN, LANTERN],
    };
    // 아주 넓은 방에서는 같은 양을 더 넓게 편다. 그대로 두면 방 하나가 삼각형 예산을 넘는다.
    let vast = (spots.feet.len() as f32 / 220.0).max(1.0);
    let mut centers: Vec<Vec3> = vec![];
    // 이미 놓은 것과, 겹쳐도 되는 거리
    let mut taken: Vec<(Vec3, f32)> = vec![];
    for s in spots.feet.iter().filter(|s| s.high > 0.6) {
        // 무리와 무리 사이는 쉬어 간다.
        let rest = if shop { 4.0 } else { (6.5 + s.roll(4) * 3.0) * vast };
        if centers.iter().any(|c| c.distance(s.at) < rest) || [-1.0, 1.0].iter().any(|&along| beside(&spots.feet, s, along).is_none()) {
            continue;
        }
        // 풍차 속처럼 널을 깐 곳에는 나무와 풀이 자라지 않는다.
        let indoor = !shop && old.wooden(s.at + s.out * 1.2);
        let sets = if indoor { &[SHED, HARVEST][..] } else { sets };
        let first = centers.len();
        // 나무의 잎은 양옆으로 2m 가까이 퍼진다. 그 위에 바람개비나 문이 있으면 다른 무리를 세운다.
        let around = |far: i32| (-far..=far).filter_map(|k| beside(&spots.feet, s, k as f32)).map(|f| f.high).fold(f32::INFINITY, f32::min);
        let Some(set) = (0..sets.len()).map(|n| sets[(first + n) % sets.len()]).find(|set| {
            set[0].4 * set[0].3 * BIG <= around(if set[0].0 == OakTree { 2 } else { 1 })
        }) else { continue };
        centers.push(s.at);
        let mirror = if s.roll(5) < 0.5 { -1.0 } else { 1.0 };
        for (n, &(shape, along, far, size, tall)) in set.iter().enumerate() {
            if indoor && !matches!(shape, Barrels | ClayPots | HayCart) {
                continue;
            }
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
        for n in 0..if thick > 0.35 * vast { 3 } else if vast > 2.4 { 1 } else { 2 } {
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
    }

    if !shop {
        ring(out, &spots.stage);
        ground(out, spots, &old);
        trunks(out, &old);
    }
    walls(out, spots, vast);

    for s in &spots.brinks {
        let size = 0.42 + s.roll(2) * 0.14;
        if s.luck < 0.34 / (vast * vast) {
            vine(out, s, s.at + s.out * 0.02, size);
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


/// 지도가 각진 덤불을 얹어 만든 큰 나무를 그려 둔 나무로 바꾼다. 나란히 서면 가장 눈에 거슬리는 것이다.
fn forest(out: &mut Vec<Instance>, place: Place) {
    let size = |i: &Instance| [0, 1, 2].map(|n| i.model.col(n).truncate().length());
    let crown = |i: &Instance, least: f32| i.shape == Bush as u32 && i.material == GRASS && size(i)[0] > least && size(i)[1] > size(i)[0] * 0.9;
    let mut crowns: Vec<Instance> = out.iter().filter(|i| crown(i, 2.3)).copied().collect();
    crowns.sort_by(|a, b| size(b)[0].total_cmp(&size(a)[0]));
    let mut trees: Vec<(Vec3, f32, Instance)> = vec![];
    for i in crowns {
        let (at, wide) = (i.model.w_axis.truncate(), size(&i)[0]);
        // 안뜰의 나무는 뭉치 셋이 한 그루다.
        if trees.iter().all(|t| t.0.distance(at) > t.1 * 0.45) {
            trees.push((at, wide, i));
        }
    }
    out.retain(|i| {
        let at = i.model.w_axis.truncate();
        let trunk = i.shape == Cylinder as u32 && size(i)[0] < 1.0 && size(i)[1] > 1.0;
        !trees.iter().any(|t| crown(i, 1.4) && t.0.distance(at) <= t.1 * 0.45 || trunk && (t.0.x - at.x).abs() < 0.01 && t.0.distance(at) < 9.0)
    });
    for (n, (at, wide, i)) in trees.into_iter().enumerate() {
        // 뭉치의 가운데에서 땅까지는 숲과 안뜰이 다르다. 밑동을 조금 묻어 비탈에서도 뜨지 않는다.
        let foot = at - Vec3::Y * wide * if place == Place::Hub { 1.35 } else { 0.56 };
        let tall = if place == Place::Hub { 1.95 } else { 1.35 } * wide / 4.05;
        let turn = Quat::from_rotation_y(random(n as u32 + 900) * TAU);
        let sun = 0.88 + random(n as u32 + 950) * 0.24;
        let form = if i.color.x > i.color.y { BLOSSOM } else { 0 };
        out.push(Instance { form, ..instance(OakTree, foot, turn, Vec3::splat(tall), Vec3::splat(sun).extend(1.0), PLAIN) });
    }
}

/// 지도가 먼저 놓은 것 가운데 소품이 맞춰야 하는 것.
struct Old {
    /// 널을 깐 바닥과 나무줄기.
    wood: Vec<Bounds>,
    /// 길에 깔린 디딤돌.
    stones: Vec<Vec3>,
}

impl Old {
    fn of(out: &[Instance]) -> Self {
        let size = |i: &Instance| (0..3).map(|n| i.model.col(n).truncate().abs()).sum::<Vec3>();
        let upright = |i: &&Instance| i.model.y_axis.truncate().normalize_or_zero().y > 0.99;
        let wood = out.iter().filter(|i| i.material == WOOD).filter(upright).map(|i| Bounds::of(i.model.w_axis.truncate(), size(i) / 2.0));
        let stones = out.iter().filter(|i| i.material == STONE && i.shape == Cylinder as u32 && size(i).y < 0.12);
        Self { wood: wood.filter(|b| (b.high - b.low).with_y(9.0).min_element() > 0.9).collect(), stones: stones.map(|i| i.model.w_axis.truncate()).collect() }
    }

    fn wooden(&self, p: Vec3) -> bool {
        self.wood.iter().any(|b| b.holds(p, 0.25))
    }
}

/// 바닥의 빛깔. TERRAIN은 모두 같은 풀 그림을 세계 좌표로 입혀, 겹친 판끼리 이음매가 보이지 않는다.
const DRY: u32 = 0x9fae5a;
const EARTH: u32 = 0xa88a58;
const LUSH: u32 = 0x7cb05b;

/// 바닥에 붙는 둥근 판. `rise`는 가장자리의 높이이고, 겹치는 층마다 달라야 깜박이지 않는다. 지도가 단에 덧씌운 잔디(0.02)보다 높다. 옆면이 없도록 아주 납작한 고깔을 쓴다.
fn disc(out: &mut Vec<Instance>, at: Vec3, turn: Quat, [long, wide]: [f32; 2], rise: f32, color: u32) {
    let mut rig = Rig { material: TERRAIN, ..Rig::new(out, at, turn) };
    rig.turned(Cone, Vec3::Y * (rise + 0.004), Quat::IDENTITY, Vec3::new(long, 0.008, wide), hex(color));
}

/// 넓은 풀밭을 나눈다: 발에 닳은 길, 디딤돌, 우거진 풀꽃. 달리는 길 위는 비운다.
fn ground(out: &mut Vec<Instance>, spots: &Spots, old: &Old) {
    let level = |p: Vec3| (p.y * 10.0).round() as i32;
    let cell = |p: Vec3| (level(p), p.x.floor() as i32, p.z.floor() as i32);
    let grass: Vec<&Spot> = spots.ground.iter().filter(|s| !old.wooden(s.at)).collect();
    let free: HashSet<_> = grass.iter().map(|s| cell(s.at)).collect();
    // 둥근 판이 단 밖으로 나가지 않는지
    let fits = |p: Vec3, far: f32| (0..8).all(|n| free.contains(&cell(p + Quat::from_rotation_y(n as f32 * TAU / 8.0) * Vec3::X * far)));
    // 칸마다 그 단의 북쪽 끝과 남쪽 끝, 높이마다 넓이
    let mut rows: HashMap<(i32, i32), [f32; 2]> = HashMap::new();
    let mut whole: HashMap<i32, Bounds> = HashMap::new();
    for s in &grass {
        let row = rows.entry((level(s.at), s.at.x.floor() as i32)).or_insert([s.at.z; 2]);
        *row = [row[0].min(s.at.z), row[1].max(s.at.z)];
        let all = whole.entry(level(s.at)).or_insert(Bounds { low: s.at, high: s.at });
        *all = Bounds { low: all.low.min(s.at), high: all.high.max(s.at) };
    }
    // 가장 가까운 길 위의 점. 네모난 마당은 가운데를 빙 돌고, 긴 단은 굽이치며 따라간다. 지도가 돌을 깐 마당에는 없다.
    let trail = |p: Vec3| {
        let all = whole[&level(p)];
        let size = all.high - all.low;
        let row = |n: i32| rows.get(&(level(p), p.x.floor() as i32 + n)).copied();
        let own = row(0)?;
        // 높이가 같은 이웃 단의 줄은 뺀다.
        let same = |e: &[f32; 2]| (e[0] + e[1] - own[0] - own[1]).abs() < 6.0;
        // 문이나 적 때문에 한 줄이 끊겨도 길이 튀지 않게 앞뒤 몇 줄을 고른다.
        let ends: Vec<[f32; 2]> = (-6..=6).filter_map(row).filter(same).collect();
        let [north, south] = [0, 1].map(|n| ends.iter().map(|e| e[n]).sum::<f32>() / ends.len() as f32);
        // 짧은 단에서는 길이 얼룩으로 보이고, 단의 끝에서는 판이 밖으로 나간다.
        let inside = (-2..=2).all(|n| row(n).is_some_and(|e| same(&e)));
        if ends.len() < 9 || !inside || south - north < 3.0 || old.stones.iter().filter(|s| (s.y - p.y).abs() < 0.3).count() > 20 {
            None
        } else if size.x.min(size.z) > 36.0 && size.x < size.z * 1.3 {
            let middle = all.low.midpoint(all.high);
            let way = (p - middle).normalize_or(Vec3::X);
            Some(middle + way * size.z * (0.29 + 0.02 * (way.x.atan2(way.z) * 5.0).sin()))
        } else {
            let sway = (p.x * 0.17 + p.y).sin() + 0.4 * (p.x * 0.41).sin();
            Some(p.with_z(north.midpoint(south) + sway * ((south - north) * 0.16).min(2.0)))
        }
    };
    let brink = |p: Vec3, far: f32| spots.brinks.iter().any(|b| (b.at.y - p.y).abs() < 0.1 && b.at.distance_squared(p) < far * far);
    // 아주 넓은 방에서는 풀꽃을 드물게 심는다.
    let open = (1150.0 / grass.len() as f32).min(1.0);
    let mut worn = HashSet::new();
    for s in grass {
        let near = trail(s.at);
        let far = near.map_or(f32::INFINITY, |p| p.distance(s.at));
        // 길 위에 동전이나 적이 있어 자리가 비어도, 곁의 자리가 길을 잇는다.
        if let Some(at) = near.filter(|p| far < 1.6 && !brink(*p, 1.25) && worn.insert(cell(*p))) {
            let turn = Quat::from_rotation_y((s.roll(8) - 0.5) * 0.9);
            // 몇 m씩 돌길과 흙길이 번갈아 나온다.
            let paved = (at.x * 0.13 + at.z * 0.09 + at.y).sin() > 0.35;
            // 마른 풀은 넓어서 한 칸씩 걸러도 이어진다.
            if (at.x.floor() + at.z.floor()) as i32 % 2 == 0 && !brink(at, 1.6) {
                disc(out, at, turn, [2.6 + s.roll(9) * 0.8, 1.9 + s.roll(10) * 0.7], 0.026, DRY);
            }
            disc(out, at, turn, [1.6 + s.roll(13) * 0.5, 1.0 + s.roll(14) * 0.5], 0.040, EARTH);
            if paved && s.roll(15) < 0.6 {
                let mut rig = Rig { material: STONE, ..Rig::new(out, at, s.spin()) };
                let size = Vec3::new(0.85 + s.roll(16) * 0.4, 0.06, 0.7 + s.roll(17) * 0.35);
                rig.turned(Cylinder, Vec3::Y * 0.04, Quat::IDENTITY, size, hex(0xe6d6b8));
            }
        }
        // 길섶에 밀려난 자갈
        if (0.8..1.6).contains(&far) && s.roll(18) < 0.04 + 0.12 * open {
            let mut rig = Rig { material: STONE, ..Rig::new(out, s.at, s.spin()) };
            for n in 0..3 {
                let size = 0.12 + s.roll(60 + n) * 0.16;
                rig.turned(Rock, Vec3::new(n as f32 * 0.3 - 0.3, size * 0.15, s.roll(63 + n) * 0.4), Quat::IDENTITY, Vec3::new(size * 1.3, size * 0.7, size), hex(0xd9cbb0));
            }
        }
        let patch = (s.at.x * 0.43 + (s.at.z * 0.5).sin() * 1.3 + s.at.y).sin() * (s.at.z * 0.62 + s.at.x * 0.21).cos();
        let deep = patch - (0.55 - 0.40 * open);
        if far < 1.3 {
            continue;
        }
        if deep > 0.0 && s.roll(21) < 0.12 + 0.18 * open && fits(s.at, 1.5) {
            disc(out, s.at, s.spin(), [2.4 + s.roll(22) * 0.9, 1.9 + s.roll(23) * 0.7], 0.023, LUSH);
        }
        let many = if deep > 0.0 { 0.55 + 0.25 * open } else { 0.16 * open };
        let shape = match s.roll(20) / many {
            r if r < 0.42 => Wildflowers,
            r if r < 1.0 => GrassTuft,
            _ => continue,
        };
        let at = s.at + Vec3::new(s.roll(40) - 0.5, 0.0, s.roll(50) - 0.5) * 0.8;
        put(out, shape, s, at, s.spin(), 0.66 + s.roll(30) * 0.22);
        // 키는 낮게 두고 옆으로만 번지게 한다.
        let wide = 1.15 + s.roll(32) * 0.4;
        out.last_mut().expect("방금 넣었다").model *= Mat4::from_scale(Vec3::new(wide, 1.0, wide));
    }
}

/// 보스 무대의 풀이 발길에 닳은 고리. 위험 표시보다 옅고 붉지 않다.
fn ring(out: &mut Vec<Instance>, stage: &[Spot]) {
    let Some((middle, far)) = super::center(stage) else { return };
    // 같은 넓이의 판을 겹쳐 가장자리를 들쭉날쭉하게 한다.
    for (n, (part, [long, wide], rise, color)) in [(0.72, [3.4, 2.6], 0.024, DRY), (0.30, [2.6, 2.2], 0.030, LUSH), (0.72, [2.2, 1.2], 0.036, EARTH)].into_iter().enumerate() {
        let count = (part * far * 5.0) as u32;
        for i in 0..count {
            let own = |salt: u32| random(i * 13 + n as u32 * 500 + salt);
            let turn = Quat::from_rotation_y(i as f32 * TAU / count as f32);
            // 닳은 흙은 군데군데 끊긴다.
            if n == 2 && own(3) < 0.25 {
                continue;
            }
            disc(out, middle + turn * Vec3::Z * far * (part + (own(1) - 0.5) * 0.12), turn, [long * (0.8 + own(2) * 0.4), wide], rise, color);
        }
    }
}

/// 높은 벽의 덩굴과 옛 흔적. 드문드문 두고, 이어진 덩굴이 사이를 잇는다.
fn walls(out: &mut Vec<Instance>, spots: &Spots, vast: f32) {
    let walls = &spots.walls;
    let mut marks: Vec<Vec3> = vec![];
    for s in walls {
        let rest = (6.5 + s.roll(4) * 4.5) * vast.sqrt();
        let foot = s.at + Vec3::Y * 0.2;
        if s.high < 1.5 || marks.iter().any(|m| m.distance(foot) < rest) {
            continue;
        }
        match s.roll(5) {
            // 문 양옆에 짝을 이루면 문으로 오르는 계단으로 보인다.
            r if r < 0.30 && spots.doors.iter().all(|d| d.distance(foot) > 5.0) => masonry(out, s, foot),
            r if r < 0.44 && s.high > 2.9 => niche(out, s, foot),
            r if r < 0.66 && s.high > 3.2 => rag(out, s, foot + Vec3::Y * 2.9),
            _ => ledge(out, s, foot),
        }
        marks.push(foot);
    }
    for s in walls {
        let along = s.at.dot(s.out.cross(Vec3::Y));
        // 비스듬히 번져 올라간다.
        let run = (along * 0.42 / vast.sqrt() + s.at.y * 0.23 + s.out.x * 2.0).sin() + 0.5 * (along * 0.9 - s.at.y * 0.5).sin();
        let top = (1.9 + s.roll(6) * 1.4).min(s.high);
        if run > 0.55 + 0.18 * vast.sqrt() && marks.iter().all(|m| m.distance(s.at + Vec3::Y * top * 0.5) > 2.2) {
            let size = (0.85 + s.roll(7) * 0.55).min(top / 1.6);
            vine(out, s, s.at + Vec3::Y * top + s.out * 0.03, size);
        }
    }
}

/// 같은 덩굴이라도 폭과 길이가 달라 되풀이로 보이지 않는다.
fn vine(out: &mut Vec<Instance>, s: &Spot, at: Vec3, size: f32) {
    put(out, VineCurtain, s, at, s.turn(), size);
    let last = out.last_mut().expect("방금 넣었다");
    last.model *= Mat4::from_scale(Vec3::new(0.75 + s.roll(24) * 0.6, 0.7 + s.roll(25) * 0.4, 1.0));
}

/// 겉돌이 떨어져 드러난 벽돌. 벽보다 튀어나오면 발판으로 보이므로 거의 묻고, 가장자리로 갈수록 이가 빠진다.
fn masonry(out: &mut Vec<Instance>, s: &Spot, at: Vec3) {
    let mut rig = Rig { material: STONE, ..Rig::new(out, at, s.turn()) };
    let half = Vec3::new(0.6 + s.roll(26) * 0.9, 0.5 + s.roll(27) * 0.6, 1.0);
    let rows = (half.y * 2.0 / 0.25) as u32;
    for row in 0..rows {
        for n in -3..=3 {
            let luck = s.roll(100 + row * 8 + (n + 3) as u32);
            let x = (n as f32 + if row % 2 == 0 { 0.0 } else { 0.5 }) * 0.5;
            let y = 0.12 + row as f32 * 0.25;
            if Vec3::new(x / half.x, y / half.y - 1.0, 0.0).length() > 0.75 + luck * 0.45 {
                continue;
            }
            let tint = [0xb98a6c, 0xa87a62, 0xc49a78, 0x9c7060][(luck * 40.0) as usize % 4];
            rig.turned(Box, Vec3::new(x, y, 0.0), Quat::from_rotation_z((luck - 0.5) * 0.04), Vec3::new(0.47, 0.22, 0.05 + luck * 0.03), hex(tint));
        }
    }
    if s.roll(28) < 0.25 {
        put(out, FernClump, s, at + s.out * 0.08 + Vec3::Y * 0.1, s.turn() * Quat::from_rotation_x(0.9), 0.75);
    }
}

/// 돌로 두른 벽감. 속에는 화분이나 새 둥지, 꺼지지 않은 등이 있다.
fn niche(out: &mut Vec<Instance>, s: &Spot, at: Vec3) {
    let turn = s.turn();
    let flat = Quat::from_rotation_x(FRAC_PI_2);
    let mut rig = Rig::new(out, at, turn);
    rig.turned(Box, Vec3::new(0.0, 0.85, 0.02), Quat::IDENTITY, Vec3::new(1.1, 1.3, 0.05), hex(0x3a3040));
    rig.turned(Cylinder, Vec3::new(0.0, 1.5, 0.02), flat, Vec3::new(1.1, 0.05, 1.1), hex(0x3a3040));
    rig.material = STONE;
    for side in [-1.0, 1.0] {
        for n in 0..3 {
            let wide = if n % 2 == 0 { 0.34 } else { 0.26 };
            rig.turned(Box, Vec3::new(side * 0.68, 0.42 + n as f32 * 0.42, 0.12), Quat::IDENTITY, Vec3::new(wide, 0.40, 0.3), hex([0xe6d6b8, 0xd4bf9c][n % 2]));
        }
    }
    for n in 0..7 {
        let way = Quat::from_rotation_z((n as f32 - 3.0) * PI / 7.0);
        rig.turned(Box, Vec3::new(0.0, 1.5, 0.12) + way * Vec3::Y * 0.7, way, Vec3::new(0.33, 0.32, 0.3 + (n % 2) as f32 * 0.06), hex([0xe6d6b8, 0xd4bf9c][n % 2]));
    }
    rig.turned(Box, Vec3::new(0.0, 0.12, 0.14), Quat::IDENTITY, Vec3::new(1.75, 0.2, 0.36), hex(0xd4bf9c));
    let shelf = at + Vec3::Y * 0.22 + s.out * 0.16;
    match s.roll(27) {
        r if r < 0.4 => put(out, ClayPots, s, shelf, turn, 0.62),
        r if r < 0.7 => put(out, StoneLantern, s, shelf, turn, 0.66),
        _ => {
            let mut rig = Rig::new(out, shelf, turn);
            for (y, wide) in [(0.06, 0.7), (0.15, 0.82), (0.23, 0.78)] {
                rig.turned(Ring, Vec3::Y * y, Quat::from_rotation_y(y * 9.0), Vec3::new(wide, 1.0, wide * 0.6), hex([0x9a7444, 0xb8925a][(y * 20.0) as usize % 2]));
            }
            for x in [-0.12, 0.1] {
                rig.turned(Ball, Vec3::new(x, 0.24, x * 0.4), Quat::IDENTITY, Vec3::new(0.17, 0.23, 0.17), hex(0xcfdcd8));
            }
        }
    }
}

/// 깃대에 남은 바랜 천. `at`은 깃대다. 지도의 새 깃발과 헷갈리지 않게 빛이 없고 끝이 해졌다.
fn rag(out: &mut Vec<Instance>, s: &Spot, at: Vec3) {
    let mut rig = Rig { material: WOOD, ..Rig::new(out, at, s.turn()) };
    rig.turned(Cylinder, Vec3::new(0.0, 0.0, 0.22), Quat::from_rotation_z(FRAC_PI_2 + (s.roll(28) - 0.5) * 0.16), Vec3::new(0.09, 1.9, 0.09), hex(0x8a5a34));
    rig.material = STONE;
    for x in [-0.72, 0.72] {
        rig.turned(Box, Vec3::new(x, 0.0, 0.1), Quat::IDENTITY, Vec3::new(0.16, 0.24, 0.24), hex(0xb9a07e));
    }
    rig.material = PLAIN;
    let cloth = hex([0x9a6460, 0x66788a, 0x8a8456][(s.roll(29) * 2.99) as usize]);
    for n in 0..5 {
        let long = 1.1 + s.roll(110 + n) * 1.2;
        let sway = (s.roll(120 + n) - 0.5) * 0.10;
        rig.turned(Box, Vec3::new(n as f32 * 0.25 - 0.5, -long / 2.0, 0.24 + (n % 2) as f32 * 0.03), Quat::from_rotation_z(sway), Vec3::new(0.26, long, 0.03), cloth * (0.85 + s.roll(130 + n) * 0.25));
    }
}

/// 틈에 뿌리내린 풀과 꽃.
fn ledge(out: &mut Vec<Instance>, s: &Spot, at: Vec3) {
    let side = s.out.cross(Vec3::Y);
    let lean = s.turn() * Quat::from_rotation_x(0.95);
    let mut rig = Rig { material: STONE, ..Rig::new(out, at, s.turn()) };
    for n in 0..5 {
        let size = 0.4 + s.roll(140 + n) * 0.35;
        rig.turned(Rock, Vec3::new(n as f32 * 0.42 - 0.84, 0.15 + s.roll(150 + n) * 0.35, 0.0), Quat::from_rotation_y(n as f32), Vec3::new(size * 1.3, size * 0.8, 0.34), hex([0xcbb691, 0xb9a07e][n as usize % 2]));
    }
    put(out, Shrub, s, at + Vec3::Y * 0.45 + side * 0.2, lean, 0.85);
    put(out, FernClump, s, at + Vec3::Y * 0.4 - side * 0.6, lean, 0.8);
    put(out, Wildflowers, s, at + Vec3::Y * 0.75 - side * 0.15 + s.out * 0.1, lean, 0.8);
}

/// 거대한 나무의 줄기에 붙은 이끼와 옹이, 고사리. 안내판과 종은 줄기에서 더 떨어져 있으므로 이보다 납작하면 가려지지 않는다.
fn trunks(out: &mut Vec<Instance>, old: &Old) {
    let tall: Vec<&Bounds> = old.wood.iter().filter(|b| b.high.y - b.low.y > 12.0).collect();
    let middle = tall.iter().map(|b| b.low.midpoint(b.high)).sum::<Vec3>() / tall.len().max(1) as f32;
    for b in tall {
        let (at, half) = (b.low.midpoint(b.high), (b.high - b.low) / 2.0);
        let way = at - middle;
        let face = if way.x.abs() > way.z.abs() { Vec3::X * way.x.signum() } else { Vec3::Z * way.z.signum() };
        for n in 0..((b.high.y - b.low.y - 6.0) / 3.4) as u32 {
            let spot = (at + face * half.dot(face.abs())).with_y(b.low.y + 1.2 + n as f32 * 3.4);
            let s = Spot { at: spot, out: face, high: 3.0, luck: super::luck(spot) };
            let at = spot + Vec3::Y * s.roll(30) * 2.0;
            match s.roll(31) {
                r if r < 0.09 => knot(out, &s, at),
                r if r < 0.30 => put(out, FernClump, &s, at, s.turn() * Quat::from_rotation_x(0.8), 0.9),
                r if r < 0.42 => vine(out, &s, at + Vec3::Y, 0.9),
                r if r < 0.80 => moss(out, &s, at),
                _ => {}
            }
        }
    }
}

fn moss(out: &mut Vec<Instance>, s: &Spot, at: Vec3) {
    let mut rig = Rig { material: GRASS, ..Rig::new(out, at, s.turn()) };
    for n in 0..4 {
        let size = 0.55 + s.roll(160 + n) * 0.6;
        rig.turned(Bush, Vec3::new((s.roll(170 + n) - 0.5) * 1.1, n as f32 * 0.42 - 0.6, -0.12), Quat::from_rotation_z(n as f32), Vec3::new(size, size * 1.2, 0.3), hex([0x6f9a3c, 0x557f38][n as usize % 2]));
    }
}

/// 빈 옹이.
fn knot(out: &mut Vec<Instance>, s: &Spot, at: Vec3) {
    let flat = Quat::from_rotation_x(FRAC_PI_2);
    let mut rig = Rig { material: WOOD, ..Rig::new(out, at, s.turn()) };
    rig.turned(Ring, Vec3::Z * -0.08, flat, Vec3::new(1.2, 2.2, 1.6), hex(0x865a38));
    rig.turned(Ring, Vec3::ZERO, flat, Vec3::new(0.85, 1.6, 1.15), hex(0xa97a4e));
    rig.material = PLAIN;
    rig.turned(Ball, Vec3::Z * -0.05, Quat::IDENTITY, Vec3::new(0.75, 1.05, 0.16), hex(0x3a2a2c));
    moss(out, s, at - Vec3::Y * 0.9);
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::castle::PLACES;
    use sim::level::Level;

    /// 길과 풀밭의 판이 단 밖으로 나가면 허공에 뜬 발판으로 보인다.
    #[test]
    fn flat_patches_stay_on_their_floor() {
        let mut found = 0;
        for place in PLACES.into_iter().take(2).chain([Place::Rooms]) {
            let level = Level::of(place);
            let mut out = vec![];
            super::super::dress(&mut out, &level, None);
            for i in out.iter().filter(|i| i.material == TERRAIN && i.shape == Cone as u32) {
                found += 1;
                let at = i.model.w_axis.truncate();
                for way in [i.model.x_axis, -i.model.x_axis, i.model.z_axis, -i.model.z_axis] {
                    let rim = at + way.truncate() * 0.46;
                    let under = level.ground_below(rim + Vec3::Y * 0.3).map(|g| g.dist);
                    assert!(under.is_some_and(|d| d < 0.4), "{place:?} {at} {rim} {under:?}");
                }
            }
        }
        assert!(found > 300);
    }
}
