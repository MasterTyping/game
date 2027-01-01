//! 방3 "돌 켜는 통"(구역 2, y 14 → 21). 저절로 도는 통에 박힌 이를 밟고 감아 오른다.
//!
//! 통은 오르는 쪽의 반대로 돌며 사람을 되돌린다. 1P의 태엽은 재촉하고 2P의 태엽은 붙들어 세운다. 벽에서 뻗은 쇠 긁개 둘이 이의 윗면을 타고 오르내리며 돌가루를 훑고, 실려 온 사람도 밀어낸다.
//! 둘이 함께 쥐었다 놓으면 되튐에 긁개가 들렸다가 천천히 내려앉는다. 혼자면 쥐면 붙들고, 놓을 때마다 긁개가 들린다.
//! 꼭대기의 문은 돌덩이에 눌려 있다. 모두 앞에 서면 두 메가 열두 박을 치고, 박마다 정이 들어가 돌이 갈라진다.
//! 아무도 이를 타고 있지 않으면 통은 낮은 마루를 다리 앞에 대고 선다. 그래서 언제 와도 올라탈 수 있다.

use std::f32::consts::{PI, TAU};
use std::sync::LazyLock;

use glam::{FloatExt, Vec3};

use super::{DRUM, IN, RADIUS, SHAFT, WALL, between, bridge, cross, deck, leap, line, polar, shell, spot, turn};
use crate::camera::{Shot, View, Way};
use crate::clock::arbor::{self, Arbor, COCKED, Lone, Turn};
use crate::level::{Block, Level, Look, SwitchKind};
use crate::rooms::Bot;
use crate::rpg::Event;
use crate::turn::Motion;
use crate::{Input, World};

/// 통의 반지름과, 밑과 위의 높이.
pub const BARREL: (f32, [f32; 2]) = (7.0, [14.0, 20.8]);
/// 이의 수, 첫 이의 윗면, 하나마다 높아지는 만큼, 돌아가는 각, 두께.
pub const TEETH: usize = 10;
pub const LOW: f32 = 14.6;
pub const RISE: f32 = 0.64;
pub const STEP: f32 = 30.0;
pub const THICK: f32 = 0.5;
/// 이의 안팎 반지름과 각의 반폭.
pub const REACH: [f32; 2] = [6.7, 13.0];
pub const SPREAD: f32 = 12.0;
/// 통이 선 자리에서 첫 이의 각. 그 뒤의 낮은 마루가 다리 앞에 온다.
const START: f32 = 210.0;
/// 첫 이의 뒤로 이어진 낮은 마루의 두 각과 윗면. 각은 첫 이에서 잰다. 마지막 이보다 6.46 낮아, 뒤로 돌아 두 번 뛰어도 마지막 이에 닿지 못한다.
pub const SHELF: [f32; 2] = [-44.0, -6.5];
pub const DECK: f32 = 13.9;
/// 통이 저절로 한 바퀴 도는 틱과, 재촉하면 빨라지는 배수.
pub const LAP: u32 = 1200;
const HURRY: f32 = 2.5;
/// 아무도 타지 않은 통이 다리 앞으로 돌아오는 빠르기. 쓸려 떨어진 사람이 5초 안에 다시 탄다.
const EMPTY: f32 = 4.4;

/// 긁개가 선 각과, 긁개의 안팎 반지름과 키(두 번 뛰어도 넘지 못한다), 이의 윗면에서 띄운 틈, 들려 있는 틱.
pub const COMBS: [f32; 2] = [270.0, 90.0];
pub const RAKE: [f32; 2] = [7.6, 13.1];
pub const TALL: f32 = 6.4;
pub const CLEAR: f32 = 0.15;
pub const FOLDED: u32 = 270;
/// 긁개가 타고 오르내리는 기둥의 반지름과 두 끝의 높이.
pub const MAST: (f32, [f32; 2]) = (13.36, [13.2, 25.6]);
/// 되튄 긁개의 살 끝이 튀어 오르는 데와, 낮은 마루에서 거기까지. 밑에서 두 번 뛰는 사람과 그 등 뒤의 눈보다 높다.
const PEAK: f32 = LOW + RISE * (TEETH - 1) as f32 + 2.6;
const TRAVEL: f32 = PEAK - DECK;
/// 긁개 벌의 값이 `value`일 때 살의 끝.
pub fn tip(value: f32) -> f32 {
    DECK + CLEAR + value * TRAVEL
}

/// 숙소의 마루와, 돌가루를 막느라 그 구멍에 두른 삼베의 반지름과 두 끝의 높이와 두 각. 문 앞만 걷혀 있고, 마지막 이에서 두 번 뛰어도 넘지 못한다.
pub const FLOOR: f32 = 21.0;
pub const CLOTH: (f32, [f32; 2], [f32; 2]) = (13.65, [20.2, 26.8], [22.5, 337.5]);
/// 벽에 붙은 등 자리의 각과 높이.
pub const PERCHES: [[f32; 2]; 5] = [[216.0, 16.4], [250.0, 17.2], [292.0, 17.8], [326.0, 17.8], [128.0, 16.6]];

/// 문을 누르는 돌의 가운데 반지름, 반쪽의 절반 크기, 갈라지며 벌어지는 거리.
pub const STONE: (f32, Vec3, f32) = (19.6, Vec3::new(0.75, 1.0, 0.62), 1.3);
/// 메 둘이 선 `z`의 거리.
pub const MAUL: f32 = 2.75;
/// 두드릴 사람의 차례, 한 박의 틱, 앞뒤로 봐주는 틱, 첫 박까지의 틱.
pub const NOTES: [usize; 12] = [0, 1, 0, 1, 0, 0, 1, 1, 0, 1, 0, 1];
pub const BEAT: u32 = 40;
pub const GRACE: u32 = 10;
pub const READY: u32 = 100;
/// 이만큼 맞히면 갈라지고, 이만큼 해 보았으면 그냥 갈라진다. 혼자면 제 여섯 가운데 넷이고, 쉬는 박을 두드리면 하나씩 깎인다.
pub const ENOUGH: usize = 9;
pub const LONE: usize = 4;
pub const TRIES: u32 = 3;
/// 돌이 갈라졌다. 저장되는 스위치의 묶음이다.
pub const SPLIT: usize = 20;

/// 알림: 통이 이 하나만큼 돎, 긁개가 튀어 오름, 멈춤쇠, 맞힌 메, 빗맞은 메, 돌이 갈라짐, 다시 처음부터, 위에서 나는 나무 소리.
pub const CREAK: u8 = 0;
pub const SPRUNG: u8 = 1;
pub const CLICK: u8 = 2;
pub const HIT: u8 = 3;
pub const MISS: u8 = 4;
pub const CRACK: u8 = 5;
pub const AGAIN: u8 = 6;
pub const ABOVE: u8 = 7;

