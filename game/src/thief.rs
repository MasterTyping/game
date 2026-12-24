//! 원소 도둑과, 두건이 벗겨진 꼬마 구름의 동작과 얼굴. 모형과 뼈대는 `assets/thief.py`와 `assets/cloud.py`가 만든다.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use glam::{Mat4, Quat, Vec3, Vec4};
use sim::boss::Boss;
use sim::heart::{act, wind_up};
use sim::rpg::Element;

use crate::models::{DARK, Rig, WHITE, glare, hex, instance};
use crate::puppet::{Hands, Look, Moves, Stage, Sway, Track, Track::*, hit, k, pop};
use crate::render::{BUBBLE, GLOW, Instance, PLAIN, SPRITE, VOLUME};
use crate::shapes::Shape::*;
use crate::fx::{Bulk, Style};
use crate::{clock, forms, fx};

/// 되풀이하는 동작의 틱.
const FLIT: f32 = act::FLIT as f32;
const SWAP: f32 = act::SWAP as f32;
const SLASH: f32 = act::SLASH as f32;
const LUNGE: f32 = act::LUNGE as f32;
const CROUCH: f32 = act::CROUCH as f32;
const HOP: f32 = act::HOP as f32;
const RISE: f32 = act::RISE as f32;
const SNIFFED: f32 = act::SNIFF as f32;
/// `RUSHING`에서 속이기 시작하고, 진짜로 웅크리고, 뛰쳐나가는 때.
const FAKE: f32 = act::RETREAT as f32;
const COIL: f32 = FAKE + act::FEINT as f32;
const DASH: f32 = COIL + act::WIND_UP as f32;
// 규칙이 공개하지 않은 값. `sim/src/heart.rs`의 `attack`과 `perform`에 있다.
/// STOMP: 바닥에 닿아 고리가 퍼지는 틱.
const LAND: f32 = 41.0;
/// DIVE: 다 내려온 높이. 되풀이할 때 규칙은 한 틱에 `home`으로 올린다.
const SWOOPED: f32 = 1.5;
/// SWEEP: 첫 칼을 날리는 틱과 칼 사이의 틱.
const BLADE: f32 = 40.0;
const BLADES: f32 = 7.0;
/// THROW: 던지는 사이의 틱. 그중 12틱에 놓는다.
const TOSS: f32 = 22.0;
/// BOLT: 줄을 치는 차례 사이의 틱, 줄이 번개가 되는 틱, 줄 사이의 틱.
const PASS: f32 = 85.0;
const STRIKE: f32 = 55.0;
const BOLT_GAP: f32 = 6.0;
/// BOLT: 차례마다의 줄 수. 앞의 둘은 `width / 4.5`이고 셋째는 가로줄 셋이다.
const LINES: [f32; 3] = [6.0, 6.0, 3.0];
/// SOB와 FLOOD: 줄로 알린 뒤 들이치는 틱.
const NOTICE: f32 = 40.0;
/// PAIR: 처음 쏘는 틱과 그 사이.
const FIRST: f32 = 100.0;
const VOLLEY: f32 = 50.0;

/// 도둑의 `Pose::dials`: 감은 정도, 눈을 치뜬 정도(음수면 처진다), 벌린 입, 두 손에 모은 기운, 온몸을 감는 기운.
const SHUT: usize = 0;
const BROW: usize = 1;
const MOUTH: usize = 2;
const ORB_R: usize = 3;
const ORB_L: usize = 4;
const SWIRL: usize = 5;
/// 구름은 뒤의 셋을 달리 쓴다: 흐르는 눈물, 웃는 정도, 먹구름이 된 정도.
const TEARS: usize = 3;
const GLAD: usize = 4;
const GLOOM: usize = 5;

pub const SWAYS: &[Sway] = &[
    Sway { bone: "RobeF", tip: [0.0, -0.8, -0.35], stiff: 75.0, damp: 7.0, most: 38.0 },
    Sway { bone: "RobeFR", tip: [0.32, -0.8, -0.18], stiff: 70.0, damp: 7.0, most: 38.0 },
    Sway { bone: "RobeBR", tip: [0.32, -0.8, 0.18], stiff: 62.0, damp: 6.5, most: 42.0 },
    Sway { bone: "RobeB", tip: [0.0, -0.8, 0.35], stiff: 58.0, damp: 6.0, most: 46.0 },
    Sway { bone: "RobeBL", tip: [-0.32, -0.8, 0.18], stiff: 62.0, damp: 6.5, most: 42.0 },
    Sway { bone: "RobeFL", tip: [-0.32, -0.8, -0.18], stiff: 70.0, damp: 7.0, most: 38.0 },
    Sway { bone: "FootR", tip: [0.0, -0.45, -0.1], stiff: 130.0, damp: 9.0, most: 26.0 },
    Sway { bone: "FootL", tip: [0.0, -0.45, -0.1], stiff: 115.0, damp: 9.0, most: 26.0 },
    Sway { bone: "Pouch", tip: [0.05, -0.45, -0.1], stiff: 110.0, damp: 6.0, most: 34.0 },
    Sway { bone: "Scarf1", tip: [0.2, 0.0, 0.57], stiff: 80.0, damp: 8.0, most: 30.0 },
    Sway { bone: "Scarf2", tip: [0.08, -0.08, 0.6], stiff: 60.0, damp: 7.0, most: 40.0 },
    Sway { bone: "Scarf3", tip: [0.16, 0.06, 0.63], stiff: 40.0, damp: 4.5, most: 65.0 },
    Sway { bone: "Tail1", tip: [-0.05, -0.28, 0.46], stiff: 80.0, damp: 8.0, most: 30.0 },
    Sway { bone: "Tail2", tip: [0.05, -0.05, 0.54], stiff: 46.0, damp: 5.0, most: 65.0 },
    Sway { bone: "Hood1", tip: [0.1, 0.4, 0.55], stiff: 130.0, damp: 8.0, most: 32.0 },
    Sway { bone: "Hood2", tip: [0.17, -0.6, 0.67], stiff: 70.0, damp: 4.5, most: 55.0 },
];
pub const CLOUD_SWAYS: &[Sway] = &[
    Sway { bone: "FootR", tip: [0.0, -0.35, -0.1], stiff: 95.0, damp: 6.0, most: 40.0 },
    Sway { bone: "FootL", tip: [0.0, -0.35, -0.1], stiff: 84.0, damp: 6.0, most: 40.0 },
    Sway { bone: "PuffR", tip: [0.7, 0.1, 0.1], stiff: 150.0, damp: 6.0, most: 13.0 },
    Sway { bone: "PuffL", tip: [-0.7, 0.1, 0.1], stiff: 138.0, damp: 6.0, most: 13.0 },
    Sway { bone: "Top", tip: [0.0, 0.8, 0.0], stiff: 170.0, damp: 7.0, most: 11.0 },
    Sway { bone: "Curl", tip: [0.0, 0.4, -0.2], stiff: 200.0, damp: 7.0, most: 14.0 },
    Sway { bone: "Stem", tip: [0.0, 0.5, 0.0], stiff: 110.0, damp: 4.5, most: 42.0 },
    Sway { bone: "SproutR", tip: [0.5, 0.2, 0.0], stiff: 90.0, damp: 4.0, most: 45.0 },
    Sway { bone: "SproutL", tip: [-0.5, 0.2, 0.0], stiff: 80.0, damp: 4.0, most: 45.0 },
    Sway { bone: "Scarf1", tip: [0.12, -0.35, -0.2], stiff: 65.0, damp: 6.0, most: 55.0 },
    Sway { bone: "Scarf2", tip: [-0.05, -0.42, 0.0], stiff: 48.0, damp: 5.0, most: 60.0 },
];

// 두 팔(Arm, Fore)은 토막마다 처음부터 끝까지 적고, 나머지 뼈는 몸짓 위에 덧댄다. 늘어뜨린 팔은 -58도다.

/// 원소에 휘감겨 두 바퀴 돌며 솟고, 마지막에 두 팔을 활짝 펼치며 새 모습을 드러낸다.
const CHANGE: &[Track] = &[
    Turn("Hips", &[k(0.0, 0.0, 0.0, 0.0), k(8.0, -8.0, 0.0, 0.0), k(86.0, 0.0, 720.0, 0.0), k(95.0, 0.0, 720.0, 0.0)]),
    Shift("Hips", &[k(0.0, 0.0, 0.0, 0.0), k(14.0, 0.0, -0.25, 0.0), k(62.0, 0.0, -0.1, 0.0), hit(76.0, 0.0, 0.05, 0.0), k(95.0, 0.0, 0.0, 0.0)]),
    Size("Hips", &[k(0.0, 1.0, 1.0, 1.0), k(14.0, 1.1, 0.84, 1.1), k(44.0, 0.9, 0.98, 0.9), k(68.0, 0.84, 1.0, 0.84), pop(80.0, 1.06, 0.98, 1.06), k(95.0, 1.0, 1.0, 1.0)]),
    Turn("Arm*", &[k(0.0, 0.0, 8.0, -58.0), k(14.0, 0.0, 74.0, -34.0), k(56.0, 0.0, 60.0, -10.0), k(68.0, 0.0, 84.0, -20.0), k(80.0, 0.0, -14.0, 40.0), k(95.0, 0.0, 0.0, -30.0)]),
    Turn("Fore*", &[k(0.0, 0.0, 14.0, 0.0), k(14.0, 0.0, 74.0, 0.0), k(56.0, 0.0, 50.0, 50.0), k(68.0, 0.0, 80.0, 20.0), k(80.0, 0.0, 0.0, 26.0), k(95.0, 0.0, 10.0, 6.0)]),
    Turn("Head", &[k(0.0, 0.0, 0.0, 0.0), k(14.0, -22.0, 0.0, 0.0), k(60.0, 20.0, 0.0, 0.0), k(68.0, -18.0, 0.0, 0.0), pop(78.0, 14.0, 0.0, 0.0), k(95.0, 0.0, 0.0, 0.0)]),
    Dial(SHUT, &[k(0.0, 0.0, 0.0, 0.0), k(12.0, 1.0, 0.0, 0.0), k(70.0, 1.0, 0.0, 0.0), k(78.0, 0.0, 0.0, 0.0)]),
    Dial(MOUTH, &[k(70.0, 0.0, 0.0, 0.0), k(78.0, 1.0, 0.0, 0.0), k(95.0, 0.2, 0.0, 0.0)]),
    Dial(SWIRL, &[k(0.0, 0.3, 0.0, 0.0), k(20.0, 1.0, 0.0, 0.0), k(74.0, 1.0, 0.0, 0.0), k(95.0, 0.1, 0.0, 0.0)]),
];

/// 한쪽으로 몸을 비틀어 감았다가 반대쪽까지 훑는다. 35에 첫 칼을, 70에 마지막 칼을 날린다. 휘두르는 팔은 도는 쪽의 반대편이다.
macro_rules! sweep {
    ($s:literal, $near:literal, $far:literal) => {
        &[
            Turn("Hips", &[k(0.0, 0.0, 0.0, 0.0), k(27.0, 6.0, -16.0 * $s, -8.0 * $s), hit(35.0, -10.0, -18.0 * $s, 0.0), k(70.0, -10.0, 22.0 * $s, 4.0 * $s), k(76.0, -6.0, 26.0 * $s, 8.0 * $s), k(100.0, 0.0, 0.0, 0.0)]),
            Turn("Chest", &[k(0.0, 0.0, 0.0, 0.0), k(27.0, 4.0, -30.0 * $s, 0.0), hit(35.0, -6.0, -22.0 * $s, 0.0), k(70.0, -6.0, 28.0 * $s, 0.0), pop(82.0, 0.0, 34.0 * $s, 0.0), k(100.0, 0.0, 0.0, 0.0)]),
            // 눈은 늘 사람을 본다.
            Turn("Head", &[k(0.0, 0.0, 0.0, 0.0), k(27.0, 0.0, 38.0 * $s, 0.0), hit(35.0, 10.0, 34.0 * $s, 0.0), k(70.0, 10.0, -40.0 * $s, 0.0), k(100.0, 0.0, 0.0, 0.0)]),
            Turn(concat!("Arm", $near), &[k(0.0, 0.0, 8.0 * $s, -58.0 * $s), k(27.0, 0.0, 22.0 * $s, 44.0 * $s), k(35.0, 0.0, 26.0 * $s, -6.0 * $s), k(70.0, 0.0, 80.0 * $s, -8.0 * $s), k(84.0, 0.0, 84.0 * $s, -20.0 * $s), k(100.0, 0.0, 8.0 * $s, -58.0 * $s)]),
            Turn(concat!("Fore", $near), &[k(0.0, 0.0, 14.0 * $s, 0.0), k(27.0, 0.0, -6.0 * $s, 40.0 * $s), k(35.0, 0.0, 14.0 * $s, 0.0), k(70.0, 0.0, 18.0 * $s, 0.0), k(100.0, 0.0, 14.0 * $s, 0.0)]),
            Shift(concat!("Hand", $near), &[k(8.0, 0.0, 0.0, 0.0), k(27.0, 0.24 * $s, 0.0, 0.0), k(70.0, 0.16 * $s, 0.0, 0.0), k(84.0, 0.0, 0.0, 0.0)]),
            Turn(concat!("Arm", $far), &[k(0.0, 0.0, -8.0 * $s, 58.0 * $s), k(27.0, 0.0, -66.0 * $s, 16.0 * $s), k(35.0, 0.0, 10.0 * $s, 6.0 * $s), k(74.0, 0.0, 44.0 * $s, 20.0 * $s), k(100.0, 0.0, -8.0 * $s, 58.0 * $s)]),
            Turn(concat!("Fore", $far), &[k(0.0, 0.0, -14.0 * $s, 0.0), k(27.0, 0.0, -30.0 * $s, 0.0), k(40.0, 0.0, 0.0, 0.0), k(100.0, 0.0, -14.0 * $s, 0.0)]),
        ]
    };
}
const SWEEP_RIGHT: &[Track] = sweep!(1.0, "R", "L");
const SWEEP_LEFT: &[Track] = sweep!(-1.0, "L", "R");

