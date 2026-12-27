//! 정원의 땅. 한 바닥에 이어진 여섯 뜰을 걸어서 뒤지고, 무리를 물리치고, 궤와 열쇠로 다음 뜰을 연다.
//!
//! ```text
//!   회랑 ─(지름길)─ 가시 폐허 ═(반쪽 열쇠 둘)═ 성문 뜰 → 무대
//!    │                  │                        │(지름길)
//!   앞뜰 ═(회랑 열쇠)═ 과수원 ───────────── 풍차 뜰
//! ```

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use glam::{Quat, Vec2, Vec3};

use super::HALVES;
use crate::camera::{FOLLOW, Shot, View, Way};
use crate::castle::{Door, Place};
use crate::chat::Folk;
use crate::level::{Block, EnemyKind, Level, Look, SwitchKind};
use crate::rooms::{Bot, bell, slide};
use crate::rpg::{BOULDER, Element, FAN, HOPPER, Loot, STAR, Skill, Ware};
use crate::story::Speaker;
use crate::{Input, World};

pub const WIDE: f32 = 168.0;
pub const DEEP: [f32; 2] = [-56.0, 56.0];
/// 뜰을 가르는 벽의 가운데: 남북으로 선 둘의 x와, 동서로 누운 하나의 z.
pub const WALLS: ([f32; 2], f32) = ([57.0, 113.0], 3.0);
/// 가르는 벽의 두께의 절반과 높이.
const THICK: f32 = 1.0;
const HIGH: f32 = 11.0;
/// 벽에 난 홍예의 너비의 절반과 높이.
pub const ARCH: [f32; 2] = [3.0, 6.0];
/// 회랑 안뜰의 서, 동, 북, 남쪽 끝.
pub const GARTH: [f32; 4] = [14.0, 43.0, -42.0, -12.0];
/// 앞뜰 한가운데의 마른 물터: 가운데와, 둘레와 평평한 바닥의 반지름, 깊이. 모형은 `assets/dressing/yard.py`의 것이다.
pub const BASIN: (Vec3, [f32; 2], f32) = (Vec3::new(28.0, 0.0, 30.0), [9.0, 6.0], 1.5);
/// 마른 분수의 반지름과, 물터의 바닥에서 잰 윗면.
const FOUNTAIN: [f32; 2] = [1.5, 2.5];
/// 풍차의 가운데와 밑동의 반지름과 높이.
pub const MILL: (Vec3, f32, f32) = (Vec3::new(141.0, 0.0, 32.0), 6.0, 22.0);
/// 과수원의 나무가 선 자리.
pub const TREES: [[f32; 2]; 11] = [[66.0, 14.0], [77.0, 12.0], [94.0, 13.0], [105.0, 15.0], [70.0, 25.0], [100.0, 25.0], [66.0, 38.0], [79.0, 41.0], [92.0, 43.0], [104.0, 37.0], [73.0, 50.0]];

/// 회랑의 한 변을 이루는 여섯 칸 가운데 난간을 두른 칸.
pub const RAILED: [usize; 4] = [0, 1, 4, 5];

/// 뜰에 놓인 물건: 건초 수레, 통, 상자, 자루, 돌등, 무너진 홍예, 벽돌 화분. 폭과 깊이의 절반과 높이다.
const BULKS: [[f32; 3]; 7] = [[1.6, 1.0, 2.4], [1.2, 0.7, 2.1], [1.1, 0.8, 2.1], [1.2, 0.8, 1.7], [0.5, 0.5, 2.3], [2.6, 0.7, 5.0], [1.0, 0.5, 1.2]];
/// 놓인 자리. 순서는 `BULKS`의 번호, x, z, 네 방향 가운데 도는 횟수다.
pub const PROPS: [(usize, f32, f32, u8); 38] = [
    // 앞뜰과 회랑
    (4, 21.0, 20.0, 0), (4, 35.0, 20.0, 0), (4, 21.0, 40.0, 0), (4, 35.0, 40.0, 0), (1, 54.6, 10.0, 1), (2, 54.6, 13.0, 1), (6, 10.6, 50.0, 1), (6, 10.6, 53.5, 1), (2, 53.8, -50.0, 1), (1, 53.8, -46.5, 1),
    // 과수원과 폐허
    (0, 74.0, 20.5, 0), (3, 78.0, 21.0, 0), (1, 98.5, 20.0, 0), (2, 89.0, 41.0, 0), (0, 86.0, 53.0, 0), (5, 66.0, -30.0, 1), (5, 96.0, -20.0, 0), (4, 81.0, -8.0, 0), (4, 89.0, -8.0, 0),
    // 풍차 뜰
    (0, 131.0, 24.0, 0), (3, 133.0, 36.5, 1), (3, 135.0, 40.0, 0), (1, 148.5, 27.0, 1), (2, 148.8, 38.0, 1), (0, 151.0, 16.0, 1), (0, 124.0, 9.0, 0), (2, 128.5, 7.0, 0), (1, 131.5, 53.5, 0), (3, 145.0, 53.0, 0), (6, 140.0, 47.0, 0),
    // 성문 앞
    (4, 122.0, -21.5, 0), (4, 122.0, -33.0, 0), (4, 133.0, -13.5, 0), (4, 133.0, -40.5, 0), (5, 127.0, -45.0, 0), (5, 139.0, -9.5, 0), (0, 138.0, -46.0, 0), (1, 147.0, -47.0, 1),
];

