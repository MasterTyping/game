//! 커튼 회랑. 구불구불 갈라진 아래층을 동쪽으로 뚫고 가서, 매달린 위층을 서쪽으로 되돌아온다.
//!
//! 둘째 커튼은 달빛을 막고 있다. 깨면 빛이 거울까지 쏟아지고, 그 거울로 문 위의 눈을 깨워야 갈라진 바닥으로 나간다.
//! 위층은 갱을 나서면 빈 우물을 두고 두 굽은 비탈로 갈라져, 서로를 보며 오르내린 뒤 새싹 앞에서 다시 만난다.
//!
//! 그 너머는 바닥이 길이로 찢어져 있다. 남은 두 커튼을 깰 때마다 빛이 다음 뭍으로 쏟아지고, 끝의 거울로 갱을 막은 눈을 깨운다.

use glam::{Quat, Vec3};

use super::falls::swing;
use super::floor::{CURTAIN, DASH, HOOK, NARROW, NAVE, SPANS, along, at, base, blade, chase, coins, drape, ragged, reach, ride, stone};
use super::light::{self, Lamp};
use super::rain::lie;
use super::works;
use crate::camera::{BEHIND, Pose, Shot, View};
use crate::castle::HEDGE;
use crate::level::{Block, EnemyKind, Hook, Level, Look, SwitchKind};
use crate::rooms::{Bot, slide};
use crate::rpg::{Element, Skill};
use crate::{Input, World};

/// 갈라진 바닥 앞의 문과 그 위의 눈.
pub const EYE: usize = 80;
/// 갱으로 드는 문과 그 위의 눈. 앞의 눈과 색이 같다.
pub const LAST: usize = 135;
/// 바닥 밑의 물.
pub const DEEP: f32 = -12.0;
/// 문이 선 벽의 서쪽 면과 두께, 문의 반폭과 높이.
const GATE: [f32; 4] = [40.5, 1.0, 2.2, 4.3];
const PUPIL: Vec3 = Vec3::new(40.05, 6.35, 0.0);
const LANTERN: Vec3 = Vec3::new(24.6, 3.9, -11.6);
/// 붙박이 거울과, 커튼 너머의 손거울.
const MIRRORS: [Vec3; 2] = [Vec3::new(27.4, 0.0, -8.4), Vec3::new(37.2, 0.0, -8.4)];
/// 빛을 막은 커튼.
const VEIL: f32 = 30.0;
/// 찢어진 바닥을 건너 빛을 잇는 등과, 두 붙박이 거울과, 마지막 손거울.
const FAR: Vec3 = Vec3::new(74.6, 6.9, -11.8);
const CHAIN: [Vec3; 3] = [Vec3::new(77.6, 0.0, -8.4), Vec3::new(92.0, 0.0, -8.4), Vec3::new(109.8, 0.0, -8.4)];
/// 갱을 막은 벽의 서쪽 면과 두께, 문의 반폭과 높이. 그 위의 눈.
const LOCK: [f32; 4] = [131.0, 0.8, 2.2, 3.0];
const PEER: Vec3 = Vec3::new(130.55, 6.3, 0.0);
/// 그 빛을 막은 두 커튼.
const VEILS: [f32; 2] = [85.5, 100.5];
/// 바닥이 길이로 찢어진 데와, 찢긴 틈이 구불거리는 너비.
pub const TORN: [[f32; 2]; 2] = [[57.0, 80.0], [112.0, 127.5]];
const REACH: f32 = 4.4;

/// 갈라진 위층의 마루와, 거기서 두 갈래가 합쳐지는 데까지의 길이.
const CREST: f32 = 111.0;
const ARM: f32 = 15.0;
/// 비탈이 도는 반지름과, 그 가운데가 방의 가운데를 넘어간 거리. 길의 반폭.
pub const BEND: f32 = 18.06;
pub const SHIFT: f32 = 7.46;
const HALF: f32 = 2.6;
/// 비탈 앞뒤의 넓은 뭍의 반폭. 비탈의 바깥 모서리가 여기서 만난다.
const LAND: f32 = 7.0;
/// 난간의 너비와 높이. 이보다 높으면 화면이 벽으로 친다.
const KERB: [f32; 2] = [0.35, 0.75];
const PIECES: i32 = 16;

