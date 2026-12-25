//! 정원의 산울타리 미로. 자리는 `docs/LEVEL_DESIGN.md` 5장의 것이고, x는 방의 서쪽 끝부터 잰다.
//! 십자 길 끝마다 뜰이 하나씩 있다. 뜰의 등불 넷을 켜면 가운데 새장이 내려가고, 반쪽 열쇠를 쥐면 동쪽의 꽃잎 문이 열린다.

use glam::{Quat, Vec2, Vec3};

use super::{HALVES, MAZE};
use crate::camera::{BEHIND, FRONT, Shot, View, Way};
use crate::castle::{Blade, Drop, HEDGE, Wind, sees_enemy};
use crate::level::{Block, Board, EnemyKind, Lesson, Level, Look, Switch, SwitchKind};
use crate::rooms::{Bot, bell, plate, sign, slide};
use crate::{Input, World};

/// 뜰 넷이 있는 네모와, 그 동쪽으로 뻗은 달아나는 길.
const YARDS: f32 = 64.0;
pub(super) const WIDE: f32 = 170.0;
const DEEP: [f32; 2] = [-32.0, 32.0];
const RUN: [f32; 2] = [-6.0, 6.0];
/// 달아나는 길의 틈.
const GAPS: [[f32; 2]; 2] = [[94.0, 99.5], [132.0, 138.0]];
/// 들어서는 자리와 나오는 쪽.
pub(super) const ENTER: (Vec3, Vec3) = (Vec3::new(32.0, 0.0, 29.0), Vec3::NEG_Z);
/// 끝난 뒤 앞마당으로 나가는 문의 자리와 나오는 쪽.
pub(super) const LEAVE: (Vec3, Vec3) = (Vec3::new(167.0, 0.0, 0.0), Vec3::NEG_X);

/// 울타리가 보이는 높이. 더 높으면 위에서 볼 때 바로 북쪽에 선 사람을, 뒤에서 볼 때는 카메라를 가린다.
const TALL: f32 = 2.2;
const SKY: f32 = 60.0;
/// 새의 바람으로만 넘는 창턱의 높이.
const SILL: f32 = 8.0;

// 스위치의 번호. 등불은 저마다 제 뜰의 지름길과 새장을 함께 연다.
pub const KEY: usize = MAZE + 1;
pub const CAGE: usize = MAZE + 2;
const SOUTH_WEST: usize = MAZE + 3;
const NORTH_WEST: usize = MAZE + 4;
const NORTH_EAST: usize = MAZE + 5;
const SOUTH_EAST: usize = MAZE + 6;
pub const LAMPS: [usize; 4] = [SOUTH_WEST, NORTH_WEST, NORTH_EAST, SOUTH_EAST];
const BANK: usize = MAZE + 7;
const WEIGHT: usize = MAZE + 8;
const FLOWERS: usize = MAZE + 9;
const TAG: usize = MAZE + 10;
const FIRST: usize = MAZE + 11;
const SECOND: usize = MAZE + 12;
const THIRD: usize = MAZE + 13;

/// 뜰마다 등불이 선 자리의 x와 z.
const LIGHTS: [[f32; 2]; 4] = [[14.0, 27.0], [24.0, -9.5], [50.5, -20.0], [62.0, 30.0]];
/// 순서대로 쏠 꽃의 x와 z.
const BLOOMS: [[f32; 2]; 3] = [[3.0, -8.0], [24.0, -28.5], [24.0, -18.5]];
/// 술래의 집과, 꾀어내서 재울 발판.
const TAGS: [[[f32; 2]; 2]; 3] = [[[60.5, -28.5], [57.9, -28.5]], [[60.5, -9.0], [60.5, -11.6]], [[41.0, -9.0], [43.6, -9.0]]];
/// 공을 차서 보내는 길의 z. 이 길로 구르면 모퉁이 울타리에 튕겨 발판을 지난다.
const ROW: f32 = 10.0;
/// 바람과 상자의 자리.
const BREEZE: [f32; 2] = [9.5, -1.0];
const LOAD: Vec3 = Vec3::new(20.0, 0.6, -2.0);

/// x나 z의 한 줄에 세운 울타리. `holes`는 비워 둔다.
struct Hedge<'a> {
    l: &'a mut Level,
    at: f32,
}

