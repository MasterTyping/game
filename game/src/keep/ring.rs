//! 방2 "갈라진 고리"의 모습. 자리와 규칙은 `sim::keep::ring`, 모형은 `assets/scans/kee_ring.py`가 정한다.

use std::f32::consts::PI;

use glam::{Quat, Vec3, Vec4};
use sim::World;
use sim::keep::ring::{APART, BRIDGE, CASTLE, DOORS, EAVES, HALF, LOW, MEET, NICHE, PANE, PAVED, SEAT, SIDES, TOP, apron, at, guards, posts, run, seat, span};
use sim::keep::{AXIS, RING, beside, polar, spot, turn};
use sim::level::Switch;

use super::{arc_paved, brackets, paved};
use crate::devices::cord;
use crate::glass::{along, beam, boards, facing, props, rail};
use crate::hall::{Lamp, Mood};
use crate::models::{hex, instance, random};
use crate::render::{GLOW, Instance, POUR};
use crate::roof::gutter::mist;
use crate::roof::put;
use crate::shapes::Shape::{self, *};
use crate::sound::{IRON, Note, TAIKO, WIND, WOOD};

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[
    (RinLeaf, "RinLeaf"),
    (RinTread, "RinTread"),
    (RinFrame, "RinFrame"),
    (RinPost0, "RinPost0"),
    (RinPost1, "RinPost1"),
    (RinWinch0, "RinWinch0"),
    (RinWinch1, "RinWinch1"),
    (RinDrum, "RinDrum"),
    (RinPawl, "RinPawl"),
    (RinChain, "RinChain"),
    (RinNiche, "RinNiche"),
    (RinPier, "RinPier"),
    (RinSeat, "RinSeat"),
    (RinPane, "RinPane"),
    (RinBent, "RinBent"),
    (RinRoof, "RinRoof"),
    (RinSide0, "RinSide0"),
    (RinSide1, "RinSide1"),
    (RinHouse, "RinHouse"),
    (RinLights, "RinLights"),
];

/// 도개교의 기둥이 선 자리(돌쩌귀에서 잰 x와 길의 가운데에서 잰 z)와 도르래의 높이, 도르래가 기둥에서 길 쪽으로 나온 거리.
const POST: [f32; 4] = [-0.35, 3.75, 4.3, 0.33];
/// 널판에서 사슬을 건 고리.
const RING_AT: Vec3 = Vec3::new(4.4, 0.28, 2.8);
/// 감개의 가운데와 걸쇠의 못. 기둥에서 잰 x와 높이다.
const DRUM: [f32; 2] = [-0.86, 0.62];
const PAWL: [f32; 2] = [-0.48, 1.06];

