//! 추의 방: 계단 탑과 추가 쓰는 골을 지나, 큰 시계추를 번갈아 밀어 타고 건너 징을 치고, 굽은 회랑으로 나간다.
//!
//! 1P의 태엽은 추가 동쪽으로 가는 동안, 2P의 태엽은 서쪽으로 가는 동안 밀어 준다. 거꾸로 밀면 잦아든다. 크게 흔들리면 발판이 양쪽 뭍에 닿는다.
//! 모두 건넌 다음 둘을 함께 조이면 추가 서쪽 끝까지 당겨지고, 놓으면 날아와 징을 친다. 끝의 문은 징만이 연다.

use glam::{Vec2, Vec3};

use super::arbor::{self, Arbor, COCKED, Turn};
use super::halls::{PENDULUM, SPANS, at, blade, camps, chaser, coins, deck, east, entry, fruits, hook, ramp, spiky, wall, zone};
use crate::camera::{CLIMB, FOLLOW, Shot, View, Way};
use crate::castle::{Arm, HEDGE};
use crate::level::{Lesson, Level, Look, Sign, SwitchKind};
use crate::rpg::{Event, FAN, HOPPER, Ware};
use crate::World;

/// 큰 시계추가 건너는 틈의 서쪽과 동쪽 끝, 그 방의 끝, 방의 깊이.
pub const GAP: [f32; 2] = [97.0, 131.0];
pub const GREAT: [f32; 2] = [89.0, 139.0];
pub const VAST: [f32; 2] = [-17.0, 7.0];
/// 좁은 길과 굽은 회랑의 깊이. 회랑의 남쪽은 `halls::ARCS`가 두른다.
const OLD: [f32; 2] = [-7.0, 7.0];
pub const SOUTH: f32 = 13.2;
/// 추에 매단 발판의 반지름과 팔의 길이, 한 번 오가는 틱.
pub const CAR_HALF: f32 = 3.4;
pub const ARM: f32 = 30.0;
const PERIOD: u32 = 480;
/// 멎다시피 흔들릴 때의 폭과, 제 방향에 맞추어 이만큼 밀면 끝까지 커지는 틱과, 아무도 밀지 않을 때 다 잦아드는 틱.
const REST: f32 = 0.3;
pub const PUMP: u32 = 540;
const FADE: u32 = 1200;
/// 징에 닿을 만큼 커진 폭.
pub const WIDE: f32 = 0.7;
/// 당겨지는 데와 날아와 치는 데 걸리는 틱.
const DRAW: f32 = 38.0;
pub const SLAM: u32 = 28;
/// 끝의 문이 선 자리와, 추가 치는 징의 가운데.
pub const GATE: f32 = 139.5;
pub const GONG: Vec3 = Vec3::new(130.5, -3.2, 0.0);
/// 추가 쓰는 골의 바닥. 이웃한 점 사이가 비탈이나 평지다.
pub const TROUGH: [(f32, f32); 4] = [(23.5, 12.0), (33.5, 6.6), (38.0, 6.6), (48.0, 12.0)];
/// 회랑 가운데의 높은 단.
pub const DAIS: [(f32, f32); 4] = [(153.0, 0.0), (159.0, 2.4), (177.0, 2.4), (183.0, 0.0)];
/// 징이 켜는 스위치.
pub const TOCK: usize = 17;

/// 추의 방의 기억. 발판의 자리는 `Floor::movers`에 있다.
#[derive(Clone, Default, Debug)]
pub struct Sway {
    pub arbor: Arbor,
    /// 발판의 차례.
    pub car: usize,
    /// 오가는 차례. 0이면 서쪽 끝, 0.5면 동쪽 끝이고 1에서 0으로 돌아온다.
    pub beat: f32,
    /// 밀어 키운 폭. 0에서 1이다.
    pub power: f32,
    /// 이번 틱에 민 사람과, 제 방향에 맞았는지.
    pub push: Option<(usize, bool)>,
    /// 큰 방에 한 사람뿐이라 짝의 태엽을 걸 수 있다.
    pub alone: bool,
    /// 놓인 추가 징으로 날아오는 틱.
    pub slam: Option<u32>,
    /// 마지막으로 놓은 틱.
    pub struck: u32,
}

