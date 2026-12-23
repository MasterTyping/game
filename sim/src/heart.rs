//! 꼭대기 "성의 심장".
//!
//! 먹구름 문 | 유리구슬 회랑 | 태엽 다리 | 두 탑 | 세 원소의 자물쇠 | 폭풍 | 원소 도둑의 무대

use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

use crate::boss::{Arena, Beat, Boss, Hazard, HazardKind, Prop, PropKind, Touch};
use crate::castle::{Blade, DEPTH, DOOR_HEIGHT, Floor, Place, WALL_HEIGHT, Wind, sees_enemy, walk};
use crate::level::{Block, EnemyKind, Gate, Hook, Level, Look, Switch, SwitchKind};
use crate::rpg::{BOULDER, Element, FLAME, GUST, TIDE};
use crate::story::Speaker::{self, Keeper, One, Princess, Shadow, Two};
use crate::story::{Line, cry, say, shout, smile};
use crate::{DT, Input, RADIUS, World, clock, crystal, garden};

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
        boss: Some(Boss::new(Place::Heart, v(174.0, 1.9, 0.0), 1.5, 5100.0)),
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

/// 원소 도둑의 동작. 십의 자리가 모습이고 그림도 이 번호를 본다.
pub mod act {
    /// 모습을 바꾼다. 이때는 다치지 않는다.
    pub const CHANGE: u32 = 0;
    pub const DRIFT: u32 = 1;
    /// 두건이 벗겨진 뒤 떠다니다가 눈물 셋을 흘리는 틱.
    pub const SNIFF: u32 = 30;
    /// 망토를 휘둘러 바람 칼을 차례로 날린다. 겹치면 무대 끝에서 불어온다.
    pub const SWEEP: u32 = 2;
    /// 웅크렸다가 곧장 덮치기를 세기만큼 되풀이한다.
    pub const DIVE: u32 = 3;
    /// 한 번 덮치는 데 걸리는 틱과 그중 웅크리는 틱, 웅크리며 겨누는 틱.
    pub const LUNGE: u32 = 80;
    pub const CROUCH: u32 = 38;
    pub const AIMED: u32 = 8;
    /// 허깨비를 남기고 사라져 반대쪽에서 바람을 벤다. 세기만큼 되풀이한다.
    pub const BLINK: u32 = 4;
    /// 한 번 사라졌다 베는 틱, 그중 옮겨 가는 틱과 베는 틱. 옮겨 가기 전에는 `Boss::mark`가 나타날 자리고 뒤에는 떠난 자리다.
    pub const FLIT: u32 = 100;
    pub const SWAP: u32 = 40;
    pub const SLASH: u32 = 80;
    /// 바람을 타고 날아다닌다. 쏘아 떨어뜨린다.
    pub const KITE: u32 = 5;
    /// 훔친 유리구슬을 던진다. 마무리에서는 다른 보스의 물건이다.
    pub const THROW: u32 = 6;
    /// 훔친 바람개비와 거울로 스스로를 지킨다. 마무리에서만 한다.
    pub const GUARD: u32 = 7;
    /// 마무리에서 던지는 것과 지키는 것.
    pub const MEDLEY: u32 = 20 + THROW;
    pub const PAIR: u32 = 20 + GUARD;
    /// 유리구슬들이 돌며 불씨를 뿌린다.
    pub const SPIRAL: u32 = 12;
    /// 내리찍어 고리를 잇달아 퍼뜨린다.
    pub const STOMP: u32 = 13;
    /// 한 번 찍는 데 걸리는 틱과 그중 솟는 틱.
    pub const HOP: u32 = 50;
    pub const RISE: u32 = 33;
    /// 가는 줄로 알린 자리에 번개가 차례로 친다.
    pub const BOLT: u32 = 14;
    /// 속임수로 움찔거린 뒤 무대 끝까지 돌진해 벽에 박는다.
    pub const RUSH: u32 = 15;
    /// 끝으로 물러나는 틱, 한 번 속이는 틱, 진짜로 웅크리는 틱, 그 끝에 방향을 굳힌 틱.
    pub const RETREAT: u32 = 40;
    pub const FEINT: u32 = 44;
    pub const WIND_UP: u32 = 70;
    pub const LOCK: u32 = 62;
    /// 톱니를 굴린다. 마무리에서 겹치기만 한다.
    pub const GEARS: u32 = 18;
    /// 우박이 한쪽 끝에서 반대쪽까지 줄지어 떨어진다.
    pub const HAIL: u32 = 22;
    /// 양쪽 벽에서 눈물이 줄지어 들이친다. 줄 하나는 비어 있다.
    pub const SOB: u32 = 23;
    /// 양쪽 끝에서 번갈아 물결이 밀려온다.
    pub const FLOOD: u32 = 24;
    /// 먹구름을 타고 머리 위를 쫓아다니며 비를 뿌린다. 쏘아 떨어뜨린다.
    pub const STORM: u32 = 25;
}

/// 단계마다 도는 동작. 새로 배운 것을 맨 앞에 둔다. 비틀거리게 되는 동작은 잇달아 두지 않는다.
#[rustfmt::skip]
pub(crate) const PHASES: [&[Beat]; 10] = {
    use act::*;
    [
        &[&[(SWEEP, 2), (THROW, 2)], &[(BLINK, 2), (THROW, 1)], &[(KITE, 2), (SWEEP, 1)], &[(BLINK, 3)], &[(SWEEP, 3), (THROW, 3)]],
        &[&[(DIVE, 2), (THROW, 1)], &[(KITE, 2), (THROW, 2)], &[(BLINK, 2), (SWEEP, 2)], &[(DIVE, 3), (SWEEP, 1)], &[(SWEEP, 3), (THROW, 2)]],
        &[&[(BLINK, 3), (SWEEP, 1), (THROW, 1)], &[(KITE, 3), (SWEEP, 2)], &[(DIVE, 3), (THROW, 2)], &[(BLINK, 2), (SWEEP, 1)]],
        &[&[(RUSH, 2), (THROW, 1)], &[(BOLT, 2), (THROW, 2)], &[(RUSH, 3), (BOLT, 1)], &[(BOLT, 3), (SWEEP, 2), (THROW, 1)]],
        &[&[(SPIRAL, 2), (THROW, 2)], &[(RUSH, 2), (BOLT, 2)], &[(SPIRAL, 3), (BOLT, 1)], &[(RUSH, 3), (THROW, 3)]],
        &[&[(STOMP, 2), (THROW, 2)], &[(RUSH, 3), (BOLT, 1), (THROW, 1)], &[(SPIRAL, 3), (BOLT, 2)], &[(STOMP, 3), (BOLT, 1)]],
        &[&[(SOB, 2), (THROW, 1)], &[(STORM, 2), (SOB, 1)], &[(HAIL, 3), (THROW, 2)], &[(SOB, 3), (HAIL, 1)], &[(STORM, 2), (HAIL, 2)]],
        &[&[(FLOOD, 2), (THROW, 1)], &[(STORM, 3), (FLOOD, 1)], &[(SOB, 3), (BOLT, 2)], &[(FLOOD, 3), (HAIL, 2)]],
        &[&[(PAIR, 2), (HAIL, 1)], &[(MEDLEY, 3), (GEARS, 2)], &[(STORM, 3), (BOLT, 1)], &[(FLOOD, 3), (SWEEP, 2)], &[(SOB, 2), (SPIRAL, 1)]],
        &[&[(PAIR, 3), (GEARS, 1)], &[(HAIL, 3), (BOLT, 2)], &[(STORM, 3), (FLOOD, 1), (THROW, 1)], &[(SOB, 3), (FLOOD, 1)]],
    ]
};

