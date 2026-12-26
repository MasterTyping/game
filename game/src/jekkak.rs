//! 불꽃 시계 째깍의 동작과 얼굴. 모형과 뼈대는 `assets/jekkak.py`가 만든다.
//!
//! 두 바늘은 눈썹처럼 표정을 짓고, 시계 테두리에는 태엽이 남은 만큼 불이 들어온다. 오른손의 우산(`Staff`)은 훑는 공격에서 촉이 긴 바늘로 늘어난다.

use glam::{EulerRot, Mat4, Quat, Vec3, Vec4};
use sim::DT;
use sim::boss::Boss;
use sim::clock::{LASH, LASH_ARC, act, wound};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::clock;
use crate::models::{Rig, glare, hex};
use crate::puppet::{Hands, Key, Look, Moves, Stage, Sway, Track, Track::*, hit, k, pop};
use crate::forms::pack;
use crate::render::{BLAZE, ENERGY, EYES, GLOW, Instance, PLAIN};
use crate::shapes::Shape::*;

const BRASS: u32 = 0xe2a93b;
const COPPER: u32 = 0xc8703f;

// 규칙(sim/src/clock.rs)이 공개하지 않은 틱. 세기로 고르는 것은 셋씩이다.
/// 들이받기: 줄을 맞추는 틱(LINE_UP), 알리는 틱(LOCK), 달리는 틱(RUN / RUSH), 숨을 고르는 틱(SKID).
const LINE_UP: f32 = 40.0;
const LOCK: [f32; 3] = [50.0, 44.0, 40.0];
const RUSH: [f32; 3] = [42.0, 37.0, 33.0];
const SKID: f32 = 22.0;
/// 긴 바늘: 첫 바늘을 알리기 시작하는 틱(LICK), 알리는 틱(LASH_WAIT), 초당 도는 각도(LASH_TURN).
const LICK: u32 = 24;
const LASH_WAIT: u32 = 36;
const LASH_TURN: [f32; 3] = [2.0, 2.4, 2.8];
/// 바늘을 거둬들이는 틱. 규칙은 마지막 바늘 뒤에 10틱만 남긴다.
const REEL: f32 = 12.0;
/// 발을 두고 몸을 이보다 더 비틀지는 않는다.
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

/// `Pose::dials`의 뜻: 감은 정도, 눈썹 바늘을 세운 정도(음수면 처진다), 눈길, 손에 모은 불덩이(1을 넘으면 쏠 자리로 나간다), 울리는 종. `TONGUE`에서는 바늘을 뻗은 정도다.
const SHUT: usize = 0;
const BROW: usize = 1;
const SIDE: usize = 2;
const HIGH: usize = 3;
const LOAD: usize = 4;
const RING: usize = 5;

const FLOOR: f32 = -1.4;
/// `jekkak.py`의 발바닥, 우산을 쥔 자리, 시계판의 가운데.
const SOLE: Vec3 = Vec3::new(0.175, -1.398, -0.1);
const GRIP: Vec3 = Vec3::new(1.335, 0.62, 0.0);
const DIAL: Vec3 = Vec3::new(0.0, 1.5, -0.2);
/// 엉덩이에서 무릎, 무릎에서 발목까지. 오른쪽 다리의 것이다.
const THIGH: Vec3 = Vec3::new(0.015, -0.677, 0.0);
const SHIN: Vec3 = Vec3::new(0.02, -0.558, 0.0);
/// 쥔 자리에서 촉이 붙는 데까지와 촉의 길이.
const POLE: f32 = 1.4;
const NIB: f32 = 0.34;
/// 불의 장면을 담은 시계 테에 견준 머리의 크기.
const HEAD: f32 = 0.68;

pub const SWAYS: &[Sway] = &[
    Sway { bone: "Tie", tip: [0.0, -0.4, 0.0], stiff: 160.0, damp: 11.0, most: 7.0 },
    Sway { bone: "CoatR", tip: [0.2, -0.5, 0.0], stiff: 85.0, damp: 7.0, most: 38.0 },
    Sway { bone: "CoatL", tip: [-0.2, -0.5, 0.0], stiff: 85.0, damp: 7.0, most: 38.0 },
    Sway { bone: "CoatB", tip: [0.0, -0.5, 0.2], stiff: 75.0, damp: 6.0, most: 46.0 },
    Sway { bone: "Fire", tip: [0.0, 1.0, 0.0], stiff: 45.0, damp: 7.0, most: 50.0 },
];

const fn to(at: f32, x: f32) -> Key {
    k(at, x, 0.0, 0.0)
}

const fn slam(at: f32, x: f32) -> Key {
    hit(at, x, 0.0, 0.0)
}

const O: [f32; 3] = [0.0; 3];

const fn still(at: f32) -> Key {
    k(at, O[0], O[1], O[2])
}

// 팔은 옆으로 뻗은 채 만들었다. z는 팔을 들고, y는 앞으로 휘두른다. `Foot*`의 옮김과 돌림은 디딘 자리에서 잰다.
// 우산은 손이 어디를 보든 무대에서 잰 각도로 선다. x가 0이면 촉이 바닥을, 90이면 앞을, 180이면 하늘을 본다.

/// 깊이 웅크렸다가 `LEAP`에 뛰고, 우산을 머리 위로 치켜들어 `LAND`에 촉으로 바닥을 내리친다.
const HOP: &[Track] = &[
    Turn("Hips", &[still(0.0), k(26.0, -16.0, 0.0, 0.0), k(38.0, 10.0, 0.0, 0.0), k(54.0, 16.0, 0.0, 0.0), hit(68.0, -30.0, 0.0, 0.0), k(74.0, -28.0, 0.0, 0.0), pop(90.0, 0.0, 0.0, 0.0)]),
    Shift("Hips", &[still(0.0), k(26.0, 0.0, -0.24, 0.08), k(32.0, 0.0, -0.26, 0.08), k(39.0, 0.0, 0.06, 0.0), k(58.0, 0.0, 0.0, 0.0), hit(68.0, 0.0, -0.26, 0.05), k(74.0, 0.0, -0.24, 0.05), pop(90.0, 0.0, 0.0, 0.0)]),
    Size("Hips", &[k(0.0, 1.0, 1.0, 1.0), k(28.0, 1.08, 0.86, 1.08), k(38.0, 0.92, 1.14, 0.92), k(54.0, 1.0, 1.0, 1.0), hit(69.0, 1.12, 0.8, 1.12), pop(86.0, 1.0, 1.0, 1.0)]),
    Turn("Chest", &[still(0.0), k(26.0, -10.0, 0.0, 0.0), k(54.0, 20.0, 0.0, 0.0), hit(68.0, -16.0, 0.0, 0.0), k(90.0, 0.0, 0.0, 0.0)]),
    Turn("Head", &[still(0.0), k(26.0, 18.0, 0.0, 0.0), k(54.0, -14.0, 0.0, 0.0), hit(68.0, 24.0, 0.0, 0.0), k(90.0, 0.0, 0.0, 0.0)]),
    Turn("Arm*", &[still(0.0), k(26.0, 0.0, -35.0, -4.0), k(42.0, 0.0, 10.0, 56.0), k(57.0, 0.0, 14.0, 62.0), hit(68.0, 0.0, 72.0, 14.0), k(74.0, 0.0, 70.0, 12.0), k(90.0, 0.0, 0.0, 0.0)]),
    Turn("Fore*", &[still(0.0), k(42.0, 0.0, 0.0, 6.0), k(57.0, 0.0, 0.0, 8.0), hit(68.0, 0.0, -10.0, 0.0), k(90.0, 0.0, 0.0, 0.0)]),
    Turn("Staff", &[still(0.0), k(26.0, 40.0, 0.0, 0.0), k(54.0, 195.0, 0.0, 0.0), hit(68.0, 64.0, 0.0, 0.0), k(76.0, 62.0, 0.0, 0.0), k(92.0, 0.0, 0.0, 0.0)]),
    Shift("Foot*", &[still(0.0), k(26.0, 0.06, 0.0, 0.0), k(32.0, 0.06, 0.0, 0.0), k(40.0, 0.0, 0.0, 0.2), k(52.0, 0.12, 0.3, -0.1), k(62.0, 0.12, 0.14, -0.1), hit(68.0, 0.14, 0.0, 0.0), k(90.0, 0.0, 0.0, 0.0)]),
    Turn("Foot*", &[still(31.0), k(38.0, -55.0, 0.0, 0.0), k(52.0, 25.0, 0.0, 0.0), hit(68.0, 0.0, 0.0, 0.0)]),
    Dial(SHUT, &[to(0.0, 0.0), to(24.0, 0.3), to(36.0, 0.0), to(64.0, 0.0), slam(68.0, 0.9), to(80.0, 0.0)]),
    Dial(BROW, &[to(0.0, 0.2), to(24.0, 1.0), to(66.0, 1.0), to(88.0, 0.2)]),
];

