//! 너새의 싸움. 팔랑의 언덕과 동작에 규칙 하나를 얹는다: 너새를 흔들면 손에 쥔 그물 줄이 늘어지고, 늘어진 줄은 바람을 타고 올라가 끊는다.
//!
//! 줄의 상태는 물건 목록의 매듭(`PropKind::Plate`)이 전부다. 없으면 팽팽하고, `hp`가 0이면 끊긴 줄이다.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use glam::{Quat, Vec3};

use super::hill::{self, DECK, DECKS, DRAFT, LOST, spot};
use super::{BALE_HP, BODY, GLIDE, HIGH, LAST_SEED, act, fly};
use crate::arena::Stage;
use crate::boss::{Arena, Beat, Boss, HazardKind, Prop, PropKind, Touch};
use crate::castle::{Floor, Place};
use crate::crystal::{BITE, WILT};
use crate::level::{Level, Look};
use crate::rooms::Bot;
use crate::roof::SPANS;
use crate::rpg::Event;
use crate::{DT, Input, World};

/// 무대가 놓이는 방과 그 번호.
pub const SPAN: [f32; 2] = SPANS[ROOM];
pub const ROOM: usize = 5;
/// 탑 속의 계단을 다 올라 나오는 자리. 바깥 지붕의 서쪽 끝이다.
pub(crate) const START: Vec3 = Vec3::new(SPAN[0] + 4.6, 0.0, 0.0);
/// 문턱에서 걸어 올라오는 거리와, 맨 위 디딤돌이 있는 자리, 디딤돌의 기울기. `ridge.py`의 `stair`와 같아야 한다.
pub(crate) const RISE: f32 = 4.2;
const STEP: [f32; 2] = [SPAN[0] + 3.4, 0.62];
/// 가운데에 선 권양대의 돌 밑동의 높이. 그 위의 틀은 속이 트였다.
pub const DRUM: f32 = 1.7;

/// 떨어지는 뭉치와 거기서 남는 더미, 낱장의 크기. 그림도 이것으로 가려낸다.
pub const HEAP: f32 = 1.11;
pub const STACK: f32 = 0.95;
pub const TILE: f32 = 0.88;
pub(crate) const STACK_HP: f32 = BALE_HP;

/// 줄이 지나는 바퀴의 높이와, 난간 밖까지 뻗은 팔 끝의 거리와 높이.
pub const WHEEL: f32 = 13.4;
pub const ARM: [f32; 2] = [26.2, 12.5];
/// 처진 줄의 높이와, 몸이 닿아 끊기는 매듭의 크기.
pub const SLACK: f32 = 7.4;
pub const KNOT: f32 = 0.9;
/// 줄이 늘어져 있는 틱. 혼자면 더미를 보낸 사람이 바람기둥까지 가야 한다.
const SAG: u32 = 300;
const SOLO_SAG: u32 = 480;
/// 줄이 끊겨 나동그라져 있는 틱. 일어나면 끊긴 줄을 다시 건다.
pub const CUT: u32 = 200;
/// 줄이 끊겨 나동그라졌음을 알리는 `Boss::level`. 이 싸움의 동작은 2까지만 쓴다.
pub const FELL: u32 = 3;
/// 줄이 다 처지는 틱과, 다시 팽팽해지는 틱. 이때는 아직 높아서 끊기지 않는다.
pub const FALL: u32 = 14;
pub const TIGHTEN: u32 = 20;
/// 바람 부채의 날개가 내려앉는 쪽(라디안). 돌단의 다리와 바람기둥을 비킨 틈이고, 탑에 접혀 서도 서로 겹치지 않는다.
const SAILS: [f32; 4] = [-0.6, 0.5, 2.05, 4.15];
/// 팔랑의 씨앗보다 기와가 손을 늦게 떠나는 틱. 그림자가 생겨 떨어질 때까지는 같다.
pub(crate) const LATE: u32 = 12;
/// 자동 입력이 더미를 쏘러 가는 거리.
const NEAR: f32 = 9.0;

/// 보쌈: 사람의 바깥쪽에 서서 기와 더미를 매단 그물을 던지고, 걸린 사람을 제 쪽으로 끌어당긴다. 다치게 하지는 않는다.
pub const BUNDLE: u32 = 10;
/// 던진 그물의 크기. 수정 덫과 이것으로 가려낸다.
pub const NET: f32 = 1.25;
/// 겨눔이 굳고 바닥에 자리가 보이는 틱과, 그물이 손을 떠나는 틱. 그물은 `AIM + BITE`에 다문다.
pub const AIM: u32 = 40;
pub const THROW: u32 = 64;
/// 걸린 사람을 붙들고 있는 틱. 혼자면 구해 줄 짝이 없어 짧다.
const HAUL: u32 = 150;
const HAUL_SOLO: u32 = 96;
/// 뛰기를 한 번 누를 때마다 헐거워지는 틱.
const WRIGGLE: u32 = 10;
/// 끌어당기는 빠르기. 땅에서는 끌리느라 이보다 느리다.
const PULL: f32 = 3.0;
/// 매단 더미가 그물의 가운데에서 옆으로 떨어진 거리.
const AWAY: f32 = 1.9;
/// 열린 그물을 손으로 걷어 들이는 틱.
pub const FURL: u32 = 14;
/// 끌려온 사람과 너새의 사이. 부딪치기 전에 멈춘다.
const REACH: f32 = 3.0;

/// 단계의 새 동작이 여기까지 가면 무엇을 하는지 다 보인 것이다. 바람이 불고 있고, 낮게 달려오고 있다. 그물은 다물면 보인 것이다.
const SHOWN: u32 = 120;

/// 단계마다 처음 보는 동작이 먼저 나온다. 6단계부터는 바깥 지붕이 없어서 큰 그물 위로 끌어낸다.
pub(crate) const PHASES: [&[Beat]; 10] = [
    &[&[(act::SEEDS, 1)]],
    &[&[(BUNDLE, 1)]],
    &[&[(act::SWOOP, 1)]],
    &[&[(act::BOMBER, 1)], &[(BUNDLE, 1)]],
    &[&[(act::GALE, 1)], &[(act::BOMBER, 1)]],
    &[&[(BUNDLE, 2)], &[(act::SWOOP, 2)]],
    &[&[(act::BOMBER, 1), (act::SEEDS, 1)], &[(BUNDLE, 2)]],
    &[&[(act::GALE, 1), (act::SEEDS, 2)], &[(act::BOMBER, 2)]],
    &[&[(act::SWOOP, 2), (act::SEEDS, 2)], &[(BUNDLE, 2)]],
    &[&[(act::ACE, 1), (act::SEEDS, 1)], &[(BUNDLE, 2)], &[(act::GALE, 2)]],
];

pub fn level() -> Level {
    Level::of(Place::Roof)
}

/// 층의 마지막 방으로 무대를 놓는다. 앞의 방들이 놓은 것은 건드리지 않는다.
pub(crate) fn build(l: &mut Level) {
    let (blocks, anchors, fruits, reveals) = (l.blocks.len(), l.anchors.len(), l.fruits.len(), l.floor_mut().reveals.len());
    hill::build(l, SPAN[0], BODY);
    l.casting(ROOM);
    l.anchors.truncate(anchors);
    l.fruits.truncate(fruits);
    // `Roof`에서는 반높이가 25를 넘는 보이지 않는 벽이 카메라를 막는다.
    for b in l.blocks[blocks..].iter_mut().filter(|b| b.look == Look::Unseen && b.half.y > 25.0) {
        (b.half.y, b.center.y) = (24.0, 18.0);
    }
    let floor = l.floor_mut();
    floor.reveals.truncate(reveals);
    // 켤 것이 없는 무리라 늘 켜져 있다. 이기고 등롱의 상을 읽으면 층이 끝난다.
    floor.last = Some(usize::MAX);
    // 이긴 뒤에도 바깥 지붕은 되살아나지 않는다.
    floor.stage.rest = 9;
    // 부벽의 다리가 땅까지 내려가므로 날개는 돌지 않고 틈에 내려앉는다.
    for (n, p) in floor.stage.pieces.iter_mut().filter(|p| p.phases.start > 0).enumerate() {
        (p.turn, p.angle) = (0.0, SAILS[n] - n as f32 * FRAC_PI_2);
    }
    if let Some(b) = &mut floor.boss {
        b.kind = Place::Roof;
    }
}

/// 사람들이 너새의 무대에 있는지. 앞의 다섯 방에서는 너새가 잠들어 있고 방의 장치가 돈다.
pub fn here(w: &World) -> bool {
    w.place() == Place::Roof && w.room() == Some(ROOM)
}

