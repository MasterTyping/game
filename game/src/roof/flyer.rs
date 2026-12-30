//! 넷째 방 "일곱 부벽"의 모습. 자리와 부딪히는 것은 `sim::roof::flyer`가, 모형의 크기는 `assets/scans/flyer.py`가 정한다.
//!
//! 바람바퀴가 돌면 밧줄이 당겨져 돛이 비키고, 돛이 비킨 만큼 바람길이 건너간다. 바퀴와 밧줄과 돛은 스위치 하나를 함께 따른다.

use std::f32::consts::{PI, TAU};
use std::sync::LazyLock;

use glam::{Quat, Vec3};
use sim::level::SwitchKind;
use sim::roof::flyer::{AXIS, ENTRY, ROLL, ROOF, TURN, TURRETS, beside, fallen, great, hubs, mast, side, spot, step_up, ways};
use sim::World;

use super::{FLAME, KIT, put};
use crate::hud::COLORS;
use crate::links::Links;
use crate::models::{hex, instance, random};
use crate::render::{GLOW, Instance, PLAIN};
use crate::shapes::Shape::{self, *};
use crate::sound::{HISS, Note, TAIKO, WOOD};
use crate::{devices, fx, roof_air, worn};

pub const PARTS: &[(Shape, &str)] = &[
    (FlyWay0, "FlyWay0"),
    (FlyWay1, "FlyWay1"),
    (FlyStub, "FlyStub"),
    (FlyWay2, "FlyWay2"),
    (FlyWay3, "FlyWay3"),
    (FlyWay4, "FlyWay4"),
    (FlyWay5, "FlyWay5"),
    (FlyWay6, "FlyWay6"),
    (FlyRise, "FlyRise"),
    (FlyApse0, "FlyApse0"),
    (FlyApse1, "FlyApse1"),
    (FlyApse2, "FlyApse2"),
    (FlyTerrace, "FlyTerrace"),
    (FlyDrum, "FlyDrum"),
    (FlyYard, "FlyYard"),
    (FlyTurret, "FlyTurret"),
    (FlyPinnacle, "FlyPinnacle"),
    (FlyGate, "FlyGate"),
    (FlyMast, "FlyMast"),
    (FlyGantry, "FlyGantry"),
    (FlyStand, "FlyStand"),
    (FlySail, "FlySail"),
    (FlyGreat, "FlyGreat"),
];
const _: () = assert!(FlyGreat as usize - FlyWay0 as usize + 1 == PARTS.len() && !KIT.is_empty());

/// 부벽의 모형이 원점으로 삼는 반지름. `flyer.py`의 `OUT`이다.
const OUT: f32 = 28.0;
/// 돛대에서 활대의 가운데까지, 활대의 높이, 활대를 당기는 줄이 매인 끝.
const YARD: [f32; 3] = [3.35, 8.3, 6.1];
/// 큰 돛의 활대가 걸린 높이와 떨어져 걸친 높이.
const HUNG: [f32; 2] = [4.9, 0.28];
/// 뾰족한 돌이 선 부벽과 반지름과 쪽. 바퀴와 돛의 틀이 선 데는 비운다.
const PINNACLES: [(usize, f32, f32); 10] = [(0, 33.0, 1.0), (0, 33.0, -1.0), (2, 33.4, 1.0), (2, 33.4, -1.0), (3, 30.4, 1.0), (3, 30.4, -1.0), (4, 33.4, 1.0), (4, 33.4, -1.0), (6, 32.6, 1.0), (6, 32.6, -1.0)];

/// 켜진 등의 발. 지붕의 문 양옆과 문 안, 들어온 문의 안쪽, 되돌아온 굽이의 마루다.
static LAMPS: LazyLock<[Vec3; 5]> = LazyLock::new(|| [beside(0, 9.9, 2.5, ROOF), beside(0, 9.9, -2.5, ROOF), beside(0, 53.2, -2.05, 0.0), spot(14.7, side(0) + 22.5, 4.0), spot(14.7, side(4) + 40.0, 13.4)]);

