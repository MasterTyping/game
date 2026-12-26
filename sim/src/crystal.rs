//! 성 3층 "수정 온실".
//!
//! 방의 배치와 자동 입력은 `floor`에, 여기에는 이야기와 보스 반짝이 있다.

pub mod ballroom;
pub mod curtain;
pub mod falls;
pub mod floor;
pub mod glass;
pub mod light;
pub mod moon;
pub mod rain;
pub mod rose;
pub mod well;
pub mod whale;
pub mod works;
pub mod yard;
use std::f32::consts::{PI, TAU};

use glam::{Quat, Vec3};

use crate::boss::{Arena, Beat, Boss, HazardKind, Prop, PropKind, Touch};
use crate::castle::Place;
use crate::rpg::Element;
use crate::story::Speaker::{Boss as Golem, Keeper, One, Princess, Shadow, Two};
use crate::story::{Line, blush, cry, ease, rave, say, shout, smile, tease, wonder};
use crate::{DT, RADIUS, World};
use ballroom::{CENTER, HALF, LEDGE, ground, reach};
pub(crate) use floor::{bot, goal, level};

pub(crate) const ENTER: &[Line] = &[
    wonder(One, "꽃이 모두 수정이 되었구나. 바람이 지나가도 흔들리지 않는다."),
    shout(Keeper, "만지지 말게! 온실 밖의 모리일세. 물이 붙들려, 내가 심은 꽃까지 모두 굳었네."),
    say(Two, "저 새싹은 아직 굳지 않았습니다."),
    say(Keeper, "새싹은 방울을 맞히면 자라네. 타고 올라가되, 금방 움츠러드니 머뭇거리지 말게."),
    say(One, "길을 막은 수정은 어떻게 합니까?"),
    tease(Keeper, "힘껏 돌진하면 깨지네. 유리값은 물을 붙든 쪽에 달아 두지."),
];
pub(crate) const BOSS: &[Line] = &[
    blush(Golem(Place::Crystal), "두드리지도 않고 들어왔소? 보려거든 잠깐만 보시오."),
    tease(Two, "저 큰 몸이 손거울 뒤에 숨어 있군."),
    say(One, "물을 돌려주십시오. 꽃이 모두 굳어 버렸습니다."),
    say(Golem(Place::Crystal), "굳은 것이 아니라 완성된 것이오. 이제 시들지 않소."),
    say(One, "자라지도 않습니다."),
    rave(Golem(Place::Crystal), "이 손거울이 온 뒤로 물은 내 말을 듣소. 이마의 왕관에 손대면 수정 비가 내릴 것이오!"),
    say(One, "금빛 왕관이다. 금이라면 불에는 약하겠구나."),
];
pub(crate) const WON: &[Line] = &[
    wonder(Golem(Place::Crystal), "왕관이 벗겨졌소. ...이상하군. 목이 아프지 않소."),
    say(One, "그 무거운 것을 날마다 쓰셨습니까?"),
    say(Golem(Place::Crystal), "이름 없이 온 선물이었소. 안쪽은 벌써 닳아 있더군. 나보다 먼저, 오래 쓴 이가 있었소."),
    blush(Golem(Place::Crystal), "벗으면 한낱 돌덩이라, 아무도 보지 않을 줄 알았소."),
    smile(One, "지금도 보고 있습니다."),
    ease(Golem(Place::Crystal), "물을 가져가시오. 물의 대롱을 씨앗에 불면 발판이 자랄 것이오."),
    say(Golem(Place::Crystal), "물은 거짓을 비추지 않소. 옛 언약이 그렇소. 그래서 나는 물을 피하고 거울만 보았소."),
    cry(Princess, "그 도둑은 밤마다 홀로 웁니다. 유리 너머로 다 들립니다."),
    wonder(One, "그 도둑이 공주님을 가두지 않았습니까?"),
    say(Princess, "...만나시거든 너무 다그치지는 말아 주십시오."),
    blush(Shadow, "누가 울었다고 그래! ...꼭대기에는 오지 마라!"),
];

/// 반짝의 동작. 그림도 이 번호를 본다.
pub mod act {
    pub const VANISH: u32 = 0;
    pub const PETALS: u32 = 1;
    pub const RAIN: u32 = 2;
    pub const DANCE: u32 = 3;
    /// 가짜 둘과 함께 나타난다.
    pub const TRICK: u32 = 4;
    /// 거울 둘을 세워 스스로를 지킨다.
    pub const MIRROR: u32 = 5;
    /// 수정 덫으로 사람을 문다.
    pub const BUDS: u32 = 6;
    /// 사람을 따라오다 멎는 광선. 수정 기둥이 받으면 깨지며 골렘에게 날아간다.
    pub const BEAM: u32 = 7;
    /// 한 칸을 비운 빛의 격자가 가로와 세로로 번갈아 켜진다.
    pub const PRISM: u32 = 8;
    /// 바닥에서 수정 창이 줄지어 솟는다. 비는 줄이 옮겨 간다.
    pub const SPEAR: u32 = 9;
    /// 무대 가운데서 돌며 몸에서 뻗은 빛줄기를 함께 돌린다.
    pub const CAROUSEL: u32 = 10;
}

/// 단계마다 도는 동작. 새로 배울 것이 맨 앞에 온다. 비틀거리게 할 수 있는 광선과 춤은 잇달아 두지 않는다.
pub(crate) const PHASES: [&[Beat]; 10] = [
    // 광선과 수정 기둥, 수정 창
    &[&[(act::BEAM, 1)], &[(act::SPEAR, 1)], &[(act::PETALS, 2)], &[(act::BEAM, 2)], &[(act::RAIN, 2), (act::SPEAR, 1)], &[(act::BEAM, 1), (act::PETALS, 1)], &[(act::SPEAR, 2)]],
    // 날아올라 춤춘다. 쏴서 떨어뜨린다.
    &[&[(act::DANCE, 1)], &[(act::SPEAR, 2)], &[(act::BEAM, 2), (act::RAIN, 1)], &[(act::PETALS, 2)], &[(act::DANCE, 2)], &[(act::RAIN, 2), (act::SPEAR, 1)]],
    // 빛의 격자
    &[&[(act::PRISM, 1)], &[(act::SPEAR, 2), (act::PETALS, 1)], &[(act::DANCE, 1), (act::RAIN, 1)], &[(act::PRISM, 2)], &[(act::BEAM, 2), (act::PETALS, 1)], &[(act::PRISM, 1), (act::RAIN, 1)]],
    // 가짜 둘
    &[&[(act::TRICK, 1)], &[(act::PRISM, 2), (act::RAIN, 1)], &[(act::DANCE, 2)], &[(act::TRICK, 1), (act::PETALS, 1)], &[(act::BEAM, 2), (act::SPEAR, 1)], &[(act::SPEAR, 2)]],
    // 도는 빛
    &[&[(act::CAROUSEL, 1)], &[(act::SPEAR, 2), (act::RAIN, 1)], &[(act::TRICK, 1), (act::PETALS, 2)], &[(act::DANCE, 2), (act::PETALS, 1)], &[(act::CAROUSEL, 1), (act::RAIN, 1)], &[(act::BEAM, 2)]],
    // 덫과 자리를 바꾸는 가짜
    &[&[(act::BUDS, 1)], &[(act::TRICK, 2)], &[(act::DANCE, 2), (act::RAIN, 1)], &[(act::CAROUSEL, 1), (act::BUDS, 1)], &[(act::BEAM, 2), (act::BUDS, 1)], &[(act::PRISM, 2), (act::PETALS, 1)]],
    // 떠 있다가 내리꽂는 꽃잎, 거꾸로 도는 빛
    &[&[(act::PETALS, 3)], &[(act::CAROUSEL, 2), (act::RAIN, 1)], &[(act::DANCE, 2), (act::PETALS, 1)], &[(act::SPEAR, 3)], &[(act::TRICK, 2), (act::BUDS, 1)]],
    // 두 갈래 광선이 격자와 겹친다
    &[&[(act::BEAM, 3), (act::PRISM, 1)], &[(act::SPEAR, 3), (act::BUDS, 1)], &[(act::DANCE, 3)], &[(act::CAROUSEL, 2)], &[(act::TRICK, 2)]],
    // 가짜도 꽃잎을 뿌린다
    &[&[(act::TRICK, 3)], &[(act::PRISM, 3)], &[(act::DANCE, 3), (act::RAIN, 1)], &[(act::CAROUSEL, 2), (act::PETALS, 1)], &[(act::BEAM, 3)]],
    // 모두 겹친다
    &[&[(act::CAROUSEL, 3), (act::PETALS, 1)], &[(act::TRICK, 3), (act::PRISM, 1)], &[(act::DANCE, 3), (act::RAIN, 1), (act::BUDS, 1)], &[(act::RAIN, 3)]],
];

/// 읽고 해야 할 것이 많은 만큼의 무게.
#[cfg(test)]
pub(crate) fn weight(act: u32) -> f32 {
    match act {
        act::PETALS | act::RAIN | act::BUDS => 1.5,
        act::BEAM | act::SPEAR => 2.0,
        act::DANCE | act::PRISM => 2.5,
        _ => 3.0,
    }
}

