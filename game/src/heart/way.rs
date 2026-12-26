//! 돌아가는 길. 사슬에 매달려 기우뚱거리는 회랑 바닥, 쓰러져 구르는 탑 셋, 통째로 뒤집히는 본당, 폭풍 앞의 고요한 길이다.
//!
//! 밟을 길은 붉은 깔개가 짚는다. 탑에서는 지나갈 문만 금빛이고, 본당에서는 뚫린 칸으로 폭풍빛이 비친다.

use glam::{Quat, Vec3};
use sim::World;
use sim::heart::layout::WAY;
use sim::heart::way::{ARCHES, BASE, BAY, GAPS, GATES, HALF, HOLES, HUB, Kind, LANDINGS, LEDGE, LONG, NAVES, PIERS, RAFTS, REACH, Roll, SHELVES, TOWERS, tipped};
use sim::rpg::Element;
use std::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_2, FRAC_PI_3, FRAC_PI_6, PI};

use super::stump::{EMBER, beckon, caged, candle, path, stone, summon};
use super::THEME;
use crate::dressing::heart as relics;
use crate::models::{hex, instance};
use crate::render::{BRICK, GLOW, Instance, PLAIN};
use crate::shapes::Shape::{self, *};
use crate::{devices, forms, fx};

/// 돌판을 매단 사슬이 사라지는 높이.
const VAULT: f32 = 46.0;
const GOLD: u32 = 0xffc860;
/// 본당의 토막마다 다른 유리빛: 호박, 장미, 새벽.
const PANES: [u32; 3] = [0xffb868, 0xff8fa8, 0x8fd0ff];

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(WAY + x, y, z)
}

/// `from`에서 `to`까지, 반쪽 너비 `half`의 돌길.
fn lay(out: &mut Vec<Instance>, from: Vec3, to: Vec3, half: f32) {
    let way = to - from;
    let count = (way.length() / 4.8).round().max(1.0);
    for k in 0..count as u32 {
        let turn = Quat::from_rotation_z(way.y.atan2(way.x)) * Quat::from_rotation_y(if k % 2 == 0 { 0.0 } else { PI });
        path(out, Causeway, from.lerp(to, (k as f32 + 0.5) / count), turn, Vec3::new(way.length() / count / 4.83, 1.0, half * 2.0 / 13.6));
    }
}

/// 구덩이에서 솟아 길을 받치는 홍예벽.
fn footing(out: &mut Vec<Instance>, at: Vec3, long: f32, half: f32) {
    for turn in [0.0, PI] {
        stone(out, TierPier, at - Vec3::Y, Quat::from_rotation_y(turn), Vec3::new(long / 2.0, 1.9, half / 3.0));
    }
}

fn watcher(out: &mut Vec<Instance>, foot: Vec3, turn: f32, size: f32) {
    out.push(instance(HoodedStatue, foot, Quat::from_rotation_y(turn), Vec3::splat(size), hex(THEME.trim).extend(1.0), BRICK));
}

/// 돌판의 한쪽 두 귀에서 오른 사슬이 만나는 고리. 돌판이 흔들려도 움직이지 않는다.
fn hanger(raft: [Vec3; 2], side: f32) -> Vec3 {
    raft[0].midpoint(raft[1]) + Vec3::new(WAY + side * raft[0].distance(raft[1]) * 0.37, 13.0, 0.0)
}

