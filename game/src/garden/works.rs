//! 정원과 극장에 새로 짓는 장치의 모형과 그림과 소리. 칸마다의 뜻은 `crate::works::Works`에 있다.

use glam::{Quat, Vec3};
use sim::World;
use sim::castle::Place;
use std::f32::consts::TAU;

use super::{flight, maze, mill, rail, tree, wall, yard};

use crate::fx;
use crate::models::{hex, instance, random};
use crate::render::{Instance, PLAIN};
use crate::shapes::Shape;
use crate::sound::{BELL, BRASS, HARP, HISS, IRON, Note, TAIKO, TOLL, WIND, WOOD};
use crate::works::Works;

pub const WORKS: Works = Works { kits: &[(include_bytes!("../../assets/dressing/gallery.glb"), &GALLERY), (include_bytes!("../../assets/dressing/drywell.glb"), &WELL), (include_bytes!("../../assets/dressing/yard.glb"), &YARD), (include_bytes!("../../assets/dressing/tree.glb"), &TREE), (include_bytes!("../../assets/dressing/meadow.glb"), &MEADOW), (include_bytes!("../../assets/dressing/thistle.glb"), &THISTLE), (include_bytes!("../../assets/dressing/mill.glb"), &MILL), (include_bytes!("../../assets/dressing/rampart.glb"), &RAMPART), (include_bytes!("../../assets/dressing/choir.glb"), &CHOIR), (include_bytes!("../../assets/dressing/balls.glb"), &COURT), (include_bytes!("../../assets/dressing/posts.glb"), &POSTS), (include_bytes!("../../assets/dressing/gardenworks.glb"), &DEVICES), (include_bytes!("../../assets/dressing/rail.glb"), &RAIL)], standing: &[], plain: &[], jutting: &[], scene, cue, sounds: &SOUNDS };

const GALLERY: [(Shape, &str); 13] = [
    (Shape::GalleryMid, "GalleryMid"),
    (Shape::GalleryTop, "GalleryTop"),
    (Shape::GalleryArch, "GalleryArch"),
    (Shape::GalleryWall, "GalleryWall"),
    (Shape::GalleryTorn, "GalleryTorn"),
    (Shape::GalleryHigh, "GalleryHigh"),
    (Shape::GalleryBroken, "GalleryBroken"),
    (Shape::GalleryLow, "GalleryLow"),
    (Shape::GalleryShelf, "GalleryShelf"),
    (Shape::GalleryWay, "Causeway"),
    (Shape::Viaduct, "Viaduct"),
    (Shape::GalleryBastion, "Bastion"),
    (Shape::LoneTower, "LoneTower"),
];

const WELL: [(Shape, &str); 19] = [
    (Shape::WellRockL0, "WellRockL0"),
    (Shape::WellRockL1, "WellRockL1"),
    (Shape::WellRockL2, "WellRockL2"),
    (Shape::WellRockL3, "WellRockL3"),
    (Shape::WellRockM0, "WellRockM0"),
    (Shape::WellRockM1, "WellRockM1"),
    (Shape::WellRockM2, "WellRockM2"),
    (Shape::WellRockM3, "WellRockM3"),
    (Shape::WellRockS0, "WellRockS0"),
    (Shape::WellRockS1, "WellRockS1"),
    (Shape::WellRockS2, "WellRockS2"),
    (Shape::WellRockS3, "WellRockS3"),
    (Shape::WellPipe, "WellPipe"),
    (Shape::WellShelfA, "WellShelfA"),
    (Shape::WellShelfB, "WellShelfB"),
    (Shape::WellShelfC, "WellShelfC"),
    (Shape::DrySide, "WellSide"),
    (Shape::WellBrow, "WellBrow"),
    (Shape::WellLip, "WellLip"),
];

