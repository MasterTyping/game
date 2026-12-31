//! 방4 "장미창 다리"의 모습. 자리와 규칙은 `sim::glass::rose`, 모형은 `assets/scans/gla_rose.py`가 정한다.
//!
//! 지붕이 무너진 본당의 동쪽 끝이다. 부러진 기둥 셋과 옆 통로의 벽이 남았고, 머리의 벽에 덧창을 닫은 장미창이 걸렸다.

use std::f32::consts::{PI, TAU};

use glam::{Quat, Vec3};
use sim::World;
use sim::glass::rose::{GABLE, GATHER, LEDGE, OPENING, PILLARS, STEPS, STONE, TOGETHER, WAKE, WINDOW, center, from, front, lancet, local, onward, rails, root, staged, stone};
use sim::glass::turn;
use sim::level::Switch;

use super::{along, bay, facing, glass, pillar, rail, tangent};
use crate::crystal::light::{MOONLIGHT, ray};
use crate::hall::{Lamp, Mood};
use crate::models::{hex, instance, random};
use crate::render::{Instance, PLAIN, SCAN};
use crate::roof::put;
use crate::shapes::Shape::{self, *};
use crate::sound::{BELL, IRON, Note, TAIKO, WIND, WOOD};
use crate::{devices, fx};

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[
    (RosPier0, "RosPier0"),
    (RosPier1, "RosPier1"),
    (RosHead, "RosHead"),
    (RosTop, "RosTop"),
    (RosTread, "RosTread"),
    (RosPlinth, "RosPlinth"),
    (RosSlab, "RosSlab"),
    (RosRoot0, "RosRoot0"),
    (RosRoot1, "RosRoot1"),
    (RosCreep, "RosCreep"),
    (RosGable, "RosGable"),
    (RosLedge, "RosLedge"),
    (RosBridge, "RosBridge"),
    (RosLancet, "RosLancet"),
    (RosArcade, "RosArcade"),
    (RosHeap, "RosHeap"),
    (RosPanes0, "RosPanes0"),
    (RosPanes1, "RosPanes1"),
    (RosPanes2, "RosPanes2"),
    (RosPanes3, "RosPanes3"),
    (RosPanes4, "RosPanes4"),
    (RosLeafL, "RosLeafL"),
    (RosLeafR, "RosLeafR"),
    (RosRoof, "RosRoof"),
    (RosLantern, "RosLantern"),
];

/// 기둥들이 솟은 바닥.
const GROUND: f32 = -12.0;
/// 창이 열리는 동안 달의 높이(도)가 바뀌는 처음과 끝.
const MOON: [f32; 2] = [34.0, 22.0];
/// 그동안 달이 왼쪽으로 옮겨 가는 각(도). 창 한가운데의 빛추가 드리운 그림자가 두 사람의 그림자를 비켜 눕는다.
const DRIFT: f32 = 14.0;
/// 벽에 달린 도르래 셋. 창을 보고 오른쪽과 위로 잰다. `gla_rose.py`의 `PULLEYS`와 같다.
const PULLEYS: [[f32; 2]; 3] = [[-4.45, 9.75], [-6.05, 6.3], [-8.2, 6.3]];
/// 창살을 드는 추가 매달린 높이와 떨어지는 길이.
const HUNG: [f32; 2] = [5.3, 3.9];

fn eased(p: f32) -> f32 {
    let p = p.clamp(0.0, 1.0);
    p * p * (3.0 - 2.0 * p)
}

/// 둘째 기둥의 옆구리에 달린 등(각, 높이). 뿌리와 매달린 돌을 비춘다.
const HUNG_LIGHTS: [[f32; 2]; 2] = [[-99.0, 13.0], [-173.0, 11.6]];

/// 그 등의 불.
fn flank([a, y]: [f32; 2]) -> Vec3 {
    from(1, PILLARS[1].1 + 0.15 + 0.62, a, y - 0.70)
}

/// 켜진 창에서 방 안으로 드는 달빛의 수평 방향.
fn inward() -> Vec3 {
    -(turn(WINDOW[0] + DRIFT) * Vec3::X)
}

/// 창이 켜진 뒤로 지난 틱.
fn age(world: &World, t: f32) -> Option<f32> {
    world.level.floor.as_ref()?.glass.rose.lit.map(|at| at as f32 + t)
}

