//! 바람의 정원과 안뜰, 모리의 상점, 보스 팔랑.

mod wall;
mod yard;

use glam::{Quat, Vec3};
use sim::boss::{Boss, Hazard, Prop, PropKind, TWISTER_HEIGHT};
use sim::garden::{BLOW, FAN_GAP, LANE_HALF, SPANS, aimed, fan, lane, rushed};
use sim::arena::LEE;
use sim::castle::Place;
use sim::hub::MOUNDS;
use sim::level::{Level, Look};
use sim::{DT, World};
use std::f32::consts::{FRAC_PI_2, TAU};

use crate::dressing::gothic;
use crate::models::{DARK, Rig, Theme, hex, random, theme};
use crate::fx::{self, Bulk, DANGER, Style};
use crate::render::{BRICK, CRYSTAL, GLAZED, GLOW, GRASS, Instance, PLAIN, STONE, TERRAIN, WOOD};
use crate::rooms;
use crate::shapes::Shape::*;

pub mod hill;
mod maze;
pub mod meadow;
mod mill;
mod tree;

/// 제 색을 가진 잎에 곱하는, 볕에 바랜 정도.
const LEAVES: [u32; 3] = [0xffffff, 0xe4e8da, 0xf4f0d8];
const PETALS: [u32; 3] = [0xa8506a, 0xb8b4b8, 0xb08c40];

pub const THEME: Theme = Theme {
    floor: (TERRAIN, 0x76945a),
    wall: (BRICK, 0xd6985e),
    hedge: (TERRAIN, 0x44633a),
    trim: 0xdab490,
    cloths: [0x7e5cb8, 0xb03e4c, 0x2c859e, 0x348a58, 0xc08e34],
    green: true,
};

/// 잎과 꽃을 따로 심는 미로의 자리인지.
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
    wall::decor(out, level, SPANS[5][0]);
    hill::decor(out, level);
}

/// 공용 장식이 풀을 깔지 않는 깊은 자리의 풀과 둘레의 잎. `top`은 윗면의 가운데다.
pub(crate) fn turf(rig: &mut Rig, top: Vec3, wide: f32, deep: f32) {
    rig.material = TERRAIN;
    rig.turned(Box, top - Vec3::Y * 0.1, Quat::IDENTITY, Vec3::new(wide * 2.0 + 0.1, 0.24, deep * 2.0 + 0.1), hex(THEME.floor.1));
    rig.material = GRASS;
    for side in 0..4 {
        let turn = Quat::from_rotation_y(side as f32 * FRAC_PI_2);
        let (half, out) = if side % 2 == 0 { (wide, deep) } else { (deep, wide) };
        trail(rig, top + turn * Vec3::Z * out, turn, half);
    }
}

/// 단의 모서리에서 늘어지는 담쟁이. `edge`는 윗모서리의 가운데, `half`는 길이의 절반이다.
fn trail(rig: &mut Rig, edge: Vec3, turn: Quat, half: f32) {
    let count = half.round().max(1.0);
    for n in 0..count as u32 {
        let flip = if random(n + edge.x.abs() as u32) < 0.5 { -1.0 } else { 1.0 };
        let along = (n as f32 * 2.0 + 1.0 - count) * half / count;
        rig.turned(Trail, edge + turn * Vec3::X * along, turn, Vec3::new(flip * half / count, 0.8 + random(n + 70) * 0.5, 1.0), hex(LEAVES[n as usize % 3]));
    }
}

