//! 방2 "쇳물 저울 우물"(구역 1, y 7 → 14). 긴 반 바퀴를 따로 돌아, 목표 문의 양옆에 나란히 걸린 접시로 오른다.
//!
//! 내 태엽은 짝의 접시만 올린다. 두 사슬이 문 위에서 엇갈려 맞은편 접시로 간다. 멈춤쇠 때문에 짝보다 `LEAD`만큼만 앞설 수 있다. 둘 다 접시에 올라야 돈다.
//! 둘이 한 접시에 타도 태엽은 그대로 하나씩이라, 빈 접시를 번갈아 끌어 올려야 오른다. 회랑의 끝에서 누가 기다리면 떠 있던 접시가 내려와 태운다.
//! 오르는 길에는 쇳물 바가지가 접시로 들어와 붓는다. 바가지는 접시의 바닥과 덮개 사이로만 드나들므로, 올리는 사람은 때를 맞추고 탄 사람은 빈 쪽으로 비킨다.
//! 맞으면 다치고 접시가 `SINK`만큼 내려앉을 뿐 떨어지지는 않는다. 혼자면 제 태엽이 딛고 선 접시를 올리고 빈 접시가 따라 온다.

use std::f32::consts::PI;
use std::sync::LazyLock;

use glam::{Vec2, Vec3};

use super::{AXIS, HALF, IN, LANE, SCALE, SHAFT, STOREY, WALL, arc, bridge, cross, deck, lanes, line, polar, shell, spot, stairs, turn};
use crate::camera::{Pose, View};
use crate::clock::arbor::{self, Arbor, Lone, Turn};
use crate::level::{Block, Level, Look};
use crate::rooms::Bot;
use crate::roof::THICK;
use crate::rpg::Event;
use crate::turn::Motion;
use crate::{Input, RADIUS, World};

/// 회랑(각, 각, 높이). 70도에서 한 조각이 내려앉았다. 오른쪽 나선의 것이다.
pub const LANES: [[f32; 3]; 3] = [[4.2, 64.2, STOREY], [76.3, 136.3, STOREY], [155.7, 170.7, TOP]];

/// 접시가 걸린 각. 0번이 1P의 것이다. 문을 보고 선 화면에서 왼쪽에 와서, 상태 판과 버튼이 제 사람과 같은 쪽에 뜬다.
pub const PANS: [f32; 2] = [-146.0, 146.0];
/// 접시의 절반: 바깥쪽, 두께, 오르는 쪽.
pub const PAN: Vec3 = Vec3::new(2.2, 0.15, 2.0);
/// 접시 윗면의 가장 낮은 높이와 높은 높이.
pub const LOW: f32 = STOREY;
pub const TOP: f32 = STOREY * 2.0;
/// 접시에서 덮개의 밑과 마루까지. 가파르고 높아서, 회랑에서 뛰어 덮개를 딛고 위 회랑으로 가지 못한다.
pub const HOOD: f32 = 2.8;
pub const RIDGE: f32 = 6.2;
/// 기둥을 물고 오르는 등판의 높이. 덮개까지 매단다.
pub const BACK: f32 = 6.3;
/// 접시마다 태엽 손잡이가 선 자리. 가운데에서 바깥으로 잰다.
pub const KEY: f32 = 1.65;
/// 짝의 접시보다 이만큼 높이 오르면 멈춤쇠에 걸린다.
pub const LEAD: f32 = 2.4;
/// 1P의 태엽이 한 접시를 끝까지 올리는 틱. 2P의 것은 그 절반이다.
const HOIST: u32 = 300;
/// 빈 접시가 탈 사람에게 돌아오기 전에 기다리는 틱.
const IDLE: u32 = 60;
/// 쇳물을 맞은 접시가 내려앉는 길이.
const SINK: f32 = 1.0;

/// 바가지가 드나드는 높이. 접시마다 둘이다.
pub const LADLES: [f32; 2] = [9.8, 12.2];
/// 바가지가 매달린 팔은 바가지보다 이만큼 높고, 바닥은 이만큼 낮다.
pub const ARM: f32 = 0.8;
pub const DEEP: f32 = 0.5;
/// 팔이 도는 기둥과, 붓는 자리. 접시의 가운데에서 바깥과 오르는 쪽으로 잰다. 아래 바가지는 회랑 쪽에, 위 바가지는 문 쪽에 붓는다.
pub const HINGE: Vec2 = Vec2::new(-2.4, 2.45);
pub const POURS: [Vec2; 2] = [Vec2::new(-0.2, -0.9), Vec2::new(-0.2, 0.9)];
/// 쇳물을 받고, 들어오고, 붓고, 돌아가는 틱.
pub const FILL: u32 = 55;
pub const SWING: u32 = 45;
pub const POUR: u32 = 30;
pub const TURN: u32 = FILL + SWING * 2 + POUR;
/// 바가지에 덴 거리와, 쏟아진 쇳물에 덴 거리.
const SCORCH: f32 = 0.95;
const SPLASH: f32 = 1.35;

/// 알림. 0 톱니가 걸리는 소리, 1 멈춤쇠에 걸림, 2 바가지가 들어옴, 3 쏟음, 4 접시가 내려앉음, 5 끝까지 오름, 6 헛도는 태엽.
const CLICK: u8 = 8;