/// 두 사람이 한 줄로 서서 그림자를 바라보는 중이면, 모이기 시작한 뒤로 지난 틱.
fn posed(world: &World) -> Option<u32> {
    world.level.floor.as_ref()?.glass.rose.joined.filter(|&t| t >= GATHER && staged(world))
}

/// 창이 켜진 정도(0~1).
fn opened(world: &World, t: f32) -> f32 {
    age(world, t).map_or(0.0, |a| eased(a / OPENING as f32))
}

/// 창벽의 앞면에서, 창을 보고 오른쪽으로 `x`, 길에서 위로 `y`, 이쪽으로 `z`.
fn wall(x: f32, y: f32, z: f32) -> Vec3 {
    front(GABLE[0] - z, -x, PILLARS[2].0.y + y)
}

/// 창벽에 붙는 것이 보는 쪽.
fn facade() -> Quat {
    facing(-(turn(WINDOW[0]) * Vec3::X))
}

/// 부러진 기둥 하나. `foot`까지 쌓은 겉과 머리, 돌바닥이다.
fn pier(out: &mut Vec<Instance>, top: Vec3, r: f32, seed: u32) {
    let wide = r / 5.0;
    let lay = |k: u32| turn(45.0 * k as f32 + 22.5 * (seed % 2) as f32);
    for n in 0..((top.y - GROUND) / 5.6).ceil() as u32 {
        for k in 0..8 {
            let worn = random(seed * 91 + n * 8 + k) < 0.22;
            put(out, if worn { RosPier1 } else { RosPier0 }, top - Vec3::Y * (0.30 + 5.6 * (n + 1) as f32), lay(k), Vec3::new(wide, 1.0, wide));
        }
    }
    put(out, RosTop, top, turn(seed as f32 * 77.0), Vec3::new(wide, 1.0, wide));
}

/// 움직이지 않는 것.
pub fn decor(out: &mut Vec<Instance>) {
    // 층계: 돌벽 위에 얹은 디딤돌
    let mut steps = STEPS.clone();
    steps.insert(0, steps[0] + (steps[0] - steps[1]).normalize() * 2.6);
    for (n, (at, dir)) in along(&steps, 0.56).into_iter().enumerate() {
        let luck = |k: u32| random(n as u32 * 17 + k + 900);
        put(out, RosTread, at - Vec3::Y * 0.03 * luck(0), facing(dir.with_y(0.0)) * Quat::from_rotation_y((luck(1) - 0.5) * 0.07 + PI * f32::from(luck(2) < 0.5)), Vec3::new(1.0 + 0.05 * luck(3), 1.0, 1.0));
    }
    for (at, dir) in along(&steps, 1.95) {
        put(out, RosPlinth, at - Vec3::Y * 0.28, facing(dir.with_y(0.0)), Vec3::ONE);
    }
    rails().iter().for_each(|road| rail(out, road));
    for (n, (top, r)) in PILLARS.into_iter().enumerate() {
        pier(out, top, r, n as u32);
    }
    // 갈비홍예의 밑동은 길과 뿌리를 비켜 남았다.
    for (n, a) in [(0, 120.0), (0, 175.0), (1, 60.0), (1, 130.0), (1, 300.0), (2, 105.0), (2, 200.0), (2, 285.0)] {
        let (top, r) = PILLARS[n];
        put(out, RosHead, top - Vec3::Y * 0.12, turn(a), Vec3::new(r / 5.0, 1.0, r / 5.0));
    }
    // 뿌리는 돌이 매달린 쪽의 옆구리를 덮었다.
    let toward = -onward(0);
    let a = (-toward.z).atan2(toward.x).to_degrees();
    put(out, RosCreep, PILLARS[1].0 - Vec3::Y * 0.2, turn(a), Vec3::ONE);
    put(out, RosCreep, PILLARS[1].0 - Vec3::Y * 9.0, turn(a + 14.0), Vec3::new(1.02, 1.0, 1.02));
    for [a, y] in HUNG_LIGHTS {
        put(out, RosLantern, from(1, PILLARS[1].1 + 0.15, a, y), turn(a), Vec3::ONE);
    }
    // 담쟁이가 창벽의 밑과 셋째 기둥을 덮었다.
    for k in 0..15u32 {
        let luck = |n: u32| random(k * 11 + n + 5200);
        put(out, VilIvy, wall(-10.6 + 1.15 * k as f32, -5.0 - 11.0 * luck(0), 0.12), facade(), Vec3::splat(1.6 + 1.4 * luck(1)));
    }
    for k in 0..12u32 {
        let luck = |n: u32| random(k * 11 + n + 5400);
        let a = 150.0 + 13.0 * k as f32;
        put(out, VilIvy, from(2, PILLARS[2].1 + 0.12, a, PILLARS[2].0.y - 7.0 - 8.0 * luck(0)), tangent(a), Vec3::splat(1.4 + 0.8 * luck(1)));
    }
    // 창벽과 그 앞의 길
    put(out, RosGable, wall(0.0, 0.0, 0.0), facade(), Vec3::ONE);
    put(out, RosLedge, wall(-3.5, 0.0, 0.0), facade(), Vec3::ONE);
    put(out, RosBridge, wall(0.0, 0.0, GABLE[0] - LEDGE[0]), facade(), Vec3::ONE);
    put(out, RosLancet, lancet().with_y(PILLARS[1].0.y), facade(), Vec3::ONE);
    ruins(out);
}

