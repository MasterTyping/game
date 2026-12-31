//! 방4 "지하실"의 모습. 자리와 규칙은 `sim::keep::cellar`, 모형은 `assets/scans/kee_cellar.py`가 정한다.
// shortcut: 눈금도 침상도 돛천도 없는 빈 방이다, E 갈래가 `kee_cellar`의 모형으로 채운다

use glam::{Quat, Vec3};
use sim::World;
use sim::folk::Who;
use sim::keep::cellar::{BARS, BORE, BORED, EARS, HALF, HALLWAY, HIGH, PORCH, ROOM, SPIRAL, TOP, WELL, gate, porch};
use sim::keep::tale::MARKS;
use sim::keep::{AXIS, CELLAR, DOOR, beside, turn};
use sim::level::{Block, Look, Switch};

use super::{bored, clad, panels, paved};
use crate::glass::{along, beam, boards, rail};
use crate::hall::{Lamp, Mood};
use crate::models::{hex, instance};
use crate::render::{Instance, PLAIN};
use crate::roof::put;
use crate::shapes::Shape::{self, *};

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[];

/// 네모난 방의 돌바닥과 널 천장. 자리는 밑둥의 축에서 잰 서쪽과 동쪽, 북쪽과 남쪽 끝이다.
fn chamber(out: &mut Vec<Instance>, [[west, east], [north, south]]: [[f32; 2]; 2], high: f32) {
    let c = AXIS[CELLAR];
    let z = (north + south) / 2.0;
    paved(out, &[c + Vec3::new(west, 0.0, z), c + Vec3::new(east, 0.0, z)], (south - north) / 2.0);
    let count = ((east - west) / 1.0).round();
    for n in 0..count as usize {
        let x = west + (east - west) * (n as f32 + 0.5) / count;
        for k in 0..2 {
            let at = north + (south - north) * (k as f32 + 0.5) / 2.0;
            put(out, if (n + k) % 2 == 0 { GlaPlank0 } else { GlaPlank1 }, c + Vec3::new(x, high + 0.05, at), Quat::from_rotation_y(std::f32::consts::FRAC_PI_2) * Quat::from_rotation_z(std::f32::consts::PI), Vec3::new((south - north) / 2.0, 1.0, 2.2));
        }
        if n % 3 == 1 {
            beam(out, c + Vec3::new(x, high - 0.15, north), c + Vec3::new(x, high - 0.15, south), 1.0);
        }
    }
}

