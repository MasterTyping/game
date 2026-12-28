//! 돌아가는 길. 배운 것을 달리며 다시 쓴다.
//!
//! 사슬에 매달려 배처럼 흔들리는 돌판 넷, 공을 타고 지나는 가시 둑길, 쓰러져 구르는 탑 셋, 그리고 저절로 뒤집히는 본당이다.
//! 첫째 탑은 찍은 쪽으로 구르고, 둘째는 제멋대로 구르는 것을 덩굴로 매거나 찍어서 붙들며, 셋째는 둘이 함께 찍어야 구른다. 금빛 문이 바닥에 오면 지나간다.
//! 본당은 멎지 않는다. 지금 바닥인 면을 달리고, 뚫린 데는 뛰어넘는다. 화면이 바닥보다 늦게 따라 기운다.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_3, PI, TAU};

use glam::{Quat, Vec2, Vec3};

use super::layout::{PIT, SKY, SPANS, WAY, blade, coins, sealed, stone, unseen};
use super::slam::{self, CATCH, CREAK, LOOSE, SLAM, SNAG};
use crate::camera::{BEHIND, FOLLOW, Pose, Shot, View, Way};
use crate::castle::DOOR_HEIGHT;
use crate::level::{Block, EnemyKind, Hook, Level, Look, Switch, SwitchKind};
use crate::rooms::bell;
use crate::rpg::{Element, Event};
use crate::turn::Motion;
use crate::works::Deed;
use crate::{Player, RADIUS, World};

/// 방의 북쪽과 남쪽을 막은 허공의 벽.
const FAR: f32 = 16.0;
/// 둑길의 반쪽 너비.
pub const BRINK: f32 = 6.0;

/// 흔들리는 돌판: 길의 처음과 끝. 가로로 `RAFT`만큼 넓다.
pub const RAFTS: [[Vec3; 2]; 4] = [
    [Vec3::new(14.7, 14.0, -1.0), Vec3::new(29.2, 11.1, 4.0)],
    [Vec3::new(36.7, 11.0, 4.4), Vec3::new(47.5, 8.1, 1.4)],
    [Vec3::new(58.5, 8.0, 1.0), Vec3::new(72.8, 4.2, -4.0)],
    [Vec3::new(80.2, 4.0, -4.6), Vec3::new(89.2, 0.1, -0.8)],
];
pub const RAFT: f32 = 4.3;
/// 돌판이 한쪽으로 가장 많이 기우는 각도와, 한 번 흔들리는 틱.
const ROCK: f32 = 0.19;
const SWAY: u32 = 380;
/// 돌판 사이에서 구덩이에 박혀 선 둥근 기둥의 머리와 반지름.
pub const PIERS: [Vec3; 2] = [Vec3::new(33.0, 11.0, 4.6), Vec3::new(76.5, 4.0, -4.9)];
pub const PIER: f32 = 3.3;
/// 멎어 있는 돌바닥: x의 범위, 북쪽과 남쪽 끝, 윗면의 높이.
pub const SHELVES: [([f32; 2], [f32; 2], f32); 2] = [([0.0, 14.2], [-7.6, 5.0], 14.0), ([48.0, 58.0], [-4.4, 6.4], 8.0)];
/// 불과 바람이 막은 두 문루의 발치.
pub const GATES: [(Vec3, Element); 2] = [(Vec3::new(53.0, 8.0, 1.0), Element::Fire), (Vec3::new(100.0, 0.0, 0.0), Element::Wind)];
/// 문루의 문과, 두 탑의 바깥까지와 꼭대기.
const DOOR: f32 = 2.1;
const TOWER: [f32; 2] = [5.2, 10.6];

/// 쓰러진 탑의 굴대에서 바닥까지와 길이, 탑마다 서쪽 끝과 바닥의 높이.
pub const REACH: f32 = 5.6;
pub const LONG: f32 = 27.4;
pub const TOWERS: [Vec2; 3] = [Vec2::new(198.0, 0.0), Vec2::new(236.4, 2.4), Vec2::new(274.8, 4.8)];
/// 탑마다 처음에 금빛 문이 있는 면. 밑의 면이 0이고 60도씩이다.
pub const HOLES: [&[i32]; 3] = [&[1, 5], &[0, 2, 4], &[1, 5]];
/// 금빛 문의 반폭과 높이. 그 동쪽의 멎은 벽에도 같은 자리가 뚫려 있다.
pub const HOLE: [f32; 2] = [1.6, 3.0];
/// 탑 사이의 층계참: x의 범위와 서쪽과 동쪽의 높이. 비탈은 가운데 5m다.
pub const LANDINGS: [([f32; 2], [f32; 2]); 3] = [([225.4, 236.0], [0.0, 2.4]), ([263.8, 274.4], [2.4, 4.8]), ([302.2, 314.0], [4.8, 4.8])];
/// 층계참의 반쪽 너비.
pub const LEDGE: f32 = 5.0;

