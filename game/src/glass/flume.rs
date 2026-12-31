//! 방2 "빗물 물길"의 모습. 자리와 규칙은 `sim::glass::flume`, 모형은 `assets/scans/gla_flume.py`가 정한다.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use glam::{Mat3, Quat, Vec3};
use sim::World;
use sim::glass::flume::{ARMS, BANK, BARGE, BASIN, CURTAIN, EBB, END, FALL, GAPS, GLASS, HALF, POOL, RAIL, RINGS, ROOM, SURGE, TALL, TOWER, WALK, WEDGES, WEIR, Works, afloat, along, brink, cue, curtain, gangway, leaf, left, long, rails, shore_at, sluice, tower};
#[cfg(test)]
use sim::glass::{flume::gap, polar};
use sim::glass::{AXIS, turn};
use sim::level::Switch;

use super::{bay, beam, boards, facing, pillar, rail, stream};
use crate::hall::{Lamp, Mood};
use crate::models::{hex, instance, random};
use crate::render::{GLOW, Instance, RUNNING};
use crate::roof::{gutter, put};
use crate::shapes::Shape::{self, *};
use crate::sound::{BELL, IRON, Note, TAIKO, WIND, WOOD};
use crate::worn::fire;
use crate::{devices, fx};

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[
    (FluTrough, "FluTrough"),
    (FluTroughB, "FluTroughB"),
    (FluTrestle, "FluTrestle"),
    (FluTie, "FluTie"),
    (FluStop, "FluStop"),
    (FluGuide, "FluGuide"),
    (FluLatch, "FluLatch"),
    (FluHook, "FluHook"),
    (FluWedge, "FluWedge"),
    (FluPaddle, "FluPaddle"),
    (FluStake, "FluStake"),
    (FluLeafA, "FluLeafA"),
    (FluLeafB, "FluLeafB"),
    (FluHull, "FluHull"),
    (FluBow, "FluBow"),
    (FluGate, "FluGate"),
    (FluWall, "FluWall"),
    (FluWallB, "FluWallB"),
    (FluJamb, "FluJamb"),
    (FluCistern, "FluCistern"),
    (FluRim, "FluRim"),
];

/// 물길이 딛고 선 땅.
const GROUND: f32 = -8.0;
/// 물막이가 물속으로 떨어지는 깊이.
const SUNK: f32 = 1.85;
/// 사슬을 건 말뚝이 선 자리(왼손으로)와 도르래의 높이.
const STAKE: [f32; 2] = [2.65, 1.50];

/// 물길의 `far`에 놓는 모형의 자리와 돌림. x가 왼손이고 z가 흐르는 쪽이다.
fn frame(far: f32) -> (Vec3, Quat) {
    let (at, way) = along(far);
    (at, facing(way))
}

/// 물길과 함께 기운 돌림.
fn tilted(far: f32) -> (Vec3, Quat) {
    let (at, way) = along(far);
    let side = Vec3::Y.cross(way).normalize();
    (at, Quat::from_mat3(&Mat3::from_cols(side, way.cross(side), way)))
}

/// 널로 짠 물길의 조각들. 굽이마다 20도씩이다: 가운데의 `far`, 오른쪽으로 굽었는지, 쏟아지는 데인지.
fn troughs() -> impl Iterator<Item = (f32, bool, bool)> {
    let [calm, end] = long();
    let (step, steep) = (calm / 21.0, (end - calm) / 5.0);
    (0..21).map(move |k| ((k as f32 + 0.5) * step, k / 7 == 1, false)).chain((0..5).map(move |k| (calm + (k as f32 + 0.5) * steep, true, true)))
}

