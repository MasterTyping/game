//! 빛은 열쇠이거나 길이다. 등의 빛이 손으로 잡아 돌리는 거울에서 꺾여 바닥을 스치듯 뻗고, 눈에 닿으면 열쇠가 되고 얼리면 길이 된다.
//! 언 빛은 뒤로 나아가지 못하므로 등 하나로 두 일을 한꺼번에 할 수는 없다.
//! 빛은 다른 거울에서 한 번 더 꺾인다. 그 거울은 움직이는 발판에 실려 있어도 된다.

use std::f32::consts::{PI, TAU};

use glam::{Quat, Vec3, Vec3Swizzles};

use crate::level::{Block, Level, Look};
use crate::rpg::{Element, Event};
use crate::spell::{Spell, TREMBLE};
use crate::{DT, RADIUS, World};

/// 거울이 도는 빠르기와, 빛을 받는 것 앞에서 늦춰지는 비율, 놓았을 때 저절로 가 붙는 각(라디안).
const TURN: f32 = 60.0f32.to_radians();
const DETENT: f32 = 0.4;
const SETTLE: f32 = 8.0f32.to_radians();
/// 떠다니는 거울에서 스틱이 이만큼 안에 있으면 빛이 그 거울을 쫓는다. 여덟 쪽만 있는 키보드로도 늘 닿는다.
const CHASE: f32 = 26.0f32.to_radians();
/// 거울의 가운데에서 손잡이까지 손이 닿는 거리.
pub const GRIP: f32 = 2.4;
/// 거울에서 꺾인 빛이 닿는 거리. 거울의 몸에서 조금 떨어져 시작한다.
const LONG: f32 = 24.0;
const RIM: f32 = 0.8;
/// 붙박이 거울에서 빛이 한 틱에 뻗는 길이. 달리는 사람보다 조금 느려, 길을 튼 사람이 뒤따르는 빛을 본다.
const FLOW: f32 = 0.18;
/// 바닥에서 빛의 가운데까지의 높이.
pub const SKIM: f32 = 0.6;
/// 언 빛의 두께와 폭의 절반. 두 끝은 단에 조금 걸친다.
pub const ICE: [f32; 2] = [0.175, 1.2];
const LAP: f32 = 0.4;
/// 혼자일 때와 둘일 때 언 빛과 눈이 버티는 틱. 둘이면 한 사람이 눈에 빛을 대고 있어야 한다.
const FROZEN: [u32; 2] = [480, 300];
pub const AFTERGLOW: [u32; 2] = [900, 120];
/// 얼리는 숨이 빛에서 이만큼 안을 지나면 언다.
const CHILL: f32 = 4.0;
/// 거울의 가운데에서 이만큼 안을 지나는 빛은 그 거울이 받는다.
const CATCH: f32 = 1.3;
/// 한 번 뜨면 감기지 않는 눈에 빛이 머물러야 하는 틱.
pub const DWELL: u8 = 24;
/// 빛 끝이 눈에서 이만큼 안이면 눈이 뜬다.
const SEEN: f32 = 1.5;

/// `Event::Cue`의 번호.
pub mod cue {
    pub const FREEZE: u8 = 0;
    pub const SHATTER: u8 = 1;
    pub const EYE: u8 = 2;
    pub const GRIP: u8 = 3;
}

/// 언 빛 다리.
#[derive(Clone, Debug)]
pub struct Ice {
    pub from: Vec3,
    pub to: Vec3,
    pub born: u32,
    pub until: u32,
}

