//! 방 1 "조각 맞추는 방"(h 15 → 떨어짐). 둥근 바닥은 물집의 덮개이고 사슬 넷에 매달렸다. 가운데 거울이 달빛을 도는 고리의 거울로 보내고, 그 거울이 시렁 뒤의 빛추를 켠다. 빛추 하나가 사슬 하나를 놓고, 넷째가 풀리면 둘이 함께 떨어진다.
//!
//! 고리와 두 거울의 규칙은 옛 `crystal::moon`의 것이다. 한 사람이 가운데에서 도는 거울을 쫓는 동안 한 사람은 고리를 타고 빛추를 겨눈다. 혼자면 놓은 거울이 저절로 고리를 쫓는다.

use std::f32::consts::PI;
use std::sync::LazyLock;

use glam::Vec3;

use super::{AXIS, PUZZLE, SPANS, flume, line, lock, polar, shell, spot, turn};
use crate::camera::{LENS, Pose, Shot, View, Way, smooth};
use crate::crystal::falls::swing;
use crate::crystal::light::{self, Lamp};
use crate::level::{Block, Level, Look};
use crate::rooms::Bot;
use crate::rpg::Event;
use crate::turn::Motion;
use crate::{DT, GRAVITY, Input, RADIUS, World};

/// 이 방의 장치가 기억하는 것.
#[derive(Clone, Default, Debug)]
pub struct Works {
    /// 덮개를 이루는 상자들. 시렁과 거울의 받침도 함께 떨어진다.
    pub lid: Vec<usize>,
    /// 고리의 벌과, 고리가 시작한 뒤로 돈 틱.
    pub ring: usize,
    turned: u32,
    /// 떨어질 때 여는 화면의 구역.
    view: usize,
    /// 함께 보는 화면(`whole`) 대신 비출 눈. 흔들림이 적은 설정에서는 없다.
    pub(crate) eye: Option<Pose>,
    /// 이 방에 든 첫 틱을 지났는지.
    begun: bool,
    /// 가운데 거울을 아무도 쥐지 않은 틱.
    wait: u32,
    /// 사슬마다 풀린 틱.
    pub chains: [Option<u32>; 4],
    /// 네 사슬이 다 풀린 틱.
    pub loosed: Option<u32>,
    /// 덮개가 갈라져 바닥이 없어진 뒤의 틱. 문을 지나는 어둠 속에서도 센다.
    pub fell: Option<u32>,
}

/// 가운데 거울이 이만큼 놓여 있으면 스스로 고리를 쫓는다.
const PATIENCE: u32 = 180;
/// 네 빛추가 함께 푸는 번호.
pub const KEY: usize = 30;
/// 바닥의 높이.
pub const FLOOR: f32 = 15.0;
/// 가운데 단, 고리의 안팎, 둘레의 안쪽, 한 단 높은 자리의 안쪽, 벽의 반지름. 둘레만 옛 `crystal::moon`보다 안으로 당겨, 고리와의 사이로 빠질 틈이 없다.
pub const DAIS: f32 = 4.4;
pub const RING: [f32; 2] = [4.7, 8.8];
pub const RIM: f32 = 9.2;
pub const TIER: f32 = 13.6;
pub const WALL: f32 = 17.2;
/// 한 단 높은 자리와 서쪽 문턱의 높이.
pub const STEP: f32 = 0.9;
pub const SILL: f32 = 1.4;
/// 빛추의 각과, 유리의 거리와 바닥에서 잰 높이. 한 단 높은 자리에 선다.
pub const EYES: [f32; 4] = [148.0, 52.0, -48.0, -132.0];
pub const EYE: [f32; 2] = [16.3, 2.62];
/// 빛추마다 놓는 사슬의 각. 벽의 까치발에서 덮개의 고리까지 비스듬히 팽팽하다.
pub const CHAINS: [f32; 4] = [157.0, 62.0, -57.0, -123.0];
/// 빛추 앞을 가린 큰 시렁의 거리와 반쪽 크기.
pub const SHELF: (f32, Vec3) = (11.3, Vec3::new(0.55, 1.9, 1.05));
/// 벽 밑의 살림: 거리, 각, 반쪽 크기. 작업상, 거의 다 맞춘 창, 물바퀴, 궤짝 둘이다. 덮개와 함께 떨어지고 물바퀴만 벽에 남는다.
pub const GOODS: [(f32, f32, Vec3); 5] = [
    (16.0, -4.0, Vec3::new(0.6, 0.5, 1.5)),
    (16.6, 125.0, Vec3::new(0.4, 1.2, 1.2)),
    (15.5, 24.0, Vec3::new(0.5, 0.45, 1.6)),
    (16.2, -21.0, Vec3::new(0.45, 0.4, 0.6)),
    (16.2, -31.0, Vec3::new(0.45, 0.4, 0.6)),
];
/// 고리의 거울과 가운데까지의 거리, 거울 받침의 높이.
const MOUNT: f32 = 6.7;
const LIFT: f32 = 0.7;
/// 고리가 한쪽 끝에서 다른 끝까지 도는 각과 틱. 끝에서 잠깐 쉬고 되돌아온다. 처음에 거울이 있는 각.
const SWING: f32 = 1.72 * PI;
const LAP: u32 = 1500;
const PAUSE: u32 = 40;
const START: f32 = 172.0;
/// 북동쪽 벽이 무너진 데로 달빛이 드는 쪽. `weather::MOON`의 달과 같다.
pub const MOON: Vec3 = Vec3::new(0.52, 0.56, -0.64);
/// 빛추가 켜진 뒤 추가 걸쇠를 당기기까지와, 놓인 사슬이 마루에 다 쏟아지기까지의 틱. 그림과 소리도 여기에 맞춘다.
pub const PULL: u32 = 20;
pub const SPILL: u32 = PULL + 37;
/// 넷째 빛추가 켜지고 덮개가 갈라지기까지. 사슬이 다 쏟아진 다음 덮개가 울고, 서로 쳐다볼 틈이 있다.
pub const HUSH: u32 = SPILL + 40;
/// 이보다 낮아지면 물집으로 넘어간다. 모두가 앞의 높이를 지나거나, 한 사람이라도 뒤의 높이에 닿았을 때다.
const UNDER: [f32; 2] = [7.0, 4.0];

