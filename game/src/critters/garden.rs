//! 정원의 정령. 잎과 민물은 쫓아오고, 번개와 기운은 순찰한다. 뼈의 이름과 자리는 `assets/critters/garden.py`에 있다.

use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

use super::{Act, Coat, Eye, Flow, Mood, State, bit, step, tilt};
use crate::models::{DARK, random};
use crate::puppet::{Hands, Look, Stage, Sway, Track, Track::*, hit, k, pop};
use crate::shapes::Shape::Ball;

pub static ACTS: [Act; 4] = [
    Act { sways: &[], pose: rough, draw: dots, coat: Coat { flow: 0.5, kind: Flow::Water, ..ROUGH }, burst: (2, 0x9fd66a) },
    Act { sways: FROG_SWAYS, pose: frog, draw: frog_face, coat: Coat { glow: 0.2, rim: 0.4, clear: 0.6, gloss: 0.9, flow: 0.35, kind: Flow::Water }, burst: (1, 0xa8dc8c) },
    Act { sways: &[], pose: rough, draw: dots, coat: Coat { flow: 0.5, kind: Flow::Smoke, ..ROUGH }, burst: (1, 0xb9b4ff) },
    Act { sways: &[], pose: rough, draw: dots, coat: Coat { flow: 0.5, kind: Flow::Water, ..ROUGH }, burst: (1, 0xa8f0ff) },
];

// ---- 아직 빚지 않은 정령의 자리. 모형을 만들면 지운다.

const ROUGH: Coat = Coat { glow: 0.2, rim: 0.6, clear: 0.3, gloss: 0.2, flow: 0.0, kind: Flow::Water };

fn rough(m: &Mood, h: &mut Hands) {
    let breath = 0.03 * m.wave(0.6, 0.0) * (1.0 - m.run);
    h.size("Root", 1.0 - breath, 1.0 + breath, 1.0 - breath);
    h.shift("Root", 0.0, 0.12 * (m.cycle(0.8) * PI).sin() * m.run, 0.0);
}

fn dots(s: &mut Stage, look: &Look, m: &Mood) {
    look.on(s, "Body", |rig| {
        for side in [-1.0, 1.0] {
            Eye { at: Vec3::new(side * 0.22, 0.12, -0.5), turn: tilt(0.0, -side * 20.0, 0.0), size: Vec2::new(0.18, 0.22), colors: [0xffffff, DARK], glow: false, pupil: Vec2::splat(0.5), gaze: Vec2::new(-m.look, 0.0), shut: m.shut() }.draw(rig);
        }
    });
}

// ---- 민물. 말랑한 개구리다. 폴짝폴짝 뛰어 쫓아오고, 혀로 때린다.

const FROG_SWAYS: &[Sway] = &[
    Sway { bone: "Head", tip: [0.0, 0.45, 0.0], stiff: 300.0, damp: 14.0, most: 4.0 },
    Sway { bone: "Tongue1", tip: [0.0, -0.12, -0.12], stiff: 160.0, damp: 7.0, most: 30.0 },
    Sway { bone: "Tongue2", tip: [0.0, -0.14, 0.0], stiff: 90.0, damp: 5.0, most: 50.0 },
    Sway { bone: "ArmR", tip: [0.05, -0.4, 0.0], stiff: 120.0, damp: 7.0, most: 24.0 },
    Sway { bone: "ArmL", tip: [-0.05, -0.4, 0.0], stiff: 108.0, damp: 7.0, most: 24.0 },
];

/// 눈을 부릅뜬 정도와, 눈동자가 가운데로 몰린 정도.
const WIDE: usize = 0;
const CROSS: usize = 1;

/// 한 번 뛰어 나아가는 거리(m)와, 그 가운데 발이 바닥에 붙어 있는 몫.
const LEAP: f32 = 1.5;
const LAND: f32 = 0.3;

