//! 방4 "당직 숙소"(구역 3, y 21 → 28). 고리 마루를 반 바퀴 돌아, 짝의 놋쇠가 인 쟁반을 딛고 윗마루에 오른다.
//!
//! 규칙은 하나다. 태엽을 쥐었다 놓으면 쥔 동안 한 일을 놋쇠가 되풀이한다. 제자리에서 쥐었다 놓으면 그대로 선 놋쇠이고, 걸으며 적었으면 한 분의 앞 절반은 끝에 서고 뒤 절반은 처음 자리로 돌아간다.
//! 끝에 선 놋쇠는 쟁반을 머리에 이고, 그 밖의 때는 내려 든다. 바닥에서는 두 번 뛰어도 윗마루에 못 닿고 쟁반에서는 닿는다.
//! 위에서는 발판이 우리의 문을 든다. 둘이면 서로의 문을 들고, 혼자면 사슬이 제 쪽 문에 걸려 있다. 사람은 가벼워 발판이 조금만 내려가고 문도 무릎까지만 들린다. 놋쇠의 무게라야 다 들린다.
//! 놋쇠는 사람마다 하나뿐이고 언제든 다시 남긴다. 혼자면 마지막에 남긴 둘이 남는다. 그래서 어디에서도 갇히지 않는다.

use std::sync::LazyLock;

use glam::{Quat, Vec3};

use super::{IN, LODGE, SHAFT, WALL, between, bridge, cross, curve, deck, line, polar, shell, spot, stairs, turn};
use crate::camera::{Shot, View, Way};
use crate::level::{Block, Level, Look};
use crate::rooms::Bot;
use crate::rpg::Event;
use crate::turn::Motion;
use crate::{Input, RADIUS, World};

/// 고리 마루와 윗마루의 높이.
pub const FLOOR: f32 = 21.0;
pub const UP: f32 = 28.0;
/// 윗마루의 안팎 반지름과 두 끝의 각. 왼쪽은 거울이고, 그 사이는 다리다.
pub const LOFT: [f32; 2] = [17.5, 21.2];
pub const ENDS: [f32; 2] = [145.0, 167.0];
/// 끊어진 사다리 밑의 놋쇠 자리: 반지름과 각. 왼쪽은 거울이다.
const STAND: [f32; 2] = [15.6, 157.0];
/// 놋쇠가 인 쟁반의 높이와 폭의 절반.
pub const PLATE: [f32; 2] = [2.2, 1.15];
/// 윗마루의 발판이 놓인 반지름과 각, 눌리는 거리.
const PAD: [f32; 2] = [19.0, 162.5];
const REACH: f32 = 1.3;
/// 사람이 올라선 발판이 내려가는 만큼. 문은 몸이 지나지 못할 만큼만 들린다.
const LIGHT: f32 = 0.25;
/// 놋쇠 자리의 저편에 쌓아 둔 빈 쟁반: 높이와, 자리에서 문 쪽으로, 벽 쪽으로 떨어진 거리. 앞으로만 가던 사람이 여기에 막혀 놋쇠 자리에 선다.
const STACK: [f32; 3] = [0.52, 2.1, 0.75];
/// 문을 두른 쇠살 우리: 안쪽 반지름, 두 문의 각, 지붕의 윗면, 문의 높이와 들리는 만큼.
pub const CAGE: f32 = 16.5;
pub const BARS: f32 = 170.5;
pub const ROOF: f32 = UP + 4.0;
pub const TALL: f32 = 3.4;
pub const LIFT: f32 = 2.9;
/// 문이 들리는 틱과 내려오는 틱.
const OPEN: u32 = 40;
const SHUT: u32 = 28;
/// 침상의 각. 앞의 둘이 새로 갠 것이다. 셋은 거울이다.
pub const BEDS: [f32; 3] = [128.0, 113.0, 98.0];
/// 길 안쪽의 난로와 옷장: 반지름과 각.
pub const STOVE: [f32; 2] = [14.9, -42.0];
pub const LOCKERS: [[f32; 2]; 2] = [[14.7, 42.0], [14.7, -80.0]];
/// 당목의 놋쇠가 선 자리와, 그 앞을 막은 난간의 반지름, 각의 반폭, 높이.
pub const BRASS: [f32; 2] = [15.0, 0.0];
pub const RAIL: [f32; 3] = [14.0, 16.0, 1.05];
/// 아래 마루의 화면. 건너편 위의 문이 상태판 밑에 들어오게 고개를 조금 든다.
const LOW: Shot = Shot { up: 3.0, aim: 2.4, ..IN };

/// 한 분과, 그 가운데 놋쇠가 끝자리에 서 있는 앞부분.
pub const MINUTE: u32 = 240;
pub const HELD: u32 = 110;
/// 한 번에 적을 수 있는 가장 긴 틱. 다 되면 저절로 놓는다.
const LONG: usize = 180;
/// 이보다 덜 움직였으면 제자리에 선 것으로 친다.
const STILL: f32 = 1.2;
/// 놋쇠가 한 틱에 가는 거리.
const PACE: f32 = 0.1;

/// `Event::Cue`의 차례: 태엽을 쥐는 소리, 놋쇠가 서는 소리, 헛쥔 소리, 발판이 눌리고 들리는 소리, 문이 다 들리고 내려앉는 소리.
pub const HOLD: u8 = 0;
pub const CAST: u8 = 1;
pub const MISS: u8 = 2;
pub const PRESS: u8 = 3;
pub const FREE: u8 = 4;
pub const RAISED: u8 = 5;
pub const SHUTS: u8 = 6;

/// 놋쇠 하나. 발의 자리를 틱마다 적은 길과, 지금 그 길의 어디에 있는지.
#[derive(Clone, Debug)]
pub struct Figure {
    pub path: Vec<Vec3>,
    pub at: f32,
    /// 바라보는 쪽.
    pub way: Vec3,
    /// 남긴 사람. 혼자 남긴 둘은 둘 다 그 사람이다.
    pub who: usize,
    /// 선 틱.
    pub born: u32,
    /// 쟁반을 머리에 인 만큼(0..1). 다 이어야 디딜 수 있다.
    pub raised: f32,
}

