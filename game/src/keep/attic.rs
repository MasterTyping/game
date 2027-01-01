//! 방1 "천장 위"의 모습. 자리와 규칙은 `sim::keep::attic`, 모형은 `assets/scans/kee_attic.py`가 정한다.
//!
//! 구르는 통은 석공의 답차다: 두 닻이 눌리면 감개의 멈춤쇠가 풀리고, 통과 함께 도는 감개가 늘어진 밧줄을 당겨 아랫문의 창살을 문지방 밑으로 끌어 내린다. 밧줄은 처음부터 끝까지 서쪽 벽에 드러나 있다.

use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::LazyLock;

use glam::{Mat3, Mat4, Quat, Vec3};
use sim::World;
use sim::heart::drum::{Drum, FURNITURE, HALF as FACE, LONG, TURNS, lay};
use sim::keep::attic::{BAYS, FLOOR, HALF, HIGH, HOLE, LOW, LOWER, SPIN, UPPER, WEST};
use sim::keep::{ATTIC, AXIS, WALL, spot, turn};
use sim::level::Switch;

use super::{EMBER, paved, work_lamp};
use crate::crystal::light::{MOONLIGHT, ray};
use crate::glass::{along, beam, boards, facing, WATER};
use crate::hall::{Lamp, Mood};
use crate::models::{hex, instance, random};
use crate::render::{GLOW, Instance, PLAIN, RUNNING, SPRITE, STONE};
use crate::roof::put;
use crate::shapes::Shape::{self, *};
use crate::sound::{HISS, IRON, Note, TAIKO, WOOD};
use crate::{devices, fx};

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[(AttFace, "AttFace"), (AttCrib0, "AttCrib0"), (AttCrib1, "AttCrib1"), (AttCrib2, "AttCrib2"), (AttCrib3, "AttCrib3"), (AttCrib4, "AttCrib4"), (AttCrib5, "AttCrib5"), (AttCrib6, "AttCrib6"), (AttWest, "AttWest"), (AttEast, "AttEast"), (AttReel, "AttReel"), (AttCoil, "AttCoil"), (AttPawl, "AttPawl"), (AttCheek, "AttCheek"), (AttSheave, "AttSheave"), (AttSeat, "AttSeat"), (AttTread, "AttTread"), (AttLamp, "AttLamp"), (AttLampGlass, "AttLampGlass"), (AttWeb, "AttWeb"), (AttRib, "AttRib"), (AttRim0, "AttRim0"), (AttRim1, "AttRim1")];

/// 통의 윗문 곁에 걸린 작업등. 들머리에서도 보이게 널벽을 밝힌다.
const DOORLAMP: Vec3 = Vec3::new(-1.0, HIGH - LOW + 3.4, -4.6);
/// 아랫길 밑의 땅.
const GROUND: f32 = 36.0;
/// 길 둘레의 궁륭이 만나는 골의 높이. 걷는 등을 뚫지 않게 낮다.
const SPRING: f32 = HIGH - 3.5;
/// 구를 때마다 눌러야 하는 두 닻이 놓인 돌짐. `sim::heart::drum`의 차례와 같다.
const ANCHORS: [[usize; 2]; TURNS as usize] = [[0, 1], [0, 2]];
/// 면마다의 돌짐의 모형. `FURNITURE`와 같은 차례다.
const CRIBS: [&[Shape]; 4] = [&[AttCrib0, AttCrib0, AttCrib1], &[AttCrib2, AttCrib3, AttCrib2, AttCrib3], &[AttCrib4, AttCrib4], &[AttCrib5, AttCrib6]];
/// 통 속의 등불과 닻을 비추는 빛. 호박빛 작업등보다 희어서 가는 데와 헷갈리지 않는다.
const WICK: u32 = 0xffe0a8;
/// 밧줄이 감개를 떠나는 자리, 벽의 도르래, 문지방 곁의 도르래. 통의 서쪽 끝 바닥에서 잰다.
const ROPE: [Vec3; 3] = [Vec3::new(0.85, 13.0, -2.86), Vec3::new(0.43, 5.4, -4.6), Vec3::new(0.43, 0.80, -4.6)];
/// 도르래의 골.
const GROOVE: f32 = 0.42;

fn west() -> Vec3 {
    AXIS[ATTIC] + WEST
}

/// 궁륭의 등에서 잰 지붕의 높이.
fn rafter(r: f32) -> f32 {
    88.0 - (r - 36.6) / (73.0 - 36.6) * 22.4
}

