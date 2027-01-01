//! 방 2 "갈라진 고리"(y 42 → 30). 갱의 둘레를 두 쪽으로 갈라 내려가 건너편에서 만나고, 지붕 있는 다리로 모형 방에 간다. 쉬는 방이다.
//!
//! 두 길의 끝마다 세워 둔 도개교가 있다. 누구든 그 앞의 발판을 밟으면 줄로 이어진 두 다리가 함께 눕는다. 기다리는 사람은 없다.
//! 길을 도는 동안 화면은 바깥에서 갱 건너를 비스듬히 본다. 스틱은 그래도 길을 따른다(`camera`의 `Way::Round`).

use std::sync::LazyLock;

use glam::Vec3;

use super::{AXIS, RING, WALL, along, beside, cross, curve, deck, end, lane, line, polar, rail, shell, spot, stairs, turn};
use crate::camera::{Shot, View, Way};
use crate::level::{Block, Level, Look, SwitchKind};
use crate::rpg::Event;
use crate::turn::Motion;
use crate::{Input, World};

/// 이 방의 장치가 기억하는 것.
#[derive(Clone, Default, Debug)]
pub struct Works {
    /// 도개교 둘의 `Floor::sets` 번호. `SIDES`의 차례다.
    pub leaves: [usize; 2],
    /// 발판을 밟은 틱. 다리가 내려온 기록을 이어 하면 비어 있고, 그때는 처음부터 누워 있다.
    pub loosed: Option<u32>,
}

/// 솟는 쪽과 가라앉는 쪽.
pub const SIDES: [f32; 2] = [1.0, -1.0];
/// 두 길 끝의 발판.
pub const MEET: usize = 24;
/// 세워 둔 도개교의 각(라디안). 갱 쪽으로 조금 기울어 있어 줄을 놓으면 제 무게로 눕는다.
pub const RAISED: f32 = 1.42;
/// 도개교가 눕는 틱.
pub const DROP: u32 = 76;
/// 도개교 앞의 반듯한 발판이 시작하는 데(길의 `t`)와, 도개교에서 잰 길이.
pub const LANDING: f32 = 0.95;
pub const TREAD: f32 = 3.0;
/// 가라앉는 길의 가운데, 버팀벽에 판 벽감에 놓인 돌걸상의 반지름과, 길에서 거기로 내민 돌바닥의 반폭(도)과 바깥 끝.
pub const SEAT: f32 = 31.5;
pub const APRON: [f32; 2] = [5.0, 30.6];
/// 솟는 길의 가운데에 남은 옛 회랑의 안벽. 가운데에 난 창으로 건너편의 걸상이 보인다: 반지름, 반폭, 창의 반폭, 높이.
pub const PANE: [f32; 4] = [20.1, 2.9, 1.5, 4.4];

/// `Event::Cue`의 번호: 발판이 내려앉고 걸쇠가 빠진다, 다리가 눕는다, 지붕에 비가 든다.
pub(crate) const CUE: u8 = 16;

pub const TOP: f32 = 42.0;
pub const LOW: f32 = 30.0;
/// 들어온 문과 만나는 문의 각, 두 끝의 돌바닥이 두 쪽으로 뻗은 각.
pub const DOORS: [f32; 2] = [215.0, 35.0];
pub const APART: f32 = 14.0;
/// 고리의 한가운데 반지름, 길과 다리의 반폭, 갱 쪽 난간의 높이.
pub const ROUND: f32 = 26.0;
pub const HALF: [f32; 2] = [3.0, 2.0];
pub const RAIL: f32 = 0.9;
/// 돌바닥의 안쪽과 바깥쪽.
pub const PAVED: [f32; 2] = [22.8, 34.0];
/// 비 치는 다리의 바닥에서 지붕까지. 지붕은 `BRIDGE`의 이 점부터 덮는다.
pub const ROOF: f32 = 3.9;
pub const EAVES: usize = 10;
/// 다리의 왼쪽 창으로 건너다보이는 성. 불 켜진 데가 이긴 세 층뿐이다.
pub const CASTLE: Vec3 = Vec3::new(AXIS[RING].x - 110.0, 47.0, -130.0);
/// 비 치는 다리. 아성의 가운데에서 잰 x와 z다.
pub const COVERED: [[f32; 2]; 7] = [[21.3, -14.9], [29.0, -20.3], [37.0, -23.0], [43.0, -27.5], [44.5, -34.0], [42.0, -40.0], [41.5, -46.0]];

