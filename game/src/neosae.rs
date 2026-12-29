//! 1층 보스 너새의 모습과 자세. 모형과 뼈대는 블렌더에서 구운 `assets/neosae.glb` 하나이고, 원점은 발바닥에서 1.8 위다.

use std::f32::consts::PI;

use glam::Vec3;
use sim::DT;
use sim::boss::Boss;
use sim::garden::nest::{CUT, FELL};

use crate::puppet::{Hands, Look, Moves, Stage, Sway};
use crate::render::{DRY, PLAIN};
use crate::shapes::Shape::{self, *};

const BODY: [Shape; 5] = [NeosaeHead, Neosae, NeosaeWings, NeosaeNeedle, NeosaeReel];

/// 줄을 쥔 왼손의 바닥.
pub const PALM: Vec3 = Vec3::new(-0.77, 0.16, -0.10);

// shortcut: 머리카락과 꼬리와 앞치마가 몸을 뒤따르지 않는다, 싸우는 동작을 넣을 때 채운다
pub const SWAYS: &[Sway] = &[];

/// 팔과 허벅지와 정강이를 돌린다. `half`는 그 앞의 반쪽 관절(Clav, Seat, Knee)이다. 둘이 똑같이 나누어 돌아야 어깨와 엉덩이와 무릎의 옷이 접히지 않는다.
fn limb(h: &mut Hands, half: &str, whole: &str, x: f32, y: f32, z: f32) {
    h.turn(half, x / 2.0, y / 2.0, z / 2.0);
    h.turn(whole, x / 2.0, y / 2.0, z / 2.0);
}

/// 왼손을 앞에 내려 두고 가만히 서서 숨을 쉰다. 두 발은 기본 자세 그대로 땅에 있다.
pub fn pose(b: &Boss, m: &Moves, h: &mut Hands) {
    let c = m.clock;
    let breath = (c * 1.6).sin();
    h.size("Chest", 1.0 + breath * 0.006, 1.0 + breath * 0.008, 1.0 + breath * 0.012);
    h.turn("Chest", breath * 0.6, 0.0, 0.0);
    h.turn("Head", -2.0 - breath * 0.6, 0.0, 0.0);
    limb(h, "ClavL", "ArmL", 22.0 - breath * 0.6, 0.0, 8.0);
    h.turn("ForeL", 32.0, 0.0, 16.0);
    h.turn("HandL", -12.0, 0.0, 0.0);
    limb(h, "ClavR", "ArmR", -breath * 0.6, 0.0, 0.0);
    if b.dazed > 0 {
        // 임시: 싸우는 자세가 생기면 이 갈래를 바꾼다. 흔들리면 선 채로 휘청이고, 줄이 끊기면 제 힘에 뒤로 나동그라진다.
        let ramp = |t: f32| (t.clamp(0.0, 1.0) * PI / 2.0).sin();
        let up = ramp(b.dazed as f32 / 24.0);
        let since = CUT as f32 - b.dazed as f32;
        let down = if b.level == FELL { (since / 16.0).clamp(0.0, 1.0).powi(2) * up } else { 0.0 };
        let sway = ramp(m.since / DT / 8.0) * up * (1.0 - down);
        h.turn("Hips", 80.0 * down - 16.0 * sway, 0.0, (c * 5.0).sin() * 13.0 * sway);
        h.shift("Hips", 0.0, -1.35 * down, 0.0);
        h.turn("Head", -22.0 * sway, 0.0, (c * 5.0 - 0.8).sin() * 12.0 * sway);
        // 당기던 줄이 사라진 손이 어깨 너머로 튕긴다.
        let jerk = if b.level == FELL { ramp(since / 5.0) * up } else { 0.0 };
        limb(h, "ClavL", "ArmL", 100.0 * jerk, 0.0, -20.0 * jerk);
        limb(h, "SeatR", "ThighR", 35.0 * down, 0.0, 8.0 * down);
        limb(h, "KneeR", "ShinR", -50.0 * down, 0.0, 0.0);
    }
    // 날개는 숨보다 조금 늦게 들썩인다.
    h.turn("Wing*", 0.0, 0.0, (c * 1.6 - 0.7).sin() * 0.8);
    for (n, bone) in ["Tail3", "Tail4", "Tail5", "Tail6", "Tail7"].into_iter().enumerate() {
        h.turn(bone, 0.0, (c * 0.9 - n as f32 * 0.6).sin() * 2.0, 0.0);
    }
}

