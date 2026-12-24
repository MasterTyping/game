//! 정령의 얼굴. 눈, 눈썹, 코, 입을 얼굴의 타원체 위에 눕혀 그리므로 옆에서 보아도 뜨지 않는다.
//! 성의 심장만은 모형에 눈을 파 두어서 눈을 `heart.rs`가 짓고, 여기서는 겉면과 붓 자국만 빌린다.

use glam::{Mat3, Mat4, Quat, Vec2, Vec3};

use super::{Mood, State};
use crate::models::{Rig, hex, instance};
use crate::puppet::{Look, Stage};
use crate::render::{GLOW, Instance, SPIRIT};
use crate::shapes::Shape::{Ball, Dab};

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
    fn seam(&self, a: Vec2, b: Vec2, lift: f32) -> (Vec3, Quat, f32) {
        let ((a, out), (b, _)) = (self.skin(a, lift), self.skin(b, lift));
        let x = (b - a).normalize_or(Vec3::X);
        let up = out.cross(x).normalize();
        ((a + b) / 2.0, Quat::from_mat3(&Mat3::from_cols(x, up, x.cross(up))), a.distance(b))
    }

    /// 점마다 굵기를 적은 붓 자국. 점 사이를 곡선으로 잇고, 토막을 깊이 겹쳐 마디가 보이지 않게 한다.
    pub fn stroke(&self, rig: &mut Rig, points: &[(Vec2, f32)], lift: f32, color: u32) {
        let (last, parts) = (points.len() - 1, (points.len() * 3).min(15));
        let dot = |i: usize| points[i].0.extend(points[i].1);
        let along = |u: f32| {
            let i = (u as usize).min(last - 1);
            let ([a, b, c, d], t) = ([i.saturating_sub(1), i, i + 1, (i + 2).min(last)].map(dot), u - i as f32);
            (b * 2.0 + (c - a) * t + (a * 2.0 - b * 5.0 + c * 4.0 - d) * t * t + (b * 3.0 - a - c * 3.0 + d) * t * t * t) / 2.0
        };
        for i in 0..parts {
            let [from, mid, to] = [0.0, 0.5, 1.0].map(|k| along((i as f32 + k) * last as f32 / parts as f32));
            let ((at, turn, long), wide) = (self.seam(from.truncate(), to.truncate(), lift), mid.z.max(0.003));
            rig.turned(Dab, at, turn, Vec3::new(long * 3.0, wide, wide * 0.7), hex(color));
        }
    }

    #[cfg(test)]
    pub fn numbers(&self) -> Vec<f32> {
        [self.0, self.1].concat()
    }
}

/// 앞에서 본 얼굴 좌표(x, y)로 적는다. 바깥은 저마다의 눈에서 코의 반대쪽이다.
pub struct Face {
    pub bone: &'static str,
    pub skull: Skull,
    pub eye: [f32; 2],
    /// 눈의 반너비와 반높이.
    pub size: [f32; 2],
    /// 바깥 눈꼬리가 올라간 각도(도).
    pub tilt: f32,
    /// 평소에 눈을 뜬 정도(0~1).
    pub lid: f32,
    pub white: u32,
    /// 눈동자의 테두리, 위쪽, 아래쪽의 밝은 색.
    pub iris: [u32; 3],
    /// 눈동자가 스스로 빛난다.
    pub glow: bool,
    /// 속눈썹과 입의 색, 쌍꺼풀과 콧날의 옅은 색.
    pub line: u32,
    pub soft: u32,
    /// 눈에서 잰 눈썹의 높이, 반길이, 바깥이 올라간 각도.
    pub brow: [f32; 3],
    pub nose: [f32; 2],
    /// 입 가운데의 자리와 반너비. 한쪽 입꼬리가 올라간 높이는 +이면 보는 사람의 왼쪽이다.
    pub mouth: [f32; 2],
    pub grin: [f32; 2],
    pub bite: Bite,
    /// 늘 조금 벌린 입.
    pub parted: f32,
    /// 코와 입이 붙는, 앞으로 나온 주둥이.
    pub muzzle: Option<Skull>,
}

/// 입에서 보이는 것.
pub enum Bite {
    Tongue,
    Fang,
    Nothing,
}

/// 눈을 다 감았을 때의 줄과 다 떴을 때의 위 눈꺼풀이 눈 가운데에서 떨어진 몫.
const LOW: f32 = -0.6;
const HIGH: f32 = 1.5;

