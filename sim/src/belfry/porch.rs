//! 방1 "벙어리 종의 현관"(구역 0, y 0 → 7)과, 꼭대기를 돌아 윗문으로 돌아온 길.
//!
//! 무너진 둑길을 갈고리로 건너 탑에 든다. 종을 사이에 두고 두 계단이 갈라져 오르고 M1에서 만난다.
//! 두 계단의 끝은 천장의 한 축에 반대로 감겨 있어 하나가 서면 다른 하나가 눕는다. 1P의 태엽은 오른쪽을, 2P의 태엽은 왼쪽을 세운다.
//! 계단마다 발치의 가로대가 함께 오르내려, 누운 계단으로는 들지 못한다. 축이 오른쪽 끝까지 감겨야 멈춤쇠에 힘이 실린다.
//! 짝이 밑이나 위에서 오래 쉬면 남은 사람의 태엽 하나가 축을 감고, 선 계단이 기다려도 오지 않는 짝의 태엽까지 같은 사슬로 젖힌다.
//! 다 오르면 함께 쥐었다 놓아 멈춤쇠를 뺀다. 추도 소리도 없는 종이 제 무게로 내려앉으며 같은 사슬로 윗문의 창살을 든다.
//! 돌아와서는 `R` 윗마루로 내려서서 그때 세운 계단을 내려가, 바닥을 가로질러 큰 문으로 간다. 큰 종이 탑을 친 충격에 무게추가 떨어져 그 문이 들린다.

use std::sync::LazyLock;

use glam::{Quat, Vec3};

use super::{AXIS, BRIDGES, FLIGHT, HALF, IN, LANE, PEAL, PORCH, SHAFT, STAIR, STOREY, UPPER, WALL, arc, between, bridge, cross, curve, deck, flight, lanes, line, meet, polar, shell, spot, stairs, turn};
use crate::camera::{Act, Shot, View, Way, Zone};
use crate::clock::arbor::{self, Arbor, COCKED, Lone, Turn};
use crate::glass::PATIENCE;
use crate::level::{Block, Hook, Level, Look, SwitchKind};
use crate::rooms::Bot;
use crate::roof::{THICK, board, lie};
use crate::rpg::{Event, Skill};
use crate::turn::Motion;
use crate::{Input, RADIUS, World};

/// 이 방의 장치가 기억하는 것.
#[derive(Clone, Default, Debug)]
pub struct Works {
    pub arbor: Arbor,
    /// 축이 간 만큼. 0이면 왼쪽 계단이, 1이면 오른쪽 계단이 서 있다.
    pub fold: f32,
    /// 오른쪽 계단이 다 선 채로 흐른 틱.
    stood: u32,
    /// 밑에 남은 짝이 쉬어 위의 한 사람이 축을 맡았다. 짝이 깨어나도 올라올 때까지 이어 간다.
    helped: bool,
    /// 두 계단(오른쪽, 왼쪽)과 큰 종의 벌.
    pub flights: [usize; 2],
    pub bell: usize,
    /// 두 계단의 발치를 막는 가로대의 벌.
    pub bars: [usize; 2],
    /// 꼭대기를 돌아온 뒤의 화면으로 바꿨다.
    pub back: bool,
    /// 종이 받침에 앉은 다음이나, 돌아온 다음 흐른 틱.
    pub since: u32,
}

/// 갈고리를 배우는 구슬의 스위치 번호.
const ORB: usize = 0;
/// 멈춤쇠의 스위치 번호. 빠지면 종이 내려앉는다.
pub(super) const PAWL: usize = 1;
/// 눕힌 계단을 다 세우는 틱과, 종이 다 내려앉는 틱.
pub const FOLD: u32 = 120;
pub const SINK: u32 = 210;
/// 앉은 종과 다 열린 윗문을 보고 나서 문을 건너기까지의 틱.
const SETTLE: u32 = 36;
/// 종의 반지름과, 입이 처음 매달린 높이와 내려앉은 높이.
pub const BELL: f32 = 2.4;
pub const HANGS: [f32; 2] = [7.8, 0.8];
/// 큰 문을 마주 볼 때까지 무게추가 버티는 틱과, 화면이 그리로 옮겨 간 다음 받침대가 미끄러지는 틱과, 큰 문이 다 들린 틱.
pub const LOOSE: u32 = 20;
pub const SLIP: u32 = 66;
pub const LIFTED: u32 = 114;
/// 천장의 축이 걸린 높이.
pub const SHAFT_AT: f32 = 12.3;
/// 태엽 손잡이의 자리(반지름, 각). 1P의 것이 오른쪽 나선 쪽이다.
pub const KEYS: [[f32; 2]; 2] = [[18.6, -11.5], [18.6, 11.5]];
/// 여섯 앞치마를 건 틀의 가운데(반지름, 각). 두 문을 보는 줄에서 비켜 있다.
pub const RACK: [f32; 2] = [9.0, 214.0];
/// 계단의 경첩의 높이와, 거기서 디디는 면까지의 두께.
const HINGE: f32 = 0.05;
const DEEP: f32 = 0.40;
/// 회랑(각, 각, 높이)과 계단이 시작하는 각과 높이. 오른쪽 나선의 것이다.
pub const LANES: [[f32; 3]; 1] = [[270.0, 360.0, 7.0]];
pub const FLIGHTS: [[f32; 2]; 1] = [[222.0, 0.0]];
/// 윗문 밑에서 회랑이 벽까지 넓은 데의 두 각.
pub const BROAD: [f32; 2] = [285.0, 330.0];
/// 둑길의 반폭과, 끊긴 데의 두 끝과, 그 사이의 고리.
pub const BANK: f32 = 2.4;
const NEAR: Vec3 = Vec3::new(-53.0, 0.0, 8.0);
const FAR: Vec3 = Vec3::new(-29.5, 0.0, -1.5);
pub const RING: Vec3 = Vec3::new(-39.5, 6.5, 2.5);

/// 둑길의 두 토막. 끊긴 데의 바깥과 안쪽이다.
pub static BANKS: LazyLock<[Vec<Vec3>; 2]> = LazyLock::new(|| {
    let on = |points: &[Vec3]| curve(&points.iter().map(|p| AXIS[PORCH] + *p).collect::<Vec<_>>(), 6);
    let v = Vec3::new;
    [on(&[v(-62.0, 0.0, 17.5), v(-58.5, 0.0, 12.0), NEAR]), on(&[FAR, v(-26.0, 0.0, -1.7), v(-22.0, 0.0, -0.5), v(-18.0, 0.0, 0.0)])]
});

/// 계단의 길이와, 다 섰을 때 기운 각(라디안). 경첩에서 층계참의 끝까지다.
pub static STAND: LazyLock<[f32; 2]> = LazyLock::new(|| {
    let [foot, top] = flight(PORCH, 1.0, FLIGHTS[0][0], HINGE);
    let (run, rise) = ((top - foot).with_y(0.0).length(), STOREY - HINGE);
    let long = (run * run + rise * rise - DEEP * DEEP).sqrt();
    [long, rise.atan2(run) - DEEP.atan2(long)]
});

