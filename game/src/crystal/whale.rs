//! 바닥 밑의 호수와, 사람을 등에 태우고 건너는 늙은 고래.

use glam::{Quat, Vec3};
use sim::World;
use sim::castle::Place;
use sim::crystal::floor::{UNDER, at};
use sim::crystal::whale::{EYES, GATES, LAKE, LEDGE, LOW, PIER, WIDE};
use std::f32::consts::{FRAC_PI_2, PI};

use super::ballroom::{rose, stream};
use super::falls::sheet;
use super::{PANES, THEME, gems, piece};
use crate::dressing::gothic;
use crate::fx;
use crate::models::{Rig, hex, instance, random};
use crate::render::{BRICK, GLOW, Instance, STONE};
use crate::shapes::Shape::*;

const MARBLE: u32 = super::STONES;
const GOLD: u32 = super::IRON;

/// 호수 위의 홍예가 벽에서 시작하는 높이.
const SPRING: f32 = 26.0;
/// 폭포를 뱉는 돌사자의 입.
const MOUTH: f32 = 4.6;
const SPRAY: u32 = 0xb8e4ea;

/// 움직이지 않는 것: 물, 굴의 수정, 큰 방의 창과 폭포.
pub fn decor(out: &mut Vec<Instance>) {
    let v = |x: f32, y: f32, z: f32| at(UNDER, x, y, z);
    stream(out, Box, v((PIER + LEDGE) / 2.0, LAKE - 0.1, 0.0), Vec3::new(LEDGE - PIER + 0.2, 0.2, WIDE * 2.0), 1.0);
    for side in [-1.0f32, 1.0] {
        let turn = Quat::from_rotation_y(if side > 0.0 { PI } else { 0.0 });
        stream(out, Box, v(PIER / 2.0, LAKE - 0.1, side * 11.5), Vec3::new(PIER, 0.2, 7.0), 1.0);
        for i in 0..9 {
            // 낮은 굴: 벽에서 자란 커다란 수정
            let x = 5.0 + i as f32 * 8.6;
            // 벽에 박힌 눈의 둘레는 비운다.
            let clear = |x: f32| EYES[1].iter().all(|e| (e.x - x).abs() > 3.0 || e.z * side < 0.0);
            if clear(x + 4.3) {
                gothic::lamp(out, v(x + 4.3, LAKE + 4.0, side * (WIDE - 0.02)), turn, 0.0, gothic::style(Place::Crystal).lamp);
            }
            if GATES.iter().all(|g| (g.0 - x).abs() > 3.0) && clear(x) {
                let mut rig = Rig::new(out, v(x, LAKE, side * (WIDE - 1.2)), Quat::from_rotation_x(-side * 0.35));
                gems(&mut rig, Vec3::ZERO, 2.4 + random(i + 7) * 2.2, i);
            }
        }
        for i in 0..5 {
            // 큰 방: 높은 창과 창 사이의 폭포
            let x = 90.0 + i as f32 * 11.0;
            gothic::window(out, v(x, 17.0, side * (WIDE - 0.02)), turn, [5.0, 18.0], MARBLE, Some(hex(PANES[i as usize % 3])));
            gothic::pillar(out, v(x + 5.5, LOW - 2.0, side * (WIDE - 0.02)), turn, SPRING, true, MARBLE);
            if i % 2 == 1 {
                let mut rig = Rig::new(out, Vec3::ZERO, Quat::IDENTITY);
                for near in [-1.2, 1.2] {
                    piece(&mut rig, LionSpout, v(x + near, MOUTH, side * (WIDE - 0.1)), turn, Vec3::splat(1.7), Vec3::ONE);
                }
            }
        }
        // 위층 옆의 물길. 굴의 천장을 가린다.
        stream(out, Box, v(40.0, 6.03, side * 10.0), Vec3::new(80.0, 0.06, 9.6), 1.0);
        // 나가는 둑의 양옆으로 떨어지는 물의 머리
        stream(out, Box, v(LEDGE + 4.8, -0.4, side * 11.5), Vec3::new(9.4, 0.3, 6.4), 1.0);
    }
    // 호수 위의 돌 천장
    for i in 0..5 {
        let (at, size) = (v(90.0 + i as f32 * 11.0, SPRING + 8.0, 0.0), Vec3::new(11.0 / 8.0, 8.0 / 4.5, WIDE * 2.0 / 12.0));
        out.push(instance(HallRibs, at, Quat::IDENTITY, size, hex(MARBLE).extend(1.0), BRICK));
        out.push(instance(HallWeb, at, Quat::IDENTITY, size, hex(THEME.wall.1).extend(1.0), STONE));
    }
    // 멀리서부터 보이는 장미창과, 나루와 나가는 둑의 촛대
    rose(out, v(139.9, 19.0, 0.0), Quat::from_rotation_y(-FRAC_PI_2), 9.5);
    let shore = [(133.5, 0.0, -6.5), (133.5, 0.0, 6.5), (12.6, LOW, -7.2), (12.6, LOW, 7.2)];
    for (x, y, z) in shore {
        gothic::candelabrum(out, v(x, y, z), Quat::IDENTITY, hex(gothic::style(Place::Crystal).lamp));
    }
    // 물러난 남쪽 벽과 층의 서쪽 끝 사이를 막은 벽의 창
    for y in [11.0, 24.0, 37.0] {
        gothic::window(out, v(-1.0, y, 9.8), Quat::from_rotation_y(FRAC_PI_2), [3.2, 7.0], MARBLE, Some(hex(PANES[0])));
    }
    // 옆에서 보는 눈이 서쪽 벽 너머의 허공을 보지 않게 바깥을 돌로 메운다.
    super::falls::stone(out, UnderRim, v(-1.0, 25.0, 8.5), Quat::IDENTITY, 2.1);
    let mut rig = Rig { material: STONE, ..Rig::new(out, v(0.0, 0.0, 0.0), Quat::IDENTITY) };
    for (x, y) in [(PIER - 0.2, LOW), (LEDGE + 0.2, 0.0)] {
        rig.part(Box, [x, y + 0.02, 0.0], [0.5, 0.08, 16.0], GOLD);
    }
}

