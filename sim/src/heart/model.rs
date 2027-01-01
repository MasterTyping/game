//! 모형 성. 서재의 둥근 탁자 한가운데에 성의 모형이 짐벌에 매달려 있고, 동쪽 아치를 지난 사람은 그 모형 속을 걷는다.
//!
//! 탁자의 테를 밟은 사람은 거인이다. 거인이 선 쪽으로 성이 기울어 벽을 막은 가구가 그리로 미끄러진다.
//! 성 속에 있는 사람의 무게로도 조금은 기우므로, 혼자거나 짝이 딴 데를 보아도 갇히지 않는다.
//! 건너편 서재에도 같은 탁자가 있어, 먼저 건넌 사람이 거인이 되어 짝을 보내 준다.

use std::f32::consts::TAU;

use glam::{Quat, Vec2, Vec3};

use super::layout::{MEMORY, SKY, SPANS, blade, coins, unseen};
use super::slam::{CREAK, SLAM};
use crate::camera::{Pose, Shot, View, Way};
use crate::castle::Place;
use crate::level::{Block, EnemyKind, Level, Look, Switch, SwitchKind};
use crate::rooms::bell;
use crate::rpg::Event;
use crate::turn::Motion;
use crate::{Input, Player, World};

/// 심장에서의 자리. 다른 층에 놓은 것은 `Model::home`으로 이 자리에 옮겨 놓고 잰다.
/// 두 서재의 가운데와 안쪽 반지름, 벽의 높이.
pub const STUDIES: [Vec3; 2] = [Vec3::new(MEMORY + 16.0, 0.0, 0.0), Vec3::new(MEMORY + 110.0, 0.0, 0.0)];
pub const ROUND: f32 = 14.0;
pub const TALL: f32 = 13.0;
/// 탁자의 테: 거인이 밟는 고리의 안쪽과 바깥쪽 반지름.
pub const RIM: [f32; 2] = [3.9, 6.6];
/// 성이 놓인 자리의 서쪽, 북쪽, 동쪽, 남쪽 끝. 모형은 이것의 `SCALE`분의 1이다.
pub const TRAY: [f32; 4] = [MEMORY + 34.0, -18.0, MEMORY + 88.0, 18.0];
pub const HEART: Vec3 = Vec3::new(MEMORY + 61.0, 0.0, 0.0);
pub const SCALE: f32 = 9.0;
/// 탁자에서 모형의 바닥까지.
pub const PLINTH: f32 = 1.0;
/// 잘려 나간 벽의 높이와 두께, 문틈의 반폭.
pub const CUT: f32 = 2.2;
pub const THICK: f32 = 0.6;
pub const GAP: f32 = 1.8;
/// 가구의 크기. x가 벽을 따라간다.
pub const PIECE: Vec3 = Vec3::new(5.2, 4.4, 1.9);
/// 건너편 서재에 다 모였다.
pub const ACROSS: usize = 22;

/// 벽 하나: 시작, 끝, 문틈의 가운데(벽을 따라 잰 자리). 자리는 방의 서쪽 끝에서 잰 x와 z다.
pub const WALLS: [([f32; 2], [f32; 2], f32); 8] = [
    ([34.0, -18.0], [34.0, 18.0], 0.0),
    ([88.0, -18.0], [88.0, 18.0], 8.5),
    ([34.0, -18.0], [88.0, -18.0], f32::NAN),
    ([34.0, 18.0], [88.0, 18.0], f32::NAN),
    ([52.0, -18.0], [52.0, 18.0], 0.0),
    ([70.0, -18.0], [70.0, 18.0], -8.5),
    ([52.0, -5.0], [70.0, -5.0], 60.0),
    ([70.0, 2.0], [88.0, 2.0], 75.25),
];

/// 미끄러지는 가구: 문틈을 막은 자리, 비킬 때 가는 쪽과 거리.
pub struct Slider {
    pub at: Vec3,
    pub way: Vec3,
    pub gap: Vec3,
}

