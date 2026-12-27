//! 하늘로 감아 오르는 성벽의 모습: 토막마다의 성벽 길과 끊긴 끝, 홀로 남은 심, 굽이의 축에 선 큰 탑, 바람개비 탑의 앞벽과 벼랑, 멀리서 기다리는 바람 언덕. 모형은 `assets/dressing/rampart.py`가 굽고, 자리는 모두 `sim::garden::wall`의 수에서 잰다.

use std::f32::consts::{FRAC_PI_2, TAU};

use glam::{Mat4, Quat, Vec3, Vec4};
use sim::World;
use sim::castle::Place;
use sim::garden::wall::{ARCS, BRIDGE, FLATS, GAPS, GATE, SILL, STATIONS, STUMPS, WIDE, pieces, spot, top};
use sim::level::Level;
use sim::rooms::maw;

use super::yard::drape;
use super::{SPANS, THEME};
use crate::dressing::gothic;
use crate::models::{Rig, hex, instance, random};
use crate::render::{BRICK, GLOW, Instance, PLAIN};
use crate::shapes::Shape::{self, *};
use crate::theatre::{self, PROUD, stone};

/// 바람 언덕의 꼭대기. 방의 동쪽 끝 안에 서야 그려진다.
const HILL: Vec3 = Vec3::new(500.0, 27.0, -52.0);

/// 두 점을 잇는 비스듬한 토막. 기둥과 돌줄이 기울지 않게 x만 기울인다. `long`과 `deep`은 모형의 길이와, z로 늘리는 배수다.
fn sloped(out: &mut Vec<Instance>, shape: Shape, [a, b]: [Vec3; 2], long: f32, deep: f32) {
    let side = (b - a).cross(Vec3::Y).normalize();
    stone(out, shape, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE);
    let middle = a.midpoint(b) + Vec3::Y * PROUD;
    out.last_mut().expect("방금 넣었다").model = Mat4::from_cols(((b - a) / long).extend(0.0), Vec4::Y, (side * deep).extend(0.0), middle.extend(1.0));
}

/// 성벽 길의 `s`에서 앞으로 가는 쪽이 모형의 +x가 되는 각도.
fn along(arc: usize, s: f32) -> Quat {
    Quat::from_rotation_y(ARCS[arc].2.to_radians() + s / ARCS[arc].1)
}

