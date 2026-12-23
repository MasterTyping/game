//! 성 2층 "태엽 탑".
//!
//! 시계 현관(승강기) | 태엽 건널목 | 톱니 골목 | 시계추 탑 | 두 사람의 톱니문 | 폭주하는 태엽 | 째깍의 무대

use glam::{Quat, Vec2, Vec3};

use crate::boss::{Arena, Beat, Boss, HazardKind, Layer, Prop, PropKind, Touch};
use crate::castle::{Blade, DEPTH, Floor, Place, Wind, sees_enemy, walk};
use crate::level::{Block, EnemyKind, Gate, Hook, Lesson, Level, Look, Sign, SwitchKind};
use crate::rpg::{Element, Skill};
use crate::story::{Line, Speaker, cry, say, shout, smile};
use crate::{DT, Input, Player, RADIUS, World};

/// 방을 나누는 벽. 장식도 이 자리를 본다.
pub const EDGES: [f32; 8] = [-6.0, 20.0, 47.0, 71.0, 95.0, 126.0, 156.0, 182.0];
/// 2단 점프로 닿지 않아 승강기를 타야 하는 받침대와, 더 높은 시계추 탑.
pub const STAND: f32 = 7.5;
pub const TOWER: f32 = 12.0;
/// 시계추 탑 가운데의 쉼터.
const REST: f32 = 7.0;
/// 새가 바람을 타야 닿는 난간과, 그 너머의 높은 단.
const BALCONY: f32 = 9.0;
const PERCH: f32 = 8.0;
const EXIT: f32 = 178.0;
const WIND: usize = 3;
const COG: usize = 9;
const PAIR: usize = 4;
const POUND: usize = 10;
const HOOK: usize = 11;
/// 갈고리를 배우는 자리. 고리가 걸린 구덩이 바로 앞이다.
const HOOK_ORB: Vec3 = Vec3::new(128.3, 1.4, 0.0);

const CLOCK: Speaker = Speaker::Boss(Place::Clock);

pub(crate) const ENTER: &[Line] = &[
    say(Speaker::Two, "바닥이 전부 톱니야. 가만히 있는 게 하나도 없어."),
    say(Speaker::One, "발판은 가까이 올 때까지 기다렸다가 타. 톱니에는 닿지 말고."),
    shout(Speaker::Shadow, "왜 이렇게 늦었어!"),
    say(Speaker::One, "기다렸어?"),
    shout(Speaker::Shadow, "아니거든. 불은 째깍이 쥐고 있으니까 헛걸음하지 말라는 얘기야."),
    smile(Speaker::One, "늦었다고 해 놓고는."),
];
pub(crate) const BOSS: &[Line] = &[
    shout(CLOCK, "약속보다 삼 초 늦었군."),
    say(Speaker::One, "약속한 적 없는데."),
    say(CLOCK, "야간 당직은 변명을 듣지 않는다. 화로의 불을 삼켜서 힘은 남아돌지. 바람만 불지 마라."),
    say(Speaker::Two, "방금 자기 약점을 말한 거지?"),
    cry(CLOCK, "...못 들은 걸로 해라."),
    say(Speaker::One, "등에 태엽도 달렸어. 다 풀려서 어지러워할 때를 노리자."),
];
pub(crate) const WON: &[Line] = &[
    cry(CLOCK, "태엽이... 다 풀렸군. 앉아 보는 게 며칠 만인지."),
    say(Speaker::One, "며칠을 계속 서 있었다고?"),
    say(CLOCK, "밤새 종을 쳐야 하니까. 도둑님이 조용한 건 싫다더군. 까닭은 안 물었다. ...불은 가져가라."),
    smile(Speaker::One, "따뜻해. 불의 대롱이면 막힌 쇠문도 녹이겠어."),
    say(Speaker::Princess, "들려요? 저는 성 꼭대기에 있어요. 가장 큰 유리구슬 안이에요."),
    say(Speaker::Two, "들려요! 다친 데는 없어요?"),
    smile(Speaker::Princess, "저는 괜찮아요. 여기까지 발소리가 들리거든요. 요즘은 그 소리를 세고 있어요."),
    say(Speaker::One, "금방 갈게요. 조금만 더 세고 있어요."),
];

pub(crate) fn level() -> Level {
    // 받침대 밑도 비워야, 떨어졌다 돌아올 때 받침대 속으로 들어가지 않는다.
    let pits = [[11.0, 15.5], [26.5, 43.0], [86.0, 90.0], [101.0, 106.0], [131.0, 151.0]];
    let mut l = Level::shell(Place::Clock, &EDGES, &pits, EXIT);
    let v = Vec3::new;
    let wide = Vec2::splat;

    // 시계 현관: 떨어질 곳이 없는 데서 승강기를 배운다. 받침대에서 돌아보면 동전 선반이 보인다.
    l.wall(v(11.0, -2.0, -DEPTH), v(15.5, STAND, DEPTH), Look::Floor);
    l.mover(v(8.9, 0.3, 0.0), v(8.9, STAND + 0.1, 0.0), wide(3.6), 7.0, 0.0);
    l.wall(v(-1.0, STAND, -DEPTH), v(5.0, STAND + 0.5, -3.8), Look::Prop);

    // 태엽 건널목: 옆으로, 엇갈려 옆으로, 위아래로 움직이는 발판
    l.mover(v(29.8, 0.2, -3.6), v(29.8, 0.2, 3.6), wide(3.8), 6.0, 0.0);
    l.mover(v(34.8, 0.2, 3.6), v(34.8, 0.2, -3.6), wide(3.6), 6.0, 0.0);
    l.mover(v(39.8, -0.6, 0.0), v(39.8, 1.4, 0.0), wide(3.6), 4.0, 0.0);
    // 씨앗을 키워야 오르는 선반
    l.wall(v(40.5, 7.6, -DEPTH), v(46.4, 8.1, -4.2), Look::Prop);
    l.seal(v(42.7, 2.9, -3.4), v(44.9, 3.6, -1.2), Element::Water);

    // 톱니 골목: 아래는 쓸고 지나가는 톱니, 위는 난간 길
    l.wall(v(51.5, 3.6, -DEPTH), v(67.5, 4.2, -4.0), Look::Prop);
    for x in [56.5, 62.5] {
        l.wall(v(x - 0.4, 0.0, -DEPTH), v(x + 0.4, 3.6, -4.0), Look::Prop);
    }
    l.seal(v(56.9, 0.0, -4.7), v(62.1, 3.6, -4.1), Element::Wind);

    // 시계추 탑: 승강기, 쉼터, 톱니가 지키는 비스듬한 승강기
    l.mover(v(76.0, 0.3, 1.0), v(76.0, REST + 0.1, 1.0), wide(3.6), 7.0, 0.0);
    l.wall(v(78.0, REST - 0.7, -5.0), v(81.2, REST, 3.0), Look::Prop);
    l.mover(v(83.4, REST - 0.6, 3.4), v(83.4, TOWER + 0.1, -2.6), wide(3.6), 7.0, 0.5);
    l.wall(v(86.0, -2.0, -DEPTH), v(90.0, TOWER, DEPTH), Look::Floor);

    // 두 사람의 톱니문: 상자가 바람을 일으키고, 새가 난간의 발판으로 문을 내린다.
    l.wall(v(101.9, -2.0, 2.0), v(105.1, 0.0, 5.2), Look::Prop);
    l.switch(SwitchKind::Plate, WIND, v(103.5, 0.0, 3.6));
    l.add_crate(WIND, v(97.5, 0.6, 4.5));
    l.wall(v(101.5, BALCONY - 0.7, -DEPTH), v(108.0, BALCONY, -3.6), Look::Prop);
    l.switch(SwitchKind::Plate, COG, v(106.0, BALCONY, -5.3));
    l.switches[1].solo_pos = v(108.5, 0.0, 3.5);
    cog(&mut l);
    // 어느 쪽에 혼자 남아도 돌아올 수 있게, 문 동쪽에만 디딤돌을 둔다.
    l.wall(v(112.6, 0.0, -DEPTH), v(115.2, 4.5, -4.0), Look::Prop);
    l.wall(v(120.0, 0.0, -DEPTH), v(123.4, PERCH, -3.8), Look::Prop);
    l.switch(SwitchKind::Plate, PAIR, v(121.7, PERCH, -5.4));
    l.switches[2].solo_pos = v(117.0, 0.0, 1.5);
    l.switch(SwitchKind::Plate, PAIR, v(122.5, 0.0, 3.6));
    l.shut(EDGES[5], PAIR);

    // 폭주하는 태엽: 고리를 타고 넘거나, 빠른 발판과 큰 톱니 사이를 뛰어 건넌다.
    for (x, z) in [(134.0, 3.8), (141.0, -3.8), (148.0, 3.8)] {
        l.mover(v(x, 0.2, z), v(x, 0.2, -z), wide(3.6), 4.5, 0.0);
    }
    for x in [137.0, 146.0] {
        l.hooks.push(Hook { pos: v(x, 6.5, 0.0), group: None });
    }

    // 저장이 순서로 가리키므로 스위치의 맨 뒤에 둔다.
    l.switch(SwitchKind::Orb(Skill::Pound), POUND, v(50.0, 1.4, 0.0));
    l.switch(SwitchKind::Orb(Skill::Hook), HOOK, HOOK_ORB);

    for (kind, x, z) in [
        (EnemyKind::Chaser, 17.8, 3.5),
        (EnemyKind::Chaser, 44.8, 3.5),
        (EnemyKind::Spiky, 68.8, 1.0),
        (EnemyKind::Chaser, 81.5, -4.0),
        (EnemyKind::Spiky, 92.6, 0.0),
        (EnemyKind::Chaser, 109.0, -2.0),
        (EnemyKind::Spiky, 118.5, 0.0),
        (EnemyKind::Chaser, 153.5, 2.5),
    ] {
        l.add_enemy(kind, v(x, 0.6, z), Vec3::Z);
    }
    for (lesson, player, x, y) in [
        (Lesson::Throw, 0, 98.4, 5.4),
        (Lesson::Glide, 1, 104.4, 5.4),
        (Lesson::Hook, 0, 130.0, 5.4),
        (Lesson::Hook, 1, 135.6, 5.4),
    ] {
        l.signs.push(Sign { lesson, player, pos: v(x, y, -6.6), across: Vec3::X });
    }
    for (x, y, z, big) in [
        (18.0, 0.8, -4.5, false),
        (25.0, 0.8, 4.5, false),
        (45.5, 8.9, -5.5, true),
        (61.0, 0.8, -5.8, true),
        (69.5, 0.8, 5.0, false),
        (79.6, REST + 0.8, -3.5, false),
        (92.5, 0.8, -4.5, true),
        (110.0, 0.8, 5.0, false),
        (124.5, 0.8, -5.0, false),
        (128.5, 0.8, 4.5, true),
        (159.5, 0.8, -5.5, false),
        (179.5, 0.8, 5.5, false),
    ] {
        l.add_fruit(v(x, y, z), big);
    }
    let mut coins = vec![];
    for (x, y, z, count) in [
        (-0.2, STAND + 1.2, -5.2, 4),
        (12.4, STAND + 0.7, 0.0, 2),
        (41.3, 8.8, -5.5, 3),
        (53.0, 4.9, -5.4, 3),
        (64.0, 4.9, -5.4, 2),
        (57.7, 0.7, -5.8, 2),
        (87.2, TOWER + 0.7, 0.0, 2),
        (102.6, BALCONY + 0.7, -5.3, 2),
        (136.0, 8.0, 0.0, 2),
        (145.0, 8.0, 0.0, 2),
    ] {
        coins.extend((0..count).map(|i| v(x + i as f32 * 1.6, y, z)));
    }
    coins.extend([29.8, 34.8, 39.8].map(|x| v(x, 2.4, 0.0)));
    coins.extend([53.8, 58.6, 63.4].map(|x| v(x, 0.7, 1.0)));

    let blade = |from, to, seconds: f32, phase, radius| Blade { from, to, period: (seconds * 60.0) as u32, phase, radius, lamp: None };
    let sweep = |x, seconds, phase| blade(v(x, 0.9, -2.6), v(x, 0.9, 5.8), seconds, phase, 1.1);
    let floor = l.floor_mut();
    *floor = Floor {
        coins,
        blades: vec![
            sweep(55.5, 4.0, 0.0),
            sweep(60.0, 3.6, 0.35),
            sweep(64.5, 3.2, 0.7),
            // 난간 길을 따라 구르는 톱니
            blade(v(54.0, 4.9, -5.4), v(66.0, 4.9, -5.4), 6.0, 0.0, 0.8),
            // 시계추
            blade(v(83.4, 10.6, -5.0), v(83.4, 10.6, 5.0), 3.5, 0.25, 0.8),
            // 발판 사이를 구르는 큰 톱니
            blade(v(133.0, 0.2, 0.0), v(149.0, 0.2, 0.0), 8.0, 0.0, 1.8),
        ],
        winds: vec![
            Wind { pos: v(98.6, 0.0, -3.4), radius: 2.0, height: 13.0, group: Some(WIND), on: false },
            Wind { pos: v(117.0, 0.0, -4.0), radius: 2.0, height: 12.0, group: None, on: true },
        ],
        camps: vec![
            v(1.5, 0.0, -3.0),
            v(22.0, 0.0, -2.0),
            v(49.0, 0.0, -2.0),
            v(72.6, 0.0, -2.0),
            v(97.0, 0.0, -2.0),
            v(128.0, 0.0, -2.0),
            v(152.6, 0.0, -2.0),
        ],
        boss: Some(Boss::new(Place::Clock, v(172.0, SIT, 0.0), 1.5, 4800.0)),
        ..floor.clone()
    };
    l
}