/// 가짜가 나타나 있는 가장 긴 틱.
const TRICK_LIFE: u32 = 700;
/// 세기마다 자리를 바꾸는 횟수와 한 번에 걸리는 틱. 그 앞에 진짜를 보여 주는 틱.
const SHUFFLES: [(u32, u32); 3] = [(0, 1), (3, 46), (5, 38)];
const SHOW: u32 = 60;
/// 건드린 가짜가 부풀다가 터질 때까지의 틱.
pub const SWELL: u32 = 45;
const PILLAR_LIFE: u32 = 480;
pub(crate) const PILLAR: f32 = 1.0;
pub(crate) const PILLAR_HP: f32 = 5.0;
/// 수정이 되어 남는 비의 크기. 다른 비보다 크다.
pub(crate) const SEED: f32 = 1.15;
const SHARDS: f32 = 45.0;
/// 꽃잎이 바닥을 스치듯 나는 높이.
const SKIM: f32 = 0.9;
/// 휘는 꽃잎의 초당 빠르기와 초당 휘는 각도.
const CURVE: (f32, f32) = (7.5, 0.6);
/// 빛줄기의 높이. 한 번 뛰면 넘는다.
const LOW_LIGHT: f32 = 0.7;
/// 사람을 겨누는 광선의 굵기. 다른 빛줄기와 이것으로 가린다. 켜지기 전 멎어 있는 틱과, 기둥이 깨지기까지 받아야 하는 틱.
const AIMED: f32 = 0.42;
const LOCK: u32 = 36;
const CHARGE: u32 = 20;
/// 벽에서 꺾인 광선의 굵기와, 한 광선이 꺾이는 횟수.
const ECHO: f32 = 0.4;
const BOUNCES: usize = 2;
/// 사람에게서 이만큼 앞에 피어난다. 홀의 끝까지 이만큼이 안 남으면 돌아서서 반대쪽에 핀다.
const AHEAD: f32 = 8.0;
const TURN_BACK: f32 = 13.0;
/// 한 번에 공격이 덮는 홀의 반쪽 길이.
const WINDOW: f32 = 13.0;
/// 춤추며 오가는 폭과 높이, 떨어뜨릴 때까지 맞혀야 하는 피해.
const WALTZ: (f32, f32) = (7.0, 3.8);
const GRIP: [f32; 3] = [100.0, 120.0, 140.0];
/// 비틀거리는 가장 긴 틱.
const DAZE: u32 = 100;
/// 세기마다 한 번 건너가는 틱, 건너가는 횟수, 물결의 수와 빠르기.
const PASS: [(u32, u32, u32, f32); 3] = [(130, 3, 1, 7.0), (210, 2, 2, 8.0), (210, 3, 2, 9.5)];
/// 물결이 나갈 자리를 바닥에 알리는 틱과 물결 사이의 틱.
const SWEEP: u32 = 44;
const AGAIN: u32 = 80;
const MIRROR_LIFE: u32 = 1200;
const MIRROR_HP: f32 = 5.0;
/// 거울 하나가 멈춰 있는 틱. 둘이면 이 안에 다른 사람이 나머지를 멈춘다.
pub const MIRROR_STOP: u32 = 180;
const MIRROR_STOP_SOLO: u32 = 720;
const MIRROR_DAZE: u32 = 240;
/// 덫이 다물리기 시작하는 틱과 헛물고 시드는 틱.
pub const BITE: u32 = 60;
pub const WILT: u32 = 74;
const HOLD: u32 = 150;
const HOLD_SOLO: u32 = 72;

/// 사라졌다가 다시 나타나는 틱. 뒤로 갈수록 서두른다.
pub fn blink(b: &Boss) -> u32 {
    b.pause()
}

fn beats(b: &Boss) -> &'static [Beat] {
    PHASES[b.phase.min(9) as usize]
}

/// 이번에 나타나서 할 동작.
fn next(b: &Boss) -> u32 {
    let beats = beats(b);
    beats[b.beat as usize % beats.len()][0].0
}

/// 다음에 싸울 자리. 가까운 사람의 앞, 그 사람이 선 높이다. 홀의 끝에 이르면 돌아선다. `mark`의 x는 사람에게서 본 쪽이다.
fn lead(b: &mut Boss, a: &Arena, prey: Vec3) {
    let base = if a.stage.land(prey, 0.0).y > 1.0 { ballroom::HIGH } else { 0.0 };
    let side = b.mark.x.signum();
    let left = HALF[0] - side * (prey.x - CENTER.x);
    let side = if left < TURN_BACK { -side } else { side };
    let x = (prey.x - CENTER.x + side * AHEAD).clamp(-HALF[0] + 8.0, HALF[0] - 8.0);
    b.home = CENTER + Vec3::new(x, base + 1.7, 0.0);
    b.mark = Vec3::X * side;
}

/// 화면이 있는 쪽. 가짜와 가려지지 않게 속임수에서는 모두 여기를 본다.
pub fn front(b: &Boss) -> Vec3 {
    Vec3::X * -b.mark.x.signum()
}

/// 이번에 사라지면 나타날 자리. 미리 반짝여서 알린다. 여럿이면 하나만 진짜다.
pub fn spots(b: &Boss) -> Vec<Vec3> {
    let spots = [(-1.0, -4.5), (1.5, 3.5), (3.0, -1.0), (-1.5, 5.5), (2.0, -6.0)];
    let all: &[(f32, f32)] = match next(b) {
        // 홀을 따라 보는 화면에서 나란히 서게 폭으로 늘어놓는다.
        act::TRICK => &[(0.0, -5.2), (1.5, 0.0), (0.0, 5.2)],
        act::CAROUSEL => &[(0.0, 0.0)],
        _ => &spots[(b.round / 2) as usize % spots.len()..][..1],
    };
    all.iter().map(|&(x, z)| b.home + Vec3::new(x * b.mark.x.signum(), 0.0, z)).collect()
}

/// 진짜의 뿔이 빛나는 때. 자리를 바꾸기 시작하면 꺼지고, 그다음은 눈으로 쫓아야 한다.
pub fn tell(b: &Boss) -> bool {
    b.act == act::TRICK && (b.level < 2 || b.ticks < SHOW)
}

/// 자리를 다 바꾼 뒤의 틱. 꽃잎을 뿌리려고 빛나는 때도 이것으로 센다.
pub fn settled(b: &Boss) -> Option<u32> {
    let (count, long) = SHUFFLES[b.level as usize - 1];
    b.ticks.checked_sub(SHOW + count * (long + 10))
}

/// 춤추며 이번에 보낼 물결의 자리, 초당 가는 쪽, 양쪽으로 뻗은 만큼, 나갈 때가 가까운 정도. 바닥의 표시도 이것을 본다.
pub fn sweep(b: &Boss) -> Option<(Vec3, Vec3, Vec3, f32)> {
    let (long, passes, waves, speed) = PASS[b.level as usize - 1];
    let t = b.ticks.checked_sub(30).filter(|t| b.act == act::DANCE && *t < long * passes)?;
    let (pass, t) = (t / long, t % long);
    let n = (0..waves).find(|n| (1..=SWEEP).contains(&(t + SWEEP).saturating_sub(100 + n * AGAIN)))?;
    let side = side(b, pass);
    // 센 물결은 비스듬히 온다. 더 기울이면 무대 끝에서 두 물결 사이에 내려설 틈이 없다.
    let lean = Quat::from_rotation_y(if b.level == 3 { 0.15 - 0.3 * n as f32 } else { 0.0 });
    let near = (t + SWEEP - 100 - n * AGAIN) as f32 / SWEEP as f32;
    let from = b.home.with_y(ground(b)) + Vec3::Z * side * (reach(b) - 1.0);
    Some((from, lean * Vec3::Z * -side * speed, lean * Vec3::X * (WINDOW + 1.0), near))
}

/// 춤추며 `pass`번째로 서는 쪽.
fn side(b: &Boss, pass: u32) -> f32 {
    // `beat`은 단계가 바뀌면 0이 되어 춤추는 도중에 알린 쪽이 뒤집힌다.
    if (b.round / 2 + pass).is_multiple_of(2) { 1.0 } else { -1.0 }
}

/// `from`에서 `at` 쪽으로 꽃잎을 부채로 뿌린다.
pub(crate) fn fan(a: &mut Arena, from: Vec3, at: Vec3, count: u32, speed: f32) {
    let way = (at - from).with_y(0.0).normalize_or(Vec3::Z);
    for n in 0..count {
        let turn = (n as f32 - (count - 1) as f32 / 2.0) * 0.36;
        a.orb(from, Quat::from_rotation_y(turn) * way * speed, 0.45);
    }
}

/// 휘어 날아 `at`에 닿는 꽃잎. `side`가 어느 쪽으로 도는지다.
fn curl(a: &mut Arena, from: Vec3, at: Vec3, side: f32) {
    let (speed, bend) = CURVE;
    let to = (at - from).with_y(0.0);
    // 닿을 때까지 휘는 만큼 미리 틀어 겨눈다.
    let lead = side * bend * to.length() / speed / 2.0;
    a.orb(from.with_y(at.y + SKIM - RADIUS), Quat::from_rotation_y(-lead) * to.normalize_or(Vec3::Z) * speed, 0.45);
    if let Some(h) = a.hazards.last_mut() {
        h.turn = side * bend;
    }
}

/// `at`에 떠 있다가 `wait`틱 뒤 사람에게 내리꽂는 꽃잎.
fn hover(a: &mut Arena, at: Vec3, wait: u32) {
    a.orb(at, Vec3::ZERO, 0.45);
    if let Some(h) = a.hazards.last_mut() {
        h.wait = wait;
    }
}

/// 사람마다 돌아가며 발밑에 덫을 심는다. 이미 덫 위에 있거나 물린 사람은 건너뛴다.
pub(crate) fn bud(a: &mut Arena, n: u32) {
    let near = |at: Vec3| a.props.iter().any(|p| p.kind == PropKind::Bud && (p.pos - at).with_y(0.0).length() < p.size + RADIUS + 0.3);
    let free: Vec<Vec3> = a.prey.iter().copied().filter(|&at| !near(at)).collect();
    if !free.is_empty() {
        let at = free[n as usize % free.len()];
        a.prop(PropKind::Bud, at.with_y(a.stage.land(at, 0.0).y + 0.5), 0.9, 1.0, WILT);
    }
}

/// 큰 비는 떨어진 자리에 기둥으로 남는다.
pub(crate) fn land(a: &mut Arena) {
    // 넓은 무도회장에는 하나 더 선다.
    a.land(PropKind::Pillar, if a.stage.hall { 4 } else { 3 }, PILLAR_LIFE);
}

