//! 새 방의 모습. 정원의 재료와 소품을 그대로 쓴다.

use std::f32::consts::{FRAC_PI_2, PI};

use glam::{Quat, Vec3};
use sim::castle::{Blade, Drop, Place};
use sim::level::{Level, Look};
use sim::rpg::Element;
use sim::rooms::{COLUMN_Z, COLUMNS, STEPS, STEPS_DEEP};

use crate::dressing::gothic;
use crate::fx::Style;
use crate::{devices, fx, theatre};
use crate::garden::{THEME, turf};
use crate::models::{Rig, Theme, guidepost, hex, instance, prop, random};
use crate::render::{BRICK, BUBBLE, BURNING, ENERGY, GLOW, GRASS, Instance, PLAIN, WOOD};
use crate::shapes::Shape::{Armillary, Ball, BellEnamel, Box, Bush, CageLamp, CordChain, CordRope, Flower, LampGlass, LeadedPane, MillDrum, Debris, Rock, Rose, RoseGlass, Shaft, SongBell, WellBucket};

const LEAVES: [u32; 3] = [0x4f9e3c, 0x5fae45, 0x3f8f58];
const PETALS: [u32; 3] = [0xff8fb0, 0xf7f4ff, 0xffd84a];

pub fn decor(out: &mut Vec<Instance>, level: &Level) {
    dress(out, level, &THEME);
    theatre::decor(out, level);
    // 갈림길마다 갈 쪽을 가리킨다. 1번 방의 가운데 단만 서쪽으로 간다. 마지막 것은 우물 바닥에서 웅덩이 너머의 둥지를 가리킨다.
    for (x, y, west) in [(9.0, 0.0, false), (126.5, 0.0, false), (196.0, 12.0, true), (121.0, 12.0, true), (116.0, 24.0, false), (317.0, 0.0, false)] {
        let turn = Quat::from_rotation_y(if west { PI } else { 0.0 });
        guidepost(out, Vec3::new(x, y, if x < 240.0 { -7.2 } else { -4.2 }), turn, 1.3);
    }
    // 긴 길의 끝마다 달빛이 비치는 큰 장미창: 첫 질주에서 보이는 굴뚝의 벽, 땅의 끝, 가운데 단의 끝, 종 벽 너머.
    rose(out, Vec3::new(82.97, 20.2, 0.0), -FRAC_PI_2, 2.5);
    rose(out, Vec3::new(240.95, 8.0, 0.0), -FRAC_PI_2, 2.4);
    rose(out, Vec3::new(240.95, 37.0, 0.0), -FRAC_PI_2, 2.0);
    rose(out, Vec3::new(89.43, 19.1, 0.0), FRAC_PI_2, 1.6);
    // 회랑의 단과 기둥. 격자 너머에도 기둥이 이어져 방이 끝까지 깊어 보인다.
    let mut rig = Rig::new(out, Vec3::ZERO, Quat::IDENTITY);
    let [north, south] = STEPS_DEEP;
    for [west, east, top] in STEPS {
        turf(&mut rig, Vec3::new((west + east) / 2.0, top, (north + south) / 2.0), (east - west) / 2.0, (south - north) / 2.0);
    }
    for x in COLUMNS.into_iter().chain((0..7).map(|n| 116.0 + n as f32 * 18.0)) {
        gothic::pillar(out, Vec3::new(x, 0.0, COLUMN_Z), Quat::IDENTITY, 26.0, true, THEME.trim);
    }
    candles(out, 0.0, &[
        // 극장의 양옆
        [9.4, 0.0, -10.5], [12.4, 0.0, 7.0], [79.6, 0.0, 6.4], [80.2, 0.0, -6.0], [79.4, 0.0, -15.0], [93.5, 0.0, 7.2],
        // 퍼즐이 이어지는 길. 격자 너머의 회랑에도 켠다.
        [107.4, 0.0, -7.2], [119.0, 0.0, 7.2], [127.6, 0.0, -7.2], [131.6, 0.0, 7.2], [136.4, 0.0, -7.2], [141.2, 0.0, -7.2], [146.4, 0.0, 7.2], [150.4, 0.0, -7.2], [196.6, 0.0, 7.2], [203.0, 0.0, -7.2], [213.0, 0.0, 7.2], [224.0, 0.0, -7.2], [236.0, 0.0, 6.0],
        [117.0, 0.0, -13.0], [135.0, 0.0, -13.0], [153.0, 0.0, -13.0], [171.0, 0.0, -13.0], [189.0, 0.0, -13.0], [207.0, 0.0, -13.0], [225.0, 0.0, -13.0],
        // 가운데 단과 윗단
        [101.6, 12.0, -7.0], [108.0, 12.0, 7.2], [122.6, 12.0, 7.2], [141.0, 12.0, -7.0], [150.0, 12.0, 7.2], [160.0, 12.0, -7.0], [184.6, 12.0, -7.0], [194.0, 12.0, -7.0], [202.6, 12.0, 7.2],
        [92.0, 24.0, -7.0], [104.0, 24.0, 7.2], [116.6, 24.0, -7.0], [153.0, 24.0, 7.2], [163.0, 24.0, -7.0], [186.0, 24.0, -7.0], [204.0, 24.0, 7.2], [223.4, 24.0, -7.0], [234.0, 24.0, 6.6],
        // 우물: 단마다 북쪽 벽 밑에
        [288.0, 0.0, -4.2], [302.6, 0.0, -4.2], [308.0, 0.0, -4.2], [322.6, 0.0, -4.2], [347.6, 0.0, -4.2], [360.0, 0.0, -4.2],
        [294.4, 12.0, -4.2], [304.0, 12.0, -4.2], [321.0, 12.0, -4.2], [334.0, 12.0, -4.2], [345.0, 12.0, -4.2], [356.0, 12.0, -4.2],
        [289.0, 24.0, -4.2], [299.0, 24.0, -4.2], [320.6, 24.0, -4.2], [333.0, 24.0, -4.2], [343.0, 24.0, -4.2], [359.0, 24.0, -4.2],
        [293.0, 36.0, -4.2], [306.6, 36.0, -4.2], [321.0, 36.0, -4.2], [337.0, 36.0, -4.2], [348.0, 36.0, -4.2], [361.0, 36.0, -4.2],
        [290.0, 48.0, -4.2], [309.4, 48.0, -4.2],
    ]);
}

