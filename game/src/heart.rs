//! 성의 심장의 장식과 바람 도둑. 북쪽 벽이 없어 폭풍이 그대로 보인다.

use glam::{Quat, Vec3, Vec4};
use sim::boss::Boss;
use sim::castle::{Floor, WALL_HEIGHT};
use sim::heart::act;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::models::{DARK, Rig, Theme, WHITE, hex, instance, random};
use crate::render::{BUBBLE, CLIFF, CRYSTAL, GLOW, Instance, PLAIN, STONE};
use crate::shapes::Shape::*;

pub const THEME: Theme = Theme {
    floor: (STONE, 0xaca2d6),
    wall: (STONE, 0x7d70a6),
    hedge: (STONE, 0x5a4d85),
    trim: 0xc3b2ee,
    cloths: [0x5b3fa8, 0xff6fb5, 0x2fa9c9, 0x3d2f7a, 0xe0a52e],
    green: false,
};

const GOLD: u32 = 0xf2b632;
const WIND: u32 = 0x8ff0ff;
/// 하늘을 가로로 나눈 띠. 아래부터 윗변의 높이와 색이다.
const SKY: [(f32, u32); 9] = [
    (-14.0, 0x20143f),
    (-6.0, 0x35205f),
    (0.0, 0x563186),
    (4.0, 0x7b45a6),
    (8.0, 0x6a3c9c),
    (13.0, 0x4d2f86),
    (20.0, 0x36246c),
    (30.0, 0x261a55),
    (60.0, 0x1a1242),
];
const SKY_Z: f32 = -36.0;

/// 바람을 가둔 유리구슬. 자리와 지름이다. 창턱 너머에 떠 있다.
const GLOBES: [(Vec3, f32); 13] = [
    (Vec3::new(5.0, 4.6, -12.5), 4.2),
    (Vec3::new(13.5, 6.2, -17.0), 3.2),
    (Vec3::new(24.0, 5.0, -13.0), 4.6),
    (Vec3::new(33.0, 3.2, -11.5), 3.4),
    (Vec3::new(41.0, 5.6, -15.0), 4.4),
    (Vec3::new(66.0, 4.4, -12.5), 4.4),
    (Vec3::new(87.0, 5.0, -13.0), 5.0),
    (Vec3::new(105.0, 5.0, -13.5), 4.0),
    (Vec3::new(122.5, 4.4, -12.0), 4.2),
    (Vec3::new(134.5, 5.2, -14.0), 4.6),
    (Vec3::new(149.5, 4.0, -12.0), 3.8),
    (Vec3::new(161.0, 5.4, -13.5), 4.2),
    (Vec3::new(180.0, 5.4, -13.5), 4.2),
];
/// 무대 뒤에 뜬 성의 심장.
const CORE: Vec3 = Vec3::new(170.5, 6.4, -17.5);

pub fn decor(out: &mut Vec<Instance>, floor: &Floor) {
    let (west, east) = (floor.west(), floor.east());
    storm(out, west, east);
    let mut rig = Rig::new(out, Vec3::ZERO, Quat::IDENTITY);
    // 창턱과 들보를 두른 금테, 난간의 등불
    let (middle, length) = ((west + east) / 2.0, east - west);
    rig.part(Box, [middle, 0.84, -7.5], [length, 0.1, 1.2], GOLD);
    rig.part(Box, [middle, WALL_HEIGHT - 0.95, -7.45], [length, 0.14, 1.2], GOLD);
    for i in 0..(length / 4.0) as i32 {
        let x = west + 2.0 + i as f32 * 4.0;
        rig.material = STONE;
        rig.part(Cylinder, [x, 0.95, 7.5], [0.5, 0.3, 0.5], 0x8a7fb0);
        rig.material = GLOW;
        rig.part(Rock, [x, 1.25, 7.5], [0.32, 0.5, 0.32], if i % 2 == 0 { WIND } else { 0xffd66b });
    }
    // 들보에 매달린 사슬과 수정등
    for i in 0..(length / 6.5) as u32 {
        let x = west + 4.0 + i as f32 * 6.5;
        let drop = 0.9 + random(i + 40) * 1.4;
        rig.material = PLAIN;
        rig.part(Cylinder, [x, WALL_HEIGHT - 1.0 - drop / 2.0, -7.2], [0.07, drop, 0.07], GOLD);
        rig.material = CRYSTAL;
        rig.turned(Rock, Vec3::new(x, WALL_HEIGHT - 1.3 - drop, -7.2), Quat::IDENTITY, Vec3::new(0.45, 0.9, 0.45), hex(WIND));
    }
    for (at, size) in GLOBES {
        cradle(out, at, size);
    }
    clockwork(out);
    lanes(out);
    nest(out);
    // 두 탑의 금테
    for (x, top) in [(80.0, 7.0), (94.0, 12.0)] {
        let mut rig = Rig::new(out, Vec3::new(x, top, -5.0), Quat::IDENTITY);
        rig.part(Box, [0.0, -0.35, 0.0], [4.16, 0.3, 4.16], GOLD);
        rig.part(Box, [0.0, -top + 0.2, 0.0], [4.3, 0.4, 4.3], 0x5a4d85);
        rig.material = GLOW;
        for y in [2.2, 4.4, 8.2].into_iter().filter(|y| y + 1.0 < top) {
            rig.part(Box, [0.0, y - top, 2.0], [0.7, 1.3, 0.08], 0xffd66b);
            rig.part(Ball, [0.0, y - top + 0.65, 2.0], [0.7, 0.7, 0.08], 0xffd66b);
        }
    }
}

