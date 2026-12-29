//! 셋째 방 "그물 짓는 다락"의 모습. 자리와 부딪히는 것은 `sim::roof::loft`가, 모형의 크기는 `assets/scans/loft.py`가 정한다.
//!
//! 뭉치와 밧줄과 굴대와 그물은 모두 문이 열린 정도 둘(`lift`, `tight`)만 따라 움직여, 뭉치가 떨어지는 만큼 줄이 달리고 그물이 당겨진다.

use std::f32::consts::{PI, TAU};
use std::sync::LazyLock;

use glam::{Mat4, Quat, Vec3};
use sim::World;
use sim::level::{Block, Look};
use sim::roof::loft::{AXIS, BALE, BULK, CUP, DOORWAY, DROPPED, G, HEAD, LOOPS, NET, PIT, RAIL, RISE, SIDE, SILL, SLACK, TAUT, THROWN, WALL, WIDE, at, bale, frame, lamps, lift, local, on, posts, small_bale, spot, steps, tight, turn, ways};
use sim::rpg::Event;
use sim::spell::Spell;
use sim::RADIUS;

use super::{FLAME, KIT, put};
use crate::links::Links;
use crate::models::{hex, instance, random};
use crate::render::{GLOW, Instance, PLAIN};
use crate::shapes::Shape::{self, *};
use crate::sound::{HISS, Note, TAIKO, WOOD};
use crate::weather::{self, DUSK};
use crate::{devices, fx, worn};

pub const PARTS: &[(Shape, &str)] = &[
    (LoftNet, "LoftNet"),
    (LoftScreen, "LoftScreen"),
    (LoftSides, "LoftSides"),
    (LoftWall0, "LoftWall0"),
    (LoftWall1, "LoftWall1"),
    (LoftWall2, "LoftWall2"),
    (LoftWall3, "LoftWall3"),
    (LoftRoof0, "LoftRoof0"),
    (LoftRoof1, "LoftRoof1"),
    (LoftFloor, "LoftFloor"),
    (LoftArch, "LoftArch"),
    (LoftDoor, "LoftDoor"),
    (LoftLanding, "LoftLanding"),
    (LoftDeck0, "LoftDeck0"),
    (LoftDeck1, "LoftDeck1"),
    (LoftDeck2, "LoftDeck2"),
    (LoftDeck3, "LoftDeck3"),
    (LoftDeck4, "LoftDeck4"),
    (LoftFace, "LoftFace"),
    (LoftFrame, "LoftFrame"),
    (LoftSill, "LoftSill"),
    (LoftNetSmall, "LoftNetSmall"),
    (LoftNetHalf, "LoftNetHalf"),
    (LoftBale, "LoftBale"),
    (LoftRoller, "LoftRoller"),
    (LoftLoops, "LoftLoops"),
    (LoftGloves0, "LoftGloves0"),
    (LoftGloves1, "LoftGloves1"),
    (LoftGloves2, "LoftGloves2"),
];
const _: () = assert!(LoftGloves2 as usize - LoftNet as usize + 1 == PARTS.len() && !KIT.is_empty());

/// 삼실에서 이는 마른 먼지. 제 빛이 없는 그림이라 어둡게 적는다.
const DUST: u32 = 0x4a4843;
/// 두 뭉치와 거기 매인 밧줄과 짓다 만 그물은 새 삼이라 멀리서도 밝게 떠 보인다. 곁의 등불에 주황으로 타지 않게 조금 차다.
const PALE: Vec3 = Vec3::new(2.2, 2.3, 2.4);
/// 저녁 볕이 드는 창 셋의 각과 높이, 볕이 길에 닿기까지의 거리. 모형 `LoftWall`에 뚫린 자리다.
const WINDOWS: [[f32; 3]; 3] = [[172.7, 9.5, 11.7], [141.8, 8.8, 9.1], [122.2, 14.7, 13.5]];
/// 그물의 가운데. 모형 `LoftNet`과 `LoftFrame`의 원점이다.
const MIDDLE: f32 = (NET[0] + NET[1]) / 2.0;
/// 그물 앞의 굴대. 줄은 그 위를 넘는다.
const AXLE: [f32; 2] = [13.75, 13.47];
const THIN: f32 = 0.13;
/// 매달린 뭉치의 가운데의 `g`와 높이, 뭉치의 가운데에서 줄을 맨 고리까지.
const HUNG: [f32; 2] = [17.0, 11.2];
const RING: f32 = 0.86;

