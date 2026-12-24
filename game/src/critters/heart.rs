//! 성의 심장의 정령. 바람과 흙은 쫓아오고, 폭풍과 안개는 순찰한다. 뼈의 이름과 자리는 `assets/critters/heart.py`에 있다.

use glam::{Vec2, Vec3};
use std::f32::consts::PI;

use super::{Act, Coat, Eye, Flow, Mood, tilt};
use crate::models::DARK;
use crate::puppet::{Hands, Look, Stage};

pub static ACTS: [Act; 4] = [
    Act { sways: &[], pose: rough, draw: dots, coat: Coat { flow: 0.5, kind: Flow::Smoke, ..ROUGH }, burst: (3, 0xd8d0ff) },
    Act { sways: &[], pose: rough, draw: dots, coat: Coat { flow: 0.5, kind: Flow::Glint, ..ROUGH }, burst: (11, 0x9a7258) },
    Act { sways: &[], pose: rough, draw: dots, coat: Coat { flow: 0.5, kind: Flow::Smoke, ..ROUGH }, burst: (1, 0x9fc4ff) },
    Act { sways: &[], pose: rough, draw: dots, coat: Coat { flow: 0.5, kind: Flow::Smoke, ..ROUGH }, burst: (11, 0x5a6a5a) },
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
