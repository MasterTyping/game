//! 방 3 "모형 성". 그렝이가 고쳐 지을 때마다 먼저 깎아 본 9분의 1 모형을 지난다. 거인이 선 쪽으로 성이 기울어, 문을 막은 연장이 레일을 타고 그리로 미끄러진다.
//!
//! 자리와 장치는 옛 `heart/model.rs`의 것 그대로 방의 서쪽 끝에서 잰다. 규칙의 바닥은 y 0이고 문을 넘을 때만 높이가 바뀐다. 여기에는 길과 화면, 거인이 설 자리, 혼자일 때 탁자에 서는 그림자, 나가는 창살만 있다.

use std::f32::consts::PI;
use std::sync::LazyLock;

use glam::{Quat, Vec2, Vec3};

use super::{AXIS, MODEL, along, begin, cross, curve, end, line, stairs};
use crate::castle::Floor;
use crate::camera::{Shot, View, Way};
use crate::folk;
use crate::heart::layout::MEMORY;
use crate::heart::{model as old, slam};
use crate::level::Level;
use crate::rooms::Bot;
use crate::rpg::Event;
use crate::{Input, RADIUS, World};

pub use crate::heart::model::{ACROSS, CUT, GAP, HALLWAYS, LOW, PIECE, RIM, ROUND, SCALE, THICK, WALLS};

/// 심장에서 이 층까지 옮긴 거리.
const SHIFT: Vec3 = Vec3::new(AXIS[MODEL].x - MEMORY, 0.0, 0.0);
/// 두 도면실의 가운데와 모형 성의 가운데.
pub const STUDIES: [Vec3; 2] = [Vec3::new(AXIS[MODEL].x + 16.0, 0.0, 0.0), Vec3::new(AXIS[MODEL].x + 110.0, 0.0, 0.0)];
pub const HEART: Vec3 = Vec3::new(AXIS[MODEL].x + 61.0, 0.0, 0.0);
/// 탁자의 바닥에서 모형의 바닥까지. 모형 속에서 보면 거인의 발은 이것의 `SCALE`배만큼 밑에 있다.
pub const PLINTH: f32 = 0.55;
/// 모형 성의 바닥의 반폭.
pub const TRAY_HALF: Vec2 = Vec2::new(27.0, 18.0);
/// 거인이 물건마다 밟을 자리. 탁자의 가운데에서 잰 쪽이다. 물건이 비킬 쪽에서 조금 비켜 서서, 문 앞의 짝이 보는 화면에 늘 담긴다.
pub const TREADS: [Vec2; 5] = [Vec2::new(0.60, 0.80), Vec2::new(0.72, -0.69), Vec2::new(0.66, -0.75), Vec2::new(0.72, 0.69), Vec2::new(0.69, 0.72)];
/// 탁자의 가운데에서 거인이 밟는 자리까지. 모형에 바짝 붙어 서야 속에서 올려다본 몸이 크다.
pub const STEP: f32 = 4.9;
/// 거인의 키에 `SCALE` 위로 더 곱하는 것의 끝과, 그것이 1이 되는 거리. 멀면 더 커서 담과 상태판 사이를 채우고, 가까우면 작아져 얼굴이 상태판에 가리지 않는다.
const LOOM: [f32; 3] = [1.25, 1.9, 23.0];
/// 모형 속에서 본 거인은 이만큼 모형 쪽으로 다가서 있다. 탁자 위로 몸을 숙인 얼굴이 코앞에 온다.
const NEAR: f32 = 0.8;

/// 알림의 번호: 쿵, 미끄러짐, 저울대, 거인의 발소리, 창살.
pub const THUD: u8 = 24;
pub const SLIDE: u8 = 25;
pub const BEAM: u8 = 26;
pub const TROD: u8 = 27;
pub const HOIST: u8 = 28;

/// 혼자 온 사람이 저마다의 물건을 비키려고 서는 자리. 모형 성의 가운데에서 잰다. 둘째는 옛 자리보다 길에 가까워, 화면이 벽 너머의 길을 보지 않는다.
pub const LEVERS: [Vec3; 5] = {
    let mut at = old::LEVERS;
    at[1].x = 4.0;
    at
};

/// 이 방의 장치가 기억하는 것.
#[derive(Clone, Default, Debug)]
pub struct Works {
    /// 사람마다 화면이 기운 정도.
    bank: [f32; 2],
    /// 테를 밟고 있던 사람. 막 올라선 때에만 저울대가 운다.
    trod: [bool; 2],
    /// 혼자일 때 탁자를 도는 그림자의 각(라디안).
    round: f32,
}

