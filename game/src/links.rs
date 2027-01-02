//! 스위치와 그것이 움직이는 것을 말없이 잇는 빛. 규칙은 켜진 때를 남기지 않으므로 그리는 쪽이 틱마다 지켜본다.

use glam::{Quat, Vec3, Vec4};
use sim::World;
use sim::castle::Place;
use sim::heart::drum;
use sim::heart::layout::{LADLE, SPIN};
use sim::level::{Gate, Look, Switch, SwitchKind};
use std::f32::consts::{PI, TAU};

use crate::{crystal, devices, fx};
use crate::models::{group_color, random};
use crate::render::{Instance, SPRITE};
use crate::fx::{Bulk, Style};

/// 불씨가 목표에 닿기까지와, 닿은 빛까지 모두 스러지기까지의 틱.
const REACH: f32 = 40.0;
const LIFE: f32 = 84.0;
/// 이보다 먼 것은 화면에 함께 들지 않는다.
const FAR: f32 = 70.0;

/// 스위치마다 켜져 있는지와 마지막으로 바뀐 때.
#[derive(Default)]
pub struct Links {
    clock: u32,
    tick: u32,
    seen: Vec<(bool, Option<u32>)>,
    gates: Vec<Swing>,
}

/// 문 하나가 움직여 온 것. 규칙은 열린 정도만 남긴다.
struct Swing {
    t: f32,
    /// 지금 쪽으로 움직이기 시작했을 때의 열린 정도와, 그때 그려 둔 정도.
    from: [f32; 2],
    opens: bool,
    /// 마지막으로 멎은 때와 자리.
    stop: Option<(u32, Stop)>,
}

impl Swing {
    fn new(t: f32) -> Self {
        Self { t, from: [t, t], opens: true, stop: None }
    }

    /// 그릴 만큼 열린 정도와, 이번에 갈 길을 지나온 정도. 열릴 때는 버티다가 점점 빨라진다.
    /// 닫힐 때는 규칙대로 가서 보이지 않는 문에 막히지 않고, 중간에 돌아서도 그 자리에서 이어 간다.
    fn drawn(&self) -> (f32, f32) {
        let ([from, was], goal) = (self.from, if self.opens { 1.0 } else { 0.0 });
        let p = if from == goal { 1.0 } else { (self.t - from) / (goal - from) };
        (was + (goal - was) * if self.opens { p * p } else { p }, p)
    }

    fn tick(&mut self, t: f32) {
        if t != self.t && (t > self.t) != self.opens {
            self.from = [self.t, self.drawn().0];
            self.opens = !self.opens;
        }
        self.t = t;
    }
}

/// 문이 멎은 자리와, 거기서 먼지가 깔릴 쪽으로 뻗은 반쪽.
type Stop = (Vec3, Vec3);

/// 방금 끝까지 간 문이 부딪친 자리. 한 틱에는 조금만 움직이므로 되살린 기록이 옮겨 놓은 문은 세지 않는다.
/// 꽃잎이나 층이 따로 그리는 것은 쿵 하고 멎지 않는다.
pub fn stopped(world: &World, gate: &Gate, before: f32) -> Option<Stop> {
    let b = &world.level.blocks[gate.block];
    let heavy = matches!(b.look, Look::Gate(_) | Look::Barrier) && !crystal::is_petal(world, gate.block, gate.group);
    if !heavy || before == gate.t || (before - gate.t).abs() > 0.1 || gate.t > 0.0 && gate.t < 1.0 {
        return None;
    }
    let way = (gate.open - gate.closed).normalize_or_zero();
    let (x, z, foot) = (b.rot * Vec3::X * b.half.x, b.rot * Vec3::Z * b.half.z, Vec3::Y * b.half.y);
    if world.place() == Place::Roof {
        // 올라와 걸리거나 넘어가 닿는 끝에서 먼지가 난다.
        return (gate.t == 1.0 && gate.group < sim::roof::gutter::WIND).then_some((gate.open + x, z));
    }
    if way.y.abs() > 0.5 {
        // 땅으로 꺼지는 문은 문턱에서, 솟는 문은 천장에서 먼지가 난다.
        let up = way.y > 0.0 && gate.t == 1.0;
        return Some((gate.closed + if up { foot } else { -foot }, if b.half.x > b.half.z { x } else { z }));
    }
    let (rest, way) = if gate.t == 1.0 { (gate.open, way) } else { (gate.closed, -way) };
    let reach = |way: Vec3| x.dot(way).abs() + z.dot(way).abs();
    let across = way.cross(Vec3::Y);
    Some((rest + way * reach(way) - foot, across * reach(across)))
}

