//! 성벽 위 달리기. 앞의 방들이 하나씩 가르친 것을 멈추지 않고 쓴다. 자리는 `docs/LEVEL_DESIGN.md` 5장의 것이고, x는 방의 서쪽 끝부터 잰다.
//!
//! 질주 | 부서진 성가퀴 | 볼링 복도와 금 간 담 | 톱니 굴뚝 | 두 줄 성벽 | 높은 바람개비 | 풍향계 | 씨앗 비 | 도개교 | 덩굴 벼랑 | 방패 뒤의 물받이 | 무너지는 성벽 | 문 앞
//!
//! 달리는 동안에는 원소를 4초에 한 번 넘게 바꾸지 않게 장치를 띄워 놓는다. 1P와 2P의 짝은 기름과 불씨, 물줄기와 불씨, 돌풍과 불씨와 회오리, 돌기둥과 불씨, 돌기둥과 덩굴, 물줄기와 얼리기의 차례다.

use std::f32::consts::FRAC_PI_2;

use glam::{Quat, Vec2, Vec3};

use super::WALL;
use super::tree::{post, spring};
use super::yard::twice;
use crate::camera::{BEHIND, FRONT, Shot, View, Way};
use crate::castle::{Blade, Drop, HEDGE, Mover, sees_enemy};
use crate::level::{Block, EnemyKind, Lesson, Level, Look, Sign, Switch, SwitchKind};
use crate::rooms::{Bot, bell, plate, slide};
use crate::rpg::{Element, STAR};
use crate::spell::Spell;
use crate::{Input, World};

pub(super) const WIDE: f32 = 530.0;
/// 앞마당에서 들어서는 자리와, 무대로 나가는 문.
/// 뒤에서 보는 카메라를 가리지 않게 북쪽을 등지고, 카메라가 서쪽 벽에 막히지 않게 안쪽에 둔다.
pub(super) const ENTER: (Vec3, Vec3) = (Vec3::new(17.0, 0.0, -4.6), Vec3::Z);
pub(super) const LEAVE: Vec3 = Vec3::new(526.0, 24.0, 0.0);
const DEEP: [f32; 2] = [-16.0, 16.0];
/// 성벽 길의 남북 끝. 그 밖은 바람 그물이 받는다.
const WALK: [f32; 2] = [-6.0, 6.0];

/// 북쪽에 나란히 선 무너진 옛 성벽의 서쪽 끝, 동쪽 끝, 윗면. 짧게 자주 뛰는 윗길이고, 앞의 것은 긴 틈 셋을 돌아간다.
pub const OLD: [[f32; 3]; 17] = [
    [14.0, 23.0, 1.6], [28.0, 41.0, 3.2], [46.0, 60.0, 4.6], [65.0, 79.0, 4.6], [84.0, 94.0, 3.2], [99.0, 107.0, 4.2], [112.0, 119.0, 4.6], [124.0, 131.0, 4.2], [136.0, 143.0, 3.0], [147.5, 154.0, 1.6],
    [394.0, 405.0, 25.4], [410.0, 420.0, 26.6], [425.0, 435.0, 27.4], [440.0, 450.0, 27.4], [455.0, 465.0, 26.6], [470.0, 480.0, 26.0], [485.0, 496.0, 25.2],
];
/// 옛 성벽의 남북 끝.
pub const OLD_DEEP: [f32; 2] = [-14.0, -8.6];
/// 첫 질주의 남쪽에 붙은 낮은 뜰: 서쪽 끝, 동쪽 끝, 윗면.
pub const YARD: [f32; 3] = [24.0, 84.0, -2.2];
/// 처음부터 보이는 큰 탑. 마지막 굴뚝을 오르면 그 곁을 지난다.
pub const KEEP: [Vec3; 2] = [Vec3::new(372.0, 0.0, -16.0), Vec3::new(386.0, 46.0, -8.0)];

// 스위치의 번호. 두 줄 성벽의 첫 문은 두 줄의 장치를 다 켜야 함께 열린다.
const FIRST: usize = WALL + 1;
const VANE: usize = WALL + 5;
const BRIDGE: usize = WALL + 6;
const SPRING: usize = WALL + 7;
/// 벼랑의 말뚝을 깨우는 발판과, 먼저 오른 사람이 짝에게 내놓는 계단.
const PAD: usize = WALL + 8;
const STAIR: usize = WALL + 9;

/// 복도의 끝을 막은 금 간 담의 서쪽 면.
const CRACK: f32 = 173.0;
/// 두 줄 성벽을 가로막는 문틀의 x. 가운데 것은 문짝 없이 트여 있다.
const GATES: [f32; 3] = [228.0, 248.0, 266.0];
/// 첫 문을 함께 여는 남쪽 줄의 물받이와 북쪽 줄의 화로. 두 줄 사이의 칸막이가 제 줄에서만 보이게 한다.
const KEYS: [Vec3; 2] = [Vec3::new(225.5, 13.2, 1.2), Vec3::new(225.5, 13.2, -1.2)];
/// 칸막이의 서쪽 끝. 줄을 바꾸려면 그 앞으로 돌아간다.
const SCREEN: f32 = 219.0;
/// 회오리에서 한 번 더 뛰어야 보이는 바람개비.
const HIGH: Vec3 = Vec3::new(264.6, 19.7, 0.0);
/// 바람개비 밑의 화로. 1P가 돌기둥이나 장화로 혼자 떠올라도 2P가 불을 켜야 문이 열린다.
const FLAME: Vec3 = Vec3::new(263.6, 12.9, 0.0);
/// 풍향계의 두 팔이 오가는 x.
const ARMS: [f32; 2] = [279.0, 295.0];
/// 도개교를 올리는, 막 속의 발판과 화로.
const LEVERS: [Vec3; 2] = [Vec3::new(320.0, 12.0, -4.0), Vec3::new(336.0, 14.9, 4.0)];
/// 벼랑의 발판과 꼭대기의 말뚝. 말뚝은 벼랑의 끝에 맞춰야 다리의 끝이 턱이 되지 않는다. 바닥에서는 너무 가팔라 덩굴이 붙지 않고, 발판에 솟은 돌기둥 위에서만 닿는다.
const FOOT: Vec3 = Vec3::new(365.6, 11.5, 0.0);
const STAKE: Vec3 = Vec3::new(380.0, 24.0, 0.0);
/// 벼랑 밑의 서쪽 끝, 동쪽 끝, 윗면. 장화를 신고 돌기둥에서 두 번 뛰면 11.9m라, 12m 벼랑에 닿지 않게 파 놓는다.
const PIT: [[f32; 3]; 3] = [[362.0, 362.8, 12.0], [362.8, 367.0, FOOT.y], [367.0, 380.0, 11.0]];
/// 먼저 오른 사람이 짝에게 내놓는 디딤판의 윗면.
const STEPS: [Vec3; 2] = [Vec3::new(373.0, 16.0, 0.0), Vec3::new(377.6, 20.0, 0.0)];
/// 방패가 오르내리며 가리는 물받이. 눈높이에 있어 어디에 서도 방패가 거의 다 올라야 보인다.
const BASIN: Vec3 = Vec3::new(385.5, 24.6, 9.4);
/// 방패의 밑면이 가장 낮은 높이와 오르는 거리. 한 번 오르내리는 5초 가운데 1.3초만 보여, 얼리지 않으면 물이 다 차기 전에 샌다.
const SHIELD: [f32; 2] = [21.6, 3.5];
const SHIELD_TICKS: u32 = 300;
/// 무너지는 성벽의 성한 조각과, 그 사이에서 들썩이는 조각의 가운데.
const PIECES: [[f32; 2]; 4] = [[390.0, 408.0], [422.0, 438.0], [452.0, 470.0], [484.0, 530.0]];
const LOOSE: [f32; 2] = [415.0, 477.0];
/// 두 조각 사이에 빗물이 고인 자리. 얼리면 뛰지 않고 달린다.
const PUDDLE: f32 = 445.0;
/// 무너짐이 따라오는 빠르기. 달리는 사람보다 조금 느리다.
const CRUMBLE: f32 = 11.0;