/// 이 방의 알림(`Event::Cue`). 0에서 3까지는 풀린 사슬의 차례로 한 음씩 높아진다.
pub mod cue {
    pub const LOOSE: u8 = 16;
    /// 덮개가 네 사슬을 다 잃고 운다.
    pub const GROAN: u8 = 20;
    /// 덮개가 갈라진다.
    pub const FALL: u8 = 21;
}

/// `n`번째 빛추의 유리.
pub fn eye(n: usize) -> Vec3 {
    spot(PUZZLE, EYE[0], EYES[n], FLOOR + EYE[1])
}

/// `n`번째 빛추가 다시 꺼지지 않게 켜졌는지. 스친 빛에는 잠깐 켜졌다 꺼진다.
pub fn awake(w: &World, n: usize) -> bool {
    w.level.switches.iter().any(|s| s.on_until == u32::MAX && s.pos.distance(eye(n)) < 0.1)
}

/// 문에서 방을 통째로 보는 화면. 서쪽 벽 안의 높은 데서 동쪽을 내려다본다. 네 사슬이 모두 상태판 밑과 사이로 보이고, 앞이 곧 길의 앞이다.
pub(crate) fn whole() -> Pose {
    let middle = AXIS[PUZZLE] + Vec3::Y * FLOOR;
    Pose::new(middle + Vec3::new(-15.5, 40.5, 0.0), middle + Vec3::X * 0.4)
}

/// 지금 비출 눈. 두 사람과, 고리의 거울 곁에 사람이 있으면 다음에 켤 빛추까지 담을 만큼만 가까이 선다. 눈은 늘 둥근 벽 안에 있어 벽이 사람을 가리지 않는다.
fn eyes(w: &World) -> Pose {
    const CLOSE: Shot = Shot { back: 11.0, up: 10.5, ahead: 0.0, aim: 0.0, lens: LENS, solid: false };
    let middle = AXIS[PUZZLE] + Vec3::Y * FLOOR;
    let people: Vec<Vec3> = w.players.iter().flatten().map(|p| if p.active() { p.pos } else { p.safe }).collect();
    let mut spots = people.clone();
    if let [_, rider] = light::of(w, PUZZLE).1 && people.iter().any(|p| (*p - rider.foot).with_y(0.0).length() < 3.0) {
        spots.extend(next(w, rider.foot).map(|n| eye(n) - Vec3::X * 1.5));
    }
    // 멀리 떨어진 둘을 담을 때는 위의 상태판이 덮는 만큼 비워 둔다.
    if let [a, b] = people[..] {
        spots.extend([a, b].map(|p| p + Vec3::X * 0.35 * (a.distance(b) - 10.0).max(0.0)));
    }
    let (center, far) = View::Chase { way: Way::Line(Vec3::X), shot: CLOSE }.embrace(Vec3::X, &spots);
    // 벽 앞의 사람은 가운데에서 바라보고, 그만큼 더 물러선다. 위에는 상태판이 있어 사람을 조금 밑에 둔다.
    let off = (center - middle).with_y(0.0);
    let far = far + 1.5 * (off.length() - 11.0).max(0.0);
    let target = middle + off.clamp_length_max(11.0) + Vec3::new((0.09 * far).min(2.0), 1.0, 0.0);
    let mut eye = target - Vec3::X * far * CLOSE.back / CLOSE.back.hypot(CLOSE.up);
    eye.x = eye.x.max(AXIS[PUZZLE].x - (240.0 - (eye.z - AXIS[PUZZLE].z).powi(2)).max(0.0).sqrt());
    eye.y += (far * far - (eye.x - target.x).powi(2)).sqrt();
    // 문간에서는 방을 통째로 보이고, 고리로 다가가는 만큼 내려온다.
    Pose::new(eye, target).lerp(whole(), smooth(((-8.0 - off.x) / 5.0).clamp(0.0, 1.0)))
}

