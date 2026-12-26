//! 물에 잠긴 예배당의 장식과 보스 반짝.

pub mod ballroom;
pub mod whale;
pub mod works;

use glam::{Mat4, Quat, Vec3};
use sim::castle::Place;
use sim::boss::{Boss, Hazard, Prop, PropKind, RING_WIDTH};
use sim::crystal::floor::{CURTAIN, FALLS, GLASS, MOON, RAIN, ROSE, SPANS, UNDER, YARD, at};
use sim::crystal::ballroom::ground;
use sim::crystal::{BITE, MIRROR_STOP, act, sweep};
use sim::level::Level;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::dressing::gothic;
use crate::{fx, golem};
use crate::models::{Rig, Theme, hex, random};
use crate::rooms::dress;
use crate::render::{CRYSTAL, GLOW, Instance, LUCENT, PLAIN, STONE, WOOD};
use crate::shapes::Shape::{self, *};

pub const THEME: Theme = Theme {
    floor: (STONE, 0x9ea6a8),
    wall: (STONE, 0x7e868a),
    hedge: (STONE, 0x646c70),
    trim: 0xaeb4b6,
    cloths: [0x2c5a60, 0x4a3f6c, 0x3a4668, 0x5a4c6c, 0x34566c],
    green: false,
};

/// 보스의 수정과 나비
const GEMS: [u32; 4] = [0x6ff0e6, 0xff8fd0, 0xa98bff, 0x7fd4ff];
/// 장식의 수정. 대시로 깨는 하늘빛 수정과 헷갈리지 않게 보랏빛이다.
const GEODES: [u32; 4] = [0x6f6a9c, 0x7c6a90, 0x62709c, 0x6a5c90];
const VELVET: [u32; 3] = [0x1c4a50, 0x26384a, 0x302c50];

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
    gothic::window(rig.out, rig.at + rig.rot * (at - Vec3::Z * 0.06), rig.rot, size, STONES, Some(hex(color)));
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

/// 창과 기둥의 돌, 낡은 쇠붙이.
const STONES: u32 = 0xb0b8bc;
const IRON: u32 = 0x6e6656;
const PANES: [u32; 3] = [0x4f9ca8, 0x468c9a, 0x5a9ca6];
/// 장미창의 유리. 모형이 제 빨강과 노랑을 지녀, 붉은빛을 걷어 청록과 감청만 남긴다.
pub const ROSE_GLASS: Vec3 = Vec3::new(0.015, 0.22, 0.52);
/// 물은 어두워야 과일과 수정 스위치보다 먼저 눈에 띄지 않는다.
const WATER: u32 = 0x24646e;

