//! 방 1 "되쌓는 계단"의 모습. 자리와 규칙은 `sim::steeple::stair`, 모형은 `assets/scans/ste_stair.py`가 정한다.
//!
//! 기둥은 세 번 덧대었다: 밑은 옛 돌, 가운데는 쇠띠로 묶은 통나무, 위는 볕뉘가 부목을 대고 밧줄로 감은 것이다.

use std::f32::consts::{FRAC_PI_2, TAU};

use glam::{Mat4, Quat, Vec3};
use sim::World;
use sim::camera::smooth;
use sim::level::{Level, Switch};
use sim::steeple::stair::{BRIDGED, CLEFT, CLIMB, COT, CROWN, DAVITS, HALF, HEART, HUNG, LONG, SKIRT, SPANDREL, SPARES, TOP, WALL, lamp as goal, out as way_out, panel};
use sim::steeple::{AXIS, STAIR, beside, lamps, polar, spot};
use sim::throne::organ::{BRIDGE, CASE, DEEP, SILL, stair_at};
use sim::throne::steps::{Lane, PART};

use super::{Hole, Sound, TIER, WICK, deck, floorboards, leaf, ring, rope, slab};
use crate::belfry::lamp;
use crate::devices::cord;
use crate::fx;
use crate::glass::{along, beam, facing};
use crate::hall::{Lamp, Mood};
use crate::models::{hex, random};
use crate::render::Instance;
use crate::roof::{FLAME, put};
use crate::shapes::Shape::{self, *};
use crate::sound::{CELLO, HARP, Note, TAIKO, WOOD};

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[
    (StePillar0, "StePillar0"),
    (StePillar1, "StePillar1"),
    (StePillar2, "StePillar2"),
    (SteBracket0, "SteBracket0"),
    (SteBracket1, "SteBracket1"),
    (StePanel0, "StePanel0"),
    (StePanel1, "StePanel1"),
    (SteSlot, "SteSlot"),
    (SteCathead, "SteCathead"),
    (SteCleft, "SteCleft"),
    (SteDrape, "SteDrape"),
    (SteSpares, "SteSpares"),
    (SteHeart, "SteHeart"),
    (SteShaft0, "SteShaft0"),
    (SteShaft1, "SteShaft1"),
    (SteShaft2, "SteShaft2"),
];

/// 디딤판 한 장. 바깥쪽에서도 이웃과 틈이 없게 길다.
const TREAD: [f32; 2] = [PART * 1.24, DEEP];
/// 맞줄의 팔이 디딤판보다 높은 만큼과 옆으로 비킨 만큼. 위를 도는 계단의 까치발 사이에 든다.
const ARM: [f32; 2] = [4.45, 0.72];
/// 팔 끝의 고리와 그 밑 도르래의 바퀴. `ste_stair.py`의 `cathead`와 `steeple.py`의 `sheave`다.
const RING: Vec3 = Vec3::new(0.0, -0.12, -0.95);
const WHEEL: f32 = 0.95;
/// 널을 놓고 난 줄을 기둥에 매어 두는 말뚝. 디딤판에서 잰 자리다.
const CLEAT: Vec3 = Vec3::new(ARM[1] + 0.25, 1.35, -0.16);
/// 지나온 널은 반 바퀴 위, 짝의 계단으로 곧장 달려 올라간다. 두 계단이 반 바퀴 어긋나 있어 꼭 그 위가 짝의 앞이다.
const OVER: f32 = PART * 16.0;
/// 도르래 줄의 굵기.
const LINE: f32 = 0.5;
/// 등의 줄이 걸린 들보의 높이.
const ROOF: f32 = CROWN + 17.0;
/// 벽에 친 돛베의 각과 장대의 높이.
const DRAPES: [[f32; 2]; 7] = [[74.0, 15.6], [124.0, 10.4], [205.0, 17.2], [262.0, 12.2], [318.0, 19.6], [350.0, 9.6], [60.0, 32.0]];

/// `from`부터 더한 것의 빛깔을 바꾼다. 같은 널과 벽이 되풀이돼 보이지 않게 저마다 다르다.
fn dye(out: &mut [Instance], tone: impl Fn(u32, Vec3) -> Vec3) {
    for (n, i) in out.iter_mut().enumerate() {
        i.color = tone(n as u32, i.model.w_axis.truncate()).extend(1.0);
    }
}