/// 한쪽 길. `side`가 1이면 솟는 쪽이고 -1이면 가라앉는 쪽이다. `t`는 갈림에서 도개교까지 0..1이다.
pub fn at(side: f32, t: f32) -> Vec3 {
    let wave = std::f32::consts::PI * t;
    // 끝의 발판은 반듯하다.
    let down = (t / LANDING).min(1.0);
    spot(RING, ROUND + 2.4 * (3.0 * wave).sin(), DOORS[0] + side * (APART + 136.0 * t), TOP - 12.0 * down + side * 5.0 * (std::f32::consts::PI * down).sin())
}

pub fn run(side: f32) -> Vec<Vec3> {
    (0..=40).map(|k| at(side, k as f32 / 40.0)).collect()
}

/// `p`가 갈림에서 그쪽 길을 따라 얼마나 갔는지: 쪽과 `t`.
fn part(p: Vec3) -> [f32; 2] {
    let turned = (polar(RING, p)[1] - DOORS[0] + 180.0).rem_euclid(360.0) - 180.0;
    [turned.signum(), (turned.abs() - APART) / 136.0]
}

/// 도개교의 두 끝. 첫 점이 돌쩌귀다.
pub fn leaf(side: f32) -> [Vec3; 2] {
    [at(side, 1.0), spot(RING, ROUND, DOORS[1] - side * APART, LOW)]
}

pub static BRIDGE: LazyLock<Vec<Vec3>> = LazyLock::new(|| curve(&COVERED.map(|[x, z]| AXIS[RING] + Vec3::new(x, LOW, z)), 8));

pub static LINES: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| [1.0, -1.0].map(|side| {
    let door = |r: f32, a: f32| spot(RING, r, DOORS[0] + side * a, TOP);
    let mut road = curve(&[door(34.6, 0.0), door(32.5, 0.4), door(29.0, 3.4), door(26.6, 8.8), at(side, 0.0)], 4);
    road.extend(run(side));
    let [_, end] = leaf(side);
    road.extend(curve(&[end, spot(RING, 27.4, DOORS[1] - side * 6.5, LOW), BRIDGE[8]], 4));
    road.extend(&BRIDGE[9..]);
    line(road)
}).into());

pub(super) fn enter() -> (Vec3, Vec3) {
    let a = DOORS[0];
    (spot(RING, 34.6, a, TOP), super::around(-1.0, a, 0.0))
}

pub fn out() -> (Vec3, Vec3) {
    end(&BRIDGE)
}

pub(crate) fn camps() -> Vec<Vec3> {
    vec![spot(RING, 30.0, DOORS[0], TOP), AXIS[RING] + Vec3::new(43.0, LOW, -27.5)]
}

pub(crate) fn lanterns() -> Vec<Vec3> {
    vec![spot(RING, 31.6, 226.0, TOP), AXIS[RING] + Vec3::new(41.6, LOW, -28.7)]
}

pub(crate) fn lamps() -> Vec<Vec3> {
    // 갱 쪽 난간에 붙어 선다. 건너편에서 보면 두 줄의 불빛이 벌어졌다 모인다.
    [along(&run(1.0), 8.6, 2.5), along(&run(-1.0), 8.6, -2.5), along(&BRIDGE[8..], 8.6, -1.7), [22.5, 47.5].map(|a| spot(RING, 32.0, a, LOW)).into(), vec![seat(31.0, -1.75)]].concat()
}

