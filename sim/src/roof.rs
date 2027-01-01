//! 새 1층 "너새의 지붕". 설계는 `docs/REMAKE.md` 7장이고, 다른 층이 다 될 때까지 `--place=Roof`로만 연다. 여섯 방이고, 둘째 방은 `gutter`에, 셋째 방은 `loft`에, 넷째 방은 `flyer`에, 다섯째 방은 `ridge`에, 너새의 무대는 `garden::nest`에 있다.
//!
//! 산골 마을과 종탑: 비 갠 저녁, 우물가에서 깨어 돌담 사이의 굽은 길을 지난다. 골목 끝의 벽을 차고 올라 비계에 서고, 집들의 지붕을 밟으며 교회를 감아 올라 종루로 넘는다.
//! 처음부터 보이는 것은 종탑 꼭대기에 선 도개교와 그 너머의 성이다. 탑의 문은 막혔으니 지붕을 돌아 올라가 다리를 내려야 한다. 장치의 규칙은 하나다: 밧줄에 매단 돌판에 몸을 실으면 줄이 이어진 다리가 움직인다.
//! 각은 `AXIS`에서 동쪽이 0도이고 북쪽으로 잰다(도). 길은 각이 커지는 쪽으로 오른다. 모든 화면이 `ROAD` 하나를 따르므로 앞만 누르고 뛰면 끝까지 간다.

use std::f32::consts::{FRAC_PI_2, PI};
use std::sync::LazyLock;

use glam::{Quat, Vec2, Vec3};

use crate::camera::{Shot, View, Way, nearest};
use crate::castle::{Place, Swap};
use crate::level::{Block, Level, Look, SwitchKind};
use crate::rooms::{Bot, plate, slide};
use crate::rpg::Skill;
use crate::{Input, RADIUS, World};

pub mod flyer;
pub mod gutter;
pub mod loft;
pub mod ridge;

pub const SPANS: [[f32; 2]; 6] = [[0.0, 48.0], [90.0, 150.0], [192.0, 264.0], [306.0, 402.0], [444.0, 660.0], [702.0, 758.0]];
/// 교회 마당의 가운데와, 숲이 시작되어 더 나갈 수 없는 반지름.
pub const AXIS: Vec3 = Vec3::new(24.0, 0.0, 0.0);
pub const WALL: f32 = 26.0;
/// 비계의 길 가운데의 반지름과 반폭과 두께.
pub const WALK: f32 = 16.5;
pub const HALF: f32 = 2.4;
pub const THICK: f32 = 0.4;
/// 비계가 시작하고 끝나는 각. 시작은 골목 끝의 벽 위, 끝은 종탑의 옆면이다.
pub const START: f32 = 300.0;
pub const END: f32 = 560.0;
/// 각과 그 자리의 높이. 헛간과 집 위에서는 용마루에 얹혀 평평하다.
/// 끝의 틈 너머는 주저앉아 한 단 낮다.
const RISE: [[f32; 2]; 9] = [[START, 6.0], [321.0, 7.0], [355.0, 7.0], [415.0, 8.22], [445.0, 8.22], [498.0, 9.9], [507.0, 9.2], [542.3, 11.0], [END, 11.0]];
/// 널이 빠진 데. 첫 것은 뛰어 건널 수 없고, 짝이 걸어 주는 다리로만 건넌다. 그 앞에는 뛸 데를 두지 않는다. 뛰어 내리다 발판을 넘어가 버린다.
pub const GAPS: [[f32; 2]; 3] = [BRIDGE, [450.0, 459.0], [498.0, 507.0]];
pub const BRIDGE: [f32; 2] = [355.0, 415.0];
/// 끌어 올리는 다리의 반폭과, 매달려 늘어져 있는 깊이. 떨어진 사람을 받는 높이보다 밑이라 뛰어 내려설 수 없다.
pub const ROW: f32 = 1.5;
const HANG: f32 = 4.5;
/// 골목 끝의 벽과 종루의 바닥의 높이.
pub const EAVE: f32 = 6.0;
pub const BELFRY: f32 = 17.0;
/// 매단 돌판이 박힌 각과, 건너편에서 돌을 붙든 줄이 가로지른 각.
pub const STONE: f32 = 322.9;
pub const PIN: f32 = 425.5;
/// 떨어져 다리를 붙들어 줄 돌이 매달린 자리의 반지름과 각.
pub const HUNG: [f32; 2] = [12.7, 413.0];

const KICK: usize = 0;
pub const NEAR: usize = 1;
pub const FAR: usize = 2;
pub const ROPES: [usize; 2] = [3, 4];
const OUT: usize = 5;
/// 종탑 꼭대기의 도개교.
pub const SPAN: usize = 6;
/// 벽 집의 두께와 종탑의 반폭.
const THIN: f32 = 1.24;
const TOWER: f32 = 2.67;
/// 디딘 데보다 이만큼 떨어지면 받는다. 지붕의 비탈에 닿기 전이다.
const CATCH: f32 = 2.5;

/// 교회 마당에 선 것의 갈래. 이름은 `village.glb`의 `Vil*`과 같다.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Kind {
    House,
    Barn,
    Cottage,
    Stable,
    Church,
    Tower,
    WallHouse,
    StoneWall,
    StoneEnd,
    Well,
    Barrel,
    Bench,
    Hay,
    Load,
    Heap,
    Crag,
    Anvil,
    Pot,
    Campfire,
    Woodpile,
    Logs,
    Fence,
    Grave,
    Cross,
    Shrine,
    Lamp,
    Tree,
    TreeB,
}

/// 선 자리와 y축으로 돌린 각(라디안). 부딪히는 상자와 그림이 함께 쓴다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Thing {
    pub kind: Kind,
    pub at: Vec3,
    pub turn: f32,
}

pub fn spot(r: f32, a: f32, y: f32) -> Vec3 {
    let (sin, cos) = a.to_radians().sin_cos();
    AXIS + Vec3::new(r * cos, y, -r * sin)
}

/// 각 `a`에서 비계를 오르는 사람의 앞과 오른쪽.
pub fn ways(a: f32) -> [Vec3; 2] {
    let (sin, cos) = a.to_radians().sin_cos();
    [Vec3::new(-sin, 0.0, -cos), Vec3::new(cos, 0.0, -sin)]
}

/// 모형의 +z가 `to`를 보게 돌리는 각.
fn face(to: Vec3) -> f32 {
    to.x.atan2(to.z)
}

/// 비계의 길에서 각 `a`의 높이.
pub fn height(a: f32) -> f32 {
    let n = RISE.partition_point(|r| r[0] < a).clamp(1, RISE.len() - 1);
    let [[from, low], [to, high]] = [RISE[n - 1], RISE[n]];
    low + (high - low) * ((a - from) / (to - from)).clamp(0.0, 1.0)
}

/// 골목 끝의 벽에서 차고 오르는 면의 밑동과, 비계 끝에 닿은 종탑 면의 밑동(비계의 높이).
pub fn walls() -> [Vec3; 2] {
    [spot(WALK, START, 0.0) - ways(START)[0] * THIN, spot(WALK, END, height(END))]
}

/// 깨어난 자리에서 종루까지의 길. 앞만 누르는 사람은 이 선을 따라간다. 곧게 선 두 마디가 벽차기다.
pub static ROAD: LazyLock<Vec<Vec3>> = LazyLock::new(|| {
    let on = |x: f32, z: f32| AXIS + Vec3::new(x, 0.0, z);
    let arc = |x: f32, z: f32, r: f32, from: f32, to: f32| {
        let count = ((to - from).abs() / 10.0).ceil();
        (0..=count as usize).map(move |k| on(x, z) + spot(r, from + (to - from) * k as f32 / count, 0.0) - AXIS)
    };
    let [gate, tower] = walls();
    let mut road = vec![on(-18.5, -6.8)];
    // 종탑을 오른쪽으로 끼고 돌았다가 왼쪽으로 크게 꺾어 골목에 든다.
    road.extend(arc(-13.5, 8.4, 5.4, 38.0, 0.0));
    road.extend(arc(-3.1, 15.1, 5.0, 180.0, START));
    road.extend([gate, gate.with_y(EAVE)]);
    road.extend((0..).map(|k| START + k as f32 * 4.0).take_while(|a| *a < END).map(|a| spot(WALK, a, height(a))));
    let up = tower.with_y(BELFRY);
    road.extend([tower, up, up + ways(END)[0] * 17.0]);
    road
});

