//! 새 1층 "너새의 지붕"의 모습. 자리와 부딪히는 것은 `sim::roof`가, 모형의 크기는 `assets/scans/village.py`가 정한다.
//! 바위산이 두른 버려진 마을이다. 풀과 숲과 산처럼 닿지 않는 것만 여기서 더한다.

pub mod crown;
pub mod flyer;
pub mod gutter;
pub mod loft;
pub mod ridge;

use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::LazyLock;

use glam::{Mat4, Quat, Vec3};
use sim::World;
use sim::level::{Block, Level, SwitchKind};
use sim::roof::{AXIS, BELFRY, EAVE, FAR, HALF, HUNG, Kind, NEAR, ROAD, ROPES, ROW, SPAN, STONE as SLAB, THICK, Thing, WALK, WALL, decks, height, hoists, lie, posts, spot, stages, things, walls, ways};

use crate::devices;
use crate::links::Links;
use crate::models::{Rig, Theme, hex, instance, random};
use crate::render::{EARTH, GLOW, Instance, LEAF, NET, PLAIN, SCAN, STONE, VALE};
use crate::shapes::Shape::{self, *};
use crate::works::Works;
use crate::{roof_air, worn};

pub const THEME: Theme = Theme {
    floor: (STONE, 0x9ea2a4),
    wall: (STONE, 0x7e8488),
    hedge: (STONE, 0x646a6e),
    trim: 0xaeb2b4,
    cloths: [0x5e6e78, 0x76785e, 0x5a6470, 0x6c6a5c, 0x66707a],
    green: false,
};

pub(crate) const RIDGES: [Shape; 8] = [VilRidge0, VilRidge1, VilRidge2, VilRidge3, VilRidge4, VilRidge5, VilRidge6, VilRidge7];
/// 멀리 두른 산. 그림자의 범위에 걸치면 마을을 통째로 가리므로 그림자를 드리우지 않는다. 낮은 풀의 그림자는 보이지 않으면서 비싸다.
pub const SHADELESS: &[Shape] = &[VilGrassA, VilGrassB, VilGrassC, VilRidge0, VilRidge1, VilRidge2, VilRidge3, VilRidge4, VilRidge5, VilRidge6, VilRidge7, VilCastle, VilCastleCrag, GutFoot, CastleSouth, CastleNorth, CastleNave, CastleCrane, TitleHill, TitleRange, TitleCrane, TitleGate, TitleHook];

/// 가늘거나 낮아 사람을 가리지 않으므로 비우지 않는 것. 반만 비우면 불만 허공에 남는다. 꼭대기의 바깥벽은 눈이 피해 다니고, 비우면 속의 검은 널이 드러난다.
pub const WHOLLY: &[Shape] = &[VilLamp, VilLampGlass, VilShrine, ScaLadle, ScaMelt, ScaArm, ScaArmB, SumWall0, SumWall1, SumWall2, SumWall3, SumWall4, SumWall5, SumWall6, SumWall7];

const KIT: &[(Shape, &str)] = &[
    (VilHouse, "VilHouse"),
    (VilBarn, "VilBarn"),
    (VilCottage, "VilCottage"),
    (VilStable, "VilStable"),
    (VilChurch, "VilChurch"),
    (VilTower, "VilTower"),
    (VilWallHouse, "VilWallHouse"),
    (VilDeck, "VilDeck"),
    (VilRow, "VilRow"),
    (VilBucket, "VilBucket"),
    (VilSling, "VilSling"),
    (VilPost, "VilPost"),
    (VilBrace, "VilBrace"),
    (VilRail, "VilRail"),
    (VilWell, "VilWell"),
    (VilBarrel, "VilBarrel"),
    (VilTrough, "VilTrough"),
    (VilBench, "VilBench"),
    (VilHay, "VilHay"),
    (VilAnvil, "VilAnvil"),
    (VilPot, "VilPot"),
    (VilWoodpile, "VilWoodpile"),
    (VilGrave, "VilGrave"),
    (VilCross, "VilCross"),
    (VilFence, "VilFence"),
    (VilCampfire, "VilCampfire"),
    (VilWheel, "VilWheel"),
    (VilStoneEnd, "VilStoneEnd"),
    (VilStoneWall, "VilStoneWall"),
    (VilStoneWallB, "VilStoneWallB"),
    (VilStoneHeap, "VilStoneHeap"),
    (VilFenceB, "VilFenceB"),
    (VilLogs, "VilLogs"),
    (VilShrine, "VilShrine"),
    (VilLamp, "VilLamp"),
    (VilLampGlass, "VilLampGlass"),
    (VilRocks, "VilRocks"),
    (VilCrank, "VilCrank"),
    (VilArch, "VilArch"),
    (VilLoad, "VilLoad"),
    (VilGear, "VilGear"),
    (VilDeadTree, "VilDeadTree"),
    (VilCastle, "VilCastle"),
    (VilCastleLights, "VilCastleLights"),
    (VilTree, "VilTree"),
    (VilTreeB, "VilTreeB"),
    (VilSapling, "VilSapling"),
    (VilGrassA, "VilGrassA"),
    (VilGrassB, "VilGrassB"),
    (VilGrassC, "VilGrassC"),
    (VilHydrangea, "VilHydrangea"),
    (VilLupin, "VilLupin"),
    (VilDaisy, "VilDaisy"),
    (VilWeeds, "VilWeeds"),
    (VilIvy, "VilIvy"),
    (VilRidge0, "VilRidge0"),
    (VilRidge1, "VilRidge1"),
    (VilRidge2, "VilRidge2"),
    (VilRidge3, "VilRidge3"),
    (VilRidge4, "VilRidge4"),
    (VilRidge5, "VilRidge5"),
    (VilRidge6, "VilRidge6"),
    (VilRidge7, "VilRidge7"),
    (VilCrag0, "VilCrag0"),
    (VilCrag1, "VilCrag1"),
    (VilCrag2, "VilCrag2"),
    (VilBoulder, "VilBoulder"),
    (VilCastleCrag, "VilCastleCrag"),
];

