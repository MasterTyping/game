//! 방 1 "되쌓는 계단"(y 0 → 24 → 30). 탑을 받치는 기둥 하나를 두 나선이 감아 오르고, 한 바퀴를 돌면 기둥 속에서 엇갈려 짝이 오르던 쪽을 오른다.
//! 내 걸음이 짝의 앞을 놓고, 둘 다 두 칸 넘게 지난 칸은 접힌다. 아래에 누가 있으면 다시 놓인다.
//! 기둥과 계단은 옛 오르간(`throne::organ`)의 것이고, 꼭대기에서 벽 층계로 건너는 길만 새것이다.

use std::f32::consts::TAU;

use glam::{Quat, Vec3};

use super::{AXIS, IN, Lines, SPANS, STAIR, along, around, cross, curve, lane, line, polar, shell, spot};
use crate::camera::{Shot, View, Way};
use crate::level::{Block, Level, Look};
use crate::throne::organ::{self, BRIDGE, CASE, DEEP, START, stair_at};
use crate::throne::steps::{CELL, Lane, PART, ROUND};
use crate::{Player, RADIUS, World};

/// 기둥 속의 다리와 꼭대기와 벽 층계가 끝나는 높이.
pub const HEART: f32 = organ::HEART;
pub const CROWN: f32 = organ::CROWN;
pub const TOP: f32 = 30.0;
/// 둥근 벽의 안쪽과 바깥쪽, 그 꼭대기.
pub const WALL: [f32; 2] = [21.5, 22.5];
pub const TALL: f32 = 44.0;
/// 해가 드는 세로 홈의 각과 반폭(도).
pub const CLEFT: [f32; 2] = [27.0, 5.0];
/// 벽 층계의 반지름과, 처음과 끝의 각, 폭의 반.
pub const LEDGE: f32 = 19.5;
pub const CLIMB: [f32; 2] = [216.6, 151.0];
pub const HALF: f32 = 1.8;
/// 볕뉘의 등이 매달린 각과 반지름, 처음의 높이와 다 감겨 오른 높이. 기둥과 벽 사이의 빈 데라 들어선 사람에게 바로 보이고, 벽 층계를 오를 때는 나가는 문 위에 있다.
pub const HUNG: [f32; 2] = [112.0, 16.6];
pub const WOUND: [f32; 2] = [9.5, 31.5];
/// 한 바퀴의 길이와, 한 사람이 계단에서 걷는 거리.
const LAP: f32 = CELL * 8.0;
pub const LONG: f32 = LAP * 2.0 + CELL * 2.0;

/// 계단의 바깥과 벽 사이로 도는 반지름.
const OUTSIDE: f32 = 17.0;

/// 모두가 이만큼(m) 넘게 지나온 널은 접힌다.
const BEHIND: f32 = CELL * 2.0;
/// 쉬는 사람이 지나친 길을 마저 걷는 그림자의 빠르기(m/틱)와, 곁길을 짝보다 앞서 놓는 거리.
const SHADE: f32 = 0.21;
const AHEAD: f32 = 4.0;
/// 널이 끊긴 데를 막은 줄의 높이와, 다 이어졌을 때 줄이 묻히는 깊이.
const ROPE: f32 = 1.1;
const SUNKEN: f32 = -200.0;
/// 접힌 널이나 그루터기에 올라선 사람을 데려오는 틱.
const PERCH: u32 = 20;
/// 다리를 건너는 길의 차례. 이 널은 접히지 않는다.
const CROSSING: usize = 7;

/// 층계 밑을 막은 널벽이 시작하고 끝나는 거리와 그 반지름. 끝나는 데에서 짝의 계단의 발치가 열린다.
pub const SPANDREL: [f32; 2] = [3.0, 27.0];
pub const SKIRT: f32 = 12.2;

/// 계단의 등이 걸린 반지름과, 디딤판에서 등의 발까지의 높이. 불꽃은 등의 발보다 2 m 위에 있다.
pub const HOOK: [f32; 2] = [CASE + 0.92, 2.65];
/// 벽에 갈아 끼울 널을 기대어 둔 각.
pub const SPARES: [f32; 3] = [88.0, 232.0, 338.0];

/// 널을 끄는 팔이 기둥 꼭대기보다 높아지는 거리. 거기부터는 꼭대기 가에 선 기둥이 팔을 받치고 난간이 된다.
pub const DAVITS: [f32; 2] = [112.0, 136.0];
/// 꼭대기의 난간이 트여 벽 층계로 나가는 각.
const GAP: f32 = 238.4;
/// 꼭대기에서 밤을 새우는 볕뉘의 자리.
pub const COT: [f32; 2] = [5.6, 118.0];

/// 이 방의 장치가 기억하는 것.
#[derive(Clone, Default, Debug)]
pub struct Works {
    /// 사람마다 마지막으로 디딘 길(0이면 1P의 길)과 거기까지 온 거리.
    at: [(usize, f32); 2],
    /// 길마다 널이 끊긴 데를 막은 줄의 상자와 그 자리. 다 이어졌으면 `None`이다.
    ropes: [usize; 2],
    pub edge: [Option<(Vec3, Quat)>; 2],
    /// 접힌 널에 올라서 있은 틱.
    perched: [u32; 2],
    /// 가장 뒤처진 칸을 아무도 걷지 않은 틱.
    stalled: u32,
}

/// 볕뉘의 등이 지금 매달린 데. 줄이 맞줄에 이어져 있어, 둘이 계단을 걸은 만큼 감겨 오른다.
pub fn lamp(level: &Level) -> Vec3 {
    let lanes = level.floor.iter().flat_map(|f| &f.throne.lanes).filter(|l| level.switches[l.switch].group == STAIR);
    let [lit, long] = lanes.fold([0.0, 0.01], |[lit, long], l| [lit + l.lit, long + l.long]);
    spot(STAIR, HUNG[1], HUNG[0], WOUND[0] + (WOUND[1] - WOUND[0]) * (lit / long).min(1.0))
}

/// 계단의 `s`에서의 자리.
fn tread(side: usize, s: f32) -> Vec3 {
    stair_at(AXIS[STAIR], side, s).0
}