/// 허리와 어깨 높이의 산울타리: 서, 동, 북, 남쪽 끝과 높이. 뜰을 작은 자리로 나누고 구석의 궤를 가린다.
const HEDGES: [[f32; 5]; 22] = [
    // 앞뜰: 물터를 두른 네 귀퉁이와 서쪽 구석의 뒤뜰
    [12.0, 20.0, 13.0, 14.4, 1.5], [36.0, 44.0, 13.0, 14.4, 1.5], [12.0, 20.0, 45.6, 47.0, 1.5], [36.0, 44.0, 45.6, 47.0, 1.5],
    [10.6, 12.0, 13.0, 21.0, 1.5], [44.0, 45.4, 13.0, 21.0, 1.5], [44.0, 45.4, 39.0, 47.0, 1.5],
    // 회랑 안뜰의 네 화단
    [18.0, 25.0, -38.0, -37.0, 0.9], [32.0, 39.0, -38.0, -37.0, 0.9], [18.0, 25.0, -17.0, -16.0, 0.9], [32.0, 39.0, -17.0, -16.0, 0.9],
    [18.0, 19.0, -37.0, -31.0, 0.9], [38.0, 39.0, -37.0, -31.0, 0.9], [18.0, 19.0, -23.0, -17.0, 0.9], [38.0, 39.0, -23.0, -17.0, 0.9],
    // 과수원의 남쪽 울타리 길
    [84.0, 98.0, 48.0, 49.4, 2.2], [96.6, 98.0, 49.4, 53.0, 2.2],
    // 풍차 뜰
    [118.0, 126.0, 44.0, 45.4, 1.5], [154.0, 164.0, 44.0, 45.4, 1.5],
    // 성문 앞
    [122.0, 132.0, -38.0, -36.6, 1.5], [122.0, 132.0, -17.4, -16.0, 1.5], [138.0, 146.0, -38.0, -36.6, 1.5],
];

/// 벽에 난 홍예의 가운데. 차례로 앞뜰과 회랑, 앞뜰과 과수원, 회랑과 폐허, 과수원과 폐허, 과수원과 풍차, 폐허와 성문, 풍차와 성문이다.
pub const WAYS: [[f32; 2]; 7] = [[28.0, 3.0], [57.0, 30.0], [57.0, -27.0], [85.0, 3.0], [113.0, 30.0], [113.0, -27.0], [141.0, 3.0]];

