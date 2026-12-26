//! 바닥 밑의 갱. 천장에서 떨어진 거대한 색유리 넉 장이 갱에 엇갈려 끼었다. 미끄러져 내려가 금 간 데를 대시로 깨고 다음 장으로 떨어진다. 맨 밑은 고래가 기다리는 호수다.

use glam::{Quat, Vec3};

use super::floor::{NARROW, UNDER, at, base, blade, chase, coins, stone};
use super::{whale, works};
use crate::camera::{SECTION, Shot, View};
use crate::castle::HEDGE;
use crate::level::{Block, Lesson, Level, Look};
use crate::rooms::{Bot, sign_to};
use crate::{Input, World};

/// 문간의 높이와, 갱의 동쪽 벽.
pub const TOP: f32 = 48.0;
pub const EAST: f32 = 46.0;
/// 유리의 기울기. 1m 가며 내려가는 높이다.
pub const LEAN: f32 = 0.19;
/// 유리마다 높은 끝의 x와 높이, 금 간 데가 시작하고 끝나는 x.
pub const PANES: [(f32, f32, [f32; 2]); 4] = [(9.0, TOP, [34.0, 40.5]), (EAST, 38.2, [12.0, 5.5]), (0.0, 26.7, [34.0, 40.5]), (EAST, 15.2, [12.0, 5.5])];
const THICK: f32 = 0.7;

/// `n`번째 유리의 `x`에서의 높이. 금 간 데를 지나면 평평한 돌이다.
pub fn plane(n: usize, x: f32) -> f32 {
    let (from, high, [_, end]) = PANES[n];
    high - LEAN * ((x - from).abs().min((end - from).abs()))
}

/// 비탈에 놓인 판. `ends`는 높은 쪽과 낮은 쪽의 x다.
fn slab(l: &mut Level, n: usize, ends: [f32; 2], look: Look) {
    let [a, b] = ends.map(|x| Vec3::new(x, plane(n, x), 0.0));
    let line = b - a;
    let rot = Quat::from_rotation_z((line.y / line.x).atan());
    let mid = a.midpoint(b);
    l.blocks.push(Block { center: at(UNDER, mid.x, mid.y, 0.0) - rot * Vec3::Y * THICK / 2.0, half: Vec3::new(line.length() / 2.0, THICK / 2.0, NARROW[1]), rot, look });
}