/// `side`쪽 계단이 `up`(0..1)만큼 섰을 때 경첩의 자리와 돌린 만큼. x가 오르는 쪽이고 디디는 면은 0.4 위다.
pub fn stand(side: f32, up: f32) -> (Vec3, Quat) {
    let ends = flight(PORCH, side, FLIGHTS[0][0], HINGE);
    (ends[0], lie(ends.map(|p| p.with_y(0.0))).1 * Quat::from_rotation_z(STAND[1] * up))
}

/// 계단 발치에 괸 디딤판의 두 끝. 누운 계단의 턱을 덮는다.
pub fn wedge(side: f32) -> [Vec3; 2] {
    let (foot, rot) = stand(side, 0.0);
    [foot - rot * Vec3::X * 1.9 - Vec3::Y * HINGE, foot - rot * Vec3::X * 0.1 + Vec3::Y * DEEP]
}

/// 누운 계단의 발치를 막는 가로대. 경첩에서 이만큼 앞에 있고, 안쪽의 기둥에 물려 이만큼 높이 뻗는다. `down`이 0이면 치켜들렸다.
pub fn bar(side: f32, down: f32) -> (Vec3, Quat) {
    let (foot, rot) = stand(side, 0.0);
    (foot.with_y(0.0) + rot * Vec3::new(-2.25, 0.95, -2.5 * side), rot * Quat::from_rotation_x(-side * RAISED * (1.0 - down)))
}
/// 가로대가 다 들린 각(라디안).
const RAISED: f32 = 1.45;

/// 둑길에서 갈려 오르는 두 길. 혼자면 왼쪽으로 간다.
pub static LINES: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| {
    let [out, near] = &*BANKS;
    [-1.0, 1.0].map(|side| {
        let a = |a: f32| side * a;
        let [foot, lip] = wedge(side);
        let top = flight(PORCH, side, FLIGHTS[0][0], 0.0)[1];
        let mut road = [out.clone(), near.clone()].concat();
        // 문에서 곧장 들어와 눈까지 벽을 지난 다음에 갈라져야 화면이 벽 속에서 돌지 않는다. 계단에는 가로대를 마주 보고 든다.
        road.push(spot(PORCH, 16.0, 180.0, 0.0));
        road.extend(curve(&[[12.6, 180.0], [11.9, 185.0], [12.6, 192.0], [14.8, 201.0], [17.2, 208.5]].map(|[r, at]| spot(PORCH, r, a(at), 0.0)), 5));
        road.extend([foot, lip, top]);
        road.extend(arc(PORCH, LANE, [a(FLIGHTS[0][0] + FLIGHT + 2.0), a(346.0)], [7.0; 2]));
        road.push(spot(PORCH, WALL, 0.0, 7.0));
        line(road)
    }).into()
});
pub static ROAD: LazyLock<&'static [Vec3]> = LazyLock::new(|| &LINES[0][0]);

/// 저마다의 화면이 따르는 두 길. 앞의 것이 제 길이고 뒤의 것은 짝의 길이다. 뒤의 둘은 짝의 계단이 누웠을 때의 것이라, 그 발치에서 돌아 나와 제 계단으로 간다.
static ROUTES: LazyLock<[[[Vec<Vec3>; 2]; 2]; 4]> = LazyLock::new(|| std::array::from_fn(|n| {
    let (mine, side) = (n % 2, [-1.0, 1.0][n % 2]);
    let own = LINES[mine].clone();
    let up = |n: usize, side: f32| { let foot = wedge(side)[0]; LINES[n][0].iter().copied().skip_while(move |p| p.distance(foot) > 0.01) };
    if n < 2 {
        // 갈림에서는 제 길로 들고, 짝의 계단 앞까지 간 사람만 그 계단을 오른다.
        return [own, line([wait(-side)].into_iter().chain(up(1 - mine, -side)).collect())];
    }
    // 눕는 계단에 실려 그 끝의 회랑 밑까지 갔던 사람도 돌아 나온다.
    let back = [[20.0, -296.0], [16.5, -287.0], [12.6, -270.0], [11.8, -245.0], [12.4, -222.0], [14.2, -206.0], [12.4, -194.0], [11.2, 180.0], [12.4, 192.0], [14.8, 201.0], [17.2, 208.5]];
    [own, line(curve(&back.map(|[r, a]| spot(PORCH, r, side * a, 0.0)), 5).into_iter().chain(up(mine, side)).collect())]
}));

/// 한 사람이 축을 다 맡았는지.
pub(crate) fn helped(w: &World) -> bool {
    w.lone() || w.level.floor.as_ref().is_some_and(|f| f.belfry.porch.helped)
}

/// `i`가 오를 계단. 0이면 왼쪽, 1이면 오른쪽이다. 한 사람이 축을 맡았으면 서 있는 쪽이다.
pub(crate) fn side(w: &World, i: usize) -> usize {
    let fold = w.level.floor.as_ref().map_or(0.0, |f| f.belfry.porch.fold);
    if w.level.group_on(PAWL, w.tick) { 1 } else if w.solo() { 0 } else if helped(w) { usize::from(fold == 1.0) } else { i }
}

/// `i`의 화면이 따를 길. 둘이면 1P를 왼쪽, 2P를 오른쪽으로 이끌고, 혼자면 왼쪽으로만 이끈다. 종이 내려앉은 뒤로는 오른쪽 계단만 서 있다.
pub(crate) fn lead(w: &World, i: usize, view: View) -> View {
    let (View::Chase { way: Way::Stairs(own), shot }, Some(floor), Some(p)) = (view, &w.level.floor, &w.players[i]) else { return view };
    if !std::ptr::eq(own.as_ptr(), LINES.as_ptr()) {
        return view;
    }
    let mine = side(w, i);
    let other = [floor.belfry.porch.fold, 1.0 - floor.belfry.porch.fold][mine];
    let shut = p.pos.y - RADIUS < 0.6 && (helped(w) || other < 1.0);
    View::Chase { way: Way::Stairs(&ROUTES[mine + if shut { 2 } else { 0 }]), shot }
}

/// 윗문으로 돌아와 큰 문까지.
pub static BACK: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| {
    let at = |[r, a]: [f32; 2]| spot(PORCH, r, a, 0.0);
    let [foot, lip] = wedge(1.0);
    let top = flight(PORCH, 1.0, FLIGHTS[0][0], 0.0)[1];
    // 턱에서 벽을 따라 옆으로 내려선다. 통 쪽으로 곧장 나서면 등이 벽에 닿아 화면이 발밑만 본다.
    let mut road = vec![spot(PORCH, 20.0, UPPER[0], UPPER[1]), spot(PORCH, 19.8, 309.6, UPPER[1]), spot(PORCH, 20.0, 299.4, 7.0), spot(PORCH, 19.0, 294.5, 7.0), spot(PORCH, 17.0, 290.0, 7.0)];
    road.extend(arc(PORCH, LANE, [283.0, 272.0], [7.0; 2]));
    road.extend([top, lip, foot]);
    road.extend(curve(&[[18.0, 210.3], [18.2, 202.0], [17.0, 190.0], [14.2, 174.0], [11.0, 145.0], [9.8, 110.0], [12.0, 60.0], [15.5, 20.0], [21.0, 0.0]].map(at), 6));
    // 턱에서 앞으로 뛰어내린 사람은 돌계단의 옆구리에 막히지 않게 회랑의 가운데로 나온다.
    let mut low = vec![spot(PORCH, 17.4, 326.0, 7.0), spot(PORCH, 17.2, 312.0, 7.0), spot(PORCH, 17.2, 298.0, 7.0)];
    low.extend(road.iter().copied().skip_while(|p| polar(PORCH, *p)[1] > 285.0));
    vec![line(road), line(low)]
});