/// 방을 가로막은 큰 문. 한 번 다 내려가면 그대로 있으므로 저장해도 갇히지 않는다.
fn cog(l: &mut Level) {
    let closed = Vec3::new(112.0, BALCONY / 2.0, 0.0);
    let look = Look::Gate(COG);
    l.blocks.push(Block { center: closed, half: Vec3::new(0.5, BALCONY / 2.0, DEPTH), rot: Quat::IDENTITY, look });
    let open = closed - Vec3::Y * (BALCONY + 0.2);
    l.gates.push(Gate { group: COG, block: l.blocks.len() - 1, closed, open, t: 0.0, latch: true, from: 111.5, to: 112.5, lane: 0.0 });
}

/// 째깍의 동작. 그림도 이 번호를 본다.
pub mod act {
    /// 숨을 고르며 다음 동작을 정한다.
    pub const SIT: u32 = 0;
    pub const HOP: u32 = 1;
    pub const SPIT: u32 = 2;
    pub const BOMBS: u32 = 3;
    /// 태엽이 풀려 어지럽다.
    pub const DIZZY: u32 = 4;
    /// 길을 따라 구르는 톱니를 내보낸다.
    pub const GEARS: u32 = 5;
    /// 태엽 갑옷을 입는다. 발판 둘이 솟는다.
    pub const CLAD: u32 = 6;
    /// 사람이 선 줄로 곧게 들이받는다. 벽에 부딪치면 비틀거린다.
    pub const CHARGE: u32 = 7;
    /// 혀로 바닥을 낮게 훑는다.
    pub const TONGUE: u32 = 8;
    /// 서쪽 벽과 동쪽 벽에서 번갈아 물결이 온다.
    pub const PENDULUM: u32 = 9;
    /// 무대 한가운데에서 긴 바늘과 짧은 바늘이 돈다.
    pub const CHIME: u32 = 10;
    /// 웅크렸다가 뛰어오르는 틱과 내려앉는 틱.
    pub const LEAP: u32 = 32;
    pub const LAND: u32 = 68;
    /// 화가 나면 제자리에서 다시 웅크렸다 뛰는 틱과 내려앉는 틱.
    pub const AGAIN: u32 = 84;
    pub const STOMP: u32 = 118;
    /// 입을 벌리고 처음 뱉기까지의 틱.
    pub const GULP: u32 = 36;
}

/// 앉아 있을 때 몸 가운데의 높이.
const SIT: f32 = 1.4;
/// 단계마다 하는 동작들. 새로 보이는 것을 맨 앞에 둬서 꼭 만나게 한다.
pub(crate) const PHASES: [&[Beat]; 10] = [
    &[&[(act::CHARGE, 1)], &[(act::HOP, 1)], &[(act::CHARGE, 2)], &[(act::SPIT, 1)], &[(act::HOP, 1)], &[(act::DIZZY, 1)]],
    &[&[(act::TONGUE, 1)], &[(act::CHARGE, 2)], &[(act::HOP, 1)], &[(act::TONGUE, 2)], &[(act::SPIT, 1)], &[(act::DIZZY, 1)]],
    &[&[(act::BOMBS, 1)], &[(act::CHARGE, 2)], &[(act::HOP, 2)], &[(act::TONGUE, 1)], &[(act::BOMBS, 1)], &[(act::DIZZY, 1)]],
    // 갑옷을 입는다.
    &[&[(act::CLAD, 1)], &[(act::SPIT, 2)], &[(act::CHARGE, 2)], &[(act::TONGUE, 2)], &[(act::HOP, 2)], &[(act::DIZZY, 1)]],
    &[&[(act::PENDULUM, 1)], &[(act::CHARGE, 2)], &[(act::SPIT, 1), (act::PENDULUM, 1)], &[(act::CLAD, 1)], &[(act::HOP, 2)], &[(act::BOMBS, 1)]],
    &[&[(act::CHARGE, 2), (act::BOMBS, 1)], &[(act::BOMBS, 1), (act::PENDULUM, 1)], &[(act::HOP, 2)], &[(act::CLAD, 1)], &[(act::DIZZY, 1)]],
    // 무대의 시계가 돌기 시작한다.
    &[&[(act::GEARS, 1)], &[(act::CHARGE, 2)], &[(act::TONGUE, 1), (act::GEARS, 1)], &[(act::HOP, 2)], &[(act::CLAD, 1)], &[(act::BOMBS, 2)], &[(act::DIZZY, 1)]],
    &[&[(act::CHIME, 1)], &[(act::CHARGE, 3)], &[(act::SPIT, 2), (act::CHIME, 1)], &[(act::HOP, 2)], &[(act::GEARS, 1)], &[(act::TONGUE, 2)]],
    &[&[(act::CHARGE, 2), (act::PENDULUM, 1)], &[(act::CLAD, 1), (act::CHIME, 1)], &[(act::HOP, 2)], &[(act::BOMBS, 2)], &[(act::TONGUE, 2)]],
    &[&[(act::SPIT, 2), (act::CHIME, 1), (act::GEARS, 1)], &[(act::CHARGE, 3)], &[(act::TONGUE, 2), (act::BOMBS, 1)], &[(act::HOP, 3)]],
];

/// 동작마다 사람이 읽고 해내야 하는 양.
#[cfg(test)]
pub(crate) fn weight(act: u32) -> f32 {
    match act {
        act::HOP | act::TONGUE => 1.5,
        act::BOMBS | act::GEARS | act::CHARGE | act::PENDULUM => 2.0,
        act::CLAD | act::CHIME => 2.5,
        _ => 1.0,
    }
}

