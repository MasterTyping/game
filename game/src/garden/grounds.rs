//! 정원의 땅: 마른 분수와 과수원, 폐허의 엉겅퀴, 풍차. 벽과 기둥은 `dressing`이 뼈대를 보고 두른다.

use std::f32::consts::{FRAC_PI_2, TAU};

use glam::{Quat, Vec3};
use sim::World;
use sim::level::{Switch, SwitchKind};
use sim::garden::grounds::{ARCH, BASIN, GARTH, MILL, PROPS, RAILED, TREES, WALLS, WAYS, sides};

use crate::dressing::gothic;
use crate::fx;
use crate::models::{Rig, hex, instance, lucent, random};
use crate::render::{Instance, PLAIN, TERRAIN};
use crate::shapes::Shape::{self, *};
use crate::shops::works::chest;
use crate::theatre::stone;

/// 풍차와 성문 앞에 켜 둔 촛대의 자리.
const CANDLES: [[f32; 2]; 14] = [[133.0, 26.0], [133.0, 34.5], [149.0, 24.5], [149.0, 34.0], [137.0, 22.5], [145.0, 41.5], [121.0, 47.0], [161.0, 47.0], [130.0, -22.5], [130.0, -31.5], [148.5, -15.5], [148.5, -40.5], [139.0, -36.0], [139.0, -18.0]];

/// 폐허에 솟은 엉겅퀴의 자리.
const THISTLES: [[f32; 2]; 9] = [[62.0, -50.0], [72.0, -36.0], [86.0, -50.0], [97.0, -30.0], [107.0, -50.0], [108.0, -12.0], [84.0, -20.0], [70.0, -9.0], [62.0, -16.0]];

/// 포석을 덮은 풀밭과 흙: 가운데와 남북, 동서의 반지름. 겹쳐서 가장자리가 구불구불하다.
const LAWNS: [([f32; 2], [f32; 2]); 27] = [
    ([15.0, 18.0], [6.0, 5.0]), ([41.0, 18.0], [6.0, 5.0]), ([15.0, 42.0], [6.0, 5.5]), ([41.0, 42.0], [6.0, 5.5]), ([6.0, 30.0], [4.5, 9.0]), ([50.0, 47.0], [5.0, 6.0]),
    ([22.0, -34.0], [4.6, 4.2]), ([35.0, -34.0], [4.6, 4.2]), ([22.0, -20.0], [4.6, 4.2]), ([35.0, -20.0], [4.6, 4.2]),
    ([67.0, 14.0], [8.0, 8.0]), ([78.0, 13.0], [7.0, 7.0]), ([95.0, 13.0], [8.0, 7.0]), ([105.0, 16.0], [7.0, 9.0]), ([68.0, 40.0], [8.0, 7.5]), ([80.0, 43.0], [9.0, 8.0]), ([93.0, 42.0], [9.0, 8.0]), ([104.0, 40.0], [7.5, 9.0]), ([72.0, 50.0], [9.0, 5.5]),
    ([64.0, -46.0], [6.0, 8.0]), ([86.0, -50.0], [9.0, 5.0]), ([105.0, -14.0], [6.5, 9.0]), ([84.0, -20.0], [7.0, 5.0]),
    ([123.0, 48.0], [8.0, 6.5]), ([158.0, 48.0], [8.5, 6.5]), ([127.0, -46.0], [10.0, 7.0]), ([127.0, -8.0], [10.0, 5.5]),
];