/// 처음부터 끊긴 데까지는 멀찍이 물러서서 고리와 건너편과 종을 함께 담는다.
const ACROSS: Shot = Shot { back: 9.6, up: 4.7, ..IN };
/// 문을 들어서면 매달린 종과 그 뒤의 윗문이 한눈에 들게 올려다본다.
const LOFTY: Shot = Shot { back: 8.4, up: 2.4, aim: 2.9, ..IN };

/// 0은 둑길, 1은 갈림, 마지막은 돌아온 윗문이다.
pub(crate) fn camps() -> Vec<Vec3> {
    vec![AXIS[PORCH] + Vec3::new(-60.0, 0.0, 15.0), spot(PORCH, 15.1, 180.0, 0.0), spot(PORCH, 16.6, 302.0, 7.0)]
}

pub(crate) fn lanterns() -> Vec<Vec3> {
    vec![AXIS[PORCH] + Vec3::new(-61.6, 0.0, 12.8), spot(PORCH, 19.8, 191.0, 0.0), spot(PORCH, 20.3, 292.0, 7.0)]
}

/// 켜진 등의 발. 두 문의 양옆과 갈림이다.
pub(crate) fn lamps() -> Vec<Vec3> {
    let walls = [(-7.2, 7.0), (7.2, 7.0), (-9.0, 0.0), (9.0, 0.0), (168.0, 0.0), (205.0, 0.0), (152.0, 0.0), (287.0, 7.0), (113.0, 0.0), (67.0, 0.0), (292.0, 0.0)];
    let lanes = [(280.0, 7.0), (80.0, 7.0)];
    walls.map(|(a, y)| spot(PORCH, 20.3, a, y)).into_iter().chain(lanes.map(|(a, y)| spot(PORCH, 17.6, a, y))).collect()
}

pub(crate) fn level(l: &mut Level) {
    let v = Vec3::new;
    let axis = AXIS[PORCH];
    shell(l, PORCH, &[[180.0, 0.0]], |_| 60.0);
    l.disc(axis, WALL + 0.5, 0.0, 2.0);
    // 종이 앉을 받침과 그 위에 매달린 종. 앉은 종은 돌아온 사람의 눈을 가리는 벽이기도 하다.
    l.disc(axis + Vec3::Y * HANGS[1], 2.7, 0.0, HANGS[1]);
    let bell = l.disc(axis + Vec3::Y * (HANGS[0] + 3.6), BELL - 0.25, 0.0, 3.6);
    let bell = l.turning(&bell, Motion::Slide(Vec3::Y * (HANGS[1] - HANGS[0])), spot(PORCH, LANE, 180.0, 0.0));
    l.blocks.push(Block { center: spot(PORCH, RACK[0], RACK[1], 1.0), half: v(0.3, 1.0, 1.7), rot: turn(RACK[1]), look: Look::Stage });
    // 계단의 코는 둘레와 비껴 닿는다. 층계참은 코에 나란한 널로 시작해야 멈췄다 걷는 발이 턱에 걸리지 않는다.
    let [[from, to, high]] = LANES;
    lanes(l, PORCH, &[[from + 3.0, to, high]]);
    let flights = [1.0, -1.0].map(|side| {
        board(l, wedge(side), STAIR, 0.0, Look::Stage);
        let top = flight(PORCH, side, FLIGHTS[0][0], 0.0)[1];
        board(l, [top, top + stand(side, 0.0).1 * Vec3::X * 1.6], STAIR + 0.4, 0.0, Look::Stage);
        let ends = [from + 3.0, from + 8.0].map(|a| a * side);
        deck(l, PORCH, [LANE - HALF - 0.6, LANE + HALF + 0.6], [ends[0].min(ends[1]), ends[0].max(ends[1])], high);
        // 왼쪽은 선 채로, 오른쪽은 누운 채로 시작한다.
        let up = if side < 0.0 { 1.0 } else { 0.0 };
        let (foot, rot) = stand(side, up);
        let half = v(STAND[0] / 2.0, THICK / 2.0, STAIR);
        l.blocks.push(Block { center: foot + rot * v(half.x, DEEP - half.y, 0.0), half, rot, look: Look::Stage });
        let motion = Motion::Turn { at: foot, axis: stand(side, 0.0).1 * Vec3::Z, angle: STAND[1] * side };
        l.turning(&[l.blocks.len() - 1], motion, spot(PORCH, LANE, 180.0, 0.0))
    });
    let bars = [1.0, -1.0].map(|side| {
        let (at, rot) = bar(side, side.max(0.0));
        l.blocks.push(Block { center: at + rot * v(0.0, -0.3, 2.5 * side), half: v(0.1, 0.65, 2.4), rot, look: Look::Unseen });
        l.turning(&[l.blocks.len() - 1], Motion::Turn { at, axis: stand(side, 0.0).1 * Vec3::X, angle: -RAISED }, spot(PORCH, LANE, 180.0, 0.0))
    });
    let works = &mut l.floor_mut().belfry.porch;
    (works.flights, works.bell, works.bars) = (flights, bell, bars);
    bridge(l, PORCH, 1, SHAFT);
    // 윗문의 턱과, 거기서 내려서는 윗마루. 회랑이 벽까지 넓다.
    deck(l, PORCH, [LANE + HALF, WALL + 0.2], BROAD, 7.0);
    l.blocks.push(Block { center: spot(PORCH, 20.2, UPPER[0], 8.0), half: v(1.2, 1.0, 1.9), rot: turn(UPPER[0]), look: Look::Stage });
    // 턱의 옆에 붙은 다섯 단의 돌계단. 규칙에서는 비탈이고 속이 찼다.
    let beside = |far: f32, y: f32| spot(PORCH, 19.8, UPPER[0], 7.0 + y) + turn(UPPER[0]) * v(0.0, 0.0, far);
    board(l, [beside(5.5, 0.0), beside(1.9, 2.0)], 1.6, 0.0, Look::Stage);
    l.blocks.push(Block { center: beside(2.9, 0.4), half: v(1.6, 0.4, 1.0), rot: turn(UPPER[0]), look: Look::Stage });
    for bank in &*BANKS {
        for pair in bank.windows(2) {
            let n = board(l, [pair[0], pair[1]], BANK, 0.25, Look::Stage);
            // 둑은 골짜기 바닥에서부터 쌓여 있다.
            let b = &mut l.blocks[n];
            (b.half.y, b.center.y) = (6.0, -6.0);
        }
    }
    l.hooks.push(Hook { pos: axis + RING, group: None });
    l.switch(SwitchKind::Orb(Skill::Hook), ORB, axis + v(-58.0, 1.4, 11.3));
    // 멈춤쇠. 규칙만 있고 그림은 축에 있다.
    l.switch(SwitchKind::Landing, PAWL, axis + v(0.0, SHAFT_AT, 0.0));
    // 고리를 타고 건너는 동안에는 눈이 둑길 뒤에 남아 고리와 건너편과 문을 함께 담는다. 몸을 따라가면 탑의 벽만 찬다.
    // 기중기의 기둥은 눈과 몸 사이에 들지 않게 왼쪽에 둔다. 보는 쪽이 곧 앞이라, 앞만 눌러도 건너편의 가운데로 떨어지는 쪽을 본다. 몸이 높이 뜨므로 위쪽 상태판에 숨지 않게 위를 넉넉히 비추고, 건너편에 발이 닿으면 다시 등 뒤로 온다.
    let away = |from: Vec3, to: Vec3, eye: [Vec3; 2], look: [Vec3; 2]| View::Rail { run: [axis + from, axis + to], eye: eye.map(|p| axis + p), look: look.map(|p| axis + p), lens: 66.0 };
    let swing = away(NEAR, FAR, [v(-62.5, 7.0, 13.5), v(-46.0, 10.0, 10.0)], [v(-30.0, 9.0, 0.0), v(-21.0, 17.0, 4.9)]);
    // 튀어 오른 몸은 탑의 벽까지 가서 곧게 떨어진다. 그래서 높이를 따라 옮긴다.
    let fall = away(v(-30.0, 11.5, 0.0), v(-23.5, 0.5, 0.0), [v(-46.0, 10.0, 10.0), v(-38.0, 6.0, 1.0)], [v(-21.0, 17.0, 4.9), v(-21.0, 3.5, 4.9)]);
    for (low, high, view) in [(v(-53.5, -6.0, -14.0), v(-30.5, 40.0, 20.0), swing), (v(-30.5, 1.6, -14.0), v(-21.0, 40.0, 14.0), fall)] {
        l.floor_mut().zones.push(Zone { low: axis + low, high: axis + high, view, act: Act::Keep });
    }
    meet(l, PORCH, 1);
    // 갈림에 들기 전에는 어느 쪽을 보고 있었든 탑 안이 앞이다.
    l.shot(axis + v(-24.0, -3.0, -3.0), axis + v(-12.6, 9.0, 3.0), View::Chase { way: Way::Line(Vec3::X), shot: LOFTY });
    l.shot(axis + v(-12.6, -3.0, -7.0), axis + v(-9.0, 3.0, 7.0), View::Chase { way: Way::Stairs(&LINES), shot: LOFTY });
    l.shot(v(-10.0, -12.0, -60.0), v(axis.x - WALL - 1.0, 60.0, 60.0), View::Chase { way: Way::Stairs(&LINES), shot: ACROSS });
    stairs(l, PORCH, &LINES, IN);

    // 묶인 문에서 켜진 문으로 눈을 들었다가 깨어난 사람의 등 뒤로 돌아온다.
    let wake = camps()[0] + Vec3::Y * RADIUS;
    let play = View::Chase { way: Way::Stairs(&LINES), shot: ACROSS };
    let play = play.pose(wake, play.dir(wake));
    l.floor_mut().reveals.push((PORCH, View::Rail { run: [Vec3::ZERO; 2], eye: [axis + v(-50.0, 7.5, 8.5), play.eye], look: [axis + v(-23.0, 5.0, 0.0), play.target], lens: play.lens }));
}