/// 위층의 두 갈래. `side`는 북쪽이 음수다. 높이는 x만으로 정해져, 굽은 조각들이 한 비탈에 놓인다.
pub fn ramp(side: f32, x: f32) -> Vec3 {
    let far = (x - CREST).clamp(-ARM, ARM);
    Vec3::new(x, 12.0 + 0.2 * (ARM - far.abs()), side * ((BEND * BEND - far * far).sqrt() - SHIFT))
}

/// 비탈 조각의 이음매.
fn joint(k: i32) -> f32 {
    CREST + BEND * ((ARM / BEND).asin() * (k as f32 / (PIECES / 2) as f32 - 1.0)).sin()
}

/// 두 굽은 비탈과 그 앞뒤의 넓은 뭍. 가운데의 우물은 빙 둘러 막는다.
fn fork(l: &mut Level) {
    let [west, east] = [CREST - ARM, CREST + ARM];
    for (x, z) in [([east, 131.0], LAND), ([131.0, 132.0], 5.0), ([91.0, west], LAND)] {
        l.wall(v(x[0], 11.3, -z), v(x[1], 12.0, z), Look::Stage);
    }
    // 우물의 뾰족한 두 끝은 비탈과 한 면으로 메우고, 그 앞을 막는다.
    for way in [-1.0f32, 1.0] {
        let rot = Quat::from_rotation_z(-way * 0.2f32.atan());
        let [tip, end] = [CREST + way * (ARM - 2.5), CREST + way * ARM];
        let center = v((tip + end) / 2.0, 12.25, 0.0) - rot * Vec3::Y * 0.35;
        l.blocks.push(Block { center, half: Vec3::new(1.25 * 1.04f32.sqrt(), 0.35, 4.6), rot, look: Look::Stage });
        let lip = |deep: f32| [tip.min(tip + way * deep), tip.max(tip + way * deep)];
        let [kerb, shut] = [lip(KERB[0]), lip(-0.4)];
        l.wall(v(kerb[0], 12.2, -1.8), v(kerb[1], 12.5 + KERB[1], 1.8), Look::Stage);
        l.wall(v(shut[0], 11.0, -2.6), v(shut[1], 60.0, 2.6), Look::Unseen);
    }
    for side in [-1.0f32, 1.0] {
        let mut wall = |x: [f32; 2], y: [f32; 2], z: [f32; 2], look: Look| {
            let z = z.map(|z| z * side);
            l.wall(v(x[0], y[0], z[0].min(z[1])), v(x[1], y[1], z[0].max(z[1])), look);
        };
        for x in [[east, 131.0], [91.0, west]] {
            wall(x, [12.0, 12.0 + KERB[1]], [LAND - KERB[0], LAND], Look::Stage);
            wall([x[0] - 0.4, x[1] + 0.4], [11.0, 60.0], [LAND, LAND + 0.4], Look::Unseen);
        }
        // 서쪽 끝의 모서리와, 갱 앞에서 낮게만 보이는 벽의 앞.
        wall([91.0, 91.0 + KERB[0]], [12.0, 12.0 + KERB[1]], [5.0, LAND], Look::Stage);
        wall([90.6, 91.0], [11.0, 60.0], [5.0, LAND + 0.4], Look::Unseen);
        wall([131.0 - KERB[0], 131.0], [12.0, 12.0 + KERB[1]], [5.0, LAND], Look::Stage);
        // 마루의 접힌 금은 반듯한 돌로 덮는다.
        wall([CREST - 0.4, CREST + 0.4], [14.2, 14.92], [8.0, 13.2], Look::Stage);
        for k in 0..PIECES {
            let [a, b] = [k, k + 1].map(|k| spot(ramp(side, joint(k))));
            let (middle, rot, long) = lie(a, b);
            // 마루에서는 겹치지 않고 조금 모자라게 끝난다.
            let [back, front] = [if k == PIECES / 2 { -0.14 } else { 0.2 }, if k == PIECES / 2 - 1 { -0.14 } else { 0.2 }];
            let half = Vec3::new((long + back + front) / 2.0, 0.35, HALF);
            l.blocks.push(Block { center: middle + rot * Vec3::new((front - back) / 2.0, -0.35, 0.0), half, rot, look: Look::Stage });
            let flat = (b - a).with_y(0.0);
            let turn = Quat::from_rotation_y(f32::atan2(-flat.z, flat.x));
            for edge in [-1.0f32, 1.0] {
                // 바깥쪽의 끝 조각은 넓은 뭍 위라 난간이 없다.
                if edge == side && (k == 0 || k == PIECES - 1) {
                    continue;
                }
                let kerb = Vec3::new(long / 2.0 + if edge == side { 0.15 } else { -0.1 }, KERB[1] / 2.0, KERB[0] / 2.0);
                l.blocks.push(Block { center: middle + rot * Vec3::new(0.0, kerb.y, edge * (HALF - kerb.z)), half: kerb, rot, look: Look::Stage });
                // 보이지 않는 벽은 비탈을 따라 돌되 곧게 선다.
                let low = a.y.min(b.y) - 1.6;
                let shut = Vec3::new(flat.length() / 2.0 + 0.35, (60.0 - low) / 2.0, 0.2);
                l.blocks.push(Block { center: middle.with_y(low + shut.y) + turn * Vec3::Z * edge * (HALF + shut.z), half: shut, rot: turn, look: Look::Unseen });
            }
        }
        for (x, z) in [(122.0, [3.0, 10.4]), (114.0, [7.3, 13.3]), (106.0, [6.8, 13.0])] {
            let z = z.map(|z| z * side);
            drape(l, v(x, 0.0, 0.0).x, [z[0].min(z[1]), z[0].max(z[1])], [ramp(side, x).y - 0.2, 20.0, 60.0]);
        }
    }
}

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    at(CURTAIN, x, y, z)
}

