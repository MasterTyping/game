//! 팔랑의 무대: 구름 위의 둥근 바람 언덕. 자리는 언덕의 가운데부터 잰다.
//!
//! 가운데에 무너진 풍차, 둘레에 떠 있는 돌단 셋과 저마다의 바람기둥. 여섯째 단계에서 회오리가 바깥 고리를 앗아 가고,
//! 머리 위에서 돌던 풍차 날개가 내려와 돌단과 돌단 사이를 잇는 길이 된다.

use std::ops::Range;

use glam::{Quat, Vec2, Vec3};

use crate::arena::{ALWAYS, Shape};
use crate::boss::Boss;
use crate::camera::View;
use crate::castle::{Place, Wind};
use crate::level::{Level, Look};

pub(crate) const WIDE: f32 = 56.0;
/// 처음 언덕의 반지름과, 회오리가 바깥을 앗아 간 뒤의 반지름.
pub const RIM: f32 = 25.0;
pub const CORE: f32 = 15.0;
/// 풍차 탑의 반지름과 높이.
pub const TOWER: [f32; 2] = [3.2, 14.0];
/// 돌단이 놓인 쪽(라디안), 가운데에서의 거리, 윗면의 높이, 반쪽 너비.
pub const DECKS: [f32; 3] = [0.9, 3.0, 5.1];
pub const DECK: [f32; 3] = [19.0, 5.2, 2.6];
/// 바람기둥은 돌단에서 이만큼 돌아간 곳에 있다.
const DRAFT: f32 = 0.31;
/// 내려온 날개의 발판: 가운데에서의 거리, 뻗은 반쪽, 폭의 반쪽.
pub const SAIL: [f32; 3] = [20.0, 4.6, 2.2];
/// 날개가 도는 빠르기(초당 라디안)와, 처음에 떠 있는 높이.
const SAIL_TURN: f32 = 0.16;
pub const SAIL_HIGH: f32 = 11.0;
/// 회오리가 바깥을 앗아 가는 단계.
pub(crate) const LOST: u32 = 5;
/// 팔랑이 처음 떠 있는 자리.
const HOME: Vec3 = Vec3::new(-12.0, 1.8, 0.0);

/// 언덕의 가운데.
pub fn center(b: &Boss) -> Vec3 {
    b.home - HOME
}

/// 가운데에서 `turn` 쪽으로 `far`만큼 떨어진 자리.
pub fn spot(turn: f32, far: f32) -> Vec3 {
    Quat::from_rotation_y(turn) * Vec3::X * far
}

/// `spot`이 `v`가 되는 쪽.
pub fn toward(v: Vec3) -> f32 {
    (-v.z).atan2(v.x)
}

/// 들어오는 문은 옆을 본다. 언덕을 보는 화면과 막 들어선 사람 사이를 가리지 않는다.
pub(super) fn door(at: f32) -> Vec3 {
    Vec3::new(at + WIDE / 2.0 - RIM + 2.5, 0.0, 5.0)
}

pub(super) fn exit(at: f32) -> f32 {
    at + WIDE / 2.0 + RIM - 3.5
}

pub(super) fn build(l: &mut Level, at: f32, body: f32) {
    let c = Vec3::X * (at + WIDE / 2.0);
    l.stage_mut().center = Some(c);
    l.stage_mut().posts.push((c, TOWER[0]));
    l.disc(c, CORE, 0.0, 2.0);
    l.disc(c + Vec3::Y * TOWER[1], TOWER[0], 0.0, TOWER[1]);
    let lost: Range<u32> = 0..LOST;
    // 바깥 고리는 여덟 조각이 서쪽부터 차례로 떨어진다.
    let ring = l.disc(c, RIM, CORE - 0.5, 2.0);
    for (n, part) in ring.chunks(2).enumerate() {
        l.piece(part, lost.clone(), Vec3::NEG_Y * 45.0, 0.0, (n as u32 + 4) % 8 * 14);
    }
    for n in l.disc(c + Vec3::Y * 60.0, RIM + 2.0, RIM, 66.0) {
        l.blocks[n].look = Look::Unseen;
    }
    let [far, long, half] = SAIL;
    for n in 0..4 {
        let sail = l.wall(c + Vec3::new(far - long, -0.5, -half), c + Vec3::new(far + long, 0.0, half), Look::Unseen);
        let turn = Quat::from_rotation_y(n as f32 * std::f32::consts::FRAC_PI_2);
        (l.blocks[sail].center, l.blocks[sail].rot) = (c + turn * (l.blocks[sail].center - c), turn);
        l.piece(&[sail], LOST..u32::MAX, Vec3::Y * SAIL_HIGH, SAIL_TURN, 180);
    }
    // 구멍은 탑이고, 고리는 안쪽과 조금 겹친다.
    l.plot(c, Shape::Round { radius: CORE, hole: TOWER[0] }, ALWAYS);
    l.plot(c, Shape::Round { radius: RIM, hole: CORE - 1.0 }, lost);
    let [far, top, half] = DECK;
    for turn in DECKS {
        let deck = c + spot(turn, far) + Vec3::Y * top;
        l.slab(deck, Vec2::splat(half * 2.0), Look::Stage);
        l.plot(deck, Shape::Box(Vec2::splat(half)), ALWAYS);
        l.floor_mut().winds.push(Wind { pos: c + spot(turn + DRAFT, far), radius: 1.7, height: top + 1.4, group: None, on: true, anyone: true });
        l.add_fruit(deck + Vec3::Y * 0.6, false);
    }
    // 바깥이 사라지면 바람 그물이 떨어진 사람을 돌려보낸다.
    l.net([at, at + WIDE], [-WIDE / 2.0, WIDE / 2.0], -3.9);
    let floor = l.floor_mut();
    floor.camps.push(door(at) + Vec3::new(1.5, 0.0, -5.0));
    floor.boss = Some(Boss::new(Place::Garden, c + HOME, body, 1700.0));
    // 들어서면 언덕 전체가 구름 위에 떠 있는 모습부터 보인다.
    floor.reveals.push((6, View::fixed(c + Vec3::new(-46.0, 25.0, 30.0), c + Vec3::Y * 2.0)));
}
