//! 2번 방: 저울 우물. 반으로 가른 모래시계 속을, 나란한 두 접시에 하나씩 타고 서로를 똑딱똑딱 올려 준다.
//!
//! 태엽은 짝이 탄 접시를 올린다. 어느 쪽에 타든 되고, 제 태엽으로 제 접시를 올리지는 못한다. 빈 접시는 동쪽이 1P의, 서쪽이 2P의 것이다.
//! 멈춤쇠 때문에 짝보다 `LEAD`만큼만 앞서 오를 수 있어, 한 사람만 먼저 가 버리거나 오래 기다리는 일이 없다.
//! 혼자면 어느 태엽이든 딛고 선 접시를 올리지만 멈춤쇠는 그대로라, 걸릴 때마다 낮은 접시로 건너뛰며 두 접시를 번갈아 올린다.
//! 오르는 길에는 톱날이 접시의 반쪽을 쓸어, 탄 사람은 빈 쪽으로 비키고 올리는 사람은 때를 맞춘다. 둘일 때 빈 접시는 탈 사람에게 저절로 돌아온다.
//! 벽감의 구슬과 모래에 막힌 목이 차례로 두 접시를 멈춰 세우고, 꼭대기의 종은 모두 올라온 다음에만 울린다.

use glam::{Quat, Vec2, Vec3};

use super::arbor::{self, Arbor, COCKED, Turn};
use super::halls::{HOOK, SHAFT, at, blade, camps, chaser, coins, fruits, hook};
use crate::camera::{SECTION, Shot, View};
use crate::castle::HEDGE;
use crate::level::{Block, EnemyKind, Lesson, Level, Look, Sign, SwitchKind};
use crate::rooms::{sign, slide};
use crate::rpg::{Event, Skill};
use crate::turn::Motion;
use crate::{RADIUS, World};

/// 막힌 목이 뚫렸는지와, 꼭대기의 종이 울려 문이 열렸는지.
pub const PLUG: usize = 15;
pub const CHIME: usize = 16;

/// 모래시계를 반으로 갈랐을 때 서쪽 안벽이 꺾이는 자리. 동쪽은 `MIDDLE`에서 뒤집은 것이다.
pub const GLASS: [(f32, f32); 10] = [(6.0, 0.0), (6.0, 10.0), (9.0, 16.0), (15.0, 21.0), (22.0, 24.0), (22.0, 31.0), (13.0, 34.0), (8.0, 40.0), (5.0, 47.0), (5.0, 58.0)];
pub const MIDDLE: f32 = 30.0;
/// 들어서는 문의 높이. 이 위로만 서쪽 유리가 선다.
pub const PORCH: f32 = 4.2;
/// 두 접시의 가운데와, 가장 낮을 때의 윗면과, 오르내리는 길이.
pub const PANS: [f32; 2] = [26.5, 33.5];
pub const REST: f32 = 0.25;
pub const TRAVEL: f32 = 46.0;
/// 접시의 반지름과 두께의 절반.
pub const PAN: Vec3 = Vec3::new(2.5, 0.3, 3.0);
/// 벽감과 꼭대기 단의 윗면.
pub const NICHE: f32 = 14.0;
pub const TOP: f32 = 50.0;
/// 목을 막은 두 짝의 가운데 높이.
pub const PLUG_AT: f32 = 23.9;
/// 접시가 목 밑에 멎는 높이. 뛰어도 막은 것에 머리만 닿는다.
pub const UNDER: f32 = 20.3;
/// 한 접시를 밑에서 꼭대기까지 쉬지 않고 올리는 틱. 톱날을 피하며 타는 빠르기라 둘의 태엽이 같다.
pub const HOIST: u32 = 540;
/// 짝의 접시보다 이만큼 높이 오르면 멈춤쇠에 걸린다. 다음은 짝의 차례다.
pub const LEAD: f32 = 5.0;
/// 모래 언덕의 윗면: 이어지는 점들.
pub const DUNE: [(f32, f32); 3] = [(39.5, 0.0), (47.0, 2.6), (54.0, 3.4)];

/// 가운데의 그물은 높은 접시에서 `LEAD`만큼 밑에 걸릴 접시보다도 이만큼 낮아, 낮은 접시로 건너뛰는 사람은 받지 않는다.
const SLACK: f32 = 1.5;

/// 접시의 반쪽을 쓰는 톱날: 어느 접시인지, 높이, 막는 쪽(서쪽이 -1), 한 번 오가는 초. 멈춤쇠에 걸려 쉬는 높이는 비켜 둔다.
/// 톱니를 넘으려고 뛴 사람도 피할 자리가 있도록 접시 하나를 다 쓰는 것은 없다. 28m의 둘은 목의 틈에서 좌우로 갈라진다.
/// 틈에 톱날이 겹겹이 걸리면 혼자 건너뛸 때가 나지 않으므로, 안쪽을 쓰는 것은 띄엄띄엄 둔다.
pub const SAWS: [(usize, f32, f32, f32); 12] = [
    (1, 3.6, 1.0, 2.6),
    (0, 7.6, 1.0, 2.6),
    (1, 7.9, -1.0, 2.2),
    (0, 12.2, -1.0, 2.2),
    (1, 17.0, 1.0, 2.0),
    (0, 17.2, 1.0, 2.0),
    (0, 28.0, 1.0, 3.0),
    (1, 28.0, -1.0, 3.0),
    (0, 32.4, -1.0, 2.2),
    (1, 32.9, 1.0, 2.2),
    (1, 37.6, -1.0, 1.9),
    (0, 42.5, -1.0, 1.9),
];
pub const TOOTH: f32 = 0.8;

