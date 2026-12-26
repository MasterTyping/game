//! 기운 앞마당. 제멋대로 기운 돌판이 구덩이 위를 휘어 돌고, 가운데에 쇠추를 단 널이 걸려 있다.
//!
//! 찍을 자리는 널의 들린 끝에 박은 청동 바닥쇠다. 거기서 뻗은 두 사슬이 문루의 바퀴를 지나 쇠창살로 이어져, 무엇이 무엇을 여는지 보인다.

use glam::{Quat, Vec3};
use sim::World;
use sim::castle::Place;
use sim::heart::court::{DOOR, GATE, LEAF, SHORE, SUNK, gallery, pivot, plates, rest};
use sim::heart::layout::{BANK, COURT, LIST, TERRACE};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::stump::{EMBER, candle, stone};
use super::{THEME, VEIL, rail, statue};
use crate::dressing::{gothic, heart as relics};
use crate::models::{Rig, hex, instance};
use crate::render::{BRICK, Instance, PLAIN, RUNE};
use crate::shapes::Shape::*;
use crate::{devices, forms::tinted, fx};

/// 사슬을 감는 바퀴의 윗자리. 남쪽 탑이 더 무너져 낮다.
const WHEELS: [Vec3; 2] = [Vec3::new(-1.9, 9.6, -3.1), Vec3::new(-1.9, 8.7, 3.1)];
/// 넘어진 탑들: 밑동과 기운 방향, 크기.
const SPIRES: [(Vec3, Vec3, f32); 3] = [
    (Vec3::new(COURT + 37.0, -17.0, -12.4), Vec3::new(0.24, 0.0, -0.05), 0.95),
    (Vec3::new(COURT + 58.5, -16.0, 24.0), Vec3::new(-0.10, 0.0, 0.34), 0.8),
    (Vec3::new(COURT + 14.0, -19.0, 26.0), Vec3::new(0.42, 0.0, 0.2), 1.05),
];

pub fn decor(out: &mut Vec<Instance>) {
    let v = Vec3::new;
    let still = Quat::IDENTITY;
    rail(out, [COURT, COURT + SHORE], 8.5);
    for (n, p) in plates().into_iter().enumerate() {
        // 돌판마다 다른 쪽이 앞에 오게 돌려 놓아 같은 것이 되풀이되어 보이지 않는다.
        let half = Quat::from_rotation_y(if n % 2 == 0 { 0.0 } else { PI });
        out.push(instance(if n % 3 == 1 { CourtShard } else { CourtPlate }, p.at, p.rot * half, v(p.size.x / 10.0, 1.0, p.size.y / 8.4), (hex(VEIL) * v(2.3, 2.2, 2.1)).extend(1.0), BRICK));
    }
    // 걸을 수 없는 바깥 턱에 세운 촛대가 길의 가장자리를 짚어 준다.
    for (n, side) in [(0, 1.0), (1, -1.0), (3, 1.0), (4, -1.0)] {
        let p = plates()[n];
        candle(out, p.at + p.rot * v(p.size.x * 0.3, 0.0, side * (p.size.y / 2.0 - 0.25)));
    }
    // 처음 닿는 둑이 끊어진 자리. 바닥이 부러져 구덩이로 기울었다.
    for (x, y, z, turn, size) in [(16.9, -1.5, -5.4, (0.3, -0.5), 0.34), (17.5, -2.6, 6.4, (-0.5, -0.7), 0.3)] {
        stone(out, CourtPlate, v(COURT + x, y, z), Quat::from_euler(glam::EulerRot::YXZ, 1.3, turn.0, turn.1), v(size, 0.8, size));
    }
    let mut rig = Rig { material: BRICK, ..Rig::new(out, v(COURT + SHORE - 1.6, 0.0, 0.0), still) };
    rig.part(Box, [0.0, -10.4, 0.0], [3.0, 17.0, 15.6], THEME.wall.1);
    for z in [-5.2, 0.0, 5.2] {
        stone(out, HallArcade, v(COURT + SHORE - 0.05, -8.0, z), Quat::from_rotation_y(FRAC_PI_2), v(0.65, 1.3, 0.8));
    }
    let (axle, turn) = pivot();
    stone(out, CourtPivot, axle, turn, Vec3::ONE);
    stone(out, CourtGate, GATE, still, Vec3::ONE);
    for z in [-1.9, 1.9] {
        relics::lamp(out, GATE + v(-2.2, 7.0, z), still, 1.0);
    }
    // 회랑: 남은 바닥과, 그것을 받치고 구덩이까지 내려가는 홍예
    for p in gallery() {
        let count = (p.size.x / 4.6).round().max(1.0);
        for n in 0..count as u32 {
            let at = p.at + p.rot * Vec3::X * p.size.x * ((n as f32 + 0.5) / count - 0.5);
            super::stump::path(out, BankDeck, at, p.rot, v(p.size.x / count / 4.0 * if n % 2 == 0 { 1.0 } else { -1.0 }, 0.55, p.size.y / 6.7));
        }
    }
    for x in [28.0, 36.0, 45.0, 57.5, 67.0] {
        stone(out, CourtPier, v(COURT + x, TERRACE - 0.75, -1.3), still, Vec3::ONE);
    }
    for x in [64.75, 70.25] {
        super::stump::path(out, BankDeck, v(COURT + x, TERRACE, -4.5), still, v(5.5 / 4.0, 0.5, 7.0 / 6.7));
    }
    out.push(instance(ScreenPortal, v(COURT + 36.0, TERRACE, -4.5), Quat::from_rotation_y(FRAC_PI_2), v(7.0 / 8.0, 0.92, 1.5), hex(VEIL).extend(1.0), BRICK));
    for x in [26.0, 44.0, 57.0] {
        relics::lamp(out, v(COURT + x, 11.0, -1.6), still, 1.3);
    }
    for foot in [v(25.0, TERRACE, -1.8), v(39.4, TERRACE, -1.8), v(63.0, TERRACE, -1.6), v(63.0, TERRACE, -7.3), v(15.0, 0.0, 7.2), v(15.0, 0.0, -7.2)] {
        candle(out, foot);
    }
    for (foot, lean, size) in SPIRES {
        let turn = Quat::from_rotation_x(lean.z) * Quat::from_rotation_z(-lean.x);
        stone(out, CourtSpire, foot, turn, Vec3::splat(size));
        // 아직 누가 등을 켜 둔 창.
        for (k, y) in [1, 5, 9, 13].into_iter().flat_map(|k| [6.0, 12.5, 18.0].map(|y| (k, y))) {
            let round = turn * Quat::from_rotation_y(-(k as f32 + 0.5) * TAU / 16.0);
            let at = foot + (turn * Vec3::Y * (y + 1.0) + round * Vec3::X * 3.0) * size;
            let glow = hex(if (k + y as u32) % 3 == 0 { 0x4a4468 } else { 0xd8904a });
            gothic::window(out, at, round * Quat::from_rotation_y(FRAC_PI_2), [1.3 * size, 2.7 * size], VEIL, Some(glow));
        }
    }
    statue(out, v(COURT + 110.6, BANK, 6.8), PI);
    // 뜰에서 바라보는 동쪽 벽의 높은 창. 장미창의 양옆이다.
    for z in [-12.5, 13.5, 20.0, 26.5] {
        gothic::window(out, v(COURT + 112.95, 15.0, z), Quat::from_rotation_y(-FRAC_PI_2), [2.8, 9.0], VEIL, Some(hex(gothic::style(Place::Heart).panes[0])));
    }
}

pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let Some(floor) = &world.level.floor else { return };
    if world.players.iter().any(Option::is_some) && !world.players.iter().flatten().any(|p| floor.room(p.pos) == 0) {
        return;
    }
    let v = Vec3::new;
    let warm = hex(EMBER);
    let down = world.level.group_on(LIST, world.tick);
    let (axle, turn) = floor.sets[floor.heart.leaf.set].place(t, (pivot().0, rest()));
    out.push(instance(CourtLeaf, axle, turn, Vec3::ONE, Vec3::splat(1.35).extend(1.0), PLAIN));
    let spot = axle + turn * v(2.6 - LEAF[0], SUNK, 0.0);
    out.push(instance(StrikeDisc, spot, turn, Vec3::ONE, Vec3::splat(1.2).extend(1.0), PLAIN));
    let pulse = 0.6 + 0.25 * (time * 3.0).sin();
    fx::light(out, Box, spot + turn * Vec3::Y * 0.09, turn, v(4.4, 0.01, 4.4), (warm, if down { 0.2 } else { pulse }), (RUNE, tinted(3, 0, 0.0)));
    if !down {
        fx::sprite(out, spot + Vec3::Y * 0.4, 3.2, (warm, 0.22), (0, 0.0, 0.0));
    }
    // 널의 두 귀에서 문루의 바퀴로 이어진 사슬과, 거기서 쇠창살로 내려가는 사슬
    let lift = world.level.gates.iter().find(|g| g.group == LIST).map_or(0.0, |g| world.level.blocks[g.block].center.y - g.closed.y);
    for (wheel, side) in WHEELS.into_iter().zip([-1.0, 1.0]) {
        let top = GATE + wheel;
        devices::cord(out, CordChain, axle + turn * v(0.5 - LEAF[0], SUNK + 0.6, side * 3.12), top, 2.4);
        let bars = GATE + v(-0.3, DOOR[1] + lift - 0.3, side * 1.5);
        if bars.y < top.y - 0.5 {
            devices::cord(out, CordChain, bars, v(bars.x, top.y - 0.2, bars.z), 1.6);
        }
    }
    // 창살이 오르면 문 너머 길에 불빛이 깔린다.
    if down {
        for ahead in [0.0, 3.4] {
            fx::floor(out, GATE + v(ahead, 0.35, 0.0), 3.6, (warm, 0.45), (3, 0.0));
        }
    }
}
