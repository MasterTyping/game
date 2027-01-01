//! 방5 "밑둥"의 모습. 자리와 규칙은 `sim::keep::foot`과 옛 `heart::isles`, 모형은 `assets/scans/kee_foot.py`가 정한다. 싸움이 세우는 턱도 여기서 그린다.
//!
//! 네 자리는 저마다 다른 해에 무너진 데다: 바람에 쓰러진 거중기의 회전 받침, 불탄 마루, 물막이가 터진 물길, 물에 잠겨 있던 주춧돌 둘레의 고리.
//! 다리는 천장에 매단 것이 내려오고, 널이 앉아야 다리목의 차단목이 들린다.

use std::f32::consts::{FRAC_PI_2, TAU};

use glam::{Quat, Vec3};
use sim::World;
use sim::heart::isles::{FIRE, FIRE_HALF, GATE, RING, ROCKS, SHORE, TILE, WATER, WATER_HALF, WIND, menhirs};
use sim::keep::duel::LINED;
use sim::keep::foot::{ASIDE, BARS, BED, CISTERN, CRACK, DECKS, FUNNEL, GANG, HAUL, HOIST, KINDLE, LAND, LIGHTS, LOWER, PAN, PLUNGE, SEAT, SLUNG, bridges, pan};
use sim::keep::{AXIS, FOOT, around, turn};
use sim::level::Switch;

use super::{AMBER, EMBER, paved};
use crate::glass::{along, beam, boards, facing, rail};
use crate::hall::{Lamp, Mood};
use crate::models::{hex, instance, random};
use crate::render::{GLOW, Instance, PLAIN};
use crate::roof::{gutter, put};
use crate::shapes::Shape::{self, *};
use crate::sound::{BELL, IRON, Note, TAIKO, WIND as HISS, WOOD};
use crate::{devices, fx};

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[
    (FooSpur, "FooSpur"),
    (FooPillar, "FooPillar"),
    (FooBank0, "FooBank0"),
    (FooBank1, "FooBank1"),
    (FooTurn0, "FooTurn0"),
    (FooTurn1, "FooTurn1"),
    (FooHub, "FooHub"),
    (FooChar0, "FooChar0"),
    (FooChar1, "FooChar1"),
    (FooChar2, "FooChar2"),
    (FooUnder, "FooUnder"),
    (FooBurnt, "FooBurnt"),
    (FooRace0, "FooRace0"),
    (FooRace1, "FooRace1"),
    (FooWeir, "FooWeir"),
    (FooRock, "FooRock"),
    (FooRing0, "FooRing0"),
    (FooRing1, "FooRing1"),
    (FooColumn, "FooColumn"),
    (FooKeystone, "FooKeystone"),
    (FooBucket, "FooBucket"),
];

