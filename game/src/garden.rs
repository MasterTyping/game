//! 바람의 정원과 보스 팔랑.

mod choir;
mod wall;
mod yard;

use glam::{Quat, Vec3};
use sim::boss::{Boss, Hazard, Prop, PropKind, TWISTER_HEIGHT};
use sim::garden::{BLOW, FAN_GAP, LANE_HALF, SPANS, aimed, fan, lane, rushed};
use sim::arena::LEE;
use sim::level::Level;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::models::{Rig, Theme, hex, instance, random};
use crate::fx::{self, Bulk, DANGER, Style};
use crate::render::{BUBBLE, Instance, PLAIN, STONE};
use crate::{devices, rooms};
use crate::shapes::Shape::*;

mod flight;
pub mod gallery;
pub mod well;
pub mod hill;
mod maze;
pub mod meadow;
mod mill;
pub mod nest;
pub mod rail;
mod tree;
pub mod works;

/// 제 색을 가진 잎에 곱하는, 볕에 바랜 정도.
const LEAVES: [u32; 3] = [0xffffff, 0xe4e8da, 0xf4f0d8];
const PETALS: [u32; 3] = [0x5c2430, 0x33404c, 0x5a4420];

pub const THEME: Theme = Theme {
    floor: (STONE, 0xa4aaa8),
    wall: (STONE, 0x868c90),
    hedge: (STONE, 0x767c7c),
    trim: 0xb4b8ba,
    cloths: [0x7e5cb8, 0xb03e4c, 0x2c859e, 0x348a58, 0xc08e34],
    green: false,
};

/// 덤불을 따로 심는 엉겅퀴밭의 자리인지.
pub(crate) fn maze(x: f32) -> bool {
    (SPANS[3][0] - 2.0..SPANS[3][0] + 172.0).contains(&x)
}

pub fn decor(out: &mut Vec<Instance>, level: &Level) {
    rooms::dress(out, level, &THEME);
    tree::decor(out, level, SPANS[1][0]);
    meadow::decor(out, level, SPANS[2][0]);
    maze::decor(out, level, SPANS[3][0]);
    mill::decor(out, level, SPANS[4][0]);
    yard::decor(out, level, SPANS[0][0]);
    rail::decor(out, level);
    wall::decor(out, level, SPANS[5][0]);
    hill::decor(out, level);
}

pub(crate) fn rail(i: &Instance) -> bool {
    (RailSpan as u32..=RailBeacon as u32).contains(&i.shape) || i.shape == ThornClump as u32
}

/// 단의 윗면에 덮는 판석. `top`은 윗면의 가운데, `wide`와 `deep`은 절반이다.
pub(crate) fn turf(rig: &mut Rig, top: Vec3, wide: f32, deep: f32) {
    rig.material = THEME.floor.0;
    rig.turned(Box, top - Vec3::Y * 0.1, Quat::IDENTITY, Vec3::new(wide * 2.0 + 0.1, 0.24, deep * 2.0 + 0.1), hex(THEME.floor.1));
}