pub(super) fn build(l: &mut Level) {
    let v = |x: f32, y: f32, z: f32| at(UNDER, x, y, z);
    let [north, south] = NARROW;
    l.casting(UNDER);
    // 갱의 네 벽. 밑의 넓은 굴은 `whale`이 짓는다.
    for (from, to, high, look) in [
        (v(-1.0, 5.3, north), v(0.0, 0.0, south), 56.0, Look::Low(TOP + HEDGE)),
        (v(EAST, 5.3, north), v(EAST + 1.0, 0.0, south), 56.0, Look::Prop),
        (v(-1.0, 5.3, north - 1.0), v(EAST + 1.0, 0.0, north), 56.0, Look::Prop),
        (v(-1.0, 5.3, south), v(EAST + 1.0, 0.0, south + 1.0), 6.0 + HEDGE, Look::Hedge),
    ] {
        l.wall(from, to.with_y(high), look);
        l.wall(from.with_y(high), to.with_y(62.0), Look::Unseen);
    }
    // 갱의 동쪽을 메운 바위. 옆에서 보는 눈이 벽 너머의 허공을 보지 않는다.
    l.wall(v(EAST + 1.0, 6.3, south - 1.0), v(81.0, 62.0, south), Look::Prop);
    base(l, UNDER, [-whale::WIDE, whale::WIDE], -13.2);
    whale::build(l);
    // 문간의 돌바닥
    l.wall(v(0.0, TOP - 1.2, north), v(9.0, TOP, south), Look::Stage);
    l.wall(v(0.0, TOP - 2.4, north), v(6.6, TOP - 1.2, south), Look::Stage);
    for (n, (from, _, [crack, end])) in PANES.into_iter().enumerate() {
        slab(l, n, [from, crack], Look::Stage);
        slab(l, n, [crack, end], Look::Crystal);
        // 낮은 끝을 받친 벽의 턱
        let wall = if end > from { EAST } else { 0.0 };
        let y = plane(n, end);
        l.wall(v(end.min(wall), y - 1.2, north), v(end.max(wall), y, south), Look::Stage);
        let step = wall + (end - wall) * 0.6;
        l.wall(v(step.min(wall), y - 2.3, north), v(step.max(wall), y - 1.2, south), Look::Stage);
    }
    // 2 위의 유리에서 떨어지는 조각
    for (k, x) in [33.0, 26.0, 19.0].into_iter().enumerate() {
        stone(l, v(x, plane(0, x) - 1.6, 0.0), plane(1, x), k as u32 * 80);
    }
    // 3 비탈을 달려 두 장의 수정을 내리 깬다.
    for x in [13.0, 23.0] {
        let y = plane(2, x);
        let wall = |l: &mut Level, low: f32, high: f32, look: Look| l.wall(v(x - 0.4, low, north), v(x + 0.4, high, south), look);
        wall(l, y - 0.1, y + 5.0, Look::Crystal);
        wall(l, y + 5.0, plane(1, x) - THICK, Look::Unseen);
    }
    // 4 비탈을 오르내리는 톱니
    blade(l, v(37.0, plane(3, 37.0) + 0.9, 0.0), v(20.0, plane(3, 20.0) + 0.9, 0.0), 240, 0.0, 0.9);

    for (n, x, up) in [(0, 18.0, 1.1), (1, 29.0, 1.1), (2, 16.0, 1.1), (3, 32.0, 2.8), (3, 18.0, 1.1)] {
        for k in 0..3 {
            let x = x + k as f32 * 1.6;
            coins(l, v(x, plane(n, x) + up, 0.0), Vec3::ZERO, 1);
        }
    }
    // 호수: 고래의 등에서 뛰어 줍는다.
    for x in [27.0, 57.5, 63.0, 92.5, 100.5] {
        coins(l, v(x, whale::LOW + 2.6, 0.0), Vec3::X * 1.5, 2);
    }
    for (x, y, big) in [(43.4, plane(0, 43.0) + 0.8, false), (2.4, plane(1, 2.0) + 0.8, true), (43.4, plane(2, 43.0) + 0.8, false), (4.0, whale::LOW + 0.8, false), (138.0, 0.8, true)] {
        l.add_fruit(v(x, y, 0.0), big);
    }
    sign_to(l, Lesson::Dash, v(27.0, plane(0, 27.0) + 5.8, 0.0), Vec3::X);
    l.floor_mut().camps.extend([v(3.0, TOP, 2.0), v(41.8, plane(0, 43.0), 2.0), v(2.2, plane(1, 2.0), 2.0), v(41.8, plane(2, 43.0), 2.0), v(11.0, whale::LOW, 2.0), v(133.0, 0.0, 2.0)]);

    // 갱은 물러나 단면으로 본다. 밟은 유리와 다음에 떨어질 유리가 함께 보인다.
    let cut = |back: f32, up: f32| View::Side { dir: Vec3::NEG_Z, at: Vec3::ZERO, shot: Shot { back, up, aim: -1.0, ..SECTION } };
    // 마지막 금 간 데에서 바짝 다가서서, 떨어지는 몸을 따라 그대로 굴로 내려간다. 물러나 있으면 굴의 벽이 몸을 가린다.
    l.zone(v(-1.0, 5.6, north), v(16.0, 14.0, south), chase(Vec3::NEG_Z, Shot { back: 8.0, up: 3.2, ahead: 2.0, aim: 0.0, lens: 66.0, solid: true }));
    // 호수. 고래가 둘을 함께 태우므로 한 화면이다. 낮은 굴에서는 고래의 뒤에서, 큰 방에서는 물러나 넓게 본다.
    let wide = whale::WIDE;
    l.both(v(74.0, -20.0, -wide), v(141.0, 60.0, wide), chase(Vec3::X, Shot { back: 17.0, up: 8.0, ahead: 8.0, aim: 0.0, lens: 66.0, solid: false }));
    l.both(v(-1.0, -20.0, -wide), v(74.0, 6.2, wide), chase(Vec3::X, Shot { back: 14.0, up: 6.5, ahead: 8.0, aim: 0.0, lens: 64.0, solid: true }));
    l.shot(v(-1.0, -20.0, north), v(81.0, 62.0, south), cut(21.0, 3.0));
}