pub(super) fn build(l: &mut Level, at: f32) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(at + x, y, z);
    let [north, south] = DEEP;
    l.fence([at, at + WIDE], DEEP, [6.0, 34.0, HEDGE, HEDGE]);

    // 1 성벽 질주
    for [west, east] in [[0.0, 96.0], [148.0, 184.0]] {
        l.ground([at + west, at + east], WALK);
    }
    // 달리는 길 양옆의 다른 길. 윗길은 옛 성벽 위로, 아랫길은 낮은 뜰로 가고 끝에서 다시 만난다.
    for [west, east, top] in OLD {
        l.wall(v(west, top - if top > 20.0 { 24.0 } else { 9.0 }, OLD_DEEP[0]), v(east, top, OLD_DEEP[1]), Look::Prop);
    }
    let [west, east, top] = YARD;
    l.wall(v(west, top - 6.0, WALK[1]), v(east, top, 15.0), Look::Prop);
    l.wall(v(east - 5.0, top, WALK[1]), v(east, top / 2.0, 10.0), Look::Prop);
    l.wall(v(KEEP[0].x, KEEP[0].y, KEEP[0].z), v(KEEP[1].x, KEEP[1].y, KEEP[1].z), Look::Prop);
    // 2 부서진 성가퀴: 13, 10, 13m 틈
    l.wall(v(109.0, -4.0, -4.0), v(117.0, 0.0, 4.0), Look::Prop);
    l.wall(v(127.0, -4.0, -4.0), v(135.0, 2.0, 4.0), Look::Prop);
    // 달리며 덩굴로 이을 수 있는 말뚝. 뛰어 건너도 된다.
    for (x, y) in [(109.0, 0.0), (127.0, 2.0), (148.0, 0.0)] {
        l.anchor(v(x, y, 0.0), None);
    }
    // 3 볼링 복도: 셋이 한 줄로 막아선다.
    for [from, to] in [[-6.0, -3.6], [3.6, 6.0]] {
        l.wall(v(155.0, 0.0, from), v(174.0, 2.2, to), Look::Hedge);
    }
    l.add_nest(EnemyKind::Chaser, v(158.0, 0.6, 0.0), Vec3::Z);
    l.add_enemy(EnemyKind::Chaser, v(164.0, 0.6, 0.0), Vec3::Z);
    l.add_enemy(EnemyKind::Spiky, v(170.0, 0.6, 0.0), Vec3::Z * 0.8);
    // 복도의 끝은 금 간 담이 막는다. 1P가 기름을 묻히고 2P가 불을 붙인다.
    for [from, to] in [[north, -3.6], [3.6, south]] {
        l.wall(v(CRACK, -6.0, from), v(CRACK + 1.0, 16.0, to), Look::Prop);
    }
    l.wall(v(CRACK, 0.0, -3.6), v(CRACK + 1.0, 6.0, 3.6), Look::Cracked);
    l.wall(v(CRACK, 6.0, -3.6), v(CRACK + 1.0, 16.0, 3.6), Look::Prop);
    l.wall(v(CRACK, 16.0, north), v(CRACK + 1.0, 60.0, south), Look::Unseen);
    post(l, Lesson::Cast(Element::Fire), v(CRACK - 0.4, 7.6, 0.0), Vec3::Z);
    // 4 톱니 굴뚝: 톱니 둘이 엇갈려 갱을 가로지른다.
    l.wall(v(184.0, 0.0, WALK[0]), v(210.0, 12.0, WALK[1]), Look::Prop);
    l.wall(v(178.6, 3.0, WALK[0]), v(179.2, 13.0, WALK[1]), Look::Prop);
    l.rough(at + 179.4, 1.0, [3.0, 13.0], WALK);
    l.rough(at + 184.0, -1.0, [0.0, 11.3], WALK);
    for (y, phase) in [(5.0, 0.0), (9.0, 0.5)] {
        l.floor_mut().blades.push(Blade { from: v(180.2, y, 0.0), to: v(183.2, y, 0.0), period: 180, phase, radius: 0.7, lamp: None, frost: Default::default() });
    }

    // 5 두 줄 성벽: 남쪽 줄의 물받이와 북쪽 줄의 화로를 다 켜야 두 줄의 문이 함께 열린다.
    for z in [-4.0, 4.0] {
        l.wall(v(214.0, 0.0, z - 2.3), v(274.0, 12.0, z + 2.3), Look::Prop);
        l.floor_mut().blades.push(Blade { from: v(255.0, 12.9, z - 2.0), to: v(255.0, 12.9, z + 2.0), period: 200, phase: z / 16.0, radius: 0.8, lamp: None, frost: Default::default() });
        l.add_enemy(EnemyKind::Spiky, v(242.0, 12.6, z), Vec3::Z * 0.5);
    }
    for (n, x) in GATES.into_iter().enumerate() {
        let [a, b] = [x - 0.4, x + 0.4];
        for [from, to] in [[north, -6.0], [-2.0, -1.7], [1.7, 2.0], [6.0, south]] {
            l.wall(v(a, 0.0, from), v(b, 16.0, to), Look::Prop);
        }
        l.wall(v(a, 0.0, -1.7), v(b, 12.0, 1.7), Look::Prop);
        l.wall(v(a, 12.0, -1.7), v(b, 16.0, 1.7), Look::Barrier);
        // 문틀이 얇으면 카메라가 가리는 벽으로 치지 않아, 지나온 사람을 문 너머에서 보게 된다.
        l.wall(v(a, 16.0, north), v(b, 17.0, south), Look::Prop);
        l.wall(v(a, 17.0, north), v(b, 60.0, south), Look::Unseen);
        for z in [4.0, -4.0].into_iter().filter(|_| n != 1) {
            let group = if n == 0 { FIRST } else { VANE };
            let block = l.wall(v(a, 12.0, z - 2.0), v(b, 16.0, z + 2.0), Look::Gate(group));
            slide(l, group, block, Vec3::NEG_Y * 4.2, true);
        }
    }
    l.wall(v(SCREEN, 8.0, -0.2), v(GATES[0] - 0.4, 18.0, 0.2), Look::Prop);
    for (kind, key) in [(SwitchKind::Basin, KEYS[0]), (SwitchKind::Brazier, KEYS[1])] {
        let side = key.z.signum();
        l.wall(v(key.x - 0.6, 8.0, (side * 0.2).min(side * 1.7)), v(key.x + 0.6, 12.2, (side * 0.2).max(side * 1.7)), Look::Prop);
        l.switches.push(Switch { kind, ..bell(FIRST, Vec3::X * at + key, None) });
    }
    for (player, element, z) in [(0, Element::Water, 4.0), (1, Element::Fire, -4.0)] {
        l.signs.push(Sign { lesson: Lesson::Cast(element), player, pos: v(GATES[0] - 0.6, 17.0, z), across: Vec3::Z });
        l.signs.push(Sign { lesson: Lesson::Cast(Element::Wind), player, pos: v(GATES[1] - 0.6, 17.0, z), across: Vec3::Z });
    }
    // 끝의 문 앞에서 두 줄이 만난다. 깊은 받침 위의 바람개비는 2P의 회오리에 떠서 한 번 더 뛴 1P에게만 보인다.
    l.wall(v(256.6, 0.0, -1.7), v(265.6, 12.0, 1.7), Look::Prop);
    let [west, east] = [261.6, 265.6];
    l.wall(v(west, 16.6, -2.2), v(east, 17.0, 2.2), Look::Prop);
    // 밑에서도 바람개비가 비쳐 보인다. 막은 스킬을 지나 보내므로 돌풍은 그 뒤의 보이지 않는 벽이 막는다.
    l.wall(v(west, 17.0, -2.2), v(west + 0.2, 19.6, 2.2), Look::Barrier);
    l.wall(v(west + 0.2, 17.0, -2.2), v(west + 0.4, 19.6, 2.2), Look::Unseen);
    for z in [-2.0, 2.0] {
        l.wall(v(west + 0.4, 17.0, z - 0.2), v(east, 22.0, z + 0.2), Look::Prop);
    }
    l.switches.push(Switch { kind: SwitchKind::Vane, ..bell(VANE, Vec3::X * at + HIGH, None) });
    l.switches.push(Switch { kind: SwitchKind::Brazier, ..bell(VANE, Vec3::X * at + FLAME, Some(900)) });
    // 두 번 뛰어야 닿는 북쪽 창턱
    l.slab(v(239.0, 17.6, -7.2), Vec2::new(5.0, 1.6), Look::Prop);
    // 6 풍향계: 엇갈려 도는 두 팔 가운데 하나를 탄다.
    for (z, phase) in [(-3.0, 0.0), (3.0, 0.5)] {
        l.mover(v(ARMS[0], 12.0, z), v(ARMS[1], 12.0, z), Vec2::new(5.0, 4.0), 6.0, phase);
    }

    // 7 씨앗 비: 줄지어 떨어지는 돌이 4초마다 서쪽으로 훑고 지나간다.
    l.wall(v(300.0, 0.0, WALK[0]), v(340.0, 12.0, WALK[1]), Look::Prop);
    for (n, x) in [330.0, 314.0, 307.0].into_iter().enumerate() {
        for z in [-4.8, -2.4, 0.0, 2.4, 4.8] {
            l.floor_mut().drops.push(Drop { top: v(x, 22.0, z), floor: 12.0, period: 240, late: n as u32 * 35, lamp: false, when: None, on: false, frost: Default::default() });
        }
    }
    l.wall(v(309.5, 12.0, 1.0), v(311.5, 14.0, 6.0), Look::Prop);
    l.wall(v(324.0, 12.0, -6.0), v(326.0, 14.0, -1.0), Look::Prop);
    // 8 도개교: 1P가 막 속의 발판에 돌기둥을 세우고, 그동안 2P가 화로를 켠다.
    l.wall(v(334.0, 12.0, 2.0), v(338.0, 14.0, 6.0), Look::Prop);
    plate(l, BRIDGE, Vec3::X * at + LEVERS[0], None);
    l.switches.push(Switch { kind: SwitchKind::Brazier, ..bell(BRIDGE, Vec3::X * at + LEVERS[1], Some(900)) });
    for (from, to) in [((318.2, 12.0, -5.8), (318.4, 16.2, -2.2)), ((321.6, 12.0, -5.8), (321.8, 16.2, -2.2)), ((318.4, 12.0, -5.8), (321.6, 16.2, -5.6)), ((318.4, 12.0, -2.4), (321.6, 16.2, -2.2)), ((318.2, 16.2, -5.8), (321.8, 16.4, -2.2))] {
        l.wall(v(from.0, from.1, from.2), v(to.0, to.1, to.2), Look::Barrier);
    }
    // 위에서 보기 전, 팔을 타고 오는 동안 읽는다.
    for (player, element, z) in [(0, Element::Earth, -4.6), (1, Element::Fire, 4.6)] {
        l.signs.push(Sign { lesson: Lesson::Cast(element), player, pos: v(300.6, 16.5, z), across: Vec3::Z });
    }
    l.blocks.push(Block { center: v(351.0, 2.65, 0.0), half: Vec3::new(2.5, 0.35, 11.0), rot: Quat::from_rotation_y(-FRAC_PI_2), look: Look::Gate(BRIDGE) });
    slide(l, BRIDGE, l.blocks.len() - 1, Vec3::Y * 9.0, true);
    for [from, to] in [[north, -2.5], [2.5, south]] {
        l.wall(v(362.0, 0.0, from), v(362.8, 17.0, to), Look::Prop);
    }
    l.wall(v(362.0, 17.0, north), v(362.8, 18.0, south), Look::Prop);
    l.wall(v(362.0, 18.0, north), v(362.8, 60.0, south), Look::Unseen);
    let door = l.wall(v(362.0, 12.0, -2.5), v(362.8, 17.0, 2.5), Look::Gate(BRIDGE));
    slide(l, BRIDGE, door, Vec3::NEG_Y * 5.2, true);

    // 9 덩굴 벼랑: 발판에 선 2P를 1P가 돌기둥으로 올려 주면, 2P가 꼭대기의 말뚝까지 다리를 놓는다.
    for [west, east, top] in PIT {
        l.wall(v(west, 0.0, WALK[0]), v(east, top, WALK[1]), Look::Prop);
    }
    l.wall(v(380.0, 0.0, WALK[0]), v(390.0, 24.0, WALK[1]), Look::Prop);
    plate(l, PAD, Vec3::X * at + FOOT, None);
    l.anchor(Vec3::X * at + STAKE, Some(PAD));
    crate::rooms::sign(l, Lesson::Cast(Element::Earth), v(371.0, 15.4, -5.6));
    // 한 사람이 오르면 계단이 나타나, 뒤처진 짝도 두 번 뛰어 오른다.
    l.switches.push(Switch { kind: SwitchKind::Touch, ..bell(STAIR, v(383.0, 24.5, 0.0), None) });
    for top in STEPS.map(|step| Vec3::X * at + step) {
        l.mover(top, top, Vec2::new(3.6, 8.0), 4.0, 0.0);
        l.floor_mut().movers.last_mut().expect("방금 놓았다").group = Some(STAIR);
    }
    // 10 방패 뒤의 물받이: 2P가 방패를 올라간 채로 얼리면 1P가 물을 채운다.
    for [from, to] in [[north, -2.0], [2.0, south]] {
        l.wall(v(390.0, 24.0, from), v(390.8, 32.0, to), Look::Prop);
    }
    l.wall(v(390.0, 28.0, -2.0), v(390.8, 32.0, 2.0), Look::Prop);
    l.wall(v(390.0, 32.0, north), v(390.8, 60.0, south), Look::Unseen);
    let door = l.wall(v(390.0, 24.0, -2.0), v(390.8, 28.0, 2.0), Look::Gate(SPRING));
    slide(l, SPRING, door, Vec3::NEG_Y * 4.2, true);
    for (from, to) in [((383.6, 20.0, 7.5), (384.0, 29.4, 10.4)), ((387.0, 20.0, 7.5), (387.4, 29.4, 10.4)), ((384.0, 20.0, 10.0), (387.0, 29.4, 10.4)), ((384.0, 20.0, 7.5), (387.0, 21.0, 10.0)), ((384.0, 29.0, 7.5), (387.0, 29.4, 10.0)), ((385.0, 21.0, 8.9), (386.0, 23.6, 9.9))] {
        l.wall(v(from.0, from.1, from.2), v(to.0, to.1, to.2), Look::Prop);
    }
    // 막은 방패에 바싹 붙인다. 몸이 들어갈 틈이 있으면 방패 밑으로 들어가 얼리지 않고 채운다.
    l.wall(v(383.4, 20.0, 6.7), v(387.6, 28.0, 6.9), Look::Barrier);
    l.switches.push(Switch { kind: SwitchKind::Basin, ..bell(SPRING, Vec3::X * at + BASIN, None) });
    let [low, rise] = SHIELD;
    let block = l.wall(v(383.4, low, 7.1), v(387.6, low + 8.0, 7.4), Look::Gate(SPRING));
    let from = l.blocks[block].center;
    l.floor_mut().movers.push(Mover { block, from, to: from + Vec3::Y * rise, period: SHIELD_TICKS, phase: 0.0, group: None, arm: None, frost: Default::default() });
    post(l, Lesson::Cast(Element::Water), v(BASIN.x, 31.4, 7.6), Vec3::NEG_X);

    // 11 무너지는 성벽: 떨어지는 돌이 동쪽으로 달려가고, 성벽 조각은 차례로 들썩인다.
    for [west, east] in PIECES {
        l.wall(v(west, 0.0, WALK[0]), v(east, 24.0, WALK[1]), Look::Prop);
    }
    for (n, x) in LOOSE.into_iter().enumerate() {
        l.mover(v(x, 24.0, 0.0), v(x, 21.6, 0.0), Vec2::new(8.0, 10.0), 4.0, n as f32 / 3.0);
    }
    l.pool(v(PUDDLE, 24.0, 0.0), Vec2::new(14.0, 12.0), 2.0, None);
    for x in [397.0, 403.0, 426.0, 430.0, 434.0, 456.0, 461.0, 466.0, 488.0, 493.0, 498.0, 503.0] {
        let late = ((x - PIECES[0][0]) / CRUMBLE * 60.0) as u32 % 360;
        l.floor_mut().drops.push(Drop { top: v(x, 34.0, 0.0), floor: 24.0, period: 360, late, lamp: false, when: None, on: false, frost: Default::default() });
    }
    // 방패 문의 벽은 y 24에서 시작한다. 그 밑의 옆을 막지 않으면 벼랑에서 벗어나 문을 돌아간다.
    for [from, to] in [[north, WALK[0]], [WALK[1], south]] {
        l.wall(v(390.0, 0.0, from), v(390.8, 24.0, to), Look::Unseen);
    }
    // 12 문 앞에서
    l.switches.push(bell(WALL, v(519.0, 26.4, 0.0), None));

    l.net([at, at + 184.0], DEEP, -5.2);
    l.net([at + 184.0, at + WIDE], DEEP, 7.0);
    l.net([at + 380.0, at + WIDE], DEEP, 19.0);
    let floor = l.floor_mut();
    let coins = [
        (20.0, 1.0, 0.0, 2), (50.0, 3.5, 0.0, 2), (80.0, 7.0, 0.0, 1), (131.0, 4.0, 0.0, 1), (181.7, 13.6, 0.0, 1), (238.2, 18.6, -7.0, 1), (257.0, 13.0, -4.0, 1), (257.0, 13.0, 4.0, 1),
        (287.0, 15.4, 0.0, 1), (310.5, 15.0, 3.5, 1), (325.0, 15.0, -3.5, 1), (371.7, 19.6, 0.0, 1), (406.0, 25.0, 0.0, 1), (436.0, 25.0, 0.0, 1), (468.0, 25.0, 0.0, 1),
        // 옆길의 것
        (34.0, 4.2, -11.0, 1), (72.0, 5.6, -11.0, 1), (115.0, 5.6, -11.0, 1), (40.0, -1.2, 12.0, 1), (66.0, -1.2, 12.0, 1), (430.0, 28.4, -11.0, 1), (475.0, 27.0, -11.0, 1),
    ];
    floor.coins.extend(coins.into_iter().flat_map(|(x, y, z, count)| (0..count).map(move |n| v(x + n as f32 * 1.6, y, z))));
    // 꼬마별 대롱은 창턱에서 반짝인다.
    floor.finds.push((v(240.4, 18.4, -7.0), STAR));
    floor.camps.extend([(6.5, 0.0, 3.0), (152.0, 0.0, 2.0), (189.0, 12.0, 2.0), (260.0, 12.0, -5.0), (302.5, 12.0, 2.0), (365.5, FOOT.y, 2.0), (383.0, 24.0, -2.0), (454.0, 24.0, 2.0), (510.0, 24.0, 2.0)].map(|(x, y, z)| v(x, y, z)));
    for (x, y, z, big) in [(151.0, 0.8, 4.0, false), (206.0, 12.8, 4.0, false), (271.0, 12.8, 4.0, false), (365.4, FOOT.y + 0.8, 4.0, false), (514.0, 24.8, 4.0, true), (53.0, -1.4, 12.5, false)] {
        l.add_fruit(v(x, y, z), big);
    }

    // 달리는 길은 등 뒤에서, 갱은 옆에서, 씨앗 비는 위에서 본다. 무너지는 성벽에서는 앞질러 돌아보아 뒤쫓는 돌과 다음 조각이 함께 보인다. 앞에 적은 구역이 먼저다.
    let side = View::side(Vec3::NEG_Z, Vec3::ZERO);
    let line = |dir: Vec3, shot: Shot| View::Chase { way: Way::Line(dir), shot };
    let sprint = Shot { lens: 68.0, ..BEHIND };
    for (from, to, view) in [
        ((0.0, -20.0), (96.0, 60.0), line(Vec3::X, sprint)),
        // 틈 너머의 내려설 자리가 보이게 높인다.
        ((96.0, -20.0), (149.0, 60.0), line(Vec3::X, Shot { back: 12.0, up: 7.0, ..BEHIND })),
        ((174.5, -20.0), (184.0, 13.4), side),
        // 받침 속의 바람개비가 내려다보이게 높인다.
        ((255.8, 8.0), (265.5, 60.0), line(Vec3::X, Shot { back: 9.5, up: 8.5, ahead: 6.0, aim: 3.5, lens: 66.0, solid: true })),
        // 문틀의 밑으로 따라 들어가게 낮춘다.
        ((212.0, 8.0), (268.0, 60.0), line(Vec3::X, Shot { back: 11.0, up: 3.2, ..BEHIND })),
        ((299.0, 8.0), (340.0, 60.0), View::top(Vec3::X)),
        ((340.0, -20.0), (364.0, 60.0), View::behind(Vec3::X)),
        ((364.0, -20.0), (380.5, 60.0), side),
        // 남쪽의 방패와 동쪽의 문이 함께 보이게 비스듬히 선다.
        ((380.5, 8.0), (390.0, 60.0), line(Vec3::new(0.6, 0.0, 0.8), Shot { back: 9.0, up: 5.0, ..BEHIND })),
        ((391.5, 8.0), (506.0, 60.0), line(Vec3::new(-1.0, 0.0, -1.0).normalize(), Shot { back: 17.0, up: 8.0, ..FRONT })),
        ((-1.0, -20.0), (WIDE + 1.0, 60.0), View::follow(Vec3::X)),
    ] {
        l.zone(v(from.0, from.1, north), v(to.0, to.1, south), view);
    }
    // 불빛은 바라보는 자리의 둘레만 밝히므로 가까이를 본다.
    l.floor_mut().reveals.push((5, View::fixed(v(2.0, 5.5, 2.5), v(22.0, 5.1, 1.6))));
}

