//! 싸우는 그렝이의 몸과, 그가 다루는 돌과 먹줄과 쇠못. 때와 자리는 `sim::keep::duel`이 정하고, 자세는 `assets/folk/greng-*.txt`에 있다.

use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::LazyLock;

use glam::{EulerRot, Quat, Vec3};
use sim::boss::{Boss, Hazard, HazardKind, Prop, PropKind, RING_WIDTH};
use sim::castle::Floor;
use sim::folk::Who;
use sim::heart::{MARBLE_BEAT, MARBLE_WARN, act, wind_up};
use sim::keep::duel::{EASES, GIVEN, HAULED, Move, WINDS, gesture, shoving, stake, thrown, whirled};
use sim::tale::HANDS;

use crate::devices::cord;
use crate::folk::{kit, read, walk};
use crate::fx;
use crate::models::{Danger, hex, instance, random, swell};
use crate::puppet::{Hands, Look, Moves, Pose, Stage};
use crate::render::{DRY, GLOW, Instance, PLAIN};
use crate::shapes::Shape::{self, *};

const BODY: [Shape; 7] = [GrengHead, Greng, GrengGear, GrengSquare, GrengLoad, GrengLamp, GrengPulley];
/// 모형의 원점은 발바닥에서 1.4 위인데 규칙은 1.5 위에 둔다.
const SINK: f32 = -0.1;
/// 자세를 고쳐 잡는 틱.
pub const FADE: u32 = 20;
/// 두 걸음에 나아가는 거리. `folk::walk`이 쓰는 것과 같다.
const PACE: f32 = 1.87;
/// 등 속의 심지와, 줄을 당기는 두 주먹 사이. 기본 자세의 자리다.
const WICK: Vec3 = Vec3::new(-0.95, 1.56, -0.68);

/// 돌가루와 먹과 쇠와, 곧 닥칠 자리를 알리는 등불의 빛깔.
pub const DUST: u32 = 0xb49a78;
const SMOKE: u32 = 0x4a443e;
const LIME: u32 = 0xe9dcc0;
const INK: u32 = 0x14110f;
const STEEL: u32 = 0x5a5350;
const WARN: u32 = 0xffa040;

const STANCES: [(&str, &str); 8] = [
    ("heave", include_str!("../assets/folk/greng-heave.txt")),
    ("kneel", include_str!("../assets/folk/greng-kneel.txt")),
    ("measure", include_str!("../assets/folk/greng-measure.txt")),
    ("offer", include_str!("../assets/folk/greng-offer.txt")),
    ("pull", include_str!("../assets/folk/greng-pull.txt")),
    ("raise", include_str!("../assets/folk/greng-raise.txt")),
    ("shove", include_str!("../assets/folk/greng-shove.txt")),
    ("stamp", include_str!("../assets/folk/greng-stamp.txt")),
];

fn stance(name: &str) -> &'static Pose {
    static ALL: LazyLock<Vec<Pose>> = LazyLock::new(|| STANCES.iter().map(|(_, text)| read(&kit(Who::Greng).bones, text, |joint, by| Some((joint.to_owned(), by)))).collect());
    &ALL[STANCES.iter().position(|s| s.0 == name).unwrap_or_else(|| panic!("그렝이에게 {name} 자세가 없다"))]
}

/// 몸짓이 바뀌면 달라지는 번호. 바뀔 때마다 앞 자세에서 섞어 넘어간다.
pub fn scene(b: &Boss) -> u32 {
    let doing = gesture(b, 0).filter(|_| b.dazed == 0).map_or(0, |(kind, ..)| 1 + kind as u32);
    doing * 100 + if doing == 0 && matches!(b.act, act::RUSH | act::PAIR | act::CHANGE) { b.act + 1 } else { 0 } + 10000 * u32::from(!b.awake)
}

