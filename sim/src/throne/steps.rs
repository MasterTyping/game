//! 짝의 바닥을 놓는 발걸음. 놋쇠로 발자국을 박은 길을 걸으면 걸은 만큼 짝의 앞에 바닥이 이어지고, 되돌아 걸으면 물러난다.
//! 1P의 무거운 걸음은 돌판을 들어 올리고, 2P의 가벼운 걸음은 사슬에 매달린 의자를 줄 세운다. 끝까지 걸은 길이 놓은 바닥은 그대로 굳는다.
//!
//! 0번 방인 긴 만찬장도 여기에 있다. 두 식탁이 어둠 위로 나란히 놓이고, 한쪽의 성한 자리 옆이 다른 쪽의 끊긴 자리다.

use glam::{Quat, Vec3};

use super::{PORCH, SPANS};
use crate::camera::{Shot, View, Way};
use crate::level::{Level, Look, SwitchKind};
use crate::rooms::Bot;
use crate::turn::Motion;
use crate::{Event, Input, Player, RADIUS, World};

/// 식탁 하나를 나눈 칸의 수와 길이. 짝수 칸은 북쪽 식탁이, 홀수 칸은 남쪽 식탁이 성하다.
pub const CELLS: usize = 6;
pub const CELL: f32 = 8.0;
/// 첫 칸이 시작하는 x. 그 앞과 마지막 칸의 뒤는 온전한 바닥이다.
pub const FIRST: f32 = PORCH + 7.0;
pub const LAST: f32 = FIRST + CELLS as f32 * CELL;
/// 식탁의 가운데 z(북쪽은 음수)와 폭. 두 식탁 사이는 한 번에 뛰어 건넌다.
pub const TABLE: f32 = 4.3;
pub const WIDE: f32 = 5.2;
/// 앞뒤 바닥과 방의 남북 끝.
pub const FLOOR: f32 = 9.0;
pub const DEEP: [f32; 2] = [-17.0, 13.0];
/// 끊긴 칸 하나를 잇는 조각의 수와 길이.
pub const PARTS: usize = 4;
pub const PART: f32 = CELL / PARTS as f32;
/// 돌판이 잠겨 있는 깊이. 그물에서 4m보다 밑이라야 그물이 떨어진 사람을 받는다. 의자는 이 높이에 매달려 이 각만큼 북쪽으로 물러나 있다.
pub const SUNK: f32 = 8.2;
pub const PIVOT: f32 = 14.0;
pub const SWING: f32 = 0.62;
/// 의자 줄의 남북 끝(식탁의 가운데에서)과, 등받이의 높이.
pub const SEATS: [f32; 2] = [-1.9, 2.6];
pub const BACK: f32 = 1.7;
/// 여섯 길을 모두 걸으면 켜진다.
pub const WALKED: usize = 0;
/// 나가는 문.
pub const DOOR: Vec3 = Vec3::new(SPANS[0][1] - 2.4, 0.0, 0.0);

/// 발자국을 박은 길의 폭. 그 옆은 걸어도 아무 일이 없어 되돌아올 수 있다.
pub const LANE: f32 = 2.6;
/// 바닥이 발걸음을 쫓아가는 거리(m/틱). 가장 빠른 달리기보다 조금 빠르다.
const PACE: f32 = 0.25;
/// 길의 끝에서 이만큼 앞까지만 걸으면 다 걸은 것이다.
const END: f32 = 1.0;
/// 길을 떠난 뒤 그대로 있는 틱: 둘일 때와 혼자일 때. 그 뒤에는 이만큼(m/틱)씩 풀린다.
const HOLD: [u32; 2] = [120, 600];
const EBB: f32 = CELL / 180.0;
/// 한 조각이 다 오는 틱. 돌판과 의자다.
const COME: [u32; 2] = [34, 38];

/// `Event::Cue`의 번호. 그림과 소리가 이 차례를 본다. 앞의 둘은 조각이 제자리에 닿은 것이다.
pub const SET: [u8; 2] = [0, 1];
pub const DONE: u8 = 2;
/// 걷는 사람의 발밑에서 길이 켜진다.
pub const TREAD: [u8; 2] = [3, 4];

