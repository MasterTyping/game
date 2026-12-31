//! 방 0 "높은 회랑"(h 18 → 21, 돌아와서 21 → 16). 빈 빛우물을 사이에 두고 갈라져 오르며, 제 앞의 유리를 깨어 짝의 창살을 연다.
//!
//! φ는 서쪽 갈래에서 제 비탈을 따라 잰 각이고(도), `side`는 북쪽 비탈이 1, 남쪽이 -1이다. 두 비탈은 거울상이다.
//! 유리막 뒤의 거울이 늘 달빛을 우물 너머로 보내고 있다. 유리가 막고 선 동안 빛은 거기서 멎는다. 깨지면 건너편 빛추까지 나아가 그쪽 창살을 연다.

use std::sync::LazyLock;

use glam::{Vec2, Vec3};

use super::{CATCH, GALLERY, IN, LAST, ROSE, arc, beside, cross, curve, deck, fixed, grate, lane, line, lock, pane, polar, rail, shell, spot, stairs, stop, turn};
use crate::camera::{View, Way, nearest};
use crate::level::{Level, Look, SwitchKind};
use crate::rooms::Bot;
use crate::rpg::{Event, Skill};
use crate::{Input, World};

/// 이 방의 장치가 기억하는 것.
#[derive(Clone, Default, Debug)]
pub struct Works {
    /// 되던지는 거울 넷이 `Floor::crystal::lamps`에서 시작하는 차례.
    pub first: usize,
    /// 홀의 끝의 장미창을 비췄다: 꺼진 것과, 돌아와서 켜진 것.
    gazed: [bool; 2],
    /// 그 창을 비추는 동안 사람은 서 있다.
    gazing: bool,
    /// 짝의 빛을 기다리며 닫힌 창살 앞에 선 틱.
    wait: u32,
    /// 돌아온 사람이 안쪽 창살의 빗장을 들어 올린 틱.
    pub bar: u32,
    /// 다 올라간 창살들.
    up: Vec<Vec3>,
}

impl Works {
    /// 장미창을 비추는 중이다. 화면에 없는 몸이 문까지 걸어가지 않게 한다.
    pub(crate) fn holds(&self) -> bool {
        self.gazing
    }
}

/// 비탈의 가운데 반지름과 반폭, 우물 쪽 격자의 반지름과 높이, 바깥벽의 안팎.
pub const RAMP: f32 = 14.0;
pub const HALF: f32 = 2.0;
/// 격자는 두 번 뛴 높이보다 1 높다. 낮추면 우물로 뛰어 유리와 창살을 돌아간다.
pub const LATTICE: [f32; 2] = [12.0, 7.0];
pub const WALL: [f32; 2] = [16.4, 17.4];
/// 서쪽 갈래에서 격자가 트인 φ.
pub const OPEN: f32 = 14.0;
/// 유리막과 창살의 높이. 그 위는 홍예의 돌이 막는다.
pub const HIGH: f32 = 5.0;
/// 짝마다 유리막, 거울, 건너편 빛추, 창살의 φ.
pub const PAIRS: [[f32; 4]; 2] = [[30.0, 36.0, 62.0, 67.0], [105.0, 99.0, 147.0, 152.0]];
/// 빛이 꺾이는 데와 빛추의 바닥에서 잰 높이와 반지름.
pub const MIRROR: [f32; 2] = [15.4, 1.3];
pub const EYE: [f32; 2] = [11.6, 1.7];
/// 빛추와 창살의 번호. `LOCKS + 2 * 짝 + (남쪽이면 1)`이다.
pub const LOCKS: usize = 10;
const ORB: usize = 20;
/// 대시를 배우는 자리. `HALL`의 점이다. 배우는 사람의 앞으로 회랑이 비어 있어 화면이 벽에 막히지 않는다.
const LESSON: usize = 9;
/// 짝이 유리를 깨 주지 않으면 이만큼 기다린 다음에 제 빛이 되돌아온다.
const PATIENCE: u32 = 180;
/// `Event::Cue`의 번호: 빗장이 들린다, 안쪽 창살의 추가 떨어진다, 창살이 끝까지 올라 걸린다.
const CUES: u8 = 8 * (GALLERY as u8 + 1);
pub const BOLT: u8 = CUES;
pub const HOIST: u8 = CUES + 1;
pub const HELD: u8 = CUES + 2;
/// 돌아온 쪽에서만 열리는 창살의 번호와 각.
pub const INNER: usize = 21;
pub const BARS: f32 = 7.2;
/// 돌아온 층계의 반폭.
pub const STEP: f32 = 1.5;
/// 빗장이 다 들리는 틱. 그다음에 창살이 오른다.
pub const LIFT: u32 = 40;
/// 돌아온 사람이 나오는 문의 각. 홀의 바깥벽을 따라온 널다리의 끝이다.
pub const NORTH: f32 = 68.0;
/// 층계로 넓은 바닥이 끊긴 각과, 그동안 벽을 따라 남은 좁은 바닥의 바깥 반지름.
pub const CUT: [f32; 2] = [30.0, 47.0];
pub const STRIP: f32 = 19.0;
/// 발코니의 바깥 격자가 높은 데의 끝. 창살을 바깥으로 돌아가지 못할 만큼이고, 그 뒤로는 홀이 보이게 낮다.
pub const TALL: f32 = 14.0;
/// 발코니의 안팎 반지름과 남북 끝의 각.
pub const BALCONY: [f32; 2] = [17.0, 21.0];
/// 돌아온 층계의 밑과 그 앞의 문. 무대의 문과 같은 자리다.
pub const FOOT: Vec3 = Vec3::new(-323.4, 16.0, -10.5);
const DOWN: Vec3 = Vec3::new(-322.0, 16.0, -10.5);

/// 비탈의 높이. 갈래에서는 회랑과, 홍예 앞에서는 발코니와 같은 높이로 편평하다. 비탈의 옆모서리가 턱이 되면 몸이 걸린다.
pub fn height(phi: f32) -> f32 {
    18.0 + 3.0 * ((phi - FORK) / (FLAT - FORK)).clamp(0.0, 1.0)
}

