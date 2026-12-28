//! 층을 고르는 "성의 안뜰". 성의 앞면을 마당, 두 탑의 테라스, 3층, 꼭대기의 차례로 휜 계단을 걸어 오른다.
//! 자리와 이름은 `docs/LEVEL_DESIGN.md` 4장의 것이다.

pub mod stairs;
pub mod works;

use glam::{Quat, Vec2, Vec3};
use std::f32::consts::PI;

use crate::camera::{FOLLOW, Pose, Shot, View, Way};
use crate::castle::{Door, Floor, HEDGE, Place, Swap, Wind};
use crate::level::{Hook, Level, Look};
use crate::rooms::Bot;
use crate::rpg::{Element, Ware};
use crate::{Input, World, chat};

/// 마당의 서쪽과 동쪽 끝.
const YARD: [f32; 2] = [0.0, 140.0];
/// 마당의 남쪽 끝.
pub const SOUTH: f32 = 26.0;
/// 두 탑의 테라스, 2층, 3층, 꼭대기의 높이.
const TOWER: f32 = 16.5;
const SECOND: f32 = 12.0;
const THIRD: f32 = 24.0;
const PEAK: f32 = 36.0;
/// 층마다 앞면의 z. 위로 갈수록 6m씩 물러나 아래 테라스를 가리지 않는다.
const FRONT: [f32; 4] = [-8.0, -14.0, -20.0, -26.0];

/// 차례로 깨는 층. 샘가의 의자도 이 차례로 돌아온다.
pub const FLOORS: [Place; 5] = [Place::Garden, Place::Clock, Place::Crystal, Place::Heart, Place::Throne];
/// 분수의 가운데와, 거기서 의자까지의 거리, 의자가 차지하는 상자의 반.
pub const POOL: Vec3 = Vec3::new(70.0, 0.0, 5.0);
const ROUND: f32 = 4.8;
const SEAT: Vec3 = Vec3::new(0.62, 1.4, 0.62);
/// 빈 공중으로 물러나 보는 계단들: 두 날개, 가운데로 모이는 둘, 꼭대기로 가는 하나.
const CLIMBS: [(Vec3, Vec3); 4] = [
    (Vec3::new(39.4, 1.6, -7.6), Vec3::new(64.0, 14.6, 2.0)),
    (Vec3::new(76.0, 1.6, -7.6), Vec3::new(100.6, 14.6, 2.0)),
    (Vec3::new(38.5, 13.2, -13.6), Vec3::new(101.5, 26.4, -5.0)),
    (Vec3::new(66.0, 25.2, -20.0), Vec3::new(95.6, 38.0, -11.0)),
];

/// `n`번째 의자의 자리와 앞. 서쪽부터 샘의 남쪽을 둘러 앉아 샘 너머의 성을 본다.
pub fn chair(n: usize) -> (Vec3, Quat) {
    let turn = (n as f32 - 2.0) * 0.6;
    (POOL + Quat::from_rotation_y(turn) * Vec3::Z * ROUND, Quat::from_rotation_y(turn + PI))
}