/// 이 방의 장치가 기억하는 것.
#[derive(Clone, Default, Debug)]
pub struct Works {
    pub arbor: Arbor,
    /// 통과 이의 벌. 통이 간 바퀴의 나머지와, 저절로 도는 빠르기의 몇 배로 돌고 있는지.
    pub set: usize,
    pub turn: f32,
    pub pace: f32,
    /// 긁개 둘의 벌, 들린 정도(0~1), 내려앉기까지 남은 틱.
    pub combs: [usize; 2],
    pub lift: f32,
    pub folded: u32,
    /// 갈라질 돌의 두 쪽과, 갈라진 지 흐른 틱.
    pub halves: [usize; 2],
    /// 문을 막은 내리닫이의 벌.
    pub shutter: usize,
    pub split: u32,
    /// 열두 박이 시작한 지 흐른 틱과, 박마다의 맞고 틀림, 지금까지 해 본 수.
    pub beat: u32,
    pub hits: [Option<bool>; 12],
    pub tries: u32,
    /// 두 메가 마지막으로 친 틱.
    pub struck: [u32; 2],
    /// 짝이 쉬어 한 사람이 시작했다. 짝이 깨어나도 끝까지 친다.
    helped: bool,
    /// 지난 틱에 혼자였는지와, 쥐고 있던 태엽.
    solo: bool,
    held: [bool; 2],
}

fn works(w: &World) -> Option<&Works> {
    w.level.floor.as_ref().map(|f| &f.belfry.drum)
}

/// 통이 `turn`바퀴 돌았을 때 `n`번 이의 각과, 이의 윗면.
pub fn angle(n: usize, turn: f32) -> f32 {
    START + STEP * n as f32 - 360.0 * turn
}
pub fn height(n: usize) -> f32 {
    LOW + RISE * n as f32
}

/// 각 `a`를 지나는 이의 윗면. 이와 이의 틈에서 다음 이의 높이로 오르고, 마지막 이를 지나면 낮은 마루로 내려온다.
pub fn crest(a: f32, turn: f32) -> f32 {
    let x = ((a - START) / STEP + 12.0 * turn).rem_euclid(12.0);
    let last = (TEETH - 1) as f32;
    if x > last + 0.455 {
        // 마루에 탄 사람이 밑으로 새지 않게 마루가 오기 전에 다 내려온다.
        let t = (x - last - 0.455).min(1.0);
        return height(TEETH - 1).lerp(DECK, t * t * (3.0 - 2.0 * t)) + (LOW - DECK) * ((x - 11.455) / 0.09).clamp(0.0, 1.0);
    }
    LOW + RISE * (x.floor() + ((x.fract() - 0.455) / 0.09).clamp(0.0, 1.0)).min(last)
}

/// `p`에 선 사람이 딛고 있는 이. 낮은 마루도 0번이다.
pub fn tooth(turn: f32, p: Vec3) -> Option<usize> {
    let [r, a] = polar(DRUM, p);
    let level = |y: f32| (p.y - RADIUS - y).abs() < 0.2;
    let (n, [from, to]) = if level(DECK) { (0, SHELF) } else { ((0..TEETH).find(|&n| level(height(n)))?, [-SPREAD, SPREAD]) };
    let off = (a - angle(n, turn) + 180.0).rem_euclid(360.0) - 180.0;
    ((REACH[0]..REACH[1] + RADIUS).contains(&r) && (from - 3.0..to + 3.0).contains(&off)).then_some(n)
}

/// `p`에서 오르는 쪽으로 가까이 내려와 있는 긁개가 길을 막는지.
fn barred(works: &Works, p: Vec3) -> bool {
    let [r, a] = polar(DRUM, p);
    let near = |c: f32| (c - a).rem_euclid(360.0).to_radians() * r < 4.4;
    r < SHAFT - 0.3 && p.y > DECK && p.y < FLOOR && works.lift < 0.8 && COMBS.into_iter().any(near)
}

/// 모두 돌 앞에 섰는지. 쉬는 짝을 두고 시작한 박은 한 사람이라도 남아 있으면 이어진다.
pub fn gathered(w: &World) -> bool {
    w.met(at_stone) || works(w).is_some_and(|d| d.helped) && w.players.iter().flatten().any(at_stone)
}
fn at_stone(p: &crate::Player) -> bool {
    p.active() && fore(p.pos)
}
/// 사람마다 제 박을 칠 수 있는지. 돌 앞에 없거나 쉬는 사람의 메는 물레가 친다.
pub fn strikers(w: &World) -> [bool; 2] {
    std::array::from_fn(|i| !w.absent(i) && w.players[i].as_ref().is_some_and(at_stone))
}
fn fore(p: Vec3) -> bool {
    let [r, a] = polar(DRUM, p);
    r > SHAFT - 0.3 && p.y > FLOOR && p.y < FLOOR + 4.0 && between(a, 0.0) < 24.0
}

pub fn open(w: &World) -> bool {
    w.level.group_on(SPLIT, w.tick)
}

/// 지금 두드릴 박과, 그때까지 남은 틱.
pub fn due(tick: u32) -> (usize, i32) {
    let n = ((tick as i32 - READY as i32 + BEAT as i32 / 2).max(0) / BEAT as i32).min(11);
    (n as usize, READY as i32 + n * BEAT as i32 - tick as i32)
}

/// `i`가 태엽을 쥘 때인지. 누가 긁개 앞에 섰거나 제 박이 온다.
pub fn calls(w: &World, i: usize) -> bool {
    let Some(works) = works(w).filter(|_| w.room() == Some(DRUM)) else { return false };
    if gathered(w) {
        return !open(w) && works.beat > 0 && NOTES[due(works.beat).0] == i && w.players[i].as_ref().is_some_and(at_stone);
    }
    w.players.iter().flatten().any(|p| p.active() && barred(works, p.pos))
}

/// 통이 선 자리에서 이를 차례로 밟고 0도의 이에서 문으로 오른다.
pub static LINES: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| {
    let mut road = [(WALL, 180.0, 14.0), (SHAFT + 0.1, 180.0, 14.0), (12.4, 182.0, DECK), (10.4, 190.0, DECK)].map(|(r, a, y)| spot(DRUM, r, a, y)).to_vec();
    road.extend((0..6).map(|n| spot(DRUM, 10.4, angle(n, 0.0), height(n))));
    road.extend([(12.9, FLOOR + 0.2), (SHAFT + 0.8, FLOOR), (WALL, FLOOR)].map(|(r, y)| spot(DRUM, r, 0.0, y)));
    vec![line(road)]
});
pub static ROAD: LazyLock<&'static [Vec3]> = LazyLock::new(|| &LINES[0][0]);

/// 숙소의 마루에 뚫린 구멍 안에서 돈다.
const SHOT: Shot = Shot { back: 7.4, up: 2.6, aim: 1.5, ..IN };
/// 다리에서는 낮게 서서 통의 어깨 너머로 내리는 볕을 올려다본다.
const LOOK_UP: Shot = Shot { up: 2.0, aim: 1.0, ..IN };

