//! 방 0 "먹줄 마당"(y 66 → 58.4 → 64). 갱의 둘레를 감아 둑으로 내려가, 매달린 방의 비탈을 타고 윗길에 오른다.
//!
//! 규칙은 하나다: 내려찍은 쪽이 내려간다. 널다리에서 작게 배우고 매달린 방에서 크게 쓴다. 둘 다 건너편 끝이 걸쇠를 쳐서 추를 떨구고, 추가 창살을 끌어 올린다.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_3, FRAC_PI_6};
use std::sync::LazyLock;

use glam::{Quat, Vec3};

use super::{AXIS, COURT, WALL, along, begin, camp, cross, curve, end, fence, lane, line, polar, rail, shell, spot, stairs, tale};
use crate::camera::{Act, Shot, View, Way, Zone};
use crate::folk::Pose;
use crate::glass::grate;
use crate::heart::slam::{self, CATCH, CREAK, Hang, Kind, LOOSE, SLAM};
use crate::level::{Block, Level, Look, Switch, SwitchKind};
use crate::rooms::{Bot, bell};
use crate::rpg::{Event, Skill};
use crate::spell::Spell;
use crate::story::Speaker::{One, Two};
use crate::story::{Line, say};
use crate::turn::Motion;
use crate::works::Deed;
use crate::{Input, Player, RADIUS, World};

/// 이 방의 장치가 기억하는 것.
#[derive(Clone, Default, Debug)]
pub struct Works {
    /// 널다리의 벌과 스위치, 빠르기, 찍혀서 눕는 중인지.
    pub leaf: usize,
    lamp: usize,
    speed: f32,
    struck: bool,
    /// 저마다 아무것도 누르지 않은 틱과, 방을 마지막으로 굴려 본 틱.
    still: [u32; 2],
    tried: [Option<u32>; 2],
}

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
/// 널다리가 걸린 데는 `LINES`의 이 점에서 저 점까지다. 반폭, 쉴 때 기운 각도, 굴대가 윗면에서 묻힌 깊이.
pub const SPAN: [usize; 2] = [24, 37];
pub const LEAF: f32 = 2.7;
pub const TILT: f32 = 0.235;
pub const SUNK: f32 = 0.6;
/// 들린 끝에 달린 돌추의 두께와 높이. 널 밑으로 걸어 들어가지 못하게 막는다.
pub const WEIGHT: [f32; 2] = [0.7, 2.1];
/// 길의 돌판들: `LINES`의 두 점과, 갱 쪽으로 처진 각도(도).
pub const PLATES: [(usize, usize, f32); 7] = [(0, 9, 0.0), (9, 17, 2.6), (17, 24, -2.4), (37, 45, 0.0), (45, 55, 3.4), (55, 65, -3.0), (65, 88, 0.0)];
/// 창살을 낀 가로벽: 두께의 두 낯(x), 안쪽 끝과 바깥 끝(z), 밑과 꼭대기, 문의 반폭과 높이.
pub const CROSS: [[f32; 2]; 3] = [[-13.0, -11.4], [13.6, 33.4], [51.0, 74.4]];
/// 가로벽의 안쪽 끝을 갱 쪽으로 이은 목재 가림벽: 그 끝(z)과, 밑과 꼭대기. 널다리에서 갱 위로 뛰어 벽을 돌아가지 못한다.
pub const HOARD: [f32; 3] = [6.0, 57.5, 73.0];
pub const GATE: [f32; 2] = [2.5, 4.6];
/// 창살의 발치 둘: 가로벽의 것과, 윗길 회랑의 어귀.
pub const GRATES: [Vec3; 2] = [Vec3::new(-12.2, 61.98, 25.45), Vec3::new(-17.6, LEDGE, -20.05)];
/// 윗길의 회랑: `part(3)`의 이 점부터 문까지, 벽까지의 거리, 처마와 용마루의 높이.
pub const EAVES: usize = 11;
pub const HALL: f32 = 1.8;
pub const ROOF: [f32; 2] = [4.5, 6.9];
/// 매달린 방의 굴대와 안벽까지. 아성의 가운데에서 잰다.
pub const AXLE: Vec3 = Vec3::new(0.0, BANK + 10.0, -24.0);
pub const ROOM: f32 = 10.0;
/// 톱니에 물린 방의 서쪽 끝에서 윗길로 건너는 턱: 서쪽과 동쪽, 북쪽과 남쪽 끝.
pub const SILL: [[f32; 2]; 2] = [[-18.0, -11.0], [-21.9, -18.7]];
/// 난간길의 동쪽 끝에 잇댄 마루. 덩굴을 던지는 자리다: 서쪽과 동쪽, 북쪽과 남쪽 끝.
pub const LANDING: [[f32; 2]; 2] = [[-3.4, 3.4], [-21.9, -18.3]];
/// 스위치의 번호. 이 방은 0..10을 쓴다.
pub const PLANKED: usize = 1;
pub const HUNG: usize = 2;
const ORBS: [usize; 2] = [3, 4];

/// 톱니에 물려 서쪽이 들린 방의 바닥. `x`는 아성의 가운데에서 잰다.
fn slope(x: f32, z: f32) -> Vec3 {
    let foot = AXLE + Quat::from_rotation_z(-FRAC_PI_6) * Vec3::new(-ROOM, -ROOM, 0.0);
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
    // 널다리의 두 끝에 하나씩 서서 그 가운데까지 비춘다. 건너편 것은 갱 쪽에 서서, 창살로 드는 사람의 등 뒤를 따라가는 눈을 막지 않는다.
    let ends = [(SPAN[0] - 1, 2.25), (SPAN[1] + 1, -2.25)].map(|(n, by)| super::beside(way, by)[n]);
    [along(&way[..SPAN[0] - 6], 8.6, 2.25), ends.into(), along(&way[SPAN[1] + 6..], 8.6, 2.25), along(walk, 8.6, -1.4), along(high, 8.6, -1.3)].concat()
}