impl Figure {
    pub fn spot(&self, at: f32) -> Vec3 {
        let n = (at as usize).min(self.path.len() - 1);
        self.path[n].lerp(self.path[(n + 1).min(self.path.len() - 1)], at - n as f32)
    }

    pub fn feet(&self) -> Vec3 {
        self.spot(self.at)
    }

    pub fn last(&self) -> Vec3 {
        self.path[self.path.len() - 1]
    }

    /// 끝자리에 서 있는지.
    pub fn there(&self) -> bool {
        self.at >= (self.path.len() - 1) as f32
    }
}

/// 이 방의 장치가 기억하는 것.
#[derive(Clone, Default, Debug)]
pub struct Works {
    pub figures: [Option<Figure>; 2],
    /// 태엽을 쥐고 있는 동안 적은 발의 자리와, 거기 놋쇠가 설 수 있는지.
    pub notes: [Option<Vec<(Vec3, bool)>>; 2],
    /// 이번 분이 시작한 지 흐른 틱.
    minute: u32,
    /// 이 방에 든 지 흐른 틱. 당목의 손짓이 처음부터 보인다.
    pub beat: u32,
    /// 발판마다 누가 누르고 있는지와, 내려간 만큼.
    pub pressed: [bool; 2],
    pub sunk: [f32; 2],
    /// 두 놋쇠의 쟁반과 두 문의 벌.
    pub plates: [usize; 2],
    pub gates: [usize; 2],
    /// 사람마다 태엽을 놓고 있었는지. 막 들어선 사람은 쥐고 있는 것으로 치므로 놓았다 눌러야 듣는다.
    open: [bool; 2],
}

/// 오른쪽이 0, 왼쪽이 1이다.
pub const SIDES: [f32; 2] = [1.0, -1.0];

pub fn stand(k: usize) -> Vec3 {
    spot(LODGE, STAND[0], SIDES[k] * STAND[1], FLOOR)
}

pub fn pad(k: usize) -> Vec3 {
    spot(LODGE, PAD[0], SIDES[k] * PAD[1], UP)
}

/// 문 쪽. 놋쇠 자리와 윗마루의 화면이 이 점을 본다.
fn hub(y: f32) -> Vec3 {
    spot(LODGE, 26.0, 180.0, y)
}

/// `k`번 놋쇠 자리 저편에 쌓인 쟁반의 발치와 도는 각. 한 면이 다가오는 사람을 마주 본다.
pub fn stack(k: usize) -> (Vec3, Quat) {
    let way = (hub(FLOOR) - stand(k)).normalize();
    (stand(k) + way * STACK[1] + way.cross(Vec3::Y) * SIDES[k] * STACK[2], Quat::from_rotation_y((-way.z).atan2(way.x)))
}

/// `k`번 발판의 사슬이 걸린 문.
pub fn hauls(solo: bool, k: usize) -> usize {
    if solo { k } else { 1 - k }
}

/// 발이 `feet`에 있는 것이 `k`번 발판을 누르는지.
fn weighs(k: usize, feet: Vec3) -> bool {
    let off = feet - pad(k);
    off.with_y(0.0).length() < REACH && off.y.abs() < 0.35
}

/// 아래 마루의 두 길, 윗마루의 두 길. 아래는 난로와 옷장과 침상 사이로 물결친다.
pub static LINES: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| {
    let low = SIDES.map(|side| {
        let mut road = vec![spot(LODGE, WALL, 0.0, FLOOR), spot(LODGE, 18.6, 0.0, FLOOR)];
        let bends = [[17.4, 9.0], [17.0, 24.0], [17.3, 42.0], [16.0, 61.0], [17.1, 80.0], [15.8, 100.0], [15.6, 120.0], [15.7, 142.0], [STAND[0], STAND[1]]];
        road.extend(curve(&bends.map(|[r, a]| spot(LODGE, r, side * a, FLOOR)), 5));
        line(road)
    });
    let high = SIDES.map(|side| {
        line([[18.6, 157.0], [18.9, 162.0], [18.9, 168.0], [19.2, 174.0], [WALL, 180.0]].map(|[r, a]| spot(LODGE, r, side * a, UP)).into())
    });
    low.into_iter().chain(high).collect()
});
pub static ROAD: LazyLock<&'static [Vec3]> = LazyLock::new(|| &LINES[0][0]);

/// 5는 M3, 6은 침상을 지나 놋쇠 자리로 가는 길이다. 이정표는 깊이를 따지지 않으므로 건너편 길로 온 사람도 켠다.
pub(crate) fn camps() -> Vec<Vec3> {
    vec![spot(LODGE, 16.8, 0.0, FLOOR), spot(LODGE, 14.6, 126.0, FLOOR)]
}

pub(crate) fn lanterns() -> Vec<Vec3> {
    vec![spot(LODGE, 20.0, 10.5, FLOOR), spot(LODGE, 19.6, 137.0, FLOOR)]
}

pub(crate) fn lamps() -> Vec<Vec3> {
    [(20.3, -10.5, FLOOR), (20.3, 27.0, FLOOR), (20.3, -27.0, FLOOR), (20.3, 62.0, FLOOR), (20.3, -62.0, FLOOR), (20.4, 105.5, FLOOR), (20.4, -105.5, FLOOR), (20.3, 149.0, UP), (20.3, -149.0, UP), (14.7, -11.5, FLOOR), (20.3, 173.2, UP), (20.3, -173.2, UP)].map(|(r, a, y)| spot(LODGE, r, a, y)).into()
}

