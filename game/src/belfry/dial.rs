//! 당목의 무대의 모습. 자리와 규칙은 `sim::belfry::dial`과 `sim::clock::face`, 모형은 `assets/scans/bel_dial.py`가 정한다.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use glam::{Quat, Vec3};
use sim::World;
use sim::arena::Stage as Ground;
use sim::belfry::dial::{HOLE, RIM};
use sim::belfry::{AXIS, DIAL, OUTER, STOREY, turn};
use sim::boss::{Boss, Hazard, Prop, PropKind};
use sim::clock::face::{GROOVE, HUB, INNER, LAP};
use sim::clock::{FUSE, REV, TRACK, act, swing, waits};

use crate::hall::Lamp;
use crate::models::{hex, instance, random};
use crate::render::{Instance, PLAIN};
use crate::roof::{FLAME, put};
use crate::shapes::Shape::{self, *};
use crate::sound::{HISS, IRON, Note, TAIKO, TOLL, WIND, WOOD};
use crate::{devices, fx, worn};

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[
    (DiaHub, "DiaHub"),
    (DiaInner, "DiaInner"),
    (DiaOuter, "DiaOuter"),
    (DiaOuterB, "DiaOuterB"),
    (DiaPath, "DiaPath"),
    (DiaKerb, "DiaKerb"),
    (DiaSill, "DiaSill"),
    (DiaPier, "DiaPier"),
    (DiaPost, "DiaPost"),
    (DiaBell, "DiaBell"),
    (DiaHand, "DiaHand"),
    (DiaLog, "DiaLog"),
    (DiaWeight, "DiaWeight"),
    (DiaTread, "DiaTread"),
    (DiaLamp, "DiaLamp"),
    (DiaHour3, "DiaHour3"),
    (DiaHour6, "DiaHour6"),
    (DiaHour9, "DiaHour9"),
    (DiaHour12, "DiaHour12"),
];

/// 구덩이의 바닥. `bel_dial.py`의 `PIT`과 같다.
const PIT: f32 = -4.7;
/// 난간에 선 돌기둥의 각. 등이 하나씩 선다.
fn piers() -> impl Iterator<Item = f32> {
    (0..12).map(|k| 15.0 + 30.0 * k as f32)
}

/// 난간의 돌기둥에 선 등의 자리.
fn pier(a: f32) -> Vec3 {
    AXIS[DIAL] + turn(a) * Vec3::X * (RIM + 0.9) + Vec3::Y * 1.5
}

/// 통나무를 매단 틀. 가운데에서의 거리, 들보의 높이, 내렸을 때와 감아 올렸을 때의 밧줄의 길이, 뒤로 당겨 둔 각.
/// 쉬는 동안에는 들보 밑까지 감아 올려 두어 드나드는 사람과 화면을 막지 않고, 놓기 전에 스르르 내린다.
const FRAME: f32 = RIM + 3.0;
/// 서쪽(앞)은 길 위라 싸우는 화면의 눈보다 높이 탑에서 내민 팔에 매달고, 동쪽(뒤)은 낮은 틀에 매단다. 땅에서 1.15 위에 내려온다.
const HIGH: [f32; 2] = [25.0, 9.5];
const HOIST: [f32; 2] = [0.14, 0.42];