/// 움직이지 않는 것.
pub fn decor(out: &mut Vec<Instance>) {
    let c = AXIS[RING];
    for side in [1.0, -1.0] {
        let road = run(side);
        paved(out, &road, HALF[0]);
        brackets(out, RING, &road, HALF[0], 4.2);
        rail(out, &beside(&road, side * (HALF[0] - 0.12)));
        // 도개교의 틀과 두 기둥. 벽 쪽 기둥에는 감개가 붙었고, 널판과 사슬과 걸쇠는 `scene`이 그린다.
        let (hinge, rot, _) = span(side);
        put(out, RinFrame, hinge, rot, Vec3::ONE);
        for (out_, shape) in [(side, if side > 0.0 { RinWinch0 } else { RinWinch1 }), (-side, if side > 0.0 { RinPost1 } else { RinPost0 })] {
            put(out, shape, hinge + rot * Vec3::new(POST[0], 0.0, POST[1] * out_), rot, Vec3::ONE);
        }
        for x in [-0.5, -2.2] {
            beam(out, hinge + rot * Vec3::new(x, -0.85, -4.0), hinge + rot * Vec3::new(x, -0.85, 4.0), 1.4);
        }
    }
    for (a, y) in [(DOORS[0], TOP), (DOORS[1], LOW)] {
        arc_paved(out, RING, [PAVED[0], PAVED[1] + 0.6], [a - APART, a + APART], y);
        let edge: Vec<Vec3> = (0..=6).map(|k| spot(RING, PAVED[0] + 0.3, a - APART + APART * k as f32 / 3.0, y)).collect();
        rail(out, &edge);
        brackets(out, RING, &edge.iter().map(|p| *p + (*p - c).with_y(0.0).normalize() * 3.0).collect::<Vec<_>>(), 3.0, 3.6);
    }
    // 가라앉는 길의 벽감과 걸상, 그리로 내민 돌바닥. 솟는 길에는 버팀벽과, 건너편의 걸상이 창으로 보이는 옛 안벽이 있다.
    let [sat, seen] = [-1.0, 1.0].map(|side| polar(RING, at(side, 0.5))[1]);
    let (low, high) = (at(-1.0, 0.5).y, at(1.0, 0.5).y);
    let (strips, half) = apron();
    strips.iter().for_each(|s| paved(out, &s.iter().map(|p| *p - Vec3::Y * 0.03).collect::<Vec<_>>(), half));
    guards().iter().for_each(|g| rail(out, g));
    arc_paved(out, RING, [NICHE, 32.1], [sat - 2.5, sat + 2.5], low - 0.03);
    put(out, RinNiche, seat(NICHE, 0.0), turn(sat), Vec3::ONE);
    put(out, RinSeat, seat(SEAT, 0.0), turn(sat), Vec3::ONE);
    put(out, RinPier, spot(RING, NICHE, seen, high), turn(seen), Vec3::ONE);
    put(out, RinPane, spot(RING, PANE[0], seen, high), turn(seen), Vec3::ONE);
    // 비 치는 다리: 널길과 기둥, 왼쪽은 창이 트였고 비가 들이치는 오른쪽은 널로 막았다.
    // 널은 아성의 벽에 난 문지방에서 시작한다.
    let sill = BRIDGE.iter().position(|p| polar(RING, *p)[0] > PAVED[1]).expect("다리는 벽 밖으로 나간다");
    boards(out, &BRIDGE[sill..], HALF[1]);
    // 굽이의 바깥에서 벌어지는 널 틈은 밑에 깐 널이 막는다.
    boards(out, &BRIDGE[sill..].iter().map(|p| *p - Vec3::Y * 0.07).collect::<Vec<_>>(), HALF[1] - 0.05);
    props(out, &BRIDGE[12..], HALF[1], 5.0, 2.0);
    let [left, right] = posts();
    for (n, (a, b)) in left.into_iter().zip(right).enumerate() {
        let (at, dir) = (a.midpoint(b), (b - a).normalize().cross(Vec3::NEG_Y));
        put(out, RinBent, at, facing(dir), Vec3::ONE);
        put(out, RinRoof, at + Vec3::Y * 0.03 * (n % 2) as f32, facing(if n % 3 == 1 { -dir } else { dir }), Vec3::ONE);
    }
    for side in [1.0, -1.0] {
        for (n, (at, dir)) in along(&beside(&BRIDGE[EAVES..], side * 2.02), 2.9).into_iter().enumerate() {
            put(out, if side > 0.0 || n % 3 == 2 { RinSide0 } else { RinSide1 }, at, facing(dir * side), Vec3::ONE);
        }
        rail(out, &beside(&BRIDGE[8..=EAVES], side * (HALF[1] - 0.12)));
    }
}

