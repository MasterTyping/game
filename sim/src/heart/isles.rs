//! 원소 도둑의 무대: 공주님이 갇힌 구슬을 둘러싼 네 섬. 자리는 구슬의 밑부터 잰다.
//!
//! 도둑이 모습을 바꿀 때마다 딛고 있던 섬이 무너지고 다음 섬으로 다리가 놓인다.
//! 도는 바람 섬 → 바닥이 달아오르는 불 섬 → 폭포로 떠미는 물 섬 → 구슬을 두른 고리.

use std::ops::Range;

use glam::{Quat, Vec2, Vec3};

use super::layout::ARENA;
use crate::arena::{Field, Shape};
use crate::boss::Boss;
use crate::camera::{Shot, View, Way};
use crate::castle::Wind;
use crate::level::{Level, Look};

pub const WIDE: f32 = 96.0;
/// 구슬의 밑. 모든 자리의 가운데다.
pub const CENTER: Vec3 = Vec3::new(ARENA + 48.0, 0.0, 0.0);

/// 들어서는 섬의 가운데와 반쪽.
pub const SHORE: [Vec3; 2] = [Vec3::new(-41.5, 0.0, -1.0), Vec3::new(5.0, 0.0, 5.5)];
/// 바람 섬: 가운데, 반지름, 바람기둥이 솟는 구멍. 섬이 초당 이만큼(라디안) 돈다.
pub const WIND: Vec3 = Vec3::new(-29.0, 0.0, -24.0);
pub const WIND_ROUND: [f32; 2] = [15.0, 4.0];
pub const WIND_TURN: f32 = 0.09;
/// 불 섬의 가운데와 반쪽, 달아오르는 바닥 한 칸의 반쪽.
pub const FIRE: Vec3 = Vec3::new(31.0, 0.0, -23.0);
pub const FIRE_HALF: f32 = 14.0;
pub const TILE: f32 = 3.5;
/// 물 섬의 가운데와 반쪽, 물살의 빠르기, 물살을 막는 바위.
pub const WATER: Vec3 = Vec3::new(9.0, 0.0, 32.0);
pub const WATER_HALF: Vec2 = Vec2::new(22.0, 9.0);
pub const CURRENT: f32 = 2.4;
pub const ROCKS: [Vec3; 3] = [Vec3::new(-9.0, 0.0, 3.0), Vec3::new(1.0, 0.0, -4.0), Vec3::new(11.0, 0.0, 3.5)];
/// 고리의 바깥과 안쪽 반지름, 그 위에 선 돌기둥의 거리와 굵기.
pub const RING: [f32; 2] = [17.0, 6.0];
pub const MENHIR: [f32; 2] = [13.5, 1.1];
/// 나가는 문이 선 단의 가운데와 반쪽.
pub const GATE: [Vec3; 2] = [Vec3::new(20.5, 0.0, 0.0), Vec3::new(4.0, 0.0, 4.0)];
/// 이긴 뒤의 단계.
pub(crate) const PEACE: u32 = 10;

/// 다리: 두 귀퉁이의 x와 z, 있는 단계.
pub const BRIDGES: [([f32; 2], [f32; 2], Range<u32>); 6] = [
    ([-44.5, -39.5], [-13.5, -6.0], 0..3),
    ([-17.0, 17.5], [-27.0, -21.0], 3..4),
    ([24.0, 30.0], [-9.5, 23.5], 6..7),
    ([-3.0, 3.0], [16.0, 23.5], 8..9),
    ([-37.0, -16.0], [-2.5, 2.5], PEACE..PEACE + 1),
    ([15.0, 17.0], [-4.0, 4.0], 8..PEACE + 1),
];

/// 고리에 선 돌기둥들.
pub fn menhirs() -> impl Iterator<Item = Vec3> {
    (0..4).map(|n| Quat::from_rotation_y((n as f32 + 0.5) * std::f32::consts::FRAC_PI_2) * Vec3::X * MENHIR[0])
}