/// 벽에 낸 큰 장미창. `turn`은 남쪽에서 돌아선 각도, 반지름은 `size`의 2.34배다.
pub(crate) fn rose(out: &mut Vec<Instance>, at: Vec3, turn: f32, size: f32) {
    let turn = Quat::from_rotation_y(turn);
    let mut rig = Rig { material: BRICK, ..Rig::new(out, at, turn) };
    rig.turned(Rose, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(size), hex(THEME.trim));
    rig.material = GLOW;
    rig.turned(RoseGlass, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(size), hex(0xb8d4e4) * 1.5);
}

/// 바닥을 비추는 쇠촛대들. 자리는 `from`에서 동쪽으로 잰다.
pub(crate) fn candles(out: &mut Vec<Instance>, from: f32, spots: &[[f32; 3]]) {
    let color = hex(gothic::style(Place::Garden).lamp);
    for [x, y, z] in spots {
        gothic::candelabrum(out, Vec3::new(from + x, *y, *z), Quat::IDENTITY, color);
    }
}

/// 넓은 층이면 어디나 두르는 장식. 단마다 `theme`의 바닥을 깐다. 푸른 층에는 풀과 꽃이 자란다. 벽의 기둥과 창은 `dressing/gothic.rs`에 있다.
pub fn dress(out: &mut Vec<Instance>, level: &Level, theme: &Theme) {
    let mut seed = 7000;
    let mut next = || {
        seed += 1;
        random(seed)
    };
    // 밟는 윗면. 벽처럼 얇은 것과 방을 두르는 벽은 빼고, 종이 울려야 나오는 바닥도 뺀다.
    let deck = |b: &&sim::level::Block| b.look == Look::Prop && b.half.x > 1.3 && b.half.z > 1.3 && b.half.z < 9.0 && b.center.z.abs() < 8.0;
    for b in level.blocks.iter().filter(deck) {
        let top = b.center + Vec3::Y * b.half.y;
        let mut rig = Rig { material: theme.floor.0, ..Rig::new(out, top, Quat::IDENTITY) };
        let (wide, deep) = (b.half.x, b.half.z);
        rig.turned(Box, Vec3::NEG_Y * 0.1, Quat::IDENTITY, Vec3::new(wide * 2.0 + 0.1, 0.24, deep * 2.0 + 0.1), hex(theme.floor.1));
        rig.material = GRASS;
        for i in 0..if theme.green { (wide * 2.0 / 1.1) as u32 } else { 0 } {
            let x = -wide + 0.5 + i as f32 * 1.1 + next() * 0.3;
            for z in [-deep + 0.25, deep - 0.05] {
                let size = 0.3 + next() * 0.3;
                let color = LEAVES[(next() * 3.0) as usize % 3];
                // 남쪽 가장자리는 발밑을 가리지 않게 밖으로 늘어뜨린다.
                let y = if z < 0.0 { size * 0.3 } else { -0.2 };
                rig.turned(Bush, Vec3::new(x, y, z), Quat::from_rotation_y(i as f32), Vec3::new(size * 1.6, size, size), hex(color));
                if next() < 0.35 {
                    let petal = PETALS[(next() * 3.0) as usize % 3];
                    rig.turned(Flower, Vec3::new(x + 0.3, y + size * 0.4, z + 0.12), Quat::from_rotation_x(-0.5), Vec3::splat(0.32), hex(petal));
                }
            }
        }
    }
    // 머리 위를 덮는 넓은 천장에는 들보를 건다.
    for b in level.blocks.iter().filter(|b| b.look == Look::Prop && b.half.x.max(b.half.z) > 3.0 && b.half.x.min(b.half.z) > 1.3) {
        // 긴 쪽을 따라 놓고 짧은 쪽으로 건너지른다.
        let side = b.half.z > b.half.x;
        let (long, deep) = if side { (b.half.z, b.half.x) } else { (b.half.x, b.half.z) };
        let under = b.center - Vec3::Y * b.half.y;
        let turn = b.rot * Quat::from_rotation_y(if side { FRAC_PI_2 } else { 0.0 });
        // 가운데 밑이 구덩이여도 양쪽에 바닥이 있으면 천장이다.
        let below: Vec<f32> = (-4..=4).filter_map(|n| Some(level.ground_below(under + turn * Vec3::X * n as f32 * long * 0.22 - Vec3::Y * 0.3)?.dist)).collect();
        if below.is_empty() || below.iter().any(|&far| far < 4.0) {
            continue;
        }
        let mut rig = Rig { material: WOOD, ..Rig::new(out, under, turn) };
        let count = (long * 2.0 / 3.2).ceil();
        for n in 0..count as u32 {
            let x = (n as f32 * 2.0 + 1.0 - count) * long / count;
            rig.turned(Box, Vec3::new(x, -0.14, 0.0), Quat::IDENTITY, Vec3::new(0.42, 0.34, deep * 2.0 - 0.02), hex(0x4a3c32));
        }
        for z in [-0.5, 0.5] {
            rig.turned(Box, Vec3::new(0.0, -0.05, z * deep), Quat::IDENTITY, Vec3::new(long * 2.0 - 0.02, 0.2, 0.3), hex(0x3e332b));
        }
    }
    // 움직이는 막의 창살은 `models::blocks`가 막을 따라 그린다.
    let still = |n: usize| !level.gates.iter().any(|g| g.block == n);
    for (_, b) in level.blocks.iter().enumerate().filter(|&(n, b)| b.look == Look::Barrier && still(n)) {
        lattice(out, b.center, b.half);
    }
    // 바닥 없이 매달린 바구니는 천장에 밧줄로 묶는다.
    for e in level.enemies.iter().filter(|e| e.nest && e.home.y > 1.0) {
        let under = |b: &&sim::level::Block| b.look == Look::Prop && ((e.home - b.center).abs() - b.half).with_y(0.0).max_element() <= 0.0;
        let gap = |b: &sim::level::Block| b.center.y - b.half.y - e.home.y;
        let hangs = !level.blocks.iter().any(|b| ((e.home - b.center).abs() - b.half).max_element() < 1.0 && b.center.y < e.home.y);
        if let Some(ceiling) = level.blocks.iter().filter(under).map(gap).filter(|&g| g > 0.0).min_by(f32::total_cmp).filter(|_| hangs) {
            let foot = e.home - Vec3::Y * 0.4;
            // 뒤에 안내판이 있으면 밧줄이 글자를 가르지 않게, 판 밑의 벽에서 뻗은 쇠막대에 건다.
            let board = level.signs.iter().find(|s| s.across == Vec3::X && s.pos.z < foot.z && (s.pos.x - foot.x).abs() < 3.8 && (0.0..ceiling).contains(&(s.pos.y - foot.y)));
            let hang = board.map_or(Vec3::Y * (ceiling + 0.4), |s| Vec3::Y * (s.pos.y - 1.9 - foot.y));
            [-1.1, 1.1].into_iter().for_each(|x| devices::cord(out, CordRope, foot + Vec3::X * x, foot + hang + if board.is_some() { Vec3::ZERO } else { Vec3::X * x }, 1.2));
            if let Some(s) = board {
                let long = foot.z + 0.3 - s.pos.z + 1.0;
                Rig::new(out, foot + hang + Vec3::Z * 0.3, Quat::from_rotation_x(-FRAC_PI_2)).part(Shaft, [0.0; 3], [0.22, long / 4.0, 0.22], 0xffffff);
            }
        }
    }
}