/// 널의 빛깔: 오래 밟힌 참나무, 비에 젖어 검은 것, 바랜 것, 그리고 드물게 볕뉘가 새로 갈아 끼운 밝은 것.
fn oak(seed: u32) -> Vec3 {
    let (luck, shade) = (random(seed * 17 + 5), 0.84 + 0.32 * random(seed * 29 + 11));
    let tone = if luck < 0.12 { Vec3::new(2.5, 2.0, 1.36) } else if luck < 0.34 { Vec3::new(1.00, 0.80, 0.60) } else if luck < 0.58 { Vec3::new(1.75, 1.46, 1.08) } else { Vec3::new(1.62, 1.24, 0.84) };
    tone * shade
}

/// 디딤판 한 장을 그린다. `seed`가 같으면 움직이는 동안에도 같은 널이다.
fn tread(out: &mut Vec<Instance>, at: Vec3, rot: Quat, size: [f32; 2], seed: u32) {
    let from = out.len();
    slab(out, at, rot, size);
    dye(&mut out[from..], |n, _| oak(seed * 7 + n));
}

/// 나선의 `s`에서 기둥의 낯과, +x가 오르는 쪽이고 +z가 기둥 쪽인 각도.
fn face(side: usize, s: f32) -> (Vec3, Quat) {
    let (at, c) = (stair_at(AXIS[STAIR], side, s).0, AXIS[STAIR]);
    (c.with_y(at.y) + (at - c).with_y(0.0).normalize() * CASE, panel(side, s).1)
}

/// 짝의 걸음이 놓는 널 하나.
struct Plank<'a> {
    lane: &'a Lane,
    /// 길에서 몇째 널인지와, 놓이는 계단과 거리.
    n: usize,
    side: usize,
    s: f32,
    /// 기둥의 구멍에서 밀려 나오는지. 아니면 세워 두었다 눕힌다.
    slides: bool,
}

/// 짝의 걸음이 놓는 널들. 기둥 속의 다리는 뺀다.
fn parts(level: &Level) -> Vec<Plank<'_>> {
    let lanes = &level.floor.as_ref().expect("층 안이다").throne.lanes;
    let here = lanes.iter().filter(|l| level.switches[l.switch].group == STAIR && l.rank != Some(7));
    here.flat_map(|lane| (0..lane.parts.len()).map(move |n| {
        let at = lane.parts[n].1;
        let (side, s) = (0..2).flat_map(|side| (0..(LONG / PART) as usize).map(move |k| (side, (k as f32 + 0.5) * PART))).min_by(|a, b| stair_at(AXIS[STAIR], a.0, a.1).0.distance(at).total_cmp(&stair_at(AXIS[STAIR], b.0, b.1).0.distance(at))).expect("나선의 널이다");
        Plank { lane, n, side, s, slides: lane.owner == 0 && at.y <= HEART }
    })).collect()
}

/// `p`보다 `by`만큼 앞선 데에서 기둥의 꼭 같은 쪽에 놓이는 짝의 널.
fn mate<'a, 'b>(all: &'b [Plank<'a>], p: &Plank, by: f32) -> Option<&'b Plank<'a>> {
    all.iter().find(|q| q.side != p.side && (q.s - p.s - by).abs() < 0.1)
}

/// 밑의 계단에서 `p`의 자리로 달려 올라가는 널. `lift`는 밑에서 들린 만큼, `v`는 올라온 만큼이다. 까치발에 걸리지 않게 계단 밖으로 비스듬히 매달려 오른다.
fn haul(from: (Vec3, Quat), to: (Vec3, Quat), lift: f32, v: f32) -> (Vec3, Quat) {
    let ease = |a: f32, b: f32| smooth(((v - a) / (b - a)).clamp(0.0, 1.0));
    let (away, up, home) = (ease(0.0, 0.25), ease(0.0, 0.7), ease(0.62, 1.0));
    let rot = from.1.slerp(to.1, up);
    let out = (to.1 * Vec3::NEG_Z).with_y(0.0).normalize();
    let at = from.0.lerp(to.0, up) + out * (2.9 * away).max(0.5 * lift) * (1.0 - home) + Vec3::Y * (1.5 * up).max(0.45 * lift) * (1.0 - home);
    (at, rot * Quat::from_rotation_x(-(1.2 * away).max(0.22 * lift) * (1.0 - home)))
}