/// 폭이 `power`일 때 팔이 기우는 각도. 다 커지면 끝이 양쪽 바닥에 닿을 듯하고 윗면이 바닥과 나란하다.
fn lean(power: f32) -> f32 {
    (((GAP[1] - GAP[0]) / 2.0 - CAR_HALF - 0.4) / ARM).asin() * (REST + (1.0 - REST) * power)
}

pub(super) fn build(l: &mut Level) {
    let v = |x, y, z| at(PENDULUM, x, y, z);
    let west = SPANS[PENDULUM][0];
    let wide = Vec2::splat;
    l.ground([west, west + 69.0], OLD);
    l.ground([west + GREAT[0], west + GAP[0]], VAST);
    // 문 밑에 바닥의 이음매가 오지 않게 한 장으로 잇고, 북쪽과 남쪽을 따로 붙인다.
    l.ground([west + GAP[1], west + 198.0], OLD);
    l.ground([west + GAP[1], west + GREAT[1]], [VAST[0], OLD[0]]);
    l.ground([west + 140.5, west + 198.0], [OLD[1], SOUTH]);
    shell(l);
    // 뭍의 밑으로 날아 들어가지 못하게 틈과 구덩이의 옆을 깊이 막는다.
    for (x, deep) in [(67.0, OLD), (GREAT[0], OLD), (GAP[0] - 2.0, VAST), (GAP[1], VAST)] {
        l.wall(v(x, -22.0, deep[0]), v(x + 2.0, -1.9, deep[1]), Look::Unseen);
    }
    for z in [VAST[0] - 1.0, VAST[1]] {
        l.wall(v(GAP[0], -22.0, z), v(GAP[1], -1.9, z + 1.0), Look::Unseen);
    }

    // 시계추 탑: 승강기, 쉼터, 톱니가 지키는 비스듬한 승강기
    l.mover(v(10.0, 0.3, 1.0), v(10.0, 7.1, 1.0), wide(3.6), 7.0, 0.0);
    l.wall(v(12.0, 6.3, -5.0), v(15.2, 7.0, 3.0), Look::Prop);
    l.mover(v(17.4, 6.4, 3.4), v(17.4, 12.1, -2.6), wide(3.6), 7.0, 0.5);
    // 추가 오래 쓸어 움푹 파인 골. 내려가며 하나, 바닥에서 하나, 오르며 하나를 지난다.
    wall(l, PENDULUM, [20.0, TROUGH[0].0], [0.0, 12.0], OLD);
    wall(l, PENDULUM, [TROUGH[0].0, 47.0], [0.0, 5.0], OLD);
    for leg in TROUGH.windows(2).chain(DAIS.windows(2)) {
        let [a, b] = [leg[0], leg[1]].map(|(x, y)| v(x, y, 0.0));
        ramp(l, a, b, OLD[1]);
    }
    deck(l, PENDULUM, [58.0, 65.0], 12.0, OLD);
    // 고리를 타고 넘거나, 빠른 발판과 큰 톱니 사이를 뛰어 건너는 구덩이
    for (x, z) in [(72.0, 3.8), (79.0, -3.8), (86.0, 3.8)] {
        l.mover(v(x, 0.2, z), v(x, 0.2, -z), wide(3.6), 4.5, 0.0);
    }
    hook(l, v(75.0, 6.5, 0.0));
    hook(l, v(84.0, 6.5, 0.0));
    let swing = |x: f32, seconds, phase| {
        let y = TROUGH.windows(2).find(|w| x <= w[1].0).map_or(12.0, |w| w[0].1 + (w[1].1 - w[0].1) * (x - w[0].0) / (w[1].0 - w[0].0));
        blade(v(x, y + 1.0, -6.0), v(x, y + 1.0, 6.0), seconds, phase, 1.1)
    };
    l.floor_mut().blades.extend([
        blade(v(17.4, 10.6, -5.0), v(17.4, 10.6, 5.0), 3.5, 0.0, 0.8),
        swing(28.5, 3.5, 0.0),
        swing(35.75, 3.1, 0.3),
        swing(43.0, 2.8, 0.6),
        blade(v(71.0, 0.2, 0.0), v(87.0, 0.2, 0.0), 8.0, 0.0, 1.8),
    ]);

    l.net([west + GAP[0], west + GAP[1]], VAST, -7.0);
    l.switch(SwitchKind::Landing, TOCK, v(GONG.x, GONG.y, GONG.z));
    l.shut(west + GATE, TOCK);
    // 조용한 벽: 동전이 벽을 가리킨다.
    l.hidden_shop(v(143.0, 0.0, -5.8), &[(Ware::Basket, 15), (Ware::Cake, 30), (Ware::Weapon(FAN), 6), (Ware::Weapon(HOPPER), 8)]);

    chaser(l, v(64.0, 0.0, 2.0));
    chaser(l, v(162.0, 2.4, 3.0));
    spiky(l, v(187.0, 0.0, 0.0));
    camps(l, PENDULUM, &[(5.0, 0.0, -3.0), (22.0, 12.0, -4.0), (67.0, 0.0, -4.0), (91.5, 0.0, 3.0), (134.5, 0.0, 3.0), (149.0, 0.0, 3.0)]);
    coins(l, PENDULUM, &[
        (13.0, 7.7, -3.0, 1),
        (32.0, 8.3, 0.0, 1),
        (39.0, 8.0, 0.0, 1),
        (53.0, 15.0, 0.0, 1),
        (60.0, 12.7, 0.0, 2),
        (74.0, 8.0, 0.0, 2),
        (83.0, 8.0, 0.0, 2),
        // 추가 오가는 길. 타고 있으면 줍는다.
        (101.4, 0.4, 0.0, 1),
        (106.4, -1.1, 0.0, 1),
        (114.0, -2.0, 0.0, 1),
        (121.6, -1.1, 0.0, 1),
        (126.6, 0.4, 0.0, 1),
        // 줄에서 하나만 벽 쪽으로 어긋나 있다.
        (141.0, 0.7, -2.0, 2),
        (143.0, 0.7, -3.4, 1),
        (144.6, 0.7, -2.0, 3),
        // 굽은 벽을 따라간다.
        (152.0, 0.7, 10.0, 3),
        (165.0, 3.1, 0.0, 4),
        (180.0, 0.7, 10.0, 3),
    ]);
    fruits(l, PENDULUM, &[(13.6, 7.0, -3.5, false), (46.6, 12.0, 5.0, false), (136.0, 0.0, 5.0, true), (170.0, 2.4, -4.5, false), (190.0, 0.0, -5.0, false)]);
    for (lesson, player, x) in [(Lesson::Hook, 0, 75.0), (Lesson::Launch, 1, 75.0)] {
        l.signs.push(Sign { lesson, player, pos: v(x, 7.0, player as f32 * 5.4 - 2.7), across: Vec3::Z });
    }
    // 옆에서 보는 큰 방의 양쪽 뭍. 서쪽에서는 미는 법을, 동쪽에서는 징을 치는 법을 읽는다.
    for (lesson, player, x) in [(Lesson::Turn, 0, 91.5), (Lesson::Turn, 1, 96.3), (Lesson::Strike, 0, 131.8), (Lesson::Strike, 1, 136.6)] {
        l.signs.push(Sign { lesson, player, pos: v(x, 8.4, -7.4), across: Vec3::X });
        if lesson == Lesson::Turn {
            l.signs.push(Sign { lesson: Lesson::Latch, player: 1 - player, pos: v(x, 11.4, -7.4), across: Vec3::X });
        }
    }

    entry(l, PENDULUM, 7.0);
    // 승강기 탑은 올려다보고, 구덩이는 물러나 발판이 다 보이게 한다.
    l.zone(v(-1.0, -20.0, -30.0), v(19.0, 11.0, 30.0), east(Shot { back: 7.5, up: 3.0, aim: 3.0, ..CLIMB }));
    // 골에서는 낮은 눈높이로 바짝 붙어, 골 위로 솟은 추를 올려다본다.
    zone(l, PENDULUM, [21.0, 48.5], east(Shot { back: 6.2, up: 1.9, ahead: 3.0, aim: 2.0, lens: 70.0, solid: false }));
    l.zone(v(65.0, -20.0, -30.0), v(GREAT[0], 60.0, 30.0), east(Shot { up: 7.0, ..FOLLOW }));
    // 큰 방은 옆에서 납작하게 본다. 두 뭍과 추의 온 길이 한 화면에 들어 언제 밀고 언제 탈지 보인다.
    l.both(v(GREAT[0], -20.0, -30.0), v(GATE, 60.0, 30.0), View::fixed(v(114.0, 7.2, 30.0), v(114.0, 4.4, 0.0)));
    // 문을 막 지난 사람은 뒤에서 보면 벽에 가린다.
    zone(l, PENDULUM, [GATE, 147.0], View::follow(Vec3::new(0.26, 0.0, -0.966).normalize()));
    // 회랑에서는 북쪽 벽의 큰 톱니와 남쪽의 굽은 창이 함께 보인다.
    zone(l, PENDULUM, [147.0, 190.0], View::Chase { way: Way::Line(Vec3::new(0.99, 0.0, 0.12).normalize()), shot: Shot { back: 9.5, up: 3.8, ahead: 3.0, aim: 1.8, lens: 64.0, solid: true } });
    zone(l, PENDULUM, [-1.0, 199.0], View::behind(Vec3::X));
    l.lower(v(-0.5, 1.0, 0.0), HEDGE);
    // 추가 징을 치면 동쪽 뭍의 사람 너머로 문이 열리는 것을 비춘다.
    l.beat(TOCK, 90, View::track([v(119.0, 6.0, 10.0), v(123.0, 4.6, 8.0)], [v(135.0, 1.8, 0.0), v(138.0, 2.4, 0.0)]));
    // 방에 들어서면 큰 방의 추가 먼저 보인다. 남쪽 담 밖으로 돌아가, 사람 뒤로 가는 동안 높은 길의 돌을 뚫지 않는다.
    l.floor_mut().reveals.push((PENDULUM, View::track([v(100.0, 9.0, 27.0), v(50.0, 13.0, 20.0)], [v(114.0, 4.0, 0.0), v(104.0, 4.0, 0.0)])));
}