fn spot(p: Vec3) -> Vec3 {
    v(p.x, p.y, p.z)
}

/// 커튼에 막힌 빛과, 그 너머의 거울과, 눈이 여는 문.
fn beam(l: &mut Level) {
    let [west, thick, half, head] = GATE;
    for (y, z) in [([0.0, 11.3], [NAVE[0], -half]), ([0.0, 11.3], [half, NAVE[1]]), ([head, 11.3], [-half, half])] {
        l.wall(v(west, y[0], z[0]), v(west + thick, y[1], z[1]), Look::Stage);
    }
    for z in [[NAVE[0], -5.0], [5.0, NAVE[1]]] {
        l.wall(v(west, 11.3, z[0]), v(west + thick, 60.0, z[1]), Look::Unseen);
    }
    let gate = l.wall(v(west + 0.3, 0.0, -half), v(west + thick - 0.3, head, half), Look::Gate(EYE));
    slide(l, EYE, gate, Vec3::NEG_Y * (head + 0.4), true);
    let [near, far] = MIRRORS.map(spot);
    let feed = l.floor_mut().crystal.lamps.len();
    let mut first = Lamp::new(spot(LANTERN), near, [90.0, 90.0], 90.0);
    first.road = false;
    let mut second = Lamp::relay(far, [-40.0, 140.0], 96.0, feed, &[(EYE, spot(PUPIL))]);
    second.keeps = light::DWELL;
    l.floor_mut().crystal.lamps.extend([first, second]);
    l.switch(SwitchKind::Landing, EYE, spot(PUPIL));
    for foot in MIRRORS {
        l.wall(spot(foot) - Vec3::new(0.55, 0.0, 0.55), spot(foot) + Vec3::new(0.55, 2.2, 0.55), Look::Stage);
    }
    l.wall(spot(LANTERN) - Vec3::new(0.5, 3.9, 0.5), spot(LANTERN) + Vec3::new(0.5, 0.6, 0.5), Look::Stage);
}

/// 갈라진 틈의 북쪽과 남쪽 끝.
fn tear(x: f32) -> [f32; 2] {
    let middle = 2.0 * (x * 0.21 + 0.4).sin() + 0.45 * (x * 1.9).sin();
    let half = 1.5 + 0.35 * (x * 0.5).sin() + 0.3 * (x * 2.7).sin();
    [middle - half, middle + half]
}

