//! 꼭대기에서 내려다보이는 골짜기: 바위산이 두른 땅, 등을 켠 마을, 그리고 지나온 층들이 모인 성. 모형은 `assets/scans/sum_vale.py`가, 땅의 셈은 `vale_land.py`가 정한다.
//!
//! 땅은 그림에 볕과 그림자를 구워 두었다. `weather.rs`의 `CLEAR`에서 해의 쪽이나 `HOMES`를 바꾸면 땅도 다시 굽는다.

use std::f32::consts::FRAC_PI_2;

use glam::{Quat, Vec3};
use sim::World;
use sim::summit::{AXIS, RISE, hoist};

use crate::fx;
use crate::models::{hex, instance, random};
use crate::render::{Instance, PLAIN};
use crate::roof::put;
use crate::shapes::Shape::{self, *};

pub const PARTS: &[(Shape, &str)] = &[
    (SumNear0, "SumNear0"),
    (SumNear1, "SumNear1"),
    (SumNear2, "SumNear2"),
    (SumNear3, "SumNear3"),
    (SumFar0, "SumFar0"),
    (SumFar1, "SumFar1"),
    (SumFar2, "SumFar2"),
    (SumFar3, "SumFar3"),
    (SumFar4, "SumFar4"),
    (SumFar5, "SumFar5"),
    (SumFar6, "SumFar6"),
    (SumFar7, "SumFar7"),
    (SumWoods, "SumWoods"),
    (SumChurch, "SumChurch"),
    (SumHalls, "SumHalls"),
    (SumShaft, "SumShaft"),
];

/// 마을 바닥의 높이. `vale_land.py`의 `FLOOR`에서 마을 언저리를 잰 것이다.
const VILLAGE: f32 = -4.6;
/// 성에서 불이 켜진 창: 본당의 높은 회랑, 가로칸, 옛 성의 큰집, 북탑.
const HALLS: [[f32; 3]; 6] = [[58.5, 33.0, -37.6], [113.5, 33.0, -37.6], [92.0, 27.0, -16.6], [193.0, 15.0, -46.6], [6.3, 40.0, -79.0], [71.0, 46.0, -169.0]];

/// 성의 바닥에서 잰 자리를 방의 자리로 옮긴다.
fn at(room: usize, [x, y, z]: [f32; 3]) -> Vec3 {
    AXIS[room] + Vec3::new(x, y - RISE, z)
}

pub fn surround(out: &mut Vec<Instance>, room: usize) {
    for (shape, _) in PARTS {
        put(out, *shape, at(room, [0.0; 3]), Quat::IDENTITY, Vec3::ONE);
    }
    // 우물 마당의 네 덮개가 다 열렸다.
    for (n, shape) in [WellCover, WellCoverB, WellCoverC, WellCoverB].into_iter().enumerate() {
        let turn = Quat::from_rotation_y((n as f32 + 0.5) * FRAC_PI_2);
        put(out, shape, at(room, [0.0, 50.6, -48.0]) + turn * Vec3::X * 20.4, turn * Quat::from_rotation_z(-2.5), Vec3::splat(1.15));
    }
    for (n, &(x, z, turn, kind)) in HOMES.iter().enumerate() {
        let (foot, turn) = (at(room, [x, VILLAGE, z]), Quat::from_rotation_y(turn.to_radians()));
        if kind == 3 {
            // 마을의 교회와, 1층에서 처음 오른 종탑.
            put(out, VilChurch, foot, turn, Vec3::splat(1.25));
            put(out, VilTower, foot + turn * Vec3::new(13.5, 0.0, 4.0), turn, Vec3::splat(1.1));
            continue;
        }
        let tone = Vec3::new(1.20, 1.06, 0.86) * (0.80 + 0.35 * random(n as u32 * 7 + 61100));
        out.push(instance([SteCot0, SteCot1, SteCot2][kind], foot, turn, Vec3::splat(1.35), tone.extend(1.0), PLAIN));
    }
}

/// 불이 켜진 창과 크기, 꺼지는 차례. 남탑에서 가까운 집부터고 한집의 불은 함께 꺼진다.
fn panes() -> &'static [([f32; 3], f32, u32)] {
    static ALL: std::sync::LazyLock<Vec<([f32; 3], f32, u32)>> = std::sync::LazyLock::new(|| {
        let far = |p: Vec3| p.length() as u32;
        let mut all: Vec<_> = HALLS.iter().map(|p| (*p, 2.4, far(Vec3::from(*p)))).collect();
        for (n, &(x, z, turn, kind)) in HOMES.iter().enumerate() {
            let turn = Quat::from_rotation_y(turn.to_radians());
            // 앞의 창 하나와 문 앞의 등 하나.
            for (k, off) in [Vec3::new(1.8, 2.6, if kind == 3 { 11.0 } else { 4.6 }), Vec3::new(-2.6, 2.2, if kind == 3 { 12.0 } else { 6.4 })].into_iter().enumerate() {
                let p = Vec3::new(x, VILLAGE, z) + turn * off;
                all.push((p.into(), if k == 0 { 2.1 } else { 1.5 } + 0.5 * random((n * 2 + k) as u32 + 63300), far(Vec3::new(x, VILLAGE, z))));
            }
        }
        let mut turns: Vec<u32> = all.iter().map(|p| p.2).collect();
        turns.sort_unstable();
        turns.dedup();
        all.iter_mut().for_each(|p| p.2 = turns.partition_point(|t| *t < p.2) as u32);
        all
    });
    &ALL
}

