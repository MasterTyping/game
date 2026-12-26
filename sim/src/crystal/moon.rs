//! 달의 눈금판. 천장의 구멍으로 든 달빛을 가운데의 거울이 꺾고, 도는 고리에 실린 거울이 그 빛을 받아 둘레의 네 눈을 깨운다.
//!
//! 한 사람이 가운데에서 도는 거울을 쫓는 동안 한 사람은 고리를 타고 눈을 겨눈다. 혼자면 놓은 거울이 저절로 고리를 쫓는다.
//! 눈마다 앞을 막은 돌이 있어 가운데의 빛은 바로 닿지 않는다. 한 번 뜬 눈은 감기지 않고, 넷이 다 뜨면 동쪽의 문이 열린다.

use std::f32::consts::{PI, TAU};

use glam::{Quat, Vec3};

use super::falls::swing;
use super::floor::{MOON, SPANS, at};
use super::light::{self, Lamp};
use crate::camera::View;
use crate::level::{Block, EnemyKind, Lesson, Level, Look, Sign, SwitchKind};
use crate::rooms::Bot;
use crate::turn::Motion;
use crate::{Input, RADIUS, World};

/// 네 눈이 함께 여는 문의 번호.
pub const KEY: usize = 102;
/// 방의 서쪽 끝에서 잰 가운데.
pub const MIDDLE: f32 = 28.0;
/// 가운데 단, 도는 고리의 안팎, 둘레의 안쪽, 한 단 높은 자리의 안쪽, 벽의 반지름.
pub const DAIS: f32 = 4.4;
pub const RING: [f32; 2] = [4.7, 8.8];
pub const RIM: f32 = 10.3;
pub const TIER: f32 = 13.6;
pub const WALL: f32 = 17.2;
/// 한 단 높은 자리의 높이.
pub const STEP: f32 = 0.9;
/// 고리의 거울과 가운데까지의 거리.
const MOUNT: f32 = 6.7;
/// 네 눈의 각(동쪽이 0, 북쪽이 90도)과 가운데에서 잰 거리와 높이, 앞을 막은 돌의 거리와 반쪽 크기.
pub const EYES: [f32; 4] = [148.0, 52.0, -48.0, -132.0];
pub const EYE: [f32; 2] = [16.3, 2.1];
pub const SHADE: (f32, Vec3) = (11.3, Vec3::new(0.55, 1.9, 1.05));
/// 고리가 한쪽 끝에서 다른 끝까지 도는 각과 틱. 끝에서 잠깐 쉬고 되돌아온다.
const SWING: f32 = 1.72 * PI;
const LAP: u32 = 1500;
const PAUSE: u32 = 40;
/// 고리의 거울이 처음에 있는 각.
const START: f32 = 172.0;
pub const DOORS: [Vec3; 2] = [Vec3::new(SPANS[MOON][0] + MIDDLE - 15.4, STEP, 0.0), Vec3::new(SPANS[MOON][0] + MIDDLE + 15.4, STEP, 0.0)];
/// 고리와 둘레 사이로 떨어진 사람을 받는 높이.
const POOL: f32 = -1.6;

#[derive(Clone, Default, Debug)]
pub struct Dial {
    /// 고리의 벌과, 고리가 시작한 뒤로 돈 틱.
    pub set: usize,
    turned: u32,
}

/// 가운데에서 각 `a`(도)로 `r`만큼 떨어진 자리.
pub fn round(r: f32, a: f32, y: f32) -> Vec3 {
    let a = a.to_radians();
    at(MOON, MIDDLE + r * a.cos(), y, -r * a.sin())
}

pub fn eye(n: usize) -> Vec3 {
    round(EYE[0], EYES[n], EYE[1])
}

/// `n`번째 눈이 다시 감기지 않게 깨었는지.
pub fn awake(w: &World, n: usize) -> bool {
    w.level.switches.iter().any(|s| s.on_until == u32::MAX && s.pos.distance(eye(n)) < 0.1)
}

