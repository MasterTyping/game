//! 장미 다리. 물에 잠긴 본당에 부러진 기둥 셋이 엇갈려 솟고, 그 끝에 큰 장미창이 있다. 문간에서부터 창이 보이고, 길은 곧장 그리로 오른다.
//!
//! 새싹을 키워 기둥머리로 오르고, 지는 꽃잎 위를 달린 뒤, 등 하나의 빛으로 창까지 간다. 얼려 건넌 빛을 등 뒤에서 깨면 그 빛이 다음 거울로 이어지고, 끝의 거울이 창 가운데의 눈을 깨우면 문이 열린다.

use glam::Vec3;

use super::falls::{breathe, swing};
use super::floor::{BROAD, ROSE, SPANS, along, at, base, blade, chase, coins, fan, reach, ride};
use super::light::{self, Lamp};
use super::works;
use crate::camera::{BEHIND, Pose, Shot, View};
use crate::castle::HEDGE;
use crate::level::{EnemyKind, Level, Look, SwitchKind};
use crate::rooms::{Bot, plate, slide};
use crate::{Input, World};

/// 창 가운데의 눈.
pub const EYE: usize = 91;
pub const WINDOW: Vec3 = Vec3::new(165.2, 41.0, 0.0);
/// 꽃잎이 걸린 기둥머리의 높이와, 부서진 탑, 창 앞의 단.
pub const TOPS: [f32; 3] = [21.6, 24.4, 27.6];
/// 새싹을 타고 오르는 부러진 기둥 셋의 윗면 가운데와 반지름. 좌우로 엇갈려, 다음 것이 앞의 것에 가리지 않는다.
pub const DRUMS: [(Vec3, f32); 3] = [(Vec3::new(23.5, 7.2, -5.5), 6.0), (Vec3::new(38.8, 14.4, 4.0), 6.0), (Vec3::new(58.0, TOPS[0], 0.0), 7.9)];
pub(super) const BUDS: [Vec3; 3] = [Vec3::new(15.3, 0.4, -3.2), Vec3::new(31.2, 7.6, -0.7), Vec3::new(47.5, 14.8, 2.2)];
/// 문간의 둥근 단과, 꽃잎 다리가 닿는 기둥머리.
pub const PORCH: (Vec3, f32) = (Vec3::new(6.2, 0.0, 0.0), 6.9);
pub const HEAD: (Vec3, f32) = (Vec3::new(108.5, TOPS[0], 3.0), 7.4);
/// 빛의 길 가운데의 부서진 탑과, 창을 두른 반원의 뒷방.
pub const TOWER: (Vec3, f32) = (Vec3::new(127.8, TOPS[1], -6.0), 5.0);
pub const APSE: (Vec3, f32) = (Vec3::new(164.4, TOPS[2], 0.0), 18.4);
/// 기둥들이 잠긴 물의 바닥.
const ROOT: f32 = -12.0;
const LANTERN: Vec3 = Vec3::new(104.4, TOPS[0] + 3.9, 7.8);
const MIRRORS: [Vec3; 3] = [Vec3::new(110.0, TOPS[0], 5.0), Vec3::new(126.3, TOPS[1], -6.0), Vec3::new(148.6, TOPS[2], 4.6)];

/// 창 앞의 화면. 거울을 돌리는 사람과, 상태판 밑으로 내려온 창 가운데의 눈을 함께 담는다.
const LAST: Pose = Pose { lens: 66.0, ..Pose::new(Vec3::new(SPANS[ROSE][0] + 134.0, 29.9, 1.0), Vec3::new(SPANS[ROSE][0] + 166.0, 33.6, 0.0)) };

/// 꽃잎의 스위치. 앞의 발판이 두 장 뒤의 꽃잎을 피운다.
pub const PETALS: usize = 30;
pub const RUN: usize = 5;
pub(super) const START: f32 = 66.0;
pub(super) const PETAL: f32 = 7.2;
/// 지면 가라앉는 깊이. 그물보다 넉넉히 낮아야 그물이 떨어진 사람을 받는다.
const SUNK: f32 = 7.0;
/// 꽃잎이 피어 있는 틱.
const BLOOM_TICKS: u32 = 240;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    at(ROSE, x, y, z)
}

fn spot(p: Vec3) -> Vec3 {
    v(p.x, p.y, p.z)
}

/// 다리는 좌우로 굽이친다.
fn sway(n: usize) -> f32 {
    [0.0, 1.4, -1.4][n % 3]
}

