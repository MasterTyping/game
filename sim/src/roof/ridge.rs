//! 다섯째 방 "용마루 달리기". 너새의 탑을 한 바퀴 감은 성벽 회랑의 지붕 위로, 기와를 나르던 세 가닥 썰매길을 타고 내려갔다가 다시 솟아 탑의 문에 닿는다. 문으로 들어가 탑 속을 오르면 그 지붕이 너새의 무대다.
//!
//! 목표는 처음 선 자리에서 마주 보이는 탑의 켜진 문이고, 달리는 내내 왼쪽에 있다. 장치의 규칙은 하나다: 바람바퀴를 불면 밧줄이 짝 앞의 창살을 든다.
//! 타는 규칙은 모두 `garden/rail.rs`의 것이다. 각은 들머리에서 탑을 보고 왼쪽에서 오른쪽으로 도는 쪽으로 잰다.

use std::sync::LazyLock;

use glam::{Quat, Vec3};

use super::{SHOT, SPANS, THICK, board, camp, flyer};
use crate::camera::{Shot, View, Way};
use crate::current::Current;
use crate::garden::rail::{self, Course, Snag};
use crate::level::{Block, Level, Look, SwitchKind};
use crate::{RADIUS, World};

/// 탑의 가운데. 가장 낮은 레일이 여기서 3m쯤 위를 지난다.
pub const AXIS: Vec3 = Vec3::new(552.0, 41.0, 0.0);
/// 들머리의 각. 해를 등지고 들어와 탑의 앞면이 밝다.
pub const FACE: f32 = 156.0;
/// 들머리의 뜰: 문이 선 반지름과 레일이 시작하는 끝, 반폭, 높이.
pub const YARD: [f32; 4] = [110.0, 89.0, 4.2, 30.0];
/// 탑 앞의 뜰: 레일이 닿는 끝과 탑의 벽, 반폭, 높이.
pub const PORCH: [f32; 4] = [20.0, 10.0, 4.2, 20.0];
/// 레일의 윗면이 뜰의 바닥에서 솟은 만큼.
pub const PROUD: f32 = 0.12;
/// 들머리의 뜰에 두고 간 것이 놓인 (반지름, 오른쪽): 썰매와 기와 더미.
pub const GOODS: [[f32; 2]; 2] = [[93.6, -2.75], [101.0, -2.75]];
/// 골짜기의 바닥.
pub const DEEP: f32 = -12.0;
/// 탑의 꼭대기가 탑 앞의 뜰에서 솟은 높이.
const TALL: f32 = 20.0;
/// 탑 앞의 문. 탑의 지붕인 너새의 무대로 간다.
const DOOR: usize = 23;

/// 레일이 지나는 (반지름, 들머리에서 잰 각, 높이). 반지름은 네 번 굽이치며 78에서 47로 준다.
fn path() -> Current {
    const HIGH: [[f32; 2]; 21] = [
        [20.0, 20.0], [40.0, 16.0], [58.0, 13.0], [74.0, 12.5], [88.0, 14.0], [104.0, 11.0], [122.0, 7.5], [142.0, 5.5], [162.0, 7.0], [182.0, 5.5],
        [202.0, 3.6], [222.0, 3.0], [242.0, 4.2], [262.0, 7.5], [280.0, 11.0], [296.0, 13.0], [310.0, 13.0], [324.0, 14.5], [336.0, 17.0], [346.0, 19.0], [352.0, 19.8],
    ];
    let y = |a: f32| {
        let n = HIGH.iter().rposition(|h| h[0] <= a).unwrap_or(0).min(HIGH.len() - 2);
        let ([a0, y0], [a1, y1]) = (HIGH[n], HIGH[n + 1]);
        y0 + (y1 - y0) * (a - a0) / (a1 - a0)
    };
    let start = [[YARD[1] + 2.0, 0.0, YARD[3] + PROUD], [YARD[1] - 2.0, 0.0, YARD[3]], [82.0, 1.5, 27.6], [78.0, 5.5, 25.0], [76.0, 12.0, 22.4]];
    let turns = (0..41).map(|n| 20.0 + n as f32 * 7.7).map(|a| {
        let part = (a - 20.0) / 308.0;
        [76.0 + (47.0 - 76.0) * part + (8.5 - 3.0 * part) * ((a - 20.0) * 4.0).to_radians().sin(), a, y(a)]
    });
    let end = [[43.6, 335.8, 17.0], [37.5, 346.0, 19.0], [31.5, 354.0, 19.9], [26.0, 359.0, PORCH[3]], [PORCH[0] + 1.0, 360.0, PORCH[3] + PROUD], [PORCH[0] - 1.5, 360.0, PORCH[3] + PROUD]];
    let points: Vec<Vec3> = start.into_iter().chain(turns).chain(end).map(|[r, a, y]| spot(r, a, y)).collect();
    Current::new(&[&points])
}