/// 켜진 등의 발과 크기. 장갑의 들보에는 작은 것을 얹고, 길의 벽 쪽에도 셋을 세운다.
static LAMPS: LazyLock<Vec<(Vec3, f32)>> = LazyLock::new(|| {
    let own = lamps().into_iter().zip([1.0, 1.0, 0.5, 0.8]);
    own.chain([14.0, 70.0, 85.0].map(|s| (on(s) + ways(s)[1] * 2.15, 1.0))).collect()
});

/// 모형의 +z가 `way`를 보게 돌린다.
fn facing(way: Vec3) -> Quat {
    Quat::from_rotation_y(way.x.atan2(way.z))
}

pub fn decor(out: &mut Vec<Instance>) {
    let (still, goal) = (Quat::IDENTITY, turn());
    let up = |y: f32| AXIS + Vec3::Y * y;
    let door = at(DOORWAY[0], 0.0, SILL);
    let middle = at(MIDDLE, 0.0, TAUT);
    for (shape, foot, turn) in [
        (LoftWall0, up(12.0), still),
        (LoftWall1, up(12.0), still),
        (LoftWall2, up(12.0), still),
        (LoftWall3, up(12.0), still),
        (LoftRoof0, up(HEAD), still),
        (LoftRoof1, up(HEAD), still),
        (LoftFloor, up(PIT), still),
        (LoftDeck0, AXIS, still),
        (LoftDeck1, AXIS, still),
        (LoftDeck2, AXIS, still),
        (LoftDeck3, AXIS, still),
        (LoftDeck4, AXIS, still),
        (LoftArch, at(-27.0, 0.0, 0.0), goal),
        (LoftDoor, door, goal),
        (LoftLanding, door, goal),
        (LoftSill, door, goal),
        (LoftFrame, middle, goal),
        (LoftSides, middle, goal),
        (LoftNetHalf, spot(26.75, 160.0, 9.5), Quat::from_rotation_y(70f32.to_radians())),
        (LoftNetSmall, on(78.5), facing(ways(78.5)[0])),
    ] {
        let tone = match shape {
            // 비가 들지 않는 데의 나무라 바깥의 것보다 누렇게 말랐다. 함께 든 돌과 쇠는 `loft.py`가 미리 이만큼 식혀 두었다.
            LoftDeck0 | LoftDeck1 | LoftDeck2 | LoftDeck3 | LoftDeck4 | LoftFrame | LoftSill => Vec3::new(1.40, 1.20, 1.0),
            LoftNetHalf => PALE,
            _ => Vec3::ONE,
        };
        out.push(instance(shape, foot, turn, Vec3::ONE, tone.extend(1.0), PLAIN));
    }
    for (foot, high, way) in steps() {
        put(out, LoftFace, foot, facing(way), Vec3::new(1.0, high / 5.2, 1.0));
    }
    // 앞의 막은 문턱 밑에서 늘어진 그물까지 석 줄로 내려온다.
    for (row, lat) in (0..3).flat_map(|row| [(row, -2.0), (row, 2.0)]) {
        put(out, LoftScreen, at(NET[1], lat, 22.5 - 3.4 * row as f32), goal, Vec3::new(1.0, 3.4 / 3.0, 1.0));
    }
    // 해마다 한 켤레씩 걸린 장갑. 왼쪽 끝의 것이 가장 바랬고 마지막 것은 아직 검다.
    for (k, shape) in [LoftGloves0, LoftGloves0, LoftGloves1, LoftGloves1, LoftGloves1, LoftGloves2, LoftGloves2].into_iter().enumerate() {
        let peg = at(RAIL[0] - 0.3, 0.78 * (3.5 - k as f32), RAIL[1] - 0.02);
        let tone = Vec3::splat(if k == 6 { 0.4 } else { 1.0 });
        out.push(instance(shape, peg, goal * Quat::from_rotation_y(PI), Vec3::ONE, tone.extend(1.0), PLAIN));
    }
    for &(foot, size) in LAMPS.iter() {
        put(out, VilLamp, foot, Quat::from_rotation_y(foot.x), Vec3::splat(size));
        out.push(instance(VilLampGlass, foot, Quat::from_rotation_y(foot.x), Vec3::splat(size), (hex(0xffb060) * 1.6).extend(1.0), GLOW));
    }
}

