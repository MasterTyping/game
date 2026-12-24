//! 정원의 정령. 잎과 민물은 쫓아오고, 번개와 기운은 순찰한다. 뼈의 이름과 자리는 `assets/critters/garden.py`에 있다.

use glam::{Mat4, Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

use super::{Act, Coat, Flow, Mood, State, bit, step};
use crate::fx;
use crate::models::{Rig, hex, instance, random};
use crate::puppet::{Hands, Look, Stage, Sway, Track, Track::*, hit, k, pop};
use crate::render::{GLOW, Instance, SPIRIT};
use crate::shapes::Shape::{Ball, Cylinder};

pub static ACTS: [Act; 4] = [
    Act { sways: LAMB_SWAYS, pose: lamb, draw: lamb_face, coat: Coat { glow: 0.2, rim: 0.3, clear: 0.0, gloss: 0.0, flow: 0.0, kind: Flow::Water }, burst: (2, 0x9fd66a) },
    Act { sways: NEWT_SWAYS, pose: newt, draw: newt_face, coat: Coat { glow: 0.2, rim: 0.35, clear: 0.35, gloss: 0.9, flow: 0.3, kind: Flow::Water }, burst: (5, 0x8fe0dc) },
    Act { sways: QUILL_SWAYS, pose: quill, draw: quill_face, coat: Coat { glow: 0.3, rim: 0.25, clear: 0.0, gloss: 0.15, flow: 0.25, kind: Flow::Glint }, burst: (1, 0xe6f266) },
    Act { sways: FISH_SWAYS, pose: fish, draw: fish_face, coat: Coat { glow: 0.55, rim: 0.4, clear: 0.4, gloss: 0.5, flow: 0.4, kind: Flow::Water }, burst: (1, 0xa8f0ff) },
];

// ---- 얼굴. 눈, 눈썹, 코, 입을 얼굴의 타원체 위에 눕혀 그리므로 옆에서 보아도 뜨지 않는다.

/// 표정을 바꾸는 값. 위 눈꺼풀을 더 드는 정도, 눈썹을 안쪽으로 내리는 정도, 입을 벌리는 정도.
const LID: usize = 0;
const FROWN: usize = 1;
const GAPE: usize = 2;

/// 앞에서 본 얼굴 좌표(x, y)로 적는다. 바깥은 저마다의 눈에서 코의 반대쪽이다.
struct Face {
    bone: &'static str,
    /// 얼굴 타원체의 가운데와 지름. 모형 스크립트의 `*_FACE`와 같아야 한다.
    skull: ([f32; 3], [f32; 3]),
    eye: [f32; 2],
    /// 눈의 반너비와 반높이.
    size: [f32; 2],
    /// 바깥 눈꼬리가 올라간 각도(도).
    tilt: f32,
    /// 평소에 눈을 뜬 정도(0~1).
    lid: f32,
    white: u32,
    /// 눈동자의 테두리, 위쪽, 아래쪽의 밝은 색.
    iris: [u32; 3],
    /// 눈동자가 스스로 빛난다.
    glow: bool,
    /// 속눈썹과 입의 색, 쌍꺼풀과 콧날의 옅은 색.
    line: u32,
    soft: u32,
    /// 눈에서 잰 눈썹의 높이, 반길이, 바깥이 올라간 각도.
    brow: [f32; 3],
    nose: [f32; 2],
    /// 입 가운데의 자리와 반너비. 한쪽 입꼬리가 올라간 높이는 +이면 보는 사람의 왼쪽이다.
    mouth: [f32; 2],
    grin: [f32; 2],
    bite: Bite,
}

/// 벌린 입에서 보이는 것.
enum Bite {
    Tongue,
    Fang,
}

/// 눈을 다 감았을 때의 줄과 다 떴을 때의 위 눈꺼풀이 눈 가운데에서 떨어진 몫.
const LOW: f32 = -0.6;
const HIGH: f32 = 1.5;

impl Face {
    /// 얼굴 겉면의 자리와 밖을 보는 방향.
    fn skin(&self, p: Vec2) -> (Vec3, Vec3) {
        let (at, r) = (Vec3::from(self.skull.0), Vec3::from(self.skull.1) / 2.0);
        let q = (p - at.truncate()) / r.truncate();
        let deep = -(1.0 - q.length_squared()).max(0.04).sqrt();
        let q = q.extend(deep);
        (at + q * r, (q / r).normalize())
    }

    /// 겉면을 따라 눕힌 타원. `lift`는 가운데가 겉면에서 뜬 높이, `thick`은 두께다.
    fn lay(&self, rig: &mut Rig, at: Vec2, (along, across): (Vec2, Vec2), (lift, thick): (f32, f32), color: u32) {
        let (spot, out) = self.skin(at);
        let flat = |v: Vec2| v.extend(-(v.x * out.x + v.y * out.y) / out.z.min(-0.25));
        // 거울에 비춘 눈의 면이 뒤집히지 않게 한다.
        let side = if flat(along).cross(flat(across)).dot(out) < 0.0 { -1.0 } else { 1.0 };
        let model = Mat4::from_cols((flat(along) * side).extend(0.0), flat(across).extend(0.0), (out * thick).extend(0.0), (spot + out * lift).extend(1.0));
        rig.out.push(Instance { model, ..instance(Ball, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, hex(color).extend(1.0), rig.material) });
    }

    /// 굵기가 변하는 붓 자국. 점마다 굵기를 적는다.
    fn stroke(&self, rig: &mut Rig, points: &[(Vec2, f32)], lift: f32, color: u32) {
        for pair in points.windows(2) {
            let [(a, wa), (b, wb)] = [pair[0], pair[1]];
            let (way, wide) = (b - a, (wa + wb) / 2.0);
            self.lay(rig, (a + b) / 2.0, (way + way.normalize_or(Vec2::X) * wide * 0.9, way.perp().normalize_or(Vec2::Y) * wide), (lift, wide.max(0.012)), color);
        }
    }

    fn draw(&self, s: &mut Stage, look: &Look, m: &Mood) {
        look.on(s, self.bone, |rig| {
            rig.material = SPIRIT;
            let frown = look.dials[FROWN];
            for side in [1.0, -1.0] {
                self.eye(rig, side, look, m, frown);
            }
            let nose = Vec2::from(self.nose);
            self.lay(rig, nose - Vec2::Y * 0.012, (Vec2::X * 0.062, Vec2::Y * 0.022), (0.0, 0.03), self.soft);
            self.lay(rig, nose, (Vec2::X * 0.046, Vec2::Y * 0.030), (0.006, 0.05), self.line);
            self.lips(rig, look.dials[GAPE].max(if m.state == State::Sleep { 0.12 + 0.08 * m.wave(0.28, 0.0) } else { 0.0 }));
        });
    }

    fn eye(&self, rig: &mut Rig, side: f32, look: &Look, m: &Mood, frown: f32) {
        let [a, h] = self.size;
        let (sin, cos) = (self.tilt + 9.0 * frown.max(0.0)).to_radians().sin_cos();
        let (u, v) = (Vec2::new(side * cos, sin) * a, Vec2::new(-side * sin, cos) * h);
        let at = Vec2::new(side * self.eye[0], self.eye[1]);
        let spot = |x: f32, y: f32| at + u * x + v * y;
        let bow = |x: f32| (1.0 - x * x).max(0.0).powf(0.62);

        let open = (self.lid + look.dials[LID]).clamp(0.0, 1.25) * (1.0 - m.shut());
        // 움찔할 때는 꼭 감아 눈꼬리가 위로 접힌다.
        let squeeze = if m.state == State::Flinch { m.shut() } else { 0.0 };
        let low = LOW * (1.0 - 1.5 * squeeze);
        let lid = |x: f32| (low + HIGH * open) * bow(x);
        if open > 0.12 {
            let (mid, half) = (LOW + HIGH / 2.0 * open, HIGH / 2.0 * open);
            self.lay(rig, spot(0.0, mid), (u * 1.94, v * half * 2.0), (-0.004, 0.036), self.white);
            // 눈동자는 눈꺼풀에 위가 잘린 것처럼 속눈썹 밑으로 들어간다.
            let wide = 0.47 * a;
            let tall = (half * h * 1.12).min(wide * 1.12);
            let gaze = Vec2::new((-m.look * 0.9 * side + 0.12 * m.wave(0.11, 0.0) * side).clamp(-1.0, 1.0) * 0.34, 0.0);
            let iris = |x: f32, y: f32| spot(gaze.x, mid) + Vec2::Y * (half * h * 1.05 - tall).min(0.0) + Vec2::new(x * wide, y * tall + 0.12 * tall);
            let round = |x: f32, y: f32| (Vec2::X * wide * 2.0 * x, Vec2::Y * tall * 2.0 * y);
            self.lay(rig, iris(0.0, 0.0), round(1.0, 1.0), (0.008, 0.034), self.iris[0]);
            rig.material = if self.glow { GLOW } else { SPIRIT };
            self.lay(rig, iris(0.0, -0.04), round(0.84, 0.86), (0.012, 0.034), self.iris[1]);
            self.lay(rig, iris(0.0, -0.42), round(0.62, 0.44), (0.0165, 0.032), self.iris[2]);
            rig.material = SPIRIT;
            self.lay(rig, iris(0.0, 0.02), round(0.25, 0.62), (0.0215, 0.030), self.line);
            rig.material = GLOW;
            self.lay(rig, iris(0.40, 0.34), round(0.27, 0.27), (0.027, 0.024), 0xffffff);
            rig.material = SPIRIT;
            // 아래 눈꺼풀은 바깥 반쪽만 가늘게 긋는다.
            let line = [0.0, 0.35, 0.68, 0.96].map(|x| (spot(x, LOW * bow(x) - 0.04), h * [0.05, 0.11, 0.11, 0.08][(x * 3.1) as usize]));
            self.stroke(rig, &line, 0.006, self.line);
        }
        // 위 속눈썹. 바깥으로 갈수록 굵다가 눈꼬리에서 가늘게 치켜 올라간다.
        let up = 0.10 + 0.05 * open;
        let lash = [(-1.04, 0.10), (-0.78, 0.22), (-0.42, 0.33), (0.0, 0.42), (0.42, 0.48), (0.76, 0.46), (1.0, 0.34)];
        let mut lash = lash.map(|(x, w)| (spot(x, lid(x) + up * w * 3.0), h * w)).to_vec();
        lash.push((spot(1.34, 0.36 + 0.2 * low), h * 0.05));
        self.stroke(rig, &lash, 0.016, self.line);
        let hair = [(spot(0.72, lid(0.72) + 0.15), h * 0.22), (spot(1.10, lid(0.72) + 0.62), h * 0.05)];
        self.stroke(rig, &hair, 0.016, self.line);
        let crease = [-0.62, -0.2, 0.25, 0.7].map(|x: f32| (spot(x, (0.55 * low + (HIGH * open).max(0.55)) * bow(x) + 0.50), h * 0.075));
        self.stroke(rig, &crease, 0.0, self.soft);

        let [high, long, lean] = self.brow;
        let (sin, cos) = (lean + 24.0 * frown).to_radians().sin_cos();
        let mid = at + Vec2::new(0.0, high + 0.030 * (open - self.lid) - 0.045 * frown.max(0.0));
        let brow = [(-1.0, 0.0, 0.20), (-0.5, 0.17, 0.30), (0.0, 0.26, 0.27), (0.5, 0.20, 0.18), (1.0, -0.06, 0.05)];
        let brow = brow.map(|(x, y, w)| (mid + Vec2::new(side * (x * cos - y * sin), x * sin + y * cos) * long, long * w));
        self.stroke(rig, &brow, 0.006, self.line);
    }

    fn lips(&self, rig: &mut Rig, gape: f32) {
        let ([wide, up], at) = (self.grin, Vec2::from(self.mouth));
        let side = if up < 0.0 { -1.0 } else { 1.0 };
        let lip = |x: f32| at + Vec2::new(side * x * wide, up.abs() * (0.5 * x + 0.5 * x * x) - 0.10 * wide * (1.0 - x * x));
        if gape > 0.05 {
            let half = 0.62 * wide;
            let tall = gape.min(1.3) * wide * 1.1;
            let mid = lip(0.22) - Vec2::Y * tall * 0.44;
            self.lay(rig, mid, (Vec2::X * (half * 2.0 + 0.022), Vec2::Y * (tall + 0.022)), (0.000, 0.026), self.line);
            self.lay(rig, mid, (Vec2::X * half * 2.0, Vec2::Y * tall), (0.004, 0.026), 0x6a2430);
            self.lay(rig, mid - Vec2::Y * tall * 0.24, (Vec2::X * half * 1.35, Vec2::Y * tall * 0.50), (0.010, 0.026), 0xf08a80);
        }
        match self.bite {
            // 혀끝을 살짝 문다.
            Bite::Tongue if gape <= 0.05 => self.lay(rig, lip(0.42) - Vec2::Y * wide * 0.15, (Vec2::X * wide * 0.46, Vec2::Y * wide * 0.42), (0.002, 0.030), 0xf0857c),
            Bite::Tongue => {}
            Bite::Fang => self.stroke(rig, &[(lip(0.52), wide * 0.26), (lip(0.50) - Vec2::Y * wide * 0.34, wide * 0.04)], 0.012, 0xffffff),
        }
        let line = [-1.0, -0.66, -0.33, 0.0, 0.33, 0.66, 1.0].map(|x: f32| (lip(x), wide * (0.13 - 0.05 * x * x)));
        self.stroke(rig, &line, 0.010, self.line);
    }
}

/// `clock`이 `every`초마다 `long`초 동안 0에서 1로 솟았다 돌아온다.
fn now_and_then(m: &Mood, every: f32, long: f32, late: f32) -> f32 {
    let t = (m.clock + late) % every / long;
    if t < 1.0 { (t * PI).sin() } else { 0.0 }
}

// ---- 잎. 이끼 털을 두른 새끼 양이다. 깡충거리며 쫓아와 이마로 들이받는다.

const LAMB_FACE: Face = Face {
    bone: "Head",
    skull: ([0.0, 0.0, -0.33], [0.84, 0.70, 0.60]),
    eye: [0.185, 0.015],
    size: [0.120, 0.090],
    tilt: 4.0,
    lid: 0.72,
    white: 0xfffbf0,
    iris: [0x3a5a1c, 0x6fa83a, 0xc6e66a],
    glow: false,
    line: 0x33241c,
    soft: 0x9c7430,
    brow: [0.135, 0.075, -8.0],
    nose: [0.0, -0.105],
    mouth: [0.0, -0.185],
    grin: [0.070, 0.026],
    bite: Bite::Tongue,
};

const LAMB_SWAYS: &[Sway] = &[
    Sway { bone: "Head", tip: [0.0, 0.3, -0.3], stiff: 320.0, damp: 16.0, most: 5.0 },
    Sway { bone: "EarR", tip: [0.28, -0.05, 0.0], stiff: 130.0, damp: 8.0, most: 26.0 },
    Sway { bone: "EarL", tip: [-0.28, -0.05, 0.0], stiff: 118.0, damp: 8.0, most: 26.0 },
    Sway { bone: "EarTipR", tip: [0.25, -0.05, 0.0], stiff: 80.0, damp: 6.0, most: 32.0 },
    Sway { bone: "EarTipL", tip: [-0.25, -0.05, 0.0], stiff: 74.0, damp: 6.0, most: 32.0 },
    Sway { bone: "Sprout", tip: [0.0, 0.3, 0.0], stiff: 110.0, damp: 5.0, most: 34.0 },
    Sway { bone: "Tail", tip: [0.0, 0.0, 0.2], stiff: 170.0, damp: 7.0, most: 30.0 },
];

const LAMB_NOTICE: &[Track] = &[
    // 네 다리를 뻣뻣이 뻗고 제자리에서 튀어 오른다.
    Shift("Root", &[k(0.06, 0.0, 0.0, 0.0), k(0.22, 0.0, 0.34, 0.0), hit(0.38, 0.0, 0.0, 0.0)]),
    Size("Body", &[k(0.0, 1.0, 1.0, 1.0), k(0.07, 1.08, 0.86, 1.08), k(0.22, 0.95, 1.07, 0.95), hit(0.40, 1.10, 0.86, 1.10), pop(0.5, 1.0, 1.0, 1.0)]),
    Turn("Ear*", &[k(0.0, 0.0, 0.0, 0.0), pop(0.14, 0.0, 0.0, 62.0), k(0.38, 0.0, 0.0, 48.0), k(0.5, 0.0, 0.0, 0.0)]),
    Turn("Head", &[k(0.0, 0.0, 0.0, 0.0), k(0.14, 12.0, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Size("Sprout", &[k(0.0, 1.0, 1.0, 1.0), pop(0.18, 1.35, 1.5, 1.35), k(0.5, 1.0, 1.0, 1.0)]),
    Turn("Leg*", &[k(0.06, 0.0, 0.0, 0.0), k(0.2, 16.0, 0.0, 10.0), k(0.38, 0.0, 0.0, 0.0)]),
    Turn("Hind*", &[k(0.06, 0.0, 0.0, 0.0), k(0.2, -16.0, 0.0, 10.0), k(0.38, 0.0, 0.0, 0.0)]),
    Dial(LID, &[k(0.0, 0.0, 0.0, 0.0), pop(0.12, 0.48, 0.0, 0.0), k(0.4, 0.42, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Dial(FROWN, &[k(0.0, 0.0, 0.0, 0.0), k(0.12, -0.6, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Dial(GAPE, &[k(0.0, 0.0, 0.0, 0.0), k(0.12, 0.6, 0.0, 0.0), k(0.36, 0.5, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
];

const LAMB_ATTACK: &[Track] = &[
    // 뒤로 물러섰다가 이마부터 박는다.
    Shift("Root", &[k(0.0, 0.0, 0.0, 0.0), k(0.14, 0.0, 0.0, 0.16), hit(0.24, 0.0, 0.05, -0.32), k(0.34, 0.0, 0.0, -0.20), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Body", &[k(0.0, 0.0, 0.0, 0.0), k(0.14, 13.0, 0.0, 0.0), hit(0.24, -15.0, 0.0, 0.0), k(0.36, 5.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Head", &[k(0.0, 0.0, 0.0, 0.0), k(0.14, -14.0, 0.0, 0.0), hit(0.24, -30.0, 0.0, 0.0), k(0.38, 14.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Ear*", &[k(0.0, 0.0, 0.0, 0.0), k(0.14, 0.0, -30.0, -10.0), k(0.24, 0.0, -46.0, 10.0), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Hind*", &[k(0.0, 0.0, 0.0, 0.0), k(0.14, -14.0, 0.0, 0.0), hit(0.24, 34.0, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Size("Body", &[k(0.14, 1.0, 1.0, 1.0), hit(0.25, 1.10, 1.02, 0.86), pop(0.45, 1.0, 1.0, 1.0)]),
    Dial(LID, &[k(0.0, 0.0, 0.0, 0.0), k(0.12, -0.28, 0.0, 0.0), k(0.4, -0.2, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Dial(FROWN, &[k(0.0, 0.0, 0.0, 0.0), k(0.12, 1.0, 0.0, 0.0), k(0.4, 0.8, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
];

const LAMB_FLINCH: &[Track] = &[
    // 털이 부풀고 다리가 벌어진다.
    Shift("Root", &[k(0.0, 0.0, 0.0, 0.0), pop(0.12, 0.0, 0.05, 0.18), k(0.4, 0.0, 0.0, 0.0)]),
    Size("Body", &[k(0.0, 1.0, 1.0, 1.0), pop(0.09, 1.14, 1.12, 1.12), k(0.24, 0.95, 0.95, 0.95), k(0.4, 1.0, 1.0, 1.0)]),
    Turn("Head", &[k(0.0, 0.0, 0.0, 0.0), pop(0.1, 10.0, 0.0, 16.0), k(0.4, 0.0, 0.0, 0.0)]),
    Turn("Ear*", &[k(0.0, 0.0, 0.0, 0.0), pop(0.1, 0.0, 30.0, -34.0), k(0.4, 0.0, 0.0, 0.0)]),
    Turn("Leg*", &[k(0.0, 0.0, 0.0, 0.0), pop(0.1, 22.0, 0.0, 18.0), k(0.4, 0.0, 0.0, 0.0)]),
    Turn("Hind*", &[k(0.0, 0.0, 0.0, 0.0), pop(0.1, -10.0, 0.0, 18.0), k(0.4, 0.0, 0.0, 0.0)]),
    Dial(FROWN, &[k(0.0, 0.0, 0.0, 0.0), k(0.08, -0.7, 0.0, 0.0), k(0.4, 0.0, 0.0, 0.0)]),
    Dial(GAPE, &[k(0.0, 0.0, 0.0, 0.0), k(0.08, 0.7, 0.0, 0.0), k(0.3, 0.3, 0.0, 0.0), k(0.4, 0.0, 0.0, 0.0)]),
];

/// 물 묻은 털을 털듯 몸을 턴다.
const LAMB_WAKE: &[Track] = &[
    Turn("Body", &[k(0.1, 0.0, 0.0, 0.0), k(0.18, 0.0, 0.0, 14.0), k(0.26, 0.0, 0.0, -13.0), k(0.34, 0.0, 0.0, 9.0), k(0.42, 0.0, 0.0, -5.0), k(0.5, 0.0, 0.0, 0.0)]),
    Turn("Head", &[k(0.12, 0.0, 0.0, 0.0), k(0.21, 0.0, 0.0, -20.0), k(0.29, 0.0, 0.0, 20.0), k(0.37, 0.0, 0.0, -12.0), k(0.5, 0.0, 0.0, 0.0)]),
    Dial(LID, &[k(0.0, -0.5, 0.0, 0.0), k(0.36, -0.3, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
];

fn lamb(m: &Mood, h: &mut Hands) {
    if m.state == State::Sleep {
        // 다리를 접어 넣고 귀로 볼을 덮는다.
        let breath = 0.03 * m.wave(0.26, 0.0);
        h.size("Body", 0.98 + breath, 0.96 + breath, 0.98 + breath);
        h.shift("Root", 0.0, 0.05, 0.0);
        h.shift("Leg*", 0.0, 0.13, 0.05);
        h.shift("Hind*", 0.0, 0.13, -0.05);
        h.turn("Head", -15.0, 9.0, 12.0);
        h.shift("Head", 0.0, -0.05, 0.08);
        h.turn("Ear*", 0.0, 24.0, -42.0);
        h.turn("EarTip*", 0.0, 34.0, -20.0);
        h.turn("Sprout", 20.0, 0.0, 14.0 + 3.0 * m.wave(0.26, 0.1));
        h.turn("Leaf*", 0.0, 0.0, 34.0);
        return;
    }
    let still = 1.0 - m.run;
    let breath = 0.018 * m.wave(0.5, 0.0) * still;
    h.size("Body", 1.0 + breath, 1.0 + breath * 1.3, 1.0 + breath);
    // 서 있으면 고개를 갸웃하고, 이따금 풀을 씹고, 한쪽 귀를 턴다.
    let chew = now_and_then(m, 5.1, 1.6, 0.0) * still * (1.0 - m.alert);
    h.pose.dials[GAPE] = 0.32 * chew * (0.5 + 0.5 * m.wave(3.1, 0.0));
    h.turn("Head", -7.0 * chew + 1.5 * m.wave(0.5, 0.2) * still, m.look.to_degrees() * 0.35, 5.0 * m.wave(0.13, 0.0) * still);
    let flick = now_and_then(m, 2.9, 0.26, 0.0) * still;
    h.turn("EarR", 0.0, 0.0, 26.0 * flick + 4.0 * m.wave(0.31, 0.0));
    h.turn("EarL", 0.0, 0.0, -20.0 * now_and_then(m, 4.3, 0.24, 1.0) * still - 4.0 * m.wave(0.31, 0.2));
    h.turn("Sprout", 4.0 * m.wave(0.4, 0.1), 0.0, 6.0 * m.wave(0.27, 0.0));
    h.turn("Leaf*", 0.0, 0.0, 6.0 * m.wave(0.4, 0.3));
    h.turn("Tail", 0.0, 24.0 * m.wave(3.2, 0.0) * now_and_then(m, 3.7, 0.9, 0.5) * still, 0.0);

    // 깡충 뛰기. 뒷발로 차고 앞발로 받으며 몸이 시소처럼 까딱인다.
    let (p, w) = (m.cycle(1.35), m.run);
    let (front, front_up) = step(p, 0.34, 1.35);
    let (back, back_up) = step(p + 0.42, 0.34, 1.35);
    h.shift("Leg*", 0.0, 0.15 * front_up * w, front * 0.62 * w);
    h.shift("Hind*", 0.0, 0.15 * back_up * w, back * 0.62 * w);
    h.turn("Leg*", 38.0 * front_up * w, 0.0, 0.0);
    h.turn("Hind*", -38.0 * back_up * w, 0.0, 0.0);
    let hop = (front_up * back_up).sqrt();
    h.shift("Root", 0.0, 0.26 * hop * w, 0.0);
    h.turn("Body", 11.0 * ((p + 0.08) * TAU).sin() * w, 0.0, -4.0 * m.turn.clamp(-3.0, 3.0));
    h.turn("Head", -9.0 * ((p - 0.04) * TAU).sin() * w, 0.0, 0.0);
    h.turn("Ear*", 0.0, 0.0, (30.0 * hop - 12.0) * w);
    h.pose.dials[LID] += 0.10 * m.alert;

    match m.state {
        State::Notice => h.play(LAMB_NOTICE, m.since, 1.0),
        State::Attack => h.play(LAMB_ATTACK, m.since, 1.0),
        State::Flinch => h.play(LAMB_FLINCH, m.since, 1.0),
        State::Wake => h.play(LAMB_WAKE, m.since, 1.0),
        State::Death => h.turn("Ear*", 0.0, 0.0, 60.0),
        _ => {}
    }
}

fn lamb_face(s: &mut Stage, look: &Look, m: &Mood) {
    LAMB_FACE.draw(s, look, m);
    if matches!(m.state, State::Sleep | State::Death) {
        return;
    }
    // 털에서 풀씨가 떠오르고, 뛰면 잎이 흩날린다.
    for i in 0..3 {
        let p = (m.clock * 0.28 + i as f32 / 3.0).fract();
        let a = (i as f32 * 2.1 + (m.clock * 0.28).floor()) * 1.7;
        let at = look.model.transform_point3(Vec3::new(0.55 * a.sin() + 0.08 * m.wave(0.4, p), 0.15 + 0.6 * p, 0.15 + 0.4 * a.cos()));
        fx::sprite(s.out, at, 0.10, (hex(0xf2ffb0), 0.7 * (p * PI).sin()), (1, 0.0, 0.0));
    }
    if m.run > 0.5 {
        for i in 0..4 {
            let p = (m.cycle(1.35) + i as f32 * 0.25).fract();
            let side = random(m.seed + i) - 0.5;
            let at = look.model.transform_point3(Vec3::new(side * 0.8, -0.45 + 0.9 * p * (1.2 - p), 0.45 + 0.75 * p));
            fx::sprite(s.out, at, 0.17, (hex(0x9fd66a), 1.0 - p), (2, (p + side).rem_euclid(1.0), 0.0));
        }
    }
}

// ---- 민물. 연잎을 쓴 도롱뇽이다. 몸을 구불거리며 쫓아와 물을 뿜는다.

const NEWT_FACE: Face = Face {
    bone: "Head",
    skull: ([0.0, 0.02, -0.20], [1.04, 0.74, 0.86]),
    eye: [0.225, 0.045],
    size: [0.135, 0.088],
    tilt: -3.0,
    lid: 0.66,
    white: 0xf6fffa,
    iris: [0x7a4a16, 0xd98a2c, 0xffd874],
    glow: false,
    line: 0x1b2f3a,
    soft: 0x3f98a4,
    brow: [0.130, 0.080, 2.0],
    nose: [0.0, -0.040],
    mouth: [0.0, -0.125],
    grin: [0.115, -0.040],
    bite: Bite::Tongue,
};

const NEWT_SWAYS: &[Sway] = &[
    Sway { bone: "Leaf", tip: [0.0, 0.3, 0.0], stiff: 150.0, damp: 8.0, most: 12.0 },
    Sway { bone: "BrimR", tip: [0.3, 0.05, 0.0], stiff: 90.0, damp: 6.0, most: 24.0 },
    Sway { bone: "BrimL", tip: [-0.3, 0.05, 0.0], stiff: 82.0, damp: 6.0, most: 24.0 },
    Sway { bone: "Bud", tip: [0.0, 0.3, 0.0], stiff: 90.0, damp: 4.5, most: 32.0 },
    Sway { bone: "Tail2", tip: [0.25, 0.0, 0.0], stiff: 90.0, damp: 7.0, most: 24.0 },
    Sway { bone: "Tail3", tip: [0.15, 0.25, -0.2], stiff: 70.0, damp: 6.0, most: 30.0 },
];

const NEWT_NOTICE: &[Track] = &[
    // 벌떡 일어서고, 놀란 연잎이 뒤로 홱 젖혀진다.
    Turn("Body", &[k(0.0, 0.0, 0.0, 0.0), k(0.06, -6.0, 0.0, 0.0), pop(0.2, 24.0, 0.0, 0.0), k(0.36, 18.0, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Turn("Head", &[k(0.06, 0.0, 0.0, 0.0), k(0.2, -16.0, 0.0, 0.0), k(0.36, -12.0, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Turn("Leaf", &[k(0.06, 0.0, 0.0, 0.0), pop(0.2, 22.0, 26.0, 0.0), k(0.42, 0.0, 0.0, 0.0)]),
    Turn("Brim*", &[k(0.06, 0.0, 0.0, 0.0), k(0.18, 0.0, 0.0, 28.0), k(0.36, 0.0, 0.0, -18.0), k(0.5, 0.0, 0.0, 0.0)]),
    Turn("Arm*", &[k(0.06, 0.0, 0.0, 0.0), k(0.2, 42.0, 0.0, 30.0), k(0.36, 30.0, 0.0, 16.0), k(0.5, 0.0, 0.0, 0.0)]),
    Turn("Tail1", &[k(0.0, 0.0, 0.0, 0.0), k(0.2, -14.0, -16.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Dial(LID, &[k(0.0, 0.0, 0.0, 0.0), pop(0.14, 0.60, 0.0, 0.0), k(0.4, 0.5, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Dial(FROWN, &[k(0.0, 0.0, 0.0, 0.0), k(0.14, -0.7, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Dial(GAPE, &[k(0.0, 0.0, 0.0, 0.0), k(0.14, 0.45, 0.0, 0.0), k(0.34, 0.4, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
];

/// 물을 뿜는 동안. `newt_face`가 물줄기를 그린다.
const SPIT: [f32; 2] = [0.20, 0.46];

const NEWT_ATTACK: &[Track] = &[
    // 볼에 물을 머금었다가 고개를 내밀며 뿜는다.
    Size("Head", &[k(0.0, 1.0, 1.0, 1.0), k(0.16, 1.13, 1.05, 0.98), hit(0.22, 0.95, 0.96, 1.08), k(0.44, 0.97, 0.98, 1.05), k(0.6, 1.0, 1.0, 1.0)]),
    Turn("Head", &[k(0.0, 0.0, 0.0, 0.0), k(0.16, 16.0, 0.0, 0.0), hit(0.23, -5.0, 0.0, 0.0), k(0.44, -3.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Shift("Root", &[k(0.0, 0.0, 0.0, 0.0), k(0.16, 0.0, 0.0, 0.08), hit(0.23, 0.0, 0.0, -0.14), k(0.46, 0.0, 0.0, -0.05), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Body", &[k(0.0, 0.0, 0.0, 0.0), k(0.16, 7.0, 0.0, 0.0), hit(0.23, -7.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Brim*", &[k(0.0, 0.0, 0.0, 0.0), k(0.16, 0.0, 0.0, -16.0), k(0.27, 0.0, 0.0, 26.0), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Tail1", &[k(0.0, 0.0, 0.0, 0.0), k(0.16, 0.0, 12.0, 0.0), k(0.27, 0.0, -18.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Dial(LID, &[k(0.0, 0.0, 0.0, 0.0), k(0.12, -0.24, 0.0, 0.0), k(0.44, -0.2, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Dial(FROWN, &[k(0.0, 0.0, 0.0, 0.0), k(0.12, 1.0, 0.0, 0.0), k(0.44, 0.8, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Dial(GAPE, &[k(0.17, 0.0, 0.0, 0.0), k(0.22, 0.75, 0.0, 0.0), k(0.42, 0.6, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
];

const NEWT_FLINCH: &[Track] = &[
    // 납작 엎드려 연잎 밑으로 숨는다.
    Shift("Root", &[k(0.0, 0.0, 0.0, 0.0), pop(0.12, 0.0, 0.0, 0.17), k(0.4, 0.0, 0.0, 0.0)]),
    Size("Body", &[k(0.0, 1.0, 1.0, 1.0), pop(0.1, 1.12, 0.78, 1.08), k(0.26, 1.06, 0.88, 1.04), k(0.4, 1.0, 1.0, 1.0)]),
    Shift("Leaf", &[k(0.0, 0.0, 0.0, 0.0), k(0.1, 0.0, -0.05, -0.05), k(0.26, 0.0, -0.05, -0.05), k(0.4, 0.0, 0.0, 0.0)]),
    Turn("Leaf", &[k(0.0, 0.0, 0.0, 0.0), k(0.1, -14.0, 0.0, 0.0), k(0.26, -12.0, 0.0, 0.0), k(0.4, 0.0, 0.0, 0.0)]),
    Turn("Brim*", &[k(0.0, 0.0, 0.0, 0.0), pop(0.1, 0.0, 0.0, -36.0), k(0.28, 0.0, 0.0, -28.0), k(0.4, 0.0, 0.0, 0.0)]),
    Turn("Arm*", &[k(0.0, 0.0, 0.0, 0.0), pop(0.1, 0.0, 0.0, 30.0), k(0.4, 0.0, 0.0, 0.0)]),
    Dial(FROWN, &[k(0.0, 0.0, 0.0, 0.0), k(0.08, -0.6, 0.0, 0.0), k(0.4, 0.0, 0.0, 0.0)]),
];

/// 연잎을 한 바퀴 돌려 물기를 턴다.
const NEWT_WAKE: &[Track] = &[
    Turn("Leaf", &[k(0.08, 0.0, 0.0, 0.0), k(0.44, 0.0, 360.0, 0.0)]),
    Turn("Brim*", &[k(0.0, 0.0, 0.0, -30.0), k(0.24, 0.0, 0.0, 18.0), k(0.5, 0.0, 0.0, 0.0)]),
    Turn("Body", &[k(0.0, -8.0, 0.0, 0.0), k(0.28, 10.0, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Dial(LID, &[k(0.0, -0.4, 0.0, 0.0), k(0.4, -0.1, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Dial(GAPE, &[k(0.0, 0.0, 0.0, 0.0), k(0.2, 0.9, 0.0, 0.0), k(0.4, 0.0, 0.0, 0.0)]),
];

fn newt(m: &Mood, h: &mut Hands) {
    if m.state == State::Sleep {
        // 꼬리를 감고 연잎을 이불처럼 덮는다.
        let breath = 0.03 * m.wave(0.24, 0.0);
        h.size("Body", 1.0 + breath, 0.88 + breath, 0.98);
        h.shift("Root", 0.0, 0.03, 0.0);
        h.turn("Head", -15.0, -10.0, -9.0);
        h.shift("Head", 0.0, -0.07, 0.07);
        h.turn("Leaf", -20.0, 0.0, 9.0);
        h.shift("Leaf", 0.0, -0.07, 0.0);
        h.turn("Brim*", 0.0, 0.0, -30.0 + 5.0 * m.wave(0.24, 0.1));
        h.turn("Bud", -10.0, 0.0, 24.0);
        h.turn("Arm*", 0.0, 0.0, -12.0);
        h.shift("Arm*", -0.07, 0.15, 0.06);
        h.shift("Leg*", -0.08, 0.13, -0.02);
        h.turn("Tail1", 0.0, 10.0, 0.0);
        h.turn("Tail2", 0.0, 14.0, 0.0);
        return;
    }
    let still = 1.0 - m.run;
    let breath = 0.02 * m.wave(0.42, 0.0) * still;
    h.size("Body", 1.0 + breath, 1.0 + breath, 1.0 + breath * 0.6);
    h.turn("Head", 2.0 * m.wave(0.42, 0.2) * still, m.look.to_degrees() * 0.32, 3.0 * m.wave(0.15, 0.0) * still);
    // 연잎은 물에 뜬 듯 기울고, 꼬리 끝은 느긋하게 말렸다 풀린다.
    h.turn("Leaf", 3.0 * m.wave(0.27, 0.0), 0.0, 4.0 * m.wave(0.19, 0.0));
    h.turn("Brim*", 0.0, 0.0, 5.0 * m.wave(0.42, 0.3));
    h.turn("Tail1", 0.0, 6.0 * m.wave(0.23, 0.0) * still, 0.0);
    h.turn("Tail2", 0.0, 10.0 * m.wave(0.23, 0.15) * still, 0.0);
    h.turn("Tail3", 0.0, 0.0, 16.0 * m.wave(0.23, 0.3) * still);
    // 이따금 크게 하품한다.
    h.pose.dials[GAPE] = 0.8 * now_and_then(m, 7.3, 1.1, 0.0) * still * (1.0 - m.alert);
    h.pose.dials[LID] = -0.3 * now_and_then(m, 7.3, 1.1, 0.0) * still * (1.0 - m.alert) + 0.12 * m.alert;

    // 네 발을 엇갈려 디디며 몸을 좌우로 구불거린다. 꼬리는 물결을 뒤로 넘긴다.
    const L: f32 = 1.15;
    let (p, w) = (m.cycle(L), m.run);
    let bend = |late: f32| ((p - late) * TAU).sin() * w;
    for (bone, late) in [("ArmR", 0.0), ("ArmL", 0.5), ("LegR", 0.55), ("LegL", 0.05)] {
        let (z, up) = step(p + late, 0.5, L);
        h.shift(bone, 0.0, 0.10 * up * w, z * 0.55 * w);
        h.turn(bone, 20.0 * up * w, 0.0, 0.0);
    }
    h.shift("Root", 0.05 * bend(0.1), 0.035 * (p * 2.0 * TAU).sin().abs() * w, 0.0);
    h.turn("Body", -3.0 * w, 15.0 * bend(0.0), 5.0 * bend(0.1) - 3.0 * m.turn.clamp(-3.0, 3.0));
    h.turn("Head", 0.0, -13.0 * bend(0.04), -4.0 * bend(0.1));
    h.turn("Tail1", 0.0, -22.0 * bend(0.18) - 14.0 * w, 0.0);
    h.turn("Tail2", 0.0, -26.0 * bend(0.34) - 16.0 * w, 0.0);
    h.turn("Tail3", 0.0, -22.0 * bend(0.5), 0.0);
    h.turn("Leaf", 6.0 * w, 0.0, 0.0);

    match m.state {
        State::Notice => h.play(NEWT_NOTICE, m.since, 1.0),
        State::Attack => h.play(NEWT_ATTACK, m.since, 1.0),
        State::Flinch => h.play(NEWT_FLINCH, m.since, 1.0),
        State::Wake => h.play(NEWT_WAKE, m.since, 1.0),
        State::Death => h.turn("Brim*", 0.0, 0.0, 40.0),
        _ => {}
    }
}

fn newt_face(s: &mut Stage, look: &Look, m: &Mood) {
    NEWT_FACE.draw(s, look, m);
    let water = Coat { glow: 0.35, rim: 0.7, clear: 0.7, gloss: 1.0, flow: 0.0, kind: Flow::Water };
    let mut drop = |at: Vec3, size: Vec3, turn: Quat| bit(s.out, Ball, at, turn, size, 0x7fd0dc, water);
    match m.state {
        State::Sleep => {}
        State::Death => {
            for i in 0..8 {
                let (a, b) = (random(m.seed + i), random(m.seed + i + 40));
                let way = Quat::from_rotation_y((i as f32 + a) * TAU / 8.0) * Vec3::X;
                let p = m.since * 5.0;
                drop(look.model.w_axis.truncate() + way * (0.4 + 0.5 * p) + Vec3::Y * (b * p - 0.3), Vec3::splat(0.08 + 0.10 * a), Quat::IDENTITY);
            }
        }
        _ => {
            // 연잎에 고인 물방울이 기운 쪽으로 굴러다닌다.
            let roll = Vec3::new(0.10 * m.wave(0.19, 0.12) + 0.03 * m.turn.clamp(-3.0, 3.0), 0.0, 0.07 * m.wave(0.27, 0.12) + 0.05 * m.run);
            let high = 0.485 + 1.3 * roll.length_squared();
            drop(look.spot("Leaf", Vec3::new(0.06 + roll.x, high, -0.12 + roll.z)), Vec3::new(0.15, 0.095, 0.15), Quat::IDENTITY);
            drop(look.spot("Leaf", Vec3::new(0.22 + roll.x * 0.7, high + 0.035, -0.16 + roll.z * 0.6)), Vec3::new(0.075, 0.05, 0.075), Quat::IDENTITY);
            let mouth = look.spot("Head", Vec3::new(0.02, -0.15, -0.60));
            if m.state == State::Attack && (SPIT[0]..SPIT[1]).contains(&m.since) {
                // 물줄기. 포물선을 그리며 나아간다.
                let age = (m.since - SPIT[0]) / (SPIT[1] - SPIT[0]);
                let turn = look.model.to_scale_rotation_translation().1;
                for i in 0..14 {
                    let q = i as f32 / 13.0;
                    let far = q * (age * 2.4).min(1.0);
                    let at = mouth + turn * Vec3::new(0.025 * (q * 11.0 - m.since * 40.0).sin(), 0.06 * far - 0.42 * far * far, -0.85 * far);
                    let size = (0.05 + 0.07 * q) * (1.0 - age * age) + 0.015;
                    drop(at, Vec3::new(size, size, size * 1.9), turn);
                }
            }
            if m.run > 0.5 {
                // 발을 디딜 때마다 튀는 물
                for i in 0..6u32 {
                    let p = (m.cycle(1.15) * 2.0 + i as f32 / 6.0).fract();
                    let side = if i.is_multiple_of(2) { 1.0 } else { -1.0 };
                    let local = Vec3::new(side * (0.42 + 0.28 * p), -0.55 + 1.1 * p * (1.0 - p), 0.1 + 0.4 * p);
                    drop(look.model.transform_point3(local), Vec3::splat(0.07 * (1.0 - p * 0.7)), Quat::IDENTITY);
                }
            }
        }
    }
}

// ---- 번개. 번개 가시를 세운 호저다. 잰걸음으로 순찰하고, 가시를 앞으로 눕혀 전기를 쏜다.

const QUILL_FACE: Face = Face {
    bone: "Head",
    skull: ([0.0, -0.12, -0.34], [0.80, 0.62, 0.62]),
    eye: [0.190, -0.075],
    size: [0.125, 0.082],
    tilt: 17.0,
    lid: 0.56,
    white: 0xf4ffd2,
    iris: [0x4a5a00, 0xd6e21c, 0xfffb9a],
    glow: true,
    line: 0x0b1c1a,
    soft: 0x6fae7c,
    brow: [0.095, 0.085, 20.0],
    nose: [0.0, -0.185],
    mouth: [0.0, -0.260],
    grin: [0.085, 0.040],
    bite: Bite::Fang,
};

/// 전기가 오른 정도(0~1). 번개 줄기의 수와 밝기를 정한다.
const CHARGE: usize = 3;

const QUILL_SWAYS: &[Sway] = &[
    Sway { bone: "Head", tip: [0.0, 0.0, -0.4], stiff: 420.0, damp: 22.0, most: 4.0 },
    Sway { bone: "Fore", tip: [0.0, 0.6, 0.0], stiff: 420.0, damp: 12.0, most: 9.0 },
    Sway { bone: "Mid", tip: [0.0, 0.6, 0.1], stiff: 360.0, damp: 11.0, most: 11.0 },
    Sway { bone: "Rear", tip: [0.0, 0.4, 0.4], stiff: 300.0, damp: 10.0, most: 13.0 },
    Sway { bone: "SideR", tip: [0.4, 0.4, 0.0], stiff: 360.0, damp: 11.0, most: 11.0 },
    Sway { bone: "SideL", tip: [-0.4, 0.4, 0.0], stiff: 340.0, damp: 11.0, most: 11.0 },
];

const QUILL_NOTICE: &[Track] = &[
    // 몸을 낮추고 얼어붙은 채 가시만 앞에서 뒤로 차례차례 곤두선다.
    Size("Body", &[k(0.0, 1.0, 1.0, 1.0), hit(0.06, 1.06, 0.84, 1.06), k(0.38, 1.05, 0.88, 1.05), k(0.5, 1.0, 1.0, 1.0)]),
    Turn("Head", &[k(0.0, 0.0, 0.0, 0.0), hit(0.06, 8.0, 0.0, 0.0), k(0.4, 8.0, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Turn("Fore", &[k(0.0, 20.0, 0.0, 0.0), pop(0.12, -16.0, 0.0, 0.0), k(0.4, -10.0, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Turn("Mid", &[k(0.08, 20.0, 0.0, 0.0), pop(0.20, -14.0, 0.0, 0.0), k(0.4, -10.0, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Turn("Rear", &[k(0.16, 16.0, 0.0, 0.0), pop(0.28, -20.0, 0.0, 0.0), k(0.4, -14.0, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Turn("Side*", &[k(0.08, 0.0, 0.0, -20.0), pop(0.20, 0.0, 0.0, 16.0), k(0.4, 0.0, 0.0, 10.0), k(0.5, 0.0, 0.0, 0.0)]),
    Turn("Ear*", &[k(0.0, 0.0, 0.0, 0.0), hit(0.06, 0.0, 0.0, 22.0), k(0.5, 0.0, 0.0, 0.0)]),
    Dial(LID, &[k(0.0, 0.0, 0.0, 0.0), hit(0.06, 0.56, 0.0, 0.0), k(0.36, 0.5, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Dial(CHARGE, &[k(0.0, 0.2, 0.0, 0.0), k(0.28, 0.9, 0.0, 0.0), k(0.5, 0.35, 0.0, 0.0)]),
];

/// 전기를 터뜨리는 때. `quill_face`가 번개를 그린다.
const ZAP: [f32; 2] = [0.18, 0.44];

const QUILL_ATTACK: &[Track] = &[
    // 턱을 묻고 등을 활처럼 굽혀 가시 끝을 앞으로 겨눈다.
    Turn("Body", &[k(0.0, 0.0, 0.0, 0.0), k(0.12, 8.0, 0.0, 0.0), hit(0.19, -20.0, 0.0, 0.0), k(0.42, -16.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Head", &[k(0.0, 0.0, 0.0, 0.0), k(0.12, -4.0, 0.0, 0.0), hit(0.19, 10.0, 0.0, 0.0), k(0.42, 8.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Shift("Root", &[k(0.0, 0.0, 0.0, 0.0), k(0.12, 0.0, 0.0, 0.09), hit(0.19, 0.0, 0.05, -0.16), k(0.24, 0.0, 0.0, -0.15), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Fore", &[k(0.0, 0.0, 0.0, 0.0), k(0.12, 24.0, 0.0, 0.0), hit(0.19, -28.0, 0.0, 0.0), k(0.42, -22.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Mid", &[k(0.0, 0.0, 0.0, 0.0), k(0.12, 22.0, 0.0, 0.0), hit(0.20, -32.0, 0.0, 0.0), k(0.42, -26.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Rear", &[k(0.0, 0.0, 0.0, 0.0), k(0.12, 14.0, 0.0, 0.0), hit(0.21, -38.0, 0.0, 0.0), k(0.42, -30.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Side*", &[k(0.0, 0.0, 0.0, 0.0), hit(0.20, 0.0, 26.0, 0.0), k(0.42, 0.0, 20.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Dial(LID, &[k(0.0, 0.0, 0.0, 0.0), k(0.1, -0.20, 0.0, 0.0), k(0.44, -0.16, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Dial(FROWN, &[k(0.0, 0.3, 0.0, 0.0), k(0.1, 1.0, 0.0, 0.0), k(0.44, 0.9, 0.0, 0.0), k(0.6, 0.3, 0.0, 0.0)]),
    Dial(GAPE, &[k(0.12, 0.0, 0.0, 0.0), k(0.19, 0.7, 0.0, 0.0), k(0.42, 0.5, 0.0, 0.0), k(0.55, 0.0, 0.0, 0.0)]),
    Dial(CHARGE, &[k(0.0, 0.3, 0.0, 0.0), k(0.18, 1.0, 0.0, 0.0), k(0.42, 1.0, 0.0, 0.0), k(0.6, 0.35, 0.0, 0.0)]),
];

const QUILL_FLINCH: &[Track] = &[
    // 옆으로 튕기며 가시가 누웠다가 부르르 떤다.
    Shift("Root", &[k(0.0, 0.0, 0.0, 0.0), pop(0.1, 0.05, 0.08, 0.16), k(0.4, 0.0, 0.0, 0.0)]),
    Turn("Body", &[k(0.0, 0.0, 0.0, 0.0), pop(0.09, 6.0, 0.0, -20.0), k(0.22, 0.0, 0.0, 9.0), k(0.4, 0.0, 0.0, 0.0)]),
    Turn("Fore", &[k(0.0, 0.0, 0.0, 0.0), k(0.07, 30.0, 0.0, 0.0), k(0.16, -8.0, 0.0, 6.0), k(0.24, 6.0, 0.0, -6.0), k(0.4, 0.0, 0.0, 0.0)]),
    Turn("Mid", &[k(0.0, 0.0, 0.0, 0.0), k(0.08, 32.0, 0.0, 0.0), k(0.18, -10.0, 0.0, -6.0), k(0.26, 6.0, 0.0, 6.0), k(0.4, 0.0, 0.0, 0.0)]),
    Turn("Side*", &[k(0.0, 0.0, 0.0, 0.0), k(0.08, 0.0, 0.0, -32.0), k(0.18, 0.0, 0.0, 10.0), k(0.4, 0.0, 0.0, 0.0)]),
    Turn("Leg*", &[k(0.0, 0.0, 0.0, 0.0), pop(0.09, 26.0, 0.0, 16.0), k(0.4, 0.0, 0.0, 0.0)]),
    Dial(FROWN, &[k(0.0, 0.3, 0.0, 0.0), k(0.08, 0.7, 0.0, 0.0), k(0.4, 0.3, 0.0, 0.0)]),
    Dial(GAPE, &[k(0.0, 0.0, 0.0, 0.0), k(0.08, 0.5, 0.0, 0.0), k(0.3, 0.2, 0.0, 0.0), k(0.4, 0.0, 0.0, 0.0)]),
    Dial(CHARGE, &[k(0.0, 0.6, 0.0, 0.0), k(0.4, 0.2, 0.0, 0.0)]),
];

/// 재채기하듯 고개를 젖혔다가 찌릿 하고 가시를 편다.
const QUILL_WAKE: &[Track] = &[
    Turn("Head", &[k(0.0, -14.0, 0.0, 0.0), k(0.24, 20.0, 0.0, 0.0), hit(0.32, -16.0, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Turn("Fore", &[k(0.0, 50.0, 0.0, 0.0), k(0.26, 44.0, 0.0, 0.0), pop(0.36, 0.0, 0.0, 0.0)]),
    Turn("Mid", &[k(0.0, 46.0, 0.0, 0.0), k(0.28, 40.0, 0.0, 0.0), pop(0.38, 0.0, 0.0, 0.0)]),
    Turn("Side*", &[k(0.0, 0.0, 0.0, -40.0), k(0.28, 0.0, 0.0, -34.0), pop(0.38, 0.0, 0.0, 0.0)]),
    Dial(LID, &[k(0.0, -0.4, 0.0, 0.0), k(0.28, -0.4, 0.0, 0.0), pop(0.36, 0.2, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Dial(CHARGE, &[k(0.28, 0.0, 0.0, 0.0), k(0.34, 1.0, 0.0, 0.0), k(0.5, 0.3, 0.0, 0.0)]),
];

fn quill(m: &Mood, h: &mut Hands) {
    if m.state == State::Sleep {
        // 가시를 눕히고 둥글게 만다.
        let breath = 0.025 * m.wave(0.34, 0.0);
        h.size("Body", 0.95 + breath, 0.95 + breath, 0.93 + breath);
        h.shift("Root", 0.0, 0.05, 0.0);
        h.turn("Head", -20.0, 0.0, -5.0);
        h.shift("Head", 0.0, -0.03, 0.10);
        h.turn("Fore", 60.0 - breath * 90.0, 0.0, 0.0);
        h.turn("Mid", 48.0 - breath * 90.0, 0.0, 0.0);
        h.turn("Rear", 16.0, 0.0, 0.0);
        h.turn("Side*", 26.0, 0.0, -44.0);
        for bone in ["Fore", "Mid", "Rear", "Side*"] {
            h.size(bone, 0.82, 0.82, 0.82);
        }
        h.shift("Leg*", -0.04, 0.10, 0.08);
        h.shift("Hind*", -0.04, 0.10, -0.06);
        return;
    }
    let still = 1.0 - m.run;
    h.size("Body", 1.0, 1.0 + 0.014 * m.wave(1.3, 0.0) * still, 1.0);
    // 고개를 홱 돌려 멈추고 코를 킁킁거린다. 가시는 이따금 한꺼번에 떨린다.
    let peek = ((m.clock * 0.9).floor() * 2.4).sin() * 16.0 * (1.0 - m.alert);
    let last = (((m.clock * 0.9).floor() - 1.0) * 2.4).sin() * 16.0 * (1.0 - m.alert);
    let snap = ((m.clock * 0.9).fract() * 9.0).min(1.0);
    let sniff = now_and_then(m, 2.2, 0.7, 0.0) * m.wave(6.0, 0.0);
    h.turn("Head", 2.5 * sniff, (last + (peek - last) * snap) * still + m.look.to_degrees() * 0.35, 0.0);
    let rattle = now_and_then(m, 2.7, 0.5, 0.4) * (0.35 + 0.65 * still);
    h.turn("Fore", 3.0 * rattle * m.wave(13.0, 0.0), 0.0, 4.0 * rattle * m.wave(11.0, 0.0));
    h.turn("Mid", 3.0 * rattle * m.wave(12.0, 0.3), 0.0, 4.0 * rattle * m.wave(13.0, 0.5));
    h.turn("Rear", 5.0 * rattle * m.wave(12.0, 0.6), 0.0, 0.0);
    h.turn("Side*", 0.0, 0.0, 5.0 * rattle * m.wave(12.0, 0.2));
    h.turn("Ear*", 0.0, 0.0, 14.0 * now_and_then(m, 1.9, 0.16, 0.0));
    h.pose.dials[FROWN] = 0.30;
    h.pose.dials[CHARGE] = 0.25 + 0.5 * rattle + 0.2 * m.run;

    // 잰걸음. 대각선 발을 함께 딛고, 가시는 발걸음마다 뒤로 쏠린다.
    const L: f32 = 0.62;
    let (p, w) = (m.cycle(L), m.run);
    for (bone, late) in [("LegR", 0.0), ("LegL", 0.5), ("HindR", 0.5), ("HindL", 0.0)] {
        let (z, up) = step(p + late, 0.55, L);
        h.shift(bone, 0.0, 0.09 * up * w, z * w);
        h.turn(bone, 14.0 * up * w, 0.0, 0.0);
    }
    let jolt = (p * 2.0 * TAU).cos();
    h.shift("Root", 0.0, 0.018 * (1.0 + jolt) * w, 0.0);
    h.turn("Body", -5.0 * w, 0.0, 3.0 * (p * TAU).sin() * w - 3.0 * m.turn.clamp(-3.0, 3.0));
    h.turn("Head", 5.0 * w, 0.0, 0.0);
    for (bone, lean) in [("Fore", 13.0), ("Mid", 10.0), ("Rear", 6.0)] {
        h.turn(bone, (lean + 3.0 * jolt) * w, 0.0, 0.0);
    }

    match m.state {
        State::Notice => h.play(QUILL_NOTICE, m.since, 1.0),
        State::Attack => h.play(QUILL_ATTACK, m.since, 1.0),
        State::Flinch => h.play(QUILL_FLINCH, m.since, 1.0),
        State::Wake => h.play(QUILL_WAKE, m.since, 1.0),
        State::Death => h.turn("Side*", 0.0, 0.0, -30.0),
        _ => {}
    }
}

/// 두 점을 잇는 꺾인 번개. `beat`가 바뀔 때마다 모양이 바뀐다.
fn spark(out: &mut Vec<Instance>, a: Vec3, b: Vec3, wide: f32, beat: u32) {
    const N: u32 = 5;
    let jag = a.distance(b) * 0.16;
    let point = |i: u32| {
        let r = |n: u32| random(beat.wrapping_mul(31).wrapping_add(i * 3 + n)) - 0.5;
        a.lerp(b, i as f32 / N as f32) + if i.is_multiple_of(N) { Vec3::ZERO } else { Vec3::new(r(0), r(1), r(2)) * 2.0 * jag }
    };
    for i in 0..N {
        let (p, q) = (point(i), point(i + 1));
        let turn = Quat::from_rotation_arc(Vec3::Y, (q - p).normalize_or(Vec3::Y));
        out.push(instance(Cylinder, (p + q) / 2.0, turn, Vec3::new(wide, p.distance(q) * 1.08, wide), hex(0xfbffa8).extend(1.0), GLOW));
    }
}

/// 가시 끝. 뼈와 기본 자세의 자리다.
const TIPS: [(&str, [f32; 3]); 7] = [
    ("Fore", [0.03, 0.80, -0.20]),
    ("SideL", [-0.75, 0.51, 0.05]),
    ("Mid", [0.18, 0.86, 0.24]),
    ("SideR", [0.75, 0.51, 0.05]),
    ("Fore", [-0.38, 0.65, -0.16]),
    ("Rear", [0.0, 0.52, 0.76]),
    ("Fore", [0.36, 0.64, -0.18]),
];

fn quill_face(s: &mut Stage, look: &Look, m: &Mood) {
    QUILL_FACE.draw(s, look, m);
    look.on(s, QUILL_FACE.bone, |rig| {
        // 이마의 번개 무늬
        rig.material = GLOW;
        let mark = [(0.030, 0.165, 0.012), (-0.022, 0.085, 0.030), (0.022, 0.080, 0.026), (-0.012, 0.0, 0.006)].map(|(x, y, w)| (Vec2::new(x, y), w));
        QUILL_FACE.stroke(rig, &mark, 0.004, 0xffe95a);
    });
    if matches!(m.state, State::Sleep | State::Death) {
        return;
    }
    let charge = look.dials[CHARGE].clamp(0.0, 1.0);
    let beat = (m.clock * 14.0) as u32;
    let tip = |i: u32| {
        let (bone, at) = TIPS[i as usize % TIPS.len()];
        look.spot(bone, at.into())
    };
    for i in 0..3 {
        // 번쩍이는 때가 저마다 다르다.
        let n = beat / 2 + i * 5;
        if random(m.seed + n * 7 + i) < charge {
            spark(s.out, tip(n), tip(n + 1), 0.018 + 0.012 * charge, beat + i * 97);
        }
        fx::sprite(s.out, tip(n), 0.26 + 0.2 * charge, (hex(0xeaff70), 0.35 + 0.5 * charge), (1, 0.0, 0.0));
    }
    if m.state == State::Attack && (ZAP[0]..ZAP[1]).contains(&m.since) {
        for i in 0..4u32 {
            let end = look.model.transform_point3(Vec3::new((i as f32 - 1.5) * 0.36, -0.35 + 0.22 * random(beat + i), -1.15));
            spark(s.out, tip([4, 0, 6, 2][i as usize]), end, 0.034, beat + i * 53);
            fx::sprite(s.out, end, 0.34, (hex(0xeaff70), 0.8), (1, 0.0, 0.0));
        }
    }
}

// ---- 기운. 등에 칼날이 선 쏠배감펭이다. 공중을 헤엄치고, 몸을 돌려 칼날로 벤다.

const FISH_FACE: Face = Face {
    bone: "Body",
    skull: ([0.0, -0.06, -0.10], [0.98, 0.86, 0.96]),
    eye: [0.212, -0.015],
    size: [0.140, 0.088],
    tilt: 11.0,
    lid: 0.44,
    white: 0xffffff,
    iris: [0x3a2a78, 0x7a6ae0, 0xd2c8ff],
    glow: true,
    line: 0x14264a,
    soft: 0x7a86d0,
    brow: [0.120, 0.095, 12.0],
    nose: [0.0, -0.130],
    mouth: [0.0, -0.225],
    grin: [0.080, -0.034],
    bite: Bite::Fang,
};

const FISH_SWAYS: &[Sway] = &[
    Sway { bone: "Fore", tip: [0.0, 0.5, 0.0], stiff: 170.0, damp: 9.0, most: 12.0 },
    Sway { bone: "Mid", tip: [0.0, 0.6, 0.0], stiff: 130.0, damp: 8.0, most: 14.0 },
    Sway { bone: "Rear", tip: [0.0, 0.5, 0.2], stiff: 100.0, damp: 7.0, most: 18.0 },
    Sway { bone: "FinR", tip: [0.4, 0.0, 0.0], stiff: 90.0, damp: 7.0, most: 20.0 },
    Sway { bone: "FinL", tip: [-0.4, 0.0, 0.0], stiff: 84.0, damp: 7.0, most: 20.0 },
    Sway { bone: "FinTipR", tip: [0.3, 0.0, 0.0], stiff: 60.0, damp: 6.0, most: 26.0 },
    Sway { bone: "FinTipL", tip: [-0.3, 0.0, 0.0], stiff: 56.0, damp: 6.0, most: 26.0 },
    Sway { bone: "Tail1", tip: [0.0, 0.0, 0.25], stiff: 80.0, damp: 6.0, most: 24.0 },
    Sway { bone: "Tail2", tip: [0.0, 0.0, 0.3], stiff: 60.0, damp: 5.0, most: 30.0 },
];

const FISH_NOTICE: &[Track] = &[
    // 숨을 들이켜 몸을 부풀리고 칼날을 부채처럼 펼친다.
    Size("Body", &[k(0.0, 1.0, 1.0, 1.0), k(0.07, 0.92, 0.92, 0.94), pop(0.2, 1.15, 1.14, 1.12), k(0.36, 1.12, 1.11, 1.10), k(0.5, 1.0, 1.0, 1.0)]),
    Turn("Fore", &[k(0.07, 0.0, 0.0, 0.0), pop(0.2, -24.0, 0.0, 0.0), k(0.38, -20.0, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Turn("Rear", &[k(0.07, 0.0, 0.0, 0.0), pop(0.2, 22.0, 0.0, 0.0), k(0.38, 18.0, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Turn("Fin*", &[k(0.0, 0.0, 0.0, 0.0), k(0.07, 0.0, -40.0, 0.0), pop(0.2, 0.0, 14.0, 26.0), k(0.38, 0.0, 10.0, 20.0), k(0.5, 0.0, 0.0, 0.0)]),
    Shift("Root", &[k(0.0, 0.0, 0.0, 0.0), k(0.2, 0.0, 0.08, 0.08), k(0.5, 0.0, 0.0, 0.0)]),
    Dial(LID, &[k(0.0, 0.0, 0.0, 0.0), k(0.07, -0.2, 0.0, 0.0), pop(0.2, 0.52, 0.0, 0.0), k(0.38, 0.4, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Dial(GAPE, &[k(0.0, 0.0, 0.0, 0.0), k(0.1, 0.6, 0.0, 0.0), k(0.2, 0.0, 0.0, 0.0)]),
];

/// 몸을 돌려 베는 동안. `fish_face`가 칼날 끝의 빛을 끈다.
const SLASH: [f32; 2] = [0.14, 0.44];

const FISH_ATTACK: &[Track] = &[
    Turn("Body", &[k(0.0, 0.0, 0.0, 0.0), k(0.13, 8.0, 0.0, 26.0), k(0.44, -6.0, 0.0, -360.0), k(0.6, 0.0, 0.0, -360.0)]),
    Shift("Root", &[k(0.0, 0.0, 0.0, 0.0), k(0.13, 0.0, 0.06, 0.14), hit(0.28, 0.0, 0.10, -0.26), k(0.44, 0.0, 0.06, -0.16), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Fin*", &[k(0.0, 0.0, 0.0, 0.0), k(0.13, 0.0, 10.0, 24.0), k(0.24, 0.0, -48.0, 0.0), k(0.42, 0.0, -40.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Rear", &[k(0.13, 0.0, 0.0, 0.0), k(0.26, -20.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Dial(LID, &[k(0.0, 0.0, 0.0, 0.0), k(0.1, -0.12, 0.0, 0.0), k(0.44, -0.10, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Dial(FROWN, &[k(0.0, 0.15, 0.0, 0.0), k(0.1, 1.0, 0.0, 0.0), k(0.44, 0.9, 0.0, 0.0), k(0.6, 0.15, 0.0, 0.0)]),
    Dial(GAPE, &[k(0.1, 0.0, 0.0, 0.0), k(0.18, 0.55, 0.0, 0.0), k(0.4, 0.5, 0.0, 0.0), k(0.55, 0.0, 0.0, 0.0)]),
];

const FISH_FLINCH: &[Track] = &[
    // 바람 빠지듯 쪼그라들며 뱅그르르 밀려나고 지느러미로 얼굴을 가린다.
    Shift("Root", &[k(0.0, 0.0, 0.0, 0.0), pop(0.14, 0.0, 0.06, 0.24), k(0.4, 0.0, 0.0, 0.0)]),
    Size("Body", &[k(0.0, 1.0, 1.0, 1.0), k(0.08, 0.84, 0.88, 0.86), k(0.22, 1.06, 1.04, 1.05), k(0.4, 1.0, 1.0, 1.0)]),
    Turn("Body", &[k(0.0, 0.0, 0.0, 0.0), pop(0.12, 12.0, 24.0, 10.0), k(0.4, 0.0, 0.0, 0.0)]),
    Turn("Fin*", &[k(0.0, 0.0, 0.0, 0.0), pop(0.1, 0.0, 50.0, 0.0), k(0.26, 0.0, 40.0, 0.0), k(0.4, 0.0, 0.0, 0.0)]),
    Turn("Fore", &[k(0.0, 0.0, 0.0, 0.0), k(0.1, 34.0, 0.0, 0.0), k(0.4, 0.0, 0.0, 0.0)]),
    Turn("Mid", &[k(0.0, 0.0, 0.0, 0.0), k(0.1, 26.0, 0.0, 0.0), k(0.4, 0.0, 0.0, 0.0)]),
    Dial(FROWN, &[k(0.0, 0.15, 0.0, 0.0), k(0.08, 0.6, 0.0, 0.0), k(0.4, 0.15, 0.0, 0.0)]),
];

/// 접었던 칼날을 앞에서부터 하나씩 뽑으며 떠오른다.
const FISH_WAKE: &[Track] = &[
    Shift("Root", &[k(0.0, 0.0, -0.05, 0.0), pop(0.36, 0.0, 0.10, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Turn("Fore", &[k(0.0, 60.0, 0.0, 0.0), k(0.1, 60.0, 0.0, 0.0), pop(0.24, 0.0, 0.0, 0.0)]),
    Turn("Mid", &[k(0.0, 50.0, 0.0, 0.0), k(0.18, 50.0, 0.0, 0.0), pop(0.32, 0.0, 0.0, 0.0)]),
    Turn("Rear", &[k(0.0, 36.0, 0.0, 0.0), k(0.26, 36.0, 0.0, 0.0), pop(0.40, 0.0, 0.0, 0.0)]),
    Turn("Fin*", &[k(0.0, 0.0, -60.0, 0.0), k(0.2, 0.0, -60.0, 0.0), pop(0.42, 0.0, 0.0, 0.0)]),
    Dial(LID, &[k(0.0, -0.4, 0.0, 0.0), k(0.4, 0.0, 0.0, 0.0)]),
];

fn fish(m: &Mood, h: &mut Hands) {
    if m.state == State::Sleep {
        // 칼날을 뒤로 눕히고 지느러미로 몸을 감싼 채 가라앉았다 떠오른다.
        let breath = 0.03 * m.wave(0.21, 0.0);
        h.size("Body", 0.94 + breath, 0.94 + breath, 0.94 + breath);
        h.shift("Root", 0.0, 0.04 + breath, -0.04);
        h.turn("Body", -10.0, 0.0, 8.0 + 3.0 * m.wave(0.21, 0.2));
        h.turn("Fore", 60.0, 0.0, 0.0);
        h.turn("Mid", 54.0, 0.0, 0.0);
        h.turn("Rear", 26.0, 0.0, 0.0);
        for bone in ["Fore", "Mid", "Rear"] {
            h.size(bone, 0.84, 0.84, 0.84);
        }
        h.turn("Fin*", 0.0, -66.0, -16.0);
        h.turn("Tail1", 0.0, 34.0, 0.0);
        h.turn("Tail2", 0.0, 44.0, 0.0);
        return;
    }
    let still = 1.0 - m.run;
    // 떠서 오르내린다. 지느러미 살과 칼날에는 앞에서 뒤로 물결이 지나간다.
    h.shift("Root", 0.0, 0.07 + 0.045 * m.wave(0.38, 0.0), 0.0);
    h.turn("Body", 2.5 * m.wave(0.38, 0.25) * still, m.look.to_degrees() * 0.35, 3.0 * m.wave(0.21, 0.0) * still);
    for (bone, late) in [("Fore", 0.0), ("Mid", 0.14), ("Rear", 0.28)] {
        h.turn(bone, 5.0 * m.wave(0.55, late), 0.0, 3.0 * m.wave(0.31, late));
    }
    h.turn("Fin*", 0.0, 12.0 * m.wave(0.55, 0.0) * still, 9.0 * m.wave(0.55, 0.2) * still);
    h.turn("FinTip*", 0.0, 14.0 * m.wave(0.55, 0.25) * still, 8.0 * m.wave(0.55, 0.4) * still);
    h.turn("Keel*", 12.0 * m.wave(0.55, 0.3), 0.0, 8.0 * m.wave(0.55, 0.5));
    h.turn("Tail1", 0.0, 12.0 * m.wave(0.5, 0.0) * still, 0.0);
    h.turn("Tail2", 0.0, 18.0 * m.wave(0.5, 0.2) * still, 0.0);
    h.pose.dials[FROWN] = 0.15;

    // 헤엄. 꼬리를 저어 나아가고, 가슴지느러미는 노처럼 앞에서 뒤로 한 번에 젓는다.
    let (p, w) = (m.cycle(1.7), m.run);
    let swim = |late: f32| ((p - late) * TAU).sin() * w;
    h.turn("Body", -9.0 * w, 9.0 * swim(0.0), 7.0 * swim(0.12) - 7.0 * m.turn.clamp(-3.0, 3.0));
    h.turn("Tail1", 0.0, -24.0 * swim(0.18), 0.0);
    h.turn("Tail2", 0.0, -34.0 * swim(0.36), 0.0);
    let row = (p * 2.0).fract();
    let pull = if row < 0.35 { (row / 0.35 * PI).cos() } else { -((row - 0.35) / 0.65 * PI).cos() };
    h.turn("Fin*", 0.0, (26.0 * pull - 18.0) * w, 12.0 * pull * w);
    h.turn("FinTip*", 0.0, 20.0 * pull * w, 0.0);
    h.shift("Root", 0.0, 0.05 * (row * TAU).sin() * w, 0.0);
    for (bone, lean) in [("Fore", 9.0), ("Mid", 12.0), ("Rear", 10.0)] {
        h.turn(bone, lean * w, 0.0, 0.0);
    }

    match m.state {
        State::Notice => h.play(FISH_NOTICE, m.since, 1.0),
        State::Attack => h.play(FISH_ATTACK, m.since, 1.0),
        State::Flinch => h.play(FISH_FLINCH, m.since, 1.0),
        State::Wake => h.play(FISH_WAKE, m.since, 1.0),
        State::Death => h.turn("Fin*", 0.0, 0.0, 40.0),
        _ => {}
    }
}

fn fish_face(s: &mut Stage, look: &Look, m: &Mood) {
    FISH_FACE.draw(s, look, m);
    look.on(s, FISH_FACE.bone, |rig| {
        // 이마의 세 줄 무늬
        rig.material = SPIRIT;
        for (x, low) in [(-0.105, 0.225), (0.0, 0.165), (0.105, 0.225)] {
            let mark = [(0.0, 0.012), (0.4, 0.042), (0.75, 0.034), (1.0, 0.008)].map(|(t, w)| (Vec2::new(x * (1.0 - 0.25 * t), low + t * (0.335 - low)), w));
            FISH_FACE.stroke(rig, &mark, -0.004, 0x6656c8);
        }
    });
    if matches!(m.state, State::Sleep | State::Death) {
        return;
    }
    // 몸을 도는 기운 알갱이. 달리면 뒤로 길게 끌린다.
    let core = hex(0xfff2b4);
    let turn = look.model.to_scale_rotation_translation().1;
    for i in 0..4 {
        let a = (m.clock * 0.35 + i as f32 / 4.0) * TAU;
        let local = Vec3::new(0.82 * a.cos(), -0.05 + 0.16 * (a * 2.0).sin(), 0.10 + 0.62 * a.sin());
        let at = look.model.transform_point3(local);
        fx::sprite(s.out, at, 0.22, (core, 0.9), (1, 0.0, 0.0));
        let way = Vec3::new(-a.sin(), 0.0, a.cos()).lerp(Vec3::NEG_Z, m.run);
        fx::trail(s.out, at, turn * way, (0.07, 0.28 + 0.25 * m.run), (hex(0xb9c4ff), 0.7), m.seed + i);
    }
    // 칼날 끝이 달아오른다.
    let slash = m.state == State::Attack && (SLASH[0]..SLASH[1]).contains(&m.since);
    for (bone, at) in [("Fore", [0.0, 0.79, -0.28]), ("Mid", [0.0, 0.95, 0.10]), ("Mid", [0.50, 0.73, 0.11]), ("Mid", [-0.50, 0.73, 0.11]), ("Rear", [0.0, 0.75, 0.54])] {
        let at = look.spot(bone, at.into());
        fx::sprite(s.out, at, if slash { 0.42 } else { 0.18 + 0.05 * m.wave(0.8, at.x) }, (core, if slash { 1.0 } else { 0.55 }), (0, 0.0, 0.0));
        if slash {
            let middle = look.spot("Body", Vec3::Y * -0.08);
            fx::trail(s.out, at, (turn * Vec3::NEG_Z).cross(at - middle), (0.16, 0.7), (hex(0xbdf6ff), 0.9), m.seed);
        }
    }
}