/// 33틱까지 용수철처럼 웅크렸다가 38틱에 튀어 나가 엎드려 몸을 던지고, 72틱에 뒤로 젖혀 멈춘다. 80틱마다 되풀이한다.
const DIVE: &[Track] = &[
    Turn("Hips", &[k(0.0, 0.0, 0.0, 0.0), k(30.0, 26.0, 0.0, 0.0), k(33.0, 30.0, 0.0, 0.0), k(43.0, -56.0, 0.0, 0.0), k(66.0, -60.0, 0.0, 0.0), k(77.0, 14.0, 0.0, 0.0), k(80.0, 0.0, 0.0, 0.0)]),
    Shift("Hips", &[k(0.0, 0.0, 0.0, 0.0), k(33.0, 0.0, -0.1, 0.35), k(43.0, 0.0, 0.25, -0.2), k(66.0, 0.0, 0.25, -0.2), k(80.0, 0.0, 0.0, 0.0)]),
    Size("Hips", &[k(0.0, 1.0, 1.0, 1.0), k(32.0, 1.12, 0.82, 1.12), k(43.0, 0.88, 1.2, 0.88), k(66.0, 0.94, 1.1, 0.94), k(77.0, 1.05, 0.93, 1.05), k(80.0, 1.0, 1.0, 1.0)]),
    Turn("Chest", &[k(0.0, 0.0, 0.0, 0.0), k(32.0, -16.0, 0.0, 0.0), k(43.0, 12.0, 0.0, 0.0), k(66.0, 13.0, 0.0, 0.0), k(80.0, 0.0, 0.0, 0.0)]),
    Turn("Head", &[k(0.0, 0.0, 0.0, 0.0), k(32.0, -14.0, 0.0, 0.0), k(43.0, 32.0, 0.0, 0.0), k(66.0, 34.0, 0.0, 0.0), k(77.0, -6.0, 0.0, 0.0), k(80.0, 0.0, 0.0, 0.0)]),
    Turn("Arm*", &[k(0.0, 0.0, 8.0, -58.0), k(30.0, 0.0, -56.0, -16.0), k(33.0, 0.0, -64.0, -10.0), k(43.0, 0.0, 34.0, 30.0), k(66.0, 0.0, 28.0, 26.0), k(77.0, 0.0, 10.0, 6.0), k(80.0, 0.0, 8.0, -58.0)]),
    Turn("Fore*", &[k(0.0, 0.0, 14.0, 0.0), k(32.0, 0.0, 20.0, 30.0), k(43.0, 0.0, 10.0, 16.0), k(66.0, 0.0, 10.0, 16.0), k(80.0, 0.0, 14.0, 0.0)]),
    // 젖힘을 등에 나눠 활처럼 휜다. 목 하나로 젖히면 두건이 등에 박힌다.
    Turn("Spine", &[k(33.0, 0.0, 0.0, 0.0), k(43.0, 14.0, 0.0, 0.0), k(66.0, 15.0, 0.0, 0.0), k(77.0, 0.0, 0.0, 0.0)]),
    Turn("Hand*", &[k(33.0, 0.0, 0.0, 0.0), k(43.0, 0.0, 0.0, 26.0), k(66.0, 0.0, 0.0, 26.0), k(77.0, 0.0, 0.0, 0.0)]),
    Turn("Foot*", &[k(0.0, 0.0, 0.0, 0.0), k(32.0, 40.0, 0.0, 0.0), k(43.0, -26.0, 0.0, 0.0), k(66.0, -26.0, 0.0, 0.0), k(77.0, 24.0, 0.0, 0.0), k(80.0, 0.0, 0.0, 0.0)]),
    Dial(BROW, &[k(0.0, 0.6, 0.0, 0.0), k(30.0, 1.0, 0.0, 0.0), k(80.0, 0.6, 0.0, 0.0)]),
    Dial(ORB_R, &[k(4.0, 0.0, 0.0, 0.0), k(34.0, 1.0, 0.0, 0.0), k(38.0, 0.9, 0.0, 0.0), k(43.0, 0.0, 0.0, 0.0)]),
    Dial(ORB_L, &[k(4.0, 0.0, 0.0, 0.0), k(34.0, 1.0, 0.0, 0.0), k(38.0, 0.9, 0.0, 0.0), k(43.0, 0.0, 0.0, 0.0)]),
    Dial(SHUT, &[k(8.0, 0.0, 0.0, 0.0), k(28.0, 0.45, 0.0, 0.0), k(37.0, 0.45, 0.0, 0.0), k(43.0, 0.0, 0.0, 0.0)]),
    Dial(MOUTH, &[k(33.0, 0.0, 0.0, 0.0), k(43.0, 1.0, 0.0, 0.0), k(64.0, 1.0, 0.0, 0.0), k(78.0, 0.0, 0.0, 0.0)]),
];

/// 한 손씩 번갈아 머리 위로 던진다. 22틱마다 되풀이하며 12틱에 놓는다. 한쪽의 끝이 다른 쪽의 처음이다.
macro_rules! toss {
    ($s:literal, $near:literal, $far:literal, $orb:expr) => {
        &[
            Turn("Hips", &[k(0.0, 4.0, -8.0 * $s, -5.0 * $s), k(4.0, 10.0, -14.0 * $s, -9.0 * $s), k(12.0, -10.0, 12.0 * $s, 7.0 * $s), k(22.0, 4.0, 8.0 * $s, 5.0 * $s)]),
            Shift("Hips", &[k(0.0, 0.0, 0.0, 0.0), k(4.0, 0.0, -0.14, 0.0), k(12.0, 0.0, 0.16, 0.0), k(22.0, 0.0, 0.0, 0.0)]),
            Turn("Chest", &[k(0.0, 4.0, -20.0 * $s, 0.0), k(4.0, 14.0, -32.0 * $s, 0.0), k(12.0, -14.0, 20.0 * $s, 0.0), k(22.0, 4.0, 20.0 * $s, 0.0)]),
            Turn("Head", &[k(0.0, 6.0, 14.0 * $s, 0.0), k(4.0, 0.0, 26.0 * $s, 0.0), k(12.0, 18.0, -14.0 * $s, 0.0), k(22.0, 6.0, -14.0 * $s, 0.0)]),
            Turn(concat!("Arm", $near), &[k(0.0, 0.0, -24.0 * $s, 0.0), k(4.0, 0.0, -44.0 * $s, 4.0 * $s), k(12.0, 0.0, 4.0 * $s, 44.0 * $s), k(22.0, 0.0, 34.0 * $s, -44.0 * $s)]),
            Turn(concat!("Fore", $near), &[k(0.0, 0.0, 10.0 * $s, 58.0 * $s), k(4.0, 0.0, 0.0, 84.0 * $s), k(12.0, 0.0, 10.0 * $s, 22.0 * $s), k(22.0, 0.0, 34.0 * $s, 0.0)]),
            Turn(concat!("Arm", $far), &[k(0.0, 0.0, -34.0 * $s, 44.0 * $s), k(8.0, 0.0, -52.0 * $s, 10.0 * $s), k(22.0, 0.0, 24.0 * $s, 0.0)]),
            Turn(concat!("Fore", $far), &[k(0.0, 0.0, -34.0 * $s, 0.0), k(8.0, 0.0, -20.0 * $s, -10.0 * $s), k(22.0, 0.0, -10.0 * $s, -58.0 * $s)]),
            // 큰 머리를 비켜 가게 팔을 조금 늘여 뻗는다.
            Shift(concat!("Hand", $near), &[k(4.0, 0.0, 0.0, 0.0), k(12.0, 0.2 * $s, 0.0, 0.0), k(20.0, 0.0, 0.0, 0.0)]),
            Dial($orb, &[k(0.0, 0.7, 0.0, 0.0), k(4.0, 1.0, 0.0, 0.0), k(12.0, 0.9, 0.0, 0.0), k(13.0, 0.0, 0.0, 0.0)]),
            Dial(ORB_R + ORB_L - $orb, &[k(2.0, 0.0, 0.0, 0.0), k(22.0, 0.7, 0.0, 0.0)]),
            Dial(MOUTH, &[k(4.0, 0.1, 0.0, 0.0), k(12.0, 0.8, 0.0, 0.0), k(22.0, 0.1, 0.0, 0.0)]),
        ]
    };
}
const TOSS_RIGHT: &[Track] = toss!(1.0, "R", "L", ORB_R);
const TOSS_LEFT: &[Track] = toss!(-1.0, "L", "R", ORB_L);

/// 다 던지고 어깨를 들썩이며 웃는다.
const JEER: &[Track] = &[
    Turn("Arm*", &[k(0.0, 0.0, -14.0, -50.0)]),
    Turn("Fore*", &[k(0.0, 0.0, 100.0, -20.0)]),
    Turn("Chest", &[k(0.0, 10.0, 0.0, 0.0)]),
    Turn("Head", &[k(0.0, 12.0, 0.0, 0.0)]),
    Dial(SHUT, &[k(0.0, 0.5, 0.0, 0.0)]),
];

/// 두 팔을 가슴에 모아 기운을 뭉쳤다가 45틱에 활짝 펼쳐 장치를 세운다.
const GUARD: &[Track] = &[
    Turn("Hips", &[k(0.0, 0.0, 0.0, 0.0), k(36.0, -10.0, 0.0, 0.0), k(45.0, 12.0, 0.0, 0.0), k(75.0, 0.0, 0.0, 0.0)]),
    Shift("Hips", &[k(0.0, 0.0, 0.0, 0.0), k(36.0, 0.0, -0.18, 0.0), k(45.0, 0.0, 0.25, 0.0), k(75.0, 0.0, 0.0, 0.0)]),
    Size("Hips", &[k(0.0, 1.0, 1.0, 1.0), k(36.0, 1.08, 0.88, 1.08), k(45.0, 0.94, 1.1, 0.94), k(66.0, 1.0, 1.0, 1.0)]),
    Turn("Chest", &[k(0.0, 0.0, 0.0, 0.0), k(36.0, -16.0, 0.0, 0.0), k(45.0, 16.0, 0.0, 0.0), k(75.0, 0.0, 0.0, 0.0)]),
    Turn("Head", &[k(0.0, 0.0, 0.0, 0.0), k(36.0, 14.0, 0.0, 0.0), k(45.0, 10.0, 0.0, 0.0), k(75.0, 0.0, 0.0, 0.0)]),
    Turn("Arm*", &[k(0.0, 0.0, 8.0, -58.0), k(30.0, 0.0, 74.0, -8.0), k(38.0, 0.0, 82.0, -14.0), k(45.0, 0.0, -18.0, 22.0), k(58.0, 0.0, -14.0, 16.0), k(75.0, 0.0, 8.0, -58.0)]),
    Turn("Fore*", &[k(0.0, 0.0, 14.0, 0.0), k(30.0, 0.0, 66.0, 6.0), k(38.0, 0.0, 74.0, 0.0), k(45.0, 0.0, -8.0, 14.0), k(75.0, 0.0, 14.0, 0.0)]),
    Turn("Hand*", &[k(38.0, 0.0, 0.0, 0.0), k(45.0, 0.0, 0.0, 50.0), k(62.0, 0.0, 0.0, 40.0), k(75.0, 0.0, 0.0, 0.0)]),
    Dial(ORB_R, &[k(4.0, 0.0, 0.0, 0.0), k(38.0, 1.1, 0.0, 0.0), k(46.0, 1.0, 0.0, 0.0), k(52.0, 0.0, 0.0, 0.0)]),
    Dial(ORB_L, &[k(4.0, 0.0, 0.0, 0.0), k(38.0, 1.1, 0.0, 0.0), k(46.0, 1.0, 0.0, 0.0), k(52.0, 0.0, 0.0, 0.0)]),
    Dial(SHUT, &[k(16.0, 0.0, 0.0, 0.0), k(28.0, 1.0, 0.0, 0.0), k(41.0, 1.0, 0.0, 0.0), k(45.0, 0.0, 0.0, 0.0)]),
    Dial(MOUTH, &[k(40.0, 0.0, 0.0, 0.0), k(46.0, 1.0, 0.0, 0.0), k(70.0, 0.0, 0.0, 0.0)]),
];

/// 두 손바닥으로 유리구슬을 밑에서부터 떠올려 40틱에 머리 위로 치켜들고, 50틱에 지휘할 자리로 벌린다. 0은 늘어뜨린 팔이다.
const RAISE: &[Track] = &[
    Turn("Hips", &[k(0.0, 0.0, 0.0, 0.0), k(12.0, -10.0, 0.0, 0.0), k(40.0, 8.0, 0.0, 0.0), k(50.0, 0.0, 0.0, 0.0)]),
    Shift("Hips", &[k(0.0, 0.0, 0.0, 0.0), k(12.0, 0.0, -0.18, 0.0), k(40.0, 0.0, 0.2, 0.0), k(50.0, 0.0, 0.0, 0.0)]),
    Size("Hips", &[k(0.0, 1.0, 1.0, 1.0), k(12.0, 1.08, 0.88, 1.08), k(40.0, 0.95, 1.08, 0.95), k(50.0, 1.0, 1.0, 1.0)]),
    Turn("Head", &[k(0.0, 0.0, 0.0, 0.0), k(12.0, -12.0, 0.0, 0.0), k(40.0, 14.0, 0.0, 0.0), k(50.0, 4.0, 0.0, 0.0)]),
    Turn("Arm*", &[k(0.0, 0.0, 8.0, -58.0), k(12.0, 0.0, 34.0, -52.0), k(40.0, 0.0, 14.0, 42.0), k(50.0, 0.0, 20.0, 14.0)]),
    Turn("Fore*", &[k(0.0, 0.0, 14.0, 0.0), k(12.0, 0.0, 16.0, 10.0), k(40.0, 0.0, 0.0, 14.0), k(50.0, 0.0, 14.0, 22.0)]),
    Turn("Hand*", &[k(0.0, 0.0, 0.0, 0.0), k(12.0, 0.0, 0.0, 40.0), k(40.0, 0.0, 0.0, 34.0), k(50.0, 0.0, 0.0, 10.0)]),
    Dial(SWIRL, &[k(0.0, 0.0, 0.0, 0.0), k(30.0, 0.5, 0.0, 0.0), k(50.0, 0.2, 0.0, 0.0)]),
    Dial(MOUTH, &[k(0.0, 0.0, 0.0, 0.0), k(40.0, 0.8, 0.0, 0.0), k(50.0, 0.4, 0.0, 0.0)]),
];

/// 무릎을 접고 두 주먹을 치켜들며 솟았다가 온몸으로 찍는다. `HOP`마다 되풀이한다.
const STOMP: &[Track] = &[
    Turn("Hips", &[k(0.0, 0.0, 0.0, 0.0), k(28.0, 14.0, 0.0, 0.0), hit(LAND, -14.0, 0.0, 0.0), k(HOP, 0.0, 0.0, 0.0)]),
    Shift("Hips", &[k(0.0, 0.0, 0.0, 0.0), k(RISE, 0.0, 0.1, 0.0), hit(LAND, 0.0, -0.08, 0.0), k(HOP, 0.0, 0.0, 0.0)]),
    Size("Hips", &[k(0.0, 1.04, 0.94, 1.04), k(15.0, 0.9, 1.14, 0.9), k(RISE + 1.0, 0.9, 1.12, 0.9), k(LAND + 1.0, 1.22, 0.74, 1.22), k(HOP, 1.04, 0.94, 1.04)]),
    Turn("Chest", &[k(0.0, 0.0, 0.0, 0.0), k(30.0, 18.0, 0.0, 0.0), hit(LAND, -14.0, 0.0, 0.0), k(HOP, 0.0, 0.0, 0.0)]),
    Turn("Head", &[k(0.0, 0.0, 0.0, 0.0), k(30.0, -20.0, 0.0, 0.0), hit(LAND, 16.0, 0.0, 0.0), k(HOP, 0.0, 0.0, 0.0)]),
    Turn("Arm*", &[k(0.0, 0.0, 20.0, -40.0), k(25.0, 0.0, 22.0, 38.0), k(RISE, 0.0, 12.0, 44.0), k(LAND, 0.0, 34.0, -26.0), k(HOP, 0.0, 20.0, -40.0)]),
    Turn("Fore*", &[k(0.0, 0.0, 14.0, 0.0), k(25.0, 0.0, 14.0, 26.0), k(LAND, 0.0, 6.0, -8.0), k(HOP, 0.0, 14.0, 0.0)]),
    Shift("Hand*", &[k(8.0, 0.0, 0.0, 0.0), k(28.0, 0.2, 0.0, 0.0), hit(LAND, 0.05, 0.0, 0.0), k(HOP, 0.0, 0.0, 0.0)]),
    Turn("Foot*", &[k(0.0, 0.0, 0.0, 0.0), k(23.0, 50.0, 0.0, 0.0), k(RISE, 54.0, 0.0, 0.0), hit(LAND - 1.0, 0.0, 0.0, 0.0)]),
    Dial(ORB_R, &[k(4.0, 0.0, 0.0, 0.0), k(RISE, 0.9, 0.0, 0.0), k(LAND, 1.0, 0.0, 0.0), k(LAND + 3.0, 0.0, 0.0, 0.0)]),
    Dial(ORB_L, &[k(4.0, 0.0, 0.0, 0.0), k(RISE, 0.9, 0.0, 0.0), k(LAND, 1.0, 0.0, 0.0), k(LAND + 3.0, 0.0, 0.0, 0.0)]),
    Dial(MOUTH, &[k(30.0, 0.0, 0.0, 0.0), k(LAND, 1.0, 0.0, 0.0), k(HOP, 0.0, 0.0, 0.0)]),
];

