//! 엉겅퀴밭: 가시덤불에서 솟은 폐허의 섬들과 둑길, 갓털이 핀 자리와 떠 있는 씨앗과 잔. 모형은 `assets/dressing/thistle.py`가 굽고, 자리는 모두 `sim::garden::maze`의 수에서 잰다.

use glam::{Mat3, Quat, Vec2, Vec3};
use sim::World;
use sim::garden::maze::{ARMS, BED, CUPS, DEEP, DRAFTS, GATES, ISLES, LINES, POSTS, WALLS, WAYS, ends, rider, sweep};
use sim::level::{Level, SwitchKind};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::SPANS;
use super::meadow::{candles, stands};
use crate::forms::tinted;
use crate::fx;
use crate::hud::COLORS;
use crate::models::{Rig, hex, instance, random};
use crate::render::{GLOW, Instance, PILLAR, PLAIN, STONE};
use crate::shapes::Shape::{self, *};
use crate::theatre::{self, PROUD, stone};

/// 섬의 촛대. x와 z이고 높이는 제 섬의 것이다. 문과 다툴 자리와 카메라 앞을 비킨다.
const STANDS: [(usize, [f32; 2]); 13] = [
    (0, [2.2, 8.0]), (0, [10.0, 19.6]), (1, [32.0, -14.6]), (1, [36.0, -26.4]), (1, [52.4, -26.0]), (2, [54.4, 25.0]), (2, [67.4, 7.6]),
    (3, [86.0, -9.4]), (3, [89.0, -26.4]), (4, [111.2, 7.6]), (4, [132.8, 8.4]), (5, [150.0, -7.6]), (5, [156.6, -8.0]),
];
/// 갓털의 흰빛과, 씨앗이 갈 길을 알리는 옅은 빛.
const DOWN: u32 = 0xfff2d4;
/// 매달린 사람의 가운데에서 씨앗을 쥔 손까지.
const GRIP: f32 = 1.35;

fn flat([x, z]: [f32; 2]) -> Vec3 {
    Vec3::new(x, 0.0, z)
}

/// +x가 두 점을 따라가는 방향.
fn along(a: Vec3, b: Vec3) -> Quat {
    let way = (b - a).normalize();
    let side = way.cross(Vec3::Y).normalize();
    Quat::from_mat3(&Mat3::from_cols(way, side.cross(way), side))
}

/// `p`에서 섬과 둑길과 씨앗이 날 길까지의 가장 가까운 거리.
fn room(p: Vec2) -> f32 {
    let isles = ISLES.iter().map(|([x, z], [w, d], _)| ((p - Vec2::new(*x, *z)).abs() - Vec2::new(*w, *d)).max_element());
    let near = |a: Vec2, b: Vec2| p.distance(a + (b - a) * ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0));
    let ways = WAYS.iter().flat_map(|w| w.windows(2)).map(|w| near(Vec2::new(w[0].x, w[0].z), Vec2::new(w[1].x, w[1].z)) - 1.7);
    let lines = LINES.iter().flat_map(|l| l.windows(2)).map(|w| near(w[0], w[1]));
    isles.chain(ways).chain(lines).fold(f32::MAX, f32::min)
}

