//! 2번 방인 듣는 방. 빌려 온 의자들이 객석처럼 둘러앉아 공주의 창을 바라보고, 둘은 그 창에서 내려다본 한 장의 그림 속을 살금살금 지난다.
//! 여기서는 발소리가 배신한다. 의자가 들으면 휘장을 떨어뜨려 듣지 않는 자리로 돌려보낸다.
//!
//! 문간은 휘장으로 막혀 있고 의자 하나만 깨어 있다. 그 앞에서 고요를 한 번 넘기면 휘장이 걷히고 나머지가 보인다.
//! 윗길의 벽감에 앉은 의자는 노래가 멎은 동안에만 듣는다. 그때는 가만히 선다.
//! 아랫길의 의자는 늘 듣는다. 한 사람이 윗길의 울리는 쇠판을 구르는 동안만 그쪽으로 귀를 돌리고, 짝은 그 등 뒤로 제 발자국을 걷는다.
//! 걸은 길은 언제나처럼 짝의 바닥을 놓는다. 그래서 서로 한 번씩 귀를 돌려 주고 길을 바꾼다. 혼자면 구른 소리가 오래 울려 스스로 지나갈 수 있다.

use std::f32::consts::FRAC_PI_2;

use glam::{Quat, Vec3};

use super::SPANS;
use super::steps::{CELL, Coil, Lane, PART};
use crate::camera::{Pose, View};
use crate::level::{Block, Level, Look, SwitchKind};
use crate::rooms::Bot;
use crate::turn::Motion;
use crate::{Event, Input, Player, RADIUS, World};

/// 둥근 객석의 축. 각도는 여기서 북쪽이 0이고 동쪽이 양수인 도다.
pub const CENTER: Vec3 = Vec3::new(SPANS[2][0] + 21.0, 0.0, 9.0);
/// 윗길의 안팎과 가운데, 아랫길의 안팎과 높이, 발자국의 반지름.
pub const TIER: [f32; 2] = [17.3, 21.7];
pub const UPPER: f32 = 19.5;
pub const PIT: [f32; 2] = [10.3, 17.3];
pub const LOW: f32 = -2.4;
pub const TREAD: f32 = 13.0;
/// 길의 끝과 문의 각도.
pub const EDGE: f32 = 66.0;
pub const DOOR: f32 = 61.0;
/// 두 길을 잇는 계단의 각도와, 밑의 반지름과, 폭의 반.
pub const STAIRS: [f32; 3] = [-54.0, 0.0, 54.0];
pub const FOOT: f32 = 12.0;
pub const HALF: f32 = 1.5;
/// 계단의 옆모습. 밑에서부터 반지름과 높이다.
pub const RISE: [(f32, f32); 4] = [(FOOT, LOW), (FOOT + 0.5, LOW + 0.08), (FOOT + 1.0, LOW + 0.24), (TIER[0], 0.0)];
/// 구르면 울리는 쇠판. 앞의 것은 앞의 의자들을, 뒤의 것은 뒤의 의자들을 부른다.
pub const GRATES: [[f32; 2]; 2] = [[-39.5, -31.0], [7.5, 16.0]];
/// 짝의 걸음이 메우는 윗길의 빈자리.
pub const GAPS: [[f32; 2]; 2] = [[-30.5, -7.0], [16.5, 40.0]];
/// 두 줄의 발자국이 시작하는 각도와 걷는 사람.
pub const LANES: [(f32, usize); 2] = [(-43.0, 1), (7.8, 0)];
/// 늘 듣는 의자가 앉은 각도와 반지름. 뒤의 줄은 거꾸로 센다.
pub const CHAIRS: [f32; 4] = [-40.0, -31.0, -22.0, -13.0];
pub const ROW: f32 = 16.1;
/// 벽감의 의자가 앉은 반지름과 듣는 각도의 끝.
pub const NICHE: f32 = 22.9;
pub const SLEEPERS: f32 = 47.0;
/// 놓이기 전의 돌판이 잠겨 있고 의자가 매달려 있는 높이. 돌판은 그물보다 한참 밑이라야 떨어진 사람이 그 위에 서지 않는다.
pub const AWAY: [f32; 2] = [-8.9, 7.0];
/// 두 길을 모두 걸으면 켜진다.
pub const PASSED: usize = 2;
/// 공주의 창에서 내려다본 서쪽 반과 온 방과 동쪽 반. 모두가 한쪽 반에 있으면 그쪽으로 몸을 기울여, 사람이 반 넘게 더 크게 보인다.
pub const WINDOWS: [Pose; 3] = [half(-1.0), Pose::new(Vec3::new(CENTER.x, 16.0, CENTER.z + 9.0), Vec3::new(CENTER.x, -1.0, CENTER.z - 12.6)), half(1.0)];
/// 한쪽 반의 그림에 넉넉히 담기는, 축을 넘어선 거리.
const OVER: f32 = 4.5;
/// 문간을 가르는 휘장과, 문간에서 홀로 깨어 있는 의자의 각도와, 그 의자가 듣기 시작하는 각도.
pub const VEIL: f32 = -46.5;
pub const TEACHER: f32 = -54.9;
const EARSHOT: f32 = -58.5;
/// 휘장이 걷히는 틱. 반쯤 걷히면 지나간다.
const DRAWN: f32 = 50.0;
/// 문간에서 부르는 노래의 틱. 배우는 동안은 짧게 부른다.
const VERSE: u32 = 120;

const fn half(side: f32) -> Pose {
    Pose { lens: 40.0, ..Pose::new(Vec3::new(CENTER.x + side * 4.0, 12.0, CENTER.z + 8.0), Vec3::new(CENTER.x + side * 8.6, -1.0, CENTER.z - 12.0)) }
}

/// 노래와 고요의 틱과, 고요의 앞에서 촛불이 꺼지며 알리는 틱.
pub const SONG: u32 = 270;
pub const HUSH: u32 = 120;
pub const WARN: u32 = 50;
/// 노래의 음 사이의 틱.
const NOTE: u32 = 30;
/// 의자가 들으며 이만큼(m) 움직이면 들킨다.
pub const LOUD: f32 = 3.5;
/// 한 번 구른 소리가 의자를 붙드는 틱: 둘일 때와 혼자일 때. 의자가 고개를 돌리는 틱.
const CALL: [u32; 2] = [90, 600];
const TURN: f32 = 30.0;

