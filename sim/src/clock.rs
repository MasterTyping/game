//! 성 2층 "태엽 탑". 배치는 `halls`, 자동 입력은 `run`에 있고 여기에는 이야기와 보스가 있다.
//!
//! 앞마당 | 톱니 현관 | 저울 우물 | 시계판 | 추의 방 | 오르골 | 되풀이되는 일 분 | 종탑과 강하 | 째깍의 무대(`face`)

pub mod arbor;
pub mod belfry;
pub mod court;
pub mod dial;
pub mod echo;
pub mod face;
pub(crate) mod halls;
pub mod nave;
mod run;
pub mod sway;
pub mod tune;
pub mod well;
pub mod works;

use glam::{Quat, Vec3};

use crate::arena::Stage;
use crate::boss::{Arena, Beat, Boss, HazardKind, Layer, Prop, PropKind, Touch};
use crate::castle::{DEPTH, Place};
use crate::story::{Line, Speaker, blush, cry, ease, say, shout, smile, tease, wonder};
use crate::{DT, World};

pub use halls::*;
pub(crate) use run::{bot, goal};

const CLOCK: Speaker = Speaker::Boss(Place::Clock);

pub(crate) const ENTER: &[Line] = &[
    shout(Speaker::Shadow, "늦었다. 이제야 온 것이냐?"),
    tease(Speaker::One, "기다리고 있었구나."),
    shout(Speaker::Shadow, "종소리를 세고 있었을 뿐이다. 불은 째깍이 쥐고 있다. 그만 돌아가라."),
    say(Speaker::One, "종이 몇 번 울렸지?"),
    blush(Speaker::Shadow, "...서른여섯 번. 올 때까지 다 셌어."),
    tease(Speaker::Two, "종만 센 것은 아니었군."),
    say(Speaker::One, "움직이는 것은 박자를 보고 타자. 톱니에는 닿지 말자."),
];
pub(crate) const BOSS: &[Line] = &[
    shout(CLOCK, "손님. 약속보다 삼 초 늦었다."),
    wonder(Speaker::One, "약속한 일이 없습니다."),
    say(CLOCK, "당직표에 적혀 있다. 이 시각, 손님. 적은 이는 불명. 글씨는 곱다."),
    say(Speaker::One, "이 탑에 있는 불을 찾으러 왔습니다. 돌려주십시오."),
    say(CLOCK, "거절한다. 이 태엽 열쇠를 꽂은 뒤로 불은 내 말을 듣는다. 창문을 닫아라. 바람은 질색이다."),
    tease(Speaker::Two, "방금 약점을 보고하셨군요."),
    blush(CLOCK, "...방금 한 말은 일지에서 빼라."),
    shout(Speaker::One, "바람의 대롱을 쓰자! 등의 태엽이 다 풀려 어지러워할 때를 노리자!"),
];
pub(crate) const WON: &[Line] = &[
    cry(CLOCK, "태엽이 다 풀렸다. 두건 쓴 이가 조용한 밤은 싫다기에, 며칠 밤을 앉지 않고 종을 쳤다."),
    say(Speaker::One, "노래가 그친 뒤로 밤이 고요했겠군요."),
    say(CLOCK, "노래가 있던 밤에도 잠깐은 고요했다. 노래는 '누가 이 밤을 지키나' 묻고, 꼭 열두 박 동안 멎었다."),
    say(Speaker::One, "누가 대답했습니까?"),
    ease(CLOCK, "아무도 없었다. 당직은 나였다. 나라도 대답해야 했다. ...불을 넘긴다. 꺼뜨리지 마라."),
    smile(Speaker::One, "이어받겠습니다. 불의 대롱이면 길을 막은 쇠문도 녹일 수 있겠습니다."),
    say(Speaker::Princess, "아리입니다. 저는 성 꼭대기, 가장 큰 유리구슬 안에 있습니다."),
    say(Speaker::One, "다치신 데는 없습니까?"),
    blush(Speaker::Princess, "다친 데는 없습니다. 새 옷이 잘 어울리십니다."),
    wonder(Speaker::One, "거기서 여기가 보이십니까?"),
    blush(Speaker::Princess, "...발소리가 달라졌습니다. 요즘은 그 소리만 세고 있습니다."),
    tease(Speaker::Two, "옷이 어울리는지도 발소리로 아시는군요."),
];

/// 째깍의 동작. 그림도 이 번호를 본다.
pub mod act {
    /// 숨을 고르며 다음 동작을 정한다.
    pub const SIT: u32 = 0;
    pub const HOP: u32 = 1;
    pub const SPIT: u32 = 2;
    pub const BOMBS: u32 = 3;
    /// 태엽이 풀려 어지럽다.
    pub const DIZZY: u32 = 4;
    /// 길을 따라 구르는 톱니를 내보낸다.
    pub const GEARS: u32 = 5;
    /// 태엽 갑옷을 입는다. 발판 둘이 솟는다.
    pub const CLAD: u32 = 6;
    /// 사람이 선 줄로 곧게 들이받는다. 벽에 부딪치면 비틀거린다.
    pub const CHARGE: u32 = 7;
    /// 긴 시곗바늘로 바닥을 낮게 훑는다.
    pub const TONGUE: u32 = 8;
    /// 서쪽 벽과 동쪽 벽에서 번갈아 물결이 온다.
    pub const PENDULUM: u32 = 9;
    /// 무대 한가운데에서 긴 바늘과 짧은 바늘이 돈다.
    pub const CHIME: u32 = 10;
    /// 웅크렸다가 뛰어오르는 틱과 내려앉는 틱.
    pub const LEAP: u32 = 32;
    pub const LAND: u32 = 68;
    /// 화가 나면 제자리에서 다시 웅크렸다 뛰는 틱과 내려앉는 틱.
    pub const AGAIN: u32 = 84;
    pub const STOMP: u32 = 118;
    /// 입을 벌리고 처음 뱉기까지의 틱.
    pub const GULP: u32 = 36;
}

/// 앉아 있을 때 몸 가운데의 높이.
const SIT: f32 = 1.4;
/// 단계마다 하는 동작들. 새로 보이는 것을 맨 앞에 둬서 꼭 만나게 한다.
pub(crate) const PHASES: [&[Beat]; 10] = [
    &[&[(act::CHARGE, 1)], &[(act::HOP, 1)], &[(act::CHARGE, 2)], &[(act::SPIT, 1)], &[(act::HOP, 1)], &[(act::DIZZY, 1)]],
    &[&[(act::TONGUE, 1)], &[(act::CHARGE, 2)], &[(act::HOP, 1)], &[(act::TONGUE, 2)], &[(act::SPIT, 1)], &[(act::DIZZY, 1)]],
    &[&[(act::BOMBS, 1)], &[(act::CHARGE, 2)], &[(act::HOP, 2)], &[(act::TONGUE, 1)], &[(act::BOMBS, 1)], &[(act::DIZZY, 1)]],
    // 갑옷을 입는다.
    &[&[(act::CLAD, 1)], &[(act::SPIT, 2)], &[(act::CHARGE, 2)], &[(act::TONGUE, 2)], &[(act::HOP, 2)], &[(act::DIZZY, 1)]],
    &[&[(act::PENDULUM, 1)], &[(act::CHARGE, 2)], &[(act::SPIT, 1), (act::PENDULUM, 1)], &[(act::CLAD, 1)], &[(act::HOP, 2)], &[(act::BOMBS, 1)]],
    &[&[(act::CHARGE, 2), (act::BOMBS, 1)], &[(act::BOMBS, 1), (act::PENDULUM, 1)], &[(act::HOP, 2)], &[(act::CLAD, 1)], &[(act::DIZZY, 1)]],
    // 무대의 시계가 돌기 시작한다.
    &[&[(act::GEARS, 1)], &[(act::CHARGE, 2)], &[(act::TONGUE, 1), (act::GEARS, 1)], &[(act::HOP, 2)], &[(act::CLAD, 1)], &[(act::BOMBS, 2)], &[(act::DIZZY, 1)]],
    &[&[(act::CHIME, 1)], &[(act::CHARGE, 3)], &[(act::SPIT, 2), (act::CHIME, 1)], &[(act::HOP, 2)], &[(act::GEARS, 1)], &[(act::TONGUE, 2)]],
    &[&[(act::CHARGE, 2), (act::PENDULUM, 1)], &[(act::CLAD, 1), (act::CHIME, 1)], &[(act::HOP, 2)], &[(act::BOMBS, 2)], &[(act::TONGUE, 2)]],
    &[&[(act::SPIT, 2), (act::CHIME, 1), (act::GEARS, 1)], &[(act::CHARGE, 3)], &[(act::TONGUE, 2), (act::BOMBS, 1)], &[(act::HOP, 3)]],
];

/// 동작마다 사람이 읽고 해내야 하는 양.
#[cfg(test)]
pub(crate) fn weight(act: u32) -> f32 {
    match act {
        act::HOP | act::TONGUE => 1.5,
        act::BOMBS | act::GEARS | act::CHARGE | act::PENDULUM => 2.0,
        act::CLAD | act::CHIME => 2.5,
        _ => 1.0,
    }
}

