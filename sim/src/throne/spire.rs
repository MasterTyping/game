//! 아리 공주의 무대: 뜰에서 시작해 첨탑을 한 바퀴 돌아 구름 위의 왕관 지붕까지 올라간다. 자리는 첨탑의 밑부터 잰다.
//!
//! 뜰 → 서쪽 단 → 북쪽 단 → 동쪽 단 → 왕관 지붕 → 지붕 둘레로 펼쳐진 무지개. 다음 자리로 갈 때마다 무지개 비탈이 놓이고,
//! 다 오르면 뒤의 비탈은 사라진다.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};
use std::ops::Range;

use glam::{Quat, Vec2, Vec3};

use super::ARENA;
use crate::arena::{Field, Shape};
use crate::boss::Boss;
use crate::camera::{Shot, View, Way};
use crate::castle::Place;
use crate::level::{Block, Level, Look};
use crate::{Player, World};

pub const WIDE: f32 = 64.0;
/// 첨탑의 축.
pub const CENTER: Vec3 = Vec3::new(ARENA + 32.0, 0.0, -10.0);
pub const SPIRE: f32 = 11.5;
/// 뜰의 가운데와 반지름, 들어서는 단의 가운데와 반쪽.
pub const COURT: Vec3 = Vec3::new(0.0, 0.0, 46.0);
pub const COURT_ROUND: f32 = 20.0;
pub const PORCH: [Vec3; 2] = [Vec3::new(-26.0, 0.0, 46.0), Vec3::new(4.0, 0.0, 4.0)];
/// 첨탑을 도는 세 단의 가운데와, 긴 쪽이 향하는 각도. 반쪽은 모두 같다.
pub const LANDINGS: [(Vec3, f32); 3] = [(Vec3::new(-20.0, 6.0, 0.0), FRAC_PI_2), (Vec3::new(0.0, 12.0, -28.0), 0.0), (Vec3::new(20.0, 18.0, 0.0), FRAC_PI_2)];
pub const LANDING: Vec2 = Vec2::new(11.0, 7.0);
/// 왕관 지붕의 높이와 반지름, 뾰족한 끝의 거리와 굵기, 그 바깥으로 펼쳐지는 무지개의 반지름.
pub const ROOF: f32 = 26.0;
pub const CROWN: f32 = 17.0;
pub const POINT: [f32; 2] = [15.0, 1.0];
pub const BOW: f32 = 25.0;

/// 비탈: 밑과 위의 가운데, 있는 단계. 폭은 모두 같다. 위 끝은 닿는 자리의 모서리와 나란히 맞물려야 걸어서 오른다.
pub const RAMPS: [(Vec3, Vec3, Range<u32>); 5] = [
    (Vec3::new(-16.0, 0.0, 36.0), Vec3::new(-16.0, 6.0, 11.0), 3..4),
    (Vec3::new(-20.0, 6.0, -10.8), Vec3::new(-20.0, 12.0, -25.5), 4..5),
    (Vec3::new(20.0, 12.0, -26.0), Vec3::new(20.0, 18.0, -11.0), 5..6),
    (Vec3::new(20.0, 18.0, 10.8), Vec3::new(20.0, 22.0, 21.6), 6..8),
    (Vec3::new(17.4, 22.0, 24.5), Vec3::new(5.6, ROOF, 24.5), 6..8),
];
pub const RAMP: f32 = 5.6;
/// 비탈과 비탈을 잇는 평평한 자리: 윗면의 가운데, 반쪽, 있는 단계.
pub const PADS: [(Vec3, Vec2, Range<u32>); 4] = [
    (Vec3::new(-16.9, 12.0, -28.5), Vec2::new(6.2, 3.0), 4..5),
    (Vec3::new(16.9, 12.0, -28.5), Vec2::new(6.2, 3.0), 5..6),
    (Vec3::new(20.2, 22.0, 24.6), Vec2::new(3.0, 3.0), 6..8),
    (Vec3::new(1.4, ROOF, 21.6), Vec2::new(4.2, 6.0), 6..8),
];

/// 왕관의 뾰족한 끝들.
pub fn points() -> impl Iterator<Item = Vec3> {
    (0..8).map(|n| Quat::from_rotation_y((n as f32 + 0.5) * FRAC_PI_4) * Vec3::X * POINT[0] + Vec3::Y * ROOF)
}

