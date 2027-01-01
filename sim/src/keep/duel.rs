//! 그렝이와의 싸움. 삼백 년 동안 이 성을 지킨 석공은 느리고, 늘 땅을 걷는다. 자리와 겹친 공격의 일부는 옛 섬의 것이고, 몸놀림과 단계표와 곱자가 세우는 턱은 이 층의 것이다.
//! 좌표는 `boss.rs`가 맡는다: `attack`이 보는 자리는 지금 싸우는 자리의 가운데에서 잰 것이고, `step`이 보는 것은 세상의 것이다.

use glam::{Quat, Vec3};

use crate::boss::{Arena, Beat, Boss, Hazard, HazardKind, Prop, PropKind, Touch};
use crate::camera::{Shot, View};
use crate::castle::{Floor, Place};
use super::{FOOT, tale};
use crate::tale::HANDS;
use crate::heart;
use crate::heart::act::{BOLT as LINE, FEINT, FLOOD, GEARS as ROLL, HAIL, LOCK, MEDLEY, PAIR, RETREAT, RUSH, SOB as NAILS, SPIRAL, STOMP as TAMP, SWEEP as CHIP, THROW, WIND_UP};
use crate::heart::{MARBLE, MARBLES, NOTICE, perform as played, toss, turned};
use crate::arena::{Field, Stage};
use crate::level::{Level, Look};
use crate::rpg::{Element, Event};
use crate::{DT, RADIUS, World, clock, crystal};

/// 자리를 옮기는 중과 숨을 고르며 걷는 중. 단계와 상관없이 같은 번호다.
pub const CHANGE: u32 = heart::act::CHANGE;
pub const DRIFT: u32 = heart::act::DRIFT;
/// 곱자를 세운다. 앞에 ㄱ자 먹줄이 그어지고 그 자리에서 낮은 돌 턱이 올라와 길을 막는다. 다치지는 않는다.
pub const SILL: u32 = 19;
/// 먹줄이 보이는 틱, 턱이 다 오르는 틱, 서 있는 틱.
pub const LINED: u32 = 40;
pub const RISE: u32 = 12;
pub const STAND: u32 = 300;
/// 턱의 높이와 두께의 반, 팔 하나의 길이, 겨눈 사람에게서 떨어진 거리. 한 번 뛰면 넘는다.
pub const TALL: f32 = 1.0;
const THIN: f32 = 0.3;
pub const ARM: f32 = 7.0;
const BEFORE: f32 = 3.0;
/// 한꺼번에 서 있는 턱.
const MOST: usize = 3;
/// 밀고 가다 턱이나 기둥이나 바닥의 끝에서 멎어 비틀거리는 틱과, 쳐 보낼 돌에 걸려 넘어졌을 때의 틱.
const CRASH: u32 = 100;
const TRIP: u32 = 170;
/// 한 틱에 걷는 거리: 싸우며 다가갈 때, 덮개돌 밑으로 갈 때, 몸을 낮추고 다음 자리로 서둘러 건널 때, 지게를 앞세워 밀 때.
const WALK: f32 = 0.05;
const STRIDE: f32 = 0.085;
pub const HASTE: f32 = 0.15;
pub(crate) const CHARGE: f32 = 0.25;
/// 바닥을 두드리고 걷기 시작하는 틱과, 다리가 다 놓이는 틱. 그 전에 다리의 머리에 닿으면 기다린다.
const LEAVES: u32 = 55;
const BRIDGED: u32 = 120;
/// 건너와서 들머리에서 이만큼 비켜 선다. 늦은 사람이 그의 몸속에 내려서지 않는다.
const ASIDE: f32 = 7.0;
/// 곱자의 발이 몸의 앞으로 나간 거리.
pub const REACH: f32 = 0.9;
/// 처음 무릎을 꿇고 틈을 재던 자리. 첫 자리의 가운데에서 잰다.
const SEAT: Vec3 = Vec3::new(-7.0, 0.0, 6.0);
/// 도르래와 먹줄이 선 자리와 크기. 쏘아서 멈추려면 이만큼 맞혀야 한다.
pub const PERCH: f32 = 10.0;
const HOLD_HP: f32 = 30.0;
/// 멈춘 사람이 이 안에 있는 동안 멎어 있고, 떠나면 이만큼 뒤에 다시 돈다. 혼자면 그림자가 `ALONE`만큼 붙든다.
pub const HOLD: f32 = 2.2;
const LOOSE: u32 = 60;
const ALONE: u32 = 600;
/// 이만큼 혼자 붙들고 있으면 짝이 쉬는 것으로 보고 저절로 물려 있는다.
const PATIENT: u32 = 180;
/// 밀고 올 때 겨눈 사람과 이만큼은 떨어져서 달린다.
const RUN: f32 = 11.0;
/// 덮개돌을 끌어 올리는 틱, 아무도 풀지 못하면 내려놓는 틱, 줄에 묶인 틱.
pub const HAULED: u32 = 45;
const TIRED: u32 = 900;
pub const BOUND: u32 = 240;
/// 돌림 추가 도는 말뚝은 발치에 박혀 있어, 사람에게 떨어진 돌보다 이만큼 낮다.
const STAKE: f32 = 0.95;
/// 땅에 묻혀 있는 자리.
const SUNK: f32 = -60.0;

/// 단계마다 도는 동작. 셈은 `target/work/f4/layout.py`에 있다.
#[rustfmt::skip]
pub(crate) const PHASES: [&[Beat]; 10] = [
    &[&[(CHIP, 2), (THROW, 2)], &[(TAMP, 2), (THROW, 1)], &[(CHIP, 3), (TAMP, 1)], &[(TAMP, 3), (CHIP, 1)], &[(CHIP, 3), (THROW, 3)]],
    &[&[(RUSH, 2)], &[(TAMP, 2), (CHIP, 2)], &[(RUSH, 3)], &[(TAMP, 3), (CHIP, 1)], &[(CHIP, 3), (THROW, 2)], &[(TAMP, 2), (THROW, 1)]],
    &[&[(SILL, 2), (THROW, 2)], &[(RUSH, 3), (SILL, 1)], &[(TAMP, 3), (THROW, 1)], &[(LINE, 2), (THROW, 1)], &[(TAMP, 3), (SILL, 1)], &[(CHIP, 2)]],
    &[&[(SPIRAL, 2), (THROW, 1)], &[(LINE, 2), (TAMP, 2)], &[(RUSH, 3), (SILL, 1)], &[(SPIRAL, 3), (CHIP, 2)], &[(TAMP, 2), (THROW, 1)]],
    &[&[(TAMP, 2), (SPIRAL, 2)], &[(RUSH, 2), (LINE, 2)], &[(SPIRAL, 3), (LINE, 1)], &[(RUSH, 3), (SILL, 3)]],
    &[&[(HAIL, 2), (THROW, 2)], &[(RUSH, 3), (LINE, 1), (SILL, 1)], &[(SPIRAL, 3), (LINE, 2)], &[(HAIL, 3), (TAMP, 2)]],
    &[&[(NAILS, 2), (THROW, 1)], &[(TAMP, 3), (NAILS, 1)], &[(HAIL, 3), (THROW, 2)], &[(NAILS, 3), (HAIL, 1)], &[(RUSH, 2), (HAIL, 3)]],
    &[&[(FLOOD, 2), (THROW, 2)], &[(RUSH, 3), (FLOOD, 1)], &[(NAILS, 3), (LINE, 2)], &[(FLOOD, 3), (HAIL, 2)]],
    &[&[(PAIR, 2), (HAIL, 1)], &[(MEDLEY, 3), (ROLL, 2)], &[(TAMP, 3), (LINE, 2)], &[(FLOOD, 3), (SILL, 2)], &[(NAILS, 2), (SPIRAL, 1)]],
    &[&[(PAIR, 3), (ROLL, 1)], &[(HAIL, 3), (LINE, 2)], &[(RUSH, 3), (FLOOD, 1), (SILL, 1)], &[(NAILS, 3), (FLOOD, 1)]],
];

