//! 태엽 두꺼비 째깍의 동작과 얼굴. 모형과 뼈대는 `assets/toad.py`가 만든다.
//!
//! 앉은 몸이 웅크리고 기울어도 손발이 바닥에 붙어 있도록, 토막에는 몸과 손발의 자리를 적고 팔다리의 관절은 그 자리에 닿게 계산한다.

use glam::{EulerRot, Mat3, Mat4, Quat, Vec3};
use sim::DT;
use sim::boss::Boss;
use sim::clock::{LASH, LASH_ARC, act, wound};
use std::f32::consts::{FRAC_PI_2, TAU};

use crate::clock;
use crate::models::{DARK, Rig, WHITE, glare, hex};
use crate::puppet::{Hands, Key, Look, Moves, Stage, Sway, Track, Track::*, hit, k, pop};
use crate::render::{GLOW, PLAIN};
use crate::shapes::Shape::*;

const BRASS: u32 = 0xe2a93b;
const COPPER: u32 = 0xc8703f;
const FACE: u32 = 0xfff1d0;

// 규칙(sim/src/clock.rs)이 공개하지 않은 틱. 세기로 고르는 것은 셋씩이다.
/// 들이받기: 줄을 맞추는 틱(LINE_UP), 알리는 틱(LOCK), 달리는 틱(RUN / RUSH), 숨을 고르는 틱(SKID).
const LINE_UP: f32 = 40.0;
const LOCK: [f32; 3] = [50.0, 44.0, 40.0];
const RUSH: [f32; 3] = [42.0, 37.0, 33.0];
const SKID: f32 = 22.0;
/// 혀: 첫 혀를 알리기 시작하는 틱(LICK), 알리는 틱(LASH_WAIT), 초당 도는 각도(LASH_TURN).
const LICK: u32 = 24;
const LASH_WAIT: u32 = 36;
const LASH_TURN: [f32; 3] = [2.0, 2.4, 2.8];
/// 혀를 감아 들이는 틱. 규칙은 마지막 혀 뒤에 10틱만 남긴다. 더 줄이면 한 틱에 0.7m를 넘게 튄다.
const REEL: f32 = 12.0;
/// 발을 두고 몸과 고개를 이보다 더 비틀지는 않는다.
const TWIST: f32 = 1.75;
/// 첫 물결의 틱(TICK), 물결의 수와 사이의 틱(SWINGS).
const TICK: f32 = 45.0;
const SWINGS: [(f32, f32); 3] = [(3.0, 70.0), (4.0, 60.0), (6.0, 58.0)];
/// 시곗바늘이 돌기 시작하는 틱(HAND_WAIT)과 사라지는 틱(HANDS). 종은 그동안 1초마다 친다.
const CHIME: f32 = 48.0;
const HANDS: [f32; 3] = [360.0, 400.0, 420.0];
const TOLL: f32 = 60.0;
/// 폭탄과 톱니를 하나씩 부르는 사이의 틱, 첫 톱니의 틱.
const CALL: f32 = 25.0;
const FIRST_GEAR: f32 = 20.0;
/// `DASH` 토막에서 내달리기 시작하는 때와 멈추는 때. 규칙의 틱은 `dash`가 여기에 맞춘다.
const RUN: (f32, f32) = (45.0, 95.0);

/// `Pose::dials`의 뜻: 감은 정도, 눈썹을 세운 정도(음수면 처진다), 눈길, 입안에 문 불덩이(1을 넘으면 뱉을 자리로 나온다), 울리는 시계.
const SHUT: usize = 0;
const BROW: usize = 1;
const SIDE: usize = 2;
const HIGH: usize = 3;
const LOAD: usize = 4;
const RING: usize = 5;

/// 몸의 토막에서 `Dial`의 뜻: 뒤로 젖히기, 왼쪽으로 돌기, 왼쪽으로 기울기(도), 위와 뒤로 옮기기(미터), 늘어난 키(0이면 그대로).
const PITCH: usize = 0;
const YAW: usize = 1;
const ROLL: usize = 2;
const UP: usize = 3;
const BACK: usize = 4;
const TALL: usize = 5;
/// 손발의 토막에서 `Dial`의 뜻: 바깥으로, 그리고 `UP`과 `BACK`으로 옮기기, 발끝을 들기(도).
const OUT: usize = 0;
const TOE: usize = 1;

pub const SWAYS: &[Sway] = &[
    Sway { bone: "Belly", tip: [0.0, -0.3, -0.8], stiff: 170.0, damp: 9.0, most: 9.0 },
    Sway { bone: "EyeR", tip: [0.1, 0.6, 0.0], stiff: 230.0, damp: 11.0, most: 13.0 },
    Sway { bone: "EyeL", tip: [-0.1, 0.6, 0.0], stiff: 230.0, damp: 11.0, most: 13.0 },
    Sway { bone: "Throat", tip: [0.0, -0.4, -0.4], stiff: 120.0, damp: 7.0, most: 14.0 },
    Sway { bone: "Key", tip: [0.0, 1.0, 0.95], stiff: 260.0, damp: 9.0, most: 11.0 },
];

const fn to(at: f32, x: f32) -> Key {
    k(at, x, 0.0, 0.0)
}

const fn slam(at: f32, x: f32) -> Key {
    hit(at, x, 0.0, 0.0)
}

const fn spring(at: f32, x: f32) -> Key {
    pop(at, x, 0.0, 0.0)
}

/// 동작 하나. 몸, 뒷발, 앞발은 자리로, 나머지는 뼈로 적는다.
struct Act {
    body: &'static [Track],
    legs: &'static [Track],
    arms: &'static [Track],
    rest: &'static [Track],
}

/// 깊이 웅크렸다가 `LEAP`에 다리를 쭉 펴며 뛰고, 두 앞발을 치켜들어 덮치고, `LAND`에 납작해진다.
const HOP: Act = Act {
    body: &[
        Dial(PITCH, &[to(0.0, 0.0), to(26.0, -9.0), to(38.0, 24.0), to(54.0, 6.0), slam(68.0, -16.0), spring(80.0, 0.0)]),
        Dial(UP, &[to(0.0, 0.0), to(26.0, -0.13), to(32.0, -0.13), to(38.0, 0.12), to(60.0, 0.05), slam(68.0, -0.24), spring(80.0, 0.0)]),
        Dial(BACK, &[to(0.0, 0.0), to(26.0, 0.16), to(38.0, -0.1), slam(68.0, 0.0)]),
        Dial(TALL, &[to(0.0, 0.0), to(26.0, -0.32), to(32.0, -0.34), to(38.0, 0.26), to(54.0, 0.02), to(63.0, 0.12), slam(69.0, -0.4), spring(82.0, 0.0)]),
    ],
    legs: &[
        Dial(OUT, &[to(0.0, 0.0), to(26.0, 0.12), to(32.0, 0.1), to(39.0, -0.22), to(54.0, 0.1), slam(68.0, 0.2), to(82.0, 0.0)]),
        Dial(UP, &[to(32.0, 0.0), to(39.0, -0.72), to(48.0, -0.5), to(58.0, 0.12), slam(68.0, 0.0)]),
        Dial(BACK, &[to(32.0, 0.0), to(39.0, 0.75), to(48.0, 0.65), to(58.0, -0.3), slam(68.0, 0.0)]),
        Dial(TOE, &[to(31.0, 0.0), to(38.0, -75.0), to(48.0, -60.0), to(58.0, 22.0), slam(68.0, 0.0)]),
    ],
    arms: &[
        Dial(OUT, &[to(0.0, 0.0), to(26.0, 0.12), to(32.0, 0.1), to(50.0, 0.75), to(58.0, 0.7), slam(68.0, 0.3), to(82.0, 0.0)]),
        Dial(UP, &[to(31.0, 0.0), to(40.0, 0.4), to(52.0, 1.5), to(59.0, 1.45), slam(68.0, 0.0)]),
        Dial(BACK, &[to(0.0, 0.0), to(26.0, 0.1), to(32.0, 0.1), to(40.0, 0.6), to(52.0, 0.3), slam(68.0, -0.1), to(82.0, 0.0)]),
        Dial(TOE, &[to(31.0, 0.0), to(40.0, -40.0), to(52.0, 70.0), to(59.0, 60.0), slam(68.0, 0.0)]),
    ],
    rest: &[
        Turn("Head", &[k(0.0, 0.0, 0.0, 0.0), k(26.0, 8.0, 0.0, 0.0), k(38.0, -4.0, 0.0, 0.0), k(48.0, 5.0, 0.0, 0.0), k(60.0, 5.0, 0.0, 0.0), hit(68.0, 8.0, 0.0, 0.0), pop(82.0, 0.0, 0.0, 0.0)]),
        Turn("Jaw", &[k(34.0, 0.0, 0.0, 0.0), k(48.0, -18.0, 0.0, 0.0), k(60.0, -18.0, 0.0, 0.0), hit(68.0, 0.0, 0.0, 0.0), k(74.0, -7.0, 0.0, 0.0), k(82.0, 0.0, 0.0, 0.0)]),
        // 웅크리면 턱에 시계가 가리지 않게 배를 내밀고, 입을 벌리면 턱에 닿지 않게 당긴다.
        Shift("Belly", &[k(0.0, 0.0, 0.0, 0.0), k(26.0, 0.0, 0.0, -0.22), k(32.0, 0.0, 0.0, -0.22), k(48.0, 0.0, -0.08, 0.26), k(60.0, 0.0, -0.08, 0.26), k(67.0, 0.0, 0.0, 0.0)]),
        Size("Throat", &[k(0.0, 1.0, 1.0, 1.0), k(26.0, 1.25, 1.35, 1.25), k(38.0, 0.9, 0.9, 0.9), hit(70.0, 1.3, 1.4, 1.3), pop(82.0, 1.0, 1.0, 1.0)]),
        Dial(SHUT, &[to(0.0, 0.0), to(24.0, 0.35), to(36.0, 0.0), to(64.0, 0.0), slam(68.0, 1.0), to(80.0, 0.0)]),
        Dial(BROW, &[to(0.0, 0.2), to(24.0, 1.0), to(66.0, 1.0), to(84.0, 0.2)]),
        Dial(HIGH, &[to(0.0, 0.0), to(26.0, 0.5), to(40.0, 0.2), to(56.0, -0.6), to(82.0, 0.0)]),
    ],
};

