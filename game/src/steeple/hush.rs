//! 방 2 "등의 방"의 모습. 자리와 규칙은 `sim::steeple::hush`, 모형은 `assets/scans/ste_hush.py`가 정한다.
//!
//! 늙은 일꾼들이 제 등에 저마다 다른 덮개를 씌워 바람을 피해 들여 걸었다. 들보 사이의 줄이 늘어져 등이 흔들리고, 쇠판을 밟으면 벽의 지렛대가 줄을 당겨 등이 나란히 올라가 멎는다.
//! 아랫길의 발판을 디디면 벽에 세워 둔 널이 하나씩 눕는다. 두 길을 다 지나면 문의 바람막이가 걷히고 볕뉘의 등이 지붕의 구멍으로 감겨 오른다.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use glam::{Quat, Vec3};
use sim::World;
use sim::level::{Level, Switch};
use sim::steeple::hush::{BARE, BEAM, DOORS, EYE, FAREWELL, FRAMES, LAMP, LIFTED, LINES_AT, TALL, TIP, WALL, Works, inside, lane, leaf as part_at, rows};
use sim::steeple::{AXIS, HUSH, spot};
use sim::throne::listen::{GAPS, GRATES, HALF, LOW, RISE, STAIRS, TIER as LEDGE, TREAD, UPPER};
use sim::throne::steps::PART;

use super::{Hole, Sound, WHITE, deck, knock, leaf, ring, rope, slab};
use crate::devices::cord;
use crate::fx;
use crate::glass::beam;
use crate::hall::{Lamp, Mood};
use crate::models::{hex, instance, random};
use crate::render::{GLOW, Instance, PLAIN};
use crate::roof::put;
use crate::shapes::Shape::{self, *};
use crate::sound::{BELL, HISS, IRON, Note, TAIKO, TOLL, WIND, WOOD};

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[
    (SteLampBody, "SteLampBody"),
    (SteLampPane, "SteLampPane"),
    (SteCover0, "SteCover0"),
    (SteCover1, "SteCover1"),
    (SteCover2, "SteCover2"),
    (SteCover3, "SteCover3"),
    (SteHanger, "SteHanger"),
    (StePlate, "StePlate"),
    (SteBed, "SteBed"),
    (SteTreadle, "SteTreadle"),
    (SteLever, "SteLever"),
    (SteFlap, "SteFlap"),
    (SteFloor0, "SteFloor0"),
    (SteFloor1, "SteFloor1"),
    (SteCone0, "SteCone0"),
    (SteCone1, "SteCone1"),
    (SteQuilt0, "SteQuilt0"),
    (SteQuilt1, "SteQuilt1"),
    (SteQuilt2, "SteQuilt2"),
    (SteCurtain, "SteDrape"),
    (SteVigil, "SteVigil"),
    (SteSpare, "SteSpare"),
    (SteJige, "SteJige"),
    (SteDawn, "SteDawn"),
];

/// 처마와 지붕 구멍의 높이. `ste_hush.py`의 `EAVE`와 `CROWN`이다.
const CROWN: f32 = TALL + 5.0;
/// 덮개 밑으로 새는 불빛.
const AMBER: u32 = 0xffa24a;
/// 늘어진 줄이 처지는 깊이와, 팽팽한 줄에 남는 처짐.
const SAG: [f32; 2] = [0.85, 0.10];
/// 쇠판이 내려앉는 깊이와 그때 지렛대가 눕는 각.
const SINK: f32 = 0.05;
const PRY: f32 = 0.36;
/// 지렛대의 굴대와 벽의 도르래가 선 반지름.
const POST: f32 = 21.5;
/// 불빛과 손때로 누레진 나무.
const WARM: Vec3 = Vec3::new(1.55, 1.28, 1.0);

/// 옛 듣는 방의 각(북이 0, 동이 +)을 이 층의 각으로 바꾼다.
fn east(a: f32) -> f32 {
    90.0 - a
}

/// +x가 바깥을 보는 회전.
fn out_(a: f32) -> Quat {
    Quat::from_rotation_y(a.to_radians())
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let p = ((x - a) / (b - a)).clamp(0.0, 1.0);
    p * p * (3.0 - 2.0 * p)
}

/// 지붕 속의 높이.
fn roof(r: f32) -> f32 {
    CROWN - (r - EYE) * (CROWN - TALL) / (WALL[0] - EYE)
}

fn works(world: &World) -> &Works {
    &world.level.floor.as_ref().expect("층 안이다").steeple.hush
}

/// 쇠판 `g`의 가운데 각.
fn plate(g: usize) -> f32 {
    east((GRATES[g][0] + GRATES[g][1]) / 2.0)
}