/// 다가가면 켜지는 것의 모습. 번호는 `sim::garden`의 엉겅퀴밭(60부터)와 풍차(80부터)의 것이다.
pub fn lock(out: &mut Vec<Instance>, group: usize, at: Vec3, on: bool, time: f32) {
    match group {
        // 반쪽 열쇠. 손이 닿는 높이보다 조금 위에 띄운다.
        61 | 81 => {
            let (foot, warm) = (at - Vec3::Y * 0.9, hex(0xe8a040));
            if on {
                // 가져간 자리에는 잔불만 남는다.
                fx::embers(out, foot, 1.3, 0.5, true);
                return;
            }
            let at = at.with_y(at.y.max(2.4) + (time * 2.0).sin() * 0.12);
            fx::embers(out, foot, 1.8, 0.9, true);
            fx::sprite(out, at, 3.4, (warm, 0.4), (0, 0.0, 0.0));
            devices::motes(out, at - Vec3::Y * 0.8, 0.8, warm, time, group as u32, 8);
            // 머리는 엉겅퀴밭에, 이는 풍차에 있어 부러진 자리가 서로 맞는다.
            // 얇은 옆모습은 열쇠로 읽히지 않아서, 다 돌지 않고 앞을 보며 흔들린다.
            let sway = Quat::from_rotation_y((time * 1.2).sin() * 0.6);
            let mut rig = Rig::new(out, at + Vec3::Y * if group == 61 { -0.9 } else { 0.8 }, sway);
            rig.lucent(if group == 61 { KeyBow } else { KeyBit }, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(1.5), Vec3::splat(1.5));
            if group == 61 {
                devices::inlay(&mut rig, KeyBowGlass, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(1.5), warm, 1.0);
            } else {
                // 이의 목에도 머리와 같은 네 잎 유리가 박혀 있어 한 벌로 보인다.
                let size = Vec3::new(1.0, 1.0, 3.6);
                devices::inlay(&mut rig, KeyBowGlass, Vec3::Y * (-0.51 - 0.72 * size.y), Quat::IDENTITY, size, warm, 1.0);
            }
        }
        // 섬의 등불. 위에서 보므로 지붕을 덮지 않는다.
        63..=66 => {
            let mut rig = Rig::new(out, at - Vec3::Y * 1.2, Quat::IDENTITY);
            rig.part(YardLamp, [0.0; 3], [1.0; 3], WARM);
            let color = hex(0xe8a040);
            rig.lucent(SealRing, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, Vec3::splat(0.75));
            devices::inlay(&mut rig, SealRune, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, color, if on { 1.0 } else { 0.4 });
            let heart = rig.at + Vec3::Y * 2.8;
            if on {
                fx::flame(rig.out, heart - Vec3::Y * 0.5, 1.5, 1.0, group as u32);
                fx::sprite(rig.out, heart, 5.0, (color, 0.7), (0, 0.0, 0.0));
            } else {
                // 식은 유리 속에 불씨 하나만 남았다.
                fx::sprite(rig.out, heart, 1.5, (color, 0.35 + 0.1 * (time * 2.0).sin()), (0, 0.0, 0.0));
            }
            rig.out.push(instance(Ball, heart, Quat::IDENTITY, Vec3::splat(1.24), hex(0x9a8a70).extend(0.22), BUBBLE));
        }
        // 두 반쪽을 모으는 자리는 엉겅퀴밭과 풍차의 끝이라, 거기에 이미 바람개비가 있다.
        9 => {}
        // 성벽의 벼랑에서는 불어야 하는 바람개비로 보이지 않게 그리지 않는다.
        109 => {}
        // 나머지는 다다르면 도는 바람개비. 엉겅퀴밭과 풍차의 끝에서는 문을 가리지 않게 옆에 선다.
        _ => {
            let foot = if matches!(group, 60 | 80) { Vec3::new(at.x, 0.0, -3.5) } else { at - Vec3::Y };
            let mut rig = Rig::new(out, foot, Quat::IDENTITY);
            rig.lucent(VanePost, Vec3::ZERO, Quat::IDENTITY, Vec3::new(1.3, 1.54, 1.3), Vec3::ONE);
            for face in [0.0, PI] {
                let side = Quat::from_rotation_y(face);
                rig.lucent(WindWheel, Vec3::Y * 2.7 + side * Vec3::Z * 0.26, side * Quat::from_rotation_z(if on { time * 9.0 } else { 0.0 }), Vec3::splat(1.25), Vec3::ONE);
            }
        }
    }
}