pub(crate) fn level() -> Level {
    let mut l = Level::rooms(Place::Hub, &[YARD], YARD[1]);
    let v = Vec3::new;
    let [first, second, third, back] = FRONT;
    l.ground(YARD, [back, SOUTH]);
    l.fence(YARD, [back, SOUTH], [HEDGE; 4]);
    stairs::build(&mut l);
    let mass = |l: &mut Level, [west, east]: [f32; 2], [high, low]: [f32; 2], [north, south]: [f32; 2]| l.wall(v(west, low, north), v(east, high, south), Look::Prop);

    // 2층 테라스와 양 끝에 솟은 탑의 테라스. x 96~100은 쇠문 뒤의 벽장이다.
    for (span, high) in [([0.0, 20.0], TOWER), ([20.0, 96.0], SECOND), ([100.0, 120.0], SECOND), ([120.0, 140.0], TOWER)] {
        mass(&mut l, span, [high, 0.0], [second, first]);
    }
    mass(&mut l, [96.0, 100.0], [SECOND, 0.0], [second, first - 3.0]);
    mass(&mut l, [96.0, 100.0], [SECOND, 4.0], [first - 3.0, first]);
    // 서쪽 시계탑, 3층 테라스, 동쪽 유리 돔의 탑
    for (span, high) in [([0.0, 20.0], 44.0), ([20.0, 38.0], 28.0), ([38.0, 102.0], THIRD), ([102.0, 120.0], 28.0), ([120.0, 140.0], 38.0)] {
        mass(&mut l, span, [high, 0.0], [third, second]);
    }
    // 꼭대기와 그 양옆. x 44~48은 수정으로 막힌 벽감이다.
    for (span, high) in [([0.0, 38.0], 28.0), ([38.0, 44.0], 30.0), ([48.0, 56.0], 30.0), ([56.0, 84.0], PEAK), ([84.0, 102.0], 30.0), ([102.0, 140.0], 28.0)] {
        mass(&mut l, span, [high, 0.0], [back, third]);
    }
    mass(&mut l, [44.0, 48.0], [30.0, 0.0], [back, third - 3.0]);
    mass(&mut l, [44.0, 48.0], [THIRD, 0.0], [third - 3.0, third]);
    mass(&mut l, [44.0, 48.0], [30.0, 28.0], [third - 3.0, third]);
    // 심장의 문이 난 본성. 서쪽은 전망대로 트여 있다.
    mass(&mut l, [66.0, 84.0], [46.0, PEAK], [back, back + 0.6]);

    // 분수대의 턱
    l.wall(v(68.2, 0.0, 3.2), v(71.8, 0.5, 6.8), Look::Unseen);
    // 돌아온 의자들. 제 층을 이기기 전에는 땅속에 묻혀 있다.
    for n in 0..FLOORS.len() {
        let (at, rot) = chair(n);
        let block = l.wall(-SEAT, SEAT, Look::Unseen);
        (l.blocks[block].center, l.blocks[block].rot) = (at - Vec3::Y * works::BURIED, rot);
        l.floor_mut().hub.chairs.push(block);
    }

    let mut coins = vec![];
    // 벽차기: 가게 옆의 거친 굴뚝
    l.wall(v(10.0, 0.0, first), v(10.6, 10.0, -5.0), Look::Prop);
    l.wall(v(15.6, 3.0, first), v(16.0, 8.3, -5.0), Look::Prop);
    l.rough(10.8, 1.0, [0.0, 9.0], [first, -5.0]);
    l.rough(15.4, -1.0, [3.0, 8.3], [first, -5.0]);
    l.slab(v(17.7, 9.0, -6.5), Vec2::new(4.6, 3.0), Look::Prop);
    coins.extend([v(16.6, 9.9, -6.5), v(17.8, 9.9, -6.5), v(19.0, 9.9, -6.5)]);
    // 2단 점프: 처마
    l.slab(v(84.0, 5.6, -6.5), Vec2::new(5.0, 3.0), Look::Prop);
    coins.extend([v(83.2, 6.5, -6.5), v(84.8, 6.5, -6.5)]);
    // 변신: 우물의 바람 꼭대기. 새는 이 바람으로 2층에도 오른다.
    let well = v(110.0, 0.0, 6.0);
    coins.extend([13.5, 15.0, 16.5].map(|y| well + Vec3::Y * y));
    // 갈고리: 시계탑의 발코니. 테라스에서 9.5m 위라 뛰어서는 못 간다.
    l.hooks.push(Hook { pos: v(12.5, 24.0, -11.0), group: None });
    l.slab(v(3.75, 26.0, -12.5), Vec2::new(7.5, 3.0), Look::Prop);
    coins.extend([v(2.0, 26.9, -12.5), v(3.5, 26.9, -12.5), v(5.0, 26.9, -12.5)]);
    // 대시: 수정 벽감
    l.wall(v(44.0, THIRD, third - 0.7), v(48.0, 28.0, third - 0.1), Look::Crystal);
    coins.extend([v(45.2, THIRD + 0.9, third - 2.0), v(46.8, THIRD + 0.9, third - 2.0)]);
    // 불: 태엽 탑을 이기고 얻은 불로 녹이는 쇠문
    l.seal(v(96.0, 0.0, first - 0.9), v(100.0, 4.0, first - 0.2), Element::Fire);
    coins.extend([v(97.2, 0.9, first - 2.0), v(98.8, 0.9, first - 2.0)]);

    l.add_fruit(v(6.0, 0.8, 8.0), true);
    // 전망대에서는 성을 등지고 지나온 마당과 계단을 내려다본다.
    l.both(v(56.0, PEAK - 0.5, back), v(60.6, 48.0, third + 0.5), View::fixed(v(60.0, 52.0, -29.0), v(57.0, 23.0, -5.0)));
    // 분수 남쪽의 의자들 뒤에서는 남쪽 벽에 등을 대고 의자 너머의 성 전체를 올려다본다.
    l.both(v(63.0, -1.0, 10.6), v(77.0, 5.0, 16.0), View::Fixed(Pose { lens: 64.0, ..Pose::new(v(70.0, 3.6, 25.4), v(70.0, 10.5, -14.0)) }));
    // 가게 옆의 굴뚝은 두 벽 사이를 차고 오르므로 마주 본다.
    l.zone(v(9.0, -1.0, first), v(20.5, 16.5, -4.6), View::follow(Vec3::NEG_Z));
    // 성을 가운데 두고 돈다. 마당 끝에서는 성과 갈 길이 앞에 놓이고, 가운데에서는 문이 마주 보인다.
    let axis = Way::Round { axis: v(70.0, 0.0, -45.0), turn: 0.0 };
    // 계단에서는 빈 공중으로 물러서서, 오르는 사람과 계단이 굽어 닿는 데가 함께 보인다.
    let climb = Shot { back: 17.0, up: 5.0, ahead: 2.0, aim: 2.5, lens: 58.0, solid: false };
    for (low, high) in CLIMBS {
        l.shot(low, high, View::Chase { way: axis, shot: climb });
    }
    // 꼭대기로 가는 계단의 뒤를 지날 때는 계단 너머 위에서 내려다본다. 등 뒤에서 보면 계단이 앞을 막고 돌아 들 발치도 안 보인다.
    let over = Shot { back: 6.0, up: 14.0, ahead: 0.0, aim: 0.0, lens: 58.0, solid: false };
    l.shot(v(75.5, 23.5, -20.0), v(92.0, 25.2, -16.2), View::Chase { way: Way::Line(Vec3::NEG_Z), shot: over });
    let around = Shot { back: 14.0, up: 5.5, ahead: 2.0, aim: 3.0, lens: 60.0, ..FOLLOW };
    l.zone(v(-1.0, -5.0, back - 1.0), v(141.0, 62.0, SOUTH + 1.0), View::Chase { way: axis, shot: around });
    // 빈 의자의 등 너머에서 시작해, 두 날개가 갈라져 오르는 성 전체로 물러난다. 끝은 처음 서는 사람의 눈길에 가깝다.
    l.floor_mut().reveals.push((0, View::glide([v(64.5, 2.4, 12.4), v(36.0, 10.0, 9.5)], [v(70.0, 3.0, -4.0), v(74.0, 11.0, -12.0)])));

    let door = |to, x, y, wall: f32| Door { to, pos: v(x, y, wall + 1.4), hidden: None };
    let floor = l.floor_mut();
    *floor = Floor {
        doors: vec![
            door(Place::Garden, 52.0, 0.0, first),
            door(Place::Clock, 8.0, TOWER, second),
            door(Place::Crystal, 132.0, TOWER, second),
            door(Place::Heart, 74.0, PEAK, back + 0.6),
            door(Place::Shop, 24.0, 0.0, first),
            // 심장 문의 서쪽, 전망대와의 사이다.
            door(Place::Throne, 62.4, PEAK, back + 0.6),
        ],
        wares: vec![(Ware::Lens, 5), (Ware::Boots, 10), (Ware::Basket, 15), (Ware::Cake, 30)],
        winds: vec![Wind { pos: well, radius: 2.4, height: 16.0, group: None, on: true, anyone: false }],
        // 혼자면 날개가 없는 1P도 띄운다.
        swaps: vec![Swap::Wind(0, true)],
        camps: vec![v(5.0, 0.0, 3.0), v(47.5, 0.0, 3.6), v(14.0, TOWER, -10.5), v(126.0, TOWER, -10.5), v(76.0, THIRD, -16.5), v(79.5, PEAK, -22.0), v(65.2, PEAK, -21.0)],
        folks: chat::keeper(v(29.0, 0.0, -5.0)),
        coins,
        ..floor.clone()
    };
    l
}