/// 동작 하나가 사람에게 읽고 하게 만드는 일의 무게.
#[cfg(test)]
pub(crate) fn weight(act: u32) -> f32 {
    match act {
        act::SWEEP | act::THROW | act::GEARS | act::MEDLEY => 1.5,
        act::DIVE | act::STOMP | act::HAIL => 2.0,
        act::BLINK | act::SPIRAL | act::BOLT | act::SOB => 2.5,
        act::KITE | act::RUSH | act::FLOOD => 3.0,
        // 쫓아오는 비를 피하며 쏴야 하고, 장치 둘을 오가며 피해야 한다.
        act::STORM => 3.5,
        _ => 4.0,
    }
}

/// 던진 유리구슬의 크기와 갇힌 원소. 크기로 가려낸다.
pub(crate) const MARBLES: [(f32, Element); 3] = [(1.01, Element::Wind), (1.02, Element::Fire), (1.03, Element::Water)];
pub(crate) const MARBLE: f32 = 0.9;
/// 기본 방울로 세 번이다. 같은 원소의 방울이면 한 번에 깨진다.
pub(crate) const MARBLE_HP: f32 = 30.0;
/// 구슬이 원소를 뿜는 주기와, 그 전에 부풀며 알리는 틱.
pub const MARBLE_BEAT: u32 = 160;
pub const MARBLE_WARN: u32 = 50;
const MARBLE_LIFE: u32 = 900;
/// 쳐 보낸 구슬이 도둑에게 주는 피해.
const GIVE_BACK: f32 = 45.0;
/// 벽에 박았을 때와 구슬에 걸려 넘어졌을 때 비틀거리는 틱.
const CRASH: u32 = 100;
const TRIP: u32 = 170;
/// 지키거나 나는 동안 더 떠오르는 높이. 그 밑으로 지나다닐 수 있다.
const HIGH: f32 = 2.4;
/// 물결과 눈물이 들이칠 자리를 줄로 알리는 틱.
const NOTICE: u32 = 40;
/// 눈물이 들이치는 줄.
const LANES: [f32; 5] = [-5.0, -2.5, 0.0, 2.5, 5.0];

/// 지금 몇째 모습인지. 0부터 2까지다. 마무리도 셋째 모습이다.
fn stage(b: &Boss) -> u32 {
    b.form().min(2)
}

/// 모습마다 약점이 바뀐다. 훔친 구슬에 갇힌 원소이기도 하다.
pub(crate) fn weakness(b: &Boss) -> Element {
    MARBLES[stage(b) as usize].1
}

/// 몸에 부딪치면 다치는 때. 웅크리거나 솟는 동안은 곁에 있어도 괜찮다.
pub(crate) fn rams(b: &Boss) -> bool {
    match b.act {
        act::DIVE => b.ticks % act::LUNGE >= act::CROUCH,
        act::STOMP => b.ticks % act::HOP >= act::RISE,
        act::RUSH => b.ticks > wind_up(b) + act::WIND_UP,
        _ => false,
    }
}

/// 돌진하기 전에 진짜로 웅크리기 시작하는 틱.
pub fn wind_up(b: &Boss) -> u32 {
    act::RETREAT + act::FEINT * b.level.min(2)
}

/// 비틀거리면 하던 공격을 그만두고 손이 닿는 높이로 내려앉는다.
pub(crate) fn slump(b: &mut Boss) {
    // 앞의 보스들보다 금방 정신을 차린다.
    b.dazed = b.dazed.min(170);
    b.pos.y = b.pos.y.min((b.pos.y - 0.1).max(b.home.y));
    // 날다가 구슬에 맞아도 떨어진다.
    b.fly(0.0);
    b.over.clear();
    if b.act % 10 != act::DRIFT {
        b.act(stage(b) * 10 + act::DRIFT);
    }
}