/// 정원과 안뜰의 돌은 구운 빛 그대로다.
pub(crate) const WARM: u32 = 0xffffff;
/// 보스가 만든 물건. 생길 때 자라나고 사라지기 전에 줄어든다.
pub fn prop(out: &mut Vec<Instance>, p: &Prop, at: Vec3, time: f32) {
    let grown = (p.ticks as f32 / 15.0).min((p.life - p.ticks) as f32 / 40.0).clamp(0.05, 1.0);
    if nest::tiles(out, (p.size, p.flung.is_some() || p.life == u32::MAX), at, grown, time) {
        return;
    }
    if p.kind == PropKind::Bale {
        // 바람에 밀리면 구르고, 날아가는 동안에는 빙글빙글 돈다.
        let roll = if p.flung.is_some() { time * 14.0 } else { -at.x / p.size };
        let mut rig = Rig::new(out, at, Quat::from_rotation_y(0.35) * Quat::from_rotation_z(roll));
        rig.turned(Bale, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(p.size * grown), Vec3::ONE);
        return;
    }
    let mut rig = Rig::new(out, at, Quat::IDENTITY);
    let up = grown;
    // 정원의 다른 바람개비와 같은 기둥과 날개다. 축이 규칙의 자리에 온다.
    rig.lucent(VanePost, Vec3::new(0.0, -at.y, -0.12), Quat::IDENTITY, Vec3::new(1.3 * up, at.y * up / 1.75, 1.3 * up), Vec3::ONE);
    // 멈추면 잿빛으로 고개를 떨구고, 다시 돌기 전에는 떤다.
    let (turn, color) = match p.down {
        0 => (Quat::from_rotation_z(time * 9.0), Vec3::ONE),
        left => (Quat::from_rotation_x(0.35) * Quat::from_rotation_z(if left < 60 { (time * 25.0).sin() * 0.15 } else { 0.0 }), Vec3::splat(0.3)),
    };
    for face in [0.0, PI] {
        let side = Quat::from_rotation_y(face);
        rig.lucent(WindWheel, side * Vec3::Z * 0.2, side * turn, Vec3::splat(p.size * 1.15 * up), color);
    }
    if p.down == 0 {
        // 보스를 두른 막과 같은 빛깔의 바람이 감아 돌아 지키는 장치임을 알린다.
        let wide = p.size * 3.4 * up;
        fx::bulk(rig.out, (Bulk::Swirl, Style::Tint(hex(0xcdb8ff))), at, Quat::from_rotation_x(FRAC_PI_2), Vec3::new(wide, 1.1, wide), 1.0, (at.x as i32 as u32, 0.0));
        fx::sprite(rig.out, at, wide * 1.2, (hex(0xcdb8ff), 0.4), (0, 0.0, 0.0));
    } else {
        // 멎은 축에서 김이 샌다. 다시 돌기 전에는 잦아든다.
        let part = (time * 0.7).fract();
        fx::puff(rig.out, at + Vec3::Y * part, 1.4 * (p.down as f32 / 60.0).min(1.0), hex(0x8a8c94), (at.x as i32 as u32, part));
    }
}

/// 바람에 날리는 마른 잎.
const DEAD: [u32; 2] = [0x8a9a60, 0x9a7a4c];

/// 언덕을 가로지르는 바람 줄기와 나뭇잎. 바람이 세지기 전에는 느리고 성기게 보이고, 풍차의 뒤는 비어 있다.
pub(crate) fn gale(out: &mut Vec<Instance>, b: &Boss, time: f32) {
    const LONG: f32 = 48.0;
    let strong = BLOW.contains(&b.ticks);
    let center = sim::garden::hill::center(b);
    let turn = Quat::from_rotation_arc(Vec3::X, b.facing);
    hill::lee(out, center, b.facing, time);
    let mut rig = Rig::new(out, center, turn);
    for n in 0..if strong { 110 } else { 50 } {
        let seed = n as f32 * 0.618;
        let along = (time * if strong { 0.42 } else { 0.2 } + seed).fract() - 0.5;
        let at = Vec3::new(along * LONG, 0.3 + (seed * 7.3).fract() * 3.0, (seed * 3.7).fract() * 40.0 - 20.0);
        // 꼬리까지 풍차의 뒤를 비켜 간다.
        if at.x > 0.0 && at.x < LEE + 4.6 && at.z.abs() < sim::garden::hill::TOWER[0] + 0.8 || at.length() > sim::garden::hill::RIM {
            continue;
        }
        if n % 2 == 0 {
            // 머리가 밝은 줄기라 멈춘 화면에서도 부는 쪽이 보인다.
            let (wide, long) = if strong { (0.34, 4.6) } else { (0.2, 2.4) };
            fx::trail(rig.out, center + turn * at, b.facing, (wide, long), (hex(0xdff6ff), 0.9), n * 29);
        } else {
            rig.material = PLAIN;
            let spin = Quat::from_rotation_y(time * 5.0 + seed) * Quat::from_rotation_x(time * 7.0 + seed);
            rig.turned(WindLeaf, at, spin, Vec3::splat(0.6), hex(DEAD[n as usize / 2 % 2]));
        }
    }
}

