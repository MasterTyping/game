//! 방 4 "장미창 다리"(h 5 → 21). 무너진 본당의 부러진 기둥 셋을 뿌리가 든 돌과 언 빛으로 이어, 동쪽 머리의 꺼진 장미창까지 오른다.
//!
//! 두 사람의 물이 번갈아 다음 발판을 만든다. 물줄기를 먹은 뿌리가 부러진 층계돌을 들어 올리고, 얼린 빛이 셋째 기둥까지 길이 된다. 건너간 사람이 셋째 기둥의 거울을 비틀면 길이 깨지고, 그 빛이 창 한가운데의 빛추로 간다.
//! 빛추의 추가 덧창과 문의 창살을 함께 당긴다. 창이 켜지면 창 앞에 선 두 사람의 그림자가 하나로 겹친다.

use std::sync::LazyLock;

use glam::{Vec2, Vec3};

use super::{IN, LOOP, ROSE, cross, curve, grate, lane, line, lock, rail, stairs, stop, turn};
use crate::camera::{Pose, Shot, View, Way};
use crate::crystal::falls::{breathe, swing};
use crate::crystal::light::{self, Lamp};
use crate::level::{Block, Level, Look};
use crate::rooms::Bot;
use crate::roof::THICK;
use crate::rpg::Event;
use crate::spell::{Mark, Spell};
use crate::{Input, World};

/// 이 방의 장치가 기억하는 것.
#[derive(Clone, Default, Debug)]
pub struct Works {
    /// 장미창이 켜진 뒤로 지난 틱. 켜진 채로 이어 하면 처음부터 아주 크다.
    pub lit: Option<u32>,
    /// 켜진 창 앞에 모두 모인 뒤로 지난 틱. `GATHER`부터 두 그림자가 겹쳐 있다.
    pub joined: Option<u32>,
    /// 뿌리가 물을 머금고 있는지.
    fed: bool,
    /// 켜지는 창을 이미 비추었는지.
    shown: bool,
}

/// 세 기둥의 가운데와 꼭대기, 반지름.
pub const PILLARS: [(Vec3, f32); 3] = [(Vec3::new(60.0, 7.4, 8.0), 5.0), (Vec3::new(74.0, 15.6, -6.0), 4.6), (Vec3::new(92.0, 21.0, 4.0), 5.0)];
/// 첫 기둥을 감는 층계의 반지름과 반폭, 어귀의 높이.
pub const WIND: [f32; 2] = [6.4, 1.6];
pub const FOOT: f32 = 5.0;
/// 뿌리가 든 돌의 너비와 낮고 높은 윗면. 7을 줄이면 두 번 뛰어 오른다.
pub const STONE: [f32; 3] = [3.4, 7.2, 15.4];
/// 두 거울이 기둥의 가운데에서 떨어진 거리. 둘째를 더 안으로 들이면 오르는 빛이 기둥의 옆구리에 막힌다.
const MIRRORS: [f32; 2] = [3.4, 3.9];
/// 장미창이 선 각(셋째 기둥에서, 달의 방위)과 거리, 가운데의 높이, 지름.
pub const WINDOW: [f32; 4] = [51.0, 13.0, 26.5, 9.0];
/// 달이 있는 쪽. `weather`의 `MOON`과 같다.
pub const MOON: Vec3 = Vec3::new(0.52, 0.56, -0.64);
/// 창을 품은 벽의 앞면과 뒷면(셋째 기둥에서 창 쪽으로), 두 끝(왼손이 양수), 꼭대기.
pub const GABLE: [f32; 5] = [12.2, 13.8, -7.4, 11.6, 34.0];
/// 창 앞의 벽 길: 앞 가장자리와 두 끝.
pub const LEDGE: [f32; 3] = [8.8, -3.6, 10.6];
/// 창 앞 다리의 반폭.
pub const BRIDGE: f32 = 1.7;
/// 창 곁의 문: 왼손으로 비킨 거리, 반폭, 높이, 문이 선 깊이, 창살이 선 깊이.
pub const DOOR: [f32; 5] = [8.2, 1.6, 4.2, 13.7, 12.45];
/// 달빛이 드는 창벽이 첫 거울에서 떨어진 거리와, 가운데에서 잰 두 끝, 꼭대기.
const LANCET: f32 = 7.0;
pub const PANEL: [f32; 3] = [-2.4, 3.6, 25.4];
/// 돌리지 않은 첫 거울의 빛이 닿은 벽. 창을 보고 왼손으로 잰다.
const STRAY: f32 = 5.8;
/// 두 그림자가 겹치는 자리. 셋째 기둥에서 창 쪽으로 잰다. 창에 가까운 것이 먼저다.
pub const MARKS: [f32; 2] = [4.6, 3.2];
/// 창이 다 열리기까지, 두 사람이 나란히 모이기까지(길어도), 그림자를 바라보고 선 틱.
pub const OPENING: u32 = 96;
pub const GATHER: u32 = 200;
pub const TOGETHER: u32 = 230;
/// 켜진 뒤 남은 사람의 길이 다시 어는 틱.
const KEEP: u32 = 50;
/// 빛추의 묶음. 덧창과 문의 창살이 여기에 달렸다.
pub const WAKE: usize = 60;

/// `Event::Cue`의 번호: 물을 먹는 뿌리, 시드는 뿌리, 열리는 덧창, 살아나는 조각들.
pub mod cue {
    pub const DRINK: u8 = 40;
    pub const WITHER: u8 = 41;
    pub const SHUTTER: u8 = 42;
    pub const PETALS: u8 = 43;
}

/// `n`번째 기둥의 가운데에서 잰 자리.
pub fn from(n: usize, r: f32, a: f32, y: f32) -> Vec3 {
    let (sin, cos) = a.to_radians().sin_cos();
    PILLARS[n].0.with_y(y) + Vec3::new(r * cos, 0.0, -r * sin)
}

/// 셋째 기둥에서 창 쪽으로 `n`, 창을 보고 왼손으로 `left`만큼 간 자리.
pub fn front(n: f32, left: f32, y: f32) -> Vec3 {
    PILLARS[2].0.with_y(y) + turn(WINDOW[0]) * Vec3::new(n, 0.0, -left)
}