/// 능력을 배우는 장면의 눈이 비켜 갈 기둥들. 발걸이의 팔이 나온 기둥도 든다.
pub fn clutter() -> impl Iterator<Item = Block> {
    let arm = on(3.0) + ways(3.0)[1] * 2.62;
    posts().chain(frame()).chain([[arm, arm + Vec3::Y * 3.0]]).map(|[foot, top]| Block { center: foot.midpoint(top), half: Vec3::new(0.2, foot.distance(top) / 2.0, 0.2), rot: Quat::IDENTITY, look: Look::Prop })
}

/// 문 너머의 바위와 먼 산. 탑이 막혀 있어 문으로 내다보이는 쪽에만 둔다. 바위가 이보다 높으면 창으로 드는 볕을 가린다.
pub fn surround(out: &mut Vec<Instance>) {
    for (shape, g, lat, y, size, spin) in [(VilCrag0, 62.0, 17.0, 4.0, Vec3::new(1.8, 2.6, 1.8), 0.6), (VilCrag1, 58.0, -13.0, 2.0, Vec3::new(1.7, 2.2, 1.7), 2.0)] {
        put(out, shape, at(g, lat, y), Quat::from_rotation_y(spin), size);
    }
    for ridge in super::RIDGES {
        put(out, ridge, AXIS - Vec3::Y * 50.0, Quat::from_rotation_y(3.1), Vec3::new(84.0, 60.0, 84.0));
    }
}

/// 뭉치와 그물을 잇는 굵고 옅은 밧줄.
fn rope(out: &mut Vec<Instance>, from: Vec3, to: Vec3) {
    let first = out.len();
    devices::cord(out, CordRope, from, to, 1.1);
    out[first..].iter_mut().for_each(|i| i.color = (PALE * 0.6).extend(1.0));
}

/// 두 끝 사이를 `by`로 당겨 굽힌 밧줄.
fn slack(out: &mut Vec<Instance>, from: Vec3, by: Vec3, to: Vec3) {
    let on = |k: u32| { let s = k as f32 / 10.0; from.lerp(by, s).lerp(by.lerp(to, s), s) };
    (0..10).for_each(|k| rope(out, on(k), on(k + 1)));
}

/// 늘어진 큰 그물의 겉이 팽팽할 때보다 내려간 깊이. `x`와 `z`는 그물의 가운데에서 잰 거리다. 두 옆과 뒤는 틀에 매였고, 앞은 줄이 놓여 함께 처진다.
fn sag(x: f32, z: f32, tight: f32) -> f32 {
    (TAUT - SLACK) * (1.0 - tight) * (1.0 - (x / WIDE).powi(4)) * (1.0 - (-z / (NET[1] - MIDDLE)).max(0.0).powi(4))
}

/// 큰 그물의 뼈 81개. 규칙의 그물은 판판하므로, 선 사람의 둘레를 발밑까지 눌러 발이 그물에 닿게 한다.
fn sagging(tight: f32, feet: &[Vec3], ripple: f32) -> impl Iterator<Item = f32> {
    (0..81).map(move |n| {
        let (x, z) = ((n % 9) as f32 - 4.0, (n / 9) as f32 * 1.25 - 5.0);
        let press = |p: &Vec3| {
            let need = TAUT - p.y - sag(p.x, p.z - MIDDLE, tight);
            let near = (-((x - p.x).hypot(z - p.z + MIDDLE) / 1.7).powi(4)).exp();
            need.clamp(0.0, TAUT - SLACK) * near
        };
        ripple * (1.0 - (x / 4.0).powi(2)) * (1.0 - (z / 5.0).powi(2)) - sag(x, z, tight) - feet.iter().map(press).fold(0.0, f32::max)
    })
}

