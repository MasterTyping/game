//! 층마다 다른 가게의 그림. 정원의 가게는 바람 장수 달래가 지키는, 마른 우물을 두른 여덟모 방이다.

use glam::{Quat, Vec3};
use sim::World;
use sim::castle::{Floor, Place};
use sim::chat::Folk;
use sim::story::Speaker;
use sim::shop::{ALTAR, APSE, AXIS, BLOW, DAIS, DIAL, DRIFT_WAY, FLARE, GALES, Gale, KEYS, EAST, NARROW, NICHE, NORTH, PEGS, PIT, PROW, WELL, WELL_WIDE, WINGS, apse, around, corners, row};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

pub mod works;

use crate::dressing::gothic;
use crate::fx;
use crate::models::{Rig, hex, instance, random};
use crate::render::{GLOW, Instance, PLAIN, STONE, WOOD};
use crate::shapes::Shape::{self, *};

/// 물건을 얹는 상과 값표의 모형, 값표의 크기와 거기 적는 수의 빛깔(살 수 있을 때와 모자랄 때), 지갑 깃발의 천과 자리와 도는 각과 크기.
pub struct Counter {
    pub stand: Shape,
    pub board: Shape,
    pub tall: f32,
    pub ink: [u32; 2],
    pub cloth: Vec3,
    pub purse: (Vec3, f32, f32),
}

pub fn counter(keep: Place) -> Counter {
    // 분필로 적은 수. 어두운 성에서 튀지 않되 살 수 있는지는 한눈에 갈린다.
    let ink = [0xa8d088, 0xe87a5c];
    match keep {
        // 달래의 가게는 상과 값표가 방을 둘러 놓여 눈에 가까우므로 작은 것을 쓴다. 지갑은 북서쪽 벽에 건다.
        Place::Garden => Counter { stand: RootStand, board: SlateTag, tall: 1.05, ink, cloth: Vec3::new(0.12, 0.17, 0.16), purse: (Vec3::new(5.75, 4.3, -4.25), FRAC_PI_4, 0.8) },
        Place::Clock => Counter { stand: GearStand, board: FlipTag, tall: 1.15, ink, cloth: Vec3::new(0.10, 0.13, 0.20), purse: (Vec3::new(14.6, 5.5, -3.8), -0.55, 0.85) },
        Place::Crystal => Counter { stand: FrostStand, board: FrostTag, tall: 1.2, ink: [0xc4f0ff, 0xffb4a4], cloth: Vec3::new(0.16, 0.24, 0.32), purse: (around(2.42, 10.7).with_y(5.4), 2.42 - FRAC_PI_2, 0.85) },
        // 어음에 먹으로 적으므로 글씨가 어둡다.
        Place::Heart => Counter { stand: DebtStand, board: DebtTag, tall: 1.2, ink: [0x1c3a14, 0x9a1410], cloth: Vec3::new(0.16, 0.07, 0.18), purse: (Vec3::new(14.75, 5.7, -0.4), -0.915, 0.85) },
        Place::Throne => Counter { stand: TrunkStand, board: ClaimTag, tall: 1.2, ink: [0xe8d8a0, 0xff8a6a], cloth: Vec3::new(0.24, 0.08, 0.11), purse: (Vec3::new(4.7, 5.9, -0.85), 0.0, 0.85) },
        _ => Counter { stand: CaskStand, board: SlateTag, tall: 1.3, ink, cloth: Vec3::new(0.26, 0.10, 0.08), purse: (Vec3::new(17.95, 5.2, -5.95), -FRAC_PI_4, 0.9) },
    }
}

/// 움직이지 않는 것을 놓는다.
pub fn decor(out: &mut Vec<Instance>, keep: Place) {
    match keep {
        Place::Garden => well(out),
        Place::Clock => bellows(out),
        Place::Crystal => conservatory(out),
        Place::Heart => chapel(out),
        Place::Throne => cloakroom(out),
        _ => cellar(out),
    }
}

/// 가게마다의 불꽃 빛깔. 서리의 촛불은 얼어 푸르고, 그믐의 촛불은 식은 숯처럼 붉다.
pub fn flame(keep: Place) -> u32 {
    match keep {
        Place::Crystal => 0x9cd4ff,
        Place::Heart => 0xff7a62,
        _ => gothic::style(Place::Shop).lamp,
    }
}

/// 가게를 보는 두더지. 몸은 같고 옷과 짐이 다르다.
pub fn keeper(out: &mut Vec<Instance>, world: &World, floor: &Floor, folk: &Folk, time: f32) {
    // 모형, 바라보는 쪽, 눈빛, 털과 옷에 곱하는 밝기. 달래의 털과 누더기, 한결의 짙은 외투는 어두워 구석에서도 먼저 눈에 띄게 밝힌다.
    let (body, front, eyes, light) = match folk.who {
        // 달래는 우물을 내려다보며 비스듬히 서고, 모리는 주사위 판을, 한결은 태엽 기둥을 본다.
        Speaker::Peddler(Place::Clock) => (Hangyeol, Vec3::new(-0.45, 0.0, 1.0), 0xffe0a0, 1.6),
        // 서리는 거울 쪽에 귀를 기울이느라 손님을 비껴 서고, 그믐은 제단 너머로 곧게 마주 본다.
        Speaker::Peddler(Place::Crystal) => (Seori, Vec3::new(0.55, 0.0, 0.9), 0x90d8ff, 1.6),
        Speaker::Peddler(Place::Heart) => (Geumeum, Vec3::Z, 0xff5030, 1.7),
        // 마루는 외투의 사슬 쪽으로 몸을 틀고 고개를 숙여 맞는다.
        Speaker::Peddler(Place::Throne) => (Maru, Vec3::new(0.35, 0.0, 1.0), 0xe0b860, 1.25),
        Speaker::Peddler(_) => (Dallae, Vec3::new(-0.75, 0.0, 0.85), 0xa8e070, 1.7),
        _ => (Mole, Vec3::new(0.35, 0.0, 1.0), 0xffa040, 1.0),
    };
    // 이야기하는 동안은 두 사람 쪽으로 돌아선다.
    let near: Vec<Vec3> = world.players.iter().flatten().map(|p| p.pos - folk.pos).collect();
    let yaw = if world.talk.is_some() && !near.is_empty() { near.iter().sum::<Vec3>() } else { front };
    // 늙은 숨을 쉬느라 천천히 부푼다. 발은 바닥에 붙어 있다.
    let (size, bow) = if body == Maru { (1.35, 0.087) } else { (1.3, 0.0) };
    let (turn, tall) = (Quat::from_rotation_y((-yaw.x).atan2(-yaw.z)) * Quat::from_rotation_x(-bow), size * (1.0 + (time * 1.3).sin() * 0.006));
    let at = folk.pos + Vec3::Y * 1.22 * tall;
    out.push(instance(body, at, turn, Vec3::splat(tall), Vec3::splat(light).extend(1.0), PLAIN));
    // 안경이나 두건 속에서 타는 눈
    for side in [-0.165, 0.165] {
        out.push(instance(Ball, at + turn * Vec3::new(side, 0.553, -0.625) * tall, Quat::IDENTITY, Vec3::splat(0.05), hex(eyes).extend(1.0), GLOW));
    }
    match body {
        Hangyeol => works::pendulum(out, at + turn * Vec3::new(1.07, 0.88, -0.54) * tall, turn, tall, time),
        Seori => works::fork(out, at + turn * Vec3::new(1.07, 0.94, -0.54) * tall, turn, tall, time),
        Maru => works::tags(out, at + turn * Vec3::new(1.07, 0.88, -0.54) * tall, turn, tall, time),
        Dallae => pinwheel(out, floor, at + turn * Vec3::new(1.07, 0.94, -0.76) * tall, turn, tall, time),
        _ => {
            // 지팡이에 건 등불. 자리는 `bosses.py`의 등과 같다.
            let lamp = at + turn * Vec3::new(1.07, 0.58, -0.54) * tall;
            let waver = 1.0 + 0.10 * (time * 7.3).sin() * (time * 3.1).sin();
            let (core, halo) = if body == Geumeum { (0xb070ff, 0x8a48e0) } else { (0xffa040, 0xff8a30) };
            out.push(instance(Ball, lamp, Quat::IDENTITY, Vec3::new(0.10, 0.19, 0.10) * waver, hex(core).extend(1.0), GLOW));
            fx::sprite(out, lamp, 1.7 * waver, (hex(halo), 0.55), (0, 0.0, 0.0));
        }
    }
}

