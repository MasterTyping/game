//! 방 1 "천장 위"(y 64 → 42). 3층 본당의 둥근 천장 위를 걸어 통의 윗문으로 떨어지고, 아랫문으로 나와 고리에 닿는다.
//!
//! 통은 옛 석공의 답차다. 두 닻을 함께 눌러 두 번 굴리면 감개가 밧줄을 감아 아랫문의 창살을 끌어 내린다. 구르는 일은 `World::step_drum`이 하고, 여기서는 짝이 쉴 때의 걸쇠와 화면과 소리를 맡는다.

use std::sync::LazyLock;

use glam::Vec3;

use super::{ATTIC, AXIS, along, begin, cross, curve, end, lane, line, spot, stairs};
use crate::camera::{Shot, View, Way};
use crate::heart::drum;
use crate::level::{Level, Look};
use crate::story::Speaker::{One, Two};
use crate::story::{Line, say, tease};
use crate::{Event, Input, SOLO_PLATE_TICKS, World};

/// 이 방의 장치가 기억하는 것.
#[derive(Clone, Default, Debug)]
pub struct Works {
    /// 닻마다 사람이나 돌기둥이 이어서 누르고 있는 틱.
    pub held: [u32; 2],
    /// 지난 틱에 통이 구른 횟수와 틱.
    was: (u32, u32),
    /// 내려선 사람에게 두 닻을 한 화면에 비추었는지와, 둘이 셋에 밟자고 말했는지.
    shown: bool,
    counted: bool,
}

/// 이 방의 알림. 걸쇠가 닻을 물고, 멈춤쇠가 풀리고, 돌짐이 덜컹거리고, 통이 내려앉고, 창살이 바닥에 박힌다.
pub mod cue {
    pub const LATCH: u8 = 8;
    pub const LOOSE: u8 = 9;
    pub const RATTLE: u8 = 10;
    pub const SEAT: u8 = 11;
    pub const SUNK: u8 = 12;
}

/// 둘이어도 닻 하나가 이만큼 눌려 있으면 걸쇠가 물어, 내려와도 혼자일 때만큼 남는다. 쉬는 짝이 길을 막지 않는다.
pub const HELP: u32 = 180;

/// 통에 함께 내려선 둘과, 처음 구르고 난 둘의 말.
const COUNT: &[Line] = &[say(Two, "셋에 밟자.")];
const TEASED: &[Line] = &[tease(One, "둘에 밟을 뻔했다.")];

/// 다락과 아랫길의 높이, 길의 반폭: 궁륭의 등, 골에 걸친 널, 아랫길.
pub const HIGH: f32 = 64.0;
pub const LOW: f32 = 42.0;
pub const HALF: [f32; 3] = [3.0, 0.8, 2.4];
/// 궁륭의 수, 가운데가 가라앉은 깊이, 사이의 골.
pub const VAULTS: usize = 5;
pub const SAG: f32 = 1.0;
pub const GAP: f32 = 3.5;
/// 본당이 내려다보이는 구멍의 각과 반지름.
pub const HOLE: [f32; 2] = [193.0, 51.0];
/// 그 구멍으로 보이는 본당 바닥의 높이.
pub const FLOOR: f32 = 48.0;
/// 통의 서쪽 끝 바닥의 가운데. 아성의 가운데에서 잰다.
pub const WEST: Vec3 = Vec3::new(-15.0, LOW, 57.5);
/// 두 닻의 번호. 이 방은 10..20을 쓴다.
pub const SPIN: usize = 10;
const TOP: [[f32; 2]; 11] = [[145.0, 35.2], [152.0, 42.5], [163.0, 48.5], [175.0, 48.0], [187.0, 42.5], [199.0, 41.0], [211.0, 46.0], [222.0, 52.0], [234.0, 56.0], [245.0, 59.0], [255.4, 59.4]];
const DOWN: [[f32; 2]; 7] = [[250.5, 63.0], [244.5, 62.5], [239.0, 57.0], [233.5, 54.0], [228.0, 51.0], [222.5, 43.0], [215.0, 36.0]];

