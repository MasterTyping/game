//! 카메라. 구역마다 화면을 정하고, 가까이 있는 두 사람은 한 화면으로 합친다. 구역이 없는 층은 늘 뒤에서 따라간다.

use glam::{Quat, Vec3};

use crate::castle::Floor;
use crate::level::{Gate, Level, Look};
use crate::{Input, Player, World};

/// 화면이 바뀔 때 섞는 틱.
const BLEND_TICKS: u32 = 40;
/// 두 화면이 같은 자리에 온 뒤 가운데 줄이 밀려나는 틱.
const SLIDE_TICKS: u32 = 18;
/// 달리는 쪽을 앞서 비추는 초와 거리.
const LEAD_TIME: f32 = 0.5;
const LEAD: f32 = 6.0;
/// 평범한 점프에서 내려올 때보다 빨리 떨어질 때만 아래를 비춘다.
const DROP_SPEED: f32 = 14.0;
/// 이 안에 들어오면 한 화면으로 합치고, 더 멀어지면 나눈다. 가로와 세로다.
const MERGE: [f32; 2] = [20.0, 10.0];
const SPLIT: [f32; 2] = [26.0, 13.0];
/// 가려진 카메라가 벽에서 띄우는 틈과, 그래도 몸에서 떨어지는 거리.
const NEAREST: f32 = 1.0;
const CLEARANCE: f32 = 0.6;
/// 이보다 얇은 발판은 카메라를 밀지 않는다. 머리 위의 화분이 화면을 코앞까지 당기면 내려설 곳이 안 보인다.
const THIN: f32 = 0.8;
/// 멀리서 열리는 것을 비추러 가고, 비추고, 돌아오는 틱. 높이 이어진 것은 1m마다 더 비춘다.
const SHOW_GO: u32 = 36;
const SHOW_HOLD: u32 = 64;
const SHOW_BACK: u32 = 30;
const SHOW_CLIMB: f32 = 1.5;
/// 이 안에서 열리면 보던 화면에 이미 들어 있다.
const SHOW_NEAR: f32 = 8.0;
/// 이보다 기울이면 스틱을 잡고 있는 것으로 본다.
const TILT: f32 = 0.3;

/// 구역의 화면. `dir`은 수평이고, 스틱을 위로 기울이면 가는 쪽이다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum View {
    /// 뒤 14m, 위 5m.
    Follow(Vec3),
    /// 옆 18m. 사람을 `at`을 지나는 한 면으로 살살 모은다.
    Side { dir: Vec3, at: Vec3 },
    /// 26m 위에서 12도 기울여 본다.
    Top(Vec3),
    Fixed { eye: Vec3, target: Vec3 },
}

impl View {
    fn dir(self) -> Vec3 {
        match self {
            View::Follow(dir) | View::Side { dir, .. } | View::Top(dir) => dir,
            View::Fixed { eye, target } => (target - eye).with_y(0.0).normalize(),
        }
    }

    /// 눈과 바라보는 곳.
    fn pose(self, focus: Vec3) -> [Vec3; 2] {
        match self {
            View::Follow(dir) => [focus - dir * 14.0 + Vec3::Y * 5.0, focus + dir * 5.0 + Vec3::Y * 0.5],
            View::Side { dir, .. } => [focus - dir * 18.0 + Vec3::Y * 2.5, focus + Vec3::Y * 1.5],
            View::Top(dir) => {
                let (back, up) = 12f32.to_radians().sin_cos();
                [focus + (Vec3::Y * up - dir * back) * 26.0, focus]
            }
            View::Fixed { eye, target } => [eye, target],
        }
    }
}

/// 두 귀퉁이 사이에 선 사람이 보는 화면. 겹치면 앞에 적은 구역이 먼저다.
#[derive(Clone, Copy, Debug)]
pub struct Zone {
    pub low: Vec3,
    pub high: Vec3,
    pub view: View,
}

#[derive(Clone, Copy, Debug)]
pub struct Camera {
    focus: Vec3,
    dir: Vec3,
    /// 스틱을 위로 기울이면 가는 쪽. 보통 `dir`과 같다.
    pub(crate) heading: Vec3,
    /// 스틱을 기울인 채 구역을 넘어, 놓을 때까지 예전 방향을 지킨다.
    held: bool,
    pub(crate) zone: Option<usize>,
    /// 구역의 화면이면 눈과 바라보는 곳. 없으면 `focus`와 `dir`로 정한다.
    pose: Option<[Vec3; 2]>,
    lead: Vec3,
    /// 벽에 가려 다가간 비율. 1이면 제자리다.
    near: f32,
    /// 화면이 바뀐 순간 어긋난 만큼과, 그것이 사라질 때까지 남은 틱.
    shift: [Vec3; 2],
    left: u32,
    /// 섞지 않고 곧바로 옮긴다.
    cut: bool,
}

