//! 팔랑과의 승부. 판마다 다른 놀이를 한 화면에서 함께 한다.
//!
//! 자리는 언덕 위 하늘에 세운 한 면(`Vec2`)에서 잰다. 맞아도 잠깐 방울에 싸일 뿐 지는 일은 없고, 모은 것은 동전이 된다.

use std::collections::{HashMap, VecDeque};

use glam::{Vec2, Vec3};

use super::{act, hill};
use crate::camera::{Pose, View};
use crate::castle::Place;
use crate::rpg::Event;
use crate::{DT, Input, RADIUS, State, World};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Game {
    /// 구름 사이를 날며 위로 쏜다. 쏘아 올린 종을 받으면 동전이다.
    Flight,
    /// 방울을 달고 떠올라 위에서 부딪쳐 상대의 방울을 터뜨린다.
    Balloon,
    /// 저마다의 미로를 지나 등불의 양옆에 함께 선다. 혼자면 거울 속의 몸이 똑같이 움직인다.
    Maze,
    /// 저절로 흐르는 길을 뛰고 쏘며 달아나는 팔랑을 쫓는다.
    Run,
    /// 빛나는 곳을 보고 뛰거나 숙여 피한 뒤 친다.
    Duel,
}

pub const GAMES: [Game; 5] = [Game::Flight, Game::Balloon, Game::Maze, Game::Run, Game::Duel];

/// 판을 알리며 해 보게 하는 동안과, 이긴 뒤 숨을 고르는 틱.
pub const READY: u32 = 150;
pub const CHEER: u32 = 110;
/// 다 해 보지 않은 사람을 이만큼까지 기다린다.
const WAIT: u32 = 60 * 20;
/// 한 판을 이긴 몫.
const PRIZE: u32 = 5;
/// 방울에 싸이는 틱과, 나온 뒤 다치지 않는 틱.
const DOWN: u32 = 70;
const SAFE: u32 = 100;
/// 면의 반쪽 너비와 높이.
pub const HALF: Vec2 = Vec2::new(14.0, 7.6);
/// 언덕에서 이만큼 위에 면을 세운다.
const LIFT: f32 = 60.0;

/// 쫓을 때 팔랑이 견디는 방울의 수. 혼자와 둘이다.
const CHASE: [u32; 2] = [40, 70];
/// 방울 싸움의 분신의 수와 팔랑이 단 방울의 수.
const WINGED: u32 = 5;
const CROWN: u32 = 3;
/// 방울 싸움의 단: 서쪽 끝, 동쪽 끝, 윗면.
pub const LEDGES: [[f32; 3]; 4] = [[-13.0, -7.0, -2.4], [7.0, 13.0, -2.4], [-3.5, 3.5, 1.2], [-14.0, 14.0, -6.8]];

/// 덤비는 상대가 오르는 끝. 사람은 늘 이보다 높이 올라 덮칠 수 있다.
const SKY: Vec2 = Vec2::new(HALF.x - 1.0, HALF.y - 3.6);

/// 미로 한쪽의 칸 수와 한 칸의 크기, 미로의 수.
pub const GRID: [usize; 2] = [7, 9];
pub const CELL: f32 = 1.6;
const MAZES: u32 = 3;
/// 한 칸을 걷는 틱과, 가시덤불을 헤치는 틱.
const PACE: u32 = 9;
const TANGLED: u32 = 36;

/// 달리는 길의 길이와 바닥, 흐르는 빠르기.
pub const COURSE: f32 = 190.0;
pub const GROUND: f32 = -4.6;
const FLOW: f32 = 6.0;
/// 길에 놓인 것. 구덩이는 처음과 끝, 나머지는 선 자리다.
pub const PITS: [[f32; 2]; 6] = [[38.0, 41.0], [66.0, 69.5], [92.0, 95.0], [118.0, 121.5], [140.0, 143.0], [163.0, 166.5]];
pub const ROCKS: [f32; 7] = [28.0, 52.0, 80.0, 105.0, 130.0, 152.0, 176.0];
const PATROLS: [f32; 9] = [34.0, 47.0, 60.0, 75.0, 88.0, 111.0, 126.0, 147.0, 171.0];
pub const EGG: f32 = 57.0;

/// 맞붙는 바닥과, 팔랑이 견디는 횟수. 혼자와 둘이다.
pub const FLOOR: f32 = -2.4;
const STAMINA: [u32; 2] = [24, 40];
/// 노리는 곳을 알리는 틱, 치는 틱, 지쳐서 쉬는 틱.
pub const TELL: u32 = 50;
const STRIKE: u32 = 14;
const TIRED: u32 = 70;
/// 주먹이 닿는 거리와, 이보다 가까이 서지 않는 거리.
const REACH: f32 = 2.6;
const CLOSE: f32 = 1.7;

#[derive(Clone, Copy, Default, Debug)]
pub struct Body {
    pub at: Vec2,
    pub was: Vec2,
    pub vel: Vec2,
    /// 보는 쪽. 1이면 오른쪽이다.
    pub face: f32,
    /// 방울에 싸인 남은 틱과 다치지 않는 남은 틱.
    pub down: u32,
    pub safe: u32,
    pub ground: bool,
    pub duck: bool,
    /// 달고 있는 방울이나 타고 있는 구름의 수.
    pub lives: u32,
    /// 다시 치거나 쏘거나 날갯짓할 때까지의 틱.
    wait: u32,
    /// 미로의 칸과, 가고 있는 칸, 남은 틱과 처음 틱.
    cell: [usize; 2],
    next: [usize; 2],
    walk: [u32; 2],
    jump: bool,
}

/// 바람의 분신.
#[derive(Clone, Copy, Debug)]
pub struct Foe {
    pub at: Vec2,
    pub was: Vec2,
    vel: Vec2,
    /// 미로에서 맡은 쪽.
    side: usize,
    pub ticks: u32,
    alive: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Shot,
    /// 팔랑이 뿌린 씨앗.
    Seed,
    /// 쏘면 다시 튀어 오른다. 튄 횟수가 셋이면 금빛이 된다.
    Bell(u32),
    Coin,
}

#[derive(Clone, Copy, Debug)]
pub struct Bit {
    pub kind: Kind,
    pub at: Vec2,
    pub was: Vec2,
    vel: Vec2,
    ticks: u32,
}