/// 눕는 도개교와 발판과 사슬, 벽을 따라 두 다리를 잇는 줄, 지붕 밖에 내리는 비.
pub fn scene(out: &mut Vec<Instance>, world: &World, _: f32, t: f32) {
    let Some(floor) = world.level.floor.as_ref() else { return };
    let works = &floor.fort.ring;
    let down = world.level.group_on(MEET, world.tick);
    let age = if down { works.loosed.map_or(999.0, |l| (world.tick - l) as f32 + t) } else { 0.0 };
    for (side, set) in SIDES.into_iter().zip(works.leaves) {
        let (hinge, rot, _) = span(side);
        let (_, tilt) = floor.sets[set].place(t, (hinge, rot));
        put(out, RinLeaf, hinge, tilt, Vec3::ONE);
        put(out, RinTread, hinge + Vec3::Y * (0.05 + 0.06 * (1.0 - (age / 6.0).min(1.0))), rot, Vec3::ONE);
        let pulley = |to: f32| hinge + rot * Vec3::new(POST[0], POST[2] + 0.2, to * (POST[1] - POST[3]));
        let ring = |to: f32| hinge + tilt * (RING_AT * Vec3::new(1.0, 1.0, to));
        // 벽 쪽 사슬은 감개에서 풀려 나오고, 갱 쪽 사슬은 늘어져 있다가 팽팽해져 다리를 받는다.
        let long = pulley(side).distance(ring(side));
        cord(out, RinChain, pulley(side), ring(side), 1.0);
        let post = hinge + rot * Vec3::new(POST[0], 0.0, side * POST[1]);
        let hub = post + rot * Vec3::new(DRUM[0], DRUM[1], -side * 0.30);
        cord(out, RinChain, pulley(side), hub + rot * Vec3::new(0.12, 0.17, 0.0), 1.0);
        let wound = if side > 0.0 { Quat::from_rotation_y(PI) } else { Quat::IDENTITY };
        put(out, RinDrum, hub, rot * Quat::from_rotation_z(-long / 0.2) * wound, Vec3::ONE);
        put(out, RinPawl, post + rot * Vec3::new(PAWL[0], PAWL[1], 0.0), rot * Quat::from_rotation_z(-0.9 * (age / 5.0).min(1.0)), Vec3::ONE);
        let (from, to) = (pulley(-side), ring(-side));
        let slack = (0.375 * (6.2f32.powi(2) - from.distance_squared(to)).max(0.0)).sqrt();
        hang(out, RinChain, from, to, slack.min(2.9), 1.0);
    }
    // 두 감개의 걸쇠를 잇는 줄. 벽의 쇠고리를 따라 문 위로 건너간다. 어느 쪽을 밟아도 줄이 당겨져 둘이 함께 빠진다.
    let hooks: Vec<Vec3> = [-1.0, 1.0].into_iter().flat_map(|s: f32| {
        let (hinge, rot, _) = span(-s);
        let post = hinge + rot * Vec3::new(POST[0], 4.5, -s * (POST[1] + 0.3));
        let near = [post, spot(RING, 32.7, DOORS[1] + s * 13.0, LOW + 5.6), spot(RING, 32.7, DOORS[1] + s * 7.5, LOW + 6.3)];
        if s < 0.0 { near.into_iter().collect::<Vec<_>>() } else { near.into_iter().rev().collect() }
    }).collect();
    let pull = if down { (-age / 14.0).exp() } else { 0.0 };
    for (n, pair) in hooks.windows(2).enumerate() {
        hang(out, CordRope, pair[0], pair[1], 0.30 + 0.25 * f32::from(u8::from(down)) * (1.0 - pull) - 0.30 * pull * ((n % 2) as f32 * 0.5 + 0.5), 1.6);
    }
    for p in &hooks[1..hooks.len() - 1] {
        let wall = *p + (*p - AXIS[RING]).with_y(0.0).normalize() * 1.6;
        beam(out, wall + Vec3::Y * 0.12, *p + Vec3::Y * 0.06 - (wall - *p).normalize() * 0.12, 0.45);
    }
    // 아성 안에는 비가 들지 않는다. 다리에 나선 눈에만, 지붕 너머의 먼 두 겹이 보인다.
    if world.players.iter().flatten().all(|p| p.pos.x > BRIDGE[EAVES].x) {
        for (n, radius) in [34.0, 15.0].into_iter().enumerate() {
            out.push(Instance { form: POUR, ..instance(Ball, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(7000.0), Vec4::new(radius, n as f32, 0.0, 0.5), GLOW) });
        }
    }
}

/// 두 점 사이에 `sag`만큼 늘어진 줄이나 사슬.
fn hang(out: &mut Vec<Instance>, shape: Shape, from: Vec3, to: Vec3, sag: f32, thick: f32) {
    const PARTS: usize = 8;
    let at = |k: usize| {
        let q = k as f32 / PARTS as f32;
        from.lerp(to, q) - Vec3::Y * sag * 4.0 * q * (1.0 - q)
    };
    (0..PARTS).for_each(|k| cord(out, shape, at(k), at(k + 1), thick));
}

/// 스위치 `s`에 딸린 이 방의 그림. `age`는 켜진 뒤의 틱이고 꺼져 있으면 없다.
pub fn gear(_: &mut Vec<Instance>, _: &World, _: &Switch, _: Option<f32>, _: f32) {}

/// 이 방의 장치가 바꾸는 빛. 매 프레임 불리고, 방의 날씨에서 처음 값이 온다.
pub fn mood(world: &World, _: f32, mood: &mut Mood, _: &mut Vec<Lamp>) {
    // 지붕 있는 다리에 나서면 비 오는 하늘빛이 옆에서 든다.
    if world.players.iter().flatten().any(|p| p.pos.x > BRIDGE[EAVES].x) {
        mood.low *= 1.5;
        mood.high *= 1.5;
    }
}

