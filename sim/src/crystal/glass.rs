//! 네 유리 갱. 유리 한 장을 사이에 둔 두 갱을 나란히 36m 오른다. 사람은 유리를 지나지 못하고 빛은 지난다.
//!
//! 밑에서는 내 거울이 짝의 뚜껑을 여는 열쇠가 되고, 가운데 단에서는 내 거울의 빛을 얼려 짝이 오를 길이 된다.
//! 오른 사람이 위의 거울을 비틀면 밟고 온 길이 깨지고, 풀려난 빛이 유리를 다시 건너 짝의 윗뚜껑을 연다.
//! 유리 저편에 아무도 없으면 저편의 거울은 거울에 비친 상처럼 내 거울을 따라 돈다. 그래서 혼자서도 같은 일을 한다.

use std::f32::consts::{PI, TAU};

use glam::Vec3;

use super::falls::{breathe, swing};
use super::floor::{GLASS, NARROW, SPANS, at, base, blade, chase, coins};
use super::light::{self, Lamp, within};
use super::works;
use crate::camera::{BEHIND, Shot, View};
use crate::castle::HEDGE;
use crate::level::{Lesson, Level, Look, Sign, SwitchKind};
use crate::rooms::{Bot, sign, slide};
use crate::{Input, RADIUS, World};

/// 서쪽과 동쪽 갱의 밑뚜껑과 윗뚜껑의 눈. 저마다 옆 갱의 거울이 깨운다. 모두 같은 빛깔이다.
pub const LIDS: [[usize; 2]; 2] = [[113, 146], [124, 157]];
/// 두 뚜껑의 밑면의 높이.
pub const SHUT: [f32; 2] = [8.0, 27.0];
/// 가운데 단과, 그 위의 거울이 선 단.
pub const LEDGE: f32 = 12.0;
pub const PERCH: f32 = 17.0;
/// 유리에서 잰 세 거울의 거리와 높이. 한 줄기의 빛은 한 z에 머물러, 갈지자로 오르는 것이 옆에서 한 면으로 보인다.
const MIRRORS: [[f32; 2]; 3] = [[6.0, 0.0], [1.9, LEDGE], [14.2, PERCH]];
/// 유리에서 잰 두 눈의 거리와 높이.
const EYES: [[f32; 2]; 2] = [[11.55, 6.0], [9.15, 23.0]];
/// 서쪽 갱의 거울이 선 z. 동쪽은 반대쪽이다.
const LANE: f32 = -1.9;
/// 거울의 층수. 목록에는 밑의 층부터 서쪽, 동쪽 차례로 놓는다. 빛을 받는 거울이 보내는 거울보다 뒤에 있어야 한다.
const TIERS: usize = 3;

/// `n`번째 갱(0은 서쪽)에서 유리로부터 `far`만큼 떨어진 자리.
pub fn spot(n: usize, far: f32, y: f32, z: f32) -> Vec3 {
    at(GLASS, 28.0 + [-far, far][n], y, z)
}

/// 거울의 빛이 지나는 줄.
fn lane(n: usize) -> f32 {
    [LANE, -LANE][n]
}

/// `p`가 있는 갱.
fn side(p: Vec3) -> usize {
    usize::from(p.x > at(GLASS, 28.0, 0.0, 0.0).x)
}

