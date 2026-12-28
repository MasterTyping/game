//! 되풀이되는 일 분: 방금 한 일을 놋쇠 분신이 그대로 되풀이하는 방. 혼자서도 셋이 되고, 둘이면 넷이 된다.
//!
//! 태엽을 쥐면 그때부터 디딘 자리가 적히고, 놓으면 그 끝에 쟁반을 인 분신이 남는다. 제자리에서 쥐었다 놓으면 그대로 선 석상이고, 달리며 적었으면 매 분의 앞 절반은 끝에 서고 뒤 절반은 처음 자리로 돌아간다.
//! 분신은 저울을 누르고, 쟁반은 밟고 설 단이 된다. 저울 하나는 창살문을, 하나는 승강판을 들고, 꼭대기의 제단에 놓인 셋을 함께 누르면 정각이 울려 문이 열린다.
//! 분신은 사람마다 하나뿐이고 언제든 다시 남긴다. 혼자면 마지막에 남긴 둘이 남는다. 어디에 갇히든 제 분신만으로 빠져나온다.

use glam::Vec3;

use super::halls::{BELT, HOUR, NARROW, SPANS, at, camps, chaser, coins, deck, fruits, hammer, wall};
use crate::camera::{SECTION, Shot, View};
use crate::castle::HEDGE;
use crate::level::{Level, Look, SwitchKind};
use crate::rpg::Event;
use crate::turn::Motion;
use crate::{Player, RADIUS, World};

/// 창살문이 선 자리와 그 문이 들리는 높이, 문을 문 벽의 높이.
pub const GATE: f32 = 24.0;
pub const LIFT: f32 = 4.4;
pub const PIER: f32 = 14.0;
/// 구덩이의 두 끝.
pub const PIT: [f32; 2] = [38.5, 43.5];
/// 혼자 뛰어서는 못 오르고 분신을 디디면 오르는 턱. 앞의 x와 윗면이다. 셋째는 승강판만이 닿는 높은 단이다.
pub const STEPS: [(f32, f32); 3] = [(48.0, 7.2), (58.0, 14.4), (89.4, HIGH)];
pub const HIGH: f32 = 26.0;
/// 승강판의 가운데와 폭의 절반.
pub const TRAY: (f32, f32) = (86.6, 2.6);
/// 꼭대기의 제단. 서쪽과 동쪽 끝, 윗면.
pub const ALTAR: ([f32; 2], f32) = ([97.0, 102.0], HIGH + 7.2);
/// 저울 다섯: 창살문의 것, 승강판의 것, 제단의 서쪽과 꼭대기와 동쪽.
pub const PANS: [(f32, f32); 5] = [(14.0, 0.0), (63.0, 14.4), (95.2, HIGH), (99.5, ALTAR.1), (103.8, HIGH)];
pub const PAN: f32 = 1.5;
/// 분신이 인 쟁반의 높이와 폭의 절반.
pub const PLATE: (f32, f32) = (2.2, 1.15);
/// 한 분과, 그 가운데 분신이 끝자리에 서 있는 앞부분.
pub const MINUTE: u32 = 240;
pub const HELD: u32 = 110;
/// 한 번에 적을 수 있는 가장 긴 틱. 다 되면 저절로 놓는다.
pub const LONG: usize = 180;
/// 이보다 덜 움직였으면 제자리에 선 것으로 친다.
const STILL: f32 = 1.2;
/// 분신이 한 틱에 가는 거리.
const PACE: f32 = 0.27;
/// 셋이 함께 눌려 있어야 하는 틱.
pub const TOLLS: u32 = 40;
/// 태엽을 쥐는 소리와 분신이 서는 소리. `Event::Cue`의 차례다.
pub const HOLD: u8 = 16;
pub const CAST: u8 = 17;
/// 사람의 머리에 걸린 승강판이 다시 들리는 높이의 비율과 그대로 머무는 틱. 밑에 든 사람이 걸어 나오기 넉넉하다.
const JOLT: (f32, u32) = (0.3, 90);
/// 비어 있는 분신의 쟁반을 치워 두는 깊이.
const AWAY: f32 = -60.0;

/// 분신 하나. 발의 자리를 틱마다 적은 길과, 지금 그 길의 어디에 있는지.
#[derive(Clone, Debug)]
pub struct Figure {
    pub path: Vec<Vec3>,
    pub at: f32,
    /// 바라보는 쪽. 동쪽이 1이다.
    pub way: f32,
}

impl Figure {
    pub fn spot(&self, at: f32) -> Vec3 {
        let n = (at as usize).min(self.path.len() - 1);
        self.path[n].lerp(self.path[(n + 1).min(self.path.len() - 1)], at - n as f32)
    }

    pub fn first(&self) -> Vec3 {
        self.path[0]
    }

    pub fn last(&self) -> Vec3 {
        self.path[self.path.len() - 1]
    }

    pub fn still(&self) -> bool {
        self.path.len() == 1
    }
}