/// 문간에 서면 갱이 통째로 갈라 보이고, 고래에 다가갈 때는 물가에서 낮게, 솟을 때는 등 위의 사람과 다가오는 둑이 함께 보이게 등보다 높은 데서 본다.
pub(super) fn step(w: &mut World) {
    if w.room() != Some(UNDER) {
        return;
    }
    let v = |x: f32, y: f32, z: f32| at(UNDER, x, y, z);
    let all = |f: &dyn Fn(Vec3) -> bool| w.players.iter().flatten().all(|p| p.active() && f(p.pos));
    let door = all(&|p| p.y > TOP);
    let shore = all(&|p| p.y < whale::LOW + 3.0 && p.x < v(whale::PIER, 0.0, 0.0).x);
    let rising = w.level.floor.as_ref().and_then(|f| f.whale).is_some_and(|k| k.pos.y > whale::LOW + 0.3 && !k.done());
    let down = View::Rail { run: [Vec3::ZERO; 2], eye: [v(18.0, 47.0, 27.0), v(21.0, 37.0, 43.0)], look: [v(16.0, 45.0, 0.0), v(20.0, 32.0, 0.0)], lens: 70.0 };
    works::once(w, 9, door, down, 100);
    works::once(w, 10, shore, View::track([v(2.6, whale::LOW + 1.6, 12.6), v(1.0, whale::LOW + 2.6, 11.6)], [v(17.0, whale::LOW - 0.2, -1.0), v(18.0, whale::LOW + 0.2, -1.0)]), 74);
    works::once(w, 11, rising, View::track([v(106.0, 0.5, 10.5), v(110.0, 5.0, 9.5)], [v(125.0, -7.0, 0.0), v(127.0, 1.2, 0.0)]), 85);
}

/// 유리마다 비탈을 달려 금 간 데에서 대시한다.
pub(super) fn bot(b: &Bot, x: f32) -> Input {
    let (p, y) = (b.p, b.feet().y);
    let n = (0..4).find(|&n| y > plane(n, x.clamp(0.0, EAST)) - 0.9).unwrap_or(3);
    let (from, _, [crack, end]) = PANES[n];
    let (way, thin) = ((end - from).signum(), (crack + end) / 2.0);
    let v = |x: f32| at(UNDER, x, plane(n, x), 0.0);
    let past = (x - thin) * way;
    if past > -4.4 {
        // 바닥이 깨지면 그대로 떨어진다. 지나쳤으면 되돌아와 다시 대시한다.
        let broken = !b.w.level.blocks.iter().any(|c| c.look == Look::Crystal && c.half.y < 1.0 && c.overlap(v(thin), 0.5).is_some());
        let ready = (-2.8..1.5).contains(&past) && p.facing.x * way > 0.9 && p.ground.is_some();
        let goal = if broken { 0.0 } else if past > 1.5 { -2.0 } else { 3.0 };
        return Input { dash: ready && !broken && !p.held.dash, ..b.walk(v(thin + way * goal)) };
    }
    super::floor::reach(b, v(x + way * 7.0))
}