/// 거울 하나와 그것이 받는 빛. 빛은 등에서 오거나, 앞의 거울에서 온다.
#[derive(Clone, Debug)]
pub struct Lamp {
    pub source: Vec3,
    /// 거울의 밑동. 빛은 이 단의 바닥을 스친다.
    pub foot: Vec3,
    /// 거울이 도는 두 끝. 남쪽이 0이고 동쪽이 양수다.
    pub arc: [f32; 2],
    /// 가까이 대고 놓으면 거울이 붙는 자리. 눈과 건너갈 단이다.
    pub rests: Vec<Vec3>,
    pub eyes: Vec<(usize, Vec3)>,
    /// 빛이 1m 나아가며 오르는 높이.
    pub lift: f32,
    /// 가까운 자리의 높이에 맞춰 빛이 오르내린다.
    pub tilts: bool,
    /// 얼려서 밟을 수 있는 빛인지. 눈으로 치솟는 빛은 얼지 않는다.
    pub road: bool,
    /// 빛이 이만큼 머물면 눈이 다시 감기지 않는다. 0이면 빛이 떠난 뒤 감긴다.
    pub keeps: u8,
    dwell: u8,
    /// 빛을 보내는 앞의 거울. 목록에서 늘 이 거울보다 앞에 있다. 없으면 `source`의 등이다.
    pub feed: Option<usize>,
    /// 실려 가는 발판의 상자와, 그 가운데에서 잰 밑동의 자리.
    pub ride: Option<(usize, Vec3)>,
    /// 지금 빛을 받고 있는지.
    pub lit: bool,
    pub angle: f32,
    /// 꺾인 빛이 끝나는 자리. 얼어 있으면 얼 때의 자리다.
    pub end: Vec3,
    pub grips: [bool; 2],
    pub ice: Option<Ice>,
    /// 붙박이 거울의 빛이 지금까지 뻗은 길이.
    flow: f32,
    /// 한 번 만든 상자를 다시 쓴다. 층의 배치에 넣으면 저장한 층의 도장이 달라진다.
    block: Option<usize>,
}

pub fn way(angle: f32) -> Vec3 {
    Vec3::new(angle.sin(), 0.0, angle.cos())
}

/// 반 바퀴 안으로 줄인 각.
fn near(angle: f32) -> f32 {
    (angle + PI).rem_euclid(TAU) - PI
}

impl Lamp {
    pub fn new(source: Vec3, foot: Vec3, arc: [f32; 2], start: f32) -> Self {
        let arc = arc.map(f32::to_radians);
        let angle = start.to_radians();
        Self { source, foot, arc, rests: vec![], eyes: vec![], lift: 0.0, tilts: false, road: true, keeps: 0, dwell: 0, feed: None, ride: None, lit: true, angle, end: foot + way(angle), grips: [false; 2], ice: None, flow: 0.0, block: None }
    }

    /// 꺾인 빛이 나아가는 쪽.
    pub fn ray(&self) -> Vec3 {
        (way(self.angle) + Vec3::Y * self.lift).normalize()
    }

    /// 빛이 꺾이는 거울의 가운데.
    pub fn glass(&self) -> Vec3 {
        self.foot + Vec3::Y * SKIM
    }

    /// `at`을 비추는 거울의 각.
    pub fn toward(&self, at: Vec3) -> f32 {
        let to = at - self.foot;
        to.x.atan2(to.z)
    }

    /// 앞의 거울 `from`이 보낸 빛을 눈 `to`로 올려 보내는 거울.
    pub(crate) fn relay(foot: Vec3, arc: [f32; 2], start: f32, from: usize, eyes: &[(usize, Vec3)]) -> Self {
        let mut lamp = Self::new(foot, foot, arc, start);
        (lamp.feed, lamp.lit, lamp.tilts, lamp.road) = (Some(from), false, true, false);
        (lamp.rests, lamp.eyes) = (eyes.iter().map(|e| e.1).collect(), eyes.into());
        lamp.incline();
        lamp
    }

    /// 돌지 않는 붙박이 거울이다. 손잡이가 없다.
    pub fn fixed(&self) -> bool {
        self.arc[0] == self.arc[1]
    }

