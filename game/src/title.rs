//! 시작 화면의 배경. 폭풍 치는 밤, 구름 바다에서 솟은 절벽 위의 고딕 성.
//!
//! 성은 `assets/castle.py`로 조각해 미리 그린 그림이고, 하늘과 구름과 새와 불빛은 그때그때 그린다.

use glam::{Mat4, Quat, Vec2, Vec3, Vec4};
use sim::rpg::Element;
use std::f32::consts::PI;

use crate::forms;
use crate::door::{FLIGHT, STRIKE};
use crate::fx::sprite;
use crate::models::{Rig, hex, instance, random};
use sim::DT;
use sim::camera::Pose;

use crate::render::{GLOW, Instance, PLAIN, PLATE, SKY};
use crate::shapes::{PLATE_PART, Shape::*};

const CROW: u32 = 0x05070b;
const FLAG: u32 = 0x9c1f26;

/// 달의 방향. 셰이더와 같아야 한다.
const MOON: Vec3 = Vec3::new(0.385, 0.315, -0.867);

/// 성을 그린 카메라의 자리와, 그 그림이 z = 0에서 덮는 네모의 가운데와 너비(m). `castle.py`와 같아야 한다.
const LENS: Vec3 = Vec3::new(0.0, 4.0, 72.0);
const MIDDLE: Vec3 = Vec3::new(0.0, 14.0, 0.0);
const WIDE: f32 = 64.0;

/// 횃불의 자리. `castle.py`가 만든 `lights.json`에서 옮기고, 탑에 가려진 하나는 뺐다.
const TORCHES: [Vec3; 20] = [
    Vec3::new(0.85, -0.64, 9.50),
    Vec3::new(4.75, -0.64, 9.50),
    Vec3::new(0.90, -1.49, 11.97),
    Vec3::new(-3.42, -3.50, 11.97),
    Vec3::new(-11.53, 0.61, 7.59),
    Vec3::new(-4.05, 0.86, 8.21),
    Vec3::new(9.81, 0.46, 7.52),
    Vec3::new(17.52, -0.14, 3.50),
    Vec3::new(-12.60, 3.26, 5.55),
    Vec3::new(-7.02, 25.96, 0.05),
    Vec3::new(10.43, 5.66, 3.35),
    Vec3::new(-7.55, 14.66, 0.55),
    Vec3::new(18.70, 7.21, -1.02),
    Vec3::new(21.55, 3.76, -1.75),
    Vec3::new(-19.36, 2.26, 4.44),
    Vec3::new(-1.46, 0.36, 8.48),
    Vec3::new(13.78, 1.26, 6.48),
    Vec3::new(20.03, 2.26, -0.80),
    Vec3::new(-9.38, 7.46, -0.42),
    Vec3::new(25.00, 0.46, -0.69),
];
/// 네 원소의 등불이 켜진 탑 끝.
const BEACONS: [(Vec3, Element); 4] = [
    (Vec3::new(18.82, 32.80, -3.40), Element::Water),
    (Vec3::new(-2.65, 36.12, -1.30), Element::Fire),
    (Vec3::new(-10.53, 33.62, -1.90), Element::Wind),
    (Vec3::new(3.65, 33.50, -5.00), Element::Earth),
];

/// 성문의 가운데. `castle.py`의 gatehouse다.
const GATE: Vec3 = Vec3::new(2.80, -1.9, 8.9);
/// 연기가 오르는 굴뚝과, 깃발이 나부끼는 탑 끝.
const CHIMNEY: Vec3 = Vec3::new(8.60, 25.20, -6.60);
const FLAGS: [Vec3; 2] = [Vec3::new(-12.60, 12.10, 7.00), Vec3::new(25.10, 17.60, -3.00)];

/// 성 안의 자리가 그림의 판 위에서 보이는 곳.
fn on_plate(at: Vec3) -> Vec3 {
    LENS + (at - LENS) * LENS.z / (LENS.z - at.z)
}

/// 움직이지 않는 전경. 한 번만 만든다.
pub fn scenery() -> Vec<Instance> {
    let size = WIDE * PLATE_PART;
    // 겹친 띠만큼 오른쪽과 아래가 잘려 왼쪽 위에 맞춘다.
    let at = MIDDLE + Vec3::new(size - WIDE, WIDE - size, 0.0) / 2.0;
    vec![
        instance(Ball, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(7000.0), Vec4::ONE, SKY),
        Instance { form: PLATE, ..instance(Plate, at, Quat::IDENTITY, Vec3::new(size, size, 1.0), Vec4::ONE, GLOW) },
    ]
}

