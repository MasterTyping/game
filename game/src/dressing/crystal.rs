//! 버려진 온실. 벽 밑에 큰 것 하나와 중간 것, 작은 것이 모여 서고 무리 사이는 비운다.
//! 넓은 바닥과 높은 벽은 이끼, 뿌리, 장미처럼 큰 덩어리 몇 개로 채운다. 타일이 이미 잘아서 작은 것을 흩으면 어수선하다.

use glam::{Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, PI};

use super::{Spot, Spots, alike};
use crate::models::{Rig, hex, instance};
use crate::render::{GLAZED, GLOW, Instance, PLAIN, RUNNING};
use crate::shapes::Shape::{self, *};

/// (모형, 키, 벽에서 가운데까지의 거리)
type Kind = (Shape, f32, f32);

/// 벽에 등을 붙이는 큰 것. 양옆으로 1m 넘게 뻗으므로 벽이 이어진 자리에만 선다.
const WIDE: [Kind; 5] = [(BrokenArch, 2.65, 0.05), (RoseTrellis, 2.75, 0.05), (GiantFern, 1.9, 0.45), (RootTangle, 1.25, 0.05), (GiantFern, 1.9, 0.45)];
const MIDDLE: [Kind; 14] = [(PlanterBox, 1.05, 0.38), (CrystalSpire, 1.7, 0.5), (GlassLantern, 2.1, 0.45), (LilyBasin, 1.25, 0.62), (CactusPots, 1.3, 0.5), (GlassCloche, 1.25, 0.5), (WateringCans, 0.7, 0.55), (BrokenColumn, 1.85, 0.5), (ClayPots, 0.95, 0.55), (GildedUrn, 2.2, 0.45), (Boulder, 0.85, 0.5), (KnightBust, 2.2, 0.45), (StoneLantern, 2.05, 0.5), (MossyLog, 0.9, 0.5)];
const SMALL: [Kind; 6] = [(CrystalCluster, 0.65, 0.5), (GlowCaps, 0.9, 0.45), (GiantFern, 1.9, 0.4), (ToadstoolRing, 0.55, 0.5), (Shrub, 0.9, 0.4), (FernClump, 0.65, 0.4)];

/// 무리의 가운데끼리 떨어진 거리
const GROUP: f32 = 7.0;
/// 벽 밑의 자리가 이보다 많은 방은 층이 겹친 방이다. 한 화면에 여러 층이 보이므로 그만큼 드문드문 놓는다.
/// 뒤에서도 보는 방은 보이는 벽이 늘어, 이보다 크면 삼각형이 한도를 넘는다.
const CROWD: f32 = 112.0;