/// `GULP`까지 왼손에 불을 모으며 젖혔다가 손바닥을 내민다. 쏠 때마다의 반동은 `pose`가 더한다.
const SPIT: &[Track] = &[
    Turn("Hips", &[still(0.0), k(28.0, 8.0, -26.0, 0.0), hit(36.0, -14.0, 14.0, 0.0), k(62.0, -12.0, 12.0, 0.0), k(82.0, 0.0, 0.0, 0.0)]),
    Shift("Hips", &[still(0.0), k(28.0, 0.0, -0.06, 0.12), hit(36.0, 0.0, -0.12, -0.12), k(62.0, 0.0, -0.1, -0.1), k(82.0, 0.0, 0.0, 0.0)]),
    Turn("Chest", &[still(0.0), k(28.0, 6.0, -18.0, 0.0), hit(36.0, -4.0, 22.0, 0.0), k(62.0, -4.0, 20.0, 0.0), k(82.0, 0.0, 0.0, 0.0)]),
    Turn("Head", &[still(0.0), k(28.0, -6.0, 38.0, 0.0), hit(36.0, 10.0, -30.0, 0.0), k(62.0, 8.0, -28.0, 0.0), k(82.0, 0.0, 0.0, 0.0)]),
    Turn("ArmL", &[still(0.0), k(28.0, 0.0, -50.0, -30.0), hit(36.0, 0.0, -84.0, -40.0), k(62.0, 0.0, -84.0, -40.0), k(82.0, 0.0, 0.0, 0.0)]),
    Turn("ForeL", &[still(0.0), k(28.0, 0.0, -65.0, -10.0), hit(36.0, 0.0, 34.0, 0.0), k(62.0, 0.0, 34.0, 0.0), k(82.0, 0.0, 0.0, 0.0)]),
    Turn("HandL", &[still(28.0), hit(36.0, 0.0, 0.0, -70.0), k(62.0, 0.0, 0.0, -70.0), k(82.0, 0.0, 0.0, 0.0)]),
    Turn("ArmR", &[still(0.0), k(28.0, 0.0, 0.0, 26.0), hit(36.0, 0.0, -40.0, 10.0), k(62.0, 0.0, -38.0, 8.0), k(82.0, 0.0, 0.0, 0.0)]),
    Shift("FootL", &[still(0.0), k(30.0, 0.0, 0.0, 0.0), hit(36.0, 0.0, 0.0, -0.22), k(66.0, 0.0, 0.0, -0.22), k(82.0, 0.0, 0.0, 0.0)]),
    Shift("FootR", &[still(0.0), k(20.0, 0.08, 0.0, 0.16), k(66.0, 0.08, 0.0, 0.16), k(82.0, 0.0, 0.0, 0.0)]),
    Dial(SHUT, &[to(0.0, 0.0), to(26.0, 0.35), to(35.0, 0.0)]),
    Dial(BROW, &[to(0.0, 0.2), to(26.0, 1.0), to(62.0, 1.0), to(80.0, 0.1)]),
    Dial(LOAD, &[to(4.0, 0.0), to(31.0, 1.0), slam(36.0, 2.0)]),
];

/// 우산으로 바닥을 한 번 내리친다. 25틱을 한 박으로 읽고, 박의 끝(25)이 바닥을 치는 때다.
const POUND: &[Track] = &[
    Turn("Hips", &[k(0.0, -20.0, 0.0, 0.0), k(14.0, 14.0, -10.0, 0.0), hit(25.0, -20.0, 0.0, 0.0)]),
    Shift("Hips", &[k(0.0, 0.0, -0.18, 0.0), k(14.0, 0.0, 0.04, 0.05), hit(25.0, 0.0, -0.18, 0.0)]),
    Turn("Chest", &[k(0.0, -10.0, 8.0, 0.0), k(14.0, 14.0, -16.0, 0.0), hit(25.0, -10.0, 8.0, 0.0)]),
    Turn("Head", &[k(0.0, 14.0, 0.0, 0.0), k(14.0, -10.0, 10.0, 0.0), hit(25.0, 14.0, 0.0, 0.0)]),
    Turn("ArmR", &[k(0.0, 0.0, 70.0, 20.0), k(14.0, 0.0, 16.0, 64.0), hit(25.0, 0.0, 70.0, 20.0)]),
    Turn("ArmL", &[k(0.0, 0.0, 20.0, -24.0), k(14.0, 0.0, -60.0, -50.0), hit(25.0, 0.0, 20.0, -24.0)]),
    Turn("Staff", &[k(0.0, 62.0, 0.0, 0.0), k(14.0, 165.0, 0.0, 0.0), hit(25.0, 62.0, 0.0, 0.0)]),
    Shift("Foot*", &[k(0.0, 0.1, 0.0, 0.0)]),
    Dial(BROW, &[to(0.0, 1.0)]),
    Dial(SHUT, &[to(0.0, 0.6), to(8.0, 0.0), to(20.0, 0.0), slam(25.0, 0.6)]),
];

/// 몸을 말아 힘을 모았다가 30틱에 가슴을 펴며 갑옷을 두르고 뽐낸다.
const CLAD: &[Track] = &[
    Turn("Hips", &[still(0.0), k(20.0, -18.0, 0.0, 0.0), hit(30.0, 10.0, 0.0, 0.0), k(52.0, 8.0, 0.0, 0.0), k(70.0, 0.0, 0.0, 0.0)]),
    Shift("Hips", &[still(0.0), k(20.0, 0.0, -0.26, 0.0), hit(30.0, 0.0, 0.05, 0.0), k(52.0, 0.0, 0.0, 0.0), k(70.0, 0.0, 0.0, 0.0)]),
    Turn("Chest", &[still(0.0), k(20.0, -16.0, 0.0, 0.0), hit(30.0, 14.0, 0.0, 0.0), k(52.0, 10.0, 0.0, 0.0), k(70.0, 0.0, 0.0, 0.0)]),
    Turn("Head", &[still(0.0), k(20.0, -14.0, 0.0, 0.0), hit(30.0, 4.0, 0.0, 0.0), k(52.0, 2.0, 0.0, 8.0), k(70.0, 0.0, 0.0, 0.0)]),
    Turn("Arm*", &[still(0.0), k(20.0, 0.0, 66.0, -8.0), hit(31.0, 0.0, -10.0, 62.0), k(52.0, 0.0, -8.0, 58.0), k(70.0, 0.0, 0.0, 0.0)]),
    Turn("Fore*", &[still(0.0), k(20.0, 0.0, 34.0, 0.0), hit(31.0, 0.0, -20.0, 10.0), k(52.0, 0.0, -20.0, 10.0), k(70.0, 0.0, 0.0, 0.0)]),
    Turn("Staff", &[still(0.0), k(20.0, 75.0, 0.0, 0.0), hit(31.0, 0.0, 0.0, 0.0)]),
    Shift("Foot*", &[still(0.0), k(20.0, -0.04, 0.0, 0.0), hit(30.0, 0.16, 0.0, 0.0), k(52.0, 0.16, 0.0, 0.0), k(70.0, 0.0, 0.0, 0.0)]),
    Dial(SHUT, &[to(0.0, 0.0), to(16.0, 1.0), to(26.0, 1.0), to(31.0, 0.0)]),
    Dial(BROW, &[to(0.0, 0.0), to(24.0, 1.0), to(60.0, 0.8), to(70.0, 0.2)]),
];