/// 발자국을 박은 길 하나와, 그 길이 놓는 조각들.
#[derive(Clone, Debug)]
pub struct Lane {
    /// 둘일 때 이 길이 듣는 사람. 혼자면 누구의 걸음이든 듣는다.
    pub owner: usize,
    pub from: Vec3,
    pub way: Vec3,
    pub long: f32,
    /// 조각의 벌 번호. 길의 처음부터 차례로 온다.
    pub sets: Vec<usize>,
    /// 다 걸으면 켜지는 스위치의 자리.
    pub switch: usize,
    /// 켜진 데까지의 거리와, 걷는 사람이 떠난 뒤 흐른 틱.
    pub lit: f32,
    idle: u32,
}

impl Lane {
    /// 길 위에 선 사람이 온 거리.
    fn foot(&self, p: &Player) -> Option<f32> {
        let off = p.pos - Vec3::Y * RADIUS - self.from;
        let far = off.dot(self.way);
        let side = (off - self.way * far).with_y(0.0).length();
        (p.active() && p.ground.is_some() && off.y.abs() < 0.4 && side < LANE / 2.0 && (0.0..=self.long).contains(&far)).then_some(far)
    }

    pub fn done(&self, w: &World) -> bool {
        w.level.switches[self.switch].on_until > w.tick
    }
}

/// 길마다 한 틱. 사람보다 먼저 움직인다.
pub(super) fn step(w: &mut World) {
    let solo = w.solo();
    let works = &mut w.level.floor_mut().throne;
    let first = !std::mem::replace(&mut works.ready, true);
    // 짝이 떠나면 걸린 것이 모두 처음부터 다시 버텨 남은 사람이 갇히지 않는다.
    let left = solo && !works.alone;
    works.alone = solo;
    let mut lanes = std::mem::take(&mut works.lanes);
    for lane in &mut lanes {
        if lane.done(w) {
            lane.lit = lane.long;
            for &n in &lane.sets {
                // 이어서 할 때는 처음부터 놓여 있다.
                if first { w.turn(n, 1.0); } else { w.turn_to(n, 1.0, COME[lane.owner]); }
            }
            continue;
        }
        let foot = w.players.iter().enumerate().filter(|(i, _)| solo || *i == lane.owner).find_map(|(_, p)| lane.foot(p.as_ref()?));
        let was = lane.lit;
        lane.idle = if foot.is_some() || left { 0 } else { lane.idle + 1 };
        match foot {
            Some(foot) => lane.lit += (foot - lane.lit).clamp(-PACE, PACE),
            // 누가 선 조각이 있으면 풀리지 않는다.
            None if lane.idle > HOLD[usize::from(solo)] && !lane.sets.iter().any(|&n| w.riding(n)) => lane.lit = (lane.lit - EBB).max(0.0),
            None => {}
        }
        let part = lane.long / lane.sets.len() as f32;
        let mut full = true;
        for (k, &n) in lane.sets.iter().enumerate() {
            // 조각은 걷는 사람이 그 반을 지날 때 다 온다. 그래서 짝은 한 걸음 뒤에서 나란히 걷는다.
            let goal = (lane.lit / part - k as f32 + 0.5).clamp(0.0, 1.0) * f32::from(lane.lit > 0.0);
            // 떨어지다 올라선 사람도 끝까지 데려다준다. 덜 온 조각에 갇히지 않는다.
            let goal = if w.riding(n) { 1.0 } else { goal };
            let value = w.level.floor_mut().sets[n].value;
            let there = w.turn_to(n, goal, COME[lane.owner]);
            full &= there && goal == 1.0;
            if there && goal == 1.0 && value < 1.0 {
                w.notify(Event::Cue(SET[lane.owner]), spot(w, n));
            }
        }
        if foot.is_some() && lane.lit > was && (lane.lit / STRIDE) as u32 > (was / STRIDE) as u32 {
            w.notify(Event::Cue(TREAD[lane.owner]), lane.from + lane.way * lane.lit);
        }
        if full && lane.lit >= lane.long - END {
            w.level.switches[lane.switch].on_until = u32::MAX;
            w.notify(Event::Cue(DONE), lane.from + lane.way * (lane.long - END));
            if w.level.group_on(WALKED, w.tick) {
                w.show_off(WALKED);
            }
        }
    }
    w.level.floor_mut().throne.lanes = lanes;
}