/// 막는 물건 `n`이 선 자리와 비켜 가는 쪽, 막은 문틈.
pub fn slider(n: usize) -> (Vec3, Vec3, Vec3) {
    let s = &old::SLIDERS[n];
    (s.at + SHIFT, s.way, s.gap + SHIFT)
}

/// 물건 `n`이 비킨 정도. 0이면 문을 막았고 1이면 다 비켰다.
pub fn away(floor: &Floor, n: usize) -> f32 {
    floor.sets[floor.heart.model.sets[n]].value
}

/// `p`가 모형 속인지.
pub fn tiny(p: Vec3) -> bool {
    old::tiny(p - SHIFT)
}

/// `p`에 선 사람이 다음에 지날 문틈.
pub fn stop(p: Vec3) -> Option<usize> {
    old::stop(p - SHIFT)
}

/// `p`가 든 도면실.
pub fn study(p: Vec3) -> Option<usize> {
    STUDIES.iter().position(|s| (p - *s).with_y(0.0).length() < ROUND + 0.4)
}

/// `i`가 오래 가만히 서 있어 무게를 잃었는지.
pub fn dozes(w: &World, i: usize) -> bool {
    w.level.floor.as_ref().is_some_and(|f| f.heart.model.still[i] > old::DOZE)
}

/// `i`가 테에 서서, 모형 속의 짝이 다음에 지날 문의 물건을 비키고 있는지.
fn helps(w: &World, i: usize) -> bool {
    let (Some(p), Some(mate)) = (&w.players[i], &w.players[1 - i]) else { return false };
    let Some((off, k)) = old::treads(p.pos - SHIFT).zip(stop(mate.pos).filter(|_| tiny(mate.pos))) else { return false };
    let way = slider(k).1.normalize();
    off.normalize().dot(Vec2::new(way.x, way.z)) > 0.6
}

/// `p`가 탁자의 테 위인지. 거기서는 화면이 길이 아니라 탁자를 본다.
#[cfg(test)]
pub(crate) fn treads(p: Vec3) -> bool {
    old::treads(p - SHIFT).is_some()
}

/// 모형 속의 `i`가 올려다볼 거인의 머리끝. 화면이 짝을 담으려고 그리로 조금 돌고 고개를 든다. 문턱을 다 넘기 전에는 길만 본다.
pub(crate) fn gaze(w: &World, i: usize) -> Option<Vec3> {
    if w.room() != Some(MODEL) || !w.players[i].as_ref().is_some_and(|p| p.active() && tiny(p.pos) && p.pos.x > HEART.x - 20.0) {
        return None;
    }
    let mate = w.players[1 - i].as_ref().filter(|m| m.active()).map(|m| m.pos - Vec3::Y * RADIUS).or(w.shade().map(|s| s.feet))?;
    old::treads(mate - SHIFT)?;
    let (foot, size) = looms(study(mate)?, mate, w.players[i].as_ref()?.pos);
    Some(foot + Vec3::Y * 1.85 * size)
}

/// `n`번 탁자의 테에서 물건 `k`를 비키는 자리.
pub fn tread(n: usize, k: usize) -> Vec3 {
    STUDIES[n] + Vec3::new(TREADS[k].x, 0.0, TREADS[k].y) * STEP
}

/// `n`번 도면실에 선 것이 모형 속에서 보이는 자리.
pub fn grown(n: usize, p: Vec3) -> Vec3 {
    HEART + (p - STUDIES[n] - Vec3::Y * PLINTH) * SCALE
}

/// `n`번 탁자의 테를 밟은 `p`가, 모형 속의 `from`에서 볼 때 거인으로 디딘 자리와 몇 배로 큰지.
pub fn looms(n: usize, p: Vec3, from: Vec3) -> (Vec3, f32) {
    let foot = grown(n, p.with_y(0.0));
    let foot = HEART.lerp(foot, NEAR).with_y(foot.y);
    (foot, SCALE * ((foot - from).with_y(0.0).length() / LOOM[2]).clamp(LOOM[0], LOOM[1]))
}

/// 문에서 첫 탁자를 비켜 모형 속을 지나 건너편 문까지. 방의 서쪽 끝에서 잰 x와 z다.
const WAY: [[f32; 2]; 32] = [
    [16.0, -13.4], [17.4, -11.0], [21.0, -10.6], [24.5, -8.4], [25.2, -4.0], [27.0, -0.8], [30.0, 0.0], [36.0, -0.3], [42.0, -1.3], [47.6, -0.8], [52.0, 0.2], [56.0, 1.2], [59.2, -0.6],
    [60.5, -4.4], [62.6, -7.8], [66.4, -9.2], [70.0, -8.5], [74.2, -7.4], [75.25, -3.0], [75.4, 2.0], [77.4, 5.0], [82.0, 6.6], [88.0, 8.5], [94.0, 8.5], [100.0, 8.5], [105.0, 9.2], [111.0, 9.4], [116.4, 8.6], [119.4, 3.6], [119.2, -3.4], [116.2, -9.6], [111.8, -11.4],
];

