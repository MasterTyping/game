//! 종탑과 강하: 흔들리는 종 다섯을 갈아타며 48m를 오르고, 큰 종을 떨어뜨린 다음, 구르는 종에 쫓기며 지붕의 등과 홈을 달려 내려온다.
//!
//! 종 다섯은 한 축에 걸려 있다. 1P의 태엽은 동쪽 종 셋을 들어 올리며 서쪽 종 둘을 내리고, 2P의 태엽은 그 반대다. 손을 놓으면 저 혼자 가운데에서 흔들리고, 둘을 함께 조이면 멎는다.
//! 혼자면 쥐고 있는 동안 동쪽 종이, 놓으면 서쪽 종이 끝까지 오른다.
//! 꼭대기에서 모두 두 태엽을 끝까지 조였다 놓으면 큰 종이 한 번 울리고 멍에가 부러진다. 그 뒤에도 작은 종들은 태엽을 들어, 탑으로 내려간 사람이 다시 올라온다. 떨어진 종은 뒤처진 사람을 18m 뒤에서 쫓되, 계속 달리는 사람은 잡지 못한다.

use std::f32::consts::{PI, TAU};

use glam::{Quat, Vec3};

use super::arbor::{self, Arbor, BACK, Lone, Turn};
use super::halls::{BELFRY, BROAD, SLOPES, SPANS, TOLL, at, blade, camps, coins, fruits};
use super::tune::dropped;
use crate::camera::{BEHIND, FRONT, Shot, View, Way};
use crate::castle::HEDGE;
use crate::level::{Block, Level, Look, SwitchKind};
use crate::rooms::slide;
use crate::rpg::Event;
use crate::turn::Motion;
use crate::{RADIUS, World};

/// 종의 수와, 종이 매달린 축의 x(짝수 번은 동쪽), 축에서 발판의 윗면까지, 발판이 다니는 면.
pub const BELLS: usize = 5;
pub const PIVOTS: [f32; 2] = [23.0, 7.0];
pub const ARM: f32 = 5.5;
pub const PLANE: f32 = -2.0;
/// 다 내려왔을 때의 각도(도)와 다 올라올 때까지 도는 각도. 발판은 늘 탑의 가운데 쪽으로 돈다.
const LOW: f32 = 35.0;
const SWEEP: f32 = 110.0;
/// 첫 발판이 내려온 높이와, 종 하나가 들어 올리는 높이.
pub const FOOT: f32 = 1.0;
pub const LIFT: f32 = 9.0;
/// 발판의 폭과 깊이의 절반, 두께.
pub const DECK: [f32; 2] = [2.0, 1.7];
pub const THICK: f32 = 0.3;
/// 1P의 태엽으로 끝까지 가는 틱과, 놓아둔 종이 한 번 오가는 틱.
pub const SWING: u32 = 130;
const ROCK: u32 = 260;
/// 벽에 붙은 쉬는 단의 높이. 서쪽 종이 다 올랐을 때와 나란하다.
pub const LEDGES: [f32; 2] = [FOOT + LIFT * 2.0, FOOT + LIFT * 4.0];
/// 톱날이 드나드는 종.
pub const SAWS: [(usize, f32); 3] = [(1, 2.4), (2, 2.2), (4, 2.0)];
pub const TOOTH: f32 = 0.85;
/// 꼭대기의 마당과 그 높이, 지붕의 폭의 절반.
pub const YARD: [f32; 2] = [25.6, 46.0];
pub const TOP: f32 = 48.0;
pub const HALF: f32 = 9.0;
/// 이 동쪽에 모두 서야 큰 종을 칠 수 있고, 두 태엽을 이만큼 조여야 멍에가 부러진다.
pub const SAFE: f32 = 31.0;
pub const DRAWN: u32 = 90;
/// 큰 종이 매달린 자리와 구를 때의 반지름.
pub const GREAT: Vec3 = Vec3::new(17.0, 57.0, -1.0);
pub const ROUND: f32 = 4.0;
/// 떨어진 종이 마당에 내려앉아 구르기 시작할 때까지의 틱과 그 자리.
pub const FALL: u32 = 150;
pub const LANDS: f32 = 26.0;
/// 떨어지는 종을 지켜보는 틱. 부딪쳐 튀어 오를 때까지다.
const WATCH: u32 = 104;
/// 뒤처진 사람에게서 이만큼 뒤를 지키고, 멈춘 사람에게는 이 빠르기(틱마다 m)로 다가온다.
pub const BEHINDS: f32 = 18.0;
const CREEP: f32 = 0.075;
const FAST: f32 = 0.3;
/// 첫 틈을 잇는 다리의 경첩과 길이, 내려오는 틱. 서 있을 때는 길을 막아, 앞에서 보는 달리기를 멈춰 서서 시작하게 한다.
pub const HINGE: f32 = 98.0;
pub const PLANK: f32 = 6.1;
const LOWER: u32 = 55;
/// 앞에서 보는 구간.
pub const FACED: [f32; 2] = [96.0, 152.0];
/// 종이 걸려 멎는 홍예: x, 트인 폭의 절반, 트인 높이.
pub const ARCH: (f32, f32, f32) = (264.0, 3.9, 8.0);
/// 둘째 지붕의 등 너비의 절반과, 셋째 지붕을 두 홈으로 가르는 등의 처음과 끝, 그 절반과 높이.
pub const RIDGE: f32 = 3.6;
pub const SPINE: ([f32; 2], f32, f32) = ([170.0, 202.0], 0.9, 1.7);
/// 첫째 지붕의 가운데 홈의 절반과, 둘째 지붕의 낮은 돌턱이 놓인 자리.
pub const GUTTER: f32 = 3.2;
pub const SILLS: [f32; 2] = [122.0, 137.0];

/// 큰 종이 어디까지 왔는지.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum Great {
    /// 매달려 있거나, 다시 이은 층이라 이미 가 버렸다.
    #[default]
    Hung,
    /// 친 지 흐른 틱.
    Falling(u32),
    /// 방의 서쪽 끝에서 잰 자리.
    Rolling(f32),
    /// 홍예에 걸렸다.
    Stuck,
}

