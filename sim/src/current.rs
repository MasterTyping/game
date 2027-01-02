//! 사람을 태우고 흐르는 바람길. 바람개비가 물길을 돌리고, 물길 속에 세운 회오리가 물길을 띄운다. 탄 사람이 끝에 닿아야 켜지는 착지 자리를 둘 수 있다.

use glam::{Vec2, Vec3};

use crate::castle::Floor;
use crate::level::{Level, Look, Switch, SwitchKind};
use crate::rpg::Event;
use crate::{DT, Input, JUMP_SPEED, MAX_SPEED, Player, RADIUS, Special, World};

/// 눈에 보이는 굵기의 절반과, 몸이 이만큼 가까워야 실린다.
pub const RADIUS_SEEN: f32 = 2.0;
const CATCH: f32 = 1.5;
/// 스틱으로 비켜 갈 수 있는 너비.
const DRIFT: f32 = 1.2;
/// 가운데로 돌아오는 세기. 임계 감쇠라 출렁이지 않는다.
const PULL: f32 = 6.0;
/// 흐름의 빠르기에 맞춰 가는 가속.
const EASE: f32 = 24.0;
/// 내려놓기 전에 늦추기 시작하는 거리와 내려놓는 빠르기.
const SETTLE: [f32; 2] = [5.0, 7.0];
/// 끝에서 이만큼은 새로 실리지 않는다. 내려앉는 바람 곁을 걷다가 뒤에서 붙들리지 않는다.
const MOUTH: f32 = 14.0;
/// 내린 뒤 다시 실리지 않는 틱.
const ADRIFT: u32 = 20;
/// 끝나기 전에 내린 사람이 착지 자리에서 이만큼(가로, 아래) 안을 디디면 닿은 것이다. 단 하나를 덮고 옆의 단에는 미치지 않는다.
const LANDED: [f32; 2] = [12.0, 1.5];
/// 물길이 새 자리로 옮겨 가는 틱과, 잠들었던 바람이 다 부는 틱.
const SWEEP: f32 = 40.0;
const WAKE: f32 = 70.0;
/// 물길에 점을 놓는 간격.
const STEP: f32 = 0.25;
/// 회오리가 이 안에 서야 물길이 뜬다.
const LIFT_REACH: f32 = 3.0;
/// 돌기둥이 이 안에 서야 물길에 걸리고, 걸리는 물길에는 갈라지기 이만큼 전부터 실리지 않는다. 돌기둥 곁에서 바로 올라타지 않고 한 바퀴를 돈다.
const STOP_REACH: f32 = 1.6;
const UPSTREAM: f32 = 8.0;
const SAMPLES: usize = 48;
/// 여럿이 함께 타는 넓은 비행: 굵기의 절반, 실리는 거리, 비켜 가는 너비, 처음부터 실리는 길이, 차분한 화면에서의 빠르기.
const WIDE: [f32; 5] = [3.5, 3.2, 2.4, 20.0, 0.64];
/// 제 바람이 저를 밀어낼 때의 정원의 몸짓.
const REFUSED: u8 = 3;
/// 굽이에서 화면이 눕는 정도.
const LEAN: f32 = 1.6;

#[derive(Clone, Debug)]
pub struct Current {
    /// 갈 수 있는 물길들. 돌리면 1, 띄우거나 막으면 2(돌릴 수 없는 것은 1)를 더한 번째 길로 흐른다. 마지막이 건너편에 닿는 길이다. 갈라지기 전까지는 모두 같다.
    pub lines: Vec<Vec<Vec3>>,
    pub speed: f32,
    /// 이 번호가 켜져야 불기 시작한다.
    pub wakes: Option<usize>,
    /// 켜진 동안 물길을 돌리는 번호.
    pub turn: Option<usize>,
    /// 회오리를 세울 자리.
    pub lift: Option<Vec3>,
    /// 돌기둥을 세워 물길을 막을 자리. 막힌 물길은 기둥을 타고 솟는다.
    pub stop: Option<Vec3>,
    /// 마지막 길로 실려 온 사람이 켜는 번호. 끝에서 뛰어내려도 그 단을 디디면 켠다. 켜지면 물길이 그 길에 멎어 짝도 건넌다.
    pub arrive: Option<usize>,
    /// 넓은 비행의 한 토막. 점프로 내리지 못하고, 끝나면 내려놓지 않고 바로 뒤의 물길로 잇는다. `arrive`가 있는 토막에서 내린다.
    pub flight: bool,
    /// 이어달리기의 물길이면, 먼저 건너간 사람이 쓸 건너편의 바람개비 번호와 회오리를 세울 자리. 둘일 때 제가 돌리거나 띄운 바람은 저를 싣지 않아, 짝이 이어 주어야 건넌다.
    /// 길은 셋이다: 되돌아오는 길, 돌린 길(2P가 탄다), 띄운 길(1P가 탄다). 아무것도 기억하지 않으므로 누가 언제 들어오고 나가도 이어진다.
    pub relay: Option<(usize, Vec3)>,
    /// 지금 흐르는 길.
    pub line: usize,
    /// 물길들이 갈라지는 곳까지의 거리.
    pub fork: f32,
    /// 옮겨 가기 전의 모양과 옮겨 간 정도.
    pub(crate) from: Vec<Vec3>,
    pub swept: f32,
    /// 부는 세기(0~1).
    pub flow: f32,
}

/// 바람길에 실린 몸.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Ride {
    pub current: usize,
    pub line: usize,
    /// 물길을 따라온 거리와 빠르기.
    pub far: f32,
    speed: f32,
    /// 물길의 가운데에서 오른쪽과 위로 벗어난 만큼과 그 빠르기.
    off: Vec2,
    drift: Vec2,
}

