//! 정원의 산울타리 미로. 자리는 `docs/LEVEL_DESIGN.md` 5장의 것이고, x는 방의 서쪽 끝부터 잰다.
//! 십자 길 끝마다 뜰이 하나씩 있다. 뜰의 등불 넷을 켜면 가운데 새장이 내려가고, 반쪽 열쇠를 쥐면 동쪽의 꽃잎 문이 열린다.
//! 뜰마다 1P와 2P의 스킬 한 쌍이 자물쇠다: 돌기둥과 회오리, 돌풍과 불씨, 기름과 불씨, 물줄기와 얼리기. 달아나는 길에는 돌기둥과 불씨다.

use glam::{Vec2, Vec3};

use super::{HALVES, MAZE};
use crate::camera::{BEHIND, FRONT, Shot, TOP, View, Way};
use crate::castle::{Blade, Drop, HEDGE, Mover, Wind, sees_enemy};
use crate::level::{EnemyKind, Lesson, Level, Look, Sign, Switch, SwitchKind};
use crate::rooms::{Bot, bell, plate, slide};
use crate::rpg::Element;
use crate::spell::Spell;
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
const PEN: usize = MAZE + 7;
const WEIGHT: usize = MAZE + 8;
const FIRES: usize = MAZE + 9;
/// 금 간 벽. 스위치는 없고 자동 입력이 길을 가릴 때만 쓴다.
const CRACK: usize = MAZE + 10;
const WATER: usize = MAZE + 11;
const FLEE: usize = MAZE + 12;

