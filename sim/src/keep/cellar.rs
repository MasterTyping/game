//! 방 4 "지하실"(y 30 → 0). 나선을 내려와 굴로 마을 밑의 방까지 갔다가 되돌아와, 빗장 문으로 나간다. 놀이는 없다.
// shortcut: 빗장 문은 널문 한 짝이라 네 토막을 다 들으면 그냥 열리고, 돛천도 들창도 없다, E 갈래가 짓는다. 말은 `tale.rs`가 자리만 보고 꺼낸다

use std::sync::LazyLock;

use glam::Vec3;

use super::{AXIS, CELLAR, DOOR, along, begin, beside, cross, curve, end, fence, lane, line, rail, shell, stairs};
use crate::camera::{Shot, View, Way};
use crate::level::{Block, Level, Look};
use crate::story::Scene;
use crate::{Input, World};

/// 이 방의 장치가 기억하는 것.
#[derive(Clone, Default, Debug)]
pub struct Works {
    /// 네 토막을 다 듣고 이제 돌아 나온다. 빗장 문도 이때 열린다. `told`에서 되살린다.
    pub back: bool,
    /// 빗장 문의 상자.
    pub bar: usize,
}

/// 나선의 가운데와 반지름, 벽의 안쪽과 바깥쪽.
pub const WELL: Vec3 = Vec3::new(-54.0, 0.0, -33.0);
pub const ROUND: f32 = 7.0;
pub const LINED: [f32; 2] = [8.8, 9.6];
pub const TOP: f32 = 30.0;
/// 길의 반폭: 나선, 굴, 빗장 문 뒤.
pub const HALF: [f32; 3] = [1.7, 1.8, 1.6];
/// 굴의 높이와, 지하실의 서쪽과 동쪽, 북쪽과 남쪽 끝, 높이.
pub const BORE: f32 = 3.2;
pub const ROOM: [[f32; 2]; 2] = [[-114.0, -97.0], [-36.0, -18.0]];
pub const HIGH: f32 = 4.4;
/// 돛천이 걸린 x.
pub const CANVAS: f32 = -103.0;
/// 빗장 앞칸의 서쪽과 동쪽, 북쪽과 남쪽 끝. 빗장 문은 남쪽 벽의 동쪽 끝에 있다.
pub const HALLWAY: [[f32; 2]; 2] = [[-56.0, -45.2], [-27.0, -16.0]];
/// 빗장 문의 서쪽과 동쪽 끝. 앞칸 남쪽 벽에 났다.
pub const BARS: [f32; 2] = [-49.3, -45.2];
/// 어귀의 귀를 막은 벽의 두 끝. 그림도 이것을 따라 선다.
pub const EARS: [[[f32; 2]; 2]; 6] = [
    [[-57.0, -24.8], [-56.2, -24.0]],
    [[-47.6, -27.2], [-45.0, -27.0]],
    [[-56.2, -19.8], [-59.7, -17.2]],
    [[-54.0, -15.9], [-58.3, -13.9]],
    [[-49.4, -15.8], [-48.1, -14.0]],
    [[-45.0, -16.0], [-45.1, -14.9]],
];
const TUNNEL: [[f32; 2]; 6] = [[-53.0, -19.0], [-61.0, -15.0], [-70.0, -16.0], [-78.0, -24.0], [-87.0, -28.0], [-97.0, -27.0]];
/// 방 안에서 눈금 앞을 지나 돛천 너머를 돌아 비계 앞으로 나온다.
const LOOP: [[f32; 2]; 7] = [[-100.8, -25.2], [-104.6, -23.9], [-108.1, -24.4], [-109.7, -27.2], [-108.5, -30.2], [-104.8, -31.3], [-100.6, -29.2]];
const BARRED: [[f32; 2]; 4] = [[-47.5, -18.5], [-46.6, -14.5], [-44.2, -10.5], [-42.5, -6.0]];

fn at([x, z]: [f32; 2]) -> Vec3 {
    AXIS[CELLAR] + Vec3::new(x, 0.0, z)
}

/// 나선의 `t`(0..1). 북쪽 문에서 시작해 한 바퀴 반을 돌아 남쪽에서 동쪽을 보고 끝난다.
pub fn coil(t: f32) -> Vec3 {
    AXIS[CELLAR] + WELL + super::around(ROUND, 90.0 + 540.0 * t, TOP * (1.0 - t))
}

pub static SPIRAL: LazyLock<Vec<Vec3>> = LazyLock::new(|| {
    let door = [[-48.6, -41.2], [-51.0, -40.4]].map(|p| at(p) + Vec3::Y * TOP);
    curve(&[door[0], door[1], coil(0.0)], 3)[..6].iter().copied().chain((0..=90).map(|k| coil(k as f32 / 90.0))).collect()
});
/// 굴. 방의 문틀까지다.
pub static BORED: LazyLock<Vec<Vec3>> = LazyLock::new(|| curve(&TUNNEL.map(at), 8));