/// 우산을 창처럼 겨누고 몸을 낮춰 힘을 모으는 자세(0)와 내달리는 자세(1), 뒤꿈치로 버티며 멎는 자세(2).
const DASH: &[Track] = &[
    Turn("Hips", &[k(0.0, -8.0, -24.0, 0.0), k(1.0, -34.0, 0.0, 0.0), k(2.0, 22.0, -10.0, 0.0)]),
    Shift("Hips", &[k(0.0, 0.0, -0.22, 0.28), k(1.0, 0.0, 0.06, -0.1), k(2.0, 0.0, -0.16, 0.2)]),
    Turn("Chest", &[k(0.0, -6.0, -18.0, 0.0), k(1.0, -10.0, 0.0, 0.0), k(2.0, 6.0, 0.0, 0.0)]),
    Turn("Head", &[k(0.0, 6.0, 38.0, 0.0), k(1.0, 34.0, 0.0, 0.0), k(2.0, -16.0, 8.0, 0.0)]),
    Turn("ArmR", &[k(0.0, 0.0, -26.0, 24.0), k(1.0, 0.0, 74.0, 34.0), k(2.0, 0.0, 30.0, 60.0)]),
    Turn("ForeR", &[k(0.0, 0.0, 40.0, 0.0), k(1.0, 0.0, -24.0, 0.0), k(2.0, 0.0, 0.0, 0.0)]),
    Turn("ArmL", &[k(0.0, 0.0, -66.0, -30.0), k(1.0, 0.0, 46.0, -12.0), k(2.0, 0.0, -20.0, -64.0)]),
    Turn("Staff", &[k(0.0, 78.0, 0.0, 0.0), k(1.0, 84.0, 0.0, 0.0), k(2.0, 30.0, 0.0, 0.0)]),
    Shift("FootR", &[k(0.0, 0.05, 0.0, 0.34), k(1.0, 0.0, 0.0, 0.0), k(2.0, 0.06, 0.0, -0.34)]),
    Shift("FootL", &[k(0.0, 0.05, 0.0, -0.1), k(1.0, 0.0, 0.0, 0.0), k(2.0, 0.06, 0.0, -0.2)]),
    Turn("Foot*", &[k(0.0, 0.0, 0.0, 0.0), k(1.0, 0.0, 0.0, 0.0), k(2.0, 26.0, 0.0, 0.0)]),
    Dial(BROW, &[to(0.0, 1.0), to(1.0, 1.0), to(2.0, -0.3)]),
    Dial(SHUT, &[to(0.0, 0.25), to(1.0, 0.1), to(2.0, 0.3)]),
];

/// 기운이 풀려 우산에 기댄 자세.
const LIMP: &[Track] = &[
    Turn("Hips", &[k(0.0, -14.0, 0.0, 0.0)]),
    Shift("Hips", &[k(0.0, 0.0, -0.24, 0.06)]),
    Turn("Chest", &[k(0.0, -10.0, 0.0, 0.0)]),
    Turn("ArmR", &[k(0.0, 0.0, 16.0, 24.0)]),
    Turn("ArmL", &[k(0.0, 0.0, -16.0, 8.0)]),
    Turn("Fore*", &[k(0.0, 0.0, -18.0, 0.0)]),
    Shift("Foot*", &[k(0.0, 0.14, 0.0, -0.1)]),
    Dial(BROW, &[to(0.0, -1.0)]),
];

/// 뼈로 바로 적지 못하고 자세를 다 쌓은 뒤에 맞추는 것.
#[derive(Default)]
struct Plan {
    /// 바닥에서 뛰어오른 높이.
    high: f32,
    /// 바늘을 뻗는 쪽(왼쪽으로 라디안)과, 우산이 그쪽을 겨눈 정도.
    sweep: (f32, f32),
    /// 두 바늘이 눕는 각도(도). 누그러지면 +다.
    smile: f32,
    /// 머리의 불의 크기.
    heat: f32,
}

impl Plan {
    fn settle(&self, h: &mut Hands, clock: f32) {
        // 디딘 발은 몸이 기울고 틀어도 바닥에 남는다.
        for (name, side) in [("FootR", 1.0f32), ("FootL", -1.0)] {
            let sole = SOLE * Vec3::new(side, 1.0, 1.0);
            let goal = h.moved(name);
            h.shift(name, -goal.x, -goal.y, -goal.z);
            // 뛰지 않으면 발끝이 바닥 밑으로 내려가지 않는다.
            h.plant(name, sole, goal.with_y(goal.y.max(-self.high)), 1.0);
        }
        for (end, side) in [("R", 1.0), ("L", -1.0)] {
            bend(h, end, side);
        }
        // 어깨의 천은 팔이 도는 만큼의 절반만 따라 돈다.
        for (cap, arm) in [("CapR", "ArmR"), ("CapL", "ArmL")] {
            let half = Quat::IDENTITY.slerp(h.turned(arm), 0.5);
            turn(h, cap, half);
        }
        let staff = h.place("Staff");
        let palm = staff.w_axis.truncate();
        if self.sweep.1 > 0.0 {
            // 촉이 규칙의 빛줄기 끝에 닿게 손에서 겨눈다. 빛줄기는 바닥 위 0.5m로 나간다.
            let tip = Quat::from_rotation_y(self.sweep.0) * Vec3::NEG_Z * LASH + Vec3::Y * (FLOOR - self.high + 0.5);
            let aim = Quat::from_rotation_arc(Vec3::NEG_Y, (tip - palm).normalize_or(Vec3::NEG_Z));
            turn(h, "Staff", Quat::IDENTITY.slerp(aim, self.sweep.1));
        }
        // 촉이 바닥에 박히지 않게 손에서 미끄러져 올라오고, 똑바로 세우면 바닥을 짚는다. `plant`는 각도를 무대에 맞추므로 한 번만 부른다.
        let up = h.turned("Staff") * Vec3::Y;
        let tip = palm - up * (POLE + NIB) * staff.y_axis.length();
        let lift = if self.sweep.1 == 0.0 && up.y > 0.5 { ((FLOOR - self.high - tip.y) / up.y).clamp(-0.14 * ramp(0.9, 1.0, up.y), 0.3) } else { 0.0 };
        h.plant("Staff", GRIP, palm - GRIP + up * lift, 1.0);

        let [shut, brow, side, high, ..] = h.pose.dials;
        // 이따금 0.2초 동안 감았다 뜬다.
        let blink = ramp(0.1, 0.0, (clock % 3.4 - 0.1).abs());
        h.size("Eye*", 1.0, (1.0 - shut.clamp(0.0, 1.0).max(blink)).max(0.06), 1.0);
        h.shift("EyeR", side * 0.03, high * 0.03, 0.0);
        h.shift("EyeL", side * 0.03, high * 0.03, 0.0);
        let frown = brow * 14.0 - self.smile;
        h.turn("Long", 0.0, 0.0, -frown);
        h.turn("Short", 0.0, 0.0, frown);
        h.size("Fire", self.heat, self.heat, self.heat);
    }
}