/// 뜰마다 등불이 선 자리의 x와 z.
const LIGHTS: [[f32; 2]; 4] = [[14.0, 27.0], [24.0, -9.5], [50.5, -20.0], [62.0, 30.0]];
/// 격자 우리 속 두 발판. 돌기둥은 하나뿐이라 다른 하나는 공이 눌러야 한다.
const PLATES: [[f32; 2]; 2] = [[7.4, 7.2], [7.4, 13.6]];
/// 우리 속 적의 집. 꾀어내도 두 발판에 닿지 않고, 격자 밖의 회오리는 닿는다.
const NEST: [f32; 2] = [3.6, 10.4];
/// 나란한 화로의 x와 z. 불씨는 두 개쯤 켜는 동안 첫 불이 꺼지므로, 하나를 켜고 바람으로 옮긴다.
const ROW: [[f32; 2]; 5] = [[7.0, -31.3], [8.3, -31.3], [9.6, -31.3], [10.9, -31.3], [12.2, -31.3]];
/// 화로가 걸린 높이. 바닥에서 터진 기름은 닿지 않고, 바람과 불씨는 닿는다.
const HUNG: f32 = 4.0;
const BURN: u32 = 120;
/// 화로를 두른 격자의 서쪽, 동쪽, 남쪽 끝. 사람도 공도 폭발이 닿을 만큼 다가가지 못해, 공이나 돌기둥에 얹은 기름도 닿지 않는다.
const GRATE: [f32; 3] = [3.4, 15.8, -27.7];
/// 물받이의 x와 z, 그 앞을 오가는 판의 반폭과 양 끝. 판이 비켜서는 때가 짧아 멈춰 세우지 않으면 물이 다시 샌다.
const BASIN: [f32; 2] = [49.5, 17.0];
const SHIELD: f32 = 5.0;
const SWEEP: [f32; 2] = [-3.7, 5.9];
/// 달아나는 길을 막은 문의 발판과 화로.
const BRAKE: [f32; 2] = [122.3, 4.3];
const TORCH: [f32; 2] = [123.0, 0.6];
/// 새를 띄우는 바람과, 북서 뜰의 문을 여는 발판의 자리.
const BREEZE: [f32; 2] = [9.5, -1.0];
const LOAD: [f32; 2] = [2.6, 0.0];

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

    /// 방울과 스킬만 넘는 격자.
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

    // 남서: 돌기둥과 회오리. 우리에는 스킬과 방울만 닿는다.
    h.lattice([9.0, 9.3], [5.5, 16.0], TALL);
    h.along([0.0, 26.5], [16.0, 17.0], &[[14.0, 17.0]]);
    h.gate(PEN, [14.0, 17.0], [16.0, 17.0]);
    // 열린 채 남는 문은 비추는 동안 때가 멈춰, 공이 스치기만 해도 열린다. 이 문은 누르는 동안만 열고, 안의 등불이 지름길을 영영 연다.
    h.l.gates.last_mut().expect("방금 넣었다").latch = false;
    // 북서: 돌풍과 불씨. 고양이는 돌기둥으로 문을 열고, 새는 바람을 타고 창턱을 넘는다.
    h.l.wall(v(7.0, -2.0, -5.5), v(12.0, SILL, -4.0), Look::Hedge);
    h.gate(WEIGHT, [16.0, 19.0], [-5.5, -4.0]);
    h.lattice([5.0, 5.3], [-4.0, 4.0], 6.5);
    h.across([12.5, 13.5], [-22.0, -5.5], &[]);
    h.along([20.0, 26.5], [-23.0, -22.0], &[]);
    h.across([20.0, 21.0], [-14.0, -5.5], &[[-11.0, -8.0]]);
    h.gate(FIRES, [20.0, 21.0], [-11.0, -8.0]);
    h.along([20.0, 26.5], [-15.0, -14.0], &[]);
    // 북동: 기름과 불씨. 고리 길 가운데의 등불을 금 간 벽이 막는다.
    h.along([44.0, 57.0], [-25.0, -24.0], &[]);
    h.along([44.0, 57.0], [-14.0, -13.0], &[[49.0, 52.0]]);
    h.l.wall(v(49.0, 0.0, -14.0), v(52.0, TALL, -13.0), Look::Cracked);
    h.l.wall(v(49.0, TALL, -14.0), v(52.0, SKY, -13.0), Look::Unseen);
    h.across([44.0, 45.0], [-24.0, -14.0], &[]);
    h.across([56.0, 57.0], [-24.0, -14.0], &[]);
    // 남동: 물줄기와 얼리기. 물받이는 깊은 벽감에 있어 비스듬히 뿌려도 판을 피할 수 없다.
    h.lattice([40.3, 60.9], [13.0, 13.3], TALL);
    h.across([40.3, 40.6], [13.3, 15.0], &[]);
    h.across([60.6, 60.9], [13.3, 15.0], &[]);
    let [x, z] = BASIN;
    h.along([37.5, YARDS], [15.0, 16.0], &[[37.5, 40.3], [x - 0.65, x + 0.65], [60.9, YARDS]]);
    h.gate(WATER, [37.5, 40.3], [15.0, 16.0]);
    h.gate(WATER, [60.9, YARDS], [15.0, 16.0]);
    h.across([x - 1.65, x - 0.65], [16.0, 19.0], &[]);
    h.across([x + 0.65, x + 1.65], [16.0, 19.0], &[]);
    h.along([x - 0.65, x + 0.65], [18.0, 19.0], &[]);
    h.l.wall(v(x - 0.65, TALL, 15.0), v(x + 0.65, SKY, 18.0), Look::Unseen);
    h.l.switches.push(Switch { kind: SwitchKind::Basin, ..bell(WATER, v(x, 1.2, z), None) });
    let block = h.l.wall(v(x - SHIELD, 0.0, 13.6), v(x + SHIELD, TALL, 14.6), Look::Mover);
    let middle = h.l.blocks[block].center;
    let [from, to] = SWEEP.map(|off| middle + Vec3::X * off);
    h.l.floor_mut().movers.push(Mover { block, from, to, period: 260, phase: 0.0, group: None, arm: None, frost: Default::default() });

    // 달아나는 길: 낮은 울타리, 틈, 오가는 폭풍, 지그재그
    h.along([YARDS + 1.0, WIDE], [RUN[0] - 1.0, RUN[0]], &[]);
    h.along([YARDS + 1.0, WIDE], [RUN[1], RUN[1] + 1.0], &[]);
    h.across([WIDE, WIDE + 1.0], [RUN[0] - 1.0, RUN[1] + 1.0], &[]);
    h.across([116.0, 117.0], [RUN[0], 1.0], &[]);
    h.across([124.0, 125.0], [-1.0, RUN[1]], &[]);
    // 돌기둥과 불씨: 발판은 격자 속에 있어 돌기둥만 누른다.
    h.gate(FLEE, [124.0, 125.0], [RUN[0], -1.0]);
    h.lattice([120.4, 120.7], [2.4, RUN[1]], TALL);
    h.lattice([120.7, 124.0], [2.4, 2.7], TALL);
    plate(h.l, FLEE, v(BRAKE[0], 0.0, BRAKE[1]), Some(60));
    h.l.switches.push(Switch { kind: SwitchKind::Brazier, ..bell(FLEE, v(TORCH[0], 1.2, TORCH[1]), Some(600)) });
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

    // 굴러 지나가는 공으로는 문이 열리지 않게 발판이 금방 꺼진다.
    for [x, z] in PLATES {
        plate(l, PEN, v(x, 0.0, z), Some(2));
    }
    l.add_nest(EnemyKind::Chaser, v(NEST[0], 0.6, NEST[1]), Vec3::Z);
    plate(l, WEIGHT, v(LOAD[0], 0.0, LOAD[1]), Some(60));
    l.floor_mut().winds.push(Wind { pos: v(BREEZE[0], 0.0, BREEZE[1]), radius: 2.0, height: 13.0, group: None, on: true, anyone: false });
    for [x, z] in ROW {
        l.switches.push(Switch { kind: SwitchKind::Brazier, ..bell(FIRES, v(x, HUNG, z), Some(BURN)) });
    }

    let [west, east, south] = GRATE;
    let mut h = Hedge { l, at };
    h.lattice([west, east], [south - 0.3, south], 4.5);
    h.lattice([west, west + 0.3], [north, south - 0.3], 4.5);
    h.lattice([east - 0.3, east], [north, south - 0.3], 4.5);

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
    for (x, z) in [(60.5, -28.5), (60.5, -9.0), (41.0, -9.0)] {
        l.add_enemy(EnemyKind::Chaser, v(x, 0.6, z), Vec3::Z);
    }
    l.add_enemy(EnemyKind::Spiky, v(55.0, 0.6, 23.0), Vec3::X);
    l.add_enemy(EnemyKind::Chaser, v(48.0, 0.6, 29.5), Vec3::Z);

    let floor = l.floor_mut();
    let coins = [(24.0, 30.0), (22.0, 30.0), (8.0, 19.0), (2.0, -27.0), (30.0, -30.0), (34.0, -30.0), (62.0, -7.5), (39.5, 30.0), (62.0, 24.0), (82.8, 1.8), (120.5, 0.0), (149.0, -1.8)];
    floor.coins.extend(coins.map(|(x, z)| v(x, 1.0, z)));
    // 이정표는 x만 맞으면 켜지므로 언제든 되돌아가도 되는 길 위에만 둔다.
    floor.camps.extend([(30.2, 8.0), (23.5, 1.5), (39.0, -2.0), (68.0, 1.8), (103.0, 1.8), (141.0, 1.8), (161.0, 1.8)].map(|(x, z)| v(x, 0.0, z)));
    for (x, z, big) in [(30.0, 21.0, false), (24.0, 14.0, false), (17.5, -30.5, false), (32.0, -28.0, true), (47.0, 7.5, false), (62.0, 16.0, false), (104.0, -4.5, false), (140.5, -4.0, true)] {
        l.add_fruit(v(x, 0.8, z), big);
    }

    // 짝짓기마다 1P와 2P가 쓸 스킬을 나란히 알린다. 달아나는 길에서는 동쪽을 보고 읽는다.
    let signs = [
        (Lesson::Cast(Element::Earth), Lesson::Cast(Element::Wind), v(18.0, 3.9, 6.8), Vec3::X),
        (Lesson::Cast(Element::Earth), Lesson::Glide, v(12.0, 3.9, 3.4), Vec3::X),
        (Lesson::Cast(Element::Wind), Lesson::Cast(Element::Fire), v(6.0, 3.9, -19.5), Vec3::X),
        (Lesson::Cast(Element::Fire), Lesson::Cast(Element::Fire), v(50.5, 3.9, -15.5), Vec3::X),
        (Lesson::Cast(Element::Water), Lesson::Cast(Element::Water), v(50.0, 3.9, 6.8), Vec3::X),
        (Lesson::Cast(Element::Earth), Lesson::Cast(Element::Fire), v(124.5, 5.2, 0.0), Vec3::Z),
    ];
    for (one, two, at, across) in signs {
        for (player, lesson, side) in [(0, one, -2.7), (1, two, 2.7)] {
            l.signs.push(Sign { lesson, player, pos: at + across * side, across });
        }
    }

    // 물받이는 등 뒤 남쪽에 있어, 그 앞에서는 화면을 남쪽으로 옮겨 사람과 판과 물받이를 함께 보인다.
    l.zone(v(40.3, -20.0, 7.5), v(60.9, SKY, 13.0), View::Chase { way: Way::Line(Vec3::NEG_Z), shot: Shot { back: 6.2, up: 15.0, ahead: -3.0, ..TOP } });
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
    let at = super::SPANS[3][0];
    let here = |[west, east, north, south]: [f32; 4]| w.players.iter().flatten().any(|p| (west..east).contains(&(p.pos.x - at)) && (north..south).contains(&p.pos.z));
    match LAMPS.iter().filter(|&&lamp| on(lamp)).count() {
        _ if on(KEY) && !on(FLEE) && here([112.0, 124.0, -6.0, 6.0]) => "발판을 누르고 화로를 켜자",
        _ if on(KEY) => "동쪽 꽃잎 문으로 달아나자",
        4 => "가운데의 반쪽 열쇠를 쥐자",
        _ if !on(PEN) && here([6.0, 26.5, 5.5, 16.0]) => "우리 속 두 발판을 함께 누르자",
        _ if !on(FIRES) && here([0.0, 20.0, -32.0, -5.5]) => "불을 붙이고 바람으로 옮기자",
        _ if !on(NORTH_EAST) && here([37.5, 64.0, -32.0, -5.5]) => "금 간 벽을 터뜨리자",
        _ if !on(WATER) && here([37.5, 64.0, 5.5, 15.0]) => "판을 멈추고 물받이를 채우자",
        3 => "뜰의 등불을 켜자 3/4",
        2 => "뜰의 등불을 켜자 2/4",
        1 => "뜰의 등불을 켜자 1/4",
        _ => "네 뜰의 등불을 켜자 0/4",
    }
}

