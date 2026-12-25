use std::f32::consts::{FRAC_PI_2, TAU};

use glam::{Mat4, Quat, Vec3};
use sim::castle::Place;

use super::{Bounds, Spot, Spots, alike};
use crate::models::{Rig, hex, instance, random};
use crate::render::{BLOSSOM, GLOW, GRASS, Instance, PLAIN, STONE, WOOD};
use crate::shapes::Shape::{self, *};

/// 무리의 크기. 카메라가 멀어 실제 크기대로 두면 벽 밑의 가는 줄로만 보인다.
const BIG: f32 = 1.2;

/// 함께 놓는 소품 하나: 모형, 벽을 따라 떨어진 거리, 벽에서 나온 거리, 크기, 모형의 높이.
type Piece = (Shape, f32, f32, f32, f32);

const RUIN: &[Piece] = &[
    (BrokenColumn, 0.0, 0.5, 1.15, 1.85),
    (StoneLantern, 1.75, 0.5, 1.0, 2.05),
    (Boulder, -1.75, 0.55, 0.9, 0.85),
    (Shrub, 0.95, 0.35, 0.95, 0.9),
    (FernClump, -0.95, 0.8, 0.9, 0.65),
    (FernClump, 2.5, 0.55, 1.1, 0.65),
    (Candles, 1.15, 0.9, 1.0, 0.37),
    (Shrub, -2.7, 0.45, 1.1, 0.9),
    (BrokenColumn, -3.9, 0.5, 0.8, 1.85),
];
const SHED: &[Piece] = &[
    (Barrels, 0.0, 0.5, 1.1, 1.8),
    (ClayPots, 1.65, 0.6, 1.05, 0.95),
    (IronFence, -1.75, 0.25, 1.1, 1.2),
    (Shrub, 2.75, 0.45, 1.0, 0.9),
    (FernClump, 0.85, 0.35, 0.9, 0.65),
];
const FALLEN: &[Piece] = &[
    (MossyLog, 0.0, 0.5, 1.1, 0.9),
    (FernClump, -1.35, 0.5, 1.15, 0.65),
    (Boulder, 2.4, 0.5, 0.65, 0.85),
    (FernClump, 0.6, 0.35, 1.1, 0.65),
];
const STATUE: &[Piece] = &[
    (KnightBust, 0.0, 0.5, 1.0, 2.2),
    (Shrub, 1.1, 0.45, 1.0, 0.9),
    (Rubble, -0.9, 0.7, 0.9, 0.2),
    (FernClump, -1.3, 0.45, 1.0, 0.65),
    (Candles, 0.7, 0.9, 1.0, 0.37),
];
const ARCH: &[Piece] = &[
    (BrokenArch, 0.0, 0.1, 1.0, 2.65),
    (FernClump, 0.5, 0.6, 1.0, 0.65),
    (Shrub, -1.9, 0.45, 1.1, 0.9),
    (Rubble, 1.6, 0.8, 1.0, 0.2),
    (Candles, -0.8, 0.8, 1.0, 0.37),
];
const PILLAR: &[Piece] = &[
    (CrackedPillar, 0.0, 0.55, 0.9, 3.13),
    (Rubble, 0.9, 0.7, 1.1, 0.2),
    (Shrub, -1.2, 0.45, 1.0, 0.9),
    (FernClump, 1.5, 0.5, 1.1, 0.65),
];
const PLANTER: &[Piece] = &[
    (PlanterBox, 0.0, 0.4, 1.05, 1.05),
    (Shrub, -1.6, 0.45, 0.9, 0.9),
    (IronFence, 2.4, 0.25, 1.0, 1.2),
];
const LANTERN: &[Piece] = &[
    (StoneLantern, 0.0, 0.5, 1.1, 2.05),
    (Shrub, 0.95, 0.45, 0.95, 0.9),
    (Boulder, -1.15, 0.5, 0.6, 0.85),
    (FernClump, 0.45, 0.85, 0.7, 0.65),
];

