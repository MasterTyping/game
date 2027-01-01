//! 방 3 "바깥 나선"의 모습. 자리와 규칙은 `sim::steeple::wind`, 모형은 `assets/scans/ste_wind.py`가 정한다.
//!
//! 탑의 바깥 낯은 비바람에 닳은 누런 석회석이고, 길은 까치발에 얹혀 밭과 마을 위를 돈다.

use std::f32::consts::TAU;

use glam::{Quat, Vec3};
use sim::World;
use sim::level::{Level, Switch};
use sim::steeple::wind::{HALF, ROAD, SHORT, SKIN, TOWER, Works};
use sim::steeple::{AXIS, RISE, WIND, beside, polar, spot};

use super::{Hole, TIER, WHITE, deck, hoisted, hush, leaf, ring, rope};
use crate::devices::cord;
use crate::fx;
use crate::glass::{along, beam, facing};
use crate::hall::{Lamp, Mood};
use crate::models::{hex, instance, random};
use crate::render::{Instance, PLAIN};
use crate::roof::put;
use crate::shapes::Shape::{self, *};

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[
    (SteSkin0, "SteSkin0"),
    (SteSkin1, "SteSkin1"),
    (SteSkin2, "SteSkin2"),
    (SteSpire, "SteSpire"),
    (SteCap, "SteCap"),
    (StePost, "StePost"),
    (SteVale, "SteVale"),
    (SteCot0, "SteCot0"),
    (SteCot1, "SteCot1"),
    (SteCot2, "SteCot2"),
    (SteCopse0, "SteCopse0"),
    (SteCopse1, "SteCopse1"),
];

/// 팔각 곁탑의 가운데에서 낯까지. 낯의 폭이 벽 한 칸이다.
const LODGE: f32 = super::BAY / 2.0 / 0.41421;

/// 움직이지 않는 것.
pub fn decor(out: &mut Vec<Instance>, _level: &Level) {
    let low = -TIER * (-SKIN[0] / TIER).round();
    let first = out.len();
    ring(out, WIND, TOWER[1], (low, ((SKIN[1] - low) / TIER).round() as usize), &[Hole { at: [29.0, leaf(TOWER[1])], sill: Some(0.0) }], true);
    lodge(out);
    // 방 안의 벽과 같은 칸이지만 바깥 낯은 돌이 드러났다.
    for wall in &mut out[first..] {
        if let Some(shape) = [(SteWall0, SteSkin0), (SteWall1, SteSkin1), (SteWall2, SteSkin2)].into_iter().find(|s| s.0 as u32 == wall.shape) {
            let at = wall.model.w_axis;
            let luck = random((at.x * 5.0 + at.y * 3.0 + at.z * 11.0).abs() as u32);
            *wall = Instance { shape: shape.1 as u32, color: (Vec3::new(1.22, 1.10, 0.92) * (0.88 + 0.24 * luck)).extend(1.0).to_array().into(), ..*wall };
        }
    }
    // 첨탑의 뾰족지붕. 처마 쪽에만 슬레이트가 남고 위로는 살만 섰다.
    let tip = AXIS[WIND] + Vec3::Y * 43.0;
    for a in (0..18).map(|k| k as f32 * 20.0) {
        let top = low + TIER * ((SKIN[1] - low) / TIER).round();
        beam(out, spot(WIND, TOWER[1] + 0.8, a, top), tip, 1.7);
        beam(out, spot(WIND, TOWER[1] + 0.4, a, top), spot(WIND, TOWER[1] + 0.4, a + 20.0, top), 2.2);
        put(out, SteSpire, AXIS[WIND] + Vec3::Y * top, Quat::from_rotation_y((a + 10.0).to_radians()), Vec3::new(1.0, (tip.y - top) / 16.4, 1.0));
    }
    deck(out, &ROAD, HALF);
    for side in [-HALF, HALF] {
        rope(out, &beside(&ROAD[3..ROAD.len() - 3], side));
    }
    haul(out);
    // 벽에 세운 까치발이 길을 진다. 탑을 떠난 뒤에는 밑에서 올라온 기둥이 진다.
    for (n, (at, dir)) in along(&ROAD, 3.2).into_iter().enumerate() {
        let [r, a] = polar(WIND, at);
        let side = dir.with_y(0.0).normalize().cross(Vec3::Y);
        beam(out, at - side * (HALF + 0.3) - Vec3::Y * 0.45, at + side * (HALF + 0.3) - Vec3::Y * 0.45, 1.1);
        if (at - AXIS[WIND]).z < 8.0 {
            if n % 2 == 1 {
                let wall = |y: f32| spot(WIND, TOWER[1] + 0.3, a, at.y + y);
                let tip = |by: f32, y: f32| spot(WIND, r + by, a, at.y + y);
                put(out, StePost, wall(-0.85), Quat::from_rotation_y(a.to_radians()), Vec3::ONE);
                beam(out, wall(-0.85), tip(HALF + 0.3, -0.75), 1.5);
                beam(out, wall(-5.1), tip(HALF * 0.6, -0.95), 1.4);
                beam(out, wall(-3.0), spot(WIND, TOWER[1] + (r - TOWER[1]) * 0.45, a, at.y - 1.0), 1.0);
            }
        } else {
            for s in [-HALF + 0.3, HALF - 0.3] {
                beam(out, at + side * s - Vec3::Y * 34.0, at + side * s - Vec3::Y * 0.5, 1.5);
            }
            for y in [6.0, 12.0, 18.0, 24.0] {
                beam(out, at - side * 1.5 - Vec3::Y * y, at + side * 1.5 - Vec3::Y * (y - 5.0), 0.8);
                beam(out, at - side * 1.7 - Vec3::Y * y, at + side * 1.7 - Vec3::Y * y, 0.9);
            }
        }
    }
}