pub fn at(side: f32, phi: f32, r: f32, up: f32) -> Vec3 {
    spot(GALLERY, r, 180.0 - side * phi, height(phi) + up)
}

pub fn group(pair: usize, side: f32) -> usize {
    LOCKS + 2 * pair + usize::from(side < 0.0)
}

/// 서쪽 회랑. 끝이 갈래다.
pub static HALL: LazyLock<Vec<Vec3>> = LazyLock::new(|| curve(&[[-383.0, 11.0], [-376.5, 10.0], [-369.5, 6.2], [-364.5, 1.6], [-360.0, 0.0]].map(|[x, z]| Vec3::new(x, 18.0, z)), 6));

fn ramp(side: f32, r: f32, [from, to]: [f32; 2]) -> Vec<Vec3> {
    let count = ((to - from) / 4.0).ceil() as usize;
    (0..=count).map(|k| at(side, from + (to - from) * k as f32 / count as f32, r, 0.0)).collect()
}

/// 서쪽 문에서 `side`의 비탈을 올라 동쪽 홍예의 한가운데까지.
fn upward(side: f32) -> Vec<Vec3> {
    // 갈래에서 두 길이 차츰 벌어져야 화면이 어느 쪽으로든 부드럽게 따라 돈다.
    let mut road: Vec<Vec3> = HALL.iter().copied().filter(|p| p.x < -364.0).collect();
    road.extend([[-362.5, 0.6 - 0.9 * side], [-360.9, -2.4 * side]].map(|[x, z]| Vec3::new(x, 18.0, z)));
    road.extend(ramp(side, RAMP, [16.0, 172.0]));
    // 홍예의 한가운데를 똑바로 지난 다음에 꺾는다.
    road.extend([[14.2, 5.5 * side], [15.0, 2.2 * side], [16.2, 0.0]].map(|[r, a]| spot(GALLERY, r, a, 21.0)));
    road
}

pub static LINES: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| {
    [1.0, -1.0].map(|side| {
        let mut road = upward(side);
        road.extend([[17.4, -0.8], [18.4, -2.8]].map(|[r, a]| spot(GALLERY, r, a, 21.0)));
        road.extend(arc(GALLERY, 19.0, [-6.0, -22.0], [21.0; 2]));
        line(road)
    }).into()
});
/// 발코니에서 홀의 끝에 켜진 장미창을 마주 보고 내려가는 층계.
pub static STAIR: LazyLock<Vec<Vec3>> = LazyLock::new(|| {
    let mut road = curve(&[spot(GALLERY, 20.2, CUT[1], 21.0), Vec3::new(-329.9, 21.0, -12.2), Vec3::new(-327.0, 21.0, -10.9), FOOT.with_y(21.0)], 5);
    let long: f32 = road.windows(2).map(|p| p[0].distance(p[1])).sum();
    let (mut far, mut last) = (0.0, road[0]);
    for p in &mut road {
        far += p.distance(last);
        last = *p;
        p.y -= 5.0 * far / long;
    }
    road
});
/// 점들을 매끄럽게 이은 길. 그림의 널다리가 쓴다.
pub fn walk(points: &[Vec3]) -> Vec<Vec3> {
    curve(points, 6)
}
/// 북문으로 돌아와 층계를 내려가 무대까지. 안쪽 창살을 지나 처음의 회랑이나 남쪽 발코니로 간 사람도 거기서 층계로 되돌아 나온다.
pub static BACKWARD: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| {
    let mut road = arc(GALLERY, 19.0, [66.0, 52.0], [21.0; 2]);
    road.push(spot(GALLERY, 19.7, 49.0, 21.0));
    let down = || STAIR.iter().copied().chain([DOWN]);
    road.extend(down());
    let round = |mut from: Vec<Vec3>| {
        from.extend([[18.2, -1.5], [19.4, 0.5], [19.4, 5.0]].map(|[r, a]| spot(GALLERY, r, a, 21.0)));
        // 홍예의 옆 창살 뒤에서는 벽에서 떨어져 지난다. 비탈에 선 사람에게 창살 너머의 이 길이 제 길보다 가까우면 창살로 달려든다.
        from.extend(arc(GALLERY, 19.0, [9.0, 25.0], [21.0; 2]));
        from.extend(arc(GALLERY, 18.2, [30.0, 50.0], [21.0; 2]));
        // 넉넉히 돌아야 겨눈 점이 난간 너머의 층계로 질러가지 않는다.
        from.extend([[18.6, 53.0], [19.5, 53.8], [20.1, 51.0]].map(|[r, a]| spot(GALLERY, r, a, 21.0)));
        from.extend(down());
        line(from)
    };
    vec![line(road), round(upward(1.0)), round(upward(-1.0)), round(arc(GALLERY, 19.0, [-24.0, -4.0], [21.0; 2]))]
});
pub static ROAD: LazyLock<&'static [Vec3]> = LazyLock::new(|| &LINES[0][0]);

/// 동쪽 홍예: 걸어 지나는 데의 반각과 트인 데의 반각. 북쪽은 그 사이를 창살이 막아 돌아온 쪽으로 새지 못한다.
pub const ARCH: [f32; 2] = [7.0, 20.0];

/// 갈래의 남쪽 귀퉁이를 메운 바닥의 반지름과 각.
pub const CORNER: [[f32; 2]; 2] = [[15.4, 18.4], [178.0, 196.0]];

/// 여기까지와 여기서부터 편평한 φ.
const FORK: f32 = 16.0;
const FLAT: f32 = 168.0;

/// 층계를 따라 각이 커지는 쪽.
fn along(a: f32) -> Vec3 {
    turn(a) * Vec3::NEG_Z
}