pub fn decor(out: &mut Vec<Instance>) {
    let still = Quat::IDENTITY;
    for up in RAFTS.into_iter().flat_map(|raft| [-1.0, 1.0].map(|side| hanger(raft, side))) {
        devices::cord(out, CordChain, up, up.with_y(VAULT), 2.2);
    }
    for ([a, b], [north, south], y) in SHELVES {
        let z = north.midpoint(south);
        lay(out, v(a, y, z), v(b, y, z), (south - north) / 2.0);
        footing(out, v(a.midpoint(b), y, z), b - a, (south - north) / 2.0);
        for (x, z) in [(b - 0.8, north + 0.6), (b - 0.8, south - 0.6)] {
            candle(out, v(x, y, z));
        }
    }
    for at in PIERS {
        path(out, BendPad, at + Vec3::X * WAY, Quat::from_rotation_y(at.x), Vec3::new(1.05, 1.0, 1.05));
        candle(out, at + v(0.0, 0.0, at.z.signum() * 2.6));
    }
    for (at, element) in GATES {
        let at = at + Vec3::X * WAY;
        stone(out, CourtGate, at, still, Vec3::ONE);
        // 문루의 등은 막은 원소의 빛이다.
        for z in [-1.9, 1.9] {
            relics::lamp(out, at + Vec3::new(-2.2, 7.0, z), still, 1.0);
        }
        fx::sprite(out, at + Vec3::new(-1.6, 5.2, 0.0), 4.0, (hex(forms::color(Some(element))), 0.4), (0, 0.0, 0.0));
        for z in [-9.0, 9.0] {
            stone(out, FlipSpire, Vec3::new(at.x + 5.0, at.y + 18.0, z * 1.35), Quat::from_rotation_y(z), Vec3::splat(0.95));
        }
    }
    // 돌판이 떨어져 나온 옛 회랑: 북쪽 벽에 남은 기둥과, 무너진 탑들
    for (x, y, z, lean, size) in [(24.0, -17.0, -11.0, 0.16, 0.95), (66.0, -20.0, -12.4, -0.2, 0.85), (44.0, -20.0, 13.6, 0.12, 0.8), (86.0, -21.0, 13.0, -0.1, 0.8), (150.0, -20.0, -12.6, 0.14, 0.9), (176.0, -21.0, 12.8, -0.16, 0.85)] {
        stone(out, CourtSpire, v(x, y, z), Quat::from_rotation_z(lean), Vec3::splat(size));
    }
    // 가시 둑길의 틈새마다 무너진 홍예가 물려 있고, 길가의 석상이 공을 내려다본다.
    for (x, z) in [(104.0, -7.6), (124.4, 7.6), (147.4, -7.8), (166.4, 7.8), (187.0, -7.6), (187.0, 7.6)] {
        footing(out, v(x, -0.2, z), 2.6, 1.6);
        watcher(out, v(x, -0.2, z), if z < 0.0 { 0.0 } else { PI }, 1.7);
    }
    for (a, b) in [(89.6, 146.0), (149.0, 165.0), (168.0, 197.6)] {
        let count = ((b - a) / 9.4f32).round().max(1.0);
        for k in 0..count as u32 {
            footing(out, v(a + (b - a) * (k as f32 + 0.5) / count, 0.0, 0.0), (b - a) / count, 6.0);
        }
    }
    for ([a, b], [low, high]) in LANDINGS {
        if low == high {
            lay(out, v(a, low, 0.0), v(b, low, 0.0), LEDGE);
        } else {
            let (from, to) = (v(a + 3.4, low, 0.0), v(b - 2.2, high, 0.0));
            lay(out, v(a, low, 0.0), from, LEDGE);
            lay(out, from, to, LEDGE);
            lay(out, to, v(b, high, 0.0), LEDGE);
        }
        footing(out, v(a.midpoint(b), low, 0.0), b - a, LEDGE);
        for z in [-1.0f32, 1.0] {
            candle(out, v(a + 1.2, low, z * (LEDGE - 0.6)));
            relics::lamp(out, v(a.midpoint(b), high + 5.6, z * 5.6), still, 1.3);
            devices::cord(out, CordChain, v(a.midpoint(b), high + 5.6, z * 5.6), v(a.midpoint(b), 30.0, z * 5.6), 1.1);
        }
    }
    for west in TOWERS {
        let end = west.x + LONG;
        stone(out, RollPorch, v(end + 0.45, west.y, 0.0), still, Vec3::ONE);
        // 구르는 탑을 받친 돌 굴림대. 탑은 여기에 얹혀 돈다.
        for x in [west.x + 4.0, end - 5.0] {
            for z in [-1.0f32, 1.0] {
                out.push(instance(DrumShaft, v(x + 0.8, west.y + REACH - 7.6, z * 5.0), Quat::from_rotation_z(FRAC_PI_2), Vec3::new(1.3, 1.6, 1.3), Vec3::ONE.extend(1.0), PLAIN));
                footing(out, v(x, west.y + REACH - 8.2, z * 6.0), 2.4, 1.8);
            }
        }
    }
    // 본당 사이의 멎은 홍예
    for (n, ([a, b], wide)) in ARCHES.into_iter().enumerate() {
        lay(out, v(a, BASE, 0.0), v(b, BASE, 0.0), wide);
        if n < 2 {
            stone(out, NaveRing, v(a.midpoint(b), HUB, 0.0), still, Vec3::ONE);
            for z in [-1.0f32, 1.0] {
                candle(out, v(a.midpoint(b), BASE, z * (wide - 0.4)));
            }
        }
        for k in 0..((b - a) / 9.0).ceil() as u32 {
            footing(out, v(a + (b - a) * (k as f32 + 0.5) / ((b - a) / 9.0).ceil(), BASE, 0.0), 7.0f32.min(b - a), wide);
        }
    }
    stone(out, NaveRing, v(391.4, HUB, 0.0), still, Vec3::new(0.8, 1.0, 1.0));
    stone(out, NaveRing, v(313.4, HUB, 0.0), still, Vec3::new(0.8, 1.0, 1.0));
    // 고요한 길: 하늘로 열린 기둥들 사이에 석상이 마주 서고, 뒤로 갈수록 성기다.
    for (n, x) in [397.0, 404.0, 411.5, 420.0].into_iter().enumerate() {
        for z in [-1.0f32, 1.0] {
            footing(out, v(x, BASE - 0.4, z * 7.4), 2.8, 1.7);
            if n % 2 == 0 {
                stone(out, FlipColumn, v(x, BASE - 0.4, z * 7.4), Quat::from_rotation_y(z), Vec3::new(1.0, [0.95, 1.0, 0.62, 1.0][n] - 0.12 * z.max(0.0), 1.0));
            } else {
                watcher(out, v(x, BASE - 0.4, z * 7.2), if z < 0.0 { 0.0 } else { PI }, 2.1);
            }
            candle(out, v(x - 2.0, BASE, z * 3.2));
        }
    }
}

pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let Some(floor) = &world.level.floor else { return };
    let folk: Vec<f32> = world.players.iter().flatten().filter(|p| floor.room(p.pos) == 7).map(|p| p.pos.x - WAY).collect();
    let empty = world.players.iter().all(Option::is_none);
    if folk.is_empty() && !empty {
        return;
    }
    // 돌판과 네 귀의 사슬
    for (n, &set) in floor.heart.road.rafts.iter().enumerate() {
        let raft = RAFTS[n];
        let (at, turn) = floor.sets[set].place(t, tipped(raft));
        let long = raft[0].distance(raft[1]) / 12.0;
        out.push(instance(BankSlab, at, turn, Vec3::new(long, 1.0, 1.0), Vec3::splat(1.45).extend(1.0), PLAIN));
        for x in [-5.0f32, 5.0] {
            let up = hanger(raft, x.signum());
            for z in [-4.45, 4.45] {
                devices::cord(out, CordChain, at + turn * Vec3::new(x * long, 0.7, z), up, 1.5);
            }
        }
    }
    let lit = |r: &Roll| empty || folk.iter().any(|x| (WAY + x - r.at.x).abs() < if r.kind == Kind::Nave { 90.0 } else { 62.0 });
    for (n, r) in floor.heart.road.rolls.iter().enumerate().filter(|(_, r)| lit(r)) {
        let turn = floor.sets[r.set].place(t, (r.at, Quat::IDENTITY)).1;
        match r.kind {
            Kind::Nave => nave(out, r, turn, time),
            _ => tower(out, world, (n, r), turn, (time, empty || folk.iter().any(|x| WAY + x < r.at.x + LONG / 2.0))),
        }
        hooks(out, world, r, turn, time);
    }
}