pub(crate) fn level(l: &mut Level) {
    shell(l, LODGE, &[], |_| 60.0);
    deck(l, LODGE, [SHAFT, WALL + 0.2], [0.0, 360.0], FLOOR);
    bridge(l, LODGE, 4, SHAFT);
    let boxed = |l: &mut Level, [r, a]: [f32; 2], [low, high]: [f32; 2], [deep, wide]: [f32; 2], look: Look| {
        l.blocks.push(Block { center: spot(LODGE, r, a, (low + high) / 2.0), half: Vec3::new(deep, (high - low) / 2.0, wide), rot: turn(a), look });
        l.blocks.len() - 1
    };
    for side in SIDES {
        let ends = ENDS.map(|a| side * a);
        deck(l, LODGE, LOFT, [ends[0].min(ends[1]), ends[0].max(ends[1])], UP);
        // 침상은 낮다. 딛고 뛰어도 윗마루에 닿지 않는다.
        for a in BEDS {
            boxed(l, [19.7, side * a], [FLOOR, FLOOR + 0.4], [1.05, 0.5], Look::Unseen);
        }
    }
    boxed(l, STOVE, [FLOOR, FLOOR + 1.3], [0.45, 0.45], Look::Unseen);
    for at in LOCKERS {
        boxed(l, at, [FLOOR, FLOOR + 1.9], [0.35, 1.1], Look::Unseen);
    }
    for k in 0..2 {
        let (at, rot) = stack(k);
        l.blocks.push(Block { center: at + Vec3::Y * STACK[0] / 2.0, half: Vec3::new(PLATE[1], STACK[0] / 2.0, PLATE[1]), rot, look: Look::Unseen });
    }
    for k in 0..4 {
        boxed(l, [RAIL[0], RAIL[1] * (k as f32 / 2.0 - 0.75)], [FLOOR, FLOOR + RAIL[2]], [0.06, RAIL[0] * (RAIL[1] / 4.0).to_radians().tan()], Look::Unseen);
    }
    // 우리의 안쪽 살과 지붕. 살 사이로 저편이 보이므로 화면을 가리지 않는다.
    for a in [173.0, 180.0, 187.0] {
        boxed(l, [CAGE, a], [UP, ROOF], [0.08, CAGE * 3.6f32.to_radians().tan()], Look::Unseen);
        boxed(l, [(CAGE + WALL) / 2.0, a], [ROOF - 0.2, ROOF], [(WALL - CAGE) / 2.0 + 0.1, WALL * 3.6f32.to_radians().tan()], Look::Unseen);
    }
    let refuge = spot(LODGE, 16.8, 180.0, FLOOR);
    let gates = SIDES.map(|side| {
        let gate = boxed(l, [(CAGE + WALL) / 2.0, side * BARS], [UP, UP + TALL], [(WALL - CAGE) / 2.0, 0.08], Look::Unseen);
        l.turning(&[gate], Motion::Slide(Vec3::Y * LIFT), refuge)
    });
    // 놋쇠가 남을 때까지 쟁반은 바닥 밑에 치워 둔다.
    let plates = SIDES.map(|_| {
        l.blocks.push(Block { center: away(), half: Vec3::new(PLATE[1], 0.12, PLATE[1]), rot: turn(0.0), look: Look::Tray });
        l.turning(&[l.blocks.len() - 1], Motion::Slide(Vec3::ZERO), refuge)
    });
    let works = &mut l.floor_mut().belfry.lodge;
    (works.gates, works.plates) = (gates, plates);

    let v = |x: f32, y: f32, z: f32| spot(LODGE, 0.0, 0.0, 0.0) + Vec3::new(x, y, z);
    // 놋쇠 자리와 윗마루에서는 둘이 한 화면으로 문을 본다. 눈은 빈 통 위에 뜬다.
    l.both(v(-22.0, UP - 1.2, -13.0), v(-10.0, UP + 9.0, 13.0), View::Chase { way: Way::Hub(hub(UP)), shot: Shot { back: 9.6, up: 3.6, ahead: 5.0, aim: 1.4, ..IN } });
    // 아래에서는 다리의 마루와 눈높이를 맞춘다. 낮으면 다리가 문을 가리고, 높으면 다리가 짝을 가린다.
    l.both(v(-22.0, FLOOR - 1.0, -13.0), v(-12.4, UP - 1.2, 13.0), View::Chase { way: Way::Hub(hub(FLOOR)), shot: Shot { back: 11.0, up: 7.1, ahead: 1.0, aim: 4.8, lens: 66.0, solid: true } });
    stairs(l, LODGE, &LINES, LOW);

    // 문에서 북쪽 마루 위로 물러나며 갠 침상과 난간의 놋쇠를 지나 들어선 사람의 등 뒤에 선다. 한가운데에는 기둥과 종이 있어 비켜 간다.
    let wake = camps()[0] + Vec3::Y * RADIUS;
    let play = View::Chase { way: Way::Stairs(&LINES), shot: LOW };
    let mut end = play.pose(wake, play.dir(wake));
    end.eye.x = end.eye.x.min(super::AXIS[LODGE].x + WALL - 0.6);
    l.floor_mut().reveals.push((LODGE, View::Rail { run: [Vec3::ZERO; 2], eye: [spot(LODGE, 17.6, 84.0, 29.6), end.eye], look: [spot(LODGE, 23.8, 144.5, 28.8), end.target], lens: end.lens }));
}

/// 쓰지 않는 쟁반을 치워 두는 자리.
fn away() -> Vec3 {
    spot(LODGE, 0.0, 0.0, -60.0)
}

fn tell(w: &mut World, n: u8, at: Vec3) {
    w.notify(Event::Cue(8 * LODGE as u8 + n), at);
}

pub(crate) fn step(w: &mut World) {
    record(w);
    let works = &mut w.level.floor_mut().belfry.lodge;
    works.minute = (works.minute + 1) % MINUTE;
    works.beat += 1;
    (0..2).for_each(|n| follow(w, n));
    weigh(w);
    let keys = [0, 1].map(|i| calls(w, i));
    w.level.floor_mut().belfry.keys = keys;
    // 우리 안에 든 사람만 문을 지난다. 쉬는 짝은 함께 데려간다.
    if w.players.iter().flatten().all(|p| caged(p.pos) || crate::glass::resting(p)) {
        cross(w, LODGE);
    }
}