pub(super) fn goal(w: &World) -> &'static str {
    let on = |group| w.level.group_on(group, w.tick);
    let open = |group| w.level.gates.iter().any(|g| g.group == group && g.t >= 1.0);
    let x = w.players.iter().flatten().map(|p| p.pos.x).fold(0.0, f32::max) - super::SPANS[5][0];
    match x {
        _ if on(WALL) => "팔랑의 무대로 가자",
        ..150.0 => "성벽을 따라 동쪽으로 달리자",
        ..CRACK => "금 간 담에 기름을 묻히고 불을 붙이자",
        ..210.0 => "굴뚝을 차고 오르자",
        ..GATE_ONE if !open(FIRST) => "물받이와 화로를 모두 켜 문을 열자",
        ..GATE_THREE if !open(VANE) => "화로를 켜고 떠올라 바람개비를 불자",
        ..300.0 => "풍향계의 팔을 타고 건너자",
        ..345.0 if !open(BRIDGE) => "돌기둥과 화로로 도개교를 올리자",
        ..380.0 => "돌기둥에 올라 덩굴 다리를 놓자",
        ..391.0 if !open(SPRING) => "방패를 얼리고 물받이를 채우자",
        ..508.0 => "무너지기 전에 달리자",
        _ => "성벽 끝의 종을 울리자",
    }
}
const GATE_ONE: f32 = GATES[0];
const GATE_THREE: f32 = GATES[2];

