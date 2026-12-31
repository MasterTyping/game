//! 새 2층 "당목의 종탑"의 모습. 자리와 부딪히는 것은 `sim::belfry`가, 모형의 크기는 `assets/scans/belfry.py`와 `bel_*.py`가 정한다.
//!
//! 여기서는 모든 방이 함께 쓰는 탑을 그린다. 다섯 방이 같은 탑이라 어느 방에서든 위아래의 길과 불이 제 높이에 보인다.
//! 방마다의 것은 `belfry/<방>.rs`에 있다. 방을 짓는 사람은 그 파일과 `Shape`의 제 칸과 `bel_<방>.py`만 고친다.

pub mod dial;
pub mod drum;
pub mod lodge;
pub mod peal;
pub mod porch;
pub mod scale;

use std::f32::consts::TAU;
use std::sync::LazyLock;

use glam::{Quat, Vec3};
use sim::World;
use sim::belfry::{AXIS, BRIDGES, CROWN, DIAL, GATE, OUTER, PEAL, PORCH, SHAFT, STOREY, UPPER, WALL, lamps, mirror, spot, turn};
use sim::castle::Place;
use sim::level::{Switch, SwitchKind};

use crate::hall::Mood;
use crate::models::{hex, instance, random};
use crate::render::{GLOW, Instance};
use crate::roof::{FLAME, RIDGES, put};
use crate::shapes::Shape::{self, *};
use crate::sound::Note;
use crate::works::Works;
use crate::{fx, worn};

const KIT: &[(Shape, &str)] = &[
    (BelWall0, "BelWall0"),
    (BelWall1, "BelWall1"),
    (BelWall2, "BelWall2"),
    (BelWall3, "BelWall3"),
    (BelWallGate, "BelWallGate"),
    (BelDoor, "BelDoor"),
    (BelOuter, "BelOuter"),
    (BelOuterGate, "BelOuterGate"),
    (BelParapet, "BelParapet"),
    (BelLane, "BelLane"),
    (BelDeck, "BelDeck"),
    (BelDeckB, "BelDeckB"),
    (BelDeckIn, "BelDeckIn"),
    (BelDeckMid, "BelDeckMid"),
    (BelBridge, "BelBridge"),
    (BelTongue, "BelTongue"),
    (BelTongueB, "BelTongueB"),
    (BelFlight, "BelFlight"),
    (BelFlightB, "BelFlightB"),
    (BelStep, "BelStep"),
    (BelBeam, "BelBeam"),
    (BelAxle, "BelAxle"),
    (BelBell, "BelBell"),
    (BelYoke, "BelYoke"),
    (BelWheel, "BelWheel"),
    (BelKey, "BelKey"),
    (BelCrank, "BelCrank"),
];

/// `shapes::PACKS`에 드는 종탑의 묶음. 맨 앞이 그림을 가진 함께 쓰는 GLB이고, 나머지는 그 그림을 재질의 이름으로 빌린다. 차례는 `Shape`의 칸과 같다.
pub const FILES: &[(&[u8], &[(Shape, &str)])] = &[
    (include_bytes!("../assets/scans/belfry.glb"), KIT),
    (include_bytes!("../assets/scans/bel_porch.glb"), porch::PARTS),
    (include_bytes!("../assets/scans/bel_scale.glb"), scale::PARTS),
    (include_bytes!("../assets/scans/bel_drum.glb"), drum::PARTS),
    (include_bytes!("../assets/scans/bel_lodge.glb"), lodge::PARTS),
    (include_bytes!("../assets/scans/bel_peal.glb"), peal::PARTS),
    (include_bytes!("../assets/scans/bel_dial.glb"), dial::PARTS),
];

/// 모형은 `FILES`에 있어 `kits`는 비었다. 알림의 번호는 방마다 다르게 쓴다: 방 n은 8n부터 여덟 개다.
pub const WORKS: Works = Works { kits: &[], standing: &[], plain: &[], jutting: &[], scene, cue, sounds: SOUNDS.as_flattened() };