fn works(w: &World) -> &Works {
    &w.level.floor.as_ref().expect("층이다").belfry.lodge
}

/// 문 앞의 우리 안인지.
pub(super) fn caged(p: Vec3) -> bool {
    let [r, a] = polar(LODGE, p);
    p.y > UP && p.y < ROOF && r > CAGE && between(a, 180.0) < 180.0 - BARS
}

/// 여기서 태엽을 쥐면 길이 열리는지. 쥐고 있는 동안과, 빈 놋쇠 자리와 빈 발판 곁이다.
fn calls(w: &World, i: usize) -> bool {
    let (Some(p), lodge) = (&w.players[i], works(w)) else { return false };
    let feet = p.pos - Vec3::Y * RADIUS;
    let empty = |at: Vec3| at.distance(feet) < 2.4 && !lodge.figures.iter().flatten().any(|f| f.last().distance(at) < REACH + 0.6);
    p.active() && (lodge.notes[i].is_some() || SIDES.iter().enumerate().any(|(k, _)| empty(stand(k)) || empty(pad(k))))
}

/// 문이 지나는 자리에는 놋쇠가 서지 않는다.
fn clear(feet: Vec3) -> bool {
    let [r, a] = polar(LODGE, feet);
    feet.y < UP - 1.0 || r < CAGE - 0.6 || SIDES.iter().all(|side| between(a, side * BARS).to_radians() * r > 1.0)
}

/// 태엽을 쥔 동안 발의 자리를 적고, 놓으면 놋쇠를 세운다.
fn record(w: &mut World) {
    let solo = w.solo();
    for i in 0..2 {
        let lodge = works(w);
        let on = lodge.notes[i].is_some();
        let Some(p) = &w.players[i] else {
            // 나간 사람이 적던 것은 버린다.
            let lodge = &mut w.level.floor_mut().belfry.lodge;
            (lodge.notes[i], lodge.open[i]) = (None, false);
            continue;
        };
        let feet = p.pos - Vec3::Y * RADIUS;
        // 다치거나 옮겨진 사람이 적던 것은 버린다.
        let leaps = lodge.notes[i].as_ref().and_then(|notes| notes.last()).is_some_and(|s| s.0.distance(feet) > 1.5);
        let here = p.active() && !leaps;
        let firm = p.ground.is_some() && clear(feet) && w.level.ground_below(p.pos).is_some_and(|g| g.look == Look::Stage && g.normal.y > 0.95 && g.dist < RADIUS + 0.2);
        let keeps = p.held.spell && (on || lodge.open[i]) && here && lodge.notes[i].as_ref().is_none_or(|notes| notes.len() < LONG);
        let (facing, tick, open) = (p.facing, w.tick, !p.held.spell);
        // 혼자면 새로 적을 때 먼저 남긴 것을 짝의 자리로 넘긴다. 쟁반도 함께 넘어가 그 위에 선 사람은 그대로다.
        let lodge = &mut w.level.floor_mut().belfry.lodge;
        lodge.open[i] = open;
        if solo && keeps && !on && lodge.figures[i].is_some() {
            lodge.figures.swap(0, 1);
            lodge.plates.swap(0, 1);
        }
        if keeps {
            lodge.notes[i].get_or_insert_default().push((feet, firm));
            if !on {
                lodge.figures[i] = None;
                lay(w, i, None);
                tell(w, HOLD, feet);
            }
        } else if let Some(notes) = lodge.notes[i].take() {
            let ends = notes.iter().position(|s| s.1).zip(notes.iter().rposition(|s| s.1)).filter(|_| here);
            let Some((from, to)) = ends else {
                tell(w, MISS, feet);
                continue;
            };
            let mut path: Vec<_> = notes[from..=to].iter().map(|s| s.0).collect();
            // 서 있던 동안은 건너뛴다.
            path.dedup_by(|b, a| a.distance(*b) < 0.02);
            let last = path[path.len() - 1];
            if path.iter().all(|p| p.distance(last) < STILL) {
                path = vec![last];
            }
            lodge.figures[i] = Some(Figure { at: (path.len() - 1) as f32, path, way: facing.with_y(0.0).normalize_or(Vec3::X), who: i, born: tick, raised: 0.0 });
            lodge.minute = 0;
            tell(w, CAST, last);
        }
    }
}

/// `n`번 놋쇠의 쟁반을 발이 `feet`에 있고 `way`를 보는 머리 위에 싣는다. 없으면 바닥 밑에 치운다.
fn lay(w: &mut World, n: usize, held: Option<(Vec3, Vec3)>) {
    let at = held.map_or(away(), |(feet, _)| feet + Vec3::Y * (PLATE[0] - 0.12));
    let rot = held.map_or(Quat::IDENTITY, |(_, way)| Quat::from_rotation_y((-way.z).atan2(way.x)));
    let floor = w.level.floor_mut();
    let set = &mut floor.sets[floor.belfry.lodge.plates[n]];
    (set.blocks[0].1, set.blocks[0].2) = (at, rot);
    let n = set.blocks[0].0;
    let block = &mut w.level.blocks[n];
    (block.center, block.rot) = (at, rot);
}