/// 자리와 높이만 보고 정하므로 어느 이정표에서 시작해도 된다.
pub(super) fn bot(bot: &Bot, at: f32) -> Input {
    let (p, lane) = (bot.p, bot.lane);
    let (x, y) = (p.pos.x - at, bot.feet().y);
    let run = |x: f32, y: f32, z: f32| {
        let input = bot.go(at + x, y, z);
        // 틈 위에서 내려오기 시작하면 한 번 더 뛴다.
        let deep = bot.w.level.ground_below(p.pos).is_none_or(|g| g.dist > 6.0);
        Input { jump: input.jump || deep && twice(bot, false, 60.0), ..input }
    };
    let shoot = |input: Input| Input { attack: sees_enemy(bot.w, bot.i), ..input };
    let open = |group: usize| bot.w.level.gates.iter().any(|g| g.group == group && g.t >= 1.0);
    match x {
        ..150.0 => run(x + 10.0, 0.0, lane * 1.5),
        CRACK_NEAR..CRACK if cracked(bot, at) => burn(bot, at),
        // 재운 공은 차서 남은 줄을 쓰러뜨린다.
        ..177.5 => {
            let ball = bot.w.ball_near(p.pos, p.facing).is_some_and(|b| !b.1);
            Input { special: ball && p.ground.is_some() && !p.held.special, ..shoot(run(x + 6.0, 0.0, lane)) }
        }
        ..184.2 if y < 11.9 => if x > 179.6 { bot.climb(1.0) } else { run(182.0, 0.0, 0.0) },
        ..GATE_THREE_PAST => lanes(bot, at, x),
        ..300.5 => arms(bot, at, x),
        ..340.5 if !open(BRIDGE) => levers(bot, at),
        ..363.0 => run(x + 8.0, 12.0, 0.0),
        ..380.6 if y < 23.9 => cliff(bot, at),
        ..391.5 if !open(SPRING) => fill(bot, at),
        ..392.0 => run(396.0, 24.0, lane * 0.8),
        ..508.0 => run(x + 8.0, 24.0, lane),
        _ => {
            // 종 앞에서 동쪽을 보고 친다.
            let to = Vec3::new(at + 514.0, 24.0, lane);
            let east = p.facing.x > 0.9;
            match () {
                _ if bot.on(WALL) => bot.go(at + LEAVE.x, 24.0, 0.0),
                _ if to.distance(p.pos) < 2.0 => Input { attack: east, ..bot.walk(p.pos + Vec3::X * if east { 0.0 } else { 0.5 }) },
                _ => bot.go(to.x, to.y, to.z),
            }
        }
    }
}
const GATE_THREE_PAST: f32 = GATES[2] + 1.0;