/// 걸상이 있는 벽감 앞의 자리. 가운데에서 `off`도 비껴 선다.
pub fn seat(r: f32, off: f32) -> Vec3 {
    let low = at(-1.0, 0.5);
    spot(RING, r, polar(RING, low)[1] + off, low.y)
}

/// 비 치는 다리의 왼쪽과 오른쪽 기둥이 선 자리.
pub fn posts() -> [Vec<Vec3>; 2] {
    [2.02, -2.02].map(|by| along(&BRIDGE[EAVES..], 2.7, by))
}

/// 길의 끝과 문간에서는 등 뒤에서, 도는 동안에는 바깥에서 갱 건너를 본다.
const SHOT: Shot = Shot { back: 9.0, up: 4.5, ahead: 5.0, aim: 1.0, lens: 62.0, solid: true };
const ACROSS: Shot = Shot { back: 7.8, up: 4.0, ahead: 5.0, aim: 1.2, lens: 62.0, solid: true };
/// 도는 화면이 갱의 가운데에서 비껴 보는 각(라디안). 0이면 가운데를 똑바로 본다.
const ASKANCE: f32 = 0.7;

pub(crate) fn level(l: &mut Level) {
    let c = AXIS[RING];
    shell(l, c, WALL, [22.0, 62.0], &[[DOORS[0], 5.0, TOP], [DOORS[1], 5.0, LOW]]);
    let [a, b] = DOORS;
    deck(l, c, [PAVED[0], PAVED[1] + 3.0], [a - APART, a + APART], TOP);
    // 도개교는 곧고 돌바닥의 끝은 둥글어, 그 사이가 벌어지지 않게 조금 더 내민다.
    deck(l, c, [PAVED[0], PAVED[1] + 3.0], [b - APART - 1.0, b + APART + 1.0], LOW);
    for side in SIDES {
        let road = run(side);
        lane(l, &road, HALF[0]);
        rail(l, &beside(&road, side * (HALF[0] - 0.12)), RAIL);
        rail(l, &leaf(side).map(|p| p - (p - c).with_y(0.0).normalize() * (HALF[0] - 0.12)), RAIL);
    }
    bridges(l);
    for (a, y) in [(a, TOP), (b, LOW)] {
        let edge: Vec<Vec3> = (0..=6).map(|k| spot(RING, PAVED[0] + 0.3, a - APART + APART * k as f32 / 3.0, y)).collect();
        rail(l, &edge, RAIL);
    }
    // 가라앉는 길에서 벽감으로 내민 돌바닥과 걸상, 솟는 길의 안벽. 창의 두 옆과 위만 막혔다.
    let [low, high] = [-1.0, 1.0].map(|side| at(side, 0.5));
    let ([_, sat], [_, seen]) = (polar(RING, low), polar(RING, high));
    deck(l, c, [26.2, APRON[1]], [sat - APRON[0], sat + APRON[0]], low.y);
    deck(l, c, [APRON[1], 32.0], [sat - 2.3, sat + 2.3], low.y);
    l.blocks.push(Block { center: spot(RING, SEAT, sat, low.y + 0.24), half: Vec3::new(0.3, 0.24, 0.75), rot: turn(sat), look: Look::Stage });
    // 벽감이 난 버팀벽의 두 옆과 위, 솟는 길의 버팀벽 두 단. 도는 눈이 돌 속에 들지 않는다.
    let mut stone = |mid: Vec3, a: f32, [x, y, z]: [[f32; 2]; 3]| {
        let (from, to) = (Vec3::new(x[0], y[0], z[0]), Vec3::new(x[1], y[1], z[1]));
        l.blocks.push(Block { center: mid + turn(a) * ((from + to) / 2.0), half: (to - from) / 2.0, rot: turn(a), look: Look::Stage });
    };
    for z in [[-2.7, -1.35], [1.35, 2.7]] {
        stone(seat(APRON[1], 0.0), sat, [[0.0, 2.4], [-8.0, 5.0], z]);
    }
    stone(seat(APRON[1], 0.0), sat, [[0.0, 2.4], [3.1, 5.0], [-1.35, 1.35]]);
    for (x, y) in [(0.0, [-9.0, 1.7]), (0.55, [1.7, 5.0]), (1.15, [5.0, 8.6])] {
        stone(spot(RING, APRON[1], seen, high.y), seen, [[x, 2.5], y, [-2.2, 2.2]]);
    }
    let [r, wide, open, tall] = PANE;
    for (z, half, y) in [(-(wide + open) / 2.0, (wide - open) / 2.0, [0.0, tall]), ((wide + open) / 2.0, (wide - open) / 2.0, [0.0, tall]), (0.0, open, [3.4, tall])] {
        let center = spot(RING, r, seen, high.y + (y[0] + y[1]) / 2.0) + turn(seen) * Vec3::Z * z;
        l.blocks.push(Block { center, half: Vec3::new(0.3, (y[1] - y[0]) / 2.0, half), rot: turn(seen), look: Look::Stage });
    }
    lane(l, &BRIDGE, HALF[1]);
    for side in SIDES {
        rail(l, &beside(&BRIDGE[12..], side * (HALF[1] - 0.12)), RAIL);
    }
    // 지붕 밑에서는 낮게 따라간다. 화면이 지붕 위로 나가면 사람이 널에 가린다.
    lane(l, &BRIDGE[EAVES..].iter().map(|p| *p + Vec3::Y * ROOF).collect::<Vec<_>>(), HALF[1] + 0.5);
    super::doorway(l, &LINES, enter());
    let shot = Shot { back: 5.4, up: 1.5, ahead: 4.0, aim: 1.1, lens: 66.0, solid: true };
    l.both(c + Vec3::new(31.0, LOW - 2.0, -50.0), c + Vec3::new(50.0, LOW + 3.6, -19.0), View::Chase { way: Way::Stairs(&LINES), shot });
    // 길의 끝에서는 앞에 선 다리가 눕고 그 너머의 문이 드러나는 것을 똑바로 본다.
    let back = View::Chase { way: Way::Stairs(&LINES), shot: SHOT };
    let round = |side: f32| View::Chase { way: Way::Round { axis: c, turn: -side * ASKANCE }, shot: ACROSS };
    for ([x, z], view) in [
        ([[18.0, 37.0], [-37.0, 6.0]], back),
        ([[3.0, 37.0], [-37.0, -14.0]], back),
        ([[-18.5, 37.0], [14.5, 37.0]], round(1.0)),
        ([[14.0, 37.0], [6.0, 14.5]], round(1.0)),
        ([[-37.0, -17.0], [-37.0, 10.0]], round(-1.0)),
        ([[-17.0, 3.0], [-37.0, -13.0]], round(-1.0)),
    ] {
        l.shot(c + Vec3::new(x[0], LOW - 12.0, z[0]), c + Vec3::new(x[1], TOP + 20.0, z[1]), view);
    }
    stairs(l, RING, &LINES, SHOT);
    // 갱 건너의 호박빛 문을 보고 등 뒤로 온다.
    let (at, inward) = enter();
    let goal = spot(RING, WALL[0], DOORS[1], LOW + 3.0);
    l.floor_mut().reveals.push((RING, View::Rail { run: [Vec3::ZERO; 2], eye: [at + inward * 9.0 + Vec3::Y * 5.0, at - inward * 2.4 + Vec3::Y * 2.0], look: [goal, goal], lens: 50.0 }));
}