/// `p`가 몇째 단까지 왔는지. 얼음 위는 떠나온 단이다.
fn step_of(p: Vec3) -> usize {
    let p = p - Vec3::X * SPANS[ROSE][0];
    let on = |(top, radius): (Vec3, f32)| (p - top).with_y(0.0).length() < radius + 0.4;
    if on(APSE) || p.x > APSE.0.x { 2 } else if on(TOWER) || p.x > TOWER.0.x { 1 } else { 0 }
}

/// 물에서 솟은 둥근 기둥. 머리는 넓고 몸은 좁다.
fn drum(l: &mut Level, (top, radius): (Vec3, f32)) {
    l.disc(spot(top), radius, 0.0, 1.5);
    l.disc(spot(top) - Vec3::Y * 1.5, radius - 0.7, 0.0, 1.0);
    l.disc(spot(top) - Vec3::Y * 2.5, radius - 1.4, 0.0, top.y - 2.5 - ROOT);
}

pub(super) fn build(l: &mut Level) {
    let end = SPANS[ROSE][1] - SPANS[ROSE][0];
    l.casting(ROSE);
    l.fence(SPANS[ROSE], BROAD, [56.0, 56.0, 48.0, HEDGE]);
    base(l, ROSE, BROAD, ROOT);
    for around in DRUMS.into_iter().chain([PORCH, HEAD, TOWER]) {
        drum(l, around);
    }
    // 창 앞의 반원. 벽을 따라 한 단 높은 자리가 둘러 있다.
    fan(l, spot(APSE.0), [0.0, APSE.1], [135.0, 225.0], 7, TOPS[2] - ROOT);
    l.wall(v(151.6, ROOT, BROAD[0]), v(166.0, TOPS[2], BROAD[1]), Look::Stage);
    for [from, to] in [[93.0, 131.0], [229.0, 267.0]] {
        fan(l, spot(APSE.0) + Vec3::Y * 0.7, [9.6, 12.9], [from, to], 3, 0.7);
        fan(l, spot(APSE.0) + Vec3::Y * 1.4, [11.4, 12.9], [from, to], 3, 0.7);
    }
    // 탑에는 무너진 담이 북동쪽에만 남았다.
    for (n, high) in [1.0, 2.6, 3.4, 1.8].into_iter().enumerate() {
        let from = 25.0 + n as f32 * 26.0;
        fan(l, spot(TOWER.0) + Vec3::Y * high, [TOWER.1 - 1.0, TOWER.1 - 0.1], [from, from + 26.0], 1, high);
    }
    // 기둥 사이마다 바람 그물이 떨어진 사람을 받는다. 그물은 10m 위에서 떨어진 사람까지만 받으므로 높이마다 친다.
    for (span, top) in [([10.0, 50.5], -3.5), ([18.5, 50.5], 2.6), ([33.5, 66.0], 9.8), ([50.5, 102.0], 14.0), ([102.0, 124.0], 14.5), ([124.0, 150.0], 18.0)] {
        l.net(along(ROSE, span), BROAD, top);
    }

    // 큰 기둥마다 가장자리에 무너진 난간이 남아 동전을 이고 있다.
    for (n, (top, radius)) in DRUMS.into_iter().enumerate() {
        let from = [60.0f32, 215.0, 50.0][n];
        fan(l, spot(top) + Vec3::Y * 1.5, [radius - 1.7, radius], [from, from + 66.0], 2, 1.5);
        for k in 0..3 {
            let a = (from + 13.0 + k as f32 * 20.0).to_radians();
            l.floor_mut().coins.push(spot(top) + Vec3::new(a.cos() * (radius - 0.9), 2.3, -a.sin() * (radius - 0.9)));
        }
    }
    l.add_enemy(EnemyKind::Chaser, v(25.5, 7.8, -6.5), Vec3::Z);
    blade(l, v(57.0, TOPS[0] + 0.9, -6.6), v(57.0, TOPS[0] + 0.9, 6.6), 220, 0.0, 1.0);

    for n in 0..RUN {
        let group = PETALS + n;
        let west = START + n as f32 * PETAL;
        let shut = Vec3::Y * -SUNK;
        let petal = l.wall(v(west + 0.1, TOPS[0] - 0.7, sway(n) - 2.6) + shut, v(west + PETAL - 0.1, TOPS[0], sway(n) + 2.6) + shut, Look::Gate(group));
        slide(l, group, petal, -shut, false);
        let (x, side) = match n {
            0 => (START - 5.6, 0.0),
            1 => (START - 2.2, 0.0),
            _ => (west - PETAL * 2.0 + 1.6, sway(n - 2)),
        };
        plate(l, group, v(x, TOPS[0], side), Some(BLOOM_TICKS));
    }
    coins(l, v(START + 4.0, TOPS[0] + 0.9, 0.0), Vec3::X * PETAL, 5);

    let [first, middle, last] = MIRRORS.map(spot);
    let feed = l.floor_mut().crystal.lamps.len();
    let mut lamps = [
        Lamp::new(spot(LANTERN), first, [40.0, 170.0], 60.0),
        Lamp::relay(middle, [-30.0, 170.0], 20.0, feed, &[]),
        Lamp::relay(last, [-180.0, 180.0], 180.0, feed + 1, &[(EYE, spot(WINDOW))]),
    ];
    for (lamp, next) in lamps.iter_mut().zip([middle, last]) {
        (lamp.road, lamp.tilts, lamp.rests) = (true, true, vec![next + Vec3::Y * light::SKIM]);
    }
    lamps[2].keeps = light::DWELL;
    l.floor_mut().crystal.lamps.extend(lamps);
    l.switch(SwitchKind::Landing, EYE, spot(WINDOW));
    for foot in MIRRORS {
        l.wall(spot(foot) - Vec3::new(0.55, 0.0, 0.55), spot(foot) + Vec3::new(0.55, 2.2, 0.55), Look::Stage);
    }
    l.wall(spot(LANTERN) - Vec3::new(0.5, 3.9, 0.5), spot(LANTERN) + Vec3::new(0.5, 0.6, 0.5), Look::Stage);
    // 빛의 길 위에 얹힌 동전이 갈 곳을 보인다.
    for (a, b) in [(MIRRORS[0], MIRRORS[1]), (MIRRORS[1], MIRRORS[2])] {
        coins(l, spot(a.lerp(b, 0.4)) + Vec3::Y * 1.0, (b - a) * 0.12, 3);
    }
    for (x, y, z, big) in [(8.0, 0.8, 5.4, false), (27.4, 8.0, -3.6, false), (36.4, 15.2, 6.4, true), (112.5, TOPS[0] + 0.8, 0.6, true), (161.0, TOPS[2] + 0.8, 7.0, false)] {
        l.add_fruit(v(x, y, z), big);
    }
    l.floor_mut().camps.extend([(6.5, 0.0, 4.5), (20.6, 7.2, -8.4), (40.2, 14.4, 6.6), (54.0, TOPS[0], -3.6), (106.4, TOPS[0], -1.2), (127.0, TOPS[1], -2.9), (151.5, TOPS[2], -5.0)].map(|(x, y, z)| v(x, y, z)));
    l.lower(v(-0.5, 1.0, 0.0), HEDGE);
    l.lower(v(end + 0.5, 1.0, 0.0), TOPS[2] + HEDGE);

    // 둘이 나란히 가는 동안에는 온 화면을 함께 본다. 빛의 길에서는 물러나 다음 거울까지 담고, 창 앞에서는 낮은 데 서서 창을 통째로 담는다.
    l.both(v(101.0, 0.0, BROAD[0]), v(APSE.0.x - APSE.1 - 2.5, 70.0, BROAD[1]), chase(Vec3::X, Shot { back: 9.0, up: 4.6, ahead: 7.0, aim: 2.0, lens: 68.0, solid: true }));
    l.both(v(APSE.0.x - APSE.1 - 2.5, 0.0, BROAD[0]), v(end + 1.0, 70.0, BROAD[1]), View::Fixed(LAST));
    // 들어서면 엇갈려 솟는 기둥과 먼 창을 올려다본다. 기둥 위에서는 다음 기둥머리가 보이게 조금 우러른다.
    l.both(v(-1.0, -20.0, BROAD[0]), v(60.0, 70.0, BROAD[1]), chase(Vec3::X, Shot { back: 9.0, up: 3.0, ahead: 6.0, aim: 3.6, lens: 70.0, solid: true }));
    l.both(v(60.0, -20.0, BROAD[0]), v(101.0, 70.0, BROAD[1]), chase(Vec3::X, Shot { back: 9.5, up: 4.2, aim: 0.8, lens: 64.0, ..BEHIND }));
    // 눈이 뜨면 창으로 천천히 다가간다.
    l.beat(EYE, 90, View::track([LAST.eye, v(138.0, 30.4, 0.6)], [LAST.target, v(166.0, 35.4, 0.0)]));
}