/// 종탑의 기억. 발판의 자리는 `Floor::sets`에 있다.
#[derive(Clone, Default, Debug)]
pub struct Peal {
    pub arbor: Arbor,
    /// 짝이 탑을 벗어났거나 없어 태엽 하나로 오르는지.
    pub alone: bool,
    pub sets: [usize; BELLS],
    /// 축이 간 만큼. 1이면 동쪽 종이, 0이면 서쪽 종이 다 올라와 있다.
    pub swing: f32,
    pub by: f32,
    seats: [Option<usize>; 2],
    /// 꼭대기에서 함께 조인 틱.
    pub drawn: u32,
    pub great: Great,
    /// 종에 치인 사람이 다시 달릴 때까지 종이 기다리는 틱.
    wait: u32,
    /// 첫 틈의 다리와, 종이 걸린 다음 홍예를 막는 상자.
    pub plank: usize,
    jam: usize,
    /// 꼭대기의 마당과, 앞에서 보는 구역.
    yard: usize,
    zone: usize,
}

/// `k`번 종이 매달린 축. 짝수는 동쪽이다.
pub fn pivot(k: usize) -> Vec3 {
    at(BELFRY, PIVOTS[k % 2], FOOT + LIFT * k as f32 + ARM * LOW.to_radians().cos(), PLANE)
}

/// 축이 `swing`일 때 `k`번 종의 팔이 밑에서 돈 각도(라디안). 동쪽 종은 서쪽으로 돌아 음수다.
pub fn lean(k: usize, swing: f32) -> f32 {
    let up = if k.is_multiple_of(2) { swing } else { 1.0 - swing };
    (LOW + SWEEP * up).to_radians() * if k.is_multiple_of(2) { -1.0 } else { 1.0 }
}

/// 축이 `swing`일 때 `k`번 발판의 윗면 가운데.
pub fn deck(k: usize, swing: f32) -> Vec3 {
    pivot(k) + Quat::from_rotation_z(lean(k, swing)) * Vec3::NEG_Y * ARM
}

/// 지붕 길의 가운데가 `x`에서 갖는 높이. 틈 위는 양쪽을 잇는다.
pub fn roof(x: f32) -> f32 {
    let points = || [(YARD[0], TOP)].into_iter().chain(SLOPES.into_iter().flatten()).chain([(400.0, 0.0)]);
    let next = points().find(|p| x < p.0).unwrap_or((400.0, 0.0));
    let last = points().take_while(|p| p.0 <= x).last().unwrap_or((YARD[0], TOP));
    last.1 + (next.1 - last.1) * ((x - last.0) / (next.0 - last.0).max(0.01)).clamp(0.0, 1.0)
}

/// `x`에 가장 가까운, 앞으로 달릴 수 있는 자리. 틈의 위거나 그 바로 앞이면 건너편이다.
fn stand(x: f32) -> f32 {
    SLOPES.windows(2).map(|s| [s[0][2].0, s[1][0].0]).find(|g| (g[0] - 2.0..g[1] + 1.5).contains(&x)).map_or(x, |g| g[1] + 2.0)
}

/// 큰 종의 가운데. 매달려 있거나 떨어지거나 구르는 동안이다.
pub fn center(great: Great) -> Vec3 {
    let v = |x, y, z| at(BELFRY, x, y, z);
    match great {
        Great::Hung => v(GREAT.x, GREAT.y, GREAT.z),
        Great::Falling(t) => {
            // 멍에에 매달려 기울다가, 떨어져 마당의 끝에 부딪치고, 한 번 튀어 내려앉는다.
            let t = t as f32;
            let (drop, hop) = (((t - 40.0) / 34.0).clamp(0.0, 1.0), ((t - 74.0) / 40.0).clamp(0.0, 1.0));
            let from = Vec3::new(GREAT.x, GREAT.y, GREAT.z).lerp(Vec3::new(LANDS - 2.5, TOP + ROUND, 0.0), Vec3::new(drop, drop * drop, drop).x);
            let y = GREAT.y + (TOP + ROUND - GREAT.y) * drop * drop + (hop * PI).sin() * 1.6;
            v(from.x + 2.5 * hop, y, from.z)
        }
        Great::Rolling(x) => v(x, roof(x) + ROUND, 0.0),
        Great::Stuck => v(ARCH.0 - 2.2, ROUND, 0.0),
    }
}