/// 짝을 올리는 태엽은 제 접시의 홈을 오가는 톱니도 돌린다. 솟는 틱, 한 번 건너는 틱, 반지름, 홈의 절반.
const SPROUT: f32 = 24.0;
const CROSS: f32 = 80.0;
pub const HOOP: f32 = 0.45;
const SLOT: f32 = 2.2;

/// 접시 홈의 톱니. 태엽을 쥔 사람은 이것을 뛰어넘으며 짝을 올린다.
#[derive(Clone, Copy, Default, Debug)]
pub struct Cog {
    /// 솟은 정도. 1이 되어야 달리고, 그 전에는 닿아도 다치지 않는다.
    pub up: f32,
    ran: u32,
    /// 솟는 쪽 끝. 사람에게서 먼 쪽이다.
    side: f32,
}

impl Cog {
    /// `ahead`틱 뒤에 접시의 가운데에서 동쪽으로 떨어진 거리.
    pub fn x(&self, ahead: f32) -> f32 {
        let part = ((self.ran as f32 + ahead).max(0.0) / CROSS) % 2.0;
        self.side * SLOT * (2.0 * (part - 1.0).abs() - 1.0)
    }
}

/// 저울 우물의 기억. 접시의 자리는 `Floor::sets`에 있다.
#[derive(Clone, Default, Debug)]
pub struct Well {
    pub arbor: Arbor,
    /// 서쪽 접시와 동쪽 접시의 벌.
    pub pans: [usize; 2],
    /// 태엽이 지금 끌어 올리고 있는 접시.
    pub hauls: Option<usize>,
    /// 서쪽 접시와 동쪽 접시의 톱니.
    pub cogs: [Cog; 2],
    /// 두 접시를 따라 오르내리는 그물.
    net: usize,
    /// 두 사람이 마지막으로 탄 접시. 다른 데 내려서면 잊는다.
    seats: [Option<usize>; 2],
    /// 마지막으로 망치가 친 틱.
    pub struck: u32,
}

/// `a`에서 `b`로 가는 선이 겉면이 되는, 방의 남북을 채우는 판. 가는 쪽의 왼편이 겉이다.
fn tilt(l: &mut Level, a: (f32, f32), b: (f32, f32), thick: f32) {
    let [a, b] = [a, b].map(|(x, y)| at(SHAFT, x, y, 0.0));
    let turn = Quat::from_rotation_z((b.y - a.y).atan2(b.x - a.x));
    l.blocks.push(Block { center: a.midpoint(b) - turn * Vec3::Y * thick / 2.0, half: Vec3::new(a.distance(b) / 2.0, thick / 2.0, 5.0), rot: turn, look: Look::Stage });
}

