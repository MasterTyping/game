//! 버려진 온실. 벽 밑에 큰 것 하나와 중간 것, 작은 것이 모여 서고 무리 사이는 비운다.

use glam::{Quat, Vec3, Vec4};

use super::{Spot, Spots};
use crate::models::{Rig, hex, instance};
use crate::render::{GLOW, Instance, PLAIN};
use crate::shapes::Shape::{self, *};

/// (모형, 키, 벽에서 가운데까지의 거리)
type Kind = (Shape, f32, f32);

/// 벽에 등을 붙이는 큰 것. 양옆으로 1m 넘게 뻗으므로 벽이 이어진 자리에만 선다.
const WIDE: [Kind; 5] = [(BrokenArch, 2.65, 0.05), (RoseTrellis, 2.3, 0.05), (GiantFern, 1.85, 0.45), (RootTangle, 1.25, 0.05), (GiantFern, 1.85, 0.45)];
const MIDDLE: [Kind; 8] = [
    (PlanterBox, 1.05, 0.38),
    (CrystalSpire, 1.7, 0.5),
    (GlassLantern, 2.1, 0.45),
    (LilyBasin, 1.25, 0.62),
    (CactusPots, 1.3, 0.5),
    (GlassCloche, 1.25, 0.5),
    (WateringCans, 0.7, 0.55),
    (PlanterBox, 1.05, 0.38),
];
const SMALL: [Kind; 4] = [(CrystalCluster, 0.65, 0.5), (GlowCaps, 0.9, 0.45), (GiantFern, 1.85, 0.4), (PetalDrift, 0.12, 0.5)];

/// 무리의 가운데끼리 떨어진 거리
const GROUP: f32 = 6.0;

pub fn dress(out: &mut Vec<Instance>, spots: &Spots) {
    let mut groups: Vec<Spot> = vec![];
    for s in &spots.feet {
        if s.high > 1.4 && groups.iter().all(|g| !same_wall(g, s) || g.at.distance(s.at) > GROUP + s.roll(4) * 1.5) {
            groups.push(*s);
        }
    }
    let mut hung: Vec<Vec3> = vec![];
    // 보스의 무대는 벽 가운데에 거울이 걸려 있어 그 위에만 매단다.
    let low = if spots.ground.is_empty() { 7.6 } else { 3.1 };
    for (n, s) in spots.feet.iter().enumerate() {
        wall(out, &spots.feet, s, low, &mut hung);
        let near = groups.iter().enumerate().filter(|(_, g)| same_wall(g, s)).map(|(k, g)| (k, g.at.distance(s.at))).min_by(|a, b| a.1.total_cmp(&b.1));
        // 차례대로 고르면 같은 것이 나란히 서지 않는다.
        let small = SMALL[(n + (s.roll(5) * 2.0) as usize) % SMALL.len()];
        match near {
            Some((k, far)) if far < 0.1 => {
                let wide = WIDE[(k + (groups[0].luck * 5.0) as usize) % WIDE.len()];
                if wide.1 < s.high && beside(&spots.feet, s, 1.0, 1.5) {
                    stand(out, s, wide, 0.0, 1.45 + s.roll(6) * 0.35);
                    // 아치 밑에는 볼거리를 하나 둔다.
                    if wide.0 as u32 == BrokenArch as u32 {
                        stand(out, s, MIDDLE[[1, 5][k % 2]], 0.0, 1.2);
                    }
                } else {
                    stand(out, s, MIDDLE[(k * 3 + 1) % MIDDLE.len()], 0.0, 1.35);
                }
            }
            Some((k, far)) if far < 3.2 => {
                let side = (groups[k].at - s.at).dot(s.turn() * Vec3::X).signum();
                if far > 1.6 || s.high < 2.0 {
                    stand(out, s, MIDDLE[(k * 3 + n) % MIDDLE.len()], side * 0.12, 1.05 + s.roll(6) * 0.3);
                }
                if far < 1.6 || s.roll(7) < 0.7 {
                    stand(out, s, small, side * (0.45 - s.roll(8) * 0.9), 0.75 + s.roll(9) * 0.45);
                }
            }
            // 무리에서 떨어진 곳과 낮은 단에는 작은 것만 드문드문
            _ if s.roll(10) < 0.50 => stand(out, s, small, s.roll(8) - 0.5, 0.6 + s.roll(9) * 0.5),
            _ => {}
        }
    }
    for s in spots.ground.iter().filter(|s| s.roll(11) < 0.11) {
        put(out, PetalDrift, s.at, s.spin(), 0.8 + s.roll(6) * 0.6, s);
        if s.roll(12) < 0.4 {
            put(out, GiantFern, s.at + s.spin() * Vec3::X * 0.35, s.spin(), s.high / 1.85, s);
        }
    }
    let mut last: Vec<Vec3> = vec![];
    for s in spots.brinks.iter().filter(|s| s.roll(13) < 0.5) {
        let size = 0.5 + s.roll(6) * 0.25;
        if beside(&spots.brinks, s, 1.0, 0.0) && last.iter().all(|p| p.distance(s.at) > 1.7) {
            // 윗면보다 낮게 걸어 발 디딜 끝을 가리지 않는다.
            put(out, VineSwag, s.at + s.out * 0.02 - Vec3::Y * 0.10, s.turn(), size, s);
            last.push(s.at);
        }
    }
    for s in spots.roofs.iter().filter(|s| s.roll(14) < 0.35) {
        if hung.iter().any(|p| p.distance(s.at) < 2.6) {
            continue;
        }
        if s.high > 1.3 {
            put(out, HangingBasket, s.at, s.spin(), (s.high / 1.7).min(0.85 + s.roll(6) * 0.3), s);
        } else {
            put(out, VineSwag, s.at, Quat::from_rotation_y(s.roll(3) - 0.5), (s.high / 1.25).min(0.8), s);
        }
        hung.push(s.at);
    }
}