/// 두 붙박이 거울로 이어 온 빛과, 갱을 막은 문.
fn chain(l: &mut Level) {
    let [west, thick, half, head] = LOCK;
    for [north, south] in [[NARROW[0], -half], [half, NARROW[1]]] {
        l.wall(v(west, 0.0, north), v(west + thick, head, south), Look::Stage);
    }
    let gate = l.wall(v(west + 0.2, 0.0, -half), v(west + thick - 0.2, head, half), Look::Gate(LAST));
    slide(l, LAST, gate, Vec3::NEG_Y * (head + 0.4), true);
    let lamps = &mut l.floor_mut().crystal.lamps;
    let base = lamps.len();
    let mut last = Lamp::relay(spot(CHAIN[2]), [-40.0, 140.0], 20.0, base + 1, &[(LAST, spot(PEER))]);
    last.keeps = light::DWELL;
    lamps.extend([Lamp::new(spot(FAR), spot(CHAIN[0]), [90.0; 2], 90.0), Lamp::onward(spot(CHAIN[1]), 90.0, base), last]);
    l.switch(SwitchKind::Landing, LAST, spot(PEER));
    for foot in CHAIN {
        l.wall(spot(foot) - Vec3::new(0.55, 0.0, 0.55), spot(foot) + Vec3::new(0.55, 2.2, 0.55), Look::Stage);
    }
    l.wall(spot(FAR) - Vec3::new(0.5, 3.9, 0.5), spot(FAR) + Vec3::new(0.5, 0.6, 0.5), Look::Stage);
}

/// 커튼이 깨져 빛이 다음 뭍에 닿을 때마다 한 번씩, 빛을 따라 낮게 나아가는 화면을 비춘다.
pub(crate) fn step(w: &mut World) {
    works::dredge(w, CURTAIN, -5.0);
    if w.room() != Some(CURTAIN) || w.level.group_on(LAST, w.tick) {
        return;
    }
    // 막혔던 빛이 커튼을 지났으면, 발을 딛고 화면에 담기기를 기다린다. 다음 커튼까지 깼으면 늦었다.
    let ends = [2, 3].map(|n| light::of(w, CURTAIN).1[n].end.x);
    let [first, second] = [0, 1].map(|n| ends[n] > v(VEILS[n] + 1.0, 0.0, 0.0).x);
    let first = first && !second;
    works::once(w, 0, first, View::track([v(79.0, 3.9, -6.0), v(83.5, 3.2, -6.8)], [v(95.0, 0.9, -7.0), v(101.0, 1.6, -7.6)]), 66);
    works::once(w, 1, second, View::track([v(96.0, 4.2, -6.4), v(101.0, 3.4, -7.0)], [v(111.0, 1.0, -7.0), v(123.0, 3.0, -4.0)]), 66);
}

/// 찢어진 바닥을 북쪽 길로 가며 빛을 막은 두 커튼을 깨고, 끝의 거울로 갱의 눈을 깨운다. 둘이면 한 사람은 남쪽 길로 간다.
fn flood(b: &Bot, x: f32) -> Input {
    let mine = b.w.solo() || b.i == 0;
    let (z, p) = (if mine { -6.85 } else { 6.85 }, b.p);
    let lamps = light::of(b.w, CURTAIN).1;
    let shut = |veil: f32| b.w.level.blocks.iter().any(|c| c.look == Look::Crystal && c.ray(v(veil - 2.0, 1.0, CHAIN[0].z), Vec3::X).is_some_and(|h| h.0 < 4.0));
    let far = (p.pos.z - z).abs() > 0.4 && p.ground.is_some();
    // 기둥에 비비지 않게 비켜설 자리
    let stand = if x > 103.5 { 104.6 } else if x < 57.0 { 53.6 } else { 91.6 };
    if b.on(LAST) {
        // 다시 이어 눈은 떴는데 갱에 들지 않았다. 찢어진 틈을 피해 제 길로 간다.
        let aside = far && (x < 57.0 || (89.0..95.0).contains(&x) || (103.5..106.2).contains(&x));
        return if x > 127.8 { b.walk(v(129.4, 0.0, 0.0)) } else if aside { b.walk(v(stand, 0.0, z)) } else { reach(b, v(x + 9.0, 0.0, z)) };
    }
    if let Some(veil) = VEILS.into_iter().find(|&veil| mine && x > veil + 1.0 && shut(veil)) {
        // 다른 폭으로 넘어왔으면 되돌아가 깬다.
        return if far && x > 127.4 { b.walk(v(129.0, 0.0, z)) } else { reach(b, v(veil - 4.0, 0.0, z)) };
    }
    if x < 106.2 {
        // 뭍에 내려서면 먼저 제 길로 비켜선다. 기둥이 있는 데서는 옆으로만 간다.
        let aside = far && (x < 57.0 || (89.0..95.0).contains(&x) || x > 103.5);
        // 가운데 뭍에는 꼭 내려서서, 다음 틈에서 떨어져도 여기로 돌아온다.
        let isle = p.ground.is_none() && (81.0..93.5).contains(&x);
        return if aside { b.walk(v(stand, 0.0, z)) } else { reach(b, v(if isle { 93.4 } else { x + 9.0 }, 0.0, z)) };
    }
    if !mine {
        return if x > 129.0 { b.walk(v(129.6, 0.0, 1.0)) } else { b.go(v(x + 6.0, 0.0, 0.0).x, 0.0, if x > 127.0 { 1.0 } else { z }) };
    }
    let lamp = &lamps[4];
    if (p.pos - lamp.foot).with_y(0.0).length() > 2.0 { b.go(lamp.foot.x, 0.0, lamp.foot.z + 1.6) } else { swing(b, lamp, spot(PEER)) }
}