/// 두 문의 창살이 들린 만큼(0..1). 윗문은 종이 거의 다 내려앉으면 열린다.
pub fn lifts(w: &World, t: f32) -> [f32; 2] {
    let Some(floor) = &w.level.floor else { return [0.0; 2] };
    let (porch, bell) = (&floor.belfry.porch, &floor.sets[floor.belfry.porch.bell]);
    let sunk = bell.was + (bell.value - bell.was) * t;
    let since = (porch.since as f32 + t - 1.0 - SLIP as f32 - 6.0) / (LIFTED - SLIP - 6) as f32;
    [(sunk / 0.85).min(1.0), if porch.back { since.clamp(0.0, 1.0) } else { 0.0 }]
}

/// 다 올라와 문 앞의 다리에 섰는지.
fn landed(p: &crate::Player) -> bool {
    let [r, a] = polar(PORCH, p.pos);
    p.pos.y - RADIUS > STOREY - 0.6 && r > SHAFT - 0.6 && between(a, BRIDGES[1][0]) < 20.0
}

/// 계단을 벗어나 윗회랑에 올라섰는지.
fn up(p: &crate::Player) -> bool {
    let [r, a] = polar(PORCH, p.pos);
    p.pos.y - RADIUS > STOREY - 0.6 && r > SHAFT - 1.0 && between(a, BRIDGES[1][0]) < 90.0 - 2.0
}

pub(crate) fn step(w: &mut World) {
    if w.level.floor_mut().visited[PEAL] {
        return come_back(w);
    }
    let struck = w.level.group_on(PAWL, w.tick);
    wind(w, struck);
    let works = &w.level.floor_mut().belfry.porch;
    let (fold, flights, bars, bell) = (works.fold, works.flights, works.bars, works.bell);
    // 밑에 누가 있어 멈췄던 계단과 가로대는 늦게라도 따라온다.
    flights.into_iter().chain(bars).for_each(|n| _ = w.turn_to(n, fold, FOLD / 3));
    if !struck {
        return;
    }
    let was = w.level.floor_mut().sets[bell].value;
    w.turn_to(bell, 1.0, SINK);
    let now = w.level.floor_mut().sets[bell].value;
    let mouth = AXIS[PORCH] + Vec3::Y * (HANGS[0] + (HANGS[1] - HANGS[0]) * now);
    if was < 1.0 && now == 1.0 {
        w.notify(Event::Cue(4), mouth);
    } else if now < 1.0 && w.tick.is_multiple_of(24) {
        w.notify(Event::Cue(3), mouth + Vec3::Y * 4.4);
    }
    if now == 1.0 {
        let since = &mut w.level.floor_mut().belfry.porch.since;
        *since += 1;
        if *since > SETTLE {
            cross(w, PORCH);
        }
    }
}