/// 움직이지 않는 것.
pub fn decor(out: &mut Vec<Instance>) {
    let axis = AXIS[ROOM];
    // 난간길. 널다리가 놓일 데는 끊겼다.
    let mut road = &RAIL[1..];
    for n in 0..2 {
        let cut = road.iter().position(|p| p.distance(leaf(n)[0]) < 0.01).expect("끊긴 데");
        boards(out, &road[..=cut], WALK[2]);
        road = &road[cut + 1..];
    }
    boards(out, road, WALK[2]);
    // 배가 닿는 데의 비탈널.
    let (ends, half) = gangway();
    boards(out, &ends, half);
    let whole = |p: &[Vec3]| !(0..2).any(|n| { let [a, b] = leaf(n); p[0].midpoint(p[1]).distance(a.midpoint(b)) < a.distance(b) / 2.0 + 0.8 });
    brink().iter().for_each(|edge| rail(out, edge));
    for edge in rails() {
        // 널다리의 틀이 선 데는 비운다.
        let kept: Vec<bool> = edge.windows(2).map(&whole).collect();
        let mut from = 0;
        for run in kept.chunk_by(|a, b| a == b) {
            if run[0] {
                rail(out, &edge[from..=from + run.len()]);
            }
            from += run.len();
        }
    }
    for (k, (far, right, steep)) in troughs().enumerate().skip(1) {
        let (at, rot) = tilted(far);
        let turned = if right { rot * Quat::from_rotation_y(PI) } else { rot };
        put(out, if steep { FluTroughB } else { FluTrough }, at, turned, Vec3::ONE);
        // 돌기둥 위의 받침과 그 사이의 가로대가 번갈아 선다.
        let (at, rot) = frame(far);
        // 난간길이 편평해진 데에서는 물길보다 얕다.
        let walk = shore_at(far).y - at.y - WALK[1];
        put(out, if k % 2 == 1 { FluTrestle } else { FluTie }, at + Vec3::Y * walk.min(0.0), rot, Vec3::ONE);
        if k % 2 == 1 {
            let top = at - Vec3::Y * 4.55;
            pillar(out, top, 1.35, (top.y - GROUND).max(1.0));
        }
    }
    pillar(out, axis + Vec3::Y * POOL, BASIN + 0.35, POOL - GROUND);
    put(out, FluRim, axis + Vec3::Y * (POOL + 0.3), Quat::from_rotation_arc(Vec3::X, (along(4.5).0 - axis).with_y(0.0).normalize()), Vec3::ONE);
    // 물집의 벽은 떨어진 데의 뒤만 남았다. 그 너머 지붕에 모인 빗물이 나무 홈통으로 웅덩이에 떨어진다.
    for (n, a) in [120.0f32, 145.0, 170.0, 195.0, 220.0].into_iter().enumerate() {
        let away = turn(a) * Vec3::X;
        bay(out, [2, 1, 0, 1, 2][n], axis + away * 9.6 + Vec3::Y * 7.0, away, 1.0);
        bay(out, 1, axis + away * 9.6 - Vec3::Y * 4.4, away, 1.0);
    }
    let [from, to] = GUTTER.map(|(r, y)| axis + turn(170.0) * Vec3::X * r + Vec3::Y * y);
    let side = (to - from).normalize().cross(Vec3::Y) * 0.34;
    for (by, up, thick) in [(1.0, 0.10, 0.6), (-1.0, 0.10, 0.6), (0.45, -0.12, 0.9), (-0.45, -0.12, 0.9)] {
        // 바깥 끝은 방의 자리 밖이라, 안쪽 끝에서 재야 `decor`에서 잘리지 않는다.
        beam(out, to + side * by + Vec3::Y * up, from + side * by + Vec3::Y * up, thick);
    }
    for by in [1.6, -1.6] {
        beam(out, axis + turn(170.0) * Vec3::X * 9.4 + side * by + Vec3::Y * (POOL + 3.6), from.lerp(to, 0.62) + side * by - Vec3::Y * 0.3, 0.6);
    }
    let rest = from.lerp(to, 0.62) - Vec3::Y * 0.32;
    beam(out, rest - side * 2.0, rest + side * 2.0, 0.7);
    for n in 0..3 {
        let (at, rot) = frame(ARMS[n]);
        put(out, FluGuide, at, rot, Vec3::ONE);
        put(out, FluLatch, at + rot * Vec3::X * 3.0, rot, Vec3::ONE);
    }
    for n in 0..2 {
        stakes(n).iter().for_each(|&far| { let (at, rot) = frame(far); put(out, FluStake, at + rot * Vec3::X * STAKE[0], rot, Vec3::ONE); });
        // 널다리가 기대 선 틀.
        let (mid, rot, long) = hinge(n);
        let at = |along: f32, out_: f32, y: f32| mid + rot * Vec3::new(-out_, y, along * (long / 2.0 + 0.16));
        for s in [1.0, -1.0] {
            beam(out, at(s, 0.18, -1.7), at(s, 0.18, 3.05), 0.8);
            beam(out, at(s, 1.35, -1.55), at(s, 0.24, 1.5), 0.55);
            beam(out, at(s, 1.5, -1.6), at(s, -0.2, -1.6), 0.7);
        }
        beam(out, at(1.12, 0.18, 2.92), at(-1.12, 0.18, 2.92), 0.85);
        beam(out, at(1.0, 0.18, 0.95), at(-1.0, 0.18, 0.95), 0.4);
        beam(out, at(1.08, 0.1, -0.42), at(-1.08, 0.1, -0.42), 0.8);
        beam(out, at(1.08, -2.5, -0.42), at(-1.08, -2.5, -0.42), 0.8);
    }
    // 물문의 담과 기둥, 돌쩌귀의 머리를 문 들보.
    let (at, rot) = frame(WEIR);
    for (shape, by) in [(FluWall, -5.2), (FluWallB, 6.72), (FluJamb, 2.65)] {
        put(out, shape, at + rot * Vec3::X * by, rot, Vec3::ONE);
    }
    for z in [-0.28, 0.28] {
        beam(out, at + rot * Vec3::new(-3.4, TALL + 0.16, z), at + rot * Vec3::new(6.4, TALL + 0.16, z), 1.15);
    }
    // 물탑은 무너진 별채의 모서리였다. 북쪽으로 벽 하나가 남았고, 둘째 굽이에서는 그 방의 안쪽이 보인다: 징두리와 회칠과 창, 마루를 받치던 들보의 동강.
    let [from, to] = curtain();
    for k in 0..2 {
        let at = from.lerp(to, 0.25 + 0.5 * k as f32) + Vec3::Y * (CURTAIN[1] - TALL - 0.1);
        put(out, FluWall, at, Quat::from_rotation_y(FRAC_PI_2 + PI * k as f32), Vec3::new(1.0, 1.03, 1.0));
        put(out, VilIvy, at + Vec3::new(0.46, 1.2 - 2.4 * k as f32, 1.1), Quat::from_rotation_y(FRAC_PI_2), Vec3::splat(1.5));
    }
    let floor = from.y + CURTAIN[1] - 11.2;
    for (k, kind) in [1, 0, 2].into_iter().enumerate() {
        let foot = from.lerp(to, (k as f32 + 0.5) / 3.0).with_y(floor) - Vec3::X * 0.62;
        bay(out, kind, foot, Vec3::X, 0.86);
        for (n, by) in [-1.2, 0.1, 1.3].into_iter().enumerate() {
            let end = foot + Vec3::new(0.0, -0.18, by);
            beam(out, end, end - Vec3::X * (0.5 + 1.3 * random((k * 7 + n) as u32)), 1.1);
        }
    }
    // 물탑과 그 앞의 마루.
    let (_, face) = sluice();
    pillar(out, tower() - Vec3::Y * 0.75, TOWER + 0.02, tower().y - 0.75 - GROUND);
    put(out, FluCistern, tower(), Quat::from_rotation_y((-face.z).atan2(face.x)), Vec3::ONE);
    let floor: Vec<Vec3> = (-5..=5).map(|k| tower() + Quat::from_rotation_y((k as f32 * 6.0).to_radians()) * face * (TOWER + 0.95)).collect();
    boards(out, &floor, 1.0);
    // 끝의 돌바닥. 물은 앞의 쇠격자 밑으로 빠진다.
    let (door, inward) = sim::glass::flume::out();
    pillar(out, door + inward * 2.4 + Vec3::Y * 0.0, 4.6, 8.0 + END);
    let (at, rot) = frame(long()[1]);
    put(out, GlaGrate, at + rot * Vec3::new(0.0, END + 0.02, -0.65), rot * Quat::from_rotation_x(FRAC_PI_2), Vec3::new(1.08, 0.36, 1.0));
    // 뱃사람이 두고 간 것.
    for (far, by, shape, size) in [(20.6, 5.15, VilBarrel, 0.9), (43.2, 5.2, VilBarrel, 0.85), (66.0, 5.15, VilPot, 1.0)] {
        put(out, shape, shore_at(far) + left(far) * (by - WALK[0]), turn(far * 40.0), Vec3::splat(size));
    }
}