/// 동작 하나가 사람에게 읽고 하게 만드는 일의 무게. 턱은 다치지 않아 가장 가볍다.
#[cfg(test)]
pub(crate) fn weight(act: u32) -> f32 {
    if act == SILL { 1.5 } else { heart::weight(act) }
}

/// ㄱ자 턱 하나. `at`은 모서리이고, `turn`한 x와 z 쪽으로 팔이 뻗는다.
#[derive(Clone, Copy, Debug)]
pub struct Sill {
    pub at: Vec3,
    pub turn: Quat,
    /// 먹줄이 그어진 뒤의 틱.
    pub ticks: u32,
}

impl Sill {
    /// 바닥에서 올라온 정도. 0이면 먹줄뿐이다.
    pub fn risen(&self) -> f32 {
        let t = self.ticks;
        ((t.saturating_sub(LINED) as f32 / RISE as f32).min(1.0)).min((LINED + STAND + RISE).saturating_sub(t) as f32 / RISE as f32)
    }

    /// 두 팔의 가운데와 반쪽 크기. 크기는 돌리기 전의 것이다.
    pub fn arms(&self) -> [(Vec3, Vec3); 2] {
        let half = ARM / 2.0;
        [(Vec3::X * half, Vec3::new(half + THIN, TALL / 2.0, THIN)), (Vec3::Z * half, Vec3::new(THIN, TALL / 2.0, half + THIN))].map(|(off, size)| (self.at + self.turn * off, size))
    }

    /// `p`가 팔에서 떨어진 거리(m). 높이는 보지 않는다.
    fn gap(&self, p: Vec3) -> f32 {
        let far = |(mid, half): (Vec3, Vec3)| (((self.turn.inverse() * (p - mid)).abs() - half).max(Vec3::ZERO)).with_y(0.0).length();
        self.arms().map(far).into_iter().fold(f32::MAX, f32::min)
    }
}

/// `Floor::fort`의 제 칸.
#[derive(Clone, Default, Debug)]
pub struct Works {
    pub sills: [Option<Sill>; MOST],
    blocks: Vec<usize>,
    /// 도르래와 먹줄을 혼자 붙들고 있은 틱.
    held: [u32; 2],
}

/// 도르래를 내주고 난 뒤.
pub const GIVEN: u32 = HANDS + 1;

/// 몸으로 하는 일. 규칙은 그동안 그를 세워 두고, 그림은 여기서 자세를 고른다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Move {
    /// 곱자로 바닥을 다진다.
    Strike,
    /// 곱자로 돌을 긁는다.
    Scrape,
    /// 먹줄을 당겼다 놓는다.
    Snap,
    /// 곱자를 눕혀 금을 긋는다.
    Lay,
}

/// 닿기 전에 몸을 쓰기 시작하는 틱과, 닿고 나서 몸을 거두는 틱.
pub const WINDS: f32 = 22.0;
pub const EASES: f32 = 8.0;

/// 동작이 몸을 쓰는 때: 몸짓, 처음 닿는 틱, 사이, 횟수, 닿은 채 있는 틱. 겹친 다짐은 몸이 하던 일 사이에 들어간다.
fn beats(act: u32, level: u32, body: bool) -> Option<(Move, u32, u32, u32, u32)> {
    Some(match act {
        CHANGE => (Move::Strike, 41, 1, 1, 4),
        CHIP if body => (Move::Scrape, NOTICE, 1, 1, 7 * chips(level)),
        TAMP if body => (Move::Strike, 41, 50, level + 1, 4),
        TAMP => (Move::Strike, 112, 85, level + 1, 4),
        HAIL => (Move::Strike, 20, 1, 1, 4),
        NAILS => (Move::Strike, 1 + NOTICE, 80 - 6 * level, level + 1, 4),
        FLOOD => (Move::Strike, 1 + NOTICE, 100 - 8 * level, level + 1, 4),
        ROLL => (Move::Strike, 20, 80, level, 4),
        LINE => (Move::Snap, 56, 85, level, 4),
        SPIRAL => (Move::Snap, 50, 1, 1, 30 + 50 * level),
        SILL if body => (Move::Lay, WINDS as u32, 1, 1, LINED * level),
        _ => return None,
    })
}

fn chips(level: u32) -> u32 {
    3 + 2 * level
}

/// `later`틱 뒤에 하고 있을 몸짓과, 닿는 때에서 잰 틱(닿기 전이면 0보다 작다), 닿은 채 있는 틱.
pub fn gesture(b: &Boss, later: u32) -> Option<(Move, f32, f32)> {
    let acts = [(b.act, b.level, b.ticks, true)].into_iter().chain(b.over.iter().map(|o| (o.act, o.level, o.ticks, false)));
    acts.filter(|a| a.0 != CHANGE || b.phase > 0).find_map(|(act, level, ticks, body)| {
        let (kind, first, every, count, hold) = beats(act, level, body)?;
        let since = |n: u32| (ticks + later) as f32 - (first + n * every) as f32;
        (0..count).map(since).find(|s| (-WINDS..hold as f32 + EASES).contains(s)).map(|s| (kind, s, hold as f32))
    })
}

/// 지게를 앞세워 미는 동안 몸을 낮춘 정도(0~1)와, 지금 달리는 중인지.
pub fn shoving(b: &Boss) -> Option<(f32, bool)> {
    let ready = heart::wind_up(b);
    (b.act == RUSH && b.dazed == 0).then(|| {
        // 속일 때는 반만 낮춘다.
        let feint = if b.ticks > RETREAT && b.ticks <= ready { 0.5 * (std::f32::consts::PI * ((b.ticks - RETREAT) % FEINT) as f32 / FEINT as f32).sin() } else { 0.0 };
        (if b.ticks > ready { ((b.ticks - ready) as f32 / 30.0).min(1.0) } else { feint }, b.ticks > ready + WIND_UP)
    })
}

