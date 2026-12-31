//! 팔랑의 바람 언덕. 무너진 둥근 성소의 한가운데에 남은 바닥과 풍차, 회오리가 앗아 가는 바깥 고리와 내려오는 날개.

use glam::{Quat, Vec3};
use sim::World;
use sim::arena::{LEE, Piece};
use sim::castle::Place;
use sim::garden::hill::{CORE, DECK, DECKS, RIM, SAIL, TOWER, spot};
use sim::level::Level;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::mill::timber;
use super::{PETALS, THEME};
use crate::dressing::gothic;
use crate::devices;
use crate::forms::tinted;
use crate::fx;
use crate::models::{Rig, hex, instance, random};
use crate::render::{BRICK, Instance, PLAIN, RUNE, STONE};
use crate::shapes::Shape::*;
use crate::theatre::stone;

const WALL: u32 = 0x868c90;
const TRIM: u32 = 0xb4b8ba;
const SLATE: u32 = 0x3e444c;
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
        // 멀리서도 오를 곳이 보이게 깃대를 세운다.
        let at = center + spot(turn, far) + Vec3::Y * top;
        let size = Vec3::new(half / 2.6, 1.0, half / 2.6);
        stone(out, HillDeck, at, Quat::IDENTITY, size);
        out.push(instance(HillPennon, at, Quat::IDENTITY, size, hex(PETALS[n]).extend(1.0), PLAIN));
    }
}

/// 틱마다 움직이는 것: 바깥 고리와 풍차 날개, 고리가 사라진 자리를 도는 바람.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32) {
    let Some((center, floor)) = world.level.floor.as_ref().and_then(|f| Some((f.stage.center?, f))) else { return };
    let room = floor.room(center);
    if !world.players.iter().flatten().any(|p| floor.room(p.pos) == room) {
        return;
    }
    let lost = ring(out, world, center, time, true);
    let [far, long, half] = SAIL;
    for piece in floor.stage.pieces.iter().filter(|p| p.phases.start > 0) {
        for b in piece.boxes(&world.level) {
            let top = b.center + Vec3::Y * b.half.y;
            timber(out, HillSail, top, b.rot, Vec3::new(long / 4.6, 1.0, half / 2.2));
            // 탑의 꼭대기에서 날개를 매단 사슬. 화면을 가리지 않게 날개마다 하나다.
            let nail = (center - top).with_y(0.0).normalize_or(Vec3::X) * (far - TOWER[0]) + Vec3::Y * (TOWER[1] - 0.6 - top.y + center.y);
            // 이야기의 화면은 낮아서 사슬이 말하는 얼굴을 가로지른다.
            if world.cinema(1.0).is_none() {
                devices::cord(out, CordChain, top - b.rot * Vec3::X * (long - 0.3), top + nail, 0.8);
            }
        }
    }
    // 고리가 떨어진 자리에는 회오리가 돈다. 떨어져도 이 바람이 돌려보낸다.
    if lost > 0.0 {
        // 가는 자락들을 서로 겹쳐 휘어, 언덕을 감아 도는 긴 바람 줄기로 잇는다.
        for n in 0..96 {
            let (band, step) = (n / 12, (n % 12) as f32);
            let far = CORE + 2.0 + (band * 5 % 8) as f32 * 0.9;
            let turn = time * (0.45 + (band % 3) as f32 * 0.1) + band as f32 * 2.4 + step * 1.3 / far;
            let at = center + spot(turn, far) - Vec3::Y * (2.6 + (band * 3 % 8) as f32 * 0.6);
            let bright = 0.5 * ((step + 1.0) / 12.0 * PI).sin().max(0.1);
            fx::trail(out, at, spot(turn + FRAC_PI_2, 1.0), (0.26, 4.2), (hex(0xbfe9d8), bright * lost), band as u32 * 17);
        }
        for n in 0..24 {
            let seed = n as f32 * 0.618;
            let turn = time * (0.5 + (n % 5) as f32 * 0.09) + seed * TAU;
            let at = center + spot(turn, CORE + 2.5 + (seed * 5.3).fract() * (RIM - CORE)) - Vec3::Y * (2.6 + (seed * 9.7).fract() * 5.0);
            out.push(instance(WindLeaf, at, Quat::from_rotation_y(turn * 3.0) * Quat::from_rotation_x(time * 4.0 + seed), Vec3::splat(0.6 * lost), hex(super::DEAD[n % 2]).extend(1.0), PLAIN));
        }
    }
}

