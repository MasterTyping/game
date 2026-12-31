//! 둘째 방 "물계단"의 모습. 자리와 부딪히는 것은 `sim::roof::gutter`가, 모형의 크기는 `assets/scans/gutter.py`가 정한다.
//!
//! 물은 문 위의 돌짐승에서 나와 길을 거꾸로 달려 내려온다. 수문이 열리면 그 자리에서 이무깃돌로 빠지고, 아래의 길은 위에서부터 마른다.
//! 바퀴와 밧줄과 물막이판과 물은 모두 `dry` 하나를 따른다.

use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::LazyLock;

use glam::{Quat, Vec3};
use sim::World;
use sim::level::SwitchKind;
use sim::roof::HALF;
use sim::roof::gutter::{AXIS, GEAR, HIGH, HUBS, LOW, LOWER, UPPER, WIND, dry, lanes, lips, spot, steps};

use super::{FLAME, KIT, put};
use crate::links::Links;
use crate::models::{hex, instance, random};
use crate::render::{GLOW, Instance, PILLAR};
use crate::shapes::Shape::{self, *};
use crate::{devices, forms, fx, roof_air, worn};

pub const PARTS: &[(Shape, &str)] = &[
    (GutShellLow, "GutShellLow"),
    (GutShellHigh, "GutShellHigh"),
    (GutFoot, "GutFoot"),
    (GutDoor, "GutDoor"),
    (GutPlaza, "GutPlaza"),
    (GutLaneA, "GutLaneA"),
    (GutLaneB, "GutLaneB"),
    (GutFlyBend, "GutFlyBend"),
    (GutHairpin, "GutHairpin"),
    (GutYardBend, "GutYardBend"),
    (GutWeir, "GutWeir"),
    (GutLedge, "GutLedge"),
    (GutStair, "GutStair"),
    (GutFlyer, "GutFlyer"),
    (GutGargoyle, "GutGargoyle"),
    (GutGreat, "GutGreat"),
    (GutWheel, "GutWheel"),
    (GutStand, "GutStand"),
    (GutPost, "GutPost"),
    (GutBoard, "GutBoard"),
    (GutSlot, "GutSlot"),
];
const _: () = assert!(GutSlot as usize - GutShellLow as usize + 1 == PARTS.len() && !KIT.is_empty());

/// 비 갠 저녁의 흙물. 돌보다 조금 밝고 푸르지 않다.
const MURK: u32 = 0x76838a;
const FOAM: u32 = 0xaab4b8;
/// 물막이판이 선 자리와 들리는 높이. 바퀴의 차례와 같다.
const SLUICES: [Vec3; 2] = [Vec3::new(32.4, 22.2, 6.0), Vec3::new(-19.4, 33.4, 3.6)];
const LIFT: f32 = 1.0;
/// 이무깃돌의 입과 물이 나가는 쪽.
const MOUTHS: [(Vec3, Vec3); 2] = [(Vec3::new(35.3, 22.0, 6.0), Vec3::X), (Vec3::new(-23.3, 33.4, 3.6), Vec3::NEG_X)];
/// 켜진 등의 발. 첫 바퀴 곁의 돌턱과 성문 안의 두 옆이다.
const LAMPS: [Vec3; 3] = [sim::roof::gutter::LAMP, Vec3::new(-15.45, 30.0, 8.6), Vec3::new(-12.55, 30.0, 8.6)];
/// 물의 겉에서 길까지.
const DEEP: f32 = 0.19;

fn on(x: f32, y: f32, z: f32) -> Vec3 {
    AXIS + Vec3::new(x, y, z)
}

/// 모형의 +x가 `way`를 보게 놓는다. 비탈이면 함께 기운다.
fn along(way: Vec3) -> Quat {
    Quat::from_rotation_y((-way.z).atan2(way.x)) * Quat::from_rotation_z(way.y.atan2(way.with_y(0.0).length()))
}

