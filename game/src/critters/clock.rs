//! 태엽 탑의 정령. 불씨 다람쥐와 김 달팽이는 쫓아오고, 들불 염소와 용암 게는 순찰한다. 뼈의 이름과 자리는 `assets/critters/clock.py`에 있다.

use glam::{Mat3, Mat4, Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

use super::{Act, Coat, Flow, Mood, State, step};
use crate::fx;
use crate::models::{hex, random};
use crate::puppet::{Hands, Look, Stage, Sway, Track, Track::*, hit, k, pop};
use crate::render::{GLOW, Instance, SPIRIT};
use crate::shapes::Shape::{self, Ball, Cone, Ring};

pub static ACTS: [Act; 4] = [
    Act { sways: EMBER_SWAYS, pose: ember, draw: ember_face, coat: Coat { glow: 0.35, rim: 0.25, clear: 0.15, gloss: 0.1, flow: 0.35, kind: Flow::Fire }, burst: (4, 0xffb84a) },
    Act { sways: STEAM_SWAYS, pose: steam, draw: steam_face, coat: Coat { glow: 0.07, rim: 0.13, clear: 0.07, gloss: 0.0, flow: 0.2, kind: Flow::Smoke }, burst: (11, 0xffe0d0) },
    Act { sways: GOAT_SWAYS, pose: goat, draw: goat_face, coat: Coat { glow: 0.4, rim: 0.07, clear: 0.0, gloss: 0.0, flow: 0.27, kind: Flow::Fire }, burst: (4, 0xff5a2a) },
    Act { sways: CRAB_SWAYS, pose: crab, draw: crab_face, coat: Coat { glow: 0.3, rim: 0.07, clear: 0.0, gloss: 0.13, flow: 0.13, kind: Flow::Fire }, burst: (4, 0xff7a2a) },
];

// ---- 낯. 반쯤 내린 눈꺼풀과 짙은 속눈썹, 가는 눈썹과 입을 얼굴이 되는 공의 겉에 붙인다.

/// 표정을 담는 `dials`의 자리. 놀라 뜬 정도, 성난 정도, 벌린 입, 질끈 감은 정도다.
const WIDE: usize = 0;
const MAD: usize = 1;
const OPEN: usize = 2;
const WINCE: usize = 3;

struct Face {
    bone: &'static str,
    /// 얼굴이 되는 공의 자리와 지름. `clock.py`의 `*_FACE`와 같다.
    ball: [[f32; 3]; 2],
    /// 눈의 자리(x, y)와, 너비, 높이, 두께의 반.
    eye: [f32; 2],
    size: [f32; 3],
    /// 눈꼬리가 올라간 각도.
    slant: f32,
    /// 눈알 위에서 윗눈꺼풀과 아랫눈꺼풀이 멈추는 각도. 0이 한가운데다.
    lids: [f32; 2],
    white: u32,
    /// 홍채의 위쪽과, 더 밝은 아래쪽.
    iris: [u32; 2],
    lid: u32,
    line: u32,
    /// 어둠 속에서도 빛나는 눈.
    glow: bool,
    /// 눈썹이 눈에서 떨어진 높이, 안쪽으로 처진 각도, 굵기.
    brow: [f32; 3],
    nose: f32,
    /// 입의 높이, 너비의 반, 한쪽만 올라간 정도, 양 끝이 올라간 정도.
    mouth: [f32; 4],
    /// 송곳니가 난 자리(-1~1)와 크기.
    fang: [f32; 2],
    /// 늘 조금 벌린 입.
    parted: f32,
}

const FEEL_NOTICE: &[Track] = &[
    Dial(WIDE, &[k(0.0, 0.0, 0.0, 0.0), pop(0.12, 1.0, 0.0, 0.0), k(0.38, 1.0, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Dial(OPEN, &[k(0.0, 0.0, 0.0, 0.0), pop(0.14, 0.45, 0.0, 0.0), k(0.36, 0.35, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
];
const FEEL_ATTACK: &[Track] = &[
    Dial(MAD, &[k(0.0, 0.0, 0.0, 0.0), k(0.08, 1.0, 0.0, 0.0), k(0.42, 1.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Dial(OPEN, &[k(0.0, 0.0, 0.0, 0.0), k(0.10, 0.2, 0.0, 0.0), hit(0.20, 1.0, 0.0, 0.0), k(0.36, 0.8, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
];
const FEEL_FLINCH: &[Track] = &[
    Dial(WINCE, &[k(0.0, 1.0, 0.0, 0.0), k(0.28, 1.0, 0.0, 0.0), k(0.4, 0.0, 0.0, 0.0)]),
    Dial(OPEN, &[k(0.0, 0.0, 0.0, 0.0), pop(0.08, 0.5, 0.0, 0.0), k(0.4, 0.0, 0.0, 0.0)]),
];

/// 상태마다의 표정. 자세와 함께 섞이므로 `dials`에 담는다.
fn feel(m: &Mood, h: &mut Hands) {
    match m.state {
        State::Notice => h.play(FEEL_NOTICE, m.since, 1.0),
        State::Attack => h.play(FEEL_ATTACK, m.since, 1.0),
        State::Flinch => h.play(FEEL_FLINCH, m.since, 1.0),
        State::Run => h.pose.dials[MAD] = 0.35 * m.run,
        _ => {}
    }
}

/// `y`축이 `way`를 보게 돌린다. 공의 극이 앞을 보아야 둥근 테가 매끈하다.
fn toward(way: Vec3) -> Mat4 {
    Mat4::from_quat(Quat::from_rotation_arc(Vec3::Y, way.normalize()))
}

impl Face {
    /// 앞에서 (x, y)를 볼 때 얼굴 겉의 점과 그 법선.
    fn skin(&self, x: f32, y: f32) -> (Vec3, Vec3) {
        let (at, r) = (Vec3::from(self.ball[0]), Vec3::from(self.ball[1]) / 2.0);
        let d = Vec2::new(x - at.x, y - at.y) / r.truncate();
        let q = Vec3::new(d.x, d.y, -(1.0 - d.length_squared()).max(0.02).sqrt());
        (at + q * r, (q / r).normalize())
    }

    /// 얼굴을 따라 휘는 선. `path`는 0~1을 받고, 양 끝으로 갈수록 가늘다. `lift`만큼 겉에서 띄운다.
    fn stroke(&self, put: &mut impl FnMut(Shape, Mat4, u32), n: u32, (thick, lift): (f32, f32), color: u32, path: impl Fn(f32) -> Vec2) {
        let spot = |t: f32| {
            let p = path(t);
            let (at, normal) = self.skin(p.x, p.y);
            (at + normal * lift, normal)
        };
        for i in 0..n {
            let ((a, _), (b, _)) = (spot(i as f32 / n as f32), spot((i + 1) as f32 / n as f32));
            let t = (i as f32 + 0.5) / n as f32;
            let along = (b - a).normalize();
            let up = along.cross(spot(t).1).normalize();
            let turn = Quat::from_mat3(&Mat3::from_cols(along, up, along.cross(up)));
            let fine = thick * (1.0 - 0.75 * (2.0 * t - 1.0).powi(2));
            put(Ball, Mat4::from_scale_rotation_translation(Vec3::new(a.distance(b) * 1.55, fine, fine), turn, (a + b) / 2.0), color);
        }
    }

    fn draw(&self, s: &mut Stage, look: &Look, m: &Mood, coat: Coat) {
        let [wide, mad, open, wince] = [WIDE, MAD, OPEN, WINCE].map(|n| look.dials[n].clamp(0.0, 1.2));
        let form = Coat { flow: 0.0, ..coat }.form(0);
        look.on(s, self.bone, |rig| {
            let mut put = |shape: Shape, model: Mat4, color: u32| {
                let glow = self.glow && (color == self.white || self.iris.contains(&color));
                rig.out.push(Instance { model, color: hex(color).extend(1.0), material: if glow { GLOW } else { SPIRIT }, shape: shape as u32, bones: 0, form: if glow { 0 } else { form } });
            };
            for side in [1.0, -1.0] {
                self.eye(&mut put, side, m, [wide, mad, wince]);
            }

            // 코는 작은 그늘 하나다.
            self.stroke(&mut put, 2, (0.030, 0.004), self.line, |t| Vec2::new((t - 0.5) * 0.07, self.nose - 0.012 * (1.0 - (2.0 * t - 1.0).powi(2))));

            let [y, half, smirk, bend] = self.mouth;
            let half = half * (1.0 - 0.2 * open);
            let lips = |t: f32| {
                let u = 2.0 * t - 1.0;
                Vec2::new(u * half, y + smirk * u + bend * u * u + 0.02 * open)
            };
            let open = self.parted.max(open);
            if open > 0.05 && m.state != State::Sleep {
                let drop = 0.17 * open;
                let (at, normal) = self.skin(0.0, y - drop * 0.38);
                let hole = Mat4::from_translation(at - normal * 0.012) * toward(normal);
                // 극이 앞을 보므로 z가 위아래다.
                put(Ball, hole * Mat4::from_scale(Vec3::new(half * 1.5, 0.05, drop)), 0x4a1424);
                put(Ball, hole * Mat4::from_translation(Vec3::new(0.0, 0.008, drop * 0.22)) * Mat4::from_scale(Vec3::new(half * 0.95, 0.05, drop * 0.5)), 0xe8707c);
            }
            self.stroke(&mut put, 7, (0.034, 0.002), self.line, lips);
            if self.fang[1] > 0.0 && m.state != State::Sleep {
                let p = lips(self.fang[0] * 0.5 + 0.5);
                let long = self.fang[1] * (1.0 + 0.5 * open);
                let (at, normal) = self.skin(p.x, p.y - long * 0.45);
                put(Cone, Mat4::from_translation(at + normal * 0.006) * Mat4::from_rotation_x(PI) * Mat4::from_scale(Vec3::new(long * 0.62, long, 0.035)), 0xfff6e4);
            }
        });
    }

    /// 눈 하나. 지름이 같은 공을 조금 비껴 겹치면 그 사이가 평평하게 잘리므로, 그것이 눈꺼풀이 된다.
    fn eye(&self, put: &mut impl FnMut(Shape, Mat4, u32), side: f32, m: &Mood, [wide, mad, wince]: [f32; 3]) {
        let (at, normal) = self.skin(side * self.eye[0], self.eye[1]);
        let size = Vec3::from(self.size) * Vec3::new(1.0 + 0.05 * wide, 1.0 + 0.12 * wide, 1.0);
        let turn = Quat::from_rotation_y((-normal.x).atan2(-normal.z)) * Quat::from_rotation_x(normal.y.asin()) * Quat::from_rotation_z(side * self.slant.to_radians());
        let base = Mat4::from_scale_rotation_translation(size, turn, at - normal * size.z * 0.35);

        let shut = m.shut();
        let low = self.lids[1] - 10.0 * wide + 9.0 * mad;
        let low = low + (-6.0 - low) * wince;
        let up = (self.lids[0] + 30.0 * wide - 12.0 * mad).max(low + 14.0);
        let up = up + (low - up) * shut;
        let edge = |deg: f32| {
            let (sin, cos) = deg.to_radians().sin_cos();
            Vec3::new(0.0, cos, sin)
        };
        let globe = toward(Vec3::NEG_Z) * Mat4::from_scale(Vec3::splat(2.0));
        put(Ball, base * globe, self.white);
        put(Ball, base * Mat4::from_translation(edge(up) * LID) * globe, self.lid);
        put(Ball, base * Mat4::from_translation(edge(low) * -BAG) * globe, self.lid);
        // 눈꺼풀이 잘린 자리를 고리로 두른다. 눈꼬리 쪽으로 밀면 눈머리에서 가늘어진다.
        let mut line = |deg: f32, off: f32, out: f32, wide: f32, thick: f32| {
            let ring = Mat4::from_translation(edge(deg) * off + Vec3::X * side * out) * Mat4::from_rotation_x(deg.to_radians());
            put(Ring, base * ring * Mat4::from_scale(Vec3::new(wide / 0.42, thick / 0.16 / size.y, wide / 0.42)), self.line);
        };
        line(up, LID / 2.0, 0.07, 0.97, 0.052);
        line(low, -BAG / 2.0, 0.05, 0.92, 0.018);
        line(up + 26.0, LID / 2.0, 0.04, 0.97, 0.013);
        // 눈꼬리에서 살짝 뻗친 속눈썹
        let tip = |y: f32, lean: f32, long: f32| {
            let foot = Vec3::new(side * 1.02, y, 0.0) * size + Vec3::Z * size.z * 0.1;
            let turn = Mat4::from_rotation_z(side * lean.to_radians());
            Mat4::from_rotation_translation(Quat::IDENTITY, foot) * turn * Mat4::from_translation(Vec3::X * side * long * 0.32) * Mat4::from_scale(Vec3::new(long, 0.036, 0.05))
        };
        let plain = Mat4::from_rotation_translation(turn, at - normal * size.z * 0.35);
        let droop = 30.0 * shut * (1.0 - wince);
        put(Ball, plain * tip(0.03, 32.0 - droop, 0.12), self.line);
        put(Ball, plain * tip(0.12, 52.0 - droop, 0.075), self.line);

        if shut < 0.9 {
            let gaze = Vec3::new(-m.look * 0.42, 0.04 + 0.05 * m.wave(0.13, 0.0), 0.0);
            // 눈알 위에 얇게 덮인 둥근 조각. `wide`는 눈알의 반지름에 견준 너비와 높이의 반, `lift`는 두께다.
            let mut patch = |off: Vec2, wide: Vec2, lift: f32, color: u32| {
                let p = gaze + off.extend(0.0);
                let way = Vec3::new(p.x, p.y, -(1.0 - p.length_squared()).max(0.1).sqrt());
                let h = (1.0 - wide.y * wide.y).sqrt();
                let deep = ((1.0 + lift).powi(2) - 1.0) / (2.0 * (1.0 + lift - h));
                let r = 1.0 + lift - deep;
                put(Ball, base * Mat4::from_translation(way * deep) * toward(way) * Mat4::from_scale(Vec3::new(wide.x / wide.y, 1.0, 1.0) * 2.0 * r), color);
            };
            let small = 1.0 - 0.14 * wide;
            let round = Vec2::new(size.y / size.x, 1.0) * 0.62 * small;
            patch(Vec2::ZERO, round * 1.10, 0.10, self.line);
            patch(Vec2::ZERO, round, 0.125, self.iris[0]);
            patch(Vec2::new(0.0, -0.20), round * Vec2::new(0.78, 0.62), 0.145, self.iris[1]);
            patch(Vec2::ZERO, round * Vec2::new(0.30, 0.62), 0.165, self.line);
            patch(Vec2::new(0.13, 0.12), round * 0.24, 0.185, 0xffffff);
        }

        // 눈썹. 안쪽이 얇게 처지고, 성나면 내려온다.
        let [rise, lean, thick] = self.brow;
        let frown = mad.max(wince * 0.8);
        let (rise, lean) = (rise + 0.045 * wide - 0.04 * frown, lean + 16.0 * frown - 6.0 * wide);
        self.stroke(put, 4, (thick, 0.004), self.line, |t| {
            let x = (t - 0.45) * size.x * 2.0;
            Vec2::new(side * (self.eye[0] + x), self.eye[1] + rise + x * lean.to_radians().tan() + 0.035 * (1.0 - (2.0 * t - 1.0).powi(2)))
        });
    }
}

/// 눈꺼풀을 비낀 거리. 눈알의 반지름을 1로 잰다.
const LID: f32 = 0.26;
const BAG: f32 = 0.12;

/// 몸에서 떨어져 나와 위로 오르는 것의 때(0~1), 옆으로 밀리는 정도(-0.5~0.5), 무늬의 씨앗.
fn rising(m: &Mood, n: u32, beat: f32) -> (f32, f32, u32) {
    let turn = m.clock * beat + random(m.seed + n * 7);
    (turn.fract(), random(m.seed + n + turn as u32 * 5) - 0.5, m.seed + n)
}

// ---- 불씨. 제 꼬리로 몸을 데우는 다람쥐다. 등을 굽혔다 펴며 달리고, 돌아서며 꼬리로 친다.

const EMBER_SWAYS: &[Sway] = &[
    Sway { bone: "EarR", tip: [0.05, 0.22, 0.0], stiff: 160.0, damp: 9.0, most: 22.0 },
    Sway { bone: "EarL", tip: [-0.05, 0.22, 0.0], stiff: 145.0, damp: 9.0, most: 22.0 },
    Sway { bone: "Tail2", tip: [0.04, 0.38, -0.07], stiff: 120.0, damp: 11.0, most: 11.0 },
    Sway { bone: "Tail3", tip: [-0.1, 0.34, -0.1], stiff: 80.0, damp: 7.0, most: 16.0 },
    Sway { bone: "Tail4", tip: [-0.2, 0.12, -0.05], stiff: 60.0, damp: 5.0, most: 30.0 },
];

/// 한 번 뛰어 나아가는 거리(m)와, 발이 바닥에 붙어 있는 몫.
const BOUND: f32 = 1.3;
const GRIP: f32 = 0.42;

/// 뒷다리로 벌떡 서서 귀를 세우고, 꼬리를 병 솔처럼 부풀린다.
const EMBER_NOTICE: &[Track] = &[
    Shift("Root", &[k(0.0, 0.0, 0.0, 0.0), k(0.07, 0.0, -0.02, 0.0), k(0.2, 0.0, 0.16, 0.03), hit(0.32, 0.0, 0.0, 0.0)]),
    Size("Root", &[k(0.0, 1.0, 1.0, 1.0), k(0.07, 1.12, 0.82, 1.12), pop(0.2, 0.90, 1.16, 0.90), k(0.32, 0.95, 1.06, 0.95), k(0.5, 1.0, 1.0, 1.0)]),
    Turn("Arm*", &[k(0.0, 0.0, 0.0, 0.0), pop(0.18, 46.0, 0.0, 18.0), k(0.38, 40.0, 0.0, 14.0), k(0.5, 0.0, 0.0, 0.0)]),
    Size("Ear*", &[k(0.0, 1.0, 1.0, 1.0), pop(0.16, 1.0, 1.18, 1.0), k(0.38, 1.0, 1.14, 1.0), k(0.5, 1.0, 1.0, 1.0)]),
    Size("Tail2", &[k(0.0, 1.0, 1.0, 1.0), pop(0.16, 1.18, 1.06, 1.18), k(0.36, 1.16, 1.05, 1.16), k(0.5, 1.0, 1.0, 1.0)]),
];

/// 휙 돌아서며 꼬리로 후려치고 돌아온다.
const EMBER_ATTACK: &[Track] = &[
    Turn("Root", &[k(0.0, 0.0, 0.0, 0.0), k(0.08, 0.0, -20.0, 0.0), k(0.24, 0.0, 88.0, 0.0), k(0.30, 0.0, 86.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Size("Root", &[k(0.0, 1.0, 1.0, 1.0), k(0.10, 1.08, 0.86, 1.08), k(0.28, 0.98, 1.04, 0.98), pop(0.6, 1.0, 1.0, 1.0)]),
    Shift("Root", &[k(0.0, 0.0, 0.0, 0.0), k(0.10, 0.0, 0.0, 0.05), k(0.28, 0.0, 0.10, -0.14), k(0.52, 0.0, 0.0, 0.0)]),
    Turn("Body", &[k(0.0, 0.0, 0.0, 0.0), k(0.24, -14.0, 0.0, 0.0), k(0.40, -10.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Tail1", &[k(0.0, 0.0, 0.0, 0.0), k(0.22, 20.0, 0.0, -10.0), k(0.36, 8.0, 0.0, -4.0), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Arm*", &[k(0.0, 0.0, 0.0, 0.0), k(0.26, 20.0, 0.0, 60.0), k(0.40, 20.0, 0.0, 50.0), k(0.6, 0.0, 0.0, 0.0)]),
];

/// 두 손으로 낯을 가리고 뒤로 엉덩방아를 찧는다.
const EMBER_FLINCH: &[Track] = &[
    Shift("Root", &[k(0.0, 0.0, 0.0, 0.0), pop(0.12, 0.0, 0.05, 0.18), k(0.4, 0.0, 0.0, 0.0)]),
    Turn("Body", &[k(0.0, 0.0, 0.0, 0.0), pop(0.12, 15.0, 0.0, 0.0), hit(0.22, 12.0, 0.0, 0.0), k(0.4, 0.0, 0.0, 0.0)]),
    Turn("Head", &[k(0.0, 0.0, 0.0, 0.0), pop(0.12, -16.0, 0.0, 10.0), k(0.4, 0.0, 0.0, 0.0)]),
    Turn("Arm*", &[k(0.0, 0.0, 0.0, 0.0), pop(0.1, 62.0, 0.0, 6.0), k(0.24, 58.0, 0.0, 4.0), k(0.4, 0.0, 0.0, 0.0)]),
    Size("Ear*", &[k(0.0, 1.0, 1.0, 1.0), k(0.08, 1.05, 0.6, 1.0), k(0.24, 1.0, 0.7, 1.0), k(0.4, 1.0, 1.0, 1.0)]),
];

/// 몸을 부르르 턴다.
const EMBER_WAKE: &[Track] = &[
    Turn("Head", &[k(0.1, 0.0, 0.0, 0.0), k(0.17, 0.0, 0.0, 14.0), k(0.25, 0.0, 0.0, -13.0), k(0.33, 0.0, 0.0, 9.0), k(0.41, 0.0, 0.0, -5.0), k(0.5, 0.0, 0.0, 0.0)]),
    Turn("Body", &[k(0.1, 0.0, 0.0, 0.0), k(0.2, 0.0, 12.0, 0.0), k(0.3, 0.0, -11.0, 0.0), k(0.4, 0.0, 6.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Turn("Tail2", &[k(0.0, 20.0, 0.0, 0.0), pop(0.4, 0.0, 0.0, 0.0)]),
];

fn ember(m: &Mood, h: &mut Hands) {
    if m.state == State::Sleep {
        // 꼬리를 눕혀 앞으로 두르고 잔다.
        let breath = 0.03 * m.wave(0.26, 0.0);
        h.size("Root", 0.95 + breath, 0.93 - breath, 0.93 + breath);
        h.shift("Root", 0.0, 0.03, 0.0);
        h.turn("Head", -13.0, 0.0, 7.0);
        // 꼬리는 길어서 한꺼번에 접으면 휙 지나간다.
        let curl = (m.since / 0.6).min(1.0);
        let curl = curl * curl * (3.0 - 2.0 * curl);
        h.turn("Tail1", 0.0, 0.0, 84.0 * curl);
        h.size("Tail1", 0.80, 0.90, 0.85);
        h.turn("Tail2", -46.0 * curl, 0.0, 0.0);
        h.turn("Tail3", (-58.0 + 60.0 * breath) * curl, 0.0, 0.0);
        h.turn("Tail4", -50.0 * curl, 0.0, 0.0);
        h.size("Ear*", 1.0, 0.85, 1.0);
        h.turn("Arm*", 14.0, 0.0, 0.0);
        return;
    }
    let still = 1.0 - m.run;
    let breath = 0.02 * m.wave(0.7, 0.0) * still;
    h.size("Root", 1.0 - breath * 0.5, 1.0 + breath, 1.0 - breath * 0.5);
    // 이따금 두 손을 비벼 불을 쬔다.
    let rub = (1.0 - ((m.clock % 4.6) - 1.0).abs() / 0.8).clamp(0.0, 1.0).sqrt() * still;
    h.turn("Head", 2.0 * breath - 7.0 * rub, m.look.to_degrees() * 0.35, 4.0 * m.wave(0.11, 0.0) * still);
    h.turn("Arm*", 14.0 * rub, 0.0, 0.0);
    h.shift("ArmR", 0.0, 0.035 * rub * m.wave(3.2, 0.0), 0.0);
    h.shift("ArmL", 0.0, -0.035 * rub * m.wave(3.2, 0.0), 0.0);
    // 귀는 따로따로 쫑긋거린다.
    for (ear, late) in [("EarR", 0.0), ("EarL", 0.37)] {
        h.turn(ear, 0.0, 0.0, 12.0 * m.wave(0.31, late).powi(9) * still);
    }
    // 꼬리는 밑동에서 끝으로 물결이 넘어간다.
    for (n, bone) in ["Tail1", "Tail2", "Tail3", "Tail4"].into_iter().enumerate() {
        let late = n as f32 * 0.16;
        h.turn(bone, 3.0 * m.wave(0.9, late), 0.0, (4.0 + 2.0 * n as f32) * m.wave(0.45, late));
    }

    // 앞손이 먼저 닿고 뒷발이 따라붙는다.
    let (p, w) = (m.cycle(BOUND), m.run);
    let (hind, high) = step(p, GRIP, BOUND);
    let (_, fore) = step(p + 0.35, GRIP, BOUND);
    let air = (p * TAU).sin();
    h.shift("Root", 0.0, 0.24 * high * w, 0.0);
    h.size("Root", 1.0 - 0.05 * high * w, 1.0 - 0.10 * (1.0 - high) * w + 0.04 * high * w, 1.0 + (0.16 * high - 0.06) * w);
    h.turn("Body", -13.0 * air * w - 5.0 * w, 0.0, -4.0 * m.turn.clamp(-3.0, 3.0));
    h.turn("Head", 11.0 * air * w + 4.0 * w, 0.0, 0.0);
    h.turn("Arm*", (62.0 * fore - 16.0) * w, 0.0, 4.0 * w);
    h.shift("Leg*", 0.0, 0.0, hind * 0.75 * w);
    h.turn("Leg*", -34.0 * high * w, 0.0, 0.0);
    h.turn("Tail1", (10.0 * air - 2.0) * w, 0.0, 0.0);
    h.turn("Tail3", -12.0 * air * w, 0.0, 0.0);

    match m.state {
        State::Notice => h.play(EMBER_NOTICE, m.since, 1.0),
        State::Attack => h.play(EMBER_ATTACK, m.since, 1.0),
        State::Flinch => h.play(EMBER_FLINCH, m.since, 1.0),
        State::Wake => h.play(EMBER_WAKE, m.since, 1.0),
        State::Death => h.turn("Tail1", 40.0, 0.0, 0.0),
        _ => {}
    }
    feel(m, h);
}

const EMBER_FACE: Face = Face {
    bone: "Head",
    ball: [[0.0, 0.12, -0.10], [1.12, 0.84, 0.90]],
    eye: [0.225, 0.13],
    size: [0.150, 0.150, 0.075],
    slant: 7.0,
    lids: [20.0, -48.0],
    white: 0xfffaf0,
    iris: [0xb8641c, 0xffc24a],
    lid: 0xf5b56e,
    line: 0x4a2018,
    glow: false,
    brow: [0.185, 8.0, 0.030],
    nose: -0.015,
    mouth: [-0.100, 0.105, 0.014, 0.022],
    fang: [-0.05, 0.045],
    parted: 0.32,
};

fn ember_face(s: &mut Stage, look: &Look, m: &Mood) {
    EMBER_FACE.draw(s, look, m, ACTS[0].coat);
    if matches!(m.state, State::Sleep | State::Death) {
        return;
    }
    // 꼬리 끝에서 불티가 오른다.
    let tail = look.spot("Tail4", Vec3::new(0.10, 0.92, 0.26));
    fx::sprite(s.out, look.spot("Tail3", Vec3::new(0.18, 0.44, 0.48)), 1.1, (hex(0xffa040), 0.22 + 0.05 * m.wave(1.7, 0.0)), (0, 0.0, 0.0));
    for n in 0..4 {
        let (p, side, seed) = rising(m, n, 0.7);
        fx::sprite(s.out, tail + Vec3::new(side * 0.3, 0.45 * p - 0.1, side * 0.2), 0.16 * (1.0 - 0.6 * p), (hex(0xffc060), (1.0 - p) * (p * 8.0).min(1.0)), (4, random(seed), 0.0));
    }
}

// ---- 김. 구름을 등에 진 달팽이다. 발을 물결치며 미끄러지고, 굴뚝의 김으로 떠민다.

const STEAM_SWAYS: &[Sway] = &[
    Sway { bone: "Shell", tip: [0.0, 0.5, 0.0], stiff: 130.0, damp: 7.0, most: 13.0 },
    Sway { bone: "Top", tip: [0.0, 0.4, 0.0], stiff: 90.0, damp: 5.0, most: 16.0 },
    Sway { bone: "StalkR", tip: [0.06, 0.25, -0.08], stiff: 90.0, damp: 5.0, most: 28.0 },
    Sway { bone: "StalkL", tip: [-0.06, 0.25, -0.08], stiff: 80.0, damp: 5.0, most: 28.0 },
    Sway { bone: "Tail", tip: [0.0, 0.0, 0.4], stiff: 90.0, damp: 7.0, most: 20.0 },
];

/// 한 번 늘었다 줄며 나아가는 거리(m).
const GLIDE: f32 = 1.1;

/// 주전자가 끓듯 껍데기가 들썩이고 더듬이가 곧게 선다.
const STEAM_NOTICE: &[Track] = &[
    Size("Shell", &[k(0.0, 1.0, 1.0, 1.0), k(0.08, 1.06, 0.88, 1.06), pop(0.2, 1.08, 1.14, 1.08), k(0.3, 1.0, 0.97, 1.0), pop(0.4, 1.04, 1.08, 1.04), k(0.5, 1.0, 1.0, 1.0)]),
    Shift("Top", &[k(0.08, 0.0, 0.0, 0.0), pop(0.18, 0.0, 0.10, 0.0), k(0.28, 0.0, 0.0, 0.0), pop(0.36, 0.0, 0.06, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Size("Stalk*", &[k(0.0, 1.0, 1.0, 1.0), k(0.07, 1.1, 0.5, 1.1), pop(0.2, 0.9, 1.4, 0.9), k(0.36, 0.9, 1.35, 0.9), k(0.5, 1.0, 1.0, 1.0)]),
    Turn("Head", &[k(0.0, 0.0, 0.0, 0.0), k(0.07, -8.0, 0.0, 0.0), pop(0.2, 13.0, 0.0, 0.0), k(0.36, 10.0, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
];

/// 껍데기를 움츠려 김을 모았다가 온몸으로 훅 내뿜는다.
const STEAM_ATTACK: &[Track] = &[
    Size("Shell", &[k(0.0, 1.0, 1.0, 1.0), k(0.12, 1.12, 1.10, 1.08), hit(0.20, 0.84, 0.86, 0.90), k(0.34, 0.90, 0.92, 0.94), pop(0.6, 1.0, 1.0, 1.0)]),
    Shift("Head", &[k(0.0, 0.0, 0.0, 0.0), k(0.12, 0.0, 0.04, 0.12), hit(0.20, 0.0, 0.0, -0.14), k(0.36, 0.0, 0.0, -0.10), k(0.6, 0.0, 0.0, 0.0)]),
    Size("Head", &[k(0.0, 1.0, 1.0, 1.0), k(0.12, 1.10, 1.06, 0.92), hit(0.20, 0.94, 0.94, 1.12), k(0.6, 1.0, 1.0, 1.0)]),
    Turn("Shell", &[k(0.0, 0.0, 0.0, 0.0), k(0.12, 12.0, 0.0, 0.0), hit(0.20, -20.0, 0.0, 0.0), k(0.36, -14.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Stalk*", &[k(0.0, 0.0, 0.0, 0.0), k(0.12, -14.0, 0.0, 0.0), hit(0.20, 34.0, 0.0, 14.0), k(0.6, 0.0, 0.0, 0.0)]),
];

/// 껍데기 속으로 목을 쏙 감춘다.
const STEAM_FLINCH: &[Track] = &[
    Shift("Head", &[k(0.0, 0.0, 0.0, 0.0), pop(0.10, 0.0, -0.02, 0.20), k(0.24, 0.0, -0.02, 0.18), k(0.4, 0.0, 0.0, 0.0)]),
    Size("Head", &[k(0.0, 1.0, 1.0, 1.0), k(0.10, 0.88, 0.84, 0.90), k(0.24, 0.90, 0.86, 0.90), k(0.4, 1.0, 1.0, 1.0)]),
    Size("Stalk*", &[k(0.0, 1.0, 1.0, 1.0), k(0.08, 0.8, 0.5, 0.8), k(0.26, 0.8, 0.55, 0.8), pop(0.4, 1.0, 1.0, 1.0)]),
    Turn("Shell", &[k(0.0, 0.0, 0.0, 0.0), k(0.08, 0.0, 0.0, 11.0), k(0.18, 0.0, 0.0, -9.0), k(0.28, 0.0, 0.0, 5.0), k(0.4, 0.0, 0.0, 0.0)]),
    Shift("Root", &[k(0.0, 0.0, 0.0, 0.0), pop(0.12, 0.0, 0.0, 0.14), k(0.4, 0.0, 0.0, 0.0)]),
];

/// 껍데기가 먼저 부풀고, 머리와 더듬이가 차례로 나온다.
const STEAM_WAKE: &[Track] = &[
    Shift("Head", &[k(0.0, 0.0, -0.04, 0.22), k(0.2, 0.0, -0.04, 0.22), pop(0.42, 0.0, 0.0, 0.0)]),
    Size("Stalk*", &[k(0.0, 0.5, 0.4, 0.5), k(0.3, 0.5, 0.4, 0.5), pop(0.5, 1.0, 1.0, 1.0)]),
    Size("Shell", &[k(0.0, 0.8, 0.8, 0.8), pop(0.26, 1.0, 1.0, 1.0)]),
];

fn steam(m: &Mood, h: &mut Hands) {
    if m.state == State::Sleep {
        // 머리를 껍데기 밑에 묻고, 뭉치가 차례로 부푼다.
        h.size("Root", 0.93, 0.93, 0.93);
        h.shift("Root", 0.0, 0.03, 0.02);
        h.shift("Head", 0.0, -0.05, 0.12);
        h.turn("Head", -9.0, 0.0, -8.0);
        h.size("Stalk*", 1.0, 0.55, 1.0);
        h.turn("Stalk*", 30.0, 0.0, 20.0);
        h.shift("Tail", 0.0, 0.06, -0.14);
        h.turn("Tail", -24.0, 0.0, 0.0);
        let puff = |late| 1.0 + 0.045 * m.wave(0.24, late);
        h.size("Shell", puff(0.0), puff(0.05), puff(0.0));
        h.size("Top", puff(0.2), puff(0.2), puff(0.2));
        return;
    }
    let still = 1.0 - m.run;
    // 덩이마다 때를 달리해 부글거린다.
    for (bone, late, deep) in [("Shell", 0.0, 0.02), ("PuffR", 0.3, 0.05), ("PuffL", 0.62, 0.05), ("Top", 0.45, 0.06)] {
        let puff = 1.0 + deep * m.wave(0.55 + 0.5 * m.run, late);
        h.size(bone, puff, puff, puff);
    }
    h.turn("Head", 3.0 * m.wave(0.21, 0.1) * still, m.look.to_degrees() * 0.45, 5.0 * m.wave(0.16, 0.0) * still);
    // 더듬이는 서로 다른 곳을 살핀다.
    for (stalk, bud, late) in [("StalkR", "BudR", 0.0), ("StalkL", "BudL", 0.41)] {
        h.turn(stalk, 9.0 * m.wave(0.33, late), 0.0, 9.0 * m.wave(0.23, late));
        h.turn(bud, 12.0 * m.wave(0.33, late + 0.15), 0.0, 0.0);
    }

    // 늘었다 줄었다 한다. 껍데기는 한 박자 늦게 끌려온다.
    let (p, w) = (m.cycle(GLIDE), m.run);
    let (reach, haul) = ((p * TAU).sin(), ((p - 0.18) * TAU).sin());
    h.size("Root", 1.0 - 0.05 * reach * w, 1.0 - 0.06 * reach * w, 1.0 + 0.13 * reach * w);
    h.shift("Head", 0.0, -0.02 * reach * w, -0.09 * reach * w);
    h.turn("Head", -5.0 * w - 4.0 * reach * w, 0.0, 0.0);
    h.shift("Shell", 0.0, 0.05 * haul.max(0.0) * w, -0.06 * haul * w);
    h.turn("Shell", 8.0 * w - 7.0 * haul * w, 0.0, 5.0 * ((p * 0.5) * TAU).sin() * w - 4.0 * m.turn.clamp(-3.0, 3.0));
    h.turn("Stalk*", 20.0 * w, 0.0, 0.0);
    h.turn("Tail", 0.0, -5.0 * m.turn.clamp(-3.0, 3.0), 0.0);

    match m.state {
        State::Notice => h.play(STEAM_NOTICE, m.since, 1.0),
        State::Attack => h.play(STEAM_ATTACK, m.since, 1.0),
        State::Flinch => h.play(STEAM_FLINCH, m.since, 1.0),
        State::Wake => h.play(STEAM_WAKE, m.since, 1.0),
        State::Death => h.size("Shell", 1.25, 1.1, 1.25),
        _ => {}
    }
    feel(m, h);
}

const STEAM_FACE: Face = Face {
    bone: "Head",
    ball: [[0.0, -0.10, -0.32], [0.90, 0.80, 0.72]],
    eye: [0.200, -0.045],
    size: [0.150, 0.150, 0.075],
    slant: -5.0,
    lids: [6.0, -46.0],
    white: 0xfffdf8,
    iris: [0x5d6cb4, 0xb4cdf6],
    lid: 0xdf9a9c,
    line: 0x4c2a3e,
    glow: false,
    brow: [0.155, -12.0, 0.022],
    nose: -0.185,
    mouth: [-0.265, 0.090, -0.010, 0.016],
    fang: [0.0, 0.0],
    parted: 0.0,
};

fn steam_face(s: &mut Stage, look: &Look, m: &Mood) {
    STEAM_FACE.draw(s, look, m, ACTS[1].coat);
    if matches!(m.state, State::Sleep | State::Death) {
        return;
    }
    let (white, top) = (hex(0xfff6f0), look.spot("Top", Vec3::new(0.0, 0.80, 0.20)));
    // 굴뚝에서 오르는 김. 놀라거나 달리면 세차다.
    let hot = if m.state == State::Notice { 1.0 } else { m.run * 0.6 };
    for n in 0..5 {
        let (p, side, seed) = rising(m, n, 0.55 + 0.4 * hot);
        let color = (white, 0.75 * (1.0 - p) * (p * 6.0).min(1.0));
        fx::sprite(s.out, top + Vec3::new(side * 0.3 * p, 0.55 * p * (1.0 + 0.4 * hot), side * 0.2 * p), 0.16 + 0.34 * p, color, (11, random(seed), p * 0.6));
    }
    if m.state == State::Attack && m.since > 0.16 {
        // 입에서 앞으로 뿜는 김
        let p = ((m.since - 0.16) / 0.40).min(1.0);
        let way = look.model.transform_vector3(Vec3::NEG_Z);
        let mouth = look.spot("Head", Vec3::new(0.0, -0.27, -0.68));
        for n in 0..6 {
            let far = p * (0.40 + 0.17 * n as f32);
            fx::sprite(s.out, mouth + way * far + Vec3::Y * 0.30 * p * (random(n) - 0.3), 0.26 + 0.60 * p, (white, 0.8 * (1.0 - p)), (11, random(n + 9), p * 0.6));
        }
    }
}

// ---- 들불. 뿔이 타오르는 염소다. 무릎을 높이 들고 뛰며, 뿔로 들이받는다.

const GOAT_SWAYS: &[Sway] = &[
    Sway { bone: "Crest", tip: [0.0, 0.5, 0.05], stiff: 110.0, damp: 7.0, most: 16.0 },
    Sway { bone: "Mane", tip: [0.0, 0.4, 0.2], stiff: 90.0, damp: 6.0, most: 18.0 },
    Sway { bone: "Tail", tip: [0.0, 0.2, 0.2], stiff: 80.0, damp: 5.0, most: 32.0 },
    Sway { bone: "Beard", tip: [0.0, -0.26, 0.0], stiff: 90.0, damp: 5.0, most: 24.0 },
    Sway { bone: "EarR", tip: [0.34, -0.06, 0.0], stiff: 130.0, damp: 7.0, most: 26.0 },
    Sway { bone: "EarL", tip: [-0.34, -0.06, 0.0], stiff: 118.0, damp: 7.0, most: 26.0 },
];

const TROT: f32 = 0.95;

/// 앞다리를 들고 일어서며 불을 치올린다.
const GOAT_NOTICE: &[Track] = &[
    Turn("Body", &[k(0.0, 0.0, 0.0, 0.0), k(0.08, -7.0, 0.0, 0.0), pop(0.22, 26.0, 0.0, 0.0), k(0.32, 22.0, 0.0, 0.0), hit(0.42, 0.0, 0.0, 0.0)]),
    Shift("Root", &[k(0.0, 0.0, 0.0, 0.0), pop(0.22, 0.0, 0.10, 0.06), k(0.32, 0.0, 0.08, 0.06), hit(0.42, 0.0, 0.0, 0.0)]),
    Turn("Head", &[k(0.0, 0.0, 0.0, 0.0), k(0.22, -12.0, 0.0, 0.0), k(0.32, -14.0, 0.0, 0.0), k(0.46, 0.0, 0.0, 0.0)]),
    Turn("Fore*", &[k(0.0, 0.0, 0.0, 0.0), pop(0.22, 58.0, 0.0, 0.0), k(0.32, 30.0, 0.0, 0.0), hit(0.42, 0.0, 0.0, 0.0)]),
    Turn("Hind*", &[k(0.0, 0.0, 0.0, 0.0), pop(0.22, -26.0, 0.0, 0.0), k(0.32, -22.0, 0.0, 0.0), hit(0.42, 0.0, 0.0, 0.0)]),
    Size("Crest", &[k(0.0, 1.0, 1.0, 1.0), pop(0.18, 1.15, 1.35, 1.15), k(0.36, 1.1, 1.25, 1.1), k(0.5, 1.0, 1.0, 1.0)]),
    Size("Mane", &[k(0.0, 1.0, 1.0, 1.0), pop(0.20, 1.1, 1.4, 1.1), k(0.38, 1.1, 1.3, 1.1), k(0.5, 1.0, 1.0, 1.0)]),
];

/// 고개를 숙여 뿔을 겨누고 들이받은 뒤 치켜든다.
const GOAT_ATTACK: &[Track] = &[
    Shift("Root", &[k(0.0, 0.0, 0.0, 0.0), k(0.12, 0.0, 0.0, 0.12), hit(0.24, 0.0, 0.04, -0.26), k(0.36, 0.0, 0.0, -0.20), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Head", &[k(0.0, 0.0, 0.0, 0.0), k(0.12, -30.0, 0.0, 0.0), hit(0.24, -36.0, 0.0, 0.0), k(0.40, 16.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Body", &[k(0.0, 0.0, 0.0, 0.0), k(0.12, 7.0, 0.0, 0.0), hit(0.24, -10.0, 0.0, 0.0), k(0.34, 6.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Fore*", &[k(0.0, 0.0, 0.0, 0.0), k(0.12, 24.0, 0.0, 0.0), hit(0.24, -22.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Hind*", &[k(0.0, 0.0, 0.0, 0.0), k(0.12, 14.0, 0.0, 0.0), hit(0.24, -32.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Size("Horn*", &[k(0.0, 1.0, 1.0, 1.0), hit(0.24, 1.1, 1.22, 1.1), k(0.34, 1.08, 1.15, 1.08), k(0.6, 1.0, 1.0, 1.0)]),
];

/// 뒤로 미끄러지며 고개를 홱 돌린다.
const GOAT_FLINCH: &[Track] = &[
    Shift("Root", &[k(0.0, 0.0, 0.0, 0.0), pop(0.12, 0.0, 0.0, 0.20), k(0.4, 0.0, 0.0, 0.0)]),
    Turn("Head", &[k(0.0, 0.0, 0.0, 0.0), pop(0.08, 14.0, 26.0, 16.0), k(0.18, 0.0, -18.0, -10.0), k(0.28, 0.0, 10.0, 5.0), k(0.4, 0.0, 0.0, 0.0)]),
    Turn("Fore*", &[k(0.0, 0.0, 0.0, 0.0), pop(0.10, 26.0, 0.0, 10.0), k(0.4, 0.0, 0.0, 0.0)]),
    Turn("Body", &[k(0.0, 0.0, 0.0, 0.0), k(0.10, 8.0, 0.0, -6.0), k(0.4, 0.0, 0.0, 0.0)]),
    Size("Crest", &[k(0.0, 1.0, 1.0, 1.0), k(0.08, 1.1, 0.55, 1.1), k(0.22, 1.05, 0.7, 1.05), pop(0.4, 1.0, 1.0, 1.0)]),
];

/// 꺼졌던 불이 뿔부터 다시 붙는다.
const GOAT_WAKE: &[Track] = &[
    Size("Horn*", &[k(0.0, 0.6, 0.4, 0.6), k(0.15, 0.6, 0.4, 0.6), pop(0.36, 1.0, 1.0, 1.0)]),
    Size("Crest", &[k(0.0, 0.6, 0.2, 0.6), k(0.22, 0.6, 0.2, 0.6), pop(0.44, 1.0, 1.0, 1.0)]),
    Size("Mane", &[k(0.0, 0.6, 0.2, 0.6), k(0.28, 0.6, 0.2, 0.6), pop(0.5, 1.0, 1.0, 1.0)]),
    Turn("Head", &[k(0.0, -24.0, 0.0, 0.0), k(0.2, -24.0, 0.0, 0.0), pop(0.44, 0.0, 0.0, 0.0)]),
];

fn goat(m: &Mood, h: &mut Hands) {
    let flick = |late: f32| 1.0 + 0.08 * m.wave(2.3, late) + 0.05 * m.wave(3.7, late * 2.0);
    if m.state == State::Sleep {
        // 다리를 접고 엎드린다. 불은 잉걸처럼 낮게 숨 쉰다.
        let glow = 0.05 * m.wave(0.22, 0.0);
        h.size("Root", 0.96, 0.96 + glow * 0.4, 0.93);
        h.shift("Body", 0.0, -0.12, -0.05);
        h.turn("Head", -8.0, 14.0, 12.0);
        h.shift("Head", 0.0, 0.0, 0.05);
        h.shift("Fore*", 0.0, 0.17, 0.04);
        h.turn("Fore*", 46.0, 0.0, 0.0);
        h.shift("Hind*", 0.0, 0.17, 0.0);
        h.turn("Hind*", 50.0, 0.0, 0.0);
        h.size("Horn*", 0.95, 0.86, 0.95);
        h.size("Crest", 0.9, 0.62 + glow, 0.9);
        h.size("Mane", 0.9, 0.55 + glow, 0.8);
        h.turn("Tail", 40.0, 0.0, 0.0);
        h.size("Tail", 0.7, 0.6, 0.6);
        h.turn("Ear*", 0.0, 0.0, -22.0);
        return;
    }
    let still = 1.0 - m.run;
    let breath = 0.02 * m.wave(0.8, 0.0) * still;
    h.size("Body", 1.0 + breath, 1.0 + breath, 1.0);
    h.size("Crest", 1.0, flick(0.0), 1.0);
    h.size("Mane", 1.0, flick(0.3), 1.0);
    h.size("Tail", 1.0, flick(0.6), 1.0);
    h.turn("Crest", 0.0, 0.0, 4.0 * m.wave(1.3, 0.0));
    h.turn("Tail", 0.0, 0.0, 16.0 * m.wave(1.1, 0.2));
    h.turn("Tip*", 0.0, 0.0, 4.0 * m.wave(1.6, 0.4));
    // 서 있으면 앞발로 바닥을 긁는다.
    let paw = (1.0 - ((m.clock % 3.9) - 1.0).abs() / 0.7).clamp(0.0, 1.0) * still;
    let rake = (m.clock * 1.6 * TAU).sin() * paw;
    h.turn("ForeR", 18.0 * paw + 20.0 * rake, 0.0, 0.0);
    h.shift("ForeR", 0.0, 0.05 * paw * (1.0 + rake), 0.0);
    h.turn("Head", -9.0 * paw + 2.0 * m.wave(0.8, 0.1) * still, m.look.to_degrees() * 0.35, 3.0 * m.wave(0.19, 0.0) * still);

    // 엇갈린 두 다리씩 짝지어 디딘다.
    let (p, w) = (m.cycle(TROT), m.run);
    for (leg, late) in [("ForeR", 0.0), ("HindL", 0.0), ("ForeL", 0.5), ("HindR", 0.5)] {
        let (z, up) = step(p + late, 0.5, TROT);
        // 다리가 짧으므로 발이 간 거리를 각도로 바꾼다.
        h.turn(leg, (-z / 0.34).atan().to_degrees() * w * 0.9, 0.0, 0.0);
        h.shift(leg, 0.0, 0.13 * up * w, 0.0);
    }
    let beat = (p * 2.0 * TAU).sin();
    h.shift("Root", 0.0, 0.05 * (0.5 + 0.5 * beat) * w, 0.0);
    h.turn("Body", 3.0 * beat * w, 0.0, 3.0 * (p * TAU).sin() * w - 4.0 * m.turn.clamp(-3.0, 3.0));
    h.turn("Head", (-10.0 - 7.0 * ((p * 2.0 - 0.15) * TAU).sin()) * w, 0.0, 0.0);
    h.turn("Crest", 14.0 * w, 0.0, 0.0);
    h.turn("Mane", 12.0 * w, 0.0, 0.0);

    match m.state {
        State::Notice => h.play(GOAT_NOTICE, m.since, 1.0),
        State::Attack => h.play(GOAT_ATTACK, m.since, 1.0),
        State::Flinch => h.play(GOAT_FLINCH, m.since, 1.0),
        State::Wake => h.play(GOAT_WAKE, m.since, 1.0),
        State::Death => h.turn("Fore*", 0.0, 0.0, 40.0),
        _ => {}
    }
    feel(m, h);
}

const GOAT_FACE: Face = Face {
    bone: "Head",
    ball: [[0.0, 0.06, -0.22], [0.92, 0.82, 0.76]],
    eye: [0.205, 0.085],
    size: [0.150, 0.130, 0.070],
    slant: 20.0,
    lids: [13.0, -34.0],
    white: 0xfff0b0,
    iris: [0xe0401c, 0xffb030],
    lid: 0xa8202a,
    line: 0x260a14,
    glow: true,
    brow: [0.130, 22.0, 0.042],
    nose: -0.105,
    mouth: [-0.205, 0.125, 0.022, 0.006],
    fang: [0.55, 0.070],
    parted: 0.0,
};

fn goat_face(s: &mut Stage, look: &Look, m: &Mood) {
    GOAT_FACE.draw(s, look, m, ACTS[2].coat);
    if matches!(m.state, State::Sleep | State::Death) {
        return;
    }
    let hot = hex(0xff7a30);
    for side in [1.0, -1.0] {
        // 뿔 끝에서 이는 불꽃
        let tip = look.spot(if side > 0.0 { "TipR" } else { "TipL" }, Vec3::new(side * 0.42, 0.86, -0.08));
        fx::sprite(s.out, tip, 0.5, (hot, 0.4 + 0.1 * m.wave(2.1, side)), (0, 0.0, 0.0));
        for n in 0..2 {
            let (p, drift, seed) = rising(m, n + if side > 0.0 { 0 } else { 2 }, 1.3);
            fx::sprite(s.out, tip + Vec3::new(drift * 0.2, 0.32 * p, drift * 0.15), 0.20 * (1.0 - 0.7 * p), (hex(0xffb040), (1.0 - p) * (p * 8.0).min(1.0)), (4, random(seed), 0.0));
        }
        // 이따금 코로 불김을 뿜는다.
        let snort = ((m.clock % 3.9) - 1.7) / 0.5;
        if m.run < 0.2 && (0.0..1.0).contains(&snort) {
            let from = look.spot("Head", Vec3::new(side * 0.05, -0.14, -0.62));
            let way = look.model.transform_vector3(Vec3::new(side * 0.5, -0.35, -1.0));
            fx::sprite(s.out, from + way * 0.32 * snort, 0.10 + 0.2 * snort, (hex(0xffa070), 0.7 * (1.0 - snort)), (11, 0.3, snort));
        }
    }
}

// ---- 용암. 등에 날 선 돌을 두른 게다. 세 다리씩 번갈아 디디고, 두 집게를 치켜들었다 내리찍는다.

const CRAB_SWAYS: &[Sway] = &[
    Sway { bone: "Shell", tip: [0.0, 0.5, 0.0], stiff: 260.0, damp: 14.0, most: 5.0 },
    Sway { bone: "ArmR", tip: [0.26, 0.0, -0.3], stiff: 170.0, damp: 11.0, most: 14.0 },
    Sway { bone: "ArmL", tip: [-0.26, 0.0, -0.3], stiff: 155.0, damp: 11.0, most: 14.0 },
];

const SCUTTLE: f32 = 0.8;

/// 집게를 양옆으로 벌려 몸집을 키워 보인다.
const CRAB_NOTICE: &[Track] = &[
    Shift("Root", &[k(0.0, 0.0, 0.0, 0.0), k(0.08, 0.0, 0.0, 0.0), pop(0.2, 0.0, 0.0, 0.05), k(0.5, 0.0, 0.0, 0.0)]),
    Turn("Body", &[k(0.0, 0.0, 0.0, 0.0), k(0.08, -5.0, 0.0, 0.0), pop(0.2, 12.0, 0.0, 0.0), k(0.38, 11.0, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Turn("Arm*", &[k(0.0, 0.0, 0.0, 0.0), k(0.08, 0.0, 0.0, -8.0), pop(0.22, 20.0, 0.0, 34.0), k(0.38, 19.0, 0.0, 32.0), k(0.5, 0.0, 0.0, 0.0)]),
    Shift("Arm*", &[k(0.08, 0.0, 0.0, 0.0), pop(0.22, 0.09, 0.08, -0.05), k(0.38, 0.09, 0.08, -0.05), k(0.5, 0.0, 0.0, 0.0)]),
    Turn("Claw*", &[k(0.08, 0.0, 0.0, 0.0), pop(0.22, 36.0, 0.0, 24.0), k(0.38, 34.0, 0.0, 22.0), k(0.5, 0.0, 0.0, 0.0)]),
    Turn("Pinch*", &[k(0.10, 0.0, 0.0, 0.0), k(0.18, 34.0, 0.0, 0.0), hit(0.24, 0.0, 0.0, 0.0), k(0.31, 34.0, 0.0, 0.0), hit(0.37, 0.0, 0.0, 0.0)]),
];

/// 치켜든 집게를 함께 내리찍는다.
const CRAB_ATTACK: &[Track] = &[
    Turn("Arm*", &[k(0.0, 0.0, 0.0, 0.0), k(0.14, 36.0, 0.0, 34.0), hit(0.23, -4.0, 0.0, -4.0), k(0.36, -3.0, 0.0, -4.0), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Claw*", &[k(0.0, 0.0, 0.0, 0.0), k(0.14, 40.0, 0.0, 0.0), hit(0.23, 0.0, 0.0, 0.0)]),
    Turn("Pinch*", &[k(0.0, 0.0, 0.0, 0.0), k(0.14, 42.0, 0.0, 0.0), k(0.20, 40.0, 0.0, 0.0), hit(0.25, 0.0, 0.0, 0.0)]),
    Turn("Body", &[k(0.0, 0.0, 0.0, 0.0), k(0.14, 13.0, 0.0, 0.0), hit(0.23, -13.0, 0.0, 0.0), k(0.36, -9.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Shift("Root", &[k(0.0, 0.0, 0.0, 0.0), k(0.14, 0.0, 0.0, 0.08), hit(0.23, 0.0, 0.0, -0.20), k(0.36, 0.0, 0.0, -0.16), k(0.6, 0.0, 0.0, 0.0)]),
];

/// 집게로 낯을 가리고 껍질을 덮어쓴다.
const CRAB_FLINCH: &[Track] = &[
    Shift("Shell", &[k(0.0, 0.0, 0.0, 0.0), k(0.06, 0.0, 0.05, 0.0), hit(0.12, 0.0, -0.07, -0.04), k(0.26, 0.0, -0.06, -0.04), k(0.4, 0.0, 0.0, 0.0)]),
    Shift("Body", &[k(0.0, 0.0, 0.0, 0.0), hit(0.10, 0.0, -0.07, 0.0), k(0.26, 0.0, -0.06, 0.0), k(0.4, 0.0, 0.0, 0.0)]),
    Turn("Arm*", &[k(0.0, 0.0, 0.0, 0.0), k(0.10, 12.0, 32.0, 0.0), k(0.26, 12.0, 30.0, 0.0), k(0.4, 0.0, 0.0, 0.0)]),
    Shift("Root", &[k(0.0, 0.0, 0.0, 0.0), pop(0.12, 0.0, 0.0, 0.12), k(0.4, 0.0, 0.0, 0.0)]),
];

/// 굳은 돌이 갈라지듯 껍질이 먼저 튀어 오른다.
const CRAB_WAKE: &[Track] = &[
    Shift("Shell", &[k(0.0, 0.0, -0.06, 0.0), k(0.18, 0.0, -0.06, 0.0), pop(0.34, 0.0, 0.05, 0.0), hit(0.44, 0.0, 0.0, 0.0)]),
    Turn("Arm*", &[k(0.0, 0.0, 40.0, 0.0), k(0.2, 0.0, 40.0, 0.0), pop(0.46, 0.0, 0.0, 0.0)]),
];

fn crab(m: &Mood, h: &mut Hands) {
    if m.state == State::Sleep {
        // 다리와 집게를 배 밑으로 접어 돌덩이가 된다.
        let breath = 0.012 * m.wave(0.2, 0.0);
        h.size("Root", 0.98, 0.98, 0.98);
        h.shift("Shell", 0.0, breath - 0.02, 0.0);
        h.shift("Arm*", -0.08, 0.0, 0.06);
        h.turn("Arm*", 0.0, 34.0, 0.0);
        for (leg, way) in [("Leg1*", 20.0), ("Leg2*", 0.0), ("Leg3*", -16.0)] {
            h.shift(leg, -0.10, 0.06, 0.0);
            h.turn(leg, 0.0, way, -34.0);
        }
        return;
    }
    let still = 1.0 - m.run;
    // 숨 대신 속불이 부풀어 껍질이 들린다.
    let swell = m.wave(0.35, 0.0) * still;
    h.shift("Shell", 0.0, 0.012 + 0.014 * swell, 0.0);
    h.shift("Body", 0.0, 0.012 * swell, 0.0);
    h.turn("Body", 0.0, m.look.to_degrees() * 0.22, 1.5 * m.wave(0.17, 0.0) * still);
    // 두 집게가 번갈아 딱딱거린다.
    for (arm, pinch, late, side) in [("ArmR", "PinchR", 0.0, 1.0), ("ArmL", "PinchL", 0.5, -1.0)] {
        let turn = (m.clock * 0.42 + late).fract();
        let snap = if turn < 0.3 { (turn / 0.15 * PI).sin().abs() } else { 0.0 };
        h.turn(pinch, 28.0 * snap * (1.0 - 0.6 * m.run), 0.0, 0.0);
        h.turn(arm, 5.0 * m.wave(0.42, late) * still + 8.0 * snap * still, 0.0, side * 3.0 * m.wave(0.42, late + 0.2));
    }

    let (p, w) = (m.cycle(SCUTTLE), m.run);
    for (n, (leg, late)) in [("Leg1R", 0.0), ("Leg2L", 0.0), ("Leg3R", 0.0), ("Leg1L", 0.5), ("Leg2R", 0.5), ("Leg3L", 0.5)].into_iter().enumerate() {
        let (z, up) = step(p + late, 0.5, SCUTTLE);
        let side = if leg.ends_with('R') { 1.0 } else { -1.0 };
        // 옆으로 뻗은 다리는 노를 젓듯 돈다.
        h.turn(leg, 0.0, -side * (z / 0.42).atan().to_degrees() * w, side * 24.0 * up * w);
        // 서 있을 때도 하나씩 고쳐 디딘다.
        let tap = (1.0 - ((m.clock * 0.5 + n as f32 / 6.0).fract() - 0.1).abs() / 0.07).clamp(0.0, 1.0) * still;
        h.turn(leg, 0.0, 0.0, side * 9.0 * tap);
    }
    let sway = (p * TAU).sin();
    h.shift("Root", 0.03 * sway * w, 0.02 * (p * 2.0 * TAU).sin().abs() * w, 0.0);
    h.turn("Body", -4.0 * w, 3.0 * sway * w, 4.0 * sway * w - 3.0 * m.turn.clamp(-3.0, 3.0));
    h.turn("Arm*", 16.0 * w, 0.0, 10.0 * w);

    match m.state {
        State::Notice => h.play(CRAB_NOTICE, m.since, 1.0),
        State::Attack => h.play(CRAB_ATTACK, m.since, 1.0),
        State::Flinch => h.play(CRAB_FLINCH, m.since, 1.0),
        State::Wake => h.play(CRAB_WAKE, m.since, 1.0),
        State::Death => h.shift("Shell", 0.0, 0.12, 0.0),
        _ => {}
    }
    feel(m, h);
}

const CRAB_FACE: Face = Face {
    bone: "Body",
    ball: [[0.0, -0.14, -0.10], [1.06, 0.72, 0.88]],
    eye: [0.215, -0.095],
    size: [0.160, 0.125, 0.070],
    slant: 12.0,
    lids: [4.0, -32.0],
    white: 0xffe27a,
    iris: [0xa02010, 0xff7a20],
    lid: 0x7c1c22,
    line: 0x1c0a12,
    glow: true,
    brow: [0.115, 14.0, 0.036],
    nose: -0.225,
    mouth: [-0.295, 0.130, -0.016, -0.014],
    fang: [-0.5, 0.065],
    parted: 0.0,
};

fn crab_face(s: &mut Stage, look: &Look, m: &Mood) {
    CRAB_FACE.draw(s, look, m, ACTS[3].coat);
    if matches!(m.state, State::Sleep | State::Death) {
        return;
    }
    // 등의 틈에서 새는 속불과 불티
    let heat = 0.30 + 0.12 * m.wave(0.35, 0.0) + if m.state == State::Notice || m.state == State::Attack { 0.3 } else { 0.0 };
    fx::sprite(s.out, look.spot("Shell", Vec3::new(0.0, 0.40, 0.10)), 1.0, (hex(0xff6a20), heat), (0, 0.0, 0.0));
    for n in 0..4 {
        let (p, side, seed) = rising(m, n, 0.5);
        let from = look.spot("Shell", Vec3::new(random(seed) * 0.7 - 0.35, 0.36, random(seed + 3) * 0.5 - 0.1));
        fx::sprite(s.out, from + Vec3::new(side * 0.2, 0.6 * p, 0.0), 0.09 * (1.0 - 0.5 * p), (hex(0xffa040), (1.0 - p) * (p * 8.0).min(1.0)), (1, random(seed), 0.0));
    }
}
