//! 넷째 방 "일곱 부벽". 둥근 성가대 탑을 공중 부벽 일곱이 두르고, 둘은 부벽의 등을 타고 탑으로 올랐다 바깥 기둥으로 내닫으며 S자로 감아 돈다.
//!
//! 처음부터 보이는 것은 들어온 자리의 머리 위, 지붕의 뜰에 난 불 켜진 문이다. 장치의 규칙은 하나다: 돛이 막으면 바람이 되돌아오고, 비키면 건너간다. 돛은 둘째 방의 바람바퀴가 밧줄로 당긴다.
//! 자리는 탑의 가운데 `AXIS`에서 잰다. 각은 앞의 방들과 같고 길은 각이 커지는 쪽으로 돈다. `n`번째 부벽은 `side(n)`에 선다.

use std::sync::LazyLock;

use glam::{Quat, Vec3};

use super::gutter::dry;
use super::{HALF, SHOT, SPANS, THICK, board, camp, face, lie, loft};
use crate::camera::{Shot, View, Way};
use crate::current::{self, Current};
use crate::level::{Block, Level, Look, Switch, SwitchKind};
use crate::rooms::{Bot, bell, slide};
use crate::rpg::{Event, Skill};
use crate::spell::Spell;
use crate::{Input, Player, RADIUS, World};

pub const AXIS: Vec3 = Vec3::new(354.0, 53.0, 0.0);
/// 탑의 몸과, 그 아래를 두른 낮은 지붕의 반지름. 지붕의 높이와, 지붕을 두른 마루의 가운데의 반지름.
/// 몸은 부벽을 나설 때 등 뒤의 화면이 묻히지 않을 만큼 물러나 있다.
pub const DRUM: f32 = 8.6;
pub const WALL: f32 = 14.0;
pub const ROOF: f32 = 18.0;
pub const RING: f32 = 17.0;
/// 부벽에서 마루로 꺾는 굽이의 반지름.
const BEND: f32 = 5.0;
/// 부벽의 기둥이 내려가는 깊이.
pub const DEEP: f32 = -44.0;
/// 지붕의 뜰의 안쪽과 바깥쪽 끝과 반폭. 문은 안쪽 끝에 있다.
pub const YARD: [f32; 3] = [DRUM, 20.0, 4.0];
/// 낮은 지붕의 처음과 끝의 각(들머리에서 잰다)과 높이. 마루를 따라 단으로 오른다.
pub const ROOFS: [[f32; 3]; 5] = [[-14.0, 49.0, 4.0], [86.0, 112.5, 7.0], [112.5, 139.0, 7.0 + STEP], [176.0, 195.5, 13.4], [208.0, 250.0, 13.4]];
/// 바람길로만 건널 데를 막아선 계단 탑의 각과 반지름과 폭의 절반.
pub const TURRETS: [f32; 2] = [67.5, 157.5];
pub const TURRET: [f32; 2] = [23.0, 2.6];
/// 뜰의 앞을 받친 두 기둥의 반지름과 옆으로 비킨 거리와 폭의 절반. 하나는 첫 굽이가 도는 한가운데에 섰다.
pub const PILLARS: [f32; 3] = [21.4, 4.95, 0.8];
/// 매끈한 턱의 높이.
pub const STEP: f32 = 3.0;

pub const ROLL: usize = 15;
/// 가운데 돛을 당기는 이쪽과 건너편의 바퀴.
pub const TURN: [usize; 2] = [16, 17];
/// 마지막 큰 돛.
pub const GREAT: usize = 18;
/// 바람마다 실려 온 사람이 내리는 자리.
const LANDS: [usize; 3] = [19, 20, 21];
pub(super) const DOOR: usize = 22;
/// 큰 돛의 줄이 풀린 순간을 알리는 번호.
pub const FELL: u8 = 2;

/// 길이 지나는 부벽마다 기둥의 바깥 끝의 반지름.
pub const EDGE: f32 = 35.0;
/// 둘째 부벽은 가운데가 끊겨, 바깥 기둥이 멀리 홀로 섰다.
pub const BROKEN: [f32; 2] = [30.0, 39.5];
pub const STUB: f32 = 47.0;
/// 들어온 문의 반지름. 처음 선 사람의 등 뒤에 화면이 들어갈 만큼 떨어져 있다.
pub const ENTRY: f32 = 56.0;
/// 셋째 굽이의 마루에서 빠진 데의 각.
const HOLE: [f32; 2] = [15.5, 28.0];
/// 이만큼 내려서는 것은 떨어진 것이 아니다.
const DROP: f32 = 4.8;
/// 이보다 끝에 가까이 떨어진 사람은 달려 뛸 만큼 물러나 선다.
const RUN_UP: f32 = 6.0;