/// 들어서면 물 위를 낮게 미끄러지며 기둥들 너머의 창을 올려다본다.
fn enter(w: &mut World) {
    let first = w.room() == Some(ROSE) && w.players.iter().flatten().all(|p| p.pos.x < v(14.0, 0.0, 0.0).x && p.pos.y < 3.0);
    // 창 앞에 서면 창으로 천천히 다가간다. 끝의 거울을 어디에 비출지 보인다.
    let last = w.room() == Some(ROSE) && w.players.iter().flatten().all(|p| step_of(p.pos) == 2 && p.pos.x > v(146.4, 0.0, 0.0).x);
    works::once(w, 12, last, View::track([v(130.6, 31.4, 1.4), LAST.eye], [v(166.0, 32.0, 0.0), LAST.target]), 90);
    works::once(w, 7, first, View::glide([v(0.6, 1.5, 2.6), v(1.2, 2.6, 1.6)], [v(30.0, 4.6, -1.0), v(60.0, 12.5, -0.5)]), 90);
}

/// 모두 건넌 거울은 저절로 다음 거울을 보고, 짝이 앞서 갔으면 뒤에 남은 사람 앞의 빛이 저절로 언다. 얼릴 줄 모르는 짝도 홀로 남지 않는다.
pub(super) fn step(w: &mut World) {
    works::dredge(w, ROSE, ROOT + 5.0);
    enter(w);
    let here: Vec<_> = w.players.iter().flatten().filter(|p| p.active() && w.level.floor.as_ref().is_some_and(|f| f.room(p.pos) == ROSE)).map(|p| (step_of(p.pos), p.pos, p.held.special)).collect();
    let Some(first) = here.iter().map(|p| p.0).max().filter(|&far| far > 0) else { return };
    let base = light::of(w, ROSE).0;
    for n in 0..first {
        let mut lamp = w.level.floor_mut().crystal.lamps[base + n].clone();
        let waits = here.iter().any(|&(step, at, held)| step <= n && !held && (at - lamp.foot).with_y(0.0).length() < 4.0 && (at.y - lamp.foot.y).abs() < 2.0);
        let clear = !here.iter().any(|&(_, at, _)| lamp.bears(at));
        if waits && clear && lamp.ice.is_none() {
            lamp.keep(&mut w.level, w.tick);
        } else if !here.iter().any(|p| p.0 <= n) && lamp.ice.is_none() {
            lamp.angle = lamp.toward(lamp.rests[0]);
        } else {
            continue;
        }
        w.level.floor_mut().crystal.lamps[base + n] = lamp;
    }
}

