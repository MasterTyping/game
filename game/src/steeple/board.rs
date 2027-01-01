//! 방 0 "긴 밥상"의 모습. 자리와 규칙은 `sim::steeple::board`, 모형은 `assets/scans/ste_board.py`가 정한다.

use glam::{Quat, Vec3};
use sim::World;
use sim::level::{Level, Look, Switch};
use sim::steeple::board::{BOWLS, CELL, DEEP, DOOR, GULF, GULFS, HALF, HUBS, LONG, MID, OVEN, QUAY, SHOULDER, SIDE, WALL, WIDE, at, measure};
use sim::steeple::{BOARD, SPANS};
use sim::throne::steps::PART;

use super::{TIER, deck, knock, moving, row, slab};
use crate::devices::cord;
use crate::glass::{beam, pillar};
use crate::hall::{Lamp, Mood};
use crate::models::hex;
use crate::render::Instance;
use crate::roof::put;
use crate::shapes::Shape::{self, *};
use crate::worn;


/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[];

/// 상의 `s`에서 가는 쪽이 +x인 각도.
fn way(side: usize, s: f32) -> Quat {
    let way = at(side, s + 0.01, 0.0) - at(side, s - 0.01, 0.0);
    Quat::from_rotation_y((-way.z).atan2(way.x))
}

/// 널 한 판의 길이. 굽이의 바깥으로 도는 상에서는 바깥 가장자리까지 덮게 길다.
fn long(side: usize, s: f32) -> f32 {
    PART * if (s <= LONG / 2.0) == (side == 0) { (MID + SIDE + WIDE / 2.0) / MID } else { 1.04 }
}

/// 움직이지 않는 것.
// shortcut: 길과 벽만 공통 연장으로 세운 바탕이다, 밥상을 짓는 갈래가 상다리와 화덕과 홍예를 제 모형으로 바꾼다
pub fn decor(out: &mut Vec<Instance>, _level: &Level) {
    let v = Vec3::new;
    let [west, east] = SPANS[BOARD];
    let low = DEEP.min(-TIER);
    for (from, to, ahead) in [(v(west, low, -WALL), v(east, low, -WALL), Vec3::Z), (v(west, low, WALL), v(east, low, WALL), Vec3::NEG_Z)] {
        row(out, [from, to], ahead, 3);
    }
    for (x, ahead) in [(west, Vec3::X), (east, Vec3::NEG_X)] {
        for (from, to) in [(-WALL, -super::BAY / 2.0), (super::BAY / 2.0, WALL)] {
            row(out, [v(x, low, from), v(x, low, to)], ahead, 3);
        }
        // 문의 칸은 `doors`가 그린다.
        for y in [low, TIER] {
            row(out, [v(x, y, -super::BAY / 2.0), v(x, y, super::BAY / 2.0)], ahead, 1);
        }
    }
    // 밑의 젖은 흙바닥과 지붕보.
    put(out, VilYard, v((west + east) / 2.0, DEEP - 0.1, 0.0), Quat::IDENTITY, v(1.3, 0.3, 1.3));
    for n in 0..9 {
        let x = west + 6.0 + 10.75 * n as f32;
        beam(out, v(x, 11.0, -WALL), v(x, 11.0, WALL), 2.0);
        for s in [-1.0, 1.0] {
            beam(out, v(x, 6.0, s * WALL), v(x, 11.0, s * (WALL - 6.0)), 1.4);
            beam(out, v(x, 11.2, s * (WALL - 2.0)), v(x, 17.5, 0.0), 1.6);
        }
    }
    for z in [-14.0, -7.0, 0.0, 7.0, 14.0f32] {
        beam(out, v(west, 17.5 - z.abs() * 0.33, z), v(east, 17.5 - z.abs() * 0.33, z), 1.2);
    }
    for (n, hub) in HUBS.into_iter().enumerate() {
        pillar(out, hub + Vec3::Y * SHOULDER, OVEN, SHOULDER - DEEP);
        // 첫 굴뚝은 무너졌고 둘째 것은 지붕까지 선다.
        pillar(out, hub + Vec3::Y * [7.5, 17.0][n], 4.2, [2.9, 12.4][n]);
    }
    // 두 둑: 상의 머리에 맞춰 비스듬히 끝난다.
    let lean = v(HALF.cos(), 0.0, -HALF.sin());
    for turned in [false, true] {
        let flip = |p: Vec3| if turned { v(DOOR[0].x + DOOR[1].x - p.x, p.y, -p.z) } else { p };
        slab(out, flip(v(4.0, 0.0, 0.0)) - Vec3::Y * 0.01, Quat::IDENTITY, [8.0, 18.0]);
        slab(out, flip(v(QUAY, 0.0, 0.0) - lean * 7.0), Quat::from_rotation_y(HALF), [14.0, 16.0]);
    }
    for (side, from, to) in [(0, 0.0, CELL), (1, 0.0, CELL), (0, GULFS[0], GULFS[0] + GULF), (1, GULFS[1], LONG)] {
        for n in 0..((to - from) / PART) as usize {
            let s = from + (n as f32 + 0.5) * PART;
            slab(out, at(side, s, 0.0), way(side, s), [long(side, s), WIDE]);
        }
    }
    // 상다리. 널이 아직 없는 데에도 서 있어 길이 어디로 갈지 보인다.
    for (side, k) in (0..2).flat_map(|side| (0..=20).map(move |k| (side, k as f32 * LONG / 20.0))) {
        for by in [-WIDE / 2.0 + 0.3, WIDE / 2.0 - 0.3] {
            let top = at(side, k, by) - Vec3::Y * 0.5;
            beam(out, top.with_y(DEEP), top, 1.0);
        }
        beam(out, at(side, k, -WIDE / 2.0) - Vec3::Y * 0.6, at(side, k, WIDE / 2.0) - Vec3::Y * 0.6, 0.9);
    }
    deck(out, &[BOWLS[0] - Vec3::Y * 0.01, BOWLS[0] + Vec3::X * 0.5], 0.4);
    BOWLS.iter().for_each(|&at| put(out, WellBowl, at, Quat::IDENTITY, Vec3::splat(1.6)));
}

