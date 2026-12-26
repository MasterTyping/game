//! 바위를 뚫고 판 마른 우물. 굴 벽과 밟는 턱과 우물통의 모형은 `assets/dressing/drywell.py`가 굽고, 자리는 `sim::rooms`의 수에서 잰다.

use std::f32::consts::PI;

use glam::{Quat, Vec3};
use sim::rooms::{NECK, WELL, WELL_SHELVES};

use crate::render::Instance;
use crate::shapes::Shape::*;
use crate::theatre::stone;

pub fn decor(out: &mut Vec<Instance>) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(WELL + x, y, z);
    let still = Quat::IDENTITY;
    let rock = [[WellRockL0, WellRockL1, WellRockL2, WellRockL3], [WellRockM0, WellRockM1, WellRockM2, WellRockM3], [WellRockS0, WellRockS1, WellRockS2, WellRockS3]];
    for (row, shapes) in rock.into_iter().enumerate() {
        for (col, shape) in shapes.into_iter().enumerate() {
            stone(out, shape, v(col as f32 * 22.0 + 11.0, row as f32 * 20.0 + 8.0, -5.2), still, Vec3::ONE);
        }
    }
    // 우물통은 가운데 갱을 곧게 오르다 목에서 동쪽으로 기운다.
    let ([west, _], foot, lean) = NECK;
    let tilt = Quat::from_rotation_z(-lean);
    for n in 0..5 {
        let up = (n as f32 * 12.0 - foot).max(0.0);
        stone(out, WellPipe, v(32.0, n as f32 * 12.0 - up, -5.2) + tilt * Vec3::Y * up, if n < 3 { still } else { tilt }, Vec3::ONE);
    }
    let mut n = 0;
    for ([west, east], y) in WELL_SHELVES {
        let count = ((east - west) / 4.0).round();
        let long = (east - west) / count;
        for k in 0..count as usize {
            let shape = [WellShelfA, WellShelfC, WellShelfB, WellShelfA, WellShelfB][n % 5];
            stone(out, shape, v(west + (k as f32 + 0.5) * long, y, 0.0), still, Vec3::new(long / 4.0, 1.0, 1.0));
            n += 1;
        }
    }
    for (x, count, turn) in [(1.8, 4, still), (86.2, 5, still), (-2.2, 5, still), (90.2, 5, still)] {
        for n in 0..count {
            stone(out, DrySide, v(x, n as f32 * 12.0, -1.0), turn * Quat::from_rotation_y(if x > 40.0 { PI } else { 0.0 }), Vec3::ONE);
        }
    }
    // 처마가 동쪽 단들의 위를 덮고, 그 끝에서 두 바위벽이 기운 목을 이룬다.
    for n in 0..2 {
        stone(out, WellBrow, v(43.0 + n as f32 * 23.2, 48.8, 0.0), still, Vec3::new(0.93, 1.0, 1.0));
    }
    stone(out, WellLip, v(west, foot, 0.0), still, Vec3::ONE);
}