/// 폭풍 치는 하늘과 구름, 떠 있는 돌.
fn storm(out: &mut Vec<Instance>, west: f32, east: f32) {
    let mut rig = Rig { material: GLOW, ..Rig::new(out, Vec3::ZERO, Quat::IDENTITY) };
    let (middle, length) = ((west + east) / 2.0, east - west + 160.0);
    let mut low = -40.0;
    for (high, color) in SKY {
        rig.part(Box, [middle, (low + high) / 2.0, SKY_Z], [length, high - low, 0.4], color);
        low = high;
    }
    // 구덩이 밑으로도 하늘이 이어진다.
    rig.part(Box, [middle, -32.0, -10.0], [length, 0.4, 60.0], 0x20143f);
    for i in 0..96 {
        let r = |n: u32| random(i * 7 + n + 3000);
        let x = west - 30.0 + (i as f32 + r(0)) * (east - west + 60.0) / 96.0;
        let depth = r(1);
        let y = [-8.0, -3.0, 1.0, 12.0, 17.0][i as usize % 5] + r(2) * 4.0;
        let size = 7.0 + r(3) * 9.0;
        let shades: [u32; 3] = if y < 6.0 { [0x9a5fc4, 0x7a4ab0, 0x5d3a96] } else { [0x4a3390, 0x3b2878, 0x2f2068] };
        let at = [x, y, SKY_Z + 3.0 + depth * 9.0];
        rig.part(Ball, at, [size, size * 0.3, 3.0], shades[(depth * 2.99) as usize]);
        rig.part(Ball, [at[0] + size * 0.3, y + size * 0.09, at[2] - 0.6], [size * 0.55, size * 0.3, 3.0], shades[(depth * 2.99) as usize]);
    }
    // 구덩이 아래에서 소용돌이치는 구름
    for i in 0..45 {
        let (a, b) = (random(i + 7000), random(i + 7100));
        let x = [32.0, 64.5, 142.5][i as usize % 3] + (a - 0.5) * 30.0;
        let size = 5.0 + b * 7.0;
        rig.part(Ball, [x, -9.0 - b * 6.0, -9.0 + 14.0 * random(i + 7200)], [size, size * 0.3, size * 0.7], [0x5d3a96, 0x7a4ab0, 0x3b2878][i as usize / 3 % 3]);
    }
    for i in 0..34 {
        let r = |n: u32| random(i * 5 + n + 5000);
        let x = west + (i as f32 + r(0)) * (east - west) / 34.0;
        // 발판으로 보이지 않게 방에서 떨어뜨린다.
        let at = Vec3::new(x, -2.0 + r(1) * 12.0, -16.0 - r(2) * 10.0);
        let size = 1.2 + r(3) * 2.6;
        let mut rig = Rig { material: CLIFF, ..Rig::new(rig.out, at, Quat::from_rotation_y(r(4) * TAU)) };
        rig.turned(Cone, Vec3::NEG_Y * size * 0.5, Quat::from_rotation_x(PI), Vec3::new(size, size * 1.3, size * 0.9), hex(0xb59fe0));
        rig.material = STONE;
        rig.turned(Rock, Vec3::Y * size * 0.12, Quat::IDENTITY, Vec3::new(size * 1.1, size * 0.5, size), hex(0x9a8cc8));
    }
}