pub static LINES: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| {
    let at = |[x, z]: [f32; 2]| AXIS[MODEL] + Vec3::new(x, 0.0, z);
    vec![line(curve(&WAY.into_iter().chain([[110.0, -13.4]]).map(at).collect::<Vec<_>>(), 6))]
});

pub(super) fn enter() -> (Vec3, Vec3) {
    begin(&LINES[0][0])
}

pub fn out() -> (Vec3, Vec3) {
    end(&LINES[0][0])
}

pub(crate) fn camps() -> Vec<Vec3> {
    [[19.8, -10.8], [64.4, -9.2], [106.0, 9.3]].map(|[x, z]| AXIS[MODEL] + Vec3::new(x, 0.0, z)).into()
}

pub(crate) fn lanterns() -> Vec<Vec3> {
    [[22.0, -11.9], [63.0, -11.6], [105.4, 11.9]].map(|[x, z]| AXIS[MODEL] + Vec3::new(x, 0.0, z)).into()
}

pub(crate) fn lamps() -> Vec<Vec3> {
    // 모형 속에서는 문 곁의 벽에 붙인다. 문 앞에서 기다리는 사람과 눈 사이에 기둥이 서지 않는다.
    let inside = [[40.0, -3.8], [48.2, -4.4], [52.9, -3.9], [66.6, -5.8], [72.4, 1.1], [79.6, 2.9], [86.9, 5.4]];
    along(&LINES[0][0], 8.6, 1.7).into_iter().filter(|p| !tiny(*p)).chain(inside.map(|[x, z]| AXIS[MODEL] + Vec3::new(x, 0.0, z))).collect()
}

/// 자 위를 걷는 동안. 모형 속으로 들수록 눈이 멀어져 사람이 작아진다.
const RULER: Shot = Shot { back: 7.0, up: 4.0, ahead: 4.0, aim: 1.0, lens: 62.0, solid: false };
/// 둥근 도면실에서는 벽 안에 든다.
const STUDY: Shot = Shot { back: 5.0, up: 3.0, aim: 0.9, lens: 66.0, solid: true, ..RULER };
/// 두 문턱길. 눈이 널벽보다 높이 떠서, 문을 드나들며 벽이 화면을 덮지 않는다.
const HALL: Shot = Shot { back: 6.0, up: 6.4, ahead: 4.0, aim: 0.6, lens: 64.0, solid: false };
/// 모형 속. 잘린 벽 너머로 거인의 온몸이 보인다.
const INSIDE: Shot = Shot { back: 8.4, up: 6.6, ahead: 5.0, aim: 1.6, lens: 64.0, solid: false };

pub(crate) fn level(l: &mut Level) {
    let at = |x: f32, y: f32, z: f32| AXIS[MODEL] + Vec3::new(x, y, z);
    // 탁자의 테에서는 눈을 한자리에 두고 모형을 화면 가득 담는다. 거인이 가장자리로 돌면 고개만 돌린다. 테의 어디에 서 있는지가 곧 조작이다.
    for mid in STUDIES {
        let look = View::Rail { run: [Vec3::ZERO; 2], eye: [mid + Vec3::new(0.0, 8.0, 7.4); 2], look: [mid + Vec3::new(0.0, 0.4, 0.2); 2], lens: 58.0 };
        l.shot(mid - Vec3::new(TABLE, 4.0, TABLE + 1.6), mid + Vec3::new(TABLE, 12.0, TABLE), look);
    }
    let chase = |shot: Shot| View::Chase { way: Way::Stairs(&LINES), shot };
    for [low, high] in [[28.6, 38.0], [88.0, 101.0]] {
        l.shot(at(low, -4.0, -2.4), at(high, 40.0, 11.0), chase(HALL));
    }
    for [low, high] in [[-6.0, 30.0], [88.0, 126.0]] {
        l.shot(at(low, -4.0, -18.0), at(high, 40.0, 18.0), chase(STUDY));
    }
    l.shot(at(38.0, -4.0, -18.0), at(88.0, 40.0, 18.0), chase(INSIDE));
    stairs(l, MODEL, &LINES, RULER);
    // 옛 화면은 북쪽만 보아 거인이 담기지 않고, 창살이 오르는 것은 눈앞에서 보인다.
    let floor = l.floor_mut();
    let own = (floor.zones.len(), floor.reveals.len(), floor.beats.len());
    old::build(l, MODEL);
    let floor = l.floor_mut();
    floor.zones.truncate(own.0);
    floor.reveals.truncate(own.1);
    floor.beats.truncate(own.2);
    let (sill, inward) = out();
    crate::glass::grate(l, ACROSS, sill + inward * 0.3, 0.0, 2.45, super::DOOR + 0.2);
    // 탁자 위의 성과 그 동쪽 끝에 켜진 작은 문을 보고 등 뒤로 온다.
    let (door, inward) = enter();
    let gate = STUDIES[0] + Vec3::new(27.0, 3.0, 8.5) / SCALE + Vec3::Y * PLINTH;
    let look = [gate, door + inward * 5.0 + Vec3::Y];
    l.floor_mut().reveals.push((MODEL, View::Rail { run: [Vec3::ZERO; 2], eye: [STUDIES[0] + Vec3::new(-4.6, 3.6, 3.4), door - inward * 0.4 + Vec3::Y * 3.0], look, lens: 54.0 }));
}