/// 두 길의 끝에 세워 둔 도개교와 그 앞의 발판. 길 쪽의 돌쩌귀에서 서고 문 쪽으로 눕는다.
fn bridges(l: &mut Level) {
    for (n, side) in SIDES.into_iter().enumerate() {
        let (hinge, rot, long) = span(side);
        let mut plank = |from: f32, to: f32, top: f32, half: f32| {
            l.blocks.push(Block { center: hinge + rot * Vec3::new((from + to) / 2.0, top - 0.2, 0.0), half: Vec3::new((to - from) / 2.0, 0.2, half), rot, look: Look::Stage });
            l.blocks.len() - 1
        };
        plank(-TREAD, 0.0, 0.05, HALF[0] - 0.1);
        // 문 쪽 돌바닥의 모서리에 선 사람을 누르지 않게 조금 짧다.
        let block = plank(0.02, long - 0.55, 0.02, HALF[0] - 0.1);
        let set = l.turning(&[block], Motion::Turn { at: hinge, axis: rot * Vec3::Z, angle: RAISED }, at(side, 0.9));
        // 값이 1이면 서 있고 0이면 누웠다.
        let floor = l.floor_mut();
        (floor.sets[set].value, floor.sets[set].was) = (1.0, 1.0);
        floor.fort.ring.leaves[n] = set;
        let (at, turned) = floor.sets[set].at(1.0, (floor.sets[set].blocks[0].1, floor.sets[set].blocks[0].2));
        (l.blocks[block].center, l.blocks[block].rot) = (at, turned);
        l.switch(SwitchKind::Landing, MEET, hinge - rot * Vec3::X * TREAD / 2.0);
    }
    // 바로 눈앞에서 벌어지는 일이라 따로 비추지 않는다.
    l.beat(MEET, 0, View::fixed(at(1.0, 1.0), at(1.0, 1.0) + Vec3::X));
}

