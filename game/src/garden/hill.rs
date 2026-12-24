//! 팔랑의 바람 언덕. 구름 위에 뜬 풀밭과 무너진 풍차, 회오리가 앗아 가는 바깥 고리와 내려오는 날개.

use glam::{Quat, Vec3};
use sim::World;
use sim::arena::{LEE, Piece};
use sim::garden::hill::{CORE, DECK, DECKS, RIM, SAIL, TOWER, spot};
use sim::level::Level;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::{LEAVES, PETALS, THEME};
use crate::dressing::gothic;
use crate::models::{Rig, hex};
use crate::render::{BRICK, GLOW, GRASS, Instance, PLAIN, STONE, TERRAIN, WOOD};
use crate::shapes::Shape::*;

const WALL: u32 = 0xcdbb9c;
const TRIM: u32 = 0xe9dfc9;
const SLATE: u32 = 0x54708f;
const TIMBER: u32 = 0x8a5a34;
const CLOTHS: [u32; 2] = [0xfff8ea, 0xf0596a];

/// 움직이지 않는 것: 안쪽 언덕과 그 밑의 바위, 풍차의 탑, 떠 있는 돌단.
pub fn decor(out: &mut Vec<Instance>, level: &Level) {
    let Some(center) = level.floor.as_ref().and_then(|f| f.stage.center) else { return };
    let mut rig = Rig { material: TERRAIN, ..Rig::new(out, center, Quat::IDENTITY) };
    let wide = CORE * 2.02;
    rig.part(Cylinder, [0.0, -0.45, 0.0], [wide, 0.9, wide], THEME.floor.1);
    rig.material = STONE;
    // 뒤집힌 봉우리. 구름 위에 떠 있는 섬으로 보인다.
    rig.turned(Cylinder, Vec3::NEG_Y * 1.9, Quat::IDENTITY, Vec3::new(wide * 0.97, 2.0, wide * 0.97), hex(0x9a8468));
    rig.turned(Cone, Vec3::NEG_Y * 13.8, Quat::from_rotation_x(PI), Vec3::new(wide * 0.94, 22.0, wide * 0.94), hex(0x7d6a57));
    for n in 0..11 {
        let turn = n as f32 * TAU / 11.0;
        rig.turned(Rock, spot(turn, 11.5) - Vec3::Y * (5.0 + (n * 5 % 4) as f32), Quat::from_rotation_y(turn * 3.0), Vec3::new(8.0, 9.0, 7.0), hex([0x8f7a62, 0x7a6552][n % 2]));
    }
    // 탑을 도는 길과, 갈라질 자리를 미리 알려 주는 돌 테
    for (far, count, size) in [(9.0, 30, [1.7, 1.2]), (CORE - 0.7, 44, [1.9, 0.8])] {
        for n in 0..count {
            let turn = n as f32 * TAU / count as f32;
            let luck = (n * 7 % 5) as f32 * 0.05;
            rig.turned(Box, spot(turn, far + luck) + Vec3::Y * 0.02, Quat::from_rotation_y(turn + FRAC_PI_2 + luck - 0.1), Vec3::new(size[0], 0.05, size[1]), hex([0xd8c9a8, 0xc9b894, 0xe2d6ba][n % 3]));
        }
    }
    rig.material = GRASS;
    for n in 0..26 {
        let at = spot(n as f32 * 2.4, 4.6 + (n * 7 % 10) as f32 * 0.95);
        rig.turned(Petal, at + Vec3::Y * 0.12, Quat::from_rotation_y(n as f32), Vec3::splat(0.55), hex(PETALS[n % 3]));
    }

    // 무너진 풍차. 창과 버팀벽이 네 쪽으로 난다.
    let [thick, high] = TOWER;
    rig.material = BRICK;
    rig.part(Cylinder, [0.0, high / 2.0, 0.0], [thick * 2.0, high, thick * 2.0], WALL);
    rig.material = STONE;
    for (y, grow) in [(0.3, 0.7), (6.6, 0.3), (high, 0.8)] {
        rig.part(Cylinder, [0.0, y, 0.0], [thick * 2.0 + grow, 0.6, thick * 2.0 + grow], TRIM);
    }
    for n in 0..4 {
        let turn = Quat::from_rotation_y(n as f32 * FRAC_PI_2 + 0.4);
        gothic::window(out, center + turn * Vec3::Z * (thick - 0.05) + Vec3::Y * 4.0, turn, [1.1, 2.6], TRIM, Some(hex(0xffd98a)));
        let side = turn * Quat::from_rotation_y(PI / 4.0);
        gothic::pillar(out, center + side * Vec3::Z * (thick - 0.1), side, 8.5, false, TRIM);
    }
    gothic::roof(out, center + Vec3::Y * (high + 1.6), thick * 1.7, 6.0, SLATE);
    // 한쪽이 무너진 꼭대기의 벽
    let mut rig = Rig { material: BRICK, ..Rig::new(out, center, Quat::IDENTITY) };
    for n in (0..12).filter(|n| !(3..6).contains(n)) {
        let turn = n as f32 * TAU / 12.0;
        rig.turned(Box, spot(turn, thick - 0.3) + Vec3::Y * (high + 0.9 + (n % 3) as f32 * 0.25), Quat::from_rotation_y(turn), Vec3::new(0.6, 1.8, 1.5), hex(WALL));
    }

    let [far, top, half] = DECK;
    for (n, turn) in DECKS.into_iter().enumerate() {
        let mut rig = Rig { material: STONE, ..Rig::new(out, center + spot(turn, far) + Vec3::Y * top, Quat::IDENTITY) };
        let wide = half * 2.0;
        rig.part(Box, [0.0, -0.2, 0.0], [wide, 0.4, wide], TRIM);
        rig.part(Box, [0.0, -0.7, 0.0], [wide * 0.86, 0.6, wide * 0.86], 0xb8a688);
        rig.turned(Cone, Vec3::NEG_Y * 2.3, Quat::from_rotation_x(PI), Vec3::new(wide * 0.8, 2.6, wide * 0.8), hex(0x7d6a57));
        rig.material = GRASS;
        for i in 0..4 {
            let corner = Quat::from_rotation_y(i as f32 * FRAC_PI_2) * Vec3::new(half - 0.2, -0.25, half - 0.2);
            rig.turned(Bush, corner, Quat::from_rotation_y(i as f32), Vec3::new(0.9, 0.7, 0.9), hex(LEAVES[(i + n) % 3]));
        }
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
            let mut rig = Rig { material: TERRAIN, ..Rig::new(out, b.center + Vec3::Y * b.half.y + shake, b.rot * Quat::from_rotation_z(piece.part * 0.5)) };
            let size = b.half * 2.0;
            rig.part(Box, [0.0, -0.45, 0.0], [size.x, 0.9, size.z], THEME.floor.1);
            rig.material = STONE;
            rig.part(Box, [0.0, -1.7, 0.0], [size.x * 0.97, 1.8, size.z * 0.97], 0x9a8468);
            rig.turned(Rock, Vec3::new(-0.5, -4.0, 0.0), Quat::from_rotation_y((n * 2 + k) as f32), Vec3::new(size.x * 0.9, 6.0, size.z * 0.8), hex([0x8f7a62, 0x7a6552][k % 2]));
            // 땅의 끝을 알리는 낮은 돌담과 덤불
            for i in 0..5 {
                let z = (i as f32 - 2.0) * size.z / 5.0;
                let tall = 0.5 + ((n * 3 + i * 5 + k) % 4) as f32 * 0.14;
                rig.material = BRICK;
                rig.part(Box, [b.half.x + 0.15, tall / 2.0 - 0.1, z], [0.7, tall, size.z / 5.0 - 0.15], WALL);
                if i % 2 == 0 {
                    rig.material = GRASS;
                    rig.turned(Bush, Vec3::new(b.half.x - 0.3, -0.1, z + 0.6), Quat::from_rotation_y(i as f32), Vec3::splat(0.9), hex(LEAVES[(i + n) % 3]));
                }
            }
            rig.material = GRASS;
            for i in 0..4 {
                rig.turned(Petal, Vec3::new((i * 7 % 5) as f32 - 2.0, 0.12, (i * 5 % 7) as f32 - 3.0), Quat::from_rotation_y(i as f32), Vec3::splat(0.55), hex(PETALS[(i + n) % 3]));
            }
            // 무너질 땅은 붉은 금으로 미리 알린다.
            if piece.shakes() {
                rig.material = GLOW;
                for i in 0..4 {
                    rig.turned(Box, Vec3::new(i as f32 * 2.4 - 3.6, 0.05, ((i * 5 + n) % 4) as f32 - 1.5), Quat::from_rotation_y(i as f32 * 1.3 + n as f32), Vec3::new(2.6, 0.03, 0.16), hex(crate::fx::DANGER));
                }
            }
        }
    }
    let [far, long, half] = SAIL;
    for (n, piece) in sails.iter().enumerate() {
        for b in piece.boxes(&world.level) {
            let mut rig = Rig { material: WOOD, ..Rig::new(out, b.center + Vec3::Y * b.half.y, b.rot) };
            for i in 0..7 {
                rig.part(Box, [(i as f32 - 3.0) * long * 2.0 / 7.0, -0.09, 0.0], [long * 2.0 / 7.0 - 0.08, 0.18, half * 2.0], [0xc98f4e, 0xbd8245][i % 2]);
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