/// 지게에서 빠져 날아오른 돌인지. 아니면 갱의 비계에서 떨어지는 것이다.
pub fn thrown(h: &Hazard) -> bool {
    h.kind == HazardKind::Rock && h.size != 0.95 && h.size != crystal::SEED
}

/// 돌림 추가 돈 각도(라디안). 추가 가리키는 쪽과 그 맞은쪽으로 돌조각이 튄다.
pub fn whirled(b: &Boss, n: usize) -> f32 {
    let acts = [(b.act, b.ticks)].into_iter().chain(b.over.iter().map(|o| (o.act, o.ticks)));
    acts.filter(|a| a.0 == SPIRAL).map(|a| a.1).next().unwrap_or(0) as f32 * if n.is_multiple_of(2) { 0.023 } else { -0.023 }
}

/// 줄 끝의 추가 도는 말뚝인지. 아니면 지게에서 떨어진 돌이다.
pub fn stake(p: &Prop) -> bool {
    p.flung.is_none() && p.pos.y < STAKE
}

/// 턱이 될 상자들을 땅에 묻어 둔다. 무대를 지을 때 한 번 부른다.
pub(crate) fn quarry(l: &mut Level) {
    let size = Vec3::splat(0.5);
    let blocks = (0..MOST * 2).map(|_| l.wall(Vec3::Y * SUNK - size, Vec3::Y * SUNK + size, Look::Stage)).collect();
    let floor = l.floor_mut();
    floor.fort.duel.blocks = blocks;
}

pub(crate) fn level(l: &mut Level) {
    quarry(l);
    // 옛 섬에 열리던 과일은 이 물 위에 어울리지 않는다.
    l.fruits.clear();
    let floor = l.floor_mut();
    // 옛 불 섬의 높은 눈은 이 저수조의 천장 들보 사이에 낀다. 들보 밑으로 내려 다가선다.
    if let Some(Field { view: Some(View::Chase { shot, .. }), .. }) = floor.stage.fields.iter_mut().find(|f| f.phases.contains(&3)) {
        *shot = Shot { back: 13.5, up: 10.5, ..*shot };
    }
    let Some((b, field)) = floor.boss.as_mut().zip(floor.stage.field(0)) else { return };
    seat(b, field);
}

/// 그를 `field`의 바닥에 세운다. 사람이 들어오는 쪽을 본다.
pub(crate) fn seat(b: &mut Boss, field: &Field) {
    b.pos = field.mid + field.rot() * SEAT + Vec3::Y * super::foot::STANCE;
    (b.prev_pos, b.mark) = (b.pos, b.pos);
    b.face(field.start());
}

/// 건너온 그가 멎는 자리. 들머리의 맞은쪽으로 `ASIDE`만큼이고, 고리에서는 구멍을 돈다.
fn berth(field: &Field) -> Vec3 {
    let (floor, from) = (field.local(&[]), field.rot().inverse() * (field.start() - field.mid));
    field.mid + field.rot() * floor.land(floor.circle(from, -from, ASIDE), 4.5)
}

/// 그가 걸어 건널 길과 턱과 붙들린 도르래를 한 틱 보낸다.
pub(crate) fn step(w: &mut World) {
    let feet: Vec<Vec3> = w.players.iter().flatten().filter(|p| p.active()).map(|p| p.pos).collect();
    let solo = w.solo();
    let mut cues = vec![];
    let floor = w.level.floor_mut();
    let Some(b) = &mut floor.boss else { return };
    let phase = b.phase;
    let alive = b.hp > 0.0;
    if b.act == HANDS {
        // 말이 끝나면 도르래는 받은 사람의 것이다.
        b.act = GIVEN;
    }
    let (fighting, moving) = (b.awake && alive, b.act == CHANGE && b.phase > 0);
    if fighting && moving {
        b.mark = road(&floor.stage, b.pos, b.ticks >= BRIDGED);
    }
    // 그가 다 건너기 전에는 지나온 자리가 무너지지 않는다.
    floor.stage.held = fighting && moving && floor.stage.field(phase).is_some_and(|f| !f.holds(b.pos));
    floor.stage.still = !fighting || moving;
    // 도는 바닥에 선 것은 바닥과 함께 돈다.
    let spin = floor.stage.pieces.iter().find(|p| p.turn != 0.0 && p.phases.contains(&phase)).filter(|_| !floor.stage.still).map_or(Quat::IDENTITY, |p| Quat::from_rotation_y(p.turn * DT));
    let hub = floor.stage.center.unwrap_or_default();
    let ride = |p: &mut Vec3| *p = hub + spin * (*p - hub);
    if b.act != RUSH {
        ride(&mut b.pos);
    }
    floor.props.iter_mut().filter(|p| p.flung.is_none()).for_each(|p| ride(&mut p.pos));
    for s in floor.fort.duel.sills.iter_mut().flatten() {
        ride(&mut s.at);
        s.turn = spin * s.turn;
    }
    if fighting && b.dazed == 0 {
        let foot = b.pos.with_y(b.pos.y - b.home.y) + b.facing * REACH;
        match gesture(b, 0) {
            Some((Move::Strike, 0.0, _)) => cues.push((0, foot)),
            Some((Move::Scrape, 0.0, _)) => cues.push((1, foot)),
            Some((Move::Snap, 0.0, _)) => cues.push((2, foot + Vec3::Y * 1.5)),
            _ => {}
        }
        if b.over.iter().any(|o| o.act == THROW && hurled(o.ticks, o.level).is_some()) || b.act == MEDLEY && hurled(b.ticks, b.level).is_some() {
            cues.push((7, b.pos + Vec3::Y));
        }
    }
    cues.extend(raise(w, SILL, moving));
    let floor = w.level.floor_mut();
    let Some(b) = &floor.boss else { return };
    let (dazed, guard) = (b.dazed, b.guard);
    // 도르래와 먹줄은 멈춘 사람이 곁에 있는 동안 멎어 있다.
    let mut held = floor.fort.duel.held;
    let guards = || floor.props.iter().filter(|p| p.kind.guards());
    let alone = guards().filter(|p| p.down > 0).count() == 1;
    for p in floor.props.iter_mut().filter(|p| p.kind.guards()) {
        let count = &mut held[usize::from(p.kind == PropKind::Mirror)];
        if p.down == 0 {
            *count = 0;
        } else if !solo && feet.iter().any(|&f| (f - p.pos).with_y(0.0).length() < HOLD) {
            *count += u32::from(alone);
            p.down = p.down.max(if *count == PATIENT { ALONE } else { LOOSE });
        }
        if p.down > 0 && p.ticks > 0 && *count == 0 && p.down + 1 >= if solo { ALONE } else { LOOSE } {
            cues.push((5, p.pos));
            *count = 1;
        }
    }
    floor.fort.duel.held = held;
    if guard && dazed == 0 && floor.props.iter().filter(|p| p.kind.guards()).all(|p| p.down > 0) {
        cues.push((6, floor.boss.as_ref().map_or(Vec3::ZERO, |b| b.pos)));
    }
    for (n, at) in cues {
        w.notify(Event::Cue(8 * (FOOT as u8 + 1) + n), at);
    }
    if fighting && let Some((_, lines)) = tale::TURNS.iter().find(|t| t.0 == phase) {
        tale::call(w, lines);
    }
}