pub(super) fn build(l: &mut Level) {
    let v = Vec3::new;
    let [north, south] = DEEP;
    basin(l);
    l.fence([0.0, WIDE], DEEP, [14.0, 14.0, 16.0, 9.0]);
    let ([west, east], mid) = WALLS;
    for x in [west, east] {
        let mut gaps: Vec<f32> = WAYS.iter().filter(|w| w[0] == x).map(|w| w[1]).collect();
        gaps.sort_by(f32::total_cmp);
        parted(l, [north, south], &gaps, |a, b, y| (v(x - THICK, y, a), v(x + THICK, 0.0, b)));
    }
    for (from, to) in [(0.0, west - THICK), (west + THICK, east - THICK), (east + THICK, WIDE)] {
        let mut gaps: Vec<f32> = WAYS.iter().filter(|w| w[1] == mid && (from..to).contains(&w[0])).map(|w| w[0]).collect();
        gaps.sort_by(f32::total_cmp);
        parted(l, [from, to], &gaps, |a, b, y| (v(a, y, mid - THICK), v(b, 0.0, mid + THICK)));
    }
    cloister(l);
    ruins(l);
    things(l);
    for [west, east, north, south, high] in HEDGES {
        l.wall(v(west, 0.0, north), v(east, high, south), Look::Hedge);
    }
    for (kind, x, z, turns) in PROPS {
        let [wide, deep, high] = BULKS[kind];
        let [wide, deep] = if turns % 2 == 1 { [deep, wide] } else { [wide, deep] };
        if kind == 5 {
            // 홍예는 가운데로 지나다닌다.
            let way = if turns % 2 == 1 { Vec3::Z } else { Vec3::X };
            for side in [-1.0, 1.0] {
                let foot = v(x, 0.0, z) + way * side * 2.2;
                l.wall(foot - v(0.5, 0.0, 0.5), foot + v(0.5, high, 0.5), Look::Stage);
            }
            continue;
        }
        l.wall(v(x - wide, 0.0, z - deep), v(x + wide, high, z + deep), Look::Stage);
    }
    for [x, z] in TREES {
        l.wall(v(x - 0.7, 0.0, z - 0.7), v(x + 0.7, 9.0, z + 0.7), Look::Stage);
    }
    let (at, r, high) = MILL;
    for n in 0..2 {
        l.blocks.push(Block { center: at + Vec3::Y * high / 2.0, half: v(r * 0.92, high / 2.0, r * 0.92), rot: Quat::from_rotation_y(n as f32 * std::f32::consts::FRAC_PI_4), look: Look::Stage });
    }
    // 성문 앞의 너른 계단
    for n in 0..4 {
        let n = n as f32;
        l.wall(v(150.0 + n * 1.2, 0.0, -42.0), v(WIDE, 0.4 * (n + 1.0), -14.0), Look::Prop);
    }
    l.zone(v(-1.0, -20.0, north), v(WIDE + 1.0, 60.0, south), View::Chase { way: Way::Line(v(1.0, 0.0, -0.4).normalize()), shot: Shot { back: 12.5, up: 6.5, lens: 60.0, ..FOLLOW } });
}

/// 무리의 번호. 다 쓰러지면 켜진다.
pub const FRONT: usize = 20;
pub const GARTH_PACK: usize = 21;
pub const ABBOT: usize = 22;
pub const GROVE: usize = 23;
pub const REEVE: usize = 24;
pub const ROOFLESS: usize = 25;
pub const THORN: usize = 26;
pub const SOUTH_RUIN: usize = 27;
pub const MILLERS: usize = 28;
pub const MILLER: usize = 29;
/// 이 무리를 물리치면 무대의 문이 열린다.
pub const GATE: usize = 32;
/// 궤에 든 열쇠의 번호와, 그 열쇠로 여는 문의 번호.
const KEY: usize = 35;
pub(super) const LOCKS: [usize; 2] = [40, 42];
/// 건너편에서만 울리는 지름길의 종.
const SHORT: [usize; 2] = [50, 51];
/// 능력의 구슬과 자리.
const ORBS: [(Skill, [f32; 2]); 7] = [
    (Skill::Wind, [16.0, 40.0]), (Skill::WallKick, [6.0, -27.0]), (Skill::DoubleJump, [50.0, -46.0]), (Skill::Water, [28.0, -8.0]),
    (Skill::Earth, [85.0, 46.0]), (Skill::Fire, [71.0, -41.0]), (Skill::Beast, [141.0, 14.0]),
];
/// 봉인된 벽감의 서쪽 끝과 북쪽 벽, 앞을 막은 것.
pub(super) const NOOKS: [(f32, f32, Look); 3] = [(14.0, 4.0, Look::Sealed(Element::Wind)), (96.0, 4.0, Look::Cracked), (82.0, -56.0, Look::Sealed(Element::Fire))];
/// 무대로 가는 문의 자리.
pub(super) const DOOR: Vec3 = Vec3::new(165.0, 1.6, -28.0);

