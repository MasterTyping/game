//! 모형 성. 둥근 두 서재의 탁자 위에는 작은 모형이 짐벌에 매달려 기울고, 그 사이에는 같은 모형이 아홉 배로 커져 누워 있다.
//!
//! 탁자의 사람은 모형 속에서 벽 너머의 거인으로 보이고, 모형 속의 사람은 탁자 위에서 손톱만 한 등불로 보인다.

use glam::{Mat4, Quat, Vec2, Vec3};
use sim::heart::model::{HALLWAYS, HEART, LEVERS, PLINTH, ROUND, SCALE, SLIDERS, STUDIES, giant, stop, tiny};
use sim::heart::layout::MEMORY;
use sim::{Player, World};
use std::f32::consts::{FRAC_PI_2, PI};

use super::candle;
use super::stump::{EMBER, stone};
use crate::dressing::heart as relics;
use crate::models::{hex, instance};
use crate::render::{Instance, LUCENT, PLAIN};
use crate::shapes::Shape::*;
use crate::{devices, fx};

/// 다 기울었을 때의 각도(라디안).
const LEAN: f32 = 0.2;
/// 두 서재에서 아치가 난 쪽.
fn arch(n: usize) -> f32 {
    let (low, high) = HALLWAYS[n];
    let at = Vec3::new(MEMORY + if n == 0 { high[0] } else { low[0] }, 0.0, (low[1] + high[1]) / 2.0) - STUDIES[n];
    // 문턱길은 벽을 지나는 데서 x와 나란하다.
    let z = at.z / (ROUND + 0.5);
    if n == 0 { 0.0 } else { PI + z.asin() }
}

pub fn decor(out: &mut Vec<Instance>) {
    let v = Vec3::new;
    let still = Quat::IDENTITY;
    let mut plain = |shape, at: Vec3, turn: Quat, size: Vec3, k: f32| out.push(instance(shape, at, turn, size, Vec3::splat(k).extend(1.0), PLAIN));
    for (n, mid) in STUDIES.into_iter().enumerate() {
        plain(StudyBooks, mid, Quat::from_rotation_y(arch(n)), Vec3::ONE, 1.25);
        plain(StudyTable, mid, still, Vec3::ONE, 1.2);
        // 서재 안으로는 튀어나오지 않는다.
        let (low, high) = ([HALLWAYS[n].0[0].max(30.4), HALLWAYS[n].0[1]], HALLWAYS[n].1);
        let long = high[0] - low[0];
        let count = (long / 6.2).round().max(1.0);
        for k in 0..count as i32 {
            plain(StudyPorch, v(MEMORY + low[0] + long * (k as f32 + 0.5) / count, 0.0, (low[1] + high[1]) / 2.0), still, v(long / count / 6.2, 1.0, 1.0), 1.2);
        }
    }
    for shape in [ModelGarden, ModelClock, ModelGlass] {
        plain(shape, HEART, still, Vec3::ONE, 1.3);
    }
    // 모형이 놓인 거인의 책상. 화면은 늘 북쪽을 보므로 살림은 북쪽에만 놓는다.
    let desk = HEART - Vec3::Y * PLINTH * SCALE;
    for (x, z) in [(-20.0, -31.0), (20.0, -31.0), (-20.0, -9.0), (20.0, -9.0), (-20.0, 13.0), (20.0, 13.0), (-20.0, 35.0), (20.0, 35.0)] {
        plain(GiantDesk, desk + v(x, 0.0, z), if z == -9.0 { Quat::from_rotation_y(PI) } else { still }, Vec3::ONE, 0.95);
    }
    plain(GiantBooks, desk + v(-22.0, 0.0, -31.5), Quat::from_rotation_y(0.25), Vec3::ONE, 1.15);
    plain(GiantBooks, desk + v(24.0, 0.0, -34.0), Quat::from_rotation_y(-0.5), v(0.9, 1.2, 0.9), 1.0);
    plain(GiantCandle, desk + v(-6.5, 0.0, -30.5), still, Vec3::ONE, 1.2);
    plain(GiantCandle, desk + v(38.0, 0.0, -27.0), Quat::from_rotation_y(2.0), Vec3::splat(0.8), 1.2);
    // 서재의 살림. 책장 앞에 붙여 둔다.
    for (n, mid) in STUDIES.into_iter().enumerate() {
        let at = |deg: f32, r: f32| mid + Quat::from_rotation_y(deg.to_radians()) * Vec3::X * r;
        let face = |deg: f32| Quat::from_rotation_y((deg - 90.0).to_radians());
        for deg in [62.0, 118.0, 200.0, 330.0] {
            // 두 번째 서재는 거울처럼 놓인다.
            candle(out, at(if n == 0 { deg } else { 180.0 - deg }, 12.6));
        }
        for (shape, deg, size) in [(HighChair, 232.0, 1.15), (ElementJars, 252.0, 1.1), (Relics, 300.0, 1.1), (Reliquary, 160.0, 1.0)] {
            let deg = if n == 0 { deg } else { 180.0 - deg };
            relics::put(out, shape, at(deg, 12.5), face(deg), size);
        }
        // 북쪽 문의 돌벽
        for side in [-1.0, 1.0] {
            stone(out, FlipColumn, mid + v(side * 2.7, 0.0, -13.3), still, v(0.7, 0.9, 0.7));
        }
    }
}

