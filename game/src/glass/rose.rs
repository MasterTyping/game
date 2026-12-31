//! 방4 "장미창 다리"의 모습. 자리와 규칙은 `sim::glass::rose`, 모형은 `assets/scans/gla_rose.py`가 정한다.

use std::f32::consts::PI;

use glam::{Quat, Vec3};
use sim::World;
use sim::level::Switch;
use sim::glass::rose::{PILLARS, STEPS, WIND, WINDOW, bridge, from};
use sim::glass::beside;

use super::{boards, facing, glass, pillar, props, rail};
use crate::crystal::light::{MOONLIGHT, ray};
use crate::fx;
use crate::hall::{Lamp, Mood};
use crate::render::Instance;
use crate::roof::put;
use crate::shapes::Shape::{self, *};

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[];

/// 기둥들이 솟은 바닥.
const GROUND: f32 = -12.0;

/// 창이 열리는 동안 달의 높이(도)가 바뀌는 처음과 끝.
const MOON: [f32; 2] = [34.0, 22.0];
/// 덧창이 다 열리기까지의 틱.
const OPENING: f32 = 60.0;

/// 창이 켜진 정도(0~1).
fn opened(world: &World, t: f32) -> f32 {
    let lit = world.level.floor.as_ref().and_then(|f| f.glass.rose.lit);
    let p = lit.map_or(0.0, |at| ((world.tick.saturating_sub(at) as f32 + t) / OPENING).clamp(0.0, 1.0));
    p * p * (3.0 - 2.0 * p)
}

/// 움직이지 않는 것.
pub fn decor(out: &mut Vec<Instance>) {
    let mut steps = STEPS.clone();
    steps.insert(0, steps[0] + (steps[0] - steps[1]).normalize() * 2.6);
    boards(out, &steps, WIND[1]);
    rail(out, &beside(&STEPS, WIND[1] - 0.1));
    props(out, &steps[..18], WIND[1], 4.0, GROUND);
    for (top, r) in PILLARS {
        pillar(out, top, r, top.y - GROUND);
    }
    boards(out, &bridge(), 1.5);
    props(out, &bridge(), 1.5, 3.4, GROUND);
    pillar(out, from(2, 10.2, 60.0, PILLARS[2].0.y), 3.0, 14.0);
}

/// 꺼졌거나(0.18) 켜진(1) 장미창.
pub fn window(out: &mut Vec<Instance>, moon: f32) {
    let [a, r, y, wide] = WINDOW;
    let at = from(2, r, a, y);
    let rot = facing(PILLARS[2].0.with_y(y) - at);
    let size = Vec3::new(wide / 2.0, wide / 2.0, 4.0);
    put(out, GlaRose, at, rot, size);
    glass(out, GlaRoseGlass, at, rot, size, moon, 0.97);
    // 꽃잎 사이로 하늘이 새지 않게 같은 유리를 반 칸 돌려 뒤에 한 겹 더 끼운다.
    glass(out, GlaRoseGlass, at - rot * Vec3::Z * 0.12, rot * Quat::from_rotation_z(PI / 12.0), size, moon * 0.7, 0.97);
    glass(out, GlaLens, at, rot, Vec3::ONE, moon.max(0.4), 0.8);
    // 창을 이고 선 돌기둥
    pillar(out, at - Vec3::Y * (wide / 2.0 + 0.1), 3.2, y - wide / 2.0 - GROUND);
}