/// 골반과 디딘 발 사이에서 무릎을 앞으로 굽힌다.
fn bend(h: &mut Hands, end: &str, side: f32) {
    let [thigh, shin, foot] = ["Thigh", "Shin", "Foot"].map(|part| format!("{part}{end}"));
    let (upper, lower) = (THIGH * Vec3::new(side, 1.0, 1.0), SHIN * Vec3::new(side, 1.0, 1.0));
    let (hip, ankle) = (h.place(&thigh).inverse(), h.place(&foot));
    let to = hip.transform_point3(ankle.w_axis.truncate());
    let (a, b) = (upper.length(), lower.length());
    // 다리가 닿지 않으면 바지를 늘인다.
    let stretch = (to.length() / (a + b)).max(1.0);
    let far = (to.length() / stretch).max(0.2);
    let way = to.normalize_or(Vec3::NEG_Y);
    let ahead = hip.transform_vector3(-ankle.z_axis.truncate()).normalize_or(Vec3::NEG_Z) * 0.5 + Vec3::NEG_Z;
    let ahead = ahead.reject_from_normalized(way).normalize_or(Vec3::NEG_Z);
    let along = ((a * a - b * b + far * far) / (2.0 * far)).clamp(-a, a);
    let knee = way * along + ahead * (a * a - along * along).max(0.0).sqrt();
    let first = Quat::from_rotation_arc(upper / a, knee / a);
    let second = Quat::from_rotation_arc(lower / b, (way * far - knee).normalize_or(Vec3::NEG_Y));
    turn(h, &thigh, first);
    turn(h, &shin, first.inverse() * second);
    h.size(&thigh, 1.0, stretch, 1.0);
    // 자락은 앞으로 나온 허벅지에 밀린다.
    let push = h.pitch(&thigh).max(0.0);
    h.turn(&format!("Coat{end}"), push * 0.8, 0.0, 0.0);
}

fn turn(h: &mut Hands, bone: &str, by: Quat) {
    let (x, y, z) = by.to_euler(EulerRot::XYZ);
    h.turn(bone, x.to_degrees(), y.to_degrees(), z.to_degrees());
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

/// 우산의 (방향, 뻗은 정도, 힘을 모은 정도). 규칙의 빛줄기가 다치게 하는 동안에는 다 뻗어 같은 쪽을 가리킨다.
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
    // 앞의 바늘을 거둬들인 뒤에 다음 것을 뻗는다.
    // 빠듯한 틱에 감으므로, 훑던 빠르기가 남은 처음과 몸도 함께 물러나는 끝을 조금 늦춘다.
    let gone = ((s + 1.0) / REEL).min(1.0);
    let gone = gone + (ramp(0.0, 1.0, gone) - gone) * 0.15;
    let back = if n > 0 { (1.0 - gone) * (1.0 - 0.1 * gone) } else { 0.0 };
    let out = if more { (s - live + 18.0) / 18.0 } else { 0.0 };
    let drawn = if n > 0 { ramp(10.0, 21.0, s) } else { 1.0 };
    let wind = if more { drawn * (1.0 - ramp(live - 14.0, live, s)) } else { 0.0 };
    (way * (swept - LASH_ARC), back.max(out).clamp(0.0, 1.0), wind)
}

/// 규칙은 훑기가 끝나는 틱에 몸을 사람 쪽으로 돌린다. 긴 바늘이 딸려 가 한 번 더 훑지 않게, 거두는 동안 되돌릴 각도다.
fn hold(level: u32, ticks: u32, swung: f32) -> f32 {
    let one = LASH_WAIT + (LASH_ARC * 2.0 / tier(LASH_TURN, level) / DT) as u32;
    let Some(since) = ticks.checked_sub(LICK + one) else { return 0.0 };
    let s = if since / one < level { since % one } else { since - (level - 1) * one } as f32 + 1.0;
    -swung * ramp(0.0, 0.45, 1.0 - s / REEL)
}

/// 어지러운 중인지. 태엽이 풀렸거나 비틀거린다.
fn dizzy(b: &Boss) -> bool {
    b.act == act::DIZZY || b.dazed > 0
}

pub fn pose(b: &Boss, m: &Moves, h: &mut Hands) {
    let mut p = Plan { high: (b.pos.y + FLOOR).max(0.0), heat: if angry(b) { 1.22 } else { 1.0 }, ..Default::default() };
    // 쉴 때는 두 팔을 몸에 붙여 내리고, 오른 팔꿈치를 굽혀 우산을 앞에 짚는다. 싸울 때는 팔을 벌려 우산을 들어 올린다.
    let t = b.ticks as f32;
    let calm = match b.act {
        _ if m.guest || m.talk || b.hp <= 0.0 || dizzy(b) => 1.0,
        act::SIT => 1.0,
        act::SPIT => 1.0 - ramp(0.0, 16.0, t) + ramp(76.0, 97.0, t),
        _ => 1.0 - ramp(0.0, 16.0, t),
    };
    let mix = |fight: f32, rest: f32| fight + (rest - fight) * calm;
    h.turn("ArmR", 0.0, 0.0, mix(-14.0, -62.5));
    // 아래팔을 다시 눕힌 뒤 앞으로 돌린다. 그래야 주먹이 똑바로 선다.
    h.turn("ForeR", 0.0, 0.0, mix(-4.0, 58.0));
    h.turn("ForeR", 0.0, mix(34.0, 52.0), 0.0);
    h.turn("ArmL", 0.0, 0.0, mix(50.0, 70.0));
    h.turn("ForeL", 0.0, mix(-30.0, -24.0), 0.0);
    // 짝다리. 오른 다리에 몸을 싣고 왼 무릎을 풀며, 어깨는 골반과 거꾸로 기운다.
    h.shift("Hips", 0.03 * calm, -0.02 - 0.015 * calm, 0.0);
    h.turn("Hips", 0.0, 0.0, 3.0 * calm);
    h.turn("Chest", 0.0, 0.0, -4.5 * calm);
    h.turn("Head", 0.0, 0.0, 1.5 * calm);
    h.shift("FootL", -0.05 * calm, 0.0, -0.09 * calm);
    h.turn("FootL", 0.0, 14.0 * calm, 0.0);
    h.turn("FootR", 0.0, -6.0 * calm, 0.0);
    direct(b, m, h, &mut p);
    p.settle(h, m.clock);
}