/// 켜지는 소리가 나는 걸음의 폭.
pub const STRIDE: f32 = 1.6;

/// 벌의 첫 상자의 윗면.
fn spot(w: &World, n: usize) -> Vec3 {
    let b = &w.level.blocks[w.level.floor.as_ref().expect("옥좌다").sets[n].blocks[0].0];
    b.center + Vec3::Y * b.half.y
}

/// 칸 `k`의 서쪽 끝 x와, 성한 식탁과 끊긴 식탁의 가운데 z.
pub fn cell(k: usize) -> (f32, [f32; 2]) {
    let side = if k.is_multiple_of(2) { -TABLE } else { TABLE };
    (FIRST + k as f32 * CELL, [side, -side])
}

/// 긴 만찬장. 앞뒤의 바닥과 두 식탁, 걸으면 오는 조각들이다.
pub(super) fn banquet(l: &mut Level) {
    let v = Vec3::new;
    let [west, east] = SPANS[0];
    let [north, south] = DEEP;
    l.ground([west, FIRST], [-FLOOR, FLOOR]);
    l.ground([LAST, east], [-FLOOR, FLOOR]);
    // 벽은 껍데기가 그린다. 어둠 위에 떠 보이지 않게 눈에 보이는 벽을 두지 않는다.
    for (from, to) in [(v(west - 1.0, -12.0, north), v(west, 60.0, south)), (v(east, -12.0, north), v(east + 1.0, 60.0, south)), (v(west - 1.0, -12.0, north - 1.0), v(east + 1.0, 60.0, north)), (v(west - 1.0, -12.0, south), v(east + 1.0, 60.0, south + 1.0))] {
        l.wall(from, to, Look::Unseen);
    }
    let mut lanes = vec![];
    for k in 0..CELLS {
        let (x, [whole, torn]) = cell(k);
        l.wall(v(x, -1.0, whole - WIDE / 2.0), v(x + CELL, 0.0, whole + WIDE / 2.0), Look::Stage);
        let owner = k % 2;
        // 조각이 지나지 않는, 같은 식탁의 바로 앞 자리.
        let refuge = v(x - 1.5, 0.0, torn);
        let mut sets = vec![];
        for part in 0..PARTS {
            let [a, b] = [0.0, 1.0].map(|n| x + (part as f32 + n) * PART);
            let (blocks, motion) = if owner == 0 {
                let slab = l.wall(v(a, -0.8 - SUNK, torn - WIDE / 2.0), v(b, -SUNK, torn + WIDE / 2.0), Look::Stage);
                (vec![slab], Motion::Slide(Vec3::Y * SUNK))
            } else {
                // 다 왔을 때의 자리로 짓고 거꾸로 돌려 매단다.
                let seat = l.wall(v(a, -0.5, torn + SEATS[0]), v(b, 0.0, torn + SEATS[1]), Look::Stage);
                let back = l.wall(v(a, -0.5, torn + SEATS[0] - 0.3), v(b, BACK, torn + SEATS[0]), Look::Stage);
                let pivot = v(a.midpoint(b), PIVOT, torn);
                let away = Quat::from_rotation_x(SWING);
                for n in [seat, back] {
                    let block = &mut l.blocks[n];
                    (block.center, block.rot) = (pivot + away * (block.center - pivot), away);
                }
                (vec![seat, back], Motion::Turn { at: pivot, axis: Vec3::X, angle: -SWING })
            };
            let set = l.turning(&blocks, motion, refuge);
            l.floor_mut().sets[set].steady = true;
            sets.push(set);
        }
        let from = v(x, 0.0, whole);
        l.switch(SwitchKind::Landing, WALKED, from + Vec3::X * (CELL - END));
        lanes.push(Lane { owner, from, way: Vec3::X, long: CELL, sets, switch: l.switches.len() - 1, lit: 0.0, idle: 0 });
        // 짝이 놓아 준 바닥 위의 동전이 갈 길을 보인다.
        l.floor_mut().coins.push(v(x + CELL / 2.0, 0.8, torn));
    }
    l.floor_mut().throne.lanes = lanes;
    // 두 식탁 사이를 뛰어야 닿는 동전.
    l.floor_mut().coins.extend([1, 2, 4, 5].map(|k| v(cell(k).0, 1.2, 0.0)));
    l.net(SPANS[0], DEEP, -3.9);
    for z in [-7.4, 7.4] {
        l.add_fruit(v(if z < 0.0 { west + 3.0 } else { east - 3.0 }, 0.8, z), true);
    }
    // 내 발밑과 짝의 빈자리가 함께 보여야 무엇이 무엇을 움직이는지 안다. 그래서 둘이 한 화면을 본다.
    let shot = Shot { back: 11.5, up: 6.6, ahead: 6.5, aim: 0.4, lens: 60.0, solid: false };
    l.both(v(west - 1.0, -20.0, north), v(east + 1.0, 60.0, south), View::Chase { way: Way::Line(Vec3::X), shot });
    // 빈 의자 하나에서 시작해 만찬장 전체로 물러난다.
    let chair = v(cell(1).0 + 1.0, 3.6, -TABLE - 8.0);
    l.floor_mut().reveals.push((0, View::glide([chair + v(-2.6, 1.0, 4.2), v(west - 3.0, 9.5, 2.5)], [chair, v(west + 24.0, 0.0, -2.0)])));
    l.beat(WALKED, 90, View::glide([v(LAST - 13.0, 7.0, 5.0), v(LAST - 9.0, 5.4, 3.0)], [DOOR + Vec3::Y * 1.0, DOOR + Vec3::Y * 1.6]));
}