pub static COURSE: Course = Course { line: LazyLock::new(path), snags: &SNAGS, bells: [146.0, 336.0], swings: &SWINGS, lands: true };

const SNAGS: [(f32, [bool; 3], Snag); 17] = {
    const ALL: [bool; 3] = [true; 3];
    const L: [bool; 3] = [true, false, false];
    const M: [bool; 3] = [false, true, false];
    const LM: [bool; 3] = [true, true, false];
    const MR: [bool; 3] = [false, true, true];
    const LR: [bool; 3] = [true, false, true];
    [
        (48.0, ALL, Snag::Gap(5.0)), (72.0, M, Snag::Thorn), (92.0, LM, Snag::Thorn), (110.0, ALL, Snag::Beam),
        // 용마루가 내려앉아 둘이 갈라진다.
        (130.0, M, Snag::Gap(46.0)), (166.0, LR, Snag::Grille), (190.0, ALL, Snag::Gap(6.0)), (210.0, LR, Snag::Thorn), (230.0, ALL, Snag::Beam),
        (250.0, MR, Snag::Thorn), (270.0, ALL, Snag::Gap(6.0)), (292.0, L, Snag::Thorn),
        // 탑으로 솟는 오르막에서 다시 갈라진다.
        (320.0, M, Snag::Gap(46.0)), (356.0, LR, Snag::Grille), (378.0, ALL, Snag::Beam), (391.0, LM, Snag::Thorn), (404.0, ALL, Snag::Gap(6.0)),
    ]
};

/// 오른쪽으로 비켜서서 왼쪽의 탑을 함께 보여 준다.
const SWINGS: [(f32, f32, Vec3); 2] = [(16.0, 70.0, Vec3::new(5.0, 6.4, 11.0)), (276.0, 322.0, Vec3::new(4.0, 6.0, 11.0))];

pub fn spot(r: f32, a: f32, y: f32) -> Vec3 {
    super::spot(r, FACE + a, y) - super::AXIS + AXIS
}

/// 들머리에서 탑을 보는 쪽과, 그 오른쪽.
pub fn ways() -> [Vec3; 2] {
    let to = (AXIS - spot(1.0, 0.0, 0.0)).with_y(0.0);
    [to, to.cross(Vec3::Y)]
}

/// 들머리의 문에서 레일을 지나 탑의 문까지. 화면이 이 길을 따라 돈다.
pub(super) static ROAD: LazyLock<Vec<Vec3>> = LazyLock::new(|| {
    let on = (0..=(COURSE.length() / 2.0) as u32).map(|n| COURSE.at(n as f32 * 2.0, 0.0));
    [spot(YARD[0], 0.0, YARD[3])].into_iter().chain(on).chain([spot(PORCH[1], 0.0, PORCH[3])]).collect()
});

/// 이정표의 등이 선 자리.
pub fn lanterns() -> [Vec3; 1] {
    [spot(97.0, 0.0, YARD[3]) + ways()[1] * 3.3]
}

fn road(shot: Shot) -> View {
    View::Chase { way: Way::Road(&ROAD), shot }
}