/// 무너진 본당의 나머지. 남쪽 옆 통로의 벽과, 낮게 부러진 기둥과, 떨어진 돌무더기다.
fn ruins(out: &mut Vec<Instance>) {
    let at = |x: f32, z: f32| Vec3::new(x, GROUND, z);
    for (x, z, a, tall) in [(56.0, 34.0, 4.0, 0.78), (66.5, 33.0, 6.0, 1.0), (77.0, 31.6, 9.0, 0.92), (87.0, 29.6, 12.0, 0.70), (72.0, -24.0, 184.0, 1.0), (61.6, -23.4, 184.0, 0.74)] {
        put(out, RosArcade, at(x, z), Quat::from_rotation_y((a as f32).to_radians()), Vec3::new(1.0, tall, 1.0));
    }
    for (n, (x, z, high, r)) in [(76.0, 19.0, 9.0, 3.4), (99.0, 20.0, 5.0, 3.6), (52.0, -9.0, 4.0, 3.6), (60.5, -13.0, 12.0, 3.4)].into_iter().enumerate() {
        pier(out, at(x, z).with_y(GROUND + high), r, 5 + n as u32);
    }
    for (n, (x, z)) in [(66.0, 13.0), (68.0, -1.5), (81.0, 0.0), (86.0, 11.5), (83.0, -13.0), (71.0, 26.0), (93.0, 27.0), (54.0, -2.0), (101.5, 6.5), (64.0, -18.0), (57.0, 27.0)].into_iter().enumerate() {
        let s = 0.9 + 0.7 * random(n as u32 + 640);
        put(out, RosHeap, at(x, z) - Vec3::Y * 0.1, turn(n as f32 * 67.0), Vec3::splat(s));
    }
}

/// 장미창과 그 앞의 덧창. `age`는 켜진 뒤의 틱이다. 한가운데가 먼저 살아나고 덧창이 한 짝씩 열리며 빛이 가장자리로 번진다.
fn window(out: &mut Vec<Instance>, age: Option<f32>) {
    let at = center();
    let rot = facade();
    let wide = WINDOW[3] / 2.0;
    let size = Vec3::new(wide, wide, 4.0);
    let since = |late: f32, long: f32| age.map_or(0.0, |a| eased((a - late) / long));
    for (n, pane) in [RosPanes0, RosPanes1, RosPanes2, RosPanes3, RosPanes4].into_iter().enumerate() {
        glass(out, pane, at, rot, size, 0.22 + 1.25 * since(4.0 + 17.0 * n as f32, 22.0), 0.97);
    }
    // 꽃잎 사이로 하늘이 새지 않게 같은 유리를 반 칸 돌려 뒤에 한 겹 더 끼운다.
    glass(out, GlaRoseGlass, at - rot * Vec3::Z * 0.12, rot * Quat::from_rotation_z(PI / 12.0), size, 0.14 + 0.9 * since(20.0, 70.0), 0.97);
    // 거의 불투명한 것은 유리 다음에 그려지고 그림자를 드리우지 않는다. 살과 열린 덧창의 그림자가 바닥을 저미면 겹치는 두 그림자가 읽히지 않는다.
    let from = out.len();
    put(out, GlaRose, at, rot, size);
    let solid = out.len();
    // 유리는 그림자를 드리우지 않으므로, 닫힌 동안 달빛을 막을 판을 창 뒤에 둔다. 열리며 줄어든다.
    let shut = 2.1 * wide * (1.0 - since(10.0, 80.0));
    if shut > 0.0 {
        out.push(instance(Cylinder, at - rot * Vec3::Z * 0.5, rot * Quat::from_rotation_x(PI / 2.0), Vec3::new(shut, 0.05, shut), hex(0x14161a).extend(1.0), PLAIN));
    }
    let shutters = out.len();
    // 덧창은 꽃잎 사이의 돌살에 돌쩌귀를 두고 두 짝씩 앞으로 열린다. 활짝 열리면 돌살 앞에 모로 선다.
    for petal in 0..12 {
        let open = since(12.0 + 5.0 * petal as f32, 26.0);
        // 마지막에 한 번 되튄다.
        let shake = age.map_or(0.0, |a| { let a = (a - 38.0 - 5.0 * petal as f32).max(0.0); if a > 0.0 { 0.10 * (-a / 14.0).exp() * (a * 0.5).sin() } else { 0.0 } });
        let ajar = 0.05 + 0.10 * random(petal + 71);
        let angle = ajar + (1.50 - ajar) * open - shake;
        for (side, leaf) in [(1.0, RosLeafL), (-1.0, RosLeafR)] {
            let rib = TAU * (petal as f32 + if side > 0.0 { 0.0 } else { 1.0 }) / 12.0;
            put(out, leaf, at + rot * Vec3::Z * 0.24, rot * Quat::from_rotation_z(rib) * Quat::from_rotation_x(side * angle), Vec3::ONE);
        }
    }
    for n in (from..solid).chain(shutters..out.len()) {
        out[n].color.w = 0.999;
    }
}