impl Hedge<'_> {
    fn part(&mut self, [west, east]: [f32; 2], [north, south]: [f32; 2], high: f32) {
        let v = |x: f32, y: f32, z: f32| Vec3::new(self.at + x, y, z);
        self.l.wall(v(west, -2.0, north), v(east, high, south), Look::Hedge);
        self.l.wall(v(west, high, north), v(east, SKY, south), Look::Unseen);
    }

    /// 동서로 뻗은 울타리.
    fn along(&mut self, [west, east]: [f32; 2], z: [f32; 2], holes: &[[f32; 2]]) {
        let starts = [west].into_iter().chain(holes.iter().map(|h| h[1]));
        for (from, to) in starts.zip(holes.iter().map(|h| h[0]).chain([east])) {
            self.part([from, to], z, TALL);
        }
    }

    /// 남북으로 뻗은 울타리.
    fn across(&mut self, x: [f32; 2], [north, south]: [f32; 2], holes: &[[f32; 2]]) {
        let starts = [north].into_iter().chain(holes.iter().map(|h| h[1]));
        for (from, to) in starts.zip(holes.iter().map(|h| h[0]).chain([south])) {
            self.part(x, [from, to], TALL);
        }
    }

    /// 울타리의 빈 곳을 막은 문. 한 번 열리면 닫히지 않는다.
    fn gate(&mut self, group: usize, [west, east]: [f32; 2], [north, south]: [f32; 2]) {
        let v = |x: f32, y: f32, z: f32| Vec3::new(self.at + x, y, z);
        let block = self.l.wall(v(west, 0.0, north), v(east, TALL, south), Look::Gate(group));
        slide(self.l, group, block, Vec3::NEG_Y * (TALL + 0.1), true);
        self.l.wall(v(west, TALL, north), v(east, SKY, south), Look::Unseen);
    }

    /// 방울과 상자만 넘는 격자.
    fn lattice(&mut self, [west, east]: [f32; 2], [north, south]: [f32; 2], high: f32) {
        let v = |x: f32, y: f32, z: f32| Vec3::new(self.at + x, y, z);
        self.l.wall(v(west, 0.0, north), v(east, high, south), Look::Barrier);
        self.l.wall(v(west, high, north), v(east, SKY, south), Look::Unseen);
    }
}