pub(super) fn level(l: &mut Level) {
    let v = Vec3::new;
    let turn = Quat::from_rotation_y(FACE.to_radians());
    let boxed = |l: &mut Level, [near, far]: [f32; 2], right: f32, half: f32, [low, high]: [f32; 2], look: Look| {
        l.blocks.push(Block { center: spot(near.midpoint(far), 0.0, low.midpoint(high)) + ways()[1] * right, half: v((far - near) / 2.0, (high - low) / 2.0, half), rot: turn, look });
    };
    for [out, inner, half, y] in [YARD, [PORCH[0], PORCH[1] - 1.0, PORCH[2], PORCH[3]]] {
        board(l, [spot(out, 0.0, y), spot(inner, 0.0, y)], half, 0.0, Look::Stage);
        boxed(l, [inner, out], 0.0, half, [DEEP, y - THICK], Look::Stage);
        for side in [-1.0, 1.0] {
            boxed(l, [inner, out], side * (half - 0.25), 0.25, [y, y + 0.9], Look::Stage);
            boxed(l, [inner, out], side * (half - 0.05), 0.05, [y + 0.9, y + 6.0], Look::Barrier);
        }
    }
    for ([r, right], [long, wide, high]) in GOODS.into_iter().zip([[1.4, 1.2, 1.2], [1.3, 1.0, 0.6]]) {
        boxed(l, [r - long, r + long], right, wide, [YARD[3], YARD[3] + high], Look::Stage);
    }
    // 들어온 문루와, 레일로 뛰어오르기 전에 막아선 끝.
    boxed(l, [YARD[0] - 0.5, YARD[0]], 0.0, YARD[2], [YARD[3], YARD[3] + 7.0], Look::Barrier);
    boxed(l, [YARD[1] - 0.2, YARD[1]], 0.0, YARD[2], [YARD[3], YARD[3] + 6.0], Look::Barrier);
    for k in 0..6 {
        // 원에 가깝게 겹친 여섯 상자.
        let half = v(PORCH[1] * 0.965, (PORCH[3] + TALL - DEEP) / 2.0, PORCH[1] * 0.26);
        l.blocks.push(Block { center: AXIS + Vec3::Y * DEEP.midpoint(PORCH[3] + TALL), half, rot: Quat::from_rotation_y((FACE + 30.0 * k as f32).to_radians()), look: Look::Stage });
    }
    l.switch(SwitchKind::Landing, DOOR, spot(PORCH[1] + 1.6, 0.0, PORCH[3]));

    let start = spot(97.0, 0.0, YARD[3]);
    l.passage([(flyer::spot(10.0, flyer::side(0), flyer::ROOF), flyer::ways(0)[0]), (start, ways()[0])], None, Some(flyer::DOOR));
    l.floor_mut().camps.push(camp(start));
    l.passage([(spot(PORCH[1], 0.0, PORCH[3]), -ways()[0]), (crate::garden::nest::START, Vec3::X)], None, Some(DOOR));

    let hall = Shot { back: 10.0, up: 4.0, aim: 2.0, ..SHOT };
    // 타는 동안의 한 화면이 내려선 뒤에도 갈라지지 않는다.
    l.both(v(SPANS[4][0] - 5.0, 0.0, -110.0), v(SPANS[4][1] + 5.0, 130.0, 110.0), road(hall));
    [flyer::DOOR, DOOR].into_iter().for_each(|group| l.beat(group, 0, road(hall)));
    let play = road(hall).pose(start + Vec3::Y * RADIUS, ways()[0]);
    // 너새가 사는 탑의 꼭대기와 그 밑의 문에서 돌아 나와, 감긴 지붕을 훑고 두 사람의 등 뒤에 선다.
    let eye = spot(70.0, -14.0, 44.0);
    l.floor_mut().reveals.push((4, View::Rail { run: [Vec3::ZERO; 2], eye: [eye, play.eye], look: [spot(9.0, 0.0, PORCH[3] + 10.0), play.target], lens: play.lens }));
}