pub fn decor(out: &mut Vec<Instance>) {
    let still = Quat::IDENTITY;
    for (shape, at) in [
        (GutShellLow, on(0.0, 12.0, 0.0)),
        (GutShellHigh, on(0.0, 12.0, 0.0)),
        (GutFoot, AXIS),
        (GutDoor, on(-14.0, 30.0, 4.6)),
        (GutPlaza, on(-14.0, 30.0, 0.0)),
        (GutFlyBend, on(-8.0, 21.0, -35.1)),
        (GutHairpin, on(25.0, 22.2, 8.0)),
        (GutYardBend, on(-6.0, 30.0, -10.39)),
        (GutFlyer, on(-14.0, 24.0, -47.0)),
        (GutPost, AXIS + GEAR),
        (GutStand, AXIS + HUBS[0].1),
    ] {
        put(out, shape, at, still, Vec3::ONE);
    }
    put(out, GutGreat, on(-18.0, 41.7, 4.55), Quat::from_rotation_y(PI), Vec3::ONE);
    put(out, GutGargoyle, on(32.75, 21.9, 6.0), Quat::from_rotation_y(FRAC_PI_2), Vec3::ONE);
    put(out, GutGargoyle, on(-19.45, 33.2, 3.6), Quat::from_rotation_y(-FRAC_PI_2), Vec3::splat(1.5));
    SLUICES.iter().for_each(|&at| put(out, GutSlot, AXIS + at, Quat::from_rotation_y(FRAC_PI_2), Vec3::ONE));

    // 굽이는 한 장짜리 모형이 있다. 널은 홍예의 턱과 비탈, 두 단의 둥근 길에만 깐다.
    let ledge = (0..5).map(|k| [on(-14.0, 24.0, -61.0 + 2.8 * k as f32), on(-14.0, 24.0, -58.2 + 2.8 * k as f32)]);
    let round = |[a, b]: [Vec3; 2]| [LOWER, UPPER].iter().any(|r| [a, b].iter().all(|p| ((*p - AXIS).with_y(0.0).length() - r).abs() < 0.05));
    let slope = |[a, _]: [Vec3; 2]| a.z < -35.2 && a.x < AXIS.x - 13.9;
    for (n, ends) in ledge.chain(lanes().map(|(ends, _)| ends).filter(|e| round(*e) || slope(*e))).enumerate() {
        let way = ends[1] - ends[0];
        // 부챗살의 넓은 쪽(+z)이 굽이의 밖을 본다. 곧은 길에서는 번갈아 돌려 틈을 메운다.
        let outward = ends[0].midpoint(ends[1]) - AXIS;
        let flip = if slope(ends) || ends[0].z < AXIS.z - 46.0 { n % 2 == 1 } else { way.cross(Vec3::Y).dot(outward) < 0.0 };
        put(out, if n % 2 == 0 { GutLaneA } else { GutLaneB }, ends[0].midpoint(ends[1]), along(if flip { -way } else { way }), Vec3::ONE);
    }
    for ((foot, _, way), shape) in steps().into_iter().zip([GutWeir, GutLedge, GutWeir]) {
        put(out, shape, foot, along(way), Vec3::ONE);
    }
    put(out, GutStair, on(30.0, 20.0, 0.0), Quat::from_rotation_y(-FRAC_PI_2), Vec3::ONE);

    // 떠나온 바위 문. 무너진 돌이 메웠다.
    put(out, VilArch, on(-14.0, 24.0, -60.9), still, Vec3::new(1.25, 1.25, 3.0));
    for n in 0..9u32 {
        let luck = |k: u32| random(n * 13 + k + 900);
        put(out, VilStoneHeap, on(-15.6 + 1.6 * (n % 3) as f32, 23.9, -60.2 + 1.9 * (n / 3) as f32), Quat::from_rotation_y(luck(0) * TAU), Vec3::new(1.1, 1.15 + 0.2 * luck(1), 1.15));
    }
    for (shape, x, y, z, size) in [(VilCrag0, -14.0, 8.0, -70.5, Vec3::new(1.3, 2.1, 1.25)), (VilCrag1, -25.0, 9.0, -66.0, Vec3::new(1.0, 1.9, 1.0)), (VilCrag1, -4.0, 10.0, -69.0, Vec3::new(1.1, 1.6, 1.1)), (VilCrag0, -15.0, -14.0, -66.0, Vec3::new(1.7, 2.6, 1.4))] {
        put(out, shape, on(x, y, z), Quat::from_rotation_y(x), size);
    }
    for at in LAMPS {
        put(out, VilLamp, AXIS + at, Quat::from_rotation_y(at.x), Vec3::ONE);
    }
    // 돌 틈의 풀과 담쟁이. 길의 벽 쪽 구석과 돌턱 바깥에만 난다.
    for (n, (ends, wall)) in lanes().enumerate().filter(|(_, (_, wall))| *wall != 0.0) {
        let luck = |k: u32| random(n as u32 * 19 + k + 300);
        let (at, side) = (ends[0].lerp(ends[1], luck(0)), (ends[1] - ends[0]).with_y(0.0).normalize().cross(Vec3::Y) * wall);
        if luck(1) < 0.55 {
            put(out, VilWeeds, at + side * (HALF - 0.15), Quat::from_rotation_y(luck(2) * TAU), Vec3::splat(0.35 + 0.3 * luck(3)));
        }
        if luck(4) < 0.4 {
            put(out, VilIvy, at + side * (HALF - 0.04) + Vec3::Y * (1.2 + 2.0 * luck(5)), Quat::from_rotation_y((-side.x).atan2(-side.z)), Vec3::splat(1.0 + 0.7 * luck(6)));
        }
    }
}

