//! 방 0 "먹줄 마당"(y 66 → 58.4 → 64). 갱의 둘레를 감아 둑으로 내려가, 매달린 방의 비탈을 타고 윗길에 오른다.
// shortcut: 널다리는 누워 있고 창살 둘은 없고 매달린 방은 톱니에 물려 있다, 장치를 지을 때 A 갈래가 `slam::catch`를 빼고 `slam::step`과 `slam::deed`를 부른다

use std::f32::consts::FRAC_PI_6;
use std::sync::LazyLock;

use glam::Vec3;

use super::{AXIS, COURT, WALL, along, begin, camp, cross, curve, end, lane, line, rail, shell, spot, stairs};
use crate::camera::{Shot, View, Way};
use crate::heart::slam::{self, Hang, Kind};
use crate::level::{Level, SwitchKind};
use crate::rpg::Skill;
use crate::works::Deed;
use crate::{Input, World};

/// 이 방의 장치가 기억하는 것.
#[derive(Clone, Default, Debug)]
pub struct Works {}

/// 길의 반폭: 넓은 돌판, 난간길, 윗길.
pub const HALF: [f32; 3] = [3.0, 1.8, 1.6];
/// 들머리에서 둑까지: 각과 반지름과 높이.
pub const WAY: [[f32; 3]; 11] = [
    [330.0, 34.0, 66.0], [319.0, 29.0, 65.7], [303.0, 22.5, 64.9], [284.0, 20.0, 64.0], [262.0, 23.0, 63.0], [243.0, 28.5, 61.9],
    [224.0, 28.5, 60.8], [205.0, 22.0, 59.8], [186.0, 19.6, 59.0], [166.0, 22.5, 58.6], [152.0, 26.5, 58.4],
];
pub const BANK: f32 = 58.4;
pub const LEDGE: f32 = 64.0;
/// 널다리의 두 끝과, 널이 끌어 올릴 창살의 각.
pub const PLANK: [f32; 2] = [283.0, 248.0];
pub const BARS: f32 = 244.0;
/// 매달린 방의 굴대와 안벽까지. 아성의 가운데에서 잰다.
pub const AXLE: Vec3 = Vec3::new(0.0, BANK + 10.0, -24.0);
pub const ROOM: f32 = 10.0;
/// 톱니에 물린 방의 서쪽 끝에서 윗길로 건너는 턱: 서쪽과 동쪽, 북쪽과 남쪽 끝.
pub const SILL: [[f32; 2]; 2] = [[-18.0, -11.0], [-21.9, -18.7]];
/// 스위치의 번호. 이 방은 0..10을 쓴다.
pub const PLANKED: usize = 1;
pub const HUNG: usize = 2;
const ORBS: [usize; 2] = [3, 4];

/// 톱니에 물려 서쪽이 들린 방의 바닥. `x`는 아성의 가운데에서 잰다.
fn slope(x: f32, z: f32) -> Vec3 {
    let foot = AXLE + glam::Quat::from_rotation_z(-FRAC_PI_6) * Vec3::new(-ROOM, -ROOM, 0.0);
    Vec3::new(x, foot.y - (x - foot.x) * FRAC_PI_6.tan(), z)
}

/// 길의 토막: 둑까지, 난간길, 방 속의 비탈, 윗길.
fn parts() -> [Vec<Vec3>; 4] {
    let v = Vec3::new;
    let way = WAY.map(|[a, r, y]| super::around(r, a, y)).to_vec();
    let walk = vec![v(-21.6, BANK, -17.4), v(-17.0, BANK, -19.9), v(-11.0, BANK, -20.1), v(-5.6, BANK, -20.1), v(-2.0, slope(-2.0, 0.0).y + 0.1, -21.4)];
    let ramp = vec![slope(-1.6, -23.6), slope(-3.6, -25.4), slope(-7.6, -25.4), slope(-11.0, -24.7), slope(-12.2, -23.1)];
    let high = vec![v(-13.2, LEDGE, -20.5), v(-16.5, LEDGE, -20.0), v(-19.5, LEDGE, -20.1), v(-23.0, LEDGE, -20.3), super::around(34.0, 145.0, LEDGE)];
    [way, walk, ramp, high].map(|p| p.into_iter().map(|at| at + AXIS[COURT]).collect())
}

/// 점 사이를 이만큼으로 나눈다.
const FINE: usize = 8;
pub static LINES: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| vec![line(curve(&parts().concat(), FINE))]);

/// `LINES`에서 `n`번째 토막이 놓인 데.
pub fn part(n: usize) -> &'static [Vec3] {
    let counts = parts().map(|p| p.len());
    let from: usize = counts[..n].iter().sum::<usize>() * FINE;
    let to = (from + counts[n] * FINE).min(LINES[0][0].len() - 1);
    &LINES[0][0][from..=to]
}