/// 똑바로 걸어 다닐 수 있는 네모. 서쪽, 동쪽, 북쪽, 남쪽 끝이다.
const AREAS: [[f32; 4]; 25] = [
    // 십자 길 넷. 가운데의 새장은 비켜 간다.
    [28.0, 36.0, 2.0, 32.0],
    [28.0, 36.0, -32.0, -2.0],
    [5.3, 30.0, -4.0, 4.0],
    [34.0, 64.0, -4.0, 4.0],
    // 남서
    [9.3, 26.5, 5.5, 16.0],
    [0.0, 26.5, 17.0, 32.0],
    // 북서
    [0.0, 12.5, -27.7, -5.5],
    [0.0, 26.5, -27.7, -23.0],
    [13.5, 20.0, -27.7, -5.5],
    [13.5, 26.5, -22.0, -15.0],
    [21.0, 26.5, -14.0, -5.5],
    // 북동
    [37.5, 44.0, -32.0, -5.5],
    [37.5, 64.0, -32.0, -25.0],
    [57.0, 64.0, -32.0, -5.5],
    [37.5, 64.0, -13.0, -5.5],
    [45.0, 56.0, -24.0, -14.0],
    // 남동
    [37.5, 64.0, 5.5, 13.0],
    [37.5, 47.8, 16.0, 32.0],
    [51.2, 64.0, 16.0, 32.0],
    [37.5, 64.0, 19.0, 32.0],
    [37.5, 40.3, 5.5, 15.0],
    // 새장이 있던 가운데와 달아나는 길의 처음
    [28.0, 36.0, -4.0, 4.0],
    [65.0, 90.0, -6.0, 6.0],
    [117.0, 120.4, -6.0, 6.0],
    // 남동의 동쪽 골목
    [60.9, 64.0, 5.5, 15.0],
];
/// 네모와 네모가 만나는 자리와, 그 사이를 막은 문.
const LINKS: [(usize, usize, [f32; 2], Option<usize>); 31] = [
    (0, 2, [29.0, 3.0], None),
    (0, 3, [35.0, 3.0], None),
    (1, 2, [29.0, -3.0], None),
    (1, 3, [35.0, -3.0], None),
    (0, 4, [27.25, 10.0], None),
    (0, 5, [27.25, 25.5], Some(SOUTH_WEST)),
    (4, 5, [15.5, 16.5], Some(PEN)),
    (2, 8, [17.5, -4.75], Some(WEIGHT)),
    (2, 10, [23.5, -4.75], Some(NORTH_WEST)),
    (6, 7, [6.0, -25.4], None),
    (7, 8, [16.5, -25.4], None),
    (8, 9, [16.5, -18.5], None),
    (8, 10, [20.5, -9.5], Some(FIRES)),
    (1, 12, [36.75, -28.5], None),
    (11, 12, [41.0, -28.5], None),
    (12, 13, [60.5, -28.5], None),
    (13, 14, [60.5, -9.0], None),
    (11, 14, [41.0, -9.0], None),
    (14, 15, [50.5, -13.5], Some(CRACK)),
    (3, 14, [50.5, -4.75], Some(NORTH_EAST)),
    (3, 16, [42.5, 4.75], None),
    (3, 16, [57.5, 4.75], None),
    (16, 20, [38.9, 12.0], None),
    (16, 24, [62.4, 12.0], None),
    (20, 17, [38.9, 15.5], Some(WATER)),
    (24, 18, [62.4, 15.5], Some(WATER)),
    (17, 19, [44.0, 24.0], None),
    (18, 19, [58.0, 24.0], None),
    (0, 19, [36.75, 29.5], Some(SOUTH_EAST)),
    (21, 3, [34.5, 0.0], Some(KEY)),
    (3, 22, [64.5, 0.0], Some(KEY)),
];

