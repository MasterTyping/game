//! 지하 서고인 미로: 석관처럼 덮은 낮은 벽, 촛대와 책장과 석상, 길을 알리는 돌과 팻말.

use glam::{Quat, Vec3};
use sim::castle::Place;
use sim::level::{Level, Look, SwitchKind};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

use super::THEME;
use super::meadow::stands;
use crate::dressing::gothic;
use crate::models::{Rig, guidepost, hex, random};
use crate::render::{BRICK, Instance, PLAIN, STONE};
use crate::shapes::Shape::*;

/// 남서, 북서, 북동, 남동 뜰의 색돌. 등불 둘레와 들어서는 길목에 깔아, 어느 뜰인지 색으로 안다.
const INLAYS: [(u32, [[f32; 2]; 2]); 4] = [
    (0x8a82a0, [[14.0, 27.0], [24.4, 21.0]]),
    (0x7c90a8, [[24.0, -9.5], [9.5, -9.0]]),
    (0xa8987c, [[50.5, -20.0], [40.8, -28.5]]),
    (0x7c9c90, [[62.0, 30.0], [42.5, 8.6]]),
];

/// 뜰과 십자 길의 구석에 선 촛대. 위에서 볼 때 길을 따라 불빛이 이어진다.
const STANDS: [[f32; 3]; 45] = [
    [28.8, 0.0, 30.8], [35.2, 0.0, 21.0], [28.8, 0.0, 14.5], [35.2, 0.0, 7.0], [28.8, 0.0, -9.0], [35.2, 0.0, -15.0], [28.8, 0.0, -22.0], [35.2, 0.0, -23.5],
    [4.0, 0.0, 3.4], [14.5, 0.0, 3.4], [26.0, 0.0, -3.3], [38.6, 0.0, 3.3], [46.0, 0.0, -3.3], [51.5, 0.0, 3.3], [60.0, 0.0, -3.3],
    [0.8, 0.0, 31.0], [0.8, 0.0, 18.0], [10.0, 0.0, 31.0], [25.6, 0.0, 18.0], [18.5, 0.0, 31.0], [25.6, 0.0, 6.4], [10.3, 0.0, 15.2],
    [0.8, 0.0, -6.4], [0.8, 0.0, -17.0], [11.6, 0.0, -8.0], [11.6, 0.0, -18.0], [14.4, 0.0, -14.0], [19.2, 0.0, -21.0], [25.7, 0.0, -31.0], [25.7, 0.0, -24.0], [25.7, 0.0, -13.2],
    [38.4, 0.0, -6.4], [38.4, 0.0, -18.0], [45.0, 0.0, -31.2], [54.0, 0.0, -31.2], [63.1, 0.0, -31.2], [63.1, 0.0, -18.0], [46.0, 0.0, -23.2],
    [53.0, 0.0, 6.4], [63.1, 0.0, 6.4], [38.4, 0.0, 23.0], [45.0, 0.0, 31.0], [54.0, 0.0, 31.0], [57.0, 0.0, 17.0], [44.5, 0.0, 17.0],
];

/// 책장과 석상 사이, 긴 통로의 낮은 벽 위에 선 촛대.
const SHELVES: [[f32; 3]; 12] = [
    [66.4, 2.2, 6.5], [68.0, 2.2, -6.5], [78.0, 2.2, 6.5], [89.0, 2.2, -6.5], [99.0, 2.2, 6.5], [109.0, 2.2, -6.5], [119.0, 2.2, 6.5], [131.0, 2.2, -6.5], [139.0, 2.2, 6.5], [147.0, 2.2, -6.5], [158.5, 2.2, 6.5], [163.2, 2.2, -6.5],
];
/// 달아나는 사람을 내려다보는 석상. 끝이 가까울수록 촘촘하다.
const MOURNERS: [f32; 10] = [72.0, 86.0, 104.0, 112.0, 128.0, 142.0, 150.0, 156.0, 161.0, 165.0];