pub fn decor(out: &mut Vec<Instance>) {
    let (mid, _, deep) = BASIN;
    stone(out, YardBasin, mid, Quat::IDENTITY, Vec3::ONE);
    stone(out, YardFountain, mid - Vec3::Y * deep, Quat::IDENTITY, Vec3::ONE);
    for (n, ([x, z], [wide, deep])) in LAWNS.into_iter().enumerate() {
        let n = n as u32;
        // 겹친 자리가 서로 다투지 않게 높이를 조금씩 달리한다.
        let y = 0.02 + n as f32 * 0.001;
        out.push(instance(Cylinder, Vec3::new(x, y, z), Quat::IDENTITY, Vec3::new(wide * 2.0, 0.05, deep * 2.0), hex([0x55663a, 0x5f6d40, 0x4d5f38][n as usize % 3]).extend(1.0), TERRAIN));
        for k in 0..13 {
            let (turn, far) = (random(n * 40 + k) * TAU, 0.35 + 0.62 * random(n * 40 + k + 9000).sqrt());
            let spot = Vec3::new(x + turn.cos() * far * wide, y, z + turn.sin() * far * deep);
            let (shape, size) = match k { 0..9 => (GrassTuft, 1.1), 9 | 10 => (Wildflowers, 1.0), 11 => (FernClump, 1.0), _ => (GrassTuft, 1.5) };
            out.push(instance(shape, spot, Quat::from_rotation_y(turn * 5.0), Vec3::splat(size * (0.8 + 0.5 * random(k + n * 7))), Vec3::ONE.extend(1.0), PLAIN));
        }
    }
    stone(out, HoodedStatue, Vec3::new((GARTH[0] + GARTH[1]) / 2.0, 0.0, (GARTH[2] + GARTH[3]) / 2.0), Quat::from_rotation_y(0.0), Vec3::splat(1.7));
    cloister(out);
    for (n, (kind, x, z, turns)) in PROPS.into_iter().enumerate() {
        let (shape, size) = [(HayCart, 1.4), (Barrels, 1.25), (CrateStack, 1.25), (Sacks, 1.2), (StoneLantern, 1.15), (BrokenArch, 2.0), (PlanterBox, 1.2)][kind];
        // 반듯이 줄지어 보이지 않게 조금씩 틀어 놓는다.
        let slant = if kind == 5 { 0.0 } else { random(n as u32 + 700) * 0.3 - 0.15 };
        let turn = Quat::from_rotation_y(turns as f32 * FRAC_PI_2 + slant);
        out.push(instance(shape, Vec3::new(x, 0.0, z), turn, Vec3::splat(size), Vec3::splat(1.3).extend(1.0), PLAIN));
    }
    for [x, z] in CANDLES {
        gothic::candelabrum(out, Vec3::new(x, 0.0, z), Quat::IDENTITY, hex(0xffb060));
    }
    // 홍예마다 안팎에 하나씩 켜 둔 촛대
    for [x, z] in WAYS {
        let (along, across) = if z == WALLS.1 { (Vec3::X, Vec3::Z) } else { (Vec3::Z, Vec3::X) };
        for (side, face) in [(-1.0, -1.0), (1.0, 1.0)] {
            gothic::candelabrum(out, Vec3::new(x, 0.0, z) + along * side * (ARCH[0] + 0.9) + across * face * 1.7, Quat::IDENTITY, hex(0xffb060));
        }
    }
    for (n, [x, z]) in TREES.into_iter().enumerate() {
        let n = n as u32;
        stone(out, OrchardTree, Vec3::new(x, 0.0, z), Quat::from_rotation_y(random(n) * TAU), Vec3::splat(1.05 + random(n + 50) * 0.35));
    }
    for (n, [x, z]) in THISTLES.into_iter().enumerate() {
        out.push(instance([GiantThistleA, GiantThistleB, GiantThistleC][n % 3], Vec3::new(x, 0.0, z), Quat::from_rotation_y(n as f32 * 2.4), Vec3::splat(0.9), Vec3::splat(1.5).extend(1.0), PLAIN));
    }
    let (at, r, high) = MILL;
    stone(out, MillTower, at, Quat::IDENTITY, Vec3::new(r / 0.4, high / 2.0, r / 0.4));
}

/// 안뜰을 두른 회랑. 기둥 사이마다 홍예를 걸고 난간에 초를 올린다.
fn cloister(out: &mut Vec<Instance>) {
    for (n, [a, b]) in sides().into_iter().enumerate() {
        let way = (b - a).normalize();
        let turn = Quat::from_rotation_arc(Vec3::X, Vec3::new(way.x, 0.0, way.y));
        let long = a.distance(b) / 6.0;
        let at = |k: f32| { let p = a.lerp(b, k / 6.0); Vec3::new(p.x, 0.0, p.y) };
        // 모퉁이의 기둥은 앞의 두 변이 세운다.
        for k in if n < 2 { 0..7 } else { 1..6 } {
            stone(out, CloisterPier, at(k as f32), Quat::IDENTITY, Vec3::ONE);
        }
        for k in 0..6 {
            stone(out, CloisterBay, at(k as f32 + 0.5), turn, Vec3::new(long / 5.0, 1.0, 1.0));
        }
        for k in RAILED {
            stone(out, CloisterParapet, at(k as f32 + 0.5), turn, Vec3::new(long / 5.0, 1.0, 1.0));
        }
        for k in [0, 2, 5] {
            gothic::candelabrum(out, at(k as f32 + 0.5) + (Vec3::new(28.5, 0.0, -27.0) - at(3.0)).normalize() * -3.0, turn, hex(0xffb060));
        }
    }
}