/// 꼭대기에서 벽 층계를 지나 문까지.
pub static BRIDGED: std::sync::LazyLock<Vec<Vec3>> = std::sync::LazyLock::new(|| {
    let flat = [[3.0, 238.3], [8.0, 238.9], [13.0, 241.3], [17.2, 232.4]].map(|[r, a]| spot(STAIR, r, a, CROWN));
    let climb = (0..=6).map(|k| { let t = k as f32 / 6.0; spot(STAIR, LEDGE, CLIMB[0] + (CLIMB[1] - CLIMB[0]) * t, CROWN + (TOP - CROWN) * t) });
    curve(&flat.into_iter().chain(climb).collect::<Vec<_>>(), 6)
});

pub static LINES: Lines = Lines::new(|| {
    (0..2).map(|side| {
        let c = AXIS[STAIR];
        // 2P의 계단은 건너편에서 시작한다. 계단 밖으로 크게 돌아 들어간다.
        let mut road = if side == 0 {
            curve(&[enter().0, spot(STAIR, 17.4, 176.0, 0.0), spot(STAIR, 14.1, 150.0, 0.0), spot(STAIR, 11.7, 128.0, 0.0), tread(0, 0.5), tread(0, 2.0)], 6)
        } else {
            let round = (0..6).map(|k| spot(STAIR, 14.6, 196.0 + k as f32 * 18.4, 0.0));
            curve(&[enter().0, spot(STAIR, 16.4, 181.0, 0.0)].into_iter().chain(round).chain([spot(STAIR, 13.8, 303.0, 0.0), spot(STAIR, 11.6, 305.0, 0.0), tread(1, 0.4), tread(1, 2.0)]).collect::<Vec<_>>(), 6)
        };
        let run = |from: f32, to: f32, side: usize| { let n = ((to - from) / 1.0) as usize; (0..=n).map(move |k| tread(side, from + (to - from) * k as f32 / n as f32)) };
        road.extend(run(3.0, LAP + 1.0, side));
        // 단의 가운데에서 꺾어 기둥 속으로 들어가, 저마다 왼쪽의 다리로 건넌다.
        let z = [-1.0, 1.0][side];
        let x = [-BRIDGE, BRIDGE][side];
        // 문설주에 걸리지 않게 바깥쪽으로 돌아 문의 한가운데로 든다.
        let pass = [6.6, 3.0, -3.0, -6.6].map(|far| c + Vec3::new(x, HEART, z * far));
        let wide = |side: usize, s: f32, by: f32| { let (at, turn) = stair_at(c, side, s); at - turn * Vec3::Z * by };
        let mid = [wide(side, LAP + 1.4, 0.8), wide(side, LAP + 2.8, 0.7)].into_iter().chain(pass).chain([wide(1 - side, LAP + 5.2, 0.7), wide(1 - side, LAP + 6.6, 0.4)]).collect::<Vec<_>>();
        road.extend(curve(&mid, 6));
        let end = LAP * 2.0 + CELL;
        road.extend(run(LAP + 7.0, end, 1 - side));
        if side == 0 {
            road.extend(curve(&[tread(1, end + 0.6), spot(STAIR, 11.4, 238.5, CROWN), BRIDGED[13]], 5));
            road.extend(&BRIDGED[14..]);
        } else {
            road.extend(curve(&[tread(0, end + 0.6), tread(0, end + 2.2), spot(STAIR, 7.4, 32.0, CROWN), spot(STAIR, 2.0, 45.0, CROWN), BRIDGED[3]], 5));
            road.extend(&BRIDGED[4..]);
        }
        line(road)
    }).collect()
});

/// 층계 밑을 막은 널벽의 윗선과 그 각도. +x가 오르는 쪽이고 +z가 기둥 쪽이다. 디딤판보다 반 미터 낮다.
pub fn panel(side: usize, s: f32) -> (Vec3, Quat) {
    let at = tread(side, s);
    let out = (at - AXIS[STAIR]).with_y(0.0).normalize();
    (AXIS[STAIR] + out * SKIRT + Vec3::Y * (at.y - 0.5), Quat::from_rotation_y((-out.z).atan2(out.x) - std::f32::consts::FRAC_PI_2))
}

pub(super) fn enter() -> (Vec3, Vec3) {
    (spot(STAIR, 20.5, 180.0, 0.0), Vec3::X)
}

pub fn out() -> (Vec3, Vec3) {
    super::end(&BRIDGED)
}

pub(crate) fn camps() -> Vec<Vec3> {
    vec![enter().0 + Vec3::X * 4.4, AXIS[STAIR] + Vec3::new(-BRIDGE, HEART, -5.4), spot(STAIR, 6.0, 238.6, CROWN)]
}

pub(crate) fn lanterns() -> Vec<Vec3> {
    vec![spot(STAIR, 17.6, 171.0, 0.0), AXIS[STAIR] + Vec3::new(-2.9, HEART, -4.6), spot(STAIR, 6.0, 215.0, CROWN)]
}

pub(crate) fn lamps() -> Vec<Vec3> {
    // 계단의 등은 기둥의 등걸이에 높이 걸려, 세워 둔 널에 가리지 않고 널이 접혀도 그대로다. 두 나선에 네 걸음씩 어긋나게 둔다.
    let hooks = (0..2).flat_map(|side| [4.0, 18.0, 32.0, 46.0, 60.0, 76.0, 90.0, 104.0, 118.0, 132.0].map(|s| { let at = tread(side, s); let c = AXIS[STAIR].with_y(at.y); c + (at - c).normalize() * HOOK[0] + Vec3::Y * HOOK[1] }));
    let heart = [AXIS[STAIR] + Vec3::new(2.9, HEART, 4.6)];
    let foot = [150.0, 210.0, 250.0, 290.0, 320.0].map(|a| spot(STAIR, 17.4, a, 0.0));
    // 층계 밑의 널벽에 건 등. 문에서 들어선 사람이 첫 단을 찾아 돌아가는 쪽을 비춘다.
    let skirt = [(0, 9.0), (0, 20.0), (1, 9.0), (1, 15.0), (1, 24.0)].map(|(side, s)| { let out = (tread(side, s) - AXIS[STAIR]).with_y(0.0).normalize(); AXIS[STAIR] + out * (SKIRT + 1.05) + Vec3::Y * (tread(side, s).y - 1.1 - 1.53).clamp(-1.0, 0.1) });
    let wall = along(&BRIDGED[18..], 8.0, -HALF + 0.3);
    hooks.chain(heart).chain(foot).chain(skirt).chain([spot(STAIR, 6.6, 60.0, CROWN)]).chain(wall).collect()
}