/// 산이 두른 골짜기와 그 바닥의 버려진 집들, 문 너머로 이어질 성.
pub fn surround(out: &mut Vec<Instance>) {
    let ground = -18.0;
    put(out, VilYard, on(0.0, ground, 0.0), Quat::IDENTITY, Vec3::new(2.2, 1.0, 2.2));
    for ridge in super::RIDGES {
        put(out, ridge, on(0.0, ground - 1.0, 0.0), Quat::from_rotation_y(2.4), Vec3::new(84.0, 40.0, 84.0));
    }
    for (n, (shape, r, a)) in [(VilTower, 52.0, 62.0), (VilChurch, 56.0, 78.0), (VilHouse, 47.0, 48.0), (VilBarn, 50.0, 92.0), (VilHouse, 60.0, 34.0), (VilCottage, 46.0, 20.0), (VilStable, 55.0, 4.0), (VilHouse, 50.0, -18.0), (VilWallHouse, 44.0, 74.0), (VilCottage, 62.0, 108.0)].into_iter().enumerate() {
        put(out, shape, spot(r, a, ground), Quat::from_rotation_y(n as f32 * 1.7), Vec3::splat(1.15));
    }
    for n in 0..70u32 {
        let luck = |k: u32| random(n * 17 + k + 7000);
        let (shape, size) = match n % 7 {
            0 | 3 | 5 => (VilTree, 1.2),
            1 | 4 => (VilTreeB, 1.3),
            2 => (VilDeadTree, 1.3),
            _ => (VilBoulder, 2.2),
        };
        put(out, shape, spot(38.0 + 34.0 * luck(0), (n as f32 + luck(1)) * 360.0 / 70.0, ground), Quat::from_rotation_y(luck(2) * TAU), Vec3::splat(size * (0.8 + 0.5 * luck(3))));
    }
    // 급히 꺾인 길 밑과 문 밑의 바위. 성의 바위산이 여기까지 뻗었다.
    for (shape, x, y, z, size, spin) in [(VilCrag0, 9.0, -16.0, 24.0, Vec3::new(2.3, 2.5, 2.1), 0.6), (VilCrag0, 27.0, -18.0, 26.0, Vec3::new(1.9, 2.3, 1.8), 2.0), (VilCrag0, -14.0, -18.0, 26.0, Vec3::new(2.2, 3.1, 2.0), 3.9), (VilCrag0, 5.0, -15.0, 11.0, Vec3::new(1.8, 2.0, 1.5), 5.1), (VilCrag1, 17.0, -13.0, 13.0, Vec3::new(1.6, 2.3, 1.6), 0.3), (VilCrag1, -31.0, -18.0, 14.0, Vec3::new(1.9, 2.8, 1.9), 1.2)] {
        put(out, shape, on(x, y, z), Quat::from_rotation_y(spin), size);
    }
    let (at, turn) = (on(-34.0, 40.0, 96.0), Quat::from_rotation_y(-2.62));
    put(out, VilCastleCrag, at, turn, Vec3::new(1.5, 2.2, 1.5));
    put(out, VilCastle, at, turn, Vec3::splat(1.5));
    out.push(instance(VilCastleLights, at, turn, Vec3::splat(1.5), (hex(0xffb060) * 1.4).extend(1.0), GLOW));
}