/// 곱자로 세운 턱을 한 틱 보내고, 솟은 데와 들이받은 데를 돌려준다. 첨탑의 볕뉘도 같은 턱을 세운다. `sill`은 그 싸움에서 세우는 동작의 번호이고, `moving`은 자리를 옮기는 중인지다.
pub(crate) fn raise(w: &mut World, sill: u32, moving: bool) -> Vec<(u8, Vec3)> {
    let feet: Vec<Vec3> = w.players.iter().flatten().filter(|p| p.active()).map(|p| p.pos).collect();
    let mut cues = vec![];
    let floor = w.level.floor_mut();
    let Some(b) = &mut floor.boss else { return cues };
    let alive = b.hp > 0.0;
    let fighting = b.awake && alive;
    // 밀고 오는 것은 그렝이뿐이다. 다른 싸움에서는 같은 번호가 다른 동작이다.
    let rush = b.kind == Place::Keep && b.act == RUSH;
    let was = floor.fort.duel.sills;
    let mut sills = was;
    for s in &mut sills {
        let blocked = s.is_some_and(|s| s.ticks == LINED && feet.iter().any(|&p| s.gap(p) < RADIUS + 0.3));
        *s = s.map(|s| Sill { ticks: s.ticks + u32::from(!blocked), ..s }).filter(|s| s.ticks < LINED + STAND + RISE && alive && (!moving || s.ticks > LINED));
        if let Some(s) = s.as_mut().filter(|s| s.ticks > LINED) {
            // 그가 지나가려 하거나 자리를 옮기면 제 손으로 세운 턱은 내려앉는다.
            if moving || !(rush && rams(b)) && s.gap(b.pos) < 1.2 {
                s.ticks = s.ticks.max(LINED + STAND);
            }
        }
    }
    // 겹친 동작으로도 세운다. 세기만큼 40틱 사이를 두고 하나씩이고, 돌아서서 다시 밀 때는 다시 세운다.
    let acts = [(b.act, b.level, b.ticks)].into_iter().chain(b.over.iter().map(|o| (o.act, o.level, if rush { b.ticks } else { o.ticks })));
    let due = acts.filter(|a| a.0 == sill).filter_map(|a| Some((a.1, a.2.checked_sub(if rush { lays(b, a.1) } else { 0 })?))).find(|a| a.1 % LINED == 1 && a.1 / LINED < a.0).map(|a| a.1 / LINED);
    if let Some(n) = due.filter(|_| b.dazed == 0 && fighting) && !feet.is_empty() {
        // 밀고 올 때는 겨눈 사람의 앞이고, 아니면 사람마다 돌아가며 세운다.
        let near = feet.iter().copied().min_by(|p, q| p.distance(b.pos).total_cmp(&q.distance(b.pos))).filter(|_| rush);
        let laid = lay(&floor.stage, near.unwrap_or(feet[n as usize % feet.len()]), &feet, b.pos);
        if let Some(free) = sills.iter_mut().find(|s| s.is_none()) {
            *free = laid;
        }
    }
    cues.extend(sills.iter().flatten().filter(|s| s.ticks == LINED + 1).map(|s| (3, s.at)));
    // 뒤에 숨은 사람에게 오는 것을 턱이 막아 준다.
    for h in floor.hazards.iter_mut().filter(|h| h.kind == HazardKind::Orb) {
        if sills.iter().flatten().any(|s| s.risen() == 1.0 && s.gap(h.pos) < 0.2) {
            h.life = 0;
        }
    }
    // 밀고 오다 제 턱에 박히면 비틀거리고 그 턱은 내려앉는다.
    if rush && rams(b) && let Some(s) = sills.iter_mut().flatten().find(|s| s.risen() == 1.0 && s.gap(b.pos) < b.radius) {
        s.ticks = LINED + STAND;
        b.daze(CRASH);
        cues.push((4, b.pos + b.facing));
    }
    floor.fort.duel.sills = sills;
    let blocks = floor.fort.duel.blocks.clone();
    for (n, pair) in blocks.chunks(2).enumerate() {
        for (k, &block) in pair.iter().enumerate() {
            let block = &mut w.level.blocks[block];
            match sills[n].filter(|s| s.risen() > 0.0) {
                Some(s) => {
                    let (mid, half) = s.arms()[k];
                    (block.center, block.half, block.rot) = (mid + Vec3::Y * (TALL * s.risen() - half.y), half, s.turn);
                }
                None => block.center = Vec3::Y * SUNK,
            }
        }
    }
    cues
}

/// 자리를 옮기는 그가 다음으로 디딜 데. 앞 자리에서는 가운데의 구멍을 돌아 다리의 머리로 가고, 거기서부터는 사람과 같은 길을 건넌다.
fn road(stage: &Stage, at: Vec3, bridged: bool) -> Vec3 {
    let Some(next) = stage.field(stage.phase) else { return at };
    let gate = next.paths.first().and_then(|p| p.first()).copied().unwrap_or(next.mid);
    if !bridged && gate.distance(at.with_y(gate.y)) < 3.0 {
        return at;
    }
    let old = next.phases.start.checked_sub(1).and_then(|n| stage.field(n)).filter(|f| f.holds(at) && gate.distance(at.with_y(gate.y)) > 1.5 && at.distance(next.mid) > gate.distance(next.mid));
    if let Some(f) = old {
        let inside = |p: Vec3| f.rot().inverse() * (p - f.mid);
        return (f.mid + f.rot() * f.local(&[]).circle(inside(at), inside(gate), 1.0)).with_y(at.y);
    }
    stage.guide(at).unwrap_or_else(|| berth(next)).with_y(at.y)
}

/// 밀고 올 때 턱에 먹줄을 긋기 시작하는 틱. 마지막 턱이 길을 굳히는 틱에 그어져, 비켜난 사람 대신 제가 들이받는다.
fn lays(b: &Boss, level: u32) -> u32 {
    (heart::wind_up(b) + WIND_UP - LOCK).saturating_sub(LINED * (level - 1))
}

