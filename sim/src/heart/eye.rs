//! 눈의 둘레: 폭풍의 눈에 매달린 예배당 여섯을 갈지자로 내려간다. 바닥을 찍으면 예배당이 기울어 속에 든 사람을 다음 길로 쏟는다.
//!
//! 단마다 문간, 예배당, 그 밑의 비탈이 한 벌이고 비탈의 끝이 다음 문간이다. 단과 단 사이는 막혀 있고, 예배당이 할 일을 해야 밑의 뚜껑과 문간의 바닥문이 함께 열려 굳는다.
//! 그래서 먼저 쏟아진 사람을 뒤에 남은 사람도 늦게 온 사람도 바닥문으로 따라간다. 덩굴로 거는 예배당은 기운 바닥이 곧 길이다. 꺼진 귀퉁이가 다리의 트인 틈에 닿아 그리로 미끄러져 내린다.

use glam::{Quat, Vec3};

use super::layout::{EYE, EYES, FALL, PIT, SPANS, TOP, blade, coins, isle, unseen};
use super::slam::{self, Hang, Kind};
use crate::camera::{Pose, Shot, View, Way};
use crate::level::{Block, EnemyKind, Level, Look};
use crate::rooms::slide;

pub const COUNT: usize = 6;
/// 예배당의 굴대에서 안벽까지.
pub const HALF: f32 = 5.5;
/// 방의 북쪽과 남쪽 끝.
pub const DEEP: [f32; 2] = [-5.5, 7.5];
/// 굴대에서 문간의 가까운 끝과 먼 끝.
pub const DOORSTEP: [f32; 2] = [6.7, 10.7];
/// 문간에서 잰 뚜껑과 비탈머리의 깊이.
pub const LID: f32 = 3.2;
pub const LANDING: f32 = 5.4;
/// 바닥문의 북쪽과 남쪽 끝, 뚜껑의 북쪽과 남쪽 끝.
const WELL: [f32; 2] = [-3.2, 0.4];
const POUR: [f32; 2] = [-4.6, 2.6];
/// 예배당의 남쪽을 따라 놓인 다리가 시작하는 z.
pub const BRIDGE: f32 = 2.4;

pub const KINDS: [Kind; COUNT] = [Kind::Pour, Kind::Catch { both: false }, Kind::Heavy, Kind::Pour, Kind::Catch { both: true }, Kind::Heavy];

/// 톱니에 걸린 예배당의 꺼진 귀퉁이가 닿는, 다리의 틈: 굴대에서 틈의 가운데까지와 틈의 반쪽 너비.
pub const BREACH: [f32; 2] = [2.0, 1.4];

/// 문간의 높이.
pub fn step(n: usize) -> f32 {
    TOP - FALL * n as f32
}

pub fn axle(n: usize) -> Vec3 {
    Vec3::new(EYE + if n.is_multiple_of(2) { 15.0 } else { 37.0 }, step(n) + HALF, 0.0)
}

/// 굴대에서 문간이 있는 쪽. 첫 예배당에는 서쪽에서 들고, 그다음은 온 쪽에서 든다.
pub fn side(n: usize) -> f32 {
    if n == 0 || !n.is_multiple_of(2) { -1.0 } else { 1.0 }
}

/// 문간의 x 범위.
pub fn porch(n: usize) -> [f32; 2] {
    let at = axle(n).x;
    let [near, far] = DOORSTEP;
    if n == 0 { [EYE, at - near] } else if side(n) < 0.0 { [at - far, at - near] } else { [at + near, at + far] }
}

/// 굴대가 `at`인 다리에서 `side`쪽 틈의 x 범위.
pub fn breach(at: f32, side: f32) -> [f32; 2] {
    let [mid, half] = BREACH;
    [at + side * mid - half, at + side * mid + half]
}

/// 바닥문의 가운데 x.
pub fn well(n: usize) -> f32 {
    if n == 0 { EYE + 6.3 } else { (porch(n)[0] + porch(n)[1]) / 2.0 }
}

pub fn pours(n: usize) -> bool {
    !matches!(KINDS[n], Kind::Catch { .. })
}

/// 비탈머리의 `n`번째 끝. 바깥벽까지 이어져, 비탈 반대쪽으로 걸어 나가 비탈 밑에 갇히는 일이 없다.
pub fn head(n: usize) -> f32 {
    SPANS[6][n % 2]
}

/// 빈 데를 뺀 나머지를 채우는 바닥 조각. 빈 데는 x의 범위와 z의 범위다.
fn floor(l: &mut Level, y: f32, mut holes: Vec<[[f32; 2]; 2]>) {
    holes.sort_by(|a, b| a[0][0].total_cmp(&b[0][0]));
    let [north, south] = DEEP;
    let mut put = |x: [f32; 2], z: [f32; 2]| {
        if x[1] - x[0] > 0.01 && z[1] - z[0] > 0.01 {
            unseen(l, Vec3::new(x[0], y - 0.3, z[0]), Vec3::new(x[1], y, z[1]));
            l.net(x, z, y + 0.02);
        }
    };
    let mut from = SPANS[6][0];
    for [x, z] in holes {
        put([from, x[0]], DEEP);
        put(x, [north, z[0]]);
        put(x, [z[1], south]);
        from = x[1];
    }
    put([from, SPANS[6][1]], DEEP);
}

