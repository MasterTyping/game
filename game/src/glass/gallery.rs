//! 방0 "높은 회랑"의 모습. 자리와 규칙은 `sim::glass::gallery`, 모형은 `assets/scans/gla_gallery.py`가 정한다.

use std::sync::LazyLock;

use glam::Vec3;
use sim::World;
use sim::level::Switch;
use sim::glass::gallery::{ARCH, BACKWARD, BALCONY, BARS, CORNER, HALF, HALL, HIGH, INNER, LATTICE, OPEN, PAIRS, RAMP, WALL, at, group, height, standing};
use sim::glass::{AXIS, GALLERY, beside, spot, turn};

use super::{bay, beam, boards, heap, pool, props, rail, round, tangent, wreck};
use crate::devices;
use crate::hall::{Lamp, Mood};
use crate::models::random;
use crate::render::Instance;
use crate::roof::put;
use crate::shapes::Shape::{self, *};

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[];

/// 두 비탈의 바깥벽. 거울 뒤의 칸은 창이라야 달빛이 든다. 남북이 같지 않게 무너진 데를 따로 둔다.
fn kind(a: f32) -> Option<usize> {
    let phi = (180.0 - a).abs();
    let north = a < 180.0;
    match phi as u32 {
        0..=8 | 165..=180 => None,
        37 | 97 | 67 | 127 => Some(0),
        82 if north => Some(2),
        52 | 112 if !north => Some(2),
        _ => Some(1),
    }
}

fn ramp(side: f32, r: f32, [from, to]: [f32; 2]) -> Vec<Vec3> {
    let count = ((to - from) / 4.0).ceil() as u32;
    (0..=count).map(|k| at(side, from + (to - from) * k as f32 / count as f32, r, 0.0)).collect()
}

/// 난간길의 호.
fn ring(r: f32, [from, to]: [f32; 2], y: f32) -> Vec<Vec3> {
    let count = ((to - from).abs() / 4.0).ceil() as u32;
    (0..=count).map(|k| spot(GALLERY, r, from + (to - from) * k as f32 / count as f32, y)).collect()
}