/// 길이 가닿는 팔각 곁탑. 문이 난 낯은 `doors`가 그린다.
fn lodge(out: &mut Vec<Instance>) {
    let (at, inward) = sim::steeple::amber(WIND).expect("나가는 문이 있다");
    let foot = at - inward * 0.7;
    let c = foot - inward * LODGE;
    for (n, tier) in (0..8).flat_map(|n| (-4..1).map(move |tier| (n, tier))).filter(|&(n, tier)| n > 0 || tier < 0) {
        let to = Quat::from_rotation_y(n as f32 * TAU / 8.0) * inward;
        put(out, [SteWall0, SteWall1, SteWall2, SteWall0, SteWall1][(n * 3 + (tier + 4) as usize * 2) % 5], c + to * LODGE + Vec3::Y * TIER * tier as f32, facing(to), Vec3::ONE);
    }
    put(out, SteCap, c + Vec3::Y * TIER, facing(inward) * Quat::from_rotation_y(-TAU / 4.0), Vec3::ONE);
}

/// 볕뉘의 등이 타고 가는 줄의 높이(길에서)와, 줄에서 등까지.
const LINE: f32 = 7.0;
const DROP: f32 = 2.4;

/// 줄을 건 팔의 끝들과 그 사이의 길이. 첫 팔은 문을 나선 데이고 마지막 것은 곁탑의 처마 밑이다.
static TIPS: std::sync::LazyLock<(Vec<Vec3>, f32)> = std::sync::LazyLock::new(|| {
    let long: f32 = ROAD.windows(2).map(|p| p[0].distance(p[1])).sum::<f32>() - SHORT;
    let count = (long / 9.0).round();
    ((0..=count as usize).map(|n| walked(long * n as f32 / count) + Vec3::Y * LINE).collect(), long / count)
});

/// 길의 처음에서 `s`만큼 간 자리.
fn walked(mut s: f32) -> Vec3 {
    for p in ROAD.windows(2) {
        let leg = p[0].distance(p[1]);
        if s <= leg {
            return p[0].lerp(p[1], s / leg);
        }
        s -= leg;
    }
    ROAD[ROAD.len() - 1]
}