/// 방을 두르는 벽. 굽은 회랑의 남쪽은 `halls::ARCS`에 있다.
fn shell(l: &mut Level) {
    let v = |x, y, z| at(PENDULUM, x, y, z);
    let mut stand = |low: Vec3, high: Vec3| {
        l.wall(low, high, if high.y > HEDGE { Look::Prop } else { Look::Hedge });
        l.wall(low.with_y(high.y), high.with_y(60.0), Look::Unseen);
    };
    for (from, to, north, high) in [(-1.0, GREAT[0], OLD[0], 22.0), (GREAT[0], GREAT[1], VAST[0], 34.0), (GREAT[1], 199.0, OLD[0], 22.0)] {
        stand(v(from, -2.0, north - 1.0), v(to, high, north));
    }
    stand(v(-1.0, -2.0, OLD[1]), v(GREAT[0], HEDGE, OLD[1] + 1.0));
    stand(v(-1.0, -2.0, OLD[0]), v(0.0, 22.0, OLD[1]));
    stand(v(198.0, -2.0, OLD[0]), v(199.0, 22.0, SOUTH));
    // 큰 방의 어깨와, 문이 난 동쪽 벽
    for x in [GREAT[0] - 1.0, GREAT[1]] {
        stand(v(x, -2.0, VAST[0]), v(x + 1.0, 34.0, OLD[0]));
    }
    for (from, to, low) in [(OLD[0], -2.0, 0.0), (2.0, OLD[1], 0.0), (-2.0, 2.0, 4.5)] {
        stand(v(GREAT[1], low, from), v(GREAT[1] + 1.0, 16.0, to));
    }
    l.wall(v(GREAT[1], 0.0, OLD[1] + 1.0), v(140.5, 60.0, SOUTH), Look::Unseen);
    // 큰 방은 남쪽에서 보므로 앞을 가리는 담을 그리지 않는다.
    l.wall(v(GREAT[0], -2.0, OLD[1]), v(GREAT[1] + 1.0, 60.0, OLD[1] + 1.0), Look::Unseen);
}