/// 움직이지 않는 것.
pub fn decor(out: &mut Vec<Instance>) {
    let axis = AXIS[GALLERY];
    // 서쪽 회랑: 널길과 양옆의 벽
    let mut hall = HALL.clone();
    hall.insert(0, hall[0] - (hall[1] - hall[0]).normalize() * 3.0);
    boards(out, &hall, 2.7);
    for (side, end, kinds) in [(2.7, 3, [1, 0, 1, 2, 1, 0]), (-2.7, 5, [0, 1, 2, 1, 0, 1])] {
        for (n, (at, dir)) in super::along(&beside(&hall[..hall.len() - end], side), 4.1).into_iter().enumerate() {
            bay(out, kinds[n % 6], at, -dir.cross(Vec3::Y) * side.signum(), 1.0);
        }
    }
    // 두 비탈과 바깥벽, 우물 쪽 격자
    round(out, axis, WALL[0], |a| height((180.0 - a).abs()), kind);
    boards(out, &ring((CORNER[0][0] + CORNER[0][1]) / 2.0, CORNER[1], 17.97), (CORNER[0][1] - CORNER[0][0]) / 2.0);
    for side in [1.0, -1.0] {
        // 널은 바깥벽까지 닿는다. 규칙의 비탈보다 바깥으로 0.4 넓다.
        boards(out, &ramp(side, RAMP + 0.2, [0.0, 180.0]), HALF + 0.24);
        let count = 21;
        for k in 0..count {
            let phi = OPEN + (176.0 - OPEN) * (k as f32 + 0.5) / count as f32;
            put(out, GlaGrille, at(side, phi, LATTICE[0], 0.0), tangent(180.0 - side * phi), Vec3::new(1.0, if random(k * 7) < 0.2 { 0.985 } else { 1.0 }, 1.0));
            if k % 4 == 0 {
                let post = at(side, OPEN + (176.0 - OPEN) * k as f32 / count as f32, LATTICE[0], 0.0);
                beam(out, post - Vec3::Y * 0.5, post + Vec3::Y * (LATTICE[1] + 0.2), 0.8);
            }
            if k % 4 == 1 && PAIRS.iter().all(|p| (p[2] - phi).abs() > 14.0) {
                // 담쟁이가 밑에서 감아 오른다. 빛추 앞은 비운다.
                put(out, VilIvy, at(side, phi, LATTICE[0] - 0.05, 0.1), tangent(180.0 - side * phi), Vec3::splat(0.9 + 0.5 * random(k + 9)));
            }
        }
        // 비탈을 받치는 까치발. 바깥벽에서 나온다.
        for k in 1..12 {
            let phi = 15.0 * k as f32;
            beam(out, at(side, phi, WALL[0] + 0.2, -0.45), at(side, phi, LATTICE[0] - 0.1, -0.45), 1.0);
            beam(out, at(side, phi, WALL[0], -3.4), at(side, phi, LATTICE[0] + 1.2, -0.6), 0.9);
        }
        // 무너져 뼈만 남은 지붕의 서까래. 가운데는 하늘이다.
        for k in 1..11 {
            let phi = 15.0 * k as f32;
            let long = [3.4, 6.8, 2.2, 7.6, 5.0][k as usize % 5];
            beam(out, at(side, phi, WALL[0], 10.6), at(side, phi, WALL[0] - long, 10.6 + long * 0.55), 1.0);
        }
    }
    let low = ring(LATTICE[0], [180.0 - OPEN, 180.0 + OPEN], 18.0);
    rail(out, &low);
    // 물이 마른 빛우물. 비탈 밑으로 벽이 이어지고 바닥에 빗물이 고였다.
    for n in 0..2 {
        round(out, axis, LATTICE[0] + 0.3, |_| 6.4 - 11.0 * n as f32, |a| Some(usize::from((a as u32 / 15 + n) % 4 != 0)));
    }
    pool(out, axis - Vec3::Y * 4.0, LATTICE[0] + 0.5);
    // 유리막과 창살 위를 막은 돌
    for side in [1.0, -1.0] {
        for [glass, _, _, gate] in PAIRS {
            for phi in [glass, gate] {
                put(out, GlaLintel, at(side, phi, (LATTICE[0] + WALL[0]) / 2.0, HIGH), turn(180.0 - side * phi), Vec3::ONE);
            }
        }
    }
    // 동쪽 홍예와 발코니, 돌아온 층계
    boards(out, &ring(14.6, [-10.0, 10.0], 21.0), 2.7);
    boards(out, &ring((16.9 + BALCONY[1]) / 2.0, [-34.0, 20.0], 21.0), (BALCONY[1] - 16.9) / 2.0);
    for k in 0..12 {
        put(out, GlaGrille, spot(GALLERY, BALCONY[1], -30.0 + 4.36 * k as f32, 21.0), tangent(-30.0 + 4.36 * k as f32), Vec3::ONE);
    }
    for side in [1.0, -1.0] {
        for k in 0..2 {
            put(out, GlaGrille, spot(GALLERY, (WALL[0] + WALL[1]) / 2.0, side * (ARCH[0] + 2.6 + 5.0 * k as f32), 21.0), tangent(side * (ARCH[0] + 2.6 + 5.0 * k as f32)), Vec3::new(1.0, 5.0 / 7.0, 1.0));
        }
    }
    put(out, GlaLintel, spot(GALLERY, 19.0, BARS, 21.0 + HIGH), turn(BARS), Vec3::ONE);
    let flight: Vec<Vec3> = BACKWARD[0][0].iter().copied().filter(|p| p.y < 20.99).collect();
    let flight = [vec![spot(GALLERY, 19.0, 19.0, 21.0)], flight, vec![spot(GALLERY, 19.0, 74.0, 16.0)]].concat();
    boards(out, &flight, 1.8);
    rail(out, &beside(&flight, -1.75));
    props(out, &flight, 1.7, 4.2, -14.0);
    props(out, &ring(19.0, [-30.0, 18.0], 21.0), 2.0, 5.0, -14.0);
    // 창 밑에 떨어진 조각
    for (n, (side, phi)) in [(1.0, 38.5), (-1.0, 66.0), (1.0, 125.0), (-1.0, 98.0), (1.0, 69.0)].into_iter().enumerate() {
        heap(out, n, at(side, phi, 15.4, 0.0), turn(phi * 3.0));
    }
}

/// 발코니에서 보이는 긴 홀과 꺼진 장미창. 옆방의 자리까지 뻗으므로 `surround`가 이 방에서만 놓는다. 무대의 그림을 진짜 자리로 옮겨 온 것이라 이긴 뒤의 무대와 어긋나지 않는다.
pub static HALL_BEYOND: LazyLock<Vec<Instance>> = LazyLock::new(|| {
    let mut all = vec![];
    crate::crystal::ballroom::decor(&mut all);
    let by = Vec3::new(-289.0, 16.0, 0.0) - sim::crystal::ballroom::CENTER;
    all.iter_mut().for_each(|i| i.model.w_axis += by.extend(0.0));
    all.retain(|i| i.model.w_axis.x > -324.0);
    all
});