/// 제 길을 끝까지 걷고, 짝이 놓아 준 바닥을 건너 문으로 간다. 혼자면 두 식탁을 오간다.
pub(super) fn bot(b: &Bot) -> Input {
    let (w, p) = (b.w, b.p);
    let lanes = &w.level.floor.as_ref().expect("옥좌다").throne.lanes;
    let next = lanes.iter().find(|l| !l.done(w) && (w.solo() || l.owner == b.i));
    let feet = b.feet();
    // 둘 다 다 걸었으면 문 앞의 바닥으로 모인다.
    let Some(next) = next else {
        let z = if feet.x < LAST { feet.z.signum() * TABLE } else { DOOR.z + b.lane };
        return tread(b, Vec3::new(if feet.x < LAST { LAST + 1.0 } else { DOOR.x - 1.2 }, 0.0, z));
    };
    let x = next.from.x;
    if p.ground.is_none() {
        return Input { jump: b.hop(false), ..b.walk(feet.with_z(next.from.z)) };
    }
    let same = feet.z.signum() == next.from.z.signum();
    if feet.x < FIRST {
        // 처음에는 바닥에서 제 식탁 앞에 선다.
        let there = (feet.z - next.from.z).abs() < 1.0;
        return tread(b, if there { next.from + next.way * (next.long - 0.5) } else { Vec3::new(FIRST - 1.5, 0.0, next.from.z) });
    }
    if same || (feet.z - next.from.z).abs() < 2.0 {
        return tread(b, next.from + next.way * (next.long - 0.5));
    }
    // 다른 식탁으로 건너뛴다. 방금 놓인 바닥이 있는 앞 칸의 가운데에서 뛴다.
    let goal = Vec3::new(x - CELL / 2.0 + 1.0, 0.0, next.from.z);
    let edge = feet.z.abs() < 2.4;
    if (feet.x - goal.x).abs() > 1.0 {
        return tread(b, goal.with_z(feet.z.signum() * TABLE));
    }
    Input { jump: b.hop(edge), ..b.walk(goal) }
}