/// 다가가면 켜지는 것의 모습. 번호는 `sim::garden`의 미로(60부터)와 풍차(80부터)의 것이다.
pub fn lock(out: &mut Vec<Instance>, group: usize, at: Vec3, on: bool, time: f32) {
    let spin = Quat::from_rotation_y(time * 1.6);
    match group {
        // 반쪽 열쇠. 미로의 것은 바닥 밑에 있으므로 새장 위로 올려 그린다.
        61 | 81 if !on => {
            let at = at.with_y(at.y.max(3.6) + (time * 2.0).sin() * 0.12);
            let mut rig = Rig { material: GLOW, ..Rig::new(out, at, spin) };
            rig.turned(Key, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(1.5), Vec3::splat(1.6));
        }
        // 뜰의 등불. 위에서 보므로 지붕을 덮지 않는다.
        63..=66 => {
            let mut rig = Rig::new(out, at.with_y(0.0), Quat::IDENTITY);
            rig.part(YardLamp, [0.0; 3], [1.0; 3], WARM);
            if on {
                rig.material = GLOW;
                rig.part(Ring, [0.0, 0.1, 0.0], [2.6, 0.5, 2.6], 0xffd98a);
            }
            rig.part(Ball, [0.0, 2.8, 0.0], [1.3; 3], if on { 0xffd98a } else { 0x6f7a88 });
        }
        // 두 반쪽을 모으는 자리는 미로와 풍차의 끝이라, 거기에 이미 바람개비가 있다.
        9 => {}
        // 나머지는 다다르면 도는 바람개비. 미로와 풍차의 끝에서는 문을 가리지 않게 옆에 선다.
        _ => {
            let foot = if matches!(group, 60 | 80) { Vec3::new(at.x, 0.0, -3.5) } else { at - Vec3::Y };
            let mut rig = Rig::new(out, foot, Quat::IDENTITY);
            rig.part(Pole, [0.0; 3], [1.0, 0.66, 1.0], WARM);
            rig.turned(Pinwheel, Vec3::new(0.0, 2.7, 0.15), Quat::from_rotation_z(if on { time * 9.0 } else { 0.0 }), Vec3::splat(1.1), Vec3::ONE);
        }
    }
}

/// 모리의 상점. 천막 밑에 물건을 늘어놓고, 짐과 등불과 깔개로 방을 채운다.
pub fn shop(out: &mut Vec<Instance>) {
    let mut rig = Rig::new(out, Vec3::new(19.4, 0.0, 0.0), Quat::IDENTITY);
    for i in 0..5 {
        rig.part(Awning, [-11.0 + i as f32 * 1.9, 4.5, -7.0], [0.95, 1.0, 1.1], WARM);
    }
    for x in [-11.7, -2.7] {
        rig.part(Pole, [x, 0.0, -4.4], [1.0, 0.88, 1.0], WARM);
    }
    for (shape, x, z, turn) in [(Suitcase, -13.2, -4.6, 0.5), (Armchair, -7.3, -5.6, 0.25), (Backpack, -1.7, -5.6, 2.8)] {
        rig.turned(shape, Vec3::new(x, 0.0, z), Quat::from_rotation_y(turn), Vec3::splat(1.4), Vec3::ONE);
    }
    let mut rig = Rig { material: WOOD, ..Rig::new(out, Vec3::ZERO, Quat::IDENTITY) };
    // 판자 바닥과 깔개
    for i in 0..10 {
        rig.part(Box, [1.0 + i as f32 * 2.0, 0.02, -1.25], [2.0, 0.06, 11.4], [0x86603e, 0x785436][i % 2]);
    }
    // 들보가 가로지른 천장과, 남쪽 울타리를 덮은 문지방
    rig.part(Box, [10.0, 10.9, -4.0], [22.0, 0.3, 8.0], 0x5a3c26);
    for x in [0.6, 5.3, 10.0, 14.7, 19.4] {
        rig.part(Box, [x, 10.4, -4.0], [0.6, 0.8, 8.0], 0x7a5232);
    }
    rig.part(Box, [10.0, 9.9, -6.7], [20.0, 0.7, 0.6], 0x7a5232);
    rig.part(Box, [10.0, 0.0, 5.0], [22.1, 1.7, 1.1], 0x7a5232);
    rig.material = PLAIN;
    rig.part(Rug, [11.0, 0.06, 1.0], [5.1, 1.0, 3.2], WARM);
    // 북쪽 벽의 선반과 병
    for (x, y) in [(5.4, 5.6), (18.4, 3.0), (18.4, 5.0)] {
        rig.part(Shelf, [x, y + 0.07, -6.6], [1.0; 3], WARM);
    }
    // 천장에서 드리운 등불
    for x in [3.4, 10.0, 16.6] {
        rig.material = PLAIN;
        rig.part(Chandelier, [x, 8.6, -1.0], [1.0; 3], WARM);
        rig.material = GLOW;
        rig.part(Flames, [x, 8.6, -1.0], [1.0; 3], 0xffc070);
    }
}