/// 움직이지 않는 것.
pub fn decor(out: &mut Vec<Instance>) {
    vaults(out);
    upper(out);
    hole(out);
    piers(out);
    trusses(out);
    // 가는 데를 알리는 작업등. 통의 윗문 곁과, 통 속에서 보이는 아랫문 곁의 벽에 걸렸다.
    work_lamp(out, DOORLAMP + west(), Vec3::NEG_X);
    work_lamp(out, west() + Vec3::new(0.0, 5.3, 4.5), Vec3::X);
    // 통의 돌지 않는 끝벽과 도르래의 쇠테
    put(out, AttWest, west(), facing(Vec3::X), Vec3::ONE);
    ROPE[1..].iter().for_each(|at| put(out, AttCheek, west() + *at, facing(Vec3::X), Vec3::ONE));
    beam(out, west() + Vec3::new(-0.3, 17.1, -0.75), west() + Vec3::new(1.55, 17.1, -0.75), 1.2);
    beam(out, west() + Vec3::new(-0.1, 15.9, -0.75), west() + Vec3::new(1.2, 16.95, -0.75), 0.8);
    let road = &LOWER[10..];
    paved(out, road, HALF[2]);
    for (at, dir) in along(road, 4.6) {
        let side = dir.with_y(0.0).normalize().cross(Vec3::Y) * (HALF[2] - 0.35);
        let tops = [at + side, at - side].map(|p| p - Vec3::Y * 0.40);
        beam(out, tops[0] + (tops[0] - tops[1]) * 0.12, tops[1] + (tops[1] - tops[0]) * 0.12, 0.9);
        tops.iter().for_each(|p| beam(out, p.with_y(GROUND), *p, 1.0));
    }
}

/// 걷는 궁륭의 등과, 골에 걸친 널. 등의 한가운데로 석공들이 깐 널길이 이어진다.
fn upper(out: &mut Vec<Instance>) {
    let pitched = |dir: Vec3, down: f32| {
        let side = Vec3::Y.cross(dir).normalize();
        Quat::from_mat3(&Mat3::from_cols(side, dir.cross(side), dir)) * Quat::from_rotation_x(down)
    };
    for (gap, road) in &*BAYS {
        if !gap {
            for (n, (at, dir)) in along(road, 2.16).into_iter().enumerate() {
                put(out, AttWeb, at, pitched(dir, 0.0) * Quat::from_rotation_y(if n % 2 == 0 { 0.0 } else { PI }), Vec3::ONE);
            }
            for (at, dir) in [0, road.len() / 2, road.len() - 1].map(|n| (road[n], road[(n + 1).min(road.len() - 1)] - road[n.saturating_sub(1)])) {
                put(out, AttRib, at, pitched(dir.normalize(), 0.0), Vec3::ONE);
            }
            boards(out, road, 1.05);
            continue;
        }
        boards(out, road, HALF[1]);
        let (from, to) = (road[0], road[road.len() - 1]);
        let (middle, dir) = (from.midpoint(to), (to - from).normalize());
        let side = dir.cross(Vec3::Y);
        for s in [-1.0, 1.0] {
            beam(out, from - dir * 0.8 + side * 0.55 * s - Vec3::Y * 0.2, to + dir * 0.8 + side * 0.55 * s - Vec3::Y * 0.2, 0.9);
            // 골의 두 비탈. 궁륭과 궁륭이 만나 깊이 꺼졌다.
            for (off, deep) in [(1.35, 0.95), (0.45, 2.75)] {
                put(out, AttWeb, middle + dir * off * s - Vec3::Y * deep, pitched(dir, 1.10 * s), Vec3::new(1.0, 1.0, 1.06));
            }
        }
    }
}

/// 길의 둘레를 채운 궁륭의 등. 본당이 내려다보이는 구멍과 통, 아랫길이 지나는 데는 비운다.
fn vaults(out: &mut Vec<Instance>) {
    let hole = spot(ATTIC, HOLE[1], HOLE[0], 0.0);
    let flat = |a: Vec3, b: Vec3| (a - b).with_y(0.0).length();
    for (ring, r) in [41.0f32, 48.5, 56.0, 63.5, 71.0].into_iter().enumerate() {
        let wide = 7.5;
        let step = (wide / r).to_degrees();
        let count = (112.0 / step).ceil();
        for k in 0..count as usize {
            let a = 132.0 + 112.0 * (k as f32 + 0.5) / count + 0.5 * (ring % 2) as f32;
            // 칸마다 높이가 같아야 이음이 벌어져 본당이 새어 보이지 않는다.
            let at = spot(ATTIC, r, a, SPRING);
            if flat(at, hole) < 10.2 || at.x > west().x - 5.0 && at.z > west().z - 13.0 {
                continue;
            }
            put(out, KeeVault, at, turn(a), Vec3::new(wide / 8.0 * 1.02, 1.0, 112.0f32.to_radians() / count * (r + 3.7) / 8.0 * 1.02));
        }
    }
}