/// 모형의 +x가 `n`번 부벽의 바깥을 보게 돌린다.
fn outward(n: usize) -> Quat {
    Quat::from_rotation_y(side(n).to_radians())
}

/// 모형의 +z가 `way`를 보게 돌린다.
fn facing(way: Vec3) -> Quat {
    Quat::from_rotation_y(way.x.atan2(way.z))
}

/// 길의 높이. 뾰족한 돌의 발을 맞춘다.
fn floor(n: usize) -> f32 {
    [0.0, -0.6, 3.0, 7.2, 9.6, 10.6, 10.6][n]
}

pub fn decor(out: &mut Vec<Instance>) {
    let entry = outward(0);
    for (n, shape) in [FlyWay0, FlyWay1, FlyWay2, FlyWay3, FlyWay4, FlyWay5, FlyWay6].into_iter().enumerate() {
        put(out, shape, spot(OUT, side(n), 0.0), outward(n), Vec3::ONE);
    }
    put(out, FlyStub, spot(OUT, side(1), 0.0), outward(1), Vec3::ONE);
    for shape in [FlyApse0, FlyApse1, FlyApse2, FlyTerrace, FlyDrum] {
        put(out, shape, AXIS, entry, Vec3::ONE);
    }
    put(out, FlyYard, AXIS + Vec3::Y * ROOF, entry, Vec3::ONE);
    for a in TURRETS.map(|a| side(0) + a) {
        put(out, FlyTurret, spot(OUT, a, 0.0), Quat::from_rotation_y(a.to_radians()), Vec3::ONE);
    }
    let (foot, way) = step_up();
    put(out, FlyRise, foot, super::along(way), Vec3::ONE);
    put(out, FlyGate, beside(0, ENTRY - 2.0, 0.0, 0.0), entry, Vec3::ONE);
    for (n, r, right) in PINNACLES {
        let turn = if right > 0.0 { facing(ways(n)[1]) * Quat::from_rotation_y(-PI / 2.0) } else { facing(-ways(n)[1]) * Quat::from_rotation_y(-PI / 2.0) };
        put(out, FlyPinnacle, beside(n, r, right * 3.1, floor(n)), turn, Vec3::ONE);
    }
    put(out, FlyMast, mast()[0], outward(3), Vec3::ONE);
    put(out, FlyGantry, great(), facing(ways(5)[0]), Vec3::ONE);
    put(out, FlyStand, hubs()[1].1, facing(-ways(4)[0]), Vec3::ONE);
    for (n, &at) in LAMPS.iter().enumerate() {
        put(out, VilLamp, at, Quat::from_rotation_y(at.x), Vec3::ONE);
        out.push(instance(VilLampGlass, at, Quat::from_rotation_y(at.x), Vec3::ONE, (hex(0xffb060) * if n < 2 { 2.0 } else { 1.6 }).extend(1.0), GLOW));
    }
    // 낮은 지붕과 뜰의 돌 틈에 난 풀과, 탑의 벽을 탄 담쟁이.
    for n in 0..90u32 {
        let luck = |k: u32| random(n * 13 + k + 4100);
        let [from, to, high] = sim::roof::flyer::ROOFS[n as usize % 5];
        let a = side(0) + from + (to - from) * luck(0);
        let r = 9.4 + 4.8 * luck(1);
        put(out, if luck(2) < 0.7 { VilWeeds } else { VilGrassB }, spot(r, a, high - 0.05), Quat::from_rotation_y(luck(3) * TAU), Vec3::splat(0.35 + 0.45 * luck(4)));
        if n % 4 == 0 {
            put(out, VilIvy, spot(8.72, a, high + 1.0 + 2.6 * luck(5)), Quat::from_rotation_y((a + 90.0).to_radians()), Vec3::splat(1.1 + 0.8 * luck(6)));
        }
    }
}