/// 물낯.
const WET: f32 = -4.0;
/// 줄과 사슬이 걸린 천장의 높이.
const TOP: f32 = 21.0;
/// 저수조의 기둥이 선 자리의 반지름과 각. 싸움의 화면이 지나지 않는 데다.
const PILLARS: [[f32; 2]; 11] = [[55.0, 88.0], [55.0, 70.0], [56.5, 104.0], [55.0, 1.0], [52.0, 345.0], [55.0, 326.0], [55.0, 236.0], [50.0, 220.0], [55.0, 205.0], [57.0, 252.0], [56.0, 16.0]];
/// 움직이지 않는 것.
pub fn decor(out: &mut Vec<Instance>) {
    let c = AXIS[FOOT];
    let at = c + SHORE[0];
    paved(out, &[at - Vec3::X * SHORE[1].x, at + Vec3::X * SHORE[1].x], SHORE[1].z);
    skirt(out, at, [SHORE[1].x, SHORE[1].z], [true, true, false, true], 1.0);
    for (from, to) in [([-5.0, 5.3], [5.0, 5.3]), ([-5.0, -5.3], [-3.4, -5.3])] {
        rail(out, &[at + Vec3::new(from[0], 0.0, from[1]), at + Vec3::new(to[0], 0.0, to[1])]);
    }
    for k in 0..8 {
        put(out, FooHub, c + WIND, turn(45.0 * k as f32), Vec3::ONE);
    }
    // 바람 터에서 부러져 나간 거중기의 팔. 저수조의 벽에 걸렸고 끝의 사슬은 물에 잠겼다.
    let [root, tip] = [Vec3::new(-43.0, -4.6, -32.0), Vec3::new(-30.0, 7.5, -53.5)].map(|p| c + p);
    let side = (tip - root).with_y(0.0).normalize().cross(Vec3::Y) * 0.8;
    for s in [-1.0, 1.0] {
        beam(out, root + side * s, tip + side * s * 0.4, 1.9);
    }
    for k in 0..9 {
        let p = |k: f32, s: f32| root.lerp(tip, k / 9.0) + side * s * (1.0 - 0.6 * k / 9.0);
        beam(out, p(k as f32, -1.0), p(k as f32 + 1.0, 1.0), 0.7);
    }
    devices::cord(out, CordChain, tip - (tip - root) * 0.03, (tip - (tip - root) * 0.03).with_y(c.y - 5.0), 2.4);
    // 다리마다의 버팀틀. 널이 내려오기 전부터 물속에 서서 다음 길을 짚는다.
    for (n, road) in spans() {
        if n == 5 {
            continue;
        }
        let half = wide(n);
        for (at, dir) in along(&road, 5.4) {
            let side = dir.cross(Vec3::Y) * (half - 0.5);
            let foot = |s: f32| (at + side * s * 1.25).with_y(c.y + BED);
            for s in [-1.0, 1.0] {
                beam(out, foot(s), at + side * s - Vec3::Y * 0.62, 1.15);
            }
            beam(out, at - side * 1.15 - Vec3::Y * 0.72, at + side * 1.15 - Vec3::Y * 0.72, 1.1);
            beam(out, foot(-1.0) + Vec3::Y * 1.8, at + side - Vec3::Y * 1.0, 0.6);
        }
    }
    // 다리목의 문턱. 물에 박은 네 기둥이 널을 받치고, 바깥의 둘이 높이 솟아 차단목을 문다.
    for (at, dir, half) in BARS.into_iter().take(3).map(|(at, dir, half)| (c + at, dir, half)) {
        let side = dir.cross(Vec3::Y);
        boards(out, &[at - side * half, at + side * half], 0.26);
        for s in [-1.0, 1.0] {
            let post = at + side * s * (half + 0.1);
            beam(out, post.with_y(c.y + BED), post + Vec3::Y * 1.5, 1.25);
            beam(out, (post - side * s * 1.9).with_y(c.y + BED), post - side * s * 1.9 - Vec3::Y * 0.4, 1.0);
            beam(out, post - Vec3::Y * 2.6, post - side * s * 1.9 - Vec3::Y * 0.6, 0.7);
        }
    }
    put(out, FooKeystone, c, Quat::IDENTITY, Vec3::ONE);
    // 잠긴 기둥마다 둘러 박은 말뚝 틀. 기둥이 물속에 서 있다는 것을 알리고, 올라온 고리의 밑을 받친다.
    for at in menhirs().map(|at| c + at) {
        let spot = |k: usize, y: f32| at + turn(60.0 * k as f32 + 12.0) * Vec3::X * 1.75 + Vec3::Y * y;
        for k in 0..6 {
            beam(out, spot(k, BED), spot(k, -2.15 - 0.25 * random(k as u32 + 70)), 1.25);
            beam(out, spot(k, -2.75), spot(k + 1, -2.75), 1.0);
            beam(out, spot(k, -3.9), spot(k + 1, -3.9), 0.9);
        }
    }
    // 거중기의 굵은 밧줄 끝에 매달린 도르래. 돌을 기다린다.
    let block = c + Vec3::Y * 5.55;
    put(out, PorSheave, block, turn(28.0), Vec3::splat(1.15));
    for s in [-1.0, 1.0] {
        let cheek = block + turn(28.0) * Vec3::X * 0.34 * s;
        beam(out, cheek - Vec3::Y * 0.75, cheek + Vec3::Y * 0.85, 1.0);
    }
    for y in [-0.66, 0.78] {
        let bolt = turn(28.0) * Vec3::X * 0.5;
        beam(out, block + Vec3::Y * y - bolt, block + Vec3::Y * y + bolt, 0.9);
    }
    for x in [-0.95, -2.55] {
        beam(out, c + Vec3::new(x, -3.6, 0.0), c + Vec3::new(x, 0.1, 0.0), 1.1);
    }
    // 불탄 집의 뼈대는 마루의 북쪽과 동쪽 바깥에 남았다.
    for (x, z, a, size) in [(22.0, -38.3, 0.0, 1.0), (40.0, -38.5, 180.0, 1.15), (46.2, -28.0, 90.0, 1.0), (46.3, -14.5, 270.0, 0.85)] {
        let at = c + Vec3::new(x, 0.0, z);
        put(out, FooBurnt, at, turn(a), Vec3::splat(size));
        // 앞뒤가 다 보이는 기초라 두 낯을 등지게 세운다.
        for (s, flip) in [(-1.0, 0.0), (1.0, 0.0), (-1.0, 180.0), (1.0, 180.0)] {
            sooted(out, FooUnder, at + turn(a) * Vec3::X * s * 3.5 - Vec3::Y * 0.5 + turn(a + flip) * Vec3::Z * 0.45, turn(a + flip), Vec3::ONE, 0.55);
        }
    }
    // 산에서 물을 끌어오던 홈통. 벽을 뚫고 나와 터진 물막이 뒤로 쏟는다.
    for k in 0..2 {
        let at = trough() + Vec3::X * 14.2 * k as f32;
        put(out, CasTrough, at, Quat::IDENTITY, Vec3::ONE);
    }
    for x in [34.6, 41.5, 48.4] {
        for z in [-1.5, 1.5] {
            beam(out, c + Vec3::new(x, BED, WATER.z + z * 1.3), c + Vec3::new(x, 1.5, WATER.z + z), 1.2);
        }
        beam(out, c + Vec3::new(x, 1.45, WATER.z - 2.0), c + Vec3::new(x, 1.45, WATER.z + 2.0), 1.1);
    }
    // 작업등의 장대
    for at in LIGHTS.iter().flatten().map(|&p| c + p) {
        let arm = (center(at) - at).with_y(0.0).normalize();
        beam(out, at.with_y(c.y + BED), at + Vec3::Y * 0.5, 1.35);
        for s in [-1.0, 1.0] {
            beam(out, (at + arm.cross(Vec3::Y) * s * 1.7).with_y(c.y + BED), at - Vec3::Y * 4.0, 0.8);
        }
        beam(out, at - Vec3::Y * 1.3, at + arm * 1.5 + Vec3::Y * 0.1, 0.7);
        beam(out, at - arm * 0.5 + Vec3::Y * 0.15, at + arm * 1.9 + Vec3::Y * 0.15, 0.8);
        put(out, KeeAmber, hung(at), facing(arm), Vec3::ONE);
    }
}

/// 작업등이 선 자리가 보는 데.
fn center(at: Vec3) -> Vec3 {
    let c = AXIS[FOOT];
    let n = LIGHTS.iter().position(|l| l.iter().any(|&p| p.distance(at - c) < 0.1)).expect("작업등의 자리다");
    c + [WIND, FIRE, WATER, Vec3::ZERO][n]
}

/// 장대의 팔 끝에 `KeeAmber`가 박힌 자리.
fn hung(at: Vec3) -> Vec3 {
    at + (center(at) - at).with_y(0.0).normalize() * 1.0 + Vec3::Y * 0.05
}

/// 홈통 모형의 원점.
fn trough() -> Vec3 {
    AXIS[FOOT] + Vec3::new(32.2 - 8.6, 1.9, WATER.z)
}

/// 다리마다의 번호와 길. 널은 긴 쪽을 따라 간다.
fn spans() -> impl Iterator<Item = (usize, [Vec3; 2])> {
    bridges().into_iter().enumerate().map(|(n, ([west, east], [north, south], _))| {
        let (x, z) = ((west + east) / 2.0, (north + south) / 2.0);
        let road = if east - west > south - north { [Vec3::new(west, 0.0, z), Vec3::new(east, 0.0, z)] } else { [Vec3::new(x, 0.0, north), Vec3::new(x, 0.0, south)] };
        (n, road.map(|p| AXIS[FOOT] + p))
    })
}

/// 다리의 반폭.
fn wide(n: usize) -> f32 {
    let ([west, east], [north, south], _) = &bridges()[n];
    (east - west).min(south - north) / 2.0
}