pub(super) fn build(l: &mut Level) {
    let v = |x, y, z| at(SHAFT, x, y, z);
    let west = super::SPANS[SHAFT][0];
    l.chamber(super::SPANS[SHAFT], [-5.0, 5.0], [56.0, 56.0, 56.0, HEDGE]);
    // 서쪽 벽은 밑의 문만큼 비운다.
    for (n, leg) in GLASS.windows(2).enumerate() {
        let foot = if n == 0 { (leg[0].0, PORCH) } else { leg[0] };
        let flip = |(x, y): (f32, f32)| (MIDDLE * 2.0 - x, y);
        tilt(l, leg[1], foot, 0.8);
        tilt(l, flip(leg[0]), flip(leg[1]), 0.8);
    }
    l.wall(v(0.0, PORCH, -5.0), v(6.0, PORCH + 0.8, 5.0), Look::Stage);
    l.wall(v(5.0, 57.2, -5.0), v(55.0, 58.0, 5.0), Look::Unseen);
    for leg in DUNE.windows(2) {
        tilt(l, leg[0], leg[1], 0.8);
    }
    // 벽감과, 1P가 구슬을 기다리는 동안 들를 맞은편 단과, 꼭대기의 두 단. 안쪽 끝은 유리에 묻는다.
    for (x, wide, y) in [(14.5, 14.0, NICHE), (45.5, 14.0, NICHE), (11.5, 13.0, TOP), (48.5, 13.0, TOP)] {
        l.slab(v(x, y, 0.0), Vec2::new(wide, 10.0), Look::Stage);
    }
    for (x, by) in [(MIDDLE - 4.0, -7.9), (MIDDLE + 4.0, 7.9)] {
        let leaf = l.wall(v(x - 4.0, PLUG_AT - 0.3, -5.0), v(x + 4.0, PLUG_AT + 0.3, 5.0), Look::Stage);
        slide(l, PLUG, leaf, Vec3::X * by, true);
    }
    // 켜는 것은 망치라, 저절로 켜지지도 그려지지도 않는 것으로 둔다.
    l.switch(SwitchKind::Landing, PLUG, v(MIDDLE, PLUG_AT, 0.0));
    l.switch(SwitchKind::Landing, CHIME, v(21.2, TOP + 4.0, 0.0));
    l.switch(SwitchKind::Orb(Skill::Hook), HOOK, v(12.5, NICHE + 1.4, 0.0));
    let pans = PANS.map(|x| {
        let top = v(x, REST, 0.0);
        let block = l.wall(top - PAN * Vec3::new(1.0, 2.0, 1.0), top + PAN * Vec3::new(1.0, 0.0, 1.0), Look::Stage);
        l.turning(&[block], Motion::Slide(Vec3::Y * TRAVEL), v(if x > MIDDLE { 38.4 } else { 17.0 }, 0.0, 0.0))
    });
    l.floor_mut().clock.well.pans = pans;
    // 밖에서 들어와 접시의 가운데까지만 온다. 남은 반쪽은 늘 비어 있고 그 자리에 동전을 두어 비킬 쪽을 알린다.
    for (n, (pan, y, side, seconds)) in SAWS.into_iter().enumerate() {
        l.floor_mut().blades.push(blade(v(PANS[pan] + side * 3.2, y, 0.0), v(PANS[pan] + side * 1.3, y, 0.0), seconds, n as f32 * 0.3, TOOTH));
    }
    // 접시를 놓친 사람은 바닥까지 떨어지지 않고 여기서 방울에 싸인다. 가운데의 것은 `step`이 접시를 따라 옮긴다.
    l.floor_mut().clock.well.net = l.floor_mut().nets.len();
    for (x, top) in [([22.0, 38.0], -SLACK), ([5.0, 22.0], 41.0), ([38.0, 55.0], 41.0)] {
        l.net(x.map(|x| west + x), [-5.0, 5.0], top);
    }
    hook(l, v(18.0, 54.2, 0.0));
    hook(l, v(42.0, 54.2, 0.0));

    chaser(l, v(43.5, 1.4, 0.0));
    l.add_enemy(EnemyKind::Spiky, v(50.0, 3.6, 0.0), Vec3::Z);
    camps(l, SHAFT, &[(3.0, 0.0, 2.0), (17.0, NICHE, 2.0), (13.5, TOP, 2.0)]);
    coins(l, SHAFT, &[(13.0, 0.9, 0.0, 3), (45.0, 3.0, 0.0, 2), (46.0, NICHE + 0.9, 0.0, 3), (15.0, 35.4, 0.0, 2), (44.0, 35.4, 0.0, 2), (46.0, 50.9, 0.0, 3)]);
    coins(l, SHAFT, &SAWS.map(|(pan, y, side, _)| (PANS[pan] - side * 1.4, y + 0.4, 0.0, 1)));
    fruits(l, SHAFT, &[(52.0, 3.4, 0.0, false), (50.0, NICHE, 0.0, false), (52.5, TOP, 0.0, true)]);
    sign(l, Lesson::Wind, v(15.0, 4.6, -4.2));
    sign(l, Lesson::Hook, v(13.0, TOP + 4.6, -4.2));
    // 목 밑에 멎은 접시에 가리지 않도록 벽감과 맞은편 단 위에 건다. 저마다 제 접시 쪽에서 치는 법을 읽고, 혼자면 반대쪽에서 거는 법을 읽는다.
    for (lesson, player, x) in [(Lesson::Strike, 1, 17.0), (Lesson::Strike, 0, 43.0), (Lesson::Latch, 0, 17.0), (Lesson::Latch, 1, 43.0)] {
        l.signs.push(Sign { lesson, player, pos: v(x, NICHE + 2.1, -4.2), across: Vec3::X });
    }

    // 둘이 늘 가까이 있으므로 한 화면에 담는다. 그래야 내 태엽에 짝이 오르는 것이 보인다. 혼자면 그 거리에서 따라간다.
    let view = View::Side { dir: Vec3::NEG_Z, at: Vec3::ZERO, shot: Shot { back: 13.5, up: 2.8, aim: 1.9, ..SECTION } };
    l.both(v(-1.0, -20.0, -30.0), v(61.0, 60.0, 30.0), view);
    // 목이 뚫리면 두 접시 사이의 정면에서 다가가며, 쏟아지는 모래와 그 밑의 두 사람을 함께 비춘다.
    l.beat(PLUG, 75, View::track([v(30.0, 23.0, 20.0), v(30.0, 24.5, 17.5)], [v(30.0, 22.0, 0.0), v(30.0, 23.0, 0.0)]));
    // 한결같은 빠르기로 꼭대기의 바퀴에서 문 앞까지 내려오며 두 접시의 길을 다 비춘다. 옆으로 흐르면 유리 밖의 빈 어둠이 화면을 채운다.
    l.floor_mut().reveals.push((SHAFT, View::track([v(29.0, 48.0, 34.0), v(25.0, 9.0, 30.0)], [v(29.0, 48.0, 0.0), v(25.0, 9.0, 0.0)])));
}

/// 접시의 윗면이 `y`일 때의 값.
const fn value(y: f32) -> f32 {
    (y - REST) / TRAVEL
}

/// 두 접시가 더 오르지 못하는 높이. 구슬을 얻기 전에는 벽감에서, 목이 뚫리기 전에는 그 밑에서 멈춤쇠에 걸린다.
pub fn stop(w: &World) -> f32 {
    if !w.can(Skill::Hook) { NICHE } else if !w.level.group_on(PLUG, w.tick) { UNDER } else { REST + TRAVEL }
}

/// `n`번 접시에 탈 사람. 둘이 서로 바꿔 탔으면 탄 대로다. 혼자 오르던 접시에 짝이 돌아와도 자리를 바꾸러 건너뛸 일이 없다.
pub fn rider(w: &World, n: usize) -> usize {
    let on = |k: usize| w.aboard(0, k) || w.aboard(1, 1 - k);
    if w.solo() { usize::from(w.players[0].is_none()) } else if on(0) && !on(1) { n } else { 1 - n }
}

impl World {
    /// 두 접시의 윗면 높이.
    pub fn pans(&self) -> [f32; 2] {
        self.level.floor.as_ref().map_or([REST; 2], |f| f.clock.well.pans.map(|n| REST + TRAVEL * f.sets[n].value))
    }

