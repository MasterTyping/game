//! 바람의 정령 팔랑의 동작과 얼굴. 모형과 뼈대는 `assets/palang.py`가 만든다.

use std::f32::consts::PI;

use glam::{Quat, Vec3};
use sim::boss::Boss;
use sim::garden::{BLOW, act};

use crate::fx::{self, Bulk, Style};
use crate::garden;
use crate::models::hex;
use crate::puppet::{Hands, Look, Moves, Stage, Sway, Track, Track::*, hit, k, pop, sample};
use crate::render::{CLEAR, EYES, GLOW, PLAIN};
use crate::shapes::Shape::*;

/// `Pose::dials`의 뜻: 감은 정도, 눈썹을 세운 정도(음수면 처진다).
const SHUT: usize = 0;
const BROW: usize = 1;

pub const SWAYS: &[Sway] = &[
    Sway { bone: "Tail1", tip: [0.0, -0.4, 0.0], stiff: 130.0, damp: 9.0, most: 26.0 },
    Sway { bone: "Tail2", tip: [0.0, -0.35, 0.05], stiff: 90.0, damp: 7.0, most: 32.0 },
    Sway { bone: "Tail3", tip: [0.0, -0.35, 0.1], stiff: 70.0, damp: 6.0, most: 40.0 },
    Sway { bone: "SkirtR", tip: [0.3, -0.4, 0.0], stiff: 110.0, damp: 9.0, most: 22.0 },
    Sway { bone: "SkirtB", tip: [0.0, -0.4, 0.3], stiff: 110.0, damp: 9.0, most: 22.0 },
    Sway { bone: "SkirtL", tip: [-0.3, -0.4, 0.0], stiff: 110.0, damp: 9.0, most: 22.0 },
    Sway { bone: "SkirtF", tip: [0.0, -0.4, -0.3], stiff: 110.0, damp: 9.0, most: 22.0 },
    Sway { bone: "Crest", tip: [0.0, 0.5, 0.15], stiff: 160.0, damp: 9.0, most: 24.0 },
    Sway { bone: "Hair1", tip: [0.0, -0.6, 0.3], stiff: 80.0, damp: 7.0, most: 34.0 },
    Sway { bone: "Hair2", tip: [0.0, -0.6, 0.12], stiff: 55.0, damp: 6.0, most: 44.0 },
    Sway { bone: "Hair3", tip: [0.0, -0.6, 0.2], stiff: 42.0, damp: 5.0, most: 52.0 },
    Sway { bone: "LockR", tip: [0.1, -0.5, 0.0], stiff: 80.0, damp: 7.0, most: 30.0 },
    Sway { bone: "CurlR", tip: [0.2, -0.4, 0.0], stiff: 55.0, damp: 6.0, most: 44.0 },
    Sway { bone: "LockL", tip: [-0.1, -0.5, 0.0], stiff: 80.0, damp: 7.0, most: 30.0 },
    Sway { bone: "CurlL", tip: [-0.2, -0.4, 0.0], stiff: 55.0, damp: 6.0, most: 44.0 },
    Sway { bone: "SashR", tip: [0.2, -0.45, 0.2], stiff: 60.0, damp: 6.0, most: 50.0 },
    Sway { bone: "BowR", tip: [0.2, -0.45, 0.2], stiff: 45.0, damp: 5.0, most: 60.0 },
    Sway { bone: "SashL", tip: [-0.2, -0.45, 0.2], stiff: 60.0, damp: 6.0, most: 50.0 },
    Sway { bone: "BowL", tip: [-0.2, -0.45, 0.2], stiff: 45.0, damp: 5.0, most: 60.0 },
];

/// 날개를 접은 자세. 망토처럼 등 뒤로 늘어뜨린다. 편 자세는 빚은 그대로다.
const FOLD: &[Track] = &[
    Turn("Wing*", &[k(0.0, 0.0, -14.0, -64.0)]),
    Turn("Tip*", &[k(0.0, 0.0, -10.0, -34.0)]),
    Turn("Plume*", &[k(0.0, 0.0, 0.0, -26.0)]),
];

