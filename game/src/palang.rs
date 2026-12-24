//! 바람개비 허수아비 팔랑의 동작과 얼굴. 모형과 뼈대는 `assets/palang.py`가 만든다.

use glam::{Quat, Vec3};
use sim::boss::Boss;
use sim::garden::{BLOW, act};

use crate::garden;
use crate::models::{DARK, WHITE, glare, hex};
use crate::puppet::{Hands, Look, Moves, Stage, Sway, Track, Track::*, hit, k, pop};
use crate::render::{GLOW, PLAIN};
use crate::shapes::Shape::*;

/// `Pose::dials`의 뜻: 감은 정도, 눈썹을 세운 정도(음수면 처진다).
const SHUT: usize = 0;
const BROW: usize = 1;

pub const SWAYS: &[Sway] = &[
    Sway { bone: "Peg", tip: [0.0, -0.9, 0.0], stiff: 150.0, damp: 9.0, most: 28.0 },
    Sway { bone: "CoatR", tip: [0.3, -0.6, 0.0], stiff: 70.0, damp: 7.0, most: 34.0 },
    Sway { bone: "CoatB", tip: [0.0, -0.6, 0.3], stiff: 70.0, damp: 7.0, most: 34.0 },
    Sway { bone: "CoatL", tip: [-0.3, -0.6, 0.0], stiff: 70.0, damp: 7.0, most: 34.0 },
    Sway { bone: "CoatF", tip: [0.0, -0.6, -0.3], stiff: 70.0, damp: 7.0, most: 34.0 },
    Sway { bone: "Scarf1", tip: [0.0, -0.35, -0.1], stiff: 60.0, damp: 6.0, most: 60.0 },
    Sway { bone: "Scarf2", tip: [0.0, -0.35, 0.0], stiff: 45.0, damp: 5.0, most: 60.0 },
    Sway { bone: "Hat", tip: [0.0, 0.5, 0.0], stiff: 260.0, damp: 15.0, most: 9.0 },
    Sway { bone: "Hat2", tip: [0.1, 0.35, 0.15], stiff: 110.0, damp: 7.0, most: 40.0 },
    Sway { bone: "Hat3", tip: [0.2, 0.2, 0.2], stiff: 80.0, damp: 5.0, most: 55.0 },
];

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

/// 바람을 불기 전에 몸을 젖혀 숨을 모으고, 부는 동안에는 두 바람개비를 앞으로 내밀고 버틴다. 0이 부는 때다.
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
    Turn("Peg", &[k(-36.0, 0.0, 0.0, 0.0), k(-8.0, -36.0, 0.0, 0.0), hit(4.0, 8.0, 0.0, 0.0)]),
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

/// 엎드려 나는 자세. 두 팔이 날개고 장대가 꼬리다.
const FLY: &[Track] = &[
    Turn("Hips", &[k(0.0, -58.0, 0.0, 0.0)]),
    Turn("Peg", &[k(0.0, 14.0, 0.0, 0.0)]),
    Turn("Head", &[k(0.0, 46.0, 0.0, 0.0)]),
    Turn("Arm*", &[k(0.0, 8.0, -12.0, 14.0)]),
    Turn("Hand*", &[k(0.0, 50.0, 0.0, 0.0)]),
    Dial(BROW, &[k(0.0, 0.8, 0.0, 0.0)]),
];

/// 고개를 떨구고 두 팔을 늘어뜨린 자세.
const LIMP: &[Track] = &[
    Turn("Hips", &[k(0.0, -8.0, 0.0, 12.0)]),
    Turn("Spine", &[k(0.0, -10.0, 0.0, 0.0)]),
    Turn("Chest", &[k(0.0, -12.0, 0.0, 8.0)]),
    // 챙이 얼굴을 가리지 않게 고개는 옆으로 떨군다.
    Turn("Head", &[k(0.0, 16.0, 0.0, 14.0)]),
    Turn("Arm*", &[k(0.0, 0.0, 24.0, -62.0)]),
    Turn("Fore*", &[k(0.0, 0.0, 10.0, -24.0)]),
    Turn("Peg", &[k(0.0, 16.0, 0.0, -10.0)]),
    Dial(BROW, &[k(0.0, -1.0, 0.0, 0.0)]),
];

