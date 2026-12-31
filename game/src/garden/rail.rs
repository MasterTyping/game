//! 나무의 쇠 활주로와 풀밭의 별씨 다툼의 모습. 자리와 때는 `sim::garden::rail`과 `sim::garden::scramble`이 정한다.

use std::f32::consts::{PI, TAU};

use glam::{Mat3, Quat, Vec3};
use sim::garden::rail::{COURSE, PLATFORM, Snag};
use sim::garden::scramble::POST;
use sim::garden::works::Stand;
use sim::level::Level;
use sim::{RADIUS, World};

use crate::fx;
use crate::hud::COLORS;
use crate::models::{hex, instance, random};
use crate::render::{GLOW, Instance, PLAIN};
use crate::shapes::Shape::{self, *};

/// 레일 한 토막의 길이. 곧은 데서는 길게, 굽이에서는 꺾인 자국이 보이지 않게 짧게 자른다.
const PIECE: [f32; 2] = [1.2, 2.8];
const BEND: f32 = 0.07;
const GOLD: u32 = 0xffc860;
/// 등대의 불빛. 활주로는 바람의 빛, 다툼은 금빛이다.
const LAMPS: [(Vec3, u32); 2] = [(Vec3::new(PLATFORM.0.x + 1.6, PLATFORM.0.y, 5.8), 0x7fd8e8), (Vec3::new(POST.0.x - 2.8, 0.0, POST.0.z - 1.2), GOLD)];

fn put(out: &mut Vec<Instance>, shape: Shape, at: Vec3, turn: Quat, size: Vec3) {
    out.push(instance(shape, at, turn, size, Vec3::splat(1.7).extend(1.0), PLAIN));
}

/// 앞이 `way`이고 옆이 수평인 방향.
fn along(way: Vec3) -> Quat {
    let side = way.cross(Vec3::Y).normalize();
    Quat::from_mat3(&Mat3::from_cols(side, side.cross(way), -way))
}

fn upright(far: f32) -> Quat {
    along(COURSE.way(far).with_y(0.0).normalize())
}

pub fn decor(out: &mut Vec<Instance>, level: &Level) {
    for lane in 0..3 {
        let side = lane as f32 - 1.0;
        let mut gaps: Vec<[f32; 2]> = COURSE.snags.iter().filter(|s| s.1[lane]).filter_map(|s| if let Snag::Gap(long) = s.2 { Some([s.0, s.0 + long]) } else { None }).collect();
        gaps.push([COURSE.length(); 2]);
        let mut from = 0.0;
        for [end, next] in gaps {
            put(out, RailTorn, COURSE.at(end, side), along(COURSE.way(end)), Vec3::ONE);
            put(out, RailTorn, COURSE.at(from, side), along(-COURSE.way(from)), Vec3::ONE);
            while from < end {
                let mut long = PIECE[1];
                while long > PIECE[0] && COURSE.way(from).angle_between(COURSE.way((from + long).min(end))) > BEND {
                    long -= 0.2;
                }
                let to = if end - from < long + 0.6 { end } else { from + long };
                let (a, b) = (COURSE.at(from, side), COURSE.at(to, side));
                put(out, RailSpan, a, along((b - a).normalize()), Vec3::new(1.0, 1.0, a.distance(b)));
                from = to;
            }
            from = next;
        }
    }
    // 가로보. 땅이 가까우면 납작하게 눌러 앉히고, 허공에서는 기둥이 안개까지 내려간다.
    for far in (0..(COURSE.length() / 8.0) as u32).map(|n| n as f32 * 8.0 + 3.0).filter(|far| !(0..3).all(|lane| COURSE.broken(*far, lane))) {
        let (top, turn) = (COURSE.at(far, 0.0), upright(far));
        let high = level.ground_below(top).map_or(f32::MAX, |g| g.dist);
        put(out, RailYoke, top, turn, Vec3::new(1.0, (high / 2.75).min(1.0), 1.0));
        let left = high - 2.75;
        // 나무에 선 사람의 길이나 밑의 레일에는 기둥을 세우지 않는다.
        let legs = u32::from((0.4..6.0).contains(&left));
        for n in 0..legs {
            put(out, RailLeg, top - Vec3::Y * (2.75 + n as f32 * 6.0), turn, Vec3::ONE.with_y((left / 6.0).min(1.0)));
        }
    }
    for (n, (far, lanes, snag)) in COURSE.snags.iter().enumerate() {
        match snag {
            Snag::Beam => put(out, RailBeam, COURSE.at(*far, 0.0), upright(*far), Vec3::ONE),
            Snag::Thorn => for lane in (0..3).filter(|l| lanes[*l]) {
                for k in 0..3 {
                    let spot = COURSE.at(far + k as f32 * 0.6 - 0.6, lane as f32 - 1.0) - Vec3::Y * 0.35;
                    put(out, ThornClump, spot, Quat::from_rotation_y(random((n * 9 + lane * 3 + k) as u32) * TAU), Vec3::new(0.62, 1.15, 0.62));
                }
            },
            _ => {}
        }
    }
    for far in COURSE.bells {
        for side in [-1.0, 1.0] {
            put(out, RailGallows, bell(far, side), upright(far) * Quat::from_rotation_y(if side > 0.0 { 0.0 } else { PI }), Vec3::ONE);
        }
    }
    for (foot, _) in LAMPS {
        put(out, RailBeacon, foot, Quat::IDENTITY, Vec3::ONE);
    }
}