impl Camera {
    pub(crate) fn new(focus: Vec3, dir: Vec3) -> Self {
        Self { focus, dir, heading: dir, held: false, zone: None, pose: None, lead: Vec3::ZERO, near: 1.0, shift: [Vec3::ZERO; 2], left: 0, cut: true }
    }

    pub fn eye(&self) -> Vec3 {
        self.pose.map_or(self.focus - self.dir * 10.0 + Vec3::Y * 6.0, |p| p[0])
    }

    pub fn target(&self) -> Vec3 {
        self.pose.map_or(self.focus + self.dir * 5.0 + Vec3::Y * 0.5, |p| p[1])
    }

    pub fn lerp(&self, to: &Camera, t: f32) -> Camera {
        let zoned = self.pose.is_some() || to.pose.is_some();
        let pose = zoned.then(|| [self.eye().lerp(to.eye(), t), self.target().lerp(to.target(), t)]);
        Camera { focus: self.focus.lerp(to.focus, t), dir: self.dir.lerp(to.dir, t).normalize(), pose, ..*to }
    }

    pub(crate) fn right(&self) -> Vec3 {
        self.heading.cross(Vec3::Y)
    }

    /// 구역의 화면으로 `body`를 비춘다. `body`는 비출 자리와 앞서 비출 만큼이다. `turned`면 화면이 막 바뀌었다.
    fn follow(&mut self, view: View, (at, lead): (Vec3, Vec3), turned: bool, level: &Level) {
        let snap = turned || self.cut;
        let ease = |rate: f32| if snap { 1.0 } else { rate };
        let shown = [self.eye(), self.target()];
        self.dir = view.dir();
        let head = at + Vec3::Y * 0.5;
        // 갱에서 화면이 앞서 가면 갱의 벽이 사람을 가린다.
        let hidden = matches!(view, View::Side { .. }) && level.sight(head, view.pose(at + lead)[0]) < 1.0;
        let lead = if hidden { lead * Vec3::Y } else { lead };
        self.lead += (lead - self.lead) * ease(if hidden { 0.15 } else { 0.06 });
        // 떨어지는 아래를 비추다 바닥 밑까지 내려가면 내려선 사람이 화면 위로 사라진다.
        if self.lead.y < 0.0 {
            let down = Vec3::Y * self.lead.y;
            let hits = level.blocks.iter().filter(|b| b.solid()).filter_map(|b| b.ray(head, down));
            self.lead.y *= hits.fold(1.0, |near: f32, (t, _)| t.min(near));
        }
        let mut goal = at + self.lead;
        match view {
            // 앞으로 달릴 때 눈까지 앞서 가면 몸이 화면 아래로 밀려난다.
            View::Follow(dir) => goal -= dir * self.lead.dot(dir).max(0.0),
            View::Side { dir, at } => goal -= dir * (goal - at).dot(dir),
            _ => {}
        }
        self.focus += (goal - self.focus) * Vec3::new(ease(0.25), ease(0.1), ease(0.25));
        let mut pose = view.pose(self.focus);
        if let View::Follow(_) = view {
            let near = level.sight(head, pose[0]);
            self.near += (near - self.near) * ease(if near < self.near { 0.35 } else { 0.08 });
            pose[0] = head.lerp(pose[0], self.near);
        } else {
            // 벽에 밀려 다가간 화면에서 섞으면 벽을 코앞에서 훑고 지나간다.
            self.cut |= turned && self.near < 0.9;
            self.near = 1.0;
        }
        self.settle(pose, shown, turned);
    }

    /// 바뀌기 전 화면과의 차이를 서서히 지운다.
    fn settle(&mut self, pose: [Vec3; 2], shown: [Vec3; 2], turned: bool) {
        if turned {
            (self.shift, self.left) = ([shown[0] - pose[0], shown[1] - pose[1]], BLEND_TICKS);
        }
        self.left = if self.cut { 0 } else { self.left.saturating_sub(1) };
        let part = smooth(self.left as f32 / BLEND_TICKS as f32);
        self.pose = Some([pose[0] + self.shift[0] * part, pose[1] + self.shift[1] * part]);
    }
}

fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// 멀리서 열리는 문을 비추는 장면. 그동안 그 문만 움직이고 나머지는 멈춘다.
pub(crate) struct Show {
    pub(crate) ticks: u32,
    hold: u32,
    group: usize,
    /// 비추는 길의 처음과 끝. 아래에서 위로 훑는다.
    path: [Vec3; 2],
    /// 바라보는 쪽. 문이 비스듬히 보이게 조금 돌린다.
    dir: Vec3,
    pub(crate) home: [Camera; 2],
}

impl Floor {
    /// 옆에서 보는 구역이면 깊이의 방향과 그 면의 한 점.
    pub(crate) fn plane(&self, p: Vec3) -> Option<(Vec3, Vec3)> {
        match self.zones[self.zone(p, None)?].view {
            View::Side { dir, at } => Some((dir, at)),
            _ => None,
        }
    }