/// 멀리서 보는 집과 나무. 그림은 `village.glb`의 것을 빌린다.
const AWAY: &[(Shape, &str)] = &[(VilHouseFar, "VilHouseFar"), (VilBarnFar, "VilBarnFar"), (VilCottageFar, "VilCottageFar"), (VilStableFar, "VilStableFar"), (VilTreeFar, "VilTreeFar"), (VilTreeBFar, "VilTreeBFar")];

pub const WORKS: Works = Works {
    kits: &[(include_bytes!("../assets/arms.glb"), &crate::arms::KIT), (include_bytes!("../assets/scans/village.glb"), KIT), (include_bytes!("../assets/scans/village_far.glb"), AWAY), (include_bytes!("../assets/scans/yard.glb"), &[(VilYard, "VilYard")]), (include_bytes!("../assets/scans/gutter.glb"), gutter::PARTS), (include_bytes!("../assets/scans/loft.glb"), loft::PARTS), (include_bytes!("../assets/scans/flyer.glb"), flyer::PARTS), (include_bytes!("../assets/scans/ridge.glb"), ridge::PARTS), (include_bytes!("../assets/scans/title.glb"), crate::title::PARTS), (crate::shapes::NEOSAE, &[(NeosaeHead, "NeosaeHead"), (Neosae, "Neosae"), (NeosaeWings, "NeosaeWings"), (NeosaeNeedle, "NeosaeNeedle"), (NeosaeReel, "NeosaeReel")])],
    standing: &[],
    plain: &[],
    jutting: &[],
    scene,
    cue: |out, at, n, age, seed| match n {
        0 | 1 => loft::cue(out, at, n, age, seed),
        sim::roof::flyer::FELL => flyer::cue(out, at, age, seed),
        _ => ridge::cue(out, at, n, age, seed),
    },
    // 4부터는 썰매길의 것이다. 차례는 정원의 활주로를 따르고 종만 바람바퀴의 소리로 바꾼다. 3, 10, 11은 이 층에서 쓰지 않는다.
    sounds: &{
        use crate::garden::works::SOUNDS as RAIL;
        const NONE: (f32, &[crate::sound::Note]) = (0.0, &[]);
        [loft::SOUNDS[0], loft::SOUNDS[1], flyer::FALL, NONE, RAIL[4], RAIL[5], RAIL[6], ridge::WHIRL, RAIL[8], RAIL[9], NONE, NONE, RAIL[12]]
    },
};