/// 태엽을 읽어 축을 돌리고, 다 모여 함께 버티다 놓으면 멈춤쇠를 뺀다.
fn wind(w: &mut World, struck: bool) {
    let axis = AXIS[PORCH];
    let far = Vec3::new(WALL + 3.0, 60.0, WALL + 3.0);
    let hands = arbor::hands(w, [axis - far, axis + far]);
    let (solo, tick) = (w.solo(), w.tick);
    let here = |f: fn(&crate::Player) -> bool| w.players.iter().flatten().filter(|p| p.active()).all(f);
    let above: [bool; 2] = std::array::from_fn(|i| w.players[i].as_ref().is_some_and(|p| p.active() && up(p)));
    let (all, some, parted) = (here(landed), w.players.iter().flatten().any(|p| p.active() && landed(p)), !here(up));
    let gathered = w.players.iter().flatten().all(|p| p.active() && up(p));
    let lone = !gathered && helped(w) && above.contains(&true) || w.lone();
    w.level.floor_mut().belfry.porch.helped = lone && !gathered;
    // 짝이 깨어나 밑에서 쥐는 태엽은 축에 닿지 않는다.
    let hands = if !w.lone() && lone { std::array::from_fn(|i| hands[i].filter(|_| above[i])) } else { hands };
    let floor = w.level.floor_mut();
    let works = &mut floor.belfry.porch;
    let was = works.fold;
    // 축이 오른쪽 끝까지 감겨야 멈춤쇠에 힘이 실린다. 그래서 누구도 짝의 계단을 세우지 않고는 문을 열지 못한다.
    // 밑에 남은 짝에게는 선 계단으로 올라올 틈을 준다.
    works.stood = if was == 1.0 { works.stood + 1 } else { 0 };
    let ready = !struck && was == 1.0 && (all || lone && some && works.stood > PATIENCE) && hands.iter().any(Option::is_some);
    if struck {
        // 이어 하는 사람에게도 오른쪽 계단은 서 있다. 돌아와서 내려갈 계단이다.
        works.arbor = Arbor::default();
        works.fold = (was + 1.6 / SINK as f32).min(1.0);
        return;
    }
    // 위에 오른 사람이 오른쪽 계단을 세울 때와, 2P가 밑에 남은 1P의 계단을 도로 세울 때와, 다 모였을 때 버튼을 띄운다.
    let turns = |i: usize| if lone || i == 0 { was < 1.0 } else { parted && was > 0.0 };
    floor.belfry.keys = std::array::from_fn(|i| hands[i].is_some() && (ready || above[i] && turns(i)));
    let taut = works.arbor.taut;
    // 덜 감긴 축은 도로 풀린다. 짝이 쉬는 동안 끝까지 감은 축은 그대로 서서 짝을 기다린다.
    let slack = if solo || was < 1.0 { -2.0 } else { 0.0 };
    let turn = works.arbor.read(hands, lone.then_some(Lone { slack, cock: ready }), FOLD);
    if let Turn::By(by) = turn {
        works.fold = (was + by).clamp(0.0, 1.0);
    }
    let (fold, cocked) = (works.fold, works.arbor.taut == COCKED && taut < COCKED);
    let shaft = axis + Vec3::Y * SHAFT_AT;
    if cocked {
        w.notify(Event::Cue(1), shaft);
    }
    if fold != was {
        if tick.is_multiple_of(12) {
            w.notify(Event::Cue(0), shaft);
        }
        if fold == 0.0 || fold == 1.0 {
            let side = if fold == 1.0 { 1.0 } else { -1.0 };
            w.notify(Event::Cue(2), spot(PORCH, LANE, side * (FLIGHTS[0][0] + FLIGHT), STOREY));
        }
    }
    if turn == Turn::Strike {
        if !ready {
            return w.notify(Event::Cue(5), shaft);
        }
        w.level.switches.iter_mut().filter(|s| s.group == PAWL).for_each(|s| s.on_until = u32::MAX);
        w.notify(Event::Cue(6), shaft);
        // 내려가는 종과, 그 사슬에 들리는 윗문의 창살을 서쪽 위에서 함께 비춘다. 종이 앉고 문이 다 열릴 때까지다.
        let v = |x, y, z| axis + Vec3::new(x, y, z);
        w.moment(View::track([v(-12.0, 10.8, 7.4), v(-12.2, 10.2, 7.0)], [v(7.0, 7.6, 0.0), v(7.0, 5.0, 0.0)]), SINK + SETTLE + 4);
    }
}

/// 돌아온 방. 큰 종이 홍예를 친 충격에 받침대가 이미 어긋나 있고, 큰 문을 마주 보고 바닥에 내려선 사람이 있으면 무게추가 떨어지며 큰 문이 들린다.
fn come_back(w: &mut World) {
    turn_back(w);
    // 떨어지는 무게추와 벽을 탄 사슬과 들리는 큰 문과 사람을 한 화면에 담는다. 담기지 않아도 문 앞까지 온 사람을 세워 두지는 않는다.
    let axis = AXIS[PORCH];
    let faces = |p: Vec3| p.y < 2.0 && p.x > axis.x + 10.0;
    let here = |f: &dyn Fn(Vec3) -> bool| w.met(|p| !p.active() || f(p.pos));
    let (seen, close) = (here(&faces), here(&|p| faces(p) && p.x > axis.x + 16.0));
    let waiting = w.level.floor_mut().belfry.porch.since == LOOSE;
    let v = |x, y, z| axis + Vec3::new(x, y, z);
    let seen = waiting && seen && (w.moment(View::track([v(-4.4, 9.6, 7.5), v(-3.4, 9.2, 7.3)], [v(18.0, 6.4, -0.2), v(19.0, 5.9, -0.4)]), LIFTED - LOOSE + 24) || close);
    // 앞쪽의 이정표를 다시 스쳐도 돌아온 자리에서 이어 한다.
    let floor = w.level.floor_mut();
    floor.camp = floor.camp.max(Some(super::RETURN));
    let works = &mut floor.belfry.porch;
    if works.since != LOOSE || seen {
        works.since = works.since.saturating_add(1);
    }
    let since = works.since;
    let at = |y: f32| spot(PORCH, 20.0, 330.0, y);
    if since == LOOSE / 2 || since == SLIP {
        w.notify(Event::Cue(6), at(9.6));
    } else if since == LIFTED - 26 {
        w.notify(Event::Cue(7), at(7.0));
    }
    if since >= LIFTED {
        cross(w, super::LAST);
    }
}

/// 종탑에 들어선 다음부터 이 방의 화면은 돌아오는 길을 본다. 윗문을 지나는 순간에 이미 바뀌어 있어야 등지고 서지 않는다.
pub(crate) fn turn_back(w: &mut World) {
    let floor = w.level.floor_mut();
    if std::mem::replace(&mut floor.belfry.porch.back, true) {
        return;
    }
    // 돌아온 방은 처음 보는 방이 아니다.
    floor.visited[PORCH] = true;
    // 그들이 세운 오른쪽 계단이 서 있고 종은 내려앉아 있다. 아무도 없는 방이라 한 번에 옮긴다.
    let works = &mut floor.belfry.porch;
    works.fold = 1.0;
    works.since = 0;
    let sets = [works.flights[0], works.flights[1], works.bars[0], works.bars[1], works.bell];
    sets.into_iter().for_each(|n| _ = w.turn(n, 1.0));
    let floor = w.level.floor_mut();
    let [west, east] = super::SPANS[PORCH];
    floor.zones.insert(0, Zone { low: v3(west - 6.0, -12.0), high: v3(east + 6.0, 90.0), view: View::Chase { way: Way::Stairs(&BACK), shot: Shot { back: 8.6, up: 2.4, ..IN } }, act: Act::Near });
    // 계단을 내려설 때는 눈이 디딤널 밑으로 꺼지지 않게 바투 위에서 본다.
    let down = Shot { back: 4.6, up: 3.6, aim: 0.0, ..IN };
    floor.zones.insert(0, Zone { low: AXIS[PORCH] + Vec3::new(-12.5, 0.9, 8.5), high: AXIS[PORCH] + Vec3::new(1.0, 8.8, 19.0), view: View::Chase { way: Way::Stairs(&BACK), shot: down }, act: Act::Near });
    w.cameras.iter_mut().for_each(|c| (c.zone, c.cut) = (None, true));
}