/// `out[first..]`의 널과 벽을 낱낱이 다른 빛깔로 물들인다.
fn age(out: &mut [Instance], low: Vec3, high: Vec3) {
    for i in out {
        let at = i.model.w_axis;
        let luck = |k: u32| random((at.x * 31.0 + at.y * 7.0 + at.z * 53.0).abs() as u32 + k);
        i.color = (low.lerp(high, luck(0)) * (0.84 + 0.3 * luck(1))).extend(1.0).to_array().into();
    }
}

/// 녹슨 쇠줄.
fn chain(out: &mut Vec<Instance>, from: Vec3, to: Vec3, thick: f32) {
    let first = out.len();
    cord(out, CordChain, from, to, thick);
    for link in &mut out[first..] {
        link.color = hex(0x8a6038).extend(1.0).to_array().into();
    }
}

/// 두 길을 다 지난 뒤 볕뉘의 등이 지붕의 구멍으로 감겨 오른 높이.
pub fn wound(world: &World, room: usize) -> f32 {
    if room == HUSH { 17.2 * smooth(30.0, LIFTED as f32, works(world).over as f32) } else { 0.0 }
}

/// 움직이지 않는 것.
pub fn decor(out: &mut Vec<Instance>, _level: &Level) {
    let c = AXIS[HUSH];
    let first = out.len();
    ring(out, HUSH, WALL[0] - 0.18, (LOW - 6.6, 1), &[Hole { at: [0.0, 0.0], sill: None }], false);
    ring(out, HUSH, WALL[0] - 0.18, (0.0, 2), &DOORS.map(|a| Hole { at: [a, leaf(WALL[0])], sill: Some(0.0) }), false);
    age(&mut out[first..], Vec3::new(1.30, 1.04, 0.74), Vec3::new(1.12, 1.02, 0.86));
    for n in 0..12 {
        out.push(instance(if n % 2 == 0 { SteFloor0 } else { SteFloor1 }, c + Vec3::Y * LOW, out_(n as f32 * 30.0), Vec3::ONE, Vec3::new(1.34, 1.14, 0.94).extend(1.0), PLAIN));
    }
    // 널의 틈으로 하늘이 비치지 않게 밑에 어두운 널빤지를 댄다.
    out.push(instance(Cylinder, c + Vec3::Y * (LOW - 0.2), Quat::IDENTITY, Vec3::new(44.0, 0.06, 44.0), hex(0x2a221b).extend(1.0), PLAIN));
    for n in 0..18 {
        // 해가 드는 동북쪽과, 그 맞은편의 한 데가 헐었다.
        put(out, if matches!(n, 1 | 4 | 12) { SteCone1 } else { SteCone0 }, c, out_(n as f32 * 20.0), Vec3::ONE);
    }
    // 구멍을 건넌 들보와, 볕뉘의 등을 단 도르래.
    for a in [20.0, 110.0] {
        beam(out, spot(HUSH, EYE, a, CROWN + 0.1), spot(HUSH, EYE, a + 180.0, CROWN + 0.1), 1.2);
    }
    put(out, SteSheave, LAMP.with_y(CROWN - 0.2), Quat::IDENTITY, Vec3::splat(1.3));
    put(out, SteVigil, c + Vec3::Y * LOW, out_(200.0), Vec3::ONE);
    tiers(out);
    ropework(out);
    living(out);
}

/// 윗길의 세 토막과 층계. 사이의 널은 짝의 걸음이 눕힌다.
fn tiers(out: &mut Vec<Instance>) {
    let c = AXIS[HUSH];
    let first = out.len();
    for [from, to] in [[-66.0, GAPS[0][0]], [GAPS[0][1], GAPS[1][0]], [GAPS[1][1], 66.0]] {
        let road: Vec<Vec3> = (0..=12).map(|k| spot(HUSH, UPPER, east(from + (to - from) * k as f32 / 12.0), 0.0)).collect();
        deck(out, &road, (LEDGE[1] - LEDGE[0]) / 2.0);
        for p in road.iter().step_by(3) {
            let away = (*p - c).with_y(0.0).normalize();
            let foot = *p - away * 1.9;
            beam(out, foot.with_y(LOW), foot - Vec3::Y * 0.3, 1.1);
            beam(out, foot.with_y(-1.3), foot + away * 1.3 - Vec3::Y * 0.3, 0.7);
        }
    }
    for s in STAIRS {
        let rot = out_(east(s));
        for pair in RISE[1..].windows(2) {
            let [a, b] = [pair[0], pair[1]];
            // 한 단이 한 뼘 남짓이다.
            let steps = ((b.1 - a.1) / 0.27).ceil().max(1.0) as usize;
            for k in 0..steps {
                let part = (k as f32 + 0.5) / steps as f32;
                slab(out, spot(HUSH, a.0 + (b.0 - a.0) * part, east(s), a.1 + (b.1 - a.1) * part), rot, [(b.0 - a.0) / steps as f32 + 0.05, HALF * 2.0]);
            }
        }
        // 디딤널의 두 끝을 문 옆판과, 그 가운데를 바닥에서 받친 기둥.
        for side in [-HALF, HALF].map(|by| rot * Vec3::Z * by) {
            beam(out, spot(HUSH, RISE[1].0 + 0.1, east(s), LOW - 0.1) + side, spot(HUSH, LEDGE[0] + 0.2, east(s), -0.12) + side, 1.5);
            beam(out, spot(HUSH, 15.4, east(s), LOW) + side, spot(HUSH, 15.4, east(s), -1.1) + side, 0.8);
        }
    }
    age(&mut out[first..], WARM * Vec3::new(0.70, 0.66, 0.60), WARM * 1.06);
}