/// 곧 꺼질 불빛의 세기. 마지막 80틱 동안 숨 쉬듯 깜박여 서두르게 한다. 잠깐만 켜지는 것은 늘 깜박이게 되므로 그대로 둔다.
pub fn waning(world: &World, s: &Switch, time: f32) -> f32 {
    let left = s.on_until.saturating_sub(world.tick);
    if s.hold.is_some_and(|hold| hold > 160) && (1..80).contains(&left) { 0.35 + 0.65 * (time * 6.0).sin().abs() } else { 1.0 }
}

impl Links {
    /// 규칙이 멈춘 연출에서도 부른다. 층이 바뀌거나 되돌아가면 지금 모습에서 새로 시작한다.
    pub fn tick(&mut self, world: &World) {
        self.clock += 1;
        let now = |s: &Switch| s.on_until >= world.tick.max(1);
        let switches = &world.level.switches;
        if self.seen.len() != switches.len() || world.tick < self.tick {
            self.seen = switches.iter().map(|s| (now(s), None)).collect();
            self.gates = world.level.gates.iter().map(|g| Swing::new(g.t)).collect();
        }
        self.tick = world.tick;
        for (s, seen) in switches.iter().zip(&mut self.seen) {
            if now(s) != seen.0 {
                *seen = (now(s), Some(self.clock));
            }
        }
        for (g, seen) in world.level.gates.iter().zip(&mut self.gates) {
            seen.stop = stopped(world, g, seen.t).map(|stop| (self.clock, stop)).or(seen.stop);
            seen.tick(g.t);
        }
    }

    pub fn clear(&mut self) {
        self.seen.clear();
        self.gates.clear();
    }

    /// 문을 그릴 만큼 열린 정도와, 이번에 갈 길을 지나온 정도. 아직 지켜본 적이 없으면 규칙의 자리에 선 것으로 친다.
    pub fn swing(&self, n: usize, t: f32) -> (f32, f32) {
        self.gates.get(n).map_or((t, 1.0), Swing::drawn)
    }

    /// 켜지거나 꺼진 뒤의 틱.
    pub fn age(&self, n: usize, t: f32) -> Option<f32> {
        self.seen.get(n)?.1.map(|at| (self.clock - at) as f32 + t)
    }

    /// 눌리거나 타오른 정도(0~1). 0.2초에 걸쳐 바뀐다.
    pub fn eased(&self, n: usize, on: bool, t: f32) -> f32 {
        let part = self.age(n, t).map_or(1.0, |age| (age / 12.0).min(1.0));
        if on { part } else { 1.0 - part }
    }