/// 움직이지 않는 것.
pub fn decor(out: &mut Vec<Instance>, level: &Level) {
    let c = AXIS[STAIR];
    let room = out.len();
    let from = room;
    ring(out, STAIR, WALL[0] + 0.2, (-0.6, 5), &[Hole { at: CLEFT, sill: None }, Hole { at: [CLIMB[1], leaf(WALL[0])], sill: Some(TOP) }, Hole { at: [180.0, leaf(WALL[0])], sill: Some(0.0) }], false);
    // 기둥의 어느 높이에서 보아도 같은 벽이 나란히 서지 않게 이 방의 벽을 섞는다. 욋가지가 드러난 데는 몇 군데뿐이다.
    for i in &mut out[from..] {
        let at = i.model.w_axis.truncate();
        let (bay, tier) = ((polar(STAIR, at)[1] / 2.0 / leaf(WALL[0])).round() as usize, ((at.y + 1.0) / TIER).max(0.0) as usize);
        i.shape = [SteWall0, SteShaft2, SteShaft1, SteWall2, SteShaft0, if (bay + tier) % 3 == 0 { SteWall1 } else { SteWall0 }, SteShaft2][(bay * 5 + tier * 3) % 7] as u32;
    }
    // 밑은 젖어 누렇게 배었고 위로 갈수록 볕에 바랬다.
    dye(&mut out[from..], |n, at| Vec3::new(1.20, 0.98, 0.74).lerp(Vec3::new(1.62, 1.42, 1.12), (at.y / 34.0).clamp(0.0, 1.0)) * (0.88 + 0.24 * random(n * 13 + 3)));
    for tier in 0..5 {
        put(out, SteCleft, spot(STAIR, WALL[0] + 0.25, CLEFT[0], -0.6 + TIER * tier as f32), facing(-(spot(STAIR, 1.0, CLEFT[0], 0.0) - c)), Vec3::ONE);
    }
    let from = out.len();
    for [a, y] in DRAPES {
        put(out, SteDrape, spot(STAIR, WALL[0] - 0.1, a, y), facing(c - spot(STAIR, 1.0, a, 0.0)), Vec3::ONE);
    }
    // 돛과 이불과 휘장을 가리지 않고 걷어다 쳤다.
    dye(&mut out[from..], |n, _| [Vec3::new(1.15, 1.02, 0.84), Vec3::new(1.05, 0.56, 0.40), Vec3::new(1.20, 0.94, 0.50)][n as usize % 3]);
    for a in SPARES {
        put(out, SteSpares, spot(STAIR, WALL[0], a, 0.0), facing(c - spot(STAIR, 1.0, a, 0.0)), Vec3::ONE);
    }
    boards(out, c, [CASE - 1.0, WALL[1]]);
    pillar(out, c);
    heart(out, c);
    boards(out, c + Vec3::Y * (CROWN + 0.01), [0.0, CASE + 0.5]);
    watch(out, c);
    for (side, s) in (0..2).flat_map(|side| (0..(LONG / PART) as usize).map(move |n| (side, (n as f32 + 0.5) * PART))) {
        let (foot, turn) = face(side, s);
        let n = (side * 97) as u32 + s as u32;
        // 디딤판이 접혀도 까치발은 남는다.
        put(out, if random(n * 3 + 1) < 0.28 { SteBracket1 } else { SteBracket0 }, foot - Vec3::Y * 0.30, turn, Vec3::ONE);
    }
    // 처음부터 놓인 디딤판. 짝이 놓는 것은 `scene`이 그린다.
    let later: Vec<Vec3> = parts(level).iter().map(|p| p.lane.parts[p.n].1).collect();
    for (k, (at, turn)) in (0..2).flat_map(|side| (0..(LONG / PART) as usize).map(move |n| stair_at(AXIS[STAIR], side, (n as f32 + 0.5) * PART))).enumerate() {
        if later.iter().all(|p| p.distance(at) > 0.6) {
            tread(out, at, turn, TREAD, k as u32);
        }
    }
    // 기둥에서 밀려 나오는 널은 구멍에, 세워 두었다 눕히거나 밑에서 끌어 올리는 널은 팔에 걸렸다.
    let all = parts(level);
    for p in &all {
        let (foot, flat) = face(p.side, p.s);
        if p.slides {
            put(out, SteSlot, foot, flat * Quat::from_rotation_z((12.0f32 / 64.0).atan()), Vec3::ONE);
        }
        if !p.slides || mate(&all, p, -OVER).is_some() {
            let arm = foot + flat * Vec3::X * ARM[1] + Vec3::Y * ARM[0];
            put(out, SteCathead, arm, flat, Vec3::ONE);
            put(out, SteSheave, arm + flat * RING, flat, Vec3::splat(0.9));
            let peg = foot + flat * CLEAT;
            beam(out, peg - flat * Vec3::X * 0.22, peg + flat * Vec3::X * 0.22, 0.4);
            if p.s > DAVITS[0] {
                let foot = |by: f32| (arm + flat * Vec3::new(by, 0.0, 0.18)).with_y(CROWN);
                beam(out, foot(0.0) - Vec3::Y * 0.3, foot(0.0).with_y(arm.y + 0.35), 1.15);
                beam(out, foot(-PART * 0.45) + Vec3::Y * 1.1, foot(PART * 0.45) + Vec3::Y * 1.1, 0.7);
            }
        }
    }
    // 디딤판이 기대는 도리. 계단과 기둥 사이의 틈을 막는다.
    for (side, n) in (0..2).flat_map(|side| (0..(LONG / PART) as usize).map(move |n| (side, n as f32 * PART))) {
        if !all.iter().any(|p| p.slides && p.side == side && (p.s - n - PART / 2.0).abs() < 0.1) {
            let on = |s: f32| { let (foot, flat) = face(side, s); foot + flat * Vec3::new(0.0, -0.36, -0.06) };
            beam(out, on(n - 0.05), on(n + PART + 0.05), 1.5);
        }
    }
    // 층계 밑의 널벽과 그 끝.
    let from = out.len();
    for side in 0..2 {
        for n in 0..((SPANDREL[1] - SPANDREL[0]) / PART) as usize {
            let (at, turn) = panel(side, SPANDREL[0] + (n as f32 + 0.5) * PART);
            put(out, if random((side * 31 + n) as u32 * 5 + 2) < 0.3 { StePanel1 } else { StePanel0 }, at, turn, Vec3::ONE);
        }
        let (at, turn) = panel(side, SPANDREL[1]);
        put(out, StePanel0, c.with_y(at.y - 0.45) + (at - c).with_y(0.0) * (0.5 + CASE / SKIRT / 2.0), turn * Quat::from_rotation_y(-FRAC_PI_2), Vec3::new((SKIRT - CASE) / 2.5, 1.0, 1.0));
    }
    dye(&mut out[from..], |n, _| Vec3::new(1.55, 1.24, 0.86) * (0.82 + 0.4 * random(n * 23 + 9)));
    // 등: 계단과 널벽의 것은 팔에 걸렸고 나머지는 서 있다.
    for &at in lamps(STAIR) {
        let off = (at - c).with_y(0.0);
        if (sim::steeple::stair::HOOK[0] - 0.05..14.0).contains(&off.length()) {
            let ahead = off.normalize();
            if at.y + 2.0 > CROWN {
                let post = c + ahead * (CASE - 0.1);
                beam(out, post.with_y(CROWN - 0.3), post.with_y(at.y + 2.6), 1.15);
            }
            put(out, SteSconce, at + FLAME - facing(ahead) * WICK, facing(ahead), Vec3::ONE);
        } else {
            lamp(out, at);
        }
    }
    let from = out.len();
    deck(out, &BRIDGED[6..], HALF);
    dye(&mut out[from..], |n, _| oak(n + 900));
    rope(out, &beside(&BRIDGED[14..], -HALF + 0.08));
    for (at, _) in along(&BRIDGED[20..], 3.0) {
        let away = (at - c).with_y(0.0).normalize();
        beam(out, at + away * 2.2 - Vec3::Y * 2.0, at - away * 1.4 - Vec3::Y * 0.4, 1.1);
    }
    // 벽에서 벽까지 건너지른 들보에 볕뉘의 등이 걸려 있다. 줄은 도르래를 넘어 꼭대기의 말뚝에 매였다.
    for a in [30.0, HUNG[0]] {
        beam(out, spot(STAIR, WALL[0], a, ROOF), spot(STAIR, WALL[0], a + 180.0, ROOF), 2.4);
    }
    let wheel = spot(STAIR, HUNG[1], HUNG[0], ROOF - 0.2);
    put(out, SteSheave, wheel, Quat::from_rotation_y(0.5), Vec3::splat(1.5));
    let post = spot(STAIR, 5.6, 320.0, CROWN);
    beam(out, post, post + Vec3::Y * 1.3, 1.3);
    cord(out, CordRope, post + Vec3::Y * 0.9, wheel - Vec3::Y * 0.8, 1.0);
    // 이 방의 각재는 비를 맞지 않아 잿빛으로 바래지 않았다.
    for (n, i) in out[room..].iter_mut().enumerate().filter(|(_, i)| i.shape == GlaTimber as u32) {
        i.color = (Vec3::new(1.55, 1.20, 0.82) * (0.8 + 0.35 * random(n as u32 * 11 + 7))).extend(1.0);
    }
}

