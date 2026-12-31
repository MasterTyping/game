//! 방5의 오르기 "종탑"(구역 4, y 28 → 44). 종 다섯이 축 하나에 지렛대로 매달려 있다. 홀수째 종이 오르면 짝수째 종이 내린다.
//!
//! 1P의 태엽은 홀수째 종을, 2P의 태엽은 짝수째 종을 올린다. 혼자면 쥔 동안 홀수째가, 놓으면 짝수째가 오른다.
//! 내 종이 다 오르면 다음 종이 바로 곁에 내려와 있다. 그때 앞의 가로대가 들리고, 건너가 갈아탄다.
//! 꼭대기의 마당에서 함께 90틱을 당겼다 놓으면 큰 종의 멍에가 부러진다. 거기서부터는 `slope`에 있다.

use std::sync::LazyLock;

use glam::Vec3;

use super::slope::{self, Great, SHUTTER, SNAP};
use super::{BRIDGES, CROWN, HALF, IN, PEAL, SHAFT, WALL, WIDE, between, bridge, curve, deck, line, polar, shell, spot, stairs, turn};
use crate::camera::{Act, Shot, View, Way, Zone, nearest};
use crate::clock::arbor::{self, Arbor, Lone, Turn};
use crate::level::{Block, Level, Look, SwitchKind};
use crate::rooms::Bot;
use crate::rpg::Event;
use crate::turn::Motion;
use crate::{Input, RADIUS, World};

/// 종의 수와, 첫 종의 각과 종 사이의 각.
pub const BELLS: usize = 5;
const FIRST: f32 = 213.0;
const STEP: f32 = 59.25;
/// 지렛대가 걸린 반지름과, 거기서 안장까지의 팔과, 팔이 기우는 각(도).
pub const PIVOT: f32 = 4.9;
pub const ARM: f32 = 3.4;
pub const LEAN: f32 = 28.0;
/// 첫 안장이 내려온 높이와, 종마다 높아지는 만큼.
const FOOT: f32 = 28.0;
const PITCH: f32 = 3.4;
/// 안장의 반폭(바깥쪽, 둘레 쪽)과 두께.
pub const SADDLE: [f32; 2] = [1.7, 2.0];
const THICK: f32 = 0.3;
/// 1P의 태엽으로 끝까지 가는 틱과, 큰 종의 멍에가 부러질 만큼 당기는 틱.
const SWING: u32 = 90;
pub const DRAWN: u32 = 90;
/// 혼자 놓으면 감는 것보다 이만큼 빨리 풀린다. 2P의 태엽과 같다.
const BACK: f32 = 2.0;
/// 다음 종이 이만큼 가까운 높이에 오면 가로대가 들린다.
const LEVEL: f32 = 0.35;
/// 안장 앞의 가로대의 높이.
pub const BAR: f32 = 1.1;
/// 다리에서 허공으로 나온 마루의 안쪽 끝. 첫 종으로 나가는 문은 여기서 회랑까지다.
pub const TONGUE: f32 = 6.2;
/// 큰 종이 떨어진 것을 적는 스위치.
pub const TOLL: usize = 8 * PEAL;

/// 마당에 올라서는 아귀의 각. 마지막 종이 끝에 올라온다. 뒤따르는 눈이 바닥을 뚫지 않게 한 종 앞부터 비어 있다.
pub const HATCH: [f32; 2] = [-14.0, 108.0];
/// 마당의 바닥이 비어 있는 안팎의 반지름.
pub const MOUTH: [f32; 2] = [5.6, 13.2];
/// 아귀에서 마당에 올라서는 첫 널의 각과, 그 가운데에서 문이 선 널의 가장자리까지.
pub const LIP: f32 = HATCH[1] + 4.95;
pub const EDGE: f32 = 0.76;
/// 태엽 손잡이가 선 자리: 다리의 끝과 덧문 곁이다.
pub const KEYS: [[f32; 3]; 2] = [[12.4, 189.0, 28.0], [17.6, 29.0, CROWN]];

/// 이 방의 장치가 기억하는 것. 내리막의 것도 여기에 둔다.
#[derive(Clone, Default, Debug)]
pub struct Works {
    pub arbor: Arbor,
    /// 안장마다의 벌과, 그 앞의 가로대. 뒤의 둘은 첫 종 앞의 문과 마당에 오르는 문이다.
    pub sets: [usize; BELLS],
    bars: [usize; BELLS + 2],
    /// 축이 간 만큼과 지난 틱의 것. 1이면 홀수째 종이, 0이면 짝수째 종이 다 올라와 있다.
    pub swing: f32,
    pub was: f32,
    /// 저마다 마지막으로 탄 종.
    seats: [Option<usize>; 2],
    /// 꼭대기에서 함께 당긴 틱.
    pub drawn: u32,
    pub great: Great,
    /// 종에 치인 사람이 다시 달릴 때까지 종이 기다리는 틱과, 다시 이은 층에서 누가 걷기를 기다리는지.
    pub(super) wait: u32,
    pub(super) asleep: bool,
    /// 덧문과 그 앞을 막은 상자.
    pub shutter: usize,
    pub(super) stop: usize,
    /// 천창의 두 널다리와 그 위를 막은 상자, 밟은 발판과 그것이 눕히는 쪽.
    pub leaves: [usize; 2],
    pub(super) locks: [usize; 2],
    pub pressed: [bool; 2],
    pub(super) sent: [usize; 2],
}