/// 바람을 맞는 쇠바퀴. 모형의 -z가 바람을 받는 낯이고 줄은 +z의 통에 감긴다. `struck`은 막 맞은 힘이다.
fn wheel(out: &mut Vec<Instance>, hub: Vec3, size: f32, turned: f32, struck: f32) {
    put(out, GutWheel, hub, Quat::from_rotation_z(turned), Vec3::splat(size));
    if struck > 0.02 {
        fx::swirl(out, hub, Quat::from_rotation_x(FRAC_PI_2), (1.0 + 0.9 * (1.0 - struck)) * size, 1.1 * size, 0.7 * struck);
    }
}

/// 두 바람바퀴와 물막이판과 그 사이의 밧줄, 바람을 배우는 작은 바퀴.
pub fn machines(out: &mut Vec<Instance>, world: &World, links: &Links, t: f32, time: f32) {
    let level = &world.level;
    for (n, s) in level.switches.iter().enumerate() {
        let on = s.on_until >= world.tick.max(1);
        let age = links.age(n, t).filter(|_| on);
        let struck = age.map_or(0.0, |age| (-age / 26.0).exp());
        match s.kind {
            SwitchKind::Orb(_) if s.group == WIND => {
                // 늘 부는 바람에 천천히 돌다가, 배운 뒤로는 힘차게 돈다.
                let spun = if on { age.map_or(0.0, |age| 14.0 * (1.0 - (-age / 60.0).exp())) } else { 0.0 };
                wheel(out, AXIS + GEAR, 0.6, time * 1.3 + spun, struck);
                (0..if on { 0 } else { 3 }).for_each(|k| worn::leaf(out, AXIS + GEAR - Vec3::new(0.0, 0.7, 0.9), (1.8, 0.8), 0.8, time * 2.2, k * 31 + 5));
            }
            SwitchKind::Vane => {
                let Some(k) = HUBS.iter().position(|h| h.0 == s.group) else { continue };
                let (open, hub, foot) = (dry(level, s.group), AXIS + HUBS[k].1, AXIS + SLUICES[k]);
                // 판을 끌어 올리는 동안 두 바퀴를 돌고, 멎은 뒤로는 바람에 조금 흔들린다.
                let turned = open * 2.0 * TAU + 0.05 * (time * 0.9 + k as f32).sin();
                wheel(out, hub, 1.0, turned, struck);
                let shiver = if open > 0.0 && open < 1.0 { 0.012 * (time * 47.0).sin() } else { 0.0 };
                let board = foot + Vec3::Y * (LIFT * open + shiver);
                put(out, GutBoard, board, Quat::from_rotation_y(FRAC_PI_2), Vec3::ONE);
                let (roller, ring) = (foot + Vec3::Y * 2.32, board + Vec3::Y * 1.10);
                let drum = hub + Vec3::new(0.0, 0.21, 0.145);
                [(drum, roller), (roller, ring)].iter().for_each(|&(a, b)| devices::cord(out, CordRope, a, b, 1.0));
            }
            _ => {}
        }
    }
}

/// 흐르는 물 한 자락. `from`에서 `to`로 흐르고, `far`는 물이 여기까지 달려온 길이라 이어진 자락끼리 결이 맞는다.
/// `bend`는 굽은 정도(반지름의 역수)이고 흐르는 쪽의 왼쪽이 밖이면 양수다. 양 끝이 부챗살로 잘려 겹치지 않는다.
pub(crate) fn flow(out: &mut Vec<Instance>, [from, to]: [Vec3; 2], wide: f32, bend: f32, far: f32, (color, strength): (u32, f32)) {
    let way = to - from;
    if strength <= 0.01 || way.length() < 0.02 {
        return;
    }
    let side = if way.with_y(0.0).length() > 0.05 * way.length() { way.with_y(0.0).normalize().cross(Vec3::Y) } else { Vec3::ZERO };
    stretch(out, from.midpoint(to), way, side, [wide, way.length()], bend, far, (color, strength));
}

