//! 방5 "밑둥"의 모습. 자리와 규칙은 `sim::keep::foot`과 옛 `heart::isles`, 모형은 `assets/scans/kee_foot.py`가 정한다. 싸움이 세우는 턱도 여기서 그린다.
// shortcut: 네 자리 모두 기둥 위의 돌판이고 저수조의 벽은 아성의 벽을 키운 것이다, F 갈래가 `kee_foot`의 모형으로 바꾼다

use glam::Vec3;
use sim::World;
use sim::heart::isles::{SHORE, WIND};
use sim::keep::duel::LINED;
use sim::keep::{AXIS, FOOT, HOLE, turn};
use sim::level::Switch;

use super::paved;
use crate::glass::{along, facing, pillar};
use crate::hall::{Lamp, Mood};
use crate::models::instance;
use crate::render::{Instance, PLAIN};
use crate::roof::put;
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
pub const DUEL: [super::Sound; 8] = [super::QUIET; 8];

pub fn struck(_: &mut Vec<Instance>, _: Vec3, _: u8, _: f32, _: u32) {}

/// 사람이 디디는 이 방의 모형. 발밑에 그림이 있는지 재는 시험이 읽는다.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[];

/// 길이 지나지만 `decor`에 발판이 없는 자리. 일부러 끊은 데와 `scene`이 그리는 움직이는 발판이다.
#[cfg(test)]
pub fn bare(_: Vec3) -> bool {
    false
}