/// 종을 매단 자리
fn bell(far: f32, side: f32) -> Vec3 {
    COURSE.at(far, side) + COURSE.right(far) * side * 1.15 + Vec3::Y * 2.3
}

pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let trip = world.trip();
    for (far, _, _) in COURSE.snags.iter().filter(|s| s.2 == Snag::Grille) {
        for side in 0..2 {
            let lift = trip.map_or(0.0, |t| t.lift[COURSE.grille(*far)][side]);
            put(out, RailGrille, COURSE.at(*far, side as f32 * 2.0 - 1.0) + Vec3::Y * 3.4 * lift, upright(*far), Vec3::ONE);
        }
    }
    for (n, far) in COURSE.bells.into_iter().enumerate() {
        for side in 0..2 {
            // 건너편을 여는 종이라, 울린 뒤에는 그쪽이 열린 만큼 잦아든다.
            let (rung, lift) = trip.map_or((false, 0.0), |t| (t.open[n][1 - side], t.lift[n][1 - side]));
            let sway = if rung { (time * 13.0).sin() * 0.6 * (1.0 - lift) } else { 0.0 };
            let spot = bell(far, side as f32 * 2.0 - 1.0);
            put(out, SongBell, spot, upright(far) * Quat::from_rotation_x(sway), Vec3::ONE);
            if !rung {
                fx::sprite(out, spot - Vec3::Y * 0.4, 2.6, (hex(GOLD), 0.7 + 0.2 * (time * 5.0).sin()), (0, 0.0, 0.0));
            }
        }
    }
    for (foot, color) in LAMPS {
        fx::flame(out, foot + Vec3::Y * 1.6, 0.9, 1.0, 5);
        fx::sprite(out, foot + Vec3::Y * 1.95, 2.8, (hex(color), 0.8), (0, 0.0, 0.0));
    }
    for (stand, (mid, wide)) in [(Stand::Rail, PLATFORM), (Stand::Duel, POST)] {
        if trip.is_none() && world.bout().is_none() {
            let near = (0..2).any(|i| world.stand_by(i) == Some(stand));
            fx::floor(out, mid + Vec3::Y * 0.09, wide * 1.7, (hex(LAMPS[stand as usize].1), if near { 1.0 } else { 0.45 + 0.1 * (time * 2.0).sin() }), (3, 0.0));
        }
    }
    grinding(out, world, time, t);
    let Some(bout) = world.bout() else { return };
    for (n, star) in bout.stars.iter().enumerate() {
        let (color, size) = if star.gold { (hex(GOLD), 0.42) } else { (hex(0xbfe4ff), 0.27) };
        let spot = star.pos + Vec3::Y * 0.12 * (time * 3.0 + n as f32).sin();
        // 사라지기 전에 깜박인다.
        let strength = if star.age > 330 && star.age / 8 % 2 == 0 { 0.35 } else { 1.0 };
        out.push(instance(ThistleFluff, spot, Quat::from_rotation_y(time * 1.4 + n as f32), Vec3::splat(size), (color * strength).extend(1.0), GLOW));
        fx::sprite(out, spot, size * 6.0, (color, strength), (0, 0.0, 0.0));
        fx::floor(out, spot.with_y(star.rest - 0.7), if star.gold { 2.4 } else { 1.5 }, (color, 0.7 * strength), (3, 0.0));
    }
    if let Some(wisp) = &bout.wisp {
        // 도깨비불은 빈자리의 색으로 탄다.
        let color = hex(COLORS[usize::from(world.players[1].is_none())]);
        let (spot, vel) = (wisp.prev.lerp(wisp.pos, t), wisp.pos - wisp.prev);
        let strength = if wisp.stun > 0 { 0.5 } else { 1.0 };
        fx::missile(out, fx::Style::Tint(color), spot, vel + Vec3::NEG_Y * 0.02, 0.75, (3, 0.0));
        fx::sprite(out, spot, 2.6, (color, strength), (0, 0.0, 0.0));
        let ground = world.level.ground_below(spot).map_or(0.0, |g| spot.y - g.dist);
        fx::floor(out, spot.with_y(ground + 0.09), 1.6, (color, 0.8), (3, 0.0));
    }
}

