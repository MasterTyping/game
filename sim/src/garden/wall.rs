//! 성벽 위 달리기. 앞의 방들이 하나씩 가르친 것을 멈추지 않고 쓴다. 자리는 `docs/LEVEL_DESIGN.md` 5장의 것이고, x는 방의 서쪽 끝부터 잰다.
//!
//! 질주 | 부서진 성가퀴 | 볼링 복도 | 톱니 굴뚝 | 두 줄 성벽 | 풍향계 | 씨앗 비 | 도개교 | 마지막 굴뚝 | 바람개비 셋 | 무너지는 성벽 | 문 앞

use std::f32::consts::FRAC_PI_2;

use glam::{Quat, Vec2, Vec3};

use super::WALL;
use super::yard::twice;
use crate::camera::{BEHIND, FRONT, Shot, View, Way};
use crate::castle::{Blade, Drop, HEDGE, sees_enemy};
use crate::level::{Block, Board, EnemyKind, Level, Look};
use crate::rooms::{Bot, bell, plate, slide};
use crate::rpg::STAR;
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

// 스위치의 번호. 두 줄 성벽의 문은 남쪽 줄의 것과 북쪽 줄의 것이 짝을 이룬다.
const FIRST: [usize; 2] = [WALL + 1, WALL + 2];
const SECOND: [usize; 2] = [WALL + 3, WALL + 4];
const CHIMES: usize = WALL + 5;
const BRIDGE: usize = WALL + 6;
const WHEELS: usize = WALL + 7;