/// 쇳물 바가지 하나.
#[derive(Clone, Copy, Default, Debug)]
pub struct Ladle {
    /// 이번 바퀴에서 지난 틱.
    pub phase: u32,
    /// 이번 바퀴에 접시로 들어왔는지. 접시나 덮개가 막고 있으면 밖에서 한 바퀴를 쉰다.
    pub out: bool,
}

impl Ladle {
    /// `t`틱을 더 지났을 때 들어온 만큼(0..1).
    pub fn part(&self, t: f32) -> f32 {
        let past = self.phase as f32 + t - FILL as f32;
        let part = if self.out { (past / SWING as f32).min((TURN as f32 - FILL as f32 - past) / SWING as f32).clamp(0.0, 1.0) } else { 0.0 };
        part * part * (3.0 - 2.0 * part)
    }

    /// 쏟고 있는지.
    pub fn pours(&self) -> bool {
        self.out && (FILL + SWING..FILL + SWING + POUR).contains(&self.phase)
    }
}

/// 이 방의 장치가 기억하는 것. 접시의 자리는 `Floor::sets`에 있다.
#[derive(Clone, Default, Debug)]
pub struct Works {
    pub arbor: Arbor,
    /// 두 접시의 벌.
    pub pans: [usize; 2],
    /// 접시마다 아래 바가지와 위 바가지.
    pub ladles: [[Ladle; 2]; 2],
    /// 태엽이 지금 끌어 올리고 있는 접시.
    pub hauls: Option<usize>,
    /// 태엽마다 이제까지 감은 만큼(m). 손잡이의 그림이 쓴다.
    pub wound: [f32; 2],
    sink: [f32; 2],
    empty: [u32; 2],
    /// 두 사람이 마지막으로 탄 접시. 다른 데 내려서면 잊는다.
    seats: [Option<usize>; 2],
}

/// `n`번 접시의 가운데에서 바깥으로, 오르는 쪽으로 잰 자리.
pub fn at(room: usize, n: usize, off: Vec2, y: f32) -> Vec3 {
    let side = PANS[n].signum();
    spot(room, LANE, PANS[n], y) + turn(PANS[n]) * Vec3::new(off.x, 0.0, -off.y * side)
}

/// `at`의 거꾸로.
fn local(n: usize, p: Vec3) -> Vec2 {
    let off = turn(PANS[n]).inverse() * (p - spot(SCALE, LANE, PANS[n], p.y));
    Vec2::new(off.x, -off.z * PANS[n].signum())
}

/// 바가지 `k`의 자리. `part`가 0이면 탕구 밑이고 1이면 접시 위다.
pub fn reach(k: usize, part: f32) -> Vec2 {
    let arm = POURS[k] - HINGE;
    HINGE + Vec2::from_angle(-PI + (arm.to_angle() + PI) * part) * arm.length()
}

/// 접시가 그 높이일 때 바가지 `k`가 바닥과 덮개 사이로 들어올 수 있는지.
fn fits(y: f32, k: usize) -> bool {
    (span(k)[0]..=span(k)[1]).contains(&y)
}

/// 바가지 `k`가 들어와 있는 동안 접시가 움직일 수 있는 높이.
fn span(k: usize) -> [f32; 2] {
    [LADLES[k] + ARM - HOOD, LADLES[k] - DEEP]
}

/// 접시 앞에서부터 멎어 있는 화면.
const SIGHT: Pose = Pose { eye: Vec3::new(AXIS[SCALE].x - 0.8, 11.9, 0.0), target: Vec3::new(AXIS[SCALE].x - 14.0, 12.2, 0.0), lens: 60.0, roll: 0.0 };

/// 혼자면 1P의 접시가 있는 왼쪽으로 간다.
pub static LINES: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| {
    PANS.map(f32::signum).map(|side| {
        let mut road = vec![spot(SCALE, WALL, 0.0, LOW), spot(SCALE, 18.6, 0.0, LOW)];
        road.extend(arc(SCALE, LANE, [side * 8.0, side * 140.0], [LOW; 2]));
        road.extend(arc(SCALE, LANE, [side * 143.0, side * 155.0], [LOW, TOP]));
        road.extend(arc(SCALE, LANE, [side * 158.0, side * 168.0], [TOP; 2]));
        road.push(spot(SCALE, WALL, 180.0, TOP));
        line(road)
    }).into()
});
pub static ROAD: LazyLock<&'static [Vec3]> = LazyLock::new(|| &LINES[0][0]);

pub(crate) fn camps() -> Vec<Vec3> {
    vec![spot(SCALE, 16.8, 0.0, LOW)]
}

pub(crate) fn lanterns() -> Vec<Vec3> {
    vec![spot(SCALE, 20.0, 10.5, LOW)]
}

pub(crate) fn lamps() -> Vec<Vec3> {
    let road = [30.0, 60.0, 80.5, 107.0, 131.5].into_iter().flat_map(|a| [a, -a]).map(|a| spot(SCALE, 17.9, a, LOW));
    road.chain([spot(SCALE, 20.3, -10.5, LOW)]).collect()
}

/// `n`번 접시와 나란한 상자. `middle`은 가운데의 자리와 높이이고 `lean`은 오르는 쪽으로 기운 라디안이다.
fn bar(l: &mut Level, n: usize, middle: (Vec2, f32), half: Vec3, lean: f32) -> usize {
    let rot = turn(PANS[n]) * glam::Quat::from_rotation_x(lean * PANS[n].signum());
    l.blocks.push(Block { center: at(SCALE, n, middle.0, middle.1), half, rot, look: Look::Stage });
    l.blocks.len() - 1
}