/// 불빛과 안개와 새처럼 움직이는 것. 프레임마다 그린다.
pub fn alive(out: &mut Vec<Instance>, time: f32) {
    let mut rig = Rig::new(out, Vec3::ZERO, Quat::IDENTITY);
    // 달 앞을 도는 큰 새와, 탑을 맴도는 까마귀 떼
    let hunter = Vec3::new(0.0, 5.0, 40.0) + MOON.normalize() * 86.0 + Vec3::new(-3.0 + (time * 0.21).sin() * 8.0, -4.0 + (time * 0.34).sin() * 1.6, 0.0);
    bird(&mut rig, hunter, Quat::from_rotation_z((time * 0.21).cos() * -0.25) * Quat::from_rotation_y(-0.9), 0.18 + (time * 1.4).sin() * 0.28, 2.3);
    for i in 0..8 {
        let turn = time * 0.20 + i as f32 * 0.33 + (i % 3) as f32 * 2.1;
        let at = Vec3::new(-4.0 + turn.cos() * 17.0, 28.0 + (i % 4) as f32 * 2.2 + (time * 0.7 + i as f32).sin(), turn.sin() * 13.0);
        bird(&mut rig, at, Quat::from_rotation_y(-turn), (time * 6.0 + i as f32 * 1.3).sin() * 0.6, 0.7);
    }
    for (i, tip) in FLAGS.into_iter().enumerate() {
        let mut at = on_plate(tip) + Vec3::Z * 0.3;
        rig.turned(Box, at - Vec3::Y * 0.35, Quat::IDENTITY, Vec3::new(0.11, 1.9, 0.11), hex(CROW));
        // 끝으로 갈수록 크게 너울거린다.
        for n in 0..14 {
            let part = n as f32 / 14.0;
            let wave = time * 5.0 - part * 5.5 + i as f32 * 1.7;
            let turn = Quat::from_rotation_z(wave.sin() * (0.15 + 0.35 * part) - 0.12);
            let way = turn * Vec3::X * 0.16;
            rig.turned(Box, at + way / 2.0, turn, Vec3::new(0.20, 0.95 * (1.0 - part * 0.8), 0.05), hex(FLAG) * (0.75 + 0.4 * wave.cos()));
            at += way;
        }
    }
    for n in 0..9 {
        let part = (time * 0.07 + n as f32 / 9.0).fract();
        let at = on_plate(CHIMNEY) + Vec3::new(part * part * 7.0, part * 7.5, 0.4);
        sprite(out, at, 1.3 + part * 4.2, (Vec3::new(0.130, 0.165, 0.215), 0.75 * (part * 12.0).min(1.0) * (1.0 - part)), (11, random(n * 5), 0.10));
    }
    // 횃불의 빛무리
    for (i, torch) in TORCHES.into_iter().enumerate() {
        let beat = 0.8 + 0.2 * (time * 9.0 + i as f32 * 2.4).sin() * (time * 5.3 + i as f32).sin();
        sprite(out, on_plate(torch) + Vec3::Z * 0.4, 2.6, (hex(0xff8a30), 0.26 * beat), (0, 0.0, 0.0));
    }
    for (i, (at, element)) in BEACONS.into_iter().enumerate() {
        let beat = 0.75 + 0.25 * (time * 1.6 + i as f32 * 1.9).sin();
        let color = hex(forms::color(Some(element)));
        let at = on_plate(at) + Vec3::Z * 0.4;
        sprite(out, at, 5.0, (color, 0.45 * beat), (0, 0.0, 0.0));
        sprite(out, at, 1.8, (color, beat), (1, 0.0, 0.0));
    }
    // 절벽을 감고 흐르는 물안개
    for i in 0..46 {
        let r = |n: u32| random(i * 7 + n + 3000);
        let part = (r(0) + time * (0.006 + r(1) * 0.006)).fract();
        let at = Vec3::new((part - 0.5) * 92.0, -20.0 + r(2) * 7.0, 2.0 + r(3) * 20.0);
        sprite(out, at, 13.0 + r(4) * 13.0, (Vec3::new(0.050, 0.092, 0.142), 0.30 * (part * PI).sin()), (11, r(5), 0.12));
    }
}