/// 층계의 `p`에 선 발이 지붕보다 낮은 만큼.
pub(crate) fn below(p: Vec3) -> f32 {
    (STEP[0] - p.x).max(0.0) * STEP[1]
}

/// 바람기둥 셋의 밑동.
pub fn columns(center: Vec3) -> [Vec3; 3] {
    DECKS.map(|turn| center + spot(turn + DRAFT, DECK[0]))
}

/// 팔랑처럼 움직이되 씨앗 대신 기와를 던진다.
pub(crate) fn attack(b: &mut Boss, a: &mut Arena) {
    // 일어났으니 끊긴 줄을 다시 건다.
    a.props.retain(|p| p.kind != PropKind::Plate || p.hp > 0.0);
    drop_nets(a, false);
    if b.beat > 0 && b.act != act::DRIFT && b.ticks > if b.act == BUNDLE { AIM + BITE } else { SHOWN } {
        b.shown = 2;
    }
    if b.act == BUNDLE {
        super::linger(a);
        bundle(b, a);
        return;
    }
    super::attack(b, a);
    for h in a.hazards.iter_mut().filter(|h| h.kind == HazardKind::Rock && h.ticks == 0) {
        h.size = if h.size == LAST_SEED { HEAP } else { TILE };
    }
}

/// 던진 그물인지.
pub fn net(p: &Prop) -> bool {
    p.kind == PropKind::Bud && p.size == NET
}

/// 그물을 던질 때 서는 자리. 사람의 바깥쪽이라 당기면 사람이 지붕 끝으로 끌려온다. 화면에서 사람과 겹치지 않게 `side`(1이나 -1) 쪽으로 비켜선다. 바깥 지붕이 떨어진 뒤에는 큰 그물 위에 떠 있다.
fn stand(center: Vec3, prey: Vec3, side: f32, form: u32) -> Vec3 {
    let around = (prey - center).with_y(0.0).length();
    let far = if form > 0 { hill::CORE + 2.0 } else { (around + 8.0).min(23.0) };
    let turn = hill::toward(prey - center) + side * if form > 0 { 4.0 } else { 7.0 } / far;
    let off = |turn: f32, from: f32| (turn - from + PI).rem_euclid(TAU) - PI;
    // 돌단과 바람기둥에 몸이 묻히지 않고 사람과 겹치지도 않는, 가장 가까운 쪽을 고른다. 내려앉은 날개 위로는 사람을 그물까지 끌지 못한다.
    let clear = |turn: f32| {
        DECKS.iter().all(|&deck| !(-0.36..DRAFT + 0.24).contains(&off(turn, deck))) && (form == 0 || SAILS.iter().all(|&sail| off(turn, sail).abs() > 0.3))
    };
    let spots = (0..25).map(|n: i32| turn + 0.15 * side * (n + 1).div_euclid(2) as f32 * if n % 2 == 0 { -1.0 } else { 1.0 }).filter(|&t| clear(t)).map(|t| center + spot(t, far));
    let near = if form > 0 { 3.9 } else { 5.5 };
    let mut spots = spots.filter(|at| at.distance(prey.with_y(center.y)) > near);
    let first = spots.clone().next();
    // 흔들림이 적은 화면은 늘 북쪽을 보므로, 사람의 바로 남쪽에 서면 등으로 가린다.
    spots.find(|at| (at.z - prey.z) < 0.75 * (at - prey).with_y(0.0).length()).or(first).unwrap_or(center + spot(turn, far))
}

/// 그물에 매단 더미가 떨어지는 바닥. 사람을 끌고 가는 길을 막거나 화면에서 가리지 않게 그물의 옆이다. 그림도 여기에 그려서 남는 더미와 어긋나지 않는다.
pub fn ballast(stage: &Stage, net: Vec3, thrower: Vec3) -> Vec3 {
    let way = (thrower - net).with_y(0.0).normalize_or(Vec3::X) * AWAY;
    // 되도록 북쪽이다. 흔들림이 적은 화면은 남쪽에서 본다.
    let north = 1f32.copysign(way.x);
    let spots = [FRAC_PI_2, -FRAC_PI_2, 2.4, -2.4].map(|turn| stage.land(net + Quat::from_rotation_y(turn * north) * way, 1.5));
    // 지붕의 끝이나 탑에 밀려 그물과 겹치는 쪽은 비킨다.
    let far = |at: &Vec3| (at - net).with_y(0.0).length();
    spots.into_iter().find(|at| far(at) > AWAY - 0.2).unwrap_or(spots[0])
}

/// 세기만큼 거듭 던진다. 그때마다 겨누는 사람이 바뀌고 예고도 처음부터 다시 한다.
fn bundle(b: &mut Boss, a: &mut Arena) {
    b.radius = BODY;
    let center = hill::center(b);
    if b.ticks < AIM {
        b.mark = a.prey[b.nets as usize % a.prey.len()];
    }
    if b.ticks == AIM {
        b.mark = a.stage.land(b.mark, 0.0);
        a.prop(PropKind::Bud, b.mark + Vec3::Y * 0.5, NET, 1.0, WILT);
        b.nets += 1;
    }
    if let Some(n) = a.props.iter().position(|q| net(q) && q.hp > 0.0 && q.ticks == BITE) {
        heap(b, a, a.props[n].pos);
    }
    let form = b.form();
    if let Some(n) = a.props.iter().position(|q| net(q) && q.holds.is_some()) {
        let held = &mut a.props[n];
        let to = (b.pos - held.pos).with_y(0.0);
        held.vel = if to.length() > REACH { to.normalize() * PULL } else { Vec3::ZERO };
        b.facing = -to.normalize_or(-b.facing);
        if form > 0 {
            // 저도 물러나야 사람이 지붕 끝을 넘는다.
            let out = b.pos - center;
            b.pos += out.with_y(0.0).normalize_or_zero() * (hill::CORE + 4.5 - out.with_y(0.0).length()).clamp(0.0, PULL * DT);
        }
    } else if b.ticks < AIM + WILT {
        b.face(b.mark);
        // 가까운 쪽으로 비켜선다. 사람이 움직여도 가던 쪽을 지킨다.
        let side = 1f32.copysign((hill::toward(b.pos - center) - hill::toward(b.mark - center)).sin());
        let goal = stand(center, b.mark, side, form);
        let y = b.home.y + if form > 0 { 1.2 } else { 0.0 };
        let far = (goal - b.pos).with_y(0.0).length() > 4.0;
        fly(b, a, goal, if far { b.home.y + HIGH } else { y }, GLIDE);
    } else if b.ticks >= AIM + WILT + 10 && !a.props.iter().any(net) {
        // 그 사이에 단계가 바뀌었으면 새 동작부터 보인다.
        let left = if b.beat > 0 { b.level - 1 } else { 0 };
        b.act(if left > 0 { BUNDLE } else { act::DRIFT });
        b.level = left.max(1);
    }
}

/// 다한 그물을 연다. `all`이면 아직 붙들고 있는 것도 놓는다.
fn drop_nets(a: &mut Arena, all: bool) {
    for n in 0..a.props.len() {
        let q = &a.props[n];
        if net(q) && q.hp > 0.0 && (all || q.ticks + 1 >= q.life) {
            furl(&mut a.props[n]);
        }
    }
}

/// 그물을 연다. 빈 그물은 너새의 손으로 돌아간다. 다물기 전에 걷히면 매단 더미도 함께 돌아가, 던질 때마다 넘어뜨리기를 되풀이하지 못한다.
pub(crate) fn furl(q: &mut Prop) {
    (q.holds, q.hp, q.vel, q.life) = (None, 0.0, Vec3::ZERO, q.ticks + FURL);
}

/// 그물에 매달려 온 더미가 지붕에 놓인다.
fn heap(b: &Boss, a: &mut Arena, net: Vec3) {
    let at = ballast(a.stage, net, b.pos);
    if a.count(PropKind::Bale) >= 2
        && let Some(old) = a.props.iter_mut().find(|p| p.kind == PropKind::Bale && p.flung.is_none())
    {
        old.life = old.life.min(old.ticks + 40);
    }
    // 벌써 놓여 있던 더미라 그림이 새로 자라지 않게 한다.
    a.prop(PropKind::Bale, at + Vec3::Y * STACK, STACK, STACK_HP, 735);
    a.props.iter_mut().last().expect("방금 놓은 더미").ticks = 15;
}

/// 그물에 걸린 `i`가 뛰기를 한 번 눌렀다. 누를 때마다 그물이 들썩이고 헐거워진다.
pub(crate) fn wriggle(floor: &mut Floor, i: usize) {
    if let Some(q) = floor.props.iter_mut().find(|q| net(q) && q.holds == Some(i)) {
        q.life = q.life.saturating_sub(WRIGGLE).max(q.ticks + 1);
        q.down = 8;
    }
}

