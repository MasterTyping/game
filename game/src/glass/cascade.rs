//! 방3 "계단 폭포"의 모습. 자리와 규칙은 `sim::glass::cascade`, 모형은 `assets/scans/gla_cascade.py`가 정한다.
//!
//! 산에서 온 물이 홈통을 타고 물탑에 모이고, 물탑의 두 물문이 바깥으로 뻗은 홈통에 쏟는다. 삭은 홈통이 그 물을 길 위로 흘려 두 폭포가 된다.

use glam::{Quat, Vec3, Vec4};
use sim::World;
use sim::crystal::light::{self, Ice};
use sim::level::{Switch, SwitchKind};
use sim::glass::cascade::{BARS, CREST, HALF, HIGH, LATTICES, LOCKS, LOW, MIRRORS, ROADS, SHEET, SHUTTER, TOP, TOWER, TROUGHS, TUB, WALL, WALLED, beam as chord, cue as calls, eye, mirror, porch, shutter, source, stubs, tub};
use sim::glass::{AXIS, CASCADE, beside, spot, turn};
use sim::spell::BASIN;

use super::{WATER, bay, beam, boards, facing, heap, pillar, pool, props, rail, stream};
use crate::crystal::light::MOONLIGHT;
use crate::hall::{Lamp, Mood};
use crate::models::{hex, instance, random};
use crate::render::{GLOW, Instance, LUCENT, PLAIN, RUNNING};
use crate::roof::{gutter, put};
use crate::shapes::Shape::{self, *};
use crate::sound::{BLOOP, IRON, Note, TAIKO, TORRENT, WIND, WOOD};
use crate::{devices, fx};

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[
    (CasTrough, "CasTrough"),
    (CasPier, "CasPier"),
    (CasMouth, "CasMouth"),
    (CasSluice, "CasSluice"),
    (CasStub, "CasStub"),
    (CasTub, "CasTub"),
    (CasShutter, "CasShutter"),
    (CasFrame, "CasFrame"),
    (CasPlinth, "CasPlinth"),
    (CasCrown0, "CasCrown0"),
    (CasCrown1, "CasCrown1"),
    (CasHouse, "CasHouse"),
    (CasPanes, "CasPanes"),
    (CasRim, "CasRim"),
    (CasHood, "CasHood"),
];

/// 물탑 밑의 고인 물과 그 반지름.
const GROUND: f32 = -4.0;
const BASE: f32 = 29.0;
/// 산에서 물을 끌어오는 홈통의 각과 밑면의 높이, 이어 놓은 한 채의 길이.
const FEED: [f32; 2] = [468.0, 14.9];
const REACH: f32 = 13.2;
/// 문의 집의 가운데 각.
const HOUSE: f32 = 502.0;

/// 물탑의 각 `a`에서 안쪽으로부터 `r`, 높이 `y`.
fn at(r: f32, a: f32, y: f32) -> Vec3 {
    spot(CASCADE, r, a, y)
}

/// 물탑에 붙는 모형. 각 0에 지은 것을 그 각으로 돌린다.
fn round(out: &mut Vec<Instance>, shape: Shape, a: f32, y: f32) {
    put(out, shape, AXIS[CASCADE] + Vec3::Y * y, turn(a), Vec3::ONE);
}