/// 붙박은 화면이 덮는 탁자 둘레의 반폭. 문이 난 북쪽으로는 조금 더 넓다. 지나는 길은 이 밖으로 돈다.
const TABLE: f32 = 6.9;

pub(crate) fn step(w: &mut World) {
    let tick = w.tick;
    let open = w.level.group_on(ACROSS, tick);
    // 짝이 지나야 할 문을 바르게 비켜 주고 선 거인은 졸지 않는다. 기다려 준 사람이 벌을 받지 않는다.
    for i in 0..2 {
        if helps(w, i) {
            w.level.floor_mut().heart.model.still[i] = 0;
        }
    }
    old::step(w);
    // 한 사람이 건너왔는데 짝이 자리를 비웠으면 창살은 기다리지 않는다.
    let here = |i: usize| w.players[i].as_ref().map(|p| p.active() && study(p.pos) == Some(1));
    if !open && (0..2).any(|i| here(i) == Some(true)) && (0..2).all(|i| here(i) != Some(false) || dozes(w, i)) {
        w.level.switches.iter_mut().filter(|s| s.group == ACROSS).for_each(|s| s.on_until = u32::MAX);
    }
    // 옛 장치의 알림을 이 방의 번호로 바꾼다.
    for n in w.notices.iter_mut().filter(|n| n.tick == tick) {
        n.event = match n.event {
            Event::Cue(slam::SLAM) => Event::Cue(THUD),
            Event::Cue(slam::CREAK) => Event::Cue(SLIDE),
            other => other,
        };
    }
    if !open && w.level.group_on(ACROSS, tick) {
        w.notify(Event::Cue(HOIST), out().0 + Vec3::Y * 3.0);
    }
    let floor = w.level.floor_mut();
    let (mut works, tilt) = (floor.fort.model.clone(), floor.heart.model.tilt);
    let mut cues = vec![];
    for (i, p) in w.players.iter().enumerate() {
        let Some(p) = p.as_ref().filter(|p| p.active()) else { continue };
        let on = study(p.pos).filter(|_| old::treads(p.pos - SHIFT).is_some());
        if let Some(n) = on {
            if !works.trod[i] {
                cues.push((BEAM, STUDIES[n] + Vec3::Y * 0.4));
            }
            let inside = w.players[1 - i].as_ref().is_some_and(|m| tiny(m.pos));
            if inside && p.speed() > 2.0 && p.ground.is_some() && (tick + 11).is_multiple_of(22) {
                cues.push((TROD, looms(n, p.pos, HEART).0));
            }
        }
        works.trod[i] = on.is_some();
        // 화면은 모형 속에서만, 보는 쪽의 옆으로 기운 만큼 기운다.
        let side = w.cameras[i].heading.cross(Vec3::Y);
        let bank = if tiny(p.pos) { side.dot(Vec3::new(tilt.x, 0.0, tilt.y)) * 0.09 } else { 0.0 };
        works.bank[i] += (bank - works.bank[i]) * 0.08;
    }
    // 혼자면 그림자가 탁자를 돌며, 성이 어느 쪽으로 기울어야 하는지 등으로 비춘다.
    if let Some(p) = w.players.iter().flatten().next().filter(|_| w.solo()).map(|p| p.pos) {
        let n = usize::from(p.x > AXIS[MODEL].x + 92.0);
        let to = TREADS[stop(p).unwrap_or(4)];
        let left = (to.y.atan2(to.x) - works.round + PI).rem_euclid(2.0 * PI) - PI;
        works.round += left.clamp(-PACE, PACE);
        let off = Vec3::new(works.round.cos(), 0.0, works.round.sin());
        let (facing, pose) = if left.abs() > PACE { (off.cross(Vec3::NEG_Y) * left.signum(), folk::Pose::Walk) } else { (-off, folk::Pose::Look) };
        super::shade(w, STUDIES[n] + off * STEP, facing, pose);
    }
    let floor = w.level.floor_mut();
    floor.bank = works.bank;
    floor.fort.model = works;
    cues.into_iter().for_each(|(n, at)| w.notify(Event::Cue(n), at));
    if w.level.group_on(ACROSS, tick) {
        cross(w, MODEL);
    }
}

