//! 꼭대기 "성의 심장".
//!
//! 먹구름 문 | 유리구슬 회랑 | 태엽 다리 | 두 탑 | 세 원소의 자물쇠 | 폭풍 | 원소 도둑의 무대

use glam::{Quat, Vec2, Vec3};

use crate::boss::{Arena, Boss, Prop, PropKind, Touch};
use crate::castle::{Blade, DEPTH, DOOR_HEIGHT, Floor, Place, WALL_HEIGHT, Wind, sees_enemy, walk};
use crate::level::{Block, EnemyKind, Gate, Hook, Level, Look, Switch, SwitchKind};
use crate::rpg::{BOULDER, Element, FLAME, GUST, TIDE};
use crate::story::Speaker::{self, Keeper, One, Princess, Shadow, Two};
use crate::story::{Line, cry, say, shout, smile};
use crate::{Input, RADIUS, World, clock, crystal, garden};

const THIEF: Speaker = Speaker::Boss(Place::Heart);

pub(crate) const ENTER: &[Line] = &[
    say(One, "유리구슬마다 원소 조각이 갇혀 있어. 되찾은 게 전부가 아니었구나."),
    shout(Princess, "저 여기 있어요! 성이 많이 내려앉았어요. 발밑을 조심해서 올라와요!"),
    shout(Keeper, "아래층의 모리일세! 먹구름은 바람, 쇠문은 불, 씨앗은 물의 대롱이네. 바꿔 가며 불게!"),
    cry(Shadow, "...정말 왔네. 돌아가. 혼자 있고 싶어."),
    say(Two, "밤마다 운다면서. 정말 혼자 있고 싶은 거 맞아?"),
    say(One, "어디까지 왔는지 다 알고 있었잖아."),
    say(Shadow, "...시끄러워서 들린 거야."),
];

pub(crate) const BOSS: &[Line] = &[
    shout(THIEF, "거기 서! 공주님을 데려가려는 거잖아."),
    say(One, "맞아. 데리러 왔어."),
    cry(THIEF, "그럼 나는?"),
    say(Two, "...그래서 가둔 거야?"),
    say(One, "가둬 두면 노래도 못 들어. 성까지 떨어지고 있다고."),
    shout(THIEF, "알아! 아는데, 보내 주면 다시는 안 올 거잖아!"),
    shout(One, "온다. 도둑이 모습을 바꾸면 대롱도 바꾸자."),
];

pub(crate) const WON: &[Line] = &[
    cry(THIEF, "보지 마. 두건... 두건 돌려줘."),
    say(One, "구름이었구나. 이렇게 조그만."),
    cry(THIEF, "밤마다 창밖에서 노래를 들었어. 노래가 끝나면 불이 꺼지고, 또 나 혼자였어."),
    cry(THIEF, "원소도 공주님도 곁에 두면 괜찮을 줄 알았는데. 그날부터 노래를 안 하더라."),
    say(Two, "그런데도 돌려준다는 말은 못 했고."),
    cry(Princess, "창문을 두드리지 그랬어."),
    cry(THIEF, "...열어 줄 줄 몰랐어."),
    smile(One, "그럼 이번에는 네가 열어 드려. 저 빛나는 문까지 같이 가자."),
];

pub(crate) const ENDING: &[Line] = &[
    cry(THIEF, "열었어. ...미안해, 공주님. 전부 다."),
    say(Princess, "무서웠어. 화도 났고."),
    cry(THIEF, "응..."),
    smile(Princess, "그래도 사과는 받을게. 창밖에 누가 있는 건 알았는데, 나도 말을 안 걸었거든."),
    smile(One, "온실에서 물소리가 나요. ...잠깐, 바닥이 올라가고 있어요."),
    smile(Two, "진짜네. 구름이 벌써 발밑이야!"),
    smile(Keeper, "내 모자! ...됐네, 가라지. 이렇게 높은 데서 잃어버리는 건 나쁘지 않군."),
    cry(THIEF, "그럼... 나는 이제 갈게."),
    say(Princess, "어디로?"),
    cry(THIEF, "...창밖?"),
    smile(Princess, "오늘은 안에서 들어. 내 옆자리를 비워 뒀어."),
    smile(One, "노래 끝나면 성 구경시켜 줘. 여기는 네가 제일 잘 알잖아."),
    smile(Two, "길 잃어버리면 네 탓이다."),
    smile(Keeper, "놀다가 배고프면 가게로 오게. 수박을 잘라 두지. 오늘은 외상도 받겠네."),
    smile(THIEF, "...응. 갈게. 꼭 갈게."),
    smile(Princess, "그럼 시작할게요. 첫 곡은 오늘 처음 자리에 앉은 손님을 위해서."),
];

const EDGES: [f32; 8] = [-6.0, 18.0, 47.0, 73.0, 100.0, 128.0, 157.0, 184.0];
const PITS: [[f32; 2]; 3] = [[23.5, 41.0], [61.0, 68.0], [131.5, 153.5]];
/// 숨은 다락, 태엽 다리의 탑, 두 탑, 씨앗 선반의 높이. 모두 2단 점프로는 닿지 않는다.
const LOFT: f32 = 8.0;
const DAM: f32 = 7.5;
const LOW_TOWER: f32 = 7.0;
const HIGH_TOWER: f32 = 12.0;
const SHELF: f32 = 7.5;
/// 폭풍 한가운데 뜬 섬.
const ISLE: f32 = 2.0;

const RINGS: usize = 1;
const LIFT: usize = 3;
const TOWERS: usize = 4;
const SOUTH: usize = 0;
const NORTH: usize = 2;