/// `k`번 종이 매달린 각.
pub fn angle(k: usize) -> f32 {
    FIRST + STEP * k as f32
}

/// 축이 `swing`일 때 `k`번 종의 팔이 수평에서 들린 각(도).
pub fn lean(k: usize, swing: f32) -> f32 {
    LEAN * if k.is_multiple_of(2) { 1.0 - 2.0 * swing } else { 2.0 * swing - 1.0 }
}

/// 팔이 걸린 축. 안장의 윗면을 기준으로 한 높이다.
pub fn pivot(k: usize) -> Vec3 {
    spot(PEAL, PIVOT, angle(k), FOOT + PITCH * k as f32 + ARM * LEAN.to_radians().sin())
}

/// 축이 `swing`일 때 `k`번 안장의 윗면 가운데.
pub fn seat(k: usize, swing: f32) -> Vec3 {
    let (sin, cos) = lean(k, swing).to_radians().sin_cos();
    pivot(k) + turn(angle(k)) * Vec3::new(ARM * cos, ARM * sin, 0.0)
}

/// `k`번 종에서 다음 데로 건너갈 때인지. 마지막 종의 다음은 마당이다.
pub fn ready(k: usize, swing: f32) -> bool {
    let next = if k + 1 < BELLS { seat(k + 1, swing).y } else { CROWN };
    next - seat(k, swing).y < LEVEL
}

/// 첫 종이 다리에 내려와 있는지.
pub fn docked(swing: f32) -> bool {
    seat(0, swing).y - FOOT < LEVEL
}

/// 큰 종을 왼쪽에 두고 마당을 돌아 덧문으로 나가는 길. 도는 쪽이 오르던 쪽과 같다.
static ROUNDS: LazyLock<Vec<Vec3>> = LazyLock::new(|| curve(&[[8.8, 116.0], [10.2, 150.0], [11.0, 190.0], [11.4, 230.0], [12.0, 270.0], [13.4, 302.0], [14.9, 330.0], [15.6, 346.0], [16.0, 357.0]].map(|[r, a]| spot(PEAL, r, a, CROWN)), 5));

/// 종탑을 올라 마당을 돌고 지붕 길을 내려와 윗문까지. 천창에서만 두 길로 갈라진다.
pub static LINES: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| {
    let mut road = vec![spot(PEAL, WALL, 180.0, 28.0), spot(PEAL, 12.4, 180.0, 28.0), spot(PEAL, 9.4, 186.0, 28.0)];
    // 종 위에서는 오르내리는 가운데의 높이를 지난다.
    let count = 48;
    road.extend((0..=count).map(|n| {
        let t = n as f32 / count as f32;
        spot(PEAL, 8.1, 198.0 + (468.0 - 198.0) * t, (FOOT + PITCH * BELLS as f32 * (t * 1.06 - 0.03) + 0.4).clamp(FOOT, CROWN))
    }));
    road.extend(&*ROUNDS);
    (0..2).map(|lane| line([&road[..], &slope::road(lane)].concat())).collect()
});
pub static ROAD: LazyLock<&'static [Vec3]> = LazyLock::new(|| &LINES[0][0]);

/// 통 건너편의 종까지 보이게 조금 물러선다.
const SHOT: Shot = Shot { back: 8.0, up: 3.8, ..IN };

/// 7은 M4, 8은 마당, 나머지는 내리막의 것이다.
pub(crate) fn camps() -> Vec<Vec3> {
    [spot(PEAL, 14.4, 180.0, 28.0), spot(PEAL, 14.9, 328.0, CROWN)].into_iter().chain(slope::camps()).collect()
}

pub(crate) fn lanterns() -> Vec<Vec3> {
    [spot(PEAL, 20.0, 190.5, 28.0), spot(PEAL, 18.4, 322.0, CROWN)].into_iter().chain(slope::lanterns()).collect()
}

/// 지렛대의 받침 위에 세운 등의 발치. 종을 갈아타는 사람의 발밑을 비춘다. 딛고 오르지 못하게 상자가 없다.
pub fn bracket(k: usize) -> Vec3 {
    pivot(k) + turn(angle(k)) * Vec3::new(-1.5, -0.55, 0.52)
}

pub(crate) fn lamps() -> Vec<Vec3> {
    [(20.3, 169.5, 28.0), (13.1, 193.0, 28.0), (13.1, 167.5, 28.0), (13.9, 112.0, CROWN), (19.2, 36.5, CROWN), (19.6, 150.0, CROWN), (19.6, 262.0, CROWN), (20.3, 336.0, CROWN)].map(|(r, a, y)| spot(PEAL, r, a, y)).into()
}

