//! 방 4 "지하실"(y 30 → 0). 나선을 내려와 굴로 마을 밑의 방까지 갔다가 되돌아와, 빗장 문으로 나간다. 놀이는 없다.
//!
//! 방은 한 길이다: 키 눈금 앞을 지나 돛천을 들추고, 침상 곁을 돌아 부러진 비계 앞을 지나, 돌 비탈을 올라 들창에서 끝난다. 거기서 길이 돌아선다. 말과 사람이 설 자리는 `tale.rs`가 정한다.

use std::sync::LazyLock;

use glam::Vec3;

use super::{AXIS, CELLAR, DOOR, ahead, along, begin, beside, cross, curve, end, fence, lane, line, rail, shell, stairs};
use crate::camera::{Shot, View, Way};
use crate::level::{Block, Level, Look};
use crate::rpg::Event;
use crate::story::Scene;
use crate::{Input, RADIUS, World};

/// 이 방의 장치가 기억하는 것.
#[derive(Clone, Default, Debug)]
pub struct Works {
    /// 네 토막을 다 듣고 이제 돌아 나온다. `told`에서 되살린다.
    pub back: bool,
    /// 빗장 문의 상자.
    pub bar: usize,
    /// 돛천이 흘러내린 뒤, 들창을 민 뒤, 빗장을 묻은 석회를 깨기 시작한 뒤의 틱. 0이면 아직이다. 말하느라 규칙이 멈춘 동안에도 흐른다.
    pub veil: u32,
    pub hatch: u32,
    pub pry: u32,
    /// 저마다 등을 풀어 내민 뒤의 틱.
    pub gave: [u32; 2],
    /// 혼자일 때 곁에서 걷는 짝의 발.
    pub mate: Option<Vec3>,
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
pub const ROOM: [[f32; 2]; 2] = [[-114.0, -97.0], [-35.6, -18.0]];
pub const HIGH: f32 = 4.4;
/// 눈금이 있는 앞방의 북쪽 끝.
pub const ANTE: f32 = -30.2;
/// 앞방과 침상 사이의 벽이 선 x와, 거기 돛천을 건 어귀의 북쪽과 남쪽 끝, 인방의 높이.
pub const CANVAS: f32 = -103.0;
pub const OPENING: [f32; 2] = [-26.6, -20.2];
pub const LINTEL: f32 = 3.35;
/// 돌 비탈의 가운데 x와 반폭, 오르기 시작하는 z와 다 오른 z, 다 오른 높이.
pub const RAMP: [f32; 2] = [-112.3, 1.25];
pub const CLIMB: [f32; 2] = [-29.4, -21.2];
pub const LANDING: f32 = 3.9;
/// 들창의 가운데. 그 위가 마을의 땅이다.
pub const HATCH: Vec3 = Vec3::new(-112.3, 6.0, -20.2);
/// 침상 둘의 머리의 x. 1P의 것이 먼저다.
pub const BEDS: [f32; 2] = [-105.5, -107.5];
/// 북쪽 벽에 기대 모은 비계의 서쪽과 동쪽 끝, 앞으로 나온 z.
pub const WRECK: [f32; 3] = [-108.8, -104.4, -34.4];
/// 빗장 앞칸의 서쪽과 동쪽, 북쪽과 남쪽 끝. 빗장 문은 남쪽 벽의 동쪽 끝에 있다.
pub const HALLWAY: [[f32; 2]; 2] = [[-56.0, -45.2], [-27.0, -16.0]];
/// 빗장 문의 서쪽과 동쪽 끝. 앞칸 남쪽 벽에 났다.
pub const BARS: [f32; 2] = [-49.3, -45.2];
pub const BARHEAD: f32 = 3.15;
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
/// 눈금 앞을 지나 돛천을 들추고, 침상의 발치를 돌아 비계 앞을 지나, 비탈의 밑으로 간다.
const LOOP: [[f32; 2]; 10] = [[-99.6, -25.0], [-101.0, -23.9], [-103.2, -23.5], [-105.8, -24.6], [-107.0, -27.4], [-107.45, -30.9], [-108.4, -31.85], [-109.7, -32.2], [-111.0, -31.85], [-111.9, -30.9]];
/// 비탈에서 내려와 돛천을 지나 굴로 간다. 들어온 길보다 침상에서 멀다.
const LEAVE: [[f32; 2]; 7] = [[-112.3, -31.6], [-111.6, -33.0], [-110.0, -33.7], [-107.2, -33.0], [-105.4, -26.8], [-103.0, -24.3], [-99.6, -25.6]];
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

/// 비탈의 바닥. `z`에서의 높이까지 적었다.
pub fn ramp(z: f32) -> Vec3 {
    at([RAMP[0], z]) + Vec3::Y * LANDING * ((z - CLIMB[0]) / (CLIMB[1] - CLIMB[0])).clamp(0.0, 1.0)
}

pub static LINES: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| {
    let turn = [[-54.0, -26.0], [-50.6, -25.0], [-48.8, -22.4], [-50.0, -19.8]].map(at);
    let rest: Vec<Vec3> = turn[1..].iter().copied().chain(TUNNEL.map(at)).chain(LOOP.map(at)).chain([ramp(-30.4)]).collect();
    vec![line(SPIRAL.iter().copied().chain(curve(&[vec![turn[0]], rest].concat(), 8).into_iter().skip(1)).chain([CLIMB[0], CLIMB[1], HATCH.z].map(ramp)).collect())]
});
/// 빗장 문에서 밑둥까지의 길.
pub fn gate() -> Vec<Vec3> {
    curve(&BARRED.map(at), 8)
}