/// 날개를 펼친 새의 검은 그림자. `flap`은 날개를 든 정도다.
fn bird(rig: &mut Rig, at: Vec3, turn: Quat, flap: f32, size: f32) {
    rig.material = PLAIN;
    rig.turned(Ball, at, turn, Vec3::new(0.42, 0.36, 1.3) * size, hex(CROW));
    rig.turned(Box, at + turn * Vec3::Z * 0.8 * size, turn, Vec3::new(0.5, 0.06, 0.6) * size, hex(CROW));
    for side in [-1.0, 1.0] {
        // 팔꿈치에서 한 번 꺾인다.
        let inner = turn * Quat::from_rotation_z(side * (flap + 0.15));
        let outer = turn * Quat::from_rotation_z(side * (flap * 0.4 - 0.25)) * Quat::from_rotation_y(side * -0.35);
        let elbow = at + inner * Vec3::X * side * 1.1 * size;
        rig.turned(Box, at + inner * Vec3::X * side * 0.55 * size, inner, Vec3::new(1.15, 0.07, 0.75) * size, hex(CROW));
        rig.turned(Box, elbow + outer * Vec3::X * side * 0.6 * size, outer, Vec3::new(1.3, 0.05, 0.5) * size, hex(CROW));
    }
}

/// 번개가 치는 간격(초)과, 큰 줄기의 마디 수.
const STORM: f32 = 2.0;
const JOINTS: i32 = 88;

/// 번개의 줄기 하나. 셰이더의 `dir.xy / -dir.z`인 하늘의 판 위에서 `head`부터 `step`씩 나아간다.
struct Channel {
    head: Vec2,
    step: Vec2,
    count: i32,
    seed: i32,
    wide: f32,
    /// 끝에 남는 굵기.
    keep: f32,
    /// 가늘고 흐리게 돋아나는 첫 마디의 수.
    rise: f32,
    light: f32,
}

/// 0~1의 두 수.
fn toss(i: i32, seed: i32) -> Vec2 {
    let mut h = (i as u32).wrapping_mul(1597334677) ^ (seed as u32).wrapping_mul(3812015801);
    h = (h ^ (h >> 15)).wrapping_mul(2246822519);
    h = (h ^ (h >> 13)).wrapping_mul(3266489917);
    h ^= h >> 16;
    Vec2::new((h & 0xffff) as f32, (h >> 16) as f32) / 65535.0
}

/// 마디가 곧은 길에서 벗어난 만큼. 큰 굽이의 가운데를 거듭 밀어내어 크고 작게 꺾인다.
fn kink(i: i32, seed: i32) -> Vec2 {
    [(32, 7.6), (16, 4.56), (8, 2.74), (4, 1.64), (2, 0.98), (1, 0.59)].into_iter().map(|(cell, wide)| {
        let part = toss(i / cell, seed + cell).lerp(toss(i / cell + 1, seed + cell), (i % cell) as f32 / cell as f32) * 2.0 - 1.0;
        // 드물게 크게 꺾인다.
        part * (0.45 + 0.85 * part.abs()) * wide
    }).sum()
}

impl Channel {
    fn joint(&self, i: i32) -> Vec2 {
        let bent = kink(i, self.seed) - kink(0, self.seed);
        self.head + self.step * (i as f32 + bent.x * 0.4) + self.step.perp() * bent.y
    }

    /// `i`번째 마디에서 나아가는 쪽으로 갈라진 가지.
    fn fork(&self, i: i32, turn: f32, long: f32) -> Channel {
        Channel { head: self.joint(i), step: Vec2::from_angle(turn).rotate(self.step) * long, rise: 0.0, ..*self }
    }