/// 큰 뭉치의 가운데. 들린 자리에서 받침의 끝을 넘어 떨어져 매달린다.
fn hoisted(lift: f32, tight: f32) -> Vec3 {
    if tight <= 0.0 {
        return bale() + Vec3::Y * RISE * lift;
    }
    let out = 1.0 - (1.0 - (tight / 0.8).min(1.0)).powi(2);
    let top = SLACK + BULK + RISE;
    at(CUP + (HUNG[0] - CUP) * out, 0.0, top + (HUNG[1] - top) * tight * tight)
}

/// 그물이 던질 때마다 그 뒤로 지난 틱. `great`면 큰 그물이다.
fn thrown(world: &World, great: bool, t: f32) -> impl Iterator<Item = f32> {
    let own = move |p: Vec3| (local(p).z > 0.0) == great;
    world.notices.iter().filter(move |n| n.event == Event::Cue(THROWN) && own(n.pos)).map(move |n| (world.tick - n.tick) as f32 + t)
}

/// 튕긴 뒤에 잦아드는 떨림. 둘이 잇달아 튕겨도 앞의 떨림이 끊기지 않게 더한다.
fn quiver(ages: impl IntoIterator<Item = f32>, last: f32, fast: f32) -> f32 {
    ages.into_iter().map(|age| (-age / last).exp() * (age * fast).sin()).sum::<f32>().clamp(-1.0, 1.0)
}

