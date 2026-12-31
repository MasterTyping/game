//! 빛의 방들이 함께 쓰는 그림: 등과 거울, 달빛 줄기와 언 빛, 감실에 모신 외눈.
//!
//! 손대는 거울은 놋쇠와 붉은 손잡이, 빛은 흰 달빛, 눈과 문은 같은 물빛이다.

use glam::{Quat, Vec3};
use sim::World;
use sim::crystal::floor::{CURTAIN, SPANS};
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
/// 달빛 줄기의 가장자리와 등불의 빛무리.
const HALO: u32 = 0x78b0ea;
/// 줄기를 감싼 안개. 셰이더가 따뜻한 빛을 섞으므로 더 푸르게 준다.
const HAZE: u32 = 0x58c0ec;

/// `room`번 방의 거울과 빛. `over`는 다 쓴 거울이고, `source`가 옆에 있으면 돌등이 서 있다.
pub fn draw(out: &mut Vec<Instance>, world: &World, room: usize, over: impl Fn(usize) -> bool, time: f32) {
    let (base, lamps) = light::of(world, room);
    for (n, lamp) in lamps.iter().enumerate() {
        mirror(out, world, lamp, lamp.feed.map(|k| lamps[k - base].glass()), over(n), time);
    }
}

/// 서쪽부터 토막 낸 쌓은 돌과, 배치에 적힌 등과 거울의 받침과 눈의 감실.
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
            stone(out, Visage, *at - turn * Vec3::Z * 0.30, turn, 3.2);
        }
    }
}