/// 레일을 긁는 발밑에서 뒤로 튀는 불티.
pub fn grinding(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    for p in world.players.iter().flatten().filter(|p| p.grind.is_some_and(|g| g.on)) {
        let (foot, back) = (p.prev_pos.lerp(p.pos, t) - Vec3::Y * RADIUS, -p.vel.normalize_or(Vec3::Z));
        fx::sprite(out, foot, 0.9, (hex(0xffb060), 0.8), (0, 0.0, 0.0));
        for k in 0..7 {
            let life = (time * 3.4 + k as f32 / 7.0).fract();
            let side = Vec3::new(random(k * 3) - 0.5, 0.35 + random(k * 3 + 1) * 0.8, random(k * 3 + 2) - 0.5);
            let way = back * 3.6 + side * 1.6 - Vec3::Y * life * 1.4;
            fx::trail(out, foot + way * life, way, (0.07, 0.55 * (1.0 - life)), (hex(0xffb050), 1.0 - life), k * 17);
        }
    }
}

/// 4 떠난다, 5 쇠를 긁는다, 6 뛰거나 헛친다, 7 종, 8 부딪거나 민다, 9 끝을 알린다, 10 별씨, 11 금빛 별씨, 12 레일에 내려선다. `p`는 0에서 1까지다.
pub fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, p: f32, seed: u32) {
    if n == 12 {
        let foot = at - Vec3::Y * RADIUS;
        fx::sparks(out, foot, p * 40.0, (14, 6.0), seed);
        return fx::sprite(out, foot, 1.8, (hex(0xffb060), (1.0 - p * 2.0).max(0.0)), (0, 0.0, 0.0));
    }
    let (color, count, far) = match n {
        4 => (hex(0x9fe0ec), 16, 4.5),
        5 => return,
        6 => (hex(0xc8ccd4), 6, 1.2),
        7 => (hex(GOLD), 14, 3.4),
        8 => (hex(0xffd0a0), 14, 2.6),
        9 => (hex(GOLD), 26, 6.0),
        10 => (hex(0xbfe4ff), 8, 1.4),
        _ => (hex(GOLD), 16, 2.4),
    };
    let left = 1.0 - p;
    for k in 0..count {
        let luck = |m: u32| random(seed.wrapping_mul(31).wrapping_add(k * 7 + m));
        let way = Quat::from_rotation_y(luck(0) * TAU) * Vec3::new(1.0, luck(1) * 1.6 - 0.3, 0.0);
        fx::trail(out, at + way * far * (0.3 + 0.7 * luck(2)) * p.sqrt(), way, (0.11, 0.9 * left), (color, left), k * 13);
    }
    fx::sprite(out, at, far * 0.9, (color, left * left), (0, 0.0, 0.0));
}
