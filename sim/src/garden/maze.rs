//! 정원의 엉겅퀴밭. x는 방의 서쪽 끝부터 잰다.
//! 가시로 덮인 마당에 폐허가 섬처럼 떠 있다. 한 사람이 갓털에 매달려 씨앗이 되면 다른 사람이 돌풍으로 밀거나 회오리로 당겨 다음 섬의 잔에 넣는다. 섬마다 일을 바꾼다.
//! 씨앗이 잔에 들면 걸어온 사람의 문이 열리고, 섬마다 1P와 2P의 스킬 한 쌍으로 등불을 켠다: 돌기둥과 회오리, 돌풍과 불씨, 기름과 불씨, 물줄기와 얼리기.
//! 혼자면 제 돌풍에 밀려 난다. 등불 넷이 켜지면 홀씨들이 일어나 온 마당 위로 실어다 준다.

use glam::{Quat, Vec2, Vec3};

use super::{HALVES, MAZE};
use crate::camera::{Shot, View, Way};
use crate::castle::{Mover, Wind};
use crate::current::Current;
use crate::level::{EnemyKind, Lesson, Level, Look, Sign, Switch, SwitchKind};
use crate::rooms::{Bot, bell, plate, slide};
use crate::rpg::{Element, Event};
use crate::spell::Spell;
use crate::{DT, Input, JUMP_SPEED, Player, RADIUS, World};

pub(super) const WIDE: f32 = 170.0;
pub const DEEP: [f32; 2] = [-32.0, 32.0];
/// 가시밭의 바닥. 섬과 둑길은 모두 여기서 솟는다.
pub const BED: f32 = -4.5;
/// 들어서는 자리와 나오는 쪽.
pub(super) const ENTER: (Vec3, Vec3) = (Vec3::new(3.0, 0.0, 12.0), Vec3::X);
/// 끝난 뒤 앞마당으로 나가는 문의 자리와 나오는 쪽.
pub(super) const LEAVE: (Vec3, Vec3) = (Vec3::new(167.0, 0.0, 0.0), Vec3::NEG_X);

const SKY: f32 = 60.0;
/// 성벽 조각과 북쪽 벽의 높이. 카메라가 넘겨다보는 남쪽은 낮다.
const TALL: f32 = 2.2;
const LOW: f32 = 1.0;
/// 문과 둑길의 폭.
pub const DOOR: f32 = 3.4;

// 스위치의 번호. 등불은 저마다 제 섬의 나가는 문과 마지막 바람을 함께 연다.
pub const KEY: usize = MAZE + 1;
pub const CAGE: usize = MAZE + 2;
pub const LAMPS: [usize; 4] = [MAZE + 3, MAZE + 4, MAZE + 5, MAZE + 6];
const PEN: usize = MAZE + 7;
const FIRES: usize = MAZE + 9;
/// 금 간 벽. 스위치는 없고 자동 입력이 길을 가릴 때만 쓴다.
#[cfg(test)]
const CRACK: usize = MAZE + 10;
const WATER: usize = MAZE + 11;
/// 씨앗이 드는 잔. 걸어온 사람의 문을 연다.
pub const CUPS: [usize; 4] = [MAZE + 13, MAZE + 14, MAZE + 15, MAZE + 16];
const HOME: usize = MAZE + 17;

/// 섬의 가운데 x와 z, 반폭, 윗면의 높이. 네 귀퉁이는 `CUT`만큼 비스듬히 잘렸다. 처음과 끝이 드나드는 섬이다.
pub const ISLES: [([f32; 2], [f32; 2], f32); 6] = [
    ([8.0, 12.0], [8.0, 9.0], 0.0),
    ([42.0, -17.0], [12.0, 11.0], 1.0),
    ([64.0, 17.0], [12.0, 11.0], 2.5),
    ([96.0, -17.0], [12.0, 11.0], 1.5),
    ([122.0, 16.0], [13.0, 11.0], 4.0),
    ([158.0, 0.0], [12.0, 10.0], 0.0),
];
pub const CUT: f32 = 4.0;

/// 폐허의 벽. 섬 번호, 두 끝의 x와 z, 섬에서 잰 높이.
pub const WALLS: [(usize, [f32; 4], f32); 74] = [
    // 들머리
    (0, [4.0, 3.0, 12.0, 3.0], LOW), (0, [12.0, 3.0, 16.0, 7.0], LOW), (0, [16.0, 7.0, 16.0, 8.5], LOW), (0, [16.0, 11.9, 16.0, 17.0], LOW),
    (0, [16.0, 17.0, 12.0, 21.0], LOW), (0, [12.0, 21.0, 4.0, 21.0], LOW), (0, [4.0, 21.0, 0.0, 17.0], TALL), (0, [0.0, 7.0, 4.0, 3.0], TALL),
    // 1 우리
    (1, [34.0, -28.0, 50.0, -28.0], 3.4), (1, [50.0, -28.0, 54.0, -24.0], LOW), (1, [54.0, -24.0, 54.0, -22.2], LOW), (1, [54.0, -18.8, 54.0, -10.0], TALL),
    (1, [54.0, -10.0, 50.0, -6.0], LOW), (1, [50.0, -6.0, 38.0, -6.0], LOW), (1, [34.6, -6.0, 34.0, -6.0], LOW), (1, [34.0, -6.0, 30.0, -10.0], LOW), (1, [30.0, -10.0, 30.0, -24.0], TALL), (1, [30.0, -24.0, 34.0, -28.0], 3.4),
    (1, [30.0, -17.0, 33.0, -17.0], TALL), (1, [36.4, -17.0, 54.0, -17.0], TALL), (1, [46.0, -28.0, 46.0, -23.4], TALL), (1, [46.0, -20.0, 46.0, -17.0], TALL),
    // 2 화로
    (2, [62.2, 6.0, 72.0, 6.0], TALL), (2, [72.0, 6.0, 76.0, 10.0], LOW), (2, [76.0, 10.0, 76.0, 11.4], LOW), (2, [76.0, 14.8, 76.0, 24.0], TALL),
    (2, [76.0, 24.0, 72.0, 28.0], LOW), (2, [72.0, 28.0, 56.0, 28.0], LOW), (2, [56.0, 28.0, 52.0, 24.0], TALL), (2, [52.0, 24.0, 52.0, 10.0], 3.4), (2, [52.0, 10.0, 56.0, 6.0], TALL), (2, [56.0, 6.0, 58.8, 6.0], TALL),
    (2, [69.0, 6.0, 69.0, 22.0], TALL), (2, [69.0, 25.4, 69.0, 28.0], LOW), (2, [69.0, 16.0, 70.6, 16.0], TALL), (2, [74.0, 16.0, 76.0, 16.0], TALL),
    // 3 금 간 벽
    (3, [88.0, -28.0, 104.0, -28.0], 3.4), (3, [104.0, -28.0, 108.0, -24.0], LOW), (3, [108.0, -24.0, 108.0, -22.6], LOW), (3, [108.0, -19.2, 108.0, -10.0], TALL), (3, [108.0, -10.0, 104.0, -6.0], LOW),
    (3, [104.0, -6.0, 98.4, -6.0], LOW), (3, [95.0, -6.0, 88.0, -6.0], LOW), (3, [88.0, -6.0, 84.0, -10.0], LOW), (3, [84.0, -10.0, 84.0, -24.0], TALL), (3, [84.0, -24.0, 88.0, -28.0], 3.4),
    (3, [84.0, -18.5, 96.0, -18.5], TALL), (3, [99.0, -18.5, 108.0, -18.5], TALL), (3, [102.0, -28.0, 102.0, -24.5], TALL), (3, [102.0, -21.1, 102.0, -18.5], TALL),
    // 4 물받이
    (4, [118.4, 5.0, 131.0, 5.0], TALL), (4, [131.0, 5.0, 135.0, 9.0], TALL), (4, [131.0, 27.0, 113.0, 27.0], LOW), (4, [113.0, 27.0, 109.0, 23.0], LOW), (4, [109.0, 23.0, 109.0, 9.0], TALL), (4, [109.0, 9.0, 113.0, 5.0], TALL), (4, [113.0, 5.0, 115.0, 5.0], TALL),
    (4, [135.0, 9.0, 135.0, 20.5], TALL), (4, [135.0, 23.0, 131.0, 27.0], LOW), (4, [129.0, 16.5, 129.0, 21.0], TALL), (4, [129.0, 24.4, 129.0, 27.0], LOW),
    (4, [112.8, 16.5, 121.35, 16.5], TALL), (4, [122.65, 16.5, 135.0, 16.5], TALL), (4, [120.95, 16.9, 120.95, 20.0], TALL), (4, [123.05, 16.9, 123.05, 20.0], TALL), (4, [120.95, 20.0, 123.05, 20.0], TALL),
    // 끝
    (5, [150.0, -10.0, 166.0, -10.0], 3.4), (5, [166.0, -10.0, 170.0, -6.0], TALL), (5, [170.0, 6.0, 166.0, 10.0], LOW), (5, [166.0, 10.0, 150.0, 10.0], LOW), (5, [150.0, 10.0, 146.0, 6.0], LOW), (5, [146.0, -6.0, 150.0, -10.0], LOW),
    (5, [158.6, -10.0, 158.6, -1.7], TALL), (5, [158.6, 1.7, 158.6, 10.0], LOW),
];
/// 여닫는 문. 섬 번호, 스위치의 번호, 두 끝의 x와 z.
pub const GATES: [(usize, usize, [f32; 4]); 12] = [
    (1, CUPS[0], [34.6, -6.0, 38.0, -6.0]), (1, PEN, [33.0, -17.0, 36.4, -17.0]), (1, LAMPS[0], [46.0, -23.4, 46.0, -20.0]),
    (2, CUPS[1], [58.8, 6.0, 62.2, 6.0]), (2, FIRES, [69.0, 22.0, 69.0, 25.4]), (2, LAMPS[1], [70.6, 16.0, 74.0, 16.0]),
    (3, CUPS[2], [95.0, -6.0, 98.4, -6.0]), (3, LAMPS[2], [102.0, -24.5, 102.0, -21.1]),
    (4, CUPS[3], [115.0, 5.0, 118.4, 5.0]), (4, WATER, [109.4, 16.5, 112.8, 16.5]), (4, LAMPS[3], [129.0, 21.0, 129.0, 24.4]),
    (5, KEY, [158.6, -1.7, 158.6, 1.7]),
];
/// 섬에서 섬으로 걷는 둑길이 지나는 점.
pub const WAYS: [&[Vec3]; 4] = [
    &[Vec3::new(15.4, 0.0, 10.2), Vec3::new(23.0, 0.2, 7.0), Vec3::new(30.0, 0.6, 1.5), Vec3::new(36.3, 1.0, -3.0), Vec3::new(36.3, 1.0, -6.6)],
    &[Vec3::new(53.4, 1.0, -20.5), Vec3::new(59.0, 1.2, -17.0), Vec3::new(63.0, 1.6, -10.0), Vec3::new(62.5, 2.2, -2.0), Vec3::new(60.5, 2.5, 3.0), Vec3::new(60.5, 2.5, 6.6)],
    &[Vec3::new(75.4, 2.5, 13.1), Vec3::new(83.0, 2.4, 10.0), Vec3::new(89.0, 2.0, 4.0), Vec3::new(94.0, 1.6, -1.0), Vec3::new(96.7, 1.5, -4.0), Vec3::new(96.7, 1.5, -6.6)],
    &[Vec3::new(107.4, 1.5, -20.9), Vec3::new(113.0, 2.0, -17.0), Vec3::new(116.5, 2.8, -9.0), Vec3::new(116.7, 3.6, -1.0), Vec3::new(116.7, 4.0, 5.6)],
];
/// 씨앗이 날 길. 갓털이 핀 자리에서 떠나 잔에서 끝난다.
pub const LINES: [&[Vec2]; 4] = [
    &[Vec2::new(12.0, 6.6), Vec2::new(20.0, -6.0), Vec2::new(27.0, -12.0), Vec2::new(33.0, -12.5)],
    &[Vec2::new(50.0, -24.0), Vec2::new(60.0, -25.0), Vec2::new(69.0, -17.0), Vec2::new(70.5, -4.0), Vec2::new(65.0, 8.8)],
    &[Vec2::new(71.8, 9.6), Vec2::new(77.0, 1.0), Vec2::new(82.0, -6.5), Vec2::new(88.0, -11.6)],
    &[Vec2::new(104.6, -24.0), Vec2::new(115.0, -27.0), Vec2::new(126.0, -19.0), Vec2::new(128.0, -4.0), Vec2::new(121.2, 7.8)],
];
/// 홀마다 씨앗이 내릴 수 있는 마당. 떠난 섬을 뺀 다른 섬 위로는 날지 못한다.
const COURTS: [[f32; 4]; 4] = [[28.0, 43.5, -16.5, -4.0], [57.0, 68.5, 4.0, 30.0], [82.0, 110.0, -18.0, -4.0], [107.0, 137.0, 3.0, 13.5]];
/// 부러진 기둥. 씨앗이 부딪혀 튄다.
pub const POSTS: [[f32; 2]; 5] = [[23.5, -15.0], [16.5, -8.5], [66.0, -24.0], [74.5, -10.0], [121.5, -26.5]];
/// 셋째 홀에서 도는 두 팔. 가운데의 x와 z, 팔의 길이, 도는 빠르기(라디안/초).
pub const ARMS: ([f32; 2], f32, f32) = ([79.0, -2.6], 5.2, 0.7);
/// 넷째 홀에서 씨앗을 높은 섬까지 띄우는 바람.
pub const DRAFTS: [[f32; 2]; 2] = [[121.0, -23.5], [127.6, -7.0]];