/// 문의 바닥과 방으로 들어가는 쪽.
pub(super) fn out() -> (Vec3, Vec3) {
    (spot(GALLERY, 19.0, -26.0, 21.0), along(-26.0))
}
pub(super) fn back() -> (Vec3, Vec3) {
    (spot(GALLERY, 19.0, NORTH, 21.0), -along(NORTH))
}
pub(super) fn down() -> (Vec3, Vec3) {
    (DOWN, Vec3::NEG_X)
}

pub(crate) fn camps() -> Vec<Vec3> {
    // 이정표는 깊이를 보지 않으므로, 돌아온 것은 둘째 것과 x로 떨어뜨린다.
    vec![Vec3::new(-379.0, 18.0, 10.4), at(1.0, 166.0, RAMP, 0.0), spot(GALLERY, 19.0, 63.0, 21.0)]
}

pub(crate) fn lanterns() -> Vec<Vec3> {
    vec![Vec3::new(-376.4, 18.0, 12.2), at(1.0, 170.0, 15.8, 0.0), spot(GALLERY, 17.9, 57.0, 21.0)]
}

pub(crate) fn lamps() -> Vec<Vec3> {
    // 북쪽 비탈의 끝은 이정표의 등이 밝힌다. 이정표는 두 비탈의 같은 데서 함께 켜진다.
    let ramps = [(1.0, 80.0), (-1.0, 80.0), (-1.0, 164.0)].map(|(side, phi)| at(side, phi, 15.8, 0.0)).into_iter();
    ramps.chain([Vec3::new(-362.6, 18.0, 2.7), spot(GALLERY, 20.5, -20.0, 21.0), FOOT + Vec3::new(0.9, 0.0, 1.9), spot(GALLERY, 15.5, 9.0, 21.0)]).collect()
}

pub(crate) fn level(l: &mut Level) {
    lane(l, &HALL, 2.6);
    // 회랑의 양옆과 등 뒤의 벽. 갈래에서는 우물의 바깥벽으로 이어진다.
    let v = Vec3::new;
    // 남쪽 벽은 비탈로 드는 어귀를 비워 먼저 끝난다.
    for (side, short) in [(3.1, 3), (-3.1, 5)] {
        for pair in beside(&HALL[..HALL.len() - short], side).windows(2) {
            let n = crate::roof::board(l, [pair[0], pair[1]], 0.4, 0.15, Look::Stage);
            (l.blocks[n].center.y, l.blocks[n].half.y) = (21.5, 4.5);
        }
    }
    l.wall(v(-386.0, 17.6, 8.0), v(-382.8, 18.0, 14.2), Look::Stage);
    l.wall(v(-387.0, 17.0, 7.0), v(-386.0, 24.0, 15.0), Look::Stage);
    // 남쪽은 비스듬히 드는 회랑의 벽까지 튼다. 남겨 두면 그 구석에 사람이 걸린다.
    shell(l, GALLERY, WALL, [12.0, 31.0], &[[180.0, 9.0, 25.5], [192.5, 1.0, 25.5], [0.0, ARCH[1], 26.0]]);

    // 회랑의 남쪽 모서리와 비탈 사이에 비는 귀퉁이.
    deck(l, GALLERY, CORNER[0], CORNER[1], 18.0);
    for side in [1.0, -1.0] {
        lane(l, &ramp(side, RAMP, [0.0, 180.0]), HALF);
        rail(l, &ramp(side, LATTICE[0], [OPEN, 176.0]), LATTICE[1]);
    }
    rail(l, &arc(GALLERY, LATTICE[0], [180.0 - OPEN, 180.0 + OPEN], [18.0; 2]), 0.95);
    rail(l, &arc(GALLERY, LATTICE[0], [-5.0, 5.0], [21.0; 2]), LATTICE[1]);
    deck(l, GALLERY, [12.0, 17.2], [-8.0, 8.0], 21.0);
    let [low, high] = CUT;
    deck(l, GALLERY, [16.9, BALCONY[1]], [-32.0, low], 21.0);
    deck(l, GALLERY, [16.9, STRIP], [low, high], 21.0);
    deck(l, GALLERY, [16.9, BALCONY[1]], [high, NORTH + 5.0], 21.0);
    // 낮추면 두 번 뛰고 대시해서 바깥으로 창살을 돌아 층을 건너뛴다.
    rail(l, &arc(GALLERY, BALCONY[1], [-32.0, TALL], [21.0; 2]), LATTICE[1]);
    for low in edges() {
        rail(l, &low, 1.0);
    }
    for side in [1.0, -1.0] {
        // 홍예의 문턱. 비탈과 발코니 사이가 비지 않게 비탈을 따라 오른다.
        lane(l, &ramp(side, 16.5, [180.0 - ARCH[1], 180.0]), 0.6);
        // 남쪽은 홍예의 돌기둥만 막는다. 나가는 길이 그리로 꺾인다.
        let from = if side > 0.0 { ARCH[0] } else { 12.5 };
        rail(l, &arc(GALLERY, (WALL[0] + WALL[1]) / 2.0, [from, ARCH[1]].map(|a| a * side), [21.0; 2]), 5.0);
    }
    lane(l, &STAIR, STEP);
    deck_at(l, FOOT + Vec3::X * 0.8, Vec2::new(4.0, 5.0));
    stop(l, out(), 2.0);
    stop(l, down(), 2.0);
    // 북문의 뒤. 눈은 지나 물러선다.
    rail(l, &[spot(GALLERY, 16.9, NORTH + 2.0, 21.0), spot(GALLERY, BALCONY[1], NORTH + 2.0, 21.0)], LATTICE[1]);

    let base = l.floor_mut().crystal.lamps.len();
    let (mut mirrors, mut returns) = (vec![], vec![]);
    for (n, [glass, mirror, eye, gate]) in PAIRS.into_iter().enumerate() {
        for side in [1.0, -1.0] {
            let middle = (LATTICE[0] + WALL[0]) / 2.0;
            for (phi, half) in [(glass, 2.2), (gate, 2.2)] {
                over(l, at(side, phi, middle, HIGH), 180.0 - side * phi, half);
            }
            pane(l, at(side, glass, middle, 0.0), 180.0 - side * glass, 2.2, HIGH);
            grate(l, group(n, side), at(side, gate, middle, 0.0), 180.0 - side * gate, 2.2, HIGH);
            lock(l, group(n, side), at(side, eye, EYE[0], EYE[1]));
            // 거울의 가운데는 밑동에서 `light::SKIM` 위다.
            let foot = at(side, mirror, MIRROR[0], MIRROR[1] - crate::crystal::light::SKIM);
            let far = at(-side, eye, EYE[0], EYE[1]);
            let from = base + mirrors.len();
            mirrors.push(fixed(moon(n, side), foot, None, (group(n, -side), far)));
            // 건너편 빛추에 달려, 혼자일 때 고개를 들어 제 쪽 빛추로 되던지는 작은 거울.
            returns.push(fixed(foot, far - Vec3::Y * crate::crystal::light::SKIM, Some(from), (group(n, side), at(side, eye, EYE[0], EYE[1]))));
        }
    }
    let first = base + mirrors.len();
    l.floor_mut().glass.gallery.first = first;
    l.floor_mut().crystal.lamps.extend(mirrors.into_iter().chain(returns));

    // 구슬을 단 기둥은 남쪽 벽에 붙어 선다. 그림의 기둥은 구슬에서 늘 이만큼 옆이다.
    let post = crate::roof::ways(crate::roof::START)[1] * 1.1;
    l.switch(SwitchKind::Orb(Skill::Dash), ORB, beside(&HALL, -2.3)[LESSON] + Vec3::Y * 1.4 - post);
    grate(l, INNER, spot(GALLERY, 19.0, BARS, 21.0), BARS, 2.0, HIGH);
    over(l, spot(GALLERY, 19.0, BARS, 21.0 + HIGH), BARS, 2.0);
    // 빗장은 `unbar`가 켠다. 닿으면 켜지는 것(`Touch`)은 창살 너머에서도 손이 닿는다.
    l.switch(SwitchKind::Wedge, INNER, spot(GALLERY, 19.0, BARS + 0.6, 22.3));
    stairs(l, GALLERY, &LINES, IN);
    // 홍예 너머의 홀과 그 끝의 꺼진 장미창을 먼저 보고, 빈 우물을 건너 회랑을 거슬러 등 뒤로 내려온다.
    l.floor_mut().reveals.push((GALLERY, View::glide([v(-332.8, 25.0, 0.18), v(-383.6, 22.4, 11.2)], [v(-237.0, 26.5, 0.0), v(-370.0, 18.6, 6.6)])));
}