pub(crate) fn build(l: &mut Level) {
    l.casting(MOON);
    let [west, east] = SPANS[MOON];
    l.fence(SPANS[MOON], [-20.0, 20.0], [3.0; 4]);
    // 고리 밑의 어두운 물. 방의 크기는 이 바닥으로 잰다.
    l.blocks.push(Block { center: at(MOON, MIDDLE, -3.1, 0.0), half: Vec3::new(20.0, 0.1, (east - west) / 2.0), rot: Quat::from_rotation_y(-PI / 2.0), look: Look::Floor });
    let middle = at(MOON, MIDDLE, 0.0, 0.0);
    l.disc(middle, DAIS, 0.0, 2.4);
    l.disc(middle, TIER + 0.3, RIM, 2.4);
    l.disc(middle + Vec3::Y * STEP, WALL + 0.6, TIER, 3.3);
    let ring = l.disc(middle, RING[1], RING[0], 1.1);
    let refuge = round(12.0, 180.0, 0.0);
    let set = l.turning(&ring, Motion::Turn { at: middle, axis: Vec3::Y, angle: SWING }, refuge);
    for n in 0..16 {
        let rot = Quat::from_rotation_y(n as f32 * TAU / 16.0);
        l.blocks.push(Block { center: middle + rot * Vec3::X * (WALL + 0.5) + Vec3::Y * 28.0, half: Vec3::new(0.5, 32.0, 3.7), rot, look: Look::Unseen });
    }
    for (n, a) in EYES.into_iter().enumerate() {
        let rot = Quat::from_rotation_y(a.to_radians());
        l.blocks.push(Block { center: round(SHADE.0, a, SHADE.1.y), half: SHADE.1, rot, look: Look::Stage });
        l.switch(SwitchKind::Landing, KEY, eye(n));
    }
    // 가운데의 거울은 한 바퀴를 다 돈다.
    let base = l.floor_mut().crystal.lamps.len();
    let mut hub = Lamp::new(middle + Vec3::Y * 15.0, middle, [-180.0, 180.0], 60.0);
    hub.road = false;
    let foot = round(MOUNT, START, 0.0);
    hub.rests = vec![foot + Vec3::Y * light::SKIM];
    let eyes: Vec<_> = (0..4).map(|n| (KEY, eye(n))).collect();
    let mut rider = Lamp::relay(foot, [-180.0, 180.0], 20.0, base, &eyes);
    // 거울은 고리의 가장 가까운 조각에 실려 간다.
    let far = |n: &usize| l.blocks[*n].center.distance(foot);
    let seat = ring.iter().copied().min_by(|a, b| far(a).total_cmp(&far(b))).expect("고리의 조각이다");
    let b = &l.blocks[seat];
    rider.keeps = light::DWELL;
    rider.ride = Some((seat, b.rot.inverse() * (foot - b.center)));
    l.floor_mut().crystal.lamps.extend([hub, rider]);
    l.floor_mut().crystal.moon = Dial { set, ..Dial::default() };
    // 받침은 가운데의 것만 몸을 막는다.
    l.wall(middle - Vec3::new(0.55, 0.0, 0.55), middle + Vec3::new(0.55, 2.2, 0.55), Look::Stage);

    for (a, r) in [(100.0, 15.2), (-90.0, 15.2)] {
        l.add_enemy(EnemyKind::Spiky, round(r, a, STEP + 0.6), Vec3::X * 0.6);
    }
    for (a, big) in [(120.0, false), (76.0, false), (18.0, true), (-24.0, false), (-108.0, false), (-156.0, true)] {
        l.add_fruit(round(15.4, a, STEP + 0.8), big);
    }
    // 눈 앞의 돌 뒤에 숨은 동전
    for a in EYES {
        l.floor_mut().coins.extend([-7.0, 0.0, 7.0].map(|d| round(12.9, a + d, 0.8)));
    }
    l.floor_mut().camps.push(round(12.95, 175.6, 0.0));
    l.signs.extend([0, 1].map(|player| Sign { lesson: Lesson::Grip, player, pos: round(15.2, 214.0, 3.6), across: Vec3::X }));

    // 한 화면으로 판을 통째로 내려다본다. 북쪽의 두 눈과 거기 닿는 빛이 상태판 밑으로 들어가지 않게 조금 북쪽을 본다. 들어설 때 눈이 문 앞에서 천장까지 오른다.
    let c = |x: f32, y: f32, z: f32| at(MOON, MIDDLE + x, y, z);
    let above = [c(0.0, 29.0, 21.0), c(0.0, 0.0, -0.8)];
    l.both(Vec3::new(west - 1.0, -20.0, -21.0), Vec3::new(east + 1.0, 60.0, 21.0), View::fixed(above[0], above[1]));
    l.floor_mut().reveals.push((MOON, View::glide([c(-10.0, 6.5, 13.5), above[0]], [c(0.0, 3.0, -4.0), above[1]])));
}