/// 1P가 거울을 돌리고 2P가 얼려 함께 건넌다. 혼자면 둘 다 한다.
fn shine(b: &Bot) -> Input {
    let (w, p) = (b.w, b.p);
    let lamps = light::of(w, ROSE).1;
    let n = step_of(p.pos);
    let friend = w.players[1 - b.i].as_ref().filter(|p| p.active());
    let behind = friend.is_some_and(|f| step_of(f.pos) < n);
    let turner = w.solo() || b.i == 0 || friend.is_some_and(|f| step_of(f.pos) > n);
    let lamp = &lamps[n];
    // 거울의 옆. 앞뒤로는 빛과 얼음이 지난다.
    let side = |goal: Vec3| { let line = (goal - lamp.foot).with_y(0.0).normalize(); lamp.foot + Vec3::new(-line.z, 0.0, line.x) * if b.i == 0 { -1.9 } else { 1.9 } };
    if n == 2 {
        return if b.on(EYE) {
            b.walk(v(162.0, TOPS[2], b.lane * 0.6))
        } else if behind || !turner || p.ground.is_none() {
            b.walk(v(152.0, TOPS[2], -3.0))
        } else {
            swing(b, lamp, spot(WINDOW))
        };
    }
    let goal = lamps[n + 1].glass();
    // 받침에 비비지 않게 거울을 빙 돌아간다.
    let around = |to: Vec3| {
        let from = (p.pos - lamp.foot).with_y(0.0);
        let turn = from.x.atan2(from.z) + (from.cross(to).y.atan2(from.dot(to))).clamp(-0.7, 0.7);
        b.walk(lamp.foot + light::way(turn) * 1.9)
    };
    let near = (p.pos - lamp.foot).with_y(0.0).length() < 3.0;
    if let Some(ice) = lamp.ice.as_ref().filter(|i| lamp.faces(goal) && (lamp.bears(p.pos) || i.until > w.tick + 170)) {
        let line = (ice.to - ice.from).normalize();
        let far = (p.pos - ice.from).dot(line);
        let off = (p.pos - ice.from - line * far).with_y(0.0).length();
        return if far >= -0.6 || off <= 0.6 { b.walk(ice.from + line * (far + 3.0)) } else if near { around(line.with_y(0.0)) } else { b.walk(ice.from) };
    }
    if p.ground.is_none() {
        return Input::default();
    }
    let wait = side(goal);
    if behind || (p.pos - wait).with_y(0.0).length() > 0.7 && lamp.faces(goal) || !turner && !lamp.faces(goal) {
        return if near { around((wait - lamp.foot).with_y(0.0)) } else { b.walk(wait) };
    }
    if !lamp.faces(goal) {
        return swing(b, lamp, goal);
    }
    if lamp.lit && (w.solo() || b.i == 1) { breathe(b, lamp) } else if !lamp.lit { swing(b, lamp, goal) } else { Input::default() }
}