/// 본당의 바닥이 반듯할 때의 높이, 굴대에서 면까지, 굴대의 높이.
pub const BASE: f32 = 4.8;
pub const HALF: f32 = 7.0;
pub const HUB: f32 = BASE + HALF;
/// 본당의 세 토막이 시작하는 x. 저마다 `BAY` 네 칸이고, 사이에는 멎은 홍예가 선다.
pub const NAVES: [f32; 3] = [314.4, 341.4, 368.4];
pub const BAY: f32 = 5.5;
/// 토막마다, 면마다 뚫린 칸.
pub const GAPS: [[usize; 4]; 3] = [[1, 0, 2, 1], [0, 2, 1, 3], [2, 1, 3, 0]];
/// 멎은 홍예의 바닥과 마지막 길: x의 범위와 반쪽 너비.
pub const ARCHES: [([f32; 2], f32); 3] = [([336.8, 341.0], 4.0), ([363.8, 368.0], 4.0), ([390.8, 430.0], 3.6)];

/// 첫째와 셋째 탑이 멎으면 켜지는 번호.
pub const RELAY: [usize; 2] = [23, 24];

/// 도는 벌의 값 0과 1 사이의 각도. 양쪽으로 두 바퀴까지 적고, 반 바퀴를 넘으면 똑같은 자리로 되감는다.
const SPAN: f32 = 2.0 * TAU;
const PULL: f32 = 0.0006;
/// 찍었을 때 틱마다 도는 가장 큰 각도.
const MOST: f32 = 0.017;
/// 둘째 탑과 본당이 저절로 구르는 빠르기. 금빛 문은 4초마다, 새 바닥은 7초마다 온다.
const WILD: f32 = FRAC_PI_3 / 120.0;
const ROLL: f32 = FRAC_PI_2 / 420.0;
/// 찍어서 붙든 것이 멎어 있는 틱.
const JAM: [u32; 2] = [300, 150];
/// 화면이 가장 많이 기우는 각도와, 본당의 바닥을 따라가는 빠르기.
const BANK: f32 = 0.2;
const LAG: f32 = 0.022;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    /// 찍은 쪽으로 한 면씩 구른다.
    Still,
    /// 저절로 구른다. 매거나 찍으면 금빛 문이 밑에 온 채로 멎는다.
    Wild,
    /// 둘이 함께 찍어야 구른다. 혼자면 한 번으로 된다.
    Heavy,
    /// 저절로 구르는 본당.
    Nave,
}

#[derive(Clone, Debug)]
pub struct Roll {
    pub set: usize,
    pub at: Vec3,
    pub kind: Kind,
    pub angle: f32,
    speed: f32,
    /// 멎을 각도. 없으면 저절로 구른다.
    goal: Option<f32>,
    /// 찍어서 붙든 것이 풀리는 틱.
    held: u32,
    /// 사람마다 마지막으로 찍은 틱.
    pub hits: [Option<u32>; 2],
    lamp: Option<usize>,
    /// 첫 고리의 번호와, 구르기 전의 자리들.
    ring: usize,
    hooks: Vec<Vec3>,
}

#[derive(Clone, Default, Debug)]
pub struct Road {
    pub rolls: Vec<Roll>,
    pub rafts: Vec<usize>,
    /// 사람마다 화면이 기운 정도.
    lean: [f32; 2],
    /// 본당이 구르기 시작했는지.
    woke: bool,
}

/// `a`에서 가장 가까운, `to`와 한 바퀴씩 떨어진 각도.
fn near(a: f32, to: f32) -> f32 {
    to + ((a - to) / TAU).round() * TAU
}

impl Roll {
    fn holes(&self) -> &'static [i32] {
        TOWERS.iter().position(|t| (WAY + t.x - (self.at.x - LONG / 2.0)).abs() < 0.1).map_or(&[], |n| HOLES[n])
    }

    /// 금빛 문을 밑으로 가져오려면 더 돌아야 하는 각도. 0이면 지나갈 수 있다.
    pub fn short(&self) -> f32 {
        let off = |&k: &i32| near(self.angle, -(k as f32) * FRAC_PI_3) - self.angle;
        self.holes().iter().map(off).min_by(|a, b| a.abs().total_cmp(&b.abs())).unwrap_or(0.0)
    }

    pub fn done(&self, w: &World) -> bool {
        self.lamp.is_some_and(|s| w.level.switches[s].on_until > 0)
    }

    pub fn rings(&self) -> std::ops::Range<usize> {
        self.ring..self.ring + self.hooks.len()
    }

    pub fn still(&self) -> bool {
        self.speed == 0.0
    }

    /// 함께 찍을 짝이 곁에 있는지. 멀리 떨어진 짝을 기다리지는 않는다.
    fn joins(&self, mate: &Player) -> bool {
        mate.active() && (mate.pos.x - self.at.x).abs() < LONG
    }

    fn hung(&self, n: usize) -> Vec3 {
        self.at + Quat::from_rotation_x(self.angle) * self.hooks[n]
    }
}