/// 줄을 맞추는 틱, 멈춰 서서 알리는 틱, 달리는 빠르기, 달린 뒤 숨을 고르는 틱. 세기만큼 거듭 들이받는다.
const LINE_UP: u32 = 40;
const LOCK: [u32; 3] = [50, 44, 40];
const RUSH: [f32; 3] = [22.4, 25.6, 28.8];
const SKID: u32 = 22;
/// 한 번에 달리는 거리. 길에 기둥이나 솟은 고리의 턱이 있으면 부딪친다.
const RUN: f32 = 16.0;
/// 부딪쳐 비틀거리는 틱.
const CRASH: u32 = 160;
/// 고리의 빠르기. 뒤의 것이 늘 더 느려서 다시 뛸 틈이 있다.
const RINGS: [&[f32]; 3] = [&[9.0], &[10.5, 8.0], &[11.0, 9.0, 7.5]];
/// 뛰어서 닿는 거리, 사람 앞에 남겨 두는 거리.
const LEAP: f32 = 17.0;
const SHORT: f32 = 3.0;
/// 사람이 이보다 멀면 숨을 고르는 동안 작은 뜀으로 다가간다. 한 번 뛰는 틱과 높이, 한 틱에 가는 거리.
const NEAR: f32 = 9.5;
const WADDLE: (u32, f32, f32) = (24, 1.0, 0.17);
const BOUNCE: u32 = act::STOMP - act::LAND;
const FANS: [&[f32]; 3] = [&[0.0], &[-0.45, 0.0, 0.45], &[-0.8, -0.4, 0.0, 0.4, 0.8]];
/// 바늘을 뻗기까지의 틱, 훑기 전에 알리는 틱, 훑는 각도의 반, 초당 도는 각도, 길이.
const LICK: u32 = 24;
const LASH_WAIT: u32 = 36;
pub const LASH_ARC: f32 = 1.1;
const LASH_TURN: [f32; 3] = [2.0, 2.4, 2.8];
pub const LASH: f32 = 12.5;
/// 물결의 수, 사이의 틱, 빠르기. 첫 물결은 `TICK`에 서쪽에서 온다. 사이가 한 번 뛰었다 내려서는 54틱보다 짧으면 가운데에서는 피할 수 없다.
const SWINGS: [(u32, u32, f32); 3] = [(3, 70, 14.0), (4, 60, 15.0), (6, 58, 16.0)];
const TICK: u32 = 45;
/// 긴 바늘과 짧은 바늘이 초당 도는 각도, 도는 틱. 바늘의 길이와 알리는 틱.
pub(crate) const HANDS: [(f32, f32, u32); 3] = [(1.2, 0.8, 360), (1.3, -0.8, 400), (1.5, -1.0, 420)];
const HAND: (f32, f32) = (10.0, 5.0);
/// 넓은 시계판에서는 바늘 끝이 멀어 빠르므로 천천히 돈다. 길이는 판의 반지름에 대한 비율이다.
const FACE_HANDS: [(f32, f32); 3] = [(0.9, 0.6), (1.0, -0.65), (1.1, -0.8)];
const FACE_HAND: (f32, f32) = (0.94, 0.55);
pub(crate) const HAND_WAIT: u32 = 48;
/// 떨어진 폭탄이 터지기까지의 틱과, 튕겨 보냈을 때의 피해.
pub const FUSE: u32 = 240;
pub(crate) const BOMB: f32 = 0.7;
pub(crate) const BOMB_HP: f32 = 40.0;
/// 폭탄이 되는 낙하물의 크기.
pub(crate) const BOMB_SEED: f32 = 1.0;
const BLAST: f32 = 80.0;
/// 폭탄이 네 쪽으로 보내는 짧은 물결의 빠르기, 틱, 반쪽. 대각선은 비어 있다.
pub const BURST: (f32, u32, f32) = (7.0, 40, 0.8);
/// 발판이 눌려 있는 틱. 둘이면 뛰어 피하는 동안만 버티고, 혼자면 내려와서 때릴 틈을 준다.
const HOLD: u32 = 45;
const SOLO_HOLD: u32 = 420;
/// 갑옷이 견디는 피해와, 붙들린 동안 틱마다 저절로 닳는 양. 둘이 붙들면 더 빨리 닳는다.
const ARMOR: f32 = 140.0;
const WEAR: f32 = 0.25;
const DUO_WEAR: f32 = 0.35;
const BROKEN: u32 = 240;
/// 톱니가 구르는 길, 제자리에서 도는 틱, 구르는 빠르기.
const LANES: [f32; 3] = [-4.4, 0.0, 4.4];
pub const REV: u32 = 48;
const ROLL: f32 = 7.5;
/// 넓은 무대에서는 사람에게서 이만큼 떨어진 곳에 서서, 이 빠르기로 이만큼 굴러간다.
const FAR: f32 = 13.0;
const FACE_ROLL: f32 = 12.0;
pub const TRACK: f32 = 28.0;
/// 제자리에서 도는 톱니의 `vel`. 구를 쪽만 담는다.
const AIM: f32 = 1e-3;

/// 다음에 태엽이 풀릴 때까지 남은 정도(0~1). 등의 태엽이 이만큼 빠르게 돈다.
pub fn wound(b: &Boss) -> f32 {
    let len = PHASES[b.phase as usize].len() as u32;
    1.0 - (b.beat.saturating_sub(1) % len) as f32 / len as f32
}

/// 세기로 고른다.
fn tier<T: Copy>(table: [T; 3], level: u32) -> T {
    table[(level.clamp(1, 3) - 1) as usize]
}

/// 한 번 들이받는 데 걸리는 틱.
fn stride(level: u32) -> u32 {
    LINE_UP + tier(LOCK, level) + (RUN / tier(RUSH, level) / DT) as u32 + SKID
}

/// 들이받는 동작의 때. (멈춰 서서 알리는 정도 0~1, 남은 거리). 0이면 아직 줄을 맞추는 중이다.
pub fn charge(b: &Boss) -> (f32, f32) {
    let (t, lock) = (b.ticks % stride(b.level), tier(LOCK, b.level));
    let ready = (t.saturating_sub(LINE_UP) as f32 / lock as f32).min(1.0);
    (ready, (RUN - t.saturating_sub(LINE_UP + lock) as f32 * tier(RUSH, b.level) * DT).max(0.0))
}

/// 지금 훑으려는 바늘. (도는 쪽, 알리는 정도. 1이 넘으면 훑는 중이다)
pub fn licking(b: &Boss) -> Option<(f32, f32)> {
    let since = b.ticks.checked_sub(LICK).filter(|_| b.act == act::TONGUE)?;
    let (one, n) = (LASH_WAIT + lash(b.level), since / (LASH_WAIT + lash(b.level)));
    (n < b.level).then(|| (if n.is_multiple_of(2) { 1.0 } else { -1.0 }, (since % one) as f32 / LASH_WAIT as f32))
}

/// 바늘이 훑는 틱.
fn lash(level: u32) -> u32 {
    (LASH_ARC * 2.0 / tier(LASH_TURN, level) / DT) as u32
}

/// 지금 알리는 물결. (서쪽이면 -1, 동쪽이면 1, 알리는 정도 0~1)
pub fn swing(level: u32, ticks: u32) -> Option<(f32, f32)> {
    let (count, gap, _) = tier(SWINGS, level);
    let n = ticks.saturating_sub(TICK).div_ceil(gap);
    let left = TICK + n * gap - ticks;
    (n < count && left <= TICK).then(|| (if n.is_multiple_of(2) { -1.0 } else { 1.0 }, 1.0 - left as f32 / TICK as f32))
}

/// `p`에서 `way`로 한 걸음 가면 부딪치는지. 기둥과 솟은 고리의 턱이 막는다.
fn blocked(stage: &Stage, p: Vec3, way: Vec3) -> bool {
    let next = p + way * 0.5;
    stage.post(next, 1.5).is_some() || stage.land(next.with_y(p.y + 1.0) + way, 0.0).y > p.y - SIT + 1.0
}

/// 들이받아 멈추는 자리와, 거기서 부딪치는지. 그림도 이것을 본다.
pub fn lane(b: &Boss, stage: &Stage, from: Vec3) -> (Vec3, bool) {
    let (mut p, left) = (from, charge(b).1);
    let steps = (left / 0.5) as u32;
    for _ in 0..steps {
        if blocked(stage, p, b.facing) {
            return (p, true);
        }
        if !stage.inside(p + b.facing * 0.5, 1.5) {
            return (p, false);
        }
        p += b.facing * 0.5;
    }
    (p, false)
}

/// 제자리에서 도는 톱니. 아직 닿아도 다치지 않는다.
pub fn waits(gear: &Prop) -> bool {
    gear.vel.length() < 1.0
}