pub(super) fn build(l: &mut Level) {
    let v = |x: f32, y: f32, z: f32| at(GLASS, x, y, z);
    let o = SPANS[GLASS][0];
    let [north, south] = NARROW;
    l.casting(GLASS);
    l.fence(SPANS[GLASS], NARROW, [50.0, 50.0, 50.0, HEDGE]);
    base(l, GLASS, NARROW, -2.0);
    l.wall(v(0.0, -2.0, north), v(56.0, 0.0, south), Look::Stage);
    l.wall(v(27.8, 3.0, north), v(28.2, 35.3, south), Look::Barrier);
    let first = l.floor_mut().crystal.lamps.len();
    l.floor_mut().camps.push(v(6.0, 0.0, 2.0));
    let mut lamps = vec![];
    for n in 0..2 {
        let way = [-1.0, 1.0][n];
        // 유리에서 잰 거리로 두 갱을 마주 보게 놓는다.
        let slab = |l: &mut Level, [a, b]: [f32; 2], [low, high]: [f32; 2], [z0, z1]: [f32; 2], look| {
            let (p, q) = (spot(n, a, low, z0), spot(n, b, high, z1));
            l.wall(p.min(q), p.max(q), look)
        };
        let rough = |l: &mut Level, far: f32, out: f32, high| l.rough(o + 28.0 + way * far, way * out, high, NARROW);
        slab(l, [18.2, 19.2], [3.0, 50.0], NARROW, Look::Stage);
        for high in [[3.0, 15.0], [18.5, 39.0]] {
            rough(l, 18.0, -1.0, high);
        }
        for high in [[3.0, 11.3], [20.5, 35.3]] {
            slab(l, [12.0, 12.8], high, NARROW, Look::Stage);
            // 윗단을 받치는 내쌓기
            for (k, out) in [0.5, 1.0, 1.7].into_iter().enumerate() {
                let y = high[1] - 2.1 + k as f32 * 0.7;
                slab(l, [12.0 - out, 12.0], [y, y + 0.7], NARROW, Look::Stage);
            }
            rough(l, 13.0, 1.0, high);
        }
        slab(l, [0.2, 13.0], [LEDGE - 0.7, LEDGE], NARROW, Look::Stage);
        // 거울이 선 윗단과, 바깥벽에서 그 단을 받치는 층층의 까치발
        slab(l, [12.7, 18.2], [PERCH - 0.7, PERCH], NARROW, Look::Stage);
        for (k, out) in [2.6, 1.7, 0.9].into_iter().enumerate() {
            for z in [north, south - 1.2] {
                let y = PERCH - 1.4 - k as f32 * 0.7;
                slab(l, [18.2 - out, 18.2], [y, y + 0.7], [z, z + 1.2], Look::Stage);
            }
        }
        // 윗눈의 얼굴을 내건 돌. 안벽에서 두 층으로 내민다.
        let own = lane(n);
        slab(l, [9.6, 12.0], [21.6, 24.6], [own - 1.3, own + 1.3], Look::Stage);
        slab(l, [10.8, 12.0], [20.9, 21.6], [own - 0.9, own + 0.9], Look::Stage);
        for (k, [y, high]) in SHUT.map(|y| [y, y + 0.6]).into_iter().enumerate() {
            let lid = slab(l, [13.05, 17.95], [y, high], NARROW, Look::Gate(LIDS[n][k]));
            slide(l, LIDS[n][k], lid, Vec3::NEG_Z * 12.0, true);
        }

        // 거울. 밑의 둘은 제 등이 비추고, 위의 것은 옆 갱의 가운데 거울이 보낸 빛을 받는다.
        let mirror = |k: usize| spot(n, MIRRORS[k][0], MIRRORS[k][1], if k == 2 { -own } else { own });
        let eye = |k: usize| (LIDS[1 - n][k], spot(1 - n, EYES[k][0], EYES[k][1], [own, -own][k]));
        let source = |far: f32, y: f32| spot(n, far, y + 3.9, -3.9);
        let full = [-200.0, 200.0];
        // 처음에는 북쪽 벽을 비춘다.
        let mut low = Lamp::new(source(9.4, 0.0), mirror(0), full, -way * 145.0);
        let mut middle = Lamp::new(source(6.6, LEDGE), mirror(1), full, -way * 145.0);
        let mut high = Lamp::relay(mirror(2), full, -way * 145.0, first + 3 - n, &[eye(1)]);
        (low.tilts, low.road, low.keeps, low.rests, low.eyes) = (true, false, light::DWELL, vec![eye(0).1], vec![eye(0)]);
        (middle.tilts, middle.rests) = (true, vec![spot(1 - n, MIRRORS[2][0], PERCH + light::SKIM, own)]);
        high.keeps = light::DWELL;
        for post in [low.source, middle.source] {
            l.wall(post - Vec3::new(0.5, 3.9, 0.5), post + Vec3::new(0.5, 0.6, 0.5), Look::Stage);
        }
        for lamp in [low, middle, high] {
            l.wall(lamp.foot - Vec3::new(0.55, 0.0, 0.55), lamp.foot + Vec3::new(0.55, 2.2, 0.55), Look::Stage);
            lamps.push(lamp);
        }
        for k in 0..2 {
            let (group, at) = eye(k);
            l.switch(SwitchKind::Landing, group, at);
        }
        blade(l, spot(n, 14.2, 31.0, 0.0), spot(n, 17.0, 31.0, 0.0), 180, n as f32 * 0.5, 0.7);
        coins(l, spot(n, 15.5, 4.0, 0.0), Vec3::Y * 2.0, 2);
        // 빛의 길 위에 떠서 짝이 놓을 길이 어디로 오르는지 보인다.
        coins(l, spot(n, 4.0, 14.6, -own), Vec3::new(way * 2.2, 0.66, 0.0), 4);
        l.add_fruit(spot(n, 22.0, 0.8, 0.0), n == 1);
        l.add_fruit(spot(n, 16.6, PERCH + 0.8, 0.0), n == 0);
        l.floor_mut().camps.extend([spot(n, 10.5, LEDGE, 2.0), spot(n, 15.5, PERCH, -3.4)]);
    }
    l.floor_mut().crystal.lamps.extend((0..TIERS).flat_map(|k| [k, k + TIERS]).map(|n| lamps[n].clone()));
    l.wall(v(15.0, 35.3, north), v(41.0, 36.0, south), Look::Stage);
    l.signs.extend([0, 1].map(|player| Sign { lesson: Lesson::Grip, player, pos: v(23.0, 3.4, -4.4), across: Vec3::X }));
    sign(l, Lesson::WallKick, v(5.0, 4.6, -4.2));
    // 유리 양쪽의 두 갱을 함께 자른 단면이다. 둘이 한 화면에서 서로의 길을 보고, 멀어지면 물러선다.
    l.both(v(-1.0, -20.0, north), v(57.0, 60.0, south), chase(Vec3::NEG_Z, Shot { back: 19.0, up: 4.6, ahead: 0.0, aim: 2.4, ..BEHIND }));
}