/// 움직이지 않는 것.
pub fn decor(out: &mut Vec<Instance>) {
    let axis = AXIS[DIAL];
    put(out, DiaHub, axis, Quat::IDENTITY, Vec3::ONE);
    put(out, DiaPath, axis - Vec3::X * 33.5, Quat::IDENTITY, Vec3::ONE);
    for k in 0..48 {
        let a = 7.5 * k as f32;
        put(out, if (a - 180.0).abs() < 8.0 { DiaSill } else { DiaKerb }, axis, turn(a), Vec3::ONE);
    }
    for a in piers() {
        put(out, DiaPier, pier(a) - Vec3::Y * 1.55, turn(a), Vec3::ONE);
        super::lamp(out, pier(a));
    }
    // 동쪽 통나무의 틀. 서쪽은 길 위라 기둥을 세우지 않고 탑에서 내민 팔에 매달았다.
    let at = axis + Vec3::X * FRAME;
    for z in [-3.0, 3.0] {
        super::beam(out, at + Vec3::new(0.0, PIT - 0.6, z * 1.04), at + Vec3::new(0.0, HIGH[1] + 0.5, z), 1.3);
        super::beam(out, at + Vec3::new(3.2, PIT - 0.6, z * 1.1), at + Vec3::new(0.0, HIGH[1] - 2.2, z), 0.9);
    }
    super::beam(out, at + Vec3::new(0.0, HIGH[1] + 0.1, -3.7), at + Vec3::new(0.0, HIGH[1] + 0.1, 3.7), 1.3);
    super::beam(out, axis + Vec3::new(-39.6, HIGH[0] + 0.1, 0.0), axis + Vec3::new(1.6 - FRAME, HIGH[0] + 0.1, 0.0), 1.2);
    super::beam(out, axis + Vec3::new(-39.4, HIGH[0] + 3.6, 0.0), axis + Vec3::new(0.4 - FRAME, HIGH[0] + 0.3, 0.0), 0.7);
    // 동쪽 통나무를 뒤로 당겨 둔 말뚝. 서쪽은 탑의 벽에 매었다.
    super::beam(out, axis + Vec3::new(FRAME + 8.0, PIT - 0.6, 0.0), axis + Vec3::new(FRAME + 7.4, 8.2, 0.0), 1.2);
}

/// 나온 탑. 옆방의 하늘에 비치지 않게 이 방의 바깥 풍경으로 그린다.
pub fn tower(out: &mut Vec<Instance>) {
    let axis = AXIS[DIAL];
    let tower = axis - Vec3::X * (39.0 + OUTER);
    for k in 0..8 {
        let a = k as f32 * 45.0;
        for n in -1..6 {
            put(out, if k == 0 && n == 0 { BelOuterGate } else { BelOuter }, tower + Vec3::Y * STOREY * n as f32, turn(a), Vec3::ONE);
        }
    }
    put(out, BelDoor, axis - Vec3::X * (39.0 + OUTER - 44.0), turn(180.0), Vec3::ONE);
    (0..24).for_each(|k| put(out, BelParapet, tower + Vec3::Y * STOREY * 6.0, turn(k as f32 * 15.0), Vec3::ONE));
}