/// 돌아온 발코니와 층계의 허리 높이 난간들.
pub fn edges() -> Vec<Vec<Vec3>> {
    let [low, high] = CUT;
    let corner = |a: f32| vec![spot(GALLERY, STRIP, a, 21.0), spot(GALLERY, BALCONY[1], a, 21.0)];
    vec![
        arc(GALLERY, BALCONY[1], [TALL, low], [21.0; 2]),
        corner(low),
        arc(GALLERY, STRIP, [low, high - 4.0], [21.0; 2]),
        arc(GALLERY, BALCONY[1], [high + 1.0, NORTH + 1.0], [21.0; 2]),
        beside(&STAIR[2..], STEP + 0.05),
        // 좁은 바닥 밑으로 들어온 다음에 시작한다. 더 일찍 서면 바닥 위로 솟은 토막에 발이 걸린다.
        beside(&STAIR[3..], -STEP - 0.05),
    ]
}

/// 윗면의 가운데가 `top`인 네모난 바닥.
fn deck_at(l: &mut Level, top: Vec3, wide: Vec2) {
    let half = Vec3::new(wide.x / 2.0, super::THICK / 2.0, wide.y / 2.0);
    l.blocks.push(crate::level::Block { center: top - Vec3::Y * half.y, half, rot: glam::Quat::IDENTITY, look: Look::Stage });
}

/// 유리와 창살 위를 막은 홍예의 돌. 두 번 뛰어도 넘어가지 못한다.
fn over(l: &mut Level, foot: Vec3, a: f32, half: f32) {
    l.blocks.push(crate::level::Block { center: foot + Vec3::Y * 2.0, half: Vec3::new(half, 2.0, 0.35), rot: turn(a), look: Look::Stage });
}

/// 거울에 달빛을 주는 바깥벽의 높은 창. 벽의 칸은 15도마다라 창의 가운데는 거울과 조금 어긋난다.
pub fn moon(pair: usize, side: f32) -> Vec3 {
    at(side, [37.5, 97.5][pair], WALL[0] + 0.3, 4.9)
}

pub(crate) fn step(w: &mut World) {
    teach(w);
    aim(w);
    settle(w);
    let back = w.level.floor_mut().visited[ROSE];
    if back {
        turn_back(w);
    }
    if gaze(w, back) {
        return;
    }
    if !back {
        return cross(w, GALLERY);
    }
    unbar(w);
    // 앞쪽의 이정표를 다시 스쳐도 돌아온 자리에서 이어 한다.
    let camp = &mut w.level.floor_mut().camp;
    *camp = (*camp).max(Some(super::RETURN));
    cross(w, LAST);
}

/// 회랑에서 구슬 앞을 지나는 사람은 어느 벽에 붙어 가도 대시를 배운다. 배우지 못하면 유리를 깰 수 없다.
fn teach(w: &mut World) {
    let past = |p: &crate::Player| p.active() && p.pos.x > HALL[LESSON].x;
    if w.can(Skill::Dash) || !w.players.iter().flatten().any(past) {
        return;
    }
    let Some(orb) = w.level.switches.iter_mut().find(|s| s.group == ORB) else { return };
    orb.on_until = u32::MAX;
    let at = orb.pos;
    w.party.learn(Skill::Dash);
    w.notify(Event::Learned(Skill::Dash), at);
}