pub(super) fn build(l: &mut Level) {
    let v = |x, y, z| at(BELFRY, x, y, z);
    let west = SPANS[BELFRY][0];
    l.ground([west, west + 30.0], BROAD);
    l.ground([west + ARCH.0, west + 296.0], BROAD);
    l.fence(SPANS[BELFRY], BROAD, [HEDGE; 4]);
    // 탑의 뒷벽과 옆벽. 앞은 화면 쪽이라 보이지 않는 벽이다.
    l.wall(v(0.0, 0.0, -15.0), v(30.0, 54.0, -8.0), Look::Prop);
    l.wall(v(-0.6, 0.0, -8.0), v(0.0, 54.0, 3.0), Look::Prop);
    l.wall(v(0.0, 0.0, 8.0), v(YARD[0], HEDGE, 9.0), Look::Hedge);
    l.wall(v(0.0, HEDGE, 8.0), v(YARD[0], 60.0, 9.0), Look::Unseen);
    // 동쪽 벽은 꼭대기의 마당을 받친다.
    l.wall(v(29.0, 0.0, -8.0), v(30.0, TOP - 0.7, 8.0), Look::Prop);
    for y in LEDGES {
        l.wall(v(0.0, y - 0.7, -8.0), v(4.6, y, 3.0), Look::Prop);
    }
    for k in 0..BELLS {
        let (top, half) = (deck(k, 0.0), Vec3::new(DECK[0], THICK / 2.0, DECK[1]));
        let block = l.wall(top - Vec3::Y * THICK - half.with_y(0.0), top + half.with_y(0.0), Look::Stage);
        let motion = Motion::Orbit { at: pivot(k) - Vec3::Y * THICK / 2.0, axis: Vec3::NEG_Z, angle: SWEEP.to_radians() };
        let set = l.turning(&[block], motion, v(5.0, 0.0, 4.0));
        l.floor_mut().clock.peal.sets[k] = set;
    }
    for (n, (k, seconds)) in SAWS.into_iter().enumerate() {
        let spot = deck(k, 0.5) + Vec3::Y * 0.8;
        let way = Vec3::X * if k.is_multiple_of(2) { -1.0 } else { 1.0 };
        l.floor_mut().blades.push(blade(spot + way * 3.6, spot + way * 0.6, seconds, n as f32 * 0.3, TOOTH));
    }

    // 꼭대기의 마당. 종이 부서뜨릴 문이 비탈을 막고 있다.
    l.wall(v(YARD[0], TOP - 0.7, -HALF), v(YARD[1], TOP, HALF), Look::Prop);
    for z in [-HALF - 1.0, HALF] {
        l.wall(v(YARD[0], TOP - 2.0, z), v(ARCH.0 - 1.0, 60.0, z + 1.0), Look::Unseen);
        for (n, s) in SLOPES.iter().enumerate() {
            // 보이지 않는 벽은 60m까지라, 낮은 지붕에서는 그만큼 밑에서 시작한다.
            l.wall(v(s[0].0 - 7.0, s[2].1 - 8.0, z), v(s[2].0, 60.0 - n as f32, z + 1.0), Look::Unseen);
        }
    }
    let gate = l.wall(v(YARD[1] - 0.4, TOP, -HALF), v(YARD[1] + 0.4, TOP + 6.0, HALF), Look::Unseen);
    slide(l, TOLL, gate, Vec3::NEG_Y * 6.4, true);
    l.wall(v(YARD[1] - 0.4, TOP + 6.0, -HALF), v(YARD[1] + 0.4, 60.0, HALF), Look::Unseen);
    l.switch(SwitchKind::Landing, TOLL, v(GREAT.x, GREAT.y, GREAT.z));

    // 지붕 넷: 가운데가 패인 긴 홈, 양옆이 비탈진 용마루, 등이 가르는 두 홈, 넓은 골
    let run = |l: &mut Level, (from, to): ((f32, f32), (f32, f32)), [north, south]: [f32; 2], [high_north, high_south]: [f32; 2]| {
        // 북쪽과 남쪽 가장자리가 가운데 길보다 이만큼 높다.
        let (a, b) = (v(from.0, from.1 + (high_north + high_south) / 2.0, (north + south) / 2.0), v(to.0, to.1 + (high_north + high_south) / 2.0, (north + south) / 2.0));
        let (along, across) = ((b - a).normalize(), Vec3::new(0.0, high_south - high_north, south - north));
        let up = across.normalize().cross(along).normalize();
        let rot = Quat::from_mat3(&glam::Mat3::from_cols(along, up, along.cross(up)));
        l.blocks.push(Block { center: a.midpoint(b) - up * 0.5, half: Vec3::new(a.distance(b) / 2.0, 0.5, across.length() / 2.0 + 0.05), rot, look: Look::Stage });
    };
    for (n, [a, b, c]) in SLOPES.into_iter().enumerate() {
        match n {
            0 => {
                run(l, (a, b), [-GUTTER, GUTTER], [0.0; 2]);
                run(l, (a, b), [-HALF, -GUTTER], [2.8, 0.0]);
                run(l, (a, b), [GUTTER, HALF], [0.0, 2.8]);
            }
            1 => {
                run(l, (a, b), [-RIDGE, RIDGE], [0.0; 2]);
                run(l, (a, b), [-HALF, -RIDGE], [-2.6, 0.0]);
                run(l, (a, b), [RIDGE, HALF], [0.0, -2.6]);
            }
            _ => run(l, (a, b), [-HALF, HALF], [0.0; 2]),
        }
        if b.0 < c.0 {
            run(l, (b, c), [-HALF, HALF], [0.0; 2]);
        }
    }
    // 둘째 지붕의 등을 가로지르는 돌턱
    for x in SILLS {
        let tilt = Quat::from_rotation_z(-(12f32 / 44.0).atan());
        l.blocks.push(Block { center: v(x, roof(x) + 0.2, 0.0), half: Vec3::new(0.3, 0.45, RIDGE), rot: tilt, look: Look::Stage });
    }
    let ([from, to], half, high) = SPINE;
    let (a, b) = (v(from, roof(from), 0.0), v(to, roof(to), 0.0));
    let rot = Quat::from_rotation_arc(Vec3::X, (b - a).normalize());
    l.blocks.push(Block { center: a.midpoint(b) + Vec3::Y * (high / 2.0 - 0.2), half: Vec3::new(a.distance(b) / 2.0, high / 2.0 + 0.2, half), rot, look: Look::Stage });
    // 첫 틈의 다리
    let y = SLOPES[0][2].1;
    let plank = l.wall(v(HINGE - 0.4, y - 0.4, -HALF + 0.1), v(HINGE, y - 0.4 + PLANK, HALF - 0.1), Look::Stage);
    let motion = Motion::Turn { at: v(HINGE, y - 0.4, 0.0), axis: Vec3::NEG_Z, angle: PI / 2.0 };
    l.floor_mut().clock.peal.plank = l.turning(&[plank], motion, v(93.0, y, 0.0));
    for pair in SLOPES.windows(2) {
        let ((from, y), (to, _)) = (pair[0][2], pair[1][0]);
        l.net([west + from, west + to], BROAD, y - 6.0);
    }
    // 종이 걸릴 홍예
    let (x, half, high) = ARCH;
    for (from, to) in [(BROAD[0], -half), (half, BROAD[1])] {
        l.wall(v(x, -2.0, from), v(x + 3.0, high + 5.0, to), Look::Stage);
    }
    l.wall(v(x, high, -half), v(x + 3.0, high + 5.0, half), Look::Stage);
    l.wall(v(x, high + 5.0, BROAD[0]), v(x + 3.0, 60.0, BROAD[1]), Look::Unseen);
    // 종이 걸리기 전에는 땅속에 있다.
    l.floor_mut().clock.peal.jam = l.blocks.len();
    l.wall(v(x, -20.0, -half), v(x + 1.0, -20.0 + high, half), Look::Unseen);

    let swing = |x: f32, z: [f32; 2], seconds: f32, phase| blade(v(x, roof(x) + 1.2, z[0]), v(x, roof(x) + 1.2, z[1]), seconds, phase, 1.2);
    l.floor_mut().blades.extend([swing(178.0, [-8.0, -1.8], 4.4, 0.0), swing(192.0, [1.8, 8.0], 4.4, 0.4), swing(234.0, [-7.5, 7.5], 6.4, 0.0), swing(250.0, [-7.5, 7.5], 6.4, 0.5)]);

    // 처음, 쉬는 단, 꼭대기, 첫 지붕의 끝, 셋째 지붕의 끝, 문 앞. 저장한 차례가 바뀌지 않게 예전과 같은 여섯이다.
    camps(l, BELFRY, &[(4.0, 0.0, 4.0), (1.4, LEDGES[0], -3.0), (35.0, TOP, 3.0), (93.0, 36.0, -4.0), (211.0, 12.0, -5.0), (284.0, 0.0, 4.0)]);
    // 발판이 지나는 길과 달려 내려갈 줄을 알린다.
    let row = (0..BELLS).flat_map(|k| [0.35, 0.65].map(|s| deck(k, s) + Vec3::Y * 0.9)).collect::<Vec<_>>();
    l.floor_mut().coins.extend(row);
    let line = |l: &mut Level, from: f32, count: u32, z: f32, up: f32| {
        let spots = (0..count).map(|n| from + n as f32 * 3.0).map(|x| v(x, roof(x) + 0.9 + up, z));
        l.floor_mut().coins.extend(spots);
    };
    for (x, count, z, up) in [(56.0, 4, 0.0, 0.0), (72.0, 3, -6.0, 1.4), (72.0, 3, 6.0, 1.4), (108.0, 4, 0.0, 0.0), (126.0, 3, -1.8, 0.0), (141.0, 2, 1.8, 0.0), (180.0, 3, 4.6, 0.0), (180.0, 3, -4.6, 0.0), (225.0, 4, 0.0, 0.0), (240.0, 3, -4.0, 0.0), (255.0, 3, 0.0, 0.0)] {
        line(l, x, count, z, up);
    }
    coins(l, BELFRY, &[(1.6, LEDGES[0] + 0.9, PLANE, 2), (1.6, LEDGES[1] + 0.9, -3.0, 2)]);
    fruits(l, BELFRY, &[(12.0, 0.0, PLANE, false), (2.2, LEDGES[1], PLANE, false), (43.0, TOP, 6.5, true), (153.0, 24.0, -5.5, false), (272.0, 0.0, -5.5, true), (280.0, 0.0, 5.5, false)]);

    l.floor_mut().clock.peal.yard = l.floor_mut().zones.len();
    l.both(v(YARD[0] - 0.6, TOP - 0.7, -30.0), v(YARD[1] + 0.6, 80.0, 30.0), yard(true));
    // 탑은 한 면으로 보며, 낮은 눈으로 위에 걸린 큰 종을 올려다본다.
    l.both(v(-1.0, -20.0, -30.0), v(29.5, 80.0, 30.0), View::Side { dir: Vec3::NEG_Z, at: v(0.0, 0.0, PLANE), shot: Shot { back: 19.0, up: 0.4, ahead: 0.0, aim: 4.6, lens: 60.0, solid: false } });
    l.both(v(29.5, -20.0, -30.0), v(FACED[0], 80.0, 30.0), east(CHASE));
    // 이 놀이에서 하나뿐인, 앞에서 보는 달리기
    l.floor_mut().clock.peal.zone = l.floor_mut().zones.len();
    l.both(v(FACED[0], -20.0, -30.0), v(FACED[1], 80.0, 30.0), faced(false));
    l.both(v(FACED[1], -20.0, -30.0), v(ARCH.0 + 2.0, 80.0, 30.0), east(CHASE));
    l.both(v(ARCH.0 + 2.0, -20.0, -30.0), v(297.0, 80.0, 30.0), east(Shot { back: 12.0, up: 5.0, ..BEHIND }));
    // 우물 밑에서 큰 종까지 올려다본다.
    l.floor_mut().reveals.push((BELFRY, View::track([v(15.0, 30.0, 27.0), v(15.0, 7.0, 25.0)], [v(16.0, 52.0, 0.0), v(14.0, 15.0, 0.0)])));
    // 멍에가 부러져 떨어지는 종과 달려 나가는 사람을 한 화면에 담은 채 다가간다. 달리는 사람이 벗어나지 않게 옆에서 본다.
    l.beat(TOLL, WATCH, View::track([v(29.5, 53.5, 33.0), v(37.0, 53.0, 29.0)], [v(29.5, 53.2, 0.0), v(37.0, 52.4, 0.0)]));
}