pub(crate) fn level(l: &mut Level) {
    let c = AXIS[STAIR];
    l.disc(c, WALL[1], 0.0, 1.0);
    shell(l, c, WALL, [-1.0, TALL], &[]);
    organ::core(l, c);
    organ::heart(l, c);
    // 기둥 속의 길 옆은 한 걸음 꺼져 있었다. 바닥을 맞추어 발이 빠지지 않게 한다.
    // 낮은 옆벽 위에는 올라서지 못한다.
    for (from, to) in [(-7.2, -3.3), (3.3, 7.2)] {
        l.wall(c + Vec3::new(from, HEART + 2.2, -4.6), c + Vec3::new(to, CROWN - 1.0, 4.6), Look::Unseen);
    }
    for (x, z) in [(-1.0f32, -1.0f32), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
        let (a, b) = (c + Vec3::new(x * 3.3, HEART - 1.0, z * 4.6), c + Vec3::new(x * 5.6, HEART, z * 6.8));
        l.wall(a.min(b), a.max(b), Look::Stage);
    }
    organ::flights(l, c, STAIR, false);
    for lane in l.floor.as_mut().expect("첨탑이다").throne.lanes.iter_mut().filter(|lane| l.switches[lane.switch].group == STAIR) {
        lane.folds = Some(1.0);
    }
    // 층계 밑은 널벽으로 막혔다. 내려앉는 널에 깔릴 데도, 눈이 헤매다 벽에 파묻힐 데도 없다.
    for (side, s) in (0..2).flat_map(|side| (0..((SPANDREL[1] - SPANDREL[0]) / PART) as usize).map(move |n| (side, SPANDREL[0] + (n as f32 + 0.5) * PART))) {
        let (at, turn) = panel(side, s);
        l.blocks.push(Block { center: at + Vec3::Y * at.y.max(0.1) * -0.5, half: Vec3::new(1.24, at.y.max(0.1) / 2.0, 0.08), rot: turn, look: Look::Stage });
    }
    for side in 0..2 {
        let (at, turn) = panel(side, SPANDREL[1]);
        l.blocks.push(Block { center: c + (at - c).with_y(0.0) * (0.5 + CASE / SKIRT / 2.0) + Vec3::Y * at.y / 2.0, half: Vec3::new(0.08, at.y / 2.0, (SKIRT - CASE) / 2.0), rot: turn, look: Look::Stage });
    }
    for a in SPARES {
        l.blocks.push(Block { center: spot(STAIR, WALL[0] - 0.8, a, 1.2), half: Vec3::new(2.0, 1.2, 0.8), rot: Quat::from_rotation_y((a - 90.0).to_radians()), look: Look::Stage });
    }
    for (side, s) in (0..2).flat_map(|side| (0..((DAVITS[1] - DAVITS[0]) / PART) as usize).map(move |n| (side, DAVITS[0] + (n as f32 + 0.5) * PART))) {
        let out = (tread(side, s) - c).with_y(0.0).normalize();
        l.blocks.push(Block { center: c + out * (CASE - 0.2) + Vec3::Y * (CROWN + 0.6), half: Vec3::new(0.85, 0.6, 0.12), rot: panel(side, s).1, look: Look::Stage });
    }
    l.blocks.push(Block { center: spot(STAIR, COT[0], COT[1], CROWN + 0.35), half: Vec3::new(1.1, 0.35, 0.6), rot: Quat::from_rotation_y((COT[1] - 90.0).to_radians()), look: Look::Stage });
    let ropes = [0, 1].map(|_| l.wall(Vec3::new(-0.1, SUNKEN, -DEEP / 2.0), Vec3::new(0.1, SUNKEN + ROPE, DEEP / 2.0), Look::Unseen));
    l.floor_mut().steeple.stair.ropes = ropes;
    lane(l, &BRIDGED[6..], HALF);
    let [west, east] = SPANS[STAIR];
    let low = |y: f32| Vec3::new(west - 1.0, y, -24.0);
    // 머리 위로 짝의 계단이 지난다. 눈이 그 밑에 들게 낮춘다. 기둥 속과 꼭대기에서는 가까이 붙는다.
    let close = Shot { back: 5.4, up: 2.2, ..IN };
    l.shot(c + Vec3::new(-4.6, HEART - 1.0, -7.4), c + Vec3::new(4.6, HEART + 6.0, 7.4), View::Chase { way: Way::Stairs(&LINES), shot: close });
    // 단에서 뛰어올라도 여섯 길 위의 짝의 계단을 따라 돌지 않게 단 높이의 길만 본다.
    for z in [-1.0f32, 1.0] {
        l.shot(c + Vec3::new(-4.6, HEART - 0.6, (z * 10.0) - 3.5), c + Vec3::new(4.6, HEART + 5.6, (z * 10.0) + 3.5), View::Chase { way: Way::Stairs(&LANDINGS), shot: Shot { back: 6.8, up: 2.1, ..IN } });
    }
    l.shot(low(-2.0), Vec3::new(east + 1.0, 60.0, 24.0), View::Chase { way: Way::Stairs(&LINES), shot: Shot { back: 6.8, up: 2.1, ..IN } });
    // 감아 오르는 계단과 흰 등을 처음부터 함께 담고, 줄을 따라 내려와 등에서 멎는다. 바로 걷기 시작해도 등은 본 뒤다.
    l.floor_mut().reveals.push((STAIR, View::Rail { run: [Vec3::ZERO; 2], eye: [spot(STAIR, 19.0, 190.0, 3.0), spot(STAIR, 20.0, 184.0, 3.6)], look: [spot(STAIR, 14.0, 116.0, 18.0), spot(STAIR, 15.0, HUNG[0], WOUND[0] - 2.0)], lens: 64.0 }));
}

