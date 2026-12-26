//! 빛의 방들이 함께 쓰는 그림: 등과 거울, 달빛 줄기와 언 빛, 돌얼굴에 박힌 외눈.
//!
//! 손대는 거울은 놋쇠와 붉은 손잡이, 빛은 흰 달빛, 눈과 문은 같은 물빛이다.

use glam::{Quat, Vec3};
use sim::World;
use sim::crystal::floor::SPANS;
use sim::crystal::light::{self, Lamp};
use sim::level::Level;
use sim::rpg::Element;
use std::f32::consts::{FRAC_PI_2, PI};

use crate::forms;
use crate::fx::{self, Style};
use crate::models::{hex, instance, random};
use crate::render::{BRICK, GLOW, Instance, LUCENT, PLAIN, WHOLE};
use crate::shapes::Shape::{self, *};

use super::falls::stone;

/// 달빛과, 눈이 여는 것의 빛. 문의 색은 `group_color`와 같아야 한다.
pub const MOONLIGHT: Vec3 = Vec3::new(0.80, 0.90, 1.0);
pub const SIGHT: u32 = 0x2fb5d8;
pub const FROST: u32 = 0xbfe8ff;

/// `room`번 방의 거울과 빛. `over`는 다 쓴 거울이고, `source`가 옆에 있으면 돌등이 서 있다.
pub fn draw(out: &mut Vec<Instance>, world: &World, room: usize, over: impl Fn(usize) -> bool, time: f32) {
    let (base, lamps) = light::of(world, room);
    for (n, lamp) in lamps.iter().enumerate() {
        mirror(out, world, lamp, lamp.feed.map(|k| lamps[k - base].glass()), over(n), time);
    }
}

/// 서쪽부터 토막 낸 쌓은 돌과, 배치에 적힌 등과 거울의 받침과 눈이 박힌 얼굴.
pub fn decor(out: &mut Vec<Instance>, level: &Level, room: usize, high: f32, stones: &[Shape]) {
    let [west, east] = SPANS[room];
    // `mason.py`에 주는 목록과 같은 길이로 토막 낸다. 동쪽에 돌이 없으면 모형도 없다.
    let wide = (east - west) / ((east - west) / 57.0).ceil();
    for (n, shape) in stones.iter().enumerate() {
        stone(out, *shape, Vec3::new(west + wide * (n as f32 + 0.5), high, 0.0), Quat::IDENTITY, 2.1);
    }
    for lamp in level.floor.iter().flat_map(|f| &f.crystal.lamps).filter(|l| (west..east).contains(&l.foot.x)) {
        if lamp.ride.is_none() {
            stone(out, FallMirrorBase, lamp.foot, Quat::IDENTITY, 2.0);
        }
        if lamp.feed.is_none() && lamp.ride.is_none() {
            stone(out, FallLantern, lamp.source - Vec3::Y * 3.9, Quat::IDENTITY, 2.0);
        }
        for (_, at) in &lamp.eyes {
            let turn = facing(lamp, *at);
            stone(out, Visage, *at - turn * Vec3::Z * 0.42, turn, 3.4);
        }
    }
}

/// 벽에 건 얼굴은 빛이 오는 쪽을 네 방향 가운데 하나로 본다.
fn facing(lamp: &Lamp, eye: Vec3) -> Quat {
    // 실려 가며 비추는 눈은 다가오는 쪽을, 옆벽에 박힌 것은 물길의 가운데를 본다.
    let to = if lamp.ride.is_none() { lamp.foot - eye } else if eye.z.abs() > 12.0 { -Vec3::Z * eye.z } else { Vec3::NEG_X };
    Quat::from_rotation_y((to.x.atan2(to.z) / FRAC_PI_2).round() * FRAC_PI_2)
}

/// 거울과 빛과 눈. 다시 감기지 않는 눈을 깨운 거울은 다 쓴 것이다.
pub fn scene(out: &mut Vec<Instance>, world: &World, room: usize, time: f32) {
    let lamps = light::of(world, room).1;
    let shut = |l: &Lamp| l.eyes.iter().any(|(_, at)| world.level.switches.iter().any(|s| s.pos.distance(*at) < 0.1 && s.on_until != u32::MAX));
    let over = lamps.iter().any(|l| l.keeps > 0) && !lamps.iter().any(|l| l.keeps > 0 && shut(l));
    draw(out, world, room, |_| over, time);
    for lamp in lamps {
        lamp.eyes.iter().for_each(|&(group, at)| eye(out, world, group, at, facing(lamp, at), time));
    }
}

