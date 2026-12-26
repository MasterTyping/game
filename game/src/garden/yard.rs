//! 앞마당의 모습. 울타리 성의 창과 깃발, 문마다 그 방을 알리는 문장.

use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::LazyLock;

use glam::{Quat, Vec3};
use sim::World;
use sim::castle::Place;
use sim::current::Current;
use sim::garden::yard::{BASIN, DOORS, MOUNDS, TERRACE, terrace};
use sim::garden::{MAZE, MEADOW, MILL, TREE};
use sim::level::Level;

use super::WARM;
use crate::rooms::{candles, rose};
use crate::dressing::gothic;
use crate::models::{Rig, guidepost, hex, instance};
use crate::render::{GRASS, Instance, PLAIN, STONE};
use crate::shapes::Shape::*;
use crate::theatre::{stone, stream};

/// 성의 앞면과, 단마다의 서쪽 끝, 동쪽 끝, 높이.
const FRONT: f32 = -2.0;
const DECKS: [[f32; 3]; 3] = [[5.4, 21.4, 24.0], [21.4, 66.6, 12.0], [66.6, 82.0, 24.0]];

/// `at`은 방의 서쪽 끝 x다.
pub fn decor(out: &mut Vec<Instance>, level: &Level, at: f32) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(at + x, y, z);
    for [west, east, top] in DECKS {
        // 서쪽 끝에는 쏘기 안내판이 걸려 있다.
        for x in [west + 0.6, east - 0.6].into_iter().filter(|x| *x > 7.0) {
            gothic::pillar(out, v(x, 0.0, FRONT), Quat::IDENTITY, top - 1.0, false, WARM);
        }
    }
    for (x, y) in [(13.4, 9.0), (13.4, 16.0), (31.0, 7.5), (50.0, 7.5), (74.3, 8.5), (74.3, 15.5), (69.5, 19.5), (79.1, 19.5)] {
        gothic::window(out, v(x, y, FRONT), Quat::IDENTITY, [1.7, 3.0], WARM, Some(if y < 10.0 && x != 31.0 && x != 50.0 { hex(0xffb868) * 0.6 } else { hex(0x90b4c8) }));
    }
    for (x, y, cloth) in [(9.0, 17.0, 0), (17.8, 17.0, 1), (46.0, 8.6, 0), (54.0, 8.6, 1), (69.5, 13.0, 1), (79.1, 13.0, 0)] {
        drape(out, v(x, y, FRONT + 0.1), Quat::IDENTITY, [0x4a5f9c, 0x8c3a34][cloth]);
    }
    candles(out, at, &[
        // 문마다 옆에, 그리고 언덕 사이의 길에
        [13.4, 0.0, 3.8], [21.6, 0.0, 3.8], [15.0, 0.0, -0.9], [28.2, 0.0, -0.9], [44.6, 0.0, -0.9], [60.6, 0.0, -0.9], [71.4, 0.0, -0.9], [84.4, 0.0, -1.2],
        [22.4, 0.0, 14.0], [36.6, 0.0, 8.0], [36.6, 0.0, 18.0], [59.4, 0.0, 8.0], [59.4, 0.0, 18.0], [74.0, 0.0, 14.0], [82.0, 1.2, 16.0],
        // 두 팔의 홍예 앞
        [0.9, 0.0, 0.3], [0.9, 1.2, 10.6], [95.1, 0.0, 0.3], [95.1, 1.2, 10.6], [-4.2, 0.0, 7.3], [100.2, 0.0, 7.3],
        [39.0, 12.0, -7.3], [52.6, 12.0, -7.3], [19.6, 24.0, -7.2], [74.0, 24.0, -7.3], [88.0, 29.5, -7.4],
    ]);
    // 마당의 두 끝을 막는 큰 장미창
    rose(out, v(104.9, 22.0, 4.0), -FRAC_PI_2, 2.9);
    rose(out, v(-8.9, 22.0, 4.0), FRAC_PI_2, 2.9);
    horseshoe(out, at);
    let mut rig = Rig::new(out, Vec3::X * at, Quat::IDENTITY);
    // 떠 있는 테라스와 종루를 받치는 기둥
    rig.material = PLAIN;
    for (x, foot, head) in [(83.8, 0.0, 29.0), (92.3, 3.8, 29.0), (44.6, 12.0, 30.6), (51.4, 12.0, 30.6)] {
        gothic::pillar(rig.out, Vec3::new(at + x, foot, -8.0), Quat::IDENTITY, head, true, WARM);
    }
    // 승강기가 오르는 레일
    for (x, top) in [(36.0_f32, 11.4_f32), (79.8, 23.4)] {
        let count = (top / 4.0).round();
        for n in 0..count as u32 * 2 {
            let (side, y) = ([-1.7, 1.7][n as usize % 2], (n / 2) as f32 * top / count);
            rig.part(Shaft, [x + side, y, FRONT + 0.12], [0.3, top / count / 4.0, 0.36], 0x6a6e74);
        }
        for i in 1..(top / 2.5) as u32 {
            rig.turned(Shaft, Vec3::new(x + 1.7, i as f32 * 2.5, FRONT + 0.06), Quat::from_rotation_z(FRAC_PI_2), Vec3::new(0.18, 0.85, 0.18), hex(0x6a6e74));
        }
    }
    // 첫 팻말은 처음 선 두 사람과 겹치지 않게 앞에 둔다.
    for (x, y, turn) in [(6.6, 0.0, 0.0), (55.5, 12.0, 0.0), (28.6, 12.0, PI)] {
        guidepost(out, v(x, y, if y > 0.0 { -7.2 } else { -1.2 }), Quat::from_rotation_y(turn), 1.3);
    }
    let ways = &level.floor.as_ref().expect("정원이다").passages;
    for (n, way) in ways.iter().take(9).enumerate().filter(|(n, _)| n % 2 == 0) {
        crest(out, way.ends[0].0 + Vec3::new(0.0, 5.7, -0.8), n / 2);
    }
}