/// 곧 떨어질 조각이 떠는 만큼.
pub fn shaken(piece: &Piece, n: usize, time: f32) -> Vec3 {
    if piece.shakes() { Vec3::new((time * 71.0 + n as f32).sin(), (time * 93.0).sin(), (time * 83.0).cos()) * 0.07 } else { Vec3::ZERO }
}

/// 여덟 조각으로 떨어지는 바깥 고리. `rocks`가 아니면 너새의 무대라, 돌은 `roof::crown`이 그리고 여기서는 무너질 자리의 금만 긋는다. 가장 많이 떨어진 조각의 정도(0~1)를 돌려준다.
pub fn ring(out: &mut Vec<Instance>, world: &World, center: Vec3, time: f32, rocks: bool) -> f32 {
    let ring: Vec<&Piece> = world.level.floor.iter().flat_map(|f| &f.stage.pieces).filter(|p| p.phases.start == 0).collect();
    for (n, piece) in ring.iter().enumerate().filter(|(_, p)| p.part < 1.0) {
        // 떨어지기 전에 떨고, 떨어지며 기운다.
        let shake = shaken(piece, n, time);
        for (k, b) in piece.boxes(&world.level).enumerate() {
            let mut rig = Rig { material: STONE, ..Rig::new(out, b.center + Vec3::Y * b.half.y + shake, b.rot * Quat::from_rotation_z(piece.part * 0.5)) };
            let (size, far) = (b.half * 2.0, (b.center - center).with_y(0.0).length());
            if !rocks {
                fx::crack(rig.out, rig.at, rig.rot, b.half, far, piece.strain());
                continue;
            }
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
                fx::doom(rig.out, rig.at, rig.rot, b.half, far);
            }
        }
    }
    ring.iter().map(|p| p.part).fold(0.0, f32::max)
}

/// 바람을 피할 수 있는 풍차 뒤의 자리. 바람에는 없는 따스한 빛이 고이고 먼지가 가만히 떠오른다. 날려 온 잎은 막히는 자리의 가를 따라 쌓인다.
pub fn lee(out: &mut Vec<Instance>, center: Vec3, wind: Vec3, time: f32) {
    let turn = Quat::from_rotation_arc(Vec3::X, wind);
    let (near, wide) = (TOWER[0], TOWER[0] + 0.4);
    let middle = center + turn * Vec3::X * (near + LEE) / 2.0;
    let warm = hex(0xe8b060);
    fx::light(out, Box, middle + Vec3::Y * 0.12, turn, Vec3::new(LEE - near + 3.0, 0.01, wide * 2.6), (warm, 0.55), (RUNE, tinted(3, 0, 0.0)));
    for n in 0..3 {
        devices::motes(out, center + turn * Vec3::X * (near + 1.8 + n as f32 * 2.6), 2.4, warm, time * 0.5, 70 + n, 6);
    }
    for n in 0..72 {
        let side = if n % 2 == 0 { wide } else { -wide };
        let at = Vec3::new(near - 1.0 + random(n + 40) * (LEE - near + 1.0), 0.05 + 0.06 * random(n + 200), side + (random(n + 80) - 0.5) * 0.7);
        let lie = Quat::from_rotation_y(n as f32 * 1.7) * Quat::from_rotation_x((random(n + 120) - 0.5) * 0.6);
        out.push(instance(WindLeaf, center + turn * at, lie, Vec3::new(0.55, 0.25, 0.55), hex(super::DEAD[n as usize / 2 % 2]).extend(1.0), PLAIN));
    }
}