/// 원소를 고르고 `to` 쪽으로 돌아선 뒤 스킬을 쓴다. 제 것이 아니면 혼자일 때 쓰는 짝의 버튼을 누른다.
fn cast(bot: &Bot, spell: Spell, to: Vec3) -> Input {
    let p = bot.p;
    let element = spell.element();
    if bot.w.element(bot.i) != Some(element) {
        return Input { pick: Some(element).filter(|_| p.held.pick != Some(element)), ..Input::default() };
    }
    let way = (to - p.pos).with_y(0.0).normalize_or(p.facing);
    let turned = p.facing.dot(way) > 0.98;
    let own = Spell::of(element, bot.i) == spell;
    let press = turned && (spell == Spell::Jet || p.spell_wait == 0 && !if own { p.held.spell } else { p.held.other });
    Input { spell: press && own, other: press && !own, ..bot.walk(p.pos + way * if turned { 0.0 } else { 0.35 }) }
}

/// 기름이 닿는 거리에 들어서는 x.
const CRACK_NEAR: f32 = CRACK - 8.4;

fn cracked(bot: &Bot, at: f32) -> bool {
    bot.w.level.blocks.iter().any(|b| b.look == Look::Cracked && b.half.y > 0.0 && (b.center.x - at - CRACK).abs() < 1.0)
}

/// 1P는 금 간 담에 기름을 묻히고 2P는 불을 붙인다. 터지는 자리에는 다가서지 않는다.
fn burn(bot: &Bot, at: f32) -> Input {
    let p = bot.p;
    let wall = Vec3::new(at + CRACK, p.pos.y, p.pos.z);
    let oiled = bot.w.level.floor.iter().flat_map(|f| &f.spells.oils).any(|o| o.at.x > wall.x - 0.5);
    let attack = sees_enemy(bot.w, bot.i);
    match () {
        _ if oiled && (bot.w.solo() || bot.i == 1) => Input { attack, ..cast(bot, Spell::Ember, wall) },
        _ if !oiled && (bot.w.solo() || bot.i == 0) => Input { attack, ..cast(bot, Spell::Oil, wall) },
        _ => Input { attack, ..Input::default() },
    }
}

/// 두 줄 성벽. 1P는 남쪽 줄, 2P는 북쪽 줄을 맡는다. 혼자면 남쪽의 것을 켜고 칸막이를 돌아 북쪽의 것도 켠다.
fn lanes(bot: &Bot, at: f32, x: f32) -> Input {
    let p = bot.p;
    let side = usize::from(p.pos.z < 0.0);
    let lit = |key: usize| bot.w.level.switches.iter().any(|s| s.group == FIRST && s.pos == Vec3::X * at + KEYS[key] && s.on_until == u32::MAX);
    let lane = if bot.w.solo() { usize::from(lit(0)) } else { bot.i };
    let z = |side: usize| [4.0, -4.0][side];
    let go = |x: f32, side: usize| Input { attack: sees_enemy(bot.w, bot.i), ..bot.go(at + x, 12.0, z(side)) };
    // 두 줄 사이에 떠 있는 동안에는 가던 쪽으로 계속 간다.
    if x < 214.5 {
        return go(x + 6.0, lane);
    }
    if x < GATES[1] && p.ground.is_none() && p.pos.z.abs() < 1.9 && p.vel.z.abs() > 1.0 {
        return Input { jump: p.vel.y > 0.0 && p.held.jump, ..bot.walk(p.pos.with_z(z(usize::from(p.vel.z < 0.0)))) };
    }
    let swing = |group: usize| bot.w.level.gates.iter().find(|g| g.group == group).map_or(0.0, |g| g.t);
    if x > GATES[0] - 0.9 {
        return if x > GATES[2] - 9.8 && swing(VANE) < 1.0 { gale(bot, at) } else if x > GATES[1] && x < GATES[2] && p.pos.z.abs() < 2.4 { bot.walk(p.pos + Vec3::Z * z(side)) } else { go(x + 6.0, side) };
    }
    // 칸막이의 앞으로 돌아 건너편 줄로 간다.
    let cross = || if x > SCREEN - 1.6 { bot.go(at + SCREEN - 2.6, 12.0, z(side)) } else { bot.go(at + SCREEN - 2.6, 12.0, z(1 - side)) };
    match () {
        _ if swing(FIRST) > 0.6 => go(x + 6.0, side),
        _ if side != lane => cross(),
        _ if lit(lane) => Input::default(),
        _ if x < SCREEN + 1.0 => go(SCREEN + 1.6, side),
        _ => cast(bot, [Spell::Jet, Spell::Ember][lane], Vec3::X * at + KEYS[lane]),
    }
}

/// 2P가 화로를 켜고 세운 회오리에 1P가 떠올라, 한 번 더 뛰어 높은 바람개비를 분다.
fn gale(bot: &Bot, at: f32) -> Input {
    let p = bot.p;
    let solo = bot.w.solo();
    let vane = Vec3::X * at + HIGH;
    let whirl = bot.w.level.floor.as_ref().and_then(|f| f.spells.whirl.as_ref()).filter(|w| w.until > bot.w.tick + 60);
    let stand = Vec3::new(at + 257.8, 12.0, bot.lane * -0.8);
    let lit = bot.w.level.switches.iter().any(|s| s.group == VANE && s.kind == SwitchKind::Brazier && s.on_until > bot.w.tick);
    let light = !lit && (solo || bot.i == 1);
    let Some(whirl) = whirl.filter(|_| !light).filter(|_| solo || bot.i == 0) else {
        return if (p.pos - stand).with_y(0.0).length() > 0.7 {
            bot.go(stand.x, stand.y, stand.z)
        } else if light {
            cast(bot, Spell::Ember, Vec3::X * at + FLAME)
        } else if whirl.is_none() && (solo || bot.i == 1) {
            cast(bot, Spell::Whirl, p.pos + Vec3::X)
        } else {
            Input::default()
        };
    };
    if p.pos.y > 19.9 {
        return Input { jump: p.vel.y > 0.0, ..cast(bot, Spell::Gust, vane) };
    }
    if p.ground.is_none() && !p.air_jump && p.vel.y < 0.0 {
        // 놓쳤으면 땅에 내려서야 다시 두 번 뛴다.
        return bot.walk(stand);
    }
    let jump = p.pos.y > 16.5 && p.vel.y < 1.0 && !p.held.jump || p.pos.y > 16.5 && p.held.jump && p.vel.y > 0.0;
    let to = (whirl.wind.pos - p.pos).with_y(0.0);
    Input { jump, ..if to.length() > 0.6 { bot.walk(whirl.wind.pos) } else if p.facing.x < 0.95 { bot.walk(p.pos + Vec3::X * 0.35) } else { Input::default() } }
}