fn direct(b: &Boss, m: &Moves, h: &mut Hands, p: &mut Plan) {
    let t = b.ticks as f32;
    let c = m.clock;
    // 엔진은 사슬이 바뀔 때 자세를 섞지 않는다. 남는 회전 하나를 빌려, 묶인 정도(0~1)가 몇 틱에 걸쳐 따라가게 한다.
    let held = m.spin[1];
    h.rates[1] = (f32::from(b.chain.is_some()) - held) * 10.0;
    let breath = (c * 3.0).sin();
    h.size("Chest", 1.0 + breath * 0.012, 1.0 + breath * 0.012, 1.0 + breath * 0.02);

    if m.guest {
        // 장갑 낀 손을 흔들어 반긴다. 불을 돌려주어 머리의 불이 작다.
        let wave = (c * 7.0).sin();
        h.turn("ArmL", 0.0, 0.0, -82.0);
        h.turn("ForeL", 0.0, 30.0, -14.0 + wave * 18.0);
        h.turn("Hips", 0.0, 0.0, (c * 2.0).sin() * 2.5);
        h.turn("Head", 2.0, 0.0, (c * 2.0 - 0.7).sin() * 7.0);
        h.pose.dials[BROW] = -0.35;
        p.smile = 20.0 + breath * 4.0;
        p.heat = 0.5;
        h.rates[0] = 3.0;
        return;
    }
    if b.hp <= 0.0 {
        // 져서 우산에 기대 꾸벅꾸벅 사과한다.
        h.play(LIMP, 0.0, 0.8);
        let bow = (c * 2.2).sin();
        h.turn("Hips", -6.0 + bow * 5.0, 0.0, 0.0);
        h.turn("Head", bow * 8.0 - 4.0, 0.0, (c * 1.1).sin() * 6.0);
        h.turn("ArmL", 0.0, -58.0, 0.0);
        h.turn("ForeL", 0.0, -50.0, 0.0);
        h.pose.dials[SHUT] = 0.35;
        h.pose.dials[HIGH] = -0.6;
        p.smile = -16.0;
        p.heat = 0.42;
        h.rates[0] = 0.5;
        return;
    }
    if dizzy(b) {
        // 태엽이 다 풀려 비틀거리고, 두 바늘은 제멋대로 돈다.
        h.play(LIMP, 0.0, 1.0);
        let roll = c * 4.0;
        h.turn("Hips", (roll * 0.5).cos() * 5.0, (roll * 0.5).sin() * 10.0, roll.sin() * 10.0);
        h.shift("Hips", roll.sin() * -0.1, 0.0, 0.0);
        h.turn("Arm*", 0.0, roll.cos() * 14.0, 8.0);
        if b.dazed > 0 {
            // 벽에 박거나 갑옷이 깨진 순간에는 뒤로 튕긴다.
            let shock = (-m.since * 5.0).exp();
            h.turn("Hips", shock * 40.0, 0.0, 0.0);
            h.shift("Hips", 0.0, 0.0, shock * 0.3);
            h.turn("Arm*", 0.0, -30.0 * shock, 60.0 * shock);
        }
        for (name, side) in [("FootR", 1.0f32), ("FootL", -1.0)] {
            let step = (roll - 0.9).sin() * -side;
            h.shift(name, step * 0.06, step.max(0.0) * 0.12, 0.0);
        }
        h.turn("Head", (roll + 0.8).cos() * 10.0, 0.0, (roll - 0.8).sin() * 15.0);
        h.turn("Long", 0.0, 0.0, (roll * 0.9).sin() * 50.0);
        h.turn("Short", 0.0, 0.0, (roll * 1.3).cos() * 50.0);
        // 눈빛은 꺼질 듯 깜박인다.
        h.pose.dials[SHUT] = 0.55 + 0.35 * (c * 17.0).sin() * (c * 5.3).sin();
        p.heat = 0.62;
        return;
    }
    if m.talk {
        // 우산을 짚고 한 손을 까딱이며 으스댄다. 말할 때마다 바늘이 들썩인다.
        let word = (c * 9.0).sin() * (c * 2.3).sin();
        h.turn("ArmL", 0.0, -38.0, -34.0);
        h.turn("ForeL", 0.0, -20.0, -56.0 + word * 16.0);
        h.turn("Hips", 3.0, 6.0, 0.0);
        h.turn("Head", 2.0 + word * 4.0, -7.0, (c * 1.7).sin() * 5.0);
        h.pose.dials[BROW] = 0.4;
        h.pose.dials[SHUT] = 0.12;
        p.smile = 6.0 + word * 15.0;
        h.rates[0] = 5.0;
        return;
    }

    let (ahead, side) = ((-m.go.z / 9.0).clamp(-1.0, 1.0), (m.go.x / 7.0).clamp(-1.0, 1.0));
    h.turn("Hips", -ahead * 8.0, 0.0, -side * 10.0);
    // 제자리에서 돌거나 옆걸음으로 줄을 맞출 때는 발을 번갈아 옮긴다.
    let shuffle = (m.turn.abs() / 2.0 + if b.act == act::CHARGE { m.go.x.abs() / 3.0 } else { 0.0 }).min(1.0);
    for (name, late) in [("FootR", 0.0), ("FootL", PI)] {
        h.shift(name, 0.0, (c * 15.0 + late).sin().max(0.0) * 0.12 * shuffle, 0.0);
    }
    // 맞으면 움찔한다.
    h.turn("Hips", m.flinch * 9.0, 0.0, 0.0);
    h.turn("Head", m.flinch * 10.0, 0.0, m.flinch * 8.0);
    h.pose.dials[BROW] = if angry(b) { 0.75 } else { 0.15 };
    p.smile = if angry(b) { -10.0 } else { 3.0 };
    // 등의 태엽은 남은 만큼만 빠르게 돈다.
    h.rates[0] = 2.0 + 7.0 * wound(b);

    // 쉴 때는 시계추처럼 고개를 째깍째깍 까딱이고, 박자에 맞춰 발끝을 구른다. 겹친 것이 끝나기를 기다리며 쏘는 사이에도 쉰다.
    let rest = match b.act {
        act::SIT => 1.0,
        act::SPIT => ramp(82.0, 97.0, t),
        _ => 0.0,
    };
    if rest > 0.0 {
        let tick = ((c * 4.4).sin() * 3.0).tanh() * rest;
        h.turn("Head", breath * 1.5 * rest, 0.0, tick * 8.0);
        h.turn("Hips", 0.0, 0.0, tick * -2.0);
        h.turn("FootL", (c * 8.8).sin().max(0.0) * 20.0 * rest, 0.0, 0.0);
        p.smile += tick * 5.0;
        h.pose.dials[SIDE] = (c * 1.7).sin() * 0.8 * rest;
        h.pose.dials[HIGH] = (c * 1.7).cos() * 0.45 * rest;
    }

    match b.act {
        act::SIT => {}
        act::HOP => {
            // 내려앉을 때마다 한 번으로 치고, 세기만큼 뛴다.
            let land = act::LAND as f32;
            let bounce = (act::STOMP - act::LAND) as f32;
            let turns = ((t - land) / bounce).floor().clamp(0.0, b.level as f32 - 1.0);
            let (t, again) = (t - turns * bounce, act::AGAIN as f32);
            if t > land && turns + 1.0 < b.level as f32 {
                // 다시 웅크렸다가 한 번 더 뛴다. 두 번째부터는 짧게 뛰어서 토막을 조금 빨리 넘긴다.
                let more = ramp(again - 14.0, again - 2.0, t);
                let rate = (act::LAND - act::LEAP) as f32 / (act::STOMP - act::AGAIN) as f32;
                h.play(HOP, t, 1.0 - more);
                h.play(HOP, act::LEAP as f32 + (t - again) * if t < again { 1.0 } else { rate }, more);
            } else {
                h.play(HOP, t, 1.0);
            }
            p.heat += 0.2 * ramp(20.0, 45.0, t) * (1.0 - ramp(70.0, 90.0, t));
        }
        act::SPIT => {
            h.play(SPIT, t, 1.0);
            // 머리의 불을 덜어 손에 모은다.
            p.heat -= 0.35 * ramp(4.0, 30.0, t) * (1.0 - ramp(64.0, 90.0, t));
            let since = t - act::GULP as f32;
            if since >= 0.0 {
                // 8틱마다 넷을 쏜다. 쏠 때마다 손이 뒤로 튄다.
                let shot = (since / 8.0).floor().min(3.0);
                let kick = (-(since - shot * 8.0) / 2.6).exp() * (1.0 - ramp(26.0, 40.0, since));
                h.turn("Hips", kick * 7.0, 0.0, 0.0);
                h.turn("ForeL", 0.0, -kick * 46.0, 0.0);
                h.turn("Head", kick * 8.0, 0.0, 0.0);
                h.pose.dials[LOAD] = if shot < 3.0 { (since - shot * 8.0) / 4.0 } else { 0.0 };
            }
            h.rates[0] += 5.0;
        }
        act::BOMBS => {
            // 25틱마다 우산을 하늘로 찔러 폭탄을 부른다. 마지막에 쇳조각 하나가 더 온다.
            let last = CALL * (3 + b.level) as f32 + 12.0;
            let on = ramp(0.0, 18.0, t) * (1.0 - ramp(last, last + 28.0, t));
            let beat = t % CALL;
            let call = if t < 13.0 || t > last { 0.0 } else { ramp(13.0, 25.0, beat).powi(2).max(1.0 - ramp(3.0, 14.0, beat)) };
            h.turn("ArmR", 0.0, 10.0 * on, (42.0 + call * 22.0) * on);
            h.turn("ForeR", 0.0, -26.0 * on, (10.0 - call * 6.0) * on);
            h.turn("Staff", 180.0 * on, 0.0, 0.0);
            h.turn("ArmL", 0.0, 0.0, (-34.0 - call * 26.0) * on);
            h.turn("Hips", 6.0 * on, 0.0, call * 7.0 * on);
            h.shift("Hips", 0.0, (call * 0.06 - 0.06) * on, 0.0);
            h.turn("Head", 14.0 * on, 0.0, call * -6.0 * on);
            h.pose.dials[HIGH] = 0.9 * on;
            h.pose.dials[BROW] += (0.7 - h.pose.dials[BROW]) * on;
            p.heat += 0.2 * call * on;
        }
        act::GEARS => {
            // `FIRST_GEAR`부터 `CALL`마다 하나씩, 바닥을 칠 때마다 톱니가 나온다.
            let last = FIRST_GEAR + CALL * (b.level * 2) as f32;
            let beat = if t >= last { CALL } else { (t - FIRST_GEAR).rem_euclid(CALL) };
            let on = ramp(0.0, 9.0, t) * (1.0 - ramp(last + 8.0, last + 30.0, t));
            h.play(POUND, beat, on);
            h.rates[0] += 6.0;
        }
        act::CLAD => {
            h.play(CLAD, t, 1.0);
            if t < 30.0 {
                h.turn("Hips", 0.0, (c * 50.0).sin() * 1.8 * (t / 30.0), 0.0);
            }
            p.heat += 0.5 * ramp(24.0, 32.0, t) * (1.0 - ramp(44.0, 70.0, t));
            h.rates[0] = 16.0;
        }
        act::CHARGE => {
            let (t, start, stop) = dash(b.level, b.ticks);
            // 줄을 맞추는 동안 우산을 겨누며 몸을 낮추고, 멈춰 서서 알리는 동안 바닥을 구른다.
            let at = ramp(start - 5.0, start + 5.0, t) + ramp(stop - 2.0, stop + 6.0, t);
            let on = ramp(0.0, LINE_UP * 0.7, t) * (1.0 - ramp(stop + 8.0, stop + SKID, t));
            h.play(DASH, at, on);
            let ready = ramp(LINE_UP, LINE_UP + 10.0, t) * (1.0 - ramp(start - 6.0, start, t));
            let run = ramp(start, start + 5.0, t) * (1.0 - ramp(stop - 4.0, stop + 3.0, t));
            let stamp = (t * TAU / 24.0).sin().max(0.0);
            h.shift("FootL", 0.0, stamp * 0.2 * ready, 0.0);
            for (name, late) in [("FootR", 0.0), ("FootL", PI)] {
                let gait = t * TAU / 13.0 + late;
                h.shift(name, 0.0, (0.05 + gait.cos().max(0.0) * 0.3) * run, gait.sin() * 0.42 * run);
                h.turn(name, gait.cos() * -38.0 * run, 0.0, 0.0);
            }
            h.shift("Hips", 0.0, (t * TAU / 6.5).cos() * 0.05 * run - stamp * 0.04 * ready, 0.0);
            h.turn("Hips", 0.0, 0.0, (t * TAU / 13.0).sin() * 5.0 * run);
            p.heat += 0.25 * ready + 0.35 * run;
            h.rates[0] = 14.0;
        }
        act::TONGUE => {
            // 훑을 쪽 뒤로 몸을 비틀며 겨눴다가, 우산을 긴 바늘로 늘여 온몸으로 바닥을 쓴다.
            let (angle, out, wind) = lash(b.level, b.ticks);
            let aim = angle + hold(b.level, b.ticks, m.swung);
            let angle = aim.clamp(-TWIST, TWIST);
            // 더는 비틀 수 없으면 바늘을 그만큼 빨리 거둬, 긴 바늘이 몸에 딸려 돌지 않게 한다.
            let out = out / (1.0 + 3.0 * (aim - angle).abs());
            let on = out.max(wind);
            let turned = angle.to_degrees() * on;
            p.sweep = (angle, (on * 1.6).min(1.0));
            h.turn("Hips", 0.0, turned * 0.55, 0.0);
            h.turn("Hips", wind * 6.0 - out * 16.0, 0.0, 0.0);
            h.shift("Hips", 0.0, -0.2 * on, 0.0);
            h.turn("Chest", -6.0 * out, turned * 0.45, 0.0);
            // 두 손으로 앞에서 쥔다.
            h.turn("ArmR", 0.0, 78.0 * on, -4.0 * on);
            h.turn("ForeR", 0.0, 10.0 * on, 0.0);
            h.turn("ArmL", 0.0, -70.0 * on, -10.0 * on);
            h.turn("ForeL", 0.0, -34.0 * on, 0.0);
            h.turn("Head", (wind * 4.0 + out * 12.0) * on, 0.0, 0.0);
            h.shift("Foot*", 0.12 * on, 0.0, 0.0);
            h.pose.dials[RING] = out;
            h.pose.dials[BROW] += (1.0 - h.pose.dials[BROW]) * on;
            p.heat += 0.25 * on;
        }
        act::PENDULUM => {
            // 시계추처럼 좌우로 몸을 던진다. 물결이 떠나는 틱에 그쪽 발을 구르고, 잠깐 버텼다가 넘어간다.
            let (count, gap) = tier(SWINGS, b.level);
            let last = TICK + (count - 1.0) * gap;
            let on = ramp(0.0, 24.0, t) * (1.0 - ramp(last + 14.0, last + 50.0, t));
            let beat = if t < TICK { t / TICK } else { (1.0 + (t - TICK) / gap).min(count + 0.25) };
            // 첫 물결은 서쪽에서 온다. 몸이 어디를 보든 서쪽에 가까운 발부터 구른다.
            let west = if b.facing.z <= 0.0 { -1.0f32 } else { 1.0 };
            let to = if beat as u32 % 2 == 0 { west } else { -west };
            let go = ((beat.fract() - 0.25) / 0.75).max(0.0);
            let swing = to * (2.0 * go * go * (1.6 - 0.6 * go) - 1.0);
            let speed = to * (go * PI).sin();
            let thud = if t < TICK { 0.0 } else { (-(t - TICK).min(last - TICK + gap / 2.0) % gap / 5.0).exp() };
            h.shift("Hips", swing * 0.2 * on, (speed.abs() * 0.06 - 0.06 - thud * 0.08) * on, 0.0);
            h.turn("Hips", 0.0, -swing * 8.0 * on, -swing * 20.0 * on);
            h.turn("Head", thud * -8.0 * on, 0.0, (swing * 14.0 + speed * 6.0) * on);
            // 우산은 추처럼 늘어뜨린다.
            h.turn("ArmR", 0.0, 50.0 * on, 58.0 * on);
            h.turn("Staff", 0.0, 0.0, swing * 44.0 * on);
            h.turn("ArmL", 0.0, 0.0, (-40.0 + swing * 20.0) * on);
            for (name, side) in [("FootR", 1.0f32), ("FootL", -1.0)] {
                h.shift(name, side * 0.14 * on, (-swing * side).max(0.0) * 0.26 * on, 0.0);
            }
            h.pose.dials[SIDE] = swing * on;
            h.pose.dials[BROW] += 0.4 * on;
            p.smile += swing * 16.0 * on;
            h.rates[0] += 5.0;
        }
        act::CHIME => {
            // 두 팔을 시곗바늘처럼 벌려 돌리고, 바늘이 도는 동안 종을 친다.
            let life = tier(HANDS, b.level);
            let on = ramp(0.0, CHIME, t) * (1.0 - ramp(life - 30.0, life, t));
            let sway = ((t - CHIME).max(0.0) * TAU / (TOLL * 2.0)).sin();
            h.turn("ArmR", 0.0, 0.0, (40.0 + sway * 24.0) * on);
            h.turn("ForeR", 0.0, -34.0 * on, 0.0);
            h.turn("ArmL", 0.0, 0.0, (-64.0 + sway * 24.0) * on);
            h.turn("ForeL", 0.0, 30.0 * on, 0.0);
            h.turn("Hips", 6.0 * on, 0.0, sway * -5.0 * on);
            h.shift("Foot*", 0.12 * on, 0.0, 0.0);
            // 온 바퀴에서 멎어야 끝날 때 바늘이 튀지 않는다.
            let around = ((t - CHIME).max(0.0) * 6.0).min(((life - CHIME) / 60.0).floor() * 360.0);
            h.turn("Long", 0.0, 0.0, around);
            h.turn("Short", 0.0, 0.0, around);
            p.smile *= 1.0 - on;
            if t >= CHIME {
                let since = (t - CHIME) % TOLL;
                let toll = (-since / 9.0).exp() * on;
                let bump = 1.0 + toll * (since * 0.7).cos() * 0.09;
                h.size("Head", bump, bump, bump);
                h.turn("Head", 8.0 * toll, 0.0, (since * 0.7).sin() * toll * 9.0);
                h.pose.dials[RING] = toll;
            } else {
                h.pose.dials[RING] = 0.35 * ramp(10.0, CHIME, t);
            }
            h.pose.dials[BROW] += 0.5 * on;
            p.heat += 0.2 * on;
            h.rates[0] = 12.0;
        }
        _ => {
            // 아직 모르는 공격. 우산을 휘저으며 으름장을 놓는다.
            let on = ramp(0.0, 20.0, t);
            h.turn("ArmR", 0.0, 20.0 * on, (70.0 + (c * 8.0).sin() * 20.0) * on);
            h.turn("ArmL", 0.0, 0.0, (-60.0 + (c * 8.0 + 1.6).sin() * 20.0) * on);
            h.turn("Head", 0.0, 0.0, (c * 4.0 - 0.8).sin() * -7.0 * on);
            h.pose.dials[BROW] = 0.9;
        }
    }
    if held > 0.01 {
        // 사슬에 묶여 버둥거린다.
        h.turn("Hips", 6.0 * held, (c * 13.0).sin() * 9.0 * held, (c * 9.0).sin() * 6.0 * held);
        h.turn("Head", 9.0 * held, (c * 13.0 - 0.9).sin() * -9.0 * held, 0.0);
        h.turn("Arm*", 0.0, (c * 13.0).sin() * 16.0 * held, 0.0);
        h.pose.dials[SHUT] = h.pose.dials[SHUT].max(0.35 * held);
        p.smile -= 14.0 * held;
        h.rates[0] += (1.5 - h.rates[0]) * held;
    }
}