/// 이번 틱에 그물에서 난 일. 던지는 손, 부딪치는 더미, 저절로 열린 그물이 소리를 낸다. 짝이 연 것은 `World::touch`가 알린다.
pub(crate) fn cues(b: &Boss, props: &[Prop]) -> Vec<(Event, Vec3)> {
    let mut cues = vec![];
    for q in props.iter().filter(|q| net(q)) {
        if q.hp <= 0.0 && q.ticks + FURL == q.life {
            cues.push((Event::Pop(1.0), q.pos));
        } else if q.hp > 0.0 && q.ticks == THROW - AIM {
            cues.push((Event::Heave, b.pos));
        } else if q.hp > 0.0 && q.ticks == BITE {
            cues.push((Event::Thud(6.0), q.pos.with_y(q.pos.y - 0.5)));
        }
    }
    cues
}

/// 비틀거리면 줄 셋이 바람기둥 속으로 처진다. 끊긴 줄은 일어나 `attack`을 할 때까지 남아 있어, 그 때문에 넘어진 동안에는 또 늘어지지 않는다.
pub(crate) fn slump(b: &mut Boss, a: &mut Arena) {
    drop_nets(a, true);
    super::slump(b, a);
    if a.count(PropKind::Plate) == 0 {
        // 끊긴 줄이 없으니 새로 흔들린 것이다. 앞서 넘어진 표시가 남아 있으면 선 채로 휘청이지 않는다.
        b.level = b.level.min(FELL - 1);
        let life = if a.solo { SOLO_SAG } else { SAG };
        for foot in columns(hill::center(b)) {
            a.prop(PropKind::Plate, foot + Vec3::Y * SLACK, KNOT, 1.0, life);
        }
    }
}

/// 싸우는 사람들 가운데 `who`가 `at`에 가장 가까운지. 혼자 남으면 늘 그렇다.
fn nearest(prey: &[Vec3], who: usize, at: Vec3) -> bool {
    prey.len() < 2 || prey[who].distance(at) <= prey[1 - who].distance(at)
}

/// 처진 줄은 몸이 닿으면 끊긴다. 되감으려고 당기던 너새는 제 힘에 나동그라진다.
pub(crate) fn touch(b: &mut Boss, a: &mut Arena, n: usize, how: Touch, who: usize) -> bool {
    if net(&a.props[n]) {
        let (q, shot) = (&a.props[n], matches!(how, Touch::Bubble(..)));
        match q.holds {
            // 짝이 쏘거나 달려들면 열린다. 붙어 서 있던 짝이 걸리자마자 저절로 풀어 주지는 않는다.
            Some(held) if held != who && (shot || q.ticks > WILT + 10) => furl(&mut a.props[n]),
            // 둘이 함께 들어 있으면 가운데에 가까운 사람이 걸린다.
            None if q.hp > 0.0 && !shot && how != Touch::Pound && q.ticks >= BITE && nearest(&a.prey, who, q.pos) => {
                let q = &mut a.props[n];
                (q.holds, q.life) = (Some(who), q.ticks + if a.solo { HAUL_SOLO } else { HAUL });
            }
            _ => {}
        }
        return false;
    }
    if a.props[n].kind != PropKind::Plate {
        return super::touch(b, a, n, how, who);
    }
    let cut = a.props.iter().any(|p| p.kind == PropKind::Plate && p.hp <= 0.0);
    let high = a.props[n].ticks < FALL || a.props[n].life - a.props[n].ticks < TIGHTEN;
    if cut || high || matches!(how, Touch::Bubble(..) | Touch::Pound) {
        return false;
    }
    for (k, p) in a.props.iter_mut().enumerate().filter(|(_, p)| p.kind == PropKind::Plate) {
        if k == n {
            // 그림이 끊긴 때부터 세게 다시 센다.
            (p.hp, p.life, p.ticks) = (0.0, u32::MAX, 0);
        } else {
            p.life = p.life.min(p.ticks + TIGHTEN);
        }
    }
    // 이 차례라야 `super::slump`가 막 쓰러진 것으로 보고 틈을 줄이지 않는다.
    b.act(act::DRIFT);
    b.level = FELL;
    b.daze(CUT);
    false
}

/// 자동 입력이 싸우며 할 일. 한 사람은 더미를 돌려주고 다른 사람은 바람을 타고 줄을 끊는다. 혼자면 둘 다 한다.
pub(crate) fn aid(w: &World, i: usize, boss: &Boss) -> Option<(Vec3, bool)> {
    if let Some(way) = super::aid(w, i, boss) {
        return Some(way);
    }
    let (p, floor) = (w.players[i].as_ref()?, w.level.floor.as_ref()?);
    if let Some(q) = floor.props.iter().find(|q| net(q) && q.holds.is_some_and(|held| held != i)) {
        return Some((q.pos, true));
    }
    if let Some(q) = floor.props.iter().find(|q| net(q) && q.hp > 0.0 && q.holds.is_none() && (q.pos - p.pos).with_y(0.0).length() < NET + 1.35) {
        return Some((p.pos + (p.pos - q.pos).with_y(0.0).normalize_or(Vec3::Z) * 3.0, false));
    }
    let near = |kind: PropKind| {
        let things = floor.props.iter().filter(move |q| q.kind == kind && q.flung.is_none()).map(|q| q.pos);
        things.min_by(|a, b| a.distance(p.pos).total_cmp(&b.distance(p.pos)))
    };
    let cut = floor.props.iter().any(|q| q.kind == PropKind::Plate && q.hp <= 0.0);
    // 바깥 지붕이 떨어진 뒤에는 바람기둥이 땅 밖이라 건너뛰지 않고 쏘기만 한다.
    if (i == 1 || w.solo()) && !cut && boss.phase < LOST && let Some(knot) = near(PropKind::Plate) {
        return Some((knot, false));
    }
    if (i == 0 || w.solo()) && boss.dazed == 0 {
        return near(PropKind::Bale).filter(|at| at.distance(p.pos) < NEAR).map(|at| (at, true));
    }
    None
}

/// 싸우기 전에는 가운데로 다가가고, 이긴 뒤에는 그 자리에서 층이 끝나기를 기다린다.
pub(crate) fn bot(w: &World, i: usize) -> Input {
    let (Some(p), Some(floor)) = (&w.players[i], &w.level.floor) else { return Input::default() };
    if floor.boss.as_ref().is_some_and(|b| b.hp <= 0.0) {
        return Input::IDLE;
    }
    Bot::new(w, i, p).walk(p.pos.with_x(SPAN[0].midpoint(SPAN[1])))
}

#[cfg(test)]
mod tests {
    use std::cmp::Ordering;

    use glam::Vec2;

    use super::*;
    use crate::boss::Prop;
    use crate::boss::tests::{arena, leaves_a_way_out};
    use crate::roof::{ridge, tests::wake};
    use crate::rpg::{ELEMENTS, Element, Skill};
    use crate::{RADIUS, State};

    /// `phase`단계에서 너새가 막 `act`를 시작한 싸움. 사람들은 다치지 않는다.
    fn duel(who: &[usize], phase: u32, act: u32) -> World {
        let mut w = arena(Place::Roof, 0, who);
        let c = hill::center(boss(&mut w));
        w.level.floor_mut().stage.phase = phase;
        who.iter().for_each(|&i| put(&mut w, i, c + Vec3::new(-10.0, 0.0, 8.0 + 2.0 * i as f32)));
        w.step([Input::IDLE; 2]);
        let b = boss(&mut w);
        (b.phase, b.hp, b.shield, b.beat) = (phase, b.max * (0.96 - phase as f32 / 10.0), 0, 1);
        b.shown = 2;
        (b.pos, b.facing) = (c + Vec3::new(0.0, 1.8, 8.0), Vec3::NEG_X);
        b.act(act);
        w
    }

    fn boss(w: &mut World) -> &mut Boss {
        w.level.floor_mut().boss.as_mut().unwrap()
    }

    fn put(w: &mut World, i: usize, feet: Vec3) {
        let p = w.players[i].as_mut().unwrap();
        (p.pos, p.prev_pos, p.vel, p.facing) = (feet + Vec3::Y * RADIUS, feet + Vec3::Y * RADIUS, Vec3::ZERO, Vec3::X);
        (p.ground, p.spell_wait, p.invulnerable) = (Some(Vec3::Y), 0, 10000);
    }

    fn knots(w: &World) -> Vec<&Prop> {
        w.level.floor.as_ref().unwrap().props.iter().filter(|p| p.kind == PropKind::Plate).collect()
    }

    fn stack(w: &mut World, at: Vec3) {
        w.level.floor_mut().props.push(Prop::new(PropKind::Bale, at + Vec3::Y * STACK, STACK, STACK_HP, 720));
    }