/// 본당으로 꺼진 구멍의 테. 궁륭이 층층이 깨져 나갔다.
fn hole(out: &mut Vec<Instance>) {
    let at = spot(ATTIC, HOLE[1], HOLE[0], 0.0);
    for k in 0..12 {
        // 맨 바깥 줄은 궁륭의 칸 사이에 남은 틈을 덮는다.
        for (size, up) in [(1.0, -1.45), (1.27, -1.25), (1.56, -1.75)] {
            put(out, if k % 4 == 1 && size == 1.0 { AttRim1 } else { AttRim0 }, at + Vec3::Y * (HIGH + up), turn(30.0 * k as f32 + 60.0 * (size - 1.0)), Vec3::new(size, 1.0, size));
        }
    }
}

/// 구멍 밑으로 보이는 본당. 반짝과 싸운 그 바닥의 그림을 진짜 자리로 옮겨 온다.
static NAVE: LazyLock<Vec<Instance>> = LazyLock::new(|| {
    let at = spot(ATTIC, HOLE[1], HOLE[0], FLOOR);
    let mut hall = vec![];
    crate::crystal::ballroom::decor(&mut hall);
    // 창의 머리가 궁륭의 등을 뚫지 않게 조금 줄인다.
    let small = Mat4::from_translation(at) * Mat4::from_scale(Vec3::new(0.72, 0.66, 0.72)) * Mat4::from_translation(-sim::crystal::ballroom::CENTER);
    hall.iter_mut().for_each(|i| i.model = small * i.model);
    // 비가 들이친 뒤라 촛불과 벽등은 꺼졌다. 분수의 돌테는 물에 잠겼다.
    let gone = [JetBasin, IronCandelabrum, CandelabrumFlames, Sconce, Ball].map(|s| s as u32);
    hall.retain(|i| { let off = i.model.w_axis.truncate() - at; off.with_y(0.0).length() < 21.0 && off.y < 6.0 && !gone.contains(&i.shape) && i.material != SPRITE });
    let [long, wide] = sim::crystal::ballroom::HALF.map(|h| 2.0 * 0.72 * h);
    hall.push(instance(Box, at - Vec3::Y * 0.27, Quat::IDENTITY, Vec3::new(long, 0.5, wide), hex(0x9ea6a8).extend(1.0), STONE));
    // 온 바닥에 얕게 고인 빗물과, 거기에 떨어져 잠긴 궁륭의 돌
    hall.push(Instance { form: RUNNING, ..instance(Box, at + Vec3::Y * 0.10, Quat::IDENTITY, Vec3::new(long, 0.04, wide), hex(WATER).extend(0.38), GLOW) });
    for n in 0..14 {
        let (a, r) = (2.4 * n as f32, 0.8 + 4.6 * random(n * 7));
        let lean = Quat::from_euler(glam::EulerRot::YXZ, a, 1.3 * random(n * 13) - 0.3, 0.8 * random(n * 17) - 0.4);
        put(&mut hall, if n % 3 == 0 { KeeCurb1 } else { KeeCurb0 }, at + Vec3::new(r * a.cos(), -0.15, r * a.sin()), lean, Vec3::splat(0.7 + 0.7 * random(n * 11)));
    }
    hall
});

/// 아랫길 곁의 기둥 숲. 머리 위의 궁륭을 땅에서부터 짊어졌다. 3층 본당의 기둥과 같은 돌이다.
fn piers(out: &mut Vec<Instance>) {
    let flat = |a: Vec3, b: Vec3| (a - b).with_y(0.0).length();
    let hole = spot(ATTIC, HOLE[1], HOLE[0], 0.0);
    for (n, (r, a)) in [50.0f32, 64.0].into_iter().flat_map(|r| (0..9).map(move |k| (r, 148.0 + 12.0 * k as f32 + if r > 60.0 { 6.0 } else { 0.0 }))).enumerate() {
        let foot = spot(ATTIC, r, a, GROUND);
        if flat(foot, hole) < 14.0 || LOWER.iter().any(|p| flat(*p, foot) < 5.2) || foot.x > west().x - 6.0 && foot.z > west().z - 20.0 {
            continue;
        }
        let high = HIGH - 3.4 - GROUND;
        for (row, k) in (0..4).flat_map(|row| (0..8).map(move |k| (row, k))) {
            let worn = random((n * 91 + row * 8 + k) as u32) < 0.25;
            put(out, if worn { RosPier1 } else { RosPier0 }, foot + Vec3::Y * high * row as f32 / 4.0, turn(45.0 * k as f32), Vec3::new(0.32, high / 4.0 / 5.6, 0.32));
        }
    }
}