/// 돌판을 지나 문루까지, 길의 가운데. x는 방의 서쪽 끝에서 잰다.
pub fn line(x: f32) -> Vec3 {
    let [a, b, c, d] = RAFTS;
    let points = [Vec3::new(0.0, 14.0, -1.0), a[0], a[1], b[0], b[1], c[0], c[1], d[0], d[1], Vec3::new(100.0, 0.0, 0.0)];
    let n = points.windows(2).position(|w| x < w[1].x).unwrap_or(points.len() - 2);
    points[n].lerp(points[n + 1], ((x - points[n].x) / (points[n + 1].x - points[n].x)).clamp(0.0, 1.0)).with_x(x)
}

/// 돌판이 반듯할 때의 방향. x가 길을 따라간다.
pub fn pitch([from, to]: [Vec3; 2]) -> Quat {
    let way = to - from;
    Quat::from_rotation_y(-way.z.atan2(way.x)) * Quat::from_rotation_z(way.y.atan2(way.x.hypot(way.z)))
}

/// 도는 값이 0일 때의 돌판 윗면의 가운데와 방향. 한쪽으로 가장 많이 기운 자리고, 반듯한 값은 반이다.
pub fn tipped(raft: [Vec3; 2]) -> (Vec3, Quat) {
    let rot = pitch(raft);
    (raft[0].midpoint(raft[1]) + Vec3::X * WAY, Quat::from_axis_angle(rot * Vec3::X, -ROCK) * rot)
}

pub(super) fn build(l: &mut Level) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(WAY + x, y, z);
    let [west, east] = SPANS[7];
    for (from, to) in [((west - 1.0, -FAR), (west, FAR)), ((east, -FAR), (east + 1.0, FAR)), ((west - 1.0, -FAR - 1.0), (east + 1.0, -FAR)), ((west - 1.0, FAR), (east + 1.0, FAR + 1.0))] {
        unseen(l, Vec3::new(from.0, PIT, from.1), Vec3::new(to.0, SKY, to.1));
    }
    for (x, top) in [([0.0, 48.0], 3.0), ([48.0, 89.0], -3.0), ([186.0, 263.0], -5.0), ([263.0, 430.0], -1.0)] {
        l.net([WAY + x[0], WAY + x[1]], [-FAR, FAR], top);
    }
    slope(l);
    // 가시 둑길. 공을 타야 지난다.
    for [a, b] in [[89.6, 146.0], [149.0, 165.0], [168.0, 197.6]] {
        l.ground([WAY + a, WAY + b], [-BRINK, BRINK]);
    }
    for z in [-BRINK - 0.6, BRINK] {
        unseen(l, v(104.0, PIT, z), v(188.0, SKY, z + 0.6));
    }
    l.add_nest(EnemyKind::Chaser, v(118.0, 0.6, 3.6), Vec3::Z);
    l.bramble([WAY + 127.0, WAY + 183.0], [-BRINK, BRINK], 0.0);
    towers(l);
    nave(l);
    blade(l, v(106.0, 1.1, -4.6), v(106.0, 1.1, 4.6), 4.0, 0.5, 1.2);
    for (kind, at) in [(EnemyKind::Chaser, v(95.0, 0.6, 3.0)), (EnemyKind::Spiky, v(189.0, 0.6, -3.0)), (EnemyKind::Chaser, v(271.6, BASE + 0.6, -2.6))] {
        l.add_enemy(kind, at, Vec3::Z);
    }
    for (x, y, z, big) in [
        (50.0, 8.8, -3.0, false),
        (93.0, 0.8, -4.0, false),
        (110.0, 0.8, -4.4, true),
        (186.6, 0.8, 4.0, false),
        (195.0, 0.8, 4.0, true),
        (227.0, 0.8, -3.8, false),
        (265.6, 3.2, -3.8, true),
        (308.0, BASE + 0.8, -3.8, true),
        (396.0, BASE + 0.8, -2.4, false),
        (416.0, BASE + 0.8, 0.0, true),
        (420.0, BASE + 0.8, -2.2, true),
    ] {
        l.add_fruit(v(x, y, z), big);
    }
    for raft in RAFTS {
        let way = raft[1] - raft[0];
        coins(l, v(0.0, 0.7, 0.0) + raft[0] + way * 0.3, way * 0.2, 3);
    }
    for (from, step, count) in [(v(136.0, 2.2, 0.0), Vec3::X * 9.0, 5), (v(208.0, 0.7, 0.0), Vec3::X * 3.0, 3), (v(284.0, BASE + 0.7, 0.0), Vec3::X * 3.0, 3), (v(338.9, BASE + 0.7, -1.5), Vec3::Z * 3.0, 2), (v(365.9, BASE + 0.7, -1.5), Vec3::Z * 3.0, 2)] {
        coins(l, from, step, count);
    }
    l.floor_mut().camps.extend([(4.0, 14.0, 2.0), (49.4, 8.0, 3.6), (112.0, 0.0, -4.0), (192.0, 0.0, 2.6), (226.6, 0.0, 2.6), (265.0, 2.4, 2.6), (306.0, BASE, 2.6), (398.0, BASE, 1.4)].map(|(x, y, z)| v(x, y, z)));
    cameras(l);
    l.casting(7);
}