/// 두 줄 성벽의 창살문이 난 x와, 상대의 문을 여는 발판의 x.
const GATES: [f32; 3] = [228.0, 248.0, 266.0];
const PLATES: [f32; 2] = [221.0, 236.0];
/// 풍향계의 두 팔이 오가는 x.
const ARMS: [f32; 2] = [279.0, 295.0];
/// 도개교를 내리는 두 발판.
const LEVERS: [Vec3; 2] = [Vec3::new(320.0, 12.0, -4.0), Vec3::new(336.0, 14.0, 4.0)];
/// 무너지는 성벽의 성한 조각과, 그 사이에서 들썩이는 조각의 가운데.
const PIECES: [[f32; 2]; 4] = [[390.0, 408.0], [422.0, 438.0], [452.0, 470.0], [484.0, 530.0]];
const LOOSE: [f32; 3] = [415.0, 445.0, 477.0];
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
    // 3 볼링 복도: 셋이 한 줄로 막아선다.
    for [from, to] in [[-6.0, -3.6], [3.6, 6.0]] {
        l.wall(v(155.0, 0.0, from), v(174.0, 2.2, to), Look::Hedge);
    }
    l.add_nest(EnemyKind::Chaser, v(158.0, 0.6, 0.0), Vec3::Z);
    l.add_enemy(EnemyKind::Chaser, v(164.0, 0.6, 0.0), Vec3::Z);
    l.add_enemy(EnemyKind::Spiky, v(170.0, 0.6, 0.0), Vec3::Z * 0.8);
    // 4 톱니 굴뚝: 톱니 둘이 엇갈려 갱을 가로지른다.
    l.wall(v(184.0, 0.0, WALK[0]), v(210.0, 12.0, WALK[1]), Look::Prop);
    l.wall(v(178.6, 3.0, WALK[0]), v(179.2, 13.0, WALK[1]), Look::Prop);
    l.rough(at + 179.4, 1.0, [3.0, 13.0], WALK);
    l.rough(at + 184.0, -1.0, [0.0, 11.3], WALK);
    for (y, phase) in [(5.0, 0.0), (9.0, 0.5)] {
        l.floor_mut().blades.push(Blade { from: v(180.2, y, 0.0), to: v(183.2, y, 0.0), period: 180, phase, radius: 0.7, lamp: None, frost: Default::default() });
    }

    // 5 두 줄 성벽: 상대의 문을 여는 발판, 곧 닫히는 문, 한 호흡에 치는 종 둘
    for z in [-4.0, 4.0] {
        l.wall(v(214.0, 0.0, z - 2.3), v(274.0, 12.0, z + 2.3), Look::Prop);
        l.floor_mut().blades.push(Blade { from: v(255.0, 12.9, z - 2.0), to: v(255.0, 12.9, z + 2.0), period: 200, phase: z / 16.0, radius: 0.8, lamp: None, frost: Default::default() });
        l.switches.push(bell(CHIMES, v(265.4, 17.0, z), Some(180)));
        l.add_enemy(EnemyKind::Spiky, v(242.0, 12.6, z), Vec3::Z * 0.5);
    }
    for (n, x) in GATES.into_iter().enumerate() {
        let groups = [Some(FIRST), Some(SECOND), None][n];
        let [a, b] = [x - 0.4, x + 0.4];
        for [from, to] in [[north, -6.0], [-2.0, -1.7], [1.7, 2.0], [6.0, south]] {
            l.wall(v(a, 0.0, from), v(b, 16.0, to), Look::Prop);
        }
        l.wall(v(a, 0.0, -1.7), v(b, 12.0, 1.7), Look::Prop);
        l.wall(v(a, 12.0, -1.7), v(b, 16.0, 1.7), Look::Barrier);
        // 문틀이 얇으면 카메라가 가리는 벽으로 치지 않아, 지나온 사람을 문 너머에서 보게 된다.
        l.wall(v(a, 16.0, north), v(b, 17.0, south), Look::Prop);
        l.wall(v(a, 17.0, north), v(b, 60.0, south), Look::Unseen);
        for (side, z) in [4.0, -4.0].into_iter().enumerate() {
            let group = groups.map_or(CHIMES, |g| g[side]);
            let block = l.wall(v(a, 12.0, z - 2.0), v(b, 16.0, z + 2.0), Look::Gate(group));
            slide(l, group, block, Vec3::NEG_Y * 4.2, n != 1);
            // 이 줄의 문은 건너편 줄의 발판이 연다.
            if n < 2 {
                plate(l, group, v(PLATES[n], 12.0, -z), [None, Some(180)][n]);
            }
        }
    }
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
    // 8 도개교: 두 발판이 함께 눌려야 올라온다. 혼자면 하나를 밟고 10초 안에 다른 하나로 간다.
    l.wall(v(334.0, 12.0, 2.0), v(338.0, 14.0, 6.0), Look::Prop);
    LEVERS.into_iter().for_each(|lever| plate(l, BRIDGE, Vec3::X * at + lever, None));
    l.blocks.push(Block { center: v(351.0, 2.65, 0.0), half: Vec3::new(2.5, 0.35, 11.0), rot: Quat::from_rotation_y(-FRAC_PI_2), look: Look::Gate(BRIDGE) });
    slide(l, BRIDGE, l.blocks.len() - 1, Vec3::Y * 9.0, true);
    for [from, to] in [[north, -2.5], [2.5, south]] {
        l.wall(v(362.0, 0.0, from), v(362.8, 17.0, to), Look::Prop);
    }
    l.wall(v(362.0, 17.0, north), v(362.8, 18.0, south), Look::Prop);
    l.wall(v(362.0, 18.0, north), v(362.8, 60.0, south), Look::Unseen);
    let door = l.wall(v(362.0, 12.0, -2.5), v(362.8, 17.0, 2.5), Look::Gate(BRIDGE));
    slide(l, BRIDGE, door, Vec3::NEG_Y * 5.2, true);

    // 9 마지막 굴뚝
    l.wall(v(362.0, 0.0, WALK[0]), v(374.0, 12.0, WALK[1]), Look::Prop);
    l.wall(v(374.0, 0.0, WALK[0]), v(390.0, 24.0, WALK[1]), Look::Prop);
    l.wall(v(368.6, 15.0, WALK[0]), v(369.2, 25.0, WALK[1]), Look::Prop);
    l.rough(at + 369.4, 1.0, [15.0, 25.0], WALK);
    l.rough(at + 374.0, -1.0, [12.0, 23.3], WALK);
    // 10 바람개비 셋: 판에 적힌 차례로 쏜다.
    for [from, to] in [[north, -2.0], [2.0, south]] {
        l.wall(v(390.0, 24.0, from), v(390.8, 32.0, to), Look::Prop);
    }
    l.wall(v(390.0, 28.0, -2.0), v(390.8, 32.0, 2.0), Look::Prop);
    l.wall(v(390.0, 32.0, north), v(390.8, 60.0, south), Look::Unseen);
    let door = l.wall(v(390.0, 24.0, -2.0), v(390.8, 28.0, 2.0), Look::Gate(WHEELS));
    slide(l, WHEELS, door, Vec3::NEG_Y * 4.2, true);
    for (z, order) in [(-4.6, 1), (0.0, 2), (4.6, 0)] {
        l.switches.push(crate::level::Switch { order: Some(order), ..bell(WHEELS, v(389.2, if z == 0.0 { 29.0 } else { 26.0 }, z), None) });
    }
    l.boards.push(Board { group: WHEELS, pos: v(389.0, 33.6, 0.0), across: Vec3::Z });

    // 11 무너지는 성벽: 떨어지는 돌이 동쪽으로 달려가고, 성벽 조각은 차례로 들썩인다.
    for [west, east] in PIECES {
        l.wall(v(west, 0.0, WALK[0]), v(east, 24.0, WALK[1]), Look::Prop);
    }
    for (n, x) in LOOSE.into_iter().enumerate() {
        l.mover(v(x, 24.0, 0.0), v(x, 21.6, 0.0), Vec2::new(8.0, 10.0), 4.0, n as f32 / 3.0);
    }
    for x in [397.0, 403.0, 426.0, 430.0, 434.0, 456.0, 461.0, 466.0, 488.0, 493.0, 498.0, 503.0] {
        let late = ((x - PIECES[0][0]) / CRUMBLE * 60.0) as u32 % 360;
        l.floor_mut().drops.push(Drop { top: v(x, 34.0, 0.0), floor: 24.0, period: 360, late, lamp: false, when: None, on: false, frost: Default::default() });
    }
    // 12 문 앞에서
    l.switches.push(bell(WALL, v(519.0, 26.4, 0.0), None));

    l.net([at, at + 184.0], DEEP, -5.2);
    l.net([at + 184.0, at + WIDE], DEEP, 7.0);
    l.net([at + 374.0, at + WIDE], DEEP, 19.0);
    let floor = l.floor_mut();
    let coins = [
        (20.0, 1.0, 0.0, 2), (50.0, 3.5, 0.0, 2), (80.0, 7.0, 0.0, 1), (131.0, 4.0, 0.0, 1), (181.7, 13.6, 0.0, 1), (238.2, 18.6, -7.0, 1), (257.0, 13.0, -4.0, 1), (257.0, 13.0, 4.0, 1),
        (287.0, 15.4, 0.0, 1), (310.5, 15.0, 3.5, 1), (325.0, 15.0, -3.5, 1), (371.7, 20.0, 0.0, 1), (406.0, 25.0, 0.0, 1), (436.0, 25.0, 0.0, 1), (468.0, 25.0, 0.0, 1),
        // 옆길의 것
        (34.0, 4.2, -11.0, 1), (72.0, 5.6, -11.0, 1), (115.0, 5.6, -11.0, 1), (40.0, -1.2, 12.0, 1), (66.0, -1.2, 12.0, 1), (430.0, 28.4, -11.0, 1), (475.0, 27.0, -11.0, 1),
    ];
    floor.coins.extend(coins.into_iter().flat_map(|(x, y, z, count)| (0..count).map(move |n| v(x + n as f32 * 1.6, y, z))));
    // 꼬마별 대롱은 창턱에서 반짝인다.
    floor.finds.push((v(240.4, 18.4, -7.0), STAR));
    floor.camps.extend([(6.5, 0.0, 3.0), (152.0, 0.0, 2.0), (189.0, 12.0, 2.0), (260.0, 12.0, -5.0), (302.5, 12.0, 2.0), (365.5, 12.0, 2.0), (379.0, 24.0, 2.0), (454.0, 24.0, 2.0), (510.0, 24.0, 2.0)].map(|(x, y, z)| v(x, y, z)));
    for (x, y, z, big) in [(151.0, 0.8, 4.0, false), (206.0, 12.8, 4.0, false), (271.0, 12.8, 4.0, false), (366.0, 12.8, 4.0, false), (514.0, 24.8, 4.0, true), (53.0, -1.4, 12.5, false)] {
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
        // 문틀의 밑으로 따라 들어가게 낮춘다.
        ((212.0, 8.0), (268.0, 60.0), line(Vec3::X, Shot { back: 11.0, up: 3.2, ..BEHIND })),
        ((299.0, 8.0), (340.0, 60.0), View::top(Vec3::X)),
        ((340.0, -20.0), (364.0, 60.0), View::behind(Vec3::X)),
        ((364.0, -20.0), (375.0, 60.0), side),
        ((391.5, 8.0), (506.0, 60.0), line(Vec3::new(-1.0, 0.0, -1.0).normalize(), Shot { back: 17.0, up: 8.0, ..FRONT })),
        ((-1.0, -20.0), (WIDE + 1.0, 60.0), View::follow(Vec3::X)),
    ] {
        l.zone(v(from.0, from.1, north), v(to.0, to.1, south), view);
    }
    l.floor_mut().reveals.push((5, View::fixed(v(-26.0, 34.0, 34.0), v(110.0, 0.0, -4.0))));
}