const YARD: [(Shape, &str); 9] = [
    (Shape::YardBasin, "YardBasin"),
    (Shape::YardFountain, "YardFountain"),
    (Shape::YardArm, "YardArm"),
    (Shape::YardArmBroken, "YardArmBroken"),
    (Shape::YardCorner, "YardCorner"),
    (Shape::YardTower, "YardTower"),
    (Shape::YardBed, "YardBed"),
    (Shape::YardTerraceE, "YardTerraceE"),
    (Shape::YardTerraceW, "YardTerraceW"),
];

const TREE: [(Shape, &str); 13] = [
    (Shape::TreeFoot, "TreeFoot"),
    (Shape::TreeMid, "TreeMid"),
    (Shape::TreeTop, "TreeTop"),
    (Shape::TreeLimb, "TreeLimb"),
    (Shape::TreeDeckA, "TreeDeckA"),
    (Shape::TreeDeckB, "TreeDeckB"),
    (Shape::TreeDeckS, "TreeDeckS"),
    (Shape::TreeCrown, "TreeCrown"),
    (Shape::TreeKnot, "TreeKnot"),
    (Shape::TreeSocket, "TreeSocket"),
    (Shape::TreeBench, "TreeBench"),
    (Shape::TreeBenchTorn, "TreeBenchTorn"),
    (Shape::TreeHeave, "TreeHeave"),
];

const MEADOW: [(Shape, &str); 9] = [
    (Shape::MeadowDownW, "MeadowDownW"),
    (Shape::MeadowDownE, "MeadowDownE"),
    (Shape::MeadowShelf, "MeadowShelf"),
    (Shape::FlightRing, "FlightRing"),
    (Shape::FlightShutter, "FlightShutter"),
    (Shape::FlightYoke, "FlightYoke"),
    (Shape::FlightRib, "FlightRib"),
    (Shape::FlightRibTorn, "FlightRibTorn"),
    (Shape::FlightRope, "FlightRope"),
];

const THISTLE: [(Shape, &str); 29] = [
    (Shape::ThistleIsle0, "ThistleIsle0"),
    (Shape::ThistleIsle1, "ThistleIsle1"),
    (Shape::ThistleIsle2, "ThistleIsle2"),
    (Shape::ThistleIsle3, "ThistleIsle3"),
    (Shape::ThistleIsle4, "ThistleIsle4"),
    (Shape::ThistleIsle5, "ThistleIsle5"),
    (Shape::ThistleWayA, "ThistleWayA"),
    (Shape::ThistleWayB, "ThistleWayB"),
    (Shape::ThistlePier, "ThistlePier"),
    (Shape::RuinWallA, "RuinWallA"),
    (Shape::RuinWallB, "RuinWallB"),
    (Shape::RuinWallC, "RuinWallC"),
    (Shape::RuinLowA, "RuinLowA"),
    (Shape::RuinLowB, "RuinLowB"),
    (Shape::RuinWindow, "RuinWindow"),
    (Shape::RuinStub, "RuinStub"),
    (Shape::ThistleGateway, "ThistleGateway"),
    (Shape::RuinColumn, "RuinColumn"),
    (Shape::ThistlePod, "ThistlePod"),
    (Shape::ThistleSeed, "ThistleSeed"),
    (Shape::ThistleFluff, "ThistleFluff"),
    (Shape::ThistleCup, "ThistleCup"),
    (Shape::SweepPost, "SweepPost"),
    (Shape::SweepArm, "SweepArm"),
    (Shape::GiantThistleA, "GiantThistleA"),
    (Shape::GiantThistleB, "GiantThistleB"),
    (Shape::GiantThistleC, "GiantThistleC"),
    (Shape::BriarBedA, "BriarBedA"),
    (Shape::BriarBedB, "BriarBedB"),
];