/// 다락의 길. 궁륭마다 가운데가 가라앉고 골에서는 반듯하다.
pub static UPPER: LazyLock<Vec<Vec3>> = LazyLock::new(|| {
    let flat = curve(&TOP.map(|[a, r]| spot(ATTIC, r, a, HIGH)), 12);
    let long = length(&flat);
    let mut s = 0.0;
    (0..flat.len()).map(|n| {
        s += if n > 0 { flat[n].distance(flat[n - 1]) } else { 0.0 };
        flat[n] - Vec3::Y * SAG * vault(s, long).map_or(0.0, |u| (u * std::f32::consts::PI).sin().powi(2))
    }).collect()
});

fn length(road: &[Vec3]) -> f32 {
    road.windows(2).map(|p| p[0].distance(p[1])).sum()
}

/// 길을 `s`만큼 간 데가 궁륭의 등이면 그 위에서의 0..1, 골이면 `None`.
fn vault(s: f32, long: f32) -> Option<f32> {
    let wide = (long - GAP * (VAULTS - 1) as f32) / VAULTS as f32;
    let at = s.rem_euclid(wide + GAP);
    (at < wide).then_some(at / wide)
}

/// 다락의 길을 궁륭의 등과 그 사이의 골로 나눈 토막. 골이면 `true`다.
pub static BAYS: LazyLock<Vec<(bool, Vec<Vec3>)>> = LazyLock::new(|| {
    let long = length(&UPPER);
    let (mut bays, mut s): (Vec<(bool, Vec<Vec3>)>, f32) = (vec![], 0.0);
    for pair in UPPER.windows(2) {
        let far = pair[0].distance(pair[1]);
        let gap = vault(s + far / 2.0, long).is_none();
        match bays.last_mut().filter(|b| b.0 == gap) {
            Some(bay) => bay.1.push(pair[1]),
            None => bays.push((gap, pair.to_vec())),
        }
        s += far;
    }
    bays
});

/// 아랫문에서 고리까지.
pub static LOWER: LazyLock<Vec<Vec3>> = LazyLock::new(|| {
    let from = [AXIS[ATTIC] + WEST + Vec3::X * 2.0, AXIS[ATTIC] + WEST];
    curve(&from.into_iter().chain(DOWN.map(|[a, r]| spot(ATTIC, r, a, LOW))).collect::<Vec<_>>(), 10)
});

pub static LINES: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| {
    // 윗문에서 떨어진 사람은 돌아서서 그 밑의 아랫문으로 나간다.
    let west = AXIS[ATTIC] + WEST;
    let mut road = UPPER.clone();
    road.extend([west + Vec3::new(4.0, HIGH - LOW, -0.4), west + Vec3::new(9.0, 0.0, 0.0)]);
    road.extend(LOWER.iter().copied());
    vec![line(road)]
});

pub(super) fn enter() -> (Vec3, Vec3) {
    begin(&LINES[0][0])
}

pub(super) fn out() -> (Vec3, Vec3) {
    end(&LINES[0][0])
}

pub(crate) fn camps() -> Vec<Vec3> {
    vec![UPPER[10], LOWER[63]]
}

pub(crate) fn lanterns() -> Vec<Vec3> {
    vec![super::beside(&UPPER, 2.4)[7], super::beside(&LOWER, -1.9)[60]]
}

pub(crate) fn lamps() -> Vec<Vec3> {
    // 골에는 등을 세울 데가 없다.
    let long = length(&UPPER);
    let wide = (long - GAP * (VAULTS - 1) as f32) / VAULTS as f32;
    let part = |s: f32| UPPER.iter().scan((0.0, UPPER[0]), |a, p| { a.0 += p.distance(a.1); a.1 = *p; Some((a.0, *p)) }).position(|(at, _)| at >= s).unwrap_or(UPPER.len() - 1).max(1);
    let high = (0..VAULTS).flat_map(|n| [0.24, 0.72].map(|u| (n as f32 * (wide + GAP) + wide * u, if u < 0.5 { 2.5 } else { -2.5 }))).map(|(s, by)| super::beside(&UPPER, by)[part(s)]);
    high.chain(along(&LOWER, 8.6, 2.0)).collect()
}

const SHOT: Shot = Shot { back: 9.0, up: 3.4, ahead: 5.0, aim: 1.0, lens: 62.0, solid: true };

