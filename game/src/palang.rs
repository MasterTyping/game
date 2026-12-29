//! 바람의 정령 팔랑의 동작과 얼굴. 모형과 뼈대는 `assets/palang.py`가 만든다.

use glam::{Mat4, Quat, Vec3};
use sim::boss::Boss;
use sim::castle::Place;
use sim::garden::{BLOW, act, nest};

use crate::ari::{BROW, MOUTH, SHUT, mimic};
use crate::fx::{self, Bulk, Style};
use crate::garden;
use crate::models::hex;
use crate::puppet::{Hands, Look, Moves, Stage, Sway, Track, Track::*, hit, k, pop, sample};
use crate::render::{BODY, CLEAR, FACE, GLOW, PLAIN};
use crate::shapes::Shape::*;

pub const SWAYS: &[Sway] = &[
    // 회오리의 윗동과 치마가 크게 엇갈리면 회오리가 자락을 뚫고 나온다.
    Sway { bone: "Tail1", tip: [0.0, -0.65, 0.0], stiff: 130.0, damp: 9.0, most: 7.0 },
    Sway { bone: "Tail2", tip: [0.0, -0.6, 0.04], stiff: 90.0, damp: 7.0, most: 24.0 },
    Sway { bone: "Tail3", tip: [0.0, -0.6, 0.1], stiff: 70.0, damp: 6.0, most: 34.0 },
    Sway { bone: "SkirtR", tip: [0.35, -0.9, 0.0], stiff: 110.0, damp: 9.0, most: 13.0 },
    Sway { bone: "SkirtB", tip: [0.0, -0.95, 0.35], stiff: 110.0, damp: 9.0, most: 13.0 },
    Sway { bone: "SkirtL", tip: [-0.35, -0.9, 0.0], stiff: 110.0, damp: 9.0, most: 13.0 },
    Sway { bone: "SkirtF", tip: [0.0, -0.9, -0.3], stiff: 110.0, damp: 9.0, most: 13.0 },
    Sway { bone: "Crest", tip: [0.0, 0.35, 0.1], stiff: 160.0, damp: 9.0, most: 12.0 },
    // 긴 머리카락은 관절마다 조금씩만 휘어야 꺾이지 않는다.
    Sway { bone: "Hair1", tip: [0.0, -0.5, 0.16], stiff: 110.0, damp: 8.5, most: 18.0 },
    Sway { bone: "Hair2", tip: [0.0, -0.55, 0.16], stiff: 80.0, damp: 7.5, most: 17.0 },
    Sway { bone: "Hair3", tip: [0.0, -0.55, 0.2], stiff: 60.0, damp: 6.0, most: 20.0 },
    Sway { bone: "LockR", tip: [0.05, -0.45, -0.1], stiff: 95.0, damp: 8.0, most: 16.0 },
    Sway { bone: "CurlR", tip: [0.1, -0.5, 0.0], stiff: 60.0, damp: 6.5, most: 20.0 },
    Sway { bone: "LockL", tip: [-0.05, -0.45, -0.1], stiff: 95.0, damp: 8.0, most: 16.0 },
    Sway { bone: "CurlL", tip: [-0.1, -0.5, 0.0], stiff: 60.0, damp: 6.5, most: 20.0 },
    Sway { bone: "SashR", tip: [0.16, -0.46, 0.2], stiff: 60.0, damp: 6.0, most: 28.0 },
    Sway { bone: "BowR", tip: [0.2, -0.45, 0.2], stiff: 45.0, damp: 5.0, most: 32.0 },
    Sway { bone: "SashL", tip: [-0.16, -0.46, 0.2], stiff: 60.0, damp: 6.0, most: 28.0 },
    Sway { bone: "BowL", tip: [-0.2, -0.45, 0.2], stiff: 45.0, damp: 5.0, most: 32.0 },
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
    Dial(MOUTH, &[k(22.0, 0.0, 0.0, 0.0), k(30.0, 0.8, 0.0, 0.0), k(40.0, 0.0, 0.0, 0.0)]),
];