/// 둘레를 따라 두른 낮은 난간. `high`까지는 눈에 보이지 않는 막이다.
fn rail(l: &mut Level, r: f32, [from, to]: [f32; 2], y: f32, high: f32) {
    let count = ((to - from) / 10.0).ceil();
    let half = (to - from) / count / 2.0;
    for k in 0..count as usize {
        let at = spot(PEAL, r, from + half * (2 * k + 1) as f32, y + high / 2.0);
        l.blocks.push(Block { center: at, half: Vec3::new(0.06, high / 2.0, r * half.to_radians().tan()), rot: turn(from + half * (2 * k + 1) as f32), look: if high > BAR { Look::Barrier } else { Look::Unseen } });
    }
}

/// 각 `a`를 따라 안에서 밖으로 놓인 난간.
fn spoke(l: &mut Level, [near, far]: [f32; 2], a: f32, y: f32, high: f32) -> usize {
    let look = if high > BAR { Look::Barrier } else { Look::Unseen };
    l.blocks.push(Block { center: spot(PEAL, near.midpoint(far), a, y + high / 2.0), half: Vec3::new((far - near) / 2.0, high / 2.0, 0.06), rot: turn(a), look });
    l.blocks.len() - 1
}

pub(crate) fn level(l: &mut Level) {
    // 덧문이 넘어진 데만 난간이 없다.
    shell(l, PEAL, &[], |a| if between(a, SHUTTER) < slope::OPEN { CROWN - 2.0 } else { CROWN + 1.2 });
    bridge(l, PEAL, 4, TONGUE);
    let foot = spot(PEAL, 14.4, 180.0, 28.0);
    let mut works = Works::default();
    for k in 0..BELLS {
        let half = Vec3::new(SADDLE[0], THICK / 2.0, SADDLE[1]);
        let out = turn(angle(k)) * Vec3::X;
        l.blocks.push(Block { center: seat(k, 0.0) - Vec3::Y * THICK / 2.0, half, rot: turn(angle(k)), look: Look::Tray });
        let block = l.blocks.len() - 1;
        let axis = out.cross(Vec3::Y) * if k.is_multiple_of(2) { -1.0 } else { 1.0 };
        works.sets[k] = l.turning(&[block], Motion::Orbit { at: pivot(k) - Vec3::Y * THICK / 2.0, axis, angle: 2.0 * LEAN.to_radians() }, foot);
        // 자리는 `bars`가 안장을 따라 옮긴다.
        l.blocks.push(Block { center: Vec3::ZERO, half: Vec3::new(SADDLE[0], BAR / 2.0, 0.06), rot: turn(angle(k)), look: Look::Unseen });
        works.bars[k] = l.blocks.len() - 1;
    }
    // 다리에서 나온 마루의 난간. 첫 종 쪽은 종이 내려와야 열린다.
    let [a, y] = BRIDGES[4];
    works.bars[BELLS] = spoke(l, [TONGUE, SHAFT + 2.0 * HALF], a + WIDE + 3.2, y, 7.0);
    spoke(l, [10.2, SHAFT], a + WIDE + 3.2, y, BAR);
    spoke(l, [TONGUE, SHAFT], a - WIDE - 2.0, y, BAR);
    rail(l, TONGUE, [a - WIDE - 2.0, a + WIDE], y, BAR);
    deck(l, PEAL, [0.0, MOUTH[0]], [0.0, 360.0], CROWN);
    deck(l, PEAL, [MOUTH[1], WALL + 0.5], [0.0, 360.0], CROWN);
    // 네모난 널의 안쪽 귀가 비탈 위로 나오지 않게 조금 물린다.
    deck(l, PEAL, MOUTH, [HATCH[1] + 2.0, HATCH[0] + 360.0], CROWN);
    // 아귀의 난간과, 마지막 종이 닿아야 열리는 문. 넷째 종에서 마지막 종을 건너뛰지 못하게 높이 막는다.
    works.bars[BELLS + 1] = spoke(l, MOUTH, LIP, CROWN, 7.0);
    l.blocks[works.bars[BELLS + 1]].center += turn(LIP) * Vec3::Z * EDGE;
    rail(l, MOUTH[1] + 0.2, HATCH, CROWN, 7.0);
    rail(l, MOUTH[0] - 0.2, HATCH, CROWN, 7.0);
    spoke(l, MOUTH, HATCH[0] - 1.0, CROWN, 7.0);
    // 큰 종을 멘 틀의 네 다리
    for post in posts() {
        l.blocks.push(Block { center: post + Vec3::Y * 2.0, half: Vec3::new(0.3, 2.0, 0.3), rot: turn(slope::FACE), look: Look::Unseen });
    }
    l.switch(SwitchKind::Landing, TOLL, spot(PEAL, 0.0, 0.0, CROWN));

    let [west, east] = super::SPANS[PEAL];
    // 넷째 종으로 건너는 데서는 뒤따르는 눈이 마당의 마루를 뚫지 않게 낮춘다.
    let hub = spot(PEAL, 0.0, 0.0, 0.0);
    l.shot(hub + Vec3::new(0.0, 36.5, -12.0), hub + Vec3::new(14.0, CROWN - 0.3, 8.0), View::Chase { way: Way::Stairs(&LINES), shot: Shot { back: 6.0, up: 1.6, ..SHOT } });
    // 마당부터는 바깥이라 화면이 물러선다. 마당의 바닥 밑에서는 종탑의 화면이다.
    l.shot(Vec3::new(west - 6.0, 27.0, -SHAFT), Vec3::new(east + 6.0, CROWN - 1.2, SHAFT).min(spot(PEAL, SHAFT, 0.0, CROWN - 1.2).with_z(SHAFT)), View::Chase { way: Way::Stairs(&LINES), shot: SHOT });
    // 덧문 앞에서는 큰 종의 틀이 눈과 사람 사이에 들지 않게 바짝 선다.
    l.shot(hub + Vec3::new(11.0, CROWN - 1.0, -12.0), hub + Vec3::new(WALL + 1.0, CROWN + 8.0, 8.0), View::Chase { way: Way::Stairs(&LINES), shot: Shot { back: 6.8, up: 4.2, ..slope::SHOT } });
    // 끊긴 데가 없는 너른 굽이에서는 종의 뒤까지 물러나, 쫓는 종과 달리는 사람과 탑을 함께 담는다.
    let (low, high) = slope::bend();
    l.floor_mut().zones.push(Zone { low, high, view: View::Chase { way: Way::Stairs(&LINES), shot: slope::CHASED }, act: Act::Keep });
    stairs(l, PEAL, &LINES, slope::SHOT);
    // 떨어지는 종과 넘어지는 덧문과 그 앞의 사람을 옆에서 함께 본다.
    let beat = View::track([spot(PEAL, 28.0, 83.0, 55.0), spot(PEAL, 25.5, 80.0, 53.0)], [spot(PEAL, 14.5, 4.0, 46.0), spot(PEAL, 15.0, 6.0, 45.0)]);
    l.beat(TOLL, slope::FALL - 20, beat);
    let floor = l.floor_mut();
    // 내리막의 것은 `slope::level`이 채운다.
    floor.belfry.peal = works;
    // 하늘에 걸린 큰 종과 멍에에서, 통을 따라 다리에 선 사람의 등 뒤로 내려온다.
    let wake = camps()[0] + Vec3::Y * RADIUS;
    let play = View::Chase { way: Way::Stairs(&LINES), shot: SHOT };
    let play = play.pose(wake, play.dir(wake));
    floor.reveals.push((PEAL, View::Rail { run: [Vec3::ZERO; 2], eye: [spot(PEAL, 13.0, 71.0, 41.4), play.eye], look: [spot(PEAL, 4.0, 10.0, CROWN + 6.0), play.target], lens: play.lens }));
    bars(l);
}