/// 풍향계의 팔이 다가오면 올라타고, 건너편에 닿으면 내린다.
fn arms(bot: &Bot, at: f32, x: f32) -> Input {
    let p = bot.p;
    let n = if p.pos.z < 0.0 { 0 } else { 1 };
    let movers = &bot.w.level.floor.as_ref().expect("성벽이다").movers;
    let arm = |later: u32| movers.iter().filter(|m| (m.from.x - at - ARMS[0]).abs() < 0.1).nth(n).expect("팔은 둘이다").at(bot.w.tick + later);
    let z = arm(0).z;
    if x < 274.3 && p.ground.is_some() {
        let come = arm(20).x < at + 281.5 && arm(0).x > arm(6).x - 0.4;
        return Input { jump: bot.hop(come && x > 272.0), ..bot.walk(Vec3::new(at + if come { 280.0 } else { 272.6 }, 12.0, z)) };
    }
    let there = arm(0).x > at + 293.5;
    // 팔의 끝까지 달려와서 뛴다.
    Input { jump: bot.hop(there && p.pos.x > arm(0).x + 1.4), ..bot.walk(if there || x > 297.0 { Vec3::new(at + 303.0, 12.0, z) } else { arm(4) }) }
}

/// 1P는 막 속의 발판에 돌기둥을 세우고 2P는 화로를 켠다. 혼자면 오래 타는 화로부터 켠다.
fn levers(bot: &Bot, at: f32) -> Input {
    let p = bot.p;
    let [plate, brazier] = LEVERS.map(|lever| Vec3::X * at + lever);
    let lit = bot.w.level.switches.iter().any(|s| s.group == BRIDGE && s.kind == SwitchKind::Brazier && s.on_until > bot.w.tick);
    let light = if bot.w.solo() { !lit } else { bot.i == 1 };
    // 돌이 떨어지는 줄에서 비켜난 자리다.
    let stand = Vec3::new(at + if light { 322.5 } else { 320.0 }, 12.0, if light { 3.5 } else { 0.6 });
    if (p.pos - stand).with_y(0.0).length() > 0.9 {
        return bot.go(stand.x, stand.y, stand.z);
    }
    let raised = bot.w.level.floor.as_ref().is_some_and(|f| f.spells.pillar.as_ref().is_some_and(|r| r.foot.distance(plate) < 0.1 && r.until > bot.w.tick + 90));
    match light {
        true if !lit => cast(bot, Spell::Ember, brazier),
        false if !raised => cast(bot, Spell::Pillar, plate),
        _ => Input::default(),
    }
}

/// 돌기둥에 올라 말뚝까지 덩굴을 놓고 오른다. 짝이 먼저 올랐으면 솟은 계단으로 간다.
fn cliff(bot: &Bot, at: f32) -> Input {
    let p = bot.p;
    let solo = bot.w.solo();
    let v = |x: f32, y: f32| Vec3::new(at + x, y, 0.0);
    let (pad, stake) = (Vec3::X * at + FOOT, Vec3::X * at + STAKE);
    let y = bot.feet().y;
    let spells = &bot.w.level.floor.as_ref().expect("성벽이다").spells;
    let vine = spells.vine.as_ref().is_some_and(|r| r.tip.distance(stake) < 0.1 && r.until > bot.w.tick + 80);
    let post = spells.pillar.as_ref().is_some_and(|r| r.foot.distance(pad) < 0.1 && r.until > bot.w.tick + 80);
    if y > 14.1 && vine {
        return bot.walk(v(384.0, 24.0));
    }
    if bot.on(STAIR) {
        return match y {
            ..15.9 => spring(bot, Vec3::X * at + STEPS[0], Vec2::new(3.6, 8.0)),
            ..19.9 => spring(bot, Vec3::X * at + STEPS[1], Vec2::new(3.6, 8.0)),
            _ => spring(bot, v(382.4, 24.0), Vec2::new(4.6, 12.0)),
        };
    }
    if y > 14.1 {
        return if p.ground.is_some() && (solo || bot.i == 1) { cast(bot, Spell::Vine, stake) } else { bot.walk(pad) };
    }
    if post {
        // 솟는 동안에는 위에 실려 간다.
        let on = (p.pos - pad).with_y(0.0).length() < 1.0;
        return if on { Input::default() } else if solo || bot.i == 1 || vine { spring(bot, pad + Vec3::Y * 3.0, Vec2::splat(2.2)) } else { bot.go(at + 363.4, FOOT.y, 0.0) };
    }
    let near = |p: &crate::Player, to: Vec3| p.ground.is_some() && (p.pos - to).with_y(0.0).length() < 0.6;
    let stand = if solo || bot.i == 0 { v(363.4, FOOT.y) } else { pad };
    match () {
        _ if !near(p, stand) => bot.go(stand.x, stand.y, stand.z),
        _ if solo || bot.i == 0 && bot.w.players[1].as_ref().is_some_and(|m| near(m, pad)) => cast(bot, Spell::Pillar, pad),
        _ => Input::default(),
    }
}