    fn gust(w: &mut World) {
        w.players[0].as_mut().unwrap().spell_wait = 0;
        w.step([Input::IDLE; 2]);
        w.step([Input { spell: true, ..Input::IDLE }, Input::IDLE]);
    }

    /// 무엇으로든 비틀거리면 줄 셋이 늘어진다.
    #[test]
    fn every_daze_slackens_the_ropes() {
        type Shake = fn(&mut World);
        let shakes: [(&str, u32, Shake); 5] = [
            ("돌풍으로 돌려준 더미", act::DRIFT, |w| {
                let at = w.players[0].as_ref().unwrap().pos.with_y(0.0) + Vec3::X * 3.0;
                stack(w, at);
                gust(w);
            }),
            ("네 방으로 돌려준 더미", act::DRIFT, |w| {
                let at = w.players[0].as_ref().unwrap().pos.with_y(0.0) + Vec3::X * 4.0;
                stack(w, at);
                (0..4).for_each(|_| assert!(w.shoot_prop(at + Vec3::Y, 0.2, 10.0, None, 0)));
            }),
            ("되돌린 기와", act::DRIFT, |w| {
                let at = w.players[0].as_ref().unwrap().pos.with_y(0.0) + Vec3::X * 4.0;
                let rock = |size| crate::boss::Hazard { kind: HazardKind::Rock, pos: at, prev_pos: at, vel: Vec3::ZERO, size, grow: 0.0, ticks: 1, life: 10, way: Vec3::ZERO, turn: 0.0, wait: 0, reach: 1.0 };
                w.level.floor_mut().hazards.push(rock(TILE));
                gust(w);
            }),
            ("쏘아 떨어뜨림", act::BOMBER, |w| {
                (0..60).for_each(|_| w.step([Input::IDLE; 2]));
                let b = boss(w);
                assert!(b.grip > 0.0);
                let (at, power) = (b.pos, b.grip_max * 2.0);
                w.strike_boss(power, None, at);
            }),
            ("덮침", act::DRIFT, |w| {
                let at = boss(w).pos;
                w.topple(at);
            }),
        ];
        for (name, act, shake) in shakes {
            let mut w = duel(&[0, 1], 4, act);
            (0..30).for_each(|_| w.step([Input::IDLE; 2]));
            assert!(knots(&w).is_empty(), "{name}: 흔들기 전에는 팽팽하다");
            shake(&mut w);
            let sagged = (0..90).any(|_| {
                w.step([Input::IDLE; 2]);
                knots(&w).len() == 3
            });
            assert!(sagged, "{name}");
            assert!(boss(&mut w).dazed <= 80, "{name}: 줄을 끊지 않은 틈은 짧다");
            assert!((0..SAG + 1).any(|_| { w.step([Input::IDLE; 2]); knots(&w).is_empty() }), "{name}: 다시 팽팽해진다");
        }
    }

    /// 떨어지는 뭉치만 더미로 남고, 네 방이면 돌아간다.
    #[test]
    fn only_the_heap_stays() {
        let mut w = duel(&[0], 0, act::SEEDS);
        let (mut heaps, mut tiles) = (0, 0);
        for _ in 0..200 {
            w.step([Input::IDLE; 2]);
            for h in w.level.floor_mut().hazards.iter().filter(|h| h.kind == HazardKind::Rock && h.ticks == 1) {
                heaps += u32::from(h.size == HEAP);
                tiles += u32::from(h.size == TILE);
            }
        }
        assert_eq!((heaps, tiles), (1, 2));
        let props = &w.level.floor_mut().props;
        assert_eq!(props.iter().map(|p| (p.kind, p.size)).collect::<Vec<_>>(), [(PropKind::Bale, STACK)]);
    }

    /// 너새의 기와는 팔랑의 씨앗보다 늦게 손을 떠나고 동작도 그만큼 늦게 끝난다. 그림자가 생겨 떨어질 때까지는 같다.
    #[test]
    fn tiles_leave_her_hand_later_than_seeds() {
        for (place, level, first, end) in [(Place::Roof, 1, 22, 138), (Place::Roof, 2, 22, 182), (Place::Garden, 1, 10, 126), (Place::Garden, 2, 10, 170)] {
            let mut w = arena(place, 0, &[0]);
            let c = hill::center(boss(&mut w));
            put(&mut w, 0, c + spot(3.6, 18.0));
            w.step([Input::IDLE; 2]);
            let b = boss(&mut w);
            b.act(act::SEEDS);
            (b.shield, b.level) = (0, level);
            let (mut rocks, mut thrown, mut landed, mut last) = (0, vec![], vec![], 0);
            for t in 1..=first + 44 * level + 82 {
                w.step([Input::IDLE; 2]);
                let now = w.level.floor_mut().hazards.iter().filter(|h| h.kind == HazardKind::Rock).count();
                match now.cmp(&rocks) {
                    Ordering::Greater => thrown.push(t),
                    Ordering::Less => landed.push(t),
                    Ordering::Equal => {}
                }
                rocks = now;
                if boss(&mut w).act == act::SEEDS && last + 1 == t {
                    last = t;
                }
            }
            let throws: Vec<u32> = (0..level * 2 + 1).map(|n| first + 22 * n).collect();
            assert_eq!((&thrown, last), (&throws, end), "{place:?} {level}");
            assert_eq!(landed, throws.iter().map(|t| t + 82).collect::<Vec<_>>(), "{place:?} {level}");
        }
    }

    #[test]
    fn cutting_a_rope_opens_her_once() {
        let mut w = duel(&[0, 1], 0, act::DRIFT);
        w.step([Input::IDLE; 2]);
        let at = boss(&mut w).pos;
        w.topple(at);
        w.step([Input::IDLE; 2]);
        let knot = knots(&w)[1].pos;
        // 방울과 밑에서 친 내려찍기로는 끊기지 않는다.
        assert!(!w.shoot_prop(knot, 0.5, 100.0, None, 0));
        w.pound_props(knot, 1.0, 0);
        assert!(knots(&w).iter().all(|k| k.hp > 0.0));
        // 떨어지는 중에는 닿아도 끊기지 않고, 다 처지면 끊긴다.
        while knots(&w)[1].ticks + 1 < FALL {
            put(&mut w, 1, knot - Vec3::Y * RADIUS);
            w.step([Input::IDLE; 2]);
            assert!(knots(&w).iter().all(|k| k.hp > 0.0));
        }
        put(&mut w, 1, knot - Vec3::Y * RADIUS);
        w.step([Input::IDLE; 2]);
        let home = hill::center(boss(&mut w)) + Vec3::new(-10.0, 0.0, 8.0);
        put(&mut w, 1, home);
        assert_eq!(knots(&w).iter().filter(|k| k.hp <= 0.0).count(), 1);
        let (mut open, mut again) = (0, 0);
        for t in 0..CUT + 60 {
            open += u32::from(boss(&mut w).dazed > 0);
            again += u32::from(t > TIGHTEN && knots(&w).iter().any(|k| k.hp > 0.0));
            // 나머지 둘이 되감기는 동안 닿아도 틈이 늘지 않는다.
            if t == 5 {
                let other = knots(&w).iter().find(|k| k.hp > 0.0).unwrap().pos;
                put(&mut w, 0, other - Vec3::Y * RADIUS);
            }
            if t == 7 {
                put(&mut w, 0, home);
            }
            w.step([Input::IDLE; 2]);
        }
        assert!((CUT - 5..=CUT + 1).contains(&open) && again == 0, "{open} {again}");
        assert!(knots(&w).is_empty());
    }

    /// 어디서 끊겨도 지붕 위로 내려앉는다. 끊긴 표시는 다음 흔들림에 지워진다.
    #[test]
    fn a_cut_anywhere_lays_her_on_the_roof() {
        for up in [-0.7, 0.0, 2.6, 6.2] {
            let mut w = duel(&[0, 1], 4, act::DRIFT);
            let at = boss(&mut w).pos;
            w.topple(at);
            (0..=FALL).for_each(|_| w.step([Input::IDLE; 2]));
            let b = boss(&mut w);
            b.pos.y = b.home.y + up;
            let knot = knots(&w)[1].pos;
            put(&mut w, 1, knot - Vec3::Y * RADIUS);
            w.step([Input::IDLE; 2]);
            assert_eq!(w.notices.iter().filter(|n| n.event == Event::Snapped).count(), 1, "{up}");
            (0..30).for_each(|_| w.step([Input::IDLE; 2]));
            let b = boss(&mut w);
            assert!((b.pos.y - b.home.y).abs() < 1e-3 && b.dazed > 0, "{up}: {}", b.pos.y - b.home.y);
            assert_eq!(boss(&mut w).level, FELL);
            w.level.floor_mut().props.clear();
            boss(&mut w).daze(70);
            w.step([Input::IDLE; 2]);
            assert!(boss(&mut w).level < FELL && knots(&w).len() == 3);
        }
    }