/// 첫 웅덩이로 빗물을 던지는 홈통의 두 끝: 가운데에서의 거리와 높이.
const GUTTER: [(f32, f32); 2] = [(10.4, POOL + 6.6), (2.3, POOL + 5.7)];

/// 고리 `n`에서 널다리까지 사슬을 이은 말뚝의 `far`들.
fn stakes(n: usize) -> Vec<f32> {
    let (from, to) = (RINGS[n], GAPS[n][0] - 0.6);
    let count = ((to - from) / 3.8).ceil();
    (0..=count as usize).map(|k| from + (to - from) * k as f32 / count).collect()
}

/// 널다리 `n`의 돌쩌귀 가운데와 돌림과 길이. 누운 널의 x가 물 쪽이다.
fn hinge(n: usize) -> (Vec3, Quat, f32) {
    let [a, b] = leaf(n);
    let way = (b - a).normalize();
    let side = Vec3::Y.cross(way).normalize();
    (a.midpoint(b) + side * WALK[2], Quat::from_mat3(&Mat3::from_cols(-side, way.cross(side), -way)), a.distance(b))
}

/// 물문이 열린 정도. 밀리기 전에는 물의 무게에 떨기만 한다.
fn swung(flood: f32, time: f32) -> f32 {
    let part = ((flood - SURGE as f32) / 34.0).clamp(0.0, 1.0);
    let shake = if flood > 0.0 && part == 0.0 { 0.03 * (flood / SURGE as f32) * (time * 47.0).sin().abs() } else { 0.0 };
    1.0 - (1.0 - part).powi(3) + shake
}

/// 난간길의 문짝이 열린 정도. 얕은 물에 밀려 천천히 돈다.
fn eased(flood: f32) -> f32 {
    let part = ((flood - SURGE as f32) / (EBB - SURGE) as f32).clamp(0.0, 1.0);
    part * part * (3.0 - 2.0 * part)
}