const MILL: [(Shape, &str); 18] = [
    (Shape::MillBackA, "MillBackA"),
    (Shape::MillBackB, "MillBackB"),
    (Shape::MillBackC, "MillBackC"),
    (Shape::MillFlankA, "MillFlankA"),
    (Shape::MillFlankB, "MillFlankB"),
    (Shape::MillGround, "MillGround"),
    (Shape::MillCap, "MillCap"),
    (Shape::MillDeckA, "MillDeckA"),
    (Shape::MillDeckB, "MillDeckB"),
    (Shape::MillEnd, "MillEnd"),
    (Shape::MillPier, "MillPier"),
    (Shape::MillBin, "MillBin"),
    (Shape::MillStones, "MillStones"),
    (Shape::MillShaft, "MillShaft"),
    (Shape::MillSpur, "MillSpur"),
    (Shape::MillBrake, "MillBrake"),
    (Shape::MillSail, "MillSail"),
    (Shape::MillHub, "MillHub"),
];

const RAMPART: [(Shape, &str); 16] = [
    (Shape::CastleRoofsA, "CastleRoofsA"),
    (Shape::CastleRoofsB, "CastleRoofsB"),
    (Shape::CastleLightsA, "CastleLightsA"),
    (Shape::CastleLightsB, "CastleLightsB"),
    (Shape::WallWalkA, "WallWalkA"),
    (Shape::WallWalkB, "WallWalkB"),
    (Shape::WallRib, "WallRib"),
    (Shape::WallTorn, "WallTorn"),
    (Shape::CliffFoot, "CliffFoot"),
    (Shape::CliffKeep, "CliffKeep"),
    (Shape::GateFront, "GateFront"),
    (Shape::StarSill, "StarSill"),
    (Shape::GreatDrum, "GreatDrum"),
    (Shape::GreatCrown, "GreatCrown"),
    (Shape::EndGate, "EndGate"),
    (Shape::WindHill, "WindHill"),
];

const CHOIR: [(Shape, &str); 19] = [
    (Shape::NaveW, "NaveW"),
    (Shape::NaveE, "NaveE"),
    (Shape::ChoirW, "ChoirW"),
    (Shape::ChoirE, "ChoirE"),
    (Shape::ChoirDais, "ChoirDais"),
    (Shape::ChoirApse, "ChoirApse"),
    (Shape::ChoirPier, "NavePier"),
    (Shape::ChoirStub, "NaveStub"),
    (Shape::NaveMound, "NaveMound"),
    (Shape::ChoirSteps, "ChoirSteps"),
    (Shape::FallenWall, "FallenWall"),
    (Shape::ChoirScreen, "ChoirScreen"),
    (Shape::ShaftWall, "ShaftWall"),
    (Shape::ShaftMass, "ShaftMass"),
    (Shape::WestFront, "WestFront"),
    (Shape::Aqueduct, "Aqueduct"),
    (Shape::ChoirStalls, "ChoirStalls"),
    (Shape::ChoirRosette, "ChoirRosette"),
    (Shape::ApseEnd, "ApseEnd"),
];

const COURT: [(Shape, &str); 2] = [
    (Shape::CourtYard, "CourtYard"),
    (Shape::CourtCage, "CourtCage"),
];

const POSTS: [(Shape, &str); 2] = [
    (Shape::MillPostsA, "MillPostsA"),
    (Shape::MillPostsB, "MillPostsB"),
];

const DEVICES: [(Shape, &str); 15] = [
    (Shape::ValleyWheel, "ValleyWheel"),
    (Shape::ValleyPier, "ValleyPier"),
    (Shape::KeyBow, "KeyBow"),
    (Shape::KeyBowGlass, "KeyGlass"),
    (Shape::KeyBit, "KeyBit"),
    (Shape::MillCradle, "MillCradle"),
    (Shape::CrestTree, "CrestTree"),
    (Shape::CrestRose, "CrestRose"),
    (Shape::CrestThistle, "CrestThistle"),
    (Shape::CrestSails, "CrestSails"),
    (Shape::CrestTower, "CrestTower"),
    (Shape::FirePerch, "FirePerch"),
    (Shape::HillSail, "HillSail"),
    (Shape::HillDeck, "HillDeck"),
    (Shape::HillPennon, "HillPennon"),
];