pub(crate) const EXIT: f32 = CENTER.x + 20.0;
/// 들어오는 문.
pub(super) const DOOR: Vec3 = Vec3::new(ARENA + 2.6, 0.0, 2.0);

/// `c`는 구슬의 밑이고, 지키는 이는 놓은 층의 보스다. `hover`는 그가 떠 있는 높이다.
pub(crate) fn build(l: &mut Level, c: Vec3, hover: f32) {
    let v = Vec3::new;
    let down = Vec3::NEG_Y * 60.0;
    let ground = |l: &mut Level, mid: Vec3, half: Vec3| l.wall(c + mid - half - Vec3::Y * 2.0, c + mid + half, Look::Stage);
    ground(l, SHORE[0], SHORE[1]);
    let wind = l.disc(c + WIND, WIND_ROUND[0], WIND_ROUND[1], 2.0);
    // 열여섯 조각이 둘씩 차례로 떨어진다.
    for (n, part) in wind.chunks(2).enumerate() {
        l.piece(part, 0..3, down, WIND_TURN, 170 + n as u32 * 12);
        l.stage_mut().pieces[n].hub = Some(c + WIND);
    }
    let fire = ground(l, FIRE, v(FIRE_HALF, 0.0, FIRE_HALF));
    let water = ground(l, WATER, v(WATER_HALF.x, 0.0, WATER_HALF.y));
    let mut hot = vec![fire];
    let (far, low) = (FIRE_HALF, 0.8);
    // 불 섬의 낮은 담. 다리가 닿는 곳만 비어 있다.
    for (from, to) in [
        (v(-far, 0.0, -far), v(far, low, -far + 0.7)),
        (v(far - 0.7, 0.0, -far), v(far, low, far)),
        (v(-far, 0.0, -far), v(-far + 0.7, low, -4.5)),
        (v(-far, 0.0, 2.5), v(-far + 0.7, low, far)),
        (v(-far, 0.0, far - 0.7), v(-7.5, low, far)),
        (v(-0.5, 0.0, far - 0.7), v(far, low, far)),
    ] {
        hot.push(l.wall(c + FIRE + from, c + FIRE + to, Look::Unseen));
    }
    l.piece(&hot, 0..6, down, 0.0, 200);
    let mut wet = vec![water];
    for rock in ROCKS {
        wet.extend(l.disc(c + WATER + rock + Vec3::Y * 3.0, 1.3, 0.0, 3.0));
        l.stage_mut().posts.push((c + WATER + rock, 1.3));
    }
    l.piece(&wet, 0..8, down, 0.0, 120);
    // 고리는 네 쪽으로 갈라져 바깥에서 날아와 맞물린다.
    let ring = l.disc(c, RING[0], RING[1], 2.0);
    let stones: Vec<Vec<usize>> = menhirs().map(|at| {
        l.stage_mut().posts.push((c + at, MENHIR[1]));
        l.disc(c + at + Vec3::Y * 3.4, MENHIR[1], 0.0, 3.4)
    }).collect();
    for (n, stone) in stones.into_iter().enumerate() {
        let part: Vec<usize> = (0..4).map(|k| ring[n * 4 + k]).chain(stone).collect();
        let away = Quat::from_rotation_y((n as f32 + 0.4) * std::f32::consts::FRAC_PI_2) * Vec3::X * 26.0 + Vec3::Y * 16.0;
        l.piece(&part, 8..PEACE + 1, away, 0.0, 0);
    }
    for ([west, east], [north, south], phases) in BRIDGES {
        let deck = l.wall(c + v(west, -1.0, north), c + v(east, 0.0, south), Look::Stage);
        // 놓일 때는 밑에서 올라오고, 다 건너면 곧 무너진다.
        l.piece(&[deck], phases.clone(), Vec3::NEG_Y * 40.0, 0.0, if phases.start == 0 { 60 } else { 0 });
    }
    let gate = ground(l, GATE[0], GATE[1]);
    l.piece(&[gate], 8..PEACE + 1, Vec3::NEG_Y * 40.0, 0.0, 0);

    for phases in [0..3, PEACE..PEACE + 1] {
        l.plot(c + SHORE[0], Shape::Box(Vec2::new(SHORE[1].x, SHORE[1].z)), phases);
    }
    l.plot(c + GATE[0], Shape::Box(Vec2::new(GATE[1].x, GATE[1].z)), 8..PEACE + 1);
    let field = |phases, mid: Vec3, shape, view, paths: Vec<Vec<Vec3>>| Field { phases, mid: c + mid, turn: 0.0, shape, flow: Vec3::ZERO, view, paths: paths.into_iter().map(|p| p.into_iter().map(|at| c + at).collect()).collect() };
    l.field(field(0..3, WIND, Shape::Round { radius: WIND_ROUND[0], hole: WIND_ROUND[1] }, None, vec![vec![v(-41.0, 0.0, -1.0), v(-42.0, 0.0, -6.0), v(-41.5, 0.0, -17.0)]]));
    // 어느 칸이 달아오르는지 내려다본다.
    let above = Shot { back: 15.0, up: 15.0, ahead: 3.0, aim: 0.0, lens: 60.0, solid: false };
    l.field(field(3..6, FIRE, Shape::Box(Vec2::splat(FIRE_HALF)), Some(View::Chase { way: Way::Line(Vec3::NEG_Z), shot: above }), vec![vec![v(-17.0, 0.0, -24.0), v(20.0, 0.0, -24.0)]]));
    // 물살을 거슬러 본다. 폭포는 등 뒤에 있다.
    let up = Shot { back: 13.0, up: 6.5, ahead: 7.0, aim: 1.0, lens: 64.0, solid: false };
    let river = field(6..8, WATER, Shape::Box(WATER_HALF), Some(View::Chase { way: Way::Line(Vec3::X), shot: up }), vec![vec![v(27.0, 0.0, -13.0), v(27.0, 0.0, 28.0)]]);
    l.field(Field { flow: Vec3::NEG_X * CURRENT, ..river });
    l.field(field(8..PEACE, Vec3::ZERO, Shape::Round { radius: RING[0], hole: RING[1] }, None, vec![vec![v(0.0, 0.0, 27.0), v(0.0, 0.0, 12.0)]]));
    let arc = |side: f32| {
        let turn = (0..=6).map(|n| Quat::from_rotation_y(side * (1.0 - n as f32 / 6.0) * std::f32::consts::PI) * Vec3::X * 11.0);
        [v(-41.0, 0.0, 0.0)].into_iter().chain(turn).chain([v(18.0, 0.0, 0.0)]).collect()
    };
    l.field(field(PEACE..PEACE + 1, v(21.5, 0.0, 0.0), Shape::Box(Vec2::new(2.4, 3.5)), None, vec![arc(1.0), arc(-1.0)]));

    l.floor_mut().winds.push(Wind { pos: c + WIND, radius: 3.2, height: 5.0, group: None, on: true, anyone: true });
    l.net([c.x - 48.0, c.x - 48.0 + WIDE], [-46.0, 46.0], -3.9);
    for at in [SHORE[0] + v(-3.0, 0.8, -4.0), WIND + v(0.0, 0.8, -11.0), FIRE + v(9.0, 0.8, 9.0), WATER + v(-18.0, 0.8, -5.0)] {
        l.add_fruit(c + at, true);
    }
    let floor = l.floor_mut();
    floor.camps.push(c + SHORE[0] + v(-2.5, 0.0, 2.0));
    floor.boss = Some(Boss::new(floor.place, c + WIND + Vec3::Y * hover, 1.5, 3700.0));
    (floor.stage.hover, floor.stage.rest, floor.stage.center) = (hover, PEACE, Some(c + WIND));
    floor.stage.gate = Some(c + GATE[0] + v(1.5, 0.0, 0.0));
    // 들어서면 구슬을 둘러싼 섬들이 모두 보인다.
    let room = floor.room(c);
    floor.reveals.push((room, View::fixed(c + v(-66.0, 38.0, 44.0), c + v(4.0, -2.0, 0.0))));
}