pub(crate) fn attack(b: &mut Boss, a: &mut Arena) {
    // 다른 층에서 훔친 물건은 그 층의 규칙대로 움직인다.
    a.land(PropKind::Bale, 2, 720);
    crystal::land(a);
    clock::machines(a);
    marbles(a);
    let high = a.props.iter().any(|p| p.kind.guards());
    if high {
        // 거울이 먼저 저절로 사라졌으면 남은 바람개비만 멈춰 있어도 풀린다.
        a.unlock(b, 240);
        if b.dazed > 0 {
            return;
        }
    }
    b.guard = high;
    for l in b.layers() {
        if perform(b, a, l.act, l.level, l.ticks) {
            b.over.retain(|o| o.act != l.act);
        }
    }
    let prey = a.nearest(b.pos);
    let drift = stage(b) * 10 + act::DRIFT;
    let middle = Vec3::new((a.west + a.east) / 2.0 + 1.0, b.home.y + if high { HIGH } else { 0.0 }, -0.5);
    if b.act == act::CHANGE && b.ticks == 1 {
        (b.act, b.shield) = (stage(b) * 10 + act::CHANGE, 100);
    }
    let t = b.ticks;
    if !matches!(b.act, act::DIVE | act::BLINK | act::RUSH) {
        b.face(prey);
    }
    let done = match b.act {
        act::DIVE => {
            let since = t % act::LUNGE;
            if since < act::CROUCH {
                // 덮치기 전에 방향을 굳혀 비켜설 틈을 준다.
                if since < act::AIMED {
                    b.face(prey);
                }
                b.pos.y = b.pos.y.max(b.home.y + since as f32 * 0.03);
            } else if since < 72 {
                // 벽에 닿으면 옆으로 미끄러지지 않고 멈춘다. 알린 길로만 지나간다.
                let next = b.pos + b.facing * 0.36;
                if next.x > a.west + 2.0 && next.x < a.east - 2.0 && next.z.abs() < 5.0 {
                    b.pos = next;
                }
                b.pos.y = (b.pos.y - 0.2).max(1.5);
            }
            t > act::LUNGE * b.level
        }
        act::BLINK => {
            match t % act::FLIT {
                1 => {
                    // 사람을 사이에 두고 지금 자리에서 먼 쪽으로 간다.
                    let sides = [-8.0, 8.0].map(|x| Vec3::new(prey.x + x, b.home.y, -prey.z * 0.5));
                    let inside = sides.into_iter().filter(|s| s.x > a.west + 2.0 && s.x < a.east - 2.0);
                    b.mark = inside.max_by(|p, q| p.distance(b.pos).total_cmp(&q.distance(b.pos))).unwrap_or(b.home);
                }
                act::SWAP => {
                    std::mem::swap(&mut b.pos, &mut b.mark);
                    b.prev_pos = b.pos;
                    b.face(prey);
                }
                act::SLASH => a.wave(b.pos + b.facing * 1.5, b.facing * 11.0, b.facing.cross(Vec3::Y) * SLASH_HALF),
                _ => {}
            }
            t >= act::FLIT * b.level
        }
        act::RUSH => rush(b, a, prey),
        act::KITE => {
            if t == 1 {
                b.fly(60.0 + 15.0 * b.level as f32);
            }
            let (sway, dip) = ((t as f32 * 0.022).sin(), (t as f32 * 0.044).sin());
            b.pos = b.pos.move_towards(Vec3::new(middle.x + sway * 9.0, b.home.y + HIGH + dip * 0.6, dip * 3.0), 0.24);
            if t > 50 && t.is_multiple_of(85 - 10 * b.level) {
                fan(a, b.pos, prey, b.level + 1, 8.5);
            }
            t > 400
        }
        act::STORM => {
            if t == 1 {
                // 비를 피하느라 반쯤 빗맞혀도 혼자 떨어뜨릴 수 있는 만큼이다.
                b.fly(50.0 + 10.0 * b.level as f32);
            }
            // 걸어서 벗어날 수 있을 만큼만 빠르다.
            b.pos = b.pos.move_towards(prey.with_y(b.home.y + HIGH + 0.8).clamp(Vec3::new(a.west + 3.0, 0.0, -4.5), Vec3::new(a.east - 3.0, 9.0, 4.5)), 0.06);
            let every = 26 - 4 * b.level;
            if (50..400).contains(&t) && t.is_multiple_of(every) {
                let n = (t / every) as f32;
                a.rock(b.pos + turned(n * 2.4) * (n % 3.0 * 1.5 + 0.3), 0.7, 45);
            }
            t > 440
        }
        act::STOMP => {
            // 솟았다가 찍기를 되풀이한다.
            let hop = t % act::HOP;
            // 찍은 자리에서부터 이어서 솟는다.
            b.pos.y = if hop < act::RISE { (b.home.y + hop as f32 * 0.08).min(b.pos.y + 0.1) } else { (b.pos.y - 0.4).max(1.6) };
            if hop == 41 {
                a.ring(b.pos.with_y(0.0), 7.0 + b.level as f32);
            }
            t >= act::HOP * (b.level + 1)
        }
        act::PAIR => {
            b.pos = b.pos.move_towards(middle, 0.12);
            if t == 45 && !high {
                // 서로 다른 장치 둘을 함께 멈춰야 한다.
                garden::pinwheel(a, a.west + 3.0);
                crystal::mirror(a, a.east - 3.0);
            }
            if t > 80 && t.is_multiple_of(50) {
                fan(a, b.pos, prey, 3, 8.0);
            }
            t > 90 + 50 * b.level
        }
        _ if b.act % 10 == act::CHANGE => {
            b.pos = b.pos.move_towards(middle, 0.1);
            t > 95
        }
        _ if b.act % 10 == act::DRIFT => {
            // 네 귀퉁이를 돌아 무대를 넓게 쓴다.
            let (x, z) = [(6.0, -4.0), (-5.0, 0.5), (5.0, 0.0), (-6.0, -3.5)][b.beat as usize % 4];
            let bob = (t as f32 * 0.08).sin() * 0.25;
            b.pos = b.pos.move_towards(if high { middle } else { middle + Vec3::new(x, bob, z + 0.5) }, 0.17);
            // 두건이 벗겨진 뒤에는 떠다니면서도 훌쩍인다.
            if stage(b) == 2 && t == act::SNIFF {
                fan(a, b.pos, prey, 3, 8.0);
            }
            if t > b.pause() && b.over.is_empty() {
                b.begin(PHASES[b.phase as usize]);
            }
            false
        }
        _ => {
            b.pos = b.pos.move_towards(middle.with_y(middle.y + 0.8), 0.12);
            perform(b, a, b.act, b.level, t)
        }
    };
    if done {
        b.fly(0.0);
        b.act(drift);
    }
}

/// 벤 바람의 반쪽 너비.
pub const SLASH_HALF: f32 = 2.5;

fn turned(turn: f32) -> Vec3 {
    Quat::from_rotation_y(turn) * Vec3::X
}

/// 끝으로 물러나 움찔거리며 속인 뒤, 길을 보이고 돌진한다. 가장 세면 벽을 차고 한 번 더 온다. 끝났으면 `true`.
fn rush(b: &mut Boss, a: &mut Arena, prey: Vec3) -> bool {
    let (t, ready) = (b.ticks, wind_up(b));
    let (low, high) = (Vec3::new(a.west + 2.5, 0.0, -5.5), Vec3::new(a.east - 2.5, 9.0, 5.5));
    if t <= act::RETREAT {
        let x = if prey.x > (a.west + a.east) / 2.0 { low.x } else { high.x };
        b.pos = b.pos.move_towards(Vec3::new(x, 1.5, prey.z * 0.6), 0.6);
        b.face(prey);
    } else if t <= ready {
        b.face(prey);
        match (t - act::RETREAT) % act::FEINT {
            24..30 => b.pos += b.facing * 0.3,
            30..36 => b.pos -= b.facing * 0.3,
            _ => {}
        }
    } else if t <= ready + act::WIND_UP {
        if t + act::LOCK <= ready + act::WIND_UP {
            b.face(prey);
        }
        // 벽에 닿는 곳까지가 달릴 길이다.
        let far = |at: f32, way: f32, low: f32, high: f32| if way > 0.0 { (high - at) / way } else if way < 0.0 { (low - at) / way } else { f32::INFINITY };
        let long = far(b.pos.x, b.facing.x, low.x, high.x).min(far(b.pos.z, b.facing.z, low.z, high.z));
        b.mark = b.pos + b.facing * long.max(0.0);
    } else {
        b.pos = b.pos.move_towards(b.mark, 0.55);
        let (at, reach) = (b.pos, b.radius + MARBLE);
        let marble = |p: &&mut Prop| matches!(p.kind, PropKind::Orbit(_)) && p.flung.is_none() && (p.pos - at).with_y(0.0).length() < reach;
        if let Some(p) = a.props.iter_mut().find(marble) {
            p.life = 0;
            b.daze(TRIP);
        } else if b.pos.distance(b.mark) < 0.1 {
            if b.level < 3 {
                b.daze(CRASH);
            } else {
                (b.level, b.ticks) = (1, act::RETREAT + act::FEINT);
            }
        }
    }
    false
}