/// 두 뭉치와 두 그물, 그 사이의 밧줄과 굴대, 두 번 뛰기를 배우는 발걸이.
pub fn machines(out: &mut Vec<Instance>, bones: &mut Vec<Mat4>, world: &World, links: &Links, t: f32, time: f32) {
    let level = &world.level;
    let (up, pulled) = (lift(level), tight(level));
    let age = |group: usize| level.switches.iter().position(|s| s.group == group && s.on_until >= world.tick.max(1)).and_then(|n| links.age(n, t));
    let goal = turn();

    let feet: Vec<Vec3> = world.players.iter().flatten().filter_map(|p| {
        let p = local(p.prev_pos.lerp(p.pos, t)) - Vec3::Y * RADIUS;
        (p.x.abs() < WIDE + 0.3 && (NET[0] - 0.3..NET[1] + 0.3).contains(&p.z) && (SLACK - 0.3..SLACK + (TAUT - SLACK) * pulled + 0.15).contains(&p.y)).then_some(p)
    }).collect();
    let first = bones.len() as u32 + 1;
    bones.extend(sagging(pulled, &feet, 0.5 * quiver(thrown(world, true, t), 14.0, 0.45)).map(|y| Mat4::from_translation(Vec3::Y * y)));
    out.push(Instance { bones: first, ..instance(LoftNet, at(MIDDLE, 0.0, TAUT), goal, Vec3::ONE, Vec3::ONE.extend(1.0), PLAIN) });

    // 다 들리지 않은 뭉치에 분 바람은 뭉치를 받침의 턱에 부딪게 할 뿐이다. 밑의 길에서 분 것은 닿지 않는다.
    let blown = world.players.iter().flatten().filter(|p| p.pos.distance(bale()) < 10.0 && (p.pos.y - bale().y).abs() < 3.0).filter_map(|p| p.cast.filter(|c| c.0 == Spell::Gust)).map(|(_, at)| (world.tick - at) as f32 + t);
    // 넘어가는 순간에 자세가 튀지 않게 몇 틱에 걸쳐 잦아든다.
    let held = (1.0 - pulled * 5.0).max(0.0);
    let rock = held * 0.30 * quiver(blown.reduce(f32::min), 13.0, 0.36);
    // 매달린 뒤에는 받침의 옆을 두드리며 잦아든다.
    let swing = if pulled < 1.0 { 0.0 } else { 0.35 * quiver(age(BALE).map(|a| (a - 40.0).max(0.0)), 40.0, 0.11).abs() };
    let hoist = hoisted(up, pulled) + G * (rock * 0.5 + swing);
    let whirled = if pulled > 0.0 { 0.0 } else { up * TAU } + held * up * 0.25 * (time * 5.0).sin();
    let tilt = goal * Quat::from_rotation_x(rock - pulled.min(0.8) * (0.8 - pulled.min(0.8)) * 3.3) * Quat::from_rotation_y(whirled);
    out.push(instance(LoftBale, hoist, tilt, Vec3::ONE, PALE.extend(1.0), PLAIN));

    // 두 가닥의 줄은 그물 앞의 테에서 굴대를 넘어 뭉치의 고리로 간다. 길이는 늘 같아, 남는 만큼 받침 옆에 처진다.
    // 가운데에는 사람이 서고 막의 이음줄이 지나므로 두 옆으로 벌린다.
    let ring = hoist + tilt * Vec3::Y * RING;
    let roller = at(AXLE[0], 0.0, AXLE[1] + THIN);
    let front: Vec<f32> = sagging(pulled, &feet, 0.0).skip(8 * 9).collect();
    let long = (at(HUNG[0], 0.0, HUNG[1] + RING) - roller).length();
    let spare = (1.0 - roller.distance(ring) / long).clamp(0.0, 0.65) / 0.65;
    for side in [1.0, -1.0] {
        let over = roller + SIDE * side;
        rope(out, at(NET[1], side, TAUT + front[if side > 0.0 { 5 } else { 3 }]), over);
        slack(out, over, over.midpoint(ring).lerp(at(AXLE[0], side * 1.3, SLACK), spare), ring);
    }
    put(out, LoftRoller, at(AXLE[0], 0.0, AXLE[1]), goal * Quat::from_rotation_x(pulled * 1.7 / THIN), Vec3::ONE);

    // 작은 그물이 던질 때마다 매달린 뭉치가 함께 튄다.
    let (small, _) = small_bale();
    let [front, left] = ways(78.5);
    let jerk = 0.28 * quiver(thrown(world, false, t), 15.0, 0.36);
    let pulley = small.with_y(AXIS.y + 13.58);
    // 그물에서 온 줄과 스치지 않게 바퀴의 바깥쪽으로 드리운다.
    let small = small - left * 0.17 + Vec3::Y * jerk;
    out.push(instance(LoftBale, small, facing(ways(80.0)[0]) * Quat::from_rotation_z(0.03 * (time * 0.8).sin()), Vec3::splat(0.64), PALE.extend(1.0), PLAIN));
    let tied = on(78.5) - left * 2.5 + front * 1.5 - Vec3::Y * 0.16;
    [(tied, pulley + left * THIN), (pulley - left * 0.17, small + Vec3::Y * RING * 0.64)].iter().for_each(|&(a, b)| rope(out, a, b));

    // 발걸이는 늘 조금 흔들리고, 배운 순간에는 막 밟고 뛴 것처럼 크게 흔들린다.
    let kick = age(LOOPS).map_or(0.0, |age| 0.55 * (-age / 70.0).exp() * (age * 0.10).sin());
    put(out, LoftLoops, on(3.0) + Vec3::Y * 2.45, facing(ways(3.0)[0]) * Quat::from_rotation_x(kick + 0.035 * (time * 1.3).sin()), Vec3::ONE);
}