/// 적과 궤와 열쇠와 문. 저장이 차례로 기억하므로 새것은 뒤에 붙인다.
fn things(l: &mut Level) {
    use EnemyKind::*;
    let v = Vec3::new;
    let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
    for (skill, [x, z]) in ORBS {
        l.switch(SwitchKind::Orb(skill), 10, v(x, 1.4, z));
    }
    l.floor_mut().finds.push((v(88.0, 1.2, 50.0), BOULDER));

    // 무리. 우두머리는 저마다 궤 하나를 지킨다.
    l.add_pack(FRONT, &[(Chaser, at(47.0, 26.0)), (Rusher, at(50.0, 31.0)), (Chaser, at(48.0, 36.0))]);
    l.add_pack(GARTH_PACK, &[(Rusher, at(22.0, -27.0)), (Rusher, at(35.0, -27.0)), (Thrower, at(28.5, -34.0))]);
    l.add_pack(ABBOT, &[(Elder, at(28.5, -49.0))]);
    l.add_pack(GROVE, &[(Rusher, at(83.0, 27.0)), (Rusher, at(88.0, 35.0)), (Thrower, at(80.0, 33.0)), (Thrower, at(93.0, 29.0))]);
    l.add_pack(REEVE, &[(Elder, at(103.0, 43.5)), (Chaser, at(98.0, 41.0))]);
    l.add_pack(ROOFLESS, &[(Rusher, at(73.0, -36.0)), (Thrower, at(75.0, -30.0)), (Rusher, at(72.0, -24.0))]);
    l.add_pack(THORN, &[(Elder, at(87.0, -36.0))]);
    l.add_pack(SOUTH_RUIN, &[(Thrower, at(84.0, -20.0)), (Rusher, at(83.0, -14.0))]);
    l.add_pack(MILLERS, &[(Rusher, at(123.0, 20.0)), (Rusher, at(126.0, 38.0)), (Thrower, at(129.0, 14.0))]);
    l.add_pack(MILLER, &[(Elder, at(156.0, 34.0)), (Thrower, at(160.0, 27.0))]);
    l.add_pack(GATE, &[(Rusher, at(128.0, -24.0)), (Rusher, at(128.0, -31.0)), (Thrower, at(136.0, -20.0)), (Thrower, at(136.0, -34.0)), (Elder, at(141.0, -27.0))]);

    for (loot, after, group, spot) in [
        (Loot::Coins(8), Some(FRONT), 11, at(51.0, 52.0)),
        (Loot::Ware(Ware::Ring), Some(GARTH_PACK), 11, at(28.5, -20.0)),
        (Loot::Key, Some(ABBOT), KEY, at(28.5, -53.5)),
        (Loot::Coins(12), Some(REEVE), 11, at(108.0, 52.5)),
        (Loot::Key, Some(THORN), HALVES, at(87.0, -42.5)),
        (Loot::Key, Some(MILLER), HALVES, at(163.0, 50.5)),
        (Loot::Coins(10), Some(SOUTH_RUIN), 11, at(87.0, -9.0)),
        (Loot::Coins(10), Some(MILLERS), 11, at(118.0, 52.0)),
        (Loot::Coins(10), None, 11, at(NOOKS[0].0 + 3.8, NOOKS[0].1 + 1.4)),
        (Loot::Weapon(STAR), None, 11, at(NOOKS[1].0 + 3.8, NOOKS[1].1 + 1.4)),
        (Loot::Coins(15), None, 11, at(NOOKS[2].0 + 3.8, NOOKS[2].1 + 1.4)),
    ] {
        l.switch(SwitchKind::Chest { loot, after }, group, spot);
    }
    for [x, z] in [[4.0, -52.0], [109.0, 9.0], [109.0, -52.0]] {
        l.switch(SwitchKind::Seed, 12, v(x, 0.7, z));
    }

    // 문: 자물쇠 둘과, 건너편의 종으로 여는 지름길 둘
    for (way, group) in [(1, LOCKS[0]), (5, LOCKS[1]), (2, SHORT[0]), (6, SHORT[1])] {
        let ([x, z], [half, tall]) = (WAYS[way], ARCH);
        let half = if z == WALLS.1 { v(half, 0.0, 0.4) } else { v(0.4, 0.0, half) };
        let block = l.wall(at(x, z) - half, (at(x, z) + half).with_y(tall), Look::Gate(group));
        slide(l, group, block, Vec3::NEG_Y * (tall + 0.2), true);
    }
    for ((key, group), way) in [KEY, HALVES].into_iter().zip(LOCKS).zip([1, 5]) {
        l.switch(SwitchKind::Lock(key), group, v(WAYS[way][0] - 2.4, 1.4, WAYS[way][1]));
    }
    l.switches.push(bell(SHORT[0], v(60.0, 1.8, -33.0), None));
    l.switches.push(bell(SHORT[1], v(147.0, 1.8, 0.0), None));

    // 봉인된 벽감
    for (west, north, look) in NOOKS {
        for x in [west, west + 7.0] {
            l.wall(v(x, 0.0, north), v(x + 0.6, 3.2, north + 4.2), Look::Prop);
        }
        l.wall(v(west, 3.2, north), v(west + 7.6, 3.8, north + 4.2), Look::Prop);
        l.wall(v(west + 0.6, 0.0, north + 3.6), v(west + 7.0, 3.2, north + 4.2), look);
    }
    l.floor_mut().doors.push(Door { to: Place::Rooms, pos: v(6.0, 0.0, 5.0), hidden: None });
    l.hidden_shop(v(46.0, 0.0, 5.1), &[(Ware::Lens, 5), (Ware::Boots, 10), (Ware::Weapon(FAN), 6), (Ware::Weapon(HOPPER), 8)]);

    for (x, z, big) in [(24.0, 9.0, false), (52.0, 42.0, true), (8.0, -8.0, false), (50.0, -20.0, true), (45.0, -52.0, false), (62.0, 22.0, false), (75.0, 32.0, true), (106.0, 44.0, true), (62.0, -8.0, false), (78.0, -34.0, true), (103.0, -40.0, false), (118.0, 24.0, true), (150.0, 48.0, true), (150.0, 10.0, false), (118.0, -20.0, true), (145.0, -40.0, true), (145.0, -14.0, true)] {
        l.add_fruit(v(x, 0.8, z), big);
    }
    let floor = l.floor_mut();
    for (x, z, count) in [
        (45.2, 7.0, 2), (4.0, 50.0, 3), (26.0, 52.0, 3), (10.0, 24.0, 2), (4.0, -8.0, 3), (50.0, -8.0, 3), (47.0, -34.0, 2), (4.0, -44.0, 2), (62.0, 8.0, 3), (61.0, 44.0, 3), (84.0, 20.0, 2), (106.0, 22.0, 2),
        (62.0, -52.0, 3), (96.0, -40.0, 2), (104.0, -14.0, 3), (70.0, -11.0, 2), (118.0, 8.0, 3), (134.0, 50.0, 3), (158.0, 10.0, 3), (118.0, -50.0, 3), (118.0, -8.0, 3), (158.0, -50.0, 3), (158.0, -8.0, 3),
    ] {
        floor.coins.extend((0..count).map(|n| v(x + n as f32 * 1.6, 0.7, z)));
    }
    floor.camps.extend([at(8.0, 30.0), at(24.0, -4.0), at(62.0, 32.0), at(82.0, -4.0), at(118.0, 30.0), at(118.0, -27.0), at(154.8, -20.0) + Vec3::Y * 1.6]);
    // 처음에는 첫 등불 곁에서 시작한다.
    floor.camp = Some(0);
    floor.folks.push(Folk { who: Speaker::Keeper, pos: at(17.0, 27.0) });
}