pub static LINES: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| {
    let turn = [[-54.0, -26.0], [-50.6, -25.0], [-48.8, -22.4], [-50.0, -19.8]].map(at);
    let rest: Vec<Vec3> = turn[1..].iter().copied().chain(TUNNEL.map(at)).chain(LOOP.map(at)).collect();
    vec![line(SPIRAL.iter().copied().chain(curve(&[vec![turn[0]], rest].concat(), 8).into_iter().skip(1)).collect())]
});
/// 빗장 문에서 밑둥까지의 길.
pub fn gate() -> Vec<Vec3> {
    curve(&BARRED.map(at), 8)
}

/// 방에서 돌아 나와 빗장 문을 지난다. 방 안의 고리는 온 길과 같은 점이라, 바뀌는 순간에 화면이 튀지 않는다.
pub static BACK: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| {
    let road = [[-97.0, -27.0]].into_iter().chain(LOOP).chain(TUNNEL.into_iter().rev().take(5)).chain([[-54.4, -18.6], [-50.2, -20.0]]).chain(BARRED).map(at);
    let road = curve(&road.collect::<Vec<_>>(), 8);
    // 들어온 쪽의 마디를 빼야 나가는 사람이 그리로 끌리지 않는다.
    vec![line(road[20..].to_vec())]
});

/// 나선의 윗문을 두른 문간의 벽 넷과 그 높이. 들어서는 사람의 등 뒤로 물러난 눈도 이 안에 든다.
pub fn porch() -> [[Vec3; 2]; 4] {
    let (door, inward) = enter();
    let side = inward.cross(Vec3::Y);
    let local = |x: f32, z: f32| door + side * x + inward * z;
    let edge = |a: f32| AXIS[CELLAR] + WELL + super::around(LINED[0] + 0.2, a, TOP);
    let ends = [edge(69.5), local(4.4, 0.0), local(4.4, -9.0), local(-5.4, -9.0), edge(20.5)];
    std::array::from_fn(|k| [ends[k], ends[k + 1]])
}
pub const PORCH: f32 = 6.0;

pub(super) fn enter() -> (Vec3, Vec3) {
    begin(&SPIRAL)
}

pub(super) fn out() -> (Vec3, Vec3) {
    end(&BACK[0][0])
}

pub(crate) fn camps() -> Vec<Vec3> {
    vec![at([-49.6, -23.6]), at([-104.6, -23.9])]
}

pub(crate) fn lanterns() -> Vec<Vec3> {
    vec![at([-46.4, -25.4]), at([-105.4, -22.2])]
}

pub(crate) fn lamps() -> Vec<Vec3> {
    // 나선의 등은 벽 쪽에, 굴의 등은 난간의 건너편에 걸린다.
    let bored = along(&BORED, 8.6, 1.4);
    along(&SPIRAL, 8.6, -1.4).into_iter().chain(bored).chain([at([-46.0, -20.6]), at([-99.0, -31.4]), at([-103.4, -19.0]), at([-43.9, -13.0])]).collect()
}

const SHOT: Shot = Shot { back: 6.0, up: 2.6, ahead: 4.0, aim: 1.0, lens: 66.0, solid: true };
/// 굴과 지하실에서는 천장 밑에 든다.
const UNDER: Shot = Shot { back: 5.0, up: 1.7, ahead: 4.0, aim: 0.9, lens: 66.0, solid: true };

/// 굴과 방에서 길을 따르는 화면을 맨 앞에 놓는다.
fn sight(l: &mut Level, lines: &'static [[Vec<Vec3>; 2]]) {
    let (low, high) = (at([ROOM[0][0] - 2.0, -40.0]) - Vec3::Y * 3.0, at([-41.0, 0.0]) + Vec3::Y * 4.0);
    // 방 안은 넓어서 벽을 살피지 않아도 눈이 안에 든다.
    l.shot(at([ROOM[0][0], ROOM[1][0]]) - Vec3::Y, at([-103.0, ROOM[1][1]]) + Vec3::Y * 4.0, View::Chase { way: Way::Stairs(lines), shot: Shot { solid: false, ..UNDER } });
    l.shot(low, high, View::Chase { way: Way::Stairs(lines), shot: UNDER });
    l.floor_mut().zones.rotate_right(2);
}