/// 움직이지 않는 것.
pub fn decor(out: &mut Vec<Instance>) {
    let c = AXIS[CELLAR];
    paved(out, &SPIRAL, HALF[0]);
    rail(out, &beside(&SPIRAL, HALF[0] - 0.1));
    // 디딤길은 벽에 박은 짧은 도리에 얹혔다. 기둥을 세우면 밑의 바퀴를 뚫고 내려온다.
    for (at, _) in along(&SPIRAL, 2.2).into_iter().filter(|(p, _)| p.y > 1.0) {
        let outward = (at - c - WELL).with_y(0.0).normalize();
        let under = at - Vec3::Y * 0.5;
        beam(out, under - outward * (HALF[0] - 0.1), under + outward * 2.2, 1.0);
        beam(out, under - outward * 0.5, under + outward * 1.9 - Vec3::Y * 1.6, 0.7);
    }
    for n in 0..4 {
        for k in 0..8 {
            let (a, y) = (45.0 * k as f32, 10.0 * n as f32);
            // 어귀의 동쪽 귀까지 막게 한 칸을 돌려 세우고, 어귀는 널 천장 위부터 막는다.
            let (a, y, tall) = match (n, k) { (0, 7) => (340.0, y, 1.0), (0, 6) => (a, DOOR, 1.0 - DOOR / 10.0), _ => (a, y, 1.0) };
            if (n, k) != (3, 1) {
                put(out, KeeLining, c + WELL + Vec3::Y * y, turn(a), Vec3::new(8.8 / 13.0, tall, 8.8 / 13.0));
            }
        }
    }
    assert!(TOP == 30.0);
    // 윗문의 문간. 네 벽과 널 바닥, 널 천장이 있고, 그 위는 나선의 속벽이 이어진다.
    let walls = porch();
    let inside = walls.iter().map(|w| w[0]).sum::<Vec3>() / 4.0;
    for [from, to] in walls {
        let ahead = (to - from).cross(Vec3::Y).normalize();
        panels(out, from, to, if ahead.dot(inside - from) > 0.0 { ahead } else { -ahead }, PORCH);
    }
    let [near, far] = [walls[0][0].midpoint(walls[3][1]), walls[2][0].midpoint(walls[2][1])];
    let (near, far) = (near + (near - far).normalize() * 0.6, far + (far - near).normalize() * 0.2);
    boards(out, &[near - Vec3::Y * 0.32, far - Vec3::Y * 0.32], 7.0);
    boards(out, &[near + Vec3::Y * PORCH, far + Vec3::Y * PORCH], 7.0);
    put(out, KeeLining, c + WELL + Vec3::Y * (TOP + PORCH), turn(45.0), Vec3::new(8.8 / 13.0, 1.0 - PORCH / 10.0, 8.8 / 13.0));
    chamber(out, HALLWAY, DOOR);
    let v = |x: f32, z: f32| c + Vec3::new(x, 0.0, z);
    let [[west, east], [north, south]] = HALLWAY;
    panels(out, v(east, north), v(east, south), Vec3::NEG_X, DOOR);
    panels(out, v(west, -24.2), v(west, -19.8), Vec3::X, DOOR);
    panels(out, v(west + 2.0, south), v(-49.3, south), Vec3::NEG_Z, DOOR);
    // 어귀의 귀는 두 쪽에서 다 보인다.
    for ear in EARS {
        let [from, to] = ear.map(|[x, z]| v(x, z));
        let ahead = (to - from).cross(Vec3::Y).normalize();
        panels(out, from, to, ahead, DOOR);
        panels(out, to, from, -ahead, DOOR);
    }
    let lid: Vec<Vec3> = BORED[1..9].iter().map(|p| *p + Vec3::Y * (BORE + 0.2)).collect();
    boards(out, &lid, 2.9);
    // 어귀 위의 인방. 앞칸의 천장이 굴보다 높다.
    beam(out, v(-56.3, -20.4) + Vec3::Y * (BORE + 0.35), v(-54.6, -15.6) + Vec3::Y * (BORE + 0.35), 2.0);
    // shortcut: 키 눈금은 숯으로 그은 여덟 줄뿐이다, E 갈래가 `kee_cellar`의 벽으로 바꾼다
    for n in 0..8 {
        let at = c + MARKS.with_y(1.52 + 0.34 * n as f32 / 7.0) + Vec3::X * 0.02 * (n % 3) as f32;
        out.push(instance(Box, at, Quat::IDENTITY, Vec3::new(0.42 + 0.05 * (n % 2) as f32, 0.012, 0.012), Vec3::splat(0.015).extend(1.0), PLAIN));
        out.push(instance(Box, at + Vec3::X * 0.34, Quat::from_rotation_z(0.2), Vec3::new(0.012, 0.03, 0.012), Vec3::splat(0.015).extend(1.0), PLAIN));
    }
    paved(out, &BORED, HALF[1]);
    bored(out, &BORED[6..], HALF[1], BORE);
    paved(out, &gate(), HALF[2]);
    bored(out, &gate()[8..], HALF[2], BORE);
    chamber(out, ROOM, HIGH);
    let [[west, east], [north, south]] = ROOM;
    panels(out, v(west, north), v(west, south), Vec3::X, HIGH);
    panels(out, v(west, north), v(east, north), Vec3::Z, HIGH);
    panels(out, v(west, south), v(east, south), Vec3::NEG_Z, HIGH);
    panels(out, v(east, north), v(east, -28.8), Vec3::NEG_X, HIGH);
    panels(out, v(east, -25.2), v(east, south), Vec3::NEG_X, HIGH);
    // 굴의 천장이 방보다 낮다. 그 위도 막는다.
    let lintel = Vec3::Y * (BORE - 0.1);
    panels(out, v(east, -28.8) + lintel, v(east, -25.2) + lintel, Vec3::NEG_X, HIGH - BORE + 0.1);
}

