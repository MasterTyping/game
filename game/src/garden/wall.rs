//! 성벽 위의 모습. 성가퀴와 깃발이 달리는 길을 따라가고, 풍향계와 바람개비가 갈 곳을 알린다.

use std::f32::consts::FRAC_PI_2;

use glam::{Quat, Vec3};
use sim::garden::wall::{KEEP, OLD, OLD_DEEP, YARD};
use sim::level::Level;

use super::{THEME, WARM, turf};
use crate::dressing::gothic;
use super::yard::{drape, flag};
use crate::models::{Rig, hex, prop, random};
use crate::render::{GRASS, Instance, PLAIN, STONE, WOOD};
use crate::shapes::Shape::*;

/// 성가퀴를 세우는 길의 서쪽 끝, 동쪽 끝, 높이. 옆에서 보는 곳은 북쪽에만 세운다.
const WALKS: [([f32; 2], f32, bool); 8] = [
    ([0.0, 94.0], 0.0, false),
    ([151.0, 177.0], 0.0, false),
    ([185.0, 209.0], 12.0, false),
    ([301.0, 339.0], 12.0, false),
    ([375.0, 389.0], 24.0, false),
    ([391.0, 407.0], 24.0, true),
    ([453.0, 469.0], 24.0, true),
    ([507.0, 529.0], 24.0, false),
];

