//! 태엽 탑의 장식과 보스 째깍.

use glam::{Mat4, Quat, Vec3};
use sim::DT;
use sim::boss::Boss;
use sim::castle::Floor;
use sim::clock::{EDGES, STAND, TOWER, act, wound};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::models::{DARK, Rig, Theme, WHITE, hex};
use crate::render::{GLOW, Instance, PLAIN, STONE, WOOD};
use crate::shapes::Shape::*;

const BRASS: u32 = 0xe2a93b;
const COPPER: u32 = 0xc8703f;
const OAK: u32 = 0x7a4a2c;
const IRON: u32 = 0x5b5561;
const FACE: u32 = 0xfff1d0;

pub const THEME: Theme = Theme {
    floor: (WOOD, 0xe0ad72),
    wall: (STONE, 0xd08e62),
    hedge: (WOOD, 0x9a5f38),
    trim: 0xd9a441,
    cloths: [0x2f8f8a, 0xff8a2b, 0x34699a, 0xb8433a, 0x4f8f4a],
    green: false,
};

/// 벽시계의 자리와 지름, 초침이 도는 빠르기.
const FACES: [(Vec3, f32, f32); 4] = [
    (Vec3::new(7.4, 4.4, -6.8), 5.0, 0.5),
    (Vec3::new(49.2, 6.8, -6.8), 1.9, 1.3),
    (Vec3::new(74.6, 4.6, -6.8), 3.4, 0.8),
    (Vec3::new(169.0, 5.4, -6.8), 7.4, 1.0),
];

/// 도는 톱니바퀴의 자리, 지름, 이의 수, 색. 벽에 붙은 것과 구덩이 밑에 누운 것이다.
const WALL_GEARS: [(f32, f32, f32, u32, u32); 16] = [
    (18.2, 4.2, 3.2, 12, COPPER),
    (24.4, 4.6, 4.6, 14, BRASS),
    (28.2, 3.4, 2.8, 9, COPPER),
    (34.0, 5.2, 6.0, 16, COPPER),
    (38.3, 3.0, 3.0, 9, BRASS),
    (54.5, 8.0, 3.4, 12, COPPER),
    (69.6, 4.6, 2.6, 10, BRASS),
    (79.6, 4.0, 4.4, 14, BRASS),
    (92.6, 5.4, 3.6, 12, COPPER),
    (110.0, 5.0, 3.0, 10, BRASS),
    (114.2, 6.9, 4.2, 14, COPPER),
    (117.9, 5.2, 3.2, 10, BRASS),
    (142.0, 4.6, 6.6, 18, BRASS),
    (147.1, 5.6, 3.4, 11, COPPER),
    (163.0, 4.6, 4.2, 14, COPPER),
    (175.6, 5.0, 4.8, 15, BRASS),
];
const DEEP_GEARS: [(f32, f32, f32, u32, u32); 6] = [
    (30.0, -1.5, 8.5, 14, COPPER),
    (38.6, 1.8, 8.5, 14, BRASS),
    (103.5, -2.5, 5.0, 10, BRASS),
    (135.2, 1.5, 8.5, 14, BRASS),
    (143.6, -1.5, 8.5, 14, COPPER),
    (149.6, 3.8, 4.4, 9, IRON),
];

/// 축이 +y인 톱니바퀴.
fn gear(rig: &mut Rig, at: Vec3, turn: Quat, wide: f32, teeth: u32, color: u32) {
    let thick = 0.35;
    rig.turned(Ring, at, turn, Vec3::new(wide, thick * 6.0, wide), hex(color));
    rig.turned(Cylinder, at, turn, Vec3::new(wide * 0.3, thick * 1.5, wide * 0.3), hex(color) * 0.55);
    for i in 0..teeth {
        let out = turn * Quat::from_rotation_y(i as f32 * TAU / teeth as f32);
        let size = Vec3::new(wide * 0.13, thick, wide * PI / teeth as f32 * 0.5);
        rig.turned(Box, at + out * Vec3::X * wide * 0.53, out, size, hex(color));
    }
    for i in 0..2 {
        let spoke = turn * Quat::from_rotation_y(i as f32 * FRAC_PI_2);
        rig.turned(Box, at, spoke, Vec3::new(wide * 0.86, thick * 0.8, wide * 0.09), hex(color) * 0.8);
    }
}