/// 큰 종을 멘 틀의 네 발.
pub fn posts() -> [Vec3; 4] {
    [[-1.0, -1.0], [-1.0, 1.0], [1.0, -1.0], [1.0, 1.0]].map(|[x, z]| spot(PEAL, 0.0, 0.0, CROWN) + turn(slope::FACE) * Vec3::new(x * 1.5, 0.0, z * 4.9))
}

/// 가로대를 안장에 붙여 옮긴다. 건너갈 때가 되면 치운다.
fn bars(l: &mut Level) {
    let works = l.floor_mut().belfry.peal.clone();
    for k in 0..BELLS {
        let open = if ready(k, works.swing) { 100.0 } else { 0.0 };
        l.blocks[works.bars[k]].center = seat(k, works.swing) + turn(angle(k)) * Vec3::new(0.0, BAR / 2.0 - open, -SADDLE[1] - 0.06);
    }
    for (gate, y, open) in [(BELLS, 28.0, docked(works.swing)), (BELLS + 1, CROWN, ready(BELLS - 1, works.swing))] {
        l.blocks[works.bars[gate]].center.y = y + 3.5 - if open { 100.0 } else { 0.0 };
    }
}

/// `i`가 탄 종. 그 위에서 뛰는 동안에도 탄 것이다.
pub fn aboard(w: &World, i: usize) -> Option<usize> {
    let p = w.players[i].as_ref().filter(|p| p.active())?.pos;
    let swing = w.level.floor.as_ref()?.belfry.peal.swing;
    (0..BELLS).find(|&k| {
        let off = turn(-angle(k)) * (p - seat(k, swing));
        off.x.abs() < SADDLE[0] + 0.2 && off.z.abs() < SADDLE[1] + 0.2 && (0.0..3.4).contains(&off.y)
    })
}

/// 태엽이 듣는 데: 종탑과 마당이다.
fn area() -> [Vec3; 2] {
    let half = Vec3::new(WALL, 0.0, WALL);
    [spot(PEAL, 0.0, 0.0, 26.0) - half, spot(PEAL, 0.0, 0.0, 70.0) + half]
}

/// 덧문 앞에 선 사람인지.
fn before(p: &crate::Player) -> bool {
    let [r, a] = polar(PEAL, p.pos);
    p.active() && p.stood > CROWN - 0.2 && r > 11.5 && r < WALL + 2.0 && between(a, SHUTTER) < 34.0
}

