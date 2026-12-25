//! 긴 회랑의 모습. 낮은 턱과 촛대가 달리는 길을 따라가고, 풍향계와 문의 석상이 갈 곳을 알린다.

use std::f32::consts::FRAC_PI_2;

use glam::{Quat, Vec3};
use sim::castle::Place;
use sim::garden::wall::{KEEP, YARD};
use sim::level::Level;

use super::yard::drape;
use super::{THEME, WARM, turf};
use crate::crystal::piece;
use crate::dressing::gothic;
use crate::models::{Rig, hex, random};
use crate::render::{BRICK, Instance, STONE};
use crate::shapes::Shape::*;

/// 가장자리에 턱을 두르는 길의 서쪽 끝, 동쪽 끝, 높이. 옆에서 보는 곳은 북쪽에만 두른다.
const WALKS: [([f32; 2], f32, bool); 8] = [
    ([0.0, 94.0], 0.0, false),
    ([151.0, 177.0], 0.0, false),
    ([185.0, 209.0], 12.0, false),
    ([301.0, 339.0], 12.0, false),
    ([381.0, 389.0], 24.0, true),
    ([391.0, 407.0], 24.0, true),
    ([453.0, 469.0], 24.0, true),
    ([507.0, 529.0], 24.0, false),
];

/// 길가의 촛대. 양옆을 번갈아 선다.
const STANDS: [[f32; 3]; 40] = [
    [9.0, 0.0, -5.0], [24.0, 0.0, 5.0], [33.5, 0.0, -5.0], [43.0, 0.0, 5.0], [52.0, 0.0, -5.0], [62.0, 0.0, 5.0], [71.0, 0.0, -5.0], [84.5, 0.0, 5.0], [92.0, 0.0, -5.0],
    [111.0, 0.0, -3.5], [115.5, 0.0, 3.5], [129.0, 2.0, -3.5], [133.5, 2.0, 3.5], [150.0, 0.0, -5.0], [176.0, 0.0, 5.0], [176.0, 0.0, -5.0],
    [187.0, 12.0, -5.0], [196.0, 12.0, 5.0], [205.0, 12.0, -5.0], [216.0, 12.0, 5.7], [218.0, 12.0, -5.7], [234.0, 12.0, 5.7], [236.0, 12.0, -5.7], [251.0, 12.0, 5.7], [271.5, 12.0, -5.7],
    [303.0, 12.0, -5.2], [317.0, 12.0, 5.2], [329.0, 12.0, -5.2],
    [363.8, 11.5, -5.2], [368.6, 11.0, -5.2], [378.6, 11.0, -5.2],
    [386.0, 24.0, -5.0], [393.0, 24.0, -5.0], [406.0, 24.0, -5.0], [424.0, 24.0, -5.0], [454.0, 24.0, -5.0], [468.0, 24.0, -5.0], [486.0, 24.0, -5.0], [500.0, 24.0, -5.0], [514.0, 24.0, -5.0],
];