pub fn draw(s: &mut Stage, b: &Boss, look: &Look, time: f32) {
    let lit = b.flash > 21;
    let dizzy = dizzy(b);
    let solid = if lit { GLOW } else { PLAIN };
    let c = |color: u32| if lit { 0xffffff } else { color };
    let hot = angry(b);
    look.body(s, &[Jekkak], lit, if hot { Vec3::new(1.3, 0.95, 0.9) } else { Vec3::ONE });
    look.coat(s, &[JekkakFace], glare(lit), if lit { (GLOW, 0) } else { (PLAIN, EYES) });
    let fire = look.frame("Fire");
    let heat = fire.y_axis.length();
    // 옷의 불씨는 머리의 불과 함께 밝아졌다 사그라든다.
    let pulse = 1.0 + 0.12 * (time * 7.0).sin() * (time * 4.3).cos();
    look.coat(s, &[JekkakEmber], Vec3::splat(1.5 * heat * heat * pulse), (GLOW, 0));
    look.coat(s, &[JekkakEyes], Vec3::ONE, (GLOW, 0));
    // 불은 하늘로 오르되, 몸이 움직이면 뒤로 쏠린다.
    let rise = (fire.y_axis.truncate() / heat + Vec3::Y * 0.6).normalize();
    let ahead = look.frame("Head").z_axis;
    for (kind, seed) in [(0, 0), (2, 90)] {
        let model = Mat4::from_cols((rise * HEAD).extend(0.0), Vec4::Y * 4.4 * HEAD, ahead * HEAD, look.spot("Head", DIAL.with_z(0.0)).extend(1.0));
        s.out.push(Instance { model, color: Vec4::splat(heat), material: BLAZE, shape: Box as u32, bones: 0, form: pack(None, kind, seed, 0.0) });
    }

    // 머리에서 떨어져 나와 날아가는 불티
    if b.max > 0.0 && b.hp > 0.0 {
        let mut rig = Rig { material: GLOW, ..Rig::new(s.out, Vec3::ZERO, Quat::IDENTITY) };
        for i in 0..16 {
            let n = i as f32;
            let life = (time * (0.6 + n * 0.031) + n * 0.37).fract();
            let a = 0.3 + n * 0.16;
            let from = look.spot("Head", Vec3::new(a.cos() * 0.6, 1.5 + a.sin() * 0.75, 0.08));
            let at = from + Vec3::new((life * 5.0 + n * 2.0).sin() * 0.3 * life, life * 2.3, (life * 4.0 + n).cos() * 0.25 * life);
            let size = 0.05 * (1.0 - life) * (life * 8.0).min(1.0);
            rig.turned(Rock, at, Quat::from_rotation_z(time * 4.0 + n), Vec3::new(0.7, 1.3, 0.7) * size, hex(if i % 2 == 0 { 0xffb02e } else { 0xffe26a }) * 1.6);
        }
    }

    let ring = if b.act == act::CHIME { look.dials[RING].clamp(0.0, 1.0) } else { 0.0 };
    look.on(s, "Head", |rig| {
        // 시계 테두리의 불씨. 다음에 태엽이 풀릴 때까지 남은 만큼만 불이 들어온다.
        let left = if dizzy || b.hp <= 0.0 { 0.0 } else { wound(b) * 12.0 };
        rig.material = GLOW;
        for i in 0..12 {
            let on = (left - i as f32).clamp(0.0, 1.0);
            if on > 0.05 {
                let at = DIAL - Vec3::Z * 0.072 + Quat::from_rotation_z(i as f32 * TAU / 12.0) * Vec3::Y * 0.487;
                rig.part(Ball, at.into(), [0.052 * on; 3], c(0xff9a2e));
            }
        }
        if ring > 0.02 {
            // 종소리가 테두리 뒤에서 번져 나간다.
            let wide = 2.3 - ring * 0.8;
            rig.turned(Ring, DIAL + Vec3::Z * 0.2, Quat::from_rotation_x(FRAC_PI_2), Vec3::new(wide, 0.5, wide), hex(0xffd25e) * (0.6 + ring));
        }
    });

    // 손에 모은 불덩이
    let load = look.dials[LOAD].clamp(0.0, 2.0);
    if load > 0.05 && b.act == act::SPIT && !dizzy {
        // 규칙은 이 자리에서 불덩이를 쏜다.
        let shot = look.model.transform_point3(Vec3::new(0.0, -0.6, -1.4));
        let at = look.spot("HandL", Vec3::new(-1.535, 0.80, -0.05)).lerp(shot, (load - 1.0).max(0.0));
        let mut rig = Rig { material: ENERGY, ..Rig::new(s.out, at, Quat::from_rotation_z(time * 9.0)) };
        let wide = load.min(1.0);
        rig.part(Ball, [0.0; 3], [wide * 0.54; 3], clock::THEME.cloths[1]);
        rig.turned(Gear, Vec3::ZERO, Quat::IDENTITY, Vec3::new(wide * 0.45, wide * 0.45, 0.9), hex(clock::THEME.cloths[1]));
    }

    // 우산. 훑을 때는 촉이 규칙의 빛줄기 끝까지 뻗고 불이 붙는다.
    let out = if b.act == act::TONGUE && !dizzy { look.dials[RING].clamp(0.0, 1.0) } else { 0.0 };
    let foot = -POLE;
    let tip = look.model.transform_point3(Vec3::ZERO).with_y(look.model.w_axis.y);
    let reach = (LASH - (look.spot("Staff", GRIP) - tip).with_y(0.0).length() * 0.8 + foot).max(0.0) * out;
    look.on(s, "Staff", |rig| {
        rig.material = solid;
        rig.turned(JekkakStaff, GRIP, Quat::IDENTITY, Vec3::ONE, glare(lit));
        let big = 1.0 + out * 1.6;
        let end = GRIP + Vec3::Y * (foot - (reach - NIB * big * out).max(0.0));
        rig.turned(JekkakNib, end, Quat::IDENTITY, Vec3::new(big, big, 1.0 + out), glare(lit));
        if out > 0.01 {
            let long = GRIP.y + foot - end.y;
            let middle = Vec3::new(GRIP.x, end.y + long / 2.0, 0.0);
            rig.material = GLOW;
            rig.turned(Box, middle, Quat::IDENTITY, Vec3::new(0.09, long, 0.09), hex(0xffb040) * 1.8);
            rig.turned(Box, middle, Quat::from_rotation_y(FRAC_PI_2 / 2.0), Vec3::new(0.08, long, 0.08), hex(0xfff0a8) * 2.0);
        }
    });

    if out > 0.01 {
        // 뻗은 바늘을 타고 불이 붙는다.
        let staff = look.frame("Staff");
        let [near, end] = [0.0, reach].map(|far| staff.transform_point3(GRIP + Vec3::Y * (foot - far)));
        let model = Mat4::from_cols(Vec4::Y, Vec4::Y * 1.7, ((end - near) / 2.0).extend(0.0), ((near + end) / 2.0).extend(1.0));
        s.out.push(Instance { model, color: Vec4::splat(out), material: BLAZE, shape: Box as u32, bones: 0, form: pack(None, 1, 40, 0.0) });
    }

    // 등의 태엽. 다 풀리면 멈춰 움찔거린다.
    look.on(s, "Key", |rig| {
        let twitch = if dizzy { (time * 9.0).sin() * 0.1 } else { 0.0 };
        rig.material = solid;
        let back = Quat::from_rotation_x(FRAC_PI_2 - 0.12);
        rig.turned(WindKey, Vec3::new(0.0, 0.47, 0.23) + back * Vec3::Y * 0.5, back * Quat::from_rotation_y(look.spin[0] + twitch), Vec3::splat(0.38), glare(lit));
    });

    if b.guard {
        armor(s, b, look, solid, &c);
    }
    if b.act == act::DIZZY && b.dazed == 0 {
        look.on(s, "Head", |rig| {
            rig.material = GLOW;
            for i in 0..5 {
                let a = time * 3.0 + i as f32 * TAU / 5.0;
                rig.turned(Gear, Vec3::new(a.cos() * 0.95, 1.95 + (a * 2.0).sin() * 0.1, a.sin() * 0.95), Quat::from_rotation_z(a * 2.0), Vec3::new(0.16, 0.16, 0.4), hex(0xffa838));
            }
        });
    }
    clock::chain(s.out, b, look.model.w_axis.truncate(), time);
}