/// `at`은 방의 서쪽 끝 x다.
pub(super) fn build(l: &mut Level, at: f32) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(at + x, y, z);
    let [north, south] = DEEP;
    l.ground([at, at + YARDS + 1.0], DEEP);
    for [west, east] in [[YARDS + 1.0, GAPS[0][0]], [GAPS[0][1], GAPS[1][0]], [GAPS[1][1], WIDE]] {
        l.ground([at + west, at + east], RUN);
    }

    let mut h = Hedge { l, at };
    h.across([-1.0, 0.0], [north - 1.0, south + 1.0], &[]);
    h.along([0.0, YARDS + 1.0], [north - 1.0, north], &[]);
    // 카메라가 서는 남쪽은 낮다.
    h.part([0.0, YARDS + 1.0], [south, south + 1.0], HEDGE);
    h.across([YARDS, YARDS + 1.0], DEEP, &[[-4.0, 4.0]]);
    h.gate(KEY, [YARDS, YARDS + 1.0], [-4.0, 4.0]);
    // 십자 길. 길마다 뜰 하나로 이어진다.
    h.across([26.5, 28.0], [5.5, south], &[[8.5, 11.5], [24.0, 27.0]]);
    h.across([36.0, 37.5], [5.5, south], &[[28.0, 31.0]]);
    h.across([26.5, 28.0], [north, -5.5], &[]);
    h.across([36.0, 37.5], [north, -5.5], &[[-30.0, -27.0]]);
    h.along([0.0, 28.0], [4.0, 5.5], &[]);
    h.along([36.0, YARDS], [4.0, 5.5], &[[41.0, 44.0], [56.0, 59.0]]);
    h.along([0.0, 28.0], [-5.5, -4.0], &[[7.0, 12.0], [16.0, 19.0], [22.0, 25.0]]);
    h.along([36.0, YARDS], [-5.5, -4.0], &[[49.0, 52.0]]);
    h.gate(SOUTH_WEST, [26.5, 28.0], [24.0, 27.0]);
    h.gate(SOUTH_EAST, [36.0, 37.5], [28.0, 31.0]);
    h.gate(NORTH_WEST, [22.0, 25.0], [-5.5, -4.0]);
    h.gate(NORTH_EAST, [49.0, 52.0], [-5.5, -4.0]);

    // 남서: 벽 치기. 가시 이랑 속 발판에는 튕긴 공만 닿는다.
    h.across([5.0, 6.0], [14.0, south], &[]);
    h.along([6.0, 26.5], [16.0, 17.0], &[[14.0, 17.0]]);
    h.gate(BANK, [14.0, 17.0], [16.0, 17.0]);
    // 북서: 순서대로 꽃
    h.l.wall(v(7.0, -2.0, -5.5), v(12.0, SILL, -4.0), Look::Hedge);
    h.gate(WEIGHT, [16.0, 19.0], [-5.5, -4.0]);
    h.lattice([5.0, 5.3], [-4.0, 4.0], 6.5);
    h.across([12.5, 13.5], [-22.0, -5.5], &[]);
    h.along([20.0, 26.5], [-23.0, -22.0], &[]);
    h.across([20.0, 21.0], [-14.0, -5.5], &[[-11.0, -8.0]]);
    h.gate(FLOWERS, [20.0, 21.0], [-11.0, -8.0]);
    h.along([20.0, 26.5], [-15.0, -14.0], &[]);
    // 북동: 술래잡기. 고리 길 가운데에 등불이 있다.
    h.along([44.0, 57.0], [-25.0, -24.0], &[]);
    h.along([44.0, 57.0], [-14.0, -13.0], &[[49.0, 52.0]]);
    h.gate(TAG, [49.0, 52.0], [-14.0, -13.0]);
    h.across([44.0, 45.0], [-24.0, -14.0], &[]);
    h.across([56.0, 57.0], [-24.0, -14.0], &[]);
    // 남동: 서로의 문. 격자를 사이에 둔 두 길에서 이쪽 발판이 저쪽 문을 연다.
    h.lattice([50.3, 50.7], [5.5, 27.0], TALL);
    h.along([50.7, YARDS], [13.0, 14.0], &[[56.0, 59.0]]);
    h.gate(FIRST, [56.0, 59.0], [13.0, 14.0]);
    h.along([37.5, 50.3], [16.0, 17.0], &[[42.0, 45.0]]);
    h.gate(SECOND, [42.0, 45.0], [16.0, 17.0]);
    h.along([50.7, YARDS], [26.0, 27.0], &[[56.0, 59.0]]);
    h.gate(THIRD, [56.0, 59.0], [26.0, 27.0]);

    // 달아나는 길: 낮은 울타리, 틈, 오가는 폭풍, 지그재그
    h.along([YARDS + 1.0, WIDE], [RUN[0] - 1.0, RUN[0]], &[]);
    h.along([YARDS + 1.0, WIDE], [RUN[1], RUN[1] + 1.0], &[]);
    h.across([WIDE, WIDE + 1.0], [RUN[0] - 1.0, RUN[1] + 1.0], &[]);
    h.across([116.0, 117.0], [RUN[0], 1.0], &[]);
    h.across([124.0, 125.0], [-1.0, RUN[1]], &[]);
    for x in [80.0, 86.0, 146.0, 152.0] {
        l.wall(v(x - 0.4, 0.0, RUN[0]), v(x + 0.4, 0.8, RUN[1]), Look::Hedge);
    }
    for (x, phase) in [(108.0, 0.0), (158.0, 0.5)] {
        l.floor_mut().blades.push(Blade { from: v(x, 0.9, -4.8), to: v(x, 0.9, 4.8), period: 200, phase, radius: 1.1, lamp: None, frost: Default::default() });
    }
    // 폭풍은 초속 9m의 물결로 뒤에서 밀려온다. 달리는 사람보다 느리고, 돌 사이의 두 줄은 늘 비어 있다.
    for x in [69.0, 76.0, 83.0, 90.0, 102.0, 120.5, 129.0, 141.0, 149.0] {
        for z in [-3.5, 0.0, 3.5] {
            l.floor_mut().drops.push(Drop { top: v(x, 13.0, z), floor: 0.0, period: 420, late: ((x - YARDS) / 9.0 * 60.0) as u32 % 420, lamp: false, when: Some((KEY, true)), on: false, frost: Default::default() });
        }
    }

    // 공이 서쪽으로 오면 남쪽으로 꺾는 모퉁이 울타리
    let out = Vec3::new(1.0, 0.0, 1.0).normalize();
    l.blocks.push(Block { center: v(3.0, TALL / 2.0, 8.5) - out * 0.5, half: Vec3::new(4.3, TALL / 2.0, 0.5), rot: Quat::from_rotation_y(std::f32::consts::FRAC_PI_4), look: Look::Hedge });
    l.bramble([at, at + 5.0], [15.0, 30.0], 0.0);
    plate(l, BANK, v(2.5, 0.0, 22.0), Some(90));
    l.add_nest(EnemyKind::Chaser, v(18.0, 0.6, ROW), Vec3::Z);

    // 고양이는 격자 너머로 상자를 던지고, 새는 바람을 타고 창턱을 넘는다.
    plate(l, WEIGHT, v(2.6, 0.0, 0.0), Some(60));
    l.add_crate(WEIGHT, at * Vec3::X + LOAD);
    l.floor_mut().winds.push(Wind { pos: v(BREEZE[0], 0.0, BREEZE[1]), radius: 2.0, height: 13.0, group: None, on: true, anyone: false });
    l.boards.push(Board { group: FLOWERS, pos: v(8.0, 1.8, -31.0), across: Vec3::X });
    for (order, [x, z]) in BLOOMS.into_iter().enumerate() {
        l.switches.push(Switch { order: Some(order), ..bell(FLOWERS, v(x, 1.5, z), None) });
    }

    for [[x, z], [px, pz]] in TAGS {
        l.add_nest(EnemyKind::Chaser, v(x, 0.6, z), Vec3::Z);
        plate(l, TAG, v(px, 0.0, pz), Some(60));
    }
    for (group, x, z) in [(FIRST, 44.0, 10.5), (SECOND, 57.5, 20.0), (THIRD, 44.0, 22.0)] {
        plate(l, group, v(x, 0.0, z), None);
    }

    // 다가가면 켜지는 것들. 등불은 새장과 지름길을, 마지막 것은 미로와 반쪽 열쇠를 함께 끝낸다.
    for ([x, z], lamp) in LIGHTS.into_iter().zip(LAMPS) {
        l.switch(SwitchKind::Touch, lamp, v(x, 1.2, z));
        l.switch(SwitchKind::Touch, CAGE, v(x, 1.2, z));
    }
    // 새장 밖에서는 닿지 않게 바닥 밑에 둔다.
    l.switch(SwitchKind::Touch, KEY, v(32.0, -1.5, 0.0));
    let cage = l.wall(v(30.0, 0.0, -2.0), v(34.0, 2.4, 2.0), Look::Gate(CAGE));
    slide(l, CAGE, cage, Vec3::NEG_Y * 2.5, true);
    l.switch(SwitchKind::Touch, MAZE, v(165.0, 1.2, 0.0));
    l.switch(SwitchKind::Touch, HALVES, v(165.0, 1.2, 0.0));

    l.add_enemy(EnemyKind::Chaser, v(16.0, 0.6, 1.5), Vec3::Z);
    l.add_enemy(EnemyKind::Spiky, v(52.0, 0.6, 0.0), Vec3::Z);
    l.add_enemy(EnemyKind::Chaser, v(32.0, 0.6, -17.0), Vec3::Z);
    l.add_enemy(EnemyKind::Spiky, v(6.0, 0.6, -17.0), Vec3::X);
    l.add_enemy(EnemyKind::Chaser, v(19.0, 0.6, -28.0), Vec3::Z);
    l.add_enemy(EnemyKind::Spiky, v(57.5, 0.6, 9.0), Vec3::X);
    l.add_enemy(EnemyKind::Chaser, v(48.0, 0.6, 29.5), Vec3::Z);

    let floor = l.floor_mut();
    let coins = [(24.0, 30.0), (22.0, 30.0), (8.0, 19.0), (2.0, -30.0), (30.0, -30.0), (34.0, -30.0), (62.0, -7.5), (39.5, 30.0), (62.0, 24.0), (82.8, 1.8), (120.5, 0.0), (149.0, -1.8)];
    floor.coins.extend(coins.map(|(x, z)| v(x, 1.0, z)));
    // 이정표는 x만 맞으면 켜지므로 언제든 되돌아가도 되는 길 위에만 둔다.
    floor.camps.extend([(30.2, 8.0), (23.5, 1.5), (39.0, -2.0), (68.0, 1.8), (103.0, 1.8), (141.0, 1.8), (161.0, 1.8)].map(|(x, z)| v(x, 0.0, z)));
    for (x, z, big) in [(30.0, 21.0, false), (24.0, 14.0, false), (15.0, -30.5, false), (32.0, -28.0, true), (47.0, 7.5, false), (62.0, 16.0, false), (104.0, -4.5, false), (140.5, -4.0, true)] {
        l.add_fruit(v(x, 0.8, z), big);
    }
    for (lesson, x, z) in [(Lesson::KickBall, 12.0, 6.8), (Lesson::Throw, 12.0, 3.4)] {
        sign(l, lesson, v(x, 3.9, z));
    }

    l.zone(v(-1.0, -20.0, north - 1.0), v(YARDS + 1.0, SKY, south + 1.0), View::top(Vec3::NEG_Z));
    // 달아날 때는 뒤쫓는 폭풍을 앞에서 보다가, 멈칫하는 지그재그에서 돌아서 출구를 내다본다.
    // 막 지나온 울타리에 화면이 밀려 들어가지 않게 뒤는 벽을 뚫어 본다.
    let chase = Shot { back: 11.0, up: 7.0, ahead: 0.0, ..FRONT };
    l.zone(v(YARDS, -20.0, RUN[0] - 1.0), v(118.0, SKY, RUN[1] + 1.0), View::Chase { way: Way::Line(Vec3::NEG_X), shot: chase });
    l.zone(v(118.0, -20.0, RUN[0] - 1.0), v(WIDE + 1.0, SKY, RUN[1] + 1.0), View::Chase { way: Way::Line(Vec3::X), shot: Shot { up: 6.0, solid: false, ..BEHIND } });
    l.floor_mut().reveals.push((3, View::fixed(v(32.0, 76.0, 26.0), v(32.0, 0.0, 0.0))));
}