/// `prey`의 앞에 세울 턱. 두 팔이 사람을 비켜 `from` 쪽으로 벌어져 사람은 늘 트인 쪽에 있다. 팔이 땅 밖이나 기둥으로 나가지 않는 데를 찾고, 없으면 세우지 않는다.
fn lay(stage: &Stage, prey: Vec3, feet: &[Vec3], from: Vec3) -> Option<Sill> {
    let to = (from - prey).with_y(0.0).normalize_or(Vec3::X);
    let spots = [0.0, 2.0, -3.0, 4.0, -5.0, -7.0].into_iter().flat_map(|far| [0.0, 2.5, -2.5, 5.0, -5.0].map(|aside| (far, aside)));
    let spots = spots.flat_map(|(far, aside)| [0.0, 0.5, -0.5, 1.0, -1.0, 1.6, -1.6].map(|turn| (far, aside, turn)));
    spots.map(|(far, aside, turn)| {
        let at = stage.land(prey + to * (BEFORE + far) + to.cross(Vec3::Y) * aside, 1.0);
        Sill { at, turn: Quat::from_rotation_y(turn) * Quat::from_rotation_arc(Vec3::new(1.0, 0.0, 1.0).normalize(), to), ticks: 0 }
    }).find(|s| s.gap(from) > 1.5 && feet.iter().all(|&p| s.gap(p) > 1.0) && [Vec3::X, Vec3::Z].iter().all(|&arm| (0..=4).all(|n| {
        let p = s.at + s.turn * arm * (ARM * n as f32 / 4.0);
        stage.holds(p, THIN) && stage.post(p, 0.5).is_none()
    })))
}

/// `at`에서 `way`로 가는 자동 입력의 바로 앞에 턱이 서 있거나 솟는 중이라 뛰어야 하는지.
pub(crate) fn barred(floor: &Floor, at: Vec3, way: Vec3) -> bool {
    let ahead = at + way.with_y(0.0).normalize_or_zero() * 1.3;
    way.length() > 0.1 && floor.fort.duel.sills.iter().flatten().any(|s| s.risen() > 0.0 && s.gap(ahead) < 0.8)
}

pub(crate) fn weakness(b: &Boss) -> Element {
    heart::weakness(b)
}

/// 지게를 앞세워 밀고 오는 몸에만 다친다.
pub(crate) fn rams(b: &Boss) -> bool {
    shoving(b).is_some_and(|s| s.1)
}

/// 비틀거리면 하던 일을 놓고 그 자리에 무릎을 꿇는다.
pub(crate) fn slump(b: &mut Boss) {
    b.over.clear();
    if b.dazed == 1 {
        b.chain = None;
    }
    if b.act != DRIFT {
        b.act(DRIFT);
    }
}

pub(crate) fn attack(b: &mut Boss, a: &mut Arena) {
    crystal::land(a);
    clock::machines(a);
    stones(a);
    b.guard = a.props.iter().any(|p| p.kind.guards());
    if b.guard {
        let pulley = Vec3::new(-PERCH, 1.3, 0.0);
        a.unlock(b, BOUND);
        if b.dazed > 0 {
            b.chain = Some(pulley);
            return;
        }
    }
    for l in b.layers() {
        if perform(b, a, l.act, l.level, l.ticks) {
            b.over.retain(|o| o.act != l.act);
        }
    }
    let prey = a.nearest(b.pos);
    let t = b.ticks;
    let done = match b.act {
        CHANGE => {
            b.shield = b.shield.max(5);
            let there = b.phase == 0 || a.stage.holds(b.pos, 4.0) && b.pos.distance(b.mark) < 1.0;
            if there || t < LEAVES {
                b.face(prey);
            } else {
                let to = b.mark;
                walk(b, a, to, HASTE);
            }
            if there {
                heart::taunt(b, a);
            }
            there && (t > 95 && a.gathered() || t > heart::AWAIT)
        }
        DRIFT => {
            stroll(b, a, prey);
            if t > b.pause() + 20 && b.over.is_empty() {
                b.begin(PHASES[b.phase as usize]);
                if b.form() == 1 {
                    heart::stoke(b, a);
                }
            }
            false
        }
        RUSH => rush(b, a, prey),
        PAIR => haul(b, a, prey),
        _ => {
            // 몸을 쓰기 전과 쓰는 동안에는 발을 디디고 서고, 사이사이 다가온다.
            if [0, 15, 30].iter().all(|&later| gesture(b, later).is_none()) {
                stroll(b, a, prey);
            } else {
                b.face(prey);
            }
            perform(b, a, b.act, b.level, t)
        }
    };
    if done {
        b.act(DRIFT);
    }
}

/// 땅을 밟고 `goal`로 한 틱 간다. 구멍은 돌아가고, 선 기둥은 비켜 돈다. 더 갈 데가 없으면 `false`다.
fn walk(b: &mut Boss, a: &Arena, goal: Vec3, speed: f32) -> bool {
    let goal = goal.with_y(b.home.y);
    if b.pos.distance(goal) < 0.4 {
        return false;
    }
    let mut next = if a.stage.hollow() && a.stage.holds(b.pos, 0.0) { a.stage.circle(b.pos, goal, speed) } else { b.pos.move_towards(goal, speed) };
    for &(post, wide) in &a.stage.posts {
        let (off, gap) = ((next - post).with_y(0.0), wide + b.radius * 0.8);
        if off.length() < gap {
            let out = off.normalize_or(Vec3::X);
            let side = out.cross(Vec3::Y) * speed;
            next = (post + out * gap).with_y(next.y) + if side.dot(goal - b.pos) < 0.0 { -side } else { side };
        }
    }
    b.face(next);
    b.pos = next.with_y(b.home.y);
    true
}

/// 사람 둘레의 한쪽으로 걸어가 선다. 쪽은 동작마다 바뀐다.
fn stroll(b: &mut Boss, a: &Arena, prey: Vec3) {
    let out = (b.pos - prey).with_y(0.0).normalize_or(Vec3::NEG_Z);
    let side = Quat::from_rotation_y([0.5, -0.4, 0.9, -0.8][b.beat as usize % 4]) * out;
    let goal = a.stage.land(prey + side * 7.5, 2.0);
    if !walk(b, a, goal, WALK) {
        b.face(prey);
    }
}

/// 몸을 낮춰 두 번까지 속인 뒤, 길을 보이고 지게를 앞세워 민다. 가장 세면 돌아서서 한 번 더 온다.
fn rush(b: &mut Boss, a: &mut Arena, prey: Vec3) -> bool {
    let (t, ready) = (b.ticks, heart::wind_up(b));
    let wide = b.radius * 0.7;
    let clear = |p: Vec3| a.stage.holds(p, 2.0) && a.stage.post(p, wide).is_none();
    let far = b.pos.distance(prey);
    let open = (1..(far * 2.0) as u32).all(|n| clear(b.pos.move_towards(prey, n as f32 * 0.5)));
    if t <= ready && !open {
        // 사이에 구멍이나 기둥이 있으면 곧게 밀 수 있는 데로 먼저 돌아간다.
        walk(b, a, a.stage.land(prey, 2.0), STRIDE);
    } else if t <= ready {
        b.face(prey);
        let by = if t <= RETREAT { if far < RUN { -STRIDE } else { -WALK } } else { match (t - RETREAT) % FEINT { 24..30 => 0.1, 30..36 => -0.1, _ => 0.0 } };
        let next = b.pos + b.facing * by;
        if clear(next) {
            b.pos = next;
        }
    } else if t <= ready + WIND_UP {
        if t + LOCK <= ready + WIND_UP {
            b.face(prey);
        }
        // 바닥의 끝이나 기둥까지가 밀고 갈 길이다.
        let long = (1..80).map(|n| n as f32 * 0.5).take_while(|&n| clear(b.pos + b.facing * n)).last().unwrap_or(0.0);
        b.mark = b.pos + b.facing * long;
    } else {
        b.pos = b.pos.move_towards(b.mark, CHARGE);
        let (at, reach) = (b.pos, b.radius + MARBLE);
        let stone = |p: &&mut Prop| matches!(p.kind, PropKind::Orbit(_)) && p.flung.is_none() && (p.pos - at).with_y(0.0).length() < reach;
        if let Some(p) = a.props.iter_mut().find(stone) {
            p.life = 0;
            b.daze(TRIP);
        } else if b.pos.distance(b.mark) < 0.1 {
            if b.level < 3 {
                b.daze(CRASH);
            } else {
                (b.level, b.ticks) = (1, RETREAT + FEINT);
            }
        }
    }
    false
}