    /// 끊긴 줄은 틈이 길어져도 그 틈이 끝날 때까지 남고, 단계가 바뀌어 틈이 짧아지면 함께 걷혀 다음 흔들림에 또 처진다.
    #[test]
    fn a_cut_rope_lasts_as_long_as_the_opening() {
        for cross in [false, true] {
            let mut w = duel(&[0, 1], 0, act::DRIFT);
            let at = boss(&mut w).pos;
            w.topple(at);
            (0..=FALL).for_each(|_| w.step([Input::IDLE; 2]));
            let knot = knots(&w)[1].pos;
            put(&mut w, 1, knot - Vec3::Y * RADIUS);
            w.step([Input::IDLE; 2]);
            assert_eq!(boss(&mut w).dazed, CUT);
            let home = hill::center(boss(&mut w)) + Vec3::new(-10.0, 0.0, 8.0);
            put(&mut w, 1, home);
            let mut open = 0;
            while boss(&mut w).dazed > 0 {
                if cross && open == 30 {
                    let b = boss(&mut w);
                    b.hp = b.max * 0.9;
                }
                // 막바지에 더미를 맞아 틈이 늘어난다.
                if !cross && open == CUT - 10 {
                    boss(&mut w).daze(70);
                }
                w.step([Input::IDLE; 2]);
                open += 1;
                assert!(open < TIGHTEN + 2 || knots(&w).iter().all(|k| k.hp <= 0.0), "{cross} {open}: 같은 틈에 또 처졌다");
            }
            assert!(if cross { open < 80 } else { open > CUT + 40 }, "{cross} {open}");
            w.step([Input::IDLE; 2]);
            assert!(knots(&w).is_empty(), "{cross}: 일어나면 다시 건다");
            boss(&mut w).daze(70);
            w.step([Input::IDLE; 2]);
            assert_eq!(knots(&w).iter().filter(|k| k.hp > 0.0).count(), 3, "{cross}");
        }
    }

    /// 내려앉은 날개는 돌단의 다리와 바람기둥에 걸리지 않는다.
    #[test]
    fn sails_land_clear_of_the_decks() {
        let mut w = duel(&[0], LOST, act::DRIFT);
        (0..400).for_each(|_| w.step([Input::IDLE; 2]));
        let c = hill::center(boss(&mut w));
        let stage = &w.level.floor.as_ref().unwrap().stage;
        let sails: Vec<_> = stage.pieces.iter().filter(|p| p.phases.start > 0).flat_map(|p| p.boxes(&w.level)).collect();
        assert_eq!(sails.len(), 4);
        for b in sails {
            let gap = |at: Vec3| {
                let to = b.rot.inverse() * (at - b.center);
                (to.abs() - b.half).max(Vec3::ZERO).with_y(0.0).length()
            };
            assert!(columns(c).into_iter().all(|at| gap(at) > 1.9) && DECKS.iter().all(|&t| gap(c + spot(t, DECK[0])) > DECK[2] * 1.42), "{}", b.center - c);
        }
    }

    /// 바깥 지붕이 있든 없든, 가장 먼 데서 떠난 사람도 스킬 없이 바람을 타고 줄이 되감기기 전에 끊는다.
    #[test]
    fn anyone_reaches_every_column_in_time() {
        for (phase, who, n) in [0, 5].into_iter().flat_map(|p| [0, 1].into_iter().flat_map(move |i| (0..3).map(move |n| (p, i, n)))) {
            let mut w = duel(&[0, 1], phase, act::DRIFT);
            w.party.skills.retain(|s| ELEMENTS.iter().all(|e| e.skill() != *s));
            let c = hill::center(boss(&mut w));
            if phase >= LOST {
                (0..400).for_each(|_| { boss(&mut w).act(act::DRIFT); w.step([Input::IDLE; 2]) });
            }
            let turn = DECKS[n] + DRAFT;
            put(&mut w, who, c + spot(turn + std::f32::consts::FRAC_PI_3, 10.0));
            put(&mut w, 1 - who, c + spot(turn + 3.0, 8.0));
            let at = boss(&mut w).pos;
            boss(&mut w).shield = 0;
            w.topple(at);
            let mut took = None;
            for t in 0..SAG {
                let p = w.players[who].as_ref().unwrap();
                let goal = columns(c)[n];
                let out = (p.pos - c).with_y(0.0).length();
                // 안쪽 지붕에서는 기둥 앞까지 돌아가서 곧장 건너뛴다.
                let front = (p.pos - c).with_y(0.0).normalize().dot(spot(turn, 1.0)) > 0.99;
                let to = if front { goal } else { w.level.floor.as_ref().unwrap().stage.circle(p.pos, c + spot(turn, 12.0), 2.0) };
                let to = ((to - p.pos).with_y(0.0) * 0.8).clamp_length_max(1.0);
                let jump = phase >= LOST && front && (13.6..18.0).contains(&out);
                let camera = &w.cameras[who];
                let mut inputs = [Input::IDLE; 2];
                inputs[who] = Input { stick: Vec2::new(to.dot(camera.right()), to.dot(camera.heading)), jump, ..Input::IDLE };
                w.step(inputs);
                if knots(&w).iter().any(|k| k.hp <= 0.0) {
                    took = Some(t);
                    break;
                }
            }
            let p = w.players[who].as_ref().unwrap();
            println!("{}단계 {}P {n}번 기둥: {took:?}틱", phase + 1, who + 1);
            assert!(took.is_some() && p.state == State::Active, "{phase} {who} {n}: {}", p.pos - c);
        }
    }

    /// 그물을 던지는 싸움. `who[0]`이 가운데에서 `turn` 쪽으로 `far`만큼 떨어져 서고, 바닥에 막 자리가 보인다. 짝은 반대쪽에 있다.
    fn cast(who: &[usize], phase: u32, turn: f32, far: f32) -> World {
        let mut w = duel(who, phase, BUNDLE);
        let c = hill::center(boss(&mut w));
        if phase >= LOST {
            (0..400).for_each(|_| { boss(&mut w).act(act::DRIFT); w.step([Input::IDLE; 2]) });
        }
        if let Some(&friend) = who.get(1) {
            put(&mut w, friend, c + spot(turn + PI, 8.0));
        }
        put(&mut w, who[0], c + spot(turn, far));
        let n = w.players.iter().flatten().count() as u32;
        let b = boss(&mut w);
        b.act(BUNDLE);
        // 짝이 있으면 `who[0]`의 차례에 맞춘다.
        b.nets = who[0] as u32 % n;
        while !w.level.floor_mut().props.iter().any(net) {
            w.step([Input::IDLE; 2]);
        }
        w
    }

    fn held(w: &World) -> Option<usize> {
        w.level.floor.as_ref().unwrap().props.iter().filter(|q| net(q)).find_map(|q| q.holds)
    }

    fn heaps(w: &World) -> usize {
        w.level.floor.as_ref().unwrap().props.iter().filter(|q| q.kind == PropKind::Bale).count()
    }

    /// `i`만 `input`을 누르고 `way`(세상의 방향)로 걷는다.
    fn go(w: &mut World, i: usize, way: Vec3, input: Input) {
        let camera = &w.cameras[i];
        let stick = Vec2::new(way.dot(camera.right()), way.dot(camera.heading));
        let mut inputs = [Input::IDLE; 2];
        inputs[i] = Input { stick, ..input };
        w.step(inputs);
    }

    fn at(w: &World, i: usize) -> Vec3 {
        w.players[i].as_ref().unwrap().pos
    }

    /// 자리가 보인 뒤 0.3초 있다 움직여도 걷든 구르든 뛰든 벗어난다. 가만히 있으면 걸린다.
    #[test]
    fn the_net_can_be_dodged() {
        for (phase, who, dir) in [0, 5].into_iter().flat_map(|p| [0, 1].into_iter().flat_map(move |i| (0..8).map(move |d| (p, i, d as f32 * TAU / 8.0)))) {
            for how in 0..4 {
                let mut w = cast(&[who], phase, 2.0, 9.0);
                let caught = (0..BITE + 30).any(|t| {
                    let (go_now, up) = (t > 18, (BITE - 14..BITE + 16).contains(&t));
                    let input = match how {
                        // 멈춘 채로는 구르지 못하므로 달리다 웅크린다.
                        1 => Input { roll: t > 44, ..Input::IDLE },
                        // 뛰어넘을 때는 두 번 뛴다.
                        2 => Input { jump: up && t != BITE + 2, ..Input::IDLE },
                        _ => Input::IDLE,
                    };
                    go(&mut w, who, if how < 2 && go_now { spot(dir, 1.0) } else { Vec3::ZERO }, input);
                    held(&w).is_some()
                });
                assert_eq!(caught, how == 3, "{phase} {who} {dir} 방법 {how}");
            }
        }
    }