/// 매 프레임 그리는 장치.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, _: f32) {
    let Some(works) = world.level.floor.as_ref().map(|f| &f.glass.flume) else { return };
    let flood = works.flood as f32;
    water(out, works, time);
    // 물막이. 걸쇠가 꺾이면 제 무게로 물속의 홈에 떨어진다.
    for (n, &part) in works.arms.iter().enumerate() {
        let (at, rot) = frame(ARMS[n]);
        put(out, FluStop, at - Vec3::Y * SUNK * part * part, rot, Vec3::ONE);
        put(out, FluHook, at + rot * Vec3::X * 2.86 + Vec3::Y * 1.18, rot * Quat::from_rotation_z(1.35 * (part * 5.0).min(1.0)), Vec3::ONE);
        if part > 0.0 && part < 1.0 {
            for k in 0..6u32 {
                fx::splash(out, at + rot * Vec3::X * (k as f32 * 0.85 - 2.1), 1.1, (k, part));
            }
        }
        if part < 1.0 {
            // 물막이에 걸려 부푸는 물.
            for k in 0..4u32 {
                let p = (time * 0.8 + k as f32 / 4.0).fract();
                gutter::mist(out, at + rot * Vec3::new(k as f32 * 1.2 - 1.8, 0.28, -0.15), 0.7, 0.22, (k + n as u32 * 9, p));
            }
        }
    }
    // 고리와 사슬과 널다리.
    for n in 0..2 {
        let (at, rot) = frame(RINGS[n]);
        let pushed = ((works.gone + BARGE[0] - RINGS[n] + 0.15) / 2.1).clamp(0.0, 1.0);
        let swing = rot * Quat::from_rotation_y(1.42 * pushed);
        put(out, FluPaddle, at + rot * Vec3::X * STAKE[0], swing, Vec3::ONE);
        let fell = works.fell[n] as f32;
        let part = (fell / FALL as f32).min(1.0);
        let bounce = 0.07 * ((fell - FALL as f32) / 5.0).clamp(0.0, PI).sin();
        let angle = 1.50 * (1.0 - part * part) + bounce;
        let (mid, lie, _) = hinge(n);
        put(out, if n == 0 { FluLeafA } else { FluLeafB }, mid, lie * Quat::from_rotation_z(angle), Vec3::ONE);
        let mut last = at + rot * Vec3::X * STAKE[0] + swing * Vec3::new(-0.30, 1.20, 0.0);
        for far in stakes(n) {
            let (at, rot) = frame(far);
            let next = at + rot * Vec3::new(STAKE[0], STAKE[1], 0.11);
            devices::cord(out, CordChain, last, next, 0.5);
            last = next;
        }
        // 널을 붙들던 사슬의 끝은 풀려 늘어진다.
        let head = mid + lie * Vec3::new(-0.05, 2.80, 0.0);
        let post = leaf(n)[0] + left(GAPS[n][0]) * -1.2 + Vec3::Y * 0.9;
        if fell == 0.0 {
            devices::cord(out, CordChain, last, head, 0.5);
        } else {
            devices::cord(out, CordChain, last, post - Vec3::Y * 1.1, 0.5);
            devices::cord(out, CordChain, head, head - Vec3::Y * 0.8, 0.5);
        }
    }
    // 짐배와 고물의 등. 뭍에 닿으면 뱃머리의 문이 앞으로 눕는다.
    let (at, rot) = afloat(works.gone);
    let bob = Vec3::Y * 0.015 * (time * 1.9).sin();
    put(out, FluHull, at + bob, rot, Vec3::ONE);
    let down = (works.ashore as f32 / 16.0).min(1.0);
    put(out, FluBow, at + bob + rot * Vec3::new(BARGE[0], BARGE[2], 0.0), rot * Quat::from_rotation_z(-1.55 * down * down), Vec3::ONE);
    let hung = at + bob + rot * LANTERN;
    fire(out, hung - Vec3::Y * 0.06, 0.16, 1.0, time, 77);
    if works.speed > 1.0 {
        // 뱃머리가 가르는 물.
        for k in 0..6u32 {
            let p = (time * 1.7 + k as f32 / 6.0).fract();
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            gutter::mist(out, at + rot * Vec3::new(1.5 - 2.4 * p, 0.08, side * (1.25 + 0.5 * p)) + Vec3::Y * (0.16 + 0.2 * p), 0.55 + 0.5 * p, 0.045 * works.speed, (k, p));
        }
    }
    // 물문.
    let (at, rot) = frame(WEIR);
    let open = 1.62 * swung(flood, time);
    put(out, FluGate, at + rot * Vec3::X * -HALF, rot * Quat::from_rotation_y(-open), Vec3::ONE);
    put(out, FluGate, at + rot * Vec3::X * HALF, rot * Quat::from_rotation_y(PI + open), Vec3::ONE);
    let step = shore_at(WEIR).y - at.y + 0.08;
    let short = (TALL - step) / (TALL + 1.2);
    put(out, FluGate, at + rot * Vec3::X * (WALK[0] + WALK[2] + 0.1) + Vec3::Y * (step + 1.2 * short), rot * Quat::from_rotation_y(PI + 1.52 * eased(flood)), Vec3::new(1.14, short, 1.0));
    tank(out, works, time);
}

/// 배의 고물에 건 등의 불꽃 자리.
const LANTERN: Vec3 = Vec3::new(-1.90, 1.46, 0.6);

