//! 방 5 "밑둥"(y 0). 갱의 바로 밑, 물 고인 저수조에 네 군데로 남은 첫 성의 기초다. 자리와 크기는 옛 `heart/isles.rs`의 것 그대로다.
//!
//! 그렝이가 쐐기를 뽑으면 딛던 데가 물로 내려앉고, 천장에 매달아 둔 널다리가 물속에 선 버팀틀 위로 내려온다. 켜진 작업등이 다음 자리다. 가운데의 고리는 처음부터 사슬에 매인 채 물에 잠겨 있다가 마지막에 끌려 올라온다.
//! 이기면 천장의 들창에서 두레박이 동쪽 단으로 내려온다.

use glam::Vec3;

use super::{AXIS, CELLAR, FOOT, around, turn};
use crate::camera::{Shot, View, Way};
use crate::heart::isles::{self, BRIDGES, GATE, PEACE};
use crate::level::{Block, Level, Look};
use crate::rooms::Bot;
use crate::rpg::Event;
use crate::works::Deed;
use crate::{Input, World};

/// 이 방의 장치가 기억하는 것.
#[derive(Clone, Default, Debug)]
pub struct Works {
    /// 자리마다의 작업등이 켜진 정도(0~1).
    pub lit: [f32; 4],
    /// 두레박이 내려온 정도(0~1).
    pub bucket: f32,
    /// 다리가 앉은 뒤 매단 줄이 천장으로 걷힌 정도(0~1). 다리의 번호로 센다.
    pub reeled: [f32; BRIDGES.len()],
    /// 조각마다 지난 틱에 옮겨 가 있던 정도. 무대가 깨기 전에는 비었다.
    was: Vec<f32>,
}

/// 알림의 번호. 쐐기가 뽑혀 바닥이 갈라짐, 무너져 물에 빠짐, 매단 다리의 줄이 풀림, 다리가 버팀틀에 앉음, 고리가 물에서 올라옴, 작업등이 켜짐, 두레박이 내려와 닿음.
pub const CRACK: u8 = 40;
pub const PLUNGE: u8 = 41;
pub const LOWER: u8 = 42;
pub const SEAT: u8 = 43;
pub const HAUL: u8 = 44;
pub const KINDLE: u8 = 45;
pub const LAND: u8 = 46;

/// 주춧돌 동쪽 단의 두레박. 여기까지 오면 층이 끝난다.
pub const EXIT: f32 = AXIS[FOOT].x + 20.0;
/// 두레박이 내려앉는 데. 아성의 가운데에서 잰다.
pub const BUCKET: Vec3 = Vec3::new(GATE[0].x + 1.5, 0.0, 0.0);
/// 싸움의 몸이 땅을 걸을 때 그 가운데의 높이. 몸의 반지름과 같다.
pub const STANCE: f32 = 1.5;
/// 저수조의 벽 안쪽과 바닥, 그 벽에서 문까지 내민 버팀벽의 북쪽과 남쪽.
pub const CISTERN: f32 = 62.0;
pub const BED: f32 = -5.4;
pub const SPUR: [f32; 2] = [-5.0, 9.0];
/// 물에 잠긴 고리와 동쪽 단이 놓인 깊이. 윗면이 물낯의 바로 밑이다.
pub const DROWNED: f32 = 5.2;
/// 물속의 버팀틀이 기다리는 다리마다의 번호는 `isles::BRIDGES`의 것이고, 조각의 번호는 여기서부터다: 바람 여덟, 불, 물, 고리 넷.
pub const DECKS: usize = 14;
/// 작업등 둘씩이 선 자리와 등의 높이. 모두 물에 박은 장대다.
pub const LIGHTS: [[Vec3; 2]; 4] = [
    [Vec3::new(-46.5, 6.2, -27.0), Vec3::new(-21.0, 6.2, -41.0)],
    [Vec3::new(15.0, 6.4, -38.8), Vec3::new(47.0, 6.4, -38.8)],
    [Vec3::new(-10.0, 6.2, 43.0), Vec3::new(29.0, 6.2, 43.0)],
    [Vec3::new(-14.0, 6.6, 13.6), Vec3::new(14.0, 6.6, -13.8)],
];