pub(crate) fn level(l: &mut Level) {
    for (gap, road) in &*BAYS {
        lane(l, road, HALF[usize::from(*gap)]);
    }
    lane(l, &LOWER[10..], HALF[2]);
    drum::build(l, AXIS[ATTIC] + WEST, SPIN);
    // 동쪽 끝의 닻에 선 사람의 등 뒤로 눈이 벽을 지나 물러서게 한다. 그동안 그림은 그 벽을 걷는다. 창살 바로 앞에 세운 벽이다.
    let east = l.floor_mut().drum.as_ref().map_or(0, |d| d.bars.0 - 1);
    l.blocks[east].look = Look::Unseen;
    // 떨어지는 동안에는 뒤의 벽에 부딪히지 않게 조금씩 다가간다.
    let west = AXIS[ATTIC] + WEST;
    l.shot(west + Vec3::new(-3.0, 8.0, -14.0), west + Vec3::new(drum::LONG, 40.0, 14.0), View::Chase { way: Way::Road(&LINES[0][0]), shot: Shot { back: 6.0, up: 1.8, ..SHOT } });
    // 아랫문을 나선 다음에도 문틀에 부딪히지 않게 조금씩 다가간다.
    l.shot(west + Vec3::new(-14.0, -2.0, -8.0), west + Vec3::new(1.0, 8.0, 8.0), View::Chase { way: Way::Road(&LINES[0][0]), shot: Shot { back: 6.0, up: 2.0, ..SHOT } });
    // 통 속에서는 늘 서쪽 벽의 감개와 밧줄과 창살을 본다. 방은 돌고 화면은 돌지 않는다. 문 너머의 점을 향하므로 앞만 눌러도 벽을 따라 문에 닿는다.
    l.shot(west + Vec3::new(-0.6, -2.0, -14.0), west + Vec3::new(drum::LONG, 8.0, 14.0), View::Chase { way: Way::Hub(west - Vec3::X * 20.0), shot: Shot { back: 9.0, up: 6.5, ahead: 5.0, aim: 2.4, lens: 68.0, solid: true } });
    stairs(l, ATTIC, &LINES, SHOT);
    // 본당으로 꺼진 구멍과 그 너머 통의 윗문에 걸린 작업등을 한 화면에 보고, 걸어갈 널길을 거슬러 등 뒤로 온다.
    let at = UPPER[10];
    let back = (UPPER[11] - UPPER[9]).with_y(0.0).normalize();
    l.floor_mut().reveals.push((ATTIC, View::Rail { run: [Vec3::ZERO; 2], eye: [AXIS[ATTIC] + Vec3::new(-50.0, HIGH + 4.6, -2.0), at - back * 6.4 + Vec3::Y * 3.4], look: [AXIS[ATTIC] + Vec3::new(-50.6, HIGH - 2.0, 32.6), at + back * 9.0 + Vec3::Y], lens: 56.0 }));
}

/// 통의 윗문에서 떨어지는 것은 길이라 받지 않는다.
pub(super) fn plunges(p: Vec3) -> bool {
    let off = p - AXIS[ATTIC] - WEST;
    (-0.5..drum::LONG).contains(&off.x) && off.z.abs() < drum::HALF + 1.0
}

/// 통 속에 내려선 사람인지. 윗문에서 떨어지는 동안은 아니다.
pub(super) fn within(p: Vec3) -> bool {
    plunges(p) && p.y < AXIS[ATTIC].y + HIGH - 4.0
}

fn drum(w: &World) -> Option<&drum::Drum> {
    w.level.floor.as_ref()?.drum.as_ref()
}

pub(crate) fn step(w: &mut World) {
    // 통을 지난 이정표에서 이어 하면 다 구른 채로 있다.
    if w.level.floor.as_ref().is_some_and(|f| f.camp >= Some(3)) && drum(w).is_some_and(|d| d.turned == 0 && d.ticks == 0) {
        drum::settle(&mut w.level);
        w.level.floor_mut().fort.attic.was = (drum::TURNS, 0);
    }
    latch(w);
    roll(w);
    cross(w, ATTIC);
}