fn soft(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// 닿는 때에서 `s`틱 지난 몸짓.
fn stroke(rest: Pose, kind: Move, s: f32, hold: f32) -> Pose {
    let ready = soft((s + WINDS) / (WINDS - 8.0));
    match kind {
        Move::Strike if s < 0.0 => rest.mix(stance("raise"), ready).mix(stance("stamp"), ((s + 6.0) / 6.0).clamp(0.0, 1.0).powi(2)),
        Move::Strike => stance("stamp").clone(),
        Move::Scrape => rest.mix(stance("stamp"), ready),
        // 줄을 놓은 손이 튕겨 나온다.
        Move::Snap => rest.mix(stance("pull"), ready * (1.0 - 0.75 * soft((s - hold + 4.0) / 6.0))),
        Move::Lay => rest.mix(stance("measure"), soft((s + WINDS) / WINDS)).mix(stance("raise"), 0.35 * soft((s - hold) / EASES)),
    }
}

pub fn pose(b: &Boss, m: &Moves, h: &mut Hands) {
    let rest = h.bones.rest();
    let breath = (m.clock * 1.5).sin();
    let doing = gesture(b, 0).filter(|_| b.dazed == 0 && b.awake && !m.talk);
    let speed = m.go.with_y(0.0).length();
    let going = soft(speed / 1.4);
    h.pose = match doing {
        _ if b.hp <= 0.0 => {
            // 곱자부터 바닥에 누이고 무릎을 꿇는다. 마지막에 도르래를 내민다.
            let down = stance("measure").mix(stance("kneel"), soft((m.down - 1.1) / 0.9));
            let out = if b.act == HANDS { soft(b.ticks as f32 / 45.0) } else { 0.0 };
            down.mix(stance("offer"), out)
        }
        // 말을 걸러 일어서기 전에는 두 사람이 들어서며 말하는 동안에도 엎드려 돌의 틈을 잰다.
        _ if !b.awake => stance("measure").clone(),
        _ if m.talk => rest,
        _ if b.dazed > 0 => stance("kneel").mix(&rest, soft((26.0 - b.dazed as f32) / 26.0)),
        Some((kind, s, hold)) => stroke(rest, kind, s, hold),
        None => match (shoving(b), &kit(Who::Greng).gait) {
            (Some((low, _)), Some(gait)) => {
                let bent = rest.mix(stance("shove"), low);
                let step = walk(kit(Who::Greng), gait, m.far);
                let legs = |i: usize| ["Thigh", "Shin", "Foot", "Toes", "Seat", "Knee"].iter().any(|n| h.bones.names[i].starts_with(n));
                bent.mix_by(&step, |i| if legs(i) { going } else { going * (1.0 - low) })
            }
            _ if b.act == act::PAIR && (b.guard || b.ticks > 1) => rest.mix(stance("pull"), soft(b.ticks as f32 / 20.0)),
            (_, Some(gait)) => {
                // 다리를 건널 때는 몸을 낮추고 짐을 앞세워 서두른다.
                let bent = rest.mix(stance("shove"), if b.act == act::CHANGE { 0.55 * soft((speed - 4.0) / 3.0) } else { 0.0 });
                bent.mix(&walk(kit(Who::Greng), gait, m.far), if b.act == act::CHANGE { going * 0.6 } else { going })
            }
            _ => rest,
        },
    };
    let standing = b.hp > 0.0 && b.dazed == 0 && b.awake && !m.talk;
    if standing && doing.is_none() && shoving(b).is_none() && b.act != act::PAIR {
        // 곱자를 한 걸음 앞에 짚고, 몸이 지나가면 들어 다시 앞에 짚는다.
        let p = (m.far / PACE).rem_euclid(1.0);
        let (lean, lift) = if p < 0.55 { (1.0 - 2.0 * p / 0.55, 0.0) } else { let q = (p - 0.55) / 0.45; (2.0 * soft(q) - 1.0, (q * PI).sin()) };
        // 팔이 흔들려도 자루는 곧게 서고, 손이 오르내린 만큼 주먹 속에서 미끄러진다.
        let back = Quat::IDENTITY.slerp(h.place("Grip").to_scale_rotation_translation().1.inverse(), going);
        let (x, y, z) = back.to_euler(EulerRot::XYZ);
        h.turn("Grip", x.to_degrees(), y.to_degrees(), z.to_degrees());
        let high = |pose: &Pose| h.bones.place(pose)[h.bones.find("Grip")].w_axis.y;
        let slid = high(&h.bones.rest()) - high(&h.pose);
        h.turn("Grip", 8.5 * lean * going, 0.0, 0.0);
        h.shift("Square", 0.0, (slid + 0.20 * lift) * going, 0.0);
        // 짐을 추슬러 돌 하나를 떨군다. 몸을 쓰지 않는 사이에 겹친다.
        let toss = [(b.act, b.ticks)].into_iter().chain(b.over.iter().map(|o| (o.act, o.ticks))).filter(|a| matches!(a.0, act::THROW | act::MEDLEY)).map(|a| a.1).find(|&t| (10..24 + 34 * 6).contains(&t));
        if let Some(t) = toss {
            let s = (t as f32 - 10.0) % 34.0;
            h.pose = h.pose.mix(stance("heave"), if s < 14.0 { soft(s / 14.0) } else { soft((26.0 - s) / 12.0) });
        }
    }
    match doing {
        // 곱자의 발이 돌 위를 좌우로 긁는다.
        Some((Move::Scrape, s, hold)) => {
            let part = ((s / 6.0).clamp(0.0, 1.0)).min(((hold - s) / 6.0).clamp(0.0, 1.0));
            h.turn("Spine", 0.0, 13.0 * part * (s * TAU / 14.0).sin(), 0.0);
        }
        // 팽팽한 줄이 손안에서 떤다.
        Some((Move::Snap, s, hold)) if s >= 0.0 && s < hold => h.turn("Chest", 1.5 * (s * 0.5).sin(), 3.0 * (s * 0.16).sin(), 0.0),
        _ => {}
    }
    if b.act == act::PAIR && b.guard && standing {
        h.turn("Chest", 1.2 * (m.clock * 2.2).sin(), 0.0, 0.0);
    }
    if b.dazed > 26 || b.hp <= 0.0 {
        // 숨이 차다.
        h.turn("Chest", 2.0 * (m.clock * 4.0).sin() * (1.0 - (m.down / 6.0).min(1.0)), 0.0, 0.0);
    }
    h.size("Chest", 1.0 + breath * 0.004, 1.0 + breath * 0.006, 1.0 + breath * 0.008);
    h.turn("Chest", breath * 0.5, 0.0, 0.0);
    h.turn("Head", -breath * 0.5, 0.0, 0.0);
    h.shift("Hips", 0.0, SINK, 0.0);
}

pub fn draw(s: &mut Stage, b: &Boss, look: &Look) {
    let wick = look.spot("Lamp", WICK);
    fx::flame(s.out, wick - Vec3::Y * 0.06, 0.20, 1.0, 61);
    fx::sprite(s.out, wick, 2.2, (hex(crate::keep::EMBER), 0.55), (0, 0.0, 0.0));
    if b.hp > 0.0 && b.chain.is_some() {
        // 풀려 내려온 줄이 팔과 허리를 감는다. 그 끝은 `hoist`의 다리 꼭대기에 걸려 있다.
        for k in 0..3 {
            let (at, n) = (look.spot("Chest", Vec3::new(0.0, 0.72 + 0.22 * k as f32, -0.1)), 10);
            let on = |i: u32| at + look.frame("Chest").transform_vector3(Vec3::new((i as f32 / n as f32 * TAU).cos() * 0.86, 0.10 * (i as f32 * 1.3 + k as f32).sin(), (i as f32 / n as f32 * TAU).sin() * 0.62));
            (0..n).for_each(|i| cord(s.out, CordRope, on(i), on(i + 1), 1.0));
        }
    }
    let body = &BODY[..if b.hp <= 0.0 && b.act == GIVEN { 6 } else { 7 }];
    if b.flash > 21 {
        look.body(s, body, true, Vec3::ONE);
    } else {
        // 젖은 어둠 속에서도 뼈와 돌짐의 윤곽이 읽히게 조금 밝힌다.
        look.coat(s, body, Vec3::splat(1.6), (PLAIN, DRY));
    }
    look.coat(s, &[GrengLampGlow], hex(crate::keep::EMBER) * 2.0, (GLOW, 0));
}

/// 다듬은 돌덩이. `at`이 가운데다. 모형의 원점은 밑면이다.
fn block(out: &mut Vec<Instance>, at: Vec3, turn: Quat, size: Vec3, seed: u32) {
    let shape = if seed.is_multiple_of(2) { KeeCurb0 } else { KeeCurb1 };
    out.push(instance(shape, at - turn * Vec3::Y * 0.49 * size.y, turn, size, Vec3::new(2.5, 2.25, 1.95).extend(1.0), PLAIN));
}

/// 튀는 돌조각. 둥근 알갱이가 아니라 모난 돌이다.
pub fn chips(out: &mut Vec<Instance>, at: Vec3, age: f32, count: (u32, f32), seed: u32) {
    let first = out.len();
    fx::rubble(out, at, age, count, DUST, seed);
    for i in &mut out[first..] {
        (i.shape, i.color) = (KeeCurb0 as u32, Vec3::new(2.5, 2.25, 1.95).extend(1.0));
    }
}

/// 두 점 사이에 박힌 나무. 모형의 길이는 1이다.
fn timber(out: &mut Vec<Instance>, from: Vec3, to: Vec3, thick: f32) {
    let way = to - from;
    out.push(instance(GlaTimber, from, Quat::from_rotation_arc(Vec3::Y, way.normalize_or(Vec3::Y)), Vec3::new(thick, way.length().max(0.01), thick), Vec3::ONE.extend(1.0), PLAIN));
}

/// 석회로 그은 금. 때가 가까울수록(`near`) 등불 빛으로 밝아져 어두운 바닥에서도 읽힌다.
fn limed(out: &mut Vec<Instance>, from: Vec3, to: Vec3, wide: f32, near: f32) {
    let way = to - from;
    let color = (hex(LIME) * 0.55).lerp(hex(WARN) * 1.5, near * near);
    out.push(instance(Box, from.midpoint(to) + Vec3::Y * 0.02, Quat::from_rotation_arc(Vec3::Z, way.normalize_or(Vec3::Z)), Vec3::new(wide, 0.012, way.length().max(0.01)), color.extend(1.0), GLOW));
}

/// 덮칠 띠. 두 가장자리에 금이 그어지고, 그 사이를 깎아 낼 자리처럼 빗금이 `near`만큼 채운다.
fn hatched(out: &mut Vec<Instance>, from: Vec3, way: Vec3, (long, half): (f32, f32), near: f32) {
    let way = way.normalize_or(Vec3::X);
    let side = way.cross(Vec3::Y) * half;
    for s in [side, -side] {
        limed(out, from + s, from + s + way * long, 0.10, near);
    }
    let step = half.clamp(0.5, 1.1);
    for n in 0..(long * near / step) as u32 {
        let at = from + way * (n as f32 * step);
        let slant = way * (half * 0.9).min(long - n as f32 * step);
        limed(out, at - side * 0.86, at + side * 0.86 + slant, 0.05, near);
    }
}

/// 돌이 떨어질 자리. 걸음쇠로 그린 동그라미와 가운데의 열십자이고, 안쪽 동그라미가 바깥에 닿을 때 떨어진다. 위에서는 돌가루가 먼저 흘러내린다.
fn compass(out: &mut Vec<Instance>, spot: Vec3, wide: f32, near: f32) {
    let on = |i: u32, n: u32, r: f32| spot + Quat::from_rotation_y(i as f32 * TAU / n as f32) * Vec3::X * r;
    for (n, r, thick) in [(18, wide * 0.5, 0.11), (12, wide * 0.5 * near, 0.07)] {
        (0..n).for_each(|i| limed(out, on(i, n, r), on(i + 1, n, r), thick, near));
    }
    for i in 0..2 {
        limed(out, on(i, 4, wide * 0.16), on(i + 2, 4, wide * 0.16), 0.06, near);
    }
    let seed = (spot.x * 13.0 + spot.z * 29.0) as i32 as u32;
    for k in 0..2 {
        let p = (near * 2.5 + 0.5 * k as f32).fract();
        fx::puff(out, spot + Vec3::Y * 4.5 * (1.0 - p * p), 0.5, hex(DUST), (seed.wrapping_add(k), p));
    }
}

/// 바닥에 친 먹줄.
fn inked(out: &mut Vec<Instance>, from: Vec3, to: Vec3, wide: f32) {
    let way = to - from;
    out.push(instance(Box, from.midpoint(to), Quat::from_rotation_arc(Vec3::Z, way.normalize_or(Vec3::Z)), Vec3::new(wide, 0.012, way.length().max(0.01)), hex(INK).extend(1.0), PLAIN));
}

/// 닥칠 일의 표시와, 도르래로 매단 덮개돌.
pub fn omen(out: &mut Vec<Instance>, b: &Boss, floor: &Floor, at: Vec3, time: f32) {
    if b.hp <= 0.0 {
        return;
    }
    if b.act == act::PAIR || b.guard || b.chain.is_some() {
        hoist(out, b, floor, at, time);
    }
    if b.dazed == 0 && b.act == act::RUSH && (wind_up(b) + 1..=wind_up(b) + act::WIND_UP).contains(&b.ticks) {
        // 지게가 밀고 갈 폭만큼 먹줄 두 가닥이 그어진다.
        let near = (b.ticks - wind_up(b)) as f32 / act::WIND_UP as f32;
        let (from, long) = (at.with_y(floor.stage.ground() + 0.03), at.distance(b.mark) + b.radius);
        let side = b.facing.cross(Vec3::Y) * b.radius;
        hatched(out, from, b.facing, (long, b.radius), near);
        for side in [side, -side] {
            inked(out, from + side, from + side + b.facing * long * (near * 2.0).min(1.0), 0.07);
        }
    }
}

/// 그를 덮은 돌. 도르래와 먹줄이 하나 멈출 때마다 한쪽이 처지고, 둘 다 멈추면 등 뒤에 내려앉는다.
fn hoist(out: &mut Vec<Instance>, b: &Boss, floor: &Floor, at: Vec3, time: f32) {
    let foot = at - Vec3::Y * sim::keep::foot::STANCE;
    let Some(field) = floor.stage.field(b.phase) else { return };
    let inward = (field.mid - foot).with_y(0.0).normalize_or(b.facing);
    let side = inward.cross(Vec3::Y);
    let back = foot - inward * 1.5;
    let fallen = b.chain.is_some();
    // 줄을 당기기 시작하면 두 다리 기둥이 서고 돌이 딸려 올라간다. 뒤에서 보아도 그를 가리지 않게 셋째 다리 대신 버팀줄로 당긴다.
    let up = if b.guard || fallen { 1.0 } else { soft((b.ticks as f32 - 4.0) / (HAULED as f32 - 4.0)) };
    if up <= 0.0 {
        return;
    }
    let gin = back + Vec3::Y * 7.4 * up + inward * 1.1;
    for s in [-3.3, 3.3] {
        timber(out, back + side * s, gin + side * s * 0.05, 0.85);
    }
    let stay = back - inward * 2.6;
    timber(out, stay - Vec3::Y * 0.1, stay - inward * 0.3 + Vec3::Y * 0.6, 0.6);
    cord(out, CordRope, stay - inward * 0.2 + Vec3::Y * 0.45, gin, 1.0);
    let guards: Vec<&Prop> = floor.props.iter().filter(|p| p.kind.guards()).collect();
    let stopped = guards.iter().filter(|p| p.down > 0).count() as f32;
    // 내려앉은 돌은 발을 땅에 박고 그의 뒤에 기댄다.
    let drop = if fallen { soft((sim::keep::duel::BOUND as f32 - b.dazed as f32) / 14.0) } else { 0.0 };
    let (high, tilt) = (4.9 * up - 0.45 * stopped, 0.10 * stopped + 0.02 * (time * 1.1).sin());
    let slab = (foot + inward * 0.1 + Vec3::Y * high).lerp(back - inward * 0.2 + Vec3::Y * 0.75, drop);
    let turn = Quat::from_rotation_arc(Vec3::X, side) * Quat::from_rotation_z(tilt) * Quat::from_rotation_x(0.35 * drop);
    out.push(instance(KeeFlag0, slab + Vec3::Y * 0.45, turn, Vec3::new(2.3, 2.4, 2.6), Vec3::splat(1.3).extend(1.0), PLAIN));
    for s in [-1.3, 1.3] {
        cord(out, CordRope, slab + turn * Vec3::new(s, 0.4, 0.0), gin, 1.1);
    }
    for p in guards {
        cord(out, CordRope, p.pos + Vec3::Y * if p.kind == PropKind::Mirror { 0.9 } else { 0.55 }, gin, 1.2);
    }
    if fallen {
        cord(out, CordRope, at + Vec3::Y * 0.1, gin, 1.3);
    }
    if b.guard {
        // 그가 쥔 줄의 끝.
        cord(out, CordRope, at + b.facing * 1.1 + Vec3::Y * 0.5, gin, 1.1);
    }
}

/// 날아오고 떨어지고 그어지는 것. 여기서 다 그렸으면 `true`다.
pub fn hazard(out: &mut Vec<Instance>, h: &Hazard, at: Vec3, (floor, time, t): (&Floor, f32, f32)) -> bool {
    let ground = floor.stage.ground();
    let seed = (h.vel.x * 5.0 + h.vel.z * 7.0 + h.pos.y) as i32 as u32 % 997;
    match h.kind {
        HazardKind::Orb if h.size == 0.45 => {
            // 대장간의 긴 못이 끝을 앞세워 난다.
            let turn = Quat::from_rotation_arc(Vec3::Y, h.vel.normalize_or(Vec3::Y));
            out.push(instance(Cone, at, turn, Vec3::new(0.20, 1.5, 0.20), hex(STEEL).extend(1.0), PLAIN));
            out.push(instance(Cylinder, at - turn * Vec3::Y * 0.78, turn, Vec3::new(0.42, 0.10, 0.42), hex(STEEL).extend(1.0), PLAIN));
            fx::trail(out, at, h.vel.normalize_or(Vec3::X), (0.5, 2.6), (hex(0xd8d0c8), 0.5), seed);
            fx::sprite(out, at, 1.5, (hex(WARN), 0.35), (0, 0.0, 0.0));
        }
        HazardKind::Orb => {
            let spin = Quat::from_rotation_y(seed as f32) * Quat::from_rotation_x(time * 8.0);
            block(out, at, spin, Vec3::new(0.72, 0.62, 0.95) * h.size * 1.35, seed);
            fx::sprite(out, at, h.size * 3.6, (hex(0xffe2b0), 0.34), (0, 0.0, 0.0));
            // 지나온 길에 돌가루가 남아 흩어진다.
            let gone = h.ticks as f32 + t;
            for k in 0..3 {
                let p = ((gone + k as f32 * 5.0) % 15.0) / 15.0;
                let back = at - h.vel * sim::DT * 15.0 * p;
                fx::puff(out, back + Vec3::Y * 0.25 * p, 0.6 + 0.8 * p, hex(DUST), (seed + k, p));
            }
            if h.vel.y < -1.0 && at.y > ground + 0.5 {
                let left = (at.y - ground - 0.5) / -h.vel.y;
                compass(out, (at + h.vel * left).with_y(ground), h.size * 2.4, 1.0 - left.min(1.0));
            }
        }
        HazardKind::Beam => line(out, h, at.with_y(ground + 0.03), &floor.stage, t),
        HazardKind::Ring => heave(out, h, at.with_y(ground), &floor.stage, t),
        HazardKind::Flame => {
            // 판돌 밑에 묻힌 숯이 달아오르며 틈으로 연기가 샌다. 둘레의 금 안이 타는 자리다.
            let near = (h.ticks as f32 / h.wait.max(1) as f32).min(1.0);
            let on = |x: f32, z: f32| h.pos + Vec3::new(x, 0.09, z) * Vec3::new(h.size, 1.0, h.size);
            for (from, to) in [((-1.0, -1.0), (1.0, -1.0)), ((1.0, -1.0), (1.0, 1.0)), ((1.0, 1.0), (-1.0, 1.0)), ((-1.0, 1.0), (-1.0, -1.0))] {
                limed(out, on(from.0, from.1), on(to.0, to.1), 0.12, near);
            }
            if h.ticks < h.wait {
                fx::embers(out, h.pos + Vec3::Y * 0.09, h.size * 2.0, 0.1 + 0.45 * near, false);
                let seed = (h.pos.x * 3.0 + h.pos.z * 17.0).abs() as u32;
                for k in 0..5 {
                    let p = (time * 0.7 + random(seed + k)).fract();
                    let spot = on(1.6 * random(seed + k + 20) - 0.8, 1.6 * random(seed + k + 40) - 0.8);
                    fx::puff(out, spot + Vec3::Y * 1.8 * p, 1.1, hex(SMOKE), (seed + k, 1.0 - (1.0 - p) * near));
                }
            }
            crate::heart::isles::blaze(out, h);
        }
        HazardKind::Wave => swell(out, h, at, Danger::Tear, 0x4f7f8c),
        HazardKind::Rock => {
            let part = h.sunk(t);
            compass(out, at, h.size * 2.4, (h.ticks as f32 / h.life as f32).min(1.0));
            let pack = floor.boss.as_ref().map(|b| b.prev_pos.lerp(b.pos, t) + Vec3::Y * 1.7 - b.facing * 0.5).filter(|_| thrown(h));
            // 짐에서 튀어 오른 돌은 포물선을 그리고, 갱의 비계에서 떨어지는 것은 곧게 떨어진다.
            let spot = pack.map_or(at + Vec3::Y * h.height(), |from| from.lerp(at + Vec3::Y * 0.5, part) + Vec3::Y * 13.0 * part * (1.0 - part));
            let n = (at.x * 3.0 + at.z * 5.0) as i32 as u32 % 997;
            let spin = Quat::from_rotation_y(n as f32) * Quat::from_rotation_x(part * if pack.is_some() { 7.0 } else { 3.0 });
            match h.seed() {
                Some(whole) if matches!(whole.kind, PropKind::Orbit(_)) => split(out, spot, spin, 0.0, n),
                Some(_) => out.push(instance(BrokenColumn, spot, Quat::from_rotation_y(n as f32), Vec3::splat(0.95), Vec3::ONE.extend(1.0), PLAIN)),
                None => block(out, spot, spin, Vec3::new(1.0, 0.95, 1.5) * h.size * 1.15, n),
            }
        }
        _ => return false,
    }
    true
}

/// 달구질에 밀려 퍼지는 고리. 지나가는 자리의 판돌이 차례로 들썩인다. 판돌은 제자리에 있고 맞는 데는 두 금 사이다.
fn heave(out: &mut Vec<Instance>, h: &Hazard, at: Vec3, stage: &sim::arena::Stage, t: f32) {
    const ROW: f32 = 0.95;
    let reach = h.size + h.grow * sim::DT * t;
    for row in ((reach - 2.0) / ROW).max(0.0) as u32..=((reach + 1.0) / ROW) as u32 {
        let r = (row as f32 + 0.5) * ROW;
        let count = (r * TAU / 1.45).round().max(4.0);
        // 앞에서는 벌떡 서고 지나간 뒤에는 천천히 눕는다.
        let off = reach - r;
        let up = if off < 0.0 { 1.0 + off / 0.7 } else { 1.0 - (off - 0.4).max(0.0) / 1.1 };
        if up <= 0.0 {
            continue;
        }
        for k in 0..count as u32 {
            let n = row * 131 + k;
            let turn = Quat::from_rotation_y((k as f32 + row as f32 * 0.37) * TAU / count);
            let spot = at + turn * Vec3::X * r;
            if !stage.holds(spot, 0.3) {
                continue;
            }
            let lift = soft(up) * (0.75 + 0.5 * random(n));
            let pose = turn * Quat::from_rotation_y(FRAC_PI_2) * Quat::from_rotation_x((0.85 + 0.3 * random(n + 7)) * lift) * Quat::from_rotation_z(0.25 * (random(n + 3) - 0.5) * lift);
            let shape = [KeeFlag0, KeeFlag1, KeeFlag2][(n % 3) as usize];
            out.push(instance(shape, spot + Vec3::Y * 0.55 * lift, pose, Vec3::new(0.94, 0.9, 1.1), Vec3::splat(1.9).extend(1.0), PLAIN));
            if off.abs() < ROW / 2.0 && k % 2 == 0 {
                fx::puff(out, spot + Vec3::Y * 0.5, 1.2, hex(DUST), (n, (0.5 + off / ROW).clamp(0.0, 1.0) * 0.8));
            }
        }
    }
    let count = (reach * 2.6).clamp(14.0, 56.0) as u32;
    for i in 0..count {
        let on = |i: u32, r: f32| at + Quat::from_rotation_y(i as f32 * TAU / count as f32) * Vec3::X * r;
        if stage.holds(on(i, reach), 0.0) {
            // 갈라지는 두 금이 맞는 폭이다. 앞의 금이 더 밝다.
            limed(out, on(i, reach + RING_WIDTH) + Vec3::Y * 0.04, on(i + 1, reach + RING_WIDTH) + Vec3::Y * 0.04, 0.16, 1.0);
            limed(out, on(i, (reach - RING_WIDTH).max(0.0)) + Vec3::Y * 0.04, on(i + 1, (reach - RING_WIDTH).max(0.0)) + Vec3::Y * 0.04, 0.08, 0.5);
        }
    }
}

/// 먹줄. 바닥에 먹이 먼저 비치고, 무릎 높이로 팽팽히 당겨졌다가 퉁겨지며 먹가루가 터진다.
fn line(out: &mut Vec<Instance>, h: &Hazard, foot: Vec3, stage: &sim::arena::Stage, t: f32) {
    // 바닥의 끝에서 끝까지다. 물 위에는 못을 박지 못한다.
    let on: Vec<f32> = (0..=(h.reach * 2.0) as u32).map(|n| n as f32 / 2.0).filter(|&n| stage.holds(foot + h.way * n, 0.0)).collect();
    let Some((&from, &to)) = on.first().zip(on.last()) else { return };
    let (foot, way) = (foot + h.way * from, h.way * (to - from));
    let now = h.ticks as f32 + t;
    let near = (now / h.wait.max(1) as f32).min(1.0);
    inked(out, foot, foot + way * (near * 3.0).min(1.0), 0.06);
    if h.life < h.wait {
        // 치지 않는 줄. 곧 무언가 들이칠 자리다.
        hatched(out, foot, way, (way.length(), 0.5), near);
        return;
    }
    let live = h.ticks >= h.wait;
    hatched(out, foot, way, (way.length(), h.size), near);
    // 양 끝의 쇠못에 걸린 줄이 바닥에서 들린다.
    let high = Vec3::Y * (0.08 + 0.5 * soft((near - 0.45) / 0.4));
    let buzz = if live { 0.16 * ((now - h.wait as f32) * 2.4).sin() * (1.0 - (now - h.wait as f32) / 14.0).max(0.0) } else { 0.0 };
    let n = 6;
    let on = |i: u32| foot + high + way * i as f32 / n as f32 + Vec3::Y * buzz * (i as f32 / n as f32 * PI).sin();
    (0..n).for_each(|i| cord(out, CordRope, on(i), on(i + 1), 0.42));
    for end in [foot, foot + way] {
        out.push(instance(Cylinder, end + Vec3::Y * 0.3, Quat::IDENTITY, Vec3::new(0.11, 0.75, 0.11), hex(STEEL).extend(1.0), PLAIN));
    }
    if live {
        let p = ((now - h.wait as f32) / (h.life - h.wait).max(1) as f32).min(1.0);
        fx::beam(out, foot + high, foot + high + way, 0.10, fx::Style::Tint(hex(0xffd9a0)), 1.0 - 0.6 * p);
        for i in 0..(way.length() / 1.6) as u32 {
            let spot = foot + way.normalize_or(Vec3::X) * (i as f32 + random(i)) * 1.6 + Vec3::Y * (0.4 + 0.5 * p);
            fx::puff(out, spot, 0.9 + 0.7 * p, hex(0x2c2622), (i, p * 0.9));
        }
    }
}

/// 쐐기 박힌 돌. 벌어진 정도(0~1)만큼 두 쪽이 갈라선다. `at`은 가운데다.
fn split(out: &mut Vec<Instance>, at: Vec3, turn: Quat, open: f32, seed: u32) {
    for side in [-1.0, 1.0] {
        let lean = turn * Quat::from_rotation_z(-side * 0.16 * open);
        block(out, at + turn * Vec3::X * side * (0.43 + 0.14 * open), lean, Vec3::new(0.70, 1.55, 2.3), seed + (side > 0.0) as u32);
    }
    for k in [-1.0, 0.0, 1.0] {
        out.push(instance(Cone, at + turn * Vec3::new(0.0, 0.86 - 0.14 * open, 0.42 * k), turn * Quat::from_rotation_x(PI), Vec3::new(0.17, 0.5, 0.17), hex(STEEL).extend(1.0), PLAIN));
    }
}

/// 바닥에 남아 있는 것.
pub fn prop(out: &mut Vec<Instance>, p: &Prop, at: Vec3, floor: &Floor, time: f32) {
    let foot = at.with_y(floor.stage.ground());
    let end = (p.life.saturating_sub(p.ticks) as f32 / 20.0).min(1.0);
    match p.kind {
        PropKind::Orbit(_) if stake(p) && p.life <= 260 => {
            // 말뚝 머리에 맨 줄 끝의 추가 팽이처럼 돈다.
            let n = floor.props.iter().filter(|o| matches!(o.kind, PropKind::Orbit(_)) && o.flung.is_none()).position(|o| std::ptr::eq(o, p)).unwrap_or(0);
            let up = soft(p.ticks as f32 / 16.0) * end;
            let head = foot + Vec3::Y * 1.9 * up;
            timber(out, foot - Vec3::Y * 0.2, head, 0.9);
            let turn = floor.boss.as_ref().map_or(0.0, |b| whirled(b, n));
            let fast = soft((p.ticks as f32 - 14.0) / 30.0);
            for arm in [0.0, PI] {
                let way = Quat::from_rotation_y(turn + arm) * floor.stage.field(floor.stage.phase).map_or(Quat::IDENTITY, |f| Quat::from_rotation_y(f.turn)) * Vec3::X;
                let bob = head + way * 1.15 * fast - Vec3::Y * (1.1 - 0.75 * fast);
                cord(out, CordRope, head, bob, 0.5);
                out.push(instance(GlaWeight, bob, Quat::from_rotation_arc(Vec3::NEG_Y, (bob - head).normalize_or(Vec3::NEG_Y)), Vec3::splat(0.95), Vec3::ONE.extend(1.0), PLAIN));
                fx::sprite(out, bob, 1.2, (hex(WARN), 0.4 * fast), (0, 0.0, 0.0));
            }
        }
        PropKind::Orbit(_) => {
            let left = (MARBLE_BEAT - p.ticks % MARBLE_BEAT) as f32;
            let ripe = if p.flung.is_some() { 0.0 } else { 1.0 - (left / MARBLE_WARN as f32).min(1.0) };
            let n = (p.pos.x * 3.0) as i32 as u32 % 97;
            let turn = Quat::from_rotation_y(n as f32) * if p.flung.is_some() { Quat::from_rotation_x(time * 9.0) } else { Quat::IDENTITY };
            let shake = Vec3::new((time * 41.0).sin(), 0.0, (time * 37.0).cos()) * 0.03 * ripe;
            split(out, at + shake - Vec3::Y * 0.12, turn, 0.15 + 0.85 * ripe, n);
            if ripe > 0.0 {
                // 벌어지는 틈에서 돌가루가 샌다. 대각선 네 쪽으로 튄다.
                for k in 0..4 {
                    let q = (time * 1.4 + k as f32 / 4.0).fract();
                    let way = Quat::from_rotation_y((k as f32 + 0.5) * FRAC_PI_2) * Vec3::X;
                    fx::puff(out, at + way * (0.5 + 1.1 * q), 0.9 * ripe, hex(DUST), (k, q));
                }
                fx::sprite(out, at, 3.0, (hex(WARN), 0.4 * ripe), (0, 0.0, 0.0));
            }
        }
        PropKind::Pillar => {
            // 갱에서 떨어져 꽂힌 기둥 토막. 맞을수록 낮아진다.
            let tall = (0.5 + p.hp * 0.02).min(1.1) * end.max(0.05);
            out.push(instance(BrokenColumn, foot, Quat::from_rotation_y(p.pos.x), Vec3::new(1.0, tall, 1.0), Vec3::ONE.extend(1.0), PLAIN));
        }
        PropKind::Gear => {
            // 쐐기돌 여섯을 물려 세운 바퀴. 제 무게로 굴러간다.
            let (way, part) = (p.vel.normalize_or(Vec3::X), (p.ticks as f32 / sim::clock::REV as f32).min(1.0));
            let waits = sim::clock::waits(p);
            if waits {
                hatched(out, foot + Vec3::Y * 0.03, way, (sim::clock::TRACK * part, 0.82), part);
            }
            let roll = Quat::from_rotation_arc(Vec3::X, way) * Quat::from_rotation_z(-if waits { 0.15 * (time * 9.0).sin() } else { at.dot(way) / p.size });
            for k in 0..6 {
                let turn = roll * Quat::from_rotation_z(k as f32 * TAU / 6.0);
                block(out, at + turn * Vec3::Y * 0.60 * p.size, turn, Vec3::new(0.84, 0.72, 0.85) * p.size, k);
            }
            fx::puff(out, foot - way * 0.9 + Vec3::Y * 0.2, 1.0, hex(DUST), (3, (time * 2.0).fract()));
        }
        PropKind::Pinwheel => windlass(out, p, foot, time),
        PropKind::Mirror => peg(out, p, foot, time),
        _ => {}
    }
}

/// 멈춘 것에서 흔들리는 정도. 다시 돌기 전에 떤다.
fn loose(p: &Prop, time: f32) -> f32 {
    if (1..40).contains(&p.down) { (time * 30.0).sin() } else { 0.0 }
}

/// 각재로 짠 여덟모 바퀴. z축으로 돈다.
fn wheel(out: &mut Vec<Instance>, at: Vec3, turn: Quat, wide: f32) {
    let on = |k: u32| at + turn * Quat::from_rotation_z(k as f32 * TAU / 8.0) * Vec3::X * wide;
    for k in 0..8 {
        timber(out, on(k), on(k + 1), 0.55);
        if k < 4 {
            timber(out, on(k), on(k + 4), 0.38);
        }
    }
}

/// 덮개돌의 줄을 감는 도르래 틀. 돌다가, 멈추면 물림쇠가 떨어져 박힌다.
fn windlass(out: &mut Vec<Instance>, p: &Prop, foot: Vec3, time: f32) {
    let up = soft(p.ticks as f32 / 20.0);
    for side in [-0.75, 0.75] {
        for lean in [-0.6, 0.6] {
            timber(out, foot + Vec3::new(lean, -0.1, side), foot + Vec3::new(0.0, 2.3 * up, side), 0.75);
        }
    }
    let axle = foot + Vec3::Y * 1.75 * up;
    let spin = if p.down == 0 { time * 6.0 } else { 0.06 * loose(p, time) };
    timber(out, axle - Vec3::Z * 1.0, axle + Vec3::Z * 1.0, 0.7);
    for z in [-0.42, 0.42] {
        wheel(out, axle + Vec3::Z * z, Quat::from_rotation_z(-spin), 0.85 * up.max(0.05));
    }
    for k in 0..5 {
        let on = |i: u32| axle + Vec3::new((i as f32 * TAU / 6.0).cos() * 0.24, (i as f32 * TAU / 6.0).sin() * 0.24, 0.13 * (k as f32 - 2.0));
        (0..6).for_each(|i| cord(out, CordRope, on(i), on(i + 1), 0.9));
    }
    signal(out, p, axle);
}

/// 덮개돌이 흔들리지 않게 잡는 팽팽한 줄과 말뚝. 멈추면 줄이 처진다.
fn peg(out: &mut Vec<Instance>, p: &Prop, foot: Vec3, time: f32) {
    let up = soft(p.ticks as f32 / 20.0);
    let head = foot + Vec3::new(0.25 * loose(p, time) * 0.2, 2.2 * up, 0.0);
    timber(out, foot - Vec3::Y * 0.2, head, 1.5);
    timber(out, foot + Vec3::X * 1.2 - Vec3::Y * 0.1, head - Vec3::Y * 0.5, 0.8);
    for k in 0..4 {
        let y = Vec3::Y * (1.35 + 0.13 * k as f32) * up;
        let on = |i: u32| foot + y + Vec3::new((i as f32 * TAU / 6.0).cos(), 0.0, (i as f32 * TAU / 6.0).sin()) * 0.30;
        (0..6).for_each(|i| cord(out, CordRope, on(i), on(i + 1), 0.9));
    }
    signal(out, p, foot + Vec3::Y * 1.6 * up);
}

/// 아직 물려 있지 않은 것에는 작업등 빛이 돈다. 멈추면 꺼지고 돌가루가 샌다.
fn signal(out: &mut Vec<Instance>, p: &Prop, at: Vec3) {
    if p.down == 0 {
        fx::sprite(out, at, 4.0, (hex(crate::keep::EMBER), 0.5), (0, 0.0, 0.0));
        fx::flame(out, at + Vec3::Y * 1.0, 0.24, 1.0, p.pos.x as i32 as u32);
    } else {
        let q = (p.down % 50) as f32 / 50.0;
        fx::puff(out, at + Vec3::Y * (1.0 - q), 1.0, hex(DUST), (1, 1.0 - q));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::puppet::{Puppet, Troupe};
    use sim::castle::Place;

    #[test]
    fn he_stands_as_the_boss_of_the_keep() {
        let (troupe, mut puppet) = (Troupe::load(), Puppet::default());
        let mut b = Boss::new(Place::Keep, Vec3::Y * sim::keep::foot::STANCE, 1.0, 1.0);
        b.awake = true;
        for _ in 0..60 {
            puppet.tick(&troupe, Some(&b), (false, false));
        }
        let (mut out, mut bones) = (vec![], vec![]);
        puppet.draw(&troupe, &mut Stage { out: &mut out, bones: &mut bones }, &b, 1.0, 0.0);
        assert!(BODY.iter().all(|s| out.iter().any(|i| i.shape == *s as u32)));
        // 발목이 처음 모형만큼 땅에서 떨어져 있어, 뜨지도 묻히지도 않는다.
        let kit = &kit(Who::Greng).bones;
        let ankle = puppet.bones(&troupe).1[kit.find("FootR")].y + b.pos.y;
        assert!((ankle - 0.19).abs() < 0.03, "{ankle}");
        // 걷는 동안 곱자는 짚을 때 제 높이로 서고 옮길 때만 들린다.
        let rest = kit.place(&kit.rest())[kit.find("Square")].w_axis.y + SINK;
        let (mut low, mut high) = (f32::MAX, f32::MIN);
        for t in 0..180 {
            b.pos += b.facing * 0.05;
            puppet.tick(&troupe, Some(&b), (false, false));
            let square = puppet.bones(&troupe).1[kit.find("Square")];
            if t > 60 {
                (low, high) = (low.min(square.y - rest), high.max(square.y - rest));
            }
        }
        assert!(low > -0.08 && low < 0.08 && (0.12..0.3).contains(&high), "{rest} {low} {high}");
        // 두 사람이 들어서며 말하는 동안에도 깨기 전에는 엎드려 있고, 깨어 말을 걸 때 선다.
        let mut high = |awake: bool| {
            b.awake = awake;
            (0..60).for_each(|_| puppet.tick(&troupe, Some(&b), (true, false)));
            puppet.bones(&troupe).1[kit.find("Head")].y
        };
        let [low, tall] = [high(false), high(true)];
        assert!(low < tall - 0.4, "{low} {tall}");
        for (name, _) in STANCES {
            assert!(kit.place(stance(name)).iter().all(|m| m.w_axis.is_finite() && m.w_axis.truncate().length() < 6.0), "{name}");
        }
    }
}
