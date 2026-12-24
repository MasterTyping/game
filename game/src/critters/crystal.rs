//! 수정 온실의 정령. 바닷물과 모래는 쫓아오고, 얼음과 광석은 순찰한다. 뼈의 이름과 자리는 `assets/critters/crystal.py`에 있다.

use glam::{Mat4, Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

use super::{Act, Coat, Flow, Mood, State, bit, step, tilt};
use crate::fx;
use crate::models::{hex, instance, random};
use crate::puppet::{Hands, Look, Stage, Sway, Track, Track::*, hit, k, pop};
use crate::render::{GLOW, Instance, SPIRIT};
use crate::shapes::Shape::{self, Ball, Cone, Ring};

const WATER: Coat = Coat { glow: 0.25, rim: 0.4, clear: 0.6, gloss: 0.8, flow: 0.6, kind: Flow::Water };
const SAND: Coat = Coat { glow: 0.2, rim: 0.15, clear: 0.0, gloss: 0.0, flow: 0.2, kind: Flow::Glint };
const ICE: Coat = Coat { glow: 0.25, rim: 0.35, clear: 0.4, gloss: 0.8, flow: 0.7, kind: Flow::Glint };
const ORE: Coat = Coat { glow: 0.25, rim: 0.3, clear: 0.25, gloss: 0.9, flow: 0.8, kind: Flow::Glint };

pub static ACTS: [Act; 4] = [
    Act { sways: JELLY_SWAYS, pose: jelly, draw: jelly_look, coat: WATER, burst: (5, 0xbfe4ff) },
    Act { sways: DILLO_SWAYS, pose: dillo, draw: dillo_look, coat: SAND, burst: (11, 0xf0c060) },
    Act { sways: SNAIL_SWAYS, pose: snail, draw: snail_look, coat: ICE, burst: (1, 0xd8f4ff) },
    Act { sways: BEETLE_SWAYS, pose: beetle, draw: beetle_look, coat: ORE, burst: (1, 0xff4a5a) },
];

// ---- 얼굴. 반쯤 감긴 아몬드 눈, 짙은 속눈썹, 가는 눈썹, 비뚜름한 입을 넷이 함께 쓴다.

/// `Pose::dials`의 뜻. 눈을 크게 뜬 정도, 노려보는 정도, 입을 벌린 정도다.
const WIDE: usize = 0;
const MAD: usize = 1;
const GAPE: usize = 2;

/// 자리와 기울기(도)는 `crystal.py`가 찍어 주는 x > 0 쪽의 값이다.
struct Spot([f32; 3], [f32; 2]);

struct Face {
    bone: &'static str,
    eye: Spot,
    /// 눈의 너비와 높이.
    size: [f32; 2],
    /// 눈꼬리가 올라간 각도(도).
    slant: f32,
    /// 위와 아래 눈꺼풀이 가운데에서 벌어진 각도(도).
    open: [f32; 2],
    /// 한쪽 눈만 더 감긴 각도(도).
    lazy: f32,
    /// 위와 아래의 홍채, 흰자, 눈꺼풀, 속눈썹.
    colors: [u32; 5],
    brow: Spot,
    /// 눈썹의 길이, 굵기, 바깥이 올라간 각도(도).
    arch: [f32; 3],
    mouth: Spot,
    /// 입의 너비, 양 끝이 올라간 정도, 한쪽만 더 올라간 정도, 늘 벌어진 정도.
    lips: [f32; 4],
    /// 볼이 둥근 정도. 입의 양 끝이 이만큼 뒤로 물러난다.
    round: f32,
    fang: bool,
    tongue: bool,
}

/// 지름이 1인 공을 눈알로 보고 그 좌표로 부품을 붙인다.
fn stick(s: &mut Vec<Instance>, base: Mat4, shape: Shape, at: Vec3, turn: Quat, size: Vec3, color: u32) {
    s.push(Instance { model: base * Mat4::from_scale_rotation_translation(size, turn, at), ..instance(shape, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, hex(color).extend(1.0), GLOW) });
}

impl Face {
    fn draw(&self, s: &mut Stage, look: &Look, m: &Mood, coat: Coat) {
        look.on(s, self.bone, |rig| {
            for side in [1.0, -1.0] {
                self.eye(rig.out, side, look, m, coat);
            }
            self.mouth(rig.out, look, m);
        });
    }

    fn eye(&self, out: &mut Vec<Instance>, side: f32, look: &Look, m: &Mood, coat: Coat) {
        let (wide, mad) = (look.dials[WIDE].clamp(0.0, 1.2), look.dials[MAD].clamp(0.0, 1.2));
        let spot = |Spot(at, [x, y]): &Spot, roll: f32| Mat4::from_rotation_translation(tilt(*x, y * side, roll * side), Vec3::new(at[0] * side, at[1], at[2]));
        let [upper, lower, white, skin, lash] = self.colors;

        let shut = m.shut();
        // 아프면 질끈 올려 감고, 졸리면 아래로 휘게 감는다.
        let meet = if m.state == State::Flinch { 12.0 } else { -30.0 };
        let top = self.open[0] - self.lazy * side + 24.0 * wide - 9.0 * mad;
        let low = -self.open[1] - 8.0 * wide + 5.0 * mad;
        let (top, low) = (top + (meet - top) * shut, low + (meet - low) * shut);

        let size = Vec3::new(self.size[0], self.size[1], self.size[0] * 0.38);
        let frame = spot(&self.eye, self.slant + 8.0 * mad);
        let eye = frame * Mat4::from_scale(size);
        stick(out, eye, Ball, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, white);
        if shut < 0.95 {
            // 눈동자는 눈알의 겉을 따라 구른다.
            let gaze = Vec2::new(-m.look * 24.0, 3.0 * m.wave(0.13, 0.0) - 3.0) + Vec2::new(-7.0 * side * mad, 0.0);
            let mut disc = |lift: f32, across: f32, half: [f32; 3], proud: f32, color: u32| {
                let turn = tilt(gaze.y + lift, -gaze.x + across, 0.0);
                stick(out, eye, Ball, turn * Vec3::NEG_Z * (proud - half[2]), turn, Vec3::from(half) * 2.0, color);
            };
            let grow = 1.0 - 0.14 * wide;
            let tall = grow * size.x / size.y;
            disc(0.0, 0.0, [0.275 * grow, 0.275 * tall, 0.20], 0.508, lash);
            disc(0.0, 0.0, [0.240 * grow, 0.240 * tall, 0.20], 0.514, upper);
            disc(-15.0, 0.0, [0.195 * grow, 0.150 * tall, 0.14], 0.519, lower);
            disc(0.0, 0.0, [0.070 * grow, 0.170 * tall, 0.13], 0.528, lash);
            disc(11.0, 11.0, [0.064, 0.064 * tall, 0.06], 0.536, 0xffffff);
        }
        // 눈꺼풀은 눈알보다 조금 비껴 놓은 같은 크기의 공이다. 두 공이 만나는 선이 눈매가 된다.
        for (angle, flip) in [(top, 1.0), (low, -1.0)] {
            let away = Quat::from_rotation_x(angle.to_radians()) * Vec3::Y * flip * 0.11;
            let model = eye * Mat4::from_scale_rotation_translation(Vec3::splat(1.012), Quat::IDENTITY, away);
            out.push(Instance { model, form: Coat { flow: 0.0, gloss: 0.1, ..coat }.form(0), ..instance(Ball, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, hex(skin).extend(1.0), SPIRIT) });
        }
        let edge = |angle: f32| Quat::from_rotation_x(angle.to_radians());
        stick(out, eye, Ring, Vec3::new(0.0, 0.012, -0.012), edge(top), Vec3::new(1.12, 0.80, 1.10), lash);
        stick(out, eye, Ring, Vec3::new(0.0, 0.0, 0.012), edge(low), Vec3::new(1.03, 0.26, 1.07), lash);
        // 쌍꺼풀의 가는 금
        stick(out, eye, Ring, Vec3::new(0.0, 0.02, 0.015), edge(top * 0.7 + 26.0), Vec3::new(1.10, 0.20, 1.16), lash);
        // 눈꼬리에서 삐친 속눈썹
        for (x, lean, long) in [(0.48f32, -62.0, 0.42), (0.40, -44.0, 0.28)] {
            let (sin, cos) = top.to_radians().sin_cos();
            let deep = (0.25 - x * x).sqrt();
            let at = Vec3::new(x * side, deep * sin, -deep * cos - 0.02) * size;
            let turn = Quat::from_rotation_z(f32::to_radians(lean + top * 0.4 - 6.0) * side);
            stick(out, frame, Cone, at + turn * Vec3::Y * long * 0.4 * size.x, turn, Vec3::new(0.12, long, 0.09) * size.x, lash);
        }

        // 눈썹은 두 토막으로 완만하게 꺾인다.
        let [long, thick, rise] = self.arch;
        let squeeze = if m.state == State::Flinch { shut } else { 0.0 };
        let brow = spot(&self.brow, rise + 26.0 * mad - 10.0 * wide - 14.0 * squeeze) * Mat4::from_translation(Vec3::new(0.0, 0.055 * wide - 0.045 * mad - 0.02 * squeeze, -0.012));
        for (x, lean, wide, tall) in [(-0.20, 9.0, 0.62, 1.0), (0.22, -13.0, 0.66, 0.66)] {
            stick(out, brow, Ball, Vec3::new(x * side * long, 0.0, 0.0), Quat::from_rotation_z(f32::to_radians(lean) * side), Vec3::new(wide * long, tall * thick, 0.035), lash);
        }
    }

    fn mouth(&self, out: &mut Vec<Instance>, look: &Look, m: &Mood) {
        let Spot(at, [x, _]) = &self.mouth;
        let base = Mat4::from_rotation_translation(tilt(*x, 0.0, 0.0), Vec3::from(*at));
        let [wide, curl, smirk, parted] = self.lips;
        let gape = if m.state == State::Sleep { 0.0 } else { (parted + look.dials[GAPE]).clamp(0.0, 1.3) };
        let line = self.colors[4];
        let lip = |u: f32| {
            let x = u * wide / 2.0;
            Vec3::new(x, (curl * u * u + smirk * u.max(0.0).powi(2)) * wide, x * x * self.round - 0.004)
        };
        if gape > 0.02 {
            // 한쪽으로 치우쳐 벌어진 입
            let (mid, deep) = (lip(0.18), gape * wide * 0.42);
            let turn = Quat::from_rotation_z((lip(0.6) - lip(-0.3)).truncate().to_angle());
            stick(out, base, Ball, mid - Vec3::Y * deep * 0.42, turn, Vec3::new(wide * 0.66, deep, 0.035), 0x5a1c34);
            if self.tongue {
                stick(out, base, Ball, mid - Vec3::new(0.01, deep * 0.62, 0.008), turn, Vec3::new(wide * 0.40, deep * 0.66, 0.045), 0xf0808c);
            }
            if self.fang {
                let long = wide * 0.17 + deep * 0.18;
                for (u, long) in [(0.46, long), (-0.12, long * 0.6)] {
                    stick(out, base, Cone, lip(u) - Vec3::new(0.0, long * 0.42, 0.016), Quat::from_rotation_z(PI), Vec3::new(wide * 0.13, long, 0.03), 0xfff6e8);
                }
            }
        }
        for i in 0..7 {
            let (a, b) = (lip(i as f32 / 3.5 - 1.0), lip((i + 1) as f32 / 3.5 - 1.0));
            let u = (i as f32 + 0.5) / 3.5 - 1.0;
            stick(out, base, Ball, (a + b) / 2.0, Quat::from_rotation_arc(Vec3::X, (b - a).normalize()), Vec3::new(a.distance(b) * 2.0, 0.030 - 0.012 * u * u, 0.026), line);
        }
    }
}

// ---- 바닷물. 물결을 인 해파리다. 치맛단을 오므려 물을 뿜으며 쫓아오고, 정수리의 물결로 덮친다.

const JELLY_FACE: Face = Face {
    bone: "Body",
    eye: Spot([0.225, 0.200, -0.501], [8.0, -22.0]),
    size: [0.37, 0.28],
    slant: -4.0,
    open: [28.0, 40.0],
    lazy: 0.0,
    colors: [0x4a3fc4, 0xa78cf4, 0xf4f8ff, 0x3f8fe0, 0x141a4c],
    brow: Spot([0.215, 0.395, -0.422], [33.0, -25.0]),
    arch: [0.17, 0.030, -8.0],
    mouth: Spot([0.0, 0.000, -0.522], [-17.0, 0.0]),
    lips: [0.17, 0.10, 0.08, 0.0],
    round: 1.0,
    fang: false,
    tongue: false,
};

const JELLY_SWAYS: &[Sway] = &[
    Sway { bone: "Crest1", tip: [0.0, 0.32, -0.10], stiff: 130.0, damp: 7.0, most: 22.0 },
    Sway { bone: "Crest2", tip: [0.0, 0.0, -0.24], stiff: 100.0, damp: 6.0, most: 28.0 },
    Sway { bone: "ArmR", tip: [0.09, -0.22, -0.09], stiff: 60.0, damp: 6.0, most: 30.0 },
    Sway { bone: "ArmL", tip: [-0.09, -0.22, -0.09], stiff: 56.0, damp: 6.0, most: 30.0 },
    Sway { bone: "HandR", tip: [0.0, -0.18, -0.08], stiff: 45.0, damp: 5.0, most: 36.0 },
    Sway { bone: "HandL", tip: [0.0, -0.18, -0.08], stiff: 42.0, damp: 5.0, most: 36.0 },
    Sway { bone: "TailR", tip: [0.07, -0.22, 0.12], stiff: 60.0, damp: 6.0, most: 30.0 },
    Sway { bone: "TailL", tip: [-0.07, -0.22, 0.12], stiff: 56.0, damp: 6.0, most: 30.0 },
    Sway { bone: "TipR", tip: [0.0, -0.18, 0.06], stiff: 45.0, damp: 5.0, most: 36.0 },
    Sway { bone: "TipL", tip: [0.0, -0.18, 0.06], stiff: 42.0, damp: 5.0, most: 36.0 },
];

/// 한 번 물을 뿜어 나아가는 거리(m)와, 그 가운데 오므리는 몫.
const PULSE: f32 = 1.5;
const SQUIRT: f32 = 0.32;

/// 치맛단을 바깥으로 든다(도).
fn flare(h: &mut Hands, front: f32, side: f32, back: f32) {
    h.turn("SkirtF", front, 0.0, 0.0);
    h.turn("Skirt*", 0.0, 0.0, side);
    h.turn("SkirtB", -back, 0.0, 0.0);
}

const JELLY_NOTICE: &[Track] = &[
    // 우산처럼 활짝 폈다가 도로 오므린다.
    Size("Body", &[k(0.0, 1.0, 1.0, 1.0), k(0.10, 0.90, 1.12, 0.90), pop(0.26, 1.10, 0.88, 1.10), k(0.5, 1.0, 1.0, 1.0)]),
    Shift("Root", &[k(0.0, 0.0, 0.0, 0.0), pop(0.24, 0.0, 0.20, 0.06), k(0.5, 0.0, 0.0, 0.0)]),
    Turn("Skirt*", &[k(0.0, 0.0, 0.0, 0.0), k(0.10, 0.0, 0.0, -22.0), pop(0.26, 0.0, 0.0, 48.0), k(0.5, 0.0, 0.0, 0.0)]),
    Turn("SkirtF", &[k(0.0, 0.0, 0.0, 0.0), k(0.10, -20.0, 0.0, 0.0), pop(0.26, 40.0, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Turn("SkirtB", &[k(0.0, 0.0, 0.0, 0.0), k(0.10, 20.0, 0.0, 0.0), pop(0.26, -48.0, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Turn("Crest1", &[k(0.0, 0.0, 0.0, 0.0), pop(0.22, 24.0, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Turn("Arm*", &[k(0.0, 0.0, 0.0, 0.0), pop(0.26, 0.0, 0.0, 44.0), k(0.5, 0.0, 0.0, 0.0)]),
    Dial(WIDE, &[k(0.0, 0.0, 0.0, 0.0), pop(0.14, 1.0, 0.0, 0.0), k(0.38, 1.0, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Dial(GAPE, &[k(0.0, 0.0, 0.0, 0.0), k(0.14, 0.8, 0.0, 0.0), k(0.36, 0.7, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
];

const JELLY_ATTACK: &[Track] = &[
    Shift("Root", &[k(0.0, 0.0, 0.0, 0.0), k(0.12, 0.0, 0.16, 0.12), hit(0.26, 0.0, 0.05, -0.30), k(0.38, 0.0, 0.02, -0.22), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Body", &[k(0.0, 0.0, 0.0, 0.0), k(0.12, 24.0, 0.0, 0.0), hit(0.26, -34.0, 0.0, 0.0), k(0.38, -26.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    // 물결이 부풀어 앞으로 쏟아진다.
    Size("Crest1", &[k(0.0, 1.0, 1.0, 1.0), k(0.14, 1.25, 1.18, 1.2), hit(0.26, 1.35, 0.95, 1.4), k(0.42, 1.1, 0.95, 1.1), pop(0.6, 1.0, 1.0, 1.0)]),
    Turn("Crest1", &[k(0.0, 0.0, 0.0, 0.0), k(0.14, 26.0, 0.0, 0.0), hit(0.26, -40.0, 0.0, 0.0), k(0.40, -28.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Arm*", &[k(0.0, 0.0, 0.0, 0.0), k(0.12, -20.0, 0.0, 26.0), hit(0.26, 70.0, 0.0, 8.0), k(0.38, 50.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Skirt*", &[k(0.0, 0.0, 0.0, 0.0), k(0.12, 0.0, 0.0, -16.0), hit(0.26, 0.0, 0.0, 34.0), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("SkirtB", &[k(0.0, 0.0, 0.0, 0.0), k(0.12, 14.0, 0.0, 0.0), hit(0.26, -44.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Dial(MAD, &[k(0.0, 0.0, 0.0, 0.0), k(0.10, 1.0, 0.0, 0.0), k(0.42, 1.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Dial(GAPE, &[k(0.12, 0.0, 0.0, 0.0), k(0.24, 1.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
];

const JELLY_FLINCH: &[Track] = &[
    // 치맛단이 훌렁 뒤집힌다.
    Turn("Skirt*", &[k(0.0, 0.0, 0.0, 0.0), pop(0.12, 0.0, 0.0, 74.0), k(0.4, 0.0, 0.0, 0.0)]),
    Turn("SkirtF", &[k(0.0, 0.0, 0.0, 0.0), pop(0.12, 40.0, 0.0, 0.0), k(0.4, 0.0, 0.0, 0.0)]),
    Turn("SkirtB", &[k(0.0, 0.0, 0.0, 0.0), pop(0.12, -74.0, 0.0, 0.0), k(0.4, 0.0, 0.0, 0.0)]),
    Size("Body", &[k(0.0, 1.0, 1.0, 1.0), k(0.07, 1.16, 0.74, 1.16), k(0.18, 0.90, 1.12, 0.90), k(0.29, 1.05, 0.95, 1.05), k(0.4, 1.0, 1.0, 1.0)]),
    Shift("Root", &[k(0.0, 0.0, 0.0, 0.0), pop(0.12, 0.0, 0.05, 0.22), k(0.4, 0.0, 0.0, 0.0)]),
    Turn("Crest1", &[k(0.0, 0.0, 0.0, 0.0), pop(0.10, 34.0, 0.0, 12.0), k(0.4, 0.0, 0.0, 0.0)]),
];

/// 물기둥처럼 감겨 올라온다.
const JELLY_WAKE: &[Track] = &[
    Turn("Root", &[k(0.0, 0.0, -200.0, 0.0), k(0.40, 0.0, 0.0, 0.0)]),
    Size("Body", &[k(0.0, 0.76, 1.26, 0.76), k(0.26, 0.84, 1.18, 0.84), pop(0.5, 1.0, 1.0, 1.0)]),
    Turn("Skirt*", &[k(0.0, 0.0, 0.0, -24.0), k(0.26, 0.0, 0.0, -18.0), pop(0.5, 0.0, 0.0, 0.0)]),
    Dial(WIDE, &[k(0.26, 0.0, 0.0, 0.0), k(0.36, 0.6, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
];

fn jelly(m: &Mood, h: &mut Hands) {
    if m.state == State::Sleep {
        // 단을 여미고 팔을 품은 채 물살에 둥실거린다.
        let breath = m.wave(0.22, 0.0);
        h.shift("Root", 0.0, 0.02 + 0.015 * breath, 0.0);
        h.size("Body", 0.96 + 0.025 * breath, 0.92 - 0.025 * breath, 0.96 + 0.025 * breath);
        flare(h, -16.0 + 5.0 * breath, -16.0 + 5.0 * breath, -16.0 + 5.0 * breath);
        for (arm, hand, way) in [("Arm*", "Hand*", 1.0), ("Tail*", "Tip*", -1.0)] {
            h.turn(arm, -26.0 * way, 0.0, -24.0);
            h.turn(hand, -30.0 * way, 0.0, -20.0);
            h.size(arm, 0.9, 0.72, 0.9);
        }
        h.size("Crest1", 0.95, 0.86, 1.0);
        h.turn("Crest1", -10.0, 0.0, 3.0 * breath);
        return;
    }
    let still = 1.0 - m.run;
    h.shift("Root", 0.02 * m.wave(0.19, 0.0) * still, 0.07 + 0.035 * m.wave(0.33, 0.0), 0.0);
    let breath = m.wave(0.33, 0.30) * still;
    h.size("Body", 1.0 + 0.03 * breath, 1.0 - 0.03 * breath, 1.0 + 0.03 * breath);
    // 단을 따라 물결이 한 바퀴 돈다.
    let lap = |late: f32| 9.0 * m.wave(0.40, late) * (0.4 + 0.6 * still);
    h.turn("SkirtF", lap(0.0), 0.0, 0.0);
    h.turn("SkirtR", 0.0, 0.0, lap(0.25));
    h.turn("SkirtB", -lap(0.5), 0.0, 0.0);
    h.turn("SkirtL", 0.0, 0.0, -lap(0.75));
    h.turn("Body", 0.0, m.look.to_degrees() * 0.3 * still, 3.0 * m.wave(0.19, 0.2) * still - 5.0 * m.turn.clamp(-3.0, 3.0));
    h.turn("Crest1", 5.0 * m.wave(0.33, 0.45), 0.0, 6.0 * m.wave(0.19, 0.4));
    h.turn("Crest2", 8.0 * m.wave(0.33, 0.6), 0.0, 0.0);
    for (arm, late) in [("ArmR", 0.0), ("ArmL", 0.5), ("TailR", 0.3), ("TailL", 0.8)] {
        h.turn(arm, 8.0 * m.wave(0.28, late), 0.0, 7.0 * m.wave(0.23, late));
    }

    // 높은 카메라에서도 얼굴이 보이게 사람을 올려다본다.
    h.turn("Body", 9.0 * m.alert, 0.0, 0.0);

    // 천천히 벌렸다가 확 오므리며 앞으로 밀려 나간다.
    let p = m.cycle(PULSE);
    let shut = if p < SQUIRT { smooth(p / SQUIRT) } else { 1.0 - smooth((p - SQUIRT) / (1.0 - SQUIRT)) };
    let w = m.run;
    h.size("Body", 1.0 + (0.08 - 0.17 * shut) * w, 1.0 + (0.20 * shut - 0.08) * w, 1.0 + (0.08 - 0.15 * shut) * w);
    let hem = (30.0 - 50.0 * shut) * w;
    flare(h, hem * 0.8, hem, hem * 1.1);
    h.shift("Root", 0.0, (0.06 + 0.12 * shut) * w, 0.0);
    h.turn("Body", (-16.0 + 9.0 * shut) * w, 0.0, 0.0);
    h.turn("Arm*", -(14.0 + 26.0 * shut) * w, 0.0, 0.0);
    h.turn("Tail*", -(14.0 + 20.0 * shut) * w, 0.0, 0.0);

    match m.state {
        State::Notice => h.play(JELLY_NOTICE, m.since, 1.0),
        State::Attack => h.play(JELLY_ATTACK, m.since, 1.0),
        State::Flinch => h.play(JELLY_FLINCH, m.since, 1.0),
        State::Wake => h.play(JELLY_WAKE, m.since, 1.0),
        State::Death => flare(h, 50.0, 60.0, 60.0),
        _ => {}
    }
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn jelly_look(s: &mut Stage, look: &Look, m: &Mood) {
    JELLY_FACE.draw(s, look, m, WATER);
    if matches!(m.state, State::Sleep | State::Death) {
        return;
    }
    let bead = Coat { glow: 0.4, rim: 0.9, clear: 0.9, gloss: 1.0, flow: 0.0, kind: Flow::Water };
    // 치마 밑에서 새어 곁으로 떠오르는 공기 방울
    for i in 0..5 {
        let p = (m.clock * 0.32 + i as f32 * 0.2).fract();
        let a = i as f32 * 2.4 + m.seed as f32;
        let at = look.model.transform_point3(Vec3::new(a.cos() * (0.62 + 0.10 * p), -0.42 + 1.05 * p, a.sin() * 0.62 + 0.5 * m.run * p));
        bit(s.out, Ball, at, Quat::IDENTITY, Vec3::splat((0.05 + 0.05 * random(i)) * (p * PI).sin()), 0xbfeaff, bead);
    }
    // 덮친 물결이 튀긴 포말
    let p = (m.since - 0.24) / 0.34;
    if m.state == State::Attack && (0.0..1.0).contains(&p) {
        for i in 0..8 {
            let a = (random(m.seed + i) - 0.5) * 2.6;
            let way = Vec3::new(a.sin(), 0.0, -a.cos()) * (0.35 + 0.5 * p);
            let at = look.model.transform_point3(Vec3::new(0.0, -0.35 + 1.9 * p * (1.0 - p) * random(i + 9), -0.35) + way);
            bit(s.out, Ball, at, Quat::IDENTITY, Vec3::splat(0.13 * (1.0 - p)), 0xe4fbff, bead);
        }
    }
}

// ---- 모래. 모래언덕을 인 아르마딜로다. 종종걸음으로 달려와 공처럼 굴러 부딪친다.

const DILLO_FACE: Face = Face {
    bone: "Head",
    eye: Spot([0.215, 0.015, -0.685], [14.0, -24.0]),
    size: [0.35, 0.27],
    slant: 7.0,
    open: [20.0, 34.0],
    lazy: 7.0,
    colors: [0xa85410, 0xffc04a, 0xfff8e6, 0xe8b070, 0x3c1c18],
    brow: Spot([0.210, 0.190, -0.566], [49.0, -38.0]),
    arch: [0.16, 0.034, 6.0],
    mouth: Spot([0.0, -0.245, -0.903], [-21.0, 0.0]),
    lips: [0.13, 0.12, 0.20, 0.42],
    round: 7.0,
    fang: false,
    tongue: true,
};

const DILLO_SWAYS: &[Sway] = &[
    Sway { bone: "EarR", tip: [0.10, 0.24, 0.0], stiff: 150.0, damp: 8.0, most: 26.0 },
    Sway { bone: "EarL", tip: [-0.10, 0.24, 0.0], stiff: 138.0, damp: 8.0, most: 26.0 },
    Sway { bone: "Tail1", tip: [0.0, -0.10, 0.18], stiff: 110.0, damp: 8.0, most: 14.0 },
    Sway { bone: "Tail2", tip: [0.10, 0.02, 0.18], stiff: 90.0, damp: 7.0, most: 18.0 },
];

const TROT: f32 = 0.95;

const DILLO_NOTICE: &[Track] = &[
    // 뒷발로 벌떡 서서 코를 든다.
    Turn("Body", &[k(0.0, 0.0, 0.0, 0.0), k(0.06, -6.0, 0.0, 0.0), pop(0.22, 34.0, 0.0, 0.0), k(0.38, 32.0, 0.0, 0.0), hit(0.48, 0.0, 0.0, 0.0)]),
    Shift("Body", &[k(0.0, 0.0, 0.0, 0.0), pop(0.22, 0.0, 0.16, 0.08), k(0.38, 0.0, 0.15, 0.08), hit(0.48, 0.0, 0.0, 0.0)]),
    Turn("Head", &[k(0.0, 0.0, 0.0, 0.0), pop(0.22, -20.0, 0.0, 0.0), k(0.28, -20.0, 0.0, 9.0), k(0.36, -20.0, 0.0, -9.0), k(0.48, 0.0, 0.0, 0.0)]),
    Turn("Hand*", &[k(0.06, 0.0, 0.0, 0.0), pop(0.22, 46.0, 0.0, -8.0), k(0.38, 40.0, 0.0, -8.0), hit(0.48, 0.0, 0.0, 0.0)]),
    Turn("Foot*", &[k(0.0, 0.0, 0.0, 0.0), pop(0.22, -34.0, 0.0, 0.0), k(0.38, -32.0, 0.0, 0.0), hit(0.48, 0.0, 0.0, 0.0)]),
    Size("Ear*", &[k(0.0, 1.0, 1.0, 1.0), pop(0.18, 1.1, 1.35, 1.1), k(0.38, 1.1, 1.3, 1.1), k(0.5, 1.0, 1.0, 1.0)]),
    Dial(WIDE, &[k(0.0, 0.0, 0.0, 0.0), pop(0.16, 0.8, 0.0, 0.0), k(0.38, 0.8, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
];

const DILLO_ATTACK: &[Track] = &[
    // 움츠렸다가 한 바퀴 굴러 들이받는다.
    Turn("Body", &[k(0.0, 0.0, 0.0, 0.0), k(0.08, 12.0, 0.0, 0.0), k(0.37, -360.0, 0.0, 0.0), k(0.6, -360.0, 0.0, 0.0)]),
    Shift("Root", &[k(0.0, 0.0, 0.0, 0.0), k(0.12, 0.0, 0.0, 0.14), k(0.26, 0.0, 0.26, -0.26), hit(0.42, 0.0, 0.0, -0.30), k(0.6, 0.0, 0.0, 0.0)]),
    Size("Body", &[k(0.0, 1.0, 1.0, 1.0), k(0.12, 1.08, 0.88, 0.94), k(0.24, 0.98, 1.0, 0.94), k(0.40, 1.0, 1.0, 1.0), hit(0.46, 1.14, 0.82, 1.08), pop(0.6, 1.0, 1.0, 1.0)]),
    Shift("Head", &[k(0.0, 0.0, 0.0, 0.0), k(0.14, 0.0, -0.04, 0.30), k(0.32, 0.0, -0.04, 0.30), pop(0.48, 0.0, 0.0, 0.0)]),
    Turn("Head", &[k(0.0, 0.0, 0.0, 0.0), k(0.14, -46.0, 0.0, 0.0), k(0.32, -46.0, 0.0, 0.0), pop(0.48, 0.0, 0.0, 0.0)]),
    Turn("Tail1", &[k(0.0, 0.0, 0.0, 0.0), k(0.14, 60.0, 0.0, 0.0), k(0.36, 60.0, 0.0, 0.0), pop(0.5, 0.0, 0.0, 0.0)]),
    Shift("Tail1", &[k(0.04, 0.0, 0.0, 0.0), k(0.14, 0.0, 0.06, -0.20), k(0.33, 0.0, 0.06, -0.20), pop(0.50, 0.0, 0.0, 0.0)]),
    Shift("Hand*", &[k(0.10, 0.0, 0.0, 0.0), k(0.18, -0.08, 0.14, 0.10), k(0.36, -0.08, 0.14, 0.10), k(0.44, 0.0, 0.0, 0.0)]),
    Shift("Foot*", &[k(0.10, 0.0, 0.0, 0.0), k(0.18, -0.08, 0.14, -0.08), k(0.36, -0.08, 0.14, -0.08), k(0.44, 0.0, 0.0, 0.0)]),
    Dial(MAD, &[k(0.0, 0.0, 0.0, 0.0), k(0.08, 1.0, 0.0, 0.0), k(0.48, 0.9, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
];

const DILLO_FLINCH: &[Track] = &[
    // 등딱지 속으로 목을 넣고 띠를 다문다.
    Shift("Head", &[k(0.0, 0.0, 0.0, 0.0), pop(0.10, 0.0, -0.03, 0.20), k(0.24, 0.0, -0.03, 0.18), k(0.4, 0.0, 0.0, 0.0)]),
    Shift("Root", &[k(0.0, 0.0, 0.0, 0.0), pop(0.12, 0.0, 0.0, 0.18), k(0.4, 0.0, 0.0, 0.0)]),
    Shift("Fore", &[k(0.0, 0.0, 0.0, 0.0), pop(0.10, 0.0, 0.05, 0.06), k(0.4, 0.0, 0.0, 0.0)]),
    Shift("Rump", &[k(0.0, 0.0, 0.0, 0.0), pop(0.10, 0.0, 0.05, -0.08), k(0.4, 0.0, 0.0, 0.0)]),
    Turn("Body", &[k(0.0, 0.0, 0.0, 0.0), k(0.07, 0.0, 0.0, 11.0), k(0.16, 0.0, 0.0, -9.0), k(0.25, 0.0, 0.0, 6.0), k(0.4, 0.0, 0.0, 0.0)]),
    Turn("Ear*", &[k(0.0, 0.0, 0.0, 0.0), k(0.08, 0.0, 0.0, -50.0), k(0.26, 0.0, 0.0, -40.0), k(0.4, 0.0, 0.0, 0.0)]),
];

/// 모래에서 솟아 부르르 턴다.
const DILLO_WAKE: &[Track] = &[
    Turn("Body", &[k(0.0, -20.0, 0.0, 0.0), k(0.18, 10.0, 0.0, 0.0), k(0.25, 0.0, 0.0, 12.0), k(0.32, 0.0, 0.0, -12.0), k(0.39, 0.0, 0.0, 8.0), k(0.5, 0.0, 0.0, 0.0)]),
    Shift("Head", &[k(0.0, 0.0, -0.05, 0.20), k(0.12, 0.0, -0.05, 0.20), pop(0.26, 0.0, 0.0, 0.0)]),
];

fn dillo(m: &Mood, h: &mut Hands) {
    if m.state == State::Sleep {
        // 꼬리로 코를 덮고 동그랗게 만다.
        let breath = m.wave(0.25, 0.0);
        h.shift("Root", 0.0, 0.03, -0.06);
        h.size("Body", 1.0 + 0.02 * breath, 0.98 + 0.03 * breath, 1.0);
        h.turn("Body", -12.0, 0.0, 9.0);
        h.shift("Head", 0.0, -0.05, 0.12);
        h.turn("Head", -14.0, 0.0, -6.0);
        h.turn("Ear*", -10.0, 0.0, -34.0);
        h.turn("Tail1", 70.0, 0.0, 0.0);
        h.turn("Tail2", 50.0, 0.0, 0.0);
        h.shift("Hand*", -0.10, 0.12, 0.02);
        h.shift("Foot*", -0.10, 0.12, -0.08);
        return;
    }
    let still = 1.0 - m.run;
    let breath = m.wave(0.5, 0.0) * still;
    h.size("Body", 1.0 + 0.012 * breath, 1.0 + 0.022 * breath, 1.0);
    // 킁킁거리다가, 이따금 등에 쌓인 모래를 턴다.
    let sniff = smooth((m.wave(0.16, 0.1) - 0.2) * 2.0) * still * (1.0 - m.alert);
    let shake = shaking(m) * still;
    h.turn("Head", 15.0 * m.alert - 13.0 * sniff + 2.5 * sniff * m.wave(4.0, 0.0), m.look.to_degrees() * 0.45 + 10.0 * m.wave(0.11, 0.3) * still * (1.0 - m.alert), 0.0);
    h.turn("Body", 0.0, 0.0, 9.0 * shake * m.wave(5.0, 0.0));
    h.turn("Fore", 0.0, 0.0, 6.0 * shake * m.wave(5.0, 0.15));
    h.turn("Rump", 0.0, 0.0, 6.0 * shake * m.wave(5.0, 0.35));
    h.turn("EarR", 0.0, 0.0, -14.0 * (m.wave(0.7, 0.0) - 0.8).max(0.0) * 5.0 * still);
    h.turn("EarL", 0.0, 0.0, 14.0 * (m.wave(0.6, 0.4) - 0.8).max(0.0) * 5.0 * still);
    h.turn("Tail1", 0.0, 12.0 * m.wave(0.6, 0.0), 0.0);

    // 앞발과 뒷발이 짝을 지어 구르고, 등의 띠가 아코디언처럼 접혔다 펴진다.
    let p = m.cycle(TROT);
    let w = m.run;
    for (foot, late) in [("HandR", 0.0), ("HandL", 0.14), ("FootR", 0.52), ("FootL", 0.66)] {
        let (reach, up) = step(p - late, 0.4, TROT);
        h.shift(foot, 0.0, 0.13 * up * w, reach * w);
        h.turn(foot, 26.0 * up * w, 0.0, 0.0);
    }
    let beat = (p * TAU).sin();
    h.turn("Body", 7.0 * beat * w, 0.0, -5.0 * m.turn.clamp(-3.0, 3.0));
    h.shift("Root", 0.0, 0.05 * (p * TAU * 2.0).sin().abs() * w, 0.0);
    h.shift("Fore", 0.0, 0.025 * beat * w, -0.045 * beat * w);
    h.shift("Mid", 0.0, 0.025 * (p * TAU - 1.0).sin() * w, 0.0);
    h.shift("Rump", 0.0, 0.025 * (p * TAU - 2.0).sin() * w, 0.045 * beat * w);
    h.turn("Head", (9.0 - 8.0 * beat) * w, 0.0, 0.0);
    h.turn("Ear*", -22.0 * w, 0.0, -8.0 * w);
    h.turn("Tail1", -16.0 * w, 26.0 * beat * w, 0.0);

    match m.state {
        State::Notice => h.play(DILLO_NOTICE, m.since, 1.0),
        State::Attack => h.play(DILLO_ATTACK, m.since, 1.0),
        State::Flinch => h.play(DILLO_FLINCH, m.since, 1.0),
        State::Wake => h.play(DILLO_WAKE, m.since, 1.0),
        State::Death => {
            h.shift("Hand*", 0.10, 0.0, -0.10);
            h.shift("Foot*", 0.10, 0.0, 0.10);
        }
        _ => {}
    }
}

/// 몸을 터는 정도(0~1).
fn shaking(m: &Mood) -> f32 {
    (1.0 - ((m.clock % 6.7) - 0.6).abs() / 0.4).clamp(0.0, 1.0)
}

fn dillo_look(s: &mut Stage, look: &Look, m: &Mood) {
    DILLO_FACE.draw(s, look, m, SAND);
    if matches!(m.state, State::Sleep | State::Death) {
        return;
    }
    // 등에서 흘러내리는 모래알. 몸을 털면 넓게 튄다.
    let grain = Coat { glow: 0.4, rim: 0.0, clear: 0.0, gloss: 0.0, flow: 0.0, kind: Flow::Glint };
    let wild = if m.state == State::Wake { 1.0 } else { shaking(m) * (1.0 - m.run) };
    for i in 0..9 {
        let p = (m.clock * (0.9 + 0.3 * random(i)) + i as f32 * 0.37).fract();
        let a = i as f32 * 0.7 + 0.35;
        let from = Vec3::new(a.cos() * 0.60, -0.12 + 0.25 * random(i + 5), 0.10 + a.sin() * 0.56);
        let out = Vec3::new(a.cos(), 0.0, a.sin()) * (0.05 + 0.45 * wild) * p;
        let at = look.model.transform_point3(from + out - Vec3::Y * (0.42 * p * p - 0.5 * wild * p));
        bit(s.out, Ball, at, Quat::IDENTITY, Vec3::splat((0.030 + 0.022 * random(i + 3)) * (1.0 - p * p)), 0xf8cc6c, grain);
    }
    let dust = hex(0xe8c078);
    if m.run > 0.5 {
        for i in 0..3 {
            let p = (m.cycle(TROT) + i as f32 / 3.0).fract();
            let at = look.model.transform_point3(Vec3::new((i as f32 - 1.0) * 0.28, -0.48 + 0.16 * p, 0.42 + 0.42 * p));
            fx::puff(s.out, at, 0.36 * m.run, dust, (m.seed + i, p));
        }
    }
    let p = (m.since - 0.40) / 0.2;
    if m.state == State::Attack && (0.0..1.0).contains(&p) {
        for i in 0..6 {
            let way = Quat::from_rotation_y(i as f32 * TAU / 6.0) * Vec3::X * (0.4 + 0.5 * p);
            fx::puff(s.out, look.model.transform_point3(Vec3::new(0.0, -0.5, -0.2) + way), 0.5, dust, (m.seed + i, p));
        }
    }
}

// ---- 얼음. 고드름 껍데기를 진 눈달팽이다. 몸을 늘였다 당기며 미끄러지고, 고드름을 세워 내리찍는다.

const SNAIL_FACE: Face = Face {
    bone: "Head",
    eye: Spot([0.205, 0.045, -0.777], [7.0, -23.0]),
    size: [0.35, 0.26],
    slant: 11.0,
    open: [14.0, 36.0],
    lazy: 0.0,
    colors: [0x2f8fd8, 0xb8f0ff, 0xf6fbff, 0xc0d4f0, 0x1c2c58],
    brow: Spot([0.200, 0.225, -0.692], [39.0, -30.0]),
    arch: [0.17, 0.026, 13.0],
    mouth: Spot([0.0, -0.165, -0.779], [-25.0, 0.0]),
    lips: [0.15, -0.05, 0.16, 0.0],
    round: 1.4,
    fang: false,
    tongue: false,
};

const SNAIL_SWAYS: &[Sway] = &[
    Sway { bone: "Shell", tip: [0.0, 0.60, 0.0], stiff: 150.0, damp: 9.0, most: 9.0 },
    Sway { bone: "HornR", tip: [0.16, 0.38, -0.18], stiff: 130.0, damp: 6.0, most: 26.0 },
    Sway { bone: "HornL", tip: [-0.16, 0.38, -0.18], stiff: 120.0, damp: 6.0, most: 26.0 },
];

const GLIDE: f32 = 0.9;
const SPIKES: [&str; 5] = ["SpikeF", "SpikeR", "SpikeC", "SpikeL", "SpikeB"];

const SNAIL_NOTICE: &[Track] = &[
    // 목을 꼿꼿이 세우고 더듬이를 겨눈다.
    Turn("Neck", &[k(0.0, 0.0, 0.0, 0.0), k(0.14, 16.0, 0.0, 0.0), k(0.40, 14.0, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Turn("Head", &[k(0.0, 0.0, 0.0, 0.0), k(0.14, -14.0, 0.0, 0.0), k(0.40, -13.0, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Shift("Neck", &[k(0.0, 0.0, 0.0, 0.0), k(0.14, 0.0, 0.05, 0.0), k(0.40, 0.0, 0.05, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Turn("Horn*", &[k(0.0, 0.0, 0.0, 0.0), pop(0.12, -30.0, 0.0, 0.0), k(0.40, -28.0, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Size("Horn*", &[k(0.0, 1.0, 1.0, 1.0), pop(0.12, 1.0, 1.25, 1.0), k(0.40, 1.0, 1.2, 1.0), k(0.5, 1.0, 1.0, 1.0)]),
    Dial(WIDE, &[k(0.0, 0.0, 0.0, 0.0), k(0.10, 0.75, 0.0, 0.0), k(0.34, 0.7, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
];

const SNAIL_ATTACK: &[Track] = &[
    // 앞몸을 높이 들었다가 바닥을 찍는다.
    Turn("Body", &[k(0.0, 0.0, 0.0, 0.0), k(0.16, 24.0, 0.0, 0.0), hit(0.28, -17.0, 0.0, 0.0), k(0.40, -14.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Neck", &[k(0.0, 0.0, 0.0, 0.0), k(0.16, 24.0, 0.0, 0.0), hit(0.28, -7.0, 0.0, 0.0), k(0.40, -6.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Head", &[k(0.0, 0.0, 0.0, 0.0), k(0.16, -10.0, 0.0, 0.0), hit(0.28, 8.0, 0.0, 0.0), k(0.40, 8.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Shift("Neck", &[k(0.0, 0.0, 0.0, 0.0), k(0.16, 0.0, 0.04, 0.05), hit(0.28, 0.0, 0.0, -0.05), k(0.6, 0.0, 0.0, 0.0)]),
    Shift("Root", &[k(0.0, 0.0, 0.0, 0.0), k(0.16, 0.0, 0.0, 0.08), hit(0.28, 0.0, 0.0, -0.26), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Horn*", &[k(0.0, 0.0, 0.0, 0.0), k(0.16, 24.0, 0.0, 0.0), hit(0.28, -40.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Dial(MAD, &[k(0.0, 0.0, 0.0, 0.0), k(0.12, 0.9, 0.0, 0.0), k(0.44, 0.9, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Dial(GAPE, &[k(0.14, 0.0, 0.0, 0.0), k(0.26, 0.8, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
];

const SNAIL_FLINCH: &[Track] = &[
    // 더듬이를 접고 껍데기 속으로 움츠린다.
    Shift("Neck", &[k(0.0, 0.0, 0.0, 0.0), pop(0.09, 0.0, -0.04, 0.20), k(0.24, 0.0, -0.04, 0.18), k(0.4, 0.0, 0.0, 0.0)]),
    Size("Horn*", &[k(0.0, 1.0, 1.0, 1.0), k(0.06, 0.6, 0.3, 0.6), k(0.26, 0.6, 0.35, 0.6), pop(0.4, 1.0, 1.0, 1.0)]),
    Size("Body", &[k(0.0, 1.0, 1.0, 1.0), pop(0.09, 1.06, 1.0, 0.84), k(0.4, 1.0, 1.0, 1.0)]),
    Turn("Shell", &[k(0.0, 0.0, 0.0, 0.0), k(0.07, -14.0, 0.0, 0.0), k(0.18, 8.0, 0.0, 0.0), k(0.28, -4.0, 0.0, 0.0), k(0.4, 0.0, 0.0, 0.0)]),
];

fn snail(m: &Mood, h: &mut Hands) {
    if m.state == State::Sleep {
        // 목과 꼬리를 당겨 넣고 고드름을 눕힌다.
        let breath = m.wave(0.18, 0.0);
        h.shift("Root", 0.0, 0.04, 0.0);
        h.size("Body", 0.96, 0.92 + 0.015 * breath, 0.84);
        h.shift("Neck", 0.0, -0.02, 0.12);
        h.turn("Head", -8.0, 0.0, 7.0 + 1.5 * breath);
        h.size("Horn*", 0.7, 0.35, 0.7);
        h.size("Tail", 1.0, 1.0, 0.7);
        for spike in SPIKES {
            h.size(spike, 1.0, 0.76 + 0.02 * breath, 1.0);
        }
        return;
    }
    let still = 1.0 - m.run;
    let breath = m.wave(0.24, 0.0) * still;
    h.size("Body", 1.0 + 0.012 * breath, 1.0 + 0.02 * breath, 1.0);
    // 느리게 목을 돌려 살피고, 더듬이는 따로 논다.
    h.turn("Neck", 3.0 * breath, m.look.to_degrees() * 0.4 + 9.0 * m.wave(0.09, 0.0) * still * (1.0 - m.alert), 0.0);
    h.turn("Head", 11.0 * m.alert, m.look.to_degrees() * 0.2, 4.0 * m.wave(0.13, 0.4) * still);
    h.turn("HornR", 9.0 * m.wave(0.31, 0.0), 0.0, 8.0 * m.wave(0.23, 0.2));
    h.turn("HornL", 9.0 * m.wave(0.27, 0.5), 0.0, 8.0 * m.wave(0.21, 0.6));

    // 발을 앞으로 늘이면 껍데기가 뒤처졌다가 끌려온다.
    let p = m.cycle(GLIDE) * TAU;
    let (pull, drag) = (p.sin(), (p - 1.3).sin());
    let w = m.run;
    h.size("Body", 1.0 - 0.035 * pull * w, 1.0 - 0.04 * pull * w, 1.0 + 0.09 * pull * w);
    h.shift("Neck", 0.0, 0.02 * drag * w, -0.05 * pull * w);
    h.turn("Neck", (-2.0 - 3.0 * pull) * w, 0.0, 0.0);
    h.turn("Head", (3.0 + 4.0 * drag) * w, 0.0, 0.0);
    h.shift("Shell", 0.0, 0.0, 0.03 * drag * w);
    h.turn("Shell", 5.0 * drag * w, 0.0, -4.0 * m.turn.clamp(-3.0, 3.0));
    h.size("Tail", 1.0, 1.0, 1.0 + 0.14 * drag * w);
    h.turn("Tail", 0.0, 10.0 * drag * w, 0.0);

    // 고드름은 앞에서 뒤로 차례로 솟는다. 때리거나 맞으면 한꺼번에 곤두선다.
    for (i, spike) in SPIKES.into_iter().enumerate() {
        let bump = |at: f32, long: f32| ((m.since - at) / long).clamp(0.0, 1.0);
        let (tall, wide) = match m.state {
            State::Notice => (0.24 * (bump(0.04 + 0.05 * i as f32, 0.2) * PI).sin(), 0.0),
            State::Attack => (0.26 * smooth(bump(0.08, 0.16)) * (1.0 - smooth(bump(0.40, 0.2))), 0.12),
            State::Flinch => (0.20 * (bump(0.0, 0.4) * PI).sin(), 0.1),
            State::Wake => (0.5 * smooth(bump(0.08 * i as f32, 0.18)) - 0.5, 0.0),
            _ => (0.03 * m.wave(0.24, i as f32 * 0.2) * still, 0.0),
        };
        h.size(spike, 1.0 + tall * wide, 1.0 + tall, 1.0 + tall * wide);
    }
    match m.state {
        State::Notice => h.play(SNAIL_NOTICE, m.since, 1.0),
        State::Attack => h.play(SNAIL_ATTACK, m.since, 1.0),
        State::Flinch => h.play(SNAIL_FLINCH, m.since, 1.0),
        // 껍데기부터 나오고 얼굴이 뒤늦게 고개를 내민다.
        State::Wake => {
            let hide = 1.0 - smooth((m.since - 0.2) / 0.26);
            h.shift("Neck", 0.0, -0.04 * hide, 0.20 * hide);
            h.size("Horn*", 1.0, 1.0 - 0.7 * hide, 1.0);
        }
        _ => {}
    }
}

fn snail_look(s: &mut Stage, look: &Look, m: &Mood) {
    SNAIL_FACE.draw(s, look, m, Coat { clear: 0.0, ..ICE });
    if matches!(m.state, State::Sleep | State::Death) {
        return;
    }
    let (place, frost) = (|x: f32, y: f32, z: f32| look.model.transform_point3(Vec3::new(x, y, z)), hex(0xd8f4ff));
    // 껍데기 둘레를 도는 눈송이
    for i in 0..5 {
        let p = (m.clock * 0.22 + i as f32 * 0.2).fract();
        let a = i as f32 * 1.9 + m.clock * 0.35;
        fx::sprite(s.out, place(a.cos() * 0.72, 0.75 - 1.15 * p, 0.12 + a.sin() * 0.70), 0.13, (frost, (p * PI).sin()), (1, random(i), 0.0));
    }
    // 지나간 자리에 서리는 김
    if m.run > 0.5 {
        for i in 0..3 {
            let p = (m.cycle(GLIDE) + i as f32 / 3.0).fract();
            fx::puff(s.out, place((random(i + m.seed) - 0.5) * 0.4, -0.52, 0.55 + 0.45 * p), 0.40 * m.run, frost, (m.seed + i, p));
        }
    }
    // 찍은 자리에서 부채꼴로 솟는 얼음
    let p = (m.since - 0.26) / 0.34;
    if m.state == State::Attack && (0.0..1.0).contains(&p) {
        let up = smooth(p * 5.0) * (1.0 - smooth((p - 0.6) / 0.4));
        for (i, a) in [-0.9f32, -0.45, 0.0, 0.45, 0.9].into_iter().enumerate() {
            let (sin, cos) = a.sin_cos();
            let long = (0.46 - 0.10 * a.abs()) * up;
            let turn = look.model.to_scale_rotation_translation().1 * tilt(-24.0 * cos, 0.0, -24.0 * sin);
            let at = place(sin * 0.86, -0.6, -0.30 - cos * 0.72) + turn * Vec3::Y * long * 0.5;
            bit(s.out, Cone, at, turn, Vec3::new(0.17, long, 0.17), if i % 2 == 0 { 0x9fdcff } else { 0xe8faff }, ICE);
        }
    }
}

// ---- 광석. 홍옥이 돋은 사슴벌레다. 여섯 다리로 뚜벅뚜벅 돌고, 턱으로 집어 올린다.

const BEETLE_FACE: Face = Face {
    bone: "Head",
    eye: Spot([0.205, -0.020, -0.722], [7.0, -20.0]),
    size: [0.35, 0.25],
    slant: 16.0,
    open: [15.0, 32.0],
    lazy: -4.0,
    colors: [0xe07a10, 0xffe066, 0xfff0e4, 0xa8687c, 0x2c0c20],
    brow: Spot([0.200, 0.150, -0.645], [39.0, -27.0]),
    arch: [0.18, 0.046, 20.0],
    mouth: Spot([0.0, -0.235, -0.711], [-29.0, 0.0]),
    lips: [0.22, -0.04, 0.17, 0.28],
    round: 1.3,
    fang: true,
    tongue: false,
};

const BEETLE_SWAYS: &[Sway] = &[Sway { bone: "Head", tip: [0.0, 0.1, -0.45], stiff: 260.0, damp: 15.0, most: 6.0 }];

const MARCH: f32 = 0.62;
/// 다리의 발끝이 엉덩이에서 옆으로 나간 거리.
const SPAN: f32 = 0.34;

const BEETLE_NOTICE: &[Track] = &[
    // 등딱지를 활짝 열어 속의 결정을 내보이며 으른다.
    Turn("Wing*", &[k(0.0, 0.0, 0.0, 0.0), pop(0.14, -26.0, 30.0, 0.0), k(0.22, -20.0, 24.0, 0.0), k(0.30, -26.0, 30.0, 0.0), k(0.36, -22.0, 26.0, 0.0), hit(0.48, 0.0, 0.0, 0.0)]),
    Turn("Jaw*", &[k(0.0, 0.0, 0.0, 0.0), pop(0.14, 0.0, 0.0, -26.0), k(0.34, 0.0, 0.0, -22.0), hit(0.44, 0.0, 0.0, 8.0), k(0.5, 0.0, 0.0, 0.0)]),
    Turn("Body", &[k(0.0, 0.0, 0.0, 0.0), k(0.14, 12.0, 0.0, 0.0), k(0.34, 11.0, 0.0, 0.0), hit(0.46, 0.0, 0.0, 0.0)]),
    Shift("Body", &[k(0.0, 0.0, 0.0, 0.0), k(0.14, 0.0, 0.07, 0.0), k(0.34, 0.0, 0.07, 0.0), hit(0.46, 0.0, 0.0, 0.0)]),
    Dial(WIDE, &[k(0.0, 0.0, 0.0, 0.0), pop(0.12, 0.7, 0.0, 0.0), k(0.30, 0.4, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
    Dial(GAPE, &[k(0.0, 0.0, 0.0, 0.0), k(0.12, 0.6, 0.0, 0.0), k(0.36, 0.5, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
];

const BEETLE_ATTACK: &[Track] = &[
    // 턱을 벌려 낮게 파고들어, 꽉 물고 위로 던진다.
    Shift("Root", &[k(0.0, 0.0, 0.0, 0.0), k(0.12, 0.0, 0.0, 0.14), hit(0.24, 0.0, 0.0, -0.30), k(0.42, 0.0, 0.0, -0.22), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Head", &[k(0.0, 0.0, 0.0, 0.0), k(0.12, -16.0, 0.0, 0.0), k(0.24, -20.0, 0.0, 0.0), pop(0.36, 26.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Body", &[k(0.0, 0.0, 0.0, 0.0), k(0.24, -9.0, 0.0, 0.0), pop(0.36, 12.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Jaw*", &[k(0.0, 0.0, 0.0, 0.0), k(0.12, -10.0, 0.0, -34.0), k(0.20, -10.0, 0.0, -34.0), hit(0.27, -6.0, 0.0, 22.0), k(0.42, 0.0, 0.0, 18.0), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Wing*", &[k(0.0, 0.0, 0.0, 0.0), k(0.26, 0.0, 0.0, 0.0), pop(0.38, -12.0, 14.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Dial(MAD, &[k(0.0, 0.0, 0.0, 0.0), k(0.08, 0.9, 0.0, 0.0), k(0.44, 0.9, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Dial(GAPE, &[k(0.0, 0.0, 0.0, 0.0), k(0.12, 0.8, 0.0, 0.0), k(0.40, 0.8, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
];

const BEETLE_FLINCH: &[Track] = &[
    // 한쪽 다리가 들리도록 기우뚱한다.
    Turn("Body", &[k(0.0, 0.0, 0.0, 0.0), pop(0.10, 6.0, 0.0, 17.0), k(0.22, 0.0, 0.0, -8.0), k(0.31, 0.0, 0.0, 3.0), k(0.4, 0.0, 0.0, 0.0)]),
    Shift("Body", &[k(0.0, 0.0, 0.0, 0.0), pop(0.10, 0.0, 0.06, 0.14), k(0.4, 0.0, 0.0, 0.0)]),
    Turn("Head", &[k(0.0, 0.0, 0.0, 0.0), pop(0.10, 14.0, 12.0, 0.0), k(0.4, 0.0, 0.0, 0.0)]),
    Turn("Jaw*", &[k(0.0, 0.0, 0.0, 0.0), k(0.08, 0.0, 0.0, 14.0), k(0.4, 0.0, 0.0, 0.0)]),
    Turn("Wing*", &[k(0.0, 0.0, 0.0, 0.0), pop(0.08, -14.0, 12.0, 0.0), hit(0.26, 0.0, 0.0, 0.0)]),
];

/// 다리를 털고 등딱지를 여며 선다.
const BEETLE_WAKE: &[Track] = &[
    Turn("Body", &[k(0.0, 0.0, 0.0, 28.0), k(0.18, 0.0, 0.0, 22.0), pop(0.34, 0.0, 0.0, 0.0)]),
    Turn("Wing*", &[k(0.0, -20.0, 24.0, 0.0), k(0.30, -26.0, 30.0, 0.0), hit(0.42, 0.0, 0.0, 0.0)]),
    Turn("Jaw*", &[k(0.0, 0.0, 0.0, 20.0), k(0.24, 0.0, 0.0, 20.0), pop(0.44, 0.0, 0.0, 0.0)]),
];

/// 세 다리씩 번갈아 디딘다. 짝은 다리마다의 늦음이다.
const LEGS: [(&str, f32, f32); 6] = [("LegFR", 1.0, 0.0), ("LegML", -1.0, 0.0), ("LegBR", 1.0, 0.0), ("LegFL", -1.0, 0.5), ("LegMR", 1.0, 0.5), ("LegBL", -1.0, 0.5)];

fn beetle(m: &Mood, h: &mut Hands) {
    if m.state == State::Sleep {
        // 다리를 배 밑에 접고 턱을 모은다.
        let breath = m.wave(0.2, 0.0);
        h.shift("Root", 0.0, 0.01, -0.04);
        h.size("Body", 0.91, 0.91 + 0.012 * breath, 0.91);
        for (leg, side, _) in LEGS {
            h.turn(leg, 0.0, 0.0, -58.0 * side);
            h.size(leg, 0.85, 0.72, 0.85);
        }
        h.shift("Head", 0.0, -0.02, 0.06);
        h.turn("Head", -10.0, 0.0, 0.0);
        h.size("Jaw*", 0.8, 0.72, 0.8);
        h.turn("Jaw*", 16.0, 0.0, 10.0);
        h.turn("Wing*", -1.5 - 1.5 * breath, 1.5 + 1.5 * breath, 0.0);
        return;
    }
    let still = 1.0 - m.run;
    // 배를 묵직하게 들썩이고, 이따금 등딱지를 떤다.
    h.shift("Body", 0.0, 0.012 * m.wave(0.4, 0.0) * still, 0.0);
    let buzz = (1.0 - ((m.clock % 4.9) - 0.4).abs() / 0.3).clamp(0.0, 1.0) * still;
    h.turn("Wing*", -8.0 * buzz - 3.0 * buzz * m.wave(9.0, 0.0), 9.0 * buzz, 0.0);
    h.turn("Head", 11.0 * m.alert + 3.0 * m.wave(0.4, 0.2) * still, m.look.to_degrees() * 0.4 + 12.0 * m.wave(0.12, 0.0) * still * (1.0 - m.alert), 0.0);
    // 턱을 갈듯이 엇갈려 놀린다.
    let grind = 5.0 * m.wave(0.7, 0.0);
    h.turn("JawR", 0.0, 0.0, grind - 3.0);
    h.turn("JawL", 0.0, 0.0, 3.0 - 5.0 * m.wave(0.7, 0.12));

    let p = m.cycle(MARCH);
    let w = m.run;
    for (leg, side, late) in LEGS {
        let (reach, up) = step(p + late, 0.55, MARCH);
        let swing = (reach / SPAN).clamp(-0.9, 0.9).asin().to_degrees();
        h.turn(leg, 0.0, -swing * side * w, 24.0 * up * side * w);
    }
    // 디딜 때마다 바위처럼 쿵 내려앉는다.
    let thud = (p * TAU * 2.0).cos();
    h.shift("Body", 0.0, 0.022 * thud * w, 0.0);
    h.turn("Body", -3.0 * w, 0.0, 3.5 * (p * TAU).sin() * w - 3.0 * m.turn.clamp(-3.0, 3.0));
    h.turn("Head", (5.0 + 3.0 * thud) * w, 7.0 * (p * TAU).sin() * w, 0.0);

    match m.state {
        State::Notice => h.play(BEETLE_NOTICE, m.since, 1.0),
        State::Attack => h.play(BEETLE_ATTACK, m.since, 1.0),
        State::Flinch => {
            h.play(BEETLE_FLINCH, m.since, 1.0);
            let lift = ((m.since / 0.24).clamp(0.0, 1.0) * PI).sin();
            for (leg, side, _) in LEGS {
                h.turn(leg, 0.0, 0.0, 20.0 * lift * side.max(0.0));
            }
        }
        State::Wake => h.play(BEETLE_WAKE, m.since, 1.0),
        State::Death => LEGS.iter().for_each(|(leg, side, _)| h.turn(leg, 0.0, 0.0, 40.0 * side)),
        _ => {}
    }
}

fn beetle_look(s: &mut Stage, look: &Look, m: &Mood) {
    BEETLE_FACE.draw(s, look, m, Coat { clear: 0.0, ..ORE });
    if matches!(m.state, State::Sleep | State::Death) {
        return;
    }
    // 홍옥 끝에 번갈아 맺히는 빛
    for (i, (bone, at)) in [("WingR", [0.24, 0.90, -0.06]), ("WingL", [-0.56, 0.78, 0.24]), ("WingR", [0.56, 0.78, 0.24]), ("WingL", [-0.24, 0.82, 0.56]), ("Head", [0.0, 0.42, -0.65])].into_iter().enumerate() {
        let shine = m.wave(0.35, i as f32 * 0.2).max(0.0).powi(8);
        fx::sprite(s.out, look.spot(bone, at.into()), 0.34 * shine, (hex(0xffc0b0), shine), (1, 0.0, 0.0));
    }
    // 맞거나 물 때 튀는 돌 조각
    let (from, start) = match m.state {
        State::Flinch => (Vec3::new(0.0, 0.30, 0.0), 0.0),
        State::Attack => (Vec3::new(0.0, 0.25, -0.80), 0.25),
        _ => return,
    };
    let p = (m.since - start) / 0.35;
    if (0.0..1.0).contains(&p) {
        for i in 0..7 {
            let (a, b) = (random(m.seed + i), random(m.seed + i + 20));
            let way = Quat::from_rotation_y((i as f32 + a) * TAU / 7.0) * Vec3::X * (0.25 + 0.6 * p);
            let at = look.model.transform_point3(from + way + Vec3::Y * (1.6 * b * p - 1.8 * p * p));
            bit(s.out, Shape::Rock, at, tilt(500.0 * p * a, 300.0 * p, 0.0), Vec3::splat((0.07 + 0.07 * b) * (1.0 - p * 0.7)), if i % 2 == 0 { 0xe4304a } else { 0x5c4054 }, ORE);
        }
    }
}