/// 자동 입력이 걷는 칸은 한 변이 1m다.
const CELLS: [usize; 2] = [WIDE as usize, (DEEP[1] - DEEP[0]) as usize];

fn cell(p: Vec3) -> usize {
    let along = |at: f32, count: usize| (at.max(0.0) as usize).min(count - 1);
    along(p.z - DEEP[0], CELLS[1]) * CELLS[0] + along(p.x, CELLS[0])
}

fn middle(n: usize) -> Vec3 {
    Vec3::new((n % CELLS[0]) as f32 + 0.5, 0.0, (n / CELLS[0]) as f32 + 0.5 + DEEP[0])
}

/// 발 디딜 수 없는 칸. 문은 빼고, 부서지거나 걷히는 것은 막힌 것으로 친다.
fn walls() -> Vec<bool> {
    let l = super::level();
    let stairs = |p: Vec3| p.x > 149.0 && (-42.0..-14.0).contains(&p.z);
    let blocks: Vec<&Block> = l.blocks.iter().filter(|b| b.look != Look::Unseen && !matches!(b.look, Look::Gate(_)) && b.center.x < WIDE + 5.0).collect();
    (0..CELLS[0] * CELLS[1]).map(middle).map(|p| !stairs(p) && blocks.iter().any(|b| b.overlap(p + Vec3::Y * 0.85, 0.75).is_some())).collect()
}

/// 이웃한 칸. 모퉁이를 가로지르지 않는다.
fn beside(n: usize, shut: &dyn Fn(usize) -> bool) -> impl Iterator<Item = usize> {
    let (x, z) = ((n % CELLS[0]) as i32, (n / CELLS[0]) as i32);
    let to = |dx: i32, dz: i32| {
        let (x, z) = (x + dx, z + dz);
        ((0..CELLS[0] as i32).contains(&x) && (0..CELLS[1] as i32).contains(&z)).then(|| z as usize * CELLS[0] + x as usize).filter(|&n| !shut(n))
    };
    let mut all = Vec::with_capacity(8);
    for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
        if let (Some(n), Some(_), Some(_)) = (to(dx, dz), to(dx, 0), to(0, dz)) {
            all.push(n);
        }
    }
    all.into_iter()
}

/// 목적지의 칸과 그때 닫혀 있던 문, 칸마다의 걸음 수.
type Field = (usize, Vec<bool>, Rc<Vec<u32>>);