/// 유리구슬을 받치는 금빛 받침. 바위가 떠받친다.
fn cradle(out: &mut Vec<Instance>, at: Vec3, size: f32) {
    let mut rig = Rig::new(out, at - Vec3::Y * size * 0.5, Quat::IDENTITY);
    rig.turned(Ring, Vec3::Y * size * 0.08, Quat::IDENTITY, Vec3::new(size * 0.8, size * 0.9, size * 0.8), hex(GOLD));
    for i in 0..3 {
        let turn = Quat::from_rotation_y(i as f32 * TAU / 3.0 + FRAC_PI_2);
        rig.turned(Cone, turn * Vec3::new(0.0, size * 0.2, size * 0.42), turn * Quat::from_rotation_x(0.35), Vec3::new(0.4, size * 0.5, 0.4), hex(GOLD));
    }
    rig.material = CLIFF;
    rig.turned(Cone, Vec3::NEG_Y * size * 0.5, Quat::from_rotation_x(PI), Vec3::new(size * 0.95, size, size * 0.95), hex(0xb59fe0));
}

/// 태엽 다리 뒤의 커다란 톱니바퀴.
fn clockwork(out: &mut Vec<Instance>) {
    for (x, y, size, color, turn) in [(52.5, 5.5, 7.0, 0xc98f2e, 0.0), (58.6, 8.6, 4.6, 0x8b98a8, 0.2), (47.5, 9.0, 4.0, 0xa8742c, 0.1)] {
        let mut rig = Rig::new(out, Vec3::new(x, y, -11.0), Quat::from_rotation_z(turn));
        let face = Quat::from_rotation_x(FRAC_PI_2);
        rig.turned(Ring, Vec3::ZERO, face, Vec3::new(size, 5.0, size), hex(color));
        rig.turned(Cylinder, Vec3::ZERO, face, Vec3::new(size * 0.22, 0.7, size * 0.22), hex(color));
        for i in 0..12 {
            let turn = Quat::from_rotation_z(i as f32 * TAU / 12.0);
            rig.turned(Box, turn * Vec3::Y * size * 0.5, turn, Vec3::new(size * 0.12, size * 0.12, 0.5), hex(color));
            if i % 3 == 0 {
                rig.turned(Box, turn * Vec3::Y * size * 0.24, turn, Vec3::new(size * 0.07, size * 0.44, 0.3), hex(color));
            }
        }
    }
}

/// 두 길의 문틀. 낮은 남쪽 벽에도 문이 있는 자리를 알려 준다.
fn lanes(out: &mut Vec<Instance>) {
    for x in [108.0, 118.0] {
        let mut rig = Rig::new(out, Vec3::new(x, 0.0, 3.0), Quat::IDENTITY);
        for z in [-1.7, 1.7] {
            rig.part(Box, [0.0, 2.35, z], [1.0, 4.7, 0.36], 0xc3b2ee);
            rig.part(Ball, [0.0, 4.9, z], [0.6; 3], GOLD);
        }
        rig.part(Box, [0.0, 4.65, 0.0], [0.7, 0.3, 3.4], 0xc3b2ee);
    }
}

