//! 매달려 구르는 방과 덩굴 매기. 1P가 바닥을 내려찍으면 찍은 쪽으로 구르고, 구르는 동안 2P가 덩굴로 고리를 매면 가까운 톱니에 걸린다.
//!
//! 네모난 통은 90도마다 똑같이 생겼다. 그래서 통이 어디로 이어지는지는 90도로 나눈 나머지만 보면 된다. 30도면 바닥의 동쪽 끝이, 60도면 서쪽 끝이 들려 비탈이 된다.
//! 한 면이 트인 통은 그 면이 밑으로 가면 속에 든 사람을 쏟는다.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_6, PI, TAU};

use glam::{Quat, Vec3};

use crate::level::{Hook, Level, Look, Switch, SwitchKind};
use crate::rooms::bell;
use crate::rpg::{Event, Skill};
use crate::turn::Motion;
use crate::works::Deed;
use crate::{Player, RADIUS, World};

/// 앞마당의 방에서 굴대에서 안벽까지. 벽의 두께와 둥근 살은 이 크기를 따라 커지고 작아진다.
pub const HALF: f32 = 10.0;
/// 굴대에서 잰 방의 북쪽과 남쪽 끝. 남쪽은 트여 있다.
pub const DEEP: [f32; 2] = [-4.0, 2.0];
/// 모서리와 둥근 살이 도는 반지름은 안벽까지의 이만큼이다.
pub const SWEEP: f32 = 1.56;
/// 고리는 네 모서리의 남쪽 가장자리에 하나씩 걸린다. 안벽에서 이만큼 안쪽이다.
const RING: Vec3 = Vec3::new(0.7, 0.7, 1.2);
/// 네 칸짜리 방의 고리가 걸린 십자의 팔: 굴대에서 고리까지. 팔은 두 쪽으로 이만큼씩 두껍다.
const ARM: f32 = 8.0;
pub const SLAB: f32 = 0.25;
/// 통은 양쪽으로 두 바퀴까지 적을 수 있고, 반 바퀴를 넘으면 똑같이 생긴 자리로 되감는다.
const SPAN: f32 = 2.0 * TAU;
/// 틱마다 붙는 빠르기와 가장 빠른 틱의 각도(라디안). 큰 방은 모서리가 한 틱에 0.2m를 넘지 않게 천천히 돈다.
const PULL: f32 = 0.0004;
const MOST: f32 = 0.013;
/// 혼자면 첫 톱니에 저절로 걸려 이만큼 쉰다.
pub const REST: u32 = 480;
/// 날아다니는 2P는 이보다 빠르게 떨어지면 내려찍은 것과 같다. 이보다 살살 떨어지면 방이 조금 흔들려, 더 세게 떨어지면 될 것을 알린다.
pub(crate) const THUD: f32 = 16.0;
pub(crate) const TAP: f32 = 7.0;
/// 짝이 위아래로 이만큼 넘게 떨어져 있으면 혼자인 것과 같다.
const FAR: f32 = 7.0;
/// 살살 밟혔을 때 붙는 빠르기. 2도쯤 기울었다가 돌아온다.
const NUDGE: f32 = 0.0065;
/// 무거운 방은 이 틱 안에 둘이 함께 밟아야 구른다.
pub const TOGETHER: u32 = 90;

/// 가장 빨리 구를 때 화면이 함께 기우는 각도(라디안)
const TILT: f32 = 0.07;

/// 심장의 소리와 빛: 내려찍음, 톱니에 걸려 길이 남, 도로 풀림, 살살 밟혀 삐걱거림, 엉뚱한 톱니에 걸림.
pub const SLAM: u8 = 0;
pub const CATCH: u8 = 1;
pub const LOOSE: u8 = 2;
pub const CREAK: u8 = 3;
pub const SNAG: u8 = 4;
/// 우물의 도개교 하나가 바닥에 떨어졌다.
pub const DROPPED: u8 = 5;