/// 지금 지나갈 수 있는 길로 `goal`까지 가는 걸음 수. 닿지 못하는 칸은 `u32::MAX`다.
fn field(w: &World, goal: Vec3) -> Rc<Vec<u32>> {
    thread_local! {
        static WALLS: Vec<bool> = walls();
        static LAST: RefCell<VecDeque<Field>> = const { RefCell::new(VecDeque::new()) };
    }
    let gates: Vec<&crate::level::Gate> = w.level.gates.iter().filter(|g| g.closed.x < WIDE).collect();
    let closed: Vec<bool> = gates.iter().map(|g| g.t < 1.0).collect();
    let end = cell(goal);
    if let Some(found) = LAST.with_borrow(|l| l.iter().find(|f| f.0 == end && f.1 == closed).map(|f| f.2.clone())) {
        return found;
    }
    let bars: Vec<(Vec3, Vec3)> = gates.iter().zip(&closed).filter(|(_, shut)| **shut).map(|(g, _)| (g.closed, w.level.blocks[g.block].half)).collect();
    let mut steps = vec![u32::MAX; CELLS[0] * CELLS[1]];
    WALLS.with(|walls| {
        let shut = |n: usize| walls[n] || bars.iter().any(|(at, half)| ((middle(n) - at).abs() - half).with_y(0.0).max_element() < 0.7);
        // 벽에 붙은 적처럼 막힌 칸에 있는 것에는 둘레의 트인 칸까지 간다.
        let mut open: VecDeque<usize> = if shut(end) { (0..steps.len()).filter(|&n| !shut(n) && middle(n).distance(middle(end)) < 3.0).collect() } else { VecDeque::from([end]) };
        open.iter().for_each(|&n| steps[n] = 0);
        while let Some(n) = open.pop_front() {
            for m in beside(n, &shut) {
                if steps[m] == u32::MAX {
                    steps[m] = steps[n] + 1;
                    open.push_back(m);
                }
            }
        }
    });
    let steps = Rc::new(steps);
    LAST.with_borrow_mut(|l| {
        l.push_front((end, closed, steps.clone()));
        l.truncate(16);
    });
    steps
}

/// 벽을 돌아 `goal`로 걷는다. 길이 없으면 `None`이다.
pub(super) fn roam(bot: &Bot, goal: Vec3) -> Option<Input> {
    let p = bot.p;
    if p.pos.distance(goal) < 2.5 {
        return Some(bot.walk(goal));
    }
    let steps = field(bot.w, goal);
    let mut at = cell(p.pos);
    if steps[at] == u32::MAX {
        // 벽에 바짝 붙어 있으면 트인 칸으로 나온다. 곁에 여럿이면 갈 길에 가까운 쪽이라야 두 칸 사이에서 맴돌지 않는다.
        let near = (0..steps.len()).filter(|&n| steps[n] != u32::MAX && middle(n).distance(p.pos.with_y(0.0)) < 1.6).min_by_key(|&n| steps[n]);
        at = if let Some(n) = near { n } else { (0..steps.len()).filter(|&n| steps[n] != u32::MAX).min_by(|&a, &b| middle(a).distance(p.pos).total_cmp(&middle(b).distance(p.pos))).filter(|&n| middle(n).distance(p.pos) < 4.0)? };
        return Some(bot.walk(middle(at)));
    }
    let mut to = at;
    for _ in 0..6 {
        let next = beside(at, &|n| steps[n] == u32::MAX).min_by_key(|&n| steps[n])?;
        // 곧게 갈 수 있는 데까지만 내다본다.
        let clear = (1..8).all(|k| steps[cell(p.pos.lerp(middle(next), k as f32 / 8.0))] != u32::MAX);
        if !clear || steps[next] >= steps[at] {
            break;
        }
        (at, to) = (next, next);
    }
    if to == cell(p.pos) {
        to = beside(to, &|n| steps[n] == u32::MAX).min_by_key(|&n| steps[n])?;
    }
    let way = (middle(to) - p.pos).with_y(0.0).normalize_or_zero();
    let step = p.pos.x > 147.0 && p.pos.x < 156.0 && (-44.0..-12.0).contains(&p.pos.z);
    Some(Input { jump: bot.hop(step), ..bot.walk(p.pos + way * 4.0) })
}