/// 비계의 널 한 장마다의 두 끝. `r`은 가운데의 반지름이다.
fn boards([from, to]: [f32; 2], r: f32) -> impl Iterator<Item = [Vec3; 2]> {
    let count = ((to - from) / 9.0).round().max(1.0);
    let at = move |k: usize| { let a = from + (to - from) * k as f32 / count; spot(r, a, height(a)) };
    (0..count as usize).map(move |k| [at(k), at(k + 1)])
}

/// 처음부터 놓여 있는 비계의 널. 반폭은 `HALF`다.
pub fn decks() -> impl Iterator<Item = [Vec3; 2]> {
    let ends = std::iter::once(START).chain(GAPS.map(|g| g[1]));
    ends.zip(GAPS.map(|g| g[0]).into_iter().chain([END])).flat_map(|(from, to)| boards([from, to], WALK))
}

/// 길에서 벗어난 곧은 널의 두 끝과 반폭. 두레박에서 비계로 가는 다리, 종탑 옆 두레박을 타는 자리, 종루 밖의 난간뜰, 도개교 건너 바위에 붙은 뜰이다.
pub fn stages() -> [([Vec3; 2], f32); 4] {
    let [gate, tower] = walls();
    let ([f, r], [g, s]) = (ways(START), ways(END));
    let side = gate - r * 3.9 + Vec3::Y * EAVE;
    let ledge = tower - s * 3.9;
    let out = tower.with_y(BELFRY);
    [([side - f * 6.2, side + f * 2.4], 1.52), ([ledge - g * 2.7, ledge], 1.3), ([out + g * (TOWER * 2.0 - 0.1), out + g * 9.2], 1.52), ([out + g * 14.4, out + g * 19.5], 1.52)]
}

/// 두레박의 아래쪽 윗면 가운데와 위쪽 높이와 도는 각. 먼저 오른 사람이 내려 준다.
pub fn hoists() -> [(Vec3, f32, f32); 2] {
    let [gate, tower] = walls();
    let ([f, r], [g, s]) = (ways(START), ways(END));
    [(gate - r * 3.9 - f * 7.55 + Vec3::Y * 0.05, EAVE, face(f)), (tower - s * 4.02 + g * 1.3 + Vec3::Y * 0.05, BELFRY, face(g))]
}

/// 두 끝을 잇는 널의 한가운데와 기울기와 길이. 어느 쪽으로 가든 옆으로는 기울지 않는다.
pub fn lie([a, b]: [Vec3; 2]) -> (Vec3, Quat, f32) {
    let line = b - a;
    let turn = Quat::from_rotation_y(f32::atan2(-line.z, line.x));
    (a.midpoint(b), turn * Quat::from_rotation_z(line.y.atan2(line.with_y(0.0).length())), line.length())
}

/// 비계를 받친 장대의 발과 머리. 밑을 지나는 길과 용마루에 얹힌 데는 비운다.
pub fn posts() -> impl Iterator<Item = [Vec3; 2]> {
    let ends = [302.0, 311.0, 320.0, 446.5, 449.0, 460.5, 472.0, 484.0, 496.5, 508.5, 517.0, 534.0, 547.0, 558.5];
    let feet = ends.into_iter().flat_map(|a| [WALK - HALF - 0.35, WALK + HALF + 0.35].map(|r| [spot(r, a, 0.0), spot(r, a, height(a) - 0.2)]));
    feet.filter(|[foot, _]| nearest(&ROAD, *foot).1.distance(*foot) > 2.6)
}

/// 마을에 선 모든 것. 풀과 꽃처럼 걸리지 않는 것과 `WALL` 밖의 숲은 그림이 더한다.
pub fn things() -> Vec<Thing> {
    use Kind::*;
    let mut all = vec![];
    let mut put = |kind, at: Vec3, turn: f32| all.push(Thing { kind, at, turn });
    let on = |x: f32, z: f32| AXIS + Vec3::new(x, 0.0, z);
    let [gate, tower] = walls();
    let ([f, r], g) = (ways(START), ways(END)[0]);
    // 용마루는 길을 따라 놓인다.
    let along = |a: f32| face(-ways(a)[1]);

    put(Church, AXIS, 0.0);
    put(Tower, tower.with_y(0.0) + g * TOWER, face(-g));
    put(Barn, spot(WALK, 338.0, 0.0), along(338.0));
    put(House, spot(WALK, 430.0, 0.0), along(430.0));
    put(Stable, on(-18.5, 14.5), face(Vec3::new(18.5, 0.0, -14.5)));
    put(Cottage, on(3.0, 25.0), face(-r));
    // 골목. 끝의 벽은 땅에 3m 묻혀 지붕이 비계의 높이다.
    put(WallHouse, gate + f * (THIN / 2.0) - Vec3::Y * 3.0, face(-f));
    put(WallHouse, gate - f * 2.92 - r * 3.9 - Vec3::Y * 3.0, face(r));
    put(WallHouse, gate - f * 2.92 + r * 3.9, face(-r));

    // 깨어난 자리
    put(Well, on(-14.4, -16.0), 0.5);
    put(Campfire, on(-11.2, -5.6), 0.0);
    put(Bench, on(-11.0, -7.7), 0.2);
    put(Pot, on(-9.6, -5.8), 0.8);
    put(Woodpile, on(-22.4, -1.2), 0.3);
    put(Shrine, on(-19.6, 1.8), face(Vec3::new(0.6, 0.0, -1.0)));
    // 길가의 돌담은 굽이의 바깥쪽에만 쌓았다.
    let wall = |x: f32, z: f32, r: f32, a: f32| (on(x, z) + spot(r, a, 0.0) - AXIS, along(a));
    let bends = [(-13.5, 8.4, 8.3, 31.0), (-13.5, 8.4, 8.3, 9.0), (-3.1, 15.1, 7.9, 198.0), (-3.1, 15.1, 7.9, 220.6), (-3.1, 15.1, 7.9, 243.2), (-3.1, 15.1, 7.9, 265.8)];
    for (at, turn) in bends.map(|(x, z, r, a)| wall(x, z, r, a)) {
        put(StoneWall, at, turn);
    }
    for (x, z) in [(-16.1, 1.0), (-18.0, -1.5), (-8.5, 1.3), (-10.4, -1.1), (-12.3, -3.5)] {
        put(StoneWall, on(x, z), face(Vec3::new(-0.788, 0.0, 0.616)));
    }
    put(StoneEnd, on(-5.1, 10.2), 0.0);
    for (x, z) in [(-20.9, 3.6), (-9.6, -2.8), (-4.6, 13.4), (-19.7, -3.5)] {
        put(Lamp, on(x, z), 0.0);
    }
    put(Lamp, gate - f * 0.5 + r * 2.95, 0.0);
    put(Hay, on(-13.0, 21.4), 0.4);
    put(Hay, on(-14.9, 20.8), 1.3);
    // 길가에 남은, 그물에 묶인 돌. 위에서 다리를 붙들 돌과 같은 것이다.
    put(Load, on(-13.6, 14.4), along(228.0));
    // 종탑의 문은 무너진 돌에 막혀 있다.
    put(Heap, tower.with_y(0.0) - g * 0.8, face(-g));
    // 도개교 건너, 성으로 가는 문이 난 바위.
    put(Crag, (tower + g * 24.8).with_y(0.0), face(-g));
    // 교회 마당
    for (n, (x, z)) in [(7.4, -4.2), (9.6, -3.8), (7.7, -1.2), (9.9, -0.8), (7.9, 2.0), (10.1, 2.5)].into_iter().enumerate() {
        put(if n == 3 { Cross } else { Grave }, on(x, z), FRAC_PI_2 + (n as f32 * 2.4).sin() * 0.2);
    }
    put(Cross, on(-8.6, -4.0), 1.2);
    for (kind, r, a) in [(Barrel, 12.3, 331.0), (Barrel, 12.2, 327.0), (Anvil, 12.0, 344.0), (Logs, 22.6, 438.0), (Barrel, 21.0, 424.0)] {
        put(kind, spot(r, a, 0.0), along(a));
    }
    for n in 0..8 {
        put(Fence, spot(24.6, 340.0 + n as f32 * 7.1, 0.0), along(340.0 + n as f32 * 7.1));
    }
    for (n, (r, a)) in [(29.8, 200.0), (29.8, 122.0), (29.4, 104.0), (29.5, 76.0), (29.7, 52.0), (29.7, 26.0), (29.8, 2.0), (29.8, 318.0)].into_iter().enumerate() {
        put(if n % 3 == 1 { TreeB } else { Tree }, spot(r, a, 0.0), n as f32 * 1.7);
    }
    all
}

