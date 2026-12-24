//! 수정 온실의 장식과 보스 반짝.

use glam::{Mat4, Quat, Vec3};
use sim::boss::{Boss, Hazard, Prop, PropKind, RING_WIDTH};
use sim::crystal::floor::{CURTAIN, FALLS, GLASS, MOON, RAIN, ROSE, SPANS, STAGE, UNDER, YARD, at};
use sim::crystal::{BITE, MIRROR_STOP, act, sweep};
use sim::level::Level;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::dressing::gothic;
use crate::{fx, golem};
use crate::models::{Rig, Theme, hex, random};
use crate::rooms::dress;
use crate::render::{BRICK, CRYSTAL, GLOW, Instance, LUCENT, PLAIN, STONE};
use crate::shapes::Shape::{self, *};

pub const THEME: Theme = Theme {
    floor: (STONE, 0x8fb2ad),
    wall: (BRICK, 0xd69c68),
    hedge: (STONE, 0x567f82),
    trim: 0xdab69a,
    cloths: [0x2f7a80, 0x8c2f50, 0x55488c, 0x9c5a72, 0x3a6a8c],
    green: false,
};

/// 보스의 수정과 나비
const GEMS: [u32; 4] = [0x6ff0e6, 0xff8fd0, 0xa98bff, 0x7fd4ff];
/// 장식의 수정. 대시로 깨는 하늘빛 수정과 헷갈리지 않게 보랏빛이다.
const GEODES: [u32; 4] = [0x9a84d8, 0xc583b0, 0x7f86cc, 0x8c6cc4];
const VELVET: [u32; 3] = [0x1f6468, 0x742a48, 0x3f3878];

/// `assets/dressing/conservatory.py`가 `REACH`로 찍어 주는 부품의 본래 크기.
fn reach(shape: Shape) -> Vec3 {
    let [x, y, z] = match shape {
        Drape => [0.765, 3.549, 0.266],
        CurtainRod => [4.070, 0.440, 0.313],
        Tassel => [0.455, 1.022, 0.487],
        SunRelief => [2.700, 0.090, 2.700],
        MoonRelief => [2.450, 0.085, 2.450],
        RoseInlay => [4.600, 0.046, 4.600],
        LilyPads => [1.049, 0.295, 0.931],
        Kerb => [0.992, 0.055, 0.130],
        Jamb => [0.270, 3.000, 0.315],
        LionSpout => [0.810, 1.681, 0.608],
        Foam => [1.178, 0.587, 0.808],
        Geode => [0.678, 1.299, 0.523],
        Shard => [0.481, 0.500, 0.489],
        Climber => [0.477, 3.259, 0.255],
        GreatRose => [0.989, 0.944, 0.606],
        Briar => [0.615, 4.009, 0.568],
        WallTuft => [0.657, 0.567, 0.535],
        Fanlight => [6.740, 5.312, 0.220],
        FanlightGlass => [5.400, 4.140, 0.000],
        Cresting => [1.800, 0.640, 0.035],
        Bracket => [0.050, 0.540, 0.454],
        LookingFrame => [1.347, 2.285, 0.256],
        LookingFoot => [0.681, 0.361, 0.374],
        Wing => [0.460, 0.036, 0.460],
        WaterRibbon => [0.150, 5.000, 0.335],
        TurfFringe => [0.935, 0.559, 0.130],
        Coping => [0.968, 0.429, 0.084],
        _ => unreachable!("온실의 부품이 아니다"),
    };
    Vec3::new(x, y, z)
}

/// 온실의 부품을 본래 크기의 `size`배로 놓는다.
pub fn piece(rig: &mut Rig, shape: Shape, at: Vec3, turn: Quat, size: Vec3, tint: Vec3) {
    rig.turned(shape, at, turn, reach(shape) * size, tint);
}

/// 바위를 쪼개고 자란 수정 무리.
fn gems(rig: &mut Rig, at: Vec3, size: f32, seed: u32) {
    // 같은 무리라도 뒤집고 키를 달리해 되풀이로 보이지 않게 한다.
    let own = random(at.x.abs() as u32 * 31 + at.y.abs() as u32 * 7 + seed);
    let (flip, tall) = (if own < 0.5 { -1.0 } else { 1.0 }, 0.75 + (own * 7.0).fract() * 0.6);
    piece(rig, Geode, at, Quat::from_rotation_y((random(seed) - 0.5) * 1.6), Vec3::new(flip, tall, 1.0) * size * 1.1, hex(GEODES[seed as usize % 4]));
    rig.out.last_mut().expect("방금 넣었다").form = LUCENT;
}

/// 벽 너머로 고개를 내민 커다란 장미. `face`는 앞을 돌린 각도고, 줄기는 마디를 이어 `long`만큼 내린다.
fn bloom(rig: &mut Rig, at: Vec3, face: f32, size: f32, long: f32, color: u32) {
    // 마디 하나는 4m다.
    let thick = size * 0.42;
    let count = (long / thick / 4.0).ceil();
    for i in 0..count as u32 {
        let foot = at - Vec3::Y * i as f32 * thick * 4.0 - Quat::from_rotation_y(face) * Vec3::Z * 0.3 * size;
        piece(rig, Briar, foot, Quat::from_rotation_y(at.x + i as f32), Vec3::splat(thick), Vec3::ONE);
    }
    piece(rig, GreatRose, at, Quat::from_rotation_y(face) * Quat::from_rotation_x(0.25) * Quat::from_rotation_z(at.x), Vec3::splat(size), hex(color) * 1.7);
}