/// 등불이 선 자리의 x와 z.
pub const LIGHTS: [[f32; 2]; 4] = [[38.5, -23.4], [72.2, 23.4], [93.5, -23.6], [125.5, 23.4]];
/// 격자 우리 속 두 발판. 돌기둥은 하나뿐이라 다른 하나는 공이 눌러야 한다.
const PLATES: [[f32; 2]; 2] = [[46.0, -15.3], [46.0, -8.9]];
/// 우리 속 적의 집. 꾀어내도 두 발판에 닿지 않고, 격자 밖의 회오리는 닿는다.
const NEST: [f32; 2] = [49.4, -12.1];
/// 나란한 화로의 x와 z. 불씨는 두 개쯤 켜는 동안 첫 불이 꺼지므로, 하나를 켜고 바람으로 옮긴다.
pub const ROW: [[f32; 2]; 5] = [[52.7, 14.4], [52.7, 15.7], [52.7, 17.0], [52.7, 18.3], [52.7, 19.6]];
/// 화로가 걸린 높이. 바닥에서 터진 기름은 닿지 않고, 바람과 불씨는 닿는다.
const HUNG: f32 = 4.0;
const BURN: u32 = 120;
/// 화로를 두른 격자의 북쪽, 남쪽, 동쪽 끝. 사람도 공도 폭발이 닿을 만큼 다가가지 못해, 공이나 돌기둥에 얹은 기름도 닿지 않는다.
const GRATE: [f32; 3] = [10.8, 23.2, 56.3];
/// 금 간 벽의 서쪽과 동쪽 끝.
const SPLIT: [f32; 2] = [96.0, 99.0];
/// 물받이의 x와 z, 그 앞을 오가는 판의 반폭과 양 끝. 판이 비켜서는 때가 짧아 멈춰 세우지 않으면 물이 다시 샌다.
const BASIN: [f32; 2] = [122.0, 18.0];
const SHIELD: f32 = 5.0;
const SWEEP: [f32; 2] = [-3.7, 5.9];

// 씨앗의 비행. 거리는 m, 빠르기는 m/s다.
/// 돌풍이 씨앗에 닿는 거리와 미는 빠르기. 걷는 사람은 바라보는 쪽으로 민다.
pub const BLOW: f32 = 16.0;
const PUSH: f32 = 12.0;
/// 제 돌풍의 되밀림. 짝이 있으면 짝이 부는 것보다 훨씬 약하다.
const KICK: [f32; 2] = [4.0, 11.0];
const RISE: f32 = 3.4;
/// 가만히 두면 이만큼씩 가라앉고, 옆으로 가던 것은 이만큼씩 준다.
const SINK: f32 = 0.8;
const DRAG: f32 = 0.9;
const FASTEST: f32 = 11.0;
/// 회오리가 씨앗을 끌어당기는 거리와 붙드는 높이.
pub const DRAW: f32 = 17.0;
const HELD: f32 = 4.2;
/// 잔이 씨앗을 빨아들이는 거리.
pub const FUNNEL: f32 = 6.6;
/// 길에서 이만큼 벗어나면 되민다. 더 나아가지는 못한다.
const STRAY: [f32; 2] = [8.0, 11.0];
const CEILING: f32 = 10.5;

/// 갓털에 매달려 떠 있는 몸.
#[derive(Clone, Copy, Debug)]
pub struct Seed {
    /// 몇 번째 홀에서 떠났는지.
    pub hole: usize,
    pub vel: Vec3,
    pub age: u32,
}

/// `n`번째 홀에서 씨앗이 되는 사람. 혼자면 누구든 된다.
pub fn rider(n: usize) -> usize {
    1 - n % 2
}

/// `n`번째 홀의 갓털이 핀 자리와 잔의 바닥. 방의 서쪽 끝부터 잰다.
pub fn ends(n: usize) -> [Vec3; 2] {
    let line = LINES[n];
    [(line[0], ISLES[n].2), (line[line.len() - 1], ISLES[n + 1].2)].map(|(p, y)| Vec3::new(p.x, y, p.y))
}

/// 도는 팔 끝의 방향.
pub fn sweep(tick: f32) -> Vec2 {
    Vec2::from_angle(tick * DT * ARMS.2)
}

/// 꺾인 선에서 `p`에 가장 가까운 자리와, 처음부터 그 자리까지의 거리.
fn onto(line: &[Vec2], p: Vec2) -> (Vec2, f32) {
    let (mut best, mut far, mut gone) = (line[0], 0.0, 0.0);
    for w in line.windows(2) {
        let way = w[1] - w[0];
        let t = ((p - w[0]).dot(way) / way.length_squared()).clamp(0.0, 1.0);
        let at = w[0] + way * t;
        if at.distance(p) < best.distance(p) {
            (best, far) = (at, gone + way.length() * t);
        }
        gone += way.length();
    }
    (best, far)
}

/// 꺾인 선을 `far`만큼 간 자리.
fn along(line: &[Vec2], mut far: f32) -> Vec2 {
    for w in line.windows(2) {
        let long = w[0].distance(w[1]);
        if far <= long {
            return w[0].lerp(w[1], (far / long).max(0.0));
        }
        far -= long;
    }
    line[line.len() - 1]
}

fn within([west, east, north, south]: [f32; 4], p: Vec2) -> bool {
    (west..east).contains(&p.x) && (north..south).contains(&p.y)
}

/// `n`번째 홀의 씨앗이 들지 못하는 자리: 잔의 마당 바깥과, 떠난 섬이 아닌 다른 모든 섬.
fn barred(n: usize, p: Vec2) -> bool {
    let over = |&([x, z], [wide, deep], _): &([f32; 2], [f32; 2], f32)| within([x - wide, x + wide, z - deep, z + deep], p);
    ISLES.iter().enumerate().any(|(k, isle)| k != n && over(isle)) && !within(COURTS[n], p)
}

/// 두 점 사이에 세운 벽. `y`는 아래와 위의 높이다.
fn span(l: &mut Level, [a, b]: [Vec2; 2], thick: f32, [low, high]: [f32; 2], look: Look) -> usize {
    let (mid, way) = (a.midpoint(b), b - a);
    let block = l.wall(Vec3::new(mid.x - way.length() / 2.0, low, mid.y - thick / 2.0), Vec3::new(mid.x + way.length() / 2.0, high, mid.y + thick / 2.0), look);
    l.blocks[block].rot = Quat::from_rotation_y(-way.y.atan2(way.x));
    block
}

/// 두 점을 지나는, 윗면이 비스듬한 단. 꺾이는 곳에 틈이 없게 양 끝을 조금 넘긴다.
fn plank(l: &mut Level, a: Vec3, b: Vec3, wide: f32) {
    const DEEP: f32 = 0.9;
    let way = (b - a).normalize();
    let side = way.cross(Vec3::Y).normalize();
    let up = side.cross(way);
    let block = l.wall(Vec3::ZERO, Vec3::new(a.distance(b) + 1.6, DEEP, wide), Look::Stage);
    let b = &mut l.blocks[block];
    b.center = a.midpoint(a + way * (b.half.x * 2.0 - 1.6)) - up * DEEP / 2.0;
    b.rot = Quat::from_mat3(&glam::Mat3::from_cols(way, up, side));
}

