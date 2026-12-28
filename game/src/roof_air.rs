//! 비 갠 저녁 마을의 공기: 굴뚝의 연기, 등불의 불티, 날리는 잎과 티끌, 낮게 깔린 안개, 처마의 물방울.
//! 기억하는 것 없이 시각만 보고 그린다. 잎과 티끌은 세상의 칸에 매여 있어 사람이 걸어도 따라오지 않는다.

use std::f32::consts::{PI, TAU};

use glam::{IVec2, Vec3};
use sim::World;

use crate::models::{hex, random};
use crate::render::Instance;
use crate::weather::{self, DUSK, Weather};
use crate::{fx, worn};

/// 마을을 지나는 바람. 1초에 가는 거리이고 `Weather::wind`를 곱해 쓴다.
const WIND: Vec3 = Vec3::new(0.55, 0.0, 0.22);
/// 이보다 먼 것은 그리지 않는다.
const FAR: f32 = 30.0;
/// 티끌과 잎과 안개의 칸.
const CELL: f32 = 3.5;

/// `chimneys`는 굴뚝의 아가리, `lamps`는 불꽃의 자리다. `time`은 초이고 `t`는 지난 틱에서 지금까지의 0~1이다.
pub fn air(out: &mut Vec<Instance>, world: &World, time: f32, t: f32, chimneys: &[Vec3], lamps: &[Vec3]) {
    let weather = weather::of(world.place()).unwrap_or(&DUSK);
    let wind = WIND * weather.wind;
    let eyes: Vec<Vec3> = world.players.iter().flatten().map(|p| p.prev_pos.lerp(p.pos, t)).collect();
    let far = |at: Vec3| eyes.iter().map(|e| e.distance(at)).fold(f32::INFINITY, f32::min);
    for (n, &at) in chimneys.iter().enumerate() {
        smoke(out, at, wind, time, n as u32 * 97 + 5);
    }
    for (n, &at) in lamps.iter().enumerate() {
        let near = ((FAR * 0.6 - far(at)) / 6.0).clamp(0.0, 1.0);
        for i in 0..if near > 0.0 { 3 } else { 0 } {
            let luck = |k: u32| random(n as u32 * 41 + i * 7 + k);
            let p = (time * (0.16 + 0.10 * luck(0)) + luck(1)).fract();
            let curl = p * 5.0 + luck(2) * TAU;
            let spot = at + Vec3::new(curl.sin(), 0.0, curl.cos()) * 0.18 * p + wind * p * 1.1 + Vec3::Y * p * (0.8 + 0.9 * luck(3));
            // 늘 오르지 않고 이따금 튄다.
            let lit = near * (p * PI).sin() * (0.35 + 0.65 * (time * 0.9 + luck(4) * TAU).sin().max(0.0));
            fx::sprite(out, spot, 0.07 + 0.07 * luck(5), (hex(0xff9240), lit), (1, luck(6), 0.0));
        }
    }
    let mut seen: Vec<IVec2> = vec![];
    for &eye in &eyes {
        let home = (eye / CELL).floor();
        for n in 0..49 {
            let cell = IVec2::new(home.x as i32 + n % 7 - 3, home.z as i32 + n / 7 - 3);
            if seen.contains(&cell) {
                continue;
            }
            seen.push(cell);
            let middle = Vec3::new((cell.x as f32 + 0.5) * CELL, eye.y, (cell.y as f32 + 0.5) * CELL);
            // 제 칸이 아니라 가까운 사람까지의 거리로 옅어져 갑자기 나타나지 않는다.
            let near = ((10.0 - far(middle)) / 4.0).clamp(0.0, 1.0);
            if near > 0.0 {
                let ground = world.level.ground_below(middle + Vec3::Y).map_or(eye.y - 1.0, |g| middle.y + 1.0 - g.dist);
                drift(out, middle.with_y(ground), near, weather, time, (cell.x * 7919 + cell.y * 104_729) as u32);
            }
        }
    }
}

/// 처마 끝에서 떨어지는 물방울. `eaves`는 처마의 두 끝이고, 1.5m마다 한 자리에서 몇 초에 한 번 떨어져 바닥에서 튄다.
#[allow(dead_code)]
pub fn drips(out: &mut Vec<Instance>, world: &World, time: f32, eaves: &[[Vec3; 2]]) {
    for (n, [a, b]) in eaves.iter().enumerate() {
        let count = (a.distance(*b) / 1.5).ceil().max(1.0) as u32;
        for i in 0..count {
            let seed = n as u32 * 131 + i * 17;
            let from = a.lerp(*b, (i as f32 + random(seed)) / count as f32);
            if world.players.iter().flatten().all(|p| p.pos.distance(from) > FAR * 0.7) {
                continue;
            }
            let deep = world.level.ground_below(from).map_or(6.0, |g| g.dist);
            // 맺혔다가 떨어지고, 닿은 뒤에는 잔물이 튄다.
            let (every, land) = (2.2 + 3.0 * random(seed + 1), (deep / 4.9).sqrt());
            let s = (time + every * random(seed + 2)).rem_euclid(every) - 0.7;
            if s < 0.0 {
                fx::sprite(out, from, 0.03 + 0.04 * (s + 0.7), (Vec3::ONE, 0.8), (5, 0.0, 0.0));
            } else if s < land {
                fx::sprite(out, from - Vec3::Y * 4.9 * s * s, 0.055, (Vec3::ONE, 0.9), (5, 0.0, 0.0));
            } else {
                fx::splash(out, from - Vec3::Y * (deep - 0.02), 0.26, (seed, (s - land) / 0.3));
            }
        }
    }
}