const CHASE: Shot = Shot { back: 10.5, up: 5.6, ahead: 7.0, aim: 0.6, lens: 68.0, solid: false };

fn east(shot: Shot) -> View {
    View::Chase { way: Way::Line(Vec3::X), shot }
}

/// 꼭대기에서는 매달린 큰 종과 마당과 비탈의 문을 한 화면에 담는다. 종이 떨어져 구르기 시작하면 달려 나갈 쪽을 본다.
fn yard(hangs: bool) -> View {
    let v = |x, y, z| at(BELFRY, x, y, z);
    if hangs { View::fixed(v(29.5, 53.5, 33.0), v(29.5, 53.2, 0.0)) } else { east(CHASE) }
}

/// 앞에서 보는 화면. 흔들림이 적은 설정에서는 뒤에서 본다.
fn faced(calm: bool) -> View {
    if calm { View::behind(Vec3::X) } else { View::Chase { way: Way::Line(Vec3::NEG_X), shot: Shot { back: 13.0, up: 2.8, aim: 4.4, ..FRONT } } }
}

/// `i`가 탄 종. 그 위에서 뛰는 동안에도 탄 것이다.
pub fn aboard(w: &World, i: usize) -> Option<usize> {
    let p = w.players[i].as_ref().filter(|p| p.active())?.pos;
    let swing = w.level.floor.as_ref()?.clock.peal.swing;
    (0..BELLS).find(|&k| {
        let off = p - deck(k, swing);
        off.x.abs() < DECK[0] + RADIUS && off.z.abs() < DECK[1] + RADIUS && (0.0..3.4).contains(&off.y)
    })
}

