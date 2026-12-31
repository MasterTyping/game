//! 방3 "모형 성"의 모습. 자리와 규칙은 `sim::keep::model`, 모형은 `assets/scans/kee_model.py`가 정한다.
// shortcut: 벽도 탁자도 물건도 규칙의 상자를 돌벽과 널로 싼 것이다, D 갈래가 `kee_model`의 모형으로 바꾼다

use std::f32::consts::PI;

use glam::{Quat, Vec3};
use sim::World;
use sim::keep::{MODEL, SPANS, turn};
use sim::level::{Level, Switch};

use super::{blocks, clad, paved};
use crate::hall::{Lamp, Mood};
use crate::render::Instance;
use crate::glass::beam;
use crate::roof::put;
use crate::shapes::Shape::{self, *};

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[];

/// 움직이지 않는 것.
pub fn decor(out: &mut Vec<Instance>, level: &Level) {
    let moving: Vec<usize> = level.floor.iter().flat_map(|f| f.sets.iter()).flat_map(|s| s.blocks.iter().map(|b| b.0)).collect();
    for b in level.blocks.iter().enumerate().filter(|(n, _)| !moving.contains(n)).map(|b| b.1).filter(|b| blocks(level, MODEL).any(|own| std::ptr::eq(own, *b))) {
        if b.half.y <= 0.6 {
            let x = b.rot * Vec3::X * b.half.x;
            let top = b.center + Vec3::Y * b.half.y;
            paved(out, &[top - x, top + x], b.half.z);
        } else {
            clad(out, b, true);
        }
    }
}

/// 매 프레임 그리는 장치.
pub fn scene(out: &mut Vec<Instance>, world: &World, _: f32, _: f32) {
    let floor = world.level.floor.as_ref().expect("층 안이다");
    floor.heart.model.sets.iter().flat_map(|&n| &floor.sets[n].blocks).for_each(|b| clad(out, &world.level.blocks[b.0], false));
}

/// 스위치 `s`에 딸린 이 방의 그림. `age`는 켜진 뒤의 틱이고 꺼져 있으면 없다.
pub fn gear(_: &mut Vec<Instance>, _: &World, _: &Switch, _: Option<f32>, _: f32) {}

/// 이 방의 장치가 바꾸는 빛. 매 프레임 불리고, 방의 날씨에서 처음 값이 온다.
pub fn mood(_: &World, _: f32, _: &mut Mood, _: &mut Vec<Lamp>) {}

/// 방의 구역 밖에 보이는 것. `decor`와 달리 방의 자리에서 잘리지 않는다. 아성의 벽과 갱과 밧줄은 `keep::surround`가 이미 그린다.
pub fn beyond(out: &mut Vec<Instance>) {
    // 모형 성이 든 큰 광. 헌 돌벽과 들보, 널 지붕이 방을 덮는다.
    // shortcut: 네모난 광의 벽에 아성의 둥근 벽 조각을 세웠다, D 갈래가 제 벽으로 바꾼다
    let [west, east] = [SPANS[MODEL][0] - 6.0, SPANS[MODEL][1] + 6.0];
    let [north, south] = [-42.0, 42.0];
    let stand = |out: &mut Vec<Instance>, at: Vec3, a: f32, n: usize| {
        for tier in 0..2 {
            let y = Vec3::Y * (14.0 * tier as f32 - 1.0);
            put(out, [KeeWall0, KeeWall1, KeeWall3, KeeWall2][(n * 3 + tier) % 4], at + y - turn(a) * Vec3::X * 34.0, turn(a), Vec3::ONE);
        }
        put(out, KeePier, at - turn(a) * Vec3::X * 34.0 + turn(a + 90.0) * Vec3::X * 5.9 - Vec3::Y, turn(a), Vec3::new(1.0, 2.0, 1.0));
    };
    // 탁자와 모형 밖의 다진 흙바닥
    put(out, VilYard, Vec3::new((west + east) / 2.0, -0.75, 0.0), Quat::IDENTITY, Vec3::new((east - west) / 80.0, 1.0, 1.1));
    let count = ((east - west) / 11.6).ceil();
    for n in 0..count as usize {
        let x = west + (east - west) * (n as f32 + 0.5) / count;
        stand(out, Vec3::new(x, 0.0, north), 90.0, n);
        stand(out, Vec3::new(x, 0.0, south), 270.0, n + 2);
        beam(out, Vec3::new(x + 5.8, 25.6, north), Vec3::new(x + 5.8, 25.6, south), 2.6);
        for z in [north, south] {
            beam(out, Vec3::new(x + 5.8, 17.0, z), Vec3::new(x + 5.8, 25.2, z * 0.78), 1.8);
        }
        for k in 0..24 {
            let z = north + (south - north) * (k as f32 + 0.5) / 24.0;
            put(out, if (n + k) % 2 == 0 { GlaPlank0 } else { GlaPlank1 }, Vec3::new(x, 26.4, z), Quat::from_rotation_z(PI), Vec3::new(11.7, 1.0, 7.8));
        }
    }
    let count = ((south - north) / 11.6).ceil();
    for n in 0..count as usize {
        let z = north + (south - north) * (n as f32 + 0.5) / count;
        stand(out, Vec3::new(west, 0.0, z), 180.0, n);
        stand(out, Vec3::new(east, 0.0, z), 0.0, n + 1);
    }
}

/// `Event::Cue(8 * 3 + n)`의 소리.
pub const SOUNDS: [super::Sound; 8] = [super::QUIET; 8];

/// `Event::Cue(8 * 3 + n)`이 난 자리에 피는 빛. `n`은 0에서 7까지다.
pub fn cue(_: &mut Vec<Instance>, _: Vec3, _: u8, _: f32, _: u32) {}

/// 사람이 디디는 이 방의 모형. 발밑에 그림이 있는지 재는 시험이 읽는다.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[];

/// 길이 지나지만 `decor`에 발판이 없는 자리. 일부러 끊은 데와 `scene`이 그리는 움직이는 발판이다.
#[cfg(test)]
pub fn bare(_: Vec3) -> bool {
    false
}
