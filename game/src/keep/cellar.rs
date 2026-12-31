//! 방4 "지하실"의 모습. 자리와 규칙은 `sim::keep::cellar`, 모형은 `assets/scans/kee_cellar.py`가 정한다.
// shortcut: 눈금도 침상도 돛천도 없는 빈 방이다, E 갈래가 `kee_cellar`의 모형으로 채운다

use glam::{Quat, Vec3};
use sim::World;
use sim::keep::cellar::{BORE, BORED, HALF, HALLWAY, HIGH, ROOM, SPIRAL, TOP, WELL, gate};
use sim::keep::{AXIS, CELLAR, DOOR, beside, turn};
use sim::level::Switch;

use super::{bored, panels, paved};
use crate::glass::{along, beam, rail};
use crate::hall::{Lamp, Mood};
use crate::render::Instance;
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
            // 앞칸과 이어지는 남쪽의 맨 밑은 트였고, 문이 선 데에는 문틀이 선다.
            if (n, k) != (0, 6) && (n, k) != (0, 5) && (n, k) != (0, 7) && (n, k) != (3, 1) {
                put(out, KeeLining, c + WELL + Vec3::Y * y, turn(a), Vec3::new(8.8 / 13.0, 1.0, 8.8 / 13.0));
            }
        }
    }
    assert!(TOP == 30.0);
    chamber(out, HALLWAY, DOOR);
    let v = |x: f32, z: f32| c + Vec3::new(x, 0.0, z);
    let [[west, east], [north, south]] = HALLWAY;
    panels(out, v(east, north), v(east, south), Vec3::NEG_X, DOOR);
    panels(out, v(west, -24.2), v(west, -19.8), Vec3::X, DOOR);
    panels(out, v(west + 2.0, south), v(-49.3, south), Vec3::NEG_Z, DOOR);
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
}

/// 매 프레임 그리는 장치.
pub fn scene(_: &mut Vec<Instance>, _: &World, _: f32, _: f32) {}

/// 스위치 `s`에 딸린 이 방의 그림. `age`는 켜진 뒤의 틱이고 꺼져 있으면 없다.
pub fn gear(_: &mut Vec<Instance>, _: &World, _: &Switch, _: Option<f32>, _: f32) {}

/// 이 방의 장치가 바꾸는 빛. 매 프레임 불리고, 방의 날씨에서 처음 값이 온다.
pub fn mood(_: &World, _: f32, _: &mut Mood, _: &mut Vec<Lamp>) {}

/// 방의 구역 밖에 보이는 것. `decor`와 달리 방의 자리에서 잘리지 않는다. 아성의 벽과 갱과 밧줄은 `keep::surround`가 이미 그린다.
pub fn beyond(out: &mut Vec<Instance>) {
    // 깔린 돌판 밑의 다진 흙. 계단 밑과 굴의 어귀에서 허공이 보이지 않게 한다.
    put(out, VilYard, AXIS[CELLAR] + WELL - Vec3::Y * 0.12, Quat::IDENTITY, Vec3::new(1.2, 1.0, 1.2));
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