/// 볼링하듯 뒤에서 앞으로 낮게 굴린다. 25틱마다 손을 바꾸며 15틱에 놓는다.
macro_rules! roll {
    ($s:literal, $near:literal, $far:literal, $orb:expr) => {
        &[
            Turn("Hips", &[k(0.0, 0.0, -6.0 * $s, 0.0), k(6.0, 8.0, -20.0 * $s, -8.0 * $s), k(15.0, -20.0, 14.0 * $s, 6.0 * $s), k(25.0, 0.0, 6.0 * $s, 0.0)]),
            Shift("Hips", &[k(0.0, 0.0, 0.0, 0.0), k(6.0, 0.0, 0.05, 0.12), k(15.0, 0.0, -0.16, -0.2), k(25.0, 0.0, 0.0, 0.0)]),
            Turn("Chest", &[k(0.0, 0.0, -14.0 * $s, 0.0), k(6.0, 4.0, -34.0 * $s, 0.0), k(15.0, -8.0, 24.0 * $s, 0.0), k(25.0, 0.0, 14.0 * $s, 0.0)]),
            Turn("Head", &[k(0.0, 0.0, 10.0 * $s, 0.0), k(6.0, 0.0, 40.0 * $s, 0.0), k(15.0, 18.0, -20.0 * $s, 0.0), k(25.0, 0.0, -10.0 * $s, 0.0)]),
            Turn(concat!("Arm", $near), &[k(0.0, -20.0, 0.0, -56.0 * $s), k(6.0, -70.0, 0.0, -50.0 * $s), k(15.0, 70.0, 0.0, -58.0 * $s), k(19.0, 86.0, 0.0, -50.0 * $s), k(25.0, 10.0, 0.0, -44.0 * $s)]),
            Turn(concat!("Arm", $far), &[k(0.0, 10.0, 0.0, 44.0 * $s), k(12.0, 0.0, 0.0, -4.0 * $s), k(25.0, -20.0, 0.0, 56.0 * $s)]),
            Turn("Fore*", &[k(0.0, 0.0, 12.0, 0.0)]),
            Dial($orb, &[k(0.0, 0.5, 0.0, 0.0), k(6.0, 1.0, 0.0, 0.0), k(15.0, 1.0, 0.0, 0.0), k(17.0, 0.0, 0.0, 0.0)]),
            Dial(ORB_R + ORB_L - $orb, &[k(8.0, 0.0, 0.0, 0.0), k(25.0, 0.5, 0.0, 0.0)]),
        ]
    };
}
const ROLL_RIGHT: &[Track] = roll!(1.0, "R", "L", ORB_R);
const ROLL_LEFT: &[Track] = roll!(-1.0, "L", "R", ORB_L);

/// 망토로 몸을 휘감아 돌며 실처럼 가늘어져 사라지고, 옮겨 간 자리에서 튀어나와 한 손을 치켜들었다가 비스듬히 벤다.
const BLINKING: &[Track] = &[
    Turn("Hips", &[k(0.0, 0.0, 0.0, 0.0), k(8.0, 0.0, -24.0, 0.0), k(SWAP - 2.0, 0.0, 330.0, 0.0), k(SWAP + 8.0, 0.0, 360.0, 0.0), k(SLASH - 12.0, 8.0, 340.0, -6.0), k(SLASH + 2.0, -14.0, 384.0, 6.0), k(FLIT - 8.0, -10.0, 380.0, 4.0), k(FLIT, 0.0, 360.0, 0.0)]),
    Shift("Hips", &[k(SWAP + 8.0, 0.0, 0.0, 0.0), k(SLASH - 12.0, 0.0, 0.15, 0.2), k(SLASH + 2.0, 0.0, -0.1, -0.3), k(FLIT, 0.0, 0.0, 0.0)]),
    Size("Hips", &[k(0.0, 1.0, 1.0, 1.0), k(8.0, 1.12, 0.86, 1.12), k(28.0, 0.6, 1.16, 0.6), k(SWAP - 1.0, 0.01, 0.01, 0.01), k(SWAP, 0.01, 0.01, 0.01), k(SWAP + 9.0, 1.08, 1.08, 1.08), k(SWAP + 16.0, 1.0, 1.0, 1.0)]),
    Turn("Chest", &[k(SWAP + 12.0, 0.0, 0.0, 0.0), k(SLASH - 12.0, 8.0, -16.0, 0.0), k(SLASH + 2.0, -10.0, 16.0, 0.0), k(FLIT, 0.0, 0.0, 0.0)]),
    Turn("Head", &[k(0.0, 0.0, 0.0, 0.0), k(18.0, -30.0, 0.0, 0.0), k(SWAP, -30.0, 0.0, 0.0), k(SWAP + 11.0, 10.0, 0.0, 0.0), k(SLASH - 12.0, 0.0, 26.0, 0.0), k(SLASH + 2.0, 14.0, -30.0, 0.0), k(FLIT, 0.0, 0.0, 0.0)]),
    Turn("ArmR", &[k(0.0, 0.0, 8.0, -58.0), k(8.0, 0.0, -20.0, 0.0), k(20.0, 0.0, 88.0, -20.0), k(SWAP, 0.0, 88.0, -20.0), k(SWAP + 12.0, 0.0, 10.0, 34.0), k(SLASH - 12.0, 0.0, -34.0, 42.0), k(SLASH + 2.0, 0.0, 68.0, -14.0), k(FLIT - 8.0, 0.0, 66.0, -24.0), k(FLIT, 0.0, 8.0, -58.0)]),
    Turn("ForeR", &[k(0.0, 0.0, 14.0, 0.0), k(8.0, 0.0, 10.0, 20.0), k(20.0, 0.0, 90.0, 0.0), k(SWAP, 0.0, 90.0, 0.0), k(SWAP + 12.0, 0.0, 0.0, 20.0), k(SLASH - 12.0, 0.0, -10.0, 34.0), k(SLASH + 2.0, 0.0, 10.0, 0.0), k(FLIT, 0.0, 14.0, 0.0)]),
    Turn("ArmL", &[k(0.0, 0.0, -8.0, 58.0), k(8.0, 0.0, 20.0, 0.0), k(20.0, 0.0, -88.0, 20.0), k(SWAP, 0.0, -88.0, 20.0), k(SWAP + 12.0, 0.0, 10.0, -34.0), k(SLASH - 12.0, 0.0, -56.0, 6.0), k(SLASH + 2.0, 0.0, 34.0, 10.0), k(FLIT, 0.0, -8.0, 58.0)]),
    Turn("ForeL", &[k(0.0, 0.0, -14.0, 0.0), k(8.0, 0.0, -10.0, -20.0), k(20.0, 0.0, -90.0, 0.0), k(SWAP, 0.0, -90.0, 0.0), k(SWAP + 12.0, 0.0, 0.0, -20.0), k(SLASH - 12.0, 0.0, -10.0, 0.0), k(FLIT, 0.0, -14.0, 0.0)]),
    Shift("HandR", &[k(SWAP + 12.0, 0.0, 0.0, 0.0), k(SLASH - 12.0, 0.2, 0.0, 0.0), k(SLASH + 2.0, 0.2, 0.0, 0.0), k(FLIT, 0.0, 0.0, 0.0)]),
    Dial(ORB_R, &[k(SWAP + 10.0, 0.0, 0.0, 0.0), k(SLASH - 10.0, 1.1, 0.0, 0.0), k(SLASH - 1.0, 1.0, 0.0, 0.0), k(SLASH + 1.0, 0.0, 0.0, 0.0)]),
    Dial(SWIRL, &[k(4.0, 0.0, 0.0, 0.0), k(16.0, 0.8, 0.0, 0.0), k(SWAP, 0.8, 0.0, 0.0), k(SWAP + 16.0, 0.0, 0.0, 0.0)]),
    Dial(MOUTH, &[k(SWAP, 0.0, 0.0, 0.0), k(SWAP + 8.0, 0.6, 0.0, 0.0), k(SLASH - 12.0, 0.1, 0.0, 0.0), k(SLASH, 1.0, 0.0, 0.0), k(FLIT, 0.0, 0.0, 0.0)]),
];

/// 사라졌다 나타나는 동작 `blink`에서 몸이 보이는 정도와 몸을 덮은 유리막의 정도. 옮겨 가는 틱에는 보이지 않는다.
fn fading(b: &Boss, blink: u32) -> (f32, f32) {
    let t = (b.ticks % act::FLIT) as f32;
    if b.act != blink || b.dazed > 0 || b.hp <= 0.0 {
        (1.0, 0.0)
    } else if t < SWAP {
        (1.0 - ramp(t, 18.0, SWAP - 2.0), ramp(t, 8.0, 18.0))
    } else {
        (ramp(t, SWAP, SWAP + 9.0), 1.0 - ramp(t, SWAP + 9.0, SWAP + 17.0))
    }
}

/// `first`부터 그린 몸을 `fading`만큼 유리막으로 덮는다. 막이 살갗 밖으로 배어 나와 몸을 다 덮으면, 얼굴과 부품까지 비치는 허깨비만 남아 옅어진다.
pub(crate) fn glaze(s: &mut Stage, b: &Boss, blink: u32, first: usize, at: Vec3) -> f32 {
    let (solid, film) = fading(b, blink);
    if film > 0.0 {
        let swell = Mat4::from_translation(at) * Mat4::from_scale(Vec3::splat(0.99 + 0.04 * film)) * Mat4::from_translation(-at);
        // 빛을 담은 판과 상자는 막을 입히면 네모난 유리가 된다.
        let solids = s.out[first..].iter().filter(|part| part.material != SPRITE && part.material != VOLUME);
        let glass: Vec<_> = solids.map(|part| Instance { model: swell * part.model, color: part.color.truncate().extend(part.color.w * film * solid), material: BUBBLE, ..*part }).collect();
        if solid < 1.0 {
            s.out.truncate(first);
        }
        s.out.extend(glass);
    }
    solid
}

/// 엎드려 망토를 연처럼 펼친 자세.
const GLIDE: &[Track] = &[
    Turn("Hips", &[k(0.0, -56.0, 0.0, 0.0)]),
    Turn("Spine", &[k(0.0, 14.0, 0.0, 0.0)]),
    Turn("Chest", &[k(0.0, 11.0, 0.0, 0.0)]),
    Turn("Head", &[k(0.0, 30.0, 0.0, 0.0)]),
    Turn("Arm*", &[k(0.0, 0.0, -8.0, 10.0)]),
    Turn("Fore*", &[k(0.0, 0.0, -10.0, 4.0)]),
    Turn("Foot*", &[k(0.0, -14.0, 0.0, 0.0)]),
    Dial(BROW, &[k(0.0, 0.8, 0.0, 0.0)]),
];

/// 날다가 몸을 젖혀 망토를 치켜들고 앞으로 털어 바람 칼을 날린다. 0이 날리는 때이고 `GLIDE` 위에 덧댄다.
const FLING: &[Track] = &[
    Turn("Hips", &[k(-22.0, 0.0, 0.0, 0.0), k(-9.0, 34.0, 0.0, 0.0), k(1.0, -10.0, 0.0, 0.0), k(16.0, 0.0, 0.0, 0.0)]),
    Turn("Arm*", &[k(-22.0, 0.0, 0.0, 0.0), k(-10.0, 0.0, -26.0, 30.0), k(1.0, 0.0, 56.0, -6.0), k(6.0, 0.0, 56.0, -8.0), k(18.0, 0.0, 0.0, 0.0)]),
    Turn("Head", &[k(-22.0, 0.0, 0.0, 0.0), k(-9.0, -20.0, 0.0, 0.0), k(1.0, 6.0, 0.0, 0.0), k(16.0, 0.0, 0.0, 0.0)]),
    Dial(ORB_R, &[k(-20.0, 0.0, 0.0, 0.0), k(-5.0, 1.0, 0.0, 0.0), k(-1.0, 1.0, 0.0, 0.0), k(1.0, 0.0, 0.0, 0.0)]),
    Dial(ORB_L, &[k(-20.0, 0.0, 0.0, 0.0), k(-5.0, 1.0, 0.0, 0.0), k(-1.0, 1.0, 0.0, 0.0), k(1.0, 0.0, 0.0, 0.0)]),
    Dial(MOUTH, &[k(-22.0, 0.3, 0.0, 0.0), k(-8.0, 0.1, 0.0, 0.0), k(0.0, 1.0, 0.0, 0.0), k(16.0, 0.3, 0.0, 0.0)]),
];

/// 한 손을 하늘로 뻗어 줄을 긋고, 온몸으로 바닥을 가리켜 번개를 내리꽂는다. 줄이 다 칠 때까지 가리킨다.
const BOLTS: &[Track] = &[
    Turn("Hips", &[k(0.0, 0.0, 0.0, 0.0), k(20.0, 8.0, -4.0, 6.0), k(STRIKE - 12.0, 12.0, -6.0, 8.0), k(STRIKE, -12.0, 16.0, 6.0), k(PASS, -10.0, 14.0, 5.0)]),
    Shift("Hips", &[k(0.0, 0.0, 0.0, 0.0), k(STRIKE - 12.0, 0.0, 0.3, 0.0), k(STRIKE, 0.0, -0.1, 0.0), k(PASS, 0.0, -0.05, 0.0)]),
    Turn("Chest", &[k(0.0, 0.0, 0.0, 0.0), k(STRIKE - 12.0, 12.0, -6.0, 4.0), k(STRIKE, -10.0, 24.0, 0.0), k(PASS, -10.0, 22.0, 0.0)]),
    Turn("Head", &[k(0.0, 0.0, 0.0, 0.0), k(18.0, 12.0, 0.0, 8.0), k(STRIKE - 12.0, 12.0, 0.0, 10.0), k(STRIKE, 10.0, -18.0, 0.0), k(PASS, 10.0, -18.0, 0.0)]),
    Turn("ArmR", &[k(0.0, 0.0, 8.0, -58.0), k(18.0, 0.0, 6.0, 46.0), k(STRIKE - 12.0, 0.0, -6.0, 50.0), k(STRIKE, 0.0, 62.0, -6.0), k(PASS, 0.0, 62.0, -10.0)]),
    Turn("ForeR", &[k(0.0, 0.0, 14.0, 0.0), k(18.0, 0.0, 0.0, 20.0), k(STRIKE, 0.0, 0.0, 0.0), k(PASS, 0.0, 0.0, 0.0)]),
    Shift("HandR", &[k(4.0, 0.0, 0.0, 0.0), k(18.0, 0.26, 0.0, 0.0), k(PASS, 0.2, 0.0, 0.0)]),
    Turn("ArmL", &[k(0.0, 0.0, -8.0, 58.0), k(18.0, 0.0, -40.0, 34.0), k(STRIKE - 12.0, 0.0, -40.0, 34.0), k(STRIKE, 0.0, 40.0, 0.0), k(PASS, 0.0, 40.0, 4.0)]),
    Turn("ForeL", &[k(0.0, 0.0, -14.0, 0.0), k(18.0, 0.0, -30.0, 0.0), k(STRIKE, 0.0, 0.0, 0.0)]),
    Dial(ORB_R, &[k(2.0, 0.0, 0.0, 0.0), k(STRIKE - 14.0, 1.3, 0.0, 0.0), k(STRIKE, 1.0, 0.0, 0.0), k(PASS, 0.7, 0.0, 0.0)]),
    Dial(MOUTH, &[k(STRIKE - 6.0, 0.0, 0.0, 0.0), k(STRIKE, 1.0, 0.0, 0.0), k(PASS, 0.7, 0.0, 0.0)]),
];

