//! 되풀이되는 방의 그림: 쟁반을 인 놋쇠 분신, 저울과 그것이 움직이는 것, 단 밑에서 도는 기계. 자리는 모두 `sim::clock::echo`의 수에서 잰다.

use glam::{Quat, Vec3};
use sim::World;
use sim::clock::echo::{ALTAR, CAST, GATE, HIGH, LIFT, MINUTE, PANS, PIT, PLATE, STEPS, TOLLS, TRAY, pan};
use sim::clock::{BELT, HOUR};
use std::f32::consts::{PI, TAU};

use super::{THEME, at, gear};
use crate::fx;
use crate::hud::COLORS;
use crate::models::{Rig, hex, random};
use crate::render::{BRICK, GLOW, Instance, PLAIN};
use crate::shapes::Shape::*;

const GOLD: u32 = 0xffc865;
/// 분을 재는 시계: 가운데의 x와 y, 벽에서 나온 z, 크기. 앞의 둘은 저울 뒤의 벽에, 셋째는 제단의 앞면에 걸렸다.
const DIALS: [([f32; 3], f32); 3] = [([PANS[0].0, 7.6, -4.9], 1.15), ([PANS[1].0, STEPS[1].1 + 7.2, -4.9], 1.15), ([PANS[3].0, HIGH + 3.2, 5.0], 0.8)];
/// 단 밑에서 도는 큰 톱니: x, y, z, 지름, 쇠붙이.
const DEEP: [(f32, f32, f32, f32, usize); 11] = [
    (51.4, 3.0, -1.6, 5.2, 0),
    (55.8, 2.4, -2.6, 4.2, 1),
    (61.6, 4.4, -2.0, 7.4, 1),
    (67.8, 7.6, -3.0, 6.6, 0),
    (73.4, 4.2, -1.8, 7.0, 2),
    (79.6, 7.2, -2.8, 6.2, 0),
    (92.6, 21.0, -2.6, 6.4, 1),
    (98.6, 19.0, -1.8, 8.0, 0),
    (105.6, 21.0, -2.8, 6.8, 2),
    (111.4, 18.6, -2.0, 6.0, 0),
    (115.6, 21.8, -2.8, 4.4, 1),
];

pub fn decor(out: &mut Vec<Instance>) {
    let mut rig = Rig::new(out, at(BELT, [0.0; 3]), Quat::IDENTITY);
    let stone = hex(THEME.trim) * 1.05;
    rig.material = BRICK;
    // 단을 받친 홍예. 앞줄은 디디는 사람의 앞을 막지 않게 단의 두께 밑에 든다.
    for ([from, to], low, top) in [([STEPS[0].0 + 1.0, STEPS[1].0], 0.0, STEPS[0].1), ([STEPS[1].0 + 1.0, TRAY.0 - TRAY.1 - 0.3], 0.0, STEPS[1].1), ([STEPS[2].0 + 1.0, 118.2], 11.0, HIGH)] {
        let count = ((to - from) / 5.4).round();
        let wide = (to - from) / count;
        for k in 0..=count as u32 {
            let x = from + wide * k as f32;
            if k > 0 {
                rig.turned(EchoBay, Vec3::new(x - wide / 2.0, top - 0.7, 4.5), Quat::IDENTITY, Vec3::new(wide / 5.0, 1.0, 1.0), stone);
            }
            rig.turned(EchoLeg, Vec3::new(x.clamp(from + 0.4, to - 0.4), low, 4.5), Quat::IDENTITY, Vec3::new(1.0, top - low - 3.4, 1.0), stone);
        }
    }
    rig.turned(EchoPier, Vec3::new(GATE, LIFT, 5.0), Quat::IDENTITY, Vec3::new(0.86, 0.98, 1.0), stone);
    rig.turned(EchoAltar, Vec3::new(PANS[3].0, HIGH, 5.0), Quat::IDENTITY, Vec3::ONE, stone);
    rig.material = PLAIN;
    // 승강판이 무는 톱니 기둥
    let (low, tall) = (STEPS[1].1 - 1.2, HIGH - STEPS[1].1 + 3.6);
    for x in [-1.5, 1.5] {
        for k in 0..16 {
            rig.turned(RackBar, Vec3::new(TRAY.0 + x, low + tall * k as f32 / 16.0, -4.86), Quat::IDENTITY, Vec3::new(0.24, tall / 16.0, 0.24), Vec3::ONE);
        }
        rig.turned(RackHead, Vec3::new(TRAY.0 + x, low + tall, -4.86), Quat::IDENTITY, Vec3::splat(0.4), Vec3::ONE);
    }
    for (spot, size) in DIALS {
        rig.turned(EchoDial, Vec3::from(spot), Quat::IDENTITY, Vec3::splat(size), Vec3::ONE);
    }
    // 아직 깨어나지 않은 분신들이 벽을 따라 서서 이 방이 무엇을 하는 데인지 먼저 알린다.
    for (k, (x, y)) in [(9.4, 0.0), (19.0, 0.0), (52.6, STEPS[0].1), (68.6, STEPS[1].1), (74.4, STEPS[1].1), (92.2, HIGH), (107.2, HIGH)].into_iter().enumerate() {
        let spot = Vec3::new(x, y, -4.1);
        rig.turned([EchoCat, EchoBird][k % 2], spot, Quat::from_rotation_y((random(k as u32 + 31) - 0.5) * 0.7), Vec3::splat(1.1), Vec3::new(0.34, 0.46, 0.44));
        rig.turned(EchoPlate, spot + Vec3::Y * PLATE.0 * 1.1, Quat::IDENTITY, Vec3::splat(0.8), Vec3::new(0.34, 0.46, 0.44));
    }
}

pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let Some(floor) = &world.level.floor else { return };
    let echo = &floor.clock.echo;
    let done = world.level.group_on(HOUR, world.tick);
    let west = at(BELT, [0.0; 3]);
    let slide = |n: usize| { let set = &floor.sets[n]; set.was + (set.value - set.was) * t };
    let (gate, tray) = (slide(echo.gate), slide(echo.tray));
    // 방에 사람이 있는 동안만 분이 흐른다.
    let here = world.room() == Some(BELT) && !world.paused();
    let minute = (echo.minute as f32 + if here { t } else { 0.0 }) / MINUTE as f32;
    let mut rig = Rig::new(out, west, Quat::IDENTITY);

    for (k, (x, y, z, wide, metal)) in DEEP.into_iter().enumerate() {
        let way = if k % 2 == 0 { 3.0 } else { -3.0 };
        gear(&mut rig, Vec3::new(x, y, z), Quat::from_rotation_z(way * (time * 0.5 + tray * 2.0) / wide), wide, metal);
    }
    // 단 밑의 화로에서 올라오는 빛이 톱니의 윤곽을 살린다.
    for (x, y, wide) in [(PIT[0] + 2.5, -5.0, 9.0), (53.5, 1.6, 7.0), (65.0, 2.6, 11.0), (76.0, 2.6, 11.0), (96.0, 15.0, 11.0), (108.0, 15.0, 11.0)] {
        fx::sprite(rig.out, west + Vec3::new(x, y, -3.9), wide, (hex(0xff8a3c), 0.42 + 0.06 * (time * 1.7 + x).sin()), (0, 0.0, 0.0));
    }
    for (spot, size) in DIALS {
        let spot = Vec3::from(spot);
        rig.turned(EchoHand, spot, Quat::from_rotation_z(-TAU * minute), Vec3::splat(size), Vec3::splat(1.2));
        // 정각마다 한 번 숨을 쉰다.
        let beat = (1.0 - minute * 6.0).max(0.0);
        if here && echo.figures.iter().flatten().any(|f| !f.still()) {
            fx::sprite(rig.out, west + spot + Vec3::Z * 0.6, 5.2 * size, (hex(GOLD), 0.25 + 0.6 * beat), (0, 0.0, 0.0));
        }
    }

    // 저울. 비어 있으면 푸른 테로 기다리고, 눌리면 금빛이 되어 제가 움직이는 데로 빛을 흘린다.
    let lifted = Vec3::new(TRAY.0, STEPS[1].1 + tray * (HIGH - STEPS[1].1), 2.0);
    let ends = [Vec3::new(GATE, 2.4 + gate * LIFT, 3.0), lifted, Vec3::new(PANS[3].0, ALTAR.1 + 3.6, 0.2), Vec3::new(PANS[3].0, ALTAR.1 + 3.6, 0.2), Vec3::new(PANS[3].0, ALTAR.1 + 3.6, 0.2)];
    for n in 0..5 {
        let (on, top) = (echo.pressed[n], pan(n) - west - Vec3::Y * 0.1 * echo.sunk[n]);
        rig.turned(EchoPan, top + Vec3::Y * 0.11, Quat::IDENTITY, Vec3::ONE, Vec3::splat(if on { 1.25 } else { 0.9 }));
        if n != 3 {
            rig.turned(EchoEdge, top.with_z(5.02), Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
        }
        let color = if on { hex(GOLD) * 1.5 } else { Vec3::new(0.45, 0.72, 1.0) * (0.75 + 0.3 * (time * 3.0 + n as f32).sin()) };
        for side in [-1.0, 1.0] {
            fx::light(rig.out, Box, west + top + Vec3::new(side * 1.62, 0.12, 0.0), Quat::IDENTITY, Vec3::new(0.1, 0.1, 9.3), (color, 1.0), (GLOW, 0));
        }
        fx::light(rig.out, Box, west + top + Vec3::new(0.0, 0.12, 4.7), Quat::IDENTITY, Vec3::new(3.3, 0.1, 0.1), (color, 1.0), (GLOW, 0));
        fx::floor(rig.out, west + top + Vec3::Y * 0.2, 4.2, (color, if on { 0.8 } else { 0.35 }), (0, 0.0));
        if on && !done {
            let from = west + top + Vec3::new(0.0, 0.4, 3.0);
            let count = (from.distance(west + ends[n]) / 1.4).clamp(4.0, 16.0) as u32;
            for k in 0..count {
                let part = (k as f32 / count as f32 + time * 0.7).fract();
                fx::sprite(rig.out, from.lerp(west + ends[n], part) + Vec3::Y * 1.4 * (part * PI).sin(), 0.7, (hex(GOLD), 0.9), (0, 0.0, 0.0));
            }
        }
    }

    // 창살문과 그 도르래, 승강판
    rig.turned(EchoGate, Vec3::new(GATE, gate * LIFT, 0.0), Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    rig.turned(CogFine, Vec3::new(GATE, LIFT + 7.05, 5.5), Quat::from_rotation_z(gate * 5.0), Vec3::new(0.62, 0.62, 0.14), hex(0xc79a48));
    rig.turned(EchoLift, lifted.with_z(0.0), Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    let edge = if echo.pressed[1] { hex(GOLD) * 1.3 } else { Vec3::new(0.62, 0.78, 1.0) * 0.9 };
    fx::light(rig.out, Box, west + lifted.with_z(5.06) - Vec3::Y * 0.06, Quat::IDENTITY, Vec3::new(4.9, 0.12, 0.06), (edge, 1.0), (GLOW, 0));
    // 승강판이 오르내리는 길 끝의 자리표
    for (y, up) in [(STEPS[1].1, 0.0), (HIGH, 1.0)] {
        let near = 1.0 - (tray - up).abs();
        for x in [-1.0, 1.0] {
            fx::light(rig.out, Box, west + Vec3::new(TRAY.0 + x * (TRAY.1 - 0.05), y - 0.08, 5.08), Quat::IDENTITY, Vec3::new(0.36, 0.16, 0.08), (hex(GOLD) * (0.4 + near), 1.0), (GLOW, 0));
        }
    }

    // 정각의 종과 망치. 셋이 다 눌리면 망치가 당겨졌다가 친다.
    let bell = Vec3::new(PANS[3].0, ALTAR.1 + 4.3, -1.8);
    let since = world.tick.saturating_sub(echo.struck) as f32 + t;
    let hit = echo.struck > 0 && since < 30.0;
    let swung = if done { (-since / 80.0).exp() * (since * 0.12).sin() * 0.5 } else { 0.0 };
    rig.turned(EchoYoke, bell + Vec3::Y * 0.3, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    rig.turned(GreatBell, bell, Quat::from_rotation_z(swung), Vec3::splat(1.35), if done { Vec3::new(1.5, 1.35, 1.0) } else { Vec3::ONE });
    let back = if done && !hit { 0.35 } else if hit { 1.2 * (1.0 - since / 5.0).max(0.0) } else { 0.35 + echo.tolls as f32 / TOLLS as f32 };
    rig.turned(WellHammer, bell + Vec3::new(-3.3, 1.2, 0.0), Quat::from_rotation_z(-back), Vec3::splat(0.6), Vec3::ONE);
    // 종 밑의 세 등이 세 저울을 하나씩 가리킨다.
    for k in 0..3 {
        let lamp = west + bell + Vec3::new((k as f32 - 1.0) * 1.1, 1.0 + if k == 1 { 0.5 } else { 0.0 }, 0.7);
        let on = done || echo.pressed[k + 2];
        fx::light(rig.out, Ball, lamp, Quat::IDENTITY, Vec3::splat(0.5), (if on { hex(GOLD) * 1.8 } else { Vec3::new(0.2, 0.3, 0.42) }, 1.0), (GLOW, 0));
        fx::sprite(rig.out, lamp + Vec3::Z * 0.3, 2.2, (hex(GOLD), if on { 0.8 } else { 0.0 }), (0, 0.0, 0.0));
    }
    if hit {
        fx::sprite(rig.out, west + bell + Vec3::Z * 1.4, 5.0 + since * 0.5, (hex(GOLD), 1.0 - since / 30.0), (1, 0.0, since / 30.0));
        fx::sparks(rig.out, west + bell, since, (18, 7.0), echo.struck);
    }

    for n in 0..2 {
        let own = hex(COLORS[n]);
        // 적고 있는 길은 제 빛깔의 점으로 남는다.
        if let Some(notes) = &echo.notes[n] {
            for (feet, firm) in notes.iter().step_by(5) {
                fx::sprite(rig.out, *feet + Vec3::Y * 0.3, 0.9, (own, if *firm { 0.95 } else { 0.35 }), (0, 0.0, 0.0));
            }
            if let Some((feet, _)) = notes.first() {
                fx::floor(rig.out, *feet + Vec3::Y * 0.2, 2.4, (own, 0.9), (1, 0.0));
            }
        }
        let Some(f) = &echo.figures[n] else { continue };
        // 분신이 오가는 길. 끝마다 고리가 있어 어디로 가서 설지 알린다.
        if !f.still() {
            for k in (0..f.path.len()).step_by(4) {
                fx::sprite(rig.out, f.path[k] + Vec3::new(0.0, 0.2, 0.9), 0.55, (own, 0.7), (0, 0.0, 0.0));
            }
            for (spot, wide) in [(f.first(), 1.9), (f.last(), 2.5)] {
                fx::floor(rig.out, spot + Vec3::Y * 0.2, wide, (own, 0.9), (1, 0.0));
            }
        }
        let feet = floor.sets[echo.plates[n]].place(t, (rest(floor, echo.plates[n]), Quat::IDENTITY)).0 - Vec3::Y * (PLATE.0 - 0.12);
        // 갓 태어난 분신은 발밑에서 솟는다. 고개는 가는 쪽으로 반쯤 돌린다.
        let turn = Quat::from_rotation_y(if f.still() { 0.0 } else { f.way * 0.9 });
        let roll = if f.still() { 0.0 } else { (f.at * 0.35).sin() * 0.04 };
        let mut rig = Rig::new(rig.out, feet, turn);
        rig.turned([EchoCat, EchoBird][n], Vec3::ZERO, Quat::from_rotation_z(roll), Vec3::ONE, Vec3::splat(1.35));
        rig.turned(ArborKey, Vec3::new(0.0, 1.15, -0.42), Quat::from_rotation_z(time * 3.0), Vec3::splat(0.3), own * 1.5);
        for side in [-1.0, 1.0] {
            fx::light(rig.out, Ball, feet + turn * Vec3::new(side * 0.12, 1.675, 0.25), turn, Vec3::splat(0.12), (own * 2.0, 1.0), (GLOW, 0));
        }
        rig.turned(EchoPlate, Vec3::Y * PLATE.0, turn.inverse(), Vec3::ONE, Vec3::splat(1.2));
        // 딛고 설 윗면의 앞뒤 모서리가 주인의 빛깔로 빛난다.
        for z in [-1.0, 1.0] {
            fx::light(rig.out, Box, feet + Vec3::new(0.0, PLATE.0 + 0.01, z * (PLATE.1 - 0.05)), Quat::IDENTITY, Vec3::new(PLATE.1 * 1.7, 0.08, 0.08), (own * 1.5, 1.0), (GLOW, 0));
        }
        fx::sprite(rig.out, feet + Vec3::new(0.0, 1.2, -0.8), 3.4, (own, 0.45), (0, 0.0, 0.0));
    }
    if !here {
        return;
    }
    // 승강판의 저울을 아직 못 푼 사람에게, 쥐고 달리다 놓으면 분신이 무엇을 하는지 환영이 먼저 해 보인다.
    let near = |p: &&sim::Player| (p.pos.y - STEPS[1].1).abs() < 6.0 && (STEPS[1].0..TRAY.0).contains(&(p.pos.x - west.x));
    let taught = echo.notes.iter().any(Option::is_some) || echo.figures.iter().flatten().any(|f| !f.still());
    if let Some(i) = world.players.iter().position(|p| p.as_ref().filter(near).is_some()).filter(|_| !taught) {
        let (own, part) = (hex(COLORS[i]), (time / 4.0).fract());
        let run = ((part - 0.12) / 0.45).clamp(0.0, 1.0);
        let (from, to) = (at(BELT, [72.0, STEPS[1].1, 3.2]), pan(1) + Vec3::Z * 3.2);
        let (feet, holds) = (from.lerp(to, run), run < 1.0);
        for k in 0..=(run * 12.0) as u32 {
            fx::sprite(rig.out, from.lerp(to, k as f32 / 12.0) + Vec3::Y * 0.3, 0.9, (own, 0.95), (0, 0.0, 0.0));
        }
        fx::floor(rig.out, from + Vec3::Y * 0.2, 2.4, (own, 0.9), (1, 0.0));
        fx::light(rig.out, [EchoCat, EchoBird][i], feet, Quat::from_rotation_y(if holds { -PI / 2.0 } else { 0.0 }), Vec3::ONE, (own, 0.42), (GLOW, 0));
        // 쥔 동안 머리 위의 열쇠가 감기고, 놓으면 고리가 퍼지며 분신의 쟁반이 나타난다.
        if holds {
            rig.turned(ArborKey, feet - west + Vec3::Y * 3.0, Quat::from_rotation_z(-time * 6.0), Vec3::splat(0.62), own * 1.7);
            fx::sprite(rig.out, feet + Vec3::Y * 3.0, 2.8, (own, 0.7), (0, 0.0, 0.0));
        } else {
            fx::light(rig.out, EchoPlate, feet + Vec3::Y * PLATE.0, Quat::IDENTITY, Vec3::ONE, (hex(GOLD), 0.5), (GLOW, 0));
            fx::ring(rig.out, feet + Vec3::Y * 0.3, 2.6, GOLD, Some((part - 0.57) * 6.0).filter(|p| *p < 1.0));
        }
    }
    for (i, p) in world.players.iter().enumerate().filter_map(|(i, p)| Some((i, p.as_ref()?))) {
        fx::sprite(rig.out, p.prev_pos.lerp(p.pos, t) + Vec3::new(0.0, 0.1, -1.1), 3.2, (hex(COLORS[i]), 0.8), (0, 0.0, 0.0));
    }
    // 구덩이의 두 턱
    for x in PIT {
        fx::light(rig.out, Box, west + Vec3::new(x, 0.03, 0.0), Quat::IDENTITY, Vec3::new(0.1, 0.05, 9.6), (hex(fx::DANGER) * 0.7, 1.0), (GLOW, 0));
    }
}

/// 벌의 첫 블록이 `value` 0에서 있는 자리.
fn rest(floor: &sim::castle::Floor, n: usize) -> Vec3 {
    floor.sets[n].blocks[0].1
}

/// 태엽을 쥐는 빛과 분신이 서는 빛.
pub fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    let reach = if n == CAST { 2.6 } else { 1.6 };
    if age < 24.0 {
        fx::ring(out, at + Vec3::Y * 0.3, reach, GOLD, Some(age / 24.0));
    }
    if n == CAST {
        fx::sparks(out, at + Vec3::Y, age, (12, 5.0), seed);
    }
}