pub(super) fn build(l: &mut Level) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(EYE + x, y, z);
    let [north, south] = DEEP;
    let [west, east] = SPANS[6];
    // 허공의 벽. 꼭대기의 예배당 위까지 막는다.
    for (from, to) in [((west - 1.0, north), (west, south)), ((east, north), (east + 1.0, south)), ((west - 1.0, north - 1.0), (east + 1.0, north)), ((west - 1.0, south), (east + 1.0, south + 1.0))] {
        unseen(l, Vec3::new(from.0, PIT, from.1), Vec3::new(to.0, TOP + 30.0, to.1));
    }
    isle(l, [west, east], DEEP, 0.0);
    for n in 0..COUNT {
        chapel(l, n);
    }
    // 한 단에 한 가지씩만 더한다. 마지막 비탈에는 톱니가 오간다.
    let on = |n: usize, x: f32, z: f32, up: f32| Vec3::new(axle(n).x + x, step(n) - LANDING + up, z);
    l.add_enemy(EnemyKind::Spiky, on(0, 1.0, 5.2, 0.6), Vec3::X);
    l.add_enemy(EnemyKind::Chaser, on(3, 2.0, 5.0, 0.6), Vec3::X);
    l.add_enemy(EnemyKind::Chaser, on(3, 6.0, 1.0, 0.6), Vec3::X);
    blade(l, on(4, -1.0, -4.2, 0.9), on(4, -1.0, 6.2, 0.9), 4.0, 0.0, 0.8);
    for (at, big) in [(on(0, -11.0, 5.5, 0.8), true), (on(1, 6.5, -4.0, 0.8), false), (on(2, -5.0, 5.4, 0.8), true), (on(3, 7.0, -4.0, 0.8), false), (v(20.0, 0.8, 3.0), true)] {
        l.add_fruit(at, big);
    }
    coins(l, on(0, 5.2, 0.0, 0.2), Vec3::new(1.7, -1.04, 0.0), 3);
    coins(l, on(1, -5.2, 0.0, 0.2), Vec3::new(-1.7, -1.04, 0.0), 3);
    coins(l, on(2, 5.2, 0.0, 0.2), Vec3::new(1.7, -1.04, 0.0), 3);
    coins(l, v(41.0, 0.7, 1.0), Vec3::X * 1.8, 4);
    l.floor_mut().camps.extend((0..COUNT).map(|n| Vec3::new(if n == 0 { EYE + 2.4 } else { well(n) - 0.7 }, step(n), 5.0)));
    l.floor_mut().camps.push(v(45.4, 0.0, 4.0));
    // 예배당을 통째로 보며 내려간다. 옆으로 조금 돌아 서서 바닥과 비탈의 깊이가 보인다.
    let shot = Shot { back: 21.0, up: 3.2, ahead: 0.0, aim: 4.2, lens: 55.0, solid: false };
    l.both(v(-1.0, -20.0, north - 1.0), v(53.0, TOP + 30.0, south + 1.0), View::Chase { way: Way::Line(Vec3::new(0.14, 0.0, -0.99).normalize()), shot });
    // 멎은 화면 속에 갈지자로 매달린 예배당들이 위에서 아래까지 담긴다.
    l.floor_mut().reveals.push((6, View::Fixed(Pose { lens: 76.0, ..Pose::new(v(17.0, 50.0, 28.0), v(25.0, 40.0, 0.0)) })));
    // 문간의 바닥문은 늘 예배당과 한 화면에 있다. 멈추고 비추면 쏟아지는 몸을 놓친다.
    (0..COUNT).for_each(|n| l.beat(EYES + n, 0, View::follow(Vec3::NEG_Z)));
    l.casting(6);
}

