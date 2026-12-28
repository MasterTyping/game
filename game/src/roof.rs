//! 새 1층 "너새의 지붕"의 모습. 자리는 `sim::roof`가, 모형의 크기는 `assets/dressing/roof.py`가 정한다.

use std::f32::consts::FRAC_PI_2;

use glam::{Quat, Vec3};
use sim::World;
use sim::level::{Block, Level};
use sim::roof::{COTS, LOFT, ROW, height, lie, posts, decks, spot, THICK};

use crate::devices;
use crate::dressing::gothic;
use crate::models::{Rig, Theme, hex, instance};
use crate::render::{BRICK, Instance, PLAIN, STONE};
use crate::shapes::Shape::{self, *};
use crate::works::Works;

pub const THEME: Theme = Theme {
    floor: (STONE, 0x9ea2a4),
    wall: (STONE, 0x7e8488),
    hedge: (STONE, 0x646a6e),
    trim: 0xaeb2b4,
    cloths: [0x5e6e78, 0x76785e, 0x5a6470, 0x6c6a5c, 0x66707a],
    green: false,
};

/// 멀리 두른 산. 그림자의 범위에 걸치면 마을을 통째로 가리므로 그림자를 드리우지 않는다.
pub const DISTANT: &[Shape] = &[];

const KIT: &[(Shape, &str)] = &[
    (RoofCellarStone, "RoofCellarStone"),
    (RoofDeck, "RoofDeck"),
    (RoofRow, "RoofRow"),
    (RoofPole, "RoofPole"),
    (RoofLash, "RoofLash"),
    (RoofDoor, "RoofDoor"),
    (RoofSail, "RoofSail"),
    (RoofCotA, "RoofCotA"),
    (RoofCotB, "RoofCotB"),
    (RoofBowl, "RoofBowl"),
    (RoofTools, "RoofTools"),
    (RoofGallows, "RoofGallows"),
    (RoofNet, "RoofNet"),
];

pub const WORKS: Works = Works {
    kits: &[(include_bytes!("../assets/dressing/roof.glb"), KIT)],
    standing: &[(RoofDoor, [Vec3::new(-4.1, 0.0, -0.1), Vec3::new(4.1, 10.2, 1.2)])],
    plain: &[],
    jutting: &[],
    scene,
    cue: |_, _, _, _, _| {},
    sounds: &[],
};

/// `roof.py`의 널 한 토막의 길이. 길에 맞추어 조금 늘인다.
const TREAD: f32 = 2.589;

fn put(out: &mut Vec<Instance>, shape: Shape, at: Vec3, turn: Quat, size: Vec3) {
    out.push(instance(shape, at, turn, size, Vec3::splat(1.1).extend(1.0), PLAIN));
}

/// 두 점 사이에 묶은 장대.
fn pole(out: &mut Vec<Instance>, from: Vec3, to: Vec3) {
    let way = to - from;
    put(out, RoofPole, from, Quat::from_rotation_arc(Vec3::Y, way.normalize()), Vec3::new(1.0, way.length() / 4.0, 1.0));
}