/// 가장 큰 값과 음표.
type Sound = (f32, &'static [Note]);
const QUIET: Sound = (0.0, &[]);
static SOUNDS: [[Sound; 8]; 6] = [porch::SOUNDS, scale::SOUNDS, drum::SOUNDS, lodge::SOUNDS, peal::SOUNDS, dial::SOUNDS];

fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    let rooms = [porch::cue, scale::cue, drum::cue, lodge::cue, peal::cue, dial::cue];
    if let Some(own) = rooms.get(usize::from(n / 8)) {
        own(out, at, n % 8, age, seed);
    }
}

/// 벽에 난 문의 각과 바닥의 높이. 맨 앞은 둑길에서 드는 데다.
const DOORS: [[f32; 2]; 7] = [BRIDGES[0], GATE, BRIDGES[1], BRIDGES[2], BRIDGES[3], BRIDGES[4], UPPER];
/// 벽 한 조각의 각.
const PIECE: f32 = 45.0;
/// 꼭대기 바닥 밑에서 벽이 끝나고 흉벽이 시작하는 높이.
const TOP: f32 = CROWN - 2.0;

pub fn decor(out: &mut Vec<Instance>) {
    (PORCH..=PEAL).for_each(|room| tower(out, room));
    porch::decor(out);
    scale::decor(out);
    drum::decor(out);
    lodge::decor(out);
    peal::decor(out);
    dial::decor(out);
    for room in PORCH..=DIAL {
        lamps(room).iter().for_each(|&at| lamp(out, at));
    }
}

/// 켜진 등 하나. 불꽃은 `scene`이 그린다.
pub fn lamp(out: &mut Vec<Instance>, at: Vec3) {
    let turn = Quat::from_rotation_y(at.x + at.z);
    put(out, VilLamp, at, turn, Vec3::ONE);
    out.push(instance(VilLampGlass, at, turn, Vec3::ONE, (hex(0xffb060) * 1.8).extend(1.0), GLOW));
}

/// 이웃 방의 등. 어느 방에서든 위아래 방의 불이 보인다. `room`의 자리로 옮겨 돌려준다.
/// 두 방이 같은 다리에 저마다 세운 등은 하나만 남긴다.
fn within(room: usize) -> &'static [Vec3] {
    static ALL: LazyLock<Vec<Vec<Vec3>>> = LazyLock::new(|| {
        (PORCH..=PEAL).map(|room| {
            let mut all = lamps(room).to_vec();
            let own = all.len();
            for n in (PORCH..=PEAL).filter(|n| *n != room) {
                for p in lamps(n).iter().map(|p| *p - AXIS[n]).filter(|p| p.with_y(0.0).length() < WALL && p.y < CROWN - 2.0) {
                    if all.iter().all(|q| q.distance(p + AXIS[room]) > 1.5) {
                        all.push(p + AXIS[room]);
                    }
                }
            }
            all.split_off(own)
        }).collect()
    });
    ALL.get(room).map_or(&[], Vec::as_slice)
}