/// 등을 건 들보와 당기는 줄의 길. 네 줄이 첫 들보의 도르래를 돌아 벽으로 모이고, 벽을 따라 쇠판 위로 가서 지렛대로 내려온다.
fn ropework(out: &mut Vec<Instance>) {
    for a in FRAMES.into_iter().flatten() {
        put(out, SteHanger, AXIS[HUSH] + Vec3::Y * BEAM, out_(a), Vec3::ONE);
        let r = TIP + 0.5;
        chain(out, spot(HUSH, r, a, BEAM + 0.3), spot(HUSH, r, a, roof(r) - 0.3), 1.1);
    }
    for g in 0..2 {
        let (a, b) = (FRAMES[g][0], plate(g));
        put(out, SteBed, spot(HUSH, UPPER, b, 0.0), out_(b), Vec3::ONE);
        for (n, r) in LINES_AT.into_iter().enumerate() {
            let z = out_(a) * Vec3::Z * (0.05 * n as f32 - 0.08);
            cord(out, CordRope, spot(HUSH, r, a, BEAM - 0.36) + z, spot(HUSH, POST, a, BEAM - 0.36) + z, 0.4);
        }
        let run = [spot(HUSH, POST, a, BEAM - 0.36), spot(HUSH, POST, b, BEAM - 0.36)];
        cord(out, CordRope, run[0], run[1], 0.8);
        for p in run {
            put(out, SteSheave, p + Vec3::Y * 0.3, out_(b) * Quat::from_rotation_y(FRAC_PI_2), Vec3::splat(0.9));
        }
        beam(out, run[1] + Vec3::Y * 0.45 - out_(b) * Vec3::X * 0.3, run[1] + Vec3::Y * 0.45 + out_(b) * Vec3::X * 0.4, 0.8);
        rope(out, &inside(g));
    }
}

/// 바람을 막은 것과 떠난 사람들이 두고 간 것, 남쪽 반에 걸린 남은 등.
fn living(out: &mut Vec<Instance>) {
    let c = AXIS[HUSH];
    // 이불과 거적. 남쪽 벽은 바닥까지 트였고, 북쪽은 윗길 위의 벽이다.
    for (n, (a, y)) in [(178.0, 3.4), (199.0, 1.7), (221.0, 3.0), (243.0, 1.5), (266.0, 3.2), (288.0, 1.8), (309.0, 3.1), (331.0, 1.6), (352.0, 3.3), (10.0, 5.6), (53.0, 5.7), (106.0, 6.0), (168.0, 7.4), (210.0, 7.0), (254.0, 7.2), (300.0, 7.1), (342.0, 7.4)].into_iter().enumerate() {
        let luck = |k: u32| random(n as u32 * 11 + k + 52100);
        put(out, [SteQuilt0, SteQuilt2, SteQuilt1][n % 3], spot(HUSH, WALL[0] - 0.42, a, y), crate::glass::facing(-(spot(HUSH, 1.0, a, 0.0) - c).with_y(0.0)) * Quat::from_rotation_z(0.05 * (luck(0) - 0.5)), Vec3::new(if luck(1) < 0.5 { 1.0 } else { -1.0 } * (0.92 + 0.16 * luck(2)), 1.0, 1.0));
    }
    for (n, (a, r)) in [(186.0, 20.3), (232.0, 20.4), (277.0, 20.3), (320.0, 20.3), (3.0, 20.2)].into_iter().enumerate() {
        put(out, SteSpare, spot(HUSH, r, a, LOW), out_(a + 90.0 + 10.0 * n as f32 % 23.0), Vec3::splat(1.15));
    }
    // 등을 져 나른 지게들. 가지에는 내리지 않은 등이 걸렸다.
    for (n, (a, r)) in [(208.0, 19.0), (214.0, 20.0), (255.0, 19.6), (298.0, 19.2), (304.0, 20.2), (341.0, 19.5)].into_iter().enumerate() {
        let (at, rot) = (spot(HUSH, r, a, LOW), out_(a) * Quat::from_rotation_y(-FRAC_PI_2 + 0.5 * (n as f32 * 1.7).sin()));
        put(out, SteJige, at, rot, Vec3::splat(1.1));
        for x in [-0.42, 0.42] {
            hung(out, at + rot * Vec3::new(x, 1.72, 0.52) * 1.1, Quat::IDENTITY, n + (x > 0.0) as usize, 0.0, 0.8);
        }
    }
    for n in 0..5u32 {
        put(out, VilBench, spot(HUSH, 17.4, 196.0 + 36.0 * n as f32, LOW), out_(196.0 + 36.0 * n as f32 + 8.0 * (n as f32 * 2.3).sin()) * Quat::from_rotation_y(FRAC_PI_2), Vec3::splat(1.25));
    }
    // 서까래에서 내린 남은 등. 임자의 키와 줄의 길이가 저마다 다르다.
    for (at, top, k) in still() {
        cord(out, CordRope, at, top, 0.34);
        hung(out, at, Quat::from_rotation_y(k as f32 * 2.1), k, 0.0, 0.9);
    }
}