/// 들창에서 돌아 내려와 굴을 되짚어 빗장 문을 지난다.
pub static BACK: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| {
    let road: Vec<Vec3> = [ramp(-30.4)].into_iter().chain(LEAVE.into_iter().chain(TUNNEL.into_iter().rev().take(5)).chain([[-54.6, -19.3], [-51.0, -20.1]]).chain(BARRED).map(at)).collect();
    vec![line([HATCH.z, CLIMB[1], CLIMB[0]].map(ramp).into_iter().chain(curve(&road, 8)).collect())]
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
    vec![at([-46.4, -25.4]), at([-103.9, -19.2])]
}

pub(crate) fn lamps() -> Vec<Vec3> {
    // 나선의 등은 벽 쪽에, 굴의 등은 난간의 건너편에 걸린다.
    let bored = along(&BORED, 8.6, 1.4);
    along(&SPIRAL, 8.6, -1.4).into_iter().chain(bored).chain([at([-46.0, -20.6]), at([-97.6, -18.6]), at([-103.9, -28.2]), at([-110.4, -28.6]), at([-113.2, -18.7]) + Vec3::Y * LANDING, at([-43.9, -13.0])]).collect()
}

const SHOT: Shot = Shot { back: 6.0, up: 2.6, ahead: 4.0, aim: 1.0, lens: 66.0, solid: true };
/// 굴과 지하실에서는 천장 밑에 든다.
const UNDER: Shot = Shot { back: 5.0, up: 1.7, ahead: 4.0, aim: 0.9, lens: 66.0, solid: true };