/// 탑 안에서 아직 꼭대기에 못 오른 사람 가운데 가장 낮은 이가 선 높이와, 그가 탄 종.
pub fn lowest(w: &World) -> Option<(f32, Option<usize>)> {
    let who = w.players.iter().enumerate().filter_map(|(i, p)| Some((p.as_ref()?, i))).filter(|(p, _)| p.active() && p.stood < TOP - 0.2 && p.pos.x < at(BELFRY, YARD[1], 0.0, 0.0).x);
    who.map(|(p, i)| (p.stood, aboard(w, i))).min_by(|a, b| a.0.total_cmp(&b.0))
}

/// 모두 꼭대기의 마당에 올라 종에서 물러섰는지.
pub fn ready(w: &World) -> bool {
    let x = |p: Vec3| p.x - SPANS[BELFRY][0];
    w.room() == Some(BELFRY) && w.players.iter().flatten().all(|p| p.active() && p.stood > TOP - 0.2 && x(p.pos) > SAFE && x(p.pos) < YARD[1])
}

pub(super) fn step(w: &mut World) {
    let v = |x, y, z| at(BELFRY, x, y, z);
    let area = [v(-1.0, -4.0, -16.0), v(YARD[1], 80.0, 16.0)];
    let (hands, alone) = (arbor::hands(w, area), arbor::alone(w, area));
    let (here, solo, tolled) = (w.room() == Some(BELFRY), w.solo(), w.level.group_on(TOLL, w.tick));
    if !here {
        return;
    }
    let all = ready(w);
    let tick = w.tick;
    let peal = &mut w.level.floor_mut().clock.peal;
    // 짝이 지붕을 내려갔으면 탑에 남은 사람은 태엽 하나로 오른다. 큰 종을 친 다음에도 작은 종들은 든다.
    peal.alone = alone;
    let turn = peal.arbor.read(hands, alone.then_some(Lone { slack: -BACK, cock: all && !tolled }), SWING);
    let (sets, was, keys) = (peal.sets, peal.swing, peal.arbor.keys);
    let goal = match turn {
        Turn::By(by) => was + by,
        // 혼자 방울에 든 동안에도 멎어 있어야, 돌아온 사람의 발밑에서 종이 달아나지 않는다.
        _ if alone || keys == [true; 2] => was,
        _ => was + (0.5 + 0.13 * (tick as f32 * TAU / ROCK as f32).sin() - was).clamp(-0.004, 0.004),
    }
    .clamp(0.0, 1.0);
    let drawn = peal.drawn;
    peal.drawn = if all && keys == [true; 2] && !tolled { (drawn + 1).min(DRAWN) } else { 0 };
    let (now_drawn, struck) = (peal.drawn, drawn == DRAWN && peal.drawn == 0 && all && !tolled);
    // 한 축에 걸려 있어 하나가 걸리면 모두 멎는다.
    let done = sets.iter().take_while(|&&n| w.turn(n, goal)).count();
    let now = if done == BELLS { goal } else { was };
    if done < BELLS {
        sets[..done].iter().for_each(|&n| _ = w.turn(n, was));
    }
    let peal = &mut w.level.floor_mut().clock.peal;
    (peal.swing, peal.by) = (now, now - was);
    let hub = v(15.0, w.players.iter().flatten().map(|p| p.pos.y).fold(0.0, f32::max).min(TOP), 0.0);
    if let Turn::By(_) = turn && now != was {
        if w.tick.is_multiple_of(12) {
            w.notify(Event::Cue(0), hub);
        }
        if now == 0.0 || now == 1.0 {
            w.notify(Event::Cue(2), hub);
        }
    }
    if now_drawn > 0 && (now_drawn == DRAWN && drawn < DRAWN || now_drawn.is_multiple_of(30) && now_drawn < DRAWN) {
        w.notify(Event::Cue(if now_drawn == DRAWN { 1 } else { 6 }), v(GREAT.x, GREAT.y, GREAT.z));
    }
    if struck {
        w.level.switches.iter_mut().filter(|s| s.group == TOLL).for_each(|s| s.on_until = u32::MAX);
        w.level.floor_mut().clock.peal.great = Great::Falling(0);
        w.notify(Event::Cue(SNAP), v(GREAT.x, GREAT.y, GREAT.z));
    }
    // 발판을 놓친 사람은 바닥이 아니라 타고 있던 종으로 돌아온다.
    for i in 0..2 {
        let on = aboard(w, i);
        let Some(p) = &w.players[i] else { continue };
        let (landed, stood, falls) = (p.active() && p.ground.is_some(), p.stood, p.pos.x < v(YARD[0] + 4.0, 0.0, 0.0).x && dropped(p));
        let peal = &mut w.level.floor_mut().clock.peal;
        peal.seats[i] = on.filter(|_| landed).or(peal.seats[i].filter(|_| !landed));
        // 내려선 적이 없으면 가까운 종으로 돌려보낸다. 허공에 다시 세우면 끝없이 떨어진다.
        if falls && peal.seats[i].is_none() {
            peal.seats[i] = (0..BELLS).min_by(|&a, &b| (deck(a, now).y - stood).abs().total_cmp(&(deck(b, now).y - stood).abs()));
        }
        let spot = peal.seats[i].map(|k| deck(k, now) + Vec3::new(i as f32 * 1.6 - 0.8, RADIUS, 0.0));
        let Some(p) = &mut w.players[i] else { continue };
        p.safe = spot.unwrap_or(p.safe);
        if falls {
            p.catch(solo);
        }
    }
    lower(w);
    roll(w);
    let calm = w.calm;
    let floor = w.level.floor_mut();
    floor.zones[floor.clock.peal.zone].view = faced(calm);
    // 종이 떨어지는 동안에는 문을 달려 나간 사람까지 같은 화면에 붙든다.
    let falls = matches!(floor.clock.peal.great, Great::Falling(t) if t < WATCH);
    let zone = &mut floor.zones[floor.clock.peal.yard];
    zone.view = yard(falls || !tolled);
    zone.high.x = v(YARD[1] + if falls { 16.0 } else { 0.6 }, 0.0, 0.0).x;
}