impl Current {
    /// `lines`는 저마다 지날 점들이다. 앞의 세 점은 모두 같아야 갈라지기 전에 옮겨 탈 수 있다.
    pub fn new(lines: &[&[Vec3]]) -> Self {
        let lines: Vec<_> = lines.iter().map(|points| smooth(points)).collect();
        let same = |n: &usize| lines.iter().all(|l| l.get(*n).is_some_and(|p| p.distance(lines[0][*n]) < 0.2));
        let fork = if lines.len() == 1 { 0.0 } else { (0..lines[0].len()).take_while(same).count() as f32 * STEP - STEP };
        assert!(lines.len() == 1 || fork > 1.0, "물길이 처음부터 갈라진다");
        Self { from: vec![], lines, speed: 11.0, wakes: None, turn: None, lift: None, stop: None, arrive: None, flight: false, relay: None, line: 0, fork, swept: 1.0, flow: 0.0 }
    }

    pub fn length(&self, line: usize) -> f32 {
        (self.lines[line].len() - 1) as f32 * STEP
    }

    /// `line`번째 길을 `far`만큼 간 자리.
    pub fn at(&self, line: usize, far: f32) -> Vec3 {
        along(&self.lines[line], far / STEP)
    }

    /// 그 자리에서 흐르는 쪽.
    pub fn way(&self, line: usize, far: f32) -> Vec3 {
        let far = far.clamp(0.0, self.length(line));
        (self.at(line, far + 1.0) - self.at(line, far - 1.0)).normalize()
    }

    /// 지금 눈에 보이는 물길을 `part`(0~1)만큼 간 자리. 옮겨 가는 동안에는 두 길의 사이다.
    pub fn seen(&self, part: f32) -> Vec3 {
        let to = self.at(self.line, part * self.length(self.line));
        if self.swept >= 1.0 {
            return to;
        }
        let t = self.swept * self.swept * (3.0 - 2.0 * self.swept);
        along(&self.from, part * SAMPLES as f32).lerp(to, t)
    }

    /// 눈에 보이는 물길의 대강의 길이.
    pub fn seen_length(&self) -> f32 {
        self.length(self.line)
    }

    /// 눈에 보이는 굵기의 절반.
    pub fn radius(&self) -> f32 {
        if self.flight { WIDE[0] } else { RADIUS_SEEN }
    }

    /// 뒤의 물길로 이어지는지.
    pub fn onward(&self) -> bool {
        self.flight && self.arrive.is_none()
    }

    /// 물길이 건너편에 닿아 있는지.
    pub fn delivers(&self) -> bool {
        self.flow > 0.0 && self.line + 1 == self.lines.len()
    }

    fn shift(&mut self, line: usize) {
        if self.line != line {
            self.from = (0..=SAMPLES).map(|n| self.seen(n as f32 / SAMPLES as f32)).collect();
            (self.line, self.swept) = (line, 0.0);
        }
    }

    /// `n`번 물길인 이것에 `p`가 실릴 자리인지.
    fn catch(&self, n: usize, p: &Player) -> Option<Ride> {
        // 바람개비가 돌리기 전에는 아무도 싣지 않는다. 불러 다가간 사람이 엉뚱한 데로 끌려가지 않는다.
        if self.turn.is_some() && !self.delivers() && !self.flight && self.relay.is_none() {
            return None;
        }
        let line = &self.lines[self.line];
        let end = if self.flight { (WIDE[3] / STEP) as usize } else { line.len() - (MOUTH / STEP) as usize };
        let reach = if self.flight { WIDE[1] } else { CATCH };
        let end = if self.stop.is_some() { end.min(((self.fork - UPSTREAM) / STEP) as usize) } else { end };
        let near = |k: &usize| line[*k].distance_squared(p.pos);
        // 듬성듬성 훑은 뒤 가까운 데만 자세히 본다.
        let rough = (0..end).step_by(4).min_by(|a, b| near(a).total_cmp(&near(b))).filter(|k| near(k) < (reach + 1.5) * (reach + 1.5))?;
        let k = (rough.saturating_sub(3)..(rough + 4).min(end)).min_by(|a, b| near(a).total_cmp(&near(b)))?;
        let way = self.way(self.line, k as f32 * STEP);
        let far = k as f32 * STEP + (p.pos - line[k]).dot(way);
        let settled = self.swept >= 1.0 || far < self.fork;
        if self.flow < 1.0 || !settled || far < 0.0 || near(&k) > reach * reach {
            return None;
        }
        let off = p.pos - self.at(self.line, far);
        let [right, up] = frame(way);
        let across = |v: Vec3| Vec2::new(v.dot(right), v.dot(up));
        Some(Ride { current: n, line: self.line, far, speed: p.vel.dot(way).clamp(0.0, MAX_SPEED), off: across(off), drift: across(p.vel) })
    }
}

/// 흐르는 쪽에서 본 오른쪽과 위.
fn frame(way: Vec3) -> [Vec3; 2] {
    let right = way.cross(Vec3::Y).normalize_or(Vec3::X);
    [right, right.cross(way)]
}

fn along(points: &[Vec3], at: f32) -> Vec3 {
    let at = at.clamp(0.0, (points.len() - 1) as f32);
    let n = (at as usize).min(points.len() - 2);
    points[n].lerp(points[n + 1], at - n as f32)
}