/// 두 길에서 기둥 속의 다리와 그 앞뒤의 단만.
static LANDINGS: Lines = Lines::new(|| LINES.iter().map(|[road, _]| line(road.iter().copied().filter(|p| (p.y - HEART).abs() < 1.5).collect())).collect());

/// 1P의 길에서 `rank`째 칸이 시작하는 거리. 2P의 것도 같다.
fn start(rank: usize) -> f32 {
    organ::place(0, rank).map_or(LAP, |p| p.1)
}

/// 이 방의 칸들. 다른 방의 길도 같은 목록에 있다.
fn mine(w: &World) -> impl Iterator<Item = (usize, &Lane, usize)> {
    let lanes = &w.level.floor.as_ref().expect("첨탑이다").throne.lanes;
    lanes.iter().enumerate().filter(|(_, l)| w.level.switches[l.switch].group == STAIR).map(|(n, l)| (n, l, l.rank.expect("계단의 칸에는 차례가 있다")))
}

/// 계단에 디딘 발의 계단과 거기까지 온 거리.
fn flight(feet: Vec3) -> Option<(usize, f32)> {
    let off = feet - AXIS[STAIR];
    let here = |&(side, s): &(usize, f32)| (off.y - tread(side, s).y).abs();
    let all = (0..2).flat_map(|side| { let s = (off.z.atan2(off.x) - START[side]).rem_euclid(TAU) * ROUND; (0..3).map(move |lap| (side, s + LAP * lap as f32)) });
    all.filter(|p| p.1 <= LONG && here(p) < 0.8).min_by(|a, b| here(a).total_cmp(&here(b))).filter(|_| (CASE..organ::STAIR[1] + 0.5).contains(&off.with_y(0.0).length()))
}

/// `side` 계단의 `s`에 널이 다 놓여 있는지.
fn firm(w: &World, side: usize, s: f32) -> bool {
    let at = tread(side, ((s / PART).floor() + 0.5) * PART);
    let sets = &w.level.floor.as_ref().expect("첨탑이다").sets;
    mine(w).flat_map(|l| &l.1.parts).filter(|p| p.1.distance(at) < 0.5).all(|p| sets[p.0].value == 1.0)
}

/// `i`가 디딘 길과 거기까지 온 거리. 계단도 마루도 아니면 모른다.
fn climbed(i: usize, feet: Vec3) -> Option<(usize, f32)> {
    let off = feet - AXIS[STAIR];
    if let Some((side, s)) = flight(feet) {
        // 기둥 속에서 엇갈린 뒤로는 짝의 계단이 제 길이다.
        return Some((if s > LAP + CELL { 1 - side } else { side }, s));
    }
    if off.y > CROWN - 0.5 {
        // 벽 층계에 오르면 계단을 다 지난 것이다. 꼭대기에서는 등 뒤의 칸이 아직 놓여 있다.
        return Some((i, if off.y > CROWN + 1.0 { f32::MAX } else { LONG }));
    }
    if off.with_y(0.0).length() < CASE && (off.y - HEART).abs() < 1.0 {
        let way = [1.0, -1.0][usize::from(off.x > 0.0)];
        return Some((usize::from(off.x > 0.0), LAP + (off.z * way + CELL).clamp(0.0, CELL)));
    }
    (off.y < 1.0).then_some((i, 0.0))
}

pub(crate) fn step(w: &mut World) {
    wake(w);
    for i in 0..2 {
        let Some(at) = w.players[i].as_ref().filter(|p| p.active() && p.ground.is_some()).map(|p| p.pos - Vec3::Y * RADIUS) else { continue };
        // 아직 놓이지 않은 널에 내려앉은 것은 거기까지 온 것이 아니다.
        let Some(at) = climbed(i, at).filter(|_| flight(at).is_none_or(|(side, s)| firm(w, side, s))) else { continue };
        w.level.floor_mut().steeple.stair.at[i] = at;
    }
    fold(w);
    crate::throne::steps::step(w);
    hurry(w);
    fence(w);
    fetch(w);
    // 짝은 기둥의 건너편에서 같은 높이를 오른다.
    super::beside_me(w, STAIR);
    cross(w, STAIR);
}

/// 기둥 속이나 꼭대기의 이정표에서 이어 하면 거기까지는 다 걸은 것이다.
fn wake(w: &mut World) {
    let floor = w.level.floor.as_ref().expect("첨탑이다");
    let Some(camp) = floor.camp.filter(|n| !floor.throne.ready && *n > 2) else { return };
    let walked: Vec<usize> = mine(w).filter(|l| camp > 3 || l.2 <= CROSSING).map(|l| l.1.switch).collect();
    walked.into_iter().for_each(|n| w.level.switches[n].on_until = u32::MAX);
}

/// 모두가 두 칸 넘게 지난 칸은 접히고, 아래에 누가 있으면 다시 놓인다. 적어 두지 않고 틱마다 선 사람에게서 셈한다.
fn fold(w: &mut World) {
    let at = w.level.floor_mut().steeple.stair.at;
    let last = (0..2).filter(|&i| w.players[i].is_some()).map(|i| at[i].1).fold(f32::MAX, f32::min);
    let goals: Vec<(usize, f32, bool)> = mine(w).filter(|l| l.2 != CROSSING).map(|(n, l, rank)| { let gone = last > start(rank) + CELL * 2.0 + BEHIND; (n, f32::from(!gone), gone && l.done(w)) }).collect();
    for &(n, goal, _) in &goals {
        w.level.floor_mut().throne.lanes[n].folds = Some(goal);
    }
    if last < f32::MAX && goals.iter().any(|g| g.2) {
        crate::keep::tale::call(w, super::tale::FOLDS);
    }
}