/// 고리의 거울에서 앞의 시렁에 가리지 않은, 아직 꺼진 빛추 가운데 가장 가까운 것.
fn next(w: &World, foot: Vec3) -> Option<usize> {
    (0..4).filter(|&n| !awake(w, n) && sees(foot, n)).min_by(|&a, &b| eye(a).distance(foot).total_cmp(&eye(b).distance(foot)))
}

/// 물집의 물 높이.
pub const WATER: f32 = 2.0;

/// 덮개가 갈라지고 가운데의 판이 물에 닿기까지의 초.
pub fn plunge() -> f32 {
    (2.0 * (FLOOR - WATER) / GRAVITY).sqrt()
}

/// 덮개가 갈라진 뒤 `t`초에 가운데의 판이 떨어진 깊이. 나무라서 물을 치면 물낯에 걸려 찰랑이다 천천히 가라앉는다.
pub fn sunk(t: f32) -> f32 {
    let wet = t - plunge();
    if wet < 0.0 { GRAVITY * t * t / 2.0 } else { FLOOR - WATER + 0.5 * wet }
}

pub static LINES: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| vec![line(vec![spot(PUZZLE, 15.4, 180.0, FLOOR + SILL), spot(PUZZLE, 13.3, 180.0, FLOOR + SILL), spot(PUZZLE, 10.6, 180.0, FLOOR), spot(PUZZLE, 1.2, 180.0, FLOOR)])]);
pub static ROAD: LazyLock<&'static [Vec3]> = LazyLock::new(|| &LINES[0][0]);

pub(super) fn enter() -> (Vec3, Vec3) {
    (spot(PUZZLE, 16.4, 180.0, FLOOR + SILL), Vec3::X)
}

/// 덮개의 구멍. 걸어서 지나는 문이 아니라 `step`이 넘긴다.
pub(super) fn out() -> (Vec3, Vec3) {
    (AXIS[PUZZLE] + Vec3::Y * UNDER[0], Vec3::X)
}

pub(crate) fn camps() -> Vec<Vec3> {
    vec![spot(PUZZLE, 14.8, 180.0, FLOOR + SILL)]
}

pub(crate) fn lanterns() -> Vec<Vec3> {
    vec![spot(PUZZLE, 15.6, 173.5, FLOOR + SILL)]
}

pub(crate) fn lamps() -> Vec<Vec3> {
    // 빛추의 곁이고, 넷 다 벽에 붙어 덮개가 꺼져도 남는다.
    [140.0, 43.0, -40.0, -140.0].map(|a| spot(PUZZLE, 16.4, a, FLOOR + STEP)).into()
}

pub(crate) fn level(l: &mut Level) {
    let middle = AXIS[PUZZLE] + Vec3::Y * FLOOR;
    shell(l, PUZZLE, [WALL, WALL + 1.0], [2.0, 32.0], &[]);
    let mut lid = l.disc(middle, DAIS, 0.0, 0.5);
    let ring = l.disc(middle, RING[1], RING[0], 0.5);
    lid.extend(&ring);
    lid.extend(l.disc(middle, TIER + 0.3, RIM, 0.5));
    lid.extend(l.disc(middle + Vec3::Y * STEP, WALL + 0.4, TIER, 1.4));
    // 서쪽 문턱과 안으로 내려가는 네 단.
    for n in 0..4 {
        let (low, k) = (n as f32 * 0.35, n as f32 * 0.7);
        let edge = [spot(PUZZLE, if n == 0 { WALL } else { 13.9 - k }, 180.0, 0.0), spot(PUZZLE, 13.2 - k, 180.0, 0.0)];
        lid.push(l.wall(edge[0].with_y(FLOOR - 0.4) - Vec3::Z * 2.0, edge[1].with_y(FLOOR + SILL - low) + Vec3::Z * 2.0, Look::Stage));
    }
    for (n, a) in EYES.into_iter().enumerate() {
        lid.push(l.blocks.len());
        l.blocks.push(Block { center: spot(PUZZLE, SHELF.0, a, FLOOR + SHELF.1.y), half: SHELF.1, rot: turn(a), look: Look::Stage });
        lock(l, KEY, eye(n));
    }
    for (r, a, half) in GOODS {
        lid.push(l.blocks.len());
        l.blocks.push(Block { center: spot(PUZZLE, r, a, FLOOR + STEP + half.y), half, rot: turn(a), look: Look::Stage });
    }
    // 가운데 거울의 받침만 몸을 막는다.
    lid.push(l.wall(middle - Vec3::new(0.4, 0.0, 0.4), middle + Vec3::new(0.4, 1.9, 0.4), Look::Stage));
    let set = l.turning(&ring, Motion::Turn { at: middle, axis: Vec3::Y, angle: SWING }, spot(PUZZLE, 12.0, 200.0, FLOOR));
    mirrors(l, &ring);
    // 덮개가 갈라지는 것은 이 방의 화면이 그대로 보고 있다.
    l.beat(KEY, 0, View::fixed(middle, middle + Vec3::X));
    let works = &mut l.floor_mut().glass.puzzle;
    (works.lid, works.ring) = (lid, set);
    let [west, east] = SPANS[PUZZLE];
    let v = Vec3::new;
    let (low, high) = (v(west - 6.0, -20.0, -30.0), v(east + 6.0, 60.0, 30.0));
    // 떨어지는 사람을 따라 눈도 우물 속으로 내려간다. `step`이 둘에게 한꺼번에 열어, 하나만 먼저 떨어져도 화면이 갈리지 않는다.
    l.floor_mut().glass.puzzle.view = l.floor_mut().zones.len();
    l.both(low, high.with_y(low.y), View::fixed(middle + v(-8.0, 15.0, 0.0), middle + v(0.8, -11.0, 0.0)));
    // 둘이 한 화면을 본다. 가까이 다가가는 눈은 `eyes`가 정한다. 들어설 때 눈이 문 앞에서 천장까지 오르며 네 사슬을 보인다.
    let above = whole();
    l.both(low, high, View::Fixed(above));
    l.floor_mut().reveals.push((PUZZLE, View::glide([middle + v(-13.0, 6.5, 1.5), above.eye], [middle + v(2.0, 1.5, -0.5), above.target])));
}