/// 큰 추에 매단 발판. 자동 입력이 순서로 찾으므로 다른 방의 발판 뒤에 놓는다.
pub(super) fn car(l: &mut Level) {
    let rise = ARM * lean(1.0).cos();
    let foot = at(PENDULUM, (GAP[0] + GAP[1]) / 2.0, rise - ARM, 0.0);
    l.mover(foot, foot, Vec2::splat(CAR_HALF * 2.0), PERIOD as f32 / 60.0, 0.0);
    // 승강기 대신 `game`의 추가 그 자리를 그린다.
    l.blocks.last_mut().expect("방금 넣었다").look = Look::Stage;
    let floor = l.floor_mut();
    floor.clock.sway.car = floor.movers.len() - 1;
    let m = floor.movers.last_mut().expect("방금 넣었다");
    m.arm = Some(Arm { pivot: m.from + Vec3::Y * ARM, long: ARM, groups: [TOCK; 2], lean: lean(0.0), leans: [lean(0.0); 2] });
}

/// 추가 동쪽으로 가고 있는지.
pub fn eastward(beat: f32) -> bool {
    beat < 0.5
}

/// 놀고 있는 사람이 모두 동쪽 뭍에 섰는지.
pub fn landed(w: &World) -> bool {
    let bank = at(PENDULUM, GAP[1], 0.0, 0.0).x;
    w.players.iter().flatten().all(|p| p.active() && p.pos.x > bank && p.pos.y > -1.0)
}