/// 그림자가 대신 걷는 길. 오래 쉬는 사람이 지나친 칸과, 둘이 한 계단을 오를 때 아무도 걷지 않는 건너편과, 까닭이 무엇이든 3초 동안 아무도 걷지 않은 칸이다. 이것이 없으면 줄 앞에서 영영 기다린다.
fn hurry(w: &mut World) {
    let floor = w.level.floor.as_ref().expect("첨탑이다");
    let (at, rest) = (floor.steeple.stair.at, floor.throne.rest);
    let here: Vec<usize> = (0..2).filter(|&i| w.players[i].is_some()).collect();
    let together = here.len() == 2 && at[0].0 == at[1].0;
    let Some(next) = mine(w).filter(|l| !l.1.done(w)).map(|l| l.2).min() else { return };
    let (held, past) = (mine(w).any(|l| l.2 == next && !l.1.done(w) && l.1.lead.is_some()), here.iter().any(|&i| at[i].1 > start(next)));
    let stalled = &mut w.level.floor_mut().steeple.stair.stalled;
    *stalled = if past && !held { *stalled + 1 } else { 0 };
    let stalled = *stalled > super::PATIENCE;
    // 뛰어서 한 칸 반 넘게 앞지른 사람의 밑도 아무도 걷지 않는다.
    let most = here.into_iter().filter(|&i| together || stalled || rest[i] > super::PATIENCE || at[i].1 > start(next) + CELL * 1.5).map(|i| at[i].1).fold(0.0, f32::max);
    let left: Vec<usize> = mine(w).filter(|l| l.2 == next && !l.1.done(w) && l.1.lead.is_none() && most > start(next)).map(|l| l.0).collect();
    for n in left {
        let lane = &mut w.level.floor_mut().throne.lanes[n];
        let to = (most + AHEAD - start(next)).min(lane.long);
        // 걷는 사람이 있는 셈이라 빛이 물러나지 않는다.
        (lane.lit, lane.idle) = (lane.lit.max((lane.lit + SHADE).min(to)), 0);
    }
}

/// 널이 끊긴 데마다 줄 하나가 걸려 있다. 앞만 누르는 사람이 허공으로 걸어 나가지 않고, 눕는 널에 깔리지도 않는다.
fn fence(w: &mut World) {
    let floor = w.level.floor.as_ref().expect("첨탑이다");
    let (sets, at) = (&floor.sets, floor.steeple.stair.at);
    // `walker`의 길에 널을 놓는 것은 짝의 걸음이다. 접힌 칸은 끊긴 것이 아니다. 끊긴 데를 뛰어넘은 사람에게는 그다음 것이 앞이다.
    let edge = [0, 1].map(|walker| {
        let from = (0..2).filter(|&i| w.players[i].is_some() && at[i].0 == walker).map(|i| at[i].1).fold(f32::MAX, f32::min);
        let from = if from == f32::MAX { 0.0 } else { from };
        let gaps = mine(w).filter(|l| l.1.owner != walker && l.1.folds != Some(0.0)).flat_map(|(_, l, rank)| {
            let first = if rank == CROSSING { LAP + 2.0 } else { start(rank) + CELL };
            l.parts.iter().enumerate().map(move |(n, p)| (first + n as f32 * PART, p))
        });
        let first = gaps.filter(|(s, p)| *s > from - 1.0 && sets[p.0].value < 1.0).map(|g| g.1).next();
        first.map(|&(_, at, turn)| (at - turn * Vec3::X * PART / 2.0, turn))
    });
    let works = &mut w.level.floor_mut().steeple.stair;
    works.edge = edge;
    for (block, edge) in works.ropes.into_iter().zip(edge) {
        let b = &mut w.level.blocks[block];
        (b.center, b.rot) = edge.map_or((b.center.with_y(SUNKEN), b.rot), |(at, turn)| (at - turn * Vec3::X * 0.5 + Vec3::Y * ROPE / 2.0, turn));
    }
}

/// `i`가 마지막으로 제대로 디딘 널. 그사이 걷혔으면 그 밑의 놓인 널이고, 계단에 놓인 것이 없으면 방의 어귀다.
fn stood(w: &World, i: usize) -> Vec3 {
    let (path, s) = w.level.floor.as_ref().expect("첨탑이다").steeple.stair.at[i];
    let side = if s > LAP + CELL { 1 - path } else { path };
    let down = (0..(LONG / PART) as usize).map(|n| s.min(LONG - 1.0) - n as f32 * PART).take_while(|&s| s > 0.0);
    down.into_iter().find(|&s| firm(w, side, s)).map_or(enter().0, |s| tread(side, s)) + Vec3::Y * RADIUS
}

/// 계단에서 떨어진 사람은 디뎠던 널로 돌아온다. 접힌 널이나 그루터기를 밟고 오르는 사람도 데려온다.
fn fetch(w: &mut World) {
    let solo = w.solo();
    for i in 0..2 {
        let last = stood(w, i);
        // 돌아갈 자리의 널이 그사이 걷혔으면 허공과 물방울을 오간다.
        if let Some(p) = w.players[i].as_mut().filter(|p| p.ground.is_none() && w.level.ground_below(p.safe).is_none_or(|g| g.dist > 2.0)) {
            p.safe = last;
        }
        let Some(p) = w.players[i].as_ref().filter(|p| p.active() && p.ground.is_some()) else { continue };
        let sets = &w.level.floor.as_ref().expect("첨탑이다").sets;
        let on = |p: &Player, laid: bool| mine(w).flat_map(|l| &l.1.parts).any(|s| (sets[s.0].value == 1.0) == laid && sets[s.0].blocks.iter().any(|b| w.level.blocks[b.0].holds(p.pos)));
        let feet = p.pos - Vec3::Y * RADIUS;
        // 빈 데로 떨어져 널벽 안에 갇혔거나, 그 윗선이나 세워 둔 널에 올라선 사람.
        let [r, a] = polar(STAIR, feet);
        let shut = (0..2).any(|side| (SPANDREL[0]..SPANDREL[1]).contains(&((super::south(START[side]) - a).rem_euclid(360.0) / 360.0 * LAP)));
        let inside = (CASE..SKIRT + 0.3).contains(&r) && feet.y < CROWN - 0.1 && (shut || feet.y > 0.05) && flight(feet).is_none();
        let (loose, firm) = (inside || on(p, false), on(p, true));
        let back = firm.then(|| flight(feet)).flatten().map(|(side, s)| tread(side, s) + Vec3::Y * RADIUS);
        let perched = &mut w.level.floor_mut().steeple.stair.perched[i];
        *perched = if loose { *perched + 1 } else { 0 };
        let up = *perched > PERCH;
        let p = w.players[i].as_mut().expect("위에서 보았다");
        // 벽에 쌓아 둔 널 위는 돌아올 자리가 아니다. 내려서면 그 앞의 마루다.
        let heap = r > SKIRT + 0.3 && feet.y > 0.3 && feet.y < CROWN - 1.0;
        p.safe = back.unwrap_or(if heap { spot(STAIR, OUTSIDE, a, RADIUS) } else { p.safe });
        if up {
            // 빈 데를 디디고 선 자리가 이미 안전한 자리로 적혔을 수 있다.
            p.safe = last;
            p.catch(solo);
        }
    }
}