pub(crate) fn level(l: &mut Level) {
    shell(l, SCALE, &[], |_| 60.0);
    bridge(l, SCALE, 1, SHAFT);
    bridge(l, SCALE, 2, SHAFT);
    lanes(l, SCALE, &LANES);
    // 문 앞의 회랑은 벽까지 닿는다. 멎은 화면에서 앞만 누르는 사람이 벽을 따라 문으로 간다.
    for [from, to] in [[LANES[2][0], LANES[2][1]], [-LANES[2][1], -LANES[2][0]]] {
        deck(l, SCALE, [LANE + HALF - 0.1, WALL + 0.2], [from, to], TOP);
    }
    let pans = [0, 1].map(|n| {
        let up = |y: f32| (Vec2::ZERO, LOW + y);
        let mut blocks = vec![bar(l, n, up(-PAN.y), PAN, 0.0)];
        // 덮개의 두 비탈과, 그 속을 메운 두 상자. 상자가 없으면 옆의 세모로 뛰어들어 갇힌다.
        let slope = Vec2::new(PAN.z + 0.15, RIDGE - HOOD);
        for side in [-1.0, 1.0] {
            blocks.push(bar(l, n, (Vec2::new(0.0, side * slope.x / 2.0), LOW + (HOOD + RIDGE) / 2.0), Vec3::new(PAN.x + 0.1, 0.05, slope.length() / 2.0), side * slope.y.atan2(slope.x)));
        }
        for (wide, top) in [(1.6, 0.8), (0.9, 1.9)] {
            blocks.push(bar(l, n, up(HOOD + top / 2.0), Vec3::new(PAN.x + 0.05, top / 2.0, wide), 0.0));
        }
        // 기둥을 물고 오르는 등판. 바깥쪽을 다 막아, 멎은 화면에서 앞만 눌러도 벽 쪽으로 걸어 나가지 않는다.
        blocks.push(bar(l, n, (Vec2::X * (PAN.x + 0.12), LOW + BACK / 2.0), Vec3::new(0.1, BACK / 2.0, PAN.z), 0.0));
        // 태엽 손잡이의 기둥
        blocks.push(bar(l, n, (Vec2::X * KEY, LOW + 0.75), Vec3::new(0.4, 0.75, 0.5), 0.0));
        // 회랑의 끝은 축을 보고 접시의 옆은 곧으므로 그 사이의 쐐기를 문지방이 메운다.
        // 접시와의 사이가 벌어지면 앞만 누르는 사람이 틈으로 보고 뛴다.
        for (tang, y) in [(-2.565, LOW), (2.565, TOP)] {
            bar(l, n, (Vec2::ZERO.with_y(tang), y + 0.02 - THICK / 2.0), Vec3::new(HALF, THICK / 2.0, 0.565), 0.0);
        }
        // 위 회랑 밑을 막은 판. 앞만 누르는 사람이 접시에서 걸어 나가지 않고, 쇳물이 문 쪽으로 튀지 않는다.
        bar(l, n, (Vec2::ZERO.with_y(2.185), 9.87), Vec3::new(2.5, 3.68, 0.185), 0.0);
        // 접시가 타고 오르는 톱니 기둥
        bar(l, n, (Vec2::new(3.1, 0.0), 13.0), Vec3::new(0.3, 7.0, 0.35), 0.0);
        l.turning(&blocks, Motion::Slide(Vec3::Y * (TOP - LOW)), at(SCALE, n, Vec2::new(0.0, -4.5), LOW))
    });
    let works = &mut l.floor_mut().belfry.scale;
    works.pans = pans;
    // 네 바가지가 한꺼번에 들어오지 않는다.
    works.ladles = [0, 1].map(|n| [0, 1].map(|k| Ladle { phase: n * 45 + k * 88, out: false }));
    // 문 앞에서는 눈이 통의 밑을 지나 다가간다. 위로 솟으면 통의 몸을 뚫는다.
    let near = |x: f32, y: f32| spot(SCALE, 0.0, 0.0, 0.0) + Vec3::new(x, y, 0.0);
    l.both(near(-WALL - 1.0, TOP - 0.5) - Vec3::Z * 6.0, near(1.0 - SHAFT, TOP + 8.0) + Vec3::Z * 6.0, View::Fixed(Pose { lens: 60.0, ..Pose::new(near(-8.6, 13.75), near(-19.5, 15.0)) }));
    // 접시 앞에서부터는 문과 두 접시와 네 바가지를 한 화면에 담는다. 눈은 통의 밑보다 낮고, 문 앞 마루의 끝 너머로 문이 보일 만큼 높다.
    let axis = spot(SCALE, 0.0, 0.0, 0.0);
    l.both(axis + Vec3::new(-23.0, 4.0, -14.6), axis + Vec3::new(-8.8, TOP + 8.0, 14.6), View::Fixed(SIGHT));
    // 들어서면 목표 문을 먼저 비추고, 물러서며 그 밑의 가마와 두 접시를 보인다.
    l.floor_mut().reveals.push((SCALE, View::track([axis + Vec3::new(-5.0, 12.6, -5.0), SIGHT.eye], [axis + Vec3::new(-20.0, 15.2, 0.0), SIGHT.target])));
    stairs(l, SCALE, &LINES, IN);
}