/// 추에 매단 발판에 누가 타고 있는지.
pub fn ridden(w: &World) -> bool {
    let Some(floor) = &w.level.floor else { return false };
    let deck = &w.level.blocks[floor.movers[floor.clock.sway.car].block];
    w.players.iter().flatten().any(|p| p.active() && deck.holds(p.pos))
}

pub(super) fn step(w: &mut World) {
    let v = |x, y, z| at(PENDULUM, x, y, z);
    let hands = arbor::hands(w, [v(GREAT[0], -8.0, VAST[0] - 1.0), v(GREAT[1] + 1.0, 60.0, VAST[1] + 1.0)]);
    let here = w.players.iter().flatten().any(|p| w.level.floor.as_ref().is_some_and(|f| f.room(p.pos) == PENDULUM));
    if !here {
        return;
    }
    let (all, rides, done, tick) = (landed(w), ridden(w), w.level.group_on(TOCK, w.tick), w.tick);
    let alone = hands.iter().flatten().count() < 2;
    let frost = w.level.floor.as_ref().map(|f| f.movers[f.clock.sway.car].frost).expect("이 방에 있다");
    let sway = &mut w.level.floor_mut().clock.sway;
    let taut = sway.arbor.taut;
    let turn = sway.arbor.read(hands, alone, PUMP);
    let was = sway.beat;
    let drawn = sway.arbor.taut > 0 && all && !done && sway.power >= WIDE;
    (sway.alone, sway.push) = (alone, None);
    let mut cues = vec![];
    if sway.arbor.taut == COCKED && taut < COCKED {
        cues.push(1);
    }
    match turn {
        Turn::By(by) if !done => {
            let i = usize::from(by < 0.0);
            let right = eastward(was) == (i == 0);
            sway.push = Some((i, right));
            // 타고 있는 사람 밑에서 줄지는 않는다.
            sway.power += if right { 1.0 / PUMP as f32 } else if rides { 0.0 } else { -1.0 / PUMP as f32 };
            if tick.is_multiple_of(if right { 12 } else { 30 }) {
                cues.push(if right { 0 } else { 6 });
            }
        }
        Turn::Strike if all && !done && sway.power >= WIDE => (sway.slam, sway.struck) = (Some(0), tick),
        Turn::Strike => cues.push(3),
        _ if !rides && !frost.holds(tick) && sway.arbor.taut == 0 && sway.slam.is_none() => sway.power -= 1.0 / FADE as f32,
        _ => {}
    }
    sway.power = if done { 1.0 } else { sway.power.clamp(0.0, 1.0) };
    sway.beat = match sway.slam {
        // 당겨진 데서 떨어지며 빨라진다.
        Some(n) => 0.5 * ((n + 1) as f32 / SLAM as f32).powi(2),
        // 가까운 쪽으로 되돌아 서쪽 끝까지 당겨진다.
        None if drawn => if was < 0.5 { (was - 0.5 / DRAW).max(0.0) } else if was + 0.5 / DRAW >= 1.0 { 0.0 } else { was + 0.5 / DRAW },
        // 붙들거나 얼리면 그 자리에 멎는다.
        None if sway.arbor.taut > 0 || frost.holds(tick) => was,
        None => (was + 1.0 / PERIOD as f32).fract(),
    };
    if drawn {
        sway.power = 1.0;
    }
    // 끝에 이를 때마다 걸어 둔 짝의 태엽이 튕겨 풀린다. 그래서 혼자서도 박자를 맞춘다.
    if eastward(was) != eastward(sway.beat) && sway.slam.is_none() && !drawn {
        sway.arbor.latch = None;
        cues.push(2);
    }
    let rung = sway.slam.is_some_and(|n| n + 1 >= SLAM);
    sway.slam = sway.slam.filter(|_| !rung).map(|n| n + 1);
    let (car, beat, goal) = (sway.car, sway.beat, lean(sway.power));
    let m = &mut w.level.floor_mut().movers[car];
    m.phase = beat - (frost.clock(tick + 1) % PERIOD) as f32 / PERIOD as f32;
    // 팔은 이 각도로 서서히 다가간다.
    m.arm.iter_mut().for_each(|a| a.leans = [goal; 2]);
    if rung {
        w.level.switches.iter_mut().filter(|s| s.group == TOCK).for_each(|s| s.on_until = u32::MAX);
        w.notify(Event::Cue(4), v(GONG.x, GONG.y, GONG.z));
        cues.push(5);
    }
    let bob = w.level.floor_mut().movers[car].at(tick + 1);
    cues.into_iter().for_each(|n| w.notify(Event::Cue(n), if n == 5 { v(GREAT[1], 8.0, 0.0) } else { bob }));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Input;
    use crate::clock::court::tests::{master, put, solve, wild, world};
    use crate::rpg::Skill;

    const TEAMS: [&[usize]; 3] = [&[0], &[1], &[0, 1]];
    const SPELL: Input = Input { spell: true, ..Input::IDLE };
    const IDLE: [Input; 2] = [Input::IDLE; 2];

    /// 갈고리를 배운 채 추의 방의 `spot`에 선다.
    fn hall(who: &[usize], spots: &[Vec3]) -> World {
        let mut w = world(PENDULUM, who);
        w.party.skills.push(Skill::Hook);
        who.iter().zip(spots).for_each(|(&i, &spot)| put(&mut w, i, spot));
        w
    }

    fn out(w: &World) -> bool {
        w.room() != Some(PENDULUM)
    }

    fn rung(w: &World) -> bool {
        w.level.group_on(TOCK, w.tick)
    }

    fn sway(w: &World) -> &Sway {
        &w.level.floor.as_ref().unwrap().clock.sway
    }

    #[test]
    fn every_team_rides_the_pendulum() {
        for who in TEAMS {
            let mut w = hall(who, &[]);
            let trip = solve(&mut w, |w| w.players.iter().flatten().all(|p| p.pos.x > at(PENDULUM, GREAT[0], 0.0, 0.0).x), None, &format!("{who:?} 큰 방까지"));
            println!("{who:?} 큰 방까지 {:.1}초, 다침 {} 추락 {}", trip.ticks as f32 / 60.0, trip.hits, w.falls);
            assert!(trip.hits == 0 && w.falls == 0, "{who:?} {} {}", trip.hits, w.falls);
            let trip = solve(&mut w, rung, None, &format!("{who:?} 징까지"));
            println!("{who:?} 징까지 {:.1}초, 가장 오래 손 놓은 {:.1}초, 추락 {}", trip.ticks as f32 / 60.0, trip.idle as f32 / 60.0, w.falls);
            assert!(trip.idle < 5 * 60 && w.falls == 0, "{who:?} {} {}", trip.idle, w.falls);
            let trip = solve(&mut w, out, None, &format!("{who:?} 나머지"));
            assert!(trip.idle < 5 * 60 && w.falls == 0 && w.faints == 0, "{who:?} {} {}", trip.idle, w.falls);
        }
    }

    #[test]
    fn leaving_the_pendulum_midway_strands_no_one() {
        let bank = [at(PENDULUM, 91.0, 0.0, 0.0), at(PENDULUM, 93.0, 0.0, 2.0)];
        for (i, gone) in (0..2).flat_map(|i| (30..1800).step_by(60).map(move |t| (i, t))) {
            for back in [gone + 90, gone + 420, u32::MAX] {
                let note = format!("{i} {gone} {back}");
                let trip = solve(&mut hall(&[0, 1], &bank), out, Some((i, gone, back)), &note);
                assert!(trip.idle < 5 * 60, "{note} {}", trip.idle);
            }
        }
    }

    /// 두 뭍과 좁은 길에 어떻게 흩어져 있고 추가 어느 만큼 흔들리고 있어도 모두 건너 문을 연다.
    #[test]
    fn the_pendulum_goes_on_from_anywhere() {
        let spots = [at(PENDULUM, 66.0, 0.0, 0.0), at(PENDULUM, 92.0, 0.0, 0.0), at(PENDULUM, 95.0, 0.0, -13.0), at(PENDULUM, 134.0, 0.0, 0.0), at(PENDULUM, 136.0, 0.0, -13.0)];
        for (n, (a, b)) in spots.iter().flat_map(|a| spots.iter().map(move |b| (*a, *b))).enumerate() {
            for (power, beat) in [(0.0, 0.1), (0.6, 0.6), (1.0, 0.4)] {
                let mut w = hall(&[0, 1], &[a, b + Vec3::Z * 1.6]);
                let sway = &mut w.level.floor_mut().clock.sway;
                (sway.power, sway.beat) = (power, beat);
                let trip = solve(&mut w, out, None, &format!("{n} {power}"));
                assert!(trip.ticks < 70 * 60, "{n} {power} {}", trip.ticks);
            }
        }
    }

    /// 추는 가는 쪽에 맞추어 밀어야만 커지고, 거꾸로 밀면 잦아들고, 다 커지면 발판이 두 뭍에 닿는다.
    #[test]
    fn only_pushes_along_the_swing_widen_it() {
        let far = |w: &mut World, keys: [bool; 2]| {
            let mut span = [f32::MAX, f32::MIN];
            for _ in 0..600 {
                let east = eastward(sway(w).beat);
                // `keys`는 제때 미는 쪽과 거꾸로 미는 쪽이다.
                w.step([0, 1].map(|i| if keys[usize::from(east != (i == 0))] { SPELL } else { Input::IDLE }));
                let car = &w.level.blocks[w.level.floor.as_ref().unwrap().movers[sway(w).car].block];
                let x = car.center.x - SPANS[PENDULUM][0];
                span = [span[0].min(x - CAR_HALF), span[1].max(x + CAR_HALF)];
            }
            span
        };
        let bank = [at(PENDULUM, 91.0, 0.0, 0.0), at(PENDULUM, 93.0, 0.0, 2.0)];
        let mut w = hall(&[0, 1], &bank);
        let still = far(&mut w, [false; 2]);
        assert!(still[0] > GAP[0] + 7.0 && still[1] < GAP[1] - 7.0, "{still:?}");
        far(&mut w, [false, true]);
        assert_eq!(sway(&w).power, 0.0);
        far(&mut w, [true, false]);
        let wide = far(&mut w, [true, false]);
        assert!((GAP[0]..GAP[0] + 1.0).contains(&wide[0]) && (GAP[1] - 1.0..GAP[1]).contains(&wide[1]), "{wide:?}");
        far(&mut w, [false, true]);
        assert!(sway(&w).power < 0.2, "{}", sway(&w).power);
        assert_eq!(w.falls, 0);
    }

    /// 발판을 얼려도 추가 뒤로 가거나 건너뛰지 않고, 녹으면 그 자리에서 이어 간다.
    #[test]
    fn a_frozen_pendulum_waits_and_goes_on() {
        let mut w = hall(&[0], &[at(PENDULUM, 91.0, 0.0, 0.0)]);
        w.level.floor_mut().clock.sway.power = 1.0;
        let spot = |w: &World| w.level.blocks[w.level.floor.as_ref().unwrap().movers[sway(w).car].block].center;
        let mut last = Vec3::INFINITY;
        for t in 0..900 {
            if t == 200 {
                let (now, car) = (w.tick, sway(&w).car);
                w.level.floor_mut().movers[car].frost.freeze(now, 180);
            }
            w.step(IDLE);
            let now = spot(&w);
            assert!(t < 60 || now.distance(last) < 0.3, "{t} {now} {last}");
            assert!(!(204..376).contains(&t) || now.distance(last) < 1e-3, "{t} {now} {last}");
            last = now;
        }
    }

    /// 징은 추가 넓게 흔들리고 모두 동쪽 뭍에 있을 때 둘을 함께 당겼다 놓아야 울린다. 어떤 재주로 먼저 건너가도 같고, 문은 넘지 못한다.
    #[test]
    fn only_the_slam_opens_the_gate() {
        let pull = |w: &mut World| {
            (0..60).for_each(|_| w.step([SPELL; 2]));
            (0..60).for_each(|_| w.step(IDLE));
            rung(w)
        };
        let far = [at(PENDULUM, 134.0, 0.0, 0.0), at(PENDULUM, 136.0, 0.0, 2.0)];
        let mut w = hall(&[0, 1], &far);
        assert!(!pull(&mut w), "아직 작게 흔들린다");
        w.level.floor_mut().clock.sway.power = 1.0;
        put(&mut w, 0, at(PENDULUM, 92.0, 0.0, 0.0));
        assert!(!pull(&mut w), "짝이 서쪽에 있다");
        w.level.floor_mut().clock.sway.power = 1.0;
        put(&mut w, 0, far[0]);
        assert!(pull(&mut w));
        let mut reach = [f32::MIN; 2];
        for (i, seed) in (0..2).flat_map(|i| (1..60u32).map(move |s| (i, s))) {
            let mut w = hall(&[i], &[if seed % 3 == 0 { at(PENDULUM, 94.0, 0.0, 0.0) } else { far[0] }]);
            master(&mut w);
            let mut dice = seed.wrapping_mul(0x9e37_79b9) | 1;
            let mut input = Input::IDLE;
            for t in 0..900 {
                if t % 11 == 0 {
                    input = wild(&mut dice);
                    if dice >> 16 & 3 != 0 { input.stick = crate::castle::walk(&w, i, at(PENDULUM, 150.0, 0.0, (dice >> 20 & 15) as f32 - 7.5)) }
                }
                let mut inputs = IDLE;
                inputs[i] = input;
                w.heroes[i].hp = 100.0;
                w.step(inputs);
                let p = w.players[i].as_ref().unwrap().pos - at(PENDULUM, 0.0, 0.0, 0.0);
                reach = [reach[0].max(p.x), reach[1].max(p.y)];
                assert!(!rung(&w) && p.x < GREAT[1] + 0.2 && p.z < VAST[1] && p.z > VAST[0], "{i} {seed} {t} {p}");
            }
        }
        assert!(reach[0] > GREAT[1] - 1.0 && reach[1] > 9.0, "{reach:?}");
    }

    /// 굽은 벽 안의 회랑에서 마구 뛰어도 방을 벗어나지 못하고, 어디서나 끝의 문까지 걷는다.
    #[test]
    fn the_curved_gallery_holds_everyone() {
        for (i, seed) in (0..2).flat_map(|i| (1..30u32).map(move |s| (i, s))) {
            let mut w = hall(&[i], &[at(PENDULUM, 144.0 + (seed % 7) as f32 * 7.0, 2.6, 0.0)]);
            master(&mut w);
            let mut dice = seed.wrapping_mul(0x9e37_79b9) | 1;
            let mut input = Input::IDLE;
            for t in 0..700 {
                if t % 9 == 0 { input = wild(&mut dice) }
                input.special = false;
                let mut inputs = IDLE;
                inputs[i] = input;
                w.step(inputs);
                let p = w.players[i].as_ref().unwrap().pos - at(PENDULUM, 0.0, 0.0, 0.0);
                assert!((GREAT[1]..198.0).contains(&p.x) && (OLD[0]..12.6).contains(&p.z) && p.y > 0.0, "{i} {seed} {t} {p}");
            }
        }
    }
}