/// 계단 밖의 마루에 내려선 사람이 첫 단의 발치로 돌아가는 쪽. 오르는 계단의 옆구리를 밀지 않게 계단 밖으로 돌아간다.
/// 꼭대기에서는 난간을 밀지 않고 난간이 트인 데로 나간다.
pub(super) fn back(road: &[Vec3], feet: Vec3) -> Option<Vec3> {
    let [r, a] = polar(STAIR, feet);
    if (feet.y - CROWN).abs() < 0.5 && r < CASE && crate::glass::on_level(road, feet).0 > 1.5 {
        let past = r > 5.5 && (a - GAP).abs() < 14.0;
        return (spot(STAIR, if past { 10.0 } else { 6.6 }, GAP, CROWN) - feet).with_y(0.0).try_normalize();
    }
    let flat = &road[..road.iter().take_while(|p| p.y < 0.05).count()];
    let (n, near) = crate::camera::nearest(flat, feet);
    if feet.y > 0.05 || flat.len() == road.len() || near.distance(feet) < 0.5 || crate::glass::on_level(road, feet).0 < 0.5 {
        return None;
    }
    let [_, b] = polar(STAIR, near);
    let turn = (b - a + 180.0).rem_euclid(360.0) - 180.0;
    if turn.abs() < 12.0 {
        // 멀리 겨누면 모퉁이를 질러 층계의 옆구리로 든다. 한 걸음 앞만 겨눈다.
        let ahead = flat[n + 1..].iter().find(|p| p.distance(near) > 1.0).unwrap_or(&flat[flat.len() - 1]);
        return (*ahead - feet).with_y(0.0).try_normalize();
    }
    // 가까운 길로 돌면 길의 두 끝에서 같은 거리에서 오락가락한다. 늘 첫 단 쪽으로 돈다.
    let foot = (polar(STAIR, flat[flat.len() - 1])[1] - a + 180.0).rem_euclid(360.0) - 180.0;
    let out = around(1.0, a, 0.0);
    (Vec3::Y.cross(out) * foot.signum() + out * ((OUTSIDE - r) * 0.5).clamp(-1.0, 1.0)).try_normalize()
}

#[cfg(test)]
mod tests {
    use super::super::forward;
    use super::super::tests::{ALL, places, run, wake};
    use super::*;
    use crate::Input;
    use crate::rooms::Bot;