/// 어느 방에서나 똑같이 보이는 탑. 방마다 제 축에 한 채씩 선다. 방의 장치가 멎은 모습은 방마다의 `still`이 그린다.
fn tower(out: &mut Vec<Instance>, room: usize) {
    let mut at = |shape: Shape, a: f32, y: f32| put(out, shape, AXIS[room] + Vec3::Y * y, turn(a), Vec3::ONE);
    // 벽. 문이 있는 줄은 문의 높이에 맞추어 쌓는다.
    let outside = |a: f32| room == PEAL || room == PORCH && (90.0..=270.0).contains(&a);
    for k in 0..(360.0 / PIECE) as u32 {
        let a = k as f32 * PIECE;
        let off = DOORS.iter().find(|d| d[0] == a).map_or(0.0, |d| d[1].rem_euclid(STOREY));
        for n in -2..=(TOP / STOREY) as i32 {
            let y = n as f32 * STOREY + off;
            let door = DOORS.iter().position(|d| *d == [a, y]);
            if y >= -STOREY && y < TOP {
                at(if door.is_some() { BelWallGate } else { [BelWall0, BelWall1, BelWall2, BelWall3][(k * 5 + (n + 2) as u32 * 3 + k * n.unsigned_abs() / 2) as usize % 4] }, a, y);
            }
            if y < TOP && outside(a) {
                at(if door.is_some_and(|d| d < 2 || d == 6) { BelOuterGate } else { BelOuter }, a, y);
            }
            // 둑길에서 드는 데는 뚫려 있다. 바깥에서 본 윗문은 짝을 돌려 세운다.
            match door {
                Some(0) if room == PORCH => {}
                Some(6) if room == PEAL => {}
                Some(_) => at(BelDoor, a, y),
                None => {}
            }
        }
    }
    if room == PEAL {
        put(out, BelDoor, spot(room, WALL + OUTER, UPPER[0], UPPER[1]), turn(UPPER[0] + 180.0), Vec3::ONE);
    }
    let mut at = |shape: Shape, a: f32, y: f32| put(out, shape, AXIS[room] + Vec3::Y * y, turn(a), Vec3::ONE);
    for (n, [a, y]) in BRIDGES.into_iter().enumerate().skip(1) {
        // 셋째 다리는 숙소의 고리 마루가 덮는다.
        if n != 3 {
            // 회랑의 끝과 겹치는 데에서 두 겉이 다투지 않게 조금 띄운다.
            at(BelBridge, a, y + 0.02);
        }
        match n {
            // 저울 방에서는 이 널이 목표 문을 가린다.
            2 | 3 if [room, n] != [sim::belfry::SCALE, 2] => at(BelTongue, a, y),
            4 => at(BelTongueB, a, y),
            _ => {}
        }
    }
    for k in 0..24 {
        let (shape, a) = (if k % 2 == 0 { BelDeck } else { BelDeckB }, k as f32 * 15.0);
        at(shape, a, sim::belfry::lodge::FLOOR);
        at(shape, a, CROWN);
    }
    // 마당의 안쪽 마루. 올라서는 아귀는 비었다.
    let [from, to] = [sim::belfry::peal::HATCH[1] + 2.0, sim::belfry::peal::HATCH[0] + 360.0];
    let step = (to - from) / 16.0;
    (0..16).for_each(|k| at(BelDeckIn, from + step * (k as f32 + 0.5), CROWN));
    at(BelDeckMid, 0.0, CROWN);
    for k in 0..24 {
        let a = k as f32 * 15.0;
        // 덧문이 넘어진 데는 벽머리만 남았다.
        let open = sim::belfry::slope::OPEN - 3.0 > ((a - sim::belfry::slope::SHUTTER + 180.0).rem_euclid(360.0) - 180.0).abs();
        put(out, BelParapet, AXIS[room] + Vec3::Y * if open { TOP - 0.25 } else { TOP }, turn(a), if open { Vec3::new(1.0, 0.10, 1.0) } else { Vec3::ONE });
    }
    put(out, WellFloor, AXIS[room] + Vec3::Y * 0.0, Quat::IDENTITY, Vec3::new(1.24, 1.0, 1.24));

    // 탑의 축과, 벽에서 벽까지 걸려 그것을 인 두 들보. 저울 방에서 문을 보는 눈앞을 지나지 않게 비스듬히 건다.
    (2..6).for_each(|n| put(out, BelAxle, AXIS[room] + Vec3::Y * STOREY * n as f32, Quat::from_rotation_y(n as f32 * 1.3), Vec3::ONE));
    for (a, y) in [(60.0, 13.55), (120.0, 13.05), (135.0, CROWN - 1.05)] {
        beam(out, spot(room, WALL + 0.5, a, y), spot(room, WALL + 0.5, a + 180.0, y), 1.5);
    }
    for still in [porch::still, scale::still, drum::still, lodge::still, peal::still] {
        still(out, room);
    }
    within(room).iter().for_each(|&p| lamp(out, p));
}

