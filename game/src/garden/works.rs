//! 정원과 극장에 새로 짓는 장치의 모형. 칸마다의 뜻은 `crate::works::Works`에 있다.

use crate::shapes::Shape;
use crate::works::Works;

pub const WORKS: Works = Works { kits: &[(include_bytes!("../../assets/dressing/gallery.glb"), &GALLERY), (include_bytes!("../../assets/dressing/drywell.glb"), &WELL), (include_bytes!("../../assets/dressing/yard.glb"), &YARD), (include_bytes!("../../assets/dressing/tree.glb"), &TREE), (include_bytes!("../../assets/dressing/meadow.glb"), &MEADOW), (include_bytes!("../../assets/dressing/thistle.glb"), &THISTLE), (include_bytes!("../../assets/dressing/mill.glb"), &MILL), (include_bytes!("../../assets/dressing/rampart.glb"), &RAMPART), (include_bytes!("../../assets/dressing/choir.glb"), &CHOIR), (include_bytes!("../../assets/dressing/balls.glb"), &COURT), (include_bytes!("../../assets/dressing/posts.glb"), &POSTS), (include_bytes!("../../assets/dressing/gardenworks.glb"), &DEVICES), (include_bytes!("../../assets/dressing/cloister.glb"), &CLOISTER)], standing: &[], plain: &[], jutting: &[], scene: |_, _, _, _| {}, cue: |_, _, _, _, _| {}, sounds: &[] };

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

const CLOISTER: [(Shape, &str); 4] = [
    (Shape::CloisterPier, "CloisterPier"),
    (Shape::CloisterBay, "CloisterBay"),
    (Shape::CloisterParapet, "CloisterParapet"),
    (Shape::OrchardTree, "OrchardTree"),
];