pub fn decor(out: &mut Vec<Instance>, level: &Level) {
    dress(out, level, &THEME);
    // 천장의 들보는 물에 젖어 검게 삭았다.
    out.iter_mut().filter(|i| i.material == WOOD).for_each(|i| i.color = hex(0x3a3c40).extend(1.0));
    let mut rig = Rig::new(out, Vec3::ZERO, Quat::IDENTITY);
    // 북쪽 벽의 겉면에서 유리를 띄운 자리
    let back = |room: usize| level.deep(room)[0] + 0.06;
    for (n, x) in [11.0, 27.5, 64.0, 78.0, 106.0].into_iter().enumerate() {
        gems(&mut rig, at(YARD, x, 0.0, back(YARD) + 0.74), 1.1, n as u32);
    }

    // 계단 폭포: 단마다 떨어지는 물과 양옆의 물길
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
                rig.turned(ButtressHead, at(FALLS, edge + side * 0.1, high - 1.4, z), Quat::IDENTITY, Vec3::new(0.7, 0.28, 0.45), hex(STONES));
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
    for (n, (z, y)) in [(-62.0, 30.0), (-14.0, 20.0), (75.0, 0.0)].into_iter().enumerate() {
        for x in [1.2, 26.8] {
            if n < 2 || x > 20.0 {
                gems(&mut rig, at(FALLS, x, y, z), 1.3, n as u32 + x as u32);
            }
        }
    }
    // 커튼 회랑: 위층의 긴 창에 드리운 비단
    let long = |room: usize| SPANS[room][1] - SPANS[room][0];
    // 창은 벽기둥의 간격에 맞추고, 비단은 한 칸 걸러 건다.
    let [first, step] = gothic::grid(long(CURTAIN), 7.0);
    for i in (0..((long(CURTAIN) - 2.0) / step).round() as usize).step_by(2) {
        let x = first + (i as f32 + 0.5) * step;
        // 문과 거친 벽과 높은 화단은 비켜 간다.
        if (130.0..140.0).contains(&x) || (58.0..72.0).contains(&x) || x < 12.0 {
            continue;
        }
        window(&mut rig, at(CURTAIN, x, 20.0, back(CURTAIN)), [3.2, 7.0], PANES[i % 3]);
        let (top, tall) = (25.1, 9.3);
        piece(&mut rig, CurtainRod, at(CURTAIN, x, top, back(CURTAIN) - 0.06), Quat::IDENTITY, Vec3::new(0.66, 1.0, 2.0), Vec3::ONE);
        for side in [1.0, -1.0] {
            // 오른쪽 폭은 왼쪽을 뒤집은 것이다.
            piece(&mut rig, Drape, at(CURTAIN, x - side * 2.1, top - tall / 2.0, back(CURTAIN) + 0.22), Quat::IDENTITY, Vec3::new(side * 0.75, tall / 7.0, 1.0), hex(VELVET[i / 2 % 3]) * 3.4);
            piece(&mut rig, Tassel, at(CURTAIN, x - side * 2.3, top - tall * 0.72, back(CURTAIN) + 0.2), Quat::IDENTITY, Vec3::new(side, 1.0, 1.0), Vec3::ONE);
        }
    }

    // 매달린 위층의 난간
    for z in [-4.9, 4.9] {
        for [west, east] in [[0.0, 20.0], [30.0, 58.0], [91.0, 131.0]] {
            rig.part(Box, at(CURTAIN, (west + east) / 2.0, 12.55, z).to_array(), [east - west, 0.12, 0.16], IRON);
            for i in 0..((east - west) / 2.0) as u32 {
                rig.part(Box, at(CURTAIN, west + 1.0 + i as f32 * 2.0, 12.25, z).to_array(), [0.12, 0.5, 0.12], STONES);
            }
        }
    }

    // 네 유리 갱: 구석의 수정
    for (n, x) in [1.4, 54.6, 1.4, 54.6].into_iter().enumerate() {
        gems(&mut rig, at(GLASS, x, 0.0, if n < 2 { -3.6 } else { 0.4 }), 1.0 + random(n as u32) * 0.8, n as u32);
    }
    // 달과 해의 집: 바닥에 놓인 해와 달
    for (x, z, shape) in [(7.0, 4.5, SunRelief), (23.0, -6.0, MoonRelief), (27.9, 20.2, SunRelief), (52.8, 8.2, MoonRelief)] {
        piece(&mut rig, shape, at(MOON, x, 0.0, z), Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    }
    for b in level.blocks.iter().filter(|b| b.look == sim::level::Look::Prop && b.center.y == 1.5 && (SPANS[MOON][0]..SPANS[MOON][1]).contains(&b.center.x)) {
        // 위에서 보이는 벽머리의 이끼. 드문드문 두어 돌이 보인다.
        let (long, along) = if b.half.x > b.half.z { (b.half.x, Quat::IDENTITY) } else { (b.half.z, Quat::from_rotation_y(FRAC_PI_2)) };
        for i in (0..(long * 2.0 / 2.4) as u32).step_by(3) {
            let seed = i + (b.center.x + b.center.z * 7.0).abs() as u32 * 8;
            let far = -long + 1.0 + i as f32 * 2.4 + random(seed) * 0.8;
            piece(&mut rig, WallTuft, b.center + along * Vec3::X * far + Vec3::Y * b.half.y, along, Vec3::splat(0.75 + random(seed + 50) * 0.5), Vec3::new(0.34, 0.42, 0.44));
        }
    }

    // 빗물 수로: 양옆의 물길과 벽을 타고 내리는 물
    let [_, edge] = level.deep(RAIN);
    for i in 0..(long(RAIN) / 14.0) as usize {
        for side in [-1.0f32, 1.0] {
            // 물줄기는 벽기둥을 비켜 그 곁으로 내린다.
            let turn = Quat::from_rotation_y(if side > 0.0 { PI } else { 0.0 });
            let mut wall = Rig::new(rig.out, at(RAIN, 6.8 + i as f32 * 14.0, 0.0, side * (edge - 0.06)), turn);
            piece(&mut wall, LionSpout, Vec3::Y * 5.1, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
            wall.material = GLOW;
            // 입에서 바닥의 물길까지. 옆의 것과 갈래가 다르게 뒤집는다.
            let flip = if (i as f32 + side) as i32 % 2 == 0 { 1.0 } else { -1.0 };
            piece(&mut wall, WaterRibbon, Vec3::new(0.0, 5.04, 0.56), Quat::IDENTITY, Vec3::new(flip, 1.0, 1.0), hex(0x7ca4ac));
            piece(&mut wall, Foam, Vec3::new(0.0, 0.0, 0.84), Quat::IDENTITY, Vec3::new(flip * 0.42, 0.45, 0.42), hex(0xa4bcc0));
            if side > 0.0 {
                // 남쪽 벽에는 `gothic`이 창을 내지 않는다.
                wall.material = PLAIN;
                window(&mut wall, Vec3::new(2.3, 6.0, 0.0), [2.4, 5.0], PANES[i % 3]);
            }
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

    // 장미 다리: 다리 양옆으로 솟은 검붉은 장미와 가시덩굴
    for i in 0..10 {
        let x = 14.0 + i as f32 * 9.6;
        // 뒤에서 따라가는 화면을 가리지 않게 작고 높다.
        let high = 15.0 + x.min(56.0) * 0.32;
        bloom(&mut rig, at(ROSE, x, high + random(i as u32 + 30) * 4.0, -11.8), -1.1, 1.4 + random(i as u32) * 0.8, high + 6.0, [0x742438, 0x5e3a58, 0x5c1c34][i % 3]);
        if (62.0..98.0).contains(&(x + 4.0)) {
            bloom(&mut rig, at(ROSE, x + 4.0, 16.5 + random(i as u32 + 60) * 1.5, 9.5), -1.9, 1.1 + random(i as u32) * 0.6, 22.0, [0x5e3a58, 0x742438][i % 2]);
        }
    }
    // 긴 길이 끝나는 벽마다 장미창을 하나씩 건다. 둘째 다리의 눈은 벽(166)까지 물러나므로 그 창은 벽 뒤로 물려 눈을 가리지 않게 한다.
    ballroom::rose(rig.out, at(ROSE, long(ROSE) + 1.0, 30.5, 0.0), Quat::from_rotation_y(-FRAC_PI_2), 8.0);
    ballroom::rose(rig.out, at(CURTAIN, -0.98, 19.5, 0.0), Quat::from_rotation_y(FRAC_PI_2), 6.0);
    ballroom::rose(rig.out, at(RAIN, long(RAIN) - 0.02, 11.2, 0.0), Quat::from_rotation_y(-FRAC_PI_2), 3.6);
    // 창이 없는 동쪽 갱의 벽 밑
    for x in [133.0, 142.0] {
        gothic::candelabrum(rig.out, at(CURTAIN, x, 0.0, -4.4), Quat::IDENTITY, hex(gothic::style(Place::Crystal).lamp));
    }
    whale::decor(rig.out);
    ballroom::decor(rig.out);
}

/// 떠다니는 빛가루와 수로의 빗방울.
pub fn alive(out: &mut Vec<Instance>, time: f32) {
    let mut rig = Rig { material: GLOW, ..Rig::new(out, Vec3::ZERO, Quat::IDENTITY) };
    // 방마다 먼지처럼 드문드문. 끝이 -3.6인 방은 옆에서 보아 길이 좁다.
    for (room, [west, east]) in SPANS.into_iter().enumerate() {
        let (high, low, count) = match room {
            FALLS => (44.0, -40.0, 30),
            GLASS | UNDER => (44.0, -3.6, 30),
            CURTAIN => (24.0, -3.6, 40),
            ROSE => (32.0, -5.0, 45),
            RAIN => (13.0, -6.0, 80),
            _ => (13.0, -6.0, 40),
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
            let shape = if fall { Vec3::new(0.025, 0.4, 0.025) } else { Vec3::splat(size) };
            rig.turned(Rock, at, Quat::from_rotation_y(time + i as f32), shape, hex(GEMS[i as usize % 2 * 3]) * 0.9);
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
            let mut rig = Rig { material: GLOW, ..Rig::new(out, at - Vec3::Y * 0.5, Quat::IDENTITY) };
            if !held {
                // 물리는 자리. 안쪽이 다 차면 다문다.
                let wide = (p.size + 0.5) * 2.0;
                fx::mark(rig.out, at - Vec3::Y * 0.5, wide, near);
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
    // 바닥에 깔린 연잎과 꽃무늬에 잠기지 않게 조금 띄운다.
    fx::mark(out, at + Vec3::Y * 0.05, h.size * 2.4, near);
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
        let (age, seed) = ((h.ticks - h.wait) as f32, (at.x * 7.0 + at.z * 3.0) as i32 as u32);
        golem::burst(out, at, age, 7, seed);
        fx::burst(out, at + Vec3::Y * 0.05, 2.2, 0xb8c4d0, (seed, age / 40.0));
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
        fx::lane(out, from - vel.normalize_or(Vec3::X) * RING_WIDTH, vel, (RING_WIDTH * 2.0, half.length()), (hex(fx::DANGER), 0.9), near);
        for i in 0..5 {
            // 나갈 쪽으로 미끄러지는 짧은 바람
            let side = half.normalize_or(Vec3::Z) * (i as f32 - 2.0) * half.length() * 0.4;
            let go = vel.normalize_or(Vec3::X) * (1.2 + (time * 1.6 + i as f32 * 0.3).fract() * 2.2);
            fx::trail(out, from + side + go + Vec3::Y * 0.35, vel, (0.3, 1.8), (hex(golem::GOLD), 0.9), i * 40);
        }
    }
    // 휘는 파편을 뿌리기 전에 발밑에서 조각이 모인다. 겹쳐서 할 때는 몸짓으로 알 수 없다.
    let petals = b.over.iter().find(|l| l.act == act::PETALS && l.level == 1).map(|l| l.ticks).or((b.act == act::PETALS && b.level == 1).then_some(b.ticks));
    if let Some(near) = petals.filter(|t| *t < 50).map(|t| t as f32 / 50.0) {
        let mut rig = Rig { material: GLOW, ..Rig::new(out, at.with_y(ground(b) + 0.9), Quat::IDENTITY) };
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