/// 새 소리: 멍에가 부러지며 큰 종이 울림, 종이 구름, 종이 부딪치거나 홍예에 걸림, 지붕의 다리가 건너편에 떨어짐.
pub const SNAP: u8 = 13;
pub const ROLL: u8 = 14;
pub const WEDGE: u8 = 15;
pub const BRIDGE: u8 = 18;

/// 누가 첫 지붕의 끝에 서면 다리가 내려온다. 한 번 내려온 다리는 그대로다.
fn lower(w: &mut World) {
    let floor = w.level.floor_mut();
    let (plank, value) = (floor.clock.peal.plank, floor.sets[floor.clock.peal.plank].value);
    let near = |x: f32| (89.0..HINGE + 4.0).contains(&x);
    if value < 1.0 && (value > 0.0 || w.players.iter().flatten().any(|p| p.active() && near(p.pos.x - SPANS[BELFRY][0]) && p.ground.is_some())) {
        let down = w.turn_to(plank, 1.0, LOWER);
        let y = SLOPES[0][2].1;
        if value == 0.0 {
            w.notify(Event::Cue(0), at(BELFRY, HINGE, y + 3.0, 0.0));
        }
        if down {
            w.notify(Event::Cue(BRIDGE), at(BELFRY, HINGE + PLANK, y, 0.0));
        }
    }
}