/// 사진으로 뜬 모형이면 그 결을 읽는 법. 차례는 `Shape`의 칸을 따른다.
pub fn form(shape: Shape) -> Option<u32> {
    let n = shape as u32;
    match shape {
        VilLampGlass | VilCastleLights | CastleLights | WellPanes | ScaMelt => None,
        VilHouseFar | VilBarnFar | VilCottageFar | VilStableFar => Some(SCAN),
        VilTreeFar | VilTreeBFar | SumWoods => Some(LEAF),
        _ if (SumNear0 as u32..=SumFar7 as u32).contains(&n) => Some(VALE),
        LoftScreen | LoftSides | LoftNetHalf | LoftBale | LoftFloor => Some(NET),
        _ if (GutShellLow as u32..=TitleHook as u32).contains(&n) || (WellWall0 as u32..=WellClapper as u32).contains(&n) => Some(SCAN),
        _ if (VilRidge0 as u32..=VilYard as u32).contains(&n) => Some(EARTH),
        _ if (VilTree as u32..VilRidge0 as u32).contains(&n) => Some(LEAF),
        // 종탑의 것은 모두 뜬 그림을 입었다. 빛나는 것을 더하면 위에 적는다.
        _ if n >= BelWall0 as u32 => Some(SCAN),
        _ if (VilHouse as u32..VilTree as u32).contains(&n) => Some(SCAN),
        _ => None,
    }
}

pub(crate) fn put(out: &mut Vec<Instance>, shape: Shape, at: Vec3, turn: Quat, size: Vec3) {
    out.push(instance(shape, at, turn, size, Vec3::ONE.extend(1.0), PLAIN));
}

/// 두 점 사이에 묶은 장대. `VilPost`와 `VilBrace`는 길이가 4다.
fn pole(out: &mut Vec<Instance>, shape: Shape, from: Vec3, to: Vec3) {
    let way = to - from;
    let count = (way.length() / 4.4).ceil().max(1.0);
    let turn = Quat::from_rotation_arc(Vec3::Y, way.normalize());
    for k in 0..count as u32 {
        // 이은 장대마다 옹이의 자리가 다르다.
        let spin = turn * Quat::from_rotation_y((k as f32 + from.x) * 2.3);
        put(out, shape, from + way * k as f32 / count, spin, Vec3::new(1.0, way.length() / count / 4.0, 1.0));
    }
}

/// 두 끝 사이를 널 모형으로 잇는다. 모형의 반길이와 반폭은 1.52와 2.8이다.
fn planks(out: &mut Vec<Instance>, ends: [Vec3; 2], half: f32, over: f32) {
    let (at, turn, long) = lie(ends);
    let count = (long / 3.2).ceil().max(1.0);
    let step = long / count;
    for k in 0..count as u32 {
        let along = turn * Vec3::X * (step * (k as f32 + 0.5) - long / 2.0);
        let flip = if k % 2 == 1 { Quat::from_rotation_y(PI) } else { Quat::IDENTITY };
        put(out, VilDeck, at + along, turn * flip, Vec3::new((step + over * 2.0) / 3.04, 1.0, half / 2.8));
    }
}

pub(crate) fn shape(thing: &Thing) -> Shape {
    // 같은 돌담과 울타리라도 몇은 무너졌다. 자리로 골라 늘 같다.
    let broken = random((thing.at.x * 13.0 + thing.at.z * 7.0) as i32 as u32) < 0.4;
    match thing.kind {
        Kind::House => VilHouse,
        Kind::Barn => VilBarn,
        Kind::Cottage => VilCottage,
        Kind::Stable => VilStable,
        Kind::Church => VilChurch,
        Kind::Tower => VilTower,
        Kind::WallHouse => VilWallHouse,
        Kind::StoneWall if broken => VilStoneWallB,
        Kind::StoneWall => VilStoneWall,
        Kind::StoneEnd => VilStoneEnd,
        Kind::Well => VilWell,
        Kind::Barrel => VilBarrel,
        Kind::Load => VilLoad,
        Kind::Heap => VilStoneHeap,
        Kind::Crag => VilCrag0,
        Kind::Bench => VilBench,
        Kind::Hay => VilHay,
        Kind::Anvil => VilAnvil,
        Kind::Pot => VilPot,
        Kind::Campfire => VilCampfire,
        Kind::Woodpile => VilWoodpile,
        Kind::Logs => VilLogs,
        Kind::Fence if broken => VilFenceB,
        Kind::Fence => VilFence,
        Kind::Grave => VilGrave,
        Kind::Cross => VilCross,
        Kind::Shrine => VilShrine,
        Kind::Lamp => VilLamp,
        Kind::Tree if broken => VilDeadTree,
        Kind::Tree => VilTree,
        Kind::TreeB => VilTreeB,
    }
}

/// 비계의 바깥 모서리에 세운 등의 각. 길이 어두운 쪽으로 굽는 데마다 하나씩이다.
const LIT: [f32; 5] = [306.0, 351.0, 419.0, 470.0, 536.0];