/// 굴과 방에서 길을 따르는 화면을 맨 앞에 놓는다.
fn sight(l: &mut Level, lines: &'static [[Vec<Vec3>; 2]]) {
    l.shot(at([ROOM[0][0] - 2.0, -40.0]) - Vec3::Y * 3.0, at([-41.0, 0.0]) + Vec3::Y * 7.0, View::Chase { way: Way::Stairs(lines), shot: UNDER });
    l.floor_mut().zones.rotate_right(1);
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
    // 나선에서 앞칸으로 나오는 어귀의 두 귀와, 앞칸에서 굴로 드는 어귀의 두 귀.
    for [from, to] in EARS {
        let ends = [from, to].map(at);
        let rot = glam::Quat::from_rotation_arc(Vec3::X, (ends[1] - ends[0]).normalize());
        l.blocks.push(Block { center: ends[0].midpoint(ends[1]) + Vec3::Y * DOOR / 2.0, half: v(ends[0].distance(ends[1]) / 2.0, DOOR / 2.0, 0.2), rot, look: Look::Stage });
    }
    // 빗장 문 위의 인방. 굴의 천장과 앞칸의 천장 사이로 빠지지 않는다.
    wall(l, [BARS[0] - 0.4, BARS[1] + 0.4], [south, south + 0.7], [BARHEAD, DOOR + 0.4]);
    wall(l, BARS, [south, south + 0.4], [0.0, BARHEAD]);
    l.floor_mut().fort.cellar.bar = l.blocks.len() - 1;
    let gate = gate();
    lid(l, &gate[5..], HALF[2] + 0.4);
    lane(l, &gate, HALF[2]);
    for side in [HALF[2], -HALF[2]] {
        fence(l, &gate[8..], side, BORE);
    }
    let [[west, east], [north, south]] = ROOM;
    wall(l, [west, east], [north, south], [-0.4, 0.0]);
    wall(l, [west - 0.5, west], [north, south], [0.0, HATCH.y]);
    wall(l, [west, CANVAS + 0.4], [north - 0.5, north], [0.0, HATCH.y]);
    wall(l, [CANVAS, east], [ANTE - 0.5, ANTE], [0.0, HIGH]);
    wall(l, [west, east], [south, south + 0.5], [0.0, HATCH.y]);
    wall(l, [east, east + 0.5], [ANTE, -28.8], [0.0, HIGH]);
    wall(l, [east, east + 0.5], [-25.2, south], [0.0, HIGH]);
    wall(l, [east, east + 0.5], [-28.8, -25.2], [BORE + 0.2, HIGH]);
    // 돛천을 건 어귀.
    wall(l, [CANVAS, CANVAS + 0.4], [north, OPENING[0]], [0.0, HIGH]);
    wall(l, [CANVAS, CANVAS + 0.4], [OPENING[1], south], [0.0, HIGH]);
    wall(l, [CANVAS, CANVAS + 0.4], OPENING, [LINTEL, HIGH]);
    // 비탈 위만 천장이 마을의 땅까지 높다.
    let edge = RAMP[0] + RAMP[1];
    wall(l, [edge + 0.4, east], [north, south], [HIGH, HIGH + 0.4]);
    wall(l, [edge + 0.4, edge + 0.8], [north, south], [HIGH + 0.4, HATCH.y]);
    wall(l, [west, edge + 0.8], [north, south], [HATCH.y, HATCH.y + 0.4]);
    // 속을 채운 비탈과 그 옆의 나무 난간.
    let slope = [CLIMB[0] - 0.4, CLIMB[0], CLIMB[1], south].map(ramp);
    lane(l, &slope[1..], RAMP[1] + 0.25);
    for n in 0..8 {
        let [a, b] = [n, n + 1].map(|n| CLIMB[0] + (south - CLIMB[0]) * n as f32 / 8.0);
        if ramp(a).y > 0.2 {
            wall(l, [west, edge], [a, b], [0.0, ramp(a).y - 0.15]);
        }
    }
    let rails: Vec<Vec3> = [CLIMB[0] + 2.8, CLIMB[1], south].map(|z| ramp(z) + Vec3::X * RAMP[1]).into();
    rail(l, &rails, 0.9);
    for x in BEDS {
        wall(l, [x - 0.5, x + 0.5], [south - 2.2, south], [0.0, 0.5]);
    }
    wall(l, [WRECK[0], WRECK[1]], [north, WRECK[2]], [0.0, 2.4]);
    stairs(l, CELLAR, &LINES, SHOT);
    sight(l, &LINES);
}

/// 다 끝나 멎은 장치의 틱.
const DONE: u32 = 600;
/// 석회를 깨는 틱과, 빗장을 벗기고 두 문짝이 다 젖혀지기까지의 틱.
pub const PRIED: u32 = 60;
pub const OPENED: u32 = 130;