/// 꼭대기에서 등을 지키며 밤을 새운 자리: 눕던 침상과 앉던 걸상, 갈아 댈 부목.
fn watch(out: &mut Vec<Instance>, c: Vec3) {
    let at = |r, a| spot(STAIR, r, a, CROWN);
    put(out, LodBedUsed, at(COT[0], COT[1]), facing(c - spot(STAIR, 1.0, COT[1], 0.0)), Vec3::ONE);
    put(out, CelStool, at(5.0, 142.0), Quat::from_rotation_y(0.7), Vec3::ONE);
    put(out, LodSplints, at(6.4, 92.0), facing(c - spot(STAIR, 1.0, 92.0, 0.0)), Vec3::ONE);
}

/// 둥근 마루. 널마다 빛깔이 다르고, 계단에서 먼 데일수록 먼지가 앉았다.
fn boards(out: &mut Vec<Instance>, c: Vec3, size: [f32; 2]) {
    let from = out.len() + 1;
    floorboards(out, c, size);
    // 밑에 댄 판이 들쭉날쭉한 널 끝 밖으로 비어져 나오지 않게 들인다.
    out[from - 1].model *= Mat4::from_scale(Vec3::new(1.0 - 0.6 / size[1], 1.0, 1.0 - 0.6 / size[1]));
    dye(&mut out[from..], |n, at| oak(n * 3 + at.y as u32) * 0.92);
}