/// 네모난 터의 밑을 두른 기초벽. 쪽은 북, 남, 서, 동이다.
fn skirt(out: &mut Vec<Instance>, mid: Vec3, [x, z]: [f32; 2], sides: [bool; 4], tint: f32) {
    for (n, (away, along, far, long)) in [(Vec3::NEG_Z, Vec3::X, z, x), (Vec3::Z, Vec3::X, z, x), (Vec3::NEG_X, Vec3::Z, x, z), (Vec3::X, Vec3::Z, x, z)].into_iter().enumerate() {
        if sides[n] {
            let count = (2.0 * long / 7.0).round().max(1.0);
            for k in 0..count as u32 {
                let off = long * ((2 * k + 1) as f32 / count - 1.0);
                sooted(out, FooUnder, mid + away * (far - 0.35) + along * off, facing(away), Vec3::new(2.0 * long / count / 7.0, 1.0, 1.0), tint);
            }
        }
    }
}

/// 빛깔을 눌러 놓은 모형. 1이면 제 빛깔이다.
fn sooted(out: &mut Vec<Instance>, shape: Shape, at: Vec3, rot: Quat, size: Vec3, tint: f32) {
    out.push(instance(shape, at, rot, size, Vec3::splat(tint).extend(1.0), PLAIN));
}

/// 매 프레임 그리는 장치.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let c = AXIS[FOOT];
    let floor = world.level.floor.as_ref().expect("층 안이다");
    let pieces = &floor.stage.pieces;
    for (n, piece) in pieces.iter().enumerate() {
        let (rot, off) = piece.place();
        if n >= DECKS && n < DECKS + ASIDE.len() {
            deck(out, n - DECKS, (piece.part, floor.fort.foot.reeled[n - DECKS]), floor.stage.phase < piece.phases.end, piece.strain(), time);
            continue;
        }
        // 잠겨 있는 고리는 물낯 밑에서도 그린다. 가라앉은 것은 물속에서 사라진다.
        if piece.part >= 1.0 && n < DECKS - 4 {
            continue;
        }
        // 쐐기가 빠지면 떨다가 한쪽으로 기울며 잠긴다.
        let shake = Vec3::new((time * 47.0 + n as f32).sin(), (time * 61.0).sin(), (time * 53.0).cos()) * 0.035 * piece.strain();
        let sunk = if n < DECKS - 4 { piece.part } else { 0.0 };
        let lean = |axis: Vec3| Quat::from_axis_angle(axis, 1.1 * sunk.sqrt().min(0.5));
        let off = off + shake;
        match n {
            0..8 => {
                let turn = turn(45.0 * n as f32 + 11.25);
                let axis = rot * turn * Vec3::Z;
                let hinge = c + WIND + rot * turn * Vec3::X * 9.0;
                put(out, if n % 3 == 1 { FooTurn1 } else { FooTurn0 }, hinge + off + lean(-axis) * (c + WIND - hinge), lean(-axis) * rot * turn, Vec3::ONE);
            }
            8 => burnt(out, c + FIRE + off, lean(Vec3::X)),
            9 => race(out, c + WATER + off, lean(Vec3::Z), time, (1.0 - 3.0 * piece.part).max(0.0) * (1.0 - piece.strain() * 0.5)),
            10..14 => {
                let k = n - 10;
                for j in 0..2 {
                    put(out, [FooRing0, FooRing1][j], c + off, turn(90.0 * k as f32 + 11.25 + 45.0 * j as f32), Vec3::ONE);
                }
                let at = c + menhirs().nth(k).expect("기둥은 넷이다");
                put(out, FooColumn, at + off, turn(37.0 * k as f32), Vec3::ONE);
                // 고리를 물에서 끌어 올린 사슬. 천장의 들보에서 기둥의 쇠집게를 물고 있다.
                devices::cord(out, CordChain, at + off + Vec3::Y * 7.0, at + Vec3::Y * TOP, 2.2);
            }
            _ => {
                let at = c + GATE[0] + off;
                // 동쪽 단과, 고리에서 거기로 건너는 돌
                paved(out, &[at - Vec3::X * (GATE[1].x + 1.5), at + Vec3::X * GATE[1].x], GATE[1].z);
                skirt(out, at, [GATE[1].x, GATE[1].z], [true, true, false, true], 1.0);
            }
        }
    }
    for n in 0..BARS.len() {
        // 두레박 앞의 것은 단에 실려 물에서 올라온다.
        let off = if n == 3 { pieces[DECKS + 5].place().1 } else { Vec3::ZERO };
        bar(out, n, off, floor.fort.foot.open[n]);
    }
    for (at, rot, lit) in guides(floor) {
        put(out, KeeAmber, at, rot, Vec3::ONE);
        out.push(instance(KeeAmberGlass, at, rot, Vec3::ONE, (hex(EMBER) * (0.05 + 2.55 * lit)).extend(1.0), GLOW));
        if lit > 0.0 {
            fx::sprite(out, at + rot * AMBER, 3.2, (hex(EMBER), 0.5 * lit), (0, 0.0, 0.0));
        }
        // 등을 문 말뚝
        let foot = at - rot * Vec3::Z * 0.06;
        beam(out, foot - Vec3::Y * 2.9, foot + Vec3::Y * 0.3, 0.75);
    }
    bucket(out, pan(floor, t), floor.fort.foot.bucket);
    for (n, pair) in LIGHTS.iter().enumerate() {
        let lit = floor.fort.foot.lit[n];
        for at in pair.map(|p| c + p) {
            let (foot, rot) = (hung(at), facing((center(at) - at).with_y(0.0)));
            out.push(instance(KeeAmberGlass, foot, rot, Vec3::ONE, (hex(EMBER) * (0.05 + 2.55 * lit)).extend(1.0), GLOW));
            if lit > 0.0 {
                fx::sprite(out, foot + rot * AMBER, 4.6, (hex(EMBER), 0.6 * lit), (0, 0.0, 0.0));
            }
        }
    }
    sills(out, floor);
}

/// 다리가 기다리는 데에서 지금 내려온 자리까지.
fn slung(n: usize, part: f32) -> Vec3 {
    (Vec3::Y * SLUNG + Vec3::X * ASIDE[n]) * part
}