/// 날개를 `open`만큼 펴고(1이면 활짝), 위로 `up`, 앞으로 `ahead`도 젖힌다. 끝마디는 뒤늦게 따라온다.
fn wings(h: &mut Hands, open: f32, [up, late]: [f32; 2], ahead: f32) {
    h.play(FOLD, 0.0, 1.0 - open);
    h.turn("Wing*", 0.0, ahead, up);
    h.turn("Tip*", 0.0, ahead * 0.5, late * 0.7);
    h.turn("Plume*", 0.0, ahead * 0.3, late * 0.6);
}

/// 초당 `rate`라디안으로 `wide`도씩 치는 날갯짓. 끝은 반 박자 늦다.
fn flap(c: f32, rate: f32, wide: f32) -> [f32; 2] {
    [(c * rate).sin() * wide, (c * rate - 0.9).sin() * wide]
}

/// 몸을 비틀어 두 팔을 뒤로 당겼다가, 30틱에 앞으로 내지른다. 40틱에 처음 자세로 돌아와 이어진다.
const FAN: &[Track] = &[
    Turn("Hips", &[k(0.0, 0.0, 0.0, 0.0), k(19.0, 10.0, 0.0, 0.0), hit(30.0, -16.0, 0.0, 0.0), k(40.0, 0.0, 0.0, 0.0)]),
    Turn("Chest", &[k(0.0, 0.0, 0.0, 0.0), k(19.0, 16.0, 0.0, 0.0), hit(30.0, -20.0, 0.0, 0.0), k(40.0, 0.0, 0.0, 0.0)]),
    Turn("Head", &[k(0.0, 0.0, 0.0, 0.0), k(19.0, -14.0, 0.0, 0.0), hit(30.0, 24.0, 0.0, 0.0), k(40.0, 0.0, 0.0, 0.0)]),
    Turn("Arm*", &[k(0.0, 0.0, 0.0, 0.0), k(19.0, 0.0, -48.0, 34.0), hit(30.0, 0.0, 62.0, 8.0), k(34.0, 0.0, 56.0, 8.0), k(40.0, 0.0, 0.0, 0.0)]),
    Turn("Fore*", &[k(0.0, 0.0, 0.0, 0.0), k(19.0, 0.0, -10.0, 40.0), hit(30.0, 0.0, 16.0, 6.0), k(40.0, 0.0, 0.0, 0.0)]),
    Turn("Hand*", &[k(0.0, 0.0, 0.0, 0.0), k(19.0, 0.0, 40.0, -30.0), hit(30.0, 0.0, -78.0, 0.0), k(34.0, 0.0, -72.0, 0.0), k(40.0, 0.0, 0.0, 0.0)]),
    Shift("Hips", &[k(0.0, 0.0, 0.0, 0.0), k(19.0, 0.0, -0.08, 0.2), hit(30.0, 0.0, 0.0, -0.35), k(40.0, 0.0, 0.0, 0.0)]),
    Dial(BROW, &[k(0.0, 0.0, 0.0, 0.0), k(20.0, 1.0, 0.0, 0.0), k(40.0, 0.2, 0.0, 0.0)]),
];

/// 한 팔을 머리 위로 휘둘러 씨앗을 뿌린다. 22틱마다 되풀이하며 11틱에 놓는다. 오른손의 동작이다.
const TOSS: &[Track] = &[
    Turn("Chest", &[k(0.0, 0.0, -20.0, 4.0), hit(11.0, -10.0, 22.0, -8.0), k(22.0, 0.0, -20.0, 4.0)]),
    Turn("Head", &[k(0.0, 12.0, 12.0, 0.0), k(11.0, 26.0, -14.0, 0.0), k(22.0, 12.0, 12.0, 0.0)]),
    Shift("Hips", &[k(0.0, 0.0, -0.1, 0.0), pop(11.0, 0.0, 0.16, 0.0), k(22.0, 0.0, -0.1, 0.0)]),
];
const TOSS_ARM: &[Track] = &[
    Turn("ArmR", &[k(0.0, 0.0, -20.0, -46.0), hit(11.0, 0.0, 20.0, 66.0), k(22.0, 0.0, -20.0, -46.0)]),
    Turn("ForeR", &[k(0.0, 0.0, 0.0, -36.0), pop(11.0, 0.0, 0.0, 22.0), k(22.0, 0.0, 0.0, -36.0)]),
];
const TOSS_LEFT: &[Track] = &[
    Turn("ArmL", &[k(0.0, 0.0, 20.0, 46.0), hit(11.0, 0.0, -20.0, -66.0), k(22.0, 0.0, 20.0, 46.0)]),
    Turn("ForeL", &[k(0.0, 0.0, 0.0, 36.0), pop(11.0, 0.0, 0.0, -22.0), k(22.0, 0.0, 0.0, 36.0)]),
];