/// `GULP`까지 볼과 울음주머니를 부풀리며 젖혔다가 앞으로 내밀며 입을 벌린다. 뱉을 때마다의 반동은 `pose`가 더한다.
const SPIT: Act = Act {
    body: &[
        Dial(PITCH, &[to(0.0, 0.0), to(28.0, 22.0), slam(36.0, -8.0), to(62.0, -6.0), to(80.0, 0.0)]),
        Dial(UP, &[to(0.0, 0.0), to(28.0, 0.1), slam(36.0, -0.26), to(62.0, -0.24), to(80.0, 0.0)]),
        Dial(BACK, &[to(0.0, 0.0), to(28.0, 0.22), slam(36.0, -0.2), to(62.0, -0.12), to(80.0, 0.0)]),
        Dial(TALL, &[to(0.0, 0.0), to(28.0, 0.12), slam(36.0, -0.08), to(80.0, 0.0)]),
    ],
    legs: &[Dial(OUT, &[to(0.0, 0.0), to(28.0, 0.12), to(62.0, 0.12), to(80.0, 0.0)])],
    arms: &[
        Dial(OUT, &[to(0.0, 0.0), to(28.0, 0.35), to(36.0, 0.2), to(80.0, 0.0)]),
        Dial(UP, &[to(0.0, 0.0), to(26.0, 0.3), slam(36.0, 0.0)]),
        Dial(TOE, &[to(0.0, 0.0), to(26.0, 35.0), slam(36.0, 0.0)]),
    ],
    rest: &[
        Turn("Head", &[k(0.0, 0.0, 0.0, 0.0), k(28.0, 12.0, 0.0, 0.0), hit(36.0, 10.0, 0.0, 0.0), k(62.0, 8.0, 0.0, 0.0), k(80.0, 0.0, 0.0, 0.0)]),
        Turn("Jaw", &[k(0.0, 0.0, 0.0, 0.0), k(14.0, -9.0, 0.0, 0.0), k(29.0, -13.0, 0.0, 0.0), hit(36.0, -28.0, 0.0, 0.0), k(62.0, -27.0, 0.0, 0.0), k(74.0, 0.0, 0.0, 0.0)]),
        Shift("Belly", &[k(28.0, 0.0, 0.0, 0.0), k(36.0, 0.0, -0.08, 0.3), k(62.0, 0.0, -0.08, 0.3), k(74.0, 0.0, 0.0, 0.0)]),
        Size("Cheek*", &[k(0.0, 1.0, 1.0, 1.0), k(28.0, 1.5, 1.7, 1.45), k(36.0, 1.35, 1.45, 1.3), k(62.0, 0.92, 0.9, 0.95), k(78.0, 1.0, 1.0, 1.0)]),
        Size("Throat", &[k(0.0, 1.0, 1.0, 1.0), k(28.0, 1.4, 1.75, 1.5), k(36.0, 1.2, 1.4, 1.25), k(62.0, 0.9, 0.85, 0.9), k(78.0, 1.0, 1.0, 1.0)]),
        Dial(SHUT, &[to(0.0, 0.0), to(26.0, 0.5), to(35.0, 0.0), to(64.0, 0.0), to(70.0, 0.6), to(80.0, 0.0)]),
        Dial(BROW, &[to(0.0, 0.2), to(26.0, 1.0), to(62.0, 1.0), to(80.0, 0.1)]),
        Dial(LOAD, &[to(4.0, 0.0), to(31.0, 1.0), slam(36.0, 2.0)]),
    ],
};

/// 뒷발로 앉아 몸을 세우고 두 앞발을 든 자세. 폭탄과 종소리가 함께 쓴다.
const REAR: Act = Act {
    body: &[Dial(PITCH, &[to(0.0, 26.0)]), Dial(UP, &[to(0.0, 0.1)]), Dial(BACK, &[to(0.0, 0.06)]), Dial(TALL, &[to(0.0, 0.07)])],
    legs: &[Dial(OUT, &[to(0.0, 0.16)]), Dial(BACK, &[to(0.0, -0.1)])],
    arms: &[Dial(OUT, &[to(0.0, 0.75)]), Dial(UP, &[to(0.0, 0.95)]), Dial(BACK, &[to(0.0, 0.35)]), Dial(TOE, &[to(0.0, 55.0)])],
    rest: &[],
};

/// 한 앞발을 20, 45, 70틱에 바닥으로 내리친다. 앞의 둘은 오른발과 왼발이 번갈아, 마지막은 함께다. 톱니가 셋보다 많으면 `pound`가 앞의 둘을 거듭한다.
const POUND: Act = Act {
    body: &[
        Dial(PITCH, &[to(0.0, 0.0), to(13.0, 20.0), slam(20.0, -14.0), to(26.0, -10.0), to(38.0, 20.0), slam(45.0, -14.0), to(51.0, -10.0), to(60.0, 28.0), slam(70.0, -18.0), to(78.0, -14.0), to(98.0, 0.0)]),
        Dial(ROLL, &[to(0.0, 0.0), to(13.0, 9.0), slam(20.0, -10.0), to(26.0, -7.0), to(38.0, -9.0), slam(45.0, 10.0), to(51.0, 7.0), to(60.0, 0.0)]),
        Dial(YAW, &[to(0.0, 0.0), to(13.0, -14.0), slam(20.0, 12.0), to(38.0, 14.0), slam(45.0, -12.0), to(60.0, 0.0)]),
        Dial(UP, &[to(0.0, 0.0), to(13.0, 0.12), slam(20.0, -0.08), to(38.0, 0.12), slam(45.0, -0.08), to(60.0, 0.2), slam(70.0, -0.12), to(98.0, 0.0)]),
        Dial(TALL, &[to(0.0, 0.0), to(13.0, 0.08), slam(20.0, -0.16), to(38.0, 0.08), slam(45.0, -0.16), to(60.0, 0.14), slam(70.0, -0.28), spring(88.0, 0.0)]),
    ],
    legs: &[Dial(OUT, &[to(0.0, 0.0), to(14.0, 0.15), to(80.0, 0.15), to(98.0, 0.0)])],
    arms: &[],
    rest: &[
        Turn("Head", &[k(0.0, 0.0, 0.0, 0.0), k(13.0, -8.0, 0.0, 0.0), hit(20.0, 14.0, 0.0, 0.0), k(38.0, -8.0, 0.0, 0.0), hit(45.0, 14.0, 0.0, 0.0), k(60.0, -12.0, 0.0, 0.0), hit(70.0, 18.0, 0.0, 0.0), k(98.0, 0.0, 0.0, 0.0)]),
        Turn("Jaw", &[k(0.0, 0.0, 0.0, 0.0), k(56.0, 0.0, 0.0, 0.0), k(64.0, -22.0, 0.0, 0.0), hit(70.0, -4.0, 0.0, 0.0), k(98.0, 0.0, 0.0, 0.0)]),
        Dial(BROW, &[to(0.0, 0.2), to(14.0, 1.0), to(80.0, 1.0), to(98.0, 0.2)]),
        Dial(SHUT, &[to(66.0, 0.0), slam(70.0, 1.0), to(80.0, 0.0)]),
    ],
};
const POUND_R: &[Track] = &[
    Dial(OUT, &[to(0.0, 0.0), to(13.0, 0.45), slam(20.0, 0.15), to(50.0, 0.1), to(60.0, 0.55), slam(70.0, 0.15), to(98.0, 0.0)]),
    Dial(UP, &[to(0.0, 0.0), to(13.0, 1.6), slam(20.0, 0.0), to(50.0, 0.0), to(60.0, 1.75), slam(70.0, 0.0)]),
    Dial(BACK, &[to(0.0, 0.0), to(13.0, 0.3), slam(20.0, -0.25), to(50.0, 0.0), to(60.0, 0.3), slam(70.0, -0.25), to(98.0, 0.0)]),
    Dial(TOE, &[to(0.0, 0.0), to(13.0, 75.0), slam(20.0, 0.0), to(50.0, 0.0), to(60.0, 80.0), slam(70.0, 0.0)]),
];
const POUND_L: &[Track] = &[
    Dial(OUT, &[to(25.0, 0.0), to(38.0, 0.45), slam(45.0, 0.15), to(50.0, 0.12), to(60.0, 0.55), slam(70.0, 0.15), to(98.0, 0.0)]),
    Dial(UP, &[to(25.0, 0.0), to(38.0, 1.6), slam(45.0, 0.0), to(50.0, 0.0), to(60.0, 1.75), slam(70.0, 0.0)]),
    Dial(BACK, &[to(25.0, 0.0), to(38.0, 0.3), slam(45.0, -0.25), to(50.0, -0.1), to(60.0, 0.3), slam(70.0, -0.25), to(98.0, 0.0)]),
    Dial(TOE, &[to(25.0, 0.0), to(38.0, 75.0), slam(45.0, 0.0), to(50.0, 0.0), to(60.0, 80.0), slam(70.0, 0.0)]),
];