/// 모두 레일 앞에 서면 함께 떠난다. 앞만 누르고 있으면 된다.
pub(super) fn step(w: &mut World) {
    if w.room() != Some(4) {
        return;
    }
    w.step_trip();
    let ready = |p: Vec3| (p - AXIS).with_y(0.0).length() < YARD[1] + 2.4 && p.y > AXIS.y + YARD[3] && (p - spot(YARD[1], 0.0, YARD[3])).length() < 6.0;
    if w.trip().is_none() && w.fade.is_none() && w.players.iter().flatten().all(|p| p.active() && p.ground.is_some() && ready(p.pos)) {
        w.embark(&COURSE, spot(YARD[1], 0.0, YARD[3]));
    }
    // 모두 탑의 문 앞에 닿으면 함께 들어간다. 뛰어 벽을 짚고 있어도 된다.
    let door = spot(PORCH[1], 0.0, PORCH[3]);
    if w.players.iter().flatten().all(|p| p.active() && p.grind.is_none() && (p.pos - door).with_y(0.0).length() < 4.0 && (0.0..9.0).contains(&(p.pos.y - door.y))) {
        w.level.switches.iter_mut().filter(|s| s.group == DOOR).for_each(|s| s.on_until = u32::MAX);
        w.go(crate::shop::Way::Passage(4, 1), door, -ways()[0]);
    }
}

/// 타고 있는 동안과, 내려서서 문으로 가는 동안의 자동 입력.
pub(super) fn bot(w: &World, i: usize) -> Option<crate::Input> {
    if w.trip().is_some() {
        return Some(rail::pilot(w, i));
    }
    let p = w.players[i].as_ref()?;
    // 문 앞에서 벽을 타고 오르지 않게 뛰지 않는다.
    (w.room() == Some(4) && p.pos.distance(spot(PORCH[1], 0.0, PORCH[3])) < 14.0).then(|| crate::Input { stick: glam::Vec2::Y, ..crate::Input::IDLE })
}

#[cfg(test)]
mod tests {
    use super::super::tests::wake;
    use super::*;
    use crate::Input;
    use crate::camera::Pose;

    fn go(players: &[usize]) -> World {
        let mut w = wake(players[0], 13, 0.0, false);
        players[1..].iter().for_each(|&i| w.join(i));
        while w.trip().is_none() {
            assert!(w.time() < 60 * 30);
            w.step([Input { stick: glam::Vec2::Y, ..Input::IDLE }; 2]);
        }
        w
    }

    /// 한 번도 놓치지 않고 탈 수 있고, 손을 놓아도 끝의 뜰에 두 발로 내려선다.
    #[test]
    fn the_ride_lands_on_the_porch() {
        for (players, idle) in [(&[0][..], false), (&[1], false), (&[0, 1], false), (&[0], true), (&[0, 1], true)] {
            let mut w = go(players);
            let mut slips = [0; 2];
            while let Some(t) = w.trip() {
                let now = t.riders.map(|r| r.slips);
                if !idle && now != slips {
                    println!("{players:?} {:.0} {now:?} {:?}", t.far, t.riders.map(|r| r.lane));
                }
                slips = now;
                w.step(if idle { [Input::IDLE; 2] } else { [rail::pilot(&w, 0), rail::pilot(&w, 1)] });
            }
            println!("{players:?} {idle}: {:.1}초, 놓침 {slips:?}", w.time() as f32 / 60.0);
            assert!(idle == (slips != [0; 2]), "{players:?} {slips:?}");
            (0..90).for_each(|_| w.step([Input::IDLE; 2]));
            assert!(w.finished.is_none() && w.one_screen | w.solo());
            for p in w.players.iter().flatten() {
                assert!(p.active() && p.ground.is_some() && p.grind.is_none() && (p.pos.y - AXIS.y - PORCH[3] - RADIUS).abs() < 0.1, "{}", p.pos - AXIS);
            }
            assert!(w.trip().is_none() && w.falls == 0);
            // 앞만 누르면 문에 닿아 모두 너새의 무대로 올라간다.
            (0..370).for_each(|_| w.step([0, 1].map(|i| bot(&w, i).unwrap_or(Input::IDLE))));
            assert!(w.room() == Some(5) && w.finished.is_none());
        }
    }