/// 그림자가 탁자의 테를 도는 빠르기(한 틱의 라디안).
const PACE: f32 = 0.012;

/// 둘이면 2P가 먼저 거인이 되어 1P를 보내고, 건너간 1P가 거인이 되어 2P를 보낸다. 모형 속은 옛 봇이 지나고, 다 건너면 길을 따라 나간다.
pub(crate) fn bot(w: &World, i: usize) -> Option<Input> {
    let p = w.players[i].as_ref()?;
    let mate = w.players[1 - i].as_ref().filter(|m| m.active());
    // 짝이 오래 가만히 있으면 자리를 비운 것으로 치고 혼자 건넌다.
    let gone = dozes(w, 1 - i);
    match (study(p.pos), mate) {
        // 창살이 열렸으면 나간다. 자리를 비웠던 짝이 뒤늦게 오면 도로 보내 준다.
        (Some(1), m) if w.level.group_on(ACROSS, w.tick) && m.is_none_or(|m| gone || study(m.pos) == Some(1)) => None,
        (Some(0), Some(m)) if i == 1 && !gone && study(m.pos) != Some(1) && p.pos.x > AXIS[MODEL].x + 20.0 => Some(tend(w, i, 0, m.pos)),
        (Some(1), Some(m)) if study(m.pos) != Some(1) => Some(tend(w, i, 1, m.pos)),
        (Some(0), _) => None,
        // 둘 다 모형 속이면 무게가 서로 지워진다. 뒤에 선 사람이 저울의 가운데나 문턱길로 물러난다.
        (None, Some(m)) if !gone && tiny(p.pos) && tiny(m.pos) && (stop(p.pos), i) < (stop(m.pos), 1 - i) => match stop(p.pos) {
            Some(0) => Some(Bot::new(w, i, p).walk(HEART - Vec3::X * 30.0)),
            Some(1) => Some(Bot::new(w, i, p).walk(HEART)),
            _ => Some(Input::default()),
        },
        // 혼자서 둘째 물건을 비키러 가는 자리만 옛 봇과 다르다.
        (None, m) if stop(p.pos) == Some(1) && tiny(p.pos) && w.level.floor.as_ref().is_some_and(|f| away(f, 1) < 0.98) && (gone || m.is_none_or(|m| old::treads(m.pos - SHIFT).is_none())) => Some(Bot::new(w, i, p).walk(HEART + LEVERS[1])),
        _ => Some(crate::heart::bot::model(w, i)),
    }
}

/// `n`번 탁자의 테를 따라 돌아, `m`에 선 짝이 지나야 할 문의 물건을 비키는 자리에 선다.
fn tend(w: &World, i: usize, n: usize, m: Vec3) -> Input {
    let p = w.players[i].as_ref().expect("제 몸이 있다");
    let off = (p.pos - STUDIES[n]).with_y(0.0).normalize_or(Vec3::Z);
    let to = tread(n, stop(m).unwrap_or(4)) - STUDIES[n];
    // 모형의 모서리에 걸리지 않게 테의 한가운데를 돈다.
    let next = if off.angle_between(to) < 0.2 { to } else { Quat::from_rotation_y(0.45f32.min(off.angle_between(to)) * off.cross(to).y.signum()) * off * 5.4 };
    Bot::new(w, i, p).walk(STUDIES[n] + next)
}

/// 막은 물건이 아직 비키지 않은 문 앞이거나, 그것을 비키러 길을 벗어났다 돌아오는 사람인지. 짝을 기다리는 나가는 문도 그렇다.
#[cfg(test)]
pub(crate) fn waits(w: &World, i: usize) -> bool {
    let (Some(p), Some(floor)) = (&w.players[i], &w.level.floor) else { return false };
    let Some(k) = stop(p.pos).filter(|_| tiny(p.pos)) else { return false };
    away(floor, k) < 0.98 && (p.pos - slider(k).2).with_y(0.0).length() < 5.0 || super::off(floor, p.pos - Vec3::Y * RADIUS) > 2.5
}