/// 등불과 해가 드는 줄기의 먼지, 그물로 미끄러지는 회오리가 끌고 가는 삼 부스러기.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32) {
    for (n, &(foot, size)) in LAMPS.iter().enumerate() {
        worn::fire(out, foot + (FLAME - Vec3::Y * 0.05) * size, 0.22 * size, 1.0, time, n as u32 * 7);
    }
    let weather = weather::of(world.place()).unwrap_or(&DUSK);
    let sunny = (weather.tone.key[0] / DUSK.tone.key[0]).min(1.0) * f32::from(weather.rain == 0.0);
    let ray = -Vec3::from(DUSK.sun).normalize();
    // 문에서 건너편 바닥까지 비스듬히 드는 볕. 먼지는 볕 속에서만 보인다.
    let mote = |luck: &dyn Fn(u32) -> f32, long: f32| {
        let sway = Vec3::new((time * 0.31 + luck(1) * TAU).sin(), (time * 0.23 + luck(2) * TAU).sin(), (time * 0.27 + luck(3) * TAU).cos()) * 0.4;
        at(DOORWAY[0], 5.0 * (luck(4) - 0.5), SILL + 0.4 + 7.4 * luck(5)) + ray * long + sway
    };
    for n in 0..if sunny > 0.5 { 260u32 } else { 0 } {
        let luck = |k: u32| random(n * 13 + k + 2000);
        let p = (time * 0.012 + luck(0)).fract();
        let glint = 0.55 + 0.45 * (time * (0.8 + luck(6)) + luck(7) * TAU).sin();
        fx::sprite(out, mote(&luck, 58.0 * p), 0.04 + 0.05 * luck(8), (hex(0xe0c490), 0.75 * sunny * glint * (p * PI).sin().sqrt()), (0, 0.0, 0.0));
    }
    // 문턱을 넘은 볕의 줄기. 뛰어내리는 마루 밑을 지나 들어온 홍예까지 닿는다.
    for n in 0..34 {
        let p = n as f32 / 33.0;
        let core = at(25.0, 0.0, 29.4) + ray * 63.0 * p;
        fx::sprite(out, core, 3.6, (hex(0xe8b878), 0.085 * sunny * (1.0 - 0.6 * p)), (0, 0.0, 0.0));
    }
    for [a, y, long] in WINDOWS {
        for n in 0..16 {
            let p = n as f32 / 15.0;
            fx::sprite(out, spot(WALL, a, y) + ray * long * p, 1.0, (hex(0xe8b878), 0.20 * sunny * (1.0 - 0.7 * p)), (0, 0.0, 0.0));
        }
    }
    for x in world.level.floor.iter().filter_map(|f| f.spells.whirl.as_ref()).filter(|_| tight(&world.level) <= 0.0) {
        let own = local(x.wind.pos);
        if (0.0..17.0).contains(&own.z) && own.x.abs() < 8.0 && (11.0..20.0).contains(&own.y) {
            for k in 0..9u32 {
                let p = (time * 0.9 + random(k + 60)).fract();
                let way = Quat::from_rotation_y(k as f32 * 2.4 + time * 4.0) * Vec3::X * (0.5 + 0.9 * p);
                fx::puff(out, x.wind.pos + way + Vec3::Y * (1.6 * p - 0.6), 0.55, hex(DUST), (k, p));
            }
        }
    }
}

/// 그물에서 털려 나온 먼지가 `wide`만큼 번지며 내려앉는다.
fn shaken(out: &mut Vec<Instance>, at: Vec3, [wide, rise]: [f32; 2], count: u32, p: f32, seed: u32) {
    if p >= 1.0 {
        return;
    }
    for i in 0..count {
        let luck = |k: u32| random(seed.wrapping_add(i * 11 + k));
        let way = Quat::from_rotation_y(luck(0) * TAU) * Vec3::X * wide * (0.3 + 0.7 * luck(1)) * (0.5 + 0.5 * p.sqrt());
        fx::puff(out, at + way + Vec3::Y * rise * p.sqrt() * luck(2), 0.5 + 0.7 * luck(3), hex(DUST), (seed.wrapping_add(i), p));
    }
}

/// 그물이 사람을 던진 자리와 뭉치가 받침을 넘은 자리의 먼지.
pub fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    match n {
        THROWN => shaken(out, at - Vec3::Y * RADIUS, [1.3, 1.2], 9, age / 34.0, seed),
        DROPPED => {
            shaken(out, at - Vec3::Y * 0.6, [1.2, 0.8], 10, age / 40.0, seed);
            // 줄이 다 달려 그물이 팽팽해지는 때다.
            if age > 36.0 {
                shaken(out, at - G * (CUP - MIDDLE) + Vec3::Y * 0.4, [4.2, 0.9], 16, (age - 36.0) / 24.0, seed + 90);
            }
        }
        _ => {}
    }
}