/// `Event::Cue`의 번호. 오르간의 음에 잇는다.
pub const CAUGHT: u8 = 41;
pub const STAMP: u8 = 42;
pub const HUSHED: u8 = 43;
pub const HOME: u8 = 44;
pub const NOTES: u8 = 45;
pub const UNVEIL: u8 = 54;

/// 듣는 방에서 기억할 것. 저장하지 않는다.
#[derive(Clone, Default, Debug)]
pub struct Hall {
    /// 노래가 시작한 뒤의 틱.
    pub song: u32,
    /// 사람마다 들킨 만큼(m)과, 듣는 이가 없던 마지막 자리.
    pub heard: [f32; 2],
    rest: [Option<Vec3>; 2],
    /// 줄마다 쇠판을 구른 소리가 남은 틱과, 의자가 쇠판으로 돌아앉은 만큼.
    pub call: [u32; 2],
    pub turned: [f32; 2],
    alone: bool,
    /// 문간의 고요를 넘겼는지와, 이번 고요에 들켰는지와, 휘장이 걷힌 만큼과, 휘장의 상자들.
    pub taught: bool,
    slipped: bool,
    pub drawn: f32,
    veil: Vec<usize>,
    /// 화면의 구역과 지금 보는 `WINDOWS`의 번호.
    zone: usize,
    frame: usize,
}

impl Hall {
    /// `p`를 듣는 의자. 문간에서는 홀로 깨어 있는 의자뿐이다.
    pub fn ear(&self, p: Vec3) -> Option<Ear> {
        if self.taught { return ear(p) }
        let (s, r) = polar(p);
        (r > TIER[0] - 0.4 && within([EARSHOT, VEIL], s)).then_some(Ear::Niche)
    }

    /// 노래가 멎어 벽감의 의자가 듣는지.
    pub fn hushed(&self) -> bool {
        self.song >= SONG
    }
}

/// 듣는 의자의 무리.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ear {
    Niche,
    Row(usize),
}

/// 각도 `s`, 반지름 `r`의 자리.
pub fn spot(s: f32, r: f32, y: f32) -> Vec3 {
    spot_at(CENTER, s, r, y)
}

/// 축이 `c`에 있는 방의 자리.
pub fn spot_at(c: Vec3, s: f32, r: f32, y: f32) -> Vec3 {
    let (sin, cos) = s.to_radians().sin_cos();
    c + Vec3::new(sin * r, y, -cos * r)
}

/// 각도 `s`에 놓인 것이 보는 쪽. +x가 동쪽으로 도는 쪽이고 +z가 축 쪽이다.
pub fn facing(s: f32) -> Quat {
    Quat::from_rotation_y(-s.to_radians())
}

pub fn inward(s: f32) -> Vec3 {
    facing(s) * Vec3::Z
}

/// 축에서 잰 각도와 반지름.
pub fn polar(p: Vec3) -> (f32, f32) {
    let off = (p - CENTER).with_y(0.0);
    (off.x.atan2(-off.z).to_degrees(), off.length())
}

pub fn doors() -> [Vec3; 2] {
    [-DOOR, DOOR].map(|s| spot(s, TIER[1] - 1.4, 0.0))
}

fn within([a, b]: [f32; 2], s: f32) -> bool {
    (a..=b).contains(&s)
}

/// `p`를 듣는 의자. 높이는 따지지 않는다. 날아 지나가도 들린다.
pub fn ear(p: Vec3) -> Option<Ear> {
    let (s, r) = polar(p);
    if r < TIER[0] - 0.4 {
        return (0..2).find(|&g| within(reach(g), s)).map(Ear::Row);
    }
    let still = within([-7.0, 7.0], s) || GRATES.iter().any(|&g| within(g, s));
    (s.abs() < SLEEPERS && !still).then_some(Ear::Niche)
}

/// `g`번 줄의 의자가 듣는 각도. 발자국의 길을 덮는다.
pub fn reach(g: usize) -> [f32; 2] {
    let from = LANES[g].0;
    [from - 0.6, from + (CELL / TREAD).to_degrees() + 0.4]
}

/// 고리의 한 토막. 8도마다 상자 하나로 나눈다.
pub(crate) fn arc(l: &mut Level, c: Vec3, [inner, outer]: [f32; 2], [low, high]: [f32; 2], [from, to]: [f32; 2], look: Look) {
    let count = ((to - from) / 8.0).ceil();
    let slice = (to - from) / count;
    for n in 0..count as u32 {
        let s = from + (n as f32 + 0.5) * slice;
        let half = Vec3::new(outer * (slice / 2.0).to_radians().tan(), (high - low) / 2.0, (outer - inner) / 2.0);
        l.blocks.push(Block { center: spot_at(c, s, (inner + outer) / 2.0, low.midpoint(high)), half, rot: facing(s), look });
    }
}

/// 짝의 걸음이 메우는 조각 하나. 1P의 돌판은 밑에서 솟고 2P의 의자는 위에서 내려온다.
fn part(l: &mut Level, c: Vec3, owner: usize, s: f32) -> (usize, Vec3, Quat) {
    let (at, turn, up) = (spot_at(c, s, UPPER, 0.0), facing(s), AWAY[owner]);
    let wide = (TIER[1] - TIER[0]) / 2.0;
    let mut slab = |mid: Vec3, half: Vec3| {
        l.blocks.push(Block { center: at + turn * mid + Vec3::Y * up, half, rot: turn, look: Look::Stage });
        l.blocks.len() - 1
    };
    let mut blocks = vec![slab(Vec3::NEG_Y * 0.25, Vec3::new(TIER[1] * (PART / 2.0 / UPPER).tan() + 0.01, 0.25, wide))];
    if owner == 1 { blocks.push(slab(Vec3::new(0.0, 0.8, 0.15 - wide), Vec3::new(1.0, 0.8, 0.15))) }
    let set = l.turning(&blocks, Motion::Slide(Vec3::NEG_Y * up), spot_at(c, 0.0, UPPER, 0.0));
    l.floor_mut().sets[set].steady = true;
    (set, at, turn)
}

