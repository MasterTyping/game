//! 가시 이랑에서 성가대석의 끝까지 오르는 무너진 길. 모형은 `assets/dressing/choir.py`가 굽고, 자리는 모두 `sim::garden::meadow`의 수에서 잰다.

use std::f32::consts::{FRAC_PI_2, PI};

use glam::{Quat, Vec3};
use sim::garden::meadow::{CHOIR, MOUNDS, PIERS, POOL, SLUICE, STALLS, TWINS, fallen};

use crate::render::Instance;
use crate::shapes::Shape::*;
use crate::theatre::{PROUD, stone};

/// 길의 토막마다 가운데의 x와 윗면의 높이. 깊이의 가운데는 `CHOIR`의 z다.
const ROAD: [(crate::shapes::Shape, f32, f32); 6] = [(NaveW, 152.0, 5.2), (NaveE, 188.0, 5.2), (ChoirW, 213.0, 10.4), (ChoirE, 254.0, 10.4), (ChoirDais, 281.0, 15.6), (ChoirApse, 321.5, 20.8)];

pub fn decor(out: &mut Vec<Instance>, at: f32) {
    let still = Quat::IDENTITY;
    let v = |x: f32, y: f32, z: f32| Vec3::new(at + x, y, z);
    for (shape, x, y) in ROAD {
        stone(out, shape, v(x, y + PROUD, CHOIR.z), still, Vec3::ONE);
    }
    for (n, row) in PIERS.into_iter().enumerate() {
        for [x, high] in row {
            // 끊긴 갈빗대가 길의 가운데로 휜다.
            let (z, turn) = [(-13.0, 0.0), (4.4, PI)][n];
            stone(out, if high > 5.0 { ChoirPier } else { ChoirStub }, v(x, 5.2, z), Quat::from_rotation_y(turn), Vec3::ONE);
        }
    }
    for (n, [x, y, z]) in MOUNDS.into_iter().enumerate() {
        stone(out, NaveMound, v(x, y, z), Quat::from_rotation_y(n as f32 * PI), Vec3::ONE);
    }
    stone(out, ChoirSteps, CHOIR + Vec3::new(at, PROUD, 0.0), still, Vec3::ONE);
    let (top, turn) = fallen();
    stone(out, FallenWall, top + Vec3::X * at, turn, Vec3::ONE);
    stone(out, ChoirStalls, v((STALLS[0] + STALLS[1]) / 2.0, 15.6, -11.0), still, Vec3::ONE);
    stone(out, ChoirRosette, v(272.0, 15.6 + PROUD, -3.5), still, Vec3::ONE);
    stone(out, Aqueduct, POOL + Vec3::new(at, 0.0, 0.0), still, Vec3::ONE);
    // 길을 가로막은 벽들. 폭이 남북이고 앞이 서쪽을 본다.
    let west = Quat::from_rotation_y(-FRAC_PI_2);
    for (shape, x, y) in [(ChoirScreen, SLUICE + 0.4, 10.4), (ChoirScreen, TWINS + 0.4, 20.8), (ShaftWall, 256.7, 10.4), (ShaftMass, 263.0, 10.4), (WestFront, 289.0, 15.6), (ApseEnd, 344.6, 20.8)] {
        stone(out, shape, v(x, y, CHOIR.z), west, Vec3::ONE);
    }
}