/// 날아간 지 0.5초 안에 사람에게 닿을 것은 쏘지 않는다.
fn toss(a: &mut Arena, from: Vec3, vel: Vec3) {
    let sudden = |p: &Vec3| {
        let to = (*p - from).with_y(0.0);
        (to - vel * (to.dot(vel) / vel.length_squared()).clamp(0.0, 0.5)).length() < 1.0
    };
    if !a.prey.iter().any(sudden) {
        a.orb(from.with_y(0.9), vel, 0.45);
    }
}

fn fan(a: &mut Arena, from: Vec3, at: Vec3, count: u32, speed: f32) {
    let way = (at - from).with_y(0.0).normalize_or(Vec3::Z);
    for n in 0..count {
        toss(a, from, Quat::from_rotation_y((n as f32 - (count - 1) as f32 / 2.0) * 0.36) * way * speed);
    }
}

/// 다치지 않는 줄. 곧 무언가 들이칠 자리를 알린다.
fn line(a: &mut Arena, at: Vec3, way: Vec3) {
    a.beam(at.with_y(0.3), way, 0.0, NOTICE + 1, NOTICE);
}

/// 유리구슬은 부서질 때까지 제 원소를 뿜는다. 바람은 겨누고, 불은 네 갈래로 튀고, 물은 머리 위로 떨어진다.
fn marbles(a: &mut Arena) {
    for (_, element) in MARBLES {
        let kind = PropKind::Orbit(element);
        a.land(kind, 3, MARBLE_LIFE);
        let ripe: Vec<Vec3> = a.props.iter().filter(|p| p.kind == kind && p.flung.is_none() && p.ticks % MARBLE_BEAT == MARBLE_BEAT - 1).map(|p| p.pos).collect();
        for at in ripe {
            let prey = a.nearest(at);
            match element {
                Element::Wind => fan(a, at, prey, 1, 9.0),
                Element::Fire => (0..4).for_each(|n| toss(a, at, turned(n as f32 * FRAC_PI_2 + FRAC_PI_4) * 7.0)),
                _ => a.rock(prey, 0.7, 50),
            }
        }
    }
}

/// 무대에서 벌어지는 동작을 한 틱 보낸다. 몸의 동작으로도 쓰고 다른 동작에 겹치기도 한다. 끝났으면 `true`.
fn perform(b: &Boss, a: &mut Arena, act: u32, level: u32, t: u32) -> bool {
    let prey = a.nearest(b.pos);
    let width = a.east - a.west;
    // 되풀이할 때마다 왼쪽과 오른쪽을 바꾼다.
    let odd = b.beat % 2 == 1;
    let since = |start: u32, every: u32, count: u32| (t >= start && (t - start).is_multiple_of(every)).then(|| (t - start) / every).filter(|&n| n < count);
    match act {
        act::SWEEP => {
            // 한쪽 끝에서 다른 쪽 끝으로 훑으므로 거슬러 건너면 피한다.
            let (body, count) = (b.act == act::SWEEP, 3 + 2 * level);
            let edge = Vec3::new(if odd { a.west + 0.5 } else { a.east - 0.5 }, 0.0, 0.0);
            if t == 1 && !body {
                line(a, edge.with_z(-3.0), Vec3::Z * 6.0);
            }
            if let Some(n) = since(NOTICE, 7, count) {
                let turn = (n as f32 - (count - 1) as f32 / 2.0) * if odd { 0.2 } else { -0.2 };
                if body {
                    a.orb(b.pos.with_y(1.0), Quat::from_rotation_y(turn) * b.facing * 11.5, 0.5);
                } else {
                    toss(a, edge, Quat::from_rotation_y(turn) * Vec3::X * if odd { 9.5 } else { -9.5 });
                }
            }
            t > NOTICE + 7 * count + 20
        }
        act::SPIRAL => {
            if t == 1 {
                // 무대에 솟은 구슬에서 뿌린다. 깨면 그만큼 준다.
                for x in [-7.0, 7.0] {
                    let at = Vec3::new(a.west + width / 2.0 + x, MARBLE, if odd { x * 0.4 } else { x * -0.4 });
                    a.prop(PropKind::Orbit(weakness(b)), at, MARBLE, MARBLE_HP, 260);
                }
            }
            if (50..80 + 50 * level).contains(&t) && t.is_multiple_of(15 - level) {
                let from: Vec<Vec3> = a.props.iter().filter(|p| matches!(p.kind, PropKind::Orbit(_)) && p.flung.is_none()).map(|p| p.pos).collect();
                for (n, at) in from.into_iter().enumerate() {
                    let spin = t as f32 * if n % 2 == 0 { 0.023 } else { -0.023 };
                    [0.0, PI].into_iter().for_each(|arm| toss(a, at, turned(spin + arm) * 7.0));
                }
            }
            t > 100 + 50 * level
        }
        act::BOLT => {
            // 세로줄, 그 사이를 메우는 세로줄, 가로줄의 차례다. 앞의 줄이 꺼진 자리로 옮겨 가면 된다.
            for pass in 0..level {
                let (step, count) = if pass < 2 { (4.5, (width / 4.5) as u32) } else { (4.0, 3) };
                if let Some(n) = since(1 + pass * 85, 6, count) {
                    let n = if odd { count - 1 - n } else { n } as f32;
                    let (at, way) = if pass < 2 {
                        (Vec3::new(a.west + 1.0 + n * step + pass as f32 * step / 2.0, 0.6, -6.5), Vec3::Z * 13.0)
                    } else {
                        (Vec3::new(a.west, 0.6, (n - 1.0) * step), Vec3::X * width)
                    };
                    a.beam(at, way, 0.0, 55, 67);
                }
            }
            t > 60 + 85 * level
        }
        act::FLOOD => {
            for n in 0..=level {
                let (from, way) = if (n % 2 == 1) == odd { (a.west + 0.3, 1.0) } else { (a.east - 0.3, -1.0) };
                let start = 1 + n * (100 - 8 * level);
                if t == start {
                    line(a, Vec3::new(from, 0.0, -7.0), Vec3::Z * 14.0);
                }
                if t == start + NOTICE {
                    a.wave(Vec3::new(from, 0.0, 0.0), Vec3::X * way * 8.0, Vec3::Z * 7.0);
                }
            }
            t > level * (100 - 8 * level) + NOTICE + 60
        }
        act::HAIL => {
            let every = 24 - 3 * level;
            if let Some(row) = since(20, every, 10) {
                // 줄마다 빈자리를 남긴다. 약하면 둘이다.
                let along = 3.0 + (width - 6.0) * row as f32 / 9.0;
                let x = if odd { a.west + along } else { a.east - along };
                let gap = (row * 2 + b.beat) % 4;
                for lane in (0..4).filter(|&lane| lane != gap && (level > 1 || lane != (gap + 1) % 4)) {
                    // 마무리에서는 가운데 한 줄이 수정 기둥으로 남아 대시로 깰 수 있다.
                    let size = if row == 4 && b.form() == 3 { crystal::SEED } else { 0.95 };
                    a.rock(Vec3::new(x, 0.0, lane as f32 * 3.4 - 5.1), size, 55);
                }
            }
            t > 30 + every * 10
        }
        act::SOB => {
            for n in 0..=level {
                let start = 1 + n * (80 - 6 * level);
                let (from, way) = if (n % 2 == 1) == odd { (a.west + 0.5, 1.0) } else { (a.east - 0.5, -1.0) };
                // 빈 줄은 한 칸씩 옮겨 가서 따라 걸으면 된다.
                let gap = [1, 2, 3, 2][(n + b.beat) as usize % 4];
                for z in LANES.into_iter().enumerate().filter(|&(lane, _)| lane != gap).map(|(_, z)| z) {
                    if t == start {
                        line(a, Vec3::new(from, 0.0, z), Vec3::X * way * 4.0);
                    }
                    if t == start + NOTICE {
                        a.orb(Vec3::new(from, 0.9, z), Vec3::X * way * 8.0, 0.45);
                    }
                }
            }
            t > level * (80 - 6 * level) + NOTICE + 40
        }
        act::GEARS => {
            if t < 80 * level {
                clock::gears(&Boss { ticks: t % 80, ..b.clone() }, a, prey);
            }
            t > 80 * level + 40
        }
        _ => {
            // 하나씩 걸러 구슬이 되고 나머지는 부서진다. 사람마다 돌아가며 머리 위로 던진다.
            let marble = MARBLES[stage(b) as usize].0;
            let stolen = [garden::LAST_SEED, clock::BOMB_SEED, crystal::SEED];
            if let Some(n) = since(12, 22, level * 2) {
                let at = a.prey[n as usize % a.prey.len()].clamp(Vec3::new(a.west + 1.5, 0.0, -5.5), Vec3::new(a.east - 1.5, 9.0, 5.5));
                let size = if n % 2 == 1 { 0.9 } else if b.form() == 3 { stolen[(n / 2) as usize % 3] } else { marble };
                a.rock(at, size, 55);
            }
            t > 44 * level + 60
        }
    }
}