impl World {
    /// 두 접시의 윗면 높이.
    pub fn scales(&self) -> [f32; 2] {
        self.level.floor.as_ref().map_or([LOW; 2], |f| f.belfry.scale.pans.map(|n| LOW + (TOP - LOW) * f.sets.get(n).map_or(0.0, |s| s.value)))
    }

    /// `i`가 저울 방의 `n`번 접시에 탔는지. 그 위에서 뛰는 동안에도 탄 것이다.
    fn weighs(&self, n: usize, i: usize) -> bool {
        self.players[i].as_ref().filter(|p| p.active()).is_some_and(|p| {
            let off = local(n, p.pos).abs();
            off.x < PAN.x + RADIUS && off.y < PAN.z + 0.2 && (0.0..HOOD).contains(&(p.pos.y - self.scales()[n]))
        })
    }

    /// `i`가 저울 방의 접시에 탔거나 이미 위 회랑에 올랐는지.
    fn lifted(&self, i: usize) -> bool {
        self.weighs(0, i) || self.weighs(1, i) || self.players[i].as_ref().is_some_and(|p| p.active() && p.pos.y > TOP)
    }

    /// `n`번 접시가 `goal`로 가다 멎는 높이. 들어와 있는 바가지에 바닥이나 덮개가 닿으면 거기서 버틴다.
    fn halt(&self, n: usize, goal: f32) -> f32 {
        let Some(works) = self.level.floor.as_ref().map(|f| &f.belfry.scale) else { return goal };
        let was = self.scales()[n];
        let [low, high] = (0..2).filter(|&k| works.ladles[n][k].out).fold([LOW, TOP], |[a, b], k| [a.max(span(k)[0]), b.min(span(k)[1])]);
        goal.clamp(low.min(was), high.max(was))
    }

    /// `n`번 접시의 윗면을 `goal`까지 옮긴다. 누가 끼어도 버틴다. 움직였으면 `true`.
    fn weigh(&mut self, n: usize, goal: f32) -> bool {
        let (was, goal) = (self.scales()[n], self.halt(n, goal));
        let set = self.level.floor_mut().belfry.scale.pans[n];
        goal != was && self.turn(set, (goal - LOW) / (TOP - LOW))
    }
}

/// `n`번 접시에 탈 사람. 둘이 서로 바꿔 탔으면 탄 대로다.
fn rider(w: &World, n: usize) -> usize {
    let on = |k: usize| w.weighs(0, k) || w.weighs(1, 1 - k);
    if w.lone() { usize::from(w.absent(0)) } else if on(1) && !on(0) { 1 - n } else { n }
}

/// `i`의 태엽이 올리는 접시. 혼자면 딛고 선 것, 둘이면 짝의 것이다. 쉬는 짝이 저쪽 접시에 타고 있으면 둘 가운데 낮은 것부터 올려 나란히 간다.
fn hauled(w: &World, i: usize) -> Option<usize> {
    let n = (0..2).find(|&n| if w.lone() { w.weighs(n, i) } else { rider(w, n) != i })?;
    let pans = w.scales();
    Some(if w.lone() && w.weighs(1 - n, 1 - i) && pans[1 - n] < pans[n] { 1 - n } else { n })
}

/// `n`번 접시가 지금 오를 수 있는 가장 높은 데. 둘이면 둘 다 올라야 하고 짝의 접시보다 `LEAD`만 앞선다.
fn most(w: &World, n: usize) -> f32 {
    let pans = w.scales();
    if w.lone() { TOP } else if (0..2).all(|i| w.lifted(i)) { TOP.min(pans[1 - n] + LEAD).max(pans[n]) } else { pans[n] }
}

/// 떠 있는 `n`번 접시를 회랑의 끝에서 누가 기다리는지.
fn awaited(w: &World, n: usize) -> bool {
    w.players.iter().flatten().filter(|p| p.active() && p.ground.is_some() && p.pos.y < LOW + 1.5).any(|p| {
        let off = local(n, p.pos);
        off.x.abs() < HALF + 0.5 && (-5.6..-PAN.z - 0.2).contains(&off.y)
    })
}