pub(crate) fn level() -> Level {
    let mut l = Level::shell(Place::Heart, &EDGES, &PITS, 180.0);
    let v = Vec3::new;
    colonnade(&mut l);

    // 먹구름 문. 씨앗 둘을 키우면 숨은 다락에 오른다.
    l.seal(v(17.3, 0.0, -2.0), v(18.7, DOOR_HEIGHT, 2.0), Element::Wind);
    l.wall(v(9.6, LOFT - 0.6, -DEPTH), v(15.4, LOFT, -3.8), Look::Prop);
    seed(&mut l, v(4.8, 1.35, -4.8));
    seed(&mut l, v(7.6, 3.55, -4.8));

    // 유리구슬 회랑. 2P가 먼저 날아가 과녁을 맞히면 1P의 고리가 켜진다.
    l.wall(v(43.2, 0.0, -DEPTH), v(43.8, 5.0, -3.4), Look::Prop);
    let solo_pos = v(21.0, 4.0, -6.4);
    l.switches.push(Switch { kind: SwitchKind::Target, group: RINGS, pos: v(45.2, 2.2, -6.2), solo_pos, on_until: 0, hold: None, order: None });
    for x in [29.5, 37.0] {
        l.hooks.push(Hook { pos: v(x, 6.2, 0.0), group: Some(RINGS) });
    }

    // 태엽 다리. 승강기로 탑에 올라 톱니를 피하고 크게 뛰어내린다.
    l.wall(v(57.0, 0.0, -DEPTH), v(61.0, DAM, 3.0), Look::Prop);
    l.wall(v(57.0, -2.0, 3.0), v(61.0, 0.8, DEPTH), Look::Hedge);
    l.wall(v(57.0, 0.8, 3.0), v(61.0, 45.0, DEPTH), Look::Unseen);
    l.mover(v(54.8, 0.3, 0.6), v(54.8, 6.0, 0.6), Vec2::splat(3.2), 7.0, 0.0);
    l.mover(v(52.4, 0.3, -4.6), v(55.0, 6.0, -4.6), Vec2::splat(2.6), 7.0, 0.5);
    l.seal(v(72.3, 0.0, -2.0), v(73.7, DOOR_HEIGHT, 2.0), Element::Fire);
    // 쇠상자 속에 동전이 숨어 있다.
    l.seal(v(69.4, 0.0, -6.6), v(71.6, 2.2, -4.4), Element::Fire);

    // 두 탑. 1P는 새싹으로, 2P는 상자가 켠 바람으로 올라 함께 밟는다.
    l.wall(v(78.0, 0.0, -DEPTH), v(82.0, LOW_TOWER, -3.0), Look::Prop);
    l.wall(v(92.0, 0.0, -DEPTH), v(96.0, HIGH_TOWER, -3.0), Look::Prop);
    l.sprout(v(76.2, 0.4, -4.6), 5.0, Vec2::splat(2.4));
    l.switch(SwitchKind::Plate, LIFT, v(77.0, 0.0, 3.6));
    l.add_crate(LIFT, v(84.5, 0.6, 4.2));
    l.switch(SwitchKind::Plate, TOWERS, v(80.0, LOW_TOWER, -5.0));
    let solo_pos = v(96.5, 0.0, 3.4);
    l.switches.push(Switch { kind: SwitchKind::Plate, group: TOWERS, pos: v(94.0, HIGH_TOWER, -5.0), solo_pos, on_until: 0, hold: None, order: None });
    l.shut(100.0, TOWERS);

    // 세 원소의 자물쇠. 막 너머의 문을 서로 열어 준다.
    l.wall(v(104.0, 0.0, -0.1), v(120.0, WALL_HEIGHT, 0.1), Look::Barrier);
    l.wall(v(104.0, WALL_HEIGHT, -0.1), v(120.0, 45.0, 0.1), Look::Unseen);
    for x in [108.0, 118.0] {
        lane_doors(&mut l, x);
    }
    l.seal(v(107.4, 0.0, -5.0), v(108.6, DOOR_HEIGHT, -2.0), Element::Wind);
    lane_gate(&mut l, 108.0, 1.5, SOUTH);
    lane_gate(&mut l, 118.0, -5.0, NORTH);
    l.seal(v(117.4, 0.0, 1.5), v(118.6, DOOR_HEIGHT, 4.5), Element::Fire);
    l.wall(v(110.0, SHELF - 0.6, -DEPTH), v(116.6, SHELF, -4.4), Look::Prop);
    seed(&mut l, v(111.0, 1.35, -2.4));
    seed(&mut l, v(114.2, 3.55, -2.4));
    l.switch(SwitchKind::Plate, SOUTH, v(114.6, SHELF, -5.8));
    l.switch(SwitchKind::Plate, NORTH, v(113.5, 0.0, 3.6));

    // 폭풍. 고리로 날거나 발판을 타고 섬에 올라 수정을 깨고 나간다.
    l.wall(v(140.5, ISLE - 1.4, -3.5), v(148.5, ISLE, 3.5), Look::Floor);
    l.mover(v(133.6, 0.0, 3.6), v(138.4, 1.6, 3.6), Vec2::splat(3.2), 6.0, 0.0);
    l.hooks.push(Hook { pos: v(136.5, 6.6, 0.0), group: None });
    l.hooks.push(Hook { pos: v(152.0, 8.0, 0.0), group: None });
    l.blocks.push(Block {
        center: v(143.6, ISLE + 7.0, 0.0),
        half: v(DEPTH, 7.0, 0.4),
        rot: Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
        look: Look::Crystal,
    });

    for (kind, at) in [
        (EnemyKind::Chaser, v(12.0, 0.6, 1.5)),
        (EnemyKind::Chaser, v(45.0, 0.6, 2.5)),
        (EnemyKind::Spiky, v(70.8, 0.6, 1.0)),
        (EnemyKind::Chaser, v(87.0, 0.6, -3.5)),
        (EnemyKind::Spiky, v(97.8, 0.6, -0.5)),
        (EnemyKind::Chaser, v(114.5, 0.6, 3.8)),
        (EnemyKind::Spiky, v(123.0, 0.6, 0.0)),
        (EnemyKind::Spiky, v(141.8, ISLE + 0.6, 0.0)),
    ] {
        l.add_enemy(kind, at, Vec3::Z);
    }
    for (x, y, z, big) in [
        (8.0, 0.8, 4.5, false),
        (14.2, LOFT + 0.8, -5.6, true),
        (20.5, 0.8, 4.8, false),
        (48.8, 0.8, 5.0, false),
        (90.0, 0.8, 5.0, true),
        (103.5, 0.8, 5.0, false),
        (125.0, 0.8, 4.5, true),
        (156.0, 0.8, 5.0, true),
        (161.0, 0.8, 5.5, true),
        (181.0, 0.8, -5.5, true),
    ] {
        l.add_fruit(v(x, y, z), big);
    }
    let mut coins = vec![];
    // 첫 자리와 다음 동전까지의 걸음
    for (from, step, count) in [
        (v(5.5, 0.7, 0.8), v(1.7, 0.0, 0.0), 4),
        (v(10.6, LOFT + 0.7, -5.4), v(1.0, 0.0, 0.0), 3),
        (v(28.5, 5.0, -3.2), v(0.0, 1.6, 0.0), 2),
        (v(36.0, 5.0, 3.2), v(0.0, 1.6, 0.0), 2),
        (v(62.4, 10.4, 0.0), v(1.6, -0.9, 0.0), 4),
        (v(70.5, 0.7, -5.9), v(0.0, 0.0, 0.4), 4),
        (v(81.3, LOW_TOWER + 0.7, -6.2), v(0.0, 0.0, 1.2), 2),
        (v(92.8, HIGH_TOWER + 0.7, -6.2), v(1.2, 0.0, 0.0), 3),
        (v(111.0, SHELF + 0.7, -5.8), v(1.4, 0.0, 0.0), 2),
        (v(121.5, 0.7, 2.6), v(1.4, 0.0, 0.0), 3),
        (v(139.6, 6.4, 0.0), v(1.1, -0.5, 0.0), 2),
        (v(149.8, 3.6, 2.4), v(1.4, -0.8, 0.0), 3),
    ] {
        coins.extend((0..count).map(|i| from + step * i as f32));
    }
    let blade = |from, to, seconds: f32, phase, radius| Blade { from, to, period: (seconds * 60.0) as u32, phase, radius, lamp: None };
    let wind = |pos, radius, height, group| Wind { pos, radius, height, group, on: false };
    let floor = l.floor_mut();
    *floor = Floor {
        coins,
        winds: vec![
            wind(v(28.5, -4.0, -3.2), 2.2, 14.0, None),
            wind(v(36.0, -4.0, 3.2), 2.2, 14.0, None),
            wind(v(88.0, 0.0, 0.5), 2.0, 17.0, Some(LIFT)),
        ],
        blades: vec![
            blade(v(50.6, 0.9, -5.5), v(50.6, 0.9, 5.5), 4.0, 0.0, 0.9),
            blade(v(59.0, DAM + 0.9, -5.6), v(59.0, DAM + 0.9, 1.8), 3.4, 0.0, 0.8),
            blade(v(140.0, 5.5, 5.8), v(140.0, -1.0, 5.8), 3.0, 0.0, 0.9),
            blade(v(146.6, ISLE + 0.9, -4.5), v(146.6, ISLE + 0.9, 4.5), 3.4, 0.25, 0.9),
            blade(v(151.0, -3.0, -1.5), v(151.0, 6.0, -1.5), 3.6, 0.0, 1.2),
        ],
        camps: vec![
            v(0.4, 0.0, -3.4),
            v(20.0, 0.0, -3.4),
            v(42.0, 0.0, 4.4),
            v(48.6, 0.0, -3.4),
            v(69.4, 0.0, 4.4),
            v(74.6, 0.0, 0.8),
            v(101.8, 0.0, -3.4),
            v(124.6, 0.0, -3.4),
            v(154.4, 0.0, -3.4),
        ],
        boss: Some(Boss::new(Place::Heart, v(174.0, 1.9, 0.0), 1.5, 2800.0)),
        ..floor.clone()
    };
    l
}