/// 남쪽 반에 걸린 등의 고리와 줄의 위 끝과 번호. 서까래와 그 사이의 도리에 매였다.
fn still() -> impl Iterator<Item = (Vec3, Vec3, usize)> {
    (0..14).flat_map(|k| [7.5, 10.4, 13.3, 16.2, 19.1].into_iter().enumerate().map(move |(j, r)| (k * 5 + j, 186.0 + 13.0 * k as f32 + if j % 2 == 0 { 0.0 } else { 6.5 }, r))).filter(|(n, a, r)| n % 7 != 3 && clear(spot(HUSH, *r, *a, 0.0))).map(|(n, a, r)| {
        let luck = |k: u32| random(n as u32 * 17 + k + 53300);
        let (r, a) = (r + 1.0 * (luck(0) - 0.5), a + 5.0 * (luck(1) - 0.5));
        (spot(HUSH, r, a, 1.0 + 4.6 * luck(2) * luck(2) + 1.6 * luck(3) + if r < 11.5 { 1.2 } else { 0.0 }), spot(HUSH, r, a, roof(r) - 0.25), n)
    })
}

/// 볕뉘의 등이 오르는 것을 보는 눈(`sim`의 `farewell`) 앞을 비운다.
fn clear(at: Vec3) -> bool {
    let (eye, to) = (spot(HUSH, FAREWELL[0], FAREWELL[1], 0.0), AXIS[HUSH] - spot(HUSH, FAREWELL[0], FAREWELL[1], 0.0));
    let off = at - eye;
    off.length() > 5.5 && (off.dot(to) < 0.0 || off.reject_from(to).length() > 2.4)
}

/// 고리 `at`에 걸린 등 하나. `bare`는 덮개가 미끄러져 내린 만큼(0~1), `lit`은 불의 밝기다.
fn hung(out: &mut Vec<Instance>, at: Vec3, rot: Quat, n: usize, bare: f32, lit: f32) {
    put(out, SteLampBody, at, rot, Vec3::ONE);
    out.push(instance(SteLampPane, at, rot, Vec3::ONE, (hex(AMBER) * (0.9 + 2.4 * bare) * lit).extend(1.0), GLOW));
    // 벗겨진 덮개는 목의 끈에 걸려 등 밑에 비스듬히 매달린다.
    let slid = rot * Vec3::new(0.16 * bare, -0.62 * bare, 0.0);
    let luck = |k: u32| random(n as u32 * 13 + k + 54400);
    let tone = Vec3::new(1.12, 1.04, 0.94) * (0.80 + 0.42 * luck(0));
    out.push(instance([SteCover0, SteCover1, SteCover2, SteCover3][(n * 5 + n / 4) % 4], at + slid, rot * Quat::from_rotation_z(-0.55 * bare) * Quat::from_rotation_y(TAU * luck(1)), Vec3::ONE, tone.extend(1.0), PLAIN));
    // 덮개 밑으로 새는 빛.
    fx::sprite(out, at - rot * Vec3::Y * 0.66, 0.9 + 2.0 * bare, (hex(AMBER), (0.34 + 0.5 * bare) * lit), (0, 0.0, 0.0));
}

/// 줄 `g`가 지금 당겨진 만큼.
fn taut(w: &Works, g: usize, t: f32) -> f32 {
    let p = w.was[g] + (w.taut[g] - w.was[g]) * t;
    p * p * (3.0 - 2.0 * p)
}