// 큰 홀의 무리. 높이는 GLB에서 잰 것이다.
const GUARD: &[Piece] = &[(HoodedStatue, 0.0, 0.55, 1.05, 2.53), (Rubble, 1.1, 0.7, 0.8, 0.2)];
const SHRINE: &[Piece] = &[(KnightBust, 0.0, 0.5, 1.0, 2.2), (Candles, 0.8, 0.5, 1.0, 0.37), (Candles, -0.75, 0.6, 0.8, 0.37), (Rubble, -1.3, 0.7, 0.9, 0.2)];
const ARCHIVE: &[Piece] = &[(Bookcase, 0.0, 0.05, 0.85, 4.07), (BookStacks, 1.9, 0.5, 0.9, 1.3), (Candles, -1.6, 0.5, 1.0, 0.37)];
const STORE: &[Piece] = &[(Barrels, 0.0, 0.5, 1.0, 1.8), (Sacks, 1.7, 0.6, 0.9, 1.4), (CrateStack, -1.9, 0.05, 0.9, 1.74)];
const WRECK: &[Piece] = &[(FallenChandelier, 0.0, 0.95, 0.9, 0.84), (CrackedPillar, 1.8, 0.55, 0.85, 3.13), (Rubble, -1.2, 0.7, 1.0, 0.2)];

fn put(out: &mut Vec<Instance>, shape: Shape, s: &Spot, at: Vec3, turn: Quat, size: f32) {
    // Rubble 모형에는 붉은 벽돌이 섞여 있어 바닥과 같은 돌로 깨진 조각을 놓는다.
    if shape == Rubble {
        let mut rig = Rig { material: STONE, ..Rig::new(out, at, turn) };
        for n in 0..6 {
            let far = Quat::from_rotation_y(n as f32 * 1.1) * Vec3::X * (0.15 + s.roll(70 + n) * 0.45) * size;
            let chip = (0.12 + s.roll(80 + n) * 0.2) * size;
            rig.turned(Crag, far + Vec3::Y * chip * 0.15, Quat::from_rotation_y(n as f32), Vec3::new(chip * 1.3, chip * 0.9, chip), Vec3::splat(0.75));
        }
        return;
    }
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
    // 가게는 `garden::shop`이 손으로 다 놓는다.
    if place == Place::Shop {
        return;
    }
    forest(out);
    let old = Old::of(out);
    let sets: &[&[Piece]] = match place {
        Place::Hub => &[GUARD, SHRINE, STORE, GUARD, ARCHIVE, WRECK],
        Place::Rooms => &[RUIN, STATUE, FALLEN, ARCH, LANTERN, PLANTER, PILLAR],
        _ => &[SHED, RUIN, STATUE, FALLEN, ARCH, LANTERN, PLANTER, PILLAR],
    };
    // 아주 넓은 방에서는 같은 양을 더 넓게 편다. 그대로 두면 방 하나가 삼각형 예산을 넘는다.
    let vast = (spots.feet.len() as f32 / 185.0).max(1.0);
    let mut centers: Vec<Vec3> = vec![];
    // 이미 놓은 것과, 겹쳐도 되는 거리
    let mut taken: Vec<(Vec3, f32)> = vec![];
    for s in spots.feet.iter().filter(|s| s.high > 0.6) {
        // 무리와 무리 사이는 쉬어 간다.
        let rest = (6.5 + s.roll(4) * 3.0) * vast;
        if centers.iter().any(|c| c.distance(s.at) < rest) || [-1.0, 1.0].iter().any(|&along| beside(&spots.feet, s, along).is_none()) {
            continue;
        }
        // 풍차 속처럼 널을 깐 곳에는 나무와 풀이 자라지 않는다.
        let indoor = old.wooden(s.at + s.out * 1.2);
        let sets = if indoor { &[SHED][..] } else { sets };
        let first = centers.len();
        // 양옆 위에 바람개비나 문이 있으면 더 낮은 무리를 세운다.
        let around = (-1..=1).filter_map(|k| beside(&spots.feet, s, k as f32)).map(|f| f.high).fold(f32::INFINITY, f32::min);
        let Some(set) = (0..sets.len()).map(|n| sets[(first + n) % sets.len()]).find(|set| {
            set[0].4 * set[0].3 * BIG <= around && !alike(out, set[0].0, s.at)
        }) else { continue };
        centers.push(s.at);
        let mirror = if s.roll(5) < 0.5 { -1.0 } else { 1.0 };
        for (n, &(shape, along, far, size, tall)) in set.iter().enumerate() {
            if indoor && !matches!(shape, Barrels | ClayPots) || alike(out, shape, s.at + s.out.cross(Vec3::Y) * along * mirror * BIG) {
                continue;
            }
            let along = along * mirror * BIG;
            let Some(foot) = beside(&spots.feet, s, along) else { continue };
            let size = size * BIG * if n == 0 { 1.0 } else { 0.9 + foot.roll(6) * 0.2 };
            let at = s.at + s.out.cross(Vec3::Y) * along + s.out * far * (0.5 + BIG / 2.0);
            let wide = match shape {
                HoodedStatue | Bookcase | FallenChandelier | CrateStack | Sacks | MossyLog | BrokenColumn | Barrels | IronFence | Boulder | ClayPots | KnightBust | BrokenArch | CrackedPillar | PlanterBox => 0.75,
                _ => 0.35,
            } * size;
            if tall * size > foot.high || taken.iter().any(|(p, r)| p.distance(at) < r + wide) {
                continue;
            }
            // 바르게 선 것은 벽을 등지고, 풀과 돌은 아무 쪽이나 본다.
            let turn = match shape {
                Shrub | FernClump => foot.spin(),
                Bookcase => s.turn(),
                IronFence | HoodedStatue | CrateStack | BrokenArch | PlanterBox => s.turn() * Quat::from_rotation_y((foot.roll(7) - 0.5) * 0.12),
                _ => s.turn() * Quat::from_rotation_y((foot.roll(7) - 0.5) * 0.7),
            };
            if shape == Candles {
                super::heart::candles(out, at, foot);
            } else {
                put(out, shape, foot, at, turn, size);
            }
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
            let (shape, tall, size) = match s.roll(20 + n) {
                r if r < 0.15 * lush => (Shrub, 0.9, 1.1),
                r if r < 0.36 * lush => (FernClump, 0.65, 1.0),
                r if r < 0.36 * lush + 0.14 => (GrassTuft, 0.52, 1.25),
                _ => continue,
            };
            // 큰 홀의 벽 밑에는 마른 풀만 드문드문 돋는다.
            if place == Place::Hub && shape != GrassTuft {
                continue;
            }
            let size = (size * (0.75 + s.roll(30 + n) * 0.5)).min(s.high / tall);
            let deep = if shape == Shrub { 0.4 } else { 0.14 };
            let at = s.at + side * (s.roll(40 + n) - 0.5) + s.out * (deep + s.roll(50 + n) * 0.5);
            if shape == GrassTuft || taken.iter().all(|(p, r)| p.distance(at) > r + 0.1) {
                put(out, shape, s, at, Quat::from_rotation_y(s.roll(60 + n) * 6.3), size);
            }
        }
    }

    ground(out, spots, &old, place);
    edges(out, spots, &old);
    trunks(out, &old);
    walls(out, spots, vast, place);

    // 단의 끝이 아주 길면 덩굴을 줄인다. 큰 홀의 단은 끝이 또렷하게 비워 둔다.
    let long = (350.0 / spots.brinks.len() as f32).min(1.0).powi(2);
    for s in spots.brinks.iter().filter(|_| place != Place::Hub) {
        if s.luck < 0.34 * long / (vast * vast) {
            vine(out, s, s.at + s.out * 0.02, 0.42 + s.roll(2) * 0.14);
        }
        if s.roll(3) < 0.2 / vast {
            put(out, GrassTuft, s, s.at - s.out * 0.18, s.spin(), 0.5 + s.roll(5) * 0.25);
        }
    }

    // 넓은 천장이 덩굴로 다 덮이면 위 단의 길이 보이지 않는다.
    for s in spots.roofs.iter().filter(|s| s.luck < (35.0 / spots.roofs.len() as f32).min(0.14)) {
        put(out, VineCurtain, s, s.at, s.spin(), (s.high / 2.2).min(0.8 + s.roll(2) * 0.4));
    }
}