/// `at`은 방의 서쪽 끝 x다.
pub fn decor(out: &mut Vec<Instance>, _: &Level, at: f32) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(at + x, y, z);
    for (n, ([west, east], y, side)) in WALKS.into_iter().enumerate() {
        for z in [-5.75, 5.75].into_iter().take(if side { 1 } else { 2 }) {
            // 낮은 뜰로 내려가는 곳은 트여 있다.
            if n == 0 && z > 0.0 {
                for [from, to] in [[0.0, 24.0], [34.0, 78.0], [84.0, 94.0]] {
                    gothic::row(out, Crenel, v(from, y - 0.1, z), v(to, y - 0.1, z), Quat::IDENTITY, WARM);
                }
                continue;
            }
            gothic::row(out, Crenel, v(west, y - 0.1, z), v(east, y - 0.1, z), Quat::IDENTITY, WARM);
        }
        for i in 0..=((east - west) / 16.0) as u32 {
            flag(out, v(west + 1.9 + i as f32 * 16.0, y, -6.3), 4.6, THEME.cloths[(n + i as usize) % 5]);
        }
    }
    // 옛 성벽의 부러진 성가퀴와, 멀리서도 보이는 큰 탑
    for (n, [west, east, top]) in OLD.into_iter().enumerate() {
        gothic::row(out, Crenel, v(west + (n % 2) as f32 * 3.0, top - 0.1, OLD_DEEP[0] + 0.3), v(east - (n % 3) as f32 * 2.0, top - 0.1, OLD_DEEP[0] + 0.3), Quat::IDENTITY, WARM);
        if n % 3 == 1 {
            flag(out, v((west + east) / 2.0, top, OLD_DEEP[0] + 0.8), 3.6, THEME.cloths[n % 5]);
        }
    }
    let [west, east, top] = YARD;
    turf(&mut Rig::new(out, Vec3::X * at, Quat::IDENTITY), Vec3::new((west + east - 5.0) / 2.0, top, 10.5), (east - 5.0 - west) / 2.0, 4.5);
    let [low, high] = KEEP;
    let middle = (low + high) / 2.0;
    gothic::roof(out, v(middle.x, high.y, middle.z), high.x - low.x + 3.0, 15.0, 0x54708f);
    for (x, z, turn) in [(low.x - 0.05, middle.z, -FRAC_PI_2), (middle.x, high.z + 0.05, 0.0)] {
        for y in [30.0, 38.0] {
            gothic::window(out, v(x, y, z), Quat::from_rotation_y(turn), [2.2, 5.0], WARM, Some(hex(0xffd98a)));
        }
    }
    // 서쪽에서 보이는 벽에 드리운 천. 달리는 사람을 마주 본다.
    let west = Quat::from_rotation_y(-FRAC_PI_2);
    for (x, y, z, cloth) in [
        (178.5, 9.0, -3.4, 1), (178.5, 9.0, 3.4, 1), (227.5, 13.8, -7.0, 0), (227.5, 13.8, 7.0, 3), (247.5, 13.8, -7.0, 4), (247.5, 13.8, 7.0, 2),
        (265.5, 13.8, -7.0, 1), (265.5, 13.8, 7.0, 1), (361.9, 14.4, -4.4, 0), (361.9, 14.4, 4.4, 0), (389.9, 29.6, -6.8, 2), (389.9, 29.6, 6.8, 2),
    ] {
        drape(out, v(x, y, z), west, THEME.cloths[cloth]);
    }
    for (x, y) in [(265.5, 18.6), (361.5, 18.4), (389.5, 35.4)] {
        prop(out, Pinwheel, v(x, y, 0.0), west, 1.3);
    }

    // 풍향계: 두 팔이 이 기둥을 사이에 두고 오간다.
    let mut rig = Rig { material: WOOD, ..Rig::new(out, v(287.0, 0.0, 0.0), Quat::IDENTITY) };
    rig.part(Cylinder, [0.0, 9.0, 0.0], [0.7, 18.0, 0.7], 0x8a5a34);
    for z in [-3.0, 3.0] {
        rig.part(Box, [0.0, 11.0, z], [18.0, 0.16, 0.3], 0x5d6b78);
    }
    rig.part(Box, [0.0, 11.0, 0.0], [0.5, 0.4, 6.6], 0x5d6b78);
    rig.material = PLAIN;
    rig.part(Box, [0.0, 17.6, 0.0], [4.4, 0.24, 0.24], 0xf2b632);
    rig.turned(Cone, Vec3::new(2.8, 17.6, 0.0), Quat::from_rotation_z(-FRAC_PI_2), Vec3::new(1.1, 1.3, 0.3), hex(0xf0596a));
    rig.part(Box, [-2.2, 17.6, 0.0], [1.0, 1.1, 0.12], 0xf0596a);
    rig.part(Ball, [0.0, 18.3, 0.0], [0.7; 3], 0xf2b632);

    // 무너지는 성벽에서 떨어져 나온 돌. 길 밖에 떠 있다.
    let mut rig = Rig { material: STONE, ..Rig::new(out, Vec3::X * at, Quat::IDENTITY) };
    for x in [408.6, 421.4, 438.6, 451.4, 470.6, 483.4] {
        for i in 0..7 {
            let seed = x as u32 * 10 + i;
            let spot = Vec3::new(x + (random(seed) - 0.5) * 1.6, 22.8 - i as f32 * 1.5, -5.4 + random(seed + 5) * 10.0);
            rig.turned(Rock, spot, Quat::from_rotation_y(i as f32), Vec3::splat(0.5 + random(seed + 9) * 0.9), hex(0xb9a07e));
        }
    }
    // 무대의 문 둘레
    for z in [-3.4, 3.4] {
        prop(out, Pinwheel, v(527.4, 27.0, z), west, 1.6);
        let mut rig = Rig { material: GRASS, ..Rig::new(out, v(527.4, 24.0, z), Quat::IDENTITY) };
        for i in 0..6 {
            let far = z.signum() * (i as f32 * 0.5 - 1.0);
            rig.part(Bush, [-0.2, 0.3, far], [0.9, 0.8, 0.9], [0x4f9e3c, 0x3f8f58][i % 2]);
            rig.turned(Flower, Vec3::new(-0.7, 0.6, far), west, Vec3::splat(0.4), hex([0xff8fb0, 0xffd84a, 0xf7f4ff][i % 3]));
        }
    }
}
