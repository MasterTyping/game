//! 수정 골렘 반짝의 동작과 이펙트. 모형과 뼈대는 `assets/golem.py`가 만든다.
//!
//! 몸은 저마다 뼈 하나에 단단히 붙은 돌덩이고, 수정은 한쪽 어깨에 몰려 있다. 땅에서는 무겁게 딛고, 떠오르거나 사라질 때는 덩어리로 흩어졌다가 맞춰진다.

use std::f32::consts::TAU;
use std::sync::LazyLock;

use glam::{EulerRot, Mat4, Quat, Vec3};
use sim::DT;
use sim::boss::{Boss, Prop};
use sim::crystal::ballroom::ground;
use sim::crystal::{SWELL, act, blink, front, settled, spots, tell};

use crate::fx::{self, Bulk, Style};
use crate::models::{Rig, glare, hex, random};
use crate::puppet::{Hands, Key, Look, Moves, Stage, Sway, Track, Track::*, Troupe, hit, k, pop};
use crate::render::{CRYSTAL, FACET, GLOW, HEWN, Instance, PLAIN};
use crate::shapes::Shape::*;

/// `Pose::dials`의 뜻: 핵의 빛, 가까이 든 손거울.
const HEAT: usize = 0;
const GLASS: usize = 1;

// `sim::crystal`이 공개하지 않은 틱. 세 값은 세기 1, 2, 3의 것이다.
/// 비를 부르는 간격과 번. `cast`의 RAIN.
const RAIN: [(f32, f32); 3] = [(20.0, 6.0), (18.0, 7.0), (15.0, 8.0)];
/// 덫을 심는 간격과 번. `cast`의 BUDS.
const BUD: [(f32, f32); 3] = [(80.0, 2.0), (70.0, 3.0), (62.0, 4.0)];
/// 광선의 처음과 간격, 켜지기까지, 쏘는 번. `cast`의 BEAM.
const SHOT: (f32, f32, f32) = (50.0, 145.0, 78.0);
const SHOTS: [f32; 3] = [2.0, 3.0, 2.0];
/// 격자의 번과 켜지기까지. 10부터 (켜지기까지 + 34)마다다. `cast`의 PRISM.
const GRID: [(f32, f32); 3] = [(2.0, 64.0), (3.0, 58.0), (4.0, 52.0)];
/// 창이 한 줄씩 솟는 간격과 26m 방의 줄 수. 자리를 알린 뒤 50틱에 솟는다. `cast`의 SPEAR.
const ROW: [f32; 3] = [17.0, 15.0, 13.0];
const ROWS: f32 = 9.0;
/// 도는 빛이 켜지는 틱, 켜져 있는 길이, 가운데에서 멎는 길이. `carousel`.
const LIGHT: f32 = 86.0;
const ROUND: [f32; 3] = [210.0, 300.0, 340.0];
const REST_STOP: f32 = 40.0;
/// 도는 빛의 빠르기(초당 라디안). `carousel`.
const SPEED: f32 = 0.5;
/// 떠서 한 번 건너가는 틱과 건너가는 번, 그 안에서 물결이 나가는 틱. `PASS`와 `AGAIN`.
const PASS: [(f32, f32); 3] = [(130.0, 3.0), (210.0, 2.0), (210.0, 3.0)];
const WAVE: (f32, f32) = (100.0, 180.0);
/// 진짜를 보여 주는 틱, 자리를 한 번 바꾸는 틱과 쉬는 것까지 더한 간격. `SHOW`와 `SHUFFLES`.
const SHOW: f32 = 60.0;
const SWAP: [(f32, f32); 3] = [(46.0, 56.0), (46.0, 56.0), (38.0, 48.0)];

/// `golem.py`의 핵, 눈동자, 왕관, 오른쪽 주먹의 밑과 발바닥.
const CORE: Vec3 = Vec3::new(0.0, 0.42, -0.34);
const EYE: Vec3 = Vec3::new(0.0, 1.47, -1.05);
const CROWN: Vec3 = Vec3::new(0.06, 2.45, -0.6);
const FIST: Vec3 = Vec3::new(1.57, -1.38, -0.2);
/// 오른쪽 주먹의 손가락 끝. 손거울을 쥐는 자리다.
const GRIP: Vec3 = Vec3::new(1.40, -1.42, -0.30);
const SOLE: Vec3 = Vec3::new(0.66, -1.7, -0.1);
/// 엉덩이에서 무릎, 무릎에서 발목까지. 오른쪽 다리의 것이다.
const THIGH: Vec3 = Vec3::new(0.12, -0.60, 0.02);
const SHIN: Vec3 = Vec3::new(0.02, -0.54, 0.04);
/// 규칙의 광선은 바닥에서 이 높이로 나간다. `LOW_LIGHT`.
const LOW: f32 = 0.7;
pub const GOLD: u32 = 0xffc23a;
/// 수정이 품은 빛. 힘을 모으면 광선과 같은 금빛으로 달아오른다.
const AQUA: u32 = 0x58e6d6;
/// 돌에 곱하는 빛. 푸른 달빛 아래서도 따뜻하고 밝아야 청록의 홀에서 몸이 갈려 보인다.
const STONE: Vec3 = Vec3::new(2.2, 1.9, 1.5);
/// 다 뜬 눈꺼풀이 감은 자리에서 올라간 각도.
const OPEN: f32 = 66.0;

pub const SWAYS: &[Sway] = &[
    Sway { bone: "Shard1", tip: [0.0, 0.8, 0.0], stiff: 40.0, damp: 5.0, most: 30.0 },
    Sway { bone: "Shard2", tip: [0.0, 0.8, 0.0], stiff: 34.0, damp: 4.0, most: 30.0 },
    Sway { bone: "Shard3", tip: [0.0, 0.8, 0.0], stiff: 46.0, damp: 5.0, most: 30.0 },
];

const fn to(at: f32, x: f32) -> Key {
    k(at, x, 0.0, 0.0)
}

const fn still(at: f32) -> Key {
    k(at, 0.0, 0.0, 0.0)
}

// 팔은 내린 채 만들었다. x는 주먹을 앞으로 들고(90이면 수평, 170이면 머리 위), z는 옆으로 벌린다.
const REST: &[Track] = &[Turn("Arm*", &[k(0.0, 2.0, 0.0, 7.0)]), Turn("Fore*", &[k(0.0, 6.0, 0.0, -3.0)])];

/// 0에 사라져 새 자리에서 맞춰진다. 웅크려 핵에 힘을 모았다가 터지고, 내려앉으며 바닥을 찍는다.
const VANISH: &[Track] = &[
    Shift("Hips", &[still(-40.0), k(-14.0, 0.0, -0.38, 0.0), k(-2.0, 0.0, 0.3, 0.0), k(4.0, 0.0, 0.35, 0.0), hit(13.0, 0.0, -0.52, 0.0), still(27.0)]),
    Turn("Chest", &[still(-40.0), to(-14.0, -24.0), to(-3.0, 16.0), to(4.0, 10.0), hit(13.0, -24.0, 0.0, 0.0), still(27.0)]),
    Turn("Head", &[still(-40.0), to(-14.0, -14.0), to(-3.0, 14.0), to(13.0, -10.0), pop(25.0, 0.0, 0.0, 0.0)]),
    Turn("Arm*", &[k(-40.0, 2.0, 0.0, 7.0), k(-14.0, 38.0, 34.0, 4.0), k(-3.0, 0.0, -10.0, 74.0), k(3.0, 0.0, 0.0, 66.0), hit(13.0, 16.0, 0.0, 26.0), k(27.0, 2.0, 0.0, 7.0)]),
    Dial(HEAT, &[still(-40.0), to(-3.0, 2.4), to(6.0, 2.0), still(27.0)]),
];

/// 두 주먹을 머리 위로 들고 있다가 `RAIN`의 박자마다 맞부딪친다.
const RAISE: &[Track] = &[
    Shift("Hips", &[still(0.0), k(10.0, 0.0, -0.3, 0.0), k(28.0, 0.0, 0.0, 0.0)]),
    Turn("Chest", &[still(0.0), to(10.0, -16.0), to(28.0, 10.0)]),
    Turn("Head", &[still(0.0), to(28.0, 14.0)]),
    Turn("Arm*", &[k(0.0, 2.0, 0.0, 7.0), k(10.0, -20.0, 0.0, 14.0), k(28.0, 158.0, 0.0, 4.0)]),
    Dial(HEAT, &[still(0.0), to(28.0, 1.3)]),
];