/// 몸을 말아 힘을 모았다가 30틱에 가슴을 펴며 갑옷을 두르고 뽐낸다.
const CLAD: Act = Act {
    body: &[
        Dial(PITCH, &[to(0.0, 0.0), to(20.0, -9.0), slam(30.0, 20.0), to(52.0, 14.0), to(70.0, 0.0)]),
        Dial(UP, &[to(0.0, 0.0), to(20.0, -0.14), slam(30.0, 0.12), to(52.0, 0.06), to(70.0, 0.0)]),
        Dial(TALL, &[to(0.0, 0.0), to(20.0, -0.26), slam(30.0, 0.16), spring(42.0, 0.05), to(70.0, 0.0)]),
    ],
    legs: &[Dial(OUT, &[to(0.0, 0.0), to(20.0, -0.05), slam(30.0, 0.2), to(52.0, 0.2), to(70.0, 0.0)])],
    arms: &[
        Dial(OUT, &[to(0.0, 0.0), to(20.0, -0.35), slam(31.0, 0.7), to(52.0, 0.65), to(70.0, 0.0)]),
        Dial(UP, &[to(0.0, 0.0), to(20.0, 0.42), slam(31.0, 0.75), to(38.0, 0.6), to(52.0, 0.65), to(70.0, 0.0)]),
        Dial(BACK, &[to(0.0, 0.0), to(20.0, -0.2), slam(31.0, 0.35), to(52.0, 0.35), to(70.0, 0.0)]),
        Dial(TOE, &[to(0.0, 0.0), to(20.0, 20.0), slam(31.0, 60.0), to(52.0, 55.0), to(70.0, 0.0)]),
    ],
    rest: &[
        Turn("Head", &[k(0.0, 0.0, 0.0, 0.0), k(20.0, -8.0, 0.0, 0.0), hit(30.0, 6.0, 0.0, 0.0), k(52.0, 4.0, 0.0, 6.0), k(70.0, 0.0, 0.0, 0.0)]),
        Shift("Belly", &[k(0.0, 0.0, 0.0, 0.0), k(20.0, 0.0, 0.0, -0.22), hit(30.0, 0.0, 0.0, 0.0)]),
        Size("Throat", &[k(0.0, 1.0, 1.0, 1.0), k(24.0, 0.85, 0.85, 0.85), hit(31.0, 1.35, 1.5, 1.4), k(52.0, 1.25, 1.3, 1.25), k(70.0, 1.0, 1.0, 1.0)]),
        Dial(SHUT, &[to(0.0, 0.0), to(16.0, 1.0), to(26.0, 1.0), to(31.0, 0.0), to(44.0, 0.3), to(70.0, 0.0)]),
        Dial(BROW, &[to(0.0, 0.0), to(24.0, 1.0), to(60.0, 0.8), to(70.0, 0.2)]),
    ],
};

/// 고개를 낮추고 물러나며 힘을 모으는 자세, 엎드려 내달리는 자세, 앞발로 버티며 멎는 자세. 발 구르기는 `pose`가 더한다.
const DASH: Act = Act {
    body: &[
        Dial(PITCH, &[to(0.0, 0.0), to(30.0, -9.0), to(RUN.0 - 5.0, -5.0), slam(RUN.0 + 4.0, -30.0), to(RUN.1 - 4.0, -28.0), to(RUN.1 + 6.0, 20.0), to(RUN.1 + 22.0, 0.0)]),
        Dial(UP, &[to(0.0, 0.0), to(30.0, -0.06), to(RUN.0 - 2.0, -0.1), slam(RUN.0 + 4.0, 0.22), to(RUN.1, 0.2), to(RUN.1 + 7.0, 0.0)]),
        Dial(BACK, &[to(0.0, 0.0), to(RUN.0 - 5.0, 0.36), slam(RUN.0 + 4.0, -0.25), to(RUN.1, -0.2), to(RUN.1 + 7.0, 0.25), to(RUN.1 + 22.0, 0.0)]),
        Dial(TALL, &[to(0.0, 0.0), to(RUN.0 - 4.0, -0.22), slam(RUN.0 + 4.0, 0.08), to(RUN.1, 0.04), to(RUN.1 + 6.0, -0.14), spring(RUN.1 + 20.0, 0.0)]),
    ],
    legs: &[],
    arms: &[
        Dial(BACK, &[to(RUN.1 - 3.0, 0.0), to(RUN.1 + 5.0, -0.25), to(RUN.1 + 22.0, 0.0)]),
        Dial(TOE, &[to(RUN.1 - 3.0, 0.0), to(RUN.1 + 5.0, 28.0), to(RUN.1 + 22.0, 0.0)]),
    ],
    rest: &[
        Shift("Belly", &[k(0.0, 0.0, 0.0, 0.0), k(20.0, 0.0, 0.0, -0.22), k(RUN.0 - 2.0, 0.0, 0.0, -0.22), k(RUN.0 + 6.0, 0.0, 0.0, 0.0)]),
        Turn("Head", &[k(0.0, 0.0, 0.0, 0.0), k(30.0, -8.0, 0.0, 0.0), hit(RUN.0 + 4.0, 2.0, 0.0, 0.0), k(RUN.1, 2.0, 0.0, 0.0), k(RUN.1 + 6.0, 12.0, 0.0, 0.0), k(RUN.1 + 22.0, 0.0, 0.0, 0.0)]),
        Dial(BROW, &[to(0.0, 0.2), to(20.0, 1.0), to(RUN.1, 1.0), to(RUN.1 + 22.0, 0.0)]),
        Dial(HIGH, &[to(0.0, 0.0), to(30.0, 0.6), to(RUN.1, 0.6), to(RUN.1 + 22.0, 0.0)]),
        Dial(SHUT, &[to(0.0, 0.0), to(30.0, 0.35), to(RUN.1, 0.2), to(RUN.1 + 5.0, 0.8), to(RUN.1 + 20.0, 0.0)]),
    ],
};

/// 배의 시계를 내밀고 두 팔을 활짝 벌린다. 종은 `pose`가 울린다.
const OPEN: Act = Act {
    body: &[
        Dial(PITCH, &[to(0.0, 0.0), to(CHIME - 14.0, -10.0), to(CHIME, 30.0)]),
        Dial(UP, &[to(0.0, 0.0), to(CHIME - 14.0, -0.12), to(CHIME, 0.16)]),
        Dial(BACK, &[to(0.0, 0.0), to(CHIME, 0.08)]),
        Dial(TALL, &[to(0.0, 0.0), to(CHIME - 14.0, -0.2), to(CHIME, 0.1)]),
    ],
    legs: &[Dial(OUT, &[to(0.0, 0.0), to(CHIME, 0.22)]), Dial(BACK, &[to(0.0, 0.0), to(CHIME, -0.15)])],
    arms: &[
        Dial(OUT, &[to(0.0, 0.0), to(CHIME - 14.0, -0.4), to(CHIME, 0.95)]),
        Dial(UP, &[to(0.0, 0.0), to(CHIME - 14.0, 0.45), to(CHIME, 1.3)]),
        Dial(BACK, &[to(0.0, 0.0), to(CHIME - 14.0, -0.15), to(CHIME, 0.45)]),
        Dial(TOE, &[to(0.0, 0.0), to(CHIME - 14.0, 30.0), to(CHIME, 60.0)]),
    ],
    rest: &[
        Turn("Head", &[k(0.0, 0.0, 0.0, 0.0), k(CHIME - 14.0, -14.0, 0.0, 0.0), k(CHIME, -6.0, 0.0, 0.0)]),
        Size("Belly", &[k(0.0, 1.0, 1.0, 1.0), k(CHIME - 14.0, 0.92, 0.95, 0.92), k(CHIME, 1.08, 1.05, 1.1)]),
        Dial(SHUT, &[to(0.0, 0.0), to(CHIME - 12.0, 1.0), to(CHIME - 2.0, 0.0)]),
        Dial(BROW, &[to(0.0, 0.2), to(CHIME, 0.7)]),
    ],
};

/// 기운이 풀려 퍼진 자세.
const LIMP: Act = Act {
    body: &[Dial(PITCH, &[to(0.0, -7.0)]), Dial(UP, &[to(0.0, -0.13)]), Dial(TALL, &[to(0.0, -0.2)])],
    legs: &[Dial(OUT, &[to(0.0, 0.35)]), Dial(BACK, &[to(0.0, -0.25)])],
    arms: &[Dial(OUT, &[to(0.0, 0.4)]), Dial(BACK, &[to(0.0, 0.1)])],
    rest: &[Dial(BROW, &[to(0.0, -1.0)])],
};

/// `toad.py`의 관절 자리. 오른쪽이고, 왼쪽은 거울이다.
const HIPS: Vec3 = Vec3::new(0.0, -0.75, 0.4);
const SPINE: Vec3 = Vec3::new(0.0, -0.5, 0.3);
const CHEST: Vec3 = Vec3::new(0.0, -0.15, 0.2);
const LEG: [Vec3; 3] = [Vec3::new(0.75, -0.7, 0.5), Vec3::new(1.5, -0.5, 0.42), Vec3::new(1.85, -1.1, 0.85)];
const ARM: [Vec3; 3] = [Vec3::new(0.85, -0.3, -0.35), Vec3::new(1.4, -0.5, -0.3), Vec3::new(1.8, -0.88, -0.55)];
const FLOOR: f32 = -1.4;
/// 머리와 턱, 혀의 세 관절.
const HEAD: Vec3 = Vec3::new(0.0, 0.2, 0.25);
const JAW: Vec3 = Vec3::new(0.0, 0.2, 0.0);
const TONGUE: Vec3 = Vec3::new(0.0, 0.17, -0.45);
const LINK: f32 = 0.3;
/// 배의 시계.
const DIAL: Vec3 = Vec3::new(0.0, -0.8, -1.06);
/// 입을 다물 때 턱을 드는 각도(도).
const CLOSED: f32 = 4.2;