    /// 앞의 거울 `from`이 보낸 빛을 곧장 이어 보내는 붙박이 거울.
    pub(crate) fn onward(foot: Vec3, angle: f32, from: usize) -> Self {
        Self { feed: Some(from), lit: false, ..Self::new(foot, foot, [angle; 2], angle) }
    }

    /// 가장 가까운 자리의 높이로 빛을 기울인다.
    fn incline(&mut self) {
        let best = self.rests.iter().min_by(|a, b| self.off(**a).abs().total_cmp(&self.off(**b).abs()));
        if let Some(to) = best.filter(|_| self.tilts).map(|at| at - self.glass()) {
            self.lift = to.y / to.with_y(0.0).length().max(0.1);
        }
    }

    /// `at`을 비추려면 더 돌아야 하는 각. 한 바퀴를 다 도는 거울도 가까운 쪽으로 잰다.
    pub fn off(&self, at: Vec3) -> f32 {
        near(self.toward(at) - self.angle)
    }

    /// 거울이 `at`을 비추고 있는지. 가까이 대고 놓으면 붙으므로 조금 어긋난 것도 친다.
    pub fn faces(&self, at: Vec3) -> bool {
        self.off(at).abs() < 0.02
    }

    /// 가까이 대고 있는 자리의 차례와 그 각.
    fn rest(&self) -> Option<(usize, f32)> {
        self.rests.iter().map(|&at| self.angle + self.off(at)).enumerate().filter(|(_, a)| (a - self.angle).abs() < SETTLE).min_by(|(_, a), (_, b)| (a - self.angle).abs().total_cmp(&(b - self.angle).abs()))
    }

    /// `p`가 언 빛 위나 바로 그 위 허공에 있는지.
    pub fn bears(&self, p: Vec3) -> bool {
        self.ice.as_ref().is_some_and(|ice| {
            let line = ice.to - ice.from;
            let to = p - ice.from;
            let far = to.dot(line) / line.length_squared().max(0.01);
            (-0.02..1.02).contains(&far) && (to - line * far).with_y(0.0).length() < ICE[1] + RADIUS && to.y > -0.3
        })
    }

    /// 선 자리 `from`에서 `to`까지 숨을 불면 빛의 어디가 어는지.
    fn chilled(&self, from: Vec3, to: Vec3) -> Option<Vec3> {
        if !self.lit || !self.road {
            return None;
        }
        let start = self.glass() + self.ray() * RIM;
        let line = self.end - start;
        let spots = (0..=40).map(|k| start + line * k as f32 / 40.0);
        let near = |at: Vec3| {
            let ray = to - from;
            let far = ((at - from).dot(ray) / ray.length_squared().max(0.01)).clamp(0.0, 1.0);
            (at - from - ray * far).xz().length()
        };
        // 오르는 빛과 나란히 서서 불면 어디나 똑같이 가까우므로, 손이 닿는 높이에서만 고른다.
        spots.filter(|at| (at.y - from.y).abs() < 4.0).min_by(|&a, &b| near(a).total_cmp(&near(b))).filter(|&at| near(at) < CHILL)
    }