pub(super) fn goal(w: &World) -> &'static str {
    let on = |group| w.level.group_on(group, w.tick);
    let open = |group| w.level.gates.iter().any(|g| g.group == group && g.t >= 1.0);
    let x = w.players.iter().flatten().map(|p| p.pos.x).fold(0.0, f32::max) - super::SPANS[5][0];
    match x {
        _ if on(WALL) => "팔랑의 무대로 가자",
        ..177.0 => "성벽을 따라 동쪽으로 달리자",
        ..210.0 => "굴뚝을 차고 오르자",
        ..GATE_ONE if !open(FIRST[0]) || !open(FIRST[1]) => "발판으로 건너편 문을 열자",
        ..GATE_TWO => "문이 닫히기 전에 지나가자",
        ..GATE_THREE if !open(CHIMES) => "한 호흡에 종 둘을 울리자",
        ..300.0 => "풍향계의 팔을 타고 건너자",
        ..345.0 if !open(BRIDGE) => "발판 둘로 도개교를 올리자",
        ..374.0 => "다리를 건너 굴뚝을 오르자",
        ..391.0 if !open(WHEELS) => "판에 적힌 차례로 쏘자",
        ..508.0 => "무너지기 전에 달리자",
        _ => "성벽 끝의 종을 울리자",
    }
}
const GATE_ONE: f32 = GATES[0];
const GATE_TWO: f32 = GATES[1];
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
        // 재운 공은 차서 남은 줄을 쓰러뜨린다.
        ..177.5 => {
            let ball = bot.w.ball_near(p.pos, p.facing).is_some_and(|b| !b.1);
            Input { special: ball && p.ground.is_some() && !p.held.special, ..shoot(run(x + 6.0, 0.0, lane)) }
        }
        ..184.2 if y < 11.9 => if x > 179.6 { bot.climb(1.0) } else { run(182.0, 0.0, 0.0) },
        ..GATE_THREE_PAST => lanes(bot, at, x),
        ..300.5 => arms(bot, at, x),
        ..340.5 if !open(BRIDGE) => levers(bot, at),
        ..366.0 => run(x + 8.0, 12.0, 0.0),
        ..374.4 if y < 23.9 => if x > 369.6 { bot.climb(1.0) } else { run(371.8, 12.0, 0.0) },
        ..391.5 if !open(WHEELS) => wheels(bot, at),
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