/// 길을 넘어 선 지붕틀. 궁륭의 등에 세운 두 기둥에 보를 걸고 대공과 버팀목으로 서까래를 받친다.
fn trusses(out: &mut Vec<Instance>) {
    let hole = spot(ATTIC, HOLE[1], HOLE[0], 0.0);
    // 들머리의 기둥은 이야기하는 화면을, 통 앞의 기둥은 여는 화면의 윗문을 가리므로 세우지 않는다. 거기는 통의 집이 지붕을 받친다.
    let spots = along(&UPPER, 8.9);
    for &(at, _) in &spots[2..spots.len() - 1] {
        let [r, a] = sim::keep::polar(ATTIC, at);
        let tie = at.y + 6.4;
        let ends = [(r - 5.0).max(WALL[1] - 0.2), r + 5.2];
        // 구멍에 발을 딛던 틀은 궁륭과 함께 꺼졌다.
        if (spot(ATTIC, ends[1], a, 0.0) - hole).length() < 8.0 {
            continue;
        }
        beam(out, spot(ATTIC, ends[0] - 0.8, a, tie), spot(ATTIC, ends[1] + 0.8, a, tie), 1.9);
        beam(out, spot(ATTIC, r, a, tie), spot(ATTIC, r, a, rafter(r)), 1.5);
        for (n, end) in ends.into_iter().enumerate() {
            let side = if n == 0 { 1.0 } else { -1.0 };
            beam(out, spot(ATTIC, r, a, tie + 0.3), spot(ATTIC, r - side * 3.6, a, rafter(r - side * 3.6).min(tie + 6.0)), 1.1);
            let foot = spot(ATTIC, end, a, SPRING);
            if end < WALL[1] {
                continue;
            }
            beam(out, foot, foot.with_y(rafter(end) - 0.3), 1.7);
            beam(out, spot(ATTIC, end, a, tie - 1.9), spot(ATTIC, end + side * 1.8, a, tie - 0.1), 1.1);
            put(out, KeeCurb0, foot, turn(a), Vec3::new(1.1, 1.5, 2.0));
        }
    }
}

fn drum(world: &World) -> Option<&Drum> {
    world.level.floor.as_ref()?.drum.as_ref()
}

/// 통이 구른 각도. 바퀴는 틱마다 도므로 프레임 사이도 이어 그린다.
fn angle(d: &Drum, t: f32) -> f32 {
    let mut next = d.clone();
    next.ticks += u32::from(d.ticks > 0);
    d.angle() + (next.angle() - d.angle()) * t
}

/// 통의 모서리에 걸린 여덟 등. 통과 함께 돌되 짐벌이라 늘 바로 선다.
fn gimbals(angle: f32) -> impl Iterator<Item = Vec3> {
    let axis = west() + Vec3::Y * FACE;
    (0..8).map(move |k| axis + Quat::from_rotation_x(angle + FRAC_PI_2 * (k % 4) as f32) * Vec3::new([7.5, 22.5][k / 4], -11.9, -11.9))
}

