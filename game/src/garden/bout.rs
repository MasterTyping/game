//! 팔랑과의 승부를 그린다. 하늘에 세운 한 면 위의 단과 미로와 길, 분신과 종과 씨앗.

use glam::{Mat4, Quat, Vec2, Vec3};
use sim::World;
use sim::boss::Boss;
use sim::castle::Place;
use sim::garden::act;
use sim::garden::bout::*;

use crate::fx;
use crate::models::{Rig, hex, instance, lucent, random};
use crate::puppet::{Stage, Troupe};
use crate::render::{Instance, BUBBLE, GLOW, PLAIN, STONE};
use crate::shapes::Shape::*;

const WIND: u32 = 0x9fe8dc;
const GOLD: u32 = 0xffc060;

pub fn scene(s: &mut Stage, troupe: &Troupe, world: &World, bout: &Bout, t: f32, time: f32) {
    let origin = world.bout_origin();
    let at = |p: Vec2| origin + p.extend(0.0);
    let scroll = bout.scroll;
    // 면의 뒤를 흐르는 구름. 달릴 때는 뒤로 흘러간다.
    let drift = if bout.game() == Game::Run { scroll * 0.35 } else { time * 0.4 };
    for n in 0..9 {
        let x = (random(n + 40) * 44.0 - drift * (0.6 + random(n) * 0.6)).rem_euclid(44.0) - 22.0;
        fx::puff(s.out, at(Vec2::new(x, random(n + 80) * 14.0 - 7.0)) - Vec3::Z * (7.0 + 5.0 * random(n + 9)), 6.0 + 4.0 * random(n + 3), hex(0x55647c), (n * 17, 0.35));
    }
    match bout.game() {
        Game::Flight => {}
        Game::Balloon => LEDGES.iter().for_each(|&[a, b, top]| ledge(s, at(Vec2::new((a + b) / 2.0, top)), b - a, 3.2)),
        Game::Maze => maze(s, world, bout, at, t, time),
        Game::Run => course(s, world, bout, at, scroll, time),
        Game::Duel => {
            ledge(s, at(Vec2::new(0.0, FLOOR)), 24.0, 6.0);
            for x in [-9.0, -4.6, 4.6, 9.0] {
                lucent(s.out, StoneLantern, at(Vec2::new(x, FLOOR)) - Vec3::Z * 2.4, Quat::IDENTITY, Vec3::splat(1.1));
                fx::sprite(s.out, at(Vec2::new(x, FLOOR + 1.7)) - Vec3::Z * 2.2, 2.4, (hex(GOLD), 0.6), (0, 0.0, 0.0));
            }
        }
    }
    let shift = if bout.game() == Game::Run { Vec2::X * scroll } else { Vec2::ZERO };
    for f in &bout.foes {
        let p = f.was.lerp(f.at, t) - shift;
        if p.x.abs() < HALF.x + 3.0 {
            double(s, troupe, at(p), if bout.game() == Game::Run { -Vec3::X + Vec3::Z * 0.6 } else { Vec3::Z }, time + f.ticks as f32 * 0.01);
            if bout.game() == Game::Balloon {
                balloons(s, at(p), 1, 0xff7a9a, time);
            }
        }
    }
    for b in &bout.bits {
        let p = at(b.was.lerp(b.at, t) - shift);
        if (p.x - origin.x).abs() > HALF.x + 3.0 {
            continue;
        }
        match b.kind {
            Kind::Shot => {
                s.out.push(instance(Ball, p, Quat::IDENTITY, Vec3::splat(0.62), hex(0xa8ecff).extend(0.55), BUBBLE));
                fx::sprite(s.out, p, 1.1, (hex(0x8fe4ff), 0.7), (0, 0.0, 0.0));
            }
            Kind::Seed => {
                s.out.push(instance(ThistleSeed, p, Quat::from_rotation_z(time * 4.0), Vec3::splat(0.55), hex(0xff9a78).extend(1.0), PLAIN));
                fx::sprite(s.out, p, 2.2, (hex(fx::DANGER), 0.8), (0, 0.0, 0.0));
            }
            Kind::Bell(times) => {
                let sway = Quat::from_rotation_z((time * 9.0 + p.x).sin() * 0.35);
                lucent(s.out, SongBell, p + Vec3::Y * 0.5, sway, Vec3::splat(1.1));
                fx::sprite(s.out, p, 1.4 + times as f32 * 0.5, (hex(if times == 3 { GOLD } else { 0xd8e4e8 }), 0.35 + times as f32 * 0.2), (0, 0.0, 0.0));
            }
            Kind::Coin => lucent(s.out, Coin, p, Quat::from_rotation_y(time * 2.5), Vec3::splat(1.0)),
        }
    }
    for (i, p) in world.players.iter().enumerate() {
        let Some(p) = p.as_ref().filter(|p| p.active()) else { continue };
        let (body, foot) = (&bout.bodies[i], p.prev_pos.lerp(p.pos, t));
        match bout.game() {
            Game::Balloon => balloons(s, foot + Vec3::Y * 0.5, body.lives, [0x7ad8ff, 0xffd36a][i], time),
            // 알에서 나온 꼬마 구름을 타고 달린다.
            Game::Run if body.lives > 0 => (0..3).for_each(|n| fx::puff(s.out, foot + Vec3::new((n as f32 - 1.0) * 0.5, -0.35, 0.3), 1.3, hex(0xe8f4ff), (n * 31, 0.2))),
            Game::Flight => fx::trail(s.out, foot - Vec3::Y * 0.9, Vec3::NEG_Y, (0.3, 1.6), (hex(WIND), 0.5), i as u32),
            _ => {}
        }
    }
    let rival = at(bout.rival.was.lerp(bout.rival.at, t));
    match bout.game() {
        Game::Balloon if bout.won == 0 => balloons(s, rival + Vec3::Y * 0.7, bout.rival.lives, 0xff5a7a, time),
        Game::Duel if bout.won == 0 && matches!(bout.stance, 1 | 2) => {
            // 노리는 높이가 달아오른다. 머리면 숙이고 발이면 뛴다.
            let near = if bout.stance == 2 { 1.0 } else { bout.beat as f32 / TELL as f32 };
            let y = if bout.high { FLOOR + 1.5 } else { FLOOR + 0.35 };
            for n in 0..6 {
                let x = bout.rival.at.x + bout.rival.face * (1.0 + n as f32 * 0.7);
                fx::sprite(s.out, at(Vec2::new(x, y)) + Vec3::Z * 0.6, 1.0 + 0.7 * near, (hex(fx::DANGER), 0.25 + 0.75 * near), (0, n as f32 / 6.0, 0.0));
            }
        }
        _ => {}
    }
}

