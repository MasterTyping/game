//! 방 5 "밑둥"(y 0). 갱의 바로 밑, 물 고인 저수조에 네 군데로 남은 첫 성의 기초다. 자리와 크기는 옛 `heart/isles.rs`의 것 그대로다.
//!
//! 그렝이가 쐐기를 뽑으면 딛던 데가 물로 내려앉고, 천장에 매달아 둔 널다리가 물속에 선 버팀틀 위로 내려온다. 다리목의 차단목은 널이 앉아야 들린다. 켜진 작업등이 다음 자리다. 가운데의 고리는 처음부터 사슬에 매인 채 물에 잠겨 있다가 마지막에 끌려 올라온다.
//! 이기면 천장의 들창에서 두레박이 동쪽 단으로 내려와 사람을 싣고 오른다.

use std::ops::Range;

use glam::{Quat, Vec2, Vec3};

use super::{AXIS, CELLAR, FOOT, around, turn};
use crate::camera::{Shot, View, Way};
use crate::arena::{Shape, Stage};
use crate::castle::Floor;
use crate::heart::isles::{self, BRIDGES, GATE, PEACE};
use crate::level::{Block, Level, Look};
use crate::rooms::Bot;
use crate::rpg::Event;
use crate::works::Deed;
use crate::turn::Motion;
use crate::{Input, RADIUS, World};

/// 이 방의 장치가 기억하는 것.
#[derive(Clone, Default, Debug)]
pub struct Works {
    /// 자리마다의 작업등이 켜진 정도(0~1).
    pub lit: [f32; 4],
    /// 두레박이 내려온 정도(0~1)와, 사람을 싣고 오른 정도(0~1). 다 오르면 층이 끝난다.
    pub bucket: f32,
    pub lift: f32,
    /// 차단목마다 들린 정도(0~1).
    pub open: [f32; BARS.len()],
    /// 두레박의 상자 벌과 차단목의 상자들. 놓을 때 적는다.
    set: usize,
    bars: Vec<usize>,
    /// 짝이 오기를 기다린 틱, 사람마다 두레박 밑에 선 틱.
    waited: u32,
    under: [u32; 2],
    /// 다리가 앉은 뒤 매단 줄이 천장으로 걷힌 정도(0~1). 다리의 번호로 센다.
    pub reeled: [f32; BRIDGES.len()],
    /// 조각마다 지난 틱에 옮겨 가 있던 정도. 무대가 깨기 전에는 비었다.
    was: Vec<f32>,
}

/// 알림의 번호. 쐐기가 뽑혀 바닥이 갈라짐, 무너져 물에 빠짐, 매단 다리의 줄이 풀림, 다리가 버팀틀에 앉음, 고리가 물에서 올라옴, 작업등이 켜짐, 두레박이 내려와 닿음, 사람을 싣고 오름.
pub const CRACK: u8 = 40;
pub const PLUNGE: u8 = 41;
pub const LOWER: u8 = 42;
pub const SEAT: u8 = 43;
pub const HAUL: u8 = 44;
pub const KINDLE: u8 = 45;
pub const LAND: u8 = 46;
pub const HOIST: u8 = 47;