/// 매 프레임 그리는 장치.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let Some(d) = drum(world) else { return };
    let angle = angle(d, t);
    let (axis, rolled) = (west() + Vec3::Y * FACE, Quat::from_rotation_x(angle));
    let eyes = || (0..2).filter(|&i| world.players[i].is_some()).map(|i| world.cameras[i].pose().eye);
    // 아랫길에서는 본당의 바깥이 보이지 않게, 위에 있을 때만 그린다.
    if eyes().any(|e| e.y > HIGH - 5.0) {
        out.extend_from_slice(&NAVE);
    }
    // 통 전체를 비추는 눈은 동쪽 벽 밖에 선다. 그동안은 벽을 걷고, 통을 품은 널벽의 집을 눈까지 늘인다.
    if eyes().any(|e| e.x > west().x + LONG - 0.3 && e.y < HIGH + 2.0) {
        for (side, n) in (0..4).flat_map(|side| (0..6).map(move |n| (side, n))) {
            let rot = Quat::from_rotation_x(FRAC_PI_2 * side as f32);
            // 도는 통이 도드라지게 집은 어둡다.
            out.push(instance(AttFace, axis + rot * Vec3::new(5.0 + 10.0 * n as f32, -18.7, 0.0), rot, Vec3::new(1.0, 1.0, 1.5), Vec3::splat(0.22).extend(1.0), PLAIN));
        }
    } else {
        put(out, AttEast, west() + Vec3::X * LONG, facing(Vec3::NEG_X), Vec3::ONE);
        // 바람창으로 드는 비 오는 밤의 푸른빛
        fx::sprite(out, axis + Vec3::X * (LONG + 0.6), 8.5, (MOONLIGHT, 0.34), (0, 0.0, 0.0));
    }
    for (face, items) in FURNITURE.into_iter().enumerate() {
        let rot = rolled * lay(face);
        let on = |x: f32, y: f32, z: f32| axis + rot * Vec3::new(x, y - FACE, z);
        for n in 0..3 {
            put(out, AttFace, on(5.0 + 10.0 * n as f32, 0.0, 0.0), rot * Quat::from_rotation_y(if (n + face) % 2 == 0 { 0.0 } else { PI }), Vec3::ONE);
        }
        for (n, &(x, z, _)) in items.iter().enumerate() {
            put(out, CRIBS[face][n], on(x, 0.0, z), rot * Quat::from_rotation_y(if n % 2 == 0 { 0.0 } else { PI }), Vec3::ONE);
        }
        for &n in ANCHORS.get(face).into_iter().flatten() {
            let (x, z, size) = items[n];
            let top = on(x, size.y, z);
            let due = d.ticks == 0 && d.turned == face as u32;
            let switch = world.level.switches.iter().find(|s| due && s.group == SPIN && s.pos.distance(top) < 0.3);
            anchor(out, top, rot, switch.map(|s| (s.on_until as f32 - world.tick as f32).max(-1.0)), d.turned > face as u32 || d.ticks > 0 && d.turned == face as u32, time);
            // 닻에서 감개의 살까지 가는 사슬. 두 사슬이 함께 당겨야 멈춤쇠가 들린다.
            let (edge, side) = (x - size.x / 2.0 - 0.06, z.signum());
            for pair in [on(edge, size.y - 0.15, z), on(edge, 0.12, z), on(0.62, 0.12, z + side * 1.5), on(0.62, 0.7, side * (FACE - 0.9)), on(0.62, FACE - 2.0, side * 2.0)].windows(2) {
                devices::cord(out, CordChain, pair[0], pair[1], 0.8);
            }
        }
    }
    put(out, AttReel, axis, rolled * facing(Vec3::X), Vec3::ONE);
    // 감긴 밧줄은 구를수록 두터워진다.
    put(out, AttCoil, axis, rolled * facing(Vec3::X), Vec3::new(1.0 + 0.012 * angle, 1.0 + 0.012 * angle, 1.0));
    // 멈춤쇠는 구르는 동안 이를 타고 튄다.
    let hop = if d.ticks > 0 { 0.30 + 0.16 * (angle * 24.0).sin().abs() } else { 0.0 };
    put(out, AttPawl, west() + Vec3::new(1.20, 16.66, -0.75), facing(Vec3::X) * Quat::from_rotation_z(hop - 0.04) * Quat::from_rotation_y(PI), Vec3::ONE);
    rope(out, angle);
    let bars = &world.level.blocks[d.bars.0];
    put(out, KeeGrate, bars.center - Vec3::Y * bars.half.y, facing(Vec3::X), Vec3::new(2.0 * bars.half.z / 5.0, 2.0 * bars.half.y / 4.7, 1.0));
    for (n, at) in gimbals(angle).enumerate() {
        put(out, AttLamp, at, Quat::IDENTITY, Vec3::ONE);
        out.push(instance(AttLampGlass, at, Quat::IDENTITY, Vec3::ONE, (hex(WICK) * 2.2).extend(1.0), GLOW));
        fx::sprite(out, at, 2.8, (hex(WICK), 0.42 + 0.04 * (time * 3.1 + n as f32).sin()), (0, 0.0, 0.0));
    }
    rain(out, time);
    fx::sprite(out, west() + DOORLAMP - Vec3::X * 0.9, 9.0, (hex(EMBER), 0.34), (0, 0.0, 0.0));
}