/// 고리를 돌리고, 물에 빠진 사람을 건진다.
pub(crate) fn step(w: &mut World) {
    let [west, east] = SPANS[MOON];
    let here = |p: Vec3| (west..east).contains(&p.x);
    if !w.players.iter().flatten().any(|p| here(p.pos)) {
        return;
    }
    let mut dial = std::mem::take(&mut w.level.floor_mut().crystal.moon);
    let t = dial.turned % (2 * (LAP + PAUSE));
    let part = |t: u32| (t.min(LAP) as f32 / LAP as f32).clamp(0.0, 1.0);
    let value = if t < LAP + PAUSE { part(t) } else { 1.0 - part(t - LAP - PAUSE) };
    // 누가 끼면 그 자리에서 기다린다.
    if w.turn(dial.set, value) {
        // 눈 둘이 뜨면 고리가 빨라진다.
        dial.turned += 1 + u32::from((0..4).filter(|&n| awake(w, n)).count() >= 2);
    }
    w.level.floor_mut().crystal.moon = dial;
    let solo = w.solo();
    for p in w.players.iter_mut().flatten().filter(|p| p.active() && here(p.pos) && p.pos.y < POOL) {
        p.safe = round(12.2, 180.0, RADIUS);
        p.catch(solo);
    }
}

/// 한 사람은 가운데의 거울로 고리를 쫓고, 한 사람은 고리를 타고 아직 감긴 눈을 비춘다.
pub(crate) fn bot(b: &Bot) -> Input {
    let (w, p) = (b.w, b.p);
    if b.on(KEY) {
        return b.go(DOORS[1].x, STEP, 0.0);
    }
    let [hub, rider] = light::of(w, MOON).1 else { unreachable!("달의 방에는 거울이 둘이다") };
    let middle = at(MOON, MIDDLE, 0.0, 0.0);
    let far = (p.pos - middle).with_y(0.0).length();
    let first = w.solo() && !hub.faces(rider.glass()) || !w.solo() && b.i == 0;
    if first {
        return if far > 3.0 { b.go(middle.x, 0.0, middle.z) } else { swing(b, hub, rider.glass()) };
    }
    if (p.pos - rider.foot).with_y(0.0).length() > 2.2 {
        return if (RING[0]..RING[1]).contains(&far) && p.ground.is_some() { b.walk(rider.foot) } else { b.go(rider.foot.x, 0.0, rider.foot.z) };
    }
    // 앞의 돌에 가리지 않은 눈 가운데 가장 가까운 것
    let best = (0..4).filter(|&n| !awake(w, n)).filter(|&n| sees(rider.foot, n)).min_by(|&a, &b| eye(a).distance(rider.foot).total_cmp(&eye(b).distance(rider.foot)));
    best.map_or(Input::default(), |n| swing(b, rider, eye(n)))
}