    /// 여덟 마디씩 묶어 감싸는 원과 함께 담는다. 반지름이 음수면 줄기의 첫 묶음이다.
    fn pack(&self, out: &mut Vec<Vec4>, grown: f32) {
        let last = (self.count as f32 * grown).ceil() as i32;
        let spread = self.wide * 55.0;
        for first in (0..last).step_by(8) {
            let spots: Vec<Vec4> = (first..=first + 8).map(|i| {
                let i = i.min(last);
                let part = i as f32 / self.count as f32;
                let thick = self.wide * (1.0 + (self.keep - 1.0) * part) * (0.75 + 0.5 * toss(i / 3, self.seed + 90).x);
                let risen = ((i as f32 + 0.5) / self.rise).min(1.0);
                let fade = ((1.0 - part) / 0.55).min(1.0);
                self.joint(i).extend(thick * risen).extend(self.light * risen * (fade + (1.0 - fade) * self.keep))
            }).collect();
            let middle = spots.iter().map(|s| s.truncate().truncate()).sum::<Vec2>() / 9.0;
            let reach = spots.iter().map(|s| s.truncate().truncate().distance(middle)).fold(0.0, f32::max) + spread;
            out.push(middle.extend(if first == 0 { -reach } else { reach }).extend(spread));
            out.extend(spots);
        }
    }
}

/// 지금 하늘에 있는 번개를 셰이더가 읽는 차례로 담는다. 한 번 번쩍이고 사그라들어 눈에 깜박이지 않는다.
///
/// 처음 열은 (비추는 밝기, 줄기의 밝기, 구름에 가려지는 정도, 묶음의 수)와, 구름 속의 빛이 따라갈 큰 줄기의 아홉 자리다.
pub fn storm(time: f32) -> Vec<Mat4> {
    let (turn, t) = ((time / STORM) as i32, time % STORM);
    let alive = (t / 0.07).min(1.0) * (-(t - 0.07).max(0.0) * 6.5).exp() * ((0.5 - t) / 0.25).clamp(0.0, 1.0);
    let (a, b) = (toss(turn, 1), toss(turn, 2));
    let mix = |low: f32, high: f32, part: f32| low + (high - low) * part;
    let side = if a.x > 0.5 { 1.0 } else { -1.0 };
    let big = (mix(0.0018, 0.0028, b.x), 1.0, 0.85);
    // 크게 치는 것, 지평선의 먼 것, 첨탑 뒤로 떨어지는 것, 구름 속을 달리는 것이 다섯 번마다 다른 차례로 온다.
    let bag = toss(turn / 5, 9) * 3.99;
    let (head, end, (wide, power, veil)) = match (turn % 5 * (1 + bag.x as i32) + bag.y as i32) % 5 {
        0 => {
            let x = mix(-0.66, -0.36, a.x);
            (Vec2::new(x, 1.0), Vec2::new(x + mix(-0.10, 0.26, a.y), 0.02), big)
        }
        1 => {
            // 오른쪽 지평선은 달과 종탑에 가린다.
            let x = mix(-0.66, -0.36, a.x);
            (Vec2::new(x, mix(0.36, 0.46, a.y)), Vec2::new(x + mix(-0.07, 0.07, b.x), 0.04), (0.0012, 0.35, 0.45))
        }
        2 => (Vec2::new(mix(-0.34, 0.12, a.x), 1.02), Vec2::new(mix(-0.16, -0.05, a.y), 0.10), big),
        3 => (Vec2::new(-0.22 - side * 0.42, mix(0.50, 0.66, a.y)), Vec2::new(-0.22 + side * 0.46, mix(0.44, 0.70, b.y)), (0.0015, 0.55, 0.96)),
        _ => (Vec2::new(mix(0.10, 0.44, a.x), 1.0), Vec2::new(mix(0.20, 0.50, a.y), 0.02), big),
    };
    let mut out = vec![Vec4::new(alive * power, alive, veil, 0.0)];
    if alive > 0.0 {
        let grown = (t / 0.06).min(1.0);
        let seed = turn * 131;
        let light = (alive * 1.3).min(1.0);
        // 먼 번개는 화면 안의 맨하늘에서 시작하므로 머리를 구름빛에 녹인다.
        let rise = if power == 0.35 { 30.0 } else { 0.0 };
        let main = Channel { head, step: (end - head) / JOINTS as f32, count: JOINTS, seed, wide, keep: 0.75, rise, light };
        out.extend((0..9).map(|i| main.joint(i * JOINTS / 8).extend(power).extend(0.0)));
        main.pack(&mut out, grown);
        // 가지는 큰 줄기보다 먼저 꺼진다.
        let light = light * (-t * 6.0).exp();
        for i in 0..10 {
            let own = seed + 200 + i * 40;
            let (a, b) = (toss(1, own), toss(2, own));
            let start = 6 + i * 7 + (a.x * 12.0) as i32;
            if start as f32 > grown * JOINTS as f32 {
                continue;
            }
            let side = if b.y > 0.5 { 1.0 } else { -1.0 };
            // 대개 짧고 드물게 길다.
            let count = 8 + (34.0 * b.x * b.x) as i32;
            let fork = Channel { count, seed: own, wide: wide * mix(0.30, 0.55, b.x), keep: 0.12, light, ..main.fork(start, mix(0.35, 0.87, a.y) * side, mix(0.60, 0.95, a.x)) };
            fork.pack(&mut out, grown);
            for j in 0..2 {
                let c = toss(3 + j, own);
                let side = if (j == 0) == (b.y > 0.4) { 1.0 } else { -1.0 };
                let twig = fork.fork((count as f32 * mix(0.25, 0.75, c.y)) as i32, mix(0.35, 0.80, c.x) * side, 0.72);
                Channel { count: 4 + count / 2, seed: own + 7 + j, wide: wide * 0.22, keep: 0.05, ..twig }.pack(&mut out, grown);
            }
        }
        out[0].w = (out.len() / 10 - 1) as f32;
    }
    out.chunks(4).map(|c| Mat4::from_cols_slice(&std::array::from_fn::<_, 16, _>(|i| c.get(i / 4).map_or(0.0, |v| v[i % 4])))).collect()
}