#[derive(Clone, Debug)]
pub struct Bout {
    pub round: usize,
    pub ticks: u32,
    /// 판을 이긴 뒤의 틱. 0이면 하는 중이다.
    pub won: u32,
    /// 이 승부에서 모은 동전.
    pub coins: u32,
    pub done: u32,
    pub need: u32,
    pub bodies: [Body; 2],
    pub foes: Vec<Foe>,
    pub bits: Vec<Bit>,
    /// 팔랑의 자리와, 다치지 않는 남은 틱.
    pub rival: Body,
    /// 달리는 길에서 흘러간 거리.
    pub scroll: f32,
    /// 미로 두 쪽의 벽과 가시덤불.
    pub walls: [Vec<bool>; 2],
    pub webs: [Vec<bool>; 2],
    /// 맞붙을 때 팔랑이 하는 것: 다가오기 0, 알리기 1, 치기 2, 지치기 3. 노리는 곳이 머리면 `high`다.
    pub stance: u32,
    pub beat: u32,
    pub high: bool,
    /// 연습하며 해 본 동작(`drills`의 차례)과, 다 해 보기를 기다린 틱.
    pub tried: [Vec<bool>; 2],
    pub waited: u32,
    here: [bool; 2],
    events: Vec<(Event, Vec2)>,
}

/// 0~1의 고른 값.
fn chance(n: u32) -> f32 {
    let n = n.wrapping_mul(0x9e37_79b1);
    let n = (n ^ n >> 15).wrapping_mul(0x85eb_ca6b);
    ((n ^ n >> 13) & 0xffff) as f32 / 65536.0
}

fn index([x, y]: [usize; 2]) -> usize {
    y * GRID[0] + x
}

/// 미로의 출발하는 칸과 등불 옆의 칸. 바깥쪽이 0번 열, 아래가 0번 줄이다.
const START: [usize; 2] = [GRID[0] - 1, 0];
const LANTERN: [usize; 2] = [GRID[0] - 1, GRID[1] - 1];

/// 미로 한쪽의 칸이 놓인 자리.
pub fn cell_at(side: usize, x: f32, y: f32) -> Vec2 {
    let out = (GRID[0] as f32 - x) * CELL;
    Vec2::new(if side == 0 { -out } else { out }, (y - (GRID[1] - 1) as f32 / 2.0) * CELL - 0.4)
}

fn neighbor([x, y]: [usize; 2], [dx, dy]: [i32; 2], walls: &[bool]) -> Option<[usize; 2]> {
    let (x, y) = (x as i32 + dx, y as i32 + dy);
    let inside = (0..GRID[0] as i32).contains(&x) && (0..GRID[1] as i32).contains(&y);
    let to = [x.max(0) as usize, y.max(0) as usize];
    (inside && !walls[index(to)]).then_some(to)
}

const WAYS: [[i32; 2]; 4] = [[1, 0], [-1, 0], [0, 1], [0, -1]];

/// 한 칸 걸러 놓인 방을 이어 판 미로. 막다른 길이 적게 몇 군데를 더 뚫는다.
fn carve(seed: u32) -> Vec<bool> {
    let mut walls = vec![true; GRID[0] * GRID[1]];
    let mut n = seed * 1000;
    let mut roll = |most: usize| {
        n += 1;
        (chance(n) * most as f32) as usize
    };
    let mut path = vec![START];
    walls[index(START)] = false;
    while let Some(&[x, y]) = path.last() {
        let open: Vec<_> = WAYS.iter().filter_map(|[dx, dy]| {
            let to = [x as i32 + dx * 2, y as i32 + dy * 2];
            let inside = (0..GRID[0] as i32).contains(&to[0]) && (0..GRID[1] as i32).contains(&to[1]);
            let to = [to[0].max(0) as usize, to[1].max(0) as usize];
            (inside && walls[index(to)]).then_some((to, [(x + to[0]) / 2, (y + to[1]) / 2]))
        }).collect();
        if open.is_empty() {
            path.pop();
            continue;
        }
        let (to, between) = open[roll(open.len())];
        (walls[index(to)], walls[index(between)]) = (false, false);
        path.push(to);
    }
    for _ in 0..5 {
        let (x, y) = (roll(GRID[0]), roll(GRID[1]));
        if (x + y) % 2 == 1 {
            walls[index([x, y])] = false;
        }
    }
    walls
}

/// 두 몸이 함께 등불에 닿는 가장 짧은 첫 걸음. 혼자일 때 둘은 늘 같은 쪽으로 움직인다.
fn mirrored(from: [[usize; 2]; 2], walls: &[Vec<bool>; 2]) -> Option<[i32; 2]> {
    let (mut seen, mut open) = (HashMap::from([(from, [0, 0])]), VecDeque::from([from]));
    while let Some(now) = open.pop_front() {
        if now == [LANTERN; 2] {
            return Some(seen[&now]);
        }
        for way in WAYS {
            let to = [0, 1].map(|s| neighbor(now[s], way, &walls[s]).unwrap_or(now[s]));
            if !seen.contains_key(&to) {
                let first = if now == from { way } else { seen[&now] };
                seen.insert(to, first);
                open.push_back(to);
            }
        }
    }
    None
}

impl Body {
    fn new(at: Vec2) -> Self {
        Self { at, was: at, face: 1.0, ..Default::default() }
    }

    fn ready(&self) -> bool {
        self.down == 0
    }

    /// 떨어지고, 지나온 높이의 단에 내려선다.
    fn fall(&mut self, gravity: f32, tops: impl Iterator<Item = f32>) {
        self.vel.y = (self.vel.y - gravity * DT).max(-18.0);
        self.at += self.vel * DT;
        self.ground = false;
        for top in tops {
            if self.vel.y <= 0.0 && self.was.y - RADIUS >= top - 0.01 && self.at.y - RADIUS <= top {
                (self.at.y, self.vel.y, self.ground) = (top + RADIUS, 0.0, true);
            }
        }
    }
}

impl Bout {
    pub fn new(round: usize, here: [bool; 2]) -> Self {
        let mut b = Self {
            round,
            ticks: 0,
            won: 0,
            coins: 0,
            done: 0,
            need: 1,
            bodies: [Body::default(); 2],
            foes: vec![],
            bits: vec![],
            rival: Body::default(),
            scroll: 0.0,
            walls: Default::default(),
            webs: Default::default(),
            stance: 0,
            beat: 0,
            high: true,
            tried: Default::default(),
            waited: 0,
            here,
            events: vec![],
        };
        b.deal();
        b
    }

    pub fn game(&self) -> Game {
        GAMES[self.round]
    }

    /// 지금 판이 끝난 정도(0~1).
    pub fn part(&self) -> f32 {
        if self.won > 0 { 1.0 } else { (self.done as f32 / self.need as f32).min(1.0) }
    }

    fn solo(&self) -> bool {
        self.here != [true; 2]
    }