/// 두 비탈의 지붕 두 장. 용마루는 x를 따르고 높이는 `ridge - t * |z|`이며, 처마는 z가 `eave`인 데까지다.
fn gable(ridge: f32, t: f32, eave: f32, long: f32) -> [(Vec3, Vec3, Quat); 2] {
    let (tilt, slope) = (t.atan(), (1.0 + t * t).sqrt());
    [1.0, -1.0].map(|side| {
        let rot = Quat::from_rotation_x(tilt * side);
        (Vec3::new(0.0, ridge - t * eave / 2.0, side * eave / 2.0) - rot * Vec3::Y * 0.12, Vec3::new(long, 0.12, eave * slope / 2.0), rot)
    })
}

impl Kind {
    /// 제자리에서 잰, 부딪히는 상자의 가운데와 반과 기울기. 나무는 줄기뿐이다.
    fn boxes(self) -> Vec<(Vec3, Vec3, Quat)> {
        let v = Vec3::new;
        let plain = |low: Vec3, high: Vec3| (low.midpoint(high), (high - low) / 2.0, Quat::IDENTITY);
        // 벽의 반폭과, 지붕의 용마루와 기울기와 처마와 반길이.
        let house = |[x, z]: [f32; 2], [ridge, t, eave, long]: [f32; 4]| {
            let wall = plain(v(-x, 0.0, -z), v(x, ridge - t * z - 0.12, z));
            // 박공이 비면 카메라가 다락으로 들어간다.
            let attic = [0.67, 0.34].map(|k| plain(v(-x, 0.0, -z * k), v(x, ridge - t * z * k - 0.12, z * k)));
            std::iter::once(wall).chain(gable(ridge, t, eave, long)).chain(attic).collect::<Vec<_>>()
        };
        let prop = |x: f32, y: f32, z: f32| vec![plain(v(-x, 0.0, -z), v(x, y, z))];
        match self {
            Kind::House => house([3.5, 2.85], [7.6, 1.047, 3.17, 3.82]),
            Kind::Barn => house([4.5, 3.1], [6.4, 0.96, 3.42, 4.82]),
            Kind::Cottage => house([3.0, 2.6], [5.2, 0.992, 2.92, 3.32]),
            Kind::Church => {
                let spin = Quat::from_rotation_y(FRAC_PI_2);
                house([7.6, 3.7], [10.0, 1.394, 4.0, 7.92]).into_iter().map(|(at, half, rot)| (spin * at, half, spin * rot)).collect()
            }
            Kind::Stable => {
                let mut all = vec![plain(v(-5.2, 0.0, -2.3), v(5.2, 2.4, -2.0)), plain(v(-5.2, 0.0, -2.3), v(-4.9, 2.4, 2.2)), plain(v(4.9, 0.0, -2.3), v(5.2, 2.4, 2.2))];
                all.extend(gable(4.4, 0.84, 2.42, 5.32));
                // 안은 비탈까지 채워 들어가지도 올라서지도 못한다.
                all.extend([1.0, 0.67, 0.34].map(|k| plain(v(-4.9, 0.0, -2.2 * k), v(4.9, 4.28 - 0.84 * 2.2 * k, 2.2 * k))));
                all
            }
            // 종루의 바닥까지만 남았다. 지붕이 있으면 카메라가 그 속을 지난다.
            Kind::Tower => vec![plain(v(-TOWER, 0.0, -TOWER), v(TOWER, BELFRY, TOWER))],
            Kind::WallHouse => prop(2.62, 9.0, THIN / 2.0),
            Kind::StoneWall => prop(1.55, 0.87, 0.26),
            Kind::StoneEnd => prop(0.35, 0.95, 0.3),
            // 우물의 돌과 그 위의 지붕.
            Kind::Well => vec![plain(v(-1.0, 0.0, -1.0), v(1.0, 1.0, 1.0)), plain(v(-1.84, 2.2, -1.34), v(1.84, 3.03, 1.34))],
            Kind::Barrel => prop(0.34, 0.96, 0.34),
            Kind::Load => prop(0.6, 1.0, 0.55),
            Kind::Heap => prop(0.85, 0.6, 0.8),
            Kind::Crag => prop(4.2, 20.0, 4.2),
            Kind::Bench => prop(0.95, 0.48, 0.16),
            Kind::Hay => prop(0.8, 1.47, 0.66),
            Kind::Anvil => prop(0.48, 0.93, 0.44),
            Kind::Pot => prop(0.44, 0.6, 0.38),
            Kind::Campfire => prop(0.85, 0.32, 0.74),
            Kind::Woodpile => prop(1.22, 1.24, 1.4),
            Kind::Logs => prop(0.31, 1.39, 1.99),
            Kind::Fence => prop(1.51, 1.2, 0.13),
            Kind::Grave => prop(0.37, 1.52, 0.1),
            Kind::Cross => prop(0.38, 1.82, 0.15),
            Kind::Shrine => prop(0.45, 0.9, 0.42),
            Kind::Lamp => prop(0.16, 2.4, 0.16),
            Kind::Tree | Kind::TreeB => prop(0.3, 4.0, 0.3),
        }
    }

    /// 카메라를 미는 큰 것인지.
    fn building(self) -> bool {
        matches!(self, Kind::House | Kind::Barn | Kind::Cottage | Kind::Stable | Kind::Church | Kind::Tower | Kind::WallHouse | Kind::Crag)
    }
}

/// `a`에서 `b`까지의 널. 이웃과 바깥쪽 모서리까지 맞닿게 `over`만큼 길다.
pub(crate) fn board(l: &mut Level, ends: [Vec3; 2], half: f32, over: f32, look: Look) -> usize {
    let (middle, rot, long) = lie(ends);
    l.blocks.push(Block { center: middle - rot * Vec3::Y * THICK / 2.0, half: Vec3::new(long / 2.0 + over, THICK / 2.0, half), rot, look });
    l.blocks.len() - 1
}

/// `foot`에서 `out` 쪽을 보는, 반폭 `half`의 거친 면. 두께는 벽 속으로 묻는다.
fn rough(l: &mut Level, foot: Vec3, out: Vec3, half: f32, [low, high]: [f32; 2]) {
    let center = (foot - out * 0.1).with_y((low + high) / 2.0);
    l.blocks.push(Block { center, half: Vec3::new(half, (high - low) / 2.0, 0.1), rot: Quat::from_rotation_y(face(out)), look: Look::Rough });
}

/// 걷는 사람의 등 뒤에서 조금 위. 종루 안에서는 홍예 밑으로 들여다보게 낮다.
const SHOT: Shot = Shot { back: 9.0, up: 4.4, ahead: 5.0, aim: 1.0, lens: 62.0, solid: true };
const UNDER: Shot = Shot { back: 6.6, up: 1.7, ahead: 5.0, aim: 0.8, lens: 62.0, solid: true };

fn road(shot: Shot) -> View {
    View::Chase { way: Way::Road(&ROAD), shot }
}

/// 이정표 `at`에서 다시 시작하는 사람이 서도록 옮긴 자리. 그 사람은 이정표 옆의 길 위에 선다.
fn camp(at: Vec3) -> Vec3 {
    at - Vec3::new(1.4, 0.0, 1.0)
}