/// 이미 들은 토막이 바꿔 놓은 것을 되살린다. 이어 할 때 층을 짓자마자 부른다.
pub(crate) fn recall(l: &mut Level, told: &[Scene]) {
    let heard = |n: u8| told.contains(&Scene::Cellar(n));
    let works = &mut l.floor_mut().fort.cellar;
    for (clock, n) in [(&mut works.veil, 1), (&mut works.hatch, 3)] {
        *clock = if heard(n) { DONE } else { *clock };
    }
    if (0..4).all(heard) {
        works.pry = DONE;
        let bar = works.bar;
        l.blocks[bar].center.y -= 60.0;
        turn_back(l);
    }
}

fn turn_back(l: &mut Level) {
    if !std::mem::replace(&mut l.floor_mut().fort.cellar.back, true) {
        sight(l, &BACK);
        // 비탈을 내려올 때 등 뒤의 비탈은 발보다 높다. 눈이 돌바닥에 닿지 않게 더 올라간다.
        // 들창 밑은 천장이 낮아 눕혀 본다.
        for (north, up) in [(ROOM[1][0], 3.6), (CLIMB[1] - 1.6, 1.0)] {
            l.shot(at([ROOM[0][0], north]), at([-109.0, ROOM[1][1]]) + Vec3::Y * HATCH.y, View::Chase { way: Way::Stairs(&BACK), shot: Shot { up, ..UNDER } });
            l.floor_mut().zones.rotate_right(1);
        }
    }
}

/// 움직이기 시작한 것을 한 틱씩 보낸다. 말하는 동안에는 `tale::perform`이 부른다.
pub(super) fn run(works: &mut Works) {
    for clock in [&mut works.veil, &mut works.hatch, &mut works.pry] {
        *clock = if *clock > 0 { (*clock + 1).min(DONE) } else { 0 };
    }
}

/// 방의 천 앞에 온 사람이 돛천을 건드렸는지. 삭은 천은 손만 닿아도 흘러내린다.
fn brushed(p: &crate::Player) -> bool {
    p.pos.x < at([CANVAS + 1.5, 0.0]).x
}

pub(crate) fn step(w: &mut World) {
    let floor = w.level.floor_mut();
    run(&mut floor.fort.cellar);
    let works = floor.fort.cellar.clone();
    let near = |w: &World, far: f32| w.players.iter().flatten().any(|p| p.pos.distance(at([-47.4, -18.0])) < far);
    if works.veil == 0 && w.players.iter().flatten().any(brushed) {
        w.level.floor_mut().fort.cellar.veil = 1;
        w.notify(Event::Cue(32), at([CANVAS, -23.7]) + Vec3::Y * LINTEL);
    }
    // 이야기를 끈 시험에서는 하나가 들창 밑까지 가고 둘이 다 방에 들면 다 들은 것으로 친다.
    let inside = |p: &crate::Player| p.pos.x < at([-98.0, 0.0]).x;
    let heard = if w.story { (0..4).all(|n| w.told.contains(&Scene::Cellar(n))) } else { w.players.iter().flatten().any(|p| below(p.pos - Vec3::Y * RADIUS)) && w.players.iter().flatten().all(inside) };
    if !works.back && heard {
        w.level.floor_mut().fort.cellar.hatch = works.hatch.max(1);
        turn_back(&mut w.level);
        // 들창 밑에서 돌아선다. 화면은 말하던 데에서 잘려 온다.
        for p in w.players.iter_mut().flatten() {
            p.facing = ahead(w.level.floor.as_ref().expect("층 안이다"), p.pos);
            p.vel = Vec3::ZERO;
        }
        w.cut_cameras();
    }
    // 앞서간 장여가 문 앞에 닿거나, 사람이 문 가까이 오면 석회를 깬다.
    if works.back && works.pry == 0 && (near(w, 9.0) || super::tale::arrived(w)) {
        w.level.floor_mut().fort.cellar.pry = 1;
    }
    let door = at([(BARS[0] + BARS[1]) / 2.0, HALLWAY[1][1]]);
    match works.pry {
        2 | 22 | 43 => w.notify(Event::Cue(33), door + Vec3::Y * 1.3),
        PRIED => w.notify(Event::Cue(34), door + Vec3::Y * 0.4),
        n if n == PRIED + 14 => w.notify(Event::Cue(35), door + Vec3::Y * 1.6),
        OPENED => w.level.blocks[works.bar].center.y -= 60.0,
        // 아직 굳은 문 안쪽에서는 누가 천천히 돌을 쫀다.
        0 if w.tick.is_multiple_of(96) && near(w, 14.0) => w.notify(Event::Cue(36), door + Vec3::new(1.0, 1.0, 6.0)),
        _ => {}
    }
    if works.pry >= OPENED {
        cross(w, CELLAR);
    }
}