/// 방울만 지나는 유리벽의 쇠 창살. 유리는 `actors`가 나중에 끼운다.
pub(crate) fn lattice(out: &mut Vec<Instance>, center: Vec3, half: Vec3) {
    let mut rig = Rig::new(out, center, Quat::IDENTITY);
    let (turn, [wide, tall, thick]) = devices::flat(half);
    // 너머의 것을 살이 가리지 않게 창을 크게 낸다.
    let cell = 4.5;
    for (at, size) in devices::cells([wide, tall], [cell, cell]) {
        rig.turned(LeadedPane, turn * at, turn, (size * cell / 2.0).with_z((thick / 0.2).clamp(1.0, 2.2)), Vec3::ONE);
    }
}

/// 방의 깊이만큼 긴 수차. `turn`은 돈 각도다.
pub fn wheel(rig: &mut Rig, half: Vec3, turn: f32) {
    let spin = Quat::from_rotation_z(turn);
    let count = half.z.round().max(1.0);
    for i in 0..count as u32 {
        let size = Vec3::new(half.x / 1.45, half.y / 1.45, half.z / count);
        rig.turned(MillDrum, Vec3::Z * half.z * ((i as f32 * 2.0 + 1.0) / count - 1.0), spin, size, Vec3::ONE);
    }
}