    /// 판을 차린다.
    fn deal(&mut self) {
        (self.ticks, self.won, self.done, self.scroll) = (0, 0, 0, 0.0);
        (self.tried, self.waited) = (Default::default(), 0);
        self.foes.clear();
        self.bits.clear();
        let team = usize::from(!self.solo());
        let (y, rival) = match self.game() {
            Game::Flight => (-5.0, Vec2::new(0.0, 5.6)),
            Game::Balloon => (LEDGES[3][2] + RADIUS, Vec2::new(0.0, 4.6)),
            Game::Maze => (0.0, Vec2::new(0.0, -0.6)),
            Game::Run => (GROUND + RADIUS, Vec2::new(11.0, 2.5)),
            Game::Duel => (FLOOR + RADIUS, Vec2::new(5.0, FLOOR + 1.5)),
        };
        self.rival = Body::new(rival);
        self.bodies = [-1.0, 1.0].map(|side| Body { lives: if self.game() == Game::Balloon { 2 } else { 0 }, ..Body::new(Vec2::new(if self.game() == Game::Balloon { 4.0 } else { 1.2 } * side - if matches!(self.game(), Game::Run | Game::Duel) { 5.0 } else { 0.0 }, y)) });
        self.need = match self.game() {
            Game::Flight => CHASE[team],
            Game::Balloon => WINGED + CROWN,
            Game::Maze => MAZES,
            Game::Run => COURSE as u32,
            Game::Duel => STAMINA[team],
        };
        match self.game() {
            Game::Balloon => self.foes = (0..WINGED).map(|n| foe(Vec2::new([-10.0, 10.0, -5.0, 5.0, 0.0][n as usize], 3.0 + n as f32 * 0.6), 0)).collect(),
            Game::Maze => self.lay(0),
            Game::Run => {
                self.foes = PATROLS.iter().map(|&x| foe(Vec2::new(x, GROUND + 0.8), 0)).collect();
                self.bits = (6..(COURSE / 4.0) as u32 - 2).map(|n| bit(Kind::Coin, Vec2::new(n as f32 * 4.0, GROUND + if over_pit(n as f32 * 4.0) { 3.4 } else { 1.0 }), Vec2::ZERO)).collect();
            }
            Game::Duel => (self.stance, self.beat) = (0, 0),
            Game::Flight => {}
        }
    }

    /// `n`번째 미로를 깐다.
    fn lay(&mut self, n: u32) {
        self.walls = [0, 1].map(|side| carve(1 + n * 2 + side));
        for side in 0..2 {
            let open = |k: usize| !self.walls[side][k] && k != index(START) && k != index(LANTERN);
            self.webs[side] = (0..self.walls[side].len()).map(|k| open(k) && chance(k as u32 + 70 * n + 900 * side as u32) < 0.09 * (n + 1) as f32).collect();
            let b = &mut self.bodies[side];
            (b.cell, b.next, b.walk) = (START, START, [0, 1]);
            b.at = cell_at(side, START[0] as f32, START[1] as f32);
            b.was = b.at;
        }
        self.foes = (0..if n == 0 { 0 } else { 2 }).map(|side| Foe { vel: Vec2::ZERO, ..foe(cell_at(side, 0.0, 4.0), side) }).collect();
    }

    /// 다쳐서 잠깐 방울에 싸인다. 구름을 타고 있으면 구름만 잃는다.
    fn hurt(&mut self, i: usize) {
        let b = &mut self.bodies[i];
        if b.down > 0 || b.safe > 0 {
            return;
        }
        if self.round == 3 && b.lives > 0 {
            (b.lives, b.safe) = (0, SAFE);
        } else {
            (b.down, b.vel) = (DOWN, Vec2::ZERO);
        }
        self.events.push((Event::Pop(1.0), b.at));
    }

    fn earn(&mut self, coins: u32, at: Vec2) {
        self.coins += coins;
        self.events.push((Event::Pick, at));
    }

    /// 분신을 터뜨린다.
    fn pop(&mut self, n: usize) {
        self.foes[n].alive = false;
        self.events.push((Event::Pop(0.9), self.foes[n].at));
    }

    /// 한 틱. 마지막 판까지 이기고 숨을 고르면 `true`.
    pub fn step(&mut self, inputs: [Input; 2], here: [bool; 2]) -> bool {
        self.here = here;
        self.ticks += 1;
        for b in self.bodies.iter_mut().chain([&mut self.rival]) {
            b.was = b.at;
            b.safe = b.safe.saturating_sub(1);
            b.wait = b.wait.saturating_sub(1);
            if b.down > 0 {
                b.down -= 1;
                if b.down == 0 {
                    b.safe = SAFE;
                }
            }
        }
        self.foes.iter_mut().for_each(|f| (f.was, f.ticks) = (f.at, f.ticks + 1));
        for b in &mut self.bits {
            b.was = b.at;
            b.at += b.vel * DT;
            b.ticks += 1;
        }
        if self.won > 0 {
            self.won += 1;
            self.bodies.iter_mut().for_each(|b| b.vel = Vec2::ZERO);
            if self.won <= CHEER {
                return false;
            }
            if self.round + 1 == GAMES.len() {
                return true;
            }
            self.round += 1;
            self.deal();
            return false;
        }
        let live = self.live();
        match self.game() {
            Game::Maze if !live => {}
            Game::Flight => self.flight(inputs),
            Game::Balloon => self.balloon(inputs),
            Game::Maze => self.maze(inputs),
            Game::Run => self.run(inputs),
            Game::Duel => self.duel(inputs),
        }
        self.foes.retain(|f| f.alive);
        for (b, input) in self.bodies.iter_mut().zip(inputs) {
            b.jump = input.jump || input.attack;
        }
        if !live {
            for i in self.players() {
                let now = self.drills(&inputs[i]);
                self.tried[i].resize(now.len(), false);
                self.tried[i].iter_mut().zip(now).for_each(|(done, now)| *done |= now);
            }
            if self.ticks == READY && self.waited < WAIT && self.players().any(|i| self.tried[i].contains(&false)) {
                (self.ticks, self.waited) = (READY - 1, self.waited + 1);
            }
            return false;
        }
        if self.done >= self.need {
            self.won = 1;
            self.bits.clear();
            self.foes.clear();
            self.earn(PRIZE, self.rival.at);
            self.events.push((Event::Downed, self.rival.at));
        }
        false
    }

    /// 연습이 끝나고 겨루는 중인지. 연습하는 동안에는 움직임만 되고 상대는 가만히 있다.
    pub fn live(&self) -> bool {
        self.ticks > READY
    }

    /// 이 판에서 쓰는 동작을 지금 하고 있는지. 화면에 적는 차례와 같다. 미로는 첫 판에 상대가 없어 따로 해 보지 않는다.
    fn drills(&self, input: &Input) -> Vec<bool> {
        let push = input.stick.length() > 0.4;
        match self.game() {
            Game::Flight => vec![push, input.attack || input.jump],
            Game::Balloon => vec![push, input.jump || input.attack],
            Game::Maze => vec![],
            Game::Run => vec![input.jump, input.attack],
            Game::Duel => vec![input.attack, input.jump || input.stick.y > 0.7, input.stick.y < -0.5],
        }
    }

    fn players(&self) -> impl Iterator<Item = usize> + use<> {
        let here = self.here;
        (0..2).filter(move |&i| here[i])
    }