/// 밟는 닻. `left`는 눌린 채로 남은 틱이고 아직 차례가 아니면 없다.
fn anchor(out: &mut Vec<Instance>, top: Vec3, rot: Quat, left: Option<f32>, spent: bool, time: f32) {
    let down = spent || left.is_some_and(|l| l >= 0.0);
    put(out, AttSeat, top, rot, Vec3::ONE);
    put(out, AttTread, top + rot * Vec3::Y * if down { 0.0 } else { 0.13 }, rot, Vec3::ONE);
    let Some(left) = left else { return };
    // 비어 있으면 느리게 숨 쉬고, 눌리면 밝게 켜졌다가 풀릴 때가 다가오면 사그라든다.
    let strength = if left >= 0.0 { 0.30 + 0.35 * (left / 300.0).clamp(0.0, 1.0) } else { 0.26 + 0.10 * (time * 1.8).sin() };
    fx::floor(out, top + Vec3::Y * 0.18, 4.4, (hex(WICK), strength), (3, 0.0));
    fx::sprite(out, top + Vec3::Y * 0.4, 2.6, (hex(WICK), strength * 0.7), (0, 0.0, 0.0));
}

/// 감개에서 두 도르래를 거쳐 문지방 밑으로 드는 밧줄. 첫 번에 늘어진 것이 팽팽해지고 둘째 번에 창살을 당긴다.
fn rope(out: &mut Vec<Instance>, angle: f32) {
    let slack = (1.0 - angle / FRAC_PI_2).clamp(0.0, 1.0);
    let [from, guide, foot] = ROPE.map(|p| west() + p);
    let to = guide - Vec3::Z * GROOVE;
    let on = |s: f32| from.lerp(to, s) - Vec3::Y * 5.0 * slack * 4.0 * s * (1.0 - s) + Vec3::X * 0.35 * slack * (s * PI).sin();
    let count = if slack > 0.0 { 18 } else { 1 };
    (0..count).for_each(|k| devices::cord(out, CordRope, on(k as f32 / count as f32), on((k + 1) as f32 / count as f32), 1.3));
    let sill = west() + Vec3::new(0.30, 0.10, -3.05);
    for (a, b) in [(to, foot - Vec3::Z * GROOVE), (foot - Vec3::new(0.0, GROOVE, 0.30), sill), (sill, sill + Vec3::new(-1.3, -0.5, 1.2))] {
        devices::cord(out, CordRope, a, b, 1.3);
    }
    devices::cord(out, CordRope, foot - Vec3::Z * GROOVE, foot - Vec3::new(0.0, GROOVE, 0.30), 1.3);
    // 밧줄이 팽팽해진 다음에야 도르래가 돈다.
    for at in [guide, foot] {
        put(out, AttSheave, at, facing(Vec3::X) * Quat::from_rotation_z((angle - FRAC_PI_2).max(0.0) * 6.0), Vec3::ONE);
    }
}

/// 널이 빠진 지붕의 자리. `beyond`가 거기를 비우고, 비와 푸른 밤빛이 든다.
const LEAKS: [(usize, usize); 6] = [(12, 8), (14, 7), (17, 7), (19, 5), (21, 4), (10, 7)];

/// 지붕의 널 한 장의 가운데. `k`는 서까래의 칸이고 `row`는 처마에서 센 줄이다.
fn shingle(k: usize, row: usize) -> (f32, f32, f32) {
    let t = (row as f32 + 0.5) / 14.0;
    (73.0 + (36.6 - 73.0) * t, 62.0 + 8.0 * k as f32 + 4.0, 66.05 + 22.4 * t)
}

/// 지붕의 벌어진 데로 새어 든 빗줄기와 밤빛.
fn rain(out: &mut Vec<Instance>, time: f32) {
    for (n, (k, row)) in LEAKS.into_iter().enumerate() {
        let (r, a, y) = shingle(k, row);
        let top = spot(ATTIC, r, a, y);
        ray(out, top + Vec3::Y * 0.3, spot(ATTIC, r - 1.5, a + 2.0, HIGH - 1.0), 1.3, 0.13, time + n as f32);
        for i in 0..7 {
            let p = (time * 1.7 + 0.143 * i as f32 + random(n as u32 * 9 + i)).fract();
            let side = Vec3::new(random(n as u32 * 17 + i) - 0.5, 0.0, random(n as u32 * 23 + i) - 0.5) * 1.6;
            fx::sprite(out, top + side - Vec3::Y * (y - HIGH + 1.2) * p * p, 0.10, (MOONLIGHT, 0.8), (5, 0.0, 0.0));
        }
    }
}