/// 무대 뒤에 떠 있는 꼬마의 방. 의자는 여럿인데 앉을 사람이 없다.
fn nest(out: &mut Vec<Instance>) {
    let mut rig = Rig { material: CLIFF, ..Rig::new(out, CORE.with_y(-0.4), Quat::IDENTITY) };
    rig.turned(Cone, Vec3::NEG_Y * 4.0, Quat::from_rotation_x(PI), Vec3::new(17.0, 8.0, 9.0), hex(0xb59fe0));
    rig.material = STONE;
    rig.part(Cylinder, [0.0, 0.0, 0.0], [17.4, 0.6, 9.4], 0x8a7fb0);
    rig.material = PLAIN;
    rig.part(Cylinder, [-5.4, 0.9, 2.2], [2.2, 0.16, 2.2], 0xf6d9a8);
    rig.part(Cylinder, [-5.4, 0.55, 2.2], [0.3, 0.7, 0.3], 0x8a5a34);
    for (x, color) in [(-6.0, 0xf0596a), (-5.4, 0x2fb5d8), (-4.8, GOLD)] {
        rig.part(Cylinder, [x, 1.1, 2.4], [0.34, 0.3, 0.34], color);
    }
    for (x, z, turn) in [(-7.2, 1.8, 1.9), (-3.6, 1.8, -1.9), (5.4, 2.2, -2.6)] {
        rig.turned(Armchair, Vec3::new(x, 0.3, z), Quat::from_rotation_y(turn), Vec3::splat(1.5), Vec3::ONE);
    }
    // 정원에서 주워 온 바람개비
    for (x, tall, color) in [(3.4, 2.6, 0xff7f6a), (7.0, 2.0, 0x6fd08a), (-1.9, 1.7, 0xffd84a)] {
        rig.part(Cylinder, [x, 0.3 + tall / 2.0, 3.2], [0.1, tall, 0.1], WHITE);
        for i in 0..4 {
            let turn = Quat::from_rotation_z(i as f32 * FRAC_PI_2 + x);
            rig.turned(Cone, Vec3::new(x, 0.3 + tall, 3.35) + turn * Vec3::Y * 0.36, turn, Vec3::new(0.5, 0.7, 0.1), hex(if i % 2 == 0 { color } else { WHITE }));
        }
    }
}

/// 구슬 속에서 맴도는 바람과 번개. 프레임마다 그린다.
/// `free`면 바람이 풀려나 구슬이 비어 있다.
pub fn alive(out: &mut Vec<Instance>, time: f32, free: bool) {
    let globes = if free { &[][..] } else { &GLOBES[..] };
    for (n, &(at, size)) in globes.iter().enumerate() {
        whirl(out, at, size * 0.42, 12, time * 1.6 + n as f32, if n % 2 == 0 { WIND } else { 0xffd66b });
    }
    // 심장이 뛰듯 부풀었다 줄어든다.
    let beat = 1.0 + (time * 2.4).sin().max(0.0).powi(6) * 0.09;
    whirl(out, CORE, 3.3 * beat, 26, time * 2.2, WIND);
    let mut rig = Rig { material: GLOW, ..Rig::new(out, CORE, Quat::from_rotation_y(time * 0.5)) };
    rig.turned(Rock, Vec3::ZERO, Quat::IDENTITY, Vec3::new(1.7, 2.4, 1.7) * beat, hex(0xff8fc8));
    for (tilt, speed) in [(0.5, 0.35), (-0.7, -0.5)] {
        rig.rot = Quat::from_rotation_z(tilt) * Quat::from_rotation_y(time * speed);
        rig.turned(Ring, Vec3::ZERO, Quat::IDENTITY, Vec3::new(9.6, 1.6, 9.6), hex(GOLD));
    }
    // 번개는 멀리서 짧게, 방마다 다른 자리에 친다.
    let turn = (time / 3.7) as u32;
    let age = time % 3.7;
    if age < 0.22 {
        for k in 0..6 {
            let mut at = Vec3::new(random(turn * 9 + k) * 30.0 + k as f32 * 32.0 - 6.0, 19.0, SKY_Z + 2.0);
            for i in 0..5 {
                let to = at + Vec3::new((random(turn * 31 + k * 5 + i) - 0.5) * 6.0, -4.2, 0.0);
                let rot = Quat::from_rotation_arc(Vec3::Y, (to - at).normalize());
                let mut rig = Rig { material: GLOW, ..Rig::new(out, at.midpoint(to), rot) };
                rig.part(Box, [0.0; 3], [0.3 * (1.0 - age * 3.0), at.distance(to) + 0.1, 0.1], 0xf4eaff);
                at = to;
            }
        }
    }
    for (at, size) in globes.iter().copied().chain([(CORE, 7.6 * beat)]) {
        out.push(instance(Ball, at, Quat::IDENTITY, Vec3::splat(size), hex(0xb9d8ff).extend(0.14), BUBBLE));
    }
}