/// 단계가 싸우는 자리의 번호. 이긴 뒤에는 고리에 머문다.
pub fn field(phase: u32) -> usize {
    match phase { 0..3 => 0, 3..6 => 1, 6..8 => 2, _ => 3 }
}

pub(super) fn enter() -> (Vec3, Vec3) {
    (AXIS[FOOT] + Vec3::new(-45.4, 0.0, 2.0), Vec3::X)
}

/// 도르래와 먹줄. 싸움의 `PAIR`에서 둘이 하나씩 붙든다.
pub fn perch() -> [Vec3; 2] {
    [-10.0, 10.0].map(|x| AXIS[FOOT] + Vec3::X * x)
}

pub(crate) fn lamps() -> Vec<Vec3> {
    // 문간의 두 귀퉁이. 싸우는 자리의 큰 작업등은 `LIGHTS`다.
    [[-45.8, -5.8], [-37.2, 3.8]].map(|[x, z]| AXIS[FOOT] + Vec3::new(x, 0.0, z)).into()
}

pub(crate) fn level(l: &mut Level) {
    let c = AXIS[FOOT];
    isles::build(l, c, STANCE);
    super::duel::level(l);
    // 석공의 밑둥에 수박은 없다. 새 층의 무대는 다 그렇다.
    l.fruits.retain(|f| f.pos.x < super::SPANS[CELLAR][1] + 21.0);
    // 고리와 동쪽 단은 날아오지 않는다. 물에 잠겨 있다가 올라온다.
    for piece in l.stage_mut().pieces.iter_mut().filter(|p| p.phases.start == 8 && p.phases.end == PEACE + 1) {
        piece.away = Vec3::NEG_Y * DROWNED;
    }
    // 저수조의 벽과, 문이 난 버팀벽의 두 옆. 눈이 이 밖으로 나가지 않는다.
    for k in 0..36 {
        let a = 10.0 * k as f32;
        let half = Vec3::new(2.0, 15.0, (CISTERN + 4.0) * 5f32.to_radians().tan() + 0.05);
        l.blocks.push(Block { center: c + around(CISTERN + 2.0, a, 9.0), half, rot: turn(a), look: Look::Stage });
    }
    for z in SPUR {
        let inward = 0.4 * (2.0 - z).signum();
        l.wall(c + Vec3::new(-CISTERN, BED, z.min(z + inward)), c + Vec3::new(-46.6, 24.0, z.max(z + inward)), Look::Stage);
    }
    // 옛 그물은 섬들의 둘레까지만 받는다. 물은 저수조의 벽까지다.
    l.net([c.x - CISTERN - 2.0, c.x + CISTERN + 2.0], [-CISTERN - 2.0, CISTERN + 2.0], -3.9);
    // 문가의 단은 좁고 등 뒤가 버팀벽이다. 물 위로 물러나 다리가 놓인 북쪽을 본다.
    let shot = Shot { back: 10.5, up: 5.5, ahead: 6.0, aim: 1.0, lens: 62.0, solid: false };
    l.shot(c + Vec3::new(-47.5, -2.0, -12.0), c + Vec3::new(-36.0, 8.0, 5.0), View::Chase { way: Way::Line(Vec3::NEG_Z), shot });
    // 이 방은 천장이 있다. 불탄 마루를 내려다보는 화면을 그 밑으로 내린다.
    if let Some(View::Chase { shot, .. }) = &mut l.floor_mut().stage.fields[1].view {
        shot.up = 13.0;
    }
    let reveals = &mut l.floor_mut().reveals;
    reveals.pop();
    // 문 위에서, 도는 터의 그렝이와 그 너머 갱 밑의 작업등을 함께 본다.
    reveals.push((FOOT, View::fixed(c + Vec3::new(-43.5, 9.5, 8.0), c + Vec3::new(-12.0, -0.5, -9.0))));
}