pub(super) fn build(l: &mut Level) {
    let v = Vec3::new;
    let c = CENTER;
    let [west, east] = SPANS[2];
    tiers(l, c);
    // 의자들. 벽감의 의자는 길 밖에 있어 벽으로 막는다.
    for s in CHAIRS.into_iter().flat_map(|s| [s, -s]) {
        l.blocks.push(Block { center: spot(s, ROW, LOW + 1.3), half: v(0.8, 1.3, 0.75), rot: facing(s), look: Look::Stage });
    }
    arc(l, c, [TIER[1] + 0.1, TIER[1] + 1.1], [-12.0, 60.0], [-EDGE, EDGE], Look::Unseen);
    for s in [-EDGE, EDGE] {
        l.blocks.push(Block { center: spot(s, 16.0, 24.0) + facing(s) * Vec3::X * 0.5 * s.signum(), half: v(0.5, 36.0, 7.5), rot: facing(s), look: Look::Unseen });
    }
    for (from, to) in [(v(west - 1.0, -12.0, c.z - 24.0), v(west, 60.0, c.z + 3.0)), (v(east, -12.0, c.z - 24.0), v(east + 1.0, 60.0, c.z + 3.0)), (v(west - 1.0, -12.0, c.z + 2.0), v(east + 1.0, 60.0, c.z + 3.0))] {
        l.wall(from, to, Look::Unseen);
    }

    lanes(l, c, PASSED);
    // 두 길을 함께 막는 휘장. 매단 자리의 위로도 넘지 못한다.
    let veil = l.blocks.len();
    l.blocks.push(Block { center: spot(VEIL, 16.0, 24.0), half: v(0.2, 36.0, 7.5), rot: facing(VEIL), look: Look::Unseen });

    // 두 길의 동전. 아랫길의 것은 의자가 듣는 데 있다.
    let up = [-46.0, -26.0, -20.0, -14.0, -3.0, 3.0, 20.0, 26.0, 32.0, 44.0].map(|s| spot(s, UPPER, 0.8));
    let down = [-36.0, -27.0, -18.0, 18.0, 27.0, 36.0].map(|s| spot(s, TREAD, LOW + 0.8));
    l.floor_mut().coins.extend(up.into_iter().chain(down));
    l.add_fruit(spot(-63.0, TREAD, LOW + 0.8), true);
    l.add_fruit(spot(63.0, TREAD, LOW + 0.8), true);
    l.net([west, east], [c.z - 24.0, c.z + 3.0], LOW - 1.8);

    // 창에서 내려다본 한 장의 그림. 둘 다 언제나 이 안에 있다.
    l.both(v(west - 1.0, -20.0, c.z - 24.0), v(east + 1.0, 60.0, c.z + 4.0), View::Fixed(WINDOWS[0]));
    let zone = l.floor_mut().zones.len() - 1;
    l.floor_mut().throne.hall = Hall { zone, veil: vec![veil], ..Hall::default() };
    // 문간에서 홀로 깨어 있는 의자에서 시작해 창가로 물러난다.
    let chair = spot(TEACHER, NICHE, 1.9);
    l.floor_mut().reveals.push((2, View::glide([chair + inward(TEACHER) * 7.0 + Vec3::Y * 1.6, WINDOWS[1].eye], [chair, WINDOWS[1].target])));
    // 의자들이 모두 나가는 문을 돌아본다. 창에서 몸을 내밀어 함께 본다.
    l.beat(PASSED, 90, View::glide([WINDOWS[2].eye, WINDOWS[2].eye + v(1.0, -1.0, -1.5)], [WINDOWS[2].target, WINDOWS[2].target + v(2.5, 0.0, 0.5)]));
}

/// 윗길과 아랫길과 그 사이의 계단. 윗길에는 `GAPS`가 비었다.
pub(crate) fn tiers(l: &mut Level, c: Vec3) {
    let v = Vec3::new;
    for (from, to) in [(-EDGE, GAPS[0][0]), (GAPS[0][1], GAPS[1][0]), (GAPS[1][1], EDGE)] {
        arc(l, c, TIER, [-5.0, 0.0], [from, to], Look::Stage);
    }
    arc(l, c, PIT, [-6.0, LOW], [-EDGE, EDGE], Look::Stage);
    // 밑은 완만하게 시작한다. 한 번에 꺾이면 천천히 걷는 발이 턱에 걸린다.
    for (s, [(from, low), (to, high)]) in STAIRS.into_iter().flat_map(|s| [0, 1, 2].map(|n| (s, [RISE[n], RISE[n + 1]]))) {
        let line = Vec3::new(0.0, low - high, to - from);
        let rot = facing(s) * Quat::from_rotation_x((high - low).atan2(to - from));
        l.blocks.push(Block { center: spot_at(c, s, from.midpoint(to), low.midpoint(high)) - rot * Vec3::Y * 0.5, half: v(HALF, 0.5, line.length() / 2.0), rot, look: Look::Stage });
    }
}

/// 아랫길의 두 줄과, 그 걸음이 윗길의 빈자리에 놓는 조각. 다 걸으면 `group`이 켜진다.
pub(crate) fn lanes(l: &mut Level, c: Vec3, group: usize) {
    for (g, (from, owner)) in LANES.into_iter().enumerate() {
        let coil = Coil { axis: c.with_y(LOW), start: from.to_radians() - FRAC_PI_2, rise: 0.0, round: TREAD, side: 0.0, hand: 1.0 };
        let mut lane = Lane::new(owner, coil.at(0.0).0, Vec3::ZERO, CELL, l.switches.len());
        lane.coil = Some(coil);
        l.switch(SwitchKind::Landing, group, lane.at(CELL - 1.0).0);
        let [a, b] = GAPS[g];
        lane.parts = (0..4).map(|n| part(l, c, owner, a + (b - a) * (n as f32 + 0.5) / 4.0)).collect();
        l.floor_mut().throne.lanes.push(lane);
    }
}