/// 비틀거리는 동안 바닥으로 내려앉는다. 하던 공격은 예고부터 다시 하게 그만두고, 훑던 바늘과 도는 바늘도 멎는다.
pub(crate) fn slump(b: &mut Boss, a: &mut Arena) {
    // 이미 떨어지던 폭탄은 그대로 내려앉고, 알린 대로 터진다.
    machines(a);
    a.hazards.retain(|h| h.kind != HazardKind::Beam);
    settle(b, a);
    if !matches!(b.act, act::SIT | act::DIZZY) {
        b.act(act::SIT);
    }
}

/// 발밑의 땅으로 내려앉는다. 땅이 꺼진 자리면 남은 땅으로 옮긴다.
fn settle(b: &mut Boss, a: &Arena) {
    let ground = a.stage.land(b.pos, 1.0);
    b.pos = b.pos.move_towards(ground.with_y(b.pos.y), 0.3);
    b.pos.y = (b.pos.y - 0.25).max(ground.y + SIT);
}

pub(crate) fn attack(b: &mut Boss, a: &mut Arena) {
    machines(a);
    armor(b, a);
    if b.dazed > 0 {
        return;
    }
    if b.act != act::HOP {
        settle(b, a);
    }
    for l in b.layers() {
        if perform(b, a, l) {
            b.over.retain(|o| o.act != l.act);
        }
    }
    // 사슬에 묶이면 묶은 사람을 노린다.
    let prey = a.nearest(b.chain.unwrap_or(b.pos));
    match b.act {
        // 묶인 채로는 뛰거나 달리지 못한다.
        act::CHARGE if b.chain.is_some() => b.act(act::SIT),
        act::HOP if b.ticks < act::LEAP && b.chain.is_some() => b.act(act::SIT),
        act::HOP if b.ticks < act::LEAP => {
            b.face(prey);
            settle(b, a);
            // 떠나기 전까지는 사람을 따라 겨눈다. 몸으로 깔아뭉개지 않게 바로 앞에 내린다.
            let far = (prey - b.pos).with_y(0.0).length();
            b.mark = a.stage.land(b.pos.with_y(prey.y) + b.facing * (far - SHORT).clamp(0.0, LEAP), 2.0);
        }
        act::HOP => {
            // 뛰는 동안에는 내릴 자리를 바꾸지 않는다.
            let rings = tier(RINGS, b.level);
            let since = b.ticks.saturating_sub(act::LAND);
            let (turn, beat) = (since / BOUNCE, since % BOUNCE);
            let t = |ticks: u32| (ticks.clamp(act::LEAP, act::LAND) - act::LEAP) as f32 / (act::LAND - act::LEAP) as f32;
            let arc = |ticks: u32| 18.0 * t(ticks) * (1.0 - t(ticks));
            if b.ticks <= act::LAND {
                let left = (act::LAND + 1 - b.ticks) as f32;
                let foot = b.pos - Vec3::Y * (arc(b.ticks - 1) + SIT);
                b.pos = foot + (b.mark - foot) / left + Vec3::Y * (arc(b.ticks) + SIT);
            } else {
                let again = if turn + 1 < rings.len() as u32 { beat.saturating_sub(act::AGAIN - act::LAND) as f32 / (act::STOMP - act::AGAIN) as f32 } else { 0.0 };
                b.pos.y = a.stage.land(b.pos, 0.0).y + SIT + 8.0 * again * (1.0 - again);
            }
            if b.ticks >= act::LAND && beat == 0 {
                a.ring(a.stage.land(b.pos, 0.0), rings[turn as usize]);
            }
            if since >= (rings.len() as u32 - 1) * BOUNCE + 20 {
                b.act(act::SIT);
            }
        }
        act::CHARGE => {
            let (ready, left) = charge(b);
            if b.ticks >= stride(b.level) * b.level {
                b.act(act::SIT);
            } else if ready == 0.0 {
                b.face(prey);
            } else if ready == 1.0 && left > 0.0 {
                let step = b.facing * tier(RUSH, b.level) * DT;
                if blocked(a.stage, b.pos, b.facing) {
                    b.daze(CRASH);
                } else if a.stage.inside(b.pos + step, 1.5) {
                    b.pos += step;
                }
            }
        }
        act::SPIT => {
            if b.ticks < act::GULP {
                b.face(prey);
            }
            let since = b.ticks.saturating_sub(act::GULP);
            // 한 줄로 곧게 이어지는 불덩이를 쏘고, 세면 양옆으로도 쏜다.
            if b.ticks >= act::GULP && since <= 24 && since.is_multiple_of(8) {
                for &turn in tier(FANS, b.level) {
                    let dir = Quat::from_rotation_y(turn) * b.facing;
                    let from = b.pos - Vec3::Y * 0.6 + dir * 1.4;
                    // 솟은 고리의 위아래로도 사람의 몸을 지난다.
                    let rise = ((prey.y + 0.3 - from.y) / (prey - from).with_y(0.0).length().max(3.0)).clamp(-0.4, 0.4);
                    a.orb(from, (dir + Vec3::Y * rise) * 13.0, 0.45);
                }
            }
            if since > 50 && b.over.is_empty() {
                b.act(act::SIT);
            } else if since > 50 + b.pause() {
                // 겹친 것이 끝날 때까지 쉬엄쉬엄 거듭 쏜다.
                b.act(act::SPIT);
            }
        }
        act::TONGUE => {
            let one = LASH_WAIT + lash(b.level);
            let since = b.ticks.saturating_sub(LICK);
            // 다 훑고 바늘을 거두는 동안에는 돌아보지 않는다.
            if since.is_multiple_of(one) && since / one < b.level {
                b.face(prey);
            }
            if b.ticks >= LICK && since.is_multiple_of(one) && since / one < b.level {
                let way = if (since / one).is_multiple_of(2) { 1.0 } else { -1.0 };
                a.beam(b.pos - Vec3::Y * 0.9, Quat::from_rotation_y(-way * LASH_ARC) * b.facing * LASH, way * tier(LASH_TURN, b.level), LASH_WAIT, one);
            }
            if since > one * b.level + 10 {
                b.act(act::SIT);
            }
        }
        act::DIZZY => {
            if b.ticks > 130 {
                b.act(act::SIT);
            }
        }
        act::SIT => {
            b.face(prey);
            let (every, high, step) = WADDLE;
            let part = (b.ticks % every) as f32 / every as f32;
            let next = b.pos + b.facing * step;
            let near = b.chain.is_some() || (prey - b.pos).with_y(0.0).length() < NEAR || blocked(a.stage, b.pos, b.facing) || !a.stage.inside(next, 1.5);
            if !near && b.pos.y < a.stage.land(b.pos, 0.0).y + SIT + high + 0.3 {
                b.pos = next.with_y(a.stage.land(next, 0.0).y + SIT + high * 4.0 * part * (1.0 - part));
            }
            if b.ticks > b.pause() && b.over.is_empty() {
                b.begin(PHASES[b.phase as usize]);
                while b.chain.is_some() && matches!(b.act, act::HOP | act::CHARGE) {
                    // 묶인 채로 할 수 있는 다음 것을 한다. 어느 단계에나 있다.
                    b.begin(PHASES[b.phase as usize]);
                }
                if b.act == act::CLAD && a.count(PropKind::Plate) > 0 {
                    b.act = act::SPIT;
                }
            }
        }
        _ => {
            if perform(b, a, Layer { act: b.act, level: b.level, ticks: b.ticks }) {
                b.act(act::SIT);
            }
        }
    }
}

/// 무대에서 벌어지는 동작을 한 틱 보낸다. 몸으로 하든 겹치든 같다. 끝났으면 `true`.
pub(crate) fn perform(b: &Boss, a: &mut Arena, l: Layer) -> bool {
    let prey = a.nearest(b.pos);
    match l.act {
        act::BOMBS => {
            // 사람 머리 위로 하나씩, 그 사이에 무대 곳곳으로 떨어진다. 마지막 것은 터지지 않는 쇳조각이다.
            let (n, count) = (l.ticks / 25, 3 + l.level);
            if l.ticks.is_multiple_of(25) && (1..=count).contains(&n) {
                let turn = (n * 5) as f32;
                let aside = Vec3::new(turn.cos(), 0.0, turn.sin()) * 3.5;
                let at = if n.is_multiple_of(2) { prey } else { prey + aside };
                a.rock(a.stage.land(at, 1.5), if n == count { 0.9 } else { BOMB_SEED }, 60);
            }
            l.ticks > count * 25 + 65
        }
        act::GEARS => {
            roll_out(a, prey, l, b.round);
            l.ticks > 55 + gear_count(l.level) * 25
        }
        act::PENDULUM => {
            let (count, gap, speed) = tier(SWINGS, l.level);
            let since = l.ticks.saturating_sub(TICK);
            if l.ticks >= TICK && since.is_multiple_of(gap) && since / gap < count {
                // 판의 서쪽 끝과 동쪽 끝에서 번갈아 온다. 폭은 `machines`가 판에 맞춘다.
                let way = if (since / gap).is_multiple_of(2) { 1.0 } else { -1.0 };
                let rim = a.stage.rim();
                a.wave(a.stage.center.unwrap_or_default() - Vec3::X * way * rim, Vec3::X * way * speed, Vec3::Z);
                if let Some(wave) = a.hazards.last_mut() {
                    wave.life = (rim * 2.0 / speed / DT) as u32;
                }
            }
            since > (count - 1) * gap + 150
        }
        act::CHIME => {
            let (long, short, life) = tier(HANDS, l.level);
            if let Some(center) = a.stage.center {
                if l.ticks == 1 {
                    let (rim, (long, short)) = (a.stage.rim(), tier(FACE_HANDS, l.level));
                    a.beam(center + Vec3::Y * 0.5, Vec3::X * rim * FACE_HAND.0, long, HAND_WAIT, life);
                    a.beam(center + Vec3::Y * 0.5, Vec3::NEG_X * rim * FACE_HAND.1, short, HAND_WAIT, life);
                }
                return l.ticks > life;
            }
            if l.ticks == 1 {
                let at = Vec3::new((a.west + a.east) / 2.0, 0.5, 0.0);
                a.beam(at, Vec3::X * HAND.0, long, HAND_WAIT, life);
                a.beam(at, Vec3::NEG_X * HAND.1, short, HAND_WAIT, life);
            }
            // 긴 바늘이 벽 너머까지 뻗지 않게 깎는다.
            for h in a.hazards.iter_mut().filter(|h| h.kind == HazardKind::Beam && h.turn == long) {
                let way = h.way.normalize_or(Vec3::X);
                h.way = way * HAND.0.min((DEPTH - 0.2) / way.z.abs().max(1e-3));
            }
            l.ticks > life
        }
        act::CLAD => {
            if l.ticks == 30 && a.count(PropKind::Plate) == 0 {
                plates(b, a);
            }
            l.ticks > 70
        }
        _ => true,
    }
}