/// 움직이지 않는 것.
pub fn decor(out: &mut Vec<Instance>) {
    let axis = AXIS[CASCADE];
    pillar(out, axis + Vec3::Y * TOWER[1], TOWER[0], TOWER[1] - GROUND);
    for k in 0..8 {
        // 거울이 선 데는 성하다.
        round(out, if [1, 2, 4].contains(&k) { CasCrown1 } else { CasCrown0 }, 45.0 * k as f32 + 11.0, TOWER[1]);
    }
    for road in ROADS.iter() {
        boards(out, road, HALF);
        props(out, road, HALF, 4.5, GROUND);
        rail(out, &beside(road, 0.12 - HALF));
    }
    boards(out, &porch(), HALF);
    // 급히 굽은 데의 바깥쪽에서 널이 부챗살로 벌어진 틈을 한 겹 밑의 널이 메운다.
    let bend: Vec<Vec3> = beside(&[&porch()[..1], &ROADS[0][..26]].concat(), 1.5).into_iter().map(|p| p - Vec3::Y * 0.05).collect();
    boards(out, &bend, 0.95);
    props(out, &porch(), HALF, 2.0, GROUND);
    for [a, y] in TROUGHS {
        round(out, CasTrough, a, y);
        round(out, CasPier, a, y);
        round(out, CasMouth, a, y + 0.1);
    }
    feed(out, 0);
    for (top, rot) in stubs() {
        put(out, CasStub, top, rot, Vec3::ONE);
    }
    // 폭포 둘을 두른 허물어진 벽
    for k in 0..15 {
        let a = WALLED[0] + 5.625 + 11.25 * k as f32;
        bay(out, [2, 1, 0, 2, 1, 2, 0, 1, 2, 0, 1, 2, 2, 0, 2][k], at(WALL, a, CREST - 11.0), turn(a) * Vec3::X, 1.0);
    }
    for (n, a) in [281.0, 351.0, 418.0].into_iter().enumerate() {
        heap(out, n, at(17.9, a, if n == 1 { 3.95 } else { GROUND - 0.4 }), turn(a * 3.0));
    }
    // 첫 창살과 그 옆의 격자. 탑과 바깥벽 사이를 다 막는다.
    put(out, GlaLintel, at(16.0, BARS[0], LOW + HIGH[0]), turn(BARS[0]), Vec3::ONE);
    for by in [-2.15, 2.15] {
        // 들보의 두 기둥이 모자란 만큼 잇는다.
        beam(out, at(16.0 + by, BARS[0], LOW - 0.4), at(16.0 + by, BARS[0], LOW + 1.7), 1.15);
    }
    for [r0, r1] in LATTICES {
        let count = ((r1 - r0) / 1.6).round();
        for k in 0..count as u32 {
            let r = r0 + (r1 - r0) * (k as f32 + 0.5) / count;
            put(out, GlaGrille, at(r, BARS[0], LOW), turn(BARS[0]), Vec3::new((r1 - r0) / count / 1.6, 1.0, 1.0));
        }
        beam(out, at(r0, BARS[0], LOW - 0.25), at(r1, BARS[0], LOW - 0.25), 1.0);
        beam(out, at(r0, BARS[0], LOW + HIGH[2] - 0.1), at(r1, BARS[0], LOW + HIGH[2] - 0.1), 0.9);
        // 격자를 받친 까치발
        let (wall, tip) = if r0 < 12.0 { (r0, r1 - 0.6) } else { (r1, r0 + 0.6) };
        beam(out, at(wall, BARS[0], LOW - 3.2), at(tip, BARS[0], LOW - 0.4), 0.9);
    }
    // 나가는 문을 품은 집
    pillar(out, at(16.0, HOUSE, TOP - 2.4), 3.4, TOP - 2.4 - GROUND);
    put(out, CasHouse, at(16.0, HOUSE, TOP), turn(HOUSE), Vec3::ONE);
    // 거울 밑의 돌림판과, 하늘의 달빛을 받아 내려보내는 두 거울
    for n in 0..4 {
        put(out, CasPlinth, mirror(n), turn(MIRRORS[n]), Vec3::ONE);
    }
    let moon = Vec3::new(0.52, 0.56, -0.64).normalize();
    for n in 0..2 {
        let from = source(n);
        let normal = (moon + (mirror(2 * n) + Vec3::Y * 0.6 - from).normalize()).normalize();
        let flat = facing(normal);
        put(out, GlaStand, from, flat, Vec3::ONE);
        let rot = flat * Quat::from_rotation_x(-normal.y.asin());
        put(out, GlaMirror, from, rot, Vec3::splat(1.3));
        super::glass(out, GlaSilver, from, rot, Vec3::splat(1.3), 1.0, 1.0);
        fx::sprite(out, from + normal * 0.2, 2.2, (MOONLIGHT, 0.8), (1, 0.0, 0.0));
    }
    // 첫 빛추를 물탑에 붙든 까치발
    let lock = eye(0);
    for y in [-1.5, 0.5] {
        for by in [-1.8, 1.8] {
            beam(out, at(8.8, 314.0 + by, lock.y + y - 0.4), at(9.75, 314.0 + by, lock.y + y), 0.5);
        }
    }
    beam(out, at(9.9, 311.4, lock.y - 1.75), at(9.9, 316.6, lock.y - 1.75), 0.8);
    let (foot, rot) = shutter();
    put(out, CasFrame, foot, armed(rot), Vec3::ONE);
    pool(out, axis + Vec3::Y * GROUND, BASE + 0.6);
    for k in 0..12 {
        round(out, CasRim, 30.0 * k as f32, GROUND);
    }
}