/// 차단목. 한쪽 기둥에 꿴 긴 장대이고, 꼬리의 돌추가 널이 앉은 뒤 장대를 세운다.
fn bar(out: &mut Vec<Instance>, n: usize, off: Vec3, open: f32) {
    let (at, dir, half) = BARS[n];
    let at = AXIS[FOOT] + at + off;
    let side = dir.cross(Vec3::Y);
    let pin = at - side * (half + 0.1) + Vec3::Y * 1.05 - dir * 0.2;
    let soft = open * open * (3.0 - 2.0 * open);
    let way = Quat::from_axis_angle(side.cross(Vec3::Y), FRAC_PI_2 * 0.94 * soft) * side;
    let up = way.cross(side.cross(Vec3::Y)) * -1.0;
    let tip = 2.0 * half + 0.35;
    beam(out, pin - way * 1.3, pin + way * tip, 0.85);
    beam(out, pin + way * 0.5 - up * 0.5, pin + way * (tip - 0.3) - up * 0.5, 0.55);
    for k in 0..6 {
        let on = pin + way * (0.5 + (tip - 0.8) * k as f32 / 5.0);
        beam(out, on - up * 0.72, on + up * 0.1, 0.42);
    }
    // 줄로 동여맨 돌추
    put(out, FooRock, pin - way * 1.15 - Vec3::Y * 0.42, Quat::from_rotation_y(n as f32), Vec3::new(0.26, 0.15, 0.26));
    devices::cord(out, CordRope, pin - way * 1.15 - Vec3::Y * 0.45, pin - way * 1.15 + Vec3::Y * 0.1, 1.6);
    if n == 3 {
        // 단 위에 선 것은 제 기둥을 싣고 다닌다.
        for s in [-1.0, 1.0] {
            beam(out, at + side * s * (half + 0.1) - Vec3::Y * 0.3, at + side * s * (half + 0.1) + Vec3::Y * 1.5, 1.1);
            // 두레박으로 모으는 난간
            let [from, to] = FUNNEL.map(|p| AXIS[FOOT] + off + p * Vec3::new(1.0, 1.0, s));
            for y in [0.55, 1.05] {
                beam(out, from + Vec3::Y * y, to + Vec3::Y * y, 0.6);
            }
            for k in 0..3 {
                let foot = from.lerp(to, k as f32 / 2.0);
                beam(out, foot - Vec3::Y * 0.3, foot + Vec3::Y * 1.2, 0.8);
            }
        }
    }
}

/// 지금 건널 다리의 먼 끝에, 긴 다리면 가운데에도 달려 함께 내려오는 등들: 자리와 보는 쪽과 켜진 정도.
fn guides(floor: &sim::castle::Floor) -> impl Iterator<Item = (Vec3, Quat, f32)> {
    spans().take(ASIDE.len()).skip(1).filter_map(|(n, road)| {
        let piece = &floor.stage.pieces[DECKS + n];
        // 셋째 다리만 남쪽에서 북쪽으로 건넌다. 넷째는 동쪽에서 서쪽이다.
        let far = if n == 3 || n == 4 { road[0] } else { road[1] };
        let dir = (road[1] - road[0]).normalize();
        let lit = if piece.part < 1.0 { 1.0 } else { 0.0 };
        (floor.stage.phase < piece.phases.end).then(move || [(-1.0, far), (1.0, far), (-1.0, road[0].midpoint(road[1])), (1.0, road[0].midpoint(road[1]))].into_iter().take(if road[0].distance(road[1]) > 20.0 { 4 } else { 2 }).map(move |(s, at)| {
            let side = dir.cross(Vec3::Y) * s;
            (at + slung(n, piece.part) + side * (wide(n) - 0.1) + Vec3::Y * 2.8, facing(-side), lit)
        }))
    }).flatten()
}

/// 천장에 매단 널다리. `part`가 1이면 매달려 있고 0이면 버팀틀에 앉았다. 앉으면 줄은 천장으로 걷혀 건너는 눈앞을 비운다. 제 단계가 지나면 가운데가 꺼져 물로 떨어진다. `ahead`는 아직 제 단계가 지나지 않은 다리다.
fn deck(out: &mut Vec<Instance>, n: usize, (part, reeled): (f32, f32), ahead: bool, strain: f32, time: f32) {
    let (_, road) = spans().nth(n).expect("다리의 번호다");
    let half = wide(n);
    let down = if ahead { slung(n, part) } else { Vec3::NEG_Y * 9.0 * part };
    let shake = Vec3::Y * 0.04 * strain * (time * 55.0).sin();
    let road = road.map(|p| p + down + shake);
    if !ahead && part >= 1.0 {
        return;
    }
    if !ahead && part > 0.0 {
        // 떨어지는 널은 가운데가 먼저 꺼진다.
        let mid = road[0].midpoint(road[1]) - Vec3::Y * 4.0 * part;
        boards(out, &[road[0], mid], half);
        boards(out, &[mid, road[1]], half);
        return;
    }
    boards(out, &road, half);
    if n == 0 {
        return;
    }
    let free = Vec3::Y * TOP * reeled * reeled;
    for (at, dir) in along(&road, 11.0) {
        let side = dir.cross(Vec3::Y) * (half - 0.15);
        for s in [-1.0, 1.0] {
            devices::cord(out, CordRope, at + side * s - Vec3::Y * 0.1 + free, (at + side * s * 0.9).with_y(AXIS[FOOT].y + TOP), 1.7);
        }
        beam(out, at - side * 1.1 - Vec3::Y * 0.3, at + side * 1.1 - Vec3::Y * 0.3, 0.9);
    }
}