/// 비틀거리면 부린 재주가 모두 꺼지고 바닥으로 내려온다. 정신이 들면 하던 공격을 그만두고 사라진다.
pub(crate) fn slump(b: &mut Boss, a: &mut Arena) {
    // 떨어진 한 번에 한 단계가 다 지나가지 않게 금방 정신을 차린다.
    b.dazed = b.dazed.min(DAZE);
    a.hazards.clear();
    b.over.clear();
    // 기둥에 맞아 떨어져도 격추할 수 있는 채로 남지 않는다.
    b.fly(0.0);
    // 진짜만 내려오면 들키므로 가짜도 함께 내려온다.
    let fall = |y: f32| (b.home.y - y) * 0.12;
    a.props.iter_mut().filter(|p| p.kind == PropKind::Double).for_each(|p| p.vel = Vec3::Y * fall(p.pos.y) / DT);
    b.pos.y += fall(b.pos.y);
    if b.dazed == 1 && b.act != act::VANISH {
        b.act(act::VANISH);
    }
}

pub(crate) fn mirror(a: &mut Arena, x: f32) {
    a.prop(PropKind::Mirror, Vec3::new(x, 1.3, 0.0), 1.2, MIRROR_HP, MIRROR_LIFE);
}

/// 이미 나온 꽃잎과 광선을 한 틱 보낸다. 휘고, 떠 있다가 내리꽂고, 사람을 따라간다.
fn glow(b: &mut Boss, a: &mut Arena) {
    let prey = a.prey.clone();
    let low = ground(b) + SKIM;
    for (n, h) in a.hazards.iter_mut().filter(|h| h.kind == HazardKind::Orb).enumerate() {
        h.vel = Quat::from_rotation_y(h.turn * DT) * h.vel;
        if h.wait > 0 && h.ticks == h.wait {
            h.vel = (prey[n % prey.len()].with_y(low) - h.pos).normalize_or(Vec3::NEG_Y) * 10.0;
        }
        if h.pos.y <= low {
            h.vel.y = 0.0;
        }
    }
    let nearest = a.nearest(b.pos);
    for (n, h) in a.hazards.iter_mut().filter(|h| h.size == AIMED && h.ticks + LOCK < h.wait).enumerate() {
        // 둘째 갈래는 동료를 겨누고, 혼자면 옆에서 조여 온다.
        let friend = prey.iter().copied().find(|&p| p != nearest);
        let (at, turn) = if n == 0 { (nearest, 0.0) } else { (friend.unwrap_or(nearest), if friend.is_some() { 0.0 } else { 0.45 }) };
        h.way = Quat::from_rotation_y(turn) * (at - h.pos).with_y(0.0).normalize_or(Vec3::Z) * h.way.length();
    }
    // 광선은 홀의 벽에서 꺾인다. 기둥이 막은 광선은 거기서 끝난다.
    let mut path = [(Vec3::ZERO, Vec3::ZERO); BOUNCES + 1];
    let mut leg = 0;
    for h in a.hazards.iter_mut().filter(|h| h.size == AIMED || h.size == ECHO) {
        if h.size == AIMED {
            leg = 0;
            path = mirrored(h.pos, h.way.normalize_or(Vec3::X), reach(b) - 0.1);
            h.way = path[0].1;
            if h.reach < 1.0 {
                path = [(Vec3::NEG_Y * 100.0, Vec3::ZERO); BOUNCES + 1];
            }
        } else {
            leg += 1;
            (h.pos, h.way) = path[leg.min(BOUNCES)];
        }
        h.prev_pos = h.pos;
    }
    // 켜진 광선을 받은 기둥은 빛이 차오르다 깨져 골렘에게 날아간다.
    let live: Vec<Vec3> = a.hazards.iter().filter(|h| h.size == AIMED && h.ticks >= h.wait && h.reach < 1.0).map(|h| h.pos + h.way * h.reach).collect();
    let mut broke = false;
    for p in a.props.iter_mut().filter(|p| p.kind == PropKind::Pillar && p.flung.is_none()) {
        if live.iter().any(|end| (*end - p.pos).with_y(0.0).length() < p.size) {
            p.down += 2;
            if p.down >= CHARGE {
                p.flung = Some(SHARDS);
                broke = true;
            }
        }
    }
    if broke {
        // 깨진 기둥이 빛을 가져가 뒤에 숨은 사람이 다치지 않는다.
        a.hazards.retain(|h| h.size != AIMED && h.size != ECHO);
    }
}

/// `from`에서 `way`로 간 빛이 홀의 벽에서 꺾이는 길. 토막마다 처음 자리와 뻗은 만큼이다.
fn mirrored(from: Vec3, way: Vec3, half: f32) -> [(Vec3, Vec3); BOUNCES + 1] {
    let (mut at, mut way) = (from, way);
    std::array::from_fn(|_| {
        let far = |way: f32, at: f32, half: f32| if way.abs() < 1e-4 { f32::MAX } else { (half.copysign(way) - at) / way };
        let (x, z) = (far(way.x, at.x - CENTER.x, HALF[0]), far(way.z, at.z - CENTER.z, half));
        let leg = (at, way * x.min(z).max(0.0));
        at += leg.1;
        way *= if x < z { Vec3::new(-1.0, 1.0, 1.0) } else { Vec3::new(1.0, 1.0, -1.0) };
        leg
    })
}

/// 선 기둥이 모자라면 `spots`에 채워 심는다. 광선을 쓰는 동작에는 늘 가릴 곳이 있다.
fn plant(a: &mut Arena, spots: &[Vec3]) {
    for &at in &spots[a.count(PropKind::Pillar).min(spots.len())..] {
        let at = a.stage.land(at.clamp(CENTER - Vec3::new(HALF[0], 0.0, LEDGE), CENTER + Vec3::new(HALF[0], 99.0, LEDGE)), 1.5);
        a.rock(at, SEED, 30);
    }
}

/// 무대에서 벌이는 동작의 한 틱. 몸으로 해도, 다른 동작에 겹쳐도 같다. 끝났으면 `true`.
pub(crate) fn cast(b: &Boss, a: &mut Arena, act: u32, level: u32, t: u32) -> bool {
    let prey = a.nearest(b.pos);
    let n = level as usize - 1;
    let flip = b.beat.is_multiple_of(2);
    // 공격이 덮는 곳. 다른 보스가 빌려 쓰는 평평한 무대에서는 무대 전체다.
    let hall = a.stage.hall;
    let (west, wide, base) = if hall { (b.home.x - WINDOW, WINDOW * 2.0, ground(b)) } else { (a.west, a.east - a.west, 0.0) };
    let half = if hall { reach(b) - 0.4 } else { 6.6 };
    let high = base + LOW_LIGHT;
    match act {
        act::PETALS if level == 1 => {
            // 양쪽으로 번갈아 휘는 줄기
            if t > 40 && t <= 140 && t.is_multiple_of(10) {
                curl(a, b.pos, prey, if t % 80 < 40 { 1.0 } else { -1.0 });
            }
            t > 180
        }
        act::PETALS if level == 2 => {
            // 골렘의 뒤에서 내려와 물결치며 사람 쪽으로 건너가는 띠
            if t >= 30 && t < 30 + 14 * 14 && (t - 30).is_multiple_of(14) {
                let way = front(b).x;
                a.orb(Vec3::new(b.home.x - way * 5.0, base + 4.8, ((t - 30) as f32 / 26.0).sin() * (half - 1.2)), Vec3::new(way * 6.8, -7.0, 0.0), 0.45);
            }
            t > 300
        }
        act::PETALS => {
            // 머리 위에 부채로 떠 있다가 하나씩 내리꽂는다.
            if t > 10 && t <= 60 && t.is_multiple_of(5) {
                let k = t / 5 - 3;
                let turn = PI * (k as f32 + 0.5) / 10.0;
                hover(a, b.pos.with_y(base + 4.2) + Vec3::new(0.0, turn.sin() * 1.8, turn.cos() * 3.4), 60 + k * 9);
            }
            t > 240
        }
        act::RAIN => {
            let (every, count) = [(20, 6), (18, 7), (15, 8)][n];
            if t > 30 && t <= 30 + every * count && (t - 30).is_multiple_of(every) {
                let k = (t - 30) / every;
                // 센 비는 모두를 쫓는다.
                let chased = if level == 3 { a.prey.clone() } else { vec![prey] };
                chased.into_iter().for_each(|at| a.rock(at, 0.9, 52));
                // 달아날 길 하나는 늘 남도록 쫓는 비 말고는 한 줄로만 내린다.
                let size = if k % 3 == 2 { SEED } else { 0.9 };
                let z = if flip != (level > 1 && k.is_multiple_of(2)) { 4.5 } else { -4.5 };
                a.rock(Vec3::new(west + 2.5 + k as f32 * (wide - 5.6) / 6.0 % (wide - 5.0), b.home.y, z), size, 52);
            }
            t > 60 + every * count
        }
        act::BUDS => {
            let (every, count) = [(80, 2), (70, 3), (62, 4)][n];
            if t % every == 20 && t < every * count + 20 {
                bud(a, t / every);
            }
            t > every * count + 50
        }
        act::BEAM => {
            let shots = [2, 3, 2][n];
            if t == 1 {
                // 사람과 골렘 사이에서 조금 비켜난 곳. 그 뒤로 돌아가면 광선을 꾈 수 있다.
                let to = (prey - b.pos).with_y(0.0);
                let far = to.length().max(5.5) * 0.55;
                let way = to.normalize_or(Vec3::NEG_X);
                let off = way.cross(Vec3::Y) * 2.4;
                plant(a, &[b.pos + way * far + if prey.z * off.z > 0.0 { -off } else { off }]);
            }
            if t % 145 == 50 && t < 145 * shots {
                for _ in 0..if level == 3 { 2 } else { 1 } {
                    // 꺾인 토막은 본 토막 바로 뒤에 둔다. `glow`가 그 차례로 잇는다.
                    for size in [AIMED].into_iter().chain([ECHO; BOUNCES]) {
                        a.beam(b.pos.with_y(high), (prey - b.pos).with_y(0.0).normalize_or(Vec3::Z), 0.0, 78, 118);
                        if let Some(h) = a.hazards.last_mut() {
                            h.size = size;
                        }
                    }
                }
            }
            t > 145 * shots + 30
        }
        act::PRISM => {
            let (waves, wait) = [(2, 64), (3, 58), (4, 52)][n];
            let every = wait + 34;
            if t % every == 10 && t < every * waves {
                let k = t / every;
                if k.is_multiple_of(2) == flip {
                    // 홀의 끝에서 끝까지
                    let lanes = (half * 2.0 / 2.2) as u32 + 1;
                    for lane in (0..lanes).filter(|&lane| lane != (k * 2 + b.beat) % lanes) {
                        let z = (lane as f32 - (lanes - 1) as f32 / 2.0) * 2.2;
                        a.beam(CENTER + Vec3::new(0.2 - HALF[0], high, z), Vec3::X * (HALF[0] * 2.0 - 0.4), 0.0, wait, wait + 20);
                    }
                } else {
                    // 홀을 가로지르는 줄은 사람의 둘레에 켜지고, 빈칸은 사람에게서 한 칸 옆이다.
                    let gap = if flip { 5 } else { 3 };
                    for lane in (0..9).filter(|&lane| lane != gap) {
                        a.beam(Vec3::new(prey.x + (lane as f32 - 4.0) * 2.6, high, -half), Vec3::Z * half * 2.0, 0.0, wait, wait + 20);
                    }
                }
            }
            t > every * waves + 10
        }
        act::SPEAR => {
            let every = [17, 15, 13][n];
            let rows = ((wide - 3.0) / 2.6) as u32 + 1;
            if t > 10 && (t - 10).is_multiple_of(every) && (t - 10) / every <= rows {
                let row = (t - 10) / every - 1;
                // 비는 줄은 한 칸씩 오간다. 센 창은 양쪽 끝에서 함께 온다.
                let safe = [0, 1, 2, 3, 2, 1][((row / 2 + b.beat) % 6) as usize];
                let lanes = if !hall { 4 } else if base > 1.0 { 8 } else { 6 };
                for east in [false, true].into_iter().filter(|&east| level == 3 || east != flip) {
                    let along = 1.8 + row as f32 * 2.6;
                    let x = if east { west + wide - along } else { west + along };
                    for lane in (0..lanes).filter(|&lane| lane % 4 != safe && (level > 1 || lane % 4 != (safe + 1) % 4)) {
                        let at = Vec3::new(x, base, (lane as f32 - (lanes - 1) as f32 / 2.0) * 3.3);
                        // 마른 홀에서 발코니의 사람을 노릴 때는 빈 곳에서 솟지 않는다.
                        if hall && (a.stage.land(at, 0.0).y - base).abs() > 0.5 {
                            continue;
                        }
                        a.beam(at, Vec3::Y * 2.2, 0.0, 50, 68);
                        if let Some(h) = a.hazards.last_mut() {
                            h.size = 0.7;
                        }
                    }
                }
            }
            t > 80 + every * rows
        }
        _ => true,
    }
}