/// 물건을 건드렸을 때. 건드린 사람이 다치면 `true`.
pub(crate) fn touch(b: &mut Boss, a: &mut Arena, n: usize, how: Touch, who: usize) -> bool {
    let p = &mut a.props[n];
    match p.kind {
        PropKind::Orbit(element) => {
            match how {
                // 쏘면 깨져서 힘을 잃고, 몸으로 치면 도둑에게 날아간다.
                Touch::Bubble(damage, with) => {
                    p.hp -= if with == Some(element) { MARBLE_HP } else { damage };
                    if p.hp <= 0.0 {
                        p.life = 0;
                    }
                }
                Touch::Stomp | Touch::Bump => {}
                _ => (p.flung, p.life) = (Some(GIVE_BACK), p.ticks + 180),
            }
            false
        }
        PropKind::Bale | PropKind::Pinwheel => garden::touch(b, a, n, how, who),
        PropKind::Bomb | PropKind::Plate | PropKind::Gear => clock::touch(b, a, n, how, who),
        _ => crystal::touch(b, a, n, how, who),
    }
}

/// 자동 입력이 싸우며 풀 장치. 갈 자리와, 그쪽으로 쏘기만 하면 되는지.
pub(crate) fn aid(w: &World, i: usize, boss: &Boss) -> Option<(Vec3, bool)> {
    dodge(w, i, boss).map(|goal| (goal, false)).or_else(|| crystal::aid(w, i, boss)).or_else(|| garden::aid(w, i, boss)).or_else(|| clock::aid(w, i, boss))
}

/// 그대로 있으면 곧 맞을 때 가장 오래 안전한 쪽. 여럿이 겹쳐 오므로 하나씩 피해서는 모자란다. 뛰어넘을 것은 보지 않는다.
fn dodge(w: &World, i: usize, boss: &Boss) -> Option<Vec3> {
    let (p, floor) = (w.players[i].as_ref()?, w.level.floor.as_ref()?);
    let room = floor.room(p.pos);
    let hits = |h: &Hazard, at: Vec3, soon: f32| {
        let left = |tick: u32| (tick as f32 - h.ticks as f32) * DT - soon;
        match h.kind {
            HazardKind::Orb => (h.pos + h.vel * soon - at).length() < h.size + RADIUS + 0.2,
            HazardKind::Rock => (-0.65..-0.35).contains(&left(h.life)) && (h.pos - at).with_y(0.0).length() < h.size + 0.6,
            HazardKind::Beam => h.wait < h.life && left(h.wait) < 0.05 && left(h.life) > -0.05 && h.gap(at).with_y(0.0).length() < 0.9,
            _ => false,
        }
    };
    // 덮치거나 돌진하는 몸이 `at`을 지나는 때와 겹치는지. 방향을 굳힌 다음부터 본다.
    let charge = match boss.act {
        act::DIVE => (boss.ticks % act::LUNGE >= act::AIMED).then(|| (act::CROUCH as f32 - (boss.ticks % act::LUNGE) as f32, 0.36)),
        act::RUSH => Some((wind_up(boss) + act::WIND_UP) as f32 - boss.ticks as f32).filter(|&left| left <= act::LOCK as f32).map(|left| (left, 0.55)),
        _ => None,
    };
    let run_over = |at: Vec3, soon: f32| charge.is_some_and(|(left, speed)| {
        let to = (at - boss.pos).with_y(0.0);
        let along = to.dot(boss.facing);
        // 다음 0.1초 사이에 지나가는 곳까지 본다. 뛰쳐나가기 전에는 다치지 않는다.
        let gone = (soon / DT - left.max(0.0)) * speed;
        gone > 0.0 && (gone - 2.5..gone + 4.0).contains(&along) && (to - boss.facing * along).length() < boss.radius + RADIUS + 0.3
    });
    let (low, high) = (Vec3::new(floor.edges[room] + 0.8, -9.0, -6.2), Vec3::new(floor.edges[room + 1] - 0.8, 99.0, 6.2));
    let safe = |wish: Vec3| {
        let (mut at, mut vel) = (p.pos, p.vel.with_y(0.0));
        (1..15).map(|n| n as f32 * 0.1).find(|&soon| {
            vel = vel.move_towards(wish, 1.0);
            at = (at + vel * 0.1).clamp(low, high);
            run_over(at, soon) || floor.hazards.iter().any(|h| hits(h, at, soon))
        }).unwrap_or(2.0)
    };
    let still = safe(Vec3::ZERO);
    let ways = (0..8).map(|n| turned(n as f32 * FRAC_PI_4) * 9.0);
    // 비슷하면 가던 쪽으로 가야 제자리에서 떨지 않는다.
    let score = |way: Vec3| safe(way) + way.dot(p.vel) * 0.01;
    let best = ways.max_by(|a, b| score(*a).total_cmp(&score(*b)))?;
    (still < 2.0 && safe(best) > still).then_some(p.pos + best)
}