const SHOT: Shot = Shot { back: 9.0, up: 4.4, ahead: 5.0, aim: 1.0, lens: 62.0, solid: true };

/// 매달린 방을 갱 쪽에서 통째로 보는 화면.
const WHOLE: Shot = Shot { back: 18.0, up: 3.4, ahead: 0.0, aim: 5.0, lens: 56.0, solid: false };

/// 매달린 방의 화면. 구르는 동안에는 통째로 보고, 물리면 속에 있는 사람을 비탈의 위쪽으로 돌려세운다.
fn whole(ramped: bool) -> Zone {
    let v = |x: f32, y: f32, z: f32| AXIS[COURT] + Vec3::new(x, y, z);
    if ramped {
        let shot = Shot { back: 6.0, up: 2.4, ahead: 4.0, aim: 1.6, ..WHOLE };
        return Zone { low: v(-3.0, 50.0, -30.0), high: v(16.0, 90.0, -21.9), view: View::Chase { way: Way::Line(Vec3::NEG_X), shot }, act: Act::Keep };
    }
    Zone { low: v(-9.0, 50.0, -30.0), high: v(16.0, 90.0, -16.0), view: View::Chase { way: Way::Line(Vec3::NEG_Z), shot: WHOLE }, act: Act::Both }
}

/// 널다리의 굴대와, 누웠을 때의 방향과 길이의 반.
pub fn pivot() -> (Vec3, Quat, f32) {
    let (at, rot, long) = crate::roof::lie(SPAN.map(|n| part(0)[n]));
    (at - rot * Vec3::Y * SUNK, rot, long / 2.0 - 0.2)
}

/// 널다리의 상자 둘. 쉬는 동안 들머리 쪽 끝이 들려 있다.
fn leaf(l: &mut Level) {
    let (at, flat, long) = pivot();
    let rest = flat * Quat::from_rotation_z(-TILT);
    let half = Vec3::new(long, 0.25, LEAF);
    let boxes = [(Vec3::Y * (SUNK - half.y), half), (Vec3::new(WEIGHT[0] / 2.0 - long, SUNK - WEIGHT[1] / 2.0, 0.0), Vec3::new(WEIGHT[0], WEIGHT[1], 2.0 * LEAF) / 2.0)];
    let boxes = boxes.map(|(off, half)| {
        l.blocks.push(Block { center: at + rest * off, half, rot: rest, look: Look::Stage });
        l.blocks.len() - 1
    });
    let set = l.turning(&boxes, Motion::Turn { at, axis: flat * Vec3::Z, angle: TILT }, camp(camps()[0]));
    l.switches.push(Switch { kind: SwitchKind::Landing, ..bell(PLANKED, at, None) });
    let lamp = l.switches.len() - 1;
    let works = &mut l.floor_mut().fort.court;
    (works.leaf, works.lamp) = (set, lamp);
}

/// 길을 가로막은 무너진 벽과, 윗길을 덮은 회랑. 창살이 하나씩 끼어 있어 장치를 풀어야 지난다.
fn gates(l: &mut Level) {
    let v = |x: f32, y: f32, z: f32| AXIS[COURT] + Vec3::new(x, y, z);
    let ([[west, east], [inner, outer], [low, top]], [half, high], [cross, hall]) = (CROSS, GATE, GRATES);
    for (y, z) in [([low, top], [inner, cross.z - half]), ([low, top], [cross.z + half, outer]), ([cross.y + high, top], [cross.z - half, cross.z + half]), ([low, cross.y - 0.7], [cross.z - half, cross.z + half])] {
        l.wall(v(west, y[0], z[0]), v(east, y[1], z[1]), Look::Stage);
    }
    l.wall(v(west, HOARD[1], HOARD[0]), v(east, HOARD[2], inner), Look::Stage);
    let road = &part(3)[EAVES..];
    [HALL, -HALL].into_iter().for_each(|side| fence(l, road, side, ROOF[0]));
    for pair in road.windows(2) {
        let (at, rot, long) = crate::roof::lie([pair[0], pair[1]]);
        l.blocks.push(Block { center: at + Vec3::Y * (ROOF[0] + ROOF[1]) / 2.0, half: Vec3::new(long / 2.0 + 0.1, (ROOF[1] - ROOF[0]) / 2.0, HALL + 0.4), rot, look: Look::Stage });
    }
    grate(l, PLANKED, AXIS[COURT] + cross, 90.0, half, high);
    grate(l, HUNG, AXIS[COURT] + hall, 90.0, HALL, ROOF[0]);
    // 문틀과 회랑 사이의 틈을 메운 벽. 난간길에서 뛰어올라 문으로 곧장 들지 못한다.
    let (at, inward) = out();
    for side in [1.0, -1.0] {
        let middle = at + inward * 0.3 + inward.cross(Vec3::Y) * side * (HALL + 1.0);
        l.blocks.push(Block { center: middle + Vec3::Y * 1.0, half: Vec3::new(0.4, 5.9, 1.05), rot: Quat::from_rotation_arc(Vec3::X, inward), look: Look::Stage });
    }
}