/// 두 갈래에서 네 갈래의 빛을 함께 돌린다. 센 빛은 도중에 멎었다가 거꾸로 돈다.
fn carousel(b: &mut Boss, a: &mut Arena, prey: Vec3) -> bool {
    let (count, speed, long) = [(2, 0.5, 210), (3, 0.5, 300), (4, 0.5, 340)][b.level as usize - 1];
    let t = b.ticks;
    if t == 1 {
        plant(a, &[b.home + Vec3::new(-5.5, 0.0, 3.0), b.home + Vec3::new(5.5, 0.0, 3.0)]);
    }
    if t == 20 {
        let to = (prey - b.pos).with_y(0.0).normalize_or(Vec3::Z) * 17.0;
        for n in 0..count {
            // 사람은 두 갈래의 한가운데에서 시작한다.
            let turn = Quat::from_rotation_y((n as f32 + 0.5) * TAU / count as f32);
            a.beam(b.pos.with_y(ground(b) + LOW_LIGHT), turn * to, speed, 66, 66 + long);
        }
    }
    let half = 86 + long / 2;
    let turn = match t {
        _ if b.level == 1 || t < half => speed,
        _ if t < half + 40 => 0.0,
        _ => -speed,
    };
    let at = b.pos;
    for h in a.hazards.iter_mut().filter(|h| h.kind == HazardKind::Beam && (h.pos - at).with_y(0.0).length() < 0.1) {
        h.turn = turn;
    }
    let spin = t as f32 * 0.1;
    b.facing = Vec3::new(spin.cos(), 0.0, spin.sin());
    t > 100 + long
}

/// 가짜와 자리를 바꾸고, 다 바꾸면 꽃잎을 뿌린다. 가짜를 다 없애거나 때가 되면 끝난다.
fn trick(b: &mut Boss, a: &mut Arena, prey: Vec3) -> bool {
    if b.level < 2 {
        b.face(prey);
    } else {
        // 가짜처럼 화면 쪽만 봐서 몸을 돌린 쪽으로 들키지 않는다.
        b.facing = front(b);
    }
    let (count, long) = SHUFFLES[b.level as usize - 1];
    let every = long + 10;
    let since = b.ticks.saturating_sub(SHOW);
    let (k, s) = (since / every, since % every);
    let swap = b.ticks > SHOW && k < count && (1..=long).contains(&s);
    let rise = if swap { (s as f32 / long as f32 * PI).sin() * 2.8 } else { 0.0 };
    let double = |p: &&mut Prop| p.kind == PropKind::Double;
    if swap && s == 1 {
        // 짝은 처음에 한 번만 고른다. 도중에 맞거나 가짜가 터지거나 싸우던 사람이 쓰러져도 바뀌지 않는다.
        let live = a.props.iter().filter(|p| p.kind == PropKind::Double && p.hp > 0.0).count().max(1);
        let pick = (k + b.hp as u32) as usize % live;
        a.props.iter_mut().filter(double).for_each(|p| p.down = 0);
        a.props.iter_mut().filter(double).filter(|p| p.hp > 0.0).skip(pick).take(1).for_each(|p| p.down = TRICK_LIFE);
    }
    b.pos.y = b.home.y;
    for p in a.props.iter_mut().filter(double) {
        p.vel = Vec3::ZERO;
        if swap && p.down > 0 {
            // 머리 위로 떠올라 서로의 둘레를 반 바퀴 돈다.
            let middle = (p.pos + b.pos).with_y(0.0) / 2.0;
            let turn = Quat::from_rotation_y(PI / long as f32);
            let to = middle + turn * (p.pos.with_y(0.0) - middle);
            p.vel = (to.with_y(b.home.y + rise) - p.pos) / DT;
            b.pos = (middle + turn * (b.pos.with_y(0.0) - middle)).with_y(b.home.y + rise);
        }
    }
    let doubles = a.count(PropKind::Double);
    let calm = settled(b);
    if calm.is_some_and(|t| t % 90 == 70) {
        // 진짜의 꽃잎은 양쪽에서 휘어 와 만난다.
        [1.0, -1.0].into_iter().for_each(|side| curl(a, b.pos, prey, side));
    }
    if b.level == 3 && calm.is_some_and(|t| t % 90 == 30) {
        // 센 속임수에서는 가짜도 머리 위에 한 장을 띄웠다가 진짜와 함께 내리꽂는다.
        let fakes: Vec<Vec3> = a.props.iter().filter(|p| p.kind == PropKind::Double && p.hp > 0.0).map(|p| p.pos).collect();
        fakes.into_iter().for_each(|at| hover(a, at.with_y(ground(b) + 4.2), 40));
    }
    let done = calm.is_some_and(|t| t > 280) || b.ticks > SHOW && doubles == 0;
    if done {
        a.props.iter_mut().filter(|p| p.kind == PropKind::Double).for_each(|p| p.life = 0);
    }
    done
}

/// 날아올라 양쪽을 오가며 물결을 보낸다. 다 추거나 맞아 떨어질 때까지다.
fn waltz(b: &mut Boss, a: &mut Arena) -> bool {
    let (long, passes, ..) = PASS[b.level as usize - 1];
    if b.ticks == 20 {
        b.fly(GRIP[b.level as usize - 1]);
    }
    let spin = b.ticks as f32 * 0.2;
    b.facing = Vec3::new(spin.cos(), 0.0, spin.sin());
    let pass = (b.ticks.saturating_sub(30) / long).min(passes - 1);
    let goal = b.home + Vec3::new(0.0, WALTZ.1 + (b.ticks as f32 * 0.07).sin() * 0.2, side(b, pass) * WALTZ.0);
    b.pos.y += (goal.y - b.pos.y) * 0.08;
    b.pos = b.pos.move_towards(goal.with_y(b.pos.y), 0.24);
    if let Some((at, vel, half, near)) = sweep(b)
        && near >= 1.0
    {
        a.wave(at, vel, half);
        if let Some(h) = a.hazards.last_mut() {
            (h.pos.y, h.prev_pos.y) = (at.y, at.y);
        }
    }
    let done = b.ticks > 30 + long * passes;
    if done {
        b.fly(0.0);
    }
    done
}