/// 무게를 실을 자리. 그을린 쇠 발자국 두 짝이 숯불 위에 놓이고, 움직일 가구 `from`에서 불씨가 넘어와 그리로 내려앉는다.
fn tread(out: &mut Vec<Instance>, from: Vec3, at: Vec3, wide: f32, (pulse, time): (f32, f32)) {
    fx::floor(out, at, wide, (hex(EMBER), pulse), (3, 0.0));
    for side in [-1.0, 1.0] {
        let foot = instance(Footmark, at + Vec3::new(side * 0.42, 0.0, side * 0.15), Quat::from_rotation_x(-FRAC_PI_2), Vec3::new(-side * 2.0, 2.0, 0.6), Vec3::splat(0.3).extend(1.0), PLAIN);
        out.push(Instance { form: LUCENT, ..foot });
    }
    let arc = |p: f32| from.lerp(at, p) + Vec3::Y * (1.6 * (p * PI).sin() + 0.15);
    for k in 0..5 {
        let p = (time * 0.4 + k as f32 / 5.0).fract();
        let swell = (p * PI).sin().sqrt();
        fx::sprite(out, arc(p), 0.9, (hex(EMBER), swell), (0, 0.0, 0.0));
        fx::missile(out, fx::Style::Tint(hex(EMBER)), arc(p), arc(p + 0.05) - arc(p), 0.2 * swell, (k * 40, 0.0));
    }
    // 불씨가 내려앉을 때마다 고리가 번진다.
    fx::ring(out, at + Vec3::Y * 0.03, 4.2, EMBER, Some((time * 2.0).fract()));
    devices::motes(out, at, 0.9, hex(EMBER), time, 5, 8);
}

/// 모형이 기운 자세.
fn lean(tilt: Vec2) -> Quat {
    let way = Vec3::new(tilt.x, 0.0, tilt.y);
    Quat::from_scaled_axis(Vec3::Y.cross(way) * LEAN)
}

fn tilt(world: &World, t: f32) -> Vec2 {
    let model = &world.level.floor.as_ref().expect("층 안이다").heart.model;
    model.was.lerp(model.tilt, t)
}

/// `out[first..]`에 그린 `p`를 다른 크기로 한 번 더 그린다. 탁자의 사람은 거인으로, 모형 속의 사람은 탁자 위의 작은 사람으로.
pub fn echo(out: &mut Vec<Instance>, first: usize, world: &World, p: &Player) {
    if world.room() != Some(5) || !p.active() {
        return;
    }
    let mut copy = |to: Mat4| {
        for n in first..out.len() {
            let mut part = out[n];
            part.model = to * part.model;
            out.push(part);
        }
    };
    let others = |test: fn(&Player) -> bool| world.players.iter().flatten().any(test);
    if let Some(mid) = giant(p).and_then(|_| STUDIES.into_iter().find(|s| s.distance(p.pos) < ROUND)) {
        // 동쪽과 서쪽에 선 거인은 두 서재의 벽 속에 묻히므로 그리지 않는다.
        if (p.pos.x - mid.x).abs() * SCALE < 32.0 && others(|p| tiny(p.pos)) {
            copy(Mat4::from_translation(HEART) * Mat4::from_scale(Vec3::splat(SCALE)) * Mat4::from_translation(-mid - Vec3::Y * PLINTH));
        }
    } else if tiny(p.pos)
        && let Some(mid) = STUDIES.into_iter().find(|s| world.players.iter().flatten().any(|p| s.distance(p.pos) < ROUND))
    {
        let turn = lean(tilt(world, 1.0));
        copy(Mat4::from_translation(mid + Vec3::Y * PLINTH) * Mat4::from_quat(turn) * Mat4::from_scale(Vec3::splat(1.0 / SCALE)) * Mat4::from_translation(-HEART));
    }
}

pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let Some(floor) = &world.level.floor else { return };
    if world.players.iter().any(Option::is_some) && world.room() != Some(5) {
        return;
    }
    let v = Vec3::new;
    let warm = hex(EMBER);
    let model = &floor.heart.model;
    let bright = Vec3::splat(1.35).extend(1.0);
    let now = tilt(world, t);
    let shapes = [SlideRobe, SlideClocks, SlideBooks, SlidePots, SlideRobe];
    let across = |way: Vec3| if way.x == 0.0 { Quat::from_rotation_y(FRAC_PI_2) } else { Quat::IDENTITY };
    let spots: [Vec3; 5] = std::array::from_fn(|n| {
        let set = &floor.sets[model.sets[n]];
        SLIDERS[n].at + SLIDERS[n].way * (set.was + (set.value - set.was) * t)
    });
    for (n, &at) in spots.iter().enumerate() {
        out.push(instance(shapes[n], at, across(SLIDERS[n].way), Vec3::ONE, bright, PLAIN));
        // 놋쇠 띠에 어린 빛. 움직이는 것은 이 가구뿐이다.
        for side in [-1.0, 1.0] {
            fx::sprite(out, at + across(SLIDERS[n].way) * v(side * 2.2, 0.5, 1.0), 1.5, (warm, 0.4), (0, 0.0, 0.0));
            fx::sprite(out, at + across(SLIDERS[n].way) * v(side * 2.2, 0.5, -1.0), 1.5, (warm, 0.4), (0, 0.0, 0.0));
        }
        // 기운 쪽으로 홈이 빛나며 어디로 미끄러질지 보인다.
        let way = SLIDERS[n].way.normalize();
        let pull = way.x * now.x + way.z * now.y;
        if pull.abs() > 0.2 {
            let (from, to) = if pull > 0.0 { (SLIDERS[n].at, SLIDERS[n].at + SLIDERS[n].way) } else { (SLIDERS[n].at + SLIDERS[n].way, SLIDERS[n].at) };
            for k in 0..4 {
                let part = (time * 0.45 + k as f32 / 4.0).fract();
                fx::floor(out, from.lerp(to, part) + Vec3::Y * 0.08, 1.5, (warm, pull.abs().min(0.8) * (part * PI).sin()), (3, 0.0));
            }
        }
    }
    let turn = lean(now);
    let small = |at: Vec3| turn * ((at - HEART) / SCALE);
    // 모형 속의 사람이 다음에 지날 문. 거인에게는 밟을 자리를, 혼자면 무게를 실을 자리를 비춘다.
    let next = world.players.iter().flatten().filter(|p| p.active() && tiny(p.pos)).find_map(|p| stop(p.pos)).filter(|&k| !model.is_away(k));
    let pulse = 0.6 + 0.25 * (time * 3.0).sin();
    let helped = world.players.iter().flatten().any(|p| p.active() && STUDIES.into_iter().any(|s| s.distance(p.pos) < ROUND + 1.0));
    if let Some(k) = next.filter(|_| !helped) {
        tread(out, spots[k] + Vec3::Y, HEART + LEVERS[k] + Vec3::Y * 0.07, 4.2, (pulse, time));
    }
    for mid in STUDIES {
        let foot = mid + Vec3::Y * PLINTH;
        out.push(instance(ModelMini, foot, turn, Vec3::ONE, Vec3::splat(1.5).extend(1.0), PLAIN));
        for (n, &at) in spots.iter().enumerate() {
            let spot = foot + small(at);
            let hot = next == Some(n);
            out.push(instance(shapes[n], spot, turn * across(SLIDERS[n].way), Vec3::splat(1.35 / SCALE), (Vec3::splat(if hot { 2.2 } else { 1.5 })).extend(1.0), PLAIN));
            fx::sprite(out, spot + Vec3::Y * 0.3, if hot { 1.5 } else { 0.7 }, (warm, if hot { pulse } else { 0.4 }), (0, 0.0, 0.0));
        }
        // 손톱만 한 사람은 제 빛깔의 등불로 찾는다.
        for (p, color) in world.players.iter().zip([0xffa24a, 0x7ec8ff]) {
            let Some(p) = p.as_ref().filter(|p| p.active() && tiny(p.pos)) else { continue };
            let at = foot + small(p.prev_pos.lerp(p.pos, t));
            fx::sprite(out, at + Vec3::Y * 0.16, 1.9, (hex(color), 1.0), (0, 0.0, 0.0));
            fx::missile(out, fx::Style::Tint(hex(color)), at + Vec3::Y * 0.4, Vec3::NEG_Y, 0.12, (color % 97, 0.0));
        }
        if let Some(k) = next {
            tread(out, foot + small(spots[k]), mid + SLIDERS[k].way.normalize() * 5.2 + Vec3::Y * 0.09, 3.6, (pulse, time));
        }
    }
    for (at, size) in [(v(-6.5, 5.1, -30.5), 4.2), (v(38.0, 2.4, -27.0), 3.4)] {
        fx::flame(out, HEART + at, size, 1.0, 9);
        fx::sprite(out, HEART + at + Vec3::Y, size * 4.0, (warm, 0.4), (0, 0.0, 0.0));
    }
}