/// 방이 무엇을 하면 `Hang::group`이 켜지는지.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    /// 톱니에 건다. 윗길이 있는 방은 서쪽이 들려야 하고, `both`면 양쪽 톱니에 한 번씩 걸어야 한다.
    Catch { both: bool },
    /// 트인 면이 밑으로 간다.
    Pour,
    /// 십자로 나뉜 네 칸짜리 방. 양쪽 톱니에 한 번씩 걸면 켜지지만, 굳지 않고 언제까지나 구른다.
    Wheel,
    /// 속을 쏟기는 같지만, 둘이 함께 찍어야 구른다. 혼자면 한 번으로 된다.
    Heavy,
}

impl Kind {
    /// 덩굴로 톱니에 거는 방인지.
    pub fn toothed(self) -> bool {
        matches!(self, Kind::Catch { .. } | Kind::Wheel)
    }
}

/// 매달 방 하나.
pub struct Hang {
    /// 굴대와, 거기서 안벽까지.
    pub at: Vec3,
    pub half: f32,
    pub kind: Kind,
    /// 처음에 바닥, 동쪽, 천장, 서쪽인 면 가운데 트인 것.
    pub open: Option<usize>,
    pub group: usize,
    /// 비탈의 끝과 이어진 윗길. 여기에 서면 방이 그대로 굳는다.
    pub ledge: Option<[Vec3; 2]>,
    /// 통이 지나지 않는 바닥.
    pub refuge: Vec3,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Hold {
    /// 바닥이 반듯해질 때까지 구른다.
    Free,
    /// 이 틱까지, 또는 덩굴이 매여 있는 동안 톱니에 걸려 있다.
    Tooth(u32),
    /// 할 일을 다 해 빗장이 걸렸다. 뒤에 남은 사람을 위해 다시는 구르지 않는다.
    Pawl,
}

#[derive(Clone, Debug)]
pub struct Cradle {
    pub set: usize,
    pub at: Vec3,
    pub half: f32,
    pub kind: Kind,
    pub open: Option<usize>,
    pub group: usize,
    /// 첫 고리의 번호와 수. 네 모서리에 하나씩이거나 없다.
    ring: usize,
    count: usize,
    /// 서쪽과 동쪽이 들린 톱니에 걸리거나 속을 쏟으면 켜지는 스위치.
    pub lamps: [Option<usize>; 2],
    ledge: Option<[Vec3; 2]>,
    /// 지금 각도와 틱마다 도는 각도와 갈 각도.
    pub angle: f32,
    pub speed: f32,
    goal: f32,
    way: f32,
    hold: Hold,
    /// 누가 찍어서 구르는 중인지. 저절로 구를 때는 매어도 걸리지 않는다.
    struck: bool,
    /// 둘이 저마다 마지막으로 찍은 틱.
    pub hits: [Option<u32>; 2],
    /// 짝이 쉬고 있어 혼자인 것처럼 거든다.
    pub(crate) help: bool,
}

impl Cradle {
    fn value(&self) -> f32 {
        // 값이 반이면 한 바퀴를 돈 자리라 지은 그대로다.
        0.5 + self.angle / SPAN
    }

    /// 톱니에 걸려 멈춰 있는지.
    pub fn caught(&self) -> bool {
        self.hold != Hold::Free && self.speed == 0.0 && self.angle == self.goal && !self.pours()
    }

    /// 서쪽 끝이 들린 톱니인지.
    pub fn westward(&self) -> bool {
        self.angle.rem_euclid(FRAC_PI_2) > FRAC_PI_2 / 2.0
    }

    pub fn pawled(&self) -> bool {
        self.hold == Hold::Pawl
    }

    /// 트인 면이 밑을 향한 정도. 1이면 곧장 밑이다.
    pub fn down(&self) -> f32 {
        self.open.map_or(-1.0, |face| (self.angle + face as f32 * FRAC_PI_2).cos())
    }