pub fn dress(out: &mut Vec<Instance>, spots: &Spots) {
    repaint(out);
    let thin = (spots.feet.len() as f32 / CROWD).max(1.0);
    // 바닥에 그린 물과 무늬. 그 위에는 놓지 않는다.
    let drawn: Vec<(Vec3, Vec3)> = out.iter().filter(|i| i.model.y_axis.length() < 0.12 && i.model.x_axis.length() > 0.9 && i.model.z_axis.length() > 0.9).map(|i| {
        // 기본 도형은 너비가, 부품은 반폭이 1이다.
        let half = if i.shape <= Rock as u32 { 0.5 } else { 1.0 };
        (i.model.w_axis.truncate(), (i.model.x_axis.abs() + i.model.z_axis.abs()).truncate() * half)
    }).collect();
    let bare = |s: &Spot, wide: f32| !drawn.iter().any(|(at, half)| ((s.at - at).abs() - *half).cmplt(Vec3::new(wide, 0.4, wide)).all());
    floor(out, &spots.ground.iter().copied().filter(|s| bare(s, 0.4)).collect::<Vec<_>>(), thin);

    let mut groups: Vec<Spot> = vec![];
    for s in &spots.feet {
        if s.high > 1.0 && groups.iter().all(|g| !same_wall(g, s) || g.at.distance(s.at) > (GROUP + s.roll(4) * 2.0) * thin.sqrt()) {
            groups.push(*s);
        }
    }
    // 차례로 돌려 쓰되 곁에 같은 것이 있으면 건너뛴다. 다 있으면 자리를 비운다.
    let mut turn = 0;
    let mut next = |out: &[Instance], s: &Spot| {
        let n = (1..=MIDDLE.len()).map(|n| (turn + n) % MIDDLE.len()).find(|n| !alike(out, MIDDLE[*n].0, s.at))?;
        turn = n;
        Some(MIDDLE[n])
    };
    for (n, s) in spots.feet.iter().enumerate() {
        let near = groups.iter().enumerate().filter(|(_, g)| same_wall(g, s)).map(|(k, g)| (k, g.at.distance(s.at))).min_by(|a, b| a.1.total_cmp(&b.1));
        let small = (0..SMALL.len()).map(|k| SMALL[(n + (s.roll(5) * 2.0) as usize + k) % SMALL.len()]).find(|k| !alike(out, k.0, s.at)).expect("고사리는 되풀이해도 된다");
        match near {
            Some((k, far)) if far < 0.1 => {
                let wide = (0..WIDE.len()).map(|n| WIDE[(k + (groups[0].luck * 5.0) as usize + n) % WIDE.len()]).find(|w| !alike(out, w.0, s.at)).expect("고사리는 되풀이해도 된다");
                if wide.1 < s.high && beside(&spots.feet, s, 1.0, 1.5) {
                    stand(out, s, wide, 0.0, 1.45 + s.roll(6) * 0.35);
                    // 아치 밑에는 볼거리를 하나 둔다.
                    if wide.0 as u32 == BrokenArch as u32 && let Some(kind) = next(out, s) {
                        stand(out, s, kind, 0.0, 1.2);
                    }
                } else if let Some(kind) = next(out, s) {
                    stand(out, s, kind, 0.0, 1.35);
                }
            }
            Some((k, far)) if far < 2.7 => {
                let side = (groups[k].at - s.at).dot(s.turn() * Vec3::X).signum();
                if (far > 1.6 || s.high < 2.0) && let Some(kind) = next(out, s) {
                    stand(out, s, kind, side * 0.12, 1.05 + s.roll(6) * 0.3);
                }
                if s.roll(7) * thin < 0.6 {
                    stand(out, s, small, side * (0.45 - s.roll(8) * 0.9), 0.75 + s.roll(9) * 0.45);
                }
            }
            // 무리에서 떨어진 곳과 낮은 단에는 작은 것만 드문드문
            _ if s.roll(10) * thin < 0.4 => stand(out, s, small, s.roll(8) - 0.5, 0.6 + s.roll(9) * 0.5),
            _ => {}
        }
    }

    let mut last: Vec<Vec3> = vec![];
    for s in spots.brinks.iter().filter(|s| s.roll(13) * thin.sqrt() < 0.6) {
        if beside(&spots.brinks, s, 1.0, 0.0) && last.iter().all(|p| p.distance(s.at) > 3.0) {
            // 윗면보다 낮게 걸어 발 디딜 끝을 가리지 않는다.
            put(out, VineSwag, s.at + s.out * 0.02 - Vec3::Y * 0.16, s.turn(), Vec3::splat(0.75 + s.roll(6) * 0.5), s);
            last.push(s.at);
        }
    }
    let mut hung: Vec<Vec3> = vec![];
    for s in spots.roofs.iter().filter(|s| s.roll(14) < 0.35) {
        if hung.iter().any(|p| p.distance(s.at) < 4.0 * thin) {
            continue;
        }
        if s.high > 1.3 && !alike(out, HangingBasket, s.at) {
            put(out, HangingBasket, s.at, s.spin(), Vec3::splat((s.high / 1.7).min(0.95 + s.roll(6) * 0.45)), s);
        } else {
            put(out, VineSwag, s.at, Quat::from_rotation_y(s.roll(3) - 0.5), Vec3::splat((s.high / 1.3).min(0.8)), s);
        }
        hung.push(s.at);
    }
    walls(out, &spots.walls, thin);
}

/// 지도가 단색 판으로 놓은 물과 유리창에 결을 준다. 물은 붉은빛이 거의 없는 하늘색이고, 유리는 그보다 옅다.
fn repaint(out: &mut [Instance]) {
    for i in out.iter_mut().filter(|i| i.material == GLOW && i.shape <= Cylinder as u32) {
        let [r, g, b, _] = i.color.to_array();
        let mut size = [0, 1, 2].map(|n| i.model.col(n).truncate().length());
        size.sort_by(f32::total_cmp);
        if size[0] > 0.2 || size[1] < 0.9 {
            continue;
        }
        if r < 0.3 && b > g * 0.8 {
            i.form = RUNNING;
        } else if size[2] > 2.0 {
            i.form = GLAZED;
        }
    }
}