/// 스위치 `s`에 딸린 이 방의 그림. 닻은 통에 붙어 함께 구르므로 `scene`이 그린다.
pub fn gear(_: &mut Vec<Instance>, _: &World, _: &Switch, _: Option<f32>, _: f32) {}

/// 이 방의 장치가 바꾸는 빛. 매 프레임 불리고, 방의 날씨에서 처음 값이 온다.
pub fn mood(world: &World, t: f32, _: &mut Mood, glows: &mut Vec<Lamp>) {
    for (k, row) in LEAKS {
        let (r, a, _) = shingle(k, row);
        glows.push(Lamp { at: spot(ATTIC, r - 1.0, a + 1.0, HIGH + 2.0), radius: 8.0, color: MOONLIGHT * 3.0, seed: 0.0 });
    }
    glows.push(Lamp { at: west() + DOORLAMP - Vec3::new(2.2, 0.8, -3.0), radius: 17.0, color: hex(EMBER) * 20.0, seed: 0.0 });
    let inside = |p: &sim::Player| p.pos.x > west().x - 4.0 && p.pos.z > west().z - 15.0;
    let Some(d) = drum(world).filter(|_| world.players.iter().flatten().any(inside)) else { return };
    // 모두 통 속이면 바깥 길의 등이 통 속의 등을 밀어내지 않게 뺀다.
    if world.players.iter().flatten().all(|p| p.pos.x > west().x && inside(p)) {
        glows.retain(|g| g.at.x > west().x - 0.5 && g.at.y < HIGH);
    }
    for at in gimbals(angle(d, t)) {
        // 불이 벽에 너무 붙지 않게 통의 안쪽으로 당긴다.
        let axis = at.with_y(west().y + FACE).with_z(west().z);
        glows.push(Lamp { at: at.lerp(axis, 0.16), radius: 21.0, color: hex(WICK) * 24.0, seed: at.x });
    }
}

/// 방의 구역 밖에 보이는 것. `decor`와 달리 방의 자리에서 잘리지 않는다. 아성의 바깥벽은 `keep::surround`가 이미 그린다.
pub fn beyond(out: &mut Vec<Instance>) {
    // 본당의 바깥벽과, 아성에서 거기로 걸친 지붕틀.
    for k in 0..12 {
        // 통이 구르는 데서는 모서리가 스치지 않게 물러선다.
        let backs: &[f32] = match k { 9 => &[0.0, 6.0], 10 | 11 => &[6.0], _ => &[0.0] };
        for &back in backs {
            put(out, [KeeWall0, KeeWall3][k % 2], AXIS[ATTIC] + Vec3::new(0.0, GROUND, back), turn(66.0 + 20.0 * k as f32), Vec3::new(2.15, 2.15, 2.15));
        }
    }
    put(out, VilYard, AXIS[ATTIC] + Vec3::Y * GROUND, Quat::IDENTITY, Vec3::new(5.0, 1.0, 5.0));
    let (low, high) = ([73.0, 65.6], [36.6, 88.0]);
    for k in 0..30 {
        let a = 62.0 + 8.0 * k as f32;
        beam(out, spot(ATTIC, low[0], a, low[1]), spot(ATTIC, high[0], a, high[1]), 2.4);
        for row in (0..14).filter(|&row| !LEAKS.contains(&(k, row))) {
            let (r, _, y) = shingle(k, row);
            let wide = 2.0 * r * 4.05f32.to_radians().tan();
            let pitch = Quat::from_rotation_z(-((high[1] - low[1]) / (low[0] - high[0])).atan());
            put(out, if (k + row) % 2 == 0 { GlaPlank0 } else { GlaPlank1 }, spot(ATTIC, r, a + 4.0, y + 0.10 * random((k * 31 + row * 7) as u32)), turn(a + 4.0) * pitch * Quat::from_rotation_y(std::f32::consts::FRAC_PI_2) * Quat::from_rotation_z(std::f32::consts::PI), Vec3::new(wide, 1.0, if random((k * 13 + row * 29) as u32) < 0.25 { 7.0 } else { 7.9 }));
        }
    }
}