fn tower(out: &mut Vec<Instance>, world: &World, (n, r): (usize, &Roll), turn: Quat, (time, near): (f32, bool)) {
    let done = r.done(world);
    // 탑마다 속이 다르다: 별을 박은 모자이크, 폭풍이 비치는 유리 등탑, 쇠를 두른 돌탑.
    let (shape, tint) = [(RollMosaic, Vec3::splat(1.35)), (RollLantern, Vec3::splat(1.5)), (RollTower, Vec3::new(1.2, 1.16, 1.4))][n];
    let lamp = hex([0xffc060, 0x8fe0ff, 0xff6a40][n]);
    for k in [-1.0, 0.0, 1.0] {
        out.push(instance(shape, r.at + Vec3::X * k * LONG / 3.0, turn, Vec3::ONE, tint.extend(1.0), PLAIN));
        if shape == RollLantern {
            out.push(instance(RollPane, r.at + Vec3::X * k * LONG / 3.0, turn, Vec3::ONE, Vec3::splat(0.75).extend(1.0), GLOW));
        }
        if r.kind == Kind::Heavy {
            out.push(instance(RollIron, r.at + Vec3::X * k * LONG / 3.0, turn, Vec3::ONE, Vec3::splat(1.4).extend(1.0), PLAIN));
        }
        for side in [1.0, 3.0, 5.0] {
            let at = r.at + Vec3::X * (k * LONG / 3.0 - 2.6) + turn * Quat::from_rotation_x((side + 0.5) * FRAC_PI_3) * Vec3::NEG_Y * (REACH + 0.25);
            fx::sprite(out, at, 3.6, (lamp, 0.42), (0, 0.0, 0.0));
            caged(out, at, turn * Quat::from_rotation_x((side + 0.5) * FRAC_PI_3) * Vec3::Y, 1.0, lamp.lerp(hex(0xffd9a0), 0.5));
        }
    }
    // 끝의 여섯 면. 뚫린 면에는 금빛 문틀이 서고, 밑으로 올수록 밝아진다.
    let end = r.at + Vec3::X * (LONG / 2.0 - 0.2);
    for k in 0..6 {
        let side = turn * Quat::from_rotation_x(k as f32 * FRAC_PI_3);
        let open = HOLES[n].contains(&k);
        out.push(instance(if open { RollHole } else { RollPlug }, end, side, Vec3::ONE, Vec3::splat(if open { 1.5 } else { 1.15 }).extend(1.0), PLAIN));
        // 모두 지나간 문은 화면의 코앞에 오므로 빛을 거둔다.
        if open && near {
            let low = ((side * Vec3::NEG_Y).dot(Vec3::NEG_Y) - 0.5).max(0.0) * 2.0;
            for (z, y) in [(-1.8, 0.8), (1.8, 0.8), (-1.6, 2.3), (1.6, 2.3), (0.0, 3.2)] {
                fx::sprite(out, end + side * Vec3::new(-0.5, y - REACH, z), 1.3 + low, (hex(GOLD), 0.4 + 0.4 * low), (0, 0.0, 0.0));
            }
        }
    }
    let foot = Vec3::new(r.at.x + LONG / 2.0, r.at.y - REACH, 0.0);
    let ready = r.short().abs() < 0.12;
    if ready && near {
        for ahead in [-2.4, 1.8] {
            fx::floor(out, foot + Vec3::new(ahead, 0.1, 0.0), 3.0, (hex(GOLD), 0.5 + 0.15 * (time * 3.0).sin()), (3, 0.0));
        }
    }
    if done {
        return;
    }
    // 찍을 자리의 바닥쇠. 탑과 함께 돌지 않도록 멎어 있을 때만 드러난다.
    let still = if r.still() { 1.0 } else { 0.25 };
    let pulse = (1.0 + 0.35 * (time * 3.0).sin()) * still;
    for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let at = foot + Vec3::new(-6.0, 0.02, side * 1.6);
        let (color, power) = if r.kind == Kind::Heavy {
            // 먼저 찍은 사람의 바닥쇠가 짝을 기다리는 동안 환하게 탄다.
            let hot = r.hits[i].is_some_and(|h| world.tick - h < sim::heart::slam::TOGETHER);
            ([0xffa24a, 0x7ec8ff][i], if hot { 1.6 } else { pulse })
        } else {
            (EMBER, pulse)
        };
        if r.still() {
            out.push(instance(StrikeDisc, at, Quat::IDENTITY, Vec3::new(0.66, 1.0, 0.66), Vec3::splat(1.2).extend(1.0), PLAIN));
        }
        beckon(out, world, (at, Quat::IDENTITY, 0.66), color, power, time);
    }
}