/// 켜진 등의 발. 마당의 것과 비계의 것이다.
static LAMPS: LazyLock<Vec<Vec3>> = LazyLock::new(|| {
    let yard = things().into_iter().filter(|t| t.kind == Kind::Lamp).map(|t| t.at);
    yard.chain(LIT.map(|a| spot(WALK + HALF - 0.1, a, height(a)))).collect()
});
/// 돌판의 줄이 모인 고리의 자리. 원점은 밑면 가운데다.
const SLING: Vec3 = Vec3::new(0.0, 0.90, 1.507);
/// `VilLamp`의 발에서 불꽃까지.
pub const FLAME: Vec3 = Vec3::new(0.0, 2.05, 0.0);

/// 물이 듣는 처마의 두 끝.
static EAVES: LazyLock<Vec<[Vec3; 2]>> = LazyLock::new(|| {
    let ends = |t: Thing| {
        let (long, out, high, spin) = match t.kind {
            Kind::House => (3.5, 3.17, 4.28, 0.0),
            Kind::Barn => (4.5, 3.42, 3.12, 0.0),
            Kind::Cottage => (3.0, 2.92, 2.30, 0.0),
            Kind::Stable => (5.0, 2.42, 2.37, 0.0),
            Kind::Church => (7.6, 4.0, 4.42, FRAC_PI_2),
            _ => return vec![],
        };
        let turn = Quat::from_rotation_y(t.turn + spin);
        [-1.0, 1.0].map(|s| [-long, long].map(|x| t.at + turn * Vec3::new(x, high, out * s))).to_vec()
    };
    things().into_iter().flat_map(ends).collect()
});

/// 아무도 뽑지 않은 풀. 길과 집에서 떨어진 데만 나고, 숲이 가까울수록 우거진다.
fn weeds(out: &mut Vec<Instance>) {
    let all = things();
    let ground: Vec<Vec3> = ROAD.iter().copied().take_while(|p| p.y == 0.0).collect();
    for n in 0..2200u32 {
        let luck = |k: u32| random(n * 11 + k);
        let r = 38.0 * luck(0).sqrt();
        let at = spot(r, luck(1) * 360.0, -0.05);
        let road = ground.windows(2).map(|w| { let d = w[1] - w[0]; let t = ((at - w[0]).dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0); at.with_y(0.0).distance(w[0] + d * t) }).fold(f32::INFINITY, f32::min);
        // 길섶에는 밟혀서 드문드문하다.
        if road < 1.7 + 1.2 * luck(2) || luck(3) > 0.55 + 0.45 * (r / WALL).min(1.0) {
            continue;
        }
        let inside = |t: &Thing| {
            let own = Quat::from_rotation_y(-t.turn) * (at - t.at);
            let half = match t.kind { Kind::House => [3.6, 3.0], Kind::Barn => [4.6, 3.2], Kind::Cottage => [3.1, 2.7], Kind::Stable => [5.3, 2.4], Kind::Church => [4.0, 7.8], Kind::Tower => [2.8, 2.8], Kind::WallHouse => [2.7, 0.8], Kind::Well => [1.2, 1.2], Kind::Campfire => [1.3, 1.3], _ => return false };
            own.x.abs() < half[0] && own.z.abs() < half[1]
        };
        if all.iter().any(inside) {
            continue;
        }
        let (kind, size) = match (luck(4) * 40.0) as u32 {
            0 => (VilHydrangea, 0.9),
            1 => (VilLupin, 0.9),
            2 | 3 => (VilSapling, 0.8),
            4..=9 => (VilWeeds, 0.8),
            10..=19 => (VilGrassB, 2.3),
            20..=29 => (VilGrassC, 2.3),
            _ => (VilGrassA, 2.0),
        };
        put(out, kind, at, Quat::from_rotation_y(luck(5) * TAU), Vec3::splat(size * (0.7 + 0.7 * luck(6))));
    }
}