/// 벽에서 떨어진 바닥. 둘레가 모두 비어 있는 곳에만 이끼밭, 뿌리, 바닥에 묻힌 연못을 넓게 깐다. 밟고 지나가는 것이라 낮다.
fn floor(out: &mut Vec<Instance>, ground: &[Spot], thin: f32) {
    // 둘레 1m가 모두 비어 있는지. 모서리, 장치, 동전 곁이면 빠진 자리가 있다.
    let open = |s: &Spot| ground.iter().filter(|o| o.at.distance_squared(s.at) < 2.1).count() == 9;
    let mut laid: Vec<Vec3> = vec![];
    // 차례를 섞어야 줄지어 서지 않는다.
    let mut order: Vec<&Spot> = ground.iter().filter(|s| open(s)).collect();
    order.sort_by(|a, b| a.roll(15).total_cmp(&b.roll(15)));
    for s in order {
        if laid.iter().any(|p| p.distance(s.at) < 5.0 * thin.powf(0.35)) {
            continue;
        }
        let first = laid.len();
        laid.push(s.at);
        let Some(kind) = (0..3).map(|n| (first + n) % 3).find(|n| !alike(out, [PetalDrift, RootTangle, LilyBasin][*n], s.at)) else {
            // 큰 것 사이의 빈 바닥에는 돌 틈의 풀이나 돌조각만 조금 둔다.
            match s.roll(18) {
                r if r < 0.25 => put(out, Rubble, s.at, s.spin(), Vec3::splat(0.9), s),
                r if r < 0.55 => put(out, FernClump, s.at, s.spin(), Vec3::splat(0.6), s),
                _ => {}
            }
            continue;
        };
        if kind == 1 {
            // 타일을 들추고 사방으로 뻗은 뿌리. 벽에서 나오는 모형 둘을 등지게 눕힌다.
            for turn in [0.0, PI] {
                let turn = s.spin() * Quat::from_rotation_y(turn);
                put(out, RootTangle, s.at + turn * Vec3::Z * 0.12, turn, Vec3::new(1.15, 0.26, 1.15), s);
            }
        } else if kind == 2 {
            // 물그릇을 묻어 테두리와 수면만 남긴다. 수면은 모형에서 0.45 높이다.
            // 둥글면 발판처럼 보이므로 길쭉하게 늘이고 이끼로 두른다.
            let size = Vec3::new(2.2, 0.55, 1.4);
            put(out, LilyBasin, s.at - Vec3::Y * 0.41 * size.y, s.spin(), size, s);
            put(out, PetalDrift, s.at - Vec3::Y * 0.02 + s.spin() * Vec3::Z * 0.5, s.spin(), Vec3::new(1.1, 0.8, 1.1), s);
        } else {
            // 둘을 겹쳐 놓으면 자리마다 윤곽이 다르다.
            let first = 0.95 + s.roll(6) * 0.2;
            put(out, PetalDrift, s.at, s.spin(), Vec3::new(if s.roll(16) < 0.5 { first } else { -first }, 1.0, first), s);
            if let Some(o) = ground.iter().find(|o| (1.3..2.3).contains(&o.at.distance(s.at)) && o.roll(17) < 0.4 && open(o)) {
                put(out, PetalDrift, o.at - Vec3::Y * 0.015, o.spin(), Vec3::new(0.8, 0.8, 0.8), o);
            }
        }
    }
    for s in ground.iter().filter(|s| s.roll(12) * thin < 0.03 && laid.iter().all(|p| p.distance(s.at) > 1.8)) {
        put(out, GiantFern, s.at, s.spin(), Vec3::splat(s.high / 1.9), s);
    }
}

/// 벽에 거는 것: (모형, 반폭, 자리에서 위로 차지하는 높이). 모두 키우기 전의 크기다.
type Hung = (Shape, f32, f32);
const LARGE: [Hung; 2] = [(RoseTrellis, 1.2, 2.75), (VineSwag, 1.15, 1.35)];
/// 창과 창 사이에도 들어가는 좁은 것
const NARROW: [Hung; 5] = [(RoseTrellis, 0.72, 2.75), (GiantFern, 0.65, 1.6), (VineSwag, 1.15, 1.35), (RoseTrellis, 0.72, 2.75), (CrystalCluster, 0.55, 0.9)];