/// 되풀이되는 방의 기억. 쟁반과 문과 승강판의 자리는 `Floor::sets`에 있다.
#[derive(Clone, Default, Debug)]
pub struct Echo {
    pub figures: [Option<Figure>; 2],
    /// 태엽을 쥐고 있는 동안 적은 발의 자리와, 거기 분신이 설 수 있는지.
    pub notes: [Option<Vec<(Vec3, bool)>>; 2],
    /// 이번 분이 시작한 지 흐른 틱.
    pub minute: u32,
    /// 저울마다 누가 누르고 있는지와, 내려간 만큼.
    pub pressed: [bool; 5],
    pub sunk: [f32; 5],
    /// 제단의 셋이 함께 눌려 있는 틱과, 정각이 울린 틱.
    pub tolls: u32,
    pub struck: u32,
    /// 내려오다 사람의 머리에 걸린 승강판이 비켜 주는 동안 남은 틱.
    jolt: u32,
    /// 두 분신의 쟁반, 창살문, 승강판의 벌.
    pub plates: [usize; 2],
    pub gate: usize,
    pub tray: usize,
    /// 사람마다 태엽을 놓고 있었는지. 막 들어선 사람은 쥐고 있는 것으로 치므로 놓았다 눌러야 듣는다.
    open: [bool; 2],
}

/// 이 방의 자리에서 잰 저울의 윗면 가운데.
pub fn pan(n: usize) -> Vec3 {
    at(BELT, PANS[n].0, PANS[n].1, 0.0)
}

/// `feet`에 선 것이 `n`번 저울을 누르는지.
pub fn weighs(n: usize, feet: Vec3) -> bool {
    let off = feet - pan(n);
    off.x.abs() < PAN && off.y.abs() < 0.35
}

pub(super) fn build(l: &mut Level) {
    let v = |x, y, z| at(BELT, x, y, z);
    let west = SPANS[BELT][0];
    let [north, south] = NARROW;
    for [from, to] in [[0.0, PIT[0]], [PIT[1], 120.0]] {
        l.ground([west + from, west + to], NARROW);
    }
    l.fence(SPANS[BELT], NARROW, [HEDGE, HEDGE, 44.0, HEDGE]);
    let block = |l: &mut Level, x, y| wall(l, BELT, x, y, NARROW);
    // 구덩이의 옆을 깊이 막아 바닥 밑으로 날아들지 못하게 한다.
    for x in [PIT[0] - 1.0, PIT[1]] {
        l.wall(v(x, -22.0, north), v(x + 1.0, -1.9, south), Look::Unseen);
    }
    for z in [north - 1.0, south] {
        l.wall(v(PIT[0], -22.0, z), v(PIT[1], 0.0, z + 1.0), Look::Unseen);
    }
    // 창살문을 문 벽. 보이는 데 위로도 막는다.
    block(l, [GATE - 1.0, GATE + 1.0], [LIFT, PIER]);
    l.wall(v(GATE - 1.0, PIER, north), v(GATE + 1.0, 60.0, south), Look::Unseen);
    let gate = l.wall(v(GATE - 0.35, 0.0, north + 0.02), v(GATE + 0.35, LIFT - 0.02, south - 0.02), Look::Stage);
    let gate = l.turning(&[gate], Motion::Slide(Vec3::Y * LIFT), v(20.0, 0.0, 2.0));
    // 턱마다 앞을 막는 벽과 그 위의 단. 단의 밑은 돌아가는 기계가 보이게 비워 두고 앞뒤를 막지 않는다.
    let mut low = 0.0;
    for ((x, top), end) in STEPS.into_iter().zip([STEPS[1].0, TRAY.0 - TRAY.1, 118.2]) {
        block(l, [x, x + 1.0], [low, top - 0.7]);
        deck(l, BELT, [x, end], top, NARROW);
        low = top;
    }
    let base = STEPS[1].1;
    // 승강판이 내려앉는 우묵한 자리.
    block(l, [TRAY.0 - TRAY.1 - 0.3, STEPS[2].0 + 1.0], [base - 1.5, base - 0.72]);
    let tray = l.wall(v(TRAY.0 - TRAY.1 + 0.05, base - 0.7, north + 0.05), v(TRAY.0 + TRAY.1 - 0.05, base, south - 0.05), Look::Stage);
    let tray = l.turning(&[tray], Motion::Slide(Vec3::Y * (HIGH - base)), v(80.0, base, 2.0));
    block(l, [118.2, 120.0], [0.0, 37.0]);
    block(l, ALTAR.0, [HIGH, ALTAR.1]);
    // 분신이 남을 때까지 쟁반은 바닥 밑에 치워 둔다.
    let plates = [0, 1].map(|n| {
        let top = v(8.0 + 4.0 * n as f32, AWAY, 0.0);
        let block = l.wall(top - Vec3::new(PLATE.1, 0.24, PLATE.1), top + Vec3::new(PLATE.1, 0.0, PLATE.1), Look::Tray);
        l.turning(&[block], Motion::Slide(Vec3::ZERO), v(4.0, 0.0, 2.0))
    });
    let echo = &mut l.floor_mut().clock.echo;
    (echo.plates, echo.gate, echo.tray) = (plates, gate, tray);

    // 돌이 떨어지는 자리. 문 너머에서 하나씩 피하고, 승강판까지 달리는 길에서 다시 만난다.
    for (x, floor, turn) in [(30.0, 0.0, 0.0), (35.0, 0.0, 0.33), (71.5, base, 0.1), (77.0, base, 0.45)] {
        hammer(l, v(x, floor + 10.0, 0.0), floor, turn);
    }
    l.switch(SwitchKind::Landing, HOUR, v(115.0, HIGH + 6.0, -4.0));

    chaser(l, v(33.0, 0.0, 0.0));
    chaser(l, v(74.0, base, 0.0));
    camps(l, BELT, &[(5.0, 0.0, 2.0), (27.0, 0.0, 2.0), (52.0, STEPS[0].1, 2.0), (67.0, base, 2.0), (92.0, HIGH, 2.0), (109.0, HIGH, 2.0)]);
    coins(l, BELT, &[
        (18.0, 0.9, 0.0, 2),
        (39.4, 3.2, 0.0, 3),
        (51.0, 8.1, 0.0, 3),
        (68.0, 15.3, 0.0, 2),
        (80.0, 15.3, 0.0, 2),
        // 승강판이 오르는 길. 타고 있으면 줍는다.
        (TRAY.0, 18.0, 0.0, 1),
        (TRAY.0, 21.0, 0.0, 1),
        (TRAY.0, 24.0, 0.0, 1),
        (106.8, 26.9, 0.0, 3),
    ]);
    fruits(l, BELT, &[(8.0, 0.0, 0.0, false), (45.5, 0.0, 0.0, false), (55.0, STEPS[0].1, 0.0, false), (91.5, HIGH, 0.0, true), (111.0, HIGH, 0.0, false)]);

    // 꼭대기는 제단을 바로 앞에서 보는 멈춘 화면이다. 옆으로 비키면 제단이 한쪽 저울을 가린다. 위아래로 나뉜 납작한 화면에도 바닥과 제단 위가 다 든다. 구역은 6m 벗어날 때까지 이어지므로 승강판의 길에서 위아래를 나눈다.
    let shaft = TRAY.0 - TRAY.1;
    l.both(v(shaft, HIGH - 7.0, -30.0), v(121.0, 60.0, 30.0), View::fixed(v(100.6, HIGH + 7.6, 19.0), v(100.6, HIGH + 5.6, 0.0)));
    let side = View::Side { dir: Vec3::NEG_Z, at: Vec3::ZERO, shot: Shot { back: 14.0, up: 2.2, aim: 2.6, lens: 60.0, ..SECTION } };
    l.both(v(-1.0, -20.0, -30.0), v(45.0, 60.0, 30.0), side);
    l.both(v(45.0, -20.0, -30.0), v(shaft, 60.0, 30.0), side);
    l.both(v(shaft, -20.0, -30.0), v(121.0, HIGH - 7.0, 30.0), side);
    let floor = l.floor_mut();
    floor.stacked.push(BELT);
    // 높은 단에서 내려오며 온 길을 거꾸로 훑어 들어선 사람에게 돌아온다.
    floor.reveals.push((BELT, View::track([v(104.0, 33.0, 27.0), v(26.0, 8.0, 27.0)], [v(101.0, 29.0, 0.0), v(20.0, 5.0, 0.0)])));
    // 종을 친 사람과 열리는 문이 함께 담긴다.
    l.beat(HOUR, 80, View::track([v(103.0, HIGH + 8.4, 18.6), v(105.4, HIGH + 7.4, 17.0)], [v(103.0, HIGH + 6.0, 0.0), v(105.4, HIGH + 5.0, 0.0)]));
}