pub(crate) fn step(w: &mut World) {
    let axis = spot(SCALE, 0.0, 0.0, 0.0);
    let solo = w.lone();
    let on: [[bool; 2]; 2] = std::array::from_fn(|n| std::array::from_fn(|i| w.weighs(n, i)));
    let riders = [0, 1].map(|n| rider(w, n));
    let hands = arbor::hands(w, [axis + Vec3::new(-23.0, 6.0, -14.0), axis + Vec3::new(-8.0, 20.0, 14.0)]);
    let was = w.scales();
    let done = was[0].min(was[1]) >= TOP;
    let works = &mut w.level.floor_mut().belfry.scale;
    let taut = works.arbor.taut;
    let spin = works.arbor.read(hands, solo.then_some(Lone { slack: 0.0, cock: false }), HOIST);
    works.hauls = None;
    // 쥐면 정말로 접시가 오를 때만 버튼을 띄운다.
    let goals = [0, 1].map(|n| most(w, n));
    w.level.floor_mut().belfry.keys = std::array::from_fn(|i| hands[i].is_some() && hauled(w, i).is_some_and(|n| w.halt(n, goals[n]) > was[n] + 1e-3));
    if taut == 0 && w.level.floor_mut().belfry.scale.arbor.taut == 1 && !done {
        // 둘이 함께 쥐면 두 사슬이 서로 버틴다.
        [0, 1].into_iter().for_each(|n| w.notify(Event::Cue(CLICK + 6), at(SCALE, n, Vec2::X * 1.6, was[n] + 1.0)));
    }
    if let Turn::By(by) = spin {
        let hand = if solo { riders[0] } else { usize::from(by < 0.0) };
        if let Some(n) = hauled(w, hand).filter(|&n| was[n] < TOP) {
            let most = goals[n];
            let goal = (was[n] + (TOP - LOW) * by.abs()).min(most);
            if w.weigh(n, goal) {
                let now = w.scales()[n];
                let works = &mut w.level.floor_mut().belfry.scale;
                works.hauls = Some(n);
                works.wound[hand] += now - was[n];
                // 짝의 태엽에 실려 오르는 사람은 쉬는 것이 아니다. 제 태엽을 감을 차례가 되어도 가만히 있으면 쉬는 것이다.
                (0..2).filter(|&i| !solo && on[n][i]).for_each(|i| w.stays(i));
                if (now * 2.0).floor() > (was[n] * 2.0).floor() {
                    w.notify(Event::Cue(CLICK), at(SCALE, n, Vec2::X * 3.0, now + 1.0));
                }
                if now >= TOP || now >= most {
                    w.notify(Event::Cue(CLICK + if now >= TOP { 5 } else { 1 }), at(SCALE, n, Vec2::X * 3.0, now + 1.0));
                }
            } else if w.tick.is_multiple_of(30) {
                w.notify(Event::Cue(CLICK + 6), at(SCALE, n, Vec2::X * 1.6, was[n] + 1.0));
            }
        }
    }
    for n in 0..2 {
        let works = &mut w.level.floor_mut().belfry.scale;
        works.empty[n] = if on[n] == [false; 2] { works.empty[n] + 1 } else { 0 };
        let (empty, sink) = (works.empty[n], works.sink[n].min(0.05));
        works.sink[n] -= sink;
        if sink > 0.0 {
            w.weigh(n, was[n] - sink);
        }
        // 혼자 탄 접시의 짝은 나란히 따라 오른다. 둘이 한 접시에 탔으면 빈 접시도 태엽으로만 움직인다. 그 밖의 빈 접시는 탈 사람이 선 회랑으로 돌아온다.
        let Some(p) = w.players[riders[n]].as_ref().filter(|p| p.active() && p.ground.is_some()) else { continue };
        let beside = on[1 - n][riders[n]];
        let waits = !solo && awaited(w, n);
        let goal = if waits { LOW } else if beside { w.scales()[1 - n] } else if p.pos.y > TOP { TOP } else { LOW };
        if waits || empty > IDLE && (solo || !beside) || empty > 0 && beside && solo {
            let pace = (TOP - LOW) / HOIST as f32 * 2.0;
            w.weigh(n, was[n] + (goal - was[n]).clamp(-pace, pace));
        }
    }
    (0..2).for_each(|n| (0..2).for_each(|k| pour(w, n, k, on[n])));
    // 접시를 놓친 사람은 방울에 싸여 타고 있던 접시로 돌아온다. 짝이 거기 탔으면 저절로 정한 자리다.
    for i in 0..2 {
        let Some(p) = &w.players[i] else { continue };
        let landed = p.active() && p.ground.is_some();
        let seat = &mut w.level.floor_mut().belfry.scale.seats[i];
        *seat = (0..2).find(|&n| on[n][i]).or(seat.filter(|_| !landed));
        if let Some(n) = seat.filter(|&n| !on[n][1 - i]) {
            let safe = at(SCALE, n, Vec2::ZERO, w.scales()[n] + RADIUS);
            w.players[i].iter_mut().for_each(|p| p.safe = safe);
        }
    }
    cross(w, SCALE);
}

/// 바가지 하나의 한 틱.
fn pour(w: &mut World, n: usize, k: usize, on: [bool; 2]) {
    let y = w.scales()[n];
    let ladle = &mut w.level.floor_mut().belfry.scale.ladles[n][k];
    ladle.phase = (ladle.phase + 1) % TURN;
    match ladle.phase {
        0 => ladle.out = false,
        // 아무도 없는 접시는 달 것이 없어 붓지 않는다.
        FILL => ladle.out = fits(y, k) && on != [false; 2],
        _ => {}
    }
    let (ladle, off) = (*ladle, reach(k, ladle.part(0.0)));
    let spot = at(SCALE, n, off, LADLES[k]);
    if ladle.out && ladle.phase == FILL {
        w.notify(Event::Cue(CLICK + 2), spot);
    }
    if ladle.out && ladle.phase == FILL + SWING {
        w.notify(Event::Cue(CLICK + 3), spot.with_y(y));
    }
    if !ladle.out || ladle.phase >= FILL + SWING + POUR {
        return;
    }
    let far = if ladle.pours() { SPLASH } else { SCORCH };
    for i in (0..2).filter(|&i| on[i]) {
        let Some(p) = w.players[i].as_ref().filter(|p| p.invulnerable == 0 && local(n, p.pos).distance(off) < far) else { continue };
        // 접시 밖으로 튕기지 않게 덮개 밑에서 빈 쪽으로만 비틀거린다.
        let away = at(SCALE, n, Vec2::new(0.0, -POURS[k].y.signum()), p.pos.y) - at(SCALE, n, Vec2::ZERO, p.pos.y);
        w.hurt(i, spot);
        w.players[i].iter_mut().for_each(|p| p.vel = away * 2.0 + Vec3::Y * 3.0);
        w.level.floor_mut().belfry.scale.sink[n] = SINK;
        w.notify(Event::Cue(CLICK + 4), at(SCALE, n, Vec2::ZERO, y));
    }
}