/// `at`은 방의 서쪽 끝 x다.
pub(super) fn build(l: &mut Level, at: f32) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(at + x, y, z);
    let p = |x: f32, z: f32| Vec2::new(at + x, z);
    let [north, south] = DEEP;
    l.wall(v(-1.0, BED - 1.0, north), v(WIDE + 1.0, BED, south), Look::Stage);
    l.bramble([at - 1.0, at + WIDE + 1.0], [north, south], BED);
    for (from, to) in [(v(-1.0, BED, north), v(0.0, SKY, south)), (v(WIDE, BED, north), v(WIDE + 1.0, SKY, south)), (v(-1.0, BED, north - 1.0), v(WIDE + 1.0, SKY, north)), (v(-1.0, BED, south), v(WIDE + 1.0, SKY, south + 1.0))] {
        l.wall(from, to, Look::Unseen);
    }
    // 섬은 십자로 겹친 두 상자와, 잘린 귀퉁이를 메우는 비스듬한 상자다.
    for ([x, z], [wide, deep], y) in ISLES {
        let (wide, deep) = (wide + 0.4, deep + 0.4);
        l.wall(v(x - wide, BED, z - deep + CUT), v(x + wide, y, z + deep - CUT), Look::Stage);
        l.wall(v(x - wide + CUT, BED, z - deep), v(x + wide - CUT, y, z + deep), Look::Stage);
        for (sx, sz) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
            let edge = [p(x + sx * wide, z + sz * (deep - CUT)), p(x + sx * (wide - CUT), z + sz * deep)];
            let back = Vec2::new(sx, sz).normalize() * CUT * 0.35;
            span(l, edge.map(|e| e - back), CUT * 0.7, [BED, y - 0.004], Look::Stage);
        }
    }
    for way in WAYS {
        way.windows(2).for_each(|w| plank(l, w[0] + Vec3::X * at, w[1] + Vec3::X * at, DOOR));
    }
    // 등불이 다 켜질 때까지, 걷는 사람은 벽 너머로도 다른 홀로도 넘어가지 못한다. 씨앗은 지난다.
    let mut veils = vec![];
    for (n, [x, z, u, w], high) in WALLS {
        let y = ISLES[n].2;
        span(l, [p(x, z), p(u, w)], 0.8, [y - 0.5, y + high], Look::Stage);
        if (1..5).contains(&n) || x == 158.6 {
            let veil = span(l, [p(x, z), p(u, w)], 0.8, [y + high, SKY], Look::Unseen);
            veils.extend((n < 5).then_some(veil));
        }
    }
    for [x, z, u, w] in [
        [42.0, -28.0, 42.0, -32.0], [52.0, -8.0, 54.0, 8.0], [64.0, 28.0, 64.0, 32.0], [74.0, 8.0, 79.0, -13.0], [79.0, -13.0, 79.0, -32.0],
        [96.0, -28.0, 96.0, -32.0], [106.0, -8.0, 111.0, 7.0], [122.0, 27.0, 122.0, 32.0], [133.0, 7.0, 140.0, -10.0], [140.0, -10.0, 140.0, -32.0],
    ] {
        veils.push(span(l, [p(x, z), p(u, w)], 0.4, [BED, SKY], Look::Unseen));
    }
    // 바람이 나가는 동쪽 끝. 등불을 켜기 전에는 떨어지지도 않게 막는다.
    veils.push(span(l, [p(135.0, 20.5), p(135.0, 23.0)], 0.8, [4.0, SKY], Look::Unseen));
    for (n, group, [x, z, u, w]) in GATES {
        let y = ISLES[n].2;
        let block = span(l, [p(x, z), p(u, w)], 0.6, [y, y + 3.0], Look::Gate(group));
        slide(l, group, block, Vec3::NEG_Y * 3.1, true);
        let veil = span(l, [p(x, z), p(u, w)], 0.8, [y + 3.0, SKY], Look::Unseen);
        veils.extend((n < 5).then_some(veil));
    }
    // 끝 섬의 문설주는 옆의 낮은 벽보다 높다. 나가는 문을 비추는 눈이 그 뒤에 서지 않게 몸을 준다.
    for z in [-2.12, 2.12] {
        l.wall(v(157.85, 0.0, z - 0.42), v(159.35, 4.6, z + 0.42), Look::Stage);
    }
    // 우리의 문은 누르는 동안만 열고, 안의 등불이 나갈 길을 영영 연다. 비추는 동안 때가 멈춰, 공이 스치기만 해도 열리지 않게 한다.
    l.gates.iter_mut().filter(|g| g.group == PEN).for_each(|g| g.latch = false);
    for [x, z] in POSTS {
        l.wall(v(x - 0.9, BED, z - 0.9), v(x + 0.9, 8.5, z + 0.9), Look::Stage);
    }
    let ([x, z], ..) = ARMS;
    l.wall(v(x - 0.7, BED, z - 0.7), v(x + 0.7, 6.4, z + 0.7), Look::Stage);
    for [x, z] in DRAFTS {
        l.floor_mut().winds.push(Wind { pos: v(x, BED, z), radius: 2.6, height: 16.0, group: None, on: true, anyone: false });
    }

    let mut lattice = |l: &mut Level, y: f32, from: [f32; 2], to: [f32; 2], high: f32| {
        l.wall(v(from[0], y, from[1]), v(to[0], y + high, to[1]), Look::Barrier);
        veils.push(l.wall(v(from[0], y + high, from[1]), v(to[0], SKY, to[1]), Look::Unseen));
    };
    // 1 돌기둥과 회오리: 격자 우리에는 스킬과 방울만 닿는다. 굴러 지나가는 공으로는 열리지 않게 발판이 금방 꺼진다.
    let y = ISLES[1].2;
    lattice(l, y, [44.1, -16.6], [44.4, -6.4], TALL);
    for [x, z] in PLATES {
        plate(l, PEN, v(x, y, z), Some(2));
    }
    l.add_nest(EnemyKind::Chaser, v(NEST[0], y + 0.6, NEST[1]), Vec3::Z);
    // 2 돌풍과 불씨
    let y = ISLES[2].2;
    for [x, z] in ROW {
        l.switches.push(Switch { kind: SwitchKind::Brazier, ..bell(FIRES, v(x, y + HUNG, z), Some(BURN)) });
    }
    let [from, to, near] = GRATE;
    lattice(l, y, [near - 0.3, from], [near, to], 4.5);
    lattice(l, y, [52.4, from], [near - 0.3, from + 0.3], 4.5);
    lattice(l, y, [52.4, to - 0.3], [near - 0.3, to], 4.5);
    // 3 기름과 불씨
    let y = ISLES[3].2;
    l.wall(v(SPLIT[0], y, -18.9), v(SPLIT[1], y + TALL, -18.1), Look::Cracked);
    let over = l.wall(v(SPLIT[0], y + TALL, -18.9), v(SPLIT[1], SKY, -18.1), Look::Unseen);
    // 4 물줄기와 얼리기. 물받이는 깊은 벽감에 있어 비스듬히 뿌려도 판을 피할 수 없다.
    let y = ISLES[4].2;
    lattice(l, y, [112.8, 14.0], [133.4, 14.3], TALL);
    lattice(l, y, [112.8, 14.3], [113.1, 16.1], TALL);
    lattice(l, y, [133.1, 14.3], [133.4, 16.1], TALL);
    let [x, z] = BASIN;
    veils.extend([over, l.wall(v(x - 0.65, y + TALL, 16.1), v(x + 0.65, SKY, 19.6), Look::Unseen)]);
    l.floor_mut().garden.veils = veils;
    l.switches.push(Switch { kind: SwitchKind::Basin, ..bell(WATER, v(x, y + 1.2, z), None) });
    let block = l.wall(v(x - SHIELD, y, 14.7), v(x + SHIELD, y + TALL, 15.6), Look::Mover);
    let middle = l.blocks[block].center;
    let [from, to] = SWEEP.map(|off| middle + Vec3::X * off);
    l.floor_mut().movers.push(Mover { block, from, to, period: 260, phase: 0.0, group: None, arm: None, frost: Default::default() });

    // 잔은 씨앗만 켠다. 등불은 나갈 문과 마지막 바람을, 맨 끝의 것은 이 방과 반쪽 열쇠를 함께 끝낸다.
    for (n, group) in CUPS.into_iter().enumerate() {
        l.switch(SwitchKind::Landing, group, ends(n)[1] + v(0.0, 1.6, 0.0));
        let foot = ends(n)[1] + v(0.0, 0.0, 0.0);
        l.wall(foot - Vec3::new(0.8, 0.0, 0.8), foot + Vec3::new(0.8, 1.2, 0.8), Look::Stage);
    }
    for (n, ([x, z], lamp)) in LIGHTS.into_iter().zip(LAMPS).enumerate() {
        l.switch(SwitchKind::Touch, lamp, v(x, ISLES[n + 1].2 + 1.2, z));
        l.switch(SwitchKind::Touch, CAGE, v(x, ISLES[n + 1].2 + 1.2, z));
    }
    // 홀씨 바람: 마지막 섬에서 일어나 지나온 섬들 위를 되짚고, 가운데를 가로질러 끝에 내려놓는다.
    let line = [
        v(131.8, 5.2, 22.0), v(135.4, 5.8, 21.8), v(139.6, 7.6, 18.0), v(141.0, 10.0, 8.0), v(136.0, 12.6, -8.0), v(122.0, 13.6, -19.0), v(100.0, 12.6, -20.0), v(82.0, 12.0, -8.0), v(72.0, 12.0, 8.0),
        v(58.0, 11.6, 16.0), v(44.0, 11.0, 8.0), v(40.0, 11.0, -8.0), v(50.0, 11.6, -18.0), v(66.0, 13.4, -14.0), v(86.0, 14.4, 0.0), v(110.0, 14.0, 4.0), v(130.0, 10.0, 1.0), v(143.0, 5.0, 0.0), v(151.0, 0.6, 0.0),
    ];
    l.current(Current { speed: 16.0, wakes: Some(CAGE), arrive: Some(HOME), ..Current::new(&[&line]) });
    l.switch(SwitchKind::Touch, KEY, v(156.0, 1.2, 0.0));
    l.switch(SwitchKind::Touch, MAZE, v(165.0, 1.2, 0.0));
    l.switch(SwitchKind::Touch, HALVES, v(165.0, 1.2, 0.0));

    let floor = l.floor_mut();
    floor.garden.course = Some(at);
    // 셋씩 놓인 동전은 씨앗이 날기 좋은 길을, 섬의 것은 돌아볼 구석을 알린다.
    floor.coins.extend([(0, 0.35, 4.4), (0, 0.6, 5.0), (1, 0.3, 5.0), (1, 0.6, 5.2), (2, 0.35, 5.6), (2, 0.7, 5.4), (3, 0.3, 6.4), (3, 0.62, 7.6)].map(|(n, part, y)| {
        let long: f32 = LINES[n].windows(2).map(|w| w[0].distance(w[1])).sum();
        let q = along(LINES[n], long * part);
        v(q.x, y, q.y)
    }));
    floor.coins.extend([v(3.0, 1.0, 17.0), v(52.0, 2.0, -12.0), v(67.0, 3.5, 26.0), v(104.0, 2.5, -9.0)]);
    // 이정표는 x와 높이만 맞으면 켜지므로 둑길과 겹치지 않는 자리에 둔다.
    floor.camps.extend([v(5.5, 0.0, 12.0), v(41.6, 1.0, -11.0), v(66.6, 2.5, 19.0), v(91.0, 1.5, -13.0), v(125.0, 4.0, 10.0), v(153.0, 0.0, 4.0), v(162.6, 0.0, 4.2)]);
    for (spot, big) in [(v(4.0, 0.8, 7.5), false), (v(32.5, 1.8, -21.0), false), (v(60.0, 3.3, 25.6), false), (v(74.6, 3.3, 18.0), true), (v(87.0, 2.3, -22.0), false), (v(114.0, 4.8, 24.0), false), (v(133.0, 4.8, 18.2), true), (v(152.0, 0.8, -6.5), false)] {
        l.add_fruit(spot, big);
    }

    // 짝짓기마다 1P와 2P가 쓸 스킬을 나란히 알린다. 홀에서는 부는 사람의 것만 적는다.
    // 남쪽 위에서 내려다보므로 섬의 북쪽 끝에 세운다. 가운데 두면 판이 사람과 문과 씨앗을 가린다.
    let (y1, y2, y3, y4) = (ISLES[1].2 + 3.9, ISLES[2].2 + 3.9, ISLES[3].2 + 3.9, ISLES[4].2 + 3.9);
    let signs = [
        (Some(Lesson::Cast(Element::Earth)), Some(Lesson::Cast(Element::Wind)), v(39.0, y1, -27.4), Vec3::X),
        (Some(Lesson::Cast(Element::Wind)), Some(Lesson::Cast(Element::Fire)), v(53.0, y2, 5.4), Vec3::X),
        (Some(Lesson::Cast(Element::Fire)), Some(Lesson::Cast(Element::Fire)), v(90.4, y3, -27.4), Vec3::X),
        (Some(Lesson::Cast(Element::Water)), Some(Lesson::Cast(Element::Water)), v(127.0, y4, 4.4), Vec3::X),
        (Some(Lesson::Cast(Element::Wind)), None, v(7.0, 3.2, 3.4), Vec3::X),
        (None, Some(Lesson::Cast(Element::Wind)), v(49.4, y1, -27.4), Vec3::X),
        (Some(Lesson::Cast(Element::Wind)), None, v(72.6, y2, 5.4), Vec3::X),
        (None, Some(Lesson::Cast(Element::Wind)), v(102.4, y3, -27.4), Vec3::X),
    ];
    for (one, two, at, across) in signs {
        for (player, lesson, side) in [(0, one, -2.7), (1, two, 2.7)] {
            l.signs.extend(lesson.map(|lesson| Sign { lesson, player, pos: if one.is_some() && two.is_some() { at + across * side } else { at }, across }));
        }
    }
    views(l, at);
}

