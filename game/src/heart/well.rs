//! 우물을 두른 갈라진 고리. 쉬어 가는 방이라 움직이는 것은 우물 위의 금 간 종과 두 도개교뿐이다.
//!
//! 한 사람이 지난 만큼 건너편 길의 등이 켜진다. 우물 너머를 보면 짝이 어디까지 왔는지, 내 앞의 길이 어디로 이어지는지 보인다.

use glam::{Quat, Vec3};
use sim::World;
use sim::heart::well::{self, ARC, LEAF, LEVEL, MID, SILL, WIDE};
use std::f32::consts::{FRAC_PI_2, PI};

use super::stump::{EMBER, candle, path, stone};
use super::THEME;
use crate::dressing::heart as relics;
use crate::models::{Rig, hex, instance};
use crate::render::{BRICK, Instance, PLAIN};
use crate::shapes::Shape::*;
use crate::{devices, fx};

/// 종을 매단 높이
const HOOK: f32 = 30.0;
/// 길가의 등이 선 각도들
const LAMPS: [f32; 6] = [22.0, 44.0, 66.0, 88.0, 110.0, 132.0];

pub fn decor(out: &mut Vec<Instance>) {
    let v = Vec3::new;
    let still = Quat::IDENTITY;
    for (n, (at, turn, long)) in well::road().into_iter().enumerate() {
        path(out, Causeway, at, turn * Quat::from_rotation_y(if n % 2 == 0 { 0.0 } else { PI }), v(long / 4.83, 1.0, (WIDE[1] - WIDE[0]) / 13.6));
        // 두 가장자리의 돌난간과, 길을 받친 굵은 홍예
        let out_way = (at - MID).with_y(0.0).normalize();
        for (r, size) in [(WIDE[0] - 0.1, long * WIDE[0] / WIDE[1]), (WIDE[1] + 0.1, long)] {
            let foot = at + out_way * (r - (WIDE[0] + WIDE[1]) / 2.0);
            stone(out, WellRail, foot, turn, v(size / 4.8, 1.0, 1.0));
        }
        if n % 3 == 1 {
            let face = Quat::from_rotation_y((-out_way.x).atan2(-out_way.z));
            stone(out, TierPier, (MID + out_way * 27.0).with_y(at.y - 1.0), face, v(2.2, 1.6, 2.6));
        }
    }
    for side in [-1.0, 1.0] {
        let (top, turn) = well::leaf(side);
        for off in [-(LEAF + SILL) / 2.0, (LEAF + SILL) / 2.0] {
            path(out, BankLedge, top + turn * Vec3::X * off - Vec3::Y * 0.01, turn, v(SILL / 5.0, 0.6, 11.6 / 4.7));
        }
        // 도개교를 감아올리는 문루의 두 기둥
        for z in [-6.3, 6.3] {
            let foot = top + turn * v(-(LEAF / 2.0 + 0.9), 0.0, z);
            let mut rig = Rig { material: BRICK, ..Rig::new(out, foot, turn) };
            rig.part(Box, [0.0, 3.4, 0.0], [1.5, 7.6, 1.5], THEME.wall.1);
            rig.part(Box, [0.0, 7.4, 0.0], [2.0, 0.5, 2.0], THEME.trim);
            rig.turned(Spire, Vec3::Y * 7.6, still, v(1.15, 1.3, 1.15), hex(0xd8d6e8));
            relics::lamp(out, foot + turn * v(0.95, 6.6, 0.0), still, 1.2);
        }
        for deg in LAMPS {
            candle(out, well::at(side, deg, WIDE[1] - 0.9));
        }
        for deg in [33.0, 77.0, 121.0] {
            let foot = well::at(side, deg, WIDE[1] - 0.9);
            let face = (MID - foot).with_y(0.0).normalize();
            out.push(instance(HoodedStatue, foot, Quat::from_rotation_y(face.x.atan2(face.z)), Vec3::splat(1.5), hex(THEME.trim).extend(1.0), BRICK));
        }
    }
    // 북쪽 문과 남쪽 문을 품은 벽. 문은 우물 쪽 난간에 등을 대고 선다.
    for (z, half) in [(-33.6, 3.6), (22.5, 3.2)] {
        let mut rig = Rig { material: BRICK, ..Rig::new(out, v(MID.x, LEVEL, z), still) };
        for side in [-1.0, 1.0] {
            rig.part(Box, [side * (half + 0.5), 2.1, 0.0], [1.4, 4.2, 1.3], THEME.wall.1);
            rig.part(Box, [side * (half + 0.5), 4.3, 0.0], [1.8, 0.4, 1.7], THEME.trim);
        }
    }
    for x in [-9.0f32, 9.0] {
        candle(out, v(MID.x + x * 0.55, LEVEL, -23.2));
        candle(out, v(MID.x + x * 0.55, LEVEL, 32.8));
        relics::lamp(out, v(MID.x + x * 1.4, 17.0, -30.0), still, 1.8);
        devices::cord(out, CordChain, v(MID.x + x * 1.4, 17.0, -30.0), v(MID.x + x * 1.4, 42.0, -30.0), 1.2);
    }
    for k in 0..4 {
        let turn = Quat::from_rotation_y(k as f32 * FRAC_PI_2 + 0.5);
        devices::cord(out, CordChain, v(MID.x, HOOK, 0.0) + turn * Vec3::X * 0.4, v(MID.x, HOOK + 12.0, 0.0) + turn * Vec3::X * 9.0, 2.6);
    }
}

pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let Some(floor) = &world.level.floor else { return };
    let here = |p: &sim::Player| p.active() && floor.room(p.pos) == floor.room(MID);
    if world.players.iter().any(Option::is_some) && !world.players.iter().flatten().any(here) {
        return;
    }
    let warm = hex(EMBER);
    // 종은 아주 느리게 흔들린다. 우물에서 올라오는 바람 때문이다.
    let sway = Quat::from_rotation_z(0.045 * (time * 0.55).sin()) * Quat::from_rotation_x(0.02 * (time * 0.43).cos());
    out.push(instance(WellBell, Vec3::new(MID.x, HOOK, 0.0), sway, Vec3::splat(1.35), Vec3::splat(1.15).extend(1.0), PLAIN));
    for (side, &set) in [-1.0, 1.0].into_iter().zip(&floor.heart.leaves) {
        let (top, turn) = well::leaf(side);
        let (at, turn) = floor.sets[set].place(t, (top, turn));
        out.push(instance(WellLeaf, at, turn, Vec3::ONE, Vec3::splat(1.3).extend(1.0), PLAIN));
        let (foot, still) = well::leaf(side);
        for z in [-4.95, 4.95] {
            devices::cord(out, CordChain, at + turn * Vec3::new(3.3, 0.1, z), foot + still * Vec3::new(-(LEAF / 2.0 + 0.4), 7.2, z * 1.24), 1.6);
        }
        // 내가 지난 만큼 건너편의 등이 켜진다.
        let partner = world.players.iter().flatten().filter(|p| here(p)).filter(|p| (p.pos.x - MID.x) * side < 0.0);
        let gone = partner.map(|p| (p.pos.x - MID.x).abs().atan2(p.pos.z).to_degrees()).fold(0.0, f32::max);
        for (n, deg) in LAMPS.into_iter().enumerate() {
            let at = well::at(side, deg, WIDE[1] - 0.9) + Vec3::Y * 2.2;
            let lit = ((gone - deg) / 6.0 + 1.0).clamp(0.0, 1.0);
            fx::sprite(out, at, 2.0 + 5.0 * lit, (warm, 0.18 + 0.5 * lit), (0, 0.0, 0.0));
            if lit > 0.3 {
                fx::flame(out, at, 1.5 * lit, 1.0, n as u32 * 13);
            }
        }
        // 길의 끝에서 다리를 부르는 둥근 빛
        if floor.sets[set].value > 0.0 {
            fx::floor(out, well::at(side, ARC[1] - 4.0, 28.0) + Vec3::Y * 0.12, 3.4, (warm, 0.5 + 0.2 * (time * 3.0).sin()), (3, 0.0));
        }
    }
    // 우물 밑에서 오르는 희미한 빛
    for n in 0..9 {
        let round = Quat::from_rotation_y(n as f32 * 2.4 + time * 0.05) * Vec3::X * (3.0 + 1.3 * n as f32);
        let at = MID + round - Vec3::Y * (17.0 + 1.5 * (n % 3) as f32);
        fx::sprite(out, at, 17.0, (hex(0x3a4f9a), 0.20 + 0.05 * (time * 0.6 + n as f32).sin()), (0, 0.0, 0.0));
        fx::puff(out, at + Vec3::Y * 3.0, 11.0, Vec3::new(0.10, 0.13, 0.24), (n, 0.35));
    }
}