/// 성 앞면의 창: 가운데, 너비와 높이, 어느 층을 깨면 불이 켜지는지.
fn windows() -> impl Iterator<Item = (Vec3, [f32; 2], Place)> {
    // 1층은 정원, 양 끝은 두 탑, 2층은 가까운 탑, 꼭대기는 심장이 켠다.
    let first = [33.5, 57.0, 63.0, 69.0, 75.0, 91.0, 104.0, 110.0, 116.0].map(|x| (Vec3::new(x, 7.8, -8.0), [2.0, 3.6], Place::Garden));
    let second = [42.0, 49.0, 56.0, 78.0, 85.0, 92.0, 98.5].map(|x| (Vec3::new(x, 19.0, -14.0), [2.0, 4.4], if x < 70.0 { Place::Clock } else { Place::Crystal }));
    let west = [(13.0, 23.0), (17.0, 23.0), (24.5, 21.0), (31.0, 21.0)].map(|(x, y)| (Vec3::new(x, y, -14.0), [1.8, 3.8], Place::Clock));
    let east = [(109.0, 21.0), (115.5, 21.0), (124.0, 27.0), (128.0, 28.5), (132.0, 29.2), (136.0, 28.5)].map(|(x, y)| (Vec3::new(x, y, -14.0), [2.2, 6.0], Place::Crystal));
    let top = [(52.0, 27.0), (58.5, 30.0), (78.0, 30.0), (82.0, 30.0), (88.0, 27.0), (94.0, 27.0)].map(|(x, y)| (Vec3::new(x, y, -20.0), [1.8, 3.6], Place::Heart));
    let keep = [68.7, 79.5].map(|x| (Vec3::new(x, 41.5, -25.4), [1.8, 4.6], Place::Heart));
    first.into_iter().chain(second).chain(west).chain(east).chain(top).chain(keep)
}

/// 정원과 안뜰의 돌은 구운 빛 그대로다.
pub(crate) const WARM: u32 = 0xffffff;
const GLASS: u32 = 0x3f8a92;
const GOLD: u32 = 0xe2a93b;
/// 시계탑의 얼굴, 탑과 돔과 본성의 꼭대기
const DIAL: Vec3 = Vec3::new(10.0, 33.0, -13.9);
const SPIRES: [(Vec3, Place); 3] = [(Vec3::new(10.0, 57.0, -17.0), Place::Clock), (Vec3::new(130.0, 48.0, -17.0), Place::Crystal), (Vec3::new(75.0, 61.0, -31.0), Place::Heart)];
/// 정원을 깨면 깃발이 오르는, 정원 문 양옆의 기둥
const POLES: [Vec3; 2] = [Vec3::new(50.4, 10.5, -7.6), Vec3::new(55.6, 10.5, -7.6)];