#[cfg(test)]
mod tests {
    use super::super::tests::{ALL, run, wake};
    use super::*;

    const DROP: Vec3 = Vec3::new(0.0, RADIUS, 0.0);

    fn away(w: &World, k: usize) -> f32 {
        super::away(w.level.floor.as_ref().unwrap(), k)
    }

    fn at(w: &World, i: usize) -> Vec3 {
        w.players[i].as_ref().unwrap().pos
    }

    fn local(w: &World) -> Vec<Vec3> {
        w.players.iter().flatten().map(|p| p.pos - AXIS[MODEL]).collect()
    }

    /// 문마다 그 앞의 방에 선 자리.
    const ROOMS: [[f32; 2]; 5] = [[43.0, -1.3], [56.5, 1.0], [62.0, -7.5], [75.0, -4.0], [77.4, 5.4]];

    /// 함께 가면 저마다 한 번씩 거인이 되어 서로를 보내 준다.
    #[test]
    fn each_becomes_the_giant_once() {
        let mut w = wake(&[0, 1], 6, 0.0);
        let mut giants = vec![];
        while w.room() == Some(MODEL) {
            w.step([w.bot(0), w.bot(1)]);
            for i in 0..2 {
                let on = w.players[i].as_ref().is_some_and(|p| old::treads(p.pos - SHIFT).is_some());
                if on && tiny(at(&w, 1 - i)) && giants.last() != Some(&i) {
                    giants.push(i);
                }
            }
            assert!(w.tick < 60 * 90, "{:?}", local(&w));
        }
        assert_eq!((giants, w.falls), (vec![1, 0], 0));
    }

    /// 처음부터 끝까지 함께 가는 동안, 거인의 화면에는 (막 올라서 눈이 옮겨 가는 때 말고는) 작은 짝이 늘 있고 문턱을 벗어난 속의 사람의 화면에는 거인의 얼굴이 거의 늘 있다. 갈라진 반쪽 화면의 너비로 잰다.
    #[test]
    fn the_partner_is_in_both_views() {
        // 화면의 가운데에서 가장자리까지를 1로 본 자리. 그릴 때 좁은 반쪽 화면은 가로가 1.1이 되게 시야를 넓힌다.
        let sees = |w: &World, i: usize, who: Vec3| {
            let pose = w.cameras[i].pose();
            let (ahead, off) = ((pose.target - pose.eye).normalize(), who - pose.eye);
            let side = ahead.cross(Vec3::Y).normalize();
            let deep = off.dot(ahead).max(0.1) * (pose.lens / 2.0).to_radians().tan();
            Vec2::new(off.dot(side) / 1.1, off.dot(side.cross(ahead)) / 1.236) / deep
        };
        let holds = |w: &World, i: usize, who: Vec3| sees(w, i, who).abs().max_element() < 0.92;
        let mut w = wake(&[0, 1], 6, 0.0);
        let (mut seen, mut small) = ([[0, 0]; 2], [0, 0]);
        while w.room() == Some(MODEL) {
            w.step([w.bot(0), w.bot(1)]);
            for i in 0..2 {
                let (p, m) = (at(&w, i), at(&w, 1 - i));
                if !tiny(p) || old::treads(m - SHIFT).is_none() {
                    continue;
                }
                let n = study(m).unwrap();
                small = [small[0] + i32::from(holds(&w, 1 - i, STUDIES[n] + Vec3::Y * PLINTH + (p - HEART) / SCALE)), small[1] + 1];
                let (foot, size) = looms(n, m, p);
                let face = foot + Vec3::Y * 1.45 * size;
                // 상태판은 화면의 위쪽 5분의 1을 덮는다.
                let on = holds(&w, i, face) && sees(&w, i, face).y < 0.6;
                if p.x > HEART.x - 16.5 {
                    seen[i] = [seen[i][0] + i32::from(on), seen[i][1] + 1];
                }
            }
            assert!(w.tick < 60 * 90, "{:?}", local(&w));
        }
        assert!(small[0] * 100 >= small[1] * 95, "{small:?}");
        assert!(seen.iter().all(|[on, all]| *all > 200 && on * 100 >= all * 90), "{seen:?}");
    }

