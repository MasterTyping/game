//! 새 1층 "너새의 지붕"의 모습. 자리는 `sim::roof`가, 모형의 크기는 `assets/dressing/roof.py`가 정한다.

use glam::{Quat, Vec3};
use sim::World;
use sim::level::{Block, Level};
use sim::roof::{ROW, decks, height, lie, posts, spot, stages, THICK};

use crate::devices;
use crate::dressing::gothic;
use crate::models::{Rig, Theme, hex, instance};
use crate::render::{Instance, PLAIN, STONE};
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
    standing: &[],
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
    for (ends, half) in stages() {
        let (at, turn, long) = lie(ends);
        put(out, RoofDeck, at, turn, Vec3::new(long / TREAD, 1.0, half / sim::roof::HALF));
    }
    let flame = hex(gothic::style(sim::castle::Place::Roof).lamp);
    [308.0, 330.0, 423.0, 440.0, 470.0, 515.0, 540.0].into_iter().for_each(|a| gothic::candelabrum(out, spot(18.6, a, height(a) - 0.03), Quat::IDENTITY, flame));
}

/// 짝이 끌어 올려 주는 다리의 널. 밧줄의 매듭에만 발판과 같은 빛깔이 있다.
pub fn bridge(rig: &mut Rig, b: &Block, color: Vec3) {
    let top = Vec3::Y * THICK / 2.0;
    rig.material = PLAIN;
    rig.turned(RoofRow, top, Quat::IDENTITY, Vec3::new((b.half.x * 2.0 - 0.1) / TREAD, 1.0, b.half.z / ROW), Vec3::splat(1.1));
    for z in [-1.0, 1.0] {
        rig.lucent(Ball, top + Vec3::new(0.0, 0.05, z * (b.half.z - 0.08)), Quat::IDENTITY, Vec3::splat(0.2), color);
    }
}

/// 두레박의 밧줄. 틀의 도르래까지 이어진다.
fn scene(out: &mut Vec<Instance>, world: &World, _: f32, _: f32) {
    let Some(floor) = &world.level.floor else { return };
    for m in &floor.movers {
        let block = &world.level.blocks[m.block];
        if m.group.is_some_and(|g| world.level.group_on(g, world.tick)) {
            for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let ring = block.center + Vec3::Y * 2.4;
                devices::cord(out, CordRope, block.center + Vec3::new(x * block.half.x * 0.9, 0.3, z * block.half.z * 0.9), ring, 0.8);
            }
        }
    }
}