/// 창의 한가운데.
pub fn center() -> Vec3 {
    front(WINDOW[1], 0.0, WINDOW[2])
}

/// `n`번째 기둥에서 다음 기둥으로 가는 쪽.
pub fn onward(n: usize) -> Vec3 {
    (PILLARS[n + 1].0 - PILLARS[n].0).with_y(0.0).normalize()
}

/// 돌의 윗면 가운데. 두 기둥의 가장자리 사이의 한가운데다.
pub fn stone(y: f32) -> Vec3 {
    let gap = PILLARS[0].0.distance(PILLARS[1].0.with_y(PILLARS[0].0.y)) - PILLARS[0].1 - PILLARS[1].1;
    (PILLARS[0].0 + onward(0) * (PILLARS[0].1 + gap / 2.0)).with_y(y)
}

/// 두 거울의 밑동.
pub fn mirrors() -> [Vec3; 2] {
    [PILLARS[1].0 + onward(1) * MIRRORS[0], PILLARS[2].0 - onward(1) * MIRRORS[1]]
}

/// 첫 거울에 달빛을 들이는 창벽에서, 빛이 지나는 자리.
pub fn lancet() -> Vec3 {
    mirrors()[0] + Vec3::Y * light::SKIM + MOON.normalize() * LANCET
}

/// 첫 기둥을 감는 층계. 끝은 기둥의 꼭대기와 높이가 같아, 안쪽으로 질러 가는 사람이 턱에 걸리지 않는다. 끊긴 끝에는 난간이 없고 곧장 뿌리가 든 돌을 본다.
pub static STEPS: LazyLock<Vec<Vec3>> = LazyLock::new(|| {
    let mut road = curve(&[Vec3::new(48.0, FOOT, 18.5), Vec3::new(52.4, 5.25, 18.2), Vec3::new(56.6, 5.75, 16.9), Vec3::new(59.8, 6.15, 15.1), from(0, WIND[0], 292.0, 6.5)], 6);
    let count = 18;
    road.extend((1..=count).map(|k| { let t = k as f32 / count as f32; from(0, WIND[0], 292.0 + 88.0 * t, 6.5 + 0.9 * (t / 0.7).min(1.0)) }));
    road
});

pub static LINES: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| {
    let mut road = STEPS.clone();
    let [_, b, c] = PILLARS.map(|p| p.0);
    road.extend([stone(STONE[1]), stone(STONE[2]), b - onward(0) * 4.0]);
    // 두 거울을 왼쪽으로 비켜 간다.
    let aside = onward(1).cross(Vec3::Y);
    road.extend([b - aside * 1.2, b + onward(1) * 2.6 - aside * 1.6, b + onward(1) * (PILLARS[1].1 - 0.2) - aside * 0.5, c - onward(1) * (PILLARS[2].1 - 0.2) - aside * 0.9]);
    // 문간에서 늦게 꺾는다. 일찍 꺾으면 창벽에 붙은 사람이 벽만 밀고, 문에서 더 비끼면 화면이 문설주에 걸려 튄다.
    road.extend(curve(&[front(0.9, 3.4, c.y), front(2.6, 1.7, c.y), front(4.4, 0.3, c.y), front(6.6, -0.5, c.y), front(8.8, -0.6, c.y), front(10.3, 0.4, c.y), front(10.7, 2.4, c.y), front(10.3, 4.6, c.y), front(10.7, 6.6, c.y), front(11.3, 7.9, c.y), front(12.4, 8.5, c.y), front(DOOR[3], DOOR[0] + 0.4, c.y)], 4));
    vec![line(road)]
});
pub static ROAD: LazyLock<&'static [Vec3]> = LazyLock::new(|| &LINES[0][0]);

/// 셋째 기둥에서 창 앞의 벽 길까지의 다리.
pub fn bridge() -> Vec<Vec3> {
    [4.6, 6.7, LEDGE[0] + 0.1].map(|n| front(n, 0.0, PILLARS[2].0.y)).into()
}

/// 난간들. 규칙과 그림이 함께 쓴다.
pub fn rails() -> Vec<Vec<Vec3>> {
    let y = PILLARS[2].0.y;
    let side = WIND[1] - 0.1;
    let [edge, right, left] = LEDGE;
    let mut all = vec![super::beside(&STEPS, -side), super::beside(&STEPS[..19], side)];
    for s in [-1.0, 1.0] {
        let end = if s < 0.0 { right } else { left };
        let by = s * (BRIDGE - 0.08);
        all.push(vec![front(4.9, by, y), front(edge + 0.12, by, y), front(edge + 0.12, end - s * 0.12, y), front(GABLE[0], end - s * 0.12, y)]);
    }
    all
}

const SHOT: Shot = Shot { back: 8.0, up: 3.8, ..IN };

pub(super) fn enter() -> (Vec3, Vec3) {
    (STEPS[0], (STEPS[3] - STEPS[0]).with_y(0.0).normalize())
}

pub(super) fn out() -> (Vec3, Vec3) {
    (front(DOOR[3], DOOR[0], PILLARS[2].0.y), -(turn(WINDOW[0]) * Vec3::X))
}

pub(crate) fn camps() -> Vec<Vec3> {
    vec![STEPS[3], PILLARS[1].0 - onward(0) * 2.0, front(1.6, 2.6, PILLARS[2].0.y)]
}

pub(crate) fn lanterns() -> Vec<Vec3> {
    vec![Vec3::new(46.9, FOOT, 20.8), from(1, 3.8, 190.0, PILLARS[1].0.y), front(-3.9, -2.4, PILLARS[2].0.y)]
}

pub(crate) fn lamps() -> Vec<Vec3> {
    let top = PILLARS.map(|p| p.0.y);
    vec![super::beside(&STEPS, 1.25)[10], from(0, 4.3, 84.0, top[0]), from(1, 3.9, 95.0, top[1]), front(3.4, -3.3, top[2]), front(11.4, -2.9, top[2]), front(11.5, 10.1, top[2])]
}