/// 벽에 건 얼굴은 빛이 오는 쪽을 네 방향 가운데 하나로 본다.
fn facing(lamp: &Lamp, eye: Vec3) -> Quat {
    // 실려 가며 비추는 눈은 다가오는 쪽을, 옆벽에 박힌 것은 물길의 가운데를 본다.
    let to = if lamp.ride.is_none() { lamp.foot - eye } else if eye.z.abs() > 12.0 { -Vec3::Z * eye.z } else { Vec3::NEG_X };
    if (SPANS[CURTAIN][0]..SPANS[CURTAIN][1]).contains(&eye.x) && to.z.abs() > to.x.abs() {
        // 회랑의 문 위에서는 서쪽에서 오는 사람과 옆의 거울을 함께 비스듬히 본다.
        return Quat::from_rotation_y(-1.5 * FRAC_PI_2);
    }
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

    if lamp.lit && lamp.grips != [false; 2] {
        // 잡고 돌리는 동안에는 빛가루가 아직 감긴 눈 쪽으로 흘러, 어디를 비출지 알린다.
        for (group, at) in lamp.eyes.iter().filter(|(g, at)| !world.level.switches.iter().any(|s| s.group == *g && s.pos.distance(*at) < 0.3 && s.on_until > world.tick)) {
            for k in 0..12 {
                let run = (time * 0.35 + k as f32 / 12.0).fract();
                let sway = Vec3::new((run * 9.0 + k as f32).sin(), (run * 7.0 + *group as f32).cos(), 0.0) * 0.22 * (run * PI).sin();
                let spot = glass.lerp(*at, run) + sway;
                fx::sprite(out, spot, 0.8, (hex(SIGHT), (run * PI).sin()), (1, random(k), 0.0));
                fx::sprite(out, spot, 0.7, (hex(SIGHT), 0.45 * (run * PI).sin()), (0, 0.0, 0.0));
            }
        }
    }

    let breath = 0.92 + 0.08 * (time * 1.7).sin();
    if moon {
        // 천장의 구멍에서 곧장 내리는 달빛 기둥
        ray(out, lamp.source, glass, 0.24, 0.55 * breath, time);
        fx::beam(out, lamp.source, glass, 1.3, Style::Tint(MOONLIGHT), 0.10);
        fx::floor(out, lamp.foot + Vec3::Y * 0.05, 3.4, (MOONLIGHT, 0.5 * breath), (0, 0.0));
    } else if fed.is_none() {
        fx::sprite(out, lamp.source, 2.6, (hex(HALO), 0.75 * breath), (0, 0.0, 0.0));
        // 화면 앞에 오면 둘러싼 창살과 함께 비워진다.
        out.push(Instance { form: WHOLE, ..instance(LampMoon, lamp.source, Quat::from_rotation_y(time * 0.12), Vec3::splat(0.42), (MOONLIGHT * 1.15).extend(1.0), GLOW) });
        ray(out, lamp.source, glass, 0.11, 0.75 * breath, time);
    }
    if let Some(ice) = &lamp.ice {
        // 언 빛은 얼음 속에 갇혀 더 나아가지 못한다. 앞의 거울이 얼어 빛이 끊겨도 얼음은 남는다.
        let shake = ice.trembles(world.tick);
        fx::beam(out, ice.from - Vec3::Y * 0.12, ice.to - Vec3::Y * 0.12, 0.34, Style::Tint(hex(FROST)), 0.5 * (1.0 - shake * (0.5 + 0.5 * (time * 26.0).sin())));
        rime(out, world, ice, time);
    }
    if !lamp.lit {
        return;
    }
    fx::sprite(out, glass + normal * 0.15, 1.5, (MOONLIGHT, 0.8), (1, 0.0, 0.0));
    match &lamp.ice {
        None => {
            ray(out, glass, lamp.end, 0.17, breath, time);
            let hit = lamp.end - ahead * 0.12;
            fx::sprite(out, hit, 1.8, (hex(HALO), 0.8 * breath), (0, 0.0, 0.0));
            fx::sprite(out, hit, 0.8, (MOONLIGHT, 0.7), (1, 0.0, 0.0));
            // 막힌 자리에서는 빛이 티끌로 부서져 흩어진다.
            for k in 0..6 {
                let p = (time * 0.8 + random(k + 50)).fract();
                let off = Quat::from_rotation_y(k as f32 * 2.4) * Vec3::X * 0.8 * p - ahead * 0.7 * p + Vec3::Y * (0.5 * p - 0.9 * p * p);
                fx::sprite(out, hit + off, 0.14, (MOONLIGHT, 1.0 - p), (1, random(k), 0.0));
            }
        }
        Some(ice) => ray(out, glass, ice.from + Vec3::Y * 0.3, 0.17, breath, time),
    }
}

/// 언 빛의 서리. 얼음의 가장자리에서 고드름이 거울 쪽부터 차례로 자라고, 녹을 때가 되면 물이 듣는다. 딛는 면 위로는 나오지 않는다.
pub fn rime(out: &mut Vec<Instance>, world: &World, ice: &light::Ice, time: f32) {
    let line = ice.to - ice.from;
    let (long, dir) = (line.length(), line.normalize_or(Vec3::X));
    let turn = Quat::from_rotation_y(f32::atan2(-dir.z, dir.x)) * Quat::from_rotation_z(dir.y.asin());
    let age = world.tick.saturating_sub(ice.born) as f32;
    let count = (long / 2.0).round().max(1.0);
    for k in 0..count as u32 {
        let far = (k as f32 + 0.5) / count;
        let grown = ((age - far * 16.0) / 12.0).clamp(0.0, 1.0);
        let at = ice.from + line * far;
        if grown > 0.0 {
            let flip = if random(k + 60) < 0.5 { -1.0 } else { 1.0 };
            let size = Vec3::new(long / count / 2.0 * flip, (0.9 + 1.1 * random(k + 11)) * grown, light::ICE[1] * 2.0);
            out.push(Instance { form: LUCENT, ..instance(IceCrest, at - turn * Vec3::Y * (0.048 * size.y + 0.02), turn, size, (hex(FROST) * 0.9).extend(1.0), PLAIN) });
        }
        // 어는 앞머리가 하얗게 달려가고, 그 뒤로는 찬 김이 가라앉는다.
        let burst = (age - far * 16.0) / 26.0;
        if (0.0..1.0).contains(&burst) {
            fx::sprite(out, at + Vec3::Y * 0.2, 2.8, (hex(FROST), 0.8 * (1.0 - burst)), (0, 0.0, 0.0));
            fx::puff(out, at + Vec3::Y * 0.3 * burst, 2.2, hex(0xb8d8e8) * 0.8, (k * 9, burst));
        }
        let p = (time * 0.25 + random(k + 5)).fract();
        let side = turn * Vec3::Z * light::ICE[1] * if k % 2 == 0 { 1.0 } else { -1.0 };
        fx::puff(out, at + side - Vec3::Y * (0.2 + 0.8 * p), 1.2, hex(0x9cc4d8) * 0.4, (k * 17 + 3, p));
        if ice.trembles(world.tick) > 0.0 {
            let p = (time * 1.4 + random(k + 25)).fract();
            fx::sprite(out, at + side - Vec3::Y * (0.4 + 3.5 * p * p), 0.2, (Vec3::ONE, (1.0 - p) * 2.0), (5, random(k), 0.0));
        }
    }
}