/// 주춧돌 동쪽 단의 두레박. 여기까지 오면 층이 끝난다.
pub const EXIT: f32 = AXIS[FOOT].x + 20.0;
/// 두레박이 내려앉는 데. 아성의 가운데에서 잰다. 바닥의 받침은 돌 사이로 가라앉고, 남은 턱은 짧은 디딤널로 오른다.
pub const BUCKET: Vec3 = Vec3::new(GATE[0].x + 1.7, -0.13, 0.0);
/// 두레박 바닥의 반쪽과 윗면.
pub const PAN: [f32; 2] = [1.7, 0.235];
/// 타는 쪽에 댄 디딤널의 밑과 위. 두레박에서 잰다.
pub const GANG: [Vec3; 2] = [Vec3::new(-2.4, 0.13, 0.0), Vec3::new(-1.7, PAN[1], 0.0)];
/// 두레박이 기다리는 높이와, 사람을 싣고 오르는 높이.
pub const HUNG: f32 = 13.1;
pub const RISE: f32 = 6.0;
/// 싸움의 몸이 땅을 걸을 때 그 가운데의 높이. 몸의 반지름과 같다.
pub const STANCE: f32 = 1.5;
/// 저수조의 벽 안쪽과 바닥, 그 벽에서 문까지 내민 버팀벽의 북쪽과 남쪽.
pub const CISTERN: f32 = 62.0;
pub const BED: f32 = -5.4;
pub const SPUR: [f32; 2] = [-5.0, 9.0];
/// 물에 잠긴 고리와 동쪽 단이 놓인 깊이. 기둥의 밑돌까지 물속에 들어간다.
pub const DROWNED: f32 = 6.5;
/// 물속의 버팀틀이 기다리는 다리마다의 번호는 `isles::BRIDGES`의 것이고, 조각의 번호는 여기서부터다: 바람 여덟, 불, 물, 고리 넷.
pub const DECKS: usize = 14;
/// 매단 다리가 기다리는 높이와, 다리마다 비켜 매달린 거리. 둘째 것은 불탄 마루를 내려다보는 화면의 앞을 비운다.
pub const SLUNG: f32 = 13.0;
pub const ASIDE: [f32; 5] = [0.0, 0.0, 22.0, 0.0, 0.0];
/// 차단목: 가운데, 건너가는 쪽, 반폭. 다리 셋의 다리목과 두레박 앞이다. 다리의 번호는 여기에 하나를 더한 것이다.
pub const BARS: [(Vec3, Vec3, f32); 4] = [
    (Vec3::new(-13.7, 0.0, -24.0), Vec3::X, 3.9),
    (Vec3::new(27.0, 0.0, -8.75), Vec3::Z, 3.6),
    (Vec3::new(0.0, 0.0, 22.75), Vec3::NEG_Z, 3.6),
    (Vec3::new(19.6, 0.0, 0.0), Vec3::X, 2.3),
];
/// 단의 어느 쪽에서 와도 두레박의 타는 쪽으로 모으는 난간. 남쪽의 것이고 북쪽은 마주 본다.
pub const FUNNEL: [Vec3; 2] = [Vec3::new(17.6, 0.0, 3.95), Vec3::new(20.4, 0.0, 1.65)];
/// 짝이 오지 않아도 떠나고, 길을 막고 선 사람을 등불이 데려가기까지의 틱.
const PATIENCE: u32 = 180;
/// 작업등 둘씩이 선 자리와 등의 높이. 모두 물에 박은 장대다.
pub const LIGHTS: [[Vec3; 2]; 4] = [
    [Vec3::new(-46.5, 6.2, -27.0), Vec3::new(-21.0, 6.2, -41.0)],
    [Vec3::new(15.0, 6.4, -38.8), Vec3::new(47.0, 6.4, -38.8)],
    [Vec3::new(-10.0, 6.2, 43.0), Vec3::new(29.0, 6.2, 43.0)],
    [Vec3::new(-14.0, 6.6, 13.6), Vec3::new(14.0, 6.6, -13.8)],
];

/// 단계가 싸우는 자리의 번호. 이긴 뒤에는 고리에 머문다.
pub fn field(phase: u32) -> usize {
    match phase { 0..3 => 0, 3..6 => 1, 6..8 => 2, _ => 3 }
}

/// 다리마다의 x와 z, 있는 단계. 차단목이 선 세 다리목에서는 널이 목의 바깥에서 시작한다.
pub fn bridges() -> [([f32; 2], [f32; 2], Range<u32>); BRIDGES.len()] {
    let mut all = BRIDGES;
    all[1].0[0] = -13.45;
    all[2].1[0] = -8.5;
    all[3].1[1] = 22.5;
    all
}

/// `n`번 차단목이 길을 막고 있는지.
pub fn shut(floor: &Floor, n: usize) -> bool {
    let (stage, deck) = (&floor.stage, &floor.stage.pieces[DECKS + 1 + n]);
    match n {
        3 => floor.fort.foot.bucket < 1.0,
        _ => stage.phase < deck.phases.start || deck.phases.contains(&stage.phase) && deck.part > 0.0,
    }
}

/// 틱 사이 `t`에 두레박이 있는 자리.
pub fn pan(floor: &Floor, t: f32) -> Vec3 {
    floor.sets[floor.fort.foot.set].place(t, (AXIS[FOOT] + BUCKET, Quat::IDENTITY)).0
}

/// 막힌 차단목의 바로 앞이라 기다릴 자리인지. 자동 입력이 읽는다.
pub(crate) fn halted(floor: &Floor, p: Vec3) -> bool {
    BARS.iter().enumerate().any(|(n, &(at, dir, half))| {
        let to = p - AXIS[FOOT] - at;
        (-2.4..0.0).contains(&to.dot(dir)) && to.dot(dir.cross(Vec3::Y)).abs() < half + 0.5 && shut(floor, n)
    })
}