/// `n`번째 벽의 앞에 놓는 자리. 0이 북쪽이고 서쪽으로 돈다. `side`는 벽을 따라 오른쪽, `out`은 벽에서 떨어진 거리다.
fn wall(n: u32, side: f32, y: f32, out: f32) -> (Vec3, Quat) {
    let turn = Quat::from_rotation_y(n as f32 * FRAC_PI_4);
    (WELL + turn * Vec3::new(side, y, out - WELL_WIDE), turn)
}

/// 봉한 단지. 밀랍을 싼 천의 빛깔이 저마다 다르다.
fn jar(rig: &mut Rig, at: Vec3, turn: Quat, size: f32, seed: u32) {
    let cloth = [0xc8b690, 0x8e9a7c, 0xa88468, 0x8a94a4][seed as usize % 4];
    let shade = 0.75 + 0.35 * random(seed + 7);
    rig.turned(WindJar, at, turn, Vec3::splat(size), Vec3::splat(shade));
    rig.turned(JarCap, at, turn, Vec3::splat(size), hex(cloth));
}

/// 달래의 가게. 움직이지 않는 것을 놓는다.
fn well(out: &mut Vec<Instance>) {
    let lamp = hex(gothic::style(Place::Shop).lamp);
    let mut rig = Rig { material: PLAIN, ..Rig::new(out, Vec3::ZERO, Quat::IDENTITY) };
    // 우물을 겹겹이 두른 판석
    for n in 0..4 {
        rig.turned(WellPaving, WELL + Vec3::Y * 0.02, Quat::from_rotation_y(n as f32 * FRAC_PI_2), Vec3::ONE, Vec3::ONE);
    }
    // 우물의 난간과 끝없이 내려가는 어둠
    rig.turned(WellHead, WELL, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    rig.material = STONE;
    for n in 0..8 {
        let turn = Quat::from_rotation_y(n as f32 * FRAC_PI_4);
        for y in [-0.9, -2.7] {
            rig.turned(Box, WELL + turn * Vec3::new(0.0, y, -1.13), turn, Vec3::new(0.95, 1.8, 0.35), Vec3::splat(if y > -1.0 { 0.10 } else { 0.03 }));
        }
    }
    rig.turned(Cylinder, WELL - Vec3::Y * 3.0, Quat::IDENTITY, Vec3::new(2.6, 0.1, 2.6), Vec3::splat(0.004));
    rig.material = PLAIN;

    // 단지를 얹은 돌
    rig.material = STONE;
    for (n, (_, at)) in GALES.into_iter().enumerate() {
        for (wide, tall) in [(1.3, 0.14), (1.06, 0.27)] {
            rig.turned(Cylinder, at + Vec3::Y * tall / 2.0, Quat::from_rotation_y(n as f32), Vec3::new(wide, tall, wide), Vec3::splat(0.2 + 0.02 * n as f32));
        }
    }
    rig.material = PLAIN;

    // 벽마다 시렁에 봉한 단지가 늘어섰다. 북쪽은 나가는 문이다.
    for (n, side, y) in [(1, 0.3, 1.9), (2, 1.2, 2.0), (6, -1.2, 2.0), (7, 0.1, 2.3)] {
        let (at, turn) = wall(n, side, y, 0.42);
        rig.turned(Shelf, at, turn, Vec3::ONE, Vec3::splat(0.55));
    }
    for (n, side, y) in [(1, 0.3, 3.0), (2, 1.2, 3.3), (6, -1.2, 3.3), (7, 0.1, 3.5), (7, 0.1, 4.7)] {
        let (at, turn) = wall(n, side, y, 0.36);
        rig.material = WOOD;
        rig.turned(Box, at - Vec3::Y * 0.05, turn, Vec3::new(2.9, 0.09, 0.56), Vec3::splat(0.42));
        rig.material = PLAIN;
        for end in [-1.15, 1.15] {
            let (at, _) = wall(n, side + end, y - 0.08, 0.02);
            rig.turned(HallCorbel, at, turn, Vec3::new(0.18, 0.32, 0.85), Vec3::splat(0.5));
        }
        for k in 0..5 {
            let luck = n * 31 + (y * 10.0) as u32 * 7 + k;
            if random(luck) < 0.2 {
                continue;
            }
            let (at, turn) = wall(n, side + (k as f32 - 2.0) * 0.56 + (random(luck + 40) - 0.5) * 0.08, y, 0.36);
            jar(&mut rig, at, turn * Quat::from_rotation_y(random(luck + 80) * TAU), 0.46 + 0.16 * random(luck + 120), luck);
        }
    }
    // 천장의 갈비뼈에 매단 단지. 바람이 불면 서로 부딪쳐 운다.
    for (n, (x, z, y, size)) in [(-5.2, -0.4, 5.0, 0.6), (-1.9, -4.9, 5.6, 0.5), (2.1, -4.8, 5.2, 0.6), (5.0, -0.7, 5.3, 0.5), (2.7, -5.1, 5.9, 0.42)].into_iter().enumerate() {
        let at = WELL + Vec3::new(x, y, z);
        rig.turned(CordRope, at + Vec3::Y * 0.9 * size, Quat::IDENTITY, Vec3::new(0.6, 5.0, 0.6), Vec3::splat(0.6));
        jar(&mut rig, at, Quat::from_rotation_y(n as f32), size, n as u32 + 3);
    }
    // 벽을 타고 내려온 마른 덩굴과 무너진 귀퉁이
    for (n, side, y) in [(1, 1.9, 6.6), (2, 2.3, 6.6), (7, -2.0, 6.8), (6, -2.4, 6.4), (0, -2.1, 6.4)] {
        let (at, turn) = wall(n, side, y, 0.12);
        rig.turned(VineCurtain, at, turn, Vec3::new(1.1, 1.5, 1.0), Vec3::new(0.62, 0.66, 0.5));
    }
    for (shape, n, side, out, turn, size) in [
        (ClayPots, 1, -1.7, 0.75, 0.4, 1.0),
        (Sacks, 2, -1.9, 0.75, -0.2, 0.85),
        (PlanterBox, 3, 0.9, 0.55, 0.1, 1.1),
        (WateringCans, 3, -0.9, 0.8, 1.9, 1.0),
        (HighChair, 7, 1.5, 0.8, 0.35, 1.0),
        (RootTangle, 5, -0.6, 0.5, 0.0, 1.0),
        (Barrels, 6, -2.0, 0.7, 0.3, 0.8),
        (Rubble, 5, 1.6, 0.9, 1.0, 1.2),
        (FernClump, 3, 2.3, 0.7, 0.0, 1.1),
        (FernClump, 5, 2.2, 0.8, 2.0, 0.9),
        (FernClump, 1, 2.3, 0.6, 1.0, 0.8),
    ] {
        let (at, face) = wall(n, side, 0.03, out);
        rig.turned(shape, at, face * Quat::from_rotation_y(turn), Vec3::splat(size), Vec3::splat(0.8));
    }
    // 우물 곁에 풀어 둔 두레박
    rig.turned(WellBucket, WELL + Vec3::new(-0.2, 0.92, -2.35), Quat::from_rotation_y(0.7), Vec3::splat(0.52), Vec3::splat(0.75));
    // 촛불
    for (n, side) in [(1, 2.35), (7, -2.35), (2, -2.5), (6, 2.3)] {
        let (at, turn) = wall(n, side, 0.03, 0.55);
        gothic::candelabrum(rig.out, at, turn, lamp);
    }
    for (n, side, y) in [(0, -2.2, 3.2), (0, 2.2, 3.2)] {
        let (at, turn) = wall(n, side, y, 0.0);
        gothic::lamp(rig.out, at, turn, 0.0, gothic::style(Place::Shop).lamp);
    }
    // 달래의 얼굴을 비추는 등
    rig.turned(ChainLamp, WELL + Vec3::new(3.1, 5.3, -1.7), Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    fx::sprite(rig.out, WELL + Vec3::new(3.1, 4.1, -1.7), 0.9, (lamp, 0.6), (0, 0.0, 0.0));
    let face = WELL + Vec3::new(5.7, 0.03, -0.7);
    gothic::candelabrum(rig.out, face, Quat::from_rotation_y(-FRAC_PI_2), lamp);
    for at in [Vec3::new(1.02, 0.74, 0.62), Vec3::new(-0.72, 0.74, -0.98)] {
        rig.turned(Candles, WELL + at, Quat::from_rotation_y(at.x), Vec3::splat(0.7), Vec3::ONE);
        fx::sprite(rig.out, WELL + at + Vec3::Y * 0.35, 0.6, (lamp, 0.7), (0, 0.0, 0.0));
    }
}

/// `from`에서 `to`까지 벽의 칸을 잇는다. 벽은 `from`에서 `to`를 볼 때 오른쪽을 본다. 칸의 폭은 4다.
fn walls(rig: &mut Rig, from: Vec3, to: Vec3, tall: f32, tint: Vec3, bays: &[Shape]) {
    let way = to - from;
    let turn = Quat::from_rotation_y((-way.z).atan2(way.x));
    let wide = way.length() / bays.len() as f32;
    for (n, &bay) in bays.iter().enumerate() {
        let at = from.lerp(to, (n as f32 + 0.5) / bays.len() as f32);
        rig.turned(bay, at, turn, Vec3::new(wide / 4.0, tall, 1.0), tint * (0.94 + 0.12 * random(n as u32 + from.x as u32 * 7)));
    }
}

/// 불을 켠 촛불 한 무더기.
fn candles(out: &mut Vec<Instance>, at: Vec3, size: f32, lamp: Vec3) {
    out.push(instance(Candles, at, Quat::from_rotation_y(at.x * 3.0 + at.z), Vec3::splat(size), Vec3::ONE.extend(1.0), PLAIN));
    fx::sprite(out, at + Vec3::Y * 0.5 * size, 0.85 * size, (lamp, 0.7), (0, 0.0, 0.0));
}

/// 모리의 상점. 안뜰 밑의 술 창고가 ㄱ자로 꺾이고, 꺾인 너머의 바닥에 주사위 판이 꺼져 있다. 자리는 규칙의 `cellar`와 같다.
fn cellar(out: &mut Vec<Instance>) {
    let lamp = hex(gothic::style(Place::Shop).lamp);
    let v = Vec3::new;
    let (east, west) = (Quat::from_rotation_y(FRAC_PI_2), Quat::from_rotation_y(-FRAC_PI_2));
    let mut rig = Rig { material: PLAIN, ..Rig::new(out, Vec3::ZERO, Quat::IDENTITY) };
    rig.turned(CellarFloor, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    rig.turned(DicePit, PIT - Vec3::Y * 0.02, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    let tint = v(1.12, 1.0, 0.88);
    walls(&mut rig, v(0.0, 0.0, 7.6), v(0.0, 0.0, -2.6), 1.0, tint, &[CellarWall, CellarWall, CellarNiche]);
    walls(&mut rig, v(0.0, 0.0, -2.6), v(9.0, 0.0, -2.6), 1.0, tint, &[CellarWall, CellarWall, CellarNiche]);
    walls(&mut rig, v(9.0, 0.0, -2.6), v(9.0, 0.0, -8.0), 1.0, tint, &[CellarWall, CellarWall]);
    walls(&mut rig, v(9.0, 0.0, -8.0), v(16.5, 0.0, -8.0), 1.0, tint, &[CellarNiche, CellarNiche]);
    walls(&mut rig, v(16.5, 0.0, -8.0), v(20.0, 0.0, -4.5), 1.0, tint, &[CellarWall]);
    walls(&mut rig, v(20.0, 0.0, -4.5), v(20.0, 0.0, 7.6), 1.0, tint, &[CellarNiche, CellarWall, CellarWall]);
    // 꺾이는 모서리의 굵은 기둥과, 벽이 만나는 구석의 가는 기둥
    rig.turned(CellarPier, v(9.0, 0.0, -2.6), Quat::IDENTITY, v(1.0, 1.6, 1.0), Vec3::ONE);
    rig.turned(Rug, v(5.6, 0.0, 2.3), Quat::from_rotation_y(0.06), v(2.6, 1.0, 1.7), hex(0x6a5c58));
    for (at, tall) in [(v(9.1, 0.0, -7.9), 1.15), (v(12.75, 0.0, -8.0), 1.15), (v(16.5, 0.0, -7.9), 1.15), (v(19.9, 0.0, -4.5), 1.15), (v(0.1, 0.0, -2.5), 1.15)] {
        rig.turned(CellarPier, at, Quat::from_rotation_y(at.x), v(0.45, tall, 0.45), Vec3::splat(0.95));
    }
    // 큰 술통과 짐
    for (x, turn) in [(10.75, 0.03), (14.65, -0.04)] {
        rig.turned(Tun, v(x, 0.0, -8.15), Quat::from_rotation_y(turn), Vec3::splat(1.05), Vec3::ONE);
    }
    for (shape, at, turn, size) in [
        (Bookcase, v(6.75, 0.0, -2.45), Quat::IDENTITY, 0.9),
        (Shelf, v(12.75, 3.9, -7.5), Quat::IDENTITY, 0.8),
        (Barrels, v(18.95, 0.0, 0.2), west, 0.95),
        (CrateStack, v(19.7, 0.0, 2.6), west, 0.95),
        (Sacks, v(0.85, 0.0, 3.4), east, 1.0),
        (Barrels, v(1.0, 0.0, 1.2), east, 0.85),
        (HighChair, v(0.75, 0.0, -1.2), Quat::from_rotation_y(0.9), 1.0),
        (ClayPots, v(18.6, 0.0, -4.9), Quat::from_rotation_y(-0.8), 0.9),
        (Sacks, v(16.6, 0.0, -7.0), Quat::from_rotation_y(-0.4), 0.8),
    ] {
        rig.turned(shape, at, turn, Vec3::splat(size), Vec3::splat(0.85));
    }
    // 지갑 깃발을 드리운 쇠막대
    rig.turned(Cylinder, v(18.0, 6.35, -6.05), Quat::from_rotation_y(-FRAC_PI_4) * Quat::from_rotation_z(FRAC_PI_2), v(0.07, 2.9, 0.07), hex(0x14161a));
    // 판 위의 등. 주사위에 내리는 불빛이 방에서 가장 밝다.
    let hook = PIT + v(0.0, 6.6, -0.8);
    rig.turned(Chandelier, hook, Quat::from_rotation_y(0.4), Vec3::splat(0.8), Vec3::ONE);
    gothic::flames(rig.out, Flames, hook, Quat::from_rotation_y(0.4), Vec3::splat(0.8), lamp);
    let fire = v(19.0, 0.0, -1.6);
    rig.turned(Brazier, fire, Quat::IDENTITY, Vec3::splat(0.9), Vec3::ONE);
    fx::sprite(rig.out, fire + Vec3::Y * 1.2, 1.5, (lamp, 0.7), (0, 0.0, 0.0));
    for at in [v(8.55, 0.0, 0.35), v(1.0, 0.0, -0.1), v(12.1, 0.0, -6.7)] {
        gothic::candelabrum(rig.out, at, Quat::from_rotation_y(at.x), lamp);
    }
    for at in [v(9.75, 0.42, -2.0), v(16.95, 0.0, -6.3), v(6.1, 0.0, -2.0)] {
        candles(rig.out, at, 0.9, lamp);
    }
    for (at, turn) in [(v(9.0, 3.4, -5.4), east), (v(20.0, 3.4, 1.4), west), (v(0.0, 3.4, 2.0), east), (v(18.25, 3.1, -6.25), Quat::from_rotation_y(-FRAC_PI_4))] {
        gothic::lamp(rig.out, at, turn, 0.0, gothic::style(Place::Shop).lamp);
    }
}

/// 한결의 홀. 홍예가 문 쪽으로 갈수록 낮고 좁아져 접은 풀무 속에 선 것 같다. 자리는 규칙의 `narrows`와 같다.
fn bellows(out: &mut Vec<Instance>) {
    let lamp = hex(gothic::style(Place::Shop).lamp);
    let v = Vec3::new;
    let mut rig = Rig { material: PLAIN, ..Rig::new(out, Vec3::ZERO, Quat::IDENTITY) };
    rig.turned(ClockFloor, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    // 북쪽 끝에서 `z`까지 왔을 때의 벽의 자리와 키
    let wide = |far: f32| NARROW + FLARE * far;
    let tall = |far: f32| 1.02 + 0.018 * far;
    for n in 0..10 {
        let far = n as f32 * 1.25;
        rig.turned(ShopWeb, v(AXIS, 0.0, NORTH + far + 0.625), Quat::IDENTITY, v((wide(far + 1.25) + 0.1) / 5.3, tall(far) + 0.04, 1.0), Vec3::splat(0.95 + 0.1 * random(n)));
    }
    for n in 0..6 {
        let far = n as f32 * 2.5;
        rig.turned(ShopRib, v(AXIS, 0.0, NORTH + far), Quat::IDENTITY, v((wide(far) + 0.35) / 5.0, tall(far), 1.0), Vec3::ONE);
    }
    walls(&mut rig, v(AXIS - 6.0, 0.0, NORTH - 0.2), v(AXIS + 6.0, 0.0, NORTH - 0.2), 1.15, v(0.80, 0.90, 1.08), &[CellarWall; 3]);
    // 문 위에 걸린 값의 문자판과 태엽 기둥
    rig.turned(PriceDial, DIAL, Quat::IDENTITY, Vec3::splat(works::BIG), Vec3::splat(1.15));
    rig.turned(KeyRing, KEYS + Vec3::Y * 0.01, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    rig.turned(KeyPost, KEYS, Quat::IDENTITY, Vec3::ONE, Vec3::splat(1.1));
    let side = |west: bool, z: f32, off: f32| v(AXIS + if west { -1.0 } else { 1.0 } * (wide(z - NORTH) - off), 0.0, z);
    let lean = |west: bool| Quat::from_rotation_y(if west { FRAC_PI_2 - 0.38 } else { 0.38 - FRAC_PI_2 });
    for (shape, west, z, off, size) in [
        (ClockCase, true, -4.2, 0.55, 0.95),
        (PartsShelf, true, -1.9, 0.35, 1.0),
        (PartsShelf, false, -1.0, 0.35, 0.95),
        (WorkBench, false, 1.35, 0.55, 0.95),
        (HighChair, true, 4.0, 0.7, 1.0),
        (CrateStack, false, 4.3, 0.45, 0.85),
    ] {
        rig.turned(shape, side(west, z, off), lean(west), Vec3::splat(size), Vec3::splat(0.95));
    }
    // 벽에 걸린 멎은 톱니바퀴들
    for (west, z, y, size) in [(true, -0.4, 4.2, 0.9), (true, -1.5, 5.0, 0.55), (false, 2.0, 4.6, 1.0), (false, 0.9, 5.6, 0.5), (true, 2.6, 5.0, 0.8)] {
        rig.turned(Gear, side(west, z, 0.12).with_y(y), lean(west) * Quat::from_rotation_z(z * 3.0), Vec3::splat(size), hex(0x8a6c3c));
    }
    for at in [v(6.6, 9.2, -3.4), v(13.6, 9.2, -2.4)] {
        rig.turned(HangingChains, at, Quat::from_rotation_y(at.x), Vec3::splat(0.9), Vec3::splat(0.7));
    }
    // 지갑 깃발을 드리운 쇠막대
    rig.turned(Cylinder, v(14.6, 6.62, -3.8), Quat::from_rotation_y(-0.55) * Quat::from_rotation_z(FRAC_PI_2), v(0.06, 2.4, 0.06), hex(0x14161a));
    for hook in [v(10.0, 11.6, 1.6)] {
        rig.turned(Chandelier, hook, Quat::IDENTITY, Vec3::splat(0.9), Vec3::ONE);
        gothic::flames(rig.out, Flames, hook, Quat::IDENTITY, Vec3::splat(0.9), lamp);
    }
    for (west, z, off) in [(true, -5.6, 0.6), (false, -5.6, 0.6), (true, 1.4, 0.7), (false, 3.6, 0.9), (false, -2.2, 0.7)] {
        gothic::candelabrum(rig.out, side(west, z, off), lean(west), lamp);
    }
    for (west, z) in [(true, -3.0), (false, 0.2), (true, 3.0)] {
        gothic::lamp(rig.out, side(west, z, 0.0) + Vec3::Y * 3.6, lean(west), 0.0, gothic::style(Place::Shop).lamp);
    }
    candles(rig.out, v(8.9, 0.0, -0.95), 0.8, lamp);
}

/// 각 `angle`, 가운데에서 `far`, 높이 `y`의 자리와 거기서 방의 가운데를 보는 쪽.
fn arc(angle: f32, far: f32, y: f32) -> (Vec3, Quat) {
    (around(angle, far) + Vec3::Y * y, Quat::from_rotation_y(angle - FRAC_PI_2))
}

/// 서리의 가게. 얼어붙은 검은 못을 반 바퀴 두른 무너진 온실이고, 벽마다 천을 덮은 거울이 기댔다. 자리는 규칙의 `ring`과 같다.
fn conservatory(out: &mut Vec<Instance>) {
    let lamp = hex(flame(Place::Crystal));
    let v = Vec3::new;
    let mut rig = Rig { material: PLAIN, ..Rig::new(out, Vec3::ZERO, Quat::IDENTITY) };
    rig.turned(RingFloor, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    for n in -1..=9 {
        let (at, turn) = arc((n as f32 * 20.0 + 10.0).to_radians(), 11.45, 0.0);
        rig.turned(FrostBay, at, turn, Vec3::ONE, v(0.86, 0.97, 1.12));
        // 달이 북동쪽에 있어 그쪽 유리가 더 밝다.
        let light = 0.30 + 0.34 * (0.5 + 0.5 * ((n as f32 * 20.0 + 10.0 - 62.0).to_radians()).cos());
        rig.material = GLOW;
        rig.turned(FrostPane, at, turn, Vec3::ONE, v(0.80, 0.96, 1.10) * light);
        rig.material = PLAIN;
        let (at, turn) = arc((n as f32 * 20.0).to_radians(), 11.3, 0.0);
        rig.turned(FrostRib, at, turn, Vec3::ONE, Vec3::ONE);
    }
    // 문을 품은 돌 현관
    let (west, east, front) = (4.7, 9.1, -4.6);
    for (from, to) in [(v(west, 0.0, -7.2), v(west, 0.0, front)), (v(west, 0.0, front), v(east, 0.0, front)), (v(east, 0.0, front), v(east, 0.0, -7.2))] {
        walls(&mut rig, from, to, 0.58, v(0.78, 0.90, 1.06), &[CellarWall]);
    }
    rig.material = STONE;
    for (y, grow, tall) in [(5.75, 0.24, 0.26), (6.05, 0.05, 0.36)] {
        rig.turned(Box, v((west + east) / 2.0, y, -5.9), Quat::IDENTITY, v(east - west + grow * 2.0, tall, 2.6 + grow * 2.0), v(0.17, 0.20, 0.24));
    }
    rig.material = PLAIN;
    for (x, z, size, turn) in [(4.9, -4.8, 1.0, 0.0), (8.7, -4.8, 0.8, 1.3), (6.2, -5.4, 0.7, 2.4)] {
        rig.turned(CrystalCluster, v(x, 6.2, z), Quat::from_rotation_y(turn), Vec3::splat(size), Vec3::ONE);
    }
    // 단 위에 기대어 둔, 천을 덮은 거울들
    for (angle, far, lean, size) in [(2.30, 10.7, 0.15, 1.0), (2.56, 10.85, -0.10, 1.22), (2.80, 10.7, 0.12, 0.92), (3.02, 10.8, -0.2, 1.12), (1.80, 10.9, 0.1, 0.9), (1.66, 10.75, -0.12, 1.15), (0.10, 10.8, 0.14, 1.1), (-0.12, 10.8, -0.1, 0.95)] {
        let (at, turn) = arc(angle, far, 0.33);
        rig.turned(Shroud, at, turn * Quat::from_rotation_y(lean), v(size, size * (1.0 + 0.12 * lean.signum()), 1.0), Vec3::splat(0.85 + 0.6 * lean));
    }
    for (angle, far, y, size, turn) in [(2.05, 10.4, 0.33, 0.9, 0.4), (2.68, 10.25, 0.33, 0.6, 1.0), (2.93, 10.3, 0.33, 0.7, 2.0), (0.22, 10.3, 0.33, 0.9, 2.6), (3.06, 4.95, 0.0, 0.5, 0.2), (0.12, 4.95, 0.0, 0.55, 1.6)] {
        rig.turned(CrystalCluster, around(angle, far) + Vec3::Y * y, Quat::from_rotation_y(turn), Vec3::splat(size), Vec3::ONE);
    }
    let (at, turn) = arc(2.18, 10.7, 0.33);
    rig.turned(HighChair, at, turn, Vec3::ONE, v(0.8, 0.9, 1.05));
    for (angle, far) in [(1.95, 10.35), (2.43, 10.25), (2.90, 10.35), (1.73, 10.3), (0.19, 10.5)] {
        let (at, turn) = arc(angle, far, 0.33);
        gothic::candelabrum(rig.out, at, turn, lamp);
    }
    // 못가에 놓은 촛불이 검은 얼음에 비친다.
    for angle in [2.75f32, 1.95, 0.32] {
        candles(rig.out, around(angle, 4.62) + Vec3::Y * 0.03, 0.75, lamp);
    }
    for (x, z, y) in [(11.6, -2.9, 5.6), (15.6, 1.2, 6.0), (3.4, 0.6, 6.0)] {
        rig.turned(ChainLamp, v(x, y, z), Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
        fx::sprite(rig.out, v(x, y - 1.2, z), 0.9, (lamp, 0.6), (0, 0.0, 0.0));
    }
}

/// 그믐의 가게. 북쪽으로 갈수록 좁고 높아지는 뱃머리 꼴 예배당이고, 벽은 갚지 못한 서약서로 덮였다. 자리는 규칙의 `prow`와 같다.
fn chapel(out: &mut Vec<Instance>) {
    let lamp = hex(flame(Place::Heart));
    let v = Vec3::new;
    let mut rig = Rig { material: PLAIN, ..Rig::new(out, Vec3::ZERO, Quat::IDENTITY) };
    rig.turned(ProwFloor, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    // 낮은 턱도 걷는 발을 세우므로 바닥에 묻고 윗면만 내놓는다.
    rig.turned(PactDais, ALTAR + v(0.0, 0.035, -0.6), Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    rig.turned(PactAltar, ALTAR, Quat::IDENTITY, Vec3::ONE, Vec3::splat(1.25));
    let tint = Vec3::splat(1.15);
    let [west, east] = WINGS;
    let far = PROW.lerp(east, 1.42);
    walls(&mut rig, west, PROW, 1.0, tint, &[VowWall, VowNiche, VowWall]);
    walls(&mut rig, PROW, far, 1.0, tint, &[VowWall, VowNiche, VowWall, VowNiche, VowWall]);
    walls(&mut rig, v(0.4, 0.0, 8.0), v(0.4, 0.0, 0.4), 1.0, tint, &[VowNiche, VowWall]);
    walls(&mut rig, v(0.4, 0.0, 0.4), v(5.5, 0.0, 0.4), 1.0, tint, &[VowWall]);
    // 문간이 방으로 열리는 모서리의 기둥
    rig.turned(CellarPier, v(5.35, 0.0, 0.65), Quat::IDENTITY, v(0.62, 1.55, 0.62), v(0.55, 0.50, 0.62));
    // 꼭짓점으로 갈수록 좁고 높은 홍예
    for (z, tall) in [(-5.4, 1.5), (-3.0, 1.38), (-0.5, 1.26)] {
        let side = |end: Vec3| PROW.x + (end.x - PROW.x) * (z - PROW.z) / (end.z - PROW.z);
        let (low, high) = (side(west), side(east));
        rig.turned(ShopRib, v((low + high) / 2.0, 0.0, z), Quat::IDENTITY, v((high - low + 0.7) / 10.0, tall, 0.9), v(0.52, 0.46, 0.58));
    }
    // 동쪽 벽을 따라 둔 것은 벽과 같은 쪽을 본다.
    let slope = (east - PROW).normalize();
    let along = |t: f32, off: f32, y: f32| PROW + slope * t + v(-slope.z, 0.0, slope.x) * off + Vec3::Y * y;
    let lean = Quat::from_rotation_y((-slope.z).atan2(slope.x));
    for (shape, t, off, size, turn) in [(Bookcase, 14.9, 0.35, 0.95, 0.0), (BookStacks, 10.4, 0.7, 1.0, 0.4), (Relics, 5.5, 0.6, 0.9, 0.0), (BookStacks, 11.9, 0.7, 0.8, 1.4)] {
        rig.turned(shape, along(t, off, 0.0), lean * Quat::from_rotation_y(turn), Vec3::splat(size), Vec3::splat(0.75));
    }
    for (shape, at, turn, size) in [(HighChair, v(1.25, 0.0, 1.35), 0.7, 1.0), (BookStacks, v(6.3, 0.0, 0.95), 0.9, 0.8), (CrateStack, v(1.1, 0.0, 4.6), FRAC_PI_2, 0.8)] {
        rig.turned(shape, at, Quat::from_rotation_y(turn), Vec3::splat(size), Vec3::splat(0.75));
    }
    for (at, size) in [(v(8.3, 9.6, -2.2), 0.9), (v(12.4, 9.8, -2.0), 1.0), (v(15.2, 9.6, 0.6), 0.9), (v(6.6, 9.2, 0.6), 0.8)] {
        rig.turned(HangingChains, at, Quat::from_rotation_y(at.x), Vec3::splat(size), Vec3::splat(0.6));
    }
    // 불은 제단으로 모인다.
    for at in [v(8.75, 0.0, -4.0), v(11.75, 0.0, -4.2), v(5.95, 0.0, 1.75), along(9.3, 0.6, 0.0), along(13.2, 0.7, 0.0)] {
        gothic::candelabrum(rig.out, at, Quat::from_rotation_y(at.x), lamp);
    }
    for (at, size) in [(v(7.95, 0.04, -2.3), 0.9), (v(12.05, 0.04, -2.3), 0.9), (v(8.0, 0.04, 1.75), 0.7), (v(12.0, 0.04, 1.75), 0.7), (v(9.3, 0.0, -5.0), 0.8), (v(5.0, 0.0, 0.95), 0.8)] {
        candles(rig.out, at, size, lamp);
    }
    for (at, turn) in [(v(0.4, 3.3, 2.6), Quat::from_rotation_y(FRAC_PI_2)), (along(11.4, 0.0, 3.4), lean)] {
        gothic::lamp(rig.out, at, turn, 0.0, flame(Place::Heart));
    }
}

/// 마루의 보관소. 북쪽이 반원으로 부푼 방에 문장 다섯이 걸렸고, 찾아가지 않은 외투가 천장의 어둠까지 매달렸다. 자리는 규칙의 `robery`와 같다.
fn cloakroom(out: &mut Vec<Instance>) {
    let lamp = hex(flame(Place::Throne));
    let v = Vec3::new;
    let mut rig = Rig { material: PLAIN, ..Rig::new(out, Vec3::ZERO, Quat::IDENTITY) };
    rig.turned(RobeFloor, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    let ends = corners();
    let west = v(0.4, 0.0, ends[0].z);
    let tint = v(1.22, 1.12, 1.02);
    // 못마다 걸린 외투. 빛바랜 빛깔이 저마다 다르고, 빈 못도 있다.
    let cloth = |n: u32| [v(0.50, 0.44, 0.38), v(0.34, 0.38, 0.44), v(0.46, 0.34, 0.32), v(0.40, 0.42, 0.34), v(0.38, 0.33, 0.42)][(random(n) * 4.99) as usize] * (0.7 + 0.5 * random(n + 50));
    for (from, to, bays) in [(west.with_z(7.6), west, 2), (west, ends[0], 1), (ends[5], EAST, 1), (EAST, EAST.with_z(7.6), 2)] {
        walls(&mut rig, from, to, 1.0, tint, &[RobeWall, RobeWall][..bays]);
        let way = (to - from).normalize();
        let turn = Quat::from_rotation_y((-way.z).atan2(way.x));
        let long = from.distance(to);
        let count = (long / 0.62) as u32;
        for n in 0..count {
            let luck = 12_400 + n + (from.x * 13.0 + from.z * 7.0) as i32 as u32 % 97 * 40;
            let at = from + way * ((n as f32 + 0.5) / count as f32 * long) + turn * Vec3::Z * 0.44;
            // 문이 열리는 자리와, 값표를 가리는 상 옆은 비운다.
            if random(luck) < 0.30 || (at - v(2.5, 0.0, -1.0)).length() < 1.7 || row(Place::Throne).goods.iter().any(|g| (at.x - g.x).abs() < 2.4 && (-1.5..2.2).contains(&(at.z - g.z))) {
                continue;
            }
            let lean = Quat::from_rotation_y((random(luck + 9) - 0.5) * 1.1);
            rig.turned(LostCoat, at + Vec3::Y * 3.22, turn * lean, v(0.95, 0.95 + 0.25 * random(luck + 5), 0.95), cloth(luck + 3));
        }
    }
    rig.turned(Rug, v(11.2, 0.0, 3.1), Quat::from_rotation_y(-0.05), v(3.6, 1.0, 1.5), hex(0x7a4a48));
    for n in 0..5 {
        walls(&mut rig, ends[n], ends[n + 1], 1.0, tint * 1.05, &[ApseBay]);
        let (shape, _) = works::CRESTS[n];
        rig.turned(shape, apse(PEGS[n], NICHE - 0.10).with_y(4.42), Quat::from_rotation_y((PEGS[n] - FRAC_PI_2) * 0.72), Vec3::splat(1.12), Vec3::splat(1.35));
    }
    for at in ends {
        let way = APSE - at;
        rig.turned(ApseRib, at, Quat::from_rotation_y(way.x.atan2(way.z)), v(1.0, 1.0, way.length() / 6.6), tint);
    }
    // 갈빗대가 모이는 이맛돌
    rig.turned(CellarPier, APSE + Vec3::Y * 10.6, Quat::from_rotation_x(PI), v(0.55, 0.16, 0.55), tint);
    // 천장에 걷어 올린 외투들. 멀수록 어둠에 잠긴다. 문장을 보는 눈길은 가리지 않는 높이다.
    for n in 0..46u32 {
        let [a, b, c] = [12_900, 13_000, 13_100].map(|s| random(s + n));
        let z = -5.6 + 7.4 * b;
        let x = if z < -1.0 { APSE.x + (a - 0.5) * 2.0 * (5.8 * 5.8 - (z - APSE.z).powi(2)).max(1.0).sqrt() } else { 1.2 + 17.6 * a };
        let at = v(x, 7.6 + 0.16 * (z + 5.6) + 2.2 * c, z);
        rig.turned(CordChain, at + Vec3::Y * 0.04, Quat::IDENTITY, v(0.8, 4.0, 0.8), Vec3::splat(0.5));
        rig.turned(LostCoat, at, Quat::from_rotation_y((c - 0.5) * 2.2), Vec3::splat(0.95 + 0.2 * a), cloth(n + 13_300) * (1.15 - 0.45 * c));
    }
    for (shape, at, turn, size) in [
        (HighChair, v(0.95, 0.0, 1.35), 1.2, 1.0),
        (CrateStack, v(19.3, 0.0, -0.6), -1.2, 0.72),
    ] {
        rig.turned(shape, at, Quat::from_rotation_y(turn), Vec3::splat(size), Vec3::splat(0.85));
    }
    // 두고 간 여행 가방
    for (at, turn, size) in [(v(12.6, 0.63, -6.35), 0.1, 0.62), (v(0.95, 0.42, 5.4), 1.4, 0.8)] {
        rig.turned(TrunkStand, at, Quat::from_rotation_y(turn), Vec3::splat(size), v(0.8, 0.78, 0.75));
    }
    for at in [apse(2.53, 5.95), apse(1.48, 5.95), apse(0.96, 5.95), v(4.15, 0.0, -0.75), v(19.4, 0.0, 2.2)] {
        gothic::candelabrum(rig.out, at, Quat::from_rotation_y(at.x), lamp);
    }
    for (at, size) in [(apse(2.0, 5.9), 0.9), (v(8.0, DAIS, -0.2), 0.7), (v(17.2, DAIS, -2.6), 0.8), (v(6.55, 0.0, 0.75), 0.8)] {
        candles(rig.out, at, size, lamp);
    }
    for (from, to, part) in [(west.with_z(6.0), west, 0.45), (EAST, EAST.with_z(6.0), 0.35)] {
        let way = (to - from).normalize();
        gothic::lamp(rig.out, from.lerp(to, part) + Vec3::Y * 4.3, Quat::from_rotation_y((-way.z).atan2(way.x)), 0.0, flame(Place::Throne));
    }
    // 문과 마루를 비추는 등
    rig.turned(ChainLamp, v(4.6, 6.0, 1.3), Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    fx::sprite(rig.out, v(4.6, 4.8, 1.3), 0.9, (lamp, 0.6), (0, 0.0, 0.0));
}

/// 부는 바람과, 얼마나 세게 부는지(0~1). 일고 잦아드는 동안 부드럽게 바뀐다.
fn blowing(floor: &Floor) -> (Option<Gale>, f32) {
    let Some(trick) = floor.trick else { return (None, 0.0) };
    (trick.gale, (trick.left as f32 / 40.0).min(1.0))
}

/// 달래의 지팡이에 꽂은 바람개비. 지금 부는 바람을 따라 돈다.
fn pinwheel(out: &mut Vec<Instance>, floor: &Floor, at: Vec3, turn: Quat, tall: f32, time: f32) {
    let speed = match blowing(floor).0 {
        None => 0.7,
        Some(Gale::Hush) => 0.0,
        Some(Gale::Lift) => 3.0,
        Some(_) => 11.0,
    };
    let mut rig = Rig::new(out, at, turn);
    rig.turned(Pinwheel, Vec3::ZERO, Quat::from_rotation_y(PI) * Quat::from_rotation_z(time * speed), Vec3::splat(0.34 * tall), hex(0x8e8068) * 0.8);
}

/// 가게마다 매 프레임 움직이는 것.
pub fn scene(out: &mut Vec<Instance>, floor: &Floor, time: f32) {
    if floor.keep == Place::Garden {
        gales(out, floor, time);
    }
}

/// 단지와, 방 안을 떠도는 꽃잎과 먼지. 부는 바람마다 다르게 난다.
fn gales(out: &mut Vec<Instance>, floor: &Floor, time: f32) {
    let (gale, power) = blowing(floor);
    let glow = hex(0xbff4ff);
    for (n, (own, at)) in GALES.into_iter().enumerate() {
        let mut rig = Rig::new(out, at + Vec3::Y * 0.26, Quat::from_rotation_y(n as f32 * 1.7));
        if gale != Some(own) {
            // 봉한 단지는 속의 바람 때문에 가끔 떤다.
            let shiver = (time * 31.0 + n as f32).sin() * ((time * 0.7 + n as f32 * 1.9).sin() - 0.8).max(0.0) * 0.12;
            jar(&mut rig, Vec3::ZERO, Quat::from_rotation_z(shiver), 0.92, n as u32);
            continue;
        }
        rig.turned(WindJar, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(0.92), Vec3::ONE);
        // 벗겨 낸 천은 발치에 떨어져 있다.
        rig.turned(JarCap, Vec3::new(0.62, 0.28, 0.35), Quat::from_rotation_x(2.6), Vec3::splat(0.92), hex([0xc8b690, 0x8e9a7c, 0xa88468, 0x8a94a4][n]));
        fx::sprite(out, at + Vec3::Y * 1.15, 1.4 * power, (glow, 0.55), (0, 0.0, 0.0));
    }
    let Some(gale) = gale else {
        drift(out, 14, |a, b, c| (WELL + Quat::from_rotation_y(a * TAU + time * 0.05) * Vec3::X * (1.5 + 4.5 * b) + Vec3::Y * (5.5 - (time * 0.25 + c * 5.5) % 5.5), time * 0.8 + c * TAU, 1.0));
        return;
    };
    match gale {
        // 기둥과 꽃잎은 `winds`를 그리는 곳에서 그린다. 여기서는 방 안의 것이 우물로 빨려들어 솟는다.
        Gale::Lift => drift(out, 60, |a, b, c| {
            let t = (time * (0.45 + 0.3 * b) + c).fract();
            let far = if t < 0.45 { 5.5 - (5.5 - 1.2) * (t / 0.45) } else { 1.2 + (t - 0.45) * 2.2 };
            let high = if t < 0.45 { 0.25 + 0.6 * t } else { 0.6 + (t - 0.45) * 13.0 };
            (WELL + Quat::from_rotation_y(a * TAU + t * 2.6) * Vec3::X * far + Vec3::Y * high, time * 6.0 + b * TAU, power)
        }),
        Gale::Push => {
            let across = DRIFT_WAY.cross(Vec3::Y);
            let along = Quat::from_rotation_arc(Vec3::Y, DRIFT_WAY);
            for (side, y, wide) in [(-2.6, 1.5, 1.5), (2.4, 1.9, 1.9)] {
                fx::swirl(out, WELL + across * side + Vec3::Y * y, along, wide, 11.0, 0.5 * power);
            }
            drift(out, 80, |a, b, c| {
                let t = (time * (1.1 + 0.6 * b) + c).fract();
                let high = 0.3 + 4.2 * b * b + 0.25 * (t * 9.0 + a * TAU).sin();
                (WELL + DRIFT_WAY * (t * 13.0 - 6.5) + across * (a - 0.5) * 10.0 + Vec3::Y * high, time * 14.0 + a * TAU, power)
            });
            streaks(out, power, |a, b| {
                let t = (time * 1.3 + a * 7.0).fract();
                (WELL + DRIFT_WAY * (t * 12.0 - 6.0) + across * (a - 0.5) * 9.0 + Vec3::Y * (0.5 + 3.4 * b), DRIFT_WAY, (t * PI).sin())
            });
        }
        Gale::Whirl => {
            let ring = |a: f32, b: f32, fast: f32| {
                let turn = Quat::from_rotation_y(-(time * fast / (0.5 + b * 0.5) + a * TAU));
                (WELL + turn * Vec3::X * (1.7 + 3.9 * b), turn * Vec3::NEG_Z)
            };
            for (wide, tall, y) in [(2.6, 3.4, 1.9), (4.8, 1.6, 1.0)] {
                fx::swirl(out, WELL + Vec3::Y * y, Quat::IDENTITY, wide, tall, 0.5 * power);
            }
            drift(out, 90, |a, b, c| (ring(a, b, 2.4).0 + Vec3::Y * (0.3 + 4.4 * c * (1.0 - 0.6 * b)), time * 12.0 + c * TAU, power));
            streaks(out, power, |a, b| {
                let (at, way) = ring(a, b, 2.4);
                (at + Vec3::Y * (0.5 + 3.2 * (a * 5.0).fract()), way, 0.9)
            });
        }
        // 꽃잎이 허공에 멎는다. 시간을 쓰지 않는다.
        Gale::Hush => {
            drift(out, 80, |a, b, c| (WELL + Quat::from_rotation_y(a * TAU) * Vec3::X * (0.6 + 5.2 * b.sqrt()) + Vec3::Y * (0.5 + 4.6 * c), c * 20.0, power));
            // 허공에 멎은 먼지가 달빛을 받아 빛난다.
            for n in 0..40 {
                let [a, b, c] = [8100, 8300, 8500].map(|s| random(s + n));
                let at = WELL + Quat::from_rotation_y(a * TAU) * Vec3::X * 5.4 * b.sqrt() + Vec3::Y * (0.4 + 4.0 * c);
                fx::sprite(out, at, 0.22 + 0.14 * a, (hex(0xc4d4f0), 0.8 * power), (0, 0.0, 0.0));
            }
            let rest = floor.trick.map_or(0, |t| t.left) as f32 / BLOW as f32;
            for n in 0..3 {
                let wide = 3.0 + n as f32 * 3.4 + rest * 0.6;
                fx::floor(out, WELL + Vec3::Y * 0.1, wide, (hex(0x9fb4d8), 0.22 * power), (3, 0.0));
            }
        }
    }
}

/// 마른 꽃잎과 잎사귀 `count`장. `place`는 고른 수 셋으로 자리와 도는 각과 크기를 정한다.
fn drift(out: &mut Vec<Instance>, count: u32, place: impl Fn(f32, f32, f32) -> (Vec3, f32, f32)) {
    for n in 0..count {
        let [a, b, c] = [7100, 7300, 7500].map(|s| random(s + n));
        let (at, spin, size) = place(a, b, c);
        let turn = Quat::from_rotation_y(a * TAU) * Quat::from_rotation_x(spin) * Quat::from_rotation_z(spin * 0.6);
        let (shape, wide, color) = if n % 3 == 0 { (WindLeaf, 0.5, 0xb0985c) } else { (Petal, 0.2, [0xcdb4dc, 0xf0e6d0, 0xb09abf][n as usize % 3]) };
        Rig::new(out, at, turn).lucent(shape, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(wide * size * (0.7 + 0.6 * b)), hex(color));
    }
}

/// 공기를 가르는 가는 빛줄기.
fn streaks(out: &mut Vec<Instance>, power: f32, place: impl Fn(f32, f32) -> (Vec3, Vec3, f32)) {
    for n in 0..26 {
        let (at, way, shown) = place(random(7700 + n), random(7800 + n));
        let turn = Quat::from_rotation_arc(Vec3::Z, way.normalize());
        let size = Vec3::new(0.018, 0.018, 1.7 * shown.max(0.01));
        Rig { material: GLOW, ..Rig::new(out, at, turn) }.turned(Box, Vec3::ZERO, Quat::IDENTITY, size, hex(0xcfeef4) * 0.5 * power * shown);
    }
}
