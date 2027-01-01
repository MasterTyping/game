//! 연출. 문을 지나고, 멀리서 무엇이 열리고, 능력을 배우고, 이야기를 나누는 동안 규칙을 멈추고 화면 하나로 보여 준다.
//!
//! 눈은 비출 것을 둘러싼 구면 위에서 다가가고 돌고 오른다. 자리가 벽에 막히면 옆으로 돌거나 다가간 자리를 고른다.

use glam::{Quat, Vec3};

use crate::camera::{Pose, smooth};
use crate::castle::{Floor, Place};
use crate::garden::{HALVES, MAZE, MILL};
use crate::heart::isles;
use crate::keep::{AXIS, COURT, court};
use crate::level::{Block, Gate, Level, Look, SwitchKind};
use crate::rpg::Event;
use crate::story::{FALL, Scene, Speaker, Talk};
use crate::folk::Who;
use crate::{Input, Player, RADIUS, World, tale};

/// 열리는 것을 한 곳, 두 곳, 세 곳으로 나눠 비출 때 한 곳을 비추는 틱. 높이 이어진 것은 1m마다 조금 늦게 열리고 그만큼 더 비춘다.
const GATE: [u32; 3] = [112, 74, 58];
const CLIMB: f32 = 1.5;
const CLIMB_MOST: f32 = 36.0;
/// 배운 능력과 드러난 문을 비추는 틱.
const LEARN: u32 = 104;
const SECRET: u32 = 112;
/// 놀던 화면으로 섞어 돌아가는 틱. 다 돌아간 다음에 놓아준다.
pub const BACK: u32 = 20;
/// 일을 벌이느라 누른 버튼으로 곧바로 서두르지 않는다.
pub(crate) const GRACE: u32 = 10;
/// 서두르면 한 번에 가는 틱.
const RUSH: u32 = 3;
/// 옆이나 위로 이보다 떨어진 것은 다른 컷으로 비춘다.
const APART: [f32; 2] = [9.0, 14.0];
/// 이 안에서 열리면 보던 화면에 이미 들어 있다.
const NEAR: f32 = 8.0;
/// 놀던 눈에서 이보다 멀면 날아가지 않고 자른다.
const LEAP: f32 = 14.0;
/// 새 자리의 눈이 이보다 멀면 등 뒤에서 물러나 닿기에는 너무 빠르다.
const SETTLE: f32 = 24.0;
/// 눈과 벽 사이의 틈과, 흐려진 채 화면을 덮는 문과 소품 사이의 틈, 눈이 바닥에서 떨어지는 높이.
const GAP: f32 = 0.3;
const CLEAR: f32 = 0.6;
const LOW: f32 = 0.45;
/// 마주 서서 말하는 거리.
const FACE: f32 = 6.0;
/// 카메라가 자리를 살피는 점의 수.
const STEPS: u32 = 8;
/// 원소 도둑의 구슬이 화면을 덮지 않게 비켜 갈 반지름. 그려진 받침보다 조금 넓다.
const GLOBE: f32 = 5.5;

/// 화면을 자르고 보여 줄 만한 일.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Cue {
    /// 이 번호의 문과 다리가 열린다. 떨어져 있으면 몇 번째 곳인지도 적는다.
    Gate(usize, usize),
    Learned,
    /// 숨은 문이 드러났다.
    Secret(Vec3),
    /// 이미 들은 말이라 대화 없이 끝나는 보스가 쓰러졌다.
    Fallen,
}

/// 열리는 것이 보이는 자리와, 바라볼 앞쪽과, 문이나 다리면 `Level::gates`의 번호.
type Spot = (Vec3, Option<Vec3>, Option<usize>);

/// 눈이 움직이는 한 컷.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Take {
    /// 도는 가운데와, 거기서 눈이 있는 수평 방향.
    pivot: Vec3,
    front: Vec3,
    /// 처음과 끝의 옆으로 돈 각, 올라간 각, 거리.
    eye: [Vec3; 2],
    look: [Vec3; 2],
    lens: [f32; 2],
    /// 눈이 내려가는 가장 낮은 높이.
    low: f32,
    /// 움직이기 전에 머무는 틱과 움직이는 틱.
    wait: u32,
    all: u32,
}

impl Take {
    fn at(&self, now: f32) -> Pose {
        let part = smooth(((now - self.wait as f32) / self.all as f32).clamp(0.0, 1.0));
        let [yaw, pitch, far] = self.eye[0].lerp(self.eye[1], part).to_array();
        let eye = self.pivot + (Quat::from_rotation_y(yaw) * self.front * pitch.cos() + Vec3::Y * pitch.sin()) * far;
        Pose { eye: eye.with_y(eye.y.max(self.low)), target: self.look[0].lerp(self.look[1], part), lens: self.lens[0] + (self.lens[1] - self.lens[0]) * part, roll: 0.0 }
    }

    /// 두 자리 사이를 옮겨 가는 눈.
    fn between(eyes: [Vec3; 2], look: [Vec3; 2], lens: [f32; 2], all: u32) -> Self {
        let pivot = look[0].midpoint(look[1]);
        let front = (eyes[1] - pivot).with_y(0.0).normalize_or(Vec3::Z);
        let eye = eyes.map(|e| {
            let (off, flat) = (e - pivot, (e - pivot).with_y(0.0));
            Vec3::new(front.cross(flat).y.atan2(front.dot(flat)), off.y.atan2(flat.length()), off.length())
        });
        Self { pivot, front, eye, look, lens, low: f32::NEG_INFINITY, wait: 0, all }
    }

    /// 옆으로 `turn`만큼 더 돌고 `up`만큼 더 오른 자리.
    fn aside(self, turn: f32, up: f32) -> Self {
        Self { eye: self.eye.map(|e| e + Vec3::new(turn, up, 0.0)), ..self }
    }

    /// 좌우를 뒤집은 자리.
    fn mirrored(self) -> Self {
        Self { eye: self.eye.map(|e| e.with_x(-e.x)), ..self }
    }

    fn closer(self, part: f32) -> Self {
        Self { eye: self.eye.map(|e| e.with_z(e.z * part)), ..self }
    }

    /// 움직이지 않는다.
    fn still(self) -> Self {
        Self { eye: [self.eye[1]; 2], look: [self.look[1]; 2], lens: [self.lens[1]; 2], ..self }
    }
}

/// 지금 보여 주는 것과 차례를 기다리는 것.
#[derive(Default)]
pub(crate) struct Cinema {
    cues: Vec<Cue>,
    /// 규칙을 멈추고 비추는 일과 흐른 틱, 서두르는지.
    reel: Option<(Cue, u32, bool)>,
    /// 이 층에서 이미 비춘 문. 다시 건드려도 되풀이하지 않는다.
    pub(crate) shown: Vec<usize>,
    take: Option<Take>,
    /// 이 컷이 시작된 뒤 흐른 틱과 지난 틱의 값.
    ticks: [u32; 2],
    /// 놀던 화면과 섞지 않고 자른다.
    cut: bool,
    /// 지금 비추는 말하는 이.
    /// 옷을 갈아입느라 말이 없으면 `None`이다.
    /// 얼굴이 아니라 다른 것을 비추면 그것이 있는 자리도 적는다.
    framed: Option<(Scene, Option<Speaker>, Option<tale::Look>)>,
}

impl Cinema {
    /// 비출 차례를 기다리는 문. 화면이 갈 때까지 움직이지 않는다.
    pub(crate) fn holds(&self, gate: &Gate) -> bool {
        gate.latch && self.cues.iter().any(|c| matches!(c, Cue::Gate(group, _) if *group == gate.group))
    }

    pub(crate) fn drop_cues(&mut self) {
        self.cues.clear();
    }

    pub(crate) fn filming(&self) -> bool {
        self.reel.is_some()
    }
}

/// 말하는 이의 몸.
#[derive(Clone, Copy)]
struct Body {
    foot: Vec3,
    tall: f32,
    front: Vec3,
}

impl Body {
    fn head(&self) -> Vec3 {
        self.foot + Vec3::Y * self.tall * 0.8
    }
}

/// 새로 누른 버튼이 있는지.
pub(crate) fn pressed(players: &[Option<Player>; 2], inputs: [Input; 2]) -> bool {
    let new = |(p, now): (&Option<Player>, Input)| p.as_ref().is_some_and(|p| now.jump && !p.held.jump || now.attack && !p.held.attack || now.special && !p.held.special || now.dash && !p.held.dash);
    players.iter().zip(inputs).any(new)
}

impl World {
    /// 연출이 비추는 화면. 없으면 저마다 놀던 화면을 본다.
    pub fn cinema(&self, t: f32) -> Option<Pose> {
        let [now, before] = self.cinema.ticks.map(|n| n as f32);
        self.cinema.take.filter(|_| self.paused()).map(|take| take.at(before + (now - before) * t))
    }

    /// 놀던 화면과 연출 사이를 섞지 않고 자르는지.
    pub fn cuts(&self) -> bool {
        self.cinema.cut
    }

    /// 능력을 배워 기뻐하는 중인지.
    pub fn cheering(&self) -> bool {
        self.cinema.reel.is_some_and(|r| r.0 == Cue::Learned)
    }

    /// 진 보스를 비추는 중이면 쓰러진 뒤의 틱.
    pub fn falling(&self) -> Option<u32> {
        let reel = self.cinema.reel.filter(|r| r.0 == Cue::Fallen).map(|r| r.1);
        self.talk.as_ref().and_then(Talk::fallen).or(reel)
    }

    /// 보스가 쓰러진 틱에 곧바로 보스를 비춘다. 한 틱이라도 놀던 화면이 끼면 마지막 한 방이 화면 밖에서 터진다.
    pub(crate) fn film_fall(&mut self) {
        if self.talk.is_none() {
            self.cinema.cues.insert(0, Cue::Fallen);
            self.next_reel();
        } else {
            self.frame_talk();
        }
        self.cinema.cut = true;
    }