/// 세 번 덧댄 기둥. 가운데 층의 두 문만 비운다.
fn pillar(out: &mut Vec<Instance>, c: Vec3) {
    for k in 0..8u32 {
        let (turn, luck) = (Quat::from_rotation_y(k as f32 * TAU / 8.0), |n: u32| 0.90 + 0.2 * random(k * 7 + n));
        let mut shell = |shape, y: f32, high: f32, n| {
            put(out, shape, c + Vec3::Y * y, turn, Vec3::new(1.0, high, 1.0));
            out.last_mut().expect("방금 넣었다").color = Vec3::splat(luck(n)).extend(1.0);
        };
        shell(StePillar0, 0.0, 0.98, 1);
        shell(StePillar1, 4.55, 7.3 / 7.2, 2);
        // 문은 남쪽과 북쪽에 났다.
        if k % 4 != 2 {
            shell(StePillar1, 11.8, 5.85 / 7.2, 3);
        }
        shell(StePillar2, 17.6, 6.25 / 6.3, 4);
    }
    for z in [-1.0f32, 1.0] {
        // 두 문: 통나무 설주와 인방.
        for x in [-3.15f32, 3.15] {
            beam(out, c + Vec3::new(x, HEART - 0.4, z * (CASE - 0.45)), c + Vec3::new(x, HEART + 5.7, z * (CASE - 0.45)), 2.1);
        }
        beam(out, c + Vec3::new(-3.6, HEART + 5.6, z * (CASE - 0.3)), c + Vec3::new(3.6, HEART + 5.6, z * (CASE - 0.3)), 2.3);
    }
}

