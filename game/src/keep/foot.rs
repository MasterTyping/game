//! 방5 "밑둥"의 모습. 자리와 규칙은 `sim::keep::foot`과 옛 `heart::isles`, 모형은 `assets/scans/kee_foot.py`가 정한다. 싸움이 세우는 턱도 여기서 그린다.
// shortcut: 네 자리 모두 기둥 위의 돌판이고 저수조의 벽은 아성의 벽을 키운 것이다, F 갈래가 `kee_foot`의 모형으로 바꾼다

use std::f32::consts::TAU;

use glam::{Quat, Vec3};
use sim::World;
use sim::heart::isles::{SHORE, WIND};
use sim::keep::duel::LINED;
use sim::keep::{AXIS, FOOT, HOLE, turn};
use sim::level::Switch;

use super::paved;
use crate::glass::{along, facing, pillar};
use crate::hall::{Lamp, Mood};
use crate::fx;
use crate::models::{hex, instance, random};
use crate::render::{Instance, PLAIN};
use crate::roof::put;
use crate::sound::{BELL, IRON, Note, TAIKO, WIND as HISS, WOOD};
use crate::shapes::Shape::{self, *};

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[];

/// 물낯까지.
const DEEP: f32 = 4.4;

/// 움직이지 않는 것.
pub fn decor(out: &mut Vec<Instance>) {
    let at = AXIS[FOOT] + SHORE[0];
    paved(out, &[at - Vec3::X * SHORE[1].x, at + Vec3::X * SHORE[1].x], SHORE[1].z);
    for (x, z) in [(-3.0, -3.5), (3.0, -3.5), (-3.0, 3.5), (3.0, 3.5)] {
        pillar(out, at + Vec3::new(x, -0.25, z), 1.5, DEEP);
    }
}

/// 매 프레임 그리는 장치.
pub fn scene(out: &mut Vec<Instance>, world: &World, _: f32, _: f32) {
    let floor = world.level.floor.as_ref().expect("층 안이다");
    for piece in floor.stage.pieces.iter().filter(|p| p.part < 1.0) {
        let off = piece.place().1;
        for b in piece.boxes(&world.level) {
            let (top, x) = (b.center + Vec3::Y * b.half.y + off, b.rot * Vec3::X * b.half.x);
            paved(out, &[top - x, top + x], b.half.z);
            // 바람 터는 받침 위에서 도니 기둥이 가운데에만 있다.
            if b.half.min_element() >= 0.0 && b.half.x.min(b.half.z) > 2.6 && b.center.distance(AXIS[FOOT] + WIND) > 20.0 {
                pillar(out, top - Vec3::Y * 0.3, b.half.x.min(b.half.z) * 0.62, DEEP);
            }
        }
    }
    pillar(out, AXIS[FOOT] + WIND - Vec3::Y * 0.4, 9.0, DEEP);
    // 곱자가 그은 ㄱ자 먹줄과, 거기서 올라온 돌 턱.
    for s in floor.fort.duel.sills.iter().flatten() {
        for (mid, half) in s.arms() {
            let way = s.turn * if half.x > half.z { Vec3::X } else { Vec3::Z };
            let long = half.x.max(half.z);
            let drawn = (s.ticks as f32 / LINED as f32 * 2.0).min(1.0);
            let ends = [mid - way * long, mid - way * long + way * 2.0 * long * drawn];
            let line = instance(Box, ends[0].midpoint(ends[1]) + Vec3::Y * 0.03, facing(way), Vec3::new(0.09, 0.02, ends[0].distance(ends[1]).max(0.01)), Vec3::splat(0.02).extend(1.0), PLAIN);
            out.push(line);
            if s.risen() > 0.0 {
                for (n, (at, dir)) in along(&[mid - way * long, mid + way * long], 1.2).into_iter().enumerate() {
                    put(out, if n % 2 == 0 { KeeCurb0 } else { KeeCurb1 }, at - Vec3::Y * (1.0 - s.risen()), facing(dir.cross(Vec3::Y)), Vec3::ONE);
                }
            }
        }
    }
}

/// 스위치 `s`에 딸린 이 방의 그림. `age`는 켜진 뒤의 틱이고 꺼져 있으면 없다.
pub fn gear(_: &mut Vec<Instance>, _: &World, _: &Switch, _: Option<f32>, _: f32) {}

/// 이 방의 장치가 바꾸는 빛. 매 프레임 불리고, 방의 날씨에서 처음 값이 온다.
pub fn mood(_: &World, _: f32, _: &mut Mood, _: &mut Vec<Lamp>) {}

/// 방의 구역 밖에 보이는 것. `decor`와 달리 방의 자리에서 잘리지 않는다. 갱과 밧줄과 맨 밑의 등은 `keep::surround`가 이미 그린다.
pub fn beyond(out: &mut Vec<Instance>) {
    // 저수조를 두른 벽과 낮은 천장. 가운데에 갱이 뚫렸다.
    const WIDE: f32 = 1.88;
    for k in 0..18 {
        put(out, [KeeWall0, KeeWall1, KeeWall3, KeeWall2][k * 3 % 4], AXIS[FOOT] - Vec3::Y * 5.4, turn(20.0 * k as f32), Vec3::splat(WIDE));
        put(out, KeePier, AXIS[FOOT] - Vec3::Y * 5.4, turn(20.0 * k as f32 + 10.0), Vec3::splat(WIDE));
    }
    for (size, down) in [(0.58, 0.0), (0.82, 0.05), (1.15, 0.10), (1.60, 0.15), (2.05, 0.2)] {
        super::ledge(out, AXIS[FOOT] + Vec3::Y * (HOLE + 0.6 - down), size);
    }
}