/// 방 안에 있고 아직 끝내지 않았을 때의 자동 입력. 끝낸 뒤 나가는 것은 `garden::bot`이 한다.
pub(super) fn bot(bot: &Bot, at: f32) -> Input {
    let (p, w) = (bot.p, bot.w);
    let foot = Vec2::new(p.pos.x - at, p.pos.z);
    if foot.x > YARDS + 0.5 {
        // 지그재그에서는 트인 쪽에 선 다음에 나아간다.
        if (117.5..124.0).contains(&foot.x) && !bot.on(FLEE) && w.level.gates.iter().any(|g| g.group == FLEE && g.t < 1.0) {
            return Guide { bot, at, foot }.flee();
        }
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
        Some(0) if bot.open(4, 5) || Guide::inside(5, foot) => bot.to(LIGHTS[0]),
        Some(0) => bot.pen(),
        Some(1) if bot.open(8, 10) => bot.to(LIGHTS[1]),
        Some(1) => bot.fires(),
        Some(2) if bot.open(14, 15) => bot.to(LIGHTS[2]),
        Some(2) => bot.crack(),
        Some(_) if bot.open(20, 17) => bot.to(LIGHTS[3]),
        Some(_) => bot.water(),
        None if foot.x > 28.0 && foot.x < 36.0 && foot.y.abs() < 4.0 => bot.straight(32.0, 0.0),
        None => bot.to([if foot.x > 32.0 { 35.0 } else { 29.0 }, 3.0]),
    };
    Input { attack: input.attack || w.tick % 30 < 2 && sees_enemy(w, bot.bot.i) && !p.held.attack, ..input }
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
        if group == Some(CRACK) {
            let here = self.at..self.at + WIDE;
            return !self.bot.w.level.blocks.iter().any(|b| b.look == Look::Cracked && b.half.y > 0.0 && here.contains(&b.center.x));
        }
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

    /// 격자 우리 속에서 `asleep`인 공이나 깨어 있는 적.
    fn caged(&self, asleep: bool) -> Option<Vec2> {
        let spots = self.bot.w.level.enemies.iter().filter(|e| if asleep { e.ball.is_some() } else { e.alive }).map(|e| Vec2::new(e.pos.x - self.at, e.pos.z));
        spots.into_iter().find(|p| (0.0..9.0).contains(&p.x) && (5.5..16.0).contains(&p.y))
    }

    /// 제자리에서 `goal` 쪽으로 돌아섰으면 `then`을 누른다.
    fn face(&self, goal: Vec2, exact: f32, then: Input) -> Input {
        let p = self.bot.p;
        let way = (goal - self.foot).normalize_or_zero();
        let way = Vec3::new(way.x, 0.0, way.y);
        if p.facing.dot(way) > exact { then } else { self.bot.walk(p.pos + way * 1.5) }
    }

    fn shoot(&self, goal: Vec2) -> Input {
        self.face(goal, 0.9, Input { attack: true, ..Default::default() })
    }

    /// 이 스킬을 맡은 사람인지. 혼자면 둘 다 맡는다.
    fn mine(&self, spell: Spell) -> bool {
        self.bot.w.solo() || Spell::of(spell.element(), self.bot.i) == spell
    }

    /// `stand`에 서서 `goal`을 보고 스킬을 쓴다. 물줄기는 누르고 있는다.
    fn cast(&self, spell: Spell, stand: [f32; 2], goal: [f32; 2]) -> Input {
        let (w, i, p) = (self.bot.w, self.bot.i, self.bot.p);
        if self.foot.distance(stand.into()) > 0.9 {
            return self.to(stand);
        }
        if w.element(i) != Some(spell.element()) {
            // 화면이 문을 비추는 동안 누른 것은 듣지 않으므로 떼었다 다시 누른다.
            return Input { pick: Some(spell.element()).filter(|_| p.held.pick.is_none()), ..Default::default() };
        }
        let own = Spell::of(spell.element(), i) == spell;
        let press = spell == Spell::Jet || p.spell_wait == 0 && !(if own { p.held.spell } else { p.held.other });
        self.face(goal.into(), 0.99, Input { spell: press && own, other: press && !own, ..Default::default() })
    }

    /// `at`에 돌기둥이 서 있는지.
    fn raised(&self, at: [f32; 2]) -> bool {
        let spells = &self.bot.w.level.floor.as_ref().expect("방 안이다").spells;
        spells.pillar.as_ref().is_some_and(|p| Vec2::new(p.foot.x - self.at, p.foot.z).distance(at.into()) < 0.5)
    }

    /// 회오리로 공을 끌어다 한 발판에 놓고, 돌기둥으로 다른 발판을 누른다.
    fn pen(&self) -> Input {
        let [post, [_, z]] = PLATES;
        let ball = self.caged(true);
        if ball.is_some_and(|b| b.distance(PLATES[1].into()) < 1.4) && self.mine(Spell::Pillar) {
            return if self.raised(post) { Input::default() } else { self.cast(Spell::Pillar, [11.8, post[1]], post) };
        }
        let whirling = self.bot.w.level.floor.as_ref().is_some_and(|f| f.spells.whirl.is_some());
        let stand = if self.mine(Spell::Whirl) { [12.9, z] } else { [11.8, post[1]] };
        match (ball, self.caged(false)) {
            (Some(_), _) if self.mine(Spell::Whirl) && !whirling => self.cast(Spell::Whirl, stand, PLATES[1]),
            (None, Some(foe)) if self.foot.distance(stand.into()) < 0.9 => self.shoot(foe),
            _ => self.to(stand),
        }
    }

    /// 1P는 돌기둥으로 문을 열고, 2P는 바람을 타고 넘는다. 안에서 2P가 불을 붙이면 1P가 바람으로 옮긴다.
    fn fires(&self) -> Input {
        let (w, p) = (self.bot.w, self.bot.p);
        if (6..11).any(|n| Self::inside(n, self.foot)) {
            if p.ground.is_none() && p.pos.y > 1.5 && self.bot.i == 1 && self.foot.y > -9.0 {
                return Input { special: true, ..self.straight(9.5, -9.0) };
            }
            let lit = w.level.switches.iter().any(|s| s.group == FIRES && s.on_until >= w.tick);
            let (spell, stand) = (if lit { Spell::Gust } else { Spell::Ember }, [ROW[2][0] + self.bot.lane, -25.4]);
            return if self.mine(spell) { self.cast(spell, stand, ROW[2]) } else { self.to(stand) };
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
        if self.raised(LOAD) { self.to([17.5, -2.0]) } else { self.cast(Spell::Pillar, [7.6, 0.0], LOAD) }
    }

    /// 1P가 금 간 벽에 기름을 묻히면 2P가 터뜨린다.
    fn crack(&self) -> Input {
        let wall = [50.5, -13.0];
        let spells = &self.bot.w.level.floor.as_ref().expect("방 안이다").spells;
        let oiled = spells.oils.iter().any(|o| Vec2::new(o.at.x - self.at, o.at.z).distance(wall.into()) < 2.5);
        let spell = if oiled { Spell::Ember } else { Spell::Oil };
        let stand = [50.5 + self.bot.lane, -8.2];
        if self.mine(spell) { self.cast(spell, stand, wall) } else { self.to(stand) }
    }

    /// 2P가 비켜선 판을 얼리면 1P가 물받이를 채운다. 서쪽에서 볼 때 더 오래 트인다.
    fn water(&self) -> Input {
        let w = self.bot.w;
        let shield = w.level.floor.iter().flat_map(|f| &f.movers).find(|m| (self.at..self.at + WIDE).contains(&m.from.x)).expect("판이 있다");
        let open = shield.at(w.tick).x - self.at - SHIELD > BASIN[0] + 0.5;
        // 벽감은 앞에서만 보인다.
        let stand = [BASIN[0] + if self.mine(Spell::Jet) { -0.3 } else { 1.4 }, 11.5];
        match (open, shield.frost.holds(w.tick)) {
            (true, false) if self.mine(Spell::Frost) => self.cast(Spell::Frost, stand, BASIN),
            (true, true) if self.mine(Spell::Jet) => self.cast(Spell::Jet, stand, BASIN),
            _ => self.to(stand),
        }
    }

    /// 1P가 격자 속 발판에 돌기둥을 세우고 2P가 화로를 켠다.
    fn flee(&self) -> Input {
        let lit = self.bot.w.level.switches.iter().any(|s| s.group == FLEE && s.kind == SwitchKind::Brazier && s.on_until >= self.bot.w.tick);
        match () {
            _ if !self.raised(BRAKE) && self.mine(Spell::Pillar) => self.cast(Spell::Pillar, [118.7, 3.6], BRAKE),
            _ if !lit && self.mine(Spell::Ember) => self.cast(Spell::Ember, [118.7, 1.6], TORCH),
            _ => Input::default(),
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
                let lit: &[usize] = if camp.is_some_and(|c| c > 2) { &[KEY, CAGE] } else { &[] };
                trial(ROOM, (WIDE, ENTER.0), players, (camp, lit), None);
            }
        }
    }

    /// 자물쇠의 등불 번호와, 여는 문과, 두 스킬.
    const LOCKS: [(usize, usize, [Spell; 2]); 5] = [
        (0, PEN, [Spell::Pillar, Spell::Whirl]),
        (1, FIRES, [Spell::Gust, Spell::Ember]),
        (2, CRACK, [Spell::Oil, Spell::Ember]),
        (3, WATER, [Spell::Jet, Spell::Frost]),
        (4, FLEE, [Spell::Pillar, Spell::Ember]),
    ];

    fn opened(w: &World, group: usize) -> bool {
        if group == CRACK {
            return w.level.blocks.iter().all(|b| b.look != Look::Cracked || b.half.y == 0.0);
        }
        w.level.gates.iter().any(|g| g.group == group && g.t >= 1.0)
    }

    /// 앞의 등불을 켜 둔 방. `n`이 4면 달아나는 길의 문 앞에서 시작한다.
    fn before(n: usize, players: &[usize]) -> World {
        let lit = if n == 4 { vec![KEY, CAGE] } else { LAMPS[..n].to_vec() };
        start((build, WIDE, ENTER.0), players, (Some(if n == 4 { 4 } else { 0 }), &lit))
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
                    let far = w.players.iter().flatten().all(|p| n < 4 || p.pos.x < 124.0);
                    assert!(ban.is_none() || far, "{group} {players:?} {ban:?}");
                }
            }
        }
    }

    /// `at`에 서서 `goal`을 본다.
    fn put(w: &mut World, i: usize, at: [f32; 2], goal: [f32; 2]) {
        let p = w.players[i].as_mut().unwrap();
        let feet = Vec3::new(at[0], crate::RADIUS, at[1]);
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
            put(&mut w, 0, [11.8, plate[1]], plate);
            w.step([Input { spell: t % 43 == 1, ..Input::IDLE }, Input::IDLE]);
        }
        let pillar = &w.level.floor.as_ref().unwrap().spells.pillar;
        assert!(pillar.is_some() && !opened(&w, PEN), "{pillar:?}");
        for (side, (z, near)) in (0..2).flat_map(|s| (0..19).flat_map(move |z| [-2.5, 0.0, 2.5].map(|n| (s, (6.0 + z as f32 * 0.5, n))))) {
            let mut w = before(0, &[0, 1]);
            w.level.enemies.retain(|e| e.nest);
            w.level.enemies[0].pos += Vec3::new(1.5, 0.0, near);
            w.strike(0, crate::rpg::SMASH, true);
            w.heroes[0].element = Element::Earth;
            put(&mut w, 0, [11.8, PLATES[side][1]], PLATES[side]);
            w.step(IDLE);
            w.step([Input { spell: true, ..Input::IDLE }, Input::IDLE]);
            (0..60).for_each(|_| w.step(IDLE));
            w.heroes[0].element = Element::Wind;
            let ball = [w.level.enemies[0].pos.x, w.level.enemies[0].pos.z];
            put(&mut w, 0, [9.9, z], ball);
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
            put(&mut w, 1, [dark.x, -26.0], [dark.x, dark.z]);
            w.step([Input::IDLE, Input { spell: t % 2 == 0, ..Input::IDLE }]);
            most = most.max(w.level.switches.iter().filter(|s| s.group == FIRES && s.on_until >= w.tick).count());
        }
        assert!((2..4).contains(&most), "{most}");
    }

    /// 기름을 어디서 던져 셋을 이어 터뜨려도 나란한 화로에는 불이 붙지 않는다. 장화를 신고 돌기둥 위에서 2단으로 뛰어 던져도 같다.
    #[test]
    fn oil_never_lights_the_row() {
        for (boots, high) in [(false, 0.0), (true, 0.0), (true, 3.0), (true, 7.4), (true, 11.0)] {
            for (z, gap, aim) in [-23.4, -25.4, -27.2].into_iter().flat_map(|z| [0.0, 1.3, 2.6, 4.0].into_iter().flat_map(move |g| [-31.0, -20.0].map(|a| (z, g, a)))) {
                let mut w = before(1, &[0, 1]);
                w.level.enemies.clear();
                if boots {
                    w.party.wares.push(crate::rpg::Ware::Boots);
                }
                w.heroes.iter_mut().for_each(|h| h.element = Element::Fire);
                // 켜 둔 등불의 문을 비추는 동안에는 스킬이 듣지 않는다.
                (0..300).for_each(|_| w.step(IDLE));
                for n in [0.0, -1.0, 1.0] {
                    let x = ROW[2][0] + n * gap;
                    put(&mut w, 0, [x, z], [x, aim]);
                    w.players[0].as_mut().unwrap().pos.y += high;
                    w.step([Input { spell: true, ..Input::IDLE }, Input::IDLE]);
                    (0..40).for_each(|_| w.step(IDLE));
                }
                let oils: Vec<_> = w.level.floor.as_ref().unwrap().spells.oils.iter().map(|o| o.at).collect();
                assert_eq!(oils.len(), 3, "{boots} {high} {z} {gap} {aim}");
                // 폭발이 닿는지만 본다. 불씨가 화로를 먼저 겨누지 않게 기름에 바로 불을 붙인다.
                let tick = w.tick;
                w.level.floor_mut().spells.oils[0].fuse = Some(tick + 4);
                for _ in 0..90 {
                    w.step(IDLE);
                    let lit = w.level.switches.iter().filter(|s| s.group == FIRES && s.on_until >= w.tick).count();
                    assert!(lit == 0 && !opened(&w, FIRES), "장화 {boots} 높이 {high} {z} {gap} {aim}: {oils:?} 폭발이 화로 {lit}개를 켰다");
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
        for y in [0.75, 3.75, 9.0] {
            let at = |(x, z): (i32, i32)| Vec3::new(x as f32 * STEP, y, z as f32 * STEP);
            let free = |s| !w.level.blocks.iter().any(|b| b.push_out(at(s), crate::ball::BALL_RADIUS - 0.01).is_some());
            let mut seen = std::collections::HashSet::from([(160, -200)]);
            let mut next = vec![(160, -200)];
            while let Some((x, z)) = next.pop() {
                for [px, pz] in ROW {
                    let gap = Vec2::new(px - x as f32 * STEP, pz - z as f32 * STEP).length() - crate::ball::BALL_RADIUS;
                    assert!(gap > 3.5, "높이 {y}: ({x}, {z})/10의 공이 화로에서 {gap}");
                }
                let sides = [(x + 1, z), (x - 1, z), (x, z + 1), (x, z - 1)];
                next.extend(sides.into_iter().filter(|&s| s.0 > 0 && s.0 < 265 && s.1 > -320 && s.1 < -55 && free(s) && seen.insert(s)));
            }
            assert!(seen.contains(&(170, -305)) && seen.contains(&(96, -260)), "높이 {y}");
        }
    }

    /// 판을 얼리지 않으면, 틱마다 가장 잘 보이는 자리로 옮겨 다니며 뿌려도 물받이가 차지 않는다.
    #[test]
    fn the_basin_never_fills_behind_a_moving_shield() {
        const TICKS: usize = 260 * 2;
        let mut wet = [false; TICKS];
        for (x, z, aim) in (0..18).flat_map(|x| [6.5, 9.0, 11.0, 12.4].into_iter().flat_map(move |z| [-1.2, 0.0, 1.2].map(|a| (41.0 + x as f32, z, a)))) {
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
        for tick in (200..5000).step_by(400) {
            for (players, i) in [(&[0, 1][..], 0), (&[0, 1], 1), (&[0], 1), (&[1], 0)] {
                trial(ROOM, (WIDE, ENTER.0), players, (None, &[]), Some((tick, i)));
            }
        }
    }
}