/// 줄을 맞추는 틱, 멈춰 서서 알리는 틱, 달리는 빠르기, 달린 뒤 숨을 고르는 틱. 세기만큼 거듭 들이받는다.
const LINE_UP: u32 = 40;
const LOCK: [u32; 3] = [50, 44, 40];
const RUSH: [f32; 3] = [14.0, 16.0, 18.0];
const SKID: u32 = 22;
/// 한 번에 달리는 거리. 무대 한가운데에서는 벽에 닿지 않아, 벽 쪽으로 꾀어내야 부딪친다.
const RUN: f32 = 10.0;
/// 벽에 부딪친 몸 가운데와 벽의 거리, 그때 비틀거리는 틱.
const WALL: f32 = 1.6;
const CRASH: u32 = 160;
/// 고리의 빠르기. 뒤의 것이 늘 더 느려서 다시 뛸 틈이 있다.
const RINGS: [&[f32]; 3] = [&[7.5], &[9.0, 6.5], &[9.5, 7.5, 6.0]];
const BOUNCE: u32 = act::STOMP - act::LAND;
const FANS: [&[f32]; 3] = [&[0.0], &[-0.45, 0.0, 0.45], &[-0.8, -0.4, 0.0, 0.4, 0.8]];
/// 혀를 내밀기까지의 틱, 훑기 전에 알리는 틱, 훑는 각도의 반, 초당 도는 각도, 길이.
const LICK: u32 = 24;
const LASH_WAIT: u32 = 36;
pub const LASH_ARC: f32 = 1.1;
const LASH_TURN: [f32; 3] = [2.0, 2.4, 2.8];
pub const LASH: f32 = 9.5;
/// 물결의 수, 사이의 틱, 빠르기. 첫 물결은 `TICK`에 서쪽에서 온다. 사이가 한 번 뛰었다 내려서는 54틱보다 짧으면 가운데에서는 피할 수 없다.
const SWINGS: [(u32, u32, f32); 3] = [(3, 70, 8.0), (4, 60, 9.0), (6, 58, 10.0)];
const TICK: u32 = 45;
/// 긴 바늘과 짧은 바늘이 초당 도는 각도, 도는 틱. 바늘의 길이와 알리는 틱.
const HANDS: [(f32, f32, u32); 3] = [(1.2, 0.8, 360), (1.3, -0.8, 400), (1.5, -1.0, 420)];
const HAND: (f32, f32) = (10.0, 5.0);
const HAND_WAIT: u32 = 48;
/// 떨어진 폭탄이 터지기까지의 틱과, 튕겨 보냈을 때의 피해.
pub const FUSE: u32 = 240;
pub(crate) const BOMB: f32 = 0.7;
pub(crate) const BOMB_HP: f32 = 40.0;
/// 폭탄이 되는 낙하물의 크기.
pub(crate) const BOMB_SEED: f32 = 1.0;
const BLAST: f32 = 80.0;
/// 폭탄이 네 쪽으로 보내는 짧은 물결의 빠르기, 틱, 반쪽. 대각선은 비어 있다.
pub const BURST: (f32, u32, f32) = (7.0, 40, 0.8);
/// 발판이 눌려 있는 틱. 둘이면 뛰어 피하는 동안만 버티고, 혼자면 내려와서 때릴 틈을 준다.
const HOLD: u32 = 45;
const SOLO_HOLD: u32 = 420;
/// 갑옷이 견디는 피해와, 붙들린 동안 틱마다 저절로 닳는 양. 둘이 붙들면 더 빨리 닳는다.
const ARMOR: f32 = 140.0;
const WEAR: f32 = 0.25;
const DUO_WEAR: f32 = 0.35;
const BROKEN: u32 = 240;
/// 톱니가 구르는 길, 제자리에서 도는 틱, 구르는 빠르기.
const LANES: [f32; 3] = [-4.4, 0.0, 4.4];
pub const REV: u32 = 48;
const ROLL: f32 = 7.5;

/// 다음에 태엽이 풀릴 때까지 남은 정도(0~1). 등의 태엽이 이만큼 빠르게 돈다.
pub fn wound(b: &Boss) -> f32 {
    let len = PHASES[b.phase as usize].len() as u32;
    1.0 - (b.beat.saturating_sub(1) % len) as f32 / len as f32
}

/// 세기로 고른다.
fn tier<T: Copy>(table: [T; 3], level: u32) -> T {
    table[(level.clamp(1, 3) - 1) as usize]
}

/// 한 번 들이받는 데 걸리는 틱.
fn stride(level: u32) -> u32 {
    LINE_UP + tier(LOCK, level) + (RUN / tier(RUSH, level) / DT) as u32 + SKID
}

/// 들이받는 동작의 때. (멈춰 서서 알리는 정도 0~1, 남은 거리). 0이면 아직 줄을 맞추는 중이다.
pub fn charge(b: &Boss) -> (f32, f32) {
    let (t, lock) = (b.ticks % stride(b.level), tier(LOCK, b.level));
    let ready = (t.saturating_sub(LINE_UP) as f32 / lock as f32).min(1.0);
    (ready, (RUN - t.saturating_sub(LINE_UP + lock) as f32 * tier(RUSH, b.level) * DT).max(0.0))
}

/// 지금 훑으려는 혀. (도는 쪽, 알리는 정도. 1이 넘으면 훑는 중이다)
pub fn licking(b: &Boss) -> Option<(f32, f32)> {
    let since = b.ticks.checked_sub(LICK).filter(|_| b.act == act::TONGUE)?;
    let (one, n) = (LASH_WAIT + lash(b.level), since / (LASH_WAIT + lash(b.level)));
    (n < b.level).then(|| (if n.is_multiple_of(2) { 1.0 } else { -1.0 }, (since % one) as f32 / LASH_WAIT as f32))
}

/// 혀가 훑는 틱.
fn lash(level: u32) -> u32 {
    (LASH_ARC * 2.0 / tier(LASH_TURN, level) / DT) as u32
}

/// 지금 알리는 물결. (서쪽이면 -1, 동쪽이면 1, 알리는 정도 0~1)
pub fn swing(level: u32, ticks: u32) -> Option<(f32, f32)> {
    let (count, gap, _) = tier(SWINGS, level);
    let n = ticks.saturating_sub(TICK).div_ceil(gap);
    let left = TICK + n * gap - ticks;
    (n < count && left <= TICK).then(|| (if n.is_multiple_of(2) { -1.0 } else { 1.0 }, 1.0 - left as f32 / TICK as f32))
}

/// 비틀거리는 동안 바닥으로 내려앉는다. 하던 공격은 예고부터 다시 하게 그만두고, 혀와 시곗바늘도 멎는다.
pub(crate) fn slump(b: &mut Boss, a: &mut Arena) {
    // 이미 떨어지던 폭탄은 그대로 내려앉고, 알린 대로 터진다.
    machines(a);
    a.hazards.retain(|h| h.kind != HazardKind::Beam);
    b.pos.y = (b.pos.y - 0.25).max(SIT);
    if !matches!(b.act, act::SIT | act::DIZZY) {
        b.act(act::SIT);
    }
}

pub(crate) fn attack(b: &mut Boss, a: &mut Arena) {
    machines(a);
    armor(b, a);
    if b.dazed > 0 {
        return;
    }
    let middle = Vec3::new((a.west + a.east) / 2.0, 0.0, 0.0);
    for l in b.layers() {
        if perform(b, a, l) {
            b.over.retain(|o| o.act != l.act);
        }
    }
    // 사슬에 묶이면 묶은 사람을 노린다.
    let prey = a.nearest(b.chain.unwrap_or(b.pos));
    match b.act {
        // 묶인 채로는 뛰거나 달리지 못한다.
        act::CHARGE if b.chain.is_some() => b.act(act::SIT),
        act::HOP if b.ticks < act::LEAP && b.chain.is_some() => b.act(act::SIT),
        act::HOP if b.ticks < act::LEAP => {
            // 구석에서만 싸우지 않게, 가운데에서 멀어지면 돌아간다.
            b.face(if (b.pos.x - middle.x).abs() > 5.0 { middle } else { prey });
        }
        act::HOP => {
            // 뛰는 동안에는 방향을 바꾸지 않는다.
            let rings = tier(RINGS, b.level);
            let arc = |from: u32, to: u32| (b.ticks.clamp(from, to) - from) as f32 / (to - from) as f32;
            let since = b.ticks.saturating_sub(act::LAND);
            let (turn, beat) = (since / BOUNCE, since % BOUNCE);
            let t = arc(act::LEAP, act::LAND);
            let again = if turn + 1 < rings.len() as u32 { beat.saturating_sub(act::AGAIN - act::LAND) as f32 / (act::STOMP - act::AGAIN) as f32 } else { 0.0 };
            b.pos.y = SIT + 14.4 * t * (1.0 - t) + 8.0 * again * (1.0 - again);
            // 몸으로 깔아뭉개지 않게 사람 바로 앞에 내린다.
            if b.ticks <= act::LAND && (a.nearest(b.pos) - b.pos).with_y(0.0).length() > 2.8 {
                b.pos += b.facing * 0.17;
                b.pos.x = b.pos.x.clamp(a.west + 5.0, a.east - 5.0);
                b.pos.z = b.pos.z.clamp(-4.5, 4.5);
            }
            if b.ticks >= act::LAND && beat == 0 {
                a.ring(b.pos.with_y(0.0), rings[turn as usize]);
            }
            if since >= (rings.len() as u32 - 1) * BOUNCE + 20 {
                b.pos.y = SIT;
                b.act(act::SIT);
            }
        }
        act::CHARGE => {
            let (ready, left) = charge(b);
            if b.ticks >= stride(b.level) * b.level {
                b.act(act::SIT);
            } else if ready == 0.0 {
                b.facing = Vec3::X * if prey.x < b.pos.x { -1.0 } else { 1.0 };
                if (prey - b.pos).with_y(0.0).length() > 2.8 {
                    b.pos.z += (prey.z.clamp(-4.5, 4.5) - b.pos.z).clamp(-0.08, 0.08);
                }
            } else if ready == 1.0 && left > 0.0 {
                b.pos.x += b.facing.x * tier(RUSH, b.level) * DT;
                let (west, east) = (a.west + WALL, a.east - WALL);
                if b.pos.x < west || b.pos.x > east {
                    b.pos.x = b.pos.x.clamp(west, east);
                    b.daze(CRASH);
                }
            }
        }
        act::SPIT => {
            if b.ticks < act::GULP {
                b.face(prey);
            }
            let since = b.ticks.saturating_sub(act::GULP);
            // 혀처럼 곧게 이어지는 공을 뱉고, 세면 양옆으로도 뱉는다.
            if b.ticks >= act::GULP && since <= 24 && since.is_multiple_of(8) {
                for &turn in tier(FANS, b.level) {
                    let dir = Quat::from_rotation_y(turn) * b.facing;
                    a.orb(b.pos.with_y(0.8) + dir * 1.4, dir * 11.0, 0.45);
                }
            }
            if since > 50 && b.over.is_empty() {
                b.act(act::SIT);
            } else if since > 50 + b.pause() {
                // 겹친 것이 끝날 때까지 쉬엄쉬엄 거듭 뱉는다.
                b.act(act::SPIT);
            }
        }
        act::TONGUE => {
            let one = LASH_WAIT + lash(b.level);
            let since = b.ticks.saturating_sub(LICK);
            // 다 훑고 혀를 감는 동안에는 돌아보지 않는다.
            if since.is_multiple_of(one) && since / one < b.level {
                b.face(prey);
            }
            if b.ticks >= LICK && since.is_multiple_of(one) && since / one < b.level {
                let way = if (since / one).is_multiple_of(2) { 1.0 } else { -1.0 };
                a.beam(b.pos.with_y(0.5), Quat::from_rotation_y(-way * LASH_ARC) * b.facing * LASH, way * tier(LASH_TURN, b.level), LASH_WAIT, one);
            }
            if since > one * b.level + 10 {
                b.act(act::SIT);
            }
        }
        act::DIZZY => {
            if b.ticks > 130 {
                b.act(act::SIT);
            }
        }
        act::SIT => {
            b.face(prey);
            // 뛰는 중에 모습이 바뀌었으면 내려앉는다.
            b.pos.y = (b.pos.y - 0.25).max(SIT);
            if b.ticks > b.pause() && b.over.is_empty() {
                b.begin(PHASES[b.phase as usize]);
                while b.chain.is_some() && matches!(b.act, act::HOP | act::CHARGE) {
                    // 묶인 채로 할 수 있는 다음 것을 한다. 어느 단계에나 있다.
                    b.begin(PHASES[b.phase as usize]);
                }
                if b.act == act::CLAD && a.count(PropKind::Plate) > 0 {
                    b.act = act::SPIT;
                }
            }
        }
        _ => {
            if perform(b, a, Layer { act: b.act, level: b.level, ticks: b.ticks }) {
                b.act(act::SIT);
            }
        }
    }
}