    /// 막 켜진 자리에서 튀는 불티와, 거기서 문과 다리와 고리로 흘러가 닿는 불씨.
    pub fn draw(&self, out: &mut Vec<Instance>, world: &World, t: f32) {
        // 비 갠 마을에서는 번쩍임을 눌러 불티와 먼지만 남긴다.
        let soft = if matches!(world.place(), Place::Roof | Place::Belfry | Place::Glass | Place::Keep | Place::Steeple | Place::Summit) { 0.35 } else { 1.0 };
        for (n, gate) in self.gates.iter().enumerate() {
            if let Some((at, (spot, along))) = &gate.stop {
                let first = out.len();
                fx::thud(out, *spot, *along, 1.3, (self.clock - at) as f32 + t, n as u32 * 53 + 5);
                if soft < 1.0 {
                    // 젖은 마당의 먼지는 어둡고 옅다.
                    out[first..].iter_mut().filter(|i| i.material == SPRITE).for_each(|i| i.color *= Vec4::new(0.3, 0.3, 0.32, 0.5));
                }
            }
        }
        for (n, s) in world.level.switches.iter().enumerate() {
            let Some(age) = self.age(n, t).filter(|&age| age < LIFE) else { continue };
            if !self.seen[n].0 {
                if s.kind.struck() {
                    sim::spots(s, world.solo()).for_each(|at| quench(out, at, age, n as u32 * 31 + 7));
                }
                continue;
            }
            let near = |p: &Vec3| world.players.iter().flatten().map(|b| b.pos.distance(*p)).fold(f32::MAX, f32::min);
            let from = sim::spots(s, world.solo()).min_by(|a, b| near(a).total_cmp(&near(b))).unwrap_or(s.pos);
            let (color, seed) = (group_color(s.group), n as u32 * 31 + 7);
            let goals = aims(world, s.group, from);
            // 닿아서 켜지는 것은 저마다 터지는 모습이 따로 있으니, 움직일 것이 있을 때만 잇는다. 마을의 나가는 자리와 다락의 뭉치에서는 불티가 날 것이 없다.
            let plain = goals.is_empty() || world.place() == Place::Roof && s.group > sim::roof::gutter::HIGH;
            if plain && matches!(s.kind, SwitchKind::Landing | SwitchKind::Wedge | SwitchKind::Orb(_)) {
                continue;
            }
            if s.kind == SwitchKind::Basin {
                // 물은 불티 대신 튀어 오르고, 방울이 둘레로 떨어진다.
                fx::splash(out, from, 2.0, (seed, age / 34.0));
                for i in 0..if age < 34.0 { 12 } else { 0 } {
                    let (p, way) = (age / 34.0, Quat::from_rotation_y((i as f32 + random(seed + i)) * TAU / 12.0) * Vec3::X);
                    fx::sprite(out, from + way * p * (0.8 + 0.8 * random(seed + i + 40)) + Vec3::Y * (2.6 * p - 3.6 * p * p), 0.04 + 0.05 * random(seed + i + 80), (Vec3::ONE, (1.0 - p) * 3.0), (5, random(seed + i), 0.0));
                }
            } else {
                fx::sparks(out, from, age, (16, 5.0), seed);
            }
            if s.kind == SwitchKind::Target && age < 22.0 && !crate::glass::ours(world) {
                // 종을 친 자리에서 울림이 고리로 퍼진다.
                let p = (age / 22.0).max(0.01);
                fx::bulk(out, (Bulk::Orbit, Style::Tint(devices::kindled(color))), from, Quat::IDENTITY, Vec3::splat(2.0 + 3.4 * p.sqrt()), 1.0, (seed, p));
                fx::sprite(out, from, 1.6 + 4.0 * p.sqrt(), (devices::kindled(color), 1.0 - p), (8, 0.0, 0.0));
            }
            if age < 26.0 {
                fx::sprite(out, from, 3.6 * soft, (color, soft * (1.0 - age / 26.0)), (0, 0.0, 0.0));
            }
            if s.kind == SwitchKind::Plate {
                for i in 0..if age < 44.0 { 9 } else { 0 } {
                    // 꺼진 판의 둘레로 눌린 먼지가 밀려난다.
                    let p = age / 44.0;
                    let way = Quat::from_rotation_y((i as f32 + random(seed + i)) * TAU / 9.0) * Vec3::X;
                    fx::puff(out, from + way * (1.25 + 0.7 * p.sqrt()) + Vec3::Y * (0.15 + 0.4 * p), 0.8, Vec3::new(0.30, 0.27, 0.24), (seed + i, p));
                }
            }
            // 함께 켜야 할 것이 남았으면 반도 못 가서 꺼진다.
            let whole = world.level.group_on(s.group, world.tick);
            // 마을에서는 눈에 보이는 밧줄이 잇는다.
            for to in goals.into_iter().filter(|_| !matches!(world.place(), Place::Roof | Place::Belfry | Place::Glass | Place::Keep | Place::Steeple | Place::Summit)) {
                stream(out, from, to, age, whole, color, (seed, soft));
            }
        }
    }
}