/// 눈금이 열두 개인 시계판. `turn`은 +y를 판이 보는 쪽으로 돌린다.
fn dial(rig: &mut Rig, at: Vec3, turn: Quat, wide: f32) {
    rig.turned(Cylinder, at, turn, Vec3::new(wide, 0.12, wide), hex(FACE));
    rig.turned(Ring, at, turn, Vec3::new(wide * 1.12, 1.6, wide * 1.12), hex(BRASS));
    for i in 0..12 {
        let out = turn * Quat::from_rotation_y(i as f32 * TAU / 12.0);
        let long = if i % 3 == 0 { 0.12 } else { 0.06 };
        rig.turned(Box, at + out * Vec3::new(wide * 0.38, 0.08, 0.0), out, Vec3::new(wide * long, 0.06, wide * 0.035), hex(OAK));
    }
}

/// 태엽 탑에서 늘 움직이는 톱니바퀴, 시곗바늘, 시계추. 매 프레임 그린다.
pub fn alive(out: &mut Vec<Instance>, time: f32) {
    let front = Quat::from_rotation_x(FRAC_PI_2);
    let mut rig = Rig::new(out, Vec3::ZERO, Quat::IDENTITY);
    for (i, (x, y, wide, teeth, color)) in WALL_GEARS.into_iter().enumerate() {
        // 이웃한 톱니는 서로 반대로 돌고, 작을수록 빠르다.
        let way = if i % 2 == 0 { 1.4 } else { -1.4 };
        gear(&mut rig, Vec3::new(x, y, -6.75), front * Quat::from_rotation_y(time * way / wide), wide, teeth, color);
    }
    for (i, (x, z, wide, teeth, color)) in DEEP_GEARS.into_iter().enumerate() {
        let way = if i % 2 == 0 { 2.0 } else { -2.0 };
        gear(&mut rig, Vec3::new(x, -5.0, z), Quat::from_rotation_y(time * way / wide), wide, teeth, color);
    }
    for (at, wide, speed) in FACES {
        for (long, thick, turn) in [(0.36, 0.05, time * speed), (0.24, 0.075, time * speed / 12.0 + 1.0)] {
            let turn = Quat::from_rotation_z(-turn);
            let size = Vec3::new(wide * thick, wide * long, 0.08);
            rig.turned(Box, at + Vec3::Z * 0.2 + turn * Vec3::Y * wide * long * 0.42, turn, size, hex(DARK));
        }
        rig.turned(Cylinder, at + Vec3::Z * 0.24, front, Vec3::new(wide * 0.1, 0.1, wide * 0.1), hex(COPPER));
    }
    // 시계추 탑의 톱니를 매단 막대. 톱니는 한 틱 늦게 그려지므로 막대도 맞춘다.
    let swing = -5.0 * ((time - DT) / 3.5 * TAU + 0.25 * TAU).cos();
    let (pivot, tip) = (Vec3::new(83.4, 18.0, 0.0), Vec3::new(83.4, 10.6, swing));
    let rod = tip - pivot;
    rig.turned(Cylinder, pivot + rod / 2.0, Quat::from_rotation_arc(Vec3::NEG_Y, rod.normalize()), Vec3::new(0.22, rod.length(), 0.22), hex(BRASS));
    // 괘종시계의 추
    for (i, (x, z)) in CASES.into_iter().enumerate() {
        let lean = Quat::from_rotation_z((time * 2.6 + i as f32).sin() * 0.3);
        let top = Vec3::new(x, 2.1, z + 0.52);
        rig.turned(Box, top + lean * Vec3::NEG_Y * 0.45, lean, Vec3::new(0.06, 0.9, 0.05), hex(BRASS));
        rig.turned(Cylinder, top + lean * Vec3::NEG_Y * 0.95, lean * front, Vec3::new(0.38, 0.08, 0.38), hex(BRASS));
    }
}

/// 북쪽 벽에 기대선 괘종시계.
const CASES: [(f32, f32); 6] = [(-4.0, -6.4), (22.6, -6.4), (72.9, -6.4), (98.2, -6.4), (128.3, -6.4), (153.6, -6.4)];