/// 창과 나란한 상자. 셋 다 두 끝이다.
fn slab(l: &mut Level, [n0, n1]: [f32; 2], [right, left]: [f32; 2], [low, high]: [f32; 2]) {
    let center = front((n0 + n1) / 2.0, (right + left) / 2.0, (low + high) / 2.0);
    l.blocks.push(Block { center, half: Vec3::new(n1 - n0, high - low, left - right) / 2.0, rot: turn(WINDOW[0]), look: Look::Stage });
}

/// 창을 품은 벽과 그 앞의 길. 창의 자리는 깊이 들어갔고, 문의 자리는 뚫렸다.
fn gable(l: &mut Level) {
    let y = PILLARS[2].0.y;
    let [face, back, right, left, top] = GABLE;
    let half = WINDOW[3] / 2.0 + 0.1;
    let [at, wide, high, _, _] = DOOR;
    slab(l, [WINDOW[1] + 0.35, back], [-half, half], [y - 8.0, top]);
    slab(l, [face, back], [-half, half], [y - 8.0, WINDOW[2] - half]);
    slab(l, [face, back], [-half, half], [WINDOW[2] + half, top]);
    slab(l, [face, back], [right, -half], [y - 8.0, top]);
    slab(l, [face, back], [half, at - wide], [y - 8.0, top]);
    slab(l, [face, back], [at + wide, left], [y - 8.0, top]);
    slab(l, [face, back], [at - wide, at + wide], [y + high, top]);
    slab(l, [LEDGE[0], face + 0.1], [LEDGE[1], LEDGE[2]], [y - THICK, y]);
    slab(l, [face, DOOR[3] + 2.0], [at - wide - 0.2, at + wide + 0.2], [y - THICK, y]);
    // 벽 뒤로 이어진 문간. 짝을 기다리며 뛰는 사람이 벽 너머로 솟지 않는다.
    slab(l, [back, DOOR[3] + 2.6], [at - wide, at + wide], [y + high, y + high + 1.0]);
    for side in [at - wide - 0.4, at + wide] {
        slab(l, [back, DOOR[3] + 2.6], [side, side + 0.4], [y, y + high]);
    }
}

pub(crate) fn level(l: &mut Level) {
    lane(l, &STEPS, WIND[1]);
    let entry = STEPS[0];
    l.wall(Vec3::new(45.0, FOOT - 0.4, entry.z - 2.4), entry + Vec3::new(0.3, 0.0, 2.9), Look::Stage);
    rails().iter().for_each(|road| rail(l, road, 0.9));
    for (top, r) in PILLARS {
        l.disc(top, r, 0.0, top.y + 4.0);
    }
    l.sprout(stone(STONE[1]), STONE[2], Vec2::splat(STONE[0]));
    lane(l, &bridge(), BRIDGE);
    gable(l);
    // 달빛이 드는 창벽. 창살이 막아 넘어가지 못한다.
    let at = lancet();
    let middle = at + turn(WINDOW[0]) * Vec3::new(0.0, 0.0, -(PANEL[0] + PANEL[1]) / 2.0);
    l.blocks.push(Block { center: middle.with_y(PANEL[2] / 2.0), half: Vec3::new(0.5, PANEL[2] / 2.0, (PANEL[1] - PANEL[0]) / 2.0), rot: turn(WINDOW[0]), look: Look::Stage });
    grate(l, WAKE, front(DOOR[4], DOOR[0], PILLARS[2].0.y), WINDOW[0] + 90.0, DOOR[1], DOOR[2]);
    stop(l, out(), 2.2);
    lights(l);
    // 들어서면 꺼진 창을 먼저 보고, 물러나며 거기까지 오르는 세 기둥을 본다.
    // 층계의 첫머리에서는 낮은 눈이 꺼진 창을 올려다본다.
    l.shot(Vec3::new(38.0, FOOT - 2.0, 12.0), Vec3::new(57.5, FOOT + 8.0, 30.0), View::Chase { way: Way::Stairs(&LINES), shot: Shot { back: 8.0, up: 2.0, ahead: 7.0, aim: 2.8, lens: 64.0, ..IN } });
    let far = entry + Vec3::new(-6.0, 5.4, 2.0);
    l.floor_mut().reveals.push((ROSE, View::track([front(-3.0, 1.0, 27.0), far], [center(), entry + Vec3::new(22.0, 7.0, -10.0)])));
    stairs(l, ROSE, &LINES, SHOT);
}

/// 두 거울과 창 한가운데의 빛추. 둘 다 처음에는 엉뚱한 데를 비춘다.
fn lights(l: &mut Level) {
    let [near, far] = mirrors();
    let start = |to: Vec3| to.x.atan2(to.z).to_degrees();
    let base = l.floor_mut().crystal.lamps.len();
    // 첫 빛은 창과 문 사이의 벽에 헛되이 닿아 있다. 들어선 사람의 눈이 그 빛을 따라 창으로 간다.
    let mut first = Lamp::new(lancet(), near, [-180.0, 180.0], start(front(GABLE[0], STRAY, 0.0) - near.with_y(0.0)));
    let end = far + Vec3::Y * light::SKIM;
    // 남은 사람에게 다시 깔아 주는 길(`keep`)이 건너편 거울에서 멎게 한다. 스위치가 없는 번호다.
    (first.rests, first.eyes, first.tilts) = (vec![end], vec![(usize::MAX, end)], true);
    // 둘째 거울의 빛은 창의 오른쪽 벽에 닿아 있다.
    let mut second = Lamp::relay(far, [-180.0, 180.0], start(front(GABLE[0], -6.2, 0.0) - far.with_y(0.0)), base, &[(WAKE, center())]);
    second.keeps = light::DWELL;
    l.floor_mut().crystal.lamps.extend([first, second]);
    lock(l, WAKE, center());
    // 삼발이는 사람만 막는다.
    for foot in [near, far] {
        l.blocks.push(Block { center: foot + Vec3::Y * 0.6, half: Vec3::new(0.35, 0.6, 0.35), rot: turn(WINDOW[0]), look: Look::Barrier });
    }
}