/// 소용돌이치는 바람 줄기.
fn whirl(out: &mut Vec<Instance>, at: Vec3, reach: f32, count: u32, turn: f32, color: u32) {
    let mut rig = Rig { material: GLOW, ..Rig::new(out, at, Quat::IDENTITY) };
    for i in 0..count {
        let t = (i as f32 + 0.5) / count as f32;
        let y = t * 2.0 - 1.0;
        // 구슬 안쪽 면을 따라 감아 오르고 두 가닥이 엇갈린다.
        let spin = Quat::from_rotation_y(turn * (1.0 + (i % 2) as f32 * 0.35) + t * 7.0 + (i % 2) as f32 * PI);
        let wide = (1.0 - y * y).sqrt() * 0.85;
        let size = Vec3::new(reach * 0.75 * wide.max(0.3), reach * 0.09, reach * 0.09);
        rig.turned(Ball, spin * Vec3::new(0.0, y * reach * 0.85, wide * reach), spin, size, hex(if i % 3 == 0 { WHITE } else { color }));
    }
}

/// 바람 도둑. 두건 쓴 그림자, 쇠로 무장한 도둑, 꼬마 구름의 차례로 바뀐다.
pub fn boss(out: &mut Vec<Instance>, b: &Boss, at: Vec3, time: f32) {
    let stage = b.act / 10;
    let t = b.ticks as f32;
    let turn = Quat::from_rotation_arc(Vec3::NEG_Z, b.facing);
    let changing = b.act % 10 == act::CHANGE;
    if b.act == act::DIVE && t < 38.0 {
        // 덮칠 길을 바닥에 미리 보여 준다.
        let mut rig = Rig { material: GLOW, ..Rig::new(out, at.with_y(0.05), turn) };
        for i in 0..6 {
            let z = -2.0 - i as f32 * 2.0;
            let on = t / 38.0 * 6.0 > i as f32;
            for side in [-0.6f32, 0.6] {
                let lean = Quat::from_rotation_y(-side.signum() * 0.7);
                rig.turned(Box, Vec3::new(side, 0.0, z), lean, Vec3::new(1.7, 0.05, 0.4), hex(if on { 0xff4d6d } else { 0x9a4a8a }));
            }
        }
    }
    // 떨면서 부풀거나, 덮치기 전에 뒤로 젖히거나, 찍을 때 납작해진다.
    let (mut lean, mut tall) = (0.0, 1.0 + (time * 3.0).sin() * 0.03);
    match b.act {
        act::DIVE if t < 38.0 => lean = -0.35,
        act::DIVE if t < 72.0 => lean = 0.8,
        act::STOMP => tall = if b.ticks % 45 < 28 { 1.15 } else { 0.8 },
        act::SOB => tall = 1.0 + (time * 30.0).sin() * 0.05,
        _ => {}
    }
    let spin = if changing { t * 0.25 } else if b.act == act::SPIRAL && t > 40.0 { t * 0.3 } else { 0.0 };
    let rot = turn * Quat::from_rotation_y(spin) * Quat::from_rotation_x(-lean);
    let first = out.len();
    let lit = b.flash > 21;
    let mut rig = Rig { material: if lit { GLOW } else { PLAIN }, ..Rig::new(out, Vec3::ZERO, Quat::IDENTITY) };
    let c = |color: u32| if lit { 0xffffff } else { color };
    match stage {
        0 | 1 => thief(&mut rig, b, time, stage == 1, c),
        _ => child(&mut rig, b, time, c),
    }
    // 조립한 뒤 한꺼번에 기울이고 늘인다.
    let pose = glam::Mat4::from_scale_rotation_translation(Vec3::new(1.0 / tall.sqrt(), tall, 1.0 / tall.sqrt()), rot, at);
    out[first..].iter_mut().for_each(|part| part.model = pose * part.model);
    // 발밑을 맴도는 훔친 바람. 모습을 바꿀 때는 온몸을 감싼다.
    let reach = if changing { 2.6 } else { 1.5 };
    whirl(out, at - Vec3::Y * if changing { 0.0 } else { 1.1 }, reach, if changing { 24 } else { 10 }, time * 6.0, WIND);
    if changing {
        out.push(instance(Ball, at, Quat::IDENTITY, Vec3::splat(5.2), Vec4::new(0.8, 0.7, 1.0, 0.3), BUBBLE));
    }
}