pub(super) fn goal(w: &World) -> &'static str {
    let on = |group| w.level.group_on(group, w.tick);
    match LAMPS.iter().filter(|&&lamp| on(lamp)).count() {
        _ if on(KEY) => "동쪽 꽃잎 문으로 달아나자",
        4 => "가운데의 반쪽 열쇠를 쥐자",
        3 => "뜰의 등불을 켜자 3/4",
        2 => "뜰의 등불을 켜자 2/4",
        1 => "뜰의 등불을 켜자 1/4",
        _ => "네 뜰의 등불을 켜자 0/4",
    }
}

/// 똑바로 걸어 다닐 수 있는 네모. 서쪽, 동쪽, 북쪽, 남쪽 끝이다.
const AREAS: [[f32; 4]; 23] = [
    // 십자 길 넷. 가운데의 새장은 비켜 간다.
    [28.0, 36.0, 2.0, 32.0],
    [28.0, 36.0, -32.0, -2.0],
    [5.3, 30.0, -4.0, 4.0],
    [34.0, 64.0, -4.0, 4.0],
    // 남서
    [6.0, 26.5, 5.5, 16.0],
    [6.0, 26.5, 17.0, 32.0],
    // 북서
    [0.0, 12.5, -32.0, -5.5],
    [0.0, 26.5, -32.0, -23.0],
    [13.5, 20.0, -32.0, -5.5],
    [13.5, 26.5, -22.0, -15.0],
    [21.0, 26.5, -14.0, -5.5],
    // 북동
    [37.5, 44.0, -32.0, -5.5],
    [37.5, 64.0, -32.0, -25.0],
    [57.0, 64.0, -32.0, -5.5],
    [37.5, 64.0, -13.0, -5.5],
    [45.0, 56.0, -24.0, -14.0],
    // 남동
    [37.5, 50.3, 5.5, 16.0],
    [37.5, 50.3, 17.0, 32.0],
    [50.7, 64.0, 5.5, 13.0],
    [50.7, 64.0, 14.0, 26.0],
    [37.5, 64.0, 27.0, 32.0],
    // 새장이 있던 가운데와 달아나는 길의 처음
    [28.0, 36.0, -4.0, 4.0],
    [65.0, 90.0, -6.0, 6.0],
];
/// 네모와 네모가 만나는 자리와, 그 사이를 막은 문.
const LINKS: [(usize, usize, [f32; 2], Option<usize>); 29] = [
    (0, 2, [29.0, 3.0], None),
    (0, 3, [35.0, 3.0], None),
    (1, 2, [29.0, -3.0], None),
    (1, 3, [35.0, -3.0], None),
    (0, 4, [27.25, 10.0], None),
    (0, 5, [27.25, 25.5], Some(SOUTH_WEST)),
    (4, 5, [15.5, 16.5], Some(BANK)),
    (2, 8, [17.5, -4.75], Some(WEIGHT)),
    (2, 10, [23.5, -4.75], Some(NORTH_WEST)),
    (6, 7, [6.0, -27.0], None),
    (7, 8, [16.5, -27.0], None),
    (8, 9, [16.5, -18.5], None),
    (8, 10, [20.5, -9.5], Some(FLOWERS)),
    (1, 12, [36.75, -28.5], None),
    (11, 12, [41.0, -28.5], None),
    (12, 13, [60.5, -28.5], None),
    (13, 14, [60.5, -9.0], None),
    (11, 14, [41.0, -9.0], None),
    (14, 15, [50.5, -13.5], Some(TAG)),
    (3, 14, [50.5, -4.75], Some(NORTH_EAST)),
    (3, 16, [42.5, 4.75], None),
    (3, 18, [57.5, 4.75], None),
    (16, 17, [43.5, 16.5], Some(SECOND)),
    (18, 19, [57.5, 13.5], Some(FIRST)),
    (19, 20, [57.5, 26.5], Some(THIRD)),
    (17, 20, [44.0, 29.5], None),
    (0, 20, [36.75, 29.5], Some(SOUTH_EAST)),
    (21, 3, [34.5, 0.0], Some(KEY)),
    (3, 22, [64.5, 0.0], Some(KEY)),
];