/// `at`은 방의 서쪽 끝 x다.
pub fn decor(out: &mut Vec<Instance>, level: &Level, at: f32) {
    let west = at;
    let mut seed = 9000;
    let mut next = || {
        seed += 1;
        random(seed)
    };
    let candle = hex(gothic::style(Place::Garden).lamp);
    stands(out, at, &STANDS);
    stands(out, at, &SHELVES);
    // 낮은 벽은 줄지어 누운 석관이다. 옆면에는 벽감을 파고, 위에서 길이 읽히게 옅은 뚜껑을 덮는다.
    for b in level.blocks.iter().filter(|b| b.look == Look::Hedge && super::maze(b.center.x)) {
        let side = b.half.x < b.half.z;
        let (long, thick) = if side { (b.half.z, b.half.x) } else { (b.half.x, b.half.z) };
        let top = b.center.y + b.half.y;
        let turn = b.rot * Quat::from_rotation_y(if side { FRAC_PI_2 } else { 0.0 });
        let foot = b.center.with_y(0.0);
        let mut rig = Rig { material: BRICK, ..Rig::new(out, foot, turn) };
        rig.part(Box, [0.0, top - 0.04, 0.0], [long * 2.0 + 0.16, 0.16, thick * 2.0 + 0.16], THEME.trim);
        // 가운데는 짙은 석판이라, 위에서 보면 옅은 테를 두른 벽이 바닥과 갈린다.
        rig.part(Box, [0.0, top - 0.02, 0.0], [long * 2.0 - 0.3, 0.2, thick * 2.0 - 0.3], 0x4c5258);
        if top < 1.0 {
            continue;
        }
        rig.material = STONE;
        let (count, rows) = ((long / 2.0).floor() as u32, (top / 3.0).ceil());
        for face in [-1.0, 1.0] {
            let out = turn * Vec3::Z * face;
            // 방의 바깥을 보는 면은 아무도 보지 못한다.
            let p = foot + out * (thick + 0.5) - Vec3::X * west;
            if !(0.0..170.0).contains(&p.x) || p.z.abs() > if p.x > 65.0 { 6.0 } else { 32.0 } {
                continue;
            }
            for n in 0..count * rows as u32 {
                let (n, row) = (n % count, (n / count) as f32);
                let x = (n as f32 + 0.5 - count as f32 / 2.0) * long * 2.0 / count as f32;
                rig.turned(Alcove, Vec3::new(x, row * top / rows + 0.05, face * thick), Quat::from_rotation_y(if face < 0.0 { PI } else { 0.0 }), Vec3::new(0.95, (top / rows - 0.2) / 2.7, 0.45), hex(THEME.wall.1));
            }
        }
        if (top - 2.2).abs() > 0.01 {
            continue;
        }
        // 양 끝을 막는 돌기둥. 벽 속에 묻혀 있어 길을 좁히지 않는다.
        if long > 2.0 {
            for end in [-1.0, 1.0] {
                rig.turned(GatePost, Vec3::X * end * (long - thick), Quat::IDENTITY, Vec3::new(thick * 2.0 + 0.14, 1.0, thick * 2.0 + 0.14), Vec3::new(0.58, 0.68, 0.82));
            }
        }
        // 뚜껑 위의 촛불과 책. 북쪽에 선 사람을 가리지 않게 낮은 것만 놓는다.
        if (foot.x - west) < 65.0 {
            for n in 0..(long / 4.0) as u32 {
                let spot = foot + turn * Vec3::X * ((n as f32 + 0.3 + next() * 0.4) * 8.0 - long) + Vec3::Y * (top + 0.04);
                if level.switches.iter().any(|s| s.pos.distance(spot) < 3.0) || level.signs.iter().any(|s| (s.pos - spot).with_y(0.0).length() < 3.5) {
                    continue;
                }
                candles(out, spot, Quat::from_rotation_y(next() * TAU), candle);
            }
        }
    }

    let mut rig = Rig::new(out, Vec3::X * at, Quat::IDENTITY);
    // 뜰마다 다른 색돌
    rig.material = STONE;
    for (color, spots) in INLAYS {
        for [x, z] in spots {
            for (size, turn, color) in [(3.0, 0.0, color), (2.1, FRAC_PI_4, THEME.trim), (1.4, 0.0, color)] {
                rig.turned(Box, Vec3::new(x, 0.005 + (3.0 - size) * 0.008, z), Quat::from_rotation_y(turn), Vec3::new(size, 0.02, size), hex(color));
            }
        }
    }

    // 십자 길에만 돌을 깔아 뜰과 구별한다.
    rig.material = STONE;
    for n in 0..29 {
        let far = -30.0 + n as f32 * 2.1;
        for (x, z) in [(32.0, far), (32.0 + far, 0.0)] {
            if x > 1.0 && (x - 32.0).abs().max(z.abs()) > 2.8 {
                let wide = 1.5 + next() * 0.4;
                rig.turned(Setts, Vec3::new(x + (next() - 0.5) * 0.7, 0.01, z + (next() - 0.5) * 0.7), Quat::IDENTITY, Vec3::new(wide * 1.15, 1.0, wide), Vec3::ONE);
            }
        }
    }

    // 뜰로 들어가는 길목의 팻말. 길 가장자리에 둔다.
    for (x, z, turn) in [(28.9, 7.2, PI), (13.6, -3.2, FRAC_PI_2), (35.1, -25.4, 0.0), (45.4, 3.2, -FRAC_PI_2), (55.0, 3.2, -FRAC_PI_2), (62.6, -3.6, 0.0)] {
        guidepost(out, Vec3::new(at + x, 0.0, z), Quat::from_rotation_y(turn), 1.2);
    }
    // 높이 건 화로를 받치는 돌 선반
    let mut rig = Rig { material: STONE, ..Rig::new(out, Vec3::ZERO, Quat::IDENTITY) };
    for s in level.switches.iter().filter(|s| s.kind == SwitchKind::Brazier && s.pos.y > 2.0 && super::maze(s.pos.x)) {
        let foot = s.pos - Vec3::Y;
        rig.turned(Box, foot - Vec3::Y * 0.15, Quat::IDENTITY, Vec3::new(1.32, 0.3, 1.3), Vec3::ONE);
        rig.turned(Box, (foot - Vec3::Y * 0.3) * Vec3::new(1.0, 0.5, 1.0), Quat::IDENTITY, Vec3::new(0.4, foot.y - 0.3, 0.4), Vec3::ONE);
    }
    // 달아나는 길의 양옆은 책장과 석상이다. 석상은 달려오는 쪽을 비스듬히 본다.
    let mut rig = Rig::new(out, Vec3::X * at, Quat::IDENTITY);
    for side in [-1.0, 1.0] {
        let face = Quat::from_rotation_y(if side < 0.0 { 0.0 } else { PI });
        for n in 0..26 {
            let x = 67.0 + n as f32 * 4.0;
            // 셋에 하나와, 석상이나 촛대가 선 자리는 비운다.
            if n % 3 == 2 || MOURNERS.iter().any(|m| (m - x).abs() < 2.0) || SHELVES.iter().any(|s| s[2] * side > 0.0 && (s[0] - x).abs() < 1.8) {
                continue;
            }
            rig.material = PLAIN;
            rig.turned(Bookcase, Vec3::new(x, 2.24, side * 6.95), face, Vec3::new(1.05, 0.68, 0.8), Vec3::new(0.55, 0.60, 0.70));
        }
        rig.material = BRICK;
        for x in MOURNERS {
            let turn = Quat::from_rotation_y(if side < 0.0 { -0.8 } else { 0.8 - PI });
            rig.turned(HoodedStatue, Vec3::new(x, 2.24, side * 6.5), turn, Vec3::splat(0.95), hex(THEME.trim));
        }
    }
}

/// 돌 위에 녹아 붙은 초 무더기. 심지의 자리는 `assets/dressing/ruins.py`의 candles와 같다.
fn candles(out: &mut Vec<Instance>, at: Vec3, turn: Quat, color: Vec3) {
    const SIZE: f32 = 1.2;
    // 제 불빛에 바래 허연 접시로 보이지 않게 밀랍을 누른다.
    Rig::new(out, at, turn).turned(Candles, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(SIZE), Vec3::new(0.42, 0.38, 0.34));
    for tip in [[-0.07, 0.34, -0.05], [0.09, 0.24, -0.03], [0.0, 0.16, 0.09]] {
        gothic::flames(out, Cone, at + turn * Vec3::from(tip) * SIZE + Vec3::Y * 0.08, Quat::IDENTITY, Vec3::new(0.07, 0.17, 0.07), color);
    }
}