    /// 살아 있는 사람 가운데 `at`에 가장 가까운 사람의 자리.
    fn nearest(&self, at: Vec2) -> Vec2 {
        self.players().map(|i| self.bodies[i].at).min_by(|a, b| a.distance(at).total_cmp(&b.distance(at))).unwrap_or(at)
    }

    fn flight(&mut self, inputs: [Input; 2]) {
        for i in self.players() {
            let b = &mut self.bodies[i];
            if !b.ready() {
                continue;
            }
            b.vel = b.vel.lerp(inputs[i].stick.clamp_length_max(1.0) * 10.0, 0.25);
            b.at = (b.at + b.vel * DT).clamp(Vec2::new(-HALF.x + 0.8, -HALF.y + 0.8), Vec2::new(HALF.x - 0.8, 3.0));
            if (inputs[i].attack || inputs[i].jump) && b.wait == 0 {
                b.wait = 11;
                let at = b.at + Vec2::Y * 0.9;
                self.bits.push(bit(Kind::Shot, at, Vec2::Y * 20.0));
            }
        }
        if !self.live() {
            return;
        }
        let t = self.ticks - READY;
        // 분신은 물결치며 내려오고, 팔랑은 오가며 가까운 사람에게 씨앗을 던진다.
        if t % 75 == 30 {
            self.foes.push(foe(Vec2::new((chance(t) - 0.5) * 22.0, HALF.y + 1.0), 0));
        }
        for f in &mut self.foes {
            f.at += Vec2::new((f.ticks as f32 * 0.06).sin() * 3.0, -2.6) * DT;
            f.alive &= f.at.y > -HALF.y - 1.0;
        }
        self.rival.at = Vec2::new((t as f32 * 0.012).sin() * 9.5, 5.6 + (t as f32 * 0.05).sin() * 0.4);
        if t.is_multiple_of(90) {
            let to = self.nearest(self.rival.at) - self.rival.at;
            self.bits.push(bit(Kind::Seed, self.rival.at - Vec2::Y, to.normalize_or(Vec2::NEG_Y) * 5.5));
        }
        let mut born = vec![];
        for n in 0..self.bits.len() {
            let Bit { kind, at, .. } = self.bits[n];
            match kind {
                Kind::Shot => {
                    let hit = self.foes.iter().position(|f| f.alive && f.at.distance(at) < 1.2);
                    let bell = self.bits.iter().position(|b| matches!(b.kind, Kind::Bell(_)) && b.at.distance(at) < 1.0);
                    if let Some(k) = hit {
                        self.pop(k);
                        born.push(bit(Kind::Bell(0), self.foes[k].at, Vec2::Y * 5.0));
                    } else if let Some(k) = bell {
                        let Kind::Bell(times) = self.bits[k].kind else { continue };
                        (self.bits[k].kind, self.bits[k].vel) = (Kind::Bell((times + 1).min(3)), Vec2::Y * 7.0);
                    } else if self.rival.at.distance(at) < 1.7 {
                        self.done += 1;
                        self.rival.safe = 6;
                    } else {
                        continue;
                    }
                    self.bits[n].ticks = u32::MAX / 2;
                }
                Kind::Seed => {
                    if let Some(i) = self.players().find(|&i| self.bodies[i].at.distance(at) < 0.9) {
                        self.hurt(i);
                    }
                }
                Kind::Bell(_) | Kind::Coin => self.bits[n].vel.y = (self.bits[n].vel.y - 9.0 * DT).max(-3.5),
            }
        }
        self.bits.extend(born);
        self.collect();
        for i in self.players() {
            if self.foes.iter().any(|f| f.alive && f.at.distance(self.bodies[i].at) < 1.1) {
                self.hurt(i);
            }
        }
        self.bits.retain(|b| b.ticks < 600 && b.at.abs().cmplt(HALF + 2.0).all());
    }

    /// 종과 동전을 줍는다. 달리는 길의 동전은 길에서 잰 자리에 있다.
    fn collect(&mut self) {
        let shift = Vec2::X * self.scroll;
        for i in self.players() {
            let at = self.bodies[i].at;
            for n in 0..self.bits.len() {
                let Bit { kind, at: spot, ticks, .. } = self.bits[n];
                let worth = match kind {
                    Kind::Bell(3) => 3,
                    Kind::Bell(_) | Kind::Coin => 1,
                    _ => continue,
                };
                if ticks < u32::MAX / 2 && (spot - shift).distance(at) < 1.3 {
                    self.bits[n].ticks = u32::MAX / 2;
                    self.earn(worth, at);
                }
            }
        }
        self.bits.retain(|b| b.ticks < u32::MAX / 2);
    }

    fn balloon(&mut self, inputs: [Input; 2]) {
        let tops = |x: f32| LEDGES.iter().filter(move |l| (l[0] - 0.3..l[1] + 0.3).contains(&x)).map(|l| l[2]);
        let round = |b: &mut Body| {
            // 옆으로 나가면 반대쪽에서 들어온다.
            if b.at.x.abs() > HALF.x + 0.5 {
                let over = b.at.x.signum() * (HALF.x + 0.5) * 2.0;
                (b.at.x, b.was.x) = (b.at.x - over, b.was.x - over);
            }
            if b.at.y > HALF.y - 1.2 {
                (b.at.y, b.vel.y) = (HALF.y - 1.2, b.vel.y.min(0.0));
            }
        };
        for i in self.players() {
            let b = &mut self.bodies[i];
            if !b.ready() {
                if b.down == 1 {
                    b.lives = 2;
                }
                continue;
            }
            let push = inputs[i].stick.x.clamp(-1.0, 1.0);
            b.vel.x += (push * 7.0 - b.vel.x) * if b.ground { 0.2 } else { 0.06 };
            // 누르고 있어도 고르게 날갯짓한다.
            if (inputs[i].jump || inputs[i].attack) && (b.wait == 0 || !b.jump && b.wait < 8) {
                (b.wait, b.vel.y) = (14, (b.vel.y + 4.6).clamp(2.5, 6.0));
            }
            b.fall(9.0, tops(b.at.x));
            round(b);
        }
        if !self.live() {
            return;
        }
        // 분신은 사람보다 조금 위로 천천히 떠온다. 셋씩만 덤빈다.
        let t = self.ticks;
        for n in 0..self.foes.len() {
            let f = self.foes[n];
            let prey = self.nearest(f.at);
            let goal = if n < 3 { prey + Vec2::Y * (0.4 + (t as f32 * 0.02 + n as f32 * 2.0).sin() * 2.0) } else { f.at + Vec2::new(0.0, (t as f32 * 0.04 + n as f32).sin()) };
            let vel = f.vel + ((goal - f.at).clamp_length_max(2.4) - f.vel) * 0.03;
            (self.foes[n].vel, self.foes[n].at) = (vel, (f.at + vel * DT).clamp(-HALF + 1.0, SKY));
        }
        let left = WINGED.saturating_sub(self.done);
        let bold = left == 0;
        let goal = if bold { self.nearest(self.rival.at) + Vec2::Y * (1.0 + (t as f32 * 0.03).sin() * 2.2) } else { Vec2::new((t as f32 * 0.01).sin() * 6.0, 5.4) };
        let r = &mut self.rival;
        r.vel += ((goal - r.at).clamp_length_max(if r.safe > 0 { 6.0 } else { 3.0 }) - r.vel) * 0.04;
        r.at = (r.at + r.vel * DT).clamp(-HALF + 1.5, if bold { SKY } else { HALF - 1.5 });
        r.lives = (WINGED + CROWN).saturating_sub(self.done).min(CROWN);
        for i in self.players() {
            for n in 0..self.foes.len() {
                if !self.foes[n].alive || !self.meet(i, self.foes[n].at, 1.3) {
                    continue;
                }
                self.pop(n);
                self.done += 1;
                self.earn(1, self.foes[n].at);
            }
            if bold && self.rival.safe == 0 && self.meet(i, self.rival.at, 1.7) {
                (self.rival.safe, self.done) = (80, self.done + 1);
                self.events.push((Event::Pop(1.2), self.rival.at));
            }
        }
    }