/// 벽에 난 뾰족창. `at`은 벽 겉면에서 유리의 가운데다.
fn window(rig: &mut Rig, at: Vec3, size: [f32; 2], color: u32) {
    gothic::window(rig.out, rig.at + rig.rot * (at - Vec3::Z * 0.06), rig.rot, size, 0xe4ecf4, Some(hex(color)));
}

/// 벽을 타고 `long`만큼 내려온 담쟁이
fn vine(rig: &mut Rig, top: Vec3, long: f32) {
    let count = (long / 3.0).round();
    for i in 0..count as u32 {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        piece(rig, Climber, top - Vec3::Y * long / count * i as f32, Quat::IDENTITY, Vec3::new(side, long / count / 3.0, 1.0), Vec3::ONE);
    }
}

/// 물길 가에 두른 돌. `from`에서 `to`까지다.
fn kerbs(rig: &mut Rig, from: Vec3, to: Vec3) {
    let way = to - from;
    let count = (way.length() / 2.0).round().max(1.0);
    let turn = Quat::from_rotation_arc(Vec3::X, way.normalize());
    for i in 0..count as u32 {
        piece(rig, Kerb, from + way * (i as f32 + 0.5) / count, turn, Vec3::new(way.length() / count / 2.0, 1.0, 1.0), Vec3::ONE);
    }
}

const PANES: [u32; 3] = [0x3c9aa0, 0x4c78a0, 0xc08a48];
const BLOOMS: [u32; 4] = [0x9c3048, 0x6e4c94, 0xb06a80, 0x7c2440];
/// 물은 어두워야 과일과 수정 스위치보다 먼저 눈에 띄지 않는다.
const WATER: u32 = 0x24646e;