/// 들어온 자리가 0번이다. 해를 등지고 들어와 탑의 앞면이 밝다.
pub fn side(n: usize) -> f32 {
    156.0 + 45.0 * n as f32
}

pub fn spot(r: f32, a: f32, y: f32) -> Vec3 {
    super::spot(r, a, y) - super::AXIS + AXIS
}

/// `n`번 부벽에서 바깥을 보는 쪽과, 그 오른쪽.
pub fn ways(n: usize) -> [Vec3; 2] {
    let out = (spot(1.0, side(n), 0.0) - AXIS).with_y(0.0);
    [out, out.cross(Vec3::Y)]
}

/// `n`번 부벽의 가운데에서 바깥을 보고 오른쪽으로 `right`만큼 비킨 자리.
pub fn beside(n: usize, r: f32, right: f32, y: f32) -> Vec3 {
    spot(r, side(n), y) + ways(n)[1] * right
}

/// 곧은 토막을 `count`로 나눈 점들.
fn line(a: f32, [from, to]: [f32; 2], [low, high]: [f32; 2]) -> Vec<Vec3> {
    let count = ((to - from).abs() / 2.6).ceil();
    (0..=count as usize).map(|k| k as f32 / count).map(|t| spot(from + (to - from) * t, a, low + (high - low) * t)).collect()
}

/// 굽이가 부벽의 곧은 길에서 갈라지는 반지름과, 마루에 닿기까지의 각.
fn turn() -> (f32, f32) {
    (((RING + BEND).powi(2) - BEND * BEND).sqrt(), (BEND / (RING + BEND)).asin().to_degrees())
}

/// 부벽 `n`의 곧은 길 끝에서 마루로 드는 굽이. `next`가 -1이면 마루에서 부벽으로 나가는 굽이를 거꾸로 적은 것이다.
fn bend(n: usize, next: f32, y: f32) -> Vec<Vec3> {
    let (r, off) = turn();
    let a = side(n);
    let middle = spot(RING + BEND, a + off * next, y);
    let [from, to] = [spot(r, a, y) - middle, spot(RING, a + off * next, y) - middle];
    let all = from.angle_between(to);
    (0..=6).map(|k| k as f32 / 6.0).map(|t| middle + (from * ((1.0 - t) * all).sin() + to * (t * all).sin()) / all.sin()).collect()
}

/// 마루의 둘레. 각은 `n`번 부벽에서 잰다.
fn ring(n: usize, [from, to]: [f32; 2], y: f32) -> Vec<Vec3> {
    let count = ((to - from) / 6.0).ceil().max(1.0);
    (0..=count as usize).map(|k| spot(RING, side(n) + from + (to - from) * k as f32 / count, y)).collect()
}

/// `n`번 부벽에서 마루로 들어 `to`도까지, 또는 `from`도부터 다음 부벽으로 나가는 길.
fn enter(n: usize, to: f32, y: f32) -> Vec<Vec3> {
    [bend(n, 1.0, y), ring(n, [turn().1, to], y).split_off(1)].concat()
}

fn leave(n: usize, from: f32, y: f32) -> Vec<Vec3> {
    let mut out = bend(n + 1, -1.0, y);
    out.reverse();
    let mut all = ring(n, [from, 45.0 - turn().1], y);
    all.extend(out.split_off(1));
    all
}

/// 걷는 길의 토막들. 셋째와 넷째 사이의 곧은 턱, 끊긴 데, 바람길에서 이어지지 않는다. 반폭은 `HALF`다.
pub fn runs() -> [Vec<Vec3>; 16] {
    let r = turn().0;
    let a = side;
    [
        line(a(0), [ENTRY, 31.0], [0.0, 0.0]),
        line(a(0), [31.0, r], [0.0, 4.0]),
        [enter(0, 22.5, 4.0), leave(0, 22.5, 4.0).split_off(1)].concat(),
        line(a(1), [r, BROKEN[0]], [4.0, 0.6]),
        line(a(1), [BROKEN[1], STUB], [-0.6, -0.6]),
        line(a(2), [EDGE, 31.2], [3.0, 3.0]),
        line(a(2), [31.2, r], [3.0, 7.0]),
        enter(2, 22.5, 7.0),
        leave(2, 22.5, 7.0 + STEP),
        line(a(3), [r, 28.0], [10.0, 7.2]),
        line(a(3), [28.0, EDGE], [7.2, 7.2]),
        line(a(4), [EDGE, 31.2], [9.6, 9.6]),
        line(a(4), [31.2, r], [9.6, 13.4]),
        [enter(4, HOLE[0], 13.4), vec![]].concat(),
        [leave(4, HOLE[1], 13.4), line(a(5), [r, 28.0], [13.4, 10.6]).split_off(1)].concat(),
        line(a(5), [28.0, EDGE], [10.6, 10.6]),
    ]
}

