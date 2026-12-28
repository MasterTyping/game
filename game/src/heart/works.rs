//! 성의 심장에 새로 짓는 장치의 모형과 그림과 소리. 칸마다의 뜻은 `crate::works::Works`에 있다.

use glam::Vec3;
use sim::World;

use super::{arms, chapels, court, manor, model, stump, upside, way, well};
use crate::fx;
use crate::models::hex;
use crate::render::Instance;
use crate::shapes::Shape::*;
use crate::sound::{BELL, HISS, IRON, Note, TAIKO, TOLL, WIND, WOOD};
use crate::works::Works;

pub const WORKS: Works = Works {
    kits: &[(
        include_bytes!("../../assets/dressing/stump.glb"),
        &[
            (StumpTower, "StumpTower"),
            (StumpHorns, "StumpHorns"),
            (StumpBack, "StumpBack"),
            (StumpFlags, "StumpFlags"),
            (StumpPlanks, "StumpPlanks"),
            (StumpPanels, "StumpPanels"),
            (StrikeDisc, "StrikeDisc"),
            (VineRing, "VineRing"),
            (ToothRail, "ToothRail"),
            (Causeway, "Causeway"),
            (BankDeck, "BankDeck"),
            (BankLedge, "BankLedge"),
            (ChapelRing, "ChapelRing"),
            (ChapelWhole, "ChapelWhole"),
            (ChapelApse, "ChapelApse"),
            (ChapelFloor, "ChapelFloor"),
            (ChapelIron, "ChapelIron"),
            (ChapelPorch, "ChapelPorch"),
        ],
    ), (
        include_bytes!("../../assets/dressing/manor.glb"),
        &[
            (ManorShell, "ManorShell"),
            (ManorCross, "ManorCross"),
            (ManorChapel, "ManorChapel"),
            (ManorLibrary, "ManorLibrary"),
            (ManorKitchen, "ManorKitchen"),
            (ManorChamber, "ManorChamber"),
            (ManorWalk, "ManorWalk"),
            (BreachDoor, "BreachDoor"),
            (WellRail, "WellRail"),
            (WellLeaf, "WellLeaf"),
            (WellBell, "WellBell"),
        ],
    ), (
        include_bytes!("../../assets/dressing/arms.glb"),
        &[
            (ArmsHub, "ArmsHub"),
            (ArmsBarrel, "ArmsBarrel"),
            (ArmsGrate, "ArmsGrate"),
            (ArmsPorch, "ArmsPorch"),
            (ArmsCage, "ArmsCage"),
            (ArmsForge, "ArmsForge"),
            (ArmsLadle, "ArmsLadle"),
        ],
    ), (
        include_bytes!("../../assets/dressing/court.glb"),
        &[
            (CourtPlate, "CourtPlate"),
            (CourtShard, "CourtShard"),
            (CourtLeaf, "CourtLeaf"),
            (CourtPivot, "CourtPivot"),
            (CourtGate, "CourtGate"),
            (CourtPier, "CourtPier"),
            (CourtSpire, "CourtSpire"),
        ],
    ), (
        include_bytes!("../../assets/dressing/upside.glb"),
        &[
            (FlipVault, "FlipVault"),
            (FlipRib, "FlipRib"),
            (FlipColumn, "FlipColumn"),
            (FlipTree, "FlipTree"),
            (FlipFloor, "FlipFloor"),
            (FlipGallery, "FlipGallery"),
            (FlipSluice, "FlipSluice"),
            (FlipHouse, "FlipHouse"),
            (FlipSpire, "FlipSpire"),
            (BendPad, "BendPad"),
        ],
    ), (
        include_bytes!("../../assets/dressing/model.glb"),
        &[
            (StudyBooks, "StudyBooks"),
            (StudyPorch, "StudyPorch"),
            (StudyTable, "StudyTable"),
            (ModelMini, "ModelMini"),
            (ModelGarden, "ModelGarden"),
            (ModelClock, "ModelClock"),
            (ModelGlass, "ModelGlass"),
            (SlideRobe, "SlideRobe"),
            (SlideClocks, "SlideClocks"),
            (SlideBooks, "SlideBooks"),
            (SlidePots, "SlidePots"),
            (GiantBooks, "GiantBooks"),
            (GiantCandle, "GiantCandle"),
            (GiantDesk, "GiantDesk"),
        ],
    ), (
        include_bytes!("../../assets/dressing/way.glb"),
        &[
            (BankSlab, "BankSlab"),
            (RollTower, "RollTower"),
            (RollPlug, "RollPlug"),
            (RollHole, "RollHole"),
            (RollPorch, "RollPorch"),
            (RollIron, "RollIron"),
            (NaveFloor, "NaveFloor"),
            (NaveFrame, "NaveFrame"),
            (NaveLight, "NaveLight"),
            (NaveVault, "NaveVault"),
            (NaveRib, "NaveRib"),
            (NaveRing, "NaveRing"),
        ],
    ), (
        include_bytes!("../../assets/dressing/eyes.glb"),
        &[
            (EyeOrgan, "EyeOrgan"),
            (EyeCrypt, "EyeCrypt"),
            (EyeHerbs, "EyeHerbs"),
            (EyeWheel, "EyeWheel"),
            (EyeWheelGlass, "EyeWheelGlass"),
            (EyeVault, "EyeVault"),
            (RollMosaic, "RollMosaic"),
            (RollLantern, "RollLantern"),
            (RollPane, "RollPane"),
            (DrumMeadow, "DrumMeadow"),
            (DrumHouse, "DrumHouse"),
            (DrumHousePane, "DrumHousePane"),
            (DrumDial, "DrumDial"),
            (DrumVein, "DrumVein"),
            (DrumVeinGlow, "DrumVeinGlow"),
            (DrumHaunch, "DrumHaunch"),
            (ForgeCoals, "ForgeCoals"),
            (ForgeJar, "ForgeJar"),
            (ShaftFlank, "ShaftFlank"),
        ],
    ), (
        include_bytes!("../../assets/dressing/isles.glb"),
        &[
            (WindFlag, "WindFlag"),
            (WindVein, "WindVein"),
            (RingFlag, "RingFlag"),
            (RingVein, "RingVein"),
            (FireFlag, "FireFlag"),
            (FireWall, "FireWall"),
            (FirePylon, "FirePylon"),
            (RiverRock, "RiverRock"),
            (StoneCollar, "StoneCollar"),
            (CollarVein, "CollarVein"),
            (BridgeRail, "BridgeRail"),
            (BridgeVein, "BridgeVein"),
            (CagedEmber, "CagedEmber"),
        ],
    )],
    standing: &[],
    plain: &[Causeway, BankDeck, BankLedge, ChapelPorch, CourtPlate, CourtShard, CourtPier, FlipVault, FlipRib, FlipFloor, StudyPorch, RollPorch, NaveRing, ShaftFlank],
    jutting: &[],
    scene,
    cue: stump::cue,
    sounds: &[
        // 내려찍음: 큰북과 멀리 도는 돌
        (0.6, &[Note::new(&TAIKO, 0.0, 0.5, 70.0, 38.0, 1.0), Note::new(&WOOD, 0.02, 0.2, 180.0, 90.0, 0.6), Note::new(&TOLL, 0.05, 0.9, 98.0, 92.0, 0.35)]),
        // 톱니에 걸림: 쇠가 물리고 종처럼 운다
        (0.55, &[Note::new(&IRON, 0.0, 0.25, 220.0, 210.0, 1.0), Note::new(&TAIKO, 0.02, 0.3, 82.0, 55.0, 0.8), Note::new(&BELL, 0.08, 0.9, 392.0, 392.0, 0.5), Note::new(&BELL, 0.2, 0.9, 587.0, 587.0, 0.35)]),
        // 풀림: 덩굴이 끊어지고 방이 신음한다
        (0.4, &[Note::new(&WOOD, 0.0, 0.12, 320.0, 160.0, 1.0), Note::new(&WIND, 0.03, 0.7, 180.0, 90.0, 0.7), Note::new(&TOLL, 0.1, 0.8, 82.0, 73.0, 0.4)]),
        // 살살 밟힘: 사슬이 한 번 삐걱거린다
        (0.3, &[Note::new(&WOOD, 0.0, 0.18, 140.0, 105.0, 1.0), Note::new(&IRON, 0.06, 0.2, 260.0, 235.0, 0.35)]),
        // 엉뚱한 톱니에 걸림: 종은 울지 않고 녹슨 쇠만 둔하게 물린다
        (0.4, &[Note::new(&IRON, 0.0, 0.16, 130.0, 104.0, 1.0), Note::new(&WOOD, 0.03, 0.2, 110.0, 70.0, 0.8)]),
        // 도개교가 떨어짐: 널이 돌을 때리고 사슬이 철렁인다. 둘이 함께 떨어지므로 하나는 낮춘다.
        (0.42, &[Note::new(&TAIKO, 0.0, 0.6, 62.0, 32.0, 1.0), Note::new(&WOOD, 0.0, 0.16, 210.0, 90.0, 1.0), Note::new(&HISS, 0.03, 0.5, 800.0, 300.0, 0.5), Note::new(&IRON, 0.06, 0.12, 420.0, 390.0, 0.5), Note::new(&IRON, 0.15, 0.12, 350.0, 330.0, 0.4)]),
    ],
};