/// 마당 전체를 한 화면으로 함께 내려다본다. 벌어지면 화면이 물러서므로 씨앗과 부는 사람과 잔이 함께 보인다.
fn views(l: &mut Level, at: f32) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(at + x, y, z);
    let golf = Shot { back: 17.5, up: 15.5, ahead: 4.0, aim: 0.0, lens: 52.0, solid: false };
    l.both(v(-1.0, -20.0, -33.0), v(143.0, SKY, 33.0), View::Chase { way: Way::Line(Vec3::new(0.25, 0.0, -1.0).normalize()), shot: golf });
    // 문은 모두 남쪽 위에서 비춘다. 벽이 촘촘해 멈추는 연출은 벽에 바짝 붙는다.
    for (n, group, [x, z, u, w]) in GATES {
        let spot = v((x + u) / 2.0, ISLES[n].2 + 1.2, (z + w) / 2.0);
        l.beat(group, 70, View::glide([spot + Vec3::new(-2.0, 10.0, 13.0), spot + Vec3::new(1.5, 9.0, 11.0)], [spot, spot]));
    }
    l.shot(v(143.0, -20.0, -33.0), v(WIDE + 1.0, SKY, 33.0), View::Chase { way: Way::Line(Vec3::X), shot: Shot { back: 9.0, up: 5.4, ahead: 5.0, aim: 1.0, lens: 60.0, solid: true } });
    // 첫눈에 타고 날 길을 따라 눈이 미끄러진다.
    l.floor_mut().reveals.push((3, View::glide([v(-6.0, 13.0, 27.0), v(20.0, 9.0, 12.0)], [v(16.0, 1.0, -2.0), v(34.0, 1.0, -14.0)])));
    // 등불이 다 켜지면 홀씨들이 일어나 가는 길을, 건너편 하늘에서 훑는다.
    l.beat(CAGE, 90, View::glide([v(150.0, 24.0, 46.0), v(128.0, 27.0, 48.0)], [v(132.0, 7.0, 14.0), v(100.0, 8.0, -4.0)]));
}

impl World {
    /// 씨앗이 된 사람의 한 틱. 갓털이 핀 자리에 들어서면 씨앗이 되고, 점프하거나 잔에 닿으면 놓는다. 씨앗이면 `true`.
    pub(crate) fn drift(&mut self, i: usize, wish: Vec3) -> bool {
        let Some(at) = self.level.floor.as_ref().and_then(|f| f.garden.course) else { return false };
        let shift = Vec3::X * at;
        let Some(p) = self.players[i].as_ref() else { return false };
        let local = |p: Vec3| Vec2::new(p.x - at, p.z);
        let floor = self.level.floor.as_ref().expect("방 안이다");
        let Some(mut seed) = floor.garden.seeds[i] else {
            let ready = |n: &usize| !self.level.group_on(CUPS[*n], self.tick) && (self.solo() || rider(*n) == i) && (ends(*n)[0] + shift + Vec3::Y * RADIUS).distance(p.pos) < 1.5;
            let hole = (0..4).find(ready).filter(|_| p.adrift == 0 && p.ground.is_some());
            if let Some(hole) = hole {
                self.level.floor_mut().garden.seeds[i] = Some(Seed { hole, vel: Vec3::Y * 5.5, age: 0 });
                let at = p.pos;
                self.notify(Event::Cue(0), at);
            }
            return false;
        };
        let (here, line) = (local(p.pos), LINES[seed.hole]);
        // 이번 틱에 분 바람. 짝이 먼저 움직였으면 벌써 이번 틱의 것이다.
        let blew = |j: usize| self.players[j].as_ref().filter(|q| q.active() && q.cast == Some((Spell::Gust, self.tick - u32::from(j >= i))));
        let mut push = blew(i).map_or(Vec3::ZERO, |q| -q.facing * KICK[usize::from(self.solo())]);
        push += blew(1 - i).filter(|q| (q.pos - p.pos).with_y(0.0).length() < BLOW).map_or(Vec3::ZERO, |q| q.facing * PUSH);
        let puffed = push != Vec3::ZERO;
        seed.age += 1;
        seed.vel += push.with_y(0.0);
        if puffed {
            seed.vel.y = seed.vel.y.max(RISE);
        }
        seed.vel *= Vec3::new(1.0 - DRAG * DT, 1.0, 1.0 - DRAG * DT);
        seed.vel.y += (-SINK - seed.vel.y) * 1.3 * DT;
        let toward = |vel: &mut Vec3, to: Vec3, fast: f32, grip: f32| {
            let off = to - p.pos;
            *vel += (off.normalize_or_zero() * (off.length() * 1.6).min(fast) - *vel) * (grip * DT).min(1.0);
        };
        if floor.winds.iter().any(|w| w.lifts(p.pos)) {
            seed.vel.y = (seed.vel.y + 14.0 * DT).min(5.0);
        }
        // 도는 팔에 맞으면 팔이 가는 쪽으로 튕긴다.
        let ([x, z], long, pace) = ARMS;
        let (off, arm) = (here - Vec2::new(x, z), sweep(self.tick as f32));
        let struck = seed.hole == 2 && off.length() < long && off.perp_dot(arm).abs() < 0.8 && p.pos.y < 6.6;
        if struck {
            let away = arm.perp() * off.dot(arm).signum() * pace.signum() * 6.0 + off.normalize_or_zero() * 2.0;
            (seed.vel.x, seed.vel.z) = (away.x, away.y);
        }
        let cup = ends(seed.hole)[1] + shift + Vec3::Y * 1.9;
        let near = (cup - p.pos).with_y(0.0).length();
        // 잔 곁에서는 회오리보다 잔이 세다.
        if let Some(whirl) = floor.spells.whirl.as_ref().filter(|w| near > FUNNEL && (w.wind.pos - p.pos).with_y(0.0).length() < DRAW) {
            toward(&mut seed.vel, whirl.wind.pos + Vec3::Y * HELD, 8.0, 2.6);
        }
        if near < FUNNEL {
            toward(&mut seed.vel, if near > 2.0 { cup.with_y(cup.y.max(p.pos.y.min(cup.y + 2.4))) } else { cup }, 9.0, 5.0);
        }
        // 길에서 멀어지면 되밀린다.
        let (spot, _) = onto(line, here);
        let stray = (here - spot).length();
        if stray > STRAY[0] {
            let back = (spot - here) / stray * (stray - STRAY[0]) * 9.0 * DT;
            seed.vel += Vec3::new(back.x, 0.0, back.y);
        }
        let flat = seed.vel.with_y(0.0).clamp_length_max(FASTEST);
        seed.vel = flat.with_y(seed.vel.y);

        let mut to = p.pos + seed.vel * DT;
        // 막힌 쪽으로는 더 가지 않고 튕기되, 그 곁을 따라서는 미끄러진다.
        let shut = |q: Vec2| barred(seed.hole, q) || onto(line, q).0.distance(q) > STRAY[1];
        if shut(local(Vec3::new(to.x, 0.0, p.pos.z))) {
            (to.x, seed.vel.x) = (p.pos.x, seed.vel.x * -0.3);
        }
        if shut(local(to)) {
            (to.z, seed.vel.z) = (p.pos.z, seed.vel.z * -0.3);
        }
        // 단단한 바닥에 내려앉은 씨앗은 제 발로 선다.
        let (mut hit, mut settled) = (false, false);
        for b in self.level.blocks.iter().filter(|b| b.look != Look::Unseen) {
            if let Some((n, depth)) = b.push_out(to, RADIUS) {
                to += n * depth;
                settled |= n.y > 0.7 && seed.age > 60;
                let into = seed.vel.dot(n);
                if into < 0.0 {
                    hit |= into < -2.0;
                    seed.vel -= n * into * 1.6;
                }
            }
        }
        if to.y > CEILING {
            (to.y, seed.vel.y) = (CEILING, seed.vel.y.min(0.0));
        }
        let landed = (cup - to).length() < 1.1;
        let (hole, group) = (seed.hole, CUPS[seed.hole]);
        let p = self.players[i].as_mut().expect("위에서 보았다");
        let jumped = p.jump_buffer > 0 && seed.age > 20;
        p.let_go();
        p.pos = to;
        (p.vel, p.ground, p.rolling, p.dash, p.coyote, p.thrown, p.gliding) = (seed.vel, None, false, 0, 0, 0, false);
        (p.jump_rising, p.flung, p.dash_ready, p.air_jump) = (false, [false; 2], true, true);
        if wish.length() > 0.3 {
            p.facing = p.facing.lerp(wish.normalize(), 0.3).normalize_or(wish.normalize());
        }
        let over = landed || jumped || settled;
        if over {
            p.alight(if jumped { seed.vel + Vec3::Y * JUMP_SPEED * 0.8 } else if landed { Vec3::Y * 3.0 } else { Vec3::ZERO });
            p.adrift = 60;
        }
        self.level.floor_mut().garden.seeds[i] = (!over).then_some(seed);
        if landed {
            self.level.switches.iter_mut().filter(|s| s.group == group).for_each(|s| s.on_until = u32::MAX);
            self.notify(Event::Cue(2), ends(hole)[1] + shift + Vec3::Y * 1.6);
        } else if puffed || hit || struck {
            self.notify(Event::Cue(1), to);
        }
        !over
    }
}