    /// 컷을 바꾼다. 놀던 눈에서 멀거나 벽 너머면 자르고, 차분한 화면에서는 움직이지도 날아가지도 않는다.
    pub(crate) fn film(&mut self, take: Option<Take>) {
        let take = take.map(|k| if self.calm { k.still() } else { k });
        if let Some(k) = take {
            let from = self.players.iter().position(Option::is_some).map_or(Vec3::ZERO, |i| self.cameras[i].eye());
            let far = |now: u32| {
                let eye = k.at(now as f32).eye;
                eye.distance(from) > LEAP || self.level.open(from, eye, None) < 1.0
            };
            self.cinema.cut = self.calm || far(0) || far(k.wait + k.all);
        }
        (self.cinema.take, self.cinema.ticks) = (take, [0; 2]);
    }

    /// 연출이 끝났거나 지워졌으면 비추던 것을 거둔다.
    pub(crate) fn unfilm(&mut self) {
        (self.cinema.take, self.cinema.framed) = (None, None);
    }

    pub(crate) fn roll(&mut self, by: u32) {
        let now = self.cinema.ticks[0];
        self.cinema.ticks = [now + by, now];
    }

    /// 보여 줄 만한 일을 차례에 넣는다. 보스전에서는 멈추지 않는다.
    pub(crate) fn cue(&mut self, cue: Cue) {
        let fighting = self.level.floor.as_ref().is_none_or(|f| f.fighting().is_some());
        if !fighting && !self.cinema.cues.contains(&cue) {
            self.cinema.cues.push(cue);
        }
    }

    /// `group`이 여는 것이 누군가에게서 멀면 비출 차례에 넣는다.
    pub(crate) fn show_off(&mut self, group: usize) {
        let beat = self.level.floor.as_ref().and_then(|f| f.beats.iter().find(|b| b.0 == group)).copied();
        // 0틱이라 적은 무리는 여는 일이 곧 눈앞에서 벌어지므로 따로 비추지 않는다.
        if beat.is_some_and(|b| b.2 == 0) {
            return;
        }
        if let Some((_, view, ticks)) = beat.filter(|_| !self.cinema.shown.contains(&group)) && self.moment(view, ticks) {
            return self.cinema.shown.push(group);
        }
        let parts = self.parts(group);
        // 바퀴에 탄 사람은 빗장을 이미 마주 보고 있다.
        let riding = self.level.floor.as_ref().and_then(|f| f.wheel.as_ref()).is_some_and(|w| w.aboard.contains(&true));
        let far = |p: &Player| p.active() && !riding && !parts.iter().flatten().any(|s| s.0.distance(p.pos) < NEAR);
        if !parts.is_empty() && !self.cinema.shown.contains(&group) && self.players.iter().flatten().any(far) {
            self.cinema.shown.push(group);
            (0..parts.len()).for_each(|n| self.cue(Cue::Gate(group, n)));
        }
    }

    /// `group`이 여는 문과 다리를 가까이 모인 것끼리 묶는다. 다른 방은 그리지 않으므로 뺀다.
    fn parts(&self, group: usize) -> Vec<Vec<Spot>> {
        let Some(floor) = &self.level.floor else { return vec![] };
        let room = self.room();
        // 줄기나 벽 속에서 나오는 다리는 나온 자리에서 보인다. 걷히는 막은 벽에 닿아 있어도 있던 자리에서 보인다.
        let buried = |g: &Gate| self.level.blocks[g.block].look != Look::Barrier && self.level.blocks.iter().any(|b| !matches!(b.look, Look::Gate(_)) && b.overlap(g.closed, 0.01).is_some());
        let gates = self.level.gates.iter().enumerate().filter(|(_, g)| g.group == group && self.level.blocks[g.block].look != Look::Unseen).map(|(n, g)| (if buried(g) { g.open } else { g.spot() }, self.gate_front(g), Some(n)));
        let doors = floor.passages.iter().filter(|d| d.group == Some(group)).flat_map(|d| d.ends).map(|(at, out)| (at + Vec3::Y * 1.5, Some(out), None));
        let mut parts: Vec<Vec<Spot>> = vec![];
        for spot in gates.chain(doors).filter(|s| room.is_none_or(|n| floor.room(s.0) == n)) {
            let near = |s: &Spot| { let gap = (s.0 - spot.0).abs(); gap.with_y(0.0).length() < APART[0] && gap.y < APART[1] };
            match parts.iter_mut().find(|p| p.iter().any(near)) {
                Some(part) => part.push(spot),
                None => parts.push(vec![spot]),
            }
        }
        parts
    }

    /// 세운 문은 사람이 있는 쪽에서 마주 본다. 다 열리면 그 너머의 길이 보인다. 누운 다리는 `None`이다.
    fn gate_front(&self, gate: &Gate) -> Option<Vec3> {
        let half = self.level.blocks[gate.block].half;
        let front = if half.x < half.z { Vec3::X } else { Vec3::Z };
        let near = self.players.iter().flatten().map(|p| p.pos - gate.closed).min_by(|a, b| a.length().total_cmp(&b.length()))?;
        (half.y > half.x.min(half.z)).then(|| front * 1f32.copysign(near.dot(front)))
    }

    /// 이 문들이 움직이면 멈춰 선 사람을 밀거나 떨어뜨리는지.
    fn shoves(&self, spots: &[Spot]) -> bool {
        spots.iter().filter_map(|s| s.2).any(|n| {
            let gate = &self.level.gates[n];
            let block = &self.level.blocks[gate.block];
            let deep = |b: &Block, p: &Player| b.overlap(p.pos, RADIUS).map_or(0.0, |o| o.1);
            self.players.iter().flatten().filter(|p| p.active()).any(|p| {
                block.holds(p.pos) || (0..=STEPS).any(|k| deep(&Block { center: gate.closed.lerp(gate.open, k as f32 / STEPS as f32), ..*block }, p) > deep(block, p) + 0.05)
            })
        })
    }

    /// 비출 일이 있으면 규칙을 멈추고 `true`. 끝나면 다음 일로 넘어간다.
    pub(crate) fn step_reel(&mut self, inputs: [Input; 2]) -> bool {
        if self.menu.is_some() {
            return false;
        }
        self.next_reel();
        let Some((cue, before, hurry)) = self.cinema.reel else { return false };
        // 싸우느라 누르던 버튼이 마지막 한 방을 넘기지 않게 한다.
        let hurry = hurry || cue != Cue::Fallen && before > GRACE && pressed(&self.players, inputs);
        let by = if hurry { RUSH } else { 1 };
        let ticks = before + by;
        self.hold(inputs);
        self.roll(by);
        self.cinema.reel = Some((cue, ticks, hurry));
        let end = self.length(cue);
        if let Cue::Gate(group, part) = cue {
            let spots = self.parts(group).into_iter().nth(part).unwrap_or_default();
            let gates: Vec<usize> = spots.iter().filter_map(|s| s.2).collect();
            let low = gates.iter().fold(f32::INFINITY, |low, &n| low.min(self.level.gates[n].closed.y));
            // 한 곳만 비추면 천천히 열어, 다 열린 빈자리를 오래 보지 않게 한다.
            let slow = end >= GATE[0];
            for now in before..ticks {
                // 아래부터 차례로 열린다.
                let late = |g: &Gate| (if slow { 18 } else { 8 }) + ((g.closed.y - low) * CLIMB).clamp(0.0, CLIMB_MOST) as u32;
                self.step_gates(|n, g| gates.contains(&n) && now >= late(g) && !(slow && now % 3 == 0));
            }
        }
        if ticks >= end {
            self.cinema.take = None;
        }
        // 자르는 컷은 바로 놓아주고, 섞는 컷은 돌아간 다음에 놓아준다.
        if ticks >= end + if self.cinema.cut || !self.cinema.cues.is_empty() { 0 } else { BACK } {
            self.cinema.reel = None;
            // 놀던 화면이 한 틱 끼어들지 않게 곧바로 잇는다.
            self.next_reel();
        }
        true
    }

    /// 비추는 일이 없으면 차례를 기다리는 일을 시작한다.
    fn next_reel(&mut self) {
        while self.cinema.reel.is_none() && !self.cinema.cues.is_empty() {
            let cue = self.cinema.cues.remove(0);
            if let Some(take) = self.compose(cue) {
                self.film(Some(take));
                // 기뻐하는 사람 말고는 화면이 옮겨 가는 사이에 볼 것을 놓친다.
                self.cinema.cut |= cue != Cue::Learned;
                self.cinema.reel = Some((cue, 0, false));
            }
        }
    }