/// 도르래 줄로 덮개돌을 끌어 올려 그 밑에 선다. 도는 도르래와 팽팽한 먹줄을 둘 다 멈추면 돌이 내려앉고 줄이 팔을 묶는다.
fn haul(b: &mut Boss, a: &mut Arena, prey: Vec3) -> bool {
    let t = b.ticks;
    if b.guard {
        b.face(prey);
        if t > 80 && t.is_multiple_of(70) {
            // 매달린 돌이 부딪혀 부스러기가 튄다.
            heart::fan(a, b.pos, prey, 3, 8.0);
        }
        if t > TIRED {
            a.props.iter_mut().filter(|p| p.kind.guards()).for_each(|p| p.life = 0);
        }
        return t > TIRED;
    }
    let under = Vec3::Z * if b.pos.z < 0.0 { -11.0 } else { 11.0 };
    if t < HAULED && walk(b, a, under, STRIDE) {
        // 그 밑에 다 가서야 줄을 당긴다.
        b.ticks = 1;
        return false;
    }
    b.face(prey);
    if t == HAULED {
        for (kind, x) in [(PropKind::Pinwheel, -PERCH), (PropKind::Mirror, PERCH)] {
            a.prop(kind, Vec3::new(x, 1.3, 0.0), 1.1, HOLD_HP, u32::MAX);
        }
    }
    t > HAULED + 2
}

/// 지게에서 떨어진 돌은 갈라질 때까지 남아, 때마다 쐐기가 튀며 네 쪽으로 돌조각을 뱉는다.
fn stones(a: &mut Arena) {
    for (_, element) in MARBLES {
        let kind = PropKind::Orbit(element);
        a.land(kind, 3, 900);
        let ripe: Vec<Vec3> = a.props.iter().filter(|p| p.kind == kind && p.flung.is_none() && !stake(p) && p.ticks % heart::MARBLE_BEAT == heart::MARBLE_BEAT - 1).map(|p| p.pos).collect();
        for at in ripe {
            (0..4).for_each(|n| toss(a, at, turned((n as f32 + 0.5) * std::f32::consts::FRAC_PI_2) * 7.0));
        }
    }
}

/// 지게에서 돌이 빠지는 틱이면 몇째 돌인지.
fn hurled(t: u32, level: u32) -> Option<u32> {
    (t >= 24 && (t - 24).is_multiple_of(34)).then(|| (t - 24) / 34).filter(|&n| n < level * 2)
}

/// 무대에서 벌어지는 동작을 한 틱 보낸다. 몸의 동작으로도 쓰고 겹치기도 한다. 끝났으면 `true`.
fn perform(b: &Boss, a: &mut Arena, act: u32, level: u32, t: u32) -> bool {
    let body = b.act == act;
    let odd = b.beat % 2 == 1;
    match act {
        CHIP => {
            // 곱자의 발에서 부채로 튄다. 겹치면 다진 자리에서 튄다.
            let (start, every) = if body { (NOTICE, 7) } else { (NOTICE + 2, 4) };
            let count = chips(level);
            if t >= start && (t - start).is_multiple_of(every) && (t - start) / every < count {
                let n = ((t - start) / every) as f32 - (count - 1) as f32 / 2.0;
                let way = Quat::from_rotation_y(n * if odd { 0.2 } else { -0.2 }) * b.facing * 11.5;
                if body { a.orb(b.pos.with_y(1.0), way, 0.5) } else { toss(a, b.pos, way) }
            }
            t > start + every * count + 20
        }
        TAMP => {
            let Some((_, first, every, count, _)) = beats(act, level, body) else { return true };
            if t >= first && (t - first).is_multiple_of(every) && (t - first) / every < count {
                a.ring(b.pos.with_y(0.0) + b.facing * REACH, 7.0 + level as f32);
            }
            t > first + every * (count - 1) + 12
        }
        THROW | MEDLEY => {
            // 하나씩 걸러 남아 쳐 보낼 돌이 되고 나머지는 부서진다. 사람마다 돌아가며 머리 위로 던진다.
            if let Some(n) = hurled(t, level) {
                let at = a.stage.land(a.prey[n as usize % a.prey.len()], 1.5);
                let kind = if act == MEDLEY { n / 2 % 3 } else { b.form().min(2) };
                let size = if n % 2 == 1 { 0.9 } else { MARBLES[kind as usize].0 };
                a.rock(at, size, 55);
            }
            t > 24 + 68 * level + 20
        }
        // 턱은 `step`이 세운다.
        SILL => b.act != RUSH && t > LINED * level + 20,
        _ => played(b, a, act, level, t),
    }
}

pub(crate) fn touch(b: &mut Boss, a: &mut Arena, n: usize, how: Touch, who: usize) -> bool {
    let solo = a.solo;
    let p = &mut a.props[n];
    if !p.kind.guards() {
        return heart::touch(b, a, n, how, who);
    }
    match how {
        Touch::Bubble(damage, _) => p.hp -= damage,
        Touch::Stomp | Touch::Bump => {}
        _ => p.hp = 0.0,
    }
    if p.hp <= 0.0 {
        p.hp = HOLD_HP;
        p.down = p.down.max(if solo { ALONE } else { LOOSE });
    }
    false
}