/// 줄 `g`, 반지름 `r`에서 첫 틀부터 `s`(0~1)만큼 간 데의 높이까지 담은 자리.
fn sagged(g: usize, r: f32, s: f32, pull: f32) -> Vec3 {
    let n = usize::from(s > 0.5);
    let f = s * 2.0 - n as f32;
    let ends = [n, n + 1].map(|k| spot(HUSH, r, FRAMES[g][k], BEAM - 0.36));
    ends[0].lerp(ends[1], f) - Vec3::Y * (SAG[0] + (SAG[1] - SAG[0]) * pull) * 4.0 * f * (1.0 - f)
}

/// 매 프레임 그리는 장치: 흔들리는 등과 그 줄, 쇠판과 지렛대, 벽에서 눕는 널, 발판, 문의 바람막이.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let w = works(world);
    let now = world.tick as f32 + t;
    let bare = w.slipped.map_or(0.0, |s| { let age = now - s.1 as f32; smooth(0.0, 9.0, age) * (1.0 - smooth(BARE as f32 - 22.0, BARE as f32, age)) });
    let noise = w.heard.iter().fold(0.0f32, |a, b| a.max(*b)) / sim::steeple::hush::LOUD;
    for g in 0..2 {
        let pull = taut(w, g, t);
        for r in LINES_AT {
            for k in 0..12 {
                cord(out, CordRope, sagged(g, r, k as f32 / 12.0, pull), sagged(g, r, (k + 1) as f32 / 12.0, pull), 0.5);
            }
        }
        let lamps: Vec<(Vec3, usize)> = rows().enumerate().map(|(k, (_, r, s))| (sagged(g, r, s, pull), k + g * 32)).collect();
        let near = w.slipped.filter(|_| bare > 0.0).and_then(|s| lamps.iter().min_by(|a, b| a.0.distance(s.0).total_cmp(&b.0.distance(s.0))).filter(|l| l.0.distance(s.0) < 9.0).map(|l| l.1));
        let wide = (1.0 - pull) * (0.10 + 0.34 * noise);
        for (at, n) in lamps {
            let way = |k: f32| (time * (2.0 + 0.5 * random(n as u32 * 3)) + n as f32 * 1.9 + k).sin() * wide;
            let hand = Quat::from_rotation_y(TAU * random(n as u32 + 77));
            hung(out, at, Quat::from_rotation_z(way(0.0)) * Quat::from_rotation_x(way(1.3) * 0.7) * hand, n, if near == Some(n) { bare } else { 0.0 }, 1.0);
        }
        press(out, g, pull);
        flaps(out, world, g, t);
    }
    veil(out, smooth(20.0, 75.0, w.over as f32 + if w.over > 0 { t } else { 0.0 }), time);
    // 짝이 쉬는 동안 대신 걷는 걸음: 허리께의 등불과 발밑에 번지는 빛.
    if let Some(at) = w.help {
        for (up, size, strength) in [(1.1, 0.7, 1.0), (1.0, 2.6, 0.6), (0.1, 2.2, 0.35)] {
            fx::sprite(out, at + Vec3::Y * (up + 0.05 * (time * 7.0).sin()), size, (hex(super::EMBER), strength), (0, 0.0, 0.0));
        }
    }
    let lift = wound(world, HUSH);
    if LAMP.y + 9.0 + lift < CROWN {
        cord(out, CordRope, LAMP + Vec3::Y * (9.0 + lift), LAMP.with_y(CROWN), 1.0);
    }
    fx::sprite(out, LAMP + Vec3::Y * lift, 7.0, (hex(WHITE), 0.24), (0, 0.0, 0.0));
    daylight(out, w.over as f32);
}

/// 쇠판과 벽의 지렛대. 판이 내려앉으며 굴대 곁을 눌러 긴 팔이 방 쪽으로 눕고, 그 끝이 줄을 당긴다.
fn press(out: &mut Vec<Instance>, g: usize, pull: f32) {
    let (a, rot) = (plate(g), out_(plate(g)));
    out.push(instance(StePlate, spot(HUSH, UPPER, a, 0.075 - SINK * pull), rot, Vec3::ONE, Vec3::ONE.extend(1.0), PLAIN));
    let (foot, lean) = (spot(HUSH, POST, a, 0.05), rot * Quat::from_rotation_z(PRY * pull));
    put(out, SteLever, foot, lean, Vec3::ONE);
    cord(out, CordRope, foot + lean * Vec3::Y * 1.95, spot(HUSH, POST, a, BEAM - 0.36), 0.8);
}