/// 이정표가 선 자리. 다시 시작한 사람의 등 뒤가 아니라 길의 안쪽 옆에 세워 카메라를 막지 않는다.
pub fn shrine(n: usize, at: Vec3) -> Vec3 {
    let village = [Vec3::new(9.9, 0.0, -5.1), spot(14.6, 305.0, at.y), spot(14.6, 434.0, at.y), spot(14.6, 546.0, at.y)];
    village.into_iter().chain(gutter::lanterns()).chain(loft::lanterns()).chain(flyer::lanterns()).chain(ridge::lanterns()).chain([at + Vec3::new(-3.0, 0.0, 3.4)]).nth(n).unwrap_or(at)
}

pub(crate) fn level() -> Level {
    let mut l = Level::rooms(Place::Roof, &SPANS, SPANS[5][1]);
    let v = Vec3::new;
    let ([gate, tower], [f, r], [g, s]) = (walls(), ways(START), ways(END));
    let deck = tower.with_y(BELFRY);
    l.disc(AXIS, WALL + 0.4, 0.0, 2.0);
    for n in 0..24 {
        let a = n as f32 * 15.0;
        let half = v(0.5, 32.0, (WALL + 1.0) * (PI / 24.0).tan() + 0.05);
        l.blocks.push(Block { center: spot(WALL + 0.5, a, 30.0), half, rot: Quat::from_rotation_y(a.to_radians()), look: Look::Unseen });
    }
    for thing in things() {
        let turn = Quat::from_rotation_y(thing.turn);
        let look = if thing.kind.building() { Look::Stage } else { Look::Unseen };
        l.blocks.extend(thing.kind.boxes().into_iter().map(|(at, half, rot)| Block { center: thing.at + turn * at, half, rot: turn * rot, look }));
    }

    // 비계
    for piece in decks() {
        board(&mut l, piece, HALF, 0.22, Look::Stage);
    }
    for (ends, half) in stages() {
        board(&mut l, ends, half, 0.0, Look::Stage);
    }
    for [foot, top] in posts() {
        l.wall(foot - v(0.12, 0.0, 0.12), top + v(0.12, 0.0, 0.12), Look::Unseen);
    }
    // 돌판에 선 사람의 무게로 끌려 올라오는 다리.
    for piece in boards(BRIDGE, WALK) {
        let block = board(&mut l, piece, ROW, 0.12, Look::Gate(NEAR));
        l.blocks[block].center.y -= HANG;
        slide(&mut l, NEAR, block, Vec3::Y * HANG, false);
    }
    plate(&mut l, NEAR, spot(WALK, STONE, height(STONE)), None);
    // 혼자면 밟고 나서 건너갈 틈이 있고, 돌판을 뛰어넘어 왔어도 다리 앞에 서면 걸린다.
    l.switches[0].solo_pos = spot(WALK, 350.0, height(350.0));
    l.floor_mut().swaps.push(Swap::Hold(0, Some(480)));
    // 건너온 사람이 줄을 끊으면 매달린 돌이 떨어져 다리를 대신 붙든다.
    l.switch(SwitchKind::Touch, FAR, spot(WALK, PIN, height(PIN) + 1.4));
    let hung = spot(HUNG[0], HUNG[1], height(HUNG[1]) + 1.9);
    l.blocks.push(Block { center: hung, half: v(0.55, 0.5, 0.55), rot: Quat::IDENTITY, look: Look::Unseen });
    let block = l.blocks.len() - 1;
    slide(&mut l, FAR, block, -Vec3::Y * (hung.y - 0.5), true);

    // 두 벽차기. 길이 벽을 가로지르므로 앞을 누른 채 찬다.
    rough(&mut l, gate, -f, 2.62, [0.4, EAVE]);
    rough(&mut l, tower, -g, 1.6, [tower.y + 0.4, BELFRY]);
    for (group, at) in ROPES.into_iter().zip([gate - r * 5.0 - f * 5.0 + Vec3::Y * (EAVE + 0.9), deck + g * 0.7 - s * 1.9 + Vec3::Y * 0.9]) {
        l.switch(SwitchKind::Touch, group, at);
    }
    for (bottom, top, turn) in hoists() {
        l.mover(bottom, bottom.with_y(top), Vec2::new(2.6, 2.6), 9.0, 0.0);
        let block = l.floor_mut().movers.last().expect("방금 놓았다").block;
        l.blocks[block].rot = Quat::from_rotation_y(turn);
    }
    // 난간뜰의 끝은 다리가 내려올 때까지 막혀 있다. 뛰는 높이(3m)보다 넉넉히 높아, 앞을 누르는 사람이 넘어가지 않는다.
    let stop = |l: &mut Level, along: f32| {
        l.blocks.push(Block { center: deck + g * along + Vec3::Y * 3.0, half: v(1.6, 3.0, 0.2), rot: Quat::from_rotation_y(face(g)), look: Look::Unseen });
        l.blocks.len() - 1
    };
    let rail = stop(&mut l, 9.4);
    slide(&mut l, SPAN, rail, Vec3::NEG_Y * 6.3, true);
    stop(&mut l, 17.75);
    let leaf = board(&mut l, [deck + g * 9.1, deck + g * 14.5], 1.52, 0.0, Look::Gate(SPAN));
    l.blocks[leaf].center.y -= 7.0;
    slide(&mut l, SPAN, leaf, Vec3::Y * 7.0, true);

    l.switch(SwitchKind::Orb(Skill::WallKick), KICK, gate - f * 9.0 + Vec3::Y * 1.4);
    // 혼자 달려 지나가며 둘을 다 켜지 못하게 앞의 것은 밟은 동안만 켜진다. 끝의 것은 제자리에서 뛰는 동안 버틴다.
    for (along, hold) in [(TOWER, 1), (7.4, 60)] {
        plate(&mut l, SPAN, deck + g * along, Some(hold));
        let n = l.switches.len() - 1;
        l.floor_mut().swaps.push(Swap::Hold(n, Some(480)));
    }
    l.switch(SwitchKind::Landing, OUT, deck + g * 16.0);

    // 동전은 끊긴 다리가 이어질 자리와 뛸 자리와 갈림을 알려 주는 데에만 둔다.
    let on = |r: f32, a: f32, up: f32| spot(r, a, height(a) + up);
    let bridge = [370.0, 385.0, 400.0].map(|a| on(WALK, a, 0.9));
    let leaps = [454.5, 502.5].map(|a| on(WALK, a, 2.2));
    let pairs = [470.0, 484.0].into_iter().flat_map(|a| [-1.6, 1.6].map(|off| on(WALK + off, a, 0.9)));
    let ground = [6, 12, 19, 26].map(|n: usize| ROAD[n] + Vec3::Y * 0.9);
    let floor = l.floor_mut();
    floor.coins = bridge.into_iter().chain(leaps).chain(pairs).chain(ground).collect();
    floor.camps = vec![camp(AXIS + v(-16.0, 0.0, -3.6)), camp(spot(WALK, 305.0, EAVE)), camp(spot(WALK, 434.0, height(434.0))), camp(spot(WALK, 546.0, height(546.0)))];
    // 처음에도 이정표 옆에서 깨어난다. 층의 서쪽 끝에서 시작하면 화면이 숲속에 선다.
    floor.camp = Some(0);

    l.shot(v(-4.0, BELFRY - 0.3, -28.0), v(52.0, 60.0, 28.0), road(UNDER));
    l.shot(v(-4.0, -3.0, -28.0), v(52.0, 60.0, 28.0), road(SHOT));
    // 모두 켜는 사람의 눈앞에서 움직이므로 따로 비추지 않는다.
    [NEAR, FAR, SPAN].into_iter().for_each(|group| l.beat(group, 0, road(SHOT)));
    // 종탑 위에 선 도개교와 그 너머의 성을 본 다음, 깨어난 두 사람의 등 뒤로 내려온다.
    let wake = AXIS + v(-16.0, RADIUS, -3.6);
    let play = road(SHOT).pose(wake, road(SHOT).dir(wake));
    let eye = [AXIS + v(-21.0, 21.0, -11.0), play.eye];
    let look = [AXIS + v(-7.4, 24.0, 15.7), play.target];
    l.floor_mut().reveals.push((0, View::Rail { run: [Vec3::ZERO; 2], eye, look, lens: play.lens }));
    gutter::level(&mut l);
    loft::level(&mut l);
    flyer::level(&mut l);
    ridge::level(&mut l);
    // 보스의 이정표는 층의 마지막 것이라야 한다.
    crate::garden::nest::build(&mut l);
    l
}