/// 성가대 탑이 선 바위와 먼 산, 구름 위의 성.
pub fn surround(out: &mut Vec<Instance>) {
    put(out, VilYard, AXIS - Vec3::Y * 29.5, Quat::IDENTITY, Vec3::new(3.2, 1.0, 3.2));
    for ridge in super::RIDGES {
        put(out, ridge, AXIS - Vec3::Y * 34.0, Quat::from_rotation_y(1.2), Vec3::new(88.0, 36.0, 88.0));
    }
    for n in 0..90u32 {
        let luck = |k: u32| random(n * 17 + k + 9300);
        let (shape, size) = [(VilTree, 1.3), (VilDeadTree, 1.4), (VilTreeB, 1.4), (VilBoulder, 2.4), (VilTree, 1.0)][n as usize % 5];
        put(out, shape, spot(24.0 + 62.0 * luck(0).sqrt(), 360.0 * luck(1), -29.5), Quat::from_rotation_y(luck(2) * TAU), Vec3::splat(size * (0.8 + 0.5 * luck(3))));
    }
    // 부벽의 기둥마다 바위에서 솟는다.
    for n in 0..7u32 {
        let luck = |k: u32| random(n * 17 + k + 8200);
        let size = Vec3::new(1.8 + 0.6 * luck(0), 1.5 + 0.6 * luck(1), 1.8 + 0.6 * luck(2));
        put(out, [VilCrag0, VilCrag1, VilCrag2][n as usize % 3], spot(36.0 + 4.0 * luck(3), side(n as usize) + 6.0 * luck(4), -31.0), Quat::from_rotation_y(luck(5) * TAU), size);
        put(out, [VilCrag1, VilCrag0][n as usize % 2], spot(19.0, side(n as usize) + 22.0, -31.0), Quat::from_rotation_y(luck(6) * TAU), size * 0.9);
    }
    let (at, turn) = (spot(118.0, side(5) + 14.0, -14.0), facing(-(spot(1.0, side(5) + 14.0, 0.0) - AXIS)));
    put(out, VilCastleCrag, at, turn, Vec3::new(1.5, 2.2, 1.5));
    put(out, VilCastle, at, turn, Vec3::splat(1.5));
    out.push(instance(VilCastleLights, at, turn, Vec3::splat(1.5), (hex(0xffb060) * 1.4).extend(1.0), GLOW));
}

/// 두 끝 사이에 제 무게로 처진 밧줄.
fn slack(out: &mut Vec<Instance>, from: Vec3, to: Vec3, deep: f32) {
    let on = |k: u32| { let s = k as f32 / 12.0; from.lerp(to, s) - Vec3::Y * deep * 4.0 * s * (1.0 - s) };
    (0..12).for_each(|k| devices::cord(out, CordRope, on(k), on(k + 1), 1.0));
}