/// 홀의 끝의 장미창. 처음에는 홍예를 나선 사람의 앞에서 격자 밖으로 다가가며 꺼진 창을 보고, 돌아와서는 켜진 창에서 발코니로 물러난다.
const GAZE: [View; 2] = [
    View::Rail { run: [Vec3::ZERO; 2], eye: [Vec3::new(-330.6, 25.3, 0.4), Vec3::new(-323.6, 25.0, 0.0)], look: [Vec3::new(-300.0, 25.0, 0.2), Vec3::new(-237.0, 27.2, 0.0)], lens: 36.0 },
    View::Rail { run: [Vec3::ZERO; 2], eye: [Vec3::new(-282.0, 24.0, 1.5), Vec3::new(-325.0, 26.0, -8.0)], look: [Vec3::new(-237.0, 27.6, 0.0); 2], lens: 48.0 },
];
const GAZES: [u32; 2] = [130, 150];

/// 장미창을 비추는 중이면 `true`. 그동안 문은 사람을 데려가지 않는다.
fn gaze(w: &mut World, back: bool) -> bool {
    let n = usize::from(back);
    let here = |p: &crate::Player| { let [r, a] = polar(GALLERY, p.pos); p.active() && if back { r > BALCONY[0] && a > CUT[1] && a < 90.0 } else { r > WALL[0] - 1.0 && !(20.0..340.0).contains(&a) } };
    let here = w.players.iter().flatten().any(here);
    let works = &mut w.level.floor_mut().glass.gallery;
    if !works.gazed[n] && here {
        works.gazed[n] = true;
        // 흔들림이 적은 설정에서는 미끄러지는 화면을 쓰지 않는다.
        works.gazing = !w.calm;
        w.reveal = (!w.calm).then_some((GAZE[n], 0, [GAZES[n] - 1, GAZES[n]]));
    } else if works.gazing && w.reveal.is_none_or(|r| r.1 + 2 >= GAZES[n]) {
        // 창을 보던 눈은 사람보다 앞에 있다. 사람을 뚫고 미끄러지지 않고 등 뒤로 자른다.
        (works.gazing, w.reveal) = (false, None);
        w.cameras.iter_mut().for_each(|c| c.cut = true);
    } else {
        works.gazing &= w.reveal.is_some();
    }
    w.level.floor_mut().glass.gallery.gazing
}

/// 돌아온 사람이 안쪽에 있으면 빗장이 들리고, 다 들리면 창살이 오른다. 처음의 회랑으로 가는 지름길이다.
fn unbar(w: &mut World) {
    let inside = |p: &crate::Player| { let [r, a] = polar(GALLERY, p.pos); p.active() && r > BALCONY[0] && (BARS..NORTH).contains(&a) };
    if w.level.group_on(INNER, w.tick) || w.revealing() || !w.players.iter().flatten().any(inside) {
        return;
    }
    let works = &mut w.level.floor_mut().glass.gallery;
    works.bar += 1;
    let (bar, at) = (works.bar, spot(GALLERY, 19.0, BARS, 22.3));
    if bar == 1 {
        w.notify(Event::Cue(BOLT), at);
    }
    if bar == LIFT {
        w.level.switches.iter_mut().filter(|s| s.group == INNER).for_each(|s| s.on_until = u32::MAX);
        w.notify(Event::Cue(HOIST), at);
    }
}

/// 장미창 방에 들어선 다음부터 이 방의 화면은 돌아오는 길을 본다. 문을 지나는 순간에 이미 바뀌어 있어야 등지고 서지 않는다.
pub(crate) fn turn_back(w: &mut World) {
    let floor = w.level.floor_mut();
    let back = |z: &crate::camera::Zone| matches!(z.view, crate::camera::View::Chase { way: crate::camera::Way::Stairs(lines), .. } if std::ptr::eq(lines.as_ptr(), BACKWARD.as_ptr()));
    if floor.zones.first().is_some_and(back) {
        return;
    }
    let count = floor.zones.len();
    // 북문이 열릴 때 첫 화면이 이미 켜진 창이라야 한다. 처음 들어선 방처럼 비춘다.
    if w.room() == Some(ROSE) {
        let floor = w.level.floor_mut();
        floor.visited[GALLERY] = false;
        floor.reveals.iter_mut().filter(|r| r.0 == GALLERY).for_each(|r| r.1 = GAZE[1]);
    }
    clear(w);
    // 내려가는 층계의 널이 눈과 사람 사이에 들지 않게 더 높은 데서 본다.
    stairs(&mut w.level, GALLERY, &BACKWARD, crate::camera::Shot { up: 4.8, ..IN });
    w.level.floor_mut().zones.rotate_right(1);
    debug_assert_eq!(w.level.floor_mut().zones.len(), count + 1);
    w.cameras.iter_mut().for_each(|c| (c.zone, c.cut) = (None, true));
}

/// 한 바퀴를 돌아온 사람에게는 유리가 모두 깨지고 창살이 모두 올라 있다. `Works`와 깨진 유리는 저장되지 않아, 이어 하면 지름길이 도로 막힌다.
fn clear(w: &mut World) {
    for (n, side) in [(0, 1.0), (0, -1.0), (1, 1.0), (1, -1.0)] {
        if let Some(pane) = panes(&w.level, n, side) {
            w.level.blocks[pane].remove();
        }
        w.level.switches.iter_mut().filter(|s| s.group == group(n, side)).for_each(|s| s.on_until = u32::MAX);
        for g in w.level.gates.iter_mut().filter(|g| g.group == group(n, side)) {
            g.t = 1.0;
            w.level.blocks[g.block].center = g.open;
            w.level.floor.as_mut().expect("층 안이다").glass.gallery.up.push(g.open);
        }
    }
}