/// 빛을 막은 폭을 깨고, 한 사람이 거울을 돌린다.
fn light_up(b: &Bot) -> Input {
    let lamp = &light::of(b.w, CURTAIN).1[1];
    let shut = b.w.level.blocks.iter().any(|c| c.look == Look::Crystal && c.ray(v(VEIL - 2.0, 1.0, MIRRORS[1].z), Vec3::X).is_some_and(|h| h.0 < 4.0));
    let mine = b.w.solo() || b.i == 0;
    if b.p.pos.x < v(VEIL + 0.8, 0.0, 0.0).x {
        // 저마다 한 폭씩 깬다.
        let z = if mine || shut && b.w.solo() { MIRRORS[1].z + 1.7 } else { 0.0 };
        return if (b.p.pos.z - z).abs() > 0.8 && b.p.pos.x < v(VEIL - 3.0, 0.0, 0.0).x { b.walk(v(24.0, 0.0, z)) } else { reach(b, v(VEIL + 4.0, 0.0, z)) };
    }
    if !mine {
        return b.walk(v(38.4, 0.0, 0.0));
    }
    // 다른 폭으로 넘어왔으면 되돌아가며 빛을 막은 폭을 깬다.
    if shut {
        let z = MIRRORS[1].z + 1.7;
        return if (b.p.pos.z - z).abs() > 0.8 { b.walk(v(37.2, 0.0, z)) } else { reach(b, v(VEIL - 4.0, 0.0, z)) };
    }
    if (b.p.pos - lamp.foot).with_y(0.0).length() > 2.0 { b.walk(lamp.foot + Vec3::Z * 1.6) } else { swing(b, lamp, spot(PUPIL)) }
}