pub fn decor(out: &mut Vec<Instance>, floor: &Floor) {
    let front = Quat::from_rotation_x(FRAC_PI_2);
    let v = Vec3::new;
    let mut rig = Rig::new(out, Vec3::ZERO, Quat::IDENTITY);
    // 방마다 벽을 두르는 나무판과 놋쇠 관
    for pair in EDGES.windows(2) {
        let (middle, long) = ((pair[0] + pair[1]) / 2.0, pair[1] - pair[0] - 1.0);
        rig.material = WOOD;
        rig.turned(Box, v(middle, 0.7, -6.95), Quat::IDENTITY, v(long, 1.4, 0.2), hex(OAK));
        rig.material = PLAIN;
        rig.turned(Box, v(middle, 1.45, -6.9), Quat::IDENTITY, v(long, 0.14, 0.34), hex(BRASS));
        let lying = Quat::from_rotation_z(FRAC_PI_2);
        rig.turned(Cylinder, v(middle, 9.3, -6.75), lying, v(0.34, long, 0.34), hex(COPPER));
        for i in 0..(long / 6.0) as u32 {
            rig.turned(Cylinder, v(pair[0] + 4.0 + i as f32 * 6.0, 9.3, -6.75), lying, v(0.52, 0.4, 0.52), hex(BRASS));
        }
    }
    for (at, wide, _) in FACES {
        dial(&mut rig, at, front, wide);
    }
    for (x, z) in CASES {
        rig.material = WOOD;
        rig.part(Box, [x, 1.6, z], [1.3, 3.2, 0.8], 0x9c5a34);
        rig.part(Box, [x, 0.25, z + 0.05], [1.6, 0.5, 0.95], OAK);
        rig.material = PLAIN;
        rig.part(Box, [x, 1.4, z + 0.4], [0.85, 1.6, 0.06], 0x3b2620);
        rig.turned(Cone, v(x, 3.75, z), Quat::IDENTITY, v(1.9, 1.1, 1.2), hex(OAK));
        rig.turned(Cylinder, v(x, 2.7, z + 0.42), front, v(0.95, 0.1, 0.95), hex(FACE));
        rig.part(Box, [x, 2.85, z + 0.5], [0.07, 0.34, 0.04], DARK);
        rig.part(Box, [x + 0.12, 2.7, z + 0.5], [0.26, 0.07, 0.04], DARK);
    }
    // 움직이는 발판이 다니는 길. 위에 선 사람을 꿰지 않게, 오르내리는 발판의 기둥은 옆에 세운다.
    for m in &floor.movers {
        let aside = match m.to - m.from {
            d if d.y.abs() < 0.1 => Vec3::NEG_Y * 0.7,
            d if d.z.abs() < 0.1 => Vec3::NEG_Z * 2.1,
            _ => Vec3::X * 2.2,
        };
        let (a, b) = (m.from + aside, m.to + aside);
        let along = b - a;
        let turn = Quat::from_rotation_arc(Vec3::Y, along.normalize());
        rig.turned(Cylinder, a.midpoint(b), turn, v(0.36, along.length() + 0.4, 0.36), hex(IRON));
        for end in [a, b] {
            rig.turned(Ball, end, Quat::IDENTITY, Vec3::splat(0.62), hex(BRASS));
        }
    }
    // 톱니가 지나는 바닥의 홈
    for blade in floor.blades.iter().filter(|b| b.from.y < 1.0 && b.from.x == b.to.x) {
        let long = (blade.to.z - blade.from.z).abs() + 2.4;
        let middle = blade.from.midpoint(blade.to).with_y(0.02);
        rig.turned(Box, middle, Quat::IDENTITY, v(1.3, 0.05, long), hex(COPPER));
        rig.turned(Box, middle + Vec3::Y * 0.01, Quat::IDENTITY, v(0.5, 0.06, long - 0.4), hex(DARK));
    }
    // 받침대를 두른 놋쇠 띠와 옆면의 나사
    for (x, top, wide) in [(13.25, STAND, 4.5), (88.0, TOWER, 4.0)] {
        for y in [0.5, top - 0.35] {
            rig.part(Box, [x, y, 0.0], [wide + 0.16, 0.5, 14.05], BRASS);
        }
        for i in 0..5 {
            for y in [2.0, top - 2.0] {
                rig.part(Ball, [x - wide / 2.0, y, i as f32 * 2.6 - 5.2], [0.3, 0.5, 0.5], COPPER);
            }
        }
    }
    // 벽 너머로 솟은 시계탑들. 높이 오른 곳에서 보인다.
    for (i, x) in (0..9).map(|i| (i, -2.0 + i as f32 * 23.0)) {
        let (tall, z) = (17.0 + (i * 7 % 5) as f32 * 1.6, -15.0 - (i % 2) as f32 * 5.0);
        rig.material = STONE;
        rig.part(Box, [x, tall / 2.0 - 4.0, z], [6.0, tall + 8.0, 6.0], if i % 2 == 0 { 0xb9714c } else { 0xc98d5c });
        rig.material = PLAIN;
        rig.part(Box, [x, tall, z], [6.8, 0.7, 6.8], BRASS);
        rig.part(Cone, [x, tall + 3.0, z], [7.6, 5.6, 7.6], if i % 2 == 0 { 0x2f8f8a } else { 0x34699a });
        rig.part(Ball, [x, tall + 5.9, z], [0.8; 3], BRASS);
        dial(&mut rig, v(x, tall - 3.0, z + 3.1), front, 4.2);
        rig.part(Box, [x, tall - 2.4, z + 3.3], [0.25, 1.4, 0.1], DARK);
        rig.part(Box, [x + 0.5, tall - 3.0, z + 3.3], [1.1, 0.25, 0.1], DARK);
        gear(&mut rig, v(x + 9.0, 11.5, z + 5.0), front, 6.5, 12, if i % 2 == 0 { BRASS } else { COPPER });
    }
    // 방 가장자리의 부품 상자와 태엽 더미
    for (i, x) in [-4.6, 18.9, 45.9, 48.4, 69.9, 78.5, 93.6, 124.8, 127.6, 154.6, 157.6, 180.4].into_iter().enumerate() {
        let z = 6.2;
        rig.material = WOOD;
        rig.part(Box, [x, 0.35, z], [1.0, 0.7, 0.9], 0xb8773f);
        rig.material = PLAIN;
        rig.part(Box, [x, 0.4, z], [1.06, 0.14, 0.96], IRON);
        let color = [BRASS, COPPER][i % 2];
        rig.turned(Ring, v(x + 0.1, 0.85, z), Quat::from_rotation_x(0.35), v(0.9, 1.4, 0.9), hex(color));
        rig.turned(Cylinder, v(x + 0.1, 0.85, z), Quat::from_rotation_x(0.35), v(0.3, 0.3, 0.3), hex(color));
    }
    // 불이 켜진 벽등
    for x in [1.6, 12.0, 31.0, 58.0, 66.0, 82.8, 105.0, 123.5, 131.2, 149.6, 159.0, 179.0] {
        rig.material = PLAIN;
        rig.part(Box, [x, 2.6, -6.8], [0.2, 0.9, 0.3], IRON);
        rig.part(Cone, [x, 3.5, -6.45], [0.8, 0.35, 0.8], COPPER);
        rig.material = GLOW;
        rig.part(Ball, [x, 3.1, -6.45], [0.5, 0.6, 0.5], 0xffd98a);
    }
    // 째깍의 무대 바닥에 새긴 커다란 시계판
    rig.material = PLAIN;
    let middle = v(169.0, 0.0, 0.0);
    rig.turned(Cylinder, middle, Quat::IDENTITY, v(11.6, 0.05, 11.6), hex(0xf0cf95));
    rig.turned(Ring, middle, Quat::IDENTITY, v(12.8, 0.6, 12.8), hex(BRASS));
    for i in 0..12 {
        let turn = Quat::from_rotation_y(i as f32 * TAU / 12.0);
        let long = if i % 3 == 0 { 1.6 } else { 0.8 };
        rig.turned(Box, middle + turn * v(4.3, 0.03, 0.0), turn, v(long, 0.05, 0.35), hex(COPPER));
    }
}