    /// 한 일을 비추는 틱.
    fn length(&self, cue: Cue) -> u32 {
        match cue {
            Cue::Gate(group, part) => {
                let parts = self.parts(group);
                let (low, high) = parts.get(part).into_iter().flatten().fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), s| (a.min(s.0.y), b.max(s.0.y)));
                GATE[parts.len().clamp(1, 3) - 1] + ((high - low) * CLIMB).clamp(0.0, CLIMB_MOST) as u32
            }
            Cue::Learned => LEARN,
            Cue::Secret(_) => SECRET,
            Cue::Fallen => FALL,
        }
    }

    /// 한 일을 비출 컷. 비출 것이 없으면 `None`이다.
    fn compose(&self, cue: Cue) -> Option<Take> {
        let floor = self.level.floor.as_ref().filter(|f| f.fighting().is_none())?;
        let all = self.length(cue);
        match cue {
            Cue::Gate(group, part) => {
                let spots = self.parts(group).into_iter().nth(part).filter(|s| !self.shoves(s))?;
                if floor.place == Place::Keep && self.room() == Some(COURT) && group == court::HUNG {
                    // 회랑의 창살은 그것을 끌어 올리며 떨어지는 추까지 한 화면에 담는다. 어디서 풀었든 같은 자리에서 본다.
                    let pivot = AXIS[COURT] + court::GRATES[1] + Vec3::new(0.0, 5.4, 1.0);
                    return Some(Take { pivot, front: Vec3::X, eye: [Vec3::new(-0.46, 0.10, 12.6), Vec3::new(-0.36, 0.05, 11.6)], look: [pivot; 2], lens: [60.0; 2], low: f32::NEG_INFINITY, wait: 0, all });
                }
                let out = spots.first()?.1;
                let (low, high) = spots.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), s| (a.min(s.0), b.max(s.0)));
                let middle = low.midpoint(high);
                // 옆으로 늘어선 것은 다 담기게 물러서고, 높이 이어진 것은 아래부터 훑는다.
                let wide = (high - low).with_y(0.0).length();
                let front = out.unwrap_or_else(|| self.approach(floor, middle));
                let big = spots.iter().filter_map(|s| s.2).map(|n| self.level.blocks[self.level.gates[n].block].half.length()).fold(0.0, f32::max);
                let far = (big * 2.4).max(8.5) + wide * 0.8 + (high.y - low.y) * 0.35;
                let look = [low.y, high.y].map(|y| middle.with_y(y));
                let take = Take { pivot: middle, front, eye: [Vec3::new(0.62, 0.30, far * 1.3), Vec3::new(0.38, 0.16, far)], look, lens: [52.0, 46.0], low: f32::NEG_INFINITY, wait: 0, all };
                let turns = if spots[0].2.is_none() { &[0.0, 0.4, -0.35][..] } else { &[0.0, 0.4, -0.35, 0.8, 1.4, 2.2, 3.0][..] };
                // 천장이 낮은 단 밑의 문은 눈높이에서야 보인다. 트인 자리가 없을 때에만 여기까지 온다.
                let low = turns.iter().flat_map(|&turn| [take.aside(turn, -0.24), take.mirrored().aside(-turn, -0.24)]);
                Some(self.place_eye(take, Some(group), true, &around(take, turns).into_iter().chain(low).collect::<Vec<_>>()))
            }
            // 좁은 회랑에서는 옆으로 돌 데가 없어 거의 정면에서 물러서지 않고 본다.
            Cue::Learned if floor.place == Place::Glass && self.room() == Some(crate::glass::GALLERY) => Some(self.heroes_shot(self.learner()?, all, |t| Take { eye: [Vec3::new(0.40, 0.12, t.eye[1].z * 1.15), Vec3::new(0.18, 0.16, t.eye[1].z)], ..t })),
            Cue::Learned => Some(self.heroes_take(self.learner()?, all)),
            Cue::Fallen => self.fall_take(floor.place),
            Cue::Secret(at) => {
                let near = |d: &&crate::castle::Door| d.pos.distance(at) < 6.0;
                let foot = floor.doors.iter().find(near).map_or(at - Vec3::Y * 1.9, |d| d.pos);
                let look = [foot + Vec3::Y * 1.6, foot + Vec3::Y * 1.9];
                let take = Take { pivot: foot + Vec3::Y * 1.7, front: Vec3::Z, eye: [Vec3::new(0.75, 0.10, 9.5), Vec3::new(0.18, -0.06, 5.6)], look, lens: [54.0, 46.0], low: foot.y + LOW, wait: 0, all: all - 16 };
                Some(self.place_eye(take, None, true, &around(take, &[0.0, 0.3, -0.3, 0.6, -0.6])))
            }
        }
    }

    /// 문이나 다리가 보이던 쪽. 사람이 있는 쪽으로 조금 돈다.
    fn approach(&self, floor: &Floor, at: Vec3) -> Vec3 {
        let dir = floor.zones.iter().find(|z| at.cmpge(z.low).all() && at.cmple(z.high).all()).map_or_else(|| self.level.view(self.level.progress(at)), |z| z.view.dir(at));
        -dir.with_y(0.0).normalize_or(Vec3::NEG_Z)
    }

    /// 배운 사람. 구슬에 가장 가까운 사람이다.
    fn learner(&self) -> Option<Body> {
        let at = self.notices.iter().rev().find(|n| matches!(n.event, Event::Learned(_))).map_or(Vec3::ZERO, |n| n.pos);
        let who = (0..2).filter(|&i| self.players[i].is_some());
        let far = |i: usize| self.players[i].as_ref().map_or(f32::INFINITY, |p| p.pos.distance(at) + if p.active() { 0.0 } else { 1000.0 });
        self.hero(who.min_by(|&a, &b| far(a).total_cmp(&far(b)))?)
    }

    fn hero(&self, i: usize) -> Option<Body> {
        self.players[i].as_ref().map(|p| Body { foot: p.pos - Vec3::Y * RADIUS, tall: 1.7, front: p.facing })
    }

    /// 사람을 앞에서 낮게 돌며 다가간다. 곁에 있는 동료도 함께 담는다.
    fn heroes_take(&self, body: Body, all: u32) -> Take {
        self.heroes_shot(body, all, |take| take)
    }

    /// `turn`으로 움직임을 바꾼 `heroes_take`.
    fn heroes_shot(&self, body: Body, all: u32, turn: impl Fn(Take) -> Take) -> Take {
        let feet: Vec<Vec3> = (0..2).filter_map(|i| self.hero(i)).map(|b| b.foot).filter(|f| f.distance(body.foot) < FACE).collect();
        let middle = feet.iter().sum::<Vec3>() / feet.len().max(1) as f32;
        let apart = feet.iter().map(|f| f.distance(middle)).fold(0.0, f32::max) * 2.0;
        let (pivot, far) = (middle + Vec3::Y * 1.1, 3.9 + apart * 0.9);
        let take = turn(Take { pivot, front: body.front, eye: [Vec3::new(1.15, 0.02, far * 1.3), Vec3::new(0.35, 0.13, far)], look: [pivot, pivot + Vec3::Y * 0.1], lens: [50.0, 46.0], low: body.foot.y + LOW, wait: 0, all });
        let mut places = around(take, &[0.0, 0.7, 1.4, 2.2]);
        if let [a, b] = feet[..] && (self.place() == Place::Roof && self.room() == Some(2) || self.place().remade() && self.talk.is_some()) {
            // 기둥을 비키다 둘이 한 줄로 겹치는 자리에 서지 않는다. 앞의 두 방은 이미 고른 자리 그대로 둔다.
            let lined = |eye: Vec3| (b - a).with_y(0.0).reject_from((eye - a).with_y(0.0)).length() < 0.7;
            places.sort_by_key(|k| (0..=STEPS).filter(|&n| lined(k.at(k.wait as f32 + k.all as f32 * n as f32 / STEPS as f32).eye)).count());
        }
        self.place_eye(take, None, false, &places)
    }

    /// 문으로 걸어 들어가는 뒷모습을 낮게 따라간다.
    pub(crate) fn walk_in(&self, door: Vec3, out: Vec3, all: u32) -> Option<Take> {
        let here = |p: &&Player| p.pos.distance(door) < NEAR;
        self.players.iter().flatten().find(here)?;
        let side = self.players.iter().flatten().filter(here).map(|p| (p.pos - door).dot(out.cross(Vec3::Y))).sum::<f32>();
        // 사람이 선 쪽의 반대편 어깨 너머로 문을 본다.
        let turn = 0.42f32.copysign(side + 0.01);
        let look = [door + Vec3::Y * 1.75, door + Vec3::Y * 1.95 - out * 0.6];
        let take = Take { pivot: door + Vec3::Y * 1.5, front: out, eye: [Vec3::new(turn, -0.05, 7.2), Vec3::new(turn * 0.55, -0.13, 4.6)], look, lens: [54.0, 48.0], low: door.y + LOW, wait: 0, all };
        Some(self.place_eye(take, None, false, &around(take, &[0.0, 0.3, -0.3])))
    }

    /// 새 자리에 선 사람의 등 뒤 낮은 곳에서 놀던 화면으로 물러난다. 놀던 화면이 멀거나 물러날 길이 막히면 걸어 나오는 앞모습을 비추고 자른다.
    /// 너새의 지붕에서는 층계의 머리가 돌단의 다리 사이라 가까이서는 늘 가린다. 놀던 화면이 처음부터 너새와 둘을 함께 담는다.
    pub(crate) fn walk_out(&self, wait: u32, all: u32) -> Option<Take> {
        let i = self.players.iter().position(Option::is_some).filter(|_| !self.calm && !crate::garden::nest::here(self))?;
        let (body, to) = (self.hero(i)?, self.cameras[i].pose());
        let pivot = body.foot + Vec3::Y * 1.1;
        let off = to.eye - pivot;
        let (flat, far) = (off.with_y(0.0), off.length());
        let front = flat.try_normalize().unwrap_or(-body.front);
        let pitch = off.y.atan2(flat.length());
        let start = Vec3::new(0.0, (pitch - 0.6).max(pitch.min(0.06)), (far * 0.5).min(5.5));
        let look = [pivot - front * 3.0 + Vec3::Y * 0.5, to.target];
        let take = Take { pivot, front, eye: [start, Vec3::new(0.0, pitch, far)], look, lens: [to.lens.min(52.0), to.lens], low: f32::NEG_INFINITY, wait, all };
        if far < SETTLE && self.fit(&take, None, &self.veils(pivot, false)) >= 1.0 {
            return Some(take);
        }
        // 다가가는 대신 앞에서 물러난다.
        Some(self.heroes_shot(body, all, |take| Take { eye: [take.eye[1], take.eye[0].with_x(0.75)], lens: [46.0, 52.0], wait, ..take }))
    }

    /// 지금 대사를 하는 이를 비춘다. 같은 이가 이어 말하면 컷도 이어진다.
    pub(crate) fn frame_talk(&mut self) {
        let Some(talk) = &self.talk else { return self.unfilm() };
        let (scene, waiting) = (talk.scene, talk.wait > 0);
        let staged = crate::keep::tale::frame(scene, talk.at(), waiting).map(|f| (crate::keep::AXIS[crate::keep::CELLAR], f));
        if let Some((own, f)) = staged.or_else(|| (scene == Scene::Supper).then(|| (Vec3::ZERO, crate::keep::supper::frame(talk.at(), talk.wait)))).or_else(|| crate::well::frame(scene, talk.at()).or_else(|| crate::summit::tale::frame(scene, talk.at())).map(|f| (Vec3::ZERO, f))) {
            let key = Some((scene, None, Some((own + f.eye[1], Some(f.look[1].to_array())))));
            if self.cinema.framed != key {
                self.cinema.framed = key;
                self.film(Some(Take::between(f.eye.map(|p| own + p), f.look.map(|p| own + p), f.lens, f.all)));
                self.cinema.cut = true;
            }
            return;
        }
        // 새 옷을 갈아입는 동안에는 입는 사람을 비춘다.
        let look = tale::look(scene, talk.at()).filter(|_| waiting || tale::stays(scene, talk.at())).map(|(at, near)| (self.beside(scene, at), near));
        let who = match scene {
            Scene::Won(place) if talk.fallen().is_some() => Some(Speaker::Boss(who_fights(place))),
            _ if look.is_some() => None,
            _ if talk.leaving().is_some() => Some(talk.line().who),
            _ => (!waiting).then(|| talk.line().who),
        };
        if self.cinema.framed == Some((scene, who, look)) {
            return;
        }
        let leaving = talk.leaving().is_some();
        // 쓰러지는 것을 이미 멀리서 본 너새와 당목과 반짝은 첫마디부터 다가가 얼굴을 본다.
        let first = talk.opening() && !matches!(scene, Scene::Won(Place::Roof | Place::Belfry | Place::Glass)) && self.cinema.framed.is_none_or(|f| f.0 != scene || f.1.is_none());
        if let (true, Scene::Boss(_) | Scene::Won(_), Some(b)) = (first, scene, self.level.floor.as_mut().and_then(|f| f.boss.as_mut())) {
            let near = self.players.iter().flatten().map(|p| p.pos).min_by(|p, q| p.distance(b.pos).total_cmp(&q.distance(b.pos)));
            b.face(near.unwrap_or(b.pos));
        }
        let teller = talk.line().who;
        let (hush, over, shame) = (talk.hush().is_some(), talk.over(), waiting && tale::pause(scene, talk.at()) > 0);
        self.cinema.framed = Some((scene, who, look));
        let take = who.map_or_else(|| self.learner().map(|b| match look {
            // 말하는 이가 제 손에 든 것은 듣는 이가 선 쪽에서 본다.
            Some(look) => self.sight_take(self.body(teller).filter(|_| !tale::stays(scene, talk.at())).unwrap_or(b), look),
            // 말이 다 끝나고 마주 보는 둘을 옆에서 본다.
            None if over => self.heroes_shot(Body { front: self.apart().unwrap_or(b.front), ..b }, tale::AFTER, |t| Take { eye: [Vec3::new(0.25, 0.06, 4.6), Vec3::new(0.05, 0.04, 4.2)], ..t }),
            // 말이 끊긴 침묵. 주저앉는 둘과 허리의 등을 낮고 가까이서 본다.
            _ if hush => self.heroes_shot(b, tale::BEAT, |t| Take { eye: [Vec3::new(0.75, -0.02, 4.4), Vec3::new(0.55, 0.0, 3.5)], look: [t.pivot - Vec3::Y * 0.25; 2], ..t }),
            // 불 셋이 함께 가물거리는 동안. 반짝과 둘을 한 화면에 담는다.
            _ if shame && scene == Scene::Won(Place::Glass) => self.three_take(b),
            // 거짓말 뒤의 침묵. 혼자면 고개를 돌릴 짝이 없어, 짝의 등까지 찬 허리에 다가가 가물거리는 불을 본다.
            _ if shame && self.solo() => self.heroes_shot(b, tale::SHAME, |t| Take { eye: [Vec3::new(1.55, 0.05, 1.9), Vec3::new(1.75, 0.02, 1.35)], look: [t.pivot - Vec3::Y * 0.22; 2], ..t }),
            _ if shame => self.heroes_shot(b, tale::SHAME, |t| Take { eye: [Vec3::new(0.45, 0.0, 4.0), Vec3::new(0.30, 0.0, 3.3)], look: [t.pivot - Vec3::Y * 0.15; 2], ..t }),
            _ => self.heroes_take(b, 100),
        }), |who| if leaving { self.leave_take() } else if talk.wait > 0 { self.fall_take(self.place()) } else { self.speak(scene, who, first) });
        // 이 자리에 없는 이의 목소리면 보던 것을 이어 본다.
        if let Some(take) = take.or_else(|| self.cinema.take.is_none().then(|| self.learner().map(|b| self.heroes_take(b, 400))).flatten()) {
            self.film(Some(take));
        }
    }

    /// 종탑의 두 길은 거울이다. 눈에 띈 것이 두 길에 하나씩 있으면 사람이 선 쪽의 것이다. 당목과 마주 선 장면에서는 그의 몸에 있는 것이다.
    fn beside(&self, scene: Scene, at: Vec3) -> Vec3 {
        if let (Scene::Boss(Place::Belfry) | Scene::Won(Place::Belfry), Some(b)) = (scene, self.level.floor.as_ref().and_then(|f| f.boss.as_ref())) {
            let foot = b.pos - Vec3::Y * stature(b.kind, false).1;
            return foot + b.facing.cross(Vec3::Y) * at.x + Vec3::Y * at.y + b.facing * at.z;
        }
        let near = |at: Vec3| self.players.iter().flatten().map(|p| p.pos.distance(at)).fold(f32::INFINITY, f32::min);
        let mirror = at.with_z(-at.z);
        if self.place() == Place::Belfry && near(mirror) < near(at) { mirror } else { at }
    }

    /// 눈에 띈 것을 말하는 이의 어깨 너머로 본다. `near`가 있으면 거기서 다가가, 그 거리와 옆과 위로 돈 각에서 멎는다.
    fn sight_take(&self, body: Body, (thing, near): tale::Look) -> Take {
        let front = (body.foot - thing).with_y(0.0);
        let (far, front) = (front.length(), front.normalize_or(-body.front));
        let shoulder = Take { pivot: body.head(), front, eye: [Vec3::new(0.42, 0.12, 2.9), Vec3::new(0.38, 0.10, 2.7)], look: [thing - Vec3::Y * far * 0.13; 2], lens: [48.0, 46.0], low: body.foot.y + LOW, wait: 0, all: 420 };
        // 옆으로 많이 돌면 말하는 이가 화면을 벗어난다.
        let places: Vec<Take> = [0.0, 0.1, 0.25, 0.4].iter().flat_map(|up| [shoulder.aside(0.0, *up), shoulder.mirrored().aside(0.0, *up)]).collect();
        let shoulder = self.place_eye(shoulder, None, true, &places);
        // 어깨에 바짝 붙어야 하면 등이 화면을 다 가린다. 그때는 말하는 이의 눈앞에서 본다.
        let shoulder = if shoulder.eye[1].z < 2.0 { Take { eye: [Vec3::new(0.0, 0.0, -0.9); 2], ..shoulder } } else { shoulder };
        let Some([close, turn, up]) = near else { return shoulder };
        let look = [thing - Vec3::Y * close * 0.08; 2];
        let take = Take { pivot: thing, front, eye: [Vec3::new(turn + 0.5 * turn.sin(), up, close * 1.15), Vec3::new(turn, up, close)], look, lens: [48.0, 45.0], low: body.foot.y + LOW, wait: 0, all: 300 };
        self.place_eye(take, None, true, &around(take, &[0.0, 0.35, 0.8, 1.4]))
    }

    /// 나란히 선 둘을 잇는 선에 수직인 쪽. 진 보스가 있는 쪽이다. 혼자면 `None`이다.
    fn apart(&self) -> Option<Vec3> {
        let (a, b, boss) = (self.hero(0)?, self.hero(1)?, self.level.floor.as_ref()?.boss.as_ref()?);
        let side = (b.foot - a.foot).with_y(0.0).cross(Vec3::Y).normalize_or(a.front);
        Some(side * 1f32.copysign(side.dot(boss.pos - a.foot)))
    }

    /// 마주 선 둘의 허리를 등 뒤에서 가까이 담고, 그 사이로 진 반짝의 가슴을 본다.
    fn three_take(&self, body: Body) -> Take {
        let Some(boss) = self.body(Speaker::Boss(Place::Crystal)) else { return self.heroes_take(body, tale::BEAT) };
        let back = (body.foot - boss.foot).with_y(0.0);
        let pivot = body.foot + Vec3::Y * 1.1;
        let look = pivot - back * 0.3 + Vec3::Y * 0.15;
        let take = Take { pivot, front: back.normalize_or(body.front), eye: [Vec3::new(0.34, 0.16, 4.4), Vec3::new(0.24, 0.12, 3.7)], look: [look; 2], lens: [50.0, 48.0], low: body.foot.y + LOW, wait: 0, all: tale::BEAT };
        self.place_eye(take, None, false, &around(take, &[0.0, 0.35, 0.8]))
    }

    /// 지는 보스. 공중에서 졌으면 물러서서 내려앉는 자리까지 함께 담는다.
    fn fall_take(&self, place: Place) -> Option<Take> {
        let (who, boss) = (Speaker::Boss(who_fights(place)), self.level.floor.as_ref()?.boss.as_ref()?);
        let high = (boss.pos.y - self.body(who)?.head().y).max(0.0);
        let take = self.speak(Scene::Won(place), who, true)?;
        let take = Take { eye: take.eye.map(|e| e + Vec3::Z * high * 1.5), look: take.look.map(|l| l + Vec3::Y * high * 0.5), ..take };
        // 앞이 다 막혔을 때만 등 뒤까지 돌아가 본다.
        let places: Vec<Take> = [&[0.0, 0.35, 0.8, 1.4][..], &[2.2, 3.0]].into_iter().flat_map(|turns| around(take, turns)).collect();
        Some(self.place_eye(take, None, true, &places))
    }

    /// 날개로 떠나는 너새를 배웅하는 둘의 등 뒤에서 올려다본다.
    fn leave_take(&self) -> Option<Take> {
        let boss = self.body(Speaker::Boss(self.place()))?;
        let feet: Vec<Vec3> = (0..2).filter_map(|i| self.hero(i)).map(|b| b.foot).collect();
        let back = (feet.iter().sum::<Vec3>() / feet.len() as f32 - boss.foot).with_y(0.0);
        let take = Take { pivot: boss.head(), front: back.normalize_or(boss.front), eye: [Vec3::new(0.35, -0.10, back.length() + 5.0), Vec3::new(0.30, -0.12, back.length() + 5.5)], look: [boss.head() - Vec3::Y * 0.4, boss.head() + Vec3::Y * 5.0], lens: [48.0, 56.0], low: boss.foot.y + LOW, wait: 20, all: tale::LEAVE - 30 };
        Some(self.place_eye(take, None, true, &around(take, &[0.0, 0.3, 0.7, 1.2])))
    }

    /// 말하는 이의 몸. 목소리만 들리면 `None`이다.
    fn body(&self, who: Speaker) -> Option<Body> {
        let i = match who {
            Speaker::One => 0,
            Speaker::Two => 1,
            Speaker::Seogi | Speaker::Gatekeeper => {
                let who = if who == Speaker::Seogi { Who::Seogi } else { Who::Jangyeo };
                return self.folk.iter().find(|s| s.who == who).map(|s| Body { foot: s.feet, tall: 1.7, front: s.facing });
            }
            _ => {
                let own = match who { Speaker::Greng => Some((Who::Greng, Place::Keep)), Speaker::Byeotnwi => Some((Who::Byeotnwi, Place::Steeple)), _ => None };
                if let Some(s) = own.and_then(|o| self.folk.iter().find(|s| s.who == o.0)) {
                    // 바위에 앉은 그렝이는 짐까지 지고도 선 사람보다 높다. 상머리의 볕뉘는 싸울 때의 키 그대로다.
                    let tall = match s.who { _ if self.place() != Place::Well => 1.7, Who::Greng => 2.9, _ => 3.6 };
                    return Some(Body { foot: s.feet, tall, front: s.facing });
                }
                // 싸움의 앞뒤에는 식구가 아니라 보스로 서 있다.
                let who = own.map_or(who, |o| Speaker::Boss(o.1));
                let floor = self.level.floor.as_ref()?;
                // 첨탑의 앞 방에서는 등의 목소리뿐이다.
                let near = |b: &crate::boss::Boss| b.kind != Place::Steeple || self.room() == Some(floor.room(b.home));
                if let Some(b) = floor.boss.as_ref().filter(|b| who == Speaker::Boss(b.kind) && near(b)) {
                    let beaten = b.hp <= 0.0;
                    let (tall, drop) = stature(b.kind, beaten);
                    let foot = b.pos - Vec3::Y * drop;
                    if beaten && b.kind == Place::Roof {
                        return Some(Body { foot: tale::landing(b) - Vec3::Y * drop, tall, front: b.facing });
                    }
                    // 떠 있다가 진 골렘과 공주는 바닥으로 내려앉는다.
                    if let Some(g) = self.level.ground_below(b.pos).filter(|_| beaten && matches!(b.kind, Place::Crystal | Place::Throne)) {
                        // 그림이 둘을 남쪽으로 돌려 앉힌다. 새 유리홀의 반짝은 마주 선 둘을 본다.
                        return Some(Body { foot: b.pos - Vec3::Y * g.dist, tall, front: if floor.place.remade() { b.facing } else { Vec3::Z } });
                    }
                    return Some(Body { foot, tall, front: b.facing });
                }
                let tall = match who {
                    Speaker::Keeper | Speaker::Peddler(_) => 2.6,
                    Speaker::Princess => 2.4,
                    Speaker::Boss(Place::Roof) => 2.2,
                    // 상 뒤에 무릎을 꿇고 앉았다.
                    Speaker::Boss(Place::Belfry) => 1.8,
                    // 상 곁에 선 반짝은 안뜰의 그보다 작게 그린다.
                    Speaker::Boss(Place::Crystal) if floor.place == Place::Well => 2.1,
                    _ => 3.0,
                };
                return floor.folks.iter().find(|f| f.who == who).map(|f| Body { foot: f.pos, tall, front: self.gaze(f) });
            }
        };
        // 혼자면 짝은 등에서 비치는 그림자로 말한다. 두 등을 다 찬 사람을 비춘다.
        let shade = || self.shade().filter(|_| self.talk.is_some()).map(|s| Body { foot: s.feet, tall: 1.7, front: s.facing });
        self.hero(i).or_else(shade).or_else(|| self.hero(1 - i).filter(|_| self.place().remade()))
    }

    /// 말하는 이를 듣는 이의 어깨 너머로 본다. 마주 말하는 둘을 잇는 선의 한쪽에만 선다.
    fn speak(&self, scene: Scene, who: Speaker, first: bool) -> Option<Take> {
        let body = self.body(who)?;
        let boss = matches!(scene, Scene::Boss(_) | Scene::Won(_));
        let neosae = scene.guests().any(|o| matches!(o, Speaker::Boss(Place::Roof | Place::Belfry)) || self.place().remade() && o == Speaker::Boss(Place::Crystal));
        let person = matches!(who, Speaker::One | Speaker::Two);
        let near = |a: &Body, b: &Body| a.foot.distance(body.foot).total_cmp(&b.foot.distance(body.foot));
        let other = if person {
            let mate = || self.hero(if who == Speaker::One { 1 } else { 0 });
            scene.guests().filter_map(|o| self.body(o)).min_by(near).or_else(mate).filter(|b| boss || b.foot.distance(body.foot) < FACE * 2.0)
        } else {
            (0..2).filter_map(|i| self.hero(i)).min_by(near)
        };
        // 듣는 이가 없으면 앞에 한 사람이 있는 셈 친다.
        let other = other.or_else(|| person.then(|| Body { foot: body.foot + body.front * 1.6, ..body }))?;
        let alone = person && scene.guests().all(|o| self.body(o).is_none());
        let gap = (other.foot - body.foot).with_y(0.0);
        // 놀던 눈이 있던 쪽에 선다.
        let from = self.players.iter().position(Option::is_some).map_or(Vec3::ZERO, |i| self.cameras[i].eye());
        // 비 치는 다리는 좁아, 나란히 선 둘을 다리가 뻗은 쪽에서 마주 본다.
        let abreast = person && scene == Scene::Sight(Place::Keep, 1);
        let front = gap.try_normalize().filter(|_| (person || !boss) && !abreast).unwrap_or(body.front);
        // 둘이 나란히 서서 말하면 얼굴이 있는 쪽에 선다.
        let mate = self.hero(if who == Speaker::One { 1 } else { 0 }).filter(|_| person && neosae || abreast);
        // 너새와 말할 때는 짝이 앞을 막지 않고 뒤에 서게 비춘다.
        let toward = if let Some(m) = mate { body.foot - m.foot } else if alone { body.front } else { from - body.foot };
        let side = 1f32.copysign(toward.dot(Vec3::Y.cross(front)));
        // 덩치 큰 보스는 어깨 너머가 아니라 옆에서 피해 듣는 사람을 본다.
        let blocked = boss && person;
        let facing = gap.length() < FACE && !blocked;
        // 말 상자가 아래를 덮으므로 말하는 이를 화면의 위쪽에 둔다.
        let aim = |far: f32| body.head() - Vec3::Y * far * 0.13;
        let take = |eye: [Vec3; 2], lens: [f32; 2], all| Take { pivot: body.head(), front, eye, look: eye.map(|e| aim(e.z)), lens, low: body.foot.y.min(other.foot.y) + LOW, wait: 0, all };
        // 너새의 무대와 상머리에서는 듣는 이가 화면의 끝에 잘려 걸리지 않게, 그 앞으로 나와 말하는 얼굴을 본다.
        let take = if neosae && !person {
            // 주저앉아도 두 팔과 등의 수정은 그대로 넓은 반짝에게서는 더 물러난다.
            let far = body.tall * if scene == Scene::Won(Place::Glass) { 2.4 } else { 1.25 };
            if first {
                take([Vec3::new(side * 0.75, -0.05, body.tall * 2.2), Vec3::new(side * 0.42, 0.0, far)], [54.0, 46.0], 170)
            } else {
                take([Vec3::new(side * 0.5, 0.04, far * 1.08), Vec3::new(side * 0.38, 0.02, far * 0.94)], [48.0, 45.0], 420)
            }
        } else if neosae && !boss {
            take([Vec3::new(side * 0.75, 0.06, 2.8), Vec3::new(side * 0.62, 0.04, 2.5)], [48.0, 45.0], 420)
        } else if first && boss && !person {
            // 보스를 처음 보일 때는 발밑에서 올려다보며 크게 돌아 다가간다.
            take([Vec3::new(side * 0.95, -0.12, body.tall * 2.9), Vec3::new(side * 0.22, -0.02, body.tall * 1.75)], [58.0, 48.0], 230)
        } else {
            let guest = self.place().remade() && !boss && !person;
            // 날개를 접은 너새는 서기와 장여보다 넓어 더 물러난다.
            let far = if guest { body.tall * 2.4 - 2.0 } else if person && !boss { 3.4 } else if facing { (gap.length() + 2.5).max(body.tall * 1.9) } else { (body.tall * 2.3).max(3.6) };
            let turn = match blocked {
                // 품에 파묻혀 있으면 등지고 물러난 쪽에서 본다.
                true if gap.length() < 3.0 => 2.2,
                true => 1.1,
                // 덩치 큰 이웃의 어깨는 화면을 다 가리므로 둘의 옆에서 본다.
                false if abreast => 0.3,
                false if person => 0.9,
                false if facing => 0.5,
                false => 0.62,
            };
            take([Vec3::new(side * turn, 0.10, far * 1.12), Vec3::new(side * turn * 0.8, 0.06, far * 0.94)], [48.0, 45.0], 420)
        };
        // 너새의 몸이 앞을 막으면 챙 넓은 모자 위로 오르기 전에 옆으로 조금 더 비켜 본다.
        let turns: &[f32] = if abreast { &[0.0, -0.2, 0.2, -0.4, 0.4] } else if neosae && person { &[0.0, -0.3, -0.6, 0.35, 0.8, 1.4] } else { &[0.0, 0.35, 0.8, 1.4] };
        let mut shot = self.place_eye(take, None, true, &around(take, turns));
        if abreast && shot.eye[1].z < 1.2 {
            // 짝이 바로 앞에 서 있으면 짝이 없는 쪽으로 비켜 다가간다. 그쪽이 널벽이면 짝을 크게 돌아 반대쪽에서 본다.
            let places: Vec<Take> = [0.3, 0.45, 0.6, -1.35, -1.55].iter().flat_map(|&turn| [1.0, 0.8, 0.65, 0.5].map(|part| take.aside(side * turn, 0.0).closer(part))).collect();
            shot = self.place_eye(take, None, false, &places);
        }
        if person && self.place().remade() && shot.eye[1].z < 1.2 {
            // 곁에 선 짝과 물건에 다 막히면 얼굴에 파묻히지 않고 물러나 둘을 함께 담는다.
            let low = |t: Take| t.look.map(|l| l - Vec3::Y * t.eye[1].z * 0.1);
            return Some(self.heroes_shot(body, 420, |t| Take { look: low(t), ..t.closer(0.8) }));
        }
        Some(shot)
    }

    /// 앞에 적은 자리부터 벽에 막히지 않는 첫 자리. 다 막히면 가장 트인 자리에서 다가간다.
    fn place_eye(&self, take: Take, skip: Option<usize>, folks: bool, places: &[Take]) -> Take {
        let (mut best, veils) = ((0.0, take), self.veils(take.pivot, folks));
        for &place in places {
            let open = self.fit(&place, skip, &veils);
            if open >= 1.0 {
                return place;
            }
            if open * place.eye[1].z > best.0 {
                best = (open * place.eye[1].z, place);
            }
        }
        let place = best.1;
        let parts = [0.85, 0.7, 0.55, 0.42, 0.3, 0.2, 0.12];
        parts.map(|part| place.closer(part)).into_iter().find(|k| self.fit(k, skip, &veils) >= 1.0).unwrap_or(Take { eye: [Vec3::new(0.0, 0.3, 0.3); 2], ..place })
    }

    /// 벽이 아니지만 앞을 가리는 것. 등불과 바람개비와 문틀, 적과 보스, 원소 도둑의 무대 가운데의 구슬, 떠 있는 바닥에 달린 부서진 밑면이다. `folks`면 사람과 이웃도 든다. 비추는 것 자신은 뺀다.
    fn veils(&self, pivot: Vec3, folks: bool) -> Vec<Block> {
        let body = |center: Vec3, half: Vec3| Block { center, half, rot: Quat::IDENTITY, look: Look::Prop };
        let floor = self.level.floor.as_ref();
        // 너새의 무대의 등불은 이정표에서 비켜 서 있다. 이정표에 선 것으로 보면 막 올라선 사람의 앞이 늘 막힌다.
        let lamps = floor.iter().flat_map(|f| f.camps.iter().filter(|c| f.place != Place::Roof || f.room(**c) != crate::garden::nest::ROOM)).map(|c| body(*c + Vec3::Y * 1.4, Vec3::new(0.8, 1.4, 0.8)));
        let ends = floor.iter().flat_map(|f| f.passages.iter().flat_map(|d| d.ends).chain(f.doors.iter().map(|d| (d.pos, Vec3::Z))));
        let arches = ends.map(|(at, out)| Block { rot: Quat::from_rotation_arc(Vec3::Z, out), ..body(at - out * 0.6 + Vec3::Y * 2.0, Vec3::new(1.9, 2.0, 1.1)) });
        let foes = self.level.enemies.iter().filter(|e| e.alive).map(|e| body(e.pos, Vec3::splat(1.0)));
        let boss = floor.and_then(|f| f.boss.as_ref()).map(|b| body(b.pos, Vec3::splat(b.radius * 1.4)));
        // 공주가 갇힌 구슬과 쇠 받침. 둥글어서 두 상자를 엇갈려 놓는다.
        let globe = floor.filter(|f| f.place == Place::Heart).into_iter().flat_map(|_| [[GLOBE, GLOBE * 0.65], [GLOBE * 0.65, GLOBE]]);
        let globe = globe.map(|[x, z]| body(isles::CENTER + Vec3::Y * 5.0, Vec3::new(x, 5.0, z)));
        // 곁을 스치는 어깨도 화면을 크게 가리므로 몸보다 넓게 잡는다.
        let heroes = self.players.iter().flatten().filter(|_| folks).map(|p| body(p.pos + Vec3::Y * 0.35, Vec3::new(0.6, 0.9, 0.6)));
        let others = floor.iter().flat_map(|f| &f.folks).filter(|_| folks).map(|f| body(f.pos + Vec3::Y * 1.3, Vec3::new(0.9, 1.3, 0.9)));
        let family = self.folk.iter().filter(|_| folks).map(|s| body(s.feet + Vec3::Y * 0.9, Vec3::new(0.5, 0.9, 0.5)));
        // 마을의 돌담과 우물, 이정표의 등롱은 보이지 않는 상자로 막혀 있다. 낮은 눈앞을 가리지만 능력을 배우는 화면은 이미 고른 자리 그대로 둔다.
        let village = self.level.blocks.iter().filter(|b| self.talk.is_some() && self.place().remade() && b.look == Look::Unseen && b.half.y < 2.0 && b.solid()).cloned();
        let bridge = floor.filter(|f| self.talk.is_some() && f.place == Place::Keep && f.room(pivot) == crate::keep::RING).into_iter().flat_map(|_| crate::keep::ring::walls());
        let shrines = floor.filter(|f| self.talk.is_some() && f.place == Place::Roof).into_iter().flat_map(|f| f.camps.iter().enumerate()).map(|(n, at)| body(crate::roof::shrine(n, *at) + Vec3::Y * 0.5, Vec3::new(0.7, 0.55, 0.7)));
        // 다다르면 켜지는 것에는 등불이나 바람개비가 선다. 엉겅퀴밭과 풍차의 끝에서는 문 옆으로 비켜 있다.
        let vanes = self.level.switches.iter().filter(|s| s.kind == SwitchKind::Touch && s.group != HALVES).map(|s| {
            let at = if matches!(s.group, MAZE | MILL) { s.pos.with_z(-3.5) } else { s.pos };
            body(at + Vec3::Y * 0.9, Vec3::new(1.2, 1.9, 0.7))
        });
        // 풍차의 단은 널이라 밑이 반듯하다. 옛 성의 천장도 그렇다.
        let planks = |b: &Block| floor.is_some_and(|f| f.place == Place::Keep || f.place == Place::Garden && f.room(b.center) == 4);
        let aloft = self.level.blocks.iter().filter(|b| b.solid() && !planks(b) && matches!(b.look, Look::Floor | Look::Stage) && (b.center - pivot).length() < b.half.length() + LEAP * 2.0);
        let bellies = aloft.filter_map(|b| {
            let foot = b.center - Vec3::Y * (b.half.y + 0.05);
            let gap = self.level.ground_below(foot).map_or(f32::INFINITY, |g| g.dist);
            let half = Vec3::new(b.half.x, (b.half.x.min(b.half.z) * 0.42).min(1.8).min(gap * 0.25), b.half.z);
            (half.y > 0.2).then(|| Block { center: foot - Vec3::Y * half.y, half, ..*b })
        });
        // 눈이 바람기둥 속에 들면 날리는 것이 코앞을 덮는다.
        let drafts = floor.iter().flat_map(|f| f.winds.iter().filter(|w| f.place == Place::Roof && f.room(w.pos) == crate::garden::nest::ROOM)).map(|w| body(w.pos + Vec3::Y * w.height / 2.0, Vec3::new(w.radius + 0.6, w.height / 2.0, w.radius + 0.6)));
        lamps.chain(arches).chain(drafts).chain(heroes).chain(others).chain(family).chain(village).chain(bridge).chain(shrines).chain(vanes).chain(foes).chain(boss).chain(globe).chain(bellies).chain(self.clutter.iter().cloned()).filter(|b| b.overlap(pivot, 0.01).is_none()).collect()
    }

    /// 눈이 지나는 길이 트인 정도. 1이면 비추는 것이 내내 보이고 눈이 벽에 닿지 않는다.
    fn fit(&self, take: &Take, skip: Option<usize>, veils: &[Block]) -> f32 {
        let eyes = (0..=STEPS).map(|n| take.at(take.wait as f32 + take.all as f32 * n as f32 / STEPS as f32).eye);
        let hidden = |eye: Vec3| veils.iter().any(|b| b.ray(take.pivot, eye - take.pivot).is_some_and(|(t, _)| t < 1.0) || b.overlap(eye, CLEAR).is_some());
        eyes.map(|eye| self.level.open(take.pivot, eye, skip).min(if self.level.roomy(eye) && !hidden(eye) { 1.0 } else { 0.9 })).fold(1.0, f32::min)
    }
}