/// 고리의 거울에서 `n`번째 눈까지 돌에 막히지 않는지.
fn sees(foot: Vec3, n: usize) -> bool {
    EYES.into_iter().all(|a| {
        let (from, to, by) = (foot.with_y(0.0), eye(n).with_y(0.0), round(SHADE.0, a, 0.0));
        let part = ((by - from).dot(to - from) / (to - from).length_squared()).clamp(0.0, 1.0);
        (from + (to - from) * part).distance(by) > SHADE.1.z + 0.55
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::floor::GLASS;
    use crate::castle::Place;
    use crate::rpg::{Skill, Ware};

    const IDLE: Input = Input::IDLE;
    const WHO: [&[usize]; 3] = [&[0], &[1], &[0, 1]];

    fn world(who: &[usize]) -> World {
        let mut w = World::new(Level::of(Place::Crystal));
        w.drain = false;
        let camp = w.level.floor_mut().camps.iter().position(|c| (SPANS[MOON][0]..SPANS[MOON][1]).contains(&c.x));
        w.level.floor_mut().camp = camp;
        who.iter().for_each(|&i| w.join(i));
        w.step([IDLE; 2]);
        w
    }

    fn there(w: &World) -> bool {
        w.players.iter().flatten().all(|p| p.pos.x < SPANS[MOON][0] || p.pos.x > SPANS[MOON][1])
    }

    /// 혼자여도 둘이어도 네 눈을 깨우고 나간다. 혼자서 5초 넘게 서서 기다리지 않는다.
    #[test]
    fn the_dial_is_solved_alone_and_together() {
        for who in WHO {
            let mut w = world(who);
            let (mut still, mut most) = ([0; 2], 0);
            while !there(&w) {
                w.step([w.bot(0), w.bot(1)]);
                if std::env::var("SEE").is_ok() && w.tick % 40 == 0 {
                    let l = light::of(&w, MOON).1;
                    println!("{} {:?} 허브 {:.2} {} {} 고리 {:.2} {:?} {:?}", w.tick, w.players.iter().flatten().map(|p| (p.pos - round(0.0, 0.0, 0.0), p.ground.is_some())).collect::<Vec<_>>(), l[0].angle, l[0].off(l[1].glass()), l[1].lit, l[1].angle, l[1].foot - round(0.0, 0.0, 0.0), w.level.floor.as_ref().unwrap().crystal.moon.turned);
                }
                assert!(w.time() < 60 * 100, "{who:?} {:?}", w.players.iter().flatten().map(|p| p.pos).collect::<Vec<_>>());
                for &i in who {
                    let p = w.players[i].as_ref().unwrap();
                    still[i] = if p.held.special || p.pos.distance(p.prev_pos) > 0.03 { 0 } else { still[i] + 1 };
                    most = still[i].max(most);
                }
            }
            println!("달 {who:?} {:.1}초, 가장 길게 선 틱 {most}, 떨어짐 {}", w.time() as f32 / 60.0, w.falls);
            assert!(most < 300, "{who:?} {most}");
        }
    }

    /// 언제 나가고 들어와도 남은 사람이 끝낸다.
    #[test]
    fn leaving_midway_never_stops_the_dial() {
        for (gone, cut) in (0..2).flat_map(|g| (1..14).map(move |c| (g, c * 170))) {
            let mut w = world(&[0, 1]);
            for t in 0.. {
                if t == cut { w.leave(gone) }
                if t == cut + 500 { w.join(gone) }
                w.step([w.bot(0), w.bot(1)]);
                if there(&w) { break }
                assert!(t < 60 * 120, "{gone} {cut}");
            }
        }
    }

    /// 가운데의 빛은 어느 눈에도 바로 닿지 않고, 고리의 거울을 만지지 않으면 문이 열리지 않는다.
    #[test]
    fn the_middle_light_never_reaches_an_eye() {
        let mut w = world(&[0]);
        for a in 0..720 {
            let n = light::of(&w, MOON).0;
            w.level.floor_mut().crystal.lamps[n].angle = (a as f32 / 2.0).to_radians();
            w.level.floor_mut().crystal.lamps[n + 1].angle = 90f32.to_radians();
            w.step([IDLE; 2]);
            let hub = &light::of(&w, MOON).1[0];
            assert!((0..4).all(|k| hub.end.distance(eye(k)) > 1.8), "{a}");
        }
    }

    /// 배울 수 있는 것을 모두 배우고 뛰고 날아도 눈을 깨우지 않고는 방을 나가지 못하고, 떨어지면 가까이로 돌아온다.
    #[test]
    fn nobody_leaves_before_the_four_eyes_wake() {
        for (i, seed) in (0..2).flat_map(|i| (0..12u32).map(move |s| (i, s))) {
            let mut w = world(&[i]);
            w.party.skills = [Skill::Wind, Skill::Water, Skill::Earth, Skill::Fire, Skill::WallKick, Skill::DoubleJump, Skill::Beast, Skill::Hook, Skill::Dash, Skill::Pound].into();
            w.party.wares.push(Ware::Boots);
            let mut dice = seed * 7919 + i as u32 * 31 + 1;
            let mut roll = |n: u32| { dice ^= dice << 13; dice ^= dice >> 17; dice ^= dice << 5; dice % n };
            let mut input = IDLE;
            for t in 0..60 * 40 {
                if t % 14 == 0 {
                    let to = round(roll(19) as f32, roll(360) as f32, 0.0);
                    let p = w.players[i].as_ref().unwrap();
                    let near = light::of(&w, MOON).1.iter().any(|l| light::within(l, p.pos));
                    let pick = [crate::rpg::Element::Wind, crate::rpg::Element::Earth, crate::rpg::Element::Water, crate::rpg::Element::Fire][roll(4) as usize];
                    input = Input { jump: roll(3) > 0, dash: roll(4) == 0, special: !near && roll(3) == 0, spell: roll(4) == 0, other: roll(4) == 0, pick: Some(pick), ..Bot::new(&w, i, p).walk(to) };
                }
                let near = light::of(&w, MOON).1.iter().any(|l| light::within(l, w.players[i].as_ref().unwrap().pos));
                w.step([Input { special: input.special && !near, ..input }; 2]);
                let p = w.players[i].as_ref().unwrap().pos;
                if p.distance(at(GLASS, 28.0, 36.0, 0.0)) < 6.0 {
                    // 들어온 문으로 되돌아 나간 것은 막지 않는다.
                    break;
                }
                assert!((p - round(0.0, 0.0, 0.0)).with_y(0.0).length() < WALL + 0.6 && p.y > -4.0, "{i} {seed} {p}");
            }
        }
    }
}