/// 북쪽 벽을 헐고 들보만 남겨 폭풍이 보이게 한다. 떨어지지 않게 막는 것은 그대로다.
fn colonnade(l: &mut Level) {
    let v = Vec3::new;
    let (west, east) = (EDGES[0], EDGES[7]);
    // 맨 처음 놓인 벽이 북쪽 벽이다.
    if let Some(north) = l.blocks.iter_mut().find(|b| b.look == Look::Prop) {
        (north.center.y, north.half.y) = (-0.6, 1.4);
    }
    l.wall(v(west, 0.8, -DEPTH - 1.0), v(east, WALL_HEIGHT - 0.9, -DEPTH), Look::Unseen);
    l.wall(v(west, WALL_HEIGHT - 0.9, -DEPTH - 1.0), v(east, WALL_HEIGHT, -DEPTH), Look::Prop);
}

/// 윗면 가운데가 `top`인 발판으로 자랄 씨앗.
fn seed(l: &mut Level, top: Vec3) {
    l.seal(top - Vec3::new(1.2, 0.7, 1.2), top + Vec3::new(1.2, 0.0, 1.2), Element::Water);
}

/// 막으로 나뉜 두 길을 가로막는 벽. 남쪽은 카메라를 가리지 않게 낮다.
fn lane_doors(l: &mut Level, x: f32) {
    let v = Vec3::new;
    let (a, b) = (x - 0.4, x + 0.4);
    for (from, to) in [(-DEPTH, -5.0), (-2.0, 0.0)] {
        l.wall(v(a, 0.0, from), v(b, WALL_HEIGHT, to), Look::Prop);
    }
    l.wall(v(a, DOOR_HEIGHT, -5.0), v(b, WALL_HEIGHT, -2.0), Look::Prop);
    l.wall(v(a, WALL_HEIGHT, -DEPTH), v(b, 45.0, 0.0), Look::Unseen);
    for (from, to) in [(0.0, 1.5), (4.5, DEPTH)] {
        l.wall(v(a, 0.0, from), v(b, 0.8, to), Look::Hedge);
        l.wall(v(a, 0.8, from), v(b, 45.0, to), Look::Unseen);
    }
    l.wall(v(a, DOOR_HEIGHT, 1.5), v(b, 45.0, 4.5), Look::Unseen);
}

/// 한쪽 길의 문. 한 번 열리면 닫히지 않는다.
fn lane_gate(l: &mut Level, x: f32, z: f32, group: usize) {
    let v = Vec3::new;
    let block = l.wall(v(x - 0.3, 0.0, z), v(x + 0.3, DOOR_HEIGHT, z + 3.0), Look::Gate(group));
    let closed = l.blocks[block].center;
    let open = closed - Vec3::Y * (DOOR_HEIGHT + 0.2);
    l.gates.push(Gate { group, block, closed, open, t: 0.0, latch: true, from: x - 0.5, to: x + 0.5, lane: 0.0 });
}

/// 원소 도둑의 동작. 십의 자리가 단계이고 그림도 이 번호를 본다.
pub mod act {
    /// 단계가 시작될 때 모습을 바꾼다. 이때는 다치지 않는다.
    pub const CHANGE: u32 = 0;
    pub const DRIFT: u32 = 1;
    /// 3단계: 떠다니다가 눈물 셋을 흘리는 틱.
    pub const SNIFF: u32 = 34;
    /// 훔친 물건을 던진다. 떨어진 것은 되돌려줄 수 있다.
    pub const THROW: u32 = 6;
    /// 훔친 장치로 스스로를 지킨다.
    pub const GUARD: u32 = 7;
    /// 1단계: 망토를 휘둘러 바람 칼을 차례로 날린다.
    pub const SWEEP: u32 = 2;
    /// 1단계: 웅크렸다가 곧장 덮치기를 두 번 한다.
    pub const DIVE: u32 = 3;
    /// 한 번 덮치는 데 걸리는 틱과 그중 웅크리는 틱.
    pub const LUNGE: u32 = 80;
    pub const CROUCH: u32 = 38;
    /// 2단계: 무대 가운데서 맴돌며 나선으로 뿌린다.
    pub const SPIRAL: u32 = 12;
    /// 2단계: 내리찍어 고리를 잇달아 퍼뜨린다.
    pub const STOMP: u32 = 13;
    /// 2단계: 톱니를 굴린다. 사슬에 묶여서도 한다.
    pub const GEARS: u32 = 18;
    /// 3단계: 우박이 한쪽 끝에서 반대쪽까지 줄지어 떨어진다.
    pub const HAIL: u32 = 22;
    /// 3단계: 엉엉 울면서 사방으로 눈물을 튀긴다.
    pub const SOB: u32 = 23;
}

/// 단계마다 도는 동작. 네 번째는 3단계의 마무리다.
const TURNS: [&[u32]; 4] = [
    &[act::SWEEP, act::THROW, act::DIVE, act::GUARD],
    &[act::GUARD, act::GEARS, act::THROW, act::STOMP, act::SPIRAL],
    &[act::HAIL, act::GUARD, act::SOB],
    &[act::GUARD, act::THROW, act::SOB, act::HAIL],
];
/// 던지는 것의 크기. 크기에 따라 건초, 태엽 폭탄, 수정 기둥이 되고 나머지는 부서진다.
const THROWS: [&[f32]; 4] = [
    &[0.9, garden::LAST_SEED, 0.9, 0.9, garden::LAST_SEED],
    &[clock::BOMB_SEED, 0.9, clock::BOMB_SEED, 0.9, clock::BOMB_SEED, 0.9],
    &[0.9, crystal::SEED, 0.9, 0.9, crystal::SEED, 0.9],
    &[garden::LAST_SEED, 0.9, clock::BOMB_SEED, 0.9, 0.9, crystal::SEED],
];
/// 지키는 동안 더 떠오르는 높이. 장치 사이로 지나다닐 수 있게 비킨다.
const HIGH: f32 = 2.4;

/// 지금 몇 단계인지. 0부터 2까지다. 마무리도 3단계의 모습이다.
fn stage(b: &Boss) -> u32 {
    b.phase.min(2)
}

/// 단계마다 약점이 바뀐다.
pub(crate) fn weakness(b: &Boss) -> Element {
    [Element::Wind, Element::Fire, Element::Water][stage(b) as usize]
}

/// 비틀거리면 하던 공격을 그만두고 손이 닿는 높이로 내려앉는다.
pub(crate) fn slump(b: &mut Boss) {
    // 앞의 보스들보다 금방 정신을 차린다.
    b.dazed = b.dazed.min(170);
    b.pos.y = b.pos.y.min((b.pos.y - 0.1).max(b.home.y));
    if b.act % 10 != act::DRIFT {
        b.act(stage(b) * 10 + act::DRIFT);
    }
}

