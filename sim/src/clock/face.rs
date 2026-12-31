//! 째깍의 무대: 구름 위에 누운 커다란 시계판. 자리는 판의 가운데부터 잰다.
//!
//! 가운데는 멈춰 있고 두 고리는 서로 반대로 돈다. 바깥 고리에는 들이받히면 박히는 종 기둥 넷이 실려 있다.
//! 넷째 단계에서 안쪽 고리가 톱니를 타고 솟고, 일곱째 단계에서 바깥 고리의 네 토막이 떨어지며 시곗바늘 둘이 그 위를 도는 다리가 된다.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_8};

use glam::{Quat, Vec3};

use super::SIT;
use crate::arena::{ALWAYS, Shape};
use crate::boss::Boss;
use crate::camera::View;
use crate::castle::Place;
use crate::garden::hill::spot;
use crate::level::{Level, Look};

/// 가운데 판, 안쪽 고리, 바깥 고리의 반지름과, 사이에 보이는 홈의 폭. 밟는 자리는 홈 없이 이어져 있다.
pub const HUB: f32 = 8.0;
pub const INNER: f32 = 18.0;
pub const RIM: f32 = 30.0;
pub const GROOVE: f32 = 0.7;
/// 고리는 열여섯 모라 서로 도는 동안 홈이 벌어진다. 바깥 것을 이만큼 안으로 뻗어 두면 어느 각도에서도 발이 빠지지 않는다.
pub const LAP: f32 = 0.98;
/// 고리가 도는 빠르기(초당 라디안).
pub(crate) const TURN: [f32; 2] = [0.1, -0.06];
/// 문이 있는 양쪽 난간이 판 밖으로 뻗은 길이와 폭의 반.
pub const PORCH: [f32; 2] = [8.0, 6.0];
pub const WIDE: f32 = (RIM + PORCH[0]) * 2.0;
/// 안쪽 고리가 솟는 단계와 높이. 한 번 뛰면 오른다.
pub const RAISED: std::ops::Range<u32> = 3..6;
pub const STEP: f32 = 1.7;
/// 바깥 고리의 토막이 떨어지는 단계.
pub const LOST: u32 = 6;
/// 종 기둥: 가운데에서의 거리, 반지름, 높이.
pub const PILLAR: [f32; 3] = [24.0, 1.2, 5.0];
/// 다리가 되는 시곗바늘: 안쪽 끝과 바깥쪽 끝, 폭의 반, 도는 빠르기.
pub const BRIDGE: [f32; 4] = [17.0, RIM - 0.4, 1.7, 0.14];

/// 판의 가운데.
pub fn center(b: &Boss) -> Vec3 {
    b.home.with_y(0.0)
}

/// `n`번째 토막의 가운데가 처음에 놓인 쪽. 짝수 토막은 끝까지 남는다.
fn hour(n: usize) -> f32 {
    (n as f32 * 2.0 + 0.5) * FRAC_PI_8
}

pub(crate) fn build(l: &mut Level, at: f32) {
    let c = Vec3::X * (at + WIDE / 2.0);
    l.stage_mut().center = Some(c);
    let half = GROOVE / 2.0;
    l.disc(c, HUB, 0.0, 2.0);
    l.plot(c, Shape::Round { radius: HUB + half, hole: 0.0 }, ALWAYS);
    let ring = l.disc(c, INNER, HUB * LAP, 2.0);
    l.piece(&ring, ALWAYS, Vec3::ZERO, TURN[0], 0);
    l.stage_mut().pieces[0].rise = Some((RAISED, STEP));
    l.turning_plot(c, Shape::Round { radius: INNER + half, hole: HUB + half }, ALWAYS);
    let ring = l.disc(c, RIM, INNER * LAP, 2.0);
    for (n, part) in ring.chunks(2).enumerate() {
        let stays = n % 2 == 0;
        l.piece(part, if stays { ALWAYS } else { 0..LOST }, Vec3::NEG_Y * 45.0, TURN[1], n as u32 * 10);
        if n == 0 {
            l.turning_plot(c, Shape::Round { radius: RIM, hole: INNER + half }, 0..LOST);
        }
        if !stays {
            continue;
        }
        l.turning_plot(c, Shape::Arc { radius: RIM, hole: INNER + half, way: hour(n), half: FRAC_PI_8 }, LOST..u32::MAX);
        let [far, wide, high] = PILLAR;
        let foot = c + spot(hour(n), far);
        let post = l.stage_mut().posts.len();
        l.stage_mut().posts.push((foot, wide));
        let body = l.wall(foot - Vec3::new(wide, 0.0, wide) * 0.85, foot + Vec3::new(wide * 0.85, high, wide * 0.85), Look::Stage);
        l.piece(&[body], ALWAYS, Vec3::ZERO, TURN[1], 0);
        l.stage_mut().pieces.last_mut().unwrap().post = Some((post, 0));
    }
    let [from, to, wide, turn] = BRIDGE;
    for n in 0..2 {
        // 긴 바늘과 짧은 바늘이 서로 다른 쪽에서 반대로 돈다.
        let hand = l.wall(c + Vec3::new(from, -0.6, -wide), c + Vec3::new(to, 0.12, wide), Look::Stage);
        let rot = Quat::from_rotation_y(n as f32 * FRAC_PI_2);
        (l.blocks[hand].center, l.blocks[hand].rot) = (c + rot * (l.blocks[hand].center - c), rot);
        l.piece(&[hand], LOST..u32::MAX, Vec3::NEG_Y * 30.0, if n == 0 { turn } else { -turn * 1.6 }, 60);
    }
    // 판의 둘레는 막혀 있고, 문이 있는 양쪽만 난간으로 이어진다.
    let [out, deep] = PORCH;
    let wall = l.disc(c + Vec3::Y * 60.0, RIM + 2.0, RIM, 66.0);
    for &n in &wall {
        l.blocks[n].look = Look::Unseen;
    }
    for (n, side) in [(wall[0], 1.0), (wall[8], -1.0)] {
        l.blocks[n].center.x += side * out;
        let edge = c.x + side * (RIM + GROOVE);
        let far = c.x + side * (RIM + out);
        let v = Vec3::new;
        l.wall(v(edge.min(far), -2.0, -deep), v(edge.max(far), 0.0, deep), Look::Stage);
        for z in [-deep - 1.0, deep] {
            l.wall(v(edge.min(far) - 1.0, -2.0, z), v(edge.max(far) + 1.0, 60.0, z + 1.0), Look::Unseen);
        }
    }
    l.net([at, at + WIDE], [-WIDE / 2.0, WIDE / 2.0], -3.9);
    for turn in [0.7, 2.3, 3.9, 5.5] {
        l.add_fruit(c + spot(turn, HUB - 1.0) + Vec3::Y * 0.8, false);
    }
    let floor = l.floor_mut();
    floor.camps.push(Vec3::new(at + 4.0, 0.0, -2.0));
    floor.boss = Some(Boss::new(Place::Clock, c + Vec3::Y * SIT, 1.5, 4800.0));
    // 들어서면 도는 판 전체를 위에서 먼저 본다.
    floor.reveals.push((super::STAGE, View::fixed(c + Vec3::new(-44.0, 34.0, 26.0), c)));
}
