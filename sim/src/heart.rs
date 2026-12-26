//! 꼭대기 "성의 심장".
//!
//! 배치는 `layout`, 자동 입력과 할 일 줄은 `bot`에 있다.

use glam::{Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

use crate::boss::{Arena, Beat, Boss, Hazard, HazardKind, Prop, PropKind, Touch};
use crate::castle::Place;
use crate::rpg::Element;
use crate::story::Speaker::{self, Keeper, One, Princess, Shadow, Two};
use crate::story::{Line, blush, cry, rave, say, shout, tease, wonder};
use crate::{DT, RADIUS, World, clock, crystal, garden};

mod bot;
pub mod drum;
pub mod isles;
pub mod layout;
pub mod works;

pub(crate) use bot::{bot, goal};
pub(crate) use layout::level;

const THIEF: Speaker = Speaker::Boss(Place::Heart);

pub(crate) const ENTER: &[Line] = &[
    wonder(One, "유리구슬마다 원소 조각이 갇혀 있다. 되찾은 것은 일부였구나."),
    shout(Princess, "저는 여기에 있습니다! 성이 많이 내려앉았으니 발밑을 조심하십시오!"),
    shout(Keeper, "아래층의 모리일세! 먹구름은 바람, 쇠문은 불, 씨앗은 물의 대롱이네. 바꿔 가며 불게!"),
    cry(Shadow, "...정말 왔구나. 돌아가라. 아직은 늦지 않았다."),
    tease(Two, "올라와 보라더니, 이제는 돌아가라는군."),
    say(One, "여기까지 오는 소리를 모두 듣고 있었구나."),
    blush(Shadow, "...시끄러워서 들렸을 뿐이다. 몇 걸음인지는, 세다가 놓쳤어."),
];

pub(crate) const BOSS: &[Line] = &[
    shout(THIEF, "거기 서라. 나는 원소 방랑자 사락. 더는 올라오지 마라."),
    say(One, "공주님을 모시러 왔다. 구슬을 열어라."),
    cry(THIEF, "열 수 없다. 열쇠는 내게 없다."),
    wonder(Two, "가둔 쪽에 열쇠가 없다니."),
    say(One, "그럼 누구에게 있지?"),
    cry(THIEF, "...말하지 않기로 했다. 약속이다."),
    say(One, "성이 떨어지고 있다. 그래도 지켜야 하는 약속이냐?"),
    rave(THIEF, "알아! 아는데, 약속을 깨면 나는 또 창밖이잖아!"),
    shout(One, "온다! 도둑이 모습을 바꾸면 대롱도 바꾸자!"),
];

pub(crate) const WON: &[Line] = &[
    blush(THIEF, "보지 마. 두건... 두건 돌려줘."),
    say(One, "구름이었구나. 무리는 어디 가고 혼자 있니?"),
    cry(THIEF, "노래를 듣다가 놓쳤어. 한 곡만 듣고 따라가려고 했는데."),
    cry(THIEF, "그 노래는 꼭 한 번 멎어. 거기서 따라 부르고 싶었는데, 창문이 닫혀 있었어."),
    say(One, "그래서 공주님을 가두었니?"),
    cry(THIEF, "부탁받은 거야. 들어주면 매일 들려준다고 했는데, 그날부터 노래가 없어."),
    say(One, "누가 그런 부탁을 했니?"),
    cry(THIEF, "말할 수 없어. 그것까지가 부탁이야."),
    wonder(One, "잠깐, 구슬이 열렸어. ...걸쇠가 안쪽에 달려 있구나."),
    tease(Princess, "고맙습니다. 와 주실 줄 알고 있었습니다. 저는 옥좌에서 기다릴 테니, 천천히 올라오십시오."),
    wonder(Two, "풀려난 사람이 더 높은 곳으로 가는군."),
    cry(THIEF, "...옥좌로 갈 거면, 대롱은 꼭 쥐고 가."),
];

/// 원소 도둑의 동작. 십의 자리가 모습이고 그림도 이 번호를 본다.
pub mod act {
    /// 모습을 바꾼다. 이때는 다치지 않는다.
    pub const CHANGE: u32 = 0;
    pub const DRIFT: u32 = 1;
    /// 두건이 벗겨진 뒤 떠다니다가 눈물 셋을 흘리는 틱.
    pub const SNIFF: u32 = 30;
    /// 망토를 휘둘러 바람 칼을 차례로 날린다. 겹치면 무대 끝에서 불어온다.
    pub const SWEEP: u32 = 2;
    /// 웅크렸다가 곧장 덮치기를 세기만큼 되풀이한다.
    pub const DIVE: u32 = 3;
    /// 한 번 덮치는 데 걸리는 틱과 그중 웅크리는 틱, 웅크리며 겨누는 틱.
    pub const LUNGE: u32 = 80;
    pub const CROUCH: u32 = 38;
    pub const AIMED: u32 = 8;
    /// 허깨비를 남기고 사라져 반대쪽에서 바람을 벤다. 세기만큼 되풀이한다.
    pub const BLINK: u32 = 4;
    /// 한 번 사라졌다 베는 틱, 그중 옮겨 가는 틱과 베는 틱. 옮겨 가기 전에는 `Boss::mark`가 나타날 자리고 뒤에는 떠난 자리다.
    pub const FLIT: u32 = 100;
    pub const SWAP: u32 = 40;
    pub const SLASH: u32 = 80;
    /// 바람을 타고 날아다닌다. 쏘아 떨어뜨린다.
    pub const KITE: u32 = 5;
    /// 훔친 유리구슬을 던진다. 마무리에서는 다른 보스의 물건이다.
    pub const THROW: u32 = 6;
    /// 훔친 바람개비와 거울로 스스로를 지킨다. 마무리에서만 한다.
    pub const GUARD: u32 = 7;
    /// 마무리에서 던지는 것과 지키는 것.
    pub const MEDLEY: u32 = 20 + THROW;
    pub const PAIR: u32 = 20 + GUARD;
    /// 유리구슬들이 돌며 불씨를 뿌린다.
    pub const SPIRAL: u32 = 12;
    /// 내리찍어 고리를 잇달아 퍼뜨린다.
    pub const STOMP: u32 = 13;
    /// 한 번 찍는 데 걸리는 틱과 그중 솟는 틱.
    pub const HOP: u32 = 50;
    pub const RISE: u32 = 33;
    /// 가는 줄로 알린 자리에 번개가 차례로 친다.
    pub const BOLT: u32 = 14;
    /// 속임수로 움찔거린 뒤 무대 끝까지 돌진해 벽에 박는다.
    pub const RUSH: u32 = 15;
    /// 끝으로 물러나는 틱, 한 번 속이는 틱, 진짜로 웅크리는 틱, 그 끝에 방향을 굳힌 틱.
    pub const RETREAT: u32 = 40;
    pub const FEINT: u32 = 44;
    pub const WIND_UP: u32 = 70;
    pub const LOCK: u32 = 62;
    /// 톱니를 굴린다. 마무리에서 겹치기만 한다.
    pub const GEARS: u32 = 18;
    /// 우박이 한쪽 끝에서 반대쪽까지 줄지어 떨어진다.
    pub const HAIL: u32 = 22;
    /// 양쪽 벽에서 눈물이 줄지어 들이친다. 줄 하나는 비어 있다.
    pub const SOB: u32 = 23;
    /// 양쪽 끝에서 번갈아 물결이 밀려온다.
    pub const FLOOD: u32 = 24;
    /// 먹구름을 타고 머리 위를 쫓아다니며 비를 뿌린다. 쏘아 떨어뜨린다.
    pub const STORM: u32 = 25;
}

/// 단계마다 도는 동작. 새로 배운 것을 맨 앞에 둔다. 비틀거리게 되는 동작은 잇달아 두지 않는다.
#[rustfmt::skip]
pub(crate) const PHASES: [&[Beat]; 10] = {
    use act::*;
    [
        &[&[(SWEEP, 2), (THROW, 2)], &[(BLINK, 2), (THROW, 1)], &[(KITE, 2), (SWEEP, 1)], &[(BLINK, 3)], &[(SWEEP, 3), (THROW, 3)]],
        &[&[(DIVE, 2), (THROW, 1)], &[(KITE, 2), (THROW, 2)], &[(BLINK, 2), (SWEEP, 2)], &[(DIVE, 3), (SWEEP, 1)], &[(SWEEP, 3), (THROW, 2)]],
        &[&[(BLINK, 3), (SWEEP, 1), (THROW, 1)], &[(KITE, 3), (SWEEP, 2)], &[(DIVE, 3), (THROW, 2)], &[(BLINK, 2), (SWEEP, 1)]],
        &[&[(RUSH, 2), (THROW, 1)], &[(BOLT, 2), (THROW, 2)], &[(RUSH, 3), (BOLT, 1)], &[(BOLT, 3), (SWEEP, 2), (THROW, 1)]],
        &[&[(SPIRAL, 2), (THROW, 2)], &[(RUSH, 2), (BOLT, 2)], &[(SPIRAL, 3), (BOLT, 1)], &[(RUSH, 3), (THROW, 3)]],
        &[&[(STOMP, 2), (THROW, 2)], &[(RUSH, 3), (BOLT, 1), (THROW, 1)], &[(SPIRAL, 3), (BOLT, 2)], &[(STOMP, 3), (BOLT, 1)]],
        &[&[(SOB, 2), (THROW, 1)], &[(STORM, 2), (SOB, 1)], &[(HAIL, 3), (THROW, 2)], &[(SOB, 3), (HAIL, 1)], &[(STORM, 2), (HAIL, 2)]],
        &[&[(FLOOD, 2), (THROW, 1)], &[(STORM, 3), (FLOOD, 1)], &[(SOB, 3), (BOLT, 2)], &[(FLOOD, 3), (HAIL, 2)]],
        &[&[(PAIR, 2), (HAIL, 1)], &[(MEDLEY, 3), (GEARS, 2)], &[(STORM, 3), (BOLT, 1)], &[(FLOOD, 3), (SWEEP, 2)], &[(SOB, 2), (SPIRAL, 1)]],
        &[&[(PAIR, 3), (GEARS, 1)], &[(HAIL, 3), (BOLT, 2)], &[(STORM, 3), (FLOOD, 1), (THROW, 1)], &[(SOB, 3), (FLOOD, 1)]],
    ]
};

/// 동작 하나가 사람에게 읽고 하게 만드는 일의 무게.
#[cfg(test)]
pub(crate) fn weight(act: u32) -> f32 {
    match act {
        act::SWEEP | act::THROW | act::GEARS | act::MEDLEY => 1.5,
        act::DIVE | act::STOMP | act::HAIL => 2.0,
        act::BLINK | act::SPIRAL | act::BOLT | act::SOB => 2.5,
        act::KITE | act::RUSH | act::FLOOD => 3.0,
        // 쫓아오는 비를 피하며 쏴야 하고, 장치 둘을 오가며 피해야 한다.
        act::STORM => 3.5,
        _ => 4.0,
    }
}

/// 던진 유리구슬의 크기와 갇힌 원소. 크기로 가려낸다.
pub(crate) const MARBLES: [(f32, Element); 3] = [(1.01, Element::Wind), (1.02, Element::Fire), (1.03, Element::Water)];
pub(crate) const MARBLE: f32 = 0.9;
/// 기본 방울로 세 번이다. 같은 원소의 방울이면 한 번에 깨진다.
pub(crate) const MARBLE_HP: f32 = 30.0;
/// 구슬이 원소를 뿜는 주기와, 그 전에 부풀며 알리는 틱.
pub const MARBLE_BEAT: u32 = 160;
pub const MARBLE_WARN: u32 = 50;
const MARBLE_LIFE: u32 = 900;
/// 쳐 보낸 구슬이 도둑에게 주는 피해.
const GIVE_BACK: f32 = 45.0;
/// 벽에 박았을 때와 구슬에 걸려 넘어졌을 때 비틀거리는 틱.
const CRASH: u32 = 100;
const TRIP: u32 = 170;
/// 지키거나 나는 동안 더 떠오르는 높이. 그 밑으로 지나다닐 수 있다.
const HIGH: f32 = 2.4;
/// 물결과 눈물이 들이칠 자리를 줄로 알리는 틱.
pub(crate) const NOTICE: u32 = 40;
/// 눈물이 들이치는 줄의 사이.
const LANE: f32 = 2.5;
/// 불 섬의 바닥이 달아오르는 틱과 꺼지는 틱.
pub const STOKE: u32 = 100;
const BURN: u32 = 210;
/// 새 자리로 먼저 간 도둑이 사람을 기다리는 가장 긴 틱. 그동안 이만큼마다 하나씩 던진다.
pub(crate) const AWAIT: u32 = 1200;
const TAUNT: u32 = 100;

/// 지금 몇째 모습인지. 0부터 2까지다. 마무리도 셋째 모습이다.
fn stage(b: &Boss) -> u32 {
    b.form().min(2)
}

/// 모습마다 약점이 바뀐다. 훔친 구슬에 갇힌 원소이기도 하다.
pub(crate) fn weakness(b: &Boss) -> Element {
    MARBLES[stage(b) as usize].1
}

/// 몸에 부딪치면 다치는 때. 웅크리거나 솟는 동안은 곁에 있어도 괜찮다.
pub(crate) fn rams(b: &Boss) -> bool {
    match b.act {
        act::DIVE => b.ticks % act::LUNGE >= act::CROUCH,
        act::STOMP => b.ticks % act::HOP >= act::RISE,
        act::RUSH => b.ticks > wind_up(b) + act::WIND_UP,
        _ => false,
    }
}

/// 돌진하기 전에 진짜로 웅크리기 시작하는 틱.
pub fn wind_up(b: &Boss) -> u32 {
    act::RETREAT + act::FEINT * b.level.min(2)
}

/// 비틀거리면 하던 공격을 그만두고 손이 닿는 높이로 내려앉는다.
pub(crate) fn slump(b: &mut Boss) {
    // 앞의 보스들보다 금방 정신을 차린다.
    b.dazed = b.dazed.min(170);
    b.pos.y = b.pos.y.min((b.pos.y - 0.1).max(b.home.y));
    // 날다가 구슬에 맞아도 떨어진다.
    b.fly(0.0);
    b.over.clear();
    if b.act % 10 != act::DRIFT {
        b.act(stage(b) * 10 + act::DRIFT);
    }
}

pub(crate) fn attack(b: &mut Boss, a: &mut Arena) {
    // 다른 층에서 훔친 물건은 그 층의 규칙대로 움직인다.
    a.land(PropKind::Bale, 2, 720);
    crystal::land(a);
    clock::machines(a);
    marbles(a);
    let high = a.props.iter().any(|p| p.kind.guards());
    if high {
        // 거울이 먼저 저절로 사라졌으면 남은 바람개비만 멈춰 있어도 풀린다.
        a.unlock(b, 240);
        if b.dazed > 0 {
            return;
        }
    }
    b.guard = high;
    for l in b.layers() {
        if perform(b, a, l.act, l.level, l.ticks) {
            b.over.retain(|o| o.act != l.act);
        }
    }
    let prey = a.nearest(b.pos);
    let drift = stage(b) * 10 + act::DRIFT;
    let ring = a.stage.hollow();
    let middle = Vec3::Y * (b.home.y + if high { HIGH } else { 0.0 });
    if b.act == act::CHANGE && b.ticks == 1 {
        (b.act, b.shield) = (stage(b) * 10 + act::CHANGE, 100);
    }
    let t = b.ticks;
    if !matches!(b.act, act::DIVE | act::BLINK | act::RUSH) {
        b.face(prey);
    }
    let done = match b.act {
        act::DIVE => {
            let since = t % act::LUNGE;
            if since < act::CROUCH {
                // 덮치기 전에 방향을 굳혀 비켜설 틈을 준다.
                if since < act::AIMED {
                    b.face(prey);
                }
                b.pos.y = b.pos.y.max(b.home.y + since as f32 * 0.03);
            } else if since < 72 {
                // 벽에 닿으면 옆으로 미끄러지지 않고 멈춘다. 알린 길로만 지나간다.
                let next = b.pos + b.facing * 0.36;
                if a.stage.holds(next, 1.5) {
                    b.pos = next;
                }
                b.pos.y = (b.pos.y - 0.2).max(1.5);
            }
            t > act::LUNGE * b.level
        }
        act::BLINK => blink(b, a, prey),
        act::RUSH => rush(b, a, prey),
        act::KITE => {
            if t == 1 {
                b.fly(60.0 + 15.0 * b.level as f32);
            }
            let (sway, dip) = ((t as f32 * 0.022).sin(), (t as f32 * 0.044).sin());
            let wide = (a.east * 0.6).min(11.0);
            b.pos = b.pos.move_towards(Vec3::new(sway * wide, b.home.y + HIGH + dip * 0.6, dip * 4.0), 0.24);
            if t > 50 && t.is_multiple_of(85 - 10 * b.level) {
                fan(a, b.pos, prey, b.level + 1, 8.5);
            }
            t > 400
        }
        act::STORM => {
            if t == 1 {
                // 비를 피하느라 반쯤 빗맞혀도 혼자 떨어뜨릴 수 있는 만큼이다.
                b.fly(50.0 + 10.0 * b.level as f32);
            }
            // 걸어서 벗어날 수 있을 만큼만 빠르다.
            b.pos = b.pos.move_towards(a.stage.land(prey, 2.5).with_y(b.home.y + HIGH + 0.8), 0.07);
            let every = 26 - 4 * b.level;
            if (50..400).contains(&t) && t.is_multiple_of(every) {
                let n = (t / every) as f32;
                a.rock(b.pos + turned(n * 2.4) * (n % 3.0 * 1.5 + 0.3), 0.7, 45);
            }
            t > 440
        }
        act::STOMP => {
            // 솟았다가 찍기를 되풀이한다.
            let hop = t % act::HOP;
            // 찍은 자리에서부터 이어서 솟는다.
            b.pos.y = if hop < act::RISE { (b.home.y + hop as f32 * 0.08).min(b.pos.y + 0.1) } else { (b.pos.y - 0.4).max(1.6) };
            if hop == 41 {
                a.ring(b.pos.with_y(0.0), 7.0 + b.level as f32);
            }
            t >= act::HOP * (b.level + 1)
        }
        act::PAIR => {
            b.pos = b.pos.move_towards(perch(a, b.pos, prey, 9.0).with_y(middle.y), 0.12);
            if t == 45 && !high {
                // 서로 다른 장치 둘을 함께 멈춰야 한다.
                garden::pinwheel(a, -10.0);
                crystal::mirror(a, 10.0);
            }
            if t > 80 && t.is_multiple_of(50) {
                fan(a, b.pos, prey, 3, 8.0);
            }
            t > 90 + 50 * b.level
        }
        _ if b.act % 10 == act::CHANGE => {
            // 새 섬으로 먼저 날아가 기다린다. 다 건너오기 전에는 다치지 않는다.
            let goal = if ring { perch(a, b.pos, Vec3::ZERO, a.east * 0.65).with_y(middle.y) } else { middle };
            b.pos = b.pos.move_towards(goal, (b.pos.distance(goal) * 0.03).clamp(0.1, 1.0));
            b.shield = b.shield.max(5);
            taunt(b, a);
            t > 95 && a.gathered() || t > AWAIT
        }
        _ if b.act % 10 == act::DRIFT => {
            // 넓은 섬에서도 늘 사람 가까이로 온다. 숨을 고를 때마다 다른 쪽에 선다.
            let bob = (t as f32 * 0.08).sin() * 0.25;
            hover(b, a, prey, middle.y + bob);
            // 두건이 벗겨진 뒤에는 떠다니면서도 훌쩍인다.
            if stage(b) == 2 && t == act::SNIFF {
                fan(a, b.pos, prey, 3, 8.0);
            }
            if t > b.pause() && b.over.is_empty() {
                b.begin(PHASES[b.phase as usize]);
                if b.form() == 1 {
                    stoke(b, a);
                }
            }
            false
        }
        _ => {
            hover(b, a, prey, middle.y + 0.8);
            perform(b, a, b.act, b.level, t)
        }
    };
    if done {
        b.fly(0.0);
        b.act(drift);
    }
}

/// `prey`에게서 `far`만큼 떨어진, `from`에 가까운 땅.
fn perch(a: &Arena, from: Vec3, prey: Vec3, far: f32) -> Vec3 {
    a.stage.land(prey + (from - prey).with_y(0.0).normalize_or(Vec3::NEG_Z) * far, 2.5)
}

/// 사람 둘레의 한쪽으로 떠간다. 쪽은 동작마다 바뀌고, 구멍이 있으면 둘러 간다.
pub(crate) fn hover(b: &mut Boss, a: &Arena, prey: Vec3, high: f32) {
    let out = (-prey).with_y(0.0).normalize_or(Vec3::NEG_Z);
    let side = Quat::from_rotation_y([0.7, -0.5, 1.2, -1.1][b.beat as usize % 4]) * out;
    let goal = a.stage.land(prey + side * 7.5, 2.0).with_y(high);
    b.pos = if a.stage.hollow() { a.stage.circle(b.pos, goal, 0.17) } else { b.pos.move_towards(goal, 0.17) };
}

/// 다음 자리에서 기다리는 동안 건너오는 사람에게 하나씩 던진다. 쏘면 터진다.
pub(crate) fn taunt(b: &Boss, a: &mut Arena) {
    if b.ticks > 150 && b.ticks.is_multiple_of(TAUNT) {
        let late = a.prey.iter().copied().find(|&p| !a.stage.holds(p, 0.5) && (15.0..45.0).contains(&p.distance(b.pos)));
        if let Some(at) = late {
            a.orb(b.pos, (at - b.pos).normalize_or(Vec3::X) * 11.0, 0.5);
        }
    }
}

/// 바닥의 칸들이 달아오른다. 셋에 하나씩 빗금으로 타고, 다음에는 옆 칸이 탄다.
fn stoke(b: &Boss, a: &mut Arena) {
    let half = isles::TILE;
    let count = (a.east / half) as i32;
    let slant = if b.beat.is_multiple_of(2) { 1 } else { -1 };
    for (x, z) in (0..count).flat_map(|x| (0..count).map(move |z| (x, z))) {
        let at = Vec3::new((x * 2 + 1 - count) as f32, 0.0, (z * 2 + 1 - count) as f32) * half;
        if (x + slant * z + b.beat as i32).rem_euclid(3) == 0 && a.stage.holds(at, half * 0.7) {
            a.flame(at, half, STOKE, BURN);
        }
    }
}

/// 벤 바람의 반쪽 너비.
pub const SLASH_HALF: f32 = 2.5;

pub(crate) fn turned(turn: f32) -> Vec3 {
    Quat::from_rotation_y(turn) * Vec3::X
}

/// 사라졌다가 사람의 반대쪽에서 나타나 바람을 벤다. 끝났으면 `true`.
pub(crate) fn blink(b: &mut Boss, a: &mut Arena, prey: Vec3) -> bool {
    match b.ticks % act::FLIT {
        1 => {
            // 사람을 사이에 두고 지금 자리에서 먼 쪽으로 간다.
            let sides = (0..8).map(|n| (prey + turned(n as f32 * FRAC_PI_4) * 8.0).with_y(b.home.y));
            let inside = sides.filter(|&s| a.stage.holds(s, 1.5));
            b.mark = inside.max_by(|p, q| p.distance(b.pos).total_cmp(&q.distance(b.pos))).unwrap_or(b.home);
        }
        act::SWAP => {
            std::mem::swap(&mut b.pos, &mut b.mark);
            b.prev_pos = b.pos;
            b.face(prey);
        }
        act::SLASH => a.wave(b.pos + b.facing * 1.5, b.facing * 11.0, b.facing.cross(Vec3::Y) * SLASH_HALF),
        _ => {}
    }
    b.ticks >= act::FLIT * b.level
}

/// 끝으로 물러나 움찔거리며 속인 뒤, 길을 보이고 돌진한다. 가장 세면 벽을 차고 한 번 더 온다. 끝났으면 `true`.
fn rush(b: &mut Boss, a: &mut Arena, prey: Vec3) -> bool {
    let (t, ready) = (b.ticks, wind_up(b));
    if t <= act::RETREAT {
        let far = if prey.x > 0.0 { a.west } else { a.east };
        b.pos = b.pos.move_towards(a.stage.land(Vec3::new(far, 0.0, prey.z * 0.6), 2.5).with_y(1.5), 0.6);
        b.face(prey);
    } else if t <= ready {
        b.face(prey);
        match (t - act::RETREAT) % act::FEINT {
            24..30 => b.pos += b.facing * 0.3,
            30..36 => b.pos -= b.facing * 0.3,
            _ => {}
        }
    } else if t <= ready + act::WIND_UP {
        if t + act::LOCK <= ready + act::WIND_UP {
            b.face(prey);
        }
        // 담에 닿는 곳까지가 달릴 길이다.
        let long = (1..80).map(|n| n as f32 * 0.5).take_while(|&n| a.stage.holds(b.pos + b.facing * n, 2.0)).last().unwrap_or(0.0);
        b.mark = b.pos + b.facing * long;
    } else {
        b.pos = b.pos.move_towards(b.mark, 0.55);
        let (at, reach) = (b.pos, b.radius + MARBLE);
        let marble = |p: &&mut Prop| matches!(p.kind, PropKind::Orbit(_)) && p.flung.is_none() && (p.pos - at).with_y(0.0).length() < reach;
        if let Some(p) = a.props.iter_mut().find(marble) {
            p.life = 0;
            b.daze(TRIP);
        } else if b.pos.distance(b.mark) < 0.1 {
            if b.level < 3 {
                b.daze(CRASH);
            } else {
                (b.level, b.ticks) = (1, act::RETREAT + act::FEINT);
            }
        }
    }
    false
}

/// 날아간 지 0.5초 안에 사람에게 닿을 것은 쏘지 않는다.
fn toss(a: &mut Arena, from: Vec3, vel: Vec3) {
    let sudden = |p: &Vec3| {
        let to = (*p - from).with_y(0.0);
        (to - vel * (to.dot(vel) / vel.length_squared()).clamp(0.0, 0.5)).length() < 1.0
    };
    if !a.prey.iter().any(sudden) {
        a.orb(from.with_y(0.9), vel, 0.45);
    }
}

/// 방금 놓은 것이 무대를 다 건너갈 때까지 있게 한다.
pub(crate) fn cross(a: &mut Arena) {
    let wide = a.east - a.west;
    if let Some(h) = a.hazards.last_mut() {
        h.life = (wide / h.vel.length().max(1.0) / DT) as u32;
    }
}

/// `x`에 선 세로줄. 땅이 뻗은 데까지만 긋는다.
fn column(a: &Arena, x: f32) -> (Vec3, Vec3) {
    let deep = a.stage.deep(x);
    (Vec3::new(x, 0.0, -deep), Vec3::Z * deep * 2.0)
}

pub(crate) fn fan(a: &mut Arena, from: Vec3, at: Vec3, count: u32, speed: f32) {
    let way = (at - from).with_y(0.0).normalize_or(Vec3::Z);
    for n in 0..count {
        toss(a, from, Quat::from_rotation_y((n as f32 - (count - 1) as f32 / 2.0) * 0.36) * way * speed);
    }
}

/// 다치지 않는 줄. 곧 무언가 들이칠 자리를 알린다.
pub(crate) fn line(a: &mut Arena, at: Vec3, way: Vec3) {
    a.beam(at.with_y(0.3), way, 0.0, NOTICE + 1, NOTICE);
}

/// 유리구슬은 부서질 때까지 제 원소를 뿜는다. 바람은 겨누고, 불은 네 갈래로 튀고, 물은 머리 위로 떨어진다.
fn marbles(a: &mut Arena) {
    for (_, element) in MARBLES {
        let kind = PropKind::Orbit(element);
        a.land(kind, 3, MARBLE_LIFE);
        let ripe: Vec<Vec3> = a.props.iter().filter(|p| p.kind == kind && p.flung.is_none() && p.ticks % MARBLE_BEAT == MARBLE_BEAT - 1).map(|p| p.pos).collect();
        for at in ripe {
            let prey = a.nearest(at);
            match element {
                Element::Wind => fan(a, at, prey, 1, 9.0),
                Element::Fire => (0..4).for_each(|n| toss(a, at, turned(n as f32 * FRAC_PI_2 + FRAC_PI_4) * 7.0)),
                _ => a.rock(prey, 0.7, 50),
            }
        }
    }
}

/// 무대에서 벌어지는 동작을 한 틱 보낸다. 몸의 동작으로도 쓰고 다른 동작에 겹치기도 한다. 끝났으면 `true`.
pub(crate) fn perform(b: &Boss, a: &mut Arena, act: u32, level: u32, t: u32) -> bool {
    let width = a.east - a.west;
    // 되풀이할 때마다 왼쪽과 오른쪽을 바꾼다.
    let odd = b.beat % 2 == 1;
    let since = |start: u32, every: u32, count: u32| (t >= start && (t - start).is_multiple_of(every)).then(|| (t - start) / every).filter(|&n| n < count);
    match act {
        act::SWEEP => {
            // 한쪽 끝에서 다른 쪽 끝으로 훑으므로 거슬러 건너면 피한다.
            let (body, count) = (b.act == act::SWEEP, 3 + 2 * level);
            let edge = Vec3::new(if odd { a.west + 0.5 } else { a.east - 0.5 }, 0.0, 0.0);
            let speed = if width > 30.0 { 12.0 } else { 9.5 };
            if t == 1 && !body {
                line(a, edge.with_z(-3.0), Vec3::Z * 6.0);
            }
            if let Some(n) = since(NOTICE, 7, count) {
                let turn = (n as f32 - (count - 1) as f32 / 2.0) * if odd { 0.2 } else { -0.2 };
                if body {
                    a.orb(b.pos.with_y(1.0), Quat::from_rotation_y(turn) * b.facing * 11.5, 0.5);
                } else {
                    toss(a, edge, Quat::from_rotation_y(turn) * Vec3::X * if odd { speed } else { -speed });
                }
            }
            t > NOTICE + 7 * count + 20
        }
        act::SPIRAL => {
            if t == 1 {
                // 무대에 솟은 구슬에서 뿌린다. 깨면 그만큼 준다.
                for x in [-0.28, 0.28].map(|part| part * width) {
                    let at = Vec3::new(x, MARBLE, if odd { x * 0.4 } else { x * -0.4 });
                    a.prop(PropKind::Orbit(weakness(b)), at, MARBLE, MARBLE_HP, 260);
                }
            }
            if (50..80 + 50 * level).contains(&t) && t.is_multiple_of(15 - level) {
                let from: Vec<Vec3> = a.props.iter().filter(|p| matches!(p.kind, PropKind::Orbit(_)) && p.flung.is_none()).map(|p| p.pos).collect();
                for (n, at) in from.into_iter().enumerate() {
                    let spin = t as f32 * if n % 2 == 0 { 0.023 } else { -0.023 };
                    [0.0, PI].into_iter().for_each(|arm| toss(a, at, turned(spin + arm) * 7.0));
                }
            }
            t > 100 + 50 * level
        }
        act::BOLT => {
            // 세로줄, 그 사이를 메우는 세로줄, 가로줄의 차례다. 앞의 줄이 꺼진 자리로 옮겨 가면 된다.
            for pass in 0..level {
                let deep = a.stage.deep(0.0);
                let (step, count) = if pass < 2 { (4.5, (width / 4.5) as u32) } else { (4.5, (deep * 2.0 / 4.5) as u32) };
                if let Some(n) = since(1 + pass * 85, 6, count) {
                    let n = if odd { count - 1 - n } else { n } as f32;
                    let (at, way) = if pass < 2 {
                        column(a, a.west + 1.0 + n * step + pass as f32 * step / 2.0)
                    } else {
                        (Vec3::new(a.west, 0.0, (n + 0.5) * step - deep), Vec3::X * width)
                    };
                    a.beam(at.with_y(0.6), way, 0.0, 55, 67);
                }
            }
            t > 60 + 85 * level
        }
        act::FLOOD => {
            let deep = a.stage.deep(0.0);
            for n in 0..=level {
                let (from, way) = if (n % 2 == 1) == odd { (a.west + 0.3, 1.0) } else { (a.east - 0.3, -1.0) };
                let start = 1 + n * (100 - 8 * level);
                if t == start {
                    line(a, Vec3::new(from, 0.0, -deep), Vec3::Z * deep * 2.0);
                }
                if t == start + NOTICE {
                    a.wave(Vec3::new(from, 0.0, 0.0), Vec3::X * way * (width / 3.4).clamp(8.0, 11.0), Vec3::Z * deep);
                    cross(a);
                }
            }
            t > level * (100 - 8 * level) + NOTICE + 60
        }
        act::HAIL => {
            let every = 24 - 3 * level;
            if let Some(row) = since(20, every, 10) {
                // 줄마다 빈자리를 남긴다. 약하면 둘이다.
                let along = 3.0 + (width - 6.0) * row as f32 / 9.0;
                let x = if odd { a.west + along } else { a.east - along };
                let gap = (row * 2 + b.beat) % 4;
                let lanes = (a.stage.deep(0.0) * 2.0 / 3.4) as u32;
                for lane in (0..lanes).filter(|&lane| lane % 4 != gap && (level > 1 || lane % 4 != (gap + 1) % 4)) {
                    let at = Vec3::new(x, 0.0, (lane as f32 - (lanes - 1) as f32 / 2.0) * 3.4);
                    if !a.stage.holds(at, 0.0) {
                        continue;
                    }
                    // 마무리에서는 고리의 구멍을 비켜 한 줄이 수정 기둥으로 남아 대시로 깰 수 있다.
                    let size = if row == 2 && lane % 2 == 0 && b.form() == 3 { crystal::SEED } else { 0.95 };
                    a.rock(at, size, 55);
                }
            }
            t > 30 + every * 10
        }
        act::SOB => {
            for n in 0..=level {
                let start = 1 + n * (80 - 6 * level);
                let (from, way) = if (n % 2 == 1) == odd { (a.west + 0.5, 1.0) } else { (a.east - 0.5, -1.0) };
                // 빈 줄은 한 칸씩 옮겨 가서 따라 걸으면 된다.
                let gap = [1, 2, 3, 2][(n + b.beat) as usize % 4];
                let half = ((a.stage.deep(0.0) - 1.0) / LANE) as i32;
                for z in (-half..=half).filter(|&lane| (lane + 2).rem_euclid(5) != gap).map(|lane| lane as f32 * LANE) {
                    if t == start {
                        line(a, Vec3::new(from, 0.0, z), Vec3::X * way * 4.0);
                    }
                    if t == start + NOTICE {
                        a.orb(Vec3::new(from, 0.9, z), Vec3::X * way * (width / 3.4).clamp(8.0, 11.0), 0.45);
                        cross(a);
                    }
                }
            }
            t > level * (80 - 6 * level) + NOTICE + 40
        }
        act::GEARS => {
            // 구슬이 있는 구멍의 양쪽으로 구른다.
            if t % 80 == 20 && t < 80 * level {
                for z in [-9.5, 9.5] {
                    let x = (a.stage.deep(z) - 1.5) * if (z > 0.0) == odd { 1.0 } else { -1.0 };
                    a.prop(PropKind::Gear, Vec3::new(x, 0.8, z), 0.8, 50.0, 900);
                }
            }
            t > 80 * level + 40
        }
        _ => {
            // 하나씩 걸러 구슬이 되고 나머지는 부서진다. 사람마다 돌아가며 머리 위로 던진다.
            let marble = MARBLES[stage(b) as usize].0;
            let stolen = [garden::LAST_SEED, clock::BOMB_SEED, crystal::SEED];
            if let Some(n) = since(12, 22, level * 2) {
                let at = a.stage.land(a.prey[n as usize % a.prey.len()], 1.5);
                let size = if n % 2 == 1 { 0.9 } else if b.form() == 3 { stolen[(n / 2) as usize % 3] } else { marble };
                a.rock(at, size, 55);
            }
            t > 44 * level + 60
        }
    }
}

/// 물건을 건드렸을 때. 건드린 사람이 다치면 `true`.
pub(crate) fn touch(b: &mut Boss, a: &mut Arena, n: usize, how: Touch, who: usize) -> bool {
    let p = &mut a.props[n];
    match p.kind {
        PropKind::Orbit(element) => {
            match how {
                // 쏘면 깨져서 힘을 잃고, 몸으로 치면 도둑에게 날아간다.
                Touch::Bubble(damage, with) => {
                    p.hp -= if with == Some(element) { MARBLE_HP } else { damage };
                    if p.hp <= 0.0 {
                        p.life = 0;
                    }
                }
                Touch::Stomp | Touch::Bump => {}
                _ => (p.flung, p.life) = (Some(GIVE_BACK), p.ticks + 180),
            }
            false
        }
        PropKind::Bale | PropKind::Pinwheel => garden::touch(b, a, n, how, who),
        PropKind::Bomb | PropKind::Plate | PropKind::Gear => clock::touch(b, a, n, how, who),
        _ => crystal::touch(b, a, n, how, who),
    }
}

/// 자동 입력이 싸우며 풀 장치. 갈 자리와, 그쪽으로 쏘기만 하면 되는지.
pub(crate) fn aid(w: &World, i: usize, boss: &Boss) -> Option<(Vec3, bool)> {
    dodge(w, i, boss).map(|goal| (goal, false)).or_else(|| crystal::aid(w, i, boss)).or_else(|| garden::aid(w, i, boss)).or_else(|| clock::aid(w, i, boss))
}

/// 그대로 있으면 곧 맞을 때 가장 오래 안전한 쪽. 여럿이 겹쳐 오므로 하나씩 피해서는 모자란다. 뛰어넘을 것은 보지 않는다.
fn dodge(w: &World, i: usize, boss: &Boss) -> Option<Vec3> {
    let (p, floor) = (w.players[i].as_ref()?, w.level.floor.as_ref()?);
    let hits = |h: &Hazard, at: Vec3, soon: f32| {
        let left = |tick: u32| (tick as f32 - h.ticks as f32) * DT - soon;
        match h.kind {
            HazardKind::Orb => (h.pos + h.vel * soon - at).length() < h.size + RADIUS + 0.2,
            HazardKind::Rock => (-0.65..-0.35).contains(&left(h.life)) && (h.pos - at).with_y(0.0).length() < h.size + 0.6,
            // 도는 빛줄기는 뛰어넘는다.
            HazardKind::Beam => h.turn == 0.0 && h.wait < h.life && left(h.wait) < 0.05 && left(h.life) > -0.05 && h.gap(at).with_y(0.0).length() < h.size + 0.6,
            HazardKind::Flame => left(h.wait) < 0.05 && left(h.life) > -0.05 && h.tile(at) < 0.6,
            HazardKind::Twister => left(h.wait) < 0.0 && (h.pos + h.vel * soon - at).with_y(0.0).length() < h.size + RADIUS + 0.3,
            _ => false,
        }
    };
    // 덮치거나 돌진하는 몸이 `at`을 지나는 때와 겹치는지. 방향을 굳힌 다음부터 본다.
    let charge = match boss.act {
        // 아리 공주도 이 함수를 쓰는데 동작의 번호가 다르다.
        _ if boss.kind != Place::Heart => None,
        act::DIVE => (boss.ticks % act::LUNGE >= act::AIMED).then(|| (act::CROUCH as f32 - (boss.ticks % act::LUNGE) as f32, 0.36)),
        act::RUSH => Some((wind_up(boss) + act::WIND_UP) as f32 - boss.ticks as f32).filter(|&left| left <= act::LOCK as f32).map(|left| (left, 0.55)),
        _ => None,
    };
    let run_over = |at: Vec3, soon: f32| charge.is_some_and(|(left, speed)| {
        let to = (at - boss.pos).with_y(0.0);
        let along = to.dot(boss.facing);
        // 다음 0.1초 사이에 지나가는 곳까지 본다. 뛰쳐나가기 전에는 다치지 않는다.
        let gone = (soon / DT - left.max(0.0)) * speed;
        gone > 0.0 && (gone - 2.5..gone + 4.0).contains(&along) && (to - boss.facing * along).length() < boss.radius + RADIUS + 0.3
    });
    let safe = |wish: Vec3| {
        let (mut at, mut vel) = (p.pos, p.vel.with_y(0.0));
        (1..15).map(|n| n as f32 * 0.1).find(|&soon| {
            vel = vel.move_towards(wish, 1.0);
            at += vel * 0.1;
            !floor.stage.holds(at, 0.6) || run_over(at, soon) || floor.hazards.iter().any(|h| hits(h, at, soon))
        }).unwrap_or(2.0)
    };
    let still = safe(Vec3::ZERO);
    let ways = (0..8).map(|n| turned(n as f32 * FRAC_PI_4) * 9.0);
    // 비슷하면 가던 쪽으로 가야 제자리에서 떨지 않는다.
    let score = |way: Vec3| safe(way) + way.dot(p.vel) * 0.01;
    let best = ways.max_by(|a, b| score(*a).total_cmp(&score(*b)))?;
    (still < 2.0 && safe(best) > still).then_some(p.pos + best)
}

/// 지금 해야 할 일. 화면 아래에 뜬다.
pub(crate) fn hint(b: &Boss, props: &[Prop]) -> Option<&'static str> {
    let guards = || props.iter().filter(|p| p.kind.guards());
    if guards().count() == 2 {
        return Some(if guards().any(|p| p.down > 0) { "남은 하나도 어서 멈춰라!" } else { "거울과 바람개비를 함께 멈춰라" });
    }
    let marbles = props.iter().any(|p| matches!(p.kind, PropKind::Orbit(_)) && p.flung.is_none());
    match b.act {
        act::KITE => Some("바람을 탔다! 쏴서 떨어뜨려라"),
        act::STORM if marbles => Some("구슬을 굴려 쳐 먹구름을 맞혀라"),
        act::STORM => Some("비를 피하며 먹구름을 쏴라"),
        act::BLINK => Some("사라졌다! 소용돌이를 조심해라"),
        act::RUSH if b.ticks <= wind_up(b) => Some("움찔은 속임수다. 기다려라"),
        act::RUSH => Some("옆으로 비켜 벽에 박게 해라"),
        act::BOLT => Some("빛나는 줄 사이에 서라"),
        act::SOB => Some("눈물이 없는 줄로 피해라"),
        act::FLOOD => Some("밀려오는 물결을 뛰어넘어라"),
        _ if marbles => Some("구슬을 쏴 깨거나 굴러 쳐라"),
        // 다른 층의 도움말은 그 층의 동작 번호도 보므로 물건이 섞이는 마무리에서만 묻는다.
        _ if b.form() == 3 => crystal::hint(b, props).or_else(|| clock::hint(b, props)).or_else(|| garden::hint(b, props)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::bot::{leap, line_up};
    use super::layout::*;
    use super::*;
    use crate::castle::walk;
    use crate::level::Look;
    use crate::rpg::{FLAME, GUST, TIDE};
    use crate::rooms::Bot;
    use crate::{DT, Input, RADIUS};

    fn heart(players: usize) -> World {
        let mut w = World::new(level());
        [GUST, FLAME, TIDE].into_iter().for_each(|weapon| w.party.own(weapon));
        w.party.cleared = vec![Place::Garden, Place::Clock, Place::Crystal];
        (0..players).for_each(|i| w.join(i));
        w
    }

    fn run(w: &mut World, seconds: u32) -> bool {
        let end = w.tick + seconds * 60;
        while w.finished.is_none() && w.tick < end {
            w.step([w.bot(0), w.bot(1)]);
        }
        w.finished.is_some()
    }

    fn at(w: &World) -> String {
        let at: Vec<_> = w.players.iter().flatten().map(|p| p.pos.to_string()).collect();
        format!("{at:?} 보스 {:?}", w.level.floor.as_ref().unwrap().boss.as_ref().map(|b| b.hp))
    }

    /// 긴 층이라 여러 번 돌리는 시험은 나눠서 한꺼번에 돌린다.
    fn each<T: Sync, R: Send>(items: &[T], run: impl Fn(&T) -> R + Sync) -> Vec<R> {
        let run = &run;
        std::thread::scope(|s| {
            let parts: Vec<_> = items.chunks(items.len().div_ceil(8)).map(|part| s.spawn(move || part.iter().map(run).collect::<Vec<_>>())).collect();
            parts.into_iter().flat_map(|part| part.join().unwrap()).collect()
        })
    }

    /// 한 번의 기절 수는 톱니와 만나는 박자에 따라 달라지므로 여러 박자의 평균을 본다.
    /// 눈의 둘레의 모퉁이에서 온 쪽으로 걸어 나가도 아래 바퀴의 길로 떨어지지 않는다.
    #[test]
    fn corners_of_the_eye_have_no_way_down() {
        for turn in 0..layout::TURNS {
            for w0 in [-4.0, 0.0, 4.0] {
                let mut w = heart(1);
                w.drain = false;
                w.level.enemies.clear();
                w.players[0].as_mut().unwrap().seat(round(turn, 4.0, w0, ledge(turn) + RADIUS), Vec3::X);
                for t in 0..240 {
                    let p = w.players[0].as_ref().unwrap();
                    let bot = Bot::new(&w, 0, p);
                    // 걷기만 해도, 뛰면서 가도 같다.
                    let input = Input { jump: t % 60 < 30, ..bot.walk(p.pos - heading(turn + 3) * 9.0) };
                    w.step([input, Input::default()]);
                    let low = w.players[0].as_ref().unwrap().pos.y;
                    assert!(low > ledge(turn), "{turn} {w0} {low}");
                }
            }
        }
    }

    fn finishes(players: usize) {
        let faints = each(&[0, 1, 2, 3, 4, 5, 6, 7], |late| {
            let mut w = heart(players);
            (w.tick, w.entered) = (late * 17, late * 17);
            assert!(run(&mut w, 600), "{players}인 {}", at(&w));
            println!("{players}인 {:.1}초, 추락 {}, 기절 {}", w.finished.unwrap() as f32 / 60.0, w.falls, w.faints);
            w.faints
        });
        assert!(faints.iter().sum::<u32>() < 8 * 3, "{faints:?}");
    }

    #[test]
    fn heart_can_be_finished_alone() {
        finishes(1);
    }

    #[test]
    fn heart_can_be_finished_together() {
        finishes(2);
    }

    /// 이정표가 방마다 몇 번부터인지.
    const CAMPS: [usize; 9] = [0, 3, 7, 12, 17, 18, 24, 29, 37];

    /// 이정표 `camp`에서 시작한다. 거기까지 오는 동안 켰을 것은 켜 둔다.
    fn from_camp(players: &[usize], camp: usize) -> World {
        let mut w = heart(0);
        w.level.floor_mut().camp = Some(camp);
        for (group, since) in [(YARD, 3), (LAMPS, 7), (RINGS, 7), (WINDOW, 14), (MEET, 18), (TOWERS, 22), (SOUTH, 23), (NORTH, 23)] {
            w.level.switches.iter_mut().filter(|s| s.group == group && camp >= since).for_each(|s| s.on_until = u32::MAX);
        }
        // 홀의 팔 끝에 있으면 그 팔의 문은 이미 열었다.
        for b in w.level.blocks.iter_mut().filter(|b| [4, 5].contains(&camp) && b.center.x < SHAFT && matches!(b.look, Look::Sealed(Element::Wind | Element::Fire))) {
            b.remove();
        }
        players.iter().for_each(|&i| w.join(i));
        w
    }

    /// `room`번 방을 지날 때까지 돌리고, `flip`의 틱에는 그 사람이 들어오거나 나간다. 방마다 걸린 초와 걸은 거리를 돌려준다.
    fn walk_on(w: &mut World, flip: Option<(u32, usize)>, room: usize, seconds: u32) -> Result<([f32; 9], f32), String> {
        let (mut spent, mut walked) = ([0.0; 9], 0.0);
        let end = w.tick + seconds * 60;
        while w.finished.is_none() && w.room() != Some(room) {
            if w.tick >= end {
                return Err(format!("{flip:?} {}번 방 {}", w.room().unwrap(), at(w)));
            }
            if let Some((_, i)) = flip.filter(|f| f.0 == w.tick) {
                if w.players[i].is_some() { w.leave(i) } else { w.join(i) }
            }
            w.step([w.bot(0), w.bot(1)]);
            let steps = w.players.iter().flatten().map(|p| p.pos.distance(p.prev_pos)).filter(|&s| s < 1.0);
            walked += steps.fold(0.0, f32::max);
            spent[w.room().unwrap()] += DT;
        }
        Ok((spent, walked))
    }

    /// 방마다 이정표마다 시작해 그 방을 끝까지 지난다.
    fn every_camp(players: &[usize]) {
        let mut stuck = vec![];
        for camp in 0..CAMPS[8] {
            let room = CAMPS.iter().rposition(|&first| first <= camp).unwrap();
            let mut w = from_camp(players, camp);
            assert_eq!(w.room(), Some(room), "{camp}");
            match walk_on(&mut w, None, room + 1, 90) {
                Ok((spent, walked)) => println!("{players:?} 이정표 {camp}: {room}번 방 {:.0}초, {walked:.0}m, 떨어짐 {}, 기절 {}", spent[room], w.falls, w.faints),
                Err(at) => stuck.push(format!("이정표 {camp} {at}")),
            }
        }
        assert!(stuck.is_empty(), "{players:?} {stuck:#?}");
    }

    #[test]
    fn first_player_passes_every_room_from_every_camp() {
        every_camp(&[0]);
    }

    #[test]
    fn second_player_passes_every_room_from_every_camp() {
        every_camp(&[1]);
    }

    #[test]
    fn both_pass_every_room_from_every_camp() {
        every_camp(&[0, 1]);
    }

    #[test]
    fn walks_through_every_room() {
        for players in [&[0][..], &[1], &[0, 1]] {
            let mut w = from_camp(players, 0);
            let (spent, walked) = walk_on(&mut w, None, 8, 400).unwrap();
            println!("{players:?} 방마다 {spent:.0?}초, 합 {:.0}초, 걸은 거리 {walked:.0}m, 떨어짐 {}, 기절 {}", spent.iter().sum::<f32>(), w.falls, w.faints);
            assert!(walked > 1200.0 && w.level.floor.as_ref().unwrap().visited[..8].iter().all(|&v| v));
        }
    }

    /// 방마다 여러 때에 한 사람이 들어오거나 나가도 그 방을 지난다.
    fn flips(players: &[usize], i: usize) {
        each(&[0, 7, 1, 6, 2, 5, 3, 4], |&room| {
            for tick in (60..2900).step_by(230) {
                walk_on(&mut from_camp(players, CAMPS[room]), Some((tick, i)), room + 1, 200).unwrap();
            }
        });
    }

    #[test]
    fn first_player_may_leave_any_time() {
        flips(&[0, 1], 0);
    }

    #[test]
    fn second_player_may_leave_any_time() {
        flips(&[0, 1], 1);
    }

    #[test]
    fn someone_may_join_any_time() {
        flips(&[0], 1);
        flips(&[1], 0);
    }

    /// 어느 순간에 끊어도 이어서 갈 수 있어야 한다. 사람 수가 바뀌어도 그렇다. 다음 방부터는 그 방에서 끊은 기록이 맡는다.
    fn no_save_leaves_you_stuck(players: usize) {
        let mut w = heart(players);
        let mut saves = vec![w.save()];
        while !run(&mut w, 2) {
            saves.push(w.save());
        }
        let numbers: Vec<usize> = (0..saves.len()).collect();
        let stuck = each(&numbers, |&n| {
            let mut again = World::new(level());
            assert!(again.restore(&saves[n]));
            let resumed = if n % 3 == 2 { 3 - players } else { players };
            (0..resumed).for_each(|i| again.join(i));
            let room = again.room().unwrap();
            walk_on(&mut again, None, room + 1, 240).err().map(|at| format!("{players}인 {}초 {resumed}인으로 {at}", n * 2))
        });
        let stuck: Vec<_> = stuck.into_iter().flatten().collect();
        assert!(stuck.is_empty(), "{stuck:#?}");
    }

    #[test]
    fn no_save_leaves_one_stuck() {
        no_save_leaves_you_stuck(1);
    }

    #[test]
    fn no_save_leaves_two_stuck() {
        no_save_leaves_you_stuck(2);
    }

    /// 구르는 방은 어디에 서 있든 사람을 다치게 하거나 밖으로 흘리지 않고 다음 바닥에 내려놓는다. 두 번 굴러야 나가는 문이 열린다.
    #[test]
    fn the_rolling_room_sets_everyone_on_the_next_floor() {
        let spots: Vec<_> = (0..7).flat_map(|x| (0..7).map(move |z| (x as f32 * 4.6 + 1.2, z as f32 * 4.0 - 12.0))).collect();
        each(&spots, |&(x, z)| {
            let mut w = from_camp(&[0], CAMPS[3] + 2);
            for turned in 1..=drum::TURNS {
                let from = w.level.ground_below(Vec3::new(drum::WEST + x, 8.0, z)).unwrap();
                let p = w.players[0].as_mut().unwrap();
                (p.pos, p.vel) = (Vec3::new(drum::WEST + x, 8.6 - from.dist, z), Vec3::ZERO);
                wait(&mut w, 30);
                let tick = w.tick;
                w.level.switches.iter_mut().filter(|s| s.group == SPIN).for_each(|s| s.on_until = tick + 5);
                wait(&mut w, drum::TURN + 90);
                let drum = w.level.floor_mut().drum.clone().unwrap();
                assert_eq!((drum.turned, drum.ticks), (turned, 0), "{x} {z}");
                let p = w.players[0].as_ref().unwrap();
                let inside = (p.pos - drum::AXIS).with_x(0.0).abs().max_element() < drum::HALF;
                assert!(inside && p.ground.is_some() && w.falls == 0, "{x} {z} {}", at(&w));
                let bars = w.level.blocks[drum.bars.0].clone();
                let top = bars.center.y + bars.half.y;
                assert_eq!(top < 0.0, turned == drum::TURNS);
                // 다 굴리기 전에는 문이 꽉 막혀 있어 뛰어넘을 틈이 없다.
                assert!(turned == drum::TURNS || top >= drum::DOOR[1] - 0.01, "{top}");
            }
        });
    }

    /// 방울에 든 채로 방이 굴러도 가구 속이 아니라 빈 바닥에 내려선다.
    #[test]
    fn a_bubble_in_the_rolling_room_lands_on_open_floor() {
        for (x, z) in [(11.5, 5.3), (19.5, -5.2), (19.5, 5.3), (21.5, 5.3)] {
            for turned in 0..drum::TURNS {
                let mut w = from_camp(&[0, 1], CAMPS[3] + 2);
                for turn in 0..=turned {
                    let door = Vec3::new(drum::WEST + 1.5, 0.5, 0.0);
                    (0..2).for_each(|i| w.players[i].as_mut().unwrap().seat(door, Vec3::X));
                    if turn == turned {
                        let p = w.players[0].as_mut().unwrap();
                        p.enter_bubble();
                        p.safe = Vec3::new(drum::WEST + x, 0.5, z);
                    }
                    let tick = w.tick;
                    w.level.switches.iter_mut().filter(|s| s.group == SPIN).for_each(|s| s.on_until = tick + 5);
                    wait(&mut w, drum::TURN + 240);
                }
                let p = w.players[0].as_ref().unwrap();
                assert!(p.active() && p.ground.is_some() && w.falls == 0 && (drum::WEST..drum::WEST + drum::LONG).contains(&p.pos.x), "{x} {z} {turned} {}", at(&w));
            }
        }
    }

    /// 남쪽으로 떨어져 나간 뜰의 길은 뛰기만으로 끝까지 이어진다.
    #[test]
    fn the_southern_yards_lead_back_to_the_main_way() {
        let courts = [(30.0, 1.4, 14.0), (41.8, 3.4, 16.0), (52.0, 5.2, 16.0), (64.5, 5.2, 16.0), (91.0, 9.0, 9.0), (95.0, 8.4, -4.0)].map(|(x, y, z)| Vec3::new(COURT + x, y, z));
        let gardens = [(8.0, 1.4, 14.0), (20.5, 3.6, 15.0), (31.0, 5.8, 14.0), (40.0, 2.6, 12.0), (40.0, 0.0, 3.0)].map(|(x, y, z)| Vec3::new(MEMORY + x, y, z));
        for (from, path) in [(Vec3::new(COURT + 30.0, 0.5, 4.0), &courts[..]), (Vec3::new(MEMORY + 8.0, 0.5, 4.0), &gardens[..])] {
            let mut w = heart(1);
            w.level.enemies.clear();
            w.players[0].as_mut().unwrap().pos = from;
            for &goal in path {
                let there = |w: &World| {
                    let p = w.players[0].as_ref().unwrap();
                    p.ground.is_some() && (p.pos.y - RADIUS - goal.y).abs() < 0.3 && (p.pos - goal).with_y(0.0).length() < 1.6
                };
                for _ in 0..60 * 30 {
                    if there(&w) {
                        break;
                    }
                    let feet = w.players[0].as_ref().unwrap().pos;
                    // 떠도는 조각은 다가왔을 때 올라타고, 건너편에 닿을 때까지 실려 간다.
                    let stone = w.level.floor_mut().movers.iter().find(|m| m.from.x == COURT + 69.5).map(|m| m.block).map(|n| w.level.blocks[n].center);
                    let input = match stone.filter(|_| goal.y == 9.0) {
                        Some(at) if feet.x < COURT + 66.5 && at.x > COURT + 71.0 => Input { stick: walk(&w, 0, Vec3::new(COURT + 64.5, 5.2, 16.0)), ..Default::default() },
                        Some(at) if at.x < COURT + 81.0 => leap(&w, 0, at + Vec3::Y * 0.35),
                        _ => leap(&w, 0, goal),
                    };
                    w.step([input, Input::default()]);
                }
                assert!(there(&w), "{goal} {}", at(&w));
            }
            assert_eq!(w.falls, 0);
        }
    }

    /// 숨은 다락은 물의 대롱이 있어야만 오른다.
    #[test]
    fn loft_needs_the_tide_wand() {
        for (weapon, reached) in [(GUST, false), (TIDE, true)] {
            let mut w = heart(1);
            w.level.enemies.clear();
            w.heroes[0].weapon = weapon;
            let (low, high) = (Vec3::new(4.8, 1.35, -4.8), Vec3::new(7.6, 3.55, -4.8));
            let mut top: f32 = 0.0;
            for _ in 0..60 * 20 {
                let p = w.players[0].as_ref().unwrap();
                let (at, feet) = (p.pos, p.pos.y - RADIUS);
                let on = |step: Vec3| feet > step.y - 0.1 && (at - step).with_y(0.0).length() < 1.7;
                let middle = Vec3::Y * 0.35;
                let grown = |step: Vec3| w.level.blocks.iter().any(|b| b.look == Look::Found && b.center.distance(step - middle) < 0.1);
                let input = if feet > LOFT - 0.1 {
                    Input { jump: p.vel.y > 0.0, stick: walk(&w, 0, Vec3::new(14.0, 0.0, -5.4)), ..Default::default() }
                } else if !grown(low) || on(low) && !grown(high) {
                    let from = if grown(low) { low } else { Vec3::new(2.4, 0.0, -4.8) };
                    let target = if grown(low) { high - middle } else { low - middle };
                    let (stick, aimed) = line_up(&w, 0, from, target);
                    Input { stick, attack: aimed, jump: aimed && grown(low), ..Default::default() }
                } else if on(low) || p.ground.is_none() && at.x > 5.0 && at.x < 7.0 {
                    leap(&w, 0, high)
                } else if on(high) || feet > 3.0 {
                    leap(&w, 0, Vec3::new(11.0, LOFT, -5.0))
                } else {
                    leap(&w, 0, low)
                };
                w.step([input, Input::default()]);
                top = top.max(if w.players[0].as_ref().unwrap().ground.is_some() { feet } else { 0.0 });
            }
            assert_eq!(top > LOFT - 0.2, reached, "{top} {}", at(&w));
        }
    }

    /// 승강기가 내려올 때 밑에 있어도 바닥으로 빠지지 않는다.
    #[test]
    fn lift_does_not_bury_anyone() {
        let mut w = heart(1);
        for spot in [Vec3::new(54.8, 0.5, 0.6), Vec3::new(52.6, 0.5, -4.6), Vec3::new(56.0, 0.5, 0.0)] {
            let spot = spot + Vec3::X * OLD;
            w.players[0].as_mut().unwrap().pos = spot;
            (0..900).for_each(|_| w.step([Input::default(); 2]));
            assert!(w.falls == 0 && w.players[0].as_ref().unwrap().pos.y > 0.4, "{spot} {}", at(&w));
        }
    }

    use crate::boss::tests::{arena, carry, footing, spot, staged};

    fn thief(w: &mut World) -> &mut Boss {
        w.level.floor_mut().boss.as_mut().unwrap()
    }

    fn stage(form: usize, beat: (u32, u32), who: &[usize]) -> World {
        staged(Place::Heart, [0, 3, 6, 8][form], beat, who)
    }

    fn wait(w: &mut World, ticks: u32) {
        (0..ticks).for_each(|_| w.step([Input::default(); 2]));
    }

    fn at_prop(w: &World, kind: PropKind) -> Vec<Vec3> {
        w.level.floor.as_ref().unwrap().props.iter().filter(|p| p.kind == kind).map(|p| p.pos).collect()
    }

    #[test]
    fn heart_follows_the_curve() {
        crate::boss::tests::follows_the_curve(&PHASES, weight, 30);
    }

    /// 앞 단계에 없던 것이 단계마다 처음 두 동작 안에 나온다. 비틀거리게 되는 동작은 돌아서 이어질 때도 잇닿지 않는다.
    #[test]
    fn every_phase_brings_something_new_and_never_chains_falls() {
        let falls = |beat: &Beat| matches!(beat[0].0, act::KITE | act::RUSH | act::STORM | act::PAIR);
        for (n, beats) in PHASES.iter().enumerate() {
            assert!((0..beats.len()).all(|i| !(falls(&beats[i]) && falls(&beats[(i + 1) % beats.len()]))), "{}단계", n + 1);
            let acts = |beat: &Beat| beat.iter().map(|a| a.0).collect::<Vec<_>>();
            let before: Vec<_> = if n > 0 { PHASES[n - 1].iter().map(acts).collect() } else { vec![] };
            assert!(beats[..2].iter().any(|beat| !before.contains(&acts(beat))), "{}단계", n + 1);
        }
    }

    /// 던진 것은 모습마다 다른 물건이 되고, 다른 보스의 물건은 마무리에만 나온다. 몸으로 치면 모두 되돌아간다.
    #[test]
    fn thrown_things_can_be_given_back() {
        use PropKind::{Bale, Bomb, Orbit, Pillar};
        let all = [Bale, Bomb, Pillar, Orbit(Element::Wind), Orbit(Element::Fire), Orbit(Element::Water)];
        for (form, kinds) in [(0, &all[3..4]), (1, &all[4..5]), (2, &all[5..]), (3, &all[..3])] {
            let mut w = stage(form, (form.min(2) as u32 * 10 + act::THROW, 3), &[0]);
            wait(&mut w, 190);
            for kind in all {
                assert_eq!(!at_prop(&w, kind).is_empty(), kinds.contains(&kind), "{form} {kind:?}");
            }
            for &kind in kinds {
                let n = w.level.floor_mut().props.iter().position(|p| p.kind == kind && p.flung.is_none()).unwrap();
                w.touch(n, Touch::Dash, 1);
                assert!(w.level.floor_mut().props[n].flung.is_some(), "{kind:?}");
            }
            let hp = thief(&mut w).hp;
            wait(&mut w, 60);
            assert!(thief(&mut w).hp < hp && thief(&mut w).dazed > 0, "{form}");
        }
    }

    /// 구슬은 방울 셋이나 같은 원소의 방울 하나로 깨지고, 그러면 나선이 멎는다.
    #[test]
    fn broken_marbles_stop_the_spiral() {
        for (element, shots) in [(None, 3), (Some(Element::Fire), 1)] {
            let mut w = stage(1, (act::SPIRAL, 3), &[0]);
            wait(&mut w, 60);
            let orbs = |w: &World| w.level.floor.as_ref().unwrap().hazards.len();
            assert!(orbs(&w) > 0);
            for at in at_prop(&w, PropKind::Orbit(Element::Fire)) {
                (0..shots).for_each(|_| assert!(w.shoot_prop(at, 0.3, 10.0, element, 0)));
                assert!(!w.shoot_prop(at, 0.3, 10.0, element, 0));
            }
            let left = orbs(&w);
            wait(&mut w, 60);
            assert!(orbs(&w) <= left);
        }
    }

    #[test]
    fn hail_leaves_a_row_of_pillars_only_in_the_finale() {
        for (form, pillars) in [(2, 0), (3, 3)] {
            let mut w = stage(form, (act::HAIL, 2), &[0]);
            wait(&mut w, 190);
            assert_eq!(at_prop(&w, PropKind::Pillar).len(), pillars);
        }
    }

    /// 날 때 방울을 맞으면 떨어지고, 맞지 않아도 제 힘으로 내려와 다시 쏠 힘을 남기지 않는다. 구슬에 맞아도 떨어진다.
    #[test]
    fn flights_end_by_bubbles_marbles_or_themselves() {
        for (form, flight) in [(0, act::KITE), (2, act::STORM)] {
            let mut w = stage(form, (flight, 1), &[0]);
            wait(&mut w, 60);
            for _ in 0..9 {
                let at = thief(&mut w).pos;
                w.strike_boss(10.0, None, at);
            }
            assert!(thief(&mut w).dazed > 100, "{flight}");
            wait(&mut w, 2);
            assert!(thief(&mut w).act % 10 == act::DRIFT && thief(&mut w).grip == 0.0);

            let mut w = stage(form, (flight, 1), &[0]);
            wait(&mut w, 445);
            assert!(thief(&mut w).act != flight && thief(&mut w).grip == 0.0 && thief(&mut w).dazed == 0);

            let mut w = stage(form, (flight, 1), &[0]);
            w.level.floor_mut().hazards.clear();
            wait(&mut w, 60);
            let element = weakness(thief(&mut w));
            let size = MARBLES.iter().find(|m| m.1 == element).unwrap().0;
            let at = spot(&w, Vec3::new(-6.0, 0.0, 0.0));
            let floor = w.level.floor_mut();
            let mut a = Arena { prey: vec![], hazards: &mut floor.hazards, props: &mut floor.props, solo: true, push: Vec3::ZERO, west: 0.0, east: 0.0, stage: &floor.stage };
            a.rock(at, size, 0);
            wait(&mut w, 40);
            let n = w.level.floor_mut().props.iter().position(|p| p.kind == PropKind::Orbit(element)).unwrap();
            w.touch(n, Touch::Roll, 0);
            wait(&mut w, 60);
            assert!(thief(&mut w).act != flight && thief(&mut w).grip == 0.0, "{flight}");
        }
    }

    /// 속임수에는 다치지 않고, 진짜 돌진은 벽에 박아 비틀거린다. 구슬에 걸리면 더 오래 그런다.
    #[test]
    fn a_rush_hurts_only_for_real_and_ends_in_a_crash() {
        for (level, marble) in [(1, false), (2, false), (3, false), (1, true)] {
            let mut w = stage(1, (act::RUSH, level), &[0]);
            let ready = wind_up(thief(&mut w)) + act::WIND_UP;
            for _ in 0..ready - 1 {
                assert!(!rams(thief(&mut w)));
                wait(&mut w, 1);
            }
            if marble {
                let b = thief(&mut w);
                let at = b.pos.lerp(b.mark, 0.5).with_y(MARBLE);
                w.level.floor_mut().props.clear();
                let floor = w.level.floor_mut();
                let mut a = Arena { prey: vec![], hazards: &mut floor.hazards, props: &mut floor.props, solo: true, push: Vec3::ZERO, west: 0.0, east: 0.0, stage: &floor.stage };
                a.prop(PropKind::Orbit(Element::Fire), at, MARBLE, MARBLE_HP, 900);
            }
            wait(&mut w, 2);
            assert!(rams(thief(&mut w)));
            wait(&mut w, if level == 3 { 230 } else { 60 });
            let dazed = thief(&mut w).dazed;
            assert!(dazed > 0 && (dazed > CRASH) == marble, "{level} {marble} {dazed}");
        }
    }

    /// 덮치거나 찍기 전에는 곁에 있어도 다치지 않고, 덮칠 때는 벽에서 미끄러지지 않고 굳힌 방향으로만 간다.
    #[test]
    fn a_body_warns_before_it_hurts_and_keeps_to_its_lane() {
        for (form, act, free) in [(0, act::DIVE, act::CROUCH), (1, act::STOMP, act::RISE)] {
            let mut w = stage(form, (act, 1), &[0]);
            let hp = w.heroes[0].hp;
            for _ in 0..free - 1 {
                let at = thief(&mut w).pos;
                let p = w.players[0].as_mut().unwrap();
                (p.pos, p.invulnerable) = (at.with_y(0.5), 0);
                wait(&mut w, 1);
            }
            assert!(w.heroes[0].hp > hp - 5.0, "{act}");
        }
        for (x, z) in [(-7.0, 6.0), (-7.0, -6.0), (11.0, 6.0), (-12.0, 0.0)] {
            let mut w = stage(0, (act::DIVE, 1), &[0]);
            let at = spot(&w, Vec3::new(x, 0.5, z));
            w.players[0].as_mut().unwrap().pos = at;
            wait(&mut w, act::CROUCH - 1);
            let (from, way) = (thief(&mut w).pos, thief(&mut w).facing);
            wait(&mut w, 38);
            let to = (thief(&mut w).pos - from).with_y(0.0);
            assert!(to.length() > 1.0 && (to - way * to.dot(way)).length() < 0.05, "{x} {z} {to}");
        }
    }

    /// 어디에 서 있든 갑자기 다치지 않는다. 처음 보인 뒤 0.5초가 지나야 닿거나, 줄이 먼저 자리를 알린다.
    #[test]
    fn nothing_hits_within_half_a_second_of_showing() {
        let layers = [(0, act::SWEEP), (0, act::THROW), (1, act::SPIRAL), (1, act::BOLT), (2, act::HAIL), (2, act::SOB), (2, act::FLOOD), (0, act::BLINK), (0, act::KITE), (2, act::STORM), (1, act::STOMP), (3, act::HAIL), (3, act::FLOOD), (3, act::SWEEP)];
        for ((form, act), level) in layers.into_iter().flat_map(|a| [1, 2, 3].map(|l| (a, l))) {
            for spot in footing(&stage(form, (act, level), &[0])) {
                let mut w = stage(form, (act, level), &[0]);
                // 몸으로 하는 `SWEEP`는 장갑을 들어 알리므로 겹친 것만 본다.
                if act == act::SWEEP {
                    let b = thief(&mut w);
                    b.act(act::DRIFT);
                    b.over = vec![crate::boss::Layer { act, level, ticks: 0 }];
                }
                let mut told: Vec<Vec3> = vec![];
                for _ in 0..300 {
                    w.players[0].as_mut().unwrap().pos = spot;
                    wait(&mut w, 1);
                    let floor = w.level.floor.as_ref().unwrap();
                    told.extend(floor.hazards.iter().filter(|h| h.wait > h.life).map(|h| h.pos));
                    for h in floor.hazards.iter().filter(|h| h.touches(spot)) {
                        let from = h.pos - h.vel * (h.ticks as f32 * DT);
                        let near = told.iter().any(|t| (t.x - from.x).abs() < 1.0);
                        assert!(h.ticks >= 30 || near || matches!(act, act::BLINK | act::STOMP), "{act} {level} {spot} {h:?}");
                    }
                }
            }
        }
    }

    /// 마무리의 바람개비와 거울을 `gap`틱 사이로 멈추면 보호가 풀리는지.
    fn breaks(who: &[usize], gap: u32) -> bool {
        let mut w = stage(3, (act::PAIR, 1), who);
        wait(&mut w, 50);
        let shoot = |w: &mut World, kind, who: usize| {
            let at = at_prop(w, kind)[0];
            (0..5).for_each(|_| {
                w.shoot_prop(at, 0.3, 10.0, None, who);
            });
        };
        assert!(thief(&mut w).guard);
        shoot(&mut w, PropKind::Pinwheel, who[0]);
        for _ in 0..gap {
            thief(&mut w).ticks = 50;
            wait(&mut w, 1);
        }
        assert!(thief(&mut w).guard);
        shoot(&mut w, PropKind::Mirror, *who.last().unwrap());
        !thief(&mut w).guard && thief(&mut w).dazed > 0
    }

    #[test]
    fn the_last_guard_needs_two_different_devices() {
        for (who, gap, broke) in [(&[0][..], 600, true), (&[1], 600, true), (&[0, 1], 150, true), (&[0, 1], 220, false)] {
            assert_eq!(breaks(who, gap), broke, "{who:?} {gap}");
        }
    }

    /// 장치를 하나도 풀지 않고 보스만 맞혀도 끝난다. 장치 둘을 멈추는 것은 마무리뿐이고, 도움말은 늘 화면에 들어간다.
    #[test]
    fn plain_bubbles_always_win_in_the_end() {
        let mut w = stage(0, (act::DRIFT, 1), &[0]);
        let mut seen = std::collections::BTreeSet::new();
        for tick in 0..60 * 600 {
            wait(&mut w, 1);
            w.players[0].as_mut().unwrap().invulnerable = 100;
            carry(&mut w);
            let at = thief(&mut w).pos;
            if tick % 40 == 0 {
                w.strike_boss(10.0, None, at);
            }
            let floor = w.level.floor_mut();
            let b = floor.boss.as_ref().unwrap();
            if b.hp <= 0.0 {
                assert!(seen.into_iter().eq(0..10));
                return;
            }
            seen.insert(b.phase);
            assert!(b.phase >= 8 || !b.guard);
            assert!(b.hint(&floor.props).is_none_or(|h| h.chars().count() <= 22));
        }
        panic!("이기지 못했다 {}", at(&w));
    }

    /// 바람개비를 멈춰 둔 동안 거울이 저절로 사라지면 그것으로 풀린다.
    #[test]
    fn the_last_guard_falls_when_only_stopped_devices_are_left() {
        let mut w = stage(3, (act::PAIR, 1), &[0]);
        wait(&mut w, 50);
        for p in &mut w.level.floor_mut().props {
            if p.kind == PropKind::Mirror {
                p.ticks = p.life - 100;
            }
        }
        let n = w.level.floor_mut().props.iter().position(|p| p.kind == PropKind::Pinwheel).unwrap();
        w.touch(n, Touch::Dash, 0);
        wait(&mut w, 60);
        assert!(thief(&mut w).guard);
        wait(&mut w, 45);
        assert!(!thief(&mut w).guard && thief(&mut w).dazed > 0);
    }

    /// 바닥은 달아오르며 충분히 알린 뒤에만 타고, 그때도 뛰어넘을 수 있다. 어디서든 가까이에 식은 칸이 있다.
    #[test]
    fn stoked_tiles_warn_and_leave_cool_ones() {
        for beat in 0..3 {
            let mut w = stage(1, (act::DRIFT, 1), &[0]);
            let b = thief(&mut w).clone();
            let floor = w.level.floor_mut();
            let local = floor.stage.field(b.phase).unwrap().local(&[]);
            let mut a = Arena { prey: vec![], hazards: &mut floor.hazards, props: &mut floor.props, solo: true, push: Vec3::ZERO, west: -local.deep(0.0), east: local.deep(0.0), stage: &local };
            stoke(&Boss { beat, ..b }, &mut a);
            let tiles = floor.hazards.clone();
            assert!(tiles.len() > 4, "{beat}");
            let hot = |p: Vec3, ticks: u32| tiles.iter().any(|h| Hazard { ticks, ..h.clone() }.touches(p));
            for (x, z) in (-16..=16).flat_map(|x| (-16..=16).map(move |z| (x as f32, z as f32))).filter(|&(x, z)| local.holds(Vec3::new(x, 0.0, z), 0.5)) {
                let p = Vec3::new(x, 0.5, z);
                assert!(!hot(p, STOKE - 1) && !hot(p.with_y(1.6), STOKE));
                assert!((0..16).any(|n| {
                    let near = p + turned(n as f32 * FRAC_PI_4 / 2.0) * 7.5;
                    !hot(p, STOKE) || local.holds(near, 0.3) && !hot(near, STOKE)
                }), "{beat} {p}");
            }
        }
    }

    /// 물살은 땅에 선 사람을 폭포 쪽으로 밀지만 바위 뒤에서는 밀지 않고, 거슬러 달릴 수 있다.
    #[test]
    fn the_river_pushes_but_never_wins() {
        let drift = |z: f32, stick: f32| {
            let mut w = stage(2, (act::DRIFT, 1), &[0]);
            let from = isles::CENTER + isles::WATER + isles::ROCKS[1] + Vec3::new(-3.0, 0.5, z);
            (w.players[0].as_mut().unwrap().pos, w.players[0].as_mut().unwrap().vel) = (from, Vec3::ZERO);
            for _ in 0..60 {
                thief(&mut w).act(act::DRIFT);
                let camera = w.cameras[0];
                w.step([Input { stick: glam::Vec2::new(camera.right().x, camera.heading.x) * stick, ..Default::default() }, Input::default()]);
            }
            w.players[0].as_ref().unwrap().pos.x - from.x
        };
        assert!((-3.0..-1.0).contains(&drift(4.0, 0.0)), "{}", drift(4.0, 0.0));
        assert!(drift(0.0, 0.0).abs() < 0.2, "{}", drift(0.0, 0.0));
        assert!(drift(4.0, 1.0) > 2.0, "{}", drift(4.0, 1.0));
    }

    /// 모습이 바뀌면 다음 섬에서 기다리고, 다 건너온 뒤에야 다시 싸운다. 그동안은 다치지 않는다.
    #[test]
    fn the_thief_waits_on_the_next_isle() {
        let mut w = stage(0, (act::DRIFT, 1), &[0]);
        let b = thief(&mut w);
        (b.hp, b.max) = (b.max * 0.69, b.max);
        wait(&mut w, 400);
        let at = thief(&mut w).pos;
        assert!((at - isles::CENTER - isles::FIRE).with_y(0.0).length() < 1.0 && thief(&mut w).act % 10 == act::CHANGE, "{at}");
        let hp = thief(&mut w).hp;
        w.strike_boss(50.0, None, at);
        assert_eq!(thief(&mut w).hp, hp);
        carry(&mut w);
        wait(&mut w, 60);
        assert!(thief(&mut w).act % 10 != act::CHANGE);
    }

    /// 옮겨 다니는 무대에서 이긴 뒤에 끄고 이어서 하면, 떨어지지 않고 이긴 자리에서 걸어 나간다.
    #[test]
    fn a_won_floor_can_be_left_after_loading() {
        for place in [Place::Heart, Place::Throne] {
            let mut w = arena(place, 9, &[0]);
            w.party.cleared = vec![Place::Garden, Place::Clock, Place::Crystal, Place::Heart];
            thief(&mut w).hp = 0.0;
            w.level.floor_mut().signed = true;
            let save = w.save();
            let mut again = World::new(level());
            assert!(again.restore(&save));
            again.join(0);
            while again.finished.is_none() {
                again.step([again.bot(0), Input::default()]);
                assert!(again.tick < save.tick + 60 * 60, "{place:?} {}", at(&again));
            }
            assert_eq!(again.falls, 0, "{place:?}");
        }
    }

    #[test]
    fn overlaps_always_leave_a_way_out() {
        crate::boss::tests::leaves_a_way_out(Place::Heart, rams);
    }

    /// 찍고 다시 솟을 때와 끝나고 떠다닐 때 몸이 순간이동하지 않는다.
    #[test]
    fn a_stomp_never_snaps_back_up() {
        let mut w = arena(Place::Heart, 5, &[0]);
        for _ in 0..300 {
            w.step([Input::default(); 2]);
        }
        let b = w.level.floor_mut().boss.as_mut().unwrap();
        (b.shield, b.dazed) = (0, 0);
        b.act(act::STOMP);
        b.level = 2;
        let mut last = b.pos.y;
        for _ in 0..act::HOP * 3 + 20 {
            w.step([Input::default(); 2]);
            let b = w.level.floor_mut().boss.as_ref().unwrap();
            assert!(b.pos.y - last < 0.2, "{last} -> {}", b.pos.y);
            last = b.pos.y;
        }
    }
}