/// 꺼진 자리에서 그을음이 오르고 식은 불티가 떨어진다. 때를 놓쳤거나 순서가 틀렸음을 안다.
fn quench(out: &mut Vec<Instance>, at: Vec3, age: f32, seed: u32) {
    for i in 0..if age < 44.0 { 4 } else { 0 } {
        let p = age / 44.0;
        let side = Quat::from_rotation_y((i as f32 + random(seed + i)) * TAU / 4.0) * Vec3::X * (0.2 + 0.3 * p);
        fx::puff(out, at + side + Vec3::Y * (0.2 + 1.5 * p * (0.6 + 0.5 * random(seed + i + 9))), 1.1, crate::models::hex(fx::SOOT) * 1.6, (seed + i, p));
    }
    fx::sparks(out, at, age, (7, 1.6), seed);
}

/// 같은 번호로 움직이는 것들의 자리. 한데 모인 것은 하나로 치고 가까운 넷까지만 남긴다.
fn aims(world: &World, group: usize, from: Vec3) -> Vec<Vec3> {
    let level = &world.level;
    let shown = |b: usize| !matches!(level.blocks[b].look, Look::Unseen);
    let mut all: Vec<Vec3> = level.gates.iter().filter(|g| g.group == group && shown(g.block)).map(|g| g.spot()).collect();
    all.extend(level.hooks.iter().filter(|h| h.group == Some(group)).map(|h| h.pos));
    all.extend(level.anchors.iter().filter(|a| a.group == Some(group)).map(|a| a.pos));
    if let Some(floor) = &level.floor {
        all.extend(floor.winds.iter().filter(|w| w.group == Some(group)).map(|w| w.pos + Vec3::Y * 0.4));
        all.extend(floor.movers.iter().filter(|m| m.group == Some(group)).map(|m| level.blocks[m.block].center));
        all.extend(floor.passages.iter().filter(|p| p.group == Some(group)).flat_map(|p| p.ends).map(|e| e.0 + Vec3::Y * 2.0));
        all.extend(floor.pools.iter().filter(|p| p.group == Some(group)).map(|p| p.top));
        all.extend(floor.movers.iter().filter(|m| m.arm.as_ref().is_some_and(|a| a.groups.contains(&group))).map(|m| level.blocks[m.block].center));
        // 물길은 갈라지는 곳에서 답하고, 막 깨어난 것은 입에서 분다.
        all.extend(floor.currents.iter().filter(|c| c.turn == Some(group) || c.relay.is_some_and(|r| r.0 == group)).map(|c| c.at(0, c.fork)));
        all.extend(floor.currents.iter().filter(|c| c.wakes == Some(group)).map(|c| c.at(0, 0.0)));
        // 그물은 켠 사람에게서 가장 가까운 자리, 떨어지는 것은 매달린 자리다.
        all.extend(floor.nets.iter().filter(|n| n.group == Some(group)).map(|n| Vec3::new(from.x.clamp(n.low.x, n.high.x), n.top, from.z.clamp(n.low.y, n.high.y))));
        all.extend(floor.drops.iter().filter(|d| d.when.is_some_and(|w| w.0 == group)).map(|d| d.top));
        all.extend(floor.blades.iter().filter(|b| b.lamp.is_some_and(|l| l.from == group || l.until == group)).map(|b| b.from.midpoint(b.to)));
        if floor.place == Place::Heart {
            // 국자와 통째로 구르는 방은 저마다의 규칙으로 돈다.
            all.extend((group == LADLE).then(|| level.anchors[floor.heart.arms.ring].pos));
            all.extend((group == SPIN).then_some(drum::AXIS));
        }
        all.retain(|&p| floor.room(p) == floor.room(from));
    }
    all.retain(|p| p.distance(from) < FAR);
    all.sort_by(|a, b| a.distance(from).total_cmp(&b.distance(from)));
    let mut kept: Vec<Vec3> = vec![];
    for p in all {
        if kept.len() < 4 && kept.iter().all(|k| k.distance(p) > 5.0) {
            kept.push(p);
        }
    }
    kept
}