/// 비계에서 떨어진 사람을 지붕에 닿기 전에 받고, 줄에 매인 것들을 붙들어 둔다.
pub(crate) fn step(w: &mut World) {
    let solo = w.solo();
    for n in 0..2 {
        // 레일에서 놓친 사람은 레일이 데려온다.
        let Some(p) = w.players[n].as_ref().filter(|p| p.active() && p.grind.is_none()) else { continue };
        // 내려앉는 다리에 실려 가는 사람은 디딘 데가 함께 내려가므로 마지막 안전한 자리에서 잰다.
        let sinking = || w.level.ground_below(p.pos).is_some_and(|g| matches!(g.look, Look::Gate(_)));
        let from = if p.ground.is_none() { p.stood } else if sinking() { p.safe.y - RADIUS } else { continue };
        if from > EAVE - 0.5 && p.pos.y - RADIUS < from - CATCH && !gutter::lands(&w.level, p.pos, from) && !loft::lands(&w.level, p.pos, from) && !flyer::lands(&w.level, p, from) {
            let room = SPANS.iter().rposition(|s| p.pos.x > s[0]);
            let p = w.players[n].as_mut().expect("방금 보았다");
            match room {
                Some(2) => loft::retreat(p),
                Some(3) => flyer::retreat(p),
                _ => {}
            }
            p.catch(solo);
        }
    }
    // 떨어진 돌은 다리를, 둘의 무게로 한 번 넘어간 도개교는 저를 놓지 않는다. 돌판에 선 동안에는 틱마다 다시 적히므로 늘 본다.
    for (done, keep) in [(FAR, NEAR), (SPAN, SPAN)] {
        if w.level.group_on(done, w.tick) {
            w.level.switches.iter_mut().filter(|s| s.group == keep).for_each(|s| s.on_until = u32::MAX);
        }
    }
    // 두레박은 바퀴를 돌려 줄 때까지 밑에서 기다린다.
    for (n, group) in ROPES.into_iter().enumerate() {
        if !w.level.group_on(group, w.tick) {
            w.level.floor_mut().movers[n].frost.halt();
        }
    }
    let ([_, tower], g) = (walls(), ways(END)[0]);
    let beyond = |w: &World, along: f32| w.met(|p| p.active() && p.pos.x < SPANS[0][1] && p.pos.y > BELFRY && (p.pos - tower).dot(g) > along);
    // 다리 앞에서 함께하기 시작한 짝은 앞의 돌판을 밟은 적이 없다. 모두 돌판을 지나 다리에 막혀 섰으면 무게가 다 실린 것으로 친다.
    if beyond(w, 7.4) {
        w.level.switches.iter_mut().filter(|s| s.group == SPAN).for_each(|s| s.on_until = u32::MAX);
    }
    if beyond(w, 15.0) {
        w.level.switches.iter_mut().filter(|s| s.group == OUT).for_each(|s| s.on_until = u32::MAX);
        // 바위에 난 홍예로 들어가 성벽의 홍예로 나온다. 앞만 누르고 있으면 된다.
        w.go(crate::shop::Way::Passage(0, 1), Vec3::INFINITY, Vec3::Z);
    }
    gutter::step(w);
    loft::step(w);
    flyer::step(w);
    ridge::step(w);
}

/// 앞만 누르고, 바닥이 끊기거나 거친 벽에 닿으면 뛴다. 두 번 뛸 줄 알면 턱에 막혀도 뛰고, 떠올랐는데 아직 턱이나 허공이 앞이면 한 번 더 뛴다.
fn forward(w: &World, i: usize) -> Input {
    let Some(p) = &w.players[i] else { return Input::default() };
    let heading = w.cameras[i].heading;
    if loft::waits(&w.level, p.pos) {
        return Input { stick: Vec2::Y, ..Input::default() };
    }
    let face = w.can(Skill::DoubleJump) && w.level.blocks.iter().any(|b| b.look == Look::Stage && b.ray(p.pos + Vec3::Y * 0.6, heading).is_some_and(|(far, _)| far < 1.6));
    let hole = |at: Vec3| w.level.ground_below(at).is_none_or(|g| g.dist > RADIUS + 1.2);
    let rough = w.level.wall_beside(p.pos).is_some_and(|(n, rough)| rough && n.dot(heading) < -0.3);
    let jump = if p.ground.is_some() {
        let toe = p.pos + heading * (0.35 + p.speed() * 0.05);
        // 물이 넘는 둑은 뛰어오른다.
        let weir = w.level.ground_below(p.pos + heading * (0.7 + p.speed() * 0.11) + Vec3::Y * (2.1 - RADIUS)).is_some_and(|g| g.dist < 1.0);
        !p.held.jump && (rough || weir || face || hole(toe))
    } else if p.wall.is_some() && p.vel.y < 2.0 {
        !p.held.jump
    } else if p.air_jump && w.can(Skill::DoubleJump) && p.vel.y < 2.0 && (face || hole(p.pos + heading * 0.6)) {
        !p.held.jump
    } else {
        p.vel.y > 0.0
    };
    Input { stick: Vec2::Y, jump, ..Input::default() }
}

/// 처음부터 끝까지 가는 자동 입력. 길을 따라 앞만 누르고, 둘이면 2P가 다리를 붙들고 1P가 먼저 건넌다.
pub(crate) fn bot(w: &World, i: usize) -> Input {
    let Some(p) = &w.players[i] else { return Input::default() };
    if let Some(input) = ridge::bot(w, i) {
        return input;
    }
    let b = Bot::new(w, i, p);
    let near = w.level.switches.iter().find(|s| s.group == NEAR).map_or(Vec3::ZERO, |s| s.pos);
    if !w.covers(i) && !raised(w, FAR) && p.ground.is_some() && (b.feet().y - height(STONE)).abs() < 0.3 {
        if i == 1 && p.pos.distance(near) < 1.5 {
            return b.walk(near);
        }
        // 다리가 다 걸릴 때까지 끝에서 조금 물러나 기다린다.
        let brink = spot(WALK, BRIDGE[0] - 7.0, p.pos.y);
        if i == 0 && !raised(w, NEAR) && p.pos.distance(brink) < 1.5 {
            return b.walk(brink);
        }
    }
    if let Some(at) = flyer::back(w, p) {
        return b.walk(at);
    }
    let input = forward(w, i);
    let off = (p.pos - nearest(track(p.pos), p.pos).1).dot(w.cameras[i].right());
    Input { stick: Vec2::new(((b.lane * 0.5 - off) * 0.3).clamp(-0.3, 0.3), 1.0), jump: input.jump, ..spells(w, i) }
}

/// 길을 막은 장치 앞에서 쓰는 스킬.
fn spells(w: &World, i: usize) -> Input {
    match w.room() {
        Some(2) => loft::spells(w, i),
        Some(3) => flyer::spells(w, i),
        _ => gutter::spells(w, i),
    }
}

/// `p`가 있는 방의 길.
pub(crate) fn track(p: Vec3) -> &'static [Vec3] {
    if p.x < SPANS[0][1] { &ROAD } else if p.x < SPANS[2][0] { &gutter::ROAD } else if p.x < SPANS[3][0] { &loft::ROAD } else if p.x < SPANS[4][0] { &flyer::ROAD } else { &ridge::ROAD }
}