    /// 걸려도 다치지 않고 저절로 열린다. 뛰기를 누르면 훨씬 빨리 풀린다.
    #[test]
    fn the_net_always_lets_go() {
        for (who, most) in [(&[0][..], HAUL_SOLO), (&[1], HAUL_SOLO), (&[0, 1], HAUL)] {
            let spent = [false, true].map(|wriggles| {
                let mut w = cast(who, 0, 2.0, 9.0);
                let hp = w.heroes[who[0]].hp;
                let mut time = 0;
                for t in 0..400 {
                    go(&mut w, who[0], Vec3::ZERO, Input { jump: wriggles && t % 12 < 6, ..Input::IDLE });
                    time += u32::from(held(&w).is_some());
                }
                assert_eq!(w.heroes[who[0]].hp, hp);
                time
            });
            assert!(spent[0] > 60 && spent[0] <= most + 2 && spent[1] * 3 < spent[0] * 2, "{who:?} {spent:?}");
        }
    }

    /// 짝이 쏘거나 몸을 부딪치면 열리고, 걸린 사람이 쏘아 둔 것은 듣지 않는다.
    #[test]
    fn a_partner_opens_the_net() {
        for (shot, by, free) in [(true, 1, true), (true, 0, false), (false, 1, true)] {
            let mut w = cast(&[0, 1], 0, 2.0, 9.0);
            while held(&w).is_none() {
                w.step([Input::IDLE; 2]);
            }
            (0..30).for_each(|_| w.step([Input::IDLE; 2]));
            let there = at(&w, 0);
            if shot {
                w.shoot_prop(there, 0.2, 10.0, None, by);
            } else {
                put(&mut w, by, there + Vec3::X * 1.5 - Vec3::Y * RADIUS);
            }
            w.step([Input::IDLE; 2]);
            assert_eq!((held(&w).is_none(), heaps(&w)), (free, 1), "{shot} {by}");
        }
    }

    /// 거듭 던져도 풀려난 사람이 걸어 나가면 또 걸리지 않는다.
    #[test]
    fn one_net_never_becomes_a_chain() {
        for (phase, dir) in [0, 5].into_iter().flat_map(|p| (0..8).map(move |d| (p, d as f32 * TAU / 8.0))) {
            let mut w = cast(&[0], phase, 2.0, 9.0);
            boss(&mut w).level = 2;
            let (mut times, mut was, mut nets, mut old) = (0, false, 0, false);
            while boss(&mut w).act == BUNDLE {
                let now = held(&w).is_some();
                times += u32::from(now && !was);
                was = now;
                let there = w.level.floor_mut().props.iter().any(net);
                nets += u32::from(there && !old);
                old = there;
                // 첫 그물에만 걸려 주고, 다음부터는 자리가 보이면 걷는다.
                let flee = times > 0 && w.level.floor_mut().props.iter().any(|q| net(q) && q.holds.is_none() && q.ticks > 18);
                go(&mut w, 0, if flee { spot(dir, 1.0) } else { Vec3::ZERO }, Input::IDLE);
            }
            assert_eq!((times, nets), (1, 2), "{phase} {dir}");
        }
    }

    /// 어떻게 끝나든 매달았던 더미가 지붕에 남는다. 둘보다 오래 많지는 않다. 비틀거리면 붙든 사람을 놓친다.
    #[test]
    fn every_net_leaves_a_heap() {
        for how in 0..4 {
            let mut w = cast(&[0, 1], 0, 2.0, 9.0);
            let c = hill::center(boss(&mut w));
            if how == 0 {
                put(&mut w, 0, c + spot(4.5, 9.0));
            }
            let mut held_once = false;
            for t in 0..BITE + WILT + HAUL {
                held_once |= held(&w).is_some();
                match how {
                    1 if t == 90 => w.return_seeds(&[], &[0]),
                    2 if t == 90 => boss(&mut w).daze(70),
                    _ => {}
                }
                go(&mut w, 0, Vec3::ZERO, Input::IDLE);
                assert!(!(1..3).contains(&how) || t < 92 || held(&w).is_none(), "{how} {t}");
            }
            assert_eq!((heaps(&w), held_once), (1, how > 0), "{how}");
        }
        let mut w = duel(&[0], 0, act::DRIFT);
        for _ in 0..4 {
            boss(&mut w).act(BUNDLE);
            while boss(&mut w).act == BUNDLE {
                w.step([Input::IDLE; 2]);
                assert!(heaps(&w) <= 3);
            }
        }
        assert_eq!(heaps(&w), 2);
    }

    /// 다물기 전에 흔들리면 더미까지 거두어 간다. 그 더미로 또 넘어뜨리기를 되풀이하지 못한다.
    #[test]
    fn a_net_that_never_lands_leaves_nothing() {
        for gust in [true, false] {
            let mut w = cast(&[0], 0, 2.0, 9.0);
            (0..40).for_each(|_| w.step([Input::IDLE; 2]));
            if gust { w.return_seeds(&[], &[0]) } else { boss(&mut w).daze(70) }
            (0..60).for_each(|_| w.step([Input::IDLE; 2]));
            assert!(heaps(&w) == 0 && held(&w).is_none(), "{gust}");
        }
    }

    /// 어디에 서 있다 걸려도 던져서 끌고 가는 내내 그물이 너새의 몸에 가리지 않는다.
    #[test]
    fn she_never_hides_the_net_from_the_camera() {
        let ways = (0..64).map(|n| (n & 1 > 0, [1, 5][n >> 1 & 1], [&[0][..], &[0, 1]][n >> 2 & 1], n >> 3));
        for (far, (calm, phase, who, n)) in [7.0, 11.0, 15.0].into_iter().flat_map(|r| ways.clone().map(move |w| (r, w))) {
            let mut w = duel(who, phase, act::DRIFT);
            w.calm = calm;
            let c = hill::center(boss(&mut w));
            let (mut all, mut hidden) = (0, 0);
            for t in 0..400 {
                if t < 150 {
                    who.iter().for_each(|&i| put(&mut w, i, c + spot(n as f32 * PI / 4.0, far) + Vec3::X * i as f32 * 1.2));
                    boss(&mut w).ticks = 1;
                } else if t == 150 {
                    boss(&mut w).act(BUNDLE);
                }
                w.step([Input::IDLE; 2]);
                let (eye, body) = (w.cameras[who[0]].pose().eye, boss(&mut w).pos);
                let Some(q) = w.level.floor_mut().props.iter().find(|q| net(q)) else { continue };
                let (to, off) = (q.pos - eye, body - eye);
                let part = off.with_y(0.0).dot(to.with_y(0.0)) / to.with_y(0.0).length_squared();
                let gap = off - to * part;
                all += 1;
                hidden += u32::from(part < 1.0 && gap.with_y(0.0).length() < 1.6 && gap.y.abs() < 2.8);
            }
            assert!(all > 60 && hidden * 20 < all, "{calm} {phase} {n} {far} {who:?}: {hidden}/{all}");
        }
    }

    /// 둘이 한 그물 안에 있으면 가운데에 가까운 사람이 걸리고, 그물은 한 틱에 멀리 튀지 않는다. 다음 그물은 다른 사람을 노린다.
    #[test]
    fn the_net_takes_whom_it_was_thrown_at() {
        for (aimed, other) in [(0, 1), (1, 0)] {
            let mut w = cast(&[aimed, other], 0, 2.0, 9.0);
            let mark = boss(&mut w).mark;
            put(&mut w, other, mark + Vec3::X * 1.4);
            let mut last = None;
            for _ in 0..BITE + 40 {
                w.step([Input::IDLE; 2]);
                let net = w.level.floor_mut().props.iter().find(|q| net(q)).map(|q| q.pos);
                assert!(last.zip(net).is_none_or(|(a, b): (Vec3, Vec3)| a.distance(b) < 0.2));
                last = net;
            }
            assert_eq!(held(&w), Some(aimed));
        }
        // 숨 고르기와 번갈아 하는 단계에서도 차례가 돈다.
        let mut w = duel(&[0, 1], 1, act::DRIFT);
        let c = hill::center(boss(&mut w));
        let (mut seen, mut was) = ([0; 2], 0);
        while seen[0] + seen[1] < 6 {
            [0, 1].iter().for_each(|&i| put(&mut w, i, c + spot(2.0 + 0.8 * i as f32, 9.0)));
            boss(&mut w).hp = 9999.0;
            w.step([Input::IDLE; 2]);
            let (mark, nets) = (boss(&mut w).mark, boss(&mut w).nets);
            if nets > was {
                seen[usize::from((mark - at(&w, 1)).with_y(0.0).length() < 0.5)] += 1;
                was = nets;
            }
        }
        assert_eq!(seen, [3, 3]);
    }