const RAIL: [(Shape, &str); 8] = [
    (Shape::RailSpan, "RailSpan"),
    (Shape::RailTorn, "RailTorn"),
    (Shape::RailYoke, "RailYoke"),
    (Shape::RailLeg, "RailLeg"),
    (Shape::RailBeam, "RailBeam"),
    (Shape::RailGrille, "RailGrille"),
    (Shape::RailGallows, "RailGallows"),
    (Shape::RailBeacon, "RailBeacon"),
];

fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    if world.place() != Place::Garden {
        return;
    }
    match world.room() {
        Some(0) => yard::winds(out, world, time),
        Some(1) => {
            tree::scene(out, world, time, t);
            rail::scene(out, world, time, t);
        }
        Some(2) => {
            flight::scene(out, world, time, t);
            rail::scene(out, world, time, t);
        }
        Some(3) => maze::scene(out, world, time, t),
        Some(4) => mill::scene(out, world, time),
        Some(5) => wall::scene(out, world, time, t),
        _ => {}
    }
}

/// 0 갓털에 매달린다, 1 씨앗이 바람을 맞거나 부딪힌다, 2 씨앗이 잔에 든다, 3 제가 일으킨 바람이 저를 밀어낸다. 4부터는 활주와 별씨 다툼의 것으로 `rail::cue`가 그린다.
fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    let p = age / 40.0;
    if p >= 1.0 {
        return;
    }
    if n > 3 {
        return rail::cue(out, at, n, p, seed);
    }
    if n == 3 {
        // 밀려난 자리에서 바람이 흩어진다. 탈 수 있는 물길의 빛이 아닌 잿빛이다.
        for k in 0..10 {
            let turn = Quat::from_rotation_y(k as f32 * TAU / 10.0 + random(seed + k) * 0.5);
            fx::trail(out, at + turn * Vec3::X * (0.7 + 1.6 * p) + Vec3::Y * (random(seed + k * 7) - 0.3), turn * Vec3::X, (0.16, 1.5 * (1.0 - p)), (hex(0xc8ccd4), 0.8 * (1.0 - p)), k * 11);
        }
        fx::floor(out, at - Vec3::Y * 0.4, 1.6 + 2.0 * p.sqrt(), (hex(0xc8ccd4), 0.7 * (1.0 - p)), (3, 0.0));
        return;
    }
    // 흩어지는 갓털. 잔에 들 때는 위로 솟는다.
    for k in 0..[14, 8, 30][n as usize] {
        let luck = |m: u32| random(seed.wrapping_mul(37).wrapping_add(k * 13 + m));
        let way = Quat::from_rotation_y(luck(0) * TAU) * Vec3::new(1.0, if n == 2 { 1.6 } else { 0.7 } * luck(1), 0.0);
        let spot = at + Vec3::Y * 0.8 + way * (0.4 + 3.2 * luck(2)) * p.sqrt();
        out.push(instance(Shape::WindLeaf, spot, Quat::from_rotation_x(luck(3) * 6.0 + age * 0.1), Vec3::splat(0.3 * (1.0 - p)), Vec3::splat(1.5).extend(1.0), PLAIN));
    }
    if n == 2 {
        fx::floor(out, at - Vec3::Y * 1.5, 3.0 + 7.0 * p.sqrt(), (hex(0xffd98a), 1.0 - p), (3, 0.0));
        fx::sprite(out, at + Vec3::Y * 0.6, 5.0, (hex(0xffd98a), 1.0 - p), (0, 0.0, 0.0));
    }
}