/// 3은 M2, 4는 M3의 돌 앞이다.
pub(crate) fn camps() -> Vec<Vec3> {
    vec![spot(DRUM, 14.4, 180.0, 14.0), spot(DRUM, 16.6, 0.0, FLOOR)]
}

pub(crate) fn lanterns() -> Vec<Vec3> {
    vec![spot(DRUM, 20.0, 190.5, 14.0), spot(DRUM, 16.0, 17.0, FLOOR)]
}

pub(crate) fn lamps() -> Vec<Vec3> {
    let doors = [(169.5, 14.0), (-10.5, FLOOR), (10.5, FLOOR)].map(|(a, y)| spot(DRUM, 20.3, a, y));
    doors.into_iter().chain(PERCHES.map(|[a, y]| spot(DRUM, 20.2, a, y))).collect()
}

pub(crate) fn level(l: &mut Level) {
    shell(l, DRUM, &[], |_| 60.0);
    bridge(l, DRUM, 2, SHAFT);
    deck(l, DRUM, [SHAFT, WALL + 0.2], [0.0, 360.0], FLOOR);
    let boxed = |l: &mut Level, center: Vec3, half: Vec3, a: f32, look: Look| {
        l.blocks.push(Block { center, half, rot: turn(a), look });
        l.blocks.len() - 1
    };
    // 숙소의 구멍에 두른 삼베와, 등을 세운 벽의 턱
    let (r, [low, high], [from, to]) = CLOTH;
    for a in (0..((to - from) / 15.0) as u32).map(|k| from + 15.0 * (k as f32 + 0.5)) {
        boxed(l, spot(DRUM, r, a, (low + high) / 2.0), Vec3::new(0.05, (high - low) / 2.0, r * 7.6f32.to_radians().tan()), a, Look::Stage);
    }
    for [a, y] in PERCHES {
        boxed(l, spot(DRUM, 20.2, a, y - 0.15), Vec3::new(1.0, 0.15, 0.8), a, Look::Stage);
    }

    // 통은 상자 여섯을 겹친 열두모 기둥이고, 그 위로 큰 축이 지난다.
    let (radius, [low, high]) = BARREL;
    boxed(l, spot(DRUM, 0.0, 0.0, 24.4), Vec3::new(0.55, 3.6, 0.55), 0.0, Look::Stage);
    let (sin, cos) = 15f32.to_radians().sin_cos();
    let mut drum: Vec<usize> = (0..6).map(|k| boxed(l, spot(DRUM, 0.0, 0.0, (low + high) / 2.0), Vec3::new(radius * cos, (high - low) / 2.0, radius * sin), STEP * k as f32, Look::Stage)).collect();
    // 통의 고깔은 가팔라서 디딜 데가 없다. 화면은 그 위로 지난다.
    for k in 0..6 {
        boxed(l, spot(DRUM, 0.0, 0.0, high + 3.4), Vec3::new(radius * cos, 3.4, radius * sin), STEP * k as f32, Look::Unseen);
    }
    // 이는 부채꼴이라 안쪽부터 세 토막으로 나눈다.
    let wide = (REACH[1] - REACH[0]) / 3.0;
    for (n, k) in (0..TEETH).flat_map(|n| (0..3).map(move |k| (n, k))) {
        let r = REACH[0] + wide * (k as f32 + 0.5);
        drum.push(boxed(l, spot(DRUM, r, angle(n, 0.0), height(n) - THICK / 2.0), Vec3::new(wide / 2.0, THICK / 2.0, r * SPREAD.to_radians().tan()), angle(n, 0.0), Look::Stage));
    }
    for k in 0..3 {
        let half = (SHELF[1] - SHELF[0]) / 6.0;
        let a = START + SHELF[0] + half * (2 * k + 1) as f32;
        let r = (REACH[0] + REACH[1]) / 2.0;
        drum.push(boxed(l, spot(DRUM, r, a, DECK - THICK / 2.0), Vec3::new(r - REACH[0], THICK / 2.0, REACH[1] * half.to_radians().tan()), a, Look::Stage));
    }
    let refuge = spot(DRUM, 16.6, 180.0, 14.0);
    let set = l.turning(&drum, Motion::Turn { at: super::AXIS[DRUM], axis: Vec3::Y, angle: -TAU }, refuge);
    let combs = COMBS.map(|a| {
        let (r, [low, high]) = MAST;
        boxed(l, spot(DRUM, r, a, (low + high) / 2.0), Vec3::new(0.16, (high - low) / 2.0, 0.16), a, Look::Stage);
        // 살 사이로 저편이 보이므로 화면을 가리지 않는다.
        let rake = boxed(l, spot(DRUM, (RAKE[0] + RAKE[1]) / 2.0, a, tip(0.0) + TALL / 2.0), Vec3::new((RAKE[1] - RAKE[0]) / 2.0, TALL / 2.0, 0.14), a, Look::Unseen);
        l.turning(&[rake], Motion::Slide(Vec3::Y * TRAVEL), refuge)
    });

    // 문을 누르는 돌의 두 쪽과 그 양옆의 메 기둥
    let (r, half, part) = STONE;
    let halves = [1.0, -1.0].map(|side| {
        // 기둥은 뒤의 벽에 버팀목으로 물려 있어 그 사이로 지나지 못한다.
        let deep = (WALL - r + 0.16) / 2.0;
        boxed(l, spot(DRUM, WALL - deep, 0.0, FLOOR + 1.6) + Vec3::Z * side * MAUL, Vec3::new(deep, 1.6, 0.16), 0.0, Look::Stage);
        let own = boxed(l, spot(DRUM, r, 0.0, FLOOR + half.y) + Vec3::Z * side * half.z, half, 0.0, Look::Stage);
        l.turning(&[own], Motion::Slide(Vec3::Z * side * part), spot(DRUM, 16.6, 0.0, FLOOR))
    });
    l.switch(SwitchKind::Landing, SPLIT, spot(DRUM, r, 0.0, FLOOR + 2.0));
    let gate = boxed(l, spot(DRUM, 20.6, 0.0, FLOOR + 1.72), Vec3::new(0.1, 1.72, 1.78), 0.0, Look::Stage);
    let shutter = l.turning(&[gate], Motion::Slide(Vec3::Y * 3.45), spot(DRUM, 16.6, 0.0, FLOOR));
    let works = &mut l.floor_mut().belfry.drum;
    (works.set, works.combs, works.halves, works.shutter) = (set, combs, halves, shutter);

    let v = |x: f32, y: f32, z: f32| spot(DRUM, 0.0, 0.0, 0.0) + Vec3::new(x, y, z);
    // 돌 앞에서는 둘이 한 화면으로 돌과 두 메를 본다.
    l.both(v(12.8, 20.5, -6.0), v(22.0, 26.0, 6.0), View::Chase { way: Way::Hub(spot(DRUM, 25.0, 0.0, FLOOR)), shot: Shot { back: 9.0, up: 2.6, ahead: 10.0, aim: 4.1, ..IN } });
    // 숙소의 마루에서는 문을, 다리에서는 통을, 통에서는 이가 감아 오르는 쪽을 본다. 이에서 뛰어도 화면이 돌지 않게 마루의 상자는 이가 닿는 원을 비켜 간다.
    for [x0, z0, x1, z1] in [[13.3, -21.0, 21.0, 21.0], [0.5, -21.0, 13.3, -13.3], [0.5, 13.3, 13.3, 21.0], [9.6, -13.3, 13.3, -9.6], [9.6, 9.6, 13.3, 13.3]] {
        l.shot(v(x0, 19.3, z0), v(x1, 28.4, z1), View::Chase { way: Way::Hub(spot(DRUM, 24.0, 0.0, FLOOR)), shot: SHOT });
    }
    l.shot(v(-24.0, 12.0, -5.0), v(-12.2, 20.9, 5.0), View::Chase { way: Way::Line(Vec3::X), shot: LOOK_UP });
    // 삼베가 걷힌 데 앞에서는 문을 본다. 앞만 눌러도 마루로 건너간다.
    l.shot(v(7.0, 17.2, -4.0), v(13.3, 28.4, 4.0), View::Chase { way: Way::Hub(spot(DRUM, 24.0, 0.0, FLOOR)), shot: SHOT });
    l.shot(v(-32.0, -12.0, -60.0), v(32.0, 90.0, 60.0), View::Chase { way: Way::Round { axis: v(0.0, 0.0, 0.0), turn: -PI / 2.0 }, shot: Shot { back: 6.2, ..SHOT } });

    // 통의 어깨 너머로 문을 보다가, 삼베의 밑으로 빠져 깨어난 사람의 등 뒤로 내려온다.
    let wake = camps()[0] + Vec3::Y * RADIUS;
    let mut play = View::Chase { way: Way::Line(Vec3::X), shot: LOOK_UP }.pose(wake, Vec3::X);
    // 놀이의 눈은 벽에 닿으면 당겨 선다. 여기서도 벽 앞에서 멎는다.
    play.eye.x = play.eye.x.max(super::AXIS[DRUM].x - 20.4);
    l.floor_mut().reveals.push((DRUM, View::Rail { run: [Vec3::ZERO; 2], eye: [spot(DRUM, 9.2, 299.0, 24.6), play.eye], look: [spot(DRUM, 19.0, 0.0, 22.5), play.target], lens: play.lens }));
}