/// 매 프레임 그리는 장치.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let Some(floor) = &world.level.floor else { return };
    let (axis, works) = (AXIS[DIAL], &floor.belfry.dial);
    let since = |tick: Option<u32>| tick.map(|n| (world.tick - n) as f32 + t);
    for (n, a) in piers().enumerate() {
        worn::fire(out, pier(a) + FLAME - Vec3::Y * 0.05, 0.24, 1.0, time, n as u32 * 11 + 5);
    }
    // 판의 홈에 고인 쇳물. 판에 가려 홈으로만 보이고, 쇳똥 튀기기의 쇳물이 이것이다.
    for (r, count) in [(HUB, 20), (INNER, 44)] {
        for k in 0..count {
            let glow = 0.8 + 0.2 * (time * 0.9 + k as f32 * 1.7).sin();
            fx::floor(out, axis + turn(k as f32 * 360.0 / count as f32) * Vec3::X * r - Vec3::Y * 0.7, 3.6, (hex(0xff7a24), glow), (3, 0.0));
        }
    }
    // 구덩이에 누워 판을 돌리는 톱니
    for (n, (far, wide)) in [(13.0, 5.9), (24.2, 5.7)].into_iter().cycle().take(12).enumerate() {
        // 위의 고리와 물려 돈다. 당목이 세는 동안 판이 멎으면 이것도 멎는다. 곱하는 수가 정수라 한 바퀴를 넘겨도 튀지 않는다.
        let ring = floor.stage.pieces.iter().filter(|p| p.phases == sim::arena::ALWAYS && p.post.is_none()).nth(n % 2).map_or(0.0, |p| p.angle);
        let spin = Quat::from_rotation_y([-2.0, -4.0][n % 2] * ring + n as f32) * Quat::from_rotation_x(-FRAC_PI_2);
        put(out, BelWheel, axis + turn(n as f32 * 30.0 + 8.0) * Vec3::X * far + Vec3::Y * (PIT + 0.55), spin, Vec3::new(wide, wide, 4.0));
    }
    let mut hour = 0;
    for (n, piece) in floor.stage.pieces.iter().enumerate() {
        let first = hour;
        // 바깥 고리의 토막마다 상자가 둘이다. 떨어진 것도 세어야 남은 숫자가 바뀌지 않는다.
        hour += if n > 0 && piece.post.is_none() && piece.phases.start == 0 { 2 } else { 0 };
        if piece.part >= 1.0 {
            continue;
        }
        let shake = if piece.shakes() { Vec3::new((time * 71.0 + n as f32).sin(), (time * 93.0).sin(), (time * 83.0).cos()) * 0.07 } else { Vec3::ZERO };
        for (k, mut b) in piece.boxes(&world.level).enumerate() {
            if let Some((post, _)) = piece.post {
                let foot = b.center - Vec3::Y * b.half.y;
                put(out, DiaPost, foot, b.rot, Vec3::ONE);
                // 울리지 않는 종마다 밑에 등을 하나씩 놓아 두었다.
                put(out, VilLamp, foot + Vec3::Y * 0.52, b.rot, Vec3::ONE);
                worn::fire(out, foot + Vec3::Y * 0.47 + FLAME, 0.24, 1.0, time, post as u32 * 17 + 3);
                let hung = foot + Vec3::Y * 4.72;
                let swung = since(works.struck[post]).map_or(0.0, |age| 0.5 * (age * 0.10).sin() * (-age / 110.0).exp());
                put(out, if works.burst[post].is_some() { DiaBell } else { BelBell }, hung, b.rot * Quat::from_rotation_z(swung), Vec3::splat(0.80));
                continue;
            }
            if piece.phases.start == 0 {
                // 안으로 뻗어 둔 몫은 밟히기만 하고, 보이기로는 홈을 남긴다.
                let cut = (if n == 0 { HUB } else { INNER }) * (1.0 - LAP) + GROOVE;
                b.half.x -= cut / 2.0;
                b.center += b.rot * Vec3::X * cut / 2.0;
            }
            let (at, rot) = (b.center + Vec3::Y * b.half.y + shake, b.rot * Quat::from_rotation_z(piece.part * 0.4));
            put(out, match () { _ if n == 0 => DiaInner, _ if piece.phases.start > 0 => DiaHand, _ if (first + k) % 4 == 0 => [DiaHour12, DiaHour9, DiaHour6, DiaHour3][(first + k) / 4 % 4], _ if (first + k) % 2 == 0 => DiaOuter, _ => DiaOuterB }, at, rot, Vec3::ONE);
            if piece.shakes() {
                fx::doom(out, at, rot, b.half, (b.center - axis).with_y(0.0).length());
            }
        }
    }
    let boss = floor.boss.as_ref();
    let swings = boss.filter(|b| b.dazed == 0 && b.hp > 0.0).and_then(pendulum);
    for (n, side) in [-1.0, 1.0].into_iter().enumerate() {
        let struck = since(works.logs[n]).filter(|age| *age < 60.0);
        let ready = swings.filter(|s| s.0 == side).map_or(0.0, |s| s.1);
        let lean = match struck {
            // 치고 조금 튀었다가 도로 뒤로 끌려간다.
            Some(age) if ready == 0.0 => HOIST[n] * (0.18 * (age / 9.0).min(1.0) * (1.0 - age / 60.0) + (age / 60.0).powi(2)),
            _ => HOIST[n] * (1.0 - ((ready - 0.55) / 0.45).max(0.0).powi(2)),
        };
        let down = match struck {
            Some(age) => (1.0 - (age - 12.0).max(0.0) / 48.0).max(ready * 2.0),
            None => ready * 2.0,
        };
        let down = down.min(1.0);
        log(out, side, (lean, 1.5 + (HIGH[n] - 1.15 - 1.5) * down * down * (3.0 - 2.0 * down)), struck.is_none() && ready < 0.55);
    }
}

/// 들이받힌 종이 막 흔들리는 중인지.
pub fn bursting(world: &World) -> bool {
    world.level.floor.as_ref().is_some_and(|f| f.belfry.dial.struck.iter().flatten().any(|&n| world.tick - n < 100))
}