/// `sim::belfry::lanes`가 깐 두 나선의 회랑.
pub fn lanes(out: &mut Vec<Instance>, room: usize, all: &[[f32; 3]]) {
    for &[from, to, y] in all {
        for k in 0..((to - from) / 15.0).round() as u32 {
            let a = from + 15.0 * (k as f32 + 0.5);
            put(out, BelLane, spot(room, 0.0, 0.0, y), turn(a), Vec3::ONE);
            put(out, BelLane, spot(room, 0.0, 0.0, y), turn(mirror(a)), Vec3::ONE);
        }
    }
}

/// `sim::belfry::flights`가 놓은 두 나선의 곧은 계단.
pub fn flights(out: &mut Vec<Instance>, room: usize, all: &[[f32; 2]]) {
    for &[from, low] in all {
        put(out, BelFlight, spot(room, 0.0, 0.0, low), turn(from), Vec3::ONE);
        put(out, BelFlightB, spot(room, 0.0, 0.0, low), turn(mirror(from)), Vec3::ONE);
    }
}

/// `sim::belfry::spiral`이 놓은 멎은 나선. 디딤널마다 축에서 뻗은 살이 받친다.
pub fn spiral(out: &mut Vec<Instance>, room: usize, r: f32, [ends, rise]: [[f32; 2]; 2]) {
    let count = ((ends[1] - ends[0]) / 5.0).ceil();
    for k in 0..count as u32 {
        let t = (k as f32 + 0.5) / count;
        let (a, y) = (ends[0] + (ends[1] - ends[0]) * t, rise[0] + (rise[1] - rise[0]) * t);
        put(out, BelStep, spot(room, r, a, y), turn(a), Vec3::new(1.0, 1.0, r / 10.2));
        beam(out, spot(room, 0.4, a, y - 0.24), spot(room, r - 1.7, a, y - 0.24), 0.55);
    }
}

/// 두 점 사이의 들보. `thick`이 1이면 폭이 0.42다.
pub fn beam(out: &mut Vec<Instance>, from: Vec3, to: Vec3, thick: f32) {
    put(out, BelBeam, from, Quat::from_rotation_arc(Vec3::Y, (to - from).normalize()), Vec3::new(thick, from.distance(to), thick));
}

/// 길옆에 걸린 갈고리와, 층을 끝내는 자리. 뒤의 것은 규칙만 있고 보이지 않는다.
pub fn gear(out: &mut Vec<Instance>, s: &Switch, on: bool, time: f32) {
    if matches!(s.kind, SwitchKind::Orb(_)) {
        porch::gear(out, s.pos, on, time);
    }
}

/// 탑 바깥. 안개 속의 골짜기와 숲이다. 탑 속의 방에서는 보이지 않는다.
pub fn surround(out: &mut Vec<Instance>, room: usize) {
    let (ground, near) = match room {
        PORCH => (-11.6, 27.0),
        PEAL => (-13.0, 46.0),
        DIAL => (-2.6, 34.0),
        _ => return,
    };
    if room == DIAL {
        dial::tower(out);
    }
    let foot = AXIS[room] + Vec3::Y * ground;
    put(out, VilYard, foot, Quat::IDENTITY, Vec3::new(4.0, 1.0, 4.0));
    for ridge in RIDGES {
        put(out, ridge, foot - Vec3::Y * 4.0, Quat::from_rotation_y(0.7), Vec3::new(150.0, 62.0, 150.0));
    }
    let road = |p: Vec3| match room {
        PORCH => sim::belfry::porch::BANKS.iter().flatten().any(|q| q.with_y(0.0).distance(p.with_y(0.0)) < 6.5),
        // 큰 문은 탑에 있다. 그 자리는 탑이 차지한다.
        DIAL => p.x < AXIS[DIAL].x - 30.0,
        _ => false,
    };
    for n in 0..110u32 {
        let luck = |k: u32| random(n * 29 + k + 16100 + room as u32 * 700);
        let (a, r) = (360.0 * luck(0), near + 46.0 * luck(1));
        let at = spot(room, r, a, ground - 0.3);
        if road(at) {
            continue;
        }
        let (shape, size) = [(VilTree, 1.3), (VilDeadTree, 1.4), (VilTreeB, 1.3), (VilBoulder, 1.6), (VilDeadTree, 1.1), (VilTree, 1.6)][n as usize % 6];
        put(out, shape, at, Quat::from_rotation_y(luck(2) * TAU), Vec3::splat(size * (0.8 + 0.6 * luck(3))));
    }
}