/// `p`가 `n`번째 기둥 위에 있는지.
fn upon(n: usize, p: Vec3) -> bool {
    let (top, r) = PILLARS[n];
    (p - top).with_y(0.0).length() < r + 0.4 && (-0.2..6.5).contains(&(p.y - top.y))
}

/// `p`가 창 쪽으로 얼마나, 왼손으로 얼마나 가 있는지.
pub fn local(p: Vec3) -> [f32; 2] {
    let off = turn(WINDOW[0]).inverse() * (p - PILLARS[2].0);
    [off.x, -off.z]
}

/// `i`가 물을 뿌리면 뿌리가 깨어날 자리에 섰는지. 화면이 누를 버튼을 띄운다.
pub fn thirsty(w: &World, i: usize) -> bool {
    let near = w.players[i].as_ref().is_some_and(|p| p.ground.is_some() && (p.pos - stone(0.0)).with_y(0.0).length() < 7.5);
    near && w.room() == Some(ROSE) && w.own(i, Spell::Jet) && root(w).is_some_and(|s| !s.1) && matches!(w.mark(i, Spell::Jet), Some((_, Mark::Sprout(_))))
}

/// 창이 켜지는 동안 창과, 거울을 쥔 사람을 뒤에서 함께 본다.
fn waking() -> View {
    let y = PILLARS[2].0.y;
    View::Fixed(Pose { lens: 62.0, ..Pose::new(front(-9.6, 3.0, y + 2.4), front(WINDOW[1], 1.2, y + 4.4)) })
}

/// 짝이 아직 둘째 기둥에 있으면, 그 기둥의 뒤 높은 데서 두 기둥의 두 사람과 창을 함께 본다.
fn waking_from_afar() -> View {
    let y = PILLARS[1].0.y;
    View::Fixed(Pose { lens: 58.0, ..Pose::new(PILLARS[1].0.with_y(y + 7.4) + Vec3::new(-9.5, 0.0, 8.5), Vec3::new(88.0, y + 5.6, -3.6)) })
}

/// 켜진 창과, 창을 등지고 한 줄로 선 두 사람과, 이쪽으로 길게 누운 그림자를 낮은 눈으로 본다.
fn shadows() -> View {
    let y = PILLARS[2].0.y;
    let View::Rail { run, eye, look, .. } = View::glide([front(-3.8, -2.6, y + 3.8), front(-3.0, -2.4, y + 4.1)], [front(4.0, -0.4, y + 2.4), front(4.0, -0.4, y + 2.3)]) else { unreachable!() };
    View::Rail { run, eye, look, lens: 66.0 }
}

pub(crate) fn step(w: &mut World) {
    let mut cues = vec![];
    let fed = root(w).is_some_and(|s| s.1);
    if fed != std::mem::replace(&mut w.level.floor_mut().glass.rose.fed, fed) {
        cues.push((if fed { cue::DRINK } else { cue::WITHER }, stone(STONE[1])));
    }
    if w.level.group_on(WAKE, w.tick) {
        // 다 열린 창살은 저장되므로, 창보다 먼저 열려 있으면 이어 하는 것이다.
        let before = w.level.gates.iter().any(|g| g.group == WAKE && g.t >= 1.0);
        let works = &mut w.level.floor_mut().glass.rose;
        let age = works.lit.map_or(if before { u32::MAX / 2 } else { 0 }, |t| t + 1);
        works.lit = Some(age);
        match age {
            0 => cues.push((cue::SHUTTER, center())),
            8 => cues.push((cue::PETALS, center())),
            _ => {}
        }
        if (1..30).contains(&age) && !w.level.floor_mut().glass.rose.shown {
            w.level.floor_mut().glass.rose.shown = w.moment(waking(), 150) || w.moment(waking_from_afar(), 150);
        }
        together(w, age);
    }
    mend(w, &mut cues);
    cues.into_iter().for_each(|(n, at)| w.notify(Event::Cue(n), at));
    // 두 그림자가 겹치기 전에는 문을 지나지 않는다.
    if w.level.floor_mut().glass.rose.joined.is_some_and(|t| t >= GATHER + TOGETHER) {
        cross(w, LOOP);
    }
}

/// 다 쓴 거울은 멎고 남은 사람의 길은 다시 언다. 켜지기 전에 모두 건넜으면 첫 거울이 저절로 둘째를 본다. 아무도 되돌아가 돌릴 수 없다.
fn mend(w: &mut World, cues: &mut Vec<(u8, Vec3)>) {
    let base = light::of(w, ROSE).0;
    let people: Vec<Vec3> = w.players.iter().flatten().filter(|p| p.active()).map(|p| p.pos).collect();
    let lit = w.level.floor_mut().glass.rose.lit;
    let lamps = &mut w.level.floor_mut().crystal.lamps;
    let mut first = lamps[base].clone();
    if let Some(age) = lit {
        lamps[base + 1].arc = [lamps[base + 1].angle; 2];
        if age > KEEP && first.ice.as_ref().is_none_or(|ice| ice.until != u32::MAX) {
            first.keep(&mut w.level, w.tick);
            cues.push((light::cue::FREEZE, first.glass().midpoint(first.end)));
        }
    } else if first.ice.is_none() && people.iter().any(|p| p.y > PILLARS[2].0.y) && !people.iter().any(|p| upon(1, *p)) {
        first.angle = first.toward(first.rests[0]);
    }
    w.level.floor_mut().crystal.lamps[base] = first;
}