/// 놋쇠가 이번 분의 때에 맞는 자리로 길을 따라 한 걸음 간다. 쟁반에 사람이 서 있으면 내려설 때까지 기다린다.
fn follow(w: &mut World, n: usize) {
    let lodge = works(w);
    let (minute, ridden) = (lodge.minute, w.riding(lodge.plates[n]));
    let Some(f) = &mut w.level.floor_mut().belfry.lodge.figures[n] else { return };
    let end = (f.path.len() - 1) as f32;
    // 정각에 끝자리에 닿도록 돌아오는 데 걸리는 만큼 먼저 나선다. 길이 길면 처음 자리까지 못 가고 돌아선다.
    let left = f.path[f.at as usize..].windows(2).map(|p| p[0].distance(p[1])).sum::<f32>() / PACE;
    let goal = if ridden || minute < HELD || minute as f32 + left + 2.0 >= MINUTE as f32 { end } else { 0.0 };
    // 윗마루에서는 이지 않는다. 딛고 우리를 넘지 못하고, 발판에는 무게만 싣는다.
    let bears = goal == end && f.last().y < UP - 1.0;
    // 쟁반을 내려 든 다음에 걷는다.
    if f.at == goal || f.raised > 0.0 && goal != end {
        f.raised = (f.raised + if bears { 0.08 } else { -0.08 }).clamp(0.0, 1.0);
    } else {
        let from = f.feet();
        let far = from.distance(f.spot((f.at + (goal - f.at).signum()).clamp(0.0, end)));
        f.at += (goal - f.at).clamp(-1.0, 1.0) * (PACE / far.max(PACE));
        f.way = (f.feet() - from).with_y(0.0).try_normalize().unwrap_or(f.way);
    }
    let held = (f.raised == 1.0).then(|| (f.feet(), f.way));
    lay(w, n, held);
}

/// 발판을 읽고 사슬이 걸린 문을 움직인다.
fn weigh(w: &mut World) {
    let solo = w.solo();
    let feet: Vec<_> = w.players.iter().flatten().filter(|p| p.active() && p.ground.is_some()).map(|p| p.pos - Vec3::Y * RADIUS).collect();
    let figures: Vec<_> = works(w).figures.iter().flatten().map(Figure::feet).collect();
    for k in 0..2 {
        let press = if figures.iter().any(|p| weighs(k, *p)) { 1.0 } else if feet.iter().any(|p| weighs(k, *p)) { LIGHT } else { 0.0 };
        let on = press > 0.0;
        let lodge = &mut w.level.floor_mut().belfry.lodge;
        let was = std::mem::replace(&mut lodge.pressed[k], on);
        lodge.sunk[k] += (press - lodge.sunk[k]).clamp(-0.1, 0.1);
        let gate = lodge.gates[hauls(solo, k)];
        if on != was {
            tell(w, if on { PRESS } else { FREE }, pad(k));
        }
        let old = w.level.floor_mut().sets[gate].value;
        let done = w.turn_to(gate, press, if press > old { OPEN } else { SHUT });
        if done && old != press && press != LIGHT {
            tell(w, if on { RAISED } else { SHUTS }, spot(LODGE, 18.7, SIDES[hauls(solo, k)] * BARS, UP + 1.0));
        }
    }
}

