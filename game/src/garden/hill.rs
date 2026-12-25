//! 팔랑의 바람 언덕. 무너진 둥근 성소의 한가운데에 남은 바닥과 풍차, 회오리가 앗아 가는 바깥 고리와 내려오는 날개.

use glam::{Quat, Vec3};
use sim::World;
use sim::arena::{LEE, Piece};
use sim::castle::Place;
use sim::garden::hill::{CORE, DECK, DECKS, RIM, SAIL, TOWER, spot};
use sim::level::Level;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::{PETALS, THEME};
use crate::dressing::gothic;
use crate::fx;
use crate::models::{Rig, hex};
use crate::render::{BRICK, GLOW, Instance, PLAIN, STONE, WOOD};
use crate::shapes::Shape::*;

const WALL: u32 = 0x868c90;
const TRIM: u32 = 0xb4b8ba;
const SLATE: u32 = 0x3e444c;
const TIMBER: u32 = 0x54402e;
const CLOTHS: [u32; 2] = [0x8c9296, 0x4a5f9c];
/// 무대 밑의 바위. 구덩이의 어둠에 묻힌다.
const UNDER: u32 = 0x5c6064;
const ROCKS: [u32; 2] = [0x565a5e, 0x4a4e52];

/// 움직이지 않는 것: 안쪽 언덕과 그 밑의 바위, 풍차의 탑, 떠 있는 돌단.
pub fn decor(out: &mut Vec<Instance>, level: &Level) {
    let Some(center) = level.floor.as_ref().and_then(|f| f.stage.center) else { return };
    let mut rig = Rig { material: STONE, ..Rig::new(out, center, Quat::IDENTITY) };
    let wide = CORE * 2.02;
    rig.part(Cylinder, [0.0, -0.45, 0.0], [wide, 0.9, wide], THEME.floor.1);
    // 뒤집힌 봉우리. 구덩이 속에서 무대를 받친다.
    rig.turned(Cylinder, Vec3::NEG_Y * 1.9, Quat::IDENTITY, Vec3::new(wide * 0.97, 2.0, wide * 0.97), hex(UNDER));
    crate::outside::belly(rig.out, center - Vec3::Y * 2.8, Vec3::new(wide * 0.72, 23.0, wide * 0.72));
    for n in 0..11 {
        let turn = n as f32 * TAU / 11.0;
        rig.turned(Rock, spot(turn, 11.5) - Vec3::Y * (5.0 + (n * 5 % 4) as f32), Quat::from_rotation_y(turn * 3.0), Vec3::new(8.0, 9.0, 7.0), hex(ROCKS[n % 2]));
    }
    // 탑을 도는 길과, 갈라질 자리를 미리 알려 주는 돌 테
    for (far, count, size) in [(9.0, 30, [1.7, 1.2]), (CORE - 0.7, 44, [1.9, 0.8])] {
        for n in 0..count {
            let turn = n as f32 * TAU / count as f32;
            let luck = (n * 7 % 5) as f32 * 0.05;
            rig.turned(Box, spot(turn, far + luck) + Vec3::Y * 0.02, Quat::from_rotation_y(turn + FRAC_PI_2 + luck - 0.1), Vec3::new(size[0], 0.05, size[1]), hex([0xc2c6c6, 0xb4b8b8, 0xccd0d0][n % 3]));
        }
    }

    // 무너진 풍차. 창과 버팀벽이 네 쪽으로 난다.
    let [thick, high] = TOWER;
    rig.material = STONE;
    rig.part(Cylinder, [0.0, high / 2.0, 0.0], [thick * 2.0, high, thick * 2.0], WALL);
    rig.material = STONE;
    for (y, grow) in [(0.3, 0.7), (6.6, 0.3), (high, 0.8)] {
        rig.part(Cylinder, [0.0, y, 0.0], [thick * 2.0 + grow, 0.6, thick * 2.0 + grow], TRIM);
    }
    for n in 0..4 {
        let turn = Quat::from_rotation_y(n as f32 * FRAC_PI_2 + 0.4);
        gothic::window(out, center + turn * Vec3::Z * (thick - 0.05) + Vec3::Y * 4.0, turn, [1.1, 2.6], TRIM, Some(hex(0x90b4c8)));
        let side = turn * Quat::from_rotation_y(PI / 4.0);
        gothic::pillar(out, center + side * Vec3::Z * (thick - 0.1), side, 8.5, false, TRIM);
    }
    gothic::roof(out, center + Vec3::Y * (high + 1.6), thick * 1.7, 6.0, SLATE);
    // 한쪽이 무너진 꼭대기의 벽
    let mut rig = Rig { material: STONE, ..Rig::new(out, center, Quat::IDENTITY) };
    for n in (0..12).filter(|n| !(3..6).contains(n)) {
        let turn = n as f32 * TAU / 12.0;
        rig.turned(Box, spot(turn, thick - 0.3) + Vec3::Y * (high + 0.9 + (n % 3) as f32 * 0.25), Quat::from_rotation_y(turn), Vec3::new(0.6, 1.8, 1.5), hex(WALL));
    }

    // 바깥벽의 까치발에 얹은 큰 촛대. 무대 위에는 불을 두지 않아 붉은 예고가 또렷하다.
    let flame = hex(gothic::style(Place::Garden).lamp);
    for n in 0..16 {
        let turn = Quat::from_rotation_y((n as f32 + 0.5) * TAU / 16.0);
        let mut rig = Rig { material: BRICK, ..Rig::new(out, center - turn * Vec3::Z * 58.8 + Vec3::Y * 1.5, turn) };
        rig.part(Corbel, [0.0, -2.1, 0.0], [1.4, 2.0, 5.0], WALL);
        rig.material = PLAIN;
        rig.part(IronCandelabrum, [0.0, 0.0, 1.2], [2.4; 3], 0xffffff);
        gothic::flames(out, CandelabrumFlames, center - turn * Vec3::Z * 57.6 + Vec3::Y * 1.5, turn, Vec3::splat(2.4), flame);
    }

    // 구덩이에 남은 기둥의 토막. 싸우는 화면은 내려다보므로 무대 둘레에서 타는 불이 깊이를 알려 준다.
    for n in 0..12 {
        let foot = spot((n as f32 + 0.5) * TAU / 12.0, RIM + 6.5 + (n * 5 % 3) as f32 * 1.6) - Vec3::Y * (1.6 + (n * 7 % 4) as f32 * 1.1);
        let mut rig = Rig { material: STONE, ..Rig::new(out, center + foot, Quat::IDENTITY) };
        rig.part(Cylinder, [0.0, -8.0, 0.0], [2.8, 16.0, 2.8], WALL);
        rig.part(Cylinder, [0.0, -0.3, 0.0], [3.4, 0.6, 3.4], TRIM);
        rig.material = PLAIN;
        rig.part(IronCandelabrum, [0.0; 3], [2.2; 3], 0xffffff);
        gothic::flames(out, CandelabrumFlames, center + foot, Quat::IDENTITY, Vec3::splat(2.2), flame);
    }

    let [far, top, half] = DECK;
    for (n, turn) in DECKS.into_iter().enumerate() {
        let mut rig = Rig { material: STONE, ..Rig::new(out, center + spot(turn, far) + Vec3::Y * top, Quat::IDENTITY) };
        let wide = half * 2.0;
        rig.part(Box, [0.0, -0.2, 0.0], [wide, 0.4, wide], TRIM);
        rig.part(Box, [0.0, -0.7, 0.0], [wide * 0.86, 0.6, wide * 0.86], 0x7a8084);
        rig.turned(Rock, Vec3::NEG_Y * 1.9, Quat::from_rotation_y(turn), Vec3::new(wide * 0.85, 3.4, wide * 0.85), hex(ROCKS[n % 2]));
        // 멀리서도 오를 곳이 보이게 깃대를 세운다.
        rig.material = WOOD;
        let pole = Vec3::new(half - 0.35, 1.7, half - 0.35);
        rig.turned(Cylinder, pole, Quat::IDENTITY, Vec3::new(0.14, 3.4, 0.14), hex(TIMBER));
        rig.material = PLAIN;
        rig.turned(Box, pole + Vec3::new(-0.7, 1.2, 0.0), Quat::IDENTITY, Vec3::new(1.3, 0.8, 0.06), hex(PETALS[n]));
    }
}