/// 가운데의 거울과, 고리의 가장 가까운 조각에 실려 가는 거울.
fn mirrors(l: &mut Level, ring: &[usize]) {
    let base = l.floor_mut().crystal.lamps.len();
    let hub_foot = AXIS[PUZZLE] + Vec3::Y * (FLOOR + LIFT);
    let mut hub = Lamp::new(hub_foot + MOON.normalize() * 60.0, hub_foot, [-180.0, 180.0], 60.0);
    hub.road = false;
    let foot = spot(PUZZLE, MOUNT, START, FLOOR + LIFT);
    hub.rests = vec![foot + Vec3::Y * light::SKIM];
    let eyes: Vec<_> = (0..4).map(|n| (KEY, eye(n))).collect();
    let mut rider = Lamp::relay(foot, [-180.0, 180.0], 20.0, base, &eyes);
    let far = |n: &usize| l.blocks[*n].center.distance(foot);
    let seat = ring.iter().copied().min_by(|a, b| far(a).total_cmp(&far(b))).expect("고리의 조각이다");
    let b = &l.blocks[seat];
    rider.keeps = light::DWELL;
    rider.ride = Some((seat, b.rot.inverse() * (foot - b.center)));
    l.floor_mut().crystal.lamps.extend([hub, rider]);
}

/// 덮개가 갈라져 모두 떨어지는 중인지. 그동안에는 등의 줄이 받지 않는다.
pub(crate) fn open(w: &World) -> bool {
    w.room() == Some(PUZZLE) && w.level.floor.as_ref().is_some_and(|f| f.glass.puzzle.fell.is_some())
}

/// 고리를 돌리고, 켜진 빛추마다 사슬을 놓고, 넷이 다 풀리면 덮개를 치운다.
pub(crate) fn step(w: &mut World) {
    let tick = w.tick;
    let mut works = std::mem::take(&mut w.level.floor_mut().glass.puzzle);
    if !std::mem::replace(&mut works.begun, true) {
        // 켜 둔 채 저장한 빛추의 사슬은 이미 누워 있다.
        for n in (0..4).filter(|&n| awake(w, n)) {
            works.chains[n] = Some(tick.wrapping_sub(600));
        }
    }
    for n in 0..4 {
        if works.chains[n].is_none() && awake(w, n) {
            let count = works.chains.iter().flatten().count() as u8;
            works.chains[n] = Some(tick);
            w.notify(Event::Cue(cue::LOOSE + count), eye(n));
        }
    }
    let count = works.chains.iter().flatten().count();
    if count == 4 && works.loosed.is_none() {
        works.loosed = Some(tick);
    }
    if works.loosed.is_some_and(|t| tick == t + SPILL) {
        w.notify(Event::Cue(cue::GROAN), AXIS[PUZZLE] + Vec3::Y * FLOOR);
    }
    if works.loosed.is_none() {
        let t = works.turned % (2 * (LAP + PAUSE));
        let part = |t: u32| t.min(LAP) as f32 / LAP as f32;
        // 누가 끼면 그 자리에서 기다린다. 덮개가 둘째로 내려앉으면 톱니가 덜 물려 고리가 빨라진다.
        if w.turn(works.ring, if t < LAP + PAUSE { part(t) } else { 1.0 - part(t - LAP - PAUSE) }) {
            works.turned += 1 + u32::from(count >= 2);
        }
    }
    if works.fell.is_none() && works.loosed.is_some_and(|t| tick >= t + HUSH) {
        works.fell = Some(0);
        works.lid.iter().for_each(|&n| w.level.blocks[n].remove());
        w.notify(Event::Cue(cue::FALL), AXIS[PUZZLE] + Vec3::Y * FLOOR);
        // 돌아올 바닥이 없으므로 아래의 첫 이정표를 자리로 삼는다.
        for (p, side) in w.players.iter_mut().zip([-0.8, 0.8]) {
            let Some(p) = p else { continue };
            p.safe = flume::camps()[0] + Vec3::new(side, RADIUS, 0.0);
        }
    }
    // 짝이 오래 거들지 않으면 가운데 거울이 혼자일 때처럼 고리를 쫓는다. 남은 사람이 고리에서 끝낼 수 있다.
    let first = light::of(w, PUZZLE).0;
    if let Some(hub) = w.level.floor_mut().crystal.lamps.get_mut(first) {
        works.wait = if hub.grips.contains(&true) { 0 } else { works.wait + 1 };
        if works.wait > PATIENCE && let Some(&rider) = hub.rests.first() {
            hub.angle += hub.off(rider).clamp(-0.03, 0.03);
        }
    }
    let to = eyes(w);
    works.eye = (!w.calm).then(|| works.eye.map_or(to, |now| now.lerp(to, 0.07)));
    let open = works.fell.is_some();
    w.level.floor_mut().glass.puzzle = works;
    if !open {
        return;
    }
    sink(w);
    let mut feet = w.players.iter().flatten().filter(|p| p.active()).map(|p| p.pos.y).collect::<Vec<_>>();
    feet.sort_by(f32::total_cmp);
    if feet.first().is_some_and(|y| *y < FLOOR - 0.6) {
        let floor = w.level.floor_mut();
        floor.zones[floor.glass.puzzle.view].high.y = 60.0;
    }
    // 물이 솟는 것까지 보고 어두워진다.
    let wet = w.level.floor_mut().glass.puzzle.fell.is_some_and(|t| t as f32 * DT > plunge() + 0.2);
    if !wet {
        return;
    }
    if feet.last().is_some_and(|y| *y < UNDER[0]) || feet.first().is_some_and(|y| *y < UNDER[1]) {
        w.go(crate::shop::Way::Passage(PUZZLE, 1), Vec3::INFINITY, Vec3::X);
    }
}