    /// 방울 싸움에서 `at`의 상대와 부딪친다. 더 높은 쪽이 이긴다. 사람이 이기면 `true`.
    fn meet(&mut self, i: usize, at: Vec2, reach: f32) -> bool {
        let b = &mut self.bodies[i];
        if !b.ready() || b.at.distance(at) > reach {
            return false;
        }
        if b.at.y > at.y + 0.1 {
            b.vel.y = 5.0;
            return true;
        }
        if b.safe == 0 {
            b.lives = b.lives.saturating_sub(1);
            (b.safe, b.vel) = (60, Vec2::new((b.at.x - at.x).signum() * 5.0, -3.0));
            let (at, out) = (b.at, b.lives == 0);
            self.events.push((Event::Pop(0.7), at));
            if out {
                self.bodies[i].safe = 0;
                self.hurt(i);
            }
        }
        false
    }

    fn maze(&mut self, inputs: [Input; 2]) {
        let solo = self.solo();
        let lead = usize::from(!self.here[0]);
        let idle = |b: &Body| b.walk[0] == 0;
        let both = self.bodies.iter().all(idle);
        for side in 0..2 {
            let who = if solo { lead } else { side };
            if !self.bodies[who].ready() {
                continue;
            }
            let b = &mut self.bodies[side];
            if b.walk[0] > 0 {
                b.walk[0] -= 1;
                if b.walk[0] == 0 {
                    b.cell = b.next;
                    self.webs[side][index(b.cell)] = false;
                }
            } else if !solo || both {
                let stick = inputs[who].stick;
                // 두 쪽은 거울이라 안쪽으로 가는 방향이 서로 반대다.
                let inward = stick.x * if who == 0 { 1.0 } else { -1.0 };
                let across = [i32::from(inward.abs() > 0.4) * inward.signum() as i32, 0];
                let along = [0, i32::from(stick.y.abs() > 0.4) * stick.y.signum() as i32];
                // 많이 기울인 쪽이 막혔으면 다른 쪽으로 돈다. 모퉁이에서 걸리지 않는다. 혼자면 두 몸이 어긋나지 않게 한쪽만 본다.
                let order = if inward.abs() > stick.y.abs() { [across, along] } else { [along, across] };
                let ways = &order[..if solo { 1 } else { 2 }];
                if let Some(to) = ways.iter().filter(|w| **w != [0, 0]).find_map(|w| neighbor(b.cell, *w, &self.walls[side])) {
                    let pace = if self.webs[side][index(to)] { TANGLED } else { PACE };
                    (b.next, b.walk) = (to, [pace; 2]);
                }
            }
            let part = 1.0 - b.walk[0] as f32 / b.walk[1] as f32;
            let [from, to] = [b.cell, b.next].map(|c| cell_at(side, c[0] as f32, c[1] as f32));
            b.at = from.lerp(to, if b.walk[0] == 0 { 1.0 } else { part });
            b.vel = (b.at - b.was) / DT;
        }
        // 분신은 갈림길마다 아무 데로나 간다. 덤비지는 않는다.
        for n in 0..self.foes.len() {
            let Foe { side, ticks, at, .. } = self.foes[n];
            let near = (0..GRID[1]).flat_map(|y| (0..GRID[0]).map(move |x| [x, y])).filter(|&c| !self.walls[side][index(c)]).min_by(|&a, &b| {
                let far = |c: [usize; 2]| cell_at(side, c[0] as f32, c[1] as f32).distance(at);
                far(a).total_cmp(&far(b))
            });
            let Some(cell) = near else { continue };
            if ticks % 30 == 1 {
                let open: Vec<_> = WAYS.iter().filter_map(|w| neighbor(cell, *w, &self.walls[side])).filter(|&c| c[1] > 1 || c[0] < 4).collect();
                let to = open.get((chance(self.ticks + n as u32 * 77) * open.len() as f32) as usize).copied().unwrap_or(cell);
                self.foes[n].vel = (cell_at(side, to[0] as f32, to[1] as f32) - at) / (30.0 * DT);
            }
            let vel = self.foes[n].vel;
            self.foes[n].at += vel * DT;
            if self.here[side] && self.bodies[side].at.distance(self.foes[n].at) < 0.9 {
                self.hurt(side);
            }
        }
        if self.bodies.iter().all(|b| b.cell == LANTERN && b.walk[0] == 0) {
            self.done += 1;
            self.earn(3, Vec2::new(0.0, cell_at(0, 0.0, LANTERN[1] as f32).y));
            if self.done < MAZES {
                self.lay(self.done);
            }
        }
    }