const fn slider(at: [f32; 2], way: Vec3, gap: [f32; 2]) -> Slider {
    Slider { at: Vec3::new(MEMORY + at[0], 0.0, at[1]), way, gap: Vec3::new(MEMORY + gap[0], 0.0, gap[1]) }
}

/// 지나는 차례대로 옷장, 괘종시계, 책장, 화분 시렁, 옷장이다.
pub const SLIDERS: [Slider; 5] = [
    slider([50.7, 0.0], Vec3::new(0.0, 0.0, 8.0), [52.0, 0.0]),
    slider([60.0, -3.7], Vec3::new(6.7, 0.0, 0.0), [60.0, -5.0]),
    slider([68.7, -8.5], Vec3::new(0.0, 0.0, -6.3), [70.0, -8.5]),
    slider([75.25, 0.7], Vec3::new(7.75, 0.0, 0.0), [75.25, 2.0]),
    slider([86.7, 8.5], Vec3::new(0.0, 0.0, 6.3), [88.0, 8.5]),
];

/// 정원의 화단과 분수, 시계의 방에 누운 톱니, 온실의 화분: 가운데와 크기.
pub const LOW: [(Vec3, Vec3); 7] = [
    (Vec3::new(41.0, 0.5, -7.0), Vec3::new(7.0, 1.0, 1.6)),
    (Vec3::new(41.0, 0.5, 5.6), Vec3::new(7.0, 1.0, 1.6)),
    (Vec3::new(42.0, 0.45, -13.2), Vec3::new(3.0, 0.9, 3.0)),
    (Vec3::new(57.0, 0.3, 11.5), Vec3::new(5.0, 0.6, 5.0)),
    (Vec3::new(62.0, 0.5, -15.2), Vec3::new(5.0, 1.0, 1.8)),
    (Vec3::new(80.0, 0.5, -7.5), Vec3::new(1.8, 1.0, 7.0)),
    (Vec3::new(77.0, 0.5, 14.0), Vec3::new(6.0, 1.0, 1.8)),
];

/// 혼자 온 사람이 저마다의 가구를 비키려고 서는 자리. 성의 가운데에서 잰다.
pub const LEVERS: [Vec3; 5] = [Vec3::new(-15.0, 0.0, 16.4), Vec3::new(7.8, 0.0, 1.5), Vec3::new(5.6, 0.0, -16.4), Vec3::new(12.0, 0.0, -9.0), Vec3::new(21.0, 0.0, 16.4)];

/// 무게가 이만큼 쏠려야 가구가 미끄러진다.
const SLIP: f32 = 0.35;
/// 거인의 무게와, 성 속에서 무게가 1이 되는 동서와 남북의 거리.
const GIANT: f32 = 0.6;
const ARM: Vec2 = Vec2::new(9.0, 17.0);
/// 가구가 한 틱에 가는 거리.
const PACE: f32 = 0.115;
/// 거인이든 모형 속의 사람이든 이만큼 가만히 서 있으면 무게를 잃어 짐벌이 도로 반듯해진다. 자리를 비운 짝이 문을 붙들고 있지 못하게 한다.
pub(crate) const DOZE: u32 = 240;

#[derive(Clone, Default, Debug)]
pub struct Model {
    /// 놓인 방의 번호와, 심장에서보다 동쪽으로 옮겨 놓은 거리.
    room: Option<usize>,
    pub east: f32,
    pub sets: [usize; 5],
    away: [bool; 5],
    /// 성이 기운 쪽. x가 동쪽, y가 남쪽이고 크기는 1까지다. 그림과 화면이 이것을 따라 기운다.
    pub tilt: Vec2,
    pub was: Vec2,
    /// 저마다 가만히 서 있은 틱.
    pub(crate) still: [u32; 2],
    /// 사람마다 화면이 기운 정도.
    bank: [f32; 2],
}

impl Model {
    /// 층의 자리를 이 파일의 상수들이 쓰는 심장의 자리로 옮긴다.
    pub fn home(&self, p: Vec3) -> Vec3 {
        p - Vec3::X * self.east
    }