fn tell(w: &mut World, n: u8, at: Vec3) {
    w.notify(Event::Cue(8 * DRUM as u8 + n), at);
}

pub(crate) fn step(w: &mut World) {
    // 돌 앞에서는 한 번 치는 것으로 깨어난다.
    let taps = [0, 1].map(|i| w.players[i].as_ref().is_some_and(|p| at_stone(p) && p.held.spell));
    (0..2).filter(|&i| taps[i]).for_each(|i| w.stays(i));
    let [west, east] = super::SPANS[DRUM];
    let hands = arbor::hands(w, [Vec3::new(west, 0.0, -WALL), Vec3::new(east, 40.0, WALL)]);
    let (solo, wide) = (w.lone(), open(w));
    // 돌이 갈라진 뒤의 태엽은 아직 오르는 사람의 것이다.
    let up = gathered(w) && !wide;
    let was = works(w).expect("방 안이다").turn;
    // 첫 이를 넘어선 사람의 무게에 걸쇠가 풀린다. 낮은 마루에 선 사람은 짝을 기다릴 수 있다.
    let climbs = w.players.iter().flatten().any(|p| p.active() && polar(DRUM, p.pos)[0] < REACH[1] + RADIUS && if p.ground.is_some() { tooth(was, p.pos).is_some_and(|n| n > 0) } else { p.stood > LOW + 0.3 && p.stood < FLOOR - 0.3 });
    let aboard = w.players.iter().flatten().any(|p| p.active() && polar(DRUM, p.pos)[0] < REACH[1] && p.pos.y > DECK && p.stood < FLOOR - 0.3);
    let drum = &mut w.level.floor_mut().belfry.drum;
    let taut = drum.arbor.taut;
    let struck = drum.arbor.read(hands, solo.then_some(Lone { slack: 0.0, cock: true }), LAP) == Turn::Strike && !up;
    let cocked = drum.arbor.taut == COCKED && taut < COCKED && !up;
    drum.folded = if struck { FOLDED } else { drum.folded.saturating_sub(1) };
    let lift = (drum.lift + if drum.folded > 70 { 1.0 / 11.0 } else { -1.0 / 70.0 }).clamp(0.0, 1.0);
    let seated = lift == 0.0 && drum.lift > 0.0;
    drum.lift = lift;
    let goal = match drum.arbor.keys {
        // 돌 앞에서 치는 태엽은 메의 것이다.
        [_, true] if !up => 0.0,
        [true, _] if !up => HURRY,
        _ if climbs => 1.0,
        // 빈 통은 낮은 마루를 다리 앞에 대고 선다.
        _ if was == 0.0 => 0.0,
        _ if aboard => HURRY,
        _ => EMPTY,
    };
    // 무거운 통이라 빠르기가 천천히 바뀐다.
    let ease = if goal == EMPTY { 0.12 } else { 0.06 };
    drum.pace += (goal - drum.pace).clamp(-ease, ease);
    let (set, combs, halves) = (drum.set, drum.combs, drum.halves);
    let by = drum.pace / LAP as f32;
    let full = was + by >= 1.0;
    let now = if full && !climbs { 0.0 } else { (was + by).fract() };
    if now == 0.0 && full {
        drum.pace = 0.0;
        tell(w, CLICK, spot(DRUM, SHAFT, 180.0, 14.0));
    }
    if by > 0.0 && w.turn(set, now) {
        let floor = w.level.floor_mut();
        floor.belfry.drum.turn = now;
        // 한 바퀴를 넘기는 틱에도 그림이 거꾸로 감기지 않는다.
        if full {
            floor.sets[set].was = now - by;
        }
        if (now * 12.0) as usize != (was * 12.0) as usize {
            tell(w, CREAK, spot(DRUM, 9.0, COMBS[0], 17.0));
        }
    } else if by > 0.0 {
        w.level.floor_mut().belfry.drum.pace = 0.0;
    }
    // 긁개는 밑을 지나는 이의 윗면을 타고 오르내린다.
    let turned = works(w).expect("방 안이다").turn;
    for (a, set) in COMBS.into_iter().zip(combs) {
        let top = crest(a, turned);
        let (value, goal) = (w.level.floor_mut().sets[set].value, (top.lerp(PEAK, lift) - DECK) / TRAVEL);
        w.turn(set, value + (goal - value).clamp(-0.5 / TRAVEL, 0.5 / TRAVEL));
    }
    if struck || cocked || seated {
        tell(w, if struck { SPRUNG } else { CLICK }, spot(DRUM, MAST.0, COMBS[0], 18.0));
    }
    // 실려 가다 긁개에 닿은 사람은 가루와 함께 바깥으로 쓸려 떨어진다.
    if by > 0.0 && turned != was {
        for i in 0..2 {
            let swept = |p: &crate::Player| {
                let [r, a] = polar(DRUM, p.pos);
                let near = |(c, set): (f32, usize)| (a - c).rem_euclid(360.0).to_radians() * r < RADIUS + 0.22 && tip(w.level.floor.as_ref().expect("방 안이다").sets[set].value) < p.pos.y + 0.4;
                p.active() && p.ground.is_some() && r < REACH[1] && tooth(turned, p.pos).is_some() && COMBS.into_iter().zip(combs).any(near)
            };
            if w.players[i].as_ref().is_some_and(swept) {
                let middle = spot(DRUM, 0.0, 0.0, 0.0);
                w.knock(i, middle);
            }
        }
    }

    beats(w, hands, up);
    if wide {
        halves.into_iter().for_each(|n| _ = w.turn_to(n, 1.0, 16));
        let drum = &mut w.level.floor_mut().belfry.drum;
        drum.split += 1;
        // 돌이 물고 있던 쇠 혀가 풀리면 내리닫이가 오른다.
        let (shutter, t) = (drum.shutter, (drum.split.saturating_sub(14) as f32 / 44.0).min(1.0));
        // 당목의 분신이 위에서 나무를 두드린다.
        if drum.split == 45 {
            tell(w, ABOVE, spot(DRUM, 12.0, 60.0, 29.0));
        }
        w.turn(shutter, t * t * (3.0 - 2.0 * t));
        cross(w, DRUM);
    }
}