/// 승강판과 창살문이 지나는 자리에는 분신이 서지 않는다.
fn clear(feet: Vec3) -> bool {
    let x = feet.x - SPANS[BELT][0];
    (x - TRAY.0).abs() > TRAY.1 + 0.6 && (x - GATE).abs() > 1.4
}

pub(super) fn step(w: &mut World) {
    let floor = w.level.floor.as_ref().expect("층이다");
    let spot = |p: &Player| if p.active() { p.pos } else { p.safe };
    if !w.players.iter().flatten().any(|p| floor.room(spot(p)) == BELT) {
        let echo = &w.level.floor_mut().clock.echo;
        if echo.figures.iter().any(Option::is_some) {
            let plates = echo.plates;
            w.level.floor_mut().clock.echo.figures = [None, None];
            plates.into_iter().for_each(|n| { lay(w, n, None); });
        }
        return;
    }
    let mut cues = vec![];
    record(w, &mut cues);
    let echo = &mut w.level.floor_mut().clock.echo;
    echo.minute = (echo.minute + 1) % MINUTE;
    let runs = echo.figures.iter().flatten().any(|f| !f.still());
    if runs && (echo.minute == 0 || echo.minute == HELD) {
        cues.push((0, echo.figures.iter().flatten().find(|f| !f.still()).expect("방금 찾았다").spot(0.0)));
    }
    for n in 0..2 {
        follow(w, n);
    }
    weigh(w, &mut cues);
    cues.into_iter().for_each(|(n, at)| w.notify(Event::Cue(n), at));
}