pub(super) fn step(w: &mut World) {
    let solo = w.solo();
    let floor = w.level.floor.as_ref().expect("옥좌다");
    if !w.players.iter().flatten().any(|p| floor.room(p.pos) == 2) { return }
    let done: [bool; 2] = std::array::from_fn(|g| lane(w, g).done(w));
    let mut hall = std::mem::take(&mut w.level.floor_mut().throne.hall);
    // 다 지나면 의자들이 저마다 노래에 빠져 더는 듣지 않는다.
    let over = done == [true; 2];
    hall.song = if over && hall.song >= SONG - WARN { 0 } else { (hall.song + 1) % (SONG + HUSH) };
    let window = WINDOWS[1].eye;
    if !hall.taught {
        // 고요를 들키지 않고 넘기면 배운 것이다. 이어서 하거나 되살아나 이미 휘장을 지난 사람은 다시 배우지 않는다.
        let past = w.players.iter().flatten().any(|p| p.active() && polar(p.pos).0 > VEIL + 1.0);
        hall.taught = done.contains(&true) || past || hall.song == 0 && !hall.slipped;
        if hall.taught {
            w.notify(Event::Cue(UNVEIL), spot(VEIL, UPPER, 1.0));
        } else {
            // 방을 처음 보여 주는 동안에는 노래를 시작하지 않는다.
            hall.song = if w.reveal.is_some() { SONG - VERSE } else { hall.song.max(SONG - VERSE) };
        }
        hall.slipped &= hall.song != SONG;
    }
    hall.drawn = if hall.taught { (hall.drawn + 1.0 / DRAWN).min(1.0) } else { 0.0 };
    if hall.drawn > 0.5 { hall.veil.drain(..).for_each(|n| w.level.blocks[n].center.y += 200.0) }
    if hall.song == SONG {
        w.notify(Event::Cue(HUSHED), window);
    } else if hall.song < SONG && hall.song.is_multiple_of(NOTE) {
        w.notify(Event::Cue(NOTES + (hall.song / NOTE) as u8), window);
    }
    let left = solo && !std::mem::replace(&mut hall.alone, solo);
    for g in 0..2 {
        let [a, b] = GRATES[g];
        let stamped = w.players.iter().flatten().any(|p| {
            let (s, r) = polar(p.pos);
            let steps = p.vel.with_y(0.0).length() > 1.0 || p.prev_pos.y - p.pos.y > 0.02;
            p.active() && p.ground.is_some() && r > TIER[0] && within([a, b], s) && steps
        });
        if stamped && !done[g] && hall.call[g] + 20 < CALL[usize::from(solo)] {
            w.notify(Event::Cue(STAMP), spot((a + b) / 2.0, UPPER, 0.0));
        }
        hall.call[g] = if done[g] { 0 } else if stamped || left && hall.call[g] > 0 { CALL[usize::from(solo)] } else { hall.call[g].saturating_sub(1) };
        let was = hall.turned[g];
        hall.turned[g] = (was + if hall.call[g] > 0 { 1.0 } else { -1.0 } / TURN).clamp(0.0, 1.0);
        if was > 0.0 && hall.turned[g] == 0.0 && !done[g] {
            w.notify(Event::Cue(HOME), spot(CHAIRS[1] * [1.0, -1.0][g], ROW, LOW + 1.5));
        }
    }
    for (i, p) in w.players.iter_mut().enumerate() {
        let Some(p) = p.as_mut().filter(|p| p.active()) else { hall.heard[i] = 0.0; continue };
        let ear = hall.ear(p.pos);
        if ear.is_none() && p.ground.is_some() && w.level.firm(p.pos - Vec3::Y * RADIUS) { hall.rest[i] = Some(p.pos) }
        let open = match ear {
            Some(Ear::Niche) => hall.hushed() && !over,
            Some(Ear::Row(g)) => hall.turned[g] == 0.0 && !done[g],
            None => false,
        };
        let moved = p.pos.distance(p.prev_pos);
        // 듣지 않는 동안에는 잊는다. 길 밖으로 물러난 사람은 천천히 잊어, 조금씩 걸어 들어가지 못한다.
        hall.heard[i] = if open { hall.heard[i] + if moved < 1.0 { moved } else { 0.0 } } else if ear.is_some() { 0.0 } else { (hall.heard[i] - 0.05).max(0.0) };
        if hall.heard[i] > LOUD {
            hall.heard[i] = 0.0;
            hall.slipped = true;
            if let Some(rest) = hall.rest[i] { p.safe = rest }
            p.catch(solo);
            let at = p.pos;
            w.notices.push(crate::rpg::Notice { tick: w.tick, event: Event::Cue(CAUGHT), pos: at });
        }
    }
    let off = |p: &Player| if p.active() { p.pos } else { p.safe }.x - CENTER.x;
    let [low, high] = [f32::min as fn(f32, f32) -> f32, f32::max].map(|pick| w.players.iter().flatten().map(off).reduce(pick).unwrap_or(0.0));
    // 축을 오가는 사람 때문에 화면이 흔들리지 않게, 한 번 고른 그림은 2m를 더 견딘다.
    let fits = |edge: f32| [high < edge, true, low > -edge];
    if hall.frame == 1 || !fits(OVER)[hall.frame] {
        let near = fits(OVER - 2.0);
        hall.frame = if near[0] { 0 } else if near[2] { 2 } else { 1 };
    }
    let floor = w.level.floor_mut();
    floor.zones[hall.zone].view = View::Fixed(WINDOWS[hall.frame]);
    floor.throne.hall = hall;
}

/// `g`번 줄의 발자국.
pub fn lane(w: &World, g: usize) -> &Lane {
    let lanes = &w.level.floor.as_ref().expect("옥좌다").throne.lanes;
    &lanes[lanes.len() - 2 + g]
}