pub(crate) fn bot(w: &World, i: usize) -> Option<Input> {
    let p = w.players[i].as_ref()?;
    let (pans, solo) = (w.scales(), w.lone());
    let mine = (0..2).find(|&n| w.weighs(n, i));
    // 어느 회랑으로 왔든 그 끝의 접시에 탄다.
    let own = mine.unwrap_or(usize::from((p.pos.z > 0.0) != (PANS[0] < 0.0)));
    let up = hauled(w, i).unwrap_or(own);
    let far = polar(SCALE, p.pos)[1];
    if !(120.0..240.0).contains(&far) || pans[own] >= TOP && (solo || pans[1 - own] >= TOP) {
        return None;
    }
    if p.pos.y > TOP && mine.is_none() {
        // 먼저 오른 사람은 짝을 마저 올린다.
        return (!solo && pans[up] < TOP).then_some(Input { spell: true, ..Input::IDLE });
    }
    let b = Bot::new(w, i, p);
    // 다음에 만날 바가지가 붓지 않는 쪽에 선다. 접시가 아직 없으면 회랑의 끝에서 기다린다.
    let k = usize::from(pans[own] > span(0)[1] - 0.1);
    let tang = if mine.is_none() && (pans[own] - LOW).abs() > 0.1 { -4.2 } else { -POURS[k].y.signum() * 1.55 };
    // 1P의 태엽은 느리므로 세 틱에 두 틱을 쥔다.
    let turn = if pans[up] >= TOP { false } else if pans[1 - up] >= TOP { true } else { (w.tick % 90 < 60) == (i == 0) };
    let spell = if solo { mine.is_some() } else { turn };
    Some(Input { spell, ..b.walk(at(SCALE, own, Vec2::new(0.3, tang), p.pos.y)) })
}

/// 앞만 누르는 사람이 여기서 장치를 기다리는지. 접시에 타서 아직 다 오르지 못한 동안이다.
#[cfg(test)]
pub(crate) fn waits(w: &World, i: usize) -> bool {
    (0..2).any(|n| w.weighs(n, i) && w.scales()[n] < TOP)
}

/// 길이 접시에 실려 오르는 자리. 바닥은 접시와 함께 움직인다.
#[cfg(test)]
pub(crate) fn lifts(p: Vec3) -> bool {
    polar(SCALE, p)[0] < WALL && (0..2).any(|n| local(n, p).y.abs() < 3.4 && local(n, p).x.abs() < PAN.x)
}

#[cfg(test)]
mod tests {
    use super::super::tests::{ALL, run, run_room, wake};
    use super::*;

    const HOLD: Input = Input { spell: true, ..Input::IDLE };

    /// 저마다 제 접시의 `off`에 태운다.
    fn aboard(players: &[usize], off: Vec2) -> World {
        let mut w = wake(players, 2, 0.0);
        for &i in players {
            w.players[i].as_mut().unwrap().seat(at(SCALE, i, off, LOW + RADIUS), Vec3::NEG_X);
        }
        w.step([Input::IDLE; 2]);
        w
    }

    /// 바가지가 다시는 돌지 않는다.
    fn dry(w: &mut World) {
        w.level.floor_mut().belfry.scale.ladles = Default::default();
    }

    /// 내 태엽은 짝의 접시만 올리고, 짝보다 `LEAD` 넘게 앞서지 못하며, 둘이 함께 쥐면 멎는다.
    #[test]
    fn each_key_lifts_the_other() {
        for i in 0..2 {
            let mut w = aboard(&[0, 1], Vec2::ZERO);
            let only = |k: usize| std::array::from_fn(|n| if n == k { HOLD } else { Input::IDLE });
            for _ in 0..200 {
                dry(&mut w);
                // 짝은 쉬는 것이 아니라 태엽만 놓고 있다.
                [0, 1].into_iter().for_each(|i| w.stays(i));
                w.step(only(i));
                let pans = w.scales();
                assert!(pans[i] == LOW && pans[1 - i] <= LOW + LEAD + 1e-3, "{pans:?}");
            }
            assert!((w.scales()[1 - i] - LOW - LEAD).abs() < 1e-3);
            let was = w.scales();
            (0..60).for_each(|_| { dry(&mut w); w.step([HOLD; 2]) });
            assert_eq!(w.scales(), was);
            (0..160).for_each(|_| { dry(&mut w); w.step(only(1 - i)) });
            assert!(w.scales()[i] > was[1 - i], "{:?}", w.scales());
        }
    }