/// 큰 방이 통째로 구르는 칸에서는 화면이 멀리 물러선다. 두 사람의 등 뒤와 발밑에 저마다의 빛을 두어 돌과 나무 사이에서도 찾게 한다.
fn marks(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let Some(floor) = &world.level.floor else { return };
    for (p, color) in world.players.iter().zip([0xffa24a, 0x7ec8ff]) {
        let Some(p) = p.as_ref().filter(|p| p.active() && matches!(floor.room(p.pos), 0 | 1 | 2 | 3 | 5 | 6 | 7)) else { continue };
        let at = p.prev_pos.lerp(p.pos, t);
        // 둘이 한 화면을 나눠 쓰는 동안에는 눈이 멀어 사람이 작다. 빛을 키우고 머리 위에 제 빛깔의 도깨비불을 띄운다.
        let far = world.one_screen;
        let (halo, ring) = if far { ((5.0, 0.6), (3.0, 1.0)) } else { ((3.0, 0.42), (1.7, 0.7)) };
        fx::sprite(out, at - Vec3::Z * 0.7, halo.0, (hex(color), halo.1), (0, 0.0, 0.0));
        if p.ground.is_some() {
            fx::floor(out, at - Vec3::Y * (sim::RADIUS - 0.05), ring.0, (hex(color), ring.1), (3, 0.0));
        }
        if far {
            let tip = at + Vec3::Y * (2.5 + 0.12 * (time * 4.0).sin());
            fx::missile(out, fx::Style::Tint(hex(color)), tip, Vec3::NEG_Y, 0.34, (color % 97, 0.0));
            fx::sprite(out, tip, 2.0, (hex(color), 0.7), (0, 0.0, 0.0));
        }
    }
}

fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    marks(out, world, time, t);
    court::scene(out, world, time, t);
    arms::scene(out, world, time, t);
    stump::scene(out, world, time, t);
    chapels::scene(out, world, time, t);
    manor::scene(out, world, time, t);
    upside::scene(out, world, time, t);
    well::scene(out, world, time, t);
    model::scene(out, world, time, t);
    way::scene(out, world, time, t);
}
