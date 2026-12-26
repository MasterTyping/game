//! 무지개 옥좌에 새로 짓는 장치의 모형과 그림과 소리. 칸마다의 뜻은 `crate::works::Works`에 있다.

use glam::Vec3;
use sim::throne::steps::{DONE, PIPES, SCALE, SET, TREAD};
use sim::{NOTICE_TICKS, World};

use super::{banquet, organ};
use crate::fx;
use crate::hud::COLORS;
use crate::render::Instance;
use crate::shapes::Shape;
use crate::sound::{BELL, HISS, IRON, Note, ORGAN, TAIKO, TOLL, WOOD};
use crate::works::Works;

/// 오르간의 관 하나. 바람이 새는 소리가 먼저 난다.
macro_rules! pipe {
    ($high:expr) => {
        (0.3, &[Note::new(&ORGAN, 0.0, 0.26, $high, $high, 1.0), Note::new(&HISS, 0.0, 0.03, 1800.0, 1200.0, 0.12)])
    };
}

pub const WORKS: Works = Works {
    kits: &[(
        include_bytes!("../../assets/dressing/banquet.glb"),
        &[
            (Shape::BanquetTable, "BanquetTable"),
            (Shape::BanquetBreak, "BanquetBreak"),
            (Shape::BanquetStub, "BanquetStub"),
            (Shape::BanquetLeg, "BanquetLeg"),
            (Shape::BanquetLinen, "BanquetLinen"),
            (Shape::StoneLeaf, "StoneLeaf"),
            (Shape::SwingChair, "SwingChair"),
            (Shape::HangingChain, "HangingChain"),
            (Shape::StoneSled, "StoneSled"),
            (Shape::GulfRail, "GulfRail"),
            (Shape::PrintTile, "PrintTile"),
            (Shape::PrintBoot, "PrintBoot"),
            (Shape::PrintSlipper, "PrintSlipper"),
            (Shape::Trencher, "Trencher"),
            (Shape::FallenGoblet, "FallenGoblet"),
            (Shape::Tapers, "Tapers"),
        ],
    ), (
        include_bytes!("../../assets/dressing/organ.glb"),
        &[
            (Shape::OrganStep, "OrganStep"),
            (Shape::StoneTongue, "StoneTongue"),
            (Shape::OrganKey, "OrganKey"),
            (Shape::HeartSlate, "HeartSlate"),
            (Shape::HeartBoard, "HeartBoard"),
            (Shape::OrganCase, "OrganCase"),
            (Shape::OrganPipes, "OrganPipes"),
            (Shape::OrganDoor, "OrganDoor"),
            (Shape::OrganCrown, "OrganCrown"),
            (Shape::OrganCrest, "OrganCrest"),
            (Shape::OrganFoot, "OrganFoot"),
            (Shape::OrganConsole, "OrganConsole"),
            (Shape::HeartBellows, "HeartBellows"),
            (Shape::FallenPipe, "FallenPipe"),
        ],
    )],
    standing: &[],
    plain: &[Shape::HangingChain, Shape::PrintTile, Shape::BanquetTable, Shape::BanquetLeg, Shape::GulfRail, Shape::OrganStep, Shape::OrganCase, Shape::OrganPipes, Shape::OrganFoot, Shape::OrganCrown],
    jutting: &[],
    scene,
    cue,
    // `steps`의 번호 차례: 돌판이 물리는 소리, 의자의 사슬이 멎는 소리, 다 걸은 종, 무거운 걸음, 가벼운 걸음. 그 뒤로는 오르간의 음이 1P의 낮은 관부터 차례로 온다.
    sounds: &[
        (0.5, &[Note::new(&TAIKO, 0.0, 0.12, 74.0, 46.0, 1.0), Note::new(&WOOD, 0.0, 0.05, 190.0, 120.0, 0.6), Note::new(&HISS, 0.02, 0.12, 900.0, 500.0, 0.25)]),
        (0.42, &[Note::new(&IRON, 0.0, 0.08, 520.0, 500.0, 0.7), Note::new(&IRON, 0.07, 0.06, 690.0, 660.0, 0.4), Note::new(&WOOD, 0.0, 0.05, 260.0, 170.0, 0.8)]),
        (0.55, &[Note::new(&TOLL, 0.0, 0.5, 220.0, 220.0, 1.0), Note::new(&BELL, 0.12, 0.3, 440.0, 440.0, 0.5), Note::new(&BELL, 0.26, 0.4, 659.0, 659.0, 0.5)]),
        (0.24, &[Note::new(&TAIKO, 0.0, 0.06, 110.0, 70.0, 1.0), Note::new(&TOLL, 0.0, 0.1, 147.0, 147.0, 0.5)]),
        (0.22, &[Note::new(&WOOD, 0.0, 0.03, 620.0, 480.0, 0.6), Note::new(&BELL, 0.0, 0.1, 587.0, 587.0, 0.6)]),
        pipe!(73.4),
        pipe!(87.3),
        pipe!(98.0),
        pipe!(110.0),
        pipe!(130.8),
        pipe!(146.8),
        pipe!(174.6),
        pipe!(196.0),
        pipe!(220.0),
        pipe!(261.6),
        pipe!(293.7),
        pipe!(349.2),
        pipe!(392.0),
        pipe!(440.0),
        pipe!(523.2),
        pipe!(587.4),
        pipe!(698.5),
        pipe!(784.0),
        pipe!(146.8),
        pipe!(174.6),
        pipe!(196.0),
        pipe!(220.0),
        pipe!(261.6),
        pipe!(293.7),
        pipe!(349.2),
        pipe!(392.0),
        pipe!(440.0),
        pipe!(523.2),
        pipe!(587.4),
        pipe!(698.5),
        pipe!(784.0),
        pipe!(880.0),
        pipe!(1046.5),
        pipe!(1174.7),
        pipe!(1397.0),
        pipe!(1568.0),
    ],
};

fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let here = |n: usize| world.room().is_none_or(|r| r == n);
    if here(0) { banquet::alive(out, world, time, t) }
    if here(1) { organ::alive(out, world, time, t) }
}

fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    let run = |long: f32| (age < long.min(NOTICE_TICKS as f32)).then_some(age / long);
    match n {
        _ if n == SET[0] => {
            // 돌판의 네 변에서 먼지가 인다.
            for (k, (x, z)) in [(-0.8, -1.8), (0.8, -0.6), (-0.8, 0.8), (0.8, 2.0)].into_iter().enumerate() {
                fx::burst(out, at + Vec3::new(x, 0.0, z), 1.3, 0x8c867c, (seed + k as u32, age / 34.0));
            }
        }
        _ if n == SET[1] => {
            for (k, z) in [-1.9, 2.5].into_iter().enumerate() {
                fx::sparks(out, at + Vec3::Z * z, age, (7, 3.0), seed + k as u32);
            }
        }
        DONE => {
            fx::ring(out, at + Vec3::Y * 0.08, 5.0, 0xffe2a0, run(34.0));
            fx::rising(out, at + Vec3::Y * 0.4, 0xffd888, run(56.0), (16, 1.3), seed);
        }
        _ if (PIPES[0]..PIPES[1] + SCALE).contains(&n) => fx::ring(out, at + Vec3::Y * 0.07, 2.2, COLORS[usize::from(n >= PIPES[1])], run(24.0)),
        _ if TREAD.contains(&n) => fx::ring(out, at + Vec3::Y * 0.07, 2.2, COLORS[usize::from(n == TREAD[1])], run(24.0)),
        _ => {}
    }
}