/// 뜰을 말편자처럼 감싸는 두 팔과 가라앉은 물터. 팔은 낮은 울타리 너머에 서서 카메라의 자리를 막지 않는다.
fn horseshoe(out: &mut Vec<Instance>, at: f32) {
    for (x, side, last) in [(-1.8, 1.0, YardArm), (97.8, -1.0, YardArmBroken)] {
        let turn = Quat::from_rotation_y(side * FRAC_PI_2);
        let spot = |x: f32, z: f32| Vec3::new(at + x, 0.0, z);
        for (shape, z) in [(YardArm, 0.3), (last, 7.3)] {
            stone(out, shape, spot(x, z), turn, Vec3::ONE);
        }
        stone(out, YardCorner, spot(x + side * 5.0, -3.2), Quat::from_rotation_y(if side > 0.0 { FRAC_PI_2 } else { 0.0 }), Vec3::ONE);
        stone(out, YardTower, spot(x - side * 2.4, 14.2), Quat::from_rotation_y(x), Vec3::ONE);
    }
    // 무너진 화단. 가장자리에 덤불이, 흙에 낮은 마른 잎이 남았다.
    for (n, [west, east, north, south, top]) in MOUNDS.into_iter().enumerate() {
        let mid = Vec3::new(at + (west + east) / 2.0, 0.0, (north + south) / 2.0);
        let turn = Quat::from_rotation_y(n as f32 * PI);
        stone(out, YardBed, mid, turn, Vec3::ONE);
        for (x, z, size) in [(-4.1, -3.1, 1.0), (-2.7, -3.3, 0.7), (4.0, -3.0, 0.9), (-4.2, 2.8, 0.8), (-1.6, 0.6, 0.45), (0.9, -1.7, 0.5), (1.9, 1.2, 0.4), (-2.9, -0.9, 0.5), (-0.4, 2.7, 0.55), (3.2, -0.5, 0.45)] {
            out.push(instance(Bush, mid + turn * Vec3::new(x, 0.0, z) + Vec3::Y * (top - 0.1), Quat::from_rotation_y(x), Vec3::splat(size), hex(0x5c7048).extend(1.0), GRASS));
        }
    }
    let (mid, _, deep) = BASIN;
    stone(out, YardBasin, mid + Vec3::X * at, Quat::IDENTITY, Vec3::ONE);
    // 양 끝의 휘어 오른 단. 판석이 뜯긴 흙과 기둥 밑에 덤불이 자랐다.
    for (side, shape) in [YardTerraceE, YardTerraceW].into_iter().enumerate() {
        stone(out, shape, terrace(side, 38.0, 0.0).0 + Vec3::X * at, Quat::from_rotation_y(side as f32 * PI), Vec3::ONE);
        for (r, a, size) in [[(36.6, 4.4, 0.6), (44.3, 11.4, 0.9), (43.2, 9.6, 0.6), (38.2, 16.6, 0.6), (46.4, 1.4, 0.7), (41.9, 14.8, 0.5), (47.0, 12.4, 1.0)], [(37.2, 11.6, 0.8), (36.2, 9.8, 0.5), (43.8, 4.0, 0.7), (45.3, 13.4, 0.9), (41.8, 1.4, 0.5), (47.2, 6.5, 1.0), (39.0, 18.0, 0.6)]][side] {
            let (spot, _) = terrace(side, r, a);
            out.push(instance(Bush, spot + Vec3::new(at, TERRACE.1 - 0.12, 0.0), Quat::from_rotation_y(a), Vec3::splat(size), hex(0x5c7048).extend(1.0), GRASS));
        }
    }
    stone(out, YardFountain, mid + Vec3::new(at, -deep, 0.0), Quat::IDENTITY, Vec3::ONE);
}