/// 불탄 마루. 칸마다 숯이 된 널이 다르게 꺼졌고 둘레에 그을은 돌 턱이 남았다.
fn burnt(out: &mut Vec<Instance>, mid: Vec3, lean: Quat) {
    let on = |x: f32, y: f32, z: f32| mid + lean * Vec3::new(x, y, z);
    for x in 0..4u32 {
        for z in 0..4u32 {
            let luck = random(x * 7 + z * 13 + 41);
            let at = on(TILE * (2.0 * x as f32 - 3.0), 0.0, TILE * (2.0 * z as f32 - 3.0));
            // 불씨와 사람이 읽히게 숯의 검정을 재 빛으로 들어 올린다.
            sooted(out, [FooChar0, FooChar1, FooChar0, FooChar2][(x + z * 3) as usize % 4], at, lean * Quat::from_rotation_y((luck * 4.0).floor() * std::f32::consts::FRAC_PI_2), Vec3::ONE, 2.3);
        }
    }
    skirt(out, mid, [FIRE_HALF; 2], [true; 4], 0.5);
    // 낮은 담. 다리가 닿는 두 곳만 비었다.
    let far = FIRE_HALF - 0.35;
    for [a, b] in [[[-FIRE_HALF, -far], [FIRE_HALF, -far]], [[far, -FIRE_HALF], [far, FIRE_HALF]], [[-far, -FIRE_HALF], [-far, -4.5]], [[-far, 2.5], [-far, FIRE_HALF]], [[-FIRE_HALF, far], [-7.5, far]], [[-0.5, far], [FIRE_HALF, far]]] {
        for (n, (at, dir)) in along(&[on(a[0], 0.0, a[1]), on(b[0], 0.0, b[1])], 1.2).into_iter().enumerate() {
            let luck = random((at.x * 3.0 + at.z * 7.0).abs() as u32 + n as u32);
            sooted(out, if luck < 0.5 { KeeCurb0 } else { KeeCurb1 }, at, lean * facing(dir.cross(Vec3::Y)), Vec3::new(1.0, 0.62 + 0.22 * luck, 1.15), 0.42);
        }
    }
}

/// 물막이가 터진 물길. 동쪽의 터진 데로 들어온 물이 돌바닥을 쓸고 서쪽 끝에서 떨어진다.
fn race(out: &mut Vec<Instance>, mid: Vec3, lean: Quat, time: f32, flow: f32) {
    let on = |x: f32, y: f32, z: f32| mid + lean * Vec3::new(x, y, z);
    for x in 0..8u32 {
        for z in 0..3u32 {
            let flip = Quat::from_rotation_y(if (x + z) % 2 == 0 { 0.0 } else { std::f32::consts::PI });
            put(out, if (x * 2 + z) % 3 == 0 { FooRace1 } else { FooRace0 }, on(5.5 * x as f32 - 19.25, 0.0, 6.0 * z as f32 - 6.0), lean * flip, Vec3::ONE);
        }
    }
    skirt(out, mid, WATER_HALF.into(), [true; 4], 0.8);
    for (n, rock) in ROCKS.into_iter().enumerate() {
        put(out, FooRock, on(rock.x, rock.y, rock.z), lean * turn(130.0 * n as f32), Vec3::ONE);
    }
    put(out, FooWeir, on(WATER_HALF.x + 0.5, 0.0, 0.0), lean * facing(Vec3::NEG_X), Vec3::ONE);
    if flow <= 0.0 {
        return;
    }
    let along = -Vec3::X;
    // 얕은 물이라 바닥의 돌이 비친다. 결만 얹는다.
    for lane in 0..5 {
        let z = 3.5 * lane as f32 - 7.0;
        gutter::flow(out, [on(WATER_HALF.x, 0.06, z * 0.55), on(6.0, 0.06, z)], 3.8, 0.0, 9.0 * lane as f32, (0x6f8a90, 0.30 * flow));
        gutter::flow(out, [on(6.0, 0.06, z), on(-WATER_HALF.x, 0.06, z)], 3.8, 0.0, 9.0 * lane as f32 + 16.0, (0x6f8a90, 0.24 * flow));
        gutter::fall(out, on(-WATER_HALF.x - 0.12, 0.05, z), along, [3.5, 4.0], 7.0 * lane as f32, 0.55 * flow);
        for k in 0..2u32 {
            let seed = lane as u32 * 11 + k * 5 + 600;
            let part = (time * (0.4 + 0.2 * random(seed)) + random(seed + 1)).fract();
            gutter::mist(out, on(-WATER_HALF.x - 0.8, WET + 0.3 + 1.2 * part, z + 2.0 * random(seed + 2) - 1.0), 2.0, 0.30 * flow, (seed, part));
        }
    }
    // 홈통에서 쏟는 물
    let lip = trough() + Vec3::new(8.7, 0.62, 0.0);
    crate::glass::stream(out, [lip + Vec3::X * 26.0, lip], 3.0, 0.0, 0.0, 0.9);
    gutter::fall(out, lip, along, [2.9, 2.5], 3.0, 0.8 * flow);
    gutter::mist(out, lip - Vec3::new(0.8, 2.1, 0.0), 2.6, 0.35 * flow, (77, (time * 0.6).fract()));
}

/// 이기면 천장의 들창에서 내려와 사람을 싣고 오르는 두레박. `down`은 내려온 정도다.
fn bucket(out: &mut Vec<Instance>, foot: Vec3, soft: f32) {
    let top = foot.with_y(AXIS[FOOT].y + TOP);
    put(out, FooBucket, foot, Quat::IDENTITY, Vec3::ONE);
    boards(out, &GANG.map(|p| foot + p), PAN[0] - 0.2);
    devices::cord(out, CordRope, foot + Vec3::Y * 4.7, top, 3.0);
    // 짐판 밑에 매단 등이 타는 데를 비춘다.
    let lamp = foot + Vec3::new(0.0, 4.3, -0.95);
    put(out, KeeAmber, lamp, Quat::IDENTITY, Vec3::ONE);
    out.push(instance(KeeAmberGlass, lamp, Quat::IDENTITY, Vec3::ONE, (hex(EMBER) * (0.05 + 2.55 * soft)).extend(1.0), GLOW));
    if soft > 0.0 {
        fx::sprite(out, lamp + AMBER, 4.0, (hex(EMBER), 0.6 * soft), (0, 0.0, 0.0));
    }
}

/// 곱자가 그은 ㄱ자 먹줄과, 거기서 올라온 돌 턱.
pub fn sills(out: &mut Vec<Instance>, floor: &sim::castle::Floor) {
    for s in floor.fort.duel.sills.iter().flatten() {
        for (mid, half) in s.arms() {
            let way = s.turn * if half.x > half.z { Vec3::X } else { Vec3::Z };
            let long = half.x.max(half.z);
            let drawn = (s.ticks as f32 / LINED as f32 * 2.0).min(1.0);
            let ends = [mid - way * long, mid - way * long + way * 2.0 * long * drawn];
            let line = instance(Box, ends[0].midpoint(ends[1]) + Vec3::Y * 0.03, facing(way), Vec3::new(0.09, 0.02, ends[0].distance(ends[1]).max(0.01)), Vec3::splat(0.02).extend(1.0), PLAIN);
            out.push(line);
            if s.risen() > 0.0 {
                for (n, (at, dir)) in along(&[mid - way * long, mid + way * long], 1.2).into_iter().enumerate() {
                    put(out, if n % 2 == 0 { KeeCurb0 } else { KeeCurb1 }, at - Vec3::Y * (1.0 - s.risen()), facing(dir.cross(Vec3::Y)), Vec3::ONE);
                }
            }
        }
    }
}