/// 숨을 불면 얼 자리.
pub fn aims(out: &mut Vec<Instance>, world: &World) {
    for at in (0..2).filter_map(|i| light::aimed(world, i)) {
        fx::ringed(out, at, 0.9, hex(forms::color(Some(Element::Water))));
    }
}

/// 거울 하나와 그리로 오고 가는 빛. `fed`는 빛을 보내는 앞의 거울이고, 다 쓴 거울은 손잡이가 빛나지 않는다.
pub fn mirror(out: &mut Vec<Instance>, world: &World, lamp: &Lamp, fed: Option<Vec3>, over: bool, time: f32) {
    let (ahead, glass) = (lamp.ray(), lamp.glass());
    // 거울은 빛이 오는 쪽과 가는 쪽의 가운데를 본다.
    let moon = fed.is_none() && (lamp.source - glass).with_y(0.0).length() < 0.5;
    let toward = if moon { ahead } else { (fed.unwrap_or(lamp.source) - glass).with_y(0.0).normalize_or(Vec3::X) };
    let normal = (ahead + toward).normalize_or(ahead);
    let turn = Quat::from_rotation_y(normal.x.atan2(normal.z)) * Quat::from_rotation_x(-normal.y.asin());
    let foot = glass - turn * Vec3::Y * 1.32;
    // 돌지 않는 거울은 검게 녹슨 쇠라, 잡을 수 있는 놋쇠 거울과 섞이지 않는다.
    let frame = if lamp.fixed() { Vec3::new(0.16, 0.20, 0.23) } else { Vec3::splat(1.25) };
    out.push(Instance { form: LUCENT, ..instance(FallMirror, foot, turn, Vec3::ONE, frame.extend(1.0), PLAIN) });
    // 유리는 앞뒤가 같다. 빛을 받지 못한 거울은 어둡다.
    let shine = if lamp.lit { MOONLIGHT * 0.8 } else { hex(0x2a3a48) };
    for turn in [turn, turn * Quat::from_rotation_y(PI)] {
        out.push(instance(FallGlass, foot, turn, Vec3::ONE, shine.extend(1.0), GLOW));
    }
    if !over && !lamp.fixed() && lamp.grips == [false; 2] {
        // 놓인 손잡이가 숨 쉬듯 빛나 잡을 데를 알린다.
        let by = world.players.iter().flatten().any(|p| light::within(lamp, p.pos));
        let pulse = 0.5 + 0.5 * (time * 3.0).sin();
        for side in [-1.25, 1.25] {
            fx::sprite(out, foot + turn * Vec3::new(side, 1.03, 0.0), if by { 1.2 } else { 0.8 }, (hex(0xffb860), (0.25 + 0.45 * pulse) * if by { 1.6 } else { 1.0 }), (0, 0.0, 0.0));
        }
    }

    let breath = 0.92 + 0.08 * (time * 1.7).sin();
    if moon {
        // 천장의 구멍에서 곧장 내리는 달빛 기둥
        ray(out, lamp.source, glass, 0.24, 0.55 * breath, time);
        fx::beam(out, lamp.source, glass, 1.3, Style::Tint(MOONLIGHT), 0.10);
        fx::floor(out, lamp.foot + Vec3::Y * 0.05, 3.4, (MOONLIGHT, 0.5 * breath), (0, 0.0));
    } else if fed.is_none() {
        fx::sprite(out, lamp.source, 2.3, (MOONLIGHT, 0.8 * breath), (0, 0.0, 0.0));
        // 화면 앞에 오면 둘러싼 창살과 함께 비워진다.
        out.push(Instance { form: WHOLE, ..instance(Ball, lamp.source, Quat::IDENTITY, Vec3::splat(0.82), (MOONLIGHT * 1.35).extend(1.0), GLOW) });
        ray(out, lamp.source, glass, 0.11, 0.75 * breath, time);
    }
    if !lamp.lit {
        return;
    }
    fx::sprite(out, glass + normal * 0.15, 1.5, (MOONLIGHT, 0.8), (1, 0.0, 0.0));
    match &lamp.ice {
        None => {
            ray(out, glass, lamp.end, 0.17, breath, time);
            fx::sprite(out, lamp.end - ahead * 0.12, 1.9, (MOONLIGHT, 0.9 * breath), (0, 0.0, 0.0));
            fx::sprite(out, lamp.end - ahead * 0.12, 1.0, (MOONLIGHT, 0.7), (1, time * 0.05, 0.0));
        }
        Some(ice) => {
            // 언 빛은 얼음 속에 갇혀 더 나아가지 못한다.
            let shake = ice.trembles(world.tick);
            ray(out, glass, ice.from + Vec3::Y * 0.3, 0.17, breath, time);
            fx::beam(out, ice.from - Vec3::Y * 0.12, ice.to - Vec3::Y * 0.12, 0.34, Style::Tint(hex(FROST)), 0.5 * (1.0 - shake * (0.5 + 0.5 * (time * 26.0).sin())));
        }
    }
}