/// 유리 저편의 거울을 비친 상처럼 돌리고, 뒤처진 짝의 길을 얼린다.
pub(super) fn step(w: &mut World) {
    if w.room() != Some(GLASS) {
        return;
    }
    let (first, tick) = (light::of(w, GLASS).0, w.tick);
    let who: Vec<(usize, usize, Vec3, bool)> = w.players.iter().enumerate().filter_map(|(i, p)| p.as_ref().filter(|p| p.active()).map(|p| (i, side(p.pos), p.pos, p.held.special && p.wish.length() > 0.3))).collect();
    // 그 거울이 선 단에 누가 있는지.
    let near = |n: usize, k: usize| who.iter().any(|&(_, s, p, _)| s == n && (p.y - RADIUS - MIRRORS[k][1]).abs() < if k == 0 { 6.0 } else { 3.5 });
    let mut lamps = std::mem::take(&mut w.level.floor_mut().crystal.lamps);
    let own = |n: usize, k: usize| first + k * 2 + n;
    let clear = |l: &Lamp| !who.iter().any(|p| l.bears(p.2));
    for &(i, n, _, pushed) in &who {
        // 위의 거울을 비틀면, 아무도 지키지 않는 밑의 거울이 저절로 위를 비춘다.
        let twisted = pushed && lamps[own(n, 2)].grips[i];
        for m in (0..2).filter(|&m| twisted && !near(m, 1)) {
            let lamp = &mut lamps[own(m, 1)];
            if clear(lamp) {
                lamp.thaw(&mut w.level);
                lamp.angle = lamp.toward(lamp.rests[0]);
            }
        }
    }
    // 저편에 아무도 없으면 저편의 거울은 늘 이편의 상이다. 짝이 돌리다 만 거울도 미끄러지듯 따라온다.
    for (n, k) in (0..2 * TIERS).map(|m| (m % 2, m / 2)).filter(|&(n, k)| near(n, k) && !near(1 - n, k)) {
        let goal = -lamps[own(n, k)].angle;
        let mate = &mut lamps[own(1 - n, k)];
        if mate.ice.is_none() {
            let off = (goal - mate.angle + PI).rem_euclid(TAU) - PI;
            mate.angle += off.clamp(-0.06, 0.06);
        }
    }
    // 저편에 아무도 없으면 비친 상의 빛도 함께 닿은 것으로 친다. 짝이 하던 일을 놓고 나가도 제 뚜껑이 남지 않는다.
    for (n, k) in (0..2).flat_map(|n| [(n, 0), (n, 1)]) {
        let lit = |s: &crate::level::Switch, m: usize| s.group == LIDS[m][k] && s.on_until == u32::MAX;
        if near(n, k * 2) && !near(1 - n, k * 2) && w.level.switches.iter().any(|s| lit(s, 1 - n)) {
            w.level.switches.iter_mut().filter(|s| s.group == LIDS[n][k]).for_each(|s| s.on_until = u32::MAX);
        }
    }
    // 짝이 먼저 올랐으면 밑에 남은 사람 앞에 길이 저절로 놓인다. 얼릴 줄 모르는 짝도 홀로 남지 않는다.
    for n in 0..2 {
        let road = &mut lamps[own(1 - n, 1)];
        let waits = who.iter().any(|&(_, s, p, held)| s == n && !held && near(n, 1) && p.distance(spot(n, 0.0, LEDGE + RADIUS, -lane(n))) < 5.0);
        if waits && !near(1 - n, 1) && who.iter().any(|p| p.2.y > PERCH) && road.ice.is_none() {
            road.keep(&mut w.level, tick);
        }
    }
    w.level.floor_mut().crystal.lamps = lamps;

    let v = |x: f32, y: f32, z: f32| at(GLASS, x, y, z);
    let enter = who.iter().all(|p| p.2.x < v(9.0, 0.0, 0.0).x && p.2.y < 3.0);
    works::once(w, 5, enter, View::glide([v(-0.6, 2.7, 2.2), v(0.2, 1.7, 0.6)], [v(10.0, 1.5, -0.4), v(22.0, 2.8, -1.9)]), 84);
    // 풀려난 빛이 처음 윗거울에 닿으면, 물러나 유리를 가로지르는 빛의 갈지자를 다 본다.
    let lit = (0..2).any(|n| { let lamp = &w.level.floor_mut().crystal.lamps[own(n, 2)]; lamp.lit && lamp.grips.contains(&true) });
    // 두 갱의 뚜껑이 열리는 것은 놀이를 멈추지 않고, 둘을 함께 담은 한 화면으로 보인다. 차분한 화면에서만 멈추어 보인다.
    if !w.calm {
        let new: Vec<_> = LIDS.concat().into_iter().filter(|g| !w.cinema.shown.contains(g)).collect();
        w.cinema.shown.extend(new);
    }
    let opens = |k: usize| w.level.gates.iter().any(|g| LIDS.iter().any(|l| l[k] == g.group) && g.t > 0.0 && g.t < 1.0);
    let [low, high] = [opens(0), opens(1)];
    works::once(w, 13, low, View::track([v(28.0, 8.0, 25.0), v(28.0, 9.6, 29.0)], [v(28.0, 4.6, 0.0), v(28.0, 6.6, 0.0)]), 70);
    works::once(w, 14, high, View::track([v(28.0, 22.0, 27.0), v(28.0, 24.0, 31.0)], [v(28.0, 21.0, 0.0), v(28.0, 23.0, 0.0)]), 70);
    works::once(w, 6, lit, View::track([v(28.0, 22.0, 24.0), v(28.0, 21.0, 38.0)], [v(28.0, 18.5, 0.0), v(28.0, 17.5, 0.0)]), 66);
}