/// 물길의 물. 닫힌 물막이의 앞에서는 고여 있고, 열리면 빨라진다. 쏟아지는 데는 물문이 열려야 찬다.
fn water(out: &mut Vec<Instance>, works: &Works, time: f32) {
    let axis = AXIS[ROOM];
    out.push(Instance { form: RUNNING, ..instance(Cylinder, axis + Vec3::Y * (POOL + 0.3), Quat::IDENTITY, Vec3::new(2.0 * BASIN + 0.3, 1e-5, 2.0 * BASIN + 0.3), hex(super::WATER).extend(1.0), GLOW) });
    // 홈통에서 떨어지는 빗물.
    let [from, to] = GUTTER.map(|(r, y)| axis + turn(170.0) * Vec3::X * r + Vec3::Y * y);
    gutter::flow(out, [from, to], 0.55, 0.0, time * -3.0, (0x76838a, 0.7));
    let way = (to - from).with_y(0.0).normalize();
    let at = |s: f32| to + way * 0.9 * s - Vec3::Y * 5.4 * s * s;
    // 가는 물줄기 여섯이 저마다 다른 쪽을 보고 벌어지며 떨어진다. 어디서 보아도 넓은 자락의 날이 서지 않는다.
    for n in 0..6 {
        let turned = Quat::from_rotation_y(n as f32 * PI / 6.0 + 0.2);
        let strand = |s: f32| at(s) + turned * turned * Vec3::X * (0.07 + 0.15 * s);
        let mut far = n as f32 * 3.1;
        for k in 0..8 {
            let ends = [k, k + 1].map(|k| strand(1.05 * k as f32 / 8.0));
            let (run, long) = (ends[1] - ends[0], ends[0].distance(ends[1]));
            gutter::stretch(out, ends[0].midpoint(ends[1]), run, (turned * way).reject_from(run.normalize()).normalize(), [0.42 + 0.20 * k as f32 / 8.0, long - 0.01], 0.0, time * -5.0 + far, (0xaab4b8, 0.62));
            far += long;
        }
    }
    let last = at(1.0);
    for k in 0..9u32 {
        let p = (time * 1.1 + k as f32 / 9.0).fract();
        let aside = Quat::from_rotation_y(k as f32 * 2.4) * Vec3::X * (0.15 + 0.55 * p);
        gutter::mist(out, (last + aside).with_y(axis.y + POOL + 0.50 + 0.2 * p), 0.8, 0.5, (k, p));
    }
    let [calm, end] = long();
    let step = 0.7;
    let run = works.flood as f32;
    let front = WEIR + (run - SURGE as f32).max(0.0) * 0.35;
    for k in 4..(end / step) as u32 {
        let far = k as f32 * step;
        let ([a, from], [b, to]) = ([along(far).0, along(far).1], [along(far + step).0, along(far + step).1]);
        // 굽은 데는 부챗살로 잘라 결이 이어진다.
        let bend = from.cross(to).y / step;
        let open = ARMS.iter().position(|arm| far < *arm).map_or(if front > WEIR { 1.0 } else { 0.0 }, |n| works.arms[n]);
        let (low, quick) = if far < WEIR { (0.0, 0.18 + 0.42 * open) } else { (0.55 * ((far + 2.0 - front) / 3.0).clamp(0.0, 1.0), if front > far { 1.0 } else { 0.10 }) };
        let down = Vec3::Y * low;
        stream(out, [a - down, b - down], 2.0 * (HALF + BANK[0]), bend, time * -(1.0 + 3.0 * open) + far, quick);
        if front > WEIR && k % 3 == 0 && far > calm - 3.0 && far < front {
            let p = (time * 1.4 + k as f32 * 0.37).fract();
            gutter::mist(out, a + left(far) * (random(k) - 0.5) * 4.0 + Vec3::Y * 0.5, 1.2, 0.30, (k, p));
        }
    }
    if front > WEIR && front < end + 3.0 {
        // 비탈을 달려 내려가는 물의 머리.
        let (at, _) = along(front.min(end));
        for k in 0..7u32 {
            let p = (time * 2.3 + k as f32 / 7.0).fract();
            gutter::mist(out, at + left(front.min(end)) * (k as f32 * 0.7 - 2.1) + Vec3::Y * 0.6, 1.6, 0.6, (k, p));
        }
    }
}