/// 달빛 한 줄기. 티끌이 떠 가 어디로 가는 빛인지 보인다.
fn ray(out: &mut Vec<Instance>, from: Vec3, to: Vec3, radius: f32, strength: f32, time: f32) {
    fx::beam(out, from, to, radius, Style::Tint(MOONLIGHT), strength);
    fx::beam(out, from, to, radius * 0.4, Style::Tint(Vec3::ONE), strength);
    let long = from.distance(to);
    for k in 0..(long / 1.8) as u32 {
        let run = (random(k + 3) + time * 2.6 / long).fract();
        let off = Quat::from_rotation_y(k as f32 * 2.4) * Vec3::new(0.16, 0.13 * (time + k as f32).sin(), 0.0);
        fx::sprite(out, from.lerp(to, run) + off, 0.13, (MOONLIGHT, 0.8 * (run * PI).sin()), (1, 0.0, 0.0));
    }
}

/// 외눈. `left`만큼 뜨여 있다가 천천히 감긴다. `turn`의 +z를 본다. 뜨인 만큼을 돌려준다.
pub fn eyeball(out: &mut Vec<Instance>, at: Vec3, turn: Quat, size: f32, left: f32, time: f32) -> f32 {
    let sight = hex(SIGHT);
    let ahead = turn * Vec3::Z;
    let wake = (left * 4.0).min(1.0);
    // 감긴 눈도 틈으로 옅게 숨 쉬어, 빛을 기다리는 것임을 알린다.
    let doze = 0.42 + 0.14 * (time * 1.6).sin();
    let lit = (sight * doze * 1.15).lerp(sight * 1.5, wake);
    out.push(instance(FallIris, at, turn, Vec3::splat(size), lit.extend(1.0), GLOW));
    if wake > 0.0 {
        // 세로로 선 눈동자
        out.push(instance(Ball, at + ahead * 0.53 * size, turn, Vec3::new(0.17 * wake, 0.63, 0.13) * size, hex(0x04161e).extend(1.0), GLOW));
    }
    // 잠든 눈도 실눈이라 눈인 줄 안다.
    let shut = 1.0 - (0.30 + 0.70 * left.sqrt() * wake);
    for flip in [0.0, PI] {
        // 다 떠도 눈꺼풀의 가장자리는 남는다.
        let lid = turn * Quat::from_rotation_z(flip) * Quat::from_rotation_x(-(1.0 - shut) * 0.95);
        out.push(instance(FallLid, at, lid, Vec3::splat(size), (hex(super::THEME.trim) * 2.6).extend(1.0), BRICK));
    }
    fx::sprite(out, at + ahead * 0.8 * size, (2.27 + 1.6 * wake) * size, (sight, (doze * 1.1).max(0.7 * wake)), (0, 0.0, 0.0));
    wake
}

/// 돌얼굴에 박힌 눈. `at`은 눈동자고 `turn`의 +z를 본다. 얼굴은 `watcher`로 따로 세운다.
pub fn eye(out: &mut Vec<Instance>, world: &World, group: usize, at: Vec3, turn: Quat, time: f32) {
    let hold = light::AFTERGLOW[usize::from(!world.solo())] as f32;
    let s = world.level.switches.iter().find(|s| s.group == group && s.pos.distance(at) < 0.3);
    let left = s.map_or(0.0, |s| if s.on_until == u32::MAX { 1.0 } else { s.on_until.saturating_sub(world.tick) as f32 / hold }).min(1.0);
    eyeball(out, at, turn, 0.95, left, time);
}

/// 눈이 박힐 돌얼굴.
pub fn watcher(out: &mut Vec<Instance>, at: Vec3, turn: Quat) {
    out.push(instance(Watcher, at, turn, Vec3::ONE, (hex(super::THEME.trim) * 2.0).extend(1.0), BRICK));
}