pub fn decor(out: &mut Vec<Instance>, _: &Level) {
    out.push(instance(RoofCellarStone, Vec3::new(24.0, 10.0, 0.0), Quat::IDENTITY, Vec3::ONE, (hex(THEME.trim) * 2.0).extend(1.0), BRICK));
    for ends in decks() {
        let (at, turn, long) = lie(ends);
        put(out, RoofDeck, at, turn, Vec3::new(long / TREAD, 1.0, 1.0));
    }
    // 장대는 바닥에서 널 밑까지 이어 묶고, 옆의 장대와 하나 걸러 버팀목으로 잇는다.
    let feet: Vec<[Vec3; 2]> = posts().collect();
    for (n, [foot, top]) in feet.iter().enumerate() {
        let count = (foot.distance(*top) / 4.0).ceil().max(1.0);
        for k in 0..count as u32 {
            let at = |k: u32| foot.lerp(*top, k as f32 / count);
            pole(out, at(k), at(k + 1));
            put(out, RoofLash, at(k + 1) - Vec3::Y * if k + 1 == count as u32 { 0.25 } else { 0.0 }, Quat::from_rotation_y(n as f32), Vec3::ONE);
        }
        // 둘씩 짝이라 같은 줄의 다음 장대는 둘 뒤다.
        if let Some([next, high]) = feet.get(n + 2).filter(|[next, _]| n % 4 == 1 && next.distance(*foot) < 10.0) {
            pole(out, foot.lerp(*top, 0.45), next.lerp(*high, 0.94));
        }
    }
    // 사람을 받는 그물
    for n in 0..9 {
        let a = 212.0 + n as f32 * 18.5;
        put(out, RoofNet, spot(16.6, a, 4.6), Quat::from_rotation_y(a.to_radians()), Vec3::new(1.0, 1.0, 1.05));
    }
    put(out, RoofDoor, Vec3::new(24.0, 0.0, -23.45), Quat::IDENTITY, Vec3::ONE);
    put(out, RoofSail, Vec3::new(5.6, 6.6, 12.6), Quat::from_rotation_y(0.45), Vec3::ONE);
    for ((at, turn), shape) in COTS.into_iter().zip([RoofCotA, RoofCotB]) {
        put(out, shape, at, Quat::from_rotation_y(turn), Vec3::ONE);
    }
    for at in [Vec3::new(5.2, 0.0, -4.2), Vec3::new(5.75, 0.0, -4.0)] {
        put(out, RoofBowl, at, Quat::IDENTITY, Vec3::splat(1.3));
    }
    put(out, RoofTools, Vec3::new(8.2, 0.0, 9.0), Quat::from_rotation_y(0.7), Vec3::ONE);
    put(out, RoofTools, Vec3::new(37.0, 0.0, -9.0), Quat::from_rotation_y(-0.8), Vec3::ONE);
    for (at, turn) in FRAMES {
        put(out, RoofGallows, at, Quat::from_rotation_y(turn), Vec3::ONE);
    }
    // 처마 끝의 창 너머가 다음 길이다.
    gothic::window(out, Vec3::new(15.6, LOFT + 3.6, -21.6), Quat::from_rotation_y(0.36), [3.4, 6.6], THEME.trim, Some(hex(0xffc890) * 1.3));
    let flame = hex(gothic::style(sim::castle::Place::Roof).lamp);
    let deck = [(18.6, 158.0), (18.6, 182.0), (18.6, 220.0), (18.6, 238.0), (18.6, 334.0), (18.6, 362.0), (18.6, 396.0)].map(|(r, a)| spot(r, a, height(a) - 0.03));
    let floor = [Vec3::new(2.6, 0.0, -6.6), Vec3::new(19.2, 0.0, -20.8), Vec3::new(28.8, 0.0, -20.8), Vec3::new(18.9, 0.0, -9.6), Vec3::new(39.5, 0.0, 6.0), Vec3::new(24.0, 0.0, 14.0), Vec3::new(8.0, 6.0, -14.6), Vec3::new(31.8, 16.0, -20.2), Vec3::new(13.8, LOFT, -17.0), Vec3::new(20.8, LOFT, -19.6)];
    deck.into_iter().chain(floor).for_each(|at| gothic::candelabrum(out, at, Quat::IDENTITY, flame));
}

/// 방 바깥을 두르는 산과 나무. `only`가 지나간 뒤에 불려 방에서 멀어도 지워지지 않는다.
pub fn surround(_out: &mut Vec<Instance>) {}

/// 두레박을 매단 틀의 자리와 각.
const FRAMES: [(Vec3, f32); 2] = [(Vec3::new(12.3, 6.0, -6.4), 0.25), (Vec3::new(22.2, LOFT, -14.0), 0.44)];

/// 짝이 끌어 올려 주는 다리의 널. 밧줄의 매듭에만 발판과 같은 빛깔이 있다.
pub fn bridge(rig: &mut Rig, b: &Block, color: Vec3) {
    let top = Vec3::Y * THICK / 2.0;
    rig.material = PLAIN;
    rig.turned(RoofRow, top, Quat::IDENTITY, Vec3::new((b.half.x * 2.0 - 0.1) / TREAD, 1.0, b.half.z / ROW), Vec3::splat(1.1));
    for z in [-1.0, 1.0] {
        rig.turned(RoofLash, top + Vec3::new(0.0, 0.0, z * (b.half.z - 0.1)), Quat::from_rotation_z(FRAC_PI_2), Vec3::splat(0.6), devices::kindled(color) * 1.6);
    }
}

/// 두레박의 밧줄. 틀의 도르래까지 이어진다.
fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let Some(floor) = &world.level.floor else { return };
    let lamps = [158.0, 182.0, 220.0, 238.0, 334.0, 362.0, 396.0].map(|a| spot(18.6, a, height(a) + 1.9));
    crate::roof_air::air(out, world, time, t, &[], &lamps);
    for (m, (at, turn)) in floor.movers.iter().zip(FRAMES) {
        let block = &world.level.blocks[m.block];
        let wheel = at + Quat::from_rotation_y(turn) * Vec3::new(1.7, 3.0, 0.0);
        if m.group.is_some_and(|g| world.level.group_on(g, world.tick)) {
            for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let ring = block.center + Vec3::Y * 2.4;
                devices::cord(out, CordRope, block.center + Vec3::new(x * block.half.x * 0.9, 0.3, z * block.half.z * 0.9), ring, 0.8);
            }
            devices::cord(out, CordRope, block.center + Vec3::Y * 2.4, wheel, 1.2);
        }
    }
}
