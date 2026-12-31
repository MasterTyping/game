//! 방1 "천장 위"의 모습. 자리와 규칙은 `sim::keep::attic`, 모형은 `assets/scans/kee_attic.py`가 정한다.
// shortcut: 궁륭의 등은 돌판 길이고 통은 널로 싼 상자다, B 갈래가 `kee_attic`의 모형으로 바꾼다

use std::f32::consts::FRAC_PI_2;

use glam::{Quat, Vec3};
use sim::World;
use sim::keep::attic::{FLOOR, HALF, HIGH, HOLE, LOW, LOWER, UPPER, WEST};
use sim::keep::{ATTIC, AXIS, spot, turn};
use sim::level::Switch;

use super::{blocks, clad, paved, work_lamp};
use crate::belfry::lamp;
use crate::glass::{along, beam};
use crate::hall::{Lamp, Mood};
use crate::models::random;
use crate::render::Instance;
use crate::roof::put;
use crate::shapes::Shape::{self, *};

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[];

/// 아랫길 밑의 땅.
const GROUND: f32 = 36.0;

/// 움직이지 않는 것.
pub fn decor(out: &mut Vec<Instance>) {
    vaults(out);
    // 가는 데를 알리는 작업등. 통의 윗문 곁의 벽에 걸렸다.
    work_lamp(out, AXIS[ATTIC] + WEST + Vec3::new(-1.0, HIGH - LOW + 3.4, -4.6), Vec3::NEG_X);
    for (road, half) in [(&UPPER[..], HALF[0]), (&LOWER[10..], HALF[2])] {
        paved(out, road, half);
        for (at, dir) in along(road, 4.6).into_iter().filter(|(p, _)| p.y > GROUND + 0.8) {
            let side = dir.with_y(0.0).normalize().cross(Vec3::Y) * (half - 0.35);
            let tops = [at + side, at - side].map(|p| p - Vec3::Y * 0.40);
            beam(out, tops[0] + (tops[0] - tops[1]) * 0.12, tops[1] + (tops[1] - tops[0]) * 0.12, 0.9);
            // 밑의 길을 뚫거나 그 앞을 가리는 기둥은 세우지 않는다.
            let over = |p: Vec3| p.y > LOWER[10].y + 4.0 && LOWER[10..].iter().any(|q| (*q - p).with_y(0.0).length() < HALF[2] + 1.0);
            tops.iter().filter(|p| !over(**p)).for_each(|p| beam(out, p.with_y(GROUND), *p, 1.0));
        }
    }
}

/// 길의 둘레를 채운 궁륭의 등. 본당이 내려다보이는 구멍과 통, 아랫길이 지나는 데는 비운다.
fn vaults(out: &mut Vec<Instance>) {
    let hole = spot(ATTIC, HOLE[1], HOLE[0], 0.0);
    let flat = |a: Vec3, b: Vec3| (a - b).with_y(0.0).length();
    for (ring, r) in [41.0f32, 48.5, 56.0, 63.5, 71.0].into_iter().enumerate() {
        let wide = 7.5;
        let step = (wide / r).to_degrees();
        let count = (112.0 / step).ceil();
        for k in 0..count as usize {
            let a = 132.0 + 112.0 * (k as f32 + 0.5) / count + 0.5 * (ring % 2) as f32;
            let at = spot(ATTIC, r, a, HIGH - 2.6);
            let west = AXIS[ATTIC] + WEST;
            if flat(at, hole) < 8.6 || at.x > west.x - 5.0 && at.z > west.z - 13.0 {
                continue;
            }
            let near = UPPER.iter().min_by(|p, q| flat(**p, at).total_cmp(&flat(**q, at))).expect("길에 점이 있다");
            // 길 밑에서는 더 내려앉아 돌판을 뚫지 않는다.
            let down = if flat(*near, at) < HALF[0] + 4.6 { 0.7 } else { 0.0 };
            put(out, KeeVault, at - Vec3::Y * down, turn(a), Vec3::new(wide / 8.0 * 1.02, 1.0, 112.0f32.to_radians() / count * (r + 3.7) / 8.0 * 1.02));
        }
    }
    // 구멍의 테에는 부러진 궁륭의 돌이 남고, 밑으로는 본당의 바닥이 보인다.
    for k in 0..12 {
        let rot = turn(30.0 * k as f32 + 7.0 * random(k));
        put(out, [KeeCurb0, KeeCurb1][k as usize % 2], hole + rot * Vec3::X * (6.4 + 0.6 * random(k + 40)) + Vec3::Y * (HIGH - 2.6), rot * Quat::from_rotation_y(FRAC_PI_2) * Quat::from_rotation_x(0.2 * random(k + 9)), Vec3::new(2.9, 0.75, 2.0));
    }
    paved(out, &[-12.0, 0.0, 12.0].map(|x| hole + Vec3::new(x, FLOOR, 0.0)), 12.0);
    for side in [-1.0, 1.0] {
        lamp(out, hole + Vec3::new(2.6 * side, FLOOR, 1.4 * side));
    }
}