/// 발이 `feet`인 사람이 들창 밑에 섰는지.
pub(super) fn below(feet: Vec3) -> bool {
    let off = feet - AXIS[CELLAR];
    off.x < RAMP[0] + RAMP[1] + 0.3 && off.z > CLIMB[1] - 2.0 && off.y > LANDING - 0.9
}

/// 돌아온 사람이 아직 굳은 문 앞에서 기다리는지.
fn halted(w: &World, i: usize) -> bool {
    let works = &w.level.floor.as_ref().expect("층 안이다").fort.cellar;
    works.back && works.pry < OPENED && w.players[i].as_ref().is_some_and(|p| p.pos.distance(at([-47.4, -17.0])) < 2.2)
}

pub(crate) fn bot(w: &World, i: usize) -> Option<Input> {
    // 먼저 오른 사람은 들창 밑에서 짝을 기다린다.
    let up = |p: &crate::Player| below(p.pos - Vec3::Y * RADIUS);
    let early = !w.level.floor.as_ref().expect("층 안이다").fort.cellar.back && w.players[i].as_ref().is_some_and(up);
    (halted(w, i) || early).then_some(Input::IDLE)
}

#[cfg(test)]
pub(crate) fn waits(w: &World, i: usize) -> bool {
    halted(w, i)
}

#[cfg(test)]
mod tests {
    use super::super::tests::{ALL, places, wake};
    use super::*;
    use crate::Place;
    use crate::keep::tale::{SNAPS, frame};

    /// 한 틱. 말하는 동안에는 봇이 단추로 넘기고, `hurry`면 대시만 눌러 댄다.
    fn go(w: &mut World, tick: u32, hurry: bool) {
        let press = tick.is_multiple_of(8);
        let input = |w: &World, i: usize| if w.talk.is_some() { Input { jump: press && !hurry, dash: press && hurry, ..Input::IDLE } } else { w.bot(i) };
        w.step([input(w, 0), input(w, 1)]);
    }

    fn whole(w: &World) -> bool {
        (0..4).all(|n| w.told.contains(&Scene::Cellar(n))) && w.named() && w.swapped()
    }

    /// 등은 한 번만 손을 바꾸고, 침묵에서 줄은 한 번만 끊어진다. 단추를 눌러 대도 침묵은 줄지 않는다.
    #[test]
    fn lamps_change_hands_once() {
        for (players, hurry) in ALL.into_iter().flat_map(|p| [(p, false), (p, true)]) {
            let mut w = wake(players, 9, 0.0);
            w.story = true;
            let (mut snaps, mut swaps, mut hush, mut old) = (0, 0, 0, false);
            for tick in 0..60 * 200 {
                if w.room() != Some(CELLAR) {
                    break;
                }
                go(&mut w, tick, hurry);
                snaps += u32::from(w.quiet() == Some(SNAPS));
                hush += u32::from(w.quiet().is_some());
                swaps += u32::from(w.swapped() != old);
                old = w.swapped();
            }
            assert!(whole(&w) && w.room() != Some(CELLAR), "{players:?} {hurry} {:?} {:?}", w.told, places(&w));
            assert!((snaps, swaps) == (1, 1) && hush > 180, "{players:?} {hurry} {snaps} {swaps} {hush}");
        }
    }