fn v3(x: f32, y: f32) -> Vec3 {
    Vec3::new(x, y, if y < 0.0 { -60.0 } else { 60.0 })
}

/// 끊긴 데에서 고리에 걸 때인지. 배운 다음 끝에 가까이 와야 쏜다.
pub(crate) fn hooks(w: &World, i: usize) -> bool {
    let Some(p) = &w.players[i] else { return false };
    let edge = AXIS[PORCH] + NEAR;
    w.room() == Some(PORCH) && w.can(Skill::Hook) && !p.held.special && p.hook.is_none() && p.pos.x < edge.x + 2.0 && (p.pos - edge).length() < 3.0 && w.pick_hook(p.pos, p.facing).is_some()
}

/// 짝이 계단을 세워 줄 때까지 비켜서서 기다리는 자리.
fn wait(side: f32) -> Vec3 {
    let [foot, lip] = wedge(side);
    foot - (lip - foot).with_y(0.0).normalize() * 1.6
}

pub(crate) fn bot(w: &World, i: usize) -> Option<Input> {
    let floor = w.level.floor.as_ref()?;
    let (works, p) = (&floor.belfry.porch, w.players[i].as_ref()?);
    let b = Bot::new(w, i, p);
    if works.back {
        // 돌아온 턱에서는 뛰지 않고 옆의 돌계단으로 내려선다.
        let way = crate::camera::Way::Road(&BACK[0][0]).dir(b.feet(), p.facing);
        return (p.ground.is_some() && p.pos.y > UPPER[1] - 0.8).then(|| b.walk(p.pos + way * 8.0));
    }
    let [r, a] = polar(PORCH, p.pos);
    if p.ground.is_none() || p.pos.x < AXIS[PORCH].x - LANE || between(a, 180.0) < 9.0 && r > 12.6 {
        return None;
    }
    let struck = w.level.group_on(PAWL, w.tick);
    let hold = |spell: bool| Input { spell, ..Input::default() };
    let riding = |n: usize| floor.sets[works.flights[n]].blocks.iter().any(|s| w.level.blocks[s.0].holds(p.pos));
    let on = (riding(0) || riding(1)) && p.pos.y - RADIUS > 0.6;
    if !up(p) {
        // 서 있는 계단으로 간다. 혼자면 가만히 두어도 왼쪽이 서 있고, 종이 내려앉은 뒤로는 오른쪽이 선다.
        let mate = w.players[1 - i].as_ref().filter(|_| !helped(w));
        let mine = [-1.0, 1.0][side(w, i)];
        if on {
            // 층계참 밑에 끼어 멎은 계단이나, 돌리는 이 없이 반만 선 계단에서는 도로 내려가야 마저 선다.
            let half = works.fold.fract() != 0.0 && !mate.is_some_and(up);
            return (half || floor.sets[works.flights[0]].value != works.fold).then(|| b.walk(wait(if riding(0) { 1.0 } else { -1.0 })));
        }
        let ready = works.fold == if mine > 0.0 { 1.0 } else { 0.0 };
        // 가운데의 종과 누운 계단을 돌아 제 계단의 발치로.
        let to = polar(PORCH, wait(mine));
        let short = (to[1] - a + 180.0).rem_euclid(360.0) - 180.0;
        // 계단 밑에 들어가 있으면 가운데로 나온다.
        let (foot, rot) = stand(mine, 0.0);
        let along = (rot.inverse() * (p.pos - foot)).x;
        if along > 0.3 && p.pos.y - RADIUS < 0.3 && short.abs() < 30.0 {
            return Some(b.walk(if r > 12.0 { spot(PORCH, 11.0, a, 0.0) } else { spot(PORCH, 11.5, mine * 203.0, 0.0) }));
        }
        if short.abs() > 30.0 || r < 10.0 && short.abs() > 12.0 {
            return Some(b.walk(spot(PORCH, 11.0, a + 24f32.copysign(short), 0.0)));
        }
        let near = (wait(mine) - p.pos).with_y(0.0).length();
        if !ready {
            // 둘 다 밑에 있는데 제 계단이 누웠으면 2P가 왼쪽을 도로 세운다.
            let undo = i == 1 && !struck && !mate.is_some_and(up) && works.fold > 0.0;
            return Some(if near > 0.7 { Input { spell: undo, ..b.walk(wait(mine)) } } else { hold(undo) });
        }
        // 길에 올라설 때까지만 이끌고, 그다음은 길을 따른다.
        return (short.abs() > 12.0 || r < 13.2).then(|| b.walk(wait(mine)));
    }
    if struck {
        return (lifts(w, 1.0)[0] < 1.0 && landed(p)).then(Input::default);
    }
    let all = |f: fn(&crate::Player) -> bool| w.players.iter().flatten().filter(|p| p.active()).all(f);
    let lone = helped(w);
    // 윗회랑에 올라서자마자 걸으면서 짝의 계단을 세운다.
    let raise = (lone || !all(up)) && works.fold != if lone { 1.0 } else { [1.0, 0.0][i] };
    if !landed(p) {
        return raise.then(|| Input { spell: true, ..b.walk(p.pos + crate::camera::Way::Road(&LINES[usize::from(p.pos.z > 0.0)][0]).dir(b.feet(), p.facing) * 8.0) });
    }
    let [r, a] = KEYS[i];
    let stand = spot(PORCH, r - 1.1, a, 0.0);
    if (stand - p.pos).with_y(0.0).length() > 0.6 {
        return Some(Input { spell: raise, ..b.walk(stand) });
    }
    // 다 모였으면 오른쪽 계단까지 세우고, 끝까지 젖혔다가 함께 놓는다.
    let wound = works.fold == 1.0 || lone || i == 0;
    Some(hold(if works.fold == 1.0 && (all(landed) || lone && works.stood > PATIENCE) || !lone && all(landed) { wound && works.arbor.taut < COCKED } else { raise }))
}

/// 앞만 누르는 사람이 여기서 장치를 기다리는지. 닫힌 윗문 앞이다.
#[cfg(test)]
pub(crate) fn waits(w: &World, i: usize) -> bool {
    !w.level.floor.as_ref().unwrap().visited[PEAL] && lifts(w, 1.0)[0] < 1.0 && w.players[i].as_ref().is_some_and(landed)
}