/// 맞힌 박의 수에서, 두드린 쉬는 박의 수를 뺀 것.
fn good(hits: &[Option<bool>; 12], rest: [bool; 12]) -> usize {
    let count = |hit: bool, rests: bool| hits.iter().zip(rest).filter(|(h, r)| **h == Some(hit) && *r == rests).count();
    count(true, false).saturating_sub(count(false, true))
}

/// 돌 앞의 열두 박. 제 쪽의 등이 밝아질 때 태엽을 치면 제 메가 정을 때린다. 짝이 없으면 짝의 메는 물레가 친다.
fn beats(w: &mut World, hands: [Option<Input>; 2], up: bool) {
    let (strikers, tick) = (strikers(w), w.tick);
    let (solo, rest) = (strikers.contains(&false), NOTES.map(|i| !strikers[i]));
    let all = w.players.iter().flatten().all(at_stone);
    let drum = &mut w.level.floor_mut().belfry.drum;
    let down = hands.map(|h| h.is_some_and(|h| h.spell));
    let struck: [bool; 2] = std::array::from_fn(|i| down[i] && !drum.held[i] && strikers[i]);
    drum.held = down;
    if solo && !drum.solo {
        // 나갔거나 쉬는 짝이 놓친 박은 남은 사람이 쉬는 박을 두드린 것이 아니다.
        drum.hits.iter_mut().zip(rest).for_each(|(h, r)| if r { *h = None });
    }
    drum.solo = solo;
    if !up {
        (drum.beat, drum.hits, drum.helped) = (0, [None; 12], false);
        return;
    }
    let mut cues = vec![];
    drum.beat += 1;
    drum.helped |= !all;
    if drum.beat == 1 {
        // 먼저 와서 기다리던 사람은 쉬던 것이 아니다. 첫 박부터 다시 센다.
        let here = [0, 1].map(|i| w.players[i].as_ref().is_some_and(|p| fore(p.pos)));
        (0..2).filter(|&i| here[i]).for_each(|i| w.stays(i));
    }
    let drum = &mut w.level.floor_mut().belfry.drum;
    let (n, left) = due(drum.beat);
    (0..2).filter(|&i| struck[i]).for_each(|i| drum.struck[i] = tick);
    let tap = if rest[n] { struck.contains(&true) } else { struck[NOTES[n]] };
    if tap && drum.hits[n].is_none() && left < BEAT as i32 / 2 {
        drum.hits[n] = Some(!rest[n] && left.unsigned_abs() <= GRACE);
        cues.push(if drum.hits[n] == Some(true) { HIT } else { MISS });
    }
    if rest[n] && left == 0 {
        drum.struck[NOTES[n]] = tick;
        cues.push(HIT);
    }
    for k in 0..12 {
        // 지나간 쉬는 박은 짝이 막 들어와도 틀린 것이 되지 않는다.
        if !rest[k] && drum.hits[k].is_none() && drum.beat == READY + k as u32 * BEAT + GRACE + 1 {
            drum.hits[k] = Some(false);
            cues.push(MISS);
        }
    }
    let mut win = false;
    if drum.beat > READY + 11 * BEAT + GRACE + 20 {
        drum.tries += 1;
        win = good(&drum.hits, rest) >= if solo { LONE } else { ENOUGH } || drum.tries >= TRIES;
        (drum.beat, drum.hits) = (0, [None; 12]);
        cues.push(if win { CRACK } else { AGAIN });
    }
    if win {
        w.level.switches.iter_mut().filter(|s| s.group == SPLIT).for_each(|s| s.on_until = u32::MAX);
    }
    let top = spot(DRUM, STONE.0, 0.0, FLOOR + 2.0 * STONE.1.y);
    cues.into_iter().for_each(|n| tell(w, n, top));
}