/// 달빛 한 줄기. 푸른 안개 속의 가는 심지다. 밝은 물결과 티끌이 떠 가 어디로 가는 빛인지 보인다.
pub fn ray(out: &mut Vec<Instance>, from: Vec3, to: Vec3, radius: f32, strength: f32, time: f32) {
    let long = from.distance(to);
    let turn = Quat::from_rotation_arc(Vec3::X, (to - from).normalize_or(Vec3::X));
    // 겹친 심지가 흰 막대로 뭉치지 않게 넓은 안개는 옅게, 심지는 가늘게 둔다.
    fx::beam(out, from, to, radius * 4.5, Style::Tint(hex(HAZE)), 0.22 * strength);
    fx::beam(out, from, to, radius * 0.6, Style::Tint(hex(HAZE)), 0.28 * strength);
    // 빛을 타고 달리는 물결
    for k in 0..(long / 9.0).ceil() as u32 {
        let run = (time * 6.0 / long + k as f32 / (long / 9.0).ceil()).fract();
        fx::sprite(out, from.lerp(to, run), radius * 6.5, (hex(HALO), 0.40 * strength * (run * PI).sin().sqrt()), (0, 0.0, 0.0));
    }
    // 줄기를 천천히 감아 도는 먼지. 빛에 든 것만 반짝인다.
    for k in 0..(long / 0.7) as u32 {
        let run = (random(k + 3) + time * (0.25 + 0.6 * random(k + 90)) / long).fract();
        let far = radius * (0.5 + 4.0 * random(k + 41));
        let off = turn * Quat::from_rotation_x(k as f32 * 2.4 + time * (0.3 + random(k + 7) * 0.6)) * Vec3::Y * far;
        let glint = 0.35 + 0.65 * (time * 1.7 + k as f32 * 1.3).sin().max(0.0);
        fx::sprite(out, from.lerp(to, run) + off, 0.16 + 0.24 * random(k + 23) * random(k + 23), (MOONLIGHT, strength * glint * (run * PI).sin().sqrt()), (1, random(k), 0.0));
    }
}