/// 스위치 `s`에 딸린 이 방의 그림. `age`는 켜진 뒤의 틱이고 꺼져 있으면 없다.
pub fn gear(_: &mut Vec<Instance>, _: &World, _: &Switch, _: Option<f32>, _: f32) {}

/// 이 방의 장치가 바꾸는 빛. 매 프레임 불리고, 방의 날씨에서 처음 값이 온다.
pub fn mood(world: &World, t: f32, mood: &mut Mood, glows: &mut Vec<Lamp>) {
    let c = AXIS[FOOT];
    // 하늘이 없다. 푸르게 도는 빛을 누런 돌에 되비친 등불의 빛으로 바꾸고, 물의 어둠은 남긴다.
    mood.low = mood.low * 0.9 + Vec3::new(0.045, 0.032, 0.018);
    mood.high = mood.high * 0.85 + Vec3::new(0.075, 0.055, 0.032);
    let floor = world.level.floor.as_ref().expect("층 안이다");
    for (n, pair) in LIGHTS.iter().enumerate() {
        let lit = floor.fort.foot.lit[n];
        for at in pair.iter().map(|&p| c + p).filter(|_| lit > 0.0) {
            let toward = (center(at) - at).with_y(0.0).normalize();
            glows.push(Lamp { at: at + toward * 2.4 + Vec3::Y * 0.2, radius: 44.0, color: hex(EMBER).lerp(Vec3::ONE, 0.25) * [120.0, 120.0, 120.0, 75.0][n] * lit, seed: n as f32 * 2.0 + 1.0 });
        }
    }
    // 맨 밑의 작업등은 이 층 내내 켜져 있다.
    // 건널 다리의 등은 널과 함께 내려와 닿을 데를 먼저 비춘다.
    for (at, rot, lit) in guides(floor).filter(|g| g.2 > 0.0) {
        glows.push(Lamp { at: at + rot * (AMBER + Vec3::Z * 0.3), radius: 22.0, color: hex(EMBER) * 42.0 * lit, seed: 5.0 });
    }
    glows.push(Lamp { at: c + super::BOTTOM + Vec3::Y * 0.6, radius: 26.0, color: hex(EMBER) * 42.0, seed: 3.0 });
    let down = floor.fort.foot.bucket;
    if down > 0.0 {
        glows.push(Lamp { at: pan(floor, t) + Vec3::new(-0.6, 3.6, 0.0), radius: 14.0, color: hex(EMBER) * 26.0 * down, seed: 9.0 });
    }
}

/// 방의 구역 밖에 보이는 것. `decor`와 달리 방의 자리에서 잘리지 않는다. 갱과 밧줄과 맨 밑의 등은 `keep::surround`가 이미 그린다.
pub fn beyond(out: &mut Vec<Instance>) {
    let c = AXIS[FOOT];
    // 저수조를 두른 벽. 칸마다 조금씩 오목하고 이음에 버팀기둥이 섰다. 밑에는 무너진 돌과 개흙이 쌓여 물이 벽에 바로 닿지 않는다.
    const BAYS: usize = 33;
    let bay = 360.0 / BAYS as f32;
    for k in 0..BAYS {
        // 첫 칸이 문의 버팀벽 뒤다.
        let a = 180.0 + bay * k as f32;
        for n in 0..2 {
            let y = BED + 14.0 * n as f32;
            put(out, [KeeWall0, KeeWall1, KeeWall3, KeeWall2][(k * 3 + k / 5 + n * 2) % 4], c + around(CISTERN - 34.0, a, y), turn(a), Vec3::ONE);
            put(out, KeePier, c + around(CISTERN - 34.0, a + bay / 2.0, y), turn(a + bay / 2.0), Vec3::new(1.0, 1.0, 1.0));
        }
        put(out, if k * 5 % 7 < 4 { FooBank0 } else { FooBank1 }, c + around(CISTERN, a + 4.0, WET), turn(a + 4.0), Vec3::new(1.0, 1.0, if k % 2 == 0 { 1.05 } else { -1.05 }));
    }
    put(out, FooSpur, c + Vec3::new(-46.4, 0.0, 2.0), Quat::IDENTITY, Vec3::ONE);
    for [r, a] in PILLARS {
        put(out, FooPillar, c + around(r, a, 0.0), turn(a * 3.0), Vec3::new(1.1, 1.24, 1.1));
    }
    // 천장의 옛 마루. 바깥으로 갈수록 한 층씩 높아 싸움의 화면이 까치발에 걸리지 않는다.
    for (n, (size, y)) in [(0.58, 18.6), (0.82, 20.6), (1.15, 21.9), (1.60, 22.0), (2.05, 22.1)].into_iter().enumerate() {
        for k in 0..8 {
            put(out, KeeFloor, c + Vec3::Y * y, turn(45.0 * k as f32 + 90.0 * size), Vec3::new(size, if n == 0 { 1.0 } else { 0.5 }, size));
        }
    }
}