pub(crate) fn build(l: &mut Level) {
    l.casting(CURTAIN);
    let v = |x: f32, y: f32, z: f32| at(CURTAIN, x, y, z);
    let o = SPANS[CURTAIN][0];
    let [north, south] = NARROW;
    l.fence(SPANS[CURTAIN], NAVE, [30.0, 30.0, 34.0, HEDGE]);
    for span in [[0.0, 42.0], [52.0, TORN[0][0]], [89.0, 96.0], [104.0, TORN[1][0]], [TORN[1][1], 150.0]] {
        l.wall(v(span[0], DEEP, NAVE[0]), v(span[1], 0.0, NAVE[1]), Look::Stage);
    }
    // 길이로 찢어진 바닥. 양쪽 둑의 안쪽 끝만 구불구불하다.
    for [west, east] in TORN {
        for z in [[NAVE[0], -REACH], [REACH, NAVE[1]]] {
            l.wall(v(west, DEEP, z[0]), v(east, 0.0, z[1]), Look::Stage);
        }
        let count = ((east - west) / 1.7).round();
        let wide = (east - west) / count;
        for n in 0..count as u32 {
            let x = [west + wide * n as f32, west + wide * (n as f32 + 1.0)];
            let [north, south] = tear(x[0]);
            l.wall(v(x[0], DEEP, -REACH), v(x[1], 0.0, north), Look::Stage);
            l.wall(v(x[0], DEEP, south), v(x[1], 0.0, REACH), Look::Stage);
        }
    }
    base(l, CURTAIN, NAVE, DEEP);
    // 구불구불 갈라진 바닥. 뛰어넘는 가운데는 곧다.
    for (x, way) in [(42.0, 1.0), (52.0, -1.0), (80.0, 1.0), (89.0, -1.0), (96.0, 1.0), (104.0, -1.0)] {
        ragged(l, o + x, way, NAVE, 3.2, [-1.6, 0.0]);
    }
    beam(l);
    chain(l);
    // 매달린 위층의 난간. 옆으로는 떨어지지 않는다. 갱은 예전처럼 좁다.
    for side in [-1.0f32, 1.0] {
        let wall = |l: &mut Level, x: [f32; 2], y: [f32; 2], z: [f32; 2], look: Look| {
            let z = z.map(|z| z * side);
            l.wall(v(x[0], y[0], z[0].min(z[1])), v(x[1], y[1], z[0].max(z[1])), look);
        };
        wall(l, [-1.0, 91.0], [11.4, 60.0], [5.0, 5.4], Look::Unseen);
        // 옆에서 볼 때 앞을 가리는 남쪽 것은 낮게만 보인다.
        wall(l, [131.0, 131.8], [0.0, 30.0], [5.0, 14.0], if side < 0.0 { Look::Stage } else { Look::Low(2.0) });
        wall(l, [131.0, 151.0], [0.0, 60.0], [5.0, 5.4], Look::Unseen);
        if side < 0.0 {
            wall(l, [131.8, 151.0], [0.0, 30.0], [5.0, 6.0], Look::Stage);
        }
        // 거울과 눈을 가릴 데에는 세우지 않는다.
        for x in [18.0, 56.0, 76.0, 93.0] {
            wall(l, [x - 0.65, x + 0.65], [0.0, 11.3], [4.6, 5.8], Look::Stage);
            // 위층 난간 밖으로 부러진 기둥이 솟아 있다. 동쪽 것은 넓은 뭍을 받친다.
            if x > 90.0 { continue }
            wall(l, [x - 0.6, x + 0.6], [11.3, 13.4 + (x * 1.3 + side).sin().abs() * 3.6], [5.6, 6.7], Look::Stage);
        }
        // 옆 복도의 높은 선반. 동전만 있고, 끝에서 가운데 길로 내려온다.
        let x = if side < 0.0 { [54.0, 78.0] } else { [105.0, 127.0] };
        wall(l, x, [0.0, 3.0], [10.5, 14.0], Look::Stage);
        coins(l, v(x[0] + 4.0, 3.8, side * 12.0), Vec3::X * 2.4, 7);
        blade(l, v(58.0, 0.9, side * 8.0), v(74.0, 0.9, side * 8.0), 260, 0.5, 0.9);
        for (n, x) in [116.0, 123.0].into_iter().enumerate() {
            stone(l, v(x, 10.4, side * 8.0), 0.0, n as u32 * 80 + 40);
        }
    }
    // 옆 복도에 무너져 내린 돌바닥과 담. 가운데의 두 길은 비운다.
    for (x, wide, tall, z) in [(5.2, 1.6, 1.1, 12.0), (8.6, 1.8, 2.3, 11.4), (12.2, 1.6, 0.8, 11.8), (26.0, 1.4, 1.6, 12.4), (34.4, 1.3, 0.7, 11.6), (91.0, 1.0, 1.4, 11.8), (107.0, 1.3, 1.0, 11.6)] {
        for side in [-1.0f32, 1.0] {
            // 양옆의 높이를 달리해 짝이 맞지 않게 한다. 거울과 등이 선 북쪽은 비운다.
            if side < 0.0 && (22.0..40.0).contains(&x) || side > 0.0 && x > 104.0 { continue }
            let tall = if side > 0.0 { tall } else { 2.9 - tall };
            let z = [z * side, 14.0 * side];
            l.wall(v(x - wide, 0.0, z[0].min(z[1])), v(x + wide, tall, z[0].max(z[1])), Look::Stage);
        }
    }
    // 대시를 배우고 바로 뚫는다. 다음 것은 빈틈 위에 있다.
    l.switch(SwitchKind::Orb(Skill::Dash), DASH, v(14.0, 1.4, 0.0));
    for x in [22.0, VEIL, 47.0, 85.5, 100.5] {
        drape(l, o + x, NAVE, [if (40.0..100.0).contains(&x) { -1.0 } else { 0.0 }, 11.0, 11.3]);
    }
    l.add_enemy(EnemyKind::Chaser, v(108.0, 0.6, 8.0), Vec3::X);
    // 갱. 동쪽의 쇠문 뒤에는 숨은 방이 있다.
    l.wall(v(131.0, 3.0, north), v(131.8, 11.3, south), Look::Stage);
    l.rough(o + 132.0, 1.0, [3.0, 11.3], NARROW);
    l.wall(v(137.2, 3.2, north), v(138.0, 24.0, south), Look::Stage);
    l.wall(v(137.2, 24.0, north), v(138.0, 60.0, south), Look::Unseen);
    l.rough(o + 137.0, -1.0, [3.2, 16.0], NARROW);
    l.seal(v(137.2, 0.0, north), v(137.8, 3.2, south), Element::Fire);
    for y in [0.8, 1.9] {
        coins(l, v(141.0, y, 0.0), Vec3::X * 1.2, 3);
    }
    l.add_fruit(v(146.0, 0.8, 0.0), true);

    // 위층
    fork(l);
    for span in [[30.0, 58.0], [0.0, 20.0]] {
        l.wall(v(span[0], 11.3, north), v(span[1], 12.0, south), Look::Stage);
    }
    for (x, way) in [(91.0, -1.0), (30.0, -1.0), (20.0, 1.0)] {
        ragged(l, o + x, way, NARROW, 1.6, [11.3, 12.0]);
    }
    l.wall(v(58.0, 11.3, north), v(72.0, 19.2, south), Look::Stage);
    for (x, low) in [(86.5, 11.3), (25.0, 9.0)] {
        drape(l, o + x, NARROW, [low, 20.0, 60.0]);
    }
    for (span, top) in [([72.0, 91.0], 6.0), ([20.0, 30.0], 6.0)] {
        l.net(along(CURTAIN, span), NARROW, top);
    }
    // 벽에 붙어 떨어진 사람도 받게 조금 넓다.
    l.net(along(CURTAIN, [41.0, 128.0]), NAVE, -3.5);
    // 갈고리는 탑보다 먼저 온 사람을 위한 것이다. 고리는 보물에만 쓴다.
    l.switch(SwitchKind::Orb(Skill::Hook), HOOK, v(52.0, 13.4, 0.0));
    l.hooks.push(Hook { pos: v(43.0, 21.0, 0.0), group: None });
    l.wall(v(33.0, 20.2, -5.0), v(40.0, 21.0, 5.0), Look::Stage);
    coins(l, v(34.0, 21.8, 0.0), Vec3::X * 1.4, 4);
    l.add_enemy(EnemyKind::Spiky, v(35.5, 12.6, 0.0), Vec3::X * 0.8);

    coins(l, v(45.4, 3.2, 0.0), Vec3::X * 1.6, 3);
    coins(l, v(62.0, 20.0, 0.0), Vec3::X * 1.6, 4);
    for (x, y, big) in [(39.0, 0.8, false), (55.0, 0.8, false), (129.0, 0.8, true), (94.0, 12.8, false), (16.0, 12.8, true)] {
        l.add_fruit(v(x, y, 0.0), big);
    }
    l.floor_mut().camps.extend([(6.5, 0.0), (54.5, 0.0), (105.5, 0.0), (127.5, 12.0), (55.0, 12.0), (14.0, 12.0)].map(|(x, y)| v(x, y, 2.0)));
    l.lower(v(-0.5, 1.0, 0.0), HEDGE);
    // 갱만 옆에서 본다. 뒤에서 다가가면 갱의 벽이 앞을 막으므로 아래층에서는 미리 돈다.
    l.zone(v(122.5, -20.0, NAVE[0]), v(128.5, 11.0, NAVE[1]), View::side(Vec3::NEG_Z, Vec3::ZERO));
    l.zone(v(128.5, -20.0, NAVE[0]), v(151.0, 60.0, NAVE[1]), View::side(Vec3::NEG_Z, Vec3::ZERO));
    l.zone(v(-1.0, 11.0, NAVE[0]), v(16.0, 60.0, NAVE[1]), View::follow(Vec3::NEG_Z));
    // 등 뒤의 문이 몸을 가리지 않게 옆에서 들어선다.
    l.zone(v(-1.0, -20.0, NAVE[0]), v(10.5, 11.0, NAVE[1]), chase(Vec3::NEG_Z, Shot { back: 9.0, up: 4.0, ..BEHIND }));
    // 갈라진 두 비탈에서는 우물 너머의 짝까지 한 화면에 담는다. 더 넓으면 물러난 화면이 동쪽 벽에 들어간다.
    l.both(v(99.0, 11.0, NAVE[0]), v(125.0, 60.0, NAVE[1]), chase(Vec3::NEG_X, Shot { back: 8.6, up: 4.6, ahead: 7.0, aim: 0.0, lens: 66.0, solid: true }));
    l.zone(v(-1.0, 11.0, NAVE[0]), v(128.5, 60.0, NAVE[1]), View::behind(Vec3::NEG_X));
    // 위층에서 떨어진 사람을 받아 올리는 그물까지는 위층이다. 아래층에서 두 번 뛰어서는 닿지 않는 높이다.
    for gap in [[19.0, 31.0], [71.0, 92.0]] {
        l.zone(v(gap[0], 7.0, north), v(gap[1], 11.0, south), View::behind(Vec3::NEG_X));
    }
    // 빛을 잇는 데서는 물러나 거울과 문 위의 눈을 함께 담는다.
    // 커튼을 깨고 나오면 거울 뒤의 구석에서, 빛이 문 위의 눈으로 뻗는 것을 함께 본다.
    l.both(v(32.4, -20.0, NAVE[0]), v(40.4, 11.0, NAVE[1]), View::Fixed(Pose { lens: 72.0, ..Pose::new(v(31.3, 6.6, -12.7), v(38.6, 3.1, -3.5)) }));
    // 마지막 거울과 찢어진 바닥과 갱의 눈
    l.both(v(108.4, -20.0, NAVE[0]), v(130.9, 11.0, NAVE[1]), View::Fixed(Pose { lens: 62.0, ..Pose::new(v(103.5, 9.0, 9.4), v(119.0, 2.2, -4.0)) }));
    l.zone(v(23.0, -20.0, NAVE[0]), v(40.4, 11.0, NAVE[1]), chase(Vec3::X, Shot { back: 9.5, up: 4.0, aim: 2.9, lens: 72.0, ..BEHIND }));
    l.zone(v(-1.0, -20.0, NAVE[0]), v(128.5, 11.0, NAVE[1]), View::behind(Vec3::X));
}