/// 켜진 창 쪽으로 모두 나아가면 앞뒤로 나란히 선다. 뒤에 선 사람의 그림자가 앞사람의 그림자에서 이어진다.
fn together(w: &mut World, age: u32) {
    let ready = |p: &crate::Player| { let [n, left] = local(p.pos); p.ground.is_some() && (1.0..DOOR[3] + 1.0).contains(&n) && (LEDGE[1]..LEDGE[2]).contains(&left) };
    let mut who: Vec<(f32, usize)> = (0..2).filter_map(|i| Some((local(w.players[i].as_ref().filter(|p| p.active())?.pos)[0], i))).collect();
    who.sort_by(|a, b| b.0.total_cmp(&a.0));
    let settled = who.iter().zip(MARKS).all(|(&(_, i), n)| w.players[i].as_ref().is_some_and(|p| (front(n, 0.0, 0.0) - p.pos).with_y(0.0).length() < 0.25));
    let joined = match w.level.floor_mut().glass.rose.joined {
        Some(t) if t < GATHER && settled => GATHER,
        Some(t) => t.saturating_add(1),
        None if age > OPENING && !who.is_empty() && w.players.iter().flatten().filter(|p| p.active()).all(ready) => 0,
        None => return,
    };
    w.level.floor_mut().glass.rose.joined = Some(joined);
    if joined >= GATHER + TOGETHER {
        return;
    }
    if joined == GATHER {
        // 난간 밖에 걸리거나 떨어져 방울에 싸여 제자리에 오지 못한 사람도, 화면이 바뀌는 사이에 짝의 앞뒤에 세운다.
        let y = PILLARS[2].0.y + crate::RADIUS;
        who.extend((0..2).filter(|&i| w.players[i].as_ref().is_some_and(|p| !p.active())).map(|i| (0.0, i)));
        for (&(_, i), n) in who.iter().zip(MARKS) {
            if let Some(p) = w.players[i].as_mut().filter(|p| !p.active() || (front(n, 0.0, 0.0) - p.pos).with_y(0.0).length() > 0.25) {
                p.state = crate::State::Active;
                p.seat(front(n, 0.0, y), -(turn(WINDOW[0]) * Vec3::X));
            }
        }
        if !w.calm {
            w.reveal = Some((shadows(), 0, [TOGETHER; 2]));
        }
    }
    for ((_, i), n) in who.into_iter().zip(MARKS) {
        let Some(p) = &mut w.players[i] else { continue };
        // 문간과 난간을 비켜, 벽 길을 따라 다리의 어귀로 돌아 나온다.
        let to = match local(p.pos) {
            [far, left] if left > 5.0 && far > 10.6 => front(10.2, 8.0, 0.0),
            [far, left] if far > 4.6 && left.abs() > 1.2 => front(10.2, 0.0, 0.0),
            _ => front(n, 0.0, 0.0),
        };
        let to = (to - p.pos).with_y(0.0);
        let walk = to.normalize_or_zero() * (to.length() * 8.0).min(9.0);
        (p.vel, p.thrown, p.dash) = (walk.with_y(p.vel.y.min(0.0)), 2, 0);
        p.facing = if to.length() > 0.2 { to.normalize() } else { -(turn(WINDOW[0]) * Vec3::X) };
    }
}

/// 두 사람을 세워 그림자를 비추는 중인지.
pub fn staged(w: &World) -> bool {
    w.level.floor.as_ref().and_then(|f| f.glass.rose.joined).is_some_and(|t| t < GATHER + TOGETHER)
}

/// 돌의 지금 윗면과, 뿌리가 물을 머금고 있는지.
pub fn root(w: &World) -> Option<(f32, bool)> {
    let floor = w.level.floor.as_ref()?;
    let s = floor.sprouts.iter().find(|s| floor.room(s.low) == ROSE)?;
    let b = &w.level.blocks[s.block];
    Some((b.center.y + b.half.y, s.until > w.tick))
}

/// `p`가 돌 위에 섰는지.
fn aboard(p: &crate::Player, high: f32) -> bool {
    (p.pos - stone(0.0)).with_y(0.0).abs().max_element() < STONE[0] / 2.0 + 0.2 && (p.pos.y - crate::RADIUS - high).abs() < 0.4
}

/// 층계의 끊긴 끝. 여기서 돌로 뛴다.
fn brink() -> Vec3 {
    let [.., before, end] = STEPS[..] else { unreachable!() };
    end - (end - before).normalize() * 0.6
}

/// 낮게 내려온 돌에 함께 뛰어 타고, 발밑에 물을 뿌리고, 다 오르면 건너편에 내린다.
fn lift(b: &Bot) -> Option<Input> {
    let (w, i, p) = (b.w, b.i, b.p);
    let (feet, (high, fed)) = (b.feet(), root(w)?);
    let off = (p.pos - stone(0.0)).with_y(0.0);
    let over = PILLARS[1].0 - onward(0) * 2.6;
    let side = onward(0).cross(Vec3::Y) * b.lane;
    let mate = w.players[1 - i].as_ref().filter(|m| m.active());
    if aboard(p, high) {
        let seat = b.walk(stone(0.0) + onward(0) * 0.5 + side * 0.7);
        if high > STONE[2] - 0.1 {
            return Some(Input { jump: b.hop(true), ..b.walk(over) });
        }
        // 짝이 아직 밑에 있으면 함께 탈 때까지 뿌리를 깨우지 않는다.
        if fed || mate.is_some_and(|m| m.pos.y < STONE[2] && !aboard(m, high)) {
            return Some(seat);
        }
        // 물줄기가 없는 사람은 방울을 분다. 여느 방울에도 뿌리가 깨어난다.
        return Some(if w.solo() && i == 1 { Input { other: true, ..seat } } else if i == 0 { Input { spell: true, ..seat } } else if mate.is_some_and(|m| aboard(m, high)) { seat } else { Input { attack: true, ..Input::default() } });
    }
    let edge = brink();
    if feet.y < STONE[1] - 0.4 || off.dot(onward(0)) > 2.4 && feet.y > PILLARS[1].0.y - 1.0 {
        return None;
    }
    if p.ground.is_none() {
        // 뛰어오른 몸은 가던 데로 내린다.
        return Some(Input { jump: b.hop(false), ..b.walk(if feet.y > STONE[2] - 0.8 { over } else { stone(0.0) + side * 0.7 }) });
    }
    // 난간을 따라 온 사람도 기둥 위를 헤매던 사람도 끊긴 끝으로 모인다.
    let far = (p.pos - edge).with_y(0.0).length();
    if far > 1.4 || high > STONE[1] + 0.3 {
        return Some(b.walk(edge + side * 0.6));
    }
    Some(Input { jump: b.hop(true), ..b.walk(stone(0.0) + side * 0.7) })
}