/// 도개교의 돌쩌귀와, x가 건너편을 보는 방향과, 길이.
pub fn span(side: f32) -> (Vec3, glam::Quat, f32) {
    let [from, to] = leaf(side);
    (from, glam::Quat::from_rotation_arc(Vec3::X, (to - from).with_y(0.0).normalize()), from.distance(to))
}

/// 이어 한 층에서 이미 내려온 다리를 눕힌다.
pub(crate) fn recall(l: &mut Level) {
    l.switches.iter_mut().filter(|s| s.group == MEET).for_each(|s| s.on_until = u32::MAX);
    let floor = l.floor.as_mut().expect("층 안이다");
    for set in floor.fort.ring.leaves {
        let set = &mut floor.sets[set];
        (set.value, set.was) = (0.0, 0.0);
        let (block, at, rot) = set.blocks[0];
        (l.blocks[block].center, l.blocks[block].rot) = (at, rot);
    }
}

pub(crate) fn step(w: &mut World) {
    lower(w);
    // 갱 건너편에서 그림자가 같은 걸음으로 걷는다.
    if let Some(p) = w.players.iter().flatten().next().filter(|p| p.pos.x < BRIDGE[8].x) {
        let [side, t] = part(p.pos);
        if t > 0.0 && polar(RING, p.pos)[0] < WALL[0] {
            let feet = at(-side, t.min(1.0));
            let ahead = (at(-side, (t + 0.02).min(1.02)) - feet).with_y(0.0).normalize_or(Vec3::X);
            let still = p.speed() < 0.5;
            let facing = if still { (p.pos - feet).with_y(0.0).normalize_or(ahead) } else { ahead };
            super::shade(w, feet, facing, if still { crate::folk::Pose::Look } else { crate::folk::Pose::Walk });
        }
    }
    // 지붕을 두드리는 비. 다리에 선 사람에게만 들린다.
    if w.tick.is_multiple_of(50) && let Some(at) = w.players.iter().flatten().map(|p| p.pos).find(|p| p.x > BRIDGE[EAVES].x) {
        w.notify(Event::Cue(CUE + 2), at + Vec3::Y * ROOF);
    }
    cross(w, RING);
}