/// 자리를 옮길 때마다 단계의 동작을 차례로 쓴다. 앞에서 만든 것이 남아 다음 동작과 겹친다.
pub(crate) fn attack(b: &mut Boss, a: &mut Arena) {
    let prey = a.nearest(b.pos);
    land(a);
    glow(b, a);
    let burst: Vec<Vec3> = a.props.iter().filter(|p| p.kind == PropKind::Double && p.hp <= 0.0 && p.ticks + 1 == p.life).map(|p| p.pos).collect();
    for at in burst {
        let to = a.nearest(at);
        fan(a, at.with_y(ground(b) + 0.9), to, 4, 7.0);
    }
    for l in b.layers() {
        if cast(b, a, l.act, l.level, l.ticks) {
            b.over.retain(|o| o.act != l.act);
        }
    }
    // 마른 홀에서 모두 발코니를 내려갔으면 하던 것을 그만두고 따라 내려간다.
    let below = b.phase < ballroom::FLOOD.start || b.phase >= ballroom::FLOOD.end;
    if below && ground(b) > 1.0 && b.act != act::VANISH && b.dazed == 0 && a.prey.iter().all(|p| p.y < 2.0) {
        b.over.clear();
        b.fly(0.0);
        b.act(act::VANISH);
    }
    let done = match b.act {
        act::VANISH => {
            b.face(prey);
            let gone = blink(b);
            if a.stage.flows() {
                // 물이 다 차거나 빠질 때까지 숨어 기다린다.
                b.ticks = b.ticks.min(20);
            }
            if b.ticks == 1 || a.stage.flows() {
                lead(b, a, prey);
            }
            if b.ticks == 1 {
                // 비틀거려 속임수가 끊겨도 가짜가 남아 다음 자리와 겹치지 않게 한다.
                a.props.iter_mut().filter(|p| p.kind == PropKind::Double).for_each(|p| p.life = 0);
            }
            if b.ticks < gone {
                // 사라지는 동안 단계가 바뀌면 알린 자리와 나타날 자리가 달라진다.
                b.shield = b.shield.max(2);
            }
            if b.phase == ballroom::FLOOD.end && b.beat == 0 && b.ticks == 21 {
                // 떨어진 샹들리에의 수정이 바닥에 박혀 기둥이 된다.
                (0..4).for_each(|n| a.rock(CENTER + Quat::from_rotation_y(n as f32 * PI / 2.0 + 0.5) * Vec3::X * 5.0, SEED, 40));
            }
            if b.ticks == gone {
                let mut spots = spots(b);
                // 차례가 정해져 있으면 두 번째 싸움부터는 보지 않고도 안다.
                b.pos = spots.swap_remove((b.hp * 7.0) as usize % spots.len());
                // 사이를 가로지르지 않고 새 자리에서 피어난다.
                b.prev_pos = b.pos;
                for at in spots {
                    // 남은 체력이 같아야 화난 얼굴까지 닮는다.
                    a.prop(PropKind::Double, at, 1.2, b.hp / b.max, TRICK_LIFE);
                }
            }
            if b.ticks > gone + 25 {
                b.begin(beats(b));
            }
            false
        }
        act::DANCE => waltz(b, a),
        act::TRICK => trick(b, a, prey),
        act::CAROUSEL => carousel(b, a, prey),
        act => {
            b.face(prey);
            cast(b, a, act, b.level, b.ticks)
        }
    };
    // 단계가 바뀌면 하던 것을 접고 새 동작부터 보인다. 날고 있으면 떨어뜨릴 때까지 기다려 준다.
    let stale = b.beat == 0 && !matches!(b.act, act::VANISH | act::DANCE);
    if stale {
        b.over.clear();
        a.hazards.retain(|h| h.kind != HazardKind::Beam);
    }
    // 겹친 것이 다 끝나야 자리를 옮긴다.
    if stale || done && b.over.is_empty() {
        b.act(act::VANISH);
    }
    // 높은 데서 끝났으면 그대로 사라져 밑에 선 사람을 덮치지 않는다.
    if !matches!(b.act, act::DANCE | act::TRICK) && !(b.act == act::VANISH && b.ticks < blink(b) && b.pos.y > b.home.y + 0.5) {
        let high = b.home.y + (b.ticks as f32 * 0.07).sin() * 0.15 + if b.act == act::RAIN { 1.0 } else { 0.0 };
        b.pos.y += (high - b.pos.y) * 0.1;
    }
}

/// 물건을 건드렸을 때. 건드린 사람이 다치면 `true`.
pub(crate) fn touch(b: &mut Boss, a: &mut Arena, n: usize, how: Touch, who: usize) -> bool {
    let solo = a.solo;
    let p = &mut a.props[n];
    let body = matches!(how, Touch::Dash | Touch::Hook | Touch::Pound);
    match (p.kind, how) {
        (PropKind::Pillar, Touch::Dash | Touch::Pound) => p.flung = Some(SHARDS),
        (PropKind::Pillar, Touch::Bubble(_, element)) => {
            p.hp -= if element == Some(Element::Fire) { PILLAR_HP } else { 1.0 };
            if p.hp <= 0.0 {
                p.life = 0;
            }
        }
        (PropKind::Double, _) if p.hp > 0.0 => (p.hp, p.life) = (0.0, p.ticks + SWELL),
        (PropKind::Mirror, _) if body || matches!(how, Touch::Bubble(..)) && p.down == 0 => {
            p.hp -= if body { MIRROR_HP } else { 1.0 };
            if p.hp <= 0.0 {
                (p.hp, p.down) = (MIRROR_HP, if solo { MIRROR_STOP_SOLO } else { MIRROR_STOP });
            }
            a.unlock(b, MIRROR_DAZE);
        }
        (PropKind::Bud, _) => match p.holds {
            // 물린 사람이 미리 불어 둔 방울로는 열리지 않는다.
            Some(held) => {
                if held != who && (body || matches!(how, Touch::Bubble(..))) {
                    p.life = 0;
                }
            }
            None if !body && p.ticks >= BITE => {
                // 혼자면 구해 줄 사람이 없어 곧 저절로 열린다.
                (p.holds, p.life) = (Some(who), p.ticks + if solo { HOLD_SOLO } else { HOLD });
                p.hp = if solo { 0.0 } else { 1.0 };
            }
            _ => {}
        },
        _ => {}
    }
    false
}

/// 자동 입력이 싸우며 풀 장치. 갈 자리와, 그쪽으로 쏘기만 하면 되는지.
pub(crate) fn aid(w: &World, i: usize, boss: &Boss) -> Option<(Vec3, bool)> {
    let (p, floor) = (w.players[i].as_ref()?, w.level.floor.as_ref()?);
    let of = |kind| floor.props.iter().filter(move |q| q.kind == kind);
    if let Some(bud) = of(PropKind::Bud).find(|q| q.holds.is_some_and(|held| held != i)) {
        return Some((bud.pos, true));
    }
    let away = |q: &Prop| (p.pos - q.pos).with_y(0.0);
    if boss.kind == Place::Crystal {
        // 겨누는 광선은 기둥 뒤에서 받고, 곧 켜질 빛에서는 비킨다.
        let aimed = floor.hazards.iter().find(|h| h.size == AIMED);
        if let Some(pillar) = of(PropKind::Pillar).find(|q| aimed.is_some() && q.flung.is_none() && (q.pos - boss.pos).with_y(0.0).length() > 2.5) {
            return Some((pillar.pos + (pillar.pos - boss.pos).with_y(0.0).normalize_or(Vec3::Z) * 2.2, false));
        }
        // 골렘이 피어날 자리에서도 물러난다.
        let bloom = if boss.act == act::VANISH && boss.ticks < blink(boss) { spots(boss) } else { vec![] };
        if let Some(at) = bloom.into_iter().find(|&at| (p.pos - at).with_y(0.0).length() < 3.5) {
            return Some((p.pos + (p.pos - at).with_y(0.0).normalize_or(Vec3::Z) * 3.0, false));
        }
        let near = floor.hazards.iter().filter(|h| h.kind == HazardKind::Beam && h.turn == 0.0 && h.ticks < h.life).map(|h| (h.gap(p.pos).with_y(0.0), h.size + 0.9));
        if let Some((gap, _)) = near.filter(|(gap, wide)| gap.length() < *wide).min_by(|a, b| a.0.length().total_cmp(&b.0.length())) {
            return Some((p.pos + gap.normalize_or(Vec3::Z) * 2.0, false));
        }
    }
    if let Some(bud) = of(PropKind::Bud).find(|q| q.holds.is_none() && away(q).length() < 2.4) {
        return Some((p.pos + away(bud).normalize_or((boss.home - p.pos).with_y(0.0).normalize_or(Vec3::Z)) * 3.0, false));
    }
    // 둘이면 하나씩 맡고, 혼자면 가까운 것부터 멈춘다.
    let far = |q: &Prop| if w.solo() { away(q).length() } else if (q.pos.x > boss.home.x) == (i == 1) { 0.0 } else { 100.0 };
    let mirror = of(PropKind::Mirror).min_by(|a, b| (a.down > 0, far(a)).partial_cmp(&(b.down > 0, far(b))).unwrap())?;
    (mirror.down == 0).then_some((mirror.pos, true))
}