/// 산에서 물탑까지 물을 끌어오는 홈통의 `k`번째 채.
fn feed(out: &mut Vec<Instance>, k: u32) {
    let [a, y] = FEED;
    let by = AXIS[CASCADE] + turn(a) * Vec3::X * (REACH * k as f32 - 0.2) + Vec3::Y * (y + 0.25 * k as f32);
    put(out, CasTrough, by, turn(a), Vec3::ONE);
    // 둑 밖의 다릿발은 더 깊은 땅까지 내려간다.
    put(out, CasPier, by, turn(a), if k == 0 { Vec3::new(1.0, 1.25, 1.0) } else { Vec3::new(1.0, 1.62, 1.0) });
    let ends = [22.0, 8.7].map(|r| by + turn(a) * Vec3::X * r + Vec3::Y * 0.62);
    stream(out, ends, 3.0, 0.0, 0.0, 0.6);
}

/// 물통이 +x에 달리게 한 널문의 돌림.
fn armed(rot: Quat) -> Quat {
    if (rot * Vec3::X).dot(turn(MIRRORS[2]) * Vec3::X) > 0.0 { rot } else { rot * Quat::from_rotation_y(std::f32::consts::PI) }
}

/// 눈앞의 물은 걷힌다. 폭포를 지나는 화면이 하얗게 막히지 않는다.
fn clear(world: &World, p: Vec3, wide: f32) -> f32 {
    eyes(world).map(|(eye, _)| (((eye - p).with_y(0.0).length() - wide) / 3.5).clamp(0.0, 1.0)).fold(1.0, f32::min)
}

/// 함께하는 사람마다의 눈과 그 사람의 자리.
fn eyes(world: &World) -> impl Iterator<Item = (Vec3, Vec3)> {
    world.players.iter().zip(&world.cameras).filter_map(|(p, c)| Some((c.pose().eye, p.as_ref()?.pos)))
}

/// `n`번 폭포에서 `z`에 드리운 물막이 남는 정도. 눈이 물막에 다가서면 그 앞의 것이 통째로 걷혀, 물속의 눈도 건너편을 본다. 등 뒤의 것은 짝에게 보이게 남는다.
fn veil(world: &World, n: usize, z: f32) -> f32 {
    let back = turn(TROUGHS[n][0]).inverse();
    eyes(world).map(|(eye, body)| (back * (eye - AXIS[CASCADE]), back * (body - AXIS[CASCADE]))).filter(|(eye, _)| (5.0..SHEET[1] + 3.0).contains(&eye.x)).map(|(eye, body)| {
        let ahead = (z - eye.z) * (body.z - eye.z).signum();
        (if ahead > 0.0 { (ahead - 2.6) / 3.0 } else { -ahead - 0.6 }).clamp(0.0, 1.0)
    }).fold(1.0, f32::min)
}

