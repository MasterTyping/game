//! 방5 "종탑과 지붕 내리막"의 모습. 자리와 규칙은 `sim::belfry::peal`과 `slope`, 모형은 `assets/scans/bel_peal.py`가 정한다.

use glam::{Mat3, Quat, Vec3};
use sim::World;
use sim::belfry::peal::{BELLS, WIND};
use sim::belfry::{AXIS, CROWN, slope, turn};
#[cfg(test)]
use sim::belfry::{PEAL, WALL, polar};

use super::spiral;
use crate::render::Instance;
use crate::roof::put;
use crate::shapes::Shape::{self, *};

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[(SloRoof, "SloRoof"), (SloRoofB, "SloRoofB"), (SloHead, "SloHead"), (SloPier, "SloPier")];

/// 기둥이 선 땅의 깊이와, 기둥 사이의 지붕 칸 수.
const DEEP: f32 = -13.5;
const APART: usize = 8;

/// 움직이지 않는 것.
pub fn decor(out: &mut Vec<Instance>) {
    let inner = |p: Vec3| sim::belfry::polar(sim::belfry::PEAL, p)[0] < sim::belfry::OUTER + 1.5;
    for (n, [from, to]) in slope::boards().enumerate() {
        let x = (to - from).normalize();
        let z = x.cross(Vec3::Y).normalize();
        let lie = Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z));
        let at = from.midpoint(to);
        put(out, if n % 3 == 1 { SloRoofB } else { SloRoof }, at, lie, Vec3::ONE);
        if n % APART != APART / 2 || inner(at) {
            continue;
        }
        // 골짜기의 바닥에서 쌓은 기둥이 지붕을 인다.
        let level = Quat::from_rotation_y((-x.z).atan2(x.x));
        put(out, SloHead, at - Vec3::Y * 0.55, level, Vec3::ONE);
        let mut top = at.y - 3.2;
        while top > DEEP {
            put(out, SloPier, at.with_y(top), level, Vec3::ONE);
            top -= 8.0;
        }
    }
}

/// 이 방의 길과 장치가 멎은 모습. 탑의 다섯 방(`room`)에 저마다 한 번씩 그려, 이웃 방에서도 보인다. 제 방에서 움직이는 것은 `room`이 제 방이면 빼고 `scene`에서 그린다.
pub fn still(out: &mut Vec<Instance>, room: usize) {
    spiral(out, room, BELLS[0], WIND);
    // 큰 종. 추가 없고 입이 묶였다.
    let foot = AXIS[room] + Vec3::Y * CROWN;
    put(out, BelYoke, foot + Vec3::Y * 5.4, turn(40.0), Vec3::splat(1.5));
    put(out, BelBell, foot + Vec3::Y * 5.4, turn(40.0), Vec3::splat(2.2));
}

/// 매 프레임 그리는 장치.
pub fn scene(_: &mut Vec<Instance>, _: &World, _: f32, _: f32) {}

/// `Event::Cue(8 * 방 + n)`의 소리.
pub const SOUNDS: [super::Sound; 8] = [super::QUIET; 8];

/// `Event::Cue(8 * 방 + n)`이 난 자리에 피는 빛. `n`은 0에서 7까지다.
pub fn cue(_: &mut Vec<Instance>, _: Vec3, _: u8, _: f32, _: u32) {}

/// 사람이 디디는 이 방의 모형. 발밑에 그림이 있는지 재는 시험이 읽는다.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[SloRoof, SloRoofB];

/// 길이 지나지만 `decor`와 `still`에 발판이 없는 자리. 일부러 끊은 데와 `scene`이 그리는 움직이는 발판이다.
#[cfg(test)]
pub fn bare(p: Vec3) -> bool {
    let cut = |g: &[f32; 2]| (0..=12).any(|k| slope::at(g[0] - 0.7 + (g[1] - g[0] + 1.4) * k as f32 / 12.0, 0.0).distance(p) < 0.9);
    polar(PEAL, p)[0] > WALL && slope::GAPS.iter().any(cut)
}