pub(crate) fn level(l: &mut Level) {
    let v = Vec3::new;
    let c = AXIS[CELLAR];
    lane(l, &SPIRAL, HALF[0]);
    rail(l, &beside(&SPIRAL, HALF[0] - 0.1), 0.9);
    shell(l, c + WELL, LINED, [-0.4, TOP + 7.0], &[[285.0, 33.0, 0.0], [58.0, 20.0, TOP]]);
    for [from, to] in porch() {
        let rot = glam::Quat::from_rotation_arc(Vec3::X, (to - from).normalize());
        l.blocks.push(Block { center: from.midpoint(to) + Vec3::Y * PORCH / 2.0, half: v(from.distance(to) / 2.0, PORCH / 2.0, 0.2), rot, look: Look::Stage });
    }
    let [[west, east], [north, south]] = HALLWAY;
    let wall = |l: &mut Level, [a, b]: [f32; 2], [n, s]: [f32; 2], [low, high]: [f32; 2]| l.wall(c + v(a, low, n), c + v(b, high, s), Look::Stage);
    wall(l, [west - 1.0, east], [north, south], [-0.4, 0.0]);
    wall(l, [east, east + 0.5], [north, south], [0.0, DOOR]);
    wall(l, [west - 0.5, west], [-24.2, -19.8], [0.0, DOOR]);
    wall(l, [west + 2.0, -49.3], [south, south + 0.5], [0.0, DOOR]);
    lane(l, &BORED, HALF[1]);
    for side in [HALF[1], -HALF[1]] {
        fence(l, &BORED[6..], side, BORE);
    }
    // 뛰어넘지 못하게 굴도 방도 천장이 있다.
    let lid = |l: &mut Level, road: &[Vec3], half: f32| lane(l, &road.iter().map(|p| *p + Vec3::Y * (BORE + 0.35)).collect::<Vec<_>>(), half + 0.3);
    lid(l, &BORED[2..8], HALF[1] + 0.8);
    lid(l, &BORED[7..], HALF[1]);
    wall(l, HALLWAY[0], HALLWAY[1], [DOOR, DOOR + 0.4]);
    wall(l, ROOM[0], ROOM[1], [HIGH, HIGH + 0.4]);
    // 나선에서 앞칸으로 나오는 어귀의 두 귀와, 앞칸에서 굴로 드는 어귀의 두 귀.
    for [from, to] in EARS {
        let ends = [from, to].map(at);
        let rot = glam::Quat::from_rotation_arc(Vec3::X, (ends[1] - ends[0]).normalize());
        l.blocks.push(Block { center: ends[0].midpoint(ends[1]) + Vec3::Y * DOOR / 2.0, half: v(ends[0].distance(ends[1]) / 2.0, DOOR / 2.0, 0.2), rot, look: Look::Stage });
    }
    wall(l, [BARS[0], BARS[1]], [south, south + 0.4], [0.0, DOOR]);
    l.floor_mut().fort.cellar.bar = l.blocks.len() - 1;
    let gate = gate();
    lid(l, &gate[7..], HALF[2]);
    lane(l, &gate, HALF[2]);
    for side in [HALF[2], -HALF[2]] {
        fence(l, &gate[8..], side, BORE);
    }
    let [[west, east], [north, south]] = ROOM;
    wall(l, [west, east], [north, south], [-0.4, 0.0]);
    wall(l, [west - 0.5, west], [north, south], [0.0, HIGH]);
    wall(l, [west, east], [north - 0.5, north], [0.0, HIGH]);
    wall(l, [west, east], [south, south + 0.5], [0.0, HIGH]);
    wall(l, [east, east + 0.5], [north, -28.8], [0.0, HIGH]);
    wall(l, [east, east + 0.5], [-25.2, south], [0.0, HIGH]);
    stairs(l, CELLAR, &LINES, SHOT);
    sight(l, &LINES);
}

/// 네 토막을 다 들었으면 빗장 문이 열리고 길이 돌아선다. 이어 할 때는 층을 짓자마자 부른다.
pub(crate) fn recall(l: &mut Level, told: &[Scene]) {
    if (0..4).all(|n| told.contains(&Scene::Cellar(n))) {
        open(l);
    }
}

fn open(l: &mut Level) {
    let works = &mut l.floor_mut().fort.cellar;
    if !std::mem::replace(&mut works.back, true) {
        let bar = works.bar;
        l.blocks[bar].center.y -= 60.0;
        sight(l, &BACK);
    }
}

pub(crate) fn step(w: &mut World) {
    recall(&mut w.level, &w.told);
    // 이야기를 끈 시험에서는 둘이 다 방에 들고 맨 안까지 다녀오면 열린다. 굴에 남은 사람의 화면이 홱 돌지 않는다.
    let west = |x: f32| move |p: &crate::Player| p.pos.x < at([x, 0.0]).x;
    if !w.story && w.players.iter().flatten().any(west(-107.4)) && w.players.iter().flatten().all(west(-98.0)) {
        open(&mut w.level);
    }
    if w.level.floor_mut().fort.cellar.back {
        cross(w, CELLAR);
    }
    // 혼자면 등에서 비친 짝이 방 안에서 곁에 선다. 말도 그 그림자가 한다.
    if let Some(p) = w.players.iter().flatten().next().filter(|p| p.pos.x < at([-98.0, 0.0]).x) {
        let [low, high] = [at([ROOM[0][0] + 0.9, ROOM[1][0] + 0.9]), at([ROOM[0][1] - 0.9, ROOM[1][1] - 0.9])];
        let feet = (p.pos - p.facing * 0.5 - p.facing.cross(Vec3::Y) * 1.5).with_y(0.0).clamp(low, high);
        let (facing, pose) = (p.facing, if p.speed() < 0.5 { crate::folk::Pose::Look } else { crate::folk::Pose::Walk });
        super::shade(w, feet, facing, pose);
    }
}

pub(crate) fn bot(_: &World, _: usize) -> Option<Input> {
    None
}

#[cfg(test)]
pub(crate) fn waits(_: &World, _: usize) -> bool {
    false
}