pub(crate) fn level(l: &mut Level) {
    let v = Vec3::new;
    shell(l, AXIS[COURT], WALL, [50.0, 92.0], &[[330.0, 5.0, 66.0], [145.0, 5.0, LEDGE]]);
    super::shut(l, door(), HALF[0]);
    for (from, to, roll) in PLATES {
        let first = l.blocks.len();
        lane(l, &part(0)[from..=to], HALF[0]);
        for (b, foot) in l.blocks[first..].iter_mut().zip(part(0)[from..].windows(2)) {
            let (foot, tip) = (foot[0].midpoint(foot[1]), b.rot * Quat::from_rotation_x(roll.to_radians()));
            (b.center, b.rot) = (foot + tip * b.rot.inverse() * (b.center - foot), tip);
        }
    }
    leaf(l);
    gates(l);
    // 난간길의 끝은 방이 도는 자리라, 바닥은 그 앞에서 멎고 마루가 잇는다.
    lane(l, &part(1)[..FINE * 3 + 4], HALF[1]);
    lane(l, part(3), HALF[2]);
    let c = AXIS[COURT];
    l.wall(c + v(SILL[0][0], LEDGE - 0.4, SILL[1][0]), c + v(SILL[0][1], LEDGE, SILL[1][1]), Look::Stage);
    l.wall(c + v(LANDING[0][0], BANK - 0.4, LANDING[1][0]), c + v(LANDING[0][1], BANK, LANDING[1][1]), Look::Stage);
    for side in [1.0, -1.0] {
        rail(l, &super::beside(&part(3)[FINE..=EAVES], side * (HALF[2] - 0.12)), 0.9);
    }
    slam::hang(l, Hang { at: c + AXLE, half: ROOM, kind: Kind::Catch { both: false }, open: None, group: HUNG, ledge: Some([c + v(-26.0, LEDGE, -23.0), c + v(-16.0, LEDGE + 4.0, -18.0)]), refuge: camp(camps()[1]) });
    // 석공의 궤에서 두 기술을 얻는다. 길 가운데라 그냥 지나칠 수 없다.
    l.switch(SwitchKind::Orb(Skill::Pound), ORBS[0], spot(COURT, 22.5, 303.0, 64.9 + 1.2));
    l.switch(SwitchKind::Orb(Skill::Earth), ORBS[1], spot(COURT, 24.0, 160.0, BANK + 1.3));
    l.floor_mut().zones.push(whole(false));
    // 회랑과 가로벽의 문 속에서는 낮고 가깝게 따라간다.
    let chase = |shot| View::Chase { way: Way::Stairs(&LINES), shot };
    l.shot(c + v(-24.6, LEDGE - 0.5, -23.0), c + v(-15.4, LEDGE + 4.6, -17.0), chase(Shot { back: 4.2, up: 1.5, ahead: 4.0, aim: 1.2, solid: true, ..SHOT }));
    l.shot(c + v(-21.5, 55.0, -30.0), c + v(5.0, 76.0, -15.5), chase(Shot { back: 4.8, up: 2.2, ahead: 4.0, aim: 1.2, solid: false, ..SHOT }));
    l.shot(c + v(-21.0, 57.0, 20.0), c + v(-9.0, 68.0, 31.0), chase(Shot { back: 6.4, up: 1.8, ahead: 5.0, aim: 1.2, ..SHOT }));
    // 들어온 문은 벽 밖이 하늘이라, 첫 몇 걸음은 눈이 문 안에 들게 바짝 따라간다.
    let near = Shot { back: 4.4, up: 2.0, ahead: 5.0, aim: 1.2, ..SHOT };
    l.shot(door().0 - v(8.0, 2.0, 8.0), door().0 + v(8.0, 5.0, 8.0), chase(near));
    super::doorway(l, &LINES, self::out());
    stairs(l, COURT, &LINES, SHOT);
    // 회랑의 창살은 구르는 방에서 보이지 않는 데 있다. `grate`가 적은 0틱을 걷어, 오르는 동안 놀이를 멈추고 비춘다.
    l.floor_mut().beats.retain(|b| b.0 != HUNG);
    // 갱 맨 밑의 등을 보고, 건너편 문을 보고, 등 뒤로 온다.
    let (at, out) = door();
    let (eye, goal) = (spot(COURT, 13.0, 330.0, 75.0), self::out().0 + v(0.0, 2.0, 0.0));
    l.floor_mut().reveals.push((COURT, View::Rail { run: [Vec3::ZERO; 2], eye: [eye, at + out * 2.2 + v(0.0, 3.0, 0.0)], look: [c + v(0.0, 3.4, 0.0), goal], lens: 62.0 }));
}

/// 매달린 방이 서쪽을 든 채 물려 있어 비탈이 길이 되었는지.
fn ramped(w: &World) -> bool {
    let c = &w.level.floor.as_ref().expect("층 안이다").heart.cradles[0];
    c.caught() && c.westward()
}