/// 지붕의 뜰.
pub fn yard() -> [Vec3; 2] {
    [YARD[1], YARD[0]].map(|r| spot(r, side(0), ROOF))
}

/// 매끈한 턱의 밑동 가운데와 오르는 쪽.
pub fn step_up() -> (Vec3, Vec3) {
    let a = side(2) + 22.5;
    (spot(RING, a, 7.0), super::ways(a)[0])
}

/// 세 바람길의 점들. 길마다 높이는 몸의 가운데다.
fn winds() -> [Vec<Vec<Vec3>>; 3] {
    let on = |list: &[[f32; 3]]| list.iter().map(|&[r, a, y]| spot(r, a, y)).collect::<Vec<_>>();
    let mouth = [[32.0, 291.0, 7.85], [34.5, 291.0, 8.1], [37.4, 292.2, 8.9]];
    let from = |rest: &[[f32; 3]]| on(&[&mouth[..], rest].concat());
    [
        vec![on(&[[41.0, 201.0, 0.05], [44.0, 201.0, 0.2], [48.5, 201.4, 1.2], [52.0, 204.6, 2.8], [52.6, 210.6, 4.8], [51.0, 219.0, 6.9], [48.6, 229.0, 7.8], [44.6, 238.6, 7.4], [40.0, 244.4, 5.8], [36.0, 246.0, 4.4], [32.2, 246.0, 3.65]])],
        vec![
            from(&[[38.2, 289.0, 10.4], [38.0, 283.6, 11.8], [34.5, 280.4, 12.4], [30.0, 280.6, 12.2], [26.6, 284.4, 11.2], [25.6, 289.0, 9.6], [27.4, 291.0, 8.1]]),
            from(&[[40.2, 296.6, 10.4], [41.8, 305.0, 13.0], [39.8, 317.0, 14.2], [37.0, 328.0, 13.0], [35.2, 335.4, 11.0], [32.0, 336.0, 10.25]]),
            from(&[[40.2, 296.6, 11.4], [41.8, 305.0, 15.2], [39.8, 317.0, 17.0], [37.0, 328.0, 15.4], [35.2, 335.4, 12.2], [32.0, 336.0, 10.25]]),
        ],
        // 큰 돛이 떨어지면 부벽 밑을 꿰고 바깥으로 크게 돌아, 처음 들어온 길의 머리 위로 솟는다.
        vec![on(&[[31.0, 381.0, 11.25], [34.0, 381.0, 11.5], [37.5, 382.5, 11.9], [41.0, 390.0, 11.0], [40.0, 401.0, 7.6], [34.0, 413.0, 3.4], [27.0, 424.0, 0.6], [25.6, 432.0, 0.4], [29.0, 442.0, 1.6], [36.5, 451.0, 5.0], [43.0, 463.0, 10.6], [46.0, 478.0, 16.6], [44.5, 494.0, 21.4], [38.0, 507.0, 23.0], [30.0, 515.0, 21.6], [23.0, 516.0, 19.4], [17.0, 516.0, 18.65]])],
    ]
}

/// 들머리에서 지붕의 문까지의 길. 바람에 실린 사람도 이 선을 본다.
pub static ROAD: LazyLock<Vec<Vec3>> = LazyLock::new(|| {
    let [first, middle, last] = winds();
    let fly = |points: &[Vec3]| current::smooth(points).into_iter().step_by(5).map(|p| p - Vec3::Y * RADIUS).collect::<Vec<_>>();
    let runs = runs();
    // 끊긴 데를 뛰어넘는 동안에도 길은 몸을 따라 떠 있다. 비어 있으면 뒤의 바람길이 더 가깝다.
    let leap = |a: f32, high: f32, spots: [[f32; 2]; 5]| spots.map(|[r, up]| spot(r, a, high + up)).to_vec();
    let over = leap(side(1), 0.0, [[33.0, 3.4], [37.0, 5.8], [40.5, 6.6], [43.5, 5.6], [46.4, 3.4]]);
    let mut road: Vec<Vec3> = [runs[..4].concat(), over, fly(&first[0]).split_off(8), runs[5..11].concat(), fly(&middle[1]).split_off(3), runs[11..].concat(), fly(&last[0]).split_off(4), vec![spot(9.0, side(0), ROOF)]].concat();
    road.dedup_by(|a, b| a.distance(*b) < 0.05);
    // 바람에서 내린 자리보다 바깥으로 되돌아가는 마디가 있으면 화면이 뒤로 돈다.
    let mut n = 1;
    while n + 1 < road.len() {
        let [back, on] = [road[n] - road[n - 1], road[n + 1] - road[n]].map(|v| v.with_y(0.0));
        if back.length() > 0.05 && on.length() > 0.05 && back.dot(on) < 0.0 {
            road.remove(n);
            n = n.saturating_sub(1).max(1);
        } else {
            n += 1;
        }
    }
    road
});