    /// 바르게 밟고 기다리는 거인은 오래 서 있어도 문을 붙들고, 문 앞을 서성이는 짝의 무게에 지지 않는다.
    #[test]
    fn a_waiting_giant_keeps_the_gate() {
        for (n, k) in (0..2).flat_map(|n| (0..5).map(move |k| (n, k))) {
            let mut w = wake(&[0, 1], 7, 0.0);
            let [x, z] = ROOMS[k];
            w.players[0].as_mut().unwrap().seat(AXIS[MODEL] + Vec3::new(x, RADIUS, z), Vec3::X);
            w.players[1].as_mut().unwrap().seat(tread(n, k) + DROP, Vec3::X);
            for t in 0..900 {
                let off = Vec3::new((t as f32 / 40.0).sin() * 2.0, 0.0, 0.0);
                let walk = Bot::new(&w, 0, w.players[0].as_ref().unwrap()).walk(AXIS[MODEL] + Vec3::new(x, 0.0, z) + off);
                w.step([walk, Input::IDLE]);
                assert!(t < 200 || away(&w, k) > 0.98, "{n} {k} {t} {:?}", local(&w));
            }
        }
    }

    /// 언제 짝이 나가고 돌아와도 남은 사람이 방을 나선다. 막 거인이 되어 탁자의 어디에 서 있어도 그렇다.
    #[test]
    fn leaving_midway_never_stops_the_walk() {
        for (gone, cut) in (0..2).flat_map(|g| (3..20).map(move |c| (g, c * 90))) {
            for back in [false, true] {
                let mut w = wake(&[0, 1], 6, 0.0);
                for t in 0.. {
                    if t == cut { w.leave(gone) }
                    if back && t == cut + 300 { w.join(gone) }
                    w.step([w.bot(0), w.bot(1)]);
                    if w.room() != Some(MODEL) { break }
                    assert!(t < 60 * 90, "{gone} {cut} {back} {:?}", local(&w));
                }
            }
        }
    }