/// `RAMPS`의 비탈 하나가 차지하는 상자.
pub fn ramp(from: Vec3, to: Vec3) -> Block {
    let line = to - from;
    let rot = Quat::from_rotation_y((-line.x).atan2(-line.z)) * Quat::from_rotation_x((line.y / line.with_y(0.0).length()).atan());
    Block { center: from.midpoint(to) - rot * Vec3::Y * 0.5, half: Vec3::new(RAMP / 2.0, 0.5, line.length() / 2.0), rot, look: Look::Stage }
}

/// 나가는 문의 x와 들어서는 문. 첨탑의 밑에서 잰다.
pub(crate) const OUT: f32 = 20.0;
pub(crate) const GATE: Vec3 = Vec3::new(PORCH[0].x, 0.0, PORCH[0].z - 2.6);
pub(super) const EXIT: f32 = CENTER.x + OUT;
pub(super) const DOOR: Vec3 = Vec3::new(CENTER.x + GATE.x, 0.0, CENTER.z + GATE.z);

/// 첨탑의 밑이 `c`인 무대. 왕관의 뾰족한 끝은 옥좌에만 있다.
pub(crate) fn build(l: &mut Level, c: Vec3, place: Place, room: usize) {
    let v = Vec3::new;
    let ground = |l: &mut Level, mid: Vec3, half: Vec3| l.wall(c + mid - half - Vec3::Y, c + mid + half, Look::Stage);
    ground(l, PORCH[0], PORCH[1]);
    ground(l, v(-20.8, 0.0, PORCH[0].z), v(1.4, 0.0, 2.5));
    l.disc(c + COURT, COURT_ROUND, 0.0, 2.0);
    l.disc(c + Vec3::Y * (ROOF - 3.0), SPIRE, 0.0, ROOF);
    for (mid, turn) in LANDINGS {
        let half = if turn == 0.0 { LANDING } else { Vec2::new(LANDING.y, LANDING.x) };
        ground(l, mid, v(half.x, 0.0, half.y));
    }
    l.disc(c + Vec3::Y * ROOF, CROWN, 0.0, 3.0);
    for at in points().filter(|_| place == Place::Throne) {
        l.disc(c + at + Vec3::Y * 4.0, POINT[1], 0.0, 4.0);
        l.stage_mut().posts.push((c + at, POINT[1]));
    }
    // 무지개가 지붕 밑에서 꽃잎처럼 펼쳐져 나온다.
    let bow = l.disc(c + Vec3::Y * ROOF, BOW, CROWN - 0.6, 1.2);
    for (n, part) in bow.chunks(2).enumerate() {
        let away = Quat::from_rotation_y((n as f32 * 2.0 + 0.5) * FRAC_PI_4 / 2.0) * Vec3::NEG_X * 9.0 - Vec3::Y * 9.0;
        l.piece(part, 8..u32::MAX, away, 0.0, n as u32 * 8);
    }
    let down = Vec3::NEG_Y * 30.0;
    for (from, to, phases) in RAMPS {
        l.blocks.push(ramp(c + from, c + to));
        let n = l.blocks.len() - 1;
        l.piece(&[n], phases, down, 0.0, 0);
    }
    for (mid, half, phases) in PADS {
        let n = ground(l, mid, v(half.x, 0.0, half.y));
        l.piece(&[n], phases, down, 0.0, 0);
    }

    // 단마다 바깥에 서서 첨탑을 본다. 한 단 오를 때마다 화면이 90도씩 돌아 지붕에서 한 바퀴를 다 돈다.
    let outside = Shot { back: 13.5, up: 6.5, ahead: 5.0, aim: 2.4, lens: 62.0, solid: false };
    // 지붕에서는 하늘에 뜬 옥좌를 보고 높이 내려다본다.
    let crown = Shot { back: 14.0, up: 10.0, ahead: 6.0, aim: 0.5, lens: 64.0, solid: false };
    let toward = |dir, shot| Some(View::Chase { way: Way::Line(dir), shot });
    let round = |radius| Shape::Round { radius, hole: 0.0 };
    let side = Shape::Box(LANDING);
    let path = |points: &[Vec3]| vec![points.iter().map(|&p| c + p).collect()];
    let climb = |n: usize| [RAMPS[n].0, RAMPS[n].1];
    let field = |phases, mid: Vec3, turn, shape, view, paths| Field { phases, mid: c + mid, turn, shape, flow: Vec3::ZERO, view, paths };
    let [west, north, east] = LANDINGS;
    l.field(field(0..3, COURT, 0.0, round(COURT_ROUND), None, path(&[PORCH[0], v(-16.0, 0.0, 46.0)])));
    l.field(field(3..4, west.0, west.1, side, toward(Vec3::X, outside), path(&climb(0))));
    l.field(field(4..5, north.0, north.1, side, toward(Vec3::Z, outside), path(&[RAMPS[1].0, RAMPS[1].1, v(-19.0, 12.0, -28.5), v(-9.0, 12.0, -28.5)])));
    l.field(field(5..6, east.0, east.1, side, toward(Vec3::NEG_X, outside), path(&[v(9.0, 12.0, -28.5), v(19.0, 12.0, -28.5), RAMPS[2].0, RAMPS[2].1])));
    l.field(field(6..8, Vec3::Y * ROOF, 0.0, round(CROWN), toward(Vec3::NEG_Z, crown), path(&[RAMPS[3].0, RAMPS[3].1, v(20.0, 22.0, 24.5), RAMPS[4].0, RAMPS[4].1, v(1.5, ROOF, 24.0), v(1.5, ROOF, 12.0)])));
    l.field(field(8..u32::MAX, Vec3::Y * ROOF, 0.0, round(BOW), None, vec![]));
    l.plot(c + PORCH[0], Shape::Box(Vec2::new(PORCH[1].x, PORCH[1].z)), 0..3);

    let across = [c.x - 32.0, c.x - 32.0 + WIDE];
    // 단마다 바로 밑에서 받는다. 떨어져도 오르던 높이를 잃지 않는다.
    for top in [0.0, LANDINGS[0].0.y, LANDINGS[1].0.y, LANDINGS[2].0.y, ROOF] {
        l.net(across, [c.z - 48.0, c.z + 80.0], top - 3.9);
    }
    for at in [COURT + v(8.0, 0.8, 14.0), west.0 + v(-5.0, 0.8, 9.0), north.0 + v(9.0, 0.8, -5.0), east.0 + v(5.0, 0.8, -9.0), v(-12.0, ROOF + 0.8, 0.0)] {
        l.add_fruit(c + at, true);
    }
    let floor = l.floor_mut();
    floor.boss = Some(Boss::new(place, c + COURT + Vec3::Y * 1.7, 1.3, 4300.0));
    (floor.stage.hover, floor.stage.rest, floor.stage.center) = (1.7, 9, Some(c + COURT));
    floor.stage.gate = Some(c + v(22.0, ROOF, 0.0));
    // 들어서면 방의 안쪽에서 뜰과 첨탑과 둥근 벽을 올려다본다.
    floor.reveals.push((room, View::fixed(c + v(-30.0, 6.0, 74.0), c + v(0.0, 20.0, 0.0))));
}