/// 길 양옆의 낮은 돌턱의 밑면 가운데 두 끝. 바람이 싣고 내리는 끝과 턱 앞은 트였다. 탑 쪽은 낮은 지붕의 난간이다.
pub fn lips() -> impl Iterator<Item = [Vec3; 2]> {
    let off = HALF + 0.175;
    runs().into_iter().flat_map(move |run| run.windows(2).flat_map(|p| {
        let right = (p[1] - p[0]).with_y(0.0).normalize().cross(Vec3::Y) * off;
        [1.0, -1.0].map(|s| [p[0] + right * s, p[1] + right * s])
    }).collect::<Vec<_>>())
}

/// 바람바퀴의 굴대: 가운데 돛의 이쪽과 건너편, 큰 돛. 큰 돛의 바퀴는 돛에 붙어 서도 맞게 그 위에 걸렸다.
pub fn hubs() -> [(usize, Vec3); 3] {
    [(TURN[0], beside(3, 38.5, 2.4, 9.4)), (TURN[1], beside(4, 23.4, 3.1, 14.0)), (GREAT, beside(5, 37.5, 0.0, 16.4))]
}

/// 회오리를 세워 바람을 돛 위로 넘기는 이쪽과 건너편의 자리.
pub fn holes() -> [Vec3; 2] {
    [spot(31.0, side(3), 7.2), spot(28.6, side(4), 10.4)]
}

/// 가운데 돛을 매단 돛대의 발과 머리. 돛은 여기서 길의 왼쪽으로 펼쳐진다.
pub fn mast() -> [Vec3; 2] {
    [5.0, 17.4].map(|y| beside(3, 41.4, 3.4, y))
}

/// 큰 돛이 막은 자리의 가운데. 폭은 길을 덮는다.
pub fn great() -> Vec3 {
    spot(EDGE - 0.4, side(5), 10.6)
}

/// 이정표의 등이 선 자리.
pub fn lanterns() -> [Vec3; 3] {
    [beside(0, 38.0, 2.0, 0.0), beside(2, 32.4, 2.0, 3.0), beside(4, 32.4, 2.0, 9.6)]
}

/// 큰 돛이 떨어진 정도.
pub fn fallen(l: &Level) -> f32 {
    dry(l, GREAT)
}

/// 이 방의 첫 바람길의 번호.
pub fn first(l: &Level) -> usize {
    l.floor.as_ref().and_then(|f| f.currents.iter().position(|c| c.arrive == Some(LANDS[0]))).expect("바람길을 놓았다")
}

fn road(shot: Shot) -> View {
    View::Chase { way: Way::Road(&ROAD), shot }
}