/// 끝으로 물러나 자세를 낮추고, 뛰쳐나갈 듯 움찔하고는 멈춰 갸웃하며 웃는다. `COIL`부터는 진짜로 깊이 웅크렸다가 `DASH`에 뛰쳐나가 그대로 들이받는다.
const RUSHING: &[Track] = &[
    Turn("Hips", &[
        k(0.0, 0.0, 0.0, 0.0), k(20.0, 0.0, 0.0, 0.0), k(FAKE, 10.0, 0.0, 0.0), k(FAKE + 18.0, 22.0, 0.0, 0.0), k(FAKE + 28.0, -34.0, 0.0, 0.0), k(FAKE + 36.0, 14.0, 0.0, 8.0), k(COIL, 10.0, 0.0, 0.0),
        k(COIL + 40.0, 28.0, 0.0, 0.0), k(DASH - 5.0, 32.0, 0.0, 0.0), k(DASH + 5.0, -50.0, 0.0, 0.0),
    ]),
    Shift("Hips", &[k(20.0, 0.0, 0.0, 0.0), k(FAKE, 0.0, 0.0, 0.1), k(FAKE + 18.0, 0.0, 0.0, 0.25), k(FAKE + 28.0, 0.0, 0.0, -0.3), k(FAKE + 36.0, 0.0, 0.0, 0.15), k(COIL, 0.0, 0.0, 0.1), k(DASH - 5.0, 0.0, -0.1, 0.4), k(DASH + 5.0, 0.0, 0.15, -0.3)]),
    Size("Hips", &[k(COIL, 1.0, 1.0, 1.0), k(COIL + 40.0, 1.1, 0.86, 1.1), k(DASH - 4.0, 1.12, 0.84, 1.12), k(DASH + 5.0, 0.92, 1.14, 0.92)]),
    Turn("Head", &[k(FAKE + 18.0, 0.0, 0.0, 0.0), k(FAKE + 28.0, 20.0, 0.0, 0.0), k(FAKE + 36.0, 0.0, 0.0, -20.0), k(FAKE + 40.0, -4.0, 0.0, -16.0), k(COIL + 6.0, 0.0, 0.0, 0.0), k(COIL + 40.0, -14.0, 0.0, 0.0), k(DASH - 5.0, -14.0, 0.0, 0.0), k(DASH + 5.0, 28.0, 0.0, 0.0)]),
    Turn("Spine", &[k(DASH - 5.0, 0.0, 0.0, 0.0), k(DASH + 5.0, 12.0, 0.0, 0.0)]),
    Turn("Chest", &[k(COIL, 0.0, 0.0, 0.0), k(COIL + 40.0, -12.0, 0.0, 0.0), k(DASH - 5.0, -12.0, 0.0, 0.0), k(DASH + 5.0, 10.0, 0.0, 0.0)]),
    Turn("Arm*", &[
        k(0.0, 0.0, 8.0, -58.0), k(14.0, 0.0, 44.0, -20.0), k(FAKE, 0.0, -30.0, -40.0), k(FAKE + 18.0, 0.0, -50.0, -24.0), k(FAKE + 28.0, 0.0, 40.0, -10.0), k(FAKE + 37.0, 0.0, -10.0, -44.0), k(COIL, 0.0, -30.0, -40.0),
        k(COIL + 40.0, 0.0, -62.0, -12.0), k(DASH - 5.0, 0.0, -66.0, -8.0), k(DASH + 5.0, 0.0, -44.0, -40.0),
    ]),
    Turn("Fore*", &[k(0.0, 0.0, 14.0, 0.0), k(FAKE, 0.0, 20.0, 0.0), k(FAKE + 28.0, 0.0, 0.0, 0.0), k(FAKE + 37.0, 0.0, 80.0, -10.0), k(COIL, 0.0, 20.0, 0.0), k(COIL + 40.0, 0.0, 30.0, 20.0), k(DASH - 5.0, 0.0, 30.0, 20.0), k(DASH + 5.0, 0.0, 0.0, 0.0)]),
    Turn("Foot*", &[k(20.0, 0.0, 0.0, 0.0), k(FAKE, 10.0, 0.0, 0.0), k(FAKE + 18.0, 30.0, 0.0, 0.0), k(FAKE + 28.0, -20.0, 0.0, 0.0), k(COIL, 10.0, 0.0, 0.0), k(COIL + 40.0, 36.0, 0.0, 0.0), k(DASH - 5.0, 36.0, 0.0, 0.0), k(DASH + 5.0, -24.0, 0.0, 0.0)]),
    // 빈손이면 속임수, 두 손에 기운이 타오르면 진짜다.
    Dial(ORB_R, &[k(COIL, 0.0, 0.0, 0.0), k(COIL + 40.0, 1.1, 0.0, 0.0), k(DASH, 1.3, 0.0, 0.0), k(DASH + 20.0, 1.0, 0.0, 0.0)]),
    Dial(ORB_L, &[k(COIL, 0.0, 0.0, 0.0), k(COIL + 40.0, 1.1, 0.0, 0.0), k(DASH, 1.3, 0.0, 0.0), k(DASH + 20.0, 1.0, 0.0, 0.0)]),
    Dial(SHUT, &[k(FAKE + 28.0, 0.0, 0.0, 0.0), k(FAKE + 36.0, 0.6, 0.0, 0.0), k(COIL, 0.0, 0.0, 0.0), k(COIL + 40.0, 0.35, 0.0, 0.0), k(DASH - 5.0, 0.35, 0.0, 0.0), k(DASH + 3.0, 0.0, 0.0, 0.0)]),
    Dial(MOUTH, &[k(FAKE + 28.0, 0.0, 0.0, 0.0), k(FAKE + 36.0, 0.7, 0.0, 0.0), k(COIL, 0.0, 0.0, 0.0), k(DASH - 5.0, 0.0, 0.0, 0.0), k(DASH + 3.0, 1.0, 0.0, 0.0)]),
];

/// `RUSHING`의 어디인지. 속임수는 세기만큼 되풀이하고, 뛰쳐나간 뒤에는 벽에 닿을 때까지 그 자세다.
fn rushing(b: &Boss) -> f32 {
    let (t, ready) = (b.ticks, wind_up(b));
    if t > ready {
        COIL + (t - ready) as f32
    } else if t > act::RETREAT {
        FAKE + ((t - act::RETREAT) % act::FEINT) as f32
    } else {
        t as f32
    }
}

/// 두 팔을 늘어뜨리고 고꾸라질 듯 꾸벅이는 자세.
const LIMP: &[Track] = &[
    Turn("Hips", &[k(0.0, -10.0, 0.0, 8.0)]),
    Turn("Spine", &[k(0.0, -10.0, 0.0, 0.0)]),
    Turn("Chest", &[k(0.0, -8.0, 0.0, 6.0)]),
    Turn("Head", &[k(0.0, 2.0, 0.0, 8.0)]),
    Turn("Arm*", &[k(0.0, 14.0, 0.0, -66.0)]),
    Turn("Fore*", &[k(0.0, 0.0, 20.0, -8.0)]),
    Turn("Hood2", &[k(0.0, -20.0, 0.0, 0.0)]),
    Dial(BROW, &[k(0.0, -1.0, 0.0, 0.0)]),
];

const ROBE: [&str; 6] = ["RobeF", "RobeFR", "RobeBR", "RobeB", "RobeBL", "RobeFL"];

/// 옷자락을 둘레로 벌린다. 앞에서 오른쪽으로 `i`번째 자락의 각도를 `by`가 정한다.
fn flare(h: &mut Hands, by: impl Fn(f32) -> f32) {
    for (i, name) in ROBE.into_iter().enumerate() {
        let a = i as f32 / 6.0 * TAU;
        h.turn(name, by(a) * a.cos(), 0.0, by(a) * a.sin());
    }
}

/// 두 팔을 `Arm`과 `Fore`까지 편히 늘어뜨린다.
fn hang(h: &mut Hands) {
    h.turn("Arm*", 0.0, 8.0, -58.0);
    h.turn("Fore*", 0.0, 14.0, 0.0);
}