    /// 두 사람이 아무렇게나 뛰고 대시해도, 물건이 비킨 적 없는 문은 지나지 못하고 다 건너기 전에는 나가지 못한다.
    #[test]
    fn no_gate_can_be_jumped() {
        let mut past = 0;
        for (k, seed) in (0..5).flat_map(|k| (0..6u32).map(move |s| (k, s))) {
            let mut w = wake(&[0, 1], 7, 0.0);
            w.players[0].as_mut().unwrap().seat(AXIS[MODEL] + Vec3::new(ROOMS[k][0], RADIUS, ROOMS[k][1]), Vec3::X);
            w.players[1].as_mut().unwrap().seat(STUDIES[seed as usize % 2] + Vec3::new(0.0, RADIUS, -9.0), Vec3::X);
            let mut dice = seed * 7919 + k as u32 * 97 + 1;
            let mut next = move || { dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); dice >> 16 };
            let (mut now, mut open) = ([Input::IDLE; 2], [false; 5]);
            for t in 0..60 * 30 {
                if t % 9 == 0 {
                    now = [0, 1].map(|_| { let n = next(); Input { stick: Vec2::from_angle(n as f32), jump: n & 1 > 0, dash: n & 2 > 0, special: n & 4 > 0, roll: n & 8 > 0, ..Input::IDLE } });
                }
                w.step(now);
                if w.room() != Some(MODEL) {
                    assert!(w.level.group_on(ACROSS, w.tick), "건너지 않고 나갔다 {k} {seed} {t}");
                    break;
                }
                (0..5).for_each(|n| open[n] |= away(&w, n) > 0.1);
                let to = stop(at(&w, 0)).unwrap_or(5);
                past += usize::from(to > k);
                assert!((k..to).all(|n| open[n]), "{k} {seed} {t} {to} {open:?} {:?}", local(&w));
            }
        }
        assert!(past > 0, "아무도 지나지 못했으면 잰 것이 없다");
    }

    /// 문틈과 물건 둘레의 어디에 서 있어도, 물건이 오가는 동안 끼거나 벽을 지나 밀려나지 않는다. 앞을 누르고 있어도 그렇다.
    #[test]
    fn nobody_is_crushed() {
        for (k, along, off) in (0..5).flat_map(|k| [-4.2, -2.0, 0.0, 2.0, 4.2].into_iter().flat_map(move |a| [-0.2f32, 0.9, 2.6].map(|o| (k, a, o)))).filter(|&(_, a, o)| o > 0.0 || a == 0.0) {
            let (from, way, gap) = slider(k);
            let back = (from - gap).normalize();
            let mut w = wake(&[0, 1], 7, 0.0);
            w.players[0].as_mut().unwrap().seat(gap + back * off + way.normalize() * along + DROP, -back);
            for n in 0..4 {
                let side = way.normalize() * if n % 2 == 0 { STEP } else { -STEP };
                for _ in 0..150 {
                    w.players[1].as_mut().unwrap().seat(STUDIES[0] + side + DROP, Vec3::X);
                    let press = if n > 1 { Bot::new(&w, 0, w.players[0].as_ref().unwrap()).walk(at(&w, 0) - back * 4.0) } else { Input::IDLE };
                    w.step([press, Input::IDLE]);
                }
                let p = w.players[0].as_ref().unwrap();
                let place = p.pos - HEART;
                assert!(w.falls == 0 && p.active() && p.ground.is_some() && place.y < 2.0 && (place.x > 26.0 || place.z.abs() < 18.0 && place.x.abs() < 28.0), "{k} {along} {off} {n} {place}");
            }
        }
    }

    /// 막힌 문 앞에서 한 번에 300틱을 넘게 기다리지 않는다. 거인만 짝을 보내는 동안 서 있는다.
    #[test]
    fn waits_are_short() {
        for players in ALL {
            let mut w = wake(players, 6, 0.0);
            let mut still = [0; 2];
            while w.room() == Some(MODEL) {
                w.step([w.bot(0), w.bot(1)]);
                for &i in players {
                    let p = w.players[i].as_ref().unwrap();
                    let held = p.speed() < 1.0 && study(p.pos).is_none();
                    still[i] = if held { still[i] + 1 } else { 0 };
                    assert!(still[i] < 300, "{players:?} {i} {:?}", local(&w));
                }
                assert!(w.tick < 60 * 90, "{players:?} {:?}", local(&w));
            }
        }
    }

    /// 짝이 탁자의 어디를 밟은 채, 또는 모형 속의 어디에 선 채, 또는 문 앞과 건너편에서 자리를 비워도 남은 사람은 건너가고 나가는 창살이 열린다.
    #[test]
    fn an_idle_partner_holds_nobody() {
        let rim = (0..8).map(|n| STUDIES[0] + Quat::from_rotation_y(n as f32 * PI / 4.0) * Vec3::X * STEP);
        let inside = [[38.0, 1.0], [50.0, 14.0], [66.0, 14.0], [60.0, -12.0], [75.0, 10.0]].map(|[x, z]| AXIS[MODEL] + Vec3::new(x, 0.0, z));
        let door = [[16.0, -12.0], [104.0, 9.0]].map(|[x, z]| AXIS[MODEL] + Vec3::new(x, 0.0, z));
        let inside = inside.into_iter().chain(door);
        for (spot, i) in rim.map(|s| (s, 0)).chain(inside.into_iter().flat_map(|s| [(s, 0), (s, 1)])) {
            let mut w = wake(&[0, 1], 6, 0.0);
            w.players[1 - i].as_mut().unwrap().seat(spot + DROP, Vec3::X);
            let press = |w: &World, n: usize| if n == i { w.bot(n) } else { Input::IDLE };
            assert!(run(&mut w, 60 * 90, press, |w| study(at(w, i)) == Some(1) && w.level.group_on(ACROSS, w.tick)), "{i} {} {:?}", spot - AXIS[MODEL], local(&w));
        }
    }

    /// 여는 화면은 벽과 탁자를 뚫지 않고 부드럽게 온다. 혼자면 그림자가 탁자를 돌고, 모형 속에서 본 자리가 늘 앞쪽이다.
    #[test]
    fn the_opening_glides_over_the_table() {
        let mut w = wake(&[0], 6, 0.0);
        w.level.floor_mut().visited[MODEL] = false;
        w.cut_cameras();
        w.step([Input::IDLE; 2]);
        assert!(w.revealing() && w.shade().is_some());
        while w.revealing() {
            w.step([Input::IDLE; 2]);
            let (new, old) = (w.cameras[0].pose(), w.prev_cameras[0].pose());
            let near = w.level.blocks.iter().find(|b| b.look == crate::level::Look::Stage && b.push_out(new.eye, 0.15).is_some());
            assert!(near.is_none(), "{} {near:?}", new.eye - AXIS[MODEL]);
            assert!((new.target - new.eye).angle_between(old.target - old.eye) < 0.08 && new.eye.distance(old.eye) < 1.0, "{}", w.tick);
        }
    }

    /// 붙박은 화면은 지나는 길에 닿지 않는다. 앞만 누르는 사람이 탁자로 끌려가지 않는다.
    #[test]
    fn the_road_keeps_clear_of_the_tables() {
        for p in &LINES[0][0] {
            for mid in STUDIES {
                let off = *p - mid;
                assert!(off.x.abs().max(off.z).max(-off.z - 1.6) > TABLE + 0.3, "{}", *p - AXIS[MODEL]);
            }
        }
    }
}