/// 켜진 빛추 `group`의 도르래에서 격자의 위 테를 타고 창살까지 가는 사슬.
fn hung(out: &mut Vec<Instance>, of: usize, wheel: Vec3) {
    let ends = PAIRS.iter().enumerate().flat_map(|(n, p)| [1.0, -1.0].map(|side| (n, p, side))).find(|&(n, _, side)| group(n, side) == of);
    let Some((_, [_, _, eye, gate], side)) = ends else { return };
    let top = |phi: f32| at(side, phi, LATTICE[0], LATTICE[1] + 0.25);
    let over = at(side, *gate, 14.2, HIGH + 4.1);
    for pair in [wheel, top(*eye), top(*gate), over].windows(2) {
        devices::cord(out, CordChain, pair[0], pair[1], 0.8);
    }
    // 몸통이 우물 쪽으로 나와 있어 격자의 밑동에 까치발로 붙들었다.
    let foot = wheel - Vec3::Y * 2.5;
    beam(out, at(side, *eye, LATTICE[0] + 0.2, 0.0), foot, 0.6);
    beam(out, at(side, *eye, LATTICE[0], 2.6), wheel - Vec3::Y * 0.2, 0.5);
}

/// 매 프레임 그리는 장치.
pub fn scene(out: &mut Vec<Instance>, world: &World, _: f32, _: f32) {
    for (n, [glass, _, _, _]) in PAIRS.into_iter().enumerate() {
        for side in [1.0, -1.0] {
            if !standing(world, n, side) {
                wreck(out, at(side, glass, (LATTICE[0] + WALL[0]) / 2.0, 0.0), turn(180.0 - side * glass), [2.2, HIGH]);
            }
        }
    }
    for g in &world.level.gates {
        let b = &world.level.blocks[g.block];
        put(out, GlaGrate, b.center - Vec3::Y * b.half.y, b.rot, Vec3::new(b.half.x / 2.2, 1.0, 1.0));
        // 돌아온 쪽의 창살은 곁의 권양기가 사슬로 든다.
        if g.group == INNER {
            let top = b.center + Vec3::Y * (b.half.y + 0.1);
            devices::cord(out, CordChain, spot(GALLERY, 19.0, BARS, 21.0 + HIGH + 4.2), top, 0.8);
        }
    }
}

/// 스위치 `s`에 딸린 이 방의 그림. 쐐기(`Target`)와 물통(`Basin`)은 통째로 여기서 그린다. `age`는 켜진 뒤의 틱이고 꺼져 있으면 없다. `wheel`은 빛추에서만 오는, 사슬이 나가는 도르래의 자리다.
pub fn gear(out: &mut Vec<Instance>, _: &World, s: &Switch, _: Option<f32>, wheel: Option<Vec3>, _: f32) {
    if let Some(wheel) = wheel {
        hung(out, s.group, wheel);
    }
}

/// 이 방의 장치가 바꾸는 빛. 매 프레임 불리고, 방의 날씨에서 처음 값이 온다.
pub fn mood(_: &World, _: f32, _: &mut Mood, _: &mut Vec<Lamp>) {}

/// 방 밖에 보이는 것. `decor`와 달리 방의 자리에서 잘리지 않는다.
pub fn beyond(out: &mut Vec<Instance>) {
    out.extend(HALL_BEYOND.iter().cloned());
}

/// `Event::Cue(8 * (방 + 1) + n)`의 소리.
pub const SOUNDS: [super::Sound; 8] = [super::QUIET; 8];

/// `Event::Cue(8 * (방 + 1) + n)`이 난 자리에 피는 빛. `n`은 0에서 7까지다.
pub fn cue(_: &mut Vec<Instance>, _: Vec3, _: u8, _: f32, _: u32) {}

/// 사람이 디디는 이 방의 모형. 발밑에 그림이 있는지 재는 시험이 읽는다.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[];

/// 길이 지나지만 `decor`에 발판이 없는 자리. 일부러 끊은 데와 `scene`이 그리는 움직이는 발판이다.
#[cfg(test)]
pub fn bare(_: Vec3) -> bool {
    false
}