/// 건너가며 주먹을 옆으로 펴고 돈다.
const WHIRL: &[Track] = &[Turn("Arm*", &[k(0.0, 0.0, 0.0, 84.0)]), Turn("Fore*", &[k(0.0, 0.0, 0.0, 8.0)]), Turn("Head", &[to(0.0, -8.0)]), Dial(HEAT, &[to(0.0, 0.8)])];

/// 0에 두 주먹을 내리쳐 물결을 보낸다.
const CHOP: &[Track] = &[
    Shift("Hips", &[still(-34.0), k(-10.0, 0.0, 0.25, 0.0), hit(0.0, 0.0, -0.3, 0.0), still(26.0)]),
    Turn("Chest", &[still(-34.0), to(-10.0, 18.0), hit(0.0, -28.0, 0.0, 0.0), to(26.0, -6.0)]),
    Turn("Arm*", &[k(-34.0, 20.0, 0.0, 50.0), k(-10.0, 164.0, 0.0, 6.0), hit(0.0, 44.0, 0.0, 4.0), k(8.0, 40.0, 0.0, 6.0), k(26.0, 20.0, 0.0, 50.0)]),
    Dial(HEAT, &[to(-34.0, 0.6), to(-10.0, 2.0), hit(0.0, 2.6, 0.0, 0.0), to(26.0, 0.6)]),
];

/// 90틱마다 되풀이한다. 70에 가슴 앞에 모은 주먹을 벌려 파편을 뿌린다.
const FLING: &[Track] = &[
    Shift("Hips", &[still(42.0), k(62.0, 0.0, -0.22, 0.0), hit(70.0, 0.0, 0.04, 0.0), still(88.0)]),
    Turn("Chest", &[still(42.0), to(62.0, -16.0), hit(70.0, 14.0, 0.0, 0.0), still(88.0)]),
    Turn("Arm*", &[k(42.0, 2.0, 0.0, 7.0), k(62.0, 62.0, 40.0, 0.0), hit(70.0, 52.0, -42.0, 8.0), k(88.0, 2.0, 0.0, 7.0)]),
    Dial(HEAT, &[still(42.0), to(62.0, 1.6), hit(70.0, 2.2, 0.0, 0.0), still(88.0)]),
];

/// 20에 오른쪽 주먹을 바닥에 박아 덫을 심는다.
const STAB: &[Track] = &[
    Shift("Hips", &[still(0.0), k(12.0, 0.0, 0.05, 0.0), hit(20.0, 0.0, -0.34, 0.0), k(34.0, 0.0, -0.3, 0.0), still(56.0)]),
    Turn("Chest", &[still(0.0), k(12.0, 12.0, -16.0, 0.0), hit(20.0, -24.0, 20.0, 0.0), k(34.0, -22.0, 18.0, 0.0), still(56.0)]),
    Turn("ArmR", &[k(0.0, 2.0, 0.0, 7.0), k(12.0, 142.0, 0.0, 10.0), hit(20.0, 46.0, 0.0, 0.0), k(34.0, 44.0, 0.0, 0.0), k(56.0, 2.0, 0.0, 7.0)]),
    Turn("ArmL", &[k(0.0, 2.0, 0.0, -7.0), k(20.0, -24.0, 0.0, -24.0), k(34.0, -22.0, 0.0, -24.0), k(56.0, 2.0, 0.0, -7.0)]),
    Dial(HEAT, &[still(0.0), to(12.0, 1.0), hit(20.0, 2.0, 0.0, 0.0), still(56.0)]),
];

/// 0에 광선이 켜진다. 핵을 감싸 빛을 모으다가 -36에 자리를 굳히고, 켜질 때 가슴을 열어젖힌다.
const AIM: &[Track] = &[
    Shift("Hips", &[still(-78.0), k(-36.0, 0.0, -0.28, 0.08), k(-6.0, 0.0, -0.36, 0.14), hit(0.0, 0.0, -0.2, -0.06), k(40.0, 0.0, -0.2, 0.0), still(62.0)]),
    Turn("Chest", &[still(-78.0), to(-36.0, -14.0), to(-6.0, -20.0), hit(0.0, 20.0, 0.0, 0.0), to(40.0, 16.0), still(62.0)]),
    Turn("Head", &[still(-78.0), to(-36.0, 8.0), to(-6.0, 12.0), hit(0.0, -12.0, 0.0, 0.0), to(40.0, -10.0), still(62.0)]),
    Turn("Arm*", &[k(-78.0, 2.0, 0.0, 7.0), k(-36.0, 46.0, 22.0, 14.0), k(-6.0, 50.0, 30.0, 10.0), hit(0.0, -8.0, -34.0, 48.0), k(40.0, -4.0, -30.0, 42.0), k(62.0, 2.0, 0.0, 7.0)]),
    Dial(HEAT, &[still(-78.0), to(-36.0, 1.2), to(-6.0, 2.2), hit(0.0, 3.2, 0.0, 0.0), to(40.0, 2.6), still(62.0)]),
];

/// 0에 격자가 켜진다. `ACROSS`는 두 주먹을 옆으로, `ALONG`은 앞뒤로 뻗어 빛줄기의 방향을 가리킨다.
const LATTICE: &[Track] = &[
    Shift("Hips", &[still(-52.0), k(-12.0, 0.0, -0.3, 0.0), hit(0.0, 0.0, -0.1, 0.0), k(20.0, 0.0, -0.1, 0.0), still(34.0)]),
    Turn("Chest", &[still(-52.0), to(-12.0, -12.0), hit(0.0, 6.0, 0.0, 0.0), still(34.0)]),
    Dial(HEAT, &[still(-52.0), to(-12.0, 1.8), hit(0.0, 2.6, 0.0, 0.0), still(34.0)]),
];
const ACROSS: &[Track] = &[Turn("Arm*", &[k(-52.0, 2.0, 0.0, 7.0), k(-34.0, 0.0, 0.0, 78.0), k(-12.0, 0.0, 0.0, 70.0), hit(0.0, 0.0, 0.0, 90.0), k(20.0, 0.0, 0.0, 88.0), k(34.0, 2.0, 0.0, 7.0)])];
const ALONG: &[Track] = &[
    Turn("ArmR", &[k(-52.0, 2.0, 0.0, 7.0), k(-34.0, 76.0, 0.0, 0.0), k(-12.0, 68.0, 0.0, 0.0), hit(0.0, 90.0, 0.0, 0.0), k(20.0, 88.0, 0.0, 0.0), k(34.0, 2.0, 0.0, 7.0)]),
    Turn("ArmL", &[k(-52.0, 2.0, 0.0, -7.0), k(-34.0, -66.0, 0.0, 0.0), k(-12.0, -58.0, 0.0, 0.0), hit(0.0, -80.0, 0.0, 0.0), k(20.0, -78.0, 0.0, 0.0), k(34.0, 2.0, 0.0, -7.0)]),
];

/// 0에 두 주먹으로 바닥을 치면 창이 솟는다.
const LIFT: &[Track] = &[
    Shift("Hips", &[still(-50.0), k(-14.0, 0.0, 0.06, 0.0), hit(0.0, 0.0, -0.42, 0.0)]),
    Turn("Chest", &[still(-50.0), to(-14.0, 18.0), hit(0.0, -30.0, 0.0, 0.0)]),
    Turn("Head", &[still(-50.0), to(-14.0, 10.0), to(0.0, 22.0)]),
    Turn("Arm*", &[k(-50.0, 2.0, 0.0, 7.0), k(-14.0, 156.0, 0.0, 12.0), hit(0.0, 52.0, 0.0, 16.0)]),
    Dial(HEAT, &[still(-50.0), to(-14.0, 1.4), hit(0.0, 2.2, 0.0, 0.0)]),
];

/// 0에 도는 빛이 켜진다. 다리는 디딘 채 허리 위만 돈다.
const SPREAD: &[Track] = &[
    Shift("Hips", &[still(-66.0), k(-14.0, 0.0, -0.36, 0.0), hit(0.0, 0.0, -0.12, 0.0)]),
    Turn("Arm*", &[k(-66.0, 2.0, 0.0, 7.0), k(-14.0, 60.0, 36.0, 0.0), hit(0.0, 0.0, 0.0, 86.0)]),
    Dial(HEAT, &[still(-66.0), to(-14.0, 1.8), hit(0.0, 2.8, 0.0, 0.0)]),
];