/// 방의 한 틱. 이어서 할 때는 깨어난 이정표보다 앞의 홀과 등불을 모두 되살린다.
pub(super) fn step(w: &mut World) {
    let Some(at) = w.level.floor.as_ref().and_then(|f| f.garden.course) else { return };
    let floor = w.level.floor.as_ref().expect("방 안이다");
    let mut lit = vec![];
    if w.time() < 2 && let Some(camp) = floor.camp.map(|c| floor.camps[c].x - at).filter(|x| (0.0..WIDE).contains(x)) {
        for n in (0..4).filter(|n| ISLES[n + 1].0[0] - 12.0 < camp) {
            lit.push(CUPS[n]);
            lit.extend((ISLES[n + 1].0[0] + 13.5 < camp).then_some(LAMPS[n]));
        }
        lit.extend([(145.0, CAGE), (145.0, HOME), (161.0, KEY)].into_iter().filter(|g| camp > g.0).map(|g| g.1));
    }
    // 마당에 뛰어내린 씨앗도 닿은 것이다. 그 마당에는 씨앗만 들 수 있다.
    for (n, group) in CUPS.into_iter().enumerate() {
        let inside = |p: &Player| p.ground.is_some() && (p.pos.y - ISLES[n + 1].2 - RADIUS).abs() < 0.4 && within(COURTS[n], Vec2::new(p.pos.x - at, p.pos.z)) && within(ground(n + 1), Vec2::new(p.pos.x - at, p.pos.z));
        if !w.level.group_on(group, w.tick) && w.players.iter().flatten().any(|p| p.active() && inside(p)) {
            lit.push(group);
        }
    }
    // 등불 곁에는 마지막 바람의 것도 겹쳐 있다.
    let lamp = |s: &Switch| s.group == CAGE && LAMPS.iter().zip(LIGHTS).any(|(g, [x, _])| lit.contains(g) && (s.pos.x - at - x).abs() < 0.1);
    w.level.switches.iter_mut().filter(|s| lit.contains(&s.group) || lamp(s)).for_each(|s| s.on_until = u32::MAX);
    if w.time() < 2 {
        w.level.gates.iter_mut().filter(|g| lit.contains(&g.group)).for_each(|g| g.t = 1.0);
    }
    // 등불을 켠 뒤에 이정표로 돌아온 사람과 늦게 온 짝에게도 우리의 문은 열려 있다.
    if w.level.group_on(LAMPS[0], w.tick) {
        w.level.switches.iter_mut().filter(|s| s.group == PEN).for_each(|s| s.on_until = u32::MAX);
    }
    // 보이지 않는 막은 비출 것이 없어 문으로 여닫지 않는다. 마지막 바람이 지나게 아주 치운다.
    if w.level.group_on(CAGE, w.tick) {
        let veils = std::mem::take(&mut w.level.floor_mut().garden.veils);
        veils.into_iter().for_each(|n| w.level.blocks[n].center.y += 200.0);
    }
    // 물방울에 싸이거나 떠난 사람은 씨앗이 아니다.
    let gone = [0, 1].map(|i| w.players[i].as_ref().is_none_or(|p| !p.active() || !(at..at + WIDE).contains(&p.pos.x)));
    let seeds = &mut w.level.floor_mut().garden.seeds;
    seeds.iter_mut().zip(gone).filter(|s| s.1).for_each(|s| *s.0 = None);
}

/// 섬의 벽 안쪽.
fn ground(n: usize) -> [f32; 4] {
    let ([x, z], [wide, deep], _) = ISLES[n];
    [x - wide + 0.8, x + wide - 0.8, z - deep + 0.8, z + deep - 0.8]
}

/// 지금 풀 홀이나 자물쇠. 넷을 다 지나면 4다.
fn stage(w: &World) -> usize {
    LAMPS.iter().position(|&g| !w.level.group_on(g, w.tick)).unwrap_or(4)
}

pub(super) fn goal(w: &World) -> &'static str {
    let on = |group| w.level.group_on(group, w.tick);
    let n = stage(w);
    match n {
        4 if on(KEY) => "열린 문으로 나가자",
        4 if on(HOME) => "반쪽 열쇠를 쥐자",
        4 => "일어난 홀씨 바람에 몸을 싣자",
        _ if !on(CUPS[n]) && w.solo() => "갓털에 매달려, 가려는 쪽을 등지고 돌풍을 불자",
        0 | 2 if !on(CUPS[n]) => "씨앗이 된 짝을 돌풍으로 밀어 잔에 넣자",
        _ if !on(CUPS[n]) => "씨앗이 된 짝을 회오리로 당겨 잔에 넣자",
        0 if !on(PEN) => "우리 속 두 발판을 함께 누르자",
        1 if !on(FIRES) => "불을 붙이고 바람으로 옮기자",
        2 if !split(w) => "금 간 벽을 터뜨리자",
        3 if !on(WATER) => "판을 멈추고 물받이를 채우자",
        _ => "섬의 등불을 켜자",
    }
}

/// 금 간 벽이 무너졌는지.
fn split(w: &World) -> bool {
    let Some(at) = w.level.floor.as_ref().and_then(|f| f.garden.course) else { return false };
    !w.level.blocks.iter().any(|b| b.look == Look::Cracked && b.half.y > 0.0 && (at..at + WIDE).contains(&b.center.x))
}

/// 들머리에서 마지막 바람까지 걷는 길. 둑길 넷은 사이에 끼워 넣는다.
const TRAIL: [&[[f32; 2]]; 5] = [
    &[[3.0, 12.0], [11.0, 11.0]],
    &[[36.3, -9.0], [34.7, -14.0], [34.7, -20.0], [38.5, -22.0], [43.5, -21.7], [48.5, -21.0]],
    &[[60.5, 9.4], [65.0, 13.0], [66.0, 23.7], [71.0, 23.7], [72.3, 21.0], [72.3, 13.4]],
    &[[96.7, -9.0], [97.5, -14.5], [97.5, -21.5], [94.5, -23.0], [99.5, -22.8], [104.4, -21.4]],
    &[[116.7, 8.6], [111.1, 13.0], [111.1, 18.8], [117.0, 23.5], [125.0, 23.0], [131.8, 22.0]],
];

fn trail() -> Vec<Vec2> {
    let flat = |v: &Vec3| Vec2::new(v.x, v.z);
    TRAIL.iter().enumerate().flat_map(|(n, part)| part.iter().map(|&p| p.into()).chain(WAYS.get(n).into_iter().flat_map(|w| w.iter()).map(flat)).collect::<Vec<Vec2>>()).collect()
}

/// 방 안에 있고 아직 끝내지 않았을 때의 자동 입력. 끝낸 뒤 나가는 것은 `garden::bot`이 한다.
pub(super) fn bot(bot: &Bot, at: f32) -> Input {
    let (p, w) = (bot.p, bot.w);
    let floor = w.level.floor.as_ref().expect("방 안이다");
    let me = Guide { bot, at, foot: Vec2::new(p.pos.x - at, p.pos.z) };
    if let Some(seed) = floor.garden.seeds[bot.i] {
        return if w.solo() { me.drift(seed) } else { Input::default() };
    }
    if p.stream.is_some() {
        return Input::default();
    }
    if me.foot.x > 144.0 {
        // 문은 둘을 함께 옮기므로, 뒤처진 짝이 있으면 끝내지 않고 기다린다.
        let late = w.players.iter().flatten().any(|o| o.pos.x < at + 144.0);
        let x = if !bot.on(KEY) { 156.0 } else if late { 156.6 } else { 165.0 };
        return bot.go(at + x, 0.0, if late { bot.lane * 1.2 } else { 0.0 });
    }
    let n = stage(w);
    if n == 4 {
        // 바람은 동쪽 끝의 입에서만 실린다.
        return if me.foot.distance(Vec2::new(131.8, 22.0)) < 1.2 { me.straight(136.0, 21.8) } else { me.to([131.8, 22.0]) };
    }
    if !bot.on(CUPS[n]) {
        return me.hole(n);
    }
    match n {
        0 if !me.open(PEN) && me.foot.y > -17.4 => me.pen(),
        1 if !me.open(FIRES) => me.fires(),
        2 if !split(w) => me.crack(),
        3 if !me.open(WATER) => me.water(),
        _ => me.to(LIGHTS[n]),
    }
}

/// 섬 사이의 길을 찾는 자동 입력. 자리는 모두 방의 서쪽 끝부터 잰다.
struct Guide<'a> {
    bot: &'a Bot<'a>,
    at: f32,
    foot: Vec2,
}