/// `n`번 폭포의 물. `ebb`만큼 위에서부터 마르고, 언 빛 위에서는 얼음 지붕을 타고 갈라진다.
fn falls(out: &mut Vec<Instance>, world: &World, n: usize, ebb: f32, ice: Option<&Ice>, time: f32) {
    let [a, y] = TROUGHS[n];
    let rot = turn(a);
    let on = |r: f32, y: f32, z: f32| AXIS[CASCADE] + rot * Vec3::new(r, 0.0, z) + Vec3::Y * y;
    let level = AXIS[CASCADE].y + GROUND;
    stream(out, [on(SHEET[0], y + 0.62 - 0.45 * ebb, 0.0), on(SHEET[1], y + 0.58 - 0.45 * ebb, 0.0)], 3.0, 0.0, 0.0, 1.0 - ebb);
    if ebb >= 1.0 {
        return;
    }
    let middle = chord(n, a, 0.0);
    let cross = (middle - AXIS[CASCADE]).with_y(0.0).length();
    let cuts = [9.3, 11.2, cross - 1.8, cross - 0.7, cross + 0.7, cross + 1.8, 19.2, 21.8];
    let veils = [-1.0, 1.0].map(|side| veil(world, n, side * 2.1));
    // 마르는 물은 위가 먼저 끊겨 그 끝이 떨어져 내린다.
    let top = y + 0.72 - (y + 0.72 - level) * ((ebb - 0.25) / 0.75).max(0.0).powi(2);
    for (k, pair) in cuts.windows(2).enumerate() {
        let (r, wide) = ((pair[0] + pair[1]) / 2.0, pair[1] - pair[0] + 0.25);
        // 얼음 지붕에 떨어지는 물은 둥근 등마루에서 끝난다.
        let crest = 1.0 - ((r - cross) / 2.0).powi(2);
        let foot = if crest > 0.0 && ice.is_some() { middle.y + 4.25 * crest.powf(0.4) - 0.1 } else { level };
        for side in [-1.0, 1.0] {
            let seed = k as u32 * 7 + n as u32 * 31 + u32::from(side > 0.0) * 3;
            // 끊긴 물의 끝은 자락마다 어긋난다.
            let top = top - 2.6 * random(seed + 5) * (ebb * std::f32::consts::PI).sin();
            // 다 떨어져 가는 자락은 옅어지며 사라진다.
            let thin = ((top - foot) / 4.0).clamp(0.0, 1.0) * (1.0 - 0.55 * ebb) * veils[usize::from(side > 0.0)] * (0.86 + 0.14 * random(seed));
            for (layer, (off, share)) in [(1.86, 0.62), (2.12, 0.46), (2.42, 0.26)].into_iter().enumerate() {
                let z = side * (off + 0.10 * random(seed + layer as u32));
                gutter::fall(out, on(r, top - 0.05 * layer as f32, z), rot * Vec3::Z * side, [wide * (1.0 - 0.10 * layer as f32), top - foot], layer as f32 * 37.0 + 11.0 * random(seed), share * thin);
            }
        }
        // 부서진 물보라. 못과, 물이 스치는 단의 높이에서 인다.
        for m in 0..5u32 {
            let seed = 900 + n as u32 * 100 + k as u32 * 10 + m;
            let part = (time * (0.35 + 0.2 * random(seed)) + random(seed + 1)).fract();
            let z = (random(seed + 3) - 0.5) * 6.4;
            let at = on(pair[0] + (pair[1] - pair[0]) * random(seed + 2), GROUND + 0.4 + 2.6 * part, z);
            gutter::mist(out, at, 3.2, 0.34 * (1.0 - ebb) * clear(world, at, 1.0) * veils[usize::from(z > 0.0)], (seed, part));
        }
    }
    if let Some(ice) = ice {
        // 갈라진 물이 얼음 지붕의 두 어깨로 흘러내린다.
        for side in [-1.0, 1.0] {
            for end in [-1.0, 1.0] {
                let r = cross + end * 2.0;
                gutter::fall(out, on(r, middle.y + 3.4, side * 1.9), rot * Vec3::X * end, [1.6, middle.y + 3.4 - level], 19.0, 0.5 * veils[usize::from(side > 0.0)]);
            }
        }
        let grown = ((world.tick.saturating_sub(ice.born)) as f32 / 24.0).clamp(0.05, 1.0);
        let way = (ice.to - ice.from).with_y(0.0).normalize();
        // 뒤따르는 눈이 지붕에 들 때는 지붕도 비쳐, 내려설 단이 보인다.
        let near = eyes(world).map(|(eye, _)| ((eye - middle).with_y(0.0).length() - 4.0) / 5.0).fold(1.0, f32::min).max(0.12);
        out.push(Instance { form: LUCENT, ..instance(CasHood, middle, Quat::from_rotation_y((-way.z).atan2(way.x)), Vec3::new(1.0, grown, 1.0), Vec4::new(0.40, 0.56, 0.64, 0.62 * near), PLAIN) });
    }
    // 물에 젖어 드러난 둘레의 물결
    for m in 0..4u32 {
        let p = (time * 0.5 + m as f32 / 4.0).fract();
        fx::sprite(out, on(cross + (random(m + 40) - 0.5) * 8.0, GROUND + 0.15, (random(m + 50) - 0.5) * 5.0), 2.0 + 3.0 * p, (hex(0x9cc4d8), 0.16 * (1.0 - p) * (1.0 - ebb)), (0, 0.0, 0.0));
    }
}