impl Face {
    /// 겉면을 따라 눕힌 타원. `lift`는 가운데가 겉면에서 뜬 높이, `thick`은 두께다.
    fn lay(skull: &Skull, rig: &mut Rig, at: Vec2, (along, across): (Vec2, Vec2), (lift, thick): (f32, f32), color: u32) {
        let (spot, out) = skull.skin(at, lift);
        let flat = |v: Vec2| v.extend(-(v.x * out.x + v.y * out.y) / out.z.min(-0.25));
        // 거울에 비춘 눈의 면이 뒤집히지 않게 한다.
        let side = if flat(along).cross(flat(across)).dot(out) < 0.0 { -1.0 } else { 1.0 };
        let model = Mat4::from_cols((flat(along) * side).extend(0.0), flat(across).extend(0.0), (out * thick).extend(0.0), spot.extend(1.0));
        rig.out.push(Instance { model, ..instance(Ball, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, hex(color).extend(1.0), rig.material) });
    }

    pub fn draw(&self, s: &mut Stage, look: &Look, m: &Mood) {
        look.on(s, self.bone, |rig| {
            rig.material = SPIRIT;
            let frown = look.dials[MAD];
            for side in [1.0, -1.0] {
                self.eye(rig, side, look, m, frown);
            }
            let nose = Vec2::from(self.nose);
            let muzzle = self.muzzle.as_ref().unwrap_or(&self.skull);
            Self::lay(muzzle, rig, nose - Vec2::Y * 0.012, (Vec2::X * 0.062, Vec2::Y * 0.022), (0.0, 0.03), self.soft);
            Self::lay(muzzle, rig, nose, (Vec2::X * 0.046, Vec2::Y * 0.030), (0.006, 0.05), self.line);
            self.lips(rig, muzzle, look.dials[GAPE].max(if m.state == State::Sleep { 0.12 + 0.08 * m.wave(0.28, 0.0) } else { self.parted }));
        });
    }

    fn eye(&self, rig: &mut Rig, side: f32, look: &Look, m: &Mood, frown: f32) {
        let [a, h] = self.size;
        let (sin, cos) = (self.tilt + 9.0 * frown.max(0.0)).to_radians().sin_cos();
        let (u, v) = (Vec2::new(side * cos, sin) * a, Vec2::new(-side * sin, cos) * h);
        let at = Vec2::new(side * self.eye[0], self.eye[1]);
        let spot = |x: f32, y: f32| at + u * x + v * y;
        let bow = |x: f32| (1.0 - x * x).max(0.0).powf(0.62);

        let open = (self.lid + look.dials[WIDE]).clamp(0.0, 1.25) * (1.0 - m.shut());
        // 움찔할 때는 꼭 감아 눈꼬리가 위로 접힌다.
        let squeeze = if m.state == State::Flinch { m.shut() } else { 0.0 };
        let low = LOW * (1.0 - 1.5 * squeeze);
        let lid = |x: f32| (low + HIGH * open) * bow(x);
        if open > 0.12 {
            let (mid, half) = (LOW + HIGH / 2.0 * open, HIGH / 2.0 * open);
            Self::lay(&self.skull, rig, spot(0.0, mid), (u * 1.94, v * half * 2.0), (-0.004, 0.036), self.white);
            // 눈동자는 눈꺼풀에 위가 잘린 것처럼 속눈썹 밑으로 들어간다.
            let wide = 0.47 * a;
            let tall = (half * h * 1.12).min(wide * 1.12);
            let gaze = Vec2::new((-m.look * 0.9 * side + 0.12 * m.wave(0.11, 0.0) * side).clamp(-1.0, 1.0) * 0.34, 0.0);
            let iris = |x: f32, y: f32| spot(gaze.x, mid) + Vec2::Y * (half * h * 1.05 - tall).min(0.0) + Vec2::new(x * wide, y * tall + 0.12 * tall);
            let round = |x: f32, y: f32| (Vec2::X * wide * 2.0 * x, Vec2::Y * tall * 2.0 * y);
            Self::lay(&self.skull, rig, iris(0.0, 0.0), round(1.0, 1.0), (0.008, 0.034), self.iris[0]);
            rig.material = if self.glow { GLOW } else { SPIRIT };
            Self::lay(&self.skull, rig, iris(0.0, -0.04), round(0.84, 0.86), (0.012, 0.034), self.iris[1]);
            Self::lay(&self.skull, rig, iris(0.0, -0.42), round(0.62, 0.44), (0.0165, 0.032), self.iris[2]);
            rig.material = SPIRIT;
            Self::lay(&self.skull, rig, iris(0.0, 0.02), round(0.25, 0.62), (0.0215, 0.030), self.line);
            rig.material = GLOW;
            Self::lay(&self.skull, rig, iris(0.40, 0.34), round(0.27, 0.27), (0.027, 0.024), 0xffffff);
            rig.material = SPIRIT;
            // 아래 눈꺼풀은 바깥 반쪽만 가늘게 긋는다.
            let line = [0.0, 0.35, 0.68, 0.96].map(|x| (spot(x, LOW * bow(x) - 0.04), h * [0.05, 0.11, 0.11, 0.08][(x * 3.1) as usize]));
            self.skull.stroke(rig, &line, 0.006, self.line);
        }
        // 위 속눈썹. 바깥으로 갈수록 굵다가 눈꼬리에서 가늘게 치켜 올라간다.
        let up = 0.10 + 0.05 * open;
        let lash = [(-1.04, 0.10), (-0.78, 0.22), (-0.42, 0.33), (0.0, 0.42), (0.42, 0.48), (0.76, 0.46), (1.0, 0.34)];
        let mut lash = lash.map(|(x, w)| (spot(x, lid(x) + up * w * 3.0), h * w)).to_vec();
        lash.push((spot(1.34, 0.36 + 0.2 * low), h * 0.05));
        self.skull.stroke(rig, &lash, 0.016, self.line);
        let hair = [(spot(0.72, lid(0.72) + 0.15), h * 0.22), (spot(1.10, lid(0.72) + 0.62), h * 0.05)];
        self.skull.stroke(rig, &hair, 0.016, self.line);
        let crease = [-0.62, -0.2, 0.25, 0.7].map(|x: f32| (spot(x, (0.55 * low + (HIGH * open).max(0.55)) * bow(x) + 0.50), h * 0.075));
        self.skull.stroke(rig, &crease, 0.0, self.soft);

        let [high, long, lean] = self.brow;
        let (sin, cos) = (lean + 24.0 * frown).to_radians().sin_cos();
        let mid = at + Vec2::new(0.0, high + 0.030 * (open - self.lid) - 0.045 * frown.max(0.0));
        let brow = [(-1.0, 0.0, 0.20), (-0.5, 0.17, 0.30), (0.0, 0.26, 0.27), (0.5, 0.20, 0.18), (1.0, -0.06, 0.05)];
        let brow = brow.map(|(x, y, w)| (mid + Vec2::new(side * (x * cos - y * sin), x * sin + y * cos) * long, long * w));
        self.skull.stroke(rig, &brow, 0.006, self.line);
    }