/// 점들을 지나는 부드러운 곡선을 `STEP`마다 끊는다. 점 사이가 고르지 않아도 꼬이지 않는 구심 캣멀롬 곡선이다.
pub(crate) fn smooth(points: &[Vec3]) -> Vec<Vec3> {
    let last = points.len() - 1;
    let end = |a: Vec3, b: Vec3| a * 2.0 - b;
    let get = |n: isize| match n {
        -1 => end(points[0], points[1]),
        n if n as usize > last => end(points[last], points[last - 1]),
        n => points[n as usize],
    };
    let (mut out, mut before, mut left) = (vec![points[0]], points[0], STEP);
    for n in 0..last as isize {
        let p = [get(n - 1), get(n), get(n + 1), get(n + 2)];
        let mut t = [0.0; 4];
        for k in 1..4 {
            t[k] = t[k - 1] + p[k].distance(p[k - 1]).sqrt();
        }
        for k in 1..=200 {
            let x = t[1] + (t[2] - t[1]) * k as f32 / 200.0;
            let mix = |a: Vec3, b: Vec3, [from, to]: [f32; 2]| a.lerp(b, (x - from) / (to - from));
            let a = [0, 1, 2].map(|k| mix(p[k], p[k + 1], [t[k], t[k + 1]]));
            let b = [0, 1].map(|k| mix(a[k], a[k + 1], [t[k], t[k + 2]]));
            let at = mix(b[0], b[1], [t[1], t[2]]);
            let mut gap = before.distance(at);
            while gap >= left {
                before = before.lerp(at, left / gap);
                out.push(before);
                (gap, left) = (gap - left, STEP);
            }
            left -= gap;
            before = at;
        }
    }
    out
}

impl Floor {
    /// 이 번호가 돌리는 물길이 있는지. 그런 바람개비는 때가 되면 늘 되돌아간다.
    pub fn steers(&self, group: usize) -> bool {
        self.currents.iter().any(|c| [c.turn, c.relay.map(|r| r.0)].contains(&Some(group)))
    }
}

impl Level {
    /// 바람길과, 실려 온 사람이 닿을 착지 자리.
    pub(crate) fn current(&mut self, current: Current) {
        if let Some(group) = current.arrive {
            let end = *current.lines.last().and_then(|l| l.last()).expect("물길에는 점이 있다");
            let floor = self.ground_below(end + Vec3::Y).map_or(end, |g| end + Vec3::Y * (1.0 - g.dist));
            self.switch(SwitchKind::Landing, group, floor);
        }
        self.floor_mut().currents.push(current);
    }
}

impl World {
    /// 스위치와 회오리를 보고 물길을 옮긴다.
    pub(crate) fn step_currents(&mut self) {
        if let Some(floor) = self.level.floor.as_mut().filter(|f| !f.currents.is_empty()) {
            floor.bank = [0.0; 2];
        }
        let Some(floor) = &self.level.floor else { return };
        let on = |g: usize| self.level.group_on(g, self.tick);
        let lifted = |at: Vec3| floor.spells.whirl.as_ref().is_some_and(|w| w.wind.pos.distance(at) < LIFT_REACH);
        let stopped = |at: Vec3| floor.spells.pillar.as_ref().is_some_and(|p| p.foot.distance(at) < STOP_REACH);
        let riders = |n: usize, line: usize| self.players.iter().flatten().filter_map(|p| p.stream).any(|r| r.current == n && (r.line == line || floor.currents[n].relay.is_none()));
        // 바깥 문이 열리면 모두 멎어, 되돌아 걷는 사람을 엉뚱한 데로 데려가지 않는다.
        let done = floor.currents.iter().rfind(|c| c.relay.is_none()).and_then(|c| c.arrive).is_some_and(on);
        // 뒤의 물길까지 닿은 사람이 있으면 앞의 물길도 멎어 짝이 따라온다.
        let passed = |n: usize| floor.currents[n..].iter().any(|c| c.arrive.is_some_and(on));
        let picks: Vec<_> = floor.currents.iter().enumerate().map(|(n, c)| {
            let last = c.lines.len() - 1;
            let bits = [c.turn.map(|g| on(g) || c.relay.is_some_and(|r| on(r.0))), c.lift.map(|at| lifted(at) || c.relay.is_some_and(|r| lifted(r.1))), c.stop.map(stopped)].into_iter().flatten().enumerate();
            // 건너편으로 가는 동안에는 되돌아가지 않아 탄 사람이 허공에 놓이지 않는다.
            let held = if c.relay.is_some() { c.line > 0 } else { c.line == last };
            let stays = held && riders(n, c.line);
            (if stays { c.line } else if c.relay.is_none() && (passed(n) || done) { last } else { bits.map(|(k, on)| usize::from(on) << k).sum::<usize>().min(last) }, c.wakes.is_none_or(on))
        }).collect();
        // 이어서 할 때는 처음부터 불고 있다.
        let start = self.time() < 2;
        for (c, (line, awake)) in self.level.floor_mut().currents.iter_mut().zip(picks) {
            c.shift(line);
            c.swept = (c.swept + 1.0 / SWEEP).min(1.0);
            c.flow = if !awake { 0.0 } else if start { 1.0 } else { (c.flow + 1.0 / WAKE).min(1.0) };
        }
    }

    /// 지금 흐르는 `c`가 `i`를 싣는지. 이어달리기의 물길은 짝이 이어 준 것만 싣는다.
    pub fn carries(&self, c: &Current, i: usize) -> bool {
        let turned = || c.turn.into_iter().chain(c.relay.map(|r| r.0)).any(|g| self.level.group_on(g, self.tick));
        c.relay.is_none() || self.covers(i) || match c.line {
            0 => true,
            1 => i == 1,
            _ => i == 0 || turned(),
        }
    }