    /// 둘이 한 접시에 타도 한 사람의 태엽만으로는 `LEAD` 넘게 오르지 못하고, 번갈아 감으면 끝까지 오른다.
    #[test]
    fn one_pan_still_takes_two_keys() {
        for n in 0..2 {
            let both = || {
                let mut w = aboard(&[0, 1], Vec2::ZERO);
                w.players[1 - n].as_mut().unwrap().seat(at(SCALE, n, Vec2::Y, LOW + RADIUS), Vec3::NEG_X);
                w.step([Input::IDLE; 2]);
                w
            };
            for i in 0..2 {
                let mut w = both();
                for _ in 0..400 {
                    dry(&mut w);
                    [0, 1].into_iter().for_each(|i| w.stays(i));
                    w.step(std::array::from_fn(|k| if k == i { HOLD } else { Input::IDLE }));
                }
                assert!(w.scales()[0].max(w.scales()[1]) <= LOW + LEAD + 1e-3, "{n} {i} {:?}", w.scales());
                assert!(!w.level.floor_mut().belfry.keys[i] && w.level.floor_mut().belfry.keys[1 - i]);
            }
            let mut w = both();
            assert!(run(&mut w, 60 * 60, |w, i| w.bot(i), |w| w.room() != Some(SCALE)), "{n} {:?}", w.scales());
        }
    }

    /// 짝이 아직 접시에 오르지 않았으면 태엽이 돌지 않고 버튼도 뜨지 않는다.
    #[test]
    fn nothing_rises_before_both_are_aboard() {
        let mut w = wake(&[0, 1], 2, 0.0);
        w.players[0].as_mut().unwrap().seat(at(SCALE, 0, Vec2::ZERO, LOW + RADIUS), Vec3::NEG_X);
        w.players[1].as_mut().unwrap().seat(at(SCALE, 1, Vec2::new(0.0, -4.0), LOW + RADIUS), Vec3::NEG_X);
        for _ in 0..60 {
            w.step([HOLD, HOLD]);
            w.step([Input::IDLE, HOLD]);
        }
        assert_eq!((w.scales(), w.level.floor_mut().belfry.keys), ([LOW; 2], [false; 2]));
    }

    /// 떠 있는 접시 밑의 회랑에서 짝이 기다리면 접시가 내려와 태운다.
    #[test]
    fn a_risen_pan_comes_down_for_the_one_left_behind() {
        for n in 0..2 {
            let mut w = aboard(&[0, 1], Vec2::ZERO);
            for _ in 0..400 {
                dry(&mut w);
                w.step([w.bot(0), w.bot(1)]);
                if w.scales()[n] > LOW + 1.5 { break }
            }
            assert!(w.scales()[n] > LOW + 1.5);
            w.players[1 - n].as_mut().unwrap().seat(at(SCALE, n, Vec2::new(0.0, -4.2), LOW + RADIUS), Vec3::NEG_X);
            (0..120).for_each(|_| { dry(&mut w); w.step([Input::IDLE; 2]) });
            assert!(w.scales()[n] == LOW && w.weighs(n, n), "{:?}", w.scales());
            assert!(run(&mut w, 60 * 60, |w, i| w.bot(i), |w| w.room() != Some(SCALE)));
        }
    }

    /// 짝이 어느 때에 들어와 어느 회랑에 서든, 먼저 오른 사람이 있는데 하나가 회랑으로 되돌아갔든, 둘이 함께 나간다.
    #[test]
    fn no_one_is_left_below() {
        let finish = |w: &mut World| run(w, 60 * 60, |w, i| w.bot(i), |w| w.room() != Some(SCALE));
        for (first, tick) in [0, 1].into_iter().flat_map(|i| [30, 120, 180, 300].map(|t| (i, t))) {
            let mut w = wake(&[first], 2, 0.0);
            (0..tick).for_each(|_| w.step([w.bot(0), w.bot(1)]));
            w.join(1 - first);
            assert!(finish(&mut w), "{first} {tick} {:?}", w.scales());
        }
        for i in 0..2 {
            let mut w = wake(&[0, 1], 2, 0.0);
            assert!(run(&mut w, 60 * 60, |w, i| w.bot(i), |w| w.scales() == [TOP; 2]));
            w.players[i].as_mut().unwrap().seat(at(SCALE, i, Vec2::new(0.0, -5.0), LOW + RADIUS), Vec3::NEG_X);
            assert!(finish(&mut w), "{i} {:?}", w.scales());
        }
    }

    /// 멎은 화면의 눈에서 문이 보인다.
    #[test]
    fn the_door_is_in_sight() {
        let w = wake(&[0], 2, 0.0);
        for (side, y) in [-1.2, 0.0, 1.2].into_iter().flat_map(|z| [15.4, 16.2, 17.0].map(|y| (z, y))) {
            let way = spot(SCALE, WALL - 0.3, 180.0, y) + Vec3::Z * side - SIGHT.eye;
            let hit = w.level.blocks.iter().filter_map(|b| b.ray(SIGHT.eye, way.normalize())).map(|h| h.0).fold(f32::MAX, f32::min);
            assert!(hit > way.length(), "{side} {y} {hit}");
        }
    }

    /// 봇은 누구로든 떨어지지 않고 오르고, 두 접시는 `LEAD` 넘게 벌어지지 않는다.
    #[test]
    fn the_scale_carries_everyone() {
        for players in ALL {
            println!("{players:?} {}틱", run_room(SCALE, players));
        }
        let mut w = wake(&[0, 1], 2, 0.0);
        assert!(run(&mut w, 60 * 60, |w, i| {
            let [a, b] = w.scales();
            assert!((a - b).abs() < LEAD + 0.1 || a.max(b) >= TOP, "{a} {b}");
            w.bot(i)
        }, |w| w.room() != Some(SCALE)));
    }