/// 기둥 속: 두 끝의 마루 사이에 짝이 놓는 다리가 걸리고, 그 밑으로 빈 속이 내려다보인다.
fn heart(out: &mut Vec<Instance>, c: Vec3) {
    for z in [-1.0f32, 1.0] {
        let from = out.len();
        for n in 0..3 {
            slab(out, c + Vec3::new(0.0, HEART - 0.01, z * (SILL + 0.78 + 1.55 * n as f32)), Quat::from_rotation_y(FRAC_PI_2), [1.56, 6.6]);
        }
        dye(&mut out[from..], |n, _| oak(n + 400 + z as i32 as u32 % 7));
        // 다리가 걸리는 턱.
        beam(out, c + Vec3::new(-3.3, HEART - 0.45, z * (SILL - 0.1)), c + Vec3::new(3.3, HEART - 0.45, z * (SILL - 0.1)), 1.7);
        // 아래의 빈 속을 막은 널벽.
        put(out, SteHeart, c + Vec3::new(0.0, HEART - 6.0, z * SILL), facing(Vec3::NEG_Z * z), Vec3::new(0.6, 1.0, 1.0));
    }
    for x in [-3.35f32, 3.35] {
        put(out, SteHeart, c + Vec3::new(x, HEART, 0.0), facing(Vec3::NEG_X * x.signum()), Vec3::new(1.06, 1.26, 1.0));
        put(out, SteHeart, c + Vec3::new(x, HEART - 5.6, 0.0), facing(Vec3::NEG_X * x.signum()), Vec3::new(0.9, 1.0, 1.0));
    }
    boards(out, c + Vec3::Y * (HEART + 6.9), [0.0, CASE - 1.0]);
    boards(out, c + Vec3::Y * (HEART - 5.5), [0.0, 5.0]);
    for z in [-5.6, -1.9, 1.9, 5.6] {
        beam(out, c + Vec3::new(-3.4, HEART + 6.5, z), c + Vec3::new(3.4, HEART + 6.5, z), 1.4);
    }
}