    /// 빛이 닿는 데까지. 유리와 얼음은 지나고 돌과 돌기둥에는 막힌다. 길목의 거울 `mirrors`가 받으면 그 차례를 돌려준다.
    fn shine(&mut self, level: &Level, mirrors: &[(usize, Vec3)]) -> Option<usize> {
        let (from, dir) = (self.glass() + self.ray() * RIM, self.ray());
        let wall = |b: &&Block| b.solid() && !matches!(b.look, Look::Barrier | Look::Ball(_) | Look::Vine | Look::Ice);
        let far = level.blocks.iter().filter(wall).filter_map(|b| b.ray(from, dir)).map(|h| h.0).fold(LONG, f32::min);
        // 눈은 벽이 뒤에 없어도 빛을 받는다.
        let met = |&(_, eye): &(usize, Vec3)| { let t = (eye - from).dot(dir); (t > 0.0 && (from + dir * t).distance(eye) < 0.6).then_some(t) };
        let far = self.eyes.iter().filter_map(met).fold(far, f32::min);
        // 손으로 돌리는 빛은 곧장 따라오고, 붙박이 거울의 빛은 막은 것이 깨지면 그 너머로 쏟아져 나아간다.
        self.flow = if self.fixed() { far.min(self.flow + FLOW) } else { far };
        let far = self.flow;
        // 거울의 받침도 돌이라 빛이 유리에 조금 못 미쳐 멎는다.
        let caught = mirrors.iter().map(|&(n, at)| (n, (at - from).dot(dir), at)).find(|&(_, t, at)| (0.0..far + CATCH).contains(&t) && (from + dir * t).distance(at) < CATCH);
        self.end = caught.map_or(from + dir * far, |c| c.2);
        caught.map(|c| c.0)
    }

    /// 빛이 단을 벗어난 데에만 얼음을 놓는다. 단 위까지 놓으면 발밑이 되돌아올 자리로 남지 않는다.
    fn freeze(&mut self, level: &mut Level, born: u32, until: u32) {
        let (from, dir) = (self.glass() + self.ray() * RIM, self.ray());
        // 거울이나 돌에 박히지 않게 조금 앞에서 그친다.
        let long = (self.end - from).dot(dir) - RIM;
        let bare = |far: f32| level.ground_below(from + dir * far).is_none_or(|g| g.dist > SKIM + 0.3);
        let open: Vec<f32> = (0..(long / 0.2) as u32).map(|k| k as f32 * 0.2).filter(|&far| bare(far)).collect();
        let [first, last] = [open.first(), open.last()].map(|far| far.copied().unwrap_or(0.0));
        let [near, far] = [(first - LAP).max(0.0), (last + 0.2 + LAP).min(long)];
        let [a, b] = [near, far].map(|far| from + dir * far - Vec3::Y * SKIM);
        // 오르는 빛은 단의 끝에서 바닥과 어긋나므로, 얼음의 두 끝을 단의 높이에 맞춘다.
        let level_with = |p: Vec3| level.ground_below(p + Vec3::Y).filter(|g| self.lift != 0.0 && g.dist < 2.0).map_or(p, |g| p + Vec3::Y * (1.0 - g.dist));
        let [a, b] = [a, b].map(level_with);
        // 걸친 만큼 더 기울여, 단의 끝에서 턱이 지지 않게 한다.
        let tip = if self.lift == 0.0 { 0.0 } else { (b.y - a.y) / a.distance(b).max(1.0) * (LAP + 0.2) };
        let [a, b] = [a - Vec3::Y * tip, b + Vec3::Y * tip];
        let dir = (b - a).normalize_or(dir);
        self.ice = Some(Ice { from: a, to: b, born, until });
        let rot = Quat::from_rotation_y(f32::atan2(-dir.z, dir.x)) * Quat::from_rotation_z(dir.y.asin());
        let shape = Block { center: a.midpoint(b) - rot * Vec3::Y * ICE[0], half: Vec3::new((far - near) / 2.0, ICE[0], ICE[1]), rot, look: Look::Ice };
        let made = self.block.unwrap_or(level.blocks.len());
        if self.block.is_some() { level.blocks[made] = shape } else { level.blocks.push(shape) }
        self.block = Some(made);
    }

    /// 첫 자리를 비춘 채 다시는 녹지 않게 얼린다. 먼저 깨야 제 얼음을 발밑의 돌로 알지 않는다.
    pub(crate) fn keep(&mut self, level: &mut Level, tick: u32) {
        self.thaw(level);
        self.angle = self.toward(self.rests[0]);
        self.incline();
        self.shine(level, &[]);
        self.freeze(level, tick, u32::MAX);
    }

