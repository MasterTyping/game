//! 방2 "빗물 물길"의 모습. 자리와 규칙은 `sim::glass::flume`, 모형은 `assets/scans/gla_flume.py`가 정한다.

use glam::Vec3;
use sim::World;
use sim::level::Switch;
use sim::glass::flume::{BANK, BASIN, CHANNEL, HALF, POOL, RAIL, ROOM, SPILL, WALK, afloat, along, long};
#[cfg(test)]
use sim::glass::polar;
use sim::glass::{AXIS, beside};

use super::{bay, boards, pillar, pool, props, rail, stream};
use crate::hall::{Lamp, Mood};
use crate::render::Instance;
use crate::roof::put;
use crate::shapes::Shape::{self, *};

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[];

/// 물길이 딛고 선 땅.
const GROUND: f32 = -8.0;

/// 움직이지 않는 것.
pub fn decor(out: &mut Vec<Instance>) {
    let axis = AXIS[ROOM];
    boards(out, &RAIL[1..], WALK[2]);
    rail(out, &beside(&RAIL[1..], WALK[2]));
    props(out, &RAIL[1..], WALK[2], 5.0, GROUND);
    // 물길의 두 둑. 헌 들보로 짠 나무 물길이다.
    let course = [&CHANNEL[..], &SPILL[1..]].concat();
    // 물을 담은 널. 밑에서 올려다보인다.
    boards(out, &course.iter().map(|p| *p - Vec3::Y * 0.62).collect::<Vec<_>>(), HALF + 0.2);
    for side in [1.0, -1.0] {
        let bank = beside(&course, side * (HALF + BANK[0] / 2.0));
        for pair in bank.iter().step_by(4).copied().collect::<Vec<_>>().windows(2).skip(1) {
            for (y, thick) in [(BANK[1] - 0.2, 1.5), (-0.25, 1.4), (-0.65, 1.3)] {
                super::beam(out, pair[0] + Vec3::Y * y, pair[1] + Vec3::Y * y, thick);
            }
        }
    }
    props(out, &course[20..].iter().step_by(3).map(|p| *p - Vec3::Y * 0.6).collect::<Vec<_>>(), HALF + 0.7, 6.0, GROUND);
    pillar(out, axis + Vec3::Y * POOL, BASIN + 0.1, POOL - GROUND);
    let (door, inward) = level_end();
    pillar(out, door + inward * 2.4, 4.6, 8.0);
    // 물집의 벽은 떨어진 데의 뒤만 남았다.
    for (n, a) in [120.0f32, 145.0, 170.0, 195.0, 220.0].into_iter().enumerate() {
        let away = sim::glass::turn(a) * Vec3::X;
        bay(out, [2, 1, 0, 1, 2][n], axis + away * 9.6 + Vec3::Y * 7.0, away, 1.0);
        bay(out, 1, axis + away * 9.6 - Vec3::Y * 4.4, away, 1.0);
    }
}

/// 마지막 문과 들어오는 쪽.
fn level_end() -> (Vec3, Vec3) {
    let (at, way) = along(long()[1]);
    (at + way * 6.4, -way)
}

/// 매 프레임 그리는 장치.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, _: f32) {
    let Some(works) = world.level.floor.as_ref().map(|f| &f.glass.flume) else { return };
    pool(out, AXIS[ROOM] + Vec3::Y * (POOL + 0.3), BASIN - 0.2);
    let [calm, end] = long();
    let step = 0.7;
    for k in 0..(end / step) as u32 {
        let far = k as f32 * step;
        let ([a, from], [b, to]) = ([along(far).0, along(far).1], [along(far + step).0, along(far + step).1]);
        // 굽은 데는 부챗살로 잘라 결이 이어진다.
        let bend = from.cross(to).y / step;
        stream(out, [a, b], HALF * 2.0 + 0.1, bend, time * -4.0 + far, if far > calm { 1.0 } else { 0.7 });
    }
    let (at, rot) = afloat(works.gone);
    put(out, GlaBarge, at, rot, Vec3::ONE);
}

/// 스위치 `s`에 딸린 이 방의 그림. 쐐기(`Target`)와 물통(`Basin`)은 통째로 여기서 그린다. `age`는 켜진 뒤의 틱이고 꺼져 있으면 없다. `wheel`은 빛추에서만 오는, 사슬이 나가는 도르래의 자리다.
pub fn gear(_: &mut Vec<Instance>, _: &World, _: &Switch, _: Option<f32>, _: Option<Vec3>, _: f32) {}

/// 이 방의 장치가 바꾸는 빛. 매 프레임 불리고, 방의 날씨에서 처음 값이 온다.
pub fn mood(_: &World, _: f32, _: &mut Mood, _: &mut Vec<Lamp>) {}

/// 방 밖에 보이는 것. `decor`와 달리 방의 자리에서 잘리지 않는다.
pub fn beyond(_: &mut Vec<Instance>) {}

/// `Event::Cue(8 * (방 + 1) + n)`의 소리.
pub const SOUNDS: [super::Sound; 8] = [super::QUIET; 8];

/// `Event::Cue(8 * (방 + 1) + n)`이 난 자리에 피는 빛. `n`은 0에서 7까지다.
pub fn cue(_: &mut Vec<Instance>, _: Vec3, _: u8, _: f32, _: u32) {}

/// 사람이 디디는 이 방의 모형. 발밑에 그림이 있는지 재는 시험이 읽는다.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[GlaPlank0];

/// 길이 지나지만 `decor`에 발판이 없는 자리. 일부러 끊은 데와 `scene`이 그리는 움직이는 발판이다.
#[cfg(test)]
pub fn bare(p: Vec3) -> bool {
    // 첫 웅덩이에서 난간길로 올라서는 데는 물에 잠긴 바닥이다.
    polar(ROOM, p)[0] < 6.5
}