impl Guide<'_> {
    fn open(&self, group: usize) -> bool {
        self.bot.w.level.gates.iter().any(|gate| gate.group == group && gate.t >= 1.0)
    }

    fn straight(&self, x: f32, z: f32) -> Input {
        self.bot.walk(Vec3::new(self.at + x, 0.0, z))
    }

    /// 걷는 길을 따라 `goal`로 간다. 막힘없이 보이는 가까운 길에 먼저 올라선다.
    fn to(&self, goal: [f32; 2]) -> Input {
        let (goal, trail, level) = (Vec2::from(goal), trail(), &self.bot.w.level);
        let height = |p: Vec2| level.ground_below(Vec3::new(self.at + p.x, 7.0, p.y)).map_or(0.0, |g| 7.0 - g.dist);
        // 길의 토막마다 가장 가까운 자리를 찾아, 벽에 가리지 않는 것 가운데 가까운 것을 고른다.
        let join = |p: Vec2, y: f32| {
            let mut gone = 0.0;
            let spots = trail.windows(2).map(|w| {
                let (spot, far) = onto(w, p);
                gone += w[0].distance(w[1]);
                (spot, gone - w[0].distance(w[1]) + far)
            });
            let up = |q: Vec2, y: f32| Vec3::new(self.at + q.x, y + 0.8, q.y);
            let clear = |s: &(Vec2, f32)| {
                let (from, to) = (up(p, y), up(s.0, height(s.0)));
                !level.blocks.iter().any(|b| b.solid() && !b.look.fleeting() && b.ray(from, to - from).is_some_and(|(t, _)| t < 1.0))
            };
            let mut spots: Vec<_> = spots.collect();
            spots.sort_by(|a, b| a.0.distance(p).total_cmp(&b.0.distance(p)));
            spots.iter().find(|s| clear(s)).or(spots.first()).copied().expect("길이 있다")
        };
        let ((here, from), (there, to)) = (join(self.foot, self.bot.feet().y), join(goal, height(goal)));
        if (to - from).abs() < 1.6 || self.foot.distance(goal) < 1.2 {
            return self.straight(goal.x, goal.y);
        }
        // 길에서 벗어나 있으면 먼저 길로 돌아온다.
        if here.distance(self.foot) > 1.1 {
            return self.straight(here.x, here.y);
        }
        let next = along(&trail, if to > from { (from + 2.4).min(to) } else { (from - 2.4).max(to) });
        let next = if next.distance(there) < 0.1 { next } else { next + (next - self.foot).normalize_or_zero() * 2.0 };
        self.straight(next.x, next.y)
    }

    /// 씨앗이 갈 쪽과, 지금 불어 주어야 하는지.
    fn stroke(&self, seed: Seed, at: Vec3) -> (Vec2, bool) {
        let (line, here) = (LINES[seed.hole], Vec2::new(at.x - self.at, at.z));
        let (_, far) = onto(line, here);
        let left = here.distance(line[line.len() - 1]);
        let way = (along(line, far + 6.0) - here).normalize_or_zero();
        let vel = Vec2::new(seed.vel.x, seed.vel.z);
        let want = way * (left * 1.1).min(8.0);
        let low = at.y < ISLES[seed.hole + 1].2 + 4.2 && seed.vel.y < 0.4;
        let dir = (want - vel).normalize_or(way);
        (dir, left > FUNNEL - 0.6 && ((want - vel).length() > 5.0 || low))
    }

    /// 혼자 나는 씨앗: 갈 쪽을 등지고 돌풍을 분다.
    fn drift(&self, seed: Seed) -> Input {
        let p = self.bot.p;
        let (dir, now) = self.stroke(seed, p.pos);
        let back = Vec3::new(-dir.x, 0.0, -dir.y);
        let turned = p.facing.dot(back) > 0.94;
        let camera = self.bot.w.cameras[self.bot.i];
        Input { stick: Vec2::new(back.dot(camera.right()), back.dot(camera.heading)), ..self.bot.cast(Spell::Gust, now && turned) }
    }

    /// 씨앗이 될 사람은 갓털로 가고, 바람을 부릴 사람은 둑길에서 씨앗을 따라간다.
    fn hole(&self, n: usize) -> Input {
        let w = self.bot.w;
        let [tee, cup] = ends(n);
        let seeds = &w.level.floor.as_ref().expect("방 안이다").garden.seeds;
        // 바람을 부릴 짝이 가까이 온 다음에 뜬다.
        let ready = w.players[1 - self.bot.i].as_ref().is_none_or(|q| Vec2::new(q.pos.x - self.at - tee.x, q.pos.z - tee.z).length() < 14.0);
        if w.solo() || rider(n) == self.bot.i {
            return if self.bot.p.adrift == 0 && ready { self.to([tee.x, tee.z]) } else { self.to(TRAIL[n][TRAIL[n].len() - 1]) };
        }
        let way: Vec<Vec2> = WAYS[n].iter().map(|v| Vec2::new(v.x, v.z)).collect();
        let long: f32 = way.windows(2).map(|w| w[0].distance(w[1])).sum();
        let end = long - 3.6;
        let Some((seed, pos)) = seeds[1 - self.bot.i].zip(w.players[1 - self.bot.i].as_ref().map(|q| q.pos)) else {
            return self.to(along(&way, 1.0).into());
        };
        let (_, near) = onto(&way, Vec2::new(pos.x - self.at, pos.z));
        if rider(n) == 1 {
            let stand = along(&way, near.clamp(1.0, end));
            let (dir, now) = self.stroke(seed, pos);
            if stand.distance(self.foot) > 1.0 {
                return self.to(stand.into());
            }
            let turned = self.bot.p.facing.dot(Vec3::new(dir.x, 0.0, dir.y)) > 0.93;
            let turn = if turned { Input::default() } else { self.straight(self.foot.x + dir.x * 0.5, self.foot.y + dir.y * 0.5) };
            return Input { stick: turn.stick, ..self.bot.cast(Spell::Gust, now && turned) };
        }
        // 씨앗보다 앞서 가 회오리를 세우고, 다 오면 다음 자리로 옮긴다.
        let whirl = w.level.floor.as_ref().and_then(|f| f.spells.whirl.as_ref()).map(|w| Vec2::new(w.wind.pos.x - self.at, w.wind.pos.z));
        let mark = (near + 9.0).min(end);
        let stand = along(&way, mark);
        let done = whirl.is_some_and(|at| if mark == end { at.distance(Vec2::new(cup.x, cup.z)) < FUNNEL - 0.2 } else { onto(&way, at).1 > near + 4.0 });
        if done || stand.distance(self.foot) > 0.8 {
            return self.to(stand.into());
        }
        let goal = if mark == end { Vec2::new(cup.x, cup.z) } else { along(&way, mark + 4.0) };
        self.face(goal, 0.97, self.bot.cast(Spell::Whirl, true))
    }

    /// 격자 우리 속에서 `asleep`인 공이나 깨어 있는 적.
    fn caged(&self, asleep: bool) -> Option<Vec2> {
        let spots = self.bot.w.level.enemies.iter().filter(|e| if asleep { e.ball.is_some() } else { e.alive }).map(|e| Vec2::new(e.pos.x - self.at, e.pos.z));
        spots.into_iter().find(|p| (44.4..54.0).contains(&p.x) && (-17.0..-6.0).contains(&p.y))
    }

    /// 제자리에서 `goal` 쪽으로 돌아섰으면 `then`을 누른다.
    fn face(&self, goal: Vec2, exact: f32, then: Input) -> Input {
        let p = self.bot.p;
        let way = (goal - self.foot).normalize_or_zero();
        let way = Vec3::new(way.x, 0.0, way.y);
        if p.facing.dot(way) > exact { then } else { Input { pick: then.pick, ..self.bot.walk(p.pos + way * 1.5) } }
    }

    fn shoot(&self, goal: Vec2) -> Input {
        self.face(goal, 0.9, Input { attack: true, ..Default::default() })
    }

    /// `stand`에 서서 `goal`을 보고 스킬을 쓴다.
    fn cast(&self, spell: Spell, stand: [f32; 2], goal: [f32; 2]) -> Input {
        if self.foot.distance(stand.into()) > 0.9 {
            return self.to(stand);
        }
        self.face(goal.into(), 0.99, self.bot.cast(spell, true))
    }

    /// `at`에 돌기둥이 서 있는지.
    fn raised(&self, at: [f32; 2]) -> bool {
        let spells = &self.bot.w.level.floor.as_ref().expect("방 안이다").spells;
        spells.pillar.as_ref().is_some_and(|p| Vec2::new(p.foot.x - self.at, p.foot.z).distance(at.into()) < 0.5)
    }

    /// 회오리로 공을 끌어다 한 발판에 놓고, 돌기둥으로 다른 발판을 누른다.
    fn pen(&self) -> Input {
        let ([post, [_, z]], bot) = (PLATES, self.bot);
        let ball = self.caged(true);
        if ball.is_some_and(|b| b.distance(PLATES[1].into()) < 1.4) && bot.casts(Spell::Pillar) {
            return if self.raised(post) { Input::default() } else { self.cast(Spell::Pillar, [41.6, post[1]], post) };
        }
        let whirling = bot.w.level.floor.as_ref().is_some_and(|f| f.spells.whirl.as_ref().is_some_and(|w| (w.wind.pos.x - self.at - 43.0).abs() < 2.0));
        let stand = if bot.casts(Spell::Whirl) { [40.5, z] } else { [41.6, post[1]] };
        match (ball, self.caged(false)) {
            (Some(_), _) if bot.casts(Spell::Whirl) && !whirling => self.cast(Spell::Whirl, stand, PLATES[1]),
            (None, Some(foe)) if self.foot.distance(stand.into()) < 0.9 => self.shoot(foe),
            _ => self.to(stand),
        }
    }

    /// 2P가 불을 붙이면 1P가 바람으로 옮긴다.
    fn fires(&self) -> Input {
        let w = self.bot.w;
        let lit = w.level.switches.iter().any(|s| s.group == FIRES && s.on_until >= w.tick);
        let (spell, stand) = (if lit { Spell::Gust } else { Spell::Ember }, [58.6, ROW[2][1] + self.bot.lane]);
        if self.bot.casts(spell) { self.cast(spell, stand, ROW[2]) } else { self.to(stand) }
    }

    /// 1P가 금 간 벽에 기름을 묻히면 2P가 터뜨린다.
    fn crack(&self) -> Input {
        let wall = [97.5, -18.1];
        let spells = &self.bot.w.level.floor.as_ref().expect("방 안이다").spells;
        let oiled = spells.oils.iter().any(|o| Vec2::new(o.at.x - self.at, o.at.z).distance(wall.into()) < 2.5);
        let spell = if oiled { Spell::Ember } else { Spell::Oil };
        let stand = [97.5 + self.bot.lane, -13.3];
        if self.bot.casts(spell) { self.cast(spell, stand, wall) } else { self.to(stand) }
    }

    /// 2P가 비켜선 판을 얼리면 1P가 물받이를 채운다. 서쪽에서 볼 때 더 오래 트인다.
    fn water(&self) -> Input {
        let (w, bot) = (self.bot.w, self.bot);
        let shield = w.level.floor.iter().flat_map(|f| &f.movers).find(|m| (self.at..self.at + WIDE).contains(&m.from.x)).expect("판이 있다");
        let open = shield.at(w.tick).x - self.at - SHIELD > BASIN[0] + 0.5;
        // 벽감은 앞에서만 보인다.
        let stand = [BASIN[0] + if bot.casts(Spell::Jet) { -0.3 } else { 1.4 }, 12.5];
        match (open, shield.frost.holds(w.tick)) {
            (true, false) if bot.casts(Spell::Frost) => self.cast(Spell::Frost, stand, BASIN),
            (true, true) if bot.casts(Spell::Jet) => self.cast(Spell::Jet, stand, BASIN),
            _ => self.to(stand),
        }
    }
}

/// `players`가 방 하나만 있는 층에 막 들어섰다. 능력과 원소를 모두 배웠다.
#[cfg(test)]
fn start((build, wide, enter): (fn(&mut Level, f32), f32, Vec3), players: &[usize], (camp, lit): (Option<usize>, &[usize])) -> World {
    use crate::castle::Place;
    use crate::rpg::Skill;
    let mut l = Level::rooms(Place::Garden, &[[0.0, wide]], wide);
    build(&mut l, 0.0);
    l.floor_mut().camp = camp;
    l.switches.iter_mut().filter(|s| lit.contains(&s.group)).for_each(|s| s.on_until = u32::MAX);
    let mut w = World::new(l);
    w.party.skills = vec![Skill::WallKick, Skill::DoubleJump, Skill::Beast, Skill::Wind, Skill::Water, Skill::Earth, Skill::Fire];
    for &i in players {
        w.join(i);
        if camp.is_none() {
            let p = w.players[i].as_mut().unwrap();
            p.pos = enter + Vec3::new(i as f32 * 1.4 - 0.7, crate::RADIUS, 0.0);
            p.safe = p.pos;
        }
    }
    w
}

/// 혼자서는 어디에서도 5초 넘게 가만히 기다리지 않는다.
#[cfg(test)]
pub(super) fn never_waits((build, bot, done): (fn(&mut Level, f32), fn(&Bot, f32) -> Input, usize), wide: f32, enter: Vec3) {
    for i in 0..2 {
        let mut w = start((build, wide, enter), &[i], (None, &[]));
        let (mut still, mut most) = (0, (0, Vec3::ZERO));
        while !w.level.group_on(done, w.tick.max(1)) && w.tick < 60 * 240 {
            let mut inputs = [Input::default(); 2];
            if let Some(p) = w.players[i].as_ref().filter(|p| p.active()) {
                inputs[i] = bot(&Bot::new(&w, i, p), 0.0);
            }
            let idle = inputs[i].stick.length() < 0.1 && !inputs[i].spell && !inputs[i].other && !inputs[i].attack;
            w.step(inputs);
            let p = w.players[i].as_ref().unwrap();
            still = if idle && p.pos.distance(p.prev_pos) < 0.02 { still + 1 } else { 0 };
            most = if still > most.0 { (still, p.pos) } else { most };
        }
        assert!(w.level.group_on(done, w.tick), "{i} 끝내지 못했다");
        assert!(most.0 < 300, "{i} {most:?}");
    }
}