/// `at`은 방의 서쪽 끝 x다.
pub fn decor(out: &mut Vec<Instance>, level: &Level, at: f32) {
    let west = Vec3::X * at;
    let still = Quat::IDENTITY;
    for (n, ([x, z], _, y)) in ISLES.into_iter().enumerate() {
        let shape = [ThistleIsle0, ThistleIsle1, ThistleIsle2, ThistleIsle3, ThistleIsle4, ThistleIsle5][n];
        stone(out, shape, west + Vec3::new(x, y + PROUD, z), still, Vec3::ONE);
    }
    // 가시덤불. 섬에 다 덮이는 자락은 심지 않는다.
    let [north, south] = DEEP;
    for n in 0..22 * 8 {
        let p = Vec2::new((n % 22) as f32 * 8.0 + 1.0, north + 4.0 + (n / 22) as f32 * (south - north) / 8.0);
        let hidden = ISLES.iter().any(|([x, z], [w, d], _)| ((p - Vec2::new(*x, *z)).abs() - Vec2::new(*w, *d)).max_element() < -4.0);
        if !hidden {
            let shape = [BriarBedA, BriarBedB][(n % 2) as usize];
            out.push(instance(shape, west + Vec3::new(p.x, BED, p.y), Quat::from_rotation_y(FRAC_PI_2 * (random(n + 60) * 4.0).floor()), Vec3::new(1.0, 0.8 + 0.5 * random(n + 90), 1.0), Vec3::splat(1.7).extend(1.0), PLAIN));
        }
    }
    for n in 0..60 {
        let p = Vec2::new(4.0 + random(n + 700) * 162.0, north + 3.0 + random(n + 800) * (south - north - 5.0));
        // 남쪽의 큰 것은 카메라 앞에 선다.
        if room(p) > 3.4 && p.y < 24.0 {
            let shape = [GiantThistleA, GiantThistleB, GiantThistleC][n as usize % 3];
            out.push(instance(shape, west + Vec3::new(p.x, BED, p.y), Quat::from_rotation_y(random(n + 900) * TAU), Vec3::splat(0.75 + 0.35 * random(n + 950)), Vec3::splat(1.5).extend(1.0), PLAIN));
        }
    }

    // 폐허의 벽. 토막을 길이에 맞춰 조금씩 늘인다.
    let mut ends_of: Vec<(Vec3, f32)> = vec![];
    for (n, [x, z, u, w], high) in WALLS {
        let y = ISLES[n].2;
        let (a, b) = (Vec3::new(x, y, z), Vec3::new(u, y, w));
        let (long, turn) = (a.distance(b), along(a, b));
        let piece = if high > 3.0 { 4.0 } else { 2.0 };
        let count = (long / piece).round().max(1.0);
        for k in 0..count as u32 {
            let seed = (x * 3.0 + z * 7.0) as i32 as u32 ^ (k * 5);
            let shape = match high {
                h if h > 3.0 => RuinWindow,
                h if h > 2.0 => [RuinWallA, RuinWallB, RuinWallC][(random(seed) * 3.0) as usize % 3],
                _ => [RuinLowA, RuinLowB][(random(seed) * 2.0) as usize % 2],
            };
            let spin = if random(seed + 9) < 0.5 { PI } else { 0.0 };
            stone(out, shape, west + a.lerp(b, (k as f32 + 0.5) / count), turn * Quat::from_rotation_y(spin), Vec3::new(long / count / piece, 1.0, 1.0));
        }
        for p in [a, b] {
            match ends_of.iter_mut().find(|e| e.0.distance(p) < 0.7) {
                Some(e) => e.1 = e.1.max(high),
                None => ends_of.push((p, high)),
            }
        }
    }
    let mut doors = vec![];
    for (n, _, [x, z, u, w]) in GATES {
        let (a, b) = (Vec3::new(x, ISLES[n].2, z), Vec3::new(u, ISLES[n].2, w));
        // 카메라는 남쪽 위에 있어, 문틀이 문 너머의 사람을 덜 가리게 낮춘다.
        stone(out, ThistleGateway, west + a.midpoint(b), along(a, b), Vec3::new(1.0, 0.8, 1.0));
        doors.extend([a, b]);
    }
    for (p, high) in ends_of.into_iter().filter(|e| doors.iter().all(|d| d.distance(e.0) > 1.3)) {
        stone(out, RuinStub, west + p, Quat::from_rotation_y(p.x), Vec3::new(1.0, (high + 0.35) / 2.8, 1.0));
    }

    for (n, way) in WAYS.into_iter().enumerate() {
        for (m, w) in way.windows(2).enumerate() {
            let (long, turn) = (w[0].distance(w[1]), along(w[0], w[1]));
            let count = (long / 3.0).ceil();
            for k in 0..count as u32 {
                let p = w[0].lerp(w[1], (k as f32 + 0.5) / count);
                stone(out, [ThistleWayA, ThistleWayB][(k as usize + m) % 2], west + p + Vec3::Y * PROUD, turn, Vec3::new((long / count + 0.12) / 3.0, 1.0, 1.0));
                if k % 2 == 0 && ISLES.iter().all(|([x, z], [w, d], _)| ((Vec2::new(p.x - x, p.z - z)).abs() - Vec2::new(*w, *d)).max_element() > 0.9) {
                    let level = Quat::from_rotation_y(-(w[1].z - w[0].z).atan2(w[1].x - w[0].x));
                    stone(out, ThistlePier, west + p, level, Vec3::new(1.0, (p.y - BED) / 7.0 + 0.02, 1.0));
                }
            }
            // 꺾이는 곳의 틈을 메우는 둥근 돌
            if m > 0 {
                stone(out, WindRing, west + w[0] + Vec3::Y * 0.03, Quat::from_rotation_y(n as f32), Vec3::new(0.8, 1.0, 0.8));
            }
        }
        let [tee, cup] = ends(n);
        // 큰 엉겅퀴가 씨앗이 떠날 길을 막지 않게 등진다.
        let line = LINES[n][1] - LINES[n][0];
        stone(out, ThistlePod, west + tee + Vec3::Y * PROUD, Quat::from_rotation_y(-line.y.atan2(line.x)), Vec3::ONE);
        stone(out, ThistleCup, west + cup + Vec3::Y * PROUD, still, Vec3::ONE);
    }
    for (n, p) in POSTS.into_iter().enumerate() {
        stone(out, RuinColumn, west + flat(p) + Vec3::Y * BED, Quat::from_rotation_y(n as f32 * 1.3), Vec3::ONE);
    }
    stone(out, SweepPost, west + flat(ARMS.0) + Vec3::Y * BED, still, Vec3::ONE);
    for p in DRAFTS {
        stone(out, WellHead, west + flat(p) + Vec3::Y * (BED + 0.1), still, Vec3::new(1.6, 0.8, 1.6));
    }

    stands(out, at, &STANDS.map(|(n, [x, z])| [x, ISLES[n].2, z]));
    // 낮은 벽의 머릿돌에 올린 촛불이 둑길의 어귀를 알린다.
    for (n, way) in WAYS.into_iter().enumerate() {
        for (k, w) in way.iter().enumerate().skip(1).take(way.len() - 2) {
            let next = way[k + 1] - *w;
            let side = next.cross(Vec3::Y).normalize() * if k % 2 == 0 { 1.5 } else { -1.5 };
            candles(out, west + *w + side + Vec3::Y * 0.06, (n * 5 + k) as f32);
        }
    }
    // 높이 건 화로를 받치는 돌 선반
    let mut rig = Rig { material: STONE, ..Rig::new(out, Vec3::ZERO, still) };
    for s in level.switches.iter().filter(|s| s.kind == SwitchKind::Brazier && s.pos.y > 2.0 && super::maze(s.pos.x)) {
        let foot = s.pos - Vec3::Y;
        rig.turned(Box, foot - Vec3::Y * 0.15, still, Vec3::new(1.32, 0.3, 1.3), Vec3::ONE);
        let low = ISLES[2].2;
        rig.turned(Box, foot.with_y((low + foot.y - 0.3) / 2.0), still, Vec3::new(0.4, foot.y - 0.3 - low, 0.4), Vec3::ONE);
    }
    // 반쪽 열쇠가 뜬 자리
    stone(out, WindRing, west + Vec3::new(156.0, 0.05, 0.0), still, Vec3::splat(1.3));
}