/// 태엽 두꺼비 째깍.
pub fn boss(out: &mut Vec<Instance>, b: &Boss, at: Vec3, time: f32) {
    let first = out.len();
    let t = b.ticks as f32;
    let dizzy = b.act == act::DIZZY;
    let leaping = b.act == act::HOP && (act::LEAP..=act::LAND).contains(&b.ticks);
    let mut turn = Quat::from_rotation_y((-b.facing.x).atan2(-b.facing.z));
    if dizzy {
        turn *= Quat::from_rotation_z((time * 4.0).sin() * 0.14);
    }
    let mut rig = Rig::new(out, at, turn);
    let lit = b.flash > 21;
    let c = |color: u32| if lit { 0xffffff } else { color };
    rig.material = if lit { GLOW } else { PLAIN };
    let (skin, belly) = (c(if b.rage() { 0x9a9a3a } else { 0x4fa07c }), c(0xf3dfa8));
    // 놋쇠 띠를 두른 몸
    rig.part(Ball, [0.0, -0.15, 0.1], [3.1, 2.3, 2.9], skin);
    rig.part(Ball, [0.0, -0.4, -0.35], [2.5, 1.8, 2.3], belly);
    rig.turned(Ring, Vec3::new(0.0, -0.15, 0.25), Quat::from_rotation_x(FRAC_PI_2), Vec3::new(3.45, 3.4, 2.65), hex(c(BRASS)));
    for (x, y, z, size) in [(-0.8, 0.75, 0.7, 0.5), (0.75, 0.65, 0.9, 0.6), (0.95, 0.35, 0.2, 0.4), (-1.15, 0.3, 0.6, 0.45)] {
        rig.part(Ball, [x, y, z], [size, size * 0.7, size], c(0x3b7f66));
    }
    // 뒷다리와 앞다리. 뛰어오르면 뒤로 뻗는다.
    for side in [-1.0, 1.0] {
        let (y, z) = if leaping { (-1.2, 1.2) } else { (-0.75, 0.55) };
        rig.part(Ball, [side * 1.35, y, z], [1.0, 1.2, 1.6], skin);
        rig.part(Ball, [side * 1.55, y - 0.5, z - 0.5], [0.9, 0.3, 1.3], c(COPPER));
        let raise = if b.act == act::BOMBS { 1.3 + (time * 14.0).sin() * 0.2 } else { 0.0 };
        rig.part(Ball, [side * 1.15, -0.85 + raise, -1.0], [0.5, 1.0, 0.5], skin);
        rig.part(Ball, [side * 1.2, -1.25 + raise * 1.6, -1.15], [0.7, 0.3, 0.7], c(COPPER));
    }
    // 튀어나온 눈. 어지러우면 소용돌이가 돈다.
    for side in [-1.0, 1.0] {
        rig.part(Ball, [side * 0.75, 1.0, -0.55], [1.1; 3], skin);
        rig.part(Ball, [side * 0.78, 1.08, -0.78], [0.86, 0.86, 0.74], c(WHITE));
        let eye = Vec3::new(side * 0.78, 1.08, -1.16);
        if dizzy {
            for (i, wide) in [0.62, 0.3].into_iter().enumerate() {
                let spin = Quat::from_rotation_z(time * 6.0 * side) * Quat::from_rotation_x(FRAC_PI_2);
                let shift = Quat::from_rotation_z(time * 6.0 * side) * Vec3::X * 0.06 * i as f32;
                rig.turned(Ring, eye + shift, spin, Vec3::new(wide, 0.6, wide), hex(DARK));
            }
        } else {
            rig.part(Ball, [eye.x - side * 0.1, eye.y, eye.z], [0.24, 0.52, 0.2], DARK);
            rig.part(Ball, [eye.x - side * 0.04, eye.y + 0.14, eye.z - 0.09], [0.1; 3], WHITE);
            let brow = Quat::from_rotation_z(side * if b.rage() { 0.45 } else { 0.12 });
            rig.turned(Box, eye + Vec3::new(0.0, 0.46, 0.12), brow, Vec3::new(0.85, 0.17, 0.3), hex(c(BRASS)));
        }
        rig.part(Ball, [side * 1.15, 0.2, -1.05], [0.45, 0.3, 0.2], c(0xff9f8a));
    }
    // 입. 뱉기 전에 볼을 부풀리고 크게 벌린다.
    if b.act == act::SPIT && b.ticks < act::GULP + 34 {
        let open = (t / act::GULP as f32).min(1.0);
        rig.part(Ball, [0.0, -0.1, -1.3], [1.2 + open * 0.6, 0.2 + open * 1.0, 0.6], 0x7c2433);
        rig.part(Ball, [0.0, -0.38, -1.5], [0.8, 0.25, 0.7], 0xff7f8f);
        for side in [-1.0, 1.0] {
            rig.part(Ball, [side * 1.25, -0.2, -0.9], [0.5 + open * 0.6; 3], skin);
        }
        rig.material = GLOW;
        rig.part(Rock, [0.0, -0.05, -1.62], [open * 0.75; 3], THEME.cloths[1]);
        rig.material = if lit { GLOW } else { PLAIN };
    } else {
        rig.part(Box, [0.0, -0.02, -1.42], [1.5, 0.1, 0.25], DARK);
        for side in [-1.0, 1.0] {
            let smile = Quat::from_rotation_z(side * if dizzy { -0.7 } else { 0.7 });
            rig.turned(Box, Vec3::new(side * 0.85, if dizzy { -0.1 } else { 0.08 }, -1.34), smile, Vec3::new(0.4, 0.1, 0.25), hex(DARK));
        }
    }
    // 가슴의 작은 시계
    let dial = Vec3::new(0.0, -0.72, -1.4);
    let front = Quat::from_rotation_x(FRAC_PI_2 - 0.3);
    rig.turned(Cylinder, dial, front, Vec3::new(0.8, 0.2, 0.8), hex(c(BRASS)));
    rig.turned(Cylinder, dial - Vec3::Z * 0.06, front, Vec3::new(0.62, 0.2, 0.62), hex(c(FACE)));
    let hand = Quat::from_rotation_z(-wound(b) * TAU);
    rig.turned(Box, dial + Vec3::new(0.0, 0.0, -0.2) + hand * Vec3::Y * 0.12, hand, Vec3::new(0.07, 0.3, 0.06), hex(DARK));
    // 등의 태엽. 남은 만큼만 빠르게 돌고, 다 풀리면 멈춘다.
    let speed = if dizzy { 0.0 } else { 2.0 + 7.0 * wound(b) };
    let lean = Quat::from_rotation_x(0.5);
    let spin = lean * Quat::from_rotation_y(if dizzy { (time * 9.0).sin() * 0.1 } else { time * speed });
    let root = Vec3::new(0.0, 0.7, 0.8);
    rig.turned(Cylinder, root + lean * Vec3::Y * 0.6, lean, Vec3::new(0.3, 1.5, 0.3), hex(c(IRON)));
    rig.turned(Cylinder, root + lean * Vec3::Y * 0.25, lean, Vec3::new(0.8, 0.25, 0.8), hex(c(BRASS)));
    for side in [-1.0, 1.0] {
        let wing = root + lean * Vec3::Y * 1.6 + spin * Vec3::X * side * 0.62;
        rig.turned(Ring, wing, spin * Quat::from_rotation_x(FRAC_PI_2), Vec3::new(1.25, 2.4, 1.1), hex(c(BRASS)));
    }
    rig.turned(Ball, root + lean * Vec3::Y * 1.6, spin, Vec3::splat(0.55), hex(c(BRASS)));
    if dizzy {
        rig.material = GLOW;
        for i in 0..5 {
            let a = time * 3.0 + i as f32 * TAU / 5.0;
            rig.part(Rock, [a.cos() * 1.5, 2.2 + (a * 2.0).sin() * 0.15, a.sin() * 1.5 - 0.4], [0.42; 3], 0xffd84a);
        }
    }
    // 웅크리고, 뛰어오르며 늘어나고, 내려앉으며 납작해진다.
    let tall = match b.act {
        act::HOP if b.ticks < act::LEAP => 1.0 - 0.38 * (t / act::LEAP as f32),
        act::HOP if leaping => 1.12,
        act::HOP => 0.7 + 0.3 * ((t - act::LAND as f32) / 20.0).min(1.0),
        act::DIZZY => 0.8 + (time * 2.5).sin() * 0.03,
        _ => 1.0 + (time * 5.0).sin() * 0.03,
    };
    let foot = at - Vec3::Y * 1.4;
    let wide = 1.0 / tall.sqrt();
    let squash = Mat4::from_translation(foot) * Mat4::from_scale(Vec3::new(wide, tall, wide)) * Mat4::from_translation(-foot);
    out[first..].iter_mut().for_each(|i| i.model = squash * i.model);
}
