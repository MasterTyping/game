//! 긴 회랑의 모습. 낮은 턱과 촛대가 달리는 길을 따라가고, 풍향계와 문의 석상이 갈 곳을 알린다.

use std::f32::consts::FRAC_PI_2;

use glam::{Quat, Vec3};
use sim::castle::Place;
use sim::garden::wall::{KEEP, OLD, OLD_DEEP, YARD};
use sim::level::Level;

use super::yard::drape;
use super::{THEME, WARM, turf};
use crate::crystal::piece;
use crate::dressing::gothic;
use crate::hall;
use crate::models::{Rig, hex, random};
use crate::render::{BRICK, Instance, PLAIN, STONE};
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
const STANDS: [[f32; 3]; 79] = [
    [9.0, 0.0, -5.0], [24.0, 0.0, 5.0], [33.5, 0.0, -5.0], [43.0, 0.0, 5.0], [52.0, 0.0, -5.0], [62.0, 0.0, 5.0], [71.0, 0.0, -5.0], [84.5, 0.0, 5.0], [92.0, 0.0, -5.0],
    [111.0, 0.0, -3.5], [115.5, 0.0, 3.5], [129.0, 2.0, -3.5], [133.5, 2.0, 3.5], [150.0, 0.0, -5.0], [176.0, 0.0, 5.0], [176.0, 0.0, -5.0],
    [187.0, 12.0, -5.0], [196.0, 12.0, 5.0], [205.0, 12.0, -5.0], [216.0, 12.0, 5.7], [218.0, 12.0, -5.7], [234.0, 12.0, 5.7], [236.0, 12.0, -5.7], [251.0, 12.0, 5.7], [271.5, 12.0, -5.7],
    [303.0, 12.0, -5.2], [317.0, 12.0, 5.2], [329.0, 12.0, -5.2],
    [363.8, 11.5, -5.2], [368.6, 11.0, -5.2], [378.6, 11.0, -5.2],
    [386.0, 24.0, -5.0], [393.0, 24.0, -5.0], [406.0, 24.0, -5.0], [424.0, 24.0, -5.0], [454.0, 24.0, -5.0], [468.0, 24.0, -5.0], [486.0, 24.0, -5.0], [500.0, 24.0, -5.0], [514.0, 24.0, -5.0],
    // 낮은 뜰
    [28.0, -2.2, 6.8], [36.0, -2.2, 14.2], [46.0, -2.2, 6.8], [56.5, -2.2, 14.2], [62.0, -2.2, 6.8], [72.0, -2.2, 14.2], [77.5, -2.2, 6.8], [82.0, -2.2, 14.2],
    // 복도의 낮은 담 위와, 두 줄 다리의 문 사이
    [157.0, 2.2, -4.8], [161.0, 2.2, 4.8], [166.0, 2.2, -4.8], [171.0, 2.2, 4.8], [208.0, 12.0, 5.0], [224.0, 12.0, -5.7], [226.0, 12.0, 5.7], [245.0, 12.0, -5.7], [259.0, 12.0, 5.7], [264.0, 12.0, -5.7], [264.0, 12.0, 5.7], [273.0, 12.0, 5.7],
    // 씨앗 비와 도개교 앞
    [307.0, 12.0, 5.2], [313.0, 12.0, -5.2], [323.0, 12.0, 5.2], [332.0, 12.0, 5.2], [338.6, 12.0, -5.2],
    // 무너지는 성벽. 비스듬히 돌아보는 눈에서 먼 북쪽에 많이 세운다.
    [399.5, 24.0, -5.0], [431.0, 24.0, -5.0], [437.0, 24.0, -5.0], [461.0, 24.0, -5.0], [493.0, 24.0, -5.0], [507.0, 24.0, -5.0],
    [404.0, 24.0, 5.0], [424.0, 24.0, 5.0], [434.0, 24.0, 5.0], [457.0, 24.0, 5.0], [467.0, 24.0, 5.0], [488.0, 24.0, 5.0], [499.0, 24.0, 5.0], [521.0, 24.0, -5.0],
];