pub(crate) fn step(w: &mut World) {
    super::duel::step(w);
    let c = AXIS[FOOT];
    let floor = w.level.floor_mut();
    let Some((awake, hp)) = floor.boss.as_ref().map(|b| (b.awake, b.hp)) else { return };
    let now: Vec<f32> = floor.stage.pieces.iter().map(|p| if p.shakes() { f32::MIN_POSITIVE } else { p.part }).collect();
    let mut cues = vec![];
    let foot = &mut floor.fort.foot;
    if awake && foot.was.len() == now.len() {
        for (n, (&was, &now)) in foot.was.iter().zip(&now).enumerate() {
            let piece = &floor.stage.pieces[n];
            let at = piece.blocks.iter().map(|b| b.1.with_y(c.y)).sum::<Vec3>() / piece.blocks.len() as f32;
            // 물에서 올라오는 것은 고리의 첫 쪽이, 무너지는 것은 조각마다 저마다 알린다.
            let hauled = piece.away.y == -DROWNED;
            cues.extend(match () {
                _ if was == 0.0 && now > 0.0 => Some((CRACK, at)),
                _ if was <= f32::MIN_POSITIVE && now > f32::MIN_POSITIVE => Some((PLUNGE, at)),
                _ if was == 1.0 && now < 1.0 && !hauled => Some((LOWER, at)),
                _ if was == 1.0 && now < 1.0 && n == DECKS - 4 => Some((HAUL, c)),
                _ if was > f32::MIN_POSITIVE && now == 0.0 && (!hauled || n == DECKS - 4) => Some((SEAT, if hauled { c } else { at })),
                _ => None,
            });
        }
    }
    for (reeled, piece) in foot.reeled.iter_mut().zip(&floor.stage.pieces[DECKS..]) {
        *reeled = if piece.part == 0.0 { (*reeled + 1.0 / 90.0).min(1.0) } else { 0.0 };
    }
    foot.was = if awake { now } else { vec![] };
    let here = field(floor.stage.phase);
    for (n, lit) in foot.lit.iter_mut().enumerate() {
        if n == here && *lit == 0.0 && awake && hp > 0.0 {
            cues.push((KINDLE, c + LIGHTS[n][0]));
        }
        *lit = (*lit + if n == here { 0.02 } else { -0.01 }).clamp(0.0, 1.0);
    }
    // 진 그렝이가 줄을 풀어 준다.
    let down = (foot.bucket + 1.0 / 240.0).min(1.0) * f32::from(hp <= 0.0);
    if down == 1.0 && foot.bucket < 1.0 {
        cues.push((LAND, c + BUCKET));
    }
    foot.bucket = down;
    cues.into_iter().for_each(|(n, at)| w.notify(Event::Cue(n), at));
}

pub(crate) fn deed(_: &mut World, _: usize, _: Deed) -> bool {
    false
}