/// 0에서 1로 `from`부터 `to`까지 부드럽게 오른다.
pub(crate) fn ramp(t: f32, from: f32, to: f32) -> f32 {
    let x = ((t - from) / (to - from)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

pub fn pose(b: &Boss, m: &Moves, h: &mut Hands) {
    let t = b.ticks as f32;
    let c = m.clock;
    let breath = (c * 2.4).sin();
    h.size("Chest", 1.0 + breath * 0.015, 1.0 + breath * 0.02, 1.0 + breath * 0.015);
    h.shift("Hips", 0.0, (c * 1.9).sin() * 0.06, 0.0);
    h.rates[0] = 1.5;
    // 목도리는 저만의 바람에 늘 물결친다. 무장하면 등의 톱니를 비켜 옆으로 흐른다.
    let armed = b.act >= 10;
    // 엎드려 날 때는 젖힌 두건을 꿰지 않게 등을 따라 눕힌다.
    let prone = match b.act {
        _ if b.dazed > 0 || b.hp <= 0.0 || m.talk => 0.0,
        act::KITE => 1.0,
        act::DIVE => ramp(t % LUNGE, 34.0, 42.0) * (1.0 - ramp(t % LUNGE, 66.0, 77.0)),
        act::RUSH => ramp(rushing(b), DASH - 5.0, DASH + 5.0),
        _ => 0.0,
    };
    let (out, droop) = if armed { (78.0, 24.0) } else { (6.0 + prone * 24.0, 0.0) };
    h.turn("Scarf1", (c * 4.2).sin() * 8.0 + prone * if armed { 0.0 } else { 52.0 }, (c * 3.1).sin() * 8.0 + out, 0.0);
    h.turn("Scarf2", (c * 4.2 - 1.0).sin() * 14.0 + droop, (c * 3.1 - 1.0).sin() * 12.0, 0.0);
    h.turn("Scarf3", (c * 4.2 - 2.0).sin() * 20.0 + droop, (c * 3.1 - 2.0).sin() * 14.0, 0.0);
    h.turn("Tail1", (c * 3.7 + 1.0).sin() * 8.0 + if armed { 48.0 } else { prone * 48.0 }, (c * 2.9).sin() * 9.0, 0.0);
    h.turn("Tail2", (c * 3.7).sin() * 16.0, (c * 2.9 - 1.0).sin() * 12.0, 0.0);
    flare(h, |a| 3.0 + (c * 3.0 + a * 2.0).sin() * 5.0);

    if b.hp <= 0.0 {
        h.play(LIMP, 0.0, 0.9);
        h.turn("Head", (c * 2.0).sin() * 5.0, 0.0, (c * 1.1).sin() * 5.0);
        h.pose.dials[SHUT] = 0.6;
        h.rates[0] = 0.3;
        return;
    }
    if b.dazed > 0 {
        h.play(LIMP, 0.0, 1.0);
        let roll = c * 4.2;
        h.turn("Head", roll.sin() * 12.0, 0.0, roll.cos() * 15.0);
        h.turn("Hips", (roll * 0.5).cos() * 4.0, 0.0, (roll * 0.5).sin() * 9.0);
        h.turn("Arm*", (roll * 0.5).sin() * 9.0, 0.0, 0.0);
        h.pose.dials[SHUT] = 0.55;
        h.rates[0] = 0.0;
        return;
    }
    if m.talk {
        // 한 손으로 가리키며 다그치고, 다른 손은 훔친 주머니를 감싼다.
        let beat = (c * 5.0).sin();
        h.turn("Hips", -6.0, -14.0, 0.0);
        h.turn("Chest", 0.0, 22.0, beat * 2.0);
        h.turn("Head", 4.0 + beat * 4.0, -8.0, (c * 1.7).sin() * 7.0);
        h.turn("ArmL", 0.0, -62.0 + beat * 5.0, -8.0 + beat * 6.0);
        h.turn("ForeL", 0.0, -14.0 - beat * 8.0, 0.0);
        h.turn("ArmR", 34.0, 0.0, -54.0);
        h.turn("ForeR", 0.0, 70.0, 0.0);
        h.pose.dials[BROW] = 0.5;
        h.pose.dials[MOUTH] = (0.35 + (c * 11.0).sin() * 0.3 + (c * 17.0).sin() * 0.2).max(0.0);
        return;
    }

    // 가는 쪽으로 기울고, 발은 뒤에 끌린다. 맞으면 움찔한다.
    let (ahead, side) = ((-m.go.z / 7.0).clamp(-1.0, 1.0), (m.go.x / 7.0).clamp(-1.0, 1.0));
    let lean = match b.act {
        act::DIVE | act::KITE => 0.0,
        // 벽으로 물러날 때만 기운다.
        act::RUSH => 1.0 - ramp(t, FAKE - 12.0, FAKE + 6.0),
        _ => 1.0,
    };
    h.turn("Hips", -ahead * 22.0 * lean, 0.0, -side * 22.0 * lean);
    h.turn("Head", ahead * 12.0 * lean, 0.0, side * 12.0 * lean);
    h.turn("Foot*", -ahead * 24.0 * lean, 0.0, 0.0);
    h.turn("Chest", m.flinch * 16.0, m.turn.clamp(-3.0, 3.0) * 5.0, m.flinch * 6.0);
    h.turn("Head", m.flinch * 12.0, 0.0, 0.0);
    h.pose.dials[BROW] = 0.8;

    match b.act {
        _ if b.act % 10 == act::CHANGE => {
            h.play(CHANGE, t, 1.0);
            flare(h, |_| 26.0 * ramp(t, 16.0, 40.0) * (1.0 - ramp(t, 76.0, 92.0)));
            h.rates[0] = 9.0;
        }
        _ if b.act % 10 == act::DRIFT => {
            // 손장난하듯 두 손을 엇갈려 까딱이며 원소를 굴린다.
            let beat = c * 5.0;
            h.turn("Hips", 0.0, (c * 1.3).sin() * 8.0, (c * 1.9).sin() * 5.0);
            h.turn("Chest", 0.0, (c * 2.5).sin() * 9.0, (c * 1.9 - 0.7).sin() * 4.0);
            h.turn("Head", 0.0, (c * 1.3 - 0.8).sin() * -9.0, (c * 1.9 - 1.4).sin() * -9.0);
            for (end, s, late) in [("R", 1.0, 0.0), ("L", -1.0, PI)] {
                let toss = (beat - late).sin();
                h.turn(&format!("Arm{end}"), 0.0, s * (34.0 + toss * 6.0), s * (-46.0 + toss * 10.0));
                h.turn(&format!("Fore{end}"), 0.0, s * 28.0, s * (34.0 + (beat - late - 0.6).sin() * 16.0));
                h.turn(&format!("Hand{end}"), 0.0, 0.0, s * (10.0 + (beat - late - 1.0).sin() * 18.0));
            }
            h.turn("Foot*", (c * 2.6).sin() * 10.0, 0.0, 0.0);
            h.pose.dials[BROW] = 0.0;
        }
        act::SWEEP => {
            // 규칙이 도는 쪽을 따른다. 토막의 시간을 칼마다 끊어 보내 한 번 휘두를 때마다 홱 돈다.
            let right = b.beat % 2 == 1;
            let near = if right { 1.0 } else { -1.0 };
            let gaps = (2 + 2 * b.level) as f32;
            let blade = ((t - BLADE) / BLADES).clamp(0.0, gaps);
            let snap = blade.fract();
            let at = t.min(BLADE) / BLADE * 35.0 + (blade.floor() + snap * snap) / gaps * 35.0 + (t - BLADE - gaps * BLADES).max(0.0) * 30.0 / 27.0;
            h.play(if right { SWEEP_RIGHT } else { SWEEP_LEFT }, at, 1.0);
            let raise = (snap * PI).sin();
            h.turn(if right { "ArmR" } else { "ArmL" }, 0.0, 0.0, near * raise * 26.0);
            h.turn("Chest", 0.0, 0.0, raise * 5.0 * near);
            let on = ramp(at, 24.0, 38.0) * (1.0 - ramp(at, 76.0, 98.0));
            // 휘두르는 쪽 망토는 팔을 따라 들렸다가 칼마다 채찍처럼 넘어간다.
            let lift = ramp(at, 8.0, 26.0) * (1.0 - ramp(at, 72.0, 92.0));
            let lash = 0.5 + 0.5 * (blade * TAU).cos();
            flare(h, |a| on * 12.0 + (a.sin() * near).max(0.0) * lift * (80.0 - 46.0 * lash * ramp(at, 31.0, 36.0)));
            // 들린 자락은 날개처럼 길게 뻗는다.
            for name in if right { ["RobeFR", "RobeBR"] } else { ["RobeFL", "RobeBL"] } {
                h.size(name, 1.0, 1.0 + 0.7 * lift, 1.0);
            }
            h.pose.dials[if right { ORB_R } else { ORB_L }] = ramp(at, 4.0, 30.0) * (1.0 - ramp(at, 70.0, 78.0));
            h.pose.dials[MOUTH] = ramp(at, 30.0, 36.0) * (1.0 - ramp(at, 74.0, 90.0)) * 0.8;
        }
        act::DIVE => {
            let since = t % LUNGE;
            h.play(DIVE, since, 1.0);
            // 다시 웅크릴 높이까지 몸이 먼저 떠올라, 규칙이 옮길 때 튀지 않는다.
            h.shift("Hips", 0.0, (b.home.y - SWOOPED) * ramp(since, 70.0, LUNGE - 1.0), 0.0);
            // 던지기 직전에는 부르르 떤다.
            let tense = ramp(since, 16.0, CROUCH - 2.0) * (1.0 - ramp(since, CROUCH - 2.0, CROUCH + 2.0));
            h.turn("Chest", 0.0, (t * 2.3).sin() * 2.5 * tense, (t * 1.9).sin() * 2.0 * tense);
            // 나는 동안 자락은 몸을 따라 뒤로 눕고 끝이 떤다.
            let fly = ramp(since, CROUCH, 44.0) * (1.0 - ramp(since, 66.0, 76.0));
            flare(h, |a| fly * (6.0 + (t * 0.9 + a * 2.0).sin() * 10.0) + tense * 14.0);
        }
        _ if b.act % 10 == act::THROW => {
            let last = TOSS * (2 * b.level) as f32;
            let on = 1.0 - ramp(t, last - 4.0, last + 10.0);
            let left = (t.min(last - 1.0) / TOSS) as u32 % 2 == 1;
            // 두 팔은 여기서 온전히 정하므로, 끝난 뒤의 자세와는 무게로 섞는다.
            h.play(JEER, 0.0, 1.0 - on);
            h.play(if left { TOSS_LEFT } else { TOSS_RIGHT }, if t < last { t % TOSS } else { TOSS }, on);
            h.shift("Chest", 0.0, (t * 0.6).sin().abs() * 0.07 * (1.0 - on), 0.0);
            h.pose.dials[MOUTH] += (1.0 - on) * (0.5 + (t * 0.6).sin() * 0.3);
            h.rates[0] = 4.0;
        }
        _ if b.act % 10 == act::GUARD => {
            h.play(GUARD, t, 1.0);
            let on = ramp(t, 40.0, 46.0) * (1.0 - ramp(t, 58.0, 75.0));
            flare(h, |a| on * (30.0 + (t * 0.8 + a * 3.0).sin() * 8.0));
            h.rates[0] = if t > 40.0 { 12.0 } else { 3.0 };
        }
        act::SPIRAL => {
            // 구슬이 쏘는 틱마다 두 손을 번갈아 내리그으며 지휘한다.
            let last = (80 + 50 * b.level) as f32;
            let out = ramp(t, last, last + 16.0);
            h.play(RAISE, t, 1.0 - out);
            h.play(RAISE, 0.0, out);
            let on = ramp(t, 36.0, 56.0) * (1.0 - out);
            let beat = t / (15 - b.level) as f32 * PI;
            for (end, s, late) in [("R", 1.0, 0.0), ("L", -1.0, PI)] {
                let down = (beat - late).cos();
                h.turn(&format!("Arm{end}"), 0.0, s * (beat - late).sin() * 18.0 * on, s * -28.0 * down * on);
                h.turn(&format!("Fore{end}"), 0.0, 0.0, s * -20.0 * (beat - late - 0.5).cos() * on);
                h.turn(&format!("Hand{end}"), 0.0, 0.0, s * -26.0 * (beat - late - 1.0).cos() * on);
                h.pose.dials[if s > 0.0 { ORB_R } else { ORB_L }] = ramp(t, 4.0, 36.0) * (1.0 - out) * (0.75 + 0.25 * down);
            }
            h.turn("Hips", 0.0, 0.0, beat.cos() * 6.0 * on);
            h.turn("Chest", 0.0, beat.cos() * 12.0 * on, 0.0);
            h.turn("Head", (beat * 2.0).cos() * -6.0 * on, beat.cos() * -8.0 * on, beat.sin() * 7.0 * on);
            h.pose.dials[SHUT] = 0.5 * on;
            flare(h, |a| on * (16.0 + (a * 2.0 + beat).sin() * 10.0));
            h.rates[0] = 1.5 + on * 5.0;
        }
        act::STOMP => {
            let hop = t % HOP;
            h.play(STOMP, hop, 1.0);
            // 떨어지는 동안 자락이 뒤집힐 듯 솟았다가 가라앉는다.
            let lift = ramp(hop, RISE - 1.0, LAND - 2.0) * (1.0 - ramp(hop, LAND, HOP));
            flare(h, |a| lift * (36.0 + (a * 3.0).sin() * 8.0));
            h.rates[0] = 6.0;
        }
        act::GEARS => {
            // 80틱마다 톱니 셋을 25틱 간격으로 굴린다. 셋째 뒤에는 손을 바꿔 이어 간다.
            let last = (80 * b.level) as f32;
            let on = 1.0 - ramp(t, last, last + 18.0);
            let (round, beat) = ((t.min(last - 1.0) / 80.0) as u32, (t.min(last - 1.0) % 80.0 - 5.0).max(0.0));
            let left = (round * 3 + (beat / 25.0) as u32) % 2 == 1;
            h.play(JEER, 0.0, 1.0 - on);
            h.play(if left { ROLL_LEFT } else { ROLL_RIGHT }, beat % 25.0, on);
            h.rates[0] = 10.0;
        }
        act::BLINK => {
            let since = t % FLIT;
            h.play(BLINKING, since, 1.0);
            let wrap = ramp(since, 6.0, 20.0) * (1.0 - ramp(since, SWAP, SWAP + 10.0));
            let swing = ramp(since, SLASH - 12.0, SLASH) * (1.0 - ramp(since, SLASH + 4.0, FLIT));
            flare(h, |a| 24.0 * ramp(since, 0.0, 10.0) * (1.0 - wrap) * (1.0 - ramp(since, SWAP + 14.0, SWAP + 30.0)) + wrap * (a * 2.0).sin() * 12.0 + swing * 26.0);
            // 베기 직전에는 치켜든 손이 떨린다.
            let tense = ramp(since, SWAP + 14.0, SLASH - 14.0) * (1.0 - ramp(since, SLASH - 12.0, SLASH - 6.0));
            h.turn("ArmR", 0.0, (t * 2.6).sin() * 3.0 * tense, (t * 2.1).sin() * 3.0 * tense);
        }
        act::KITE => {
            // 바람을 타고 몸을 좌우로 눕히며, 이따금 망토를 퍼덕인다.
            h.play(GLIDE, 0.0, 1.0);
            // 규칙이 쏘는 틱에 맞춰 날리고, 그 앞뒤로는 퍼덕임을 참는다.
            let every = (85 - 10 * b.level) as f32;
            let since = (t + 22.0) % every - 22.0;
            let calm = if t < every - 22.0 { 1.0 } else { ramp(since, 8.0, 20.0) + 1.0 - ramp(since, -22.0, -14.0) };
            if t >= every - 22.0 {
                h.play(FLING, since, 1.0);
            } else {
                h.pose.dials[MOUTH] = 0.3;
            }
            let flap = (c * 6.0).sin() * (0.35 + 0.65 * (c * 1.1).sin().max(0.0)) * calm;
            h.turn("Hips", 0.0, 0.0, -side * 26.0 + (c * 1.7).sin() * 10.0);
            h.turn("Arm*", 0.0, 0.0, flap * 20.0);
            h.turn("Fore*", 0.0, 0.0, (c * 6.0 - 0.8).sin() * 12.0 * calm);
            h.shift("Hips", 0.0, -flap * 0.12, 0.0);
            flare(h, |a| 42.0 * a.sin().abs() + (c * 9.0 + a * 2.0).sin() * 9.0);
        }
        act::BOLT => {
            // 마지막 줄까지 치고 나면 어깨를 들썩이며 웃는다.
            let now = (t - 1.0).max(0.0);
            let pass = ((now / PASS) as u32).min(b.level - 1);
            let since = now - PASS * pass as f32;
            let last = STRIKE + BOLT_GAP * LINES[b.level as usize - 1] + 2.0;
            let on = if pass + 1 < b.level { 1.0 } else { 1.0 - ramp(since, last, last + 16.0) };
            // 다음 차례는 가리키던 팔을 그대로 치켜들며 시작한다.
            let keep = if pass > 0 { 1.0 - ramp(since, 1.0, 18.0) } else { 0.0 };
            h.play(JEER, 0.0, 1.0 - on);
            h.play(BOLTS, PASS, on * keep);
            h.play(BOLTS, since, on * (1.0 - keep));
            // 번개가 모일수록 치켜든 팔이 떨리고, 줄이 하나씩 칠 때마다 움찔한다.
            let charge = ramp(since, 10.0, STRIKE - 14.0) * (1.0 - ramp(since, STRIKE - 12.0, STRIKE - 4.0));
            // 여섯째 줄은 다음 차례가 시작할 때 친다.
            let struck = (0..b.level).map(|n| (now - PASS * n as f32 - STRIKE, BOLT_GAP * LINES[n as usize]));
            let jolt: f32 = struck.filter(|(at, long)| (0.0..*long).contains(at)).map(|(at, _)| 1.0 - at % BOLT_GAP / BOLT_GAP).sum();
            h.turn("ArmR", 0.0, (t * 2.6).sin() * 3.0 * charge, (t * 2.1).sin() * 3.0 * charge - jolt * 9.0);
            h.turn("Chest", -jolt * 5.0, 0.0, 0.0);
            h.shift("Chest", 0.0, (t * 0.6).sin().abs() * 0.07 * (1.0 - on), 0.0);
            flare(h, |a| charge * (20.0 + (t * 1.1 + a * 3.0).sin() * 9.0) + jolt * 14.0);
            h.rates[0] = 1.5 + charge * 14.0;
        }
        act::RUSH => {
            let since = rushing(b);
            h.play(RUSHING, since, 1.0);
            let tense = ramp(since, COIL + 10.0, DASH - 8.0) * (1.0 - ramp(since, DASH - 5.0, DASH));
            h.turn("Chest", 0.0, (t * 2.3).sin() * 3.0 * tense, (t * 1.9).sin() * 2.5 * tense);
            let go = ramp(since, DASH - 2.0, DASH + 6.0);
            flare(h, |a| go * (8.0 + (t * 0.9 + a * 2.0).sin() * 10.0) + tense * 14.0);
            h.rates[0] = 6.0 + 14.0 * ramp(since, COIL, DASH);
        }
        _ => {
            // 아직 모르는 공격. 두 손에 기운을 모아 휘저으며, 빠를수록 엎드려 난다.
            let fast = (m.go.length() / 9.0).clamp(0.0, 1.0);
            hang(h);
            h.play(GLIDE, 0.0, fast);
            let beat = c * 5.0;
            for (end, s, late) in [("R", 1.0, 0.0), ("L", -1.0, PI)] {
                h.turn(&format!("Arm{end}"), 0.0, s * (30.0 + (beat - late).cos() * 26.0), s * (44.0 + (beat - late).sin() * 24.0) * (1.0 - fast * 0.8));
            }
            (h.pose.dials[ORB_R], h.pose.dials[ORB_L]) = (0.8, 0.8);
        }
    }
}

const ELEMENTS: [Element; 4] = [Element::Earth, Element::Wind, Element::Fire, Element::Water];

/// 발밑을 맴도는 훔친 원소의 기운. `swirl`이 1이면 온몸을 감싼다.
fn aura(s: &mut Stage, b: &Boss, at: Vec3, swirl: f32) {
    // 평소에는 발치만 맴돌고, 휘말릴 때 온몸을 감싼다.
    let size = Vec3::new(2.7 + 2.2 * swirl, 1.3 + 3.2 * swirl, 2.7 + 2.2 * swirl);
    for (n, element) in ELEMENTS.into_iter().enumerate() {
        let tilt = Quat::from_rotation_z((n as f32 - 1.5) * 0.12);
        fx::bulk(s.out, (Bulk::Swirl, Style::Of(element)), at - Vec3::Y * 1.35 * (1.0 - swirl), tilt, size, 0.75 + 0.25 * swirl, (n as u32 * 64, 0.0));
    }
    clock::chain(s.out, b, at);
}

/// 모습을 바꾸는 동안 몸을 감싸는 구슬.
fn shell(s: &mut Stage, at: Vec3) {
    s.out.push(instance(Ball, at, Quat::IDENTITY, Vec3::splat(5.2), Vec4::new(0.8, 0.7, 1.0, 0.3), BUBBLE));
}

pub fn draw(s: &mut Stage, b: &Boss, look: &Look, time: f32) {
    let at = look.model.w_axis.truncate();
    let alive = b.hp > 0.0 && b.dazed == 0;
    let first = s.out.len();
    let lit = b.flash > 21;
    let matte = if lit { GLOW } else { PLAIN };
    let armed = b.act >= 10;
    look.body(s, if armed { &[Thief, ThiefArmor] } else { &[Thief] }, lit, Vec3::ONE);
    if armed {
        // 고개를 젖힌 만큼 뒤로 물러나 두건에 박히지 않는다.
        let nape = Vec3::new(0.0, 0.9, 1.04);
        let back = (look.spot("Chest", Vec3::Z) - look.spot("Chest", Vec3::ZERO)).normalize_or_zero();
        let away = (look.spot("Head", nape) - look.spot("Chest", nape)).dot(back).max(0.0);
        look.on(s, "Chest", |rig| {
            rig.material = matte;
            rig.turned(Cylinder, Vec3::new(0.0, -0.12, 0.85 + away * 0.5), Quat::from_rotation_x(FRAC_PI_2), Vec3::new(0.24, 1.0 + away, 0.24), hex(if lit { 0xffffff } else { 0x5e5866 }));
            rig.turned(ThiefWheel, Vec3::new(0.0, -0.12, 1.3 + away), Quat::from_rotation_z(look.spin[0]), Vec3::splat(0.72), glare(lit));
        });
    }

    // 그늘 속의 두 눈. 화나면 호박빛으로 치뜬다.
    let [shut, brow, mouth, orb_r, orb_l, swirl] = look.dials;
    let open = 1.0 - if time % 3.7 < 0.1 { 0.9 } else { shut.clamp(0.0, 1.0) * 0.85 };
    let anger = brow.clamp(0.0, 1.0);
    let shine = if lit { Vec3::ONE } else { hex(forms::color(Some(Element::Wind))).lerp(hex(0xffc928), anger) };
    look.on(s, "Head", |rig| {
        rig.material = GLOW;
        for side in [-0.27f32, 0.27] {
            let tilt = Quat::from_rotation_z(side.signum() * brow * 0.34);
            rig.turned(Ball, Vec3::new(side, 0.98, -0.76), tilt, Vec3::new(0.32, 0.42 * open, 0.14), shine);
            if open > 0.5 && !lit {
                rig.part(Ball, [side - 0.05, 1.06, -0.82], [0.1, 0.12, 0.05], WHITE);
            }
        }
        if mouth > 0.04 {
            rig.turned(Ball, Vec3::new(0.0, 0.66, -0.74), Quat::IDENTITY, Vec3::new(0.24 + mouth * 0.12, 0.05 + mouth * 0.17, 0.1), shine);
        }
        // 윗눈썹이 눈을 비스듬히 가려 성난 눈매를 만든다.
        rig.material = matte;
        for side in [-0.27f32, 0.27] {
            let tilt = Quat::from_rotation_z(side.signum() * brow * 0.42);
            rig.turned(Box, Vec3::new(side, 1.24 - anger * 0.08, -0.77), tilt, Vec3::new(0.42, 0.12, 0.14), hex(if lit { 0xffffff } else { 0x2a1e5c }));
        }
    });
    // 주머니에서 훔친 원소가 번갈아 새어 나온다.
    let stolen = |n: usize| hex(forms::color(Some(ELEMENTS[n % 4])));
    look.on(s, "Pouch", |rig| {
        rig.material = GLOW;
        let beat = time * 0.7;
        let peek = (beat.fract() * PI).sin();
        rig.turned(Rock, Vec3::new(0.68, -0.36 + peek * 0.14, -0.58), Quat::from_rotation_y(time * 3.0), Vec3::splat(0.12 + peek * 0.16), stolen(beat as usize));
    });
    let palms = [look.spot("HandR", Vec3::new(1.98, 0.02, 0.0)), look.spot("HandL", Vec3::new(-1.98, 0.02, 0.0))];
    let rig = Rig { material: GLOW, ..Rig::new(s.out, Vec3::ZERO, Quat::IDENTITY) };
    for (hand, side, grow) in [("HandR", 1.0, orb_r), ("HandL", -1.0, orb_l)] {
        if grow > 0.04 {
            // 손에 모은 기운은 겉껍질과 도는 부스러기로 이글거린다.
            let size = 0.75 * grow * (1.0 + (time * 23.0).sin() * 0.06);
            // 손가락을 삼키지 않게 손끝 너머에 띄운다.
            let palm = look.spot(hand, Vec3::new(side * (2.2 + size * 0.55), 0.0, 0.0));
            fx::sprite(rig.out, palm, size * 3.0, (hex(0xff6fb5), 0.7), (0, 0.0, 0.0));
            fx::missile(rig.out, Style::Tint(hex(0xff6fb5)), palm, Vec3::NEG_Y, size * 0.5, (0, 0.0));
            for i in 0..4 {
                let spin = Quat::from_rotation_y(time * 9.0 + i as f32 * FRAC_PI_2) * Quat::from_rotation_z(0.6);
                fx::sprite(rig.out, palm + spin * Vec3::X * size * 0.85, 0.6 * grow, (stolen(i), 1.0), (1, 0.0, 0.0));
            }
        }
    }
    if b.act % 10 == act::DRIFT && alive {
        // 세 원소를 두 손 사이로 던지고 받는다.
        let grow = (b.ticks as f32 / 12.0).min(1.0);
        for i in 0..3 {
            let turn = time * 1.1 + i as f32 / 3.0;
            let (way, back) = (turn.fract(), (turn as usize + i) % 2);
            let spot = palms[back].lerp(palms[1 - back], way) + Vec3::Y * (0.25 + (way * PI).sin() * 0.4);
            fx::missile(rig.out, Style::Of(ELEMENTS[(i + 1) % 4]), spot, Vec3::NEG_Y, 0.2 * grow, (i as u32 * 70, 0.0));
        }
    }
    let solid = glaze(s, b, act::BLINK, first, at);
    let bare = s.out.len();
    let changing = b.act % 10 == act::CHANGE && alive;
    aura(s, b, at, if changing { 1.0 } else { swirl.clamp(0.0, 1.0) });
    s.out[bare..].iter_mut().for_each(|part| part.color.w *= solid);
    if changing {
        shell(s, at);
    }
}

// ---- 꼬마 구름. 늘어뜨린 팔은 -38도다.

/// 휘말려 돌다가 두건이 벗겨지고, 머리를 더듬으며 두리번거리다 들킨 얼굴을 가린다.
const BARED: &[Track] = &[
    Turn("Hips", &[k(0.0, 0.0, 0.0, 0.0), k(40.0, 0.0, 720.0, 0.0), k(95.0, 0.0, 720.0, 0.0)]),
    Shift("Hips", &[k(0.0, 0.0, 0.3, 0.0), k(30.0, 0.0, 0.45, 0.0), hit(44.0, 0.0, -0.1, 0.0), k(56.0, 0.0, 0.0, 0.0)]),
    Size("Hips", &[k(0.0, 0.84, 1.14, 0.84), k(36.0, 0.86, 1.12, 0.86), hit(45.0, 1.16, 0.82, 1.16), pop(56.0, 1.0, 1.0, 1.0)]),
    Turn("Head", &[k(40.0, 0.0, 0.0, 0.0), k(50.0, 6.0, 32.0, 6.0), k(58.0, 6.0, 32.0, 6.0), k(66.0, 6.0, -32.0, -6.0), k(74.0, 6.0, -28.0, -6.0), k(82.0, -12.0, 0.0, 0.0), k(95.0, -8.0, 0.0, 0.0)]),
    Turn("Arm*", &[k(0.0, 0.0, 10.0, 30.0), k(38.0, 0.0, 0.0, 46.0), k(48.0, 0.0, 44.0, 44.0), k(74.0, 0.0, 44.0, 42.0), pop(84.0, 0.0, 62.0, 34.0), k(95.0, 0.0, 60.0, 26.0)]),
    Turn("Fore*", &[k(38.0, 0.0, 0.0, 0.0), k(48.0, 0.0, 10.0, 40.0), k(74.0, 0.0, 10.0, 40.0), pop(84.0, 0.0, 50.0, 26.0), k(95.0, 0.0, 44.0, 20.0)]),
    Turn("Foot*", &[k(0.0, 20.0, 0.0, 0.0), k(40.0, 30.0, 0.0, 0.0), k(56.0, 0.0, 0.0, 0.0)]),
    Dial(SHUT, &[k(0.0, 1.0, 0.0, 0.0), k(40.0, 1.0, 0.0, 0.0), k(48.0, 0.0, 0.0, 0.0), k(80.0, 0.0, 0.0, 0.0), k(86.0, 0.7, 0.0, 0.0), k(95.0, 0.2, 0.0, 0.0)]),
    Dial(MOUTH, &[k(40.0, 0.0, 0.0, 0.0), k(48.0, 0.4, 0.0, 0.0), k(76.0, 0.3, 0.0, 0.0), k(84.0, 0.6, 0.0, 0.0), k(95.0, 0.1, 0.0, 0.0)]),
    Dial(TEARS, &[k(0.0, 0.0, 0.0, 0.0), k(74.0, 0.0, 0.0, 0.0), k(95.0, 0.3, 0.0, 0.0)]),
];

/// 두 번 들이켜다가 `SNIFFED`에 고개를 털며 눈물 셋을 흘린다.
const SNIFF: &[Track] = &[
    Turn("Head", &[k(4.0, 0.0, 0.0, 0.0), k(10.0, 10.0, 0.0, 5.0), k(15.0, 4.0, 0.0, 3.0), k(SNIFFED - 6.0, 22.0, 0.0, -5.0), hit(SNIFFED, 2.0, 0.0, 0.0), k(SNIFFED + 14.0, 0.0, 0.0, 0.0)]),
    Turn("Body", &[k(4.0, 0.0, 0.0, 0.0), k(SNIFFED - 6.0, 10.0, 0.0, 0.0), hit(SNIFFED, -10.0, 0.0, 0.0), k(SNIFFED + 14.0, 0.0, 0.0, 0.0)]),
    Size("Head", &[k(4.0, 1.0, 1.0, 1.0), k(10.0, 1.03, 1.04, 1.03), k(15.0, 1.01, 1.01, 1.01), k(SNIFFED - 6.0, 1.06, 1.08, 1.06), hit(SNIFFED, 1.05, 0.9, 1.05), pop(SNIFFED + 12.0, 1.0, 1.0, 1.0)]),
    Turn("Arm*", &[k(0.0, 0.0, 14.0, -38.0), k(12.0, 0.0, 56.0, 30.0), k(SNIFFED - 6.0, 0.0, 52.0, 40.0), hit(SNIFFED, 0.0, 26.0, -8.0), k(SNIFFED + 14.0, 0.0, 14.0, -38.0)]),
    Turn("Fore*", &[k(0.0, 0.0, 14.0, 0.0), k(12.0, 0.0, 62.0, 20.0), k(SNIFFED - 6.0, 0.0, 66.0, 20.0), hit(SNIFFED, 0.0, 10.0, 0.0), k(SNIFFED + 14.0, 0.0, 14.0, 0.0)]),
    Dial(SHUT, &[k(8.0, 0.0, 0.0, 0.0), k(18.0, 0.5, 0.0, 0.0), k(SNIFFED - 2.0, 1.0, 0.0, 0.0), k(SNIFFED + 8.0, 0.0, 0.0, 0.0)]),
    Dial(MOUTH, &[k(22.0, 0.0, 0.0, 0.0), k(SNIFFED, 0.7, 0.0, 0.0), k(SNIFFED + 12.0, 0.0, 0.0, 0.0)]),
    Dial(TEARS, &[k(0.0, 0.3, 0.0, 0.0), k(SNIFFED, 0.9, 0.0, 0.0), k(SNIFFED + 26.0, 0.3, 0.0, 0.0)]),
];

/// 두 손을 치켜들었다가 16마다 떼쓰며 내리친다. 0이 부르는 때다.
const TANTRUM: &[Track] = &[
    Turn("Arm*", &[k(0.0, 0.0, 30.0, 12.0), k(7.0, 0.0, 40.0, 38.0), k(11.0, 0.0, 36.0, 42.0), hit(16.0, 0.0, 30.0, 12.0)]),
    // 큰 머리에 가리지 않게 팔을 늘여 앞옆으로 치켜든다.
    Shift("Fore*", &[k(0.0, 0.08, 0.0, 0.0), k(9.0, 0.2, 0.0, 0.0), hit(16.0, 0.08, 0.0, 0.0)]),
    Shift("Hand*", &[k(0.0, 0.1, 0.0, 0.0), k(9.0, 0.28, 0.0, 0.0), hit(16.0, 0.1, 0.0, 0.0)]),
    Turn("Fore*", &[k(0.0, 0.0, 10.0, -6.0), k(8.0, 0.0, 0.0, 14.0), hit(16.0, 0.0, 10.0, -6.0)]),
    Turn("Body", &[k(0.0, -5.0, 0.0, 0.0), k(9.0, 8.0, 0.0, 0.0), hit(16.0, -5.0, 0.0, 0.0)]),
    Turn("Head", &[k(0.0, 2.0, 0.0, 0.0), k(9.0, 14.0, 0.0, 0.0), hit(16.0, 2.0, 0.0, 0.0)]),
    Shift("Hips", &[k(0.0, 0.0, -0.12, 0.0), k(8.0, 0.0, 0.14, 0.0), hit(16.0, 0.0, -0.12, 0.0)]),
    Size("Hips", &[k(0.0, 1.08, 0.9, 1.08), k(8.0, 0.96, 1.06, 0.96), hit(16.0, 1.08, 0.9, 1.08)]),
    Dial(MOUTH, &[k(0.0, 0.9, 0.0, 0.0), k(9.0, 0.3, 0.0, 0.0), k(16.0, 0.9, 0.0, 0.0)]),
];

/// 엉엉 터뜨리고 20부터 다시 숨을 들이켠다. 42마다 되풀이하며 0이 터지는 때다.
const WAIL: &[Track] = &[
    Turn("Body", &[k(0.0, 12.0, 0.0, 0.0), k(20.0, 0.0, 0.0, 0.0), k(34.0, -9.0, 0.0, 0.0), k(42.0, 12.0, 0.0, 0.0)]),
    Turn("Head", &[k(0.0, 24.0, 0.0, 0.0), k(20.0, 14.0, 0.0, 0.0), k(34.0, 0.0, 0.0, 0.0), k(42.0, 24.0, 0.0, 0.0)]),
    Size("Hips", &[k(0.0, 1.12, 0.94, 1.12), k(10.0, 1.0, 1.02, 1.0), k(20.0, 1.0, 1.0, 1.0), k(34.0, 0.92, 0.94, 0.92), hit(42.0, 1.12, 0.94, 1.12)]),
    Turn("Arm*", &[k(0.0, 0.0, -14.0, 26.0), k(12.0, 0.0, 0.0, 8.0), k(20.0, 0.0, 28.0, 20.0), k(26.0, 0.0, 56.0, 34.0), k(35.0, 0.0, 58.0, 38.0), hit(42.0, 0.0, -14.0, 26.0)]),
    Turn("Fore*", &[k(0.0, 0.0, 0.0, 10.0), k(12.0, 0.0, 10.0, 0.0), k(20.0, 0.0, 36.0, 10.0), k(26.0, 0.0, 62.0, 20.0), k(35.0, 0.0, 66.0, 20.0), hit(42.0, 0.0, 0.0, 10.0)]),
    Turn("Foot*", &[k(0.0, 34.0, 0.0, 0.0), k(20.0, 0.0, 0.0, 0.0), k(34.0, 16.0, 0.0, 0.0), hit(42.0, 34.0, 0.0, 0.0)]),
    Dial(MOUTH, &[k(0.0, 1.4, 0.0, 0.0), k(20.0, 0.9, 0.0, 0.0), k(34.0, 0.3, 0.0, 0.0), k(42.0, 1.4, 0.0, 0.0)]),
];

/// 두 손을 모아 머리 위로 던진다. 22틱마다 되풀이하며 12틱에 놓는다.
const HEAVE: &[Track] = &[
    Turn("Body", &[k(0.0, 0.0, 0.0, 0.0), k(4.0, -9.0, 0.0, 0.0), k(12.0, 12.0, 0.0, 0.0), k(22.0, 0.0, 0.0, 0.0)]),
    Turn("Head", &[k(0.0, 4.0, 0.0, 0.0), k(4.0, 6.0, 0.0, 0.0), k(12.0, 14.0, 0.0, 0.0), k(22.0, 4.0, 0.0, 0.0)]),
    Shift("Hips", &[k(0.0, 0.0, 0.0, 0.0), k(4.0, 0.0, -0.16, 0.0), k(12.0, 0.0, 0.26, 0.0), k(22.0, 0.0, 0.0, 0.0)]),
    Size("Hips", &[k(0.0, 1.0, 1.0, 1.0), k(4.0, 1.1, 0.86, 1.1), k(12.0, 0.92, 1.12, 0.92), k(22.0, 1.0, 1.0, 1.0)]),
    Turn("Arm*", &[k(0.0, 0.0, 48.0, -14.0), k(4.0, 0.0, 66.0, -34.0), k(12.0, 0.0, 40.0, 44.0), k(22.0, 0.0, 48.0, -14.0)]),
    Turn("Fore*", &[k(0.0, 0.0, 40.0, 0.0), k(4.0, 0.0, 50.0, 0.0), k(12.0, 0.0, 0.0, 14.0), k(22.0, 0.0, 40.0, 0.0)]),
    Shift("Fore*", &[k(4.0, 0.0, 0.0, 0.0), k(12.0, 0.2, 0.0, 0.0), k(20.0, 0.0, 0.0, 0.0)]),
    Shift("Hand*", &[k(4.0, 0.0, 0.0, 0.0), k(12.0, 0.3, 0.0, 0.0), k(20.0, 0.0, 0.0, 0.0)]),
    Turn("Foot*", &[k(0.0, 0.0, 0.0, 0.0), k(4.0, 24.0, 0.0, 0.0), k(12.0, -22.0, 0.0, 0.0), k(22.0, 0.0, 0.0, 0.0)]),
    Dial(MOUTH, &[k(0.0, 0.2, 0.0, 0.0), k(4.0, 0.0, 0.0, 0.0), k(12.0, 0.8, 0.0, 0.0), k(22.0, 0.2, 0.0, 0.0)]),
];

/// 제 몸을 꼭 끌어안았다가 45틱에 두 팔을 활짝 펴 장치를 세운다.
const SHIELD: &[Track] = &[
    Turn("Body", &[k(0.0, 0.0, 0.0, 0.0), k(36.0, -16.0, 0.0, 0.0), hit(45.0, 14.0, 0.0, 0.0), k(75.0, 0.0, 0.0, 0.0)]),
    Turn("Head", &[k(0.0, 0.0, 0.0, 0.0), k(36.0, 4.0, 0.0, 0.0), hit(45.0, 14.0, 0.0, 0.0), k(75.0, 0.0, 0.0, 0.0)]),
    Size("Hips", &[k(0.0, 1.0, 1.0, 1.0), k(38.0, 0.86, 0.88, 0.86), hit(45.0, 1.14, 1.1, 1.14), pop(60.0, 1.0, 1.0, 1.0)]),
    Dial(SHUT, &[k(14.0, 0.0, 0.0, 0.0), k(28.0, 1.0, 0.0, 0.0), k(42.0, 1.0, 0.0, 0.0), k(46.0, 0.0, 0.0, 0.0)]),
    Dial(MOUTH, &[k(40.0, 0.0, 0.0, 0.0), k(46.0, 0.9, 0.0, 0.0), k(70.0, 0.1, 0.0, 0.0)]),
];

/// `SHIELD`의 두 팔. `POINT`가 오른팔을 가져가므로 따로 둔다.
const HUG: &[Track] = &[
    Turn("Arm*", &[k(0.0, 0.0, 14.0, -38.0), k(30.0, 0.0, 74.0, -8.0), k(38.0, 0.0, 78.0, -8.0), hit(45.0, 0.0, -12.0, 30.0), k(60.0, 0.0, -8.0, 22.0), k(75.0, 0.0, 14.0, -38.0)]),
    Turn("Fore*", &[k(0.0, 0.0, 14.0, 0.0), k(30.0, 0.0, 60.0, 0.0), k(38.0, 0.0, 66.0, 0.0), hit(45.0, 0.0, 0.0, 14.0), k(75.0, 0.0, 14.0, 0.0)]),
];

/// 한 손을 머리 옆으로 번쩍 들었다가 앞으로 쭉 찍어 수정 덫을 부른다. 0이 부르는 때다.
const POINT: &[Track] = &[
    Turn("Body", &[k(-24.0, 0.0, 0.0, 0.0), k(-8.0, 8.0, -18.0, 6.0), k(0.0, -8.0, 20.0, 0.0), k(10.0, -8.0, 20.0, 0.0), k(24.0, 0.0, 0.0, 0.0)]),
    Turn("Head", &[k(-24.0, 0.0, 0.0, 0.0), k(-8.0, 0.0, 14.0, 6.0), k(0.0, 10.0, -14.0, 0.0), k(10.0, 10.0, -14.0, 0.0), k(24.0, 0.0, 0.0, 0.0)]),
    Turn("ArmR", &[k(-24.0, 0.0, 14.0, -38.0), k(-8.0, 0.0, 16.0, 40.0), k(-5.0, 0.0, 10.0, 42.0), k(0.0, 0.0, 44.0, 12.0), k(10.0, 0.0, 44.0, 12.0), k(24.0, 0.0, 14.0, -38.0)]),
    Turn("ForeR", &[k(-24.0, 0.0, 14.0, 0.0), k(-8.0, 0.0, 0.0, 10.0), k(0.0, 0.0, 0.0, 0.0), k(10.0, 0.0, 0.0, 0.0), k(24.0, 0.0, 14.0, 0.0)]),
    // 큰 머리와 보호 고리 밖으로 나오게 팔을 늘인다.
    Shift("ForeR", &[k(-24.0, 0.0, 0.0, 0.0), k(-8.0, 0.22, 0.0, 0.0), k(10.0, 0.26, 0.0, 0.0), k(24.0, 0.0, 0.0, 0.0)]),
    Shift("HandR", &[k(-24.0, 0.0, 0.0, 0.0), k(-8.0, 0.36, 0.0, 0.0), k(10.0, 0.46, 0.0, 0.0), k(24.0, 0.0, 0.0, 0.0)]),
    Turn("ArmL", &[k(0.0, 0.0, -14.0, 38.0)]),
    Turn("ForeL", &[k(0.0, 0.0, -14.0, 0.0)]),
    Dial(MOUTH, &[k(-8.0, 0.0, 0.0, 0.0), k(0.0, 0.6, 0.0, 0.0), k(20.0, 0.1, 0.0, 0.0)]),
];

/// `PUSH`의 길이. 가장 빠른 물결 사이의 틱이다.
const PUSHED: f32 = 76.0;
/// 두 손을 뒤로 모아 물을 끌어왔다가 앞으로 밀어낸다.
const PUSH: &[Track] = &[
    Turn("Hips", &[k(0.0, 0.0, 0.0, 0.0), k(NOTICE - 8.0, 14.0, 0.0, 0.0), k(NOTICE, -22.0, 0.0, 0.0), k(NOTICE + 8.0, -20.0, 0.0, 0.0), k(PUSHED, 0.0, 0.0, 0.0)]),
    Shift("Hips", &[k(0.0, 0.0, 0.0, 0.0), k(NOTICE - 8.0, 0.0, 0.1, 0.35), k(NOTICE, 0.0, -0.05, -0.35), k(PUSHED, 0.0, 0.0, 0.0)]),
    Turn("Head", &[k(0.0, 0.0, 0.0, 0.0), k(NOTICE - 8.0, -10.0, 0.0, 0.0), k(NOTICE, 20.0, 0.0, 0.0), k(PUSHED, 0.0, 0.0, 0.0)]),
    Turn("Arm*", &[k(0.0, 0.0, 14.0, -38.0), k(NOTICE - 18.0, 0.0, -40.0, 0.0), k(NOTICE - 8.0, 0.0, -48.0, 16.0), k(NOTICE, 0.0, 66.0, 26.0), k(NOTICE + 10.0, 0.0, 64.0, 22.0), k(PUSHED, 0.0, 14.0, -38.0)]),
    Turn("Fore*", &[k(0.0, 0.0, 14.0, 0.0), k(NOTICE - 8.0, 0.0, 30.0, 0.0), k(NOTICE, 0.0, 0.0, 0.0), k(PUSHED, 0.0, 14.0, 0.0)]),
    Shift("Hand*", &[k(NOTICE - 6.0, 0.0, 0.0, 0.0), k(NOTICE, 0.34, 0.0, 0.0), k(NOTICE + 16.0, 0.0, 0.0, 0.0)]),
    Turn("Hand*", &[k(NOTICE - 8.0, 0.0, 0.0, 0.0), k(NOTICE, 0.0, 0.0, 46.0), k(NOTICE + 10.0, 0.0, 0.0, 40.0), k(PUSHED, 0.0, 0.0, 0.0)]),
    Turn("Foot*", &[k(0.0, 0.0, 0.0, 0.0), k(NOTICE - 8.0, 26.0, 0.0, 0.0), k(NOTICE, -26.0, 0.0, 0.0), k(PUSHED, 0.0, 0.0, 0.0)]),
    Dial(SHUT, &[k(NOTICE - 14.0, 0.0, 0.0, 0.0), k(NOTICE - 6.0, 0.8, 0.0, 0.0), k(NOTICE + 6.0, 0.8, 0.0, 0.0), k(NOTICE + 16.0, 0.0, 0.0, 0.0)]),
    Dial(MOUTH, &[k(NOTICE - 6.0, 0.0, 0.0, 0.0), k(NOTICE, 1.0, 0.0, 0.0), k(PUSHED, 0.0, 0.0, 0.0)]),
];

/// `RUMBLE`의 길이.
const RUMBLED: f32 = 40.0;
/// 부르르 부풀었다가 몸을 꺼뜨리며 비를 떨군다. 0이 떨구는 때다.
const RUMBLE: &[Track] = &[
    Size("Hips", &[k(0.0, 1.24, 0.92, 1.24), k(10.0, 1.12, 1.08, 1.12), k(32.0, 1.24, 1.18, 1.24), hit(RUMBLED, 1.24, 0.92, 1.24)]),
    Shift("Hips", &[k(0.0, 0.0, -0.2, 0.0), k(14.0, 0.0, 0.0, 0.0), k(32.0, 0.0, 0.2, 0.0), hit(RUMBLED, 0.0, -0.2, 0.0)]),
    Turn("Arm*", &[k(0.0, 0.0, 6.0, -26.0), k(14.0, 0.0, 0.0, 6.0), k(32.0, 0.0, 34.0, 40.0), hit(RUMBLED, 0.0, 6.0, -26.0)]),
    Turn("Fore*", &[k(0.0, 0.0, 10.0, 0.0), k(32.0, 0.0, 16.0, 24.0), hit(RUMBLED, 0.0, 10.0, 0.0)]),
    Turn("Head", &[k(0.0, 2.0, 0.0, 0.0), k(32.0, 12.0, 0.0, 0.0), hit(RUMBLED, 2.0, 0.0, 0.0)]),
    Dial(MOUTH, &[k(0.0, 1.2, 0.0, 0.0), k(12.0, 0.2, 0.0, 0.0), k(32.0, 0.1, 0.0, 0.0), k(RUMBLED, 1.2, 0.0, 0.0)]),
];

/// 두 손으로 눈을 비비는 자세.
const RUB: &[Track] = &[
    Turn("Arm*", &[k(0.0, 0.0, 56.0, 34.0)]),
    Turn("Fore*", &[k(0.0, 0.0, 64.0, 20.0)]),
];

/// 장치를 지키며 쏠 때 `POINT`의 어디인지. 0이 쏘는 때이고 마지막 뒤에는 팔을 내린 채다.
fn pointing(b: &Boss) -> f32 {
    let since = (b.ticks as f32 - FIRST + 24.0).max(0.0);
    if since < VOLLEY * b.level as f32 { since % VOLLEY - 24.0 } else { 24.0 }
}

pub fn cloud(b: &Boss, m: &Moves, h: &mut Hands) {
    let t = b.ticks as f32;
    let c = m.clock;
    // 뭉치마다 조금씩 늦게 부푼다.
    let breath = |late: f32| 1.0 + (c * 2.5 - late).sin() * 0.022;
    h.size("Hips", breath(0.0), breath(0.4), breath(0.0));
    h.size("Top", breath(1.0), breath(1.2), breath(1.0));
    h.size("Puff*", breath(1.8), breath(1.8), breath(1.8));
    h.shift("Hips", 0.0, (c * 1.8).sin() * 0.06, 0.0);
    h.turn("Sprout*", 0.0, 0.0, (c * 4.0).sin() * 7.0);
    // 짧은 발은 번갈아 대롱거린다.
    h.turn("FootR", (c * 2.9).sin() * 12.0, 0.0, 0.0);
    h.turn("FootL", (c * 2.9 + 2.2).sin() * 12.0, 0.0, 0.0);

    if m.guest || b.hp <= 0.0 {
        h.pose.dials[GLAD] = 1.0;
        h.pose.dials[MOUTH] = 0.35 + (c * 2.0).sin() * 0.12;
        h.turn("Head", 0.0, 0.0, (c * 2.0 - 0.7).sin() * 7.0);
        h.turn("Body", 0.0, 0.0, (c * 2.0).sin() * 5.0);
        if m.talk {
            if m.guest {
                (h.pose.dials[GLAD], h.pose.dials[BROW], h.pose.dials[TEARS]) = (0.0, -0.8, 0.3);
            }
            // 배 앞에서 손을 꼼지락거리며 털어놓는다.
            h.turn("Arm*", 0.0, 58.0 + (c * 3.0).sin() * 4.0, -24.0);
            h.turn("Fore*", 0.0, 46.0 + (c * 6.0).sin() * 10.0, 0.0);
            h.turn("Head", -8.0 + (c * 3.0).sin() * 4.0, 0.0, 0.0);
            h.pose.dials[MOUTH] = 0.3 + (c * 10.0).sin() * 0.25;
        } else {
            // 폴짝거리며 한 손을 크게 흔들고, 다른 손은 볼에 댄다.
            let hop = (c * 4.0).sin().max(0.0);
            h.shift("Hips", 0.0, hop * 0.12, 0.0);
            // 큰 머리에 가리지 않게 팔을 늘여 앞옆으로 뺀다.
            h.turn("ArmR", 0.0, 32.0, 24.0 + (c * 8.0).sin() * 5.0);
            h.shift("ForeR", 0.25, 0.0, 0.0);
            h.shift("HandR", 0.4, 0.0, 0.0);
            h.turn("ForeR", 0.0, 0.0, 8.0 + (c * 8.0 - 0.6).sin() * 16.0);
            // 이따금 눈을 접어 웃는다.
            h.pose.dials[SHUT] = ramp((c * 1.1).sin(), -0.1, 0.1);
            h.turn("ArmL", 0.0, -30.0, 10.0 - hop * 16.0);
            h.turn("ForeL", 0.0, -30.0, -30.0);
        }
        return;
    }
    h.pose.dials[BROW] = -0.8;
    h.pose.dials[TEARS] = 0.3;
    if b.dazed > 0 {
        // 엉덩방아를 찧은 듯 처져 머리가 빙빙 돈다.
        let roll = c * 4.2;
        h.size("Hips", 1.06, 0.92, 1.06);
        h.turn("Body", -6.0, 0.0, (roll * 0.5).sin() * 7.0);
        h.turn("Head", roll.sin() * 11.0, 0.0, roll.cos() * 13.0);
        h.turn("Arm*", 10.0, 6.0, -52.0 + (roll * 0.5).sin() * 5.0);
        h.turn("Foot*", 26.0, 0.0, 0.0);
        h.turn("Stem", 0.0, 0.0, (roll - 0.8).cos() * 20.0);
        h.pose.dials[SHUT] = 0.6;
        h.pose.dials[MOUTH] = 0.3;
        return;
    }
    if m.talk {
        // 주먹을 쥐고 훌쩍이며 떼쓰듯 말한다.
        let beat = (c * 5.0).sin();
        h.turn("Arm*", 0.0, 34.0, -30.0 + beat * 12.0);
        h.turn("Fore*", 0.0, 40.0, 0.0);
        h.turn("Head", beat * 5.0, 0.0, (c * 1.8).sin() * 8.0);
        h.pose.dials[MOUTH] = (0.4 + (c * 10.0).sin() * 0.35).max(0.0);
        h.pose.dials[TEARS] = 0.5;
        return;
    }

    let (ahead, side) = ((-m.go.z / 7.0).clamp(-1.0, 1.0), (m.go.x / 7.0).clamp(-1.0, 1.0));
    h.turn("Hips", -ahead * 20.0, 0.0, -side * 24.0);
    h.turn("Head", ahead * 9.0, 0.0, side * 14.0);
    h.turn("Foot*", -ahead * 30.0, 0.0, 0.0);
    h.turn("Body", m.flinch * 12.0, m.turn.clamp(-3.0, 3.0) * 5.0, 0.0);
    h.turn("Head", m.flinch * 14.0, 0.0, m.flinch * 6.0);
    let squash = m.flinch * 0.12;
    h.size("Head", 1.0 + squash, 1.0 - squash, 1.0 + squash);
    // 떼쓸 때와 울 때의 잔떨림.
    let shiver = |rate: f32| (t * rate).sin();

    match b.act % 10 {
        act::CHANGE => h.play(BARED, t, 1.0),
        act::DRIFT => {
            h.play(SNIFF, t, 1.0);
            h.turn("Hips", 0.0, 0.0, (c * 1.8).sin() * 7.0);
            h.turn("Head", 0.0, (c * 1.3).sin() * 6.0, (c * 1.8 - 0.8).sin() * -6.0);
            // 눈을 비비는 손이 꼼지락거린다.
            let rub = ramp(t, 8.0, 16.0) * (1.0 - ramp(t, SNIFFED - 6.0, SNIFFED - 1.0));
            h.turn("Hand*", 0.0, 0.0, (c * 14.0).sin() * 16.0 * rub);
        }
        _ if b.act == act::HAIL => {
            // 20틱부터 한 줄에 한 번씩 열 번 내리치고 숨을 고른다.
            let every = (24 - 3 * b.level) as f32;
            let last = 20.0 + every * 9.0;
            let row = (t.min(last) - 20.0) / every;
            let on = ramp(t, 2.0, 16.0) * (1.0 - ramp(t, last + 3.0, last + every + 8.0));
            h.play(RUB, 0.0, 1.0 - on);
            h.play(TANTRUM, row.rem_euclid(1.0) * 16.0, on);
            let kick = (row * PI).sin() * on;
            h.turn("FootR", kick * 48.0, 0.0, 0.0);
            h.turn("FootL", kick * -48.0, 0.0, 0.0);
            h.turn("Head", 0.0, kick * 9.0, kick * 8.0);
            h.pose.dials[BROW] = -0.8 + on * 1.6;
            h.pose.dials[SHUT] = 0.35 * on;
        }
        _ if b.act == act::SOB => {
            // 벽의 줄이 보이면 40틱 동안 숨을 들이켜고, 눈물이 들이칠 때 터뜨린다.
            let every = (80 - 6 * b.level) as f32;
            let last = every * b.level as f32;
            let done = t - 1.0 - NOTICE - last;
            let since = if done < 0.0 { (t - 1.0 - NOTICE).rem_euclid(every) } else { done };
            // 처음에는 천천히 들이켜고 마지막 10틱에 몰아쉰다.
            let gasp = since - (every - NOTICE);
            let at = if done >= 0.0 || gasp < 0.0 { since.min(20.0) } else { 20.0 + gasp.min(30.0) / 30.0 * 14.0 + (gasp - 30.0).max(0.0) * 0.8 };
            let into = ramp(t, 0.0, 14.0);
            let out = ramp(done, 16.0, 36.0);
            h.play(RUB, 0.0, out);
            h.play(WAIL, at, 1.0 - out);
            h.turn("Head", 0.0, shiver(1.7) * 2.5 * into, shiver(1.3) * 2.5 * into);
            h.shift("Puff*", shiver(2.1) * 0.02, shiver(1.9) * 0.02, 0.0);
            h.pose.dials[SHUT] = into * (1.0 - out * 0.5);
            h.pose.dials[TEARS] = into * (1.0 - out * 0.4);
        }
        act::THROW => {
            let last = TOSS * (2 * b.level) as f32;
            let on = 1.0 - ramp(t, last - 4.0, last + 12.0);
            h.play(RUB, 0.0, 1.0 - on);
            h.play(HEAVE, if t < last { t % TOSS } else { 0.0 }, on);
            let tilt = (t / TOSS * PI).sin() * on;
            h.turn("Body", 0.0, tilt * 14.0, tilt * 9.0);
            h.turn("Hand*", 0.0, 0.0, (c * 14.0).sin() * 14.0 * (1.0 - on));
            h.pose.dials[BROW] = -0.8 + on * 1.4;
            h.pose.dials[TEARS] = 0.3 + (1.0 - on) * 0.4;
        }
        act::GUARD => {
            h.play(SHIELD, t, 1.0);
            let on = ramp(t, 60.0, FIRST - 24.0);
            h.play(HUG, t, 1.0 - on);
            h.play(POINT, pointing(b), on);
        }
        _ if b.act == act::FLOOD => {
            // 물결이 밀려갈 쪽으로 몸을 틀어 민다. 규칙은 양 끝에서 번갈아 보낸다.
            let every = (100 - 8 * b.level) as f32;
            let (n, since) = (((t - 1.0) / every).max(0.0) as u32, (t - 1.0).max(0.0) % every);
            let more = n <= b.level;
            h.play(PUSH, if more { since } else { PUSHED }, 1.0);
            let way = if (n % 2 == 1) == (b.beat % 2 == 1) { 1.0 } else { -1.0 };
            let twist = if more { ramp(since, 4.0, 26.0) * (1.0 - ramp(since, NOTICE + 10.0, PUSHED)) } else { 0.0 };
            // 등을 보이지 않게 늘 남쪽(카메라 쪽)을 거쳐 돈다. 얼굴이 조금은 보이게 다 돌지는 않는다.
            let aside = (m.yaw.to_degrees()).rem_euclid(360.0) - 180.0;
            h.turn("Hips", 0.0, twist * (way * 78.0 - aside), 0.0);
            let strain = ramp(since, 10.0, NOTICE - 8.0) * (1.0 - ramp(since, NOTICE - 8.0, NOTICE)) * if more { 1.0 } else { 0.0 };
            h.turn("Arm*", 0.0, shiver(2.3) * 4.0 * strain, 0.0);
            h.pose.dials[BROW] = 0.6;
            h.pose.dials[TEARS] = 0.6;
        }
        _ if b.act == act::STORM => {
            // 두 방울에 한 번 크게 들썩이고, 방울마다 살짝 움찔한다. 비가 그치면 갠다.
            let every = (26 - 4 * b.level) as f32;
            let up = ramp(t, 0.0, 26.0) * (1.0 - ramp(t, 412.0, 438.0));
            let rain = ramp(t, 26.0, 48.0) * (1.0 - ramp(t, 400.0, 416.0));
            h.play(HUG, 0.0, 1.0 - rain);
            h.play(RUMBLE, (t / every / 2.0).fract() * RUMBLED, rain);
            let drop = (t / every).fract();
            h.shift("Hips", 0.0, -0.12 * (1.0 - drop) * ramp(drop, 0.0, 0.2) * rain, 0.0);
            h.size("Puff*", 1.0 + 0.12 * up, 1.0 + 0.12 * up, 1.0 + 0.12 * up);
            h.turn("Head", 0.0, shiver(2.2) * 2.0 * up, shiver(1.7) * 2.0 * up);
            h.pose.dials[GLOOM] = up;
            h.pose.dials[BROW] = -0.8 + 1.8 * up;
        }
        _ => {
            // 아직 모르는 공격. 두 팔을 파닥이며 떼쓴다.
            h.turn("Arm*", 0.0, 30.0, 16.0 + (c * 9.0).sin() * 24.0);
            h.turn("Fore*", 0.0, 10.0, (c * 9.0 - 0.7).sin() * 18.0);
            h.turn("Body", (c * 4.5).sin() * 7.0, 0.0, 0.0);
            h.pose.dials[BROW] = 0.4;
            h.pose.dials[MOUTH] = 0.6;
        }
    }
}

/// 구름이 뒤집어쓰고 있던 도둑의 두건. 44틱에 벗겨져 뒤로 날아가며 작아진다.
fn hood(s: &mut Stage, look: &Look, t: f32, c: impl Fn(u32) -> u32) {
    let off = ((t - 44.0) / 24.0).clamp(0.0, 1.0);
    if off >= 1.0 {
        return;
    }
    let away = Vec3::new(0.5 * off, 3.4 * off - 2.6 * off * off, 3.0 * off);
    let turn = Quat::from_rotation_x(off * 5.0);
    let size = 1.0 - off * off;
    look.on(s, "Head", |rig| {
        let mut part = |shape, at: Vec3, lean: Quat, wide: Vec3, color: u32| rig.turned(shape, away + turn * (at * size) + Vec3::Y * 0.35, turn * lean, wide * size, hex(c(color)));
        part(Ball, Vec3::new(0.0, 0.0, 0.16), Quat::IDENTITY, Vec3::new(3.45, 2.9, 3.0), 0x4a3796);
        part(Ball, Vec3::new(0.0, -0.1, -0.82), Quat::IDENTITY, Vec3::new(2.1, 1.95, 1.3), 0x120b26);
        part(Ring, Vec3::new(0.0, -0.1, -1.12), Quat::from_rotation_x(FRAC_PI_2), Vec3::new(2.25, 2.2, 2.1), 0xe0a53c);
        // 뒤로 꺾인 끝과 방울
        part(Cone, Vec3::new(0.0, 1.5, 0.55), Quat::from_rotation_x(0.5), Vec3::new(1.9, 1.5, 1.9), 0x4a3796);
        part(Cone, Vec3::new(0.05, 1.95, 1.2), Quat::from_rotation_x(1.5), Vec3::new(0.8, 1.3, 0.8), 0x4a3796);
        part(Ball, Vec3::new(0.05, 1.95, 1.95), Quat::IDENTITY, Vec3::splat(0.36), 0xe8b23e);
    });
    if off == 0.0 {
        // 아직 도둑인 척하는 두 눈.
        look.on(s, "Head", |rig| {
            rig.material = GLOW;
            for side in [-0.38f32, 0.38] {
                rig.part(Ball, [side, 0.35, -1.42], [0.4, 0.5, 0.16], 0xffc928);
            }
        });
    }
}

pub fn draw_cloud(s: &mut Stage, b: &Boss, look: &Look, time: f32) {
    let at = look.model.w_axis.truncate();
    let lit = b.flash > 21;
    let solid = if lit { GLOW } else { PLAIN };
    let c = |color: u32| if lit { 0xffffff } else { color };
    let [shut, brow, mouth, tears, glad, gloom] = look.dials;
    look.body(s, &[Cloud], lit, Vec3::ONE.lerp(Vec3::new(0.3, 0.3, 0.46), gloom.clamp(0.0, 1.0)));
    let happy = glad > 0.5;
    let open = 1.0 - if time % 3.9 < 0.1 { 0.85 } else { shut.clamp(0.0, 1.0) * 0.85 };
    look.on(s, "Head", |rig| {
        rig.material = solid;
        for side in [-0.42f32, 0.42] {
            if happy && shut > 0.5 {
                // 활처럼 접힌 웃는 눈.
                for i in -6..=6 {
                    let x = i as f32 / 6.0;
                    let lean = Quat::from_rotation_z(-x * 0.9);
                    rig.turned(Ball, Vec3::new(side + x * 0.19, 0.24 - x * x * 0.17, -1.03), lean, Vec3::new(0.14, 0.1, 0.12), hex(DARK));
                }
            } else {
                rig.part(Ball, [side, 0.12, -1.0], [0.4, 0.55 * open, 0.2], DARK);
                if open > 0.5 {
                    rig.part(Ball, [side - 0.07, 0.25, -1.1], [0.15, 0.18, 0.08], WHITE);
                    rig.part(Ball, [side + 0.08, 0.0, -1.1], [0.08; 3], WHITE);
                }
            }
            // 슬프면 바깥이 처지고, 화나면 안쪽이 처진다. 웃으면 높이 들린다.
            let tilt = Quat::from_rotation_z(side.signum() * if happy { -0.3 } else { brow * 0.5 });
            let high = if happy { 0.6 } else { 0.56 - brow.max(0.0) * 0.08 };
            rig.turned(Box, Vec3::new(side, high, -0.98), tilt, Vec3::new(if happy { 0.28 } else { 0.38 }, 0.08, 0.08), hex(c(0x8a7fc0)));
            rig.part(Ball, [side * 1.75, -0.18, -0.86], [0.34, 0.2, 0.14], c(0xff9fc0));
        }
        let wide = mouth.clamp(0.0, 1.5);
        if happy {
            // 끝이 올라간 큰 입. 가운데로 갈수록 두툼하다.
            for i in -8..=8 {
                let x = i as f32 / 8.0;
                let deep = 0.07 + (0.17 + wide * 0.2) * (1.0 - x * x).sqrt();
                rig.part(Ball, [x * 0.3, -0.24 + x * x * 0.06 - deep * 0.5, -1.05 + x * x * 0.03], [0.1, deep, 0.12], c(0xb0457a));
            }
            rig.part(Ball, [0.0, -0.36 - wide * 0.16, -1.09], [0.28, 0.1 + wide * 0.06, 0.07], c(0xf286ac));
        } else {
            rig.part(Ball, [0.0, -0.36 - wide * 0.05, -1.04], [0.26 + wide * 0.2, 0.1 + wide * 0.26, 0.14], c(0xb0457a));
            if wide > 0.7 {
                rig.part(Ball, [0.0, -0.42 - wide * 0.1, -1.09], [0.2 + wide * 0.08, wide * 0.12, 0.08], c(0xf286ac));
            }
        }
        if !happy && tears > 0.02 {
            // 눈물은 볼을 타고 떨어지고, 엉엉 울면 양옆으로 튄다.
            for side in [-0.42f32, 0.42] {
                for i in 0..1 + (tears * 3.0) as i32 {
                    let fall = (time * 1.6 + i as f32 * 0.25 + side).fract();
                    rig.part(Ball, [side * (1.1 + fall * tears * 1.6), -0.15 - fall * 1.1, -1.12], [0.17, 0.26, 0.17], 0x6fd0f0);
                }
            }
        }
    });
    if gloom > 0.05 {
        // 먹구름 속에서 이따금 번개가 비친다.
        let flash = (1.0 - (b.ticks % (26 - 4 * b.level)) as f32 / 8.0).max(0.0) * gloom;
        let mut rig = Rig { material: GLOW, ..Rig::new(s.out, at, Quat::IDENTITY) };
        for i in 0..5 {
            let turn = Quat::from_rotation_y(time * 5.0 + i as f32 * TAU / 5.0);
            rig.turned(Ball, turn * Vec3::new(1.95, (time * 7.0 + i as f32 * 2.0).sin() * 0.6, 0.0), turn * Quat::from_rotation_z(0.7), Vec3::new(0.09, 0.5 + flash, 0.09), hex(0xffe27a));
        }
    }
    if b.act == 20 + act::DRIFT && !happy && b.dazed == 0 && b.ticks <= act::SNIFF {
        // 곧 뿌릴 눈물이 머리 위에 맺힌다.
        let grow = b.ticks as f32 / act::SNIFF as f32 * 0.6;
        for side in [-0.6f32, 0.0, 0.6] {
            fx::missile(s.out, Style::Of(Element::Water), look.model.transform_point3(Vec3::new(side, 2.6 - side.abs() * 0.4, -0.2)), Vec3::NEG_Y, grow * 0.5, (0, 0.0));
        }
    }
    // 놀러 온 친구에게는 싸울 때의 기운이 없다.
    if happy || b.max <= 0.0 {
        return;
    }
    if b.act == act::PAIR && b.dazed == 0 && b.ticks > 60 {
        // 쏘는 손끝에 기운이 모인다.
        let since = pointing(b);
        let grow = ramp(since, -20.0, -2.0) * (1.0 - ramp(since, 0.0, 8.0));
        let tip = look.spot("HandR", Vec3::new(2.05, -0.9, -0.05));
        fx::missile(s.out, Style::Tint(hex(0xff6fb5)), tip, Vec3::NEG_Y, 0.3 * grow, (0, 0.0));
    }
    let changing = b.act % 10 == act::CHANGE;
    if changing {
        hood(s, look, b.ticks as f32, c);
    }
    if b.act != act::STORM {
        aura(s, b, at, if changing { 1.0 } else { 0.0 });
    }
    if changing {
        shell(s, at);
    }
}