/// 뿌리가 든 돌과, 물을 머금으면 굵어지며 돌을 밀어 올리는 뿌리.
fn lifted(out: &mut Vec<Instance>, world: &World, time: f32) {
    let Some((high, fed)) = root(world) else { return };
    let part = ((high - STONE[1]) / (STONE[2] - STONE[1])).clamp(0.0, 1.0);
    let top = stone(high);
    // 매달린 돌은 마르면 조금 기울어 있다.
    put(out, RosSlab, top, turn(45.0), Vec3::ONE);
    let (into, side) = (onward(0), onward(0).cross(Vec3::Y));
    let swell = 0.72 + 0.40 * part + if fed { 0.06 * (time * 5.0).sin() * (1.0 - part) + 0.08 } else { 0.0 };
    // 마른 뿌리는 잿빛이고, 물이 오르면 짙고 푸르다.
    let tone = Vec3::new(1.25, 1.12, 0.95).lerp(Vec3::new(0.95, 1.12, 0.66), eased(part + 0.35 * f32::from(u8::from(fed))));
    for k in 0..9u32 {
        let luck = |n: u32| random(k * 13 + n + 4400);
        let off = (k as f32 - 4.0) * 0.86;
        let r = (0.07 + 0.09 * luck(0) * luck(0)) * swell;
        // 기둥의 옆구리에서 나와 돌의 밑에 닿는다. 낮을 때는 늘어지고, 오르면 밑에서 받쳐 선다.
        let from = PILLARS[1].0 - into * (PILLARS[1].1 + 0.1 - off * off * 0.12) + side * off;
        let from = from.with_y(STONE[1] - 1.6 - 4.6 * luck(1) + 3.4 * part * luck(7));
        let to = top - Vec3::Y * 1.75 + side * off * 0.34 + into * (0.4 * luck(2) - 0.1);
        let sag = (1.9 + 1.1 * luck(3)) * (1.0 - 0.75 * part);
        let knee = from.lerp(to, 0.45) - into * (1.0 + 0.6 * luck(4)) * part - Vec3::Y * sag + side * (luck(5) - 0.5) * 2.0;
        let spot = |t: f32| from.lerp(knee, t).lerp(knee.lerp(to, t), t) + side * (t * 9.0 + k as f32).sin() * 0.07;
        const PARTS: u32 = 9;
        for n in 0..PARTS {
            let [a, b] = [n, n + 1].map(|n| spot(n as f32 / PARTS as f32));
            let thin = r * (1.25 - 0.45 * n as f32 / PARTS as f32);
            let rot = Quat::from_rotation_arc(Vec3::Y, (b - a).normalize_or(Vec3::Y)) * Quat::from_rotation_y(n as f32 * 0.8);
            out.push(Instance { form: SCAN, ..instance(if (n + k) % 2 == 0 { RosRoot0 } else { RosRoot1 }, a, rot, Vec3::new(thin, a.distance(b), thin), tone.extend(1.0), PLAIN) });
        }
        // 빨려 올라가는 물방울
        if fed && part < 1.0 {
            let run = (time * 0.9 + luck(6)).fract();
            fx::sprite(out, spot(run) + Vec3::Y * r, 0.32, (hex(0x9fd8ff), 0.5 * (run * PI).sin()), (0, 0.0, 0.0));
        }
    }
}

