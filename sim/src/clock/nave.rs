//! 톱니 현관의 앞쪽: 맞물려 도는 두 큰 톱니.
//!
//! 톱니마다 놋쇠 울타리가 서 있고 한 군데만 트였다. 한 축에 걸려 서로 반대로 돌아, 1P의 태엽은 트인 곳을 서쪽과 동쪽의 뭍에, 2P의 태엽은 두 톱니가 맞물린 가운데에 맞춘다.
//! 그래서 타고, 건너고, 내리는 데 두 태엽이 번갈아 든다. 울타리가 길을 막으므로 멀리 뛰는 재주로는 지나지 못한다.

use std::f32::consts::{PI, TAU};

use glam::{Quat, Vec2, Vec3};

use super::arbor::{self, Arbor, Turn};
use super::halls::{HALL, SPANS, at, blade};
use crate::camera::{Shot, View, Way};
use crate::level::{Block, Lesson, Level, Look, Sign};
use crate::rpg::Event;
use crate::turn::Motion;
use crate::{RADIUS, World};

/// 두 톱니의 가운데(x)와 함께 놓인 z, 반지름.
pub const COGS: [f32; 2] = [20.0, 44.5];
pub const AXIS: f32 = 7.0;
pub const WIDE: f32 = 12.0;
/// 타는 뭍의 끝과 내리는 뭍의 시작.
pub const SHORES: [f32; 2] = [8.0, 56.5];
/// 울타리의 안팎 반지름, 보이는 높이, 트인 각의 절반(도)과 나머지를 나눈 수.
pub const CROWN: ([f32; 2], f32) = ([11.1, 11.8], 5.0);
pub const OPEN: f32 = 25.0;
pub const PANELS: usize = 20;
/// 두 톱니 사이를 막는 벽과, 거기 난 문의 절반 너비.
pub const PINCH: [f32; 2] = [31.4, 33.1];
pub const DOOR: f32 = 4.7;
/// 트인 곳을 반 바퀴 돌리는 틱. 푸는 태엽은 절반이다.
pub const SPIN: u32 = 225;
/// 이 앞까지는 태엽이 닿는다.
pub const REACH: f32 = 77.9;
/// 톱날이 다니는 홈의 절반과 톱날의 반지름.
pub const GROOVE: f32 = 8.2;
pub const TOOTH: f32 = 1.0;

/// 구덩이를 도는 세 발판: 축의 자리, 팔의 길이, 발판의 절반, 한 바퀴의 틱.
pub const HUB: Vec3 = Vec3::new(168.25, 0.2, 2.0);
pub const SPOKE: f32 = 5.2;
pub const PLATE: f32 = 2.1;
pub const ROUND: u32 = 480;
/// 값 하나로 돌 수 있는 바퀴 수. 다 돌면 같은 자리에서 다시 센다. 홀수라야 `Level::sweeps`가 자리를 고루 본다.
const LAPS: u32 = 511;

/// 톱니 현관의 기억. 톱니가 돌아간 자리는 `Floor::sets`에 있다.
#[derive(Clone, Default, Debug)]
pub struct Nave {
    pub arbor: Arbor,
    /// 서쪽과 동쪽 톱니의 벌, 구덩이를 도는 발판의 벌, 톱니의 첫 톱날.
    pub cogs: [usize; 2],
    pub ferry: usize,
    pub blades: usize,
    /// 이번 틱에 돈 만큼.
    pub by: f32,
    /// 태엽이 닿는 데에 한 사람뿐이다. 짝이 멀리 앞서 갔으면 둘이라도 짝의 태엽을 걸 수 있다.
    pub alone: bool,
    /// 두 사람이 마지막으로 탄 톱니. 다른 데 내려서면 잊는다.
    seats: [Option<usize>; 2],
}

fn middle(n: usize) -> Vec3 {
    at(HALL, COGS[n], 0.0, AXIS)
}

/// 값이 0일 때 트인 쪽. 서쪽 톱니는 동쪽이, 동쪽 톱니는 서쪽이 트였다.
pub fn mouth(n: usize) -> Vec3 {
    if n == 0 { Vec3::X } else { Vec3::NEG_X }
}

/// 값이 0일 때 울타리의 `k`번째 쪽이 놓이는 각도. y축을 도는 라디안이고 0이면 동쪽이다.
pub fn panel(n: usize, k: usize) -> f32 {
    let wide = TAU - 2.0 * OPEN.to_radians();
    (if n == 0 { 0.0 } else { PI }) + OPEN.to_radians() + wide * (k as f32 + 0.5) / PANELS as f32
}