/// 도는 기둥에 놓인 등이 비추는 빛. 서 있는 등은 `decor`에서 읽는다.
pub fn lights(world: &World, t: f32) -> Vec<Lamp> {
    let Some(floor) = world.level.floor.as_ref().filter(|f| f.place == sim::castle::Place::Belfry) else { return vec![] };
    let posts = floor.stage.pieces.iter().enumerate().filter(|(_, p)| p.post.is_some() && p.part < 1.0);
    // 홈에 고인 쇳물이 되비치는 빛
    let pools = (0..6).map(|k| Lamp { at: AXIS[DIAL] + turn(k as f32 * 60.0) * Vec3::X * 13.0 + Vec3::Y * 1.2, radius: 12.0, color: hex(0xff9444) * 3.0, seed: k as f32 + 310.0 });
    // 당목이 허리에 찬 등. 몸의 앞과 옆까지 비추도록 조금 떨어져 있다.
    let belt = floor.boss.iter().map(|b| {
        let left = Vec3::Y.cross(b.facing);
        Lamp { at: b.prev_pos.lerp(b.pos, t) + left * 1.7 + b.facing * 0.9 + Vec3::Y * 0.5, radius: 9.0, color: hex(0xffb868) * if b.awake { 10.0 } else { 26.0 }, seed: 320.0 }
    });
    // 청동판을 조였으면 꾀어 박을 기둥의 등이 더 밝다.
    let bright = if floor.boss.as_ref().is_some_and(|b| b.guard) { 14.0 } else { 7.0 };
    posts.flat_map(|(n, p)| p.boxes(&world.level).map(move |b| Lamp { at: b.center + Vec3::Y * (1.3 - b.half.y), radius: 11.0, color: hex(0xffb052) * bright, seed: n as f32 + 300.0 }).collect::<Vec<_>>()).chain(pools).chain(belt).collect()
}

/// 다음에 놓일 통나무: 쪽(서쪽이면 -1)과 놓이기까지의 정도.
fn pendulum(b: &Boss) -> Option<(f32, f32)> {
    b.over.iter().map(|l| (l.act, l.level, l.ticks)).chain([(b.act, b.level, b.ticks)]).filter(|l| l.0 == act::PENDULUM).find_map(|l| swing(l.1, l.2))
}

/// 매단 통나무. 밧줄 두 가닥이 들보에서 내려오고, 놓기 전에는 뒤의 밧줄이 당기고 있다.
fn log(out: &mut Vec<Instance>, side: f32, (lean, rope): (f32, f32), tied: bool) {
    let top = AXIS[DIAL] + Vec3::new(side * FRAME, HIGH[usize::from(side > 0.0)], 0.0);
    let (sin, cos) = lean.sin_cos();
    let at = top + Vec3::new(side * sin, -cos, 0.0) * rope;
    // 밧줄이 둘이라 기울지 않고 나란히 흔들린다. +x 끝이 판을 친다.
    let rot = Quat::from_rotation_y(if side > 0.0 { PI } else { 0.0 });
    put(out, DiaLog, at, rot, Vec3::ONE);
    for x in [-1.1, 0.9] {
        let ring = rot * Vec3::X * x;
        devices::cord(out, CordRope, at + ring + Vec3::Y * 0.62, top + ring, 1.5);
    }
    if tied {
        let tail = at - rot * Vec3::X * 1.7;
        let stake = AXIS[DIAL] + if side > 0.0 { Vec3::new(FRAME + 7.4, 8.0, 0.0) } else { Vec3::new(-39.2, HIGH[0] - 1.1, 0.0) };
        devices::cord(out, CordRope, tail, stake, 1.2);
    }
}

/// 당목이 만든 것. 달군 추와 사슬 발판과, 판의 테에서 빠져 구르는 톱니다. 제 것이 아니면 `false`.
pub fn prop(out: &mut Vec<Instance>, p: &Prop, at: Vec3, time: f32, stuck: bool) -> bool {
    match p.kind {
        PropKind::Bomb => weight(out, p, at, time),
        PropKind::Plate => tread(out, p, at, stuck),
        PropKind::Gear => cog(out, p, at, time),
        _ => return false,
    }
    true
}