/// 두 번 뛰기를 배운 순간. 발걸이에서 삼 부스러기가 털려 떨어진다.
pub fn learned(out: &mut Vec<Instance>, at: Vec3, age: f32, seed: u32) {
    shaken(out, at, [0.8, 1.5], 12, age / 70.0, seed);
}

pub const SOUNDS: &[(f32, &[Note])] = &[
    // 그물이 던짐: 당겨진 밧줄이 퉁 울고 틀이 삐걱인다.
    (0.45, &[Note::new(&TAIKO, 0.0, 0.28, 96.0, 168.0, 1.2), Note::new(&WOOD, 0.0, 0.08, 240.0, 180.0, 0.7), Note::new(&HISS, 0.02, 0.25, 900.0, 1900.0, 0.35)]),
    // 뭉치가 넘어감: 받침을 긁고 떨어져, 줄이 달린 끝에 그물이 팽팽해진다.
    (0.60, &[Note::new(&WOOD, 0.0, 0.14, 190.0, 110.0, 1.0), Note::new(&HISS, 0.05, 0.6, 500.0, 1700.0, 0.6), Note::new(&TAIKO, 0.66, 0.5, 78.0, 42.0, 1.4), Note::new(&WOOD, 0.67, 0.10, 260.0, 170.0, 1.0)]),
];

#[cfg(test)]
mod tests {
    use super::*;

    /// 늘어졌든 당겨지는 중이든, 그물의 어디에 선 발도 그린 그물에 닿아 있다. 발밑은 이웃한 네 뼈 사이다.
    #[test]
    fn the_net_carries_every_foot() {
        for (tight, n) in [0.0, 0.3, 0.7, 1.0].into_iter().flat_map(|t| (0..400).map(move |n| (t, n))) {
            let (x, z) = (7.0 * random(n) - 3.5, 8.6 * random(n + 900) - 4.0);
            let foot = Vec3::new(x, SLACK + (TAUT - SLACK) * tight, z + MIDDLE);
            let net: Vec<f32> = sagging(tight, &[foot], 0.0).collect();
            let (i, k) = (x + 4.0, (z + 5.0) / 1.25);
            let row = |k: usize| { let a = k * 9 + i as usize; net[a] + (net[a + 1] - net[a]) * i.fract() };
            let under = row(k as usize) + (row(k as usize + 1) - row(k as usize)) * k.fract();
            assert!((TAUT + under - foot.y).abs() < 0.16, "{tight} {x} {z}: {}", TAUT + under - foot.y);
        }
    }

    /// 둘이 몇 틱 사이로 던져져도 그물의 떨림은 한 틱에 튀지 않는다.
    #[test]
    fn a_second_throw_never_cuts_the_ripple() {
        let sway = |now: f32, gap: f32| quiver([now, now - gap].into_iter().filter(|age| *age >= 0.0), 14.0, 0.45);
        for (gap, now) in (0..20).flat_map(|gap| (0..80).map(move |now| (gap as f32, now as f32))) {
            assert!((sway(now + 1.0, gap) - sway(now, gap)).abs() < 0.9, "{gap} {now}");
        }
        assert!((sway(5.0, 4.0) - sway(4.0, 4.0)).abs() < 0.5);
    }

    /// 뭉치는 받침을 뚫지 않고 끝을 넘으며, 떨어지는 동안 줄은 한 번도 도로 늘어지지 않는다.
    #[test]
    fn the_falling_bale_pulls_the_rope_tight() {
        let roller = at(AXLE[0], 0.0, AXLE[1] + THIN);
        let far = |t: f32| (hoisted(1.0, t) + Vec3::Y * RING).distance(roller);
        assert!(hoisted(1.0, 0.0).distance(hoisted(1.0, 1e-4)) < 0.01);
        for n in 1..=40 {
            let (t, p) = (n as f32 / 40.0, local(hoisted(1.0, n as f32 / 40.0)));
            let gap = Vec3::new(0.0, (SLACK - p.y).min(0.0), (16.2 - p.z).min(0.0)).length();
            assert!(gap > BULK - 0.05, "{t}: {gap}");
            assert!(t < 0.3 || far(t) >= far(t - 0.025), "{t}");
        }
    }
}