/// 한 팔을 머리 위로 휘둘러 씨앗을 뿌린다. 22틱마다 되풀이하며 11틱에 놓는다. 오른손의 동작이다.
const TOSS: &[Track] = &[
    Turn("Chest", &[k(0.0, 0.0, -20.0, 4.0), hit(11.0, -10.0, 22.0, -8.0), k(22.0, 0.0, -20.0, 4.0)]),
    Turn("Head", &[k(0.0, 12.0, 12.0, 0.0), k(11.0, 26.0, -14.0, 0.0), k(22.0, 12.0, 12.0, 0.0)]),
    Shift("Hips", &[k(0.0, 0.0, -0.1, 0.0), pop(11.0, 0.0, 0.16, 0.0), k(22.0, 0.0, -0.1, 0.0)]),
    Dial(MOUTH, &[k(2.0, 0.0, 0.0, 0.0), k(11.0, 0.45, 0.0, 0.0), k(20.0, 0.0, 0.0, 0.0)]),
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
    // 숨을 들이켜고, 부는 동안에는 입술을 동그랗게 모은다.
    Dial(MOUTH, &[k(-34.0, 0.0, 0.0, 0.0), k(-10.0, 0.6, 0.0, 0.0), k(2.0, 0.85, 0.0, 0.0), k(140.0, 0.85, 0.0, 0.0), k(155.0, 0.0, 0.0, 0.0)]),
    Dial(SHUT, &[k(-30.0, 0.0, 0.0, 0.0), k(-10.0, 0.6, 0.0, 0.0), k(0.0, 0.0, 0.0, 0.0)]),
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
    Dial(MOUTH, &[k(-12.0, 0.1, 0.0, 0.0), k(3.0, 1.0, 0.0, 0.0)]),
];

/// 한 팔씩 앞으로 찔러 쏜다. 24틱에 두 번이다. 오른팔은 9틱, 왼팔은 21틱에 뻗는다.
const JABS: &[Track] = &[
    Turn("Chest", &[k(0.0, 0.0, -14.0, 0.0), hit(9.0, -6.0, 20.0, 0.0), k(12.0, 0.0, 14.0, 0.0), hit(21.0, -6.0, -20.0, 0.0), k(24.0, 0.0, -14.0, 0.0)]),
    Turn("Head", &[k(0.0, 6.0, 10.0, 0.0), k(9.0, 6.0, -20.0, 0.0), k(12.0, 6.0, -10.0, 0.0), k(21.0, 6.0, 20.0, 0.0), k(24.0, 6.0, 10.0, 0.0)]),
    Turn("ArmR", &[k(0.0, 0.0, -18.0, 16.0), hit(9.0, 0.0, 60.0, 4.0), k(24.0, 0.0, -18.0, 16.0)]),
    Turn("HandR", &[k(0.0, 0.0, 30.0, 0.0), hit(9.0, 0.0, -84.0, 0.0), k(24.0, 0.0, 30.0, 0.0)]),
    Dial(BROW, &[k(0.0, 1.0, 0.0, 0.0)]),
    Dial(MOUTH, &[k(0.0, 0.1, 0.0, 0.0), k(9.0, 0.6, 0.0, 0.0), k(12.0, 0.1, 0.0, 0.0), k(21.0, 0.6, 0.0, 0.0), k(24.0, 0.1, 0.0, 0.0)]),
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
    Dial(BROW, &[k(0.0, 0.6, 0.0, 0.0)]),
    Dial(MOUTH, &[k(0.0, 0.3, 0.0, 0.0)]),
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
    Dial(MOUTH, &[k(0.0, 0.3, 0.0, 0.0)]),
];

pub fn pose(b: &Boss, m: &Moves, h: &mut Hands) {
    moves(b, m, h);
    // 고개를 돌려도 긴 머리는 등과 어깨를 따라 늘어진다.
    h.loosen("Hair1", 0.8);
    h.loosen("LockR", 0.8);
    h.loosen("LockL", 0.8);
    // 몸을 젖히면 앞머리는 앞으로 뻗지 않고 가슴 위로 내려앉는다.
    let lean = (h.pitch("Hips") + h.pitch("Chest")).max(0.0);
    h.turn("Lock*", lean * -0.5, 0.0, 0.0);
    mimic(m.clock, h);
}