    /// 가운데에 선 채 쉬지 않고 오르면 어느 때에는 쇳물을 맞아 접시가 내려앉고, 그래도 접시에서 떨어지지 않는다. 들어오는 바가지를 보고 비키면 맞지 않는다.
    #[test]
    fn ladles_burn_only_the_still() {
        let ride = |start: u32, dodge: bool| {
            let mut w = aboard(&[0], Vec2::ZERO);
            w.level.floor_mut().belfry.scale.ladles[0].iter_mut().for_each(|l| l.phase = (l.phase + start) % TURN);
            let (mut hurt, mut sank) = (false, false);
            for _ in 0..900 {
                let was = w.scales()[0];
                let away = dodge.then(|| w.level.floor_mut().belfry.scale.ladles[0].iter().position(|l| l.out)).flatten();
                let goal = away.map_or(0.0, |k| -POURS[k].y.signum() * 1.5);
                let b = Bot::new(&w, 0, w.players[0].as_ref().unwrap());
                let walk = b.walk(at(SCALE, 0, Vec2::Y * goal, was));
                w.step([Input { spell: true, stick: if w.players[0].as_ref().unwrap().stun > 0 { Vec2::ZERO } else { walk.stick }, ..Input::IDLE }, Input::IDLE]);
                hurt |= w.players[0].as_ref().unwrap().invulnerable > 0;
                sank |= w.scales()[0] < was;
                if w.scales()[0] >= TOP {
                    break;
                }
            }
            assert!(w.scales()[0] >= TOP && w.falls == 0 && w.weighs(0, 0), "{start} {dodge} {:?}", w.scales());
            [hurt, sank]
        };
        let still: Vec<_> = (0..TURN).step_by(25).map(|s| ride(s, false)).collect();
        // 덮개가 바가지의 팔에 얹혀 내려앉지 못하는 때도 있다. 맞지 않고 내려앉는 때는 없다.
        assert!(still.iter().filter(|s| s[0]).count() > 1 && still.contains(&[true, true]) && !still.contains(&[false, true]), "{still:?}");
        assert!(still.contains(&[false, false]), "때를 맞추면 비키지 않아도 지난다: {still:?}");
        assert!((0..TURN).step_by(25).all(|s| ride(s, true) == [false; 2]));
    }

    /// 접시와 바가지는 서로 지나지 않는다.
    #[test]
    fn ladles_come_in_only_under_the_hood() {
        let mut w = wake(&[0, 1], 2, 0.0);
        let mut came = 0;
        while w.room() == Some(SCALE) {
            assert!(w.time() < 60 * 60);
            w.step([w.bot(0), w.bot(1)]);
            let Some(works) = w.level.floor.as_ref().map(|f| &f.belfry.scale) else { break };
            for (n, k) in [(0, 0), (0, 1), (1, 0), (1, 1)].into_iter().filter(|&(n, k)| works.ladles[n][k].out) {
                let (y, [low, high]) = (w.scales()[n], span(k));
                assert!(y > low - 1e-3 && y < high + 1e-3, "{n} {k} {y}");
                came += 1;
            }
        }
        assert!(came > 0);
    }

    /// 태엽을 쥐지 않고는 어디서 뛰어도 위 회랑에 서지 못한다.
    #[test]
    fn no_one_jumps_past_the_scale() {
        for (off, way) in [(-3.4, 1.0), (-2.6, 1.0), (-1.5, 1.0), (0.0, 0.6), (0.0, -0.6), (1.6, 0.0)].into_iter().flat_map(|(tang, x)| [-1.9, 0.0, 1.9].map(|r| (Vec2::new(r, tang), x))) {
            let mut w = aboard(&[0], off);
            for t in 0..600 {
                let p = w.players[0].as_ref().unwrap();
                let jump = !p.held.jump && (p.ground.is_some() || p.vel.y < 0.5);
                // 처음에는 옆으로 나가 뛰고 다음에는 앞으로 감아든다.
                let goal = if t % 100 < 25 { Vec2::new(way * 6.0, off.y) } else { Vec2::new(0.0, 4.0) };
                let b = Bot::new(&w, 0, p);
                w.step([Input { jump, ..b.walk(at(SCALE, 0, goal, p.pos.y)) }, Input::IDLE]);
                let p = w.players[0].as_ref().unwrap();
                assert!(p.ground.is_none() || p.pos.y < TOP - 1.0, "{off} {way} {t} {}", p.pos);
            }
        }
    }

    /// 접시를 두고 내려도 빈 접시가 돌아와 다시 탈 수 있다.
    #[test]
    fn an_empty_pan_comes_back() {
        let mut w = aboard(&[0], Vec2::ZERO);
        (0..120).for_each(|_| { dry(&mut w); w.step([HOLD, Input::IDLE]) });
        assert!(w.scales()[0] > LOW + 2.0 && (w.scales()[0] - w.scales()[1]).abs() < 0.1, "{:?}", w.scales());
        w.players[0].as_mut().unwrap().seat(at(SCALE, 0, Vec2::new(0.0, -5.0), LOW + RADIUS), Vec3::NEG_X);
        (0..300).for_each(|_| w.step([Input::IDLE; 2]));
        assert!(w.scales().iter().all(|y| (y - LOW).abs() < 1e-3), "{:?}", w.scales());
    }
}