/// 물탑의 물. 창이 있는 동안은 납줄 사이로 새고, 깨지면 난간길을 넘어 물길로 쏟아진다.
fn tank(out: &mut Vec<Instance>, works: &Works, time: f32) {
    let (foot, face) = sluice();
    let side = face.cross(Vec3::Y);
    let age = works.flood as f32;
    if age == 0.0 {
        // 유리 뒤에 찬 물. 위쪽일수록 달빛이 스며 밝다.
        for k in 0..4 {
            let y = GLASS[1] * (k as f32 + 0.5) / 4.0;
            out.push(instance(Box, foot - face * 0.22 + Vec3::Y * y, Quat::from_rotation_arc(Vec3::Z, face), Vec3::new(3.5, GLASS[1] / 4.0, 0.02), (hex(0x26393b) * (0.30 + 0.18 * k as f32)).extend(1.0), GLOW));
        }
        for (k, (x, y)) in [(-1.25f32, 1.3f32), (-0.35, 2.2), (0.62, 0.9), (1.3, 2.7)].into_iter().enumerate() {
            let from = foot + side * x + face * 0.10 + Vec3::Y * y;
            gutter::fall(out, from, face, [0.16 + 0.05 * k as f32, y], time * -2.6 + k as f32, 0.8);
            let p = (time * 1.5 + k as f32 * 0.31).fract();
            fx::splash(out, foot + side * x + face * 0.2, 0.35, (k as u32, p));
        }
        let from = foot + face * 0.1 + Vec3::Y * 0.03;
        gutter::flow(out, [from, from + face * 2.4], 2.6, 0.0, time * -0.8, (0x76838a, 0.35));
        return;
    }
    super::wreck(out, foot, facing(face), GLASS);
    // 처음에는 창을 가득 채워 쏟아지고, 차츰 줄어 가는 물줄기로 남는다.
    let power = (age / 6.0).min(1.0) * (0.45 + 0.55 * (-((age - 150.0).max(0.0)) / 160.0).exp());
    let tall = GLASS[1] * power * 0.85;
    // 탑 안에 남은 물의 낯. 물줄기는 여기서 창턱을 넘어 휘어 떨어진다.
    out.push(Instance { form: RUNNING, ..instance(Cylinder, tower() + Vec3::Y * tall, Quat::IDENTITY, Vec3::new(2.0 * TOWER - 1.5, 1e-5, 2.0 * TOWER - 1.5), hex(super::WATER).extend(1.0), GLOW) });
    let reach = (age / 14.0).min(1.0);
    // 창 안쪽 0.9에서 시작해 난간길을 건너 물길의 낯 밑까지 간다.
    let point = |s: f32, top: f32| {
        let by = 5.8 * s - 0.9;
        let y = if by < 0.0 { top } else { (top * (1.0 - (by / 2.3).powi(2))).max(0.06) } - (by - 4.2).max(0.0) * 1.7;
        foot + face * by + Vec3::Y * y
    };
    // 굵기와 높이가 저마다 다른 물줄기를 겹쳐, 한 장의 천으로 보이지 않게 한다.
    const PARTS: usize = 18;
    for n in 0..13u32 {
        let luck = |k: u32| random(n * 13 + k + 400);
        let (by, share, wide) = ((n as f32 / 12.0 - 0.5) * 2.8, 1.0 - 0.55 * luck(0), 0.55 + 0.55 * luck(1));
        let beat = 1.0 + 0.05 * (time * (5.0 + 4.0 * luck(2)) + n as f32).sin();
        let at = |s: f32| point(s, tall * share * beat) + side * (by * (1.0 + 0.45 * s) + 0.10 * (s * 9.0 + n as f32 * 2.1).sin()) + Vec3::Y * 0.015 * n as f32 * (1.0 - s);
        let mut far = n as f32 * 1.7;
        for k in 0..PARTS {
            // 이음매가 옆 물줄기와 한 줄로 서지 않게 토막의 처음을 저마다 비킨다.
            let ends = [k, k + 1].map(|k| at(((k as f32 - luck(4)) / (PARTS - 1) as f32).clamp(0.0, 1.0)));
            let long = ends[0].distance(ends[1]);
            if (k as f32) < reach * (0.8 + 0.2 * luck(3)) * PARTS as f32 {
                // 자락이 겹치면 이음매마다 밝은 금이 서므로 꼭 맞닿게 한다.
                let way = ends[1] - ends[0];
                gutter::stretch(out, ends[0].midpoint(ends[1]), way, way.with_y(0.0).normalize().cross(Vec3::Y), [wide * (1.0 + 0.5 * k as f32 / PARTS as f32), long - 0.012], 0.0, time * -7.0 + far, (0x8d9a9f, 0.95 * power.sqrt()));
            }
            far += long;
        }
    }
    for k in 0..14u32 {
        let p = (time * 1.6 + k as f32 / 14.0).fract();
        let s = 0.25 + 0.65 * random(k * 3 + 1);
        if s < reach {
            gutter::mist(out, point(s, tall) + side * (random(k) - 0.5) * 3.4 + Vec3::Y * 0.65, 1.1 + 1.1 * power, 0.55 * power, (k, p));
        }
    }
}

/// 쐐기. 맞으면 튀어 난간길에 뒹군다.
pub fn gear(out: &mut Vec<Instance>, _: &World, s: &Switch, age: Option<f32>, _: Option<Vec3>, time: f32) {
    let Some(n) = s.group.checked_sub(WEDGES).filter(|n| *n < 3) else { return };
    let (_, rot) = frame(ARMS[n]);
    let Some(age) = age else {
        put(out, FluWedge, s.pos, rot, Vec3::splat(1.3));
        // 갓 깎은 낯이 등불에 이따금 빛난다.
        let shine = ((time * 0.5 + n as f32 * 0.3).fract() * 4.0 - 3.0).max(0.0);
        fx::sprite(out, s.pos + rot * Vec3::X * 0.22, 1.1, (hex(0xffe0a8), 0.8 * (shine * PI).sin()), (0, 0.0, 0.0));
        return;
    };
    let t = (age / 60.0).min(0.62);
    let high = (s.pos.y + 2.6 * t - 9.8 * t * t).max(s.pos.y - 1.0);
    let at = (s.pos + rot * Vec3::new(2.4 * t, 0.0, -1.3 * t)).with_y(high);
    put(out, FluWedge, at, rot * Quat::from_rotation_y(t * 7.0) * Quat::from_rotation_z(t * PI / 0.62 * 2.0), Vec3::splat(1.3));
}

/// 배의 등이 배와 함께 가고, 창 앞은 물에 스민 달빛으로 밝다. 골짜기의 달이 물길을 비춘다.
pub fn mood(world: &World, _: f32, mood: &mut Mood, glows: &mut Vec<Lamp>) {
    let Some(works) = world.level.floor.as_ref().map(|f| &f.glass.flume) else { return };
    let (at, rot) = afloat(works.gone);
    glows.push(Lamp { at: at + rot * LANTERN, radius: 8.0, color: hex(0xffb060) * 5.0, seed: 1.0 });
    let (foot, face) = sluice();
    if works.flood == 0 {
        glows.push(Lamp { at: foot + face * 1.4 + Vec3::Y * 2.4, radius: 7.0, color: hex(0x7fc4c0) * 3.0, seed: 0.0 });
    }
    // 달은 북쪽에서 조금 서쪽으로 떴다. 물길이 반짝이고, 둘째 굽이에서 보이는 벽의 안쪽과 물탑이 달빛을 받는다.
    mood.sun = Vec3::new(-0.30, 0.50, -0.81).normalize();
    mood.low *= 2.0;
    mood.high *= 2.0;
    mood.key *= 1.45;
}