/// 벌겋게 달군 시계추. 터질 때가 가까울수록 희게 달아오르고 물결이 갈 네 쪽을 비춘다.
fn weight(out: &mut Vec<Instance>, p: &Prop, at: Vec3, time: f32) {
    let flying = p.flung.is_some();
    let left = if flying { 1.0 } else { 1.0 - p.ticks as f32 / FUSE as f32 };
    let heat = if flying { 1.0 } else { 0.45 + 0.55 * (1.0 - left) };
    let pulse = if left < 0.3 { 0.5 + 0.5 * (left * FUSE as f32 / 60.0 * TAU * 2.0).sin() } else { 0.0 };
    let turn = if flying { Quat::from_rotation_z(time * 12.0) } else { Quat::from_rotation_z(0.12) * Quat::from_rotation_y(at.x) };
    let color = Vec3::new(1.0 + 3.0 * heat + pulse, 0.75 + 0.7 * heat * heat + 0.5 * pulse, 0.6 - 0.2 * heat + 0.3 * pulse);
    out.push(instance(DiaWeight, at + Vec3::Y * 0.1, turn, Vec3::splat(0.86), color.extend(1.0), PLAIN));
    fx::sprite(out, at, 3.2, (hex(0xff5a1e), 0.14 + 0.4 * heat + 0.2 * pulse), (0, 0.0, 0.0));
    if !flying {
        fx::embers(out, at - Vec3::Y * (p.size - 0.06), 2.0, 0.5 + 0.5 * heat, true);
    }
    if !flying && left < 0.3 {
        use sim::DT;
        use sim::boss::RING_WIDTH;
        use sim::clock::BURST;
        // 터지면 네 쪽으로 가는 물결이 닿을 자리. 대각선은 비어 있다.
        for way in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
            fx::lane(out, at - Vec3::Y * p.size, way, (BURST.0 * BURST.1 as f32 * DT + RING_WIDTH, BURST.2 + RING_WIDTH), (hex(fx::DANGER), 0.95), 1.0 - left / 0.3);
        }
    }
}

/// 판의 테에서 빠져나와 구르는 무쇠 톱니. 제자리에서 헛돌며 구를 길을 알린다.
fn cog(out: &mut Vec<Instance>, p: &Prop, at: Vec3, time: f32) {
    let (way, part) = (p.vel.normalize_or(Vec3::X), (p.ticks as f32 / REV as f32).min(1.0));
    let grown = (p.ticks as f32 / 12.0).min(1.0);
    if waits(p) {
        fx::lane(out, at - Vec3::Y * p.size, way, (TRACK * part, 0.82), (hex(fx::DANGER), 0.95), part);
    }
    let spin = Quat::from_rotation_z(if waits(p) { -time * 14.0 } else { -at.dot(way) / p.size });
    // 두 겹이라 두툼하고, 닳은 이가 엇갈려 문다.
    let face = Quat::from_rotation_arc(Vec3::X, way);
    for side in [-1.0, 1.0] {
        out.push(instance(BelWheel, at + face * Vec3::Z * side * 0.13, face * spin * Quat::from_rotation_z(side * 0.065), Vec3::new(1.0, 1.0, 1.8) * p.size * grown, Vec3::new(1.05, 0.86, 0.72).extend(1.0), PLAIN));
    }
    fx::sprite(out, at, 2.2, (hex(fx::DANGER), 0.25), (0, 0.0, 0.0));
    if grown >= 1.0 {
        let beat = (time * 60.0) as u32;
        fx::sparks(out, at - Vec3::Y * p.size * 0.9 - way * 0.3, (beat % 16) as f32, (6, 4.0), beat / 16);
    }
}

/// 사슬 발판. 솟아오르고, 밟으면 내려앉아 고리에 불이 든다. 당목이 기둥에 박힌(`stuck`) 동안에만 환히 달아올라, 그때 밟으라고 부른다.
fn tread(out: &mut Vec<Instance>, p: &Prop, at: Vec3, stuck: bool) {
    let rise = (p.ticks as f32 / 30.0).min(1.0);
    let held = p.down > 0;
    let foot = at - Vec3::Y * (1.0 - rise) * 0.5;
    put(out, DiaTread, foot + Vec3::Y * if held { 0.05 } else { 0.22 }, Quat::IDENTITY, Vec3::ONE);
    let left = if held { (p.down as f32 / 45.0).min(1.0) } else { 0.55 };
    fx::floor(out, at + Vec3::Y * 0.36, 2.6 + 2.2 * left, (hex(0xffb84a), if held || stuck { 1.0 } else { 0.3 }), (3, 0.0));
    fx::sprite(out, at + Vec3::Y * 0.5, if stuck { 4.2 } else { 2.4 }, (hex(0xffb84a), if held || stuck { 0.6 } else { 0.12 }), (0, 0.0, 0.0));
    if stuck && !held {
        fx::embers(out, at + Vec3::Y * 0.2, 2.6, 1.0, true);
    }
    if rise < 1.0 {
        for k in 0..6u32 {
            let way = Quat::from_rotation_y(k as f32 * TAU / 6.0) * Vec3::X;
            fx::puff(out, at + way * (1.3 + rise), 1.3, hex(fx::GRIT), (k, rise));
        }
    }
}