    /// 너새는 사람을 지붕 끝으로 끌어당긴다. 바깥 지붕이 떨어진 뒤에는 그 너머 그물까지 데려가지만 다치지 않고 돌아온다.
    #[test]
    fn she_pulls_toward_the_net() {
        for (phase, who, far) in [(0, 0, 8.0), (0, 1, 12.0), (5, 0, 13.0), (5, 1, 13.0)] {
            let mut w = cast(&[who], phase, 2.0, far);
            let (c, hp) = (hill::center(boss(&mut w)), w.heroes[who].hp);
            let out = |w: &World| (at(w, who) - c).with_y(0.0).length();
            let (from, mut most, mut ticks, mut fell, mut left) = (out(&w), 0f32, 0, false, 0);
            for _ in 0..420 {
                w.step([Input::IDLE; 2]);
                if held(&w).is_some() {
                    (most, ticks) = (most.max(out(&w)), ticks + 1);
                }
                if boss(&mut w).act == BUNDLE {
                    left = heaps(&w);
                }
                fell |= w.players[who].as_ref().unwrap().state != State::Active;
            }
            println!("{phase}단계 {far}에서 {ticks}틱에 {:.1}m", most - from);
            assert!(most - from > 1.5 && fell == (phase >= LOST), "{phase} {who}: {from} {most} {fell}");
            assert!(w.players[who].as_ref().unwrap().state == State::Active && out(&w) < hill::RIM && w.heroes[who].hp == hp);
            assert_eq!(left, 1);
        }
    }

    /// 어디에 선 사람을 노려도 돌단과 바람기둥을 비켜 서고, 사람과 겹치지 않는다.
    #[test]
    fn she_never_stands_in_stone() {
        for (form, turn, far, side) in (0..2).flat_map(|form| (0..64).flat_map(move |n| (5..24).flat_map(move |far| [1.0, -1.0].map(|side| (form, n as f32 * TAU / 64.0, far as f32, side))))) {
            let (prey, at) = (spot(turn, far), stand(Vec3::ZERO, spot(turn, far), side, form));
            assert!(at.distance(prey) > if form > 0 { 3.8 } else { 5.0 }, "{form} {turn} {far}: {}", at.distance(prey));
            assert!(at.length() < hill::RIM - 1.5 && DECKS.iter().all(|&t| at.distance(spot(t, DECK[0])) > DECK[2] + 1.0 && at.distance(spot(t + DRAFT, DECK[0])) > 3.0), "{form} {turn} {far}");
        }
    }

    fn holding(w: &World) -> usize {
        w.level.floor.as_ref().unwrap().props.iter().filter(|p| net(p) && p.holds.is_some()).count()
    }

    #[test]
    fn ten_phases_follow_the_curve() {
        crate::boss::tests::follows_the_curve(&PHASES, |act| if act == BUNDLE { 1.1 } else { super::super::weight(act) }, 0);
    }

    /// 새 동작이 먼저 나오고, 나는 동작은 단계가 바뀌는 때에도 잇달아 나오지 않는다.
    #[test]
    fn flights_never_follow_each_other() {
        let flies = |b: &Beat| matches!(b[0].0, act::BOMBER | act::ACE);
        for (n, beats) in PHASES.iter().enumerate() {
            let next = PHASES.get(n + 1).unwrap_or(&PHASES[0]);
            for (i, beat) in beats.iter().enumerate().filter(|(_, b)| flies(b)) {
                assert!(!flies(&beats[(i + 1) % beats.len()]) && !flies(&next[0]), "{}단계 {beat:?}", n + 1);
            }
            assert!(PHASES[..n].iter().all(|before| before[0] != beats[0]), "{}단계", n + 1);
        }
    }

    /// 앞의 다섯 방에서는 너새가 잠들어 있고, 무대에 서면 싸움이 열리며 능력이 갖춰진다.
    #[test]
    fn she_sleeps_until_they_come() {
        for camp in 0..Level::of(Place::Roof).floor_mut().camps.len() - 1 {
            let mut w = wake(0, camp, 0.0, false);
            (0..30).for_each(|_| w.step([Input::IDLE; 2]));
            assert!(!here(&w) && !boss(&mut w).awake, "{camp}");
        }
        let w = arena(Place::Roof, 0, &[0]);
        assert!(here(&w) && [Skill::DoubleJump, Skill::Beast, Skill::Wind].iter().all(|s| w.party.skills.contains(s)));
        assert!(w.elements(0).eq([Element::Wind]));
    }

    /// 무대를 놓아도 앞의 방의 것은 그대로다. 마을을 두른 울은 여전히 카메라를 막는 높이다.
    #[test]
    fn the_stage_touches_only_its_own_room() {
        let mut l = Level::of(Place::Roof);
        assert_eq!(l.blocks.iter().filter(|b| b.look == Look::Unseen && b.half.y == 32.0).count(), 24);
        let inside = |p: Vec3| (SPAN[0] - 2.0..SPAN[1] + 2.0).contains(&p.x);
        assert!(l.blocks.iter().filter(|b| inside(b.center)).all(|b| b.look != Look::Unseen || b.half.y < 25.0));
        assert!(!l.anchors.iter().any(|a| inside(a.pos)) && !l.fruits.iter().any(|f| inside(f.pos)));
        let floor = l.floor_mut();
        assert!(floor.winds.iter().filter(|w| inside(w.pos)).count() == 3 && inside(floor.boss.as_ref().unwrap().home));
        assert!(floor.camps.iter().position(|c| inside(*c)) == Some(floor.camps.len() - 1));
        assert!(floor.reveals.iter().all(|r| r.0 != ROOM) && floor.reveals.len() == ROOM);
    }

    /// 마지막 이정표에서 탑의 문을 지나 지붕으로 올라가 이기면 층이 끝난다. 싸우는 동안에는 끝나지 않는다.
    #[test]
    fn the_door_leads_to_her_roof_and_winning_ends_the_floor() {
        std::thread::scope(|all| [&[0][..], &[1], &[0, 1]].into_iter().for_each(|who| drop(all.spawn(move || {
            let mut w = wake(who[0], 13, 0.0, false);
            who[1..].iter().for_each(|&i| w.join(i));
            let mut came = 0;
            while w.finished.is_none() {
                let before = w.room();
                w.step([w.bot(0), w.bot(1)]);
                assert!(w.time() < 60 * 600, "{who:?}");
                if before != w.room() {
                    came += 1;
                    assert_eq!((before, w.room()), (Some(4), Some(ROOM)), "{who:?}");
                    assert!(w.players.iter().flatten().all(|p| p.active() && p.pos.distance(START) < 2.5), "{who:?}");
                }
                assert!(w.finished.is_none() || boss(&mut w).hp <= 0.0 && w.level.floor.as_ref().unwrap().signed, "{who:?}");
            }
            println!("{who:?} {}초", w.finished.unwrap() / 60);
            assert!(came == 1 && w.level.floor.as_ref().unwrap().camp == Some(14), "{who:?}");
            // 층을 마치면 깬 것으로 남는다.
            while w.place() == Place::Roof {
                w.step([Input::IDLE; 2]);
                assert!(w.tick < 60 * 700);
            }
            assert!(w.party.cleared.contains(&Place::Roof), "{who:?}");
        }))));
    }

