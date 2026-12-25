//! 바닥 밑의 호수와, 사람을 등에 태우고 건너는 유리 고래.

use glam::{Quat, Vec3};
use sim::World;
use sim::castle::Place;
use sim::crystal::floor::{UNDER, at};
use sim::crystal::whale::{BACK, GATES, LAKE, LEDGE, LOW, PIER, WIDE};
use std::f32::consts::{FRAC_PI_2, PI};

use super::ballroom::{rose, stream};
use super::{GEMS, PANES, THEME, WATER, gems};
use crate::dressing::gothic;
use crate::models::{Rig, hex, instance, random};
use crate::render::{BRICK, CRYSTAL, GLOW, Instance, PLAIN, STONE};
use crate::shapes::Shape::*;

const MARBLE: u32 = super::STONES;
const GOLD: u32 = super::IRON;
const SKIN: u32 = 0x3c84a4;

/// 호수 위의 홍예가 벽에서 시작하는 높이.
const SPRING: f32 = 26.0;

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
            gothic::lamp(out, v(x + 4.3, LAKE + 4.0, side * (WIDE - 0.02)), turn, 0.0, gothic::style(Place::Crystal).lamp);
            if GATES.iter().all(|g| (g.0 - x).abs() > 3.0) {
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
                stream(out, Box, v(x, (4.0 + LAKE) / 2.0, side * (WIDE - 0.4)), Vec3::new(4.0, 4.0 - LAKE, 0.5), 1.0);
                stream(out, Cylinder, v(x, LAKE + 0.03, side * (WIDE - 1.6)), Vec3::new(6.0, 0.1, 3.4), 1.0);
            }
        }
        // 위층 옆의 물길. 굴의 천장을 가린다.
        stream(out, Box, v(40.0, 6.03, side * 10.0), Vec3::new(80.0, 0.06, 9.6), 1.0);
        // 나가는 둑의 양옆으로 떨어지는 물
        stream(out, Box, v(LEDGE + 0.4, (LAKE - 0.4) / 2.0, side * 11.5), Vec3::new(0.6, -LAKE, 6.4), 1.0);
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
    // 가운데와 아래의 층에는 창이 없어 벽 밑의 촛대가 사람을 비춘다.
    let decks = [(9.0, 12.0), (63.0, 12.0), (28.0, 6.0), (57.0, 6.0)].map(|(x, y)| (x, y, -4.2));
    for (x, y, z) in shore.into_iter().chain(decks) {
        gothic::candelabrum(out, v(x, y, z), Quat::IDENTITY, hex(gothic::style(Place::Crystal).lamp));
    }
    // 물러난 남쪽 벽과 층의 서쪽 끝 사이를 막은 벽의 창
    for y in [11.0, 24.0, 37.0] {
        gothic::window(out, v(-1.0, y, 9.8), Quat::from_rotation_y(FRAC_PI_2), [3.2, 7.0], MARBLE, Some(hex(PANES[0])));
    }
    let mut rig = Rig { material: STONE, ..Rig::new(out, v(0.0, 0.0, 0.0), Quat::IDENTITY) };
    for (x, y) in [(PIER - 0.2, LOW), (LEDGE + 0.2, 0.0)] {
        rig.part(Box, [x, y + 0.02, 0.0], [0.5, 0.08, 16.0], GOLD);
    }
}