pub(crate) fn step(w: &mut World) {
    if w.room() != Some(PEAL) {
        return;
    }
    let (hands, alone) = (arbor::hands(w, area()), arbor::alone(w, area()));
    let tolled = w.level.group_on(TOLL, w.tick);
    let all = !tolled && w.players.iter().flatten().all(before);
    let works = &mut w.level.floor_mut().belfry.peal;
    let turned = works.arbor.read(hands, alone.then_some(Lone { slack: -BACK, cock: all }), SWING);
    let (sets, was, keys, drawn) = (works.sets, works.swing, works.arbor.keys, works.drawn);
    let goal = if let Turn::By(by) = turned { (was + by).clamp(0.0, 1.0) } else { was };
    works.drawn = if all && keys == [true; 2] { (drawn + 1).min(DRAWN) } else { 0 };
    let now_drawn = works.drawn;
    // 한 축에 걸려 있어 하나가 걸리면 모두 멎는다.
    let done = sets.iter().take_while(|&&n| w.turn(n, goal)).count();
    let now = if done == BELLS { goal } else { was };
    if done < BELLS {
        sets[..done].iter().for_each(|&n| _ = w.turn(n, was));
    }
    let works = &mut w.level.floor_mut().belfry.peal;
    (works.swing, works.was) = (now, was);
    bars(&mut w.level);
    let hub = spot(PEAL, 0.0, 0.0, w.players.iter().flatten().map(|p| p.pos.y).fold(28.0, f32::max).min(CROWN));
    if now != was {
        if w.tick.is_multiple_of(10) {
            w.notify(Event::Cue(CLACK), hub);
        }
        if now == 0.0 || now == 1.0 {
            w.notify(Event::Cue(STOP), hub);
        }
    }
    let top = spot(PEAL, 0.0, 0.0, CROWN + 9.8);
    if now_drawn > drawn && (now_drawn % 30 == 1 || now_drawn == DRAWN) {
        w.notify(Event::Cue(CREAK), top);
    }
    if drawn == DRAWN && now_drawn == 0 && all {
        w.level.switches.iter_mut().filter(|s| s.group == TOLL).for_each(|s| s.on_until = u32::MAX);
        w.level.floor_mut().belfry.peal.great = Great::Falling(0);
        w.notify(Event::Cue(SNAP), top);
        w.show_off(TOLL);
    }
    // 안장을 놓친 사람은 다리까지 내려가지 않고 타고 있던 종으로 돌아온다.
    for i in 0..2 {
        let on = aboard(w, i);
        let works = &mut w.level.floor_mut().belfry.peal;
        let Some(p) = &mut w.players[i] else { continue };
        if p.active() && p.ground.is_some() {
            works.seats[i] = on;
        }
        if let Some(k) = works.seats[i] {
            p.safe = seat(k, now) + turn(angle(k)) * Vec3::new(0.0, RADIUS, if i == 0 { 0.7 } else { -0.7 });
        }
    }
    let keys = [0, 1].map(|i| calls(w, i));
    w.level.floor_mut().belfry.keys = keys;
}

/// 알림: 사슬이 감김, 멈춤쇠가 걸림, 멍에가 휨. 뒤의 다섯은 `slope`에 있다.
pub const CLACK: u8 = 32;
pub const STOP: u8 = 33;
pub const CREAK: u8 = 34;

/// 아직 마당에 못 오른 사람 가운데 가장 낮은 이가 바라는 축의 끝. 모두 올랐으면 없다.
fn wish(w: &World) -> Option<f32> {
    let low = w.players.iter().enumerate().filter_map(|(i, p)| Some((p.as_ref()?, i))).filter(|(p, _)| p.stood < CROWN - 0.2 && slope::outside(p.pos).is_none());
    let on = |i: usize| aboard(w, i).or(w.level.floor.as_ref()?.belfry.peal.seats[i]);
    // 다리에 남은 사람이 첫 종에 탄 사람보다 먼저다.
    let (_, i) = low.min_by(|a, b| (on(a.1), a.0.stood).partial_cmp(&(on(b.1), b.0.stood)).expect("수다"))?;
    Some(match on(i) {
        Some(k) if k % 2 == 0 => 0.0,
        _ => 1.0,
    })
}

/// `i`가 지금 태엽을 쥐어야 하는지. 화면에 버튼이 뜨고 봇이 누른다.
fn calls(w: &World, i: usize) -> bool {
    let (Some(p), Some(floor)) = (&w.players[i], &w.level.floor) else { return false };
    let works = &floor.belfry.peal;
    if !p.active() || slope::outside(p.pos).is_some() {
        return false;
    }
    if !w.level.group_on(TOLL, w.tick) && w.players.iter().flatten().all(before) {
        return works.drawn < DRAWN;
    }
    // 혼자면 쥐어 감고 놓아 푼다. 둘이면 1P가 감고 2P가 푼다.
    wish(w).is_some_and(|to| if arbor::alone(w, area()) { to == 1.0 } else if i == 0 { to == 1.0 && works.swing < 1.0 } else { to == 0.0 && works.swing > 0.0 })
}