pub(crate) fn bot(w: &World, i: usize) -> Option<Input> {
    let p = w.players[i].as_ref()?;
    let (b, lodge) = (Bot::new(w, i, p), works(w));
    let [r, a] = polar(LODGE, p.pos);
    let up = |p: &crate::Player| p.stood > UP - 0.5;
    let here = usize::from(a > 180.0);
    let mate = w.players[1 - i].as_ref().filter(|_| !w.absent(1 - i));
    // 제자리에서 쥐었다 놓는다.
    let leave = |at: Vec3| {
        let near = (at - b.feet()).with_y(0.0).length() < 0.5 && p.ground.is_some();
        let held = lodge.notes[i].as_ref().map_or(0, Vec::len);
        // 쌓인 쟁반과 통 사이로 돌아간다.
        let far = between(a, polar(LODGE, at)[1]) > 14.0;
        let to = if !up(p) && far { spot(LODGE, 14.6, a + if a < polar(LODGE, at)[1] { 9.0 } else { -9.0 }, FLOOR) } else { at };
        Input { spell: near && held < 6 && p.speed() < 2.0, ..if near { Input::default() } else { b.walk(to) } }
    };
    let on = |f: &Option<Figure>, at: Vec3| f.as_ref().is_some_and(|f| f.last().distance(at) < REACH);
    // 놋쇠 자리가 아닌 데서 쟁반에 올라섰으면 놋쇠가 움직일 수 있게 내려선다.
    let perch = lodge.figures.iter().flatten().any(|f| (p.stood - f.last().y - PLATE[0]).abs() < 0.3 && f.last().distance(p.pos.with_y(f.last().y)) < 2.0 && (0..2).all(|k| f.last().distance(stand(k)) > REACH));
    if perch && p.ground.is_some() {
        return Some(b.walk(spot(LODGE, 16.0, a + if a < 180.0 { 14.0 } else { -14.0 }, FLOOR)));
    }
    if !up(p) {
        if between(a, 180.0) > 40.0 {
            return None;
        }
        let own = if mate.is_some() { i } else { here };
        let done = |k: usize| lodge.figures.iter().any(|f| on(f, stand(k)) && f.as_ref().is_some_and(|f| f.raised == 1.0));
        // 짝이 있으면 저마다 제자리에 하나씩 남기고 짝의 것을 딛는다. 짝이 이미 올랐으면 제 것이라도 딛는다.
        let theirs = mate.filter(|m| !up(m)).map(|_| 1 - own);
        let climb = match theirs {
            _ if p.stood > FLOOR + 1.0 || p.ground.is_none() => Some(here),
            Some(k) if done(k) && done(own) => Some(k),
            Some(_) => None,
            None => (0..2).find(|&k| done(k)),
        };
        let Some(k) = climb else {
            return Some(if lodge.figures.iter().any(|f| on(f, stand(own))) { Input::default() } else { leave(stand(own)) });
        };
        let (at, goal) = (stand(k), spot(LODGE, 19.2, SIDES[k] * STAND[1], UP));
        let away = (at - p.pos).with_y(0.0).length();
        let high = p.stood > FLOOR + PLATE[0] - 0.3;
        let feet = b.feet().y;
        return Some(if p.ground.is_some() {
            // 쟁반의 밑을 들이받지 않게 두어 걸음 물러나서 뛴다.
            let back = away < 2.2;
            if high { Input { jump: b.hop(away < 0.5), ..b.walk(at) } } else { Input { jump: b.hop(!back && away < 3.4), ..b.walk(if back { spot(LODGE, STAND[0], SIDES[k] * (STAND[1] - 14.0), FLOOR) } else { at }) } }
        } else {
            // 쟁반에서 곧게 솟았다가 윗마루보다 높아진 다음에 들어간다.
            let top = FLOOR + PLATE[0];
            let again = p.air_jump && p.vel.y < 1.0 && !p.held.jump && (high || feet < top + 0.3 && away > 1.0);
            let go = if high && feet > UP - 0.6 { b.walk(goal) } else if feet > top || away > 2.4 { b.walk(at) } else { Input::default() };
            Input { jump: b.hop(false) || again, ..go }
        });
    }
    if caged(p.pos) {
        return Some(b.walk(spot(LODGE, 20.2, 180.0 + b.lane * 3.0, UP)));
    }
    if mate.is_some_and(|m| !up(m)) {
        // 제 놋쇠를 짝이 딛고 오를 때까지 그대로 둔다.
        return Some(b.walk(spot(LODGE, 19.2, SIDES[here] * 160.0, UP)));
    }
    let raised = |k: usize| w.level.floor.as_ref().is_some_and(|f| f.sets[lodge.gates[k]].value > 0.75);
    let mine = (0..2).find(|&k| on(&lodge.figures[i], pad(k)));
    // 둘이 같은 쪽에 올랐으면 2P가 건너편으로 간다.
    let same = mate.is_some_and(|m| usize::from(polar(LODGE, m.pos)[1] > 180.0) == here);
    let gate = (0..2).find(|&k| raised(k) && mine.is_some());
    let goal = match (mine, gate) {
        (None, _) => {
            let k = (0..2).find(|&k| on(&lodge.figures[1 - i], pad(k)) && mate.is_some()).map_or(if same && i == 1 { 1 - here } else { here }, |k| 1 - k);
            if here == k || r > CAGE && between(a, SIDES[k] * PAD[1]) < 9.0 {
                return Some(leave(pad(k)));
            }
            spot(LODGE, PAD[0], SIDES[k] * PAD[1], UP)
        }
        (Some(_), Some(_)) => {
            let near = if raised(here) { here } else { 1 - here };
            spot(LODGE, 18.8, SIDES[near] * 175.0, UP)
        }
        // 짝이 건너편 문을 들어 주기를 기다린다.
        _ => return Some(Input::default()),
    };
    let [_, to] = polar(LODGE, goal);
    // 다른 쪽으로는 우리의 안쪽을 돌아 건넌다.
    let across = (to > 180.0) != (a > 180.0) && between(to, a) > 5.0 && !(between(a, SIDES[here] * 175.0) < 9.0 && raised(here) && mine.is_some());
    let target = if across {
        let way = if a > 180.0 { -1.0 } else { 1.0 };
        // 윗마루의 끝에서 모서리를 질러 떨어지지 않게 다리에 올라선 다음 안쪽으로 튼다.
        if between(a, 180.0) > 13.0 && r > 16.0 { spot(LODGE, 18.3, 180.0 - way * 12.0, UP) } else if r > CAGE - 0.8 { spot(LODGE, 14.9, 180.0 - way * 11.8, UP) } else { spot(LODGE, 15.0, a + way * 10.0, UP) }
    } else if r < CAGE && between(a, 180.0) < 11.6 {
        spot(LODGE, 15.0, a + if a > 180.0 { 8.0 } else { -8.0 }, UP)
    } else if r < 18.0 && between(a, 180.0) < 16.0 && between(to, 180.0) < 9.0 {
        spot(LODGE, 18.9, SIDES[here] * 167.2, UP)
    } else {
        goal
    };
    Some(b.walk(target))
}

/// 앞만 누르는 사람이 여기서 장치를 기다리는지. 태엽 버튼이 뜬 자리에 선 때부터, 놋쇠를 남기고 우리에 들 때까지다.
#[cfg(test)]
pub(crate) fn waits(w: &World, i: usize) -> bool {
    w.players[i].as_ref().is_some_and(|p| calls(w, i) || works(w).figures.iter().any(Option::is_some) && between(polar(LODGE, p.pos)[1], 180.0) < 40.0 && !caged(p.pos))
}

#[cfg(test)]
mod tests {
    use super::super::tests::{ALL, run, run_room, wake};
    use super::*;

    const SPELL: Input = Input { spell: true, ..Input::IDLE };
    const IDLE: [Input; 2] = [Input::IDLE; 2];

    fn seat(w: &mut World, i: usize, at: Vec3) {
        w.players[i].as_mut().unwrap().seat(at + Vec3::Y * RADIUS, Vec3::NEG_X);
        (0..4).for_each(|_| w.step(IDLE));
    }

    fn cast(w: &mut World, i: usize, at: Vec3) {
        seat(w, i, at);
        let press = |on: bool| std::array::from_fn(|n| if n == i && on { SPELL } else { Input::IDLE });
        (0..5).for_each(|_| w.step(press(true)));
        (0..30).for_each(|_| w.step(press(false)));
    }

    fn feet(w: &World, i: usize) -> Vec3 {
        w.players[i].as_ref().unwrap().pos - Vec3::Y * RADIUS
    }

    /// 두 번 힘껏 뛰어 윗마루에 올라서는지.
    fn climbs(w: &mut World, from: Vec3) -> bool {
        seat(w, 0, from);
        let [_, a] = polar(LODGE, from);
        for t in 0..150 {
            let p = w.players[0].as_ref().unwrap();
            let jump = t == 1 || p.ground.is_none() && (p.vel.y > 0.0 || p.air_jump && p.vel.y < 0.5 && !p.held.jump);
            let input = if t > 24 { Bot::new(w, 0, p).walk(spot(LODGE, 19.4, a.clamp(148.0, 212.0), 0.0)) } else { Input::IDLE };
            w.step([Input { jump, ..input }, Input::IDLE]);
            if feet(w, 0).y > UP - 0.1 && w.players[0].as_ref().unwrap().ground.is_some() {
                return true;
            }
        }
        false
    }