fn nave(out: &mut Vec<Instance>, r: &Roll, turn: Quat, time: f32) {
    let start = WAY + NAVES[1] + BAY * 2.0 - r.at.x;
    let bright = |x: f32| Vec3::splat(x).extend(1.0);
    for (n, west) in NAVES.into_iter().enumerate() {
        let off = |x: f32| start + west - NAVES[1] - BAY * 2.0 + x;
        for k in 0..=4 {
            out.push(instance(NaveRib, r.at + Vec3::X * off((k as f32 * BAY).clamp(0.3, BAY * 4.0 - 0.3)), turn, Vec3::ONE, bright(1.4), PLAIN));
        }
        for (face, gap) in GAPS[n].into_iter().enumerate() {
            let side = turn * Quat::from_rotation_x(face as f32 * FRAC_PI_2);
            // 창의 뾰족한 끝은 어느 벽에서나 천장 쪽을 본다.
            let lie = side * Quat::from_rotation_y(if face == 3 { PI } else { 0.0 });
            for bay in 0..4 {
                let at = r.at + Vec3::X * off((bay as f32 + 0.5) * BAY) + side * Vec3::NEG_Y * HALF;
                if bay == gap {
                    // 뚫린 칸으로 폭풍빛이 샌다. 지금 바닥인 면에서만 밝다.
                    let low = (side * Vec3::Y).y.max(0.0);
                    fx::sprite(out, at - side * Vec3::Y * 1.6, 7.0, (hex(0x9a8cff), 0.12 + 0.5 * low * low), (0, 0.0, 0.0));
                    continue;
                }
                let shape: Shape = [NaveFloor, NaveFrame, NaveVault, NaveFrame][face];
                out.push(instance(shape, at, lie, Vec3::ONE, bright([1.4, 1.35, 1.5, 1.35][face]), PLAIN));
                if face % 2 == 1 {
                    out.push(instance(NaveLight, at, lie, Vec3::ONE, (hex(PANES[n]) * 1.25).extend(1.0), GLOW));
                    fx::sprite(out, at + side * Vec3::Y * 0.8, 8.0, (hex(PANES[n]), 0.14 + 0.02 * (time * 0.7 + bay as f32).sin()), (0, 0.0, 0.0));
                }
            }
        }
        // 귀퉁이에 박힌 등은 본당과 함께 돈다.
        for x in [BAY, BAY * 3.0] {
            for k in 0..4 {
                let at = r.at + Vec3::X * off(x) + turn * Quat::from_rotation_x(k as f32 * FRAC_PI_2) * Vec3::new(0.0, 0.9 - HALF, 0.9 - HALF);
                caged(out, at, turn * Quat::from_rotation_x(k as f32 * FRAC_PI_2) * Vec3::new(0.0, FRAC_1_SQRT_2, FRAC_1_SQRT_2), 1.4, hex(0xffd9a0));
                fx::sprite(out, at, 4.2, (hex(EMBER), 0.42), (0, 0.0, 0.0));
            }
        }
    }
}

/// 덩굴을 맬 고리. 매인 고리는 환하고, 부르는 고리는 숨 쉰다.
fn hooks(out: &mut Vec<Instance>, world: &World, r: &Roll, turn: Quat, time: f32) {
    let earth = hex(forms::color(Some(Element::Earth)));
    let tied = world.level.floor.as_ref().and_then(|f| f.spells.vine.as_ref()).filter(|v| v.until > world.tick).map(|v| v.tip);
    for ring in r.rings() {
        let at = world.level.anchors[ring].pos;
        out.push(instance(VineRing, at, turn * Quat::from_rotation_y(FRAC_PI_2) * Quat::from_rotation_z(FRAC_PI_6), Vec3::ONE, Vec3::splat(1.3).extend(1.0), PLAIN));
        let held = tied.is_some_and(|tip| tip.distance(at) < 0.1);
        let call = if held { 1.0 } else { 0.35 + 0.25 * (time * 5.0).sin().abs() };
        fx::sprite(out, at, 3.0, (earth, call), (0, 0.0, 0.0));
        summon(out, at, call, held, time);
    }
}