pub(crate) fn attack(b: &mut Boss, a: &mut Arena) {
    // 다른 층에서 훔친 물건은 그 층의 규칙대로 움직인다.
    a.land(PropKind::Bale, 2, 720);
    crystal::land(a);
    clock::machines(a);
    clock::armor(b, a);
    if b.dazed > 0 {
        return;
    }
    let high = a.props.iter().any(|p| p.kind.guards());
    if high {
        // 거울이 먼저 저절로 사라졌으면 남은 바람개비만 멈춰 있어도 풀린다.
        a.unlock(b, 240);
        if b.dazed > 0 {
            return;
        }
    }
    b.guard |= high;
    let stage = stage(b);
    let prey = a.nearest(b.pos);
    let rage = b.rage();
    let drift = stage * 10 + act::DRIFT;
    let middle = Vec3::new((a.west + a.east) / 2.0 + 1.0, b.home.y + if high { HIGH } else { 0.0 }, -0.5);
    if b.act == act::CHANGE && b.ticks == 1 {
        (b.act, b.shield) = (stage * 10 + act::CHANGE, 100);
    }
    let t = b.ticks;
    let turned = |turn: f32| Quat::from_rotation_y(turn) * Vec3::X;
    if b.act != act::DIVE {
        b.face(prey);
    }
    match b.act {
        act::SWEEP => {
            // 한쪽 끝에서 다른 쪽 끝으로 훑으므로 거슬러 건너면 피한다.
            if (35..77).contains(&t) && t.is_multiple_of(7) {
                let side = if b.round.is_multiple_of(4) { 1.0 } else { -1.0 };
                let turn = Quat::from_rotation_y(side * ((t - 35) as f32 / 7.0 - 2.5) * 0.26);
                a.orb(b.pos.with_y(1.0), turn * b.facing * 11.5, 0.5);
            }
            if t > 100 {
                b.act(drift);
            }
        }
        act::DIVE => {
            let since = t % act::LUNGE;
            if since < act::CROUCH {
                b.face(prey);
                b.pos.y = b.pos.y.max(b.home.y + since as f32 * 0.03);
            } else if since < 72 {
                b.pos += b.facing * 0.36;
                b.pos.y = (b.pos.y - 0.2).max(1.5);
                b.pos.x = b.pos.x.clamp(a.west + 3.0, a.east - 3.0);
                b.pos.z = b.pos.z.clamp(-5.0, 2.5);
            }
            if t > act::LUNGE * 2 {
                b.act(drift);
            }
        }
        act::SPIRAL => {
            b.pos = b.pos.move_towards(middle, 0.16);
            let every = if rage { 10 } else { 12 };
            if (45..165).contains(&t) && t.is_multiple_of(every) {
                for arm in 0..4 {
                    let dir = turned(t as f32 * 0.021 + (arm as f32 / 4.0) * std::f32::consts::TAU);
                    a.orb(b.pos.with_y(0.9), dir * 8.0, 0.45);
                }
            }
            if t > 190 {
                b.act(drift);
            }
        }
        act::STOMP => {
            // 솟았다가 찍기를 되풀이한다.
            let hop = t % 45;
            b.pos.y = if hop < 28 { b.home.y + hop as f32 * 0.09 } else { (b.pos.y - 0.4).max(1.6) };
            if hop == 36 {
                a.ring(b.pos.with_y(0.0), if rage { 9.5 } else { 8.0 });
            }
            // 사슬에 묶이면 뛰지 못한다.
            if t >= 135 || b.chain.is_some() {
                b.act(drift);
            }
        }
        act::HAIL => {
            b.pos = b.pos.move_towards(middle.with_y(middle.y.max(b.home.y + 1.2)), 0.12);
            if (20..180).contains(&t) && t.is_multiple_of(16) {
                // 줄마다 빈자리 하나를 남긴다.
                let row = (t - 32) / 16;
                let width = a.east - a.west - 6.0;
                let along = a.west + 3.0 + width * row as f32 / 9.0;
                let x = if b.round.is_multiple_of(4) { along } else { a.west + a.east - along };
                let gap = (row * 2 + b.round) % 4;
                for lane in (0..4).filter(|&lane| lane != gap) {
                    // 가운데 한 줄은 수정 기둥으로 남아 대시로 깰 수 있다.
                    let size = if row == 4 { crystal::SEED } else { 0.95 };
                    a.rock(Vec3::new(x, 0.0, lane as f32 * 3.4 - 5.1), size, 55);
                }
            }
            if t > 215 {
                b.act(drift);
            }
        }
        act::SOB => {
            // 마무리에서는 한 번 더 운다.
            let waves = b.phase + 1;
            if (40..40 + waves * 42).contains(&t) && (t - 40).is_multiple_of(42) {
                let half = if (t - 40) / 42 % 2 == 1 { 0.5 } else { 0.0 };
                for n in 0..12 {
                    let dir = turned((n as f32 + half) * std::f32::consts::TAU / 12.0);
                    a.orb(b.pos.with_y(0.9), dir * 7.5, 0.45);
                }
            }
            // 물결 사이로 사람마다 머리 위에 큰 눈물이 떨어진다.
            if t > 40 && t < 40 + waves * 42 && (t - 40) % 42 == 21 {
                for at in a.prey.clone() {
                    a.rock(at, 0.9, 50);
                }
            }
            if t == 60 + waves * 42 {
                a.ring(b.pos.with_y(0.0), 9.0);
            }
            if t > 95 + waves * 42 {
                b.act(drift);
            }
        }
        act::GEARS => {
            clock::gears(b, a, prey);
            if t > 130 {
                b.act(drift);
            }
        }
        _ if b.act % 10 == act::THROW => {
            let things = THROWS[b.phase as usize];
            // 사람마다 돌아가며 머리 위로 던진다.
            if t % 22 == 12 && (t as usize / 22) < things.len() {
                let n = t as usize / 22;
                let at = a.prey[n % a.prey.len()].clamp(Vec3::new(a.west + 1.5, 0.0, -5.5), Vec3::new(a.east - 1.5, 9.0, 5.5));
                a.rock(at, things[n], 55);
            }
            if t > 22 * things.len() as u32 + 75 {
                b.act(drift);
            }
        }
        _ if b.act % 10 == act::GUARD => {
            b.pos = b.pos.move_towards(middle, 0.12);
            let (west, east) = (a.west + 3.0, a.east - 3.0);
            if t == 45 {
                match b.phase {
                    0 => [west, east].into_iter().for_each(|x| garden::pinwheel(a, x)),
                    1 => clock::plates(b, a),
                    2 => [west, east].into_iter().for_each(|x| crystal::mirror(a, x)),
                    // 마무리는 서로 다른 장치 둘을 함께 멈춰야 한다.
                    _ => {
                        garden::pinwheel(a, west);
                        crystal::mirror(a, east);
                    }
                }
            }
            // 거울을 멈추러 가는 사람을 하나씩 붙든다. 이때는 다른 공격을 하지 않는다.
            let buds = if b.phase == 2 { a.prey.len() as u32 } else { 0 };
            if t % 60 == 20 && (1..=buds).contains(&(t / 60)) {
                crystal::bud(a, t / 60 - 1);
            }
            if t > 75 + buds * 60 {
                b.act(drift);
            }
        }
        _ if b.act % 10 == act::CHANGE => {
            b.pos = b.pos.move_towards(middle, 0.1);
            if t > 95 {
                b.act(drift);
                // 단계의 첫 동작부터 차례로 보인다.
                b.round = 1;
            }
        }
        _ => {
            // 네 귀퉁이를 돌아 무대를 넓게 쓴다.
            let corner = b.round / 2 % 4;
            let (x, z) = [(6.0, -4.0), (-5.0, 0.5), (5.0, 0.0), (-6.0, -3.5)][corner as usize];
            let bob = (t as f32 * 0.08).sin() * 0.25;
            // 사슬은 도둑을 무대 가운데로 끌어당긴다.
            let goal = if high || b.chain.is_some() { middle } else { middle + Vec3::new(x, bob, z + 0.5) };
            b.pos = b.pos.move_towards(goal, if rage { 0.19 } else { 0.14 });
            // 두건이 벗겨진 뒤에는 떠다니면서도 훌쩍인다.
            if stage == 2 && t == act::SNIFF {
                crystal::fan(a, b.pos, prey, 3, 8.0);
            }
            if t > [70, 50, 45, 40][b.phase as usize] {
                let turns = TURNS[b.phase as usize];
                let guarded = high || a.count(PropKind::Plate) > 0;
                b.act(match turns[b.round as usize / 2 % turns.len()] {
                    act::GUARD if guarded => stage * 10 + act::THROW,
                    act::STOMP if b.chain.is_some() => act::GEARS,
                    unit @ (act::GUARD | act::THROW) => stage * 10 + unit,
                    next => next,
                });
            }
        }
    }
}