/// 성과 마을의 불빛과 굴뚝의 연기. 불빛은 마루의 등이 다 꺼진 다음 가까운 데부터 하나씩 꺼지고 연기만 남는다.
pub fn windows(out: &mut Vec<Instance>, world: &World, room: usize, works: &hoist::Works) {
    let eye = at(room, [0.0, RISE + 20.0, 0.0]);
    let last = panes().iter().map(|p| p.2).max().unwrap_or(1);
    for (p, size, turn) in panes() {
        // 불은 한 번 밝아졌다가 사그라든다.
        let age = works.set as f32 - LIGHTS_OUT as f32 - (*turn * FADING / last) as f32;
        let lit = if age < 5.0 { 1.0 + 0.5 * (age / 5.0).max(0.0) } else { 1.5 * (1.0 - (age - 5.0) / 9.0) };
        if lit <= 0.0 {
            continue;
        }
        // 백 미터 밑이라 처마에 가리고 점보다 작다. 꼭대기 쪽으로 처마만큼 당겨 그린다.
        let p = at(room, *p);
        fx::sprite(out, p + (eye - p).normalize() * 4.0, size * 1.9 * lit, (hex(0xffb050) * 1.6, 1.0), (0, 0.0, 0.0));
        fx::sprite(out, p, size * 4.2 * lit, (hex(0xff9838), 0.40), (0, 0.0, 0.0));
    }
    let time = if world.calm { 0.0 } else { world.tick as f32 / 900.0 };
    for (n, &(x, z, turn, kind)) in HOMES.iter().enumerate().filter(|(n, h)| n % 3 == 1 && h.3 < 2) {
        let top = at(room, [x, VILLAGE + if kind == 0 { 10.5 } else { 12.0 }, z]) + Quat::from_rotation_y(turn.to_radians()) * Vec3::X * 3.1;
        for k in 0..8u32 {
            let part = (time + k as f32 / 8.0 + random(n as u32)).fract();
            // 오를수록 바람에 눕는다.
            let drift = Vec3::new(-16.0 * part * part - 3.0 * part, 24.0 * part, 7.0 * part * part);
            fx::puff(out, top + drift, 1.8 + 8.0 * part, Vec3::new(0.62, 0.64, 0.68), (n as u32 * 7 + k, 0.35 + 0.6 * part));
        }
    }
}

/// 마을의 불이 꺼지기 시작하는 틱과, 첫 집에서 마지막 집까지 걸리는 틱.
pub const LIGHTS_OUT: u32 = sim::summit::hoist::FAR + 6;
const FADING: u32 = 114;

/// 마을의 집: 성의 바닥에서 잰 동쪽과 남쪽(m), 문이 보는 쪽(도), 생김새(이엉, 슬레이트, 헛간, 교회).
pub const HOMES: &[(f32, f32, f32, usize)] = &[
    (-171.0, -27.0, 205.0, 3), (-168.8, 7.6, 270.0, 2), (-167.5, 51.4, 287.0, 2), (-156.4, 94.3, 273.0, 0),
    (-211.7, 13.8, 73.0, 1), (-126.3, -49.7, 253.0, 0), (-171.6, 30.7, 263.0, 1), (-193.7, 29.0, 72.0, 0),
    (-264.5, -34.4, 17.0, 2), (-153.8, -72.1, 109.0, 1), (-112.2, -19.9, 357.0, 0), (-228.4, -46.3, 327.0, 2),
    (-134.8, 133.0, 266.0, 0), (-202.3, 63.2, 101.0, 0), (-159.1, 68.4, 285.0, 0), (-127.8, -22.4, 343.0, 0),
    (-155.0, -38.4, 73.0, 0), (-160.8, -123.4, 75.0, 1), (-248.3, 7.1, 149.0, 0), (-170.8, -57.6, 119.0, 0),
    (-162.3, -103.7, 92.0, 2), (-142.1, -108.0, 264.0, 1), (-137.2, -89.4, 303.0, 0), (-142.9, -4.3, 161.0, 0),
    (-127.0, -66.0, 288.0, 0), (-179.3, 82.9, 96.0, 1), (-220.3, -26.7, 339.0, 1), (-185.2, 66.5, 109.0, 1),
    (-149.4, 10.1, 195.0, 0), (-207.7, 47.2, 95.0, 0), (-160.7, -87.5, 94.0, 0), (-199.2, 105.1, 101.0, 0),
    (-191.6, 51.4, 107.0, 1), (-191.4, 5.7, 72.0, 0), (-123.8, -102.3, 280.0, 0), (-158.6, 132.6, 249.0, 1),
    (-194.8, -16.6, 4.0, 2), (-176.9, 114.3, 96.0, 0), (-180.0, -116.9, 71.0, 1), (-252.7, -58.0, 3.0, 0),
    (-179.0, 129.0, 93.0, 0), (-191.9, -35.7, 338.0, 1), (-149.4, -53.0, 91.0, 0), (-186.0, -103.1, 78.0, 2),
    (-154.1, 116.3, 261.0, 2), (-193.0, 91.0, 111.0, 0), (-175.7, 97.8, 105.0, 1),
];