/// 다음에 할 일이 있는 자리. 길을 이끄는 빛과 자동 입력이 함께 쓴다.
pub fn goal(w: &World) -> Vec3 {
    let level = &w.level;
    let orb = |skill: Skill| level.switches.iter().find(|s| s.kind == SwitchKind::Orb(skill) && s.on_until == 0 && !w.can(skill)).map(|s| s.pos);
    // 자리를 떠난 적은 지금 있는 곳을 가리킨다. 처음 자리로 이끌면 아무도 없다.
    let pack = |group: usize| level.enemies.iter().find(|e| e.alive && e.pack == Some(group)).map(|e| e.pos);
    let chest = |after: usize| level.switches.iter().find(|s| s.on_until == 0 && matches!(s.kind, SwitchKind::Chest { after: Some(g), .. } if g == after)).map(|s| s.pos);
    let gate = |group: usize| level.switches.iter().find(|s| s.group == group && s.on_until == 0).map(|s| s.pos);
    let guarded = |group: usize| pack(group).or_else(|| chest(group));
    let find = || level.floor.as_ref().and_then(|f| f.finds.first()).map(|f| f.0);
    None
        .or_else(|| orb(Skill::Wind))
        .or_else(|| guarded(FRONT))
        .or_else(|| orb(Skill::Water))
        .or_else(|| orb(Skill::WallKick))
        .or_else(|| guarded(GARTH_PACK))
        .or_else(|| guarded(ABBOT))
        .or_else(|| orb(Skill::DoubleJump))
        .or_else(|| gate(LOCKS[0]))
        .or_else(|| orb(Skill::Earth))
        .or_else(find)
        .or_else(|| orb(Skill::Fire))
        .or_else(|| guarded(THORN))
        .or_else(|| orb(Skill::Beast))
        .or_else(|| guarded(MILLER))
        .or_else(|| gate(LOCKS[1]))
        .or_else(|| pack(GATE))
        .unwrap_or(DOOR)
}

/// `from`에서 다음 할 일까지 벽을 돌아가는 길의 앞쪽 `count`걸음. 한 걸음은 1m다.
pub fn trail(w: &World, from: Vec3, count: usize) -> Vec<Vec3> {
    let steps = field(w, goal(w));
    let mut at = cell(from);
    let mut way = vec![];
    if steps[at] == u32::MAX {
        // 벽에 바짝 붙어 서도 빛이 끊기지 않게 곁의 트인 칸에서 시작한다.
        let near = (0..steps.len()).filter(|&n| steps[n] != u32::MAX && middle(n).distance(from.with_y(0.0)) < 2.5).min_by(|&a, &b| middle(a).distance(from).total_cmp(&middle(b).distance(from)));
        let Some(near) = near else { return way };
        at = near;
    }
    while way.len() < count && steps[at] > 1 {
        let Some(next) = beside(at, &|n| steps[n] == u32::MAX).min_by_key(|&n| steps[n]) else { break };
        at = next;
        way.push(middle(at).with_y(from.y));
    }
    way
}

/// 화면이 향할 곳: 빛을 따라 조금 앞의 자리. 땅 밖이거나 다 와 가면 없다.
pub(crate) fn ahead(w: &World, from: Vec3) -> Option<Vec3> {
    if w.place() != Place::Garden || !(0.0..WIDE).contains(&from.x) || !(DEEP[0]..DEEP[1]).contains(&from.z) {
        return None;
    }
    trail(w, from, 12).pop().filter(|to| to.distance(from) > 5.0)
}

/// 땅의 처음부터 무대의 문까지 가는 자동 입력.
pub(super) fn bot(bot: &Bot) -> Input {
    let (w, p) = (bot.w, bot.p);
    if let Some(input) = crate::foes::duel(bot) {
        return input;
    }
    let goal = goal(w);
    let lead = bot.i == 0 || w.players[0].as_ref().is_none_or(|q| q.pos.distance(goal) > 4.0);
    if w.chest(p.pos).is_some() || goal == DOOR && p.pos.distance(goal) < 1.8 && p.ground.is_some() {
        return Input { special: lead && !p.held.special, ..Default::default() };
    }
    roam(bot, goal).unwrap_or_default()
}

/// 홍예를 뚫은 긴 벽. `gaps`는 홍예의 가운데다.
fn parted(l: &mut Level, [from, to]: [f32; 2], gaps: &[f32], spot: impl Fn(f32, f32, f32) -> (Vec3, Vec3)) {
    let [half, tall] = ARCH;
    let mut wall = |a: f32, b: f32, low: f32| {
        let (low, high) = spot(a, b, low);
        l.wall(low, high.with_y(HIGH), Look::Prop);
        l.wall(low.with_y(HIGH), high.with_y(60.0), Look::Unseen);
    };
    let mut at = from;
    for &gap in gaps {
        wall(at, gap - half, 0.0);
        wall(gap - half, gap + half, tall);
        at = gap + half;
    }
    wall(at, to, 0.0);
}