/// `Event::Cue(8 * 5 + n)`의 소리.
pub const SOUNDS: [super::Sound; 8] = [
    // 쐐기가 뽑히고 딛던 바닥이 갈라진다.
    (0.5, &[Note::new(&WOOD, 0.0, 0.12, 620.0, 380.0, 0.6), Note::new(&TAIKO, 0.05, 0.6, 64.0, 46.0, 0.8), Note::new(&WOOD, 0.14, 0.45, 150.0, 82.0, 0.6), Note::new(&HISS, 0.1, 0.6, 320.0, 160.0, 0.3)]),
    // 바닥이 물에 빠진다.
    (0.55, &[Note::new(&TAIKO, 0.0, 0.8, 58.0, 30.0, 1.0), Note::new(&HISS, 0.05, 0.9, 900.0, 240.0, 0.6), Note::new(&WOOD, 0.02, 0.3, 110.0, 70.0, 0.5)]),
    // 매단 줄이 풀려 도르래가 돌며 다리가 내려온다.
    (0.4, &[Note::new(&WOOD, 0.0, 0.3, 190.0, 150.0, 0.6), Note::new(&IRON, 0.10, 0.08, 420.0, 400.0, 0.4), Note::new(&IRON, 0.26, 0.08, 440.0, 420.0, 0.4), Note::new(&IRON, 0.42, 0.08, 410.0, 395.0, 0.4), Note::new(&IRON, 0.58, 0.08, 430.0, 410.0, 0.4), Note::new(&HISS, 0.0, 0.8, 260.0, 420.0, 0.3)]),
    // 널다리가 버팀틀에 앉는다.
    (0.6, &[Note::new(&TAIKO, 0.0, 0.5, 74.0, 42.0, 1.0), Note::new(&WOOD, 0.01, 0.3, 160.0, 96.0, 0.8), Note::new(&WOOD, 0.16, 0.3, 120.0, 84.0, 0.4)]),
    // 물에 잠겼던 고리가 사슬에 끌려 올라온다.
    (0.6, &[Note::new(&TAIKO, 0.0, 1.1, 40.0, 60.0, 0.8), Note::new(&HISS, 0.0, 1.2, 240.0, 700.0, 0.5), Note::new(&IRON, 0.1, 0.25, 210.0, 200.0, 0.5), Note::new(&IRON, 0.45, 0.25, 220.0, 205.0, 0.5), Note::new(&IRON, 0.8, 0.25, 215.0, 200.0, 0.5)]),
    // 작업등이 켜진다.
    (0.35, &[Note::new(&IRON, 0.0, 0.08, 760.0, 720.0, 0.5), Note::new(&HISS, 0.06, 0.5, 300.0, 900.0, 0.6), Note::new(&IRON, 0.12, 0.3, 392.0, 390.0, 0.3)]),
    // 두레박이 단에 닿는다.
    (0.45, &[Note::new(&WOOD, 0.0, 0.3, 140.0, 92.0, 0.9), Note::new(&TAIKO, 0.0, 0.35, 88.0, 56.0, 0.6), Note::new(&IRON, 0.08, 0.3, 330.0, 318.0, 0.4)]),
    // 줄이 팽팽해지며 두레박이 뜬다.
    (0.5, &[Note::new(&WOOD, 0.0, 0.35, 120.0, 170.0, 0.6), Note::new(&IRON, 0.14, 0.08, 410.0, 430.0, 0.4), Note::new(&IRON, 0.34, 0.08, 420.0, 440.0, 0.4), Note::new(&IRON, 0.54, 0.08, 430.0, 450.0, 0.4), Note::new(&HISS, 0.0, 0.8, 300.0, 460.0, 0.3)]),
];

/// `Event::Cue(8 * 5 + n)`이 난 자리에 피는 빛. `n`은 0에서 7까지다.
pub fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    let part = age / 54.0;
    if part >= 1.0 {
        return;
    }
    const DUST: Vec3 = Vec3::new(0.40, 0.35, 0.29);
    const SPRAY: Vec3 = Vec3::new(0.42, 0.50, 0.52);
    let around = |k: u32, count: f32| Quat::from_rotation_y((k as f32 + random(seed + k)) * std::f32::consts::TAU / count) * Vec3::X;
    match n + 8 * FOOT as u8 {
        CRACK => fx::rubble(out, at, age, (8, 0.2), 0x6a5040, seed),
        PLUNGE => for k in 0..12 {
            gutter::mist(out, at.with_y(AXIS[FOOT].y + WET + 0.4) + around(k, 12.0) * (1.5 + 6.0 * part.sqrt()) + Vec3::Y * 3.0 * part * (1.0 - part), 3.0, 0.5, (seed + k, part));
        },
        SEAT => for k in 0..10 {
            fx::puff(out, at + around(k, 10.0) * (2.0 + 2.6 * part.sqrt()) + Vec3::Y * 0.1, 1.1, DUST, (seed + k, part));
        },
        HAUL => for k in 0..16 {
            let edge = around(k, 16.0) * (RING[0] + 0.6);
            fx::puff(out, at + edge + Vec3::Y * (WET + 0.6 + 1.2 * part), 2.4, SPRAY, (seed + k, part));
        },
        KINDLE => fx::sparks(out, at - Vec3::Y * 0.5, age, (10, 2.5), seed),
        LAND | HOIST => for k in 0..8 {
            fx::puff(out, at + around(k, 8.0) * (1.8 + part), 0.8, DUST, (seed + k, part));
        },
        LOWER => fx::rubble(out, at + Vec3::Y * SLUNG, age, (6, 0.14), 0x6a5040, seed),
        _ => {}
    }
}