/// 벽 밑의 경첩으로 눕는 널과 그것을 잡은 쇠줄, 아랫길의 발판과 거기서 걸쇠로 가는 줄, 널이 없는 데를 막은 줄.
fn flaps(out: &mut Vec<Instance>, world: &World, g: usize, t: f32) {
    let floor = world.level.floor.as_ref().expect("층 안이다");
    let lane = lane(world, g);
    let mut laid = 1.0f32;
    for (k, &(set, top, turn)) in lane.parts.iter().enumerate() {
        let (a, set) = (part_at(g, k), &floor.sets[set]);
        let (at, turn) = set.blocks.first().map_or((top, turn), |&(_, middle, rot)| { let (at, turn) = set.place(t, (middle, rot)); (at + turn * Vec3::Y * sim::steeple::hush::THICK / 2.0, turn) });
        laid = laid.min(if set.blocks.is_empty() { 1.0 } else { set.value });
        out.push(instance(SteFlap, at, turn, Vec3::ONE, (WARM * (0.80 + 0.26 * random(k as u32 + 9 * g as u32 + 55100))).extend(1.0), PLAIN));
        // 널마다 한 가닥. 이웃한 널끼리 엇갈려 매였다.
        let s = if k % 2 == 0 { -0.5 } else { 0.5 };
        chain(out, at + turn * Vec3::new(-2.2, -0.05, s), spot(HUSH, WALL[0] - 0.25, a, 4.9) + out_(a) * Vec3::Z * s, 0.45);
        // 발판은 제 널보다 조금 앞에 있다. 밟힌 것은 바닥과 나란하다.
        let s = k as f32 * PART + 0.5;
        let p = lane.at(s).0.with_y(LOW + 0.10 - 0.07 * smooth(s - 0.4, s + 0.2, lane.lit));
        let b = sim::steeple::polar(HUSH, p)[1];
        out.push(instance(SteTreadle, p, out_(b), Vec3::ONE, Vec3::ONE.extend(1.0), PLAIN));
        let run = [spot(HUSH, TREAD + 0.9, b, LOW + 0.10), spot(HUSH, LEDGE[0], a, LOW + 0.12), spot(HUSH, WALL[0] - 0.3, a, -0.35)];
        run.windows(2).for_each(|r| cord(out, CordRope, r[0], r[1], 0.45));
    }
    // 널이 다 누우면 그 앞의 줄이 풀려 늘어진다.
    let a = east(GAPS[g][0] - 0.45);
    let up = 1.0 - smooth(0.8, 1.0, laid);
    let ends = [LEDGE[0] + 0.1, LEDGE[1] - 0.1].map(|r| spot(HUSH, r, a, 0.0));
    ends.iter().for_each(|&p| beam(out, p, p + Vec3::Y * 1.15, 0.55));
    if up > 0.0 {
        for y in [0.6, 1.05] {
            let mid = ends[0].midpoint(ends[1]) + Vec3::Y * (y * up - 0.10 * up + 0.03);
            ends.iter().for_each(|&p| cord(out, CordRope, p + Vec3::Y * y, mid, 0.6));
        }
    }
}

/// 나가는 문의 바람막이 두 짝. `open`은 걷힌 만큼이다.
fn veil(out: &mut Vec<Instance>, open: f32, time: f32) {
    let a = DOORS[1];
    let (foot, rot) = (spot(HUSH, 21.15, a, 4.75), out_(a) * Quat::from_rotation_y(-FRAC_PI_2));
    beam(out, foot + rot * Vec3::new(-3.1, 0.14, 0.0), foot + rot * Vec3::new(3.1, 0.14, 0.0), 0.5);
    for s in [-3.0, 3.0] {
        beam(out, foot + rot * Vec3::new(s, 0.14, 0.0), foot + rot * Vec3::new(s, 0.14, -0.75), 0.6);
    }
    for hand in [1.0f32, -1.0] {
        let sway = Quat::from_rotation_x(0.02 * (time * 1.3 + hand).sin() * (1.0 - open));
        put(out, SteCurtain, foot + rot * Vec3::X * -2.75 * hand, rot * if hand < 0.0 { Quat::from_rotation_y(PI) } else { Quat::IDENTITY } * sway, Vec3::new(1.0 - 0.78 * open, 1.0, 1.0 + 0.9 * open));
    }
}

/// 바깥에서 돌아본 이 방의 문. 반쯤 걷힌 바람막이 너머로 덮인 등이 보인다. `foot`은 문지방이고 바깥은 `out_(a)`의 +x다.
pub fn behind(out: &mut Vec<Instance>, foot: Vec3, a: f32, time: f32) {
    let rot = out_(a) * Quat::from_rotation_y(FRAC_PI_2);
    beam(out, foot + rot * Vec3::new(-2.6, 4.3, -2.3), foot + rot * Vec3::new(2.6, 4.3, -2.3), 0.5);
    for hand in [1.0f32, -1.0] {
        let sway = Quat::from_rotation_x(0.02 * (time * 1.3 + hand).sin());
        put(out, SteCurtain, foot + rot * Vec3::new(-2.5 * hand, 4.16, -2.3), rot * if hand < 0.0 { Quat::from_rotation_y(PI) } else { Quat::IDENTITY } * sway, Vec3::new(0.60, 0.92, 1.3));
    }
    for (n, (x, y)) in [(-0.7, 3.5), (0.15, 3.0), (0.8, 3.7)].into_iter().enumerate() {
        let at = foot + rot * Vec3::new(x, y, -2.9);
        cord(out, CordRope, at, at.with_y(foot.y + 4.5), 0.34);
        hung(out, at, Quat::from_rotation_y(n as f32 * 2.1), n + 3, 0.0, 1.0);
    }
}