/// 매 프레임 그리는 장치.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let age = age(world, t);
    let open = opened(world, t);
    window(out, age);
    lifted(out, world, time);
    for g in floor_gates(world) {
        let b = &world.level.blocks[g.block];
        let foot = b.center - Vec3::Y * b.half.y;
        put(out, GlaGrate, foot, b.rot, Vec3::new(b.half.x / 2.2, b.half.y / 2.5, 1.0));
        // 떨어지는 추가 도르래를 돌아 창살을 든다.
        let [_, over, door] = PULLEYS.map(|[x, y]| wall(x, y, 0.5));
        devices::cord(out, CordChain, foot + Vec3::Y * b.half.y * 2.0, door, 0.9);
        devices::cord(out, CordChain, over, door, 0.9);
        let weight = over - Vec3::Y * (PULLEYS[1][1] - HUNG[0] + HUNG[1] * eased(g.t));
        devices::cord(out, CordChain, weight, over, 0.9);
        put(out, GlaWeight, weight, facade(), Vec3::splat(1.9));
    }
    for (n, light) in HUNG_LIGHTS.map(flank).into_iter().enumerate() {
        crate::worn::fire(out, light, 0.20, 1.0, time, 90 + n as u32);
    }
    // 달빛은 창벽 너머의 하늘에서부터 짙어지며 든다.
    for k in 1..12 {
        ray(out, lancet() + sim::glass::rose::MOON.normalize() * 1.1 * k as f32, lancet(), 0.17, 0.018, time);
    }
    if open > 0.0 {
        let (at, y) = (center(), PILLARS[2].0.y);
        fx::sprite(out, at, 1.5, (MOONLIGHT, 0.35 * open), (0, 0.0, 0.0));
        // 꽃잎을 지나 다리와 셋째 기둥으로 비껴 드는 달빛. 내려앉은 달과 나란하다.
        let inward = inward();
        let across = inward.cross(Vec3::Y);
        for (n, (x, up)) in [(-0.62, -0.10), (-0.34, 0.24), (0.33, 0.12), (0.60, -0.22)].into_iter().enumerate() {
            let pane = at + across * x * WINDOW[3] / 2.0 + Vec3::Y * up * WINDOW[3] / 2.0;
            let far = (pane.y - y) / MOON[1].to_radians().tan();
            ray(out, pane, (pane + inward * far).with_y(y + 0.05), 0.62, 0.13 * open, time + n as f32 * 3.0);
        }
    }
    // 겹친 그림자 속에 남는 두 사람의 등불. 저마다의 발치에서 그림자 쪽으로 비친다.
    if let Some(since) = posed(world) {
        let glow = eased(((since - GATHER) as f32 + t - 30.0) / 40.0) * eased(((GATHER + TOGETHER - since) as f32 - t) / 30.0);
        for spot in flames(world) {
            fx::sprite(out, spot, 0.42 + 0.03 * (time * 7.0 + spot.x).sin(), (hex(0xffa850), 0.9 * glow), (1, 0.0, 0.0));
            fx::sprite(out, spot + Vec3::Y * 0.22, 0.55, (hex(0xff8a34), 0.28 * glow), (0, 0.0, 0.0));
        }
    }
}

fn floor_gates(world: &World) -> impl Iterator<Item = &sim::level::Gate> {
    world.level.gates.iter().filter(|g| g.group == WAKE)
}

/// 선 사람마다 창 쪽으로 잰 자리.
fn feet(world: &World) -> Vec<f32> {
    world.players.iter().flatten().filter(|p| p.active()).map(|p| local(p.pos)[0]).collect()
}