/// 무대에서 벌어지는 동작을 한 틱 보낸다. 몸으로 하든 겹치든 같다. 끝났으면 `true`.
fn perform(b: &Boss, a: &mut Arena, l: Layer) -> bool {
    let prey = a.nearest(b.pos);
    match l.act {
        act::BOMBS => {
            // 사람 머리 위로 하나씩, 그 사이에 무대 곳곳으로 떨어진다. 마지막 것은 터지지 않는 쇳조각이다.
            let (n, count) = (l.ticks / 25, 3 + l.level);
            if l.ticks.is_multiple_of(25) && (1..=count).contains(&n) {
                let turn = (n * 5) as f32;
                let aside = Vec3::new(turn.cos(), 0.0, turn.sin()) * 3.5;
                let at = if n.is_multiple_of(2) { prey } else { prey + aside };
                a.rock(Vec3::new(at.x.clamp(a.west + 1.5, a.east - 1.5), 0.0, at.z.clamp(-5.5, 5.5)), if n == count { 0.9 } else { BOMB_SEED }, 60);
            }
            l.ticks > count * 25 + 65
        }
        act::GEARS => {
            roll_out(a, prey, l, b.round);
            l.ticks > 55 + gear_count(l.level) * 25
        }
        act::PENDULUM => {
            let (count, gap, speed) = tier(SWINGS, l.level);
            let since = l.ticks.saturating_sub(TICK);
            if l.ticks >= TICK && since.is_multiple_of(gap) && since / gap < count {
                let (x, way) = if (since / gap).is_multiple_of(2) { (a.west, 1.0) } else { (a.east, -1.0) };
                a.wave(Vec3::X * x, Vec3::X * way * speed, Vec3::Z * DEPTH);
                if let Some(wave) = a.hazards.last_mut() {
                    // 맞은편 벽에서 사라진다.
                    wave.life = ((a.east - a.west) / speed / DT) as u32;
                }
            }
            since > (count - 1) * gap + 80
        }
        act::CHIME => {
            let (long, short, life) = tier(HANDS, l.level);
            if l.ticks == 1 {
                let at = Vec3::new((a.west + a.east) / 2.0, 0.5, 0.0);
                a.beam(at, Vec3::X * HAND.0, long, HAND_WAIT, life);
                a.beam(at, Vec3::NEG_X * HAND.1, short, HAND_WAIT, life);
            }
            // 긴 바늘이 벽 너머까지 뻗지 않게 깎는다.
            for h in a.hazards.iter_mut().filter(|h| h.kind == HazardKind::Beam && h.turn == long) {
                let way = h.way.normalize_or(Vec3::X);
                h.way = way * HAND.0.min((DEPTH - 0.2) / way.z.abs().max(1e-3));
            }
            l.ticks > life
        }
        act::CLAD => {
            if l.ticks == 30 && a.count(PropKind::Plate) == 0 {
                plates(b, a);
            }
            l.ticks > 70
        }
        _ => true,
    }
}

/// 톱니 셋을 서 있는 길부터, 양쪽 벽에서 번갈아 내보낸다.
pub(crate) fn gears(b: &Boss, a: &mut Arena, prey: Vec3) {
    roll_out(a, prey, Layer { act: act::GEARS, level: 1, ticks: b.ticks }, b.round);
}

fn gear_count(level: u32) -> u32 {
    1 + level * 2
}

fn roll_out(a: &mut Arena, prey: Vec3, l: Layer, round: u32) {
    if (20..20 + gear_count(l.level) * 25).contains(&l.ticks) && (l.ticks - 20).is_multiple_of(25) {
        let n = (l.ticks as usize - 20) / 25;
        let mine = LANES.iter().position(|z| (z - prey.z).abs() < 2.2).unwrap_or(0);
        let x = if (n + round as usize / 2).is_multiple_of(2) { a.west + 1.3 } else { a.east - 1.3 };
        a.prop(PropKind::Gear, Vec3::new(x, 0.8, LANES[(mine + n) % 3]), 0.8, 50.0, 900);
    }
}

/// 갑옷을 입고 사슬 발판 둘을 세운다.
pub(crate) fn plates(b: &Boss, a: &mut Arena) {
    let middle = Vec3::new((a.west + a.east) / 2.0, 0.1, 0.0);
    for side in [-1.0, 1.0] {
        a.prop(PropKind::Plate, middle + Vec3::new(side * 6.5, 0.0, side * LANES[2]), 1.1, b.hp - ARMOR, u32::MAX);
    }
}

/// 폭탄이 내려앉고 터지는 것, 톱니가 구르기 시작하는 것.
pub(crate) fn machines(a: &mut Arena) {
    // 밀려난 폭탄이 갑자기 터지지 않게 수를 넉넉히 둔다. 한 번에 놓이는 것은 다섯 개까지다.
    a.land(PropKind::Bomb, 9, FUSE);
    let burst: Vec<Vec3> = a.props.iter().filter(|p| p.kind == PropKind::Bomb && p.flung.is_none() && p.ticks + 1 == p.life).map(|p| p.pos).collect();
    for at in burst {
        for way in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
            a.wave(at, way * BURST.0, way.cross(Vec3::Y) * BURST.2);
            if let Some(wave) = a.hazards.last_mut() {
                wave.life = BURST.1;
            }
        }
    }
    let middle = (a.west + a.east) / 2.0;
    for p in a.props.iter_mut().filter(|p| p.kind == PropKind::Gear && p.ticks >= REV && p.vel == Vec3::ZERO) {
        p.vel.x = (middle - p.pos.x).signum() * ROLL;
        p.life = p.ticks + ((middle - p.pos.x).abs() * 2.0 / ROLL / DT) as u32;
    }
}

/// 발판이 사슬로 보스를 붙들고 갑옷을 벌린다.
pub(crate) fn armor(b: &mut Boss, a: &mut Arena) {
    let mut plates: Vec<&mut Prop> = a.props.iter_mut().filter(|p| p.kind == PropKind::Plate).collect();
    b.chain = plates.iter().find(|p| p.down > 0).map(|p| p.pos);
    if plates.is_empty() {
        b.guard = false;
        return;
    }
    // 태엽이 풀려도 갑옷이 벌어진다.
    let open = b.chain.is_some() || b.act == act::DIZZY;
    b.guard = !open;
    // 발판의 hp는 갑옷이 부서질 때의 보스 체력이다.
    if open {
        plates.iter_mut().for_each(|p| p.hp += if a.solo { WEAR } else { DUO_WEAR });
    }
    if plates.iter().any(|p| b.hp <= p.hp) {
        plates.iter_mut().for_each(|p| p.life = 0);
        b.chain = None;
        b.daze(BROKEN);
    }
}

/// 물건을 건드렸을 때. 건드린 사람이 다치면 `true`.
pub(crate) fn touch(_b: &mut Boss, a: &mut Arena, n: usize, how: Touch, _who: usize) -> bool {
    let solo = a.solo;
    let p = &mut a.props[n];
    if let Touch::Bubble(damage, _) = how {
        p.hp -= damage;
    }
    let beaten = matches!(how, Touch::Pound | Touch::Hook | Touch::Dash) || matches!(how, Touch::Bubble(..)) && p.hp <= 0.0;
    match p.kind {
        // 내려찍기는 둘레를 모두 치므로 밟은 것으로 보지 않는다.
        PropKind::Plate if how != Touch::Pound => p.down = if solo { SOLO_HOLD } else { HOLD },
        PropKind::Bomb if beaten => (p.flung, p.life) = (Some(BLAST), p.ticks + 300),
        PropKind::Gear if beaten => p.life = 0,
        // 제자리에서 도는 동안은 닿아도 다치지 않는다.
        PropKind::Gear => return !matches!(how, Touch::Bubble(..)) && p.vel != Vec3::ZERO,
        _ => {}
    }
    false
}