/// 방 안에 있고 아직 끝내지 않았을 때의 자동 입력. 끝낸 뒤 나가는 것은 `garden::bot`이 한다.
pub(super) fn bot(bot: &Bot, at: f32) -> Input {
    let (p, w, lead) = (bot.p, bot.w, bot.i == 0 || bot.w.solo());
    let foot = Vec2::new(p.pos.x - at, p.pos.z);
    if foot.x > YARDS + 0.5 {
        // 지그재그에서는 트인 쪽에 선 다음에 나아간다.
        let (z, ahead) = match foot.x {
            110.0..117.5 => (3.5, if foot.y < 1.7 { 1.0 } else { 9.0 }),
            117.5..125.5 => (-3.5, if foot.y > -1.7 { 1.0 } else { 9.0 }),
            _ => (1.75 * if bot.lane == 0.0 { 1.0 } else { bot.lane }, 9.0),
        };
        // 문은 둘을 함께 옮기므로, 뒤처진 짝이 있으면 끝내지 않고 기다린다.
        let late = w.players.iter().flatten().any(|o| o.pos.x < at + 150.0);
        return bot.go((p.pos.x + ahead).min(at + if late { 155.0 } else { 165.0 }), 0.0, z);
    }
    let bot = Guide { bot, at, foot };
    let input = match LAMPS.iter().position(|&lamp| !bot.bot.on(lamp)) {
        _ if bot.bot.on(KEY) => bot.to([YARDS + 4.0, 0.0]),
        Some(0) if bot.bot.on(BANK) || bot.open(4, 5) => bot.to(LIGHTS[0]),
        Some(0) if lead => bot.bank(),
        Some(0) => bot.to([24.0, 13.0]),
        Some(1) if bot.bot.on(FLOWERS) => bot.to(LIGHTS[1]),
        Some(1) => bot.flowers(),
        Some(2) if bot.open(14, 15) => bot.to(LIGHTS[2]),
        Some(2) if lead => bot.tag(),
        Some(2) => bot.to([31.0, -22.0]),
        Some(_) => bot.lanes(),
        None if foot.x > 28.0 && foot.x < 36.0 && foot.y.abs() < 4.0 => bot.straight(32.0, 0.0),
        None => bot.to([if foot.x > 32.0 { 35.0 } else { 29.0 }, 3.0]),
    };
    Input { attack: input.attack || w.tick % 30 < 2 && sees_enemy(w, bot.bot.i) && !p.held.attack && foot.x < 40.0 && foot.y.abs() < 24.0, ..input }
}