pub fn decor(out: &mut Vec<Instance>, _: &Level) {
    gutter::decor(out);
    loft::decor(out);
    flyer::decor(out);
    ridge::decor(out);
    for thing in things() {
        let turn = Quat::from_rotation_y(thing.turn);
        put(out, shape(&thing), thing.at, turn, if thing.kind == Kind::Crag { Vec3::new(0.85, 1.55, 0.85) } else { Vec3::ONE });
    }
    for &at in LAMPS.iter() {
        if at.y > 0.0 {
            put(out, VilLamp, at, Quat::from_rotation_y(at.x), Vec3::ONE);
        }
        out.push(instance(VilLampGlass, at, Quat::from_rotation_y(if at.y > 0.0 { at.x } else { 0.0 }), Vec3::ONE, (hex(0xffb060) * 1.6).extend(1.0), GLOW));
    }
    weeds(out);

    for ends in decks() {
        let hole = spot(WALK, SLAB, height(SLAB));
        if ends[0].midpoint(ends[1]).distance(hole) < 0.5 {
            // 돌판이 매달린 데는 널을 뚫어 두 옆만 남긴다.
            for off in [-1.98, 1.98] {
                planks(out, ends.map(|p| p + (p - AXIS).with_y(0.0).normalize() * off), 0.42, 0.2);
            }
            continue;
        }
        planks(out, ends, HALF, 0.2);
    }
    for (ends, half) in stages() {
        planks(out, ends, half, 0.0);
    }
    // 장대는 바닥에서 널 밑까지 이어 묶고, 옆의 장대와 하나 걸러 버팀목으로 잇는다.
    let feet: Vec<[Vec3; 2]> = posts().collect();
    for (n, [foot, top]) in feet.iter().enumerate() {
        pole(out, VilPost, *foot, *top);
        if let Some([next, high]) = feet.iter().skip(n + 1).find(|[next, _]| (1.6..7.5).contains(&next.distance(*foot))) {
            pole(out, VilBrace, foot.lerp(*top, if n % 2 == 0 { 0.35 } else { 0.62 }), next.lerp(*high, 0.95));
        }
    }
    // 난간뜰은 종탑의 옆구리에서 버팀목 둘로 받친다.
    let ([_, tower], [g, s]) = (walls(), ways(sim::roof::END));
    let far = tower + g * 5.34;
    for side in [-1.2, 1.2] {
        pole(out, VilPost, far.with_y(BELFRY - 4.2) + s * side, tower.with_y(BELFRY - 0.45) + g * 8.8 + s * side);
    }
    // 도개교 건너의 뜰은 바위에서 버틴다. 성으로 드는 문은 바위에 박혔다.
    let deck = tower.with_y(BELFRY);
    for side in [-1.2, 1.2] {
        pole(out, VilPost, deck + g * 18.8 - Vec3::Y * 4.5 + s * side, deck + g * 15.2 - Vec3::Y * 0.45 + s * side);
    }
    put(out, VilArch, deck + g * 17.65, Quat::from_rotation_y((-g.x).atan2(-g.z)), Vec3::ONE);
    // 두레박을 매단 외기둥. 길에서 먼 쪽에만 세워 능력을 배우는 장면의 사람을 가리지 않는다.
    let [low, high] = hoists().map(|(bottom, top, _)| (bottom, bottom.with_y(top + 3.7)));
    let post = -ways(sim::roof::START)[1] * 1.62;
    pole(out, VilPost, low.0 + post, low.1 + post + Vec3::Y * 0.5);
    pole(out, VilPost, low.1 + post * 1.3, low.1 - post * 0.43);
    pole(out, VilBrace, low.1 + post - Vec3::Y * 1.5, low.1);
    // 종탑 옆의 것은 밑이 길이라 기둥 없이 탑에서 들보만 내민다.
    pole(out, VilPost, (high.1 + s * 2.2).with_y(BELFRY), high.1 + s * 2.2 + Vec3::Y * 0.2);
    pole(out, VilPost, high.1 + s * 2.2, high.1 - s * 0.7);
    pole(out, VilBrace, high.1 + s * 1.5 - Vec3::Y * 1.7, high.1);
    // 차고 오를 벽에는 부러진 비계의 밑동이 줄줄이 박혀 있다.
    let steps = |out: &mut Vec<Instance>, foot: Vec3, [face, side]: [Vec3; 2], high: f32, half: f32| {
        let rows = ((high - 0.6) / 1.1) as i32;
        for (row, x) in (0..rows).flat_map(|row| (-2..=2).map(move |x| (row, x))) {
            let slide = x as f32 * 1.05 + if row % 2 == 0 { 0.26 } else { -0.26 };
            if slide.abs() < half {
                let at = foot + Vec3::Y * (0.9 + row as f32 * 1.1) + side * slide;
                let long = 0.07 + 0.07 * random((row * 7 + x + 40) as u32);
                put(out, VilPost, at + face * 0.3, Quat::from_rotation_arc(Vec3::Y, -face), Vec3::new(0.8, long, 0.8));
            }
        }
    };
    let ([gate, _], [f, r]) = (walls(), ways(sim::roof::START));
    steps(out, gate, [-f, r], EAVE, 2.4);
    steps(out, tower, [-g, s], BELFRY - tower.y, 1.5);
}