/// 한쪽 무릎이 꺾여 주먹을 짚고 버틴다.
const SLUMP: &[Track] = &[
    Shift("Hips", &[k(0.0, 0.0, -0.62, 0.0)]),
    Turn("Hips", &[k(0.0, -6.0, 0.0, 6.0)]),
    Turn("Chest", &[k(0.0, -26.0, 0.0, 8.0)]),
    Turn("Head", &[k(0.0, 10.0, 0.0, 10.0)]),
    Turn("Arm*", &[k(0.0, 50.0, 0.0, 30.0)]),
    Shift("FootR", &[k(0.0, 0.1, 0.0, -0.25)]),
    Shift("FootL", &[k(0.0, -0.1, 0.0, 0.25)]),
    Dial(HEAT, &[to(0.0, -0.5)]),
];

/// `Moves::spin`의 뜻. 가짜와 똑같이 출렁임 없이 그리는 정도.
const HUSH: usize = 1;

/// 가짜는 남은 체력을 비율로만 안다.
fn real(b: &Boss) -> bool {
    b.max > 1.0
}

/// 왕관의 빛이 꺼져 진짜가 가짜 틈에 숨은 때.
fn hidden(b: &Boss) -> bool {
    real(b) && b.act == act::TRICK && !tell(b) && b.dazed == 0 && b.hp > 0.0
}