/// 지금 해야 할 일. 화면 아래에 뜬다.
pub(crate) fn hint(b: &Boss, props: &[Prop]) -> Option<&'static str> {
    let guards = || props.iter().filter(|p| p.kind.guards());
    if guards().count() == 2 {
        return Some(if guards().any(|p| p.down > 0) { "남은 하나도 어서 멈춰라!" } else { "거울과 바람개비를 함께 멈춰라" });
    }
    let marbles = props.iter().any(|p| matches!(p.kind, PropKind::Orbit(_)) && p.flung.is_none());
    match b.act {
        act::KITE => Some("바람을 탔다! 쏴서 떨어뜨려라"),
        act::STORM if marbles => Some("구슬을 굴려 쳐 먹구름을 맞혀라"),
        act::STORM => Some("비를 피하며 먹구름을 쏴라"),
        act::BLINK => Some("사라졌다! 소용돌이를 조심해라"),
        act::RUSH if b.ticks <= wind_up(b) => Some("움찔은 속임수다. 기다려라"),
        act::RUSH => Some("옆으로 비켜 벽에 박게 해라"),
        act::BOLT => Some("빛나는 줄 사이에 서라"),
        act::SOB => Some("눈물이 없는 줄로 피해라"),
        act::FLOOD => Some("밀려오는 물결을 뛰어넘어라"),
        _ if marbles => Some("구슬을 쏴 깨거나 굴러 쳐라"),
        // 다른 층의 도움말은 그 층의 동작 번호도 보므로 물건이 섞이는 마무리에서만 묻는다.
        _ if b.form() == 3 => crystal::hint(b, props).or_else(|| clock::hint(b, props)).or_else(|| garden::hint(b, props)),
        _ => None,
    }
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
            // 한 번의 기절 수는 톱니와 만나는 박자에 따라 달라지므로 여러 박자의 평균을 본다.
            let mut faints = 0;
            for late in 0..8 {
                let mut w = heart(players);
                (w.tick, w.entered) = (late * 17, late * 17);
                assert!(run(&mut w, 420), "{players}인 {}", at(&w));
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
                // 보스와 싸우는 동안은 저장되는 것이 같아서 드문드문 본다.
                if n % 10 != 0 && w.level.floor.as_ref().unwrap().fighting().is_some() {
                    if run(&mut w, 1) {
                        break;
                    }
                    continue;
                }
                let mut again = World::new(level());
                assert!(again.restore(&w.save()));
                let resumed = if n % 3 == 2 { 3 - players } else { players };
                (0..resumed).for_each(|i| again.join(i));
                if !run(&mut again, 420) {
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

    /// 모습마다 첫 단계에서 막 `act`를 시작한 세상. 사람들은 다치지 않고 서쪽에 서 있다.
    fn stage(form: usize, (act, level): (u32, u32), who: &[usize]) -> World {
        let mut w = arena(Place::Heart, 0, who);
        for (i, p) in w.players.iter_mut().enumerate() {
            if let Some(p) = p {
                (p.pos, p.invulnerable) = (Vec3::new(163.0, 0.5, 4.0 - 2.0 * i as f32), 10000);
            }
        }
        w.step([Input::default(); 2]);
        let b = thief(&mut w);
        let phase = [0, 3, 6, 8][form];
        b.hp = b.max * (1.0 - phase as f32 / 10.0);
        (b.phase, b.beat, b.shield) = (phase, 1, 0);
        b.act(act);
        b.level = level;
        w
    }

    fn wait(w: &mut World, ticks: u32) {
        (0..ticks).for_each(|_| w.step([Input::default(); 2]));
    }

    fn at_prop(w: &World, kind: PropKind) -> Vec<Vec3> {
        w.level.floor.as_ref().unwrap().props.iter().filter(|p| p.kind == kind).map(|p| p.pos).collect()
    }

    #[test]
    fn heart_follows_the_curve() {
        crate::boss::tests::follows_the_curve(&PHASES, weight, 30);
    }

    /// 앞 단계에 없던 것이 단계마다 처음 두 동작 안에 나온다. 비틀거리게 되는 동작은 돌아서 이어질 때도 잇닿지 않는다.
    #[test]
    fn every_phase_brings_something_new_and_never_chains_falls() {
        let falls = |beat: &Beat| matches!(beat[0].0, act::KITE | act::RUSH | act::STORM | act::PAIR);
        for (n, beats) in PHASES.iter().enumerate() {
            assert!((0..beats.len()).all(|i| !(falls(&beats[i]) && falls(&beats[(i + 1) % beats.len()]))), "{}단계", n + 1);
            let acts = |beat: &Beat| beat.iter().map(|a| a.0).collect::<Vec<_>>();
            let before: Vec<_> = if n > 0 { PHASES[n - 1].iter().map(acts).collect() } else { vec![] };
            assert!(beats[..2].iter().any(|beat| !before.contains(&acts(beat))), "{}단계", n + 1);
        }
    }

    /// 던진 것은 모습마다 다른 물건이 되고, 다른 보스의 물건은 마무리에만 나온다. 몸으로 치면 모두 되돌아간다.
    #[test]
    fn thrown_things_can_be_given_back() {
        use PropKind::{Bale, Bomb, Orbit, Pillar};
        let all = [Bale, Bomb, Pillar, Orbit(Element::Wind), Orbit(Element::Fire), Orbit(Element::Water)];
        for (form, kinds) in [(0, &all[3..4]), (1, &all[4..5]), (2, &all[5..]), (3, &all[..3])] {
            let mut w = stage(form, (form.min(2) as u32 * 10 + act::THROW, 3), &[0]);
            wait(&mut w, 190);
            for kind in all {
                assert_eq!(!at_prop(&w, kind).is_empty(), kinds.contains(&kind), "{form} {kind:?}");
            }
            for &kind in kinds {
                let n = w.level.floor_mut().props.iter().position(|p| p.kind == kind && p.flung.is_none()).unwrap();
                w.touch(n, Touch::Dash, 1);
                assert!(w.level.floor_mut().props[n].flung.is_some(), "{kind:?}");
            }
            let hp = thief(&mut w).hp;
            wait(&mut w, 60);
            assert!(thief(&mut w).hp < hp && thief(&mut w).dazed > 0, "{form}");
        }
    }

    /// 구슬은 방울 셋이나 같은 원소의 방울 하나로 깨지고, 그러면 나선이 멎는다.
    #[test]
    fn broken_marbles_stop_the_spiral() {
        for (element, shots) in [(None, 3), (Some(Element::Fire), 1)] {
            let mut w = stage(1, (act::SPIRAL, 3), &[0]);
            wait(&mut w, 60);
            let orbs = |w: &World| w.level.floor.as_ref().unwrap().hazards.len();
            assert!(orbs(&w) > 0);
            for at in at_prop(&w, PropKind::Orbit(Element::Fire)) {
                (0..shots).for_each(|_| assert!(w.shoot_prop(at, 0.3, 10.0, element, 0)));
                assert!(!w.shoot_prop(at, 0.3, 10.0, element, 0));
            }
            let left = orbs(&w);
            wait(&mut w, 60);
            assert!(orbs(&w) <= left);
        }
    }

    #[test]
    fn hail_leaves_a_row_of_pillars_only_in_the_finale() {
        for (form, pillars) in [(2, 0), (3, 3)] {
            let mut w = stage(form, (act::HAIL, 2), &[0]);
            wait(&mut w, 190);
            assert_eq!(at_prop(&w, PropKind::Pillar).len(), pillars);
        }
    }

    /// 날 때 방울을 맞으면 떨어지고, 맞지 않아도 제 힘으로 내려와 다시 쏠 힘을 남기지 않는다. 구슬에 맞아도 떨어진다.
    #[test]
    fn flights_end_by_bubbles_marbles_or_themselves() {
        for (form, flight) in [(0, act::KITE), (2, act::STORM)] {
            let mut w = stage(form, (flight, 1), &[0]);
            wait(&mut w, 60);
            for _ in 0..9 {
                let at = thief(&mut w).pos;
                w.strike_boss(10.0, None, at);
            }
            assert!(thief(&mut w).dazed > 100, "{flight}");
            wait(&mut w, 2);
            assert!(thief(&mut w).act % 10 == act::DRIFT && thief(&mut w).grip == 0.0);

            let mut w = stage(form, (flight, 1), &[0]);
            wait(&mut w, 445);
            assert!(thief(&mut w).act != flight && thief(&mut w).grip == 0.0 && thief(&mut w).dazed == 0);

            let mut w = stage(form, (flight, 1), &[0]);
            w.level.floor_mut().hazards.clear();
            wait(&mut w, 60);
            let element = weakness(thief(&mut w));
            let size = MARBLES.iter().find(|m| m.1 == element).unwrap().0;
            let floor = w.level.floor_mut();
            let mut a = Arena { prey: vec![], hazards: &mut floor.hazards, props: &mut floor.props, solo: true, push: Vec3::ZERO, west: 157.0, east: 184.0 };
            a.rock(Vec3::new(165.0, 0.0, 0.0), size, 0);
            wait(&mut w, 40);
            let n = w.level.floor_mut().props.iter().position(|p| p.kind == PropKind::Orbit(element)).unwrap();
            w.touch(n, Touch::Roll, 0);
            wait(&mut w, 60);
            assert!(thief(&mut w).act != flight && thief(&mut w).grip == 0.0, "{flight}");
        }
    }

    /// 속임수에는 다치지 않고, 진짜 돌진은 벽에 박아 비틀거린다. 구슬에 걸리면 더 오래 그런다.
    #[test]
    fn a_rush_hurts_only_for_real_and_ends_in_a_crash() {
        for (level, marble) in [(1, false), (2, false), (3, false), (1, true)] {
            let mut w = stage(1, (act::RUSH, level), &[0]);
            let ready = wind_up(thief(&mut w)) + act::WIND_UP;
            for _ in 0..ready - 1 {
                assert!(!rams(thief(&mut w)));
                wait(&mut w, 1);
            }
            if marble {
                let b = thief(&mut w);
                let at = b.pos.lerp(b.mark, 0.5).with_y(MARBLE);
                w.level.floor_mut().props.clear();
                let floor = w.level.floor_mut();
                let mut a = Arena { prey: vec![], hazards: &mut floor.hazards, props: &mut floor.props, solo: true, push: Vec3::ZERO, west: 157.0, east: 184.0 };
                a.prop(PropKind::Orbit(Element::Fire), at, MARBLE, MARBLE_HP, 900);
            }
            wait(&mut w, 2);
            assert!(rams(thief(&mut w)));
            wait(&mut w, if level == 3 { 230 } else { 60 });
            let dazed = thief(&mut w).dazed;
            assert!(dazed > 0 && (dazed > CRASH) == marble, "{level} {marble} {dazed}");
        }
    }

    /// 덮치거나 찍기 전에는 곁에 있어도 다치지 않고, 덮칠 때는 벽에서 미끄러지지 않고 굳힌 방향으로만 간다.
    #[test]
    fn a_body_warns_before_it_hurts_and_keeps_to_its_lane() {
        for (form, act, free) in [(0, act::DIVE, act::CROUCH), (1, act::STOMP, act::RISE)] {
            let mut w = stage(form, (act, 1), &[0]);
            let hp = w.heroes[0].hp;
            for _ in 0..free - 1 {
                let at = thief(&mut w).pos;
                let p = w.players[0].as_mut().unwrap();
                (p.pos, p.invulnerable) = (at.with_y(0.5), 0);
                wait(&mut w, 1);
            }
            assert!(w.heroes[0].hp > hp - 5.0, "{act}");
        }
        for (x, z) in [(163.0, 6.0), (163.0, -6.0), (181.0, 6.0), (158.0, 0.0)] {
            let mut w = stage(0, (act::DIVE, 1), &[0]);
            w.players[0].as_mut().unwrap().pos = Vec3::new(x, 0.5, z);
            wait(&mut w, act::CROUCH - 1);
            let (from, way) = (thief(&mut w).pos, thief(&mut w).facing);
            wait(&mut w, 38);
            let to = (thief(&mut w).pos - from).with_y(0.0);
            assert!(to.length() > 1.0 && (to - way * to.dot(way)).length() < 0.05, "{x} {z} {to}");
        }
    }

    /// 어디에 서 있든 갑자기 다치지 않는다. 처음 보인 뒤 0.5초가 지나야 닿거나, 줄이 먼저 자리를 알린다.
    #[test]
    fn nothing_hits_within_half_a_second_of_showing() {
        let layers = [(0, act::SWEEP), (0, act::THROW), (1, act::SPIRAL), (1, act::BOLT), (2, act::HAIL), (2, act::SOB), (2, act::FLOOD), (0, act::BLINK), (0, act::KITE), (2, act::STORM), (1, act::STOMP)];
        for ((form, act), level) in layers.into_iter().flat_map(|a| [1, 2, 3].map(|l| (a, l))) {
            for x in [158.0, 162.0, 166.0, 170.0, 174.0, 178.0, 183.0] {
                let mut w = stage(form, (act, level), &[0]);
                let spot = Vec3::new(x, 0.5, 1.0);
                // 몸으로 하는 `SWEEP`는 장갑을 들어 알리므로 겹친 것만 본다.
                if act == act::SWEEP {
                    let b = thief(&mut w);
                    b.act(act::DRIFT);
                    b.over = vec![crate::boss::Layer { act, level, ticks: 0 }];
                }
                let mut told: Vec<Vec3> = vec![];
                for _ in 0..300 {
                    w.players[0].as_mut().unwrap().pos = spot;
                    wait(&mut w, 1);
                    let floor = w.level.floor.as_ref().unwrap();
                    told.extend(floor.hazards.iter().filter(|h| h.wait > h.life).map(|h| h.pos));
                    for h in floor.hazards.iter().filter(|h| h.touches(spot)) {
                        let from = h.pos - h.vel * (h.ticks as f32 * DT);
                        let near = told.iter().any(|t| (t.x - from.x).abs() < 1.0);
                        assert!(h.ticks >= 30 || near || matches!(act, act::BLINK | act::STOMP), "{act} {level} {x} {h:?}");
                    }
                }
            }
        }
    }

    /// 마무리의 바람개비와 거울을 `gap`틱 사이로 멈추면 보호가 풀리는지.
    fn breaks(who: &[usize], gap: u32) -> bool {
        let mut w = stage(3, (act::PAIR, 1), who);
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

    /// 장치를 하나도 풀지 않고 보스만 맞혀도 끝난다. 장치 둘을 멈추는 것은 마무리뿐이고, 도움말은 늘 화면에 들어간다.
    #[test]
    fn plain_bubbles_always_win_in_the_end() {
        let mut w = stage(0, (act::DRIFT, 1), &[0]);
        let mut seen = std::collections::BTreeSet::new();
        for tick in 0..60 * 600 {
            wait(&mut w, 1);
            w.players[0].as_mut().unwrap().invulnerable = 100;
            let at = thief(&mut w).pos;
            if tick % 40 == 0 {
                w.strike_boss(10.0, None, at);
            }
            let floor = w.level.floor_mut();
            let b = floor.boss.as_ref().unwrap();
            if b.hp <= 0.0 {
                assert!(seen.into_iter().eq(0..10));
                return;
            }
            seen.insert(b.phase);
            assert!(b.phase >= 8 || !b.guard);
            assert!(b.hint(&floor.props).is_none_or(|h| h.chars().count() <= 22));
        }
        panic!("이기지 못했다 {}", at(&w));
    }

    /// 바람개비를 멈춰 둔 동안 거울이 저절로 사라지면 그것으로 풀린다.
    #[test]
    fn the_last_guard_falls_when_only_stopped_devices_are_left() {
        let mut w = stage(3, (act::PAIR, 1), &[0]);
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

    /// 겹친 공격에도 늘 빠져나갈 길이 있다. 1초마다 그때 서 있던 자리에서 뛰지 않고 달리기만 해서 3초를 버티는 길을 찾는다.
    /// 물결과 고리는 뛰어넘는 것이라 보지 않는다. 처음 40틱 안에 막힌 길은 이미 알린 공격 앞에 서 있던 것이라 세지 않는다.
    #[test]
    fn overlaps_always_leave_a_way_out() {
        const CELL: f32 = 0.5;
        let (mut trapped, mut done) = (vec![], 0);
        for phase in 0..10 {
            let mut w = stage([0, 0, 0, 1, 1, 1, 2, 2, 3, 3][phase], (act::DRIFT, 1), &[0]);
            thief(&mut w).beat = 0;
            // 길마다 태어난 틱과 갈 수 있는 자리
            let mut runs: Vec<(u32, Vec<bool>)> = vec![];
            let at = |n: usize| Vec3::new(157.5 + (n % 53) as f32 * CELL, 0.5, (n / 53) as f32 * CELL - 6.0);
            for tick in 0..60 * 40 {
                let b = thief(&mut w);
                (b.phase, b.hp) = (phase as u32, b.max * (0.999 - phase as f32 / 10.0));
                let p = w.players[0].as_mut().unwrap();
                p.invulnerable = 100;
                if tick % 60 == 0 {
                    let near = (0..53 * 25).min_by(|a, b| at(*a).distance(p.pos).total_cmp(&at(*b).distance(p.pos))).unwrap();
                    runs.push((tick, (0..53 * 25).map(|n| n == near).collect()));
                }
                w.step([w.bot(0), Input::default()]);
                let floor = w.level.floor.as_ref().unwrap();
                let b = floor.boss.as_ref().unwrap();
                let hot: Vec<bool> = (0..53 * 25).map(|n| {
                    let body = rams(b) && (b.pos - at(n)).length() < b.radius + RADIUS;
                    body || floor.hazards.iter().any(|h| !matches!(h.kind, HazardKind::Wave | HazardKind::Ring) && h.touches(at(n)))
                }).collect();
                runs.retain_mut(|(born, cells)| {
                    // 멈춰 있다가 초당 10으로 빨라져 6m/s로 달린다.
                    let age = tick - *born;
                    if [19, 27, 33, 38].contains(&age) || age > 38 && age % 5 == 3 {
                        let old = cells.clone();
                        for (n, _) in old.iter().enumerate().filter(|c| *c.1) {
                            let (x, z) = (n % 53, n / 53);
                            for (x, z) in (z.max(1) - 1..=(z + 1).min(24)).flat_map(|z| (x.max(1) - 1..=(x + 1).min(52)).map(move |x| (x, z))) {
                                cells[z * 53 + x] = true;
                            }
                        }
                    }
                    cells.iter_mut().zip(&hot).for_each(|(c, h)| *c &= !h);
                    let alive = cells.contains(&true);
                    if !alive && age >= 40 {
                        trapped.push(format!("{}단계 {}틱 act{} {:?}", phase + 1, age, b.act, b.over.iter().map(|l| l.act).collect::<Vec<_>>()));
                    }
                    done += u32::from(alive && age == 180);
                    alive && age < 180
                });
            }
        }
        assert!(trapped.is_empty() && done > 300, "{done} {trapped:#?}");
    }

    /// 찍고 다시 솟을 때와 끝나고 떠다닐 때 몸이 순간이동하지 않는다.
    #[test]
    fn a_stomp_never_snaps_back_up() {
        let mut w = arena(Place::Heart, 5, &[0]);
        for _ in 0..300 {
            w.step([Input::default(); 2]);
        }
        let b = w.level.floor_mut().boss.as_mut().unwrap();
        (b.shield, b.dazed) = (0, 0);
        b.act(act::STOMP);
        b.level = 2;
        let mut last = b.pos.y;
        for _ in 0..act::HOP * 3 + 20 {
            w.step([Input::default(); 2]);
            let b = w.level.floor_mut().boss.as_ref().unwrap();
            assert!(b.pos.y - last < 0.2, "{last} -> {}", b.pos.y);
            last = b.pos.y;
        }
    }
}