/// 매 프레임 그리는 장치.
pub fn scene(out: &mut Vec<Instance>, world: &World, _: f32, _: f32) {
    let west = AXIS[ATTIC] + WEST;
    for b in blocks(&world.level, ATTIC).filter(|b| b.center.x > west.x - 0.9 && b.center.z > west.z - 22.0) {
        // 돌지 않는 양 끝은 돌벽이고 도는 것은 널이다.
        clad(out, b, b.half.x == 0.5 && b.rot == Quat::IDENTITY);
    }
}

/// 스위치 `s`에 딸린 이 방의 그림. `age`는 켜진 뒤의 틱이고 꺼져 있으면 없다.
pub fn gear(_: &mut Vec<Instance>, _: &World, _: &Switch, _: Option<f32>, _: f32) {}

/// 이 방의 장치가 바꾸는 빛. 매 프레임 불리고, 방의 날씨에서 처음 값이 온다.
pub fn mood(_: &World, _: f32, _: &mut Mood, _: &mut Vec<Lamp>) {}

/// 방의 구역 밖에 보이는 것. `decor`와 달리 방의 자리에서 잘리지 않는다. 아성의 바깥벽은 `keep::surround`가 이미 그린다.
pub fn beyond(out: &mut Vec<Instance>) {
    // 본당의 바깥벽과, 아성에서 거기로 걸친 지붕틀.
    for k in 0..12 {
        put(out, [KeeWall0, KeeWall3][k % 2], AXIS[ATTIC] + Vec3::Y * GROUND, turn(66.0 + 20.0 * k as f32), Vec3::new(2.15, 2.15, 2.15));
    }
    put(out, VilYard, AXIS[ATTIC] + Vec3::Y * GROUND, Quat::IDENTITY, Vec3::new(5.0, 1.0, 5.0));
    let (low, high) = ([73.0, 65.6], [36.6, 88.0]);
    for k in 0..30 {
        let a = 62.0 + 8.0 * k as f32;
        beam(out, spot(ATTIC, low[0], a, low[1]), spot(ATTIC, high[0], a, high[1]), 2.4);
        for row in 0..14 {
            let t = (row as f32 + 0.5) / 14.0;
            let (r, y) = (low[0] + (high[0] - low[0]) * t, low[1] + (high[1] - low[1]) * t + 0.45);
            let wide = 2.0 * r * 4.05f32.to_radians().tan();
            let pitch = Quat::from_rotation_z(-((high[1] - low[1]) / (low[0] - high[0])).atan());
            put(out, if (k + row) % 2 == 0 { GlaPlank0 } else { GlaPlank1 }, spot(ATTIC, r, a + 4.0, y), turn(a + 4.0) * pitch * Quat::from_rotation_y(std::f32::consts::FRAC_PI_2) * Quat::from_rotation_z(std::f32::consts::PI), Vec3::new(wide, 1.0, 6.4));
        }
    }
}

/// `Event::Cue(8 * 1 + n)`의 소리.
pub const SOUNDS: [super::Sound; 8] = [super::QUIET; 8];

/// `Event::Cue(8 * 1 + n)`이 난 자리에 피는 빛. `n`은 0에서 7까지다.
pub fn cue(_: &mut Vec<Instance>, _: Vec3, _: u8, _: f32, _: u32) {}

/// 사람이 디디는 이 방의 모형. 발밑에 그림이 있는지 재는 시험이 읽는다.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[];

/// 길이 지나지만 `decor`에 발판이 없는 자리. 일부러 끊은 데와 `scene`이 그리는 움직이는 발판이다. 통이 구르는 자리다.
#[cfg(test)]
pub fn bare(p: Vec3) -> bool {
    p.x > AXIS[ATTIC].x + WEST.x - 1.2 && p.z > 40.0
}