/// 바람을 받아 늘 천천히 도는 풍차의 날개.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32) {
    let (at, r, high) = MILL;
    let hub = at + Vec3::new(-r - 1.2, high - 4.0, 0.0);
    let west = Quat::from_rotation_y(-FRAC_PI_2);
    let turn = if world.calm { 0.5 } else { time * 0.25 };
    for n in 0..4 {
        timber(out, MillSail, hub, west * Quat::from_rotation_z(-turn - n as f32 * FRAC_PI_2), Vec3::new(0.62, 0.8, 0.8));
    }
    // 다음에 갈 곳으로 흐르는 빛. 저마다의 발 앞에서 시작한다.
    if world.room() != Some(0) || world.paused() {
        return;
    }
    let glow = hex(0xffd488);
    for p in world.players.iter().flatten().filter(|p| p.active()) {
        for (n, spot) in sim::garden::grounds::trail(world, p.pos, 36).into_iter().enumerate().skip(2) {
            let Some(ground) = world.level.ground_below(spot + Vec3::Y).filter(|g| g.dist < 6.0) else { continue };
            // 밝은 물결이 가는 쪽으로 달린다.
            let wave = (time * 1.4 - n as f32 / 7.0).rem_euclid(1.0);
            let bright = (0.5 + 0.7 * (1.0 - wave).powi(2)) * (1.0 - n as f32 / 40.0);
            let foot = spot + Vec3::Y * (1.0 - ground.dist);
            fx::sprite(out, foot + Vec3::Y * (0.35 + 0.12 * (time * 2.0 + n as f32).sin()), 0.8 + 0.5 * bright, (glow, bright), (0, 0.0, 0.0));
            fx::floor(out, foot + Vec3::Y * 0.06, 1.3, (glow, 0.8 * bright), (0, 0.0));
        }
    }
    let end = sim::garden::grounds::goal(world);
    fx::sprite(out, end + Vec3::Y * (2.6 + 0.2 * (time * 2.0).sin()), 3.0, (glow, 1.0), (0, 0.0, 0.0));
}

/// 볕에 바랜 나무로 짠 것.
pub(super) fn timber(out: &mut Vec<Instance>, shape: Shape, at: Vec3, turn: Quat, size: Vec3) {
    out.push(instance(shape, at, turn, size, Vec3::new(1.9, 1.85, 1.8).extend(1.0), PLAIN));
}

/// 궤와 자물쇠와 노래꽃 씨앗. `open`은 열린 정도(0~1)다.
pub fn find(out: &mut Vec<Instance>, world: &World, s: &Switch, at: Vec3, open: f32, time: f32) {
    let gold = hex(0xffc060);
    match s.kind {
        SwitchKind::Chest { after, .. } => {
            // 남쪽에서 다가오면 정면이 보인다. 지키는 무리가 있으면 사슬이 감겨 있다.
            let sealed = after.is_some_and(|g| !world.level.group_on(g, world.tick));
            let size = 1.45;
            chest(&mut Rig::new(out, at, Quat::IDENTITY), Vec3::ZERO, Quat::IDENTITY, size, 1.9 * open, false, Vec3::splat(1.5));
            if sealed {
                for (x, lean) in [(-0.3, 0.25), (0.3, -0.25)] {
                    lucent(out, HangingChains, at + Vec3::new(x, 1.05, 0.62), Quat::from_rotation_z(lean), Vec3::splat(0.42));
                }
            } else {
                // 열 수 있는 궤는 틈에서 빛이 새고, 연 궤에는 여린 빛만 남는다.
                let glow = if open > 0.0 { 1.0 - 0.8 * open } else { 0.55 + 0.15 * (time * 3.0).sin() };
                fx::sprite(out, at + Vec3::Y * 0.9, 2.6, (gold, glow), (0, 0.0, 0.0));
            }
        }
        SwitchKind::Lock(key) if open < 1.0 => {
            // 문 앞에 뜬 열쇠의 허상. 맞는 열쇠를 들고 오면 환해진다.
            let have = world.level.group_on(key, world.tick);
            let bob = Vec3::Y * (time * 1.6).sin() * 0.08;
            let color = if have { Vec3::splat(1.6) } else { Vec3::new(0.32, 0.36, 0.5) };
            let turn = Quat::from_rotation_y(time * 0.8);
            for shape in [KeyBow, KeyBit] {
                out.push(instance(shape, at + bob + Vec3::Y * 0.2, turn, Vec3::splat(1.0 - open), color.extend(1.0), PLAIN));
            }
            fx::sprite(out, at + bob, 2.4, (if have { gold } else { hex(0x7a8cc8) }, (if have { 0.8 } else { 0.3 }) * (1.0 - open)), (0, 0.0, 0.0));
        }
        SwitchKind::Seed if open < 1.0 => {
            let up = Vec3::Y * ((time * 2.0 + at.x).sin() * 0.1 + open * 1.5);
            out.push(instance(ThistleSeed, at + up, Quat::from_rotation_y(time), Vec3::splat(0.5 * (1.0 - open)), Vec3::new(0.7, 1.4, 2.6).extend(1.0), PLAIN));
            fx::sprite(out, at + up, 2.2, (hex(0x66b8ff), 0.9 * (1.0 - open)), (0, 0.0, 0.0));
            fx::floor(out, at.with_y(0.08), 1.8, (hex(0x66b8ff), 0.5), (3, 0.0));
        }
        _ => {}
    }
}