    /// `p`가 있는 구역. 경계에서 화면이 오락가락하지 않게 지금 구역은 1m 넓게 본다.
    fn zone(&self, p: Vec3, now: Option<usize>) -> Option<usize> {
        let inside = |(n, z): (usize, &Zone)| {
            let margin = if now == Some(n) { 1.0 } else { 0.0 };
            p.cmpge(z.low - margin).all() && p.cmple(z.high + margin).all()
        };
        self.zones.iter().enumerate().position(inside)
    }
}

impl World {
    /// 두 사람이 한 화면을 보는 정도. 0이면 나뉘어 있고 1이면 하나다. `t`는 두 틱 사이의 위치다.
    pub fn joined(&self, t: f32) -> f32 {
        let [before, now] = self.slide.map(|s| s as f32 / SLIDE_TICKS as f32);
        smooth(before + (now - before) * t)
    }

    /// 구역의 화면. 흔들림이 적은 설정이면 옆에서 보는 곳을 빼고 뒤에서 따라간다.
    pub(crate) fn view(&self, zone: usize) -> Option<View> {
        let view = self.level.floor.as_ref()?.zones.get(zone)?.view;
        Some(if self.calm && !matches!(view, View::Side { .. }) { View::Follow(view.dir()) } else { view })
    }

    /// 두 사람을 한 화면에 담을 만큼 가까운지. 고정 화면은 둘이 똑같은 그림을 보므로 거리를 따지지 않는다.
    fn close(&self, view: View, a: Vec3, b: Vec3) -> bool {
        let gap = a - b;
        let [wide, tall] = if self.merged { SPLIT } else { MERGE };
        matches!(view, View::Fixed { .. }) || gap.with_y(0.0).length() <= wide && gap.y.abs() <= tall
    }