    /// 레일에서 내릴 때도, 문으로 들어갈 때도, 층계로 올라설 때도 둘은 겹치지 않는다. 올라서는 동안과 그 뒤에 화면은 두 사람을 가리지 않고 담는다.
    #[test]
    fn they_go_through_the_door_side_by_side_and_in_sight() {
        std::thread::scope(|all| [false, true].into_iter().flat_map(|calm| [&[0][..], &[1], &[0, 1]].map(|who| (calm, who))).for_each(|(calm, who)| drop(all.spawn(move || {
            let mut w = wake(who[0], 13, 0.0, calm);
            who[1..].iter().for_each(|&i| w.join(i));
            let gap = |w: &World| match &w.players {
                [Some(a), Some(b)] => a.pos.distance(b.pos),
                _ => f32::MAX,
            };
            let (mut rode, mut before, mut jump) = (false, 0.0, 0f32);
            while w.room() != Some(ROOM) {
                before = gap(&w);
                w.step([w.bot(0), w.bot(1)]);
                assert!(w.time() < 60 * 200);
                if rode && w.trip().is_none() && w.room() != Some(ROOM) {
                    assert!(gap(&w) > 0.8, "내려설 때 {}", gap(&w));
                }
                rode = w.trip().is_some();
                if w.room() != Some(ROOM) {
                    jump = jump.max(w.cameras[who[0]].eye().distance(w.prev_cameras[who[0]].eye()));
                }
            }
            println!("{calm} {who:?} 눈이 한 틱에 {jump:.2}m");
            assert!(jump < 1.5, "{calm} {who:?} 화면이 튄다 {jump}");
            assert!(before > 0.9, "들어갈 때 {before}");
            // 보이지 않는 울은 빼고, 층계를 두른 낮은 벽은 `ridge.py`의 자리대로 본다.
            let curb = |x: f32, z: f32, half: [f32; 2]| crate::level::Block { center: Vec3::new(START.x + x, -0.9, z), half: Vec3::new(half[0], 1.5, half[1]), rot: glam::Quat::IDENTITY, look: Look::Prop };
            let walls = [curb(-3.4, 2.35, [2.3, 0.25]), curb(-3.4, -2.35, [2.3, 0.25]), curb(-5.5, 0.0, [0.25, 2.6])];
            let mut hidden = 0;
            for t in 0..200 {
                w.step([Input::IDLE; 2]);
                assert!(gap(&w) > 0.9, "올라설 때 {}", gap(&w));
                let pose = w.cinema(1.0).unwrap_or(w.cameras[who[0]].pose());
                // 막이 걷히기 전에는 아무것도 보이지 않는다.
                if w.curtain().is_some_and(|c| c.ticks <= c.beats.open) {
                    continue;
                }
                for p in w.players.iter().flatten() {
                    let to = p.pos + Vec3::Y * 0.3 - pose.eye;
                    assert!(to.angle_between(pose.target - pose.eye) < 0.7, "{calm} {who:?} {t}: 화면 밖 {}", p.pos);
                    hidden += w.level.blocks.iter().filter(|b| b.solid() && !matches!(b.look, Look::Barrier | Look::Unseen)).chain(&walls).any(|b| b.ray(pose.eye, to).is_some_and(|(far, _)| far < 1.0)) as u32;
                }
            }
            println!("{calm} {who:?} 가린 틱 {hidden}");
            assert!(hidden < 6, "{calm} {who:?} {hidden}");
        }))));
    }

    /// 싸우다 저장하면 그 이정표에서 다시 싸우고, 이긴 뒤에 저장하면 상을 두 번 받지 않고 층이 끝난다.
    #[test]
    fn her_camp_starts_the_fight_again() {
        let load = |w: &World| {
            let mut again = World::new(Level::of(Place::Roof));
            let text = serde_json::to_string(&w.save()).unwrap();
            assert!(again.restore(&serde_json::from_str(&text).unwrap()));
            again.join(0);
            again
        };
        let mut w = arena(Place::Roof, 0, &[0]);
        while boss(&mut w).phase < 2 {
            w.step([w.bot(0), Input::IDLE]);
            assert!(w.tick < 60 * 200);
        }
        let mut w = load(&w);
        assert!(here(&w) && boss(&mut w).hp == boss(&mut w).max && w.level.floor_mut().camp == Some(14));
        while !w.level.floor_mut().signed {
            w.step([w.bot(0), Input::IDLE]);
            assert!(w.time() < 60 * 400);
        }
        assert!(w.finished.is_none());
        let mut w = load(&w);
        let (purse, start) = (w.party.purse, w.tick);
        while w.finished.is_none() {
            w.step([Input::IDLE; 2]);
            assert!(w.tick - start < 60 * 10);
        }
        assert!(here(&w) && w.party.purse == purse && w.level.floor_mut().sign.is_none());
    }

    /// 짝은 레일에서 내려선 뜰에서도, 문을 지나는 동안에도, 싸우는 동안에도, 바깥 지붕이 없어진 뒤에도 함께할 수 있다.
    #[test]
    fn a_partner_may_join_anywhere_on_the_way() {
        type Spot = fn(&mut World) -> bool;
        let spots: [(&str, Spot); 4] = [
            ("내려선 뜰", |w| w.trip().is_none() && w.players.iter().flatten().any(|p| p.pos.distance(ridge::spot(ridge::PORCH[1], 0.0, ridge::PORCH[3])) < 8.0)),
            ("문을 지나는 동안", |w| w.fade.is_some() && here(w)),
            ("싸우는 동안", |w| boss(w).awake),
            ("바깥 지붕이 없어진 뒤", |w| w.level.floor_mut().stage.pieces.iter().filter(|p| p.phases.start == 0).all(|p| p.part >= 1.0)),
        ];
        for (first, (name, ready)) in [0, 1].into_iter().flat_map(|i| spots.map(|s| (i, s))) {
            let mut w = wake(first, 13, 0.0, false);
            while !ready(&mut w) {
                w.step([w.bot(0), w.bot(1)]);
                assert!(w.tick < 60 * 400, "{name} {first}");
            }
            w.join(1 - first);
            for _ in 0..60 * 5 {
                w.step([w.bot(0), w.bot(1)]);
                w.heroes.iter_mut().for_each(|h| h.hp = h.max_hp());
            }
            let floor = w.level.floor.as_ref().unwrap();
            assert!(w.players.iter().flatten().filter(|p| floor.room(p.pos) == ROOM).count() == 2, "{name} {first} {:?}", w.players.each_ref().map(|p| p.as_ref().map(|p| p.pos)));
        }
    }

    /// 스킬이 없어도 이기고, 걸어 나가지 않아도 층이 끝난다. 바람을 배웠으면 줄도 끊는다.
    #[test]
    fn bots_win_and_the_floor_ends() {
        for (who, wind) in [(&[0][..], true), (&[1], true), (&[0, 1], true), (&[0], false), (&[1], false), (&[0, 1], false)] {
            let mut w = arena(Place::Roof, 0, who);
            if !wind {
                w.party.skills.retain(|s| *s != Skill::Wind);
            }
            let (start, mut cuts, mut was) = (w.tick, 0, 0);
            let (mut hits, mut downs, mut nets, mut caught, mut deaf, mut spent) = (0, 0, 0, 0, 0, [0; 10]);
            // 단계마다 처음 시작한 동작. 숨을 고르는 동작은 세지 않는다.
            let (mut first, mut round) = ([None; 10], 0);
            while boss(&mut w).hp > 0.0 {
                assert!(w.tick - start < 60 * 300, "{who:?} {wind}");
                let (phase, shown) = (boss(&mut w).phase, boss(&mut w).shown);
                let before = holding(&w);
                w.step([w.bot(0), w.bot(1)]);
                let new = |f: fn(&Event) -> bool| w.notices.iter().filter(|n| n.tick == w.tick && f(&n.event)).count();
                hits += new(|e| matches!(e, Event::Hurt(_)));
                downs += new(|e| *e == Event::Faint);
                nets += holding(&w).saturating_sub(before);
                caught += holding(&w);
                let b = boss(&mut w);
                let n = (b.phase as usize).min(9);
                assert!(b.phase == phase || shown > 0, "{who:?} {wind}: 새 동작을 보이기 전에 {}단계가 끝났다", phase + 1);
                spent[n] += 1;
                deaf += u32::from(b.shown < 2 && n < 8 && b.hp <= b.max * b.turns()[n + 1] + 0.01);
                if b.round != round && b.act != act::DRIFT && first[n].is_none() {
                    first[n] = Some(b.act);
                }
                round = b.round;
                let now = knots(&w).iter().filter(|k| k.hp <= 0.0).count();
                cuts += now.saturating_sub(was);
                was = now;
            }
            println!("{who:?} 바람 {wind}: {}초, 줄 {cuts}번, 맞음 {hits}, 쓰러짐 {downs}, 그물 {nets}번 {caught}틱, 안 깎임 {deaf}틱, 단계마다 {:?}초", (w.tick - start) / 60, spent.map(|t| t / 60));
            for (n, beats) in PHASES.iter().enumerate() {
                assert_eq!(first[n], Some(beats[0][0].0), "{who:?} {}단계", n + 1);
            }
            // 때려도 0만 뜨는 동안은 짧다.
            assert!(cuts > 0 && deaf < 60 * 2, "{who:?} {wind} {deaf}");
            let done = w.tick;
            while w.finished.is_none() {
                assert!(w.tick - done < 60 * 30, "{who:?}: 끝나지 않았다");
                w.step([w.bot(0), w.bot(1)]);
            }
            let parts: Vec<f32> = w.level.floor.as_ref().unwrap().stage.pieces.iter().filter(|p| p.phases.start == 0).map(|p| p.part).collect();
            assert_eq!(parts, [1.0; 8]);
        }
    }

    #[test]
    fn the_nest_leaves_a_way_out() {
        leaves_a_way_out(Place::Roof, |b| b.dazed == 0);
    }
}