/// 틱마다 움직이는 것: 바깥 고리와 풍차 날개, 고리가 사라진 자리를 도는 바람.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32) {
    let Some((center, floor)) = world.level.floor.as_ref().and_then(|f| Some((f.stage.center?, f))) else { return };
    let room = floor.room(center);
    if !world.players.iter().flatten().any(|p| floor.room(p.pos) == room) {
        return;
    }
    let (sails, ring): (Vec<&Piece>, Vec<&Piece>) = floor.stage.pieces.iter().partition(|p| p.phases.start > 0);
    for (n, piece) in ring.iter().enumerate().filter(|(_, p)| p.part < 1.0) {
        // 떨어지기 전에 떨고, 떨어지며 기운다.
        let shake = if piece.shakes() { Vec3::new((time * 71.0 + n as f32).sin(), (time * 93.0).sin(), (time * 83.0).cos()) * 0.07 } else { Vec3::ZERO };
        for (k, b) in piece.boxes(&world.level).enumerate() {
            let mut rig = Rig { material: STONE, ..Rig::new(out, b.center + Vec3::Y * b.half.y + shake, b.rot * Quat::from_rotation_z(piece.part * 0.5)) };
            let size = b.half * 2.0;
            rig.part(Box, [0.0, -0.45, 0.0], [size.x, 0.9, size.z], THEME.floor.1);
            rig.part(Box, [0.0, -1.7, 0.0], [size.x * 0.97, 1.8, size.z * 0.97], UNDER);
            rig.turned(Rock, Vec3::new(-0.5, -4.0, 0.0), Quat::from_rotation_y((n * 2 + k) as f32), Vec3::new(size.x * 0.9, 6.0, size.z * 0.8), hex(ROCKS[k % 2]));
            // 땅의 끝을 알리는 낮은 돌담
            for i in 0..5 {
                let z = (i as f32 - 2.0) * size.z / 5.0;
                let tall = 0.5 + ((n * 3 + i * 5 + k) % 4) as f32 * 0.14;
                rig.part(Box, [b.half.x + 0.15, tall / 2.0 - 0.1, z], [0.7, tall, size.z / 5.0 - 0.15], WALL);
            }
            // 무너질 땅은 붉은 금으로 미리 알린다.
            if piece.shakes() {
                fx::doom(rig.out, rig.at, rig.rot, b.half, (b.center - center).with_y(0.0).length());
            }
        }
    }
    let [far, long, half] = SAIL;
    for (n, piece) in sails.iter().enumerate() {
        for b in piece.boxes(&world.level) {
            let mut rig = Rig { material: WOOD, ..Rig::new(out, b.center + Vec3::Y * b.half.y, b.rot) };
            for i in 0..7 {
                rig.part(Box, [(i as f32 - 3.0) * long * 2.0 / 7.0, -0.09, 0.0], [long * 2.0 / 7.0 - 0.08, 0.18, half * 2.0], [0x56626e, 0x4a5560][i % 2]);
            }
            for side in [-1.0, 1.0] {
                rig.part(Box, [0.0, -0.3, side * (half - 0.2)], [long * 2.0, 0.35, 0.3], TIMBER);
                rig.material = PLAIN;
                rig.part(Box, [0.0, -0.45, side * half * 0.5], [long * 1.9, 0.06, half * 0.8], CLOTHS[n % 2]);
                rig.material = WOOD;
            }
            // 탑의 꼭대기에서 날개를 매단 밧줄. 화면을 가리지 않게 날개마다 하나다.
            let (from, to) = (Vec3::new(TOWER[0] - far, TOWER[1] - 0.6 - b.center.y - b.half.y + center.y, 0.0), Vec3::new(-long + 0.3, 0.0, 0.0));
            rig.turned(Cylinder, (from + to) / 2.0, Quat::from_rotation_arc(Vec3::Y, (to - from).normalize()), Vec3::new(0.12, from.distance(to), 0.12), hex(TIMBER));
        }
    }
    // 고리가 떨어진 자리에는 회오리가 돈다. 떨어져도 이 바람이 돌려보낸다.
    let lost = ring.iter().map(|p| p.part).fold(0.0, f32::max);
    if lost > 0.0 {
        let mut rig = Rig { material: GLOW, ..Rig::new(out, center, Quat::IDENTITY) };
        for n in 0..56 {
            let seed = n as f32 * 0.618;
            let turn = time * (0.5 + (n % 5) as f32 * 0.09) + seed * TAU;
            let at = spot(turn, CORE + 2.5 + (seed * 5.3).fract() * (RIM - CORE)) - Vec3::Y * (2.6 + (seed * 9.7).fract() * 5.0);
            rig.turned(Box, at, Quat::from_rotation_y(turn + FRAC_PI_2), Vec3::new(3.2 * lost, 0.06, 0.09), hex([0xe8fbff, 0xbfe9d8][n % 2]));
        }
    }
}

/// 바람을 피할 수 있는 풍차 뒤의 자리.
pub fn lee(out: &mut Vec<Instance>, center: Vec3, wind: Vec3) {
    let mut rig = Rig { material: GLOW, ..Rig::new(out, center + Vec3::Y * 0.05, Quat::from_rotation_arc(Vec3::X, wind)) };
    for side in [-1.0, 1.0] {
        rig.part(Box, [LEE / 2.0 + 1.0, 0.0, side * (TOWER[0] + 0.3)], [LEE - 3.0, 0.03, 0.14], 0x9be8a0);
    }
}