/// 겹친 그림자 위의 두 등불. 앞사람과 뒷사람의 그림자가 저마다 하나씩 품고, 혼자면 제 그림자가 둘을 다 품는다. 나란히 두면 눈처럼 보이므로 앞뒤로 놓는다.
pub fn flames(world: &World) -> Vec<Vec3> {
    let spot = |n: f32, far: f32| front(n, 0.0, PILLARS[2].0.y + 0.16) + inward() * far;
    match feet(world)[..] {
        [n] => [1.5, 2.7].map(|far| spot(n, far)).into(),
        ref feet => feet.iter().map(|&n| spot(n, 2.2)).collect(),
    }
}

/// 스위치 `s`에 딸린 이 방의 그림. 빛추의 추가 당기는 사슬이 창 가장자리의 도르래를 돌아 문 위로 간다.
pub fn gear(out: &mut Vec<Instance>, _: &World, s: &Switch, _: Option<f32>, wheel: Option<Vec3>, _: f32) {
    if let Some(wheel) = wheel.filter(|_| s.group == WAKE) {
        let [edge, over, _] = PULLEYS.map(|[x, y]| wall(x, y, 0.5));
        devices::cord(out, CordChain, wheel, edge, 0.8);
        devices::cord(out, CordChain, edge, over, 0.8);
    }
}

/// 이 방의 장치가 바꾸는 빛. 매 프레임 불리고, 방의 날씨에서 처음 값이 온다.
pub fn mood(world: &World, t: f32, mood: &mut Mood, glows: &mut Vec<Lamp>) {
    glows.extend(HUNG_LIGHTS.map(flank).map(|at| Lamp { at, radius: 13.0, color: hex(0xffc48c) * 7.5, seed: at.x }));
    let open = opened(world, t);
    if open <= 0.0 {
        return;
    }
    // 창 너머의 달이 내려앉아 두 사람의 그림자가 길어진다.
    let turn = Quat::from_axis_angle(mood.sun.cross(Vec3::Y).normalize(), (MOON[0] - MOON[1]).to_radians() * -open);
    mood.sun = Quat::from_rotation_y(DRIFT.to_radians() * open) * turn * mood.sun;
    mood.key *= 1.0 + 0.6 * open;
    // 유리에 머문 달빛이 창 앞의 돌과 사람에게 번진다.
    // 그림자를 바라보는 동안에는 바닥을 고루 밝히지 않게 줄인다.
    let fill = if posed(world).is_some() { 5.0 } else { 16.0 };
    glows.push(Lamp { at: front(WINDOW[1] - 3.0, 0.0, WINDOW[2]), radius: 20.0, color: MOONLIGHT * fill * open, seed: 0.0 });
}

/// 문 너머로 이어지는 본채. 창벽의 등에 붙어 왼쪽으로 달아나는 회랑과, 그 끝의 빛우물 탑이다. 문이 거기로 간다.
fn house(out: &mut Vec<Instance>) {
    let y = PILLARS[2].0.y;
    let ahead = turn(WINDOW[0]) * Vec3::X;
    for k in 0..5 {
        for (n, kind) in [k % 2, 1, 1].into_iter().enumerate() {
            bay(out, kind, front(14.9, 9.4 + 4.3 * k as f32, y - 5.8 - 11.1 * n as f32), ahead, 1.0);
        }
    }
    put(out, RosRoof, front(14.5, 18.6, y + 5.6), facade(), Vec3::ONE);
    // 창벽의 오른쪽으로는 허물어진 옆벽이 낮아지며 이어진다.
    put(out, RosArcade, front(13.2, -14.2, GROUND), facade(), Vec3::new(1.36, 1.36, 1.3));
    pillar(out, front(27.0, 36.0, y + 15.0), 9.5, 48.0);
}

/// 방 밖에 보이는 것. `decor`와 달리 방의 자리에서 잘리지 않는다. 동남쪽 봉우리에 다음 층의 기중기가 서 있다.
pub fn beyond(out: &mut Vec<Instance>) {
    house(out);
    let (at, way, size) = (Vec3::new(214.0, 4.0, 96.0), Quat::from_rotation_y(-1.9), 2.6);
    for (x, z, s) in [(0.0, 6.0, 3.4), (-24.0, 2.0, 2.6), (24.0, 4.0, 2.8)] {
        put(out, VilCastleCrag, at.with_y(GROUND - 4.0) + Vec3::new(x, 0.0, z), Quat::from_rotation_y(x), Vec3::new(s, 1.0, s));
    }
    put(out, CastleCrane, at, way, Vec3::splat(size));
}