pub(super) fn goal(w: &World) -> &'static str {
    let on = |k: usize| LIDS.iter().any(|l| w.level.group_on(l[k], w.tick));
    let up = |y: f32| w.players.iter().flatten().any(|p| p.active() && p.pos.y > y);
    if on(1) {
        "유리 갱 위로 오르자"
    } else if up(PERCH) {
        "밟고 온 빛을 깨워, 유리 너머의 윗눈에 비추자"
    } else if up(LEDGE) {
        "유리 너머로 빛을 뻗고, 얼려서 길을 놓자"
    } else if on(0) {
        "열린 갱을 벽을 차며 오르자"
    } else {
        "빛은 유리를 지난다. 유리 너머의 눈을 비추자"
    }
}

/// 저마다 제 갱의 거울로 짝을 돕고, 짝이 놓은 길로 오른다.
pub(super) fn bot(b: &Bot) -> Input {
    let (w, p, y) = (b.w, b.p, b.feet().y);
    // 둘이면 1P가 서쪽, 2P가 동쪽을 맡는다. 유리 위로는 이미 들어선 갱을 지킨다.
    let n = if y > 3.0 { side(p.pos) } else if w.solo() { 0 } else { b.i };
    let way = [-1.0, 1.0][n];
    let far = (p.pos.x - spot(0, 0.0, 0.0, 0.0).x) * way;
    let grounded = p.ground.is_some();
    let climb = || if grounded && !(13.8..17.2).contains(&far) { super::floor::reach(b, spot(n, 15.8, y, 0.0)) } else { b.climb(way) };
    let lamps = light::of(w, GLASS).1;
    let own = |k: usize| &lamps[k * 2 + n];
    // 받침을 비켜 거울의 남쪽이나 북쪽에 선다.
    let turn = |lamp: &Lamp, goal: Vec3| if within(lamp, p.pos) { swing(b, lamp, goal) } else { b.walk(lamp.foot - Vec3::Z * lamp.foot.z.signum() * 1.5) };
    let friend = w.players[1 - b.i].as_ref().filter(|p| p.active());
    match y {
        35.0.. => super::floor::reach(b, spot(n, 0.0, 36.0, 0.0)),
        PERCH.. if !grounded || y > SHUT[1] - 3.0 => if b.on(LIDS[n][1]) { b.climb(way) } else { Input::default() },
        16.0.. if far > 12.2 && grounded => {
            let (lamp, eye) = (own(2), own(2).eyes[0]);
            // 받침의 가운데 쪽으로 돌아 단에 올라선다.
            let beside = lamp.foot - Vec3::Z * lamp.foot.z.signum() * 1.7;
            if far < 13.4 && !lamp.lit { b.walk(beside) } else if !b.on(eye.0) { turn(lamp, eye.1) } else if b.on(LIDS[n][1]) { climb() } else { Input::default() }
        }
        11.5.. => {
            let (mine, road) = (own(1), &lamps[3 - n]);
            if let Some(ice) = road.ice.as_ref().filter(|i| road.faces(road.rests[0]) && (road.bears(p.pos) || i.until > w.tick + 150)) {
                // 유리 곁의 낮은 데에서 길에 오른다.
                let foot = spot(n, 0.8, LEDGE, lane(1 - n));
                let on = road.bears(p.pos) && (p.pos.z - lane(1 - n)).abs() < 1.1;
                let along = (ice.to - ice.from).normalize();
                return if !on { super::floor::reach(b, foot + Vec3::Y * 0.8) } else { Input { jump: !grounded && p.vel.y > 0.0, ..b.walk(p.pos + along * 3.0 + Vec3::Z * (lane(1 - n) - p.pos.z)) } };
            }
            if !grounded { return Input::default(); }
            if !mine.faces(mine.rests[0]) && mine.ice.is_none() { return turn(mine, mine.rests[0]); }
            // 두 빛의 가운데에서 불면 한 숨에 두 길이 언다.
            let wait = spot(n, 3.4, LEDGE, 0.0);
            if (p.pos - wait).with_y(0.0).length() > 1.0 { return b.walk(wait); }
            let ready = road.faces(road.rests[0]) || friend.is_none_or(|f| f.pos.y < LEDGE);
            if ready && road.lit && (w.solo() || b.i == 1) { breathe(b, mine) } else { Input::default() }
        }
        ..3.0 if grounded && !b.on(own(0).eyes[0].0) => turn(own(0), own(0).eyes[0].1),
        ..3.0 if grounded && !b.on(LIDS[n][0]) => Input::default(),
        _ => climb(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::castle::Place;
    use crate::rpg::{Element, Skill, Ware};

    const IDLE: Input = Input::IDLE;

    /// `y` 높이의 이정표에서 시작한다. `open`이면 밑뚜껑은 열려 있다.
    fn world(who: &[usize], n: usize, y: f32) -> World {
        let mut w = World::new(Level::of(Place::Crystal));
        w.drain = false;
        let camp = w.level.floor_mut().camps.iter().position(|c| (SPANS[GLASS][0]..SPANS[GLASS][1]).contains(&c.x) && c.y == y && (y == 0.0 || side(*c) == n));
        w.level.floor_mut().camp = camp;
        if y > 0.0 {
            w.level.switches.iter_mut().filter(|s| LIDS.iter().any(|l| l[0] == s.group)).for_each(|s| s.on_until = u32::MAX);
        }
        who.iter().for_each(|&i| w.join(i));
        w.step([IDLE; 2]);
        w
    }

    fn put(w: &mut World, i: usize, feet: Vec3) {
        w.players[i].as_mut().unwrap().seat(feet + Vec3::Y * RADIUS, Vec3::X);
    }

    /// 배울 수 있는 것을 모두 배우고 어느 단에서 뛰고 날고 차올라도, 거울을 만지지 않고는 닫힌 뚜껑을 넘지 못한다.
    #[test]
    fn nobody_passes_a_shut_lid() {
        for (i, seed) in (0..2).flat_map(|i| (0..24u32).map(move |s| (i, s))) {
            let [y, limit]: [f32; 2] = [[0.0, LEDGE - 0.7], [LEDGE, 35.3], [PERCH, 35.3]][seed as usize % 3];
            let mut w = world(&[i], seed as usize / 3 % 2, y);
            w.party.skills = [Skill::Wind, Skill::Water, Skill::Earth, Skill::Fire, Skill::WallKick, Skill::DoubleJump, Skill::Beast, Skill::Hook, Skill::Dash, Skill::Pound].into();
            w.party.wares.push(Ware::Boots);
            let mut dice = seed * 7919 + i as u32 * 31 + 1;
            let mut roll = |n: u32| { dice ^= dice << 13; dice ^= dice >> 17; dice ^= dice << 5; dice % n };
            let mut input = IDLE;
            for t in 0..60 * 40 {
                let p = w.players[i].as_ref().unwrap();
                if t % 14 == 0 {
                    // 뚜껑이 있는 바깥 갱으로 더 자주 가서 벽을 찬다.
                    let to = spot(side(p.pos), [15.5, 15.5, 6.0, 1.0][roll(4) as usize], 0.0, roll(9) as f32 - 4.0);
                    let pick = [Element::Wind, Element::Earth, Element::Water, Element::Fire][roll(4) as usize];
                    input = Input { jump: roll(3) > 0, dash: roll(5) == 0, special: roll(3) == 0, spell: roll(4) == 0, other: roll(4) == 0, pick: Some(pick), ..Bot::new(&w, i, p).walk(to) };
                }
                if t % 14 > 7 && p.wall.is_some() { input = Bot::new(&w, i, p).climb([-1.0, 1.0][side(p.pos)]) }
                let near = light::of(&w, GLASS).1.iter().any(|l| within(l, p.pos));
                w.step([Input { special: input.special && !near, ..input }; 2]);
                if w.room() != Some(GLASS) {
                    break;
                }
                // 유리 곁의 빈 데는 윗바닥까지 트여 있고, 바깥 갱은 뚜껑에서 막힌다.
                let at = w.players[i].as_ref().unwrap().pos;
                let (high, shaft) = (at.y, (at.x - spot(0, 0.0, 0.0, 0.0).x).abs() > 12.8);
                assert!(high < if shaft { SHUT[usize::from(y > 0.0)] + 0.6 + RADIUS } else { limit } && !LIDS.iter().any(|l| w.level.group_on(l[usize::from(y > 0.0)], w.tick)), "{i} {seed} {high}");
            }
        }
    }

    /// 언제 나가고 들어와도 남은 사람이 끝낸다. 들어온 사람도 함께 나간다.
    #[test]
    fn leaving_midway_never_stops_the_climb() {
        for (gone, cut) in (0..2).flat_map(|g| (1..14).map(move |c| (g, c * 115))) {
            let mut w = world(&[0, 1], 0, 0.0);
            for t in 0.. {
                if t == cut { w.leave(gone) }
                if t == cut + 240 { w.join(gone) }
                w.step([w.bot(0), w.bot(1)]);
                if w.room() != Some(GLASS) { break }
                assert!(t < 60 * 90, "{gone} {cut} {:?}", w.players.iter().flatten().map(|p| p.pos - spot(0, 0.0, 0.0, 0.0)).collect::<Vec<_>>());
            }
        }
    }

    /// 거듭 나갔다 들어와도 막히지 않는다.
    #[test]
    fn coming_and_going_never_stops_the_climb() {
        for (gone, every, late) in (0..2).flat_map(|g| [230, 370, 610].map(|e| (g, e))).flat_map(|(g, e)| (0..5).map(move |k| (g, e, e * k / 5))) {
            let mut w = world(&[0, 1], 0, 0.0);
            for t in 1.. {
                if (t + late) % every == 0 { if w.players[gone].is_some() { w.leave(gone) } else { w.join(gone) } }
                w.step([w.bot(0), w.bot(1)]);
                if w.room() != Some(GLASS) { break }
                if std::env::var("SEE").is_ok() && t % 30 == 0 { println!("{t} {:?} {:?}", w.players.iter().map(|p| p.as_ref().map(|p| (p.pos - spot(0, 0.0, 0.0, 0.0), p.held.special, p.ground.is_some()))).collect::<Vec<_>>(), light::of(&w, GLASS).1.iter().map(|l| (l.angle.to_degrees() as i32, l.lit, l.ice.is_some())).collect::<Vec<_>>()); }
                assert!(t < 60 * 90, "{gone} {every} {late}");
            }
        }
    }

    /// 짝이 거울을 돌려놓지 않고 먼저 올라가 버려도, 유리 곁에 서면 길이 놓이고 걸어서 오른다.
    #[test]
    fn whoever_is_left_below_gets_a_road() {
        for i in 0..2 {
            let mut w = world(&[0, 1], 0, LEDGE);
            put(&mut w, 1 - i, spot(1, 16.0, PERCH, 0.0));
            put(&mut w, i, spot(0, 3.0, LEDGE, 0.5));
            for t in 0..600 {
                let p = w.players[i].as_ref().unwrap();
                let input = if t < 5 { IDLE } else { bot(&Bot::new(&w, i, p)) };
                w.step(if i == 0 { [input, IDLE] } else { [IDLE, input] });
            }
            assert!(w.players[i].as_ref().unwrap().pos.y > PERCH && w.falls == 0, "{i} {}", w.players[i].as_ref().unwrap().pos);
        }
    }

    /// 길의 끝에서 손을 뻗어도 거울은 단에 올라선 뒤에야 잡힌다. 제 발밑을 깨지 않는다.
    #[test]
    fn the_far_mirror_is_not_taken_from_the_ice() {
        let mut w = world(&[0], 0, LEDGE);
        let first = light::of(&w, GLASS).0;
        let mut lamp = w.level.floor_mut().crystal.lamps[first + 3].clone();
        lamp.keep(&mut w.level, 0);
        w.level.floor_mut().crystal.lamps[first + 3] = lamp;
        put(&mut w, 0, spot(0, 12.2, PERCH - 0.4, lane(1)));
        (0..40).for_each(|t| { w.step([Input { special: t % 2 == 0, stick: glam::Vec2::X, ..IDLE }, IDLE]); assert!(light::of(&w, GLASS).1[3].ice.is_some()); });
    }
}