/// `side`는 흐르는 쪽을 볼 때의 오른쪽이다.
#[allow(clippy::too_many_arguments)]
pub(crate) fn stretch(out: &mut Vec<Instance>, at: Vec3, way: Vec3, side: Vec3, [wide, long]: [f32; 2], bend: f32, far: f32, (color, strength): (u32, f32)) {
    let down = way.normalize();
    // 상자의 -y로 흐르고 +z가 겉이다. 그때 +x는 흐르는 쪽의 왼쪽이다.
    let turn = Quat::from_mat3(&glam::Mat3::from_cols(-side, -down, side.cross(down)));
    let size = Vec3::new(wide, (long + 0.02) * (1.0 + bend.abs() * wide / 2.0), 0.01);
    let seed = ((bend * 2.0 + 0.5) * 256.0).round() as u32;
    fx::light(out, Box, at, turn, size, (hex(color), strength), (PILLAR, forms::tinted(7, seed, (far / 256.0).rem_euclid(1.0))));
}

/// 벽이나 턱을 타고 곧게 떨어지는 물. `top`은 윗변의 가운데고 `out_of`로 낯을 둔다.
pub(crate) fn fall(out: &mut Vec<Instance>, top: Vec3, out_of: Vec3, [wide, tall]: [f32; 2], far: f32, strength: f32) {
    if strength > 0.01 && tall > 0.05 {
        stretch(out, top - Vec3::Y * tall / 2.0, Vec3::NEG_Y, Vec3::Y.cross(out_of), [wide, tall], 0.0, far, (FOAM, strength));
    }
}

/// 부서진 물의 안개. 물이 줄면 어두워지지 않고 옅어진다.
pub(crate) fn mist(out: &mut Vec<Instance>, at: Vec3, size: f32, strength: f32, (seed, part): (u32, f32)) {
    fx::sprite(out, at, size * (0.6 + 0.6 * part), (hex(FOAM) * 0.8, strength * (1.0 - part).sqrt()), (11, random(seed), part));
}

/// 이무깃돌의 입에서 뿜겨 휘어 떨어지는 물.
fn spout(out: &mut Vec<Instance>, (mouth, way): (Vec3, Vec3), strength: f32, (size, deep): (f32, f32), time: f32, seed: u32) {
    if strength <= 0.01 {
        return;
    }
    let at = |s: f32| mouth + way * (1.5 + 2.6 * strength) * s - Vec3::Y * (0.2 * s + 4.9 * s * s);
    let last = (deep / 4.9).sqrt();
    let mut far = 0.0;
    for k in 0..12 {
        let ends = [k, k + 1].map(|k| at(last * k as f32 / 12.0));
        // 앞에서도 옆에서도 물기둥으로 보이게 두 장을 엇갈린다.
        for turn in [0.0, FRAC_PI_2] {
            let way = ends[1] - ends[0];
            let flat = way.with_y(0.0).normalize_or(Vec3::X).cross(Vec3::Y);
            stretch(out, ends[0].midpoint(ends[1]), way, Quat::from_axis_angle(way.normalize(), turn) * flat, [size * (0.7 + 0.05 * k as f32), way.length() * 1.02], 0.0, far, (FOAM, strength * (1.0 - 0.06 * k as f32)));
        }
        far += ends[0].distance(ends[1]);
    }
    for k in 0..5u32 {
        let p = (time * 1.1 + k as f32 / 5.0 + random(seed + k)).fract();
        mist(out, at(last * p * 0.8), size * (0.6 + 1.8 * p), 0.55 * strength, (seed + k, p));
    }
}

/// 길을 덮은 물자락의 두 끝과 굽은 정도와 물이 달려온 길이. 위에서 아래로 적고, 셋째는 이 자락이 어느 수문의 물인지다.
struct Reach {
    ends: [Vec3; 2],
    bend: f32,
    far: f32,
    low: bool,
}