pub(crate) fn bot(w: &World, i: usize) -> Option<Input> {
    let p = w.players[i].as_ref()?;
    if slope::outside(p.pos).is_some() {
        return None;
    }
    let floor = w.level.floor.as_ref()?;
    let works = &floor.belfry.peal;
    let (b, swing) = (Bot::new(w, i, p), works.swing);
    let spell = calls(w, i);
    let go = |goal: Vec3, jump: bool| Some(Input { jump, spell, ..b.walk(goal) });
    let [r, a] = polar(PEAL, p.pos);
    if p.stood > CROWN - 0.2 && p.ground.is_some() || p.pos.y > CROWN + 0.2 && between(a, 90.0) > 16.0 {
        if r > 12.8 && between(a, SHUTTER) < 24.0 {
            let open = floor.sets[works.shutter].value >= 1.0;
            let stand = spot(PEAL, 17.0, SHUTTER - b.lane * 5.0, CROWN);
            return (!open).then(|| Input { spell, ..b.walk(stand) });
        }
        // 큰 종의 틀 안쪽으로 든 사람은 아귀를 비켜 도는 길로 먼저 나온다.
        let (_, near) = nearest(&ROUNDS, b.feet());
        let ahead = if near.distance(b.feet()) > 3.0 { near } else { p.pos + Way::Road(&ROAD).dir(b.feet(), p.facing) * 8.0 };
        return Some(Input { spell, ..b.walk(ahead) });
    }
    // 허공에서는 앞의 안장으로 몸을 끌고 간다.
    let round = (a - 180.0).rem_euclid(360.0) + 180.0;
    let place = |k: usize| if k < BELLS { seat(k, swing) } else { spot(PEAL, 9.0, 119.0, CROWN) };
    let side = turn(if let Some(k) = aboard(w, i) { angle(k) } else { 0.0 }) * Vec3::Z * b.lane * -0.5;
    if p.ground.is_none() {
        let k = (0..BELLS).find(|&k| angle(k) > round - 9.0).unwrap_or(BELLS);
        let goal = place(k) + turn(angle(k.min(BELLS - 1))) * Vec3::X * b.lane * 0.6;
        let short = p.vel.y < 0.0 && b.feet().y < goal.y + 1.0 && (goal - p.pos).with_y(0.0).length() > 2.6;
        return go(goal, p.vel.y > 0.0 || short && !p.held.jump);
    }
    match aboard(w, i) {
        Some(k) if ready(k, swing) => {
            let beside = turn(angle((k + 1).min(BELLS - 1))) * Vec3::X * b.lane * 0.6;
            let ahead = -(turn(-angle(k)) * (p.pos - seat(k, swing))).z;
            go(place(k + 1) + beside, ahead > 1.1 && !p.held.jump)
        }
        // 뒤로 물러나 달릴 자리를 남긴다.
        Some(k) => go(seat(k, swing) + turn(angle(k)) * (Vec3::Z * 0.9 + Vec3::X * b.lane * 0.6) + side, false),
        None if docked(swing) && p.stood < 30.0 && between(a, 180.0) < 20.0 && r < 12.0 => go(seat(0, swing), false),
        None => go(spot(PEAL, 8.6 + 0.8 * b.lane, if r > 11.0 { 182.0 } else { 188.0 }, 28.0), false),
    }
}

/// 앞만 누르는 사람이 여기서 장치를 기다리는지. 첫 종 앞의 문, 종 위, 큰 종을 떨어뜨릴 덧문 앞이다.
#[cfg(test)]
pub(crate) fn waits(w: &World, i: usize) -> bool {
    let Some(p) = &w.players[i] else { return false };
    let works = &w.level.floor.as_ref().unwrap().belfry.peal;
    let [r, a] = polar(PEAL, p.pos);
    if slope::outside(p.pos).is_some() {
        return false;
    }
    if p.stood > CROWN - 0.2 {
        return r > 15.0 && before(p) && w.level.floor.as_ref().unwrap().sets[works.shutter].value < 1.0;
    }
    aboard(w, i).is_some() || works.seats[i].is_some() || r < 12.0 && a > 184.0
}

#[cfg(test)]
mod tests {
    use super::super::tests::{ALL, run, wake};
    use super::*;

    const SPELL: Input = Input { spell: true, ..Input::IDLE };

    fn works(w: &World) -> &Works {
        &w.level.floor.as_ref().unwrap().belfry.peal
    }

    /// `k`번 종에 앉아 축이 `swing`에 멎을 때까지 기다린다. 혼자다.
    fn sit(i: usize, k: usize, swing: f32) -> World {
        let mut w = wake(&[i], 7, 0.0);
        let at = seat(k, 0.0) + Vec3::Y * RADIUS;
        w.players[i].as_mut().unwrap().seat(at, Vec3::X);
        assert!(run(&mut w, 200, |_, _| if swing > 0.0 { SPELL } else { Input::IDLE }, |w| works(w).swing == swing));
        w
    }

