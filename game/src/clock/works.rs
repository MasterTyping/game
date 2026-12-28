//! 태엽 탑에 새로 짓는 장치의 모형과 그림과 소리. 칸마다의 뜻은 `crate::works::Works`에 있다.

use glam::Vec3;
use sim::World;

use super::{court, dial, echo, nave, peal, sway, tune, well};
use crate::render::Instance;
use crate::shapes::Shape::{self, *};
use crate::sound::{BELL, HISS, IRON, Note, TAIKO, TOLL, WOOD};
use crate::works::Works;

pub const WORKS: Works = Works { kits: &[WELL, NAVE, DIAL, CHIME, PEAL, ECHO, WIND], standing: STANDING, plain: &[ScaleRail, ScaleChain, ArcWindow, ArcNiche, FoldTread, FoldShaft, CogFence, ChimeRim, RoofGutter, RoofRidge, RoofBroad, RoofSpine, RoofSill, RoofParapet, EchoLeg, EchoPier, EchoAltar], jutting: &[], scene, cue, sounds: SOUNDS };

const WELL: (&[u8], &[(Shape, &str)]) = (
    include_bytes!("../../assets/dressing/well.glb"),
    &[
        (WellSide, "WellSide"),
        (WellFoot, "WellFoot"),
        (WellPorch, "WellPorch"),
        (WellBack, "WellBack"),
        (GlassBowl, "GlassBowl"),
        (GlassNeck, "GlassNeck"),
        (GlassCrown, "GlassCrown"),
        (WellShelf, "WellShelf"),
        (ScalePan, "ScalePan"),
        (ScaleChain, "ScaleChain"),
        (ScaleRail, "ScaleRail"),
        (KeySeat, "KeySeat"),
        (WellHammer, "WellHammer"),
        (SandPlug, "SandPlug"),
        (SandHeap, "SandHeap"),
        (SandDune, "SandDune"),
    ],
);

const NAVE: (&[u8], &[(Shape, &str)]) = (
    include_bytes!("../../assets/dressing/nave.glb"),
    &[
        (ArcWindow, "ArcWindow"),
        (ArcNiche, "ArcNiche"),
        (FoldTread, "FoldTread"),
        (FoldShaft, "FoldShaft"),
        (NaveCog, "NaveCog"),
        (CogFence, "CogFence"),
        (CogJamb, "CogJamb"),
        (NavePier, "NavePier"),
        (NaveStub, "NaveStub"),
        (NaveSill, "NaveSill"),
        (FerryHub, "FerryHub"),
        (FerryArms, "FerryArms"),
        (FerryPlate, "FerryPlate"),
    ],
);

const DIAL: (&[u8], &[(Shape, &str)]) = (
    include_bytes!("../../assets/dressing/dial.glb"),
    &[
        (DialGlass, "DialGlass"),
        (DialTrace, "DialTrace"),
        (DialRim, "DialRim"),
        (DialLong, "DialLong"),
        (DialShort, "DialShort"),
        (DialCradle, "DialCradle"),
        (DialPerch, "DialPerch"),
        (DialPorch, "DialPorch"),
        (DialStand, "DialStand"),
        (SwayArm, "SwayArm"),
        (SwayCar, "SwayCar"),
        (SwayBob, "SwayBob"),
        (SwayGong, "SwayGong"),
        (SwayTruss, "SwayTruss"),
        (SwayGauge, "SwayGauge"),
        (EscapeWheel, "EscapeWheel"),
        (EscapeAnchor, "EscapeAnchor"),
    ],
);

const CHIME: (&[u8], &[(Shape, &str)]) = (
    include_bytes!("../../assets/dressing/chime.glb"),
    &[
        (ChimeBarrel, "ChimeBarrel"),
        (ChimeTread, "ChimeTread"),
        (ChimeRest, "ChimeRest"),
        (ChimeComb, "ChimeComb"),
        (ChimeLid, "ChimeLid"),
        (ChimeRim, "ChimeRim"),
        (ChimeLedge, "ChimeLedge"),
        (ChimeCrown, "ChimeCrown"),
        (ChimeSpring, "ChimeSpring"),
        (ChimeFly, "ChimeFly"),
        (ChimeNote, "ChimeNote"),
    ],
);

const PEAL: (&[u8], &[(Shape, &str)]) = (
    include_bytes!("../../assets/dressing/peal.glb"),
    &[
        (PealBell, "PealBell"),
        (PealArm, "PealArm"),
        (PealGreat, "PealGreat"),
        (PealFrame, "PealFrame"),
        (PealYoke, "PealYoke"),
        (PealGate, "PealGate"),
        (RoofGutter, "RoofGutter"),
        (RoofRidge, "RoofRidge"),
        (RoofBroad, "RoofBroad"),
        (RoofSpine, "RoofSpine"),
        (RoofSill, "RoofSill"),
        (RoofParapet, "RoofParapet"),
        (RoofEnd, "RoofEnd"),
        (RoofBridge, "RoofBridge"),
        (RoofArch, "RoofArch"),
    ],
);