    #[cfg(test)]
    pub(crate) fn freeze_now(&mut self, level: &mut Level, until: u32) {
        self.freeze(level, 0, until);
    }

    pub(crate) fn thaw(&mut self, level: &mut Level) -> Option<Vec3> {
        let ice = self.ice.take()?;
        level.blocks[self.block?].remove();
        Some(ice.from.midpoint(ice.to))
    }
}

/// 특수 버튼을 새로 눌렀다. 거울 곁이면 손잡이를 잡는다. 앞을 보고 있을 까닭은 없다.
pub(crate) fn grip(w: &mut World, i: usize) -> bool {
    // 언 빛 위에서 잡으면 비트는 순간 제 발밑이 깨진다. 단에 올라서야 잡힌다.
    let Some(p) = w.players[i].as_ref().filter(|p| p.ground.is_some() && w.level.ground_below(p.pos).is_none_or(|g| g.look != Look::Ice)) else { return false };
    let at = p.pos;
    let lamps = &mut w.level.floor_mut().crystal.lamps;
    let Some(lamp) = lamps.iter_mut().filter(|l| within(l, at)).min_by(|a, b| a.foot.distance(at).total_cmp(&b.foot.distance(at))) else { return false };
    lamp.grips[i] = true;
    let foot = lamp.foot;
    w.notify(Event::Cue(cue::GRIP), foot + Vec3::Y);
    true
}

/// 손잡이가 손에 닿는 자리인지.
pub fn within(lamp: &Lamp, p: Vec3) -> bool {
    let to = p - lamp.foot;
    !lamp.fixed() && to.xz().length() < GRIP && (to.y - RADIUS).abs() < 1.0
}

/// 지금 얼리는 숨을 불면 어는 빛. 화면이 겨누는 자리를 미리 보인다.
pub fn aimed(w: &World, i: usize) -> Option<Vec3> {
    freezable(w, i).filter(|_| w.element(i) == Some(Element::Water))
}

/// 물을 골랐으면 `i`가 얼릴 빛. 다른 원소를 고른 동안에도 본다.
pub fn freezable(w: &World, i: usize) -> Option<Vec3> {
    let p = w.players[i].as_ref().filter(|p| p.active())?;
    let frost = w.elements(i).any(|e| e == Element::Water) && (w.solo() || Spell::of(Element::Water, i) == Spell::Frost);
    let lamps = &w.level.floor.as_ref().filter(|_| frost)?.crystal.lamps;
    // 얼리기가 앞의 다른 것을 겨누고 있으면 그것이 먼저다.
    let to = w.mark(i, Spell::Frost).map_or(p.pos + p.facing * 14.0, |m| m.0);
    lamps.iter().filter(|l| l.ice.is_none()).find_map(|l| l.chilled(p.pos, to))
}