/// 창살이 막 다 올라가 걸리는 소리.
fn settle(w: &mut World) {
    let ours = |at: Vec3| w.level.floor.as_ref().is_some_and(|f| f.room(at) == GALLERY);
    let up: Vec<Vec3> = w.level.gates.iter().filter(|g| g.t >= 1.0 && ours(g.closed)).map(|g| g.open).collect();
    let was = std::mem::replace(&mut w.level.floor_mut().glass.gallery.up, up.clone());
    up.into_iter().filter(|at| !was.contains(at)).for_each(|at| w.notify(Event::Cue(HELD), at));
}

/// 혼자이거나 둘이 같은 비탈로 올랐거나 짝이 오래 오지 않으면 되던지는 거울이 고개를 든다. 갈라지면 다시 눕는다.
fn aim(w: &mut World) {
    // 제 유리를 깼는데 짝이 갚지 않아 창살 앞에 선 사람.
    let stuck = |p: &crate::Player| climbing(p.pos).is_some_and(|(phi, side)| PAIRS.iter().enumerate().any(|(n, pair)| (0.0..5.0).contains(&(pair[3] - phi)) && !w.level.group_on(group(n, side), w.tick) && !standing(w, n, side)));
    let stuck = w.players.iter().flatten().any(stuck);
    let works = &mut w.level.floor_mut().glass.gallery;
    works.wait = if stuck { works.wait + 1 } else { 0 };
    let long = works.wait > PATIENCE;
    let sides: Vec<Option<f32>> = w.players.iter().flatten().map(|p| side_of(p.pos)).collect();
    let both = long || w.solo() || sides[0].is_some() && sides.iter().all(|s| *s == sides[0]);
    let first = w.level.floor_mut().glass.gallery.first;
    for lamp in &mut w.level.floor_mut().crystal.lamps[first..first + 4] {
        lamp.angle = lamp.toward(lamp.rests[0]) + if both { 0.0 } else { std::f32::consts::FRAC_PI_2 };
    }
}

/// 갈래에서 20도 넘게 오른 사람의 비탈.
fn side_of(p: Vec3) -> Option<f32> {
    let [r, a] = polar(GALLERY, p);
    let phi = (180.0 - a).abs();
    (r < WALL[0] && r > LATTICE[0] - 1.0 && phi > 20.0).then(|| if a < 180.0 { 1.0 } else { -1.0 })
}

/// 비탈에 선 사람의 φ와 쪽.
fn climbing(p: Vec3) -> Option<(f32, f32)> {
    let [r, a] = polar(GALLERY, p);
    ((LATTICE[0]..WALL[0]).contains(&r) && p.y > 18.0 - CATCH).then(|| if a < 180.0 { (180.0 - a, 1.0) } else { (a - 180.0, -1.0) })
}

/// 앞의 유리는 깨고, 닫힌 창살 앞에서는 기다린다.
pub(crate) fn bot(w: &World, i: usize) -> Option<Input> {
    let p = w.players[i].as_ref()?;
    let b = Bot::new(w, i, p);
    // 돌아온 뒤에는 어디에 있든 층계로 가는 길을 따른다. 둘은 옆으로 비켜서 간다.
    if w.level.floor.as_ref().is_some_and(|f| f.visited[ROSE]) {
        let dir = Way::Stairs(&BACKWARD).dir(b.feet(), p.facing);
        let to = BACKWARD.iter().map(|l| nearest(&l[0], b.feet()).1).min_by(|a, c| a.distance(b.feet()).total_cmp(&c.distance(b.feet())))?;
        let off = b.lane * 0.4 - (b.feet() - to).dot(dir.cross(Vec3::Y));
        return Some(Input { jump: super::leap(w, i, dir), ..b.walk(p.pos + (dir + dir.cross(Vec3::Y) * (off * 0.4).clamp(-0.6, 0.6)) * 8.0) });
    }
    let (phi, side) = climbing(p.pos)?;
    // 홍예의 옆 창살에 걸렸으면 한가운데로 비켜선다.
    if (170.0..175.0).contains(&phi) && polar(GALLERY, p.pos)[0] > 16.0 {
        return Some(b.walk(spot(GALLERY, RAMP, 0.0, 21.0)));
    }
    for (n, [glass, _, _, gate]) in PAIRS.into_iter().enumerate() {
        if (0.0..14.0).contains(&(glass - phi)) && standing(w, n, side) {
            let ahead = at(side, glass + 6.0, RAMP, 0.0);
            let near = (glass - phi).to_radians() * RAMP < 2.4;
            return Some(Input { dash: near && p.dash_ready && !p.held.dash, ..b.walk(ahead) });
        }
        if (0.0..6.0).contains(&(gate - phi)) && !b.on(group(n, side)) {
            return Some(Input::default());
        }
    }
    None
}

/// `n`번 짝의 `side` 쪽 유리가 아직 서 있는지.
pub fn standing(w: &World, n: usize, side: f32) -> bool {
    panes(&w.level, n, side).is_some()
}

fn panes(l: &Level, n: usize, side: f32) -> Option<usize> {
    let at = at(side, PAIRS[n][0], (LATTICE[0] + WALL[0]) / 2.0, HIGH / 2.0);
    l.blocks.iter().position(|b| b.look == Look::Crystal && b.half.y > 0.0 && b.center.distance(at) < 0.1)
}

/// `i`번 사람이 이 방의 선 유리 앞에 왔는지. 화면이 깨는 버튼을 띄운다.
pub fn before_glass(w: &World, i: usize) -> bool {
    let own = w.level.floor.as_ref().is_some_and(|f| f.place == crate::castle::Place::Glass) && w.room() == Some(GALLERY) && w.can(Skill::Dash);
    own && w.players[i].as_ref().filter(|p| p.active()).and_then(|p| climbing(p.pos)).is_some_and(|(phi, side)| (0..PAIRS.len()).any(|n| (0.0..20.0).contains(&(PAIRS[n][0] - phi)) && standing(w, n, side)))
}