pub(crate) fn bot(w: &World, i: usize) -> Option<Input> {
    let (p, drum) = (w.players[i].as_ref()?, works(w)?);
    if open(w) && fore(p.pos) {
        return None;
    }
    let b = Bot::new(w, i, p);
    let ([r, a], feet, grounded) = (polar(DRUM, p.pos), b.feet().y, p.ground.is_some());
    if gathered(w) && fore(p.pos) {
        let (n, left) = due(drum.beat + 1);
        let spell = NOTES[n] == i && (-2..=0).contains(&left) && drum.beat > 60;
        return Some(Input { spell, ..b.walk(spot(DRUM, 16.6, -b.lane * 5.0, FLOOR)) });
    }
    // 이 각에서 다음 긁개까지
    let gap = |a: f32| COMBS.into_iter().map(|c| (c - a).rem_euclid(360.0)).fold(360.0, f32::min);
    // 누가 긁개 앞에 섰거나 그 바로 앞의 이에 있으면 함께 쥐었다 놓는다.
    let near = |p: &crate::Player| drum.lift < 0.8 && tooth(drum.turn, p.pos).is_some_and(|n| n > 0) && gap(polar(DRUM, p.pos)[1]) < 45.0;
    let stuck = w.players.iter().flatten().any(|p| p.active() && (barred(drum, p.pos) || near(p)));
    let spell = stuck && drum.arbor.taut < COCKED;
    let again = !grounded && p.air_jump && p.vel.y < 0.5 && !p.held.jump;
    let ready = |later: f32| between(180.0, angle(0, drum.turn + later * drum.pace / LAP as f32) - 25.0) < 12.0;
    let go = if r > SHAFT - 0.3 && feet > FLOOR - 0.3 {
        // 마루를 돌아 돌 앞으로 간다.
        let off = (a + 180.0).rem_euclid(360.0) - 180.0;
        b.walk(spot(DRUM, 16.6, if off.abs() > 24.0 { off - 14f32.copysign(off) } else { -b.lane * 5.0 }, FLOOR))
    } else if p.stood < LOW - 0.3 && r > REACH[1] {
        if grounded && r > SHAFT - 0.2 && !(ready(0.0) && ready(30.0)) {
            b.walk(spot(DRUM, 15.2, 180.0 + b.lane * 5.0, 14.0))
        } else {
            let goal = spot(DRUM, 11.0, 180.0 + b.lane * 5.0, DECK);
            Input { jump: b.hop(r < SHAFT + 0.7), ..b.walk(goal) }
        }
    } else if barred(drum, p.pos) {
        // 긁개에 막히면 바로 앞의 이에 내려 기다린다.
        let ahead = |n: usize| gap(angle(n, drum.turn));
        let rest = (0..TEETH).filter(|&n| ahead(n) > 9.0 && between(a, angle(n, drum.turn)) < 40.0 && height(n) < feet + 0.3).min_by(|&m, &n| ahead(m).total_cmp(&ahead(n)));
        rest.filter(|_| !grounded).map_or(Input::default(), |n| b.walk(spot(DRUM, 10.4 + b.lane * 0.9, angle(n, drum.turn), height(n))))
    } else if p.stood > height(4) - 0.1 && between(a, 0.0) < CLOTH.2[0] - 9.0 {
        // 삼베가 걷힌 데서 마루로 뛰어오른다. 마루의 밑을 들이받지 않게 다 솟은 다음에 나간다.
        let t = (SHAFT + 0.3 - r).max(0.0) / 7.0;
        let over = feet - FLOOR + (p.vel.y - crate::GRAVITY / 2.0 * t) * t > 0.0;
        // 아직이면 가장 가까운 이의 바깥쪽에 내려선다.
        let near = (0..TEETH).map(|n| angle(n, drum.turn)).min_by(|&m, &n| between(a, m).total_cmp(&between(a, n))).unwrap_or(a);
        let goal = if !grounded && over { spot(DRUM, 15.6, a, FLOOR) } else { spot(DRUM, 11.9, if grounded { a } else { near }, FLOOR) };
        Input { jump: b.hop(r > 11.2) || again && feet < FLOOR + 1.0 && !over, ..b.walk(goal) }
    } else if p.stood > height(TEETH - 2) + 0.1 && a > COMBS[0] + 8.0 {
        // 긁개를 지나고 보니 마지막 이면 삼베가 걷힌 데까지 한 번에 뛴다.
        Input { jump: b.hop(true) || again, ..b.walk(spot(DRUM, 12.4, -8.0, FLOOR)) }
    } else if p.stood > height(4) - 0.1 && (a < 84.0 || p.stood > height(TEETH - 2) + 0.1) && grounded {
        // 지나쳤거나 더 디딜 이가 없으면 통이 도로 실어다 준다.
        Input::default()
    } else {
        // 이 하나씩 뛰면 통이 되돌리는 만큼밖에 못 가므로 하나를 건너 딛는다. 처음과 끝에서는 하나씩이다.
        let next = (0..TEETH).find(|&n| height(n) > p.stood + if p.stood < LOW + 0.1 { 0.3 } else { RISE + 0.2 }).unwrap_or(TEETH - 1);
        if grounded && drum.lift < 0.8 && gap(a) < (angle(next, drum.turn) - a).rem_euclid(360.0) + 9.0 {
            // 다음 이가 아직 긁개의 저편에 있다. 딛고 있는 이의 앞 끝에 서서 기다린다.
            let edge = tooth(drum.turn, p.pos).map(|n| spot(DRUM, 10.4 + b.lane * 0.9, angle(n, drum.turn) + SPREAD - 3.0, height(n)));
            return Some(Input { spell, ..edge.filter(|e| e.distance(b.feet()) > 0.5).map_or(Input::default(), |e| b.walk(e)) });
        }
        let goal = spot(DRUM, if a > 290.0 { 11.3 } else { 10.4 } + b.lane * 0.9, angle(next, drum.turn + drum.pace * 12.0 / LAP as f32), height(next));
        let dir = (goal - p.pos).with_y(0.0).normalize_or(p.facing);
        Input { jump: b.hop(p.stood > LOW + 0.1) || leap(w, i, dir), ..b.walk(goal) }
    };
    Some(Input { spell, ..go })
}