/// 부른 쪽. 가운데에서 바깥으로 달아올라 때가 되면 탄다. 안의 끝은 `HOLE`이다.
pub fn sector(out: &mut Vec<Instance>, h: &Hazard, ground: &Ground) {
    let (long, toward) = (h.way.length(), (-h.way.z).atan2(h.way.x));
    let at = |r: f32, a: f32| h.pos + Quat::from_rotation_y(toward + a) * Vec3::X * r;
    const BAND: f32 = 2.6;
    let near = h.ticks as f32 / h.wait as f32;
    let burning = h.ticks >= h.wait;
    let count = ((long - HOLE) / BAND) as u32;
    for k in 0..=(count as f32 * (near * 2.5).min(1.0)) as u32 {
        let r = HOLE + BAND * (k as f32 + 0.5);
        if r + BAND / 2.0 > long {
            break;
        }
        for side in [-1.0, 1.0] {
            if ground.holds(at(r, side * PI / 12.0), 0.0) {
                let ends = [toward + side * PI / 6.0, toward];
                fx::bend(out, h.pos, (r, BAND / 2.0 - if burning { 0.0 } else { 0.12 }), ends, false);
            }
        }
    }
    if !burning {
        return;
    }
    let left = (h.life.saturating_sub(h.ticks) as f32 / 16.0).min(1.0) * ((h.ticks - h.wait) as f32 / 6.0).min(1.0);
    for i in 0..96u32 {
        let luck = |n: u32| random(i * 7 + n + h.wait);
        let (r, a) = (HOLE + (long - HOLE - 0.5) * luck(0).sqrt(), (luck(1) - 0.5) * PI / 3.0 * 0.94);
        let spot = at(r, a);
        if ground.holds(spot, 0.0) {
            fx::flame(out, spot + Vec3::Y * 0.05, 2.0 + 1.6 * luck(2), left * (0.75 + 0.4 * luck(3)), i * 53);
            if i % 4 == 0 {
                fx::embers(out, spot + Vec3::Y * 0.1, 3.4, left, true);
            }
        }
    }
}

const fn n(voice: &'static crate::sound::Voice, at: f32, len: f32, from: f32, to: f32, gain: f32) -> Note {
    Note::new(voice, at, len, from, to, gain)
}

/// 기둥에 부딪친 소리와 그 기둥의 종. 종마다 음이 다르다.
macro_rules! bell {
    ($hz:expr) => {
        (0.66, &[n(&TAIKO, 0.0, 0.1, 150.0, 62.0, 0.8), n(&WOOD, 0.0, 0.08, 240.0, 120.0, 0.9), n(&TOLL, 0.02, 0.9, $hz, $hz, 1.0), n(&TOLL, 0.62, 0.4, $hz, $hz, 0.4)])
    };
}

/// `Event::Cue(8 * 방 + n)`의 소리. 네 기둥의 종, 테를 친 통나무, 부르며 치는 망치, 타오르는 바닥, 뜯긴 판의 차례다.
pub const SOUNDS: [super::Sound; 8] = [
    bell!(146.8),
    bell!(174.6),
    bell!(196.0),
    bell!(220.0),
    (0.6, &[n(&WOOD, 0.0, 0.1, 190.0, 90.0, 1.2), n(&TAIKO, 0.0, 0.2, 110.0, 48.0, 1.1), n(&WOOD, 0.09, 0.1, 150.0, 90.0, 0.5), n(&HISS, 0.03, 0.25, 2600.0, 500.0, 0.5)]),
    (0.56, &[n(&TAIKO, 0.0, 0.14, 170.0, 60.0, 1.1), n(&IRON, 0.0, 0.16, 220.0, 205.0, 0.5), n(&HISS, 0.02, 0.18, 3200.0, 900.0, 0.4)]),
    (0.6, &[n(&WIND, 0.0, 0.5, 300.0, 1900.0, 1.4), n(&HISS, 0.05, 0.5, 5200.0, 1200.0, 0.7), n(&TAIKO, 0.0, 0.2, 90.0, 46.0, 0.8)]),
    (0.64, &[n(&IRON, 0.0, 0.2, 520.0, 380.0, 1.0), n(&IRON, 0.11, 0.2, 640.0, 420.0, 0.9), n(&IRON, 0.25, 0.3, 300.0, 240.0, 0.9), n(&TAIKO, 0.0, 0.14, 180.0, 70.0, 0.9), n(&HISS, 0.0, 0.2, 6000.0, 1500.0, 0.6)]),
];

