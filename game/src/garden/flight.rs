//! 처음 풀밭으로 돌아가는 비행: 솟은 바닥, 갈래마다 사슬에 매단 촛불 고리와 덧문, 바람개비와 종의 쇠틀. 모형은 `assets/dressing/meadow.py`가 굽는다.

use std::f32::consts::{FRAC_PI_2, TAU};

use glam::{Quat, Vec3};
use sim::World;
use sim::castle::Place;
use sim::current::Current;
use sim::garden::meadow::perch;
use sim::level::Level;

use crate::dressing::gothic;
use crate::models::{hex, instance};
use crate::render::{Instance, PLAIN};
use crate::shapes::Shape::{self, *};
use crate::theatre::{self, PROUD, stone};

/// 갈라진 뒤 고리가 걸린 데까지의 거리와, 고리의 반지름과 초의 수. `meadow.py`와 같다.
const HUNG: [f32; 2] = [15.0, 12.5];
const RING: f32 = 4.6;
const CANDLES: usize = 15;

fn iron(out: &mut Vec<Instance>, shape: Shape, at: Vec3, turn: Quat) {
    out.push(instance(shape, at, turn, Vec3::ONE, Vec3::splat(1.6).extend(1.0), PLAIN));
}

/// `line`번째 길에 걸린 고리의 자리와 돌아선 쪽. 0은 한 바퀴를 도는 길이다.
fn hung(c: &Current, line: usize) -> (Vec3, Quat) {
    let far = c.fork + HUNG[line];
    let way = c.way(line, far).with_y(0.0).normalize();
    (c.at(line, far), Quat::from_rotation_y((-way.x).atan2(-way.z)))
}

pub fn decor(out: &mut Vec<Instance>, level: &Level, at: f32) {
    let still = Quat::IDENTITY;
    for (shape, x) in [(MeadowDownW, 56.0), (MeadowDownE, 86.0), (MeadowShelf, 110.0)] {
        stone(out, shape, Vec3::new(at + x, PROUD, -11.0), still, Vec3::ONE);
    }
    // 지붕을 받치던 홍예. 비행은 이 밑을 지나고, 도는 고리와 촛불 고리는 그 사이에 있다.
    for (shape, x) in [(FlightRib, 163.0), (FlightRibTorn, 127.5), (FlightRib, 92.0), (FlightRibTorn, 57.0)] {
        stone(out, shape, Vec3::new(at + x, 20.0, -11.0), Quat::from_rotation_y(FRAC_PI_2), Vec3::ONE);
    }
    // 화면이 남쪽에서 북쪽으로 넘어갈 때 맞은편 벽에서 빛나는 장미창
    crate::rooms::rose(out, Vec3::new(at + 112.0, 24.0, 12.6), std::f32::consts::PI, 1.5);
    for (n, c) in level.floor.iter().flat_map(|f| &f.currents).filter(|c| c.flight).enumerate() {
        (0..2).for_each(|line| { let (at, turn) = hung(c, line); iron(out, FlightRing, at, turn) });
        iron(out, FlightYoke, perch(n) + Vec3::X * at, Quat::from_rotation_y(FRAC_PI_2));
        if n % 2 == 1 {
            for (x, y, z) in [(-1.2, 0.0, 2.3), (0.8, 1.1, -2.5), (1.6, 2.4, 3.1)] {
                iron(out, FlightRope, perch(n) + Vec3::new(at + x, y, z), Quat::from_rotation_y(x));
            }
        }
    }
}

/// 지금 흐르는 쪽의 고리에만 불이 켜지고, 종이 여는 갈래는 짧은 쪽을 덧문이 막고 있다.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let Some(floor) = &world.level.floor else { return };
    let color = hex(gothic::style(Place::Garden).lamp);
    for (n, c) in floor.currents.iter().filter(|c| c.flight).enumerate() {
        if c.flow > 0.0 {
            let (at, turn) = hung(c, c.line);
            for k in 0..CANDLES {
                let a = TAU * (k as f32 + 0.5) / CANDLES as f32;
                gothic::flames(out, Cone, at + turn * Vec3::new(RING * a.cos(), RING * a.sin() + 0.86, 0.0), Quat::IDENTITY, Vec3::new(0.3, 0.75, 0.3) * c.flow, color * 1.4);
            }
        }
        if n % 2 == 1 {
            let (at, turn) = hung(c, 1);
            let open = if c.line == 1 { c.swept } else { 1.0 - c.swept };
            for side in [0.0, std::f32::consts::PI] {
                let leaf = turn * Quat::from_rotation_y(side);
                let swing = Quat::from_rotation_y(open * 1.75 * if side == 0.0 { 1.0 } else { -1.0 });
                let hinge = Vec3::X * -(RING - 0.2);
                iron(out, FlightShutter, at + leaf * (hinge - swing * hinge), leaf * swing);
            }
        }
    }
    theatre::winds(out, world, floor, Some(2), time, t);
}
