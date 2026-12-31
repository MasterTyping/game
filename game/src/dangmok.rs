//! 2층 보스 당목의 모습과 자세. 모형과 뼈대는 식구로 설 때와 같은 `assets/dangmok.glb` 하나이고(`folk`), 원점은 발바닥에서 1.4 위다.
// shortcut: 어느 동작에서나 가만히 서서 숨만 쉰다, 싸움을 얹을 때 `pose`와 `omen`을 채운다

use std::sync::LazyLock;

use glam::{Mat4, Quat, Vec3};
use sim::arena::Stage as Ground;
use sim::boss::Boss;
use sim::folk::Who;
use sim::tale::HANDS;

use crate::folk::{kit, read};
use crate::models::instance;
use crate::puppet::{Hands, Look, Moves, Pose, Stage};
use crate::render::{DRY, Instance, PLAIN};
use crate::shapes::Shape::{self, *};

const BODY: [Shape; 6] = [DangmokHead, Dangmok, DangmokGear, DangmokHammer, DangmokClapper, DangmokPlates];
/// 편 왼손의 손바닥 위. 기본 자세의 모형 좌표다.
const PALM: Vec3 = Vec3::new(-1.03, 0.66, 0.18);
/// 발바닥에서 원점까지.
pub const HIGH: f32 = 1.4;

/// `assets/folk/dangmok-*.txt`의 자세. 새 자세는 여기에 이름과 함께 더한다.
const STANCES: [(&str, &str); 7] = [
    ("charge", include_str!("../assets/folk/dangmok-charge.txt")),
    ("clap", include_str!("../assets/folk/dangmok-clap.txt")),
    ("kneel", include_str!("../assets/folk/dangmok-kneel.txt")),
    ("lift", include_str!("../assets/folk/dangmok-lift.txt")),
    ("look", include_str!("../assets/folk/dangmok-look.txt")),
    ("slam", include_str!("../assets/folk/dangmok-slam.txt")),
    ("stuck", include_str!("../assets/folk/dangmok-stuck.txt")),
];

// 숙소의 놋쇠와 싸움이 부르기 전에는 시험만 쓴다.
#[allow(dead_code)]
/// 이름으로 찾은 자세. 사이는 `Pose::mix`로 섞는다.
pub fn stance(name: &str) -> &'static Pose {
    static ALL: LazyLock<Vec<Pose>> = LazyLock::new(|| STANCES.iter().map(|(_, text)| read(&kit(Who::Dangmok).bones, text, |joint, by| Some((joint.to_owned(), by)))).collect());
    &ALL[STANCES.iter().position(|s| s.0 == name).unwrap_or_else(|| panic!("당목에게 {name} 자세가 없다"))]
}

#[allow(dead_code)]
/// 규칙이 움직이지 않는 당목의 몸. 숙소에 선 놋쇠처럼 발의 자리와 도는 각(라디안)과 빛깔로 세운다.
pub fn figure(s: &mut Stage, pose: &Pose, feet: Vec3, turn: f32, tint: Vec3) {
    let at = Mat4::from_rotation_translation(Quat::from_rotation_y(turn), feet + Vec3::Y * HIGH);
    Look::new(&kit(Who::Dangmok).bones, pose, [0.0; 2], at).coat(s, &BODY, tint, (PLAIN, DRY));
}

/// 진 뒤 종추를 내미는 손이 다 나온 정도. 내밀지 않으면 없다.
fn giving(b: &Boss) -> Option<f32> {
    (b.act == HANDS && b.hp <= 0.0).then(|| (b.ticks as f32 / 26.0).min(1.0)).map(|x| x * x * (3.0 - 2.0 * x))
}

/// 무릎을 꿇은 채 왼손을 앞으로 펴고 고개를 든다.
pub fn offer(b: &Boss, h: &mut Hands) {
    const REACH: &str = include_str!("../assets/folk/dangmok-give.txt");
    static GIVE: LazyLock<Pose> = LazyLock::new(|| read(&kit(Who::Dangmok).bones, REACH, |joint, by| Some((joint.to_owned(), by))));
    if let Some(out) = giving(b) {
        h.pose = h.pose.mix(&GIVE, out);
    }
}