/// 바람을 불기 전에 몸을 젖혀 숨을 모으고, 부는 동안에는 두 손을 앞으로 내밀고 버틴다. 0이 부는 때다.
const BLOWING: &[Track] = &[
    Turn("Hips", &[k(-40.0, 0.0, 0.0, 0.0), k(-6.0, 22.0, 0.0, 0.0), hit(2.0, -20.0, 0.0, 0.0), k(140.0, -20.0, 0.0, 0.0), k(165.0, 0.0, 0.0, 0.0)]),
    Turn("Chest", &[k(-40.0, 0.0, 0.0, 0.0), k(-6.0, 20.0, 0.0, 0.0), hit(2.0, -14.0, 0.0, 0.0), k(140.0, -14.0, 0.0, 0.0), k(165.0, 0.0, 0.0, 0.0)]),
    Turn("Head", &[k(-40.0, 0.0, 0.0, 0.0), k(-6.0, 14.0, 0.0, 0.0), hit(2.0, 26.0, 0.0, 0.0), k(140.0, 26.0, 0.0, 0.0), k(165.0, 0.0, 0.0, 0.0)]),
    Turn("Arm*", &[k(-40.0, 0.0, 0.0, 0.0), k(-6.0, 0.0, -40.0, 30.0), hit(2.0, 0.0, 48.0, 10.0), k(140.0, 0.0, 48.0, 10.0), k(165.0, 0.0, 0.0, 0.0)]),
    Turn("Hand*", &[k(-6.0, 0.0, 0.0, 0.0), hit(2.0, 0.0, -48.0, 0.0), k(140.0, 0.0, -48.0, 0.0), k(165.0, 0.0, 0.0, 0.0)]),
    Size("Chest", &[k(-40.0, 1.0, 1.0, 1.0), k(-6.0, 1.16, 1.1, 1.2), hit(2.0, 0.95, 0.98, 0.95), k(140.0, 0.95, 0.98, 0.95), k(165.0, 1.0, 1.0, 1.0)]),
    Dial(BROW, &[k(-40.0, 0.2, 0.0, 0.0), k(-6.0, 1.0, 0.0, 0.0), k(165.0, 0.2, 0.0, 0.0)]),
];

/// 뒤로 젖혀 두 팔을 치켜들었다가, 0틱에 창처럼 곧게 몸을 던진다.
const CHARGE: &[Track] = &[
    Turn("Hips", &[k(-36.0, 0.0, 0.0, 0.0), k(-8.0, 30.0, 0.0, 0.0), hit(2.0, -70.0, 0.0, 0.0)]),
    Turn("Tail1", &[k(-36.0, 0.0, 0.0, 0.0), k(-8.0, -36.0, 0.0, 0.0), hit(4.0, 8.0, 0.0, 0.0)]),
    Turn("Head", &[k(-36.0, 0.0, 0.0, 0.0), k(-8.0, -16.0, 0.0, 0.0), hit(2.0, 58.0, 0.0, 0.0)]),
    Turn("Arm*", &[k(-36.0, 0.0, 0.0, 0.0), k(-8.0, 0.0, -20.0, 52.0), hit(4.0, 0.0, -34.0, -18.0)]),
    Turn("Fore*", &[k(-36.0, 0.0, 0.0, 0.0), k(-8.0, 0.0, 0.0, 26.0), hit(4.0, 0.0, -22.0, 0.0)]),
    Turn("Hand*", &[k(-8.0, 0.0, 0.0, 0.0), hit(4.0, 70.0, 0.0, 0.0)]),
    Size("Hips", &[k(-36.0, 1.0, 1.0, 1.0), k(-8.0, 1.08, 0.9, 1.08), pop(6.0, 0.94, 1.1, 0.94)]),
    Dial(BROW, &[k(-36.0, 0.4, 0.0, 0.0), k(-8.0, 1.0, 0.0, 0.0)]),
];