/// 1280×720에서 메뉴가 차지하는 왼쪽의 너비.
pub const COLUMN: f32 = 430.0;

/// 메뉴를 성 옆에 둘 만큼 넓은 창인지. 좁으면 성을 가운데 두고 위아래에 글을 쓴다.
pub fn beside(size: Vec2) -> bool {
    size.x >= size.y * 1.3
}

/// 시작 화면의 글과 틀에 곱할 값.
pub fn fit(size: Vec2) -> f32 {
    let base = if beside(size) { Vec2::new(1280.0, 720.0) } else { Vec2::new(560.0, 900.0) };
    (size / base).min_element()
}

/// 눈과 바라보는 곳. 성은 그림 한 장이라 옆으로 조금만 움직인다. 낮은 데서 올려다보아 성이 번개 치는 하늘로 솟는다.
pub fn view(time: f32, size: Vec2) -> Pose {
    let sway = Quat::from_rotation_y((time * 0.09).sin() * 0.03);
    let far = if beside(size) { 62.0 * (1.5 * size.y / size.x).max(1.0) } else { 80.0 };
    let eye = sway * Vec3::new(0.0, 4.0 + (time * 0.15).sin(), far);
    let castle = Vec3::Y * if beside(size) { 14.5 } else { 12.0 };
    // 메뉴가 없는 쪽의 한가운데에 성이 오도록 고개를 왼쪽으로 돌린다.
    let aside = if beside(size) { COLUMN * fit(size) / size.x * 0.86 } else { 0.0 };
    let turn = (aside * crate::render::half(sim::camera::LENS) * size.x / size.y).atan();
    Pose::new(eye, eye + Quat::from_rotation_y(turn) * (castle - eye))
}

/// 시작을 누르고 `now`틱이 지났을 때의 화면. 성문을 향해 점점 빠르게 날아든다.
pub fn dive(from: Pose, now: f32) -> Pose {
    let part = (now / FLIGHT as f32).min(1.0);
    let gate = on_plate(GATE);
    let near = gate + Vec3::new(-1.0, 1.5, 13.0);
    // 옆으로 치우쳤던 눈길을 먼저 문에 맞추고 나아간다.
    let look = from.target.lerp(gate, sim::camera::smooth((part * 1.5).min(1.0)));
    Pose { target: look, ..Pose::new(from.eye.lerp(near, part.powf(1.8)), look) }
}