/// 다음 자리로 건너는 사람이 갈 쪽. 길의 조금 앞을 보되 앞을 막은 기둥이나 바위의 옆으로 비킨다. 화면이 이쪽을 보므로 앞만 눌러도 간다.
pub(crate) fn road(stage: &Stage, p: Vec3) -> Option<Vec3> {
    let way = (stage.guide(p)? - p).with_y(0.0).try_normalize()?;
    let blocking = stage.posts.iter().find_map(|&(at, wide)| {
        let to = (at - p).with_y(0.0);
        let side = way.cross(Vec3::Y);
        let off = to.dot(side);
        ((0.0..5.0).contains(&to.dot(way)) && off.abs() < wide + 1.0).then(|| to - side * off.signum() * (wide + 1.4))
    });
    blocking.map_or(Some(way), |to| to.try_normalize())
}

pub(super) fn enter() -> (Vec3, Vec3) {
    (AXIS[FOOT] + Vec3::new(-45.4, 0.0, 2.0), Vec3::X)
}

/// 도르래와 먹줄. 싸움의 `PAIR`에서 둘이 하나씩 붙든다.
pub fn perch() -> [Vec3; 2] {
    [-10.0, 10.0].map(|x| AXIS[FOOT] + Vec3::X * x)
}

pub(crate) fn lamps() -> Vec<Vec3> {
    // 문간의 두 귀퉁이. 싸우는 자리의 큰 작업등은 `LIGHTS`다.
    [[-45.8, -5.8], [-37.2, 3.8]].map(|[x, z]| AXIS[FOOT] + Vec3::new(x, 0.0, z)).into()
}