/// 매 프레임 그리는 장치.
pub fn scene(out: &mut Vec<Instance>, world: &World, _: f32, _: f32) {
    // 빗장 문. 네 토막을 다 듣기 전에는 닫혀 있고, 열리면 굴 쪽 벽에 붙어 선다.
    // shortcut: 널로 싼 문짝이 툭 열린다, E 갈래가 묻힌 빗장과 깨는 동작으로 바꾼다
    let works = &world.level.floor.as_ref().expect("층 안이다").fort.cellar;
    let [west, east] = BARS;
    let wide = east - west;
    let hinge = AXIS[CELLAR] + Vec3::new(west, 0.0, HALLWAY[1][1] + 0.1);
    let turned = Quat::from_rotation_y(if works.back { -1.22 } else { 0.0 });
    let leaf = |x: f32, y: f32, z: f32| hinge + turned * Vec3::new(x, y, z);
    let door = Block { center: leaf(wide / 2.0, DOOR / 2.0, 0.0), half: Vec3::new(wide / 2.0, DOOR / 2.0, 0.08), rot: turned, look: Look::Stage };
    clad(out, &door, false);
    for y in [0.7, 2.1, 3.6] {
        beam(out, leaf(0.1, y, -0.16), leaf(wide - 0.1, y, -0.16), 0.7);
    }
}

/// 스위치 `s`에 딸린 이 방의 그림. `age`는 켜진 뒤의 틱이고 꺼져 있으면 없다.
pub fn gear(_: &mut Vec<Instance>, _: &World, _: &Switch, _: Option<f32>, _: f32) {}

/// 이 방의 장치가 바꾸는 빛. 매 프레임 불리고, 방의 날씨에서 처음 값이 온다.
pub fn mood(world: &World, _: f32, _: &mut Mood, glows: &mut Vec<Lamp>) {
    // 마주 선 이들의 허리에 달린 등이 서로의 얼굴을 비춘다.
    if world.talk.is_some() && let Some(s) = world.folk.iter().find(|s| s.who == Who::Jangyeo) && world.players.iter().flatten().any(|p| p.pos.distance(s.feet) < 12.0) {
        glows.push(Lamp { at: s.feet + s.facing * 1.7 + Vec3::Y * 1.5, radius: 6.0, color: hex(0xffc98a) * 3.4, seed: 5.0 });
    }
}

/// 방의 구역 밖에 보이는 것. `decor`와 달리 방의 자리에서 잘리지 않는다. 아성의 벽과 갱과 밧줄은 `keep::surround`가 이미 그린다.
pub fn beyond(out: &mut Vec<Instance>) {
    // 깔린 돌판 밑의 다진 흙. 계단 밑과 굴의 어귀에서 허공이 보이지 않게 한다.
    put(out, VilYard, AXIS[CELLAR] + WELL - Vec3::Y * 0.7, Quat::IDENTITY, Vec3::new(1.2, 1.0, 1.2));
}

/// `Event::Cue(8 * 4 + n)`의 소리.
pub const SOUNDS: [super::Sound; 8] = [super::QUIET; 8];

/// `Event::Cue(8 * 4 + n)`이 난 자리에 피는 빛. `n`은 0에서 7까지다.
pub fn cue(_: &mut Vec<Instance>, _: Vec3, _: u8, _: f32, _: u32) {}

/// 사람이 디디는 이 방의 모형. 발밑에 그림이 있는지 재는 시험이 읽는다.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[];

/// 길이 지나지만 `decor`에 발판이 없는 자리. 일부러 끊은 데와 `scene`이 그리는 움직이는 발판이다.
#[cfg(test)]
pub fn bare(_: Vec3) -> bool {
    false
}