fn thief(rig: &mut Rig, b: &Boss, time: f32, armed: bool, c: impl Fn(u32) -> u32) {
    let (cloak, dark) = (if armed { 0x5a3f9e } else { 0x4a3488 }, 0x2c1e58);
    let sway = (time * 4.0).sin() * 0.08;
    rig.part(Cone, [0.0, -0.1, 0.0], [2.7, 2.9, 2.4], c(cloak));
    // 너덜너덜한 자락. 쇠로 무장한 뒤에는 더 해졌다.
    let rags = if armed { 7 } else { 11 };
    for i in 0..rags {
        let a = i as f32 * TAU / rags as f32;
        let flap = Quat::from_rotation_y(-a + FRAC_PI_2) * Quat::from_rotation_x(PI + sway * 2.0);
        rig.turned(Cone, Vec3::new(a.cos() * 1.05, -1.6, a.sin() * 0.92), flap, Vec3::new(0.75, 0.9, 0.3), hex(c(if i % 2 == 0 { cloak } else { dark })));
    }
    // 두건과 휘어진 끝
    rig.part(Ball, [0.0, 0.95, 0.05], [1.9, 1.75, 1.8], c(cloak));
    rig.turned(Cone, Vec3::new(0.0, 1.85, 0.45), Quat::from_rotation_x(0.75), Vec3::new(1.15, 1.3, 1.1), hex(c(cloak)));
    rig.part(Ball, [0.0, 2.2, 0.95], [0.4; 3], c(GOLD));
    rig.part(Ball, [0.0, 0.9, -0.45], [1.45, 1.3, 1.1], c(0x140c2c));
    // 두르고 있는 목도리
    rig.part(Cylinder, [0.0, 0.2, 0.0], [1.7, 0.36, 1.55], c(0xe0508a));
    for i in 0..4 {
        let along = i as f32;
        rig.part(Ball, [0.55 + along * 0.1, 0.15 + (time * 5.0 + along).sin() * 0.12, 0.9 + along * 0.42], [0.42, 0.26, 0.6], c(0xe0508a));
    }
    let angry = b.act % 10 != act::DRIFT;
    let old = rig.material;
    rig.material = GLOW;
    for side in [-0.32, 0.32] {
        rig.part(Ball, [side, 0.98, -0.95], [0.32, if angry { 0.26 } else { 0.42 }, 0.16], c(if angry { 0xffc928 } else { WIND }));
    }
    rig.material = old;
    // 떠 있는 장갑. 공격할 때 치켜들고 바람을 모은다.
    let raised = matches!(b.act, act::SWEEP | act::SPIRAL | act::DIVE);
    for side in [-1.0, 1.0] {
        let hand = Vec3::new(side * 1.75, if raised { 1.1 } else { 0.1 } + (time * 3.0 + side).sin() * 0.1, -0.5);
        rig.turned(Ball, hand, Quat::IDENTITY, Vec3::splat(0.62), hex(c(0xf4ecff)));
        for finger in [-0.2, 0.0, 0.2] {
            rig.turned(Ball, hand + Vec3::new(finger, 0.3, 0.0), Quat::IDENTITY, Vec3::new(0.2, 0.34, 0.2), hex(c(0xf4ecff)));
        }
        rig.turned(Cylinder, hand - Vec3::Y * 0.3, Quat::IDENTITY, Vec3::new(0.56, 0.18, 0.56), hex(c(GOLD)));
        if raised {
            let old = std::mem::replace(&mut rig.material, GLOW);
            let grow = 0.3 + (b.ticks as f32 / 40.0).min(1.0) * 0.6;
            rig.turned(Rock, hand + Vec3::Y * 0.85, Quat::from_rotation_y(time * 8.0), Vec3::splat(grow), hex(0xff6fb5));
            rig.material = old;
        }
    }
    if !armed {
        return;
    }
    // 훔친 쇠붙이로 만든 갑옷과 등 뒤의 톱니
    let iron = 0x9aa8b8;
    rig.part(Cylinder, [0.0, 1.5, 0.02], [1.75, 0.4, 1.65], c(iron));
    for i in 0..5 {
        let a = PI + (i as f32 + 0.5) * PI / 5.0;
        rig.part(Cone, [a.cos() * 0.78, 1.9, a.sin() * 0.74], [0.3, 0.55, 0.3], c(iron));
    }
    for side in [-1.0, 1.0] {
        rig.part(Ball, [side * 1.05, 0.25, 0.0], [1.0, 0.75, 1.15], c(iron));
        rig.part(Ball, [side * 1.2, 0.55, -0.35], [0.24; 3], c(0xe8433f));
    }
    rig.part(Box, [0.0, -0.45, -0.85], [0.95, 0.85, 0.2], c(iron));
    rig.part(Ball, [0.0, -0.45, -0.98], [0.36, 0.36, 0.2], c(0xe8433f));
    let wheel = Quat::from_rotation_z(time * 1.5);
    rig.turned(Ring, Vec3::new(0.0, 0.7, 1.15), wheel * Quat::from_rotation_x(FRAC_PI_2), Vec3::new(3.4, 2.4, 3.4), hex(c(0xc98f2e)));
    for i in 0..10 {
        let tooth = wheel * Quat::from_rotation_z(i as f32 * TAU / 10.0);
        rig.turned(Box, Vec3::new(0.0, 0.7, 1.15) + tooth * Vec3::Y * 1.75, tooth, Vec3::new(0.4, 0.42, 0.25), hex(c(0xc98f2e)));
    }
}