pub(crate) fn level(l: &mut Level) {
    let c = AXIS[FOOT];
    isles::build(l, c, STANCE);
    super::duel::level(l);
    // 석공의 밑둥에 수박은 없다. 새 층의 무대는 다 그렇다.
    l.fruits.retain(|f| f.pos.x < super::SPANS[CELLAR][1] + 21.0);
    // 고리와 동쪽 단은 날아오지 않는다. 물에 잠겨 있다가 올라온다.
    for piece in l.stage_mut().pieces.iter_mut().filter(|p| p.phases.start == 8 && p.phases.end == PEACE + 1) {
        piece.away = Vec3::NEG_Y * DROWNED;
    }
    // 다리는 천장에서 내려온다. 지나간 것은 물로 떨어지므로 딛지 못한다.
    for (n, ([west, east], [north, south], _)) in bridges().into_iter().enumerate().take(ASIDE.len()) {
        let piece = &mut l.stage_mut().pieces[DECKS + n];
        piece.away = Vec3::Y * SLUNG + Vec3::X * ASIDE[n];
        let (block, center, _) = &mut piece.blocks[0];
        *center = c + Vec3::new((west + east) / 2.0, center.y - c.y, (north + south) / 2.0);
        let (block, center) = (*block, *center);
        l.blocks[block].center = center;
        (l.blocks[block].half.x, l.blocks[block].half.z) = ((east - west) / 2.0, (south - north) / 2.0);
    }
    // 차단목과, 물에 박은 그 문턱. 두레박 앞의 것은 단 위에 서서 문턱이 없다.
    let mut bars = vec![];
    for (n, (at, dir, half)) in BARS.into_iter().enumerate() {
        let side = dir.cross(Vec3::Y).abs();
        let size = side * half + dir.abs() * 0.15;
        bars.push(l.wall(c + at - size, c + at + size + Vec3::Y * 1.1, Look::Unseen));
        if n < 3 {
            let size = side * half + dir.abs() * 0.25;
            l.wall(c + at - size - Vec3::Y, c + at + size - Vec3::Y * 0.04, Look::Stage);
        }
    }
    // 두레박 앞의 난간은 단과 한 조각이라 함께 올라온다.
    for s in [-1.0, 1.0] {
        let [from, to] = FUNNEL.map(|p| c + p * Vec3::new(1.0, 1.0, s));
        let rot = Quat::from_rotation_y((from.z - to.z).atan2(to.x - from.x));
        let center = from.midpoint(to) + Vec3::Y * 0.55;
        let next = l.blocks.len();
        l.stage_mut().pieces[DECKS + BRIDGES.len()].blocks.push((next, center, rot));
        l.blocks.push(Block { center, half: Vec3::new(from.distance(to) / 2.0, 0.55, 0.1), rot, look: Look::Unseen });
    }
    // 두레박: 바닥 널과 세 쪽의 난간
    let at = c + BUCKET;
    let v = Vec3::new;
    let [far, top] = PAN;
    let pan = [
        (v(-far, 0.0, -far), v(far, top, far)),
        (v(far - 0.15, top, -far), v(far, 1.1, far)),
        (v(-far, top, -far), v(far, 1.1, 0.15 - far)),
        (v(-far, top, far - 0.15), v(far, 1.1, far)),
    ].map(|(a, b)| l.wall(at + a, at + b, Look::Unseen));
    // 타는 쪽의 디딤널
    let [low, high] = GANG.map(|p| at + p);
    let (long, slope) = (low.distance(high) / 2.0, Quat::from_rotation_z((high.y - low.y).atan2(high.x - low.x)));
    l.blocks.push(Block { center: low.midpoint(high) - slope * Vec3::Y * 0.05, half: v(long, 0.05, far - 0.2), rot: slope, look: Look::Unseen });
    let pan: Vec<usize> = pan.into_iter().chain([l.blocks.len() - 1]).collect();
    let set = l.turning(&pan, Motion::Slide(Vec3::Y * HUNG), c + Vec3::X * 17.4);
    l.settle(set, 1.0);
    let foot = &mut l.floor_mut().fort.foot;
    (foot.set, foot.bars) = (set, bars);
    // 저수조의 벽과, 문이 난 버팀벽의 두 옆. 눈이 이 밖으로 나가지 않는다.
    for k in 0..36 {
        let a = 10.0 * k as f32;
        let half = Vec3::new(2.0, 15.0, (CISTERN + 4.0) * 5f32.to_radians().tan() + 0.05);
        l.blocks.push(Block { center: c + around(CISTERN + 2.0, a, 9.0), half, rot: turn(a), look: Look::Stage });
    }
    for z in SPUR {
        let inward = 0.4 * (2.0 - z).signum();
        l.wall(c + Vec3::new(-CISTERN, BED, z.min(z + inward)), c + Vec3::new(-46.6, 24.0, z.max(z + inward)), Look::Stage);
    }
    // 옛 그물은 섬들의 둘레까지만 받는다. 물은 저수조의 벽까지다.
    l.net([c.x - CISTERN - 2.0, c.x + CISTERN + 2.0], [-CISTERN - 2.0, CISTERN + 2.0], -3.9);
    // 문가의 단은 좁고 등 뒤가 버팀벽이다. 물 위로 물러나 다리가 놓인 북쪽을 본다.
    let shot = Shot { back: 10.5, up: 5.5, ahead: 6.0, aim: 1.0, lens: 62.0, solid: false };
    l.shot(c + Vec3::new(-47.5, -2.0, -12.0), c + Vec3::new(-36.0, 8.0, 5.0), View::Chase { way: Way::Line(Vec3::NEG_Z), shot });
    // 이 방은 천장이 있다. 불탄 마루를 내려다보는 화면을 그 밑으로 내린다.
    if let Some(View::Chase { shot, .. }) = &mut l.floor_mut().stage.fields[1].view {
        shot.up = 13.0;
    }
    // 이긴 뒤에는 두레박에 올라서도 들어온 쪽을 등지고 본다.
    let shot = Shot { back: 12.0, up: 6.0, ahead: 3.0, aim: 1.0, lens: 62.0, solid: false };
    let last = l.floor_mut().stage.fields.last_mut().expect("이긴 뒤의 자리다");
    // 차단목 앞에서 기다리는 데부터 이 자리다.
    (last.mid, last.shape) = (c + Vec3::X * 20.9, Shape::Box(Vec2::new(3.4, 3.5)));
    last.view = Some(View::Chase { way: Way::Line(Vec3::X), shot });
    l.shot(c + Vec3::new(19.8, 2.4, -3.0), c + Vec3::new(24.6, 12.0, 3.0), View::Chase { way: Way::Line(Vec3::X), shot });
    let reveals = &mut l.floor_mut().reveals;
    reveals.pop();
    // 문 위에서, 도는 터의 그렝이와 그 너머 갱 밑의 작업등을 함께 본다.
    reveals.push((FOOT, View::fixed(c + Vec3::new(-43.5, 9.5, 8.0), c + Vec3::new(-12.0, -0.5, -9.0))));
}