/// 흔들리는 돌판 넷과 그 사이의 기둥, 문루 둘.
fn slope(l: &mut Level) {
    let v = |at: Vec3| at + Vec3::X * WAY;
    for ([a, b], [north, south], y) in SHELVES {
        l.wall(v(Vec3::new(a, y - 1.2, north)), v(Vec3::new(b, y, south)), Look::Stage);
    }
    for at in PIERS {
        for n in 0..4 {
            let half = Vec3::new(PIER, 0.5, PIER * (PI / 8.0).tan());
            l.blocks.push(Block { center: v(at) - Vec3::Y * 0.5, half, rot: Quat::from_rotation_y(n as f32 * PI / 4.0), look: Look::Stage });
        }
    }
    let refuges = [Vec3::new(9.0, 14.0, -1.0), PIERS[0], Vec3::new(56.0, 8.0, 1.0), PIERS[1]];
    for (n, raft) in RAFTS.into_iter().enumerate() {
        let (mid, rot) = tipped(raft);
        l.blocks.push(Block { center: mid - rot * Vec3::Y * 0.3, half: Vec3::new(raft[0].distance(raft[1]) / 2.0, 0.3, RAFT), rot, look: Look::Stage });
        let block = l.blocks.len() - 1;
        let set = l.turning(&[block], Motion::Turn { at: mid, axis: rot * Vec3::X, angle: ROCK * 2.0 }, v(refuges[n]));
        let floor = l.floor_mut();
        (floor.sets[set].value, floor.sets[set].was) = (0.5, 0.5);
        floor.heart.road.rafts.push(set);
    }
    for (at, element) in GATES {
        let [out, top] = TOWER;
        let at = v(at);
        let w = |x: f32, y: f32, z: f32| Vec3::new(at.x + x, y, at.z + z);
        for (a, b) in [(-out, -DOOR), (DOOR, out)] {
            l.wall(w(-1.35, at.y - 3.0, a), w(1.35, at.y + top, b), Look::Stage);
        }
        l.wall(w(-1.35, at.y + DOOR_HEIGHT, -DOOR), w(1.35, at.y + top, DOOR), Look::Stage);
        // 문루의 둘레는 구덩이의 밑에서 하늘까지 막혀 있다.
        unseen(l, w(-0.5, at.y + top, -out), w(0.5, SKY, out));
        unseen(l, w(-0.5, PIT, -out), w(0.5, at.y - 0.2, out));
        unseen(l, w(-0.5, PIT, -FAR - at.z), w(0.5, SKY, -out));
        unseen(l, w(-0.5, PIT, out), w(0.5, SKY, FAR - at.z));
        sealed(l, at.x, at.y, at.z, element);
    }
    for (x, late) in [(63.0, 0), (68.0, 70), (83.0, 130)] {
        let at = line(x);
        stone(l, v(at + Vec3::new(0.0, 12.0, -1.6)), at.y, late);
    }
}