/// 거울을 돌리고, 빛을 뻗고, 얼리고, 녹이고, 눈을 뜨게 한다.
pub(crate) fn step(w: &mut World) {
    let tick = w.tick;
    let duo = usize::from(!w.solo());
    let mut lamps = std::mem::take(&mut w.level.floor_mut().crystal.lamps);
    let mut cues = vec![];
    // 사람이 없는 방의 빛은 흐르지 않는다.
    let rooms: Vec<[f32; 2]> = w.players.iter().flatten().filter_map(|p| { let f = w.level.floor.as_ref()?; Some(f.span(f.room(p.pos))) }).collect();
    let live = |l: &Lamp| rooms.iter().any(|[west, east]| (west - 2.0..east + 2.0).contains(&l.foot.x));
    if !lamps.iter().any(live) {
        w.level.floor_mut().crystal.lamps = lamps;
        return;
    }
    // 실려 가는 거울을 옮긴다. 그 거울은 겨누던 눈을 놓치지 않고, 혼자면 뭍에서 그 거울을 겨눈 것도 저절로 따라 돈다.
    let near: Vec<_> = lamps.iter().map(Lamp::rest).collect();
    for n in 0..lamps.len() {
        let Some((block, off)) = lamps[n].ride else { continue };
        let b = &w.level.blocks[block];
        let by = b.center + b.rot * off - lamps[n].foot;
        lamps[n].foot += by;
        // 제 등을 이고 가는 거울은 등도 함께 옮긴다.
        if lamps[n].feed.is_none() {
            lamps[n].source += by;
        }
        if let Some(from) = lamps[n].feed {
            lamps[from].rests[0] = lamps[n].glass();
        }
    }
    let ridden = |lamps: &[Lamp], n: usize| lamps.iter().any(|l| l.feed == Some(n) && l.ride.is_some());
    for n in 0..lamps.len() {
        if let Some((k, was)) = near[n].filter(|_| duo == 0 || lamps[n].ride.is_some()) {
            let on = lamps[n].toward(lamps[n].rests[k]) - was;
            lamps[n].angle += self::near(on);
        }
        lamps[n].lit &= lamps[n].feed.is_none();
    }
    for n in 0..lamps.len() {
        if !live(&lamps[n]) {
            continue;
        }
        // 떠다니는 거울은 둘이면 한 사람이 스틱으로 쫓아야 한다. 쫓는 쪽으로 대강 기울이면 빛이 거울에 붙는다.
        let chase = ridden(&lamps, n);
        let mirrors: Vec<_> = lamps.iter().enumerate().filter(|(_, l)| l.feed == Some(n)).map(|(k, l)| (k, l.glass())).collect();
        let (before, rest) = lamps.split_at_mut(n);
        let lamp = &mut rest[0];
        let mut drive = Vec3::ZERO;
        for i in 0..2 {
            let hand = w.players[i].as_mut().filter(|p| lamp.grips[i] && p.active() && p.held.special && !p.held.jump && p.ground.is_some() && within(lamp, p.pos));
            lamp.grips[i] = hand.is_some();
            let Some(p) = hand else { continue };
            // 스틱은 몸이 아니라 거울을 돌린다.
            (p.vel, p.thrown) = (Vec3::ZERO, 2);
            p.facing = (lamp.foot - p.pos).with_y(0.0).normalize_or(p.facing);
            drive += p.wish;
        }
        // 손잡이를 잡은 사람은 단단한 단에 서 있으므로 얼음 끝에 몸이 걸쳐도 치지 않는다.
        let grips = lamp.grips;
        let people = |lamp: &Lamp| (0..2).any(|i| !grips[i] && w.players[i].as_ref().is_some_and(|p| p.active() && lamp.bears(p.pos)));
        let pushed = drive.length() > 0.3;
        let goal = drive.x.atan2(drive.z);
        let chased = lamp.rests.first().map(|&at| lamp.toward(at)).filter(|a| chase && self::near(a - goal).abs() < CHASE);
        // 한 바퀴를 다 도는 거울은 가까운 쪽으로 돈다.
        let round = lamp.arc[1] - lamp.arc[0] > TAU - 0.01;
        let goal = if round { lamp.angle + self::near(chased.unwrap_or(goal) - lamp.angle) } else { chased.unwrap_or(goal) };
        // 앞의 빛이 얼어 있으면 어두운 거울을 비틀어 등 뒤의 길을 모두 깬다. 길이던 빛이 열쇠가 된다.
        let mut back = lamp.feed.filter(|_| pushed);
        while let Some(k) = back {
            let from = &mut before[k];
            if from.ice.is_some() && !people(from) {
                cues.extend(from.thaw(&mut w.level).map(|at| (cue::SHATTER, at)));
            }
            back = from.feed;
        }
        if lamp.ice.is_some() {
            // 언 빛은 거울을 붙들고 있다. 위에 아무도 없으면 비틀어 깨뜨릴 수 있어 녹기를 기다리지 않는다.
            if pushed && (goal - lamp.angle).abs() > SETTLE && !people(lamp) && lamp.ice.as_ref().is_some_and(|ice| ice.until != u32::MAX) {
                cues.extend(lamp.thaw(&mut w.level).map(|at| (cue::SHATTER, at)));
            }
        } else if pushed {
            let goal = if round { goal } else { goal.clamp(lamp.arc[0], lamp.arc[1]) };
            let speed = TURN * if chased.is_none() && lamp.rest().is_some_and(|(_, a)| (a - lamp.angle).abs() < SETTLE * 0.6) { DETENT } else { 1.0 };
            lamp.angle += (goal - lamp.angle).clamp(-speed * DT, speed * DT);
        } else if let Some((_, rest)) = lamp.rest().filter(|_| !chase || duo == 0) {
            lamp.angle += (rest - lamp.angle).clamp(-TURN * 0.5 * DT, TURN * 0.5 * DT);
        }

        if lamp.ice.as_ref().is_some_and(|ice| ice.until <= tick) {
            cues.extend(lamp.thaw(&mut w.level).map(|at| (cue::SHATTER, at)));
        }
        lamp.incline();
        if !lamp.lit {
            (lamp.end, lamp.flow) = (lamp.glass(), 0.0);
        } else if lamp.ice.is_none() && let Some(k) = lamp.shine(&w.level, &mirrors) {
            rest[k - n].lit = true;
        }
        let lamp = &mut rest[0];
        // 지난 틱에 분 숨
        let breath = |t: &&crate::spell::Trail| t.spell == Spell::Frost && t.tick + 1 == tick;
        let trails = w.level.floor.iter().flat_map(|f| &f.spells.trails).filter(breath);
        if let Some(at) = trails.filter_map(|t| lamp.chilled(t.from, t.to)).next() {
            let until = tick + FROZEN[duo];
            if let Some(ice) = &mut lamp.ice { ice.until = ice.until.max(until) } else { lamp.freeze(&mut w.level, tick, until) }
            cues.push((cue::FREEZE, at));
        }
        let seen: Vec<_> = lamp.eyes.iter().filter(|(_, eye)| lamp.lit && lamp.ice.is_none() && lamp.end.distance(*eye) < SEEN).copied().collect();
        lamp.dwell = if seen.is_empty() { 0 } else { lamp.dwell.saturating_add(1) };
        for (group, eye) in seen {
            for s in w.level.switches.iter_mut().filter(|s| s.group == group && s.on_until != u32::MAX && s.pos.distance(eye) < 0.1) {
                if s.on_until < tick.max(1) {
                    cues.push((cue::EYE, eye));
                }
                s.on_until = match lamp.keeps {
                    0 => tick + AFTERGLOW[duo],
                    // 스친 빛은 남지 않는다.
                    stay if lamp.dwell < stay => tick + 20,
                    _ => u32::MAX,
                };
            }
        }
    }
    w.level.floor_mut().crystal.lamps = lamps;
    cues.into_iter().for_each(|(n, at)| w.notify(Event::Cue(n), at));
}

/// `room`번 방의 거울들과, 층의 목록에서 그 첫 차례.
pub fn of(w: &World, room: usize) -> (usize, &[Lamp]) {
    let floor = w.level.floor.as_ref().expect("층 안이다");
    let [west, east] = floor.span(room);
    let lamps = &floor.crystal.lamps;
    let first = lamps.iter().position(|l| (west..east).contains(&l.foot.x)).unwrap_or(0);
    let count = lamps[first..].iter().take_while(|l| (west..east).contains(&l.foot.x)).count();
    (first, &lamps[first..first + count])
}

impl Ice {
    /// 녹기 직전의 떨림(0~1).
    pub fn trembles(&self, tick: u32) -> f32 {
        1.0 - (self.until.saturating_sub(tick) as f32 / TREMBLE as f32).min(1.0)
    }
}