/// 바람바퀴 셋과 두 돛과 그 사이의 밧줄, 구르기와 활공을 배우는 천 조각.
pub fn machines(out: &mut Vec<Instance>, world: &World, links: &Links, t: f32, time: f32) {
    let level = &world.level;
    let find = |group: usize| level.switches.iter().position(|s| s.group == group);
    let on = |n: usize| level.switches[n].on_until >= world.tick.max(1);
    let eased = |group: usize| find(group).map_or(0.0, |n| links.eased(n, on(n), t));
    let struck = |group: usize| find(group).filter(|&n| on(n)).and_then(|n| links.age(n, t)).map_or(0.0, |age| (-age / 26.0).exp());

    // 둘 중 하나만 돌아도 가운데 돛은 비킨다.
    let pulled = eased(TURN[0]).max(eased(TURN[1]));
    let down = fallen(level);
    let [foot, top] = mast();
    let [front, right] = ways(3);
    let sway = 0.05 * (time * 0.8).sin() * (1.0 - pulled);
    // 돛대를 축으로 길의 왼쪽에서 바깥쪽으로 돈다.
    let turn = Quat::from_rotation_y(-(pulled * 1.45 + sway));
    let along = turn * -right;
    put(out, FlySail, foot + along * YARD[0] + Vec3::Y * YARD[1], turn * facing(front), Vec3::new(1.0, 1.0, 1.0 - 0.7 * pulled));
    let end = foot + along * YARD[2] + Vec3::Y * (YARD[1] + 0.1);
    let head = top - Vec3::Y * 0.1;
    devices::cord(out, CordRope, head, end, 1.0);
    for (n, (group, hub)) in hubs().into_iter().enumerate() {
        let (look, spun) = match n {
            0 => (front, eased(group)),
            1 => (-ways(4)[0], eased(group)),
            _ => (ways(5)[0], down),
        };
        let own = facing(look);
        put(out, GutWheel, hub, own * Quat::from_rotation_z(spun * 2.0 * TAU + 0.06 * (time * 0.9 + n as f32).sin()), Vec3::ONE);
        let hit = struck(group);
        if hit > 0.02 {
            fx::swirl(out, hub, own * Quat::from_rotation_x(PI / 2.0), 1.0 + 0.9 * (1.0 - hit), 1.1, 0.7 * hit);
        }
        let drum = hub + own * Vec3::new(0.0, 0.2, 0.145);
        match n {
            0 => devices::cord(out, CordRope, drum, head, 1.0),
            // 건너편의 바퀴도 같은 돛대의 머리를 당긴다.
            1 => slack(out, drum, head, 2.6 - 1.4 * pulled),
            _ => {}
        }
    }

    // 큰 돛은 줄이 풀리면 활대째 떨어져 문턱에 구겨진다.
    let sink = down * down;
    let (at, own) = (great(), facing(ways(5)[0]));
    let yard = at + Vec3::Y * (HUNG[0] + (HUNG[1] - HUNG[0]) * sink) + ways(5)[0] * 0.25 * sink;
    let flap = 1.0 + 0.10 * (time * 1.1).sin() * (1.0 - down);
    put(out, FlyGreat, yard, own, Vec3::new(1.0, (1.0 - sink * 0.95).max(0.05), flap + 1.4 * sink));
    let beam = at + Vec3::Y * 6.95;
    for s in [-2.3, 2.3] {
        let off = own * Vec3::X * s;
        if down < 1.0 {
            devices::cord(out, CordRope, beam + off, yard + off + Vec3::Y * 0.1, 1.0);
        }
    }
    let drum = hubs()[2].1 + own * Vec3::new(0.0, 0.2, 0.145);
    devices::cord(out, CordRope, drum, beam + own * Vec3::new(0.0, 0.2, 0.0), 1.0);

    // 부벽 끝에 널어 둔 돛 조각. 배운 순간 줄에서 풀려 끊긴 데를 넘어 건너편까지 굴러 난다.
    if let Some(n) = find(ROLL) {
        let s = &level.switches[n];
        let [out_of, right] = ways(1);
        let road = s.pos - Vec3::Y * 1.3;
        let (a, b) = (road + right * 2.95, road - right * 2.95);
        for foot in [a, b] {
            super::pole(out, VilPost, foot - Vec3::Y * 1.0, foot + Vec3::Y * 3.5);
        }
        devices::cord(out, CordRope, a + Vec3::Y * 3.35, b + Vec3::Y * 3.35, 0.8);
        let rest = road + Vec3::Y * 3.3;
        let gone = if on(n) { links.age(n, t).map_or(1.0, |age| (age / 130.0).min(1.0)) } else { 0.0 };
        let size = Vec3::new(0.40, 0.30, 0.45);
        if s.kind == SwitchKind::Orb(sim::rpg::Skill::Beast) && gone < 1.0 {
            // 나는 동안에는 눕고, 처음 얼마간은 앞으로 구른다.
            let flown = rest + out_of * 27.0 * gone + Vec3::Y * (2.4 * (gone * PI).sin() - 5.0 * gone);
            let lie = Quat::from_rotation_x(-(gone * 9.0).min(1.0) * (PI / 2.0 + TAU * (1.0 - (1.0 - gone).powi(3))));
            let wave = Quat::from_rotation_x(0.16 * (time * 1.9).sin() * (1.0 - gone)) * Quat::from_rotation_z(0.25 * (gone * 11.0).sin());
            put(out, FlySail, flown, facing(out_of) * lie * wave, size * (1.0 - gone.powi(6)).max(0.01));
        }
    }
}