/// 방 하나만 있는 층을 `players`가 끝낼 때까지 돌린다. `lit`은 켜 둘 스위치, `flip`은 그 틱에 들어오거나 나갈 사람이다.
#[cfg(test)]
pub(super) fn trial(
    (build, bot, done): (fn(&mut Level, f32), fn(&Bot, f32) -> Input, usize),
    (wide, enter): (f32, Vec3),
    players: &[usize],
    (camp, lit): (Option<usize>, &[usize]),
    flip: Option<(u32, usize)>,
) -> [f32; 2] {
    let mut w = start((build, wide, enter), players, (camp, lit));
    let mut walked = 0.0;
    while w.tick == 0 || !w.level.group_on(done, w.tick) || !w.level.group_on(HALVES, w.tick) {
        let at: Vec<_> = w.players.iter().flatten().map(|p| (p.pos, p.state)).collect();
        assert!(w.tick < 60 * 240, "{players:?} {camp:?} {flip:?}: {at:?} {}", if done == MAZE { goal(&w) } else { super::mill::goal(&w) });
        if let Some((_, i)) = flip.filter(|f| f.0 == w.tick) {
            if w.players[i].is_some() { w.leave(i) } else { w.join(i) }
        }
        let inputs = [0, 1].map(|i| w.players[i].as_ref().filter(|p| p.active()).map_or(Input::default(), |p| bot(&Bot::new(&w, i, p), 0.0)));
        w.step(inputs);
        walked += w.players.iter().flatten().next().map_or(0.0, |p| p.pos.distance(p.prev_pos).min(1.0));
    }
    let seconds = w.tick as f32 / 60.0;
    println!("{players:?} 이정표 {camp:?} {flip:?}: {seconds:.0}초, {walked:.0}m, 떨어짐 {}, 기절 {}", w.falls, w.faints);
    [seconds, walked]
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOM: (fn(&mut Level, f32), fn(&Bot, f32) -> Input, usize) = (build, bot, MAZE);

    #[test]
    fn maze_is_finished_from_every_camp() {
        for players in [&[0][..], &[1], &[0, 1]] {
            for camp in [None].into_iter().chain((0..7).map(Some)) {
                trial(ROOM, (WIDE, ENTER.0), players, (camp, &[]), None);
            }
        }
    }

    /// 자물쇠의 등불 번호와, 여는 문과, 두 스킬.
    const LOCKS: [(usize, usize, [Spell; 2]); 4] = [
        (0, PEN, [Spell::Pillar, Spell::Whirl]),
        (1, FIRES, [Spell::Gust, Spell::Ember]),
        (2, CRACK, [Spell::Oil, Spell::Ember]),
        (3, WATER, [Spell::Jet, Spell::Frost]),
    ];

    fn opened(w: &World, group: usize) -> bool {
        if group == CRACK {
            return w.level.blocks.iter().all(|b| b.look != Look::Cracked || b.half.y == 0.0);
        }
        w.level.gates.iter().any(|g| g.group == group && g.t >= 1.0)
    }

    /// `n`번째 섬의 자물쇠 앞에서 시작한다. 앞의 홀과 등불은 이정표가 되살린다.
    fn before(n: usize, players: &[usize]) -> World {
        start((build, WIDE, ENTER.0), players, (Some(n + 1), &[]))
    }

    /// 짝짓기의 한쪽이라도 쓰지 않으면 혼자서도 둘이서도 그 자물쇠를 지나가지 못한다.
    #[test]
    fn every_lock_needs_both_skills() {
        for (n, group, pair) in LOCKS {
            for players in [&[0][..], &[1], &[0, 1]] {
                for ban in [None, Some(pair[0]), Some(pair[1])] {
                    let mut w = before(n, players);
                    while !opened(&w, group) && w.tick < 60 * 60 {
                        let inputs = [0, 1].map(|i| {
                            let Some(p) = w.players[i].as_ref().filter(|p| p.active()) else { return Input::default() };
                            let input = bot(&Bot::new(&w, i, p), 0.0);
                            let casts = |by: usize| w.element(i).map(|e| Spell::of(e, by)) == ban;
                            Input { spell: input.spell && !casts(i), other: input.other && !casts(1 - i), ..input }
                        });
                        w.step(inputs);
                    }
                    assert_eq!(opened(&w, group), ban.is_none(), "{group} {players:?} {ban:?}");
                }
            }
        }
    }

    /// `at`에 서서 `goal`을 본다.
    fn put(w: &mut World, i: usize, at: [f32; 2], goal: [f32; 2]) {
        let p = w.players[i].as_mut().unwrap();
        let floor = w.level.ground_below(Vec3::new(at[0], 5.8, at[1])).map_or(0.0, |g| 5.8 - g.dist);
        let feet = Vec3::new(at[0], floor + crate::RADIUS, at[1]);
        (p.pos, p.vel, p.ground) = (feet, Vec3::ZERO, Some(Vec3::Y));
        p.facing = (Vec3::new(goal[0], feet.y, goal[1]) - feet).normalize();
    }

    const IDLE: [Input; 2] = [Input::IDLE; 2];

    /// 돌기둥을 번갈아 세우거나, 돌기둥을 세우고 공을 바람으로 굴려도 우리의 문은 열리지 않는다. 적을 꾀어도 발판에 닿지 않는다.
    #[test]
    fn the_pen_does_not_open_for_one_player() {
        for plate in PLATES {
            assert!(Vec2::from(plate).distance(NEST.into()) > crate::ENEMY_LEASH + crate::PLATE_RADIUS);
        }
        let mut w = before(0, &[0, 1]);
        w.heroes[0].element = Element::Earth;
        for t in 0..60 * 30 {
            let plate = PLATES[t / 43 % 2];
            put(&mut w, 0, [41.6, plate[1]], plate);
            w.step([Input { spell: t % 43 == 1, ..Input::IDLE }, Input::IDLE]);
        }
        let pillar = &w.level.floor.as_ref().unwrap().spells.pillar;
        assert!(pillar.is_some() && !opened(&w, PEN), "{pillar:?}");
        for (side, (z, near)) in (0..2).flat_map(|s| (0..19).flat_map(move |z| [-2.5, 0.0, 2.5].map(|n| (s, (-16.0 + z as f32 * 0.5, n))))) {
            let mut w = before(0, &[0, 1]);
            w.level.enemies.retain(|e| e.nest);
            w.level.enemies[0].pos += Vec3::new(-1.5, 0.0, near);
            w.strike(0, crate::rpg::SMASH, true);
            w.heroes[0].element = Element::Earth;
            put(&mut w, 0, [41.6, PLATES[side][1]], PLATES[side]);
            w.step(IDLE);
            w.step([Input { spell: true, ..Input::IDLE }, Input::IDLE]);
            (0..60).for_each(|_| w.step(IDLE));
            w.heroes[0].element = Element::Wind;
            let ball = [w.level.enemies[0].pos.x, w.level.enemies[0].pos.z];
            put(&mut w, 0, [43.5, z], ball);
            w.step([Input { spell: true, ..Input::IDLE }, Input::IDLE]);
            for _ in 0..60 * 6 {
                w.step(IDLE);
                assert!(!opened(&w, PEN), "{side} {z} {near}");
            }
        }
    }

    /// 불씨만 쉬지 않고 쏘면 다섯째를 켜기 전에 첫 불이 꺼진다.
    #[test]
    fn embers_alone_never_light_the_whole_row() {
        let mut w = before(1, &[0, 1]);
        w.level.enemies.clear();
        w.heroes[1].element = Element::Fire;
        w.step(IDLE);
        let mut most = 0;
        for t in 0..60 * 30 {
            let dark = w.level.switches.iter().find(|s| s.group == FIRES && s.on_until < w.tick).map(|s| s.pos);
            let dark = dark.expect("다 켜졌다");
            put(&mut w, 1, [58.0, dark.z], [dark.x, dark.z]);
            w.step([Input::IDLE, Input { spell: t % 2 == 0, ..Input::IDLE }]);
            most = most.max(w.level.switches.iter().filter(|s| s.group == FIRES && s.on_until >= w.tick).count());
        }
        assert!((2..4).contains(&most), "{most}");
    }

    /// 기름을 어디서 던져 셋을 이어 터뜨려도 나란한 화로에는 불이 붙지 않는다. 장화를 신고 돌기둥 위에서 2단으로 뛰어 던져도 같다.
    #[test]
    fn oil_never_lights_the_row() {
        for (boots, high) in [(false, 0.0), (true, 0.0), (true, 3.0), (true, 7.4), (true, 11.0)] {
            for (x, gap, aim) in [60.6, 58.6, 56.8].into_iter().flat_map(|x| [0.0, 1.3, 2.6, 4.0].into_iter().flat_map(move |g| [53.0, 64.0].map(|a| (x, g, a)))) {
                let mut w = before(1, &[0, 1]);
                w.level.enemies.clear();
                if boots {
                    w.party.wares.push(crate::rpg::Ware::Boots);
                }
                w.heroes.iter_mut().for_each(|h| h.element = Element::Fire);
                // 켜 둔 등불의 문을 비추는 동안에는 스킬이 듣지 않는다.
                (0..300).for_each(|_| w.step(IDLE));
                for n in [0.0, -1.0, 1.0] {
                    let z = ROW[2][1] + n * gap;
                    put(&mut w, 0, [x, z], [aim, z]);
                    w.players[0].as_mut().unwrap().pos.y += high;
                    w.step([Input { spell: true, ..Input::IDLE }, Input::IDLE]);
                    (0..40).for_each(|_| w.step(IDLE));
                }
                let oils: Vec<_> = w.level.floor.as_ref().unwrap().spells.oils.iter().map(|o| o.at).collect();
                assert_eq!(oils.len(), 3, "{boots} {high} {x} {gap} {aim}");
                // 폭발이 닿는지만 본다. 불씨가 화로를 먼저 겨누지 않게 기름에 바로 불을 붙인다.
                let tick = w.tick;
                w.level.floor_mut().spells.oils[0].fuse = Some(tick + 4);
                for _ in 0..90 {
                    w.step(IDLE);
                    let lit = w.level.switches.iter().filter(|s| s.group == FIRES && s.on_until >= w.tick).count();
                    assert!(lit == 0 && !opened(&w, FIRES), "장화 {boots} 높이 {high} {x} {gap} {aim}: {oils:?} 폭발이 화로 {lit}개를 켰다");
                }
                assert!(w.level.floor.as_ref().unwrap().spells.oils.is_empty());
            }
        }
    }

    /// 공은 바닥에서도 돌기둥 위에서도 화로 곁에 가지 못한다. 공에 묻힌 기름은 높이 터져 바닥의 기름보다 멀리 닿는다.
    #[test]
    fn no_ball_comes_near_the_row() {
        const STEP: f32 = 0.1;
        let w = before(1, &[0]);
        for y in [3.25, 6.25, 11.5] {
            let at = |(x, z): (i32, i32)| Vec3::new(x as f32 * STEP, y, z as f32 * STEP);
            let free = |s| !w.level.blocks.iter().any(|b| b.push_out(at(s), crate::ball::BALL_RADIUS - 0.01).is_some());
            let mut seen = std::collections::HashSet::from([(640, 170)]);
            let mut next = vec![(640, 170)];
            while let Some((x, z)) = next.pop() {
                for [px, pz] in ROW {
                    let gap = Vec2::new(px - x as f32 * STEP, pz - z as f32 * STEP).length() - crate::ball::BALL_RADIUS;
                    assert!(gap > 3.5, "높이 {y}: ({x}, {z})/10의 공이 화로에서 {gap}");
                }
                let sides = [(x + 1, z), (x - 1, z), (x, z + 1), (x, z - 1)];
                next.extend(sides.into_iter().filter(|&s| s.0 > 520 && s.0 < 690 && s.1 > 60 && s.1 < 280 && free(s) && seen.insert(s)));
            }
            assert!(seen.contains(&(580, 80)) && seen.contains(&(580, 260)), "높이 {y}");
        }
    }

    /// 판을 얼리지 않으면, 틱마다 가장 잘 보이는 자리로 옮겨 다니며 뿌려도 물받이가 차지 않는다.
    #[test]
    fn the_basin_never_fills_behind_a_moving_shield() {
        const TICKS: usize = 260 * 2;
        let mut wet = [false; TICKS];
        for (x, z, aim) in (0..18).flat_map(|x| [6.5, 9.0, 11.5, 13.4].into_iter().flat_map(move |z| [-1.2, 0.0, 1.2].map(|a| (113.5 + x as f32, z, a)))) {
            let mut w = before(3, &[0, 1]);
            w.level.enemies.clear();
            w.heroes[0].element = Element::Water;
            let basin = w.level.switches.iter().position(|s| s.kind == SwitchKind::Basin).unwrap();
            for wet in &mut wet {
                put(&mut w, 0, [x, z], [BASIN[0] + aim, BASIN[1]]);
                w.level.switches[basin].fill = 10;
                w.step([Input { spell: true, ..Input::IDLE }, Input::IDLE]);
                *wet |= w.level.switches[basin].fill > 10;
            }
        }
        let (mut fill, mut most) = (0i32, 0);
        for wet in wet.iter().chain(&wet) {
            fill = (fill + if *wet { 2 } else { -1 }).max(0);
            most = most.max(fill);
        }
        assert!(most > 0 && most < crate::spell::BASIN as i32 - 10, "{most}");
    }

    #[test]
    fn joining_or_leaving_never_blocks_the_maze() {
        for tick in (100..4900).step_by(400) {
            for (players, i) in [(&[0, 1][..], 0), (&[0, 1], 1), (&[0], 1), (&[1], 0)] {
                trial(ROOM, (WIDE, ENTER.0), players, (None, &[]), Some((tick, i)));
            }
        }
    }

    fn seed(w: &World, i: usize) -> Option<Seed> {
        w.level.floor.as_ref().unwrap().garden.seeds[i]
    }

    /// 아는 스킬을 다 써도 걸어서는 잔에 닿지 못한다: 둑길과 섬 어디에서 뛰고 활공하고 짝의 돌풍에 날려도 마당에 들지 못하고, 앞의 홀로도 넘어가지 못한다.
    #[test]
    fn only_a_seed_reaches_the_cup() {
        for n in 0..4 {
            for (k, spot) in WAYS[n][..WAYS[n].len() - 1].iter().copied().chain([ends(n)[0] + Vec3::new(1.8, 0.0, 1.8)]).enumerate() {
                for turn in 0..16 {
                    let dir = Vec2::from_angle(turn as f32 * std::f32::consts::TAU / 16.0);
                    for blown in [false, true] {
                        let mut w = start((build, WIDE, ENTER.0), &[0, 1], ((n > 0).then_some(n), &[]));
                        w.level.enemies.clear();
                        w.party.wares.push(crate::rpg::Ware::Boots);
                        w.level.switches.iter_mut().filter(|s| n > 0 && s.group == LAMPS[n - 1]).for_each(|s| s.on_until = u32::MAX);
                        w.step(IDLE);
                        w.heroes[0].element = Element::Wind;
                        let feet = [spot.x, spot.z];
                        put(&mut w, 1, feet, [spot.x + dir.x, spot.z + dir.y]);
                        w.players[1].as_mut().unwrap().adrift = 600;
                        let back = [spot.x - dir.x * 0.6, spot.z - dir.y * 0.6];
                        put(&mut w, 0, back, feet);
                        for t in 0..200 {
                            let camera = w.cameras[1];
                            let way = Vec3::new(dir.x, 0.0, dir.y);
                            let stick = Vec2::new(way.dot(camera.right()), way.dot(camera.heading));
                            // 두 번 뛰고 내려오기 시작하면 활공한다.
                            let one = Input { spell: blown && t == 12, ..Input::IDLE };
                            w.step([one, Input { stick, jump: t % 24 > 2 && t < 60, special: t > 60, ..Input::IDLE }]);
                            if w.players[1].as_ref().is_none_or(|p| !p.active()) {
                                break;
                            }
                        }
                        assert!(!w.level.group_on(CUPS[n], w.tick), "{n} {k} {spot} {dir} {blown}: 씨앗이 아닌 사람이 잔을 켰다");
                        let p = w.players[1].as_ref().unwrap();
                        let past = p.active() && p.ground.is_some() && p.pos.y > BED + 1.0 && WAYS.iter().skip(n + 1).flat_map(|w| w.iter()).any(|v| v.distance(p.pos) < 3.0);
                        assert!(!past, "{n} {k} {spot} {dir} {blown}: 다음 홀로 넘어갔다 {}", p.pos);
                    }
                }
            }
        }
    }

    /// 씨앗은 부는 쪽으로 밀리고 당기는 쪽으로 끌리고, 가만두면 가시밭에 닿아 떠난 섬으로 되돌아온다.
    #[test]
    fn a_seed_is_blown_drawn_and_sinks() {
        let board = |n: usize, players: &[usize]| {
            let mut w = start((build, WIDE, ENTER.0), players, ((n > 0).then_some(n), &[]));
            w.step(IDLE);
            let i = if players.len() == 1 { players[0] } else { rider(n) };
            let tee = ends(n)[0];
            put(&mut w, i, [tee.x, tee.z], [tee.x + 1.0, tee.z]);
            (0..2).for_each(|_| w.step(IDLE));
            assert!(seed(&w, i).is_some(), "{n} {players:?}");
            (w, i)
        };
        // 떠밀리면 부는 쪽으로 10m 넘게 간다.
        let (mut w, i) = board(0, &[0, 1]);
        w.heroes[0].element = Element::Wind;
        put(&mut w, 0, [13.6, 12.0], [15.0, 2.0]);
        let from = w.players[i].as_ref().unwrap().pos;
        w.step([Input { spell: true, ..Input::IDLE }, Input::IDLE]);
        let before = seed(&w, i).unwrap().vel.length();
        assert!(before > 9.0, "{before}");
        (0..90).for_each(|_| w.step(IDLE));
        let at = w.players[i].as_ref().unwrap().pos;
        assert!((from.z - at.z) > 7.0, "{from} {at}");
        // 짝이 몰라 하는 동안에는 가라앉고, 떠난 섬에서 다시 선다.
        let safe = w.players[i].as_ref().unwrap().safe;
        for _ in 0..60 * 20 {
            w.step(IDLE);
            if w.players[i].as_ref().unwrap().ground.is_some() {
                break;
            }
        }
        let p = w.players[i].as_ref().unwrap();
        assert!(w.falls == 1 && p.pos.distance(safe) < 4.0 && seed(&w, i).is_none(), "{} {} {safe}", w.falls, p.pos);
        // 회오리는 멀리서도 끌어온다.
        let (mut w, i) = board(1, &[0, 1]);
        w.heroes[1].element = Element::Wind;
        put(&mut w, 1, [59.0, -17.0], [62.0, -12.0]);
        w.step([Input::IDLE, Input { spell: true, ..Input::IDLE }]);
        let whirl = w.level.floor.as_ref().unwrap().spells.whirl.as_ref().unwrap().wind.pos;
        (0..180).for_each(|_| w.step(IDLE));
        let at = w.players[i].as_ref().unwrap().pos;
        assert!((at - whirl).with_y(0.0).length() < 2.0, "{at} {whirl}");
        // 짝이 없으면 제 돌풍의 되밀림이 훨씬 세다.
        for (players, least, most) in [(&[1][..], 9.0, 12.0), (&[0], 9.0, 12.0)] {
            let (mut w, i) = board(0, players);
            w.heroes[i].element = Element::Wind;
            let facing = w.players[i].as_ref().unwrap().facing;
            let press = Input { spell: i == 0, other: i == 1, ..Input::IDLE };
            w.step([press; 2]);
            w.step(IDLE);
            let vel = seed(&w, i).unwrap().vel;
            assert!((least..most).contains(&-vel.dot(facing)), "{vel} {facing}");
        }
    }

    /// 아무 데로나 밀어도 다른 섬이나 앞의 홀에는 내리지 못한다.
    #[test]
    fn seeds_never_leave_their_hole() {
        for n in 0..4 {
            for turn in 0..24 {
                let mut w = start((build, WIDE, ENTER.0), &[1], ((n > 0).then_some(n), &[]));
                w.step(IDLE);
                w.heroes[1].element = Element::Wind;
                let tee = ends(n)[0];
                put(&mut w, 1, [tee.x, tee.z], [tee.x + 1.0, tee.z]);
                let dir = Quat::from_rotation_y(turn as f32 * std::f32::consts::TAU / 24.0) * Vec3::X;
                for t in 0..60 * 14 {
                    let camera = w.cameras[1];
                    // 가끔 쪽을 바꾸고, 끝에는 손을 놓는다.
                    let dir = Quat::from_rotation_y((t / 160) as f32 * 1.3) * dir;
                    let stick = Vec2::new(dir.dot(camera.right()), dir.dot(camera.heading));
                    w.step([Input::IDLE, Input { stick, other: t % 44 == 1, jump: t > 60 * 13, ..Input::IDLE }]);
                    let p = w.players[1].as_ref().unwrap();
                    let at = Vec2::new(p.pos.x, p.pos.z);
                    if seed(&w, 1).is_some() {
                        assert!(!barred(n, at), "{n} {turn} {t} {at}");
                    } else if p.active() && p.ground.is_some() && p.pos.y > BED + 1.0 {
                        let near = |v: &Vec3| v.distance(p.pos) < 2.5;
                        assert!(!WAYS.iter().skip(n + 1).flat_map(|w| w.iter()).any(near), "{n} {turn} {at}: 앞의 둑길에 내렸다");
                    }
                }
            }
        }
    }

    /// 혼자서는 5초 넘게 서서 기다리지 않는다.
    #[test]
    fn nobody_alone_waits_long() {
        never_waits((build, bot, MAZE), WIDE, ENTER.0);
    }
}