/// 느리게 풀리며 바람에 눕는 연기 한 줄기.
fn smoke(out: &mut Vec<Instance>, at: Vec3, wind: Vec3, time: f32, seed: u32) {
    const COUNT: u32 = 16;
    for i in 0..COUNT {
        let life = time * 0.075 + i as f32 / COUNT as f32;
        let (p, turn) = (life.fract(), seed.wrapping_add(i * 13 + life as u32 * 101));
        let lean = wind * 9.0 * p * p + Vec3::new((p * 7.0 + time * 0.3).sin(), 0.0, (p * 5.0).cos()) * 0.35 * p;
        let spot = at + Vec3::Y * 6.5 * p * (1.0 - 0.25 * p) + lean;
        // 아가리에서는 짙고 좁고, 오를수록 넓게 풀려 하늘에 섞인다.
        let thick = 1.5 * (p * 12.0).min(1.0) * (1.0 - p).powf(1.4);
        fx::sprite(out, spot, 1.1 + 3.6 * p, (hex(0x85868c).lerp(hex(0x9a9ea8), p), thick), (11, random(turn), 0.02 + 0.40 * p));
    }
}

/// 한 칸의 공기. 티끌 둘과, 몇 칸에 하나씩 잎이나 안개가 있다.
fn drift(out: &mut Vec<Instance>, foot: Vec3, near: f32, weather: &Weather, time: f32, seed: u32) {
    let wind = WIND * weather.wind;
    let luck = |k: u32| random(seed.wrapping_add(k));
    // 티끌은 볕에만 빛나고, 젖은 티끌과 잎은 날리지 않는다.
    let sunny = (weather.tone.key[0] / DUSK.tone.key[0]).min(1.0);
    for i in 0..if weather.rain > 0.0 || sunny < 0.5 { 0 } else { 2 } {
        let own = |k: u32| luck(10 + i * 9 + k);
        let p = (time * 0.06 + own(0)).fract();
        let sway = Vec3::new((time * 0.31 + own(1) * TAU).sin(), 0.5 * (time * 0.23 + own(2) * TAU).sin(), (time * 0.27 + own(3) * TAU).cos()) * 0.5;
        let spot = foot + Vec3::new(own(4) - 0.5, 0.0, own(5) - 0.5) * CELL + sway + wind * (p - 0.5) * 3.0 + Vec3::Y * (0.5 + 2.6 * own(6));
        fx::sprite(out, spot, 0.035 + 0.03 * own(7), (hex(0xd8c4a0), 0.38 * sunny * near * (p * PI).sin()), (0, 0.0, 0.0));
    }
    match (luck(1) * 8.0) as u32 {
        0 | 1 if weather.rain == 0.0 => worn::leaf(out, foot, (4.2, CELL * 0.5), near, time, seed),
        2 => {
            // 발목 높이로 기어가는 안개. 바닥에 닿는 자리가 드러나지 않을 만큼 옅다.
            let p = (time * 0.035 + luck(2)).fract();
            let spot = foot + wind * (p - 0.5) * 9.0 + Vec3::Y * 0.55;
            fx::sprite(out, spot, 3.2 + 1.8 * p, (hex(0x7d858f), 0.6 * near * (p * PI).sin()), (11, luck(3), 0.10 + 0.3 * p));
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::castle::Place;
    use sim::level::Level;

    /// 같은 시각에는 같은 그림이고, 오래 켜 두어도 수가 정해진 만큼이다.
    #[test]
    fn the_air_is_cheap_and_repeats() {
        let world = World::new(Level::of(Place::Roof));
        let (chimneys, lamps) = ([Vec3::Y * 9.0; 6], [Vec3::ONE; 20]);
        let draw = |time: f32| {
            let mut out = vec![];
            air(&mut out, &world, time, 0.5, &chimneys, &lamps);
            drips(&mut out, &world, time, &[[Vec3::new(2.0, 6.0, 0.0), Vec3::new(14.0, 6.0, 0.0)]]);
            out
        };
        for time in [0.0, 1.7, 59.9, 7200.3] {
            let (a, b) = (draw(time), draw(time));
            assert!(!a.is_empty() && a.len() < 420, "{}", a.len());
            assert!(a.iter().all(|i| i.model.is_finite() && i.color.is_finite()));
            assert!(a.len() == b.len() && a.iter().zip(&b).all(|(a, b)| a.model == b.model && a.color == b.color));
        }
    }
}