/// 넓은 화면에서도 읽히게 사람을 발밑에서 키운다.
pub fn grow(out: &mut [Instance], pos: Vec3) {
    let foot = pos - Vec3::Y * sim::RADIUS;
    let big = Mat4::from_translation(foot) * Mat4::from_scale(Vec3::splat(1.4)) * Mat4::from_translation(-foot);
    out.iter_mut().for_each(|i| i.model = big * i.model);
}

/// 바람의 분신. 팔랑과 같은 몸을 작게 줄였다.
fn double(s: &mut Stage, troupe: &Troupe, at: Vec3, facing: Vec3, time: f32) {
    let first = s.out.len();
    let b = Boss { facing: facing.normalize(), act: act::DRIFT, ..Boss::new(Place::Garden, at, 1.0, 1.0) };
    troupe.still(s, &b, at, time);
    let small = Mat4::from_translation(at) * Mat4::from_scale(Vec3::splat(0.5)) * Mat4::from_translation(-at);
    s.out[first..].iter_mut().for_each(|i| {
        i.model = small * i.model;
        // 사람과 헷갈리지 않게 붉다.
        i.color *= Vec3::new(1.7, 0.55, 0.65).extend(1.0);
    });
}

/// 머리 위에 끈으로 매단 방울들.
fn balloons(s: &mut Stage, at: Vec3, count: u32, color: u32, time: f32) {
    for n in 0..count {
        let out = (n as f32 - (count as f32 - 1.0) / 2.0) * 0.62;
        let top = at + Vec3::new(out + (time * 2.0 + n as f32).sin() * 0.05, 1.55 - out.abs() * 0.25, 0.0);
        s.out.push(instance(Ball, top, Quat::IDENTITY, Vec3::new(0.72, 0.84, 0.72), hex(color).extend(0.75), BUBBLE));
        fx::sprite(s.out, top, 1.1, (hex(color), 0.45), (0, 0.0, 0.0));
        let cord = top - Vec3::Y * 0.42 - at;
        s.out.push(instance(Cylinder, at + cord / 2.0, Quat::from_rotation_arc(Vec3::Y, cord.normalize()), Vec3::new(0.03, cord.length(), 0.03), hex(0xd8c8a0).extend(1.0), PLAIN));
    }
}