pub(super) fn build(l: &mut Level) {
    let v = |x, y, z| at(HALL, x, y, z);
    let west = SPANS[HALL][0];
    // 뭍과 맞물린 자리의 문턱. 둥근 톱니와 곧은 뭍 사이의 틈을 메운다.
    for ([a, b], low) in [([SHORES[0] - 0.4, 9.2], -1.4), (PINCH, -24.0), ([55.3, SHORES[1] + 0.4], -1.4)] {
        l.wall(v(a, low, AXIS - DOOR), v(b, -0.03, AXIS + DOOR), Look::Stage);
    }
    for (from, to, high) in [(-8.0, AXIS - DOOR, 13.0), (AXIS + DOOR, 22.0, 2.6)] {
        l.wall(v(PINCH[0], -24.0, from), v(PINCH[1], high, to), Look::Stage);
        l.wall(v(PINCH[0], high, from), v(PINCH[1], 60.0, to), Look::Unseen);
    }
    for n in 0..2 {
        let (mid, mut blocks) = (middle(n), vec![]);
        // 상자 여섯을 겹쳐 열두모난 판을 만든다.
        let step = PI / 12.0;
        for k in 0..6 {
            blocks.push(l.blocks.len());
            l.blocks.push(Block { center: mid - Vec3::Y * 0.45, half: Vec3::new(WIDE * step.cos(), 0.45, WIDE * step.sin()), rot: Quat::from_rotation_y(step * 2.0 * k as f32), look: Look::Stage });
        }
        let ([inner, outer], _) = CROWN;
        let half = Vec3::new((outer - inner) / 2.0, 30.0, outer * ((PI - OPEN.to_radians()) / PANELS as f32).tan());
        for k in 0..PANELS {
            let rot = Quat::from_rotation_y(panel(n, k));
            blocks.push(l.blocks.len());
            l.blocks.push(Block { center: mid + rot * Vec3::X * (inner + outer) / 2.0 + Vec3::Y * 30.0, half, rot, look: Look::Unseen });
        }
        // 트인 곳은 둘 다 화면 쪽인 남쪽을 지난다.
        let motion = Motion::Turn { at: mid, axis: Vec3::Y, angle: if n == 0 { -PI } else { PI } };
        let set = l.turning(&blocks, motion, v(if n == 0 { 3.5 } else { 61.0 }, 0.0, AXIS));
        l.floor_mut().clock.nave.cogs[n] = set;
    }
    l.floor_mut().clock.nave.blades = l.floor_mut().blades.len();
    for n in 0..2 {
        let (mid, way) = (middle(n) + Vec3::Y, mouth(n) * GROOVE);
        l.floor_mut().blades.push(blade(mid - way, mid + way, 4.4, n as f32 * 0.5, TOOTH));
    }
    l.net([west + SHORES[0], west + SHORES[1]], [-8.0, 22.0], -6.0);

    let hub = v(HUB.x, HUB.y, HUB.z);
    let plates: Vec<usize> = (0..3).map(|k| {
        let rot = Quat::from_rotation_y(TAU * k as f32 / 3.0);
        l.blocks.push(Block { center: hub + rot * Vec3::X * SPOKE - Vec3::Y * 0.3, half: Vec3::new(PLATE, 0.3, PLATE), rot, look: Look::Stage });
        l.blocks.len() - 1
    }).collect();
    l.floor_mut().clock.nave.ferry = l.turning(&plates, Motion::Turn { at: hub, axis: Vec3::Y, angle: TAU * LAPS as f32 }, v(156.5, 0.0, HUB.z));
    l.wall(hub + Vec3::new(-1.3, -14.0, -1.3), hub + Vec3::new(1.3, 5.0, 1.3), Look::Stage);

    for (lesson, player, x, z) in [(Lesson::Turn, 0, 4.0, 0.4), (Lesson::Turn, 1, 26.0, -7.2), (Lesson::Latch, 1, 4.0, 0.4), (Lesson::Latch, 0, 26.0, -7.2)] {
        l.signs.push(Sign { lesson, player, pos: v(x, if x < 8.0 { 3.6 } else { 8.6 }, z), across: Vec3::X });
    }
    // 높은 데서 북동쪽을 비껴 본다. 두 톱니와 양쪽 뭍이 화면을 가로질러, 어디가 트였고 어디로 가는지 한눈에 든다. 타는 뭍에서는 눈이 서쪽 벽 너머에 있어야 벽이 화면을 덮지 않는다.
    // 뭍과 톱니에 갈라져 있어도 화면이 나뉘지 않게 한 구역으로 둔다.
    let aslant = Way::Line(Vec3::new(0.78, 0.0, -0.626).normalize());
    l.both(v(-1.0, -20.0, -30.0), v(SHORES[1] + 1.5, 60.0, 30.0), View::Chase { way: aslant, shot: Shot { back: 11.5, up: 15.0, ahead: 3.0, aim: 0.0, lens: 60.0, solid: false } });
    // 공으로 가시밭을 지날 때는 높은 뒤에서 굽은 벽과 다음 큰 톱니까지 함께 보고, 마지막 큰 톱니는 낮은 눈높이로 스쳐 지난다.
    let ride = |back: f32, up: f32, ahead: f32, lens: f32| View::Chase { way: Way::Line(Vec3::X), shot: Shot { back, up, ahead, aim: 0.6, lens, solid: false } };
    l.both(v(75.0, -20.0, -30.0), v(127.0, 60.0, 30.0), ride(14.5, 14.0, 5.0, 60.0));
    l.both(v(127.0, -20.0, -30.0), v(153.0, 60.0, 30.0), ride(12.0, 6.5, 5.0, 66.0));
    // 톱니를 다 비추고 타는 뭍으로 돌아온다.
    l.floor_mut().reveals.push((HALL, View::track([v(50.0, 13.0, 30.0), v(14.0, 16.0, 27.0)], [v(44.0, 0.0, 6.0), v(16.0, 0.0, 6.0)])));
}