/// 움직이는 계단이 지나는 자리. 서고 눕는 것은 이 방의 시험이 잰다.
#[cfg(test)]
pub(crate) fn folds(p: Vec3) -> bool {
    let [r, a] = polar(PORCH, p);
    p.x < super::SPANS[PORCH][1] && (12.0..19.0).contains(&r) && (90.0 - 1.5..146.0).contains(&between(a, BRIDGES[1][0]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::belfry::tests::{run, wake};

    /// 끊긴 데는 두 번 뛰어서는 건너지 못하고, 갈고리로는 점프 없이 건너편에 내려선다.
    #[test]
    fn only_the_hook_crosses_the_gap() {
        for hook in [false, true] {
            let mut w = wake(&[0], 0, 0.0);
            let crossed = run(&mut w, 60 * 14, |w, i| {
                let input = crate::belfry::forward(w, i);
                let over = w.players[i].as_ref().is_some_and(|p| p.pos.x > (AXIS[PORCH] + NEAR).x);
                Input { special: input.special && hook, jump: input.jump && !(hook && over), ..input }
            }, |w| w.players[0].as_ref().unwrap().pos.x > (AXIS[PORCH] + FAR).x + 1.0);
            assert_eq!(crossed, hook);
        }
    }

    /// 윗문으로 돌아온 사람은 앞의 이정표를 스쳐도 돌아온 자리를 잃지 않고, 저장하고 이어도 큰 문이 열려 있다.
    #[test]
    fn the_way_back_is_kept() {
        let mut w = wake(&[0, 1], crate::belfry::RETURN, 0.0);
        w.step([Input::IDLE; 2]);
        w.players[0].as_mut().unwrap().seat(camps()[1] + Vec3::Y * RADIUS, Vec3::X);
        (0..10).for_each(|_| w.step([Input::IDLE; 2]));
        assert_eq!(w.level.floor_mut().camp, Some(crate::belfry::RETURN));
        let mut again = World::new(Level::of(crate::castle::Place::Roof));
        w.party.cleared.push(crate::castle::Place::Roof);
        assert!(again.restore(&w.save()));
        (again.story, again.drain) = (false, false);
        (0..2).for_each(|i| again.join(i));
        assert!(run(&mut again, 60 * 30, |w, i| w.bot(i), |w| w.room() == Some(crate::belfry::DIAL)));
    }

    /// 봇 둘이 처음 계단을 세울 때까지. 1P는 위에, 2P는 밑에 있다.
    fn split() -> World {
        let mut w = wake(&[0, 1], 1, 0.0);
        assert!(run(&mut w, 60 * 20, |w, i| w.bot(i), |w| w.level.floor.as_ref().unwrap().belfry.porch.fold > 0.0));
        w
    }

    /// 한쪽 계단이 서면 다른 쪽이 눕는다. 다 선 계단은 층계참에 닿고, 누운 계단에서는 윗회랑에 뛰어오르지 못한다.
    #[test]
    fn one_stair_stands_while_the_other_lies() {
        let mut w = split();
        assert!(run(&mut w, FOLD + 5, |_, i| Input { spell: i == 0, ..Input::IDLE }, |w| w.level.floor.as_ref().unwrap().belfry.porch.fold == 1.0));
        let sets = w.level.floor.as_ref().unwrap().belfry.porch.flights;
        w.step([Input::IDLE; 2]);
        assert!(sets.iter().all(|&n| w.level.floor.as_ref().unwrap().sets[n].value == 1.0), "{:?} {:?}", sets.map(|n| w.level.floor.as_ref().unwrap().sets[n].value), w.players.iter().flatten().map(|p| (polar(PORCH, p.pos), p.pos.y)).collect::<Vec<_>>());
        for (side, up) in [(1.0, 1.0), (-1.0, 0.0)] {
            let (foot, rot) = stand(side, up);
            let tip = foot + rot * Vec3::new(STAND[0], DEEP, 0.0);
            assert!((tip.y - if up > 0.0 { STOREY } else { 0.45 }).abs() < 0.02, "{tip}");
            let at = foot + rot * Vec3::new(STAND[0] - 1.6, DEEP, 0.0);
            assert!(w.level.ground_below(at + Vec3::Y).is_some_and(|g| (g.dist - 1.0).abs() < 0.05), "{side}");
        }
        // 누운 왼쪽 계단의 끝에서 두 번 뛰어도 윗회랑에 못 미친다.
        let (foot, rot) = stand(-1.0, 0.0);
        w.players[1].as_mut().unwrap().seat(foot + rot * Vec3::new(9.0, DEEP + RADIUS, 0.0), Vec3::X);
        for t in 0..90 {
            let p = w.players[1].as_ref().unwrap();
            let jump = t == 1 || t > 10 && p.vel.y < 0.5 && !p.held.jump;
            w.step([Input::IDLE, Input { jump, ..Input::IDLE }]);
            assert!(!up(w.players[1].as_ref().unwrap()));
        }
    }

    /// 마주 선 계단 밑이나 위에 사람이 있어도 끼이지 않고, 비켜서면 계단이 마저 선다.
    #[test]
    fn nobody_is_crushed() {
        for along in [1.0, 4.0, 8.0, 12.0, 14.4] {
            // 발치의 낮은 틈에는 기어들지 못한다.
            for under in [false, true].into_iter().filter(|under| !under || along >= 4.0) {
                let mut w = split();
                let (foot, rot) = stand(1.0, if under { 1.0 } else { 0.0 });
                if under {
                    // 선 계단의 밑에 들어가 있는데 짝이 그것을 눕힌다.
                    assert!(run(&mut w, FOLD + 60, |_, i| Input { spell: i == 0, ..Input::IDLE }, |w| w.level.floor.as_ref().unwrap().belfry.porch.fold == 1.0));
                    w.step([Input::IDLE; 2]);
                }
                let at = foot + rot * Vec3::new(along, DEEP, 0.0);
                w.players[1].as_mut().unwrap().seat(if under { at.with_y(RADIUS) } else { at + Vec3::Y * RADIUS }, Vec3::X);
                for _ in 0..FOLD * 2 {
                    w.step([Input { spell: !under, ..Input::IDLE }, Input { spell: under, ..Input::IDLE }]);
                    let p = w.players[1].as_ref().unwrap();
                    assert!(p.active() && p.pos.y > 0.2, "{along} {under} {}", p.pos);
                }
                assert!(run(&mut w, 60 * 40, |w, i| w.bot(i), |w| w.room() != Some(PORCH)), "{along} {under} {} {:?} {:?}", w.level.floor.as_ref().unwrap().belfry.porch.fold, w.level.floor.as_ref().unwrap().belfry.porch.flights.map(|n| w.level.floor.as_ref().unwrap().sets[n].value), w.players.iter().flatten().map(|p| (polar(PORCH, p.pos), p.pos.y, p.ground.is_some())).collect::<Vec<_>>());
            }
        }
    }

    /// 윗문은 모두 올라와 함께 쥐었다 놓아야 열린다. 하나가 밑에 있거나 하나만 쥐면 종은 매달린 채다.
    #[test]
    fn the_bell_falls_only_when_all_let_go_together() {
        let spell = Input { spell: true, ..Input::IDLE };
        let pull = |w: &mut World, keys: [Input; 2]| {
            (0..COCKED + 10).for_each(|_| w.step(keys));
            (0..3).for_each(|_| w.step([Input::IDLE; 2]));
            w.level.group_on(PAWL, w.tick)
        };
        let mut w = split();
        assert!(!pull(&mut w, [spell; 2]), "짝이 밑에 있다");
        for i in 0..2 {
            w.players[i].as_mut().unwrap().seat(spot(PORCH, KEYS[i][0] - 1.1, KEYS[i][1], STOREY + RADIUS), Vec3::X);
        }
        assert!(!pull(&mut w, [spell, Input::IDLE]) && !pull(&mut w, [Input::IDLE, spell]));
        assert!(!pull(&mut w, [spell; 2]), "오른쪽 계단이 덜 섰다");
        (0..FOLD + 5).for_each(|_| w.step([spell, Input::IDLE]));
        assert!(pull(&mut w, [spell; 2]));
        assert!(w.room() == Some(PORCH) && run(&mut w, SINK + SETTLE + 60, |w, i| w.bot(i), |w| w.room() != Some(PORCH)));
    }

    /// 돌아온 방에서는 오른쪽 계단이 서 있고 태엽이 듣지 않는다. 큰 문은 추가 떨어진 다음에 지난다.
    #[test]
    fn the_stair_they_raised_still_stands_on_the_way_back() {
        let mut w = wake(&[0, 1], crate::belfry::RETURN, 0.0);
        for _ in 0..LIFTED + 40 {
            w.step([Input::IDLE, Input { spell: true, ..Input::IDLE }]);
            assert_eq!(w.level.floor.as_ref().unwrap().belfry.porch.fold, 1.0);
            assert_eq!(w.room(), Some(PORCH));
        }
        // 보는 사람이 없으면 큰 문은 아직 닫혀 있다.
        assert_eq!(lifts(&w, 1.0), [1.0, 0.0]);
        for i in 0..2 {
            assert_eq!(lifts(&w, 1.0), [1.0, 0.0]);
            w.players[i].as_mut().unwrap().seat(spot(PORCH, 14.0 + i as f32, 25.0, RADIUS), Vec3::X);
            (0..LIFTED).for_each(|_| w.step([Input::IDLE; 2]));
        }
        assert!(w.revealing(), "떨어지는 무게추를 비추지 않았다");
        assert_eq!(lifts(&w, 1.0), [1.0; 2]);
    }

    /// 봇은 이 방에서 5초 넘게 서서 기다리지 않는다.
    #[test]
    fn waits_are_short() {
        for players in crate::belfry::tests::ALL {
            let mut w = wake(players, 1, 0.0);
            let mut idle = [0; 2];
            let mut seen = false;
            while w.room() == Some(PORCH) {
                seen |= w.revealing();
                let inputs = [w.bot(0), w.bot(1)];
                w.step(inputs);
                for &i in players {
                    idle[i] = if inputs[i].stick.length() < 0.1 && !inputs[i].spell { idle[i] + 1 } else { 0 };
                    assert!(idle[i] < 300 && w.time() < 60 * 40, "{players:?} {i}");
                }
            }
            assert!(seen, "{players:?} 내려앉는 종을 비추지 않았다");
            println!("{players:?} {}틱", w.time());
        }
    }

    /// 둘 다 앞만 누르면 1P는 윗문 앞까지 오르고, 2P는 누운 계단의 가로대 앞에서 기다린다. 1P가 태엽을 쥐면 2P도 앞만 눌러 윗문 앞에 선다.
    #[test]
    fn two_holding_forward_part_and_meet() {
        let forward = crate::belfry::forward;
        for camp in [0, 1] {
            let mut w = wake(&[0, 1], camp, 0.0);
            assert!(run(&mut w, 60 * 20, forward, |w| w.players[0].as_ref().is_some_and(landed)), "{camp}");
            (0..120).for_each(|_| w.step([forward(&w, 0), forward(&w, 1)]));
            let p = w.players[1].as_ref().unwrap();
            assert!(p.pos.distance(wedge(1.0)[0]) < 3.0 && p.pos.y < 1.0, "{camp} {:?}", polar(PORCH, p.pos));
            assert!(run(&mut w, 60 * 10, |w, i| Input { spell: i == 0, ..forward(w, i) }, |w| w.players.iter().flatten().all(landed)), "{camp} {:?}", w.players[1].as_ref().map(|p| polar(PORCH, p.pos)));
            assert_eq!(w.falls, 0);
        }
    }

    /// 짝의 계단을 세우지 않고 왼쪽으로만 함께 올라서는 종을 내리지 못한다.
    #[test]
    fn the_pawl_needs_the_right_stair() {
        let spell = Input { spell: true, ..Input::IDLE };
        let mut w = wake(&[0, 1], 1, 0.0);
        for i in 0..2 {
            w.players[i].as_mut().unwrap().seat(spot(PORCH, KEYS[i][0] - 1.1, KEYS[i][1], STOREY + RADIUS), Vec3::X);
        }
        for (wind, struck) in [(0, false), (FOLD, true)] {
            (0..wind + 5).for_each(|_| w.step([Input { spell: wind > 0, ..Input::IDLE }, Input::IDLE]));
            (0..COCKED + 5).for_each(|_| w.step([spell; 2]));
            (0..3).for_each(|_| w.step([Input::IDLE; 2]));
            assert_eq!(w.level.group_on(PAWL, w.tick), struck);
        }
    }

    /// 짝이 언제 나가도 남은 사람은 앞만 눌러 윗문 앞에 선다.
    #[test]
    fn whoever_stays_still_gets_up() {
        let forward = crate::belfry::forward;
        for (gone, after) in [0, 1].into_iter().flat_map(|g| [0, 30, 60, 90, 119, 150, 200].map(|t| (g, t))) {
            let mut w = wake(&[0, 1], 1, 0.0);
            assert!(run(&mut w, 60 * 20, forward, |w| w.players[0].as_ref().is_some_and(landed)));
            (0..after).for_each(|_| w.step([Input { spell: true, ..forward(&w, 0) }, forward(&w, 1)]));
            w.leave(gone);
            let there = run(&mut w, 60 * 20, forward, |w| w.players.iter().flatten().all(landed));
            assert!(there && w.falls == 0, "{gone} {after} {:?}", w.players.iter().flatten().map(|p| (polar(PORCH, p.pos), p.pos.y)).collect::<Vec<_>>());
        }
    }

    /// 버튼까지 마구 눌러도 갇히지 않고, 그다음에 제대로 가면 이 방을 나선다.
    #[test]
    fn keys_mashed_with_the_clockwork() {
        for seed in 0..6u32 {
            let mut w = wake(&[0, 1], [1, crate::belfry::RETURN][seed as usize % 2], 0.0);
            let mut seed = seed * 7919 + 5;
            let mut next = move || { seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); seed >> 16 };
            let mut now = [Input::IDLE; 2];
            for t in 0..1500 {
                if t % 14 == 0 {
                    now = [0, 1].map(|_| { let n = next(); Input { stick: glam::Vec2::from_angle(n as f32), jump: n & 1 > 0, spell: n & 2 > 0, dash: n & 4 > 0, roll: n & 8 > 0, ..Input::IDLE } });
                }
                w.step(now);
            }
            assert!(run(&mut w, 60 * 60, |w, i| w.bot(i), |w| w.room() != Some(PORCH)), "{seed} {:?}", w.players.iter().flatten().map(|p| (polar(PORCH, p.pos), p.pos.y)).collect::<Vec<_>>());
        }
    }

    #[test]
    fn the_ring_is_in_reach_of_the_brink() {
        let off = AXIS[PORCH] + RING - (AXIS[PORCH] + NEAR + Vec3::Y * RADIUS);
        assert!(off.length() < 17.0, "{}", off.length());
    }
}