    /// 레일은 단단한 것에 닿지 않고, 되감긴 지붕끼리 떨어져 있고, 화면은 탄 사람을 보며 튀지 않는다.
    #[test]
    fn the_track_is_clear_and_in_sight() {
        let mut w = go(&[0, 1]);
        let long = COURSE.length();
        let line: Vec<Vec3> = (0..=long as u32).map(|n| COURSE.at(n as f32, 0.0)).collect();
        for (n, a) in line.iter().enumerate() {
            for b in &line[(n + 40).min(line.len())..] {
                assert!((*a - *b).with_y(0.0).length() > 16.0, "{n} {} {}", *a - AXIS, *b - AXIS);
            }
        }
        let ends = 16.0..long - 8.0;
        for far in (0..long as u32).map(|n| n as f32).filter(|far| ends.contains(far)) {
            for side in [-1.0, 0.0, 1.0] {
                let at = COURSE.at(far, side) + Vec3::Y * 1.2;
                assert!(!w.level.blocks.iter().any(|b| b.solid() && b.push_out(at, 1.1).is_some()), "{far} {side}");
            }
        }
        assert!(COURSE.snags.last().unwrap().0 < long - 24.0, "{long}");
        for lane in 0..3 {
            let mine: Vec<_> = COURSE.snags.iter().filter(|s| s.1[lane]).collect();
            for pair in mine.windows(2) {
                let end = pair[0].0 + if let Snag::Gap(long) = pair[0].2 { long } else { 0.0 };
                assert!(pair[1].0 - end >= 8.0, "{lane} {pair:?}");
            }
        }
        let mut last: Option<Pose> = None;
        while let Some(t) = w.trip() {
            let (far, pose) = (t.far, w.cameras[0].pose());
            if let Some(before) = last.filter(|_| t.age > 60) {
                let turn = (pose.target - pose.eye).angle_between(before.target - before.eye);
                assert!(pose.eye.distance(before.eye) < 0.75 && turn < 0.05, "{far}: {} {turn}", pose.eye.distance(before.eye));
                for p in w.players.iter().flatten() {
                    assert!(crate::camera::report::sees([pose.eye, pose.target], pose.lens, 16.0 / 9.0, p.pos), "{far}");
                    assert!(!w.level.blocks.iter().any(|b| b.solid() && b.look != Look::Barrier && b.ray(p.pos, pose.eye - p.pos).is_some_and(|(t, _)| t < 1.0)), "{far} 가림");
                }
            }
            last = Some(pose);
            w.step([rail::pilot(&w, 0), rail::pilot(&w, 1)]);
        }
    }

    /// 레일의 가운데 선을 모형을 짓는 `ridge.py`가 읽을 표로 적는다. `RIDGE=game/assets/scans/ridge.txt`
    #[test]
    #[ignore = "모형의 바탕을 적는 것이라 확인하지 않는다"]
    fn chart() {
        let long = COURSE.length();
        let mut out = String::new();
        for far in (0..=(long * 2.0) as u32).map(|n| n as f32 / 2.0) {
            let at = COURSE.at(far, 0.0) - AXIS;
            out += &format!("{far:.1} {:.3} {:.3} {:.3}\n", at.x, at.y, at.z);
        }
        let bend = |far: f32| COURSE.way(far + 1.0).with_y(0.0).angle_between(COURSE.way(far - 1.0).with_y(0.0)) / 2.0;
        for far in (0..long as u32).step_by(6).map(|n| n as f32) {
            let d = COURSE.at(far, 0.0) - AXIS;
            println!("{far:4} r {:5.1} a {:4.0} y {:5.1} 비탈 {:5.2} 굽이 {:5.0}", d.with_y(0.0).length(), ((-d.z).atan2(d.x).to_degrees() - FACE).rem_euclid(360.0), d.y, COURSE.way(far).y, 1.0 / bend(far).max(1e-3));
        }
        println!("길이 {long}");
        if let Ok(file) = std::env::var("RIDGE") {
            std::fs::write(file, out).unwrap();
        }
    }
}