/// 누구든 길의 끝에 닿으면 걸쇠가 빠지고 두 도개교가 함께 눕는다. 한 번 누우면 다시 서지 않는다.
fn lower(w: &mut World) {
    let tick = w.tick;
    let works = &w.level.floor_mut().fort.ring;
    let (leaves, loosed) = (works.leaves, works.loosed);
    if !w.level.group_on(MEET, tick) {
        // 발판을 밟지 않고 그 너머까지 날아가 버린 사람도 닿은 것이다.
        let there = |p: &crate::Player| p.active() && { let [_, t] = part(p.pos); t > LANDING + if p.ground.is_some() { 0.0 } else { 0.04 } };
        let Some(side) = w.players.iter().flatten().find(|p| there(p)).map(|p| part(p.pos)[0]) else { return };
        w.level.switches.iter_mut().filter(|s| s.group == MEET).for_each(|s| s.on_until = u32::MAX);
        w.level.floor_mut().fort.ring.loosed = Some(tick);
        w.notify(Event::Cue(CUE), at(side, 0.975));
        return;
    }
    let Some(loosed) = loosed else {
        if w.level.floor_mut().sets[leaves[0]].value > 0.0 {
            recall(&mut w.level);
        }
        return;
    };
    // 걸쇠가 빠지고 한 숨 뒤에 기울기 시작한다.
    if tick < loosed + 10 {
        return;
    }
    for (side, set) in SIDES.into_iter().zip(leaves) {
        let before = w.level.floor_mut().sets[set].value;
        // 누울수록 빨라진다. 끝이 한 틱에 0.3m를 넘지 않는다.
        if before > 0.0 && w.turn_to(set, 0.0, (DROP as f32 * (0.45 + before * 0.75)) as u32) {
            w.notify(Event::Cue(CUE + 1), leaf(side)[1]);
        }
    }
}

/// 다리가 눕는 동안 그 앞에 선다.
pub(crate) fn bot(w: &World, i: usize) -> Option<Input> {
    let floor = w.level.floor.as_ref()?;
    let [side, t] = part(w.players[i].as_ref()?.pos);
    let leaf = floor.fort.ring.leaves[usize::from(side < 0.0)];
    (t > 0.968 && t < 1.05 && floor.sets[leaf].value > 0.0).then(Input::default)
}

/// 눈앞에서 다리가 눕는 동안이다.
#[cfg(test)]
pub(crate) fn waits(w: &World, i: usize) -> bool {
    let floor = w.level.floor.as_ref().expect("층 안이다");
    w.players[i].as_ref().is_some_and(|p| part(p.pos)[1] > LANDING) && floor.sets[floor.fort.ring.leaves[0]].value > 0.0
}

#[cfg(test)]
mod tests {
    use super::super::tests::{ALL, hides, places, run as play, wake};
    use super::*;
    use crate::RADIUS;
    use crate::camera::report::sees;

    /// 고리의 머리에서 깨어 `t`까지 간 것으로 세운다.
    fn stand(players: &[usize], spots: &[(f32, f32)]) -> World {
        let mut w = wake(players, 4, 0.0);
        w.reveal = None;
        for (&i, &(side, t)) in players.iter().zip(spots) {
            let way = (at(side, t + 0.01) - at(side, t)).with_y(0.0).normalize();
            w.players[i].as_mut().unwrap().seat(at(side, t) + Vec3::Y * RADIUS, way);
        }
        w.cut_cameras();
        w
    }

    fn down(w: &World) -> bool {
        let floor = w.level.floor.as_ref().unwrap();
        floor.fort.ring.leaves.iter().all(|&n| floor.sets[n].value == 0.0)
    }

    fn heard(w: &World, n: u8) -> usize {
        w.notices.iter().filter(|x| x.tick == w.tick && x.event == Event::Cue(CUE + n)).count()
    }