/// `press`에 시작을 누르고 날아드는 동안 `storm`에 줄 시각. 치던 번개는 마저 사그라들고, 새 번개는 `STRIKE`에 한 번만 친다.
pub fn struck(press: f32, now: f32, calm: bool) -> f32 {
    let turn = ((press / STORM).floor() + 1.0) * STORM;
    if now < STRIKE as f32 || calm { (press + now * DT).min(turn - 0.01) } else { turn + (now - STRIKE as f32) * DT }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::view_proj;

    /// 번개는 간격마다 한 번만 밝아졌다가 다음 번개 전에 다 꺼진다.
    #[test]
    fn every_strike_flashes_once_and_goes_dark() {
        for turn in 0..60 {
            let glow: Vec<f32> = (0..480).map(|n| {
                let all = storm(turn as f32 * STORM + (n as f32 + 0.5) / 240.0);
                assert!(all.len() <= crate::render::MAX_BONES && all.iter().all(|m| m.is_finite()));
                all[0].x_axis.x
            }).collect();
            let peak = (0..480).max_by(|&a, &b| glow[a].total_cmp(&glow[b])).unwrap();
            assert!(glow[peak] > 0.3 && glow[..peak].is_sorted() && glow[peak..].iter().rev().is_sorted(), "{turn}번째");
            assert!(glow[120..].iter().all(|&g| g == 0.0), "{turn}번째");
        }
    }

    /// 언제 누르든 새 번개는 한 번뿐이고, 누를 때 치던 번개와도 1초는 떨어진다.
    #[test]
    fn taking_off_strikes_once_and_never_twice_a_second() {
        for press in (0..80).map(|n| 10.0 + n as f32 * 0.05) {
            for calm in [false, true] {
                let glow: Vec<bool> = (0..crate::door::LANDED).map(|n| storm(struck(press, n as f32, calm))[0].x_axis.y > 0.02).collect();
                let starts: Vec<usize> = (1..glow.len()).filter(|&n| glow[n] && !glow[n - 1]).collect();
                // 누른 바로 그때 시작한 번개는 시작 화면의 것이다.
                let new = starts.iter().filter(|&&n| n > 2).count();
                assert_eq!(new, usize::from(!calm), "{press}초 {starts:?}");
                assert!(starts.windows(2).all(|w| w[1] - w[0] >= 60), "{press}초 {starts:?}");
                assert!(glow[..STRIKE as usize].iter().skip(32).all(|g| !g));
            }
        }
    }

    /// 차례가 섞여도 다섯 번 안에 큰 번개 셋과 먼 것, 구름 속의 것이 하나씩 온다.
    #[test]
    fn every_kind_comes_once_in_five_strikes() {
        for group in 0..60 {
            let mut powers: Vec<f32> = (0..5).map(|n| storm((group * 5 + n) as f32 * STORM + 0.05)[0].y_axis.z).collect();
            powers.sort_by(f32::total_cmp);
            assert_eq!(powers, [0.35, 0.55, 1.0, 1.0, 1.0], "{group}번째 묶음");
        }
    }

    /// 떠다니는 동안 성이 화면과 글자에 잘리지 않고, 눈이 무엇에도 파묻히지 않는다.
    #[test]
    fn the_whole_castle_stays_in_view() {
        let still = scenery();
        let edges = [Vec3::new(-6.0, 41.5, 0.0), Vec3::new(-22.5, 8.0, 0.0), Vec3::new(26.4, 10.0, 0.0), Vec3::new(0.0, -7.0, 0.0)];
        for time in (0..240).map(|t| t as f32) {
            let mut all = still.clone();
            alive(&mut all, time);
            assert!(all.len() < 500, "{}", all.len());
            let around: Vec<_> = all.iter().filter(|i| i.material != SKY && i.form != PLATE).map(|i| {
                let size = (0..3).map(|n| i.model.col(n).truncate().length()).fold(0.0, f32::max);
                (i.model.w_axis.truncate(), size, i.shape)
            }).collect();
            for size in [Vec2::new(700.0, 900.0), Vec2::new(1024.0, 768.0), Vec2::new(1280.0, 720.0), Vec2::new(2100.0, 700.0)] {
                let pose = view(time, size);
                for (at, size, shape) in &around {
                    assert!(pose.eye.distance(*at) > size + 1.0, "{time}초에 {shape}번 도형");
                }
                // 넓은 창에서는 메뉴의 오른쪽, 좁은 창에서는 제목과 메뉴의 사이다.
                let menu = COLUMN * fit(size) / size.x * 2.0 - 1.0;
                let (left, low, high) = if beside(size) { (menu, -0.98, 0.98) } else { (-0.98, -0.42, 0.62) };
                for edge in edges {
                    let at = view_proj(pose, size).project_point3(edge);
                    assert!((left..0.98).contains(&at.x) && (low..high).contains(&at.y), "{time}초 {size} {edge} -> {at}");
                }
            }
        }
    }
}