/// 지도가 각진 덤불을 얹어 만든 큰 나무를 그려 둔 나무로 바꾼다. 나란히 서면 가장 눈에 거슬리는 것이다.
fn forest(out: &mut Vec<Instance>) {
    let size = |i: &Instance| [0, 1, 2].map(|n| i.model.col(n).truncate().length());
    let crown = |i: &Instance, least: f32| i.shape == Bush as u32 && i.material == GRASS && size(i)[0] > least && size(i)[1] > size(i)[0] * 0.9;
    let mut crowns: Vec<Instance> = out.iter().filter(|i| crown(i, 2.3)).copied().collect();
    crowns.sort_by(|a, b| size(b)[0].total_cmp(&size(a)[0]));
    let mut trees: Vec<(Vec3, f32, Instance)> = vec![];
    for i in crowns {
        let (at, wide) = (i.model.w_axis.truncate(), size(&i)[0]);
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
        // 밑동을 조금 묻어 비탈에서도 뜨지 않는다.
        let foot = at - Vec3::Y * wide * 0.56;
        let tall = 1.35 * wide / 4.05;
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
}

impl Old {
    fn of(out: &[Instance]) -> Self {
        let size = |i: &Instance| (0..3).map(|n| i.model.col(n).truncate().abs()).sum::<Vec3>();
        let upright = |i: &&Instance| i.model.y_axis.truncate().normalize_or_zero().y > 0.99;
        let wood = out.iter().filter(|i| i.material == WOOD).filter(upright).map(|i| Bounds::of(i.model.w_axis.truncate(), size(i) / 2.0));
        Self { wood: wood.filter(|b| (b.high - b.low).with_y(9.0).min_element() > 0.9).collect() }
    }

    fn wooden(&self, p: Vec3) -> bool {
        self.wood.iter().any(|b| b.holds(p, 0.25))
    }
}

/// 판석 틈에 성기게 돋은 풀과 흩어진 돌조각.
fn ground(out: &mut Vec<Instance>, spots: &Spots, old: &Old, place: Place) {
    let stone: Vec<&Spot> = spots.ground.iter().filter(|s| !old.wooden(s.at)).collect();
    // 아주 넓은 방에서는 더 드물게 둔다.
    let many = 0.05 * (1150.0 / stone.len() as f32).min(1.0);
    for s in stone {
        let shape = match s.roll(20) / many {
            r if r < 1.0 && place != Place::Hub => GrassTuft,
            r if (1.0..1.33).contains(&r) => Rubble,
            _ => continue,
        };
        let at = s.at + Vec3::new(s.roll(40) - 0.5, 0.0, s.roll(50) - 0.5) * 0.8;
        put(out, shape, s, at, s.spin(), 0.66 + s.roll(30) * 0.22);
    }
}

/// 단의 옆면에 갓돌을 드문드문 드러낸다. 디딜 끝이 그대로 보이게 윗면에는 얹지 않는다.
fn edges(out: &mut Vec<Instance>, spots: &Spots, old: &Old) {
    let mut fray = |at: Vec3, way: Vec3| {
        let luck = super::luck(at);
        let turn = Quat::from_rotation_y(way.x.atan2(way.z));
        if luck >= 0.5 {
            return;
        }
        let size = Vec3::new(if (luck * 100.0).fract() < 0.5 { -1.0 } else { 1.0 }, 0.8 + (luck * 37.0).fract() * 0.5, 1.0);
        crate::crystal::piece(&mut Rig::new(out, at + way * 0.01, turn), Coping, Vec3::ZERO, Quat::IDENTITY, size, Vec3::splat(0.85 + (luck * 61.0).fract() * 0.25) * 0.6);
    };
    for &(middle, way, long, top) in &spots.rails {
        let side = way.cross(Vec3::Y);
        (0..(long / 2.0) as u32).for_each(|n| fray((middle + side * (n as f32 * 2.0 + 1.0 - long / 2.0)).with_y(top), way));
    }
    // 단의 끝은 1m마다 자리가 있고 갓돌은 2m다.
    for s in spots.brinks.iter().filter(|s| s.at.dot(s.out.cross(Vec3::Y)).floor() as i32 % 2 == 0 && !old.wooden(s.at - s.out * 0.3)) {
        if [-1.0, 1.0].iter().all(|k| spots.brinks.iter().any(|o| o.out == s.out && o.at.distance_squared(s.at + s.out.cross(Vec3::Y) * *k) < 0.1)) {
            fray(s.at, s.out);
        }
    }
}

/// 높은 벽의 덩굴과 옛 흔적. 드문드문 두고, 이어진 덩굴이 사이를 잇는다.
fn walls(out: &mut Vec<Instance>, spots: &Spots, vast: f32, place: Place) {
    let walls = &spots.walls;
    let mut marks: Vec<Vec3> = vec![];
    for s in walls {
        let rest = (6.5 + s.roll(4) * 4.5) * vast.sqrt();
        let foot = s.at + Vec3::Y * 0.2;
        if s.high < 1.5 || marks.iter().any(|m| m.distance(foot) < rest) {
            continue;
        }
        match s.roll(5) {
            // 벽감이 단의 끝까지 닿으면 디딜 턱으로 보인다.
            r if place == Place::Hub && (r < 0.30 || s.high < 3.6) => continue,
            // 벽돌 틈에 뿌리내린 고사리
            r if r < 0.30 && spots.doors.iter().all(|d| d.distance(foot) > 5.0) => put(out, FernClump, s, foot + s.out * 0.08 + Vec3::Y * 0.1, s.turn() * Quat::from_rotation_x(0.9), 0.75),
            r if r < 0.44 && s.high > 2.9 => niche(out, s, foot),
            r if r < 0.66 && s.high > 3.7 => rag(out, s, foot + Vec3::Y * 2.9),
            _ if place == Place::Hub => niche(out, s, foot),
            _ => ledge(out, s, foot),
        }
        marks.push(foot);
    }
    if place == Place::Hub {
        return;
    }
    for s in walls {
        let along = s.at.dot(s.out.cross(Vec3::Y));
        // 비스듬히 번져 올라간다.
        let run = (along * 0.42 / vast.sqrt() + s.at.y * 0.23 + s.out.x * 2.0).sin() + 0.5 * (along * 0.9 - s.at.y * 0.5).sin();
        let top = (1.9 + s.roll(6) * 1.4).min(s.high);
        if run > 0.73 + 0.8 * (vast.sqrt() - 1.0) && marks.iter().all(|m| m.distance(s.at + Vec3::Y * top * 0.5) > 2.2) {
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

/// 돌로 두른 벽감. 속에는 화분이나 꺼지지 않은 등이 있다.
fn niche(out: &mut Vec<Instance>, s: &Spot, at: Vec3) {
    let turn = s.turn();
    Rig { material: STONE, ..Rig::new(out, at, turn) }.turned(Alcove, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    let shelf = at + Vec3::Y * 0.22 + s.out * 0.16;
    let pair = if s.roll(27) < 0.5 { [ClayPots, StoneLantern] } else { [StoneLantern, ClayPots] };
    if let Some(shape) = pair.into_iter().find(|&p| !alike(out, p, shelf)) {
        put(out, shape, s, shelf, turn, 0.6);
    }
}

/// 벽에 남은 바랜 천. `at`은 깃대다. 지도의 새 깃발과 헷갈리지 않게 빛이 없고 잿빛이다.
fn rag(out: &mut Vec<Instance>, s: &Spot, at: Vec3) {
    let cloth = hex([0x9a6460, 0x66788a, 0x8a8456][(s.roll(29) * 2.99) as usize]);
    super::gothic::banner(out, at, s.turn(), 1.35 + s.roll(110) * 0.35, cloth * 0.8);
}

/// 틈에 뿌리내린 풀.
fn ledge(out: &mut Vec<Instance>, s: &Spot, at: Vec3) {
    let side = s.out.cross(Vec3::Y);
    let lean = s.turn() * Quat::from_rotation_x(0.95);
    let mut rig = Rig { material: STONE, ..Rig::new(out, at, s.turn()) };
    for n in 0..5 {
        let size = 0.4 + s.roll(140 + n) * 0.35;
        rig.turned(Crag, Vec3::new(n as f32 * 0.42 - 0.84, 0.15 + s.roll(150 + n) * 0.35, 0.0), Quat::from_rotation_y(n as f32), Vec3::new(size * 1.3, size * 0.8, 0.40), Vec3::ONE);
    }
    put(out, Shrub, s, at + Vec3::Y * 0.45 + side * 0.2, lean, 0.85);
    put(out, FernClump, s, at + Vec3::Y * 0.4 - side * 0.6, lean, 0.8);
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
    use crate::render::TERRAIN;
    use sim::level::Level;

    /// 성 안이라 흙과 잔디, 나무와 건초 수레와 벌통을 들이지 않는다.
    #[test]
    fn nothing_from_the_field_comes_indoors() {
        for place in [Place::Hub, Place::Garden, Place::Rooms] {
            let mut out = vec![];
            super::super::dress(&mut out, &Level::of(place), None);
            let field = [OakTree, HayCart, BeeHive, ToadstoolRing, Wildflowers, TurfFringe].map(|s| s as u32);
            assert!(out.iter().all(|i| i.material != TERRAIN && !field.contains(&i.shape)), "{place:?}");
            assert!(out.iter().any(|i| i.shape == Candles as u32), "{place:?}");
            assert!(place != Place::Hub || out.iter().all(|i| ![Shrub as u32, FernClump as u32].contains(&i.shape)), "큰 홀에 덤불이 있다");
        }
    }
}