    /// `group`이 여는 것이 모두에게서 멀면 비추기 시작한다.
    pub(crate) fn show_off(&mut self, group: usize) {
        let Some(floor) = self.level.floor.as_ref().filter(|f| f.fighting().is_none() && self.show.is_none()) else { return };
        let gates = self.level.gates.iter().filter(|g| g.group == group);
        let gates = gates.map(Gate::spot);
        let doors = floor.passages.iter().filter(|d| d.group == Some(group)).map(|d| d.ends[0].0 + Vec3::Y * 1.5);
        let spots: Vec<Vec3> = gates.chain(doors).collect();
        if spots.is_empty() {
            return;
        }
        let (low, high) = spots.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), s| (a.min(*s), b.max(*s)));
        let path = [low.midpoint(high).with_y(low.y), low.midpoint(high).with_y(high.y)];
        let near = |p: &Player| spots.iter().any(|s| s.distance(p.pos) < SHOW_NEAR);
        let Some(who) = self.players.iter().flatten().find(|p| p.active() && !near(p)) else { return };
        let dir = floor.zone(path[0], None).and_then(|z| self.view(z)).map_or_else(|| self.level.view(self.level.progress(path[0])), View::dir);
        let side = (who.pos - path[0]).dot(dir.cross(Vec3::Y));
        let dir = Quat::from_rotation_y(0.4f32.copysign(side)) * dir;
        let hold = SHOW_HOLD + ((high.y - low.y) * SHOW_CLIMB) as u32;
        self.show = Some(Show { ticks: 0, hold, group, path, dir, home: self.cameras });
    }

    /// 열리는 것을 비추는 중이면 `true`. 대시로 건너뛴다.
    pub(crate) fn step_show(&mut self, inputs: [Input; 2]) -> bool {
        let Some(mut show) = self.show.take() else { return false };
        let skip = self.players.iter().zip(inputs).any(|(p, input)| p.as_ref().is_some_and(|p| input.dash && !p.held.dash));
        self.hold(inputs);
        if show.ticks == 0 {
            show.home = self.cameras;
        }
        show.ticks += 1;
        let end = SHOW_GO + show.hold;
        if skip && (SHOW_GO..end).contains(&show.ticks) {
            // 아직 안 움직인 문이 남으면 다음 틱에 다시 비추게 된다.
            self.step_gates(|g| g.group == show.group);
            show.ticks = end;
        }
        let t = show.ticks;
        if t >= end + SHOW_BACK {
            self.cameras = show.home;
            return true;
        }
        let [low, high] = show.path;
        if t >= SHOW_GO {
            // 화면이 훑는 순서대로 아래부터 열린다.
            let late = |y: f32| ((y - low.y) * SHOW_CLIMB) as u32;
            self.step_gates(|g| g.group == show.group && t >= SHOW_GO + late(g.closed.y));
        }
        let along = (t.saturating_sub(SHOW_GO) as f32 / (show.hold - SHOW_HOLD / 2) as f32).min(1.0);
        let target = low.lerp(high, smooth(along));
        let moving = self.level.gates.iter().any(|g| g.group == show.group && g.t > 0.0 && g.t < 1.0);
        let shake = if moving && !self.calm { Vec3::Y * (t as f32 * 1.9).sin() * 0.05 } else { Vec3::ZERO };
        let eye = target - show.dir * 15.0 + Vec3::Y * 4.0;
        let pose = [target.lerp(eye, self.level.sight(target, eye)) + shake, target + shake];
        let part = if t < end { smooth((t as f32 / SHOW_GO as f32).min(1.0)) } else { smooth(1.0 - (t - end) as f32 / SHOW_BACK as f32) };
        // 흔들림이 적은 화면은 훑고 가지 않고 바로 바꾼다.
        let part = if self.calm { part.round() } else { part };
        for (camera, home) in self.cameras.iter_mut().zip(&show.home) {
            camera.pose = Some([home.eye().lerp(pose[0], part), home.target().lerp(pose[1], part)]);
        }
        self.show = Some(show);
        true
    }

    pub(crate) fn step_cameras(&mut self) {
        let rival = self.level.floor.as_ref().and_then(Floor::fighting).map(|b| b.pos);
        // 버블에 싸인 사람은 돌아갈 자리에 있는 것으로 보아, 구해지는 동안 화면이 나뉘지 않는다.
        let spot = |p: &Player| if p.active() { p.pos } else { p.safe };
        let floor = self.level.floor.as_ref();
        let zones: [Option<usize>; 2] =
            std::array::from_fn(|i| floor?.zone(spot(self.players[i].as_ref()?), self.cameras[i].zone));
        let was = self.merged;
        let both = match (&self.players, zones) {
            ([Some(a), Some(b)], [Some(m), Some(n)]) if m == n => self.view(n).map(|v| (v, a, b)),
            _ => None,
        };
        let both = both.filter(|(v, a, b)| self.close(*v, spot(a), spot(b)));
        let shared = both.map(|(view, a, b)| {
            let (from, to) = (spot(a), spot(b));
            let mut middle = from.midpoint(to);
            if let View::Follow(dir) = view {
                // 뒤에 있는 사람이 카메라 밑으로 사라지지 않게 한다.
                middle += dir * (from.dot(dir).min(to.dot(dir)) - middle.dot(dir));
            }
            // 벌어질수록 앞서 비출 자리가 없다.
            let room = (1.0 - from.with_y(0.0).distance(to.with_y(0.0)) / SPLIT[0]).max(0.0);
            (middle, (lead(a) + lead(b)) / 2.0 * room)
        });
        self.merged = shared.is_some();
        for i in 0..2 {
            let Some(p) = &self.players[i] else { continue };
            let view = zones[i].and_then(|n| self.view(n));
            let mut camera = self.cameras[i];
            let turned = !camera.cut && (zones[i] != camera.zone || self.merged != was);
            if let Some(view) = view {
                camera.follow(view, shared.unwrap_or((spot(p), lead(p))), turned, &self.level);
            } else {
                let shown = [camera.eye(), camera.target()];
                // 좁은 반쪽 화면에서도 보스가 보이게 그쪽을 조금 더 비춘다.
                let lean = rival.map_or(Vec3::ZERO, |b| ((b - p.pos) * Vec3::new(0.5, 0.0, 0.3)).clamp_length_max(5.0));
                // 점프할 때 화면이 출렁이지 않게 높이는 천천히 따라간다.
                camera.focus += (p.pos + lean - camera.focus) * Vec3::new(0.25, 0.1, 0.25);
                let dir = self.level.view(self.level.progress(p.pos));
                camera.dir = camera.dir.lerp(dir, 0.06).normalize();
                camera.pose = None;
                if turned || camera.left > 0 {
                    camera.settle([camera.eye(), camera.target()], shown, turned);
                }
            }
            camera.held = p.held.stick.length() > TILT && (camera.held || zones[i] != camera.zone);
            if !camera.held {
                camera.heading = camera.dir;
            }
            camera.zone = zones[i];
            if std::mem::take(&mut camera.cut) && view.is_some() {
                self.prev_cameras[i] = camera;
            }
            self.cameras[i] = camera;
        }
        // 두 화면이 같은 자리에 온 뒤에 가운데 줄이 밀려난다.
        let ready = self.cameras.iter().all(|c| c.left == 0);
        self.slide[1] = match self.merged {
            true if ready || self.slide[1] > 0 => (self.slide[1] + 1).min(SLIDE_TICKS),
            true => self.slide[1],
            false if self.solo() => 0,
            false => self.slide[1].saturating_sub(1),
        };
    }

    /// 둘 다 새 자리로 옮긴 뒤 화면을 섞지 않고 바로 비춘다.
    pub(crate) fn cut_cameras(&mut self) {
        self.cameras.iter_mut().for_each(|c| c.cut = true);
        self.step_cameras();
        self.slide = [if self.merged { SLIDE_TICKS } else { 0 }; 2];
    }
}

/// 달리는 쪽과 떨어지는 아래로 화면을 앞서 옮길 만큼.
fn lead(p: &Player) -> Vec3 {
    // 공을 타면 몸이 아니라 공이 움직인다.
    let flat = p.ride.unwrap_or(p.vel).with_y(0.0) * LEAD_TIME;
    let drop = (p.vel.y + DROP_SPEED).min(0.0) * 0.6;
    if p.active() { flat.clamp_length_max(LEAD).with_y(drop) } else { Vec3::ZERO }
}