/// 지금 해야 할 일. 화면 아래에 뜬다.
pub(crate) fn hint(b: &Boss, props: &[Prop]) -> Option<&'static str> {
    let any = |kind, is: fn(&Prop) -> bool| props.iter().any(|p| p.kind == kind && is(p));
    let held = |p: &&Prop| p.kind == PropKind::Bud && p.holds.is_some();
    if props.iter().filter(held).count() == 1 && props.iter().any(|p| held(&p) && p.hp > 0.0) {
        Some("수정 덫을 쏴 동료를 구하라")
    } else if any(PropKind::Bud, |p| p.holds.is_some()) {
        Some("물렸다! 곧 저절로 열린다")
    } else if any(PropKind::Bud, |p| p.holds.is_none()) {
        Some("덫이 다물기 전에 비켜라")
    } else if any(PropKind::Mirror, |p| p.down > 0) {
        Some("남은 거울도 어서 멈춰라")
    } else if any(PropKind::Mirror, |_| true) {
        Some("양쪽 끝의 빛나는 거울을 멈춰라")
    } else if b.act == act::TRICK {
        Some(if b.level < 2 { "금빛 뿔이 빛나면 진짜다" } else { "바뀌는 자리를 쫓아 진짜를 쳐라" })
    } else if b.kind == Place::Crystal && b.grip > 0.0 {
        Some("떠오른 골렘을 쏴 떨어뜨려라")
    } else if b.kind == Place::Crystal && b.act == act::BEAM && any(PropKind::Pillar, |p| p.flung.is_none()) {
        Some("기둥 뒤로 가 광선을 꾀어라")
    } else if b.kind == Place::Crystal && b.act == act::CAROUSEL {
        Some(if ground(b) > 1.0 { "물에 들어가 도는 빛을 피해라" } else { "도는 빛을 넘거나 기둥 뒤로" })
    } else if b.kind == Place::Crystal && b.act == act::PRISM {
        Some("빛줄기 사이의 빈칸에 서라")
    } else if b.kind == Place::Crystal && b.act == act::SPEAR {
        Some("창이 솟지 않는 줄로 피해라")
    } else {
        any(PropKind::Pillar, |p| p.flung.is_none()).then_some("수정 기둥을 대시로 깨라")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Input;
    use crate::castle::walk;
    use crate::rpg::FLAME;
    use glam::Vec2;

    const STILL: [Input; 2] = [Input::IDLE; 2];
    /// 싸움을 시작하는 사람이 서는 곳.
    const WEST: Vec3 = Vec3::new(CENTER.x - 21.0, 0.0, 0.0);
    const SOLO_AND_DUO: [&[usize]; 3] = [&[0], &[1], &[0, 1]];

    /// 반짝이 깨어 `act`를 막 시작한 무대. 사람은 문 쪽에 선다.
    fn stage(phase: usize, who: &[usize], act: u32) -> World {
        let mut w = crate::boss::tests::arena(Place::Crystal, phase, who);
        w.step(STILL);
        (0..2).for_each(|i| put(&mut w, i, CENTER + Vec3::new(-21.0, 0.5, 5.0 - i as f32), Vec3::X));
        w.step(STILL);
        let b = golem(&mut w);
        b.phase = phase as u32;
        b.hp = b.max * if phase == 0 { 1.0 } else { b.turns()[phase - 1] };
        b.shield = 0;
        b.act(act);
        b.beat = u32::from(act != act::VANISH);
        if !ballroom::FLOOD.contains(&b.phase) {
            // 앞 단계에서 넘어오며 물 위로 올라가 있던 집을 바닥으로 되돌린다.
            b.home.y = 1.7;
        }
        w
    }

    /// 골렘이 아무것도 하지 않는 한 틱.
    fn idle(w: &mut World, inputs: [Input; 2]) {
        let b = golem(w);
        (b.act, b.ticks) = (act::VANISH, 1);
        w.step(inputs);
    }

    /// 원소 도둑이 세우는 것과 같은 거울 한 쌍으로 지키는 골렘.
    fn mirrored(who: &[usize]) -> World {
        // 거울은 다른 층의 마른 무대에서 쓰이므로 물이 없는 단계에서 본다.
        let mut w = stage(0, who, act::VANISH);
        yard(&mut w, |a| [a.west + 3.0, a.east - 3.0].into_iter().for_each(|x| mirror(a, x)));
        golem(&mut w).guard = true;
        w
    }

    /// 무대에 바로 무언가를 놓는다. 사람은 서쪽에 하나 있는 것으로 친다.
    fn yard(w: &mut World, put: impl FnOnce(&mut Arena)) {
        let floor = w.level.floor_mut();
        put(&mut Arena { prey: vec![WEST + Vec3::Y * 0.5], hazards: &mut floor.hazards, props: &mut floor.props, solo: true, push: Vec3::ZERO, west: ballroom::SPAN[0], east: ballroom::SPAN[1], stage: &floor.stage });
    }

    fn golem(w: &mut World) -> &mut Boss {
        w.level.floor_mut().boss.as_mut().unwrap()
    }

    fn put(w: &mut World, i: usize, pos: Vec3, facing: Vec3) {
        if let Some(p) = &mut w.players[i] {
            (p.pos, p.prev_pos, p.facing, p.vel) = (pos, pos, facing, Vec3::ZERO);
        }
    }

    fn count(w: &World, kind: PropKind) -> usize {
        w.level.floor.as_ref().unwrap().props.iter().filter(|p| p.kind == kind).count()
    }

    fn give(w: &mut World, kind: PropKind, pos: Vec3, size: f32, hp: f32, life: u32) {
        yard(w, |a| a.prop(kind, pos, size, hp, life));
    }

    /// `i`만 누른다.
    fn press(i: usize, input: Input) -> [Input; 2] {
        let mut inputs = STILL;
        inputs[i] = input;
        inputs
    }

    #[test]
    fn rain_leaves_pillars() {
        for who in SOLO_AND_DUO {
            let mut w = stage(0, who, act::RAIN);
            let mut most = 0;
            for _ in 0..300 {
                w.step(STILL);
                most = most.max(count(&w, PropKind::Pillar));
            }
            assert_eq!(most, 2);
            (0..PILLAR_LIFE).for_each(|_| w.step(STILL));
        }
    }

    /// 누구의 대시든 기둥을 깨서 골렘에게 날린다. 불은 한 번에, 다른 방울은 다섯 번에 없앤다.
    #[test]
    fn pillars_shatter_into_the_golem() {
        let at = WEST + Vec3::Y;
        for i in 0..2 {
            let mut w = stage(0, &[i], act::DANCE);
            let hp = golem(&mut w).hp;
            give(&mut w, PropKind::Pillar, at, 1.0, PILLAR_HP, 600);
            put(&mut w, i, at + Vec3::new(-3.0, -0.5, 0.0), Vec3::X);
            w.step(press(i, Input { dash: true, ..Default::default() }));
            (0..70).for_each(|_| w.step(STILL));
            assert!(golem(&mut w).hp <= hp - SHARDS && count(&w, PropKind::Pillar) == 0, "{i}");
        }
        for (element, hits) in [(Some(Element::Fire), 1), (None, 5)] {
            let mut w = stage(0, &[0], act::DANCE);
            give(&mut w, PropKind::Pillar, at, 1.0, PILLAR_HP, 600);
            for n in 0..hits {
                assert_eq!(count(&w, PropKind::Pillar), 1, "{element:?} {n}");
                assert!(w.shoot_prop(at, 0.3, 10.0, element, 0));
                w.step(STILL);
            }
            assert_eq!((count(&w, PropKind::Pillar), golem(&mut w).dazed), (0, 0));
        }
    }

    #[test]
    fn pillars_and_mirrors_cannot_be_walked_through() {
        let mut w = stage(0, &[0], act::DANCE);
        let at = WEST + Vec3::Y;
        give(&mut w, PropKind::Pillar, at, 1.0, PILLAR_HP, 600);
        put(&mut w, 0, at + Vec3::new(-3.0, -0.5, 0.0), Vec3::X);
        for _ in 0..60 {
            w.step(press(0, Input { stick: walk(&w, 0, at), ..Default::default() }));
            assert!((w.players[0].as_ref().unwrap().pos - at).with_y(0.0).length() > 1.0);
        }
    }

    /// 가짜를 겨눠 쏘면 가짜에 맞고, 부풀 틈을 준 뒤 꽃잎을 뿌린다.
    #[test]
    fn a_shot_fake_swells_and_then_bursts() {
        for who in SOLO_AND_DUO {
            for weapon in [0, FLAME] {
                let i = who[0];
                let mut w = stage(3, who, act::VANISH);
                w.party.own(weapon);
                w.heroes[i].weapon = weapon;
                while golem(&mut w).act != act::TRICK {
                    w.step(STILL);
                }
                assert_eq!(count(&w, PropKind::Double), 2);
                let fake = w.level.floor_mut().props[0].pos;
                assert!(fake.distance(golem(&mut w).pos) > 4.0);
                let hp = golem(&mut w).hp;
                let (way, low) = (front(golem(&mut w)), ground(golem(&mut w)));
                put(&mut w, i, (fake + way * 4.0).with_y(low + 0.5), -way);
                w.step(press(i, Input { attack: true, ..Default::default() }));
                let swells = |w: &World| w.level.floor.as_ref().unwrap().props.iter().any(|p| p.hp <= 0.0);
                (0..30).take_while(|_| !swells(&w)).count();
                (0..30).for_each(|_| if !swells(&w) { w.step(STILL) });
                assert!(swells(&w) && golem(&mut w).hp == hp, "{who:?} {weapon}");
                let orbs = |w: &World| w.level.floor.as_ref().unwrap().hazards.iter().filter(|h| h.pos.distance(fake.with_y(low + 0.9)) < 0.5).count();
                let warned = (0..90).take_while(|_| { w.step(STILL); orbs(&w) == 0 }).count();
                assert!((30..90).contains(&warned), "{warned}");
                assert_eq!((orbs(&w), count(&w, PropKind::Double)), (4, 1));
            }
        }
    }

    /// 두 거울이 함께 멈춰야 보호가 풀린다. 혼자면 기다려 주는 시간이 길다.
    #[test]
    fn both_mirrors_break_the_guard() {
        for (who, late, broken) in [(&[0][..], 700, true), (&[1], 700, true), (&[0], 730, false), (&[0, 1], 170, true), (&[0, 1], 190, false)] {
            let mut w = mirrored(who);
            let first = who[0];
            w.touch(0, Touch::Dash, first);
            for _ in 0..late {
                // 이 시험은 시간만 본다.
                w.heroes.iter_mut().for_each(|h| h.hp = 100.0);
                idle(&mut w, STILL);
            }
            let n = w.level.floor_mut().props.iter().position(|p| p.kind == PropKind::Mirror && p.pos.x > 173.0).unwrap();
            w.touch(n, Touch::Hook, who[who.len() - 1]);
            assert_eq!((golem(&mut w).guard, golem(&mut w).dazed > 200), (!broken, broken), "{who:?} {late}");
        }
    }

    /// 대시, 갈고리, 다섯 방울로 멈추고, 아무도 풀지 않아도 거울은 언젠가 사라진다.
    #[test]
    fn mirrors_stop_by_dash_hook_or_bubbles_and_fade_by_themselves() {
        for i in 0..2 {
            for (from, input) in [(3.0, Input { dash: true, ..Default::default() }), (8.0, Input { special: true, ..Default::default() }), (8.0, Input { attack: true, ..Default::default() })] {
                let mut w = mirrored(&[i]);
                put(&mut w, i, Vec3::new(153.0 + from, 0.5, 0.0), Vec3::NEG_X);
                let stopped = |w: &World| w.level.floor.as_ref().unwrap().props.iter().any(|p| p.down > 0);
                let took = (0..110).take_while(|_| { idle(&mut w, press(i, input)); !stopped(&w) }).count();
                assert!(took < 110, "{i} {input:?}");
            }
        }
        let mut w = mirrored(&[0]);
        for _ in 0..MIRROR_LIFE + 5 {
            w.heroes[0].hp = 100.0;
            idle(&mut w, STILL);
        }
        assert_eq!(count(&w, PropKind::Mirror), 0);
    }

    /// 물 때까지 1초가 있어 걸어서 피하고, 물리면 동료가 바로 구하거나 저절로 열린다. 물린 동안에는 다치지 않는다.
    #[test]
    fn buds_can_be_dodged_and_always_let_go() {
        let here = Vec3::new(166.0, 0.5, 4.0);
        let held = |w: &World| w.level.floor.as_ref().unwrap().props.iter().any(|p| p.holds.is_some());
        for (who, longest) in [(&[0][..], HOLD_SOLO), (&[1], HOLD_SOLO), (&[0, 1], HOLD)] {
            let i = who[0];
            for flee in [true, false] {
                let mut w = stage(6, who, act::VANISH);
                put(&mut w, 1, Vec3::new(180.0, 0.5, 5.0), Vec3::X);
                put(&mut w, i, here, Vec3::X);
                give(&mut w, PropKind::Bud, here, 0.9, 1.0, WILT);
                let mut time = 0;
                for t in 0..300 {
                    w.level.floor_mut().hazards.clear();
                    let shut = held(&w);
                    if shut {
                        // 물린 사람 위로 고리가 지나가게 한다.
                        let hp = w.heroes[i].hp;
                        yard(&mut w, |a| a.ring(here.with_y(0.0), 8.0));
                        idle(&mut w, STILL);
                        assert_eq!(w.heroes[i].hp, hp);
                        time += 1;
                    } else {
                        // 알아차리는 데 0.3초를 준다.
                        let go = if flee && t > 18 { walk(&w, i, here - Vec3::Z * 5.0) } else { Vec2::ZERO };
                        idle(&mut w, press(i, Input { stick: go, ..Default::default() }));
                    }
                }
                assert_eq!(time > 0, !flee, "{who:?}");
                assert!(time <= longest + 1, "{who:?} {time}");
            }
        }
        // 동료의 방울은 놓아주고, 물린 사람의 방울은 듣지 않는다.
        for (friend, free) in [(1, true), (0, false)] {
            for how in [Touch::Dash, Touch::Bubble(10.0, None)] {
                let mut w = stage(6, &[0, 1], act::VANISH);
                give(&mut w, PropKind::Bud, here, 0.9, 1.0, 300);
                let bud = &mut w.level.floor_mut().props[0];
                bud.ticks = BITE;
                w.touch(0, Touch::Bump, 0);
                assert!(held(&w));
                w.touch(0, how, friend);
                idle(&mut w, STILL);
                assert_eq!(held(&w), !free);
            }
        }
    }

    /// 열 단계가 저마다 정해 둔 첫 동작부터 보이고, 도움말은 화면에 들어간다.
    #[test]
    fn hints_fit_the_screen_and_every_phase_starts_with_its_own_trick() {
        for (phase, beats) in PHASES.iter().enumerate() {
            let mut w = stage(phase, &[0], act::VANISH);
            let mut seen = vec![];
            for _ in 0..1500 {
                put(&mut w, 0, Vec3::new(166.0, 0.5, 5.0), Vec3::X);
                w.heroes[0].hp = 100.0;
                w.step(STILL);
                let floor = w.level.floor_mut();
                let b = floor.boss.as_ref().unwrap();
                assert!(hint(b, &floor.props).is_none_or(|h| h.chars().count() <= 22));
                if b.act != act::VANISH && b.ticks == 1 {
                    let over = b.over.iter().map(|l| (l.act, l.level));
                    seen.push([(b.act, b.level)].into_iter().chain(over).collect::<Vec<_>>());
                }
            }
            // 처음 두 동작은 새로 나온 것부터 차례대로다.
            assert!(seen.len() >= 2 && seen[0] == beats[0] && seen[1] == beats[1], "{phase} {seen:?}");
        }
    }

    #[test]
    fn complexity_follows_the_curve_and_every_phase_is_new() {
        crate::boss::tests::follows_the_curve(&PHASES, weight, 20);
        let opens = |act| matches!(act, act::BEAM | act::DANCE);
        for (n, beats) in PHASES.iter().enumerate() {
            // 격추나 되돌린 광선으로 비틀거린 다음에는 다른 동작이 온다.
            for k in 0..beats.len() {
                assert!(!(opens(beats[k][0].0) && opens(beats[(k + 1) % beats.len()][0].0)), "{n} {k}");
            }
            if let Some(next) = PHASES.get(n + 1) {
                assert!(next[0] != beats[0] && next[1] != beats[1], "{n}");
                assert!(beats.iter().all(|b| *b != next[0]), "{n}");
            }
        }
    }

    /// 물은 바닥에 가만히 선 사람도 발코니 높이까지 띄우고, 연잎과 함께 오르내린다. 마른 홀에서 발코니를 내려가면 골렘도 따라 내려온다.
    #[test]
    fn the_flood_lifts_everyone_and_the_golem_follows_down() {
        let mut w = stage(3, &[0], act::VANISH);
        put(&mut w, 0, WEST + Vec3::Y * RADIUS, Vec3::X);
        for _ in 0..300 {
            w.heroes[0].hp = 100.0;
            w.level.floor_mut().hazards.clear();
            w.step(STILL);
        }
        let stage = &w.level.floor_mut().stage;
        assert_eq!((stage.water, stage.flows()), (Some(ballroom::DEEP), false));
        let raft = stage.rafts[0].block;
        let top = w.level.blocks[raft].center.y + w.level.blocks[raft].half.y;
        assert!((top - ballroom::HIGH).abs() < 1e-3 && w.players[0].as_ref().unwrap().pos.y > ballroom::DEEP - 1.0);
        let mut w = self::stage(0, &[0], act::PETALS);
        golem(&mut w).home.y = ballroom::HIGH + 1.7;
        (0..2).for_each(|_| w.step(STILL));
        assert_eq!((golem(&mut w).act, ground(golem(&mut w))), (act::VANISH, 0.0));
    }

    /// 비틀거린 골렘은 하던 동작을 되풀이하지 않는다. 되풀이하면 끝없이 비틀거리게 할 수 있다.
    #[test]
    fn a_dazed_golem_never_repeats_the_same_act() {
        for (act, by) in [(act::DANCE, 100.0), (act::RAIN, 0.0)] {
            let mut w = stage(3, &[0, 1], act);
            // 사라지면 다음에 싸울 자리로 집이 옮겨 가므로 그 전의 집에 견준다.
            let home = golem(&mut w).home.y;
            while golem(&mut w).dazed == 0 {
                w.step(STILL);
                assert_eq!(golem(&mut w).act, act);
                (0..w.level.floor_mut().props.len()).for_each(|n| w.touch(n, Touch::Dash, n % 2));
                let at = golem(&mut w).pos;
                if golem(&mut w).grip > 0.0 {
                    w.strike_boss(by, None, at);
                }
            }
            let mut low = 0.0;
            while golem(&mut w).dazed > 0 {
                low = golem(&mut w).pos.y;
                w.step(STILL);
                assert!(w.level.floor_mut().hazards.is_empty() && golem(&mut w).over.is_empty());
            }
            assert!((low - home).abs() < 0.4);
            w.step(STILL);
            assert_eq!(golem(&mut w).act, act::VANISH, "{act}");
        }
    }

    /// 겨누는 광선은 켜지기 0.5초 전에 멎고, 기둥 뒤의 사람은 다치지 않으며, 그 기둥이 골렘에게 날아간다.
    #[test]
    fn a_lured_beam_breaks_the_pillar_onto_the_golem() {
        for behind in [true, false] {
            let mut w = stage(0, &[0], act::BEAM);
            golem(&mut w).pos = Vec3::new(173.0, 1.7, 0.0);
            let at = Vec3::new(169.0, 1.0, 0.0);
            give(&mut w, PropKind::Pillar, at, 1.0, PILLAR_HP, 900);
            let me = Vec3::new(166.0, 0.5, if behind { 0.0 } else { 5.0 });
            put(&mut w, 0, me, Vec3::X);
            let (hp, max) = (w.heroes[0].hp, golem(&mut w).hp);
            let mut locked = None;
            for _ in 0..165 {
                w.step(STILL);
                let Some(h) = w.level.floor_mut().hazards.iter().find(|h| h.size == AIMED).cloned() else { continue };
                if h.ticks + LOCK > h.wait {
                    assert_eq!(*locked.get_or_insert(h.way), h.way);
                }
            }
            assert!(locked.is_some());
            // 저절로 줄어드는 체력은 3을 넘지 않는다.
            assert_eq!((hp - w.heroes[0].hp < 5.0, golem(&mut w).hp <= max - SHARDS), (behind, behind));
        }
    }

    /// 날아오른 골렘은 기본 방울을 절반만 맞혀도 다 추기 전에 떨어진다. 스스로 내려오면 격추할 수 없다.
    #[test]
    fn a_dancing_golem_can_be_shot_down_or_lands_by_itself() {
        for level in 1..=3 {
            let mut w = stage(1, &[0], act::DANCE);
            golem(&mut w).level = level;
            for t in 0.. {
                w.step(STILL);
                w.heroes[0].hp = 100.0;
                let b = golem(&mut w);
                let (at, act) = (b.pos, b.act);
                if t > 25 && t % 30 == 0 && act == act::DANCE {
                    w.strike_boss(10.0, None, at);
                }
                if golem(&mut w).dazed > 0 {
                    break;
                }
                assert_eq!(act, act::DANCE, "{level}");
            }
            let mut w = stage(1, &[0], act::DANCE);
            golem(&mut w).level = level;
            while golem(&mut w).act == act::DANCE {
                w.step(STILL);
                w.heroes[0].hp = 100.0;
            }
            assert_eq!((golem(&mut w).grip, golem(&mut w).dazed), (0.0, 0));
        }
    }

    /// 춤추는 도중에 단계가 바뀌어도 물결은 알린 쪽에서 나가고, 다 추고 내려오며 밑에 선 사람을 덮치지 않는다.
    #[test]
    fn a_dance_keeps_its_word_through_a_phase_change() {
        for beat in 1..3 {
            let mut w = stage(1, &[0], act::DANCE);
            golem(&mut w).beat = beat;
            let (mut told, mut waves) = (0.0, 0);
            while golem(&mut w).act == act::DANCE {
                if golem(&mut w).ticks == 120 {
                    golem(&mut w).hp = golem(&mut w).max * 0.8;
                }
                w.step(STILL);
                w.heroes[0].hp = 100.0;
                let b = golem(&mut w).clone();
                if let Some((from, .., near)) = sweep(&b) {
                    // 표시는 처음 알린 자리에서 물결이 나갈 때까지 움직이지 않는다.
                    if near < 0.03 {
                        (told, waves) = (from.x, waves + 1);
                    }
                    assert_eq!(told, from.x);
                }
            }
            assert_eq!((waves, golem(&mut w).phase), (3, 2));
            let under = golem(&mut w).pos.with_y(0.5);
            w.players[0].as_mut().unwrap().invulnerable = 0;
            while golem(&mut w).ticks < blink(golem(&mut w)) - 1 {
                put(&mut w, 0, under, Vec3::X);
                w.step(STILL);
                assert!(w.players[0].as_ref().unwrap().invulnerable == 0);
            }
        }
    }

    /// 나는 중에 수정 기둥에 맞아 떨어진 골렘은 땅에서 다시 격추되지 않는다.
    #[test]
    fn a_grounded_golem_has_nothing_left_to_shoot_down() {
        let mut w = stage(1, &[0], act::DANCE);
        (0..60).for_each(|_| w.step(STILL));
        let at = golem(&mut w).pos;
        give(&mut w, PropKind::Pillar, at, 1.0, PILLAR_HP, 900);
        w.level.floor_mut().props[0].flung = Some(SHARDS);
        (0..3).for_each(|_| w.step(STILL));
        assert!(golem(&mut w).dazed > 0 && golem(&mut w).grip == 0.0);
    }

    /// 겹친 공격에도 걸어서 빠져나갈 길이 있다. 물에 잠긴 단계에서는 자맥질하지 않고 물 위에서만 피한다.
    #[test]
    fn overlaps_always_leave_a_way_out() {
        crate::boss::tests::leaves_a_way_out(Place::Crystal, |_| false);
    }

    /// 어느 동작이든, 어디 서 있든 위험이 닿기 0.5초 전에는 알 수 있다. 꽃잎은 골렘 곁에서 나므로 따로 본다.
    #[test]
    fn every_light_and_spear_warns_first_and_leaves_room() {
        for level in 1..=3 {
            for act in [act::BEAM, act::PRISM, act::SPEAR, act::CAROUSEL] {
                let mut w = stage(8, &[0], act);
                golem(&mut w).level = level;
                golem(&mut w).pos = Vec3::new(173.0, 1.7, -0.5);
                let mut drawn = 0;
                while golem(&mut w).act == act {
                    w.step(STILL);
                    w.heroes[0].hp = 100.0;
                    let me = w.players[0].as_ref().unwrap().pos;
                    let floor = w.level.floor_mut();
                    drawn = drawn.max(floor.hazards.len());
                    let beams: Vec<_> = floor.hazards.iter().filter(|h| h.kind == HazardKind::Beam).collect();
                    assert!(beams.iter().all(|h| h.wait >= 50));
                    if act == act::PRISM || act == act::SPEAR {
                        // 켜질 때까지 뛰지 않고 걸어갈 만한 곳에 빈자리가 있다.
                        let free = (0..16).any(|n| (0..6).any(|far| {
                            let at = me + Quat::from_rotation_y(n as f32 * TAU / 16.0) * Vec3::X * far as f32 * 0.5;
                            at.z.abs() < 6.3 && at.x > 150.6 && beams.iter().all(|h| h.gap(at).length() > h.size + RADIUS * 0.6)
                        }));
                        assert!(free, "{act} {level} {me}");
                    }
                }
                assert!(drawn >= level as usize, "{act} {level}");
            }
        }
    }

    /// 자리를 바꾸는 도중에 맞거나 사람이 쓰러져도 셋은 여전히 세 자리에 서고, 왕관도 몸을 돌린 쪽도 진짜를 알려 주지 않는다.
    #[test]
    fn the_shell_game_swaps_places_overhead() {
        for level in 2..=3 {
            let mut w = stage(5, &[0], act::VANISH);
            while golem(&mut w).act != act::TRICK {
                w.step(STILL);
                golem(&mut w).beat = 1;
            }
            golem(&mut w).level = level;
            let places = |w: &mut World| {
                let mut all: Vec<Vec3> = w.level.floor_mut().props.iter().filter(|p| p.kind == PropKind::Double).map(|p| p.pos).collect();
                all.push(golem(w).pos);
                all.sort_by(|a, b| a.z.total_cmp(&b.z));
                all
            };
            let (first, from) = (places(&mut w), golem(&mut w).pos);
            assert_eq!(first.len(), 3);
            let (count, long) = SHUFFLES[level as usize - 1];
            let (mut high, mut far) = (0.0_f32, 0.0_f32);
            while golem(&mut w).ticks < SHOW + count * (long + 10) {
                w.step(STILL);
                w.heroes[0].hp = 100.0;
                w.level.floor_mut().hazards.clear();
                assert_eq!(tell(golem(&mut w)), golem(&mut w).ticks < SHOW);
                let b = golem(&mut w);
                assert_eq!(b.facing, front(b));
                let (at, ticks) = (golem(&mut w).pos, golem(&mut w).ticks);
                if ticks.is_multiple_of(13) {
                    w.strike_boss(3.0, None, at);
                }
                if ticks == SHOW + long / 2 {
                    // 아무도 없는 동안에는 가짜도 함께 멈춘다.
                    let me = w.players[0].take();
                    (0..60).for_each(|_| w.step(STILL));
                    w.players[0] = me;
                }
                high = high.max(golem(&mut w).pos.y);
                far = far.max(golem(&mut w).pos.with_y(0.0).distance(from.with_y(0.0)));
            }
            let last = places(&mut w);
            assert!(high > 4.0 && far > 4.0, "{high} {far}");
            assert!(first.iter().zip(&last).all(|(a, b)| a.with_y(0.0).distance(b.with_y(0.0)) < 0.2), "{first:?} {last:?}");
        }
    }

    /// 나타나자마자 비틀거려 다시 사라져도 가짜가 늘거나 진짜와 겹치지 않는다.
    #[test]
    fn fakes_never_pile_up() {
        for shift in 0..12 {
            let mut w = stage(3, &[0], act::VANISH);
            while count(&w, PropKind::Double) == 0 {
                w.step(STILL);
            }
            golem(&mut w).hp -= shift as f32;
            golem(&mut w).daze(70);
            for _ in 0..240 {
                w.step(STILL);
                let at = golem(&mut w).pos;
                let trick = golem(&mut w).act == act::TRICK;
                assert!(count(&w, PropKind::Double) <= 2);
                assert!(!trick || w.level.floor_mut().props.iter().all(|p| p.pos.distance(at) > 3.0), "{shift}");
            }
        }
    }

    /// 물린 사람 밑에는 새 덫이 돋지 않아, 풀려나 달아나면 다시 물리지 않는다.
    #[test]
    fn one_bite_never_becomes_a_chain() {
        for who in SOLO_AND_DUO {
            for dir in 0..8 {
                let mut w = stage(6, who, act::BUDS);
                put(&mut w, 1, Vec3::new(170.0, 0.5, 4.0), Vec3::X);
                put(&mut w, who[0], Vec3::new(167.0, 0.5, 0.0), Vec3::X);
                let (mut bites, mut was) = (0, false);
                // 다음 덫이 새로 물 수 있는 때(239틱) 앞까지만 본다.
                for _ in 0..230 {
                    let held = w.level.floor_mut().props.iter().any(|p| p.holds == Some(who[0]));
                    bites += u32::from(held && !was);
                    was = held;
                    let turn = dir as f32 * TAU / 8.0;
                    let stick = if bites > 0 { Vec2::new(turn.cos(), turn.sin()) } else { Vec2::ZERO };
                    w.level.floor_mut().hazards.clear();
                    w.step(press(who[0], Input { stick, ..Default::default() }));
                    let floor = w.level.floor.as_ref().unwrap();
                    let me = w.players[who[0]].as_ref().unwrap().pos;
                    assert!(!held || !floor.props.iter().any(|p| p.kind == PropKind::Bud && p.holds.is_none() && p.pos.distance(me) < 1.4));
                }
                assert_eq!(bites, 1, "{who:?} {dir}");
            }
        }
    }

    /// 덫은 곁의 동료가 아니라 물린 사람을 감싸고, 나갔다 들어온 사람은 놓아준다.
    #[test]
    fn a_bud_wraps_the_one_it_holds() {
        let at = Vec3::new(175.0, 0.5, 4.0);
        let mut w = stage(6, &[0, 1], act::VANISH);
        put(&mut w, 1, at + Vec3::X * 1.2, Vec3::X);
        put(&mut w, 0, at, Vec3::X);
        give(&mut w, PropKind::Bud, at, 0.9, 1.0, 300);
        w.level.floor_mut().props[0].ticks = BITE;
        w.touch(0, Touch::Bump, 1);
        idle(&mut w, STILL);
        let bud = w.level.floor_mut().props[0].clone();
        assert!(bud.holds == Some(1) && bud.pos.distance(w.players[1].as_ref().unwrap().pos) < 0.1, "{bud:?}");
        w.leave(1);
        // 넓은 층에서는 동료 곁으로 들어오므로 동료를 먼 자리에 둔다.
        w.players[0].as_mut().unwrap().safe = at - Vec3::X * 6.0;
        w.join(1);
        (0..2).for_each(|_| idle(&mut w, STILL));
        assert_eq!(count(&w, PropKind::Bud), 0);
    }

    /// 꽃잎은 어느 쪽으로 휘어도 가만히 선 사람에게 닿는다.
    #[test]
    fn curling_petals_bend_towards_whoever_stands_still() {
        for (far, side) in [4.0, 6.0, 8.0].into_iter().flat_map(|far| [(far, 1.0), (far, -1.0)]) {
            let mut w = stage(0, &[0], act::VANISH);
            let from = Vec3::new(173.0, 1.7, 0.0);
            let at = Vec3::new(173.0 - far, 0.5, 0.0);
            yard(&mut w, |a| curl(a, from, at, side));
            let mut h = w.level.floor_mut().hazards.remove(0);
            let hit = (0..120).any(|_| {
                h.vel = Quat::from_rotation_y(h.turn * DT) * h.vel;
                h.pos += h.vel * DT;
                h.touches(at)
            });
            assert!(hit, "{far} {side}");
        }
    }
}