/// 말하는 입.
fn chatter(c: f32) -> f32 {
    (0.3 + (c * 9.0).sin() * 0.25 + (c * 15.0).sin() * 0.15).max(0.0)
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
        h.pose.dials[BROW] = 0.2;
        wings(h, 0.12, flap(c, 2.0, 4.0), 0.0);
        return;
    }
    if b.hp <= 0.0 {
        // 져서 꾸벅꾸벅 사과한다.
        h.play(LIMP, 0.0, 0.55);
        h.turn("Head", -4.0 + (c * 2.2).sin() * 8.0, 0.0, (c * 1.1).sin() * 5.0);
        h.rates[0] = 0.8;
        (h.pose.dials[SHUT], h.pose.dials[BROW], h.pose.dials[MOUTH]) = (0.25, -1.0, if m.talk { chatter(c) } else { 0.0 });
        // 날개로 몸을 감싼다.
        wings(h, 0.1, flap(c, 1.4, 3.0), 26.0);
        return;
    }
    if b.dazed > 0 {
        h.play(LIMP, 0.0, 1.0);
        let roll = c * 4.0;
        // 턱이 깃에 묻히지 않을 만큼만 떨군다.
        h.turn("Head", 9.0 + roll.sin() * 6.0, 0.0, roll.cos() * 13.0);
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
        h.pose.dials[BROW] = 0.3;
        h.pose.dials[MOUTH] = chatter(c);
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
    h.pose.dials[BROW] = if b.rage() { 0.6 } else { 0.2 };
    h.pose.dials[MOUTH] = m.flinch * 0.6;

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
            let swing = sample(&[k(0.0, 0.0, 0.0, 0.0), k(19.0, -30.0, 24.0, 0.0), hit(30.0, 36.0, -8.0, 0.0), k(34.0, 32.0, -6.0, 0.0), k(40.0, 0.0, 0.0, 0.0)], since);
            (1.0, [swing.y; 2], swing.x)
        }
        act::SEEDS => {
            // 두 팔을 번갈아 휘두른다. 규칙은 10틱부터 22틱마다 하나씩 떨어뜨린다. 너새는 팔을 든 채 더 뜸을 들인다.
            let late = if b.kind == Place::Roof { nest::LATE as f32 } else { 0.0 };
            let last = late + 10.0 + 44.0 * b.level as f32;
            let on = (t / 8.0).min(1.0) * (1.0 - ((t - last - 6.0) / 14.0).clamp(0.0, 1.0));
            let beat = (t - late).max(-1.0) + 1.0;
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
            h.turn("Hips", 5.0 * fast, 0.0, 0.0);
            h.turn("Arm*", 0.0, 0.0, -30.0 + 48.0 * fast);
            h.turn("Tail2", 0.0, 0.0, 9.0 * fast);
            h.turn("Head", -8.0 * fast, 0.0, (c * 9.0).sin() * 6.0);
            h.pose.dials[BROW] = 1.0;
            h.pose.dials[MOUTH] = 0.5 * fast;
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
            h.turn("Tail1", 5.0, 0.0, 0.0);
            h.turn("Tail2", 12.0 + (c * 5.0).sin() * 8.0, 0.0, 0.0);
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
    look.body(s, &[Palang, PalangHair, PalangArms, PalangFace, PalangGold], lit, Vec3::ONE);
    // 아리처럼 스스로 빛나야 살빛과 흰 깃이 먹구름 아래에서 잿빛으로 가라앉지 않는다. 금붙이는 빛을 받아 반짝이게 둔다.
    s.out[first..first + 4].iter_mut().for_each(|part| (part.material, part.form) = (GLOW, if part.shape == PalangFace as u32 { FACE } else { BODY }));
    // 회오리를 감고 도는 바람 고리와 깃털
    for (bone, y, wide, turn) in [("Tail2", -0.92, 1.15, 1.0), ("Tail2", -1.14, 0.95, -1.4), ("Tail3", -1.36, 0.75, 1.8), ("Tail3", -1.58, 0.52, -2.2)] {
        look.on(s, bone, |rig| {
            let whole = rig.rot * Quat::from_rotation_z(0.12 * turn);
            let size = Vec3::new(wide * 1.25, 0.55, wide * 1.25);
            fx::bulk(rig.out, (Bulk::Swirl, Style::Tint(hex(c(0xa9f3e6)))), rig.at + rig.rot * Vec3::Y * y, whole, size, 1.0, ((y * -90.0) as u32, 0.0));
            rig.material = solid;
            let around = Quat::from_rotation_y(look.spin[0] * 0.3 + turn * 2.0);
            let color = if turn > 0.0 { 0x7fd9cf } else { 0xffffff };
            rig.turned(Petal, around * Vec3::new(wide * 0.62, y + 0.1, 0.0), around * Quat::from_rotation_x(look.spin[0] * 0.5), Vec3::new(0.12, 0.26, 0.2), hex(c(color)));
        });
    }
    // 머리 위에 도는 바람의 고리
    let halo = look.frame("Head") * Mat4::from_rotation_translation(Quat::from_rotation_x(0.22), Vec3::new(0.0, 2.12 + (time * 2.0).sin() * 0.03, 0.1));
    let (_, turn, at) = halo.to_scale_rotation_translation();
    fx::bulk(s.out, (Bulk::Swirl, Style::Tint(hex(c(0x9ffbea)))), at, turn, Vec3::new(1.0, 0.16, 1.0), 1.0, (40, 0.0));
    for part in &mut s.out[first..] {
        if part.material == PLAIN && part.form == 0 {
            part.form = CLEAR;
        }
    }
    if b.kind == Place::Roof {
        garden::nest::reel(s.out, b, look.spot("HandR", Vec3::new(1.36, 1.19, 0.09)));
    }
}