/// 자동 입력이 싸우며 풀 장치. 갈 자리와, 그쪽으로 쏘기만 하면 되는지.
pub(crate) fn aid(w: &World, i: usize, b: &Boss) -> Option<(Vec3, bool)> {
    let floor = w.level.floor.as_ref()?;
    let p = w.players[i].as_ref()?;
    let guards: Vec<&Prop> = floor.props.iter().filter(|p| p.kind.guards()).collect();
    if let ([one, two], None) = (&guards[..], heart::dodge(w, i, b)) {
        // 둘이면 하나씩 맡고, 제 것이 물려 있으면 나머지로 간다.
        let (mine, other) = if w.solo() || i == 0 { (one, two) } else { (two, one) };
        let (mine, other) = if mine.down > LOOSE && other.down == 0 { (other, mine) } else { (mine, other) };
        let at = mine.pos + (p.pos - mine.pos).with_y(0.0).normalize_or(Vec3::Z) * (HOLD - 0.4);
        // 곁에 가서 치고, 멈추면 그대로 붙들고 선다.
        return Some(if mine.down > 0 || other.down > 0 && !w.solo() || mine.pos.distance(p.pos) > 6.0 { (at, false) } else { (mine.pos, true) });
    }
    heart::aid(w, i, b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Input;
    use crate::keep::{AXIS, FOOT};
    use crate::keep::tests::{ALL, wake};
    use crate::boss::tests::{arena, field, staged};
    use crate::castle::Place;

    #[test]
    fn follows_the_curve() {
        crate::boss::tests::follows_the_curve(&PHASES, weight, 30);
    }

    /// 턱은 사람 밑에서 솟지 않고 다치게 하지 않으며, 봇은 앞을 막은 턱을 뛰어넘는다. 때가 되면 가라앉는다.
    #[test]
    fn sills_hurt_nobody_and_trap_nobody() {
        for players in ALL {
            let mut w = wake(players, 11, 0.0);
            let shore = AXIS[FOOT] + crate::heart::isles::SHORE[0];
            let i = players[0];
            // 발밑에 그어진 턱은 비킬 때까지 솟지 않는다.
            w.level.floor_mut().fort.duel.sills[0] = Some(Sill { at: shore, turn: Quat::IDENTITY, ticks: 0 });
            for &i in players {
                w.players[i].as_mut().unwrap().seat(shore + Vec3::new(1.0 + i as f32, RADIUS, 0.0), Vec3::X);
            }
            let hp = w.heroes[i].hp;
            (0..120).for_each(|_| step(&mut w));
            assert_eq!(w.level.floor_mut().fort.duel.sills[0].unwrap().ticks, LINED);
            for &i in players {
                w.players[i].as_mut().unwrap().seat(shore + Vec3::new(3.0 - i as f32, RADIUS, 3.0), Vec3::NEG_Z);
            }
            (0..60).for_each(|_| step(&mut w));
            assert_eq!(w.level.floor_mut().fort.duel.sills[0].unwrap().risen(), 1.0);
            // 턱을 마주 보고 달리다가 `barred`가 이르는 때에만 뛴다.
            w.cut_cameras();
            for _ in 0..90 {
                let input = |w: &World, i: usize| w.players[i].as_ref().map_or(Input::IDLE, |p| {
                    let floor = w.level.floor.as_ref().unwrap();
                    let jump = barred(floor, p.pos, Vec3::NEG_Z) && !p.held.jump || p.ground.is_none() && p.vel.y > 0.0;
                    Input { stick: crate::castle::walk(w, i, p.pos - Vec3::Z * 4.0 * f32::from(p.pos.z > shore.z - 2.0)), jump, ..Input::IDLE }
                });
                let now = [input(&w, 0), input(&w, 1)];
                w.step(now);
            }
            for p in w.players.iter().flatten() {
                assert!(p.pos.z < shore.z - 0.5 && p.active(), "{players:?} {}", p.pos - shore);
            }
            assert!(hp - w.heroes[i].hp < 1.0);
            (0..LINED + STAND + RISE).for_each(|_| step(&mut w));
            assert!(w.level.floor_mut().fort.duel.sills.iter().all(Option::is_none));
            assert!(w.level.floor_mut().fort.duel.blocks.clone().iter().all(|&b| w.level.blocks[b].center.y == SUNK));
        }
    }

    /// 혼자든 둘이든 봇이 이기고 두레박까지 가 층을 끝낸다. 제 턱도 거듭 들이받는다.
    #[test]
    fn beaten_by_anyone() {
        for players in ALL {
            let mut w = wake(players, 11, 0.0);
            let (mut sills, mut rams) = (0, 0);
            while w.finished.is_none() {
                let stood = w.level.floor_mut().fort.duel.sills;
                let dazed = w.level.floor_mut().boss.as_ref().map_or(0, |b| b.dazed);
                w.step([w.bot(0), w.bot(1)]);
                let floor = w.level.floor_mut();
                // 서 있던 턱이 그가 비틀거리기 시작한 틱에 내려앉았으면 제 턱을 들이받은 것이다.
                let sunk = stood.iter().zip(&floor.fort.duel.sills).any(|(old, new)| old.zip(*new).is_some_and(|(old, new)| old.risen() == 1.0 && new.ticks > old.ticks + 1));
                rams += u32::from(sunk && floor.boss.as_ref().is_some_and(|b| b.dazed > dazed));
                sills = sills.max(w.level.floor_mut().fort.duel.sills.iter().flatten().count());
                assert!(w.time() < 60 * 480, "{players:?} {:?}", w.level.floor_mut().boss.as_ref().map(|b| (b.hp, b.phase, b.act)));
            }
            println!("{players:?} {}초, 떨어짐 {}, 턱 {sills}, 들이받음 {rams}", w.time() / 60, w.falls);
            assert!(sills > 1 && rams > 1 && w.party.cleared.contains(&Place::Keep));
        }
    }

    /// 어느 단계에서 시작해도 제 발로 땅을 걷는다. 높이가 그대로이고, 발밑에 늘 디딜 것이 있으며, 한 틱에 멀리 가지 않는다. 자리가 바뀌어도 걸어서 건너간다.
    #[test]
    fn he_never_leaves_the_ground() {
        for players in ALL {
            for start in [0, 2, 4, 5, 6, 7, 8, 9] {
                let mut w = arena(Place::Keep, start, players);
                let (mut still, mut last, mut from) = (0, None, None);
                for t in 0..60 * 50 {
                    w.step([w.bot(0), w.bot(1)]);
                    let floor = w.level.floor.as_ref().unwrap();
                    let b = floor.boss.as_ref().unwrap();
                    if b.hp <= 0.0 { break }
                    let at = b.pos;
                    assert!((at.y - b.home.y).abs() < 1e-3, "{players:?} {start} {t} {at}");
                    if let Some(old) = last.replace(at) {
                        let gone: f32 = at.distance(old);
                        assert!(gone < CHARGE + 0.051, "{players:?} {start} {t} {gone} {}", b.act);
                        still = if gone < 0.01 && b.act == CHANGE { still + 1 } else { 0 };
                        assert!(still < 60 * 20, "{players:?} {start} {t} {:?}", (b.phase, at - AXIS[FOOT]));
                    }
                    let under = w.level.ground_below(at).map(|g| g.dist);
                    assert!(under.is_some_and(|d| (d - 1.5).abs() < 0.5), "{players:?} {start} {t} {:?} {under:?} {:?}", (b.phase, b.act), at - AXIS[FOOT]);
                    from = from.or(Some((b.phase, b.hp)));
                }
                let b = w.level.floor_mut().boss.as_ref().unwrap();
                println!("{players:?} {start}단계에서 {from:?} -> {:?}, 떨어짐 {}", (b.phase, b.hp), w.falls);
                assert!(b.hp < from.unwrap().1 * 0.9, "{players:?} {start}");
            }
        }
    }

    /// 혼자서도 둘이서도, 누가 놀고 있어도, 세 번의 자리 바꿈마다 싸움이 이어진다. 먼저 건너간 사람은 300틱 넘게 기다리지 않고, 늦은 사람은 그의 몸속에 내려서지 않는다.
    #[test]
    fn waits_are_short() {
        for (players, plays) in ALL.map(|p| (p, [true; 2])).into_iter().chain([[true, false], [false, true], [false; 2]].map(|plays| (ALL[2], plays))) {
            for phase in [3, 6, 8] {
                let mut w = arena(Place::Keep, phase - 1, players);
                (0..120).for_each(|_| w.step([w.bot(0), w.bot(1)]));
                let b = w.level.floor_mut().boss.as_mut().unwrap();
                b.hp = b.max * (1.0 - phase as f32 / 10.0) - 1.0;
                b.shield = 0;
                let (mut ticks, mut came) = (0, None);
                loop {
                    w.step([0, 1].map(|i| if plays[i] { w.bot(i) } else { Input::IDLE }));
                    ticks += 1;
                    let floor = w.level.floor.as_ref().unwrap();
                    let b = floor.boss.as_ref().unwrap();
                    let next = floor.stage.field(phase as u32).unwrap();
                    if came.is_none() && w.players.iter().flatten().all(|p| next.holds(p.pos)) {
                        came = Some(ticks);
                    }
                    if b.phase as usize >= phase && b.act != CHANGE {
                        for p in w.players.iter().flatten() {
                            assert!((p.pos - b.pos).with_y(0.0).length() > b.radius + RADIUS, "{players:?} {plays:?} {phase} {} {}", p.pos, b.pos);
                        }
                        assert!(floor.stage.holds(b.pos, 2.0) && floor.stage.post(b.pos, 0.2).is_none(), "{players:?} {phase} {}", b.pos);
                        break;
                    }
                    assert!(ticks < 60 * 45, "{players:?} {phase} {:?}", (b.phase, b.act, b.ticks, b.pos - AXIS[FOOT], floor.stage.guide(b.pos)));
                }
                println!("{players:?} {plays:?} {phase}단계로 {ticks}틱, 닿은 때 {came:?}");
                assert!(plays != [true; 2] || ticks - came.unwrap() <= 300);
            }
        }
    }

    /// 지게를 앞세워 밀고 오는 것을 비키면 제가 세운 턱에 박혀 비틀거리고 턱은 내려앉는다.
    #[test]
    fn a_missed_rush_hits_the_sill() {
        let mut w = staged(Place::Keep, 4, (RUSH, 1), &[0]);
        let ready = heart::wind_up(w.level.floor_mut().boss.as_ref().unwrap());
        (0..ready + WIND_UP - 5).for_each(|_| w.step([Input::IDLE; 2]));
        let b = w.level.floor_mut().boss.as_ref().unwrap();
        let (at, way) = (b.pos + b.facing * 7.0, b.facing);
        let side = at + way.cross(Vec3::Y) * 6.0;
        w.players[0].as_mut().unwrap().seat(side.with_y(side.y - 1.5 + RADIUS), -way);
        w.level.floor_mut().fort.duel.sills[0] = Some(Sill { at: at - way.cross(Vec3::Y) * ARM / 2.0, turn: Quat::from_rotation_arc(Vec3::X, way.cross(Vec3::Y)), ticks: LINED + RISE });
        let hit = (0..90).any(|_| {
            w.step([Input::IDLE; 2]);
            w.level.floor_mut().boss.as_ref().unwrap().dazed > 0
        });
        let floor = w.level.floor_mut();
        let b = floor.boss.as_ref().unwrap();
        assert!(hit && b.pos.distance(at) < 2.5 && floor.fort.duel.sills[0].unwrap().ticks >= LINED + STAND, "{hit} {} {at}", b.pos);
    }

    #[test]
    fn leaves_a_way_out() {
        crate::boss::tests::leaves_a_way_out(Place::Keep, rams);
    }

    /// 덮개돌 밑에 선 그를 봇이 풀어 준다. 풀리면 줄에 묶여 비틀거린다.
    #[test]
    fn the_capstone_comes_down() {
        for players in ALL {
            let mut w = staged(Place::Keep, 9, (PAIR, 1), players);
            let freed = (0..60 * 20).position(|_| {
                w.step([w.bot(0), w.bot(1)]);
                w.level.floor_mut().boss.as_ref().unwrap().dazed > 0
            });
            let floor = w.level.floor_mut();
            let b = floor.boss.as_ref().unwrap();
            assert!(freed.is_some(), "{players:?} {:?} {:?}", (b.act, b.ticks), floor.props);
            assert!(b.chain.is_some() && b.dazed > BOUND - 20 && !floor.props.iter().any(|p| p.kind.guards()), "{players:?} {:?}", (b.chain, b.dazed));
        }
    }

    /// 쉬는 짝은 아무도 붙들지 않는다. 혼자 붙들고 있으면 도르래가 물려, 나머지까지 제 손으로 푼다. 아무도 풀지 않아도 싸움은 이어진다.
    #[test]
    fn an_idle_partner_holds_nobody() {
        for who in [Some(0), Some(1), None] {
            let mut w = staged(Place::Keep, 9, (PAIR, 1), &[0, 1]);
            let over = (0..60 * 25).position(|_| {
                let mut press = [Input::IDLE; 2];
                if let Some(i) = who { press[i] = w.bot(i) }
                w.step(press);
                let b = w.level.floor_mut().boss.as_ref().unwrap();
                if who.is_some() { b.dazed > 0 } else { b.act != PAIR && !b.guard }
            });
            let floor = w.level.floor_mut();
            assert!(over.is_some(), "{who:?} {:?}", floor.props);
        }
    }

    /// 싸우다 떨어지면 지금 싸우는 자리로 돌아온다.
    #[test]
    fn falls_come_back_to_the_field() {
        for phase in [0, 4, 7, 9] {
            let mut w = staged(Place::Keep, phase, (DRIFT, 1), &[0]);
            (0..200).for_each(|_| w.step([Input::IDLE; 2]));
            let p = w.players[0].as_mut().unwrap();
            p.pos.y -= 5.0;
            p.ground = None;
            (0..400).for_each(|_| w.step([w.bot(0), Input::IDLE]));
            let p = w.players[0].as_ref().unwrap();
            assert!(p.active() && field(&w).holds(p.pos.with_y(field(&w).mid.y)), "{phase} {}", p.pos - AXIS[FOOT]);
        }
    }
}