/// 앉은 자세에서 얼마나 벗어나는지. 손발은 오른쪽, 왼쪽의 차례이고 뜻은 토막의 `Dial`과 같다.
#[derive(Default)]
struct Plan {
    body: [f32; 6],
    /// 오른쪽으로 옮기는 거리.
    aside: f32,
    /// 앉은 자리에서 뛰어오른 높이.
    high: f32,
    legs: [[f32; 6]; 2],
    arms: [[f32; 6]; 2],
    /// `nod`와 `gape`로 돌린 머리와 턱.
    head: Quat,
    jaw: Quat,
    /// 혀를 뻗는 쪽(왼쪽으로 라디안)과 뻗은 정도(0~1).
    tongue: (f32, f32),
}

/// 토막의 `Dial`을 읽어 덧댄다. 엔진이 주는 다이얼을 잠깐 빌려 쓴다.
fn read(h: &mut Hands, clip: &[Track], t: f32, weight: f32, into: &mut [f32; 6]) {
    let kept = std::mem::take(&mut h.pose.dials);
    h.play(clip, t, 1.0);
    let got = std::mem::replace(&mut h.pose.dials, kept);
    into.iter_mut().zip(got).for_each(|(sum, x)| *sum += x * weight);
}

impl Plan {
    /// 혀가 입에서 곧게 나가도록, 혀를 뻗는 동안에는 머리와 턱을 이 둘로만 돌린다.
    fn nod(&mut self, h: &mut Hands, x: f32, y: f32, z: f32) {
        h.turn("Head", x, y, z);
        self.head *= Quat::from_euler(EulerRot::XYZ, x.to_radians(), y.to_radians(), z.to_radians());
    }

    fn gape(&mut self, h: &mut Hands, x: f32) {
        h.turn("Jaw", x, 0.0, 0.0);
        self.jaw *= Quat::from_rotation_x(x.to_radians());
    }

    fn play(&mut self, h: &mut Hands, act: &Act, t: f32, weight: f32) {
        read(h, act.body, t, weight, &mut self.body);
        for side in 0..2 {
            read(h, act.legs, t, weight, &mut self.legs[side]);
            read(h, act.arms, t, weight, &mut self.arms[side]);
        }
        h.play(act.rest, t, weight);
    }

    /// 몸의 자리를 뼈에 옮기고, 손발이 닿도록 팔다리를 굽힌다.
    fn settle(&self, h: &mut Hands) {
        let [pitch, yaw, roll, up, back, tall] = self.body;
        let tall = 1.0 + tall;
        let lean = |part: f32| Quat::from_euler(EulerRot::YXZ, (yaw * part).to_radians(), (pitch * part).to_radians(), (roll * part).to_radians());
        let size = Vec3::new(1.0 / tall.sqrt(), tall, 1.0 / tall.sqrt());
        let shift = Vec3::new(self.aside, up, back);
        turn(h, "Hips", lean(0.5));
        h.shift("Hips", shift.x, shift.y, shift.z);
        h.size("Hips", size.x, size.y, size.z);
        turn(h, "Spine", lean(0.2));
        turn(h, "Chest", lean(0.3));
        let hips = Mat4::from_scale_rotation_translation(size, lean(0.5), HIPS + shift);
        let spine = hips * Mat4::from_rotation_translation(lean(0.2), SPINE - HIPS);
        // 웅크려도 배의 시계가 바닥에 묻히지 않게 배를 들고 앞을 보게 한다.
        let lift = (FLOOR - self.high + 0.45 - spine.transform_point3(DIAL - SPINE).y).max(0.0);
        h.shift("Belly", 0.0, lift / tall, 0.0);
        h.turn("Belly", (lift * 60.0).min(18.0), 0.0, 0.0);
        let chest = spine * Mat4::from_rotation_translation(lean(0.3), CHEST - SPINE);
        if self.tongue.1 > 0.0 {
            self.lick(h, chest);
        }
        for (n, (side, end)) in [(1.0, "R"), (-1.0, "L")].into_iter().enumerate() {
            let m = Vec3::new(side, 1.0, 1.0);
            // 발목은 바닥에서 이만큼 위다. 몸이 눌리면 발도 함께 눌린다.
            // 발끝을 내리면 그만큼 발목을 들어, 발가락이 바닥에 묻히지 않게 한다.
            let spot = |at: Vec3, sole: f32, foot: f32, to: &[f32; 6]| {
                let dip = foot * (-to[TOE]).clamp(0.0, 90.0).to_radians().sin();
                (at + Vec3::new(to[OUT], FLOOR + sole * tall + to[UP].max(dip - self.high), to[BACK])) * m
            };
            let leg = spot(Vec3::new(1.36, 0.0, 0.66), 0.285, 0.84, &self.legs[n]);
            let arm = spot(Vec3::new(1.0, 0.0, -0.95), 0.225, 0.61, &self.arms[n]);
            limb(h, ["Thigh", "Shin", "Foot"], end, hips, lean(0.5), LEG.map(|p| (p - HIPS) * m), leg, Vec3::new(0.55, 0.85, -0.7) * m, self.legs[n][TOE]);
            limb(h, ["Arm", "Fore", "Hand"], end, chest, lean(0.5) * lean(0.2) * lean(0.3), ARM.map(|p| (p - CHEST) * m), arm, Vec3::new(0.7, 0.25, 0.6) * m, self.arms[n][TOE]);
        }
    }

    /// 규칙이 훑는 빛줄기 위로 혀를 뻗는다. 빛줄기는 몸 가운데에서 바닥 위 0.5m로 나가고, 혀는 그것을 감쌀 만큼 굵다. 혀의 살은 관절보다 낮아 관절은 조금 위에 둔다.
    fn lick(&self, h: &mut Hands, chest: Mat4) {
        let (angle, out) = self.tongue;
        let jaw = chest * Mat4::from_rotation_translation(self.head, HEAD - CHEST) * Mat4::from_rotation_translation(self.jaw, JAW - HEAD);
        let ray = |far: f32| Quat::from_rotation_y(angle) * Vec3::NEG_Z * far + Vec3::Y * (FLOOR - self.high + 0.7);
        let mut from = jaw * Mat4::from_translation(TONGUE - JAW);
        // 끝마디는 둥글어서, 굵은 데가 규칙의 끝(LASH)에 놓이고 혀끝은 0.4m쯤 더 나가야 네모난 빛줄기를 덮는다.
        for (bone, next, far, wide, thick) in [("Tongue1", "Tongue2", 2.2, 0.5, 1.5), ("Tongue2", "Tongue3", LASH - 0.75, 0.5, 1.35)] {
            let way = (Vec3::NEG_Z * LINK).lerp(from.inverse().transform_point3(ray(far)), out);
            let aim = Quat::from_rotation_arc(Vec3::NEG_Z, way.normalize_or(Vec3::NEG_Z));
            let size = Vec3::new(1.0 + wide * out, 1.0 + thick * out, 1.0);
            turn(h, bone, aim);
            h.size(bone, size.x, size.y, size.z);
            h.shift(next, 0.0, 0.0, LINK - way.length());
            from *= Mat4::from_scale_rotation_translation(size, aim, Vec3::ZERO) * Mat4::from_translation(Vec3::NEG_Z * way.length());
        }
        h.size("Tongue3", 1.0 + 0.4 * out, 1.0 + 0.9 * out, 1.0 + 6.5 * out);
    }
}

fn turn(h: &mut Hands, bone: &str, by: Quat) {
    let (x, y, z) = by.to_euler(EulerRot::XYZ);
    h.turn(bone, x.to_degrees(), y.to_degrees(), z.to_degrees());
}

/// 끝 관절이 무대의 `target`에 닿게 두 마디를 굽힌다. `rest`는 부모에서 잰 기본 자리, `pole`은 가운데 관절이 튀어나오는 쪽이다.
#[allow(clippy::too_many_arguments)]
fn limb(h: &mut Hands, names: [&str; 3], end: &str, parent: Mat4, faced: Quat, rest: [Vec3; 3], target: Vec3, pole: Vec3, toe: f32) {
    let [a, b, c] = rest;
    let (upper, lower) = ((b - a).length(), (c - b).length());
    let way = parent.inverse().transform_point3(target) - a;
    let far = way.length().clamp((upper - lower).abs() + 0.2, (upper + lower) * 0.985);
    let way = way.normalize_or(Vec3::NEG_Y);
    let out = (faced.inverse() * pole).reject_from(way).normalize_or(Vec3::Y);
    let near = (upper * upper - lower * lower + far * far) / (2.0 * far);
    let knee = way * near + out * (upper * upper - near * near).max(0.0).sqrt();
    // 뼈의 방향과 굽는 면을 함께 맞춰, 살이 꼬이지 않게 한다.
    let frame = |along: Vec3, across: Vec3| Quat::from_mat3(&Mat3::from_cols(along.normalize(), across, along.normalize().cross(across)));
    let (was, now) = ((c - a).cross(b - a).normalize(), way.cross(out).normalize());
    let first = frame(knee, now) * frame(b - a, was).inverse();
    let second = frame(way * far - knee, now) * frame(c - b, was).inverse();
    turn(h, &format!("{}{end}", names[0]), first);
    turn(h, &format!("{}{end}", names[1]), first.inverse() * second);
    turn(h, &format!("{}{end}", names[2]), (faced * second).inverse() * Quat::from_rotation_x(toe.to_radians()));
}

