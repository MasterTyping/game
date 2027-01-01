//! 방 2 "등의 방"의 모습. 자리와 규칙은 `sim::steeple::hush`, 모형은 `assets/scans/ste_hush.py`가 정한다.

use glam::{Quat, Vec3};
use sim::World;
use sim::level::{Level, Switch};
use sim::steeple::hush::{DOORS, EYE, TALL, WALL};
use sim::steeple::{AXIS, HUSH, spot};
use sim::throne::listen::{GAPS, HALF, LOW, RISE, STAIRS, TIER as LEDGE, UPPER};
use sim::throne::steps::PART;

use super::{Hole, QUIET, Sound, deck, floorboards, leaf, moving, ring, slab};
use crate::glass::{beam, pillar};
use crate::hall::{Lamp, Mood};
use crate::render::Instance;
use crate::shapes::Shape;


/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[];

/// 옛 듣는 방의 각(북이 0, 동이 +)을 이 층의 각으로 바꾼다.
fn east(a: f32) -> f32 {
    90.0 - a
}

/// 움직이지 않는 것.
// shortcut: 길과 벽만 공통 연장으로 세운 바탕이다, 등의 방을 짓는 갈래가 쇠판과 걸린 등과 둥근 천장을 제 모형으로 바꾼다
pub fn decor(out: &mut Vec<Instance>, _level: &Level) {
    let c = AXIS[HUSH];
    ring(out, HUSH, WALL[0] - 0.18, (LOW - 6.6, 1), &[Hole { at: [0.0, 0.0], sill: None }], false);
    ring(out, HUSH, WALL[0] - 0.18, (0.0, 2), &DOORS.map(|a| Hole { at: [a, leaf(WALL[0])], sill: Some(0.0) }), false);
    floorboards(out, c + Vec3::Y * LOW, [0.0, WALL[1]]);
    // 윗길의 세 토막. 사이의 널은 짝이 놓는다.
    for [from, to] in [[-66.0, GAPS[0][0]], [GAPS[0][1], GAPS[1][0]], [GAPS[1][1], 66.0]] {
        let road: Vec<Vec3> = (0..=12).map(|k| spot(HUSH, UPPER, east(from + (to - from) * k as f32 / 12.0), 0.0)).collect();
        deck(out, &road, (LEDGE[1] - LEDGE[0]) / 2.0);
        for p in road.iter().step_by(2) {
            let away = (*p - c).with_y(0.0).normalize();
            beam(out, (*p - away * 1.9).with_y(LOW), *p - away * 1.9 - Vec3::Y * 0.3, 1.0);
        }
    }
    for s in STAIRS {
        let rot = Quat::from_rotation_y(east(s).to_radians());
        for pair in RISE[1..].windows(2) {
            let [a, b] = [pair[0], pair[1]];
            // 한 단이 한 뼘 남짓이다.
            let steps = ((b.1 - a.1) / 0.27).ceil().max(1.0) as usize;
            for k in 0..steps {
                let part = (k as f32 + 0.5) / steps as f32;
                slab(out, spot(HUSH, a.0 + (b.0 - a.0) * part, east(s), a.1 + (b.1 - a.1) * part), rot, [(b.0 - a.0) / steps as f32 + 0.05, HALF * 2.0]);
            }
        }
        // 디딤널의 두 끝을 문 옆판과, 그 가운데를 바닥에서 받친 기둥.
        for side in [-HALF, HALF].map(|by| rot * Vec3::Z * by) {
            beam(out, spot(HUSH, RISE[1].0 + 0.1, east(s), LOW - 0.1) + side, spot(HUSH, LEDGE[0] + 0.2, east(s), -0.12) + side, 1.5);
            beam(out, spot(HUSH, 15.4, east(s), LOW) + side, spot(HUSH, 15.4, east(s), -1.1) + side, 0.8);
        }
    }
    // 천장: 가운데의 구멍으로 모이는 서까래.
    for a in (0..18).map(|k| k as f32 * 20.0) {
        beam(out, spot(HUSH, WALL[0], a, TALL), spot(HUSH, EYE, a, TALL + 5.0), 1.5);
        beam(out, spot(HUSH, EYE, a, TALL + 5.0), spot(HUSH, EYE, a + 20.0, TALL + 5.0), 1.3);
        for r in [16.0, 10.0] {
            let y = TALL + 5.0 * (WALL[0] - r) / (WALL[0] - EYE);
            beam(out, spot(HUSH, r, a, y), spot(HUSH, r, a + 20.0, y), 1.0);
        }
    }
    // 볕뉘의 등이 놓인 가운데의 받침.
    pillar(out, c + Vec3::Y * (LOW + 1.0), 1.5, 1.0);
}

/// 매 프레임 그리는 장치: 짝이 놓는 윗길의 널.
pub fn scene(out: &mut Vec<Instance>, world: &World, _: f32, t: f32) {
    let floor = world.level.floor.as_ref().expect("층 안이다");
    for (at, rot, size) in moving(floor, HUSH, [PART * 1.1, LEDGE[1] - LEDGE[0]], t) {
        slab(out, at, rot, size);
    }
}

/// 스위치 `s`에 딸린 이 방의 그림.
pub fn gear(_: &mut Vec<Instance>, _: &World, _: &Switch, _: Option<f32>, _: f32) {}

/// 이 방의 장치가 바꾸는 빛. 매 프레임 불리고, 방의 날씨에서 처음 값이 온다.
pub fn mood(_: &World, _: f32, _: &mut Mood, _: &mut Vec<Lamp>) {}

/// `Event::Cue(56 + n)`의 소리.
pub const SOUNDS: [Sound; 8] = [QUIET; 8];

/// `Event::Cue(56 + n)`이 난 자리에 피는 빛. `n`은 0에서 7까지다.
pub fn cue(_: &mut Vec<Instance>, _: Vec3, _: u8, _: f32, _: u32) {}

/// 시험이 이 방의 길로 치는 모형과, 방이 제 모습으로 이미 그린 바닥이라 널을 깔지 않는 데.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[];
#[cfg(test)]
pub fn bare(_: Vec3) -> bool {
    false
}