pub(crate) fn step(w: &mut World) {
    let tick = w.tick;
    let mut works = w.level.floor_mut().fort.court.clone();
    // 굴려 보았는데 짝이 가만히 있으면 방이 저 혼자 톱니에 걸리고, 2P의 무게로도 구른다.
    for (still, p) in works.still.iter_mut().zip(&w.players) {
        *still = if p.as_ref().is_some_and(|p| p.active() && p.held.stick.length() < 0.2 && p.held.look == glam::Vec2::ZERO && !(p.held.jump || p.held.spell || p.held.special)) { *still + 1 } else { 0 };
    }
    let help = (0..2).any(|i| works.still[1 - i] >= IDLE && works.tried[i].is_some_and(|t| t + 60 < tick));
    w.level.floor_mut().heart.cradles[0].help = help;
    slam::step(w);
    let open = ramped(w);
    let (now, old) = (whole(open), whole(!open));
    w.level.floor_mut().zones.iter_mut().filter(|z| z.view == old.view).for_each(|z| *z = now);
    // 찍힌 널은 눕고, 살살 밟힌 널은 출렁였다가 도로 기운다. 다 누운 끝이 걸쇠를 쳐야 창살의 추가 떨어진다.
    let value = w.level.floor_mut().sets[works.leaf].value;
    works.speed += if works.struck { 0.0008 } else if w.level.group_on(PLANKED, tick) { 0.0 } else { -0.0006 };
    let next = (value + works.speed).clamp(0.0, 1.0);
    if !w.turn(works.leaf, next) || next == 0.0 || next == 1.0 {
        works.speed = 0.0;
    }
    if works.struck && next == 1.0 && works.speed == 0.0 && w.level.floor_mut().sets[works.leaf].value == 1.0 {
        works.struck = false;
        w.level.switches[works.lamp].on_until = u32::MAX;
        w.notify(Event::Cue(CATCH), part(0)[SPAN[1]]);
    }
    w.level.floor_mut().fort.court = works;
    // 혼자면 등에서 비친 짝이 난간길에서 줄을 당겨 준다.
    if let (true, Some(p)) = (w.solo(), w.players.iter().flatten().next()) {
        let off = p.pos - AXIS[COURT];
        let c = &w.level.floor.as_ref().expect("층 안이다").heart.cradles[0];
        if !c.pawled() && off.z < -14.0 && (-20.0..14.0).contains(&off.x) {
            let pull = c.speed != 0.0 || c.caught();
            super::shade(w, AXIS[COURT] + SHADOW, Vec3::new(-0.75, 0.0, -0.66), if pull { Pose::Pull } else { Pose::Look });
        }
    }
    if !w.solo() && w.players[0].as_ref().is_some_and(|p| at_room(w, p) && p.pos.z < AXIS[COURT].z + AXLE.z + slam::DEEP[1]) {
        tale::call(w, CALLS[0]);
    }
    // 창살이 오르기 전에는 문의 옆이나 밑으로 뛰어올라도 다음 방으로 가지 않는다.
    if w.level.group_on(HUNG, tick) {
        cross(w, COURT);
    }
}

/// 매달린 방에서 한 번씩 외친다. 찍은 다음에 던져야 한다는 차례를 알린다.
const CALLS: [&[Line]; 2] = [&[say(One, "찍는다.")], &[say(Two, "아직이다. ...지금.")]];

/// 짝이 이만큼 아무것도 누르지 않으면 쉬는 것으로 친다.
const IDLE: u32 = 180;
/// 혼자일 때 그림자 짝이 서는 자리.
pub const SHADOW: Vec3 = Vec3::new(-6.6, BANK, -18.9);

/// `i`번이 바닥을 밟았다. 널다리의 들린 끝을 세게 밟으면 눕는다.
pub(crate) fn deed(w: &mut World, i: usize, deed: Deed) -> bool {
    let force = match deed {
        Deed::Pound => slam::THUD,
        // 1P에게는 내려찍기가 있으므로 뛰어내린 것으로는 눕히지 않는다.
        Deed::Land(speed) if i == 1 => speed,
        _ => 0.0,
    };
    let Some(pos) = w.players[i].as_ref().filter(|_| force > slam::TAP).map(|p| p.pos) else { return false };
    let floor = w.level.floor.as_ref().expect("층 안이다");
    let on = |set: usize| floor.sets[set].blocks.iter().any(|b| w.level.blocks[b.0].holds(pos));
    if on(floor.heart.cradles[0].set) {
        w.level.floor_mut().fort.court.tried[i] = Some(w.tick);
        if i == 0 && !w.solo() && force >= slam::THUD && !ramped(w) {
            tale::call(w, CALLS[1]);
        }
        slam::deed(w, i, deed);
        return false;
    }
    let works = &floor.fort.court;
    if !on(works.leaf) || works.struck || w.level.group_on(PLANKED, w.tick) {
        return false;
    }
    let (at, flat, _) = pivot();
    let hard = force >= slam::THUD;
    let works = &mut w.level.floor_mut().fort.court;
    (works.speed, works.struck) = (0.011, hard && (pos - at).dot(flat * Vec3::X) < -1.5);
    if works.struck {
        w.notify(Event::Cue(LOOSE), at);
    }
    w.notify(Event::Cue(if hard { SLAM } else { CREAK }), pos - Vec3::Y * RADIUS);
    false
}

/// 널다리를 눕히기 전에 그 앞이나 위에 있는지.
fn at_plank(w: &World, p: &Player) -> bool {
    let [r, a] = polar(COURT, p.pos);
    !w.level.group_on(PLANKED, w.tick) && r > 14.0 && (BARS - 1.0..PLANK[0] + 4.0).contains(&a)
}

/// 비탈이 나기 전에 매달린 방이나 그 앞의 난간길에 있는지.
fn at_room(w: &World, p: &Player) -> bool {
    let off = p.pos - AXIS[COURT];
    !ramped(w) && off.z < -16.0 && (-9.0..14.0).contains(&off.x)
}

/// `i`번이 지금 뛰어 찍을 자리에 있는지: 널다리의 들린 끝과, 매달린 방의 동쪽 끝. 화면이 버튼을 띄운다.
pub fn strikes(w: &World, i: usize) -> bool {
    let court = w.place() == crate::castle::Place::Keep && w.room() == Some(COURT);
    let Some(p) = w.players[i].as_ref().filter(|p| court && p.active()) else { return false };
    let (at, flat, long) = pivot();
    let off = p.pos - AXIS[COURT];
    let cradle = &w.level.floor.as_ref().expect("층 안이다").heart.cradles[0];
    at_plank(w, p) && (at - flat * Vec3::X * (long - 1.6) - p.pos).with_y(0.0).length() < 3.4
        || at_room(w, p) && (i == 0 || cradle.help) && cradle.speed == 0.0 && off.x > 4.5 && off.z < AXLE.z + slam::DEEP[1]
}