/// 둘째 기둥에서: 1P가 거울을 돌리고 2P가 얼리면 1P가 먼저 건넌다. 혼자면 둘 다 한다.
fn first(b: &Bot) -> Option<Input> {
    let (w, i) = (b.w, b.i);
    let lamp = &light::of(w, ROSE).1[0];
    let lit = b.on(WAKE);
    let ahead = w.players[1 - i].as_ref().is_some_and(|m| m.active() && upon(2, m.pos));
    let below = w.players[1 - i].as_ref().is_some_and(|m| m.active() && m.pos.y < PILLARS[1].0.y);
    let aimed = lamp.faces(lamp.rests[0]);
    let goes = w.solo() || lit || i == 0 && !ahead;
    if let Some(ice) = lamp.ice.as_ref().filter(|_| aimed) {
        return if goes && (lamp.bears(b.p.pos) || ice.until > w.tick + 170) { None } else { Some(Input::default()) };
    }
    if b.p.ground.is_none() {
        return Some(b.walk(PILLARS[1].0));
    }
    let aside = onward(1).cross(Vec3::Y);
    let turner = w.solo() || i == 0 || ahead;
    let stand = lamp.foot - if turner { aside * 1.6 } else { aside * 2.2 + onward(1) * 1.2 };
    if (b.p.pos - stand).with_y(0.0).length() > 0.7 && !(turner && light::within(lamp, b.p.pos)) {
        return Some(b.walk(stand));
    }
    Some(if below || lit || !aimed && !turner { Input::default() } else if !aimed { swing(b, lamp, lamp.rests[0]) } else if w.solo() || i == 1 { breathe(b, lamp) } else { Input::default() })
}

pub(crate) fn bot(w: &World, i: usize) -> Option<Input> {
    let p = w.players[i].as_ref()?;
    let b = Bot::new(w, i, p);
    if staged(w) {
        return Some(Input::default());
    }
    let lamps = light::of(w, ROSE).1;
    if lamps[0].bears(p.pos) && !upon(1, p.pos) {
        return None;
    }
    let [n, left] = local(p.pos);
    if upon(2, p.pos) || n > 2.0 && b.feet().y > PILLARS[2].0.y - 0.5 {
        let mate = w.players[1 - i].as_ref().is_some_and(|m| m.active() && upon(2, m.pos));
        return if b.on(WAKE) {
            if w.level.floor.as_ref()?.glass.rose.joined.is_none() {
                // 창을 보고 다리 앞에 모인다.
                return Some(if (p.pos - front(MARKS[0], b.lane, 0.0)).with_y(0.0).length() < 0.6 { Input::default() } else { b.walk(front(if n > 5.0 { 5.0 } else { MARKS[0] }, b.lane, 0.0)) });
            }
            // 문 앞에 먼저 닿으면 짝을 기다린다.
            (n > DOOR[3] - 1.0).then(Input::default)
        } else if n > 4.6 {
            // 창 앞까지 먼저 갔으면 다리로 되돌아온다.
            Some(b.walk(front(if left.abs() > 1.2 { 10.0 } else { 3.6 }, 0.0, 0.0)))
        } else if !lamps[1].grips[i] && (p.pos - PILLARS[2].0).with_y(0.0).length() > 4.3 {
            // 언 빛의 끝을 딛고는 거울을 잡지 못한다.
            Some(b.walk(front(-0.7, 1.6, 0.0)))
        } else if i == 0 || !mate {
            Some(swing(&b, &lamps[1], center()))
        } else {
            Some(b.walk(front(-1.5, -1.5, 0.0)))
        };
    }
    if upon(1, p.pos) && p.pos.y - PILLARS[1].0.y < 3.5 { first(&b) } else { lift(&b) }
}

/// 앞만 누르는 사람이 여기서 장치를 기다리는지. 뿌리가 든 돌 위, 길이 얼지 않은 둘째 기둥, 창이 꺼진 셋째 기둥과 닫힌 문 앞이다.
#[cfg(test)]
pub(crate) fn waits(w: &World, i: usize) -> bool {
    let Some(p) = &w.players[i] else { return false };
    let off = (p.pos - stone(0.0)).with_y(0.0);
    let stone = off.length() < 5.2 && off.dot(onward(0)) > -2.4 && p.pos.y > PILLARS[0].0.y && p.pos.y - crate::RADIUS < PILLARS[1].0.y - 0.1;
    let lamp = &light::of(w, ROSE).1[0];
    stone || staged(w) || upon(1, p.pos) && lamp.ice.is_none() || (upon(2, p.pos) || local(p.pos)[0] > 2.0 && p.pos.y > PILLARS[2].0.y) && !w.level.group_on(WAKE, w.tick)
}

/// 빛이 얼어야 이어지는 틈인지. 길의 시험이 읽는다.
#[cfg(test)]
pub(crate) fn bare(p: Vec3) -> bool {
    p.x > PILLARS[1].0.x && p.x < PILLARS[2].0.x && [1, 2].iter().all(|&n| (p - PILLARS[n].0).with_y(0.0).length() > PILLARS[n].1 - 0.5)
}

#[cfg(test)]
mod tests {
    use super::super::tests::{ALL, run, wake};
    use super::*;
    use crate::RADIUS;
    use crate::castle::Place;

    fn feet(w: &World, i: usize) -> Vec3 {
        w.players[i].as_ref().unwrap().pos - Vec3::Y * RADIUS
    }

    fn put(w: &mut World, i: usize, at: Vec3, to: Vec3) {
        w.players[i].as_mut().unwrap().seat(at + Vec3::Y * (RADIUS + 0.05), (to - at).with_y(0.0).normalize());
    }

