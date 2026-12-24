//! 앞마당의 모습. 울타리 성의 창과 깃발, 문마다 그 방을 알리는 문장.

use std::f32::consts::{FRAC_PI_2, PI};

use glam::{Quat, Vec3};
use sim::garden::yard::MOUNDS;
use sim::level::Level;

use super::{LEAVES, THEME, WARM, turf};
use crate::dressing::gothic;
use crate::models::{Rig, guidepost, hex, random};
use crate::render::{GRASS, Instance, PLAIN, STONE};
use crate::shapes::Shape::*;

/// 성의 앞면과, 단마다의 서쪽 끝, 동쪽 끝, 높이.
const FRONT: f32 = -2.0;
const DECKS: [[f32; 3]; 3] = [[5.4, 21.4, 24.0], [21.4, 66.6, 12.0], [66.6, 82.0, 24.0]];

/// `at`은 방의 서쪽 끝 x다.
pub fn decor(out: &mut Vec<Instance>, level: &Level, at: f32) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(at + x, y, z);
    for (n, [west, east, top]) in DECKS.into_iter().enumerate() {
        let wide = east - west;
        // 서쪽 끝에는 쏘기 안내판이 걸려 있다.
        for x in [west + 0.6, east - 0.6].into_iter().filter(|x| *x > 7.0) {
            gothic::pillar(out, v(x, 0.0, FRONT), Quat::IDENTITY, top - 1.0, false, WARM);
            vine(out, v(x, 0.0, FRONT + 0.3), top * 0.4, n as u32 * 97 + x as u32);
        }
        // 북쪽 끝의 뾰족한 산울타리
        for i in 0..(wide / 3.2) as u32 {
            prop_bush(out, v(west + 1.6 + i as f32 * 3.2, top + 0.7, -7.7), i);
        }
    }
    for (x, y) in [(13.4, 9.0), (13.4, 16.0), (31.0, 7.5), (50.0, 7.5), (74.3, 8.5), (74.3, 15.5), (69.5, 19.5), (79.1, 19.5)] {
        gothic::window(out, v(x, y, FRONT), Quat::IDENTITY, [1.7, 3.0], WARM, Some(hex(0xe88a34)));
    }
    for (x, y, cloth) in [(9.0, 17.0, 0), (17.8, 17.0, 1), (46.0, 8.6, 3), (54.0, 8.6, 4), (69.5, 13.0, 2), (79.1, 13.0, 0)] {
        drape(out, v(x, y, FRONT + 0.1), Quat::IDENTITY, THEME.cloths[cloth]);
    }
    for (x, y, cloth) in [(6.0, 24.0, 0), (20.6, 24.0, 2), (67.2, 24.0, 3), (81.4, 24.0, 1), (44.6, 31.0, 4), (51.4, 31.0, 0), (92.4, 29.5, 2)] {
        flag(out, v(x, y, -7.6), 4.5, THEME.cloths[cloth]);
    }
    let mut rig = Rig::new(out, Vec3::X * at, Quat::IDENTITY);
    for [west, east, north, south, top] in MOUNDS {
        turf(&mut rig, Vec3::new((west + east) / 2.0, top, (north + south) / 2.0), (east - west) / 2.0, (south - north) / 2.0);
    }
    // 떠 있는 테라스와 종루를 받치는 기둥
    rig.material = PLAIN;
    for (x, foot, head) in [(83.8, 0.0, 29.0), (92.3, 3.8, 29.0), (44.6, 12.0, 30.6), (51.4, 12.0, 30.6)] {
        gothic::pillar(rig.out, Vec3::new(at + x, foot, -8.0), Quat::IDENTITY, head, true, WARM);
    }
    // 승강기가 오르는 레일
    for (x, top) in [(36.0_f32, 11.4_f32), (79.8, 23.4)] {
        let count = (top / 4.0).round();
        for n in 0..count as u32 * 2 {
            let (side, y) = ([-1.7, 1.7][n as usize % 2], (n / 2) as f32 * top / count);
            rig.part(Shaft, [x + side, y, FRONT + 0.12], [0.3, top / count / 4.0, 0.36], WARM);
        }
        for i in 1..(top / 2.5) as u32 {
            rig.turned(Shaft, Vec3::new(x + 1.7, i as f32 * 2.5, FRONT + 0.06), Quat::from_rotation_z(FRAC_PI_2), Vec3::new(0.18, 0.85, 0.18), Vec3::ONE);
        }
    }
    // 첫 팻말은 처음 선 두 사람과 겹치지 않게 앞에 둔다.
    for (x, y, turn) in [(6.6, 0.0, 0.0), (55.5, 12.0, 0.0), (28.6, 12.0, PI)] {
        guidepost(out, v(x, y, if y > 0.0 { -7.2 } else { -1.2 }), Quat::from_rotation_y(turn), 1.3);
    }
    let ways = &level.floor.as_ref().expect("정원이다").passages;
    for (n, way) in ways.iter().take(9).enumerate().filter(|(n, _)| n % 2 == 0) {
        crest(out, way.ends[0].0 + Vec3::new(0.0, 5.7, -0.8), n / 2);
    }
}