/// 쏘는 종. 허리의 색유리와 입술 밑의 유리 심장이 옅게 숨 쉬다가, 울리면 흔들리며 타오른다.
pub fn bell(out: &mut Vec<Instance>, at: Vec3, on: bool, color: Vec3, time: f32) {
    let sway = if on { (time * 5.0).sin() * 0.25 } else { 0.0 };
    let mut rig = Rig::new(out, at + Vec3::Y * 0.7, Quat::from_rotation_z(sway));
    rig.lucent(SongBell, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, if on { Vec3::new(1.5, 1.25, 1.0) } else { Vec3::splat(1.4) });
    // 같은 색의 유리가 어느 문의 종인지 알려 준다.
    let color = devices::kindled(color);
    rig.material = GLOW;
    rig.turned(BellEnamel, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, if on { color.lerp(Vec3::new(1.0, 0.7, 0.35), 0.15) * 1.35 } else { color * (1.25 + 0.25 * (time * 1.8 + at.x).sin()) });
    // 몸통과 같은 거리에서 비운다. 먼저 비우면 놀이의 화면에서 창이 꺼져 보인다.
    rig.out.last_mut().expect("방금 놓았다").form = BURNING;
    let heart = rig.at + rig.rot * Vec3::NEG_Y * 1.28;
    fx::sprite(rig.out, heart, if on { 4.6 } else { 3.2 }, (color, if on { 0.85 } else { 0.6 }), (0, 0.0, 0.0));
    if !on {
        // 심장 밑의 작은 불씨가 어두운 벽에서 종의 윤곽을 떼어 놓는다.
        fx::sprite(rig.out, rig.at - Vec3::Y * 0.7, 4.2, (hex(0xe07a28), 0.30), (0, 0.0, 0.0));
        fx::flame(rig.out, heart - Vec3::Y * 0.12, 0.42, 0.8, at.x as i32 as u32);
    } else {
        fx::flame(rig.out, heart - Vec3::Y * 0.12, 0.8, 0.8, at.x as i32 as u32);
        devices::motes(rig.out, heart, 0.8, color, time, at.x as i32 as u32, 7);
    }
}