/// 그렝이와의 싸움이 알리는 일(`Event::Cue(48 + n)`)의 소리와 빛. G 갈래의 것이다.
pub const DUEL: [super::Sound; 8] = [
    // 곱자의 쇠 발이 돌을 내리친다.
    (0.6, &[Note::new(&TAIKO, 0.0, 0.5, 78.0, 44.0, 0.8), Note::new(&IRON, 0.0, 0.5, 620.0, 590.0, 0.5), Note::new(&WOOD, 0.02, 0.2, 140.0, 90.0, 0.5)]),
    // 쇠가 돌 위를 긁는다.
    (0.4, &[Note::new(&HISS, 0.0, 0.35, 1500.0, 2100.0, 0.5), Note::new(&HISS, 0.3, 0.35, 2000.0, 1400.0, 0.5), Note::new(&IRON, 0.0, 0.3, 940.0, 1010.0, 0.2), Note::new(&IRON, 0.3, 0.3, 1000.0, 920.0, 0.2)]),
    // 먹줄이 퉁겨진다. 팽.
    (0.5, &[Note::new(&WOOD, 0.0, 0.12, 420.0, 300.0, 0.6), Note::new(&BELL, 0.0, 0.5, 196.0, 185.0, 0.6), Note::new(&HISS, 0.0, 0.2, 1800.0, 700.0, 0.3)]),
    // 돌턱이 물을 머금고 밀려 올라온다.
    (0.5, &[Note::new(&TAIKO, 0.0, 0.7, 42.0, 58.0, 0.7), Note::new(&HISS, 0.0, 0.7, 220.0, 420.0, 0.5), Note::new(&WOOD, 0.45, 0.25, 96.0, 70.0, 0.5)]),
    // 온몸으로 턱을 들이받는다.
    (0.65, &[Note::new(&TAIKO, 0.0, 0.9, 66.0, 34.0, 1.0), Note::new(&WOOD, 0.02, 0.35, 120.0, 64.0, 0.7), Note::new(&IRON, 0.05, 0.4, 310.0, 280.0, 0.4), Note::new(&WOOD, 0.24, 0.3, 90.0, 58.0, 0.4)]),
    // 물림쇠가 떨어져 도르래가 멎는다.
    (0.5, &[Note::new(&IRON, 0.0, 0.18, 480.0, 450.0, 0.6), Note::new(&IRON, 0.11, 0.3, 360.0, 340.0, 0.6), Note::new(&WOOD, 0.12, 0.25, 130.0, 92.0, 0.5)]),
    // 덮개돌이 내려앉는다.
    (0.7, &[Note::new(&HISS, 0.0, 0.3, 900.0, 300.0, 0.3), Note::new(&TAIKO, 0.16, 1.2, 52.0, 28.0, 1.0), Note::new(&WOOD, 0.18, 0.5, 84.0, 48.0, 0.7), Note::new(&HISS, 0.3, 0.9, 260.0, 120.0, 0.3)]),
    // 짐에서 돌 하나가 풀려 나간다.
    (0.35, &[Note::new(&WOOD, 0.0, 0.2, 170.0, 120.0, 0.6), Note::new(&HISS, 0.03, 0.35, 380.0, 760.0, 0.4)]),
];

/// 그 일이 난 자리에서 튀는 돌조각과 먼지. 60틱 안에 걷힌다.
pub fn struck(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    use crate::greng::DUST;
    if age >= 50.0 {
        return;
    }
    // (먼지의 수, 퍼지는 거리, 먼지의 크기, 돌조각의 수와 크기, 불티의 수와 빠르기)
    let (puffs, far, size, chips, sparks) = match n {
        0 => (10, 2.4, 1.3, (9, 0.20), (14, 5.0)),
        1 => (5, 1.0, 0.9, (0, 0.0), (10, 3.5)),
        3 => (9, 1.6, 1.3, (6, 0.18), (0, 0.0)),
        4 => (14, 3.0, 1.9, (18, 0.30), (8, 5.0)),
        5 => (6, 1.0, 1.0, (4, 0.14), (12, 4.0)),
        6 => (20, 4.6, 2.4, (16, 0.32), (0, 0.0)),
        7 => (4, 0.8, 1.0, (4, 0.14), (0, 0.0)),
        // 먹줄의 먹가루는 줄을 따라 `greng::line`이 그린다.
        _ => return,
    };
    let p = age / 50.0;
    for k in 0..puffs {
        let luck = random(seed.wrapping_add(k * 13));
        let way = Quat::from_rotation_y((k as f32 + luck) * TAU / puffs as f32) * Vec3::X;
        let spot = at + way * far * (0.25 + 0.75 * luck) * (1.0 - (1.0 - p).powi(3)) + Vec3::Y * (0.2 + 0.9 * p * luck);
        fx::puff(out, spot, size * (0.8 + 0.4 * luck), hex(DUST), (seed.wrapping_add(k), p));
    }
    crate::greng::chips(out, at, age, chips, seed);
    fx::sparks(out, at, age, sparks, seed);
}

/// 사람이 디디는 이 방의 모형. 발밑에 그림이 있는지 재는 시험이 읽는다.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[FooTurn0, FooTurn1, FooChar0, FooChar1, FooChar2, FooRace0, FooRace1, FooRing0, FooRing1];

/// 길이 지나지만 `decor`에 발판이 없는 자리. 일부러 끊은 데와 `scene`이 그리는 움직이는 발판이다.
#[cfg(test)]
pub fn bare(_: Vec3) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::keep::foot::{DROWNED, field};
    use sim::level::Level;

    /// 네 자리의 그림이 규칙의 땅을 덮고, 다음 다리는 놓이기 전부터 머리 위에 매달려 보인다.
    #[test]
    fn every_ground_is_drawn_where_it_stands() {
        let level = Level::of(sim::castle::Place::Keep);
        let mut world = World::new(level);
        world.join(0);
        let mut out = vec![];
        scene(&mut out, &world, 0.0, 0.0);
        let many = |shapes: &[Shape]| out.iter().filter(|i| shapes.iter().any(|&s| s as u32 == i.shape)).count();
        assert_eq!([many(&[FooTurn0, FooTurn1]), many(&[FooChar0, FooChar1, FooChar2]), many(&[FooRace0, FooRace1]), many(&[FooRing0, FooRing1])], [8, 16, 24, 8]);
        let c = AXIS[FOOT];
        for mid in [Vec3::new(0.0, 0.0, -24.0), Vec3::new(27.0 + ASIDE[2], 0.0, 7.0)] {
            assert!(out.iter().any(|i| i.shape == GlaPlank0 as u32 && (i.model.w_axis.truncate() - c - mid - Vec3::Y * SLUNG).length() < 1.5), "{mid}");
        }
        // 내려오는 널과 타는 두레박은 그리는 자리가 규칙의 자리다.
        let floor = world.level.floor.as_mut().unwrap();
        (floor.stage.phase, floor.stage.pieces[DECKS + 1].part) = (3, 0.4);
        let mut out = vec![];
        scene(&mut out, &world, 0.0, 1.0);
        let floor = world.level.floor.as_ref().unwrap();
        let tall = floor.stage.pieces[DECKS + 1].place().1.y;
        assert!(out.iter().any(|i| i.shape == GlaPlank0 as u32 && (i.model.w_axis.y - c.y - tall).abs() < 0.05));
        assert!(out.iter().any(|i| i.shape == FooBucket as u32 && i.model.w_axis.truncate().distance(pan(floor, 1.0)) < 1e-3));
        // 잠긴 고리의 윗면은 물낯 밑이다.
        assert!(out.iter().filter(|i| i.shape == FooRing0 as u32).all(|i| i.model.w_axis.y - c.y < WET) && DROWNED > -WET);
        assert_eq!(field(8), 3);
    }
}