    fn run(&mut self, inputs: [Input; 2]) {
        if self.live() {
            self.scroll += FLOW * DT;
        }
        self.done = self.scroll as u32;
        let scroll = self.scroll;
        let ride = |b: &Body| b.lives > 0;
        for i in self.players() {
            let b = &mut self.bodies[i];
            if b.ready() {
                b.vel.x += (inputs[i].stick.x.clamp(-1.0, 1.0) * 6.5 - b.vel.x) * 0.2;
                if inputs[i].jump && !b.jump && b.ground {
                    b.vel.y = if ride(b) { 15.0 } else { 13.0 };
                } else if !inputs[i].jump && b.vel.y > 6.0 {
                    b.vel.y = 6.0;
                }
                let flat = (!over_pit(b.at.x + scroll)).then_some(GROUND);
                b.fall(30.0, flat.into_iter());
                b.at.x = b.at.x.clamp(-HALF.x + 1.0, HALF.x - 4.0);
                if inputs[i].attack && b.wait == 0 {
                    b.wait = 16;
                    let at = b.at + Vec2::new(0.9 + scroll, 0.3);
                    self.bits.push(bit(Kind::Shot, at, Vec2::X * 20.0));
                }
            } else {
                // 싸인 동안에는 가운데로 떠와서 땅 위에서 풀린다.
                b.at = b.at.lerp(Vec2::new(-5.0, GROUND + 2.5), 0.06);
                if b.down == 1 && over_pit(b.at.x + scroll) {
                    b.down = 2;
                }
            }
            let at = b.at + Vec2::X * scroll;
            if at.y < -HALF.y || ROCKS.iter().any(|&x| (at.x - x).abs() < 1.0 && at.y < GROUND + 1.5) {
                if at.y < -HALF.y {
                    (self.bodies[i].lives, self.bodies[i].safe) = (0, 0);
                }
                self.hurt(i);
            }
            if self.foes.iter().any(|f| f.at.distance(at) < 1.1) {
                self.hurt(i);
            }
            if (at.x - EGG).abs() < 1.0 && self.bodies[i].ready() && self.bodies[i].lives == 0 && self.bodies[i].at.y < GROUND + 2.5 {
                // 알을 건드리면 꼬마 구름이 나와 태운다.
                self.bodies[i].lives = 1;
                self.events.push((Event::Heal(1.0), self.bodies[i].at));
            }
        }
        if !self.live() {
            return;
        }
        for f in self.foes.iter_mut().filter(|f| f.at.x - scroll < HALF.x + 2.0) {
            f.at.x -= 1.5 * DT;
            f.at.y = GROUND + 0.8 + (f.ticks as f32 * 0.1).sin() * 0.15;
            f.alive &= f.at.x - scroll > -HALF.x - 2.0;
        }
        for n in 0..self.bits.len() {
            let Bit { kind, at, .. } = self.bits[n];
            if kind == Kind::Shot && let Some(k) = self.foes.iter().position(|f| f.alive && f.at.distance(at) < 1.3) {
                self.pop(k);
                self.earn(1, self.foes[k].at - Vec2::X * scroll);
                self.bits[n].ticks = u32::MAX / 2;
            }
        }
        self.collect();
        self.bits.retain(|b| b.kind != Kind::Shot || b.ticks < 50);
        // 끝에 가까워지면 지친 팔랑이 뒤로 처진다.
        let near = ((scroll - COURSE + 25.0) / 25.0).clamp(0.0, 1.0);
        self.rival.at = Vec2::new(11.0 - near * 8.0, 2.5 - near * 3.5 + (self.ticks as f32 * 0.05).sin() * 0.6);
    }

    fn duel(&mut self, inputs: [Input; 2]) {
        let r = self.rival;
        let mut hits = 0;
        for i in self.players() {
            let b = &mut self.bodies[i];
            if !b.ready() {
                continue;
            }
            let stick = inputs[i].stick;
            b.duck = b.ground && stick.y < -0.5;
            let goal = if b.duck { 0.0 } else { stick.x.clamp(-1.0, 1.0) * 6.0 };
            b.vel.x += (goal - b.vel.x) * 0.3;
            if (inputs[i].jump || stick.y > 0.7) && b.ground {
                b.vel.y = 10.5;
            }
            b.fall(26.0, [FLOOR].into_iter());
            // 겹쳐 서지 않게 밀어낸다. 덮쳐 올 때는 지나간다.
            let apart = b.at.x - r.at.x;
            if self.stance != 2 && apart.abs() < CLOSE {
                b.at.x = r.at.x + if apart < 0.0 { -CLOSE } else { CLOSE };
            }
            b.at.x = b.at.x.clamp(-10.0, 10.0);
            b.face = (r.at.x - b.at.x).signum();
            if inputs[i].attack && !b.jump && b.wait == 0 && !b.duck {
                b.wait = 18;
                hits += u32::from((r.at.x - b.at.x).abs() < REACH);
            }
        }
        if !self.live() {
            return;
        }
        if hits > 0 && r.safe == 0 {
            // 지쳤을 때는 두 배로 듣는다.
            self.done += hits * if self.stance == 3 { 2 } else { 1 };
            self.rival.safe = 14;
            self.events.push((Event::Damage((hits * 10) as f32), r.at));
        }
        self.beat += 1;
        let prey = self.nearest(r.at);
        let gap = prey.x - r.at.x;
        self.rival.face = if self.stance == 2 { r.face } else { gap.signum() };
        let long = [180, TELL, STRIKE, TIRED][self.stance as usize];
        match self.stance {
            0 => self.rival.at.x += gap.signum() * (gap.abs() - 2.0).clamp(-1.0, 1.0) * 3.2 * DT,
            2 => {
                self.rival.at.x = (r.at.x + r.face * 9.0 * DT).clamp(-9.0, 9.0);
                for i in self.players() {
                    let b = self.bodies[i];
                    let away = if self.high { b.duck } else { b.at.y > FLOOR + RADIUS + 0.7 };
                    if (b.at.x - self.rival.at.x).abs() < 1.9 && !away {
                        self.hurt(i);
                    }
                }
            }
            _ => {}
        }
        if self.beat >= long || self.stance == 0 && gap.abs() < 2.4 && self.beat > 30 {
            (self.stance, self.beat) = ((self.stance + 1) % 4, 0);
            if self.stance == 1 {
                self.high = chance(self.ticks) < 0.5;
            }
        }
    }

    /// 화면. 맞붙을 때는 다가선다. 위의 상태판이 놀이를 가리지 않게 면을 조금 내려 담는다.
    pub(crate) fn view(&self, origin: Vec3) -> View {
        let (far, up) = if self.game() == Game::Duel { (14.0, 0.4) } else { (24.0, 1.2) };
        View::Fixed(Pose { lens: 42.0, ..Pose::new(origin + Vec3::new(0.0, up, far), origin + Vec3::Y * up) })
    }