    /// 어느 토막의 어디에서 멈추고 이어 해도 그 토막을 처음부터 다시 듣고, 앞의 것은 잃지 않는다.
    #[test]
    fn a_scene_cut_short_is_told_again() {
        for (n, line) in (0..4).flat_map(|n| [(n, 1), (n, 3)]) {
            let mut w = wake(&[0], 9, 0.0);
            w.party.cleared.extend([Place::Roof, Place::Belfry, Place::Glass]);
            w.story = true;
            let here = |w: &World| w.talk.as_ref().is_some_and(|t| t.scene == Scene::Cellar(n) && t.at() >= line);
            for tick in 0..60 * 120 {
                if here(&w) {
                    break;
                }
                go(&mut w, tick, false);
            }
            assert!(here(&w), "{n} {line}");
            let mut again = World::new(Level::of(Place::Hub));
            assert!(again.restore(&w.save()));
            again.story = true;
            again.join(0);
            assert!(!again.told.contains(&Scene::Cellar(n)) && (0..n).all(|k| again.told.contains(&Scene::Cellar(k))), "{n} {:?}", again.told);
            for tick in 0..60 * 200 {
                if again.room() != Some(CELLAR) {
                    break;
                }
                go(&mut again, tick, false);
            }
            assert!(whole(&again) && again.room() == Some(super::super::FOOT), "{n} {line} {:?} {:?}", again.told, places(&again));
        }
    }

    /// 말하는 도중에 하나가 나가거나 들어와도 토막은 끝까지 가고, 남은 사람은 문을 나선다.
    #[test]
    fn a_partner_may_come_and_go_while_they_talk() {
        for (n, gone, joins) in (0..4).flat_map(|n| [(n, 0, false), (n, 1, false), (n, 1, true)]) {
            let mut w = wake(if joins { &[0] } else { &[0, 1] }, 9, 0.0);
            w.story = true;
            let mut done = false;
            for tick in 0..60 * 240 {
                if w.room() != Some(CELLAR) {
                    break;
                }
                if !done && w.talk.as_ref().is_some_and(|t| t.scene == Scene::Cellar(n) && t.at() >= 2) {
                    done = true;
                    if joins { w.join(gone) } else { w.leave(gone) }
                }
                go(&mut w, tick, false);
            }
            assert!(done && whole(&w) && w.room() != Some(CELLAR), "{n} {gone} {joins} {:?} {:?}", w.told, places(&w));
        }
    }

    /// 돌아 나온 사람이 빗장 문 앞에서 오래 서 있지 않는다.
    #[test]
    fn waits_are_short() {
        for players in ALL {
            let (mut w, mut wait) = (wake(players, 9, 0.0), 0);
            while w.room() == Some(CELLAR) {
                wait += u32::from(halted(&w, players[0]));
                w.step([w.bot(0), w.bot(1)]);
            }
            assert!(wait <= 300, "{players:?} {wait}");
        }
    }

    /// 말하는 화면의 눈은 벽 속에 있지 않다. 들창의 틈에 댄 눈만 문틀 사이에 있다.
    #[test]
    fn shots_stand_in_the_open() {
        let w = wake(&[0], 9, 0.0);
        for (n, line, waiting) in (0..4).flat_map(|n| (0..8).flat_map(move |l| [(n, l, false), (n, l, true)])).filter(|s| (s.0, s.1 < 2, s.2) != (3, true, false)) {
            let Some(f) = frame(Scene::Cellar(n), line, waiting) else { continue };
            for eye in f.eye {
                let eye = AXIS[CELLAR] + eye;
                let wall = w.level.blocks.iter().find(|b| b.solid() && b.push_out(eye, 0.1).is_some());
                assert!(wall.is_none(), "{n} {line} {waiting} {} {:?}", eye - AXIS[CELLAR], wall.map(|b| b.center - AXIS[CELLAR]));
            }
        }
    }
}