/// 매 프레임 그리는 장치: 짝이 놓는 널, 건네주는 판, 널이 끊긴 데를 막은 줄.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let floor = world.level.floor.as_ref().expect("층 안이다");
    for (at, rot, size) in moving(floor, BOARD, [PART, WIDE], t) {
        let side = usize::from(measure(0, at).1.abs() > WIDE / 2.0);
        slab(out, at, rot, [long(side, measure(side, at).0), size[1]]);
    }
    for ferry in floor.throne.lanes.iter().filter_map(|l| l.ferry.as_ref()) {
        let set = &floor.sets[ferry.set];
        for &(n, middle, rot) in &set.blocks {
            let b = &world.level.blocks[n];
            if b.look == Look::Stage {
                let (at, rot) = set.place(t, (middle, rot));
                slab(out, at + rot * Vec3::Y * b.half.y, rot, [b.half.x * 2.0, WIDE]);
            }
        }
    }
    // 끊긴 데를 막은 줄. 말뚝 둘 사이에 두 가닥이 걸렸다.
    for (side, s) in floor.steeple.board.edge.iter().enumerate().filter_map(|(side, e)| e.map(|s| (side, s))) {
        let ends = [-1.0, 1.0].map(|by| at(side, s, by * (WIDE / 2.0 - 0.15)));
        ends.iter().for_each(|&p| beam(out, p - Vec3::Y * 0.3, p + Vec3::Y * 1.15, 0.55));
        for y in [0.55, 1.0] {
            let low = ends[0].midpoint(ends[1]) + Vec3::Y * (y - 0.12);
            ends.iter().for_each(|&p| cord(out, CordRope, p + Vec3::Y * y, low, 1.0));
        }
    }
    // 둘째 화덕에는 볕뉘가 국을 데운 불이 있다.
    for (n, s) in [-0.5, 0.0, 0.5].into_iter().enumerate() {
        worn::fire(out, HUBS[1] + Quat::from_rotation_y(s * 0.3) * Vec3::new(0.0, 0.2, OVEN + 0.2), 0.9, 1.0, time, 40 + n as u32);
    }
}

/// 스위치 `s`에 딸린 이 방의 그림. 걸음이 켜는 것은 `scene`의 널이 곧 그림이다.
pub fn gear(_: &mut Vec<Instance>, _: &World, _: &Switch, _: Option<f32>, _: f32) {}

/// 이 방의 장치가 바꾸는 빛. 매 프레임 불리고, 방의 날씨에서 처음 값이 온다.
pub fn mood(_: &World, _: f32, _: &mut Mood, glows: &mut Vec<Lamp>) {
    glows.push(Lamp { at: HUBS[1] + Vec3::new(0.0, 0.8, OVEN + 1.4), radius: 17.0, color: hex(0xff8a3c) * 26.0, seed: 1.0 });
}

/// 알림 0 ~ 4의 그림: 널이 제자리에 닿은 것(0, 1), 길을 다 걸은 것(2), 걷는 발밑(3, 4).
pub fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    if n <= 2 {
        knock(out, at, WIDE / 2.0 - 0.8, age, seed);
    }
}

/// 시험이 이 방의 길로 치는 모형과, 방이 제 모습으로 이미 그린 바닥이라 널을 깔지 않는 데.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[];
#[cfg(test)]
pub fn bare(_: Vec3) -> bool {
    false
}