    /// 판마다의 자동 입력.
    fn bot(&self, i: usize) -> Input {
        let b = &self.bodies[i];
        let t = self.ticks;
        let toward = |x: f32| Vec2::X * ((x - b.at.x) * 0.8).clamp(-1.0, 1.0);
        if !self.live() {
            let turn = (t + self.waited) / 12 % 4;
            return Input { stick: [Vec2::X, Vec2::ZERO, Vec2::NEG_Y, Vec2::ZERO][turn as usize], jump: turn == 1, attack: turn == 3, ..Default::default() };
        }
        match self.game() {
            Game::Flight => {
                let danger = self.bits.iter().filter(|q| q.kind == Kind::Seed).map(|q| q.at).chain(self.foes.iter().map(|f| f.at)).find(|q| q.distance(b.at) < 3.0);
                let stick = danger.map_or(toward(self.rival.at.x + [-0.8, 0.8][i]), |q| Vec2::X * if b.at.x > q.x { 1.0 } else { -1.0 });
                Input { stick, attack: true, ..Default::default() }
            }
            Game::Balloon => {
                let foes = self.foes.iter().map(|f| f.at).min_by(|p, q| p.distance(b.at).total_cmp(&q.distance(b.at)));
                let goal = foes.unwrap_or(self.rival.at);
                let above = b.at.y > goal.y + 1.0;
                // 높이를 먼저 잡고 덮친다.
                let stick = if above { toward(goal.x) } else { -toward(goal.x) * f32::from((goal.x - b.at.x).abs() < 3.0) };
                Input { stick, jump: b.at.y < goal.y + 1.8 && !(b.at.y > goal.y + 0.4 && (goal.x - b.at.x).abs() < 0.9), ..Default::default() }
            }
            Game::Maze => {
                let way = if self.solo() {
                    mirrored(self.bodies.map(|b| b.cell), &self.walls)
                } else {
                    mirrored([b.cell; 2], &[self.walls[i].clone(), self.walls[i].clone()])
                };
                let [x, y] = way.unwrap_or([0, 0]);
                Input { stick: Vec2::new(x as f32 * if i == 0 { 1.0 } else { -1.0 }, y as f32), ..Default::default() }
            }
            Game::Run => {
                let x = b.at.x + self.scroll;
                let ahead = |from: f32| (0.0..1.9).contains(&(from - x));
                let jump = PITS.iter().any(|p| ahead(p[0])) || ROCKS.iter().any(|&r| (0.0..2.6).contains(&(r - x))) || !b.ground && b.vel.y > 0.0;
                Input { stick: toward(-5.0 + 1.5 * i as f32), jump, attack: self.foes.iter().any(|f| (0.0..9.0).contains(&(f.at.x - x))), ..Default::default() }
            }
            Game::Duel => {
                let gap = self.rival.at.x - b.at.x;
                let near = gap.abs() < 2.2;
                let risk = self.stance == 1 && self.beat > TELL - 6 || self.stance == 2;
                let stick = if risk && self.high { Vec2::NEG_Y } else if near { Vec2::ZERO } else { Vec2::X * gap.signum() };
                Input { stick, jump: risk && !self.high, attack: near && !risk && t.is_multiple_of(4), ..Default::default() }
            }
        }
    }
}

fn foe(at: Vec2, side: usize) -> Foe {
    Foe { at, was: at, vel: Vec2::ZERO, side, ticks: 0, alive: true }
}

fn bit(kind: Kind, at: Vec2, vel: Vec2) -> Bit {
    Bit { kind, at, was: at, vel, ticks: 0 }
}

pub fn over_pit(x: f32) -> bool {
    PITS.iter().any(|p| (p[0]..p[1]).contains(&x))
}

impl World {
    /// 승부가 벌어지는 면의 가운데.
    pub fn bout_origin(&self) -> Vec3 {
        self.level.floor.as_ref().and_then(|f| f.boss.as_ref()).map_or(Vec3::ZERO, |b| hill::center(b) + Vec3::Y * LIFT)
    }

    /// 승부를 한 틱 옮긴다. 승부 중이면 `true`.
    pub(crate) fn step_bout(&mut self, inputs: [Input; 2]) -> bool {
        let here = self.players.each_ref().map(Option::is_some);
        let boss = self.level.floor.as_ref().filter(|f| f.place == Place::Garden).and_then(|f| f.boss.as_ref()).filter(|b| b.awake && b.hp > 0.0);
        let Some(boss) = boss.filter(|_| self.games) else { return false };
        // 언덕에 오른 사람이 있어야 시작한다.
        if self.bout.is_none() && !self.players.iter().flatten().any(|p| self.level.same_room(p.pos, boss.home)) {
            return false;
        }
        let first = self.bout.is_none();
        let mut bout = self.bout.take().unwrap_or_else(|| Bout::new((((1.0 - boss.hp / boss.max) * GAMES.len() as f32 + 0.01) as usize).min(GAMES.len() - 1), here));
        let before = (bout.round, bout.coins);
        let over = bout.step(inputs, here);
        self.party.purse += bout.coins - before.1;
        let origin = self.bout_origin();
        let at = |p: Vec2| origin + p.extend(0.0);
        for (event, p) in std::mem::take(&mut bout.events) {
            self.notify(event, at(p));
        }
        if over {
            self.settle_bout();
            return true;
        }
        let game = bout.game();
        let cut = first || before.0 != bout.round;
        let held = !bout.live();
        for (i, (p, input)) in self.players.iter_mut().zip(inputs).enumerate() {
            let Some(p) = p else { continue };
            let b = &bout.bodies[i];
            if cut {
                p.seat(at(b.at), Vec3::X);
            }
            p.prev_pos = if cut { at(b.at) } else { p.pos };
            p.pos = at(b.at);
            if (p.pos - p.prev_pos).length() > 4.0 {
                // 화면의 반대쪽으로 넘어갔다.
                p.prev_pos = p.pos;
            }
            p.safe = p.pos;
            p.vel = b.vel.extend(0.0) + Vec3::X * if game == Game::Run && !held && bout.won == 0 { FLOW } else { 0.0 };
            p.facing = match game {
                Game::Flight => Vec3::NEG_Z,
                Game::Balloon | Game::Maze if b.vel.x.abs() < 0.5 => if game == Game::Maze && b.vel.y > 0.5 { Vec3::NEG_Z } else if bout.won > 0 || held || b.vel.y < -0.5 && game == Game::Maze { Vec3::Z } else { p.facing },
                Game::Balloon | Game::Maze => Vec3::X * b.vel.x.signum(),
                Game::Run => Vec3::X,
                Game::Duel => Vec3::X * b.face,
            };
            if game == Game::Maze {
                p.vel = p.facing * b.vel.length();
            }
            let stands = match game {
                Game::Flight => false,
                Game::Maze => true,
                _ => b.ground,
            };
            p.ground = stands.then_some(Vec3::Y);
            p.gliding = game == Game::Flight && b.ready();
            p.rolling = b.duck && b.ready();
            p.state = if b.ready() { State::Active } else { State::Bubble { ticks: DOWN - b.down } };
            p.invulnerable = b.safe;
            p.cooldown = if game == Game::Balloon { 0 } else { b.wait };
            p.held = input;
        }
        let part = (bout.round as f32 + bout.part()) / GAMES.len() as f32;
        let floor = self.level.floor_mut();
        (floor.hazards, floor.props) = (vec![], vec![]);
        if let Some(b) = &mut floor.boss {
            let r = &bout.rival;
            // 미로에서는 등불 뒤에서 지켜본다.
            let pos = at(r.at) - Vec3::Z * if game == Game::Maze { 3.0 } else { 0.0 };
            b.prev_pos = if cut { pos } else { b.pos };
            b.pos = pos;
            b.hp = b.max * (1.0 - part).max(0.001);
            (b.flash, b.shield, b.guard) = (if r.safe > 0 { 24 } else { 0 }, 0, false);
            b.facing = match game {
                Game::Duel => Vec3::X * r.face,
                Game::Run => Vec3::new(-0.5, 0.0, 1.0).normalize(),
                _ => Vec3::Z,
            };
            b.dazed = if bout.won > 0 || game == Game::Duel && bout.stance == 3 { 30 } else { 0 };
            (b.act, b.ticks) = match (game, bout.stance) {
                (Game::Flight, _) => (act::SEEDS, (bout.ticks + bout.waited) % 22),
                // 머리를 칠 때는 두 팔을 휘두르고 다리를 칠 때는 몸을 던진다. 둘 다 치는 순간에 맞춘다.
                (Game::Duel, 1 | 2) => {
                    let since = bout.beat + if bout.stance == 2 { TELL } else { 0 };
                    if bout.high { (act::FAN, since.saturating_sub(TELL - 30)) } else { (act::SWOOP, 90 + since - TELL.min(since) - (TELL - since.min(TELL)).min(50)) }
                }
                _ => (act::DRIFT, bout.ticks + bout.waited),
            };
        }
        self.bout = Some(bout);
        if first {
            self.reveal = None;
        }
        if cut {
            self.cut_cameras();
        }
        true
    }