/// 두 톱니가 돌아간 만큼. 0이면 가운데가, 1이면 양쪽 뭍이 이어진다.
pub fn spun(w: &World) -> f32 {
    w.level.floor.as_ref().map_or(0.0, |f| f.sets[f.clock.nave.cogs[0]].value)
}

/// `p`가 딛거나 그 위를 뛰고 있는 톱니.
pub fn aboard(p: Vec3) -> Option<usize> {
    (0..2).find(|&n| (p - middle(n)).with_y(0.0).length() < WIDE && (-0.5..8.0).contains(&p.y))
}

pub(super) fn step(w: &mut World) {
    let v = |x, y, z| at(HALL, x, y, z);
    let hands = arbor::hands(w, [v(-1.0, -8.0, -9.0), v(REACH, 60.0, 23.0)]);
    let here = w.players.iter().flatten().any(|p| w.level.floor.as_ref().is_some_and(|f| f.room(p.pos) == HALL));
    let alone = hands.iter().flatten().count() < 2;
    let nave = &mut w.level.floor_mut().clock.nave;
    let (turn, cogs, ferry) = (nave.arbor.read(hands, alone, SPIN), nave.cogs, nave.ferry);
    (nave.alone, nave.by) = (alone, 0.0);
    if !here {
        return;
    }
    let lap = ROUND * LAPS;
    w.turn(ferry, (w.tick % lap) as f32 / lap as f32);
    let was = cogs.map(|n| w.level.floor_mut().sets[n].value);
    if let Turn::By(by) = turn {
        let goal = (was[0] + by).clamp(0.0, 1.0);
        // 맞물려 있어 한쪽이 걸리면 둘 다 멎는다.
        if goal != was[0] && w.turn(cogs[0], goal) && !w.turn(cogs[1], goal) {
            w.turn(cogs[0], was[0]);
        }
        let now = w.level.floor_mut().sets[cogs[1]].value;
        w.level.floor_mut().clock.nave.by = now - was[1];
        let mesh = v((PINCH[0] + PINCH[1]) / 2.0, 0.6, AXIS);
        if now != was[1] {
            if w.tick.is_multiple_of(10) {
                w.notify(Event::Cue(0), mesh);
            }
            if now == 0.0 || now == 1.0 {
                w.notify(Event::Cue(2), mesh);
            }
        } else if goal != was[0] && w.tick.is_multiple_of(30) {
            w.notify(Event::Cue(6), mesh);
        }
    }
    // 톱날은 제 톱니의 홈을 따라 함께 돈다.
    for n in 0..2 {
        let floor = w.level.floor_mut();
        let set = floor.sets[cogs[n]].clone();
        let Some(blade) = floor.blades.get_mut(floor.clock.nave.blades + n) else { continue };
        let way = mouth(n) * GROOVE;
        [blade.from, blade.to] = [-way, way].map(|off| set.at(set.value, (middle(n) + Vec3::Y + off, Quat::IDENTITY)).0);
    }
    // 트인 데로 떨어진 사람은 뭍이 아니라 타고 있던 톱니로 돌아온다.
    for i in 0..2 {
        let Some(p) = &w.players[i] else { continue };
        let landed = p.active() && p.ground.is_some();
        let on = aboard(p.pos).filter(|_| landed);
        let floor = w.level.floor_mut();
        let seat = &mut floor.clock.nave.seats[i];
        *seat = on.or(seat.filter(|_| !landed));
        if let Some(n) = *seat {
            // 홈에서 비킨, 트인 쪽 가까이다.
            let side = Vec2::new(6.0, if i == 0 { 3.4 } else { -3.4 });
            let set = &floor.sets[cogs[n]];
            let spot = set.at(set.value, (middle(n) + Vec3::new(mouth(n).x * side.x, RADIUS, side.y), Quat::IDENTITY)).0;
            w.players[i].iter_mut().for_each(|p| p.safe = spot);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Input;
    use crate::clock::court::tests::{master, put, solve, wild, world};

    const TEAMS: [&[usize]; 3] = [&[0], &[1], &[0, 1]];

    fn x(w: &World, i: usize) -> f32 {
        w.players[i].as_ref().unwrap().pos.x - SPANS[HALL][0]
    }

    fn across(w: &World) -> bool {
        w.players.iter().flatten().all(|p| p.pos.x > SPANS[HALL][0] + SHORES[1] + 1.0)
    }

    /// 두 톱니를 `value`만큼 돌려 놓는다.
    fn set(w: &mut World, value: f32) {
        let cogs = w.level.floor_mut().clock.nave.cogs;
        for k in 1..=200 {
            w.settle_sets();
            cogs.iter().for_each(|&n| assert!(w.turn(n, value * k as f32 / 200.0)));
        }
    }

    #[test]
    fn every_team_crosses_the_cogs() {
        for who in TEAMS {
            let mut w = world(HALL, who);
            let trip = solve(&mut w, across, None, &format!("{who:?}"));
            println!("{who:?} 톱니 {:.1}초, 가장 오래 손 놓은 {:.1}초, 다침 {} 추락 {}", trip.ticks as f32 / 60.0, trip.idle as f32 / 60.0, trip.hits, w.falls);
            assert!(trip.idle < 5 * 60 && trip.hits == 0 && w.falls == 0 && trip.ticks < 40 * 60, "{who:?} {} {}", trip.idle, trip.hits);
            let trip = solve(&mut w, |w| w.room() != Some(HALL), None, &format!("{who:?} 끝까지"));
            println!("{who:?} 나머지 {:.1}초, 가장 오래 손 놓은 {:.1}초, 다침 {} 추락 {}", trip.ticks as f32 / 60.0, trip.idle as f32 / 60.0, trip.hits, w.falls);
            assert!(trip.idle < 5 * 60 && w.faints == 0, "{who:?} {}", trip.idle);
        }
    }

    #[test]
    fn leaving_the_cogs_midway_strands_no_one() {
        for (i, out) in (0..2).flat_map(|i| (30..1500).step_by(60).map(move |t| (i, t))) {
            for back in [out + 90, out + 420, u32::MAX] {
                let note = format!("{i} {out} {back}");
                let trip = solve(&mut world(HALL, &[0, 1]), across, Some((i, out, back)), &note);
                assert!(trip.idle < 5 * 60, "{note} {}", trip.idle);
            }
        }
    }

    /// 뭍과 톱니 어디에 흩어져 있고 어느 만큼 돌아가 있어도 모두 건넌다. 한 사람이 먼저 멀리 가 버려도 남은 사람은 혼자 건넌다.
    #[test]
    fn the_cogs_go_on_from_anywhere() {
        let spots = [at(HALL, 3.0, 0.0, 5.0), middle(0) + Vec3::Z * 5.0, middle(1) + Vec3::Z * 5.0, at(HALL, 60.0, 0.0, 5.0), at(HALL, 156.0, 0.0, 0.0)];
        for (n, (a, b)) in spots.iter().flat_map(|a| spots.iter().map(move |b| (*a, *b))).enumerate() {
            for spin in [0.0, 0.5, 1.0] {
                let mut w = world(HALL, &[0, 1]);
                master(&mut w);
                set(&mut w, spin);
                put(&mut w, 0, a);
                put(&mut w, 1, b + Vec3::X);
                let trip = solve(&mut w, across, None, &format!("{n} {spin}"));
                assert!(trip.ticks < 60 * 60, "{n} {spin} {}", trip.ticks);
            }
        }
    }

    /// 재주를 다 배우고 날아도 울타리를 지나지 못한다. 트인 곳이 오지 않으면 서쪽 뭍과 두 톱니와 동쪽 뭍은 끊겨 있다.
    #[test]
    fn no_skill_slips_past_the_fences() {
        let mut far = [f32::MIN; 3];
        for (i, seed) in (0..2).flat_map(|i| (1..40u32).map(move |s| (i, s))) {
            // 서쪽 뭍에서는 가운데가 트였을 때, 서쪽 톱니에서는 뭍이 트였을 때, 동쪽 톱니에서는 가운데가 트였을 때.
            for (n, (spin, start, limit)) in [(0.0, at(HALL, 4.0, 0.0, 7.0), 31.6), (1.0, middle(0) + Vec3::Z * 4.0, 32.4), (0.0, middle(1) + Vec3::Z * 4.0, 56.5)].into_iter().enumerate() {
                let mut w = world(HALL, &[i]);
                master(&mut w);
                set(&mut w, spin);
                put(&mut w, i, start);
                let mut dice = seed.wrapping_mul(0x9e37_79b9) | 1;
                let mut input = Input::IDLE;
                for t in 0..900 {
                    if t % 11 == 0 {
                        input = wild(&mut dice);
                        // 대개는 동쪽을 노린다.
                        if dice >> 16 & 3 != 0 { input.stick = crate::castle::walk(&w, i, at(HALL, 60.0, 0.0, 7.0 + (dice >> 20 & 15) as f32 - 7.5)) }
                    }
                    let mut inputs = [Input::IDLE; 2];
                    inputs[i] = input;
                    w.heroes[i].hp = 100.0;
                    w.step(inputs);
                    far[n] = far[n].max(x(&w, i));
                    assert!(x(&w, i) < limit, "{n} {i} {seed} {t} {}", w.players[i].as_ref().unwrap().pos);
                }
            }
        }
        // 막은 데까지는 가 보았다.
        assert!(far[0] > 20.0 && far[1] > 29.0 && far[2] > 54.0, "{far:?}");
    }

    /// 도는 동안 트인 데로 걸어 나가 떨어져도 타고 있던 톱니로 돌아온다.
    #[test]
    fn whoever_walks_out_of_the_mouth_comes_back_to_the_cog() {
        for (i, n) in (0..2).flat_map(|i| (0..2).map(move |n| (i, n))) {
            let mut w = world(HALL, &[i]);
            w.party.skills.push(crate::rpg::Skill::Pound);
            set(&mut w, 0.5);
            put(&mut w, i, middle(n) + Vec3::new(2.5, 0.0, 6.0));
            (0..5).for_each(|_| w.step([Input::IDLE; 2]));
            let mut low: f32 = 0.0;
            for _ in 0..600 {
                let mut inputs = [Input::IDLE; 2];
                let p = w.players[i].as_ref().unwrap();
                low = low.min(p.pos.y);
                if low > -1.0 { inputs[i].stick = crate::castle::walk(&w, i, middle(n) + Vec3::Z * 20.0) }
                w.step(inputs);
            }
            let p = w.players[i].as_ref().unwrap();
            assert!(low < -3.0 && p.active() && aboard(p.pos) == Some(n), "{i} {n} {low} {}", p.pos);
        }
    }

    /// 두 톱니는 늘 반대로 똑같이 돌고, 트인 곳은 뭍이나 가운데에서만 길과 만난다.
    #[test]
    fn the_mouths_meet_the_ways() {
        let mut w = world(HALL, &[0, 1]);
        for (value, ways) in [(0.0, [Vec3::X, Vec3::NEG_X]), (0.5, [Vec3::Z, Vec3::Z]), (1.0, [Vec3::NEG_X, Vec3::X])] {
            for n in 0..2 {
                let set = &w.level.floor_mut().clone().sets[w.level.floor_mut().clock.nave.cogs[n]];
                let way = set.at(value, (middle(n) + mouth(n), Quat::IDENTITY)).0 - middle(n);
                assert!(way.distance(ways[n]) < 0.01, "{n} {value} {way}");
            }
        }
    }
}