/// `n`번째 단: 문간, 예배당, 뚜껑, 비탈.
fn chapel(l: &mut Level, n: usize) {
    let v = Vec3::new;
    let (at, y, group, way) = (axle(n), step(n), EYES + n, side(n));
    let [north, south] = DEEP;
    let [x0, x1] = porch(n);
    let last = n + 1 == COUNT;
    let (a, b) = (well(n) - 1.2, well(n) + 1.2);
    if last || !pours(n) {
        // 마지막 문간은 밑으로 지나다닌다.
        l.wall(v(x0, y - if last { 1.0 } else { LID }, north), v(x1, y, south), Look::Stage);
    } else {
        // 가운데가 뚫린 돌기둥 머리와 그 바닥문
        for (from, to) in [((x0, north), (a, south)), ((b, north), (x1, south)), ((a, north), (b, WELL[0])), ((a, WELL[1]), (b, south))] {
            l.wall(v(from.0, y - LID, from.1), v(to.0, y, to.1), Look::Stage);
        }
        let hatch = l.wall(v(a, y - 0.4, WELL[0]), v(b, y, WELL[1]), Look::Gate(group));
        slide(l, group, hatch, Vec3::NEG_Z * 3.8, true);
    }
    if !last {
        let mut holes = vec![[[x0, x1], DEEP]];
        if pours(n) {
            // 비추는 연출은 바닥문만 본다. 뚜껑은 층이 직접 그린다.
            let lid = l.wall(v(at.x - 4.0, y - LID - 0.3, POUR[0]), v(at.x + 4.0, y - LID, POUR[1]), Look::Unseen);
            slide(l, group, lid, Vec3::NEG_Z * 7.4, true);
            holes.push([[at.x - 4.0, at.x + 4.0], POUR]);
        } else {
            holes.extend([-1.0, 1.0].map(|side| [breach(at.x, side), [BRIDGE, south]]));
        }
        // 다음 예배당은 이 바닥을 뚫고 돈다.
        let next = axle(n + 1).x;
        let (cap, [back, front]) = ([next - 8.75, next + 8.75], [-5.2, 2.2]);
        holes.push([cap, [back, front]]);
        // 솟은 둥근 등 곁의 틈으로 아랫단에 새지 않게 보이지 않는 덮개를 씌운다.
        let (low, high) = (y - LID, y + 3.6);
        for (from, to) in [((cap[0] - 0.2, low, back), (cap[0], high, front)), ((cap[1], low, back), (cap[1] + 0.2, high, front)), ((cap[0], low, front), (cap[1], high, front + 0.2)), ((cap[0], low, back - 0.2), (cap[1], high, back)), ((cap[0], high, back), (cap[1], high + 0.2, front))] {
            unseen(l, Vec3::from(from), Vec3::from(to));
        }
        floor(l, y - LID, holes);
        ramp(l, n);
    }
    if pours(n) {
        // 트인 남쪽은 창살이 막는다. 문간으로만 드나든다. 마지막 예배당 밑은 밑바닥이라, 거기로 떨어진 사람이 남쪽으로 나올 수 있게 비운다.
        let low = at.y - if last { HALF + 0.2 } else { 8.6 };
        unseen(l, v(at.x - DOORSTEP[0] + 0.1, low, slam::DEEP[1] + 0.12), v(at.x + DOORSTEP[0] - 0.1, at.y + 8.6, BRIDGE));
    } else {
        // 톱니에 거는 예배당은 남쪽 다리에서 드나들고, 거기서 덩굴을 던진다.
        let (near, far) = (at.x + way * DOORSTEP[0], at.x - way * 7.2);
        let ([a, b], [c, d]) = (breach(at.x, -1.0), breach(at.x, 1.0));
        for [from, to] in [[near.min(far), a], [b, c], [d, near.max(far)]] {
            l.wall(v(from, y - LID, BRIDGE), v(to, y, south), Look::Stage);
        }
        // 틈을 꽉 막은 문. 열리면 바깥쪽 다리 속으로 든다.
        for side in [-1.0, 1.0] {
            let [from, to] = breach(at.x, side);
            let door = l.wall(v(from, y - LID, BRIDGE), v(to, y - 0.02, south), Look::Stage);
            slide(l, group, door, Vec3::X * side * (2.0 * BREACH[1] + 0.1), true);
        }
    }
    let open = pours(n).then_some(if way < 0.0 { 3 } else { 1 });
    slam::hang(l, Hang { at, half: HALF, kind: KINDS[n], open, group, ledge: None, refuge: v(if n == 0 { EYE + 2.4 } else { well(n) }, y, 5.4) });
}

/// 예배당 밑에서 다음 문간까지 내려가는 길: 쏟아지는 사람을 받는 평평한 머리와 비탈.
fn ramp(l: &mut Level, n: usize) {
    let v = Vec3::new;
    let ([north, south], (at, y)) = (DEEP, (axle(n).x, step(n) - LANDING));
    let way = if n.is_multiple_of(2) { 1.0 } else { -1.0 };
    let (head, bend) = (head(n), at + way * 3.0);
    l.wall(v(head.min(bend), y - 0.7, north), v(head.max(bend), y, south), Look::Stage);
    let (from, to) = (v(bend, y, 1.0), v(at + way * 11.3, step(n + 1), 1.0));
    let turn = Quat::from_rotation_z(((to.y - from.y) * way).atan2((to.x - from.x) * way));
    l.blocks.push(Block { center: from.midpoint(to) - turn * Vec3::Y * 0.35, half: v(from.distance(to) / 2.0, 0.35, (south - north) / 2.0), rot: turn, look: Look::Stage });
}