/// 구름 위에 뜬 돌단. `at`은 윗면의 가운데다.
fn ledge(s: &mut Stage, at: Vec3, wide: f32, deep: f32) {
    // 앞으로 나오면 사람을 가리는 것으로 여겨 비쳐 보인다.
    let mut rig = Rig { material: STONE, ..Rig::new(s.out, at - Vec3::Z * (deep / 2.0 - 0.5), Quat::IDENTITY) };
    rig.part(Box, [0.0, -0.2, 0.0], [wide, 0.4, deep], 0xa8a496);
    rig.part(Box, [0.0, -0.75, 0.0], [wide - 0.5, 0.7, deep - 0.5], 0x6d6c66);
    let count = (wide / 2.6).ceil();
    for n in 0..count as u32 {
        let x = (n as f32 + 0.5) / count * wide - wide / 2.0;
        let size = Vec3::new(wide / count * 1.25, 1.6 + random(n + 11) * 1.4, deep * 0.8);
        rig.turned(Rock, Vec3::new(x, -1.3, 0.0), Quat::from_rotation_y(n as f32 * 1.7), size, hex([0x57564f, 0x4a4a48][n as usize % 2]));
    }
}

fn maze(s: &mut Stage, world: &World, bout: &Bout, at: impl Fn(Vec2) -> Vec3, t: f32, time: f32) {
    let [cols, rows] = GRID;
    for side in 0..2 {
        // 길이 또렷하게 뒤에 어두운 판을 댄다.
        let middle = (cell_at(side, 0.0, 0.0) + cell_at(side, cols as f32 - 1.0, rows as f32 - 1.0)) / 2.0;
        let mut rig = Rig { material: STONE, ..Rig::new(s.out, at(middle) - Vec3::Z * 1.1, Quat::IDENTITY) };
        rig.part(Box, [0.0, 0.0, 0.0], [cols as f32 * CELL + 0.7, rows as f32 * CELL + 0.7, 0.3], 0x33383c);
        for n in 0..cols * rows {
            let p = at(cell_at(side, (n % cols) as f32, (n / cols) as f32));
            if bout.walls[side][n] {
                let mut rig = Rig { material: STONE, ..Rig::new(s.out, p - Vec3::Z * 0.8, Quat::IDENTITY) };
                rig.part(Box, [0.0, 0.0, 0.0], [CELL, CELL, 1.3], [0x9a968a, 0x8c8a80][n % 2]);
            } else if bout.webs[side][n] {
                s.out.push(instance(ThornClump, p - Vec3::Y * 0.7, Quat::from_rotation_y(n as f32), Vec3::new(1.2, 1.2, 0.7), Vec3::splat(1.5).extend(1.0), PLAIN));
            }
        }
    }
    // 혼자면 거울 속의 몸을 빛 방울로 보인다.
    for (b, _) in bout.bodies.iter().zip(&world.players).filter(|(_, p)| p.is_none()) {
        let p = at(b.was.lerp(b.at, t));
        s.out.push(instance(Ball, p, Quat::IDENTITY, Vec3::splat(1.1), hex(WIND).extend(0.8), BUBBLE));
        fx::sprite(s.out, p, 2.2 + 0.2 * (time * 4.0).sin(), (hex(WIND), 0.9), (0, 0.0, 0.0));
    }
    let lamp = at(Vec2::new(0.0, cell_at(0, 0.0, rows as f32 - 1.0).y));
    lucent(s.out, CageLamp, lamp + Vec3::Y * 0.5, Quat::IDENTITY, Vec3::splat(1.3));
    fx::sprite(s.out, lamp, 4.0 + (time * 3.0).sin() * 0.3, (hex(GOLD), 0.9), (0, 0.0, 0.0));
    fx::sprite(s.out, lamp, 1.2, (hex(0xfff0c0), 1.0), (0, 0.0, 0.0));
}

