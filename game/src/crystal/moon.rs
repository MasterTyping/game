//! 달의 눈금판: 뚫린 천장으로 내리는 달빛, 도는 고리와 거기 실린 거울, 돌에 가린 네 외눈.

use glam::{Quat, Vec3};
use sim::World;
use sim::castle::Place;
use sim::crystal::floor::{MOON, at};
use sim::crystal::light as rule;
use sim::crystal::moon::{EYES, KEY, MIDDLE, RIM, RING, WALL, awake, eye, round};
use std::f32::consts::TAU;

use super::falls::{stone, stream};
use super::{gems, light};
use crate::dressing::gothic;
use crate::fx;
use crate::models::{Rig, hex, instance, random};
use crate::render::{GLOW, Instance};
use crate::shapes::Shape::*;

fn faced(n: usize) -> Quat {
    // 가운데를 본다.
    Quat::from_rotation_y(EYES[n].to_radians() - TAU / 4.0)
}

pub fn decor(out: &mut Vec<Instance>) {
    stone(out, MoonStone, at(MOON, MIDDLE, 0.0, 0.0), Quat::IDENTITY, 2.3);
    stone(out, FallMirrorBase, at(MOON, MIDDLE, 0.0, 0.0), Quat::IDENTITY, 2.0);
    (0..4).for_each(|n| light::watcher(out, eye(n) - faced(n) * Vec3::Z * 0.42, faced(n)));
    // 막힌 홍예 속에 남은 색유리. 벽이 높이 남은 쪽에만 있다.
    for (n, side) in [0.0f32, 1.0, 2.0, 5.0, 6.0, 10.0, 11.0].into_iter().enumerate() {
        let a = 90.0 + side * 22.5;
        gothic::window(out, round(WALL + 0.5, a, 4.5), Quat::from_rotation_y((a - 90.0).to_radians()), [2.5, 5.0], super::STONES, Some(hex(super::PANES[n % 3]) * 0.9));
    }
    // 두 문을 지키는 촛대
    for a in [13.5, -13.5, 166.5, -166.5] {
        gothic::candelabrum(out, round(WALL - 0.8, a, 0.9), Quat::from_rotation_y(a), hex(gothic::style(Place::Crystal).lamp));
    }
    let mut rig = Rig::new(out, Vec3::ZERO, Quat::IDENTITY);
    for (n, a) in [96.0, 24.0, -20.0, -100.0, -164.0, 118.0].into_iter().enumerate() {
        gems(&mut rig, round(WALL - 0.9, a, 0.9), 1.0 + random(n as u32) * 0.8, n as u32);
    }
}

pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let floor = world.level.floor.as_ref().expect("층 안이다");
    let dial = &floor.crystal.moon;
    let middle = at(MOON, MIDDLE, 0.0, 0.0);
    let (at, rot) = floor.sets[dial.set].place(t, (middle, Quat::IDENTITY));
    stone(out, MoonRing, at, rot, 3.1);
    let rider = &rule::of(world, MOON).1[1];
    stone(out, FallMirrorBase, rider.foot, rot, 2.0);
    let done = (0..4).all(|n| awake(world, n));
    light::draw(out, world, MOON, |_| done, time);
    for n in 0..4 {
        light::eye(out, world, KEY, eye(n), faced(n), time);
        // 등을 돌린 눈도 위에서 보이게, 이마의 수정이 눈과 함께 빛난다.
        let (lit, crest) = (awake(world, n), eye(n) + Vec3::Y * 2.5);
        out.push(instance(Gem, crest, Quat::from_rotation_y(time * 0.4), Vec3::new(0.5, 0.95, 0.5), (hex(light::SIGHT) * if lit { 1.7 } else { 0.9 }).extend(1.0), GLOW));
        fx::sprite(out, crest, if lit { 3.6 } else { 1.9 }, (hex(light::SIGHT), if lit { 0.9 } else { 0.3 + 0.12 * (time * 1.6 + n as f32).sin() }), (0, 0.0, 0.0));
        if lit {
            // 깨어난 눈에서 문까지 둘레를 따라 빛이 흐른다.
            let [from, to] = [EYES[n], if EYES[n] > 0.0 { 6.0 } else { -6.0 }];
            for k in 0..14 {
                let far = (k as f32 / 14.0 + time * 0.08).fract();
                fx::sprite(out, round(13.9, from + (to - from) * far, 1.05), 0.55, (hex(light::SIGHT), 0.8), (1, 0.0, 0.0));
            }
        }
    }
    // 고리 밑을 도는 검은 물
    let flat = Quat::from_rotation_x(-TAU / 4.0);
    stream(out, middle - Vec3::Y * 1.75, flat, [RIM * 2.4, RIM * 2.4], 0.05, 6);
    let glow = 0.5 + 0.2 * (time * 0.8).sin();
    fx::floor(out, middle - Vec3::Y * 1.7, RING[1] * 2.6, (hex(0x2f6f86), 0.35 * glow), (0, 0.0));
}