/// 싸움은 `boss::bot`이 한다. 이긴 뒤에는 두레박으로 간다.
pub(crate) fn bot(w: &World, i: usize) -> Option<Input> {
    let (p, floor) = (w.players[i].as_ref()?, w.level.floor.as_ref()?);
    // 첫 자리에 올라서야 싸움이 시작된다.
    if let Some(goal) = floor.stage.guide(p.pos).filter(|_| floor.boss.as_ref().is_some_and(|b| b.hp > 0.0)) {
        return Some(crate::boss::travel(w, i, goal));
    }
    let b = Bot::new(w, i, p);
    Some(b.walk(Vec3::new(EXIT + 1.0, 0.0, b.lane)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Quat;
    use crate::heart::isles::{FIRE, FIRE_HALF, RING, SHORE, WATER, WATER_HALF, WIND, WIND_ROUND};
    use crate::keep::tests::{ALL, wake};
    use crate::{RADIUS, State};

    /// 그렝이를 `phase`에 붙들어 두고 `ticks`만큼 간다. 무대와 사람만 움직인다.
    fn hold(w: &mut World, phase: u32, ticks: u32, press: Input, mut each: impl FnMut(&World)) {
        for _ in 0..ticks {
            let floor = w.level.floor_mut();
            floor.hazards.clear();
            let b = floor.boss.as_mut().unwrap();
            (b.awake, b.phase, b.pos) = (true, phase, b.home + Vec3::Y * 60.0);
            b.hp = if phase < PEACE { b.max } else { 0.0 };
            b.daze(60);
            w.step([press, press]);
            each(w);
        }
    }

    /// 자리가 바뀔 때마다 다음 다리가 두 걸음의 시간 안에 놓인다. 바닥이 갈라지고, 내려앉고, 다리와 고리와 두레박이 닿는 일이 모두 한 번씩 들린다.
    #[test]
    fn waits_are_short() {
        let mut w = wake(&[0], 11, 0.0);
        hold(&mut w, 0, 5, Input::IDLE, |_| ());
        for phase in [3, 6, 8] {
            let (mut told, mut open, mut ticks) = (vec![], None, 0);
            hold(&mut w, phase, 600, Input::IDLE, |w| {
                ticks += 1;
                told.extend(w.notices.iter().filter(|n| n.tick + 1 == w.tick).filter_map(|n| if let Event::Cue(n) = n.event { Some(n) } else { None }));
                let stage = &w.level.floor.as_ref().unwrap().stage;
                if open.is_none() && stage.pieces.iter().all(|p| !p.phases.contains(&phase) || p.part == 0.0) {
                    open = Some(ticks);
                }
            });
            assert!(open.is_some_and(|t| t <= 130), "{phase} {open:?}");
            let count = |n: u8| told.iter().filter(|&&t| t == n).count();
            assert!(count(CRACK) > 0 && count(PLUNGE) > 0 && count(LOWER) == 1 && count(KINDLE) == 1, "{phase} {told:?}");
            assert_eq!(count(HAUL), usize::from(phase == 8), "{phase} {told:?}");
            assert_eq!(count(SEAT), 1 + usize::from(phase == 8), "{phase} {told:?}");
            assert_eq!(w.level.floor_mut().fort.foot.lit.map(|l| l > 0.5), std::array::from_fn(|n| n == field(phase)));
        }
    }

    /// 무너지고 내려오고 올라오는 것 곁의 어디에 멍하니 서 있어도 끼이지 않는다. 끝내 가지 않으면 방울이 다음 자리로 데려간다.
    #[test]
    fn nobody_is_crushed() {
        let spots = [
            (0, 3, vec![WIND + Vec3::X * (WIND_ROUND[0] - 1.0), WIND - Vec3::Z * 9.0, Vec3::new(-42.0, 0.0, -9.5), SHORE[0]]),
            (3, 6, vec![FIRE, FIRE + Vec3::new(-4.0, 0.0, FIRE_HALF - 1.2), FIRE - Vec3::X * (FIRE_HALF - 1.5), Vec3::new(0.0, 0.0, -24.0)]),
            (6, 8, vec![WATER + Vec3::new(-9.0, 0.0, 1.2 - WATER_HALF.y), WATER + Vec3::X * 20.0, Vec3::new(27.0, 0.0, 5.0)]),
        ];
        for (from, to, at) in spots {
            for spot in at {
                for players in [&[0][..], &[0, 1]] {
                    let mut w = wake(players, 11, 0.0);
                    hold(&mut w, from, 2, Input::IDLE, |_| ());
                    hold(&mut w, from, 260, Input::IDLE, |_| ());
                    for &i in players {
                        w.players[i].as_mut().unwrap().seat(AXIS[FOOT] + spot + Vec3::new(1.2 * i as f32, RADIUS, 0.0), Vec3::X);
                    }
                    hold(&mut w, to, 1700, Input::IDLE, |w| for p in w.players.iter().flatten() {
                        let off = p.pos - AXIS[FOOT];
                        assert!(off.y > BED - 1.0 && off.y < 12.0 || !p.active(), "{to} {spot} {off}");
                    });
                    let floor = w.level.floor.as_ref().unwrap();
                    // 물살에 실려 끝에서 떨어진 사람은 방울 속에 있을 수 있다.
                    for p in w.players.iter().flatten().filter(|p| p.active()) {
                        assert!(floor.stage.holds(p.pos, -0.5), "{from} {to} {spot} {players:?} {}", p.pos - AXIS[FOOT]);
                    }
                }
            }
        }
    }

    /// 이기기 전에는 두레박 자리에 서도 층이 끝나지 않고, 첫 자리에서 여덟 쪽 어디로 두 번 뛰고 대시해도 저수조 안에서 제자리로 돌아온다.
    #[test]
    fn no_gate_can_be_jumped() {
        let mut w = wake(&[0], 11, 0.0);
        hold(&mut w, 8, 200, Input::IDLE, |_| ());
        w.players[0].as_mut().unwrap().seat(AXIS[FOOT] + BUCKET + Vec3::Y * RADIUS, Vec3::X);
        hold(&mut w, 8, 120, Input::IDLE, |_| ());
        assert!(w.finished.is_none() && w.players[0].as_ref().unwrap().pos.x > EXIT);
        for phase in [0, 3] {
            for way in 0..8 {
                let mut w = wake(&[0], 11, 0.0);
                hold(&mut w, phase, 2, Input::IDLE, |_| ());
                let dir = Quat::from_rotation_y(way as f32 * std::f32::consts::FRAC_PI_4) * Vec3::X;
                w.players[0].as_mut().unwrap().seat(AXIS[FOOT] + SHORE[0] + Vec3::Y * RADIUS, dir);
                for t in 0..420 {
                    let on = t < 150;
                    let press = Input { stick: if on { crate::castle::walk(&w, 0, w.players[0].as_ref().unwrap().pos + dir * 8.0) } else { Default::default() }, jump: on && t % 24 < 18, dash: on && t % 24 == 20, ..Input::IDLE };
                    hold(&mut w, phase, 1, press, |w| {
                        let p = w.players[0].as_ref().unwrap();
                        let off = (p.pos - AXIS[FOOT]).with_y(0.0);
                        assert!((off.length() < CISTERN + 0.5 || !p.active()) && w.finished.is_none(), "{phase} {way} {off}");
                    });
                }
                let p = w.players[0].as_ref().unwrap();
                assert!(matches!(p.state, State::Active) && p.ground.is_some(), "{phase} {way} {}", p.pos - AXIS[FOOT]);
            }
        }
    }

    /// 작업등의 장대는 저수조 안에 서 있고 어느 자리도, 다리도 밟지 않는다. 이기면 두레박이 내려와 둘을 태운다.
    #[test]
    fn lights_stand_clear_and_the_bucket_comes_down() {
        for at in LIGHTS.iter().flatten() {
            let out = |mid: Vec3, half: [f32; 2]| ((at.x - mid.x).abs() - half[0]).max((at.z - mid.z).abs() - half[1]);
            assert!(at.with_y(0.0).length() < CISTERN - 0.8 && at.with_y(0.0).length() > RING[0] + 0.8);
            assert!(at.with_y(0.0).distance(WIND) > WIND_ROUND[0] + 0.8 && out(FIRE, [FIRE_HALF; 2]) > 0.8 && out(WATER, WATER_HALF.into()) > 0.8 && out(SHORE[0], [SHORE[1].x, SHORE[1].z]) > 0.8, "{at}");
            assert!(BRIDGES.iter().all(|([west, east], [north, south], _)| out(Vec3::new((west + east) / 2.0, 0.0, (north + south) / 2.0), [(east - west) / 2.0, (south - north) / 2.0]) > 0.8), "{at}");
        }
        for players in ALL {
            let mut w = wake(players, 11, 0.0);
            hold(&mut w, 9, 300, Input::IDLE, |_| ());
            assert_eq!(w.level.floor_mut().fort.foot.bucket, 0.0);
            hold(&mut w, PEACE, 300, Input::IDLE, |_| ());
            assert_eq!(w.level.floor_mut().fort.foot.bucket, 1.0);
        }
    }
}