/// `cue`의 차례대로: 갓털이 펴지는 소리, 바람을 맞는 소리, 잔이 우는 소리, 제 바람에 밀려나는 소리.
/// 4부터는 떠나는 바람, 레일을 긁는 쇳소리, 뛰는 소리, 종, 부딪는 소리, 끝을 알리는 나팔, 별씨, 금빛 별씨, 레일에 내려서는 쇳소리.
pub const SOUNDS: [(f32, &[Note]); 13] = [
    (0.4, &[Note::new(&WIND, 0.0, 0.35, 500.0, 1500.0, 1.2), Note::new(&HARP, 0.05, 0.3, 293.7, 293.7, 0.5), Note::new(&HARP, 0.14, 0.4, 440.0, 440.0, 0.5)]),
    (0.34, &[Note::new(&WIND, 0.0, 0.3, 1600.0, 500.0, 1.4), Note::new(&WOOD, 0.0, 0.05, 240.0, 170.0, 0.3)]),
    (0.6, &[Note::new(&TOLL, 0.0, 1.0, 293.7, 293.7, 0.9), Note::new(&BELL, 0.1, 0.8, 440.0, 440.0, 0.5), Note::new(&BELL, 0.22, 0.9, 587.3, 587.3, 0.5)]),
    (0.32, &[Note::new(&WIND, 0.0, 0.4, 900.0, 300.0, 1.4), Note::new(&WOOD, 0.02, 0.08, 150.0, 110.0, 0.4)]),
    (0.5, &[Note::new(&WIND, 0.0, 0.5, 400.0, 1800.0, 1.4), Note::new(&HARP, 0.05, 0.3, 293.7, 293.7, 0.5), Note::new(&HARP, 0.15, 0.3, 370.0, 370.0, 0.5), Note::new(&HARP, 0.25, 0.4, 440.0, 440.0, 0.6)]),
    (0.2, &[Note::new(&HISS, 0.0, 0.2, 2600.0, 2200.0, 0.7), Note::new(&IRON, 0.0, 0.05, 880.0, 830.0, 0.12)]),
    (0.26, &[Note::new(&WIND, 0.0, 0.18, 700.0, 1500.0, 1.2), Note::new(&IRON, 0.0, 0.06, 660.0, 640.0, 0.25)]),
    (0.6, &[Note::new(&TOLL, 0.0, 0.7, 440.0, 440.0, 0.9), Note::new(&BELL, 0.02, 0.5, 880.0, 880.0, 0.5)]),
    (0.5, &[Note::new(&WOOD, 0.0, 0.08, 190.0, 90.0, 1.0), Note::new(&IRON, 0.0, 0.12, 300.0, 260.0, 0.5), Note::new(&WIND, 0.02, 0.25, 1200.0, 300.0, 1.0)]),
    (0.55, &[Note::new(&BRASS, 0.0, 0.14, 293.7, 293.7, 0.6), Note::new(&BRASS, 0.15, 0.14, 370.0, 370.0, 0.6), Note::new(&BRASS, 0.3, 0.3, 440.0, 440.0, 0.8), Note::new(&BELL, 0.3, 0.4, 880.0, 880.0, 0.4)]),
    (0.34, &[Note::new(&BELL, 0.0, 0.12, 1174.7, 1174.7, 0.6), Note::new(&HARP, 0.0, 0.2, 587.3, 587.3, 0.5)]),
    (0.45, &[Note::new(&BELL, 0.0, 0.1, 880.0, 880.0, 0.6), Note::new(&BELL, 0.08, 0.1, 1174.7, 1174.7, 0.6), Note::new(&BELL, 0.16, 0.3, 1480.0, 1480.0, 0.7)]),
    (0.4, &[Note::new(&IRON, 0.0, 0.1, 520.0, 500.0, 0.9), Note::new(&TAIKO, 0.0, 0.05, 150.0, 90.0, 0.6), Note::new(&HISS, 0.0, 0.08, 4200.0, 2000.0, 0.9)]),
];