    /// 오르는 안장에서 뛰어도 안장의 빠르기가 점프에 더해지지 않는다. 더해지면 종을 건너뛴다.
    #[test]
    fn a_rising_saddle_lends_no_speed() {
        // 놓으면 짝수째 종이 두 배로 빨리 오른다.
        let mut w = sit(0, 0, 1.0);
        let top = |w: &mut World, ride: u32| {
            (0..ride).for_each(|_| w.step([Input::IDLE; 2]));
            let from = w.players[0].as_ref().unwrap().pos.y;
            let mut high = 0f32;
            for t in 0..90 {
                let p = w.players[0].as_ref().unwrap();
                if t > 5 && p.ground.is_some() {
                    break;
                }
                // 가장 높이 오르게 꼭대기에서 한 번 더 뛴다.
                let jump = t < 1 || p.vel.y > 1.0 || p.air_jump && !p.held.jump;
                w.step([Input { jump, ..Input::IDLE }, Input::IDLE]);
                high = high.max(w.players[0].as_ref().unwrap().pos.y - from);
            }
            high
        };
        let moving = top(&mut w, 15);
        let still = top(&mut sit(0, 0, 0.0), 10);
        println!("멎은 안장 {still:.2}, 오르는 안장 {moving:.2}");
        assert!(moving < still + 0.15 && moving < 2.0 * PITCH - 0.4, "{moving} {still}");
    }

    /// 어느 때에도 하나 건너 종은 두 번 뛰기보다 높고, 건너갈 때가 되면 옆의 종은 한 걸음 높이다.
    #[test]
    fn no_bell_can_be_skipped() {
        for swing in (0..=20).map(|n| n as f32 / 20.0) {
            for k in 0..BELLS - 2 {
                assert!(seat(k + 2, swing).y - seat(k, swing).y > 6.7);
            }
        }
        for k in 0..BELLS {
            let up = if k % 2 == 0 { 0.0 } else { 1.0 };
            assert!(ready(k, up) && !ready(k, 1.0 - up) && !ready(k, 0.5), "{k}");
            if k + 1 < BELLS {
                let gap = seat(k, up).distance(seat(k + 1, up)) - 2.0 * SADDLE[1];
                assert!((2.0..5.0).contains(&gap), "{k} {gap}");
            }
        }
        // 다리와 마당 사이에 종 말고는 디딜 것이 없다.
        let l = Level::of(crate::castle::Place::Belfry);
        let floor = l.floor.as_ref().unwrap();
        let works = &floor.belfry.peal;
        let moving = [&works.sets.map(|n| floor.sets[n].blocks[0].0)[..], &works.bars].concat();
        for (n, b) in l.blocks.iter().enumerate().filter(|(n, b)| b.solid() && !moving.contains(n) && b.look != Look::Barrier) {
            let top = b.center.y + b.half.y;
            let [r, _] = polar(PEAL, b.center);
            assert!(r > WALL || !(29.5..CROWN - 0.1).contains(&top), "{n} {r} {top}");
        }
    }

    /// 가장 높이 오른 넷째 종에서 두 번 뛰어도 마지막 종을 거치지 않고는 마당에 오르지 못한다.
    #[test]
    fn the_last_bell_cannot_be_leapt() {
        for goal in [[7.0, 112.0], [9.0, 118.0], [12.0, 125.0]] {
            for again in [6.0f32, 3.0, 1.0, 0.0, -2.0, -4.0, -6.0] {
                let mut w = sit(0, 3, 1.0);
                let edge = seat(3, 1.0) + turn(angle(3)) * Vec3::new(0.0, RADIUS, -1.6);
                w.players[0].as_mut().unwrap().seat(edge, Vec3::X);
                let (mut twice, mut turned) = (false, false);
                for t in 0..150 {
                    let p = w.players[0].as_ref().unwrap();
                    turned |= polar(PEAL, p.pos)[1] > 62.0;
                    let to = if turned { spot(PEAL, goal[0], goal[1], CROWN) } else { spot(PEAL, goal[0], 72.0, CROWN) };
                    let jump = t < 1 || p.vel.y > again.max(0.0) || twice && p.vel.y > 0.0 || !twice && t > 3 && p.vel.y < again && !p.held.jump;
                    twice |= t > 3 && p.vel.y < again && jump;
                    let input = Input { jump, spell: true, ..Bot::new(&w, 0, p).walk(to) };
                    w.step([input, Input::IDLE]);
                    let p = w.players[0].as_ref().unwrap();
                    assert!(p.ground.is_none() || p.stood < CROWN - 0.2, "{goal:?} {again} {:?}", polar(PEAL, p.pos));
                }
            }
        }
    }