fn same_wall(a: &Spot, b: &Spot) -> bool {
    a.out.dot(b.out) > 0.9 && (a.at - b.at).dot(a.out).abs() < 0.3 && (a.at.y - b.at.y).abs() < 0.1
}

/// 양옆으로 `far`만큼 떨어진 곳에도 높이가 `high`를 넘는 같은 벽이나 모서리가 이어지는지
fn beside(list: &[Spot], s: &Spot, far: f32, high: f32) -> bool {
    [-far, far].into_iter().all(|x| list.iter().any(|o| same_wall(o, s) && o.high >= high && o.at.distance(s.at + s.turn() * Vec3::X * x) < 0.45))
}

fn put(out: &mut Vec<Instance>, shape: Shape, at: Vec3, rot: Quat, size: f32, s: &Spot) {
    // 뿌리는 넓게 퍼져도 길로 1.2m 넘게 나오지 않는다.
    let deep = if shape as u32 == RootTangle as u32 { 1.1 / size.max(1.1) } else { 1.0 };
    let warm = (s.roll(20) - 0.5) * 0.12;
    let light = 0.94 + s.roll(21) * 0.14;
    out.push(instance(shape, at, rot, Vec3::new(1.0, 1.0, deep) * size, Vec4::new(light + warm, light, light - warm, 1.0), PLAIN));
}

/// 벽 밑에 세운다. `side`는 벽을 따라 옮기는 거리다.
fn stand(out: &mut Vec<Instance>, s: &Spot, (shape, tall, deep): Kind, side: f32, size: f32) {
    let size = size.min(s.high / tall);
    // 낮은 자리에서 너무 작아지면 장난감처럼 보인다.
    if size < 0.3 {
        return;
    }
    let turn = s.turn() * Quat::from_rotation_y(if deep < 0.1 { 0.0 } else { (s.roll(3) - 0.5) * 0.6 });
    let at = s.at + s.out * deep * size.max(0.7) + s.turn() * Vec3::X * side;
    put(out, shape, at, turn, size, s);
    if shape as u32 == GlassLantern as u32 {
        let mut rig = Rig { material: GLOW, ..Rig::new(out, at, turn) };
        rig.turned(Ball, Vec3::new(0.345, 1.375, 0.0) * size, Quat::IDENTITY, Vec3::new(0.325, 0.29, 0.325) * size, hex(0xffd08c));
    }
}

/// 높은 벽에 층층이 덩굴과 바구니를 걸고 수정이 돋게 한다.
fn wall(out: &mut Vec<Instance>, feet: &[Spot], s: &Spot, low: f32, hung: &mut Vec<Vec3>) {
    for k in 0..(s.high / 2.6) as u32 {
        let up = low + k as f32 * 2.8 + s.roll(30 + k) * 1.2;
        let at = s.at + Vec3::Y * up;
        if up + 0.6 > s.high || s.roll(40 + k) > 0.45 || hung.iter().any(|p| p.distance(at) < 3.0) {
            continue;
        }
        let kind = s.roll(50 + k);
        if kind < 0.60 {
            // 벽이 끊기는 곳에서는 덩굴의 한쪽 끝이 허공에 뜬다.
            if !beside(feet, s, 1.0, up + 0.3) {
                continue;
            }
            put(out, VineSwag, at, s.turn(), 1.2 + s.roll(6) * 0.4, s);
        } else if s.out.z > 0.5 && up < 6.5 {
            // 북쪽 벽에는 안내판이 걸린다. 자리에는 바닥에서 먼 안내판이 담기지 않으므로 튀어나온 것은 그 위에만 단다.
            continue;
        } else if kind < 0.85 {
            // 벽에 박은 까치발 끝에 건다.
            let mut rig = Rig::new(out, at, s.turn());
            rig.turned(Box, Vec3::new(0.0, 0.05, 0.36), Quat::IDENTITY, Vec3::new(0.07, 0.07, 0.74), hex(0x5a4452));
            rig.turned(Box, Vec3::new(0.0, -0.17, 0.2), Quat::from_rotation_x(-0.85), Vec3::new(0.05, 0.05, 0.56), hex(0x5a4452));
            rig.turned(Box, Vec3::new(0.0, -0.12, 0.03), Quat::IDENTITY, Vec3::new(0.16, 0.5, 0.06), hex(0xb08a4a));
            put(out, HangingBasket, at + s.out * 0.62, s.spin(), 1.1, s);
        } else {
            put(out, CrystalCluster, at, s.turn() * Quat::from_rotation_x(1.25), 1.1 + s.roll(6) * 0.5, s);
        }
        hung.push(at);
    }
}
