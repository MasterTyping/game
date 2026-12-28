//! 세 팔의 홀. 둥근 네거리 하나와, 거기서 뻗은 속 빈 통과 쇠우리 화덕과 국자 다리다.
//!
//! 지나갈 자리는 어느 기계에서나 금빛 문틀이다. 통에서는 격자의 구멍, 화덕에서는 아가리가 그렇다. 켠 팔은 등불이 따뜻하게 밝아진다.

use glam::{Quat, Vec3};
use sim::World;
use sim::rpg::Element;
use sim::heart::arms::{AROUND, AXLE, BEAM, BOWL, BROW, FIN, FORGE, GRATES, HINGE, HOLE, HUB, LONG, REACH, REST, ROUND};
use sim::heart::layout::HALL;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_3, PI};

use super::stump::{EMBER, beckon, caged, candle, path, stone, summon};
use super::{THEME, bank};
use crate::dressing::heart as relics;
use crate::models::{Rig, hex, instance};
use crate::render::{BRICK, GLOW, Instance, PLAIN};
use crate::shapes::Shape::*;
use crate::{devices, forms, fx};

/// 국자의 두 돛대. 굴대 곁에 서서 다리를 사슬로 든다.
const MAST: f32 = 15.0;

pub fn decor(out: &mut Vec<Instance>) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(HALL + x, y, z);
    let still = Quat::IDENTITY;
    for (x, turn) in [(-1.03, FRAC_PI_2), (125.03, -FRAC_PI_2)] {
        bank(out, HALL + x, -3.0, turn, Vec3::new(1.4, 2.0, 1.5), &[-18.0, -30.0, -42.0, -54.0]);
    }
    out.push(instance(ArmsHub, HUB, still, Vec3::ONE, Vec3::splat(0.92).extend(1.0), PLAIN));
    out.push(instance(ArmsForge, FORGE, still, Vec3::ONE, Vec3::splat(1.0).extend(1.0), PLAIN));
    // 두 탑의 밑은 구덩이의 어둠까지 이어진다.
    for (at, r) in [(HUB, 11.0), (FORGE, 5.0)] {
        Rig { material: BRICK, ..Rig::new(out, at, still) }.part(Cylinder, [0.0, -52.0, 0.0], [r * 2.0, 45.0, r * 2.0], THEME.wall.1);
    }
    for (x, y, z, [wide, deep]) in [(46.4, 0.0, 0.0, [5.2, 6.4]), (9.6, 0.0, 0.0, [13.2, 10.0]), (82.7, 0.0, 0.0, [15.4, 8.0]), (113.2, 0.0, 0.0, [15.6, 10.0])] {
        for k in 0..(wide / 5.0) as i32 {
            let count = (wide / 5.0f32).floor();
            path(out, Causeway, v(x - wide / 2.0 + wide / count * (k as f32 + 0.5), y, z), still, Vec3::new(wide / count / 4.83, 1.0, deep / 13.6));
        }
    }
    let across = Quat::from_rotation_y(FRAC_PI_2);
    for z in [-14.4, -17.4] {
        path(out, Causeway, v(62.0, 0.0, z), across, Vec3::new(3.0 / 4.83, 1.0, 6.0 / 13.6));
    }
    // 층계참을 받친 까치발 기둥
    for (x, z, size) in [(9.0, 0.0, 1.9), (82.0, 0.0, 1.5), (113.0, 0.0, 1.9)] {
        for turn in [0.0, PI] {
            stone(out, TierPier, v(x, -1.0, z), Quat::from_rotation_y(turn), Vec3::new(size * 1.6, 2.2, size * 1.4));
        }
    }
    for x in GRATES {
        out.push(instance(ArmsPorch, v(x - 0.5, 0.0, 0.0), still, Vec3::ONE, Vec3::splat(1.25).extend(1.0), PLAIN));
        // 석벽의 어깨에서 천장으로 매단 사슬
        for z in [-7.4, 7.4] {
            devices::cord(out, CordChain, v(x - 0.5, 9.5, z), v(x - 0.5, 34.0, z * 1.5), 2.2);
        }
    }
    // 벼랑: 깎아지른 바위 위에 무너진 사당이 섰다.
    for (x, z, turn, size) in [(62.0, -53.0, 0.0, [15.0, 6.6]), (58.0, -58.5, 1.1, [9.0, 5.0]), (66.5, -58.0, 2.3, [9.0, 5.2])] {
        let mut rig = Rig { material: BRICK, ..Rig::new(out, v(x, 0.0, z), still) };
        rig.turned(Rock, Vec3::Y * (BROW - 5.8), Quat::from_rotation_y(turn), Vec3::new(size[0] / 2.0, 11.0, size[1]), hex(THEME.wall.1));
    }
    path(out, Causeway, v(62.0, BROW, -47.3), across, Vec3::new(5.4 / 4.83, 1.0, 10.0 / 13.6));
    path(out, Causeway, v(62.0, BROW, -43.5), across, Vec3::new(2.2 / 4.83, 1.0, 6.0 / 13.6));
    for z in [-52.4, -57.0, -61.6] {
        path(out, Causeway, v(62.0, BROW + 0.6, z), across, Vec3::new(4.6 / 4.83, 1.0, 14.0 / 13.6));
    }
    for (x, turn) in [(56.6, 0.5), (67.4, -0.5)] {
        out.push(instance(HoodedStatue, v(x, BROW + 0.6, -61.4), Quat::from_rotation_y(turn), Vec3::splat(2.0), hex(THEME.trim).extend(1.0), BRICK));
        candle(out, v(x, BROW + 0.6, -58.4));
        candle(out, v(x * 0.8 + 62.0 * 0.2, BROW, -45.6));
    }
    for (x, z) in [(4.4, 3.9), (4.4, -3.9), (15.2, 4.2), (47.2, 2.7), (47.2, -2.7), (77.6, 3.4), (77.6, -3.4), (119.8, 4.0), (119.8, -4.0), (107.4, -4.3)] {
        candle(out, v(x, 0.0, z));
    }
    // 네거리의 남쪽 난간과 네 귀퉁이의 등
    for (at, turn, long) in sim::heart::arms::rails() {
        stone(out, WellRail, at, turn, Vec3::new(long / 4.8, 1.0, 1.0));
    }
    for deg in [35.0f32, 145.0] {
        let (sin, cos) = deg.to_radians().sin_cos();
        candle(out, HUB + Vec3::new(cos, 0.0, sin) * (ROUND - 2.0));
    }
    // 국자의 두 돛대와 그 사이의 들보
    let mut rig = Rig { material: BRICK, ..Rig::new(out, HINGE, still) };
    for side in [-1.0, 1.0] {
        rig.part(Box, [side * 4.6, MAST / 2.0 - 6.0, -0.6], [1.5, MAST + 12.0, 1.7], THEME.wall.1);
        for y in [0.4, 7.0, MAST] {
            rig.part(Box, [side * 4.6, y, -0.6], [2.0, 0.5, 2.2], THEME.trim);
        }
        rig.turned(Spire, Vec3::new(side * 4.6, MAST + 0.2, -0.6), still, Vec3::new(1.2, 1.5, 1.2), hex(0xd8d6e8));
    }
    rig.part(Box, [0.0, MAST - 1.2, -0.6], [8.4, 0.9, 0.9], THEME.trim);
    for side in [-1.0, 1.0] {
        relics::lamp(out, HINGE + Vec3::new(side * 3.6, 6.6, 0.4), still, 1.2);
    }
}

pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let Some(floor) = &world.level.floor else { return };
    if world.players.iter().any(Option::is_some) && !world.players.iter().flatten().any(|p| p.active() && floor.room(p.pos) == 1) {
        return;
    }
    let v = Vec3::new;
    let (arms, warm) = (&floor.heart.arms, hex(EMBER));
    let bright = Vec3::splat(1.35).extend(1.0);
    let lit = [0, 1, 2].map(|n| arms.lit(world, n));
    let still = Quat::IDENTITY;
    // 통. 값의 가운데가 지은 그대로의 각도다.
    let spun = |set: usize, axis: Vec3| {
        let set = &floor.sets[set];
        Quat::from_axis_angle(axis, (set.was + (set.value - set.was) * t - 0.5) * 2.0 * std::f32::consts::TAU)
    };
    let tube = spun(arms.barrel.sets[0], Vec3::X);
    for n in 0..3 {
        let x = LONG[1] - 4.55 - 9.1 * n as f32;
        out.push(instance(ArmsBarrel, AXLE + v(x, 0.0, 0.0), tube, v(9.13 / 9.0, 1.0, 1.0), bright, PLAIN));
        // 살에 매단 등이 함께 돈다.
        for k in [1.0, 3.0, 5.0] {
            let at = AXLE + Vec3::X * (x + 2.9) + tube * Quat::from_rotation_x((k + 0.5) * FRAC_PI_3) * Vec3::NEG_Y * (REACH - 0.1);
            fx::sprite(out, at, 3.4, (warm, 0.42), (0, 0.0, 0.0));
            caged(out, at, tube * Quat::from_rotation_x((k + 0.5) * FRAC_PI_3) * Vec3::Y, 1.0, hex(0xffd9a0));
        }
    }
    for (n, x) in GRATES.into_iter().enumerate() {
        let turn = spun(arms.barrel.sets[n + 1], Vec3::X);
        // 격자는 뚫린 바닥이 밑에 오도록 지었으므로 제 바닥만큼 더 돌린다.
        let turn = turn * Quat::from_rotation_x(sim::heart::arms::HOLES[n] as f32 * FRAC_PI_3);
        let at = AXLE + v(x, 0.0, 0.0);
        out.push(instance(ArmsGrate, at, turn, Vec3::ONE, Vec3::splat(1.5).extend(1.0), PLAIN));
        let open = 1.0 - (arms.short(world, n).abs() / 0.5).min(1.0);
        let [wide, tall] = HOLE;
        for (z, y) in [(-wide - 0.2, 0.7), (wide + 0.2, 0.7), (-wide - 0.2, 2.4), (wide + 0.2, 2.4), (0.0, tall + 0.2)] {
            fx::sprite(out, at + turn * v(0.4, y - REACH, z), 1.5 + open, (hex(0xffc860), 0.45 + 0.35 * open), (0, 0.0, 0.0));
        }
        // 문이 아직 밑에 오지 않은 칸에는 찍을 바닥쇠가 양쪽에 드러난다. 찍은 쪽으로 구른다.
        let still = floor.sets[arms.barrel.sets[0]].value == floor.sets[arms.barrel.sets[0]].was;
        for z in if !lit[0] && still && open < 0.9 { [-1.7, 1.7].as_slice() } else { &[] } {
            let spot = at + v(4.6, 0.02 - REACH, *z);
            out.push(instance(StrikeDisc, spot, Quat::IDENTITY, Vec3::new(0.66, 1.0, 0.66), Vec3::splat(1.2).extend(1.0), PLAIN));
            beckon(out, world, (spot, Quat::IDENTITY, 0.66), EMBER, 0.6 + 0.25 * (time * 3.0).sin(), time);
        }
        if open > 0.9 {
            fx::floor(out, at + v(0.0, 0.1 - REACH, 0.0), 3.0, (warm, 0.45 + 0.15 * (time * 3.0).sin()), (3, 0.0));
        }
    }
    // 화덕: 바닥의 살 밑에서 불길이 비치고, 지느러미는 밀릴 쪽이 달아오른다.
    let turn = spun(arms.cage.sets[0], Vec3::Y);
    out.push(instance(ArmsCage, FORGE, turn, Vec3::ONE, Vec3::splat(1.4).extend(1.0), PLAIN));
    // 쇠살 밑은 숯이다. 식은 껍질의 틈으로 속불이 숨 쉬고, 두 고리의 살 사이로 불꽃이 핥아 오른다.
    out.push(instance(Cylinder, FORGE - Vec3::Y * 0.2, still, v(12.2, 0.1, 12.2), (hex(0x7a2408) * (0.85 + 0.12 * (time * 1.3).sin())).extend(1.0), GLOW));
    fx::embers(out, FORGE - Vec3::Y * 0.10, 12.2, 1.0, true);
    out.push(instance(ForgeCoals, FORGE, still, Vec3::ONE, Vec3::ONE.extend(1.0), PLAIN));
    for k in 0..14 {
        let (r, a) = ([2.9, 5.6][k % 2], k as f32 * 2.4);
        let at = FORGE + v(r * a.cos(), 0.0, r * a.sin());
        fx::flame(out, at, 0.45 + 0.25 * (time * 0.9 + a * 3.0).sin().abs(), 0.8, 40 + k as u32);
        fx::sprite(out, at, 2.6, (hex(0xff6a28), 0.22), (0, 0.0, 0.0));
    }
    for k in 0..5 {
        let at = FORGE + turn * v(FIN[1] * (k as f32 + 0.6) / 5.0, 3.5, 0.0);
        fx::sprite(out, at, 1.7, (hex(0xff9a50), 0.35), (0, 0.0, 0.0));
    }
    fx::embers(out, FORGE + Vec3::Y * 0.3, 2.0, 0.7, true);
    if !lit[1] {
        // 기름을 바를 자리: 지느러미의 두 뺨 앞 바닥에 어른거리는 둥근 빛.
        for side in [-1.6, 1.6] {
            fx::floor(out, FORGE + turn * v(4.8, 0.14, side), 2.6, (hex(0xffd070), 0.5 + 0.2 * (time * 3.0 + side).sin()), (3, 0.0));
            // 깨진 기름독에서 흐른 기름이 지느러미에 닿고, 그 끝에 불이 옮아 붙어 탄다. 무엇을 바르고 무엇을 던질지 여기서 읽힌다.
            let lie = turn * Quat::from_rotation_y(if side > 0.0 { 0.0 } else { PI });
            let foot = FORGE + turn * v(6.6, 0.0, side * 1.75);
            out.push(instance(ForgeJar, foot, lie, Vec3::ONE, Vec3::splat(1.6).extend(1.0), PLAIN));
            let lick = foot + lie * v(-0.45, 0.05, -1.9);
            fx::flame(out, lick, 0.7, 1.0, 60 + side as u32);
            fx::sprite(out, lick + Vec3::Y * 0.3, 2.8, (hex(0xff9a50), 0.4 + 0.1 * (time * 6.0 + side).sin()), (0, 0.0, 0.0));
        }
    }
    let rise = &floor.sets[arms.around];
    for &(_, at, rot) in rise.blocks.iter().filter(|_| rise.value > 0.0) {
        let (at, rot) = rise.place(t, (at, rot));
        path(out, BankLedge, at + Vec3::Y * 0.3, rot, v(AROUND[1] / 5.0, 0.6, 3.75 / 4.7));
    }
    // 국자. 물받이에서 넘친 물이 두레박에 떨어지는 동안 다리가 들린다.
    let set = &floor.sets[arms.ladle];
    let (at, turn) = set.place(t, (HINGE, Quat::from_rotation_x(REST)));
    out.push(instance(ArmsLadle, at, turn, Vec3::ONE, bright, PLAIN));
    let ring = world.level.anchors[arms.ring].pos;
    out.push(instance(VineRing, ring, Quat::from_rotation_y(FRAC_PI_2), Vec3::ONE, Vec3::splat(1.3).extend(1.0), PLAIN));
    if !lit[2] {
        let held = floor.spells.vine.as_ref().is_some_and(|n| n.until > world.tick && n.tip.distance(ring) < 0.1);
        fx::sprite(out, ring, 3.0, (hex(forms::color(Some(Element::Earth))), if held { 1.0 } else { 0.4 }), (0, 0.0, 0.0));
        summon(out, ring, 0.4, held, time);
    }
    for side in [-1.0, 1.0] {
        devices::cord(out, CordChain, HINGE + v(side * 4.0, MAST - 0.6, -1.4), at + turn * v(side * 2.4, 0.2, -BEAM * 0.62), 1.8);
        for k in 0..6 {
            let spot = at + turn * v(side * 2.4, 0.5, -BEAM * (k as f32 + 0.6) / 6.0);
            fx::sprite(out, spot, 1.3, (warm, 0.5), (0, 0.0, 0.0));
        }
    }
    if arms.fed(world) && !lit[2] {
        let bucket = at + turn * v(5.4, -3.0, 2.4);
        fx::streak(out, (fx::Bulk::Beam, fx::Style::Of(Element::Water)), BOWL - Vec3::Y * 0.4, bucket, 0.3, (0.9, 0.0));
        fx::splash(out, bucket, 1.6, (3, (time * 1.6).fract()));
    }
    // 켠 팔의 끝은 멀리서도 보이게 따뜻해진다.
    for (n, at) in [v(HALL + 6.6, 3.0, 0.0), v(HALL + 118.4, 3.0, 0.0), v(HALL + 62.0, BROW + 3.6, -60.6)].into_iter().enumerate() {
        if lit[n] {
            fx::sprite(out, at, 7.0, (warm, 0.5), (0, 0.0, 0.0));
        }
    }
}