    /// 바람길에 실려 있거나 막 실렸으면 그만큼 옮기고 `true`. 내린 틱부터는 보통 몸이다.
    pub(crate) fn step_ride(&mut self, i: usize, input: Input, wish: Vec3) -> bool {
        if self.drift(i, wish) {
            return true;
        }
        let mine: Vec<bool> = self.level.floor.iter().flat_map(|f| &f.currents).map(|c| self.carries(c, i)).collect();
        let tick = self.tick;
        let Some(p) = &mut self.players[i] else { return false };
        let Some(floor) = &self.level.floor else { return false };
        p.adrift = p.adrift.saturating_sub(1);
        if p.ground.is_some() && let Some(group) = p.bound.take() {
            let foot = p.pos - Vec3::Y * RADIUS;
            let near = |s: &Switch| (s.pos - foot).with_y(0.0).length() < LANDED[0] && foot.y > s.pos.y - LANDED[1];
            self.level.switches.iter_mut().filter(|s| s.kind == SwitchKind::Landing && s.group == group && near(s)).for_each(|s| s.on_until = u32::MAX);
        }
        let free = p.adrift == 0 && p.hook.is_none() && !p.pounding;
        let fresh = || floor.currents.iter().enumerate().find_map(|(n, c)| c.catch(n, p));
        let Some(mut ride) = p.stream.or_else(|| if free { fresh() } else { None }) else { return false };
        if p.stream.is_none() && !mine[ride.current] {
            // 제 바람은 맞바람이 되어 부드럽게 물러서게 한다.
            let way = floor.currents[ride.current].way(ride.line, ride.far).with_y(0.0).normalize_or_zero();
            p.vel -= way * (p.vel.dot(way) + 2.5).max(0.0);
            let at = p.pos;
            if tick % 30 == 0 {
                self.notify(Event::Cue(REFUSED), at);
            }
            return false;
        }
        let mut c = &floor.currents[ride.current];
        if c.onward() && ride.far >= c.length(ride.line) {
            ride.far -= c.length(ride.line);
            ride.current += 1;
            c = &floor.currents[ride.current];
            ride.line = c.line;
        }
        if ride.far < c.fork && mine[ride.current] {
            ride.line = c.line;
        }
        let long = c.length(ride.line);
        let settling = !c.onward() && long - ride.far < SETTLE[0];
        let pace = c.speed * if c.flight && self.calm { WIDE[4] } else { 1.0 };
        ride.speed += (if settling { SETTLE[1] } else { pace } - ride.speed).clamp(-EASE * DT, EASE * DT);
        ride.far += ride.speed * DT;
        let way = c.way(ride.line, ride.far);
        if c.flight {
            p.jump_buffer = 0;
        }
        let jumped = p.jump_buffer > 0;
        if jumped || ride.far >= long && !c.onward() {
            p.alight(way * ride.speed + Vec3::Y * if jumped { JUMP_SPEED * 0.8 } else { 0.0 });
            p.bound = c.arrive.filter(|_| c.flight || ride.line + 1 == c.lines.len()).or(p.bound);
            let reached = if jumped { None } else { p.bound.take() };
            for s in self.level.switches.iter_mut().filter(|s| s.kind == SwitchKind::Landing && Some(s.group) == reached) {
                s.on_until = u32::MAX;
            }
            return false;
        }
        let [right, up] = frame(way);
        let want = Vec2::X * wish.dot(right) * if c.flight { WIDE[2] } else { DRIFT };
        ride.drift += ((want - ride.off) * PULL * PULL - ride.drift * 2.0 * PULL) * DT;
        ride.off += ride.drift * DT;
        let to = c.at(ride.line, ride.far) + right * ride.off.x + up * ride.off.y;
        p.let_go();
        // 빠른 만큼 나눠 옮겨 얇은 상자를 뚫지 않는다.
        let by = to - p.pos;
        let steps = (by.length() / (RADIUS * 0.5)).ceil().max(1.0);
        for _ in 0..steps as u32 {
            p.pos += by / steps;
            // 틈을 막은 보이지 않는 막은 이어달리기의 물길에 실린 사람만 지난다.
            for block in self.level.blocks.iter().filter(|b| c.relay.is_none() || b.look != Look::Unseen) {
                if let Some((n, depth)) = block.push_out(p.pos, RADIUS) {
                    p.pos += n * depth;
                }
            }
        }
        p.vel = (p.pos - p.prev_pos) / DT;
        // 기둥이나 벽에 걸리면 놓친다.
        let lost = !c.flight && p.pos.distance(to) > 0.9;
        let bank = if c.flight { (c.way(ride.line, ride.far + 4.0).cross(way).y) * LEAN } else { 0.0 };
        p.facing = p.facing.lerp(way.with_y(0.0).normalize_or(p.facing), 0.18).normalize_or(p.facing);
        (p.ground, p.rolling, p.dash, p.coyote, p.launch_window, p.thrown, p.flip) = (None, false, 0, 0, 0, 0, 0);
        (p.jump_rising, p.flung, p.dash_ready, p.air_jump) = (false, [false; 2], true, true);
        p.gliding = p.special == Special::Glide;
        p.stream = Some(ride);
        if lost {
            p.bound = c.arrive.filter(|_| ride.line + 1 == c.lines.len()).or(p.bound);
            p.alight(p.vel.clamp_length_max(MAX_SPEED));
        }
        // 누른 채로 내려도 그 점프가 새로 눌린 것이 되지 않는다.
        p.held = input;
        self.level.floor_mut().bank[i] = bank;
        true
    }
}