    /// 어느 쪽 끝에 닿아도 두 다리가 함께 눕고, 닿기 전에는 서 있다. 걸쇠는 한 번, 다리는 둘이 한 번씩 소리를 낸다.
    #[test]
    fn either_one_lowers_both_bridges() {
        for side in SIDES {
            let mut w = stand(&[0, 1], &[(side, 0.90), (-side, 0.3)]);
            (0..120).for_each(|_| w.step([Input::IDLE; 2]));
            assert!(!w.level.group_on(MEET, w.tick) && !down(&w), "닿기도 전에 누웠다");
            let mut sounds = [0; 2];
            for _ in 0..140 {
                w.step([w.bot(0), Input::IDLE]);
                sounds = [0, 1].map(|n| sounds[n] + heard(&w, n as u8));
            }
            assert!(down(&w) && sounds == [1, 2], "{side} {sounds:?}");
        }
    }

    /// 다리가 서 있는 동안에는 두 번 뛰고 대시해도 문 쪽으로 건너가지 못한다. 그 앞에 닿은 사람은 이미 다리를 내린 것이다.
    #[test]
    fn no_gate_can_be_jumped() {
        for (side, t) in SIDES.into_iter().flat_map(|s| [0.72, 0.78, 0.84, 0.88, 0.92].map(|t| (s, t))) {
            for (kick, turned) in [0, 6, 14].into_iter().flat_map(|k| [-0.5f32, -0.2, 0.0, 0.2, 0.5].map(|a| (k, a))) {
                let mut w = stand(&[0], &[(side, t)]);
                for tick in 0..260u32 {
                    let p = w.players[0].as_ref().unwrap();
                    let goal = glam::Quat::from_rotation_y(turned) * (leaf(side)[1] - p.pos);
                    let mut input = crate::rooms::Bot::new(&w, 0, p).walk(p.pos + goal);
                    input.jump = (kick..kick + 12).contains(&tick) || (kick + 20..kick + 32).contains(&tick);
                    input.dash = tick == kick + 40;
                    w.step([input, Input::IDLE]);
                    let [_, far] = part(w.players[0].as_ref().unwrap().pos);
                    assert!(far < 1.02 || w.level.group_on(MEET, w.tick), "{side} {t} {kick} {turned} {:?}", places(&w));
                }
                assert!(play(&mut w, 900, |w, i| w.bot(i), |w| w.players[0].as_ref().unwrap().pos.x > BRIDGE[14].x), "{side} {t} {kick} {turned} {:?}", places(&w));
            }
        }
    }

    /// 다리가 눕는 동안 발판과 그 밑과 건너편 어디에 있어도 끼이지 않고, 다리는 끝까지 눕는다.
    #[test]
    fn nobody_is_crushed() {
        for side in SIDES {
            let (hinge, rot, long) = span(side);
            for (x, z) in [-2.5, -0.6, 1.0, long / 2.0, long - 0.5, long + 0.5, long + 1.5].into_iter().flat_map(|x| [-2.4, 0.0, 2.4].map(|z| (x, z))) {
                let mut w = stand(&[0, 1], &[(side, 0.97), (side, 0.97)]);
                w.players[1].as_mut().unwrap().seat(hinge + rot * Vec3::new(x, RADIUS + 0.1, z), Vec3::X);
                assert!(play(&mut w, 400, |_, _| Input::IDLE, |w| down(w) && w.players[1].as_ref().unwrap().ground.is_some()), "{side} {x} {z} {:?}", places(&w));
                let p = w.players[1].as_ref().unwrap().pos;
                assert!(w.level.blocks.iter().filter(|b| b.look == Look::Stage).all(|b| b.push_out(p, RADIUS - 0.1).is_none()), "{side} {x} {z}");
            }
        }
    }