pub fn decor(out: &mut Vec<Instance>, level: &Level) {
    dress(out, level, &THEME);
    let floor = level.floor.as_ref().expect("성의 층이다");
    let mut rig = Rig::new(out, Vec3::ZERO, Quat::IDENTITY);
    // 북쪽 벽의 겉면에서 유리를 띄운 자리
    let back = |room: usize| level.deep(room)[0] + 0.06;
    // 앞마당과 무대: 북쪽 벽의 유리창과 벽 너머의 유리 지붕
    for (n, room) in [YARD, STAGE].into_iter().enumerate() {
        let [left, right] = SPANS[room];
        let Some(wall) = gothic::north_wall(level, SPANS[room]) else { continue };
        let (z, top) = (back(room), wall.center.y + wall.half.y);
        let wide = (right - left) / 2.0;
        let count = (wide * 2.0 / 7.0) as u32;
        for i in 0..count {
            let x = left + wide * 2.0 * (i as f32 + 0.5) / count as f32;
            let hidden = floor.passages.iter().flat_map(|p| p.ends).any(|(e, _)| (e.x - x).abs() < 3.4 && e.y < 13.0) || floor.doors.iter().any(|d| (d.pos.x - x).abs() < 3.0);
            // 벽에 붙은 단이 가로지르면 창이 두 동강 나 보인다.
            let crossed = level.blocks.iter().any(|b| b.look == sim::level::Look::Prop && b.center.y > 1.0 && (b.center.x - x).abs() < b.half.x + 1.6 && (b.center.z - z - 0.5).abs() < b.half.z);
            if !hidden && !crossed {
                window(&mut rig, Vec3::new(x, top * 0.54, z), [2.4, top * 0.46], PANES[(n + i as usize) % 3]);
            }
            bloom(&mut rig, Vec3::new(x + 3.0, top + 1.4 + random(i + 90) * 2.2, z - 2.6), 0.0, 1.7 + random(i + 50) * 0.8, 3.0, BLOOMS[(n + i as usize) % 4]);
        }
        // 벽 너머로 솟은 온실 지붕의 쇠살과 유리
        let fans = (wide / 11.0).round().max(1.0);
        for i in 0..fans as u32 {
            let half = wide / fans;
            let at = Vec3::new(left + half * (i as f32 * 2.0 + 1.0), top - 0.6, z - 6.0);
            piece(&mut rig, Fanlight, at, Quat::IDENTITY, Vec3::splat(half / 6.4), Vec3::ONE);
            rig.material = GLOW;
            piece(&mut rig, FanlightGlass, at, Quat::IDENTITY, Vec3::splat(half / 6.4), hex(0x4a7f8c));
            rig.material = PLAIN;
        }
    }
    let [west, east] = SPANS[YARD];
    let count = ((east - west) / 3.6).round();
    let step = (east - west) / count;
    for i in 0..count as u32 {
        piece(&mut rig, Cresting, Vec3::new(west + (i as f32 + 0.5) * step, 0.8, level.deep(YARD)[1] + 0.4), Quat::IDENTITY, Vec3::new(step / 3.6, 1.0, 1.0), Vec3::ONE);
    }
    for (n, x) in [11.0, 27.5, 64.0, 78.0, 106.0].into_iter().enumerate() {
        gems(&mut rig, at(YARD, x, 0.0, back(YARD) + 0.74), 1.1, n as u32);
        vine(&mut rig, at(YARD, x + 1.6, 13.0, back(YARD) - 0.01), 6.0);
    }

    // 계단 폭포: 단마다 떨어지는 물과 양옆의 꽃
    for (n, (z, high, low)) in [(-58.0, 30.0, 27.0), (-46.0, 27.0, 24.0), (-28.0, 24.0, 20.0), (-8.0, 20.0, 0.0)].into_iter().enumerate() {
        for (x, wide) in [(4.0, 4.0), (14.0, 6.0), (24.0, 4.0f32)] {
            rig.material = GLOW;
            rig.turned(Box, at(FALLS, x, (high + low) / 2.0, z + 0.08), Quat::IDENTITY, Vec3::new(wide, high - low, 0.1), hex(WATER));
            // 물줄기가 지나온 얕은 물길
            rig.turned(Box, at(FALLS, x, high + 0.03, z - 4.0), Quat::IDENTITY, Vec3::new(wide, 0.05, 8.0), hex(WATER));
            for i in 0..(wide / 2.0) as u32 {
                let side = if (i + n as u32) % 2 == 0 { 1.0 } else { -1.0 };
                piece(&mut rig, Foam, at(FALLS, x - wide / 2.0 + 1.0 + i as f32 * 2.0, low, z + 0.15), Quat::IDENTITY, Vec3::new(side, 1.0, 1.0), hex(0xe8f6f8));
            }
            rig.material = PLAIN;
            for side in [-1.0, 1.0] {
                let edge = x + side * (wide / 2.0 + 0.1);
                kerbs(&mut rig, at(FALLS, edge, high, z - 8.0), at(FALLS, edge, high, z));
                // 돌기둥은 디딜 턱으로 보이지 않게 윗면보다 낮게 끝나고, 비탈진 머리를 인다.
                let count = ((high - low - 1.4) / 3.0).round();
                let tall = (high - low - 1.4) / count;
                for i in 0..count as u32 {
                    piece(&mut rig, Jamb, at(FALLS, edge + side * 0.1, low + tall * i as f32, z), Quat::IDENTITY, Vec3::new(1.0, tall / 3.0, 1.0), Vec3::ONE);
                }
                rig.turned(ButtressHead, at(FALLS, edge + side * 0.1, high - 1.4, z), Quat::IDENTITY, Vec3::new(0.7, 0.28, 0.45), hex(0xe4ecf4));
            }
        }
    }
    let lean = Quat::from_rotation_x((16.0f32 / 40.0).atan());
    for x in [9.0, 19.0] {
        rig.material = GLOW;
        rig.turned(Box, at(FALLS, x, 8.06, 40.0), lean, Vec3::new(2.6, 0.08, 43.0), hex(WATER));
        rig.material = PLAIN;
        for side in [-1.4, 1.4] {
            let middle = at(FALLS, x + side, 8.02, 40.0);
            kerbs(&mut rig, middle - lean * Vec3::Z * 21.4, middle + lean * Vec3::Z * 21.4);
        }
    }
    rig.material = GLOW;
    rig.turned(Cylinder, at(FALLS, 6.5, 0.03, 71.0), Quat::IDENTITY, Vec3::new(9.0, 0.05, 11.0), hex(WATER));
    rig.material = PLAIN;
    let rim = |i: u32| {
        let (sin, cos) = (i as f32 * TAU / 16.0).sin_cos();
        at(FALLS, 6.5 + cos * 4.55, 0.0, 71.0 + sin * 5.55)
    };
    (0..16).for_each(|i| kerbs(&mut rig, rim(i), rim(i + 1)));
    // 새싹이 있는 동북쪽은 비운다.
    for i in 0..6 {
        let (sin, cos) = (i as f32 * TAU / 7.0).sin_cos();
        piece(&mut rig, LilyPads, at(FALLS, 6.5 + cos * 2.9, 0.05, 71.0 + sin * 3.8), Quat::from_rotation_y(i as f32 * 2.1), Vec3::splat(1.0 + random(i + 8) * 0.35), Vec3::ONE);
    }
    for (n, (z, y)) in [(-74.0, 30.0), (-62.0, 30.0), (-50.0, 27.0), (-37.0, 24.0), (-14.0, 20.0), (12.0, 16.0), (75.0, 0.0)].into_iter().enumerate() {
        for x in [1.2, 26.8] {
            if n < 6 || x > 20.0 {
                gems(&mut rig, at(FALLS, x, y, z), 1.3, n as u32 + x as u32);
            }
        }
    }
    for i in 0..6 {
        bloom(&mut rig, at(FALLS, 2.0 + i as f32 * 4.8, 40.0 + (i % 2) as f32 * 2.0, -81.0), 0.0, 2.3, 3.0, BLOOMS[i % 4]);
    }

    // 커튼 회랑: 두 층의 긴 창과 창마다 드리운 비단
    let long = |room: usize| SPANS[room][1] - SPANS[room][0];
    for i in 0..(long(CURTAIN) / 10.0) as usize {
        let x = 5.0 + i as f32 * 10.0;
        for (y, tall) in [(5.4, 4.4), (20.0, 7.0)] {
            // 문과 거친 벽과 높은 화단은 비켜 간다.
            if (130.0..140.0).contains(&x) || y > 10.0 && (58.0..72.0).contains(&x) || (x < 12.0 && y > 10.0) {
                continue;
            }
            window(&mut rig, at(CURTAIN, x, y, back(CURTAIN)), [3.4, tall], PANES[i % 3]);
            let (top, long) = (y + tall / 2.0 + 1.6, tall + 2.3);
            piece(&mut rig, CurtainRod, at(CURTAIN, x, top, back(CURTAIN) - 0.06), Quat::IDENTITY, Vec3::new(1.0, 1.0, 2.0), Vec3::ONE);
            for side in [1.0, -1.0] {
                // 오른쪽 폭은 왼쪽을 뒤집은 것이다.
                piece(&mut rig, Drape, at(CURTAIN, x - side * 2.45, top - long / 2.0, back(CURTAIN) + 0.22), Quat::IDENTITY, Vec3::new(side, long / 7.0, 1.0), hex(VELVET[i % 3]) * 3.4);
                piece(&mut rig, Tassel, at(CURTAIN, x - side * 2.9, top - long * 0.72, back(CURTAIN) + 0.2), Quat::IDENTITY, Vec3::new(side, 1.0, 1.0), Vec3::ONE);
            }
        }
    }

    // 네 유리 갱: 높은 창과 벽을 오르는 꽃덩굴
    for (n, y) in [6.0, 17.5, 30.0, 42.5].into_iter().enumerate() {
        for (i, x) in [5.0, 12.5, 20.0, 36.0, 43.5, 51.0].into_iter().enumerate() {
            window(&mut rig, at(GLASS, x, y, back(GLASS)), [2.6, 5.6], PANES[(n + i) % 3]);
        }
        for x in [1.4, 54.6] {
            gems(&mut rig, at(GLASS, x, 0.0, -3.6 + n as f32 * 2.0), 1.0 + random(n as u32) * 0.8, n as u32);
            vine(&mut rig, at(GLASS, x, y + 5.0, back(GLASS) - 0.01), 8.0);
        }
    }
    // 달과 해의 집: 바닥에 놓인 해와 달
    for (x, z, shape) in [(7.0, 4.5, SunRelief), (23.0, -6.0, MoonRelief), (27.9, 20.2, SunRelief), (52.8, 8.2, MoonRelief)] {
        piece(&mut rig, shape, at(MOON, x, 0.0, z), Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    }
    for b in level.blocks.iter().filter(|b| b.look == sim::level::Look::Prop && b.center.y == 1.5 && (SPANS[MOON][0]..SPANS[MOON][1]).contains(&b.center.x)) {
        // 위에서 보이는 벽머리의 이끼와 꽃
        let (long, along) = if b.half.x > b.half.z { (b.half.x, Quat::IDENTITY) } else { (b.half.z, Quat::from_rotation_y(FRAC_PI_2)) };
        for i in 0..(long * 2.0 / 2.4) as u32 {
            let seed = i + (b.center.x + b.center.z * 7.0).abs() as u32 * 8;
            let far = -long + 1.0 + i as f32 * 2.4 + random(seed) * 0.8;
            piece(&mut rig, WallTuft, b.center + along * Vec3::X * far + Vec3::Y * b.half.y, along, Vec3::splat(0.75 + random(seed + 50) * 0.5), Vec3::ONE);
        }
    }

    // 바닥 밑의 바닥: 내려갈수록 창이 줄고 수정이 자란다.
    for (n, y) in [39.0, 33.0, 27.0, 21.0, 15.0, 9.0, 3.0].into_iter().enumerate() {
        for i in 0..(long(UNDER) / 10.0) as usize {
            let x = 5.0 + i as f32 * 10.0;
            if n < 3 && (n > 0 || i > 0) {
                window(&mut rig, at(UNDER, x, y - 0.4, back(UNDER)), [3.0, 2.2], PANES[(n + i) % 3]);
            } else if n >= 3 && (n < 6 || i != 7) && (n + i) % 2 == 0 {
                gems(&mut rig, at(UNDER, x + 3.0, y - 2.9, back(UNDER) + 0.64), 0.5 + n as f32 * 0.14, (i + n) as u32);
            }
        }
    }
    rig.material = GLOW;
    rig.part(Box, at(UNDER, 43.0, 0.03, -3.0).to_array(), [46.0, 0.05, 2.6], WATER);
    rig.material = PLAIN;
    for z in [-4.4, -1.6] {
        kerbs(&mut rig, at(UNDER, 20.0, 0.0, z), at(UNDER, 66.0, 0.0, z));
    }

    // 빗물 수로: 양옆의 물길과 벽을 타고 내리는 물, 스테인드글라스
    let [_, edge] = level.deep(RAIN);
    for i in 0..(long(RAIN) / 14.0) as usize {
        let x = 7.0 + i as f32 * 14.0;
        for side in [-1.0f32, 1.0] {
            let turn = Quat::from_rotation_y(if side > 0.0 { PI } else { 0.0 });
            let mut wall = Rig::new(rig.out, at(RAIN, x, 6.4, side * (edge - 0.06)), turn);
            window(&mut wall, Vec3::NEG_Y * 0.4, [3.6, 4.6], PANES[i % 3]);
            piece(&mut wall, LionSpout, Vec3::new(5.0, -1.3, 0.0), Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
            wall.material = GLOW;
            // 입에서 바닥의 물길까지. 옆의 것과 갈래가 다르게 뒤집는다.
            let flip = if (i as f32 + side) as i32 % 2 == 0 { 1.0 } else { -1.0 };
            piece(&mut wall, WaterRibbon, Vec3::new(5.0, -1.36, 0.56), Quat::IDENTITY, Vec3::new(flip, 1.0, 1.0), hex(0x9cc4cc));
            piece(&mut wall, Foam, Vec3::new(5.0, -6.4, 0.84), Quat::IDENTITY, Vec3::new(flip * 0.42, 0.45, 0.42), hex(0xc4dce0));
        }
    }
    // 구덩이에서 끊긴 바닥마다
    for b in level.blocks.iter().filter(|b| b.look == sim::level::Look::Floor && (SPANS[RAIN][0]..SPANS[RAIN][1]).contains(&b.center.x)) {
        let [west, east] = [-1.0, 1.0].map(|side| b.center.x + side * b.half.z - SPANS[RAIN][0]);
        for side in [-1.0, 1.0] {
            rig.material = GLOW;
            rig.part(Box, at(RAIN, (west + east) / 2.0, 0.04, side * (edge - 0.6)).to_array(), [east - west, 0.06, 1.0], WATER);
            rig.material = PLAIN;
            kerbs(&mut rig, at(RAIN, west, 0.0, side * (edge - 1.2)), at(RAIN, east, 0.0, side * (edge - 1.2)));
        }
    }

    // 장미 다리: 다리 양옆으로 솟은 커다란 장미와 가시덩굴
    for i in 0..16 {
        let x = 14.0 + i as f32 * 9.6;
        // 뒤에서 따라가는 앞쪽 것은 화면을 가리지 않게 작고 높다.
        let near = x < 105.0;
        let high = if near { 15.0 + x.min(56.0) * 0.32 } else { 26.0 };
        let size = if near { 1.4 } else { 2.4 } + random(i as u32) * 0.8;
        bloom(&mut rig, at(ROSE, x, high + random(i as u32 + 30) * 4.0, -6.0), if near { -1.1 } else { 0.0 }, size, high + 6.0, [0x9c3048, 0xb06a80, 0x7c2440][i % 3]);
        // 남쪽 것은 옆에서 볼 때 길을 가리지 않게 다리보다 낮다.
        if near {
            bloom(&mut rig, at(ROSE, x + 5.0, high - 2.0 + random(i as u32 + 60) * 3.0, 10.5), -1.9, size + 0.5, high + 4.0, [0xb06a80, 0x9c3048][i % 2]);
        }
        if [[62.0, 98.0], [112.0, 146.0]].iter().any(|s| (s[0]..s[1]).contains(&(x + 4.0))) {
            bloom(&mut rig, at(ROSE, x + 4.0, 16.5 + random(i as u32 + 60) * 1.5, 5.4), -1.9, size * 0.8, 22.0, [0xb06a80, 0x9c3048][i % 2]);
        }
    }
    for i in 0..(long(ROSE) / 14.8) as usize {
        window(&mut rig, at(ROSE, 9.0 + i as f32 * 14.8, 28.5, back(ROSE)), [4.0, 6.0], PANES[i % 3]);
    }

    // 반짝의 무대: 꽃무늬 바닥과 줄지어 선 거울
    if let Some(boss) = &floor.boss {
        let home = boss.home.with_y(0.0);
        piece(&mut rig, RoseInlay, home, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
        for (x, size) in [(-5.4, 0.8), (0.0, 1.25), (5.4, 0.8)] {
            // 싸움에 서는 거울과 헷갈리지 않게 벽의 거울은 어둡고 빛나지 않는다.
            let at = home + Vec3::new(x, 1.0 + 2.6 * size, back(STAGE) + 0.29 - home.z);
            piece(&mut rig, LookingFrame, at, Quat::IDENTITY, Vec3::splat(1.2 * size), Vec3::ONE);
            rig.turned(Ball, at, Quat::IDENTITY, Vec3::new(2.4, 3.3, 0.3) * size, hex(0x4a5a74));
        }
    }
}

/// 떠다니는 꽃가루와 나비.
pub fn alive(out: &mut Vec<Instance>, time: f32) {
    let mut rig = Rig { material: GLOW, ..Rig::new(out, Vec3::ZERO, Quat::IDENTITY) };
    // 방마다 앞의 화면을 채울 만큼. 끝이 -3.6인 방은 옆에서 보아 길이 좁다.
    for (room, [west, east]) in SPANS.into_iter().enumerate() {
        let (high, low, count) = match room {
            FALLS => (44.0, -40.0, 60),
            GLASS | UNDER => (44.0, -3.6, 60),
            CURTAIN => (24.0, -3.6, 80),
            ROSE => (32.0, -5.0, 90),
            _ => (13.0, -6.0, 80),
        };
        let x = |far: f32| west + (east - west) * far;
        for i in 0..count {
            let seed = i + room as u32 * 400;
            let fall = room == RAIN;
            let rise = (time * if fall { 0.9 } else { 0.03 + random(seed) * 0.04 } + random(seed + 100)).fract();
            let z = if room == MOON || room == FALLS { low + random(seed + 200) * -2.0 * low } else { low + random(seed + 200) * 4.0 };
            let at = Vec3::new(x((i as f32 + 0.5) / count as f32) + (time * 0.6 + i as f32).sin() * 0.8, if fall { 1.0 - rise } else { rise } * high, z);
            let size = (rise * PI).sin() * (0.07 + random(seed + 300) * 0.09);
            // 수로에는 꽃가루 대신 새는 빗방울이 떨어진다.
            let shape = if fall { Vec3::new(0.05, 0.5, 0.05) } else { Vec3::splat(size) };
            rig.turned(Rock, at, Quat::from_rotation_y(time + i as f32), shape, hex(GEMS[i as usize % 4]) * 1.4);
        }
    }
    for i in 0..9 {
        let turn = time * 0.5 + i as f32 * 1.9;
        let at = Vec3::new(4.0 + i as f32 * 12.0 + turn.sin() * 2.2, 3.4 + (turn * 2.3).sin() * 0.7 + (i % 3) as f32, -5.2 + (turn * 0.7).cos());
        let way = Quat::from_rotation_y(turn.cos().atan2(0.4));
        for side in [-1.0, 1.0] {
            let flap = way * Quat::from_rotation_z(side * (0.3 + (time * 11.0 + i as f32).sin().abs() * 0.9));
            piece(&mut rig, Wing, at, flap, Vec3::new(side, 1.0, 1.0) * 0.75, hex(GEMS[i % 4]));
        }
    }
}

/// `at`을 가운데로 키우거나 줄인다.
fn scale(out: &mut [Instance], at: Vec3, size: f32) {
    let squeeze = Mat4::from_translation(at) * Mat4::from_scale(Vec3::splat(size.max(0.01))) * Mat4::from_translation(-at);
    out.iter_mut().for_each(|part| part.model = squeeze * part.model);
}

/// 보스가 만든 물건.
pub fn prop(out: &mut Vec<Instance>, p: &Prop, at: Vec3, time: f32, middle: f32) {
    let start = out.len();
    let ticks = p.ticks as f32;
    // 솟아나고, 저절로 사라지기 전에 줄어든다.
    let grown = (ticks / 14.0).min(1.0) * ((p.life as f32 - ticks) / 20.0).min(1.0);
    match p.kind {
        PropKind::Pillar if p.flung.is_some() => {
            let mut rig = Rig { material: GLOW, ..Rig::new(out, at, Quat::IDENTITY) };
            for i in 0..8 {
                let turn = Quat::from_rotation_y(i as f32 * TAU / 8.0 + time * 9.0) * Quat::from_rotation_z(i as f32 * 1.3);
                rig.turned(if i % 2 == 0 { GoldSplinter } else { Splinter }, turn * Vec3::X * 0.75, turn, Vec3::new(0.4, 1.0, 0.4), Vec3::splat(1.3));
            }
            fx::sprite(out, at, 4.0, (hex(golem::GOLD), 0.9), (0, 0.0, 0.0));
        }
        PropKind::Pillar => {
            // 방울에 맞을수록 낮아진다.
            let tall = 0.6 + p.hp * 0.08;
            let foot = at - Vec3::Y * p.size;
            let mut rig = Rig { material: CRYSTAL, ..Rig::new(out, foot, Quat::from_rotation_y(p.pos.x)) };
            rig.turned(Splinter, Vec3::Y * 1.25 * tall, Quat::IDENTITY, Vec3::new(1.25, 3.3 * tall, 1.25), Vec3::ONE);
            for i in 0..6 {
                let lean = Quat::from_rotation_y(i as f32 * TAU / 6.0) * Quat::from_rotation_x(0.42);
                let long = (1.5 + random(i + 7) * 0.8) * tall;
                rig.turned(Splinter, lean * Vec3::Y * long * 0.45 + lean * Vec3::Z * 0.25, lean, Vec3::new(0.66, long * 1.1, 0.66), Vec3::splat(0.8 + random(i) * 0.4));
            }
            if p.down > 0 {
                // 광선을 받아 빛이 차오른다. 다 차면 깨져 날아간다.
                let mut rig = Rig { material: GLOW, ..Rig::new(out, foot, Quat::IDENTITY) };
                rig.turned(GoldSplinter, Vec3::Y * 1.25 * tall, Quat::from_rotation_y(time * 6.0), Vec3::new(1.3, 3.45 * tall, 1.3), Vec3::splat(0.8 + p.down as f32 * 0.05));
            }
            scale(&mut out[start..], foot, grown);
        }
        PropKind::Mirror => {
            let foot = at.with_y(0.0);
            let stopped = p.down > 0;
            // 멈추면 고개를 숙이고, 다시 켜질 때가 가까우면 떨린다.
            let shake = if (1..60).contains(&p.down) { (time * 30.0).sin() * 0.05 } else { 0.0 };
            let lean = Quat::from_rotation_y(if p.pos.x > middle { -0.45 } else { 0.45 }) * Quat::from_rotation_z(shake) * Quat::from_rotation_x(if stopped { 0.35 } else { 0.0 });
            let mut rig = Rig::new(out, foot, lean);
            // 켜져 있으면 놋쇠 틀이 스스로 빛나고, 발치의 고리는 보스를 도는 고리와 같은 빛깔이다.
            rig.material = if stopped { PLAIN } else { GLOW };
            let gold = hex(if stopped { 0x8f86a0 } else { 0xfff0d0 }) * if stopped { 1.0 } else { 1.3 };
            piece(&mut rig, LookingFoot, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(1.2), gold);
            piece(&mut rig, LookingFrame, Vec3::Y * 1.72, Quat::IDENTITY, Vec3::splat(0.85), gold);
            rig.turned(Ball, Vec3::Y * 1.72, Quat::IDENTITY, Vec3::new(1.7, 2.32, 0.3), hex(0x4a4462));
            rig.material = GLOW;
            // 빛은 맞을수록 줄고, 멈춘 뒤에는 아래부터 다시 차오른다.
            let full = if stopped { 1.0 - (p.down as f32 / MIRROR_STOP as f32).min(1.0) } else { 0.4 + p.hp * 0.12 };
            rig.turned(Ball, Vec3::new(0.0, 0.56 + 1.16 * full, 0.06), Quat::IDENTITY, Vec3::new(1.6, 2.2, 0.32) * full.max(0.01), hex(if stopped { 0x8a93c8 } else { 0xf4ecff }));
            if !stopped {
                rig.turned(Shard, Vec3::new(-0.25, 2.0, 0.2), Quat::from_rotation_z(-0.5), Vec3::new(0.06, 0.5, 0.03), hex(0xb79bff));
                rig.turned(Ring, Vec3::Y * 0.08, Quat::IDENTITY, Vec3::new(3.2, 0.7, 3.2), hex(0xcdb8ff));
            }
            scale(&mut out[start..], foot, grown);
        }
        PropKind::Bud => {
            let near = (ticks / BITE as f32).min(1.0);
            let held = p.holds.is_some();
            let mut rig = Rig { material: GLOW, ..Rig::new(out, at.with_y(0.0), Quat::IDENTITY) };
            if !held {
                // 물리는 자리. 안쪽이 다 차면 다문다.
                let wide = (p.size + 0.5) * 2.0;
                rig.turned(Ring, Vec3::Y * 0.06, Quat::IDENTITY, Vec3::new(wide / 0.92, 0.7, wide / 0.92), hex(0xff2f7a));
                rig.turned(Cylinder, Vec3::Y * 0.03, Quat::IDENTITY, Vec3::new(wide * near, 0.04, wide * near), hex(0xd9303c));
            }
            // 바닥에 누워 있던 결정들이 때가 되면 일어서서 몸을 가둔다.
            rig.material = CRYSTAL;
            let shut = if held { 1.0 } else { ((ticks - BITE as f32 + 6.0) / 8.0).clamp(0.0, 1.0) };
            for i in 0..7 {
                let around = Quat::from_rotation_y(i as f32 * TAU / 7.0);
                let spike = around * Quat::from_rotation_x(1.35 - shut * 1.62);
                let long = (1.2 + random(i) * 0.35) * (0.35 + near * 0.65);
                rig.turned(Splinter, around * Vec3::Z * (0.35 + shut * 0.45) + Vec3::Y * 0.1 + spike * Vec3::Y * long * 0.45, spike, Vec3::new(0.42, long, 0.42), Vec3::ONE);
                let stub = around * Quat::from_rotation_y(0.45) * Quat::from_rotation_x(1.1 - shut * 0.7);
                rig.turned(GoldSplinter, stub * Vec3::Y * 0.35 + Vec3::Y * 0.05, stub, Vec3::new(0.16, 0.6 * near, 0.16), Vec3::ONE);
            }
        }
        _ => {}
    }
}

/// 바닥에서 솟는 수정 창. 솟기 전에는 맞을 자리가 차오른다.
pub fn spear(out: &mut Vec<Instance>, h: &Hazard, at: Vec3) {
    let near = (h.ticks as f32 / h.wait as f32).min(1.0);
    fx::floor(out, at + Vec3::Y * 0.06, h.size * 2.4, (hex(0xff3a2c), 1.0), (2, near));
    if h.ticks >= h.wait {
        // 솟았다가 사라지기 직전에 가라앉는다.
        let up = ((h.ticks - h.wait) as f32 / 4.0).min((h.life - h.ticks) as f32 / 5.0).clamp(0.05, 1.0);
        let mut rig = Rig { material: CRYSTAL, ..Rig::new(out, at, Quat::from_rotation_y(at.x * 3.0)) };
        rig.turned(Splinter, Vec3::Y * h.way.y * up * 0.45, Quat::IDENTITY, Vec3::new(h.size * 1.5, h.way.y * 1.3 * up, h.size * 1.5), Vec3::ONE);
        for i in 0..4 {
            let lean = Quat::from_rotation_y(i as f32 * FRAC_PI_2) * Quat::from_rotation_x(0.3);
            let long = h.way.y * 0.65 * up;
            rig.turned(if i == 3 { GoldSplinter } else { Splinter }, lean * Vec3::Y * long * 0.4 + lean * Vec3::Z * h.size * 0.3, lean, Vec3::new(h.size * 0.8, long, h.size * 0.8), Vec3::splat(0.75));
        }
        golem::burst(out, at, (h.ticks - h.wait) as f32, 7, (at.x * 7.0 + at.z * 3.0) as i32 as u32);
        fx::sprite(out, at + Vec3::Y * 0.3, 2.6, (hex(golem::GOLD), 0.5 * up), (0, 0.0, 0.0));
    }
}

/// 켜진 광선을 감아 도는 조각. 빛은 `fx::hazard`가 그린다.
pub fn ray(out: &mut Vec<Instance>, h: &Hazard, at: Vec3, time: f32) {
    if h.ticks < h.wait {
        return;
    }
    let way = h.way.normalize_or(Vec3::X);
    let mut rig = Rig { material: CRYSTAL, ..Rig::new(out, at, Quat::from_rotation_arc(Vec3::X, way)) };
    let long = (h.way * h.reach).length();
    for i in 0..(long / 1.6) as u32 {
        let x = (i as f32 * 1.6 + time * 9.0) % long;
        let turn = Quat::from_rotation_x(x * 1.7 - time * 8.0);
        let size = h.size * (0.35 + random(i) * 0.35);
        rig.turned(if i % 3 == 0 { GoldSplinter } else { Splinter }, Vec3::X * x + turn * Vec3::Y * h.size * 1.05, turn * Quat::from_rotation_z(-1.2), Vec3::new(size, size * 2.6, size), Vec3::ONE);
    }
}

/// 골렘의 동작을 미리 알리는 바닥의 표시.
pub fn omen(out: &mut Vec<Instance>, b: &Boss, at: Vec3, time: f32) {
    if b.dazed > 0 {
        return;
    }
    if let Some((from, vel, half, near)) = sweep(b) {
        // 물결이 나갈 줄과 가는 쪽. 줄의 폭은 물결이 맞는 폭과 같다.
        fx::lane(out, from - vel.normalize_or(Vec3::X) * RING_WIDTH, vel, (RING_WIDTH * 2.0, half.length()), (hex(0xff3a2c), 0.9), near);
        for i in 0..5 {
            // 나갈 쪽으로 미끄러지는 짧은 바람
            let side = half.normalize_or(Vec3::Z) * (i as f32 - 2.0) * half.length() * 0.4;
            let go = vel.normalize_or(Vec3::X) * (1.2 + (time * 1.6 + i as f32 * 0.3).fract() * 2.2);
            fx::trail(out, (from + side + go).with_y(0.35), vel, (0.3, 1.8), (hex(golem::GOLD), 0.9), i * 40);
        }
    }
    // 휘는 파편을 뿌리기 전에 발밑에서 조각이 모인다. 겹쳐서 할 때는 몸짓으로 알 수 없다.
    let petals = b.over.iter().find(|l| l.act == act::PETALS && l.level == 1).map(|l| l.ticks).or((b.act == act::PETALS && b.level == 1).then_some(b.ticks));
    if let Some(near) = petals.filter(|t| *t < 50).map(|t| t as f32 / 50.0) {
        let mut rig = Rig { material: GLOW, ..Rig::new(out, at.with_y(0.9), Quat::IDENTITY) };
        for i in 0..8 {
            let turn = Quat::from_rotation_y(i as f32 * TAU / 8.0 + time * 5.0);
            rig.turned(if i % 2 == 0 { GoldSplinter } else { Splinter }, turn * Vec3::X * (2.6 - near * 1.4), turn * Quat::from_rotation_z(1.2), Vec3::new(0.3, 0.7, 0.3) * (0.5 + near * 0.5), Vec3::ONE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 표가 모형의 본래 크기와 다르면 창에서 커튼이, 사자의 입에서 물이 어긋난다.
    #[test]
    fn the_table_holds_the_real_size_of_every_piece() {
        let file = gltf::Gltf::from_slice(crate::shapes::CONSERVATORY_GLB).unwrap();
        let parts = crate::shapes::CONSERVATORY.iter().chain(&crate::shapes::TURF);
        assert_eq!(parts.clone().count(), file.nodes().count());
        for (shape, name) in parts {
            let node = file.nodes().find(|n| n.name() == Some(name)).unwrap();
            let size = Vec3::from(node.transform().decomposed().2);
            assert!((reach(*shape) - size).abs().max_element() < 0.0015, "{name} {size}");
            let far = node.mesh().unwrap().primitives().map(|p| Vec3::from(p.bounding_box().max).max(-Vec3::from(p.bounding_box().min))).fold(Vec3::ZERO, Vec3::max);
            assert!(far.cmplt(Vec3::splat(1.001)).all() && far.x > 0.999, "{name} {far}");
        }
    }
}