static REACHES: LazyLock<Vec<Reach>> = LazyLock::new(|| {
    // 층계참은 수문이 난 데서 갈라, 그 밑만 마른다.
    let sluice = |[a, b]: [Vec3; 2]| {
        let cut = a.lerp(b, ((AXIS.z + SLUICES[0].z - a.z) / (b.z - a.z)).clamp(0.0, 1.0));
        if a.distance(on(30.0, 22.2, 4.5)) < 0.1 { vec![[a, cut], [cut, b]] } else { vec![[a, b]] }
    };
    let mut all: Vec<[Vec3; 2]> = lanes().map(|(ends, _)| ends).filter(|e| e[0].x > AXIS.x - 13.9 || e[0].z > AXIS.z - 35.3).flat_map(sluice).collect();
    all.push([on(-14.0, 30.0, -10.39), on(-14.0, 30.0, 2.4)]);
    all.reverse();
    let ways: Vec<Vec3> = all.iter().map(|[a, b]| (*a - *b).with_y(0.0).normalize()).collect();
    let mut far = 0.0;
    all.iter()
        .enumerate()
        .map(|(n, &[low, high])| {
            // 이웃한 자락과 꺾인 각에서 굽은 정도를 얻는다. 흐르는 쪽의 오른쪽으로 돌면 왼쪽이 밖이다.
            let turn = |a: usize, b: usize| ways.get(a).zip(ways.get(b)).map_or(0.0, |(a, b)| -a.cross(*b).y);
            let (before, after) = (if n > 0 { turn(n - 1, n) } else { 0.0 }, turn(n, n + 1));
            let long = low.distance(high);
            // 굽이에 맞닿은 곧은 자락은 한쪽만 꺾인다.
            let own = if before.abs().min(after.abs()) < 0.01 { 0.0 } else if before.abs() > after.abs() { before.asin() / long } else { after.asin() / long };
            far += long;
            // 층계참의 수문보다 위의 물은 문 위의 것이고, 아래는 두 수문의 것이다.
            Reach { ends: [high, low], bend: own, far: far - long, low: high.y < 22.25 }
        })
        .collect()
});

/// 수문이 `open`만큼 열렸을 때 곁의 등불. 열리기 시작하면 꺼지고 다 열릴 무렵 다시 붙는다.
fn relit(open: f32) -> f32 {
    (1.0 - open * 8.0).max((open - 0.75) * 4.0).clamp(0.0, 1.0)
}