/// 태엽 갑옷. 시계를 두른 톱니 테, 가슴받이, 어깨와 손목이 저마다의 뼈를 따른다. 입는 동안에는 사방에서 날아와 붙는다.
fn armor(s: &mut Stage, b: &Boss, look: &Look, solid: u32, c: &dyn Fn(u32) -> u32) {
    let away = if b.act == act::CLAD { 1.0 - ((b.ticks as f32 - 29.0) / 8.0).clamp(0.0, 1.0) } else { 0.0 };
    let out = |dir: Vec3| dir * away * away * 1.6;
    look.on(s, "Head", |rig| {
        rig.material = solid;
        let front = Quat::from_rotation_x(FRAC_PI_2);
        let halo = Vec3::new(0.0, 1.5, 0.02) + out(Vec3::new(0.0, 0.8, 1.0));
        rig.turned(Ring, halo, front, Vec3::new(1.42, 2.4, 1.42), hex(c(COPPER)));
        for i in 0..12 {
            let turn = Quat::from_rotation_z((i as f32 + 0.5) * TAU / 12.0);
            rig.turned(Box, halo + turn * Vec3::Y * 0.7, turn, Vec3::new(0.15, 0.15, 0.2), hex(c(BRASS)));
        }
    });
    look.on(s, "Chest", |rig| {
        rig.material = solid;
        let plate = Vec3::new(0.0, 0.48, -0.02) + out(Vec3::NEG_Z);
        rig.turned(Ball, plate, Quat::IDENTITY, Vec3::new(0.88, 0.70, 0.62), hex(c(COPPER)));
        rig.turned(Gear, plate - Vec3::Z * 0.30, Quat::IDENTITY, Vec3::new(0.2, 0.2, 0.3), hex(c(BRASS)));
        rig.turned(Ring, plate - Vec3::Y * 0.26, Quat::IDENTITY, Vec3::new(0.72, 1.0, 0.54), hex(c(BRASS)));
    });
    for (end, side) in [("R", 1.0f32), ("L", -1.0)] {
        let m = Vec3::new(side, 1.0, 1.0);
        look.on(s, &format!("Arm{end}"), |rig| {
            rig.material = solid;
            let at = (Vec3::new(0.42, 0.66, 0.0) + out(Vec3::new(1.0, 0.5, 0.0))) * m;
            rig.part(Ball, at.into(), [0.37, 0.34, 0.37], c(COPPER));
            rig.part(Ring, at.into(), [0.39, 1.0, 0.39], c(BRASS));
        });
        look.on(s, &format!("Fore{end}"), |rig| {
            rig.material = solid;
            let at = (Vec3::new(0.90, 0.64, 0.0) + out(Vec3::X)) * m;
            rig.turned(Cylinder, at, Quat::from_rotation_z(FRAC_PI_2), Vec3::new(0.27, 0.24, 0.27), hex(c(COPPER)));
            rig.turned(Ring, at, Quat::from_rotation_z(FRAC_PI_2), Vec3::new(0.32, 0.8, 0.32), hex(c(BRASS)));
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::boss::HazardKind;
    use sim::castle::Place;
    use sim::level::Level;
    use sim::{Input, World};

    /// 규칙의 빛줄기가 다치게 하는 동안 바늘은 다 뻗어 같은 쪽을 가리킨다.
    #[test]
    fn the_long_hand_follows_the_rule() {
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
            // 규칙이 동작을 끝낼 때에는 바늘을 거의 다 거뒀다.
            let end = LICK + (LASH_WAIT + (LASH_ARC * 2.0 / tier(LASH_TURN, level) / DT) as u32) * level + 10;
            assert!(lash(level, end).1 < 0.1);
        }
    }

    /// 들이받는 동작의 때가 규칙의 때와 같다.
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

    /// 팔을 들어도 손이 시계 머리에 박히지 않는다.
    #[test]
    fn the_hands_stay_out_of_the_clock() {
        let bones = crate::puppet::Bones::load(crate::shapes::JEKKAK, "Jekkak");
        let mut worst = std::collections::BTreeMap::new();
        for (act, level) in (0..11).flat_map(|act| (1..=3).map(move |level| (act, level))) {
            for ticks in 1..700 {
                let mut b = Boss::new(Place::Clock, Vec3::new(0.0, 1.4, 0.0), 1.5, 100.0);
                (b.act, b.level, b.ticks) = (act, level, ticks);
                let m = Moves { clock: ticks as f32 * DT, ..Default::default() };
                let mut h = Hands { bones: &bones, pose: bones.rest(), rates: [0.0; 2] };
                pose(&b, &m, &mut h);
                for (name, side) in [("HandR", 1.0), ("HandL", -1.0)] {
                    let hand = h.place(name).transform_point3(Vec3::new(side * 0.2, -0.02, 0.0));
                    let at = h.place("Head").inverse().transform_point3(hand) - Vec3::Y * 0.64;
                    if at.z.abs() < 0.36 {
                        let deep = 0.68 - at.truncate().length();
                        let w = worst.entry((act, name)).or_insert((0.0, 0));
                        if deep > w.0 {
                            *w = (deep, ticks);
                        }
                    }
                }
            }
        }
        worst.retain(|_, w| w.0 > 0.0);
        assert!(worst.is_empty(), "{worst:?}");
    }

    /// 쉴 때는 우산을 똑바로 세워 짚는다. 촉이 바닥에 닿는다.
    #[test]
    fn the_umbrella_stands_on_the_floor() {
        let bones = crate::puppet::Bones::load(crate::shapes::JEKKAK, "Jekkak");
        for i in 0..200 {
            let b = Boss::new(Place::Clock, Vec3::new(0.0, 1.4, 0.0), 1.5, 100.0);
            let mut h = Hands { bones: &bones, pose: bones.rest(), rates: [0.0; 2] };
            pose(&b, &Moves { clock: i as f32 * 0.05, ..Default::default() }, &mut h);
            let staff = h.place("Staff");
            let tip = staff.transform_point3(Vec3::NEG_Y * (POLE + NIB)).y - FLOOR;
            assert!(staff.y_axis.normalize().y > 0.999 && (-0.02..0.02).contains(&tip), "{i}: {} {tip}", staff.y_axis);
        }
    }
}
