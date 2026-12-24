//! 시작 화면의 배경. 폭풍 치는 밤, 구름 바다에서 솟은 절벽 위의 고딕 성.
//!
//! 성은 `assets/castle.py`로 조각해 미리 그린 그림이고, 하늘과 구름과 새와 불빛은 그때그때 그린다.

use glam::{Quat, Vec2, Vec3, Vec4};
use sim::rpg::Element;
use std::f32::consts::PI;

use crate::forms;
use crate::fx::sprite;
use crate::models::{Rig, hex, instance, random};
use sim::camera::Pose;

use crate::render::{GLOW, Instance, PLAIN, PLATE, SKY};
use crate::shapes::{PLATE_PART, Shape::*};

const CROW: u32 = 0x05070b;

/// 달의 방향. 셰이더와 같아야 한다.
const MOON: Vec3 = Vec3::new(0.385, 0.315, -0.867);

/// 성을 그린 카메라의 자리와, 그 그림이 z = 0에서 덮는 네모의 가운데와 너비(m). `castle.py`와 같아야 한다.
const LENS: Vec3 = Vec3::new(0.0, 4.0, 72.0);
const MIDDLE: Vec3 = Vec3::new(0.0, 14.0, 0.0);
const WIDE: f32 = 64.0;

/// 횃불의 자리. `castle.py`가 만든 `lights.json`에서 옮기고, 탑에 가려진 하나는 뺐다.
const TORCHES: [Vec3; 15] = [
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
    Vec3::new(18.70, 6.66, -1.00),
    Vec3::new(21.55, 3.76, -1.75),
    Vec3::new(-19.36, 2.26, 4.44),
];
/// 네 원소의 등불이 켜진 탑 끝.
const BEACONS: [(Vec3, Element); 4] = [
    (Vec3::new(18.82, 32.80, -3.40), Element::Water),
    (Vec3::new(-2.65, 36.12, -1.30), Element::Fire),
    (Vec3::new(-10.53, 33.62, -1.90), Element::Wind),
    (Vec3::new(3.65, 33.50, -5.00), Element::Earth),
];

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::view_proj;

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