/// 능력이 든 유리구슬. 놋쇠 천구의가 두르고, 막은 나중에 그리는 `orb_film`이 덮는다.
pub fn orb(out: &mut Vec<Instance>, at: Vec3, element: Option<Element>, time: f32) {
    let style = element.map_or(Style::Tint(hex(0xffc060)), Style::Of);
    // 유리 속에 갇혀 맴도는 원소
    fx::missile(out, style, at - Vec3::Y * 0.12, Quat::from_rotation_y(time * 1.3) * Vec3::new(0.35, -1.0, 0.0), 0.30, (3, 0.0));
    let mut rig = Rig::new(out, at, Quat::IDENTITY);
    rig.rot = Quat::from_rotation_y(time * 0.4);
    rig.lucent(Armillary, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
}

pub fn orb_film(out: &mut Vec<Instance>, at: Vec3, time: f32) {
    let size = 1.7 + (time * 2.4).sin() * 0.06;
    out.push(instance(Ball, at, Quat::IDENTITY, Vec3::splat(size), hex(0xbff3ff).extend(0.35), BUBBLE));
}

/// 가운데의 높은 못에 매달려 오가는 등불.
pub fn lantern(out: &mut Vec<Instance>, blade: &Blade, at: Vec3) {
    let nail = blade.from.midpoint(blade.to) + Vec3::Y * 8.0;
    let turn = Quat::from_rotation_arc(Vec3::Y, (nail - at).normalize());
    let top = at + turn * Vec3::Y * blade.radius * 1.9;
    devices::cord(out, CordChain, top, nail, 1.0);
    lamp(out, at, turn, blade.radius);
}

pub(crate) fn lamp(out: &mut Vec<Instance>, at: Vec3, turn: Quat, radius: f32) {
    let size = Vec3::splat(radius * 1.15);
    let mut rig = Rig { material: ENERGY, ..Rig::new(out, at, turn) };
    rig.turned(LampGlass, Vec3::ZERO, Quat::IDENTITY, size, hex(0xffc04a) * 1.5);
    rig.material = PLAIN;
    rig.turned(CageLamp, Vec3::ZERO, Quat::IDENTITY, size, Vec3::ONE);
}

/// 떨어지는 돌과 등불. 흔들릴 때부터 바닥에 떨어질 자리를 보여 준다.
pub fn drops(out: &mut Vec<Instance>, drops: &[Drop], tick: u32, t: f32, time: f32) {
    for d in drops {
        let Some((at, falling)) = d.at(tick) else { continue };
        let at = d.at(tick.saturating_sub(1)).map_or(at, |before| before.0.lerp(at, t));
        let near = if falling { 1.0 } else { 0.45 };
        // 갱에서는 천장도 바닥도 화면 밖일 수 있으므로 떨어질 길 전체를 붉게 비추고 잔돌을 먼저 흘린다.
        let long = d.top.y - d.floor;
        fx::falling(out, d.top.with_y(d.floor), Drop::RADIUS * 2.6, long, near);
        for i in 0..12 {
            let down = (random(i) + time * 1.1).fract();
            let side = Vec3::new(random(i + 50) - 0.5, 0.0, random(i + 90) - 0.5) * Drop::RADIUS * 1.6;
            let grit = Vec3::splat(0.12 + 0.12 * random(i + 130));
            out.push(instance(Rock, d.top + side - Vec3::Y * down * down * long, Quat::from_rotation_y(time * 5.0), grit, hex(0x9a9c9e).extend(1.0), PLAIN));
        }
        let shake = if falling { 0.0 } else { (time * 40.0).sin() * 0.09 };
        let at = at + Vec3::X * shake;
        if d.lamp {
            lamp(out, at, Quat::from_rotation_z(shake * 2.0), Drop::RADIUS);
        } else {
            prop(out, Debris, at, Quat::from_rotation_y(time * 3.0), Drop::RADIUS * 2.2);
        }
    }
}

/// 두레박: 판자 밑의 통과 위로 뻗은 밧줄. 옆은 뛰어내릴 수 있게 비워 둔다.
pub fn bucket(out: &mut Vec<Instance>, at: Vec3, half: Vec3) {
    Rig::new(out, at, Quat::IDENTITY).turned(WellBucket, Vec3::ZERO, Quat::IDENTITY, Vec3::new(half.x * 1.8, 1.0, half.z * 1.8), Vec3::ONE);
    // 밧줄은 남쪽을 가리지 않게 북쪽 두 귀퉁이에만 맨다.
    for x in [-1.0, 1.0] {
        let foot = at + Vec3::new(x * half.x * 0.9, 0.0, -half.z * 0.9);
        devices::cord(out, CordRope, foot, foot + Vec3::Y * 9.0, 1.2);
    }
}