/// 방의 구역 밖에 보이는 것. `decor`와 달리 방의 자리에서 잘리지 않는다. 아성의 벽과 갱과 밧줄은 `keep::surround`가 이미 그린다.
pub fn beyond(out: &mut Vec<Instance>) {
    // 길에서 갱 속을 굽어보면 안벽의 밑이 보인다. 고인 물까지 쌓아 내린다.
    for n in 0..16 {
        put(out, KeeLining, AXIS[RING] + Vec3::Y * [3.0, -7.0][n / 8], turn(45.0 * n as f32 + 22.5), Vec3::ONE);
    }
    // 다리가 닿는 별채. 다음 방의 문이 그 문간 속에 선다.
    let (at, inward) = sim::keep::ring::out();
    put(out, RinHouse, at - inward * 0.9, facing(inward), Vec3::ONE);
    // 골짜기 건너에서 되돌아본 성. 위의 세 층에만 불이 켜져 있다.
    let way = Quat::from_rotation_y(0.2);
    for (x, s) in [(0.0, 3.2), (-20.0, 2.5), (20.0, 2.6)] {
        put(out, VilCastleCrag, CASTLE.with_y(-4.0) + way * Vec3::new(x * 0.3, 0.0, x), Quat::from_rotation_y(x), Vec3::new(s, 1.45, s));
    }
    for shape in [CastleSouth, CastleNorth, CastleNave] {
        put(out, shape, CASTLE, way, Vec3::splat(2.7));
    }
    out.push(instance(RinLights, CASTLE, way, Vec3::splat(2.7), (hex(0xffa048) * 1.25).extend(1.0), GLOW));
}

/// `Event::Cue(8 * 2 + n)`의 소리.
pub const SOUNDS: [super::Sound; 8] = [
    // 발판이 내려앉고 걸쇠가 빠져 감개가 풀린다.
    (0.55, &[Note::new(&WOOD, 0.0, 0.3, 120.0, 84.0, 0.7), Note::new(&IRON, 0.07, 0.2, 410.0, 360.0, 0.6), Note::new(&IRON, 0.22, 0.1, 620.0, 600.0, 0.3), Note::new(&IRON, 0.34, 0.1, 640.0, 610.0, 0.3), Note::new(&IRON, 0.45, 0.1, 660.0, 620.0, 0.3), Note::new(&IRON, 0.55, 0.1, 680.0, 630.0, 0.3), Note::new(&IRON, 0.64, 0.1, 700.0, 640.0, 0.3), Note::new(&WOOD, 0.3, 0.6, 76.0, 58.0, 0.5)]),
    // 널판이 돌에 닿고 사슬이 철렁한다.
    (0.65, &[Note::new(&TAIKO, 0.0, 0.9, 62.0, 38.0, 0.8), Note::new(&WOOD, 0.01, 0.4, 140.0, 90.0, 0.7), Note::new(&IRON, 0.05, 0.2, 480.0, 430.0, 0.3), Note::new(&IRON, 0.16, 0.2, 520.0, 460.0, 0.2), Note::new(&WIND, 0.02, 0.6, 500.0, 220.0, 0.3)]),
    // 지붕의 너와를 두드리는 비. 앞의 것이 잦아들 때 다음 것이 든다.
    (0.22, &[Note::new(&WIND, 0.0, 1.0, 2100.0, 2300.0, 0.5), Note::new(&WOOD, 0.13, 0.1, 900.0, 820.0, 0.16), Note::new(&WOOD, 0.41, 0.1, 1050.0, 960.0, 0.12), Note::new(&WOOD, 0.66, 0.1, 860.0, 800.0, 0.15)]),
    super::QUIET,
    super::QUIET,
    super::QUIET,
    super::QUIET,
    super::QUIET,
];

/// `Event::Cue(8 * 2 + n)`이 난 자리에 피는 빛. `n`은 0에서 7까지다.
pub fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    // 발판의 틈과 널판의 끝에서 이는 묵은 석회 먼지
    if n < 2 && age < 60.0 {
        for k in 0..if n == 0 { 6 } else { 16 } {
            let luck = |n: u32| random(seed + k * 7 + n);
            let (a, r) = (2.0 * PI * luck(0), 1.2 + 1.8 * luck(1) + age * 0.02);
            mist(out, at + Vec3::new(a.cos() * r, 0.15 + age * 0.008 * luck(2), a.sin() * r), 1.5, 0.3, (seed + k, age / 60.0));
        }
    }
}

/// 사람이 디디는 이 방의 모형. 발밑에 그림이 있는지 재는 시험이 읽는다.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[];

/// 길이 지나지만 `decor`에 발판이 없는 자리. 일부러 끊은 데와 `scene`이 그리는 움직이는 발판이다.
#[cfg(test)]
pub fn bare(p: Vec3) -> bool {
    // 누운 도개교
    SIDES.iter().any(|&side| {
        let (hinge, rot, long) = span(side);
        (-0.3..long + 0.3).contains(&(rot.inverse() * (p - hinge)).x) && p.distance(hinge) < long + 1.0
    })
}