impl Player {
    /// 바람길에서 `vel`로 내린다.
    pub(crate) fn alight(&mut self, vel: Vec3) {
        (self.stream, self.adrift, self.vel) = (None, ADRIFT, vel);
        (self.ground, self.coyote, self.jump_buffer, self.gliding, self.jump_rising) = (None, 0, 0, false, false);
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3Swizzles;

    use super::*;
    use crate::castle::Place;
    use crate::rooms::{self, DELIVERED};
    use crate::rpg::Skill;
    use crate::spell::{Spell, Whirl};

    const IDLE: Input = Input::IDLE;

    fn world(players: &[usize], skills: &[Skill]) -> World {
        let mut w = World::new(Level::of(Place::Rooms));
        w.level.enemies.clear();
        w.party.skills = skills.into();
        players.iter().for_each(|&i| w.join(i));
        w.step([IDLE; 2]);
        w
    }

    fn currents(w: &World) -> &[Current] {
        &w.level.floor.as_ref().unwrap().currents
    }

    /// 어느 길도 몸이 비켜 다닐 만큼 벽과 단에서 떨어져 있고, 끝은 디딜 바닥이다.
    #[test]
    fn every_line_is_clear_and_ends_on_firm_ground() {
        let mut w = world(&[0], &[]);
        // 우물의 물길은 가운데 갱의 문이 다 내려간 뒤에야 깨어난다.
        w.level.switches.iter_mut().filter(|s| s.group == rooms::ORB).for_each(|s| s.on_until = u32::MAX);
        (0..240).for_each(|_| w.step([IDLE; 2]));
        assert_clear(&w, RADIUS + DRIFT, 3.5);
    }

    /// 물길마다 가운데에서 `wide`만큼 비어 있고, 반지름 `round`보다 급하게 꺾이지 않고, 끝은 디딜 바닥인지.
    fn assert_clear(w: &World, wide: f32, round: f32) {
        let mut bad = vec![];
        for (n, c) in currents(w).iter().enumerate() {
            for (m, line) in c.lines.iter().enumerate() {
                let end = *line.last().unwrap();
                let floor = w.level.ground_below(end).map_or(9.0, |g| g.dist);
                // 급하게 꺾이면 탄 사람의 화면이 튄다.
                let bend = |k: usize| (line[k + 8] - line[k + 4]).angle_between(line[k + 4] - line[k]) / (STEP * 4.0);
                let sharp = (0..line.len() - 8).max_by(|&a, &b| bend(a).total_cmp(&bend(b))).unwrap();
                println!("반지름 {:.1} {:.1}", 1.0 / bend(sharp), line[sharp + 4]);
                bad.extend((bend(sharp) > 1.0 / round).then(|| format!("{n}-{m} 반지름 {:.1} {:.1}", 1.0 / bend(sharp), line[sharp + 4])));
                println!("{n}-{m}: {:.0}m {:.1}초, 갈림 {:.1}, 끝 {end} 높이 {floor:.2}", c.length(m), c.length(m) / c.speed, c.fork);
                assert!((0.5..0.8).contains(&floor) && w.level.firm(end - Vec3::Y * floor), "{n}-{m} {end} {floor}");
                for (k, at) in line.iter().enumerate() {
                    // 단 위를 낮게 지나는 처음과 끝은 바닥에 가깝다.
                    let room = if (k as f32 * STEP) < 12.0 || (line.len() - k) as f32 * STEP < 11.0 { 0.55 } else { wide };
                    if let Some((b, depth)) = w.level.blocks.iter().filter_map(|b| Some((b, b.push_out(*at, room)?.1))).next() {
                        bad.push(format!("{n}-{m} {:.1}m {at:.1} 깊이 {depth:.2} {:?} {}", k as f32 * STEP, b.look, b.center));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// 너새의 지붕의 세 바람길만 있는 세계. 큰 돛은 이미 떨어졌다.
    fn roof(who: usize) -> World {
        let mut w = World::new(Level::of(Place::Roof));
        w.party.skills = vec![Skill::Wind, Skill::Beast];
        w.join(who);
        let wakes: Vec<usize> = currents(&w).iter().filter_map(|c| c.wakes).collect();
        w.level.switches.iter_mut().filter(|s| wakes.contains(&s.group)).for_each(|s| s.on_until = u32::MAX);
        (0..240).for_each(|_| w.step([IDLE; 2]));
        w
    }

    /// 새 1층의 바람길도 벽과 단에서 떨어져 있고, 끝은 디딜 바닥이다. 화면은 탄 몸이 아니라 길을 따라 돌아 굽이의 반지름은 재지 않는다(`no_room_jolts_the_camera`).
    #[test]
    fn every_flight_is_clear_and_ends_on_firm_ground() {
        let w = roof(0);
        assert_eq!(currents(&w).len(), 3);
        assert_clear(&w, RADIUS + 0.7, 0.0);
    }

    /// 새 1층의 바람길은 두 몸 모두를 제 끝에 내리고 착지 자리를 켠다. 타는 동안에는 스틱도 점프도 짝의 돌풍도 떨어뜨리지 못하고, 돌린 바람은 때가 되면 되돌아온다.
    #[test]
    fn flights_deliver_both_bodies() {
        for (i, n) in (0..2).flat_map(|i| (0..3).map(move |n| (i, n))) {
            for line in 0..currents(&roof(i))[n].lines.len() {
                // 짝 없이 혼자면 제가 돌리거나 띄운 바람도 탄다.
                let mut w = roof(i);
                let c = currents(&w)[n].clone();
                match line {
                    1 => turn(&mut w, c.turn.unwrap()),
                    2 => whirl(&mut w, c.lift.unwrap()),
                    _ => {}
                }
                (0..60).for_each(|_| w.step([IDLE; 2]));
                assert_eq!(currents(&w)[n].line, line, "{n}");
                let lit = |w: &World| w.level.group_on(c.arrive.unwrap(), w.tick);
                assert!(!lit(&w));
                put(&mut w, i, c.at(line, 1.0) - Vec3::Y * RADIUS);
                assert!(w.players[i].as_ref().unwrap().stream.is_some_and(|r| r.current == n), "{i} {n}-{line}");
                let mut ticks = 0;
                while w.players[i].as_ref().unwrap().stream.is_some() {
                    if ticks == 30 {
                        w.fling(i, Vec3::Y * 20.0, 0);
                    }
                    w.step([Input { stick: Vec2::from_angle(ticks as f32 / 25.0), jump: ticks % 20 < 10, ..IDLE }; 2]);
                    ticks += 1;
                    assert!(ticks < 60 * 15, "{i} {n}-{line}");
                }
                let p = w.players[i].as_ref().unwrap();
                assert!(p.pos.distance(*c.lines[line].last().unwrap()) < 3.0 && lit(&w), "{i} {n}-{line} {}", p.pos);
                (0..40).for_each(|_| w.step([IDLE; 2]));
                let p = w.players[i].as_ref().unwrap();
                assert!(p.ground.is_some() && p.stream.is_none() && w.falls == 0, "{i} {n}-{line} {}", p.pos);
            }
        }
        let mut w = roof(0);
        let vane = currents(&w)[1].turn.unwrap();
        turn(&mut w, vane);
        w.step([IDLE; 2]);
        let held = (0..2000).take_while(|_| { w.step([IDLE; 2]); currents(&w)[1].line == 1 }).count();
        assert!((470..=480).contains(&held), "{held}");
    }

    /// 새 1층에서도 걸어서 닿은 사람은 착지 자리를 켜지 못한다.
    #[test]
    fn walking_to_a_landing_is_no_flight() {
        let mut w = roof(0);
        let groups: Vec<usize> = currents(&w).iter().filter_map(|c| c.arrive).collect();
        let pads: Vec<Vec3> = w.level.switches.iter().filter(|s| groups.contains(&s.group)).map(|s| s.pos).collect();
        assert_eq!(pads.len(), 3);
        for at in pads {
            put(&mut w, 0, at);
            (0..30).for_each(|_| w.step([IDLE; 2]));
        }
        assert!(groups.iter().all(|g| !w.level.group_on(*g, w.tick)));
    }

    /// 혼자여도 둘이어도 무너진 극장을 지나 다음 이정표에 닿는다.
    #[test]
    fn the_bowl_is_crossed_alone_and_together() {
        for players in [&[0][..], &[1], &[0, 1]] {
            let mut w = world(players, &[]);
            let (mut last, mut ridden) = ([Vec3::ZERO; 2], [false; 2]);
            // 극장 안에서 잰 틱, 몸이 가려지거나 화면을 벗어난 틱, 이어서 그런 틱과 그 가장 긴 것
            let mut hidden = [[0u32; 4]; 2];
            while !w.players.iter().flatten().all(|p| p.pos.x > 88.0) {
                w.step([w.bot(0), w.bot(1)]);
                let at: Vec<_> = w.players.iter().flatten().map(|p| p.pos).collect();
                assert!(w.time() < 60 * 150, "{players:?} {at:.1?} {:?}", currents(&w).iter().map(|c| c.line).collect::<Vec<_>>());
                for (i, p) in w.players.iter().enumerate().filter_map(|(i, p)| Some((i, p.as_ref()?))) {
                    let vel = std::mem::replace(&mut last[i], p.vel);
                    let (eye, head) = (w.cameras[i].eye(), p.pos + Vec3::Y * 0.5);
                    if p.pos.x > 14.0 && !w.paused() {
                        let c = &w.cameras[i];
                        // 문이 열리는 순간까지 몸은 늘 화면 안에 있다.
                        let out = !crate::camera::report::sees([eye, c.target()], c.pose().lens, if w.solo() || w.one_screen { 16.0 / 9.0 } else { 637.0 / 720.0 }, p.pos);
                        let shut = out || w.level.blocks.iter().filter(|b| b.solid() && b.look != Look::Unseen).any(|b| b.ray(head, eye - head).is_some_and(|(t, _)| t < 1.0));
                        let [all, bad, run, most] = &mut hidden[i];
                        (*all, *bad, *run) = (*all + 1, *bad + u32::from(shut), if shut { *run + 1 } else { 0 });
                        *most = (*run).max(*most);
                    }
                    // 타고 내리는 순간까지 몸이 튀지 않는다. 뛰거나 회오리에 뜰 때와 바닥에 닿는 틱은 뺀다.
                    let jolt = if p.stream.is_some() && ridden[i] { 1.6 } else { 9.0 };
                    ridden[i] = p.stream.is_some();
                    assert!(!ridden[i] || (p.vel - vel).length() < jolt, "{players:?} {i} {:.1} {vel} {}", p.pos, p.vel);
                }
            }
            println!("{players:?} {:.1}초, 떨어진 수 {}", w.time() as f32 / 60.0, w.falls);
            assert_eq!(w.falls, 0);
            assert!(hidden.iter().all(|[all, bad, _, most]| bad * 100 <= *all && *most <= 20), "{players:?} {hidden:?}");
        }
    }

    fn put(w: &mut World, i: usize, feet: Vec3) {
        let p = w.players[i].as_mut().unwrap();
        (p.pos, p.vel, p.ground) = (feet + Vec3::Y * RADIUS, Vec3::ZERO, None);
        w.step([IDLE; 2]);
    }

    fn turn(w: &mut World, group: usize) {
        let vane = w.level.switches.iter().position(|s| s.group == group && s.kind == SwitchKind::Vane).unwrap();
        w.hit_target(vane);
    }

    fn whirl(w: &mut World, at: Vec3) {
        let wind = crate::castle::Wind { pos: at, radius: 1.6, height: 4.5, group: None, on: true, anyone: true };
        let (born, until) = (w.tick, w.tick + 300);
        w.level.floor_mut().spells.whirl = Some(Whirl { wind, born, until });
    }

    /// 두 몸 모두 바람길마다 제 끝에 내리고, 건너편에 닿는 길로 실려 왔을 때만 착지 자리가 켜진다.
    #[test]
    fn streams_deliver_both_bodies_and_only_riders_arrive() {
        for i in 0..2 {
            for (n, line) in (0..4).flat_map(|n| (0..4).map(move |line| (n, line))) {
                let mut w = world(&[i], &[]);
                w.level.switches.iter_mut().filter(|s| matches!(s.kind, SwitchKind::Orb(_))).for_each(|s| s.on_until = u32::MAX);
                (0..80).for_each(|_| w.step([IDLE; 2]));
                let c = currents(&w)[n].clone();
                if line >= c.lines.len() {
                    continue;
                }
                let bits = [c.turn.is_some(), c.lift.is_some()];
                if bits[0] && line & 1 == 1 {
                    turn(&mut w, c.turn.unwrap());
                }
                if let Some(at) = c.lift.filter(|_| line >> usize::from(bits[0]) & 1 == 1) {
                    whirl(&mut w, at);
                }
                w.step([IDLE; 2]);
                assert_eq!(currents(&w)[n].line, line, "{n}");
                let end = c.lines[line].len() - 1;
                put(&mut w, i, c.at(line, 0.5) - Vec3::Y * RADIUS);
                if c.turn.is_some() && line + 1 < c.lines.len() {
                    // 바람개비로 돌리지 않은 길은 한가운데에 서도 싣지 않는다.
                    (0..60).for_each(|_| {
                        w.step([IDLE; 2]);
                        assert!(w.players[i].as_ref().unwrap().stream.is_none(), "{i} {n}-{line}");
                    });
                    continue;
                }
                assert!(w.players[i].as_ref().unwrap().stream.is_some_and(|r| r.current == n), "{i} {n}-{line}");
                let lit = |w: &World| c.arrive.is_some_and(|g| w.level.group_on(g, w.tick));
                let mut ticks = 0;
                while w.players[i].as_ref().unwrap().stream.is_some() {
                    // 스틱을 아무 데로나 기울여도 끝까지 간다.
                    let stick = Vec2::from_angle(ticks as f32 / 25.0);
                    w.step([Input { stick, ..IDLE }; 2]);
                    ticks += 1;
                }
                let p = w.players[i].as_ref().unwrap();
                assert!(p.pos.distance(c.lines[line][end]) < 2.0 && ticks < 60 * 9, "{i} {n}-{line} {}", p.pos);
                assert_eq!(lit(&w), line + 1 == c.lines.len() && c.arrive.is_some(), "{i} {n}-{line}");
                (0..40).for_each(|_| w.step([IDLE; 2]));
                let p = w.players[i].as_ref().unwrap();
                assert!(p.ground.is_some() && p.stream.is_none() && w.falls == 0, "{i} {n}-{line} {}", p.pos);
                // 켜진 뒤에는 짝이 건널 때까지 건너편에 멎어 있다.
                (0..600).for_each(|_| w.step([IDLE; 2]));
                assert_eq!(currents(&w)[n].delivers(), lit(&w) || c.lines.len() == 1, "{i} {n}-{line}");
            }
        }
        // 걸어서 닿은 사람은 켜지 못한다.
        let mut w = world(&[0], &[]);
        for at in w.level.switches.iter().filter(|s| s.kind == SwitchKind::Landing).map(|s| s.pos).collect::<Vec<_>>() {
            put(&mut w, 0, at);
            (0..30).for_each(|_| w.step([IDLE; 2]));
        }
        assert!(w.level.switches.iter().all(|s| s.kind != SwitchKind::Landing || s.on_until == 0));
    }

    /// 끝나기 전에 뛰어내려도 그 단을 디디면 닿은 것이고, 못 디디면 아니다.
    #[test]
    fn a_jump_near_the_end_still_arrives() {
        for i in 0..2 {
            for (n, early) in (1..4).flat_map(|n| (1..=24).map(move |e| (n, e as f32))) {
                let mut w = world(&[i], &[Skill::Wind]);
                (0..80).for_each(|_| w.step([IDLE; 2]));
                let c = currents(&w)[n].clone();
                c.turn.into_iter().for_each(|g| turn(&mut w, g));
                c.lift.into_iter().for_each(|at| whirl(&mut w, at));
                w.step([IDLE; 2]);
                put(&mut w, i, c.at(c.lines.len() - 1, 0.5) - Vec3::Y * RADIUS);
                let long = c.length(c.lines.len() - 1);
                while w.players[i].as_ref().unwrap().stream.is_some_and(|r| r.far < long - early) {
                    w.step([IDLE; 2]);
                }
                assert!(!w.level.group_on(c.arrive.unwrap(), w.tick));
                w.step([Input { jump: true, ..IDLE }; 2]);
                assert!(w.players[i].as_ref().unwrap().stream.is_none());
                // 처음 디딘 자리. 그 뒤에 미끄러져 떨어져도 닿은 것이다.
                while w.players[i].as_ref().unwrap().ground.is_none() {
                    w.step([IDLE; 2]);
                }
                let at = w.players[i].as_ref().unwrap().pos;
                w.step([IDLE; 2]);
                let pad = w.level.switches.iter().find(|s| s.kind == SwitchKind::Landing && Some(s.group) == c.arrive).unwrap();
                let stands = at.y - RADIUS > pad.pos.y - 0.1 && (at - pad.pos).xz().length() < 12.0;
                println!("{i} {n} {early} {at} {stands}");
                assert_eq!(pad.on_until > 0, stands, "{i} {n} {early} {at}");
                assert!(stands || early > 3.0, "{i} {n} {early} {at}");
            }
        }
    }

    /// 돌풍을 쥔 사람이 B단 앞에서 뛰어내려도, 회오리만 쥔 짝이 A단에 갇히지 않는다.
    #[test]
    fn an_early_jump_never_strands_the_partner() {
        let mut w = world(&[0, 1], &[Skill::Wind]);
        (0..80).for_each(|_| w.step([IDLE; 2]));
        let c = currents(&w)[1].clone();
        put(&mut w, 1, Vec3::new(64.0, 0.0, -4.0));
        turn(&mut w, c.turn.unwrap());
        w.step([IDLE; 2]);
        put(&mut w, 0, c.at(1, 0.5) - Vec3::Y * RADIUS);
        while w.players[0].as_ref().unwrap().stream.is_some_and(|r| r.far < c.length(1) - 6.0) {
            w.step([IDLE; 2]);
        }
        w.step([Input { jump: true, ..IDLE }, IDLE]);
        // 되돌아올 때가 지나도록 멍하니 있다가 이어 간다.
        (0..600).for_each(|_| w.step([IDLE; 2]));
        let from = w.time();
        while !w.players.iter().flatten().all(|p| p.pos.x > 88.0) {
            w.step([w.bot(0), w.bot(1)]);
            assert!(w.time() < from + 60 * 90);
        }
    }

    /// 돌린 바람길은 `TURNED`틱 뒤에 되돌아오고, 회오리는 타고 가는 바람을 6m 띄운다.
    #[test]
    fn a_turn_runs_out_and_a_whirl_lifts() {
        let mut w = world(&[0, 1], &[Skill::Wind]);
        let vane = currents(&w)[1].turn.unwrap();
        turn(&mut w, vane);
        let mut held = 0u32;
        while { w.step([IDLE; 2]); currents(&w)[1].line == 1 } {
            held += 1;
        }
        assert!(held.abs_diff(rooms::TURNED) <= 2, "{held}");
        let lifted = &currents(&w)[2];
        let [low, high] = [0, 1].map(|n| lifted.lines[n].iter().filter(|p| (p.xz() - Vec2::new(53.0, -4.0)).length() < 2.5).map(|p| p.y).sum::<f32>() / lifted.lines[n].iter().filter(|p| (p.xz() - Vec2::new(53.0, -4.0)).length() < 2.5).count() as f32);
        assert!((5.5..7.5).contains(&(high - low)), "{low} {high}");
    }

    /// 누른 점프는 바람길에서 내리게 하고, 짝의 돌풍은 탄 사람을 떨어뜨리지 않는다.
    #[test]
    fn a_jump_leaves_and_a_gust_does_not() {
        let mut w = world(&[0, 1], &[Skill::Wind]);
        (0..80).for_each(|_| w.step([IDLE; 2]));
        let c = currents(&w)[1].clone();
        turn(&mut w, c.turn.unwrap());
        w.step([IDLE; 2]);
        put(&mut w, 1, c.at(1, 1.0) - Vec3::Y * RADIUS);
        put(&mut w, 0, c.at(1, 1.0) - c.way(1, 1.0) * 2.0);
        w.fling(1, Vec3::Y * 20.0, 0);
        assert!(w.players[1].as_ref().unwrap().stream.is_some());
        w.step([IDLE, Input { jump: true, ..IDLE }]);
        let p = w.players[1].as_ref().unwrap();
        assert!(p.stream.is_none() && p.vel.y > 8.0, "{}", p.vel);
        w.step([IDLE; 2]);
        assert!(w.players[1].as_ref().unwrap().stream.is_none());
    }

    /// 모든 능력과 장화가 있어도, 돌리거나 띄우지 않고는 바깥 문을 지나지 못한다.
    #[test]
    fn nothing_passes_the_exit_but_a_turned_and_lifted_ride() {
        let all = [Skill::Wind, Skill::Water, Skill::Earth, Skill::Fire, Skill::WallKick, Skill::DoubleJump, Skill::Beast, Skill::Hook, Skill::Dash, Skill::Pound];
        let starts = [Vec3::new(78.0, 0.0, 0.0), Vec3::new(78.0, 0.0, -20.0), rooms::round(25.5, 50.0, 0.0), rooms::round(19.0, 80.0, 4.0), rooms::round(12.0, 30.0, 10.0), Vec3::new(20.0, 0.0, 0.0)];
        for banned in [Spell::Gust, Spell::Whirl] {
            for (i, seed) in (0..2).flat_map(|i| (0..18u32).map(move |s| (i, s))) {
                let mut w = world(&[i], &all);
                w.party.wares.push(crate::rpg::Ware::Boots);
                put(&mut w, i, starts[seed as usize % starts.len()]);
                let mut dice = seed * 7919 + i as u32 * 31 + 1;
                let mut roll = |n: u32| { dice ^= dice << 13; dice ^= dice >> 17; dice ^= dice << 5; dice % n };
                let mut input = IDLE;
                for t in 0..60 * 40 {
                    if t % 12 == 0 {
                        let to = Vec2::from_angle(roll(9) as f32 * 0.35 - 1.4) * if roll(6) == 0 { -1.0 } else { 1.0 };
                        let wish = Vec3::new(to.x, 0.0, to.y);
                        let camera = w.cameras[i];
                        let pick = [crate::rpg::Element::Wind, crate::rpg::Element::Water, crate::rpg::Element::Earth, crate::rpg::Element::Fire][roll(4) as usize];
                        input = Input { stick: Vec2::new(wish.dot(camera.right()), wish.dot(camera.heading)), jump: roll(3) > 0, dash: roll(4) == 0, special: roll(4) == 0, roll: roll(9) == 0, spell: roll(4) == 0, other: roll(4) == 0, attack: roll(5) == 0, pick: Some(pick), swift: true, ..IDLE };
                    }
                    let own = Spell::of(banned.element(), i) == banned;
                    let wind = input.pick.or(w.element(i)) == Some(banned.element()) || w.element(i) == Some(banned.element());
                    let mut inputs = [IDLE; 2];
                    inputs[i] = Input { spell: input.spell && !(wind && own), other: input.other && !(wind && !own), ..input };
                    w.step(inputs);
                    assert!(!w.level.group_on(DELIVERED, w.tick) && w.players[i].as_ref().unwrap().pos.x < rooms::EXIT + 0.5, "{banned:?} {i} {seed}");
                }
            }
        }
    }
}