pub(crate) fn bot(b: &Bot, x: f32) -> Input {
    let v = |x: f32, y: f32| at(CURTAIN, x, y, 0.0);
    let y = b.feet().y;
    let grounded = b.p.ground.is_some();
    match y {
        ..11.8 if x > 131.6 => if x > 135.8 && grounded { b.go(v(134.0, 0.0).x, 0.0, 0.0) } else { b.climb(1.0) },
        ..8.0 if (23.0..41.0).contains(&x) && !b.on(EYE) => light_up(b),
        // 거울 곁에서 문 앞으로 돌아온다.
        ..8.0 if (30.6..41.0).contains(&x) && (b.p.pos.z).abs() > 1.4 => b.walk(v(37.0, 0.0)),
        ..8.0 if (44.0..if b.on(LAST) { 129.0 } else { 131.6 }).contains(&x) => flood(b, x),
        ..8.0 => reach(b, v(if x > 126.0 { 134.0 } else { x + 9.0 }, 0.0)),
        _ => match x {
            98.5.. => {
                let z = b.p.pos.z;
                let side = if z.abs() > 1.5 { z.signum() } else if b.i == 0 { -1.0 } else { 1.0 };
                reach(b, spot(ramp(side, x - 4.0)).with_y(y))
            }
            94.5.. => reach(b, v(93.0, 12.0)),
            91.0.. => reach(b, v(x - 9.0, 12.0)),
            72.0.. => ride(b, 2, v(68.0, 19.2)),
            58.0.. => reach(b, v(50.0, 12.0)),
            31.0.. => reach(b, v(x - 9.0, 12.0)),
            _ => reach(b, v(8.0, 12.0)),
        },
    }
}