    /// `i`가 `n`번 접시에 탔는지. 그 위에서 뛰는 동안에도 탄 것이다.
    pub fn aboard(&self, n: usize, i: usize) -> bool {
        let top = at(SHAFT, PANS[n], self.pans()[n], 0.0);
        self.players[i].as_ref().filter(|p| p.active()).map(|p| p.pos - top).is_some_and(|off| off.x.abs() < PAN.x + RADIUS && off.z.abs() < PAN.z + RADIUS && (0.0..5.0).contains(&off.y))
    }

    /// `n`번 접시가 지금 오를 수 있는 가장 높은 자리. 다른 접시보다 `LEAD` 위에서 멈춤쇠에 걸린다.
    pub fn most(&self, n: usize) -> f32 {
        stop(self).min(self.pans()[1 - n] + LEAD)
    }

    /// `n`번 접시의 윗면을 `y`로 옮긴다. 누가 끼면 그대로 있다.
    fn hoist(&mut self, n: usize, y: f32) -> bool {
        let set = self.level.floor_mut().clock.well.pans[n];
        self.turn(set, value(y))
    }
}

pub(super) fn step(w: &mut World) {
    let here = w.room() == Some(SHAFT);
    let v = |x, y, z| at(SHAFT, x, y, z);
    let hands = arbor::hands(w, [v(0.0, -2.0, -6.0), v(60.0, 60.0, 6.0)]);
    let solo = w.solo();
    let well = &mut w.level.floor_mut().clock.well;
    let taut = well.arbor.taut;
    let turn = well.arbor.read(hands, solo, HOIST);
    let cocked = well.arbor.taut == COCKED && taut < COCKED;
    well.hauls = None;
    if !here {
        return;
    }
    let (was, end) = (w.pans(), stop(w));
    let pan = |n: usize, y: f32| v(PANS[n], y, 0.0);
    if cocked {
        w.notify(Event::Cue(1), hammer(w));
    }
    let on: [[bool; 2]; 2] = std::array::from_fn(|n| std::array::from_fn(|i| w.aboard(n, i)));
    let pace = TRAVEL / HOIST as f32;
    match turn {
        Turn::By(by) => {
            let own = usize::from(by < 0.0);
            // 혼자면 두 태엽이 다 제 것이라, 어느 것이든 딛고 선 접시를 올린다.
            let n = (0..2).find(|&n| if solo { on[n] != [false; 2] } else { rider(w, n) == 1 - own }).unwrap_or(own);
            let most = w.most(n);
            // 멈춤쇠보다 높이 있던 접시도 끌어내리지는 않는다.
            let goal = (was[n] + pace).min(most.max(was[n]));
            // 한 접시에 둘이 타면 짝이 없어도 되므로 접시가 버틴다. 빈 접시도 오르지 않으니, 헛도는 태엽은 늘 소리로 답한다.
            let seated = std::array::from_fn(|i| i == rider(w, n));
            if on[n] == seated {
                if goal != was[n] && w.hoist(n, goal) {
                    w.level.floor_mut().clock.well.hauls = Some(n);
                    if w.tick.is_multiple_of(12) {
                        w.notify(Event::Cue(0), pan(n, goal));
                    }
                    if goal == most {
                        w.notify(Event::Cue(2), pan(n, goal));
                    }
                }
            } else if w.tick.is_multiple_of(30) {
                w.notify(Event::Cue(6), pan(n, was[n]));
            }
        }
        Turn::Strike => strike(w),
        Turn::Still => {}
    }
    // 짝을 올리는 동안에만 제 접시의 톱니가 달린다. 혼자면 건너뛸 접시를 막지 않게 쉰다.
    for n in 0..2 {
        let runs = !solo && w.level.floor_mut().clock.well.hauls == Some(1 - n);
        let foot = w.players[rider(w, n)].as_ref().map_or(0.0, |p| p.pos.x - pan(n, 0.0).x);
        let cog = &mut w.level.floor_mut().clock.well.cogs[n];
        if cog.up == 0.0 {
            (cog.ran, cog.side) = (0, if foot > 0.0 { -1.0 } else { 1.0 });
        }
        cog.ran += u32::from(runs && cog.up == 1.0);
        let sharp = runs && cog.up == 1.0;
        cog.up = (cog.up + if runs { 1.0 / SPROUT } else { -4.0 / SPROUT }).clamp(0.0, 1.0);
        let spot = pan(n, w.pans()[n] + 0.1) + Vec3::X * w.level.floor_mut().clock.well.cogs[n].x(0.0);
        for i in 0..2 {
            if sharp && on[n][i] && w.players[i].as_ref().is_some_and(|p| p.pos.distance(spot) < HOOP + RADIUS) {
                w.hurt(i, spot);
            }
        }
    }
    // 빈 접시는 탈 사람이 선 높이로 돌아온다. 일찍 내리거나 떨어져도 부를 일이 없고 짝도 갇히지 않는다.
    // 혼자 다른 접시에 섰으면 건너뛸 수 있는 데서 기다린다. 그래야 짝이 막 떠난 뒤에도 멈춤쇠에 갇히지 않는다.
    for n in (0..2).filter(|&n| on[n] == [false; 2]) {
        let Some(feet) = w.players[rider(w, n)].as_ref().filter(|p| p.active() && p.ground.is_some()).map(|p| p.pos.y - RADIUS) else { continue };
        // 바닥의 모래 언덕은 바닥으로 친다. 짝의 접시에 섰으면 옮겨 탈 수 있게 나란히 선다.
        let goal = if on[1 - n][rider(w, n)] { if solo { was[n].clamp(was[1 - n] - LEAD, was[1 - n] + LEAD) } else { was[1 - n] } } else if feet < 4.0 { REST } else { feet.min(end) };
        w.hoist(n, was[n] + (goal - was[n]).clamp(-pace * 2.0, pace * 2.0));
    }
    let (high, net) = (w.pans().into_iter().fold(REST, f32::max), w.level.floor_mut().clock.well.net);
    w.level.floor_mut().nets[net].top = high - LEAD - SLACK;
    // 접시를 놓친 사람은 방울에 싸여 타고 있던 접시로 돌아온다. 그래야 짝이 위에서 오래 기다리지 않는다. 짝이 거기 탔으면 다른 접시다.
    for i in 0..2 {
        let Some(p) = &w.players[i] else { continue };
        let landed = p.active() && p.ground.is_some();
        let seat = &mut w.level.floor_mut().clock.well.seats[i];
        *seat = (0..2).find(|&n| on[n][i]).or(seat.filter(|_| !landed));
        if let Some(n) = *seat {
            let n = if on[n][1 - i] { 1 - n } else { n };
            let spot = pan(n, w.pans()[n] + RADIUS);
            w.players[i].iter_mut().for_each(|p| p.safe = spot);
        }
    }
}