/// 자동 입력이 싸우며 풀 장치. 갈 자리와, 그쪽으로 쏘기만 하면 되는지.
pub(crate) fn aid(w: &World, i: usize, boss: &Boss) -> Option<(Vec3, bool)> {
    let (p, props) = (w.players[i].as_ref()?, &w.level.floor.as_ref()?.props);
    let flat = |v: Vec3| v.with_y(0.0);
    // 두꺼비가 들이받을 줄에서 옆으로 비킨다.
    if boss.kind == Place::Clock && boss.act == act::CHARGE && boss.dazed == 0 && charge(boss).0 > 0.0 && charge(boss).1 > 0.0 {
        let to = p.pos - boss.pos;
        if to.z.abs() < 2.8 && (-1.5..RUN + 2.5).contains(&(to.x * boss.facing.x)) {
            // 가장자리에 몰리지 않는 쪽으로 비킨다.
            let side = if boss.pos.z.abs() > 2.5 { -boss.pos.z.signum() } else { 1.0_f32.copysign(to.z) };
            return Some((p.pos.with_z(boss.pos.z + side * 4.0), false));
        }
    }
    // 톱니가 굴러오면 길 사이로 비킨다.
    let coming = |g: &&Prop| g.vel.x != 0.0 && (g.pos.z - p.pos.z).abs() < 1.8 && (-1.5..8.0).contains(&((p.pos.x - g.pos.x) * g.vel.x.signum()));
    if let Some(g) = props.iter().filter(|g| g.kind == PropKind::Gear).find(coming) {
        let side = if g.pos.z.abs() > 1.0 { -g.pos.z.signum() } else { (p.pos.z - g.pos.z).signum() };
        return Some((p.pos.with_z(g.pos.z + side * 2.2), false));
    }
    let near = |kind| props.iter().filter(move |q| q.kind == kind && q.flung.is_none()).min_by(|a, b| a.pos.distance(p.pos).total_cmp(&b.pos.distance(p.pos)));
    if let Some(plate) = near(PropKind::Plate).filter(|_| w.solo() || i == 0) {
        let on = flat(plate.pos - p.pos).length() < 1.0;
        if !on && (!w.solo() || boss.chain.is_none()) {
            // 두꺼비가 길을 막으면 돌아간다.
            let (to, by) = (flat(plate.pos - p.pos).normalize_or_zero(), flat(boss.pos - p.pos));
            let blocked = by.length() < 4.0 && by.normalize_or_zero().dot(to) > 0.3;
            return Some((if blocked { p.pos + (to - by.normalize_or_zero() * 1.2).normalize_or(Vec3::Z) * 3.0 } else { plate.pos }, false));
        }
    }
    // 보스와 겹쳐 보이거나 아예 다른 쪽에 있어야 방울이 폭탄으로 간다.
    let ahead = flat(boss.pos - p.pos).normalize_or_zero();
    let clear = |q: &&Prop| {
        let to = flat(q.pos - p.pos);
        to.length() < 9.0 && !(0.55..0.98).contains(&to.normalize_or_zero().dot(ahead))
    };
    // 멈춰 서면 몸이 돌지 않으므로, 딴 데를 보고 있으면 보스 쪽으로 걷는다.
    let astray = (p.facing.dot(ahead) < 0.6).then_some((boss.pos, false));
    near(PropKind::Bomb).filter(clear).map(|q| (q.pos, true)).or(astray)
}

/// 지금 해야 할 일. 화면 아래에 뜬다.
pub(crate) fn hint(b: &Boss, props: &[Prop]) -> Option<&'static str> {
    // 도둑도 이 함수를 쓰는데 동작의 번호가 다르다.
    let doing = |act| b.kind == Place::Clock && (b.act == act || b.over.iter().any(|l| l.act == act));
    let any = |kind| props.iter().any(|p| p.kind == kind && p.flung.is_none());
    match () {
        _ if b.act == act::DIZZY => Some("태엽이 풀렸다! 몰아쳐라"),
        _ if b.chain.is_some() => Some("묶였다! 지금 때려라"),
        _ if doing(act::CHARGE) => Some("벽으로 꾀어 들이받게 해라"),
        _ if doing(act::TONGUE) => Some("훑는 혀를 뛰어넘어라"),
        _ if b.guard && doing(act::CHIME) => Some("발판을 밟아 사슬로 묶어라"),
        _ if doing(act::CHIME) => Some("도는 시곗바늘을 뛰어넘어라"),
        _ if doing(act::PENDULUM) => Some("똑딱! 양쪽 물결을 뛰어넘어라"),
        _ if any(PropKind::Gear) => Some("톱니를 뛰어넘거나 부숴라"),
        _ if any(PropKind::Plate) => Some("발판을 밟아 사슬로 묶어라"),
        _ if any(PropKind::Bomb) => Some("내려찍기나 갈고리로 폭탄을 날려라"),
        _ => None,
    }
}

/// 움직이는 발판의 윗면 가운데.
fn top(w: &World, floor: &Floor, mover: usize, later: u32) -> Vec3 {
    floor.movers[mover].at(w.tick + later) + Vec3::Y * 0.35
}

/// 다시 누르기를 섞어 2단 점프까지 다 쓰는 점프.
fn leap(w: &World, p: &Player) -> bool {
    p.ground.is_some() || p.vel.y > 0.0 || w.tick.is_multiple_of(2)
}

/// 승강기가 내려오면 올라타고, `out`의 높이에 이르면 건너간다.
fn ride(w: &World, p: &Player, lift: Vec3, wait: Vec3, out: Vec3) -> (Vec3, bool) {
    let feet = p.pos.y - RADIUS;
    let aboard = (p.pos - lift).with_y(0.0).abs().max_element() < 1.9 && feet > lift.y - 0.3;
    if feet > out.y - 0.8 {
        (out, feet < out.y - 0.1 && leap(w, p))
    } else if aboard {
        (lift, false)
    } else if lift.y < wait.y + 1.6 || p.ground.is_none() {
        let near = (p.pos - lift).with_y(0.0).length() < 3.6;
        (lift, near && (p.ground.is_some() || p.vel.y > 0.0))
    } else {
        (wait, false)
    }
}

/// 구덩이 위의 발판을 차례로 밟는다. `stones`는 (지금 자리, 뛰어서 닿을 때의 자리)이고 끝은 땅이다.
fn stones(p: &Player, stones: &[(Vec3, Vec3)]) -> (Vec3, bool) {
    let Some(next) = stones.iter().position(|(now, _)| now.x - 1.7 > p.pos.x) else { return (stones[stones.len() - 1].0, false) };
    let (now, soon) = stones[next];
    if p.ground.is_none() {
        // 갓 떠난 발판이 아니라 앞에 있는 발판에 내리고, 모자라면 한 번 더 뛴다.
        let past = if p.vel.y > 0.0 { 0.4 } else { -0.5 };
        let ahead = stones.iter().find(|(at, _)| at.x > p.pos.x + past).map_or((now, soon), |s| *s);
        let over = (ahead.0.x - p.pos.x).abs() < 1.7;
        let short = p.vel.y < 0.0 && !over && p.pos.y < now.y + 1.2;
        return (if over { ahead.0 } else { ahead.1 }, p.vel.y > 0.0 || short);
    }
    let here = if next == 0 { Vec3::new(now.x - 5.0, 0.0, soon.z.clamp(-1.0, 1.0)) } else { stones[next - 1].0 };
    let ready = (soon.z - p.pos.z).abs() < 2.4 && (p.pos.x - here.x).abs() < 1.6;
    if ready { (soon, true) } else { (here, false) }
}

/// 태엽 탑을 끝까지 푸는 자동 입력.
pub(crate) fn bot(w: &World, i: usize) -> Input {
    let (Some(p), Some(f)) = (&w.players[i], &w.level.floor) else { return Input::default() };
    let v = Vec3::new;
    let side = if i == 0 { -1.0 } else { 1.0 };
    let grounded = p.ground.is_some();
    let exit = v(EXIT + 1.0, 0.0, side);
    let (mut goal, mut jump, mut special, mut attack) = (exit, false, false, sees_enemy(w, i));
    match f.room(p.pos) {
        0 if p.pos.x < 14.5 => {
            (goal, jump) = ride(w, p, top(w, f, 0, 0), v(5.0, 0.0, side), v(15.0, STAND, side));
        }
        1 if p.pos.x < 43.5 => {
            let path = [1, 2, 3].map(|m| (top(w, f, m, 0), top(w, f, m, 36)));
            let bank = v(45.0, 0.0, side);
            (goal, jump) = stones(p, &[path[0], path[1], path[2], (bank, bank)]);
        }
        2 => {
            // 지나는 동안 톱니가 닿지 않을 때만 건넌다.
            let danger = f.blades[..3].iter().find(|b| {
                let ahead = b.from.x - p.pos.x;
                (1.7..4.5).contains(&ahead)
                    && (0..40).any(|t| {
                        let x = p.pos.x + t as f32 * 0.13;
                        b.at(w.tick + t).distance(v(x, p.pos.y, p.pos.z)) < b.radius + 1.0
                    })
            });
            if let Some(b) = danger {
                goal = v(b.from.x - 2.6, 0.0, p.pos.z);
            }
        }
        3 if p.pos.x < 89.0 => {
            let rest = v(80.0, REST, 1.0);
            (goal, jump) = if p.pos.y > REST && p.pos.x > 78.0 {
                ride(w, p, top(w, f, 5, 0), rest, v(89.5, TOWER, side))
            } else {
                ride(w, p, top(w, f, 4, 0), v(72.6, 0.0, 1.0), rest)
            };
        }
        4 => (goal, jump, special, attack) = together(w, i, p, f, attack),
        5 if !w.can(Skill::Hook) && p.pos.x < 129.5 => goal = HOOK_ORB,
        5 if p.pos.x < 151.0 => {
            goal = v(152.5, 0.0, 0.0);
            jump = grounded && p.pos.x > 129.8 || !grounded && p.vel.y > 0.0;
            let hook = w.pick_hook(p.pos, p.facing).is_some_and(|h| h.x > p.pos.x + 2.0);
            special = !grounded && p.hook.is_none() && hook && w.tick.is_multiple_of(2);
        }
        _ => {}
    }
    Input { stick: walk(w, i, goal), jump, attack, special, ..Default::default() }
}