/// 돌사자의 입과 둑의 턱에서 호수로 떨어지는 물. 너비와 길이가 다른 자락을 겹치고, 닿는 데마다 물안개가 인다.
fn falls(out: &mut Vec<Instance>, time: f32) {
    let v = |x: f32, y: f32, z: f32| at(UNDER, x, y, z);
    let fall = |out: &mut Vec<Instance>, top: Vec3, turn: Quat, wide: f32, seed: u32| {
        let (ahead, tall) = (turn * Vec3::Z, top.y - LAKE);
        for k in 0..4 {
            let luck = random(seed + k);
            let aside = turn * Vec3::X * (luck - 0.5) * wide * 0.7;
            sheet(out, top + aside + ahead * (0.12 * k as f32), turn, [wide * (0.85 - 0.17 * k as f32), tall], 0.75 - 0.12 * k as f32, seed + k);
        }
        for k in 0..7 {
            let part = (time * 0.55 + random(seed + k + 9)).fract();
            let aside = turn * Vec3::X * (random(seed + k + 20) - 0.5) * wide * 1.5;
            fx::puff(out, top.with_y(LAKE + 0.3 + part * 1.1) + aside + ahead * (0.4 + part * 1.3), 1.9, hex(SPRAY) * 0.5, (seed + k, part));
        }
    };
    for (n, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let turn = Quat::from_rotation_y(if side > 0.0 { PI } else { 0.0 });
        for (k, x) in [101.0, 123.0].into_iter().enumerate() {
            for (j, near) in [-1.2, 1.2].into_iter().enumerate() {
                fall(out, v(x + near, MOUTH - 0.3, side * (WIDE - 0.9)), turn, 1.7, (n * 80 + k * 40 + j * 17) as u32);
            }
        }
        for (k, z) in [9.4, 11.5, 13.6].into_iter().enumerate() {
            fall(out, v(LEDGE - 0.1, -0.35 - 0.1 * (k % 2) as f32, side * z), Quat::from_rotation_y(-FRAC_PI_2), 2.5, 300 + (n * 60 + k * 17) as u32);
        }
    }
}