fn towers(l: &mut Level) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(WAY + x, y, z);
    for ([a, b], [low, high]) in LANDINGS {
        let from = v(a, low, 0.0);
        if low == high {
            l.wall(v(a, low - 1.0, -LEDGE), v(b, low, LEDGE), Look::Stage);
            continue;
        }
        l.wall(v(a, low - 1.0, -LEDGE), v(a + 3.4, low, LEDGE), Look::Stage);
        l.wall(v(b - 2.2, high - 1.0, -LEDGE), v(b, high, LEDGE), Look::Stage);
        let (from, to) = (from + Vec3::X * 3.4, v(b - 2.2, high, 0.0));
        let turn = Quat::from_rotation_z((to.y - from.y).atan2(to.x - from.x));
        l.blocks.push(Block { center: from.midpoint(to) - turn * Vec3::Y * 0.4, half: Vec3::new(from.distance(to) / 2.0, 0.4, LEDGE), rot: turn, look: Look::Stage });
    }
    let [wide, tall] = HOLE;
    for (n, west) in TOWERS.into_iter().enumerate() {
        let at = v(west.x + LONG / 2.0, west.y + REACH, 0.0);
        let end = west.x + LONG;
        let mut blocks = vec![];
        for k in 0..6 {
            let turn = Quat::from_rotation_x(k as f32 * FRAC_PI_3);
            let mut put = |off: Vec3, half: Vec3| {
                l.blocks.push(Block { center: at + turn * off, half, rot: turn, look: Look::Stage });
                blocks.push(l.blocks.len() - 1);
            };
            put(Vec3::new(0.0, -REACH - 0.3, 0.0), Vec3::new(LONG / 2.0, 0.3, 3.5));
            // 금빛 문이 없는 면은 끝이 막혀 있다. 이웃한 문을 가리지 않게 위로 갈수록 좁다.
            if !HOLES[n].contains(&k) {
                put(Vec3::new(LONG / 2.0 - 0.2, -4.5, 0.0), Vec3::new(0.15, 1.1, 2.9));
                put(Vec3::new(LONG / 2.0 - 0.2, -3.0, 0.0), Vec3::new(0.15, 0.4, 1.5));
            }
        }
        // 끝의 멎은 벽. 문은 늘 밑에 있고, 탑의 바깥으로도 돌아가지 못한다.
        let y = west.y;
        for (low, high) in [([y, -8.5], [y + REACH * 2.0 + 3.0, -wide]), ([y, wide], [y + REACH * 2.0 + 3.0, 8.5]), ([y + tall, -wide], [y + REACH * 2.0 + 3.0, wide])] {
            l.wall(v(end + 0.2, low[0], low[1]), v(end + 0.7, high[0], high[1]), Look::Stage);
        }
        for (low, high) in [([PIT, -FAR], [SKY, -8.5]), ([PIT, 8.5], [SKY, FAR]), ([y + REACH * 2.0 + 3.0, -8.5], [SKY, 8.5]), ([PIT, -8.5], [y - 0.8, 8.5])] {
            unseen(l, v(end + 0.2, low[0], low[1]), v(end + 0.7, high[0], high[1]));
        }
        let kind = [Kind::Still, Kind::Wild, Kind::Heavy][n];
        let hooks = if kind == Kind::Wild { [-1.0f32, 1.0, 3.0].map(|k| Quat::from_rotation_x(k * FRAC_PI_3) * Vec3::new(5.0, 0.9 - REACH, 0.0)).to_vec() } else { vec![] };
        // 켜진 탑은 다시 구르지 않아, 뒤에 남은 사람도 늦게 온 사람도 지나간다.
        let lamp = (kind != Kind::Wild).then(|| {
            l.switches.push(Switch { kind: SwitchKind::Landing, ..bell(RELAY[n / 2], at, None) });
            l.switches.len() - 1
        });
        let refuge = v(if n == 0 { 192.0 } else { LANDINGS[n - 1].0[0] + 1.6 }, if n == 0 { 0.0 } else { LANDINGS[n - 1].1[0] }, 0.0);
        roll(l, &blocks, at, kind, lamp, hooks, refuge);
    }
}

fn nave(l: &mut Level) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(WAY + x, y, z);
    for ([a, b], wide) in ARCHES {
        l.wall(v(a, BASE - 1.0, -wide), v(b, BASE, wide), Look::Stage);
    }
    let at = v(NAVES[1] + BAY * 2.0, HUB, 0.0);
    let (mut blocks, mut hooks) = (vec![], vec![]);
    for (n, west) in NAVES.into_iter().enumerate() {
        for (k, gap) in GAPS[n].into_iter().enumerate() {
            let turn = Quat::from_rotation_x(k as f32 * FRAC_PI_2);
            let off = |x: f32| WAY + west + x * BAY - at.x;
            for [a, b] in [[0, gap], [gap + 1, 4]].into_iter().filter(|r| r[0] < r[1]) {
                let (from, to) = (off(a as f32), off(b as f32));
                l.blocks.push(Block { center: at + turn * Vec3::new(from.midpoint(to), -HALF - 0.3, 0.0), half: Vec3::new((to - from) / 2.0, 0.3, HALF + 0.6), rot: turn, look: Look::Stage });
                blocks.push(l.blocks.len() - 1);
            }
            // 네 귀퉁이의 기둥에 덩굴을 맬 고리가 하나씩 달렸다.
            hooks.push(turn * Vec3::new(off(2.0), 0.9 - HALF, HALF - 0.9));
        }
    }
    roll(l, &blocks, at, Kind::Nave, None, hooks, v(311.0, BASE, 0.0));
}

/// `blocks`를 x축으로 도는 한 벌로 묶는다.
fn roll(l: &mut Level, blocks: &[usize], at: Vec3, kind: Kind, lamp: Option<usize>, hooks: Vec<Vec3>, refuge: Vec3) {
    let set = l.turning(blocks, Motion::Turn { at, axis: Vec3::X, angle: SPAN }, refuge);
    let ring = l.anchors.len();
    l.anchors.extend(hooks.iter().map(|h| Hook { pos: at + *h, group: None }));
    let floor = l.floor_mut();
    (floor.sets[set].value, floor.sets[set].was) = (0.5, 0.5);
    let goal = (kind != Kind::Wild).then_some(0.0);
    floor.heart.road.rolls.push(Roll { set, at, kind, angle: 0.0, speed: 0.0, goal, held: 0, hits: [None; 2], lamp, ring, hooks });
}