/// 태엽을 쥔 동안 발의 자리를 적고, 놓으면 분신을 세운다.
fn record(w: &mut World, cues: &mut Vec<(u8, Vec3)>) {
    let solo = w.solo();
    for n in 0..2 {
        let echo = &w.level.floor.as_ref().expect("층이다").clock.echo;
        let on = echo.notes[n].is_some();
        let Some(p) = &w.players[n] else {
            // 나간 사람이 적던 것은 버린다.
            w.level.floor_mut().clock.echo.notes[n] = None;
            continue;
        };
        let feet = p.pos - Vec3::Y * RADIUS;
        let mut keeps = p.held.spell && (on || echo.open[n] && p.morph == 0);
        // 다치거나 문으로 옮겨진 사람이 적던 것은 버린다.
        let leaps = echo.notes[n].as_ref().and_then(|notes| notes.last()).is_some_and(|s| s.0.distance(feet) > 1.5);
        let here = p.active() && !leaps;
        let firm = p.ground.is_some() && clear(feet) && w.level.ground_below(p.pos).is_some_and(|g| matches!(g.look, Look::Floor | Look::Prop));
        keeps &= here && echo.notes[n].as_ref().is_none_or(|notes| notes.len() < LONG);
        let echo = &mut w.level.floor_mut().clock.echo;
        // 혼자면 새로 적을 때 먼저 남긴 것을 짝의 자리로 넘긴다. 쟁반도 함께 넘어가 그 위에 선 사람은 그대로다.
        if solo && keeps && !on && echo.figures[n].is_some() {
            echo.figures.swap(0, 1);
            echo.plates.swap(0, 1);
        }
        let plate = echo.plates[n];
        if keeps {
            echo.notes[n].get_or_insert_default().push((feet, firm));
            if !on {
                echo.figures[n] = None;
                lay(w, plate, None);
                cues.push((HOLD, feet));
            }
        } else if let Some(notes) = echo.notes[n].take() {
            let ends = notes.iter().position(|s| s.1).zip(notes.iter().rposition(|s| s.1)).filter(|_| here);
            let Some((from, to)) = ends else {
                cues.push((3, feet));
                continue;
            };
            let mut path: Vec<_> = notes[from..=to].iter().map(|s| s.0).collect();
            // 서 있던 동안은 건너뛴다.
            path.dedup_by(|b, a| a.distance(*b) < 0.02);
            let last = path[path.len() - 1];
            let way = if last.x < path[0].x { -1.0 } else { 1.0 };
            if path.iter().all(|p| p.distance(last) < STILL) {
                path = vec![last];
            }
            echo.figures[n] = Some(Figure { at: (path.len() - 1) as f32, path, way });
            echo.minute = 0;
            // 승강판의 저울에 눌러앉은 것이 남아 있으면 승강판이 내려오지 않는다. 혼자면 거기 새로 남긴 것이 그 자리를 물려받는다.
            let old = echo.plates[1 - n];
            let rests = |f: &Figure| weighs(1, f.first()) && weighs(1, f.last());
            if solo && weighs(1, last) && echo.figures[1 - n].take_if(|f| rests(f)).is_some() {
                lay(w, old, None);
            }
            lay(w, plate, Some([last; 2]));
            cues.push((CAST, last));
        }
    }
    let open = [0, 1].map(|i| w.players[i].as_ref().is_some_and(|p| !p.held.spell));
    w.level.floor_mut().clock.echo.open = open;
}

/// `n`번 쟁반을 발이 `way`의 처음에서 끝으로 가는 분신 위에 싣는다. 없으면 바닥 밑에 치운다.
fn lay(w: &mut World, n: usize, way: Option<[Vec3; 2]>) -> bool {
    let up = Vec3::Y * (PLATE.0 - 0.12);
    let [from, to] = way.map_or([at(BELT, 8.0, AWAY, 0.0); 2], |way| way.map(|p| p + up));
    let set = &mut w.level.floor_mut().sets[n];
    let block = set.blocks[0].0;
    set.blocks[0].1 = from;
    set.motion = Motion::Slide(to - from);
    (set.value, set.was) = (0.0, 0.0);
    w.level.blocks[block].center = from;
    // 위에 선 사람을 싣고, 누가 낄 자리면 그 틱은 멈춘다.
    from == to || w.turn(n, 1.0)
}

/// 분신이 이번 분의 때에 맞는 자리로 길을 따라 한 걸음 간다.
fn follow(w: &mut World, n: usize) {
    let echo = &w.level.floor.as_ref().expect("층이다").clock.echo;
    let Some(f) = &echo.figures[n] else { return };
    let end = (f.path.len() - 1) as f32;
    // 정각에 끝자리에 닿도록 돌아오는 데 걸리는 만큼 먼저 나선다. 길이 길면 처음 자리까지 못 가고 돌아선다.
    let goal = if echo.minute < HELD || echo.minute as f32 + end - f.at + 2.0 >= MINUTE as f32 { end } else { 0.0 };
    let (now, plate) = (f.at, echo.plates[n]);
    let step = (goal - now).clamp(-1.0, 1.0);
    let far = f.spot(now).distance(f.spot(now + step));
    let next = now + step * (PACE / far.max(PACE));
    let (from, to) = (f.spot(now), f.spot(next));
    if lay(w, plate, Some([from, to])) && next != now {
        let f = w.level.floor_mut().clock.echo.figures[n].as_mut().expect("방금 보았다");
        f.at = next;
        if (to.x - from.x).abs() > 0.02 {
            f.way = (to.x - from.x).signum();
        }
    }
}