/// 안뜰의 성. 테라스마다 돌을 깔고 창을 내고, 시계탑과 유리 돔과 본성의 지붕을 얹는다.
pub fn hub(out: &mut Vec<Instance>, level: &Level) {
    crate::rooms::dress(out, level, &THEME);
    let mut rig = Rig { material: STONE, ..Rig::new(out, Vec3::ZERO, Quat::IDENTITY) };
    let mut seed = 5200;
    let mut next = || {
        seed += 1;
        random(seed)
    };
    for b in level.blocks.iter().filter(|b| b.look == Look::Prop && b.center.z < -8.0) {
        let top = b.center + Vec3::Y * b.half.y;
        let front = top + Vec3::Z * b.half.z;
        let wide = b.half.x * 2.0;
        // 오를 수 없는 벽에는 성가퀴를, 걷는 테라스에는 잔디를 얹는다.
        if [28.0, 30.0, 38.0, 44.0, 46.0].contains(&top.y) {
            gothic::band(rig.out, front - Vec3::X * b.half.x, front + Vec3::X * b.half.x, Quat::IDENTITY, WARM);
            let edge = front - Vec3::Z * 0.5;
            gothic::row(rig.out, Crenel, edge - Vec3::X * b.half.x, edge + Vec3::X * b.half.x, Quat::IDENTITY, WARM);
            continue;
        }
        if wide < 1.0 || top.y < 5.0 {
            continue;
        }
        rig.material = TERRAIN;
        rig.turned(Box, top - Vec3::Y * 0.02, Quat::IDENTITY, Vec3::new(wide, 0.14, b.half.z * 2.0), hex(THEME.floor.1));
        rig.material = GRASS;
        trail(&mut rig, front, Quat::IDENTITY, b.half.x);
    }
    // 앞면의 기둥: x, 벽의 z, 밑과 위
    rig.material = STONE;
    let columns = [21.0, 60.0, 72.0, 88.5, 95.0, 101.0, 119.0].map(|x| (x, -8.0, 0.0, 12.0)).into_iter();
    let columns = columns.chain([0.8, 19.2, 120.8, 139.2].map(|x| (x, -8.0, 0.0, 16.5)));
    let columns = columns.chain([39.0, 52.5, 74.5, 88.5, 101.0].map(|x| (x, -14.0, 12.0, 24.0)));
    let columns = columns.chain([0.8, 19.2].map(|x| (x, -14.0, 16.5, 44.0))).chain([120.8, 139.2].map(|x| (x, -14.0, 16.5, 38.0)));
    for (x, z, low, high) in columns.chain([55.0, 85.0].map(|x| (x, -20.0, 24.0, 36.0))).chain([66.6, 83.4].map(|x| (x, -25.4, 36.0, 46.0))) {
        gothic::pillar(rig.out, Vec3::new(x, low, z), Quat::IDENTITY, high - 1.0, false, WARM);
    }
    for (at, size, _) in windows() {
        gothic::window(rig.out, at, Quat::IDENTITY, size, WARM, None);
    }
    // 벽에 늘어뜨린 층마다의 색. 발판이 가로지르면 두 동강 나 보인다.
    rig.material = PLAIN;
    for (x, y, z, place) in [(30.0, 9.0, -8.0, Place::Garden), (107.0, 9.0, -8.0, Place::Garden), (21.5, 22.0, -14.0, Place::Clock), (45.5, 19.5, -14.0, Place::Clock), (81.5, 19.5, -14.0, Place::Crystal), (112.25, 22.0, -14.0, Place::Crystal), (61.8, 32.6, -20.0, Place::Heart), (91.0, 27.5, -20.0, Place::Heart), (72.0, 29.2, -20.0, Place::Heart)] {
        gothic::banner(rig.out, Vec3::new(x, y + 2.2, z), Quat::IDENTITY, 5.2, hex(theme(place).cloths[1]) * 0.6);
    }
    // 세 지붕: 슬레이트 고깔, 유리 돔, 본성의 첨탑
    let spire = |rig: &mut Rig, foot: Vec3, wide: f32, tall: f32, cap: f32| {
        rig.material = BRICK;
        rig.turned(Cylinder, foot + Vec3::Y * tall / 2.0, Quat::IDENTITY, Vec3::new(wide, tall, wide), hex(THEME.wall.1));
        rig.material = STONE;
        rig.turned(Cylinder, foot + Vec3::Y * (tall - 0.3), Quat::IDENTITY, Vec3::new(wide * 1.12, 0.6, wide * 1.12), hex(THEME.trim));
        gothic::roof(rig.out, foot + Vec3::Y * tall, wide * 1.3, cap * 1.15, WARM);
    };
    spire(&mut rig, Vec3::new(10.0, 43.0, -17.0), 7.0, 5.0, 9.0);
    [2.2, 17.8].into_iter().for_each(|x| spire(&mut rig, Vec3::new(x, 43.0, -17.0), 3.0, 3.0, 5.0));
    spire(&mut rig, Vec3::new(75.0, 36.0, -31.0), 9.0, 15.0, 10.0);
    // 서쪽은 전망대의 화면을 가리지 않게 비운다.
    spire(&mut rig, Vec3::new(87.0, 28.0, -30.5), 5.0, 15.0, 8.0);
    [29.0, 111.0].into_iter().for_each(|x| spire(&mut rig, Vec3::new(x, 27.0, -23.0), 5.0, 7.0, 6.5));
    // 공의 아래 절반은 탑 속에 묻는다. 탑의 앞면은 z -14다.
    let dome = Vec3::new(130.0, 38.0, -17.0);
    rig.material = GLOW;
    rig.turned(Ball, dome, Quat::IDENTITY, Vec3::new(16.8, 17.4, 5.6), hex(GLASS));
    rig.out.last_mut().expect("방금 넣었다").form = GLAZED;
    rig.material = PLAIN;
    rig.turned(Ribs, dome, Quat::IDENTITY, Vec3::new(8.5, 8.8, 3.02), Vec3::ONE);
    rig.turned(TowerDial, DIAL, Quat::IDENTITY, Vec3::splat(6.0), Vec3::ONE);
    // 옥좌 문 뒤에는 본성의 벽이 없어 무지개를 건 기둥으로 자리를 알린다. 벽을 세우면 전망대의 화면을 가린다.
    let gate = Vec3::new(62.4, 36.0, -25.2);
    for x in [-2.85, 2.85] {
        rig.turned(GatePost, gate + Vec3::X * x, Quat::IDENTITY, Vec3::splat(0.95), hex(THEME.trim));
    }
    crate::throne::rainbow(rig.out, gate + Vec3::Y * 2.7, 2.3, 0.18);
    // 심장 문 위의 장미창
    rig.turned(Rose, Vec3::new(74.0, 42.8, -25.4), Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    rig.turned(RoseGlass, Vec3::new(74.0, 42.8, -25.4), Quat::IDENTITY, Vec3::ONE, hex(0x3d4664));

    // 마당의 길: 가운데 길과, 땅에 있는 문마다 갈라지는 디딤돌
    rig.material = STONE;
    for i in 0..70 {
        let at = Vec3::new(1.0 + i as f32 * 2.0, 0.03, (i as f32 * 0.35).sin() * 0.7 + 0.8);
        rig.turned(Setts, at, Quat::from_rotation_y(i as f32), Vec3::new(1.9 + next() * 0.5, 1.0, 1.7 + next() * 0.8), Vec3::ONE);
    }
    let floor = level.floor.as_ref().expect("성의 층이다");
    for door in &floor.doors {
        let foot = door.pos;
        rig.material = STONE;
        for z in [0.4_f32, 1.8, 3.2, 4.6].into_iter().take(if foot.y > 0.0 { 2 } else { 4 }) {
            rig.turned(Setts, foot + Vec3::new((z * 3.0).sin() * 0.2, 0.08, z), Quat::from_rotation_y(z), Vec3::new(1.8, 1.0, 1.6), Vec3::ONE);
        }
        for side in [-2.3, 2.3] {
            rig.material = PLAIN;
            rig.turned(Pole, foot + Vec3::new(side, 0.0, -0.4), Quat::IDENTITY, Vec3::new(1.0, 0.5, 1.0), Vec3::ONE);
            // 문마다 다른 색의 보석
            rig.material = CRYSTAL;
            rig.turned(Rock, foot + Vec3::new(side, 2.35, -0.4), Quat::IDENTITY, Vec3::new(0.5, 0.75, 0.5), hex(if door.to == Place::Shop { 0xf2b632 } else { theme(door.to).cloths[1] }));
        }
    }
    // 모리의 가게 천막과 짐
    rig.material = PLAIN;
    for x in [22.0, 24.0, 26.0] {
        rig.turned(Awning, Vec3::new(x, 5.0, -8.0), Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    }
    for (shape, at, turn) in [(Suitcase, Vec3::new(27.6, 0.0, -7.0), 0.5), (Backpack, Vec3::new(30.8, 0.0, -6.8), 2.8), (Armchair, Vec3::new(70.4, 36.0, -24.4), 3.1), (Woodlog, Vec3::new(70.0, 0.0, 9.6), 0.0), (Telescope, Vec3::new(56.9, 36.0, -20.9), 0.4)] {
        rig.turned(shape, at, Quat::from_rotation_y(turn), Vec3::splat(1.4), Vec3::ONE);
    }
    for [west, east, north, south, top] in MOUNDS {
        turf(&mut rig, Vec3::new((west + east) / 2.0, top, (north + south) / 2.0), (east - west) / 2.0, (south - north) / 2.0);
    }
    // 분수
    let pool = Vec3::new(70.0, 0.0, 5.0);
    rig.material = STONE;
    rig.turned(Fountain, pool, Quat::IDENTITY, Vec3::splat(2.2), Vec3::ONE);
    rig.material = PLAIN;
    rig.turned(Cylinder, pool + Vec3::Y * 0.36, Quat::IDENTITY, Vec3::new(3.5, 0.06, 3.5), hex(0x2f7088));
    rig.turned(Cylinder, pool + Vec3::Y * 1.78, Quat::IDENTITY, Vec3::new(1.72, 0.04, 1.72), hex(0x4a8ca0));
    // 북쪽 벽 앞의 나무와 덤불. 남쪽은 화면을 가리지 않게 낮은 꽃만 심는다.
    for (x, size) in [(7.0, 3.6), (34.0, 3.2), (63.0, 4.0), (68.0, 3.2), (75.5, 3.8), (91.0, 4.2), (106.0, 3.4), (115.0, 4.2), (125.0, 3.4), (131.0, 4.4), (137.0, 3.6)] {
        let foot = Vec3::new(x, 0.0, -6.6);
        rig.material = PLAIN;
        rig.turned(Cylinder, foot + Vec3::Y * size * 0.4, Quat::IDENTITY, Vec3::new(size * 0.14, size * 0.8, size * 0.14), hex(0x7a4f36));
        rig.material = GRASS;
        let color = [0x5fae45, 0x9a6a3a, 0x4f9e3c][x as usize % 3];
        rig.turned(Bush, foot + Vec3::Y * 1.05 * size, Quat::from_rotation_y(x), Vec3::splat(0.8 * size) * Vec3::new(1.0, 1.0, 0.7), hex(color));
    }
    rig.material = GRASS;
    for i in 0..64 {
        let at = Vec3::new(1.2 + i as f32 * 2.18, 0.0, 25.4 + next() * 0.4);
        rig.turned(Bower, at, Quat::from_rotation_y(i as f32), Vec3::new(0.9 + next() * 0.4, 0.45 + next() * 0.2, 0.5), hex(LEAVES[i % 3]));
    }
    // 남쪽 담 위의 쇠울타리
    rig.material = PLAIN;
    for i in 0..93 {
        rig.turned(Spears, Vec3::new(0.75 + i as f32 * 1.5, 0.8, 26.5), Quat::IDENTITY, Vec3::new(1.0, 0.8, 1.0), Vec3::ONE);
    }
}

/// 깬 층만큼 깨어나는 성. 들어설 때마다 창에 서쪽부터 불이 번지고 깃발이 기둥을 오른다.
pub fn awake(out: &mut Vec<Instance>, world: &World, time: f32) {
    let done = |place: Place| world.party.cleared.contains(&place);
    let since = world.time() as f32 * DT;
    let mut rig = Rig { material: GLOW, ..Rig::new(out, Vec3::ZERO, Quat::IDENTITY) };
    for (at, size, place) in windows() {
        let lit = ((since * 45.0 - at.x) / 12.0).clamp(0.0, 1.0);
        if done(place) && lit > 0.0 {
            let flicker = 0.92 + (time * 1.7 + at.x * 3.1).sin() * 0.08;
            gothic::glass(rig.out, at + Vec3::Z * 0.02, Quat::IDENTITY, size, hex(0x3d4664).lerp(hex(0xffa63c) * flicker, lit), GLOW);
        }
    }
    if done(Place::Heart) {
        rig.turned(RoseGlass, Vec3::new(74.0, 42.8, -25.37), Quat::IDENTITY, Vec3::ONE, hex(0xff9ac8) * (0.9 + (time * 2.2).sin() * 0.1));
    }
    if done(Place::Throne) {
        // 노래를 나눠 부르기로 한 뒤로는 성 위에 무지개가 떠 있다.
        crate::throne::rainbow(rig.out, Vec3::new(75.0, 30.0, -38.0), 30.0, 1.1);
    }
    // 깃발: 정원은 문 양옆, 나머지는 저마다의 꼭대기에서 오른다.
    rig.material = PLAIN;
    let flags = POLES.map(|p| (p, 10.5, Place::Garden)).into_iter().chain(SPIRES.map(|(p, place)| (p + Vec3::Y * 4.0, 6.0, place)));
    for (top, tall, place) in flags {
        rig.turned(Pole, top - Vec3::Y * tall, Quat::IDENTITY, Vec3::new(1.6, tall / 4.0, 1.6), Vec3::ONE);
        if done(place) {
            let up = (since / 2.5).min(1.0);
            let wave = Quat::from_rotation_y((time * 2.6 + top.x).sin() * 0.25);
            let at = top - Vec3::Y * (1.3 + (1.0 - up) * (tall - 3.0));
            rig.turned(Streamer, at, wave, Vec3::new(1.25, 1.45, 1.0 + (time * 4.0).sin() * 0.6), hex(theme(place).cloths[1]) * 1.3);
        }
    }
    // 불이 돌아오기 전에는 시계도 멎어 있다.
    let hour = if done(Place::Clock) { time } else { 0.0 };
    for (long, thick, turn) in [(4.0, 1.6, hour * 0.5), (2.7, 2.2, hour * 0.5 / 12.0 + 1.0)] {
        let turn = Quat::from_rotation_z(-turn);
        rig.turned(Pole, DIAL + Vec3::Z * 0.45, turn, Vec3::new(thick, long / 4.2, 0.5), hex(DARK) * 6.0);
    }
    for (x, y, wide, way) in [(17.0, 37.8, 1.6, 0.6), (3.0, 38.6, 1.9, -0.5), (17.2, 28.4, 1.3, -0.8)] {
        rig.turned(Gear, Vec3::new(x, y, -13.8), Quat::from_rotation_z(hour * way), Vec3::new(wide, wide, 0.8), hex(GOLD));
    }
    // 물이 돌아오면 분수가 솟는다.
    if done(Place::Crystal) {
        rig.material = GLOW;
        for i in 0..24 {
            let life = (time * 0.8 + i as f32 / 24.0).fract();
            let turn = Quat::from_rotation_y(i as f32 * 2.4);
            let at = Vec3::new(70.0, 2.6 + life * 5.5 - life * life * 7.0, 5.0) + turn * Vec3::X * life * 1.6;
            rig.turned(Ball, at, Quat::IDENTITY, Vec3::splat(0.22), hex(0xbfeeff));
        }
    }
}

/// 보스가 만든 물건. 생길 때 자라나고 사라지기 전에 줄어든다.
pub fn prop(out: &mut Vec<Instance>, p: &Prop, at: Vec3, time: f32) {
    let grown = (p.ticks as f32 / 15.0).min((p.life - p.ticks) as f32 / 40.0).clamp(0.05, 1.0);
    if p.kind == PropKind::Bale {
        // 바람에 밀리면 구르고, 날아가는 동안에는 빙글빙글 돈다.
        let roll = if p.flung.is_some() { time * 14.0 } else { -at.x / p.size };
        let mut rig = Rig::new(out, at, Quat::from_rotation_y(0.35) * Quat::from_rotation_z(roll));
        rig.turned(Bale, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(p.size * grown), Vec3::ONE);
        return;
    }
    let mut rig = Rig::new(out, at, Quat::IDENTITY);
    let up = grown;
    rig.part(Pole, [0.0, -at.y, -0.12], [1.2, at.y * up / 4.2, 1.2], WARM);
    rig.part(Paver, [0.0, -at.y, -0.12], [1.5 * up, 2.0, 1.5 * up], WARM);
    // 멈추면 잿빛으로 고개를 떨구고, 다시 돌기 전에는 떤다.
    let (turn, color) = match p.down {
        0 => (Quat::from_rotation_z(time * 9.0), Vec3::ONE),
        left => (Quat::from_rotation_x(0.35) * Quat::from_rotation_z(if left < 60 { (time * 25.0).sin() * 0.15 } else { 0.0 }), Vec3::splat(0.3)),
    };
    rig.turned(Pinwheel, Vec3::ZERO, turn, Vec3::splat(p.size * up), color);
    if p.down == 0 {
        // 보스를 도는 고리와 같은 빛깔로 지키는 장치임을 알린다.
        rig.material = GLOW;
        let wide = p.size * 2.9 * up;
        rig.turned(Ring, Vec3::NEG_Z * 0.1, Quat::from_rotation_x(FRAC_PI_2), Vec3::new(wide, 0.8, wide), hex(0xcdb8ff));
    }
}

/// 언덕을 가로지르는 바람 줄기와 나뭇잎. 바람이 세지기 전에는 느리고 성기게 보이고, 풍차의 뒤는 비어 있다.
pub(crate) fn gale(out: &mut Vec<Instance>, b: &Boss, time: f32) {
    const LONG: f32 = 48.0;
    let strong = BLOW.contains(&b.ticks);
    let center = sim::garden::hill::center(b);
    let turn = Quat::from_rotation_arc(Vec3::X, b.facing);
    hill::lee(out, center, b.facing);
    let mut rig = Rig::new(out, center, turn);
    for n in 0..if strong { 110 } else { 50 } {
        let seed = n as f32 * 0.618;
        let along = (time * if strong { 0.42 } else { 0.2 } + seed).fract() - 0.5;
        let at = Vec3::new(along * LONG, 0.3 + (seed * 7.3).fract() * 3.0, (seed * 3.7).fract() * 40.0 - 20.0);
        if at.x > 0.0 && at.x < LEE && at.z.abs() < sim::garden::hill::TOWER[0] || at.length() > sim::garden::hill::RIM {
            continue;
        }
        if n % 2 == 0 {
            // 머리가 밝은 줄기라 멈춘 화면에서도 부는 쪽이 보인다.
            let (wide, long) = if strong { (0.34, 4.6) } else { (0.2, 2.4) };
            fx::trail(rig.out, center + turn * at, b.facing, (wide, long), (hex(0xdff6ff), 0.9), n * 29);
        } else {
            rig.material = PLAIN;
            let spin = Quat::from_rotation_y(time * 5.0 + seed) * Quat::from_rotation_x(time * 7.0 + seed);
            rig.turned(Petal, at, spin, Vec3::splat(0.75), hex([0x7fc94a, 0xf2b632][n as usize / 2 % 2]));
        }
    }
}

/// 바닥에 미리 그리는 자리. 낮게 달려올 길과 부채가 날아갈 줄이다.
pub fn omen(out: &mut Vec<Instance>, b: &Boss, at: Vec3, time: f32) {
    if let Some(path) = lane(b) {
        // 땅에 선 사람의 가운데가 이 띠에 들면 맞는다. 화살표가 달릴 쪽으로 흐른다.
        let mut rig = Rig { material: GLOW, ..Rig::new(out, path.center + Vec3::Y * 0.05, Quat::IDENTITY) };
        let (turn, left) = (path.to - path.from, 1.0 - rushed(b));
        let count = (turn.abs() * path.radius / 1.4).ceil();
        for n in 0..(count * left).ceil() as u32 {
            let part = 1.0 - (n as f32 + 0.5) / count;
            let way = Quat::from_rotation_y(path.from + turn * part);
            let out = way * Vec3::X;
            let long = turn.abs() / count * (path.radius + LANE_HALF) + 0.05;
            rig.turned(Box, out * path.radius, way, Vec3::new(LANE_HALF * 2.0, 0.02, long), hex(DANGER) * 0.35);
            for side in [-1.0, 1.0] {
                rig.turned(Box, out * (path.radius + side * (LANE_HALF - 0.06)), way, Vec3::new(0.12, 0.05, long), hex(DANGER));
            }
        }
        for n in 0..(count * left / 2.0) as u32 {
            let part = 1.0 - (n as f32 + 1.0 - (time * 1.5).fract()) * 2.0 / count;
            let way = Quat::from_rotation_y(path.from + turn * part);
            for side in [-1.0, 1.0] {
                rig.turned(Box, way * Vec3::new(path.radius + side * 0.35, 0.02, 0.0), way * Quat::from_rotation_y(side * turn.signum() * 0.8), Vec3::new(0.2, 0.03, 1.0), hex(DANGER));
            }
        }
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
    let (wide, tall) = (h.size * 2.74 * grown, TWISTER_HEIGHT * (0.35 + 0.65 * grown));
    fx::floor(out, at + Vec3::Y * 0.05, h.size * 2.4, (hex(DANGER), 1.0), (2, 0.0));
    fx::lane(out, at + h.way.normalize_or(Vec3::X) * h.size * 1.3, h.way, (1.8, 0.65), (hex(DANGER), 0.9), 1.0);
    // 씨앗은 자리에서 나와야 하지만 움직이면 무늬가 튀므로 갈 쪽에서 얻는다.
    let seed = (h.way.x * 40.0 + h.way.z * 90.0) as i32 as u32;
    fx::bulk(out, (Bulk::Twister, Style::Tint(hex(0xbfeee4))), at + Vec3::Y * (tall / 2.0 + 0.03), Quat::IDENTITY, Vec3::new(wide, tall, wide), 1.0, (seed, 0.0));
    let mut rig = Rig::new(out, at, Quat::IDENTITY);
    for n in 0..9 {
        // 빨려 올라가는 잎
        let up = (time * 0.45 + n as f32 / 9.0).fract();
        let turn = Quat::from_rotation_y(-time * 8.0 + n as f32 * TAU / 3.5);
        let far = wide / 2.0 * (0.35 + 0.65 * up);
        rig.turned(Petal, turn * Vec3::X * far + Vec3::Y * (0.2 + up * tall * 0.95), turn * Quat::from_rotation_x(time * 7.0 + n as f32), Vec3::splat(0.42 * grown * (up * 6.0).min(1.0).min((1.0 - up) * 6.0)), hex([0x7fc94a, 0xf2b632][n % 2]));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 층을 하나 깰 때마다 불과 깃발이 늘고, 도형은 한 방의 한도를 넘지 않는다.
    #[test]
    fn castle_wakes_floor_by_floor() {
        let mut world = World::new(Level::of(Place::Hub));
        world.join(0);
        // 들어선 뒤 불이 동쪽 끝까지 번질 때까지
        (0..240).for_each(|_| world.step([sim::Input::default(); 2]));
        let count = |w: &World| {
            let mut out = vec![];
            awake(&mut out, w, 4.0);
            out.len()
        };
        let mut before = count(&world);
        for place in [Place::Garden, Place::Clock, Place::Crystal, Place::Heart, Place::Throne] {
            world.party.cleared.push(place);
            let now = count(&world);
            assert!(now > before, "{place:?}");
            before = now;
        }
        assert!(crate::models::scenery(&world.level, world.room()).len() + before < 12_000);
    }
}