    #[test]
    fn every_team_climbs_over_its_echoes() {
        for players in ALL {
            println!("{players:?} {}틱", run_room(LODGE, players));
        }
    }

    /// 바닥과 침상에서는 못 오르고, 놋쇠가 인 쟁반에서는 오른다.
    #[test]
    fn only_a_tray_reaches_the_loft() {
        let mut w = wake(&[0], 5, 0.0);
        for (r, a) in [(15.6, 157.0), (16.6, 150.0), (19.6, 140.0), (19.0, 180.0), (16.5, 200.0)] {
            assert!(!climbs(&mut w, spot(LODGE, r, a, FLOOR)), "{r} {a}");
        }
        for a in BEDS {
            assert!(!climbs(&mut w, spot(LODGE, 19.4, a, FLOOR + 0.4)), "침상 {a}");
        }
        for k in 0..2 {
            assert!(!climbs(&mut w, stack(k).0 + Vec3::Y * STACK[0]), "쌓인 쟁반 {k}");
        }
        cast(&mut w, 0, stand(0));
        assert!(climbs(&mut w, stand(0) + Vec3::Y * PLATE[0]));
    }

    /// 발판에 놋쇠를 남겨야만 우리에 든다. 문이 닫히기 전에 돌아 들어갈 수 없고, 짝의 쟁반으로 우리를 넘지도 못한다.
    #[test]
    fn the_cage_opens_only_to_an_echo() {
        // 우리의 둘레 어디에서 안쪽으로 밀어도 못 든다.
        for (r, a) in [(19.0, 167.0), (15.4, 173.0), (15.2, 180.0), (15.4, 187.0), (19.0, 193.0)] {
            for y in [UP, UP + PLATE[0]] {
                let mut w = wake(&[0], 5, 0.0);
                if y > UP {
                    cast(&mut w, 0, spot(LODGE, r, a, UP));
                }
                seat(&mut w, 0, spot(LODGE, r, a, y));
                for t in 0..240 {
                    let p = w.players[0].as_ref().unwrap();
                    let jump = t % 80 == 2 || p.ground.is_none() && (p.vel.y > 0.0 || p.air_jump && !p.held.jump && p.vel.y < 0.5);
                    let input = Bot::new(&w, 0, p).walk(spot(LODGE, 19.6, 180.0, UP));
                    w.step([Input { jump, dash: t % 30 == 0, ..input }, Input::IDLE]);
                    assert!(!caged(w.players[0].as_ref().unwrap().pos), "{r} {a} {y} {t}");
                }
            }
        }
        // 제 몸으로 누르고 곧장 문으로 돌진해도 무릎 높이라 못 지난다.
        let mut w = wake(&[0], 5, 0.0);
        seat(&mut w, 0, pad(0));
        (0..60).for_each(|_| w.step(IDLE));
        assert!(works(&w).pressed[0]);
        for t in 0..90 {
            let p = w.players[0].as_ref().unwrap();
            w.step([Input { dash: t % 20 == 0, ..Bot::new(&w, 0, p).walk(spot(LODGE, 19.0, 180.0, UP)) }, Input::IDLE]);
        }
        assert!(!caged(w.players[0].as_ref().unwrap().pos));
    }

    /// 내 놋쇠는 짝의 문을 들고, 내려오는 문은 밑에 선 사람을 누르지 않는다.
    #[test]
    fn a_pad_lifts_the_far_gate_and_never_drops_it_on_anyone() {
        let mut w = wake(&[0, 1], 5, 0.0);
        cast(&mut w, 0, pad(0));
        (0..60).for_each(|_| w.step(IDLE));
        let value = |w: &World, k: usize| w.level.floor.as_ref().unwrap().sets[works(w).gates[k]].value;
        assert_eq!([value(&w, 0), value(&w, 1)], [0.0, 1.0]);
        seat(&mut w, 1, spot(LODGE, 18.7, -BARS, UP));
        // 놋쇠를 거두면 문은 사람의 머리 위에서 멈춘다.
        seat(&mut w, 0, spot(LODGE, 16.0, 120.0, FLOOR));
        (0..5).for_each(|_| w.step([SPELL, Input::IDLE]));
        (0..90).for_each(|_| w.step(IDLE));
        assert!(value(&w, 1) > 0.2, "{}", value(&w, 1));
        assert!(w.players[1].as_ref().unwrap().active());
        seat(&mut w, 1, spot(LODGE, 18.7, 200.0, UP));
        (0..60).for_each(|_| w.step(IDLE));
        assert_eq!(value(&w, 1), 0.0);
    }

    /// 혼자면 제 발판에 남긴 놋쇠가 곁의 문을 들고, 윗마루의 놋쇠는 쟁반을 이지 않는다.
    #[test]
    fn alone_the_near_gate_rises() {
        let mut w = wake(&[0], 5, 0.0);
        cast(&mut w, 0, pad(0));
        (0..60).for_each(|_| w.step(IDLE));
        let floor = w.level.floor.as_ref().unwrap();
        assert_eq!(works(&w).gates.map(|n| floor.sets[n].value), [1.0, 0.0]);
        assert_eq!(works(&w).figures[0].as_ref().unwrap().raised, 0.0);
    }

    /// 쟁반의 가장자리에 걸친 사람은 허공에 놋쇠를 남기지 못한다.
    #[test]
    fn no_echo_stands_on_air() {
        for off in [0.0, 0.6, 1.0, 1.15, 1.2, 1.3, 1.4, 1.6] {
            let mut w = wake(&[0, 1], 5, 0.0);
            cast(&mut w, 1, stand(0));
            cast(&mut w, 0, stand(0) + Vec3::new(off, PLATE[0], 0.0));
            assert!(works(&w).figures[0].as_ref().is_none_or(|f| (f.last().y - FLOOR).abs() < 0.1), "{off}");
        }
    }