    /// 여러 버릇으로 `to`를 향해 뛰고 난다.
    fn leap(w: &World, i: usize, to: Vec3, way: usize) -> Input {
        let Some(p) = w.players[i].as_ref() else { return Input::IDLE };
        let tap = |every: usize| w.tick as usize % every == 0;
        Input {
            jump: tap([40, 13, 25, 17, 9][way]),
            dash: way > 0 && tap([1, 31, 26, 50, 21][way]),
            special: way == 2 && w.tick % 90 > 25,
            ..Bot::new(w, i, p).walk(to)
        }
    }

    /// 물도 빛도 없이 뛰기만 해서는 다음 기둥에 오르지 못한다. 층계에서도, 기둥의 가장자리 어디서도 그렇다.
    #[test]
    fn no_leap_climbs_a_pillar() {
        std::thread::scope(|all| (0..2).for_each(|n| drop(all.spawn(move || for k in 0..12 {
            for way in 0..5 {
                let (top, r) = PILLARS[n];
                let from = from(n, r - 0.8, k as f32 * 30.0, top.y);
                let to = PILLARS[n + 1].0;
                let mut w = wake(&[0], 7, 0.0);
                put(&mut w, 0, from, to);
                // 돌이 멎어 있게 물을 쓰지 않고, 거울도 만지지 않는다.
                let there = |w: &World| w.players[0].as_ref().is_some_and(|p| p.active() && p.ground.is_some() && p.pos.y > to.y);
                assert!(!run(&mut w, 420, |w, i| leap(w, i, to, way), there), "{n} {k} {way} {}", feet(&w, 0));
            }
        }))));
    }

    /// 층계와 첫 기둥의 어디에서든 앞만 누르면 난간에 걸리지 않고 돌까지 간다.
    #[test]
    fn forward_alone_finds_the_stone() {
        let sides = [-1.3, -0.7, 0.0, 0.7, 1.3];
        let steps = STEPS.windows(2).skip(2).step_by(3).flat_map(|p| { let left = (p[1] - p[0]).with_y(0.0).normalize().cross(Vec3::NEG_Y); sides.map(|by| (p[0] + left * by, p[1] + left * by)) });
        let top = (0..12).flat_map(|k| [1.5, 3.0, 4.2].map(|r| (from(0, r, k as f32 * 30.0, PILLARS[0].0.y), stone(0.0))));
        for (at, to) in steps.chain(top) {
            let mut w = wake(&[0], 7, 0.0);
            w.reveal = None;
            put(&mut w, 0, at, to);
            w.cut_cameras();
            assert!(run(&mut w, 480, super::super::forward, |w| (feet(w, 0) - stone(STONE[1])).with_y(0.0).length() < 2.6), "{at} {}", feet(&w, 0));
            assert_eq!(w.falls, 0, "{at}");
        }
    }

    /// 아무 데로나 흩어졌던 둘도, 한 사람이 오래 서 있던 둘도 다시 돌에 모여 방을 끝낸다.
    #[test]
    fn two_who_scattered_gather_at_the_stone() {
        std::thread::scope(|all| (0..3u32).for_each(|part| drop(all.spawn(move || for seed in (part..15).step_by(3) {
            let mut w = wake(&[0, 1], 7, 0.0);
            // 끝의 셋은 2P가 한동안 멈춰 선다.
            for t in 0..if seed < 12 { 1500 } else { 100 * (seed - 11) + 1500 } {
                let keys = |i: u32| { let n = (seed * 7919 + (t / 14) * 31 + i * 101 + 1).wrapping_mul(1_664_525).wrapping_add(1_013_904_223) >> 13; Input { stick: Vec2::from_angle(n as f32), jump: n & 1 > 0, special: n & 2 > 0, dash: n & 4 > 0, roll: n & 8 > 0, ..Input::IDLE } };
                let now = if seed < 12 { [keys(0), keys(1)] } else { [w.bot(0), if t < 100 * (seed - 11) { w.bot(1) } else { Input::IDLE }] };
                w.step(now);
            }
            assert!(run(&mut w, 60 * 90, |w, i| w.bot(i), |w| w.room() != Some(ROSE)), "{seed} {} {}", feet(&w, 0), feet(&w, 1));
        }))));
    }

    #[test]
    fn water_at_my_own_feet_lifts_the_stone() {
        let mut w = wake(&[0], 7, 0.0);
        w.step([Input::IDLE; 2]);
        // 기둥의 가장자리에서부터 누를 버튼이 뜨고, 물을 머금은 뒤에는 뜨지 않는다.
        put(&mut w, 0, brink(), stone(0.0));
        (0..8).for_each(|_| w.step([Input::IDLE; 2]));
        assert!(thirsty(&w, 0));
        put(&mut w, 0, stone(STONE[1]), PILLARS[1].0);
        (0..8).for_each(|_| w.step([Input::IDLE; 2]));
        assert!(thirsty(&w, 0));
        assert!(root(&w).is_some_and(|(y, fed)| !fed && (y - STONE[1]).abs() < 0.1));
        assert!(run(&mut w, 60 * 4, |_, i| Input { spell: i == 0, ..Input::IDLE }, |w| root(w).unwrap().0 > STONE[2] - 0.1), "{:?} {}", root(&w), feet(&w, 0));
        assert!((feet(&w, 0).y - STONE[2]).abs() < 0.3 && !thirsty(&w, 0));
        // 물이 마르면 도로 내려와 뒤에 온 사람을 기다린다.
        assert!(run(&mut w, 60 * 20, |_, _| Input::IDLE, |w| root(w).unwrap().0 < STONE[1] + 0.1));
    }

    /// 빛이 창에 닿기 전에는 문이 닫혀 있고, 뛰어서도 넘지 못한다.
    #[test]
    fn the_door_waits_for_the_window() {
        for way in 0..5 {
            let mut w = wake(&[0], 9, 0.0);
            put(&mut w, 0, front(10.6, 5.6, PILLARS[2].0.y), out().0);
            assert!(!run(&mut w, 400, |w, i| leap(w, i, out().0, way), |w| w.room() != Some(ROSE)), "{way} {} {:?}", feet(&w, 0), w.level.gates.iter().map(|g| (g.group, g.t)).collect::<Vec<_>>());
        }
    }