    fn lips(&self, rig: &mut Rig, skull: &Skull, gape: f32) {
        let ([wide, up], at) = (self.grin, Vec2::from(self.mouth));
        let side = if up < 0.0 { -1.0 } else { 1.0 };
        let lip = |x: f32| at + Vec2::new(side * x * wide, up.abs() * (0.5 * x + 0.5 * x * x) - 0.10 * wide * (1.0 - x * x));
        if gape > 0.05 {
            let half = 0.62 * wide;
            let tall = gape.min(1.3) * wide * 1.1;
            let mid = lip(0.22) - Vec2::Y * tall * 0.44;
            Self::lay(skull, rig, mid, (Vec2::X * (half * 2.0 + 0.022), Vec2::Y * (tall + 0.022)), (0.000, 0.026), self.line);
            Self::lay(skull, rig, mid, (Vec2::X * half * 2.0, Vec2::Y * tall), (0.004, 0.026), 0x6a2430);
            Self::lay(skull, rig, mid - Vec2::Y * tall * 0.24, (Vec2::X * half * 1.35, Vec2::Y * tall * 0.50), (0.010, 0.026), 0xf08a80);
        }
        match self.bite {
            // 혀끝을 살짝 문다.
            Bite::Tongue if gape <= 0.05 => Self::lay(skull, rig, lip(0.42) - Vec2::Y * wide * 0.15, (Vec2::X * wide * 0.46, Vec2::Y * wide * 0.42), (0.002, 0.030), 0xf0857c),
            Bite::Tongue | Bite::Nothing => {}
            Bite::Fang => skull.stroke(rig, &[(lip(0.52), wide * 0.26), (lip(0.50) - Vec2::Y * wide * 0.34, wide * 0.04)], 0.012, 0xffffff),
        }
        let line = [-1.0, -0.66, -0.33, 0.0, 0.33, 0.66, 1.0].map(|x: f32| (lip(x), wide * (0.13 - 0.05 * x * x)));
        skull.stroke(rig, &line, 0.010, self.line);
    }
}

#[cfg(test)]
mod tests {
    use super::super::{clock, crystal, garden, heart};

    /// 모형 스크립트와 얼굴의 수가 어긋나면 눈이 뜨거나 파묻힌다.
    #[test]
    fn faces_match_their_scripts() {
        let garden = (include_str!("../../assets/critters/garden.py"), garden::faces());
        let clock = (include_str!("../../assets/critters/clock.py"), clock::faces());
        let crystal = (include_str!("../../assets/critters/crystal.py"), crystal::faces());
        let heart = (include_str!("../../assets/critters/heart.py"), heart::faces());
        for (script, faces) in [garden, clock, crystal, heart] {
            for (name, numbers) in faces {
                let line = script.lines().find_map(|l| l.strip_prefix(&format!("{name}_FACE = "))).unwrap_or_else(|| panic!("{name}_FACE가 없다"));
                let made: Vec<f32> = line.split(['(', ')', ',', ' ']).filter_map(|n| n.parse().ok()).collect();
                assert_eq!(made, numbers, "{name}");
            }
        }
    }
}