/// 문 위의 문장: 나무, 꽃, 산울타리, 바람개비, 깃발.
fn crest(out: &mut Vec<Instance>, at: Vec3, room: usize) {
    let mut rig = Rig { material: STONE, ..Rig::new(out, at, Quat::IDENTITY) };
    rig.part(Roundel, [0.0; 3], [1.0; 3], WARM);
    rig.material = PLAIN;
    // 짙은 나무와 산울타리가 그늘진 돌에 묻히지 않게 밝은 바탕을 댄다.
    rig.turned(Cylinder, Vec3::Z * 0.09, Quat::from_rotation_x(FRAC_PI_2), Vec3::new(1.36, 0.04, 1.36), hex(0xd8c49a));
    match room {
        0 => rig.part(OakTree, [0.0, -0.45, 0.16], [0.25, 0.25, 0.12], WARM),
        1 => rig.part(Bloom, [0.0, 0.0, 0.18], [0.5, 0.5, 0.3], 0xb04c66),
        2 => rig.part(HedgeRow, [0.0, -0.4, 0.16], [0.42, 0.34, 0.14], 0xffffff),
        3 => rig.part(Pinwheel, [0.0, 0.0, 0.25], [0.62; 3], 0xffffff),
        _ => rig.part(Crenel, [0.0, -0.4, 0.16], [0.46, 0.55, 0.2], WARM),
    }
}

/// 벽에 드리운 천.
pub(super) fn drape(out: &mut Vec<Instance>, at: Vec3, turn: Quat, cloth: u32) {
    gothic::banner(out, at + Vec3::Y * 1.5 - turn * Vec3::Z * 0.1, turn, 3.8, hex(cloth) * 0.6);
}

/// 장대 끝의 제비꼬리 깃발. 바람은 늘 동쪽으로 분다.
pub(super) fn flag(out: &mut Vec<Instance>, foot: Vec3, high: f32, cloth: u32) {
    let mut rig = Rig::new(out, foot, Quat::IDENTITY);
    rig.part(Pole, [0.0; 3], [1.0, high / 4.2, 1.0], WARM);
    rig.turned(Streamer, Vec3::new(0.05, high - 0.95, 0.0), Quat::from_rotation_y((foot.x * 1.7).sin() * 0.3), Vec3::new(0.95, 1.0, 1.0), hex(cloth) * 1.3);
}

fn vine(out: &mut Vec<Instance>, foot: Vec3, high: f32, seed: u32) {
    let mut rig = Rig { material: GRASS, ..Rig::new(out, foot, Quat::IDENTITY) };
    for i in 1..=(high / 0.9) as u32 {
        let size = 1.1 - i as f32 * 0.9 / high * 0.4;
        rig.turned(Trail, Vec3::new(random(seed + i) - 0.5, i as f32 * 0.9, 0.0), Quat::IDENTITY, Vec3::new(size * 0.8, 1.1, 1.0), hex(LEAVES[i as usize % 3]));
    }
}

fn prop_bush(out: &mut Vec<Instance>, at: Vec3, n: u32) {
    let mut rig = Rig { material: GRASS, ..Rig::new(out, at, Quat::from_rotation_y(n as f32)) };
    rig.part(Bower, [0.0; 3], [0.85, 0.75, 0.6], LEAVES[n as usize % 3]);
}