    /// `n`번 가구가 문틈에서 비켜 있거나 비키는 중인지.
    pub fn is_away(&self, n: usize) -> bool {
        self.away[n]
    }
}

/// `p`가 거인으로 탁자의 테를 밟고 있으면, 탁자의 가운데에서 잰 자리.
pub fn giant(p: &Player) -> Option<Vec2> {
    p.active().then(|| treads(p.pos)).flatten()
}

/// `p`가 탁자의 테 위면, 탁자의 가운데에서 잰 자리.
pub fn treads(p: Vec3) -> Option<Vec2> {
    STUDIES.into_iter().map(|s| p - s).find(|off| off.y < 3.0 && (RIM[0] - 0.7..RIM[1] + 0.5).contains(&off.with_y(0.0).length())).map(|off| Vec2::new(off.x, off.z))
}

/// `p`가 모형 속에 있는지.
pub fn tiny(p: Vec3) -> bool {
    p.x > TRAY[0] && p.x < TRAY[2] && p.z.abs() < TRAY[3]
}

/// 지금 사람들의 무게가 쏠린 쪽.
fn lean(w: &World, model: &Model) -> Vec2 {
    let weigh = |(p, still): (&Player, u32)| match treads(model.home(p.pos)) {
        _ if still > DOZE || !p.active() => Vec2::ZERO,
        Some(off) => off.normalize_or_zero() * GIANT,
        None if tiny(model.home(p.pos)) => (Vec2::new(model.home(p.pos).x - HEART.x, p.pos.z) / ARM).clamp(Vec2::NEG_ONE, Vec2::ONE),
        None => Vec2::ZERO,
    };
    let people = || w.players.iter().zip(model.still).filter_map(|(p, still)| Some((p.as_ref()?, still)));
    // 그렝이의 성에서는 거인이 선 쪽으로만 기운다. 속의 짝은 아홉 배 가벼워 거인의 일을 되돌리지 못한다.
    let giants: Vec2 = people().filter(|(p, _)| w.place() == Place::Keep && treads(model.home(p.pos)).is_some()).map(weigh).sum();
    if giants != Vec2::ZERO { giants } else { people().map(weigh).sum() }
}

fn stage(l: &mut Level, low: Vec3, high: Vec3) -> usize {
    l.wall(low, high, Look::Stage)
}