/// `Event::Cue(8 * 방 + n)`이 난 자리에 피는 빛. `n`은 0에서 7까지다.
pub fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    match n {
        0..4 => {
            // 터진 가죽과 묵은 먼지. 종에서 번지는 빛은 처음 잠깐이다.
            let p = age / 55.0;
            if p < 1.0 {
                fx::sprite(out, at, 3.0 + 6.0 * p, (hex(0xffc068), 0.6 * (1.0 - p).powi(2)), (0, 0.0, 0.0));
            }
            fx::rubble(out, at - Vec3::Y * 0.6, age, (14, 0.22), 0x4a3524, seed);
            fx::sparks(out, at, age, (18, 5.0), seed);
            fx::thud(out, at.with_y(0.1), Vec3::Z, 1.4, age, seed);
        }
        4 => {
            fx::thud(out, at + Vec3::Y * 0.2, Vec3::Z * 2.0, 1.5, age, seed);
            fx::sparks(out, at + Vec3::Y * 0.6, age, (16, 6.0), seed);
        }
        5 => {
            fx::slam(out, at, 1.3, age);
            fx::sparks(out, at + Vec3::Y * 0.1, age, (18, 6.0), seed);
        }
        7 => {
            fx::sparks(out, at, age, (34, 8.0), seed);
            fx::rubble(out, at, age, (16, 0.36), 0x9a7434, seed);
        }
        _ => {}
    }
}

/// 사람이 디디는 이 방의 모형. 발밑에 그림이 있는지 재는 시험이 읽는다.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[DiaHub, DiaPath, DiaSill];

/// 길이 지나지만 `decor`와 `still`에 발판이 없는 자리. 도는 두 고리는 `scene`이 그린다.
#[cfg(test)]
pub fn bare(p: Vec3) -> bool {
    (HUB - 0.3..RIM + 0.4).contains(&p.with_y(0.0).distance(AXIS[DIAL]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::clock::face::{BRIDGE, PILLAR};

    /// 지은 모형의 치수가 밟고 부딪치는 치수와 같고, 디디는 윗면 위로 솟은 것이 없다.
    #[test]
    fn the_dial_is_the_one_you_walk_on() {
        let models = crate::shapes::pack(crate::shapes::BELFRY);
        let bounds = |shape: Shape| {
            let n = crate::shapes::packed(shape as u32).unwrap().1;
            models.vertices[models.ranges[n].start as usize..models.ranges[n].end as usize].iter().fold((Vec3::MAX, Vec3::MIN), |(low, high), v| (low.min(v.position), high.max(v.position)))
        };
        let slope = (PI / 16.0).sin();
        for (shape, r) in [(DiaInner, [HUB + GROOVE, INNER]), (DiaOuter, [INNER + GROOVE, RIM]), (DiaOuterB, [INNER + GROOVE, RIM])] {
            let (low, high) = bounds(shape);
            assert!((high.x - (r[1] - r[0]) / 2.0).abs() < 0.12 && (high.z - r[1] * slope).abs() < 0.12 && low.y < -1.5, "{low} {high}");
        }
        let (low, high) = bounds(DiaHand);
        assert!((high.x - (BRIDGE[1] - BRIDGE[0]) / 2.0).abs() < 0.05 && (high.z - BRIDGE[2]).abs() < 0.05 && low.y < -0.3);
        assert!([DiaHub, DiaInner, DiaOuter, DiaOuterB, DiaHand].into_iter().all(|s| bounds(s).1.y <= 0.06));
        let (low, high) = bounds(DiaPost);
        assert!((high.y - PILLAR[2]).abs() < 0.12 && high.x < PILLAR[1] + 0.1 && low.x > -PILLAR[1] - 0.1, "{low} {high}");
    }
}