fn gear_count(level: u32) -> u32 {
    1 + level * 2
}

fn roll_out(a: &mut Arena, prey: Vec3, l: Layer, round: u32) {
    if (20..20 + gear_count(l.level) * 25).contains(&l.ticks) && (l.ticks - 20).is_multiple_of(25) {
        let n = (l.ticks as usize - 20) / 25;
        if a.stage.center.is_some() {
            // 사람을 지나는 길로, 번갈아 다른 쪽에서 온다. 솟은 고리에서는 턱에 막힌다.
            let dir = Quat::from_rotation_y((n as u32 + round) as f32 * 2.4) * Vec3::X;
            let aim = prey + dir.cross(Vec3::Y) * [0.0, LANES[2], LANES[0]][n % 3];
            let from = |dir: Vec3| a.stage.land(aim.with_y(0.0) - dir * FAR, 1.3);
            let dir = if from(dir).distance(prey) < from(-dir).distance(prey) { -dir } else { dir };
            let at = from(dir) + Vec3::Y * 0.8;
            a.prop(PropKind::Gear, at, 0.8, 50.0, 900);
            if let Some(gear) = a.props.last_mut() {
                gear.vel = (aim - at).with_y(0.0).normalize_or(dir) * AIM;
            }
            return;
        }
        let mine = LANES.iter().position(|z| (z - prey.z).abs() < 2.2).unwrap_or(0);
        let x = if (n + round as usize / 2).is_multiple_of(2) { a.west + 1.3 } else { a.east - 1.3 };
        a.prop(PropKind::Gear, Vec3::new(x, 0.8, LANES[(mine + n) % 3]), 0.8, 50.0, 900);
    }
}

/// 갑옷을 입고 사슬 발판 둘을 세운다.
pub(crate) fn plates(b: &Boss, a: &mut Arena) {
    if a.stage.center.is_some() {
        // 보스의 양옆으로, 되도록 서로 다른 고리에 놓인다.
        let across = b.facing.cross(Vec3::Y) * 9.0;
        for at in [b.pos + across, b.pos - across].map(|at| a.stage.land(at, 1.5)) {
            a.prop(PropKind::Plate, at + Vec3::Y * 0.1, 1.1, b.hp - ARMOR, u32::MAX);
        }
        return;
    }
    let middle = Vec3::new((a.west + a.east) / 2.0, 0.1, 0.0);
    for side in [-1.0, 1.0] {
        a.prop(PropKind::Plate, middle + Vec3::new(side * 6.5, 0.0, side * LANES[2]), 1.1, b.hp - ARMOR, u32::MAX);
    }
}

/// 폭탄이 내려앉고 터지는 것, 톱니가 구르기 시작하는 것.
pub(crate) fn machines(a: &mut Arena) {
    // 밀려난 폭탄이 갑자기 터지지 않게 수를 넉넉히 둔다. 한 번에 놓이는 것은 다섯 개까지다.
    a.land(PropKind::Bomb, 9, FUSE);
    let burst: Vec<Vec3> = a.props.iter().filter(|p| p.kind == PropKind::Bomb && p.flung.is_none() && p.ticks + 1 == p.life).map(|p| p.pos).collect();
    for at in burst {
        for way in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
            a.wave(at, way * BURST.0, way.cross(Vec3::Y) * BURST.2);
            if let Some(wave) = a.hazards.last_mut() {
                (wave.life, wave.pos.y) = (BURST.1, at.y - BOMB);
            }
        }
    }
    let stage = a.stage;
    if let Some(center) = stage.center {
        for h in a.hazards.iter_mut().filter(|h| h.kind == HazardKind::Wave && h.vel.z == 0.0 && h.way.x == 0.0 && h.life > BURST.1) {
            // 둥근 판의 폭만큼 자란다.
            h.way = Vec3::Z * (stage.rim().powi(2) - (h.pos.x - center.x).powi(2)).max(1.0).sqrt();
        }
        for p in a.props.iter_mut().filter(|p| p.kind == PropKind::Gear && p.flung.is_none()) {
            if p.ticks == REV {
                // 겨누지 않고 놓은 것은 옛 무대에서처럼 맞은편으로 구른다.
                let aimed = p.vel != Vec3::ZERO;
                let (dir, speed, far) = if aimed { (p.vel.normalize(), FACE_ROLL, TRACK) } else { (Vec3::X * (center.x - p.pos.x).signum(), ROLL, (center.x - p.pos.x).abs() * 2.0) };
                (p.vel, p.life) = (dir * speed, REV + (far / speed / DT) as u32);
            }
            let ground = stage.land(p.pos, 0.0).y + p.size;
            if !waits(p) && (!stage.holds(p.pos, 0.0) || ground > p.pos.y + 0.5) {
                p.life = 0;
            }
            p.pos.y = (p.pos.y - 0.2).max(ground);
        }
        return;
    }
    let middle = (a.west + a.east) / 2.0;
    for p in a.props.iter_mut().filter(|p| p.kind == PropKind::Gear && p.ticks >= REV && p.vel == Vec3::ZERO) {
        p.vel.x = (middle - p.pos.x).signum() * ROLL;
        p.life = p.ticks + ((middle - p.pos.x).abs() * 2.0 / ROLL / DT) as u32;
    }
}

/// 발판이 사슬로 보스를 붙들고 갑옷을 벌린다.
pub(crate) fn armor(b: &mut Boss, a: &mut Arena) {
    let mut plates: Vec<&mut Prop> = a.props.iter_mut().filter(|p| p.kind == PropKind::Plate).collect();
    b.chain = plates.iter().find(|p| p.down > 0).map(|p| p.pos);
    if plates.is_empty() {
        b.guard = false;
        return;
    }
    // 태엽이 풀려도 갑옷이 벌어진다.
    let open = b.chain.is_some() || b.act == act::DIZZY;
    b.guard = !open;
    // 발판의 hp는 갑옷이 부서질 때의 보스 체력이다.
    if open {
        plates.iter_mut().for_each(|p| p.hp += if a.solo { WEAR } else { DUO_WEAR });
    }
    if plates.iter().any(|p| b.hp <= p.hp) {
        plates.iter_mut().for_each(|p| p.life = 0);
        b.chain = None;
        b.daze(BROKEN);
    }
}

/// 물건을 건드렸을 때. 건드린 사람이 다치면 `true`.
pub(crate) fn touch(_b: &mut Boss, a: &mut Arena, n: usize, how: Touch, _who: usize) -> bool {
    let solo = a.solo;
    let p = &mut a.props[n];
    if let Touch::Bubble(damage, _) = how {
        p.hp -= damage;
    }
    let beaten = matches!(how, Touch::Pound | Touch::Hook | Touch::Dash) || matches!(how, Touch::Bubble(..)) && p.hp <= 0.0;
    match p.kind {
        // 내려찍기는 둘레를 모두 치므로 밟은 것으로 보지 않는다.
        PropKind::Plate if how != Touch::Pound => p.down = if solo { SOLO_HOLD } else { HOLD },
        PropKind::Bomb if beaten => (p.flung, p.life) = (Some(BLAST), p.ticks + 300),
        PropKind::Gear if beaten => p.life = 0,
        // 제자리에서 도는 동안은 닿아도 다치지 않는다.
        PropKind::Gear => return !matches!(how, Touch::Bubble(..)) && !waits(p),
        _ => {}
    }
    false
}

/// `to`를 `way`로 간 만큼과 옆으로 벗어난 만큼으로 나눈다.
fn split(to: Vec3, way: Vec3) -> (f32, Vec3) {
    let along = to.dot(way);
    (along, (to - way * along).with_y(0.0))
}