/// 북쪽 산마루에 선 옛 성과, 물길 밑의 골짜기에 깔린 안개와 버려진 마을.
pub fn beyond(out: &mut Vec<Instance>) {
    let foot = AXIS[ROOM] + Vec3::new(34.0, GROUND, 0.0);
    let (at, way) = (foot + Vec3::new(40.0, 28.0, -118.0), Quat::from_rotation_y(-0.35));
    for (x, s) in [(0.0, 3.2), (-22.0, 2.4), (22.0, 2.6)] {
        put(out, VilCastleCrag, at.with_y(GROUND - 4.0) + Vec3::new(x, 0.0, 6.0), Quat::from_rotation_y(x), Vec3::new(s, 0.9, s));
    }
    for shape in [CastleSouth, CastleNorth, CastleNave] {
        put(out, shape, at, way, Vec3::splat(2.7));
    }
    out.push(instance(CastleLights, at, way, Vec3::splat(2.7), (hex(0xffb878) * 1.4).extend(1.0), GLOW));
    // 남쪽에는 반짝의 긴 홀이 옆으로 누워 있다. 등 밝힌 창이 줄지어, 물길이 어느 집의 것인지 보인다.
    let (at, way) = (foot + Vec3::new(-6.0, 26.0, 84.0), Quat::from_rotation_y(FRAC_PI_2 + 0.12));
    for shape in [CastleNave, CastleSouth] {
        put(out, shape, at, way, Vec3::splat(2.5));
    }
    out.push(instance(CastleLights, at, way, Vec3::splat(2.5), (hex(0xffb878) * 1.4).extend(1.0), GLOW));
    // 물길의 굽이 사이와 그 둘레에 우거진 나무. 물길이 지나는 데는 비웠다.
    let clear = |p: Vec3, by: f32| (0..100).all(|far| along(far as f32).0.with_y(0.0).distance(p.with_y(0.0)) > by) && tower().with_y(0.0).distance(p.with_y(0.0)) > by + 1.0;
    let home = |n: u32| {
        let luck = |k: u32| random(n * 23 + k + 26700);
        let (a, r) = (luck(0) * TAU, 24.0 + 20.0 * luck(1));
        foot + Vec3::new(r * a.cos() * 1.5, -0.2, r * a.sin())
    };
    for n in 0..150u32 {
        let luck = |k: u32| random(n * 31 + k + 27900);
        let at = foot + Vec3::new(100.0 * luck(0) - 56.0, -0.3, 76.0 * luck(1) - 38.0);
        let (shape, size, by) = [(VilTree, 1.0, 8.5), (VilTreeB, 1.0, 8.5), (VilSapling, 1.4, 5.0), (VilBoulder, 1.0, 5.0), (VilDeadTree, 1.1, 8.5), (VilHydrangea, 2.2, 5.0)][n as usize % 6];
        if clear(at, by) && (0..14).all(|n| home(n).distance(at) > 9.0) {
            put(out, shape, at, Quat::from_rotation_y(luck(2) * TAU), Vec3::splat(size * (0.7 + 0.5 * luck(3))));
        }
    }
    // 골짜기의 끝을 두른 숲. 멀어서 작은 나무를 크게 세워 덤불숲을 이룬다.
    for n in 0..200u32 {
        let luck = |k: u32| random(n * 17 + k + 29300);
        let knot = random(n / 10 + 29200) * TAU + (n / 10) as f32 * 0.6;
        let (a, r) = (knot + 0.34 * (luck(0) - 0.5), 50.0 + 42.0 * random(n / 10 + 29250) + 14.0 * luck(1));
        let at = foot + Vec3::new(r * a.cos() * 1.25, -0.4, r * a.sin());
        put(out, if n % 7 == 0 { VilDeadTree } else { VilSapling }, at, Quat::from_rotation_y(luck(2) * TAU), Vec3::splat(if n % 7 == 0 { 1.4 } else { 3.0 + 2.0 * luck(3) }));
    }
    for n in 0..14u32 {
        let luck = |k: u32| random(n * 23 + k + 26700);
        let at = home(n);
        if !clear(at, 9.0) {
            continue;
        }
        put(out, [VilHouse, VilCottage, VilBarn, VilStable][n as usize % 4], at, Quat::from_rotation_y(luck(2) * TAU), Vec3::ONE);
        if n % 3 != 1 {
            // 물길을 보는 쪽의 등이다. 위에서도 보이게 크게 세우고 빛을 번지게 한다.
            let lamp = at + (foot - at).with_y(0.0).normalize() * 5.6;
            put(out, VilLamp, lamp, Quat::IDENTITY, Vec3::splat(1.6));
            out.push(instance(VilLampGlass, lamp, Quat::IDENTITY, Vec3::splat(1.6), (hex(0xffb060) * 2.4).extend(1.0), GLOW));
            fx::sprite(out, lamp + crate::roof::FLAME * 1.6, 3.0, (hex(0xffa448), 0.7), (0, 0.0, 0.0));
        }
    }
}