const ECHO: (&[u8], &[(Shape, &str)]) = (
    include_bytes!("../../assets/dressing/echo.glb"),
    &[
        (EchoCat, "EchoCat"),
        (EchoBird, "EchoBird"),
        (EchoPlate, "EchoPlate"),
        (EchoPan, "EchoPan"),
        (EchoEdge, "EchoEdge"),
        (EchoGate, "EchoGate"),
        (EchoPier, "EchoPier"),
        (EchoLeg, "EchoLeg"),
        (EchoBay, "EchoBay"),
        (EchoLift, "EchoLift"),
        (EchoDial, "EchoDial"),
        (EchoHand, "EchoHand"),
        (EchoAltar, "EchoAltar"),
        (EchoYoke, "EchoYoke"),
    ],
);

const WIND: (&[u8], &[(Shape, &str)]) = (
    include_bytes!("../../assets/dressing/wind.glb"),
    &[
        (KeyIron, "KeyIron"),
        (KeyGlass, "KeyGlass"),
        (KeyEars, "KeyEars"),
        (KeyHorns, "KeyHorns"),
        (StripIron, "StripIron"),
        (StripGlass, "StripGlass"),
        (CageIron, "CageIron"),
        (CageHeart, "CageHeart"),
        (BarbIron, "BarbIron"),
        (BarbGlass, "BarbGlass"),
        (SawIron, "SawIron"),
        (SandVeil, "SandVeil"),
        (BombShell, "BombShell"),
        (BombCore, "BombCore"),
        (FaceOuter, "FaceOuter"),
        (FaceInner, "FaceInner"),
        (FaceHub, "FaceHub"),
        (FacePost, "FacePost"),
        (FaceCrown, "FaceCrown"),
        (FaceHand, "FaceHand"),
    ],
);

/// 유리 앞에는 벽의 창과 기둥이 서지 않는다.
const STANDING: &[(Shape, [Vec3; 2])] = &[
    (GlassBowl, [Vec3::new(-24.0, -31.1, -0.05), Vec3::new(24.0, -9.0, 0.6)]),
    (GlassNeck, [Vec3::new(-16.8, -9.3, -0.05), Vec3::new(16.8, 4.3, 0.6)]),
    (GlassCrown, [Vec3::new(-25.0, 4.0, -0.05), Vec3::new(25.0, 29.0, 0.6)]),
    (DialRim, [Vec3::new(-15.1, -15.1, -0.5), Vec3::new(15.1, 15.1, 0.7)]),
];