/// 한 팔씩 앞으로 찔러 쏜다. 24틱에 두 번이다. 오른팔은 9틱, 왼팔은 21틱에 뻗는다.
const JABS: &[Track] = &[
    Turn("Chest", &[k(0.0, 0.0, -14.0, 0.0), hit(9.0, -6.0, 20.0, 0.0), k(12.0, 0.0, 14.0, 0.0), hit(21.0, -6.0, -20.0, 0.0), k(24.0, 0.0, -14.0, 0.0)]),
    Turn("Head", &[k(0.0, 6.0, 10.0, 0.0), k(9.0, 6.0, -20.0, 0.0), k(12.0, 6.0, -10.0, 0.0), k(21.0, 6.0, 20.0, 0.0), k(24.0, 6.0, 10.0, 0.0)]),
    Turn("ArmR", &[k(0.0, 0.0, -18.0, 16.0), hit(9.0, 0.0, 60.0, 4.0), k(24.0, 0.0, -18.0, 16.0)]),
    Turn("HandR", &[k(0.0, 0.0, 30.0, 0.0), hit(9.0, 0.0, -84.0, 0.0), k(24.0, 0.0, 30.0, 0.0)]),
    Dial(BROW, &[k(0.0, 1.0, 0.0, 0.0)]),
];
/// 왼팔. 오른팔보다 12틱 늦게 돌린다.
const JABS_LEFT: &[Track] = &[
    Turn("ArmL", &[k(0.0, 0.0, 18.0, -16.0), hit(9.0, 0.0, -60.0, -4.0), k(24.0, 0.0, 18.0, -16.0)]),
    Turn("HandL", &[k(0.0, 0.0, -30.0, 0.0), hit(9.0, 0.0, 84.0, 0.0), k(24.0, 0.0, -30.0, 0.0)]),
];

/// 엎드려 나는 자세. 두 팔은 뒤로 모으고 회오리가 꼬리가 된다.
const FLY: &[Track] = &[
    Turn("Hips", &[k(0.0, -58.0, 0.0, 0.0)]),
    Turn("Tail1", &[k(0.0, 14.0, 0.0, 0.0)]),
    Turn("Head", &[k(0.0, 46.0, 0.0, 0.0)]),
    Turn("Arm*", &[k(0.0, 0.0, -20.0, -46.0)]),
    Dial(BROW, &[k(0.0, 0.8, 0.0, 0.0)]),
];

/// 고개를 떨구고 두 팔을 늘어뜨린 자세.
const LIMP: &[Track] = &[
    Turn("Hips", &[k(0.0, -8.0, 0.0, 12.0)]),
    Turn("Spine", &[k(0.0, -10.0, 0.0, 0.0)]),
    Turn("Chest", &[k(0.0, -12.0, 0.0, 8.0)]),
    // 앞머리가 얼굴을 가리지 않게 고개는 옆으로 떨군다.
    Turn("Head", &[k(0.0, 16.0, 0.0, 14.0)]),
    Turn("Arm*", &[k(0.0, 0.0, 24.0, -62.0)]),
    Turn("Fore*", &[k(0.0, 0.0, 10.0, -24.0)]),
    Turn("Tail1", &[k(0.0, 16.0, 0.0, -10.0)]),
    Dial(BROW, &[k(0.0, -1.0, 0.0, 0.0)]),
];

pub fn pose(b: &Boss, m: &Moves, h: &mut Hands) {
    moves(b, m, h);
    // 눈꺼풀은 감은 채로 빚었다. 가끔 깜박인다.
    let blink = 1.0 - (m.clock % 3.4 / 0.09 - 1.0).abs();
    let shut = blink.max(h.pose.dials[SHUT]).clamp(0.0, 1.0);
    h.turn("Lid*", 86.0 * (1.0 - shut), 0.0, 0.0);
    let anger = h.pose.dials[BROW];
    h.turn("Brow*", 0.0, 0.0, anger * 20.0);
    h.shift("Brow*", 0.0, anger.max(0.0) * -0.035, 0.0);
}