/// 둘 가운데 하나가 쉬어도 남은 사람이 두 닻을 차례로 누를 수 있게, 오래 눌린 닻은 걸쇠가 문다.
fn latch(w: &mut World) {
    let Some(spots) = drum(w).and_then(|d| d.anchors()) else {
        w.level.floor_mut().fort.attic.held = [0; 2];
        return;
    };
    let post = w.level.floor.as_ref().and_then(|f| f.spells.pillar.as_ref()).map(|p| p.foot + Vec3::Y * 0.5);
    let pressed = spots.map(|at| w.players.iter().flatten().any(|p| p.ground.is_some() && crate::on_plate(p.pos, at)) || post.is_some_and(|p| crate::on_plate(p, at)));
    let (tick, solo) = (w.tick, w.solo());
    for n in 0..2 {
        let held = &mut w.level.floor_mut().fort.attic.held[n];
        *held = if pressed[n] { *held + 1 } else { 0 };
        let held = *held;
        if !solo && held >= HELP {
            w.level.switches.iter_mut().filter(|s| s.group == SPIN && s.pos == spots[n]).for_each(|s| s.on_until = tick + SOLO_PLATE_TICKS);
        }
        // 혼자면 밟자마자 걸쇠가 문다.
        if held == if solo { 1 } else { HELP } {
            w.notify(Event::Cue(cue::LATCH), spots[n]);
        }
    }
}

/// 통이 구르기 시작하고 구르고 멎는 순간마다 알리고, 구르는 동안 통 전체와 창살을 한 화면에 비춘다.
fn roll(w: &mut World) {
    let Some((turned, ticks)) = drum(w).map(|d| (d.turned, d.ticks)) else { return };
    let was = std::mem::replace(&mut w.level.floor_mut().fort.attic.was, (turned, ticks));
    let west = AXIS[ATTIC] + WEST;
    let fort = &w.level.floor.as_ref().expect("층 안이다").fort.attic;
    let (shown, counted) = (fort.shown, fort.counted);
    let all = turned == 0 && ticks == 0 && w.players.iter().flatten().all(|p| within(p.pos));
    // 곧장 닻으로 갈라지기 전에, 떨어지는 동안 말한다.
    if all && !counted && !w.solo() {
        super::tale::call(w, COUNT);
        w.level.floor_mut().fort.attic.counted = true;
    }
    let wide = View::Rail { run: [Vec3::ZERO, Vec3::X], eye: [WIDE, WIDE - 2.0].map(|x| west + Vec3::new(x, drum::HALF, 0.0)), look: [west + Vec3::Y * 6.0; 2], lens: 50.0 };
    // 내려서면 한 닻은 등 뒤에 있다. 모두 바닥에 닿을 무렵 한 번 두 닻과 창살을 한 화면에 비춘다. 뛰고 있어도 적도 낭떠러지도 없는 데라 `moment`처럼 발이 닿기를 기다리지 않는다.
    if all && !shown && !w.calm && w.reveal.is_none() && w.players.iter().flatten().all(|p| p.pos.y < west.y + 6.0) {
        w.reveal = Some((wide, 0, [FIRST; 2]));
        w.level.floor_mut().fort.attic.shown = true;
        w.cameras.iter_mut().for_each(|c| c.cut = true);
    }
    if ticks > 0 && was.1 == 0 {
        // 속에 세운 기둥과 줄다리는 방과 함께 구르지 못하고 무너진다.
        w.level.floor_mut().spells.crumble();
        w.notify(Event::Cue(cue::LOOSE), west + Vec3::new(1.0, drum::HALF, 0.0));
        // 두 닻을 비추던 화면이 남아 있으면 구르는 화면이 잇는다.
        w.reveal = w.reveal.filter(|r| r.2 != [FIRST; 2]);
        // 눈이 동쪽 벽을 뚫고 미끄러지지 않게 자르고 들어가고 자르고 나온다. 보는 쪽은 같다.
        let shown = w.moment(wide, WATCH);
        w.cameras.iter_mut().for_each(|c| c.cut |= shown);
    }
    if w.reveal.is_some_and(|r| [[WATCH; 2], [FIRST; 2]].contains(&r.2) && r.1 + 2 >= r.2[0]) {
        w.reveal = None;
        w.cameras.iter_mut().for_each(|c| c.cut = true);
    }
    if ticks > 0 && ticks % 34 == 20 {
        let side = if ticks % 68 == 20 { 6.0 } else { -6.0 };
        w.notify(Event::Cue(cue::RATTLE), west + Vec3::new(8.0 + ticks as f32 / 12.0, 2.0, side));
    }
    if was.1 > 0 && ticks == 0 {
        w.notify(Event::Cue(cue::SEAT), west + Vec3::new(drum::LONG / 2.0, 0.0, 0.0));
        if turned == drum::TURNS {
            w.notify(Event::Cue(cue::SUNK), west - Vec3::X * 1.2);
        } else if counted && !w.solo() {
            super::tale::call(w, TEASED);
        }
    }
}