/// `at`은 방의 서쪽 끝 x다.
pub fn decor(out: &mut Vec<Instance>, level: &Level, at: f32) {
    let here = Vec3::X * at;
    let still = Quat::IDENTITY;
    for (n, (arc, [from, to], tops)) in STATIONS.into_iter().enumerate() {
        for (k, ends) in pieces(n).enumerate() {
            // 이음매가 벌어지지 않게 조금씩 겹친다. 이음매는 버팀벽이 덮는다.
            let over = (ends[1] - ends[0]).normalize() * 0.12;
            sloped(out, if (n + k) % 2 == 0 { WallWalkA } else { WallWalkB }, [ends[0] - over + here, ends[1] + over + here], 10.0, 1.0);
        }
        let torn = [n > 0 && GAPS.contains(&(n - 1)), GAPS.contains(&n)];
        for k in 0..tops.len() {
            let s = from + (to - from) * k as f32 / (tops.len() - 1) as f32;
            if (k > 0 || !torn[0]) && (k + 1 < tops.len() || !torn[1]) {
                stone(out, WallRib, here + spot(arc, s, 0.0, top(n, s) + PROUD), along(arc, s), Vec3::ONE);
            }
        }
        for (s, turn, _) in [(from, TAU / 2.0, torn[0]), (to, 0.0, torn[1])].into_iter().filter(|e| e.2) {
            stone(out, WallTorn, here + spot(arc, s, 0.0, top(n, s) + PROUD), along(arc, s) * Quat::from_rotation_y(turn), Vec3::ONE);
        }
    }
    for (n, stumps) in STUMPS.into_iter().enumerate() {
        let (arc, [_, e], _) = STATIONS[GAPS[n]];
        let far = STATIONS[GAPS[n] + 1].1[0];
        for &[t, off, up] in stumps {
            let s = e + (far - e) * t;
            let y = top(GAPS[n], e).midpoint(top(GAPS[n] + 1, far)) + up;
            stone(out, LoneTower, here + spot(arc, s, off, y - 25.0), along(arc, s), Vec3::ONE);
        }
    }

    // 평평한 자리. 들머리와 탑과 문 앞은 홍예 위의 넓은 마당이고, 벼랑은 저마다의 모형이다.
    for n in [0, 1, 6] {
        let ([west, east], y, half) = FLATS[n];
        let count = ((east - west) / 10.0).round();
        let wide = (east - west) / count;
        for k in 0..count as u32 {
            stone(out, GalleryWay, here + Vec3::new(west + (k as f32 + 0.5) * wide, y + PROUD, 0.0), still, Vec3::new(wide / 10.0, 1.0, half / 8.0));
        }
    }
    stone(out, CliffFoot, here + Vec3::new(FLATS[2].0[0], FLATS[2].1 + PROUD, 0.0), still, Vec3::ONE);
    stone(out, CliffKeep, here + Vec3::new(FLATS[5].0[0], FLATS[5].1 + PROUD, 0.0), still, Vec3::ONE);
    for k in 0..5 {
        let ends = [k, k + 1].map(|k| here + BRIDGE[0].lerp(BRIDGE[1], k as f32 / 5.0));
        sloped(out, Viaduct, ends, 10.5, 0.9);
    }
    stone(out, GateFront, here + Vec3::new(GATE, 6.0, 0.0), still, Vec3::ONE);
    stone(out, StarSill, here + SILL.with_y(6.0), still, Vec3::ONE);
    stone(out, EndGate, here + Vec3::new(527.6, 24.0, 0.0), still, Vec3::ONE);

    // 굽이마다 감고 도는 큰 탑. 성벽이 오른 만큼 탑도 높다.
    let lamp = hex(gothic::style(Place::Garden).lamp);
    for (n, ([x, z], ..)) in ARCS.into_iter().enumerate() {
        let foot = here + Vec3::new(x, [-34.0, -28.0, -12.0][n], z);
        for k in 0..3 {
            let turn = Quat::from_rotation_y(k as f32 * 0.39 + n as f32);
            stone(out, GreatDrum, foot + Vec3::Y * k as f32 * 22.0, turn, Vec3::ONE);
            for c in 0..8 {
                for (y, seed) in [(6.6, 0), (16.7, 40)] {
                    if random((n * 100 + k * 16 + c) as u32 + seed) < 0.6 {
                        let around = turn * Quat::from_rotation_y(c as f32 * TAU / 8.0);
                        out.push(instance(Box, foot + Vec3::Y * (k as f32 * 22.0 + y) + around * Vec3::X * 14.35, around, Vec3::new(0.1, 5.2, 1.9), (lamp * 0.85).extend(1.0), GLOW));
                    }
                }
            }
        }
        stone(out, GreatCrown, foot + Vec3::Y * 66.0, still, Vec3::ONE);
    }
    // 까마득한 발밑의 성. 벼랑을 넘으면 지붕들도 함께 높아진다.
    for k in 0..17 {
        for (row, z) in [-50.0, -16.0, 18.0, 52.0].into_iter().enumerate() {
            let x = 4.0 + k as f32 * 34.0;
            let seed = (k * 4 + row) as u32;
            if (Vec3::new(x, 0.0, z) - HILL).with_y(0.0).length() < 30.0 {
                continue;
            }
            let foot = here + Vec3::new(x.min(WIDE - 17.5), if x < 336.0 { -18.0 } else { 3.0 } - 3.0 * random(seed), z);
            let turn = Quat::from_rotation_y((random(seed + 90) * 4.0).floor() * FRAC_PI_2);
            let (roofs, lights) = if seed % 2 == 0 { (CastleRoofsA, CastleLightsA) } else { (CastleRoofsB, CastleLightsB) };
            stone(out, roofs, foot, turn, Vec3::ONE);
            out.push(instance(lights, foot, turn, Vec3::ONE, (lamp * 0.8).extend(1.0), GLOW));
        }
    }
    stone(out, WindHill, here + HILL, still, Vec3::ONE);

    for c in level.floor.iter().flat_map(|f| &f.currents).filter(|c| c.relay.is_some()) {
        let (at, turn) = maw(c);
        stone(out, StoneBeast, at, turn, Vec3::ONE);
        for at in c.lift.into_iter().chain(c.relay.map(|r| r.1)) {
            stone(out, WellHead, at - Vec3::Y * 0.02, still, Vec3::new(1.0, 0.3, 1.0));
        }
    }

    // 촛대는 화면에서 먼 축 쪽에 줄지어 서서 길이 도는 모양을 알린다. 쓰는 것의 곁은 비운다.
    let busy: Vec<Vec3> = level.switches.iter().map(|s| s.pos).chain(level.floor.iter().flat_map(|f| f.camps.iter().chain(&f.coins).copied())).collect();
    let ring = STATIONS.into_iter().enumerate().flat_map(|(n, (arc, [from, to], _))| {
        let count = ((to - from - 5.0) / 4.6).round() as u32;
        (0..=count).map(move |k| { let s = from + 2.5 + (to - from - 5.0) * k as f32 / count as f32; spot(arc, s, -3.95, top(n, s)) })
    });
    let flat = [
        [4.0, 0.0, -7.6], [18.0, 0.0, -7.6], [24.0, 0.0, -7.6], [30.0, 0.0, -7.6], [4.0, 0.0, 7.6], [16.0, 0.0, 7.6], [26.0, 0.0, 7.6],
        [170.0, 6.0, -5.9], [182.0, 6.0, -5.9], [187.0, 6.0, -5.9], [190.4, 6.0, 1.8], [196.0, 6.0, -5.9], [203.0, 6.0, -5.9], [178.0, 6.0, 6.0], [187.0, 6.0, 6.0], [197.0, 6.0, 5.9],
        [320.0, 12.0, -6.0], [327.4, 11.5, -6.0], [332.0, 11.0, -6.0], [340.6, 11.0, -6.0], [340.6, 11.0, 6.0], [344.0, 24.0, -5.9], [352.0, 24.0, -5.6],
        [506.0, 24.0, -7.6], [512.0, 24.0, -7.6], [518.0, 24.0, -7.6], [523.6, 24.0, -5.4], [523.6, 24.0, 5.4], [518.0, 24.0, 7.6],
    ].map(Vec3::from);
    let bridge = [0.16, 0.36, 0.56, 0.76].map(|t| BRIDGE[0].lerp(BRIDGE[1], t) + Vec3::new(-0.57, 0.0, -0.82) * 3.4);
    for p in ring.chain(flat).chain(bridge).map(|p| p + here).filter(|p| busy.iter().all(|b| (b.y - p.y).abs() > 3.5 || (*b - *p).with_y(0.0).length() > 2.2)) {
        gothic::candelabrum(out, p, still, lamp);
    }

    // 벽에 드리운 천과, 무대의 문을 지키는 석상
    let facing = Quat::from_rotation_y(-FRAC_PI_2);
    for (x, y, z, cloth) in [(191.2, 13.0, -5.0, 0), (191.2, 13.4, 1.0, 0), (341.6, 20.0, -4.6, 3), (341.6, 20.0, 4.6, 3), (526.4, 36.0, -5.2, 0), (526.4, 36.0, 5.2, 0)] {
        drape(out, here + Vec3::new(x, y, z), facing, THEME.cloths[cloth]);
    }
    let mut rig = Rig { material: BRICK, ..Rig::new(out, here, still) };
    for z in [-4.4, 4.4] {
        rig.turned(HoodedStatue, Vec3::new(526.2, 24.0, z), facing, Vec3::splat(1.5), hex(THEME.trim));
    }
}

/// 여섯 바람길과, 언덕 위에서 천천히 도는 풍차의 날개.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let Some(floor) = &world.level.floor else { return };
    theatre::winds(out, world, floor, Some(5), time, t);
    let hub = Vec3::X * SPANS[5][0] + HILL + Vec3::new(0.0, 14.9, -0.4);
    for n in 0..4 {
        let turn = Quat::from_rotation_z(-if world.calm { 0.5 } else { time * 0.3 } - n as f32 * FRAC_PI_2);
        out.push(instance(MillSail, hub, turn, Vec3::splat(0.62), Vec3::splat(1.8).extend(1.0), PLAIN));
    }
}