fn moves(b: &Boss, m: &Moves, h: &mut Hands) {
    let t = b.ticks as f32;
    let c = m.clock;
    // 숨. 두 팔은 어깨보다 조금 처져 흔들린다.
    let breath = (c * 2.6).sin();
    h.size("Chest", 1.0 + breath * 0.012, 1.0 + breath * 0.02, 1.0 + breath * 0.012);
    h.rates[0] = 4.0;

    if m.guest {
        // 한 팔을 흔들어 반긴다.
        h.turn("ArmR", 0.0, 0.0, 48.0);
        h.turn("ForeR", 0.0, 0.0, 14.0 + (c * 6.0).sin() * 22.0);
        h.turn("ArmL", 0.0, 0.0, 14.0 + breath * 4.0);
        h.turn("Hips", 0.0, 0.0, (c * 2.0).sin() * 5.0);
        h.turn("Head", 0.0, 0.0, (c * 2.0 - 0.8).sin() * -8.0);
        h.pose.dials[BROW] = -0.5;
        wings(h, 0.12, flap(c, 2.0, 4.0), 0.0);
        return;
    }
    if b.hp <= 0.0 {
        // 져서 꾸벅꾸벅 사과한다.
        h.play(LIMP, 0.0, 0.55);
        h.turn("Head", -4.0 + (c * 2.2).sin() * 8.0, 0.0, (c * 1.1).sin() * 5.0);
        h.rates[0] = 0.8;
        // 날개로 몸을 감싼다.
        wings(h, 0.1, flap(c, 1.4, 3.0), 26.0);
        return;
    }
    if b.dazed > 0 {
        h.play(LIMP, 0.0, 1.0);
        let roll = c * 4.0;
        h.turn("Head", roll.sin() * 12.0, 0.0, roll.cos() * 16.0);
        h.turn("Hips", 0.0, 0.0, (c * 3.0).sin() * 7.0);
        h.pose.dials[SHUT] = 0.55;
        wings(h, 0.45, flap(c, 3.0, 5.0), -12.0);
        h.rates[0] = 1.0;
        return;
    }
    if m.talk {
        // 한 팔을 내밀어 가리키고 으스댄다.
        h.turn("ArmR", 0.0, 58.0 + breath * 4.0, 18.0);
        h.turn("HandR", 0.0, -50.0, 0.0);
        h.turn("ArmL", 0.0, 0.0, 38.0);
        h.turn("ForeL", 0.0, 0.0, 40.0);
        h.turn("Chest", 6.0, 10.0, 0.0);
        h.turn("Head", 4.0 + (c * 5.0).sin() * 4.0, -10.0, (c * 1.7).sin() * 7.0);
        h.pose.dials[BROW] = 0.6;
        wings(h, 0.5, flap(c, 2.2, 5.0), 0.0);
        return;
    }

    // 움직이는 쪽으로 기울고 도는 쪽으로 팔이 벌어진다.
    let (ahead, side) = ((-m.go.z / 7.0).clamp(-1.0, 1.0), (m.go.x / 7.0).clamp(-1.0, 1.0));
    h.turn("Hips", -ahead * 20.0, 0.0, -side * 20.0);
    h.turn("Head", ahead * 10.0, 0.0, side * 12.0);
    h.turn("Chest", 0.0, m.turn.clamp(-3.0, 3.0) * 5.0, 0.0);
    // 맞으면 움찔한다.
    h.turn("Chest", m.flinch * 13.0, 0.0, m.flinch * 5.0);
    h.turn("Head", m.flinch * 10.0, 0.0, 0.0);
    h.pose.dials[BROW] = if b.rage() { 0.6 } else { -0.2 };

    // 펴는 정도, 치는 각도, 앞으로 젖히는 각도
    let (open, beat, ahead) = match b.act {
        act::DRIFT => {
            // 제자리에 떠서 바람을 탄다. 몸과 팔이 서로 어긋나게 넘실댄다.
            h.turn("Hips", 0.0, 0.0, (c * 3.0).sin() * 6.0);
            h.turn("Chest", 0.0, (c * 1.5).sin() * 8.0, (c * 3.0 - 0.6).sin() * 5.0);
            h.turn("Head", 0.0, (c * 0.9).sin() * 10.0, (c * 3.0 - 1.4).sin() * -7.0);
            for (side, late) in [("R", 0.0), ("L", 1.1)] {
                let wave = (c * 3.0 - late).sin();
                let s = if side == "R" { 1.0 } else { -1.0 };
                h.turn(&format!("Arm{side}"), 0.0, 0.0, s * (-10.0 + wave * 10.0));
                h.turn(&format!("Fore{side}"), 0.0, 0.0, s * (4.0 + (c * 3.0 - late - 0.7).sin() * 12.0));
            }
            (0.85, flap(c, 6.0, 15.0), 0.0)
        }
        act::FAN => {
            // 35틱부터 40틱마다 세기만큼 내지른다.
            let since = (t - 5.0).max(0.0);
            h.play(FAN, if since < 40.0 * b.level as f32 { since % 40.0 } else { 0.0 }, 1.0);
            h.rates[0] = 18.0;
            // 두 팔과 함께 날개로 부채질한다.
            let since = if since < 40.0 * b.level as f32 { since % 40.0 } else { 0.0 };
            let swing = sample(&[k(0.0, 0.0, 0.0, 0.0), k(19.0, -30.0, 24.0, 0.0), hit(30.0, 56.0, -14.0, 0.0), k(34.0, 50.0, -12.0, 0.0), k(40.0, 0.0, 0.0, 0.0)], since);
            (1.0, [swing.y; 2], swing.x)
        }
        act::SEEDS => {
            // 두 팔을 번갈아 휘두른다. 규칙은 10틱부터 22틱마다 하나씩 떨어뜨린다.
            let last = 10.0 + 44.0 * b.level as f32;
            let on = (t / 8.0).min(1.0) * (1.0 - ((t - last - 6.0) / 14.0).clamp(0.0, 1.0));
            let beat = t + 1.0;
            let left = (beat / 22.0) as u32 % 2 == 1;
            h.play(TOSS, beat % 22.0, on);
            h.play(TOSS_ARM, if left { 0.0 } else { beat % 22.0 }, on);
            h.play(TOSS_LEFT, if left { beat % 22.0 } else { 0.0 }, on);
            h.rates[0] = 9.0;
            (0.8, flap(c, 7.0, 14.0), 0.0)
        }
        act::GALE => {
            let since = t - BLOW.start as f32;
            h.play(BLOWING, since, 1.0);
            let strong = BLOW.contains(&b.ticks);
            if strong {
                // 제 바람에 온몸이 떨린다.
                h.turn("Chest", 0.0, (c * 41.0).sin() * 1.6, (c * 37.0).sin() * 1.6);
                h.shift("Hips", 0.0, (c * 6.0).sin() * 0.06, 0.0);
            }
            h.rates[0] = if strong { 26.0 } else { 14.0 };
            let swing = sample(&[k(-40.0, 0.0, 0.0, 0.0), k(-10.0, -30.0, 22.0, 0.0), k(6.0, 40.0, 0.0, 0.0), k(140.0, 40.0, 0.0, 0.0), k(165.0, 0.0, 0.0, 0.0)], since);
            let shake = if strong { flap(c, 22.0, 5.0) } else { [0.0; 2] };
            (1.0, shake.map(|a| a + swing.y), swing.x)
        }
        act::SWOOP => {
            // 150틱마다 한 번씩, 그중 90틱에 내닫는다. 끝에서는 몸을 세우며 다시 떠오른다.
            let since = (t - 1.0).max(0.0) % 150.0;
            let on = 1.0 - ((since - 136.0) / 14.0).clamp(0.0, 1.0);
            h.play(CHARGE, since - 88.0, on);
            h.turn("Hips", 0.0, 0.0, (c * 24.0).sin() * 5.0 * ((since - 88.0) / 6.0).clamp(0.0, 1.0) * on);
            h.rates[0] = 24.0;
            // 활짝 치켜들었다가, 내리꽂을 때는 매처럼 접어 뒤로 붙인다.
            let tuck = sample(&[k(-36.0, 0.9, 0.0, 0.0), k(-8.0, 1.0, 34.0, 0.0), hit(4.0, 0.62, 10.0, -30.0)], since - 88.0);
            (0.9 + (tuck.x - 0.9) * on, [tuck.y * on; 2], tuck.z * on)
        }
        act::TWISTER => {
            // 두 팔을 벌리고 팽이처럼 돈다. 도는 만큼 팔이 들린다.
            let fast = (t / 40.0).min(1.0);
            h.rates = [22.0, fast * 15.0];
            h.turn("Hips", 0.0, m.spin[1].to_degrees(), 0.0);
            h.turn("Hips", 9.0 * fast, 0.0, 0.0);
            h.turn("Arm*", 0.0, 0.0, -30.0 + 48.0 * fast);
            h.turn("Tail1", 0.0, 0.0, 10.0 * fast);
            h.turn("Head", -8.0 * fast, 0.0, (c * 9.0).sin() * 6.0);
            h.pose.dials[BROW] = 1.0;
            (0.85 + 0.15 * fast, flap(c, 9.0, 6.0), -20.0 * fast)
        }
        act::ACE => {
            // 45틱부터 90틱마다 12틱 간격으로 끊어 쏜다. 팔은 9틱에 걸쳐 뻗으므로 그만큼 먼저 당긴다.
            let since = t - 36.0;
            let beat = since.max(0.0) % 90.0;
            let last = 12.0 * (2 + b.level) as f32;
            let on = if since < 0.0 { 0.0 } else { (beat / 6.0).min(1.0) * (1.0 - ((beat - last) / 10.0).clamp(0.0, 1.0)) };
            h.play(JABS, beat % 24.0, on);
            h.play(JABS_LEFT, (beat + 12.0) % 24.0, on);
            h.turn("Head", -14.0, 0.0, 0.0);
            h.turn("Arm*", 0.0, 0.0, (1.0 - on) * (c * 6.0).sin() * 12.0);
            h.turn("Tail1", 18.0 + (c * 5.0).sin() * 8.0, 0.0, 0.0);
            h.shift("Hips", 0.0, (c * 5.0).sin() * 0.1, 0.0);
            h.rates[0] = 26.0;
            (1.0, flap(c, 10.0, 22.0), 0.0)
        }
        _ => {
            // 하늘을 나는 공격들. 빠를수록 엎드린다.
            let fast = (m.go.with_y(0.0).length() / 9.0).clamp(0.35, 1.0);
            h.play(FLY, 0.0, fast);
            h.turn("Hips", 0.0, 0.0, (c * 3.5).sin() * 7.0);
            h.turn("Arm*", 0.0, 0.0, (c * 7.0).sin() * 7.0);
            if b.act == act::BOMBER {
                // 내려다보며 24틱마다 두 손을 번갈아 턴다. 떨어뜨리는 틱에 맞춘다.
                let shake = if t < 45.0 { 0.0 } else { ((t - 46.0) * std::f32::consts::TAU / 48.0).cos() * ((t - 45.0) / 8.0).min(1.0) };
                h.turn("Head", -24.0, 0.0, 0.0);
                h.turn("ForeR", 0.0, 0.0, -26.0 * shake.max(0.0));
                h.turn("ForeL", 0.0, 0.0, 26.0 * (-shake).max(0.0));
            }
            h.rates[0] = 20.0;
            (1.0, flap(c, 7.0, 20.0), 0.0)
        }
    };
    wings(h, open, beat, ahead);
}