fn cameras(l: &mut Level) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(WAY + x, y, z);
    let east = |shot: Shot| View::Chase { way: Way::Line(Vec3::X), shot };
    let (low, high) = (|x: f32| v(x, -30.0, -FAR), |x: f32| v(x, SKY, FAR));
    // 흔들리는 돌판을 따라 굽이돈다. 낮게 보아야 기운 것이 보인다.
    let path: [Vec3; 8] = [0.0, 18.0, 29.0, 37.0, 53.0, 72.0, 80.0, 100.0].map(|x| line(x) + Vec3::X * WAY);
    l.shot(low(-1.0), high(103.0), View::Chase { way: Way::Path(path), shot: Shot { back: 11.0, up: 4.6, ahead: 5.0, aim: 0.6, lens: 64.0, solid: false } });
    // 공을 타는 동안은 조금 높은 데서 공 너머를 본다. 뛰어넘을 틈이 앞에 있다.
    l.zone(low(125.0), high(186.0), View::Chase { way: Way::Line(Vec3::X), shot: Shot { back: 11.0, up: 6.5, aim: 0.0, lens: 68.0, ..BEHIND } });
    l.zone(low(103.0), high(125.0), View::behind(Vec3::X));
    // 굴대를 따라 낮게 본다. 세 탑이 한 줄로 겹쳐 보이고, 금빛 문이 어디에 있는지 한눈에 든다.
    // 층계참에 나서면 탑 끝의 벽에 가리지 않게 다가선다.
    l.shot(low(186.0), high(312.6), east(Shot { back: 9.0, up: 3.0, ahead: 3.0, aim: 2.4, lens: 66.0, solid: true }));
    l.shot(low(312.6), high(391.0), east(Shot { back: 9.5, up: 3.4, ahead: 4.0, aim: 2.0, lens: 70.0, solid: false }));
    // 고요한 길. 걸을수록 시야가 좁아지며 폭풍 너머의 섬으로 모인다.
    l.shot(low(391.0), high(406.0), east(Shot { back: 11.0, up: 3.6, ahead: 5.0, aim: 2.4, lens: 56.0, solid: false }));
    l.shot(low(406.0), high(431.0), east(Shot { back: 13.0, up: 3.2, ahead: 5.0, aim: 3.0, lens: 45.0, ..FOLLOW }));
    // 멎은 화면 속에서 돌판들이 배처럼 흔들린다.
    l.floor_mut().reveals.push((7, View::Fixed(Pose { lens: 62.0, ..Pose::new(v(1.0, 25.0, 13.0), v(52.0, 6.0, 0.0)) })));
}

pub(super) fn step(w: &mut World) {
    if w.room() != Some(7) {
        return;
    }
    let tick = w.tick;
    let mut road = w.level.floor_mut().heart.road.clone();
    let folk: Vec<Vec3> = w.players.iter().flatten().filter(|p| p.active()).map(|p| p.pos).collect();
    if folk.iter().any(|p| p.x < WAY + 100.0) {
        for (n, &set) in road.rafts.iter().enumerate() {
            w.turn(set, 0.5 + 0.5 * (tick as f32 * TAU / SWAY as f32 + n as f32 * 1.9).sin());
        }
    }
    let close = folk.iter().any(|p| p.x > WAY + 303.0);
    for r in &mut road.rolls {
        if r.kind != Kind::Nave || close {
            spin(w, r);
        }
    }
    let nave = road.rolls.last().expect("본당이 있다");
    if close && !road.woke {
        road.woke = true;
        // 본당이 깨어나 구르기 시작하는 것을 굴대를 따라 들여다본다.
        let v = |x: f32, y: f32, z: f32| Vec3::new(WAY + x, y, z);
        w.moment(View::track([v(292.0, 11.4, -1.5), v(296.0, 10.4, 1.5)], [v(330.0, 9.0, 0.0), v(332.0, 9.0, 0.0)]), 80);
    }
    for i in 0..2 {
        let Some(p) = w.players[i].as_ref().filter(|p| p.active()) else { continue };
        let at = p.pos;
        let x = at.x - WAY;
        // 화면은 발밑의 바닥을 따라 기운다. 본당에서는 한 박자 늦게 따라간다.
        let raft = road.rafts.iter().zip(RAFTS).find(|(_, r)| (r[0].x - 0.5..r[1].x + 0.5).contains(&x)).map(|(&s, _)| (w.level.floor_mut().sets[s].value - 0.5) * 2.0 * ROCK);
        let within = road.rolls.iter().find(|r| (at - r.at).with_x(0.0).length() < HALF * 1.6 && (at.x - r.at.x).abs() < if r.kind == Kind::Nave { 40.0 } else { LONG / 2.0 });
        let goal = match (raft, within) {
            (Some(tilt), _) => tilt * 0.8,
            (_, Some(r)) if r.kind == Kind::Nave => BANK * (4.0 * nave.angle).sin(),
            (_, Some(r)) => r.speed / MOST * 0.09,
            _ => 0.0,
        };
        road.lean[i] += (goal - road.lean[i]) * LAG;
    }
    w.level.floor_mut().bank = road.lean;
    w.level.floor_mut().heart.road = road;
}