/// 다리가 다 올라와 걸렸는지.
fn raised(w: &World, row: usize) -> bool {
    w.level.gates.iter().filter(|g| g.group == row).all(|g| g.t >= 1.0)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    fn enter(players: &[usize]) -> World {
        let mut w = World::new(Level::of(Place::Roof));
        w.story = false;
        players.iter().for_each(|&i| w.join(i));
        w.cut_cameras();
        w
    }

    /// 다섯 방을 모두 지나 너새의 무대에 올라섰는지. 싸움은 `garden::nest`가 시험한다.
    fn up(w: &World) -> bool {
        w.room() == Some(5)
    }

    /// 이정표 `camp` 옆에서 옆으로 `off`만큼 비켜 시작한다.
    pub(crate) fn wake(who: usize, camp: usize, off: f32, calm: bool) -> World {
        let mut w = World::new(Level::of(Place::Roof));
        (w.story, w.calm) = (false, calm);
        w.level.floor_mut().camp = Some(camp);
        // 이어 하는 층은 이미 둘러본 층이다.
        w.level.floor_mut().visited[0] = camp > 0;
        w.level.floor_mut().visited[1] = camp > 4;
        w.level.floor_mut().visited[2] = camp > 7;
        w.level.floor_mut().visited[3] = camp > 10;
        w.level.floor_mut().visited[4] = camp > 13;
        if camp > 0 {
            w.party.learn(Skill::WallKick);
        }
        if camp > 4 {
            w.party.learn(Skill::Wind);
        }
        if camp > 7 {
            w.party.learn(Skill::DoubleJump);
        }
        if camp > 10 {
            w.party.learn(Skill::Beast);
        }
        w.join(who);
        let p = w.players[who].as_ref().unwrap().pos;
        let dir = View::Chase { way: Way::Road(track(p)), shot: SHOT }.dir(p);
        w.players[who].as_mut().unwrap().seat(p + dir.cross(Vec3::Y) * off, dir);
        w.cut_cameras();
        w
    }

    /// 눈에서 가슴까지 가리는 것이 있는지. 나무는 줄기만 걸리지만 잎까지 보고, 이 층에서 그리지 않는 막은 세지 않는다.
    pub(super) fn hides(w: &World, i: usize) -> Option<Vec3> {
        let chest = w.players[i].as_ref().unwrap().pos + Vec3::Y * 0.3;
        let eye = w.cameras[i].eye();
        let crowns = things().into_iter().filter(|t| matches!(t.kind, Kind::Tree | Kind::TreeB)).map(|t| Block { center: t.at + Vec3::Y * 6.2, half: Vec3::new(2.4, 3.8, 2.4), rot: Quat::from_rotation_y(t.turn), look: Look::Unseen });
        let hit = w.level.blocks.iter().filter(|b| b.solid() && b.look != Look::Barrier).cloned().chain(crowns).find(|b| b.ray(eye, chest - eye).is_some_and(|(t, _)| t < 1.0) || b.push_out(eye, 0.05).is_some());
        hit.map(|b| b.center)
    }

    /// 앞만 누르고, 둘째 방의 물과 턱 앞과 셋째 방의 그물에서 바람만 더 쓴다.
    pub(super) fn press(w: &World, i: usize) -> Input {
        let Input { stick, jump, .. } = forward(w, i);
        Input { stick, jump, ..spells(w, i) }
    }

    /// 앞만 누르고 뛰기만 해도(둘째 방에서는 바람 네 번을 더해) 어느 이정표에서든, 옆으로 비켜 서 있었어도 떨어지지 않고 너새의 무대에 닿는다. 그동안 화면은 부드럽게 돌고 몸은 가리지 않는다.
    #[test]
    fn forward_alone_reaches_the_boss() {
        std::thread::scope(|all| [(0, false), (1, false), (0, true), (1, true)].into_iter().flat_map(|who| [who; 3].into_iter().zip([0..4, 4..9, 9..14])).for_each(|((who, calm), camps)| drop(all.spawn(move || {
            for (camp, off) in camps.flat_map(|camp| [0.0, -1.5, 1.5].map(|off| (camp, off))) {
                let mut w = wake(who, camp, off, calm);
                // 2P는 첫 화면을 다 보고, 1P는 보자마자 달린다.
                while who == 1 && (w.reveal.is_some() || w.tick < 60) {
                    w.step([Input::IDLE; 2]);
                }
                let what = format!("{who} {calm} 이정표 {camp} {off}");
                let (mut all, mut hidden, mut run, mut turned, mut moved, mut wide) = (0, 0, 0, 0f32, 0f32, 0f32);
                while !up(&w) {
                    let opening = w.reveal.is_some();
                    let input = press(&w, who);
                    w.step([0, 1].map(|n| if n == who { input } else { Input::IDLE }));
                    let p = w.players[who].as_ref().unwrap();
                    assert!(p.active() && w.time() < 60 * 240, "{what} {} {}", w.tick, p.pos - AXIS);
                    if w.paused() {
                        continue;
                    }
                    let away = (p.pos - Vec3::Y * RADIUS - nearest(track(p.pos), p.pos).1).with_y(0.0).length();
                    wide = wide.max(away);
                    let (new, old) = (w.cameras[who].pose(), w.prev_cameras[who].pose());
                    // 첫 화면은 달리기 시작하면 바로 놀이의 화면으로 바뀐다.
                    if opening {
                        continue;
                    }
                    turned = turned.max((new.target - new.eye).angle_between(old.target - old.eye));
                    moved = moved.max(new.eye.distance(old.eye));
                    all += 1;
                    if let Some(at) = hides(&w, who) {
                        (hidden, run) = (hidden + 1, run + 1);
                        assert!(run <= 20, "{what} {}틱 {} 눈 {} {}에 가렸다", w.tick, p.pos - AXIS, new.eye - AXIS, at - AXIS);
                    } else {
                        run = 0;
                    }
                }
                println!("{what}: {}초, 가림 {hidden}/{all}, 돎 {turned:.3}, 눈 {moved:.2}, 벗어남 {wide:.1}", w.time() / 60);
                assert_eq!(w.falls, 0, "{what}");
                assert!(turned < 0.08 && moved < 1.5, "{what} {turned} {moved}");
                assert!(hidden * 100 <= all * 3, "{what} {hidden}/{all}");
            }
        }))));
    }

    /// 둘 다 앞만 눌러도 너새의 무대에 닿는다. 손을 놓는 것은 짝의 다리를 붙들 때뿐이다.
    #[test]
    fn two_hold_forward_but_for_the_plate() {
        for calm in [false, true] {
            let mut w = enter(&[0, 1]);
            w.calm = calm;
            while !up(&w) {
                let inputs = [0, 1].map(|i| {
                    let p = w.players[i].as_ref().unwrap();
                    let near = spot(WALK, STONE, height(STONE));
                    if i == 1 && !raised(&w, FAR) && (p.pos - near).length() < 4.0 {
                        return Bot::new(&w, i, p).walk(near);
                    }
                    let brink = i == 0 && !raised(&w, NEAR) && p.ground.is_some() && (p.pos - spot(WALK, BRIDGE[0], 7.0)).length() < 7.0;
                    if brink { Input::IDLE } else { press(&w, i) }
                });
                w.step(inputs);
                assert!(w.players.iter().flatten().all(|p| p.active()) && w.time() < 60 * 280, "{calm} {} {:?}", w.tick, w.players.each_ref().map(|p| p.as_ref().unwrap().pos - AXIS));
            }
            assert_eq!(w.falls, 0);
        }
    }

    /// 혼자서도(누구로든), 둘이서도 너새의 무대까지 간다.
    #[test]
    fn every_party_reaches_the_castle_door() {
        for players in [&[0][..], &[1], &[0, 1]] {
            let mut w = enter(players);
            while !up(&w) {
                let spots: Vec<_> = w.players.iter().flatten().map(|p| p.pos).collect();
                assert!(w.time() < 60 * 300, "{players:?} {spots:?}");
                w.step([w.bot(0), w.bot(1)]);
            }
            println!("{players:?} {}초, 떨어짐 {}", w.time() / 60, w.falls);
            assert_eq!(w.falls, 0, "{players:?}");
        }
    }

    /// 다리가 없는 큰 틈은 달려 뛰어도 건너지 못한다. 떨어져도 몇 초 안에 비계에 선다.
    #[test]
    fn nobody_leaps_the_bridge_and_whoever_falls_is_back_soon() {
        for r in [WALK - HALF + 0.2, WALK, WALK + HALF - 0.2] {
            for early in [0.0, 0.5, 1.2] {
                let mut w = enter(&[0]);
                w.party.learn(Skill::WallKick);
                // 발판을 밟지 않은 것으로 친다.
                w.level.switches.iter_mut().filter(|s| s.group == NEAR).for_each(|s| s.pos.y -= 50.0);
                w.level.switches.iter_mut().filter(|s| s.group == NEAR).for_each(|s| s.solo_pos.y -= 50.0);
                let from = BRIDGE[0] - 32.0;
                w.players[0].as_mut().unwrap().seat(spot(r, from, height(from) + RADIUS), ways(from)[0]);
                w.cut_cameras();
                let mut air = false;
                for _ in 0..60 * 5 {
                    let p = w.players[0].as_ref().unwrap();
                    let flat = p.pos - AXIS;
                    let mut a = (-flat.z).atan2(flat.x).to_degrees().rem_euclid(360.0);
                    a += if a < 180.0 { 360.0 } else { 0.0 };
                    let edge = (BRIDGE[0] - a).to_radians() * r;
                    air |= edge < 0.4 + early;
                    // 틈에 들어서면 가장 가까운 건너편으로 곧게 난다.
                    let to = if air { spot(WALK - HALF, BRIDGE[1] + 6.0, 0.0) } else { spot(r, a + 8.0, 0.0) };
                    let input = Input { jump: air, ..Bot::new(&w, 0, p).walk(to) };
                    assert!(!(p.ground.is_some() && a > BRIDGE[1] - 2.0), "{r} {early}: 건너뛰었다 {}", p.pos);
                    if air && !p.active() {
                        break;
                    }
                    w.step([input, Input::IDLE]);
                }
                assert!(air && !w.players[0].as_ref().unwrap().active(), "{r}");
                (0..120).for_each(|_| w.step([Input::IDLE; 2]));
                let p = w.players[0].as_ref().unwrap();
                assert!(p.active() && p.ground.is_some() && p.pos.y > 6.5, "{r} {early} {}", p.pos);
            }
        }
    }

    /// 짝이 발판을 떠나 다리가 내려앉으면, 실려 내려가던 사람도 땅에 남지 않고 비계로 돌아온다.
    #[test]
    fn a_sinking_bridge_gives_its_rider_back() {
        let mut w = enter(&[0, 1]);
        let near = |w: &mut World, tick| w.level.switches.iter_mut().filter(|s| s.group == NEAR).for_each(|s| s.on_until = tick);
        near(&mut w, 200);
        for i in 0..2 {
            w.players[i].as_mut().unwrap().seat(spot(WALK, 345.0, height(345.0) + RADIUS), Vec3::X);
        }
        (0..60).for_each(|_| w.step([Input::IDLE; 2]));
        w.players[0].as_mut().unwrap().pos = spot(WALK, 385.0, height(385.0) + RADIUS);
        (0..400).for_each(|_| w.step([Input::IDLE; 2]));
        let p = w.players[0].as_ref().unwrap();
        assert!(p.active() && p.pos.y > 7.0, "{}", p.pos);
    }

    /// 한 사람이 먼저 오르면, 벽을 차지 않는 짝도 두레박을 타고 두 벽을 모두 오른다.
    #[test]
    fn the_rope_brings_the_other_one_up() {
        for (n, (bottom, high, _)) in hoists().into_iter().enumerate() {
            let mut w = enter(&[0]);
            w.level.switches.iter_mut().filter(|s| s.group == ROPES[n]).for_each(|s| s.on_until = u32::MAX);
            (0..20).for_each(|_| w.step([Input::IDLE; 2]));
            w.players[0].as_mut().unwrap().seat(bottom + Vec3::Y * 1.0, Vec3::X);
            let mut top = f32::MIN;
            for _ in 0..60 * 9 {
                w.step([Input::IDLE; 2]);
                assert!(w.players[0].as_ref().unwrap().active());
                top = top.max(w.players[0].as_ref().unwrap().pos.y - RADIUS);
            }
            assert!(top > high - 0.1, "{n} {top}");
        }
    }

    /// 건너간 사람이 줄을 끊으면, 돌판에 섰던 사람이 떠나도 다리는 걸린 채로 남는다.
    #[test]
    fn the_falling_stone_frees_the_holder() {
        let mut w = enter(&[0, 1]);
        w.players[0].as_mut().unwrap().seat(spot(WALK, STONE, height(STONE) + RADIUS), Vec3::X);
        (0..60).for_each(|_| w.step([Input::IDLE; 2]));
        assert!(raised(&w, NEAR) && !raised(&w, FAR));
        w.players[1].as_mut().unwrap().seat(spot(WALK, 420.0, height(420.0) + RADIUS), Vec3::X);
        (0..60).for_each(|_| w.step([Input::IDLE; 2]));
        w.players[0].as_mut().unwrap().seat(spot(WALK, 305.0, EAVE + RADIUS), Vec3::X);
        for _ in 0..600 {
            w.step([Input::IDLE; 2]);
            assert!(raised(&w, NEAR));
        }
        assert!(raised(&w, FAR));
    }

    /// 도개교는 두 사람의 무게로만 넘어가고(짝이 쉬면 혼자 지난다), 넘어간 뒤에는 서 있지 않아도 남는다. 둘 다 건너야 다음 방으로 가고, 그 길은 한 번만 열린다.
    #[test]
    fn one_alone_cannot_drop_the_drawbridge() {
        let mut w = enter(&[0, 1]);
        let ([_, tower], g) = (walls(), ways(END)[0]);
        let seat = |w: &mut World, i: usize, along: f32| w.players[i].as_mut().unwrap().seat((tower + g * along).with_y(BELFRY + RADIUS), g);
        for along in [TOWER, 7.4] {
            seat(&mut w, 0, along);
            for _ in 0..300 {
                w.step([Input::IDLE; 2]);
                [0, 1].into_iter().for_each(|i| w.stays(i));
                assert!(w.level.gates.iter().filter(|x| x.group == SPAN).all(|x| x.t == 0.0));
            }
        }
        seat(&mut w, 1, TOWER);
        (0..60).for_each(|_| w.step([Input::IDLE; 2]));
        assert!(raised(&w, SPAN));
        seat(&mut w, 0, 16.0);
        (0..300).for_each(|_| { w.step([Input::IDLE; 2]); [0, 1].into_iter().for_each(|i| w.stays(i)); });
        assert!(raised(&w, SPAN) && w.room() == Some(0) && w.fade.is_none());
        seat(&mut w, 1, 16.0);
        let mut fades = 0;
        for _ in 0..400 {
            let before = w.fade.is_some();
            w.step([Input::IDLE; 2]);
            fades += u32::from(w.fade.is_some() && !before);
        }
        assert!(w.room() == Some(1) && fades == 1 && w.finished.is_none());
        assert!(w.players.iter().flatten().all(|p| p.active() && p.ground.is_some() && p.facing.z > 0.99));
    }

    /// 도개교 앞에 먼저 가 있던 사람 곁에서 함께하기 시작해도, 앞만 누르면 다리가 넘어간다. 앞의 돌판은 둘 다 이미 지나쳤다.
    #[test]
    fn a_partner_may_join_at_the_drawbridge() {
        for first in [0, 1] {
            let mut w = enter(&[first]);
            w.party.learn(Skill::WallKick);
            let ([_, tower], g) = (walls(), ways(END)[0]);
            w.players[first].as_mut().unwrap().seat((tower + g * 8.4).with_y(BELFRY + RADIUS), g);
            w.cut_cameras();
            (0..30).for_each(|_| w.step([Input::IDLE; 2]));
            w.join(1 - first);
            (0..60 * 10).for_each(|_| w.step([Input { stick: Vec2::Y, ..Input::IDLE }; 2]));
            assert!(raised(&w, SPAN), "{first}");
        }
    }

    /// 두레박은 바퀴를 돌릴 때까지 밑에 매달려 있다.
    #[test]
    fn a_bucket_waits_for_its_crank() {
        let mut w = enter(&[0]);
        let top = |w: &World, n: usize| { let b = &w.level.blocks[w.level.floor.as_ref().unwrap().movers[n].block]; b.center.y + b.half.y };
        let low = [0, 1].map(|n| top(&w, n));
        (0..600).for_each(|_| w.step([Input::IDLE; 2]));
        assert!([0, 1].iter().all(|&n| (top(&w, n) - low[n]).abs() < 0.02));
        w.level.switches.iter_mut().filter(|s| ROPES.contains(&s.group)).for_each(|s| s.on_until = u32::MAX);
        let mut high = low;
        for _ in 0..600 {
            w.step([Input::IDLE; 2]);
            high = [0, 1].map(|n| high[n].max(top(&w, n)));
        }
        assert!(high[0] > EAVE - 0.1 && high[1] > BELFRY - 0.1, "{high:?}");
    }

    /// 이음매에 걸리지 않게 이웃한 널의 윗면이 거의 같다. 바깥 모서리에도 틈이 없고, 밑의 지붕이 널 위로 솟지 않는다.
    #[test]
    fn the_scaffold_has_no_lips_or_holes() {
        let w = enter(&[0]);
        for n in 0..=(END - START - 1.0) as usize * 4 {
            let a = START + 0.5 + n as f32 / 4.0;
            if GAPS.iter().any(|g| (g[0] - 0.8..g[1] + 0.8).contains(&a)) {
                continue;
            }
            for off in [-HALF + 0.2, 0.0, HALF - 0.2] {
                let at = spot(WALK + off, a, height(a) + 0.5);
                let dist = w.level.ground_below(at).map(|g| g.dist);
                assert!(dist.is_some_and(|d| (d - 0.5).abs() < 0.12), "{a} {off} {dist:?}");
            }
        }
    }

    /// 선 것들이 길을 막지 않고 서로 겹치지 않는다.
    #[test]
    fn the_road_is_clear_of_things() {
        let w = enter(&[0]);
        let [gate, _] = walls();
        for pair in ROAD.windows(2).filter(|p| p.iter().all(|p| p.y == 0.0 && p.distance(gate) > 1.0)) {
            for at in (0..4).map(|k| pair[0].lerp(pair[1], k as f32 / 4.0) + Vec3::Y * 1.0) {
                let hit = w.level.blocks.iter().find(|b| b.solid() && b.push_out(at, 0.9).is_some_and(|(n, _)| n.y.abs() < 0.9));
                assert!(hit.is_none(), "{} {hit:?}", at - AXIS);
            }
        }
        let stood = |t: &Thing| {
            let turn = Quat::from_rotation_y(t.turn);
            let (at, half, rot) = t.kind.boxes()[0];
            Block { center: t.at + turn * at, half, rot: turn * rot, look: Look::Stage }
        };
        let all = things();
        for (n, a) in all.iter().enumerate() {
            for b in &all[n + 1..] {
                let (one, two) = (stood(a), stood(b));
                let corners = |b: &Block| [[-1.0, -1.0], [1.0, -1.0], [-1.0, 1.0], [1.0, 1.0], [0.0, 0.0]].map(|[x, z]| b.center + b.rot * (b.half * Vec3::new(x, 0.0, z)));
                let inside = |b: &Block, at: Vec3| { let p = (b.rot.inverse() * (at - b.center)).abs(); p.x < b.half.x - 0.05 && p.z < b.half.z - 0.05 };
                assert!(!corners(&one).iter().any(|p| inside(&two, *p)) && !corners(&two).iter().any(|p| inside(&one, *p)), "{a:?} {b:?}");
            }
            for [foot, _] in posts() {
                assert!(stood(a).push_out(foot + Vec3::Y * 0.2, 0.12).is_none(), "장대 {foot} {a:?}");
            }
        }
    }

    /// 첫 화면은 아무것도 뚫지 않고 내려와 놀이의 화면에서 끝난다.
    #[test]
    fn the_opening_glides_through_open_air() {
        let mut w = enter(&[0]);
        let clear = |w: &World, at: Vec3| w.level.blocks.iter().all(|b| b.push_out(at, 0.4).is_none());
        let mut shown = 0;
        while w.tick < 400 {
            w.step([Input::IDLE; 2]);
            let (new, old) = (w.cameras[0].pose(), w.prev_cameras[0].pose());
            assert!(clear(&w, new.eye), "{} {}", w.tick, new.eye - AXIS);
            assert!((new.target - new.eye).angle_between(old.target - old.eye) < 0.08 && new.eye.distance(old.eye) < 0.5, "{}", w.tick);
            shown = w.tick;
        }
        assert!(shown > 300 && w.cameras[0].eye().distance(w.players[0].as_ref().unwrap().pos) < 12.0);
    }

    /// 배치와 앞만 누르고 간 화면을 적는다. `LAYOUT=파일 cargo test --release -p sim roof::tests::layout -- --ignored`
    #[test]
    #[ignore = "재는 것이라 확인하지 않는다"]
    fn layout() {
        let mut w = enter(&[0]);
        let mut out = String::new();
        let list = |v: Vec3| format!("[{:.3},{:.3},{:.3}]", v.x, v.y, v.z);
        for t in things() {
            out += &format!("thing {:?} {} {:.4}\n", t.kind, list(t.at), t.turn);
        }
        for [a, b] in posts() {
            out += &format!("post {} {}\n", list(a), list(b));
        }
        for p in ROAD.iter() {
            out += &format!("road {}\n", list(*p));
        }
        while !up(&w) {
            for b in w.level.blocks.iter().filter(|_| w.tick == 400) {
                out += &format!("block {:?} {} {} [{:.4},{:.4},{:.4},{:.4}]\n", b.look, list(b.center), list(b.half), b.rot.x, b.rot.y, b.rot.z, b.rot.w).replace("Gate(1)", "Row").replace("Gate(2)", "Row");
            }
            let input = if w.tick < 300 { Input::IDLE } else { forward(&w, 0) };
            w.step([input, Input::IDLE]);
            let (pose, p) = (w.cameras[0].pose(), w.players[0].as_ref().unwrap().pos);
            out += &format!("pose {} {} {} {:.1} {}\n", w.tick, list(pose.eye), list(pose.target), pose.lens, list(p));
        }
        std::fs::write(std::env::var("LAYOUT").unwrap(), out).unwrap();
    }

    /// 앞의 다섯 방의 모든 이정표에서 다시 시작해도 너새의 무대까지 간다. 무대의 이정표는 `garden::nest`가 시험한다.
    #[test]
    fn every_camp_leads_on() {
        for camp in 0..Level::of(Place::Roof).floor_mut().camps.len() - 1 {
            let mut w = wake(0, camp, 0.0, false);
            while !up(&w) {
                assert!(w.time() < 60 * 300, "{camp} {:?}", w.players[0].as_ref().map(|p| p.pos));
                w.step([w.bot(0), Input::IDLE]);
            }
        }
    }

    /// 어느 이정표에서든 짝이 어떻게 쉬어도 너새의 무대까지 간다. 쉬다 돌아온 짝도 갈라진 채로 막히지 않는다.
    #[test]
    fn an_idle_partner_stops_no_room() {
        use crate::belfry::tests::{DOZES, doze};
        std::thread::scope(|all| (0..3).for_each(|part| drop(all.spawn(move || {
            let camps = Level::of(Place::Roof).floor_mut().camps.len() - 1;
            for (n, (camp, idle, kind)) in (0..camps).flat_map(|c| [0, 1].into_iter().flat_map(move |i| (0..DOZES).map(move |k| (c, i, k)))).enumerate() {
                if n % 3 != part {
                    continue;
                }
                let mut w = wake(0, camp, 0.0, false);
                w.join(1);
                let (mut room, mut since) = (w.room(), w.tick);
                while !up(&w) {
                    w.step([0, 1].map(|i| if i == idle { doze(&w, i, kind) } else { w.bot(i) }));
                    if w.room() != room {
                        (room, since) = (w.room(), w.tick);
                    }
                    assert!(w.tick - since < 60 * 90, "{camp} {idle} {kind} {room:?} {:?}", w.players.iter().flatten().map(|p| p.pos).collect::<Vec<_>>());
                }
            }
        }))));
    }
}