    /// 앞만 누르면 놋쇠 자리에서 멈추고 태엽 버튼이 뜬다. 거기서 쥐었다 놓은 놋쇠를 딛고 오를 수 있다.
    #[test]
    fn forward_alone_stops_at_the_stand() {
        for (camp, off) in [(5, 0.0), (5, 1.5), (6, -1.5), (6, 0.0), (6, 1.5)] {
            let mut w = wake(&[0], camp, off);
            w.reveal = None;
            (0..900).for_each(|_| w.step([super::super::forward(&w, 0), Input::IDLE]));
            let at = feet(&w, 0);
            assert!(calls(&w, 0) && at.distance(stand(0)) < 1.3, "{camp} {off} {:?}", polar(LODGE, at));
            cast(&mut w, 0, at);
            assert!(climbs(&mut w, at + Vec3::Y * PLATE[0]), "{camp} {off}");
        }
    }

    /// 여는 화면의 눈은 한가운데의 기둥과 종을 비켜 간다.
    #[test]
    fn the_opening_goes_around_the_axis() {
        let w = wake(&[0], 5, 0.0);
        let Some((_, View::Rail { eye, .. })) = w.level.floor.as_ref().unwrap().reveals.iter().find(|r| r.0 == LODGE) else { panic!("여는 화면") };
        assert!((0..=60).all(|k| polar(LODGE, eye[0].lerp(eye[1], k as f32 / 60.0))[0] > 10.5));
    }

    /// 태엽까지 마구 눌러 아무 데나 놋쇠를 남긴 다음에도 끝까지 간다.
    #[test]
    fn mashing_the_spring_strands_no_one() {
        for (seed, players) in (0..30u32).flat_map(|n| ALL.map(|p| (n, p))) {
            let mut w = wake(players, 5 + (seed % 2) as usize, 0.0);
            let mut dice = seed * 7919 + 1;
            let mut now = IDLE;
            for t in 0..420 {
                if t % 14 == 0 {
                    now = [0, 1].map(|_| {
                        dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                        let n = dice >> 16;
                        Input { stick: glam::Vec2::from_angle(n as f32), jump: n & 1 > 0, spell: n & 6 > 0, dash: n & 8 > 0, ..Input::IDLE }
                    });
                }
                w.step(now);
            }
            let out = |w: &World| w.room() != Some(LODGE);
            assert!(run(&mut w, 60 * 60, |w, i| w.bot(i), out), "{seed} {players:?} {:?}", w.players.iter().flatten().map(|p| (polar(LODGE, p.pos), p.pos.y)).collect::<Vec<_>>());
        }
    }

    /// 걸으며 적으면 끝에 서서 쟁반을 이었다가 내려 들고 처음 자리로 다녀온다. 쟁반에 사람이 서 있으면 떠나지 않는다.
    #[test]
    fn a_walked_echo_repeats_the_walk() {
        let mut w = wake(&[0], 5, 0.0);
        let [from, to] = [90.0, 110.0].map(|a| spot(LODGE, 15.8, a, FLOOR));
        seat(&mut w, 0, from);
        for _ in 0..100 {
            let p = w.players[0].as_ref().unwrap();
            let there = (to - p.pos).with_y(0.0).length() < 0.6;
            w.step([Input { spell: !there, ..if there { Input::IDLE } else { Bot::new(&w, 0, p).walk(to) } }, Input::IDLE]);
        }
        let figure = |w: &World| works(w).figures[0].clone().unwrap();
        let (mut near, mut stood) = (f32::MAX, 0);
        for _ in 0..2 * MINUTE {
            w.step(IDLE);
            let f = figure(&w);
            near = near.min(f.feet().distance(from));
            stood += u32::from(f.raised == 1.0);
            assert!(f.raised == 0.0 || f.there());
        }
        assert!(near < 1.0 && (100..400).contains(&stood), "{near} {stood}");
        while !figure(&w).there() || figure(&w).raised < 1.0 {
            w.step(IDLE);
        }
        let last = figure(&w).last();
        seat(&mut w, 0, last + Vec3::Y * PLATE[0]);
        (0..2 * MINUTE).for_each(|_| w.step(IDLE));
        assert!(feet(&w, 0).y > FLOOR + 2.0);
    }

    /// 혼자면 마지막에 남긴 둘이 남고, 둘이면 저마다 하나씩이다.
    #[test]
    fn the_last_two_echoes_stay() {
        for (players, spots) in [(&[0usize][..], [110.0, 130.0]), (&[0, 1], [130.0, 0.0])] {
            let mut w = wake(players, 5, 0.0);
            for a in [90.0, 110.0, 130.0] {
                cast(&mut w, 0, spot(LODGE, 16.0, a, FLOOR));
            }
            let mut left: Vec<_> = works(&w).figures.iter().flatten().map(|f| polar(LODGE, f.last())[1].round()).collect();
            left.sort_by(f32::total_cmp);
            assert_eq!(left, spots.into_iter().filter(|a| *a > 0.0).collect::<Vec<_>>());
        }
    }

    /// 짝이 언제 나가고 들어와도 남은 사람은 끝까지 간다.
    #[test]
    fn leaving_midway_strands_no_one() {
        for (gone, t) in (0..2).flat_map(|i| (120..900).step_by(130).map(move |t| (i, t))) {
            let mut w = wake(&[0, 1], 5, 0.0);
            let out = |w: &World| w.room() != Some(LODGE);
            run(&mut w, t, |w, i| w.bot(i), out);
            w.leave(gone);
            if t % 260 == 120 && !out(&w) {
                run(&mut w, 100, |w, i| w.bot(i), out);
                w.join(gone);
            }
            assert!(run(&mut w, 60 * 60, |w, i| w.bot(i), out), "{gone} {t}");
        }
    }
}