fn seed(out: &mut Vec<Instance>, hand: Vec3, turn: Quat, size: f32, tint: Vec3) {
    out.push(instance(ThistleSeed, hand, turn, Vec3::splat(size), Vec3::splat(1.6).extend(1.0), PLAIN));
    // 갓털은 어두운 덤불 위에서도 누구의 것인지 보이게 제 빛을 낸다.
    out.push(instance(ThistleFluff, hand + turn * Vec3::Y * 1.35 * size, turn, Vec3::splat(size), tint.extend(1.0), GLOW));
}

/// 뜬 씨앗과 매달린 사람, 지금 날 길을 따라 흐르는 갓털, 도는 팔, 잔의 빛.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let Some(floor) = &world.level.floor else { return };
    let west = Vec3::X * SPANS[3][0];
    let on = |group: usize| world.level.group_on(group, world.tick);
    let (glow, still) = (hex(DOWN), Quat::IDENTITY);
    // 규칙과 같은 틱에서 재어, 보이는 팔이 곧 맞는 팔이다.
    let arm = sweep(world.tick as f32 - 1.0 + t);
    let hub = west + flat(ARMS.0) + Vec3::Y * 6.0;
    for side in [1.0, -1.0] {
        iron(out, SweepArm, hub, Quat::from_rotation_y(-(arm.y * side).atan2(arm.x * side)));
    }
    // 앞으로 풀 홀 하나만 빛난다. 색은 씨앗이 될 사람의 것이다.
    let next = (0..4).find(|&n| !on(CUPS[n]));
    for n in 0..4 {
        let [tee, cup] = ends(n).map(|p| p + west);
        let done = on(CUPS[n]);
        let bowl = cup + Vec3::Y * 1.5;
        if done {
            fx::sprite(out, bowl + Vec3::Y * 0.4, 3.4, (hex(0xffd98a), 0.7), (0, 0.0, 0.0));
            fx::floor(out, cup + Vec3::Y * 1.62, 2.3, (hex(0xffd98a), 0.9), (3, 0.0));
            continue;
        }
        if next != Some(n) {
            continue;
        }
        let own = if world.solo() { hex(COLORS[world.players[0].is_none() as usize]) } else { hex(COLORS[rider(n)]) };
        let flying = floor.garden.seeds.iter().any(|s| s.is_some_and(|s| s.hole == n));
        if !flying {
            let bob = (time * 1.4).sin() * 0.12;
            seed(out, tee + Vec3::Y * (1.5 + bob), Quat::from_rotation_y(time * 0.5) * Quat::from_rotation_z(0.08), 0.85, glow.lerp(own, 0.4));
            fx::floor(out, tee + Vec3::Y * 0.22, 3.4, (own, 0.9), (3, 0.0));
            fx::sprite(out, tee + Vec3::Y * 2.4, 3.6, (own, 0.35), (0, 0.0, 0.0));
        }
        // 잔은 멀리서도 보이게 빛기둥이 오른다.
        fx::floor(out, cup + Vec3::Y * 1.62, 2.6, (own, 0.8 + 0.2 * (time * 3.0).sin()), (3, 0.0));
        fx::sprite(out, bowl + Vec3::Y * 1.2, 3.0, (own, 0.5), (0, 0.0, 0.0));
        fx::light(out, Cylinder, bowl + Vec3::Y * 4.0, still, Vec3::new(1.9, 8.0, 1.9), (own, 0.4), (PILLAR, tinted(2, 0, 0.0)));
        // 씨앗이 날 길: 자리에서 잔까지 이어 흐르는 갓털
        let line = LINES[n];
        let long: f32 = line.windows(2).map(|w| w[0].distance(w[1])).sum();
        let place = |far: f32| {
            let mut left = far;
            for w in line.windows(2) {
                let part = w[0].distance(w[1]);
                if left <= part {
                    let p = w[0].lerp(w[1], left / part);
                    let s = far / long;
                    return west + Vec3::new(p.x, tee.y + 1.6 + (cup.y + 0.6 - tee.y) * s + 2.6 * (s * PI).sin(), p.y);
                }
                left -= part;
            }
            cup + Vec3::Y * 2.2
        };
        let count = (long / 1.6) as u32;
        for k in 0..count {
            let far = (k as f32 * 1.6 + time * 2.2) % long;
            let spot = place(far) + Vec3::new(0.0, (time * 1.7 + k as f32).sin() * 0.1, 0.0);
            let way = (place((far + 0.6).min(long)) - place((far - 0.6).max(0.0))).normalize_or(Vec3::X);
            let fade = (far.min(long - far) / 2.0).min(1.0);
            let spin = Quat::from_axis_angle(way, time + k as f32) * Quat::from_rotation_arc(Vec3::Y, way);
            out.push(instance(ThistleFluff, spot, spin, Vec3::splat(0.17 * fade), (glow.lerp(own, 0.25) * 0.9).extend(1.0), GLOW));
            fx::trail(out, spot, way, (0.22, 1.3), (own, 0.8 * fade), k * 7);
        }
    }
    for (i, p) in world.players.iter().enumerate().filter_map(|(i, p)| Some((i, p.as_ref()?))) {
        let Some(own) = floor.garden.seeds[i] else { continue };
        let at = p.prev_pos.lerp(p.pos, t);
        let color = hex(COLORS[i]);
        // 가는 쪽으로 기운다.
        let lean = Quat::from_rotation_z(-own.vel.x * 0.035) * Quat::from_rotation_x(own.vel.z * 0.035);
        seed(out, at + Vec3::Y * GRIP, lean * Quat::from_rotation_y(time * 0.6), 1.0, glow.lerp(color, 0.4));
        // 높이를 가늠할 그림자 자리의 고리. 가시밭 위에서도 보인다.
        let ground = world.level.ground_below(at).map_or(BED + 1.0, |g| (at.y - g.dist).max(BED + 1.0));
        fx::floor(out, at.with_y(ground + 0.2), 2.2, (color, 0.85), (3, 0.0));
        let fast = own.vel.length();
        if fast > 2.5 {
            fx::trail(out, at - own.vel / fast * 0.6, own.vel, (0.5, (fast * 0.4).min(3.4)), (color, 0.7), i as u32 * 31);
        }
    }
    theatre::winds(out, world, floor, Some(3), time, t);
}

fn iron(out: &mut Vec<Instance>, shape: Shape, at: Vec3, turn: Quat) {
    out.push(instance(shape, at, turn, Vec3::ONE, Vec3::splat(1.8).extend(1.0), PLAIN));
}