    /// 창을 켠 사람이 앞서 있어도, 둘째 기둥에 남은 짝은 다시 언 길로 건너온다.
    #[test]
    fn the_one_left_behind_still_climbs() {
        for behind in 0..2 {
            let mut w = wake(&[0, 1], 8, 0.0);
            put(&mut w, 1 - behind, front(-1.5, 0.0, PILLARS[2].0.y), center());
            put(&mut w, behind, PILLARS[1].0, PILLARS[2].0);
            // 누가 건너갔다면 첫 거울은 이미 둘째를 보고 있다.
            let base = light::of(&w, ROSE).0;
            let first = &mut w.level.floor_mut().crystal.lamps[base];
            first.angle = first.toward(first.rests[0]);
            let done = run(&mut w, 60 * 90, |w, i| if i == behind && !w.level.group_on(WAKE, w.tick) { Input::IDLE } else { w.bot(i) }, |w| w.players.iter().flatten().all(|p| p.pos.y > PILLARS[2].0.y));
            assert!(done, "{behind} {} {}", feet(&w, 0), feet(&w, 1));
            assert_eq!(w.falls, 0);
        }
    }

    /// 창이 켜지자마자 문으로 달려간 사람도 불려 나와, 그림자가 겹친 뒤에야 문을 지난다.
    #[test]
    fn the_door_calls_the_early_one_back() {
        let mut w = wake(&[0, 1], 9, 0.0);
        assert!(run(&mut w, 60 * 60, |w, i| w.bot(i), |w| w.level.group_on(WAKE, w.tick)));
        put(&mut w, 0, front(12.6, 8.2, PILLARS[2].0.y), center());
        assert!(run(&mut w, OPENING + 40 + GATHER, |w, i| if i == 0 { Input::IDLE } else { w.bot(i) }, |w| w.level.floor.as_ref().unwrap().glass.rose.joined == Some(GATHER)), "{:?}", local(feet(&w, 0)));
        assert!(run(&mut w, 60 * 20, |w, i| w.bot(i), |w| w.room() != Some(ROSE)));
        assert_eq!(w.falls, 0);
    }

    /// 난간 밖의 턱에 선 사람도 그림자 앞에서는 짝의 곁에 있고, 창 옆의 벽을 따라 앞만 눌러도 문으로 나간다.
    #[test]
    fn no_one_misses_the_shadow_or_the_door() {
        let y = PILLARS[2].0.y;
        for left in [-3.0, 2.6, 6.0, 10.0] {
            let mut w = wake(&[0, 1], 9, 0.0);
            assert!(run(&mut w, 60 * 60, |w, i| w.bot(i), |w| w.level.group_on(WAKE, w.tick)));
            put(&mut w, 0, front(LEDGE[0], left, y), center());
            assert!(run(&mut w, OPENING + 90 + GATHER, |w, i| if i == 0 { Input::IDLE } else { w.bot(i) }, |w| w.level.floor.as_ref().unwrap().glass.rose.joined == Some(GATHER + 10)));
            let mut spots = [0, 1].map(|i| local(feet(&w, i)));
            spots.sort_by(|a, b| b[0].total_cmp(&a[0]));
            assert!(spots.iter().zip(MARKS).all(|(s, n)| (s[0] - n).abs() < 0.3 && s[1].abs() < 0.3), "{left} {spots:?}");
        }
        for (n, left) in [(11.5, 5.0), (11.6, 0.0), (9.6, 5.0), (9.6, 9.6), (11.4, 9.6)] {
            let mut w = wake(&[0], 9, 0.0);
            assert!(run(&mut w, 60 * 60, |w, i| w.bot(i), |w| w.level.floor.as_ref().unwrap().glass.rose.joined == Some(GATHER + TOGETHER)));
            put(&mut w, 0, front(n, left, y), front(n, left + 1.0, y));
            w.cut_cameras();
            assert!(run(&mut w, 600, super::super::forward, |w| w.room() != Some(ROSE)), "{n} {left} {:?}", local(feet(&w, 0)));
        }
    }

    /// 켜고 떠난 창은 이어 해도 켜져 있고, 문이 열려 있고, 남은 길도 얼어 있다.
    #[test]
    fn a_lit_window_stays_lit() {
        let mut w = wake(&[0], 9, 0.0);
        assert!(run(&mut w, 60 * 60, |w, i| w.bot(i), |w| w.level.gates.iter().any(|g| g.group == WAKE && g.t >= 1.0)));
        w.party.cleared.extend([Place::Roof, Place::Belfry]);
        let mut again = World::new(Level::of(Place::Roof));
        assert!(again.restore(&w.save()));
        again.story = false;
        again.join(0);
        (0..3).for_each(|_| again.step([Input::IDLE; 2]));
        assert!(again.level.floor.as_ref().unwrap().glass.rose.lit.is_some_and(|t| t > 1000));
        assert!(light::of(&again, ROSE).1[0].ice.as_ref().is_some_and(|ice| ice.until == u32::MAX));
        assert!(run(&mut again, 60 * 30, |w, i| w.bot(i), |w| w.room() != Some(ROSE)));
    }

    /// 두 사람은 한 줄로 서서 겹친 뒤에, 난간에 걸리지 않고 곧장 문으로 나간다.
    #[test]
    fn two_shadows_become_one() {
        for players in ALL {
            let mut w = wake(players, 9, 0.0);
            assert!(run(&mut w, 60 * 60, |w, i| w.bot(i), |w| w.level.floor.as_ref().unwrap().glass.rose.joined == Some(GATHER + TOGETHER - 30)), "{players:?}");
            let mut spots: Vec<[f32; 2]> = players.iter().map(|&i| local(feet(&w, i))).collect();
            spots.sort_by(|a, b| b[0].total_cmp(&a[0]));
            for (at, mark) in spots.iter().zip(MARKS) {
                assert!((at[0] - mark).abs() < 0.2 && at[1].abs() < 0.2, "{players:?} {spots:?}");
            }
            assert!(run(&mut w, 60 * 4, |w, i| w.bot(i), |w| w.room() != Some(ROSE)), "{players:?}");
            assert_eq!(w.falls, 0);
        }
    }
}