/// 두 거울은 판에 선 채 함께 지고, 사람도 판과 함께 물에 걸린다.
fn sink(w: &mut World) {
    let floor = w.level.floor_mut();
    let fell = floor.glass.puzzle.fell.map_or(0, |t| t + 1);
    floor.glass.puzzle.fell = Some(fell);
    let [west, east] = SPANS[PUZZLE];
    for lamp in floor.crystal.lamps.iter_mut().filter(|l| (west..east).contains(&l.foot.x)) {
        lamp.ride = None;
        lamp.foot.y = FLOOR + LIFT - sunk(fell as f32 * DT);
    }
    let deck = FLOOR - sunk(fell as f32 * DT) + RADIUS;
    for p in w.players.iter_mut().flatten().filter(|p| fell as f32 * DT > plunge() && p.pos.y < deck) {
        (p.pos.y, p.vel.y) = (deck, 0.0);
    }
}

/// 물집으로 넘어가는 화면이 어두워지는 동안에도 두 사람과 판은 마저 떨어진다. 놀이는 멎어 있다.
pub(crate) fn coast(w: &mut World) {
    if !open(w) {
        return;
    }
    sink(w);
    for p in w.players.iter_mut().flatten() {
        p.prev_pos = p.pos;
        p.vel.y -= GRAVITY * DT;
        p.pos.y += p.vel.y * DT;
    }
    w.step_cameras();
}

/// 한 사람은 가운데의 거울로 고리를 쫓고, 한 사람은 고리를 타고 아직 꺼진 빛추를 비춘다.
pub(crate) fn bot(w: &World, i: usize) -> Option<Input> {
    let p = w.players[i].as_ref()?;
    if w.level.floor.as_ref()?.glass.puzzle.loosed.is_some() {
        return Some(Input::default());
    }
    let b = Bot::new(w, i, p);
    let go = |b: &Bot, to: Vec3| b.go(to.x, to.y, to.z);
    let [hub, rider] = light::of(w, PUZZLE).1 else { return None };
    let [far, a] = polar(PUZZLE, p.pos);
    // 바깥에서는 시렁에 걸리지 않는 각으로 들어온다.
    if far > SHELF.0 - 1.2 && EYES.iter().any(|e| ((e - a + 180.0).rem_euclid(360.0) - 180.0).abs() < 9.0) {
        return Some(go(&b, spot(PUZZLE, far, a + 14.0, FLOOR)));
    }
    let first = w.solo() && !hub.faces(rider.glass()) || !w.solo() && i == 0;
    if first {
        return Some(if far > 1.9 { go(&b, AXIS[PUZZLE] + Vec3::Y * FLOOR) } else { swing(&b, hub, rider.glass()) });
    }
    if (p.pos - rider.foot).with_y(0.0).length() > 2.2 {
        return Some(if (RING[0]..RING[1]).contains(&far) && p.ground.is_some() { b.walk(rider.foot) } else { go(&b, rider.foot.with_y(FLOOR)) });
    }
    Some(next(w, rider.foot).map_or(Input::default(), |n| swing(&b, rider, eye(n))))
}

/// 고리의 거울에서 `n`번째 빛추까지 시렁에 막히지 않는지.
fn sees(foot: Vec3, n: usize) -> bool {
    EYES.into_iter().all(|a| {
        let (from, to, by) = (foot.with_y(0.0), eye(n).with_y(0.0), spot(PUZZLE, SHELF.0, a, 0.0));
        let part = ((by - from).dot(to - from) / (to - from).length_squared()).clamp(0.0, 1.0);
        (from + (to - from) * part).distance(by) > SHELF.1.z + 0.55
    })
}