/// `Event::Cue(8 * (방 + 1) + n)`의 소리.
pub const SOUNDS: [super::Sound; 8] = [
    // 물을 빨아들인 뿌리가 삐걱이며 굵어진다.
    (0.6, &[Note::new(&WIND, 0.0, 0.7, 420.0, 900.0, 0.4), Note::new(&WOOD, 0.05, 0.4, 92.0, 118.0, 0.7), Note::new(&WOOD, 0.32, 0.4, 78.0, 104.0, 0.7), Note::new(&WOOD, 0.62, 0.5, 98.0, 132.0, 0.6), Note::new(&TAIKO, 0.10, 0.6, 58.0, 70.0, 0.5)]),
    (0.4, &[Note::new(&WOOD, 0.0, 0.4, 124.0, 86.0, 0.6), Note::new(&WOOD, 0.35, 0.4, 104.0, 74.0, 0.5), Note::new(&WIND, 0.0, 0.8, 700.0, 300.0, 0.3)]),
    // 사슬이 당겨지고 덧창 열두 쌍이 차례로 젖혀진다.
    (0.6, &[Note::new(&IRON, 0.0, 0.1, 520.0, 480.0, 0.5), Note::new(&IRON, 0.12, 0.1, 560.0, 500.0, 0.4), Note::new(&WOOD, 0.25, 0.3, 180.0, 130.0, 0.6), Note::new(&WOOD, 0.42, 0.3, 210.0, 150.0, 0.5), Note::new(&WOOD, 0.58, 0.3, 170.0, 125.0, 0.6), Note::new(&WOOD, 0.75, 0.3, 200.0, 140.0, 0.5), Note::new(&WOOD, 0.92, 0.3, 160.0, 115.0, 0.6), Note::new(&TAIKO, 1.05, 0.6, 72.0, 46.0, 0.7)]),
    // 꽃잎 열둘이 차례로 울린다.
    (0.55, &[
        Note::new(&BELL, 0.05, 0.9, 523.3, 523.3, 0.5), Note::new(&BELL, 0.17, 0.9, 587.3, 587.3, 0.45), Note::new(&BELL, 0.29, 0.9, 659.3, 659.3, 0.45), Note::new(&BELL, 0.41, 0.9, 784.0, 784.0, 0.45),
        Note::new(&BELL, 0.53, 0.9, 880.0, 880.0, 0.4), Note::new(&BELL, 0.65, 0.9, 1046.5, 1046.5, 0.4), Note::new(&BELL, 0.77, 0.9, 1174.7, 1174.7, 0.4), Note::new(&BELL, 0.89, 0.9, 1318.5, 1318.5, 0.35),
        Note::new(&BELL, 1.01, 0.9, 1568.0, 1568.0, 0.35), Note::new(&BELL, 1.13, 0.9, 1760.0, 1760.0, 0.3), Note::new(&BELL, 1.25, 1.2, 2093.0, 2093.0, 0.3), Note::new(&BELL, 1.37, 1.8, 1046.5, 1046.5, 0.5),
    ]),
    super::QUIET,
    super::QUIET,
    super::QUIET,
    super::QUIET,
];

/// `Event::Cue(8 * (방 + 1) + n)`이 난 자리에 피는 빛. `n`은 0에서 7까지다.
pub fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    // 덧창에서 털리는 묵은 먼지
    if n == 2 && age < 60.0 {
        for k in 0..14 {
            let luck = |n: u32| random(seed + k * 7 + n);
            let (a, r) = (TAU * luck(0), 4.0 * luck(1).sqrt());
            let spot = at + facade() * (Vec3::new(a.cos() * r, a.sin() * r, 0.7 + age * 0.012) - Vec3::Y * age * 0.02 * luck(2));
            crate::roof::gutter::mist(out, spot, 1.6, 0.35, (seed + k, age / 60.0));
        }
    }
}

/// 사람이 디디는 이 방의 모형. 발밑에 그림이 있는지 재는 시험이 읽는다.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[RosTread, RosTop, RosLedge, RosBridge];

/// 길이 지나지만 `decor`에 발판이 없는 자리. 일부러 끊은 데와 `scene`이 그리는 움직이는 발판이다.
#[cfg(test)]
pub fn bare(p: Vec3) -> bool {
    // 돌과 언 빛이 잇는 두 틈
    PILLARS.iter().all(|(top, r)| top.with_y(0.0).distance(p.with_y(0.0)) > r - 0.6) && p.x > 62.0 && p.x < 91.0
}