/// `Event::Cue(8 * (방 + 1) + n)`의 소리. 차례는 `sim::glass::flume::cue`와 같다.
pub const SOUNDS: [super::Sound; 8] = [
    // 쐐기가 튀고, 갈고리가 풀리고, 쇠테 두른 물막이가 물속으로 떨어진다.
    (0.7, &[Note::new(&WOOD, 0.0, 0.12, 620.0, 380.0, 0.8), Note::new(&IRON, 0.05, 0.10, 900.0, 620.0, 0.5), Note::new(&TAIKO, 0.34, 0.55, 92.0, 54.0, 0.8), Note::new(&WOOD, 0.16, 0.45, 130.0, 210.0, 0.35)]),
    (0.45, &[Note::new(&WOOD, 0.0, 0.22, 190.0, 140.0, 0.7), Note::new(&IRON, 0.03, 0.14, 520.0, 480.0, 0.4), Note::new(&WIND, 0.0, 0.8, 700.0, 1600.0, 0.35)]),
    // 뱃머리가 고리를 밀고 사슬이 말뚝마다 달린다.
    (0.5, &[Note::new(&WOOD, 0.0, 0.16, 260.0, 200.0, 0.6), Note::new(&IRON, 0.06, 0.08, 520.0, 500.0, 0.4), Note::new(&IRON, 0.14, 0.08, 560.0, 530.0, 0.4), Note::new(&IRON, 0.22, 0.08, 500.0, 480.0, 0.35), Note::new(&IRON, 0.30, 0.08, 540.0, 510.0, 0.3)]),
    (0.6, &[Note::new(&TAIKO, 0.0, 0.5, 110.0, 62.0, 0.8), Note::new(&WOOD, 0.0, 0.25, 240.0, 150.0, 0.8), Note::new(&WOOD, 0.16, 0.16, 210.0, 160.0, 0.35), Note::new(&IRON, 0.02, 0.2, 430.0, 390.0, 0.3)]),
    // 유리가 터지고 물이 쏟아진다.
    (0.65, &[Note::new(&BELL, 0.0, 0.5, 2700.0, 1500.0, 0.45), Note::new(&BELL, 0.06, 0.5, 3400.0, 1900.0, 0.35), Note::new(&IRON, 0.02, 0.25, 1500.0, 700.0, 0.5), Note::new(&TAIKO, 0.05, 0.9, 74.0, 40.0, 0.9), Note::new(&WIND, 0.05, 2.6, 380.0, 240.0, 1.0), Note::new(&WIND, 0.2, 2.2, 900.0, 420.0, 0.6)]),
    // 물문의 돌쩌귀가 울고 문짝이 벽을 친다.
    (0.65, &[Note::new(&IRON, 0.0, 0.7, 170.0, 250.0, 0.7), Note::new(&WOOD, 0.05, 0.6, 95.0, 150.0, 0.6), Note::new(&TAIKO, 0.55, 0.8, 80.0, 44.0, 1.0), Note::new(&WIND, 0.3, 2.0, 520.0, 300.0, 0.8)]),
    (0.6, &[Note::new(&WOOD, 0.0, 0.4, 160.0, 110.0, 0.8), Note::new(&TAIKO, 0.02, 0.4, 96.0, 60.0, 0.6), Note::new(&WOOD, 0.24, 0.2, 300.0, 210.0, 0.6), Note::new(&IRON, 0.25, 0.2, 480.0, 430.0, 0.35)]),
    (0.4, &[Note::new(&IRON, 0.0, 0.25, 1250.0, 1050.0, 0.7), Note::new(&IRON, 0.01, 0.12, 2100.0, 1800.0, 0.3)]),
];

/// `Event::Cue(8 * (방 + 1) + n)`이 난 자리에 피는 빛. `n`은 0에서 7까지다.
pub fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    let part = age / 30.0;
    match n {
        cue::WEDGE => fx::rubble(out, at, age, (9, 0.10), 0x8a6a44, seed),
        cue::CLANK | cue::RING => fx::sparks(out, at, age, (12, 3.4), seed),
        cue::LOCKED | cue::ASHORE => (0..5).for_each(|k| fx::splash(out, at + Vec3::new((k as f32 * 2.4).cos(), -1.0, (k as f32 * 2.4).sin()), 1.0, (seed + k, part))),
        cue::LEAF => (0..8).for_each(|k| fx::puff(out, at + Vec3::new(2.0 * (k as f32 * 0.8).cos(), 0.1, 2.0 * (k as f32 * 0.8).sin()), 1.1, hex(0x4a453f), (seed + k, part.min(1.0)))),
        cue::BURST | cue::BARS => (0..10).for_each(|k| gutter::mist(out, at + Vec3::new(1.5 * (k as f32 * 0.9).cos(), 0.35 * k as f32 - 2.0, 1.5 * (k as f32 * 0.9).sin()), 2.6, 0.7, (seed + k, part.min(1.0)))),
        _ => {}
    }
}

/// 사람이 디디는 이 방의 모형. 발밑에 그림이 있는지 재는 시험이 읽는다.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[FluHull];

/// 길이 지나지만 `decor`에 발판이 없는 자리. 일부러 끊은 데와 `scene`이 그리는 움직이는 발판이다.
#[cfg(test)]
pub fn bare(p: Vec3) -> bool {
    // 첫 웅덩이에서 난간길로 올라서는 데는 물에 잠긴 바닥이다.
    polar(ROOM, p)[0] < 6.5 || gap(p)
}