/// 헌 지붕으로 비껴 든 새벽과, 바람막이가 걷힌 문으로 쏟아지는 볕.
fn daylight(out: &mut Vec<Instance>, over: f32) {
    let sun = Vec3::from_array(crate::weather::DAWN.sun).normalize();
    for (r, a, wide) in [(13.0, 20.0, 2.2), (11.5, 80.0, 1.7), (1.0, 0.0, 2.6)] {
        let from = spot(HUSH, r, a, roof(r) + 0.4);
        // 낮은 해는 벽의 틈까지 밀려 들 만큼만 기운다.
        let way = -(sun + Vec3::Y * 0.9).normalize();
        fx::beam(out, from, from + way * 26.0, wide, fx::Style::Tint(hex(0xff9a48)), 0.032);
    }
    let day = smooth(20.0, 90.0, over);
    if day > 0.0 {
        // 문의 안쪽 끝에 새벽의 하늘과 산이 보이고, 그 앞에 바깥 길의 널과 밧줄 난간이 걸린다.
        let (foot, rot) = (spot(HUSH, 21.72, DOORS[1], 0.0), out_(DOORS[1]) * Quat::from_rotation_y(-FRAC_PI_2));
        out.push(instance(SteDawn, foot, rot, Vec3::ONE, (Vec3::splat(1.25) * day).extend(1.0), GLOW));
        slab(out, foot + rot * Vec3::new(0.0, 0.03, -2.15), out_(DOORS[1]), [2.1, 4.6]);
        for x in [-1.9, 0.1] {
            put(out, SteRail, foot + rot * Vec3::new(x, 0.03, -2.9), rot, Vec3::ONE);
        }
        let gate = spot(HUSH, 21.4, DOORS[1], 2.1);
        let inward = (AXIS[HUSH] - gate).with_y(-1.5).normalize();
        fx::beam(out, gate, gate + inward * 22.0, 2.6, fx::Style::Tint(hex(0xffc070)), 0.10 * day);
        fx::sprite(out, gate, 7.0, (hex(0xffb45a), 0.22 * day), (0, 0.0, 0.0));
    }
}

/// 스위치 `s`에 딸린 이 방의 그림. 아랫길의 걸음은 `scene`의 발판과 널이 곧 그림이다.
pub fn gear(_: &mut Vec<Instance>, _: &World, _: &Switch, _: Option<f32>, _: f32) {}

/// 이 방의 장치가 바꾸는 빛. 매 프레임 불리고, 방의 날씨에서 처음 값이 온다.
pub fn mood(world: &World, t: f32, mood: &mut Mood, glows: &mut Vec<Lamp>) {
    let w = works(world);
    // 아침 햇빛이 헌 지붕으로 들고, 덮개 밑으로 새는 불이 밑에서 번진다.
    mood.key *= 1.7;
    mood.low *= Vec3::new(1.95, 1.48, 1.06);
    mood.high *= Vec3::new(1.52, 1.34, 1.14);
    for (g, frames) in FRAMES.into_iter().enumerate() {
        for a in [frames[0].midpoint(frames[1]), frames[1].midpoint(frames[2])] {
            glows.push(Lamp { at: spot(HUSH, 13.9, a, 2.2 + 0.6 * taut(w, g, t)), radius: 12.0, color: hex(AMBER) * 11.0, seed: a });
        }
    }
    for a in [215.0, 270.0, 325.0] {
        glows.push(Lamp { at: spot(HUSH, 14.0, a, 3.0), radius: 15.0, color: hex(AMBER) * 12.0, seed: a });
    }
    if let Some(at) = w.help {
        glows.push(Lamp { at: at + Vec3::Y * 1.1, radius: 9.0, color: hex(super::EMBER) * 18.0, seed: 5.0 });
    }
    let day = smooth(20.0, 90.0, w.over as f32);
    if day > 0.0 {
        glows.push(Lamp { at: spot(HUSH, 19.8, DOORS[1], 2.6), radius: 18.0, color: hex(0xffd9a0) * 40.0 * day, seed: 1.0 });
    }
}

