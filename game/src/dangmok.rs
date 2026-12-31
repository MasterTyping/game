//! 2층 보스 당목의 모습과 자세. 모형과 뼈대는 식구로 설 때와 같은 `assets/dangmok.glb` 하나이고(`folk`), 원점은 발바닥에서 1.4 위다.
// shortcut: 어느 동작에서나 가만히 서서 숨만 쉰다, 싸움을 얹을 때 `pose`와 `omen`을 채운다

use std::sync::LazyLock;

use glam::{Mat4, Quat, Vec3};
use sim::arena::Stage as Ground;
use sim::boss::Boss;
use sim::folk::Who;

use crate::folk::{kit, read};
use crate::puppet::{Hands, Look, Moves, Pose, Stage};
use crate::render::{DRY, Instance, PLAIN};
use crate::shapes::Shape::{self, *};

const BODY: [Shape; 6] = [DangmokHead, Dangmok, DangmokGear, DangmokHammer, DangmokClapper, DangmokPlates];
/// 발바닥에서 원점까지.
pub const HIGH: f32 = 1.4;

/// `assets/folk/dangmok-*.txt`의 자세. 새 자세는 여기에 이름과 함께 더한다.
/// `count`는 망치를 세워 짚고 빈손을 펴 하나씩 세는 순간, `down`은 그 손바닥으로 아래를 눌러 "내려가라"고 하는 순간이다. 둘을 오가면 손짓이 된다.
const STANCES: [(&str, &str); 9] = [
    ("charge", include_str!("../assets/folk/dangmok-charge.txt")),
    ("clap", include_str!("../assets/folk/dangmok-clap.txt")),
    ("count", include_str!("../assets/folk/dangmok-count.txt")),
    ("down", include_str!("../assets/folk/dangmok-down.txt")),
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