/// `room`번 방의 서쪽 끝에 맞추어 놓는다. 적과 칼날과 동전과 이정표는 심장에만 있다.
pub(crate) fn build(l: &mut Level, room: usize) {
    let west = l.floor_mut().span(room)[0];
    let east = west - SPANS[5][0];
    let v = |x: f32, y: f32, z: f32| Vec3::new(west + x, y, z);
    for (n, mid) in STUDIES.into_iter().enumerate() {
        for k in 0..6 {
            let mid = mid + Vec3::X * east;
            let half = Vec3::new(ROUND + 1.0, 0.6, (ROUND + 1.0) * (TAU / 24.0).tan());
            l.blocks.push(Block { center: mid - Vec3::Y * 0.6, half, rot: Quat::from_rotation_y(k as f32 * TAU / 12.0), look: Look::Stage });
        }
        // 책장 벽. 모형 쪽으로 난 아치만 비운다. 두께가 있어 이어진 조각 사이에 틈이 없다.
        for k in 0..36 {
            let turn = Quat::from_rotation_y((k as f32 * 10.0 + 5.0).to_radians());
            let at = mid + turn * Vec3::X * (ROUND + 0.5);
            if door(n, at) {
                continue;
            }
            let at = at + Vec3::X * east;
            let half = Vec3::new(0.5, TALL / 2.0, (ROUND + 1.0) * 5f32.to_radians().tan() + 0.04);
            l.blocks.push(Block { center: at + Vec3::Y * TALL / 2.0, half, rot: turn, look: Look::Stage });
            l.blocks.push(Block { center: at + Vec3::Y * (TALL + SKY) / 2.0, half: half.with_y((SKY - TALL) / 2.0), rot: turn, look: Look::Unseen });
        }
        // 짐벌에 매달린 모형. 위에는 서지 못한다.
        let mid = mid + Vec3::X * east;
        unseen(l, mid + Vec3::new(-3.2, 0.0, -2.3), mid + Vec3::new(3.2, SKY, 2.3));
    }
    // 두 아치의 문턱길. 벽은 하늘까지 막혔다.
    for (low, high) in HALLWAYS {
        stage(l, v(low[0], -1.2, low[1]), v(high[0], 0.0, high[1]));
        for z in [low[1] - 0.6, high[1]] {
            stage(l, v(low[0], 0.0, z), v(high[0], 4.6, z + 0.6));
            unseen(l, v(low[0], 4.6, z), v(high[0], SKY, z + 0.6));
        }
    }
    stage(l, v(33.7, -1.2, -18.3), v(88.3, 0.0, 18.3));
    for (from, to, gap) in WALLS {
        let along = if from[0] == to[0] { 1 } else { 0 };
        let mut run = |a: f32, b: f32, low: f32, high: f32, look: Look| {
            let (mut p, mut q) = (from, to);
            (p[along], q[along]) = (a, b);
            let pad = if along == 1 { Vec3::X } else { Vec3::Z } * THICK / 2.0;
            l.wall(v(p[0], low, p[1]) - pad, v(q[0], high, q[1]) + pad, look);
        };
        let (a, b) = (from[along] - THICK / 2.0, to[along] + THICK / 2.0);
        if gap.is_nan() {
            run(a, b, 0.0, CUT, Look::Stage);
        } else {
            run(a, gap - GAP, 0.0, CUT, Look::Stage);
            run(gap + GAP, b, 0.0, CUT, Look::Stage);
        }
        // 잘린 벽의 위로는 넘지 못한다. 문틈은 사람 키보다 넉넉한 데서 막는다.
        if gap.is_nan() {
            run(a, b, CUT, SKY, Look::Unseen);
        } else {
            run(a, gap - GAP, CUT, SKY, Look::Unseen);
            run(gap + GAP, b, CUT, SKY, Look::Unseen);
            run(gap - GAP, gap + GAP, 3.6, SKY, Look::Unseen);
        }
    }
    for (at, size) in LOW {
        stage(l, v(at.x, at.y, at.z) - size / 2.0, v(at.x, at.y, at.z) + size / 2.0);
    }
    let sets = std::array::from_fn(|n| {
        let Slider { at, way, gap } = SLIDERS[n];
        let [at, gap] = [at, gap].map(|p| p + Vec3::X * east);
        let size = if way.x == 0.0 { Vec3::new(PIECE.z, PIECE.y, PIECE.x) } else { PIECE };
        let block = stage(l, at - (size / 2.0).with_y(0.0), at + (size / 2.0).with_y(PIECE.y));
        // 가구의 위로도 문틈에 들지 못한다. 돌아올 자리를 덮으면 문틈의 앞쪽에 내려선다.
        let back = (at - gap).normalize() * 6.0;
        l.turning(&[block], Motion::Slide(way), gap + back.with_y(0.0))
    });
    l.floor_mut().heart.model = Model { room: Some(room), east, sets, ..Model::default() };
    l.switches.push(Switch { kind: SwitchKind::Landing, ..bell(ACROSS, STUDIES[1] + Vec3::new(east, 0.0, 9.5), None) });
    unseen(l, v(-1.0, SKY, -20.0), v(125.0, SKY + 1.0, 20.0));
    cameras(l, room, west);
    if l.floor_mut().place != Place::Heart {
        return;
    }

    blade(l, v(62.6, 0.9, 0.2), v(62.6, 0.9, 16.2), 4.2, 0.0, 0.9);
    blade(l, v(82.2, 0.9, 4.2), v(82.2, 0.9, 16.2), 3.8, 0.4, 0.9);
    l.add_enemy(EnemyKind::Chaser, v(43.0, 0.6, -2.5), Vec3::X);
    l.add_enemy(EnemyKind::Chaser, v(76.0, 0.6, -14.0), Vec3::X);
    for (at, big) in [(v(37.0, 0.8, -15.0), true), (v(66.5, 0.8, 14.5), false), (v(85.0, 0.8, -15.0), true), (v(118.0, 0.8, 5.0), false)] {
        l.add_fruit(at, big);
    }
    // 동전은 무게를 실어야 할 쪽에 놓여, 혼자 온 사람을 그리로 이끈다.
    for (from, step, count) in [(v(45.0, 0.7, 9.0), Vec3::Z * 2.4, 4), (v(67.4, 0.7, 5.0), Vec3::Z * 2.2, 3), (v(60.0, 0.7, -10.0), Vec3::X * 2.0, 3), (v(76.0, 0.7, 6.0), Vec3::Z * 2.0, 3), (v(16.0, 0.7, 5.2), Vec3::X * 1.2, 1)] {
        coins(l, from, step, count);
    }
    l.floor_mut().camps.extend([v(8.0, 0.0, 6.0), v(38.0, 0.0, 1.0), v(55.0, 0.0, 4.0), v(56.0, 0.0, -11.0), v(73.0, 0.0, -11.0), v(110.0, 0.0, 9.0)]);
    l.casting(room);
}