/// 고래의 몸. 앞은 +x고, 원점은 등에 얹은 단의 윗면 가운데다.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, part: f32) {
    let Some(whale) = world.level.floor.as_ref().and_then(|f| f.whale) else { return };
    if world.room() != Some(UNDER) {
        return;
    }
    falls(out, time);
    let block = &world.level.blocks[whale.block];
    // 규칙의 틱 사이를 이어 그린다. 솟는 동안에는 위로 움직인다.
    let rising = whale.pos.y > LOW && !whale.done();
    let at = block.center + Vec3::Y * block.half.y - Vec3::X * whale.speed * (1.0 - part) / 60.0;
    let go = (whale.speed / 9.0).abs().min(1.0);
    let beat = time * (1.4 + go * 1.6);
    if whale.pos.y > LOW {
        // 고래를 밀어 올리는 물기둥
        let tall = at.y - 2.6 - LAKE;
        for k in 0..26 {
            // 몸을 두른 물자락. 저마다 높이가 달라 둥근 기둥으로 보이지 않는다.
            let turn = Quat::from_rotation_y(k as f32 * 2.4);
            let far = turn * Vec3::Z * Vec3::new(6.2, 0.0, 3.4) * (0.72 + 0.4 * random(k));
            let high = tall * (0.62 + 0.38 * random(k + 40));
            sheet(out, at.with_y(LAKE + high) + far, turn, [1.7 + random(k + 80) * 1.5, high], 0.5, k + 500);
            let part = (time * 0.7 + random(k + 120)).fract();
            fx::puff(out, at.with_y(LAKE + 0.4 + part * 2.2) + far * (1.15 + part * 0.6), 3.0, hex(SPRAY) * 0.5, (k + 600, part));
        }
        for i in 0..if rising { 40 } else { 16 } {
            let t = (time * 1.1 + random(i) * 3.0).fract();
            let way = Quat::from_rotation_y(i as f32 * 2.4) * Vec3::X * (5.0 + t * 4.0);
            fx::sprite(out, at.with_y(LAKE) + way + Vec3::Y * (tall * 0.7 * (1.0 - t) + t * 1.5), 1.6 + t, (hex(0xb8e4ea), 0.4 * (1.0 - t)), (0, 0.0, 0.0));
        }
    }
    super::falls::stone(out, Whale, at, Quat::IDENTITY, 2.7);
    // 위아래로 치는 꼬리
    let lift = beat.sin() * 0.22;
    // 쉴 때는 나루에 걸리지 않게 물속으로 늘어뜨린다.
    let tail = Quat::from_rotation_z(0.42 - go * 0.5 - lift * go);
    super::falls::stone(out, WhaleTail, at + Vec3::new(-8.8, -2.0, 0.0), tail, 2.0);
    for side in [-1.0f32, 1.0] {
        let fin = Quat::from_rotation_x(side * (0.35 + (beat * 0.7).sin() * 0.25)) * Quat::from_rotation_y(side * -0.35);
        out.push(instance(WhaleFin, at + Vec3::new(4.8, -2.6, side * 4.0), fin, Vec3::new(1.0, 1.0, side), (hex(THEME.trim) * 2.0).extend(1.0), BRICK));
        // 반쯤 감은 눈에 달빛이 고였다.
        fx::sprite(out, at + Vec3::new(10.45, -0.95, side * 3.12), 0.9, (hex(0x8fd8ff), 0.7 + 0.2 * (time * 0.9).sin()), (0, 0.0, 0.0));
        out.push(instance(FallIris, at + Vec3::new(10.4, -0.95, side * 2.88), Quat::from_rotation_y(if side > 0.0 { 0.0 } else { PI }), Vec3::new(0.42, 0.30, 0.36), hex(0x9fdcf4).extend(1.0), GLOW));
    }
    let rig = Rig::new(out, at, Quat::IDENTITY);
    // 등에 진 두 등롱의 기둥. 거울과 빛은 `light`가 그린다.
    for lamp in &world.level.floor.as_ref().expect("층 안이다").crystal.lamps {
        if lamp.ride.is_some_and(|r| r.0 == whale.block) {
            super::falls::stone(rig.out, FallLantern, (lamp.source - block.center + at - Vec3::Y * (block.half.y + 3.9)).with_y(at.y - 0.7), Quat::IDENTITY, 2.0);
        }
    }
    // 숨구멍의 물안개
    for i in 0..10 {
        let t = (time * 0.7 + i as f32 / 10.0).fract();
        let way = Quat::from_rotation_y(i as f32 * 2.4) * Vec3::X * t * 1.2;
        fx::sprite(rig.out, at + Vec3::new(9.4, 0.1 + t * 4.4 - t * t * 3.0, 0.0) + way, 0.5 + t * 1.3, (hex(0xb8dcea), 0.34 * (1.0 - t)), (0, 0.0, 0.0));
    }
    if whale.pos.y <= LOW {
        // 몸에 부딪혀 갈라지는 물살. 쉴 때도 가장자리에 옅게 남는다.
        for side in [-1.0f32, 1.0] {
            for i in 0..14 {
                let t = (time * (0.1 + 0.9 * go) + i as f32 / 14.0).fract();
                let glow = (0.12 + 0.4 * go) * (1.0 - t * 0.8);
                fx::sprite(rig.out, at + Vec3::new(12.6 - t * 23.0, LAKE - LOW + 0.05, side * (1.6 + (t * PI * 0.62).sin() * 3.4 + t * go * 2.6)), 2.2 + t * 2.0, (hex(0xb8e4ea), glow), (0, 0.0, 0.0));
            }
        }
    }
}