/// `from`에서 돌아왔으면 그 문에서 가장 가까운 이정표에서 시작한다.
pub(crate) fn arrive(level: &mut Level, from: Place) {
    let floor = level.floor_mut();
    floor.hub.from = Some(from);
    // 성을 한눈에 보여 주는 첫 화면은 처음 올 때뿐이다. 돌아온 사람에게는 되풀이하지 않는다.
    floor.visited[0] = true;
    let Some(door) = floor.doors.iter().find(|d| d.to == from).map(|d| d.pos) else { return };
    floor.camp = (0..floor.camps.len()).min_by(|&a, &b| floor.camps[a].distance(door).total_cmp(&floor.camps[b].distance(door)));
}

/// 아직 깨지 않은 층의 문으로 간다.
pub(crate) fn bot(w: &World, i: usize) -> Input {
    let Some(floor) = &w.level.floor else { return Input::default() };
    let next = floor.doors.iter().find(|d| d.to != Place::Shop && !w.party.cleared.contains(&d.to)).unwrap_or(&floor.doors[3]);
    toward(w, i, next.pos)
}

/// 걸어서 닿는 자리들의 그물과, 자리마다 `door`까지 남은 거리.
fn ways(door: Vec3) -> (Vec<(Vec3, Vec<usize>)>, Vec<f32>) {
    let mut nodes: Vec<(Vec3, Vec<usize>)> = vec![];
    for line in stairs::paths() {
        let mut last = None;
        // 두 걸음마다 자리를 둔다. 뜸하면 앞자리가 멀어 뒤로 돌아본다.
        let between = line.windows(2).flat_map(|w| {
            let count = (w[0].distance(w[1]) / 2.0).ceil();
            (0..count as u32).map(move |n| w[0].lerp(w[1], n as f32 / count))
        });
        for at in between.chain(line.last().copied()) {
            let n = nodes.iter().position(|n| n.0.distance(at) < 0.1).unwrap_or_else(|| {
                nodes.push((at, vec![]));
                nodes.len() - 1
            });
            if let Some(last) = last.replace(n) {
                nodes[last].1.push(n);
                nodes[n].1.push(last);
            }
        }
    }
    let goal = (0..nodes.len()).min_by(|&a, &b| nodes[a].0.distance(door).total_cmp(&nodes[b].0.distance(door))).expect("길이 있다");
    let mut far = vec![f32::MAX; nodes.len()];
    far[goal] = 0.0;
    let mut open = vec![goal];
    while let Some(n) = open.pop() {
        for &next in &nodes[n].1 {
            let at = far[n] + nodes[n].0.distance(nodes[next].0);
            if at < far[next] - 0.01 {
                far[next] = at;
                open.push(next);
            }
        }
    }
    (nodes, far)
}