/// 방 바깥을 두르는 숲과 바위와 산과 성. `only`가 지나간 뒤에 불려 방에서 멀어도 지워지지 않는다.
pub fn surround(out: &mut Vec<Instance>, room: Option<usize>) {
    match room {
        Some(1) => return gutter::surround(out),
        Some(2) => return loft::surround(out),
        Some(3) => return flyer::surround(out),
        Some(4) => return ridge::surround(out),
        _ => {}
    }
    put(out, VilYard, AXIS, Quat::IDENTITY, Vec3::ONE);
    for ridge in RIDGES {
        // 마을 가까이로는 물러나고 낮아, 능선 위로 하늘이 넓게 보인다.
        put(out, ridge, AXIS - Vec3::Y * 0.8, Quat::IDENTITY, Vec3::new(43.0, 27.0, 43.0));
    }
    // 숲이 길을 막는다. 산으로 갈수록 바위가 는다.
    for n in 0..64u32 {
        let luck = |k: u32| random(n * 17 + k + 5000);
        let a = (n as f32 + 0.7 * luck(0)) * 360.0 / 64.0;
        let r = 27.6 + 13.0 * luck(1);
        let (shape, size) = match n % 8 {
            0 | 3 => (VilTree, 0.9),
            1 | 5 => (VilTreeB, 1.0),
            2 => (VilDeadTree, 1.1),
            6 => (VilBoulder, 1.5),
            7 => (VilDeadTree, 0.8),
            _ => (VilBoulder, 0.9),
        };
        put(out, shape, spot(r, a, 0.1), Quat::from_rotation_y(luck(2) * TAU), Vec3::splat(size * (0.8 + 0.5 * luck(3))));
    }
    for (n, (shape, r, a)) in [(VilCrag0, 41.0, 20.0), (VilCrag1, 39.0, 75.0), (VilCrag2, 36.0, 118.0), (VilCrag0, 42.0, 160.0), (VilCrag1, 39.0, 205.0), (VilCrag2, 36.0, 250.0), (VilCrag1, 41.0, 290.0), (VilCrag2, 37.0, 335.0)].into_iter().enumerate() {
        put(out, shape, spot(r, a, 0.0), Quat::from_rotation_y(n as f32 * 1.9), Vec3::ONE);
    }
    let (at, turn) = CASTLE;
    let turn = Quat::from_rotation_y(turn);
    put(out, VilCastleCrag, at, turn, Vec3::splat(1.25));
    put(out, VilCastle, at, turn, Vec3::splat(1.25));
    out.push(instance(VilCastleLights, at, turn, Vec3::splat(1.25), (hex(0xffb060) * 1.4).extend(1.0), GLOW));
}

/// 언젠가 오를 성. 종탑에 선 도개교 너머의 능선에 섰다.
const CASTLE: (Vec3, f32) = (Vec3::new(54.0, 34.0, 81.0), -2.62);

/// 돌판의 무게로 끌려 올라오는 다리의 널. 도개교는 기울어 움직이므로 `machines`가 그린다.
pub fn bridge(rig: &mut Rig, b: &Block, group: usize) {
    if group == NEAR {
        rig.material = PLAIN;
        rig.turned(VilRow, Vec3::Y * THICK / 2.0, Quat::IDENTITY, Vec3::new(b.half.x * 2.0 / 2.9, 1.0, ROW / 1.2), Vec3::ONE);
    }
}

/// 길옆 기둥에 걸린, 벽을 타던 이들의 연장. 집으면 기둥만 남는다.
pub fn gear(out: &mut Vec<Instance>, at: Vec3, taken: bool, time: f32) {
    let [f, r] = ways(sim::roof::START);
    let foot = at - Vec3::Y * 1.4 + r * 1.1;
    pole(out, VilPost, foot, foot + Vec3::Y * 1.95);
    if !taken {
        let hang = foot + Vec3::Y * 1.75 - f * 0.12;
        put(out, VilGear, hang, Quat::from_rotation_y((-f.x).atan2(-f.z)), Vec3::ONE);
        worn::fire(out, foot + Vec3::Y * 1.97, 0.2, 1.0, time, 17);
    }
}

/// +x가 `to`를 보게 돌린다. +z는 그 오른쪽이다.
fn along(to: Vec3) -> Quat {
    Quat::from_rotation_y((-to.z).atan2(to.x))
}