/// 마지막 문은 모두가 그 앞에 이만큼(틱) 가만히 서야 열린다. 발소리를 듣던 성이 마지막으로 고요를 듣는다.
pub const HUSH: u32 = 120;

pub(super) fn step(w: &mut World) {
    let end = w.level.length() - 2.0;
    let floor = w.level.floor.as_ref().expect("옥좌다");
    let beaten = floor.boss.as_ref().is_some_and(|b| b.hp <= 0.0);
    let won = beaten && floor.signed;
    // 떠밀리거나 미끄러지는 동안은 서 있는 것이 아니다.
    let rests = |p: &Player| p.active() && w.level.progress(p.pos) >= end && p.ground.is_some() && p.vel.with_y(0.0).length() < 0.5;
    let still = won && w.players.iter().flatten().all(rests) && w.players.iter().flatten().next().is_some();
    if beaten && !std::mem::replace(&mut w.level.floor_mut().throne.leaving, true) {
        // 싸우던 화면은 무대의 끝에 선 사람을 문의 뒤에서 본다. 이기고 나면 지붕 어디서든 나가는 문을 마주 본다. 문까지 걷는 동안 돌아선다.
        let out = Shot { back: 13.0, up: 6.5, ahead: 5.0, aim: 1.8, lens: 62.0, solid: false };
        w.level.both(CENTER + Vec3::new(-30.0, ROOF - 3.0, -30.0), CENTER + Vec3::new(30.0, ROOF + 30.0, 30.0), View::Chase { way: Way::Line(Vec3::X), shot: out });
    }
    let works = &mut w.level.floor_mut().throne;
    works.still = if still { works.still + 1 } else { 0 };
    if works.still == HUSH / 4 {
        // 첫 고요에 옆으로 돌아 솟으며 문 앞의 사람과 스러지는 빛을 담는다.
        let gate = CENTER + Vec3::new(22.0, ROOF, 0.0);
        w.moment(View::glide([gate + Vec3::new(-7.0, 4.0, 10.0), gate + Vec3::new(-9.0, 12.0, 11.0)], [gate + Vec3::new(-1.5, 1.2, 0.0); 2]), HUSH);
    }
}