/// 떨어지고 구르는 큰 종.
fn roll(w: &mut World) {
    let west = SPANS[BELFRY][0];
    let floor = w.level.floor.as_ref().expect("방 안이다");
    let peal = &floor.clock.peal;
    let bridging = (0.01..0.99).contains(&floor.sets[peal.plank].value);
    let next = match peal.great {
        Great::Hung | Great::Stuck => return,
        Great::Falling(t) if t < FALL => Great::Falling(t + 1),
        Great::Falling(_) => Great::Rolling(LANDS),
        Great::Rolling(x) => {
            let slow = w.players.iter().flatten().map(|p| if p.active() { p.pos.x } else { p.safe.x } - west).fold(f32::MAX, f32::min);
            let held = peal.wait > 0 || bridging || w.players.iter().flatten().any(|p| !p.active());
            let gap = slow - x;
            let pace = if held { 0.0 } else if gap > BEHINDS { (0.12 + (gap - BEHINDS) * 0.03).min(FAST) } else { CREEP };
            // 뒤에 바짝 붙었다가 앞사람이 멀어지면 다시 빨라진다.
            if x + pace >= ARCH.0 - 2.2 { Great::Stuck } else { Great::Rolling(x + pace) }
        }
    };
    let moved = next != peal.great;
    let (jam, spot, tick) = (peal.jam, center(next), w.tick);
    let peal = &mut w.level.floor_mut().clock.peal;
    (peal.great, peal.wait) = (next, peal.wait.saturating_sub(1));
    match next {
        // 종의 가운데는 아직 마당 밖의 허공이라, 부딪친 마당 끝에서 알린다.
        Great::Falling(74) => w.notify(Event::Cue(WEDGE), spot + Vec3::X * 2.5),
        // 튀어 오른 종이 내려앉는다.
        Great::Falling(114) => w.notify(Event::Cue(ROLL), spot),
        Great::Rolling(_) if moved && tick.is_multiple_of(24) => w.notify(Event::Cue(ROLL), spot),
        Great::Stuck => {
            w.level.blocks[jam].center = at(BELFRY, ARCH.0 + 0.5, ARCH.2 / 2.0, 0.0);
            w.notify(Event::Cue(WEDGE), spot);
        }
        _ => {}
    }
    let solo = w.solo();
    for i in 0..2 {
        let Some(p) = w.players[i].as_ref() else { continue };
        let x = p.pos.x - west;
        let side = if i == 0 { -4.2 } else { 4.2 };
        let ahead = |w: &World, x: f32| {
            let top = at(BELFRY, x, roof(x) + 5.0, side);
            w.level.ground_below(top).map(|g| top - Vec3::Y * (g.dist - RADIUS))
        };
        // 틈에 빠진 사람은 종이 오는 뒤쪽이 아니라 건너편에서 다시 선다.
        let gap = SLOPES.windows(2).any(|s| (s[0][2].0..s[1][0].0).contains(&x)) && p.ground.is_none();
        if matches!(next, Great::Rolling(_)) && gap && let Some(spot) = ahead(w, stand(x)) {
            w.players[i].iter_mut().for_each(|p| p.safe = spot);
        }
        let Some(p) = w.players[i].as_ref() else { continue };
        // 나란히 달리던 사람까지 함께 앞으로 보내야 종이 그 사람을 다시 치지 않는다.
        let hit = p.active() && !matches!(next, Great::Falling(..74) | Great::Stuck) && x < spot.x - west + ROUND && p.pos.y > spot.y - ROUND - 4.0 && x > YARD[0];
        if hit && let Some(to) = ahead(w, stand(spot.x - west + BEHINDS)) {
            w.hurt(i, spot);
            let Some(p) = &mut w.players[i] else { continue };
            p.safe = to;
            p.catch(solo);
            w.level.floor_mut().clock.peal.wait = 90;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Input;
    use crate::castle::Place;
    use crate::clock::court::tests::{master, put, solve, wild};

    const TEAMS: [&[usize]; 3] = [&[0], &[1], &[0, 1]];
    const SPELL: Input = Input { spell: true, ..Input::IDLE };

    /// 여기까지 배웠을 것을 모두 가진 채 종탑의 발치에서 시작한다.
    fn world(who: &[usize]) -> World {
        let mut w = World::new(Level::of(Place::Clock));
        assert!(w.start_in(BELFRY));
        who.iter().for_each(|&i| w.join(i));
        // 0틱에는 모든 스위치가 켜진 것으로 읽힌다.
        w.step([Input::IDLE; 2]);
        w
    }

    fn out(w: &World) -> bool {
        w.room() != Some(BELFRY)
    }

    fn peal(w: &World) -> &Peal {
        &w.level.floor.as_ref().unwrap().clock.peal
    }

    /// 축을 `swing`까지 돌려 놓는다.
    fn set(w: &mut World, swing: f32) {
        let sets = peal(w).sets;
        for k in 1..=100 {
            w.settle_sets();
            sets.iter().for_each(|&n| assert!(w.turn(n, swing * k as f32 / 100.0)));
        }
        w.level.floor_mut().clock.peal.swing = swing;
    }

    #[test]
    fn every_team_rings_the_bell_and_outruns_it() {
        for who in TEAMS {
            let mut w = world(who);
            let note = format!("{who:?}");
            let up = solve(&mut w, |w| w.level.group_on(TOLL, w.tick), None, &note);
            let down = solve(&mut w, out, None, &note);
            println!("{who:?} 종탑 {:.1}초 비탈 {:.1}초, 가장 오래 손 놓은 {:.1}초, 다침 {} 추락 {}", up.ticks as f32 / 60.0, down.ticks as f32 / 60.0, up.idle.max(down.idle) as f32 / 60.0, up.hits + down.hits, w.falls);
            assert!(up.idle.max(down.idle) < 5 * 60 && up.ticks < 75 * 60 && down.ticks < 50 * 60 && w.falls == 0, "{who:?} {} {}", up.idle, down.idle);
            assert!(down.hits == 0, "{who:?} {}", down.hits);
        }
    }

    #[test]
    fn leaving_the_belfry_midway_strands_no_one() {
        for (i, gone) in (0..2).flat_map(|i| (30..3000).step_by(90).map(move |t| (i, t))) {
            for back in [gone + 90, gone + 420, u32::MAX] {
                let note = format!("{i} {gone} {back}");
                let trip = solve(&mut world(&[0, 1]), out, Some((i, gone, back)), &note);
                assert!(trip.idle < 5 * 60, "{note} {}", trip.idle);
            }
        }
    }

    /// 어디에 흩어져 있고 종이 어디에 멎어 있어도 꼭대기에 모여 문에 이른다.
    #[test]
    fn the_climb_goes_on_from_anywhere() {
        for swing in [0.0, 0.3, 0.7, 1.0] {
            let spots = [at(BELFRY, 6.0, 0.0, 4.0), deck(1, swing), deck(2, swing), at(BELFRY, 2.0, LEDGES[0], -3.0), at(BELFRY, 2.0, LEDGES[1], 0.0), deck(4, swing), at(BELFRY, 30.0, TOP, 2.0)];
            for (n, (a, b)) in spots.iter().flat_map(|a| spots.iter().map(move |b| (*a, *b))).enumerate() {
                let mut w = world(&[0, 1]);
                set(&mut w, swing);
                put(&mut w, 0, a);
                put(&mut w, 1, b + Vec3::Y * 0.1);
                let trip = solve(&mut w, out, None, &format!("{n} {swing}"));
                assert!(trip.ticks < 85 * 60, "{n} {swing} {}", trip.ticks);
            }
        }
    }

    /// 재주를 다 배우고 마구 뛰어도, 종이 다 올랐을 때 갈아타지 않고는 꼭대기에 못 가고, 문은 종만이 부순다.
    #[test]
    fn only_the_great_bell_opens_the_slope() {
        for (i, seed) in (0..2).flat_map(|i| (1..40u32).map(move |s| (i, s))) {
            let mut w = world(&[i]);
            master(&mut w);
            w.level.floor_mut().passages.clear();
            let from = [at(BELFRY, 15.0, 0.0, 0.0), at(BELFRY, 2.0, LEDGES[0], 0.0), at(BELFRY, 2.0, LEDGES[1], 0.0), at(BELFRY, 40.0, TOP, 0.0)][seed as usize % 4];
            put(&mut w, i, from);
            let mut dice = seed.wrapping_mul(0x9e37_79b9) | 1;
            let (mut input, mut held) = (Input::IDLE, 0);
            for t in 0..1500 {
                if t % 11 == 0 {
                    input = wild(&mut dice);
                    // 태엽은 만지지 않아, 저 혼자 흔들리는 종만으로 오를 수 있는지 본다.
                    (input.spell, input.other) = if seed % 4 == 3 { (dice >> 21 & 7 != 0, dice >> 24 & 3 == 0) } else { (false, false) };
                }
                let mut inputs = [Input::IDLE; 2];
                inputs[i] = input;
                w.heroes[i].hp = 100.0;
                held = held.max(peal(&w).drawn);
                w.step(inputs);
                let (x, top) = (w.players[i].as_ref().unwrap().pos.x - SPANS[BELFRY][0], w.players[i].as_ref().unwrap().stood);
                assert!(w.room() == Some(BELFRY), "{i} {seed} {t}");
                assert!(seed % 4 == 3 || top < TOP - 0.1, "{i} {seed} {t} {top}");
                if w.level.group_on(TOLL, w.tick) {
                    assert!(held == DRAWN, "{i} {seed} {t} {held}");
                    break;
                }
                assert!(x < YARD[1], "{i} {seed} {t} {x}");
            }
        }
    }

    /// 큰 종을 친 뒤 탑의 어느 이정표에서 다시 이어도, 짝이 지붕에 있어도 다시 올라가 문에 이른다.
    #[test]
    fn the_tower_still_climbs_after_the_toll() {
        let spots = [at(BELFRY, 4.0, 0.0, 4.0), at(BELFRY, 1.4, LEDGES[0], -3.0), at(BELFRY, 35.0, TOP, 3.0), at(BELFRY, 93.0, 36.0, -4.0)];
        for (who, a, b) in [(0, 0), (1, 1), (0, 2), (3, 1)].into_iter().flat_map(|(a, b)| TEAMS.map(|who| (who, a, b))) {
            let mut w = world(who);
            w.level.switches.iter_mut().filter(|s| s.group == TOLL).for_each(|s| s.on_until = u32::MAX);
            who.iter().for_each(|&i| put(&mut w, i, spots[[a, b][i]]));
            let trip = solve(&mut w, out, None, &format!("{who:?} {a} {b}"));
            assert!(trip.ticks < 120 * 60 && w.falls == 0, "{who:?} {a} {b} {}", trip.ticks);
        }
    }

    /// 발판을 놓친 사람은 바닥까지 떨어지지 않고 타고 있던 종으로 돌아온다.
    #[test]
    fn whoever_falls_comes_back_to_the_bell() {
        // 혼자면 놓을 때 서쪽 끝에, 쥐고 있을 때 동쪽 끝에 멎는다.
        for (i, k, spell) in (0..2).flat_map(|i| (1..BELLS).flat_map(move |k| [false, true].map(|on| (i, k, on)))) {
            let mut w = world(&[i]);
            w.party.skills.clear();
            w.level.floor_mut().blades.clear();
            let (swing, stay) = (f32::from(u8::from(spell)), Input { spell, ..Input::IDLE });
            set(&mut w, swing);
            put(&mut w, i, deck(k, swing));
            (0..10).for_each(|_| w.step([stay; 2]));
            // 탑의 가장자리 쪽으로 걸어 내린다.
            let (mut low, off) = (f32::MAX, Input { stick: glam::Vec2::new(if k.is_multiple_of(2) { 1.0 } else { -1.0 }, 0.0), ..stay });
            for t in 0..600 {
                let mut inputs = [Input::IDLE; 2];
                inputs[i] = if t < 60 { off } else { stay };
                w.step(inputs);
                low = low.min(w.players[i].as_ref().unwrap().pos.y);
            }
            let p = w.players[i].as_ref().unwrap();
            assert!(low < deck(k, swing).y - 3.0 && low > deck(k, swing).y - 12.0 && aboard(&w, i).is_some() && p.pos.distance(deck(k, swing)) < 1.2 && w.falls == 0, "{i} {k} {spell} {low} {}", p.pos);
        }
    }

    /// 큰 종을 친 뒤 멈춰 선 사람은 몇 번이고 앞에서 다시 서고, 다른 사람이 앞서가도 종은 뒤처진 사람의 뒤에 있다.
    #[test]
    fn the_bell_never_traps_whoever_stops() {
        for (who, still) in [(&[0][..], 0), (&[1], 1), (&[0, 1], 0), (&[0, 1], 1)] {
            let mut w = world(who);
            solve(&mut w, |w| w.level.group_on(TOLL, w.tick), None, "종");
            let start = w.tick;
            let mut hits = 0;
            // 짝이 먼저 문에 닿으면 함께 넘어간다.
            while peal(&w).great != Great::Stuck && !out(&w) {
                let mut inputs = [w.bot(0), w.bot(1)];
                inputs[still] = Input::IDLE;
                let (hp, was) = (w.heroes[still].hp, peal(&w).great);
                w.step(inputs);
                assert!(peal(&w).great != was || !w.notices.iter().any(|n| n.tick == w.tick && n.event == Event::Cue(ROLL)), "멎은 종이 구르는 소리를 낸다");
                hits += u32::from(w.heroes[still].hp < hp - 1.0);
                w.heroes[still].hp = 100.0;
                // 멈춘 사람이 종에 파묻힌 채 남지 않는다.
                if let (Great::Rolling(x), Some(p)) = (peal(&w).great, w.players[still].as_ref().filter(|p| p.active())) {
                    assert!(p.pos.x - SPANS[BELFRY][0] > x, "{who:?} {still} {x} {}", p.pos);
                }
                assert!(w.tick - start < 180 * 60, "{who:?} {still} {:?} {:?}", peal(&w).great, w.players[still].as_ref().map(|p| p.pos.x - SPANS[BELFRY][0]));
            }
            println!("{who:?} {still} 멈춘 채 {}초, 치임 {hits}", (w.tick - start) / 60);
            solve(&mut w, out, None, "끝");
            assert!(hits < 24, "{hits}");
        }
    }

    /// 모두 마당에 올라 종에서 물러서야 멍에가 부러진다.
    #[test]
    fn the_yoke_breaks_only_when_all_stand_clear() {
        for (b, breaks) in [(at(BELFRY, 27.0, TOP, 0.0), false), (at(BELFRY, 6.0, 0.0, 4.0), false), (at(BELFRY, 38.0, TOP, 0.0), true)] {
            let mut w = world(&[0, 1]);
            put(&mut w, 0, at(BELFRY, 36.0, TOP, 2.0));
            put(&mut w, 1, b);
            (0..DRAWN + 20).for_each(|_| w.step([SPELL; 2]));
            (0..5).for_each(|_| w.step([Input::IDLE; 2]));
            assert_eq!(w.level.group_on(TOLL, w.tick), breaks, "{b}");
            assert_eq!(matches!(peal(&w).great, Great::Falling(_)), breaks);
        }
    }

    /// 어디서나 같은 화면을 쓰는 앞보기는 흔들림이 적은 설정에서 뒤보기로 바뀐다.
    #[test]
    fn calm_players_run_the_ridge_from_behind() {
        for calm in [false, true] {
            let mut w = world(&[0]);
            w.calm = calm;
            w.step([Input::IDLE; 2]);
            let floor = w.level.floor.as_ref().unwrap();
            let View::Chase { way: Way::Line(way), .. } = floor.zones[floor.clock.peal.zone].view else { panic!() };
            assert_eq!(way.x > 0.0, calm);
        }
    }
}