/// 매 프레임 그리는 장치: 짝이 놓고 등 뒤에서 접히는 디딤판과 그 줄, 기둥 속의 다리, 끊긴 데를 막은 줄.
pub fn scene(out: &mut Vec<Instance>, world: &World, _: f32, t: f32) {
    let floor = world.level.floor.as_ref().expect("층 안이다");
    let place = |l: &Lane, n: usize| {
        let (set, at, turn) = l.parts[n];
        match floor.sets[set].blocks.first() {
            Some(&(b, middle, rot)) => { let (at, turn) = floor.sets[set].place(t, (middle, rot)); (at + turn * Vec3::Y * world.level.blocks[b].half.y, turn) }
            None => (at, turn),
        }
    };
    let value = |p: &Plank| { let set = &floor.sets[p.lane.parts[p.n].0]; set.was + (set.value - set.was) * t };
    let folded = |p: &Plank| p.lane.done(world) && p.lane.folds == Some(0.0);
    let home = |p: &Plank| { let (_, at, turn) = p.lane.parts[p.n]; (at, turn) };
    let all = parts(&world.level);
    for (k, p) in all.iter().enumerate() {
        let v = value(p);
        let (foot, flat) = face(p.side, p.s);
        let wheel = foot + flat * (Vec3::X * ARM[1] + RING) + Vec3::Y * (ARM[0] - WHEEL * 0.9);
        // 모두가 지나온 널은 접히는 대신 줄에 걸려 짝의 앞으로 올라간다. 그 널은 올라갈 자리의 것이 그린다.
        let gone = folded(p) && mate(&all, p, OVER).is_some_and(|q| value(q) < 1.0 || v == 0.0);
        let below = mate(&all, p, -OVER).filter(|_| !p.lane.done(world));
        // 줄 끝의 갈고리가 물린 데. 널이 다 놓이면 벗겨 기둥의 말뚝에 맨다.
        let (at, rot, grip) = match below {
            Some(q) => { let (at, rot) = haul(home(q), home(p), if folded(q) { 1.0 - value(q) } else { 0.0 }, v); (at, rot, 1.0) }
            None => { let (at, rot) = place(p.lane, p.n); (at, rot, -1.0) }
        };
        // 아직 밑에서 누가 딛는 널이면 거기에 놓여 있다.
        if !gone && below.is_none_or(|q| v > 0.0 || folded(q)) {
            tread(out, at, rot, TREAD, 300 + k as u32);
        }
        if !p.slides || mate(&all, p, -OVER).is_some() {
            let off = if p.lane.done(world) { 1.0 } else { smooth(((v - 0.8) / 0.2).clamp(0.0, 1.0)) };
            let edge = (at + rot * Vec3::new(ARM[1], 0.0, grip * (DEEP / 2.0 - 0.1))).lerp(foot + flat * CLEAT, off);
            let from = out.len();
            cord(out, CordRope, edge, wheel, LINE);
            // 오래 쓴 줄이라 손때가 앉았다.
            dye(&mut out[from..], |_, _| Vec3::new(0.58, 0.50, 0.40));
        }
    }
    // 둘이 걸은 만큼 등의 줄이 감긴다.
    let hung = goal(&world.level) + Vec3::Y * 9.0;
    if hung.y < ROOF - 1.3 {
        cord(out, CordRope, hung, hung.with_y(ROOF - 1.1), 1.0);
    }
    let bridge = floor.throne.lanes.iter().filter(|l| l.rank == Some(7) && world.level.switches[l.switch].group == STAIR);
    for (k, (l, n)) in bridge.flat_map(|l| (0..l.parts.len()).map(move |n| (l, n))).enumerate() {
        let (at, rot) = place(l, n);
        tread(out, at, rot, [PART, BRIDGE * 2.0], 700 + k as u32);
    }
    for (at, turn) in floor.steeple.stair.edge.into_iter().flatten() {
        let wide = if (at.y - HEART).abs() < 0.1 && (at - AXIS[STAIR]).with_y(0.0).length() < CASE { BRIDGE } else { DEEP / 2.0 };
        let ends = [-1.0, 1.0].map(|z| at + turn * Vec3::new(-0.35, 0.0, z * (wide - 0.15)));
        ends.iter().for_each(|&p| beam(out, p - Vec3::Y * 0.3, p + Vec3::Y * 1.15, 0.55));
        for y in [0.55, 1.0] {
            let low = ends[0].midpoint(ends[1]) + Vec3::Y * (y - 0.12);
            ends.iter().for_each(|&p| cord(out, CordRope, p + Vec3::Y * y, low, 1.0));
        }
    }
    // 길을 다 걷기 전에는 나가는 문에 빗장이 걸려 있다.
    if !world.level.group_on(STAIR, world.tick) {
        let (sill, inward) = way_out();
        let side = inward.cross(Vec3::Y) * 2.2;
        for (y, tilt) in [(0.8, 0.12), (1.7, -0.16)] {
            beam(out, sill - inward * 0.6 + side + Vec3::Y * (y - tilt), sill - inward * 0.6 - side + Vec3::Y * (y + tilt), 0.9);
        }
    }
}

/// 스위치 `s`에 딸린 이 방의 그림. 걸음이 켜는 것은 `scene`의 디딤판이 곧 그림이다.
pub fn gear(_: &mut Vec<Instance>, _: &World, _: &Switch, _: Option<f32>, _: f32) {}

/// 이 방의 장치가 바꾸는 빛. 매 프레임 불리고, 방의 날씨에서 처음 값이 온다.
pub fn mood(_: &World, _: f32, mood: &mut Mood, glows: &mut Vec<Lamp>) {
    // 회벽이 홈으로 든 새벽빛을 되비춘다.
    mood.low *= Vec3::new(1.22, 1.06, 0.86);
    mood.high *= Vec3::new(1.25, 1.08, 0.88);
    for y in [5.0, 15.0, 25.0, 36.0] {
        glows.push(Lamp { at: spot(STAIR, WALL[0] - 4.5, CLEFT[0], y), radius: 27.0, color: hex(0xffc080) * 42.0, seed: 5.0 });
    }
    // 나가는 문은 벽 층계 끝에서 멀리서도 환하다.
    let (sill, inward) = way_out();
    glows.push(Lamp { at: sill + inward * 2.2 + Vec3::Y * 3.0, radius: 11.0, color: hex(0xffb060) * 12.0, seed: 4.0 });
    // 기둥 속의 두 등이 겹쳐 환하다.
    for z in [-3.0, 3.0] {
        glows.push(Lamp { at: AXIS[STAIR] + Vec3::new(0.0, HEART + 3.6, z), radius: 12.0, color: hex(0xffb060) * 20.0, seed: 6.0 });
    }
    // 층계 밑에는 널벽의 틈으로 든 볕이 고여 있다.
    for side in 0..2 {
        glows.push(Lamp { at: stair_at(AXIS[STAIR], side, 17.0).0 - Vec3::Y * 1.2, radius: 7.0, color: hex(0xffc080) * 8.0, seed: 7.0 });
    }
}