const FROG_NOTICE: &[Track] = &[
    Shift("Root", &[k(0.0, 0.0, 0.0, 0.0), k(0.08, 0.0, 0.0, 0.0), k(0.24, 0.0, 0.42, 0.04), hit(0.40, 0.0, 0.0, 0.0)]),
    Size("Root", &[k(0.0, 1.0, 1.0, 1.0), k(0.08, 1.16, 0.74, 1.16), k(0.18, 0.88, 1.18, 0.88), k(0.38, 0.95, 1.06, 0.95), hit(0.42, 1.18, 0.78, 1.18), pop(0.5, 1.0, 1.0, 1.0)]),
    Turn("Arm*", &[k(0.08, 0.0, 0.0, 0.0), k(0.22, 0.0, 0.0, 62.0), k(0.38, 0.0, 0.0, 40.0), k(0.5, 0.0, 0.0, 0.0)]),
    Turn("Leg*", &[k(0.08, 0.0, 0.0, 0.0), k(0.22, -34.0, 0.0, 14.0), k(0.38, 0.0, 0.0, 0.0)]),
    Size("Tongue1", &[k(0.0, 1.0, 1.0, 1.0), k(0.08, 0.5, 0.2, 0.5), k(0.34, 0.5, 0.2, 0.5), pop(0.5, 1.0, 1.0, 1.0)]),
    Dial(WIDE, &[k(0.0, 0.0, 0.0, 0.0), pop(0.14, 1.0, 0.0, 0.0), k(0.4, 1.0, 0.0, 0.0), k(0.5, 0.0, 0.0, 0.0)]),
];