    /// 지금 켜질 두 등. `caught`는 톱니에 걸려 멈췄는지다.
    fn lights(&self, caught: bool) -> [bool; 2] {
        match self.kind {
            Kind::Wheel => [caught && self.westward(), caught && !self.westward()],
            Kind::Catch { both } => [caught && (self.westward() || !both && self.ledge.is_none()), both && caught && !self.westward()],
            _ => [self.pours(), false],
        }
    }

    /// 트인 면이 밑으로 가서 속을 쏟았는지.
    fn pours(&self) -> bool {
        self.down() > 0.8
    }

    fn most(&self) -> f32 {
        MOST.min(0.2 / (self.half * SWEEP))
    }

    /// 네모난 방의 속인지.
    pub fn holds(&self, at: Vec3) -> bool {
        let off = at - self.at;
        off.x.abs().max(off.y.abs()) < self.half * 1.2 && (DEEP[0]..DEEP[1] + RADIUS).contains(&off.z)
    }

    pub fn rings(&self) -> std::ops::Range<usize> {
        self.ring..self.ring + self.count
    }

    fn hung(&self, n: usize) -> Vec3 {
        let corner = Vec3::new([-1.0, 1.0][n & 1], [-1.0, 1.0][n >> 1], 1.0);
        // 큰 방의 귀퉁이는 던져서 닿지 않아, 네 칸을 나눈 십자의 팔에 건다. 팔에 가리지 않게 그 앞마구리에 달린다.
        let spot = if self.kind == Kind::Wheel { Quat::from_rotation_z(n as f32 * FRAC_PI_2) * Vec3::X * ARM + Vec3::Z * (DEEP[1] + 0.2) } else { Vec3::new(self.half - RING.x, self.half - RING.y, RING.z) * corner };
        self.at + Quat::from_rotation_z(self.angle) * spot
    }