/// 망치가 걸린 자리. 두 접시가 목 밑에 있으면 막은 것을, 꼭대기에 오른 다음에는 종을 겨눈다.
fn hammer(w: &World) -> Vec3 {
    if w.players.iter().flatten().any(|p| p.pos.y > TOP - 1.0) { at(SHAFT, 21.2, TOP + 4.0, -3.2) } else { at(SHAFT, MIDDLE, PLUG_AT, 0.0) }
}

fn strike(w: &mut World) {
    let spot = hammer(w);
    let tick = w.tick;
    w.level.floor_mut().clock.well.struck = tick;
    let on = |w: &World, group| w.level.group_on(group, w.tick);
    let up = |y: f32| w.players.iter().flatten().filter(|p| p.active()).all(|p| p.pos.y > y);
    let group = if !on(w, PLUG) && w.can(Skill::Hook) && up(UNDER) {
        PLUG
    } else if !on(w, CHIME) && up(TOP - 0.5) {
        CHIME
    } else {
        return w.notify(Event::Cue(3), spot);
    };
    w.level.switches.iter_mut().filter(|s| s.group == group).for_each(|s| s.on_until = u32::MAX);
    w.notify(Event::Cue(if group == PLUG { 4 } else { 5 }), spot);
}

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;
    use crate::castle::Place;
    use crate::rpg::Ware;
    use crate::Input;

    fn world(who: &[usize]) -> World {
        let mut w = World::new(Level::of(Place::Clock));
        assert!(w.start_in(SHAFT));
        // 확인용 시작은 층의 능력을 다 배운 것으로 치므로, 이 방에서 배울 것은 돌려놓는다.
        w.party.skills.retain(|s| *s != Skill::Hook);
        who.iter().for_each(|&i| w.join(i));
        w
    }

    fn feet(w: &World, i: usize) -> Vec3 {
        w.players[i].as_ref().unwrap().pos - Vec3::new(super::super::SPANS[SHAFT][0], RADIUS, 0.0)
    }

    fn put(w: &mut World, i: usize, x: f32, y: f32) {
        w.players[i].as_mut().unwrap().seat(at(SHAFT, x, y + RADIUS, 0.0), Vec3::X);
    }

    fn open(w: &mut World, groups: &[usize]) {
        w.level.switches.iter_mut().filter(|s| groups.contains(&s.group)).for_each(|s| s.on_until = u32::MAX);
        w.party.skills.push(Skill::Hook);
        // 열리는 것을 비추는 동안에는 규칙이 멎는다.
        (0..300).for_each(|_| w.step([Input::IDLE; 2]));
    }

    /// 두 접시를 `y`에 놓는다.
    fn raise(w: &mut World, y: [f32; 2]) {
        let was = w.pans();
        for k in 0..=200 {
            w.settle_sets();
            (0..2).for_each(|n| assert!(w.hoist(n, was[n] + (y[n] - was[n]) * k as f32 / 200.0)));
        }
    }

    /// 방을 나갈 때까지 자동으로 푼다. `flip`은 (누가, 나가는 틱, 돌아오는 틱)이다. 걸린 틱과, 한 사람이 아무 버튼도 누르지 않은 가장 긴 틱과, 저마다 태엽만 쥐고 있거나 손을 놓은 비율과, 다친 횟수를 준다.
    fn solve(w: &mut World, flip: Option<(usize, u32, u32)>, note: &str) -> (u32, u32, [f32; 2], usize) {
        let mut hits = 0;
        let (start, mut idle, mut most, mut still) = (w.tick, [0; 2], 0, [0; 2]);
        while w.room() == Some(SHAFT) {
            let now = w.tick - start;
            assert!(now < 90 * 60, "{note}: 접시 {:?} {:?}", w.pans(), (0..2).filter(|&i| w.players[i].is_some()).map(|i| feet(w, i)).collect::<Vec<_>>());
            if let Some((i, out, back)) = flip {
                if now == out { w.leave(i) }
                if now == back { w.join(i) }
            }
            let inputs = [w.bot(0), w.bot(1)];
            let hp = [0, 1].map(|i| w.heroes[i].hp);
            w.step(inputs);
            hits += (0..2).filter(|&i| w.heroes[i].hp < hp[i] - 1.0).count();
            for i in (0..2).filter(|&i| w.players[i].is_some()) {
                let p = w.players[i].as_ref().unwrap();
                let moves = inputs[i].stick.length() > 0.2 || inputs[i].jump || inputs[i].attack || inputs[i].special || p.speed() > 1.0 || p.hook.is_some();
                still[i] += u32::from(!moves);
                idle[i] = if moves || inputs[i].spell || !p.active() || w.paused() { 0 } else { idle[i] + 1 };
                most = most.max(idle[i]);
            }
        }
        let ticks = w.tick - start;
        (ticks, most, still.map(|n| n as f32 / ticks as f32), hits)
    }

    #[test]
    fn every_team_climbs_the_well_without_a_long_wait() {
        for who in [&[0][..], &[1], &[0, 1]] {
            let mut w = world(who);
            let (ticks, idle, still, hits) = solve(&mut w, None, &format!("{who:?}"));
            println!("{who:?} {:.1}초, 한 사람이 가장 오래 손 놓은 {:.1}초, 움직이지 않은 비율 {still:.2?}, 다침 {hits}, 추락 {}", ticks as f32 / 60.0, idle as f32 / 60.0, w.falls);
            // 둘이면 톱날과 톱니를 다 피할 자리가 있다. 혼자 건너뛸 때는 때를 한 번쯤 놓칠 수 있다.
            assert!(hits <= usize::from(who.len() == 1) && idle < 3 * 60 && still.iter().all(|s| *s < 0.6) && w.falls == 0 && w.faints == 0, "{who:?} {idle} {still:?} {}", w.falls);
        }
    }

    /// 언제 한 사람이 나갔다 돌아와도 남은 사람은 혼자서, 돌아온 다음에는 둘이서 끝까지 간다.
    #[test]
    fn leaving_and_coming_back_never_strands_anyone() {
        for i in 0..2 {
            for out in (60..1800).step_by(60) {
                for back in [out + 90, out + 420, u32::MAX] {
                    let note = format!("{i} {out} {back}");
                    let mut w = world(&[0, 1]);
                    let (ticks, idle, ..) = solve(&mut w, Some((i, out, back)), &note);
                    assert!(idle < 5 * 60 && ticks < 60 * 60, "{note}: {ticks} {idle}");
                }
            }
        }
    }

    /// 혼자 남았을 때 두 접시가 어느 높이로 어긋나 있어도, 어느 접시에서든 꼭대기까지 간다.
    #[test]
    fn a_lone_climber_goes_on_from_any_height() {
        for (i, n) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
            for (part, gap) in (1..=20).flat_map(|p| [-LEAD, -2.0, 0.0, 3.0, LEAD].map(|g| (p, g))) {
                let high = REST + TRAVEL * part as f32 / 20.0;
                let mut w = world(&[i]);
                open(&mut w, &[HOOK, PLUG]);
                let mut pans = [high; 2];
                pans[1 - n] = (high + gap).clamp(REST, REST + TRAVEL);
                raise(&mut w, pans);
                put(&mut w, i, PANS[n], high);
                let (ticks, idle, ..) = solve(&mut w, None, &format!("{i} {n} {pans:?}"));
                assert!(idle < 5 * 60 && ticks < 60 * 60, "{i} {n} {pans:?}: {ticks} {idle}");
            }
        }
    }

    /// 배울 수 있는 것을 다 쓰고 용수철 장화까지 신어도, 망치로 뚫기 전에는 목 위로 가지 못한다.
    #[test]
    fn no_skill_slips_past_the_plug() {
        let mut highest = [0.0f32; 2];
        for i in 0..2 {
            // 바닥, 벽감, 멎은 접시 위에서 이리저리 뛰고 걸고 난다. 버튼은 씨앗으로 정한다.
            for (seed, start) in (0..40u32).flat_map(|s| [(26.5, 20.3), (18.0, NICHE), (45.0, 3.0)].map(|a| (s, a))) {
                let mut w = world(&[i]);
                open(&mut w, &[HOOK]);
                w.party.skills = vec![Skill::WallKick, Skill::DoubleJump, Skill::Beast, Skill::Pound, Skill::Hook, Skill::Dash, Skill::Wind, Skill::Water, Skill::Earth, Skill::Fire];
                w.party.wares.push(Ware::Boots);
                w.level.enemies.clear();
                raise(&mut w, [UNDER; 2]);
                put(&mut w, i, start.0, start.1);
                let mut dice = seed.wrapping_mul(0x9e37_79b9) | 1;
                let mut input = Input::IDLE;
                for t in 0..900 {
                    if t % 7 == 0 {
                        dice ^= dice << 13;
                        dice ^= dice >> 17;
                        dice ^= dice << 5;
                        let bit = |n: u32| dice >> n & 1 == 1;
                        input = Input { stick: Vec2::new([-1.0, 1.0, -0.4, 0.4][(dice >> 8 & 3) as usize], 0.0), jump: bit(0) || bit(1), special: bit(2) && bit(3), dash: bit(4) && bit(5), attack: bit(6), roll: bit(7) && bit(12), ..Input::IDLE };
                    }
                    let mut inputs = [Input::IDLE; 2];
                    inputs[i] = input;
                    w.step(inputs);
                    let y = feet(&w, i).y;
                    highest[i] = highest[i].max(y);
                    assert!(y < PLUG_AT, "{i} {seed} {start:?} {t} {}", feet(&w, i));
                }
            }
        }
        // 막은 것에 닿을 만큼은 뛰었다.
        assert!(highest.iter().all(|y| *y > UNDER + 1.0), "{highest:?}");
    }

    const SPELL: Input = Input { spell: true, ..Input::IDLE };

    /// 둘이면 제 태엽으로 저를 올리지 못하고, 한 접시는 둘을 들지 못하고, 어느 접시에 탔든 짝보다 `LEAD`만큼만 앞선다. 혼자면 어느 접시에 섰든 제 태엽이 올리되, 멈춤쇠는 그대로다.
    #[test]
    fn each_key_lifts_only_the_partner() {
        let climbed = |who: &[usize], seats: [Option<usize>; 2], key: usize| {
            let mut w = world(who);
            open(&mut w, &[HOOK, PLUG]);
            w.level.floor_mut().blades.clear();
            for i in 0..2 {
                if let Some(n) = seats[i] { put(&mut w, i, PANS[n] + i as f32 - 0.5, REST) }
            }
            for _ in 0..HOIST * 2 {
                let mut inputs = [Input::IDLE; 2];
                inputs[key] = SPELL;
                w.step(inputs);
            }
            w.pans()
        };
        for i in 0..2 {
            let seat = |n: usize| { let mut s = [None; 2]; s[i] = Some(n); s };
            // 저 혼자 탔거나 둘이 함께 탔다.
            for n in 0..2 {
                assert_eq!(climbed(&[0, 1], seat(n), i), [REST; 2], "{i} {n}");
                assert_eq!(climbed(&[0, 1], [Some(n); 2], i), [REST; 2], "{i} {n}");
            }
            let lifted = |seats| climbed(&[0, 1], seats, i)[seats[1 - i].unwrap()];
            let mut mate = [None; 2];
            mate[1 - i] = Some(i);
            for seats in [mate, [Some(1), Some(0)], [Some(0), Some(1)]] {
                assert!((lifted(seats) - REST - LEAD).abs() < 0.01, "{i} {seats:?}");
            }
            for n in 0..2 {
                let mut w = world(&[i]);
                open(&mut w, &[HOOK, PLUG]);
                w.level.floor_mut().blades.clear();
                put(&mut w, i, PANS[n], REST);
                let mut inputs = [Input::IDLE; 2];
                inputs[i] = SPELL;
                (0..HOIST * 2).for_each(|_| w.step(inputs));
                assert!((w.pans()[n] - REST - LEAD).abs() < 0.01 && w.pans()[1 - n] == REST, "{i} {n} {:?}", w.pans());
            }
        }
    }

    /// 빈 접시는 어디서든 탈 사람이 선 높이로 돌아오고, 밑에 사람이 있으면 누르지 않는다. 접시는 벌이라 얼리기가 겨누지 못한다.
    #[test]
    fn an_empty_pan_comes_back_and_frost_cannot_hold_it() {
        for (i, spot) in (0..2).flat_map(|i| [(17.0, 0.0), (17.0, NICHE), (45.0, NICHE), (14.0, 33.2), (14.0, TOP)].map(|s| (i, s))) {
            for solo in [false, true] {
                let mut w = world(if solo { &[0, 1][i..=i] } else { &[0, 1] });
                open(&mut w, &[HOOK, PLUG]);
                w.level.enemies.clear();
                raise(&mut w, [20.0, 26.0]);
                put(&mut w, i, spot.0, spot.1);
                (0..400).for_each(|_| w.step([Input::IDLE; 2]));
                let pan = w.pans()[if solo { i } else { 1 - i }];
                let want = spot.1.clamp(REST, REST + TRAVEL);
                assert!((pan - want).abs() < 0.9, "{i} {solo} {spot:?} {pan}");
            }
        }
        let mut w = world(&[0]);
        open(&mut w, &[HOOK, PLUG]);
        raise(&mut w, [20.0, 20.0]);
        put(&mut w, 0, PANS[0], 0.0);
        (0..400).for_each(|_| w.step([Input::IDLE; 2]));
        assert!(feet(&w, 0).y > -0.1 && w.players[0].as_ref().unwrap().active() && w.pans()[1] == REST);
        let floor = w.level.floor.as_ref().unwrap();
        let blocks: Vec<usize> = floor.sets.iter().flat_map(|s| &s.blocks).map(|b| b.0).collect();
        assert!(floor.movers.iter().all(|m| !blocks.contains(&m.block)) && !floor.casts.contains(&SHAFT));
    }

    /// 톱날마다 막지 않는 반쪽에 서면 언제 지나도 다치지 않고, 막는 쪽에 그대로 있으면 다친다.
    #[test]
    fn every_tooth_leaves_half_of_the_pan_free() {
        for (pan, y, side, _) in SAWS {
            let hurt = |x: f32| (0..240).step_by(4).filter(|wait| {
                let mut w = world(&[pan]);
                open(&mut w, &[HOOK, PLUG]);
                w.level.enemies.clear();
                // 그 톱날만 본다.
                w.level.floor_mut().blades.retain(|b| b.from.y == y && (b.to.x - at(SHAFT, PANS[pan] + side * 1.3, 0.0, 0.0).x).abs() < 0.1);
                assert_eq!(w.level.floor_mut().blades.len(), 1);
                raise(&mut w, [(y - 3.0).max(REST); 2]);
                put(&mut w, pan, PANS[pan] + x, (y - 3.0).max(REST) + 0.05);
                (0..*wait).for_each(|_| w.step([Input::IDLE; 2]));
                let mut hit = false;
                let mut keys = [Input::IDLE; 2];
                keys[pan] = SPELL;
                // 배고픔으로도 조금씩 줄므로 한 번에 크게 준 것만 친다.
                for _ in 0..90 {
                    let hp = w.heroes[pan].hp;
                    w.step(keys);
                    hit |= w.heroes[pan].hp < hp - 1.0;
                }
                assert!(hit || w.pans()[pan] > y + 1.0);
                hit
            }).count();
            assert_eq!(hurt(-side * 1.5), 0, "{pan} {y}");
            assert!(hurt(side * 1.5) > 20, "{pan} {y}");
        }
    }

    /// 짝을 올리는 사람은 제 접시의 톱니를 뛰어넘어야 하고, 가만히 쥐고만 있으면 다친다. 혼자 오를 때는 빈 접시에서만 돈다.
    #[test]
    fn whoever_winds_hops_over_the_cog() {
        for i in 0..2 {
            let run = |hops: bool, solo: bool| {
                let mut w = world(if solo { &[0, 1][i..=i] } else { &[0, 1] });
                open(&mut w, &[HOOK, PLUG]);
                w.level.floor_mut().blades.clear();
                raise(&mut w, [30.0, 30.0]);
                put(&mut w, i, PANS[if solo { i } else { 1 - i }], 30.05);
                if !solo { put(&mut w, 1 - i, PANS[i], 30.05) }
                raise(&mut w, std::array::from_fn(|n| if n == i { 25.5 } else { 30.0 }));
                let mut hits = 0;
                for _ in 0..HOIST * 9 / 46 {
                    let mut inputs = [Input::IDLE; 2];
                    let well = &w.level.floor.as_ref().unwrap().clock.well;
                    let near = (3..14).any(|k| well.cogs[1 - i].up == 1.0 && well.cogs[1 - i].x(k as f32).abs() < HOOP + RADIUS);
                    let p = w.players[i].as_ref().unwrap();
                    inputs[i] = Input { spell: true, jump: hops && !solo && if p.ground.is_some() { near && !p.held.jump } else { p.vel.y > 0.0 }, ..Input::IDLE };
                    let hp = w.heroes[i].hp;
                    w.step(inputs);
                    hits += u32::from(w.heroes[i].hp < hp - 1.0);
                }
                assert!(w.pans()[i] > 33.0, "{i} {hops} {solo} {:?}", w.pans());
                hits
            };
            assert_eq!([run(true, false), run(false, false), run(false, true)], [0, 1, 0], "{i}");
        }
    }

    /// 어느 높이에서 접시를 놓쳐도 타고 있던 접시로 돌아온다. 낮으면 바닥에 내려서고 접시가 따라 내려온다.
    #[test]
    fn whoever_falls_stands_again_nearby() {
        for i in 0..2 {
            for n in 0..2 {
                for part in 1..=23 {
                    let mut w = world(&[i]);
                    open(&mut w, &[HOOK, PLUG]);
                    w.level.floor_mut().blades.clear();
                    let high = REST + TRAVEL * part as f32 / 23.0;
                    raise(&mut w, [high; 2]);
                    put(&mut w, i, PANS[n], high);
                    (0..5).for_each(|_| w.step([Input::IDLE; 2]));
                    // 접시 사이의 틈으로 떨어뜨린다.
                    w.players[i].as_mut().unwrap().pos.x = at(SHAFT, if n == 0 { 23.0 } else { 37.0 }, 0.0, 0.0).x;
                    (0..300).for_each(|_| w.step([Input::IDLE; 2]));
                    (0..300).for_each(|_| w.step([Input::IDLE; 2]));
                    let y = feet(&w, i).y;
                    assert!(w.players[i].as_ref().unwrap().active() && (high - y).abs() < 0.3 || high < 24.0 && (y - w.pans()[i]).abs() < 0.9, "{i} {n} {high} -> {y}");
                }
            }
        }
    }

    /// 여는 화면을 끝까지 보아도 눈이 튀지 않고 사람에게 돌아온다.
    #[test]
    fn the_opening_hands_back_gently() {
        for who in [&[0][..], &[0, 1]] {
            let mut w = World::new(Level::of(Place::Clock));
            assert!(w.start_in(SHAFT));
            who.iter().for_each(|&i| w.join(i));
            let mut seen = 0;
            for _ in 0..1200 {
                let was = w.cameras[0].eye();
                w.step([Input::IDLE; 2]);
                seen += u32::from(w.reveal.is_some());
                let gone = w.cameras[0].eye().distance(was);
                assert!(w.tick < 3 || w.paused() || gone < 2.0, "{who:?} {} {gone}", w.tick);
            }
            assert!(who.len() == 1 || seen > 100, "{seen}");
        }
    }

    /// 꼭대기의 종은 모두 올라와야 문을 연다.
    #[test]
    fn the_chime_waits_for_everyone() {
        let mut w = world(&[0, 1]);
        open(&mut w, &[HOOK, PLUG]);
        put(&mut w, 0, 14.0, TOP);
        put(&mut w, 1, 17.0, 0.0);
        let ring = |w: &mut World| {
            (0..60).for_each(|_| w.step([SPELL; 2]));
            (0..5).for_each(|_| w.step([Input::IDLE; 2]));
            w.level.group_on(CHIME, w.tick)
        };
        assert!(!ring(&mut w));
        put(&mut w, 1, 16.0, TOP);
        assert!(ring(&mut w));
    }
}