/// 마을에서 들어온 문.
pub fn door() -> (Vec3, Vec3) {
    begin(&LINES[0][0])
}

pub(super) fn out() -> (Vec3, Vec3) {
    end(&LINES[0][0])
}

pub(crate) fn camps() -> Vec<Vec3> {
    vec![spot(COURT, 31.0, 326.0, 65.9), spot(COURT, 26.5, 152.0, BANK + 0.1)]
}

pub(crate) fn lanterns() -> Vec<Vec3> {
    vec![spot(COURT, 31.1, 319.5, 65.7), spot(COURT, 28.9, 152.0, BANK)]
}

pub(crate) fn lamps() -> Vec<Vec3> {
    let [way, walk, high] = [part(0), part(1), part(3)];
    [along(way, 8.6, 2.25), along(walk, 8.6, -1.4), along(high, 8.6, -1.3)].concat()
}

const SHOT: Shot = Shot { back: 9.0, up: 4.4, ahead: 5.0, aim: 1.0, lens: 62.0, solid: true };

pub(crate) fn level(l: &mut Level) {
    let v = Vec3::new;
    shell(l, AXIS[COURT], WALL, [50.0, 92.0], &[[330.0, 5.0, 66.0], [145.0, 5.0, LEDGE]]);
    super::shut(l, door(), HALF[0]);
    lane(l, part(0), HALF[0]);
    lane(l, part(1), HALF[1]);
    lane(l, part(3), HALF[2]);
    let c = AXIS[COURT];
    l.wall(c + v(SILL[0][0], LEDGE - 0.4, SILL[1][0]), c + v(SILL[0][1], LEDGE, SILL[1][1]), crate::level::Look::Stage);
    for side in [1.0, -1.0] {
        rail(l, &super::beside(&part(3)[FINE..], side * (HALF[2] - 0.12)), 0.9);
    }
    slam::hang(l, Hang { at: c + AXLE, half: ROOM, kind: Kind::Catch { both: false }, open: None, group: HUNG, ledge: Some([c + v(-26.0, LEDGE, -23.0), c + v(-16.0, LEDGE + 4.0, -18.0)]), refuge: camp(camps()[1]) });
    slam::catch(l, 0);
    // 석공의 궤에서 두 기술을 얻는다. 길 가운데라 그냥 지나칠 수 없다.
    l.switch(SwitchKind::Orb(Skill::Pound), ORBS[0], spot(COURT, 22.5, 303.0, 64.9 + 1.2));
    l.switch(SwitchKind::Orb(Skill::Earth), ORBS[1], spot(COURT, 24.0, 160.0, BANK + 1.3));
    // 턱의 밑과 물린 방의 속에서는 낮게 따라간다.
    l.shot(c + v(-21.5, 55.0, -30.0), c + v(5.0, 76.0, -15.5), View::Chase { way: Way::Stairs(&LINES), shot: Shot { back: 4.8, up: 2.2, ahead: 4.0, aim: 1.2, solid: false, ..SHOT } });
    // 들어온 문은 벽 밖이 하늘이라, 첫 몇 걸음은 눈이 문 안에 들게 바짝 따라간다.
    let near = Shot { back: 4.4, up: 2.0, ahead: 5.0, aim: 1.2, ..SHOT };
    l.shot(door().0 - v(8.0, 2.0, 8.0), door().0 + v(8.0, 5.0, 8.0), View::Chase { way: Way::Stairs(&LINES), shot: near });
    super::doorway(l, &LINES, self::out());
    stairs(l, COURT, &LINES, SHOT);
    // 갱 맨 밑의 등을 보고, 건너편 문을 보고, 등 뒤로 온다.
    let (at, out) = door();
    let (eye, goal) = (spot(COURT, 13.0, 330.0, 75.0), self::out().0 + v(0.0, 2.0, 0.0));
    l.floor_mut().reveals.push((COURT, View::Rail { run: [Vec3::ZERO; 2], eye: [eye, at + out * 2.2 + v(0.0, 3.0, 0.0)], look: [c + v(0.0, 3.4, 0.0), goal], lens: 62.0 }));
}

pub(crate) fn step(w: &mut World) {
    slam::step(w);
    cross(w, COURT);
}

pub(crate) fn deed(w: &mut World, i: usize, deed: Deed) -> bool {
    slam::deed(w, i, deed);
    false
}

pub(crate) fn bot(_: &World, _: usize) -> Option<Input> {
    None
}

#[cfg(test)]
pub(crate) fn waits(_: &World, _: usize) -> bool {
    false
}