/// 물건이 모두 비키고 나가는 문이 열린 채로 놓는다. 길을 재는 시험이 쓴다.
#[cfg(test)]
pub(crate) fn settle(l: &mut Level) {
    let model = &mut l.floor_mut().heart.model;
    model.away = [true; 5];
    model.sets.into_iter().for_each(|n| l.settle(n, 1.0));
    l.switches.iter_mut().filter(|s| s.group == ACROSS).for_each(|s| s.on_until = u32::MAX);
}

/// 서재와 모형을 잇는 두 길의 북서쪽과 남동쪽 귀퉁이. 문틈과 너비가 같다.
pub const HALLWAYS: [([f32; 2], [f32; 2]); 2] = [([28.6, -GAP], [33.7, GAP]), ([88.3, 8.5 - GAP], [100.6, 8.5 + GAP])];

/// 서재의 벽 조각이 아치 자리에 드는지.
pub fn door(n: usize, at: Vec3) -> bool {
    let [low, high] = [HALLWAYS[n].0, HALLWAYS[n].1];
    (at.x - STUDIES[n].x) * if n == 0 { 1.0 } else { -1.0 } > 0.0 && at.z > low[1] - 0.7 && at.z < high[1] + 0.7
}

fn cameras(l: &mut Level, room: usize, west: f32) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(west + x, y, z);
    let inside = View::Chase { way: Way::Line(Vec3::NEG_Z), shot: Shot { back: 13.0, up: 12.0, ahead: 0.0, aim: 1.4, lens: 66.0, solid: false } };
    // 동쪽 문턱길은 둥근 서재의 옆구리로 들어간다. 남쪽에서 보면 서재의 벽이 화면을 가리므로 길을 따라 뒤에서 본다.
    l.both(v(88.0, -20.0, 5.0), v(99.6, SKY, 12.0), View::Chase { way: Way::Line(Vec3::new(1.0, 0.0, -0.2).normalize()), shot: Shot { back: 9.0, up: 5.0, ahead: 1.0, aim: 1.4, lens: 66.0, solid: false } });
    // 서재에서는 탁자와 모형과 문을 한 화면에 붙박아 둔다. 탁자의 테 어디에 서 있는지가 곧 조작이다.
    for (n, mid) in [v(16.0, 0.0, 0.0), v(110.0, 0.0, 0.0)].into_iter().enumerate() {
        let [low, high] = [[1.0, 31.0], [95.6, 125.0]][n];
        l.both(v(low, -20.0, -16.0), v(high, SKY, 16.0), View::Fixed(Pose { lens: 62.0, ..Pose::new(mid + Vec3::new(0.0, 14.5, 12.9), mid + Vec3::new(0.0, 0.6, -2.6)) }));
    }
    // 모형 속은 남쪽 위에서 비스듬히 내려다본다. 벽이 낮게 잘려 있어 사람을 가리지 않고, 벽 너머로 거인이 보인다.
    l.both(v(31.0, -20.0, -20.0), v(97.0, SKY, 20.0), inside);
    l.floor_mut().reveals.push((room, View::Fixed(Pose { lens: 58.0, ..Pose::new(v(8.6, 7.4, 7.6), v(18.0, 0.6, -1.0)) })));
    l.beat(ACROSS, 75, View::Fixed(Pose { lens: 60.0, ..Pose::new(v(110.0, 7.5, 9.0), v(110.0, 2.6, -12.0)) }));
}