/// 매 프레임 그리는 장치.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, _: f32) {
    let floor = world.level.floor.as_ref().expect("층 안이다");
    let ebb = floor.glass.cascade.ebb;
    let lamps = light::of(world, CASCADE).1;
    for n in 0..2 {
        falls(out, world, n, if n == 0 { ebb } else { 0.0 }, lamps[2 * n].ice.as_ref(), time);
    }
    // 물문의 널. 첫 것은 핀이 빠지면 제 무게로 내려앉으며 창살의 사슬을 당긴다.
    let fell = (ebb * 6.0).min(1.0).powi(2);
    let lift = [2.0 * (1.0 - fell), 2.0];
    for (n, [a, y]) in TROUGHS.into_iter().enumerate() {
        let foot = at(9.75, a, y + 0.1 + lift[n]);
        put(out, CasSluice, foot, turn(a), Vec3::ONE);
        for z in [-0.6, 0.6] {
            devices::cord(out, CordChain, foot + turn(a) * Vec3::new(0.0, 1.66, z), at(9.75, a, y + 3.45) + turn(a) * Vec3::Z * z, 0.8);
        }
    }
    for g in &world.level.gates {
        let b = &world.level.blocks[g.block];
        let foot = b.center - Vec3::Y * b.half.y;
        if LOCKS.contains(&g.group) {
            put(out, GlaGrate, foot, b.rot, Vec3::new(b.half.x / 2.2, b.half.y / 2.5, 1.0));
        } else if g.group == TUB {
            put(out, CasShutter, foot, b.rot, Vec3::ONE);
            let over = shutter().0 + Vec3::Y * 3.12;
            devices::cord(out, CordRope, b.center + Vec3::Y * (SHUTTER.y + 0.08), over, 0.8);
            devices::cord(out, CordRope, over, tub().with_y(over.y), 0.8);
        }
    }
    // 창살에서 물탑의 도르래를 돌아 물문의 널까지 이어진 사슬
    let grate = at(16.0, BARS[0], LOW + HIGH[0] + 4.1);
    let around = [at(16.0, BARS[0], LOW + HIGH[0]), grate, at(9.5, 334.0, 13.6), at(9.5, 322.0, 14.0), at(9.5, 310.0, 14.2), at(9.95, 296.0, TROUGHS[0][1] + 3.5)];
    for pair in around.windows(2) {
        devices::cord(out, CordChain, pair[0], pair[1], 0.8);
    }
    for (n, p) in around[2..5].iter().enumerate() {
        beam(out, at(8.8, [334.0, 322.0, 310.0][n], p.y + 0.12), *p + (*p - AXIS[CASCADE]).with_y(0.0).normalize() * 0.15 + Vec3::Y * 0.12, 0.5);
    }
    // 문의 집에 켜진 창. 뒤의 것은 어귀에서 보인다.
    let half = Quat::from_rotation_y(std::f32::consts::PI);
    for (y, face) in [(5.6, turn(HOUSE)), (5.6, turn(HOUSE) * half), (1.4, turn(HOUSE) * half)] {
        let foot = at(16.0, HOUSE, TOP) + face * Vec3::Z * 3.16 + Vec3::Y * y;
        out.push(instance(CasPanes, foot, face, Vec3::ONE, Vec3::splat(1.5).extend(1.0), GLOW));
        fx::sprite(out, foot + Vec3::Y * 0.6 + face * Vec3::Z * 0.3, 4.6, (hex(0xffa850), 0.35 + 0.03 * (time * 2.3).sin()), (0, 0.0, 0.0));
    }
    drips(out, world, time);
}

