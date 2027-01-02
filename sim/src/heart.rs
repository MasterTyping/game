//! 꼭대기 "성의 심장".
//!
//! 배치는 `layout`, 자동 입력은 `bot`에 있다.

use glam::{Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

use crate::boss::{Arena, Beat, Boss, Hazard, HazardKind, Prop, PropKind, Touch};
use crate::castle::Place;
use crate::keep::duel;
use crate::rpg::Element;
use crate::story::Speaker::{self, Keeper, One, Princess, Shadow, Two};
use crate::story::{Line, blush, cry, rave, say, shout, tease, wonder};
use crate::{DT, RADIUS, World, clock, crystal, garden};

pub mod arms;
pub(crate) mod bot;
pub mod court;
pub mod drum;
pub mod eye;
pub mod isles;
pub mod layout;
pub mod model;
pub mod slam;
pub mod tumble;
pub mod upside;
pub mod way;
pub mod well;
pub mod works;

pub(crate) use bot::bot;
pub(crate) use layout::level;

const THIEF: Speaker = Speaker::Boss(Place::Heart);

pub(crate) const ENTER: &[Line] = &[
    wonder(One, "유리구슬마다 원소 조각이 갇혀 있다. 되찾은 것은 일부였구나."),
    shout(Princess, "저는 여기에 있습니다! 성이 많이 내려앉았으니 발밑을 조심하십시오!"),
    shout(Keeper, "아래층의 모리일세! 먹구름은 바람, 쇠문은 불, 씨앗은 물의 룬이네. 바꿔 가며 쓰게!"),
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
    shout(One, "온다! 도둑이 모습을 바꾸면 무기도 바꾸자!"),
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
    cry(THIEF, "...옥좌로 갈 거면, 무기는 꼭 쥐고 가."),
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
pub(crate) fn stoke(b: &Boss, a: &mut Arena) {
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
pub(crate) fn rush(b: &mut Boss, a: &mut Arena, prey: Vec3) -> bool {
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
pub(crate) fn toss(a: &mut Arena, from: Vec3, vel: Vec3) {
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
pub(crate) fn column(a: &Arena, x: f32) -> (Vec3, Vec3) {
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
pub(crate) fn marbles(a: &mut Arena) {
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
pub(crate) fn dodge(w: &World, i: usize, boss: &Boss) -> Option<Vec3> {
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
        _ if !matches!(boss.kind, Place::Heart | Place::Keep) => None,
        act::DIVE => (boss.ticks % act::LUNGE >= act::AIMED).then(|| (act::CROUCH as f32 - (boss.ticks % act::LUNGE) as f32, 0.36)),
        act::RUSH => Some((wind_up(boss) + act::WIND_UP) as f32 - boss.ticks as f32).filter(|&left| left <= act::LOCK as f32).map(|left| (left, if boss.kind == Place::Keep { duel::CHARGE } else { 0.55 })),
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

#[cfg(test)]
mod tests {
    use super::bot::{leap, line_up};
    use super::layout::*;
    use super::*;
    use crate::castle::walk;
    use crate::level::Look;
    use crate::rooms::Bot;
    use crate::rpg::{FLAME, GUST, TIDE};
    use crate::solo::{Route, everything};
    use crate::works::Deed;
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
    const CAMPS: [usize; 9] = [0, 3, 7, 12, 17, 18, 24, 31, 39];

    /// 이정표 `camp`에서 시작한다. 거기까지 오는 동안 켰을 것은 켜 둔다.
    fn from_camp(players: &[usize], camp: usize) -> World {
        let mut w = heart(0);
        w.level.floor_mut().camp = Some(camp);
        for (group, since) in [(LIST, 1), (YARD, 2), (LAMPS, 7), (LADLE, 7), (TUMBLE, 10), (WINDOW, 14), (MEET, 18), (model::ACROSS, 24), (way::RELAY[0], 35), (way::RELAY[1], 37)].into_iter().chain((0..eye::COUNT).map(|n| (EYES + n, 25 + n))) {
            w.level.switches.iter_mut().filter(|s| s.group == group && camp >= since).for_each(|s| s.on_until = u32::MAX);
        }
        // 동쪽 윗길까지는 동쪽이 들린 톱니만 걸었다.
        if camp == 9 {
            let east = w.level.floor_mut().heart.cradle(TUMBLE).lamps[1].unwrap();
            w.level.switches[east].on_until = u32::MAX;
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

    fn dice(seed: u32) -> impl FnMut(u32) -> u32 {
        let mut random = seed.wrapping_mul(0x9E37_79B9) | 1;
        move |n| {
            random ^= random << 13;
            random ^= random >> 17;
            random ^= random << 5;
            random % n
        }
    }

    /// 아는 재주를 아무렇게나 다 쓰는 입력.
    fn mash(next: &mut impl FnMut(u32) -> u32) -> Input {
        Input {
            stick: glam::Vec2::from_angle(next(8) as f32 * FRAC_PI_4),
            jump: next(3) > 0,
            special: next(4) == 0,
            dash: next(5) == 0,
            attack: next(4) == 0,
            spell: next(4) == 0,
            other: next(6) == 0,
            swap: next(20) == 0,
            pick: [None, Some(Element::Wind), Some(Element::Earth), Some(Element::Water), Some(Element::Fire)][next(5) as usize],
            swift: true,
            ..Default::default()
        }
    }

    fn stump(w: &World) -> &slam::Cradle {
        &w.level.floor.as_ref().unwrap().heart.cradles[0]
    }

    /// `from_camp`에서 매달린 방이 멎을 때까지 기다린다.
    fn hung(players: &[usize], camp: usize) -> World {
        let mut w = from_camp(players, camp);
        wait(&mut w, 400);
        assert!(stump(&w).angle == 0.0 && stump(&w).speed == 0.0);
        w
    }

    /// 방 안의 (x, z)에서 밟는 바닥에 앉힌다.
    fn sit(w: &mut World, i: usize, x: f32, z: f32) {
        let ground = w.level.ground_below(AXLE + Vec3::new(x, 0.0, z)).unwrap();
        w.players[i].as_mut().unwrap().seat(Vec3::new(AXLE.x + x, AXLE.y - ground.dist + RADIUS, AXLE.z + z), Vec3::X);
        w.players[i].as_mut().unwrap().vel = Vec3::ZERO;
    }

    /// `x` 쪽의 바닥을 1P가 내려찍은 것으로 친다.
    fn pound(w: &mut World, x: f32) {
        let was = w.players[0].as_ref().unwrap().pos;
        sit(w, 0, x, 0.0);
        slam::deed(w, 0, Deed::Pound);
        w.players[0].as_mut().unwrap().pos = was;
    }

    /// 다리 위의 2P가 덩굴을 맨다. 고리 가운데 `n`번에 닿은 것으로 친다.
    fn tie(w: &mut World, n: usize) {
        let ring = stump(w).rings().start + n;
        let (tip, born) = (w.level.anchors[ring].pos, w.tick);
        w.level.floor_mut().spells.vine = Some(crate::spell::Raised { foot: Vec3::new(AXLE.x, BANK, 5.0), tip, born, until: born + 480 });
    }

    fn chapel(w: &World, n: usize) -> &slam::Cradle {
        &w.level.floor.as_ref().unwrap().heart.cradle(EYES + n)
    }

    /// `n`번 단의 문간에서, 거기까지 오며 연 문을 비추는 것이 다 끝난 때.
    fn settled(players: &[usize], n: usize) -> World {
        let mut w = from_camp(players, CAMPS[6] + n);
        wait(&mut w, 60 * 12);
        w
    }

    /// 단마다 그 단의 문간에서 시작해 다음 단에 닿을 때까지, 한 사람이 나갔다가 4초 뒤에 돌아와도 아무도 5초 넘게 가만히 서 있지 않는다.
    #[test]
    fn nobody_waits_long_in_the_hanging_chapels() {
        let away = (0..2).flat_map(|i| [20, 100, 200, 330].map(|at| (&[0, 1][..], Some((i, at)))));
        let plays: Vec<_> = [(&[0][..], None), (&[1], None), (&[0, 1], None)].into_iter().chain(away).flat_map(|p| (0..eye::COUNT).map(move |n| (p, n))).collect();
        let slow = each(&plays, |&((players, gone), n)| {
            let mut w = settled(players, n);
            let (mut idle, mut worst, from) = ([0; 2], 0, w.tick);
            let below = |w: &World| if n + 1 == eye::COUNT { w.room() == Some(7) } else { w.players.iter().flatten().all(|p| p.pos.y < eye::step(n) - eye::LANDING + 1.0) };
            while !below(&w) {
                w.step([w.bot(0), w.bot(1)]);
                if let Some((i, at)) = gone {
                    match w.tick - from {
                        t if t == at => w.leave(i),
                        t if t == at + 240 => w.join(i),
                        _ => {}
                    }
                }
                for (i, p) in w.players.iter().enumerate().filter_map(|(i, p)| Some((i, p.as_ref()?))) {
                    idle[i] = if p.speed() < 0.5 { idle[i] + 1 } else { 0 };
                    worst = worst.max(idle[i]);
                }
                if worst >= 300 || w.tick - from > 60 * 60 {
                    return Err(format!("{n} {players:?} {gone:?} {worst} {} {:?}", at(&w), chapel(&w, n)));
                }
            }
            println!("{n} {players:?} {gone:?} {:.1}초, 가만히 {:.1}초, 떨어짐 {}", (w.tick - from) as f32 / 60.0, worst as f32 / 60.0, w.falls);
            Ok(())
        });
        let slow: Vec<_> = slow.into_iter().filter_map(Result::err).collect();
        assert!(slow.is_empty(), "{} {:#?}", slow.len(), &slow[..slow.len().min(4)]);
    }

    /// 예배당 속의 어디에 서 있든, 어느 쪽으로 쏟아지든 다치지 않고 비탈에 내려선다. 문간에 남은 사람도 바닥문으로 따라간다.
    #[test]
    fn a_chapel_pours_everyone_out_unhurt() {
        let plays: Vec<_> = (0..eye::COUNT).filter(|&n| eye::pours(n)).flat_map(|n| (0..7).flat_map(move |x| [-1.0f32, 1.0].map(move |hit| (n, x as f32 * 1.5 - 4.5, hit)))).collect();
        each(&plays, |&(n, x, hit)| {
            let mut w = settled(&[0, 1], n);
            let hit = hit * eye::side(n);
            let at0 = eye::axle(n);
            for turn in 0..3 {
                if w.level.group_on(EYES + n, w.tick) {
                    break;
                }
                // 먼 쪽을 찍으면 세 번 만에 돌아 나온다.
                let lie = at0 + Vec3::new(if turn == 0 { x } else { hit * 3.0 }, 0.0, -1.0);
                let y = at0.y - w.level.ground_below(lie).unwrap().dist + RADIUS;
                w.players[0].as_mut().unwrap().seat(lie.with_y(y), Vec3::X);
                let tick = w.tick;
                w.level.floor_mut().heart.cradles.iter_mut().find(|c| c.group == EYES + n).unwrap().hits = [None, Some(tick)];
                w.players[0].as_mut().unwrap().pos.x = at0.x + hit * 3.0;
                slam::deed(&mut w, 0, Deed::Pound);
                w.players[0].as_mut().unwrap().pos.x = lie.x;
                wait(&mut w, 200);
            }
            wait(&mut w, 240);
            let p = w.players[0].as_ref().unwrap();
            assert!(w.level.group_on(EYES + n, w.tick) && w.falls == 0 && p.active() && p.ground.is_some() && p.pos.y < eye::step(n) - eye::LID + 0.3, "{n} {x} {hit} {} {:?}", at(&w), chapel(&w, n));
            for _ in 0..400 {
                w.step([Input::default(), w.bot(1)]);
                if w.room() != Some(6) {
                    return;
                }
            }
            assert!(w.players[1].as_ref().unwrap().pos.y < eye::step(n) - eye::LID + 0.3 && w.falls == 0, "{n} {x} {hit} {}", at(&w));
        });
    }

    /// 둘이 함께여도 2P가 세게 밟으면 쏟는 예배당이 구르고, 둘째 예배당은 어느 톱니에 걸려도 그대로 굳어 길이 된다.
    #[test]
    fn either_player_rolls_a_chapel_and_either_tooth_will_do() {
        for n in [0, 3] {
            let mut w = settled(&[0, 1], n);
            let at = eye::axle(n);
            w.players[1].as_mut().unwrap().seat(Vec3::new(at.x + eye::side(n) * 3.4, at.y - eye::HALF + RADIUS, -1.0), Vec3::X);
            slam::deed(&mut w, 1, Deed::Land(17.0));
            wait(&mut w, 200);
            assert!(w.level.group_on(EYES + n, w.tick), "{n} {:?}", chapel(&w, n));
        }
        for hit in [-3.0, 3.0] {
            let mut w = settled(&[0, 1], 1);
            let at = eye::axle(1);
            w.players[0].as_mut().unwrap().seat(Vec3::new(at.x + hit, at.y - eye::HALF + RADIUS, -1.0), Vec3::X);
            slam::deed(&mut w, 0, Deed::Pound);
            wait(&mut w, 25);
            let ring = chapel(&w, 1).rings().start;
            let (tip, born) = (w.level.anchors[ring].pos, w.tick);
            w.level.floor_mut().spells.vine = Some(crate::spell::Raised { foot: at + Vec3::new(0.0, -5.5, 4.6), tip, born, until: born + 480 });
            wait(&mut w, 700);
            let c = chapel(&w, 1);
            assert!(w.level.group_on(EYES + 1, w.tick) && c.pawled() && c.caught(), "{hit} {c:?}");
        }
    }

    /// 무거운 예배당은 하나만 찍어서는 삐걱거릴 뿐이다. 살살 밟은 방은 어느 것이든 제자리로 돌아온다.
    #[test]
    fn a_heavy_chapel_needs_both() {
        for (first, gap, rolls) in [(0, 0, true), (1, 60, true), (0, slam::TOGETHER + 5, false)] {
            let mut w = settled(&[0, 1], 2);
            let at = eye::axle(2);
            for i in 0..2 {
                w.players[i].as_mut().unwrap().seat(Vec3::new(at.x + 3.0, at.y - eye::HALF + RADIUS, -1.0), Vec3::X);
            }
            let hit = |w: &mut World, i: usize| slam::deed(w, i, if i == 0 { Deed::Pound } else { Deed::Land(17.0) });
            hit(&mut w, first);
            wait(&mut w, gap);
            assert!(chapel(&w, 2).angle.abs() < 0.08);
            hit(&mut w, 1 - first);
            wait(&mut w, 200);
            assert_eq!(chapel(&w, 2).angle.abs() > 1.0, rolls, "{first} {gap}");
        }
    }

    /// 아는 재주를 다 써도 예배당이 할 일을 하기 전에는 아랫단으로 내려가지 못한다.
    #[test]
    fn nothing_but_the_chapels_opens_the_way_down() {
        let plays: Vec<_> = (0..eye::COUNT).flat_map(|n| (0..12).map(move |seed| (n, seed))).collect();
        let lit: usize = each(&plays, |&(n, seed)| {
            let mut w = settled(&[0, 1], n);
            let mut next = dice(seed + n as u32 * 100);
            if seed % 2 == 1 {
                // 예배당 너머까지 날아간 사람
                let far = eye::axle(n) - Vec3::X * eye::side(n) * 12.0;
                w.players[1].as_mut().unwrap().seat(Vec3::new(far.x, eye::step(n) - eye::LID + RADIUS, 4.0), Vec3::X);
            }
            let (mut inputs, mut worked) = ([Input::default(); 2], [false; 2]);
            for t in 0..60 * 40 {
                if t % 8 == 0 {
                    inputs = [0; 2].map(|_| mash(&mut next));
                }
                w.step(inputs);
                let c = chapel(&w, n);
                worked = [worked[0] || c.down() > 0.8 || c.caught() && c.westward(), worked[1] || c.caught() && !c.westward()];
                let open = w.level.group_on(EYES + n, w.tick);
                assert!(!open || (worked[0] || n == 1 && worked[1]) && (n != 4 || worked[1]), "{n} {seed} {t} {}", at(&w));
                // 열었거나, 온 길로 되돌아 나갔다.
                if open || w.room() == Some(5) {
                    return usize::from(open);
                }
                for p in w.players.iter().flatten().filter(|p| p.active()) {
                    let floor = if n + 1 == eye::COUNT { 0.0 } else { eye::step(n) - eye::LID - 0.2 };
                    assert!(p.pos.y > floor && w.room() == Some(6), "{n} {seed} {t} {}", at(&w));
                }
            }
            0
        })
        .into_iter()
        .sum();
        println!("{lit} / {}", plays.len());
        assert!(lit < plays.len(), "아무도 못 연 판이 있어야 재는 것이 있다");
    }

    /// 뒤집히는 방의 꼭대기 문은 양쪽 톱니에 한 번씩 걸기 전에는, 아는 재주를 다 써도 어디에서도 지나지 못한다.
    #[test]
    fn nothing_but_both_teeth_opens_the_top_of_the_house() {
        let plays: Vec<_> = (7..12).flat_map(|camp| (0..12).map(move |seed| (camp, seed))).collect();
        let lit: usize = each(&plays, |&(camp, seed)| {
            let mut w = from_camp(&[0, 1], camp);
            // `from_camp`이 켜 둔 등을 끈다. 하나만 켜 둔 판과 하나도 켜지 않은 판을 섞는다.
            let lamps = w.level.floor_mut().heart.cradle(TUMBLE).lamps.map(|l| l.unwrap());
            lamps.into_iter().enumerate().for_each(|(n, s)| w.level.switches[s].on_until = if seed % 3 == n as u32 { u32::MAX } else { 0 });
            let (mut next, mut inputs) = (dice(seed + camp as u32 * 100), [Input::default(); 2]);
            for t in 0..60 * 40 {
                if t % 8 == 0 {
                    inputs = [0; 2].map(|_| mash(&mut next));
                }
                w.step(inputs);
                if w.level.group_on(TUMBLE, w.tick) {
                    return 1;
                }
                assert!(w.room() != Some(3), "{camp} {seed} {t} {}", at(&w));
            }
            0
        })
        .into_iter()
        .sum();
        println!("{lit} / {}", plays.len());
        assert!(lit < plays.len(), "아무도 못 연 판이 있어야 재는 것이 있다");
    }

    fn arms(w: &World) -> &arms::Arms {
        &w.level.floor.as_ref().unwrap().heart.arms
    }

    /// 세 팔은 저마다의 기계를 부리지 않고는, 아는 재주를 다 써도 지나가지 못한다. 나가는 문은 등불 셋이 모두 켜져야 열린다.
    #[test]
    fn nothing_but_the_machines_opens_the_three_arms() {
        let v = |x: f32, z: f32| Vec3::new(HALL + x, 0.6, z);
        // 통의 첫 칸, 화덕 앞, 국자 앞에서 시작한다.
        let plays: Vec<_> = [v(40.0, 0.0), v(84.0, 0.0), v(62.0, -15.0)].into_iter().flat_map(|from| (0..32).map(move |seed| (from, seed))).collect();
        let past: Vec<[bool; 5]> = each(&plays, |&(from, seed)| {
            let mut w = from_camp(&[0, 1], 3);
            (0..2).for_each(|i| w.players[i].as_mut().unwrap().seat(from + Vec3::Z * (i as f32 - 0.5), Vec3::X));
            let (mut next, mut inputs, mut open, mut past) = (dice(seed + 9000 + from.x as u32), [Input::default(); 2], [false; 5], [false; 5]);
            for t in 0..60 * 50 {
                if t % 8 == 0 {
                    inputs = [0; 2].map(|_| mash(&mut next));
                }
                w.step(inputs);
                if w.room() != Some(1) {
                    // 온 길로 앞마당에 돌아가는 것은 괜찮다.
                    assert!(w.room() == Some(0) || (0..3).all(|n| arms(&w).lit(&w, n)), "등불 없이 나갔다 {seed} {t}");
                    break;
                }
                // 문이 조금이라도 열린 적이 있는지.
                (0..3).for_each(|n| open[n] |= arms(&w).short(&w, n).abs() < 0.75);
                open[3] |= arms(&w).fin(&w).x < -0.5;
                open[4] |= w.level.floor.as_ref().unwrap().sets[arms(&w).ladle].value > 0.55;
                for p in w.players.iter().flatten().filter(|p| p.active()) {
                    let (x, z) = (p.pos.x - HALL, p.pos.z);
                    // 통의 바깥은 허공이고, 끝의 벽은 바깥까지 막는다.
                    let inside = (p.pos - arms::AXLE).with_x(0.0).length() < 6.4;
                    (0..3).for_each(|n| past[n] |= x < arms::GRATES[n] - 0.8 && (inside || n == 2));
                    past[3] |= x > 106.8;
                    past[4] |= z < -43.0 && p.pos.y > 5.0;
                }
                assert!(past.iter().zip(open).all(|(&past, open)| !past || open), "{from} {seed} {t} {past:?} {open:?} {}", at(&w));
            }
            past
        });
        let through: [usize; 5] = std::array::from_fn(|n| past.iter().filter(|p| p[n]).count());
        println!("{through:?} / {}", plays.len());
        assert!(through[0] > 0, "아무도 지나지 못했으면 잰 것이 없다");
    }

    /// 통의 어느 칸 어디에 서 있든, 어느 쪽으로 몇 번을 구르든 다치거나 벽에 끼지 않는다. 등불을 켜면 세 문이 한 줄로 선다.
    #[test]
    fn everyone_in_the_barrel_survives_every_turn() {
        let spots: Vec<_> = [42.5, 39.0, 35.4, 34.3, 30.0, 26.4, 21.0, 17.3].into_iter().flat_map(|x| [-2.6, 0.0, 2.6].map(|z| (x, z))).collect();
        each(&spots, |&(x, z)| {
            for way in [-1.0, 1.0] {
                let mut w = hung(&[0, 1], 3);
                w.players[1].as_mut().unwrap().seat(Vec3::new(HALL + x, 0.6, z), Vec3::X);
                for n in 0..7 {
                    w.players[0].as_mut().unwrap().seat(Vec3::new(HALL + 38.0, 0.6, way * 1.7), Vec3::X);
                    wait(&mut w, 4);
                    let before = arms(&w).short(&w, 0);
                    arms::deed(&mut w, 0, Deed::Pound);
                    assert_eq!(loosed(&w), 1);
                    wait(&mut w, 160);
                    assert!(arms(&w).still() && (arms(&w).short(&w, 0) - before).abs() > 0.9, "{x} {z} {way} {n} 돌지 않았다");
                    let p = w.players[1].as_ref().unwrap();
                    assert!(w.falls == 0 && p.active() && p.ground.is_some() && (p.pos - arms::AXLE).with_x(0.0).length() < 6.5, "{x} {z} {way} {n} {}", at(&w));
                }
                let lamp = arms(&w).lamps[0];
                w.level.switches[lamp].on_until = u32::MAX;
                wait(&mut w, 300);
                assert!((0..3).all(|n| arms(&w).short(&w, n).abs() < 0.01), "{x} {z} {way} 세 문이 한 줄로 서지 않았다");
            }
        });
    }

    /// 국자의 다리는 물이 새면 내려오지만, 덩굴로 매어 두면 그동안 들려 있다. 화덕은 모두 떠나면 아가리를 도로 이쪽으로 돌린다.
    #[test]
    fn a_vine_holds_the_ladle_and_the_forge_turns_back() {
        let raised = |w: &World| w.level.floor.as_ref().unwrap().sets[arms(w).ladle].value;
        let mut w = hung(&[0, 1], 3);
        let basin = w.level.switches.iter().position(|s| s.group == LADLE).unwrap();
        w.level.switches[basin].on_until = w.tick + 130;
        wait(&mut w, 125);
        assert_eq!(raised(&w), 1.0);
        let (tip, born) = (w.level.anchors.iter().map(|a| a.pos).find(|a| a.x < SHAFT && a.x > HALL).unwrap(), w.tick);
        w.level.floor_mut().spells.vine = Some(crate::spell::Raised { foot: Vec3::new(HALL + 62.0, 0.0, -17.0), tip, born, until: born + 800 });
        // 물은 여덟 초 더 버티므로 그보다 오래 본다.
        wait(&mut w, 700);
        assert_eq!(raised(&w), 1.0, "덩굴로 맸는데 내려왔다");
        wait(&mut w, 400);
        assert_eq!(raised(&w), 0.0, "덩굴이 시들었는데 들려 있다");

        w.players[0].as_mut().unwrap().seat(arms::FORGE + Vec3::new(-3.0, 0.6, 0.0), Vec3::X);
        let (at, tick) = (arms::FORGE + Vec3::new(5.0, 0.0, 1.0), w.tick);
        w.level.floor_mut().spells.oils.push(crate::spell::Oil { from: at, at, normal: Vec3::Y, born: tick, until: tick + 600, fuse: Some(tick + 3) });
        wait(&mut w, 150);
        assert!(arms(&w).fin(&w).x.abs() < 0.01 && arms(&w).fin(&w).z < 0.0, "터진 쪽의 반대로 돌지 않았다 {}", arms(&w).fin(&w));
        w.players[0].as_mut().unwrap().seat(arms::HUB + Vec3::Y * 0.6, Vec3::X);
        wait(&mut w, 200);
        assert!(arms(&w).fin(&w).x > 0.99, "비었는데 돌아오지 않았다");
    }

    /// 고리의 북쪽 문은 한 사람이라도 길의 끝에 닿아 두 도개교가 내려오기 전에는 아무도 지나지 못하고, 어느 쪽 끝에 닿아도 두 다리가 함께 내려온다.
    #[test]
    fn either_end_of_the_ring_lowers_both_bridges() {
        for (i, side) in [(0, -1.0), (1, 1.0), (0, 1.0), (1, -1.0)] {
            let mut w = from_camp(&[0, 1], 17);
            wait(&mut w, 60);
            assert!(!w.level.group_on(MEET, w.tick), "닿기도 전에 열렸다");
            w.players[i].as_mut().unwrap().seat(well::at(side, 141.0, 28.0) + Vec3::Y * 0.6, Vec3::X);
            // 다리를 비추는 장면이 도는 동안에는 판이 멈춰 있다.
            let mut heard = [0; 2];
            for _ in 0..330 {
                wait(&mut w, 1);
                for (heard, cue) in heard.iter_mut().zip([slam::LOOSE, slam::DROPPED]) {
                    *heard += w.notices.iter().filter(|n| n.tick == w.tick && n.event == crate::Event::Cue(cue)).count();
                }
            }
            assert_eq!(heard, [2, 2], "다리마다 풀릴 때와 떨어질 때 한 번씩 알린다");
            let floor = w.level.floor_mut();
            assert!(floor.heart.leaves.iter().all(|&set| floor.sets[set].value == 0.0), "{i} {side}");
        }
        let plays: Vec<u32> = (0..48).collect();
        each(&plays, |&seed| {
            let mut w = from_camp(&[0, 1], 17);
            let (mut next, mut inputs) = (dice(seed + 7000), [Input::default(); 2]);
            for t in 0..60 * 40 {
                if t % 8 == 0 {
                    inputs = [0; 2].map(|_| mash(&mut next));
                }
                w.step(inputs);
                if w.level.group_on(MEET, w.tick) {
                    return;
                }
                // 온 길로 거꾸로 선 성에 돌아가면 거기에는 구덩이가 있다.
                if w.room() == Some(3) {
                    return;
                }
                assert!(w.room() == Some(4) && w.falls == 0, "{seed} {t} {}", at(&w));
            }
        });
    }

    /// 네 칸 어디에 서 있든 방이 구를 때 다치거나 벽에 끼지 않는다. 짝이 이미 올라가 버렸으면 남은 사람 혼자 굴려도 톱니에 걸린다.
    #[test]
    fn everyone_in_the_house_survives_every_turn() {
        let spots: Vec<_> = (0..12).flat_map(|x| [-14.4, 0.85].into_iter().flat_map(move |y| [-3.4, -1.0, 1.0].map(|z| (x as f32 * 2.5 - 13.75, y, z)))).collect();
        each(&spots, |&(x, y, z)| {
            for hit in [-4.5, 4.5] {
                let mut w = from_camp(&[0, 1], 8);
                w.players[0].as_mut().unwrap().seat(tumble::AT + Vec3::new(hit, y, -1.0), Vec3::X);
                w.players[1].as_mut().unwrap().seat(tumble::AT + Vec3::new(x, y, z), Vec3::X);
                slam::deed(&mut w, 0, Deed::Pound);
                wait(&mut w, 330);
                assert!(w.level.floor_mut().heart.cradle(TUMBLE).angle.abs() > 1.5, "{x} {y} {z} {hit}");
                for p in w.players.iter().flatten() {
                    let off = p.pos - tumble::AT;
                    assert!(w.falls == 0 && p.active() && p.ground.is_some() && off.with_z(0.0).length() < tumble::HALF * 1.45 && (slam::DEEP[0]..slam::DEEP[1] + 0.5).contains(&off.z), "{x} {y} {z} {hit} {}", at(&w));
                }
            }
        });
        for (i, deed) in [(0, Deed::Pound), (1, Deed::Land(17.0))] {
            let mut w = from_camp(&[0, 1], 8);
            w.players[i].as_mut().unwrap().seat(tumble::AT + Vec3::new(-4.5, RADIUS - tumble::HALF, -1.0), Vec3::X);
            w.players[1 - i].as_mut().unwrap().seat(Vec3::new(SHAFT + 65.0, tumble::EAST + RADIUS, 1.0), Vec3::X);
            slam::deed(&mut w, i, deed);
            wait(&mut w, 200);
            assert!(w.level.floor_mut().heart.cradle(TUMBLE).caught(), "{i}");
        }
    }

    /// 매달린 방 안에서는 어디에 서 있든, 찍을 때도 톱니에 걸릴 때도 풀릴 때도 다치거나 끼거나 밖으로 새지 않는다.
    #[test]
    fn everyone_in_the_hanging_room_survives_every_turn() {
        let spots: Vec<_> = (0..9).flat_map(|x| (0..5).map(move |z| (x as f32 * 2.3 - 9.2, z as f32 * 1.2 - 3.4))).collect();
        each(&spots, |&(x, z)| {
            for hit in [-8.0, 8.0] {
                let mut w = hung(&[0, 1], 1);
                sit(&mut w, 0, x, z);
                sit(&mut w, 1, -x, z);
                for turn in 0..6 {
                    pound(&mut w, hit);
                    let caught = turn % 3 != 2;
                    if caught {
                        wait(&mut w, 15 + turn * 8);
                        tie(&mut w, turn as usize % 4);
                    }
                    wait(&mut w, 330);
                    let c = stump(&w);
                    assert!(c.speed == 0.0 && c.caught() == caught, "{x} {z} {hit} {turn} {c:?}");
                    for p in w.players.iter().flatten() {
                        let off = p.pos - AXLE;
                        assert!(w.falls == 0 && p.active() && p.ground.is_some() && off.with_z(0.0).length() < slam::HALF * 1.45, "{x} {z} {hit} {turn} {}", at(&w));
                        assert!((slam::DEEP[0]..slam::DEEP[1] + 0.5).contains(&off.z), "{x} {z} {hit} {turn} {}", at(&w));
                    }
                }
            }
        });
    }

    /// 구르는 동안 언제 매어도 톱니에 걸리고, 덩굴이 시들면 마저 구른다. 걸린 방을 다시 찍으면 덩굴이 끊어지고 곧바로 구른다.
    #[test]
    fn a_vine_holds_the_hanging_room_on_a_tooth() {
        for hit in [-8.0, 8.0f32] {
            for late in (0..150).step_by(5) {
                let mut w = hung(&[0, 1], 1);
                pound(&mut w, hit);
                wait(&mut w, late);
                if stump(&w).speed == 0.0 && late > 0 {
                    continue;
                }
                tie(&mut w, late as usize % 4);
                wait(&mut w, 400);
                let c = stump(&w);
                let turned = c.angle * -hit.signum();
                assert!(c.caught() && [FRAC_PI_2 / 3.0, FRAC_PI_2 / 1.5].iter().any(|t| (turned - t).abs() < 1e-3), "{hit} {late} {c:?}");
                assert_eq!(w.level.group_on(YARD, w.tick), c.westward(), "{hit} {late}");
                let vine = w.level.floor_mut().spells.vine.clone().unwrap();
                assert!(stump(&w).rings().any(|r| w.level.anchors[r].pos.distance(vine.tip) < 1e-3));
                if late % 2 == 0 {
                    pound(&mut w, hit);
                    wait(&mut w, 3);
                    let tick = w.tick;
                    let torn = w.level.floor_mut().spells.vine.as_ref().is_none_or(|v| v.until <= tick);
                    assert!(torn && stump(&w).speed != 0.0, "{hit} {late} {torn} {:?}", stump(&w));
                    wait(&mut w, 200);
                } else {
                    wait(&mut w, 500);
                }
                let c = stump(&w);
                assert!(!c.caught() && c.speed == 0.0 && (c.angle * -hit.signum() - FRAC_PI_2).abs() < 1e-3, "{hit} {late} {c:?}");
            }
        }
    }

    /// 덩굴은 찍은 다음에 매어야 걸린다. 들어설 때 저절로 도는 방에 매거나, 미리 매어 두고 찍어서는 종이 켜지지 않는다.
    #[test]
    fn a_vine_tied_too_early_holds_nothing() {
        let mut w = from_camp(&[0, 1], 1);
        for _ in 0..40 {
            wait(&mut w, 10);
            tie(&mut w, 0);
        }
        assert!(stump(&w).angle == 0.0 && !w.level.group_on(YARD, w.tick));
        for hit in [8.0, -8.0] {
            tie(&mut w, 1);
            pound(&mut w, hit);
            wait(&mut w, 330);
            assert!(!stump(&w).caught() && stump(&w).angle.abs() > 1.5 || stump(&w).angle == 0.0, "{hit} {:?}", stump(&w));
            assert!(!w.level.group_on(YARD, w.tick));
        }
    }

    /// 살살 밟으면 방이 2도쯤 흔들렸다가 제자리로 돌아와, 더 세게 밟으면 될 것을 알린다.
    #[test]
    fn a_soft_step_rocks_the_hanging_room() {
        let mut w = hung(&[1], 1);
        sit(&mut w, 1, 7.0, 0.0);
        slam::deed(&mut w, 1, Deed::Land(12.0));
        let most = (0..90).map(|_| { wait(&mut w, 1); stump(&w).angle.abs().to_degrees() }).fold(0.0, f32::max);
        assert!((1.0..5.0).contains(&most) && stump(&w).angle == 0.0 && !stump(&w).caught(), "{most} {:?}", stump(&w));
    }

    /// 혼자면 1P는 내려찍어서, 2P는 두 번 뛰어 떨어져서 굴리고, 방은 톱니에서 쉬었다가 저절로 풀린다. 한 번 뛴 것으로는 구르지 않는다.
    #[test]
    fn a_lone_player_rolls_the_hanging_room() {
        for i in 0..2 {
            let mut w = hung(&[i], 1);
            sit(&mut w, i, 7.0, 0.0);
            let play = |w: &mut World, ticks: u32, input: &dyn Fn(&crate::Player, u32) -> Input| {
                for t in 0..ticks {
                    let input = input(w.players[i].as_ref().unwrap(), t);
                    w.step(std::array::from_fn(|n| if n == i { input } else { Input::default() }));
                }
            };
            play(&mut w, 90, &|_, t| Input { jump: (2..20).contains(&t), ..Default::default() });
            assert_eq!(stump(&w).angle, 0.0, "{i}");
            if i == 0 {
                play(&mut w, 60, &|_, t| Input { jump: t < 15, special: t == 20, ..Default::default() });
            } else {
                play(&mut w, 110, &|_, t| Input { jump: t < 24 || (26..50).contains(&t), ..Default::default() });
            }
            assert!(stump(&w).speed < 0.0, "{i}");
            wait(&mut w, 120);
            assert!(stump(&w).caught() && stump(&w).westward() && w.level.group_on(YARD, w.tick), "{i}");
            wait(&mut w, slam::REST);
            wait(&mut w, 200);
            assert!(!stump(&w).caught() && (stump(&w).angle + FRAC_PI_2).abs() < 1e-3, "{i} {:?}", stump(&w));
        }
    }

    /// 누가 윗길에 서면 방이 비탈로 굳어, 밑에 남은 사람도 늦게 들어온 사람도 따라 오른다.
    #[test]
    fn the_hanging_room_waits_for_whoever_is_left_below() {
        for reloaded in [false, true] {
            let mut w = hung(&[0, 1], if reloaded { 2 } else { 1 });
            if !reloaded {
                pound(&mut w, 8.0);
                wait(&mut w, 30);
                tie(&mut w, 0);
                wait(&mut w, 150);
            }
            w.players[0].as_mut().unwrap().seat(Vec3::new(75.0, TERRACE + RADIUS, 4.0), Vec3::X);
            w.players[1].as_mut().unwrap().seat(Vec3::new(88.0, BANK + RADIUS, 4.0), Vec3::X);
            wait(&mut w, 600);
            pound(&mut w, -8.0);
            wait(&mut w, 200);
            assert!(stump(&w).pawled() && stump(&w).caught() && stump(&w).westward(), "{reloaded} {:?}", stump(&w));
            for _ in 0..1500 {
                w.step([Input::default(), w.bot(1)]);
            }
            assert!(w.players[1].as_ref().unwrap().pos.x < 73.0 && w.falls == 0, "{reloaded} {}", at(&w));
        }
    }

    /// 아는 재주를 다 써도 방을 톱니에 걸지 않고는 종도 쇠문도 열리지 않는다. 어디서 떨어져도 가까운 바닥으로 돌아온다.
    #[test]
    fn nothing_but_the_hanging_room_opens_the_terrace() {
        let seeds: Vec<u32> = (0..32).collect();
        let lit: usize = each(&seeds, |&seed| {
            let mut w = hung(&[0, 1], 1);
            let mut next = dice(seed);
            let starts = [Vec3::new(72.0, BANK, 0.0), Vec3::new(90.0, BANK, 4.0), Vec3::new(109.0, BANK, 0.0), Vec3::new(60.0, 3.5, 0.0)];
            (0..2).for_each(|i| w.players[i].as_mut().unwrap().seat(starts[(seed as usize + i) % 4] + Vec3::Y * RADIUS, Vec3::X));
            let (mut inputs, mut caught) = ([Input::default(); 2], false);
            for t in 0..60 * 45 {
                if t % 8 == 0 {
                    inputs = [0; 2].map(|_| mash(&mut next));
                }
                let before = w.players.each_ref().map(|p| p.as_ref().map(|p| p.pos));
                w.step(inputs);
                caught |= stump(&w).caught() && stump(&w).westward();
                let open = w.level.group_on(YARD, w.tick);
                assert!(!open || caught, "{seed} {t} {}", at(&w));
                let door = w.level.floor.as_ref().unwrap().passages.iter().position(|d| d.group == Some(YARD)).unwrap();
                assert!(open || !w.passable(&w.level.floor.as_ref().unwrap().passages[door]));
                for (p, was) in w.players.iter().flatten().zip(before.into_iter().flatten()) {
                    // 방울에서 깨어나 되돌아온 자리
                    assert!(p.pos.distance(was) < 40.0 && w.level.floor.as_ref().unwrap().room(p.pos) == 0, "{seed} {t} {was} {}", at(&w));
                }
            }
            usize::from(caught)
        })
        .into_iter()
        .sum();
        assert!(lit < seeds.len(), "아무도 못 연 판이 있어야 재는 것이 있다");
    }

    /// 자동 입력이 둑에 올라선 다음부터 윗길에 서기까지, 한 사람이 나갔다가 4초 뒤에 돌아와도 아무도 5초 넘게 가만히 서 있지 않는다.
    #[test]
    fn nobody_waits_long_at_the_hanging_room() {
        let away = (0..2).flat_map(|i| [30, 120, 240, 420].map(|at| (&[0, 1][..], Some((i, at)))));
        for (players, gone) in [(&[0][..], None), (&[1], None), (&[0, 1], None)].into_iter().chain(away) {
            let mut w = from_camp(players, 1);
            let (mut idle, mut from) = ([0; 2], None);
            while w.room() == Some(0) && w.players.iter().flatten().any(|p| p.pos.x > 68.0 || p.pos.y < TERRACE) {
                w.step([w.bot(0), w.bot(1)]);
                if from.is_none() && w.players.iter().flatten().any(|p| p.pos.x > 70.0) {
                    from = Some(w.tick);
                }
                if let (Some((i, at)), Some(from)) = (gone, from) {
                    match w.tick - from {
                        t if t == at => w.leave(i),
                        t if t == at + 240 => w.join(i),
                        _ => {}
                    }
                }
                for (n, p) in w.players.iter().enumerate().filter_map(|(n, p)| Some((n, p.as_ref()?))) {
                    // 공을 탄 사람은 제 발은 멎어 있어도 가고 있다.
                    idle[n] = if p.speed() < 0.5 && p.ride.is_none() { idle[n] + 1 } else { 0 };
                    assert!(idle[n] < 300 && w.tick < 60 * 60, "{players:?} {gone:?} {n} {}", at(&w));
                }
            }
            println!("{players:?} {gone:?} 매달린 방 {:.1}초", (w.tick - from.unwrap()) as f32 / 60.0);
        }
    }

    /// 성의 여덟 방은 혼자서도 둘이서도, 한 사람이 나갔다 와도 끝까지 간다. 5초 넘게 가만히 서 있지도, 한자리에서 헛뛰지도 않는다.
    #[test]
    fn nobody_is_held_up_in_any_room() {
        let away = (0..2).flat_map(|i| [300, 900, 1500, 2400].map(|at| (&[0, 1][..], Some((i, at)))));
        let cases: Vec<_> = [(&[0][..], None), (&[1], None), (&[0, 1], None)].into_iter().chain(away).flat_map(|(players, gone)| [0, 1, 2, 3, 4, 5, 6, 7].map(|room| (players, gone, room))).collect();
        each(&cases, |&(players, gone, room)| {
            let mut w = from_camp(players, CAMPS[room]);
            let (mut idle, mut spot) = ([0; 2], [(Vec3::ZERO, 0); 2]);
            while w.room().is_none_or(|now| now <= room) {
                w.step([w.bot(0), w.bot(1)]);
                if let Some((i, at)) = gone {
                    match w.tick {
                        t if t == at => w.leave(i),
                        t if t == at + 240 => w.join(i),
                        _ => {}
                    }
                }
                // 문이 열리는 것을 비추는 동안은 놀이가 멎으므로 기다린 것이 아니다.
                if w.cinema.filming() {
                    continue;
                }
                for (n, p) in w.players.iter().enumerate().filter_map(|(n, p)| Some((n, p.as_ref()?))) {
                    // 공을 탄 사람은 제 발은 멎어 있어도 가고 있다.
                    idle[n] = if p.speed() < 0.5 && p.ride.is_none() { idle[n] + 1 } else { 0 };
                    if p.pos.distance(spot[n].0) > 4.0 {
                        spot[n] = (p.pos, w.tick);
                    }
                    assert!(idle[n] < 300 && w.tick - spot[n].1 < 60 * 20, "{room}번 방 {players:?} {gone:?} {n} {}초 {}", w.tick / 60, at(&w));
                }
            }
            println!("{room}번 방 {players:?} {gone:?} {:.1}초, 떨어짐 {}", w.tick as f32 / 60.0, w.falls);
        });
    }

    fn road(w: &World, n: usize) -> &way::Roll {
        &w.level.floor.as_ref().unwrap().heart.road.rolls[n]
    }

    /// 돌아가는 길의 (x, z)에서 밟는 바닥에 앉힌다. x는 방의 서쪽 끝에서 잰다.
    fn put(w: &mut World, i: usize, x: f32, y: f32, z: f32) {
        w.players[i].as_mut().unwrap().seat(Vec3::new(WAY + x, y + RADIUS, z), Vec3::X);
    }

    /// 두 문루는 제 원소로만, 첫째와 셋째 탑은 굴려야만 지난다. 아는 재주를 다 써도 넘거나 밖으로 돌아가지 못한다.
    #[test]
    fn nothing_but_the_right_deed_opens_the_way_back() {
        let ends = [way::GATES[0].0, way::GATES[1].0].map(|g| g.x + 1.5).into_iter().chain([0, 2].map(|n| way::TOWERS[n].x + way::LONG + 1.3));
        let ends: Vec<f32> = ends.collect();
        let starts = [(48.0 + 1.5, 8.0), (92.0, 0.0), (194.0, 0.0), (272.6, 4.8)];
        let plays: Vec<_> = (0..4).flat_map(|k| (0..24).map(move |seed| (k, seed))).collect();
        let through: usize = each(&plays, |&(k, seed): &(usize, u32)| {
            let mut w = from_camp(&[0, 1], 31);
            let (x, y) = starts[k];
            (0..2).for_each(|i| put(&mut w, i, x, y, i as f32 * 2.0 - 1.0));
            let sealed = |w: &World, k: usize| w.level.blocks.iter().any(|b| b.half.y > 0.0 && b.look == Look::Sealed(way::GATES[k].1) && (b.center.x - WAY - way::GATES[k].0.x).abs() < 1.0);
            let (mut next, mut inputs) = (dice(seed + 300 + k as u32 * 70), [Input::default(); 2]);
            for t in 0..60 * 50 {
                if t % 8 == 0 {
                    inputs = [0; 2].map(|_| mash(&mut next));
                }
                w.step(inputs);
                if w.room() != Some(7) {
                    assert_eq!(w.room(), Some(6), "{k} {seed} {t}");
                    break;
                }
                let open = if k < 2 { !sealed(&w, k) } else { let r = road(&w, (k - 2) * 2); r.done(&w) || !r.still() };
                if w.players.iter().flatten().any(|p| p.active() && p.pos.x - WAY > ends[k]) {
                    assert!(open, "{k} {seed} {t} {}", at(&w));
                    return 1;
                }
            }
            0
        })
        .into_iter()
        .sum();
        println!("{through} / {}", plays.len());
        assert!(through > 0 && through < plays.len(), "{through}");
    }

    /// 가시 둑길은 공을 타지 않고는 건너지 못한다. 뛰고 날고 재주를 부려도 가시에 걸린 사람은 둥지로 돌아온다.
    #[test]
    fn nobody_crosses_the_thorns_without_a_ball() {
        let seeds: Vec<u32> = (0..60).collect();
        each(&seeds, |&seed| {
            let mut w = from_camp(&[0, 1], 33);
            (0..2).for_each(|i| put(&mut w, i, 122.0, 0.0, i as f32 * 2.0 - 1.0));
            let (mut next, mut inputs, mut rode) = (dice(seed + 900), [Input::default(); 2], [false; 2]);
            for t in 0..60 * 40 {
                if t % 8 == 0 {
                    // 가시 쪽으로 더 자주 내닫는다.
                    inputs = [0; 2].map(|_| mash(&mut next));
                    inputs.iter_mut().filter(|_| t % 24 == 0).for_each(|i| i.stick = glam::Vec2::X);
                }
                w.step(inputs);
                if w.room() != Some(7) {
                    break;
                }
                for (rode, p) in rode.iter_mut().zip(&w.players) {
                    let p = p.as_ref().unwrap();
                    *rode |= p.ride.is_some();
                    assert!(*rode || !p.active() || p.pos.x < WAY + 183.0, "{seed} {t} {}", at(&w));
                }
            }
        });
    }

    /// 쓰러진 탑의 어디에 서 있든, 어느 쪽으로 구르든 다치거나 벽에 끼지 않는다. 멎으면 금빛 문이 밑에 있고 다시는 구르지 않는다.
    #[test]
    fn everyone_in_the_fallen_towers_survives_every_turn() {
        let spots: Vec<_> = (0..3).flat_map(|n| [1.0, 9.0, 18.0, 24.0, 26.4].into_iter().flat_map(move |x| [-2.6, 0.0, 2.6].map(|z| (n, x, z)))).collect();
        each(&spots, |&(n, x, z)| {
            for way in [-1.0, 1.0] {
                let mut w = from_camp(&[0, 1], 31);
                w.level.enemies.clear();
                let west = way::TOWERS[n];
                (0..2).for_each(|i| put(&mut w, i, west.x + if i == 0 { 14.0 } else { x }, west.y + 0.3, if i == 0 { way * 1.6 } else { z }));
                wait(&mut w, 30);
                way::deed(&mut w, 0, Deed::Pound);
                if n == 2 {
                    assert!(road(&w, 2).still() && loosed(&w) == 0, "혼자 찍었는데 무거운 탑이 굴렀다");
                    way::deed(&mut w, 1, Deed::Land(slam::THUD));
                }
                assert_eq!(loosed(&w), 1, "{n} 구르기 시작할 때 한 번 알린다");
                wait(&mut w, 200);
                let p = w.players[1].as_ref().unwrap();
                assert!(road(&w, n).short().abs() < 0.01 && road(&w, n).still(), "{n} {x} {z} {way} {}", road(&w, n).angle);
                assert!(w.falls == 0 && p.active() && p.ground.is_some() && (p.pos - road(&w, n).at).with_x(0.0).length() < 7.0, "{n} {x} {z} {way} {}", at(&w));
                if n != 1 {
                    assert!(road(&w, n).done(&w));
                    way::deed(&mut w, 0, Deed::Pound);
                    wait(&mut w, 60);
                    assert!(road(&w, n).still(), "{n} 다 굴린 탑이 다시 굴렀다");
                }
            }
        });
    }

    /// 짝이 멀리 있으면 무거운 탑도 한 사람이 굴린다. 구르는 탑과 본당은 덩굴이 매여 있는 동안 멎어 있다가 다시 구른다.
    #[test]
    fn a_vine_holds_what_rolls_by_itself() {
        let mut w = from_camp(&[0, 1], 31);
        put(&mut w, 0, way::TOWERS[2].x + 12.0, 4.8, 1.6);
        wait(&mut w, 20);
        way::deed(&mut w, 0, Deed::Pound);
        wait(&mut w, 200);
        assert!(road(&w, 2).done(&w), "멀리 있는 짝을 기다린다");
        for (n, x, y) in [(1, 240.0, 2.4), (3, 311.0, way::BASE)] {
            let mut w = from_camp(&[0, 1], 31);
            (0..2).for_each(|i| put(&mut w, i, x, y, i as f32 - 0.5));
            wait(&mut w, 110);
            let ring = road(&w, n).rings().start;
            let (tip, born) = (w.level.anchors[ring].pos, w.tick);
            w.level.floor_mut().spells.vine = Some(crate::spell::Raised { foot: Vec3::new(WAY + x, y, 0.0), tip, born, until: born + 480 });
            wait(&mut w, 200);
            let angle = road(&w, n).angle;
            assert!(road(&w, n).still(), "{n} 매었는데 구른다");
            wait(&mut w, 200);
            assert!(road(&w, n).angle == angle && (n == 3 || road(&w, n).short().abs() < 0.01), "{n}");
            wait(&mut w, 200);
            assert!(road(&w, n).angle != angle, "{n} 덩굴이 시들었는데 멎어 있다");
        }
    }

    /// 흔들리는 돌판의 어디에 서 있어도 미끄러져 떨어지지 않고, 본당의 어디에 서 있어도 끼지 않는다. 뚫린 데로 떨어지면 가까운 멎은 바닥으로 돌아온다.
    #[test]
    fn the_rafts_and_the_nave_carry_everyone() {
        let rafts: Vec<_> = way::RAFTS.into_iter().flat_map(|r| [0.12, 0.5, 0.88].into_iter().flat_map(move |t| [-3.4, 0.0, 3.4].map(move |z| r[0].lerp(r[1], t) + way::pitch(r) * Vec3::Z * z))).collect();
        each(&rafts, |&spot| {
            let mut w = from_camp(&[0], 31);
            w.level.floor_mut().drops.clear();
            put(&mut w, 0, spot.x, spot.y + 1.0, spot.z);
            wait(&mut w, 900);
            assert!(w.falls == 0 && (w.players[0].as_ref().unwrap().pos.x - WAY - spot.x).abs() < 1.5, "{spot} {}", at(&w));
        });
        let naves: Vec<_> = way::NAVES.into_iter().flat_map(|x| (0..8).flat_map(move |n| [-5.0, 0.0, 5.0].map(|z| (x + 1.4 + n as f32 * 2.7, z)))).collect();
        let falls: u32 = each(&naves, |&(x, z)| {
            let mut w = from_camp(&[0], 37);
            put(&mut w, 0, x, way::BASE + 0.4, z);
            // 돌아올 자리는 들어온 홍예다.
            let arch = way::ARCHES.iter().map(|(a, _)| a[0] + 2.0).chain([308.0]).filter(|a| *a < x).fold(0.0, f32::max);
            w.players[0].as_mut().unwrap().safe = Vec3::new(WAY + arch, way::BASE + RADIUS, 0.0);
            for t in 0..1700 {
                w.step([Input::default(); 2]);
                let p = w.players[0].as_ref().unwrap();
                assert!((p.pos.x - WAY - x).abs() < 30.0 && p.pos.y > -13.0, "{x} {z} {t} {}", at(&w));
            }
            wait(&mut w, 200);
            assert!(w.players[0].as_ref().unwrap().active(), "{x} {z} {}", at(&w));
            w.falls
        })
        .into_iter()
        .sum();
        println!("본당에서 가만히 서 있다가 떨어진 횟수 {falls} / {}", naves.len());
    }

    /// 돌판과 기둥, 층계참의 어디로 떨어져도 가까운 멎은 바닥으로 돌아온다. 가시 둑길에서 공을 놓친 사람은 둥지로 돌아가 다시 탄다.
    #[test]
    fn a_fall_on_the_way_back_costs_little() {
        let spots = [(9.0, 14.0, 21.0), (33.0, 11.0, 42.0), (54.0, 8.0, 66.0), (76.5, 4.0, 85.0), (231.0, 0.6, 231.0), (308.0, 4.8, 308.0)];
        each(&spots, |&(from, y, off)| {
            let mut w = from_camp(&[0], 31);
            w.level.enemies.clear();
            put(&mut w, 0, from, y + 0.3, way::line(from).z);
            wait(&mut w, 30);
            let p = w.players[0].as_mut().unwrap();
            assert!(p.ground.is_some(), "{from}");
            p.pos = Vec3::new(WAY + off, y + 1.0, 9.0);
            wait(&mut w, 500);
            let p = w.players[0].as_ref().unwrap();
            assert!(p.active() && p.ground.is_some() && (p.pos.x - WAY - off).abs() < 14.0 && p.pos.y > y - 1.0, "{from} {off} {}", at(&w));
        });
    }

    /// 널의 (x, z)에 앉힌다. x는 굴대에서 동쪽으로 잰 거리다.
    fn perch_on(w: &mut World, i: usize, x: f32, z: f32) {
        let (at, turn) = court::pivot();
        let spot = at + turn * Vec3::new(x, 0.0, z);
        let ground = w.level.ground_below(spot + Vec3::Y * 4.0).unwrap();
        w.players[i].as_mut().unwrap().seat(spot + Vec3::Y * (4.0 - ground.dist + RADIUS), Vec3::X);
    }

    /// 들린 서쪽을 세게 밟아야만 널이 눕고 쇠창살이 오른다. 어디에 서 있든 실려 갈 뿐 떨어지지 않고, 한 번 누우면 그대로다.
    #[test]
    fn only_a_slam_on_the_raised_end_lays_the_bridge() {
        for (i, x, deed, lays) in [(0, -5.0, Deed::Pound, true), (1, -5.0, Deed::Land(18.0), true), (0, 4.0, Deed::Pound, false), (1, -5.0, Deed::Land(12.0), false), (0, -5.0, Deed::Land(18.0), false)] {
            for z in [-2.6, 0.0, 2.6] {
                let mut w = from_camp(&[0, 1], 0);
                wait(&mut w, 400);
                perch_on(&mut w, i, x, z);
                perch_on(&mut w, 1 - i, 5.5, -z);
                wait(&mut w, 20);
                court::deed(&mut w, i, deed);
                assert_eq!(loosed(&w), usize::from(lays));
                wait(&mut w, 200);
                let floor = w.level.floor.as_ref().unwrap();
                assert_eq!((w.level.group_on(LIST, w.tick), floor.sets[floor.heart.leaf.set].value == 1.0), (lays, lays), "{i} {x} {z} {deed:?}");
                assert!(w.falls == 0 && w.players.iter().flatten().all(|p| p.active() && p.ground.is_some()), "{i} {x} {z} {}", at(&w));
                assert_eq!(w.level.gates.iter().find(|g| g.group == LIST).unwrap().t >= 1.0, lays);
            }
        }
    }

    /// 아는 재주를 다 써도 널을 눕히지 않고는 문루를 지나지도, 회랑에 오르지도 못한다. 떨어지면 가까운 돌판으로 돌아온다.
    #[test]
    fn nothing_but_the_bridge_opens_the_first_gate() {
        let seeds: Vec<u32> = (0..48).collect();
        let laid: usize = each(&seeds, |&seed| {
            let mut w = from_camp(&[0, 1], 0);
            wait(&mut w, 400);
            let [first, second, ..] = court::plates();
            let mut next = dice(seed + 500);
            let starts = [first.at, second.at, court::arc(-6.0, 4.0), court::arc(3.0, 3.0)];
            (0..2).for_each(|i| w.players[i].as_mut().unwrap().seat(starts[(seed as usize + i) % 4] + Vec3::Y * RADIUS, Vec3::X));
            let mut inputs = [Input::default(); 2];
            for t in 0..60 * 45 {
                if t % 8 == 0 {
                    inputs = [0; 2].map(|_| mash(&mut next));
                }
                let before = w.players.each_ref().map(|p| p.as_ref().map(|p| p.pos));
                w.step(inputs);
                if w.level.group_on(LIST, w.tick) {
                    return 1;
                }
                for (p, was) in w.players.iter().flatten().zip(before.into_iter().flatten()) {
                    assert!(p.pos.x < court::GATE.x + 0.6 && p.pos.y < TERRACE, "{seed} {t} {}", at(&w));
                    assert!(p.pos.distance(was) < 40.0 && w.room() == Some(0), "{seed} {t} {was} {}", at(&w));
                }
            }
            0
        })
        .into_iter()
        .sum();
        println!("{laid} / {}", seeds.len());
        assert!((1..seeds.len()).contains(&laid), "연 판과 못 연 판이 다 있어야 재는 것이 있다");
    }

    /// 자동 입력이 처음부터 동쪽 둑까지, 한 사람이 나갔다 와도 5초 넘게 가만히 서 있지 않는다.
    #[test]
    fn nobody_waits_long_on_the_listing_stones() {
        let away = (0..2).flat_map(|i| [120, 240, 330, 480].map(|at| (&[0, 1][..], Some((i, at)))));
        for (players, gone) in [(&[0][..], None), (&[1], None), (&[0, 1], None)].into_iter().chain(away) {
            let mut w = from_camp(players, 0);
            let mut idle = [0; 2];
            while w.players.iter().flatten().any(|p| p.pos.x < COURT + 71.0) {
                w.step([w.bot(0), w.bot(1)]);
                if let Some((i, at)) = gone {
                    match w.tick {
                        t if t == at => w.leave(i),
                        t if t == at + 240 => w.join(i),
                        _ => {}
                    }
                }
                for (n, p) in w.players.iter().enumerate().filter_map(|(n, p)| Some((n, p.as_ref()?))) {
                    // 공을 탄 사람은 제 발은 멎어 있어도 가고 있다.
                    idle[n] = if p.speed() < 0.5 && p.ride.is_none() { idle[n] + 1 } else { 0 };
                    assert!(idle[n] < 300 && w.tick < 60 * 40, "{players:?} {gone:?} {n} {}", at(&w));
                }
            }
            println!("{players:?} {gone:?} 돌판 길 {:.1}초, 떨어짐 {}", w.tick as f32 / 60.0, w.falls);
        }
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
        let courts = [(54.0, 4.0, 17.0), (62.0, 5.2, 16.0), (65.0, 5.2, 16.0), (73.0, layout::BANK, 6.0)].map(|(x, y, z)| Vec3::new(COURT + x, y, z));
        {
            let from = court::plates()[2].at + Vec3::Y * RADIUS;
            let mut w = heart(1);
            w.level.enemies.clear();
            w.players[0].as_mut().unwrap().pos = from;
            for goal in courts {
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
                    let stone = w.level.floor_mut().movers.iter().find(|m| m.from.x == COURT + 69.8).map(|m| m.block).map(|n| w.level.blocks[n].center);
                    let input = match stone.filter(|_| goal.y == layout::BANK) {
                        Some(at) if feet.x < COURT + 67.0 && at.x > COURT + 70.5 => Input { stick: walk(&w, 0, Vec3::new(COURT + 64.5, 5.2, 16.0)), ..Default::default() },
                        Some(at) if at.x < COURT + 72.5 => leap(&w, 0, at + Vec3::Y * 0.35),
                        _ => leap(&w, 0, goal),
                    };
                    w.step([input, Input::default()]);
                }
                assert!(there(&w), "{goal} {}", at(&w));
            }
            assert_eq!(w.falls, 0);
        }
    }

    /// 씨앗 둘을 키워 밟고 숨은 다락에 올라 동쪽 끝까지 걷는다.
    fn loft(w: &World, i: usize) -> Input {
        let (low, high) = (Vec3::new(4.8, 1.35, -4.8), Vec3::new(7.6, 3.55, -4.8));
        let p = w.players[i].as_ref().unwrap();
        let (at, feet) = (p.pos, p.pos.y - RADIUS);
        let on = |step: Vec3| feet > step.y - 0.1 && (at - step).with_y(0.0).length() < 1.7;
        let middle = Vec3::Y * 0.35;
        let grown = |step: Vec3| w.level.blocks.iter().any(|b| b.look == Look::Found && b.center.distance(step - middle) < 0.1);
        if feet > LOFT - 0.1 {
            Input { jump: p.vel.y > 0.0, stick: walk(w, i, Vec3::new(14.0, 0.0, -5.4)), ..Default::default() }
        } else if !grown(low) || on(low) && !grown(high) {
            let from = if grown(low) { low } else { Vec3::new(2.4, 0.0, -4.8) };
            let target = if grown(low) { high - middle } else { low - middle };
            let (stick, aimed) = line_up(w, i, from, target);
            Input { stick, attack: aimed, jump: aimed && grown(low), ..Default::default() }
        } else if on(low) || p.ground.is_none() && at.x > 5.0 && at.x < 7.0 {
            leap(w, i, high)
        } else if on(high) || feet > 3.0 {
            leap(w, i, Vec3::new(11.0, LOFT, -5.0))
        } else {
            leap(w, i, low)
        }
    }

    /// 숨은 다락은 물의 룬이 있어야만 오른다.
    #[test]
    fn loft_needs_the_tide_wand() {
        for (weapon, reached) in [(GUST, false), (TIDE, true)] {
            let mut w = heart(1);
            w.level.enemies.clear();
            w.heroes[0].weapon = weapon;
            let mut top: f32 = 0.0;
            for _ in 0..60 * 20 {
                let input = loft(&w, 0);
                w.step([input, Input::default()]);
                let p = w.players[0].as_ref().unwrap();
                top = top.max(if p.ground.is_some() { p.pos.y - RADIUS } else { 0.0 });
            }
            assert_eq!(top > LOFT - 0.2, reached, "{top} {}", at(&w));
        }
    }

    /// 창 너머의 종을 쳐야 윗길의 창살이 내려가고, 두 번 굴러야 아랫문의 창살이 내려간다. 무엇을 세우든 그 앞에서는 지나지 못한다.
    #[test]
    fn nothing_but_the_bell_and_the_drum_opens_the_upside_down_castle() {
        let starts = [Vec3::new(94.0, layout::EAVES, 0.0), Vec3::new(drum::WEST - INVERT + 3.0, 0.0, 0.0)];
        let plays: Vec<_> = (0..2).flat_map(|k| (0..32).map(move |seed| (k, seed))).collect();
        each(&plays, |&(k, seed): &(usize, u32)| {
            let mut w = from_camp(&[0, 1], 14);
            (0..2).for_each(|i| w.players[i].as_mut().unwrap().seat(starts[k] + Vec3::new(INVERT, 0.6, i as f32 * 2.0 - 1.0), Vec3::X));
            let (mut next, mut inputs) = (dice(seed + 700 + k as u32 * 50), [Input::default(); 2]);
            for t in 0..60 * 50 {
                if t % 8 == 0 {
                    inputs = [0; 2].map(|_| mash(&mut next));
                }
                w.step(inputs);
                if w.room() != Some(3) {
                    assert_eq!(w.room(), Some(2), "종과 방을 거치지 않고 나갔다 {k} {seed} {t}");
                    break;
                }
                let floor = w.level.floor.as_ref().unwrap();
                let rolled = floor.drum.as_ref().is_some_and(|d| d.turned + 1 >= drum::TURNS);
                for p in w.players.iter().flatten().filter(|p| p.active()) {
                    let (x, y) = (p.pos.x - INVERT, p.pos.y);
                    assert!(k == 1 || w.level.gates.iter().any(|g| g.group == layout::WINDOW && g.t > 0.0) || x < 100.6, "창살을 지났다 {seed} {t} {}", at(&w));
                    assert!(k == 0 || rolled || x > drum::WEST - INVERT - 1.2 || y > 14.0, "아랫문을 지났다 {seed} {t} {}", at(&w));
                }
            }
        });
    }

    /// 윗길의 어디에 서도 발이 닿고, 궁륭의 가운데로 흘러내려 골에 빠지지 않는다.
    #[test]
    fn the_vaults_carry_everyone() {
        let mut w = from_camp(&[0], 12);
        w.level.enemies.clear();
        for ([a, b], _) in upside::VAULTS {
            for t in [0.05, 0.3, 0.5, 0.7, 0.95] {
                for z in [-4.4, -2.0, 0.0, 2.0, 4.4] {
                    let x = a + (b - a) * t;
                    if (x - 100.0).abs() < 1.2 {
                        continue;
                    }
                    w.players[0].as_mut().unwrap().seat(Vec3::new(INVERT + x, upside::top(x) + 1.4, z), Vec3::X);
                    wait(&mut w, 60);
                    let p = w.players[0].as_ref().unwrap();
                    assert!(p.ground.is_some() && (p.pos.y - RADIUS - upside::top(p.pos.x - INVERT)).abs() < 0.9, "{x} {z} {}", at(&w));
                }
            }
        }
    }

    fn castle(w: &World) -> &model::Model {
        &w.level.floor.as_ref().unwrap().heart.model
    }

    /// 두 사람이 아무렇게나 움직여도, 가구가 비킨 적 없는 문은 지나지 못하고 다 건너기 전에는 나가지 못한다.
    #[test]
    fn nothing_but_weight_opens_the_model_castle() {
        let rooms = [Vec3::new(44.0, 0.6, 2.0), Vec3::new(56.5, 0.6, 1.0), Vec3::new(60.0, 0.6, -9.0), Vec3::new(75.0, 0.6, -4.0), Vec3::new(77.0, 0.6, 8.0)];
        let plays: Vec<_> = (0..5).flat_map(|k| (0..24).map(move |seed| (k, seed))).collect();
        let past: Vec<bool> = each(&plays, |&(k, seed)| {
            let mut w = from_camp(&[0, 1], 18);
            // 한 사람은 문 앞에, 다른 사람은 서재에 있다.
            w.players[0].as_mut().unwrap().seat(rooms[k] + Vec3::X * MEMORY, Vec3::X);
            let (mut next, mut inputs, mut open, mut past) = (dice(seed + 5000 + k as u32 * 97), [Input::default(); 2], [false; 5], false);
            for t in 0..60 * 40 {
                if t % 8 == 0 {
                    inputs = [0; 2].map(|_| mash(&mut next));
                }
                w.step(inputs);
                if w.room() != Some(5) {
                    assert!(w.room() == Some(4) || w.level.group_on(model::ACROSS, w.tick), "건너지 않고 나갔다 {k} {seed} {t}");
                    break;
                }
                (0..5).for_each(|n| open[n] |= w.level.floor.as_ref().unwrap().sets[castle(&w).sets[n]].value > 0.1);
                let p = w.players[0].as_ref().unwrap();
                let next = if p.pos.x > MEMORY + 88.6 { 5 } else { model::stop(p.pos).unwrap() };
                past |= next > k;
                assert!((k..next).all(|n| open[n]), "{k} {seed} {t} {next} {open:?} {}", at(&w));
            }
            past
        });
        println!("{} / {}", past.iter().filter(|&&p| p).count(), plays.len());
        assert!(past.iter().any(|&p| p), "아무도 지나지 못했으면 잰 것이 없다");
    }

    /// 문틈과 가구 둘레의 어디에 서 있어도, 가구가 오가는 동안 끼거나 벽을 지나 밀려나지 않는다.
    #[test]
    fn the_sliding_furniture_buries_no_one() {
        let spots: Vec<_> = (0..5).flat_map(|k| [-4.2, -2.0, 0.0, 2.0, 4.2].into_iter().flat_map(move |along| [-0.2, 0.9, 2.6].map(|off| (k, along, off)))).filter(|&(_, along, off): &(usize, f32, f32)| off > 0.0 || along == 0.0).collect();
        each(&spots, |&(k, along, off)| {
            let model::Slider { at: from, way, gap } = &model::SLIDERS[k];
            let away = (*from - *gap).normalize();
            let mut w = from_camp(&[0, 1], 18);
            w.level.enemies.clear();
            w.level.floor_mut().blades.clear();
            w.players[0].as_mut().unwrap().seat(*gap + away * off + way.normalize() * along + Vec3::Y * 0.6, Vec3::X);
            for n in 0..6 {
                let side = way.normalize() * if n % 2 == 0 { 5.2 } else { -5.2 };
                for _ in 0..180 {
                    w.players[1].as_mut().unwrap().seat(model::STUDIES[0] + side + Vec3::Y * 0.6, Vec3::X);
                    w.step([Input::default(); 2]);
                }
                let p = w.players[0].as_ref().unwrap();
                assert!(w.falls == 0 && p.active() && p.ground.is_some() && (p.pos - model::HEART).abs().cmplt(Vec3::new(28.0, 2.0, 18.0)).all(), "{k} {along} {off} {n} {}", at(&w));
            }
        });
    }

    /// 짝이 탁자의 어디를 밟은 채 자리를 비워도, 성 속의 사람은 제 무게로 건너편까지 간다.
    #[test]
    fn an_idle_giant_strands_no_one() {
        let spots: Vec<usize> = (0..9).collect();
        each(&spots, |&n| {
            let mut w = from_camp(&[0, 1], 18);
            let off = if n == 8 { Vec3::Z * 9.0 } else { Quat::from_rotation_y(n as f32 * FRAC_PI_4) * Vec3::X * 5.2 };
            w.players[1].as_mut().unwrap().seat(model::STUDIES[0] + off + Vec3::Y * 0.6, Vec3::X);
            while w.players[0].as_ref().unwrap().pos.x < MEMORY + 98.0 {
                w.step([w.bot(0), Input::default()]);
                assert!(w.tick < 60 * 120, "{n} {}", at(&w));
            }
            println!("{n} {:.1}초", w.tick as f32 / 60.0);
        });
    }

    /// 거꾸로, 모형 속의 어디에 가만히 서 있는 짝도 남은 사람의 문을 붙들지 않는다. 화면은 성을 따라 눈에 띄게 기운다.
    #[test]
    fn an_idle_partner_inside_the_model_strands_no_one() {
        let spots = [(38.0, 1.0), (45.0, 0.0), (50.0, 14.0), (66.0, 14.0), (60.0, -12.0), (75.0, 10.0)];
        let plays: Vec<_> = (0..2).flat_map(|i| spots.map(|s| (i, s))).collect();
        each(&plays, |&(i, (x, z))| {
            let mut w = from_camp(&[0, 1], 18);
            w.players[1 - i].as_mut().unwrap().seat(Vec3::new(MEMORY + x, 0.6, z), Vec3::X);
            let mut most = 0.0f32;
            while w.players[i].as_ref().unwrap().pos.x < MEMORY + 98.0 {
                let mut inputs = [Input::default(); 2];
                inputs[i] = w.bot(i);
                w.step(inputs);
                most = most.max(w.level.floor_mut().bank[i].abs());
                assert!(w.tick < 60 * 150, "{i} {x} {z} {}", at(&w));
            }
            assert!((0.03..0.1).contains(&most), "{i} {x} {z} 화면이 {most} 기울었다");
        });
    }

    /// 예배당에서 쏟아진 사람이 비탈머리의 어느 끝으로 걸어 나가도 비탈 밑의 막힌 데로 떨어지지 않는다.
    #[test]
    fn nobody_walks_off_a_landing_into_a_dead_end() {
        for n in 0..eye::COUNT - 1 {
            for (i, z) in [(0, -4.8), (1, 0.0), (0, 6.8)] {
                let mut w = from_camp(&[i], CAMPS[6] + n + 1);
                w.level.enemies.clear();
                wait(&mut w, 400);
                let y = eye::step(n) - eye::LANDING;
                w.players[i].as_mut().unwrap().seat(Vec3::new(eye::axle(n).x, y + RADIUS, z), Vec3::X);
                for _ in 0..240 {
                    let mut inputs = [Input::default(); 2];
                    inputs[i].stick = walk(&w, i, Vec3::new(eye::head(n) + (eye::head(n) - eye::axle(n).x).signum() * 3.0, 0.0, z));
                    w.step(inputs);
                }
                let p = w.players[i].as_ref().unwrap();
                assert!((p.pos.y - RADIUS - y).abs() < 0.1 && (p.pos.x - eye::head(n)).abs() < 0.7, "{n} {i} {z} {}", at(&w));
            }
        }
    }

    /// 갱의 디딤돌 너머로 떨어진 사람은 벽 밑이 아니라 디딤돌 앞에서 되살아나고, 마지막 예배당 밑으로 떨어진 사람은 남쪽으로 걸어 나온다.
    #[test]
    fn a_fall_never_ends_under_a_wall() {
        for (x, z) in [(18.6, -4.0), (18.6, 1.0), (19.6, -2.0)] {
            let mut w = from_camp(&[0], 7);
            wait(&mut w, 120);
            // 되살아날 자리는 디딤돌 앞에서 밟은 땅이다.
            w.players[0].as_mut().unwrap().pos = Vec3::new(SHAFT + x, 3.0, z);
            wait(&mut w, 400);
            let p = w.players[0].as_ref().unwrap();
            assert!(p.ground.is_some() && p.pos.x < SHAFT + 17.8, "{x} {z} {}", at(&w));
        }
        let mut w = from_camp(&[0], 29);
        let under = Vec3::new(eye::axle(5).x, RADIUS, 0.0);
        w.players[0].as_mut().unwrap().seat(under, Vec3::Z);
        for _ in 0..120 {
            let stick = walk(&w, 0, under.with_z(5.0));
            w.step([Input { stick, ..Default::default() }, Default::default()]);
        }
        assert!(w.players[0].as_ref().unwrap().pos.z > 4.0, "{}", at(&w));
    }

    /// 가라앉은 궁륭의 끝에서 살살 걸어도 턱에 걸려 멎지 않는다.
    #[test]
    fn nobody_stubs_a_toe_at_the_end_of_a_vault() {
        for (from, to) in [(24.0f32, 31.5f32), (28.6, 31.5), (22.0, 16.0), (66.0, 75.5), (72.6, 75.5), (66.0, 58.5)] {
            for stick in [0.3, 0.6, 1.0] {
                let mut w = from_camp(&[0], 13);
                w.level.enemies.clear();
                w.players[0].as_mut().unwrap().seat(Vec3::new(INVERT + from, upside::top(from) + RADIUS + 0.02, 1.0), Vec3::X);
                wait(&mut w, 30);
                let mut inputs = [Input::default(); 2];
                while w.players[0].as_ref().unwrap().pos.y > EAVES - 1.5 {
                    inputs[0].stick = walk(&w, 0, Vec3::new(INVERT + to, 0.0, 1.0)).normalize_or_zero() * stick;
                    w.step(inputs);
                    assert!(w.tick < 900, "{from} {to} {stick} {}", at(&w));
                }
            }
        }
    }

    /// 도개교가 내려오는 동안 판이 멈추거나 눈이 사람을 떠나지 않고, 길 끝에 선 사람의 화면 앞에서 다리가 눕는다.
    #[test]
    fn the_bridges_come_down_in_front_of_whoever_calls_them() {
        for (players, side) in [(&[0][..], -1.0f32), (&[1], 1.0), (&[0, 1], -1.0)] {
            let mut w = from_camp(players, 17);
            wait(&mut w, 400);
            for &i in players {
                let side = if i == 0 { side } else { 1.0 };
                w.players[i].as_mut().unwrap().seat(well::at(side, 140.0, 28.0) + Vec3::Y * 0.6, Vec3::NEG_Z);
            }
            w.cut_cameras();
            let mut down = 0;
            for _ in 0..60 * 4 {
                w.step(Default::default());
                if !w.level.group_on(MEET, w.tick) || down > 80 {
                    continue;
                }
                down += 1;
                assert!(w.reveal.is_none() && !w.one_screen, "{players:?} {down}");
                for (p, camera) in w.players.iter().zip(&w.cameras).filter_map(|(p, c)| Some((p.as_ref()?, c))) {
                    // 다리판의 아홉 자리 가운데 셋은 늘 그 사람의 화면에 든다.
                    let (pose, (leaf, turn)) = (camera.pose(), well::leaf((p.pos.x - well::MID.x).signum()));
                    let spots = (0..9).map(|k| leaf + turn * Vec3::new((k % 3 - 1) as f32 * 3.5, 0.0, (k / 3 - 1) as f32 * 4.5));
                    let seen = spots.filter(|&s| crate::camera::report::sees([pose.eye, pose.target], pose.lens, if w.solo() { 16.0 / 9.0 } else { 637.0 / 720.0 }, s)).count();
                    assert!(pose.eye.distance(p.pos) < 18.0 && seen >= 3, "{players:?} {down} 눈 {} 다리 {seen} {}", pose.eye, at(&w));
                }
            }
            assert!(down > 80, "{players:?} {down} {}", at(&w));
        }
    }

    use crate::boss::tests::{arena, carry, footing, spot, staged};

    /// 그렝이의 자리들이 놓인 가운데.
    const HOME: Vec3 = crate::keep::AXIS[crate::keep::FOOT];

    fn thief(w: &mut World) -> &mut Boss {
        w.level.floor_mut().boss.as_mut().unwrap()
    }

    /// 도둑의 동작은 대부분 그렝이가 물려받았으므로 그의 자리에서 본다.
    fn stage(form: usize, beat: (u32, u32), who: &[usize]) -> World {
        staged(Place::Keep, [0, 3, 6, 8][form], beat, who)
    }

    /// 물려주지 않은 동작은 도둑의 무대에서 본다. 이것을 쓰는 시험은 도둑과 함께 지운다.
    fn stolen(form: usize, beat: (u32, u32), who: &[usize]) -> World {
        staged(Place::Heart, [0, 3, 6, 8][form], beat, who)
    }

    /// 방금 정말 구르기 시작했다고 알린 횟수.
    fn loosed(w: &World) -> usize {
        w.notices.iter().filter(|n| n.tick == w.tick && n.event == crate::Event::Cue(slam::LOOSE)).count()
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

    /// 던진 것은 자리마다 다른 돌이 되고, 마무리에는 셋이 함께 나온다. 몸으로 치면 모두 되돌아간다.
    #[test]
    fn thrown_things_can_be_given_back() {
        let all = [Element::Wind, Element::Fire, Element::Water].map(PropKind::Orbit);
        for (form, act, kinds) in [(0, act::THROW, &all[..1]), (1, act::THROW, &all[1..2]), (2, act::THROW, &all[2..]), (3, act::MEDLEY, &all[..])] {
            let mut w = stage(form, (act, 3), &[0]);
            wait(&mut w, 190 + 80 * u32::from(act == act::MEDLEY));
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
            let mut w = stolen(form, (flight, 1), &[0]);
            wait(&mut w, 60);
            for _ in 0..9 {
                let at = thief(&mut w).pos;
                w.strike_boss(10.0, None, at);
            }
            assert!(thief(&mut w).dazed > 100, "{flight}");
            wait(&mut w, 2);
            assert!(thief(&mut w).act % 10 == act::DRIFT && thief(&mut w).grip == 0.0);

            let mut w = stolen(form, (flight, 1), &[0]);
            wait(&mut w, 445);
            assert!(thief(&mut w).act != flight && thief(&mut w).grip == 0.0 && thief(&mut w).dazed == 0);

            let mut w = stolen(form, (flight, 1), &[0]);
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

    /// 속임수에는 다치지 않고, 진짜 돌진은 끝에 박아 비틀거린다. 구슬에 걸리면 더 오래 그런다.
    #[test]
    fn a_rush_hurts_only_for_real_and_ends_in_a_crash() {
        for (level, marble) in [(1, false), (2, false), (3, false), (1, true)] {
            let mut w = stage(1, (act::RUSH, level), &[0]);
            let ready = wind_up(thief(&mut w)) + act::WIND_UP;
            for _ in 0..ready - 1 {
                assert!(!duel::rams(thief(&mut w)));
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
            assert!(duel::rams(thief(&mut w)));
            for _ in 0..if level == 3 { 400 } else { 160 } {
                if thief(&mut w).dazed == 0 {
                    wait(&mut w, 1);
                }
            }
            let dazed = thief(&mut w).dazed;
            assert!(dazed > 0 && (dazed > CRASH) == marble, "{level} {marble} {dazed}");
        }
    }

    /// 덮치거나 찍기 전에는 곁에 있어도 다치지 않고, 덮칠 때는 벽에서 미끄러지지 않고 굳힌 방향으로만 간다.
    #[test]
    fn a_body_warns_before_it_hurts_and_keeps_to_its_lane() {
        for (form, act, free) in [(0, act::DIVE, act::CROUCH), (1, act::STOMP, act::RISE)] {
            let mut w = stolen(form, (act, 1), &[0]);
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
            let mut w = stolen(0, (act::DIVE, 1), &[0]);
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
        let layers = [(0, act::SWEEP), (0, act::THROW), (1, act::SPIRAL), (1, act::BOLT), (2, act::HAIL), (2, act::SOB), (2, act::FLOOD), (1, act::STOMP), (3, act::HAIL), (3, act::FLOOD), (3, act::SWEEP)];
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
                        assert!(h.ticks >= 30 || near || act == act::STOMP || h.kind == HazardKind::Ring && floor.boss.as_ref().unwrap().act == act::STOMP, "{act} {level} {spot} {h:?}");
                    }
                }
            }
        }
    }

    /// 마무리의 바람개비와 거울을 `gap`틱 사이로 멈추면 보호가 풀리는지.
    fn breaks(who: &[usize], gap: u32) -> bool {
        let mut w = stolen(3, (act::PAIR, 1), who);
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

    /// 장치를 하나도 풀지 않고 보스만 맞혀도 끝난다. 장치 둘을 멈추는 것은 마무리뿐이다.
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
        }
        panic!("이기지 못했다 {}", at(&w));
    }

    /// 바람개비를 멈춰 둔 동안 거울이 저절로 사라지면 그것으로 풀린다.
    #[test]
    fn the_last_guard_falls_when_only_stopped_devices_are_left() {
        let mut w = stolen(3, (act::PAIR, 1), &[0]);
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
            let from = HOME + isles::WATER + isles::ROCKS[1] + Vec3::new(-3.0, 0.5, z);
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
        let here = crate::boss::tests::field(&w).holds(at);
        assert!(here && (at - HOME - isles::FIRE).with_y(0.0).length() < isles::FIRE_HALF * 1.5 && thief(&mut w).act % 10 == act::CHANGE, "{at}");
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
        for place in [Place::Keep, Place::Steeple] {
            let mut w = arena(place, 9, &[0]);
            w.party.cleared = vec![Place::Roof, Place::Belfry, Place::Glass, Place::Keep];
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
        let mut w = arena(Place::Keep, 5, &[0]);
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

    /// 가까이에 남은 동전부터 줍고, 없으면 완주하는 길을 이어 간다. 이따금은 동전을 두고 앞으로 가서 한자리에 매이지 않는다.
    fn gather(b: Bot, _: u32) -> Input {
        let feet = b.feet();
        let coins = &b.w.level.floor.as_ref().unwrap().coins;
        let far = |c: &&Vec3| (**c - feet).with_y(0.0).length();
        let near = coins.iter().filter(|c| far(c) < 8.0 && (c.y - 0.7 - feet.y).abs() < 2.5).min_by(|x, y| far(x).total_cmp(&far(y)));
        match near.filter(|_| b.w.tick % 1200 < 700) {
            Some(c) => b.go(c.x, c.y - 0.7, c.z),
            None => b.w.bot(b.i),
        }
    }

    /// 남쪽 뜰의 두 조각을 차례로 밟는다.
    fn yards(b: Bot, _: u32) -> Input {
        let next = b.w.level.floor.as_ref().unwrap().coins.iter().find(|c| c.z > 15.0).copied().unwrap_or(b.feet());
        let goal = if next.y > 5.0 && b.feet().x < COURT + 60.0 { Vec3::new(COURT + 62.0, 5.2, 16.0) } else { next - Vec3::Y * 0.7 };
        leap(b.w, b.i, goal)
    }

    /// 매달린 방의 서쪽을 찍어 동쪽이 들린 톱니에 걸고 막다른 발코니로 오른다.
    fn balcony(b: Bot, _: u32) -> Input {
        let (c, x) = (stump(b.w), b.feet().x - COURT);
        if c.caught() && !c.westward() {
            return if x > 103.0 { leap(b.w, b.i, Vec3::new(COURT + 106.4, TERRACE, 3.4)) } else { b.walk(Vec3::new(COURT + 104.0, 0.0, -0.5)) };
        }
        let there = (x - 84.0).abs() < 1.0;
        let floor = b.w.level.floor.as_ref().unwrap();
        if there || b.p.ground.is_none() { super::bot::Heart { b, floor }.thump(c.speed == 0.0) } else { b.walk(Vec3::new(COURT + 84.0, 0.0, -1.0)) }
    }

    /// 고리를 `side` 쪽으로 돈다.
    fn round(b: Bot, side: f32) -> Input {
        let off = b.p.pos - well::MID;
        b.walk(well::at(side, (off.x * side).atan2(off.z).to_degrees().max(0.0) + 8.0, 28.0))
    }

    /// 고리를 쓰지 않고 두 번 뛰어 건너며 허공의 동전 셋을 꿴다.
    fn chasm(b: Bot, _: u32) -> Input {
        let x = b.feet().x - INVERT;
        if x > 60.5 {
            return Input::default();
        }
        let again = x > 48.9 && b.p.air_jump && !b.p.held.jump;
        Input { jump: if b.p.ground.is_some() { x > 39.8 } else { b.p.vel.y > 0.0 || again }, ..b.walk(Vec3::new(b.feet().x + 8.0, 0.0, 0.0)) }
    }

    /// 본당을 달리다가 둘째 홍예에 내려서서 두 동전을 줍는다.
    fn arch(b: Bot, _: u32) -> Input {
        let left = b.w.level.floor.as_ref().unwrap().coins.iter().find(|c| (c.x - WAY - 365.9).abs() < 0.1);
        left.filter(|_| b.feet().x > WAY + 361.0).map_or(b.w.bot(b.i), |&c| b.walk(c))
    }

    /// 창으로 천천히 걸어 나가 바로 밑의 동전 줄을 따라 떨어진다.
    fn window(b: Bot, t: u32) -> Input {
        if b.feet().y > 9.0 { b.walk(Vec3::new(INVERT + 139.0, 0.0, 0.0)) } else { gather(b, t) }
    }

    /// 벽 앞의 동전을 줍고 그 벽을 쏜다.
    fn shop(b: Bot, t: u32) -> Input {
        if t < 60 { b.walk(Vec3::new(INVERT + 21.0, 0.0, -2.6)) } else { Input { attack: true, ..Default::default() } }
    }

    /// 서재의 탁자를 서쪽으로 돌아 이정표를 켜고, 탁자의 테에 놓인 동전을 줍는다.
    fn study(b: Bot, t: u32) -> Input {
        if t < 120 { b.go(MEMORY + 6.0, 0.0, -5.0) } else if t < 240 { b.go(MEMORY + 8.0, 0.0, 6.0) } else { b.go(MEMORY + 16.0, 0.0, 5.2) }
    }

    /// 이름, 떠나는 자리, 이미 푼 묶음, 걸리는 초, 하는 일.
    macro_rules! route {
        ($name:literal, [$x:expr, $y:expr, $z:expr], $lit:expr, $seconds:expr, $play:expr) => {
            Route { name: $name, from: Vec3::new($x, $y, $z), needs: &[], wand: None, lit: $lit, play: |w, i, t| $play(Bot::new(w, i, w.players[i].as_ref().unwrap()), t), ticks: 60 * $seconds }
        };
    }

    /// 완주하는 길에서 벗어난 것들. 앞에서부터 방의 차례다.
    const ROUTES: &[Route] = &[
        route!("앞마당", [COURT + 4.0, 0.0, -1.0], &[], 60, gather),
        route!("둘째 돌판", [COURT + 25.9, 1.1, 4.3], &[], 3, |b: Bot, _| b.walk(Vec3::new(COURT + 30.0, 0.0, 6.0))),
        route!("다락", [COURT + 4.0, 0.0, -1.0], &[], 20, |b: Bot, _| loft(b.w, b.i)),
        route!("떨어져 나간 뜰", [COURT + 54.0, 2.8, 6.0], &[], 15, yards),
        route!("막다른 발코니", [COURT + 90.0, BANK, 4.6], &[], 30, balcony),
        route!("회랑", [COURT + 55.7, 13.3, -5.4], &[YARD], 5, gather),
        route!("화덕", [HALL + 98.4, 0.0, -4.2], &[], 5, gather),
        route!("화덕 너머", [HALL + 112.3, 0.0, 0.0], &[], 3, |b: Bot, _| b.go(HALL + 116.0, 0.0, 2.6)),
        route!("국자", [HALL + 62.0, 0.0, -14.1], &[], 3, gather),
        route!("갱과 거꾸로 선 성", [SHAFT + 6.7, 0.0, -3.8], &[], 120, gather),
        route!("고리로 건너는 골", [INVERT + 34.8, EAVES, -1.2], &[], 5, chasm),
        route!("창", [INVERT + 131.1, 21.1, -1.0], &[], 15, window),
        route!("숨은 가게", [INVERT + 21.2, 0.0, -1.0], &[], 5, shop),
        route!("서쪽 고리", [RING + 34.9, 6.0, 23.3], &[], 12, |b, _| round(b, -1.0)),
        route!("동쪽 고리", [RING + 34.9, 6.0, 23.3], &[], 12, |b, _| round(b, 1.0)),
        route!("서재", [MEMORY + 18.3, 0.0, -10.8], &[], 8, study),
        route!("책장 앞", [MEMORY + 62.0, 0.0, -8.8], &[], 3, |b: Bot, _| b.go(MEMORY + 60.0, 0.0, -10.0)),
        route!("화분 너머", [MEMORY + 77.3, 0.0, 7.0], &[], 5, gather),
        route!("모형", [MEMORY + 25.7, 0.0, -0.9], &[], 60, gather),
        route!("예배당과 돌아가는 길", [EYE + 3.3, 56.0, -3.4], &[], 150, gather),
        route!("탑 앞", [WAY + 195.7, 0.0, -0.8], &[], 3, |b: Bot, _| b.go(WAY + 192.0, 0.0, 2.6)),
        route!("둘째 홍예", [WAY + 305.9, 4.8, 0.0], &[], 15, arch),
    ];

    /// 혼자 온 1P가 동전과 이정표와 숨은 가게를 하나도 빠짐없이 얻는다.
    #[test]
    fn one_player_unlocks_everything() {
        everything(Place::Heart, 0, ROUTES);
    }

    /// 갱의 동쪽 윗길에 놓인 과일은 돌 속에 묻혀 있지 않아 걸어가 먹을 수 있다.
    #[test]
    fn the_fruit_on_the_east_ledge_can_be_eaten() {
        let mut w = from_camp(&[0], 9);
        w.heroes[0].hp = 1.0;
        let n = w.level.fruits.iter().position(|f| f.pos.x > SHAFT && f.pos.y == tumble::EAST + 0.8).unwrap();
        let fruit = w.level.fruits[n].pos;
        for _ in 0..60 * 5 {
            let input = Input { stick: walk(&w, 0, fruit), ..Default::default() };
            w.step([input, Input::default()]);
        }
        assert!(w.level.fruits[n].ripe_at > w.tick, "{fruit} {}", at(&w));
    }
}