/// 방패가 거의 다 올랐을 때 얼리고, 그 밑으로 물을 채운다.
fn fill(bot: &Bot, at: f32) -> Input {
    let p = bot.p;
    let stand = Vec3::new(at + BASIN.x + bot.lane * -0.8, 24.0, 2.4);
    if (p.pos - stand).with_y(0.0).length() > 0.6 {
        return bot.go(stand.x, stand.y, stand.z);
    }
    let floor = bot.w.level.floor.as_ref().expect("성벽이다");
    let shield = floor.movers.iter().find(|m| bot.w.level.blocks[m.block].look == Look::Gate(SPRING)).expect("방패는 하나다");
    let high = shield.at(bot.w.tick).y > shield.from.y + SHIELD[1] * 0.92;
    let iced = shield.frost.left(bot.w.tick) > 0;
    let basin = Vec3::X * at + BASIN;
    match () {
        _ if bot.i == 0 && !bot.w.solo() || high && iced => if bot.i == 0 || bot.w.solo() { cast(bot, Spell::Jet, basin) } else { Input::default() },
        _ if high => cast(bot, Spell::Frost, basin),
        // 미리 물의 원소를 고르고 돌아서 둔다.
        _ => Input { spell: false, other: false, ..cast(bot, Spell::Frost, basin) },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::castle::Place;
    use crate::rpg::{Event, Ware};
    use crate::RADIUS;

    const AT: f32 = super::super::SPANS[5][0];
    /// 장면마다 시작하는 자리와, 풀지 않으면 넘을 수 없는 x.
    const SCENES: [([f32; 2], f32); 6] = [([160.0, 0.0], CRACK), ([215.0, 12.0], GATES[0]), ([257.4, 12.0], GATES[2]), ([303.0, 12.0], 362.0), ([363.6, FOOT.y], 380.0), ([383.0, 24.0], 390.0)];

    /// 원소를 다 배우고 성벽의 `x`, `y`에 선 사람들.
    fn world(who: &[usize], [x, y]: [f32; 2]) -> World {
        let mut w = World::new(super::super::level());
        w.drain = false;
        w.party.clear(Place::Garden);
        w.party.cleared = vec![Place::Rooms];
        who.iter().for_each(|&i| w.join(i));
        for &i in who {
            put(&mut w, i, Vec3::new(x, y, if x < 200.0 || x > 250.0 { 0.0 } else { [4.0, -4.0][i] }));
        }
        w.step([Input::default(); 2]);
        w
    }

    fn put(w: &mut World, i: usize, feet: Vec3) {
        let p = w.players[i].as_mut().unwrap();
        p.pos = feet + Vec3::new(AT, RADIUS, 0.0);
        (p.prev_pos, p.safe, p.vel) = (p.pos, p.pos, Vec3::ZERO);
    }

    fn x(w: &World, i: usize) -> f32 {
        w.players[i].as_ref().map_or(0.0, |p| p.pos.x - AT)
    }

    /// `casts`가 아닌 사람은 스킬을 쓰지 않는다.
    fn steps(w: &mut World, ticks: u32, casts: [bool; 2], done: impl Fn(&World) -> bool) -> bool {
        (0..ticks).any(|_| {
            let input = |i: usize| if casts[i] { w.bot(i) } else { Input { spell: false, other: false, ..w.bot(i) } };
            let inputs = [input(0), input(1)];
            w.step(inputs);
            done(w)
        })
    }

    #[test]
    fn nobody_passes_a_scene_without_spells() {
        for (from, end) in SCENES {
            for i in 0..2 {
                assert!(!steps(&mut world(&[i], from), 900, [false; 2], |w| x(w, i) > end + 1.2), "{end} {i}P가 스킬 없이 지났다");
                // 장화를 신고 동쪽으로 밀며 자꾸 두 번 뛰고, 2P는 날개도 편다.
                for z in [-9.0, -5.0, -4.0, 0.0, 4.0, 5.0, 9.0] {
                    let mut w = world(&[i], from);
                    w.party.wares.push(Ware::Boots);
                    for t in 0..900 {
                        let p = w.players[i].as_ref().unwrap();
                        let bot = Bot::new(&w, i, p);
                        let to = p.pos + Vec3::new(8.0, 0.0, (z - p.pos.z).clamp(-6.0, 6.0));
                        let input = Input { jump: t % 50 < 24 || (25..49).contains(&(t % 50)), special: i == 1 && t % 50 == 49, attack: true, ..bot.walk(to) };
                        let mut inputs = [Input::default(); 2];
                        inputs[i] = input;
                        w.step(inputs);
                        assert!(x(&w, i) < end + 1.2, "{end} {i}P가 z {z}에서 뛰어넘었다");
                    }
                }
            }
        }
    }

    /// 둘이면 한 사람의 스킬만으로는 풀리지 않는다.
    #[test]
    fn each_scene_needs_both_partners() {
        for (from, end) in SCENES {
            let past = |w: &World| (0..2).any(|i| x(w, i) > end + 1.2);
            for casts in [[true, false], [false, true]] {
                assert!(!steps(&mut world(&[0, 1], from), 1500, casts, past), "{end} {casts:?}");
            }
            let mut w = world(&[0, 1], from);
            assert!(steps(&mut w, 1500, [true; 2], |w| (0..2).all(|i| x(w, i) > end + 1.2)), "{end} {} {}", x(&w, 0), x(&w, 1));
            println!("{end}: 둘이서 {:.1}초", w.tick as f32 / 60.0);
        }
    }

    /// 얼리지 않은 방패 뒤의 물받이는 어디에서 뿌려도 다 차지 않는다.
    #[test]
    fn the_shield_must_be_frozen() {
        let spots = [381.0, 383.0, 385.5, 388.0, 389.3].into_iter().flat_map(|x| [-5.0, 0.0, 5.2, 5.9].map(|z| (x, z)));
        for (n, (x, z)) in spots.enumerate() {
            let mut w = world(&[0], [x, 24.0]);
            put(&mut w, 0, Vec3::new(x, 24.0, z));
            w.heroes[0].element = Element::Water;
            for t in 0..1500 {
                let input = cast(&Bot::new(&w, 0, w.players[0].as_ref().unwrap()), Spell::Jet, Vec3::X * AT + BASIN);
                w.step([Input { jump: n % 2 == 1 && t % 60 < 20, ..input }, Input::default()]);
            }
            assert!(!w.level.group_on(SPRING, w.tick), "{x} {z}");
        }
    }

    fn spun(w: &World) -> bool {
        w.level.switches.iter().any(|s| s.kind == SwitchKind::Vane && s.group == VANE && s.on_until > 0)
    }

    /// 높은 바람개비는 회오리 없이는 어디에서 두 번 뛰며 불어도 돌지 않는다.
    #[test]
    fn the_high_vane_needs_the_whirl() {
        for (x, z) in [255.5, 257.5, 259.5, 261.5, 263.0, 264.5].into_iter().flat_map(|x| [-4.0, -3.0, 0.0, 3.0, 4.0].map(|z| (x, z))) {
            for wait in [20, 28, 36, 44] {
                let mut w = world(&[0], [x, 12.0]);
                put(&mut w, 0, Vec3::new(x, 12.0, z));
                w.heroes[0].element = Element::Wind;
                for t in 0..90 {
                    // 누르고, 놓았다 다시 뛰고, 그 뒤의 어느 때에 분다.
                    w.step([Input { jump: t < 20 || t > 21, ..Input::default() }, Input::default()]);
                    if t == wait {
                        let input = cast(&Bot::new(&w, 0, w.players[0].as_ref().unwrap()), Spell::Gust, Vec3::X * AT + HIGH);
                        w.step([Input { jump: true, spell: true, ..input }, Input::default()]);
                    }
                }
                assert!(!spun(&w), "{x} {z} {wait}");
            }
        }
    }

    /// 가만히 있는 짝과 함께 `x`, `y`에 선 1P. 장화를 신을 수 있다.
    fn alone(at: [f32; 2], boots: bool) -> World {
        let mut w = world(&[0, 1], at);
        if boots {
            w.party.wares.push(Ware::Boots);
        }
        w
    }

    fn top(w: &World, x: f32, z: f32) -> Vec3 {
        let from = Vec3::new(x, 14.0, z);
        from - Vec3::Y * w.level.ground_below(Vec3::X * AT + from).expect("바닥이 있다").dist
    }

    /// 1P가 `foot`을 보고 돌기둥을 세우고 그 위에 선다. `ticks`가 짧으면 아직 솟는 중이다.
    fn mount(w: &mut World, foot: Vec3, ticks: u32) {
        w.heroes[0].element = Element::Earth;
        let stand = top(w, foot.x - 2.6, foot.z);
        put(w, 0, stand);
        w.players[0].as_mut().unwrap().facing = Vec3::X;
        for t in 0..ticks {
            let input = cast(&Bot::new(w, 0, w.players[0].as_ref().unwrap()), Spell::Pillar, Vec3::X * AT + foot);
            w.step([Input { spell: input.spell && t < 20, ..input }, Input::default()]);
        }
        let post = w.level.floor.as_ref().unwrap().spells.pillar.as_ref().unwrap_or_else(|| panic!("돌기둥이 솟는다 {foot} {ticks}"));
        let block = w.level.blocks.iter().find(|b| matches!(b.look, Look::Pillar(_)) && b.center.distance(post.foot) < 4.0).unwrap();
        let tip = post.foot.with_y(block.center.y + block.half.y);
        put(w, 0, tip - Vec3::X * AT);
    }

    /// 벼랑 위에서 옆으로 벗어나도 문의 벽 밑으로는 돌아가지 못한다.
    #[test]
    fn nobody_runs_under_the_shield_door() {
        for (i, boots, side) in [0, 1].into_iter().flat_map(|i| [false, true].into_iter().flat_map(move |b| [-1.0, 1.0].map(|s| (i, b, s)))) {
            for (turn, slope, leap) in [382.0, 384.0, 386.0].into_iter().flat_map(|t| [0.25, 0.5].into_iter().flat_map(move |s| [389.8, 390.4, 390.9].map(|l| (t, s, l)))) {
                let mut w = world(&[i], [380.7, 24.0]);
                if boots {
                    w.party.wares.push(Ware::Boots);
                }
                put(&mut w, i, Vec3::new(380.7, 24.0, side * 5.0));
                for t in 0..150 {
                    let p = w.players[i].as_ref().unwrap();
                    let bot = Bot::new(&w, i, p);
                    let here = p.pos.x - AT;
                    // 벽 밑을 지난 뒤에는 길로 되돌아온다.
                    let out = if here < turn { 0.0 } else if here < leap { slope } else { -0.8 };
                    let jump = here > leap && t % 24 < 20;
                    let input = Input { jump, special: i == 1 && here > turn && !jump && !p.held.special, ..bot.walk(p.pos + Vec3::new(8.0, 0.0, side * out * 8.0)) };
                    let mut inputs = [Input::default(); 2];
                    inputs[i] = input;
                    w.step(inputs);
                    assert!(x(&w, i) < 391.2, "{}P 장화 {boots} {side} {turn} {slope} {leap}: {:?}", i + 1, w.players[i].as_ref().unwrap().pos - Vec3::X * AT);
                }
            }
        }
    }

    /// 돌기둥이나 장화로 높은 바람개비까지 혼자 떠올라도, 2P의 화로가 꺼져 있으면 문은 닫힌 채다.
    #[test]
    fn the_high_vane_alone_does_not_open_the_gate() {
        let mut reached = 0;
        for (boots, post) in [(true, false), (false, true), (true, true)] {
            for wait in (16..60).step_by(4) {
                let mut w = alone([257.4, 12.0], boots);
                put(&mut w, 1, Vec3::new(256.0, 12.0, -4.0));
                if post {
                    mount(&mut w, Vec3::new(260.0, 12.0, 0.0), 40);
                }
                w.heroes[0].element = Element::Wind;
                for t in 0..100 {
                    let input = cast(&Bot::new(&w, 0, w.players[0].as_ref().unwrap()), Spell::Gust, Vec3::X * AT + HIGH);
                    w.step([Input { jump: t < 24 || t > 25, spell: t == wait, ..input }, Input::default()]);
                }
                reached += u32::from(spun(&w));
                assert!(!w.level.group_on(VANE, w.tick), "장화 {boots} 돌기둥 {post} {wait}");
            }
        }
        assert!(reached > 0, "바람개비에 닿는 길을 재지 못했다");
    }

    /// 막과 방패 사이의 틈으로 내려가 벽감에 들어가거나, 떨어지며 물받이를 채우지 못한다.
    #[test]
    fn nobody_slips_under_the_shield() {
        let from = [(382.6, 6.55), (388.4, 6.55)];
        for (n, (at, z)) in from.into_iter().enumerate() {
            for (late, boots) in (0..300).step_by(60).flat_map(|late| [(late, false), (late, true)]) {
                for (leap, y) in [(6, 24.0), (14, 24.0), (22, 24.0), (30, 26.0), (14, 28.2)] {
                    let mut w = alone([381.0, 24.0], boots);
                    w.heroes[0].element = Element::Water;
                    (0..late).for_each(|_| w.step([Input::default(); 2]));
                    put(&mut w, 0, Vec3::new(at, y, z));
                    for t in 0..110 {
                        let p = w.players[0].as_ref().unwrap();
                        let feet = p.pos - Vec3::new(AT, RADIUS, 0.0);
                        // 옆으로 들어가 방패 앞에서 안쪽으로 꺾는다.
                        let to = if (384.3..386.7).contains(&feet.x) { Vec3::new(feet.x, 0.0, BASIN.z) } else { Vec3::new(BASIN.x, 0.0, 6.6) };
                        let input = Input { jump: t >= leap && t % 30 < 26, spell: true, ..Bot::new(&w, 0, p).walk(Vec3::X * AT + to) };
                        assert!(feet.z < 7.3 || !(384.0..387.0).contains(&feet.x) || feet.y > 28.9, "{n} {late} {leap} {feet}");
                        w.step([input, Input::default()]);
                        assert!(!w.level.group_on(SPRING, w.tick), "{n} {late} {leap} 혼자 채웠다");
                    }
                }
            }
        }
    }

    /// 장화를 신고 돌기둥에서 두 번 뛰어도 덩굴 없이는 벼랑에 오르지 못한다.
    #[test]
    fn the_cliff_needs_the_vine() {
        let mut best = 0.0f32;
        for (x0, z) in [(365.6, 0.0), (366.9, 0.0), (368.2, 0.0), (374.4, 4.6), (377.6, 0.0), (378.6, 0.0)] {
            for (again, wait) in (18..38).step_by(4).flat_map(|a| [8, 40].map(|w| (a, w))) {
                for (far, pounce) in [(1.5, 99), (1.5, 6)] {
                    let mut w = alone([364.0, 12.0], true);
                    put(&mut w, 1, Vec3::new(363.6, FOOT.y, -4.0));
                    let foot = top(&w, x0, z);
                    mount(&mut w, foot, wait);
                    let edge = x(&w, 0) + far - 0.8;
                    let mut start = None;
                    for t in 0..120 {
                        let p = w.players[0].as_ref().unwrap();
                        if x(&w, 0) >= edge && start.is_none() {
                            start = Some(t);
                        }
                        let since = start.map_or(0, |s| t - s + 1);
                        let input = Input { jump: since > 0 && since != again, special: since == again + pounce, ..Bot::new(&w, 0, p).walk(p.pos + Vec3::X * 8.0) };
                        w.step([input, Input::default()]);
                        best = best.max(w.players[0].as_ref().unwrap().pos.y - RADIUS);
                        assert!(x(&w, 0) < 380.0 && !w.level.group_on(STAIR, w.tick), "{x0} {z} {again} {wait} {far} {pounce}");
                    }
                }
            }
        }
        println!("가장 높이 {best:.2}");
        assert!(best < STAKE.y - 0.5, "{best}");
    }

    /// 짝이 먼저 올라가 버려도 나타난 발판으로 따라간다.
    #[test]
    fn whoever_is_left_below_the_cliff_can_follow() {
        for (first, last) in [(0, 1), (1, 0)] {
            let mut w = world(&[0, 1], [364.0, 12.0]);
            put(&mut w, first, Vec3::new(383.0, 24.0, 0.0));
            assert!(steps(&mut w, 600, [false; 2], |w| x(w, last) > 381.0), "{} {}", x(&w, 0), x(&w, 1));
        }
    }

    /// 달리는 동안에는 원소를 4초에 한 번 넘게 바꾸지 않고, 돌과 톱니는 거의 다 피한다. 벼랑과 방패는 멈춰 서서 푸는 곳이라 세지 않는다.
    #[test]
    fn the_run_keeps_its_flow() {
        for late in (0..240).step_by(40) {
            let mut w = world(&[0, 1], [6.0, 0.0]);
            (0..late).for_each(|_| w.step([Input::default(); 2]));
            let from = w.tick;
            let (mut last, mut hurts) = ([0u32; 2], vec![]);
            let mut chosen = [0, 1].map(|i| w.element(i));
            while w.room() == Some(5) {
                assert!(w.tick < 60 * 150, "{} {}", x(&w, 0), x(&w, 1));
                w.step([w.bot(0), w.bot(1)]);
                for i in 0..2 {
                    let now = w.element(i);
                    if now != chosen[i] {
                        println!("{late}: {}P {now:?} x {:.0}, {:.1}초 만에", i + 1, x(&w, i), (w.tick - last[i]) as f32 / 60.0);
                        assert!(last[i] == 0 || (362.0..391.0).contains(&x(&w, i)) || w.tick - last[i] >= 240, "{i} {now:?} {}", x(&w, i));
                        (chosen[i], last[i]) = (now, w.tick);
                    }
                }
                hurts.extend(w.notices.iter().filter(|n| n.tick == w.tick && matches!(n.event, Event::Hurt(_))).map(|n| (n.pos.x - AT) as i32));
            }
            println!("{late}: {:.1}초, 다친 자리 {hurts:?}, 떨어짐 {}", (w.tick - from) as f32 / 60.0, w.falls);
            assert!(hurts.len() <= 6, "{hurts:?}");
        }
    }
}