/// 물건을 건드렸을 때. 건드린 사람이 다치면 `true`.
pub(crate) fn touch(b: &mut Boss, a: &mut Arena, n: usize, how: Touch, who: usize) -> bool {
    match a.props[n].kind {
        PropKind::Bale | PropKind::Pinwheel => garden::touch(b, a, n, how, who),
        PropKind::Bomb | PropKind::Plate | PropKind::Gear => clock::touch(b, a, n, how, who),
        _ => crystal::touch(b, a, n, how, who),
    }
}

/// 자동 입력이 싸우며 풀 장치. 갈 자리와, 그쪽으로 쏘기만 하면 되는지.
pub(crate) fn aid(w: &World, i: usize, boss: &Boss) -> Option<(Vec3, bool)> {
    crystal::aid(w, i, boss).or_else(|| garden::aid(w, i, boss)).or_else(|| clock::aid(w, i, boss))
}

/// 지금 해야 할 일. 화면 아래에 뜬다.
pub(crate) fn hint(b: &Boss, props: &[Prop]) -> Option<&'static str> {
    let guards = || props.iter().filter(|p| p.kind.guards());
    if b.phase == 3 && guards().count() == 2 {
        return Some(if guards().any(|p| p.down > 0) { "남은 하나도 어서 멈춰라!" } else { "거울과 바람개비를 함께 멈춰라" });
    }
    crystal::hint(b, props).or_else(|| clock::hint(b, props)).or_else(|| garden::hint(b, props))
}

/// `x`의 벽에 난 문이 `goal`과의 사이에 있으면 그 문을 똑바로 지난다.
fn through(p: Vec3, x: f32, z: f32, goal: Vec3) -> Vec3 {
    if (p.x > x) == (goal.x > x) {
        return goal;
    }
    let way = (goal.x - p.x).signum();
    if (p.z - z).abs() > 0.7 && (p.x - x).abs() < 4.0 { Vec3::new(x - way * 2.0, 0.0, z) } else { Vec3::new(x + way * 1.5, 0.0, z) }
}

/// 서 있는 곳에서 `goal`까지 뛰거나 날아 건넌다. `goal`은 내려설 자리의 윗면이다.
fn leap(w: &World, i: usize, goal: Vec3) -> Input {
    let Some(p) = &w.players[i] else { return Input::default() };
    let press = w.tick % 4 < 2;
    let to = (goal - p.pos).with_y(0.0);
    let feet = p.pos.y - RADIUS;
    let below = |ahead: f32| {
        let at = p.pos + to.normalize_or_zero() * ahead;
        w.level.ground_below(at).is_none_or(|g| g.dist > 3.0)
    };
    let hook = p.hook.is_none() && to.length() > 5.0 && w.pick_hook(p.pos, p.facing).is_some();
    let climb = goal.y > feet + 0.2 && to.length() < 4.5;
    let (jump, special) = if p.ground.is_some() {
        let edge = below(0.6 + p.speed() * 0.08);
        ((edge || climb) && !hook, edge && hook && press)
    } else {
        let short = goal.y > feet || to.length() > 2.0 && below(0.0);
        (p.vel.y > 0.0 || p.air_jump && short && press, hook && p.vel.y < 6.0 && press || i == 1 && p.vel.y < 0.0 && below(0.0))
    };
    // 선반 밑으로 들어가 머리를 부딪치지 않게 다 솟은 다음에 옮겨 간다.
    let under = p.ground.is_none() && goal.y > feet + 0.1 && to.length() < 4.0;
    let stick = if under { Vec2::ZERO } else { walk(w, i, goal) };
    Input { stick, jump, special, ..Default::default() }
}

/// `from`에 서서 `at` 쪽을 보는 스틱과, 다 돌아섰는지.
fn line_up(w: &World, i: usize, from: Vec3, at: Vec3) -> (Vec2, bool) {
    let Some(p) = &w.players[i] else { return (Vec2::ZERO, false) };
    let to = (at - p.pos).with_y(0.0).normalize_or(Vec3::X);
    let near = (p.pos - from).with_y(0.0).length() < 1.0;
    let aimed = near && p.facing.dot(to) > 0.97;
    let stick = if aimed { Vec2::ZERO } else { walk(w, i, if near { p.pos + to } else { from }) };
    (stick, aimed)
}

/// 맞는 대롱을 들고 `at`에 있는 막힌 것을 연다. 이미 열렸으면 `None`.
fn unseal(w: &World, i: usize, element: Element, at: Vec3, from: Vec3) -> Option<Input> {
    let p = w.players[i].as_ref()?;
    w.level.blocks.iter().find(|b| b.look == Look::Sealed(element) && b.half.y > 0.0 && b.center.distance(at) < 1.0)?;
    let (stick, aimed) = line_up(w, i, from, at);
    let weapon = match element {
        Element::Earth => BOULDER,
        Element::Wind => GUST,
        Element::Fire => FLAME,
        Element::Water => TIDE,
    };
    let ready = w.heroes[i].weapon == weapon;
    // 씨앗은 작아서 같은 높이까지 뛰어올라 쏜다.
    let level = element != Element::Water || (at.y - p.pos.y).abs() < 0.6;
    Some(Input {
        stick,
        jump: aimed && ready && if p.ground.is_some() { !level } else { p.vel.y > 0.0 },
        attack: aimed && ready && level || sees_enemy(w, i),
        swap: !ready && w.tick % 4 < 2,
        ..Default::default()
    })
}