/// `Event::Cue(8 * 1 + n)`의 소리.
pub const SOUNDS: [super::Sound; 8] = [
    // 걸쇠가 눌린 닻을 문다. "텅".
    (0.45, &[Note::new(&IRON, 0.0, 0.10, 420.0, 380.0, 0.9), Note::new(&WOOD, 0.01, 0.16, 140.0, 95.0, 0.8), Note::new(&IRON, 0.11, 0.08, 620.0, 600.0, 0.4)]),
    // 멈춤쇠가 튀어 오르고 통이 신음하며 구르기 시작한다.
    (0.62, &[Note::new(&IRON, 0.0, 0.30, 180.0, 150.0, 1.0), Note::new(&TAIKO, 0.02, 0.45, 70.0, 42.0, 0.9), Note::new(&WOOD, 0.30, 0.55, 62.0, 96.0, 0.7), Note::new(&HISS, 0.25, 0.9, 320.0, 240.0, 0.35), Note::new(&WOOD, 0.80, 0.45, 88.0, 66.0, 0.5)]),
    // 구르는 동안 돌짐이 덜컹거리고 멈춤쇠가 이를 탄다.
    (0.40, &[Note::new(&WOOD, 0.0, 0.14, 120.0, 82.0, 0.8), Note::new(&TAIKO, 0.06, 0.20, 84.0, 58.0, 0.6), Note::new(&IRON, 0.16, 0.05, 510.0, 490.0, 0.35), Note::new(&IRON, 0.32, 0.05, 530.0, 500.0, 0.35), Note::new(&WOOD, 0.40, 0.12, 104.0, 76.0, 0.5)]),
    // 통이 제자리에 내려앉고 멈춤쇠가 다시 문다.
    (0.62, &[Note::new(&TAIKO, 0.0, 0.50, 62.0, 36.0, 1.0), Note::new(&WOOD, 0.0, 0.26, 110.0, 70.0, 0.7), Note::new(&IRON, 0.13, 0.18, 300.0, 270.0, 0.6), Note::new(&HISS, 0.05, 0.7, 420.0, 260.0, 0.3)]),
    // 창살이 문지방 밑에 박힌다.
    (0.50, &[Note::new(&IRON, 0.0, 0.28, 230.0, 200.0, 0.9), Note::new(&TAIKO, 0.0, 0.25, 96.0, 60.0, 0.7), Note::new(&IRON, 0.10, 0.12, 540.0, 500.0, 0.3)]),
    super::QUIET,
    super::QUIET,
    super::QUIET,
];

/// `Event::Cue(8 * 1 + n)`이 난 자리에 피는 빛. `n`은 0에서 7까지다.
pub fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    let part = age / 54.0;
    match n {
        0 if age < 24.0 => fx::sparks(out, at + Vec3::Y * 0.1, age, (10, 2.2), seed),
        1 => fx::rubble(out, at + Vec3::Y * 3.4, age, (9, 0.06), 0x6a4a34, seed),
        2 => fx::rubble(out, at, age, (6, 0.07), 0x8f8676, seed),
        3 if part < 1.0 => {
            // 내려앉은 통의 널 사이에서 먼지가 피어오른다.
            for i in 0..14u32 {
                let way = Quat::from_rotation_y(TAU * i as f32 / 14.0) * Vec3::X;
                fx::puff(out, at + way * Vec3::new(13.0, 0.0, 10.0) * (0.7 + 0.3 * random(seed + i)) + Vec3::Y * (0.2 + 1.3 * part), 2.4, Vec3::new(0.30, 0.26, 0.21), (seed + i, part));
            }
        }
        4 if part < 1.0 => {
            for i in 0..6u32 {
                fx::puff(out, at + Vec3::new(0.0, 0.1 + 0.8 * part, 1.1 * i as f32 - 2.8), 1.1, Vec3::new(0.30, 0.26, 0.21), (seed + i, part));
            }
        }
        _ => {}
    }
}

/// 사람이 디디는 이 방의 모형. 발밑에 그림이 있는지 재는 시험이 읽는다.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[];

/// 길이 지나지만 `decor`에 발판이 없는 자리. 일부러 끊은 데와 `scene`이 그리는 움직이는 발판이다. 통이 구르는 자리다.
#[cfg(test)]
pub fn bare(p: Vec3) -> bool {
    p.x > AXIS[ATTIC].x + WEST.x - 1.2 && p.z > 40.0
}

/// 그림의 닻은 규칙의 닻과 같은 자리에 놓인다.
#[cfg(test)]
#[test]
fn the_anchors_are_drawn_where_they_are_trod() {
    let level = sim::level::Level::of(sim::castle::Place::Keep);
    for (n, s) in level.switches.iter().filter(|s| s.group == SPIN).enumerate() {
        let (x, z, size) = FURNITURE[0][ANCHORS[0][n]];
        assert!(s.pos.distance(west() + Vec3::new(x, size.y, z)) < 0.01, "{n} {}", s.pos);
    }
    assert!(FURNITURE.iter().zip(CRIBS).all(|(f, c)| f.len() == c.len()));
}