/// 길 위에 친 줄과 그것을 건 팔. 볕뉘가 제 등을 지붕으로 끌어 올리는 줄이라 길을 따라 곁탑까지 간다.
fn haul(out: &mut Vec<Instance>) {
    let tips = &TIPS.0;
    for (n, &tip) in tips.iter().enumerate() {
        let ahead = (tips[(n + 1).min(tips.len() - 1)] - tips[n.max(1) - 1]).with_y(0.0).normalize();
        let [_, a] = polar(WIND, tip);
        let side = ahead.cross(Vec3::Y);
        if (tip - AXIS[WIND]).z < 8.0 {
            // 탑의 벽에 박은 팔과, 그것을 위에서 당긴 쇠줄.
            let wall = spot(WIND, TOWER[1] - 0.1, a, tip.y + 0.45);
            let end = tip + Vec3::Y * 0.45 + (tip - wall).with_y(0.0).normalize() * 0.5;
            beam(out, wall, end, 1.0);
            beam(out, wall - Vec3::Y * 2.2, wall.lerp(end, 0.5), 0.7);
            cord(out, CordChain, wall + Vec3::Y * 2.6, end - (end - wall).normalize() * 0.4, 0.5);
        } else if n + 1 < tips.len() {
            // 탑을 떠난 데서는 길의 바깥쪽에 세운 기둥이 팔을 내민다.
            let foot = tip + side * (HALF + 0.55) - Vec3::Y * (LINE + 1.2);
            beam(out, foot, foot + Vec3::Y * (LINE + 2.0), 0.9);
            beam(out, foot + Vec3::Y * (LINE + 1.65), tip - side * 0.5 + Vec3::Y * 0.45, 0.9);
            beam(out, foot + Vec3::Y * (LINE - 0.2), tip + side * 0.9 + Vec3::Y * 0.4, 0.6);
        } else {
            let (_, inward) = sim::steeple::amber(WIND).expect("나가는 문이 있다");
            beam(out, tip + Vec3::Y * 0.45 + inward * 0.4, tip + Vec3::Y * 0.45 - inward * (SHORT + 1.0), 1.0);
        }
        put(out, SteSheave, tip + Vec3::Y * 0.4, Quat::from_rotation_arc(Vec3::Z, ahead), Vec3::splat(0.8));
    }
    for p in tips.windows(2) {
        // 제 무게로 조금 처진다.
        let low = p[0].midpoint(p[1]) - Vec3::Y * 0.16;
        cord(out, CordRope, p[0], low, 0.7);
        cord(out, CordRope, low, p[1], 0.7);
    }
}

/// 앞서 끌려가는 볕뉘의 등.
fn lamp(world: &World, t: f32) -> Vec3 {
    let &Works { lamp, was } = &world.level.floor.as_ref().expect("층 안이다").steeple.wind;
    let (tips, leg) = &*TIPS;
    let s = (was + (lamp - was) * t) / leg;
    let n = (s as usize).min(tips.len() - 2);
    let f = (s - n as f32).clamp(0.0, 1.0);
    tips[n].lerp(tips[n + 1], f) - Vec3::Y * (DROP + 0.64 * f * (1.0 - f))
}

/// 매 프레임 그리는 장치: 앞서가는 흰 등과, 등 뒤의 문에 드리운 바람막이.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    hoisted(out, lamp(world, t), DROP, time);
    hush::behind(out, spot(WIND, TOWER[1], 29.0, 0.0), 29.0, time);
}

/// 스위치 `s`에 딸린 이 방의 그림.
pub fn gear(_: &mut Vec<Instance>, _: &World, _: &Switch, _: Option<f32>, _: f32) {}

/// 이 방의 장치가 바꾸는 빛. 매 프레임 불리고, 방의 날씨에서 처음 값이 온다.
pub fn mood(world: &World, t: f32, _: &mut Mood, glows: &mut Vec<Lamp>) {
    glows.push(Lamp { at: lamp(world, t), radius: 16.0, color: hex(WHITE) * 30.0, seed: 3.0 });
    // 등 뒤의 문 안에는 등의 방의 불빛이, 곁탑의 문 안에는 벽등의 불빛이 번진다.
    let (gate, inward) = sim::steeple::amber(WIND).expect("나가는 문이 있다");
    for at in [spot(WIND, TOWER[1] - 2.4, 29.0, 2.6), gate - inward * 2.6 + Vec3::Y * 2.8] {
        glows.push(Lamp { at, radius: 7.0, color: hex(super::EMBER) * 16.0, seed: at.x });
    }
}