    /// 마지막 판까지 이겼다. 언덕으로 돌아와 여느 때처럼 보스를 쓰러뜨린다.
    fn settle_bout(&mut self) {
        let Some(boss) = self.level.floor.as_mut().and_then(|f| f.boss.as_mut()) else { return };
        let center = hill::center(boss);
        let home = center + hill::spot(3.6, 9.0) + Vec3::Y * boss.home.y;
        (boss.pos, boss.prev_pos, boss.facing) = (home, home, Vec3::Z);
        (boss.phase, boss.shield, boss.guard, boss.dazed) = (crate::boss::STEPS - 1, 0, false, 0);
        for (p, side) in self.players.iter_mut().zip([0.0, 0.25]) {
            let Some(p) = p else { continue };
            p.state = State::Active;
            p.seat(center + hill::spot(4.2 + side, 10.0) + Vec3::Y * RADIUS, Vec3::NEG_X);
            (p.rolling, p.gliding, p.ground) = (false, false, Some(Vec3::Y));
        }
        self.strike_boss(f32::MAX, None, home);
        self.cut_cameras();
    }

    /// 승부의 자동 입력.
    pub(crate) fn bout_bot(&self, i: usize) -> Option<Input> {
        self.bout.as_ref().map(|b| b.bot(i))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boss::tests::arena;

    fn fight(round: usize, who: &[usize]) -> World {
        let mut w = arena(Place::Garden, 0, who);
        w.games = true;
        let boss = w.level.floor_mut().boss.as_mut().unwrap();
        (boss.awake, boss.hp) = (true, boss.max * (1.0 - round as f32 / GAMES.len() as f32));
        w.step([Input::default(); 2]);
        assert_eq!(w.bout.as_ref().unwrap().round, round);
        w
    }

    /// 판마다 혼자서든 둘이서든 2분 안에 이기고, 사람은 늘 화면 안에 있으며, 동전을 얻는다.
    #[test]
    fn every_round_can_be_won_by_anyone() {
        for round in 0..GAMES.len() {
            for who in [&[0][..], &[1], &[0, 1]] {
                let mut w = fight(round, who);
                let (start, purse) = (w.tick, w.party.purse);
                while w.bout.as_ref().is_some_and(|b| b.round == round && b.won == 0) {
                    w.step([w.bot(0), w.bot(1)]);
                    assert!(w.tick - start < 60 * 120, "{round} {who:?} {:?}", w.bout.as_ref().map(|b| (b.done, b.need, b.bodies)));
                    for p in w.players.iter().flatten() {
                        let at = p.pos - w.bout_origin();
                        assert!(at.x.abs() < HALF.x + 1.0 && at.y.abs() < HALF.y + 1.0, "{round} {at}");
                    }
                    // 팔랑도 늘 보이고, 둘이면 한 화면을 함께 본다.
                    let boss = w.level.floor_mut().boss.as_ref().unwrap().pos - w.bout_origin();
                    assert!(boss.x.abs() < HALF.x && boss.y.abs() < HALF.y && w.one_screen == (who.len() == 2), "{round} {boss}");
                }
                println!("{:?} {who:?}: {}초, 동전 {}", GAMES[round], (w.tick - start) / 60, w.party.purse - purse);
                assert!(w.party.purse >= purse + PRIZE);
            }
        }
    }

    /// 손을 놓고 있어도 지지 않고, 이긴 다음에는 언덕에서 여느 보스처럼 끝난다.
    #[test]
    fn nobody_loses_and_the_hill_comes_back() {
        let mut w = fight(0, &[0, 1]);
        (0..WAIT + 60 * 20).for_each(|_| w.step([Input::default(); 2]));
        assert!(w.bout.as_ref().unwrap().live());
        assert!(w.bout.is_some() && w.faints == 0 && w.falls == 0 && w.heroes[0].hp == w.heroes[0].max_hp());
        let mut w = fight(4, &[0, 1]);
        while w.bout.is_some() {
            w.step([w.bot(0), w.bot(1)]);
        }
        assert!(w.party.cleared.contains(&Place::Garden) && w.level.floor.as_ref().unwrap().boss.as_ref().unwrap().hp <= 0.0);
        w.step([Input::default(); 2]);
        assert!(w.players.iter().flatten().all(|p| p.active() && p.pos.y < 2.0));
    }

    /// 둘 다 동작을 해 보아야 시작하고, 그동안에는 다치지도 나아가지도 않는다.
    #[test]
    fn practice_waits_for_both() {
        for round in [0, 1, 3, 4] {
            let mut w = fight(round, &[0, 1]);
            for _ in 0..READY + 300 {
                w.step([w.bot(0), Input::default()]);
                let b = w.bout.as_ref().unwrap();
                assert!(!b.live() && b.done == 0 && b.coins == 0 && b.bodies.iter().all(|b| b.down == 0), "{round}");
            }
            (0..60).for_each(|_| w.step([Input::default(), w.bot(1)]));
            assert!(w.bout.as_ref().unwrap().live(), "{round}");
        }
    }

    /// 한 사람이 나가거나 들어와도 이어진다.
    #[test]
    fn friends_come_and_go() {
        for round in 0..GAMES.len() {
            let mut w = fight(round, &[0, 1]);
            (0..READY + 60).for_each(|_| w.step([w.bot(0), w.bot(1)]));
            w.leave(0);
            (0..60).for_each(|_| w.step([w.bot(0), w.bot(1)]));
            w.join(0);
            while w.bout.as_ref().is_some_and(|b| b.round == round) {
                w.step([w.bot(0), w.bot(1)]);
                assert!(w.tick < 60 * 150, "{round}");
            }
        }
    }

    /// 혼자 두 몸을 함께 옮겨도 모든 미로가 풀린다.
    #[test]
    fn mirrored_mazes_have_a_way() {
        for n in 0..MAZES {
            assert!(mirrored([START; 2], &[0, 1].map(|side| carve(1 + n * 2 + side))).is_some(), "{n}");
        }
    }
}