/// 휘어 날아가며 식는 불씨의 줄기. 닿으면 목표가 달아오르고 먼지를 턴다.
fn stream(out: &mut Vec<Instance>, from: Vec3, to: Vec3, age: f32, whole: bool, color: Vec3, (seed, soft): (u32, f32)) {
    const MOTES: u32 = 64;
    let long = from.distance(to);
    let peak = from.midpoint(to) + Vec3::Y * (0.5 + long * 0.14);
    let at = |p: f32| from.lerp(peak, p).lerp(peak.lerp(to, p), p);
    let goal = if whole { 1.0 } else { 0.42 };
    for i in 0..MOTES {
        let luck = |n: u32| random(seed.wrapping_add(i * 13 + n));
        // 뒤에 오는 것일수록 늦고, 늦은 것은 지나온 길에서 가라앉으며 꺼진다.
        let own = age / REACH - (i as f32 / MOTES as f32).powi(2) * 0.55;
        if own <= 0.0 {
            continue;
        }
        let over = (own - goal).max(0.0) / if whole { 0.35 } else { 0.9 };
        if over >= 1.0 {
            continue;
        }
        let p = own.min(goal);
        // 길을 감아 돌며 흩어지고, 갓 튄 것은 달았다가 스위치의 빛깔로 식는다.
        let turn = Quat::from_rotation_y(luck(0) * TAU + own * 7.0);
        let cool = (i as f32 / MOTES as f32 * 1.4 + over).min(1.0);
        let stray = turn * Vec3::new(0.10 + 0.65 * luck(1), 0.0, 0.0) * (p * PI).sin().max(0.15) + Vec3::Y * ((luck(2) - 0.5) * 0.5 - if whole { 0.0 } else { over * over * 1.6 });
        fx::sprite(out, at(p) + stray, 0.16 + 0.75 * luck(3).powi(3), (Vec3::new(1.0, 0.45, 0.12).lerp(devices::kindled(color), cool), (1.0 - over) * (1.0 - 0.5 * cool)), (1, luck(4), 0.0));
        if i % 8 == 3 {
            // 지나간 자리에 옅은 연기가 남는다.
            fx::puff(out, at(p) + stray * 0.5 + Vec3::Y * over * 0.4, 0.9, Vec3::new(0.16, 0.14, 0.13), (seed + i, over.max(0.35)));
        }
    }
    let head = (age / REACH).min(goal);
    if age < REACH * goal {
        fx::sprite(out, at(head), 1.1 * soft, (Vec3::new(1.0, 0.45, 0.12).lerp(color, 0.4), 0.6), (0, 0.0, 0.0));
    } else if whole {
        let p = (age - REACH) / (LIFE - REACH);
        fx::sprite(out, to, 5.0 * soft, (color, soft * (1.0 - p).powi(2)), (0, 0.0, 0.0));
        fx::sparks(out, to, age - REACH, (18, 5.5), seed + 3);
        for i in 0..5 {
            let way = Quat::from_rotation_y((i as f32 + random(seed + i)) * TAU / 5.0) * Vec3::X;
            fx::puff(out, to + way * (0.5 + 0.9 * p) - Vec3::Y * p * 0.6, 1.1, Vec3::new(0.30, 0.27, 0.24), (seed + i, p));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::level::Level;

    /// 켜진 순간에만 문으로 빛이 흐르고 저절로 사라진다. 이어 하는 판에 이미 켜져 있던 것은 조용하다.
    #[test]
    fn a_struck_switch_reaches_its_gate_once() {
        let mut world = World::new(Level::greybox());
        world.tick = 100;
        let switches = &world.level.switches;
        // 혼자서 제 문을 여는 것 하나와, 처음부터 켜져 있던 다른 것 하나
        let alone = |s: &Switch| s.kind == SwitchKind::Target && switches.iter().filter(|o| o.group == s.group).count() == 1 && world.level.gates.iter().any(|g| g.group == s.group);
        let n = switches.iter().position(alone).unwrap();
        let other = switches.iter().position(|s| s.group != switches[n].group).unwrap();
        world.level.switches[other].on_until = u32::MAX;
        let mut links = Links::default();
        links.tick(&world);
        let drawn = |links: &Links, world: &World| {
            let mut out = vec![];
            links.draw(&mut out, world, 0.5);
            assert!(out.iter().all(|i| i.model.is_finite() && i.color.is_finite()));
            out
        };
        assert!(drawn(&links, &world).is_empty());
        world.level.switches[n].on_until = u32::MAX;
        links.tick(&world);
        assert!(links.eased(n, true, 0.0) < 0.1);
        let s = &world.level.switches[n];
        let goals = aims(&world, s.group, s.pos);
        assert!(!goals.is_empty());
        for age in 1..LIFE as u32 {
            links.tick(&world);
            let out = drawn(&links, &world);
            assert!(!out.is_empty(), "{age}");
            if age as f32 == REACH + 2.0 {
                assert!(goals.iter().all(|&g| out.iter().any(|i| i.model.w_axis.truncate().distance(g) < 0.1)));
            }
        }
        links.tick(&world);
        assert!(drawn(&links, &world).is_empty() && links.eased(n, true, 0.0) == 1.0);
    }

    /// 문은 어느 쪽으로든 제 끝에 닿고, 가다가 돌아서도 그린 자리가 튀지 않는다.
    #[test]
    fn a_gate_turns_back_without_a_jump() {
        let mut gate = Swing::new(0.0);
        let mut go = |ticks: u32, step: f32| {
            for _ in 0..ticks {
                let before = gate.drawn().0;
                gate.tick((gate.t + step / 40.0).clamp(0.0, 1.0));
                assert!((gate.drawn().0 - before) * step >= 0.0 && (gate.drawn().0 - before).abs() < 0.06);
            }
            gate.drawn().0
        };
        let half = go(20, 1.0);
        assert!(half > 0.2 && half < 0.3);
        assert!(go(10, -1.0) < half);
        assert_eq!(go(40, 1.0), 1.0);
        // 닫힐 때는 끝까지 같은 빠르기로 가서 부딪친다.
        assert!((go(30, -1.0) - 0.25).abs() < 1e-3);
        assert_eq!(go(12, -1.0), 0.0);
    }

    const NAMES: [&str; 8] = ["못", "돌릴 물길", "이어달리기", "깨울 물길", "팔", "떨어지는 것", "국자", "구르는 방"];

    /// `places`에서 스위치가 움직이는 것마다 답하는 것이 있는지 보고, 만난 것의 `NAMES`를 돌려준다.
    fn answered(places: &[Place]) -> Vec<&'static str> {
        let mut met = [false; NAMES.len()];
        for &place in places {
            let world = World::new(Level::of(place));
            let floor = world.level.floor.as_ref().unwrap();
            for s in &world.level.switches {
                let (group, heart) = (s.group, place == Place::Heart);
                let moves = [
                    floor.pools.iter().any(|p| p.group == Some(group)),
                    floor.currents.iter().any(|c| c.turn == Some(group)),
                    floor.currents.iter().any(|c| c.relay.is_some_and(|r| r.0 == group)),
                    floor.currents.iter().any(|c| c.wakes == Some(group) && c.at(0, 0.0).distance(s.pos) < FAR),
                    floor.movers.iter().any(|m| m.arm.as_ref().is_some_and(|a| a.groups.contains(&group))),
                    floor.drops.iter().any(|d| d.when.is_some_and(|w| w.0 == group) && d.top.distance(s.pos) < FAR),
                    heart && group == LADLE,
                    heart && group == SPIN,
                ];
                assert!(moves == [false; NAMES.len()] || !aims(&world, group, s.pos).is_empty(), "{place:?} {group}");
                (0..NAMES.len()).for_each(|n| met[n] |= moves[n]);
            }
        }
        NAMES.into_iter().zip(met).filter_map(|(name, met)| met.then_some(name)).collect()
    }

    /// 문이 아닌 것을 움직이는 스위치에도 어느 층에서나 답하는 것이 있다.
    #[test]
    fn everything_a_switch_moves_answers() {
        assert_eq!(answered(&crate::works::FLOORS), ["돌릴 물길", "이어달리기", "깨울 물길"]);
    }

    #[test]
    fn everything_an_old_switch_moves_answers() {
        assert_eq!(answered(&[Place::Hub, Place::Garden, Place::Rooms, Place::Clock, Place::Crystal, Place::Heart, Place::Throne]), NAMES);
    }
}