pub(super) fn bot(b: &Bot, x: f32) -> Input {
    let (y, p) = (b.feet().y, b.p);
    if y < TOPS[0] - 0.5 && x < DRUMS[2].0.x {
        // 새싹 앞에서는 새싹을, 기둥머리에서는 다음 새싹을 본다.
        let n = DRUMS.iter().position(|d| y < d.0.y - 0.2).unwrap_or(2);
        let from = [PORCH, DRUMS[0], DRUMS[1]][n].0;
        let sprout = &b.w.level.floor.as_ref().expect("층 안이다").sprouts[3 + n];
        let bud = &b.w.level.blocks[sprout.block];
        if p.ground.is_none() && p.stood < from.y - 0.5 {
            // 새싹에서 뛰어 내릴 때는 먼저 기둥머리에 선다.
            return reach(b, spot(from));
        }
        if bud.center.y > y + 1.6 && p.ground.is_some() {
            // 먼저 탄 사람이 키운 새싹이 다시 움츠러들 때까지 기둥 위에서 기다린다.
            return b.walk(spot(from.lerp(BUDS[n], 0.45)));
        }
        // 둘이면 짝이 함께 탈 때까지 새싹을 키우지 않는다. 내려앉으면서 치지도 않는다.
        let top = bud.center + Vec3::Y * bud.half.y;
        let on = |q: Vec3| (q - top).with_y(0.0).abs().max_element() < 1.9 && q.y > top.y;
        let late = bud.center.y < sprout.low.y + 0.5 && b.w.players[1 - b.i].as_ref().is_some_and(|m| m.pos.y < top.y + 3.0 && (m.pos - top).length() < 24.0 && !on(m.pos));
        if late && on(p.pos) {
            return Input::default();
        }
        let far = (spot(BUDS[n]) - p.pos).with_y(0.0).length();
        return if far > 9.0 && p.ground.is_some() { reach(b, spot(BUDS[n]).with_y(y)) } else { ride(b, 3 + n, spot(DRUMS[n].0)) };
    }
    if x > START + RUN as f32 * PETAL {
        return shine(b);
    }
    // 발판을 차례로 밟는다. 앞의 꽃잎이 아직 피지 않았으면 발판 위에서 기다린다.
    let risen = |n: usize| b.open(PETALS + n);
    let plate = |n: usize| b.w.level.switches.iter().find(|s| s.group == PETALS + n).expect("꽃잎의 발판이다");
    if p.ground.is_none() {
        return b.walk(v(x + 6.0, TOPS[0], p.pos.z));
    }
    let here = ((x - START) / PETAL).floor();
    if here < 0.0 {
        // 첫 두 장을 차례로 피우고, 둘째 발판 위에서 첫 장이 다 오르기를 기다린다.
        let left = |n: usize| plate(n).on_until.saturating_sub(b.w.tick);
        return match (left(0), left(1)) {
            (..150, _) => b.walk(plate(0).pos),
            (_, 200..) if risen(0) => b.walk(v(START + 3.0, TOPS[0], 0.0)),
            _ => b.walk(plate(1).pos),
        };
    }
    let here = here as usize;
    let own = (here + 2 < RUN).then(|| plate(here + 2));
    if let Some(own) = own.filter(|s| s.on_until < b.w.tick + BLOOM_TICKS - 60) {
        return b.walk(own.pos + Vec3::X * 2.0);
    }
    if here + 1 < RUN && !risen(here + 1) {
        return b.walk(v(START + (here + 1) as f32 * PETAL - 2.0, TOPS[0], 0.0));
    }
    b.walk(v(x + 8.0, TOPS[0], if here + 1 < RUN { sway(here + 1) } else { 0.0 }))
}