/// 어디에 서 있든 `door`로 걸어간다. 마지막으로 디딘 높이로 길의 어디쯤인지 안다.
fn toward(w: &World, i: usize, door: Vec3) -> Input {
    let Some(p) = &w.players[i] else { return Input::default() };
    let (bot, solo) = (Bot::new(w, i, p), w.solo());
    let goal = door + Vec3::new(if solo { 0.0 } else { bot.lane * 0.8 }, 0.0, 1.0);
    if (door.y - p.stood).abs() < 0.6 && stairs::flat(door, p.pos) < 4.0 {
        let ready = goal.distance(p.pos) < 1.4 && (i == 0 || solo);
        return Input { special: ready && w.tick % 30 < 2, ..bot.walk(goal) };
    }
    let (nodes, far) = ways(door);
    let (nodes, far) = (&nodes, &far);
    let near = &|n: usize| stairs::flat(nodes[n].0, p.pos);
    // 뛴 동안에는 발이 있는 높이도 본다.
    let heights = &[p.stood, bot.feet().y];
    // 닿을 만한 자리들. 계단은 다섯 걸음에 두 걸음쯤 오르내린다.
    let clear = &|n: usize| {
        // 난간 너머로 보이는 자리로 곧장 가려 들지 않게 난간의 높이에서 본다.
        let (from, to) = (p.pos + Vec3::Y * 0.1, nodes[n].0 + Vec3::Y * 0.7);
        !w.level.blocks.iter().any(|b| b.solid() && b.ray(from, to - from).is_some_and(|hit| hit.0 < 1.0))
    };
    let at_hand = |reach: f32| (0..nodes.len()).filter(move |&n| near(n) < reach && heights.iter().any(|y| (nodes[n].0.y - y).abs() < 0.3 + 0.45 * near(n)) && clear(n));
    let next = at_hand(3.6).min_by(|&a, &b| (near(a) * 0.7 + far[a]).total_cmp(&(near(b) * 0.7 + far[b])));
    let Some(next) = next.or_else(|| at_hand(9.0).min_by(|&a, &b| near(a).total_cmp(&near(b)))) else {
        // 지붕이나 객석에서는 길이 있는 쪽으로 내려온다. 난간과 턱은 뛰어넘는다.
        let z = if p.pos.z > 10.0 { 0.0 } else { p.pos.z + 6.0 };
        let (x, y) = (p.pos.x, p.pos.y);
        // 두 탑의 뒤에서는 가운데로 돌아 나오고, 매달린 탑이 앞을 막아도 가운데 쪽으로 비켜 간다.
        let behind = p.pos.z < -19.0 && (x - 70.0).abs() > 48.0;
        let x = if y < 20.0 { x.clamp(24.0, 116.0) } else if behind { 70.0 } else if p.speed() < 2.0 { x + 6.0_f32.copysign(70.0 - x) } else { x };
        let z = if behind { p.pos.z } else { z };
        return bot.go(x, 0.0, z);
    };
    let at = nodes[next].0;
    let out = (at - p.pos).with_y(0.0).normalize_or_zero();
    // 난간에 막히면 뛰어넘는다.
    let stuck = p.speed() < 2.0 && w.tick % 40 < 12;
    Input { jump: stuck && bot.hop(true) || !stuck && bot.hop(false), ..bot.walk(p.pos + (at + out.cross(Vec3::Y) * bot.lane * 0.5 - p.pos).with_y(0.0).normalize_or_zero() * 6.0) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RADIUS;
    use crate::rpg::FLAME;
    use crate::rpg::Skill::*;
    use crate::solo::{Route, everything};
    use crate::story::Scene;

    const IDLE: Input = Input::IDLE;

    /// 마당의 반달 객석은 낮은 단부터 걸어서 오른다.
    #[test]
    fn tribunes_of_the_court_are_climbed_on_foot() {
        for i in 0..2 {
            for x in stairs::TRIBUNES {
                let mut w = World::new(level());
                w.join(i);
                for [radius, top] in stairs::TIERS {
                    let goal = Vec3::new(x, top, SOUTH - radius + 1.6);
                    let start = w.tick;
                    while w.players[i].as_ref().unwrap().pos.distance(goal + Vec3::Y * crate::RADIUS) > 1.2 {
                        assert!(w.tick - start < 1800, "{i} {goal} {}", w.players[i].as_ref().unwrap().pos);
                        let mut inputs = [Input::default(); 2];
                        inputs[i] = Bot::new(&w, i, w.players[i].as_ref().unwrap()).go(goal.x, goal.y, goal.z);
                        w.step(inputs);
                    }
                }
            }
        }
    }

    /// 안뜰에 처음 오는 사람. `cleared`는 깬 층이다.
    fn world(players: &[usize], cleared: &[Place]) -> World {
        let mut w = World::new(Level::of(Place::Hub));
        cleared.iter().for_each(|&p| w.party.clear(p));
        players.iter().for_each(|&i| w.join(i));
        w
    }

    fn put(w: &mut World, i: usize, feet: Vec3, facing: Vec3) {
        w.players[i].as_mut().unwrap().seat(feet + Vec3::Y * RADIUS, facing);
        (0..5).for_each(|_| w.step([IDLE; 2]));
    }

    fn door(w: &World, to: Place) -> Vec3 {
        w.level.floor.as_ref().unwrap().doors.iter().find(|d| d.to == to).unwrap().pos
    }

    fn coins(w: &World) -> usize {
        w.level.floor.as_ref().unwrap().coins.len()
    }

    /// `to`의 문으로 들어갈 때까지 걸은 초와 거리. `change`는 그 틱마다 들어오거나 나가는 사람이다.
    fn visit(w: &mut World, to: Place, change: &[(u32, usize)]) -> (f32, f32) {
        let (goal, mut far) = (door(w, to), 0.0);
        for t in 0..60 * 60 {
            for &(_, i) in change.iter().filter(|c| c.0 == t) {
                if w.players[i].is_some() { w.leave(i) } else { w.join(i) }
            }
            let before = w.players.iter().flatten().next().unwrap().pos;
            w.step([toward(w, 0, goal), toward(w, 1, goal)]);
            if w.place() == to {
                assert!(w.heroes.iter().all(|h| h.hp == h.max_hp()) && w.falls + w.faints == 0);
                return (t as f32 / 60.0, far);
            }
            far += w.players.iter().flatten().next().unwrap().pos.distance(before);
        }
        panic!("{to:?} {:?}", w.players.iter().flatten().map(|p| (p.pos, p.stood)).collect::<Vec<_>>());
    }

    /// 어느 이정표에서든, 어느 문에서 나왔든 모든 문에 닿는다. 안뜰에 처음 올 때의 능력만 쓴다.
    fn visit_all(players: &[usize]) {
        let camps = Level::of(Place::Hub).floor.unwrap().camps.len();
        for camp in [None].into_iter().chain((0..camps).map(Some)) {
            print!("{players:?} {camp:?}:");
            for to in FLOORS.into_iter().chain([Place::Shop]) {
                let mut w = World::new(Level::of(Place::Hub));
                assert_eq!(w.party.skills, Place::Garden.skills());
                w.level.floor_mut().camp = camp;
                w.party.cleared = FLOORS[..4].to_vec();
                players.iter().for_each(|&i| w.join(i));
                let (time, far) = visit(&mut w, to, &[]);
                print!(" {to:?} {time:.0}초 {far:.0}m");
            }
            println!();
        }
    }

    #[test]
    fn first_player_reaches_every_door_from_every_camp() {
        visit_all(&[0]);
    }

    #[test]
    fn second_player_reaches_every_door_from_every_camp() {
        visit_all(&[1]);
    }

    #[test]
    fn both_reach_every_door_from_every_camp() {
        visit_all(&[0, 1]);
    }

    #[test]
    fn joining_or_leaving_never_blocks_the_way() {
        for tick in (0..1500).step_by(150) {
            for (players, i) in [(&[0, 1][..], 0), (&[0, 1], 1), (&[0], 1), (&[1], 0)] {
                visit(&mut world(players, &FLOORS[..3]), Place::Heart, &[(tick, i)]);
            }
            // 나갔다가 4초 뒤에 다시 들어온다.
            for i in 0..2 {
                visit(&mut world(&[0, 1], &FLOORS[..3]), Place::Heart, &[(tick, i), (tick + 240, i)]);
            }
        }
    }

    /// 어디에 떨어지든 갇히지 않고 꼭대기까지 간다.
    #[test]
    fn nowhere_is_a_trap() {
        for x in (1..140).step_by(6) {
            for z in [-24.0, -21.5, -17.0, -13.0, -9.0, -6.0, 0.0, 11.0] {
                let mut w = world(&[0], &FLOORS[..3]);
                w.players[0].as_mut().unwrap().seat(Vec3::new(x as f32, 50.0, z), Vec3::X);
                (0..150).for_each(|_| w.step([IDLE; 2]));
                visit(&mut w, Place::Heart, &[]);
            }
        }
    }

    /// 층에서 돌아오면 그 층의 문이 보이는 곳에 서고, 거기서 저장된다.
    #[test]
    fn you_come_back_beside_the_door_you_took() {
        for from in FLOORS {
            let mut w = World::new(Level::of(from));
            w.party.cleared = FLOORS[..4].to_vec();
            (0..2).for_each(|i| w.join(i));
            w.enter(Place::Hub);
            (0..30).for_each(|_| w.step([IDLE; 2]));
            let at = door(&w, from);
            for p in w.players.iter().flatten() {
                assert!((p.pos.y - RADIUS - at.y).abs() < 0.1 && p.pos.distance(at) < 13.0, "{from:?} {}", p.pos);
            }
            let mut again = World::new(Level::of(Place::Garden));
            assert!(again.restore(&w.save()));
            again.join(0);
            assert!(again.players[0].as_ref().unwrap().pos.distance(at) < 13.0);
        }
    }

    /// 깬 층마다 의자가 하나씩 돌아와 단단해진다. 그 자리에 선 사람은 끼지 않고, 화면은 방금 깬 층에서 나왔을 때 한 번만 그리로 간다.
    #[test]
    fn a_chair_returns_for_every_floor() {
        let standing = |w: &World| w.level.floor.as_ref().unwrap().hub.chairs.iter().filter(|&&b| w.level.blocks[b].center.y > 0.0).count();
        for (n, from) in FLOORS.into_iter().enumerate() {
            for calm in [false, true] {
                let mut w = World::new(Level::of(from));
                w.calm = calm;
                w.party.cleared = FLOORS[..=n].to_vec();
                w.join(0);
                w.enter(Place::Hub);
                w.step([IDLE; 2]);
                assert_eq!(w.level.floor.as_ref().unwrap().hub.landing.map(|l| l.0), Some(n));
                assert_eq!(w.reveal.is_some(), !calm, "{from:?}");
                assert_eq!(standing(&w), n + 1);
                // 꼭대기의 두 문에서는 마당에서 날아오지 않고 바로 사람에게 돌아온다.
                let mut seated = 0;
                while w.reveal.is_some() {
                    w.step([IDLE; 2]);
                    seated += w.notices.iter().filter(|l| l.tick == w.tick && l.event == crate::Event::Cue(1)).count();
                }
                assert_eq!(seated, usize::from(!calm), "비추는 동안에 한 번 쿵 앉는다");
                (0..3).for_each(|_| w.step([IDLE; 2]));
                let far = w.cameras[0].eye().distance(w.players[0].as_ref().unwrap().pos);
                assert!(n < 3 || far < 20.0, "{from:?} {far}");
                // 어느 층을 다녀와도, 방금 깬 층을 다시 다녀와도 또 내려앉지 않는다.
                for again in [Place::Garden, from] {
                    w.open(again, None, false);
                    w.enter(Place::Hub);
                    w.step([IDLE; 2]);
                    assert!(w.level.floor.as_ref().unwrap().hub.landing.is_none() && w.reveal.is_none(), "{again:?}");
                    assert_eq!(standing(&w), n + 1);
                }
            }
        }
        let mut w = world(&[0], &[]);
        put(&mut w, 0, chair(0).0, Vec3::X);
        w.party.clear(Place::Garden);
        (0..60).for_each(|_| w.step([IDLE; 2]));
        assert_eq!(standing(&w), 0);
        put(&mut w, 0, Vec3::new(60.0, 0.0, 2.0), Vec3::X);
        assert_eq!(standing(&w), 1);
    }

    /// 이웃과 이정표가 문이나 서로를 가리지 않는다.
    #[test]
    fn everyone_stands_clear_of_the_doors() {
        let mut l = Level::of(Place::Hub);
        chat::gather(&mut l, &[Scene::Won(Place::Garden), Scene::Won(Place::Clock), Scene::Won(Place::Crystal), Scene::Ending]);
        let f = l.floor.as_ref().unwrap();
        assert_eq!(f.folks.len(), 6);
        for (n, at) in f.folks.iter().map(|k| k.pos).chain(f.camps.iter().copied()).enumerate() {
            assert!(f.doors.iter().all(|d| d.pos.distance(at) > 4.0), "{n} {at}");
            assert!(l.ground_below(at + Vec3::Y * 0.5).is_some_and(|g| (g.dist - 0.5).abs() < 0.01), "{n} {at}");
        }
    }

    /// 능력마다 하나씩의 비밀. 모두 합쳐 동전 15개다.
    /// 주운 동전은 층을 다녀와도, 저장했다 이어도 다시 생기지 않는다.
    #[test]
    fn coins_are_found_only_once() {
        let mut w = world(&[0], &[]);
        put(&mut w, 0, Vec3::new(17.8, 9.0, -6.5), Vec3::X);
        let left = coins(&w);
        assert!(left < 15 && w.party.purse == 15 - left as u32);
        w.open(Place::Garden, None, false);
        w.open(Place::Hub, None, false);
        assert_eq!(coins(&w), left);
        let mut again = World::new(Level::of(Place::Hub));
        assert!(again.restore(&w.save()));
        assert_eq!((coins(&again), again.party.trove.len()), (left, 15 - left));
    }

    #[test]
    fn every_ability_has_its_own_coins() {
        let mut w = world(&[0, 1], &[]);
        assert_eq!(coins(&w), 15);
        let v = Vec3::new;
        // 벽차기: 고양이가 굴뚝을 오른다.
        put(&mut w, 0, v(13.0, 0.0, -6.5), Vec3::X);
        for t in 0..600 {
            let p = w.players[0].as_ref().unwrap();
            let bot = Bot::new(&w, 0, p);
            // 턱의 양 끝을 모두 걷는다.
            let input = if p.pos.y > 9.4 { bot.walk(v(if t < 400 { 19.0 } else { 16.4 }, 9.0, -6.5)) } else { bot.climb(-1.0) };
            w.step([input, IDLE]);
        }
        assert_eq!(coins(&w), 12);
        // 2단 점프: 처마 끝에서 뛰어오른다.
        put(&mut w, 0, v(80.0, 0.0, -6.5), Vec3::X);
        for t in 0..120 {
            let p = w.players[0].as_ref().unwrap();
            let bot = Bot::new(&w, 0, p);
            let jump = t < 20 || t > 24 && p.vel.y > -1.0;
            w.step([Input { jump, ..bot.walk(v(if t < 20 { 80.0 } else { 85.0 }, 5.6, -6.5)) }, IDLE]);
        }
        assert_eq!(coins(&w), 10);
        // 변신: 새가 우물의 바람을 타고 오른다.
        put(&mut w, 1, v(110.0, 0.0, 6.0), Vec3::X);
        (0..240).for_each(|t| w.step([IDLE, Input { jump: t < 20, special: t > 10, ..IDLE }]));
        assert_eq!(coins(&w), 7);
        assert!(w.players[1].as_ref().unwrap().pos.y > SECOND + 1.0);
        // 나머지 셋은 다른 층에서 얻는 것이 있어야 열린다.
        assert_eq!((hook(&mut w), dash(&mut w), melt(&mut w)), (7, 7, 7));
        [Hook, Dash].into_iter().for_each(|s| w.party.learn(s));
        w.party.own(FLAME);
        assert_eq!((hook(&mut w), dash(&mut w), melt(&mut w)), (4, 2, 0));
    }

    /// 우물의 바람은 혼자일 때만 1P를 띄운다. 걸어 지나가다 떠올라도 마당에 도로 선다.
    #[test]
    fn the_well_lifts_the_cat_only_when_alone() {
        let well = Vec3::new(110.0, 0.0, 6.0);
        for (players, lifted) in [(&[0][..], true), (&[0, 1], false)] {
            let mut w = world(players, &[]);
            put(&mut w, 0, well - Vec3::X * 6.0, Vec3::X);
            let mut top = 0.0f32;
            for _ in 0..300 {
                w.step([Bot::new(&w, 0, w.players[0].as_ref().unwrap()).walk(well + Vec3::X * 6.0), IDLE]);
                top = top.max(w.players[0].as_ref().unwrap().pos.y);
            }
            let end = w.players[0].as_ref().unwrap().pos;
            assert!((top > 3.0) == lifted && end.distance(well + Vec3::new(6.0, RADIUS, 0.0)) < 1.0 && w.falls == 0, "{players:?} {top} {end}");
        }
        // 바람을 타다 짝이 들어오면 내려앉고, 떠나면 다시 뜬다.
        let mut w = world(&[0], &[]);
        put(&mut w, 0, well, Vec3::X);
        let high = |w: &World| w.players[0].as_ref().unwrap().pos.y > 3.0;
        (0..120).for_each(|_| w.step([IDLE; 2]));
        assert!(high(&w));
        w.join(1);
        (0..180).for_each(|_| w.step([IDLE; 2]));
        assert!(!high(&w) && w.falls == 0);
        w.leave(1);
        (0..120).for_each(|_| w.step([IDLE; 2]));
        assert!(high(&w));
    }

    /// `stops`를 차례로 걷는다. 저마다 5초씩이다.
    fn stroll(w: &World, i: usize, t: u32, stops: &[Vec3]) -> Input {
        Bot::new(w, i, w.players[i].as_ref().unwrap()).walk(stops[(t as usize / 300).min(stops.len() - 1)])
    }

    /// 이정표까지 계단으로 걷는다. 문은 열지 않는다.
    fn visit_camp(w: &World, i: usize, n: usize) -> Input {
        Input { special: false, ..toward(w, i, w.level.floor.as_ref().unwrap().camps[n] - Vec3::Z) }
    }

    const fn route(name: &'static str, from: Vec3, play: fn(&World, usize, u32) -> Input, ticks: u32) -> Route {
        Route { name, from, needs: &[], wand: None, lit: &[], play, ticks }
    }

    /// 한 사람이 안뜰의 동전 15개와 이정표 일곱을 모두 얻는다.
    #[test]
    fn one_player_unlocks_everything() {
        const YARD: Vec3 = Vec3::new(47.3, 0.0, 2.0);
        const DECK: Vec3 = Vec3::new(14.0, TOWER, -10.5);
        const HALL: Vec3 = Vec3::new(76.0, THIRD, -17.5);
        let routes = [
            route("동쪽 탑", YARD, |w, i, _| visit_camp(w, i, 3), 60 * 40),
            route("3층", YARD, |w, i, _| visit_camp(w, i, 4), 60 * 40),
            route("심장 앞", YARD, |w, i, _| visit_camp(w, i, 5), 60 * 60),
            route("굴뚝", YARD, |w, i, t| {
                let (p, foot) = (w.players[i].as_ref().unwrap(), Vec3::new(13.0, 0.0, -6.5));
                if p.pos.y > 9.4 { return stroll(w, i, t % 300, &[Vec3::new(if t / 120 % 2 == 0 { 19.0 } else { 16.4 }, 9.0, -6.5)]) }
                if t < 420 { stroll(w, i, t, &[Vec3::new(13.0, 0.0, 3.6), foot]) } else { Bot::new(w, i, p).climb(-1.0) }
            }, 60 * 22),
            route("처마", YARD, |w, i, t| {
                let p = w.players[i].as_ref().unwrap();
                let stops = [Vec3::new(58.0, 0.0, 13.0), Vec3::new(88.0, 0.0, 13.0), Vec3::new(100.0, 0.0, 10.0), Vec3::new(100.0, 0.0, -5.0), Vec3::new(80.0, 0.0, -6.5)];
                if t < 1500 { return stroll(w, i, t, &stops) }
                let t = t - 1500;
                Input { jump: t < 20 || t > 24 && p.vel.y > -1.0, ..stroll(w, i, 0, &[Vec3::new(if t < 20 { 80.0 } else { 85.0 }, 5.6, -6.5)]) }
            }, 1500 + 200),
            route("우물", YARD, |w, i, t| {
                let stops = [Vec3::new(58.0, 0.0, 13.0), Vec3::new(88.0, 0.0, 13.0), Vec3::new(110.0, 0.0, 12.0), Vec3::new(110.0, 0.0, 6.0)];
                if t < 1200 { stroll(w, i, t, &stops) } else { Input { jump: t % 40 < 20, ..stroll(w, i, t, &stops) } }
            }, 1200 + 400),
            Route { needs: &[Hook], ..route("시계탑의 발코니", DECK, |w, i, t| {
                let p = w.players[i].as_ref().unwrap();
                // 고리를 보고 선다.
                if t < 120 { return stroll(w, i, 0, &[Vec3::new(if t < 80 { 18.4 } else { 17.0 }, TOWER, -10.5)]) }
                let t = t - 120;
                // 발코니의 턱에 걸리지 않게 다 오른 뒤에 들어선다.
                let x = if p.pos.y < 26.3 { 9.5 } else if t < 170 { 5.0 } else { 1.8 };
                let input = if p.hook.is_none() && t > 1 { stroll(w, i, 0, &[Vec3::new(x, 26.0, -12.5)]) } else { IDLE };
                // 고리에 닿을 때 튀어 오르고, 다 오르면 놓았다가 한 번 더 뛴다.
                let jump = if p.hook.is_some() { t % 4 < 2 } else if p.vel.y > 2.5 { p.held.jump } else { t > 1 && p.pos.y < 26.3 && p.ground.is_none() && !p.held.jump };
                Input { special: t == 1, jump, ..input }
            }, 360) },
            Route { needs: &[Dash], ..route("수정 벽감", HALL, |w, i, t| {
                let stops = [Vec3::new(46.0, THIRD, -17.0), Vec3::new(46.0, THIRD, -17.0), Vec3::new(45.2, THIRD, -22.0), Vec3::new(46.8, THIRD, -22.0)];
                Input { dash: t == 610, ..stroll(w, i, t, &stops) }
            }, 1200) },
            Route { wand: Some(FLAME), ..route("쇠문", YARD, |w, i, t| {
                let stops = [Vec3::new(58.0, 0.0, 13.0), Vec3::new(88.0, 0.0, 13.0), Vec3::new(98.0, 0.0, 10.0), Vec3::new(98.0, 0.0, -4.0), Vec3::new(98.0, 0.0, -5.0), Vec3::new(97.2, 0.0, -10.0), Vec3::new(98.8, 0.0, -10.0)];
                Input { attack: t == 1440, ..stroll(w, i, t, &stops) }
            }, 2100) },
        ];
        everything(Place::Hub, 0, &routes);
    }

    /// 시계탑의 고리로 발코니까지 간 뒤에 남은 동전.
    fn hook(w: &mut World) -> usize {
        put(w, 0, Vec3::new(17.0, TOWER, -10.5), Vec3::NEG_X);
        for t in 0..240 {
            let p = w.players[0].as_ref().unwrap();
            let on = p.pos.y > 26.0;
            let bot = Bot::new(w, 0, p);
            let input = if on || p.launched > 0 { bot.walk(Vec3::new(if t < 170 { 5.0 } else { 1.8 }, 26.0, -12.5)) } else { IDLE };
            // 고리에 닿을 때 튀어 오르고, 다 오르면 한 번 더 뛴다.
            let jump = p.hook.is_some() && t % 4 < 2 || p.launched > 0 && p.vel.y < 1.0 && !p.held.jump || p.vel.y > 0.0 && p.held.jump && p.hook.is_none();
            w.step([Input { special: t == 1, jump, ..input }, IDLE]);
        }
        coins(w)
    }

    /// 성을 도는 화면에서 1P가 북쪽으로 가는 스틱.
    fn north(w: &World) -> Vec2 {
        -Vec2::new(w.cameras[0].right().z, w.cameras[0].heading.z)
    }

    /// 수정에 대시로 부딪힌 뒤에 남은 동전.
    fn dash(w: &mut World) -> usize {
        for x in [45.2, 46.8] {
            put(w, 0, Vec3::new(x, THIRD, -17.0), Vec3::NEG_Z);
            for t in 0..60 {
                w.step([Input { dash: t == 0, stick: north(w), ..IDLE }, IDLE]);
            }
        }
        coins(w)
    }

    /// 가진 대롱으로 쇠문을 쏜 뒤에 남은 동전.
    fn melt(w: &mut World) -> usize {
        w.heroes[0].weapon = if w.party.weapons.contains(&FLAME) { FLAME } else { 0 };
        for x in [97.2, 98.8] {
            put(w, 0, Vec3::new(x, 0.0, -4.0), Vec3::NEG_Z);
            for t in 0..120 {
                w.step([Input { attack: t == 0, stick: if t > 60 { north(w) } else { Vec2::ZERO }, ..IDLE }, IDLE]);
            }
        }
        coins(w)
    }
}