    fn dice(seed: u32) -> impl FnMut() -> u32 {
        let mut n = seed * 7919 + 1;
        move || { n = n.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); n >> 16 }
    }

    /// 마루의 어디에 섰든 앞만 눌러 첫 단에 오른다. 계단의 옆구리를 끝없이 밀지 않는다.
    #[test]
    fn forward_alone_finds_the_first_step() {
        for (me, a, r) in (0..2).flat_map(|i| (0..36).flat_map(move |a| [12.7, 13.5, 17.0].map(|r| (i, a as f32 * 10.0, r)))) {
            let mut w = wake(&[me], 2, 0.0);
            w.reveal = None;
            let at = spot(STAIR, r, a, crate::RADIUS);
            if w.level.blocks.iter().any(|b| b.solid() && b.push_out(at + Vec3::Y * 0.1, 0.4).is_some()) {
                continue;
            }
            w.players[me].as_mut().unwrap().seat(at, Vec3::X);
            w.cut_cameras();
            assert!(run(&mut w, 60 * 20, |_, _| forward(), |w| w.players[me].as_ref().unwrap().pos.y > 2.0), "{me} {a} {r} {:?}", places(&w));
        }
    }

    /// 마루를 아무 데로나 헤매도 화면이 튀지 않는다. 가장 많이 도는 것은 벽에 등을 대고 돌아설 때다.
    #[test]
    fn wandering_on_the_floor_never_jerks_the_view() {
        let mut worst = (0f32, String::new());
        for seed in 0..24u32 {
            let mut w = wake(&[(seed % 2) as usize], 2, 0.0);
            let me = (seed % 2) as usize;
            w.reveal = None;
            let mut next = dice(seed);
            let at = spot(STAIR, 13.0, seed as f32 * 15.0, RADIUS);
            if w.level.blocks.iter().any(|b| b.solid() && b.push_out(at + Vec3::Y * 0.1, 0.4).is_some()) {
                continue;
            }
            w.players[me].as_mut().unwrap().seat(at, Vec3::X);
            w.cut_cameras();
            let mut way = Vec3::X;
            for t in 0..1500 {
                if t % 45 == 0 {
                    way = Quat::from_rotation_y(next() as f32) * Vec3::X;
                }
                let p = w.players[me].as_ref().unwrap();
                let input = Bot::new(&w, me, p).walk(p.pos + way * 8.0);
                w.step([input; 2]);
                let (new, old) = (w.cameras[me].pose(), w.prev_cameras[me].pose());
                let turned = (new.target - new.eye).angle_between(old.target - old.eye);
                if turned > worst.0 {
                    worst = (turned, format!("{seed} {t} {:?} 눈 {} 전 {}", places(&w), new.eye - AXIS[STAIR], old.eye - AXIS[STAIR]));
                }
            }
        }
        println!("{worst:?}");
        assert!(worst.0 < 0.25, "{worst:?}");
    }

    /// `i`를 제 길의 `s`에 세운다.
    fn put(w: &mut World, i: usize, side: usize, s: f32) {
        let (at, turn) = stair_at(AXIS[STAIR], side, s);
        w.players[i].as_mut().unwrap().seat(at + Vec3::Y * (RADIUS + 0.05), turn * Vec3::X);
    }

    /// 앞 칸 `ranks`개를 다 걸은 것으로 친다.
    fn walked(w: &mut World, ranks: usize) {
        let done: Vec<usize> = mine(w).filter(|l| l.2 < ranks).map(|l| l.1.switch).collect();
        done.into_iter().for_each(|n| w.level.switches[n].on_until = u32::MAX);
        idle(w, 40);
    }

    fn laid(w: &World, rank: usize) -> bool {
        mine(w).filter(|l| l.2 == rank).all(|l| l.1.parts.iter().all(|p| w.level.floor.as_ref().unwrap().sets[p.0].value == 1.0))
    }

    fn idle(w: &mut World, ticks: u32) {
        (0..ticks).for_each(|_| w.step([Input::IDLE; 2]));
    }

    /// 뒤의 칸은 둘이 모두 두 칸 넘게 지난 뒤에야 접히고, 한 사람이라도 내려오면 다시 놓인다.
    #[test]
    fn the_stair_behind_is_taken_only_when_all_are_past() {
        let mut w = wake(&[0, 1], 2, 0.0);
        walked(&mut w, 6);
        put(&mut w, 0, 0, 50.0);
        put(&mut w, 1, 1, 12.0);
        idle(&mut w, 60);
        assert!(laid(&w, 0) && laid(&w, 1), "짝이 아직 아래에 있다");
        put(&mut w, 1, 1, 50.0);
        idle(&mut w, 60);
        // 50 m에서는 34 m까지가 두 칸 뒤다.
        assert!(!laid(&w, 0) && !laid(&w, 1) && !laid(&w, 2) && laid(&w, 3), "{:?}", places(&w));
        w.players[1].as_mut().unwrap().seat(spot(STAIR, 16.0, 200.0, RADIUS), Vec3::X);
        idle(&mut w, 60);
        assert!((0..4).all(|n| laid(&w, n)), "내려온 사람의 앞은 다시 놓인다");
    }

    /// 누가 어디에 서 있든, 놓이고 접히는 널에 끼거나 파묻히지 않는다.
    #[test]
    fn nobody_is_crushed() {
        for seed in 0..18u32 {
            let mut w = wake(&[0, 1], 2, 0.0);
            w.reveal = None;
            walked(&mut w, 6);
            let mut next = dice(seed);
            put(&mut w, 0, 0, 20.0 + seed as f32);
            put(&mut w, 1, 1, 46.0);
            let mut now = [Input::IDLE; 2];
            let mut stuck = [0u32; 2];
            for t in 0..900 {
                if t % 25 == 0 {
                    now = [0, 1].map(|i| { let n = next(); let p = w.players[i].as_ref().unwrap(); let way = Quat::from_rotation_y(n as f32) * Vec3::X; Input { jump: n & 1 > 0, dash: n & 6 == 6, ..Bot::new(&w, i, p).walk(p.pos + way * 8.0) } });
                }
                // 1P만 헤매고 짝은 위아래로 오가며 널을 접고 편다.
                if t % 150 == 0 {
                    put(&mut w, 1, 1, [46.0, 2.0][t as usize / 150 % 2]);
                }
                w.step([now[0], Input::IDLE]);
                for i in 0..2 {
                    let p = w.players[i].as_ref().unwrap();
                    let deep = p.active() && w.level.blocks.iter().any(|b| b.solid() && b.push_out(p.pos, 0.3).is_some());
                    stuck[i] = if deep { stuck[i] + 1 } else { 0 };
                    assert!(stuck[i] < 3, "{seed} {t} {i} {:?}", places(&w));
                }
            }
            assert_eq!(w.faints, 0, "{seed}");
        }
    }

    /// 앞만 누르는 사람이 줄 앞에서 서는 것은 잠깐이다. 짝이 가만히 있어도, 둘이 한 계단을 올라도 그렇다.
    #[test]
    fn waits_are_short() {
        // 누가 걷는지와, 2P를 1P의 계단에 세우는지.
        for (players, walks, same) in [(&[0usize][..], [true; 2], false), (&[1], [true; 2], false), (&[0, 1], [true; 2], false), (&[0, 1], [true, false], false), (&[0, 1], [false, true], false), (&[0, 1], [true; 2], true)] {
            let mut w = wake(players, 2, 0.0);
            w.reveal = None;
            if same {
                put(&mut w, 0, 0, 3.0);
                put(&mut w, 1, 0, 1.0);
            }
            let (mut still, mut most) = ([0u32; 2], 0);
            while w.room() == Some(STAIR) {
                w.step([0, 1].map(|i| if walks[i] { forward() } else { Input::IDLE }));
                assert!(w.time() < 60 * 60, "{players:?} {walks:?} {same} {:?}", places(&w));
                for &i in players.iter().filter(|&&i| walks[i]) {
                    let p = w.players[i].as_ref().unwrap();
                    let door = p.pos.distance(out().0) < 5.0;
                    still[i] = if p.speed() < 1.0 && !door && w.fade.is_none() { still[i] + 1 } else { 0 };
                    most = most.max(still[i]);
                }
            }
            println!("{players:?} {walks:?} {same}: {}틱, 가장 오래 선 것 {most}", w.time());
            assert!(most < 300 && w.falls == 0, "{players:?} {walks:?} {same} {most} {}", w.falls);
        }
    }

    /// 두 번 뛰고 대시한다. 밖으로 뛰었다가 30틱부터는 기둥 쪽으로 든다.
    fn leap(w: &World, i: usize, t: u32, way: Vec3) -> Input {
        let p = w.players[i].as_ref().unwrap();
        let way = if t < 30 { way } else { (AXIS[STAIR] - p.pos).with_y(0.0).normalize() };
        Input { jump: (4..16).contains(&t) || (26..40).contains(&t), dash: t == 46, ..Bot::new(w, i, p).walk(p.pos + way * 8.0) }
    }

    fn round(k: u32) -> Vec3 {
        Quat::from_rotation_y(k as f32 * TAU / 8.0) * Vec3::X
    }

    /// 계단의 어디서 두 번 뛰고 대시해도 반 바퀴와 한 칸 넘게 건너뛰지 못하고, 길을 다 걷지 않으면 문이 열리지 않는다. 그래도 갇히지는 않는다.
    #[test]
    fn no_gate_can_be_jumped() {
        let mut far = 0f32;
        for (me, rank, s, k) in (0..2).flat_map(|i| [0, 2, 4, 5, 6, 9, 11, 13].into_iter().flat_map(move |r| [2.0, 6.0].into_iter().flat_map(move |s| (0..8).map(move |k| (i, r, s, k))))) {
            let mut w = wake(&[me], 2, 0.0);
            w.reveal = None;
            walked(&mut w, rank);
            let from = start(rank) + s;
            put(&mut w, me, if rank > CROSSING { 1 - me } else { me }, from);
            for t in 0..90 {
                let input = leap(&w, me, t, round(k));
                w.step([input; 2]);
                assert!(w.room() == Some(STAIR));
            }
            let p = w.players[me].as_ref().unwrap();
            if p.ground.is_some() && let Some((_, s)) = climbed(me, p.pos - Vec3::Y * RADIUS) {
                far = far.max(s.min(LONG) - from);
            }
            assert!(!w.level.group_on(STAIR, w.tick), "{me} {rank} {s} {k}");
            assert!(run(&mut w, 60 * 60, |_, _| forward(), |w| w.room() != Some(STAIR)), "{me} {rank} {s} {k} {:?}", places(&w));
        }
        println!("가장 멀리 건너뛴 것 {far:.0} m");
        assert!(far < LAP / 2.0 + CELL, "{far}");
    }

    /// 계단에 오르기 전에, 그리고 오르는 길에 어디서 뛰어올라도 갇히지 않는다. 뛴 사람은 아직 놓이지 않은 널에 내려앉기도 한다.
    #[test]
    fn leaps_from_the_floor_never_lock_the_room() {
        std::thread::scope(|all| ALL.iter().for_each(|&players| drop(all.spawn(move || {
            for (walk, k) in [20, 60, 90, 130, 200, 320].into_iter().flat_map(|t| (0..8).map(move |k| (t, k))) {
                let mut w = wake(players, 2, 0.0);
                w.reveal = None;
                (0..walk).for_each(|_| w.step([forward(); 2]));
                let way = w.players.iter().flatten().next().unwrap().facing;
                for t in 0..90 {
                    let input = [0, 1].map(|i| if w.players[i].is_some() { leap(&w, i, t, Quat::from_rotation_y(k as f32 * TAU / 8.0) * way) } else { Input::IDLE });
                    w.step(input);
                }
                assert!(run(&mut w, 60 * 60, |_, _| forward(), |w| w.room() != Some(STAIR)), "{players:?} {walk} {k} {:?} {:?}", places(&w), w.level.floor.as_ref().unwrap().steeple.stair);
            }
        }))));
    }

    /// 들어선 사람의 눈에서 흰 등까지 가리는 것이 없고, 길을 다 걸으면 등이 다 감겨 오른다. 여는 화면은 등을 처음부터 담는다.
    #[test]
    fn the_lamp_is_seen_from_the_door_and_climbs_with_the_walkers() {
        let mut w = wake(&[0, 1], 2, 0.0);
        let at = lamp(&w.level);
        let eye = enter().0 + Vec3::Y * 2.0;
        assert!(w.level.blocks.iter().filter(|b| b.solid()).all(|b| b.ray(eye, at - eye).is_none_or(|(t, _)| t > 1.0)));
        w.level.floor_mut().visited[STAIR] = false;
        w.cut_cameras();
        let mut shown = 0;
        while w.revealing() {
            assert!(w.cameras[0].pose().frames(at), "{shown}");
            w.step([Input::IDLE; 2]);
            shown += 1;
        }
        assert!(shown > 200, "{shown}");
        walked(&mut w, organ::RANKS);
        assert!((lamp(&w.level).y - WOUND[1]).abs() < 0.1 && at.y < WOUND[0] + 1.0);
    }

    /// 계단의 바깥으로 걸어 나가 떨어져도 화면은 돌아올 널로 미끄러져 간다.
    #[test]
    fn a_catch_never_jerks_the_view() {
        let mut worst = (0f32, 0f32);
        for (rank, side) in [3, 5, 10, 12].into_iter().flat_map(|r| [(r, 0), (r, 1)]) {
            let mut w = wake(&[0, 1], 2, 0.0);
            w.reveal = None;
            walked(&mut w, rank);
            put(&mut w, 0, side, start(rank) + 3.0);
            put(&mut w, 1, 1 - side, start(rank) + 3.0);
            w.cut_cameras();
            w.reveal = None;
            idle(&mut w, 30);
            for _ in 0..240 {
                let input = [0, 1].map(|i| { let p = w.players[i].as_ref().unwrap(); Bot::new(&w, i, p).walk(p.pos + (p.pos - AXIS[STAIR]).with_y(0.0).normalize() * 8.0) });
                w.step(input);
                for i in 0..2 {
                    let (new, old) = (w.cameras[i].pose(), w.prev_cameras[i].pose());
                    worst = (worst.0.max((new.target - new.eye).angle_between(old.target - old.eye)), worst.1.max(new.eye.distance(old.eye)));
                }
            }
        }
        println!("{worst:?}");
        assert!(worst.0 < 0.25 && worst.1 < 1.5, "{worst:?}");
    }
}