/// 문 너머의 방을 끝낼 때마다 그 문 위에서 바람 한 줄기가 불어 마른 분수로 모이고, 다섯이 모이면 성벽의 문으로 솟는다. 그 전에는 마른 물길이 옅게 비친다.
pub fn winds(out: &mut Vec<Instance>, world: &World, time: f32) {
    static LINES: LazyLock<[Current; 6]> = LazyLock::new(|| {
        let mid = BASIN.0;
        let from = |door: Vec3, n: f32| {
            let start = door + Vec3::new(0.0, 6.6, 1.6);
            let spin = |turn: f32, r: f32, y: f32| mid + Quat::from_rotation_y(n * TAU / 5.0 + turn) * Vec3::X * r + Vec3::Y * y;
            let high = start.y.max(9.0) + 2.5;
            vec![start, start + Vec3::new(0.0, 1.6, 3.0), start.lerp(spin(0.0, 8.0, 0.0), 0.5).with_y(high), spin(0.0, 7.5, 9.0), spin(1.1, 5.6, 6.6), spin(2.2, 3.6, 4.4), spin(3.2, 1.2, 2.4)]
        };
        let gate = DOORS[8];
        [
            from(Vec3::new(31.0, 0.0, -1.0), 2.6), from(DOORS[0], 0.6), from(DOORS[2], 0.0), from(DOORS[4], 3.1), from(DOORS[6], 2.1),
            vec![mid + Vec3::Y * 1.6, mid + Vec3::new(0.8, 6.0, 0.0), mid + Vec3::new(6.0, 11.0, -2.0), Vec3::new(64.0, 11.5, 6.0), gate + Vec3::new(-2.0, 7.0, 3.6), gate + Vec3::new(0.0, 2.6, 1.2)],
        ].map(|points| Current::new(&[&points]))
    });
    let done = [world.party.cleared.contains(&Place::Rooms), on(world, TREE), on(world, MEADOW), on(world, MAZE), on(world, MILL)];
    // 다섯이 모이는 물터에 사람이 들면 바람이 옅어져 몸이 묻히지 않는다.
    let inside = world.players.iter().flatten().any(|p| (p.pos - BASIN.0).with_y(0.0).length() < 11.0);
    let strength = if inside { 0.26 } else { 0.5 };
    for (n, line) in LINES.iter().enumerate() {
        let blows = done.get(n).copied().unwrap_or_else(|| done.iter().all(|d| *d));
        if blows || n < 5 {
            let mut line = line.clone();
            line.flow = if blows { 1.0 } else { 0.0 };
            stream(out, &line, 300 + n as u32, time, if blows { strength } else { 0.35 }, &[]);
        }
    }
}

fn on(world: &World, group: usize) -> bool {
    world.level.group_on(group, world.tick)
}

/// 문 위의 문장: 나무, 꽃, 산울타리, 바람개비, 깃발.
fn crest(out: &mut Vec<Instance>, at: Vec3, room: usize) {
    let mut rig = Rig { material: STONE, ..Rig::new(out, at, Quat::IDENTITY) };
    rig.part(Roundel, [0.0; 3], [1.0; 3], WARM);
    rig.material = PLAIN;
    // 짙은 나무와 산울타리가 그늘진 돌에 묻히지 않게 밝은 바탕을 댄다.
    rig.turned(Cylinder, Vec3::Z * 0.09, Quat::from_rotation_x(FRAC_PI_2), Vec3::new(1.36, 0.04, 1.36), hex(0x9aa0a2));
    match room {
        0 => rig.part(OakTree, [0.0, -0.45, 0.16], [0.25, 0.25, 0.12], WARM),
        1 => rig.part(Bloom, [0.0, 0.0, 0.18], [0.5, 0.5, 0.3], 0xb04c66),
        2 => rig.part(HedgeRow, [0.0, -0.4, 0.16], [0.42, 0.34, 0.14], 0xffffff),
        3 => rig.part(Pinwheel, [0.0, 0.0, 0.25], [0.62; 3], 0xffffff),
        _ => rig.part(Crenel, [0.0, -0.4, 0.16], [0.46, 0.55, 0.2], WARM),
    }
}

/// 벽에 드리운 천.
pub(super) fn drape(out: &mut Vec<Instance>, at: Vec3, turn: Quat, cloth: u32) {
    gothic::banner(out, at + Vec3::Y * 1.5 - turn * Vec3::Z * 0.1, turn, 3.8, hex(cloth) * 0.6);
}
