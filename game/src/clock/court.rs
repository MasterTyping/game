//! 앞마당의 접히는 계단과, 앞마당과 톱니 현관을 두른 굽은 벽. 자리는 모두 `sim::clock::court`와 `sim::clock::bays`의 수에서 잰다.

use glam::{Quat, Vec3};
use sim::World;
use sim::clock::arbor::COCKED;
use sim::clock::court::{BELL, LANDING, LANE, TERRACE, TREAD, TREADS, tread};
use sim::clock::{FRONT, SPANS, YARD, bays};
use std::f32::consts::{FRAC_PI_4, PI};

use super::wind::{GOLD, flow, key, lamp, laid, strip};
use super::{THEME, at, gear, lone};
use crate::fx;
use crate::hud::COLORS;
use crate::models::{Rig, hex, instance, random};
use crate::render::{BRICK, GLOW, Instance};
use crate::shapes::Shape::*;

/// 계단의 북쪽 벽을 따라 두 토막을 잇는 축.
const SHAFT: Vec3 = Vec3::new(15.0, 9.6, -7.0);

pub fn decor(out: &mut Vec<Instance>) {
    let stone = hex(THEME.trim) * 1.15;
    for (k, (foot, turn, wide, n)) in bays().enumerate() {
        let (turn, lit) = (Quat::from_rotation_y(turn), n % 2 == 0);
        // 칸마다 높이가 조금씩 달라 무너진 벽머리가 고르지 않다.
        let size = Vec3::new(wide / 3.84, 0.94 + 0.12 * random(k as u32 + 77), 1.0);
        out.push(instance(if lit { ArcWindow } else { ArcNiche }, foot, turn, size, stone.extend(1.0), BRICK));
        if lit {
            let pane = foot + turn * Vec3::new(0.0, 7.9 * size.y, -0.52);
            out.push(instance(HallGlass, pane, turn, Vec3::new(0.42 * size.x, 0.42, 1.0), (hex(0x7f9ad8) * 0.5).extend(1.0), GLOW));
        }
    }
    let mut rig = Rig::new(out, at(YARD, [0.0; 3]), Quat::IDENTITY);
    // 열쇠를 받친 기둥
    for (x, y) in [(18.4, 0.0), (33.6, LANDING)] {
        rig.turned(CogJamb, Vec3::new(x, y, -6.6), Quat::IDENTITY, Vec3::new(1.0, 0.36, 1.0), Vec3::ONE);
    }
}

pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let Some(floor) = &world.level.floor else { return };
    let court = &floor.clock.court;
    let west = SPANS[YARD][0];
    let done = world.level.group_on(FRONT, world.tick);
    let part = |flight: usize| {
        let set = &floor.sets[court.flights[flight]];
        let fold = set.was + (set.value - set.was) * t;
        if flight == 0 { fold } else { 1.0 - fold }
    };
    let fold = part(0);
    // 다음에 조일 태엽: 밑에 사람이 있으면 아래 토막, 층계참에 모였으면 위 토막이다.
    let stands = |low: f32, high: f32| world.players.iter().flatten().any(|p| (low..high).contains(&(p.pos.y - sim::RADIUS)));
    let up = !stands(-9.0, TERRACE - 0.5);
    let calls = [!done && (up || stands(-9.0, LANDING - 0.3) && fold < 1.0), !done && (up || !stands(-9.0, LANDING - 0.3) && fold > 0.0)];
    let calls = if world.solo() { lone(world, YARD, calls[0]) } else { calls };
    let mut rig = Rig::new(out, Vec3::X * west, Quat::IDENTITY);
    for k in 0..8 {
        rig.turned(FoldShaft, SHAFT + Vec3::X * 4.0 * k as f32, Quat::from_rotation_x(fold * 9.0), Vec3::ONE, Vec3::ONE);
    }
    for flight in 0..2 {
        let (up, own) = (part(flight), hex(COLORS[flight]));
        let moves = court.by != 0.0 && (court.by > 0.0) == (flight == 0);
        for n in 0..TREADS {
            let top = tread(flight, n, up);
            rig.turned(FoldTread, top - Vec3::X * west + Vec3::Y * 0.02, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
            // 접혀 있어도 바닥의 색유리가 어디에 누구의 계단이 솟을지 알린다. 솟는 동안에는 밑에서 위로 빛이 달린다.
            let run = if moves { (1.0 - (time * 2.2 - n as f32 * 0.12).rem_euclid(1.0)) * 1.3 } else { 0.0 };
            let heat = (0.42 + 0.4 * up + run * 0.7).min(1.0);
            strip(rig.out, top + Vec3::new(-TREAD / 2.0 + 0.13, 0.0, 0.0), laid(true), [LANE.1 * 2.0 - 0.5, 0.18], own, heat);
            for (z, turn) in [(-LANE.1, PI), (LANE.1, 0.0)] {
                strip(rig.out, top + Vec3::new(0.0, -0.16, z), Quat::from_rotation_y(turn), [0.9, 0.14], own, heat * 0.8);
            }
            if moves && run > 1.0 {
                // 솟거나 꺼지는 돌의 틈에서 가루가 인다.
                for side in [-1.0, 1.0] {
                    fx::puff(rig.out, top + Vec3::new(0.0, -0.3, side * LANE.1), 0.9, hex(0x6e685f), (n as u32, (1.3 - run) * 2.0));
                }
            }
        }
    }
    // 층계참과 테라스의 옆에 물린 톱니도 계단과 함께 돈다.
    for (k, (x, y, z, wide, face)) in [(33.2, 1.8, 2.3, 3.0, 0.0), (36.1, 2.0, 2.3, 3.4, 0.0), (39.6, 1.7, 2.3, 4.2, 0.0), (43.0, 2.1, 2.3, 3.0, 0.0), (46.7, 3.6, 6.4, 5.6, -1.0), (46.7, 4.4, 11.4, 5.0, -1.0), (46.7, 2.6, 15.4, 4.0, -1.0)].into_iter().enumerate() {
        let way = if k % 2 == 0 { 14.0 } else { -14.0 };
        gear(&mut rig, Vec3::new(x, y, z), Quat::from_rotation_y(face * PI / 2.0) * Quat::from_rotation_z(fold * way / wide), wide, k % 3);
    }
    let v = |x: f32, y: f32, z: f32| Vec3::new(west + x, y, z);
    // 열쇠는 계단의 발치에서 오는 사람을 마주 본다.
    let face = Quat::from_rotation_y(-FRAC_PI_4);
    let spots = [v(18.4, 3.6, -6.6), v(33.6, LANDING + 3.6, -6.6)];
    for i in 0..2 {
        key(rig.out, (spots[i], face, 1.0), i, [court.arbor.keys[i], calls[i]], (fold * 9.0, time));
        if court.by != 0.0 && court.arbor.keys[i] {
            // 혼자면 누구의 태엽이든 아래 토막을 세운다.
            let n = usize::from(court.by < 0.0);
            flow(rig.out, spots[i], tread(n, TREADS / 2, part(n)), i, time);
        }
    }
    // 종과 망치. 모두 올라온 다음에야 망치가 당겨진다.
    let since = world.tick.saturating_sub(court.struck) as f32 + t;
    let drawn = if up { court.arbor.taut as f32 / COCKED as f32 } else { 0.0 };
    let bell = v(BELL.x, BELL.y, BELL.z);
    let rung = if done { (-since / 80.0).exp() * (since * 0.12).sin() * 0.5 } else { 0.0 };
    rig = Rig::new(out, Vec3::ZERO, Quat::IDENTITY);
    rig.turned(GreatBell, bell + Vec3::Y * 1.6, Quat::from_rotation_z(rung), Vec3::new(1.4, 1.7, 1.4), Vec3::ONE);
    rig.turned(SwingAxle, bell + Vec3::new(0.0, 2.2, -1.4), Quat::IDENTITY, Vec3::new(0.5, 0.5, 4.4), Vec3::ONE);
    let back = if drawn > 0.0 { drawn * 1.2 } else if court.struck > 0 && since < 30.0 { 1.2 * (1.0 - since / 5.0).max(0.0) } else { 0.0 };
    rig.turned(WellHammer, bell + Vec3::new(-3.2, 2.2, 0.0), Quat::from_rotation_z(-back), Vec3::splat(0.62), Vec3::ONE);
    for i in 0..2 {
        let spot = bell + Vec3::new(if i == 0 { -1.1 } else { 1.1 }, -2.6, 0.8);
        let own = hex(COLORS[i]);
        let lit = court.arbor.keys[i] && up;
        lamp(rig.out, spot, 0.95, own, if lit { 1.0 } else if up && !done { 0.65 + 0.3 * (time * 6.0).sin() } else { 0.4 }, time);
    }
    if done && court.struck > 0 && since < 40.0 {
        fx::sparks(rig.out, bell, since, (20, 7.0), court.struck);
        fx::sprite(rig.out, bell, 7.0, (hex(GOLD), 1.0 - since / 40.0), (0, 0.0, 0.0));
    }
}