/// 톱니문 방. 1P가 상자를 던져 바람을 일으키면 2P가 난간의 발판을 밟고, 문을 지난 뒤 둘이 함께 밟는다.
fn together(w: &World, i: usize, p: &Player, f: &Floor, shoot: bool) -> (Vec3, bool, bool, bool) {
    let v = Vec3::new;
    let grounded = p.ground.is_some();
    let press = w.tick % 4 < 2;
    let [cog, door] = [0, 1].map(|n| w.level.gates[n].t >= 1.0);
    let lit = |s: usize| w.level.switches[s].on_until > w.tick + 240;
    // 바람을 타고 `out`에 내린다.
    let fly = |wind: usize, out: Vec3| {
        let wind = &f.winds[wind];
        let there = (p.pos - out).with_y(0.0).length() < 3.0 && p.pos.y > out.y;
        let high = p.pos.y > out.y + 3.0 || !grounded && p.pos.y > out.y + 0.6 && !f.lifts(p.pos);
        let goal = if there || high { out } else { wind.pos };
        let near = (p.pos - wind.pos).with_y(0.0).length() < 1.2;
        (goal, wind.on && !there && (near || !grounded), !grounded, false)
    };
    // 구덩이 앞과 상자의 섬에서 뛴다.
    let edge = (99.8..101.0).contains(&p.pos.x) || (104.8..106.0).contains(&p.pos.x);
    let cross = |goal: Vec3| (goal, if grounded { edge } else { p.vel.y > 0.0 }, false, shoot);
    if door {
        return cross(v(EXIT, 0.0, 0.0));
    }
    if w.solo() {
        return match (cog, lit(2)) {
            (false, _) => cross(v(108.5, 0.0, 3.5)),
            (true, false) => cross(v(117.0, 0.0, 1.5)),
            (true, true) => cross(v(122.5, 0.0, 3.6)),
        };
    }
    match (i, cog) {
        (0, true) => cross(v(122.5, 0.0, 3.6)),
        (0, false) => {
            let c = &w.level.crates[0];
            if c.held {
                let plate = w.level.switches[0].pos;
                let ahead = (plate - p.pos).with_y(0.0).normalize_or_zero();
                let ready = p.facing.dot(ahead) > 0.95 && p.pos.x < 100.0;
                (p.pos + ahead * 1.5, false, press && ready, false)
            } else if c.pos.distance(c.home) < 0.5 {
                (c.pos, false, press && c.pos.distance(p.pos) < 1.8, false)
            } else {
                cross(v(109.0, 0.0, 3.0))
            }
        }
        (_, false) => fly(0, w.level.switches[1].pos),
        (_, true) if p.pos.x > 113.0 => fly(1, w.level.switches[2].pos),
        (_, true) => cross(v(114.0, 0.0, 0.0)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boss::{HazardKind, tests::arena};
    use crate::rpg::{GUST, TIDE};

    const IDLE: [Input; 2] = [Input { stick: Vec2::ZERO, jump: false, roll: false, attack: false, special: false, dash: false, swap: false, menu: false }; 2];

    fn boss(w: &mut World) -> &mut Boss {
        w.level.floor_mut().boss.as_mut().unwrap()
    }

    fn put(w: &mut World, i: usize, at: Vec3, facing: Vec3) {
        let p = w.players[i].as_mut().unwrap();
        (p.pos, p.vel, p.facing) = (at, Vec3::ZERO, facing);
    }

    fn all(w: &World, kind: PropKind) -> Vec<Prop> {
        w.level.floor.as_ref().unwrap().props.iter().filter(|p| p.kind == kind).cloned().collect()
    }

    /// `phase`단계의 보스가 `act`를 막 시작한 세상. 사람은 서쪽 구석에 있다.
    fn stage(phase: u32, act: u32, who: &[usize]) -> World {
        let mut w = arena(Place::Clock, 0, who);
        who.iter().for_each(|&i| put(&mut w, i, Vec3::new(158.5, 0.5, 5.5), Vec3::X));
        w.step(IDLE);
        let b = boss(&mut w);
        (b.phase, b.shield, b.pos) = (phase, 0, Vec3::new(176.0, SIT, 0.0));
        b.hp = (1.0 - phase as f32 * 0.1) * b.max - 1.0;
        b.act(act);
        (b.level, b.beat) = (1, 1);
        w
    }

    #[test]
    fn it_grows_harder_along_the_curve() {
        crate::boss::tests::follows_the_curve(&PHASES, weight, 10);
    }

    /// 단계마다 맨 앞의 새 동작은 꼭 만나고, 둘째도 거의 만난다. 폭탄을 잘 되받으면 그 전에 끝나기도 한다. 자동 입력도 갑옷을 부수고 벽으로 꾀어낸다.
    #[test]
    fn every_phase_shows_its_first_two_beats() {
        let (mut lured, mut short) = (0, 0);
        for who in [&[0][..], &[1], &[0, 1]] {
            let mut w = arena(Place::Clock, 0, who);
            let (mut seen, mut ticks, mut hits, mut broken, mut crashed) = (vec![vec![]; 10], [0; 10], [0; 10], 0, 0);
            let mut held = [false; 10];
            while boss(&mut w).hp > 0.0 {
                let b = boss(&mut w).clone();
                let phase = b.phase as usize;
                ticks[phase] += 1;
                seen[phase].push(b.act);
                seen[phase].extend(b.over.iter().map(|l| l.act));
                held[phase] |= b.chain.is_some();
                let hp = w.heroes.each_ref().map(|h| h.hp);
                w.step([w.bot(0), w.bot(1)]);
                hits[phase] += (0..2).filter(|&i| w.heroes[i].hp < hp[i] - 5.0).count();
                broken += u32::from(boss(&mut w).dazed == BROKEN);
                crashed += u32::from(b.act == act::CHARGE && boss(&mut w).dazed == CRASH);
                let floor = w.level.floor.as_ref().unwrap();
                assert!(hint(floor.boss.as_ref().unwrap(), &floor.props).is_none_or(|h| h.chars().count() <= 22));
                assert!(w.tick < 60 * 400);
            }
            println!("{who:?} 단계마다 {:?}초, 맞음 {hits:?}, 부순 갑옷 {broken}, 벽에 박은 {crashed}", ticks.map(|t| t / 60));
            for (n, beats) in PHASES.iter().enumerate() {
                // 사슬에 묶인 동안은 뛰고 달리는 것을 건너뛰고, 서 있는 발판을 또 세우지 않는다.
                let skipped = |act: &u32| held[n] && matches!(*act, act::HOP | act::CHARGE | act::CLAD);
                let missed = |beat: Beat| beat.iter().any(|(act, _)| !seen[n].contains(act) && !skipped(act));
                assert!(!missed(beats[0]), "{who:?} {n}");
                short += u32::from(missed(beats[1]));
            }
            assert!(broken > 0, "{who:?}");
            lured += crashed;
        }
        assert!(lured > 0 && short <= 3, "{lured} {short}");
    }

    /// 폭탄은 네 쪽으로 짧은 물결을 보내고, 대각선에 서 있으면 다치지 않는다.
    #[test]
    fn bombs_burst_into_a_cross_with_safe_corners() {
        let mut w = stage(2, act::BOMBS, &[0]);
        let mut most = 0;
        for _ in 0..200 {
            most = most.max(all(&w, PropKind::Bomb).len());
            w.step(IDLE);
        }
        assert_eq!(most, 3);
        for (aside, hurt) in [(Vec3::new(3.0, 0.0, 0.0), true), (Vec3::new(2.2, 0.0, 2.2), false), (Vec3::new(6.0, 0.0, 0.0), false)] {
            let mut w = stage(2, act::DIZZY, &[0]);
            let at = Vec3::new(166.0, BOMB, 0.0);
            let floor = w.level.floor_mut();
            let mut a = Arena { prey: vec![], hazards: &mut floor.hazards, props: &mut floor.props, solo: true, push: Vec3::ZERO, west: 156.0, east: 182.0 };
            a.prop(PropKind::Bomb, at, BOMB, BOMB_HP, 30);
            put(&mut w, 0, at + aside, Vec3::X);
            let (hp, mut waves) = (w.heroes[0].hp, 0);
            for _ in 0..90 {
                w.step(IDLE);
                waves += w.level.floor_mut().hazards.iter().filter(|h| h.kind == HazardKind::Wave && h.ticks == 1).count();
            }
            assert_eq!((waves, w.heroes[0].hp < hp - 5.0), (4, hurt), "{aside}");
        }
    }

    /// 무대 한가운데에서는 벽에 닿지 않고, 벽 쪽으로 꾀어내면 부딪쳐 비틀거린다. 알린 뒤에 옆으로 걸으면 피한다.
    #[test]
    fn a_lured_charge_ends_in_the_wall() {
        for (x, crash) in [(169.0, false), (165.0, true)] {
            for level in 1..=3 {
                for near in [2.9, 5.0] {
                    let mut w = stage(0, act::CHARGE, &[0]);
                    let b = boss(&mut w);
                    (b.pos.x, b.level) = (x, level);
                    let at = Vec3::new(x - near, 0.5, 1.0);
                    let (hp, mut dazed) = (w.heroes[0].hp, false);
                    for _ in 0..stride(level) - 1 {
                        let ready = charge(boss(&mut w)).0;
                        if ready == 0.0 {
                            put(&mut w, 0, at, Vec3::X);
                        }
                        let stick = if ready > 0.0 { walk(&w, 0, at.with_z(-3.0)) } else { Vec2::ZERO };
                        w.step([Input { stick, ..Default::default() }, Input::default()]);
                        dazed |= boss(&mut w).dazed > 0;
                    }
                    assert_eq!((dazed, w.heroes[0].hp > hp - 5.0), (crash, true), "{x} {level} {near}");
                }
            }
        }
    }

    /// 혀와 물결과 시곗바늘은 어느 세기든, 어디에 서 있든 제자리에서 한 번씩만 뛰어도 피한다.
    #[test]
    fn sweeps_can_be_jumped_on_the_spot() {
        for (act, level) in [act::TONGUE, act::PENDULUM, act::CHIME].into_iter().flat_map(|a| (1..=3).map(move |l| (a, l))) {
            let mut hits = vec![];
            for at in (0..11).map(|n| Vec3::new(158.5 + n as f32 * 2.1, 0.5, [1.0, 3.0, -3.0, 4.5][n % 4])) {
                if act == act::CHIME && at.with_y(0.0).distance(Vec3::X * 169.0) < 4.0 {
                    // 바늘의 뿌리 가까이는 느려서 제자리에서 넘지 못한다. 걸어 나온다.
                    continue;
                }
                let mut w = stage(8, act, &[0]);
                let b = boss(&mut w);
                (b.level, b.pos) = (level, Vec3::new(169.0, SIT, 0.0));
                put(&mut w, 0, at, Vec3::X);
                let mut lost = vec![];
                for t in 0..460 {
                    let grounded = w.players[0].as_ref().unwrap().ground.is_some();
                    let up = w.players[0].as_ref().unwrap().vel.y > 0.0;
                    // 닿기 직전에 뛴다. 다음 것이 내려올 때 겹치겠으면 일찍 뛰어 한 번 더 뛸 틈을 번다.
                    let due: Vec<f32> = w.level.floor_mut().hazards.iter().filter(|h| h.ticks + 40 >= h.wait).filter_map(|h| h.soon(at)).collect();
                    let next = due.iter().any(|t| due.iter().any(|s| (0.62..0.74).contains(s) && (0.5..1.0).contains(&(t - s))));
                    let jump = !grounded && up || next || due.iter().any(|s| *s < 0.24);
                    let old = w.heroes[0].hp;
                    w.step([Input { jump, ..Default::default() }, Input::default()]);
                    if w.heroes[0].hp < old - 5.0 {
                        lost.push(t);
                    }
                    let b = boss(&mut w);
                    if b.act == act::SIT {
                        (b.act, b.ticks) = (act::DIZZY, 1);
                    }
                }
                if !lost.is_empty() {
                    hits.push((at, lost));
                }
            }
            assert!(hits.is_empty(), "{act} {level} {hits:?}");
        }
    }

    /// 물결은 오기 전에 반 초 넘게 알린다.
    #[test]
    fn every_wave_is_told_half_a_second_ahead() {
        for level in 1..=3 {
            let (count, gap, _) = tier(SWINGS, level);
            for n in 0..count {
                let at = TICK + n * gap;
                let side = if n % 2 == 0 { -1.0 } else { 1.0 };
                assert!((at - 30..at).all(|t| swing(level, t).is_some_and(|s| s.0 == side)), "{level} {n}");
            }
        }
    }

    /// 체력이 단계의 문턱 바로 위일 때 입은 갑옷도 부서진다.
    #[test]
    fn armor_breaks_across_a_phase_edge() {
        let mut w = stage(4, act::CLAD, &[0]);
        let b = boss(&mut w);
        b.hp = b.max * 0.5 + 141.0;
        (0..40).for_each(|_| w.step(IDLE));
        for _ in 0..300 {
            let at = boss(&mut w).pos;
            w.strike_boss(10.0, None, at);
            w.step(IDLE);
            if boss(&mut w).dazed > 0 {
                break;
            }
        }
        assert!(boss(&mut w).dazed > 200 && !boss(&mut w).guard && all(&w, PropKind::Plate).is_empty());
    }

    /// 비틀거리면 혀는 멎고, 떨어지던 폭탄은 내려앉아 알린 대로 터진다.
    #[test]
    fn a_dazed_toad_stops_its_tongue_but_not_its_bombs() {
        let mut w = stage(9, act::TONGUE, &[0]);
        (0..LICK + 5).for_each(|_| w.step(IDLE));
        assert!(w.level.floor_mut().hazards.iter().any(|h| h.kind == HazardKind::Beam));
        let floor = w.level.floor_mut();
        let mut a = Arena { prey: vec![], hazards: &mut floor.hazards, props: &mut floor.props, solo: true, push: Vec3::ZERO, west: 156.0, east: 182.0 };
        a.rock(Vec3::X * 170.0, BOMB_SEED, 0);
        boss(&mut w).daze(400);
        w.step(IDLE);
        assert!(w.level.floor_mut().hazards.iter().all(|h| h.kind != HazardKind::Beam));
        (0..60).for_each(|_| w.step(IDLE));
        assert_eq!(all(&w, PropKind::Bomb).len(), 1);
        let burst = (0..FUSE).any(|_| {
            w.step(IDLE);
            w.level.floor_mut().hazards.iter().any(|h| h.kind == HazardKind::Wave)
        });
        assert!(burst && boss(&mut w).dazed > 0);
    }

    /// 시곗바늘이 도는 동안 두꺼비는 가만히 앉아 있지 않고 거듭 뱉는다.
    #[test]
    fn the_toad_keeps_spitting_under_the_hands() {
        let mut w = stage(7, act::SIT, &[0]);
        let b = boss(&mut w);
        (b.beat, b.ticks) = (2, 100);
        let mut spat = 0;
        for _ in 0..350 {
            w.step(IDLE);
            let b = boss(&mut w);
            assert!(b.act == act::SPIT && !b.over.is_empty());
            spat += u32::from(b.ticks == act::GULP);
        }
        assert!(spat >= 3, "{spat}");
    }

    /// 1P의 내려찍기, 누구나 쓰는 갈고리와 방울이 폭탄을 되돌려 보낸다.
    #[test]
    fn bombs_fly_back_at_the_toad() {
        for (who, how) in [(0, "내려찍기"), (0, "갈고리"), (1, "갈고리"), (0, "방울"), (1, "방울")] {
            let mut w = stage(6, act::DIZZY, &[who]);
            let bomb = Vec3::new(168.0, 0.7, 0.0);
            let floor = w.level.floor_mut();
            let mut a = Arena { prey: vec![], hazards: &mut floor.hazards, props: &mut floor.props, solo: true, push: Vec3::ZERO, west: 156.0, east: 182.0 };
            a.prop(PropKind::Bomb, bomb, 0.7, 40.0, FUSE);
            let near = if how == "내려찍기" { Vec3::new(166.0, 3.0, 0.0) } else { Vec3::new(162.0, 0.5, 0.0) };
            put(&mut w, who, near, Vec3::X);
            let hp = boss(&mut w).hp;
            for t in 0..130 {
                let mut input = IDLE;
                input[who] = Input { attack: how == "방울", special: how != "방울" && t == 1, ..Default::default() };
                w.step(input);
                if all(&w, PropKind::Bomb).is_empty() {
                    break;
                }
            }
            let b = boss(&mut w);
            assert!(b.hp <= hp - BLAST && b.dazed > 0, "{who} {how} {hp} {b:?}");
        }
    }

    /// 혼자면 발판에서 내려와도 한참 묶여 있고, 둘이면 밟은 사람이 떠나자마자 풀린다.
    #[test]
    fn a_plate_holds_the_toad_longer_for_one_person() {
        for (who, least, most) in [(&[0][..], 400, 425), (&[1], 400, 425), (&[0, 1], 30, 50)] {
            let mut w = stage(3, act::CLAD, who);
            (0..40).for_each(|_| w.step(IDLE));
            assert!(boss(&mut w).guard && all(&w, PropKind::Plate).len() == 2);
            let plate = all(&w, PropKind::Plate)[0].pos;
            put(&mut w, who[0], plate + Vec3::Y * 0.5, Vec3::X);
            (0..3).for_each(|_| w.step(IDLE));
            assert!(!boss(&mut w).guard && boss(&mut w).chain.is_some());
            put(&mut w, who[0], Vec3::new(158.5, 0.5, 5.5), Vec3::X);
            let (at, mut held) = (boss(&mut w).pos, 0);
            while boss(&mut w).chain.is_some() {
                held += 1;
                w.step(IDLE);
                assert_eq!(boss(&mut w).pos, at, "묶이면 뛰지 못한다");
            }
            assert!((least..most).contains(&held) && boss(&mut w).guard, "{who:?} {held}");
        }
    }

    /// 묶인 동안 때리면 빨리, 때리지 않아도 언젠가는 갑옷이 부서지고 발판이 사라진다.
    #[test]
    fn the_armor_breaks_while_it_is_held() {
        for hit in [true, false] {
            let mut w = stage(3, act::CLAD, &[0]);
            (0..40).for_each(|_| w.step(IDLE));
            let plate = all(&w, PropKind::Plate)[0].pos;
            for t in 1..=700 {
                put(&mut w, 0, plate + Vec3::Y * 0.5, Vec3::X);
                w.step(IDLE);
                if hit && t % 15 == 0 {
                    let at = boss(&mut w).pos;
                    w.strike_boss(10.0, None, at);
                }
                if boss(&mut w).dazed > 0 {
                    assert!(if hit { t < 200 } else { t > 400 }, "{t}");
                    break;
                }
            }
            let b = boss(&mut w);
            assert!(b.dazed > 200 && !b.guard && b.chain.is_none());
            assert!(all(&w, PropKind::Plate).is_empty());
        }
    }

    /// 톱니는 돌기 시작한 뒤에 구르고, 뛰어넘거나 길 사이에 서면 다치지 않고, 부술 수 있다.
    #[test]
    fn gears_can_be_jumped_sidestepped_and_broken() {
        for (z, jump, hurt) in [(0.0, false, true), (0.0, true, false), (2.2, false, false)] {
            let mut w = gear(0, Vec3::new(168.0, 0.5, z));
            let hp = w.heroes[0].hp;
            for _ in 0..240 {
                let near = all(&w, PropKind::Gear).iter().any(|g| (g.pos.x - 168.0).abs() < 4.0);
                let up = w.players[0].as_ref().unwrap().vel.y > 0.0;
                let b = boss(&mut w);
                (b.act, b.ticks) = (act::DIZZY, 1);
                w.step([Input { jump: jump && (near || up), ..Default::default() }, Input::default()]);
            }
            assert_eq!(w.heroes[0].hp < hp - 5.0, hurt, "{z} {jump}");
            assert!(all(&w, PropKind::Gear).is_empty());
        }
        for who in [0, 1] {
            let mut w = gear(who, Vec3::new(168.0, 0.5, 0.0));
            put(&mut w, who, Vec3::new(168.0, 0.5, 0.0), Vec3::NEG_X);
            let hp = w.heroes[who].hp;
            for _ in 0..110 {
                let mut input = IDLE;
                input[who].attack = true;
                w.step(input);
            }
            assert!(all(&w, PropKind::Gear).is_empty() && w.heroes[who].hp > hp - 5.0, "{who}");
        }
        let mut w = gear(0, Vec3::new(160.0, 3.0, 2.2));
        w.step(IDLE);
        w.step([Input { special: true, ..Default::default() }, Input::default()]);
        (0..20).for_each(|_| w.step(IDLE));
        assert!(all(&w, PropKind::Gear).is_empty());
    }

    /// 가운데 길의 서쪽 끝에 톱니 하나를 놓는다.
    fn gear(who: usize, at: Vec3) -> World {
        let mut w = stage(6, act::DIZZY, &[who]);
        let floor = w.level.floor_mut();
        let mut a = Arena { prey: vec![], hazards: &mut floor.hazards, props: &mut floor.props, solo: true, push: Vec3::ZERO, west: 156.0, east: 182.0 };
        a.prop(PropKind::Gear, Vec3::new(157.3, 0.8, 0.0), 0.8, 50.0, 900);
        put(&mut w, who, at, Vec3::X);
        w
    }

    /// 거듭 뛰는 두꺼비의 고리들은 어디에 서 있어도 한 번씩 뛰어 피한다.
    #[test]
    fn rings_leave_time_for_every_jump() {
        for (far, level) in [3.0, 6.0, 9.0, 13.0].into_iter().flat_map(|far| [(far, 2), (far, 3)]) {
            let mut w = stage(5, act::HOP, &[0]);
            let b = boss(&mut w);
            (b.ticks, b.pos, b.level) = (act::LAND - 1, Vec3::new(172.0, SIT, 0.0), level);
            b.facing = Vec3::ZERO;
            put(&mut w, 0, Vec3::new(172.0 - far, 0.5, 0.0), Vec3::X);
            let (hp, mut rings) = (w.heroes[0].hp, 0);
            for _ in 0..300 {
                let p = w.players[0].as_ref().unwrap();
                let near = w.level.floor.as_ref().unwrap().hazards.iter().any(|h| h.kind == HazardKind::Ring && (0.0..2.6).contains(&(p.pos.distance(h.pos.with_y(p.pos.y)) - h.size)));
                let up = p.ground.is_none() && p.vel.y > 0.0;
                w.step([Input { jump: near || up, ..Default::default() }, Input::default()]);
                rings += w.level.floor_mut().hazards.iter().filter(|h| h.kind == HazardKind::Ring && h.ticks == 1).count();
                let b = boss(&mut w);
                if b.act != act::HOP {
                    (b.act, b.ticks) = (act::DIZZY, 1);
                }
            }
            assert!(rings == level as usize && w.heroes[0].hp > hp - 5.0, "{far} {level} {rings}");
        }
    }

    /// 구슬을 지나쳐도 보스를 이기면 배우고, 배웠다고 알린다.
    #[test]
    fn beating_the_boss_teaches_what_was_skipped() {
        let mut w = clock(1);
        assert!(!w.can(Skill::Hook) && !w.can(Skill::Pound));
        w.clear(Place::Clock, Vec3::ZERO);
        let learned = w.notices.iter().filter(|n| matches!(n.event, crate::rpg::Event::Learned(_))).count();
        assert!(w.can(Skill::Hook) && w.can(Skill::Pound) && learned == 2);
    }

    fn clock(players: usize) -> World {
        let mut w = World::new(level());
        (0..players).for_each(|i| w.join(i));
        w
    }

    fn finish(w: &mut World, limit: u32) {
        let end = w.tick + limit;
        while w.finished.is_none() && w.tick < end {
            w.step([w.bot(0), w.bot(1)]);
        }
    }

    #[test]
    fn clock_can_be_finished_alone_and_together() {
        for players in [1, 2] {
            let mut w = clock(players);
            w.story = true;
            let mut room = 0;
            while w.finished.is_none() && w.tick < 60 * 300 {
                w.step([w.bot(0), w.bot(1)]);
                let floor = w.level.floor.as_ref().unwrap();
                let now = w.players.iter().flatten().map(|p| floor.room(p.pos)).min().unwrap();
                if now > room {
                    room = now;
                    println!("{players}인 {room}번 방 {:.1}초, 추락 {}, 체력 {:.0} {:.0}", w.tick as f32 / 60.0, w.falls, w.heroes[0].hp, w.heroes[1].hp);
                }
            }
            let at: Vec<_> = w.players.iter().flatten().map(|p| p.pos).collect();
            assert!(w.finished.is_some(), "{players}인: {at:?}");
            assert!(w.faints < 4, "{}", w.faints);
            assert!(w.party.cleared.contains(&Place::Clock));
            println!("{players}인 {:.1}초, 추락 {}, 기절 {}", w.finished.unwrap() as f32 / 60.0, w.falls, w.faints);
        }
    }

    /// 어느 순간에 끊어도 이어서 끝낼 수 있어야 한다.
    #[test]
    fn no_save_leaves_you_stuck() {
        let mut stuck = vec![];
        for players in [1, 2] {
            let mut w = clock(players);
            for step in 0.. {
                if w.finished.is_some() {
                    break;
                }
                if step % 60 == 0 {
                    let mut again = World::new(level());
                    assert!(again.restore(&w.save()));
                    (0..players).for_each(|i| again.join(i));
                    finish(&mut again, 60 * 300);
                    if again.finished.is_none() {
                        let at: Vec<_> = again.players.iter().flatten().map(|p| p.pos).collect();
                        stuck.push(format!("{players}인 {step}틱 {at:?}"));
                    }
                }
                w.step([w.bot(0), w.bot(1)]);
            }
        }
        assert!(stuck.is_empty(), "{stuck:#?}");
    }

    /// 맨손으로는 못 가고, 맞는 대롱으로 봉인을 풀면 숨은 동전을 줍는다.
    #[test]
    fn seals_hide_reachable_coins() {
        let up = |t: u32, first: u32| t >= first && t != first + 27;
        for (weapon, start, coin) in [(TIDE, Vec3::new(40.0, 3.0, -2.3), Vec3::new(42.9, 8.8, -5.5)), (GUST, Vec3::new(59.0, 0.5, 0.0), Vec3::new(59.3, 0.7, -5.8))] {
            for owned in [false, true] {
                let mut w = clock(1);
                w.level.enemies.clear();
                w.level.floor_mut().blades.clear();
                if owned {
                    w.party.own(weapon);
                    w.heroes[0].weapon = weapon;
                }
                let root = weapon == TIDE;
                // 씨앗은 멀리서 뛰며 맞힌다.
                let p = w.players[0].as_mut().unwrap();
                (p.pos, p.facing) = (start, if root { Vec3::X } else { Vec3::NEG_Z });
                w.step([Input { attack: true, ..Default::default() }, Input::default()]);
                (0..40).for_each(|_| w.step([Input::default(); 2]));
                // 씨앗 발판은 남쪽에서, 구름 방은 바로 앞에서 북쪽으로 간다.
                let legs: &[(Vec3, Vec3)] = if root {
                    &[(Vec3::new(43.9, 0.5, 1.6), Vec3::new(43.9, 0.0, -2.3)), (Vec3::new(43.9, 4.1, -2.3), Vec3::new(42.9, 0.0, -5.5))]
                } else {
                    &[(Vec3::new(59.3, 0.5, 0.0), Vec3::new(59.3, 0.0, -5.8))]
                };
                for &(from, to) in legs {
                    let p = w.players[0].as_mut().unwrap();
                    // 앞 구간을 해냈을 때만 이어 간다.
                    if from.y > 1.0 && p.pos.distance(from) > 1.5 {
                        break;
                    }
                    (p.pos, p.vel) = (from, Vec3::ZERO);
                    w.step([Input::default(); 2]);
                    for t in 0..110 {
                        let stick = if !root || t > if from.y > 1.0 { 28 } else { 20 } { walk(&w, 0, to) } else { Vec2::ZERO };
                        w.step([Input { stick, jump: root && up(t, 1), ..Default::default() }, Input::default()]);
                    }
                }
                let left = w.level.floor.as_ref().unwrap().coins.iter().any(|c| c.distance(coin) < 0.1);
                assert_eq!(left, !owned, "{weapon} {:?}", w.players[0].as_ref().unwrap().pos);
            }
        }
    }

    #[test]
    fn partners_open_the_cog_and_never_get_separated() {
        let mut w = clock(2);
        let put = |w: &mut World, i: usize, at: Vec3| w.players[i].as_mut().unwrap().pos = at;
        // 2P가 내려온 문을 다 열기 전에 떠나면 다시 막히지만, 동쪽에서는 디딤돌로 넘어올 수 있다.
        put(&mut w, 0, Vec3::new(114.0, 5.1, -5.2));
        put(&mut w, 1, Vec3::new(99.0, 0.5, 0.0));
        for t in 0..90 {
            let jump = t > 2 && t != 32;
            w.step([Input { stick: if t > 25 { -Vec2::X } else { Vec2::ZERO }, jump, ..Default::default() }, Input::default()]);
        }
        assert!(w.players[0].as_ref().unwrap().pos.x < 111.5, "{}", w.players[0].as_ref().unwrap().pos);
        assert_eq!(w.level.gates[0].t, 0.0);
        put(&mut w, 1, Vec3::new(106.0, BALCONY + 0.5, -5.3));
        (0..240).for_each(|_| w.step([Input::default(); 2]));
        assert_eq!(w.level.gates[0].t, 1.0);
    }
}