/// 앞이 비었으면 멈춰 기다리며 걷는다.
fn tread(b: &Bot, goal: Vec3) -> Input {
    let to = (goal - b.p.pos).with_y(0.0);
    let ahead = b.p.pos + to.normalize_or_zero() * to.length().min(0.9 + b.p.vel.with_y(0.0).length() * 0.12);
    if b.w.level.ground_below(ahead).is_none_or(|g| g.dist > RADIUS + 0.4) { b.walk(b.p.pos) } else { b.walk(goal) }
}

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;
    use crate::castle::Place;
    use crate::level::Level;
    use crate::rpg::{Element, Skill, Ware};

    const IDLE: Input = Input::IDLE;

    fn world(players: &[usize]) -> World {
        let mut w = World::new(Level::of(Place::Throne));
        w.party.skills = vec![Skill::Wind, Skill::Water, Skill::Earth, Skill::Fire, Skill::WallKick, Skill::DoubleJump, Skill::Beast, Skill::Hook, Skill::Dash, Skill::Pound];
        players.iter().for_each(|&i| w.join(i));
        w.step([IDLE; 2]);
        w
    }

    fn floor(w: &World) -> &crate::castle::Floor {
        w.level.floor.as_ref().unwrap()
    }

    fn put(w: &mut World, i: usize, feet: Vec3) {
        w.players[i].as_mut().unwrap().seat(feet + Vec3::Y * RADIUS, Vec3::X);
        w.step([IDLE; 2]);
    }

    fn values(w: &World, lane: usize) -> Vec<f32> {
        let f = floor(w);
        f.throne.lanes[lane].sets.iter().map(|&n| f.sets[n].value).collect()
    }

    /// `x`까지 스틱을 `speed`만큼 기울여 간다.
    fn stroll(w: &mut World, i: usize, x: f32, speed: f32) {
        let way = (x - w.players[i].as_ref().unwrap().pos.x).signum();
        while (x - w.players[i].as_ref().unwrap().pos.x) * way > 0.0 {
            let c = w.cameras[i];
            let stick = Vec2::new(c.right().x, c.heading.x) * way * speed;
            let mut inputs = [IDLE; 2];
            inputs[i] = Input { stick, ..IDLE };
            w.step(inputs);
        }
    }

    /// 1P만, 2P만, 둘이, 그리고 한 사람이 떠났다 돌아와도 만찬장을 지난다. 멈춰 기다리는 시간은 짧고, 몸은 늘 화면 안에 있다.
    #[test]
    fn the_banquet_is_crossed_by_anyone() {
        // 떠나는 사람과 그 틱. 돌아오는 것은 8초 뒤다.
        let runs = [(&[0][..], None), (&[1], None), (&[0, 1], None)].into_iter().chain([0, 1].into_iter().flat_map(|i| [60, 120, 180, 240, 300, 420].map(|t| (&[0, 1][..], Some((i, t))))));
        for (who, gone) in runs {
            let mut w = world(who);
            let (mut still, mut longest) = ([0u32; 2], 0);
            let mut hidden = [[0u32; 4]; 2];
            while w.room() == Some(0) {
                if let Some((i, t)) = gone {
                    if w.time() == t { w.leave(i) }
                    if w.time() == t + 480 { w.join(i) }
                }
                w.step([w.bot(0), w.bot(1)]);
                let at: Vec<_> = w.players.iter().flatten().map(|p| p.pos).collect();
                assert!(w.time() < 60 * 90, "{who:?} {gone:?} {at:.1?} {:?}", (0..CELLS).map(|k| values(&w, k)).collect::<Vec<_>>());
                for (i, p) in w.players.iter().enumerate().filter_map(|(i, p)| Some((i, p.as_ref()?))) {
                    if w.paused() || w.room() != Some(0) { continue }
                    still[i] = if p.vel.with_y(0.0).length() < 1.0 { still[i] + 1 } else { 0 };
                    longest = longest.max(still[i]);
                    // 들어서는 바닥에서는 사람이 아니라 방을 먼저 비춘다.
                    if p.pos.x < FIRST { continue }
                    let (c, head) = (&w.cameras[i], p.pos + Vec3::Y * 0.5);
                    let out = !crate::camera::report::sees([c.eye(), c.target()], c.pose().lens, if w.solo() || w.one_screen { 16.0 / 9.0 } else { 637.0 / 720.0 }, p.pos);
                    let shut = out || w.level.blocks.iter().filter(|b| b.solid() && b.look != Look::Unseen).any(|b| b.ray(head, c.eye() - head).is_some_and(|(t, _)| t < 1.0));
                    let [all, bad, run, most] = &mut hidden[i];
                    (*all, *bad, *run) = (*all + 1, *bad + u32::from(shut), if shut { *run + 1 } else { 0 });
                    *most = (*run).max(*most);
                }
            }
            println!("{who:?} {gone:?} {:.1}초, 가장 오래 선 틱 {longest}, 떨어진 수 {}, 가림 {hidden:?}", w.time() as f32 / 60.0, w.falls);
            assert!(w.falls == 0 && longest < 300, "{who:?} {gone:?} {longest} {}", w.falls);
            assert!(hidden.iter().all(|[all, bad, _, most]| bad * 100 <= *all && *most <= 20), "{who:?} {gone:?} {hidden:?}");
        }
    }

    /// 앞으로 걸으면 차례로 오고 되돌아 걸으면 모두 물러난다. 둘이면 제 걸음만 듣는다.
    #[test]
    fn walking_back_undoes_the_walk() {
        for i in 0..2 {
            let mut w = world(&[0, 1]);
            let (x, [z, _]) = cell(i);
            put(&mut w, 1 - i, Vec3::new(x + 1.0, 0.0, z));
            stroll(&mut w, 1 - i, x + 5.0, 0.5);
            assert_eq!(values(&w, i), [0.0; PARTS], "남의 길 {i}");
            put(&mut w, 1 - i, Vec3::new(PORCH + 3.0, 0.0, 0.0));
            put(&mut w, i, Vec3::new(x + 0.2, 0.0, z));
            stroll(&mut w, i, x + 4.0, 0.4);
            let half = values(&w, i);
            assert!(half[0] == 1.0 && half[1] > 0.5 && half[3] == 0.0, "{half:?}");
            stroll(&mut w, i, x + 0.4, 0.4);
            (0..60).for_each(|_| w.step([IDLE; 2]));
            assert!(values(&w, i)[1..].iter().all(|&v| v == 0.0) && !floor(&w).throne.lanes[i].done(&w), "{:?}", values(&w, i));
        }
    }

    /// 길을 떠나면 둘일 때 120틱, 혼자면 600틱 버틴다. 버티는 사이에 짝이 떠나면 처음부터 600틱이다. 누가 선 조각은 물러나지 않는다.
    #[test]
    fn a_half_walked_floor_waits_and_never_leaves_its_rider() {
        let held = |who: &[usize], leaves: bool, k: usize| {
            let mut w = world(who);
            let i = if who.len() > 1 { k % 2 } else { who[0] };
            let (x, [z, _]) = cell(k);
            put(&mut w, i, Vec3::new(x + 0.2, 0.0, z));
            stroll(&mut w, i, x + 4.5, 0.5);
            (0..40).for_each(|_| w.step([IDLE; 2]));
            put(&mut w, i, Vec3::new(PORCH + 3.0, 0.0, 0.0));
            let (from, lit) = (w.tick, floor(&w).throne.lanes[k].lit);
            let mut ticks = 0;
            while floor(&w).throne.lanes[k].lit == lit {
                if leaves && ticks == 100 { w.leave(1 - i) }
                w.step([IDLE; 2]);
                ticks = w.tick - from;
                assert!(ticks < 900);
            }
            ticks
        };
        for k in 0..2 {
            assert!((118..=123).contains(&held(&[0, 1], false, k)));
            assert!((698..=703).contains(&held(&[0, 1], true, k)));
            for i in 0..2 {
                assert!((598..=603).contains(&held(&[i], false, k)));
            }
        }
        for (i, k) in [(0, 0), (1, 1)] {
            let mut w = world(&[0, 1]);
            let (x, [z, torn]) = cell(k);
            put(&mut w, i, Vec3::new(x + 0.2, 0.0, z));
            stroll(&mut w, i, x + 4.5, 0.5);
            (0..40).for_each(|_| w.step([IDLE; 2]));
            put(&mut w, 1 - i, Vec3::new(x + 1.0, 0.0, torn));
            put(&mut w, i, Vec3::new(PORCH + 3.0, 0.0, 0.0));
            for _ in 0..1200 {
                w.step([IDLE; 2]);
                assert!(w.players[1 - i].as_ref().unwrap().pos.y > RADIUS - 0.1 && values(&w, k)[0] == 1.0);
            }
            put(&mut w, 1 - i, Vec3::new(PORCH + 3.0, 0.0, 2.0));
            (0..400).for_each(|_| w.step([IDLE; 2]));
            assert_eq!(values(&w, k), [0.0; PARTS]);
        }
    }

    /// 다 걸은 길은 저장했다 이어도 놓여 있다.
    #[test]
    fn finished_lanes_are_there_when_the_castle_is_opened_again() {
        let mut w = world(&[0]);
        w.level.switches.iter_mut().take(3).for_each(|s| s.on_until = u32::MAX);
        w.level.floor_mut().throne.ready = false;
        w.step([IDLE; 2]);
        assert!((0..CELLS).all(|k| values(&w, k) == [if k < 3 { 1.0 } else { 0.0 }; PARTS]));
    }

    /// 어디서 떨어져도 가까운 식탁이나 바닥으로 돌아온다.
    #[test]
    fn a_fall_returns_nearby() {
        for (i, k) in (0..2).flat_map(|i| (0..CELLS).map(move |k| (i, k))) {
            for middle in [false, true] {
                let mut w = world(&[i, 1 - i]);
                let (x, [whole, torn]) = cell(k);
                put(&mut w, i, Vec3::new(x + 1.0, 0.0, whole));
                (0..10).for_each(|_| w.step([IDLE; 2]));
                let p = w.players[i].as_mut().unwrap();
                p.pos = Vec3::new(x + 4.0, 1.0, if middle { 0.0 } else { torn });
                p.ground = None;
                let from = p.pos;
                let mut ticks = 0;
                while { let p = w.players[i].as_ref().unwrap(); !p.active() || p.ground.is_none() } {
                    w.step([IDLE; 2]);
                    ticks += 1;
                    assert!(ticks < 60 * 6);
                }
                let at = w.players[i].as_ref().unwrap().pos;
                assert!(at.distance(from) < 10.0 && at.y > 0.0, "{i} {k} {at}");
            }
        }
    }

    /// 모든 능력과 장화가 있어도 한 줄이라도 덜 걸으면 문이 열리지 않는다.
    #[test]
    fn nothing_opens_the_door_but_walking_every_lane() {
        for skipped in 0..CELLS {
            for (i, seed) in (0..2).flat_map(|i| (0..18u32).map(move |s| (i, s))) {
                let mut w = world(&[i]);
                w.party.wares.push(Ware::Boots);
                w.level.switches.iter_mut().enumerate().filter(|(n, _)| *n != skipped).for_each(|(_, s)| s.on_until = u32::MAX);
                let (x, [whole, torn]) = cell(skipped);
                put(&mut w, i, [Vec3::new(LAST + 1.0, 0.0, 0.0), Vec3::new(x + 4.0, 0.0, whole + 2.0), Vec3::new(x - 1.0, 0.0, torn)][seed as usize % 3]);
                let mut dice = seed * 7919 + i as u32 * 31 + skipped as u32 * 101 + 1;
                let mut roll = |n: u32| { dice ^= dice << 13; dice ^= dice >> 17; dice ^= dice << 5; dice % n };
                let mut input = IDLE;
                for t in 0..60 * 20 {
                    if t % 12 == 0 {
                        let to = Vec2::from_angle(roll(9) as f32 * 0.35 - 1.4) * if roll(3) == 0 { -1.0 } else { 1.0 };
                        let c = w.cameras[i];
                        let wish = Vec3::new(to.x, 0.0, to.y);
                        let pick = [Element::Wind, Element::Water, Element::Earth, Element::Fire][roll(4) as usize];
                        input = Input { stick: Vec2::new(wish.dot(c.right()), wish.dot(c.heading)), jump: roll(3) > 0, dash: roll(4) == 0, special: roll(3) == 0, roll: roll(9) == 0, spell: roll(4) == 0, other: roll(4) == 0, attack: roll(5) == 0, pick: Some(pick), ..IDLE };
                    }
                    let mut inputs = [IDLE; 2];
                    inputs[i] = input;
                    w.step(inputs);
                    if floor(&w).throne.lanes[skipped].lit >= CELL - END { break }
                    assert!(w.room() == Some(0) && !w.level.group_on(WALKED, w.tick), "{skipped} {i} {seed}");
                }
            }
        }
    }
}
