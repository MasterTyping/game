//! 방4 "장미창 다리"의 모습. 자리와 규칙은 `sim::glass::rose`, 모형은 `assets/scans/gla_rose.py`가 정한다.

use std::f32::consts::PI;

use glam::{Quat, Vec3};
use sim::World;
use sim::glass::rose::{PILLARS, STEPS, WIND, WINDOW, bridge, from};
use sim::glass::beside;

use super::{boards, facing, glass, pillar, props, rail};
use crate::crystal::light::MOONLIGHT;
use crate::fx;
use crate::render::Instance;
use crate::roof::put;
use crate::shapes::Shape::{self, *};

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[];

/// 기둥들이 솟은 바닥.
const GROUND: f32 = -12.0;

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
pub fn scene(out: &mut Vec<Instance>, world: &World, _: f32, _: f32) {
    // shortcut: 셋째 기둥에 사람이 서 있는 동안 켜진다, 거울의 빛이 창에 닿는 규칙이 서면 그것으로 바꾼다.
    let lit = world.players.iter().flatten().any(|p| p.pos.y > PILLARS[2].0.y - 0.5 && p.pos.with_y(0.0).distance(PILLARS[2].0.with_y(0.0)) < 14.0);
    window(out, if lit { 1.0 } else { 0.18 });
    if lit {
        let [a, r, y, _] = WINDOW;
        fx::sprite(out, from(2, r, a, y), 13.0, (MOONLIGHT, 0.22), (0, 0.0, 0.0));
        fx::sprite(out, from(2, r, a, y), 3.0, (MOONLIGHT, 0.6), (0, 0.0, 0.0));
    }
    // 뿌리가 든 돌. 네모난 규칙의 돌을 헌 돌바닥으로 덮는다.
    for m in world.level.floor.iter().flat_map(|f| &f.movers) {
        let b = &world.level.blocks[m.block];
        let top = b.center + Vec3::Y * b.half.y;
        put(out, GlaCap, top, Quat::IDENTITY, Vec3::new(b.half.x * 1.12, 3.0, b.half.z * 1.12));
        for k in 0..8 {
            put(out, GlaTower, top - Vec3::Y * 1.9, sim::glass::turn(45.0 * k as f32), Vec3::new(b.half.x * 1.05 / 9.0, 0.36, b.half.z * 1.05 / 9.0));
        }
    }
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
pub fn bare(p: Vec3) -> bool {
    // 돌과 언 빛이 잇는 두 틈
    PILLARS.iter().all(|(top, r)| top.with_y(0.0).distance(p.with_y(0.0)) > r - 0.6) && p.x > 62.0 && p.x < 91.0
}