/// 앞만 누르는 사람이 여기서 장치를 기다리는지. 긁개 앞에 섰거나 돌 앞에 섰다.
#[cfg(test)]
pub(crate) fn waits(w: &World, i: usize) -> bool {
    let (Some(p), Some(drum)) = (&w.players[i], works(w)) else { return false };
    barred(drum, p.pos) || fore(p.pos) && !open(w)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::belfry::tests::{ALL, run, wake};

    const SPELL: Input = Input { spell: true, ..Input::IDLE };

    fn drum(w: &World) -> &Works {
        works(w).unwrap()
    }

    fn seat(w: &mut World, i: usize, p: Vec3) {
        let who = w.players[i].as_mut().unwrap();
        let back = who.safe;
        who.seat(p + Vec3::Y * RADIUS, Vec3::X);
        who.safe = back;
    }

    /// 타고 있던 짝을 남기고 통이 어디쯤 돌아 있어도 뒤에 온 사람이 따라 올라 함께 돌 앞에 선다.
    #[test]
    fn whoever_comes_late_still_gets_up() {
        for (first, late) in (0..2).flat_map(|i| (0..900).step_by(150).map(move |t| (i, t))) {
            let mut w = wake(&[0, 1], 3, 0.0);
            let start = w.tick;
            let up = run(&mut w, 60 * 60, |w, i| if i != first && w.tick < start + late { Input::IDLE } else { w.bot(i) }, gathered);
            let at = w.players.iter().flatten().map(|p| (polar(DRUM, p.pos), p.pos.y)).collect::<Vec<_>>();
            println!("{first} {late} 떨어짐 {}", w.falls);
            assert!(up, "{first} {late} {at:?} {} {:?}", drum(&w).turn, drum(&w).arbor);
        }
    }

    /// 긁개는 이를 뚫지 않고, 밑을 지나는 이의 윗면에 늘 바싹 붙어 있다.
    #[test]
    fn the_scraper_rides_on_the_teeth() {
        for k in 0..12000 {
            let turn = k as f32 / 12000.0;
            for a in COMBS {
                for n in 0..TEETH {
                    if between(a, angle(n, turn)) < SPREAD + 1.0 {
                        let gap = crest(a, turn) - height(n);
                        assert!((-0.001..0.01).contains(&gap), "{turn} {a} {n} {gap}");
                    }
                }
                let off = (a - angle(0, turn) + 180.0).rem_euclid(360.0) - 180.0;
                assert!(!(SHELF[0] - 1.0..-SPREAD - 5.0).contains(&off) || (crest(a, turn) - DECK).abs() < 0.01, "{turn} {a}");
            }
            assert!((crest(270.0, turn + EMPTY / LAP as f32) - crest(270.0, turn)).abs() < 0.5);
        }
    }

    /// 쥐면 서고, 함께 쥐었다 놓으면 긁개가 들렸다가 도로 앉는다. 덜 쥐면 들리지 않는다.
    #[test]
    fn a_strike_lifts_the_scrapers() {
        for (players, hold, up) in ALL.into_iter().flat_map(|p| [(p, COCKED - 5, false), (p, COCKED + 5, true)]) {
            let mut w = wake(players, 3, 0.0);
            for &i in players {
                seat(&mut w, i, spot(DRUM, 10.4, angle(1, 0.0), height(1)));
            }
            (0..hold).for_each(|_| w.step([SPELL; 2]));
            assert!(drum(&w).lift == 0.0 && drum(&w).pace == 0.0);
            (0..30).for_each(|_| w.step([Input::IDLE; 2]));
            assert_eq!(drum(&w).lift == 1.0, up, "{players:?} {hold}");
            (0..FOLDED + 10).for_each(|_| w.step([Input::IDLE; 2]));
            assert_eq!(drum(&w).lift, 0.0);
        }
    }

    /// 1P의 태엽은 통을 재촉하고 2P의 태엽은 세운다.
    #[test]
    fn one_hurries_and_the_other_holds() {
        let turned = |keys: [Input; 2]| {
            let mut w = wake(&[0, 1], 3, 0.0);
            seat(&mut w, 0, spot(DRUM, 10.4, angle(1, 0.0), height(1)));
            (0..100).for_each(|_| w.step(keys));
            drum(&w).turn
        };
        let free = turned([Input::IDLE; 2]);
        assert!(turned([SPELL, Input::IDLE]) > free * 2.0 && free > 0.05);
        assert!(turned([Input::IDLE, SPELL]) < 0.001);
    }

    /// 손 놓고 실려 간 사람은 긁개에 쓸려 떨어지고, 다치지 않고 다리로 돌아온다. 그러면 통은 낮은 마루를 다리 앞에 대고 선다.
    #[test]
    fn whoever_is_swept_comes_back_to_the_bridge() {
        for (i, n) in (0..2).flat_map(|i| [1, 4, 7, 9].map(move |n| (i, n))) {
            let mut w = wake(&[i], 3, 0.0);
            (0..20).for_each(|_| w.step([Input::IDLE; 2]));
            seat(&mut w, i, spot(DRUM, 10.4, angle(n, 0.0), height(n)));
            let hp = w.heroes[i].hp;
            (0..1900).for_each(|_| w.step([Input::IDLE; 2]));
            let p = w.players[i].as_ref().unwrap();
            assert!(p.active() && polar(DRUM, p.pos)[0] > SHAFT && p.pos.y < LOW, "{i} {n} {}", p.pos);
            assert!(w.heroes[i].hp > hp - 30.0 && drum(&w).turn == 0.0 && drum(&w).pace == 0.0, "{i} {n}");
        }
    }

    /// 아홉을 맞히면 바로 갈라지고, 하나도 못 맞혀도 세 번이면 갈라진다. 혼자면 제 여섯 가운데 넷이고 쉬는 박을 두드리면 깎인다. 갈라지기 전에는 문을 지나지 못한다.
    #[test]
    fn the_stone_splits_on_the_beat() {
        // (사람들, 놓치는 앞의 박, 두드리는 쉬는 박, 연 때까지 해 본 수)
        for (players, skip, rests, tries) in [(ALL[2], 0, 0, 1), (ALL[2], 3, 0, 1), (ALL[2], 4, 0, 3), (ALL[2], 12, 0, 3), (ALL[0], 0, 0, 1), (ALL[1], 0, 2, 1), (ALL[0], 0, 3, 3), (ALL[1], 12, 0, 3)] {
            let mut w = wake(players, 4, 0.0);
            while !open(&w) {
                let (n, left) = due(drum(&w).beat + 1);
                let own = players.contains(&NOTES[n]);
                let mate = NOTES[..n].iter().filter(|k| !players.contains(k)).count();
                let press = |i: usize| if left == 6 && if own { n >= skip && NOTES[n] == i } else { mate < rests } { SPELL } else { Input::IDLE };
                w.step([press(0), press(1)]);
                assert!(w.tick < 60 * 60 && w.room() == Some(DRUM));
            }
            assert_eq!(drum(&w).tries, tries, "{players:?} {skip} {rests}");
            assert!(run(&mut w, 60 * 10, |w, i| w.bot(i), |w| w.room() == Some(super::super::LODGE)));
        }
    }

    /// 태엽을 쓰지 않으면 아무도 마루에 오르지 못한다. 마루나 다리에서 뒤로 돌아 뛰어도, 긁개 앞에서 이를 갈아타며 끝까지 오른 다음 삼베로 뛰어도, 혼자 재촉하며 실려 가도 그렇다.
    #[test]
    fn nobody_gets_up_without_lifting_the_scraper() {
        let up = |w: &World| w.players.iter().flatten().any(|p| polar(DRUM, p.pos)[0] > SHAFT - 0.3 && p.pos.y > FLOOR);
        let jump = |w: &World, i: usize, now: bool, late: f32| {
            let p = w.players[i].as_ref().unwrap();
            if p.ground.is_some() { now && !p.held.jump } else { p.vel.y > late || p.air_jump && !p.held.jump }
        };
        // 두 번째 뛰는 때의 빠르기, 노리는 반지름, 서는 각
        for (late, r, a) in [-1.0, 0.0, 0.5, 1.0, 2.0].into_iter().flat_map(|l| [7.8, 10.0, 12.4].map(move |r| (l, r))).flat_map(|(l, r)| [168.0, 172.0, 178.0].map(move |a| (l, r, a))) {
            let mut w = wake(&[0], 3, 0.0);
            seat(&mut w, 0, spot(DRUM, r, a, DECK));
            for _ in 0..600 {
                let b = Bot::new(&w, 0, w.players[0].as_ref().unwrap());
                let [_, now] = polar(DRUM, b.p.pos);
                let go = Input { jump: jump(&w, 0, true, late), ..b.walk(spot(DRUM, r, (now - 25.0).max(100.0), 20.0)) };
                w.step([go, Input::IDLE]);
                assert!(!up(&w) && low(&w), "{late} {r} {a}");
            }
        }
        for (late, a, high) in [0.0, 0.5, 1.0, 2.0].into_iter().flat_map(|l| [(l, 200.0, 5), (l, 225.0, 7), (l, 245.0, 8), (l, 245.0, 9), (l, 255.0, 9)]) {
            let mut w = wake(&[0], 3, 0.0);
            seat(&mut w, 0, spot(DRUM, 10.4, 212.0, height(0)));
            let mut top = 0;
            for _ in 0..1500 {
                let b = Bot::new(&w, 0, w.players[0].as_ref().unwrap());
                let on = tooth(drum(&w).turn, b.p.pos).unwrap_or(0);
                top = top.max(on);
                let leaves = b.p.stood > height(high) - 0.1;
                let goal = if leaves { spot(DRUM, 16.0, a, FLOOR) } else { spot(DRUM, 10.4, a, 0.0) };
                w.step([Input { jump: jump(&w, 0, leaves || leap(&w, 0, (goal - b.p.pos).with_y(0.0).normalize_or(Vec3::X)), late), ..b.walk(goal) }, Input::IDLE]);
                assert!(!up(&w), "{late} {a} {high}");
            }
            println!("{late} {a} {high}: 이 {top}");
        }
        for n in 0..4 {
            let mut w = wake(&[0, 1], 3, 0.0);
            seat(&mut w, 0, if n == 0 { spot(DRUM, 10.4, 180.0, DECK) } else { spot(DRUM, 10.4, angle(n, 0.0), height(n)) });
            assert!(!run(&mut w, 60 * 40, |_, i| if i == 0 { SPELL } else { Input::IDLE }, |w| up(w) || polar(DRUM, w.players[0].as_ref().unwrap().pos)[1] < 80.0), "{n}");
        }
    }

    /// 낮은 마루에서 뒤로 뛴 사람이 높은 이를 딛지 못했는지.
    fn low(w: &World) -> bool {
        let p = w.players[0].as_ref().unwrap();
        p.ground.is_none() || p.pos.y < height(6)
    }

    /// 들렸던 긁개는 밑에 선 사람을 누르지 않는다. 쓸어 떨어뜨리기만 하고, 그 사람은 다리로 돌아온다.
    #[test]
    fn nobody_is_crushed() {
        for (i, (c, off)) in (0..2).flat_map(|i| COMBS.into_iter().flat_map(|c| [-1.0, 0.0, 1.0, 3.0].map(move |o| (c, o))).map(move |x| (i, x))) {
            let mut w = wake(&[i], 3, 0.0);
            (0..COCKED + 5).for_each(|_| w.step([SPELL; 2]));
            (0..25).for_each(|_| w.step([Input::IDLE; 2]));
            let n = if c > 180.0 { 2 } else { 8 };
            seat(&mut w, i, spot(DRUM, 10.4, c + off, height(n)));
            let hp = w.heroes[i].hp;
            let mut stuck = 0;
            for _ in 0..900 {
                w.step([Input::IDLE; 2]);
                let p = w.players[i].as_ref().unwrap();
                stuck = if !p.active() || w.level.blocks.iter().all(|b| !b.solid() || b.push_out(p.pos, 0.2).is_none()) { 0 } else { stuck + 1 };
                assert!(stuck < 10, "{i} {c} {off} {}", p.pos);
            }
            let p = w.players[i].as_ref().unwrap();
            assert!(p.active() && p.pos.y < LOW && w.heroes[i].hp > hp - 30.0, "{i} {c} {off} {}", p.pos);
        }
    }

    /// 쓸려 떨어져 다리에 선 사람은 5초 안에 다시 탈 수 있다.
    #[test]
    fn waits_are_short() {
        for n in 1..TEETH {
            let mut w = wake(&[0], 3, 0.0);
            seat(&mut w, 0, spot(DRUM, 10.4, angle(n, 0.0), height(n)));
            let safe = |w: &World| w.players[0].as_ref().is_some_and(|p| p.active() && p.ground.is_some() && polar(DRUM, p.pos)[0] > SHAFT);
            assert!(run(&mut w, 1500, |_, _| Input::IDLE, safe), "{n}");
            assert!(run(&mut w, 300, |_, _| Input::IDLE, |w| drum(w).turn == 0.0), "{n}");
        }
    }

    /// 첫 화면은 아무것도 뚫지 않고, 긁개에도 가리지 않고 내려와 놀이의 화면에서 끝난다.
    #[test]
    fn the_opening_glides_through_open_air() {
        let mut w = wake(&[0], 3, 0.0);
        w.level.floor_mut().visited[DRUM] = false;
        w.cut_cameras();
        w.step([Input::IDLE; 2]);
        assert!(w.revealing());
        while w.revealing() {
            w.step([Input::IDLE; 2]);
            let (new, old) = (w.cameras[0].pose(), w.prev_cameras[0].pose());
            let near = w.level.blocks.iter().find(|b| b.look == Look::Stage && b.push_out(new.eye, 0.15).is_some());
            assert!(near.is_none(), "{} {:?} {} {near:?}", w.tick, polar(DRUM, new.eye), new.eye);
            assert!((new.target - new.eye).angle_between(old.target - old.eye) < 0.08 && new.eye.distance(old.eye) < 0.6, "{}", w.tick);
        }
        assert!(w.cameras[0].eye().distance(w.players[0].as_ref().unwrap().pos) < 12.0);
    }

    /// 짝이 밑에 있으면 메가 치지 않는다. 짝이 밑에서 쉬면 먼저 온 사람과 시작한다.
    #[test]
    fn the_beat_waits_for_both() {
        let mut w = wake(&[0, 1], 4, 0.0);
        seat(&mut w, 1, spot(DRUM, 16.6, 180.0, 14.0));
        (0..300).for_each(|t| w.step([Input::IDLE, Input { jump: t % 60 == 0, ..Input::IDLE }]));
        assert_eq!(drum(&w).beat, 0);
        (0..300).for_each(|_| w.step([Input::IDLE; 2]));
        assert!(drum(&w).beat > 0);
    }

    /// 오르는 동안 눈은 숙소 마루의 구멍 안이나 그 밑에 있어 마루를 뚫고 보지 않는다.
    #[test]
    fn the_camera_stays_in_the_shaft() {
        for players in ALL {
            let mut w = wake(players, 3, 0.0);
            w.reveal = None;
            w.cut_cameras();
            let (mut through, mut all) = (0, 0);
            while !gathered(&w) {
                w.step([w.bot(0), w.bot(1)]);
                assert!(w.tick < 60 * 60);
                if w.revealing() {
                    continue;
                }
                for &i in players {
                    let eye = w.cameras[i].eye();
                    let floor = polar(DRUM, eye)[0] > SHAFT - 0.1 && (FLOOR - 0.45..FLOOR + 0.05).contains(&eye.y);
                    through += floor as u32;
                    all += 1;
                }
            }
            // 높이 뛴 사람을 따라 구멍의 가장자리를 잠깐 스치는 것은 봐준다.
            assert!(through <= 4, "{players:?} {through}/{all}");
        }
    }
}