/// 0과 1 사이. `from`에서 `to`까지 부드럽게 오른다.
fn ramp(from: f32, to: f32, t: f32) -> f32 {
    let x = ((t - from) / (to - from)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// `first`부터 `every`틱마다 `count`번 치는 동작이 힘을 모은 정도. 치는 틱에 0으로 풀린다.
fn coil(t: f32, first: f32, every: f32, count: f32) -> f32 {
    let beat = (t - first) / every + 1.0;
    if beat <= 0.0 || beat >= count {
        return 0.0;
    }
    let left = ((beat.fract() - 0.6) / 0.4).max(0.0);
    ramp(0.0, 0.6, beat.fract()) * (1.0 - left * left)
}

/// 몸이 디디는 법.
struct Stand {
    /// 규칙의 몸이 제 높이보다 떠 있는 만큼.
    high: f32,
    /// 다리를 풀고 떠 있는 정도.
    loft: f32,
    /// 두 발과 몸이 함께 향한 쪽. 규칙의 `facing`에서 잰 각도(도)다.
    base: f32,
    /// 덩어리로 흩어진 정도. 뼈의 차례를 받는다.
    apart: [f32; 2],
}

/// 흩어질 때 가는 쪽. 아래에서 위로 맞춰지는 차례다.
const PIECES: [(&str, Vec3); 7] = [
    ("Foot*", Vec3::new(0.7, 0.1, -0.4)),
    ("Shin*", Vec3::new(0.5, 0.2, 0.5)),
    ("Thigh*", Vec3::new(0.5, 0.0, -0.6)),
    ("Chest", Vec3::new(0.0, 0.6, 0.3)),
    ("Arm*", Vec3::new(0.7, 0.2, 0.3)),
    ("Fore*", Vec3::new(0.6, 0.3, -0.5)),
    ("Head", Vec3::new(0.0, 0.7, -0.4)),
];

impl Stand {
    fn settle(&self, h: &mut Hands, c: f32, step: f32) {
        let lead = h.turned("Hips");
        let base = Quat::from_rotation_y(self.base.to_radians());
        let i = lead.inverse() * base * lead;
        turn(h, "Hips", i);
        let mut loose = h.pose.clone();
        if self.loft < 1.0 {
            // 디딘 발은 몸이 기울고 떠올라도 바닥에 남는다. 몸을 돌리면 번갈아 발을 뗀다.
            h.shift("Hips", 0.0, -self.high, 0.0);
            for (end, side, beat) in [("R", 1.0f32, 0.0), ("L", -1.0, 0.5)] {
                let foot = format!("Foot{end}");
                let sole = SOLE * Vec3::new(side, 1.0, 1.0);
                let go = h.moved(&foot);
                h.shift(&foot, -go.x, -go.y, -go.z);
                let lift = ((c * 2.6 + beat) * TAU).sin().max(0.0) * 0.16 * step;
                let to = base * (sole + go.with_y(0.0)) + Vec3::Y * (go.y.max(0.0) + lift - self.high);
                turn(h, &foot, base);
                h.plant(&foot, sole, to - sole, 1.0);
                bend(h, end, side);
            }
            if self.loft > 0.0 {
                std::mem::swap(&mut h.pose, &mut loose);
                drift(h, c);
                h.pose = loose.mix(&h.pose, self.loft);
            }
        } else {
            drift(h, c);
        }
        for (i, (bone, way)) in PIECES.iter().enumerate() {
            // 사라질 때는 함께 터지고, 맞춰질 때는 발부터 차례로 붙는다.
            let far = self.apart[0].max(1.0 - ramp(i as f32 * 1.1, 8.0 + i as f32 * 1.1, self.apart[1]));
            if far > 0.0 {
                let way = *way * far;
                h.shift(bone, way.x, way.y, way.z);
                h.turn(bone, way.z * 50.0, way.x * 40.0, way.y * 30.0);
            }
        }
    }
}

/// 떠오르면 다리의 덩어리가 서로 떨어져 몸 밑에 떠 있다.
fn drift(h: &mut Hands, c: f32) {
    for (i, (bone, x, y, z)) in [("Thigh*", 0.10, -0.08, -0.05), ("Shin*", 0.05, -0.16, 0.10), ("Foot*", 0.08, -0.30, 0.02)].into_iter().enumerate() {
        let bob = (c * 2.2 - i as f32 * 0.9).sin() * 0.05;
        h.shift(bone, x, y + bob, z);
        h.turn(bone, 10.0 - i as f32 * 12.0, 0.0, -3.0);
    }
}

/// 골반과 디딘 발 사이에서 무릎을 앞으로 굽힌다. 다리가 닿지 않으면 덩어리 사이가 벌어진다.
fn bend(h: &mut Hands, end: &str, side: f32) {
    let [thigh, shin, foot] = ["Thigh", "Shin", "Foot"].map(|part| format!("{part}{end}"));
    let (upper, lower) = (THIGH * Vec3::new(side, 1.0, 1.0), SHIN * Vec3::new(side, 1.0, 1.0));
    let (hip, ankle) = (h.place(&thigh).inverse(), h.place(&foot));
    let to = hip.transform_point3(ankle.w_axis.truncate());
    let (a, b) = (upper.length(), lower.length());
    let gap = (to.length() - (a + b) * 0.999).max(0.0);
    let far = (to.length() - gap).max(0.2);
    let way = to.normalize_or(Vec3::NEG_Y);
    let ahead = hip.transform_vector3(-ankle.z_axis.truncate()).normalize_or(Vec3::NEG_Z).reject_from_normalized(way).normalize_or(Vec3::NEG_Z);
    let along = ((a * a - b * b + far * far) / (2.0 * far)).clamp(-a, a);
    let knee = way * along + ahead * (a * a - along * along).max(0.0).sqrt();
    let first = Quat::from_rotation_arc(upper / a, knee / a);
    let second = Quat::from_rotation_arc(lower / b, (way * far - knee).normalize_or(Vec3::NEG_Y));
    turn(h, &thigh, first);
    turn(h, &shin, first.inverse() * second);
    let slip = first.inverse() * way * gap * 0.5;
    h.shift(&shin, slip.x, slip.y, slip.z);
}

fn turn(h: &mut Hands, bone: &str, by: Quat) {
    let (x, y, z) = by.to_euler(EulerRot::XYZ);
    h.turn(bone, x.to_degrees(), y.to_degrees(), z.to_degrees());
}

/// 무거운 숨. 가슴이 오르내리면 두 주먹이 늦게 따라온다.
fn idle(h: &mut Hands, c: f32, weight: f32) {
    let w = weight;
    h.shift("Hips", 0.0, ((c * 1.5).sin() * 0.03 - 0.05) * w, 0.0);
    h.turn("Chest", (c * 1.5 - 0.4).sin() * 2.0 * w, (c * 0.7).sin() * 4.0 * w, (c * 0.75).sin() * 1.5 * w);
    h.turn("Head", (c * 1.5 - 1.0).sin() * 2.5 * w, (c * 0.7 - 0.8).sin() * 9.0 * w, 0.0);
    h.turn("Arm*", (c * 1.5 - 0.9).sin() * 2.5 * w, 0.0, (c * 1.5 - 0.6).sin() * 2.0 * w);
    // 눈동자는 머무르다 홱 옮겨 간다.
    h.turn("Eye", 0.0, ((c * 0.9).sin() * 5.0).clamp(-1.0, 1.0) * 9.0 * w, 0.0);
}

pub fn pose(b: &Boss, m: &Moves, h: &mut Hands) {
    // 속임수에서는 진짜와 가짜의 숨까지 같게 규칙의 틱으로 센다.
    let c = if b.act == act::TRICK && b.hp > 0.0 && (b.dazed == 0 || !real(b)) { (b.ticks + b.dazed) as f32 * DT } else { m.clock };
    let hush = if hidden(b) { 1.0 } else if b.dazed > 0 { (m.spin[HUSH] - 0.1).max(0.0) } else { 0.0 };
    h.rates[HUSH] = (hush - m.spin[HUSH]) / DT;
    let high = b.pos.y - b.home.y;
    let mut stand = Stand { high, loft: ramp(0.4, 1.4, high), base: 0.0, apart: [0.0, 99.0] };
    strike(b, m, h, &mut stand, c);
    // 핵은 늘 뛰고, 파편은 어깨 위를 맴돈다.
    let beat = 1.0 + ((c * 3.0).sin().max(0.0).powi(4) * 0.10) + h.pose.dials[HEAT].max(0.0) * 0.08;
    h.size("Core", beat, beat, beat);
    h.turn("Core", 0.0, c * 40.0, 0.0);
    h.shift("Core", 0.0, (c * 1.8).sin() * 0.03, 0.0);
    for (i, bone) in ["Shard1", "Shard2", "Shard3"].into_iter().enumerate() {
        let turn = c * 0.9 + i as f32 * 2.1;
        h.shift(bone, turn.sin() * 0.10, (turn * 1.7).sin() * 0.09, turn.cos() * 0.10);
        h.turn(bone, 0.0, c * 50.0, 0.0);
    }
    // 이따금 눈을 깜박인다. 화가 나면 눈꺼풀이 내려와 눈매가 사나워진다.
    let shut = ramp(0.1, 0.0, (c % 3.9 - 0.1).abs()).max(if b.dazed > 0 && real(b) { 0.55 } else { 0.0 });
    let angry = if b.rage() && b.hp > 0.0 { 14.0 } else { 0.0 };
    h.turn("Lid", (OPEN - angry) * (1.0 - shut), 0.0, 0.0);
    let step = if matches!(b.act, act::DANCE | act::CAROUSEL) || m.talk || b.hp <= 0.0 { 0.0 } else { (m.turn.abs() / 2.0).min(1.0) };
    stand.settle(h, c, step);
}

fn strike(b: &Boss, m: &Moves, h: &mut Hands, stand: &mut Stand, c: f32) {
    let t = b.ticks as f32;
    let n = b.level as usize - 1;
    if m.guest && m.talk {
        // 마당에 온 뒤로는 두 주먹을 땅에 두고 조용히 서 있다.
        h.play(REST, 0.0, 1.0);
        return idle(h, c, 0.7);
    }
    if m.guest {
        // 커다란 주먹을 조심조심 흔든다.
        h.play(REST, 0.0, 1.0);
        idle(h, c, 1.0);
        h.turn("ArmL", 0.0, 0.0, -72.0);
        h.turn("ForeL", 0.0, 0.0, -84.0 + (c * 4.0).sin() * 14.0);
        h.turn("Chest", 0.0, 0.0, 5.0);
        h.turn("Head", 0.0, 0.0, (c * 2.0).sin() * 7.0);
        return;
    }
    if b.hp <= 0.0 {
        // 왕관이 벗겨진 이마를 숙이고, 두 주먹을 바닥에 내려놓은 채 주저앉는다. 공중에서 졌으면 내려온다.
        stand.loft *= 1.0 - ramp(0.0, 0.6, m.since);
        let sob = (c * 5.0).sin() * (c * 1.2).sin().max(0.0);
        h.shift("Hips", 0.0, -0.66, 0.0);
        h.turn("Chest", -14.0 + sob * 2.0, 0.0, 0.0);
        h.turn("Head", -2.0 + sob * 2.5, (c * 0.8).sin() * 9.0, 6.0);
        h.turn("Eye", -14.0, 0.0, 0.0);
        h.turn("Arm*", 40.0, 0.0, 18.0);
        h.shift("Foot*", 0.12, 0.0, -0.3);
        h.pose.dials[HEAT] = -0.3;
        return;
    }
    if b.dazed > 0 && real(b) {
        h.play(SLUMP, 0.0, 1.0);
        let roll = c * 3.2;
        h.turn("Chest", 0.0, 0.0, roll.cos() * 4.0);
        h.turn("Head", roll.sin() * 8.0, 0.0, roll.cos() * 12.0);
        h.turn("Eye", roll.sin() * 18.0, roll.cos() * 18.0, 0.0);
        return;
    }
    if m.talk {
        // 큰 주먹에 쥔 조그만 손거울을 얼굴 곁에 들고, 거울과 상대를 번갈아 흘끔거린다.
        h.play(REST, 0.0, 1.0);
        idle(h, c, 0.7);
        h.turn("Chest", -6.0, 0.0, 0.0);
        h.turn("Head", (c * 4.4).sin() * 2.0, -8.0 + (c * 0.8).sin() * 7.0, -6.0 + (c * 1.6).sin() * 4.0);
        h.turn("ArmR", 14.0, -14.0, 0.0);
        h.turn("ForeR", 66.0, 0.0, 0.0);
        h.turn("ArmL", 12.0, -10.0, 4.0);
        h.turn("Eye", 0.0, -20.0 * ramp(-0.3, 0.3, (c * 0.9).sin()), 0.0);
        h.pose.dials[GLASS] = ramp(0.0, 0.4, m.since);
        return;
    }
    // 맞으면 덩어리 사이가 흔들려 벌어진다.
    stand.apart[0] = m.flinch * 0.09;
    h.turn("Chest", m.flinch * 7.0, 0.0, m.flinch * -3.0);
    h.turn("Head", m.flinch * 9.0, 0.0, 0.0);

    match b.act {
        act::VANISH if b.awake => {
            let u = t - blink(b) as f32;
            idle(h, c, 1.0 - ramp(-38.0, -28.0, u) + ramp(18.0, 28.0, u));
            h.play(VANISH, u, 1.0);
            let small = if u < 0.0 { 1.0 - ramp(-7.0, 0.0, u) } else { ramp(-1.0, 6.0, u) }.max(0.02);
            h.size("Hips", small, small, small);
            stand.apart = if u < 0.0 { [ramp(-16.0, -4.0, u), 99.0] } else { [0.0, u] };
        }
        act::PETALS if b.level == 1 => {
            let over = ramp(146.0, 168.0, t);
            // 50부터 140까지 10틱마다 한 조각. 나가는 쪽은 80과 120에 바뀐다. 1이 오른쪽이다.
            let side = ramp(71.0, 80.0, t) * 2.0 - 1.0 - ramp(111.0, 120.0, t) * 2.0;
            let on = ramp(20.0, 44.0, t) * (1.0 - over);
            let pull = coil(t, 60.0, 10.0, 9.0) * on;
            h.play(REST, 0.0, 1.0);
            idle(h, c, 1.0 - on);
            h.shift("Hips", 0.0, -0.2 * on, 0.0);
            h.turn("Chest", -8.0 * on, side * -24.0 * on + side * -10.0 * pull, 0.0);
            h.turn("Head", 0.0, side * 18.0 * on, 0.0);
            for (arm, mirror) in [("ArmR", 1.0), ("ArmL", -1.0)] {
                let share = (side * mirror + 1.0) / 2.0;
                h.turn(arm, (62.0 * share - 14.0 * (1.0 - share)) * on, mirror * (28.0 * on - 60.0 * pull) * share, mirror * 10.0 * on * (1.0 - share));
            }
            h.pose.dials[HEAT] = (0.8 + pull * 0.9) * on;
        }
        act::PETALS if b.level == 2 => {
            // 30부터 14틱마다 14장이 `beat`이 짝수면 서쪽 끝, 홀수면 동쪽 끝에서 내려온다. 띠는 26틱의 사인으로 남북을 오간다.
            let west = if b.beat.is_multiple_of(2) { 1.0 } else { -1.0 };
            let on = ramp(4.0, 26.0, t) * (1.0 - ramp(216.0, 244.0, t));
            stand.base = 180.0 - west * 46.0 - m.yaw.to_degrees();
            h.play(REST, 0.0, 1.0);
            idle(h, c, 1.0 - on);
            let wave = ((t - 30.0) / 26.0).sin() * on;
            let pull = coil(t, 30.0, 14.0, 14.0) * on;
            h.turn("Chest", (pull * 14.0 - 6.0) * on, west * wave * 20.0, 0.0);
            h.turn("Arm*", 92.0 * on + pull * 42.0, 0.0, 6.0 * on);
            h.shift("Hips", 0.0, pull * 0.1 - 0.2 * on, 0.0);
            h.pose.dials[HEAT] = (0.6 + pull) * on;
        }
        act::PETALS => {
            // 15부터 60까지 동쪽에서 서쪽으로 열 장을 띄우고, 75부터 14틱마다 띄운 차례대로 내리꽂는다.
            let on = 1.0 - ramp(206.0, 230.0, t);
            stand.base = 180.0 - m.yaw.to_degrees();
            let (hung, dive) = (ramp(12.0, 60.0, t), ((t - 75.0) / 126.0).clamp(0.0, 1.0));
            let lean = (ramp(4.0, 14.0, t) * (1.0 - 2.0 * hung) + ramp(60.0, 72.0, t) * (2.0 - 2.0 * dive)) * on;
            h.play(REST, 0.0, 1.0);
            idle(h, c, 1.0 - on);
            // 파편이 있는 쪽 주먹으로 내리친다.
            let near = ramp(0.4, 0.6, dive);
            let (raise, down) = (ramp(2.0, 22.0, t) * on, ramp(61.0, 75.0, t) * on);
            let pull = coil(t, 75.0, 14.0, 10.0) * on;
            for (arm, mirror, share) in [("ArmR", 1.0, near), ("ArmL", -1.0, 1.0 - near)] {
                let low = (down - pull).max(0.0) * share;
                h.turn(arm, 146.0 * raise - 92.0 * low, 0.0, mirror * 12.0 * raise);
            }
            h.turn("Chest", 8.0 * raise + (pull - down) * 18.0, 0.0, lean * 8.0);
            h.turn("Head", 8.0 * raise, 0.0, lean * 6.0);
            h.shift("Hips", 0.0, -0.1 * raise + (pull - down) * 0.16, 0.0);
            h.pose.dials[HEAT] = raise * 0.8 + pull;
        }
        act::RAIN => {
            // 규칙이 몸을 1m 띄우니 발도 뜬다. 바닥에 세우면 맞지 않는 자리에 몸이 보인다.
            stand.loft = ramp(0.2, 0.7, stand.high);
            let (every, count) = RAIN[n];
            let done = 30.0 + every * count;
            let up = 1.0 - ramp(done + 4.0, done + 28.0, t);
            h.play(REST, 0.0, 1.0 - up);
            h.play(RAISE, t, up);
            idle(h, c, 1.0 - up);
            // 30부터 한 박자씩 맞부딪친다. 첫 비는 한 박자 뒤에 온다.
            let beat = ((t - 30.0) / every).clamp(0.0, count);
            let open = (beat.fract() * std::f32::consts::PI).sin() * up;
            h.turn("Arm*", 0.0, 0.0, open * 24.0 - 10.0 * ramp(24.0, 30.0, t) * up);
            h.shift("Hips", 0.0, open * 0.06 - 0.12 * up, 0.0);
            h.pose.dials[HEAT] += (1.0 - open) * 0.6 * up;
        }
        act::DANCE => {
            let (long, passes) = PASS[n];
            let pass = ((t - 30.0) / long).floor().clamp(0.0, passes - 1.0);
            let s = t - 30.0 - pass * long;
            // 이번에 서는 쪽. 남쪽이면 1이다. `side()`와 같다.
            let side = if (b.round / 2 + pass as u32).is_multiple_of(2) { 1.0 } else { -1.0 };
            // 건너가며 팽이처럼 한 바퀴 반을 돌고, 물결을 보낼 때는 멎어서 무대 안쪽을 본다.
            let from = if pass == 0.0 { -30.0 } else { 0.0 };
            let go = ramp(from, from + 14.0, s) * (1.0 - ramp(48.0, 66.0, s));
            // 무대 안쪽을 보되 화면 쪽으로 22도 튼다.
            let eye = front(b).x;
            stand.base = 90.0 - side * 90.0 - eye * side * 22.0 - side * eye * 496.0 * (1.0 - ramp(from, 56.0, s)) - m.yaw.to_degrees();
            h.turn("Hips", side * 8.0 * go, 0.0, 0.0);
            let swing = ramp(50.0, 64.0, s) * (1.0 - ramp(long - 10.0, long, s));
            h.play(WHIRL, 0.0, 1.0 - swing);
            h.play(CHOP, s - if b.level > 1 && s >= (WAVE.0 + WAVE.1) / 2.0 { WAVE.1 } else { WAVE.0 }, swing);
        }
        act::TRICK => {
            // 진짜가 비틀거리면 가짜는 멈칫하고 가만히 선다. 가짜의 `dazed`는 `double`이 정한다.
            let on = ramp(0.0, 16.0, t) * (1.0 - ramp(0.0, 16.0, b.dazed as f32));
            // 자리를 바꾸는 동안에는 어깨만 들썩이고, 다 바꾼 때부터 파편을 뿌린다.
            let s = settled(b).map_or(0.0, |t| (t % 90) as f32);
            h.play(REST, 0.0, 1.0 - on);
            h.play(FLING, s, on);
            let giggle = on * (1.0 - ramp(36.0, 44.0, s) + ramp(84.0, 90.0, s));
            h.shift("Chest", 0.0, (c * 17.0).sin().abs() * 0.035 * giggle, 0.0);
            h.turn("Head", (c * 17.0).sin() * 2.5 * giggle, 0.0, 0.0);
            if settled(b).is_none() && t > SHOW {
                // 셋이 함께 주먹으로 몸을 감싸고 뛴다. 누가 어디로 가는지는 몸짓에 드러나지 않는다.
                let (long, every) = SWAP[n];
                let hop = (((t - SHOW) % every / long).min(1.0) * std::f32::consts::PI).sin() * on;
                h.turn("Arm*", hop * 34.0, hop * 30.0, 0.0);
                h.turn("Chest", hop * -12.0, 0.0, 0.0);
            }
            idle(h, c, 1.0 - on);
        }
        act::BUDS => {
            let (every, count) = BUD[n];
            h.play(STAB, if t < every * count { t % every } else { 0.0 }, 1.0);
            idle(h, c, 0.5);
        }
        act::BEAM => {
            let (first, every, wait) = SHOT;
            let u = if t < first || t >= first + every * SHOTS[n] { -wait } else { (t - first) % every - wait };
            h.play(AIM, u, 1.0);
            // 빛이 나가는 동안 온몸의 덩어리가 떨린다.
            let live = ramp(0.0, 4.0, u) * (1.0 - ramp(36.0, 44.0, u));
            h.turn("Arm*", (c * 43.0).sin() * 1.4 * live, 0.0, (c * 37.0).sin() * 1.4 * live);
            stand.apart[0] += live * (0.09 + (c * 31.0).sin() * 0.02);
            idle(h, c, 1.0 - ramp(-78.0, -62.0, u) + ramp(46.0, 62.0, u));
        }
        act::PRISM => {
            let (count, wait) = GRID[n];
            let every = wait + 34.0;
            let wave = ((t - 10.0) / every).floor();
            let u = if wave < 0.0 || wave >= count { -wait } else { t - 10.0 - wave * every - wait };
            stand.base = 180.0 - m.yaw.to_degrees();
            h.play(LATTICE, u, 1.0);
            // 가로와 세로는 `beat`의 짝홀에서 시작해 번갈아 온다.
            let across = (wave.max(0.0) as u32).is_multiple_of(2) == b.beat.is_multiple_of(2);
            h.play(if across { ACROSS } else { ALONG }, u, 1.0);
            idle(h, c, if wave >= count { ramp(0.0, 20.0, t - 10.0 - every * count) } else { 0.0 });
        }
        act::SPEAR => {
            let every = ROW[n];
            let (first, last) = (60.0 + every, 60.0 + every * ROWS);
            let over = ramp(last + 8.0, last + 30.0, t);
            // 창이 먼저 솟는 쪽에서 나중에 솟는 쪽으로 몸을 돌린다. 센 창은 양쪽에서 온다.
            let west = if b.level == 3 { 0.0 } else if b.beat.is_multiple_of(2) { 1.0 } else { -1.0 };
            stand.base = 180.0 + west * 44.0 * (2.0 * ((t - first) / (last - first)).clamp(0.0, 1.0) - 1.0) - m.yaw.to_degrees();
            h.play(REST, 0.0, over);
            h.play(LIFT, t - first, 1.0 - over);
            // 줄마다 두 주먹을 들었다가 다시 내리친다.
            let pull = coil(t, first + every, every, ROWS - 1.0);
            h.turn("Arm*", pull * 34.0, 0.0, 0.0);
            h.turn("Chest", pull * 14.0, 0.0, 0.0);
            h.shift("Hips", 0.0, pull * 0.18, 0.0);
            idle(h, c, over);
        }
        act::CAROUSEL => {
            let (half, end) = (LIGHT + ROUND[n] / 2.0, LIGHT + ROUND[n]);
            // 켜진 뒤 빛이 돈 틱. 빛과 같은 빠르기로 돌고, 빛이 멎으면 멎었다가 거꾸로 돈다.
            let run = |from: f32, to: f32| t.clamp(from, to) - from;
            let round = if b.level == 1 { run(LIGHT, end) } else { run(LIGHT, half) - run(half + REST_STOP, end) };
            let far = if b.level == 1 { ROUND[n] } else { ROUND[n] / 2.0 };
            let over = ramp(end, end + 24.0, t);
            stand.base = 180.0 - m.yaw.to_degrees();
            // 도는 폭의 한가운데가 화면 쪽이 되게 미리 반대로 몸을 튼다.
            let lead = far / 2.0 * ramp(LIGHT - 40.0, LIGHT - 10.0, t);
            h.turn("Chest", 0.0, (round - lead) * (SPEED * DT).to_degrees() * (1.0 - over), 0.0);
            let stop = if b.level == 1 { 0.0 } else { ramp(half, half + 12.0, t) * (1.0 - ramp(half + REST_STOP, half + REST_STOP + 8.0, t)) };
            h.play(REST, 0.0, over);
            h.play(SPREAD, t - LIGHT, 1.0 - over);
            // 멎은 동안 두 주먹을 내려 다시 힘을 모은다.
            h.turn("Arm*", 0.0, 0.0, -40.0 * stop);
            h.shift("Hips", 0.0, -0.2 * stop, 0.0);
            idle(h, c, over);
        }
        _ => {
            h.play(REST, 0.0, 1.0);
            idle(h, c, 1.0);
            if b.awake {
                // 뜻을 모르는 공격. 두 주먹을 벌려 빛을 부른다.
                let on = ramp(0.0, 16.0, t);
                h.turn("Arm*", 30.0 * on, 0.0, 30.0 * on);
                h.pose.dials[HEAT] = on;
            }
        }
    }
    // 걷지 않고 미끄러지는 만큼 앞뒤로 버틴다. 자리를 바꾸는 동안 기울면 진짜가 드러난다.
    if !matches!(b.act, act::DANCE | act::CAROUSEL | act::TRICK) {
        h.turn("Chest", (m.go.z / 7.0).clamp(-1.0, 1.0) * 8.0, 0.0, (m.go.x / 7.0).clamp(-1.0, 1.0) * -8.0);
    }
}

/// 가짜와 똑같이 그릴 때 쓰는 뼈대.
static TROUPE: LazyLock<Troupe> = LazyLock::new(Troupe::load);

/// 주먹이 바닥이나 서로를 때린 뒤 흐른 틱과, 때린 자리가 바닥인지.
fn struck(b: &Boss) -> Option<(f32, bool)> {
    let (t, n) = (b.ticks as f32, b.level as usize - 1);
    if b.dazed > 0 || b.hp <= 0.0 || !b.awake {
        return None;
    }
    let (since, ground) = match b.act {
        act::VANISH => (t - blink(b) as f32 - 13.0, true),
        act::BUDS if t < BUD[n].0 * BUD[n].1 => (t % BUD[n].0 - 20.0, true),
        act::SPEAR if t < 60.0 + ROW[n] * (ROWS + 1.0) => ((t - 60.0 - ROW[n]).min(0.0) + (t - 60.0 - ROW[n]).max(0.0) % ROW[n], true),
        act::RAIN if t < 30.0 + RAIN[n].0 * (RAIN[n].1 + 1.0) => ((t - 30.0).min(0.0) + (t - 30.0).max(0.0) % RAIN[n].0, false),
        _ => return None,
    };
    (0.0..BURST).contains(&since).then_some((since, ground))
}

pub const BURST: f32 = 22.0;

/// 부딪친 자리에서 튀는 수정 조각. 빛나지 않아서 다치는 것과 헷갈리지 않는다.
pub fn burst(out: &mut Vec<Instance>, at: Vec3, age: f32, count: u32, seed: u32) {
    let mut rig = Rig { material: CRYSTAL, ..Rig::new(out, at, Quat::IDENTITY) };
    let left = 1.0 - age / BURST;
    for i in 0..count {
        let pick = |n: u32| random(seed.wrapping_mul(97).wrapping_add(i * 13 + n));
        let around = Quat::from_rotation_y((i as f32 + pick(0)) * TAU / count as f32);
        let s = age * DT;
        let spot = around * Vec3::X * (1.5 + pick(1) * 3.5) * s + Vec3::Y * ((2.0 + pick(2) * 4.0) * s - 9.0 * s * s).max(0.0);
        let size = (0.10 + pick(3) * 0.14) * left.sqrt();
        rig.turned(if i % 6 == 0 { GoldSplinter } else { Splinter }, spot, around * Quat::from_rotation_z(age * 0.3 + pick(4) * 6.0), Vec3::new(size, size * 2.2, size), Vec3::ONE);
    }
}

pub fn draw(s: &mut Stage, b: &Boss, look: &Look, time: f32) {
    let gone = blink(b);
    let vanish = b.act == act::VANISH && b.awake && b.hp > 0.0;
    let real = real(b);
    let at = look.model.w_axis.truncate();
    let calm = |s: &mut Stage| TROUPE.still(s, &Boss { pos: at, hp: b.hp / b.max, max: 1.0, dazed: 0, ..b.clone() }, at, time);
    if hidden(b) {
        // 왕관의 빛이 꺼진 뒤에는 파편의 출렁임이나 움찔하는 몸으로도 들키지 않게, 가짜와 같은 길로 그린다.
        return calm(s);
    }
    if vanish && real && b.ticks < gone && b.dazed == 0 {
        // 나타날 자리의 바닥에 금빛 고리가 뜨고 조각이 모여든다.
        let near = b.ticks as f32 / gone as f32;
        for spot in spots(b) {
            let floor = spot.with_y(ground(b));
            fx::floor(s.out, floor + Vec3::Y * 0.06, 4.6, (hex(GOLD), 0.8), (2, near));
            fx::bulk(s.out, (Bulk::Swirl, Style::Tint(hex(GOLD))), floor + Vec3::Y * 1.6, Quat::IDENTITY, Vec3::new(3.6 - near, 3.2, 3.6 - near), 0.3 + 0.5 * near, (0, 0.0));
            let mut rig = Rig { material: CRYSTAL, ..Rig::new(s.out, floor, Quat::IDENTITY) };
            for i in 0..18 {
                let turn = Quat::from_rotation_y(i as f32 * TAU / 18.0 + time * 1.6);
                let lift = 0.3 + (i as f32 * 0.37).fract() * 2.8 * near;
                let size = 0.12 + near * 0.3 * (0.5 + random(i));
                rig.turned(if i % 5 == 0 { GoldSplinter } else { Splinter }, turn * Vec3::X * (2.5 - near * 1.5) + Vec3::Y * lift, turn * Quat::from_rotation_z(i as f32 + time * 2.0), Vec3::new(size, size * 2.0, size), Vec3::ONE);
            }
        }
    }
    let lit = b.flash > 21;
    let first = s.bones.len();
    // 밝은 돌이라 맞은 번쩍임을 그대로 받으면 줄눈까지 하얗게 날아간다.
    look.coat(s, &[Golem], if lit { glare(true) * 0.55 } else { STONE }, if lit { (GLOW, 0) } else { (PLAIN, HEWN) });
    // 지거나 들키면 왕관이 벗겨진다.
    if b.hp > 0.0 {
        // 금은 어두운 홀에서도 멀리서 읽혀야 한다.
        look.coat(s, &[GolemCrown], if lit { glare(true) } else { Vec3::splat(0.9) }, (GLOW, 0));
    }
    let heat = look.dials[HEAT];
    // 수정은 힘을 모으는 만큼 속에서 밝아지고, 지면 흐려진다.
    let glow = (1.0 + heat * 0.45).max(0.4);
    let crystal = |s: &mut Stage, shape, glow| look.coat(s, &[shape], if lit { glare(true) } else { Vec3::splat(glow) }, if lit { (GLOW, 0) } else { (CRYSTAL, FACET) });
    crystal(s, GolemCrystal, glow);
    crystal(s, GolemCore, glow * 1.2);
    // 숨어 있다가 비틀거리면, 출렁임 없던 몸에서 출렁이는 몸으로 섞어 튀지 않게 한다.
    let hush = look.spin[HUSH];
    if real && b.dazed > 0 && hush > 0.0 {
        let mut still = vec![];
        calm(&mut Stage { out: &mut vec![], bones: &mut still });
        s.bones[first..].iter_mut().zip(still).for_each(|(bone, still)| *bone = *bone * (1.0 - hush) + still * hush);
    }

    let small = look.frame("Hips").x_axis.length();
    let (core, eye, crown) = (look.spot("Core", CORE), look.spot("Eye", EYE), look.spot("Head", CROWN));
    let light = hex(AQUA).lerp(hex(GOLD), heat.clamp(0.0, 1.0));
    fx::sprite(s.out, core, (1.2 + heat * 0.6).max(0.5) * small, (light, (0.28 + heat * 0.2).max(0.08)), (0, 0.0, 0.0));
    fx::sprite(s.out, eye, 0.9 * small, (light, if b.dazed > 0 { 0.08 } else { 0.25 }), (0, 0.0, 0.0));
    if real && b.hp > 0.0 && (tell(b) || vanish && b.ticks > gone) {
        // 가짜 틈에서 멀리서도 가려낼 수 있게 진짜의 왕관만 금빛으로 타오른다.
        fx::sprite(s.out, crown + Vec3::Y * 0.2, 2.8, (hex(GOLD), 0.8 + (time * 7.0).sin() * 0.15), (0, 0.0, 0.0));
        let mut rig = Rig { material: GLOW, ..Rig::new(s.out, crown, Quat::IDENTITY) };
        for i in 0..6 {
            let around = Quat::from_rotation_y(i as f32 * TAU / 6.0 + time * 2.4);
            let size = 0.15 + (time * 5.0 + i as f32 * 2.0).sin() * 0.04;
            rig.turned(GoldSplinter, around * Vec3::X * 0.62 + Vec3::Y * ((i % 2) as f32 * 0.4 - 0.1), around, Vec3::new(size, size * 2.4, size), Vec3::ONE * 1.5);
        }
    }
    if heat > 0.9 && small > 0.5 && matches!(b.act, act::BEAM | act::CAROUSEL) {
        // 핵의 빛이 광선이 나가는 높이까지 흘러내린다.
        let foot = at.with_y(ground(b) + LOW);
        let (wide, strong) = ((heat - 0.9) * 0.22, (heat - 0.9) * 0.6);
        fx::streak(s.out, (Bulk::Beam, Style::Tint(hex(GOLD))), core, foot, wide * 0.6, (strong.min(1.0), 1.0));
        fx::sprite(s.out, foot, 1.0 + strong * 1.4, (hex(GOLD), strong), (0, 0.0, 0.0));
    }
    if let Some((age, down)) = struck(b) {
        let tips = [("ForeR", FIST), ("ForeL", FIST * Vec3::new(-1.0, 1.0, 1.0))].map(|(bone, tip)| look.spot(bone, tip));
        let seed = b.ticks - age as u32;
        if down {
            let tips: &[Vec3] = if b.act == act::BUDS { &tips[..1] } else { &tips };
            tips.iter().for_each(|tip| burst(s.out, tip.with_y(ground(b) + 0.05), age, 14, seed));
        } else {
            burst(s.out, (tips[0] + tips[1]) / 2.0, age, 12, seed);
        }
    }
    if look.dials[GLASS] > 0.05 {
        // 말하는 동안 오른쪽 주먹에 쥔 손거울. 주먹이 기울어도 거울은 서 있고 얼굴을 비춘다.
        let turn = look.model.to_scale_rotation_translation().1 * Quat::from_rotation_z((time * 1.6).sin() * 0.06) * Quat::from_rotation_y(0.35);
        Rig::new(s.out, look.spot("ForeR", GRIP), turn).turned(HandMirror, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(0.8 * look.dials[GLASS]), glare(lit));
    }
}

/// 골렘의 가짜. 왕관이 빛나지 않고 늘 화면 쪽만 본다. 건드리면 왕관이 벗겨지고 부풀다가 터진다.
pub fn double(s: &mut Stage, troupe: &Troupe, boss: Option<&Boss>, p: &Prop, at: Vec3, time: f32) {
    let Some(boss) = boss else { return };
    let ticks = p.ticks as f32;
    let first = s.out.len();
    // 진짜와 함께 맞춰져 같은 틱에 같은 몸짓을 한다. 진짜가 비틀거리면 규칙의 틱이 서므로, 맞춰지던 것은 마저 맞춰지고
    // 속임수에서는 `dazed`에 멈춘 뒤 흐른 틱을 담아 멈칫한다. 가짜는 `blink`에 1틱으로 생기고 26틱 뒤 속임수가 시작된다.
    let (now, dazed) = match boss.act {
        _ if boss.dazed == 0 => (boss.ticks, 0),
        act::VANISH => ((blink(boss) + p.ticks).saturating_sub(1), 0),
        _ => (boss.ticks, p.ticks.saturating_sub(boss.ticks + 27)),
    };
    let b = Boss { pos: at, facing: front(boss), ticks: now, dazed, flash: 0, max: 1.0, hp: if p.hp > 0.0 { boss.hp / boss.max } else { 0.0 }, ..boss.clone() };
    troupe.still(s, &b, at, time);
    let left = if p.hp > 0.0 { SWELL as f32 } else { p.life as f32 - ticks };
    let swell = 1.0 - left / SWELL as f32;
    let grown = Mat4::from_translation(at) * Mat4::from_scale(Vec3::splat(1.0 + swell * 0.45)) * Mat4::from_translation(-at);
    s.out[first..].iter_mut().for_each(|part| part.model = grown * part.model);
    if swell > 0.0 {
        fx::floor(s.out, at.with_y(ground(&b) + 0.06), 4.4, (hex(fx::DANGER), 1.0), (2, swell));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::puppet::Puppet;
    use crate::shapes::{Meshes, build};
    use sim::boss::PropKind;
    use sim::castle::Place;
    use sim::level::Level;
    use sim::{Input, World};

    /// 규칙대로 싸울 때, 금빛 왕관의 빛이 꺼진 뒤의 진짜는 같은 틱의 가짜와 똑같이 그려진다. 들킨 가짜는 왕관이 없다.
    #[test]
    fn doubles_match_the_golem() {
        let troupe = Troupe::load();
        let draw = |f: &dyn Fn(&mut Stage)| {
            let (mut out, mut bones) = (vec![], vec![]);
            f(&mut Stage { out: &mut out, bones: &mut bones });
            (out.iter().map(|i| (i.model, i.color, i.material, i.shape)).collect::<Vec<_>>(), bones)
        };
        // 7단계와 9단계에서 세기 2와 3의 속임수를 쓴다.
        for (phase, level) in [(7, 2), (9, 3)] {
            let mut w = World::new(Level::of(Place::Crystal));
            w.story = false;
            w.face_boss(phase);
            w.join(0);
            let mut puppet = Puppet::default();
            let mut seen = 0;
            for tick in 0..6000 {
                for p in w.players.iter_mut().flatten() {
                    p.invulnerable = 60;
                }
                w.step([Input::default(); 2]);
                let floor = w.level.floor.as_ref().expect("성");
                let b = floor.boss.as_ref().expect("보스");
                if tick == 0 {
                    let at = b.home.with_y(0.6) + Vec3::new(-4.0, 0.0, 4.5);
                    w.players[0].as_mut().expect("사람").pos = at;
                    continue;
                }
                puppet.tick(&troupe, Some(b), (false, false));
                if b.act != act::TRICK || tell(b) || b.level != level {
                    continue;
                }
                let time = tick as f32 * DT;
                let real = draw(&|s| puppet.draw(&troupe, s, b, 1.0, time));
                for p in floor.props.iter().filter(|p| p.kind == PropKind::Double) {
                    let fake = |p: &Prop| draw(&|s| double(s, &troupe, Some(b), p, b.pos, time));
                    assert!(real == fake(p), "세기 {level} 틱 {}", b.ticks);
                    let mut caught = p.clone();
                    (caught.hp, caught.life) = (0.0, p.ticks + SWELL);
                    let caught = fake(&caught);
                    assert!(!caught.0.iter().any(|part| part.3 == GolemCrown as u32));
                    seen += 1;
                }
            }
            assert!(seen > 100, "세기 {level}: 속임수를 {seen}번 보았다");
        }
    }

    /// 바닥을 내리치는 틱에 주먹이 바닥에 닿아 있다. 튀는 조각이 허공이나 바닥 속에서 나지 않는다.
    #[test]
    fn slams_reach_the_floor() {
        let troupe = Troupe::load();
        let bones = crate::puppet::Bones::load(crate::shapes::GOLEM, "Golem");
        let start = World::new(Level::of(Place::Crystal)).level.floor.and_then(|f| f.boss).expect("보스");
        // 지면 두 주먹을 바닥에 내려놓고 있다.
        let lost = Boss { hp: 0.0, awake: true, ..start.clone() };
        let mut skin = vec![];
        troupe.still(&mut Stage { out: &mut vec![], bones: &mut skin }, &lost, lost.pos, 1.0);
        for (fist, side) in [("ForeR", 1.0), ("ForeL", -1.0)] {
            let i = bones.names.iter().position(|n| n == fist).expect("팔");
            let high = skin[i].transform_point3(FIST * Vec3::new(side, 1.0, 1.0)).y - SOLE.y;
            assert!((-0.2..0.2).contains(&high), "진 자세 {fist}: {high:.2}");
        }
        for level in 1..=3u32 {
            let row = ROW[level as usize - 1] as u32;
            for (act, ticks, fists) in [(act::VANISH, blink(&start) + 13, &["ForeR", "ForeL"][..]), (act::BUDS, 20, &["ForeR"]), (act::SPEAR, 60 + row, &["ForeR", "ForeL"]), (act::SPEAR, 60 + row * 3, &["ForeR", "ForeL"])] {
                let b = Boss { act, level, ticks, awake: true, ..start.clone() };
                assert!(struck(&b).is_some_and(|s| s.0 == 0.0 && s.1), "{act} {ticks}");
                let mut skin = vec![];
                troupe.still(&mut Stage { out: &mut vec![], bones: &mut skin }, &b, b.pos, 1.0);
                for fist in fists {
                    let side = if fist.ends_with('L') { -1.0 } else { 1.0 };
                    let i = bones.names.iter().position(|n| n == fist).expect("팔");
                    let high = skin[i].transform_point3(FIST * Vec3::new(side, 1.0, 1.0)).y - SOLE.y;
                    assert!((-0.2..0.25).contains(&high), "동작 {act} 세기 {level} 틱 {ticks} {fist}: {high:.2}");
                }
            }
        }
    }

    /// 비를 부르는 동안 몸은 규칙이 띄운 만큼 떠 있다. 바닥에 서 있으면 보이는 몸을 쳐도 맞지 않는다.
    #[test]
    fn the_rain_lifts_the_body_with_the_rule() {
        let troupe = Troupe::load();
        let Meshes { vertices, ranges, .. } = build();
        let skin = &vertices[ranges[Golem as usize].start as usize..ranges[Golem as usize].end as usize];
        let mut w = World::new(Level::of(Place::Crystal));
        w.story = false;
        w.face_boss(10);
        w.join(0);
        let mut puppet = Puppet::default();
        for tick in 0..6000 {
            w.players.iter_mut().flatten().for_each(|p| p.invulnerable = 60);
            w.step([Input::default(); 2]);
            let b = w.level.floor.as_ref().and_then(|f| f.boss.as_ref()).expect("보스");
            puppet.tick(&troupe, Some(b), (false, false));
            if b.act != act::RAIN || b.ticks < 70 {
                continue;
            }
            let (mut out, mut bones) = (vec![], vec![]);
            puppet.draw(&troupe, &mut Stage { out: &mut out, bones: &mut bones }, b, 1.0, tick as f32 * DT);
            // 뼈대는 `b.pos`에서 잰다. 가슴이 제자리에 있으면 몸이 규칙을 따라 올라간 것이다.
            let chest = Vec3::new(0.0, 1.0, -0.4);
            let v = skin.iter().min_by(|a, b| a.position.distance(chest).total_cmp(&b.position.distance(chest))).expect("몸");
            let now: Vec3 = (0..4).map(|i| bones[usize::from(v.joints[i])].transform_point3(v.position) * (f32::from(v.weights[i]) / 255.0)).sum();
            assert!(b.pos.y - b.home.y > 0.7 && (now.y - v.position.y).abs() < 0.4, "{:.2} → {:.2}", v.position.y, now.y);
            return;
        }
        panic!("비를 부르지 않았다");
    }

    /// 자리를 바꾸는 도중에 진짜가 비틀거리기 시작해도 진짜의 몸이 튀지 않고, 가짜는 끝까지 튀지 않는다.
    /// 그 뒤에 진짜의 파편이 휙 도는 것은 엔진의 출렁임이라 보지 않는다.
    #[test]
    fn a_dazed_trick_stays_smooth() {
        let troupe = Troupe::load();
        let Meshes { vertices, ranges, .. } = build();
        let skin = &vertices[ranges[Golem as usize].start as usize..ranges[Golem as usize].end as usize];
        for when in [60, 83, 92, 105, 130, 290, 340, 360, 370] {
            let mut w = World::new(Level::of(Place::Crystal));
            w.story = false;
            w.face_boss(9);
            w.join(0);
            let mut puppet = Puppet::default();
            let mut last: Vec<Vec<Vec3>> = vec![];
            let mut seen = 0;
            for tick in 0..6000 {
                w.players.iter_mut().flatten().for_each(|p| p.invulnerable = 60);
                w.step([Input::default(); 2]);
                let b = w.level.floor.as_mut().and_then(|f| f.boss.as_mut()).expect("보스");
                if b.act == act::TRICK && b.level == 3 && b.ticks == when && b.dazed == 0 {
                    b.dazed = 70;
                }
                let floor = w.level.floor.as_ref().expect("성");
                let b = floor.boss.as_ref().expect("보스");
                puppet.tick(&troupe, Some(b), (false, false));
                if b.act != act::TRICK || b.level != 3 || tell(b) {
                    if seen > 0 {
                        break;
                    }
                    continue;
                }
                let time = tick as f32 * DT;
                let body = |f: &dyn Fn(&mut Stage)| {
                    let (mut out, mut bones) = (vec![], vec![]);
                    f(&mut Stage { out: &mut out, bones: &mut bones });
                    skin.iter().step_by(7).map(|v| (0..4).map(|i| bones[usize::from(v.joints[i])].transform_point3(v.position) * (f32::from(v.weights[i]) / 255.0)).sum()).collect::<Vec<Vec3>>()
                };
                let mut now = vec![body(&|s| puppet.draw(&troupe, s, b, 1.0, time))];
                now.extend(floor.props.iter().filter(|p| p.kind == PropKind::Double).map(|p| body(&|s| double(s, &troupe, Some(b), p, p.pos, time))));
                for (n, (now, last)) in now.iter().zip(&last).enumerate() {
                    let far = now.iter().zip(last).map(|(p, q)| p.distance(*q)).fold(0.0, f32::max);
                    assert!(far < 0.7 || n == 0 && b.dazed < 70 && b.dazed > 0, "{when}틱에 비틀거림, 몸 {n} 틱 {} 남은 {}: {far:.2}m", b.ticks, b.dazed);
                }
                seen += usize::from(b.dazed > 0);
                last = now;
            }
            assert!(seen > 60, "{when}: {seen}");
        }
    }
}