/// 같은 컷을 옆으로 돌리고 뒤집고 높인 자리들.
fn around(take: Take, turns: &[f32]) -> Vec<Take> {
    let level = |up: f32| turns.iter().flat_map(move |&turn| [take.aside(turn, up), take.mirrored().aside(-turn, up)]);
    level(0.0).chain(level(0.35)).chain(level(0.8)).collect()
}

/// 그 층에서 싸우는 이. 새 유리홀은 옛 온실의 반짝을 그대로 쓴다.
fn who_fights(place: Place) -> Place {
    if place == Place::Glass { Place::Crystal } else { place }
}

/// 보스의 키와, `pos`에서 발까지의 높이.
fn stature(kind: Place, beaten: bool) -> (f32, f32) {
    match kind {
        Place::Crystal | Place::Throne if beaten => (2.4, 1.7),
        // 볕뉘의 발은 규칙의 원점에서 뜬 높이만큼 밑이다.
        Place::Steeple => (3.6, 1.7),
        // 너새의 원점은 발바닥에서 1.8 위다.
        Place::Roof => (3.6, 1.8),
        // 당목은 1.4 위다.
        Place::Belfry => (if beaten { 2.8 } else { 3.9 }, 1.4),
        // 그렝이의 원점은 땅에서 몸의 반지름만큼 위다. 지고 나면 무릎을 꿇는다.
        Place::Keep => (if beaten { 2.6 } else { 3.6 }, crate::keep::foot::STANCE),
        _ if beaten => (3.2, 1.6),
        _ => (4.6, 2.3),
    }
}