/// 바람길과 등불과 문에서 새는 빛, 돛에서 이는 먼지.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    winds(out, world, time, t);
    let flames: Vec<Vec3> = LAMPS.iter().map(|at| *at + FLAME).collect();
    for (n, at) in flames.iter().enumerate() {
        worn::fire(out, *at - Vec3::Y * 0.05, 0.22, 1.0, time, n as u32 * 7);
    }
    // 지붕의 문은 처음 선 자리에서도 켜진 문으로 보인다.
    let glow = hex(0xffa850);
    for (y, size, power) in [(1.5, 3.4, 0.60), (2.4, 5.6, 0.34), (2.6, 9.5, 0.16)] {
        fx::sprite(out, spot(7.6, side(0), ROOF + y), size, (glow, power * (0.93 + 0.07 * (time * 2.3).sin())), (0, 0.0, 0.0));
    }
    // 문 위의 창은 뜰의 턱에 가리지 않아, 갈 곳을 처음부터 알린다.
    let pane = spot(8.3, side(0), 25.6);
    out.push(instance(Box, pane, outward(0), Vec3::new(0.05, 2.7, 1.66), (glow * 1.1).extend(1.0), GLOW));
    for z in [-0.28, 0.28] {
        out.push(instance(Box, pane + outward(0) * Vec3::new(0.05, 0.0, z), outward(0), Vec3::new(0.06, 2.8, 0.07), hex(0x1c1a18).extend(1.0), PLAIN));
    }
    for y in [-0.7, 0.0, 0.7] {
        out.push(instance(Box, pane + outward(0) * Vec3::new(0.05, y, 0.0), outward(0), Vec3::new(0.06, 0.06, 1.66), hex(0x1c1a18).extend(1.0), PLAIN));
    }
    fx::sprite(out, spot(9.2, side(0), 25.6), 5.5, (glow, 0.32), (0, 0.0, 0.0));
    roof_air::air(out, world, time, t, &[], &flames);
}