/// 안뜰을 두른 기둥과 낮은 담. 모퉁이와 네 변의 가운데가 트여 있다.
/// 회랑의 네 변. 모퉁이의 기둥은 두 변이 함께 쓴다.
pub fn sides() -> [[Vec2; 2]; 4] {
    let [west, east, north, south] = GARTH;
    let v = Vec2::new;
    [[v(west, north), v(east, north)], [v(west, south), v(east, south)], [v(west, north), v(west, south)], [v(east, north), v(east, south)]]
}

fn cloister(l: &mut Level) {
    let v = Vec3::new;
    for [a, b] in sides() {
        for n in 0..=6 {
            let p = a.lerp(b, n as f32 / 6.0);
            l.wall(v(p.x - 0.6, 0.0, p.y - 0.6), v(p.x + 0.6, 7.0, p.y + 0.6), Look::Stage);
        }
        for n in RAILED {
            let (p, q) = (a.lerp(b, n as f32 / 6.0), a.lerp(b, (n + 1) as f32 / 6.0));
            l.wall(v(p.x - 0.3, 0.0, p.y - 0.3), v(q.x + 0.3, 1.0, q.y + 0.3), Look::Stage);
        }
        l.wall(v(a.x - 0.8, 7.0, a.y - 0.8), v(b.x + 0.8, 8.2, b.y + 0.8), Look::Stage);
    }
}

/// 무너진 방들의 벽. 높이가 저마다 달라 멀리서도 길을 짐작한다.
fn ruins(l: &mut Level) {
    let v = Vec3::new;
    for (x0, z0, x1, z1, high) in [
        (66.0, -46.0, 67.4, -20.0, 7.0), (66.0, -14.0, 67.4, -8.0, 4.0), (67.4, -46.0, 80.0, -44.6, 8.0), (80.0, -46.0, 81.4, -36.0, 6.0), (76.0, -28.0, 92.0, -26.6, 6.5),
        (90.6, -26.6, 92.0, -12.0, 5.0), (92.0, -46.0, 93.4, -34.0, 8.0), (93.4, -46.0, 104.0, -44.6, 6.0), (100.0, -36.0, 101.4, -20.0, 7.0), (76.0, -16.0, 77.4, -8.0, 4.5),
    ] {
        l.wall(v(x0, 0.0, z0), v(x1, high, z1), Look::Prop);
    }
}

/// 둥근 물터를 비운 뜰의 바닥. 둘레의 비탈은 어디서나 걸어서 오르내린다.
fn basin(l: &mut Level) {
    let (at, [rim, flat], deep) = BASIN;
    let [north, south] = DEEP;
    for (x, z) in [([0.0, WIDE], [north, at.z - rim]), ([0.0, at.x - rim], [at.z - rim, at.z + rim]), ([at.x + rim, WIDE], [at.z - rim, at.z + rim]), ([0.0, WIDE], [at.z + rim, south])] {
        l.ground(x, z);
    }
    let lean = (deep / (rim - flat)).atan();
    for n in 0..16 {
        let turn = Quat::from_rotation_y(n as f32 * std::f32::consts::TAU / 16.0);
        let mut slab = |mid: Vec3, [long, high]: [f32; 2], rot: Quat| {
            let wide = (mid.x + long) * (std::f32::consts::TAU / 32.0).tan();
            l.blocks.push(Block { center: at + turn * (mid - rot * Vec3::Y * high), half: Vec3::new(long, high, wide), rot: turn * rot, look: Look::Stage });
        };
        // 네모난 구멍의 모서리를 메우는 둘레의 포석과, 바닥으로 기운 비탈
        slab(Vec3::X * (rim + 1.95), [1.95, 1.0], Quat::IDENTITY);
        slab(Vec3::new((rim + flat) / 2.0, -deep / 2.0, 0.0), [(rim - flat) / 2.0 / lean.cos(), 0.5], Quat::from_rotation_z(lean));
    }
    l.wall(at - Vec3::new(flat + 1.0, deep + 1.0, flat + 1.0), at + Vec3::new(flat + 1.0, -deep, flat + 1.0), Look::Stage);
    let [r, high] = FOUNTAIN;
    for n in 0..2 {
        let half = Vec3::new(r * 0.92, high / 2.0, r * 0.92);
        l.blocks.push(Block { center: at + Vec3::Y * (high / 2.0 - deep), half, rot: Quat::from_rotation_y(n as f32 * std::f32::consts::TAU / 8.0), look: Look::Stage });
    }
}