pub(crate) fn step(w: &mut World) {
    let room = w.level.floor_mut().heart.model.room;
    if room.is_none() || w.room() != room {
        return;
    }
    let tick = w.tick;
    let mut model = w.level.floor_mut().heart.model.clone();
    for (still, p) in model.still.iter_mut().zip(&w.players) {
        *still = if p.as_ref().is_some_and(|p| p.speed() < 0.5) { *still + 1 } else { 0 };
    }
    let lean = lean(w, &model);
    model.was = model.tilt;
    model.tilt += (lean.clamp_length_max(1.0) - model.tilt) * 0.05;
    for (n, Slider { at, way, .. }) in SLIDERS.iter().enumerate() {
        let far = way.x + way.z;
        let pull = if way.x == 0.0 { lean.y } else { lean.x } * far.signum();
        if pull.abs() > SLIP {
            model.away[n] = pull > 0.0;
        }
        let (set, goal) = (model.sets[n], if model.away[n] { 1.0 } else { 0.0 });
        let before = w.level.floor_mut().sets[set].value;
        if before != goal {
            let done = w.turn_to(set, goal, (far.abs() / PACE) as u32);
            // 미끄러지기 시작할 때 삐걱이고 끝에 닿으면 쿵 멎는다.
            if done || before == 1.0 - goal {
                w.notify(Event::Cue(if done { SLAM } else { CREAK }), *at + Vec3::X * model.east + *way * goal + Vec3::Y);
            }
        }
    }
    // 화면이 기우는 것은 모형 속에서만이다.
    let bank = model.tilt.x * 0.09;
    let inside: [bool; 2] = w.players.each_ref().map(|p| p.as_ref().is_some_and(|p| tiny(model.home(p.pos))));
    let floor = w.level.floor_mut();
    // 매달린 방들이 틱마다 기울기를 새로 적으므로 천천히 따라가는 값은 여기에 둔다.
    for (own, inside) in model.bank.iter_mut().zip(inside) {
        *own += (if inside { bank } else { 0.0 } - *own) * 0.08;
    }
    floor.bank = model.bank;
    let across = STUDIES[1] + Vec3::X * model.east;
    floor.heart.model = model;
    // 살아 있는 사람이 모두 건너편 서재에 들면 북쪽 문이 열린다.
    let there = |p: &Player| p.active() && (p.pos - across).with_y(0.0).length() < ROUND;
    if !w.level.group_on(ACROSS, tick) && w.players.iter().flatten().all(there) {
        w.level.switches.iter_mut().filter(|s| s.group == ACROSS).for_each(|s| s.on_until = u32::MAX);
    }
}