    /// 덩굴의 끝이 매인 고리.
    fn tied(&self, tip: Vec3) -> Option<usize> {
        (0..self.count).find(|&n| self.hung(n).distance(tip) < 0.05)
    }
}

/// `a`에서 가장 가까운 톱니. `toward`가 있으면 그쪽으로 다음 톱니다.
fn tooth(a: f32, toward: Option<f32>) -> f32 {
    let teeth = (-9..9).flat_map(|q| [1.0, 2.0].map(|n| q as f32 * FRAC_PI_2 + n * FRAC_PI_6));
    teeth.filter(|t| toward.is_none_or(|way| (t - a) * way > 0.05)).min_by(|s, t| (s - a).abs().total_cmp(&(t - a).abs())).expect("톱니는 어디에나 있다")
}

/// `way` 쪽으로 다음에 바닥이 반듯해지는 각도.
fn flat(a: f32, way: f32) -> f32 {
    ((a * way / FRAC_PI_2 + 0.03).floor() + 1.0) * FRAC_PI_2 * way
}

pub(crate) fn hang(l: &mut Level, hang: Hang) {
    let v = Vec3::new;
    let Hang { at, half, kind, open, group, ledge, refuge } = hang;
    let (out, wide, round) = (half * 1.1, half * 0.72, half * 1.36);
    let [north, south] = DEEP;
    // 면마다 벽 하나와, 네 모서리가 원 안에 들게 그 등을 채운 둥근 탑의 살.
    let faces = [
        [(v(-out, -out, north), v(out, -half, south)), (v(-wide, -round, north), v(wide, -out, south))],
        [(v(half, -half, north), v(out, half, south)), (v(out, -wide, north), v(round, wide, south))],
        [(v(-out, half, north), v(out, out, south)), (v(-wide, out, north), v(wide, round, south))],
        [(v(-out, -half, north), v(-half, half, south)), (v(-round, -wide, north), v(-out, wide, south))],
    ];
    let back = (v(-out, -out, north - 1.0), v(out, out, north));
    let cross = [(v(-half, -SLAB, north), v(half, SLAB, south)), (v(-SLAB, -half, north), v(SLAB, half, south))];
    let cross = cross.into_iter().take(if kind == Kind::Wheel { 2 } else { 0 });
    let solid = faces.into_iter().enumerate().filter(|(n, _)| open != Some(*n)).flat_map(|f| f.1).chain([back]).chain(cross);
    let blocks: Vec<usize> = solid.map(|(from, to)| l.wall(at + from, at + to, Look::Stage)).collect();
    let set = l.turning(&blocks, Motion::Turn { at, axis: Vec3::Z, angle: SPAN }, refuge);
    let count = if kind.toothed() { 4 } else { 0 };
    let lamp = |l: &mut Level, x: f32| {
        l.switches.push(Switch { kind: SwitchKind::Landing, ..bell(group, at + v(x, -half, 0.0), None) });
        Some(l.switches.len() - 1)
    };
    let lamps = [lamp(l, 0.0), if kind == (Kind::Catch { both: true }) || kind == Kind::Wheel { lamp(l, 1.0) } else { None }];
    let cradle = Cradle { set, at, half, kind, open, group, ring: l.anchors.len(), count, lamps, ledge, angle: 0.0, speed: 0.0, goal: 0.0, way: 1.0, hold: Hold::Free, struck: false, hits: [None; 2], help: false };
    l.floor_mut().sets[set].value = cradle.value();
    l.floor_mut().sets[set].was = cradle.value();
    (0..count).for_each(|n| l.anchors.push(Hook { pos: cradle.hung(n), group: None }));
    l.floor_mut().heart.cradles.push(cradle);
}

/// `n`번 방을 서쪽이 들린 톱니에 물려 굳은 채로 놓는다. 이미 푼 방을 이정표에서 되살릴 때 쓴다.
#[cfg(test)]
pub(crate) fn catch(l: &mut Level, n: usize) {
    let c = &mut l.floor_mut().heart.cradles[n];
    (c.angle, c.goal, c.hold) = (-FRAC_PI_6, -FRAC_PI_6, Hold::Pawl);
    let c = c.clone();
    l.settle(c.set, c.value());
    c.rings().enumerate().for_each(|(i, r)| l.anchors[r].pos = c.hung(i));
    c.lamps.into_iter().flatten().for_each(|s| l.switches[s].on_until = u32::MAX);
}

/// `n`번 방이, 들어설 때는 아직 돌고 있다. 두 번 더 구르고 멎는다.
pub(super) fn wind(l: &mut Level, n: usize) {
    let floor = l.floor_mut();
    let c = &mut floor.heart.cradles[n];
    c.angle = -PI;
    let set = &mut floor.sets[c.set];
    (set.value, set.was) = (c.value(), c.value());
}

pub(crate) fn step(w: &mut World) {
    let mut bank = [0.0f32; 2];
    for n in 0..w.level.floor_mut().heart.cradles.len() {
        let mut c = w.level.floor_mut().heart.cradles[n].clone();
        roll(w, &mut c);
        // 방이 구르는 동안에는 화면도 같은 쪽으로 조금 기운다. 차분한 화면에서는 카메라가 무시한다.
        for (bank, p) in bank.iter_mut().zip(&w.players) {
            let tilt = if p.as_ref().is_some_and(|p| p.pos.distance(c.at) < 2.0 * c.half) { c.speed / c.most() * TILT } else { 0.0 };
            if tilt.abs() > bank.abs() {
                *bank = tilt;
            }
        }
        w.level.floor_mut().heart.cradles[n] = c;
    }
    w.level.floor_mut().bank = bank;
}

fn roll(w: &mut World, c: &mut Cradle) {
    let tick = w.tick;
    let roped = w.level.floor_mut().spells.vine.as_ref().filter(|v| v.until > tick).and_then(|v| c.tied(v.tip));
    let on = w.level.group_on(c.group, tick);
    if c.hold != Hold::Pawl && on && c.kind != Kind::Wheel {
        let above = |p: &Player| c.ledge.is_some_and(|[low, high]| p.active() && p.ground.is_some() && p.pos.cmpge(low).all() && p.pos.cmple(high).all());
        if let Some(face) = c.open {
            // 트인 면이 밑으로 가는 가까운 자리.
            let base = -(face as f32) * FRAC_PI_2;
            (c.hold, c.goal) = (Hold::Pawl, base + ((c.angle - base) / TAU).round() * TAU);
        } else if c.ledge.is_none() {
            // 기운 바닥이 곧 내려가는 길이라 그대로 굳는다.
            (c.hold, c.goal) = (Hold::Pawl, tooth(c.angle, None));
            if let Some(vine) = w.level.floor_mut().spells.vine.as_mut().filter(|_| roped.is_some()) {
                vine.until = tick;
            }
        } else if w.players.iter().flatten().any(above) {
            // 서쪽이 들린 두 자리 가운데 가까운 쪽.
            (c.hold, c.goal) = (Hold::Pawl, (c.angle / FRAC_PI_2 - 2.0 / 3.0).round() * FRAC_PI_2 + 2.0 * FRAC_PI_6);
        }
    }
    match c.hold {
        Hold::Free if roped.is_some() && c.struck && c.angle != c.goal => {
            // 다 굴러갈 즈음에 매면 다음 톱니로 넘어가지 않고 조금 되돌아온다.
            c.goal = tooth(c.angle + c.way * if (c.goal - c.angle).abs() < 0.2 { -0.05 } else { 0.02 }, None);
            c.hold = Hold::Tooth(0);
        }
        Hold::Tooth(until) if roped.is_none() && until <= tick && c.angle == c.goal => {
            (c.hold, c.struck) = (Hold::Free, true);
            c.goal = flat(c.angle, c.way);
            w.notify(Event::Cue(LOOSE), c.at);
        }
        // 쏟기 전에 모두 나갔으면 트인 면을 문간으로 돌려, 밖에 남은 사람이 들어올 수 있게 한다.
        Hold::Free if c.open.is_some() && c.angle == c.goal && c.goal != 0.0 && !w.players.iter().flatten().any(|p| p.active() && c.holds(p.pos)) => c.goal = 0.0,
        _ => {}
    }
    let off = c.goal - c.angle;
    if off != 0.0 || c.speed != 0.0 {
        let want = off.signum() * (2.0 * PULL * off.abs()).sqrt().min(c.most());
        c.speed += (want - c.speed).clamp(-PULL * 2.0, PULL * 2.0);
        let there = off.abs() < 0.0012 && c.speed.abs() < 0.0025;
        let next = if there { c.goal } else { c.angle + c.speed };
        if w.turn(c.set, 0.5 + next / SPAN) {
            c.angle = next;
            if there {
                c.speed = 0.0;
                if c.hold != Hold::Free && c.struck {
                    // 새로 켤 등이 없는 톱니면 둔한 쇳소리만 나고 불티도 어둡다.
                    let new = c.kind == Kind::Wheel || c.lights(c.caught()).into_iter().zip(c.lamps).any(|(lit, lamp)| lit && lamp.is_some_and(|s| w.level.switches[s].on_until == 0));
                    w.notify(Event::Cue(if new { CATCH } else { SNAG }), roped.map_or(c.at, |n| c.hung(n)));
                }
                c.struck = false;
            }
        } else {
            // 누가 끼면 멈췄다가 비키는 대로 다시 구른다.
            c.speed = 0.0;
        }
    }
    // 놀이를 멈추지 않고 창살을 비추려면 모두 땅에 서 있어야 한다. 그래도 2초 넘게 기다리지는 않는다.
    let steady = w.players.iter().flatten().all(|p| !p.active() || p.ground.is_some()) || tick.is_multiple_of(128);
    let done = c.lights(c.caught() && steady);
    for lamp in done.into_iter().zip(c.lamps).filter_map(|(done, lamp)| lamp.filter(|_| done)) {
        w.level.switches[lamp].on_until = u32::MAX;
    }
    if c.angle.abs() > PI + 0.01 {
        // 한 바퀴를 되감아도 모든 것이 제자리다.
        let back = TAU * c.angle.signum();
        (c.angle, c.goal) = (c.angle - back, c.goal - back);
        let set = &mut w.level.floor_mut().sets[c.set];
        (set.value, set.was) = (set.value - back / SPAN, set.was - back / SPAN);
    }
    for (i, r) in c.rings().enumerate() {
        w.level.anchors[r].pos = c.hung(i);
        if roped == Some(i) && let Some(vine) = &mut w.level.floor_mut().spells.vine {
            vine.tip = c.hung(i);
        }
    }
}

/// `i`번이 방 안의 바닥을 밟았다. 세게 밟으면 구르고, 살살 밟으면 삐걱거린다.
pub(crate) fn deed(w: &mut World, i: usize, deed: Deed) {
    let force = match deed {
        Deed::Pound => THUD,
        // 1P에게는 내려찍기가 있으므로 뛰어내린 것으로는 굴리지 않는다.
        Deed::Land(speed) if i == 1 => speed,
        _ => 0.0,
    };
    let Some(p) = w.players[i].as_ref().filter(|_| force > TAP) else { return };
    let (pos, tick) = (p.pos, w.tick);
    let floor = w.level.floor.as_ref().expect("층 안이다");
    let on = |c: &Cradle| floor.sets[c.set].blocks.iter().any(|b| w.level.blocks[b.0].holds(pos));
    let Some(n) = floor.heart.cradles.iter().position(on) else { return };
    let near = |p: &Player| (p.pos.y - pos.y).abs() < FAR;
    // 층층이 오르는 방에서는 먼저 올라가 버린 짝이 덩굴을 매 줄 수 없다.
    let alone = w.solo() || floor.heart.cradles[n].help || floor.heart.cradles[n].kind == Kind::Wheel && !w.players[1 - i].as_ref().is_some_and(near);
    // 덩굴을 매 줄 사람이 곁에 없거나 아직 덩굴을 모르면 다음 톱니에 저절로 걸린다.
    let auto = alone || !w.can(Skill::Earth);
    let c = &mut w.level.floor_mut().heart.cradles[n];
    if c.hold == Hold::Pawl {
        return;
    }
    let way = if pos.x > c.at.x { -1.0 } else { 1.0 };
    let heavy = c.kind == Kind::Heavy;
    // 속을 쏟는 방은 누가 밟아도 구른다. 덩굴로 붙들어야 하는 방에서는 매 줄 2P가 다리에 있어야 한다.
    let hard = force >= THUD && (deed == Deed::Pound || alone || !c.kind.toothed());
    if hard {
        c.hits[i] = Some(tick);
    }
    let ready = !heavy || alone || c.hits.iter().all(|h| h.is_some_and(|h| tick - h < TOGETHER));
    if !hard || !ready {
        if c.speed == 0.0 && !c.caught() {
            c.speed = way * NUDGE;
        }
        return w.notify(Event::Cue(if hard { SLAM } else { CREAK }), pos - Vec3::Y * RADIUS);
    }
    (c.way, c.struck, c.hits) = (way, true, [None; 2]);
    (c.goal, c.hold) = match c.kind {
        kind if kind.toothed() && auto => (tooth(c.angle, Some(way)), Hold::Tooth(tick + REST + 90)),
        _ => (flat(c.angle, way), Hold::Free),
    };
    let (rings, at, hub) = (c.rings(), pos - Vec3::Y * RADIUS, c.at);
    let tied: Vec<Vec3> = w.level.anchors[rings].iter().map(|a| a.pos).collect();
    // 매인 채로 찍으면 덩굴이 끊어진다. 그래서 아무도 덩굴이 시들기를 기다리지 않고, 미리 매어 두는 것으로는 걸리지 않는다.
    if let Some(vine) = w.level.floor_mut().spells.vine.as_mut().filter(|v| v.until > tick && tied.iter().any(|r| r.distance(v.tip) < 0.05)) {
        vine.until = tick;
    }
    w.notify(Event::Cue(SLAM), at);
    // 정말 굴러가기 시작할 때만 방이 통째로 먼지를 떨어, 헛찍은 것과 다르다.
    w.notify(Event::Cue(LOOSE), hub);
}