    /// 버튼은 쥐어서 무엇이 되는 사람에게만 뜬다: 첫 종 앞의 문에서는 1P, 덧문 앞에서는 둘 다다.
    #[test]
    fn the_button_shows_where_it_works() {
        let keys = |w: &World| w.level.floor.as_ref().unwrap().belfry.keys;
        let mut w = wake(&[0, 1], 7, 0.0);
        w.step([Input::IDLE; 2]);
        assert_eq!(keys(&w), [true, false]);
        for (i, a) in [3.0, 12.0].into_iter().enumerate() {
            w.players[i].as_mut().unwrap().seat(spot(PEAL, 17.0, a, CROWN + RADIUS), Vec3::X);
        }
        w.step([Input::IDLE; 2]);
        assert_eq!(keys(&w), [true, true]);
        (0..DRAWN + 2).for_each(|_| w.step([SPELL; 2]));
        assert_eq!(keys(&w), [false, false]);
    }

    /// 다섯 종을 하나도 건너뛰지 않고 차례로 타고, 서서 기다리는 때가 5초를 넘지 않는다.
    #[test]
    fn everyone_rides_all_five() {
        for players in ALL {
            let mut w = wake(players, 7, 0.0);
            let mut rode = [const { vec![] }; 2];
            let (mut still, mut most) = (0, 0);
            while !w.level.group_on(TOLL, w.tick) {
                w.step([w.bot(0), w.bot(1)]);
                for &i in players {
                    if let Some(k) = aboard(&w, i).filter(|k| rode[i].last() != Some(k)) {
                        rode[i].push(k);
                    }
                    assert!(w.players[i].as_ref().unwrap().active(), "{players:?} {rode:?} {}", w.tick);
                }
                still = if works(&w).swing == works(&w).was && w.players.iter().flatten().all(|p| p.speed() < 0.5) { still + 1 } else { 0 };
                most = most.max(still);
                assert!(w.time() < 60 * 60, "{players:?} {rode:?} {:?}", w.players.iter().flatten().map(|p| (polar(PEAL, p.pos), p.pos.y)).collect::<Vec<_>>());
            }
            println!("{players:?} {}틱, 가장 오래 멎은 {most}틱", w.time());
            assert!(most < 300);
            players.iter().for_each(|&i| assert_eq!(rode[i], [0, 1, 2, 3, 4], "{players:?}"));
        }
    }

    /// 안장에서 걸어 내린 사람은 타고 있던 종으로 돌아온다. 가로대가 앞을 막는 동안에는 앞으로 걸어도 떨어지지 않는다.
    #[test]
    fn whoever_steps_off_comes_back() {
        for k in 0..BELLS {
            let mut w = sit(0, k, 0.0);
            let ahead = turn(angle(k)) * Vec3::NEG_Z;
            let toward = |w: &World, way: Vec3| { let p = w.players[0].as_ref().unwrap().pos; Bot::new(w, 0, w.players[0].as_ref().unwrap()).walk(p + way * 5.0) };
            if !ready(k, 0.0) {
                (0..60).for_each(|_| { let input = toward(&w, ahead); w.step([input, Input::IDLE]) });
                assert_eq!(aboard(&w, 0), Some(k));
            }
            let mut low = f32::MAX;
            for t in 0..400 {
                let input = if t < 50 { toward(&w, turn(angle(k)) * Vec3::X) } else { Input::IDLE };
                w.step([input, Input::IDLE]);
                low = low.min(w.players[0].as_ref().unwrap().pos.y);
            }
            assert!(aboard(&w, 0) == Some(k) && w.falls == 0, "{k} {low}");
        }
    }

    /// 모두 덧문 앞에 서서 끝까지 당겼다 놓아야 멍에가 부러진다.
    #[test]
    fn the_yoke_breaks_only_when_all_pull() {
        for (b, held, breaks) in [([17.0, 14.0, CROWN], DRAWN + 5, true), ([17.0, 14.0, CROWN], DRAWN - 5, false), ([11.0, 200.0, CROWN], DRAWN + 5, false), ([14.0, 180.0, 28.0], DRAWN + 5, false)] {
            let mut w = wake(&[0, 1], 8, 0.0);
            for (i, [r, a, y]) in [[17.0, 6.0, CROWN], b].into_iter().enumerate() {
                w.players[i].as_mut().unwrap().seat(spot(PEAL, r, a, y + RADIUS), Vec3::X);
            }
            (0..5).for_each(|_| w.step([Input::IDLE; 2]));
            (0..held).for_each(|_| w.step([SPELL; 2]));
            (0..5).for_each(|_| w.step([Input::IDLE; 2]));
            assert_eq!(matches!(works(&w).great, Great::Falling(_)), breaks, "{b:?} {held}");
            assert_eq!(w.level.group_on(TOLL, w.tick), breaks);
        }
    }

    /// 큰 종이 떨어진 뒤에 탑에 남거나 다시 이어도 종을 타고 올라와 문에 이른다.
    #[test]
    fn the_tower_still_climbs_after_the_toll() {
        for players in ALL {
            let mut w = wake(players, 7, 0.0);
            w.level.switches.iter_mut().filter(|s| s.group == TOLL).for_each(|s| s.on_until = u32::MAX);
            assert!(run(&mut w, 60 * 90, |w, i| w.bot(i), |w| w.room() != Some(PEAL)), "{players:?} {:?}", w.players.iter().flatten().map(|p| (polar(PEAL, p.pos), p.pos.y)).collect::<Vec<_>>());
        }
    }
}
