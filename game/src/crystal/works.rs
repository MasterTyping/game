//! 수정 온실에 새로 짓는 장치의 모형과 그림과 소리. 칸마다의 뜻은 `crate::works::Works`에 있다.

use glam::Vec3;
use sim::World;
use sim::crystal::floor::{CURTAIN, FALLS, GLASS, MOON, RAIN, ROSE, UNDER, YARD};

use super::{falls, light, moon};
use crate::render::Instance;
use crate::shapes::Shape;
use crate::sound::{BELL, IRON, Note, TAIKO, TOLL, WIND};
use crate::works::Works;

/// 그 방에 있을 때만 그린다.
fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    match world.room() {
        Some(FALLS) => falls::scene(out, world, time, t),
        Some(MOON) => moon::scene(out, world, time, t),
        Some(YARD) => {
            light::scene(out, world, YARD, time);
            super::yard_water(out);
        }
        Some(CURTAIN) => {
            light::scene(out, world, CURTAIN, time);
            super::curtain_water(out);
            super::curtain_ice(out, world, super::SPANS[CURTAIN], |foot| foot.max(0.0));
        }
        Some(ROSE) => {
            light::scene(out, world, ROSE, time);
            super::rose_light(out, world, time);
        }
        Some(GLASS) => {
            light::scene(out, world, GLASS, time);
            super::glass_light(out, world, time);
        }
        Some(RAIN) => {
            super::rain::scene(out, world, time);
            super::curtain_ice(out, world, super::SPANS[RAIN], |foot| foot + 0.2);
        }
        Some(UNDER) => {
            light::scene(out, world, UNDER, time);
            super::well::scene(out, time);
            super::curtain_ice(out, world, super::SPANS[UNDER], |foot| foot - 0.05);
        }
        Some(room) => light::scene(out, world, room, time),
        None => {}
    }
    light::aims(out, world);
}

pub const WORKS: Works = Works {
    kits: &[(
        include_bytes!("../../assets/dressing/falls.glb"),
        &[
            (Shape::FallBasin, "FallBasin"),
            (Shape::FallTerrace, "FallTerrace"),
            (Shape::FallDeck, "FallDeck"),
            (Shape::FallLanding, "FallLanding"),
            (Shape::FallLedge, "FallLedge"),
            (Shape::FallShelf, "FallShelf"),
            (Shape::FallStele, "FallStele"),
            (Shape::FallStone, "FallStone"),
            (Shape::FallGateWall, "FallGateWall"),
            (Shape::FallSluice, "FallSluice"),
            (Shape::FallStair, "FallStair"),
            (Shape::FallLily, "FallLily"),
            (Shape::FallIsle, "FallIsle"),
            (Shape::FallLid, "FallLid"),
            (Shape::FallIris, "FallIris"),
            (Shape::FallLantern, "FallLantern"),
            (Shape::FallMirrorBase, "FallMirrorBase"),
            (Shape::FallMirror, "FallMirror"),
            (Shape::FallGlass, "FallGlass"),
            (Shape::EyeSetting, "EyeSetting"),
            (Shape::LampMoon, "LampMoon"),
            (Shape::RosePetal, "RosePetal"),
            (Shape::RosePetalVein, "RosePetalVein"),
            (Shape::JetBasin, "JetBasin"),
            (Shape::FallIcicles, "FallIcicles"),
        ],
    ), (
        include_bytes!("../../assets/dressing/mason.glb"),
        &[(Shape::MoonStone, "MoonStone"), (Shape::MoonRing, "MoonRing"), (Shape::Watcher, "Watcher"), (Shape::Visage, "Visage"), (Shape::YardStoneA, "YardStoneA"), (Shape::YardStoneB, "YardStoneB"), (Shape::CurtainStoneA, "CurtainStoneA"), (Shape::CurtainStoneB, "CurtainStoneB"), (Shape::CurtainStoneC, "CurtainStoneC"), (Shape::GlassStone, "GlassStone"), (Shape::RoseStoneA, "RoseStoneA"), (Shape::RoseStoneB, "RoseStoneB"), (Shape::RoseStoneC, "RoseStoneC"), (Shape::UnderStoneA, "UnderStoneA"), (Shape::UnderStoneB, "UnderStoneB"), (Shape::Whale, "Whale"), (Shape::WhaleTail, "WhaleTail"), (Shape::WhaleFin, "WhaleFin"), (Shape::UnderRim, "UnderRim"), (Shape::RainStoneA, "RainStoneA"), (Shape::RainStoneB, "RainStoneB"), (Shape::RainStoneC, "RainStoneC"), (Shape::UnderStoneC, "UnderStoneC"), (Shape::RainStoneD, "RainStoneD"), (Shape::RainStoneE, "RainStoneE"), (Shape::RainBay, "RainBay"), (Shape::RainPier, "RainPier"), (Shape::WellPane, "WellPane"), (Shape::WellGlass, "WellGlass"), (Shape::CurtainArch, "CurtainArch")],
    )],
    standing: &[
        (Shape::FallGateWall, [Vec3::new(-0.3, -13.1, -2.6), Vec3::new(28.3, 11.3, 1.0)]),
        (Shape::FallSluice, [Vec3::new(-0.1, 9.9, -2.1), Vec3::new(28.1, 14.1, 2.1)]),
    ],
    plain: &[],
    jutting: &[],
    scene,
    cue: falls::bloom,
    // 차례는 `sim::crystal::light::cue`이고, 폭포의 둘이 뒤를 잇는다.
    sounds: &[
        // 얼어붙음: 위로 오르며 갈라지는 유리
        (0.5, &[Note::new(&BELL, 0.0, 0.5, 1400.0, 2100.0, 0.5), Note::new(&BELL, 0.07, 0.5, 1870.0, 2800.0, 0.35), Note::new(&WIND, 0.0, 0.5, 900.0, 2400.0, 0.5)]),
        // 깨짐
        (0.5, &[Note::new(&IRON, 0.0, 0.2, 2600.0, 1500.0, 0.6), Note::new(&BELL, 0.03, 0.3, 3100.0, 2300.0, 0.4), Note::new(&BELL, 0.11, 0.3, 2350.0, 1700.0, 0.35)]),
        // 눈을 뜸: 낮은 종과 그 위의 맑은 종
        (0.6, &[Note::new(&TOLL, 0.0, 1.4, 196.0, 196.0, 0.6), Note::new(&BELL, 0.12, 0.9, 587.0, 587.0, 0.4), Note::new(&BELL, 0.26, 0.9, 880.0, 880.0, 0.35)]),
        // 손잡이를 잡음
        (0.3, &[Note::new(&IRON, 0.0, 0.15, 420.0, 380.0, 0.6), Note::new(&IRON, 0.06, 0.12, 610.0, 590.0, 0.3)]),
        // 물에 휩쓸림
        (0.45, &[Note::new(&WIND, 0.0, 0.7, 1500.0, 300.0, 0.7), Note::new(&TAIKO, 0.0, 0.3, 90.0, 55.0, 0.4)]),
        // 물이 그치고 다리가 솟음
        (0.65, &[Note::new(&TAIKO, 0.0, 0.6, 62.0, 48.0, 0.7), Note::new(&TAIKO, 0.35, 0.6, 58.0, 44.0, 0.6), Note::new(&TOLL, 0.5, 1.6, 147.0, 147.0, 0.5), Note::new(&WIND, 0.0, 1.2, 900.0, 200.0, 0.5)]),
    ],
};