/// 우물의 신호: 멈춤쇠의 똑딱임, 망치가 다 당겨짐, 멈춤쇠에 걸림, 헛친 망치, 목이 뚫림, 꼭대기의 종, 무거워 버티는 접시.
/// 오르골의 신호: 통이 튕기는 다섯 음, 어긋난 음. 종탑의 신호: 멍에가 부러지며 우는 큰 종, 구르는 종, 홍예에 걸린 종.
/// 되풀이되는 방의 신호: 태엽을 쥐는 소리, 분신이 서는 소리.
const SOUNDS: &[(f32, &[Note])] = &[
    (0.2, &[Note::new(&WOOD, 0.0, 0.03, 720.0, 560.0, 0.8), Note::new(&IRON, 0.01, 0.03, 1500.0, 1300.0, 0.25)]),
    (0.4, &[Note::new(&IRON, 0.0, 0.08, 520.0, 520.0, 0.8), Note::new(&BELL, 0.03, 0.12, 880.0, 880.0, 0.5)]),
    (0.4, &[Note::new(&TAIKO, 0.0, 0.10, 110.0, 80.0, 0.8), Note::new(&IRON, 0.0, 0.12, 300.0, 280.0, 0.7)]),
    (0.35, &[Note::new(&IRON, 0.0, 0.10, 240.0, 220.0, 0.9)]),
    (0.65, &[Note::new(&TAIKO, 0.0, 0.25, 90.0, 45.0, 1.0), Note::new(&IRON, 0.0, 0.2, 260.0, 200.0, 0.8), Note::new(&HISS, 0.12, 0.9, 900.0, 500.0, 0.8)]),
    (0.6, &[Note::new(&TOLL, 0.0, 1.0, 220.0, 220.0, 1.0), Note::new(&TOLL, 0.45, 1.2, 330.0, 330.0, 0.8)]),
    (0.35, &[Note::new(&IRON, 0.0, 0.25, 150.0, 120.0, 0.8), Note::new(&WOOD, 0.1, 0.08, 180.0, 140.0, 0.6)]),
    (0.32, &[Note::new(&BELL, 0.0, 0.5, 392.0, 392.0, 0.8), Note::new(&IRON, 0.0, 0.03, 1568.0, 1568.0, 0.2)]),
    (0.32, &[Note::new(&BELL, 0.0, 0.5, 440.0, 440.0, 0.8), Note::new(&IRON, 0.0, 0.03, 1760.0, 1760.0, 0.2)]),
    (0.32, &[Note::new(&BELL, 0.0, 0.5, 523.3, 523.3, 0.8), Note::new(&IRON, 0.0, 0.03, 2093.2, 2093.2, 0.2)]),
    (0.32, &[Note::new(&BELL, 0.0, 0.5, 587.3, 587.3, 0.8), Note::new(&IRON, 0.0, 0.03, 2349.2, 2349.2, 0.2)]),
    (0.32, &[Note::new(&BELL, 0.0, 0.5, 698.5, 698.5, 0.8), Note::new(&IRON, 0.0, 0.03, 2794.0, 2794.0, 0.2)]),
    (0.3, &[Note::new(&WOOD, 0.0, 0.08, 210.0, 170.0, 0.9), Note::new(&IRON, 0.0, 0.10, 233.0, 220.0, 0.4)]),
    (0.7, &[Note::new(&TOLL, 0.0, 1.6, 98.0, 98.0, 1.0), Note::new(&TOLL, 0.02, 1.2, 147.0, 147.0, 0.6), Note::new(&WOOD, 0.35, 0.2, 260.0, 120.0, 0.9), Note::new(&TAIKO, 0.4, 0.3, 80.0, 40.0, 1.0)]),
    (0.4, &[Note::new(&TAIKO, 0.0, 0.22, 62.0, 48.0, 1.0), Note::new(&IRON, 0.05, 0.15, 140.0, 120.0, 0.35)]),
    (0.7, &[Note::new(&TAIKO, 0.0, 0.4, 70.0, 34.0, 1.0), Note::new(&TOLL, 0.02, 1.4, 92.0, 88.0, 0.9), Note::new(&HISS, 0.05, 0.6, 700.0, 300.0, 0.5)]),
    (0.35, &[Note::new(&WOOD, 0.0, 0.04, 540.0, 620.0, 0.8), Note::new(&IRON, 0.05, 0.05, 900.0, 1100.0, 0.4)]),
    (0.45, &[Note::new(&IRON, 0.0, 0.10, 330.0, 330.0, 0.8), Note::new(&BELL, 0.05, 0.35, 659.3, 659.3, 0.6), Note::new(&BELL, 0.12, 0.4, 987.8, 987.8, 0.4)]),
    // 지붕의 다리가 건너편에 떨어진다.
    (0.65, &[Note::new(&TAIKO, 0.0, 0.4, 78.0, 38.0, 1.0), Note::new(&WOOD, 0.0, 0.14, 230.0, 100.0, 1.0), Note::new(&WOOD, 0.09, 0.08, 300.0, 170.0, 0.5), Note::new(&HISS, 0.03, 0.4, 800.0, 300.0, 0.4)]),
    // 추가 징을 친다. 문이 열리는 두 음이 뒤를 잇는다.
    (0.7, &[Note::new(&TAIKO, 0.0, 0.4, 80.0, 38.0, 1.0), Note::new(&IRON, 0.0, 0.5, 164.8, 160.0, 0.7), Note::new(&TOLL, 0.0, 1.8, 110.0, 108.0, 1.0), Note::new(&TOLL, 0.12, 1.4, 220.0, 220.0, 0.7), Note::new(&TOLL, 0.55, 1.4, 330.0, 330.0, 0.6)]),
];

fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    court::scene(out, world, time, t);
    nave::scene(out, world, time, t);
    well::scene(out, world, time, t);
    dial::scene(out, world, time, t);
    sway::scene(out, world, time, t);
    tune::scene(out, world, time, t);
    echo::scene(out, world, time, t);
    peal::scene(out, world, time, t);
}

fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    match n {
        0..7 => well::cue(out, at, n, age, seed),
        7..=sim::clock::tune::WRONG => tune::cue(out, at, n, age),
        sim::clock::echo::HOLD | sim::clock::echo::CAST => echo::cue(out, at, n, age, seed),
        sim::clock::sway::RUNG => sway::cue(out, at, age, seed),
        _ => peal::cue(out, at, n, age, seed),
    }
}