/// `Event::Cue(8 * 5 + n)`의 소리.
pub const SOUNDS: [super::Sound; 8] = [super::QUIET; 8];

/// `Event::Cue(8 * 5 + n)`이 난 자리에 피는 빛. `n`은 0에서 7까지다.
pub fn cue(_: &mut Vec<Instance>, _: Vec3, _: u8, _: f32, _: u32) {}

/// 그렝이와의 싸움이 알리는 일(`Event::Cue(48 + n)`)의 소리와 빛. G 갈래의 것이다.
pub const DUEL: [super::Sound; 8] = [
    // 곱자의 쇠 발이 돌을 내리친다.
    (0.6, &[Note::new(&TAIKO, 0.0, 0.5, 78.0, 44.0, 0.8), Note::new(&IRON, 0.0, 0.5, 620.0, 590.0, 0.5), Note::new(&WOOD, 0.02, 0.2, 140.0, 90.0, 0.5)]),
    // 쇠가 돌 위를 긁는다.
    (0.4, &[Note::new(&HISS, 0.0, 0.35, 1500.0, 2100.0, 0.5), Note::new(&HISS, 0.3, 0.35, 2000.0, 1400.0, 0.5), Note::new(&IRON, 0.0, 0.3, 940.0, 1010.0, 0.2), Note::new(&IRON, 0.3, 0.3, 1000.0, 920.0, 0.2)]),
    // 먹줄이 퉁겨진다. 팽.
    (0.5, &[Note::new(&WOOD, 0.0, 0.12, 420.0, 300.0, 0.6), Note::new(&BELL, 0.0, 0.5, 196.0, 185.0, 0.6), Note::new(&HISS, 0.0, 0.2, 1800.0, 700.0, 0.3)]),
    // 돌턱이 물을 머금고 밀려 올라온다.
    (0.5, &[Note::new(&TAIKO, 0.0, 0.7, 42.0, 58.0, 0.7), Note::new(&HISS, 0.0, 0.7, 220.0, 420.0, 0.5), Note::new(&WOOD, 0.45, 0.25, 96.0, 70.0, 0.5)]),
    // 온몸으로 턱을 들이받는다.
    (0.65, &[Note::new(&TAIKO, 0.0, 0.9, 66.0, 34.0, 1.0), Note::new(&WOOD, 0.02, 0.35, 120.0, 64.0, 0.7), Note::new(&IRON, 0.05, 0.4, 310.0, 280.0, 0.4), Note::new(&WOOD, 0.24, 0.3, 90.0, 58.0, 0.4)]),
    // 물림쇠가 떨어져 도르래가 멎는다.
    (0.5, &[Note::new(&IRON, 0.0, 0.18, 480.0, 450.0, 0.6), Note::new(&IRON, 0.11, 0.3, 360.0, 340.0, 0.6), Note::new(&WOOD, 0.12, 0.25, 130.0, 92.0, 0.5)]),
    // 덮개돌이 내려앉는다.
    (0.7, &[Note::new(&HISS, 0.0, 0.3, 900.0, 300.0, 0.3), Note::new(&TAIKO, 0.16, 1.2, 52.0, 28.0, 1.0), Note::new(&WOOD, 0.18, 0.5, 84.0, 48.0, 0.7), Note::new(&HISS, 0.3, 0.9, 260.0, 120.0, 0.3)]),
    // 짐에서 돌 하나가 풀려 나간다.
    (0.35, &[Note::new(&WOOD, 0.0, 0.2, 170.0, 120.0, 0.6), Note::new(&HISS, 0.03, 0.35, 380.0, 760.0, 0.4)]),
];

/// 그 일이 난 자리에서 튀는 돌조각과 먼지. 60틱 안에 걷힌다.
pub fn struck(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    use crate::greng::DUST;
    if age >= 50.0 {
        return;
    }
    // (먼지의 수, 퍼지는 거리, 먼지의 크기, 돌조각의 수와 크기, 불티의 수와 빠르기)
    let (puffs, far, size, chips, sparks) = match n {
        0 => (10, 2.4, 1.3, (9, 0.20), (14, 5.0)),
        1 => (5, 1.0, 0.9, (0, 0.0), (10, 3.5)),
        3 => (9, 1.6, 1.3, (6, 0.18), (0, 0.0)),
        4 => (14, 3.0, 1.9, (18, 0.30), (8, 5.0)),
        5 => (6, 1.0, 1.0, (4, 0.14), (12, 4.0)),
        6 => (20, 4.6, 2.4, (16, 0.32), (0, 0.0)),
        7 => (4, 0.8, 1.0, (4, 0.14), (0, 0.0)),
        // 먹줄의 먹가루는 줄을 따라 `greng::line`이 그린다.
        _ => return,
    };
    let p = age / 50.0;
    for k in 0..puffs {
        let luck = random(seed.wrapping_add(k * 13));
        let way = Quat::from_rotation_y((k as f32 + luck) * TAU / puffs as f32) * Vec3::X;
        let spot = at + way * far * (0.25 + 0.75 * luck) * (1.0 - (1.0 - p).powi(3)) + Vec3::Y * (0.2 + 0.9 * p * luck);
        fx::puff(out, spot, size * (0.8 + 0.4 * luck), hex(DUST), (seed.wrapping_add(k), p));
    }
    fx::rubble(out, at, age, chips, 0x8a7a64, seed);
    fx::sparks(out, at, age, sparks, seed);
}

/// 사람이 디디는 이 방의 모형. 발밑에 그림이 있는지 재는 시험이 읽는다.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[];

/// 길이 지나지만 `decor`에 발판이 없는 자리. 일부러 끊은 데와 `scene`이 그리는 움직이는 발판이다.
#[cfg(test)]
pub fn bare(_: Vec3) -> bool {
    false
}