impl Level {
    /// 화면에 보이는 단단한 것. 가게의 높은 벽은 보이지 않는 상자지만 그림이 그 자리에 벽을 세운다.
    fn seen(&self, skip: Option<usize>) -> impl Iterator<Item = &Block> {
        let shop = self.floor.as_ref().is_some_and(|f| f.place == Place::Shop);
        let drawn = move |b: &Block| b.look != Look::Unseen || shop && b.half.y > 20.0;
        self.blocks.iter().filter(move |b| b.solid() && b.half.y > 0.0 && drawn(b) && !matches!(b.look, Look::Low(_) | Look::Barrier | Look::Ball(_)) && skip.is_none_or(|n| b.look != Look::Gate(n)))
    }

    /// `from`에서 `to`까지 막히지 않은 비율.
    fn open(&self, from: Vec3, to: Vec3, skip: Option<usize>) -> f32 {
        self.seen(skip).filter_map(|b| b.ray(from, to - from)).fold(1.0, |near, (t, _)| t.min(near))
    }

    /// 눈이 벽 속이나 벽에 바짝 붙어 있지 않은지. 낮은 울타리는 보이는 높이까지만 벽이다.
    fn roomy(&self, eye: Vec3) -> bool {
        let fence = |b: &&Block| matches!(b.look, Look::Low(top) if eye.y - GAP < top);
        !self.seen(None).chain(self.blocks.iter().filter(fence)).any(|b| b.overlap(eye, if matches!(b.look, Look::Gate(_)) { CLEAR * 2.0 } else { GAP }).is_some())
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use glam::Vec2;

    use super::*;
    use crate::castle::PLACES;
    use crate::View;
    use crate::shop::{GRAND, ROOM, Way};

    const IDLE: Input = Input::IDLE;

    /// 빈 방 하나. `gates`마다 멀리 닫힌 문과 발판이 있다.
    fn hall(gates: &[f32]) -> World {
        let mut l = Level::rooms(Place::Rooms, &[[-40.0, 80.0]], 78.0);
        l.chamber([-40.0, 80.0], [-12.0, 12.0], [10.0, 10.0, 10.0, 0.8]);
        l.zone(Vec3::new(-40.0, -20.0, -12.0), Vec3::new(80.0, 60.0, 12.0), View::side(Vec3::NEG_Z, Vec3::ZERO));
        for (n, &x) in gates.iter().enumerate() {
            l.shut(x, 5 + n);
            l.switch(SwitchKind::Plate, 5 + n, Vec3::new(-30.0, 0.0, 9.0));
        }
        let mut w = World::new(l);
        w.party.skills = vec![crate::rpg::Skill::DoubleJump];
        w.join(0);
        seat(&mut w, Vec3::ZERO, Vec3::X);
        run(&mut w, 40, IDLE);
        w
    }

    fn seat(w: &mut World, foot: Vec3, facing: Vec3) {
        let p = w.players[0].as_mut().unwrap();
        p.seat(foot + Vec3::Y * RADIUS, facing);
        // 땅을 디딘 사람만 문으로 걸어 들어간다.
        p.ground = Some(Vec3::Y);
    }

    fn run(w: &mut World, ticks: u32, input: Input) {
        (0..ticks).for_each(|_| w.step([input, IDLE]));
    }

    fn turn_on(w: &mut World, group: usize) {
        w.level.switches.iter_mut().filter(|s| s.group == group).for_each(|s| s.on_until = u32::MAX);
    }

    /// 멈춘 것이 다시 움직일 때까지의 틱.
    fn wait(w: &mut World, input: impl Fn(u32) -> Input) -> u32 {
        for t in 0..600 {
            if !w.paused() {
                return t;
            }
            w.step([input(t), IDLE]);
        }
        panic!("연출이 끝나지 않는다");
    }

    #[test]
    fn far_gate_stops_the_game_and_is_shown_once() {
        for far in [40.0, 3.0] {
            let mut w = hall(&[far]);
            turn_on(&mut w, 5);
            let p = w.players[0].as_mut().unwrap();
            (p.vel, p.ground) = (Vec3::new(3.0, 6.0, 0.0), None);
            // 켜진 틱에 줄을 서고 다음 틱에 멈춘다.
            run(&mut w, 2, IDLE);
            assert_eq!(w.paused(), far > NEAR);
            let (tick, before) = (w.tick, w.players[0].clone().unwrap());
            let push = Input { stick: Vec2::NEG_X, ..IDLE };
            let mut seen = false;
            while w.paused() {
                w.step([push, IDLE]);
                let p = w.players[0].as_ref().unwrap();
                assert_eq!((w.tick, p.pos, p.vel), (tick, before.pos, before.vel), "연출 동안에는 아무것도 흐르지 않는다");
                if let Some(pose) = w.cinema(1.0) {
                    let way = (Vec3::new(far, 1.5, 0.0) - pose.eye).normalize();
                    seen |= way.dot((pose.target - pose.eye).normalize()) > 0.95 && (0.01..0.99).contains(&w.level.gates[0].t);
                }
            }
            assert_eq!(seen, far > NEAR);
            // 공중에서 멈춘 사람은 그 빠르기 그대로 이어서 움직인다.
            if far > NEAR {
                assert_eq!(w.level.gates[0].t, 1.0);
                w.step([IDLE; 2]);
                assert!(w.players[0].as_ref().unwrap().pos.y > before.pos.y);
            }
            // 다시 건드려도 되풀이하지 않는다.
            w.level.switches[0].on_until = 0;
            run(&mut w, 30, IDLE);
            turn_on(&mut w, 5);
            run(&mut w, 30, IDLE);
            assert!(!w.paused());
        }
    }

    /// 문 앞에서 기다리는 동료가 있어도 비추는 동안 다 열린다. 다리 위에 서 있으면 비추지 않고 평소처럼 움직인다.
    #[test]
    fn a_partner_at_the_gate_still_sees_it_open() {
        for off in [0.65, 0.9, 1.2, 1.5] {
            let mut w = hall(&[40.0]);
            w.join(1);
            w.players[1].as_mut().unwrap().seat(Vec3::new(40.0 - off, RADIUS, 0.0), Vec3::X);
            run(&mut w, 20, IDLE);
            turn_on(&mut w, 5);
            run(&mut w, 2, IDLE);
            assert!(w.cinema.filming(), "{off}");
            while w.cinema.reel.is_some_and(|r| r.1 < GATE[0]) {
                w.step([IDLE; 2]);
            }
            assert_eq!(w.level.gates[0].t, 1.0, "{off}");
        }
        let mut w = hall(&[40.0]);
        w.join(1);
        let top = w.level.blocks[w.level.gates[0].block].half.y * 2.0;
        w.players[1].as_mut().unwrap().seat(Vec3::new(40.0, top + RADIUS, 0.0), Vec3::X);
        turn_on(&mut w, 5);
        run(&mut w, 3, IDLE);
        assert!(!w.paused() && w.level.gates[0].t > 0.0);
    }

    /// `x`에 선 사람이 `group`을 켜면 `count`컷으로 나눠 저마다 가까이서 비추는지 본다. 방마다의 자리는 그 층의 시험에 적는다.
    pub(crate) fn each_part_gets_a_shot(mut w: World, group: usize, x: f32, count: usize) {
        let place = w.place();
        seat(&mut w, Vec3::X * x, Vec3::X);
        let parts = w.parts(group);
        assert_eq!(parts.len(), count, "{place:?}");
        (0..count).for_each(|n| w.cue(Cue::Gate(group, n)));
        let mut ticks = 0;
        while w.step_reel([IDLE; 2]) {
            let (Some((Cue::Gate(_, n), ..)), Some(pose)) = (w.cinema.reel, w.cinema(1.0)) else { continue };
            assert!(pose.eye.distance(parts[n][0].0) < 28.0, "{place:?} {n} {pose:?}");
            ticks += 1;
        }
        assert!(ticks > 0 && ticks <= 180, "{ticks}");
    }

    pub(crate) fn visit(place: Place) -> World {
        let mut w = World::new(Level::of(place));
        w.join(0);
        w
    }

    /// 걷히면 하늘 높이 날아가는 막은 걷히기 전의 자리를 비춘다. 날아간 자리에는 아무것도 없다.
    #[test]
    fn no_gate_is_filmed_in_the_empty_sky() {
        for place in crate::castle::PLACES.into_iter().chain([Place::Rooms]) {
            let mut w = visit(place);
            let top = w.level.blocks.iter().map(|b| b.center.y + b.half.y).fold(0.0, f32::max);
            for (group, at) in w.level.gates.iter().map(|g| (g.group, g.closed)).collect::<Vec<_>>() {
                // 그 문의 방에 선 사람에게만 비춘다.
                w.players[0].as_mut().unwrap().pos = at;
                let high = w.parts(group).iter().flatten().map(|s| s.0.y).fold(0.0, f32::max);
                assert!(high < top, "{place:?} {group} {high}");
            }
        }
    }

    /// 한 스위치가 떨어진 둘을 열면 컷을 나눠 저마다 가까이서 비춘다.
    #[test]
    fn far_apart_parts_get_their_own_shots() {
        for gates in [&[20.0, 60.0][..], &[-20.0, 20.0, 60.0]] {
            let mut w = hall(gates);
            w.level.gates.iter_mut().for_each(|g| g.group = 5);
            each_part_gets_a_shot(w, 5, 0.0, gates.len());
        }
    }

    #[test]
    fn two_gates_at_once_are_shown_one_after_the_other() {
        let mut w = hall(&[30.0, 60.0]);
        (turn_on(&mut w, 5), turn_on(&mut w, 6));
        run(&mut w, 2, IDLE);
        let mut order = vec![];
        while w.paused() {
            w.step([IDLE; 2]);
            order.extend(w.cinema.reel.map(|r| r.0));
            // 뒤의 문은 제 차례까지 기다린다.
            assert!(order.last() != Some(&Cue::Gate(5, 0)) || w.level.gates[1].t == 0.0);
        }
        order.dedup();
        assert_eq!(order, [Cue::Gate(5, 0), Cue::Gate(6, 0)]);
        assert!(w.level.gates.iter().all(|g| g.t == 1.0));
    }

    #[test]
    fn a_press_hurries_but_the_press_that_started_it_does_not() {
        let length = |input: fn(u32) -> Input| {
            let mut w = hall(&[40.0]);
            turn_on(&mut w, 5);
            run(&mut w, 2, input(0));
            let ticks = wait(&mut w, input);
            assert_eq!(w.level.gates[0].t, 1.0);
            ticks
        };
        let held = |_| Input { attack: true, ..IDLE };
        let press = |t| Input { attack: t > 30, ..IDLE };
        let (slow, fast) = (length(|_| IDLE), length(press));
        assert!((108..=150).contains(&slow), "{slow}");
        assert_eq!(length(held), slow);
        assert!(fast < 75, "{fast}");
    }

    #[test]
    fn learning_is_filmed_but_never_during_a_boss_fight() {
        for fighting in [false, true] {
            let mut w = World::new(Level::of(Place::Garden));
            w.join(0);
            run(&mut w, 30, IDLE);
            w.level.floor_mut().boss.as_mut().unwrap().awake = fighting;
            w.notify(Event::Learned(crate::rpg::Skill::DoubleJump), w.players[0].as_ref().unwrap().pos);
            run(&mut w, 1, IDLE);
            assert_eq!((w.paused(), w.cheering()), (!fighting, !fighting));
            assert!(wait(&mut w, |_| IDLE) <= LEARN + BACK);
        }
    }

    /// 눈이 단단한 것 속에 들지 않고, 렌더러가 그리는 화각 안에 있다.
    fn clear(w: &World, what: &dyn Fn() -> String) {
        let Some(pose) = w.cinema(1.0) else { return };
        assert!(pose.eye.is_finite() && pose.eye.distance(pose.target) > 0.2 && (20.0..=80.0).contains(&pose.lens), "{} {pose:?}", what());
        let solid = w.level.seen(None).find(|b| b.overlap(pose.eye, 0.05).is_some());
        assert!(solid.is_none(), "{} {:?} 속의 {:?}", what(), solid, pose.eye);
    }

    /// 흐르는 연출이 끝날 때까지 눈을 살핀다.
    fn watch(w: &mut World, most: u32, what: &dyn Fn() -> String) {
        let mut ticks = 0;
        while w.paused() {
            // 방을 바꾸는 틱에는 화면이 다 어둡고, 새 자리의 눈은 다음 틱에 고른다.
            if w.curtain().is_none_or(|c| c.ticks != c.beats.swap) { clear(w, what) }
            w.step([IDLE; 2]);
            ticks += 1;
            assert!(ticks <= most, "{} {ticks}틱이 지나도 끝나지 않는다", what());
        }
    }

    fn floors() -> impl Iterator<Item = (Place, World)> {
        PLACES.into_iter().chain([Place::Rooms, Place::Hub]).map(|place| {
            let mut w = World::new(Level::of(place));
            w.join(0);
            w.join(1);
            (place, w)
        })
    }

    #[test]
    fn eyes_stay_out_of_walls_at_every_door() {
        for (place, mut w) in floors() {
            let floor = w.level.floor.clone().unwrap();
            for (n, passage) in floor.passages.iter().enumerate() {
                for side in [0, 1] {
                    let (at, out) = passage.ends[side];
                    seat(&mut w, at + out * 1.2, -out);
                    w.go(Way::Passage(n, 1 - side), at, out);
                    (0..ROOM.shut).for_each(|_| w.step([IDLE; 2]));
                    assert!((w.players[0].as_ref().unwrap().pos - at).dot(out) < 0.0, "문턱을 넘지 못했다");
                    watch(&mut w, ROOM.done, &|| format!("{place:?} {n}번 방 문의 {side}쪽"));
                    w.level.floor_mut().boss.iter_mut().for_each(|b| b.awake = false);
                    (w.cinema.cues, w.cinema.reel) = (vec![], None);
                }
            }
            for door in &floor.doors {
                door.hidden.into_iter().for_each(|b| w.level.blocks[b].reveal());
                seat(&mut w, door.pos + Vec3::Z * 1.2, Vec3::NEG_Z);
                let way = if door.to == Place::Shop { Way::Shop } else { Way::Floor(door.to) };
                w.go(way, door.pos, Vec3::Z);
                watch(&mut w, GRAND.done, &|| format!("{place:?}에서 {:?}로 가는 문", door.to));
                if door.to == Place::Shop {
                    let exit = w.level.floor.as_ref().unwrap().doors[0].pos;
                    w.go(Way::Back, exit, Vec3::Z);
                    while w.curtain().is_some_and(|c| c.ticks < c.beats.clear) {
                        clear(&w, &|| format!("{place:?}의 상점을 나서는 문"));
                        w.step([IDLE; 2]);
                    }
                    // 문틀 속이 아니라 문 앞에 서고, 눈에 보인다.
                    let (p, pose) = (w.players[0].as_ref().unwrap().pos, w.cinema(1.0).unwrap());
                    assert!(p.z > door.pos.z + 0.8 && w.level.open(pose.eye, p + Vec3::Y * 0.6, None) >= 1.0, "{place:?} {p} {pose:?}");
                    watch(&mut w, GRAND.done, &|| format!("{place:?}의 상점을 나서는 문"));
                } else {
                    // 새 층에서는 땅을 딛고 선 채 비친다.
                    assert!(w.players.iter().flatten().all(|p| p.ground.is_some()), "{:?}", door.to);
                    w.enter(place);
                }
            }
        }
    }

    #[test]
    fn eyes_stay_out_of_walls_at_every_mechanism() {
        for (place, mut w) in floors() {
            let floor = w.level.floor.clone().unwrap();
            let doors = floor.passages.iter().filter_map(|d| Some((d.group?, d.ends[0].0)));
            let mut groups: Vec<(usize, Vec3)> = w.level.gates.iter().filter(|g| g.latch).map(|g| (g.group, g.spot())).chain(doors).collect();
            groups.sort_by_key(|g| g.0);
            groups.dedup_by_key(|g| g.0);
            w.level.floor_mut().boss.iter_mut().for_each(|b| b.awake = false);
            for (group, at) in groups {
                // 움직일 것과 겹치지 않게 위에 띄운다.
                seat(&mut w, at + Vec3::new(3.0, 40.0, 0.0), Vec3::X);
                (0..w.parts(group).len()).for_each(|n| w.cue(Cue::Gate(group, n)));
                assert!(w.step_reel([IDLE; 2]), "{place:?} {group}번이 비치지 않는다");
                while w.cinema.filming() {
                    clear(&w, &|| format!("{place:?} {group}번 장치"));
                    w.step_reel([IDLE; 2]);
                }
            }
            for door in floor.doors.iter().filter(|d| d.hidden.is_some()) {
                seat(&mut w, door.pos + Vec3::Z * 2.0, Vec3::NEG_Z);
                w.cue(Cue::Secret(door.pos + Vec3::Y * 1.9));
                w.step_reel([IDLE; 2]);
                while w.cinema.filming() {
                    clear(&w, &|| format!("{place:?}의 숨은 문"));
                    w.step_reel([IDLE; 2]);
                }
            }
        }
    }

    #[test]
    fn eyes_stay_out_of_walls_while_anyone_talks() {
        let mut worlds: Vec<(Place, World, Vec<(Scene, Vec3)>)> = vec![];
        for (place, mut w) in floors() {
            let Some(boss) = w.level.floor_mut().boss.clone() else { continue };
            let near = boss.home - Vec3::X * 5.0;
            let foot = near - Vec3::Y * w.level.ground_below(near).map_or(0.0, |g| g.dist);
            worlds.push((place, w, vec![(Scene::Boss(place), foot), (Scene::Won(place), foot)]));
        }
        let mut hub = World::new(Level::of(Place::Hub));
        hub.join(0);
        hub.told = PLACES.map(Scene::Won).into_iter().chain([Scene::Ending]).collect();
        hub.enter(Place::Hub);
        let folks = hub.level.floor.as_ref().unwrap().folks.clone();
        assert!(folks.len() > 1);
        worlds.push((Place::Hub, hub, folks.iter().map(|f| (Scene::Chat(f.who, 0), f.pos + Vec3::Z * 1.6)).collect()));
        for keep in [Place::Hub, Place::Garden, Place::Clock, Place::Crystal, Place::Heart, Place::Throne] {
            let mut w = World::new(Level::shop(keep));
            w.join(0);
            let floor = w.level.floor.as_ref().unwrap();
            let (door, keeper) = (floor.doors[0].pos + Vec3::Z * 1.6, floor.folks[0].pos + Vec3::Z * 1.7);
            worlds.push((Place::Shop, w, vec![(Scene::Meet(keep), door), (Scene::Meet(keep), keeper)]));
        }
        for (place, mut w, scenes) in worlds {
            for (scene, foot) in scenes {
                seat(&mut w, foot, Vec3::NEG_Z);
                (w.story, w.talk) = (true, None);
                w.told.retain(|s| *s != scene);
                if let (Scene::Won(_), Some(b)) = (scene, &mut w.level.floor_mut().boss) {
                    b.hp = 0.0;
                }
                assert!(w.tell(scene), "{scene:?}");
                for t in 0..6000 {
                    if w.talk.is_none() {
                        break;
                    }
                    w.step([Input { jump: t % 40 == 0, ..IDLE }, IDLE]);
                    clear(&w, &|| format!("{place:?} {scene:?}"));
                }
                assert!(w.talk.is_none(), "{scene:?}");
            }
        }
    }

    #[test]
    fn calm_shots_hold_still() {
        let mut w = hall(&[40.0]);
        w.calm = true;
        turn_on(&mut w, 5);
        run(&mut w, 2, IDLE);
        let first = w.cinema(1.0).unwrap();
        while w.paused() {
            assert!(w.cuts() && w.cinema(1.0).is_none_or(|p| p.eye.distance(first.eye) + p.target.distance(first.target) + (p.lens - first.lens).abs() < 0.001));
            w.step([IDLE; 2]);
        }
    }

    /// 너새와 말하는 동안 혼자든 둘이든 말하는 이의 얼굴 쪽에서, 물러나 파묻히지 않은 자리에서 비춘다.
    #[test]
    fn neosae_and_the_two_are_seen_from_the_front() {
        for players in [&[0][..], &[1], &[0, 1]] {
            let mut w = World::new(crate::garden::nest::level());
            w.story = true;
            w.face_boss(0);
            players.iter().for_each(|&i| w.join(i));
            w.cut_cameras();
            while w.talk.is_none() {
                w.step([w.bot(0), w.bot(1)]);
            }
            let mut lines = 0;
            while let Some(who) = w.talk.as_ref().map(|t| t.line().who) {
                let (body, take) = (w.body(who).unwrap(), w.cinema.take.unwrap());
                let way = (take.at(take.all as f32).eye - body.foot).with_y(0.0);
                assert!(way.normalize().dot(body.front) > 0.45 && way.length() > 2.0, "{players:?} {who:?} {way}");
                lines += 1;
                while w.talk.as_ref().is_some_and(|t| t.line().who == who) {
                    let jump = !w.players.iter().flatten().any(|p| p.held.jump);
                    w.step([Input { jump, ..IDLE }; 2]);
                }
            }
            assert!(lines > 3);
        }
    }
}