/// 제 발자국을 걷고, 짝이 걸을 때는 쇠판을 굴러 의자를 부른다. 혼자면 구르고 나서 스스로 걷는다.
pub(super) fn bot(b: &Bot) -> Input {
    let w = b.w;
    let hall = &w.level.floor.as_ref().expect("옥좌다").throne.hall;
    // 문간에서는 의자 앞에서 고요를 기다린다.
    if !hall.taught || hall.drawn < 0.6 && polar(b.p.pos).0 < VEIL { return go(b, true, -51.0 - b.lane, false) }
    let Some(g) = (0..2).find(|&g| !lane(w, g).done(w)) else { return go(b, true, if polar(b.p.pos).0 > DOOR - 3.0 { DOOR } else { DOOR - 1.0 }, true) };
    let owner = LANES[g].1;
    let calls = |needed: u32| {
        let (from, middle) = (GRATES[g], (GRATES[g][0] + GRATES[g][1]) / 2.0);
        let near = within(from, polar(b.p.pos).0) && polar(b.p.pos).1 > TIER[0];
        // 판 위를 오가며 구른다.
        (hall.call[g] < needed).then(|| go(b, true, if near { middle + if w.tick / 24 % 2 == 0 { 2.4 } else { -2.4 } } else { middle }, !near))
    };
    // 짝이 빈자리 너머에 남았으면, 짝이 의자 사이로 돌아올 때까지 대신 구른다.
    let beyond = |p: &Player| { let (s, r) = polar(p.pos); s > if r > TIER[0] { GAPS[g][0] } else { LANES[g].0 } };
    let astray = w.players[1 - b.i].as_ref().is_some_and(|m| m.active() && beyond(m)) && !beyond(b.p);
    if !w.solo() && (owner != b.i || astray) {
        return calls(u32::MAX).expect("늘 구른다");
    }
    let lane = lane(w, g);
    let safe = hall.turned[g] > 0.0;
    if w.solo() && (lane.lit < 0.5 || !safe) && let Some(to) = calls(if polar(b.p.pos).1 < TIER[0] { 60 } else { 300 }) { return to }
    let s = |far: f32| LANES[g].0 + (far / TREAD).to_degrees();
    match lane.lead {
        Some(i) if i == b.i && lane.lit > 0.0 => if safe { go(b, false, s(CELL + 0.4), false) } else { b.walk(b.p.pos) },
        // 의자가 돌아앉을 때까지 길 앞에서 기다린다.
        _ => go(b, false, if safe { s(lane.lit.clamp(0.3, CELL - 0.4)) } else { s(-0.9) }, false),
    }
}

/// 윗길(`up`)이나 아랫길의 각도 `s`로 간다. 길이 다르면 계단으로 옮긴다. `sway`면 둘이 비켜 걷는다.
fn go(b: &Bot, up: bool, s: f32, sway: bool) -> Input {
    let (at, r) = polar(b.p.pos);
    let feet = b.feet();
    let hall = &b.w.level.floor.as_ref().expect("옥좌다").throne.hall;
    // 고요가 오기 전에 멈춘다.
    let hush = hall.song + 20 > SONG && hall.ear(b.p.pos) == Some(Ear::Niche) && !(0..2).all(|g| lane(b.w, g).done(b.w));
    if hush && b.p.ground.is_some() { return b.walk(b.p.pos) }
    let round = |to: f32, r: f32| {
        let next = at + (to - at).clamp(-9.0, 9.0);
        tread(b, spot(next, r, 0.0))
    };
    let (high, low) = (r > TIER[0] && feet.y > -0.5, feet.y < LOW + 0.3);
    let mid = UPPER + if sway { b.lane * 0.8 } else { 0.0 };
    // 윗길로 `to`까지. 빈자리는 노래가 넉넉히 남았을 때 달려 뛰어넘는다.
    let open = |from: f32, to: f32| GAPS.into_iter().enumerate().filter(move |&(g, _)| !lane(b.w, g).done(b.w)).map(|(_, gap)| gap).filter(move |gap| (from.min(to)..from.max(to)).contains(&gap[0].midpoint(gap[1]))).min_by(|a, b| (a[0] - from).abs().total_cmp(&(b[0] - from).abs()));
    let cross = |to: f32, r: f32| {
        let Some([a, z]) = open(at, to) else { return round(to, r) };
        if b.p.ground.is_some() && hall.song + 80 > SONG { return b.walk(b.p.pos) }
        let way = (to - at).signum();
        let left = (if way > 0.0 { a - at } else { at - z }).to_radians() * UPPER;
        let fast = b.p.vel.dot(facing(at) * Vec3::X * way);
        let back = b.p.ground.is_some() && left < 3.6 && fast < 10.0 - left * 2.8;
        if left > 4.6 { return round(to, r) }
        Input { jump: b.hop(left < 0.5), ..b.walk(spot(at + if back { -10.0 } else { 10.0 } * way, UPPER, 0.0)) }
    };
    if up && !low && r > TIER[0] - 0.5 && (high || open(at, s).is_some()) { return cross(s, mid) }
    let heard = |from: f32, to: f32| (0..2).any(|g| !lane(b.w, g).done(b.w) && hall.turned[g] == 0.0 && (from.min(to)..from.max(to)).contains(&reach(g)[0].midpoint(reach(g)[1])));
    // 듣는 의자의 줄 너머로 떨어졌으면, 윗길로 돌아 가운데 계단으로 내려온다.
    if !up && r < TIER[0] && heard(at, s) && !(0..2).any(|g| within(reach(g), at)) { return go(b, true, 0.0, false) }
    if low && !up && r < PIT[1] {
        // 줄지은 의자 사이에서는 먼저 길로 나오고, 가운데 계단은 안쪽으로 돈다.
        return if r > TREAD + 1.4 { tread(b, spot(at, TREAD, 0.0)) } else { round(s, if at.abs() < 15.0 && at * s < 0.0 { FOOT - 0.8 } else { TREAD }) };
    }
    // 가장 가까이 돌아가는 계단. 듣는 의자 앞은 지나지 않고, 뛰어넘어야 하는 길은 돌아갈 데가 없을 때만 간다.
    let leap = |from: f32, to: f32| if open(from, to).is_some() { 60.0 } else { 0.0 };
    let far = |to: f32| (to - at).abs() + (to - s).abs() + if high { leap(at, to) } else if heard(at, to) { 500.0 } else { 0.0 } + if up { leap(to, s) } else if heard(to, s) { 500.0 } else { 0.0 };
    let stair = STAIRS.into_iter().min_by(|a, b| far(*a).total_cmp(&far(*b))).expect("계단이 있다");
    let on = (at - stair).to_radians().sin().abs() * r < HALF - 0.4;
    if on {
        return tread(b, spot(stair, if up { UPPER } else { FOOT - 0.2 }, 0.0));
    }
    // 계단의 옆구리에 걸리지 않게 안쪽으로 먼저 돌아 든다.
    if low && r > FOOT + 0.1 && (at - stair).abs() < 14.0 { return tread(b, spot(at, FOOT - 0.3, 0.0)) }
    if high { cross(stair, UPPER - 0.8) } else { round(stair, FOOT - 0.3) }
}