pub(super) fn level(l: &mut Level) {
    let v = Vec3::new;
    let boxed = |l: &mut Level, n: usize, [near, far]: [f32; 2], half: f32, [low, high]: [f32; 2], look: Look| {
        let center = spot(near.midpoint(far), side(n), low.midpoint(high));
        l.blocks.push(Block { center, half: v((far - near) / 2.0, (high - low) / 2.0, half), rot: Quat::from_rotation_y(side(n).to_radians()), look });
        l.blocks.len() - 1
    };
    for run in runs() {
        let steep = |k: usize| run.get(k + 1).map(|b| ((b.y - run[k].y) / b.distance(run[k]) * 100.0).round());
        for (k, ends) in run.windows(2).enumerate() {
            // 비탈과 만나는 장은 늘이지 않는다. 늘이면 턱이 되어 발이 걸린다.
            let even = k > 0 && k + 2 < run.len() && steep(k - 1) == steep(k) && steep(k + 1) == steep(k);
            board(l, [ends[0], ends[1]], HALF, if even { 0.2 } else { 0.0 }, Look::Stage);
        }
    }
    for ends in lips() {
        let (middle, rot, long) = lie(ends);
        l.blocks.push(Block { center: middle + Vec3::Y * 0.175, half: v(long / 2.0 + 0.1, 0.175, 0.175), rot, look: Look::Unseen });
    }
    let (foot, way) = step_up();
    l.blocks.push(Block { center: foot + way * 0.3 + Vec3::Y * (STEP / 2.0 - 0.02), half: v(HALF, STEP / 2.0, 0.3), rot: Quat::from_rotation_y(face(way)), look: Look::Stage });
    let [out, inner] = yard();
    board(l, [out, inner], YARD[2], 0.0, Look::Stage);

    // 기둥과 탑. 밑은 골짜기까지 내려간다.
    for (n, [near, far], top) in [(0, [31.5, ENTRY], 0.0), (1, [BROKEN[1], STUB], -0.6), (2, [31.7, EDGE], 3.0), (3, [28.5, EDGE], 7.2), (4, [31.7, EDGE], 9.6), (5, [28.5, EDGE], 10.6), (6, [30.0, EDGE], 10.6)] {
        boxed(l, n, [near, far], HALF, [DEEP, top - THICK], Look::Stage);
    }
    // 여섯째 뒤의 부벽은 길이 아니라 밑으로 날아 지나는 홍예다.
    let (r, y) = (30.0, 10.6);
    board(l, [spot(r, side(6), y), spot(WALL, side(6), 16.0)], HALF, 0.0, Look::Stage);
    for k in 0..6 {
        // 원에 가깝게 겹친 여섯 상자.
        let rot = Quat::from_rotation_y((side(0) + 30.0 * k as f32).to_radians());
        let half = v(DRUM * 0.965, (ROOF + 7.0 - DEEP) / 2.0, DRUM * 0.26);
        l.blocks.push(Block { center: AXIS + Vec3::Y * DEEP.midpoint(ROOF + 7.0), half, rot, look: Look::Stage });
    }
    for [from, to, top] in ROOFS {
        let count = ((to - from) / 9.0).ceil();
        let wide = WALL * ((to - from) / count / 2.0).to_radians().tan();
        for k in 0..count as usize {
            let a = side(0) + from + (to - from) * (k as f32 + 0.5) / count;
            // 마루의 턱보다 낮아 발이 걸리지 않는다.
            l.blocks.push(Block { center: spot(WALL - 3.0, a, DEEP.midpoint(top - 0.05)), half: v(3.9, (top - 0.05 - DEEP) / 2.0, wide), rot: Quat::from_rotation_y(a.to_radians()), look: Look::Stage });
        }
    }
    for a in TURRETS.map(|a| side(0) + a) {
        let (r, half) = (TURRET[0].midpoint(DRUM), (TURRET[0] - DRUM) / 2.0);
        l.blocks.push(Block { center: spot(r, a, DEEP.midpoint(ROOF)), half: v(half, (ROOF - DEEP) / 2.0, TURRET[1]), rot: Quat::from_rotation_y(a.to_radians()), look: Look::Stage });
    }
    // 들어온 문루. 뒤로 떨어지지 않는다.
    boxed(l, 0, [ENTRY - 0.6, ENTRY], HALF, [0.0, 6.0], Look::Barrier);
    for right in [-3.4, 3.4] {
        let at = beside(0, ENTRY - 0.2, right, 3.0);
        l.blocks.push(Block { center: at, half: v(1.6, 4.0, 0.9), rot: Quat::from_rotation_y(side(0).to_radians()), look: Look::Stage });
    }
    for right in [-PILLARS[1], PILLARS[1]] {
        let at = beside(0, PILLARS[0], right, DEEP.midpoint(ROOF - THICK));
        l.blocks.push(Block { center: at, half: v(PILLARS[2], (ROOF - THICK - DEEP) / 2.0, PILLARS[2]), rot: Quat::from_rotation_y(side(0).to_radians()), look: Look::Stage });
    }
    let sail = boxed(l, 5, [EDGE - 0.6, EDGE - 0.2], HALF + 0.6, [10.6, 18.0], Look::Barrier);
    slide(l, GREAT, sail, Vec3::NEG_Y * 9.0, true);

    l.switch(SwitchKind::Orb(Skill::Beast), ROLL, spot(21.4, side(1), 5.3));
    let [first, middle, last] = winds();
    let lines = |all: &[Vec<Vec3>]| { let all: Vec<&[Vec3]> = all.iter().map(Vec::as_slice).collect(); Current { flight: true, ..Current::new(&all) } };
    l.current(Current { speed: 14.0, arrive: Some(LANDS[0]), ..lines(&first) });
    l.current(Current { speed: 13.0, arrive: Some(LANDS[1]), turn: Some(TURN[0]), lift: Some(holes()[0]), relay: Some((TURN[1], holes()[1])), ..lines(&middle) });
    l.current(Current { speed: 16.0, arrive: Some(LANDS[2]), wakes: Some(GREAT), ..lines(&last) });
    for (group, hub) in hubs() {
        l.switches.push(Switch { kind: SwitchKind::Vane, ..bell(group, hub, (group != GREAT).then_some(480)) });
    }
    l.switch(SwitchKind::Landing, DOOR, spot(11.0, side(0), ROOF));

    let ([goal, _], start) = ([loft::G, loft::SIDE], spot(42.0, side(0), 0.0));
    l.passage([(loft::at(30.0, 0.0, loft::SILL), -goal), (start, -ways(0)[0])], None, Some(loft::DOOR));
    l.casting(3);
    let floor = l.floor_mut();
    floor.coins.extend(coins());
    floor.camps.extend([start, spot(32.6, side(2), 3.0), spot(32.6, side(4), 9.6)].map(camp));

    // 들머리에서는 고개를 들어 지붕의 문을 본다.
    let hall = Shot { up: 1.8, aim: 6.4, ..SHOT };
    let open = Shot { back: 10.5, up: 4.6, ..SHOT };
    l.shot(spot(40.0, side(0), 3.0) - v(9.0, 4.0, 7.0), spot(40.0, side(0), 3.0) + v(7.0, 4.0, 7.0), road(hall));
    l.shot(v(SPANS[3][0] - 5.0, 0.0, -60.0), v(SPANS[3][1] + 5.0, 110.0, 60.0), road(open));
    [loft::DOOR, GREAT, DOOR].into_iter().for_each(|group| l.beat(group, 0, road(open)));
    let play = road(hall).pose(start + Vec3::Y * RADIUS, -ways(0)[0]);
    let eye = beside(0, 40.0, -9.0, 19.0);
    l.floor_mut().reveals.push((3, View::Rail { run: [Vec3::ZERO; 2], eye: [eye, play.eye], look: [spot(9.0, side(0), 20.0), play.target], lens: play.lens }));
}