/// 두건이 벗겨진 꼬마 구름.
fn child(rig: &mut Rig, b: &Boss, time: f32, c: impl Fn(u32) -> u32) {
    let sobbing = b.act == act::SOB;
    let puffs = [
        (0.0, -0.1, 0.0, 2.2),
        (-0.95, -0.35, 0.1, 1.25),
        (0.95, -0.35, 0.1, 1.25),
        (-0.55, 0.65, 0.15, 1.2),
        (0.55, 0.7, 0.1, 1.3),
        (0.0, 0.95, 0.1, 1.15),
        (0.0, -0.8, 0.1, 1.4),
        (0.0, 0.2, 0.7, 1.6),
    ];
    for (i, (x, y, z, size)) in puffs.into_iter().enumerate() {
        let breathe = 1.0 + (time * 2.5 + i as f32).sin() * 0.04;
        rig.part(Ball, [x, y, z], [size * breathe, size * 0.92 * breathe, size * breathe], c(if i % 3 == 1 { 0xe2dcff } else { 0xf6f3ff }));
    }
    // 커다란 눈과 발그레한 볼
    for side in [-0.42, 0.42] {
        let open = if sobbing { 0.12 } else { 0.55 };
        rig.part(Ball, [side, 0.12, -1.0], [0.4, open, 0.2], DARK);
        if !sobbing {
            rig.part(Ball, [side - 0.07, 0.25, -1.1], [0.15, 0.18, 0.08], WHITE);
            rig.part(Ball, [side + 0.08, 0.0, -1.1], [0.08; 3], WHITE);
        }
        let brow = Quat::from_rotation_z(-side.signum() * 0.4);
        rig.turned(Box, Vec3::new(side, 0.58, -0.98), brow, Vec3::new(0.38, 0.08, 0.08), hex(c(0x8a7fc0)));
        rig.part(Ball, [side * 1.75, -0.18, -0.86], [0.34, 0.2, 0.14], c(0xff9fc0));
        // 눈물은 볼을 타고 떨어진다.
        for i in 0..if sobbing { 4 } else { 1 } {
            let fall = (time * 1.6 + i as f32 * 0.25 + side).fract();
            rig.part(Ball, [side * (1.1 + fall * if sobbing { 1.6 } else { 0.2 }), -0.15 - fall * 1.1, -1.12], [0.17, 0.26, 0.17], 0x6fd0f0);
        }
        // 작은 손
        let up = if b.act == act::HAIL { 1.3 } else if sobbing { 0.35 } else { -0.45 };
        rig.part(Ball, [side.signum() * 1.4, up + (time * 6.0 + side).sin() * 0.08, -0.55], [0.55; 3], c(0xffffff));
    }
    rig.part(Ball, [0.0, -0.38, -1.06], [if sobbing { 0.5 } else { 0.26 }, if sobbing { 0.42 } else { 0.12 }, 0.14], c(0xb0457a));
    // 아직 목에 두른 목도리와 머리에 돋은 새싹
    rig.part(Cylinder, [0.0, -0.82, 0.0], [1.75, 0.3, 1.65], c(0xe0508a));
    rig.part(Box, [0.62, -1.2, -0.72], [0.36, 0.8, 0.14], c(0xe0508a));
    rig.part(Cylinder, [0.0, 1.65, 0.1], [0.08, 0.5, 0.08], c(0x4f9e3c));
    for side in [-1.0, 1.0] {
        let leaf = Quat::from_rotation_z(-side * (1.0 + (time * 4.0).sin() * 0.12));
        rig.turned(Ball, Vec3::new(side * 0.26, 1.92, 0.1), leaf, Vec3::new(0.22, 0.6, 0.12), hex(c(0x7ccf4e)));
    }
}