const FROG_ATTACK: &[Track] = &[
    Shift("Root", &[k(0.0, 0.0, 0.0, 0.0), k(0.08, 0.0, 0.0, 0.10), hit(0.18, 0.0, 0.10, -0.30), k(0.32, 0.0, 0.0, -0.22), k(0.6, 0.0, 0.0, 0.0)]),
    Size("Root", &[k(0.0, 1.0, 1.0, 1.0), k(0.08, 1.12, 0.80, 1.06), hit(0.18, 0.90, 1.02, 1.20), k(0.34, 1.06, 0.92, 1.04), pop(0.6, 1.0, 1.0, 1.0)]),
    Turn("Body", &[k(0.0, 0.0, 0.0, 0.0), k(0.08, 14.0, 0.0, 0.0), hit(0.18, -16.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Head", &[k(0.0, 0.0, 0.0, 0.0), k(0.08, -6.0, 0.0, 0.0), hit(0.18, 20.0, 0.0, 0.0), k(0.34, 12.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Turn("Arm*", &[k(0.0, 0.0, 0.0, 0.0), k(0.08, -20.0, 0.0, 10.0), hit(0.18, 58.0, 0.0, 26.0), k(0.6, 0.0, 0.0, 0.0)]),
    // 늘어진 혀를 앞으로 들며 길게 뻗는다.
    Turn("Tongue1", &[k(0.08, 0.0, 0.0, 0.0), hit(0.18, 58.0, 0.0, 0.0), k(0.28, 58.0, 0.0, 0.0), k(0.42, 0.0, 0.0, 0.0)]),
    Size("Tongue1", &[k(0.08, 0.8, 0.4, 0.8), hit(0.18, 1.0, 2.3, 1.1), k(0.26, 1.0, 2.3, 1.1), k(0.42, 1.0, 1.0, 1.0)]),
    Dial(WIDE, &[k(0.0, 0.0, 0.0, 0.0), k(0.1, 0.8, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
    Dial(CROSS, &[k(0.0, 0.0, 0.0, 0.0), k(0.16, 1.0, 0.0, 0.0), k(0.4, 1.0, 0.0, 0.0), k(0.6, 0.0, 0.0, 0.0)]),
];

const FROG_FLINCH: &[Track] = &[
    Shift("Root", &[k(0.0, 0.0, 0.0, 0.0), pop(0.12, 0.0, 0.06, 0.20), k(0.4, 0.0, 0.0, 0.0)]),
    Size("Root", &[k(0.0, 1.0, 1.0, 1.0), k(0.06, 0.82, 1.06, 1.12), k(0.16, 1.16, 0.84, 1.10), k(0.26, 0.94, 1.08, 0.95), k(0.4, 1.0, 1.0, 1.0)]),
    Turn("Body", &[k(0.0, 0.0, 0.0, 0.0), pop(0.1, 20.0, 0.0, 7.0), k(0.4, 0.0, 0.0, 0.0)]),
    Turn("Arm*", &[k(0.0, 0.0, 0.0, 0.0), pop(0.1, 30.0, 0.0, 46.0), k(0.4, 0.0, 0.0, 0.0)]),
];

/// 기지개를 켜며 나온다.
const FROG_WAKE: &[Track] = &[
    Shift("Root", &[k(0.0, 0.0, 0.0, 0.0), k(0.2, 0.0, 0.26, 0.0), hit(0.36, 0.0, 0.0, 0.0)]),
    Size("Root", &[k(0.2, 0.92, 1.12, 0.92), hit(0.37, 1.12, 0.84, 1.12), pop(0.5, 1.0, 1.0, 1.0)]),
    Turn("Arm*", &[k(0.0, 0.0, 0.0, 50.0), k(0.2, 0.0, 0.0, 60.0), k(0.45, 0.0, 0.0, 0.0)]),
];

fn frog(m: &Mood, h: &mut Hands) {
    if m.state == State::Sleep {
        // 팔다리를 모으고 턱을 묻는다. 공 안에 들어가게 납작하지 않고 둥글게 있는다.
        let breath = 0.03 * m.wave(0.28, 0.0);
        h.size("Root", 0.96 + breath, 0.90 - breath, 0.96 + breath);
        h.shift("Root", 0.0, 0.06, 0.0);
        h.turn("Head", -10.0, 0.0, 5.0);
        h.turn("Arm*", 8.0, 0.0, -14.0);
        h.shift("Hand*", -0.06, 0.08, 0.05);
        h.turn("Leg*", 0.0, 0.0, -10.0);
        h.shift("Foot*", -0.08, 0.05, 0.03);
        h.size("Tongue1", 1.0, 1.15 + breath * 3.0, 1.0);
        return;
    }
    let still = 1.0 - m.run;
    // 숨은 목에서 배로 넘어간다. 이따금 목을 크게 부풀려 운다.
    let croak = (1.0 - ((m.clock % 5.3) - 0.5).abs() / 0.35).clamp(0.0, 1.0) * still;
    let breath = 0.022 * m.wave(0.55, 0.0) * still;
    h.size("Root", 1.0 - breath * 0.6, 1.0 + breath, 1.0 - breath * 0.6);
    h.size("Body", 1.0 + croak * 0.09, 1.0 - croak * 0.02, 1.0 + croak * 0.09);
    h.turn("Head", croak * 7.0 + 1.6 * m.wave(0.55, 0.2) * still, m.look.to_degrees() * 0.30, 2.5 * m.wave(0.17, 0.0) * still);
    h.turn("Tongue1", 3.0 * m.wave(0.55, 0.3), 0.0, 5.0 * m.wave(0.37, 0.0));
    h.turn("Arm*", 0.0, 0.0, 2.5 * m.wave(0.55, 0.15) * still);

    // 뛰기. 네 발이 붙은 동안 몸이 그 위를 지나가고, 뜬 동안 몸을 길게 뻗는다.
    let phase = m.cycle(LEAP);
    let (reach, up) = step(phase, LAND, LEAP);
    let air = ((phase - LAND) / (1.0 - LAND)).clamp(0.0, 1.0);
    let crouch = if phase < LAND { (phase / LAND * PI).sin() } else { 0.0 };
    let w = m.run;
    h.shift("Root", 0.0, 0.34 * up * w, 0.0);
    h.size("Root", 1.0 + (0.14 * crouch - 0.08 * up) * w, 1.0 + (0.14 * up - 0.24 * crouch) * w, 1.0 + (0.10 * crouch - 0.02 * up) * w);
    // 솟을 때 고개를 들고 내려올 때 숙인다.
    h.turn("Body", (if air > 0.0 { 15.0 * (air * PI).cos() } else { -15.0 + 30.0 * phase / LAND }) * w, 0.0, -4.0 * m.turn.clamp(-3.0, 3.0));
    h.shift("Hand*", 0.0, 0.10 * up * w, (reach - 0.10 * up) * w);
    h.turn("Arm*", 26.0 * up * w, 0.0, 16.0 * up * w);
    h.shift("Foot*", 0.0, 0.0, (reach + 0.16 * up) * w);
    h.turn("Leg*", -30.0 * up * w, 0.0, 0.0);

    match m.state {
        State::Notice => h.play(FROG_NOTICE, m.since, 1.0),
        State::Attack => h.play(FROG_ATTACK, m.since, 1.0),
        State::Flinch => h.play(FROG_FLINCH, m.since, 1.0),
        State::Wake => h.play(FROG_WAKE, m.since, 1.0),
        State::Death => h.turn("Arm*", 0.0, 0.0, 50.0),
        _ => {}
    }
}

fn frog_face(s: &mut Stage, look: &Look, m: &Mood) {
    let wide = look.dials[WIDE].clamp(0.0, 1.3);
    for (bone, side) in [("EyeR", 1.0f32), ("EyeL", -1.0)] {
        look.on(s, bone, |rig| {
            Eye {
                at: Vec3::new(side * 0.396, 0.279, -0.404),
                turn: tilt(12.0, -side * 40.0, side * 26.0),
                size: Vec2::new(0.225, 0.315) * (1.0 + 0.16 * wide),
                colors: [0xdcf0c0, 0x24382c],
                glow: false,
                pupil: Vec2::new(0.36 - 0.08 * wide, 0.54 - 0.16 * wide),
                gaze: Vec2::new(-m.look * 0.8 - side * look.dials[CROSS] * 0.9, 0.1 * m.wave(0.13, 0.0)),
                // 놀라지 않으면 늘 조금 졸린 눈이다.
                shut: if wide > 0.3 { 0.0 } else { m.shut().max(0.16) },
            }
            .draw(rig);
        });
    }
    let water = Coat { glow: 0.35, rim: 0.9, clear: 0.9, gloss: 1.0, flow: 0.0, kind: Flow::Water };
    let mut drop = |at: Vec3, size: f32, long: f32| {
        bit(s.out, Ball, at, Quat::IDENTITY, Vec3::new(size, size * long, size), 0x9ccfa0, water);
    };
    let place = |p: Vec3| look.model.transform_point3(p);
    match m.state {
        State::Sleep => {}
        State::Death => {
            for i in 0..9 {
                let (a, b) = (random(m.seed + i), random(m.seed + i + 40));
                let way = Quat::from_rotation_y((i as f32 + a) * TAU / 9.0) * Vec3::X;
                let p = m.since * 5.0;
                drop(look.model.w_axis.truncate() + way * (0.4 + 0.5 * p) + Vec3::Y * (b * 1.0 * p - 0.3), 0.08 + 0.10 * a, 1.0);
            }
        }
        _ => {
            // 곁에 떠 있는 물방울. 서 있으면 느리게 오르내리고, 뛰면 발치로 모인다.
            for (i, (at, size)) in [([-0.60, 0.44, -0.10], 0.11), ([0.68, -0.16, -0.26], 0.09), ([0.10, -0.46, -0.68], 0.15), ([-0.20, -0.50, -0.70], 0.09), ([0.52, -0.42, 0.44], 0.08)].into_iter().enumerate() {
                let late = i as f32 * 0.27;
                let bob = Vec3::new(0.03 * m.wave(0.23, late), 0.045 * m.wave(0.41, late), 0.0);
                let size = size * (1.0 + 0.08 * m.wave(0.41, late + 0.25)) * (1.0 - 0.45 * m.run);
                drop(place(Vec3::from(at) + bob), size, 1.0 + 0.10 * m.wave(0.41, late));
            }
            // 내려앉을 때마다 튀는 물
            let p = m.cycle(LEAP) / 0.6;
            if m.run > 0.5 && p < 1.0 {
                for i in 0..6 {
                    let a = random(m.seed + i);
                    let way = Quat::from_rotation_y((i as f32 + a) * TAU / 6.0) * Vec3::X;
                    let up = (1.0 + a) * p * (1.0 - p);
                    let ground = look.model.w_axis.truncate() - Vec3::Y * 0.55;
                    drop(ground + way * (0.35 + 0.45 * p) + Vec3::Y * up, 0.09 * (1.0 - p * 0.6), 1.3);
                }
            }
        }
    }
}