/// 앞이 비었으면 멈춰 기다리며 걷는다.
fn tread(b: &Bot, goal: Vec3) -> Input {
    let to = (goal - b.p.pos).with_y(0.0);
    let ahead = b.p.pos + to.normalize_or_zero() * to.length().min(0.9 + b.p.vel.with_y(0.0).length() * 0.12);
    let hole = b.p.ground.is_some() && b.w.level.ground_below(ahead).is_none_or(|g| g.dist > RADIUS + 1.6);
    // 헛디뎌 떨어지면 한 번 더 뛴다.
    let again = b.p.ground.is_none() && b.p.vel.y < -1.0 && !b.p.held.jump && b.w.level.ground_below(b.p.pos).is_none_or(|g| g.dist > 5.0);
    if hole { b.walk(b.p.pos) } else { Input { jump: again, ..b.walk(goal) } }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::castle::Floor;
    use crate::rpg::Ware;
    use crate::throne::steps::tests::{dice, wild, world as banquet};

    const IDLE: Input = Input::IDLE;

    fn floor(w: &World) -> &Floor {
        w.level.floor.as_ref().unwrap()
    }

    fn hall(w: &World) -> &Hall {
        &floor(w).throne.hall
    }

    fn who(w: &World, i: usize) -> &Player {
        w.players[i].as_ref().unwrap()
    }

    fn put(w: &mut World, i: usize, feet: Vec3) {
        w.players[i].as_mut().unwrap().seat(feet + Vec3::Y * RADIUS, Vec3::X);
        w.step([IDLE; 2]);
    }

    fn wait(w: &mut World, ticks: u32) {
        (0..ticks).for_each(|_| w.step([IDLE; 2]));
    }

    fn done(w: &World) -> bool {
        w.level.group_on(PASSED, w.tick)
    }

    /// 문을 막 지나 듣는 방에 선 세계.
    fn world(players: &[usize]) -> World {
        let mut w = banquet(players);
        w.reveal = None;
        for &i in players { put(&mut w, i, spot(-60.0 + i as f32 * 3.0, UPPER, 0.0)) }
        w
    }

    /// `g`번 줄까지 다 걸은 것으로 친다.
    fn finish(w: &mut World, lanes: usize) {
        for g in 0..lanes {
            let n = lane(w, g).switch;
            w.level.switches[n].on_until = u32::MAX;
        }
        // 문간은 `the_porch_teaches_the_hush`가 본다.
        w.level.floor_mut().throne.hall.taught = true;
        wait(w, 150);
    }

    fn at(w: &World) -> Vec<(f32, f32, f32)> {
        w.players.iter().flatten().map(|p| { let (s, r) = polar(p.pos); (s, r, p.pos.y) }).collect()
    }

    /// 1P만, 2P만, 둘이, 그리고 한 사람이 떠났다 돌아와도 듣는 방을 지난다. 들키지 않고, 멈춰 기다리는 시간은 짧고, 몸은 늘 화면 안에 있고, 문이 열리는 것을 본다.
    #[test]
    fn the_hall_is_crossed_by_anyone() {
        let runs = [(&[0][..], None), (&[1], None), (&[0, 1], None)].into_iter().chain([0, 1].into_iter().flat_map(|i| (0..16).map(move |t| (&[0, 1][..], Some((i, 40 + t * 60))))));
        for (who, gone) in runs {
            let mut w = world(who);
            let from = w.tick;
            let (mut still, mut longest, mut seen, mut caught) = ([0u32; 2], 0, false, 0);
            while w.room() == Some(2) {
                if let Some((i, t)) = gone {
                    if w.tick - from == t { w.leave(i) }
                    if w.tick - from == t + 240 { w.join(i) }
                }
                w.step([w.bot(0), w.bot(1)]);
                seen |= done(&w) && w.reveal.is_some() && !w.paused();
                caught += w.notices.iter().filter(|n| n.tick == w.tick && n.event == Event::Cue(CAUGHT)).count();
                assert!(w.tick - from < 60 * 70, "{who:?} {gone:?} {:.1?} {:?} {:?}", at(&w), hall(&w), [0, 1].map(|g| (lane(&w, g).lit, lane(&w, g).done(&w))));
                for (i, p) in w.players.iter().enumerate().filter_map(|(i, p)| Some((i, p.as_ref()?))) {
                    if w.paused() || w.room() != Some(2) { continue }
                    still[i] = if (p.pos - p.prev_pos).with_y(0.0).length() < 0.02 { still[i] + 1 } else { 0 };
                    longest = longest.max(still[i]);
                    let c = &w.cameras[i];
                    if w.reveal.is_some() || w.tick - from < 120 { continue }
                    assert!(crate::camera::report::sees([c.eye(), c.target()], c.pose().lens, 16.0 / 9.0, p.pos), "{who:?} {gone:?} 화면 밖 {:.1?} {} {:?}", at(&w), w.tick - from, w.cameras[i].pose());
                }
            }
            println!("{who:?} {gone:?} {:.1}초, 가장 오래 선 틱 {longest}, 들킨 수 {caught}, 떨어진 수 {}, 문이 열리는 화면 {seen}", (w.tick - from) as f32 / 60.0, w.falls);
            assert!(w.falls == 0 && caught == 0 && longest < 300 && seen, "{who:?} {gone:?} {longest} {caught} {} {seen}", w.falls);
        }
    }

    /// 귀를 돌리지 않으면 아랫길을 걸을 수 없다. 모든 능력과 장화가 있어도 두 길을 다 걷지 않으면 문이 열리지 않는다.
    #[test]
    fn nothing_opens_the_door_while_the_chairs_listen() {
        let mut heard = 0;
        for (g, who, seed) in (0..2).flat_map(|g| [&[0][..], &[1], &[0, 1]].into_iter().flat_map(move |who| (0..16u32).map(move |s| (g, who, s)))) {
            let mut w = world(who);
            w.party.wares.push(Ware::Boots);
            let n = lane(&w, 1 - g).switch;
            w.level.switches[n].on_until = u32::MAX;
            wait(&mut w, 100);
            for &i in who {
                let start = [spot(DOOR - 3.0, UPPER, 0.0), lane(&w, g).at(-1.0).0, lane(&w, g).at(4.0).0, spot(0.0, UPPER, 0.0)][(seed as usize + i) % 4];
                put(&mut w, i, start);
            }
            let mut roll = dice(seed + g as u32 * 101 + 1);
            let mut inputs = [IDLE; 2];
            for t in 0..60 * 25 {
                // 아무도 쇠판을 구르지 못하게 소리를 지운다.
                let h = &mut w.level.floor_mut().throne.hall;
                (h.call, h.turned) = ([0; 2], [0.0; 2]);
                if t % 12 == 0 {
                    for &i in who {
                        // 셋 가운데 둘은 길을 따라 걸으려 한다.
                        let along = facing(polar(who_pos(&w, i)).0) * Vec3::X * if roll(3) == 0 { 0.0 } else { 0.8 };
                        inputs[i] = wild(&w, i, &mut roll, along);
                    }
                }
                w.step(inputs);
                heard += w.notices.iter().filter(|n| n.tick == w.tick && n.event == Event::Cue(CAUGHT)).count();
                if w.room() != Some(2) { break }
                assert!(!lane(&w, g).done(&w) && lane(&w, g).lit < 5.5 && !done(&w), "{g} {who:?} {seed} {}", lane(&w, g).lit);
            }
        }
        assert!(heard > 200, "{heard}");
    }

    fn who_pos(w: &World, i: usize) -> Vec3 {
        who(w, i).pos
    }

    /// 조금씩 걸어 들어갔다 물러나기를 되풀이해도 길을 끝내지 못한다. 가만히 선 사람은 언제나 들키지 않는다.
    #[test]
    fn a_creeper_is_heard_and_a_still_one_never_is() {
        for g in 0..2 {
            let mut w = world(&[LANES[g].1]);
            let i = LANES[g].1;
            finish(&mut w, g);
            let start = lane(&w, g).at(-1.2).0;
            put(&mut w, i, start);
            let mut inside = true;
            for t in 0..60 * 60 {
                if t % 150 == 0 { inside = !inside }
                let goal = lane(&w, g).at(if inside { 12.0 } else { -1.6 }).0;
                let mut inputs = [IDLE; 2];
                // 들킬 만큼 가기 전에 서서 기다렸다가 물러난다.
                let stop = inside && hall(&w).heard[i] > LOUD - 0.5;
                if !stop { inputs[i] = Bot::new(&w, i, who(&w, i)).walk(goal) }
                w.step(inputs);
                assert!(!lane(&w, g).done(&w) && lane(&w, g).lit < 5.5, "{g} {t} {}", lane(&w, g).lit);
            }
        }
        for s in [-44.0, -36.0, -20.0, -10.0, 10.0, 30.0, 43.0] {
            for (r, y) in [(UPPER, 0.0), (TREAD, LOW)] {
                let mut w = world(&[0]);
                finish(&mut w, 1);
                put(&mut w, 0, spot(s, r, y));
                for _ in 0..(SONG + HUSH) * 2 {
                    w.step([IDLE; 2]);
                    assert!(who(&w, 0).active() || (r, true) == (UPPER, within(GAPS[1], s)), "{s} {r}");
                }
            }
        }
    }

    /// 문간의 고요를 가만히 넘겨야 휘장이 걷힌다. 움직이면 들키고 다시 배운다. 휘장은 뛰어도 넘지 못한다.
    #[test]
    fn the_porch_teaches_the_hush() {
        for people in [&[0][..], &[1], &[0, 1]] {
            let mut w = world(people);
            let mut caught = 0;
            let mut roll = dice(people.len() as u32 + 3);
            for t in 0..(VERSE + HUSH) * 3 {
                let i = people[0];
                if hall(&w).song == SONG - 1 { put(&mut w, i, spot(-57.0, UPPER, 0.0)) }
                let mut inputs = [IDLE; 2];
                if hall(&w).hushed() {
                    // 의자 앞을 끝에서 끝까지 두 번 걸으면 들킨다.
                    inputs[i] = Bot::new(&w, i, who(&w, i)).walk(spot(if hall(&w).song - SONG < 50 { -48.0 } else { -57.0 }, UPPER, 0.0));
                } else {
                    inputs[i] = wild(&w, i, &mut roll, facing(VEIL) * Vec3::X);
                }
                w.step(inputs);
                caught += w.notices.iter().filter(|n| n.tick == w.tick && n.event == Event::Cue(CAUGHT)).count();
                assert!(!hall(&w).taught && at(&w).iter().all(|p| p.0 < VEIL), "{people:?} {t} {:.1?}", at(&w));
            }
            assert!(caught >= 2, "{caught}");
            let from = w.tick;
            while !hall(&w).taught {
                w.step([IDLE; 2]);
                assert!(w.tick - from < (VERSE + HUSH) * 2, "{people:?} {:?}", hall(&w));
            }
            wait(&mut w, DRAWN as u32);
            assert!(hall(&w).veil.is_empty() && hall(&w).drawn == 1.0);
        }
    }

    /// 고요는 늘 알린 뒤에 오고, 알리는 것을 본 뒤에도 멈출 틈이 있다. 고요에 걸으면 들켜서, 듣지 않던 가까운 자리로 돌아간다.
    #[test]
    fn a_step_in_the_hush_is_heard_and_sent_back() {
        assert!(WARN >= 45);
        for i in 0..2 {
            let mut w = world(&[0, 1]);
            finish(&mut w, 1);
            put(&mut w, 1 - i, spot(-60.0, UPPER, 0.0));
            put(&mut w, i, spot(-31.6, UPPER, 0.0));
            w.level.floor_mut().throne.hall.song = SONG - 40;
            let mut walked = 0.0;
            let mut ticks = 0;
            while who(&w, i).active() {
                let mut inputs = [IDLE; 2];
                if hall(&w).hushed() { inputs[i] = Bot::new(&w, i, who(&w, i)).walk(spot(polar(who_pos(&w, i)).0 + 5.0, UPPER, 0.0)) }
                w.step(inputs);
                if hall(&w).hushed() { walked += who(&w, i).pos.distance(who(&w, i).prev_pos) }
                ticks += 1;
                assert!(ticks < 200, "{:?} {}", at(&w), hall(&w).heard[i]);
            }
            assert!(walked > LOUD - 0.1 && walked < LOUD + 1.0, "{walked}");
            wait(&mut w, 200);
            let (s, r) = polar(who_pos(&w, i));
            assert!(who(&w, i).active() && ear(who_pos(&w, i)).is_none() && r > TIER[0] && within([-34.0, -29.0], s) && w.falls == 0, "{s} {r}");
        }
    }

    /// 한 번 구른 소리는 짝이 길을 다 걷기에 모자라지만, 혼자면 돌아가서 걷기에 넉넉하다. 구르는 동안 짝을 떠나보내도 남은 사람은 갇히지 않는다.
    #[test]
    fn a_stamp_draws_the_chairs_and_wears_off() {
        for (players, held) in [(&[0, 1][..], 90), (&[0], 600)] {
            let mut w = world(players);
            put(&mut w, 0, spot(-35.0, UPPER, 1.0));
            wait(&mut w, 40);
            let from = w.tick;
            while hall(&w).turned[0] > 0.0 {
                w.step([IDLE; 2]);
                assert!(w.tick - from < 800);
            }
            let ticks = w.tick - from;
            assert!((held - 40..held + 40).contains(&ticks), "{held} {ticks}");
            assert_eq!(hall(&w).turned[1], 0.0);
        }
    }

    /// 어디서 떨어져도 가까운 바닥으로 돌아온다.
    #[test]
    fn a_fall_returns_nearby() {
        for (i, (s, r, y)) in (0..2).flat_map(|i| [(-32.0, UPPER, 0.0), (-6.0, UPPER, 0.0), (6.0, UPPER, 0.0), (41.0, UPPER, 0.0), (-50.0, TREAD, LOW), (0.0, FOOT - 0.2, LOW), (48.0, TREAD, LOW)].map(|f| (i, f))) {
            for side in [-1.0, 1.0] {
                let mut w = world(&[0, 1]);
                put(&mut w, i, spot(s, r, y));
                wait(&mut w, 10);
                let from = who_pos(&w, i);
                let p = w.players[i].as_mut().unwrap();
                p.pos = if y < 0.0 { spot(s, PIT[0] - 1.3, y + 1.0) } else { spot(s + side * 9.0, r, 1.0) };
                p.ground = None;
                if w.level.ground_below(p.pos).is_some_and(|g| g.dist < 5.0) { continue }
                let mut ticks = 0;
                while { let p = who(&w, i); !p.active() || p.ground.is_none() } {
                    w.step([IDLE; 2]);
                    ticks += 1;
                    assert!(ticks < 60 * 6);
                }
                assert!(who_pos(&w, i).distance(from) < 2.0, "{s} {r} {from} {}", who_pos(&w, i));
            }
        }
    }

    /// 세 계단은 뛰지 않고 오르내린다.
    #[test]
    fn every_stair_is_walked_up_and_down() {
        for (s, up) in STAIRS.into_iter().flat_map(|s| [(s, true), (s, false)]) {
            for side in [-1.0, 0.0, 1.0] {
                let mut w = world(&[0]);
                finish(&mut w, 2);
                let ends = [spot(s, FOOT - 0.4, LOW), spot(s, UPPER, 0.0)].map(|p| p + facing(s) * Vec3::X * side);
                let [from, to] = if up { ends } else { [ends[1], ends[0]] };
                put(&mut w, 0, from);
                let start = w.tick;
                while who_pos(&w, 0).distance(to + Vec3::Y * RADIUS) > 0.5 {
                    let input = Bot::new(&w, 0, who(&w, 0)).walk(to);
                    w.step([input, IDLE]);
                    if w.tick - start > 116 { for b in w.level.blocks.iter().filter(|b| b.push_out(who_pos(&w, 0), RADIUS + 0.05).is_some()) { println!("{b:?}") } }
                    assert!(w.tick - start < 120, "{s} {up} {side} {:.2?}", at(&w));
                }
            }
        }
    }

    /// 아무렇게나 뛰어다닌 뒤에도, 짝이 떠난 뒤에도 끝까지 갈 수 있다.
    #[test]
    fn no_mess_ever_locks_the_hall() {
        let mut worst = 0;
        for seed in 1..60u32 {
            let mut w = world(&[0, 1]);
            finish(&mut w, seed as usize % 2);
            for i in 0..2 { put(&mut w, i, [spot(-52.0, UPPER, 0.0), spot(0.0, UPPER, 0.0), spot(-54.0, FOOT - 0.2, LOW), spot(50.0, UPPER, 0.0)][(seed as usize / 2 + i) % 4]) }
            let mut roll = dice(seed);
            let mut inputs = [IDLE; 2];
            for t in 0..60 * 20 {
                if t % 12 == 0 { inputs = [0, 1].map(|i| wild(&w, i, &mut roll, Vec3::ZERO)) }
                w.step(inputs);
            }
            if seed.is_multiple_of(3) { w.leave(seed as usize % 2) }
            let from = w.tick;
            while w.room() == Some(2) {
                w.step([w.bot(0), w.bot(1)]);
                assert!(w.tick - from < 60 * 60, "{seed} {:.1?} {:?} {:?}", at(&w), hall(&w), [0, 1].map(|g| (lane(&w, g).lit, lane(&w, g).done(&w))));
            }
            worst = worst.max(w.tick - from);
        }
        println!("가장 오래 걸린 마무리 {:.1}초", worst as f32 / 60.0);
    }

    /// 다 걸은 길은 저장했다 이어도 놓여 있다.
    #[test]
    fn the_hall_is_there_when_the_castle_is_opened_again() {
        for n in 0..=2 {
            let mut w = world(&[0]);
            for g in 0..n { let k = lane(&w, g).switch; w.level.switches[k].on_until = u32::MAX }
            w.level.floor_mut().throne.ready = false;
            wait(&mut w, 200);
            for g in 0..2 {
                for &(set, at, _) in &lane(&w, g).parts {
                    assert_eq!((floor(&w).sets[set].value, w.level.firm(at)), (f32::from(g < n), g < n), "{n} {g}");
                }
            }
        }
    }
}