/// 구르는 통을 통째로 비추는 눈이 서쪽 벽에서 떨어진 거리. 통의 동쪽 벽 밖이라, 그림은 그동안 그 벽을 걷는다.
pub const WIDE: f32 = 52.0;
/// 그 화면이 머무는 틱. 내려앉아 다음 두 닻이 켜진 것까지 본다.
const WATCH: u32 = drum::TURN + 50;
/// 내려선 사람에게 두 닻을 비추는 틱.
const FIRST: u32 = 100;

pub(crate) fn bot(w: &World, i: usize) -> Option<Input> {
    let p = w.players[i].as_ref()?;
    within(p.pos).then(|| crate::heart::bot::drum(w, i))
}

/// 통 속에서 닻을 눌러야 하는 사람.
#[cfg(test)]
pub(crate) fn waits(w: &World, i: usize) -> bool {
    drum(w).is_some_and(|d| d.turned < drum::TURNS || d.ticks > 0) && w.players[i].as_ref().is_some_and(|p| within(p.pos))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rooms::Bot;
    use crate::keep::tests::{ALL, hides, places, run, wake};
    use crate::RADIUS;
    use glam::Vec2;

    fn west() -> Vec3 {
        AXIS[ATTIC] + WEST
    }

    /// 통의 바닥 `x`, `z`에 세운다.
    fn stand(w: &mut World, i: usize, x: f32, z: f32) {
        let from = west() + Vec3::new(x, 9.0, z);
        let down = w.level.ground_below(from).expect("통의 바닥이 있다").dist;
        w.players[i].as_mut().unwrap().seat(from - Vec3::Y * (down - RADIUS), Vec3::NEG_X);
    }

    /// 통이 `turned`번 구를 때까지 두 닻을 켜 두고 기다린다.
    fn force(w: &mut World, turned: u32, press: impl Fn(&World, usize) -> Input) {
        for _ in 0..drum::TURN + 90 {
            let tick = w.tick;
            if drum(w).unwrap().turned < turned && drum(w).unwrap().ticks == 0 {
                w.level.switches.iter_mut().filter(|s| s.group == SPIN).for_each(|s| s.on_until = tick + 5);
            }
            w.step([press(w, 0), press(w, 1)]);
        }
    }

    /// 혼자여도(누구로든) 둘이어도 두 번 굴리고 나간다. 창살은 그때에만 내려가고, 5초 넘게 서서 기다리지 않는다.
    #[test]
    fn both_anchors_roll_it_twice() {
        for who in ALL {
            let mut w = wake(who, 2, 0.0);
            let (mut still, mut most, mut rolled, mut cues) = ([0; 2], 0, 0, vec![]);
            while w.room() == Some(ATTIC) {
                w.step([w.bot(0), w.bot(1)]);
                assert!(w.time() < 60 * 60, "{who:?} {:?}", places(&w));
                let d = drum(&w).unwrap();
                rolled = rolled.max(d.turned);
                let top = w.level.blocks[d.bars.0].center.y - west().y + w.level.blocks[d.bars.0].half.y;
                assert!(d.turned == drum::TURNS || d.turned == 1 && d.ticks > 0 || top > drum::DOOR[1] - 0.01, "{top}");
                cues.extend(w.notices.iter().filter_map(|n| match n.event { Event::Cue(c @ 8..16) => Some(c), _ => None }));
                for &i in who {
                    let p = w.players[i].as_ref().unwrap();
                    still[i] = if p.pos.distance(p.prev_pos) > 0.03 { 0 } else { still[i] + 1 };
                    most = still[i].max(most);
                }
            }
            println!("천장 위 {who:?} {:.1}초, 가장 길게 선 틱 {most}", w.time() as f32 / 60.0);
            assert!(rolled == 2 && most < 300 && w.falls == 0, "{who:?} {rolled} {most} {}", w.falls);
            cues.dedup();
            assert!([cue::LOOSE, cue::RATTLE, cue::SEAT, cue::SUNK].iter().all(|c| cues.contains(c)), "{cues:?}");
        }
    }

    /// 짝이 어디서 쉬어도, 한 사람이 닻을 3초 누르고 있으면 걸쇠가 물어 혼자 두 번 굴린다.
    #[test]
    fn an_idle_partner_holds_nobody() {
        for (idle, inside) in [(0, true), (1, true), (0, false), (1, false)] {
            let mut w = wake(&[0, 1], 2, 0.0);
            if inside {
                stand(&mut w, idle, 14.0, -9.0);
            }
            for turn in 0..drum::TURNS {
                for n in 0..2 {
                    let Some(spots) = drum(&w).unwrap().anchors() else { break };
                    w.players[1 - idle].as_mut().unwrap().seat(spots[n] + Vec3::Y * (RADIUS + 0.02), Vec3::NEG_X);
                    let over = |w: &World| drum(w).is_some_and(|d| d.ticks > 0) || n == 0 && w.level.floor.as_ref().unwrap().fort.attic.held[0] > HELP;
                    assert!(run(&mut w, HELP + 30, |_, _| Input::IDLE, over), "{idle} {inside} {turn} {n}");
                }
                assert!(run(&mut w, drum::TURN + 30, |_, _| Input::IDLE, |w| drum(w).is_some_and(|d| d.ticks == 0)), "{idle} {turn}");
                (0..60).for_each(|_| w.step([Input::IDLE; 2]));
            }
            assert_eq!(drum(&w).unwrap().turned, drum::TURNS, "{idle} {inside}");
        }
    }

    /// 구르는 통의 어디에 서 있든, 가만히 있든 마구 움직이든, 돌짐과 벽 사이에 끼이거나 통 밖으로 새지 않고 다치지도 않는다.
    #[test]
    fn nobody_is_crushed() {
        std::thread::scope(|all| (0..3).for_each(|part| drop(all.spawn(move || {
            for k in (part..30).step_by(3) {
                for wild in [false, true] {
                    let mut w = wake(&[0, 1], 2, 0.0);
                    let spot = |n: usize| (1.6 + 4.5 * (n % 7) as f32, [-11.4, -6.0, 0.4, 5.8, 11.4][n % 5]);
                    (0..2).for_each(|i| stand(&mut w, i, spot(k + i * 3).0, spot(k + i * 3).1));
                    let hp = w.heroes.each_ref().map(|h| h.hp);
                    for turned in 1..=drum::TURNS {
                        let press = move |w: &World, i: usize| {
                            let n = (w.tick / 14).wrapping_mul(7919).wrapping_add((k + i * 5) as u32 * 104_729);
                            if wild && drum(w).unwrap().turned < drum::TURNS { Input { stick: Vec2::from_angle(n as f32), jump: n % 3 > 0, dash: n % 5 == 0, spell: n % 7 == 0, ..Input::IDLE } } else { Input::IDLE }
                        };
                        force(&mut w, turned, press);
                        let d = drum(&w).unwrap();
                        assert!(d.turned >= turned, "{k} {wild}");
                        for (i, p) in w.players.iter().flatten().enumerate() {
                            let off = p.pos - west();
                            assert!(p.active() && (-0.8..drum::LONG).contains(&off.x) && off.z.abs() < drum::HALF && (0.0..2.0 * drum::HALF).contains(&off.y), "{k} {wild} {turned} {i} {off}");
                            // 허리의 등은 가만히 있어도 조금씩 준다.
                            assert!(w.heroes[i].hp > hp[i] - 15.0, "{k} {wild} {turned} {i} {}", w.heroes[i].hp);
                            assert!(!w.level.blocks.iter().any(|b| b.solid() && b.push_out(p.pos, RADIUS - 0.2).is_some()), "{k} {wild} {turned} {i} {off}가 덩어리에 박혔다");
                        }
                        if drum(&w).unwrap().turned == drum::TURNS {
                            break;
                        }
                    }
                }
            }
        }))));
    }

    /// 두 번 다 구르기 전에는 무엇을 세우고 뛰고 대시해도 아랫문의 창살을 지나지 못한다.
    #[test]
    fn no_gate_can_be_jumped() {
        for seed in 0..12u32 {
            let mut w = wake(&[0, 1], 2, 0.0);
            (0..2).for_each(|i| stand(&mut w, i, 3.0, 1.6 * i as f32 - 0.8));
            let mut next = seed * 7919 + 3;
            let mut now = [Input::IDLE; 2];
            for t in 0..1500 {
                if t % 9 == 0 {
                    now = [0, 1].map(|i| {
                        next = next.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                        let n = next >> 16;
                        let goal = Bot::new(&w, i, w.players[i].as_ref().unwrap()).walk(west() + Vec3::new(-6.0, 0.0, (n % 9) as f32 - 4.0));
                        Input { jump: n & 1 > 0, dash: n & 6 == 0, spell: n & 24 == 0, attack: n & 96 == 0, other: n & 384 == 0, roll: n & 1536 == 0, ..goal }
                    });
                }
                w.step(now);
                for p in w.players.iter().flatten().filter(|p| p.active()) {
                    assert!(p.pos.x > west().x - 1.2 || p.pos.y > west().y + 14.0, "{seed} {t} {:?}", places(&w));
                }
            }
            assert_eq!(drum(&w).unwrap().turned, 0);
        }
    }

    /// 지름길처럼 보이는 구멍 곁에서 앞만 눌러도, 길의 어느 쪽에 붙어 가도 빠지지 않는다.
    #[test]
    fn the_hole_never_swallows_forward() {
        for off in [-2.6, -1.4, 0.0, 1.4, 2.6] {
            let mut w = wake(&[0], 2, 0.0);
            let from = super::super::beside(&UPPER, off)[40];
            w.players[0].as_mut().unwrap().seat(from + Vec3::Y * (RADIUS + 0.1), Vec3::Z);
            w.cut_cameras();
            assert!(run(&mut w, 900, |w, i| if i > 0 { Input::IDLE } else { super::super::forward(w, 0) }, |w| within(w.players[0].as_ref().unwrap().pos)), "{off} {:?}", places(&w));
            assert_eq!(w.falls, 0, "{off}");
        }
    }

    /// 내려서면 두 닻이 한 화면에 함께 나오고, 둘이면 "셋에 밟자."가 "둘에 밟을 뻔했다."보다 먼저 나온다. 동쪽 끝의 닻에 서도 몸이 화면 안에 든다.
    #[test]
    fn landing_shows_both_anchors() {
        for who in ALL {
            let mut w = wake(who, 2, 0.0);
            let (mut shown, mut said) = (false, vec![]);
            while drum(&w).unwrap().turned == 0 {
                w.step([w.bot(0), w.bot(1)]);
                assert!(w.time() < 60 * 60, "{who:?} {:?}", places(&w));
                let pose = w.cameras[who[0]].pose();
                shown |= w.reveal.is_some() && drum(&w).unwrap().anchors().is_some_and(|a| a.into_iter().all(|at| pose.frames(at)));
                said.extend(w.call().map(|l| l.0.text));
            }
            (0..30).for_each(|_| { w.step([Input::IDLE; 2]); said.extend(w.call().map(|l| l.0.text)); });
            said.dedup();
            assert!(shown, "{who:?}");
            assert_eq!(said, if who.len() > 1 { vec![COUNT[0].text, TEASED[0].text] } else { vec![] });
        }
        for x in [24.0, 28.5] {
            let mut w = wake(&[0], 2, 0.0);
            stand(&mut w, 0, x, -6.0);
            w.level.floor_mut().fort.attic.shown = true;
            w.cut_cameras();
            w.reveal = None;
            (0..90).for_each(|_| w.step([Input::IDLE; 2]));
            let (pose, p) = (w.cameras[0].pose(), w.players[0].as_ref().unwrap().pos);
            assert!(pose.frames(p - Vec3::Y * RADIUS) && pose.eye.distance(p) > 8.0, "{x} {:?}", pose.eye - west());
        }
    }

    /// 통 속에서는 구르는 동안에도 사람이 가리지 않고, 구를 때마다 모두가 한 화면에 담긴다. 흔들림이 적은 설정에서는 제 화면 그대로다.
    #[test]
    fn the_drum_hides_nobody() {
        for (who, calm) in ALL.into_iter().flat_map(|who| [(who, false), (who, true)]) {
            let mut w = wake(who, 2, 0.0);
            w.calm = calm;
            let (mut all, mut hidden, mut wide) = (0, 0, 0);
            while w.room() == Some(ATTIC) {
                w.step([w.bot(0), w.bot(1)]);
                for &i in who.iter().filter(|&&i| within(w.players[i].as_ref().unwrap().pos)) {
                    all += 1;
                    wide += u32::from(w.reveal.is_some());
                    hidden += u32::from(w.reveal.is_none() && hides(&w, i).is_some());
                }
            }
            println!("통 {who:?} {calm} {all}틱, 가림 {hidden}, 넓은 화면 {wide}");
            assert!(hidden * 20 < all && (wide > 0) != calm, "{who:?} {calm} {hidden}/{all} {wide}");
        }
    }
}