/// 높은 벽. 큰 것을 먼저 걸고 남은 틈에 좁은 것을 건다.
fn walls(out: &mut Vec<Instance>, walls: &[Spot], thin: f32) {
    let mut taken: Vec<(Vec3, Vec3)> = vec![];
    let mut order: Vec<&Spot> = walls.iter().collect();
    order.sort_by(|a, b| a.roll(30).total_cmp(&b.roll(30)));
    for large in [true, false] {
        for (n, s) in order.iter().enumerate() {
            let (shape, half, tall) = if large { LARGE[n % 2] } else { NARROW[n % 5] };
            let [least, most] = if large { [1.5, 2.8] } else { [0.95, 1.3] };
            let size = (s.high / tall).min(most - s.roll(31) * 0.3 * most);
            let gap = if large { 2.4 } else { 1.1 } * thin.powf(1.5);
            let (half, tall) = (half * size, tall * size);
            let middle = s.at + Vec3::Y * tall / 2.0;
            let body = (s.turn() * Vec3::X * half).abs() + Vec3::new(0.5, tall / 2.0, 0.5);
            if size < least || taken.iter().any(|(at, o)| ((middle - at).abs() - *o - body).cmplt(Vec3::splat(gap)).all()) || !fits(walls, s, half, tall) || alike(out, shape, s.at) {
                continue;
            }
            taken.push((middle, body));
            // 벽을 바닥으로 여기고 눕힌다. 모형의 위가 벽에서 나오는 쪽이 된다.
            let lying = s.turn() * Quat::from_rotation_x(FRAC_PI_2);
            let mirror = if s.roll(32) < 0.5 { 1.0 } else { -1.0 };
            if shape as u32 == RoseTrellis as u32 {
                // 화분을 받치는 까치발
                let mut rig = Rig::new(out, s.at, s.turn());
                for x in [-0.22, 0.22] {
                    crate::crystal::piece(&mut rig, Bracket, Vec3::X * x * half, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
                }
            }
            match shape {
                VineSwag => put(out, shape, s.at + Vec3::Y * tall, s.turn(), Vec3::new(mirror * size, size, 1.0), s),
                GiantFern => put(out, shape, s.at + Vec3::Y * 0.9 * size, s.turn() * Quat::from_rotation_x(0.9), Vec3::splat(size * 0.8), s),
                CrystalCluster => put(out, shape, s.at + Vec3::Y * 0.45 * size, lying, Vec3::splat(size), s),
                _ => put(out, shape, s.at, s.turn(), Vec3::new(mirror * half / 1.2, size, 1.2), s),
            }
        }
    }
}

/// 벽의 양옆 `half`까지 `tall` 높이가 비어 있는지. 벽의 자리는 2m 간격이다.
fn fits(walls: &[Spot], s: &Spot, half: f32, tall: f32) -> bool {
    let side = s.turn() * Vec3::X;
    let steps = ((half - 0.9) / 2.0).ceil() as i32;
    (-steps..=steps).filter(|k| *k != 0).all(|k| {
        let at = s.at + side * k as f32 * 2.0;
        walls.iter().any(|o| o.out.dot(s.out) > 0.9 && (o.at - at).with_y(0.0).length() < 0.3 && o.at.y < at.y + 0.1 && o.at.y + o.high > at.y + tall)
    })
}

fn same_wall(a: &Spot, b: &Spot) -> bool {
    a.out.dot(b.out) > 0.9 && (a.at - b.at).dot(a.out).abs() < 0.3 && (a.at.y - b.at.y).abs() < 0.1
}

/// 양옆으로 `far`만큼 떨어진 곳에도 높이가 `high`를 넘는 같은 벽이나 모서리가 이어지는지
fn beside(list: &[Spot], s: &Spot, far: f32, high: f32) -> bool {
    [-far, far].into_iter().all(|x| list.iter().any(|o| same_wall(o, s) && o.high >= high && o.at.distance(s.at + s.turn() * Vec3::X * x) < 0.45))
}

fn put(out: &mut Vec<Instance>, shape: Shape, at: Vec3, rot: Quat, size: Vec3, s: &Spot) {
    let warm = (s.roll(20) - 0.5) * 0.12;
    let light = 0.94 + s.roll(21) * 0.14;
    let color = Vec3::new(light + warm, light, light - warm);
    // 바닥의 이끼밭과 연못은 밟고 지나가는 것이라 과일보다 어둡게 가라앉힌다.
    let calm = match shape {
        PetalDrift => Vec3::new(0.62, 0.55, 0.58),
        LilyBasin => Vec3::splat(0.75),
        _ => Vec3::ONE,
    };
    out.push(instance(shape, at, rot, size, (color * calm).extend(1.0), PLAIN));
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
    // 뿌리는 넓게 퍼져도 길로 1.2m 넘게 나오지 않는다.
    let long = if shape as u32 == RootTangle as u32 { size.min(1.1) } else { size };
    put(out, shape, at, turn, Vec3::new(size, size, long), s);
    if shape as u32 == GlassLantern as u32 {
        let mut rig = Rig { material: GLOW, ..Rig::new(out, at, turn) };
        rig.turned(Ball, Vec3::new(0.345, 1.375, 0.0) * size, Quat::IDENTITY, Vec3::new(0.325, 0.29, 0.325) * size, hex(0xffd08c));
    }
}