/// `first`부터 그린 몸에서 허리의 종추를 떼고, 펴 든 왼손에 가로로 얹는다.
pub fn hand_over(s: &mut Stage, b: &Boss, look: &Look, first: usize) {
    if giving(b).is_none() {
        return;
    }
    let body = s.out.split_off(first);
    s.out.extend(body.into_iter().filter(|i| i.shape != DangmokClapper as u32));
    let palm = look.spot("HandL", PALM);
    let across = b.facing.cross(Vec3::Y).normalize_or(Vec3::X);
    // 모형의 추는 못에서 아래로 늘어진다. 가운데가 손바닥에 놓이게 눕힌다.
    let lay = Quat::from_rotation_arc(Vec3::NEG_Y, across);
    s.out.push(instance(WellClapper, palm - lay * Vec3::new(0.0, -1.15, 0.14), lay, Vec3::ONE, Vec3::ONE.extend(1.0), PLAIN));
}

/// 이긴 뒤 상 뒤에 무릎을 꿇고 앉은 당목. 종추는 내주고 없다. 가까이 온 사람 쪽으로 고개를 돌린다.
pub fn seated(s: &mut Stage, feet: Vec3, near: Option<Vec3>, time: f32) {
    let mut h = Hands { bones: &kit(Who::Dangmok).bones, pose: stance("kneel").clone(), rates: [0.0; 2] };
    let breath = (time * 1.6).sin();
    h.size("Chest", 1.0 + breath * 0.004, 1.0 + breath * 0.006, 1.0 + breath * 0.008);
    // 졌을 때와 같은 자세에서 고개를 들고 허리를 폈다. 몸은 +z를 본다.
    let to = near.map_or(Vec3::Z * 9.0, |p| p - feet);
    let side = (to.x.atan2(to.z)).clamp(-0.9, 0.9).to_degrees() * ((6.0 - to.length()) / 2.5).clamp(0.0, 1.0);
    for (joint, up, part) in [("Chest", 7.0 + breath * 0.4, 0.15), ("Neck", 6.0, 0.35), ("Head", 11.0 - breath * 0.4, 0.5)] {
        h.turn(joint, up, side * part, 0.0);
    }
    let at = Mat4::from_rotation_translation(Quat::from_rotation_y(std::f32::consts::PI), feet + Vec3::Y * HIGH);
    let body: Vec<Shape> = BODY.into_iter().filter(|b| *b != DangmokClapper).collect();
    Look::new(h.bones, &h.pose, [0.0; 2], at).coat(s, &body, Vec3::ONE, (PLAIN, DRY));
}

pub fn pose(_: &Boss, m: &Moves, h: &mut Hands) {
    let breath = (m.clock * 1.6).sin();
    h.size("Chest", 1.0 + breath * 0.004, 1.0 + breath * 0.006, 1.0 + breath * 0.008);
    h.turn("Chest", breath * 0.4, 0.0, 0.0);
    h.turn("Head", -breath * 0.4, 0.0, 0.0);
}

pub fn draw(s: &mut Stage, b: &Boss, look: &Look) {
    if b.flash > 21 {
        look.body(s, &BODY, true, Vec3::ONE);
    } else {
        look.coat(s, &BODY, Vec3::ONE, (PLAIN, DRY));
    }
}

/// 바닥에 보이는 동작의 예고.
pub fn omen(_: &mut Vec<Instance>, _: &Boss, _: &Ground, _: Vec3) {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::puppet::{Puppet, Troupe};
    use sim::castle::Place;

    /// 종탑의 보스는 당목으로 그려지고, 자세마다 온몸이 성하다.
    #[test]
    fn he_stands_as_the_boss_of_the_belfry() {
        let (troupe, mut puppet) = (Troupe::load(), Puppet::default());
        let b = Boss::new(Place::Belfry, Vec3::Y * HIGH, 1.0, 1.0);
        puppet.tick(&troupe, Some(&b), (false, false));
        let (mut out, mut bones) = (vec![], vec![]);
        puppet.draw(&troupe, &mut Stage { out: &mut out, bones: &mut bones }, &b, 1.0, 0.0);
        assert!(BODY.iter().all(|s| out.iter().any(|i| i.shape == *s as u32)));
        for (name, _) in STANCES {
            assert!(kit(Who::Dangmok).bones.place(stance(name)).iter().all(|m| m.w_axis.is_finite() && m.w_axis.truncate().length() < 6.0), "{name}");
        }
    }
}
