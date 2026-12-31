//! 방5 "종탑과 지붕 내리막"의 모습. 자리와 규칙은 `sim::belfry::peal`과 `slope`, 모형은 `assets/scans/bel_peal.py`가 정한다.

use glam::{Mat3, Quat, Vec3};
use sim::World;
use sim::belfry::slope;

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
        let turn = Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z));
        let at = from.midpoint(to);
        put(out, if n % 3 == 1 { SloRoofB } else { SloRoof }, at, turn, Vec3::ONE);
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

/// 매 프레임 그리는 장치.
pub fn scene(_: &mut Vec<Instance>, _: &World, _: f32, _: f32) {}

/// `Event::Cue(8 * 방 + n)`의 소리.
pub const SOUNDS: [super::Sound; 8] = [super::QUIET; 8];

/// `Event::Cue(8 * 방 + n)`이 난 자리에 피는 빛. `n`은 0에서 7까지다.
pub fn cue(_: &mut Vec<Instance>, _: Vec3, _: u8, _: f32, _: u32) {}