/// 매 프레임 그리는 장치.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let open = opened(world, t);
    window(out, 0.18 + 1.32 * open);
    if open > 0.0 {
        let [a, r, y, wide] = WINDOW;
        let at = from(2, r, a, y);
        fx::sprite(out, at, 1.5, (MOONLIGHT, 0.35 * open), (0, 0.0, 0.0));
        // 꽃잎을 지나 셋째 기둥으로 비껴 드는 달빛. 내려앉은 달과 나란하다.
        let inward = PILLARS[2].0.with_y(y) - at;
        let across = inward.normalize().cross(Vec3::Y);
        for (n, (x, up)) in [(-0.62, -0.10), (-0.34, 0.24), (0.0, -0.36), (0.33, 0.12), (0.60, -0.22)].into_iter().enumerate() {
            let pane = at + across * x * wide / 2.0 + Vec3::Y * up * wide / 2.0;
            let far = (pane.y - PILLARS[2].0.y) / MOON[1].to_radians().tan();
            let foot = (pane + inward.normalize() * far).with_y(PILLARS[2].0.y + 0.05);
            ray(out, pane, foot, 0.62, 0.17 * open, time + n as f32 * 3.0);
        }
    }
    // 뿌리가 든 돌. 네모난 규칙의 돌을 헌 돌바닥으로 덮는다.
    // 저절로 오르내리는 임시의 돌이든 물을 먹는 뿌리(`Level::sprout`)든 같은 그림이다.
    for n in world.level.floor.iter().flat_map(|f| f.movers.iter().map(|m| m.block).chain(f.sprouts.iter().map(|s| s.block))) {
        let b = &world.level.blocks[n];
        let top = b.center + Vec3::Y * b.half.y;
        put(out, GlaCap, top, Quat::IDENTITY, Vec3::new(b.half.x * 1.12, 3.0, b.half.z * 1.12));
        for k in 0..8 {
            put(out, GlaTower, top - Vec3::Y * 1.9, sim::glass::turn(45.0 * k as f32), Vec3::new(b.half.x * 1.05 / 9.0, 0.36, b.half.z * 1.05 / 9.0));
        }
    }
}

/// 스위치 `s`에 딸린 이 방의 그림. 쐐기(`Target`)와 물통(`Basin`)은 통째로 여기서 그린다. `age`는 켜진 뒤의 틱이고 꺼져 있으면 없다. `wheel`은 빛추에서만 오는, 사슬이 나가는 도르래의 자리다.
pub fn gear(_: &mut Vec<Instance>, _: &World, _: &Switch, _: Option<f32>, _: Option<Vec3>, _: f32) {}

/// 이 방의 장치가 바꾸는 빛. 매 프레임 불리고, 방의 날씨에서 처음 값이 온다.
pub fn mood(world: &World, t: f32, mood: &mut Mood, glows: &mut Vec<Lamp>) {
    let open = opened(world, t);
    if open <= 0.0 {
        return;
    }
    // 창 너머의 달이 내려앉아 두 사람의 그림자가 길어진다.
    let turn = Quat::from_axis_angle(mood.sun.cross(Vec3::Y).normalize(), (MOON[0] - MOON[1]).to_radians() * -open);
    mood.sun = turn * mood.sun;
    mood.key *= 1.0 + 0.6 * open;
    // 유리에 머문 달빛이 창 앞의 돌과 사람에게 번진다.
    let [a, r, y, _] = WINDOW;
    glows.push(Lamp { at: from(2, r - 3.0, a, y), radius: 20.0, color: MOONLIGHT * 16.0 * open, seed: 0.0 });
}

/// 방 밖에 보이는 것. `decor`와 달리 방의 자리에서 잘리지 않는다.
pub fn beyond(_: &mut Vec<Instance>) {}

/// `Event::Cue(8 * (방 + 1) + n)`의 소리.
pub const SOUNDS: [super::Sound; 8] = [super::QUIET; 8];

/// `Event::Cue(8 * (방 + 1) + n)`이 난 자리에 피는 빛. `n`은 0에서 7까지다.
pub fn cue(_: &mut Vec<Instance>, _: Vec3, _: u8, _: f32, _: u32) {}

/// 사람이 디디는 이 방의 모형. 발밑에 그림이 있는지 재는 시험이 읽는다.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[];

/// 길이 지나지만 `decor`에 발판이 없는 자리. 일부러 끊은 데와 `scene`이 그리는 움직이는 발판이다.
#[cfg(test)]
pub fn bare(p: Vec3) -> bool {
    // 돌과 언 빛이 잇는 두 틈
    PILLARS.iter().all(|(top, r)| top.with_y(0.0).distance(p.with_y(0.0)) > r - 0.6) && p.x > 62.0 && p.x < 91.0
}