/// 고래의 몸. 앞은 +x고, 원점은 등에 얹은 단의 윗면 가운데다.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, part: f32) {
    let Some(whale) = world.level.floor.as_ref().and_then(|f| f.whale) else { return };
    if world.room() != Some(UNDER) {
        return;
    }
    let block = &world.level.blocks[whale.block];
    // 규칙의 틱 사이를 이어 그린다. 솟는 동안에는 위로 움직인다.
    let rising = whale.pos.y > LOW && !whale.done();
    let at = block.center + Vec3::Y * block.half.y - Vec3::X * whale.speed * (1.0 - part) / 60.0;
    let go = (whale.speed / 9.0).abs().min(1.0);
    let beat = time * (1.4 + go * 1.6);
    if whale.pos.y > LOW {
        // 고래를 밀어 올리는 물기둥
        let tall = at.y - 1.5 - LAKE;
        stream(out, Cylinder, at.with_y(LAKE + tall / 2.0), Vec3::new(11.0, tall, 7.0), 1.0);
        let mut rig = Rig { material: GLOW, ..Rig::new(out, at.with_y(LAKE), Quat::IDENTITY) };
        for i in 0..if rising { 40 } else { 16 } {
            let t = (time * 1.1 + random(i) * 3.0).fract();
            let way = Quat::from_rotation_y(i as f32 * 2.4) * Vec3::X * (5.0 + t * 4.0);
            rig.turned(Ball, way + Vec3::Y * (tall * 0.7 * (1.0 - t) + t * 1.5), Quat::IDENTITY, Vec3::splat(0.7 * (1.0 - t * 0.6)), hex(0xe8fbff));
        }
    }
    let mut rig = Rig { material: CRYSTAL, ..Rig::new(out, at, Quat::IDENTITY) };
    let skin = hex(SKIN);
    rig.turned(Ball, Vec3::new(1.0, -3.0, 0.0), Quat::IDENTITY, Vec3::new(21.0, 5.6, 9.4), skin);
    rig.turned(Ball, Vec3::new(8.2, -2.7, 0.0), Quat::IDENTITY, Vec3::new(9.4, 4.8, 8.0), skin * 1.08);
    // 위아래로 치는 꼬리
    let lift = beat.sin() * 0.22;
    // 쉴 때는 나루에 걸리지 않게 물속으로 늘어뜨린다.
    let tail = Quat::from_rotation_z(0.42 - go * 0.5 - lift * go);
    let root = Vec3::new(-8.0, -2.2, 0.0);
    rig.turned(Ball, root + tail * Vec3::new(-3.6, 0.0, 0.0), tail, Vec3::new(9.6, 3.0, 4.0), skin);
    for side in [-1.0f32, 1.0] {
        let fluke = tail * Quat::from_rotation_z(-lift * go) * Quat::from_rotation_y(side * 0.75);
        rig.turned(Ball, root + tail * Vec3::new(-8.0, 0.2, side * 1.9), fluke, Vec3::new(2.4, 0.45, 5.4), skin * 1.15);
        let fin = Quat::from_rotation_x(side * (0.35 + (beat * 0.7).sin() * 0.25)) * Quat::from_rotation_y(side * -0.5);
        rig.turned(Ball, Vec3::new(4.6, -2.4, side * 4.4) + fin * Vec3::Z * side * 2.2, fin, Vec3::new(2.6, 0.5, 6.0), skin * 1.15);
        rig.material = PLAIN;
        rig.turned(Ball, Vec3::new(10.4, -1.7, side * 3.05), Quat::IDENTITY, Vec3::new(0.9, 0.9, 0.5), hex(0xf4fbff));
        rig.turned(Ball, Vec3::new(10.55, -1.68, side * 3.22), Quat::IDENTITY, Vec3::new(0.55, 0.62, 0.35), hex(0x14304a));
        rig.material = CRYSTAL;
        for i in 0..5 {
            // 옆구리의 수정 비늘
            rig.turned(Rock, Vec3::new(5.0 - i as f32 * 2.6, -1.7 + (i % 2) as f32 * 0.4, side * 4.35), Quat::from_rotation_x(side * 0.5), Vec3::new(0.9, 0.9, 0.4), hex(GEMS[i % 4]));
        }
    }
    // 디디는 곳이 분명하도록 등에는 대리석 단을 얹는다.
    rig.material = STONE;
    let deck = BACK * 2.0;
    rig.part(Box, [0.0, -0.15, 0.0], [deck.x, 0.3, deck.y], MARBLE);
    for side in [-1.0f32, 1.0] {
        rig.part(Box, [0.0, -0.1, side * (BACK.y - 0.12)], [deck.x + 0.1, 0.24, 0.3], GOLD);
        rig.part(Box, [side * (BACK.x - 0.12), -0.1, 0.0], [0.3, 0.24, deck.y + 0.1], GOLD);
    }
    // 숨구멍의 물줄기
    rig.material = GLOW;
    for i in 0..12 {
        let t = (time * 0.8 + i as f32 / 12.0).fract();
        let way = Quat::from_rotation_y(i as f32 * 2.4) * Vec3::X * t * 1.4;
        rig.turned(Ball, Vec3::new(9.2, 0.1 + t * 5.0 - t * t * 3.6, 0.0) + way, Quat::IDENTITY, Vec3::splat(0.34 * (1.0 - t * 0.6)), hex(0xe8fbff));
    }
    if go > 0.1 && whale.pos.y <= LOW {
        // 물살
        for side in [-1.0f32, 1.0] {
            for i in 0..10 {
                let t = (time * 1.3 + i as f32 / 10.0).fract();
                rig.turned(Ball, Vec3::new(10.0 - t * 24.0, LAKE - LOW + 0.05, side * (3.6 + t * 4.5)), Quat::IDENTITY, Vec3::new(1.8, 0.24, 0.8) * go * (1.0 - t * 0.6), hex(WATER).lerp(hex(0xe8fbff), 0.8));
            }
        }
    }
}