/// 바닥에 미리 그리는 자리. 낮게 달려올 길과 부채가 날아갈 줄이다.
pub fn omen(out: &mut Vec<Instance>, b: &Boss, at: Vec3) {
    if let Some(path) = lane(b) {
        // 땅에 선 사람의 가운데가 이 띠에 들면 맞는다. 갈매기가 달릴 쪽으로 흐르고, 지나간 자리는 지워진다.
        fx::bend(out, path.center, (path.radius, LANE_HALF), [path.from + (path.to - path.from) * rushed(b), path.to], true);
    }
    if aimed(b) {
        let shots = fan(b.level);
        for n in 0..shots {
            let way = Quat::from_rotation_y((n as f32 - (shots - 1) as f32 / 2.0) * FAN_GAP) * b.facing;
            fx::lane(out, at.with_y(0.0) + way * 1.5, way, (8.0, 0.14), (hex(DANGER), 0.9), 1.0);
        }
    }
}

/// 떠도는 회오리. 자라는 동안은 가늘고, 바닥의 테가 맞는 자리다. 앞의 화살표가 갈 쪽이다.
pub fn twister(out: &mut Vec<Instance>, h: &Hazard, at: Vec3, time: f32) {
    let grown = (h.ticks as f32 / h.wait as f32).min(1.0).min((h.life - h.ticks) as f32 / 20.0);
    // 물을 머금을수록 푸르게 짙어진다. 다 젖으면 얼릴 수 있다.
    let wet = 1.0 - h.reach;
    let (wide, tall) = (h.size * 2.74 * grown, TWISTER_HEIGHT * (0.35 + 0.65 * grown));
    fx::floor(out, at + Vec3::Y * 0.05, h.size * 2.4, (hex(DANGER), 1.0), (2, 0.0));
    fx::lane(out, at + h.way.normalize_or(Vec3::X) * h.size * 1.3, h.way, (1.8, 0.65), (hex(DANGER), 0.9), 1.0);
    // 씨앗은 자리에서 나와야 하지만 움직이면 무늬가 튀므로 갈 쪽에서 얻는다.
    let seed = (h.way.x * 40.0 + h.way.z * 90.0) as i32 as u32;
    fx::bulk(out, (Bulk::Twister, Style::Tint(hex(0xbfeee4).lerp(hex(0x2f86ad), wet))), at + Vec3::Y * (tall / 2.0 + 0.03), Quat::IDENTITY, Vec3::new(wide, tall, wide), 1.0, (seed, 0.0));
    let mut rig = Rig::new(out, at, Quat::IDENTITY);
    for n in 0..14 {
        // 밑동을 도는 돌과 흙덩이
        let luck = random(n + 6300);
        let up = (time * (0.5 + 0.4 * luck) + luck * 7.0).fract();
        let turn = Quat::from_rotation_y(-time * (6.0 + 3.0 * luck) + n as f32 * 2.4);
        let size = (0.07 + 0.12 * random(n + 6340)) * grown * ((1.0 - up) * 5.0).min(1.0);
        rig.turned(Rock, turn * Vec3::X * wide / 2.0 * (0.85 - 0.35 * up) + Vec3::Y * (0.08 + up * up * 1.7), turn * Quat::from_rotation_x(time * 6.0 + luck * 9.0), Vec3::splat(size), hex([0x6f5a42, 0x857a6c][n as usize % 2]));
    }
    for n in 0..9 {
        // 빨려 올라가는 잎
        let up = (time * 0.45 + n as f32 / 9.0).fract();
        let turn = Quat::from_rotation_y(-time * 8.0 + n as f32 * TAU / 3.5);
        let far = wide / 2.0 * (0.35 + 0.65 * up);
        rig.turned(WindLeaf, turn * Vec3::X * far + Vec3::Y * (0.2 + up * tall * 0.95), turn * Quat::from_rotation_x(time * 7.0 + n as f32), Vec3::splat(0.42 * grown * (up * 6.0).min(1.0).min((1.0 - up) * 6.0)), hex(DEAD[n % 2]));
    }
}