pub(crate) fn bot(w: &World, i: usize) -> Input {
    let (Some(p), Some(floor)) = (&w.players[i], &w.level.floor) else { return Input::default() };
    let v = Vec3::new;
    let solo = w.solo();
    let side = if i == 0 { -1.0 } else { 1.0 };
    let press = w.tick % 4 < 2;
    let at = p.pos;
    let feet = at.y - RADIUS;
    let shooting = |goal: Vec3| Input { stick: walk(w, i, goal), attack: sees_enemy(w, i), ..Default::default() };
    let open = |group: usize| w.level.gates.iter().any(|g| g.group == group && g.t >= 1.0);
    // 톱니가 곧 지나갈 자리면 기다린다.
    let clear = |n: usize, p: Vec3| {
        let b: &Blade = &floor.blades[n];
        (0..30).step_by(5).all(|soon| b.at(w.tick + soon).distance(p) > b.radius + 1.2)
    };
    let east = v(182.0, 0.0, side);
    match floor.room(at) {
        0 => unseal(w, i, Element::Wind, v(18.0, 2.25, 0.0), v(13.0, 0.0, side)).unwrap_or(shooting(east)),
        1 => {
            let lit = w.level.switches[0].on_until > 0;
            if at.x < 41.5 && (lit || i == 1) {
                Input { attack: sees_enemy(w, i), ..leap(w, i, v(42.8, 0.0, side)) }
            } else if lit {
                shooting(east)
            } else {
                // 혼자면 이쪽 과녁을 쏘고, 둘이면 1P는 기다린다.
                let (from, target) = if i == 0 { (v(21.0, 0.0, -2.5), v(21.0, 4.0, -6.4)) } else { (v(45.2, 0.0, -3.0), v(45.2, 2.2, -6.2)) };
                let (stick, aimed) = line_up(w, i, from, target);
                Input { stick, attack: aimed && (solo || i == 1) || sees_enemy(w, i), ..Default::default() }
            }
        }
        2 if at.x < 57.0 && feet < DAM - 0.1 => {
            let lift = &floor.movers[0];
            let top = w.level.blocks[lift.block].center + Vec3::Y * 0.35;
            if (at - top).with_y(0.0).abs().max_element() < 1.6 && feet > top.y - 0.3 {
                if top.y > 5.2 || p.ground.is_none() { leap(w, i, v(57.7, DAM, 0.6)) } else { shooting(top) }
            } else if feet > 1.0 {
                leap(w, i, v(57.7, DAM, 0.6))
            } else if at.x < 49.0 && !clear(0, v(50.6, 0.5, at.z)) {
                shooting(v(48.6, 0.0, side))
            } else if top.y < 0.9 {
                leap(w, i, top)
            } else {
                shooting(v(52.3, 0.0, 0.6 + side))
            }
        }
        // 탑 위에서 한 번 서야 다시 두 번 뛸 수 있다.
        2 if at.x < 59.0 && p.ground.is_none() => leap(w, i, v(58.0, DAM, 0.6)),
        2 if at.x < 68.5 => {
            let waiting = feet > DAM - 0.1 && at.x < 58.2 && p.ground.is_some();
            if waiting && !clear(1, v(59.0, DAM + 0.5, at.z)) { shooting(v(57.6, 0.0, 0.6)) } else { leap(w, i, v(69.5, 0.0, side)) }
        }
        2 => unseal(w, i, Element::Fire, v(73.0, 2.25, 0.0), v(69.6, 0.0, side)).unwrap_or(shooting(east)),
        3 if !open(TOWERS) => towers(w, i, floor),
        4 if at.x < 118.8 => lanes(w, i, open(SOUTH), open(NORTH)),
        5 if at.x < 140.6 => {
            // 가시가 멀 때 건너간다.
            leap(w, i, v(141.8, ISLE, 0.0))
        }
        5 if at.x < 154.0 => {
            let wall = w.level.blocks.iter().any(|b| b.look == Look::Crystal && b.half.y > 0.0);
            if wall {
                let goal = v(143.6, ISLE, 0.0);
                Input { dash: p.facing.x > 0.9 && at.x > 140.8 && press, ..shooting(goal) }
            } else {
                leap(w, i, v(154.8, 0.0, side))
            }
        }
        _ => {
            let swap = w.heroes[i].weapon != FLAME && w.party.weapons.contains(&FLAME) && press;
            Input { swap, ..shooting(east) }
        }
    }
}

/// 두 탑을 오르는 자동 입력.
fn towers(w: &World, i: usize, floor: &Floor) -> Input {
    let Some(p) = &w.players[i] else { return Input::default() };
    let v = Vec3::new;
    let (at, feet, press) = (p.pos, p.pos.y - RADIUS, w.tick % 4 < 2);
    let go = |goal: Vec3| Input { stick: walk(w, i, goal), attack: sees_enemy(w, i), ..Default::default() };
    if i == 1 {
        let wind = &floor.winds[2];
        let top = v(94.0, HIGH_TOWER, -5.0);
        if feet > HIGH_TOWER - 0.1 && at.x > 91.5 {
            return go(top);
        }
        let rising = floor.lifts(at) && p.ground.is_none();
        let goal = if feet > HIGH_TOWER + 1.5 || p.ground.is_none() && feet > HIGH_TOWER && !floor.lifts(at) { top } else { wind.pos };
        let ready = wind.on && goal.distance(at.with_y(0.0)) < 1.2;
        return Input { jump: ready || rising, special: p.ground.is_none(), ..go(goal) };
    }
    let plate = &w.level.switches[2];
    let pressed = plate.on_until >= w.tick;
    // 혼자면 탑의 발판을 밟고 10초 안에 바닥의 발판까지 달려간다.
    if w.solo() && pressed {
        return Input { attack: false, ..go(v(96.5, 0.0, 3.4)) };
    }
    let c = &w.level.crates[0];
    let lift = v(77.0, 0.0, 3.6);
    if !w.solo() && feet < 1.0 && !(c.pos.distance(lift) < 1.5 && !c.held) {
        if c.held {
            let goal = at + (lift - at).with_y(0.0).normalize_or_zero() * 2.0;
            let aimed = p.facing.dot((goal - at).normalize_or_zero()) > 0.95;
            return Input { special: press && aimed, ..go(goal) };
        }
        return Input { special: press && c.pos.distance(at) < 1.8, ..go(c.pos) };
    }
    if feet > LOW_TOWER - 0.1 {
        return Input { jump: p.vel.y > 0.0, ..go(v(80.0, 0.0, -5.0)) };
    }
    let top = w.level.blocks[floor.sprouts[0].block].center + Vec3::Y * 0.35;
    let on = (at - top).with_y(0.0).abs().max_element() < 1.4 && feet > top.y - 0.4;
    if on || feet > 2.0 {
        // 다 자란 새싹에서 탑으로 뛴다.
        return if top.y > 4.8 && feet > 4.0 { leap(w, i, v(79.4, LOW_TOWER, -5.0)) } else { Input { attack: true, ..go(top) } };
    }
    if top.y < 0.8 { leap(w, i, top) } else { go(v(76.2, 0.0, -1.6)) }
}