/// 자동 입력이 싸우며 풀 장치. 갈 자리와, 그쪽으로 쏘기만 하면 되는지.
pub(crate) fn aid(w: &World, i: usize, boss: &Boss) -> Option<(Vec3, bool)> {
    let (p, props) = (w.players[i].as_ref()?, &w.level.floor.as_ref()?.props);
    let flat = |v: Vec3| v.with_y(0.0);
    // 째깍이 들이받을 줄에서 옆으로 비킨다.
    if boss.kind == Place::Clock && boss.act == act::CHARGE && boss.dazed == 0 && charge(boss).0 > 0.0 && charge(boss).1 > 0.0 {
        let (along, across) = split(p.pos - boss.pos, boss.facing);
        if across.length() < 2.8 && (-1.5..RUN + 2.5).contains(&along) {
            return Some((p.pos + across.normalize_or(boss.facing.cross(Vec3::Y)) * 4.0, false));
        }
    }
    // 줄을 맞추는 동안에는 가까운 기둥 뒤에 서서 꾀어낸다.
    if boss.kind == Place::Clock && boss.act == act::CHARGE && boss.dazed == 0 && charge(boss).0 == 0.0 {
        let posts = w.level.floor.iter().flat_map(|f| &f.stage.posts).map(|t| t.0);
        let spot = posts.filter(|t| flat(*t - p.pos).length() < 9.0).map(|t| t + flat(t - boss.pos).normalize_or(Vec3::X) * 3.0).next();
        if let Some(at) = spot {
            return Some((at, false));
        }
    }
    // 톱니가 굴러오면 길 사이로 비킨다.
    let coming = |g: &&Prop| {
        let (along, across) = split(p.pos - g.pos, g.vel.normalize_or_zero());
        !waits(g) && across.length() < 1.8 && (-1.5..10.0).contains(&along)
    };
    if let Some(g) = props.iter().filter(|g| g.kind == PropKind::Gear).find(coming) {
        let way = g.vel.normalize();
        return Some((p.pos + split(p.pos - g.pos, way).1.normalize_or(way.cross(Vec3::Y)) * 3.0, false));
    }
    let near = |kind| props.iter().filter(move |q| q.kind == kind && q.flung.is_none()).min_by(|a, b| a.pos.distance(p.pos).total_cmp(&b.pos.distance(p.pos)));
    if let Some(plate) = near(PropKind::Plate).filter(|_| w.solo() || i == 0) {
        let on = flat(plate.pos - p.pos).length() < 1.0;
        if !on && (!w.solo() || boss.chain.is_none()) {
            // 째깍이 길을 막으면 돌아간다.
            let (to, by) = (flat(plate.pos - p.pos).normalize_or_zero(), flat(boss.pos - p.pos));
            let blocked = by.length() < 4.0 && by.normalize_or_zero().dot(to) > 0.3;
            return Some((if blocked { p.pos + (to - by.normalize_or_zero() * 1.2).normalize_or(Vec3::Z) * 3.0 } else { plate.pos }, false));
        }
    }
    // 보스와 겹쳐 보이거나 아예 다른 쪽에 있어야 방울이 폭탄으로 간다.
    let ahead = flat(boss.pos - p.pos).normalize_or_zero();
    let clear = |q: &&Prop| {
        let to = flat(q.pos - p.pos);
        to.length() < 9.0 && !(0.55..0.98).contains(&to.normalize_or_zero().dot(ahead))
    };
    // 멈춰 서면 몸이 돌지 않으므로, 딴 데를 보고 있으면 보스 쪽으로 걷는다.
    let astray = (p.facing.dot(ahead) < 0.6).then_some((boss.pos, false));
    near(PropKind::Bomb).filter(clear).map(|q| (q.pos, true)).or(astray)
}