impl Level {
    // 배치는 5m는 물러설 수 있게 한다. 그보다 좁은 곳에서도 벽 속에 들어가지는 않는다.
    /// `head`에서 `eye`까지 벽에 가리지 않고 물러설 수 있는 비율.
    fn sight(&self, head: Vec3, eye: Vec3) -> f32 {
        let way = eye - head;
        let far = way.length();
        let shown = self.blocks.iter().filter(|b| b.solid() && b.half.y * 2.0 > THIN && !matches!(b.look, Look::Unseen | Look::Barrier | Look::Ball(_)));
        let hit = shown.filter_map(|b| b.ray(head, way)).fold(1.0, |near, (t, _)| t.min(near));
        if hit < 1.0 { (hit - CLEARANCE / far).max(NEAREST / far).min(1.0) } else { 1.0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::castle::PLACES;
    use crate::rpg::Skill;
    use crate::RADIUS;
    use glam::Vec2;

    const IDLE: Input = Input { stick: Vec2::ZERO, jump: false, roll: false, attack: false, special: false, dash: false, swap: false, menu: false };
    const SOUTH: f32 = 20.0;

    /// 넓은 방 하나를 구역으로 채운 세계.
    fn world(players: usize, zones: &[(f32, f32, View)]) -> World {
        let mut l = Level::rooms(&[[-40.0, 80.0]], 78.0);
        l.chamber([-40.0, 80.0], [-SOUTH, SOUTH], [10.0, 10.0, 10.0, 0.8]);
        for &(west, east, view) in zones {
            l.zone(Vec3::new(west, -20.0, -SOUTH), Vec3::new(east, 60.0, SOUTH), view);
        }
        let mut w = World::new(l);
        w.party.skills = vec![Skill::DoubleJump];
        (0..players).for_each(|i| w.join(i));
        w
    }

    fn put(w: &mut World, i: usize, x: f32, y: f32, z: f32) {
        let p = w.players[i].as_mut().unwrap();
        p.pos = Vec3::new(x, y + RADIUS, z);
        (p.vel, p.ground, p.safe) = (Vec3::ZERO, None, p.pos);
    }

    fn at(w: &World, i: usize) -> Vec3 {
        w.players[i].as_ref().unwrap().pos
    }

    fn run(w: &mut World, ticks: u32, inputs: [Input; 2]) {
        (0..ticks).for_each(|_| w.step(inputs));
    }

    fn pose(w: &World, i: usize) -> [Vec3; 2] {
        [w.cameras[i].eye(), w.cameras[i].target()]
    }

    /// `at`이 가로 1280, 세로 720의 전체 화면에 넉넉히 담기는지.
    fn seen([eye, target]: [Vec3; 2], at: Vec3) -> bool {
        let ahead = (target - eye).normalize();
        let right = ahead.cross(Vec3::Y).normalize();
        let to = at - eye;
        let half = 27.5f32.to_radians().tan();
        let (deep, x, y) = (to.dot(ahead), to.dot(right), to.dot(right.cross(ahead)));
        deep > 1.0 && (x / deep).abs() < half * 1280.0 / 720.0 && (y / deep).abs() < half
    }

    /// 구역이 생기기 전의 식을 그대로 옮겨 견준다.
    #[test]
    fn old_floors_keep_their_camera() {
        let levels = PLACES.map(Level::of).into_iter().chain([Level::greybox()]);
        for level in levels {
            let mut w = World::new(level);
            (0..2).for_each(|i| w.join(i));
            let mut old = w.cameras.map(|c| (c.focus, c.dir));
            let place = w.place();
            for _ in 0..1500 {
                w.step([w.bot(0), w.bot(1)]);
                if w.place() != place {
                    break;
                }
                let rival = w.level.floor.as_ref().and_then(Floor::fighting).map(|b| b.pos);
                for (i, (focus, dir)) in old.iter_mut().enumerate() {
                    let p = at(&w, i);
                    let lean = rival.map_or(Vec3::ZERO, |b| ((b - p) * Vec3::new(0.5, 0.0, 0.3)).clamp_length_max(5.0));
                    *focus += (p + lean - *focus) * Vec3::new(0.25, 0.1, 0.25);
                    *dir = dir.lerp(w.level.view(w.level.progress(p)), 0.06).normalize();
                    assert_eq!(pose(&w, i), [*focus - *dir * 10.0 + Vec3::Y * 6.0, *focus + *dir * 5.0 + Vec3::Y * 0.5], "{place:?} {}", w.tick);
                    assert_eq!(w.cameras[i].heading, *dir);
                }
                assert_eq!(w.joined(1.0), 0.0);
            }
        }
    }

    #[test]
    fn views_blend_without_a_jump_and_do_not_flicker() {
        let mut w = world(1, &[(-40.0, 20.0, View::Follow(Vec3::NEG_Z)), (20.0, 80.0, View::Top(Vec3::NEG_Z))]);
        put(&mut w, 0, 19.0, 0.0, 0.0);
        run(&mut w, 60, [IDLE; 2]);
        let (mut turns, mut zone) = (0, w.cameras[0].zone);
        for t in 0..240 {
            // 넘어갔다가 경계로 돌아와 오락가락한다.
            let x = if t < 60 { 19.0 + t as f32 * 0.05 } else { 20.5 + if t / 6 % 2 == 0 { 0.4 } else { -0.4 } };
            put(&mut w, 0, x, 0.0, 0.0);
            let before = pose(&w, 0)[0];
            w.step([IDLE; 2]);
            assert!(pose(&w, 0)[0].distance(before) < 1.5, "{t}");
            turns += u32::from(w.cameras[0].zone != zone);
            zone = w.cameras[0].zone;
        }
        assert_eq!((turns, w.cameras[0].left), (1, 0));
        let [eye, target] = pose(&w, 0);
        assert!((eye.y - target.y - 26.0 * 12f32.to_radians().cos()).abs() < 0.01);
    }

    #[test]
    fn stick_keeps_its_direction_until_let_go() {
        let up = Input { stick: Vec2::Y, ..IDLE };
        let mut w = world(1, &[(-40.0, 20.0, View::Follow(Vec3::X)), (20.0, 80.0, View::Follow(Vec3::NEG_Z))]);
        put(&mut w, 0, 10.0, 0.0, 0.0);
        run(&mut w, 2, [IDLE; 2]);
        // 동쪽을 보는 화면에서 위로 달리다 북쪽을 보는 화면으로 넘어간다.
        run(&mut w, 200, [up, IDLE]);
        assert!(w.cameras[0].zone == Some(1) && at(&w, 0).x > 30.0 && at(&w, 0).z.abs() < 0.01, "{}", at(&w, 0));
        run(&mut w, 1, [IDLE; 2]);
        run(&mut w, 60, [up, IDLE]);
        assert!(at(&w, 0).z < -3.0, "{}", at(&w, 0));
    }

    #[test]
    fn screens_merge_near_and_split_far() {
        let side = View::Side { dir: Vec3::NEG_Z, at: Vec3::ZERO };
        let mut w = world(2, &[(-40.0, 80.0, side)]);
        // 떨어진 거리(가로, 세로)와 그때 한 화면인지.
        for ((wide, tall), one) in [((25.0, 0.0), false), ((21.0, 0.0), false), ((19.0, 0.0), true), ((25.0, 0.0), true), ((27.0, 0.0), false), ((5.0, 12.0), false), ((5.0, 9.0), true), ((5.0, 12.0), true), ((5.0, 14.0), false)] {
            let before = w.merged;
            for t in 0..90 {
                put(&mut w, 0, 0.0, 0.0, 0.0);
                put(&mut w, 1, wide, tall, 0.0);
                w.step([IDLE; 2]);
                let same = pose(&w, 0)[0].distance(pose(&w, 1)[0]) < 0.01;
                // 합칠 때는 두 화면이 같아진 뒤에야 줄이 움직이고, 나눌 때는 바로 줄이 돌아온다.
                assert!(w.joined(1.0) == 0.0 || !one || same, "{wide} {tall} {t}");
                if t == BLEND_TICKS / 2 {
                    assert_eq!(w.joined(1.0) > 0.0, one && before);
                }
            }
            assert_eq!((w.merged, w.joined(1.0)), (one, if one { 1.0 } else { 0.0 }), "{wide} {tall}");
        }
        // 다른 구역에서는 가까워도 나뉘고, 혼자면 합칠 것이 없다.
        let mut w = world(2, &[(-40.0, 20.0, side), (20.0, 80.0, View::Top(Vec3::NEG_Z))]);
        put(&mut w, 0, 17.0, 0.0, 0.0);
        put(&mut w, 1, 23.0, 0.0, 0.0);
        run(&mut w, 90, [IDLE; 2]);
        assert_eq!(w.joined(1.0), 0.0);
        w.leave(1);
        run(&mut w, 90, [IDLE; 2]);
        assert_eq!(w.joined(1.0), 0.0);
    }

    /// 합쳐진 화면에서는 26m와 13m까지 벌어져도 둘 다 보인다.
    #[test]
    fn one_screen_always_shows_both() {
        let views = [View::Follow(Vec3::NEG_Z), View::Follow(Vec3::X), View::Side { dir: Vec3::NEG_Z, at: Vec3::ZERO }, View::Top(Vec3::NEG_Z)];
        for view in views {
            for (x, y, z) in [(20.0, 0.0, 0.0), (0.0, 0.0, 18.0), (-14.0, 9.0, 14.0), (25.5, 0.0, 0.0), (18.0, 12.5, 18.0), (-18.0, 12.5, 18.0), (2.0, 12.5, 0.0)] {
                let mut w = world(2, &[(-40.0, 80.0, view)]);
                let z = if matches!(view, View::Side { .. }) { 0.0 } else { z };
                let mut put_at = |part: f32, speed: f32| {
                    put(&mut w, 0, 20.0, 0.0, -z / 2.0 * part);
                    put(&mut w, 1, 20.0 + x * part, y * part, z / 2.0 * part);
                    // 둘 다 같은 쪽으로 달리는 중이다.
                    w.players.iter_mut().flatten().for_each(|p| p.vel = Vec3::X * speed);
                    w.step([IDLE; 2]);
                };
                // 가까이서 합친 다음 천천히 벌린다.
                (0..80).for_each(|_| put_at(0.3, 0.0));
                (0..200).for_each(|t| put_at((0.3 + t as f32 / 200.0).min(1.0), 12.0));
                assert!(w.merged, "{view:?} {x} {y} {z}");
                for i in 0..2 {
                    assert!(seen(pose(&w, 0), at(&w, i)), "{view:?} {x} {y} {z}: {i} {:?}", pose(&w, 0));
                }
            }
        }
    }

    #[test]
    fn camera_stays_out_of_walls() {
        let mut w = world(1, &[(-40.0, 80.0, View::Follow(Vec3::X))]);
        // 뒤가 넓게 트인 곳에서는 제자리에, 벽 앞에서는 벽 앞에 선다.
        put(&mut w, 0, 0.0, 0.0, 0.0);
        run(&mut w, 60, [IDLE; 2]);
        assert!((at(&w, 0).x - pose(&w, 0)[0].x - 14.0).abs() < 0.05);
        put(&mut w, 0, -33.0, 0.0, 0.0);
        w.cameras[0].cut = true;
        for t in 0..400 {
            let stick = Vec2::from_angle(t as f32 * 0.05) * 0.8;
            w.step([Input { stick, ..IDLE }, IDLE]);
            let eye = pose(&w, 0)[0];
            assert!(eye.x > -40.0 && w.level.blocks.iter().all(|b| b.look == Look::Unseen || b.push_out(eye, 0.1).is_none()), "{t} {eye}");
            assert!(eye.distance(at(&w, 0)) > 1.0, "{t} {eye}");
        }
    }

    #[test]
    fn leaving_a_wall_for_a_fixed_view_cuts_instead_of_blending() {
        let fixed = View::Fixed { eye: Vec3::new(25.0, 20.0, 15.0), target: Vec3::ZERO };
        for (walled, left) in [(false, true), (true, false)] {
            let mut w = world(1, &[(-40.0, 0.0, View::Follow(Vec3::NEG_Z)), (0.0, 80.0, fixed)]);
            if walled {
                w.level.wall(Vec3::new(-10.0, 0.0, 3.0), Vec3::new(10.0, 12.0, 4.0), Look::Prop);
            }
            put(&mut w, 0, -1.5, 0.0, 0.0);
            run(&mut w, 60, [IDLE; 2]);
            put(&mut w, 0, 2.0, 0.0, 0.0);
            w.step([IDLE; 2]);
            assert_eq!(w.cameras[0].left > 0, left);
            assert_eq!(pose(&w, 0)[0] == w.prev_cameras[0].eye(), walled);
        }
    }

    #[test]
    fn side_view_gathers_people_on_one_plane() {
        let mut w = world(1, &[(-40.0, 80.0, View::Side { dir: Vec3::NEG_Z, at: Vec3::Z * 2.0 })]);
        put(&mut w, 0, 0.0, 0.0, 6.0);
        run(&mut w, 2, [IDLE; 2]);
        // 스틱이 20도 어긋나도 깊이는 흐트러지지 않는다.
        let stick = Vec2::from_angle(20f32.to_radians());
        run(&mut w, 200, [Input { stick, ..IDLE }, IDLE]);
        assert!(at(&w, 0).x > 15.0 && (at(&w, 0).z - 2.0).abs() < 0.3, "{}", at(&w, 0));
        assert!((pose(&w, 0)[0].z - 20.0).abs() < 0.01);
    }

    /// 멀리서 열리는 문은 화면이 가서 비추고, 그동안 사람과 시계는 멈춘다.
    #[test]
    fn far_gate_is_shown_once_and_the_view_comes_back() {
        for (far, dash) in [(40.0, false), (40.0, true), (3.0, false)] {
            let mut w = world(1, &[(-40.0, 80.0, View::Side { dir: Vec3::NEG_Z, at: Vec3::ZERO })]);
            put(&mut w, 0, 0.0, 0.0, 0.0);
            w.level.shut(far, 5);
            w.level.switch(crate::level::SwitchKind::Lock, 5, Vec3::new(0.0, 0.0, 30.0));
            run(&mut w, 60, [IDLE; 2]);
            let before = pose(&w, 0);
            w.level.switches.last_mut().unwrap().on_until = u32::MAX;
            w.step([IDLE; 2]);
            assert_eq!(w.paused(), far > SHOW_NEAR);
            let (tick, mut seen_gate, mut steps) = (w.tick, false, 0);
            while w.paused() {
                w.step([Input { dash: dash && steps > 50, ..IDLE }, IDLE]);
                steps += 1;
                seen_gate |= seen(pose(&w, 0), Vec3::new(far, 1.5, 0.0));
                assert!(w.tick == tick && steps < 200);
            }
            assert_eq!(seen_gate, far > SHOW_NEAR);
            assert!(!dash || steps < 90, "{steps}");
            run(&mut w, 60, [IDLE; 2]);
            assert!(!w.paused() && w.level.gates.last().unwrap().t == 1.0);
            assert!(pose(&w, 0)[0].distance(before[0]) < 0.1);
        }
    }

    #[test]
    fn joining_during_a_show_returns_to_the_new_player() {
        let mut w = world(1, &[(-40.0, 80.0, View::Side { dir: Vec3::NEG_Z, at: Vec3::ZERO })]);
        put(&mut w, 0, 60.0, 0.0, 0.0);
        w.level.shut(20.0, 5);
        w.level.switch(crate::level::SwitchKind::Lock, 5, Vec3::new(0.0, 0.0, 30.0));
        run(&mut w, 60, [IDLE; 2]);
        w.level.switches.last_mut().unwrap().on_until = u32::MAX;
        run(&mut w, 40, [IDLE; 2]);
        assert!(w.paused());
        w.join(1);
        while w.paused() {
            w.step([IDLE; 2]);
        }
        assert!((pose(&w, 1)[1].x - at(&w, 1).x).abs() < 3.0, "{} {}", pose(&w, 1)[1], at(&w, 1));
    }

    /// 옆에서 보는 곳에서는 사람이 비킬 수 없으므로 적도 공도 깊이로 움직이지 않는다.
    #[test]
    fn everything_in_a_side_view_stays_on_the_plane() {
        use crate::level::EnemyKind;
        let mut w = world(1, &[(-40.0, 80.0, View::Side { dir: Vec3::NEG_Z, at: Vec3::ZERO })]);
        put(&mut w, 0, 0.0, 0.0, 0.0);
        w.level.add_enemy(EnemyKind::Spiky, Vec3::new(30.0, 0.6, 0.0), Vec3::Z);
        w.level.add_enemy(EnemyKind::Chaser, Vec3::new(5.0, 0.6, 0.0), Vec3::Z);
        w.lull(1);
        w.level.enemies[1].alive = false;
        run(&mut w, 30, [IDLE; 2]);
        w.level.enemies[1].ball.as_mut().unwrap().roll = Some(Vec3::new(1.0, 0.0, 1.0).normalize());
        for t in 0..60 {
            w.step([IDLE; 2]);
            assert!(w.level.enemies.iter().all(|e| e.pos.z.abs() < 0.01), "{t}");
        }
        assert!(w.level.enemies[1].pos.x > 15.0);
    }

    #[test]
    fn camera_leads_a_run_and_a_long_fall() {
        let mut w = world(1, &[(-40.0, 80.0, View::Side { dir: Vec3::NEG_Z, at: Vec3::ZERO })]);
        put(&mut w, 0, -20.0, 0.0, 0.0);
        run(&mut w, 200, [Input { stick: Vec2::X, ..IDLE }, IDLE]);
        let ahead = pose(&w, 0)[1].x - at(&w, 0).x;
        assert!((4.0..=LEAD).contains(&ahead), "{ahead}");
        // 평범한 점프에는 밑을 비추지 않고, 오래 떨어지면 몸보다 아래를 비춘다.
        put(&mut w, 0, 0.0, 0.0, 0.0);
        run(&mut w, 60, [IDLE; 2]);
        for _ in 0..70 {
            w.step([Input { jump: true, ..IDLE }, IDLE]);
            assert!(w.cameras[0].lead.y == 0.0);
        }
        put(&mut w, 0, 0.0, 50.0, 0.0);
        w.cameras[0].cut = true;
        run(&mut w, 80, [IDLE; 2]);
        assert!(at(&w, 0).y > 5.0 && pose(&w, 0)[1].y < at(&w, 0).y - 1.0, "{} {}", pose(&w, 0)[1], at(&w, 0));
    }

    #[test]
    fn calm_setting_keeps_only_follow_and_side() {
        let fixed = View::Fixed { eye: Vec3::new(0.0, 9.0, 15.0), target: Vec3::ZERO };
        let side = View::Side { dir: Vec3::NEG_Z, at: Vec3::ZERO };
        for (view, calm) in [(View::Top(Vec3::X), View::Follow(Vec3::X)), (fixed, View::Follow(Vec3::NEG_Z)), (side, side)] {
            let mut w = world(1, &[(-40.0, 80.0, view)]);
            assert_eq!(w.view(0), Some(view));
            w.calm = true;
            assert_eq!(w.view(0), Some(calm));
        }
    }
}
