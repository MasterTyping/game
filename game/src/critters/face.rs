//! 네 층의 얼굴이 함께 쓰는 표정과 겉면. 눈을 짓는 법은 모형마다 다르므로 층의 파일에 있다.

use glam::{Mat3, Quat, Vec2, Vec3};

/// 표정을 담는 `Pose::dials`의 자리. 눈을 크게 뜬 정도, 성난 정도, 입을 벌린 정도다. 3부터는 층마다 다르게 쓴다.
pub const WIDE: usize = 0;
pub const MAD: usize = 1;
pub const GAPE: usize = 2;

/// 얼굴이 되는 타원체의 가운데와 지름. 모형 스크립트의 `*_FACE`와 같아야 한다.
pub struct Skull(pub [f32; 3], pub [f32; 3]);

impl Skull {
    /// 앞에서 (x, y)를 볼 때 겉에서 `lift`만큼 뜬 자리와 그곳의 바깥쪽.
    pub fn skin(&self, p: Vec2, lift: f32) -> (Vec3, Vec3) {
        let (at, half) = (Vec3::from(self.0), Vec3::from(self.1) / 2.0);
        let q = (p - at.truncate()) / half.truncate();
        // 옆으로 벗어난 점도 앞쪽에 붙든다.
        let q = q.extend(-(1.0 - q.length_squared()).max(0.02).sqrt());
        let out = (q / half).normalize();
        (at + q * half + out * lift, out)
    }

    /// 겉을 따라 두 점을 잇는 토막의 가운데, x축이 선을 따르고 z축이 겉에 선 회전, 길이.
    pub fn seam(&self, a: Vec2, b: Vec2, lift: f32) -> (Vec3, Quat, f32) {
        let ((a, out), (b, _)) = (self.skin(a, lift), self.skin(b, lift));
        let x = (b - a).normalize_or(Vec3::X);
        let up = out.cross(x).normalize();
        ((a + b) / 2.0, Quat::from_mat3(&Mat3::from_cols(x, up, x.cross(up))), a.distance(b))
    }

    #[cfg(test)]
    pub fn numbers(&self) -> Vec<f32> {
        [self.0, self.1].concat()
    }
}

#[cfg(test)]
mod tests {
    use super::super::{clock, garden, heart};

    /// 모형 스크립트와 얼굴의 수가 어긋나면 눈이 뜨거나 파묻힌다.
    #[test]
    fn faces_match_their_scripts() {
        let garden = (include_str!("../../assets/critters/garden.py"), garden::faces());
        let clock = (include_str!("../../assets/critters/clock.py"), clock::faces());
        let heart = (include_str!("../../assets/critters/heart.py"), heart::faces());
        for (script, faces) in [garden, clock, heart] {
            for (name, numbers) in faces {
                let line = script.lines().find_map(|l| l.strip_prefix(&format!("{name}_FACE = "))).unwrap_or_else(|| panic!("{name}_FACE가 없다"));
                let made: Vec<f32> = line.split(['(', ')', ',', ' ']).filter_map(|n| n.parse().ok()).collect();
                assert_eq!(made, numbers, "{name}");
            }
        }
    }
}