/// 동전은 끊긴 부벽을 넘는 높이와, 바람길이 지나는 자리를 그린다.
fn coins() -> Vec<Vec3> {
    let [first, middle, last] = winds();
    let on = |line: &[Vec3], at: &[usize]| at.iter().map(|&k| line[k]).collect::<Vec<_>>();
    [vec![spot(32.4, side(1), 2.9), spot(34.8, side(1), 3.7), spot(37.2, side(1), 3.0)], on(&first[0], &[3, 4, 5]), on(&middle[1], &[4]), on(&middle[2], &[4]), vec![spot(RING, side(4) + 22.5, 16.2)], on(&last[0], &[4, 6, 8, 10, 12])].concat()
}

/// 이 방에 있는지.
fn here(p: Vec3) -> bool {
    (SPANS[3][0]..SPANS[4][0]).contains(&p.x)
}

/// 떨어지는 것이 아니라 바로 밑의 길로 내려서는 중인지. 바람에 실린 사람은 아무리 내려가도 떨어진 것이 아니다.
pub(super) fn lands(l: &Level, p: &Player, from: f32) -> bool {
    here(p.pos) && (p.stream.is_some() || l.ground_below(p.pos).is_some_and(|g| g.look == Look::Stage && p.pos.y - g.dist > from - DROP))
}

/// 끊긴 데로 떨어진 사람이 다시 달려 뛸 자리에 서게 한다.
pub(super) fn retreat(p: &mut Player) {
    let off = p.safe - AXIS;
    let r = off.with_y(0.0).length();
    let near = |n: usize| (p.safe - spot(r, side(n), off.y)).with_y(0.0).length() < HALF + 0.5;
    if near(1) && (BROKEN[0] - RUN_UP..BROKEN[0] + 1.0).contains(&r) {
        let r = BROKEN[0] - RUN_UP;
        let part = (r - turn().0) / (BROKEN[0] - turn().0);
        p.safe = spot(r, side(1), 4.0 + (0.6 - 4.0) * part + RADIUS);
    }
}

pub(super) fn step(w: &mut World) {
    if w.room() != Some(3) {
        return;
    }
    // 고리를 지나쳐도 구르기와 활공은 배운다.
    let past = |p: Vec3| { let d = p - AXIS; d.dot(ways(1)[0]) > 22.0 && d.dot(ways(1)[1]).abs() < 4.0 };
    if w.players.iter().flatten().any(|p| p.active() && past(p.pos))
        && let Some(s) = w.level.switches.iter_mut().find(|s| s.group == ROLL && s.on_until == 0)
    {
        s.on_until = u32::MAX;
        let at = s.pos;
        w.party.learn(Skill::Beast);
        w.notify(Event::Learned(Skill::Beast), at);
    }
    let struck = |s: &Switch| s.group == GREAT && s.on_until > 0;
    if fallen(&w.level) == 0.0 && w.level.switches.iter().any(struck) && !w.notices.iter().any(|n| n.event == Event::Cue(FELL)) {
        w.notify(Event::Cue(FELL), great());
    }
    if w.met(|p| p.active() && p.pos.y > AXIS.y + ROOF && (p.pos - AXIS).with_y(0.0).length() < 13.0) {
        w.level.switches.iter_mut().filter(|s| s.group == DOOR).for_each(|s| s.on_until = u32::MAX);
        w.go(crate::shop::Way::Passage(3, 1), Vec3::INFINITY, Vec3::Z);
    }
}

/// 짝이 쉬는지 기다리는 동안 마지막 돛 앞의 막까지 걸어간 자동 입력이 물러설 자리. 막에 붙으면 바퀴를 볼 수 없다.
pub(super) fn back(w: &World, p: &Player) -> Option<Vec3> {
    let d = p.pos - AXIS;
    let here = (33.0..48.0).contains(&d.dot(ways(5)[0])) && d.dot(ways(5)[1]).abs() < HALF && p.ground.is_some() && fallen(&w.level) == 0.0;
    here.then(|| AXIS + ways(5)[0] * 29.0)
}