/// 청동 테에 물린 외눈. `left`만큼 뜨여 있다가 천천히 감긴다. `turn`의 +z를 본다. 뜨인 만큼을 돌려준다.
pub fn eyeball(out: &mut Vec<Instance>, at: Vec3, turn: Quat, size: f32, left: f32, time: f32) -> f32 {
    let sight = hex(SIGHT);
    let ahead = turn * Vec3::Z;
    let wake = (left * 4.0).min(1.0);
    // 감긴 눈도 틈으로 옅게 숨 쉬어, 빛을 기다리는 것임을 알린다.
    let doze = 0.42 + 0.14 * (time * 1.6).sin();
    let metal = |shape, turn: Quat, size: Vec3, tint: f32| Instance { form: LUCENT, ..instance(shape, at, turn, size, Vec3::splat(tint).extend(1.0), PLAIN) };
    // 뜨이면 가시가 벌어지고, 검게 그을었던 쇠가 빛을 받는다.
    out.push(metal(EyeSetting, turn, Vec3::new(size, size, size) * (1.0 + 0.10 * wake), 0.45 + 0.75 * wake));
    // 깨어난 눈동자는 좌우로 천천히 살핀다.
    let gaze = turn * Quat::from_rotation_y((time * 0.7 + at.x).sin() * 0.14 * wake);
    out.push(instance(FallIris, at, gaze, Vec3::splat(size), (sight * (1.0 + doze)).lerp(sight * 2.6 + 0.12, wake).extend(1.0), GLOW));
    if wake > 0.0 {
        // 세로로 선 눈동자
        out.push(instance(Ball, at + gaze * Vec3::Z * 0.55 * size, gaze, Vec3::new(0.13 * wake, 0.60, 0.13) * size, hex(0x04161e).extend(1.0), GLOW));
    }
    // 잠든 눈도 실눈이라 눈인 줄 안다.
    let open = 0.30 + 0.70 * left.sqrt() * wake;
    for flip in [0.0, PI] {
        // 다 떠도 눈꺼풀의 가장자리는 남는다.
        let lid = turn * Quat::from_rotation_z(flip) * Quat::from_rotation_x(-open * 0.95);
        out.push(metal(FallLid, lid, Vec3::splat(size), 0.5 + 0.5 * wake));
    }
    fx::sprite(out, at + ahead * 0.8 * size, (2.4 + 1.9 * wake) * size, (sight, (doze * 0.8).max(0.6 * wake)), (0, 0.0, 0.0));
    if wake > 0.0 {
        // 눈에서 부채처럼 새는 빛살과 떠오르는 빛가루
        for k in 0..5 {
            let way = turn * Quat::from_rotation_y((k as f32 - 2.0) * 0.32 + (time * 0.4 + k as f32).sin() * 0.06) * Quat::from_rotation_x((time * 0.3 + k as f32 * 2.0).sin() * 0.16) * Vec3::Z;
            fx::beam(out, at + ahead * 0.6 * size, at + way * 2.6 * size, 0.42 * size, Style::Tint(sight), 0.09 * wake);
        }
        for k in 0..8 {
            let p = (time * 0.4 + random(k + 70)).fract();
            let off = turn * Quat::from_rotation_z(k as f32 * 2.4 + p) * Vec3::X * size * (0.9 + 0.8 * p) + ahead * size * 0.5;
            fx::sprite(out, at + off + Vec3::Y * p * 0.8, 0.22 * size, (sight, wake * (p * PI).sin()), (1, random(k), 0.0));
        }
    }
    wake
}

/// 감실에 모신 눈. `at`은 눈동자고 `turn`의 +z를 본다. 감실은 `watcher`로 따로 세운다.
pub fn eye(out: &mut Vec<Instance>, world: &World, group: usize, at: Vec3, turn: Quat, time: f32) {
    let hold = light::AFTERGLOW[usize::from(!world.solo())] as f32;
    let s = world.level.switches.iter().find(|s| s.group == group && s.pos.distance(at) < 0.3);
    let left = s.map_or(0.0, |s| if s.on_until == u32::MAX { 1.0 } else { s.on_until.saturating_sub(world.tick) as f32 / hold }).min(1.0);
    eyeball(out, at, turn, 0.95, left, time);
}

/// 눈을 모실 돌 감실.
pub fn watcher(out: &mut Vec<Instance>, at: Vec3, turn: Quat) {
    out.push(instance(Watcher, at, turn, Vec3::ONE, (hex(super::THEME.trim) * 2.0).extend(1.0), BRICK));
}