/// 물과 등불과 공기.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let (low, high) = (dry(&world.level, LOW), dry(&world.level, HIGH));
    let v = |x: f32, y: f32, z: f32| on(x, y, z);
    // 물이 끊기면 윗물부터 빠진다. `far`는 수문에서 달려온 길이의 몫이다.
    let left = |dry: f32, far: f32| (1.0 - (dry * 2.2 - far * 1.2).clamp(0.0, 1.0)).powi(2);
    let split = REACHES.iter().find(|r| r.low).map_or(0.0, |r| r.far);
    let end = REACHES.last().map_or(1.0, |r| r.far);
    let wet = |far: f32| {
        let above = left(high, far / end);
        if far < split { above } else { above * left(low, (far - split) / (end - split)) }
    };

    for r in REACHES.iter() {
        // 마른 뒤에도 돌 틈에는 얇은 물이 남는다.
        let steep = (r.ends[0].y - r.ends[1].y) / r.ends[0].distance(r.ends[1]);
        let color = if steep > 0.3 { FOAM } else { MURK };
        let up = Vec3::Y * if steep > 0.3 { DEEP * 2.2 } else { DEEP };
        flow(out, r.ends.map(|p| p + up), HALF * 2.0, r.bend, r.far, (color, 0.16 + 0.74 * wet(r.far)));
    }

    // 둑과 턱을 넘는 물.
    let nearest = |at: Vec3| REACHES.iter().min_by(|a, b| a.ends[0].distance(at).total_cmp(&b.ends[0].distance(at))).map_or(0.0, |r| r.far);
    for (n, (foot, tall, way)) in steps().into_iter().enumerate() {
        let far = nearest(foot);
        let strength = 0.95 * wet(far);
        // 윗길의 물이 턱을 넘어 떨어지는 데까지.
        flow(out, [foot + way * 0.02 + Vec3::Y * (tall + DEEP), foot - way * 0.42 + Vec3::Y * (tall + DEEP - 0.05)], HALF * 2.0, 0.0, far, (FOAM, strength));
        for layer in 0..2 {
            let off = 0.34 + 0.12 * layer as f32;
            fall(out, foot - way * off + Vec3::Y * (tall + DEEP - 0.04), -way, [4.6 - 0.9 * layer as f32, tall + DEEP], far + layer as f32 * 40.0, strength * [0.75, 0.6][layer]);
        }
        let side = way.cross(Vec3::Y);
        for k in 0..6u32 {
            let p = (time * 1.3 + random(k + n as u32 * 9)).fract();
            mist(out, foot - way * 0.6 + side * (k as f32 - 2.5) * 0.8 + Vec3::Y * 0.25, 1.1, 0.5 * strength, (k + n as u32 * 20, p));
        }
    }

    // 돌계단을 쏟아져 내리는 물. 위쪽은 사람이 버티지 못할 만큼 두껍고 희다.
    let rush = wet(split);
    for layer in 0..5 {
        // 단마다 부서져 겹겹이 다른 빠르기로 구르는 것처럼 보이게, 결의 자리와 두께를 달리해 쌓는다.
        let n = layer as f32;
        let up = Vec3::Y * (DEEP + 0.17 * n);
        let foot = 0.55 * n - 0.35;
        flow(out, [v(30.0, 22.2, 4.7) + up, v(30.0, 20.0 + foot.max(-0.1) * 2.2 / 4.5, foot) + up], 4.75 - 0.22 * n, 0.0, split + 17.0 * n - time * 1.1 * n, (FOAM, rush));
    }
    for k in 0..34u32 {
        let luck = |i: u32| random(k * 7 + i + 400);
        let p = (time * (0.9 + 0.6 * luck(0)) + luck(1)).fract();
        // 거품은 계단을 타고 구르다가 발치에서 크게 인다.
        let z = if k < 20 { 4.4 - 4.2 * p } else { 0.9 - 2.0 * p * luck(2) };
        let size = if k < 20 { 1.0 } else { 1.8 };
        mist(out, v(27.9 + 4.2 * luck(3), 20.0 + z.max(0.0) * 0.49 + 0.45 + 0.5 * (p * PI).sin(), z), size, 0.8 * rush, (k, p));
    }

    // 수문이 들리면 층계참의 물이 옆으로 꺾여 이무깃돌로 빠진다.
    for k in 0..3 {
        let n = k as f32;
        flow(out, [v(28.4 + 1.1 * n, 22.26 + DEEP + 0.02 * n, 6.9 - 0.25 * n), v(32.5, 22.14 + DEEP, 6.05)], 1.7 - 0.3 * n, 0.0, split + 9.0 * n, (FOAM, 0.8 * low * left(high, 0.0)));
    }

    // 문 위의 큰 짐승은 늘 물통을 채운다. 물통은 앞턱을 넘거나, 수문이 들리면 서쪽의 이무깃돌로 빠진다.
    spout(out, (v(-18.0, 41.62, 3.2), Vec3::NEG_Z), 0.9, (0.9, 7.4), time * 0.8, 60);
    for (way, strength) in [(1.0, 1.0 - high), (-1.0, high)] {
        flow(out, [v(-15.6 - 3.8 * way, 34.22 - 0.18 * high, 3.75), v(-15.6 + 3.8 * way, 34.22 - 0.18 * high, 3.75)], 1.5, 0.0, 0.0, (MURK, 0.9 * strength));
    }
    let veil = 1.0 - (high * 1.6).min(1.0);
    for (k, (x, wide, z)) in [(-14.0, 3.9, 1.98), (-14.7, 2.4, 1.92), (-13.2, 2.2, 1.86), (-14.0, 3.2, 1.80)].into_iter().enumerate() {
        // 끊긴 물막은 위에서부터 내려앉는다.
        let top = 30.0 + 4.42 * (1.0 - (high * 1.6 - 0.1 * k as f32).clamp(0.0, 1.0));
        fall(out, v(x, top, z), Vec3::NEG_Z, [wide, top - 30.0], k as f32 * 23.0, 0.62 * veil.sqrt());
    }
    for k in 0..12u32 {
        let luck = |i: u32| random(k * 7 + i + 800);
        let p = (time * (0.8 + 0.5 * luck(0)) + luck(1)).fract();
        mist(out, v(-16.2 + 4.4 * luck(2), 30.3 + 0.8 * p, 2.0 - 1.6 * luck(3) * p), 1.7, 0.55 * veil, (k + 90, p));
    }
    // 물막에 번지는 문 안의 불빛. 처음 선 자리에서도 켜진 문으로 보인다.
    let glow = hex(0xffa850);
    for (y, size, power) in [(31.3, 3.6, 0.55), (32.4, 6.5, 0.30)] {
        fx::sprite(out, v(-14.0, y, 1.7), size, (glow, power * (0.93 + 0.07 * (time * 2.3).sin()) * veil), (0, 0.0, 0.0));
    }
    for (n, (strength, size)) in [(low * wet(0.0).max(1.0 - high), 0.75), (high, 1.15)].into_iter().enumerate() {
        let (mouth, way) = MOUTHS[n];
        spout(out, (AXIS + mouth, way), strength, (size, 26.0), time, 30 + n as u32 * 11);
    }

    let flames: Vec<Vec3> = LAMPS.iter().map(|at| AXIS + *at + FLAME).collect();
    for (n, at) in flames.iter().enumerate() {
        // 바퀴를 돌린 바람에 꺼졌다가, 아무도 손대지 않아도 저절로 다시 붙는다.
        let lit = relit(if n == 0 { low } else { high });
        worn::fire(out, *at - Vec3::Y * 0.05, 0.22, lit, time, n as u32 * 7);
        out.push(instance(VilLampGlass, *at - FLAME, Quat::from_rotation_y(LAMPS[n].x), Vec3::ONE, (hex(0xffb060) * (0.04 + 1.56 * lit)).extend(1.0), GLOW));
    }
    roof_air::air(out, world, time, t, &[], &flames);
    roof_air::drips(out, world, time, &DRIPS);
}