/// 앞을 누른 채 바퀴와 돛 앞에서 쓰는 스킬. 둘이면 1P가 이쪽에서 불어 2P를 보내고, 2P가 건너편에서 회오리로 1P를 부른다.
pub(super) fn spells(w: &World, i: usize) -> Input {
    let Some(p) = w.players[i].as_ref().filter(|p| p.active() && p.ground.is_some()) else { return Input::default() };
    let b = Bot::new(w, i, p);
    let at = |n: usize| { let d = p.pos - AXIS; (d.dot(ways(n)[0]), d.dot(ways(n)[1])) };
    let on = |n: usize, [from, to]: [f32; 2]| { let (r, off) = at(n); (from..to).contains(&r) && off.abs() < HALF };
    let faces = |to: Vec3| (to - p.pos).with_y(0.0).normalize().dot(p.facing) > 0.83 && (to - p.pos).length() < 8.8;
    let hubs = hubs().map(|h| h.1);
    let middle = &w.level.floor.as_ref().expect("방 안이다").currents[first(&w.level) + 1];
    let mate = w.players[1 - i].as_ref().filter(|_| !w.covers(i));
    let near = |q: &Player| (q.pos - spot(30.0, side(3), 7.2)).length() < 12.0;
    if on(3, [28.4, 32.0]) && middle.line == 0 && b.casts(Spell::Gust) && faces(hubs[0]) && mate.is_none_or(near) {
        return b.cast(Spell::Gust, true);
    }
    if on(4, [27.0, 34.0]) && b.casts(Spell::Whirl) && middle.line != 2 && p.facing.dot(ways(4)[0]) < -0.9 && b.whirl(holes()[1]).is_none() && mate.is_some_and(near) {
        return b.cast(Spell::Whirl, true);
    }
    if on(5, [26.0, 35.0]) && fallen(&w.level) == 0.0 && b.casts(Spell::Gust) && faces(hubs[2]) {
        return b.cast(Spell::Gust, true);
    }
    Input::default()
}

#[cfg(test)]
mod tests {
    use super::super::tests::{hides, press, wake};
    use super::*;

    fn learned(players: &[usize]) -> World {
        let mut w = wake(players[0], 11, 0.0, false);
        players[1..].iter().for_each(|&i| w.join(i));
        w.level.switches.iter_mut().filter(|s| s.group == ROLL).for_each(|s| s.on_until = u32::MAX);
        w.cut_cameras();
        w
    }

    fn seat(w: &mut World, i: usize, foot: Vec3, to: Vec3) {
        w.players[i].as_mut().unwrap().seat(foot + Vec3::Y * (RADIUS + 0.02), to);
    }

    /// 앞만 누르고 뛰되 스킬은 쓰지 않는 손.
    fn legs(w: &World, i: usize) -> Input {
        Input { spell: false, other: false, special: false, ..press(w, i) }
    }

    /// 돛을 돌리지 않으면 바람은 떠난 부벽으로 되돌려 놓을 뿐이고, 뛰어서도 건너편에 닿지 못한다.
    #[test]
    fn the_wind_returns_until_the_sail_is_turned() {
        for (who, r) in [(0, 24.0), (1, 24.0), (0, 32.0)] {
            let mut w = learned(&[who]);
            seat(&mut w, who, spot(r, side(3), 9.0), ways(3)[0]);
            w.cut_cameras();
            let mut rode = false;
            for t in 0..900 {
                let input = legs(&w, who);
                w.step([0, 1].map(|n| if n == who { input } else { Input::IDLE }));
                let p = w.players[who].as_ref().unwrap();
                rode |= p.stream.is_some();
                assert!(p.active() && (p.pos - spot(30.0, side(4), 9.6)).length() > 9.0, "{who} {r} {t} {}", p.pos - AXIS);
            }
            assert!(rode, "{who} {r}");
        }
    }

    /// 끊긴 데로 떨어져도 몇 초 안에 달려 뛸 만큼 물러난 자리에 선다.
    #[test]
    fn whoever_misses_the_gap_is_soon_ready_to_leap_again() {
        let mut w = learned(&[0]);
        seat(&mut w, 0, spot(26.0, side(1), 2.4), ways(1)[0]);
        w.cut_cameras();
        let ahead = Input { stick: glam::Vec2::Y, ..Input::IDLE };
        let mut fell = 0;
        for t in 0..600 {
            w.step([if fell == 0 { ahead } else { Input::IDLE }, Input::IDLE]);
            let p = w.players[0].as_ref().unwrap();
            if !p.active() && fell == 0 {
                fell = t;
            }
            if fell > 0 && p.active() && p.ground.is_some() {
                let r = (p.pos - AXIS).with_y(0.0).length();
                assert!(t - fell < 240 && r < BROKEN[0] - 4.0, "{fell} {t} {r}");
                return;
            }
        }
        panic!("떨어지지 않았거나 돌아오지 않았다 {fell}");
    }