impl super::bot::Heart<'_> {
    /// 둘이면 2P가 먼저 거인이 되어 1P를 보내고, 건너간 1P가 거인이 되어 2P를 부른다. 혼자면 제 무게로 기울인다.
    pub(super) fn model(&self) -> Input {
        let (b, w) = (&self.b, self.b.w);
        let model = &self.floor.heart.model;
        let p = model.home(b.p.pos);
        let side = self.lane();
        let go = |x: f32, z: f32| b.go(MEMORY + model.east + x, 0.0, z);
        let mate = w.players[1 - b.i].as_ref().filter(|m| m.active()).map(|m| model.home(m.pos));
        let near = |n: usize, p: Vec3| (p - STUDIES[n]).with_y(0.0).length() < ROUND + 0.4;
        // 거인이 되어 짝이 지나야 할 문의 가구를 비켜 준다.
        let tend = |n: usize, m: Vec3| {
            let mid = STUDIES[n];
            let way = stop(m).map_or(Vec3::X, |k| SLIDERS[k].way.normalize());
            let (off, to) = ((p - mid).with_y(0.0), way * 5.25);
            // 가운데의 모형을 가로지르지 않고 테를 따라 돈다.
            let turn = off.normalize_or(Vec3::Z).angle_between(to);
            let next = if turn < 0.5 { to } else { Quat::from_rotation_y(0.45 * off.cross(to).y.signum()) * off.normalize_or(Vec3::Z) * 5.25 };
            b.walk(mid + Vec3::X * model.east + next)
        };
        if near(1, p) {
            if b.on(ACROSS) {
                let off = p - STUDIES[1];
                return if off.z > -6.0 && off.x.abs() < 7.4 { go(110.0 + if off.x < 0.0 { -8.4 } else { 8.4 }, off.z - 4.0) } else { go(110.0 + side * 0.5, -11.8) };
            }
            return mate.filter(|&m| !near(1, m)).map_or(Input::default(), |m| tend(1, m));
        }
        if near(0, p) {
            // 짝이 자리를 비웠으면 기다리지 않고 혼자 건넌다.
            if let Some(m) = mate.filter(|&m| b.i == 1 && !near(1, m) && model.still[0] <= DOZE) {
                return tend(0, m);
            }
            let off = p - STUDIES[0];
            return if off.x < 7.0 && off.z.abs() < 5.0 && off.x > -7.6 { go(16.0 + off.x + 2.0, 8.6) } else if off.x < 7.0 { go(16.0 + off.x + 3.0, 8.6 * off.z.signum()) } else if off.z.abs() > 1.0 && off.x < 10.5 { go(26.0, 0.0) } else { go(37.0, 0.0) };
        }
        let x = p.x - MEMORY;
        if x < 35.0 {
            return go(38.0, 0.0);
        }
        if x > 87.0 {
            return go(101.5, 8.5);
        }
        let k = stop(p).expect("모형 속이다");
        let Slider { way, gap, .. } = SLIDERS[k];
        // 가구의 두께를 지나 문틈을 똑바로 지난다.
        let cross = if way.x == 0.0 { Vec3::X } else if k == 1 { Vec3::NEG_Z } else { Vec3::Z };
        let along = way.normalize();
        let (off, open) = (p - gap, self.floor.sets[model.sets[k]].value > 0.97);
        if open {
            let to = if off.dot(along).abs() > 0.7 && off.dot(cross) > -3.4 { gap - cross * off.dot(cross).min(-1.0).abs().clamp(2.0, 3.4) } else if off.dot(along).abs() > 0.7 { gap - cross * 3.2 } else { gap + cross * 2.6 };
            return go(to.x - MEMORY, to.z);
        }
        // 거인이 그쪽을 밟고 있으면 문 앞에서 기다리고, 없으면 무게가 실릴 데까지 간다.
        let helped = model.still[1 - b.i] <= DOZE && w.players[1 - b.i].as_ref().filter(|m| m.active()).and_then(|m| treads(model.home(m.pos))).is_some_and(|off| off.normalize_or_zero().dot(Vec2::new(along.x, along.z)) > 0.6);
        let to = if helped { gap - cross * 4.0 + along * 0.5 } else { HEART + LEVERS[k] };
        go(to.x - MEMORY, to.z + side * 0.3)
    }
}

/// `p`에 선 사람이 다음에 지날 문틈.
pub fn stop(p: Vec3) -> Option<usize> {
    let x = p.x - MEMORY;
    (x < 88.6).then_some(match x {
        ..52.0 => 0,
        ..70.0 if p.z > -5.0 => 1,
        ..70.0 => 2,
        _ if p.z < 2.0 => 3,
        _ => 4,
    })
}