    /// 뛰지도 않고 앞만 눌러도 어느 길로든 떨어지지 않고 모형 방까지 가고, 다리가 눕는 동안만 잠깐 멎는다.
    #[test]
    fn waits_are_short() {
        for (i, side) in [(0, 1.0), (1, 1.0), (0, -1.0), (1, -1.0)] {
            let mut w = stand(&[i], &[(side, 0.02)]);
            let (mut still, mut most, mut hidden) = (0, 0, 0);
            while w.room() == Some(RING) {
                let press = Input { stick: glam::Vec2::Y, ..Input::IDLE };
                w.step([press; 2]);
                still = if w.players[i].as_ref().unwrap().speed() < 1.0 && w.fade.is_none() { still + 1 } else { 0 };
                (most, hidden) = (most.max(still), if hides(&w, i).is_some() { hidden + 1 } else { 0 });
                assert!(w.falls == 0 && w.time() < 60 * 25 && hidden < 20, "{i} {side} {hidden} {:?}", places(&w));
            }
            println!("{i} {side}: {}틱, 가장 오래 멎은 것 {most}", w.time());
            assert!(most < 100, "{most}");
        }
    }

    /// 도는 동안 화면에 갱 건너가 든다: 나갈 문의 작업등과 건너편 길의 등이 가리는 덩어리 없이 보인다. 혼자일 때는 그림자가, 둘이면 짝이 도중에 화면에 선다.
    #[test]
    fn the_other_lamp_stays_in_view() {
        let goal = spot(RING, WALL[0] - 1.0, DOORS[1] + 6.4, LOW + 4.0);
        for players in ALL {
            let mut w = stand(players, &[(1.0, 0.02), (-1.0, 0.02)]);
            let (mut all, mut lit, mut met, mut door) = (0, 0, 0, 0);
            while players.iter().all(|&i| part(w.players[i].as_ref().unwrap().pos)[1] < 0.84) {
                w.step([w.bot(0), w.bot(1)]);
                for &i in players {
                    let (pose, side) = (w.cameras[i].pose(), part(w.players[i].as_ref().unwrap().pos)[0]);
                    let wide = if players.len() == 1 { 16.0 / 9.0 } else { 637.0 / 720.0 };
                    let clear = |at: Vec3| sees([pose.eye, pose.target], pose.lens, wide, at) && !w.level.blocks.iter().any(|b| b.look == Look::Stage && b.ray(pose.eye, at - pose.eye).is_some_and(|(far, _)| far < 0.98));
                    let other = w.shade().map_or_else(|| w.players[1 - i].as_ref().unwrap().pos, |s| s.feet + Vec3::Y);
                    all += 1;
                    lit += u32::from(lamps().iter().filter(|l| part(**l)[0] == -side && l.x < BRIDGE[0].x).any(|l| clear(*l + Vec3::Y * 2.0)));
                    met += u32::from(clear(other));
                    door += u32::from(clear(goal));
                }
            }
            // 나뉜 화면은 좁아 덜 담는다. 그때는 머리 위의 표가 짝이 있는 쪽을 가리킨다.
            let [least, pair, goal] = if players.len() == 1 { [70, 30, 70] } else { [40, 15, 60] };
            assert!(lit * 100 >= all * least && met * 100 >= all * pair && door * 100 >= all * goal, "{players:?} {all} {lit} {met} {door}");
        }
    }

    /// 다리가 누운 기록을 이어 하면 소리 없이 처음부터 누워 있다.
    #[test]
    fn lowered_bridges_stay_down() {
        let mut w = stand(&[0], &[(1.0, 0.97)]);
        assert!(play(&mut w, 200, |_, _| Input::IDLE, down));
        w.party.cleared.extend([crate::castle::Place::Roof, crate::castle::Place::Belfry, crate::castle::Place::Glass]);
        let mut again = World::new(Level::of(crate::castle::Place::Hub));
        assert!(again.restore(&w.save()));
        again.story = false;
        again.join(0);
        for _ in 0..3 {
            again.step([Input::IDLE; 2]);
            assert!(heard(&again, 0) + heard(&again, 1) == 0);
        }
        assert!(down(&again) && again.room() == Some(RING));
    }
}