    /// 앞의 바람은 1P가 돌려 2P를 먼저 보내고, 2P가 건너편에서 불러야 1P가 간다.
    #[test]
    fn each_sends_the_other_across() {
        let mut w = learned(&[0, 1]);
        for (i, r) in [(0, 27.0), (1, 25.5)] {
            seat(&mut w, i, spot(r, side(3), 8.4), ways(3)[0]);
        }
        w.cut_cameras();
        let there = |w: &World, i: usize| (w.players[i].as_ref().unwrap().pos - spot(31.0, side(4), 9.6)).length() < 6.0;
        let mut first = None;
        for t in 0..60 * 60 {
            w.step([w.bot(0), w.bot(1)]);
            assert!(w.players.iter().flatten().all(|p| p.active()), "{t}");
            first = first.or((0..2).find(|&i| there(&w, i)));
            if there(&w, 0) {
                assert_eq!(first, Some(1));
                return;
            }
        }
        panic!("건너지 못했다 {first:?}");
    }

    /// 길 곁의 동전은 달려가는 사람이 대부분 줍는다. 두 갈래 바람의 동전은 저마다 다른 길에 있다.
    #[test]
    fn the_coins_lie_on_the_way() {
        let mut w = wake(0, 10, 0.0, false);
        let left = |w: &World| w.level.floor.as_ref().unwrap().coins.iter().filter(|c| here(**c)).map(|c| *c - AXIS).collect::<Vec<_>>();
        let all = left(&w).len();
        while w.room() == Some(3) {
            assert!(w.time() < 60 * 60);
            let input = press(&w, 0);
            w.step([input, Input::IDLE]);
        }
        assert!(left(&w).len() <= 4, "{}/{all} {:?}", left(&w).len(), left(&w));
    }

    /// 어디서 멈추는지 보는 데 쓴다.
    #[test]
    #[ignore = "재는 것이라 확인하지 않는다"]
    fn trace() {
        let get = |name: &str, or: usize| std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(or);
        let (who, camp) = (get("WHO", 0), get("CAMP", 10));
        let mut w = wake(who, camp, 0.0, false);
        for t in 0..get("TICKS", 1200) as u32 {
            let input = press(&w, who);
            w.step([0, 1].map(|n| if n == who { input } else { Input::IDLE }));
            let p = w.players[who].as_ref().unwrap();
            let (new, old) = (w.cameras[who].pose(), w.prev_cameras[who].pose());
            let turned = (new.target - new.eye).angle_between(old.target - old.eye);
            if turned > 0.065 || t % get("EVERY", 10) as u32 == 0 || !p.active() {
                let d = p.pos - AXIS;
                let a = (-d.z).atan2(d.x).to_degrees().rem_euclid(360.0);
                println!("{t} 돎 {turned:.3} 눈 {:.2} 앞 {:.0} 길 {:.1} r {:.1} a {a:.0} y {:.2} v {:.1} up {:.1} {} {} {} {:?} 숨음 {:?}", new.eye.distance(old.eye), { let h = w.cameras[who].heading; (-h.z).atan2(h.x).to_degrees().rem_euclid(360.0) }, crate::camera::nearest(&ROAD, p.pos).1 - AXIS, d.with_y(0.0).length(), d.y - RADIUS, p.speed(), p.vel.y, if p.ground.is_some() { "땅" } else { "-" }, if input.jump { "뜀" } else { "" }, if input.spell { "주문" } else { "" }, p.stream.map(|s| (s.current, s.line, s.far as u32)), hides(&w, who).map(|h| h - AXIS));
            }
            if !p.active() || w.finished.is_some() { break }
        }
        let p = w.players[who].as_ref().unwrap();
        for b in w.level.blocks.iter().filter(|b| b.solid() && (b.nearest(p.pos + w.cameras[who].heading * 0.3) - p.pos).length() < 1.2) {
            println!("끝 곁 {:?} {} 반 {} 위 {:.2}", b.look, b.center - AXIS, b.half, b.center.y - AXIS.y + b.half.y);
        }
        if get("ROAD", 0) > 0 {
            ROAD.iter().map(|p| *p - AXIS).for_each(|d| println!("끝 {:.1} {:.0} {:.1}", d.with_y(0.0).length(), (-d.z).atan2(d.x).to_degrees().rem_euclid(360.0), d.y));
        }
        println!("끝 {:?} 떨어짐 {}", w.finished, w.falls);
    }
}