/// 마른 물길. 홈통과 다리에서 물방울이 듣는다.
fn drips(out: &mut Vec<Instance>, world: &World, time: f32) {
    if world.level.floor.as_ref().is_none_or(|f| f.glass.cascade.ebb < 0.8) {
        return;
    }
    let [a, y] = TROUGHS[0];
    for k in 0..9u32 {
        let p = (time * 0.55 + random(k + 70)).fract();
        let foot = at(10.0 + 11.0 * random(k + 71), a, y - 0.4) + turn(a) * Vec3::Z * (random(k + 72) - 0.5) * 3.4;
        fx::sprite(out, foot - Vec3::Y * 14.0 * p * p, 0.22, (Vec3::ONE, 1.6 * (1.0 - p)), (5, random(k), 0.0));
    }
}

/// 스위치 `s`에 딸린 이 방의 그림. 쐐기(`Target`)와 물통(`Basin`)은 통째로 여기서 그린다. `age`는 켜진 뒤의 틱이고 꺼져 있으면 없다. `wheel`은 빛추에서만 오는, 사슬이 나가는 도르래의 자리다.
pub fn gear(out: &mut Vec<Instance>, world: &World, s: &Switch, _: Option<f32>, wheel: Option<Vec3>, _: f32) {
    if s.kind == SwitchKind::Basin {
        let sunk = world.level.gates.iter().find(|g| g.group == TUB).map_or(0.0, |g| g.t);
        let at = s.pos - Vec3::Y * sim::glass::cascade::LIFT * sunk;
        put(out, CasTub, at, Quat::IDENTITY, Vec3::ONE);
        devices::cord(out, CordRope, at + Vec3::Y * 1.04, s.pos.with_y(shutter().0.y + 3.12), 0.8);
        let full = if sunk > 0.0 { 1.0 } else { s.fill as f32 / BASIN as f32 };
        if full > 0.02 {
            out.push(Instance { form: RUNNING, ..instance(Cylinder, at + Vec3::Y * (-0.38 + 0.76 * full), Quat::IDENTITY, Vec3::new(0.84 + 0.1 * full, 0.02, 0.84 + 0.1 * full), hex(WATER).extend(1.0), GLOW) });
        }
        return;
    }
    let Some(wheel) = wheel else { return };
    // 추는 물문의 핀을 뽑거나, 처마 밑의 도르래를 돌아 나가는 창살을 든다.
    let road = if s.group == LOCKS[0] {
        vec![wheel, at(9.95, 303.0, 12.2), at(9.95, 295.6, TROUGHS[0][1] + 1.9)]
    } else if s.group != LOCKS[1] {
        // 다른 방의 빛추
        return;
    } else {
        let top = at(16.0, BARS[1], TOP + HIGH[1] + 0.2);
        vec![wheel, wheel.with_y(top.y + 0.2), top + Vec3::Y * 0.2, top - Vec3::Y * 0.2]
    };
    for pair in road.windows(2) {
        devices::cord(out, CordChain, pair[0], pair[1], 0.8);
    }
    if s.group == LOCKS[0] {
        beam(out, at(8.8, 303.0, 12.3), at(10.1, 303.0, 12.3), 0.5);
    }
}

/// 이 방의 장치가 바꾸는 빛. 매 프레임 불리고, 방의 날씨에서 처음 값이 온다.
pub fn mood(_: &World, t: f32, _: &mut Mood, glows: &mut Vec<Lamp>) {
    // 문의 집에서 새어 나오는 불빛. 길의 끝이 어디인지 처음부터 보인다.
    glows.push(Lamp { at: at(16.0, 489.5, TOP + 5.6), radius: 13.0, color: hex(0xff9a44) * (5.0 + 0.2 * (t * 2.0).sin()), seed: 3.0 });
    // 물이 되비추는 달빛
    for [a, _] in TROUGHS {
        glows.push(Lamp { at: at(17.5, a, 5.0), radius: 14.0, color: MOONLIGHT * 3.0, seed: 0.0 });
    }
}