/// 앞만 누르는 사람이 여기서 장치를 기다리는지. 유리와 창살 앞이다.
#[cfg(test)]
pub(crate) fn waits(w: &World, i: usize) -> bool {
    let Some((phi, side)) = w.players[i].as_ref().and_then(|p| climbing(p.pos)) else { return false };
    PAIRS.iter().enumerate().any(|(n, [glass, _, _, gate])| {
        (0.0..5.0).contains(&(glass - phi)) && standing(w, n, side) || (0.0..5.0).contains(&(gate - phi)) && !w.level.group_on(group(n, side), w.tick)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::glass::tests::{ALL, run, wake};
    use crate::Input;

    fn break_pane(w: &mut World, n: usize, side: f32) {
        let at = at(side, PAIRS[n][0], (LATTICE[0] + WALL[0]) / 2.0, HIGH / 2.0);
        w.level.blocks.iter_mut().find(|b| b.look == Look::Crystal && b.center.distance(at) < 0.1).unwrap().remove();
    }

    fn stand(w: &mut World, i: usize, side: f32, phi: f32) {
        w.players[i].as_mut().unwrap().seat(at(side, phi, RAMP, crate::RADIUS), Vec3::X);
    }

    /// 선 유리는 빛을 막고, 깨지면 빛이 우물을 건너 건너편 빛추를 채워 그쪽 창살만 연다. 격자와 창살은 빛을 막지 않는다.
    #[test]
    fn a_broken_pane_opens_the_other_side() {
        for (n, side) in [(0, 1.0), (0, -1.0), (1, 1.0), (1, -1.0)] {
            let mut w = wake(&[0, 1], 0, 0.0);
            stand(&mut w, 0, 1.0, 23.0);
            stand(&mut w, 1, -1.0, 23.0);
            assert!(!run(&mut w, 120, |_, _| Input::IDLE, |w| (0..2).any(|n| [1.0, -1.0].iter().any(|s| w.level.group_on(group(n, *s), w.tick)))), "유리가 섰는데 켜졌다");
            break_pane(&mut w, n, side);
            assert!(run(&mut w, 240, |_, _| Input::IDLE, |w| w.level.group_on(group(n, -side), w.tick)), "{n} {side}");
            (0..60).for_each(|_| w.step([Input::IDLE; 2]));
            assert!(!w.level.group_on(group(n, side), w.tick), "둘이 갈라졌는데 제 쪽도 열렸다");
        }
    }

    /// 혼자이거나 둘이 한 비탈로 올랐으면 되던진 빛이 제 쪽도 연다.
    #[test]
    fn the_mirror_answers_whoever_is_alone() {
        for who in ALL {
            let mut w = wake(who, 0, 0.0);
            // 배우는 장면이 끼어들지 않게 한다.
            w.party.learn(Skill::Dash);
            who.iter().for_each(|&i| stand(&mut w, i, 1.0, 23.0));
            break_pane(&mut w, 0, 1.0);
            assert!(run(&mut w, 300, |_, _| Input::IDLE, |w| w.level.group_on(group(0, 1.0), w.tick)), "{who:?}");
            stand(&mut w, who[0], 1.0, 62.0);
            assert!(run(&mut w, 200, |w, i| if i == who[0] { let p = w.players[i].as_ref().unwrap(); Bot::new(w, i, p).walk(at(1.0, 80.0, RAMP, 0.0)) } else { Input::IDLE }, |w| climbing(w.players[who[0]].as_ref().unwrap().pos).is_some_and(|c| c.0 > 74.0)), "창살이 막았다");
        }
    }

    /// 돌아올 길의 창살은 앞에서 열 수 없고, 돌아온 사람이 안쪽에 서면 빗장이 들린 다음에 열린다.
    #[test]
    fn the_inner_bars_open_from_behind_only() {
        let mut w = wake(&[0], 0, 0.0);
        w.players[0].as_mut().unwrap().seat(spot(GALLERY, 19.0, 0.0, 21.5), Vec3::X);
        run(&mut w, 240, |w, i| if i > 0 { Input::IDLE } else { Input { jump: w.tick % 40 < 20, dash: w.tick % 60 < 3, ..Bot::new(w, i, w.players[i].as_ref().unwrap()).walk(spot(GALLERY, 19.0, 25.0, 21.0)) } }, |_| false);
        let p = w.players[0].as_ref().unwrap().pos;
        let a = (polar(GALLERY, p)[1] + 180.0) % 360.0 - 180.0;
        assert!(!w.level.group_on(INNER, w.tick) && a < BARS, "{a} {p}");
        let mut w = wake(&[0], crate::glass::RETURN, 0.0);
        assert!(!run(&mut w, LIFT / 2, |_, _| Input::IDLE, |w| w.level.group_on(INNER, w.tick)), "빗장보다 창살이 먼저 열렸다");
        assert!(run(&mut w, 240, |_, _| Input::IDLE, |w| w.level.group_on(INNER, w.tick)));
        let open = |w: &World| w.level.gates.iter().find(|g| g.group == INNER).unwrap().t >= 1.0;
        assert!(run(&mut w, 300, |_, _| Input::IDLE, open));
        assert!(run(&mut w, 400, |w, i| if i > 0 { Input::IDLE } else { let p = w.players[i].as_ref().unwrap(); let a = polar(GALLERY, p.pos)[1]; Bot::new(w, i, p).walk(if a > CUT[0] - 2.0 { spot(GALLERY, 18.2, a - 8.0, 21.0) } else { spot(GALLERY, 19.0, 1.0, 21.0) }) }, |w| w.players[0].as_ref().unwrap().pos.distance(spot(GALLERY, 19.0, 1.0, 21.5)) < 1.5), "열린 창살을 지나지 못했다");
    }

    /// 홍예를 나선 사람은 앞을 누르고 있어도 문이 데려가기 전에 꺼진 장미창을 끝까지 본다. 돌아와서는 켜진 창을 먼저 본다.
    #[test]
    fn the_window_is_shown_before_the_door_takes_them() {
        for (camp, n) in [(1, 0), (crate::glass::RETURN, 1)] {
            for who in ALL {
                let mut w = wake(who, camp, 0.0);
                w.reveal = None;
                w.level.floor_mut().glass.gallery.gazed = [false; 2];
                let mut shown = 0;
                while w.room() == Some(GALLERY) {
                    w.step([0, 1].map(|i| if w.players[i].is_some() { crate::glass::forward(&w, i) } else { Input::IDLE }));
                    shown += u32::from(w.revealing());
                    assert!(w.time() < 3000, "{camp} {who:?}");
                }
                assert!(shown + 4 >= GAZES[n], "{camp} {who:?} {shown}");
            }
        }
        let w = wake(&[0], 0, 0.0);
        for view in GAZE {
            let View::Rail { eye, .. } = view else { unreachable!() };
            assert!(eye.iter().all(|e| !w.level.blocks.iter().any(|b| b.solid() && b.look == Look::Stage && b.push_out(*e, 0.3).is_some())), "{eye:?}");
        }
    }

    /// 벽에 붙어 가도 구슬을 지나치지 못한다.
    #[test]
    fn nobody_passes_the_orb_without_the_dash() {
        for off in [-2.0, -1.0, 0.0, 1.0, 2.0] {
            let mut w = wake(&[0], 0, 0.0);
            w.reveal = None;
            let road = beside(&HALL, off);
            let ok = run(&mut w, 900, |w, i| if i > 0 { Input::IDLE } else { let p = w.players[0].as_ref().unwrap(); let (n, _) = nearest(&road, p.pos); Bot::new(w, 0, p).walk(road[(n + 2).min(road.len() - 1)]) }, |w| w.players[0].as_ref().unwrap().pos.x > HALL[LESSON + 3].x);
            assert!(ok && w.can(Skill::Dash), "{off}");
        }
    }

    /// 짝이 멎어 있어도 남은 한 사람은 창살 앞에서 오래 기다리지 않는다.
    #[test]
    fn an_idle_partner_holds_nobody() {
        for (idle, from) in [(0, 0), (1, 0), (0, 300), (1, 300), (0, 450), (1, 450)] {
            let mut w = wake(&[0, 1], 0, 0.0);
            let there = |w: &World| { let p = w.players[1 - idle].as_ref().unwrap().pos; polar(GALLERY, p)[0] > BALCONY[0] && p.x > -335.0 };
            assert!(run(&mut w, 60 * 40, |w, i| if i == idle && w.tick > from { Input::IDLE } else { w.bot(i) }, there), "{idle} {from}");
        }
    }

    /// 돌아온 사람이 열린 창살을 지나 발코니와 처음의 비탈 어디에 서든, 앞만 눌러도 봇으로도 층계를 내려가 무대에 든다. 이어 한 사람도 그렇다.
    #[test]
    fn every_place_leads_down_after_the_return() {
        let balcony = [60.0, 50.0, 46.0, 42.0, 36.0, 26.0, 18.0, 10.0, 0.0, -10.0, -24.0].map(|a| spot(GALLERY, 18.2, a, 21.5));
        let ramps = [(1.0, 175.0), (1.0, 120.0), (1.0, 60.0), (1.0, 5.0), (-1.0, 160.0), (-1.0, 90.0)].map(|(side, phi)| at(side, phi, RAMP, crate::RADIUS));
        // 층계 옆의 좁은 바닥에서 바깥 난간에 붙어 선 사람.
        let strip = [33.0, 37.0, 41.0, 41.5, 43.0].map(|a| spot(GALLERY, 18.4, a, 21.5));
        for from in balcony.into_iter().chain(ramps).chain(strip) {
            for auto in [false, true] {
                let mut w = wake(&[0], crate::glass::RETURN, 0.0);
                assert!(run(&mut w, 600, |_, _| Input::IDLE, |w| w.level.gates.iter().all(|g| g.group != INNER || g.t >= 1.0)));
                w.players[0].as_mut().unwrap().seat(from, Vec3::X);
                w.cut_cameras();
                assert!(run(&mut w, 1500, |w, i| if i > 0 { Input::IDLE } else if auto { w.bot(0) } else { crate::glass::forward(w, 0) }, |w| w.room() == Some(crate::glass::STAGE)), "{auto} {:?} -> {:?}", polar(GALLERY, from), polar(GALLERY, w.players[0].as_ref().unwrap().pos));
            }
        }
    }

    /// 유리와 창살은 어느 데서 뛰고, 두 번 뛰고, 대시해도 넘지 못한다. 우물로도 건너편 비탈로도 새지 않는다.
    #[test]
    fn no_leap_passes_a_pane_or_a_grille() {
        for (from, to, wall) in [(16, 30, PAIRS[0][0]), (32, 66, PAIRS[0][3]), (70, 104, PAIRS[1][0]), (108, 150, PAIRS[1][3])] {
            for (k, phi) in (from..to).step_by(5).enumerate() {
                for goal in 0..3 {
                    let mut w = wake(&[0], 1, 0.0);
                    stand(&mut w, 0, 1.0, phi as f32);
                    let dash = PAIRS.iter().all(|p| p[0] != wall);
                    for t in 0..150u32 {
                        let p = w.players[0].as_ref().unwrap();
                        let to = [at(1.0, wall + 8.0, 12.3, 0.0), at(1.0, wall + 8.0, 16.2, 0.0), at(-1.0, wall, RAMP, 0.0)][goal];
                        let input = Input { jump: t % 24 < 12 || (30..50).contains(&t), dash: dash && (t + k as u32 * 3) % 40 < 3, roll: t % 50 > 44, ..Bot::new(&w, 0, p).walk(to) };
                        w.step([input, Input::IDLE]);
                        let p = w.players[0].as_ref().unwrap().pos;
                        let [r, a] = polar(GALLERY, p);
                        assert!(r > LATTICE[0] - 0.2 && a > 180.0 - wall - 1.0 && a < 211.0, "{phi} {goal} {t} {r} {a}");
                    }
                }
            }
        }
    }
}