pub fn draw(s: &mut Stage, b: &Boss, look: &Look, _: f32) {
    if b.flash > 21 {
        look.body(s, &BODY, true, Vec3::ONE);
    } else {
        look.coat(s, &BODY, Vec3::ONE, (PLAIN, DRY));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::puppet::Troupe;
    use crate::shapes::{Meshes, build};
    use sim::castle::Place;

    /// 동작이 부르는 관절이 모두 있고, 반쪽 관절은 제 팔다리의 바로 앞에 있다.
    #[test]
    fn joints_answer_to_their_names() {
        let bones = crate::puppet::Bones::load(crate::shapes::NEOSAE, "Neosae");
        assert_eq!(bones.names.len(), 79);
        let mut h = Hands { bones: &bones, pose: bones.rest(), rates: [0.0; 2] };
        for bone in ["Hips", "Spine", "Neck", "Hair3", "Knot", "Net2", "Reel", "Tail1", "Ear*", "Lock*", "Fore*", "Hand*", "Fing*", "Thumb*", "Foot*", "Toes*", "Elbow*", "Wrist*", "Ray1*", "Bow1*", "Tip1*", "Ray4*", "Tip4*", "Apron*", "Lap*", "Hem*", "Edge*"] {
            h.turn(bone, 0.0, 0.0, 0.0);
        }
        for (half, whole) in [("Clav", "Arm"), ("Seat", "Thigh"), ("Knee", "Shin")] {
            for side in ["R", "L"] {
                let mut h = Hands { bones: &bones, pose: bones.rest(), rates: [0.0; 2] };
                let at = h.place(&format!("{whole}{side}")).w_axis;
                limb(&mut h, &format!("{half}{side}"), &format!("{whole}{side}"), 40.0, 0.0, 0.0);
                let now = h.place(&format!("{whole}{side}"));
                assert!(now.w_axis.distance(at) < 1e-4, "{half}{side}와 {whole}{side}의 자리가 다르다");
                assert!((now.to_scale_rotation_translation().1.to_axis_angle().1.to_degrees() - 40.0).abs() < 0.1);
            }
        }
    }

    /// 숨을 쉬는 내내 그려질 정점이 깨지지 않고, 두 발은 땅에 있고, 키와 날개의 폭이 그럴듯하다.
    #[test]
    fn she_stands_on_the_ground_and_breathes() {
        let Meshes { vertices, ranges, .. } = build();
        let troupe = Troupe::load();
        let b = Boss { facing: Vec3::NEG_Z, ..Boss::new(Place::Roof, Vec3::Y * 1.8, 1.0, 1.0) };
        for clock in [0.0, 0.7, 1.9, 3.1, 60.0] {
            let (mut out, mut bones) = (vec![], vec![]);
            troupe.still(&mut Stage { out: &mut out, bones: &mut bones }, &b, b.pos, clock);
            assert_eq!(out.iter().map(|i| (i.material, i.form)).collect::<Vec<_>>(), [(PLAIN, DRY); 5]);
            let (mut low, mut high, mut soles) = (Vec3::MAX, Vec3::MIN, [f32::MAX; 2]);
            for i in &out {
                let range = &ranges[i.shape as usize];
                for v in &vertices[range.start as usize..range.end as usize] {
                    // `Instance::bones`는 1부터 센다.
                    let at: Vec3 = v.joints.iter().zip(v.weights).map(|(&j, w)| bones[i.bones as usize - 1 + usize::from(j)].transform_point3(v.position) * f32::from(w) / 255.0).sum();
                    let at = i.model.transform_point3(at);
                    assert!(at.is_finite() && v.normal.is_finite() && v.uv.is_finite());
                    (low, high) = (low.min(at), high.max(at));
                    let foot = &mut soles[usize::from(v.position.x < 0.1)];
                    if i.shape == Neosae as u32 {
                        *foot = foot.min(at.y);
                    }
                }
            }
            assert!(soles.iter().all(|y| y.abs() < 0.03), "{clock}: 발바닥 {soles:?}");
            let size = high - low;
            assert!((4.0..4.3).contains(&size.y) && (3.8..4.2).contains(&size.x), "{clock}: 크기 {size}");
        }
    }
}