/// 탑 속은 등불과 놋쇠의 빛이고 안개가 들지 않는다. 문과 꼭대기 마당을 지나며 차츰 바뀐다.
pub fn gloom(world: &World, t: f32, mood: &mut Mood) {
    let Some(room) = world.room().filter(|_| world.place() == Place::Belfry) else { return };
    let deep = |p: Vec3| {
        let r = p.with_y(0.0).distance(AXIS[room]);
        let part = match room {
            DIAL => 0.0,
            PORCH => (24.0 - r) / 6.0,
            PEAL => ((CROWN - p.y) / 3.0).min(WALL + 1.0 - r),
            _ => 1.0,
        }
        .clamp(0.0, 1.0);
        part * part * (3.0 - 2.0 * part)
    };
    let (sum, count) = world.players.iter().flatten().filter(|p| p.active()).fold((0.0, 0.0), |(s, n), p| (s + deep(p.prev_pos.lerp(p.pos, t)), n + 1.0));
    let deep = if count > 0.0 { sum / count } else { 0.0 };
    let toward = |from: Vec3, to: [f32; 3]| from.lerp(Vec3::from(to), deep);
    mood.low = toward(mood.low, [0.150, 0.126, 0.104]);
    mood.high = toward(mood.high, [0.215, 0.200, 0.186]);
    mood.mist = toward(mood.mist, [0.052, 0.040, 0.030]);
    mood.key *= 1.0 - 0.4 * deep;
}

fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let Some(room) = world.room() else { return };
    for (n, &at) in lamps(room).iter().chain(within(room)).enumerate() {
        worn::fire(out, at + FLAME - Vec3::Y * 0.05, 0.22, 1.0, time, n as u32 * 7);
    }
    // 통 속에 떠도는 먼지. 등불을 지날 때만 반짝인다.
    if room != DIAL {
        for k in 0..60u32 {
            let luck = |n: u32| random(k * 13 + n + 17300);
            let life = (time * 0.02 * (0.6 + luck(0)) + luck(1)).fract();
            let at = spot(room, SHAFT * luck(2).sqrt(), 360.0 * luck(3) + time * 1.5, (life * 1.2 + luck(4) * 6.0) * STOREY);
            fx::sprite(out, at, 0.05, (hex(0xffc890), 0.5 * (life * TAU / 2.0).sin()), (0, 0.0, 0.0));
        }
    }
    match room {
        sim::belfry::PORCH => porch::scene(out, world, time, t),
        sim::belfry::SCALE => scale::scene(out, world, time, t),
        sim::belfry::DRUM => drum::scene(out, world, time, t),
        sim::belfry::LODGE => lodge::scene(out, world, time, t),
        sim::belfry::PEAL => peal::scene(out, world, time, t),
        _ => dial::scene(out, world, time, t),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::belfry::{WIDE, between, polar};

    /// 걷는 데마다 발밑에 그림이 있다. 마루와 회랑과 계단의 모형이 규칙의 자리를 덮는다.
    #[test]
    fn every_road_is_drawn_underfoot() {
        let mut out = vec![];
        decor(&mut out);
        let floors = [BelLane, BelDeck, BelDeckB, BelDeckIn, BelDeckMid, BelBridge, BelTongue, BelTongueB, BelFlight, BelFlightB, BelStep, WellFloor, BelWallGate];
        let floors: Vec<u32> = [&floors[..], porch::FLOORS, scale::FLOORS, drum::FLOORS, lodge::FLOORS, peal::FLOORS, dial::FLOORS].concat().into_iter().map(|s| s as u32).collect();
        let models = crate::shapes::pack(crate::shapes::BELFRY);
        let common = crate::shapes::build();
        let mesh = |shape: u32| match crate::shapes::packed(shape) {
            Some((_, n)) => &models.vertices[models.ranges[n].start as usize..models.ranges[n].end as usize],
            None => &common.vertices[common.ranges[shape as usize].start as usize..common.ranges[shape as usize].end as usize],
        };
        let mut missing = vec![];
        let mut level = sim::level::Level::of(sim::castle::Place::Belfry);
        // 꼭대기를 지나온 뒤의 첫 방은 다른 길이다.
        for (room, back) in (PORCH..=DIAL).map(|n| (n, false)).chain([(PORCH, true)]) {
            let floor = level.floor.as_mut().unwrap();
            floor.visited[PEAL] = back;
            for [road, _] in sim::belfry::roads(floor, room) {
                for pair in road.windows(2) {
                    let p = pair[0].midpoint(pair[1]);
                    let under = out.iter().filter(|i| floors.contains(&i.shape) && i.model.w_axis.truncate().distance(p) < 80.0).any(|i| {
                        let back = i.model.inverse();
                        mesh(i.shape).chunks_exact(3).any(|tri| {
                            let [a, b, c] = [0, 1, 2].map(|k| tri[k].position);
                            // 널 사이의 틈으로 빠지지 않게 세 자리에서 잰다.
                            [Vec3::ZERO, Vec3::new(0.11, 0.0, 0.07), Vec3::new(-0.09, 0.0, 0.15)].into_iter().any(|off| hit(back.transform_point3(p + off + Vec3::Y * 0.6), back.transform_vector3(Vec3::NEG_Y), [a, b, c]).is_some_and(|d| d < 1.3))
                        })
                    });
                    if !under && !gap(room, p) {
                        missing.push((room, polar(room, p), p.y));
                    }
                }
            }
        }
        assert!(missing.is_empty(), "{missing:?}");
    }

    /// 방마다 비었다고 적은 데와, 문을 지나는 벽 속.
    fn gap(room: usize, p: Vec3) -> bool {
        let [r, a] = polar(room, p);
        let bare = [porch::bare, scale::bare, drum::bare, lodge::bare, peal::bare, dial::bare][room];
        bare(p) || r > WALL - 0.4 && r < OUTER + 0.4 && DOORS.iter().any(|d| between(d[0], a) < WIDE)
    }

    /// 어느 방에서 보아도 등이 두 겹으로 서지 않는다.
    #[test]
    fn no_lamp_stands_twice() {
        for room in PORCH..=PEAL {
            let all = [lamps(room), within(room)].concat();
            assert!(all.iter().enumerate().all(|(n, p)| all[..n].iter().all(|q| p.distance(*q) > 1.5)), "{room}");
        }
    }

    fn hit(from: Vec3, way: Vec3, [a, b, c]: [Vec3; 3]) -> Option<f32> {
        let (u, v) = (b - a, c - a);
        let n = way.cross(v);
        let det = u.dot(n);
        if det.abs() < 1e-9 {
            return None;
        }
        let s = from - a;
        let x = s.dot(n) / det;
        let q = s.cross(u);
        let y = way.dot(q) / det;
        let d = v.dot(q) / det;
        (x >= 0.0 && y >= 0.0 && x + y <= 1.0 && d >= 0.0).then_some(d)
    }
}