/// 지금 해야 할 일. 화면 아래에 뜬다.
pub(crate) fn hint(b: &Boss, props: &[Prop]) -> Option<&'static str> {
    // 도둑도 이 함수를 쓰는데 동작의 번호가 다르다.
    let doing = |act| b.kind == Place::Clock && (b.act == act || b.over.iter().any(|l| l.act == act));
    let any = |kind| props.iter().any(|p| p.kind == kind && p.flung.is_none());
    match () {
        _ if b.kind == Place::Clock && b.phase == face::LOST && b.beat == 0 => Some("바깥 시각이 떨어진다! 안쪽으로!"),
        _ if b.act == act::DIZZY => Some("태엽이 풀렸다! 몰아쳐라"),
        _ if b.chain.is_some() => Some("묶였다! 지금 때려라"),
        _ if doing(act::CHARGE) => Some("종 기둥 뒤로 꾀어내라"),
        _ if doing(act::TONGUE) => Some("훑는 바늘을 뛰어넘어라"),
        _ if b.guard && doing(act::CHIME) => Some("발판을 밟아 사슬로 묶어라"),
        _ if doing(act::CHIME) => Some("도는 시곗바늘을 뛰어넘어라"),
        _ if doing(act::PENDULUM) => Some("똑딱! 양쪽 물결을 뛰어넘어라"),
        _ if any(PropKind::Gear) => Some("톱니를 뛰어넘거나 부숴라"),
        _ if any(PropKind::Plate) => Some("발판을 밟아 사슬로 묶어라"),
        _ if any(PropKind::Bomb) => Some("내려찍기나 갈고리로 폭탄을 날려라"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    /// 확인용 명령이 적어 둔 방: 시계판에서 시작한 두 사람이 스스로 끝까지 푼다.
    #[test]
    fn demo_can_start_at_the_dial() {
        let mut w = World::new(crate::level::Level::of(crate::castle::Place::Clock));
        assert!(w.start_in(super::halls::DIAL) && !w.start_in(99));
        (0..2).for_each(|i| w.join(i));
        assert_eq!(w.room(), Some(super::halls::DIAL));
        while w.room() == Some(super::halls::DIAL) {
            assert!(w.tick < 120 * 60);
            w.step([w.bot(0), w.bot(1)]);
        }
        assert_eq!(w.room(), Some(super::halls::DIAL + 1));
    }

    use glam::Vec2;

    use super::*;
    use crate::Input;
    use crate::boss::tests::arena;
    use crate::castle::walk;
    use crate::RADIUS;
    use crate::garden::hill::spot;
    use crate::rpg::Skill;

    const IDLE: [Input; 2] = [Input::IDLE; 2];

    /// 멈춰 있는 가운데 판의 한복판.
    const HUB: Vec3 = Vec3::new(1436.0, 0.0, 0.0);

    fn boss(w: &mut World) -> &mut Boss {
        w.level.floor_mut().boss.as_mut().unwrap()
    }

    fn put(w: &mut World, i: usize, at: Vec3, facing: Vec3) {
        let p = w.players[i].as_mut().unwrap();
        (p.pos, p.vel, p.facing) = (at, Vec3::ZERO, facing);
    }

    fn all(w: &World, kind: PropKind) -> Vec<Prop> {
        w.level.floor.as_ref().unwrap().props.iter().filter(|p| p.kind == kind).cloned().collect()
    }

    /// `phase`단계의 보스가 `act`를 막 시작한 세상. 사람은 서쪽 구석에 있다.
    fn stage(phase: u32, act: u32, who: &[usize]) -> World {
        let mut w = arena(Place::Clock, 0, who);
        who.iter().for_each(|&i| put(&mut w, i, Vec3::new(1425.5, 0.5, 5.5), Vec3::X));
        w.step(IDLE);
        let b = boss(&mut w);
        (b.phase, b.shield, b.pos) = (phase, 0, HUB + Vec3::new(5.0, SIT, 0.0));
        b.hp = (1.0 - phase as f32 * 0.1) * b.max - 1.0;
        b.act(act);
        (b.level, b.beat) = (1, 1);
        w
    }

    #[test]
    fn it_grows_harder_along_the_curve() {
        crate::boss::tests::follows_the_curve(&PHASES, weight, 10);
    }

    /// 단계마다 맨 앞의 새 동작은 꼭 만나고, 둘째도 거의 만난다. 폭탄을 잘 되받으면 그 전에 끝나기도 한다. 자동 입력도 갑옷을 부수고 벽으로 꾀어낸다.
    #[test]
    fn every_phase_shows_its_first_two_beats() {
        let (mut lured, mut short) = (0, 0);
        for who in [&[0][..], &[1], &[0, 1]] {
            let mut w = arena(Place::Clock, 0, who);
            let (mut seen, mut ticks, mut hits, mut broken, mut crashed) = (vec![vec![]; 10], [0; 10], [0; 10], 0, 0);
            let mut held = [false; 10];
            while boss(&mut w).hp > 0.0 {
                let b = boss(&mut w).clone();
                let phase = b.phase as usize;
                ticks[phase] += 1;
                seen[phase].push(b.act);
                seen[phase].extend(b.over.iter().map(|l| l.act));
                held[phase] |= b.chain.is_some();
                let hp = w.heroes.each_ref().map(|h| h.hp);
                w.step([w.bot(0), w.bot(1)]);
                hits[phase] += (0..2).filter(|&i| w.heroes[i].hp < hp[i] - 5.0).count();
                broken += u32::from(boss(&mut w).dazed == BROKEN);
                crashed += u32::from(b.act == act::CHARGE && boss(&mut w).dazed == CRASH);
                let floor = w.level.floor.as_ref().unwrap();
                assert!(hint(floor.boss.as_ref().unwrap(), &floor.props).is_none_or(|h| h.chars().count() <= 22));
                assert!(w.tick < 60 * 400);
            }
            println!("{who:?} 단계마다 {:?}초, 맞음 {hits:?}, 부순 갑옷 {broken}, 벽에 박은 {crashed}", ticks.map(|t| t / 60));
            for (n, beats) in PHASES.iter().enumerate() {
                // 사슬에 묶인 동안은 뛰고 달리는 것을 건너뛰고, 서 있는 발판을 또 세우지 않는다.
                let skipped = |act: &u32| held[n] && matches!(*act, act::HOP | act::CHARGE | act::CLAD);
                let missed = |beat: Beat| beat.iter().any(|(act, _)| !seen[n].contains(act) && !skipped(act));
                assert!(!missed(beats[0]), "{who:?} {n}");
                short += u32::from(missed(beats[1]));
            }
            assert!(broken > 0, "{who:?}");
            lured += crashed;
        }
        assert!(lured > 0 && short <= 3, "{lured} {short}");
    }

    /// 폭탄은 네 쪽으로 짧은 물결을 보내고, 대각선에 서 있으면 다치지 않는다.
    #[test]
    fn bombs_burst_into_a_cross_with_safe_corners() {
        let mut w = stage(2, act::BOMBS, &[0]);
        let mut most = 0;
        for _ in 0..200 {
            most = most.max(all(&w, PropKind::Bomb).len());
            w.step(IDLE);
        }
        assert_eq!(most, 3);
        for (aside, hurt) in [(Vec3::new(3.0, 0.0, 0.0), true), (Vec3::new(2.2, 0.0, 2.2), false), (Vec3::new(6.0, 0.0, 0.0), false)] {
            let mut w = stage(2, act::DIZZY, &[0]);
            let at = Vec3::new(1433.0, BOMB, 0.0);
            let floor = w.level.floor_mut();
            let mut a = Arena { prey: vec![], hazards: &mut floor.hazards, props: &mut floor.props, solo: true, push: Vec3::ZERO, west: HUB.x - face::RIM, east: HUB.x + face::RIM, stage: &floor.stage };
            a.prop(PropKind::Bomb, at, BOMB, BOMB_HP, 30);
            put(&mut w, 0, at + aside, Vec3::X);
            let (hp, mut waves) = (w.heroes[0].hp, 0);
            for _ in 0..90 {
                w.step(IDLE);
                waves += w.level.floor_mut().hazards.iter().filter(|h| h.kind == HazardKind::Wave && h.ticks == 1).count();
            }
            assert_eq!((waves, w.heroes[0].hp < hp - 5.0), (4, hurt), "{aside}");
        }
    }

    /// 종 기둥 뒤에 서면 째깍이 들이받아 비틀거리고, 빈 바닥에서는 그냥 지나간다. 알린 뒤에 옆으로 걸으면 어느 쪽이든 피한다.
    #[test]
    fn a_lured_charge_ends_in_a_pillar() {
        for (behind, level) in [true, false].into_iter().flat_map(|b| (1..=3).map(move |l| (b, l))) {
            let mut w = stage(0, act::CHARGE, &[0]);
            let post = w.level.floor_mut().stage.posts[0].0;
            // 고리가 도는 만큼 기둥도 옮겨 가므로, 줄을 맞춘 순간의 자리에서 시작한다.
            let way = (post - HUB).normalize().cross(Vec3::Y);
            let (from, at) = if behind { (post - way * 7.0, post + way * 3.0) } else { (HUB - Vec3::X * 6.0, HUB + Vec3::X * 2.0) };
            let b = boss(&mut w);
            (b.pos, b.level) = (from + Vec3::Y * SIT, level);
            let (hp, mut dazed, mut sunk) = (w.heroes[0].hp, false, false);
            for _ in 0..stride(level) - 1 {
                let ready = charge(boss(&mut w)).0;
                if ready == 0.0 {
                    // 기둥은 고리와 함께 돈다. 사람도 같은 고리에 서서 따라간다.
                    let post = w.level.floor_mut().stage.posts[0].0;
                    let at = if behind { post + (post - boss(&mut w).pos).with_y(0.0).normalize() * 3.0 } else { at };
                    put(&mut w, 0, at + Vec3::Y * 0.5, Vec3::X);
                }
                let aside = w.players[0].as_ref().unwrap().pos + boss(&mut w).facing.cross(Vec3::Y) * 5.0;
                let stick = if ready > 0.0 { walk(&w, 0, aside) } else { Vec2::ZERO };
                w.step([Input { stick, ..Default::default() }, Input::default()]);
                dazed |= boss(&mut w).dazed > 0;
                sunk |= w.level.floor_mut().stage.posts[0].0.y > 1e4 || w.level.floor_mut().stage.posts[0].0.x > 1e4;
            }
            assert_eq!((dazed, sunk, w.heroes[0].hp > hp - 5.0), (behind, behind, true), "{level}");
        }
    }

    /// 넷째 단계에 안쪽 고리가 솟으면 턱에도 부딪치고, 선 사람과 째깍을 함께 들어 올렸다가 내린다.
    #[test]
    fn the_inner_ring_rises_with_everyone_on_it() {
        let mut w = stage(0, act::DIZZY, &[0]);
        put(&mut w, 0, HUB + Vec3::new(0.0, 0.5, 13.0), Vec3::X);
        boss(&mut w).pos = HUB + Vec3::new(0.0, SIT, -13.0);
        let mut heights = vec![];
        for phase in [2, 3, 6] {
            let b = boss(&mut w);
            (b.phase, b.hp) = (phase, (1.0 - phase as f32 * 0.1) * b.max - 1.0);
            for _ in 0..400 {
                let b = boss(&mut w);
                (b.act, b.ticks, b.dazed) = (act::DIZZY, 1, 0);
                w.step(IDLE);
            }
            let ring = w.level.floor_mut().stage.land(HUB + Vec3::new(0.0, 3.0, 13.0), 0.0).y;
            heights.push((ring, w.players[0].as_ref().unwrap().pos.y - RADIUS, boss(&mut w).pos.y - SIT));
        }
        assert!(heights.iter().zip([0.0, face::STEP, 0.0]).all(|(h, y)| (h.0 - y).abs() < 0.05 && (h.1 - y).abs() < 0.2 && (h.2 - y).abs() < 0.2), "{heights:?}");
        assert_eq!(w.falls, 0);
    }

    /// 일곱째 단계에 바깥 토막 넷이 떨어진다. 그 위에 있던 사람은 잃는 것 없이 돌아오고, 네 토막과 바늘 다리는 남는다.
    #[test]
    fn fallen_hours_send_heroes_back_to_the_dial() {
        let mut w = stage(5, act::DIZZY, &[0]);
        let b = boss(&mut w);
        (b.phase, b.hp) = (6, b.max * 0.4 - 1.0);
        let hp = w.heroes[0].hp;
        for t in 0..900 {
            let b = boss(&mut w);
            (b.act, b.ticks, b.pos) = (act::DIZZY, 1, HUB + Vec3::Y * SIT);
            if t < 30 {
                put(&mut w, 0, HUB + spot(0.98, 25.0) + Vec3::Y * 0.6, Vec3::X);
            }
            w.step(IDLE);
        }
        let floor = w.level.floor.as_ref().unwrap();
        let firm = (0..64).filter(|n| floor.stage.holds(HUB + spot(*n as f32 * std::f32::consts::TAU / 64.0, 26.0), 0.0)).count();
        assert!((28..=40).contains(&firm), "{firm}");
        let p = w.players[0].as_ref().unwrap();
        assert!(p.active() && floor.stage.holds(p.pos, 0.0) && w.heroes[0].hp > hp * 0.7, "{} {}", p.pos - HUB, w.heroes[0].hp);
    }

    /// 멀리 선 사람에게는 째깍이 다가온다. 달아나도 빈 무대에 혼자 남지 않는다.
    #[test]
    fn the_boss_comes_to_a_hero_who_stays_away() {
        let mut w = arena(Place::Clock, 0, &[0]);
        w.drain = false;
        put(&mut w, 0, HUB + Vec3::new(0.0, 0.5, 27.0), Vec3::X);
        let mut near = f32::MAX;
        for _ in 0..60 * 12 {
            w.step(IDLE);
            let p = w.players[0].as_ref().unwrap().pos;
            near = near.min((boss(&mut w).pos - p).with_y(0.0).length());
            w.heroes[0].hp = w.heroes[0].max_hp();
        }
        assert!(near < 10.0, "{near}");
    }

    /// 뛰어 내릴 자리는 반 초 넘게 전에 정해지고 바뀌지 않는다.
    #[test]
    fn a_leap_lands_where_it_was_marked() {
        let mut w = stage(0, act::HOP, &[0]);
        put(&mut w, 0, HUB + Vec3::new(-6.0, 0.5, 3.0), Vec3::X);
        (0..act::LEAP).for_each(|_| w.step(IDLE));
        let mark = boss(&mut w).mark;
        put(&mut w, 0, HUB + Vec3::new(5.0, 0.5, -5.0), Vec3::X);
        while boss(&mut w).ticks < act::LAND {
            w.step(IDLE);
        }
        assert!(act::LAND - act::LEAP >= 30 && (boss(&mut w).pos - mark).with_y(0.0).length() < 1.2);
    }

    /// 훑는 바늘과 물결과 도는 바늘은 어느 세기든, 어디에 서 있든 제자리에서 한 번씩만 뛰어도 피한다.
    #[test]
    fn sweeps_can_be_jumped_on_the_spot() {
        for (act, level) in [act::TONGUE, act::PENDULUM, act::CHIME].into_iter().flat_map(|a| (1..=3).map(move |l| (a, l))) {
            let mut hits = vec![];
            for at in (0..11).map(|n| HUB + spot(n as f32 * 2.4, 2.5 + n as f32 * 2.45) + Vec3::Y * 0.5) {
                if act == act::CHIME && at.with_y(0.0).distance(HUB) < 4.0 {
                    // 바늘의 뿌리 가까이는 느려서 제자리에서 넘지 못한다. 걸어 나온다.
                    continue;
                }
                // 맞춰 뛸 때가 자리마다 조금 다르다. 한 박자로 끝까지 피할 수 있으면 된다.
                let lost: Vec<_> = [0.24, 0.34, 0.44].into_iter().map(|lead| jumped(act, level, at, lead)).collect();
                if lost.iter().all(|l| !l.is_empty()) {
                    hits.push((at - HUB, lost));
                }
            }
            assert!(hits.is_empty(), "{act} {level} {hits:?}");
        }
    }

    /// `at`에서 닿기 `lead`초 앞에 뛸 때 맞은 틱.
    fn jumped(act: u32, level: u32, at: Vec3, lead: f32) -> Vec<i32> {
        let mut w = stage(8, act, &[0]);
        let b = boss(&mut w);
        (b.level, b.pos) = (level, HUB + Vec3::Y * SIT);
        put(&mut w, 0, at, Vec3::X);
        let mut lost = vec![];
        for t in 0..460 {
            let p = w.players[0].as_ref().unwrap();
            let (at, grounded, up) = (p.pos, p.ground.is_some(), p.vel.y > 0.0);
            // 다음 것이 내려올 때 겹치겠으면 일찍 뛰어 한 번 더 뛸 틈을 번다.
            let due: Vec<f32> = w.level.floor_mut().hazards.iter().filter(|h| h.ticks + 40 >= h.wait).filter_map(|h| Some(h.soon(at)? + h.wait.saturating_sub(h.ticks) as f32 * DT)).collect();
            let next = due.iter().any(|t| due.iter().any(|s| (0.62..0.74).contains(s) && (0.5..1.0).contains(&(t - s))));
            let jump = !grounded && up || next || due.iter().any(|s| *s < lead);
            let old = w.heroes[0].hp;
            w.step([Input { jump, ..Default::default() }, Input::default()]);
            if w.heroes[0].hp < old - 5.0 {
                lost.push(t);
            }
            let b = boss(&mut w);
            if b.act == act::SIT {
                (b.act, b.ticks) = (act::DIZZY, 1);
            }
        }
        lost
    }

    /// 물결은 오기 전에 반 초 넘게 알린다.
    #[test]
    fn every_wave_is_told_half_a_second_ahead() {
        for level in 1..=3 {
            let (count, gap, _) = tier(SWINGS, level);
            for n in 0..count {
                let at = TICK + n * gap;
                let side = if n % 2 == 0 { -1.0 } else { 1.0 };
                assert!((at - 30..at).all(|t| swing(level, t).is_some_and(|s| s.0 == side)), "{level} {n}");
            }
        }
    }

    /// 체력이 단계의 문턱 바로 위일 때 입은 갑옷도 부서진다.
    #[test]
    fn armor_breaks_across_a_phase_edge() {
        let mut w = stage(4, act::CLAD, &[0]);
        let b = boss(&mut w);
        b.hp = b.max * 0.5 + 141.0;
        (0..40).for_each(|_| w.step(IDLE));
        for _ in 0..300 {
            let at = boss(&mut w).pos;
            w.strike_boss(10.0, None, at);
            w.step(IDLE);
            if boss(&mut w).dazed > 0 {
                break;
            }
        }
        assert!(boss(&mut w).dazed > 200 && !boss(&mut w).guard && all(&w, PropKind::Plate).is_empty());
    }

    /// 비틀거리면 훑던 바늘은 멎고, 떨어지던 폭탄은 내려앉아 알린 대로 터진다.
    #[test]
    fn a_dazed_clock_stops_its_sweep_but_not_its_bombs() {
        let mut w = stage(9, act::TONGUE, &[0]);
        (0..LICK + 5).for_each(|_| w.step(IDLE));
        assert!(w.level.floor_mut().hazards.iter().any(|h| h.kind == HazardKind::Beam));
        let floor = w.level.floor_mut();
        let mut a = Arena { prey: vec![], hazards: &mut floor.hazards, props: &mut floor.props, solo: true, push: Vec3::ZERO, west: HUB.x - face::RIM, east: HUB.x + face::RIM, stage: &floor.stage };
        a.rock(Vec3::X * 1437.0, BOMB_SEED, 0);
        boss(&mut w).daze(400);
        w.step(IDLE);
        assert!(w.level.floor_mut().hazards.iter().all(|h| h.kind != HazardKind::Beam));
        (0..60).for_each(|_| w.step(IDLE));
        assert_eq!(all(&w, PropKind::Bomb).len(), 1);
        let burst = (0..FUSE).any(|_| {
            w.step(IDLE);
            w.level.floor_mut().hazards.iter().any(|h| h.kind == HazardKind::Wave)
        });
        assert!(burst && boss(&mut w).dazed > 0);
    }

    /// 시곗바늘이 도는 동안 째깍은 가만히 있지 않고 거듭 쏜다.
    #[test]
    fn the_boss_keeps_shooting_under_the_hands() {
        let mut w = stage(7, act::SIT, &[0]);
        let b = boss(&mut w);
        (b.beat, b.ticks) = (2, 100);
        let mut spat = 0;
        for _ in 0..350 {
            w.step(IDLE);
            let b = boss(&mut w);
            assert!(b.act == act::SPIT && !b.over.is_empty());
            spat += u32::from(b.ticks == act::GULP);
        }
        assert!(spat >= 3, "{spat}");
    }

    /// 1P의 내려찍기, 누구나 쓰는 갈고리와 방울이 폭탄을 되돌려 보낸다.
    #[test]
    fn bombs_fly_back_at_the_boss() {
        for (who, how) in [(0, "내려찍기"), (0, "갈고리"), (1, "갈고리"), (0, "방울"), (1, "방울")] {
            let mut w = stage(6, act::DIZZY, &[who]);
            let bomb = Vec3::new(1435.0, 0.7, 0.0);
            let floor = w.level.floor_mut();
            let mut a = Arena { prey: vec![], hazards: &mut floor.hazards, props: &mut floor.props, solo: true, push: Vec3::ZERO, west: HUB.x - face::RIM, east: HUB.x + face::RIM, stage: &floor.stage };
            a.prop(PropKind::Bomb, bomb, 0.7, 40.0, FUSE);
            let near = if how == "내려찍기" { Vec3::new(1433.0, 3.0, 0.0) } else { Vec3::new(1429.0, 0.5, 0.0) };
            put(&mut w, who, near, Vec3::X);
            let hp = boss(&mut w).hp;
            for t in 0..130 {
                let mut input = IDLE;
                input[who] = Input { attack: how == "방울", special: how != "방울" && t == 1, ..Default::default() };
                w.step(input);
                if all(&w, PropKind::Bomb).is_empty() {
                    break;
                }
            }
            let b = boss(&mut w);
            assert!(b.hp <= hp - BLAST && b.dazed > 0, "{who} {how} {hp} {b:?}");
        }
    }

    /// 혼자면 발판에서 내려와도 한참 묶여 있고, 둘이면 밟은 사람이 떠나자마자 풀린다.
    #[test]
    fn a_plate_holds_the_boss_longer_for_one_person() {
        for (who, least, most) in [(&[0][..], 400, 425), (&[1], 400, 425), (&[0, 1], 30, 50)] {
            let mut w = stage(3, act::CLAD, who);
            (0..40).for_each(|_| w.step(IDLE));
            assert!(boss(&mut w).guard && all(&w, PropKind::Plate).len() == 2);
            let plate = all(&w, PropKind::Plate)[0].pos;
            put(&mut w, who[0], plate + Vec3::Y * 0.5, Vec3::X);
            (0..3).for_each(|_| w.step(IDLE));
            assert!(!boss(&mut w).guard && boss(&mut w).chain.is_some());
            put(&mut w, who[0], Vec3::new(1425.5, 0.5, 5.5), Vec3::X);
            let (at, mut held) = (boss(&mut w).pos, 0);
            while boss(&mut w).chain.is_some() {
                held += 1;
                w.step(IDLE);
                assert!(boss(&mut w).pos == at || boss(&mut w).chain.is_none(), "묶이면 뛰지 못한다");
            }
            assert!((least..most).contains(&held) && boss(&mut w).guard, "{who:?} {held}");
        }
    }

    /// 묶인 동안 때리면 빨리, 때리지 않아도 언젠가는 갑옷이 부서지고 발판이 사라진다.
    #[test]
    fn the_armor_breaks_while_it_is_held() {
        for hit in [true, false] {
            let mut w = stage(3, act::CLAD, &[0]);
            (0..40).for_each(|_| w.step(IDLE));
            let plate = all(&w, PropKind::Plate)[0].pos;
            for t in 1..=700 {
                put(&mut w, 0, plate + Vec3::Y * 0.5, Vec3::X);
                w.step(IDLE);
                if hit && t % 15 == 0 {
                    let at = boss(&mut w).pos;
                    w.strike_boss(10.0, None, at);
                }
                if boss(&mut w).dazed > 0 {
                    assert!(if hit { t < 200 } else { t > 400 }, "{t}");
                    break;
                }
            }
            let b = boss(&mut w);
            assert!(b.dazed > 200 && !b.guard && b.chain.is_none());
            assert!(all(&w, PropKind::Plate).is_empty());
        }
    }

    /// 톱니는 돌기 시작한 뒤에 구르고, 뛰어넘거나 길 사이에 서면 다치지 않고, 부술 수 있다.
    #[test]
    fn gears_can_be_jumped_sidestepped_and_broken() {
        for (z, jump, hurt) in [(0.0, false, true), (0.0, true, false), (2.2, false, false)] {
            let mut w = gear(0, Vec3::new(1435.0, 0.5, 0.0));
            let hp = w.heroes[0].hp;
            for _ in 0..240 {
                // 구를 쪽은 돌기 시작할 때 정해진다. 그 뒤에 옆으로 비킨다.
                if z > 0.0 && all(&w, PropKind::Gear).iter().any(|g| g.vel != Vec3::ZERO && waits(g)) {
                    put(&mut w, 0, HUB + Vec3::new(-1.0, 0.5, z), Vec3::X);
                }
                let near = all(&w, PropKind::Gear).iter().any(|g| (g.pos.x - 1435.0).abs() < 4.0);
                let up = w.players[0].as_ref().unwrap().vel.y > 0.0;
                let b = boss(&mut w);
                (b.act, b.ticks) = (act::DIZZY, 1);
                w.step([Input { jump: jump && (near || up), ..Default::default() }, Input::default()]);
            }
            assert_eq!(w.heroes[0].hp < hp - 5.0, hurt, "{z} {jump} {}", w.players[0].as_ref().unwrap().pos - HUB);
            assert!(all(&w, PropKind::Gear).is_empty());
        }
        for who in [0, 1] {
            let mut w = gear(who, Vec3::new(1435.0, 0.5, 0.0));
            put(&mut w, who, Vec3::new(1435.0, 0.5, 0.0), Vec3::NEG_X);
            let hp = w.heroes[who].hp;
            for _ in 0..110 {
                let mut input = IDLE;
                input[who].attack = true;
                w.step(input);
            }
            assert!(all(&w, PropKind::Gear).is_empty() && w.heroes[who].hp > hp - 5.0, "{who}");
        }
        let mut w = gear(0, Vec3::new(1427.0, 3.0, 2.2));
        w.step(IDLE);
        w.step([Input { special: true, ..Default::default() }, Input::default()]);
        (0..20).for_each(|_| w.step(IDLE));
        assert!(all(&w, PropKind::Gear).is_empty());
    }

    /// 가운데 길의 서쪽 끝에 톱니 하나를 놓는다.
    fn gear(who: usize, at: Vec3) -> World {
        let mut w = stage(6, act::DIZZY, &[who]);
        let floor = w.level.floor_mut();
        let mut a = Arena { prey: vec![], hazards: &mut floor.hazards, props: &mut floor.props, solo: true, push: Vec3::ZERO, west: HUB.x - face::RIM, east: HUB.x + face::RIM, stage: &floor.stage };
        a.prop(PropKind::Gear, Vec3::new(1424.3, 0.8, 0.0), 0.8, 50.0, 900);
        floor.props.last_mut().unwrap().vel = Vec3::X * AIM;
        put(&mut w, who, at, Vec3::X);
        w
    }

    /// 거듭 뛰는 째깍의 고리들은 어디에 서 있어도 한 번씩 뛰어 피한다.
    #[test]
    fn rings_leave_time_for_every_jump() {
        for (far, level) in [3.0, 6.0, 9.0, 13.0].into_iter().flat_map(|far| [(far, 2), (far, 3)]) {
            let mut w = stage(5, act::HOP, &[0]);
            let b = boss(&mut w);
            (b.ticks, b.pos, b.level) = (act::LAND - 1, Vec3::new(1439.0, SIT, 0.0), level);
            (b.facing, b.mark) = (Vec3::ZERO, b.pos.with_y(0.0));
            put(&mut w, 0, Vec3::new(1439.0 - far, 0.5, 0.0), Vec3::X);
            let (hp, mut rings) = (w.heroes[0].hp, 0);
            for _ in 0..300 {
                let p = w.players[0].as_ref().unwrap();
                let near = w.level.floor.as_ref().unwrap().hazards.iter().any(|h| h.kind == HazardKind::Ring && (0.0..2.6).contains(&(p.pos.distance(h.pos.with_y(p.pos.y)) - h.size)));
                let up = p.ground.is_none() && p.vel.y > 0.0;
                w.step([Input { jump: near || up, ..Default::default() }, Input::default()]);
                rings += w.level.floor_mut().hazards.iter().filter(|h| h.kind == HazardKind::Ring && h.ticks == 1).count();
                let b = boss(&mut w);
                if b.act != act::HOP {
                    (b.act, b.ticks) = (act::DIZZY, 1);
                }
            }
            assert!(rings == level as usize && w.heroes[0].hp > hp - 5.0, "{far} {level} {rings}");
        }
    }

    /// 구슬을 지나쳐도 보스를 이기면 배우고, 배웠다고 알린다.
    #[test]
    fn beating_the_boss_teaches_what_was_skipped() {
        let mut w = clock(1);
        assert!(!w.can(Skill::Hook) && !w.can(Skill::Pound));
        w.clear(Place::Clock, Vec3::ZERO);
        let learned = w.notices.iter().filter(|n| matches!(n.event, crate::rpg::Event::Learned(_))).count();
        assert!(w.can(Skill::Hook) && w.can(Skill::Pound) && learned == 2);
    }

    fn clock(players: usize) -> World {
        let mut w = World::new(level());
        (0..players).for_each(|i| w.join(i));
        w
    }

    /// 고리가 서로 도는 동안 사이에 가만히 서 있거나 천천히 건너도 빠지지 않는다. 안쪽 고리가 솟아 있어도 같다.
    #[test]
    fn nobody_falls_between_the_rings() {
        for (phase, edge) in [0, 3].into_iter().flat_map(|phase| [face::HUB, face::INNER].map(|edge| (phase, edge))) {
            for (n, far) in (0..16).flat_map(|n| [-0.3, 0.1, 0.4, 0.7, 1.0].map(|far| (n, far))) {
                // 가만히, 안에서 밖으로, 밖에서 안으로
                for push in [0.0f32, 0.3, -0.3] {
                    let mut w = arena(Place::Clock, phase, &[0]);
                    let hold = |w: &mut World| {
                        let b = w.level.floor_mut().boss.as_mut().unwrap();
                        (b.dazed, b.shield) = (100, 100);
                        w.level.floor_mut().hazards.clear();
                        w.players[0].as_mut().unwrap().invulnerable = 100;
                    };
                    let c = face::center(w.level.floor.as_ref().unwrap().boss.as_ref().unwrap());
                    let out = Quat::from_rotation_y(n as f32 * 0.41) * Vec3::X;
                    let at = |far: f32| c + out * far + Vec3::Y * (face::STEP + 0.6);
                    w.players[0].as_mut().unwrap().seat(at(12.0), Vec3::X);
                    for _ in 0..120 {
                        hold(&mut w);
                        w.step(IDLE);
                    }
                    w.players[0].as_mut().unwrap().seat(at(edge + far - push * 5.0), Vec3::X);
                    for _ in 0..400 {
                        hold(&mut w);
                        let right = w.cameras[0].right();
                        let stick = Vec2::new(out.dot(right), out.dot(Vec3::Y.cross(right))) * push;
                        w.step([Input { stick, ..IDLE[0] }, IDLE[1]]);
                        let p = w.players[0].as_ref().unwrap();
                        assert!(p.active(), "{phase} {edge} {n} {far} {push} {}", p.pos - c);
                    }
                }
            }
        }
    }
}