/// 방 밖에 보이는 것. `decor`와 달리 방의 자리에서 잘리지 않는다.
pub fn beyond(out: &mut Vec<Instance>) {
    (1..6).for_each(|k| feed(out, k));
}

/// `Event::Cue(8 * (방 + 1) + n)`의 소리: 쓸린 몸, 내려앉은 물문, 가라앉은 물통, 멎은 물, 거리마다의 물소리 넷.
pub const SOUNDS: [super::Sound; 8] = [
    (0.5, &[Note::new(&WIND, 0.0, 0.5, 1500.0, 380.0, 0.8), Note::new(&BLOOP, 0.05, 0.25, 320.0, 130.0, 0.5)]),
    // 핀이 튀고, 널이 홈을 긁고 내려와 문턱을 친다.
    (0.65, &[Note::new(&IRON, 0.0, 0.12, 1100.0, 800.0, 0.5), Note::new(&WOOD, 0.10, 0.3, 160.0, 120.0, 0.4), Note::new(&TAIKO, 0.48, 0.7, 70.0, 42.0, 0.9), Note::new(&WOOD, 0.48, 0.25, 190.0, 140.0, 0.6), Note::new(&WIND, 0.5, 1.9, 900.0, 160.0, 0.6)]),
    (0.5, &[Note::new(&WOOD, 0.0, 0.2, 230.0, 170.0, 0.6), Note::new(&BLOOP, 0.05, 0.3, 240.0, 110.0, 0.5), Note::new(&WOOD, 0.35, 0.2, 260.0, 210.0, 0.5)]),
    (0.4, &[Note::new(&BLOOP, 0.0, 0.15, 620.0, 380.0, 0.4), Note::new(&BLOOP, 0.35, 0.15, 740.0, 430.0, 0.3), Note::new(&BLOOP, 0.9, 0.15, 560.0, 350.0, 0.25)]),
    // 쏟아지는 물. 멀수록 작고 낮다.
    (0.55, &[Note::new(&TORRENT, 0.0, 1.2, 2600.0, 2500.0, 1.0)]),
    (0.42, &[Note::new(&TORRENT, 0.0, 1.2, 1900.0, 1850.0, 1.0)]),
    (0.26, &[Note::new(&TORRENT, 0.0, 1.2, 1150.0, 1100.0, 1.0)]),
    (0.2, &[Note::new(&TORRENT, 0.0, 1.2, 700.0, 680.0, 1.0)]),
];

/// `Event::Cue(8 * (방 + 1) + n)`이 난 자리에 피는 빛. `n`은 0에서 7까지다.
pub fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    let (count, size, long) = match n + 32 {
        calls::SPLASH => (6, 1.8, 26.0),
        calls::SHUT => (9, 2.6, 44.0),
        calls::TUB => (5, 1.1, 24.0),
        _ => return,
    };
    let part = age / long;
    if part < 1.0 {
        for k in 0..count {
            let way = Quat::from_rotation_y(std::f32::consts::TAU * random(seed + k)) * Vec3::X;
            gutter::mist(out, at + way * size * part + Vec3::Y * (1.2 * part - 1.6 * part * part), size, 0.6, (seed + k, part));
        }
    }
}

/// 사람이 디디는 이 방의 모형. 발밑에 그림이 있는지 재는 시험이 읽는다.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[CasStub];

/// 길이 지나지만 `decor`에 발판이 없는 자리. 일부러 끊은 데와 `scene`이 그리는 움직이는 발판이다.
#[cfg(test)]
pub fn bare(p: Vec3) -> bool {
    let a = (sim::glass::polar(CASCADE, p)[1] + 160.0).rem_euclid(360.0) + 200.0;
    sim::glass::cascade::GAPS.iter().any(|[from, to, _]| (*from..*to).contains(&a))
}
