//! 끝 층 "남탑 꼭대기"의 모습. 자리와 규칙은 `sim::summit`, 모형은 `assets/scans/sum_*.py`가 정한다.
//!
//! 여기에는 두 방이 함께 쓰는 것만 둔다: 바깥의 성과 마을, 층이 끝난 뒤의 화면. 방의 모습은 저마다의 파일에 있다.
//! 그림은 `belfry.glb`의 것을 빌리므로 모형의 파일에는 그림이 없다.

pub mod crane;
pub mod ramp;
pub mod stair;
pub mod vale;

use glam::Vec3;
use sim::World;
use sim::camera::Pose;
use sim::castle::Place;
use sim::level::Level;
use sim::summit::{CRANE, DECK, hoist, spot};

use crate::hall::{Lamp, Mood};
use crate::render::Instance;
use crate::shapes::Shape;
use crate::sound::Note;
use crate::works::Works;

/// `shapes::PACKS`에 드는 이 층의 묶음. 맨 앞의 종탑의 재질을 나머지가 이름으로 빌린다. 차례는 `Shape`의 칸과 같다.
pub const FILES: &[(&[u8], &[(Shape, &str)])] = &[
    (include_bytes!("../assets/scans/belfry.glb"), &[]),
    (include_bytes!("../assets/scans/sum_ramp.glb"), ramp::PARTS),
    (include_bytes!("../assets/scans/sum_vale.glb"), vale::PARTS),
    (include_bytes!("../assets/scans/sum_crane.glb"), crane::PARTS),
    (include_bytes!("../assets/scans/sum_stair.glb"), stair::PARTS),
];

/// 모형은 `FILES`에 있어 `kits`는 비었다. 알림의 번호: 0부터 거중기, 12부터 비계, 16부터 내려오는 길이다.
pub const WORKS: Works = Works { kits: &[], standing: &[], plain: &[], jutting: &[], scene, cue, sounds: &SOUNDS };

pub type Sound = (f32, &'static [Note]);
pub const QUIET: Sound = (0.0, &[]);

static SOUNDS: [Sound; 24] = {
    let (mut all, mut n) = ([QUIET; 24], 0);
    while n < 12 {
        all[n] = crane::SOUNDS[n];
        n += 1;
    }
    n = 0;
    while n < 4 {
        all[12 + n] = ramp::SOUNDS[n];
        n += 1;
    }
    n = 0;
    while n < 8 {
        all[16 + n] = stair::SOUNDS[n];
        n += 1;
    }
    all
};

fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    match n {
        0..=11 => crane::cue(out, at, n, age, seed),
        12..=15 => ramp::cue(out, at, n - 12, age, seed),
        16..=23 => stair::cue(out, at, n - 16, age, seed),
        _ => {}
    }
}

/// 지금 그리는 방. 층이 끝나면 사람이 아래 문을 나선 뒤라, 꼭대기의 빈 밧줄을 그린다.
pub fn shown(world: &World) -> Option<usize> {
    if world.place() == Place::Summit && world.finished.is_some() { Some(CRANE) } else { world.room() }
}

/// 이름이 올라가는 `seconds`초째의 화면. 빈 밧줄 두 가닥 앞에 머물다 떠올라, 마감돌 위에 늘어진 밧줄과 그 너머의 마을을 함께 내려다본다.
/// 눈과 보는 데는 저마다 축에서 잰 반지름과 각과 마루에서의 높이다.
pub fn ending(seconds: f32, calm: bool) -> Pose {
    const NEAR: [f32; 7] = [9.4, 352.0, 3.0, 2.0, 215.0, 1.7, 50.0];
    // 더 물러나면 밧줄이 실처럼 가늘어져 널에 묻힌다.
    const OVER: [f32; 7] = [9.0, 60.0, 13.0, 14.8, 180.0, -3.4, 54.0];
    // 흔들림을 줄인 설정에서는 움직이지 않고 자른다.
    let part = if calm { f32::from(seconds > 5.0) } else { sim::camera::smooth(((seconds - 4.0) / 11.0).clamp(0.0, 1.0)) };
    let [near, over] = [NEAR, OVER].map(|[r, a, y, far, side, low, lens]| Pose { lens, ..Pose::new(spot(CRANE, r, a, DECK + y), spot(CRANE, far, side, DECK + low)) });
    near.lerp(over, part)
}

fn works(world: &World) -> &hoist::Works {
    &world.level.floor.as_ref().expect("층 안이다").summit.hoist
}

/// 지금 방의 빛을 고친다.
pub fn mood(world: &World, t: f32, mood: &mut Mood, glows: &mut Vec<Lamp>) {
    let Some(room) = shown(world).filter(|_| world.place() == Place::Summit) else { return };
    // 높은 데라 안개가 발밑에 깔렸다.
    mood.density *= 0.3;
    mood.far = 2200.0;
    if room == CRANE { crane::mood(world, t, mood, glows) } else { stair::mood(world, t, mood, glows) }
}

pub fn decor(out: &mut Vec<Instance>, level: &Level) {
    ramp::decor(out, level);
    crane::decor(out, level);
    stair::decor(out, level);
}

fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let Some(room) = shown(world) else { return };
    if room == CRANE { crane::scene(out, world, time, t) } else { stair::scene(out, world, time, t) }
}

pub fn surround(out: &mut Vec<Instance>, room: usize) {
    vale::surround(out, room);
}

/// 성과 마을의 불빛과 연기. 방에서 멀어 `models::only`가 거른 다음에 부른다.
pub fn windows(out: &mut Vec<Instance>, world: &World) {
    let Some(room) = shown(world).filter(|_| world.place() == Place::Summit) else { return };
    vale::windows(out, world, room, works(world));
}

#[cfg(test)]
mod tests;