/// 2P가 줄을 맬 때가 아닌지: 방이 이미 물렸거나, 혼자라 그림자가 대신 맨다. 화면이 덩굴의 표를 거둔다.
pub fn tied(w: &World) -> bool {
    w.place() == crate::castle::Place::Keep && w.room() == Some(COURT) && (w.solo() || ramped(w))
}

/// 그 자리에서 뛰어 바닥을 찍는다. 2P는 두 번 뛰어 무게로 밟는다.
fn thump(b: &Bot) -> Input {
    let (p, press) = (b.p, b.w.tick % 4 < 2);
    if p.ground.is_some() {
        return Input { jump: press, ..Input::default() };
    }
    let again = b.i == 1 && p.air_jump && p.vel.y < 1.0 && press;
    Input { jump: p.vel.y > 0.0 || again, special: b.i == 0 && p.vel.y < 4.0 && press, ..Input::default() }
}

pub(crate) fn bot(w: &World, i: usize) -> Option<Input> {
    work(w, i, w.solo() || i == 0)
}

/// `strikes`면 찍는 사람이고, 아니면 덩굴을 매는 사람이다.
fn work(w: &World, i: usize, strikes: bool) -> Option<Input> {
    let p = w.players[i].as_ref()?;
    let b = Bot::new(w, i, p);
    let c = AXIS[COURT];
    let v = |x: f32, z: f32| c + Vec3::new(x, BANK, z);
    if at_plank(w, p) {
        let (at, flat, long) = pivot();
        let stand = at + flat * Vec3::X * if strikes { 1.6 - long } else { -long - 4.0 } + flat * Vec3::Z * b.lane;
        let off = (stand - p.pos).with_y(0.0).length();
        let near = off < 1.2 && b.feet().y > at.y;
        return Some(if strikes && near { thump(&b) } else if off > 1.0 { b.go(stand.x, stand.y + if strikes { 2.0 } else { 0.0 }, stand.z) } else { Input::default() });
    }
    if !at_room(w, p) {
        // 비탈의 밑에서 깬 사람은 먼저 길이 난 데까지 오른다.
        let low = p.pos.z < c.z + AXLE.z + slam::DEEP[1] && p.pos.x > c.x - 3.0 && ramped(w);
        return low.then(|| b.walk(v(-6.0, -25.2)));
    }
    let cradle = &w.level.floor.as_ref()?.heart.cradles[0];
    let inside = p.pos.z < c.z + AXLE.z + slam::DEEP[1] + 0.2;
    if !strikes {
        // 바닥이 어느 쪽으로 구르든 서쪽 끝이 들렸을 때 맨다.
        let ready = cradle.speed.abs() > 0.004 && cradle.westward() && (cradle.angle.rem_euclid(FRAC_PI_2) - FRAC_PI_3).abs() < 0.35;
        let stand = v(THROW.x, THROW.z);
        if inside {
            return Some(b.walk(stand));
        }
        let ring = cradle.rings().map(|n| w.level.anchors[n].pos).filter(|r| r.x < c.x - 5.0).min_by(|a, b| a.y.total_cmp(&b.y))?;
        let (stick, aimed) = crate::heart::bot::line_up(w, i, stand, ring);
        return Some(Input { stick, ..b.cast(Spell::Vine, aimed && ready) });
    }
    // 동쪽 끝을 찍으면 서쪽이 들린다.
    let stand = v(AXLE.x + 8.6, AXLE.z - 1.2);
    if !inside {
        return Some(b.walk(if (p.pos.x - c.x).abs() < 9.0 { v(p.pos.x - c.x + 1.0, AXLE.z) } else { v(0.0, AXLE.z) }));
    }
    let mate = w.players[1 - i].as_ref().filter(|m| m.active() && !w.solo());
    let ready = mate.is_none_or(|m| (m.pos - v(THROW.x, THROW.z)).with_y(0.0).length() < 1.5 || w.level.floor.as_ref().is_some_and(|f| f.fort.court.still[1 - i] >= IDLE));
    let near = (stand - p.pos).with_y(0.0).length() < 1.2;
    Some(if near && (cradle.speed == 0.0 && ready || p.ground.is_none()) { thump(&b) } else if near { Input::default() } else { b.walk(stand) })
}

/// 2P가 덩굴을 던지는 자리. 바닥에 분필로 발자국이 그려져 있다.
pub const THROW: Vec3 = Vec3::new(1.4, BANK, -19.8);

#[cfg(test)]
pub(crate) fn waits(w: &World, i: usize) -> bool {
    w.players[i].as_ref().is_some_and(|p| at_plank(w, p) || at_room(w, p))
}

/// 두 장치를 다 푼 채로 놓는다.
#[cfg(test)]
pub(crate) fn solve(l: &mut Level) {
    slam::catch(l, 0);
    let works = l.floor_mut().fort.court.clone();
    l.settle(works.leaf, 1.0);
    l.switches[works.lamp].on_until = u32::MAX;
}

#[cfg(test)]
mod tests {
    use super::super::ATTIC;
    use super::super::tests::{ALL, run, wake};
    use super::*;
    use glam::Vec2;

    fn at(w: &World, i: usize) -> Vec3 {
        w.players[i].as_ref().unwrap().pos - AXIS[COURT]
    }

    fn cradle(w: &World) -> &slam::Cradle {
        &w.level.floor.as_ref().unwrap().heart.cradles[0]
    }

    /// 매달린 방 앞에 선 사람들. 1P는 방 속의 동쪽 끝, 2P는 분필 발자국이다.
    fn room(players: &[usize]) -> World {
        let mut w = wake(players, 1, 0.0);
        for &i in players {
            let spot = if i == 0 || players.len() == 1 { AXLE + Vec3::new(8.6, RADIUS - ROOM, -1.2) } else { THROW + Vec3::Y * RADIUS };
            w.players[i].as_mut().unwrap().seat(AXIS[COURT] + spot, Vec3::NEG_Z);
        }
        w.cut_cameras();
        (0..20).for_each(|_| w.step([Input::IDLE; 2]));
        w
    }

