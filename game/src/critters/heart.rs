//! 성의 심장의 정령. 바람과 흙은 쫓아오고, 폭풍과 안개는 순찰한다. 뼈의 이름과 자리는 `assets/critters/heart.py`에 있다.

use glam::{Mat3, Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

use super::{Act, Coat, Flow, Mood, State, step};
use crate::fx;
use crate::models::{Rig, hex, instance, random};
use crate::puppet::{Hands, Look, Stage, Sway, Track, Track::*, hit, k, pop};
use crate::render::{GLOW, SPIRIT};
use crate::shapes::Shape::{Ball, Cone};

pub static ACTS: [Act; 4] = [
    Act { sways: AIR_SWAYS, pose: air, draw: air_draw, coat: Coat { glow: 0.2, rim: 0.4, clear: 0.3, gloss: 0.1, flow: 0.25, kind: Flow::Smoke }, burst: (7, 0xd8d0ff) },
    Act { sways: EARTH_SWAYS, pose: earth, draw: earth_draw, coat: Coat { glow: 0.13, rim: 0.2, clear: 0.0, gloss: 0.07, flow: 0.0, kind: Flow::Glint }, burst: (11, 0x9a7258) },
    Act { sways: STORM_SWAYS, pose: storm, draw: storm_draw, coat: Coat { glow: 0.27, rim: 0.4, clear: 0.2, gloss: 0.1, flow: 0.3, kind: Flow::Smoke }, burst: (1, 0xffe27a) },
    Act { sways: FOG_SWAYS, pose: fog, draw: fog_draw, coat: Coat { glow: 0.2, rim: 0.4, clear: 0.3, gloss: 0.0, flow: 0.4, kind: Flow::Smoke }, burst: (11, 0x9fb8a8) },
];

// ---- 얼굴. 모형에 파 둔 아몬드 꼴 구멍 속에 눈알을 놓아 눈꺼풀이 홍채를 가리게 하고, 속눈썹과 눈썹과 입은 얼굴 위에 선으로 긋는다.

/// 표정. 0이면 평소이고, 눈은 -1이 가늘게 1이 크게, 눈썹은 1이 치켜들기, 성은 1이 미간 모으기, 입은 1이 다 벌리기다.
const LID: usize = 0;
const BROW: usize = 1;
const ANGER: usize = 2;
const MOUTH: usize = 3;
/// 두 눈꺼풀이 열린 배율. `lids`가 뼈와 함께 정한다.
const OPEN: [usize; 2] = [4, 5];

/// 자리와 크기는 `heart.py`의 `*_FACE`와 같아야 한다. 오른쪽(+x)을 적고 왼쪽은 거울에 비춘다.
struct Face {
    at: Vec3,
    size: Vec3,
    eye: Vec2,
    wide: f32,
    up: f32,
    low: f32,
    tilt: f32,
    line: u32,
    white: u32,
    /// 홍채와, 아래쪽의 밝은 홍채.
    iris: [u32; 2],
    glow: bool,
    /// 눈의 가운데에서 잰 눈썹의 안쪽, 마루, 바깥 끝과 굵기.
    brow: [Vec2; 3],
    thick: f32,
    /// +x쪽에서 -x쪽으로 그은 입.
    mouth: [Vec2; 5],
    /// 벌린 입의 크기, 송곳니의 가로 자리, 혀를 내민 정도.
    gape: Vec2,
    fang: Option<f32>,
    tongue: f32,
}

impl Face {
    /// 얼굴 겉의 점과 바깥쪽. `lift`만큼 띄운다.
    fn skin(&self, p: Vec2, lift: f32) -> (Vec3, Vec3) {
        let half = self.size / 2.0;
        let q = (p - self.at.truncate()) / half.truncate();
        let z = -(1.0 - q.length_squared()).max(0.0).sqrt();
        let out = (q.extend(z) / half).normalize();
        (self.at + q.extend(z) * half + out * lift, out)
    }

    fn stroke(&self, rig: &mut Rig, line: &[Vec2], wide: impl Fn(f32) -> f32, lift: f32) {
        let last = (line.len() - 2).max(1) as f32;
        for (i, pair) in line.windows(2).enumerate() {
            let ((a, out), (b, _)) = (self.skin(pair[0], lift), self.skin(pair[1], lift));
            let (x, wide) = ((b - a).normalize_or(Vec3::X), wide(i as f32 / last));
            let up = out.cross(x).normalize();
            rig.turned(Ball, (a + b) / 2.0, Quat::from_mat3(&Mat3::from_cols(x, up, x.cross(up))), Vec3::new(a.distance(b) * 1.45 + wide * 0.3, wide, wide * 0.7), hex(self.line));
        }
    }

    fn draw(&self, s: &mut Stage, look: &Look, gaze: Vec2) {
        let dial = |n: usize| look.dials[n];
        look.on(s, "Head", |rig| {
            for (side, open) in [(1.0, dial(OPEN[0])), (-1.0, dial(OPEN[1]))] {
                rig.material = SPIRIT;
                let flip = Vec2::new(side, 1.0);
                // 눈꺼풀의 뼈와 똑같이 줄인다.
                let lid = |u: f32, v: f32| (self.eye + Vec2::new(u * self.wide, -self.low * 0.5 + (v + self.tilt * u * self.wide + self.low * 0.5) * open)) * flip;
                let top = |u: f32| self.up * (1.0 - u.abs().powf(2.4));
                let shut = (1.0 - open * 4.0).max(0.0);
                let lash: Vec<Vec2> = (0..8).map(|i| {
                    let u = -1.0 + i as f32 * 2.0 / 7.0;
                    lid(u, top(u) + 0.006) - Vec2::Y * (1.0 - u * u) * 0.035 * shut
                }).chain([lid(1.0, 0.0) + Vec2::new(self.wide * 0.30 * side, self.wide * (0.17 - 0.30 * shut))]).collect();
                self.stroke(rig, &lash, |t| self.wide * (0.10 + 0.20 * (t * 2.6).sin().max(0.0)), 0.004);
                if shut > 0.4 {
                    continue;
                }
                let crease: Vec<Vec2> = [-0.65, -0.1, 0.45, 0.95].map(|u| lid(u, top(u) + self.up * 0.42 + 0.012)).into();
                self.stroke(rig, &crease, |t| self.wide * 0.09 * (1.0 - 0.5 * t), 0.002);
                let under: Vec<Vec2> = [-0.25, 0.2, 0.6, 0.95].map(|u: f32| lid(u, -self.low * (1.0 - u * u) - 0.004)).into();
                self.stroke(rig, &under, |t| self.wide * (0.055 + 0.05 * t), 0.0);

                // 뒤에서 앞으로 흰자, 홍채, 밝은 아랫부분, 눈동자, 빛. 모두 살갗보다 안쪽이라 눈꺼풀에 잘린다.
                // 내려온 눈꺼풀은 이마 쪽 굴곡을 지녀 뒤로 물러나 있으므로, 눈알도 그만큼 낮추고 넣는다.
                let half = open.min(1.0);
                let mut disc = |p: Vec2, size: Vec2, deep: f32, color: u32| {
                    let (at, out) = self.skin(p * flip, 0.0);
                    let long = size.max_element() * 0.22;
                    rig.turned(Ball, at - out * (deep + 0.022 * (1.0 - half) + long / 2.0), Quat::from_rotation_arc(Vec3::NEG_Z, out), size.extend(long), hex(color));
                };
                disc(self.eye - Vec2::Y * self.low * 0.5 * (1.0 - half), Vec2::new(self.wide * 2.35, (self.up + self.low) * (0.5 + 1.5 * half)), 0.030, self.white);
                let tall = self.up + self.low;
                let at = self.eye + Vec2::new((gaze.x * side) * self.wide * 0.36, (0.10 - 0.28 * (1.0 - half)) * tall + gaze.y * tall * 0.2);
                let iris = Vec2::new(0.98, 1.14 * (0.35 + 0.65 * half)) * tall;
                disc(at, iris, 0.021, self.iris[0]);
                disc(at - Vec2::Y * iris.y * 0.20, iris * Vec2::new(0.74, 0.54), 0.0175, self.iris[1]);
                disc(at + Vec2::Y * iris.y * 0.02, iris * Vec2::new(0.27, 0.56), 0.014, self.line);
                disc(at + Vec2::new(0.22 * side, 0.12) * iris, iris * 0.24, 0.010, 0xffffff);
                if self.glow {
                    rig.out.iter_mut().rev().take(4).for_each(|part| part.material = GLOW);
                }
            }
            rig.material = SPIRIT;
            for side in [1.0, -1.0] {
                let [a, b, c] = self.brow.map(|p| (self.eye + p + Vec2::Y * (0.055 * dial(BROW) - 0.06 * dial(ANGER) * (0.5 - p.x / self.wide * 0.5))) * Vec2::new(side, 1.0));
                let bend = |t: f32| a * (1.0 - t) * (1.0 - t) + (b * 2.0 - (a + c) * 0.5) * 2.0 * t * (1.0 - t) + c * t * t;
                let line: Vec<Vec2> = (0..6).map(|i| bend(i as f32 / 5.0)).collect();
                self.stroke(rig, &line, |t| self.thick * (1.0 - 0.72 * t) * (0.7 + 0.3 * (t * 5.0).min(1.0)), 0.004);
            }
            let open = dial(MOUTH).clamp(0.0, 1.2);
            let middle = (self.mouth[1] + self.mouth[3]) / 2.0;
            let mut flat = |p: Vec2, size: Vec3, lift: f32, color: u32| {
                let (at, out) = self.skin(p, lift);
                rig.turned(Ball, at, Quat::from_rotation_arc(Vec3::NEG_Z, out), size, hex(color));
            };
            if open > 0.05 {
                let gape = self.gape * Vec2::new(0.7 + 0.3 * open, open);
                flat(middle - Vec2::Y * gape.y * 0.40, gape.extend(0.030), 0.0, 0x5a1f34);
                flat(middle - Vec2::Y * gape.y * 0.62, (gape * Vec2::new(0.66, 0.50)).extend(0.030), 0.006, 0xe8788a);
            }
            if self.tongue > 0.0 {
                flat(middle + Vec2::new(-0.012, -0.020), Vec3::new(0.075, 0.070, 0.030) * self.tongue, 0.004, 0xec8296);
            }
            if let Some(x) = self.fang {
                let (at, out) = self.skin(middle + Vec2::new(x, -0.022 - 0.012 * open), 0.006);
                rig.turned(Cone, at, Quat::from_rotation_arc(Vec3::NEG_Z, out) * Quat::from_rotation_x(PI), Vec3::new(0.036, 0.055 + 0.02 * open, 0.026), hex(0xfffdf0));
            }
            self.stroke(rig, &self.mouth, |t| 0.012 + 0.012 * (t * PI).sin(), 0.004);
        });
    }
}

/// 표정 값대로 눈꺼풀을 여닫는다. 토막을 다 튼 뒤에 부른다. `rest`는 평소에 뜬 정도다.
fn lids(h: &mut Hands, m: &Mood, rest: [f32; 2]) {
    let wide = h.pose.dials[LID];
    for (i, bone) in ["EyeR", "EyeL"].into_iter().enumerate() {
        let open = (rest[i] * (1.0 + 0.42 * wide.max(0.0) + 0.55 * wide.min(0.0)) * (1.0 - m.shut())).max(0.04);
        h.pose.dials[OPEN[i]] = open;
        h.size(bone, 1.0, open, 1.0);
    }
}

/// 사람을 보고, 아무도 없으면 천천히 딴 데를 본다.
fn gaze(m: &Mood) -> Vec2 {
    let idle = Vec2::new(m.wave(0.11, 0.0), 0.4 * m.wave(0.07, 0.3)) * (1.0 - m.alert);
    idle + Vec2::new(-m.look * 1.1, 0.35 * m.alert)
}

// ---- 바람. 막을 돛처럼 펴고 떠다니는 하늘다람쥐다.

const AIR_FACE: Face = Face {
    at: Vec3::new(0.0, 0.14, -0.08), size: Vec3::new(1.04, 0.90, 0.90), eye: Vec2::new(0.235, 0.11), wide: 0.165, up: 0.120, low: 0.080, tilt: -0.06,
    line: 0x35284e, white: 0xfffbff, iris: [0x6a62c8, 0xb9b8ff], glow: false,
    brow: [Vec2::new(-0.09, 0.240), Vec2::new(0.03, 0.262), Vec2::new(0.16, 0.205)], thick: 0.026,
    mouth: [Vec2::new(0.095, -0.075), Vec2::new(0.05, -0.105), Vec2::new(0.0, -0.092), Vec2::new(-0.045, -0.105), Vec2::new(-0.085, -0.090)],
    gape: Vec2::new(0.13, 0.13), fang: None, tongue: 0.8,
};

const AIR_SWAYS: &[Sway] = &[
    Sway { bone: "Curl", tip: [0.1, 0.2, -0.05], stiff: 70.0, damp: 4.0, most: 40.0 },
    Sway { bone: "EarR", tip: [0.12, 0.25, 0.0], stiff: 120.0, damp: 6.0, most: 28.0 },
    Sway { bone: "EarL", tip: [-0.12, 0.25, 0.0], stiff: 108.0, damp: 6.0, most: 28.0 },
    Sway { bone: "HandR", tip: [0.25, 0.1, 0.0], stiff: 60.0, damp: 5.0, most: 24.0 },
    Sway { bone: "HandL", tip: [-0.25, 0.1, 0.0], stiff: 54.0, damp: 5.0, most: 24.0 },
    Sway { bone: "Tail1", tip: [0.1, 0.3, 0.2], stiff: 60.0, damp: 5.0, most: 26.0 },
    Sway { bone: "Tail2", tip: [0.1, 0.3, 0.0], stiff: 44.0, damp: 4.0, most: 30.0 },
];

/// 아래에서 바람이 불어 올라 막이 활짝 부푼다.
const AIR_NOTICE: &[Track] = &[
    Shift("Root", &[k(0.0, 0.0, 0.0, 0.0), k(0.07, 0.0, -0.07, 0.0), pop(0.26, 0.0, 0.34, 0.06), k(0.5, 0.0, 0.0, 0.0)]),
    Turn("Body", &[k(0.0, 0.0, 0.0, 0.0), k(0.07, -10.0, 0.0, 0.0), pop(0.26, 18.0, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Turn("Arm*", &[k(0.0, 0.0, 0.0, 0.0), k(0.07, 0.0, 20.0, -26.0), pop(0.26, 0.0, -14.0, 32.0), k(0.5, 0.0, 0.0, 0.0)]),
    Turn("Leg*", &[k(0.07, 0.0, 0.0, 0.0), pop(0.26, 0.0, 0.0, 22.0), k(0.5, 0.0, 0.0, 0.0)]),
    Size("Tail2", &[k(0.07, 1.0, 1.0, 1.0), pop(0.26, 1.18, 1.18, 1.18), k(0.5, 1.0, 1.0, 1.0)]),
    Dial(LID, &[k(0.0, 0.0, 0.0, 0.0), pop(0.14, 1.0, 0.0, 0.0), k(0.4, 1.0, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Dial(BROW, &[k(0.0, 0.0, 0.0, 0.0), pop(0.14, 1.0, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Dial(MOUTH, &[k(0.0, 0.0, 0.0, 0.0), pop(0.16, 0.9, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
];

/// 활짝 폈다가 막으로 손뼉을 쳐 돌풍을 보낸다.
const AIR_ATTACK: &[Track] = &[
    Shift("Root", &[k(0.0, 0.0, 0.0, 0.0), k(0.10, 0.0, 0.10, 0.14), hit(0.22, 0.0, 0.02, -0.24), k(0.34, 0.0, 0.03, -0.18), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Body", &[k(0.0, 0.0, 0.0, 0.0), k(0.10, 24.0, 0.0, 0.0), hit(0.22, -18.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Arm*", &[k(0.0, 0.0, 0.0, 0.0), k(0.10, 0.0, -34.0, 14.0), hit(0.22, 0.0, 56.0, 4.0), k(0.34, 0.0, 48.0, 2.0), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Hand*", &[k(0.10, 0.0, 0.0, 0.0), hit(0.22, 0.0, 34.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Leg*", &[k(0.0, 0.0, 0.0, 0.0), k(0.10, 0.0, -14.0, 0.0), hit(0.22, 0.0, 32.0, 10.0), k(0.6, 0.0, 0.0, 0.0)]),
    Dial(LID, &[k(0.0, 0.0, 0.0, 0.0), k(0.08, -0.6, 0.0, 0.0), k(0.36, -0.6, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Dial(ANGER, &[k(0.0, 0.0, 0.0, 0.0), k(0.08, 1.0, 0.0, 0.0), k(0.4, 1.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Dial(MOUTH, &[k(0.08, 0.0, 0.0, 0.0), hit(0.2, 1.1, 0.0, 0.0), k(0.36, 0.8, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
];

/// 바람 빠진 연처럼 팔랑거린다.
const AIR_FLINCH: &[Track] = &[
    Shift("Root", &[k(0.0, 0.0, 0.0, 0.0), pop(0.12, 0.10, 0.10, 0.22), k(0.26, -0.06, 0.02, 0.12), k(0.4, 0.0, 0.0, 0.0)]),
    Turn("Body", &[k(0.0, 0.0, 0.0, 0.0), pop(0.12, 20.0, 0.0, -34.0), k(0.26, 8.0, 0.0, 22.0), k(0.4, 0.0, 0.0, 0.0)]),
    Turn("Arm*", &[k(0.0, 0.0, 0.0, 0.0), pop(0.12, 0.0, 46.0, -34.0), k(0.26, 0.0, 20.0, 18.0), k(0.4, 0.0, 0.0, 0.0)]),
    Turn("Leg*", &[k(0.0, 0.0, 0.0, 0.0), pop(0.12, 0.0, 24.0, 16.0), k(0.4, 0.0, 0.0, 0.0)]),
    Dial(BROW, &[k(0.0, 0.0, 0.0, 0.0), k(0.06, 0.7, 0.0, 0.0), k(0.4, 0.0, 0.0, 0.0)]),
    Dial(MOUTH, &[k(0.0, 0.0, 0.0, 0.0), k(0.06, 0.5, 0.0, 0.0), k(0.4, 0.0, 0.0, 0.0)]),
];

/// 감싼 막을 풀며 떠오른다.
const AIR_WAKE: &[Track] = &[
    Turn("Arm*", &[k(0.0, 0.0, 70.0, -10.0), pop(0.4, 0.0, 0.0, 0.0)]),
    Shift("Root", &[k(0.0, 0.0, 0.0, 0.0), k(0.24, 0.0, 0.18, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
];

fn air(m: &Mood, h: &mut Hands) {
    if m.state == State::Sleep {
        // 막을 이불처럼 여미고 꼬리를 안는다.
        let breath = 0.025 * m.wave(0.25, 0.0);
        h.size("Root", 0.92 + breath, 0.90 + breath, 0.92 + breath);
        h.shift("Root", 0.0, 0.05, 0.0);
        h.turn("Head", -12.0, 0.0, 8.0);
        h.turn("Arm*", 0.0, 66.0 + 60.0 * breath, -16.0);
        h.turn("Hand*", 0.0, 46.0, -10.0);
        h.turn("Leg*", 0.0, 44.0, 8.0);
        h.turn("Tail1", -8.0, 0.0, 0.0);
        h.turn("Ear*", -18.0, 0.0, -24.0);
        return lids(h, m, [1.0; 2]);
    }
    let (w, still) = (m.run, 1.0 - m.run);
    // 낙하산처럼 매달려 흔들린다. 숨을 쉴 때마다 막이 부푼다.
    let sway = m.wave(0.31, 0.0);
    h.shift("Root", 0.05 * sway * still, 0.06 + 0.045 * m.wave(0.62, 0.0), 0.0);
    h.turn("Root", 0.0, 0.0, -5.0 * sway * still);
    h.turn("Arm*", 0.0, (4.0 + 7.0 * m.wave(0.62, 0.12)) * still, 4.0 * m.wave(0.62, 0.0) * still);
    h.turn("Hand*", 0.0, 9.0 * m.wave(0.62, 0.25), 0.0);
    h.turn("Leg*", 0.0, 5.0 * m.wave(0.62, 0.3) * still, 0.0);
    h.turn("Head", 2.0 * m.wave(0.31, 0.2), m.look.to_degrees() * 0.3, 4.0 * m.wave(0.31, 0.3) * still);
    h.turn("Tail2", 0.0, 0.0, 7.0 * m.wave(0.45, 0.0));
    // 이따금 한쪽 귀를 턴다.
    let flick = (1.0 - ((m.clock % 4.1) - 1.0).abs() / 0.14).max(0.0) * (m.clock * 34.0).sin();
    h.turn("EarR", 0.0, 0.0, 16.0 * flick * still);

    // 엎드려 미끄러지듯 난다. 내려꽂히다 막을 세워 다시 떠오른다.
    let swoop = (m.cycle(2.6) * TAU).sin();
    let rise = (m.cycle(2.6) * TAU).cos();
    h.shift("Root", 0.0, (0.10 * swoop + 0.03) * w, 0.0);
    h.turn("Body", (-50.0 + 16.0 * rise) * w, 0.0, -9.0 * m.turn.clamp(-3.0, 3.0));
    h.turn("Head", (42.0 - 12.0 * rise) * w, 0.0, 0.0);
    h.turn("Arm*", 0.0, (-10.0 - 12.0 * rise) * w, (6.0 + 12.0 * swoop) * w);
    h.turn("Leg*", 0.0, (-8.0 - 8.0 * rise) * w, 0.0);
    h.turn("Tail1", (30.0 + 10.0 * swoop) * w, 0.0, 0.0);
    h.pose.dials[BROW] = 0.25 * w;

    match m.state {
        State::Notice => h.play(AIR_NOTICE, m.since, 1.0),
        State::Attack => h.play(AIR_ATTACK, m.since, 1.0),
        State::Flinch => h.play(AIR_FLINCH, m.since, 1.0),
        State::Wake => h.play(AIR_WAKE, m.since, 1.0),
        State::Death => h.turn("Arm*", 0.0, 0.0, 40.0),
        _ => {}
    }
    lids(h, m, [0.86; 2]);
}

fn air_draw(s: &mut Stage, look: &Look, m: &Mood) {
    AIR_FACE.draw(s, look, gaze(m));
    let pale = hex(0xdcecff);
    match m.state {
        // 손뼉이 만든 돌풍
        State::Attack if (0.18..0.5).contains(&m.since) => {
            let p = (m.since - 0.18) / 0.32;
            let ahead = look.model.transform_point3(Vec3::new(0.0, 0.05, -0.75 - 0.5 * p));
            fx::sprite(s.out, ahead, 0.6 + 0.9 * p, (pale, 0.9 * (1.0 - p)), (7, 0.0, p));
        }
        State::Run | State::Notice if m.run > 0.3 => {
            // 막 끝에서 풀리는 바람
            let back = look.model.transform_vector3(Vec3::Z);
            for (i, hand) in [("HandR", 0.88), ("HandL", -0.88)].into_iter().enumerate() {
                fx::trail(s.out, look.spot(hand.0, Vec3::new(hand.1, 0.34, 0.05)), -back, (0.10, 0.75), (pale, 0.55 * m.run), m.seed + i as u32);
            }
        }
        State::Idle => {
            for i in 0..2 {
                let p = (m.clock * 0.35 + i as f32 * 0.5).fract();
                let a = i as f32 * PI + p * 2.4;
                let at = look.model.transform_point3(Vec3::new(a.cos() * 0.72, -0.5 + 0.75 * p, a.sin() * 0.62));
                fx::sprite(s.out, at, 0.20 + 0.10 * p, (pale, 0.8 * (p * PI).sin()), (7, i as f32 * 0.4, p));
            }
        }
        _ => {}
    }
}

// ---- 흙. 지층이 겹친 언덕을 등에 진 거북이다. 놀라거나 맞으면 고개를 넣는다.

const EARTH_FACE: Face = Face {
    at: Vec3::new(0.0, 0.02, -0.46), size: Vec3::new(0.84, 0.70, 0.70), eye: Vec2::new(0.195, 0.045), wide: 0.140, up: 0.088, low: 0.072, tilt: -0.10,
    line: 0x3a1f1a, white: 0xfff4e0, iris: [0x9a5a1e, 0xf0b850], glow: false,
    brow: [Vec2::new(-0.08, 0.178), Vec2::new(0.02, 0.190), Vec2::new(0.13, 0.130)], thick: 0.040,
    mouth: [Vec2::new(0.125, -0.095), Vec2::new(0.07, -0.130), Vec2::new(0.0, -0.135), Vec2::new(-0.06, -0.130), Vec2::new(-0.10, -0.125)],
    gape: Vec2::new(0.16, 0.11), fang: None, tongue: 0.0,
};

const EARTH_SWAYS: &[Sway] = &[
    Sway { bone: "Sprout1", tip: [0.0, 0.2, 0.0], stiff: 130.0, damp: 4.5, most: 34.0 },
    Sway { bone: "Sprout2", tip: [0.0, 0.2, 0.0], stiff: 90.0, damp: 4.0, most: 44.0 },
    Sway { bone: "Tail", tip: [0.0, -0.05, 0.2], stiff: 140.0, damp: 7.0, most: 26.0 },
];

/// 한 바퀴 도는 걸음에 나아가는 거리.
const TROT: f32 = 1.05;

/// 쏙 들어갔다가 목을 길게 뽑고, 앞발을 구른다.
const EARTH_NOTICE: &[Track] = &[
    Shift("Head", &[k(0.0, 0.0, 0.0, 0.0), k(0.12, 0.0, -0.06, 0.22), k(0.18, 0.0, -0.06, 0.22), pop(0.32, 0.0, 0.17, -0.06), k(0.5, 0.0, 0.0, 0.0)]),
    Turn("Head", &[k(0.18, 0.0, 0.0, 0.0), pop(0.32, 12.0, 0.0, -10.0), k(0.5, 0.0, 0.0, 0.0)]),
    Shift("Body", &[k(0.0, 0.0, 0.0, 0.0), k(0.12, 0.0, -0.09, 0.0), pop(0.32, 0.0, 0.07, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Shift("Arm*", &[k(0.0, 0.0, 0.0, 0.0), k(0.12, 0.0, 0.08, 0.0), k(0.18, 0.0, 0.08, 0.0), hit(0.34, 0.0, -0.06, -0.05), k(0.5, 0.0, 0.0, 0.0)]),
    Shift("Leg*", &[k(0.0, 0.0, 0.0, 0.0), k(0.12, 0.0, 0.08, 0.0), pop(0.32, 0.0, -0.06, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Size("Sprout1", &[k(0.0, 1.0, 1.0, 1.0), k(0.16, 1.1, 0.6, 1.1), pop(0.34, 0.9, 1.3, 0.9), k(0.5, 1.0, 1.0, 1.0)]),
    Dial(LID, &[k(0.14, 0.0, 0.0, 0.0), pop(0.28, 1.0, 0.0, 0.0), k(0.42, 1.0, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Dial(BROW, &[k(0.14, 0.0, 0.0, 0.0), pop(0.28, 1.0, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Dial(MOUTH, &[k(0.14, 0.0, 0.0, 0.0), pop(0.28, 0.6, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
];

/// 앞을 들고 섰다가 땅을 쾅 구르며 이마로 받는다.
const EARTH_ATTACK: &[Track] = &[
    Turn("Body", &[k(0.0, 0.0, 0.0, 0.0), k(0.16, 30.0, 0.0, 0.0), hit(0.27, -13.0, 0.0, 0.0), pop(0.42, 0.0, 0.0, 0.0)]),
    Shift("Body", &[k(0.0, 0.0, 0.0, 0.0), k(0.16, 0.0, 0.14, 0.06), hit(0.27, 0.0, -0.06, -0.14), k(0.42, 0.0, 0.0, -0.08), k(0.6, 0.0, 0.0, 0.0)]),
    Size("Body", &[k(0.16, 1.0, 1.0, 1.0), hit(0.27, 1.10, 0.86, 1.08), pop(0.45, 1.0, 1.0, 1.0)]),
    Shift("Head", &[k(0.0, 0.0, 0.0, 0.0), k(0.16, 0.0, 0.0, 0.16), hit(0.27, 0.0, 0.02, -0.14), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Head", &[k(0.0, 0.0, 0.0, 0.0), k(0.16, -12.0, 0.0, 0.0), hit(0.27, 6.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Arm*", &[k(0.0, 0.0, 0.0, 0.0), k(0.16, 20.0, 0.0, 14.0), hit(0.27, 14.0, 0.0, 6.0), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Leg*", &[k(0.0, 0.0, 0.0, 0.0), k(0.16, -30.0, 0.0, 0.0), hit(0.27, 13.0, 0.0, 0.0), k(0.42, 0.0, 0.0, 0.0)]),
    Dial(LID, &[k(0.0, 0.0, 0.0, 0.0), k(0.10, -0.55, 0.0, 0.0), k(0.40, -0.55, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Dial(ANGER, &[k(0.0, 0.0, 0.0, 0.0), k(0.10, 0.9, 0.0, 0.0), k(0.40, 0.9, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
];

/// 고개와 발을 넣고 떨어져 사발처럼 기우뚱거린다.
const EARTH_FLINCH: &[Track] = &[
    Shift("Head", &[k(0.0, 0.0, 0.0, 0.0), pop(0.08, 0.0, -0.05, 0.24), k(0.26, 0.0, -0.05, 0.24), k(0.4, 0.0, 0.0, 0.0)]),
    Shift("Body", &[k(0.0, 0.0, 0.0, 0.0), k(0.08, 0.0, -0.18, 0.06), k(0.28, 0.0, -0.18, 0.08), k(0.4, 0.0, 0.0, 0.0)]),
    Turn("Body", &[k(0.0, 0.0, 0.0, 0.0), k(0.09, 8.0, 0.0, 13.0), k(0.18, -3.0, 0.0, -10.0), k(0.27, 2.0, 0.0, 6.0), k(0.4, 0.0, 0.0, 0.0)]),
    Shift("Arm*", &[k(0.0, 0.0, 0.0, 0.0), k(0.07, -0.10, 0.18, 0.10), k(0.28, -0.10, 0.18, 0.10), k(0.4, 0.0, 0.0, 0.0)]),
    Shift("Leg*", &[k(0.0, 0.0, 0.0, 0.0), k(0.07, -0.10, 0.18, -0.12), k(0.28, -0.10, 0.18, -0.12), k(0.4, 0.0, 0.0, 0.0)]),
];

fn earth(m: &Mood, h: &mut Hands) {
    if m.state == State::Sleep {
        // 고개와 발을 등딱지에 넣고, 숨 쉴 때마다 언덕이 부푼다.
        let breath = 0.03 * m.wave(0.2, 0.0);
        h.shift("Root", 0.0, -0.02, -0.04);
        h.size("Body", 0.98 + breath, 0.98 + breath, 0.98 + breath);
        h.turn("Body", 3.0 * m.wave(0.1, 0.0), 0.0, 4.0 * m.wave(0.1, 0.2));
        h.shift("Head", 0.0, -0.07 + breath * 0.4, 0.19);
        h.turn("Head", -8.0, 0.0, 9.0);
        h.shift("Arm*", -0.08, 0.14, 0.08);
        h.shift("Leg*", -0.08, 0.14, -0.10);
        h.turn("Sprout1", 0.0, 0.0, -28.0);
        h.turn("Sprout2", 0.0, 0.0, -34.0);
        h.shift("Tail", 0.0, 0.05, -0.12);
        return lids(h, m, [0.9; 2]);
    }
    let (w, still) = (m.run, 1.0 - m.run);
    let breath = m.wave(0.24, 0.0);
    h.size("Body", 1.0 + 0.012 * breath * still, 1.0 + 0.02 * breath * still, 1.0 + 0.012 * breath * still);
    // 졸린 고개가 천천히 떨어졌다가 퍼뜩 들린다.
    let nod = (m.clock % 5.7) / 5.7;
    let nod = if nod < 0.86 { (nod / 0.86).powi(3) } else { 1.0 - ((nod - 0.86) / 0.14).powf(0.5) } * still * (1.0 - m.alert);
    h.turn("Head", -13.0 * nod + 2.0 * m.wave(0.24, 0.2) * still, m.look.to_degrees() * 0.4, 5.0 * m.wave(0.12, 0.0) * still);
    h.shift("Head", 0.0, -0.04 * nod, 0.0);
    h.pose.dials[LID] = -0.8 * nod;
    h.turn("Tail", 0.0, 16.0 * m.wave(0.5, 0.0), 0.0);

    // 엇갈린 두 발씩 디디는 묵직한 종종걸음
    let p = m.cycle(TROT);
    for (bone, late) in [("ArmR", 0.0), ("LegL", 0.0), ("ArmL", 0.5), ("LegR", 0.5)] {
        let (z, up) = step(p + late, 0.55, TROT);
        h.shift(bone, 0.0, 0.13 * up * w, z * w);
        h.turn(bone, 24.0 * up * w, 0.0, 0.0);
    }
    let thump = (p * 2.0 * TAU).sin();
    h.shift("Body", 0.025 * (p * TAU).sin() * w, 0.035 * thump * w, 0.0);
    h.turn("Body", -4.0 * w, 5.0 * (p * TAU).cos() * w, 7.0 * (p * TAU).sin() * w - 2.0 * m.turn.clamp(-3.0, 3.0));
    h.turn("Head", (4.0 - 5.0 * thump) * w, -4.0 * (p * TAU).cos() * w, -6.0 * (p * TAU).sin() * w);
    h.shift("Head", 0.0, 0.03 * w, -0.04 * w);

    match m.state {
        State::Notice => h.play(EARTH_NOTICE, m.since, 1.0),
        State::Attack => h.play(EARTH_ATTACK, m.since, 1.0),
        State::Flinch => h.play(EARTH_FLINCH, m.since, 1.0),
        State::Wake => {
            // 등딱지에서 발, 고개의 차례로 나온다.
            let late = 1.0 - (m.since / 0.45).clamp(0.0, 1.0);
            h.shift("Head", 0.0, 0.0, 0.24 * late);
            h.shift("Arm*", -0.08 * late, 0.12 * late * late, 0.0);
            h.shift("Leg*", -0.08 * late, 0.12 * late * late, 0.0);
        }
        State::Death => h.shift("Head", 0.0, 0.0, 0.2),
        _ => {}
    }
    lids(h, m, [0.80, 0.72]);
}

fn earth_draw(s: &mut Stage, look: &Look, m: &Mood) {
    EARTH_FACE.draw(s, look, gaze(m));
    // 입에 문 풀줄기. 서 있으면 느릿느릿 씹는다.
    look.on(s, "Head", |rig| {
        rig.material = SPIRIT;
        let chew = Quat::from_rotation_y(-0.5) * Quat::from_rotation_x(-1.25 + 0.10 * m.wave(1.1, 0.0) * (1.0 - m.run)) * Quat::from_rotation_z(0.25);
        let at = EARTH_FACE.skin(Vec2::new(0.085, -0.118), 0.0).0;
        rig.turned(Ball, at + chew * Vec3::Y * 0.10, chew, Vec3::new(0.020, 0.24, 0.020), hex(0x9cc24a));
        rig.turned(Ball, at + chew * Vec3::new(0.03, 0.21, 0.0), chew * Quat::from_rotation_z(-0.6), Vec3::new(0.055, 0.13, 0.022), hex(0xc2e060));
    });
    let dust = hex(0xb08a6c);
    let ground = |x: f32, z: f32| look.model.transform_point3(Vec3::new(x, -0.40, z));
    if m.state == State::Attack && m.since > 0.26 {
        let p = (m.since - 0.26) / 0.34;
        for i in 0..6 {
            let a = random(m.seed + i);
            let x = (i as f32 - 2.5) * 0.24;
            fx::puff(s.out, ground(x * (1.0 + p), -0.55 - 0.5 * p), 0.45, dust, (m.seed + i, p));
            let up = Vec3::Y * (1.6 + a) * p * (1.0 - p);
            s.out.push(instance(Ball, ground(x * (1.0 + 0.8 * p), -0.6 - 0.45 * p) + up, Quat::IDENTITY, Vec3::splat((0.05 + 0.06 * a) * (1.0 - p * 0.7)), hex(0x7a4c34).extend(1.0), SPIRIT));
        }
    }
    if m.state == State::Run {
        // 디딜 때마다 뒤로 이는 먼지
        let p = (m.cycle(TROT) * 2.0).fract();
        fx::puff(s.out, ground(0.35 * (m.cycle(TROT) * 2.0 - 1.0).signum(), 0.55 + 0.3 * p), 0.4, dust, (m.seed, p.min(0.99)));
    }
}

// ---- 폭풍. 먹구름 털에 번개 뿔이 솟은 산양이다. 허공을 딛고 달린다.

const STORM_FACE: Face = Face {
    at: Vec3::new(0.0, 0.07, -0.36), size: Vec3::new(0.74, 0.76, 0.62), eye: Vec2::new(0.178, 0.10), wide: 0.140, up: 0.070, low: 0.062, tilt: 0.26,
    line: 0x17163a, white: 0xf4f8ff, iris: [0xe89a10, 0xffe45c], glow: false,
    brow: [Vec2::new(-0.10, 0.080), Vec2::new(0.01, 0.135), Vec2::new(0.115, 0.150)], thick: 0.038,
    mouth: [Vec2::new(0.085, -0.120), Vec2::new(0.045, -0.128), Vec2::new(0.0, -0.120), Vec2::new(-0.045, -0.128), Vec2::new(-0.095, -0.105)],
    gape: Vec2::new(0.13, 0.09), fang: Some(-0.035), tongue: 0.0,
};

const STORM_SWAYS: &[Sway] = &[
    Sway { bone: "EarR", tip: [0.3, -0.05, 0.0], stiff: 110.0, damp: 6.0, most: 30.0 },
    Sway { bone: "EarL", tip: [-0.3, -0.05, 0.0], stiff: 100.0, damp: 6.0, most: 30.0 },
    Sway { bone: "Funnel1", tip: [0.0, -0.25, 0.0], stiff: 60.0, damp: 5.0, most: 34.0 },
    Sway { bone: "Funnel2", tip: [0.0, -0.2, 0.0], stiff: 44.0, damp: 4.0, most: 40.0 },
];

/// 한 번 내달리는 거리.
const GALLOP: f32 = 1.7;

/// 앞발을 차며 일어선다.
const STORM_NOTICE: &[Track] = &[
    Shift("Root", &[k(0.0, 0.0, 0.0, 0.0), k(0.08, 0.0, -0.05, 0.0), pop(0.24, 0.0, 0.16, 0.08), k(0.36, 0.0, 0.14, 0.08), hit(0.48, 0.0, 0.0, 0.0)]),
    Turn("Body", &[k(0.0, 0.0, 0.0, 0.0), k(0.08, -8.0, 0.0, 0.0), pop(0.24, 30.0, 0.0, 0.0), k(0.36, 26.0, 0.0, 0.0), hit(0.48, 0.0, 0.0, 0.0)]),
    Turn("Head", &[k(0.08, 0.0, 0.0, 0.0), pop(0.24, -18.0, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Turn("ArmR", &[k(0.08, 0.0, 0.0, 0.0), k(0.18, 58.0, 0.0, 0.0), k(0.28, 14.0, 0.0, 0.0), k(0.38, 50.0, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Turn("ArmL", &[k(0.08, 0.0, 0.0, 0.0), k(0.18, 14.0, 0.0, 0.0), k(0.28, 58.0, 0.0, 0.0), k(0.38, 14.0, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Size("Horn*", &[k(0.08, 1.0, 1.0, 1.0), pop(0.22, 1.12, 1.18, 1.12), k(0.5, 1.0, 1.0, 1.0)]),
    Dial(LID, &[k(0.06, 0.0, 0.0, 0.0), pop(0.18, 1.0, 0.0, 0.0), k(0.38, 0.8, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Dial(BROW, &[k(0.06, 0.0, 0.0, 0.0), pop(0.18, 0.7, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Dial(MOUTH, &[k(0.06, 0.0, 0.0, 0.0), pop(0.2, 0.9, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
];

/// 고개를 숙여 뿔로 들이받고 쳐올린다.
const STORM_ATTACK: &[Track] = &[
    Shift("Root", &[k(0.0, 0.0, 0.0, 0.0), k(0.12, 0.0, 0.03, 0.18), hit(0.20, 0.0, 0.0, -0.26), k(0.32, 0.0, 0.06, -0.22), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Body", &[k(0.0, 0.0, 0.0, 0.0), k(0.12, -10.0, 0.0, 0.0), hit(0.20, -18.0, 0.0, 0.0), k(0.33, 14.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Head", &[k(0.0, 0.0, 0.0, 0.0), k(0.12, -34.0, 0.0, 0.0), k(0.20, -36.0, 0.0, 0.0), k(0.33, 16.0, 0.0, 8.0), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Arm*", &[k(0.0, 0.0, 0.0, 0.0), k(0.12, -24.0, 0.0, 0.0), hit(0.20, 34.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Funnel1", &[k(0.0, 0.0, 0.0, 0.0), k(0.12, 10.0, 0.0, 0.0), hit(0.20, -28.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Dial(LID, &[k(0.0, 0.0, 0.0, 0.0), k(0.08, -0.45, 0.0, 0.0), k(0.4, -0.45, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Dial(ANGER, &[k(0.0, 0.0, 0.0, 0.0), k(0.08, 0.6, 0.0, 0.0), k(0.4, 0.6, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Dial(MOUTH, &[k(0.18, 0.0, 0.0, 0.0), pop(0.3, 1.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
];

fn storm(m: &Mood, h: &mut Hands) {
    if m.state == State::Sleep {
        // 다리와 회오리를 배 밑에 말아 넣은 구름 덩이. 먼 천둥처럼 이따금 부르르 떤다.
        let breath = 0.03 * m.wave(0.3, 0.0);
        let shiver = (1.0 - ((m.clock % 3.1) - 0.3).abs() / 0.25).max(0.0) * (m.clock * 60.0).sin();
        h.size("Root", 0.92 + breath, 0.90 + breath, 0.92 + breath);
        h.shift("Root", 0.006 * shiver, 0.05, 0.02);
        h.turn("Head", -20.0, 10.0, 10.0);
        h.size("Horn*", 0.86, 0.72, 0.86);
        h.size("Crest", 0.9, 0.8, 0.9);
        h.shift("Arm*", -0.05, 0.13, 0.08);
        h.size("Funnel1", 0.9, 0.55, 0.9);
        return lids(h, m, [1.0; 2]);
    }
    let (w, still) = (m.run, 1.0 - m.run);
    h.shift("Root", 0.0, 0.07 + 0.03 * m.wave(0.8, 0.0) * still, 0.0);
    h.turn("Body", 0.0, 3.0 * m.wave(0.2, 0.0) * still, 2.0 * m.wave(0.4, 0.0) * still);
    // 회오리는 늘 휘돈다. 뼈를 두 박자로 기울이면 끝이 원을 그린다.
    for (bone, lean, late) in [("Funnel1", 8.0, 0.0), ("Funnel2", 15.0, 0.18)] {
        h.turn(bone, lean * m.wave(1.3, late), 0.0, lean * m.wave(1.3, late + 0.25));
    }
    // 한 발로 허공을 긁다가, 이따금 뿔을 홱 턴다.
    let paw = (m.clock * 0.45).fract();
    let paw = if paw < 0.6 { (paw / 0.2 * TAU).sin().max(0.0) } else { 0.0 } * still;
    h.turn(if ((m.clock * 0.45) as u32).is_multiple_of(2) { "ArmR" } else { "ArmL" }, 32.0 * paw, 0.0, 0.0);
    let toss = (1.0 - ((m.clock % 6.1) - 0.6).abs() / 0.4).max(0.0) * still;
    h.turn("Head", -7.0 * paw + 12.0 * toss, m.look.to_degrees() * 0.35, 14.0 * toss * (m.clock * 11.0).sin());
    h.size("Crest", 1.0, 1.0 + 0.04 * m.wave(2.3, 0.0), 1.0);

    // 앞뒤로 크게 흔들리는 내달림. 솟을 때 앞발을 모으고 내려올 때 뻗는다.
    let p = m.cycle(GALLOP) * TAU;
    h.shift("Root", 0.0, 0.09 * p.sin() * w, 0.0);
    h.turn("Body", (-6.0 + 13.0 * p.cos()) * w, 0.0, -6.0 * m.turn.clamp(-3.0, 3.0));
    h.turn("Head", (-6.0 - 9.0 * p.cos()) * w, 0.0, 0.0);
    h.turn("ArmR", (16.0 - 44.0 * (p + 0.3).sin()) * w, 0.0, 0.0);
    h.turn("ArmL", (16.0 - 44.0 * (p - 0.3).sin()) * w, 0.0, 0.0);
    h.turn("Hoof*", (-20.0 - 26.0 * p.cos()) * w, 0.0, 0.0);
    h.turn("Funnel1", -24.0 * w, 0.0, 0.0);
    h.pose.dials[ANGER] = 0.25 * w;

    match m.state {
        State::Notice => h.play(STORM_NOTICE, m.since, 1.0),
        State::Attack => h.play(STORM_ATTACK, m.since, 1.0),
        State::Flinch => {
            // 감전된 것처럼 부들거리며 털이 곤두선다.
            let left = 1.0 - m.since / m.state.long();
            let jolt = (m.since * 75.0).sin() * left;
            h.shift("Root", 0.05 * jolt, 0.05 * left, 0.12 * (m.since / m.state.long() * PI).sin());
            h.turn("Body", 9.0 * left, 0.0, 9.0 * jolt);
            h.size("Body", 1.0 + 0.10 * left, 1.0 + 0.06 * left, 1.0 + 0.10 * left);
            h.turn("Head", 0.0, -12.0 * jolt, 0.0);
            h.turn("Arm*", 26.0 * left, 0.0, 26.0 * left);
            h.turn("Ear*", 0.0, 0.0, 34.0 * left);
            h.pose.dials[MOUTH] = 0.7 * left;
        }
        State::Wake => h.size("Horn*", 1.0, (m.since / 0.4).clamp(0.3, 1.0), 1.0),
        State::Death => h.turn("Head", -30.0, 0.0, 0.0),
        _ => {}
    }
    lids(h, m, [1.0; 2]);
}

/// 두 점 사이를 튀는 번개. `beat`가 바뀔 때마다 꼴이 바뀐다.
fn arc(s: &mut Stage, from: Vec3, to: Vec3, wide: f32, beat: u32) {
    const PARTS: u32 = 5;
    let point = |i: u32| {
        let shake = |n: u32| random(beat * 31 + i * 3 + n) - 0.5;
        let loose = if i == 0 || i == PARTS { 0.0 } else { from.distance(to) * 0.34 };
        from.lerp(to, i as f32 / PARTS as f32) + Vec3::new(shake(0), shake(1), shake(2)) * loose
    };
    for i in 0..PARTS {
        let (a, b) = (point(i), point(i + 1));
        s.out.push(instance(Ball, (a + b) / 2.0, Quat::from_rotation_arc(Vec3::X, (b - a).normalize_or(Vec3::X)), Vec3::new(a.distance(b) * 1.2, wide, wide), hex(0xfff3b0).extend(1.0), GLOW));
    }
}

fn storm_draw(s: &mut Stage, look: &Look, m: &Mood) {
    STORM_FACE.draw(s, look, gaze(m) * Vec2::new(1.0, 0.5));
    if matches!(m.state, State::Sleep | State::Death) {
        return;
    }
    let beat = (m.clock * 16.0) as u32;
    let horn = |side: f32| look.spot(if side > 0.0 { "HornR" } else { "HornL" }, Vec3::new(side * 0.41, 0.87, -0.20));
    let charged = matches!(m.state, State::Notice | State::Attack | State::Flinch);
    // 평소에는 이따금, 성나면 쉬지 않고 뿔 사이로 번개가 튄다.
    if charged || random(beat / 5 + m.seed) < 0.34 {
        arc(s, horn(1.0), horn(-1.0), if charged { 0.040 } else { 0.026 }, beat + m.seed);
        for side in [1.0, -1.0] {
            fx::sprite(s.out, horn(side), if charged { 0.55 } else { 0.32 }, (hex(0xffe27a), 0.8), (0, 0.0, 0.0));
        }
    }
    if random(beat / 4 + m.seed + 90) < 0.3 {
        let side = if (beat / 4).is_multiple_of(2) { 1.0 } else { -1.0 };
        arc(s, look.spot("Body", Vec3::new(side * 0.35, 0.40, 0.10)), look.spot("Body", Vec3::new(side * 0.66, -0.14, 0.22)), 0.024, beat + 7);
    }
    if m.state == State::Attack && (0.18..0.42).contains(&m.since) {
        let p = (m.since - 0.18) / 0.24;
        let hit = look.model.transform_point3(Vec3::new(0.0, 0.05, -0.95));
        fx::sprite(s.out, hit, 1.3, (hex(0xfff0a0), 1.0 - p), (1, 0.0, p));
        for i in 0..3 {
            let a = random(beat + i) * TAU;
            arc(s, hit, hit + Vec3::new(a.cos(), a.sin(), 0.0) * 0.55, 0.034, beat * 5 + i);
        }
    }
    // 배 밑으로 떨어지는 빗방울
    for i in 0..4 {
        let p = (m.clock * 1.9 + i as f32 * 0.27).fract();
        let at = look.model.transform_point3(Vec3::new((i as f32 - 1.5) * 0.22, -0.28 - 0.30 * p, 0.10 + 0.20 * (i % 2) as f32));
        s.out.push(instance(Ball, at, Quat::IDENTITY, Vec3::new(0.022, 0.10, 0.022) * (1.0 - p * 0.5), hex(0xa8c4ff).extend(1.0), SPIRIT));
    }
}

// ---- 안개. 안개 속에 웅크린 호저다. 소리 없이 구불구불 기어 와서 가시를 세운다.

const FOG_FACE: Face = Face {
    at: Vec3::new(0.0, -0.10, -0.32), size: Vec3::new(0.90, 0.68, 0.70), eye: Vec2::new(0.210, -0.045), wide: 0.152, up: 0.070, low: 0.070, tilt: 0.20,
    line: 0x141f24, white: 0xe2f0dc, iris: [0x3f9a3a, 0xd2ff6a], glow: true,
    brow: [Vec2::new(-0.11, 0.095), Vec2::new(0.0, 0.150), Vec2::new(0.15, 0.150)], thick: 0.034,
    mouth: [Vec2::new(0.155, -0.185), Vec2::new(0.085, -0.232), Vec2::new(0.01, -0.238), Vec2::new(-0.055, -0.225), Vec2::new(-0.10, -0.215)],
    gape: Vec2::new(0.19, 0.10), fang: Some(0.055), tongue: 0.0,
};

const FOG_SWAYS: &[Sway] = &[
    Sway { bone: "EarR", tip: [0.15, 0.1, 0.0], stiff: 130.0, damp: 7.0, most: 22.0 },
    Sway { bone: "EarL", tip: [-0.15, 0.1, 0.0], stiff: 120.0, damp: 7.0, most: 22.0 },
    Sway { bone: "QuillA", tip: [0.0, 0.7, 0.0], stiff: 240.0, damp: 10.0, most: 9.0 },
    Sway { bone: "QuillB", tip: [0.0, 0.7, 0.2], stiff: 200.0, damp: 9.0, most: 11.0 },
    Sway { bone: "QuillC", tip: [0.0, 0.6, 0.4], stiff: 160.0, damp: 8.0, most: 13.0 },
    Sway { bone: "Tail1", tip: [0.0, -0.1, 0.25], stiff: 50.0, damp: 4.5, most: 34.0 },
    Sway { bone: "Tail2", tip: [0.15, 0.1, 0.1], stiff: 36.0, damp: 4.0, most: 44.0 },
];

/// 몸을 한 번 구불거리는 거리.
const SLINK: f32 = 1.9;

/// 납작 엎드리며 가시를 앞줄부터 차르르 세운다.
const FOG_NOTICE: &[Track] = &[
    Size("Body", &[k(0.0, 1.0, 1.0, 1.0), k(0.12, 1.12, 0.80, 1.10), k(0.30, 1.10, 0.84, 1.06), pop(0.5, 1.0, 1.0, 1.0)]),
    Turn("QuillA", &[k(0.04, 0.0, 0.0, 0.0), pop(0.16, -16.0, 0.0, 0.0), k(0.38, -12.0, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Turn("QuillB", &[k(0.09, 0.0, 0.0, 0.0), pop(0.21, -20.0, 0.0, 0.0), k(0.38, -16.0, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Turn("QuillC", &[k(0.14, 0.0, 0.0, 0.0), pop(0.26, -26.0, 0.0, 0.0), k(0.38, -20.0, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Size("QuillB", &[k(0.09, 1.0, 1.0, 1.0), pop(0.21, 1.1, 1.3, 1.1), k(0.38, 1.1, 1.25, 1.1), k(0.5, 1.0, 1.0, 1.0)]),
    Turn("Head", &[k(0.0, 0.0, 0.0, 0.0), k(0.14, 10.0, 0.0, 12.0), k(0.36, 8.0, 0.0, 12.0), k(0.5, 0.0, 0.0, 0.0)]),
    Turn("Wisp*", &[k(0.0, 0.0, 0.0, 0.0), pop(0.16, 0.0, 0.0, 20.0), k(0.5, 0.0, 0.0, 0.0)]),
    Dial(LID, &[k(0.04, 0.0, 0.0, 0.0), pop(0.16, 1.0, 0.0, 0.0), k(0.38, 1.0, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Dial(BROW, &[k(0.04, 0.0, 0.0, 0.0), pop(0.16, 0.8, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Dial(MOUTH, &[k(0.10, 0.0, 0.0, 0.0), k(0.22, 0.6, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
];

/// 안개처럼 깔렸다가 솟구치며 가시를 앞으로 쏟는다.
const FOG_ATTACK: &[Track] = &[
    Size("Root", &[k(0.0, 1.0, 1.0, 1.0), k(0.13, 1.22, 0.52, 1.14), hit(0.23, 0.90, 1.16, 1.02), pop(0.42, 1.0, 1.0, 1.0)]),
    Shift("Root", &[k(0.0, 0.0, 0.0, 0.0), k(0.13, 0.0, 0.0, 0.12), hit(0.23, 0.0, 0.12, -0.28), k(0.36, 0.0, 0.0, -0.20), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Body", &[k(0.13, 0.0, 0.0, 0.0), hit(0.23, -20.0, 0.0, 0.0), k(0.36, -14.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Head", &[k(0.13, 0.0, 0.0, 0.0), hit(0.23, 26.0, 0.0, 0.0), k(0.36, 16.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("QuillA", &[k(0.0, 0.0, 0.0, 0.0), k(0.13, 16.0, 0.0, 0.0), hit(0.23, -22.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("QuillB", &[k(0.0, 0.0, 0.0, 0.0), k(0.13, 20.0, 0.0, 0.0), hit(0.25, -30.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("QuillC", &[k(0.0, 0.0, 0.0, 0.0), k(0.13, 16.0, 0.0, 0.0), hit(0.27, -38.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Paw*", &[k(0.13, 0.0, 0.0, 0.0), hit(0.23, 60.0, 0.0, 10.0), k(0.36, 20.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Dial(LID, &[k(0.0, 0.0, 0.0, 0.0), k(0.10, -0.5, 0.0, 0.0), k(0.4, -0.35, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Dial(ANGER, &[k(0.0, 0.0, 0.0, 0.0), k(0.10, 0.9, 0.0, 0.0), k(0.4, 0.9, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Dial(MOUTH, &[k(0.13, 0.0, 0.0, 0.0), hit(0.22, 1.2, 0.0, 0.0), k(0.38, 0.9, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
];

/// 맞은 쪽에서 밀려난 연기처럼 길게 늘어졌다가 다시 뭉친다.
const FOG_FLINCH: &[Track] = &[
    Size("Root", &[k(0.0, 1.0, 1.0, 1.0), pop(0.10, 0.80, 0.90, 1.28), k(0.24, 1.10, 1.06, 0.88), k(0.4, 1.0, 1.0, 1.0)]),
    Shift("Root", &[k(0.0, 0.0, 0.0, 0.0), pop(0.10, 0.0, 0.0, 0.18), k(0.4, 0.0, 0.0, 0.0)]),
    Turn("QuillA", &[k(0.0, 0.0, 0.0, 0.0), pop(0.10, 26.0, 0.0, 0.0), k(0.4, 0.0, 0.0, 0.0)]),
    Turn("QuillB", &[k(0.0, 0.0, 0.0, 0.0), pop(0.12, 22.0, 0.0, 0.0), k(0.4, 0.0, 0.0, 0.0)]),
    Turn("QuillC", &[k(0.0, 0.0, 0.0, 0.0), pop(0.14, 14.0, 0.0, 0.0), k(0.4, 0.0, 0.0, 0.0)]),
    Turn("Head", &[k(0.0, 0.0, 0.0, 0.0), pop(0.10, 0.0, 24.0, 10.0), k(0.4, 0.0, 0.0, 0.0)]),
    Dial(ANGER, &[k(0.0, 0.0, 0.0, 0.0), k(0.06, 0.8, 0.0, 0.0), k(0.4, 0.0, 0.0, 0.0)]),
];

fn fog(m: &Mood, h: &mut Hands) {
    if m.state == State::Sleep {
        // 가시를 눕히고 제 꼬리를 베고 잔다.
        let breath = 0.03 * m.wave(0.22, 0.0);
        h.size("Root", 0.98 + breath, 0.98 + breath, 0.98 + breath);
        h.shift("Root", 0.0, 0.08, 0.0);
        h.turn("Body", 0.0, -14.0, 6.0);
        h.turn("Head", -10.0, 26.0, 12.0);
        for (bone, back) in [("QuillA", 30.0), ("QuillB", 24.0), ("QuillC", 12.0)] {
            h.turn(bone, back + 90.0 * breath, 0.0, 0.0);
            h.size(bone, 0.9, 0.78, 0.86);
        }
        h.shift("Paw*", -0.04, 0.05, 0.12);
        h.size("Wisp*", 0.84, 0.9, 0.84);
        h.size("Tail1", 0.8, 0.9, 0.7);
        return lids(h, m, [1.0; 2]);
    }
    let (w, still) = (m.run, 1.0 - m.run);
    // 퍼졌다 모이는 안개처럼 숨 쉬고, 가시가 물결치며 쓸린다.
    let breath = m.wave(0.33, 0.0) * still;
    h.size("Body", 1.0 + 0.035 * breath, 1.0 - 0.04 * breath, 1.0 + 0.035 * breath);
    for (bone, late) in [("QuillA", 0.0), ("QuillB", 0.13), ("QuillC", 0.26)] {
        let rattle = (1.0 - ((m.clock % 4.7) - 1.0 - late).abs() / 0.35).max(0.0) * (m.clock * 58.0).sin() * still;
        h.turn(bone, 5.0 * m.wave(0.33, late) + 3.0 * rattle, 0.0, 2.5 * m.wave(0.5, late) + 2.5 * rattle);
    }
    // 고개를 낮게 두고 좌우를 훑는다.
    h.turn("Head", 0.0, 13.0 * m.wave(0.16, 0.0) * still * (1.0 - m.alert) + m.look.to_degrees() * 0.45, 6.0 * m.wave(0.16, 0.2) * still);
    h.turn("Wisp*", 0.0, 6.0 * m.wave(0.4, 0.0), 6.0 * m.wave(0.4, 0.25));
    h.turn("Tail1", 0.0, 18.0 * m.wave(0.4, 0.1), 0.0);
    h.turn("Tail2", 0.0, 26.0 * m.wave(0.4, 0.3), 0.0);

    // 뱀처럼 몸을 틀며 기고, 앞발이 번갈아 안개에서 나와 바닥을 끈다.
    let p = m.cycle(SLINK);
    let (wind, turn) = ((p * TAU).sin(), (p * TAU).cos());
    h.shift("Root", 0.07 * wind * w, 0.0, 0.0);
    h.turn("Body", -5.0 * w, 15.0 * turn * w, -6.0 * wind * w);
    h.turn("Head", 5.0 * w, -13.0 * turn * w, 4.0 * wind * w);
    let pull = (p * 2.0 * TAU).sin();
    h.size("Body", 1.0 - 0.03 * pull * w, 1.0 - 0.06 * w, 1.0 + 0.06 * pull * w);
    for (bone, late) in [("PawR", 0.0), ("PawL", 0.5)] {
        // 한 번 구불거리는 동안 두 번씩 디딘다.
        let (z, up) = step(p * 2.0 + late, 0.5, SLINK / 2.0);
        h.shift(bone, 0.0, 0.10 * up * w, (z * 0.75 - 0.04) * w);
        h.turn(bone, 26.0 * up * w, 0.0, 0.0);
    }
    h.turn("Tail1", 0.0, -30.0 * turn * w, 0.0);
    h.turn("QuillA", 6.0 * w, 0.0, 0.0);
    h.pose.dials[ANGER] = 0.2 * w;

    match m.state {
        State::Notice => h.play(FOG_NOTICE, m.since, 1.0),
        State::Attack => h.play(FOG_ATTACK, m.since, 1.0),
        State::Flinch => h.play(FOG_FLINCH, m.since, 1.0),
        State::Wake => {
            // 바닥에 깔린 안개가 뭉쳐 일어난다.
            let late = 1.0 - (m.since / 0.45).clamp(0.0, 1.0);
            h.size("Root", 1.0 + 0.3 * late, 1.0 - 0.6 * late, 1.0 + 0.3 * late);
        }
        State::Death => h.turn("QuillA", 30.0, 0.0, 0.0),
        _ => {}
    }
    // 한쪽 눈을 더 가늘게 떠 비웃는 것처럼 보인다.
    lids(h, m, [1.0, 0.82]);
}

fn fog_draw(s: &mut Stage, look: &Look, m: &Mood) {
    FOG_FACE.draw(s, look, gaze(m) * Vec2::new(1.0, 0.5));
    if matches!(m.state, State::Sleep | State::Death) {
        return;
    }
    // 발치에 깔리는 안개
    let thick = if m.state == State::Attack { 1.0 } else { 0.8 };
    for i in 0..6 {
        let p = (m.clock * 0.22 + random(m.seed + i)).fract();
        let a = i as f32 * TAU / 6.0 + p * 0.5;
        let at = look.model.transform_point3(Vec3::new(a.cos() * (0.55 + 0.25 * p), -0.34 + 0.10 * p, 0.1 + a.sin() * (0.5 + 0.25 * p)));
        fx::sprite(s.out, at, 0.55 + 0.25 * p, (hex(0xb8ccc4), thick * (p * PI).sin()), (11, random(m.seed + i), p * 0.6));
    }
}