fn course(s: &mut Stage, world: &World, bout: &Bout, at: impl Fn(Vec2) -> Vec3, scroll: f32, time: f32) {
    let seen = |x: f32| (x - scroll).abs() < HALF.x + 4.0;
    // 구덩이 사이의 땅을 네 걸음씩 끊어 깐다.
    let edges: Vec<f32> = std::iter::once(-20.0).chain(PITS.iter().flatten().copied()).chain([COURSE + 30.0]).collect();
    for land in edges.chunks(2) {
        let (mut from, end) = (land[0], land[1]);
        while from < end {
            let to = (from + 4.0).min(end);
            if seen((from + to) / 2.0) {
                let seed = (from * 3.0) as i32 as u32;
                let mut rig = Rig { material: STONE, ..Rig::new(s.out, at(Vec2::new((from + to) / 2.0 - scroll, GROUND)) - Vec3::Z * 1.7, Quat::IDENTITY) };
                rig.part(Box, [0.0, -0.2, 0.0], [to - from, 0.4, 4.4], if seed % 2 == 0 { 0xa8a496 } else { 0x9a978b });
                rig.part(Box, [0.0, -2.4, -0.2], [to - from, 4.0, 3.8], 0x5f5e58);
                for n in 0..2 {
                    let x = (random(seed + n) - 0.5) * (to - from);
                    s.out.push(instance(GrassTuft, at(Vec2::new((from + to) / 2.0 + x - scroll, GROUND)) - Vec3::Z * (1.2 + n as f32 * 0.5), Quat::from_rotation_y(x), Vec3::splat(1.3), Vec3::ONE.extend(1.0), PLAIN));
                }
            }
            from = to;
        }
    }
    for (n, &x) in ROCKS.iter().enumerate().filter(|(_, x)| seen(**x)) {
        s.out.push(instance(Boulder, at(Vec2::new(x - scroll, GROUND - 0.1)), Quat::from_rotation_y(n as f32), Vec3::splat(1.35), Vec3::splat(1.4).extend(1.0), PLAIN));
    }
    if seen(EGG) && world.players.iter().zip(&bout.bodies).any(|(p, b)| p.is_some() && b.lives == 0) {
        let p = at(Vec2::new(EGG - scroll, GROUND + 0.7));
        s.out.push(instance(Ball, p, Quat::from_rotation_z((time * 5.0).sin() * 0.12), Vec3::new(1.0, 1.35, 1.0), hex(0xeaf6ff).extend(1.0), GLOW));
        fx::sprite(s.out, p, 3.0, (hex(0x9fd8ff), 0.6), (0, 0.0, 0.0));
    }
}