    fn strike(w: &mut World, i: usize) {
        let from = cradle(w).angle;
        assert!(run(w, 300, |w, n| if n == i { thump(&Bot::new(w, n, w.players[n].as_ref().unwrap())) } else { Input::IDLE }, |w| cradle(w).speed.abs() > 0.004), "{from}");
    }

    /// 찍을 자리에 선 사람에게만 버튼을 알리고, 장치를 다 풀면 거둔다.
    #[test]
    fn the_strike_is_shown_where_it_works() {
        let mut w = wake(&[0, 1], 0, 0.0);
        let (hub, flat, long) = pivot();
        let end = hub - flat * Vec3::X * (long - 1.6) + Vec3::Y * 3.0;
        let floor = AXIS[COURT] + Vec3::new(8.6, BANK + 1.0, -25.2);
        let put = |w: &mut World, at: Vec3| {
            w.players.iter_mut().flatten().for_each(|p| p.pos = at);
            [0, 1].map(|i| strikes(w, i))
        };
        assert_eq!([put(&mut w, end), put(&mut w, floor), put(&mut w, floor - Vec3::X * 9.0)], [[true, true], [true, false], [false, false]]);
        assert!(!tied(&w));
        solve(&mut w.level);
        assert_eq!([put(&mut w, end), put(&mut w, floor)], [[false; 2]; 2]);
        assert!(tied(&w));
    }

    /// 들린 끝을 내려찍어야 널이 눕고, 다 누운 다음에 창살이 오른다. 낮은 끝을 찍거나 살살 밟으면 출렁이고 만다.
    #[test]
    fn the_plank_opens_the_bars() {
        for (i, far, opens) in [(0, 1.6, true), (1, 1.6, true), (0, 12.6, false)] {
            let mut w = wake(&[i], 0, 0.0);
            w.party.learn(Skill::Pound);
            let (hub, flat, long) = pivot();
            let up = if far < 5.0 { 2.6 } else { -0.4 };
            w.players[i].as_mut().unwrap().seat(hub + flat * Vec3::X * (far - long) + Vec3::Y * up, flat * Vec3::X);
            (0..30).for_each(|_| w.step([Input::IDLE; 2]));
            let value = |w: &World| { let f = w.level.floor.as_ref().unwrap(); f.sets[f.fort.court.leaf].value };
            let mut lit = None;
            for t in 0..400u32 {
                let b = Bot::new(&w, i, w.players[i].as_ref().unwrap());
                let input = if t < 60 { thump(&b) } else { Input::IDLE };
                w.step([input; 2]);
                if w.level.group_on(PLANKED, w.tick) {
                    assert_eq!(value(&w), 1.0);
                    lit = lit.or(Some(t));
                }
            }
            assert_eq!(lit.is_some(), opens, "{i} {far}");
            assert_eq!(value(&w), if opens { 1.0 } else { 0.0 }, "{i} {far}");
            assert_eq!(w.level.gates.iter().any(|g| g.group == PLANKED && g.t >= 1.0), opens);
            assert!(lit.is_none_or(|t| t < 200), "{lit:?}");
        }
    }

    /// 창살을 두고는 두 번 뛰고 대시하고 돌기둥을 디뎌도 넘거나 돌아가거나 밑으로 지나지 못한다. 넘어가면 창살이 뜻을 잃는다.
    #[test]
    fn no_gate_can_be_jumped() {
        let mut best = [f32::MAX; 2];
        for (gate, starts) in [(0, vec![part(0)[31], part(0)[35], part(0)[38] - Vec3::Z * 2.4]), (1, vec![AXIS[COURT] + Vec3::new(-16.4, LEDGE, -20.1), AXIS[COURT] + Vec3::new(-12.0, LEDGE, -19.0)])] {
            for from in starts {
                for (aim, turn, dash, pillar) in (0..8).flat_map(|a| [14, 30, 46].map(move |t| (a, t))).flat_map(|(a, t)| [(a, t, 20, false), (a, t, 44, false), (a, t, 44, true)]) {
                    let mut w = wake(&[0], 0, 0.0);
                    w.party.learn(Skill::Earth);
                    let way = Quat::from_rotation_y(aim as f32 * std::f32::consts::FRAC_PI_4) * Vec3::X;
                    let rise = if pillar { 3.0 } else { 0.0 };
                    if pillar {
                        l_pillar(&mut w, from);
                    }
                    w.players[0].as_mut().unwrap().seat(from + Vec3::Y * (RADIUS + 0.05 + rise), way);
                    w.cut_cameras();
                    // 벽 너머의 바닥을 겨누고 돈다.
                    let behind = if gate == 0 { part(0)[46] } else { part(3)[20] };
                    for t in 0..150u32 {
                        let b = Bot::new(&w, 0, w.players[0].as_ref().unwrap());
                        let goal = if t < turn { b.feet() + way * 8.0 } else { behind };
                        let mut input = b.walk(goal);
                        input.jump = (4..18).contains(&t) || (30..44).contains(&t);
                        input.dash = t == dash;
                        w.step([input, Input::IDLE]);
                        let p = at(&w, 0);
                        if w.players[0].as_ref().unwrap().ground.is_some() {
                            let past = if gate == 0 { beyond(&w, 0) } else { p.x < GRATES[1].x - 0.4 && p.z < -15.0 && (LEDGE..LEDGE + ROOF[1]).contains(&p.y) };
                            assert!(!past, "창살 {gate} {} {aim} {turn} {dash} {pillar}: {p}", from - AXIS[COURT]);
                        }
                        best[gate] = best[gate].min(p.distance(behind - AXIS[COURT]));
                    }
                }
            }
        }
        println!("너머까지 가장 가까이 {best:?}");
    }