/// 도르래 바퀴를 기둥에 달고, 줄이 걸리는 굴대의 자리를 돌려준다. 바퀴의 면은 `to`를 본다.
fn pulley(out: &mut Vec<Instance>, foot: Vec3, to: Vec3, (size, angle): (f32, f32), time: f32) -> Vec3 {
    let turn = Quat::from_rotation_y(to.x.atan2(to.z));
    let axle = Vec3::new(0.0, 1.05, 0.26);
    worn::winch(out, (VilPost, VilWheel), (foot, turn), (axle, size), (angle, true), time);
    foot + turn * axle
}

/// 밧줄에 매단 돌판과 거기서 다리까지 이어진 줄, 떨어지는 돌, 종탑 위의 도개교. 모두 문이 열린 정도 하나를 따라 움직여 줄과 다리가 어긋나지 않는다.
pub fn machines(out: &mut Vec<Instance>, bones: &mut Vec<Mat4>, world: &World, links: &Links, t: f32, time: f32) {
    match world.room() {
        Some(1) => return gutter::machines(out, world, links, t, time),
        Some(2) => return loft::machines(out, bones, world, links, t, time),
        Some(3) => return flyer::machines(out, world, links, t, time),
        Some(4) => return ridge::machines(out, world, time),
        Some(5) => return,
        _ => {}
    }
    let level = &world.level;
    let rope = |out: &mut Vec<Instance>, line: &[Vec3]| line.windows(2).for_each(|p| devices::cord(out, CordRope, p[0], p[1], 1.0));
    let gate = |group: usize| level.gates.iter().filter(move |g| g.group == group);
    let open = |group: usize| gate(group).next().map_or(0.0, |g| g.t);
    let ([_, tower], [g, s]) = (walls(), ways(sim::roof::END));
    let deck = tower.with_y(BELFRY);
    let (lift, freed) = (open(NEAR), open(FAR));

    // 매단 돌판. 돌이 떨어져 다리를 대신 붙들면 첫 돌판은 도로 떠올라 선 사람을 놓아준다.
    let mut downs = vec![];
    for (n, plate) in level.switches.iter().enumerate().filter(|(_, s)| s.kind == SwitchKind::Plate) {
        let mut down = links.eased(n, plate.on_until >= world.tick.max(1), t);
        let first = plate.group == NEAR;
        if first {
            down *= 1.0 - freed;
        }
        let way = if first { ways(SLAB)[0] } else { g };
        // 종탑의 앞의 것은 왼쪽 줄에, 뒤의 것은 오른쪽 줄에 매였다.
        let turn = along(if downs.len() == 1 { -way } else { way });
        let at = plate.pos + Vec3::Y * (0.10 - 0.10 * down);
        put(out, VilSling, at, turn, Vec3::ONE);
        downs.push((down, at + turn * SLING));
    }
    let &[(_, first), (left, port), (right, starboard)] = &downs[..] else { return };

    // 첫 다리의 줄. 돌판에서 바퀴 둘을 지나 기둥 머리를 넘어 널의 모서리에 묶였다.
    let [f, r] = ways(SLAB);
    let on = |r: f32, a: f32, up: f32| spot(r, a, height(a) + up);
    let wheels = [327.4, 341.0].map(|a| pulley(out, on(WALK + 2.05, a, 0.0), -f * 0.6 - r * 0.8, (0.8, lift * 9.0), time));
    let mast = |out: &mut Vec<Instance>, r: f32, a: f32| {
        let foot = on(r, a, 0.0);
        pole(out, VilPost, foot - Vec3::Y * 0.4, foot + Vec3::Y * 3.4);
        foot + Vec3::Y * 3.3
    };
    let tops = [(WALK - 2.5, 354.0), (WALK + 2.5, 354.0), (WALK - 2.5, 416.0), (WALK + 2.5, 416.0)].map(|(r, a)| mast(out, r, a));
    let blocks: Vec<&Block> = gate(NEAR).map(|g| &level.blocks[g.block]).collect();
    let corner = |b: &Block, x: f32, z: f32| b.center + b.rot * Vec3::new(b.half.x * x * 0.9, b.half.y, ROW * z * 0.95);
    if let [head, .., tail] = blocks[..] {
        rope(out, &[first, wheels[0], wheels[1], tops[1], corner(head, -1.0, 1.0)]);
        rope(out, &[tops[0], corner(head, -1.0, -1.0)]);
        rope(out, &[tops[2], corner(tail, 1.0, -1.0)]);
        rope(out, &[tops[3], corner(tail, 1.0, 1.0)]);
    }

    // 다리를 대신 붙들 돌. 건너온 사람이 가로지른 줄을 끊으면 떨어진다.
    if let Some(stone) = gate(FAR).next() {
        let at = stone.closed.lerp(stone.open, stone.t * stone.t) - Vec3::Y * 0.5;
        let arm = spot(HUNG[0], HUNG[1], height(416.0) + 3.4);
        pole(out, VilPost, tops[2] + (tops[2] - arm).normalize() * 0.4, arm + (arm - tops[2]).normalize() * 0.3);
        put(out, VilLoad, at, along(ways(HUNG[1])[0]), Vec3::ONE);
        rope(out, &[at + Vec3::Y * 1.32, arm, tops[2]]);
        if !level.group_on(FAR, world.tick) {
            let across = [2, 3].map(|n| tops[n] - Vec3::Y * 2.75);
            rope(out, &across);
            rope(out, &[across[0], at + Vec3::Y * 0.5]);
        }
    }

    // 도개교. 돌판 하나에 조금 숙이고, 둘이 함께 실으면 제 무게로 넘어간다.
    let fall = open(SPAN);
    let hinge = deck + g * 9.3;
    let (sin, cos) = ((86.0 - 6.0 * (left + right)) * (1.0 - fall * fall)).to_radians().sin_cos();
    let tip = hinge + (g * cos + Vec3::Y * sin) * 5.2;
    planks(out, [hinge, tip], 1.5, 0.0);
    let swung = |down: f32| down * 1.2 + fall * fall * 8.0;
    // 바퀴는 카메라를 스치지 않게 난간 밖으로 내고, 널 밑에서 버팀목으로 받친다.
    for (from, down, side, along) in [(port, left, -s, 4.2), (starboard, right, s, 5.7)] {
        let foot = deck + g * along + side * 2.05 - Vec3::Y * 0.3;
        pole(out, VilBrace, deck + g * along + side * 0.9 - Vec3::Y * 0.5, foot + Vec3::Y * 0.05);
        let reel = pulley(out, foot, -g, (0.5, swung(down)), time);
        rope(out, &[from, reel, tip + side * 1.35]);
    }
}