fn spin(w: &mut World, r: &mut Roll) {
    let tick = w.tick;
    let rope = |w: &World, r: &Roll| w.level.floor.as_ref().and_then(|f| f.spells.vine.as_ref()).filter(|v| v.until > tick).and_then(|v| (0..r.hooks.len()).find(|&n| r.hung(n).distance(v.tip) < 0.05));
    let roped = rope(w, r);
    if r.done(w) && r.short() != 0.0 && r.speed == 0.0 {
        r.goal = Some(r.angle + r.short());
    }
    let wild = matches!(r.kind, Kind::Wild | Kind::Nave);
    if wild {
        // 매거나 찍으면 가까운 반듯한 자리에 멎고, 풀리면 다시 구른다.
        match (roped, r.goal) {
            (Some(_), None) => r.goal = Some(if r.kind == Kind::Wild { r.angle + r.short() } else { ((r.angle + 0.1) / FRAC_PI_2).round() * FRAC_PI_2 }),
            (None, Some(goal)) if r.held <= tick && (r.angle - goal).abs() < 1e-4 => {
                r.goal = None;
                w.notify(Event::Cue(LOOSE), r.at - Vec3::Y * REACH);
            }
            _ => {}
        }
    }
    let was = r.speed;
    let want = match r.goal {
        Some(goal) => {
            let off = goal - r.angle;
            off.signum() * (2.0 * PULL * off.abs()).sqrt().min(MOST)
        }
        None if r.kind == Kind::Wild => WILD,
        None => ROLL,
    };
    if r.goal != Some(r.angle) {
        r.speed += (want - r.speed).clamp(-2.0 * PULL, 2.0 * PULL);
        let there = r.goal.filter(|g| (g - r.angle).abs() < 0.0015 && r.speed.abs() < 0.003);
        let next = there.unwrap_or(r.angle + r.speed);
        if w.turn(r.set, 0.5 + next / SPAN) {
            r.angle = next;
        } else {
            // 누가 끼면 멈췄다가 비키는 대로 다시 구른다.
            r.speed = 0.0;
        }
        if there.is_some() && r.angle == next {
            r.speed = 0.0;
            let open = r.kind == Kind::Nave || r.short().abs() < 0.01;
            if let Some(lamp) = r.lamp.filter(|_| open) {
                w.level.switches[lamp].on_until = u32::MAX;
            }
            if was != 0.0 {
                w.notify(Event::Cue(if open { CATCH } else { SNAG }), r.at + Vec3::new(if r.kind == Kind::Nave { 0.0 } else { LONG / 2.0 }, -REACH, 0.0));
            }
        }
    }
    if r.angle.abs() > PI + 0.01 {
        // 한 바퀴를 되감아도 모든 것이 제자리다.
        let back = TAU * r.angle.signum();
        r.angle -= back;
        r.goal = r.goal.map(|g| g - back);
        let set = &mut w.level.floor_mut().sets[r.set];
        (set.value, set.was) = (set.value - back / SPAN, set.was - back / SPAN);
    }
    for (n, ring) in r.rings().enumerate() {
        w.level.anchors[ring].pos = r.hung(n);
        if roped == Some(n) && let Some(vine) = &mut w.level.floor_mut().spells.vine {
            vine.tip = r.hung(n);
        }
    }
}

/// `i`번이 구르는 것의 속을 밟았다. 세게 밟으면 밟은 쪽으로 구르거나, 구르던 것이 멎는다.
pub(super) fn deed(w: &mut World, i: usize, deed: Deed) {
    let force = match deed {
        Deed::Pound => slam::THUD,
        // 1P에게는 내려찍기가 있으므로 뛰어내린 것으로는 굴리지 않는다.
        Deed::Land(speed) if i == 1 => speed,
        _ => 0.0,
    };
    let Some(pos) = w.players[i].as_ref().filter(|_| force > slam::TAP).map(|p| p.pos) else { return };
    let tick = w.tick;
    let floor = w.level.floor.as_ref().expect("층 안이다");
    let on = |r: &Roll| floor.sets[r.set].blocks.iter().any(|b| w.level.blocks[b.0].holds(pos));
    let Some(n) = floor.heart.road.rolls.iter().position(on) else { return };
    let mut r = floor.heart.road.rolls[n].clone();
    let alone = !w.players[1 - i].as_ref().is_some_and(|m| r.joins(m));
    let (hard, foot) = (force >= slam::THUD, pos - Vec3::Y * RADIUS);
    if !hard || r.done(w) || r.goal != Some(r.angle) && r.goal.is_some() {
        if !hard {
            w.notify(Event::Cue(CREAK), foot);
        }
        return;
    }
    let way = if pos.z > r.at.z { 1.0 } else { -1.0 };
    w.notify(Event::Cue(SLAM), foot);
    r.hits[i] = Some(tick);
    let was = r.goal;
    match r.kind {
        Kind::Heavy if !alone && !r.hits.iter().all(|h| h.is_some_and(|h| tick - h < slam::TOGETHER)) => {}
        Kind::Still | Kind::Heavy => r.goal = Some(r.goal.unwrap_or(0.0) + way * FRAC_PI_3),
        Kind::Wild => (r.goal, r.held) = (Some(r.angle + r.short()), tick + JAM[0]),
        Kind::Nave => {
            let step = (r.angle * way / FRAC_PI_2 + 0.03).floor() + 1.0;
            (r.goal, r.held) = (Some(step * FRAC_PI_2 * way), tick + JAM[1] + 60);
        }
    }
    // 둘이 함께 찍어야 하는 탑을 혼자 찍으면 구르지 않으므로 알리지 않는다.
    if r.goal != was && r.goal != Some(r.angle) {
        w.notify(Event::Cue(LOOSE), r.at.with_x(foot.x) - Vec3::Y * REACH);
    }
    w.level.floor_mut().heart.road.rolls[n] = r;
}