/// `at`은 방의 서쪽 끝 x다.
pub fn decor(out: &mut Vec<Instance>, _: &Level, at: f32) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(at + x, y, z);
    super::meadow::stands(out, at, &STANDS);
    // 회랑의 끝을 막은 벽을 둥근 천장까지 올리고, 처음부터 빛나는 큰 창 셋을 낸다. 가운데 창의 턱은 안내판보다 높다.
    let facing = Quat::from_rotation_y(-FRAC_PI_2);
    let pane = hex(gothic::style(Place::Garden).panes[0]) * 3.2;
    for (y, z, wide, tall) in [(9.2, 0.0, 2.1, 1.36), (4.6, -11.4, 1.7, 1.5), (4.6, 11.4, 1.7, 1.5)] {
        hall::window(out, v(172.95, y, z), facing, Vec3::new(wide, tall, 1.0), hex(THEME.trim), pane);
    }
    Rig { material: THEME.wall.0, ..Rig::new(out, v(173.5, 19.5, 0.0), Quat::IDENTITY) }.part(Box, [0.0; 3], [0.9, 7.0, 34.1], THEME.wall.1);
    // 높은 길 밑의 바닥. 축대의 발이 허공에 뜬 바위로 보이지 않고 성의 아래층에 선다.
    Rig { material: THEME.floor.0, ..Rig::new(out, v(357.0, -0.4, 0.0), Quat::IDENTITY) }.part(Box, [0.0; 3], [346.0, 0.7, 34.1], THEME.floor.1);
    for (x, z) in [(212.0, 8.4), (241.0, 0.0), (281.0, 7.0), (293.0, -7.0), (345.0, -8.0), (357.0, 9.0), (411.0, 9.0), (418.0, -3.0), (430.0, 10.5), (447.0, 9.0), (461.0, 10.5), (473.0, 8.0), (481.0, -3.0), (497.0, 10.5), (515.0, 10.5)] {
        brazier(out, v(x, -0.05, z));
    }
    // 옛 성벽: 앞면에는 막힌 홍예를, 윗면의 북쪽 끝에는 부러진 기둥과 깨진 돌을 남긴다.
    for (n, [west, east, top]) in OLD.into_iter().enumerate() {
        let tall = (top + 0.1).min(6.4);
        if tall > 3.0 {
            super::meadow::arcade(out, v((west + east) / 2.0, top - 0.35 - tall.min(top - 0.4), OLD_DEEP[1]), 0.0, east - west - 1.0, tall.min(top - 0.4));
        }
        if top > 20.0 || n % 3 == 1 {
            super::meadow::column(out, v(if n % 2 == 0 { west + 1.4 } else { east - 1.4 }, top, OLD_DEEP[0] + 0.8), n as f32, 1.3);
            super::meadow::rubble(out, v((west + east) / 2.0, top, OLD_DEEP[0] + 1.0), 0.9);
        }
    }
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
    // 도개교 너머의 벽등. 바닥이 끊긴 자리라 촛대를 세울 곳이 없다.
    for z in [-7.0, 7.0] {
        gothic::lamp(out, v(361.98, 14.6, z), facing, 0.0, gothic::style(Place::Garden).lamp);
    }
    // 서쪽에서 보이는 벽에 드리운 천. 달리는 사람을 마주 본다.
    for (x, y, z, cloth) in [
        (178.5, 9.0, -3.4, 2), (178.5, 9.0, 3.4, 2), (227.5, 13.8, -7.0, 0), (227.5, 13.8, 7.0, 3), (247.5, 13.8, -7.0, 4), (247.5, 13.8, 7.0, 2),
        (265.5, 13.8, -7.0, 0), (265.5, 13.8, 7.0, 0), (361.9, 14.4, -4.4, 0), (361.9, 14.4, 4.4, 0), (389.9, 29.6, -6.8, 2), (389.9, 29.6, 6.8, 2),
    ] {
        drape(out, v(x, y, z), facing, THEME.cloths[cloth]);
    }
    // 진짜로 불어야 하는 것과 헷갈리지 않게 문틀에는 바람개비를 달지 않는다.

    // 풍향계: 두 팔이 이 기둥을 사이에 두고 오간다.
    let mut rig = Rig::new(out, v(287.0, 0.0, 0.0), Quat::IDENTITY);
    for n in 0..5 {
        rig.part(Shaft, [0.0, n as f32 * 3.5, 0.0], [0.8, 0.875, 0.8], WARM);
    }
    // 갈 곳을 알리는 등불. 두 팔은 기둥의 양옆을 지난다.
    gothic::lamp(rig.out, v(286.65, 13.8, 0.0), facing, 0.0, gothic::style(Place::Garden).lamp);
    // 가로대는 쇠빛으로 물들인 각재다.
    for z in [-3.0, 3.0] {
        for n in 0..4 {
            rig.turned(Shaft, Vec3::new(9.0 - n as f32 * 4.5, 11.0, z), Quat::from_rotation_z(FRAC_PI_2), Vec3::new(0.24, 1.125, 0.34), hex(0x9aa4b4));
        }
    }
    rig.turned(Shaft, Vec3::new(0.0, 11.0, -3.3), Quat::from_rotation_x(FRAC_PI_2), Vec3::new(0.5, 1.65, 0.45), hex(0x9aa4b4));
    rig.part(Vane, [0.0, 17.9, 0.0], [1.15; 3], WARM);

    // 무너지는 성벽에서 떨어져 나온 돌이 아래층의 바닥에 쌓여 있다.
    let mut rig = Rig { material: STONE, ..Rig::new(out, Vec3::X * at, Quat::IDENTITY) };
    for x in [408.6, 421.4, 438.6, 451.4, 470.6, 483.4] {
        for i in 0..7 {
            let seed = x as u32 * 10 + i;
            let spot = Vec3::new(x + (random(seed) - 0.5) * 5.0, 0.1, -5.4 + random(seed + 5) * 14.0);
            rig.turned(Crag, spot, Quat::from_rotation_y(i as f32), Vec3::splat(0.6 + random(seed + 9) * 1.1), Vec3::ONE);
        }
    }
    // 무대의 문을 지키는 석상과 촛불
    rig.material = BRICK;
    for z in [-4.6, 4.6] {
        rig.turned(HoodedStatue, Vec3::new(528.4, 24.0, z), facing, Vec3::splat(1.3), hex(THEME.trim));
    }
    super::meadow::stands(out, at, &[[527.6, 24.0, -2.9], [527.6, 24.0, 2.9]]);
}

/// 아래층의 바닥을 비추는 화로.
fn brazier(out: &mut Vec<Instance>, at: Vec3) {
    let color = hex(gothic::style(Place::Garden).lamp);
    Rig { material: PLAIN, ..Rig::new(out, at, Quat::IDENTITY) }.turned(Brazier, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(1.6), Vec3::ONE);
    for (x, tall) in [(-0.2, 0.9), (0.05, 1.3), (0.25, 0.8)] {
        gothic::flames(out, Cone, at + Vec3::new(x, 2.0 + tall / 2.0, x * 0.6), Quat::IDENTITY, Vec3::new(0.45, tall, 0.45), color);
    }
}