pub fn draw(s: &mut Stage, b: &Boss, look: &Look, time: f32) {
    if b.act == act::GALE && (20..BLOW.end).contains(&b.ticks) && b.dazed == 0 {
        garden::gale(s.out, b, time);
    }
    let lit = b.flash > 21;
    let solid = if lit { GLOW } else { PLAIN };
    let c = |color: u32| if lit { 0xffffff } else { color };
    let first = s.out.len();
    look.body(s, &[PalangEyes], lit, Vec3::ONE);
    s.out[first].form = EYES;
    look.body(s, &[Palang], lit, Vec3::ONE);
    // 머리카락 그늘 속의 얼굴을 조금 밝힌다.
    look.body(s, &[PalangFace, PalangLids], lit, Vec3::new(1.2, 1.13, 1.1));
    // 회오리를 감고 도는 바람 고리와 잎, 꽃잎
    for (bone, y, wide, turn) in [("Tail1", -0.98, 1.25, 1.0), ("Tail1", -1.16, 1.0, -1.4), ("Tail2", -1.36, 0.78, 1.8), ("Tail3", -1.58, 0.52, -2.2)] {
        look.on(s, bone, |rig| {
            let whole = rig.rot * Quat::from_rotation_z(0.12 * turn);
            let size = Vec3::new(wide * 1.25, 0.55, wide * 1.25);
            fx::bulk(rig.out, (Bulk::Swirl, Style::Tint(hex(c(0xa9f3e6)))), rig.at + rig.rot * Vec3::Y * y, whole, size, 1.0, ((y * -90.0) as u32, 0.0));
            rig.material = solid;
            let around = Quat::from_rotation_y(look.spin[0] * 0.3 + turn * 2.0);
            let color = if turn > 0.0 { 0x8fdc6a } else { 0xffffff };
            rig.turned(Petal, around * Vec3::new(wide * 0.62, y + 0.1, 0.0), around * Quat::from_rotation_x(look.spin[0] * 0.5), Vec3::splat(0.34), hex(c(color)));
        });
    }
    // 치마와 머리에 꽂은 꽃. 자리와 바깥쪽, 크기, 색이다.
    for (bone, at, out, size, color) in [
        ("SkirtF", [0.0, -0.6, -0.68], [0.0, 0.35, -1.0], 0.17, 0xf2604e),
        ("SkirtF", [0.27, -0.52, -0.58], [0.4, 0.45, -1.0], 0.11, 0xffffff),
        ("SkirtF", [-0.27, -0.52, -0.58], [-0.4, 0.45, -1.0], 0.11, 0xffffff),
        ("SkirtR", [0.68, -0.6, -0.05], [1.0, 0.35, -0.1], 0.15, 0xf2604e),
        ("SkirtL", [-0.68, -0.6, -0.05], [-1.0, 0.35, -0.1], 0.15, 0xf2604e),
        ("Head", [0.52, 1.52, -0.42], [0.6, 0.5, -0.8], 0.17, 0xffffff),
        ("Head", [0.70, 1.33, -0.30], [0.9, 0.3, -0.6], 0.12, 0xf2604e),
    ] {
        look.on(s, bone, |rig| {
            rig.material = solid;
            let face = Quat::from_rotation_arc(Vec3::NEG_Z, Vec3::from(out).normalize());
            for n in 0..5 {
                let spin = face * Quat::from_rotation_z(n as f32 * PI * 0.4);
                rig.turned(Ball, Vec3::from(at) + spin * Vec3::Y * size * 0.62, spin, Vec3::new(0.72, 0.9, 0.4) * size, hex(c(color)));
            }
            rig.turned(Ball, Vec3::from(at) + face * Vec3::NEG_Z * size * 0.16, face, Vec3::splat(size * 0.5), hex(c(0xffd257)));
        });
    }
    look.on(s, "Spine", |rig| {
        // 허리띠에 꽂은 바람개비. 선물 받은 것이고, 마지막 층에서는 아리가 든다.
        rig.material = solid;
        let (tuck, at) = (Vec3::new(0.18, -0.36, -0.26), Vec3::new(0.33, -0.12, -0.46));
        let face = Quat::from_rotation_arc(Vec3::NEG_Z, Vec3::new(0.35, 0.25, -1.0).normalize());
        let stick = at - tuck;
        rig.turned(Cylinder, (at + tuck) / 2.0, Quat::from_rotation_arc(Vec3::Y, stick.normalize()), Vec3::new(0.035, stick.length(), 0.035), hex(c(0xfff4da)));
        rig.turned(Pinwheel, at, face * Quat::from_rotation_z(look.spin[0] * 0.35), Vec3::splat(0.22), hex(c(0xffffff)));
    });
    look.on(s, "Head", |rig| {
        // 머리 위의 빛 고리
        rig.material = GLOW;
        let bob = (time * 2.0).sin() * 0.03;
        rig.turned(Ring, Vec3::new(0.0, 2.16 + bob, 0.16), Quat::from_rotation_x(0.22), Vec3::new(1.15, 0.45, 1.15), hex(c(0x9ffbea)));
    });
    for part in &mut s.out[first..] {
        if part.material == PLAIN && part.form == 0 {
            part.form = CLEAR;
        }
    }
}