/// 이 방의 바람길. 빛나는 관 대신 실려 가는 흙먼지와 마른 잎과 가는 바람결로 보인다.
fn winds(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let Some(floor) = &world.level.floor else { return };
    let near = |at: Vec3| world.players.iter().flatten().map(|p| p.pos.distance(at)).fold(f32::INFINITY, f32::min);
    for (n, c) in floor.currents.iter().enumerate().filter(|(_, c)| c.flow > 0.0 && floor.room(c.at(0, 0.0)) == 3) {
        let long = c.seen_length();
        for k in 0..(long * 2.2) as u32 {
            let luck = |i: u32| random(n as u32 * 977 + k * 31 + i);
            let far = (luck(1) * long + time * c.speed * (0.75 + 0.35 * luck(0))) % long;
            let on = |far: f32| c.seen((far / long).clamp(0.0, 1.0));
            let way = (on(far + 0.8) - on(far - 0.8)).normalize_or(Vec3::X);
            let right = way.cross(Vec3::Y).normalize_or(Vec3::X);
            let spin = Quat::from_axis_angle(way, luck(2) * TAU + time * (0.8 + luck(3)));
            let at = on(far) + spin * right * c.radius() * (0.15 + 0.6 * luck(4));
            // 두 끝에서 스러지고, 멀면 옅다.
            let shown = (far.min(long - far) / 4.0).min(1.0) * c.flow * ((60.0 - near(at)) / 25.0).clamp(0.0, 1.0);
            if shown <= 0.01 {
                continue;
            }
            match k % 5 {
                0 | 1 => {
                    let lean = Quat::from_axis_angle(right, time * (2.0 + 3.0 * luck(5))) * spin;
                    out.push(instance(WindLeaf, at, lean, Vec3::splat((0.24 + 0.14 * luck(6)) * shown), hex([0x7a5a34, 0x6a6238, 0x8a4f2c][k as usize % 3]).extend(1.0), PLAIN));
                }
                2 | 3 => fx::trail(out, at, way, (0.09, 3.0 + 2.0 * luck(5)), (hex(0xdfe6e4), 0.26 * shown), k * 17),
                // 가까운 먼지는 사람을 가리지 않게 옅다.
                _ => fx::sprite(out, at, 1.5 + 1.1 * luck(5), (hex(0xb8b2a6), 0.38 * shown * (near(at) / 5.0).min(1.0)), (11, luck(6), 0.25 + 0.5 * luck(7))),
            }
        }
        // 회오리를 세울 자리에는 잎이 감겨 오른다.
        let done = c.arrive.is_some_and(|g| world.level.group_on(g, world.tick)) || c.line > 0;
        for (m, at) in c.lift.into_iter().chain(c.relay.map(|r| r.1)).enumerate().filter(|_| !done) {
            for k in 0..14u32 {
                let luck = |i: u32| random(m as u32 * 57 + k * 13 + i + 6000);
                let p = (time * (0.35 + 0.2 * luck(0)) + luck(1)).fract();
                let turn = Quat::from_rotation_y(-(luck(2) * TAU + time * 3.0));
                let spot = at + turn * Vec3::X * (0.5 + 0.6 * p) + Vec3::Y * (0.2 + 3.0 * p);
                out.push(instance(WindLeaf, spot, turn * Quat::from_rotation_z(time * 2.0 + luck(3) * TAU), Vec3::splat(0.26 * (p * PI).sin().max(0.02)), hex([0x7a5a34, 0x6a6238, 0x8a4f2c][k as usize % 3]).extend(1.0), PLAIN));
            }
            fx::swirl(out, at + Vec3::Y * 1.4, Quat::IDENTITY, 0.8, 2.6, 0.22);
        }
    }
    // 실려 가는 사람의 뒤로 저마다의 색으로 바람이 갈라진다.
    for (i, p, ride) in world.players.iter().enumerate().filter_map(|(i, p)| { let p = p.as_ref()?; Some((i, p, p.stream?)) }) {
        let (at, way) = (p.prev_pos.lerp(p.pos, t), floor.currents[ride.current].way(ride.line, ride.far));
        for k in 0..3 {
            let side = Quat::from_axis_angle(way, k as f32 * TAU / 3.0 + time * 2.0) * way.cross(Vec3::Y).normalize_or(Vec3::X);
            fx::trail(out, at + side * 0.65 - way * 0.3, way, (0.12, 3.4), (hex(COLORS[i]), 0.55), i as u32 * 40 + k * 9);
        }
    }
}

/// 큰 돛이 떨어진 자리의 먼지. 돛이 바닥에 닿을 무렵 인다.
pub fn cue(out: &mut Vec<Instance>, at: Vec3, age: f32, seed: u32) {
    let p = (age - 32.0) / 26.0;
    for i in 0..if (0.0..1.0).contains(&p) { 16 } else { 0 } {
        let luck = |k: u32| random(seed.wrapping_add(i * 11 + k));
        let way = Quat::from_rotation_y(luck(0) * TAU) * Vec3::X * (0.6 + 2.6 * luck(1)) * (0.5 + 0.5 * p.sqrt());
        fx::puff(out, at + way + Vec3::Y * (0.3 + 0.8 * p * luck(2)), 0.6 + 0.8 * luck(3), hex(0x4a4843), (seed.wrapping_add(i), p));
    }
}

/// 줄이 풀리고, 무거운 삼베가 펄럭이며 떨어져, 활대가 돌바닥을 친다.
pub const FALL: (f32, &[Note]) = (0.60, &[Note::new(&WOOD, 0.0, 0.10, 260.0, 170.0, 0.8), Note::new(&HISS, 0.04, 0.6, 380.0, 1300.0, 0.7), Note::new(&TAIKO, 0.62, 0.5, 74.0, 40.0, 1.3), Note::new(&WOOD, 0.63, 0.12, 210.0, 130.0, 1.0)]);