/// 앞만 누르는 사람이 여기서 장치를 기다리는지. 고리에 닿거나 가운데를 지나면 장치 앞이다.
#[cfg(test)]
pub(crate) fn waits(w: &World, i: usize) -> bool {
    w.players[i].as_ref().is_some_and(|p| polar(PUZZLE, p.pos)[0] < RIM + 1.0 || p.pos.x > AXIS[PUZZLE].x)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::glass::tests::{ALL, wake};

    /// 혼자여도(누구로든) 둘이어도 네 빛추를 켜고 떨어진다. 혼자서 5초 넘게 서서 기다리지 않는다.
    #[test]
    fn the_four_locks_open_alone_and_together() {
        for who in ALL {
            let mut w = wake(who, 2, 0.0);
            let (mut still, mut most) = ([0; 2], 0);
            while w.room() == Some(PUZZLE) {
                w.step([w.bot(0), w.bot(1)]);
                assert!(w.time() < 60 * 100, "{who:?} {:?}", w.players.iter().flatten().map(|p| p.pos - AXIS[PUZZLE]).collect::<Vec<_>>());
                for &i in who {
                    let p = w.players[i].as_ref().unwrap();
                    still[i] = if p.held.special || p.pos.distance(p.prev_pos) > 0.03 { 0 } else { still[i] + 1 };
                    most = still[i].max(most);
                }
            }
            println!("조각 방 {who:?} {:.1}초, 가장 길게 선 틱 {most}", w.time() as f32 / 60.0);
            assert!(most < 300 && w.falls == 0, "{who:?} {most} {}", w.falls);
        }
    }

    /// 짝이 문간에 서서 아무것도 안 해도 고리의 사람이 네 빛추를 켠다.
    #[test]
    fn an_idle_partner_holds_nobody() {
        let mut w = wake(&[0, 1], 2, 0.0);
        while w.level.floor.as_ref().unwrap().glass.puzzle.loosed.is_none() {
            w.step([Input::default(), w.bot(1)]);
            assert!(w.time() < 60 * 60);
        }
    }

    /// 언제 나가고 들어와도 남은 사람이 끝낸다.
    #[test]
    fn leaving_midway_never_stops_the_ring() {
        for (gone, cut) in (0..2).flat_map(|g| (1..9).map(move |c| (g, c * 170))) {
            let mut w = wake(&[0, 1], 2, 0.0);
            for t in 0.. {
                if t == cut { w.leave(gone) }
                if t == cut + 500 { w.join(gone) }
                w.step([w.bot(0), w.bot(1)]);
                if w.room() != Some(PUZZLE) { break }
                assert!(t < 60 * 120, "{gone} {cut}");
            }
        }
    }

    /// 가운데 거울을 한 바퀴 다 돌려도, 고리의 거울을 거치지 않은 빛은 빛추에 닿지 않는다. 시렁이 앞을 가린다.
    #[test]
    fn the_middle_mirror_alone_reaches_no_lock() {
        let mut w = wake(&[0], 2, 0.0);
        let first = light::of(&w, PUZZLE).0;
        for a in 0..360 {
            let hub = &mut w.level.floor_mut().crystal.lamps[first];
            hub.rests.clear();
            hub.angle = (a as f32).to_radians();
            // 실려 가지 않게 떼어 두면 가운데 거울이 고리를 쫓지 않는다.
            w.level.floor_mut().crystal.lamps[first + 1].ride = None;
            w.step([Input::IDLE; 2]);
            let end = w.level.floor_mut().crystal.lamps[first].end;
            for (n, e) in EYES.into_iter().enumerate() {
                assert!(end.distance(eye(n)) > 1.5, "{a} {n} {end}");
                let shelf = spot(PUZZLE, SHELF.0, e, end.y);
                let toward = (eye(n) - AXIS[PUZZLE]).with_y(0.0).normalize().dot(light::way((a as f32).to_radians()));
                assert!(toward < 0.9995 || end.distance(shelf) < 1.5, "{a} {n} 시렁에 멎지 않는다 {end}");
            }
        }
    }

    /// 화면에서 1280x720으로 친 자리.
    fn on_screen(Pose { eye, target, lens, .. }: Pose, at: Vec3) -> [f32; 2] {
        let ahead = (target - eye).normalize();
        let right = ahead.cross(Vec3::Y).normalize();
        let part = 360.0 / ((at - eye).dot(ahead) * (lens / 2.0).to_radians().tan());
        [640.0 + (at - eye).dot(right) * part, 360.0 - (at - eye).dot(right.cross(ahead)) * part]
    }

    /// 두 상태판과 가운데의 지도에 가리지 않는 자리.
    fn clear([x, y]: [f32; 2]) -> bool {
        (8.0..1272.0).contains(&x) && y < 712.0 && y > if (440.0..840.0).contains(&x) { 148.0 } else if (384.0..896.0).contains(&x) { 8.0 } else { 127.0 }
    }

    /// 문에서 보는 화면에는 네 사슬이 까치발부터 고리까지, 네 빛추와 함께 상태판에 가리지 않고 담긴다. 처음부터 봐도, 여는 화면을 건너뛰어도 같다.
    #[test]
    fn four_chains_are_seen_from_the_door() {
        for who in ALL {
            let mut w = wake(who, 2, 0.0);
            w.reveal = None;
            w.cut_cameras();
            w.reveal = None;
            (0..30).for_each(|_| w.step([Input::IDLE; 2]));
            for n in 0..4 {
                for at in [eye(n), spot(PUZZLE, 12.6, CHAINS[n], FLOOR + 0.3), spot(PUZZLE, 16.5, CHAINS[n], FLOOR + 6.3)] {
                    let seen = on_screen(w.cameras[who[0]].pose(), at);
                    assert!(clear(seen), "{who:?} {n} {seen:?}");
                }
            }
        }
    }

    /// 판과 단과 문턱의 어디에 누가 서 있어도 온몸이 화면에 담기고, 눈은 둥근 벽을 벗어나지 않는다. 흔들림이 적은 설정에서도 같다.
    #[test]
    fn everyone_is_on_screen_wherever_they_stand() {
        let mut spots = vec![AXIS[PUZZLE] + Vec3::Y * FLOOR];
        for r in [3.0, 6.7, 9.0, 12.4, 14.4, 16.6] {
            spots.extend((0..18).map(|k| { let a = 20.0 * k as f32; spot(PUZZLE, r, a, FLOOR + if a == 180.0 && r > 13.0 { SILL } else if r > TIER { STEP } else { 0.0 }) }));
        }
        for calm in [false, true] {
            let mut w = wake(&[0, 1], 2, 0.0);
            (w.calm, w.reveal) = (calm, None);
            for (n, a) in spots.iter().enumerate() {
                for b in spots.iter().skip(n % 5).step_by(5) {
                    for (p, at) in w.players.iter_mut().flatten().zip([a, b]) {
                        p.pos = *at + Vec3::Y * RADIUS;
                    }
                    w.level.floor_mut().glass.puzzle.eye = (!calm).then(|| eyes(&w));
                    w.cut_cameras();
                    let pose = w.cameras[0].pose();
                    assert!((pose.eye - AXIS[PUZZLE]).with_y(0.0).length() < WALL - 1.0, "{pose:?}");
                    for body in [a, b] {
                        for tall in [0.0, 1.7] {
                            let seen = on_screen(pose, *body + Vec3::Y * tall);
                            assert!((8.0..1272.0).contains(&seen[0]) && (118.0..712.0).contains(&seen[1]), "{calm} {:?} {:?} {seen:?}", polar(PUZZLE, *a), polar(PUZZLE, *b));
                        }
                    }
                }
            }
        }
    }

    /// 봇이 방을 푸는 동안 사람은 늘 화면 안에 있고, 거울을 잡았을 때는 겨눌 빛추도 보인다. 가운데와 고리에서는 사람이 전체를 보는 화면보다 두 배쯤 크다.
    #[test]
    fn the_eye_keeps_up_with_the_work() {
        for who in ALL {
            let mut w = wake(who, 2, 0.0);
            w.reveal = None;
            let (mut tall, mut held, mut missed) = (vec![], 0, 0);
            while w.level.floor_mut().glass.puzzle.fell.is_none() {
                w.step([w.bot(0), w.bot(1)]);
                let pose = w.cameras[who[0]].pose();
                for &i in who {
                    let p = w.players[i].as_ref().unwrap().pos;
                    let [feet, head] = [-0.5, 1.2].map(|y| on_screen(pose, p + Vec3::Y * y));
                    assert!((8.0..1272.0).contains(&feet[0]) && head[1] > 60.0 && feet[1] < 716.0, "{who:?} {} {feet:?} {head:?}", w.tick);
                    tall.push(feet[1] - head[1]);
                }
                let [_, rider] = light::of(&w, PUZZLE).1 else { panic!() };
                if rider.grips.contains(&true) && let Some(n) = next(&w, rider.foot) {
                    held += 1;
                    missed += u32::from(!clear(on_screen(pose, eye(n))));
                }
            }
            tall.sort_by(f32::total_cmp);
            println!("{who:?} 키 {:.0} {:.0} {:.0}, 겨눈 틱 {held} 안 보인 틱 {missed}", tall[tall.len() / 10], tall[tall.len() / 2], tall[tall.len() * 9 / 10]);
            assert!(tall[tall.len() / 2] > 32.0 && missed * 6 < held, "{who:?}");
        }
    }

    /// 빛추를 켜 둔 채 이어 하면 그 사슬은 처음부터 누워 있고 다시 소리 내지 않는다.
    #[test]
    fn chains_loosed_before_a_save_lie_still() {
        let mut w = wake(&[0], 2, 0.0);
        let works = &mut w.level.floor_mut().glass.puzzle;
        works.begun = false;
        w.level.switches.iter_mut().filter(|s| s.pos.distance(eye(1)) < 0.1).for_each(|s| s.on_until = u32::MAX);
        w.step([Input::IDLE; 2]);
        let tick = w.tick;
        assert!(!w.notices.iter().any(|e| matches!(e.event, Event::Cue(cue::LOOSE..=cue::FALL))));
        assert!(tick.wrapping_sub(w.level.floor_mut().glass.puzzle.chains[1].unwrap()) > SPILL);
    }

    /// 어떤 차례로 켜도 하나에 사슬 하나가 풀리고, 넷째 뒤에만 덮개가 갈라진다. 스친 빛에는 풀리지 않는다.
    #[test]
    fn four_locks_in_any_order() {
        for first in 0..24usize {
            let mut left = vec![0, 1, 2, 3];
            let order = [first / 6, first / 2 % 3, first % 2, 0].map(|k| left.remove(k));
            let mut w = wake(&[0, 1], 2, 0.0);
            let light = |w: &mut World, n: usize, until: u32| w.level.switches.iter_mut().filter(|s| s.pos.distance(eye(n)) < 0.1).for_each(|s| s.on_until = until);
            for (k, n) in order.into_iter().enumerate() {
                let tick = w.tick;
                light(&mut w, n, tick + 20);
                (0..30).for_each(|_| w.step([Input::IDLE; 2]));
                assert_eq!(w.level.floor_mut().glass.puzzle.chains.iter().flatten().count(), k, "{order:?}");
                light(&mut w, n, u32::MAX);
                (0..30).for_each(|_| w.step([Input::IDLE; 2]));
                let works = &w.level.floor_mut().glass.puzzle;
                assert!(works.chains[n].is_some() && works.chains.iter().flatten().count() == k + 1 && works.fell.is_none(), "{order:?}");
            }
            (0..HUSH).for_each(|_| w.step([Input::IDLE; 2]));
            assert!(w.level.floor_mut().glass.puzzle.fell.is_some(), "{order:?}");
        }
    }

    /// 바닥이 꺼지는 순간 어디에 있었든(가운데, 둘레, 벽 끝, 문턱, 허공) 열 셈 안에 모두 물집에 선다. 떨어진 것으로 세지 않는다.
    #[test]
    fn everyone_falls_together() {
        let spots = [spot(PUZZLE, 1.0, 0.0, FLOOR), spot(PUZZLE, 12.0, 90.0, FLOOR), spot(PUZZLE, 16.4, 45.0, FLOOR + STEP), spot(PUZZLE, 16.0, 180.0, FLOOR + SILL), spot(PUZZLE, 9.0, 270.0, FLOOR + 3.0), spot(PUZZLE, SHELF.0, EYES[1], FLOOR + 3.8), spot(PUZZLE, 6.7, 30.0, FLOOR)];
        for who in ALL {
            for (n, from) in spots.into_iter().enumerate() {
                for hold in [Input::IDLE, Input { jump: true, special: true, ..Input::IDLE }] {
                    let mut w = wake(who, 2, 0.0);
                    w.level.switches.iter_mut().filter(|s| s.group == KEY).for_each(|s| s.on_until = u32::MAX);
                    (0..HUSH).for_each(|_| w.step([Input::IDLE; 2]));
                    for (k, &i) in who.iter().enumerate() {
                        let at = if k == 0 { from } else { spots[(n + 2) % spots.len()] };
                        w.players[i].as_mut().unwrap().seat(at + Vec3::Y * RADIUS, Vec3::X);
                    }
                    let mut ticks = 0;
                    while w.room() != Some(flume::ROOM) || w.fade.is_some() {
                        w.step([0, 1].map(|i| if who.contains(&i) { hold } else { Input::IDLE }));
                        ticks += 1;
                        assert!(ticks < 600, "{who:?} {n} {:?}", w.players.iter().flatten().map(|p| p.pos).collect::<Vec<_>>());
                        assert!(w.players.iter().flatten().all(|p| p.active()), "{who:?} {n} 등의 줄이 받았다 {ticks} {:?}", w.players.iter().flatten().map(|p| p.pos).collect::<Vec<_>>());
                    }
                    (0..90).for_each(|_| w.step([Input::IDLE; 2]));
                    for &i in who {
                        let p = w.players[i].as_ref().unwrap();
                        assert!(p.active() && p.ground.is_some() && p.pos.distance(AXIS[flume::ROOM] + Vec3::Y * flume::POOL) < 5.0, "{who:?} {n} {}", p.pos);
                    }
                    assert_eq!((w.falls, w.faints), (0, 0));
                }
            }
        }
    }

    /// 꺼진 바닥 위로 되돌아오는 사람이 없다. 방울에 싸여 있던 사람도 물집의 이정표에서 깬다.
    #[test]
    fn nobody_is_put_back_on_the_missing_floor() {
        let mut w = wake(&[0, 1], 2, 0.0);
        w.level.switches.iter_mut().filter(|s| s.group == KEY).for_each(|s| s.on_until = u32::MAX);
        (0..HUSH - 5).for_each(|_| w.step([Input::IDLE; 2]));
        w.players[1].as_mut().unwrap().catch(false);
        (0..300).for_each(|_| w.step([Input::IDLE; 2]));
        assert!(w.players.iter().flatten().all(|p| p.active() && p.ground.is_some() && p.pos.x > SPANS[flume::ROOM][0]), "{:?}", w.players.iter().flatten().map(|p| p.pos).collect::<Vec<_>>());
    }
}