/// 손으로 돌리는 바퀴가 보는 쪽. 달려오는 사람을 마주 본다.
pub fn heading(at: Vec3) -> Quat {
    let a = if at.y > BELFRY { sim::roof::END } else { sim::roof::START };
    let back = -ways(a)[0];
    Quat::from_rotation_y(back.x.atan2(back.z))
}

/// 두레박의 밧줄과 마을의 공기.
fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    match world.room() {
        Some(1) => return gutter::scene(out, world, time, t),
        Some(2) => return loft::scene(out, world, time),
        Some(3) => return flyer::scene(out, world, time, t),
        Some(4) => return ridge::scene(out, world, time, t),
        // 무대의 것은 `garden::nest`가 그리고, 여기서는 마을의 공기만 보탠다.
        Some(5) => return roof_air::air(out, world, time, t, &[], &[]),
        _ => {}
    }
    let Some(floor) = &world.level.floor else { return };
    let flames: Vec<Vec3> = LAMPS.iter().map(|at| *at + FLAME).collect();
    for (n, at) in flames.iter().enumerate() {
        worn::fire(out, *at - Vec3::Y * 0.05, 0.22, 1.0, time, n as u32 * 7);
    }
    // 깨어난 두 사람의 머리맡에 놓인 등. 허리에 차고 나면 없다.
    for (n, at) in world.bedside().into_iter().flatten().enumerate() {
        crate::lantern::laid(out, n, at, 0.5 + n as f32);
    }
    roof_air::air(out, world, time, t, &[], &flames);
    roof_air::drips(out, world, time, &EAVES);
    for (n, (m, (_, top, _))) in floor.movers.iter().zip(hoists()).enumerate() {
        let block = &world.level.blocks[m.block];
        // 능력을 배우는 장면의 눈앞을 지나는 줄은 걷어 둔다.
        if n == 0 && world.cinema(1.0).is_some() {
            continue;
        }
        let ring = block.center + Vec3::Y * 2.4;
        for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            devices::cord(out, CordRope, block.center + block.rot * Vec3::new(x * block.half.x * 0.9, 0.3, z * block.half.z * 0.9), ring, 0.8);
        }
        devices::cord(out, CordRope, ring, ring.with_y(top + 3.7), 1.0);
        // 들보를 넘은 줄은 두레박을 내려 줄 바퀴에 감겼다.
        for crank in world.level.switches.iter().filter(|s| s.group == ROPES[n]) {
            devices::cord(out, CordRope, ring.with_y(top + 3.7), crank.pos + Vec3::Y * 0.15, 1.0);
        }
    }
}