/// 막으로 나뉜 길을 지나는 자동 입력.
fn lanes(w: &World, i: usize, south: bool, north: bool) -> Input {
    let Some(p) = &w.players[i] else { return Input::default() };
    let v = Vec3::new;
    let (at, feet) = (p.pos, p.pos.y - RADIUS);
    let go = |goal: Vec3| Input { stick: walk(w, i, goal), attack: sees_enemy(w, i), ..Default::default() };
    let alone = w.solo();
    // 북쪽 길: 먹구름을 걷고 씨앗을 키워 선반의 발판을 밟는다.
    if !south {
        if i == 1 {
            return go(v(105.5, 0.0, 3.0));
        }
        let door = v(108.0, 2.25, -3.5);
        if at.x < 104.0 && at.z > -1.0 {
            return go(v(102.6, 0.0, -3.5));
        }
        if let Some(input) = unseal(w, i, Element::Wind, door, v(104.6, 0.0, -3.5)) {
            return input;
        }
        if at.x < 109.0 {
            return go(through(at, 108.0, -3.5, v(110.0, 0.0, -3.0)));
        }
        let (low, high) = (v(111.0, 1.35, -2.4), v(114.2, 3.55, -2.4));
        let middle = Vec3::Y * 0.35;
        if let Some(input) = unseal(w, i, Element::Water, low - middle, v(109.2, 0.0, -2.4)) {
            return input;
        }
        // 바닥에 떨어졌으면 발판을 북쪽으로 돌아 나와 다시 오른다.
        if p.ground.is_some() && feet < 0.3 && at.x > 109.6 {
            return go(v(if at.z < -4.4 { 109.0 } else { at.x }, 0.0, -5.2));
        }
        let on = |top: Vec3| (at - top).with_y(0.0).abs().max_element() < 1.7 && feet > top.y - 0.2;
        if feet > SHELF - 0.2 {
            return Input { jump: p.vel.y > 0.0, ..go(v(114.6, 0.0, -5.8)) };
        }
        if on(high) && p.ground.is_some() && (p.speed() > 1.0 || (at - high).with_y(0.0).length() > 0.9) {
            return go(high);
        }
        if on(high) || feet > 3.7 && at.x > 113.0 {
            return leap(w, i, v(114.6, SHELF, -5.4));
        }
        if on(low) {
            return unseal(w, i, Element::Water, high - middle, low).unwrap_or(leap(w, i, high));
        }
        return leap(w, i, if at.x > 112.6 { high } else { low });
    }
    // 남쪽 길: 발판을 밟아 북쪽 문을 열고 쇠문을 치운다.
    if i == 1 || alone && !north {
        // 북쪽 길에 있으면 막을 돌아 나온다.
        if at.x < 104.6 && at.z < 1.5 {
            return go(v(102.8, 0.0, 3.0));
        }
        if at.z < 0.0 {
            return go(through(at, 108.0, -3.5, v(103.0, 0.0, -3.5)));
        }
        if at.x < 109.0 {
            return go(through(at, 108.0, 3.0, v(110.5, 0.0, 3.0)));
        }
        if !north {
            return go(v(113.5, 0.0, 3.6));
        }
    }
    if at.z > 0.0 && at.x > 104.0 {
        let iron = v(118.0, 2.25, 3.0);
        return unseal(w, i, Element::Fire, iron, v(114.6, 0.0, 3.0)).unwrap_or(go(through(at, 118.0, 3.0, v(120.0, 0.0, 3.0))));
    }
    if at.x < 104.0 && at.z > -2.0 {
        return go(v(102.6, 0.0, -3.5));
    }
    // 낮은 씨앗 발판이 길을 막으므로 선반 밑으로 지난다.
    if at.x > 108.6 && at.x < 115.8 && feet < 1.0 {
        return go(v(if at.z > -4.7 { at.x } else { 116.4 }, 0.0, -5.3));
    }
    if !north {
        return go(v(116.4, 0.0, -3.5));
    }
    go(through(at, 108.0, -3.5, through(at, 118.0, -3.5, v(120.0, 0.0, -3.0))))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn heart(players: usize) -> World {
        let mut w = World::new(level());
        [GUST, FLAME, TIDE].into_iter().for_each(|weapon| w.party.own(weapon));
        w.party.cleared = vec![Place::Garden, Place::Clock, Place::Crystal];
        (0..players).for_each(|i| w.join(i));
        w
    }

    fn run(w: &mut World, seconds: u32) -> bool {
        let end = w.tick + seconds * 60;
        while w.finished.is_none() && w.tick < end {
            w.step([w.bot(0), w.bot(1)]);
        }
        w.finished.is_some()
    }

    fn at(w: &World) -> String {
        let at: Vec<_> = w.players.iter().flatten().map(|p| p.pos.to_string()).collect();
        format!("{at:?} 보스 {:?}", w.level.floor.as_ref().unwrap().boss.as_ref().map(|b| b.hp))
    }

    #[test]
    fn heart_can_be_finished_alone_and_together() {
        for players in [1, 2] {
            // 한 번의 기절 수는 톱니와 만나는 박자에 따라 0에서 5까지 달라지므로 여러 박자의 평균을 본다.
            let mut faints = 0;
            for late in 0..8 {
                let mut w = heart(players);
                (w.tick, w.entered) = (late * 17, late * 17);
                assert!(run(&mut w, 240), "{players}인 {}", at(&w));
                println!("{players}인 {:.1}초, 추락 {}, 기절 {}", w.finished.unwrap() as f32 / 60.0, w.falls, w.faints);
                faints += w.faints;
            }
            assert!(faints < 8 * 3, "{faints}");
        }
    }

    /// 어느 순간에 끊어도 이어서 끝낼 수 있어야 한다. 사람 수가 바뀌어도 그렇다.
    #[test]
    fn no_save_leaves_you_stuck() {
        let mut stuck = vec![];
        for players in [1, 2] {
            let mut w = heart(players);
            for n in 0.. {
                let mut again = World::new(level());
                assert!(again.restore(&w.save()));
                let resumed = if n % 3 == 2 { 3 - players } else { players };
                (0..resumed).for_each(|i| again.join(i));
                if !run(&mut again, 240) {
                    stuck.push(format!("{players}인 {n}초 {resumed}인으로 {}", at(&again)));
                }
                if run(&mut w, 1) {
                    break;
                }
            }
        }
        assert!(stuck.is_empty(), "{stuck:#?}");
    }

    /// 숨은 다락은 물의 대롱이 있어야만 오른다.
    #[test]
    fn loft_needs_the_tide_wand() {
        for (weapon, reached) in [(GUST, false), (TIDE, true)] {
            let mut w = heart(1);
            w.level.enemies.clear();
            w.heroes[0].weapon = weapon;
            let (low, high) = (Vec3::new(4.8, 1.35, -4.8), Vec3::new(7.6, 3.55, -4.8));
            let mut top: f32 = 0.0;
            for _ in 0..60 * 20 {
                let p = w.players[0].as_ref().unwrap();
                let (at, feet) = (p.pos, p.pos.y - RADIUS);
                let on = |step: Vec3| feet > step.y - 0.1 && (at - step).with_y(0.0).length() < 1.7;
                let middle = Vec3::Y * 0.35;
                let grown = |step: Vec3| w.level.blocks.iter().any(|b| b.look == Look::Found && b.center.distance(step - middle) < 0.1);
                let input = if feet > LOFT - 0.1 {
                    Input { jump: p.vel.y > 0.0, stick: walk(&w, 0, Vec3::new(14.0, 0.0, -5.4)), ..Default::default() }
                } else if !grown(low) || on(low) && !grown(high) {
                    let from = if grown(low) { low } else { Vec3::new(2.4, 0.0, -4.8) };
                    let target = if grown(low) { high - middle } else { low - middle };
                    let (stick, aimed) = line_up(&w, 0, from, target);
                    Input { stick, attack: aimed, jump: aimed && grown(low), ..Default::default() }
                } else if on(low) || p.ground.is_none() && at.x > 5.0 && at.x < 7.0 {
                    leap(&w, 0, high)
                } else if on(high) || feet > 3.0 {
                    leap(&w, 0, Vec3::new(11.0, LOFT, -5.0))
                } else {
                    leap(&w, 0, low)
                };
                w.step([input, Input::default()]);
                top = top.max(if w.players[0].as_ref().unwrap().ground.is_some() { feet } else { 0.0 });
            }
            assert_eq!(top > LOFT - 0.2, reached, "{top} {}", at(&w));
        }
    }

    /// 승강기가 내려올 때 밑에 있어도 바닥으로 빠지지 않는다.
    #[test]
    fn lift_does_not_bury_anyone() {
        let mut w = heart(1);
        for spot in [Vec3::new(54.8, 0.5, 0.6), Vec3::new(52.6, 0.5, -4.6), Vec3::new(56.0, 0.5, 0.0)] {
            w.players[0].as_mut().unwrap().pos = spot;
            (0..900).for_each(|_| w.step([Input::default(); 2]));
            assert!(w.falls == 0 && w.players[0].as_ref().unwrap().pos.y > 0.4, "{spot} {}", at(&w));
        }
    }

    use crate::boss::tests::arena;

    fn thief(w: &mut World) -> &mut Boss {
        w.level.floor_mut().boss.as_mut().unwrap()
    }

    /// `phase`단계에서 막 `act`를 시작한 세상. 사람들은 다치지 않고 서쪽에 서 있다.
    fn stage(phase: u32, act: u32, who: &[usize]) -> World {
        let mut w = arena(Place::Heart, 0, who);
        for (i, p) in w.players.iter_mut().enumerate() {
            if let Some(p) = p {
                (p.pos, p.invulnerable) = (Vec3::new(163.0, 0.5, 4.0 - 2.0 * i as f32), 10000);
            }
        }
        w.step([Input::default(); 2]);
        let b = thief(&mut w);
        b.hp = b.max * [0.9, 0.6, 0.3, 0.15][phase as usize];
        (b.phase, b.round, b.shield) = (phase, 2, 0);
        b.act(act);
        w
    }

    fn wait(w: &mut World, ticks: u32) {
        (0..ticks).for_each(|_| w.step([Input::default(); 2]));
    }

    fn at_prop(w: &World, kind: PropKind) -> Vec<Vec3> {
        w.level.floor.as_ref().unwrap().props.iter().filter(|p| p.kind == kind).map(|p| p.pos).collect()
    }

    /// 던진 것은 단계마다 다른 물건이 되고, 마무리에는 셋이 모두 나온다.
    #[test]
    fn thrown_things_can_be_given_back() {
        use PropKind::{Bale, Bomb, Pillar};
        for (phase, kinds) in [(0, &[Bale][..]), (1, &[Bomb]), (2, &[Pillar]), (3, &[Bale, Bomb, Pillar])] {
            let mut w = stage(phase, phase.min(2) * 10 + act::THROW, &[0]);
            wait(&mut w, 215);
            for kind in [Bale, Bomb, Pillar] {
                assert_eq!(!at_prop(&w, kind).is_empty(), kinds.contains(&kind), "{phase} {kind:?}");
            }
            for &kind in kinds {
                // 저마다 다른 능력으로 되돌려준다. 대시는 셋 모두에 듣는다.
                let n = w.level.floor_mut().props.iter().position(|p| p.kind == kind && p.flung.is_none()).unwrap();
                w.touch(n, Touch::Dash, 1);
                assert!(w.level.floor_mut().props[n].flung.is_some(), "{kind:?}");
            }
            let hp = thief(&mut w).hp;
            wait(&mut w, 60);
            assert!(thief(&mut w).hp < hp && thief(&mut w).dazed > 0, "{phase}");
        }
    }

    #[test]
    fn hail_leaves_a_row_of_pillars() {
        let mut w = stage(2, act::HAIL, &[0]);
        wait(&mut w, 200);
        assert_eq!(at_prop(&w, PropKind::Pillar).len(), 3);
    }

    /// 마무리의 바람개비와 거울을 `gap`틱 사이로 멈추면 보호가 풀리는지.
    fn breaks(who: &[usize], gap: u32) -> bool {
        let mut w = stage(3, 20 + act::GUARD, who);
        wait(&mut w, 50);
        let shoot = |w: &mut World, kind, who: usize| {
            let at = at_prop(w, kind)[0];
            (0..5).for_each(|_| {
                w.shoot_prop(at, 0.3, 10.0, None, who);
            });
        };
        assert!(thief(&mut w).guard);
        shoot(&mut w, PropKind::Pinwheel, who[0]);
        for _ in 0..gap {
            thief(&mut w).ticks = 50;
            wait(&mut w, 1);
        }
        assert!(thief(&mut w).guard);
        shoot(&mut w, PropKind::Mirror, *who.last().unwrap());
        !thief(&mut w).guard && thief(&mut w).dazed > 0
    }

    #[test]
    fn the_last_guard_needs_two_different_devices() {
        for (who, gap, broke) in [(&[0][..], 600, true), (&[1], 600, true), (&[0, 1], 150, true), (&[0, 1], 220, false)] {
            assert_eq!(breaks(who, gap), broke, "{who:?} {gap}");
        }
    }

    /// 사슬에 묶이면 뛰지 않고 톱니를 굴리며, 둘이면 곧 풀리고 혼자면 오래 버틴다.
    #[test]
    fn a_chained_thief_rolls_gears_instead_of_stomping() {
        for (who, long) in [(&[0][..], true), (&[1], true), (&[0, 1], false)] {
            let mut w = stage(1, 10 + act::GUARD, who);
            wait(&mut w, 50);
            assert!(thief(&mut w).guard);
            let plate = at_prop(&w, PropKind::Plate)[0];
            w.players[who[0]].as_mut().unwrap().pos = plate + Vec3::Y * 0.4;
            wait(&mut w, 3);
            let b = thief(&mut w);
            assert!(b.chain.is_some() && !b.guard);
            // 다음 차례를 찍기로 맞춘다.
            (b.act, b.ticks, b.round) = (10 + act::DRIFT, 49, 7);
            wait(&mut w, 3);
            assert_eq!(thief(&mut w).act, act::GEARS, "{who:?}");
            w.players[who[0]].as_mut().unwrap().pos = Vec3::new(163.0, 0.5, 2.0);
            wait(&mut w, 60);
            assert_eq!(thief(&mut w).chain.is_some(), long, "{who:?}");
        }
    }

    /// 장치를 하나도 풀지 않고 보스만 맞혀도 끝난다. 도움말은 늘 화면에 들어간다.
    #[test]
    fn plain_bubbles_always_win_in_the_end() {
        let mut w = stage(0, act::DRIFT, &[0]);
        let mut seen = std::collections::BTreeSet::new();
        for tick in 0..60 * 400 {
            wait(&mut w, 1);
            w.players[0].as_mut().unwrap().invulnerable = 100;
            let at = thief(&mut w).pos;
            if tick % 20 == 0 {
                w.strike_boss(10.0, None, at);
            }
            let floor = w.level.floor_mut();
            let b = floor.boss.as_ref().unwrap();
            if b.hp <= 0.0 {
                assert_eq!(seen.into_iter().collect::<Vec<_>>(), [0, 1, 2, 3]);
                return;
            }
            seen.insert(b.phase);
            assert!(b.hint(&floor.props).is_none_or(|h| h.chars().count() <= 22));
        }
        panic!("이기지 못했다 {}", at(&w));
    }

    /// 바람개비를 멈춰 둔 동안 거울이 저절로 사라지면 그것으로 풀린다.
    #[test]
    fn the_last_guard_falls_when_only_stopped_devices_are_left() {
        let mut w = stage(3, 20 + act::GUARD, &[0]);
        wait(&mut w, 50);
        for p in &mut w.level.floor_mut().props {
            if p.kind == PropKind::Mirror {
                p.ticks = p.life - 100;
            }
        }
        let n = w.level.floor_mut().props.iter().position(|p| p.kind == PropKind::Pinwheel).unwrap();
        w.touch(n, Touch::Dash, 0);
        wait(&mut w, 60);
        assert!(thief(&mut w).guard);
        wait(&mut w, 45);
        assert!(!thief(&mut w).guard && thief(&mut w).dazed > 0);
    }
}