/// `Event::Cue(56 + n)`의 소리: 줄이 팽팽해진다, 풀린다, 덮개가 미끄러진다, 다시 덮인다, 볕뉘의 등이 감겨 오른다, 문의 바람막이가 걷힌다, 등끼리 부딪는다, 비었다.
pub const SOUNDS: [Sound; 8] = [
    (0.5, &[Note::new(&TAIKO, 0.0, 0.10, 88.0, 60.0, 0.9), Note::new(&IRON, 0.02, 0.10, 240.0, 220.0, 0.5), Note::new(&WOOD, 0.10, 0.06, 180.0, 240.0, 0.9), Note::new(&WOOD, 0.18, 0.06, 240.0, 330.0, 0.8)]),
    (0.35, &[Note::new(&WOOD, 0.0, 0.08, 230.0, 130.0, 1.0), Note::new(&HISS, 0.02, 0.18, 1100.0, 500.0, 0.3), Note::new(&IRON, 0.16, 0.06, 620.0, 600.0, 0.2)]),
    (0.5, &[Note::new(&HISS, 0.0, 0.22, 1700.0, 600.0, 0.7), Note::new(&IRON, 0.10, 0.10, 780.0, 760.0, 0.5), Note::new(&TAIKO, 0.05, 0.14, 130.0, 70.0, 0.8)]),
    (0.25, &[Note::new(&HISS, 0.0, 0.16, 700.0, 1300.0, 0.5), Note::new(&WOOD, 0.14, 0.05, 320.0, 260.0, 0.8)]),
    (0.5, &[Note::new(&WOOD, 0.0, 0.05, 260.0, 220.0, 0.8), Note::new(&WOOD, 0.16, 0.05, 270.0, 230.0, 0.8), Note::new(&WOOD, 0.32, 0.05, 285.0, 240.0, 0.8), Note::new(&TOLL, 0.10, 0.9, 330.0, 330.0, 0.7), Note::new(&BELL, 0.40, 0.9, 495.0, 495.0, 0.5)]),
    (0.45, &[Note::new(&WIND, 0.0, 0.5, 500.0, 900.0, 0.8), Note::new(&IRON, 0.05, 0.06, 900.0, 860.0, 0.2), Note::new(&IRON, 0.18, 0.06, 980.0, 940.0, 0.2)]),
    (0.22, &[Note::new(&IRON, 0.0, 0.06, 1180.0, 1160.0, 0.8), Note::new(&IRON, 0.05, 0.05, 1420.0, 1400.0, 0.4)]),
    super::QUIET,
];

/// `Event::Cue(56 + n)`이 난 자리에 피는 빛. `n`은 0에서 7까지다.
pub fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    let left = 1.0 - age / 50.0;
    if left <= 0.0 {
        return;
    }
    match n {
        0 | 1 => knock(out, at, if n == 0 { 1.5 } else { 1.0 }, age, seed),
        2 => {
            fx::sprite(out, at, 3.0 + 2.0 * (1.0 - left), (hex(0xffc060), 0.7 * left), (0, 0.0, 0.0));
            fx::sparks(out, at, age, (10, 2.2), seed);
        }
        4 => fx::sprite(out, at, 4.0 + 5.0 * (1.0 - left), (hex(WHITE), 0.6 * left), (0, 0.0, 0.0)),
        5 => (0..6).for_each(|k| fx::puff(out, at + Quat::from_rotation_y(k as f32 * 1.05) * Vec3::X * (0.6 + 1.6 * (1.0 - left)) + Vec3::Y * (0.3 + 0.5 * k as f32), 0.9, Vec3::new(0.50, 0.42, 0.32), (seed + k, 1.0 - left))),
        6 => fx::sparks(out, at, age, (4, 1.0), seed),
        _ => {}
    }
}

/// 시험이 이 방의 길로 치는 모형과, 방이 제 모습으로 이미 그린 바닥이라 널을 깔지 않는 데.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[];
#[cfg(test)]
pub fn bare(p: Vec3) -> bool {
    // 둥근 바닥은 한 조각이 30도인 `SteFloor`다. 쇠판은 `scene`이 그린다.
    let [_, a] = sim::steeple::polar(HUSH, p);
    p.y < LOW + 0.3 || (0..2).any(|g| (plate(g) - a).abs() < 5.0)
}

/// 늘어진 등도 그 밑을 걷는 사람의 머리에 닿지 않고, 줄이 팽팽하면 더 높이 나란히 선다.
#[cfg(test)]
#[test]
fn lamps_clear_heads_and_rise_when_the_rope_is_taut() {
    for (g, (_, r, s)) in (0..2).flat_map(|g| rows().map(move |row| (g, row))) {
        let [slack, tight] = [0.0, 1.0].map(|pull| sagged(g, r, s, pull).y);
        assert!(slack - 0.92 > LOW + 4.0 && tight > slack && BEAM - 0.36 - tight <= SAG[1] + 1e-4, "{g} {r} {s} {slack} {tight}");
    }
}