pub(crate) fn step(w: &mut World) {
    super::duel::step(w);
    let c = AXIS[FOOT];
    let floor = w.level.floor_mut();
    let Some((awake, hp)) = floor.boss.as_ref().map(|b| (b.awake, b.hp)) else { return };
    let now: Vec<f32> = floor.stage.pieces.iter().map(|p| if p.shakes() { f32::MIN_POSITIVE } else { p.part }).collect();
    let mut cues = vec![];
    let foot = &mut floor.fort.foot;
    if awake && foot.was.len() == now.len() {
        for (n, (&was, &now)) in foot.was.iter().zip(&now).enumerate() {
            let piece = &floor.stage.pieces[n];
            let at = piece.blocks.iter().map(|b| b.1.with_y(c.y)).sum::<Vec3>() / piece.blocks.len() as f32;
            // 물에서 올라오는 것은 고리의 첫 쪽이, 무너지는 것은 조각마다 저마다 알린다.
            let hauled = piece.away.y == -DROWNED;
            cues.extend(match () {
                _ if was == 0.0 && now > 0.0 => Some((CRACK, at)),
                _ if was <= f32::MIN_POSITIVE && now > f32::MIN_POSITIVE => Some((PLUNGE, at)),
                _ if was == 1.0 && now < 1.0 && !hauled => Some((LOWER, at)),
                _ if was == 1.0 && now < 1.0 && n == DECKS - 4 => Some((HAUL, c)),
                _ if was > f32::MIN_POSITIVE && now == 0.0 && (!hauled || n == DECKS - 4) => Some((SEAT, if hauled { c } else { at })),
                _ => None,
            });
        }
    }
    for (reeled, piece) in foot.reeled.iter_mut().zip(&floor.stage.pieces[DECKS..]) {
        *reeled = if piece.part == 0.0 { (*reeled + 1.0 / 90.0).min(1.0) } else { 0.0 };
    }
    foot.was = if awake { now } else { vec![] };
    let here = field(floor.stage.phase);
    for (n, lit) in foot.lit.iter_mut().enumerate() {
        if n == here && *lit == 0.0 && awake && hp > 0.0 {
            cues.push((KINDLE, c + LIGHTS[n][0]));
        }
        *lit = (*lit + if n == here { 0.02 } else { -0.01 }).clamp(0.0, 1.0);
    }
    // 들린 차단목은 비켜섰으므로 막지 않는다. 두레박 앞의 것은 단과 함께 물에서 올라온다.
    let bars: [(usize, f32); BARS.len()] = std::array::from_fn(|n| {
        let away = if !shut(floor, n) { -1000.0 } else if n == 3 { floor.stage.pieces[DECKS + 5].place().1.y } else { 0.0 };
        (floor.fort.foot.bars[n], c.y + 0.55 + away)
    });
    for n in 0..BARS.len() {
        let way = if shut(floor, n) { -0.04 } else { 0.04 };
        floor.fort.foot.open[n] = (floor.fort.foot.open[n] + way).clamp(0.0, 1.0);
    }
    bars.into_iter().for_each(|(n, y)| w.level.blocks[n].center.y = y);
    cues.into_iter().for_each(|(n, at)| w.notify(Event::Cue(n), at));
    ferry(w, hp <= 0.0);
}

/// 진 그렝이가 줄을 풀면 두레박이 내려온다. 다 타면 오르고, 짝이 오지 않으면 조금 기다렸다 떠난다.
fn ferry(w: &mut World, won: bool) {
    let c = AXIS[FOOT];
    let (signed, foot) = (w.level.floor_mut().signed, &w.level.floor_mut().fort.foot);
    let (set, down, lift) = (foot.set, foot.bucket, foot.lift);
    if !won {
        w.level.settle(set, 1.0);
        let foot = &mut w.level.floor_mut().fort.foot;
        (foot.bucket, foot.lift, foot.waited, foot.under) = (0.0, 0.0, 0, [0; 2]);
        return;
    }
    let ease = crate::camera::smooth;
    let over = |p: &crate::Player| p.active() && (p.pos - c - BUCKET).with_y(0.0).abs().max_element() < PAN[0] + RADIUS;
    if down < 1.0 {
        let next = (down + 1.0 / 240.0).min(1.0);
        // 차단목을 뛰어넘어 밑에 선 사람의 머리 위에서는 멎는다. 비키지 않으면 등불이 데려간다.
        let clear = w.turn(set, 1.0 - ease(next));
        let solo = w.solo();
        let floor = w.level.floor.as_mut().expect("밑둥의 안이다");
        for (p, under) in w.players.iter_mut().zip(&mut floor.fort.foot.under) {
            let Some(p) = p.as_mut().filter(|p| !clear && over(p)) else { *under = 0; continue };
            *under += 1;
            if *under > PATIENCE {
                *under = 0;
                p.catch(solo);
                p.safe = c + Vec3::new(17.4, RADIUS, 0.0);
            }
        }
        if clear {
            floor.fort.foot.bucket = next;
            if next == 1.0 {
                w.notify(Event::Cue(LAND), c + BUCKET);
            }
        }
        return;
    }
    let aboard = |p: &crate::Player| p.ground.is_some() && over(p) && p.pos.x > c.x + BUCKET.x - PAN[0];
    let [on, all] = [w.players.iter().flatten().filter(|p| aboard(p)).count(), w.players.iter().flatten().count()];
    let foot = &mut w.level.floor_mut().fort.foot;
    foot.waited = if on > 0 { foot.waited + 1 } else { 0 };
    if lift > 0.0 || signed && on > 0 && (on == all || foot.waited > PATIENCE) {
        let next = (lift + 1.0 / 180.0).min(1.0);
        foot.lift = next;
        if lift == 0.0 {
            w.notify(Event::Cue(HOIST), c + BUCKET);
        }
        w.turn(set, ease(next) * RISE / HUNG);
    }
}