/// 방의 구역 밖에 보이는 것. `decor`와 달리 방의 자리에서 잘리지 않는다. 성과 마을과 산은 `steeple::surround`가 이미 그린다.
pub fn beyond(out: &mut Vec<Instance>) {
    // 민둥한 바위 벼랑 대신 `SteVale`의 숲이 덮인 산이 골짜기를 두른다.
    out.retain(|i| !crate::roof::RIDGES.iter().any(|s| *s as u32 == i.shape));
    // 아침 해를 받은 성의 돌.
    for i in out.iter_mut() {
        if [CastleNave, CastleNorth].iter().any(|s| *s as u32 == i.shape) {
            i.color = Vec3::new(1.55, 1.30, 1.02).extend(1.0).to_array().into();
        } else if let Some(far) = [(VilHouse, SteCot1), (VilCottage, SteCot0), (VilBarn, SteCot2), (VilStable, SteCot2)].into_iter().find(|s| s.0 as u32 == i.shape) {
            // 가까이서 볼 일이 없는 집이라 면이 적은 것으로 바꾼다.
            i.shape = far.1 as u32;
        }
    }
    let far = |x: f32, y: f32, z: f32| AXIS[WIND] + Vec3::new(x, y - RISE[WIND], z);
    out.push(instance(SteVale, far(0.0, 0.0, 0.0), Quat::IDENTITY, Vec3::ONE, Vec3::ONE.extend(1.0), PLAIN));
    // 길가에 모여 앉은 마을. 창마다 불이 켜졌고 굴뚝에서 아침 연기가 오른다.
    for n in 0..52u32 {
        let luck = |k: u32| random(n * 29 + k + 61100);
        let hand = if n % 2 == 0 { 1.0 } else { -1.0 };
        let x = -84.0 - 112.0 * (n as f32 + luck(0)) / 52.0;
        let z = 2.0 + (x + 120.0) * 0.16 + hand * (11.0 + 34.0 * luck(1) * luck(1));
        let (at, turn) = (far(x, 0.3, z), Quat::from_rotation_y(if hand > 0.0 { TAU / 2.0 } else { 0.0 } + 0.7 * (luck(2) - 0.5)));
        out.push(instance([SteCot1, SteCot0, SteCot2, SteCot1, SteCot0][n as usize % 5], at, turn, Vec3::splat(1.5 + 0.4 * luck(3)), (Vec3::new(1.35, 1.18, 0.95) * (0.85 + 0.3 * luck(4))).extend(1.0), PLAIN));
        fx::sprite(out, at + turn * Vec3::new(3.0 * (luck(5) - 0.5), 2.8, 5.4), 3.0, (hex(0xffb050), 0.75), (0, 0.0, 0.0));
        if n % 3 == 0 {
            for k in 0..7 {
                let up = k as f32;
                fx::puff(out, at + Vec3::new(-1.1 * up - 0.10 * up * up, 9.5 + 3.4 * up, 0.7 * up), 3.0 + 1.5 * up, Vec3::new(0.62, 0.55, 0.52), (n * 7 + k, 0.45 + 0.07 * up));
            }
        }
    }
    // 밭둑과 냇가의 나무.
    for n in 0..110u32 {
        let luck = |k: u32| random(n * 37 + k + 63300);
        let (a, r) = (TAU * luck(0), 75.0 + 160.0 * luck(1).sqrt());
        let at = far(r * a.cos(), 0.0, -r * a.sin());
        put(out, [VilTree, VilTreeB, VilTree, VilDeadTree][n as usize % 4], at, Quat::from_rotation_y(luck(2) * TAU), Vec3::splat(1.3 + 1.1 * luck(3)));
    }
    // 골짜기를 두른 산의 숲. 멀수록 성기고 크다.
    for n in 0..640u32 {
        let luck = |k: u32| random(n * 41 + k + 65500);
        let (a, r) = (TAU * luck(0), 222.0 + 300.0 * luck(1) * luck(1));
        // 골을 따라 풀밭이 트여 있다.
        if (5.0 * a + r * 0.05).sin() < -0.45 {
            continue;
        }
        let at = far(r * a.cos(), rise(r, a) - 1.5, r * a.sin());
        put(out, [SteCopse0, SteCopse1][usize::from(luck(4) < 0.45)], at, Quat::from_rotation_y(luck(2) * TAU), Vec3::splat(0.9 + 0.7 * luck(3)));
    }
}

/// 골짜기를 두른 산의 높이. `ste_wind.py`의 `rise`와 같다. 숲이 서는 반지름 540 안만 맞는다.
fn rise(r: f32, a: f32) -> f32 {
    let ease = |from: f32, to: f32| { let p = ((r - from) / (to - from)).clamp(0.0, 1.0); p * p * (3.0 - 2.0 * p) };
    let near = ease(210.0, 400.0) * (1.0 - 0.35 * ease(430.0, 540.0)) * (58.0 + 24.0 * (3.0 * a + 1.0).sin() + 15.0 * (7.0 * a + 2.0).sin() + 9.0 * (13.0 * a + r * 0.035).sin());
    let gap: f32 = [-1.95f32, 2.07, -3.08].iter().map(|at| (-(((a - at + TAU / 2.0).rem_euclid(TAU) - TAU / 2.0) / 0.13).powi(2)).exp()).sum();
    near * (1.0 - 0.8 * gap)
}

/// 시험이 이 방의 길로 치는 모형과, 방이 제 모습으로 이미 그린 바닥이라 널을 깔지 않는 데.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[];
#[cfg(test)]
pub fn bare(_: Vec3) -> bool {
    false
}