/// 밟은 널 한 장의 소리: 널이 턱에 물리고, 제 길이만큼 울고, 줄이 삐걱인다.
macro_rules! plank {
    ($high:expr) => {
        (0.3, &[Note::new(&TAIKO, 0.0, 0.10, $high, $high * 0.97, 1.0), Note::new(&WOOD, 0.0, 0.05, $high * 3.0, $high * 2.0, 0.7), Note::new(&HARP, 0.01, 0.2, $high, $high, 0.5), Note::new(&CELLO, 0.03, 0.09, 190.0, 240.0, 0.16)])
    };
}

/// 알림 5 ~ 40의 소리: 밟은 널이 울고 짝의 널을 끄는 줄이 운다. 위로 갈수록 널이 짧아 음이 높다. 앞의 열여덟이 1P의 묵직한 걸음이다.
#[rustfmt::skip]
pub static SOUNDS: [Sound; 36] = [
    plank!(73.4), plank!(87.3), plank!(98.0), plank!(110.0), plank!(130.8), plank!(146.8), plank!(174.6), plank!(196.0), plank!(220.0),
    plank!(261.6), plank!(293.7), plank!(349.2), plank!(392.0), plank!(440.0), plank!(523.2), plank!(587.4), plank!(698.5), plank!(784.0),
    plank!(146.8), plank!(174.6), plank!(196.0), plank!(220.0), plank!(261.6), plank!(293.7), plank!(349.2), plank!(392.0), plank!(440.0),
    plank!(523.2), plank!(587.4), plank!(698.5), plank!(784.0), plank!(880.0), plank!(1046.5), plank!(1174.7), plank!(1397.0), plank!(1568.0),
];

/// 알림 5 ~ 40의 그림: 밟은 널에서 이는 톱밥. `n`은 0부터 열여덟이 1P의 걸음, 그다음 열여덟이 2P의 걸음이고 낮은 음에서 높은 음의 차례다.
pub fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    fx::rubble(out, at + Vec3::Y * 0.04, age, (if n < 18 { 5 } else { 3 }, 0.035), 0x8a6a44, seed);
}

/// 시험이 이 방의 길로 치는 모형과, 방이 제 모습으로 이미 그린 바닥이라 널을 깔지 않는 데.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[];
#[cfg(test)]
pub fn bare(_: Vec3) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 줄에 걸려 올라가는 널은 꼭 제 위의 자리로 간다. 처음에는 밑의 계단에, 끝에는 짝의 계단에 놓인 그대로다.
    #[test]
    fn a_passed_board_goes_straight_up_to_the_other_stair() {
        let level = Level::of(sim::castle::Place::Steeple);
        let all = parts(&level);
        let mut hauled = 0;
        for p in &all {
            let Some(q) = mate(&all, p, OVER) else { continue };
            let [from, to] = [p, q].map(|p| (p.lane.parts[p.n].1, p.lane.parts[p.n].2));
            assert!((to.0 - from.0).with_y(0.0).length() < 0.05 && (4.0..6.5).contains(&(to.0.y - from.0.y)), "{} {}", p.s, to.0 - from.0);
            for (v, end) in [(0.0, from), (1.0, to)] {
                let (at, rot) = haul(from, to, 0.0, v);
                assert!(at.distance(end.0) < 0.01 && rot.angle_between(end.1) < 0.01);
            }
            hauled += 1;
        }
        assert_eq!(hauled, 2 * 4 * 8);
    }
}