pub(crate) fn deed(_: &mut World, _: usize, _: Deed) -> bool {
    false
}

/// 싸움은 `boss::bot`이 한다. 이긴 뒤에는 두레박으로 간다.
pub(crate) fn bot(w: &World, i: usize) -> Option<Input> {
    let (p, floor) = (w.players[i].as_ref()?, w.level.floor.as_ref()?);
    // 첫 자리에 올라서야 싸움이 시작된다.
    if let Some(goal) = floor.stage.guide(p.pos).filter(|_| floor.boss.as_ref().is_some_and(|b| b.hp > 0.0)) {
        return Some(crate::boss::travel(w, i, goal));
    }
    let b = Bot::new(w, i, p);
    if halted(floor, p.pos) {
        return Some(Input::default());
    }
    Some(b.walk(AXIS[FOOT] + BUCKET + Vec3::Z * b.lane.clamp(-0.8, 0.8)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::heart::isles::{FIRE, FIRE_HALF, RING, SHORE, WATER, WATER_HALF, WIND, WIND_ROUND};
    use crate::keep::tests::{ALL, wake};
    use crate::State;

    /// 그렝이를 `phase`에 붙들어 두고 `ticks`만큼 간다. 무대와 사람만 움직인다.
    fn hold(w: &mut World, phase: u32, ticks: u32, press: Input, mut each: impl FnMut(&World)) {
        for _ in 0..ticks {
            pin(w, phase);
            w.step([press, press]);
            each(w);
        }
    }

    fn pin(w: &mut World, phase: u32) {
        let floor = w.level.floor_mut();
        floor.hazards.clear();
        let b = floor.boss.as_mut().unwrap();
        (b.awake, b.phase, b.pos) = (true, phase, b.home + Vec3::Y * 60.0);
        b.hp = if phase < PEACE { b.max } else { 0.0 };
        b.daze(60);
    }

    /// 자리가 바뀔 때마다 다음 다리가 두 걸음의 시간 안에 놓인다. 바닥이 갈라지고, 내려앉고, 다리와 고리와 두레박이 닿는 일이 모두 한 번씩 들린다.
    #[test]
    fn waits_are_short() {
        let mut w = wake(&[0], 11, 0.0);
        hold(&mut w, 0, 5, Input::IDLE, |_| ());
        for phase in [3, 6, 8] {
            let (mut told, mut open, mut ticks) = (vec![], None, 0);
            hold(&mut w, phase, 600, Input::IDLE, |w| {
                ticks += 1;
                told.extend(w.notices.iter().filter(|n| n.tick + 1 == w.tick).filter_map(|n| if let Event::Cue(n) = n.event { Some(n) } else { None }));
                let stage = &w.level.floor.as_ref().unwrap().stage;
                if open.is_none() && stage.pieces.iter().all(|p| !p.phases.contains(&phase) || p.part == 0.0) {
                    open = Some(ticks);
                }
            });
            assert!(open.is_some_and(|t| t <= 130), "{phase} {open:?}");
            let count = |n: u8| told.iter().filter(|&&t| t == n).count();
            assert!(count(CRACK) > 0 && count(PLUNGE) > 0 && count(LOWER) == 1 && count(KINDLE) == 1, "{phase} {told:?}");
            assert_eq!(count(HAUL), usize::from(phase == 8), "{phase} {told:?}");
            assert_eq!(count(SEAT), 1 + usize::from(phase == 8), "{phase} {told:?}");
            assert_eq!(w.level.floor_mut().fort.foot.lit.map(|l| l > 0.5), std::array::from_fn(|n| n == field(phase)));
        }
    }

    /// 무너지고 내려오고 올라오는 것 곁의 어디에 멍하니 서 있어도 끼이지 않는다. 끝내 가지 않으면 방울이 다음 자리로 데려간다.
    #[test]
    fn nobody_is_crushed() {
        let spots = [
            (0, 3, vec![WIND + Vec3::X * (WIND_ROUND[0] - 1.0), WIND - Vec3::Z * 9.0, Vec3::new(-42.0, 0.0, -9.5), SHORE[0]]),
            (3, 6, vec![FIRE, FIRE + Vec3::new(-4.0, 0.0, FIRE_HALF - 1.2), FIRE - Vec3::X * (FIRE_HALF - 1.5), Vec3::new(0.0, 0.0, -24.0)]),
            (6, 8, vec![WATER + Vec3::new(-9.0, 0.0, 1.2 - WATER_HALF.y), WATER + Vec3::X * 20.0, Vec3::new(27.0, 0.0, 5.0)]),
        ];
        for (from, to, at) in spots {
            for spot in at {
                for players in [&[0][..], &[0, 1]] {
                    let mut w = wake(players, 11, 0.0);
                    hold(&mut w, from, 2, Input::IDLE, |_| ());
                    hold(&mut w, from, 260, Input::IDLE, |_| ());
                    for &i in players {
                        w.players[i].as_mut().unwrap().seat(AXIS[FOOT] + spot + Vec3::new(1.2 * i as f32, RADIUS, 0.0), Vec3::X);
                    }
                    hold(&mut w, to, 1700, Input::IDLE, |w| for p in w.players.iter().flatten() {
                        let off = p.pos - AXIS[FOOT];
                        assert!(off.y > BED - 1.0 && off.y < 12.0 || !p.active(), "{to} {spot} {off}");
                    });
                    let floor = w.level.floor.as_ref().unwrap();
                    // 물살에 실려 끝에서 떨어진 사람은 방울 속에 있을 수 있다.
                    for p in w.players.iter().flatten().filter(|p| p.active()) {
                        assert!(floor.stage.holds(p.pos, -0.5), "{from} {to} {spot} {players:?} {}", p.pos - AXIS[FOOT]);
                    }
                }
            }
        }
    }

    /// 이기기 전에는 두레박 자리에 서도 층이 끝나지 않고, 첫 자리에서 여덟 쪽 어디로 두 번 뛰고 대시해도 저수조 안에서 제자리로 돌아온다.
    #[test]
    fn no_gate_can_be_jumped() {
        let mut w = wake(&[0], 11, 0.0);
        hold(&mut w, 8, 200, Input::IDLE, |_| ());
        w.players[0].as_mut().unwrap().seat(AXIS[FOOT] + BUCKET + Vec3::Y * RADIUS, Vec3::X);
        hold(&mut w, 8, 120, Input::IDLE, |_| ());
        assert!(w.finished.is_none() && w.players[0].as_ref().unwrap().pos.x > EXIT);
        for phase in [0, 3] {
            for way in 0..8 {
                let mut w = wake(&[0], 11, 0.0);
                hold(&mut w, phase, 2, Input::IDLE, |_| ());
                let dir = Quat::from_rotation_y(way as f32 * std::f32::consts::FRAC_PI_4) * Vec3::X;
                w.players[0].as_mut().unwrap().seat(AXIS[FOOT] + SHORE[0] + Vec3::Y * RADIUS, dir);
                for t in 0..420 {
                    let on = t < 150;
                    let press = Input { stick: if on { crate::castle::walk(&w, 0, w.players[0].as_ref().unwrap().pos + dir * 8.0) } else { Default::default() }, jump: on && t % 24 < 18, dash: on && t % 24 == 20, ..Input::IDLE };
                    hold(&mut w, phase, 1, press, |w| {
                        let p = w.players[0].as_ref().unwrap();
                        let off = (p.pos - AXIS[FOOT]).with_y(0.0);
                        assert!((off.length() < CISTERN + 0.5 || !p.active()) && w.finished.is_none(), "{phase} {way} {off}");
                    });
                }
                let p = w.players[0].as_ref().unwrap();
                assert!(matches!(p.state, State::Active) && p.ground.is_some(), "{phase} {way} {}", p.pos - AXIS[FOOT]);
            }
        }
    }

    /// 자리가 바뀔 때 어디에 서 있었든 앞만 누르고 있으면, 차단목 앞에서 기다렸다가 떨어지지 않고 다음 자리에 오른다.
    #[test]
    fn holding_forward_waits_at_the_bar_and_crosses() {
        let spots = [
            (0, 3, vec![Vec3::new(-20.0, 0.0, -12.0), WIND + Vec3::Z * 11.0, WIND - Vec3::Z * 11.0, WIND - Vec3::X * 11.0]),
            (3, 6, vec![FIRE, FIRE + Vec3::new(-10.0, 0.0, -10.0), FIRE + Vec3::new(10.0, 0.0, 10.0), FIRE + Vec3::new(-10.0, 0.0, 10.0)]),
            (6, 8, vec![WATER + Vec3::new(0.0, 0.0, -6.0), WATER + Vec3::new(-16.0, 0.0, 5.0), WATER + Vec3::new(16.0, 0.0, -2.0)]),
        ];
        for (from, to, at) in spots {
            for spot in at {
                for players in [&[0][..], &[0, 1]] {
                    let mut w = wake(players, 11, 0.0);
                    hold(&mut w, from, 260, Input::IDLE, |_| ());
                    for &i in players {
                        w.players[i].as_mut().unwrap().seat(AXIS[FOOT] + spot + Vec3::new(-1.2 * i as f32, RADIUS, 0.0), Vec3::X);
                    }
                    w.cut_cameras();
                    let mut there = None;
                    for t in 0..420 {
                        hold(&mut w, to, 1, Input { stick: glam::Vec2::Y, ..Input::IDLE }, |_| ());
                        let on = |p: &crate::Player| w.level.floor.as_ref().unwrap().stage.field(to).unwrap().holds(p.pos);
                        if w.players.iter().flatten().all(on) {
                            there = Some(t);
                            break;
                        }
                        for p in w.players.iter().flatten() {
                            let off = p.pos - AXIS[FOOT];
                            assert!(p.active() && off.y > 0.2, "{from} {to} {spot} {players:?} {t} {off}");
                        }
                    }
                    assert!(there.is_some(), "{from} {to} {spot} {players:?} {:?}", w.players[0].as_ref().unwrap().pos - AXIS[FOOT]);
                }
            }
        }
    }

    /// 두레박은 밑에 선 사람을 누르지 않고 기다렸다가 비켜 세우고, 앞만 누른 사람을 싣고 올라야 층이 끝난다. 짝이 서 있기만 해도 떠난다.
    #[test]
    fn the_bucket_lands_clear_and_carries_people_up() {
        let won = |players: &[usize], at: Vec3, apart: f32| {
            let mut w = wake(players, 11, 0.0);
            hold(&mut w, 9, 300, Input::IDLE, |_| ());
            w.level.floor_mut().signed = true;
            for &i in players {
                w.players[i].as_mut().unwrap().seat(AXIS[FOOT] + at + Vec3::new(0.0, RADIUS, apart * i as f32), Vec3::X);
            }
            w.cut_cameras();
            w
        };
        let pan = |w: &World| {
            let floor = w.level.floor.as_ref().unwrap();
            w.level.blocks[floor.sets[floor.fort.foot.set].blocks[0].0].clone()
        };
        let mut w = won(&[0], BUCKET.with_y(0.0), 0.0);
        hold(&mut w, PEACE, 1000, Input::IDLE, |w| {
            let (p, pan) = (w.players[0].as_ref().unwrap(), pan(w));
            assert!(!p.active() || pan.push_out(p.pos, RADIUS - 0.1).is_none(), "{} {}", p.pos, pan.center);
        });
        assert!(w.level.floor_mut().fort.foot.bucket == 1.0 && w.finished.is_none());
        let on = Input { stick: glam::Vec2::Y, ..Input::IDLE };
        for (players, second) in [(&[0][..], on), (&[1], on), (&[0, 1], on), (&[0, 1], Input::IDLE)] {
            let mut w = won(players, Vec3::new(16.6, 0.0, -2.9), 5.8);
            for _ in 0..1000 {
                pin(&mut w, PEACE);
                w.step([on, second]);
                if w.finished.is_some() {
                    break;
                }
            }
            let rode = w.players.iter().flatten().filter(|p| p.active() && p.pos.y > RISE).count();
            assert!(w.finished.is_some() && rode == if second.stick.y > 0.0 { players.len() } else { 1 }, "{players:?} {rode} {:?}", w.players.iter().flatten().map(|p| p.pos - AXIS[FOOT]).collect::<Vec<_>>());
        }
    }

    /// 작업등의 장대는 저수조 안에 서 있고 어느 자리도, 다리도 밟지 않는다. 이기면 두레박이 내려와 둘을 태운다.
    #[test]
    fn lights_stand_clear_and_the_bucket_comes_down() {
        for at in LIGHTS.iter().flatten() {
            let out = |mid: Vec3, half: [f32; 2]| ((at.x - mid.x).abs() - half[0]).max((at.z - mid.z).abs() - half[1]);
            assert!(at.with_y(0.0).length() < CISTERN - 0.8 && at.with_y(0.0).length() > RING[0] + 0.8);
            assert!(at.with_y(0.0).distance(WIND) > WIND_ROUND[0] + 0.8 && out(FIRE, [FIRE_HALF; 2]) > 0.8 && out(WATER, WATER_HALF.into()) > 0.8 && out(SHORE[0], [SHORE[1].x, SHORE[1].z]) > 0.8, "{at}");
            assert!(bridges().iter().all(|([west, east], [north, south], _)| out(Vec3::new((west + east) / 2.0, 0.0, (north + south) / 2.0), [(east - west) / 2.0, (south - north) / 2.0]) > 0.8), "{at}");
        }
        for players in ALL {
            let mut w = wake(players, 11, 0.0);
            hold(&mut w, 9, 300, Input::IDLE, |_| ());
            assert_eq!(w.level.floor_mut().fort.foot.bucket, 0.0);
            hold(&mut w, PEACE, 300, Input::IDLE, |_| ());
            assert_eq!(w.level.floor_mut().fort.foot.bucket, 1.0);
        }
    }
}