/// 물이 듣는 돌턱의 바깥 밑.
static DRIPS: LazyLock<Vec<[Vec3; 2]>> = LazyLock::new(|| {
    let roads: Vec<Vec3> = lanes().map(|(e, _)| e[0].midpoint(e[1])).collect();
    lips()
        .map(|[a, b]| {
            let middle = a.midpoint(b);
            let road = roads.iter().copied().min_by(|p, q| p.distance(middle).total_cmp(&q.distance(middle))).unwrap_or(middle);
            let away = (middle - road).with_y(0.0).normalize_or_zero() * 0.3 - Vec3::Y * 0.6;
            [a + away, b + away]
        })
        .collect()
});

#[cfg(test)]
mod tests {
    use super::*;

    /// 물자락은 문 앞에서 아래층 끝까지 이어지고, 둑과 턱에서만 끊겨 떨어진다. 결의 길이도 끊기지 않는다.
    #[test]
    fn the_water_runs_unbroken_from_the_door() {
        let drops = REACHES.windows(2).filter(|p| p[0].ends[1].distance(p[1].ends[0]) > 0.3).count();
        assert_eq!(drops, steps().len());
        for p in REACHES.windows(2) {
            let gap = p[0].ends[1] - p[1].ends[0];
            assert!(gap.with_y(0.0).length() < 0.3 && gap.y > -0.01, "{gap}");
            assert!((p[0].far + p[0].ends[0].distance(p[0].ends[1]) - p[1].far).abs() < 1e-3);
        }
        // 셰이더에 넘기는 굽은 정도와 길이의 한계다.
        assert!(REACHES.iter().all(|r| r.bend.abs() < 0.24 && r.far < 256.0));
        assert!([UPPER, LOWER].iter().all(|r| REACHES.iter().any(|x| (x.bend.abs() - 1.0 / r).abs() < 0.003)));
    }
}