    /// 첫 창살 너머의 길에 섰는지. 갱을 건너뛴 사람도 치도록 각으로 잰다.
    fn beyond(w: &World, i: usize) -> bool {
        let p = w.players[i].as_ref().unwrap();
        let [r, a] = polar(COURT, p.pos);
        p.ground.is_some() && r > super::super::SHAFT && (100.0..BARS - 3.0).contains(&a) && p.pos.y > BANK - 1.0
    }

    /// 널다리에서 갱 위로 뛰어 가로벽의 안쪽 끝을 돌아가지 못한다. 벽의 끝을 스쳐 그 너머의 길을 겨눈다.
    #[test]
    fn nobody_leaps_round_the_wall() {
        let mut bad = vec![];
        for (i, n, side, lift) in (0..2).flat_map(|i| [24, 27, 30, 33].into_iter().flat_map(move |n| [(-2.3, 0.0), (0.0, 0.0), (0.0, 3.0)].map(|(s, l)| (i, n, s, l)))) {
            let from = super::super::beside(&part(0)[n..=n + 1], side)[0];
            for (goal, round) in [58, 64, 72].into_iter().flat_map(|g| [None, Some(1.0)].map(|r| (g, r))) {
                for (again, dash) in [(40, 20), (34, 60)] {
                    let mut w = wake(&[i], 0, 0.0);
                    if lift > 0.0 {
                        l_pillar(&mut w, from);
                    }
                    let edge = AXIS[COURT] + Vec3::new(CROSS[0][0], 60.0, HOARD[0]);
                    w.players[i].as_mut().unwrap().seat(from + Vec3::Y * (RADIUS + 0.1 + lift), (edge - from).with_y(0.0).normalize());
                    w.cut_cameras();
                    for t in 0..170u32 {
                        let b = Bot::new(&w, i, w.players[i].as_ref().unwrap());
                        let to = round.filter(|_| b.p.pos.x > edge.x).map_or(part(0)[goal], |r| edge - Vec3::Z * r);
                        let input = Input { jump: (4..20).contains(&t) || (again..again + 16).contains(&t) || t > 70 && t % 24 < 12, dash: t == dash, ..b.walk(to) };
                        w.step([input; 2]);
                        if beyond(&w, i) {
                            bad.push((i, n, side, lift, goal, round, again, dash, at(&w, i)));
                            break;
                        }
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{} {:?}", bad.len(), &bad[..bad.len().min(12)]);
    }

    /// 돌기둥만 한 디딤돌.
    fn l_pillar(w: &mut World, at: Vec3) {
        w.level.wall(at - Vec3::new(0.8, 0.0, 0.8), at + Vec3::new(0.8, 3.0, 0.8), Look::Stage);
    }

    /// 방이 어떻게 구르든, 찍은 사람과 난간길의 짝은 서 있고 끼이지 않는다. 찍은 다음에 걷거나 뛰어도 그렇다.
    #[test]
    fn nobody_is_crushed() {
        for (x, k) in [-8.6, -4.0, 0.6, 4.0, 8.6].into_iter().flat_map(|x| (0..5).map(move |k| (x, k))) {
            let mut w = room(&[0, 1]);
            w.players[0].as_mut().unwrap().seat(AXIS[COURT] + AXLE + Vec3::new(x, RADIUS - ROOM, -1.0), Vec3::NEG_Z);
            (0..10).for_each(|_| w.step([Input::IDLE; 2]));
            strike(&mut w, 0);
            for t in 0..600u32 {
                let b = Bot::new(&w, 0, w.players[0].as_ref().unwrap());
                let to = [Vec3::ZERO, Vec3::X * 6.0, Vec3::X * -6.0, Vec3::Z * 3.0, Vec3::Z * -3.0][k];
                let input = Input { jump: t % 50 < 12 && k > 0, ..if k == 0 { Input::IDLE } else { b.walk(b.feet() + to) } };
                w.step([input, Input::IDLE]);
                // 난간길 너머로 뛰어내린 것은 떨어진 것이다.
                if at(&w, 0).z > -18.0 {
                    break;
                }
                for i in 0..2 {
                    let p = w.players[i].as_ref().unwrap();
                    assert!(p.active() && !w.level.blocks.iter().any(|b| b.solid() && b.push_out(p.pos, 0.3).is_some()), "{x} {k} {t} {i} {}", at(&w, i));
                }
            }
            assert_eq!(w.faints, 0, "{x} {k}");
        }
    }

    /// 동쪽 끝을 찍은 뒤 덩굴이 48틱 안에 나가면 마루의 어디서 던지든 서쪽이 들린 톱니에 걸린다.
    #[test]
    fn any_throw_in_time_catches() {
        for x in [-2.0, -0.5, 1.4, 2.8] {
            for wait in [2, 12, 24, 36, 48] {
                let mut w = room(&[0, 1]);
                w.players[1].as_mut().unwrap().seat(AXIS[COURT] + Vec3::new(x, BANK + RADIUS, THROW.z), Vec3::new(-10.0 - x, 0.0, -3.0).normalize());
                w.cut_cameras();
                strike(&mut w, 0);
                (0..wait).for_each(|_| w.step([Input::IDLE; 2]));
                let throw = |w: &World, i: usize| if i == 1 { Bot::new(w, 1, w.players[1].as_ref().unwrap()).cast(Spell::Vine, true) } else { Input::IDLE };
                run(&mut w, 20, throw, |w| w.level.floor.as_ref().unwrap().spells.vine.is_some());
                assert!(run(&mut w, 240, |_, _| Input::IDLE, ramped), "{x} {wait} {}", cradle(&w).angle);
            }
        }
    }

    /// 미리 맨 줄은 찍는 순간 끊어지고, 아무도 매지 않으면 반듯한 데까지 구르고 만다. 혼자면 저절로 걸린다.
    #[test]
    fn only_a_rope_in_time_holds_the_room() {
        let mut w = room(&[0, 1]);
        strike(&mut w, 0);
        assert!(!run(&mut w, 170, |_, _| Input::IDLE, ramped));
        assert!(cradle(&w).speed == 0.0 && !cradle(&w).caught());
        for i in 0..2 {
            let mut w = room(&[i]);
            strike(&mut w, i);
            assert!(run(&mut w, 200, |_, _| Input::IDLE, ramped), "{i}");
            assert!(w.shade().is_some() && w.level.group_on(HUNG, w.tick), "{i}");
        }
    }

    /// 짝이 가만히 서 있어도 3초쯤 뒤에는 혼자서 두 장치를 다 풀고 나간다. 어느 때부터 가만히 있든 그렇다.
    #[test]
    fn an_idle_partner_holds_nobody() {
        for (idle, from) in [(0, 0), (1, 0), (0, 500), (1, 500), (0, 800), (1, 800)] {
            let mut w = wake(&[0, 1], 0, 0.0);
            let press = |w: &World, i: usize| if i == idle && w.tick > from { Input::IDLE } else if w.solo() { w.bot(i) } else { alone(w, i) };
            let there = |w: &World| w.level.gates.iter().any(|g| g.group == HUNG && g.t >= 1.0) && at(w, 1 - idle).x < GRATES[1].x;
            assert!(run(&mut w, 60 * 60, press, there), "{idle} {from} {}", at(&w, 1 - idle));
        }
    }

    /// 짝이 할 일까지 제가 하려 드는 사람.
    fn alone(w: &World, i: usize) -> Input {
        work(w, i, true).unwrap_or_else(|| w.bot(i))
    }

    /// 물린 방의 낮은 쪽 어디에 있던 사람도 앞만 누르면 비탈을 올라 회랑으로 든다.
    #[test]
    fn forward_climbs_the_ramp() {
        for (x, z) in [(8.6, -1.2), (8.6, -3.4), (3.0, 1.0), (-1.0, -3.0), (-6.0, 1.2), (-8.6, -3.0)] {
            let mut w = room(&[0]);
            w.players[0].as_mut().unwrap().seat(AXIS[COURT] + AXLE + Vec3::new(x, RADIUS - ROOM, z), Vec3::NEG_Z);
            (0..5).for_each(|_| w.step([Input::IDLE; 2]));
            strike(&mut w, 0);
            run(&mut w, 200, |_, _| Input::IDLE, ramped);
            if !ramped(&w) {
                // 서쪽을 찍었으면 동쪽이 들린다. 한 번 더 찍는다.
                continue;
            }
            assert!(run(&mut w, 420, |w, i| if i > 0 { Input::IDLE } else { super::super::forward(w, 0) }, |w| at(w, 0).x < GRATES[1].x - 1.0 && at(w, 0).y > LEDGE), "{x} {z} {}", at(&w, 0));
        }
    }

    /// 봇이 장치를 기다리느라 300틱 넘게 서 있지 않는다.
    #[test]
    fn waits_are_short() {
        for players in ALL {
            let mut w = wake(players, 0, 0.0);
            let (mut still, mut most) = ([0u32; 2], 0);
            while w.room() == Some(COURT) {
                w.step([w.bot(0), w.bot(1)]);
                assert!(w.time() < 60 * 40, "{players:?} {:?}", at(&w, players[0]));
                for &i in players {
                    let p = w.players[i].as_ref().unwrap();
                    still[i] = if p.pos.distance(p.prev_pos) > 0.03 { 0 } else { still[i] + 1 };
                    most = most.max(still[i]);
                }
            }
            println!("{players:?} {}틱, 가장 길게 선 것 {most}틱", w.time());
            assert!(most <= 300, "{players:?} {most}");
            assert_eq!((w.falls, w.room()), (0, Some(ATTIC)), "{players:?}");
        }
    }

    /// 윗길로 오르는 데는 비탈뿐이다. 방이 반듯한 동안에는 난간길과 방 속의 어디서 뛰어도 턱에 닿지 않는다.
    #[test]
    fn the_ramp_is_the_only_way_up() {
        for (from, k) in [(-19.0, -19.6), (-14.0, -20.0), (-8.0, -20.0), (-4.0, -20.0), (-8.6, -24.0), (0.0, -24.0)].into_iter().flat_map(|f| (0..12).map(move |k| (f, k))) {
            let mut w = wake(&[0], 1, 0.0);
            let way = Vec2::from_angle(k as f32 * std::f32::consts::TAU / 12.0);
            w.players[0].as_mut().unwrap().seat(AXIS[COURT] + Vec3::new(from.0, BANK + RADIUS, from.1), Vec3::X);
            for t in 0..140u32 {
                let b = Bot::new(&w, 0, w.players[0].as_ref().unwrap());
                let input = Input { jump: (4..18).contains(&t) || (30..44).contains(&t), dash: t == 46, ..b.walk(b.feet() + Vec3::new(way.x, 0.0, way.y) * 8.0) };
                w.step([input, Input::IDLE]);
                let p = w.players[0].as_ref().unwrap();
                assert!(p.ground.is_none() || p.pos.y - RADIUS < LEDGE - 0.3, "{from:?} {k} {}", at(&w, 0));
            }
        }
    }
}