/// 저울을 읽고, 저마다에 걸린 것을 움직인다.
fn weigh(w: &mut World, cues: &mut Vec<(u8, Vec3)>) {
    let done = w.level.group_on(HOUR, w.tick);
    let feet: Vec<_> = w.players.iter().flatten().filter(|p| p.active() && p.ground.is_some()).map(|p| p.pos - Vec3::Y * RADIUS).collect();
    let echo = &mut w.level.floor_mut().clock.echo;
    let figures: Vec<_> = echo.figures.iter().flatten().map(|f| f.spot(f.at)).collect();
    for n in 0..5 {
        let on = feet.iter().chain(&figures).any(|p| weighs(n, *p));
        if on != echo.pressed[n] {
            cues.push((if on { 2 } else { 0 }, pan(n)));
        }
        echo.pressed[n] = on;
        echo.sunk[n] += (f32::from(on) - echo.sunk[n]).clamp(-0.08, 0.08);
    }
    let all = echo.pressed[2..].iter().all(|p| *p) && !done;
    echo.tolls = if all { echo.tolls + 1 } else { 0 };
    let (pressed, gate, tray, rings) = (echo.pressed, echo.gate, echo.tray, echo.tolls == TOLLS);
    if echo.tolls == 1 {
        cues.push((1, pan(3)));
    }
    w.turn_to(gate, f32::from(pressed[0]), if pressed[0] { 30 } else { 44 });
    // 밑에 갇힌 사람은 우묵한 자리에서 나오지도, 거기에 분신을 남기지도 못한다. 걸린 승강판이 도로 들려 길을 터 준다.
    let echo = &mut w.level.floor_mut().clock.echo;
    echo.jolt = echo.jolt.saturating_sub(1);
    let goal = if pressed[1] { 1.0 } else if echo.jolt > 0 { JOLT.0 } else { 0.0 };
    let was = w.level.floor_mut().sets[tray].value;
    w.turn_to(tray, goal, 48);
    if goal == 0.0 && was > 0.0 && w.level.floor_mut().sets[tray].value == was {
        w.level.floor_mut().clock.echo.jolt = JOLT.1;
        cues.push((3, at(BELT, TRAY.0, STEPS[1].1 + 1.0, 0.0)));
    }
    if rings {
        let tick = w.tick;
        w.level.floor_mut().clock.echo.struck = tick;
        w.level.switches.iter_mut().filter(|s| s.group == HOUR).for_each(|s| s.on_until = u32::MAX);
        cues.push((5, at(BELT, 112.0, HIGH + 7.0, -4.0)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Input;
    use crate::clock::court::tests::{master as learned, put, solve, wild, world};

    const TEAMS: [&[usize]; 3] = [&[0], &[1], &[0, 1]];
    const SPELL: Input = Input { spell: true, ..Input::IDLE };
    const IDLE: [Input; 2] = [Input::IDLE; 2];

    fn out(w: &World) -> bool {
        w.room() != Some(BELT)
    }

    fn echo(w: &World) -> &Echo {
        &w.level.floor.as_ref().unwrap().clock.echo
    }

    #[test]
    fn every_team_becomes_a_crowd() {
        for who in TEAMS {
            let mut w = world(BELT, who);
            let trip = solve(&mut w, out, None, &format!("{who:?}"));
            println!("{who:?} 되풀이되는 방 {:.1}초, 가장 오래 손 놓은 {:.1}초, 다침 {} 추락 {}", trip.ticks as f32 / 60.0, trip.idle as f32 / 60.0, trip.hits, w.falls);
            assert!(trip.idle < 5 * 60 && trip.hits == 0 && w.falls == 0 && trip.ticks < 80 * 60, "{who:?} {} {} {}", trip.idle, trip.hits, w.falls);
        }
    }
    #[test]
    fn leaving_the_echoes_midway_strands_no_one() {
        for (i, gone) in (0..2).flat_map(|i| (30..1700).step_by(55).map(move |t| (i, t))) {
            for back in [gone + 90, gone + 420, u32::MAX] {
                let note = format!("{i} {gone} {back}");
                let trip = solve(&mut world(BELT, &[0, 1]), out, Some((i, gone, back)), &note);
                assert!(trip.idle < 5 * 60, "{note} {}", trip.idle);
            }
        }
    }

    /// 어디에 흩어져 있어도, 분신이 엉뚱한 데 남아 있어도 다시 이어 간다.
    #[test]
    fn the_echoes_go_on_from_anywhere() {
        let spots = [(4.0, 0.0), (22.0, 0.0), (28.0, 0.0), (46.0, 0.0), (53.0, STEPS[0].1), (62.0, STEPS[1].1), (81.0, STEPS[1].1), (93.0, HIGH), (99.5, ALTAR.1), (107.0, HIGH)].map(|(x, y)| at(BELT, x, y, 1.0));
        for (n, (a, b)) in spots.iter().flat_map(|a| spots.iter().map(move |b| (*a, *b))).enumerate() {
            for who in TEAMS {
                let mut w = world(BELT, who);
                for (i, spot) in who.iter().zip([a, b]) {
                    put(&mut w, *i, spot);
                }
                // 선 자리에 하나 남겨 둔 채로 시작한다.
                (0..2).for_each(|_| w.step(IDLE));
                w.step([SPELL; 2]);
                w.step(IDLE);
                let trip = solve(&mut w, out, None, &format!("{n} {who:?}"));
                assert!(trip.ticks < 80 * 60, "{n} {who:?} {}", trip.ticks);
            }
        }
    }

    /// 제단의 셋 가운데 둘까지는 아무리 눌러도 울리지 않는다.
    #[test]
    fn two_of_the_three_pans_ring_nothing() {
        for skip in 2..6 {
            let mut w = world(BELT, &[0, 1]);
            let spots: Vec<_> = (2..5).filter(|&n| n != skip).map(pan).collect();
            put(&mut w, 0, spots[0]);
            cast(&mut w, Input::IDLE, 5);
            cast(&mut w, SPELL, 3);
            put(&mut w, 0, spots[1]);
            put(&mut w, 1, *spots.get(2).unwrap_or(&at(BELT, 108.0, HIGH, 0.0)));
            cast(&mut w, Input::IDLE, 200);
            assert_eq!(w.level.group_on(HOUR, w.tick), skip == 5, "{skip}");
        }
    }

    /// 재주를 다 배우고 마구 뛰며 아무 데나 분신을 남겨도 방 안에 머물고, 문은 제단의 셋이 함께 눌려야만 열린다.
    #[test]
    fn only_three_pans_together_open_the_door() {
        let mut rung = 0;
        for (who, seed) in TEAMS.into_iter().flat_map(|who| (1..41u32).map(move |s| (who, s))) {
            let mut w = world(BELT, who);
            learned(&mut w);
            w.level.floor_mut().passages.clear();
            let (x, y) = [(6.0, 0.0), (45.0, 0.0), (66.0, STEPS[1].1), (94.0, HIGH), (99.5, ALTAR.1)][seed as usize % 5];
            who.iter().for_each(|&i| put(&mut w, i, at(BELT, x, y, 2.0 * i as f32 - 1.0)));
            let (mut dice, mut inputs, mut held) = (seed.wrapping_mul(0x9e37_79b9) | 1, IDLE, 0);
            for t in 0..1800 {
                if t % 11 == 0 {
                    for &i in who {
                        inputs[i] = wild(&mut dice);
                        (inputs[i].spell, inputs[i].other) = (dice >> 21 & 1 == 0, dice >> 24 & 3 == 0);
                    }
                }
                w.heroes.iter_mut().for_each(|h| h.hp = 100.0);
                w.step(inputs);
                let e = echo(&w);
                held = if e.pressed[2..] == [true; 3] { held + 1 } else { 0 };
                for p in w.players.iter().flatten().filter(|p| p.active()) {
                    let x = p.pos.x - SPANS[BELT][0];
                    assert!((-0.1..120.1).contains(&x) && p.pos.z.abs() < 5.1 && w.room() == Some(BELT), "{who:?} {seed} {t} {x} {}", p.pos);
                }
                if w.level.group_on(HOUR, w.tick) {
                    assert!(held >= TOLLS, "{who:?} {seed} {t} {held}");
                    rung += 1;
                    break;
                }
            }
        }
        println!("마구 눌러 울린 것 {rung}");
    }

    /// 분신 없이는 어떤 재주로도 창살문을 지나거나 높은 단에 오르지 못한다.
    #[test]
    fn no_skill_alone_passes_the_gate_or_the_lift() {
        for (from, wall, seed) in [((18.0, 0.0), GATE, 0.0f32), ((80.0, STEPS[1].1), HIGH, 1.0)].into_iter().flat_map(|(f, wall, up)| (1..41u32).map(move |s| ((f, up), wall, s))) {
            let mut w = world(BELT, &[seed as usize % 2]);
            learned(&mut w);
            let ((spot, up), i) = (from, seed as usize % 2);
            put(&mut w, i, at(BELT, spot.0, spot.1, 0.0));
            let (mut dice, mut inputs) = (seed.wrapping_mul(0x9e37_79b9) | 1, IDLE);
            for t in 0..1500 {
                if t % 9 == 0 { inputs[i] = wild(&mut dice) }
                w.heroes[i].hp = 100.0;
                w.step(inputs);
                // 저울을 밟고 있던 사람이 닫히는 문으로 달려 나가는 것까지는 막지 않는다.
                let (e, p) = (echo(&w), w.players[i].as_ref().unwrap());
                let shut = !e.pressed[if up == 1.0 { 1 } else { 0 }] && w.level.floor.as_ref().unwrap().sets[if up == 1.0 { e.tray } else { e.gate }].value == 0.0;
                let past = if up == 1.0 { p.stood > wall - 0.5 } else { p.pos.x - SPANS[BELT][0] > wall + 1.5 };
                if past {
                    assert!(!shut, "{i} {seed} {t} {}", p.pos);
                    break;
                }
            }
        }
    }

    fn cast(w: &mut World, keys: Input, ticks: usize) {
        (0..ticks).for_each(|_| w.step([keys, Input::IDLE]));
        // 장치는 지난 틱에 쥐던 것을 본다.
        (0..2).for_each(|_| w.step(IDLE));
    }

    /// 제자리에서 누르면 석상, 달리며 쥐면 오가는 분신이 남는다. 혼자면 다시 누를 때 먼저 것이 짝의 자리로 넘어가고, 그 전 것이 사라진다.
    #[test]
    fn a_held_key_becomes_a_double() {
        let mut w = world(BELT, &[0]);
        put(&mut w, 0, pan(0));
        cast(&mut w, Input::IDLE, 5);
        cast(&mut w, SPELL, 3);
        let first = echo(&w).figures[0].clone().expect("분신이 섰다");
        assert!(first.still() && weighs(0, first.last()) && echo(&w).figures[1].is_none());
        put(&mut w, 0, at(BELT, 6.0, 0.0, 2.0));
        cast(&mut w, Input::IDLE, 120);
        assert!(echo(&w).pressed[0] && w.level.floor.as_ref().unwrap().sets[echo(&w).gate].value == 1.0);
        // 달리며 적는다. 적는 동안에도 먼저 것은 짝의 자리에서 저울을 누르고 있다.
        let run = Input { stick: glam::Vec2::X, ..SPELL };
        (0..5).for_each(|_| w.step([run, Input::IDLE]));
        assert!(echo(&w).figures[0].is_none() && echo(&w).figures[1].as_ref().is_some_and(Figure::still) && echo(&w).pressed[0]);
        (0..50).for_each(|_| w.step([run, Input::IDLE]));
        cast(&mut w, Input::IDLE, 0);
        let f = echo(&w).figures[0].clone().expect("분신이 섰다");
        assert!(!f.still() && f.first().distance(f.last()) > 3.0);
        // 한 분 동안 두 끝에 다 가고, 정각에는 늘 끝자리에 있다.
        let (mut near, mut far, mut was) = (f32::MAX, f32::MAX, f.spot(f.at));
        for _ in 0..MINUTE * 3 {
            w.step(IDLE);
            let e = echo(&w);
            let (now, minute) = (e.figures[0].as_ref().unwrap(), e.minute);
            let at = now.spot(now.at);
            assert!(at.distance(was) < 0.3);
            was = at;
            near = near.min(at.distance(f.first()));
            far = far.min(at.distance(f.last()));
            assert!(minute >= HELD || at.distance(f.last()) < 0.1, "{minute} {at}");
        }
        assert!(near < 0.1 && far < 0.1);
        // 짝의 버튼은 혼자여도 듣지 않는다.
        cast(&mut w, Input { other: true, ..Input::IDLE }, 5);
        assert!(echo(&w).notes.iter().all(Option::is_none) && echo(&w).pressed[0]);
        // 셋째를 남기면 가장 먼저 것이 사라진다.
        put(&mut w, 0, at(BELT, 6.0, 0.0, 2.0));
        cast(&mut w, Input::IDLE, 5);
        cast(&mut w, SPELL, 3);
        let e = echo(&w);
        assert!(e.figures[0].as_ref().is_some_and(Figure::still) && e.figures[1].as_ref().is_some_and(|f| !f.still()) && !e.pressed[0]);
        // 나갔다 돌아온 사람이 쥐고 있던 버튼에 제 분신이 사라지지 않는다.
        w.join(1);
        (0..5).for_each(|_| w.step(IDLE));
        w.leave(0);
        (0..5).for_each(|_| w.step(IDLE));
        w.join(0);
        (0..5).for_each(|_| w.step(IDLE));
        assert!(echo(&w).figures.iter().all(Option::is_some));
        // 너무 오래 쥐면 저절로 남고, 쥔 채로는 다시 시작하지 않는다.
        (0..LONG + 40).for_each(|_| w.step([SPELL, Input::IDLE]));
        assert!(echo(&w).notes[0].is_none() && echo(&w).figures[0].is_some());
    }

    /// 혼자면 승강판의 저울에 새로 남긴 것이 거기 눌러앉은 것을 치운다. 석상을 두었다가 달리며 다시 남겨도 승강판이 오르내린다.
    #[test]
    fn one_player_never_locks_the_lift_up() {
        for i in 0..2 {
            let mut w = world(BELT, &[i]);
            w.level.enemies.clear();
            let leave = |w: &mut World, spot: Vec3| {
                put(w, i, spot);
                for (spell, ticks) in [(false, 5), (true, 3), (false, 90)] {
                    let mut inputs = IDLE;
                    inputs[i].spell = spell;
                    (0..ticks).for_each(|_| w.step(inputs));
                }
                echo(w).figures.iter().flatten().filter(|f| weighs(1, f.last())).count()
            };
            assert_eq!(leave(&mut w, pan(1) + Vec3::Z), 1);
            assert_eq!(leave(&mut w, pan(1) - Vec3::Z), 1);
            assert_eq!(leave(&mut w, at(BELT, 74.0, STEPS[1].1, 0.0)), 1);
            assert!(echo(&w).pressed[1]);
            assert_eq!(leave(&mut w, at(BELT, 81.0, STEPS[1].1, 0.0)), 0);
            assert!(!echo(&w).pressed[1]);
            // 석상이거나 저울 안에서만 서성인 것이거나, 다음에 달려와 남긴 것만 남는다.
            for (from, to) in [(63.0, 63.0), (61.7, 64.1)] {
                let mut w = world(BELT, &[i]);
                w.level.enemies.clear();
                let run = |w: &mut World, from: f32, to: f32| {
                    put(w, i, at(BELT, from, STEPS[1].1, 0.0));
                    let mut inputs = IDLE;
                    (0..5).for_each(|_| w.step(inputs));
                    inputs[i].spell = true;
                    (0..3).for_each(|_| w.step(inputs));
                    inputs[i].stick.x = (to - from).signum() * f32::from(from != to);
                    while (to - w.players[i].as_ref().unwrap().pos.x + SPANS[BELT][0]) * inputs[i].stick.x > 0.3 {
                        w.step(inputs);
                    }
                    (0..5).for_each(|_| w.step(IDLE));
                };
                run(&mut w, from, to);
                assert!(echo(&w).figures[i].as_ref().is_some_and(|f| weighs(1, f.first()) && weighs(1, f.last()) && f.still() == (from == to)), "{i} {from} {:?}", echo(&w).figures);
                run(&mut w, 67.0, 63.0);
                let old = echo(&w).plates[1 - i];
                assert!(echo(&w).figures[1 - i].is_none() && w.level.floor_mut().sets[old].blocks[0].1.y < AWAY + PLATE.0);
                put(&mut w, i, at(BELT, 74.0, STEPS[1].1, 0.0));
                let tray = echo(&w).tray;
                let (mut low, mut high) = (1f32, 0f32);
                for _ in 0..MINUTE * 3 {
                    w.step(IDLE);
                    let value = w.level.floor_mut().sets[tray].value;
                    (low, high) = (low.min(value), high.max(value));
                }
                assert!(low < 0.1 && high == 1.0, "{i} {from} {low} {high}");
            }
        }
    }

    /// 오가는 분신의 쟁반은 위에 선 사람을 싣고 간다.
    #[test]
    fn a_double_carries_whoever_stands_on_it() {
        let mut w = world(BELT, &[0, 1]);
        put(&mut w, 0, at(BELT, 5.0, 0.0, 0.0));
        put(&mut w, 1, at(BELT, 3.0, 0.0, 3.0));
        cast(&mut w, Input::IDLE, 5);
        cast(&mut w, Input { stick: glam::Vec2::X, ..SPELL }, 80);
        let f = echo(&w).figures[0].clone().unwrap();
        put(&mut w, 1, f.last() + Vec3::Y * (PLATE.0 + 0.05));
        let mut far = 0f32;
        for _ in 0..MINUTE * 2 {
            w.step(IDLE);
            let e = echo(&w).figures[0].as_ref().unwrap();
            let (p, feet) = (w.players[1].as_ref().unwrap(), e.spot(e.at));
            assert!((p.pos - feet).with_y(0.0).length() < PLATE.1 + RADIUS, "{} {feet}", p.pos);
            far = far.max((p.pos - f.last()).with_y(0.0).length());
        }
        assert!(far > 3.0, "{far}");
    }

    /// 창살문이나 승강판이 지나는 자리에는 분신이 서지 않고, 물방울이 된 사람이 적던 것은 남지 않는다.
    #[test]
    fn a_double_never_stands_where_it_would_jam() {
        let mut w = world(BELT, &[0]);
        for x in [GATE + 1.35, TRAY.0] {
            put(&mut w, 0, at(BELT, x, if x > 50.0 { STEPS[1].1 } else { 0.0 }, 3.0));
            cast(&mut w, Input::IDLE, 5);
            cast(&mut w, SPELL, 3);
            assert!(echo(&w).figures[0].is_none(), "{x}");
        }
        put(&mut w, 0, at(BELT, 8.0, 0.0, 0.0));
        cast(&mut w, Input::IDLE, 5);
        (0..5).for_each(|_| w.step([SPELL, Input::IDLE]));
        put(&mut w, 0, at(BELT, 50.0, STEPS[0].1, 0.0));
        cast(&mut w, SPELL, 1);
        assert!(echo(&w).figures[0].is_none());
    }

    /// 분신으로 올려 둔 승강판 밑에 들어가 제 분신을 거두어도, 승강판이 비켜 주어 곧 걸어 나온다.
    #[test]
    fn the_lift_never_pins_whoever_walks_under() {
        for who in TEAMS {
            let mut w = world(BELT, who);
            w.level.enemies.clear();
            w.level.floor_mut().drops.clear();
            let keys = |input: Input| std::array::from_fn(|i| if who.contains(&i) { input } else { Input::IDLE });
            who.iter().for_each(|&i| put(&mut w, i, pan(1) + Vec3::Z * (i as f32 * 2.0 - 1.0)));
            (0..5).for_each(|_| w.step(IDLE));
            (0..3).for_each(|_| w.step(keys(SPELL)));
            (0..120).for_each(|_| w.step(IDLE));
            assert_eq!(w.level.floor.as_ref().unwrap().sets[echo(&w).tray].value, 1.0);
            who.iter().for_each(|&i| put(&mut w, i, at(BELT, TRAY.0, STEPS[1].1 - 0.72, i as f32 * 2.0 - 1.0)));
            (0..5).for_each(|_| w.step(IDLE));
            (0..3).for_each(|_| w.step(keys(SPELL)));
            (0..60).for_each(|_| w.step(IDLE));
            let mut out = 0;
            while w.players.iter().flatten().any(|p| p.stood < STEPS[1].1 - 0.1 || p.pos.x > at(BELT, TRAY.0 - TRAY.1, 0.0, 0.0).x) {
                out += 1;
                assert!(out < 5 * 60, "{who:?}");
                w.step(keys(Input { stick: glam::Vec2::NEG_X, jump: out % 40 < 20, ..Input::IDLE }));
            }
            assert_eq!(w.faints, 0);
        }
    }

    /// 구덩이에 빠지면 곁의 디딘 자리로 돌아온다.
    #[test]
    fn whoever_falls_comes_back_nearby() {
        for i in 0..2 {
            let mut w = world(BELT, &[i]);
            put(&mut w, i, at(BELT, PIT[0] - 1.5, 0.0, 0.0));
            let mut inputs = IDLE;
            inputs[i].stick = glam::Vec2::X;
            let mut fell = false;
            for _ in 0..400 {
                w.step(inputs);
                let p = w.players[i].as_ref().unwrap();
                if fell || p.pos.y < -2.0 {
                    fell = true;
                    inputs = IDLE;
                }
            }
            let p = w.players[i].as_ref().unwrap();
            assert!(fell && p.active() && (p.pos - at(BELT, PIT[0], 0.0, 0.0)).length() < 8.0, "{}", p.pos);
        }
    }

    /// 꼭대기의 멈춘 화면은 온 화면에서도, 위아래로 나눈 납작한 화면에서도 서 있을 만한 자리를 다 담는다.
    #[test]
    fn the_altar_view_holds_every_stand() {
        let w = world(BELT, &[0]);
        let floor = w.level.floor.as_ref().unwrap();
        let pose = floor.zones.iter().find_map(|z| match z.view { View::Fixed(pose) if floor.room(z.low) == BELT => Some(pose), _ => None }).unwrap();
        for (aspect, narrow) in [(16.0 / 9.0, 1.0), (1280.0 / 357.0, 0.63f32)] {
            for (x, y) in [(86.0, HIGH), (95.2, HIGH), (99.5, ALTAR.1), (103.8, HIGH), (115.5, HIGH), (99.5, ALTAR.1 + 1.0)] {
                for z in [0.0, 2.0] {
                    assert!(crate::camera::report::sees([pose.eye, pose.target], pose.lens * narrow, aspect, at(BELT, x, y + 0.5, z)), "{aspect} {x} {y} {z}");
                }
            }
        }
    }
}