/// 뜰 사이의 길을 찾는 자동 입력. 자리는 모두 방의 서쪽 끝부터 잰다.
struct Guide<'a> {
    bot: &'a Bot<'a>,
    at: f32,
    foot: Vec2,
}

impl Guide<'_> {
    fn open(&self, a: usize, b: usize) -> bool {
        let group = LINKS.iter().find(|l| (l.0, l.1) == (a, b)).and_then(|l| l.3);
        group.is_none_or(|g| self.bot.w.level.gates.iter().any(|gate| gate.group == g && gate.t >= 1.0))
    }

    /// 울타리의 두께 안에서는 양쪽 네모에 모두 든 것으로 본다.
    fn inside(area: usize, p: Vec2) -> bool {
        let [west, east, north, south] = AREAS[area];
        (west - 0.8..east + 0.8).contains(&p.x) && (north - 0.8..south + 0.8).contains(&p.y)
    }

    fn straight(&self, x: f32, z: f32) -> Input {
        self.bot.go(self.at + x, 0.0, z)
    }

    /// 열린 문만 지나 `goal`로 간다. 길이 없으면 선다.
    fn to(&self, goal: [f32; 2]) -> Input {
        let goal = Vec2::from(goal);
        // 목표에서 거꾸로 퍼져 나가 지금 자리에 닿는 네모의 다음 길을 찾는다.
        let mut far = [f32::MAX; AREAS.len()];
        let mut way = [None; AREAS.len()];
        (0..AREAS.len()).filter(|&n| Self::inside(n, goal)).for_each(|n| (far[n], way[n]) = (0.0, Some(goal)));
        for _ in 0..AREAS.len() {
            for &(a, b, spot, _) in LINKS.iter().filter(|l| self.open(l.0, l.1)) {
                for (from, to) in [(a, b), (b, a)] {
                    let Some(next) = way[to] else { continue };
                    let cost = far[to] + next.distance(Vec2::from(spot));
                    if cost + 0.01 < far[from] {
                        (far[from], way[from]) = (cost, Some(Vec2::from(spot)));
                    }
                }
            }
        }
        let here = (0..AREAS.len()).filter(|&n| Self::inside(n, self.foot)).filter_map(|n| Some((far[n] + way[n]?.distance(self.foot), way[n]?, n)));
        match here.min_by(|a, b| a.0.total_cmp(&b.0)) {
            Some((_, spot, area)) => {
                // 문턱에서 비스듬히 꺾으면 울타리 모서리에 걸리므로 먼저 네모 안으로 들어선다.
                let [west, east, north, south] = AREAS[area];
                let step = self.foot.clamp(Vec2::new(west + 0.5, north + 0.5), Vec2::new(east - 0.5, south - 0.5));
                if step.distance(self.foot) > 0.2 && spot.distance(self.foot) > 1.5 {
                    let step = step + (step - self.foot).normalize_or_zero();
                    return self.straight(step.x, step.y);
                }
                // 문 앞에서 느려져 서지 않게 조금 지나친 곳을 본다.
                let past = if spot == goal { spot } else { spot + (spot - self.foot).normalize_or_zero() };
                self.straight(past.x, past.y)
            }
            None => Input::default(),
        }
    }

    /// 네모 안에서 `asleep`인 공이나 깨어 있는 적.
    fn foe(&self, [west, east, north, south]: [f32; 4], asleep: bool) -> Option<Vec2> {
        let spots = self.bot.w.level.enemies.iter().filter(|e| if asleep { e.ball.is_some() } else { e.alive }).map(|e| Vec2::new(e.pos.x - self.at, e.pos.z));
        spots.into_iter().find(|p| (west..east).contains(&p.x) && (north..south).contains(&p.y))
    }

    /// 제자리에서 `goal` 쪽으로 돌아섰으면 `then`을 누른다.
    fn face(&self, goal: Vec2, exact: f32, then: Input) -> Input {
        let p = self.bot.p;
        let way = (goal - self.foot).normalize_or_zero();
        let way = Vec3::new(way.x, 0.0, way.y);
        if p.facing.dot(way) > exact { then } else { self.bot.walk(p.pos + way * 0.5) }
    }

    fn shoot(&self, goal: Vec2) -> Input {
        self.face(goal, 0.9, Input { attack: true, ..Default::default() })
    }

    /// 공을 길에 맞춰 놓고 서쪽으로 찬다.
    fn bank(&self) -> Input {
        let yard = AREAS[4];
        let kick = Input { special: !self.bot.p.held.special, ..Default::default() };
        if let Some(ball) = self.foe(yard, true) {
            if self.bot.w.level.enemies.iter().any(|e| e.ball.as_ref().is_some_and(|b| b.roll.is_some())) {
                return Input::default();
            }
            let spot = Vec3::new(self.at + ball.x, 0.7, ball.y);
            if (ball.y - ROW).abs() > 0.8 {
                return self.bot.push(spot, Vec3::Z * (ROW - ball.y).signum());
            }
            let behind = ball + Vec2::X * 1.55;
            let to = self.foot - ball;
            if to.x < 1.35 && to.y.abs() < 1.4 {
                // 공의 서쪽이나 옆이면 비켜서 돌아간다.
                let side = if to.y < 0.0 { -1.0 } else { 1.0 };
                return self.straight(if to.y.abs() > 1.3 { behind.x + 0.6 } else { self.foot.x }, ball.y + side * 2.2);
            }
            if self.foot.distance(behind) > 0.3 {
                return self.straight(behind.x, behind.y);
            }
            return self.face(self.foot - Vec2::X, 0.9995, kick);
        }
        match self.foe(yard, false) {
            Some(foe) if self.foot.distance(foe) < 8.0 && Self::inside(4, self.foot) => self.shoot(foe),
            _ => self.to([24.5, ROW]),
        }
    }

    /// 1P는 상자를 던져 문을 열고, 2P는 바람을 타고 넘는다. 들어간 사람이 순서대로 쏜다.
    fn flowers(&self) -> Input {
        let (w, p) = (self.bot.w, self.bot.p);
        if (6..11).any(|n| Self::inside(n, self.foot)) {
            if p.ground.is_none() && p.pos.y > 1.5 && self.bot.i == 1 && self.foot.y > -9.0 {
                return Input { special: true, ..self.straight(9.5, -9.0) };
            }
            let next = BLOOMS[w.sequence_done(FLOWERS).min(2)];
            let stand = [[4.5, -12.0], [19.5, -28.0], [18.5, -18.5]][w.sequence_done(FLOWERS).min(2)];
            let stand = [stand[0], stand[1] + self.bot.lane];
            return if self.foot.distance(Vec2::from(stand)) < 1.6 { self.shoot(Vec2::from(next)) } else { self.to(stand) };
        }
        if self.open(2, 8) {
            return self.to([17.0, -9.0]);
        }
        if self.bot.i == 1 {
            let breeze = Vec2::from(BREEZE);
            if self.foot.distance(breeze) > 1.4 && p.pos.y < 6.0 || !Self::inside(2, self.foot) && p.pos.y < 6.0 {
                return self.to(BREEZE);
            }
            let up = p.pos.y > SILL + 2.0;
            let goal = if up { Vec2::new(9.5, -9.0) } else { breeze };
            return Input { jump: self.bot.hop(true), special: p.ground.is_none(), ..self.straight(goal.x, goal.y) };
        }
        let load = &w.level.crates.iter().find(|c| c.group == WEIGHT).expect("상자가 있다");
        let spot = Vec2::new(load.pos.x - self.at, load.pos.z);
        let throw = Input { special: !p.held.special, ..Default::default() };
        if load.held {
            return if self.foot.x < 16.0 && Self::inside(2, self.foot) { self.face(Vec2::new(2.6, 0.0), 0.95, throw) } else { self.to([14.5, 0.0]) };
        }
        match () {
            _ if load.vel.length() > 3.0 || spot.x < 6.0 => self.to([17.5, -2.0]),
            _ if self.foot.distance(spot) < 1.8 => throw,
            _ => self.to(spot.into()),
        }
    }

    /// 발판 너머에 서서 술래를 꾀어내고, 발판 위에 왔을 때 재운다.
    fn tag(&self) -> Input {
        for [home, spot] in TAGS.map(|t| t.map(Vec2::from)) {
            let near = |r: f32| [home.x - r, home.x + r, home.y - r, home.y + r];
            let ball = self.foe(near(6.0), true);
            if ball.is_some_and(|b| b.distance(spot) < 1.4) {
                continue;
            }
            if let Some(ball) = ball {
                let way = spot - ball;
                let dir = if way.x.abs() > way.y.abs() { Vec3::X * way.x.signum() } else { Vec3::Z * way.y.signum() };
                return self.bot.push(Vec3::new(self.at + ball.x, 0.7, ball.y), dir);
            }
            let stand = home + (spot - home) * 2.9;
            if self.foot.distance(stand) > 1.0 {
                return self.to(stand.into());
            }
            return match self.foe(near(4.0), false) {
                Some(foe) if foe.distance(spot) < 0.9 => self.shoot(foe),
                _ => Input::default(),
            };
        }
        self.to([50.5, -11.5])
    }

    /// 1P는 서쪽 길, 2P는 동쪽 길을 맡는다. 혼자면 두 길을 오간다.
    fn lanes(&self) -> Input {
        let solo = self.bot.w.solo();
        let [first, second, third] = [(18, 19), (16, 17), (19, 20)].map(|(a, b)| self.open(a, b));
        self.to(match () {
            _ if solo && !first || self.bot.i == 0 && !solo && !first => [44.0, 10.5],
            _ if solo && !second || self.bot.i == 1 && !solo && !second => if first { [57.5, 20.0] } else { [57.5, 11.0] },
            _ if self.bot.i == 0 && !solo && !second => [43.5, 14.5],
            _ if self.bot.i == 0 && !solo && !third => [44.0, 22.0],
            _ => LIGHTS[3],
        })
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
                let lit: &[usize] = if camp.is_some_and(|c| c > 2) { &[KEY, CAGE] } else { &[] };
                trial(ROOM, (WIDE, ENTER.0), players, (camp, lit), None);
            }
        }
    }

    #[test]
    fn joining_or_leaving_never_blocks_the_maze() {
        for tick in (200..5000).step_by(400) {
            for (players, i) in [(&[0, 1][..], 0), (&[0, 1], 1), (&[0], 1), (&[1], 0)] {
                trial(ROOM, (WIDE, ENTER.0), players, (None, &[]), Some((tick, i)));
            }
        }
    }
}