fn ramp(from: f32, to: f32, t: f32) -> f32 {
    let x = ((t - from) / (to - from)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// 화난 단계인지.
fn angry(b: &Boss) -> bool {
    b.form() == 2
}

/// 세기로 고른다.
fn tier<T: Copy>(table: [T; 3], level: u32) -> T {
    table[(level.clamp(1, 3) - 1) as usize]
}

/// 한 번 들이받는 동안의 (지난 틱, 달리기 시작하는 틱, 멈추는 틱).
fn dash(level: u32, ticks: u32) -> (f32, f32, f32) {
    let start = LINE_UP + tier(LOCK, level);
    let stop = start + tier(RUSH, level);
    (ticks as f32 % (stop + SKID), start, stop)
}

/// 혀의 (방향, 뻗은 정도, 힘을 모은 정도). 규칙의 빛줄기가 다치게 하는 동안에는 다 뻗어 같은 쪽을 가리킨다.
fn lash(level: u32, ticks: u32) -> (f32, f32, f32) {
    let speed = tier(LASH_TURN, level);
    let one = LASH_WAIT + (LASH_ARC * 2.0 / speed / DT) as u32;
    let Some(since) = ticks.checked_sub(LICK) else {
        let ready = ramp(2.0, LICK as f32 - 2.0, ticks as f32);
        return (-LASH_ARC * ready, 0.0, ready);
    };
    let n = (since / one).min(level);
    let (s, more) = ((since - n * one) as f32, n < level);
    let way = if n.is_multiple_of(2) { 1.0 } else { -1.0 };
    let live = LASH_WAIT as f32 - 1.0;
    let swept = if more { speed * DT * (s + 1.0 - live).max(0.0) } else { 0.0 };
    // 앞의 혀를 감아 들인 뒤에 다음 것을 뻗는다.
    // 빠듯한 틱에 감으므로, 훑던 빠르기가 남은 처음과 몸도 함께 물러나는 끝을 조금 늦춘다.
    let gone = ((s + 1.0) / REEL).min(1.0);
    let gone = gone + (ramp(0.0, 1.0, gone) - gone) * 0.15;
    let back = if n > 0 { (1.0 - gone) * (1.0 - 0.1 * gone) } else { 0.0 };
    let out = if more { (s - live + 18.0) / 18.0 } else { 0.0 };
    let drawn = if n > 0 { ramp(10.0, 21.0, s) } else { 1.0 };
    let wind = if more { drawn * (1.0 - ramp(live - 14.0, live, s)) } else { 0.0 };
    (way * (swept - LASH_ARC), back.max(out).clamp(0.0, 1.0), wind)
}

/// 규칙은 훑기가 끝나는 틱에 몸을 사람 쪽으로 돌린다. 긴 혀가 딸려 가 한 번 더 훑지 않게, 감는 동안 되돌릴 각도다.
fn hold(level: u32, ticks: u32, swung: f32) -> f32 {
    let one = LASH_WAIT + (LASH_ARC * 2.0 / tier(LASH_TURN, level) / DT) as u32;
    let Some(since) = ticks.checked_sub(LICK + one) else { return 0.0 };
    let s = if since / one < level { since % one } else { since - (level - 1) * one } as f32 + 1.0;
    -swung * ramp(0.0, 0.45, 1.0 - s / REEL)
}

/// 톱니 `count`개를 부르는 동안 `POUND`에서 읽을 때와, 좌우를 바꾸는지.
fn pound(count: f32, t: f32) -> (f32, bool) {
    let last = count - 1.0;
    let beat = ((t - FIRST_GEAR) / CALL).ceil();
    if beat < 1.0 {
        (t, false)
    } else if beat >= last {
        (t - (last - 2.0) * CALL, false)
    } else {
        (t - (beat - 1.0) * CALL, beat % 2.0 == 0.0)
    }
}

/// 어지러운 중인지. 태엽이 풀렸거나 비틀거린다.
fn dizzy(b: &Boss) -> bool {
    b.act == act::DIZZY || b.dazed > 0
}

pub fn pose(b: &Boss, m: &Moves, h: &mut Hands) {
    let mut p = Plan { high: (b.pos.y + FLOOR).max(0.0), ..Default::default() };
    // 모형은 입을 조금 벌리고 있다.
    p.gape(h, CLOSED);
    direct(b, m, h, &mut p);
    p.settle(h);
}

fn direct(b: &Boss, m: &Moves, h: &mut Hands, p: &mut Plan) {
    let t = b.ticks as f32;
    let c = m.clock;
    // 엔진은 사슬이 바뀔 때 자세를 섞지 않는다. 남는 회전 하나를 빌려, 묶인 정도(0~1)가 몇 틱에 걸쳐 따라가게 한다.
    let held = m.spin[1];
    h.rates[1] = (f32::from(b.chain.is_some()) - held) * 10.0;
    // 숨. 울음주머니는 이따금 크게 부푼다.
    let breath = (c * 3.0).sin();
    p.body[TALL] += breath * 0.018;
    let croak = |size: f32| {
        let x = (c * 2.3).sin().max(0.0).powi(2) * size;
        Vec3::new(1.0 + x * 0.7, 1.0 + x, 1.0 + x * 0.8)
    };

    if m.guest {
        // 몸을 세우고 한 앞발을 흔들어 반긴다.
        p.play(h, &REAR, 0.0, 0.45);
        let wave = (c * 7.0).sin();
        p.arms[0] = [0.85 + wave * 0.22, 60.0, 0.0, 1.35, 0.3, 0.0];
        p.arms[1] = [0.05, 0.0, 0.0, 0.0, 0.0, 0.0];
        p.body[ROLL] += (c * 2.0).sin() * 3.0;
        h.turn("Head", 2.0, 0.0, (c * 2.0 - 0.7).sin() * 7.0);
        h.turn("Jaw", -8.0 - breath * 4.0, 0.0, 0.0);
        let puff = croak(0.4);
        h.size("Throat", puff.x, puff.y, puff.z);
        h.pose.dials[BROW] = -0.5;
        h.rates[0] = 4.0;
        return;
    }
    if b.hp <= 0.0 {
        // 져서 두 앞발을 모으고 꾸벅꾸벅 사과한다.
        p.play(h, &LIMP, 0.0, 0.6);
        let bow = (c * 2.2).sin();
        p.body[PITCH] += -5.0 + bow * 4.0;
        p.arms = [[-0.62, 25.0, 0.0, 0.2 + bow * 0.03, -0.12, 0.0]; 2];
        h.turn("Head", bow * 7.0, 0.0, (c * 1.1).sin() * 5.0);
        h.pose.dials[SHUT] = 0.3;
        h.pose.dials[HIGH] = -0.4;
        h.rates[0] = 0.5;
        return;
    }
    if dizzy(b) {
        // 태엽이 다 풀려 몸은 비틀거리고 고개는 빙빙 돈다. 혀도 빼문다.
        p.play(h, &LIMP, 0.0, 1.0);
        let roll = c * 4.0;
        p.body[ROLL] += roll.sin() * 9.0;
        p.body[PITCH] += (roll * 0.5).cos() * 4.0;
        p.body[YAW] += (roll * 0.5).sin() * 8.0;
        if b.dazed > 0 {
            // 벽에 박거나 갑옷이 깨진 순간에는 납작해지며 뒤로 튕긴다.
            let shock = (-m.since * 5.0).exp();
            p.body[PITCH] += shock * 34.0;
            p.body[BACK] += shock * 0.5;
            p.body[TALL] -= shock * 0.25;
        }
        p.aside += roll.sin() * -0.14;
        // 기우는 쪽 앞발을 뒤늦게 옮겨 짚는다.
        for (n, side) in [1.0f32, -1.0].into_iter().enumerate() {
            let step = (roll - 0.9).sin() * -side;
            p.arms[n][UP] += step.max(0.0) * 0.28;
            p.arms[n][OUT] += step * 0.12;
            p.arms[n][TOE] += step.max(0.0) * -25.0;
        }
        h.turn("Head", (roll + 0.8).cos() * 9.0, 0.0, (roll - 0.8).sin() * 13.0);
        h.turn("Jaw", -15.0 + roll.cos() * 3.0, 0.0, 0.0);
        h.shift("Belly", 0.0, -0.1, 0.34);
        h.turn("Tongue1", 5.0, 0.0, 0.0);
        h.shift("Tongue2", 0.0, 0.0, -0.17);
        h.shift("Tongue3", 0.0, -0.05, -0.2);
        h.turn("Tongue3", -34.0, 0.0, roll.sin() * 14.0);
        return;
    }
    if m.talk {
        // 배를 내밀고 한 앞발을 까딱이며 으스댄다.
        p.play(h, &REAR, 0.0, 0.55);
        let word = (c * 9.0).sin() * (c * 2.3).sin();
        p.arms[0] = [0.45, 45.0 + word * 14.0, 0.0, 0.85 + word * 0.12, -0.25, 0.0];
        p.arms[1] = [0.42, 0.0, 0.0, 0.42, 0.55, 0.0];
        p.body[YAW] += 7.0;
        h.turn("Head", 3.0 + word * 4.0, -9.0, (c * 1.7).sin() * 6.0);
        h.turn("Jaw", -9.0 - word * 8.0, 0.0, 0.0);
        h.size("Throat", 1.12 + word * 0.08, 1.2 + word * 0.14, 1.12);
        h.pose.dials[BROW] = 0.5;
        h.pose.dials[SHUT] = 0.15;
        h.rates[0] = 5.0;
        return;
    }

    let (ahead, side) = ((-m.go.z / 9.0).clamp(-1.0, 1.0), (m.go.x / 7.0).clamp(-1.0, 1.0));
    p.body[PITCH] -= ahead * 8.0;
    p.body[ROLL] -= side * 10.0;
    // 제자리에서 돌 때는 앞발을 번갈아 옮겨 짚는다.
    // 옆걸음으로 줄을 맞출 때도 그렇다.
    let shuffle = (m.turn.abs() / 2.0 + if b.act == act::CHARGE { m.go.x.abs() / 3.0 } else { 0.0 }).min(1.0);
    for (n, late) in [0.0, std::f32::consts::PI].into_iter().enumerate() {
        p.arms[n][UP] += (c * 15.0 + late).sin().max(0.0) * 0.22 * shuffle;
        p.legs[1 - n][UP] += (c * 15.0 + late).sin().max(0.0) * 0.1 * shuffle;
    }
    // 맞으면 움찔한다.
    p.body[PITCH] += m.flinch * 9.0;
    p.body[TALL] -= m.flinch * 0.1;
    p.nod(h, m.flinch * 8.0, 0.0, m.flinch * 6.0);
    h.pose.dials[BROW] = if angry(b) { 0.7 } else { 0.1 };
    // 등의 태엽은 남은 만큼만 빠르게 돈다.
    h.rates[0] = 2.0 + 7.0 * wound(b);

    // 쉴 때는 시계추처럼 고개를 째깍째깍 까딱이고, 울음주머니를 부풀리며 눈을 굴린다. 겹친 것이 끝나기를 기다리며 뱉는 사이에도 쉰다.
    let rest = match b.act {
        act::SIT => 1.0,
        act::SPIT => ramp(80.0, 95.0, t),
        _ => 0.0,
    };
    if rest > 0.0 {
        let tick = ((c * 4.4).sin() * 3.0).tanh() * rest;
        h.turn("Head", breath * 1.5 * rest, 0.0, tick * 5.0);
        p.body[ROLL] += tick * -1.5;
        let puff = croak(0.55 * rest);
        h.size("Throat", puff.x, puff.y, puff.z);
    }

    match b.act {
        act::SIT => {
            h.pose.dials[SIDE] = (c * 1.7).sin() * 0.8;
            h.pose.dials[HIGH] = (c * 1.7).cos() * 0.45;
        }
        act::HOP => {
            // 내려앉을 때마다 한 번으로 치고, 세기만큼 뛴다.
            let land = act::LAND as f32;
            let bounce = (act::STOMP - act::LAND) as f32;
            let turns = ((t - land) / bounce).floor().clamp(0.0, b.level as f32 - 1.0);
            let (t, again) = (t - turns * bounce, act::AGAIN as f32);
            if t > land && turns + 1.0 < b.level as f32 {
                // 납작해진 채 다시 웅크렸다가 한 번 더 뛴다. 두 번째부터는 짧게 뛰어서 토막을 조금 빨리 넘긴다.
                let more = ramp(again - 14.0, again - 2.0, t);
                let rate = (act::LAND - act::LEAP) as f32 / (act::STOMP - act::AGAIN) as f32;
                p.play(h, &HOP, t, 1.0 - more);
                p.play(h, &HOP, act::LEAP as f32 + (t - again) * if t < again { 1.0 } else { rate }, more);
            } else {
                p.play(h, &HOP, t, 1.0);
            }
        }
        act::SPIT => {
            p.play(h, &SPIT, t, 1.0);
            let since = t - act::GULP as f32;
            if since >= 0.0 {
                // 8틱마다 넷을 뱉는다. 뱉을 때마다 고개가 뒤로 튄다.
                let shot = (since / 8.0).floor().min(3.0);
                let kick = (-(since - shot * 8.0) / 2.6).exp();
                p.body[PITCH] += kick * 9.0;
                p.body[BACK] += kick * 0.16;
                h.turn("Head", kick * 8.0, 0.0, 0.0);
                h.turn("Jaw", 10.0 * (1.0 - kick) * (1.0 - ramp(26.0, 34.0, since)), 0.0, 0.0);
                h.pose.dials[LOAD] = if shot < 3.0 { (since - shot * 8.0) / 4.0 } else { 0.0 };
            }
            if rest > 0.0 {
                h.pose.dials[SIDE] = (c * 1.7).sin() * 0.8 * rest;
                h.pose.dials[HIGH] = (c * 1.7).cos() * 0.45 * rest;
            }
            h.rates[0] += 5.0;
        }
        act::BOMBS => {
            // 25틱마다 앞발을 번갈아 치켜들어 하늘에서 폭탄을 부른다. 마지막에 쇳조각 하나가 더 온다.
            let last = CALL * (3 + b.level) as f32 + 12.0;
            let on = ramp(0.0, 18.0, t) * (1.0 - ramp(last, last + 28.0, t));
            p.play(h, &REAR, 0.0, on);
            let beat = t % CALL;
            let call = if t < 11.0 || t > last { 0.0 } else { ramp(13.0, 25.0, beat).powi(2).max(1.0 - ramp(3.0, 14.0, beat)) };
            let call = if t < 13.0 { 0.0 } else { call };
            // 다음에 부르는 앞발. 내린 사이에 바뀐다.
            let left = ((t + 11.0) / CALL) as u32 % 2;
            for n in 0..2 {
                let mine = if n == left as usize { call } else { -0.35 * call };
                p.arms[n][UP] += mine * 1.0 * on;
                p.arms[n][OUT] -= mine * 0.2 * on;
                p.arms[n][TOE] += mine * 30.0 * on;
            }
            let lean = if left == 0 { 1.0 } else { -1.0 };
            p.body[ROLL] += lean * call * 9.0 * on;
            p.body[TALL] += call * 0.08 * on;
            h.turn("Head", 10.0 * on, 0.0, lean * call * -5.0);
            h.turn("Jaw", -24.0 * call * on, 0.0, 0.0);
            let puff = 1.0 + (1.0 - call) * 0.45 * on;
            h.size("Throat", puff, puff * 1.05, puff);
            h.pose.dials[HIGH] = 0.9 * on;
            h.pose.dials[BROW] += (0.7 - h.pose.dials[BROW]) * on;
        }
        act::GEARS => {
            let (at, mirror) = pound((1 + b.level * 2) as f32, t);
            let (yaw, roll) = (p.body[YAW], p.body[ROLL]);
            p.play(h, &POUND, at, 1.0);
            read(h, POUND_R, at, 1.0, &mut p.arms[mirror as usize]);
            read(h, POUND_L, at, 1.0, &mut p.arms[!mirror as usize]);
            if mirror {
                (p.body[YAW], p.body[ROLL]) = (2.0 * yaw - p.body[YAW], 2.0 * roll - p.body[ROLL]);
            }
            h.rates[0] += 6.0;
        }
        act::CLAD => {
            p.play(h, &CLAD, t, 1.0);
            if t < 30.0 {
                p.body[YAW] += (c * 50.0).sin() * 1.8 * (t / 30.0);
            }
            h.rates[0] = 16.0;
        }
        act::CHARGE => {
            let (t, start, stop) = dash(b.level, b.ticks);
            // 줄을 맞추는 동안 고개를 낮추고, 멈춰 서서 알리는 동안 몸을 뒤로 당긴다.
            let clip = if t < LINE_UP {
                t / LINE_UP * 20.0
            } else if t < start {
                20.0 + (t - LINE_UP) / (start - LINE_UP) * (RUN.0 - 20.0)
            } else if t < stop {
                RUN.0 + (t - start) / (stop - start) * (RUN.1 - RUN.0)
            } else {
                RUN.1 + t - stop
            };
            p.play(h, &DASH, clip, 1.0);
            let ready = ramp(LINE_UP, LINE_UP + 10.0, t) * (1.0 - ramp(start - 6.0, start, t));
            let run = ramp(start, start + 5.0, t) * (1.0 - ramp(stop - 4.0, stop + 3.0, t));
            // 12틱마다 앞발을 번갈아 구르다가, 뒷발로 차며 껑충껑충 내달린다.
            let stamp = t * TAU / 24.0;
            for n in 0..2 {
                let lift = (stamp + n as f32 * TAU / 2.0).sin().max(0.0);
                p.arms[n][UP] += lift * 0.8 * ready;
                p.arms[n][BACK] += lift * 0.3 * ready;
                p.arms[n][TOE] -= lift * 40.0 * ready;
                let gait = t * TAU / 14.0 + n as f32 * 0.5;
                p.legs[n][BACK] += (0.35 + gait.sin() * 0.6) * run;
                p.legs[n][UP] += (0.12 + gait.cos().max(0.0) * 0.35) * run;
                p.legs[n][TOE] -= (30.0 + gait.sin() * 35.0) * run;
                p.arms[n][BACK] += (-0.1 - (gait - 0.9).sin() * 0.55) * run;
                p.arms[n][UP] += (0.1 + (gait - 0.9).cos().max(0.0) * 0.4) * run;
                p.arms[n][TOE] -= (gait - 0.9).sin() * 35.0 * run;
            }
            p.body[ROLL] += stamp.sin() * 5.0 * ready;
            p.body[UP] += (t * TAU / 14.0).cos() * 0.15 * run;
            p.body[PITCH] += (t * TAU / 14.0 + 0.8).sin() * 5.0 * run;
            h.size("Cheek*", 1.0 + 0.25 * ready, 1.0 + 0.3 * ready, 1.0 + 0.2 * ready);
            h.rates[0] = 14.0;
        }
        act::TONGUE => {
            // 훑을 쪽 뒤로 몸을 비틀며 입을 벌렸다가, 턱을 낮추고 혀를 뻗어 온몸으로 쓴 다음 꿀꺽 삼킨다.
            let (angle, out, wind) = lash(b.level, b.ticks);
            let aim = angle + hold(b.level, b.ticks, m.swung);
            let angle = aim.clamp(-TWIST, TWIST);
            // 더는 비틀 수 없으면 혀를 그만큼 빨리 감아, 긴 혀가 몸에 딸려 돌지 않게 한다.
            let out = out / (1.0 + 3.0 * (aim - angle).abs());
            let (side, turned) = ((angle / LASH_ARC).clamp(-1.0, 1.0), angle.to_degrees());
            let on = out.max(wind);
            p.tongue = (angle, out);
            p.body[PITCH] += wind * 14.0 - out * 20.0;
            p.body[YAW] += turned * 0.55;
            p.body[ROLL] -= side * 6.0 * out;
            p.body[UP] += wind * 0.06 - out * 0.16;
            p.body[BACK] += wind * 0.24 - out * 0.2;
            p.body[TALL] += wind * 0.06 - out * 0.12;
            for n in 0..2 {
                p.legs[n][OUT] += 0.18 * on;
                p.arms[n][OUT] += 0.28 * on;
            }
            p.nod(h, wind * 8.0 + out * 10.0, turned * 0.45, 0.0);
            p.gape(h, -14.0 * wind * (1.0 - out) - 27.0 * out);
            h.shift("Belly", 0.0, -0.06 * out, 0.24 * out);
            let gulp = 0.4 * wind * (1.0 - out);
            h.size("Throat", 1.0 + gulp * 0.7, 1.0 + gulp, 1.0 + gulp * 0.8);
            h.pose.dials[BROW] += (0.9 - h.pose.dials[BROW]) * on;
            h.pose.dials[SIDE] = -side * 0.7;
        }
        act::PENDULUM => {
            // 시계추처럼 좌우로 몸을 던진다. 물결이 떠나는 틱에 그쪽 앞발로 바닥을 치고, 잠깐 버텼다가 넘어간다.
            let (count, gap) = tier(SWINGS, b.level);
            let last = TICK + (count - 1.0) * gap;
            let on = ramp(0.0, 24.0, t) * (1.0 - ramp(last + 14.0, last + 50.0, t));
            let beat = if t < TICK { t / TICK } else { (1.0 + (t - TICK) / gap).min(count + 0.25) };
            // 첫 물결은 서쪽에서 온다. 몸이 어디를 보든 서쪽에 가까운 앞발부터 친다.
            let west = if b.facing.z <= 0.0 { -1.0f32 } else { 1.0 };
            let to = if beat as u32 % 2 == 0 { west } else { -west };
            let go = ((beat.fract() - 0.25) / 0.75).max(0.0);
            let swing = to * (2.0 * go * go * (1.6 - 0.6 * go) - 1.0);
            let speed = to * (go * TAU / 2.0).sin();
            let thud = if t < TICK { 0.0 } else { (-(t - TICK).min(last - TICK + gap / 2.0) % gap / 5.0).exp() };
            p.aside += swing * 0.42 * on;
            p.body[ROLL] -= swing * 19.0 * on;
            p.body[YAW] -= swing * 8.0 * on;
            p.body[UP] += (speed.abs() * 0.12 - 0.04 - thud * 0.06) * on;
            p.body[TALL] += (speed.abs() * 0.14 - 0.04 - thud * 0.18) * on;
            for (n, side) in [1.0f32, -1.0].into_iter().enumerate() {
                // 떠나는 쪽 앞발은 들어 올려, 돌아와 칠 때까지 들고 있는다.
                let away = if side == to { 1.0 - ((go - 0.68) / 0.32).max(0.0).powi(2) } else { ramp(0.25, 0.95, go) };
                p.arms[n][UP] += away * 1.35 * on;
                p.arms[n][OUT] += (0.3 + away * 0.45) * on;
                p.arms[n][TOE] += away * 65.0 * on;
                p.legs[n][OUT] += 0.25 * on;
                p.legs[n][UP] += (-swing * side).max(0.0) * 0.18 * on;
            }
            h.turn("Head", thud * -8.0 * on, 0.0, (swing * 12.0 + speed * 6.0) * on);
            h.turn("Jaw", -16.0 * thud.sqrt() * on, 0.0, 0.0);
            h.pose.dials[SIDE] = swing * on;
            h.pose.dials[BROW] += 0.4 * on;
            h.rates[0] += 5.0;
        }
        act::CHIME => {
            let life = tier(HANDS, b.level);
            let off = 1.0 - ramp(life - 30.0, life, t);
            p.play(h, &OPEN, t, off);
            if t >= CHIME {
                // 바늘이 도는 동안 종을 친다. 칠 때마다 배가 튕기고 온몸이 떨린다.
                let since = (t - CHIME) % TOLL;
                let toll = (-since / 9.0).exp() * off;
                let bump = 1.0 + toll * (since * 0.7).cos() * 0.12;
                h.size("Belly", bump, bump, bump);
                p.body[TALL] -= toll * 0.09;
                h.turn("Jaw", -30.0 * toll.sqrt(), 0.0, 0.0);
                h.turn("Head", 8.0 * toll, 0.0, 0.0);
                h.pose.dials[RING] = toll;
                // 종과 종 사이에는 두 앞발을 시곗바늘처럼 엇갈려 젓는다.
                let sway = ((t - CHIME) * TAU / (TOLL * 2.0)).sin() * off;
                p.body[ROLL] += (since * 0.7).sin() * toll * 5.0 - sway * 7.0;
                for (n, side) in [1.0, -1.0].into_iter().enumerate() {
                    p.arms[n][UP] += sway * side * 0.45;
                    p.arms[n][OUT] += sway * side * 0.12;
                }
            } else {
                h.pose.dials[RING] = 0.35 * ramp(10.0, CHIME, t);
            }
            h.rates[0] = 12.0;
        }
        _ => {
            // 아직 모르는 공격. 몸을 세우고 두 앞발을 휘저으며 으름장을 놓는다.
            let on = ramp(0.0, 20.0, t);
            p.play(h, &REAR, 0.0, on * 0.8);
            for n in 0..2 {
                p.arms[n][UP] += (c * 8.0 + n as f32 * 1.6).sin() * 0.25 * on;
            }
            p.body[ROLL] += (c * 4.0).sin() * 5.0 * on;
            h.turn("Head", 0.0, 0.0, (c * 4.0 - 0.8).sin() * -7.0 * on);
            h.turn("Jaw", (-12.0 - (c * 8.0).sin() * 6.0) * on, 0.0, 0.0);
            h.pose.dials[BROW] = 0.9;
        }
    }
    if held > 0.01 {
        // 사슬에 묶여 버둥거린다.
        // 쇠고리 위로 턱을 빼려고 몸을 세운다. 뱉을 때는 몸을 낮추므로 더 세우고 입을 덜 벌린다.
        let spit = if b.act == act::SPIT { ramp(28.0, 36.0, t) * (1.0 - ramp(62.0, 80.0, t)) } else { 0.0 };
        p.body[PITCH] += (10.0 + 2.0 * spit) * held;
        p.body[UP] += (0.1 + 0.2 * spit) * held;
        p.body[YAW] += (c * 13.0).sin() * 7.0 * held;
        p.body[ROLL] += (c * 9.0).sin() * 5.0 * held;
        for n in 0..2 {
            let tug = (c * 13.0 + n as f32 * TAU / 2.0).sin().max(0.0);
            p.arms[n][UP] += tug * 0.45 * held;
            p.arms[n][OUT] += (0.2 + tug * 0.2) * held;
            p.legs[n][OUT] += 0.12 * held;
        }
        p.nod(h, 9.0 * held, (c * 13.0 - 0.9).sin() * -9.0 * held, 0.0);
        p.gape(h, (-7.0 - (c * 13.0).cos() * 4.0 + 8.0 * spit) * held);
        h.pose.dials[SHUT] = h.pose.dials[SHUT].max(0.35 * held);
        h.rates[0] += (1.5 - h.rates[0]) * held;
    }
}

pub fn draw(s: &mut Stage, b: &Boss, look: &Look, time: f32) {
    let lit = b.flash > 21;
    let dizzy = dizzy(b);
    let solid = if lit { GLOW } else { PLAIN };
    let c = |color: u32| if lit { 0xffffff } else { color };
    let tint = if angry(b) { Vec3::new(2.4, 0.85, 0.45) } else { Vec3::ONE };
    look.body(s, &[Toad], lit, tint);

    let anger = look.dials[BROW];
    // 이따금 0.2초 동안 감았다 뜬다.
    let blink = ramp(0.1, 0.0, (time % 3.4 - 0.1).abs());
    let shut = if dizzy { 0.0 } else { look.dials[SHUT].clamp(0.0, 1.0).max(blink) };
    // 눈꺼풀은 눈보다 조금 큰 공이다. 뜨면 눈두덩 속에 숨고, 위에서 앞으로 돌아 내려온다.
    let lid = Quat::from_rotation_x(-shut * TAU / 2.0) * Vec3::Z * (0.3 - 0.16 * shut);
    for (bone, side) in [("EyeR", 1.0f32), ("EyeL", -1.0)] {
        let eye = Vec3::new(side * 0.72, 1.12, -0.62);
        look.on(s, bone, |rig| {
            rig.material = solid;
            rig.part(Ball, eye.into(), [0.88, 0.88, 0.82], c(WHITE));
            if dizzy {
                // 어지러우면 눈에 소용돌이가 돈다.
                for (i, wide) in [0.62, 0.3].into_iter().enumerate() {
                    let spin = Quat::from_rotation_z(time * 6.0 * side);
                    let at = eye - Vec3::Z * 0.4 + spin * Vec3::X * 0.06 * i as f32;
                    rig.turned(Ring, at, spin * Quat::from_rotation_x(FRAC_PI_2), Vec3::new(wide, 0.6, wide), hex(DARK));
                }
            } else {
                if shut < 0.85 {
                    let to = Vec3::new(look.dials[SIDE] * 0.32 - side * 0.14, look.dials[HIGH] * 0.3, -1.0).normalize();
                    let face = Quat::from_rotation_arc(Vec3::NEG_Z, to);
                    rig.turned(Ball, eye + to * 0.335, face, Vec3::new(0.46, 0.52, 0.2), hex(c(0xe8a32c)));
                    rig.turned(Ball, eye + to * 0.375, face, Vec3::new(0.27, 0.44, 0.15), hex(DARK));
                    rig.part(Ball, (eye + to * 0.43 + Vec3::new(-0.05, 0.13, 0.0)).into(), [0.12, 0.12, 0.06], WHITE);
                    rig.part(Ball, (eye + to * 0.43 + Vec3::new(0.06, -0.12, 0.0)).into(), [0.06, 0.06, 0.04], WHITE);
                }
                rig.turned(Ball, eye + lid, Quat::IDENTITY, Vec3::new(0.98, 0.98, 0.92), hex(c(0x55a57c)) * if lit { Vec3::ONE } else { tint });
            }
            let brow = Quat::from_rotation_z(side * anger * 0.5) * Quat::from_rotation_x(0.25);
            rig.turned(Box, eye + Vec3::new(0.0, 0.43 - anger.max(0.0) * 0.03 + lid.y + shut * 0.1, -0.14 - shut * 0.14), brow, Vec3::new(0.8, 0.15, 0.26), hex(c(BRASS)));
        });
    }

    // 입안에 문 불덩이.
    let load = look.dials[LOAD].clamp(0.0, 2.0);
    if load > 0.05 && b.act == act::SPIT && !dizzy {
        // 규칙은 이 자리에서 불덩이를 쏜다.
        let shot = look.model.transform_point3(Vec3::new(0.0, -0.6, -1.4));
        let at = look.spot("Head", Vec3::new(0.0, 0.02, -1.15)).lerp(shot, (load - 1.0).max(0.0));
        let mut rig = Rig::new(s.out, at, Quat::IDENTITY);
        rig.material = GLOW;
        rig.part(Rock, [0.0; 3], [load.min(1.0) * 0.62; 3], clock::THEME.cloths[1]);
    }

    // 배의 시계. 바늘은 다음에 태엽이 풀릴 때까지 남은 만큼을 가리킨다.
    let ring = look.dials[RING].clamp(0.0, 1.0);
    look.on(s, "Belly", |rig| {
        rig.material = solid;
        let dial = DIAL;
        let front = Quat::from_rotation_x(FRAC_PI_2 + 0.12);
        let wide = 1.0 + ring * 0.18;
        rig.turned(Cylinder, dial, front, Vec3::new(0.78 * wide, 0.2, 0.78 * wide), hex(c(BRASS)));
        if ring > 0.02 {
            rig.material = GLOW;
        }
        rig.turned(Cylinder, dial - Vec3::Z * 0.05, front, Vec3::new(0.62 * wide, 0.2, 0.62 * wide), hex(c(FACE)));
        rig.material = solid;
        for i in 0..4 {
            let mark = Quat::from_rotation_z(i as f32 * FRAC_PI_2);
            rig.turned(Box, dial - Vec3::Z * 0.155 + mark * Vec3::Y * 0.25 * wide, mark, Vec3::new(0.035, 0.08, 0.04), hex(c(COPPER)));
        }
        let hand = Quat::from_rotation_z(-wound(b) * TAU - ring * 0.5);
        rig.turned(Box, dial - Vec3::Z * 0.17 + hand * Vec3::Y * 0.1, hand, Vec3::new(0.065, 0.28, 0.05), hex(DARK));
        rig.part(Ball, (dial - Vec3::Z * 0.18).into(), [0.1, 0.1, 0.08], c(COPPER));
    });

    // 등의 태엽. 다 풀리면 멈춰 움찔거린다.
    let lean = Quat::from_rotation_x(0.764);
    let root = Vec3::new(0.0, 0.0, 0.95);
    look.on(s, "Key", |rig| {
        let twitch = if dizzy { (time * 9.0).sin() * 0.1 } else { 0.0 };
        rig.material = solid;
        rig.turned(WindKey, root + lean * Vec3::Y * 1.65, lean * Quat::from_rotation_y(look.spin[0] + twitch), Vec3::ONE, glare(lit));
    });

    if b.guard {
        armor(s, b, look, solid, &c);
    }
    if b.act == act::DIZZY && b.dazed == 0 {
        look.on(s, "Head", |rig| {
            rig.material = GLOW;
            for i in 0..5 {
                let a = time * 3.0 + i as f32 * TAU / 5.0;
                rig.part(Rock, [a.cos() * 1.5, 2.1 + (a * 2.0).sin() * 0.15, a.sin() * 1.5 - 0.3], [0.42; 3], 0xffd84a);
            }
        });
    }
    clock::chain(s.out, b, look.model.w_axis.truncate());
}

/// 태엽 갑옷. 등딱지, 목둘레, 투구, 어깨와 무릎이 저마다의 뼈를 따른다. 입는 동안에는 사방에서 날아와 붙는다.
fn armor(s: &mut Stage, b: &Boss, look: &Look, solid: u32, c: &dyn Fn(u32) -> u32) {
    let away = if b.act == act::CLAD { 1.0 - ((b.ticks as f32 - 29.0) / 8.0).clamp(0.0, 1.0) } else { 0.0 };
    let out = |dir: Vec3| dir * away * away * 1.6;
    let lean = Quat::from_rotation_x(0.764);
    look.on(s, "Chest", |rig| {
        rig.material = solid;
        let shell = Vec3::new(0.0, -0.2, 0.72) + out(Vec3::new(0.0, 0.6, 1.0));
        rig.turned(Ball, shell, lean, Vec3::new(2.3, 1.75, 2.1), hex(c(COPPER)));
        rig.turned(Ring, shell + lean * Vec3::Y * 0.42, lean, Vec3::new(2.0, 4.0, 1.85), hex(c(BRASS)));
        rig.turned(Gear, shell + lean * Vec3::Y * 0.9, lean * Quat::from_rotation_x(FRAC_PI_2), Vec3::new(0.62, 0.62, 0.5), hex(c(BRASS)));
        rig.turned(Ring, Vec3::new(0.0, -0.3, 0.0) + out(Vec3::Y), Quat::from_rotation_x(-0.1), Vec3::new(2.75, 2.8, 2.5), hex(c(BRASS)));
    });
    look.on(s, "Head", |rig| {
        rig.material = solid;
        let helm = Vec3::new(0.0, 1.05, -0.25) + out(Vec3::Y);
        rig.turned(Ball, helm, Quat::IDENTITY, Vec3::new(1.5, 0.8, 1.7), hex(c(COPPER)));
        rig.turned(Box, helm + Vec3::new(0.0, 0.08, -0.5), Quat::from_rotation_x(0.9), Vec3::new(0.2, 0.2, 0.8), hex(c(BRASS)));
        rig.turned(Gear, helm + Vec3::Y * 0.4, Quat::from_rotation_x(FRAC_PI_2), Vec3::new(0.34, 0.34, 0.4), hex(c(BRASS)));
    });
    for (end, side) in [("R", 1.0f32), ("L", -1.0)] {
        for (bone, joint, wide) in [("Arm", ARM[0].lerp(ARM[1], 0.3), 0.72), ("Shin", LEG[1], 0.7)] {
            look.on(s, &format!("{bone}{end}"), |rig| {
                rig.material = solid;
                let at = (joint + Vec3::Y * 0.06 + out(Vec3::new(1.0, 0.3, 0.0))) * Vec3::new(side, 1.0, 1.0);
                rig.part(Ball, at.into(), [wide, wide * 0.8, wide], c(COPPER));
                rig.part(Ring, at.into(), [wide * 1.02, 2.4, wide * 1.02], c(BRASS));
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::boss::HazardKind;
    use sim::castle::Place;
    use sim::level::Level;
    use sim::{Input, World};

    /// 규칙의 빛줄기가 다치게 하는 동안 혀는 다 뻗어 같은 쪽을 가리킨다.
    #[test]
    fn the_tongue_follows_the_rule() {
        for level in 1..=3 {
            let mut world = World::new(Level::of(Place::Clock));
            world.story = false;
            world.face_boss(0);
            world.join(0);
            let home = world.level.floor.as_ref().unwrap().boss.as_ref().unwrap().home;
            world.players[0].as_mut().unwrap().pos = home + Vec3::X * -4.0;
            let mut seen = 0;
            for tick in 0..600 {
                world.players[0].as_mut().unwrap().invulnerable = 60;
                if tick == 130 {
                    let b = world.level.floor.as_mut().unwrap().boss.as_mut().unwrap();
                    (b.act, b.ticks, b.level) = (act::TONGUE, 0, level);
                    b.over.clear();
                }
                world.step([Input::default(); 2]);
                let floor = world.level.floor.as_ref().unwrap();
                let b = floor.boss.as_ref().unwrap();
                for h in floor.hazards.iter().filter(|h| b.act == act::TONGUE && h.kind == HazardKind::Beam && h.ticks >= h.wait) {
                    let (angle, out, _) = lash(level, b.ticks);
                    let way = Quat::from_rotation_y(angle) * b.facing * LASH;
                    assert!(out == 1.0 && way.distance(h.way) < 0.1, "세기 {level} 틱 {}: {out} {way} {}", b.ticks, h.way);
                    seen += 1;
                }
            }
            assert!(seen > 40 * level, "{seen}");
            // 규칙이 동작을 끝낼 때에는 혀를 거의 다 감았다.
            let end = LICK + (LASH_WAIT + (LASH_ARC * 2.0 / tier(LASH_TURN, level) / DT) as u32) * level + 10;
            assert!(lash(level, end).1 < 0.1);
        }
    }

    /// 들이받는 토막의 때가 규칙의 때와 같다.
    #[test]
    fn the_dash_follows_the_rule() {
        for (level, ticks) in (1..=3).flat_map(|level| (1..450).map(move |ticks| (level, ticks))) {
            let b = Boss { level, ticks, act: act::CHARGE, ..Boss::new(Place::Clock, Vec3::ZERO, 1.5, 100.0) };
            let (ready, left) = sim::clock::charge(&b);
            let (t, start, stop) = dash(level, ticks);
            assert_eq!((ready == 0.0, ready == 1.0), (t <= LINE_UP, t >= start), "세기 {level} 틱 {ticks}");
            // 한 틱에 0.4 m쯤 달리므로 한 틱의 어긋남은 봐준다.
            assert_eq!(left > 0.48, t < stop, "세기 {level} 틱 {ticks}: {left}");
        }
    }
}