/// `at`은 방의 서쪽 끝 x다.
pub fn decor(out: &mut Vec<Instance>, _: &Level, at: f32) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(at + x, y, z);
    super::meadow::stands(out, at, &STANDS);
    // 회랑의 끝을 막은 벽의 장미창
    super::meadow::rose(out, v(172.98, 12.2, 0.0), 1.1);
    let mut rig = Rig { material: BRICK, ..Rig::new(out, Vec3::X * at, Quat::IDENTITY) };
    let mut curb = |[west, east]: [f32; 2], y: f32, z: f32| {
        let count = ((east - west) / 2.0).round();
        for n in 0..count as u32 {
            let x = west + (n as f32 + 0.5) * (east - west) / count;
            piece(&mut rig, Kerb, Vec3::new(x, y + 0.2, z), Quat::IDENTITY, Vec3::new((east - west) / count / 1.984, 3.6, 1.15), hex(THEME.trim));
        }
    };
    for (n, (walk, y, side)) in WALKS.into_iter().enumerate() {
        curb(walk, y, -5.75);
        // 낮은 뜰로 내려가는 곳은 트여 있다.
        if n == 0 {
            [[0.0, 24.0], [34.0, 78.0], [84.0, 94.0]].into_iter().for_each(|w| curb(w, y, 5.75));
        } else if !side {
            curb(walk, y, 5.75);
        }
    }
    // 가로막은 벽은 방의 끝에서 멎는다. 그 뒤로 물러선 껍데기까지 이어 틈을 막는다.
    rig.material = THEME.wall.0;
    for (x, low, high, thick) in [(173.5, -6.0, 16.0, 1.0), (228.0, 0.0, 17.0, 0.8), (248.0, 0.0, 17.0, 0.8), (266.0, 0.0, 17.0, 0.8), (362.4, 0.0, 18.0, 0.8), (390.4, 24.0, 32.0, 0.8)] {
        for z in [-16.55, 16.55] {
            rig.part(Box, [x, (low + high) / 2.0, z], [thick, high - low, 1.1], THEME.wall.1);
        }
    }
    let [west, east, top] = YARD;
    turf(&mut Rig::new(out, Vec3::X * at, Quat::IDENTITY), Vec3::new((west + east - 5.0) / 2.0, top, 10.5), (east - 5.0 - west) / 2.0, 4.5);
    let [low, high] = KEEP;
    let middle = (low + high) / 2.0;
    for (x, z, turn) in [(low.x - 0.05, middle.z, -FRAC_PI_2), (middle.x, high.z + 0.05, 0.0)] {
        for y in [30.0, 38.0] {
            gothic::window(out, v(x, y, z), Quat::from_rotation_y(turn), [2.2, 5.0], WARM, Some(hex(gothic::style(Place::Garden).panes[0])));
        }
    }
    // 서쪽에서 보이는 벽에 드리운 천. 달리는 사람을 마주 본다.
    let west = Quat::from_rotation_y(-FRAC_PI_2);
    for (x, y, z, cloth) in [
        (172.9, 13.8, -5.0, 2), (172.9, 13.8, 5.0, 2), (178.5, 9.0, -3.4, 2), (178.5, 9.0, 3.4, 2), (227.5, 13.8, -7.0, 0), (227.5, 13.8, 7.0, 3), (247.5, 13.8, -7.0, 4), (247.5, 13.8, 7.0, 2),
        (265.5, 13.8, -7.0, 0), (265.5, 13.8, 7.0, 0), (361.9, 14.4, -4.4, 0), (361.9, 14.4, 4.4, 0), (389.9, 29.6, -6.8, 2), (389.9, 29.6, 6.8, 2),
    ] {
        drape(out, v(x, y, z), west, THEME.cloths[cloth]);
    }
    // 진짜로 불어야 하는 것과 헷갈리지 않게 문틀에는 바람개비를 달지 않는다.

    // 풍향계: 두 팔이 이 기둥을 사이에 두고 오간다.
    let mut rig = Rig::new(out, v(287.0, 0.0, 0.0), Quat::IDENTITY);
    for n in 0..5 {
        rig.part(Shaft, [0.0, n as f32 * 3.5, 0.0], [0.8, 0.875, 0.8], WARM);
    }
    // 가로대는 쇠빛으로 물들인 각재다.
    for z in [-3.0, 3.0] {
        for n in 0..4 {
            rig.turned(Shaft, Vec3::new(9.0 - n as f32 * 4.5, 11.0, z), Quat::from_rotation_z(FRAC_PI_2), Vec3::new(0.24, 1.125, 0.34), hex(0x9aa4b4));
        }
    }
    rig.turned(Shaft, Vec3::new(0.0, 11.0, -3.3), Quat::from_rotation_x(FRAC_PI_2), Vec3::new(0.5, 1.65, 0.45), hex(0x9aa4b4));
    rig.part(Vane, [0.0, 17.9, 0.0], [1.15; 3], WARM);

    // 무너지는 성벽에서 떨어져 나온 돌. 길 밖에 떠 있다.
    let mut rig = Rig { material: STONE, ..Rig::new(out, Vec3::X * at, Quat::IDENTITY) };
    for x in [408.6, 421.4, 438.6, 451.4, 470.6, 483.4] {
        for i in 0..7 {
            let seed = x as u32 * 10 + i;
            let spot = Vec3::new(x + (random(seed) - 0.5) * 1.6, 22.8 - i as f32 * 1.5, -5.4 + random(seed + 5) * 10.0);
            rig.turned(Crag, spot, Quat::from_rotation_y(i as f32), Vec3::splat(0.6 + random(seed + 9) * 1.1), Vec3::ONE);
        }
    }
    // 무대의 문을 지키는 석상과 촛불
    rig.material = BRICK;
    for z in [-4.6, 4.6] {
        rig.turned(HoodedStatue, Vec3::new(528.4, 24.0, z), west, Vec3::splat(1.3), hex(THEME.trim));
    }
    super::meadow::stands(out, at, &[[527.6, 24.0, -2.9], [527.6, 24.0, 2.9]]);
}