pub fn pose(b: &Boss, m: &Moves, h: &mut Hands) {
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
        return;
    }
    if b.hp <= 0.0 {
        // 져서 꾸벅꾸벅 사과한다.
        h.play(LIMP, 0.0, 0.55);
        h.turn("Head", -4.0 + (c * 2.2).sin() * 8.0, 0.0, (c * 1.1).sin() * 5.0);
        h.rates[0] = 0.8;
        return;
    }
    if b.dazed > 0 {
        h.play(LIMP, 0.0, 1.0);
        let roll = c * 4.0;
        h.turn("Head", roll.sin() * 12.0, 0.0, roll.cos() * 16.0);
        h.turn("Hips", 0.0, 0.0, (c * 3.0).sin() * 7.0);
        h.pose.dials[SHUT] = 0.55;
        h.rates[0] = 0.0;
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

    match b.act {
        act::DRIFT => {
            // 바람에 흔들리는 허수아비. 몸과 팔이 서로 어긋나게 넘실댄다.
            h.turn("Hips", 0.0, 0.0, (c * 3.0).sin() * 6.0);
            h.turn("Chest", 0.0, (c * 1.5).sin() * 8.0, (c * 3.0 - 0.6).sin() * 5.0);
            h.turn("Head", 0.0, (c * 0.9).sin() * 10.0, (c * 3.0 - 1.4).sin() * -7.0);
            for (side, late) in [("R", 0.0), ("L", 1.1)] {
                let wave = (c * 3.0 - late).sin();
                let s = if side == "R" { 1.0 } else { -1.0 };
                h.turn(&format!("Arm{side}"), 0.0, 0.0, s * (-10.0 + wave * 10.0));
                h.turn(&format!("Fore{side}"), 0.0, 0.0, s * (4.0 + (c * 3.0 - late - 0.7).sin() * 12.0));
            }
        }
        act::FAN => {
            // 35틱부터 40틱마다 세기만큼 내지른다.
            let since = (t - 5.0).max(0.0);
            h.play(FAN, if since < 40.0 * b.level as f32 { since % 40.0 } else { 0.0 }, 1.0);
            h.rates[0] = 18.0;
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
        }
        act::SWOOP => {
            // 150틱마다 한 번씩, 그중 90틱에 내닫는다. 끝에서는 몸을 세우며 다시 떠오른다.
            let since = (t - 1.0).max(0.0) % 150.0;
            let on = 1.0 - ((since - 136.0) / 14.0).clamp(0.0, 1.0);
            h.play(CHARGE, since - 88.0, on);
            h.turn("Hips", 0.0, 0.0, (c * 24.0).sin() * 5.0 * ((since - 88.0) / 6.0).clamp(0.0, 1.0) * on);
            h.rates[0] = 24.0;
        }
        act::TWISTER => {
            // 두 팔을 벌리고 팽이처럼 돈다. 도는 만큼 팔이 들린다.
            let fast = (t / 40.0).min(1.0);
            h.rates = [22.0, fast * 15.0];
            h.turn("Hips", 0.0, m.spin[1].to_degrees(), 0.0);
            h.turn("Hips", 9.0 * fast, 0.0, 0.0);
            h.turn("Arm*", 0.0, 0.0, -30.0 + 48.0 * fast);
            h.turn("Peg", 0.0, 0.0, 10.0 * fast);
            h.turn("Head", -8.0 * fast, 0.0, (c * 9.0).sin() * 6.0);
            h.pose.dials[BROW] = 1.0;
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
            h.turn("Peg", 18.0 + (c * 5.0).sin() * 8.0, 0.0, 0.0);
            h.shift("Hips", 0.0, (c * 5.0).sin() * 0.1, 0.0);
            h.rates[0] = 26.0;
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
        }
    }
}

pub fn draw(s: &mut Stage, b: &Boss, look: &Look, time: f32) {
    if b.act == act::GALE && (20..BLOW.end).contains(&b.ticks) && b.dazed == 0 {
        garden::gale(s.out, b, time);
    }
    let lit = b.flash > 21;
    let solid = if lit { GLOW } else { PLAIN };
    let c = |color: u32| if lit { 0xffffff } else { color };
    look.body(s, &[Palang], lit, Vec3::ONE);
    for (hand, side) in [("HandR", 1.0), ("HandL", -1.0)] {
        look.on(s, hand, |rig| {
            rig.material = solid;
            rig.turned(Cylinder, Vec3::new(side * 1.72, 0.1, -0.22), Quat::from_rotation_x(std::f32::consts::FRAC_PI_2), Vec3::new(0.09, 0.5, 0.09), hex(c(0x6b4226)));
            rig.turned(Pinwheel, Vec3::new(side * 1.72, 0.1, -0.42), Quat::from_rotation_z(look.spin[0] * side), Vec3::ONE, glare(lit));
        });
    }
    let blink = if time % 3.4 < 0.1 { 1.0 } else { look.dials[SHUT].clamp(0.0, 1.0) };
    let anger = look.dials[BROW];
    look.on(s, "Head", |rig| {
        rig.material = solid;
        for side in [-0.26f32, 0.26] {
            let open = 1.0 - blink * 0.82;
            rig.part(Ball, [side, 1.13, -0.58], [0.26, 0.33 * open, 0.14], DARK);
            if blink < 0.7 {
                rig.part(Ball, [side - 0.04, 1.2, -0.645], [0.09, 0.1, 0.04], WHITE);
                rig.part(Ball, [side + 0.05, 1.07, -0.645], [0.045, 0.05, 0.03], WHITE);
            }
            let brow = side.signum() * anger * 0.5;
            rig.turned(Box, Vec3::new(side, 1.37 - anger.max(0.0) * 0.04, -0.57), Quat::from_rotation_z(brow), Vec3::new(0.34, 0.09, 0.08), hex(c(0x5a3a22)));
        }
    });
}