impl super::bot::Heart<'_> {
    pub(super) fn way(&self) -> crate::Input {
        let (p, w, side) = (self.b.p, self.b.w, self.lane());
        let feet = self.b.feet();
        let (x, y) = (feet.x - WAY, feet.y);
        let go = |x: f32, y: f32, z: f32| self.b.go(WAY + x, y, z);
        let on = |x: f32| Vec3::new(WAY, 0.0, side * 0.7) + line(x);
        let input = match x {
            ..102.0 => {
                for (at, element) in GATES {
                    if (at.x - 7.0..at.x + 0.6).contains(&x) && let Some(input) = self.unseal(element, Vec3::new(WAY + at.x, at.y + DOOR_HEIGHT / 2.0, at.z), Vec3::new(WAY + at.x - 4.2, at.y, at.z + side * 0.7)) {
                        return input;
                    }
                }
                let to = on(x + 5.0);
                self.b.go(to.x, to.y.min(y), to.z)
            }
            ..108.0 => go(110.0, 0.0, side),
            ..183.2 => self.b.ride([WAY + 110.0, WAY + 126.0], Vec3::new(WAY + 112.0, 0.0, 0.0), [WAY + 126.0, WAY + 183.0], 0.0),
            ..191.0 => crate::Input { jump: p.ride.is_some() || self.b.hop(y > 1.0), ..go(x + 5.0, 0.0, side) },
            ..303.0 => self.relay(x),
            // 마지막 길은 문까지 곧다.
            391.0.. => go((x + 6.0).min(426.4), BASE, if x > 420.0 { 0.0 } else { side }),
            _ => {
                // 본당: 가장 낮은 줄을 따라 달리고, 뚫린 데와 턱에서 뛴다.
                let fixed = |x: f32| x < NAVES[0] || ARCHES.iter().any(|(a, _)| (a[0]..=a[1]).contains(&x));
                let below = |ahead: f32| w.level.ground_below(p.pos + Vec3::X * ahead + Vec3::Y * 0.3).map_or(9.0, |g| g.dist);
                let gone = below(0.8 + p.speed() * 0.06) > 3.4;
                let step = !fixed(x) && (fixed(x + 3.0) || fixed(x + 1.5)) && y < BASE - 0.6;
                let to = Vec3::new(WAY + x + 6.0, 0.0, side * 0.6);
                let short = p.ground.is_none() && p.vel.y < 0.0 && p.air_jump && !p.held.jump && (below(0.0) > 5.0 || below(1.5) > 5.0 && y < BASE);
                crate::Input { jump: self.b.hop(gone || step) || short, ..self.b.walk(to) }
            }
        };
        crate::Input { attack: input.attack || crate::castle::sees_enemy(w, self.b.i) && p.ride.is_none(), ..input }
    }

    /// 쓰러진 탑 셋. 금빛 문이 밑에 있으면 달려 나가고, 아니면 끝 가까이에서 찍는다.
    fn relay(&self, x: f32) -> crate::Input {
        let (p, w, side) = (self.b.p, self.b.w, self.lane());
        let go = |x: f32, y: f32, z: f32| self.b.go(WAY + x, y, z);
        let Some((n, west)) = TOWERS.into_iter().enumerate().find(|(_, t)| x < t.x + LONG + 0.9) else { return go(x + 5.0, BASE, side) };
        let r = &self.floor.heart.road.rolls[n];
        let end = west.x + LONG;
        if x < west.x + 1.0 {
            return go(west.x + 4.0, west.y, side * 0.8);
        }
        let open = r.short().abs() < if r.kind == Kind::Wild && r.goal.is_none() { 0.12 } else { 0.03 };
        if open || x > end - 0.6 {
            return self.b.walk(Vec3::new(WAY + if x < end - 1.5 && p.pos.z.abs() > 0.9 { end - 1.2 } else { x + 5.0 }, 0.0, 0.0));
        }
        let spot = Vec3::new(WAY + end - 6.0, 0.0, side * 1.6);
        let off = (p.pos - spot).with_y(0.0);
        if off.length() > if p.ground.is_some() { 1.2 } else { 2.4 } {
            return self.b.walk(spot);
        }
        let mate = w.players[1 - self.b.i].as_ref().filter(|m| r.joins(m));
        let waits = r.kind == Kind::Heavy && mate.is_some_and(|m| (m.pos - spot).with_y(0.0).length() > 7.0);
        let slams = w.solo() || self.b.i == 0 || r.kind == Kind::Heavy;
        if slams { self.thump(!waits) } else { crate::Input::default() }
    }
}