/// 두 줄 성벽. 제 줄의 문이 열려 있으면 지나고, 혼자 남았으면 건너편 문을 열고 건너간다.
fn lanes(bot: &Bot, at: f32, x: f32) -> Input {
    let p = bot.p;
    let side = usize::from(p.pos.z < 0.0);
    let z = |side: usize| [4.0, -4.0][side];
    let go = |x: f32, side: usize| Input { attack: sees_enemy(bot.w, bot.i), ..bot.go(at + x, 12.0, z(side)) };
    // 두 줄 사이에 떠 있는 동안에는 가던 쪽으로 계속 간다.
    if x < 214.5 {
        return go(x + 6.0, if bot.w.solo() { 0 } else { bot.i });
    }
    if p.ground.is_none() && p.pos.z.abs() < 1.9 && p.vel.z.abs() > 1.0 {
        return Input { jump: p.vel.y > 0.0 && p.held.jump, ..bot.walk(p.pos.with_z(z(usize::from(p.vel.z < 0.0)))) };
    }
    let swing = |group: usize| bot.w.level.gates.iter().find(|g| g.group == group).map_or(0.0, |g| g.t);
    let Some(n) = GATES.iter().position(|&g| x < g + 1.0) else { return go(x + 8.0, side) };
    if n == 2 {
        if swing(CHIMES) >= 1.0 {
            return go(x + 6.0, side);
        }
        if x < 257.5 {
            return bot.go(at + 259.5, 12.0, z(side));
        }
        // 제 줄의 종부터 치고, 남은 종은 돌아서서 친다.
        let bells = bot.w.level.switches.iter().filter(|s| s.group == CHIMES && s.on_until == 0);
        let Some(left) = bells.min_by(|a, b| (a.pos.z - p.pos.z).abs().total_cmp(&(b.pos.z - p.pos.z).abs())) else { return Input::default() };
        let way = (left.pos - p.pos).with_y(0.0).normalize();
        let turned = p.facing.dot(way) > 0.98;
        return Input { attack: turned, ..bot.walk(p.pos + way * if turned { 0.0 } else { 0.35 }) };
    }
    let groups = [FIRST, SECOND][n];
    let mate = bot.w.players[1 - bot.i].as_ref().is_some_and(|m| m.pos.x - at < GATES[n] && m.pos.z * p.pos.z < 0.0);
    match () {
        _ if swing(groups[side]) > 0.6 || x > GATES[n] - 0.9 => go(x + 6.0, side),
        // 내 발판이 연 건너편 문으로 간다.
        _ if !mate && swing(groups[1 - side]) > if n == 0 { 0.99 } else { 0.3 } => bot.go(at + x.min(GATES[n] - 3.0) + 1.0, 12.0, z(1 - side)),
        _ => go(PLATES[n], side),
    }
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

/// 둘이면 하나씩, 혼자면 하나를 밟고 다른 하나로 간다.
fn levers(bot: &Bot, at: f32) -> Input {
    let [low, high] = LEVERS.map(|lever| Vec3::X * at + lever);
    let pressed = bot.w.level.switches.iter().any(|s| s.group == BRIDGE && s.pos.distance(low) < 0.1 && s.on_until > bot.w.tick);
    let feet = bot.feet();
    let to = if bot.w.solo() && pressed || !bot.w.solo() && bot.i == 1 { high } else { low };
    if to == high && feet.y < 13.9 {
        // 받침의 서쪽에서 뛰어오른다.
        let near = (feet.x - high.x + 4.5).abs() < 2.4 && (feet.z - high.z).abs() < 1.5;
        return if near { Input { jump: bot.hop(true), ..bot.walk(high) } } else { bot.go(high.x - 4.5, 12.0, high.z) };
    }
    if to == low && feet.y > 13.0 { bot.walk(low) } else { bot.go(to.x, to.y, to.z) }
}

/// 판에 적힌 차례로 바람개비를 겨눈다.
fn wheels(bot: &Bot, at: f32) -> Input {
    let p = bot.p;
    let stand = Vec3::new(at + 382.0, 24.0, bot.lane);
    if (p.pos - stand).with_y(0.0).length() > 1.2 {
        return bot.go(stand.x, stand.y, stand.z);
    }
    let next = bot.w.sequence_done(WHEELS);
    let Some(wheel) = bot.w.level.switches.iter().find(|s| s.group == WHEELS && s.order == Some(next)) else { return Input::default() };
    let way = (wheel.pos - p.pos).with_y(0.0).normalize();
    let turned = p.facing.dot(way) > 0.995 && bot.lead([at + 375.0, at + 391.0]);
    Input { attack: turned, ..bot.walk(p.pos + way * if turned { 0.0 } else { 0.35 }) }
}
