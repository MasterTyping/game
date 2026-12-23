//! 성 3층 "수정 온실".
//!
//! 새싹 문간 | 수정 커튼 | 수련 연못 | 덩굴 탑 | 두 꽃밭 | 깨지는 지붕 | 반짝의 무대

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use glam::{Quat, Vec2, Vec3};

use crate::boss::{Arena, Beat, Boss, HazardKind, Prop, PropKind, Touch};
use crate::castle::{DEPTH, Floor, Place, Wind, sees_enemy, walk};
use crate::level::{Block, EnemyKind, Hook, Lesson, Level, Look, Sign, SwitchKind};
use crate::rpg::{Element, Skill};
use crate::story::Speaker::{Boss as Queen, Keeper, One, Princess, Shadow, Two};
use crate::story::{Line, cry, say, shout, smile};
use crate::{DT, Input, RADIUS, World};

pub(crate) const ENTER: &[Line] = &[
    say(One, "꽃까지 전부 수정이야. 건드리면 소리가 날 것 같아."),
    shout(Keeper, "만지지 말게! 온실 밖의 모리일세. 물이 붙들려서 다 굳어 버린 거라네."),
    say(Two, "저 새싹은 안 굳었는데요?"),
    say(Keeper, "새싹은 방울을 맞히면 쑥 자라네. 타고 올라가되, 금방 움츠러드니 머뭇거리지 말고."),
    say(One, "길을 막은 수정은요?"),
    say(Keeper, "힘껏 돌진하면 깨지네. 유리값은 안 받을 테니 걱정 말고."),
];
pub(crate) const BOSS: &[Line] = &[
    say(Queen(Place::Crystal), "노크도 없이 들어오네. 뭐, 나를 보러 온 거라면 이해할게."),
    say(Two, "거울만 보면서 말하고 있어..."),
    say(One, "물을 돌려받으러 왔어. 꽃들이 말라서 다 굳어 버렸잖아."),
    say(Queen(Place::Crystal), "굳은 게 아니라 완성된 거야. 이제 시들지 않잖아."),
    say(One, "자라지도 않지."),
    shout(Queen(Place::Crystal), "건방지네. 이 쇠 왕관에 손자국이라도 내면 수정 비를 맞을 줄 알아."),
    smile(One, "쇠라면 불에는 약하겠네."),
];
pub(crate) const WON: &[Line] = &[
    cry(Queen(Place::Crystal), "내 왕관이... 어, 이상하다. 목이 안 아파."),
    say(One, "그 무거운 걸 매일 쓰고 있었어?"),
    cry(Queen(Place::Crystal), "벗으면 아무도 안 볼 줄 알았지."),
    say(One, "지금도 보고 있는데."),
    smile(Queen(Place::Crystal), "...물은 가져가. 물의 대롱을 씨앗에 불면 어디서든 발판이 자랄 거야."),
    smile(One, "물의 옷이다. 움직일 때마다 찰랑거려."),
    cry(Princess, "그 도둑 말인데요. 밤마다 혼자 울어요. 유리 너머로 다 들려요."),
    say(Two, "울어요? 원소를 다 훔쳐 간 쪽이요?"),
    say(One, "만나서 직접 물어볼게요."),
    shout(Shadow, "누가 운다고 그래! 꼭대기에는 오지 마."),
];

const WIND: usize = 0;
const LIGHT: usize = 1;
const DOOR: usize = 2;
/// 두 꽃밭의 스위치. `level`에서 놓는 순서와 같다.
const CASE: usize = 0;
const BLOOM: usize = 1;
const HIGH: usize = 2;
const LOW: usize = 3;
/// 새싹의 자리와 다 자란 높이.
const BUDS: [(Vec3, f32); 6] = [
    (Vec3::new(7.0, 0.4, 0.0), 5.0),
    (Vec3::new(53.5, 0.4, 2.0), 3.2),
    (Vec3::new(58.6, 0.4, -1.0), 6.2),
    (Vec3::new(75.8, 0.4, 1.5), 5.4),
    (Vec3::new(113.8, 0.4, -5.2), 5.0),
    (Vec3::new(140.4, 0.4, 0.0), 7.2),
];
const LILY: Vec3 = Vec3::new(133.0, 0.4, 0.0);
/// 바닥보다 높은 화단의 서쪽 끝, 동쪽 끝, 높이.
pub const BEDS: [[f32; 3]; 6] =
    [[10.0, 14.5, 7.2], [62.0, 66.0, 7.5], [78.0, 84.0, 7.0], [84.0, 90.0, 14.0], [105.0, 111.0, 10.0], [143.0, 146.0, 8.5]];

/// 바닥이 없거나 화단이 솟은 구간.
pub const PITS: [[f32; 2]; 6] = [[10.0, 14.5], [31.0, 38.0], [50.0, 66.0], [78.0, 90.0], [105.0, 111.0], [127.0, 146.0]];

/// 남북을 모두 막는 수정 커튼. 세 폭으로 나뉘어 부딪힌 곳만 깨진다.
fn curtain(l: &mut Level, x: f32, from: f32, to: f32) {
    let wide = DEPTH / 3.0;
    for z in [-2.0 * wide, 0.0, 2.0 * wide] {
        l.blocks.push(Block {
            center: Vec3::new(x, (from + to) / 2.0, z),
            half: Vec3::new(wide, (to - from) / 2.0, 0.5),
            rot: Quat::from_rotation_y(FRAC_PI_2),
            look: Look::Crystal,
        });
    }
}

const DASH: usize = 20;
const HOOK: usize = 21;
const HOOK_ORB: Vec3 = Vec3::new(73.5, 1.4, 0.0);

pub(crate) fn level() -> Level {
    let mut l = Level::shell(Place::Crystal, &[-6.0, 20.0, 44.0, 71.0, 96.0, 122.0, 150.0, 176.0], &PITS, 172.0);
    let v = Vec3::new;
    for [from, to, top] in BEDS {
        // 떨어진 사람이 화단 속으로 돌아오지 않게 바닥에 얹지 않고 구덩이를 메운다.
        l.blocks.push(Block {
            center: v((from + to) / 2.0, top / 2.0 - 1.0, 0.0),
            half: v(DEPTH, top / 2.0 + 1.0, (to - from) / 2.0),
            rot: Quat::from_rotation_y(-FRAC_PI_2),
            look: Look::Floor,
        });
    }
    for (low, high) in BUDS {
        l.sprout(low, high, Vec2::splat(3.2));
    }
    l.sprout(LILY, 4.0, Vec2::splat(3.6));

    // 새싹 문간: 숨은 발판으로 오르는 동전 선반
    l.wall(v(-5.5, 6.4, -DEPTH), v(-1.0, 6.9, -4.2), Look::Prop);
    l.slab(v(1.2, 1.4, -5.2), Vec2::splat(2.2), Look::Ghost);
    // 수정 커튼: 하나는 땅에서, 하나는 구덩이 위에서 깬다. 쇠문 뒤에는 숨은 방이 있다.
    curtain(&mut l, 28.0, 0.0, 7.0);
    curtain(&mut l, 34.5, -1.0, 8.0);
    l.wall(v(38.4, 0.0, -DEPTH), v(38.8, 3.0, -4.2), Look::Prop);
    l.wall(v(41.0, 0.0, -DEPTH), v(41.4, 3.0, -4.2), Look::Prop);
    l.wall(v(38.4, 3.0, -DEPTH), v(41.4, 3.5, -4.2), Look::Prop);
    l.seal(v(38.8, 0.0, -4.7), v(41.0, 3.0, -4.3), Element::Fire);
    // 수련 연못: 자란 새싹에서만 닿는 선반
    l.wall(v(51.0, 6.5, -DEPTH), v(56.5, 7.0, -4.6), Look::Prop);
    // 덩굴 탑: 꼭대기의 커튼을 깨고 뛰어내린다
    curtain(&mut l, 88.3, 14.0, 23.0);
    l.hooks.push(Hook { pos: v(87.0, 20.3, 0.0), group: None });
    // 두 꽃밭: 유리 상자 안의 발판에는 던진 상자만 닿는다
    let case = v(102.0, 0.0, -5.0);
    for (from, to) in [
        (v(-1.9, 0.0, 1.7), v(1.9, 7.5, 1.9)),
        (v(-1.9, 0.0, -2.0), v(-1.7, 7.5, 1.7)),
        (v(1.7, 0.0, -2.0), v(1.9, 7.5, 1.7)),
    ] {
        l.wall(case + from, case + to, Look::Barrier);
    }
    l.switch(SwitchKind::Plate, WIND, case);
    l.switch(SwitchKind::Target, LIGHT, v(109.8, 11.4, -4.5));
    l.switches[BLOOM].solo_pos = v(104.0, 1.8, 0.0);
    l.add_crate(WIND, v(98.4, 0.6, 5.2));
    l.hooks.push(Hook { pos: v(107.5, 15.0, 0.0), group: Some(LIGHT) });
    l.wall(v(117.0, 6.0, -DEPTH), v(121.4, 6.5, -4.0), Look::Prop);
    l.wall(v(116.6, 0.0, -DEPTH), v(117.0, 6.5, -4.0), Look::Prop);
    l.wall(v(117.0, 0.0, -4.6), v(121.4, 4.0, -4.0), Look::Crystal);
    l.switch(SwitchKind::Plate, DOOR, v(119.2, 6.5, -5.4));
    l.switch(SwitchKind::Plate, DOOR, v(119.2, 0.0, -5.8));
    l.shut(122.0, DOOR);
    // 저장이 순서로 가리키므로 스위치의 맨 뒤에 둔다. 갈고리는 탑보다 먼저 온 사람을 위한 것이다.
    l.switch(SwitchKind::Orb(Skill::Dash), DASH, v(24.0, 1.4, 0.0));
    l.switch(SwitchKind::Orb(Skill::Hook), HOOK, HOOK_ORB);
    // 깨지는 지붕: 고리, 커튼, 고리로 이어 날면 땅을 밟지 않고 지난다
    curtain(&mut l, 136.8, -1.0, 12.0);
    l.hooks.push(Hook { pos: v(132.5, 9.0, 0.0), group: None });
    l.hooks.push(Hook { pos: v(142.0, 13.5, 0.0), group: None });

    for (kind, x, y, z, across) in [
        (EnemyKind::Chaser, 17.0, 0.6, 3.0, Vec3::Z),
        (EnemyKind::Chaser, 25.5, 0.6, 4.0, Vec3::Z),
        (EnemyKind::Spiky, 41.5, 0.6, 2.5, Vec3::Z),
        (EnemyKind::Spiky, 64.0, 8.1, 2.0, Vec3::Z),
        (EnemyKind::Spiky, 81.0, 7.6, -3.5, Vec3::X),
        (EnemyKind::Chaser, 92.8, 0.6, 1.0, Vec3::Z),
        (EnemyKind::Chaser, 115.0, 0.6, 2.5, Vec3::Z),
        (EnemyKind::Spiky, 144.5, 9.1, 0.0, Vec3::Z),
    ] {
        l.add_enemy(kind, v(x, y, z), across);
    }
    for (lesson, player, x, y) in [
        (Lesson::Shoot, 0, 2.4, 4.2),
        (Lesson::Shoot, 1, 7.6, 4.2),
        (Lesson::Dash, 0, 24.4, 4.4),
        (Lesson::Hook, 0, 81.0, 11.4),
        (Lesson::Throw, 0, 100.4, 6.1),
        (Lesson::Glide, 1, 100.4, 3.4),
    ] {
        l.signs.push(Sign { lesson, player, pos: v(x, y, -6.6), across: Vec3::X });
    }
    for (x, y, z, big) in [
        (-3.0, 7.7, -5.6, false),
        (16.5, 0.8, -4.5, false),
        (30.0, 0.8, 5.0, false),
        (39.9, 0.8, -6.0, true),
        (47.5, 0.8, 5.0, true),
        (68.5, 0.8, 5.0, false),
        (79.5, 7.8, 5.0, false),
        (97.8, 0.8, -5.5, true),
        (113.5, 0.8, 5.5, false),
        (125.8, 0.8, 5.0, true),
        (148.0, 0.8, 4.5, true),
    ] {
        l.add_fruit(v(x, y, z), big);
    }
    let mut coins = vec![];
    // 시작하는 자리, 다음 동전까지, 개수
    for (from, step, count) in [
        (v(11.0, 8.0, 0.0), v(1.3, 0.0, 0.0), 3),
        (v(-4.8, 7.7, -5.6), v(1.1, 0.0, 0.0), 4),
        (v(32.5, 3.2, 0.0), v(2.0, 0.0, 0.0), 3),
        (v(39.3, 0.8, -5.2), v(1.2, 0.0, 0.0), 2),
        (v(39.3, 0.8, -6.4), v(1.2, 0.0, 0.0), 2),
        (v(39.3, 1.9, -6.0), v(1.2, 0.0, 0.0), 2),
        (v(51.8, 7.8, -5.8), v(1.3, 0.0, 0.0), 4),
        (v(92.2, 12.0, 0.0), v(0.3, -2.4, 0.0), 5),
        (v(106.5, 10.8, 0.0), v(1.6, 0.0, 0.0), 3),
        (v(129.0, 5.0, 0.0), v(1.3, 1.6, 0.0), 2),
        (v(138.6, 9.5, 0.0), v(1.3, 1.4, 0.0), 3),
    ] {
        coins.extend((0..count).map(|i| from + step * i as f32));
    }
    let camps = [3.0, 22.5, 46.5, 73.5, 98.5, 124.5, 147.2].map(|x| v(x, 0.0, -3.2));
    let floor = l.floor_mut();
    *floor = Floor {
        coins,
        camps: camps.into(),
        winds: vec![Wind { pos: v(101.8, 0.0, 3.0), radius: 2.0, height: 14.0, group: Some(WIND), on: false }],
        boss: Some(Boss::new(Place::Crystal, v(163.0, 1.7, 0.0), 1.4, 2700.0)),
        ..floor.clone()
    };
    // 유리 상자의 뚜껑. 날던 2P가 빠지면 나올 수 없다. 저장이 벽을 순서로 가리키므로 맨 뒤에 둔다.
    l.wall(case + v(-1.9, 7.3, -2.0), case + v(1.9, 7.5, 1.9), Look::Barrier);
    l
}

/// 반짝의 동작. 그림도 이 번호를 본다.
pub mod act {
    pub const VANISH: u32 = 0;
    pub const PETALS: u32 = 1;
    pub const RAIN: u32 = 2;
    pub const DANCE: u32 = 3;
    /// 가짜 둘과 함께 나타난다.
    pub const TRICK: u32 = 4;
    /// 거울 둘을 세워 스스로를 지킨다.
    pub const MIRROR: u32 = 5;
    /// 꽃봉오리로 사람을 문다.
    pub const BUDS: u32 = 6;
    /// 사람을 따라오다 멎는 광선. 수정 기둥이 받으면 깨지며 여왕에게 날아간다.
    pub const BEAM: u32 = 7;
    /// 한 칸을 비운 빛의 격자가 가로와 세로로 번갈아 켜진다.
    pub const PRISM: u32 = 8;
    /// 바닥에서 수정 창이 줄지어 솟는다. 비는 줄이 옮겨 간다.
    pub const SPEAR: u32 = 9;
    /// 무대 가운데서 돌며 몸에서 뻗은 빛줄기를 함께 돌린다.
    pub const CAROUSEL: u32 = 10;
}

/// 단계마다 도는 동작. 새로 배울 것이 맨 앞에 온다. 비틀거리게 할 수 있는 광선과 춤은 잇달아 두지 않는다.
pub(crate) const PHASES: [&[Beat]; 10] = [
    // 광선과 수정 기둥, 수정 창
    &[&[(act::BEAM, 1)], &[(act::SPEAR, 1)], &[(act::PETALS, 2)], &[(act::BEAM, 2)], &[(act::RAIN, 2), (act::SPEAR, 1)], &[(act::BEAM, 1), (act::PETALS, 1)], &[(act::SPEAR, 2)]],
    // 날아올라 춤춘다. 쏴서 떨어뜨린다.
    &[&[(act::DANCE, 1)], &[(act::SPEAR, 2)], &[(act::BEAM, 2), (act::RAIN, 1)], &[(act::PETALS, 2)], &[(act::DANCE, 2)], &[(act::RAIN, 2), (act::SPEAR, 1)]],
    // 빛의 격자
    &[&[(act::PRISM, 1)], &[(act::SPEAR, 2), (act::PETALS, 1)], &[(act::DANCE, 1), (act::RAIN, 1)], &[(act::PRISM, 2)], &[(act::BEAM, 2), (act::PETALS, 1)], &[(act::PRISM, 1), (act::RAIN, 1)]],
    // 가짜 둘
    &[&[(act::TRICK, 1)], &[(act::PRISM, 2), (act::RAIN, 1)], &[(act::DANCE, 2)], &[(act::TRICK, 1), (act::PETALS, 1)], &[(act::BEAM, 2), (act::SPEAR, 1)], &[(act::SPEAR, 2)]],
    // 도는 빛
    &[&[(act::CAROUSEL, 1)], &[(act::SPEAR, 2), (act::RAIN, 1)], &[(act::TRICK, 1), (act::PETALS, 2)], &[(act::DANCE, 2), (act::PETALS, 1)], &[(act::CAROUSEL, 1), (act::RAIN, 1)], &[(act::BEAM, 2)]],
    // 봉오리와 자리를 바꾸는 가짜
    &[&[(act::BUDS, 1)], &[(act::TRICK, 2)], &[(act::DANCE, 2), (act::RAIN, 1)], &[(act::CAROUSEL, 1), (act::BUDS, 1)], &[(act::BEAM, 2), (act::BUDS, 1)], &[(act::PRISM, 2), (act::PETALS, 1)]],
    // 떠 있다가 내리꽂는 꽃잎, 거꾸로 도는 빛
    &[&[(act::PETALS, 3)], &[(act::CAROUSEL, 2), (act::RAIN, 1)], &[(act::DANCE, 2), (act::PETALS, 1)], &[(act::SPEAR, 3)], &[(act::TRICK, 2), (act::BUDS, 1)]],
    // 두 갈래 광선이 격자와 겹친다
    &[&[(act::BEAM, 3), (act::PRISM, 1)], &[(act::SPEAR, 3), (act::BUDS, 1)], &[(act::DANCE, 3)], &[(act::CAROUSEL, 2)], &[(act::TRICK, 2)]],
    // 가짜도 꽃잎을 뿌린다
    &[&[(act::TRICK, 3)], &[(act::PRISM, 3)], &[(act::DANCE, 3), (act::RAIN, 1)], &[(act::CAROUSEL, 2), (act::PETALS, 1)], &[(act::BEAM, 3)]],
    // 모두 겹친다
    &[&[(act::CAROUSEL, 3), (act::PETALS, 1)], &[(act::TRICK, 3), (act::PRISM, 1)], &[(act::DANCE, 3), (act::RAIN, 1), (act::BUDS, 1)], &[(act::RAIN, 3)]],
];

/// 읽고 해야 할 것이 많은 만큼의 무게.
#[cfg(test)]
pub(crate) fn weight(act: u32) -> f32 {
    match act {
        act::PETALS | act::RAIN | act::BUDS => 1.5,
        act::BEAM | act::SPEAR => 2.0,
        act::DANCE | act::PRISM => 2.5,
        _ => 3.0,
    }
}

/// 가짜가 나타나 있는 가장 긴 틱.
const TRICK_LIFE: u32 = 700;
/// 세기마다 자리를 바꾸는 횟수와 한 번에 걸리는 틱. 그 앞에 진짜를 보여 주는 틱.
const SHUFFLES: [(u32, u32); 3] = [(0, 1), (3, 46), (5, 38)];
const SHOW: u32 = 60;
/// 건드린 가짜가 부풀다가 터질 때까지의 틱.
pub const SWELL: u32 = 45;
const PILLAR_LIFE: u32 = 480;
pub(crate) const PILLAR: f32 = 1.0;
pub(crate) const PILLAR_HP: f32 = 5.0;
/// 수정이 되어 남는 비의 크기. 다른 비보다 크다.
pub(crate) const SEED: f32 = 1.15;
const SHARDS: f32 = 45.0;
/// 꽃잎이 바닥을 스치듯 나는 높이.
const SKIM: f32 = 0.9;
/// 휘는 꽃잎의 초당 빠르기와 초당 휘는 각도.
const CURVE: (f32, f32) = (7.5, 0.6);
/// 빛줄기의 높이. 한 번 뛰면 넘는다.
const LOW_LIGHT: f32 = 0.7;
/// 사람을 겨누는 광선의 굵기. 다른 빛줄기와 이것으로 가린다. 켜지기 전 멎어 있는 틱과, 기둥이 깨지기까지 받아야 하는 틱.
const AIMED: f32 = 0.42;
const LOCK: u32 = 36;
const CHARGE: u32 = 20;
/// 춤추며 오가는 폭과 높이, 떨어뜨릴 때까지 맞혀야 하는 피해.
const WALTZ: (f32, f32) = (8.0, 3.8);
const GRIP: [f32; 3] = [100.0, 120.0, 140.0];
/// 비틀거리는 가장 긴 틱.
const DAZE: u32 = 100;
/// 세기마다 한 번 건너가는 틱, 건너가는 횟수, 물결의 수와 빠르기.
const PASS: [(u32, u32, u32, f32); 3] = [(130, 3, 1, 7.0), (210, 2, 2, 8.0), (210, 3, 2, 9.5)];
/// 물결이 나갈 자리를 바닥에 알리는 틱과 물결 사이의 틱.
const SWEEP: u32 = 44;
const AGAIN: u32 = 80;
const MIRROR_LIFE: u32 = 1200;
const MIRROR_HP: f32 = 5.0;
/// 거울 하나가 멈춰 있는 틱. 둘이면 이 안에 다른 사람이 나머지를 멈춘다.
pub const MIRROR_STOP: u32 = 180;
const MIRROR_STOP_SOLO: u32 = 720;
const MIRROR_DAZE: u32 = 240;
/// 봉오리가 다물리기 시작하는 틱과 헛물고 시드는 틱.
pub const BITE: u32 = 60;
pub const WILT: u32 = 74;
const HOLD: u32 = 150;
const HOLD_SOLO: u32 = 72;

/// 사라졌다가 다시 나타나는 틱. 뒤로 갈수록 서두른다.
pub fn blink(b: &Boss) -> u32 {
    b.pause()
}

fn beats(b: &Boss) -> &'static [Beat] {
    PHASES[b.phase.min(9) as usize]
}

/// 이번에 나타나서 할 동작.
fn next(b: &Boss) -> u32 {
    let beats = beats(b);
    beats[b.beat as usize % beats.len()][0].0
}

/// 이번에 사라지면 나타날 자리. 미리 반짝여서 알린다. 여럿이면 하나만 진짜다. 화면을 가리지 않게 남쪽 끝은 비운다.
pub fn spots(b: &Boss) -> Vec<Vec3> {
    let spots = [(-4.5, -2.5), (4.5, 0.5), (0.0, -4.0), (-5.0, 1.0), (5.0, -2.5)];
    let all: &[(f32, f32)] = match next(b) {
        act::TRICK => &[(-4.6, -0.5), (0.0, -2.6), (4.6, -0.5)],
        act::CAROUSEL => &[(0.0, -0.5)],
        _ => &spots[(b.round / 2) as usize % spots.len()..][..1],
    };
    all.iter().map(|&(x, z)| b.home + Vec3::new(x, 0.0, z)).collect()
}

/// 진짜의 왕관이 반짝이는 때. 자리를 바꾸기 시작하면 꺼지고, 그다음은 눈으로 쫓아야 한다.
pub fn tell(b: &Boss) -> bool {
    b.act == act::TRICK && (b.level < 2 || b.ticks < SHOW)
}

/// 자리를 다 바꾼 뒤의 틱. 꽃잎을 뿌리려고 빛나는 때도 이것으로 센다.
pub fn settled(b: &Boss) -> Option<u32> {
    let (count, long) = SHUFFLES[b.level as usize - 1];
    b.ticks.checked_sub(SHOW + count * (long + 10))
}

/// 춤추며 이번에 보낼 물결의 자리, 초당 가는 쪽, 양쪽으로 뻗은 만큼, 나갈 때가 가까운 정도. 바닥의 표시도 이것을 본다.
pub fn sweep(b: &Boss) -> Option<(Vec3, Vec3, Vec3, f32)> {
    let (long, passes, waves, speed) = PASS[b.level as usize - 1];
    let t = b.ticks.checked_sub(30).filter(|t| b.act == act::DANCE && *t < long * passes)?;
    let (pass, t) = (t / long, t % long);
    let n = (0..waves).find(|n| (1..=SWEEP).contains(&(t + SWEEP).saturating_sub(100 + n * AGAIN)))?;
    let side = side(b, pass);
    // 센 물결은 비스듬히 온다. 더 기울이면 무대 끝에서 두 물결 사이에 내려설 틈이 없다.
    let lean = Quat::from_rotation_y(if b.level == 3 { 0.15 - 0.3 * n as f32 } else { 0.0 });
    let near = (t + SWEEP - 100 - n * AGAIN) as f32 / SWEEP as f32;
    Some((b.home.with_y(0.0) + Vec3::X * side * WALTZ.0, lean * Vec3::X * -side * speed, lean * Vec3::Z * 7.5, near))
}

/// 춤추며 `pass`번째로 서는 쪽.
fn side(b: &Boss, pass: u32) -> f32 {
    // `beat`은 단계가 바뀌면 0이 되어 춤추는 도중에 알린 쪽이 뒤집힌다.
    if (b.round / 2 + pass).is_multiple_of(2) { 1.0 } else { -1.0 }
}

/// `from`에서 `at` 쪽으로 꽃잎을 부채로 뿌린다.
pub(crate) fn fan(a: &mut Arena, from: Vec3, at: Vec3, count: u32, speed: f32) {
    let way = (at - from).with_y(0.0).normalize_or(Vec3::Z);
    for n in 0..count {
        let turn = (n as f32 - (count - 1) as f32 / 2.0) * 0.36;
        a.orb(from.with_y(0.9), Quat::from_rotation_y(turn) * way * speed, 0.45);
    }
}

/// 휘어 날아 `at`에 닿는 꽃잎. `side`가 어느 쪽으로 도는지다.
fn curl(a: &mut Arena, from: Vec3, at: Vec3, side: f32) {
    let (speed, bend) = CURVE;
    let to = (at - from).with_y(0.0);
    // 닿을 때까지 휘는 만큼 미리 틀어 겨눈다.
    let lead = side * bend * to.length() / speed / 2.0;
    a.orb(from.with_y(SKIM), Quat::from_rotation_y(-lead) * to.normalize_or(Vec3::Z) * speed, 0.45);
    if let Some(h) = a.hazards.last_mut() {
        h.turn = side * bend;
    }
}

/// `at`에 떠 있다가 `wait`틱 뒤 사람에게 내리꽂는 꽃잎.
fn hover(a: &mut Arena, at: Vec3, wait: u32) {
    a.orb(at, Vec3::ZERO, 0.45);
    if let Some(h) = a.hazards.last_mut() {
        h.wait = wait;
    }
}

/// 사람마다 돌아가며 발밑에 봉오리를 심는다. 이미 봉오리 위에 있거나 물린 사람은 건너뛴다.
pub(crate) fn bud(a: &mut Arena, n: u32) {
    let near = |at: Vec3| a.props.iter().any(|p| p.kind == PropKind::Bud && (p.pos - at).with_y(0.0).length() < p.size + RADIUS + 0.3);
    let free: Vec<Vec3> = a.prey.iter().copied().filter(|&at| !near(at)).collect();
    if !free.is_empty() {
        a.prop(PropKind::Bud, free[n as usize % free.len()].with_y(0.5), 0.9, 1.0, WILT);
    }
}

/// 큰 비는 떨어진 자리에 기둥으로 남는다.
pub(crate) fn land(a: &mut Arena) {
    a.land(PropKind::Pillar, 3, PILLAR_LIFE);
}

/// 비틀거리면 부린 재주가 모두 꺼지고 바닥으로 내려온다. 정신이 들면 하던 공격을 그만두고 사라진다.
pub(crate) fn slump(b: &mut Boss, a: &mut Arena) {
    // 떨어진 한 번에 한 단계가 다 지나가지 않게 금방 정신을 차린다.
    b.dazed = b.dazed.min(DAZE);
    a.hazards.clear();
    b.over.clear();
    // 기둥에 맞아 떨어져도 격추할 수 있는 채로 남지 않는다.
    b.fly(0.0);
    // 진짜만 내려오면 들키므로 가짜도 함께 내려온다.
    let fall = |y: f32| (b.home.y - y) * 0.12;
    a.props.iter_mut().filter(|p| p.kind == PropKind::Double).for_each(|p| p.vel = Vec3::Y * fall(p.pos.y) / DT);
    b.pos.y += fall(b.pos.y);
    if b.dazed == 1 && b.act != act::VANISH {
        b.act(act::VANISH);
    }
}

pub(crate) fn mirror(a: &mut Arena, x: f32) {
    a.prop(PropKind::Mirror, Vec3::new(x, 1.3, 0.0), 1.2, MIRROR_HP, MIRROR_LIFE);
}

/// 이미 나온 꽃잎과 광선을 한 틱 보낸다. 휘고, 떠 있다가 내리꽂고, 사람을 따라간다.
fn glow(b: &mut Boss, a: &mut Arena) {
    let prey = a.prey.clone();
    for (n, h) in a.hazards.iter_mut().filter(|h| h.kind == HazardKind::Orb).enumerate() {
        h.vel = Quat::from_rotation_y(h.turn * DT) * h.vel;
        if h.wait > 0 && h.ticks == h.wait {
            h.vel = (prey[n % prey.len()].with_y(SKIM) - h.pos).normalize_or(Vec3::NEG_Y) * 10.0;
        }
        if h.pos.y <= SKIM {
            h.vel.y = 0.0;
        }
    }
    let nearest = a.nearest(b.pos);
    for (n, h) in a.hazards.iter_mut().filter(|h| h.size == AIMED && h.ticks + LOCK < h.wait).enumerate() {
        // 둘째 갈래는 동료를 겨누고, 혼자면 옆에서 조여 온다.
        let friend = prey.iter().copied().find(|&p| p != nearest);
        let (at, turn) = if n == 0 { (nearest, 0.0) } else { (friend.unwrap_or(nearest), if friend.is_some() { 0.0 } else { 0.45 }) };
        h.way = Quat::from_rotation_y(turn) * (at - h.pos).with_y(0.0).normalize_or(Vec3::Z) * h.way.length();
    }
    // 켜진 광선을 받은 기둥은 빛이 차오르다 깨져 여왕에게 날아간다.
    let live: Vec<Vec3> = a.hazards.iter().filter(|h| h.size == AIMED && h.ticks >= h.wait && h.reach < 1.0).map(|h| h.pos + h.way * h.reach).collect();
    let mut broke = false;
    for p in a.props.iter_mut().filter(|p| p.kind == PropKind::Pillar && p.flung.is_none()) {
        if live.iter().any(|end| (*end - p.pos).with_y(0.0).length() < p.size) {
            p.down += 2;
            if p.down >= CHARGE {
                p.flung = Some(SHARDS);
                broke = true;
            }
        }
    }
    if broke {
        // 깨진 기둥이 빛을 가져가 뒤에 숨은 사람이 다치지 않는다.
        a.hazards.retain(|h| h.size != AIMED);
    }
}

/// 선 기둥이 모자라면 `spots`에 채워 심는다. 광선을 쓰는 동작에는 늘 가릴 곳이 있다.
fn plant(a: &mut Arena, spots: &[Vec3]) {
    for &at in &spots[a.count(PropKind::Pillar).min(spots.len())..] {
        a.rock(at.clamp(Vec3::new(a.west + 2.5, 0.0, -4.5), Vec3::new(a.east - 2.5, 0.0, 4.5)), SEED, 30);
    }
}

/// 무대에서 벌이는 동작의 한 틱. 몸으로 해도, 다른 동작에 겹쳐도 같다. 끝났으면 `true`.
fn cast(b: &Boss, a: &mut Arena, act: u32, level: u32, t: u32) -> bool {
    let prey = a.nearest(b.pos);
    let n = level as usize - 1;
    let (wide, flip) = (a.east - a.west, b.beat.is_multiple_of(2));
    match act {
        act::PETALS if level == 1 => {
            // 양쪽으로 번갈아 휘는 줄기
            if t > 40 && t <= 140 && t.is_multiple_of(10) {
                curl(a, b.pos, prey, if t % 80 < 40 { 1.0 } else { -1.0 });
            }
            t > 180
        }
        act::PETALS if level == 2 => {
            // 한쪽 끝에서 내려와 물결치며 건너가는 띠
            if t >= 30 && t < 30 + 14 * 14 && (t - 30).is_multiple_of(14) {
                let (from, way) = if flip { (a.west + 0.8, 1.0) } else { (a.east - 0.8, -1.0) };
                a.orb(Vec3::new(from, 4.8, ((t - 30) as f32 / 26.0).sin() * 5.0), Vec3::new(way * 6.2, -7.0, 0.0), 0.45);
            }
            t > 300
        }
        act::PETALS => {
            // 머리 위에 부채로 떠 있다가 하나씩 내리꽂는다.
            if t > 10 && t <= 60 && t.is_multiple_of(5) {
                let k = t / 5 - 3;
                let turn = PI * (k as f32 + 0.5) / 10.0;
                hover(a, b.pos.with_y(4.2) + Vec3::new(turn.cos() * 3.4, turn.sin() * 1.8, 0.0), 60 + k * 9);
            }
            t > 240
        }
        act::RAIN => {
            let (every, count) = [(20, 6), (18, 7), (15, 8)][n];
            if t > 30 && t <= 30 + every * count && (t - 30).is_multiple_of(every) {
                let k = (t - 30) / every;
                // 센 비는 모두를 쫓는다.
                let chased = if level == 3 { a.prey.clone() } else { vec![prey] };
                chased.into_iter().for_each(|at| a.rock(at, 0.9, 52));
                // 달아날 길 하나는 늘 남도록 쫓는 비 말고는 한 줄로만 내린다.
                let size = if k % 3 == 2 { SEED } else { 0.9 };
                let z = if flip != (level > 1 && k % 2 == 0) { 3.5 } else { -3.5 };
                a.rock(Vec3::new(a.west + 2.5 + k as f32 * (wide - 5.6) / 6.0 % (wide - 5.0), 0.0, z), size, 52);
            }
            t > 60 + every * count
        }
        act::BUDS => {
            let (every, count) = [(80, 2), (70, 3), (62, 4)][n];
            if t % every == 20 && t < every * count + 20 {
                bud(a, t / every);
            }
            t > every * count + 50
        }
        act::BEAM => {
            let shots = [2, 3, 2][n];
            if t == 1 {
                // 사람과 여왕 사이에서 조금 비켜난 곳. 그 뒤로 돌아가면 광선을 꾈 수 있다.
                let to = (prey - b.pos).with_y(0.0);
                let far = to.length().max(5.5) * 0.55;
                let way = to.normalize_or(Vec3::NEG_X);
                let off = way.cross(Vec3::Y) * 2.4;
                plant(a, &[b.pos + way * far + if prey.z * off.z > 0.0 { -off } else { off }]);
            }
            if t % 145 == 50 && t < 145 * shots {
                for _ in 0..if level == 3 { 2 } else { 1 } {
                    a.beam(b.pos.with_y(LOW_LIGHT), (prey - b.pos).with_y(0.0).normalize_or(Vec3::Z) * wide, 0.0, 78, 118);
                    if let Some(h) = a.hazards.last_mut() {
                        h.size = AIMED;
                    }
                }
            }
            t > 145 * shots + 30
        }
        act::PRISM => {
            let (waves, wait) = [(2, 64), (3, 58), (4, 52)][n];
            let every = wait + 34;
            if t % every == 10 && t < every * waves {
                let k = t / every;
                if k.is_multiple_of(2) == flip {
                    for lane in (0..6).filter(|&lane| lane != (k * 2 + b.beat) % 6) {
                        a.beam(Vec3::new(a.west + 0.2, LOW_LIGHT, lane as f32 * 2.2 - 5.5), Vec3::X * (wide - 0.4), 0.0, wait, wait + 20);
                    }
                } else {
                    // 빈칸은 사람에게서 한 칸 옆이다.
                    let gap = ((prey.x - a.west - 1.7) / 2.6).round() as i32 + if flip { 1 } else { -1 };
                    for lane in (0..((wide - 1.7) / 2.6) as i32 + 1).filter(|&lane| lane != gap) {
                        a.beam(Vec3::new(a.west + 1.7 + lane as f32 * 2.6, LOW_LIGHT, -6.6), Vec3::Z * 13.2, 0.0, wait, wait + 20);
                    }
                }
            }
            t > every * waves + 10
        }
        act::SPEAR => {
            let every = [17, 15, 13][n];
            let rows = ((wide - 3.0) / 2.6) as u32 + 1;
            if t > 10 && (t - 10).is_multiple_of(every) && (t - 10) / every <= rows {
                let row = (t - 10) / every - 1;
                // 비는 줄은 한 칸씩 오간다. 센 창은 양쪽 끝에서 함께 온다.
                let safe = [0, 1, 2, 3, 2, 1][((row / 2 + b.beat) % 6) as usize];
                for east in [false, true].into_iter().filter(|&east| level == 3 || east != flip) {
                    let along = 1.8 + row as f32 * 2.6;
                    let x = if east { a.east - along } else { a.west + along };
                    for lane in (0..4).filter(|&lane| lane != safe && (level > 1 || lane != (safe + 1) % 4)) {
                        a.beam(Vec3::new(x, 0.0, lane as f32 * 3.3 - 4.95), Vec3::Y * 2.2, 0.0, 50, 68);
                        if let Some(h) = a.hazards.last_mut() {
                            h.size = 0.7;
                        }
                    }
                }
            }
            t > 80 + every * rows
        }
        _ => true,
    }
}

/// 두 갈래에서 네 갈래의 빛을 함께 돌린다. 센 빛은 도중에 멎었다가 거꾸로 돈다.
fn carousel(b: &mut Boss, a: &mut Arena, prey: Vec3) -> bool {
    let (count, speed, long) = [(2, 0.5, 210), (3, 0.5, 300), (4, 0.5, 340)][b.level as usize - 1];
    let t = b.ticks;
    if t == 1 {
        plant(a, &[b.home + Vec3::new(-5.5, 0.0, 2.6), b.home + Vec3::new(5.5, 0.0, 2.6)]);
    }
    if t == 20 {
        let to = (prey - b.pos).with_y(0.0).normalize_or(Vec3::Z) * 15.0;
        for n in 0..count {
            // 사람은 두 갈래의 한가운데에서 시작한다.
            let turn = Quat::from_rotation_y((n as f32 + 0.5) * TAU / count as f32);
            a.beam(b.pos.with_y(LOW_LIGHT), turn * to, speed, 66, 66 + long);
        }
    }
    let half = 86 + long / 2;
    let turn = match t {
        _ if b.level == 1 || t < half => speed,
        _ if t < half + 40 => 0.0,
        _ => -speed,
    };
    let at = b.pos;
    for h in a.hazards.iter_mut().filter(|h| h.kind == HazardKind::Beam && (h.pos - at).with_y(0.0).length() < 0.1) {
        h.turn = turn;
    }
    let spin = t as f32 * 0.1;
    b.facing = Vec3::new(spin.cos(), 0.0, spin.sin());
    t > 100 + long
}

/// 가짜와 자리를 바꾸고, 다 바꾸면 꽃잎을 뿌린다. 가짜를 다 없애거나 때가 되면 끝난다.
fn trick(b: &mut Boss, a: &mut Arena, prey: Vec3) -> bool {
    if b.level < 2 {
        b.face(prey);
    } else {
        // 가짜처럼 화면 쪽만 봐서 몸을 돌린 쪽으로 들키지 않는다.
        b.facing = Vec3::Z;
    }
    let (count, long) = SHUFFLES[b.level as usize - 1];
    let every = long + 10;
    let since = b.ticks.saturating_sub(SHOW);
    let (k, s) = (since / every, since % every);
    let swap = b.ticks > SHOW && k < count && (1..=long).contains(&s);
    let rise = if swap { (s as f32 / long as f32 * PI).sin() * 2.8 } else { 0.0 };
    let double = |p: &&mut Prop| p.kind == PropKind::Double;
    if swap && s == 1 {
        // 짝은 처음에 한 번만 고른다. 도중에 맞거나 가짜가 터지거나 싸우던 사람이 쓰러져도 바뀌지 않는다.
        let live = a.props.iter().filter(|p| p.kind == PropKind::Double && p.hp > 0.0).count().max(1);
        let pick = (k + b.hp as u32) as usize % live;
        a.props.iter_mut().filter(double).for_each(|p| p.down = 0);
        a.props.iter_mut().filter(double).filter(|p| p.hp > 0.0).skip(pick).take(1).for_each(|p| p.down = TRICK_LIFE);
    }
    b.pos.y = b.home.y;
    for p in a.props.iter_mut().filter(double) {
        p.vel = Vec3::ZERO;
        if swap && p.down > 0 {
            // 머리 위로 떠올라 서로의 둘레를 반 바퀴 돈다.
            let middle = (p.pos + b.pos).with_y(0.0) / 2.0;
            let turn = Quat::from_rotation_y(PI / long as f32);
            let to = middle + turn * (p.pos.with_y(0.0) - middle);
            p.vel = (to.with_y(b.home.y + rise) - p.pos) / DT;
            b.pos = (middle + turn * (b.pos.with_y(0.0) - middle)).with_y(b.home.y + rise);
        }
    }
    let doubles = a.count(PropKind::Double);
    let calm = settled(b);
    if calm.is_some_and(|t| t % 90 == 70) {
        // 진짜의 꽃잎은 양쪽에서 휘어 와 만난다.
        [1.0, -1.0].into_iter().for_each(|side| curl(a, b.pos, prey, side));
    }
    if b.level == 3 && calm.is_some_and(|t| t % 90 == 30) {
        // 센 속임수에서는 가짜도 머리 위에 한 장을 띄웠다가 진짜와 함께 내리꽂는다.
        let fakes: Vec<Vec3> = a.props.iter().filter(|p| p.kind == PropKind::Double && p.hp > 0.0).map(|p| p.pos).collect();
        fakes.into_iter().for_each(|at| hover(a, at.with_y(4.2), 40));
    }
    let done = calm.is_some_and(|t| t > 280) || b.ticks > SHOW && doubles == 0;
    if done {
        a.props.iter_mut().filter(|p| p.kind == PropKind::Double).for_each(|p| p.life = 0);
    }
    done
}

/// 날아올라 양쪽을 오가며 물결을 보낸다. 다 추거나 맞아 떨어질 때까지다.
fn waltz(b: &mut Boss, a: &mut Arena) -> bool {
    let (long, passes, ..) = PASS[b.level as usize - 1];
    if b.ticks == 20 {
        b.fly(GRIP[b.level as usize - 1]);
    }
    let spin = b.ticks as f32 * 0.2;
    b.facing = Vec3::new(spin.cos(), 0.0, spin.sin());
    let pass = (b.ticks.saturating_sub(30) / long).min(passes - 1);
    let goal = b.home + Vec3::new(side(b, pass) * WALTZ.0, WALTZ.1 + (b.ticks as f32 * 0.07).sin() * 0.2, -1.0);
    b.pos.y += (goal.y - b.pos.y) * 0.08;
    b.pos = b.pos.move_towards(goal.with_y(b.pos.y), 0.24);
    if let Some((at, vel, half, near)) = sweep(b)
        && near >= 1.0
    {
        a.wave(at, vel, half);
    }
    let done = b.ticks > 30 + long * passes;
    if done {
        b.fly(0.0);
    }
    done
}

/// 자리를 옮길 때마다 단계의 동작을 차례로 쓴다. 앞에서 만든 것이 남아 다음 동작과 겹친다.
pub(crate) fn attack(b: &mut Boss, a: &mut Arena) {
    let prey = a.nearest(b.pos);
    land(a);
    glow(b, a);
    let burst: Vec<Vec3> = a.props.iter().filter(|p| p.kind == PropKind::Double && p.hp <= 0.0 && p.ticks + 1 == p.life).map(|p| p.pos).collect();
    for at in burst {
        let to = a.nearest(at);
        fan(a, at, to, 4, 7.0);
    }
    for l in b.layers() {
        if cast(b, a, l.act, l.level, l.ticks) {
            b.over.retain(|o| o.act != l.act);
        }
    }
    let done = match b.act {
        act::VANISH => {
            b.face(prey);
            let gone = blink(b);
            if b.ticks == 1 {
                // 비틀거려 속임수가 끊겨도 가짜가 남아 다음 자리와 겹치지 않게 한다.
                a.props.iter_mut().filter(|p| p.kind == PropKind::Double).for_each(|p| p.life = 0);
            }
            if b.ticks < gone {
                // 사라지는 동안 단계가 바뀌면 알린 자리와 나타날 자리가 달라진다.
                b.shield = b.shield.max(2);
            }
            if b.ticks == gone {
                let mut spots = spots(b);
                // 차례가 정해져 있으면 두 번째 싸움부터는 보지 않고도 안다.
                b.pos = spots.swap_remove((b.hp * 7.0) as usize % spots.len());
                // 사이를 가로지르지 않고 새 자리에서 피어난다.
                b.prev_pos = b.pos;
                for at in spots {
                    // 남은 체력이 같아야 화난 얼굴까지 닮는다.
                    a.prop(PropKind::Double, at, 1.2, b.hp / b.max, TRICK_LIFE);
                }
            }
            if b.ticks > gone + 25 {
                b.begin(beats(b));
            }
            false
        }
        act::DANCE => waltz(b, a),
        act::TRICK => trick(b, a, prey),
        act::CAROUSEL => carousel(b, a, prey),
        act => {
            b.face(prey);
            cast(b, a, act, b.level, b.ticks)
        }
    };
    // 단계가 바뀌면 하던 것을 접고 새 동작부터 보인다. 날고 있으면 떨어뜨릴 때까지 기다려 준다.
    let stale = b.beat == 0 && !matches!(b.act, act::VANISH | act::DANCE);
    if stale {
        b.over.clear();
        a.hazards.retain(|h| h.kind != HazardKind::Beam);
    }
    // 겹친 것이 다 끝나야 자리를 옮긴다.
    if stale || done && b.over.is_empty() {
        b.act(act::VANISH);
    }
    // 높은 데서 끝났으면 그대로 사라져 밑에 선 사람을 덮치지 않는다.
    if !matches!(b.act, act::DANCE | act::TRICK) && !(b.act == act::VANISH && b.ticks < blink(b) && b.pos.y > b.home.y + 0.5) {
        let high = b.home.y + (b.ticks as f32 * 0.07).sin() * 0.15 + if b.act == act::RAIN { 1.0 } else { 0.0 };
        b.pos.y += (high - b.pos.y) * 0.1;
    }
}

/// 물건을 건드렸을 때. 건드린 사람이 다치면 `true`.
pub(crate) fn touch(b: &mut Boss, a: &mut Arena, n: usize, how: Touch, who: usize) -> bool {
    let solo = a.solo;
    let p = &mut a.props[n];
    let body = matches!(how, Touch::Dash | Touch::Hook | Touch::Pound);
    match (p.kind, how) {
        (PropKind::Pillar, Touch::Dash | Touch::Pound) => p.flung = Some(SHARDS),
        (PropKind::Pillar, Touch::Bubble(_, element)) => {
            p.hp -= if element == Some(Element::Fire) { PILLAR_HP } else { 1.0 };
            if p.hp <= 0.0 {
                p.life = 0;
            }
        }
        (PropKind::Double, _) if p.hp > 0.0 => (p.hp, p.life) = (0.0, p.ticks + SWELL),
        (PropKind::Mirror, _) if body || matches!(how, Touch::Bubble(..)) && p.down == 0 => {
            p.hp -= if body { MIRROR_HP } else { 1.0 };
            if p.hp <= 0.0 {
                (p.hp, p.down) = (MIRROR_HP, if solo { MIRROR_STOP_SOLO } else { MIRROR_STOP });
            }
            a.unlock(b, MIRROR_DAZE);
        }
        (PropKind::Bud, _) => match p.holds {
            // 물린 사람이 미리 불어 둔 방울로는 열리지 않는다.
            Some(held) => {
                if held != who && (body || matches!(how, Touch::Bubble(..))) {
                    p.life = 0;
                }
            }
            None if !body && p.ticks >= BITE => {
                // 혼자면 구해 줄 사람이 없어 곧 저절로 열린다.
                (p.holds, p.life) = (Some(who), p.ticks + if solo { HOLD_SOLO } else { HOLD });
                p.hp = if solo { 0.0 } else { 1.0 };
            }
            _ => {}
        },
        _ => {}
    }
    false
}

/// 자동 입력이 싸우며 풀 장치. 갈 자리와, 그쪽으로 쏘기만 하면 되는지.
pub(crate) fn aid(w: &World, i: usize, boss: &Boss) -> Option<(Vec3, bool)> {
    let (p, floor) = (w.players[i].as_ref()?, w.level.floor.as_ref()?);
    let of = |kind| floor.props.iter().filter(move |q| q.kind == kind);
    if let Some(bud) = of(PropKind::Bud).find(|q| q.holds.is_some_and(|held| held != i)) {
        return Some((bud.pos, true));
    }
    let away = |q: &Prop| (p.pos - q.pos).with_y(0.0);
    if boss.kind == Place::Crystal {
        // 겨누는 광선은 기둥 뒤에서 받고, 곧 켜질 빛에서는 비킨다.
        let aimed = floor.hazards.iter().find(|h| h.size == AIMED);
        if let Some(pillar) = of(PropKind::Pillar).find(|q| aimed.is_some() && q.flung.is_none() && (q.pos - boss.pos).with_y(0.0).length() > 2.5) {
            return Some((pillar.pos + (pillar.pos - boss.pos).with_y(0.0).normalize_or(Vec3::Z) * 2.2, false));
        }
        // 여왕이 피어날 자리에서도 물러난다.
        let bloom = if boss.act == act::VANISH && boss.ticks < blink(boss) { spots(boss) } else { vec![] };
        if let Some(at) = bloom.into_iter().find(|&at| (p.pos - at).with_y(0.0).length() < 3.5) {
            return Some((p.pos + (p.pos - at).with_y(0.0).normalize_or(Vec3::Z) * 3.0, false));
        }
        let near = floor.hazards.iter().filter(|h| h.kind == HazardKind::Beam && h.turn == 0.0 && h.ticks < h.life).map(|h| (h.gap(p.pos).with_y(0.0), h.size + 0.9));
        if let Some((gap, _)) = near.filter(|(gap, wide)| gap.length() < *wide).min_by(|a, b| a.0.length().total_cmp(&b.0.length())) {
            return Some((p.pos + gap.normalize_or(Vec3::Z) * 2.0, false));
        }
    }
    if let Some(bud) = of(PropKind::Bud).find(|q| q.holds.is_none() && away(q).length() < 2.4) {
        return Some((p.pos + away(bud).normalize_or((boss.home - p.pos).with_y(0.0).normalize_or(Vec3::Z)) * 3.0, false));
    }
    // 둘이면 하나씩 맡고, 혼자면 가까운 것부터 멈춘다.
    let far = |q: &Prop| if w.solo() { away(q).length() } else if (q.pos.x > boss.home.x) == (i == 1) { 0.0 } else { 100.0 };
    let mirror = of(PropKind::Mirror).min_by(|a, b| (a.down > 0, far(a)).partial_cmp(&(b.down > 0, far(b))).unwrap())?;
    (mirror.down == 0).then_some((mirror.pos, true))
}

/// 지금 해야 할 일. 화면 아래에 뜬다.
pub(crate) fn hint(b: &Boss, props: &[Prop]) -> Option<&'static str> {
    let any = |kind, is: fn(&Prop) -> bool| props.iter().any(|p| p.kind == kind && is(p));
    let held = |p: &&Prop| p.kind == PropKind::Bud && p.holds.is_some();
    if props.iter().filter(held).count() == 1 && props.iter().any(|p| held(&p) && p.hp > 0.0) {
        Some("봉오리를 쏴 동료를 구하라")
    } else if any(PropKind::Bud, |p| p.holds.is_some()) {
        Some("물렸다! 곧 저절로 열린다")
    } else if any(PropKind::Bud, |p| p.holds.is_none()) {
        Some("봉오리가 다물기 전에 비켜라")
    } else if any(PropKind::Mirror, |p| p.down > 0) {
        Some("남은 거울도 어서 멈춰라")
    } else if any(PropKind::Mirror, |_| true) {
        Some("양쪽 끝의 빛나는 거울을 멈춰라")
    } else if b.act == act::TRICK {
        Some(if b.level < 2 { "왕관이 반짝이는 여왕이 진짜다" } else { "바뀌는 자리를 쫓아 진짜를 쳐라" })
    } else if b.kind == Place::Crystal && b.grip > 0.0 {
        Some("춤추는 여왕을 쏴 떨어뜨려라")
    } else if b.kind == Place::Crystal && b.act == act::BEAM && any(PropKind::Pillar, |p| p.flung.is_none()) {
        Some("기둥 뒤로 가 광선을 꾀어라")
    } else if b.kind == Place::Crystal && b.act == act::CAROUSEL {
        Some("도는 빛을 넘거나 기둥 뒤로")
    } else if b.kind == Place::Crystal && b.act == act::PRISM {
        Some("빛줄기 사이의 빈칸에 서라")
    } else if b.kind == Place::Crystal && b.act == act::SPEAR {
        Some("창이 솟지 않는 줄로 피해라")
    } else {
        any(PropKind::Pillar, |p| p.flung.is_none()).then_some("수정 기둥을 대시로 깨라")
    }
}

/// 온실을 끝까지 푸는 자동 입력.
pub(crate) fn bot(w: &World, i: usize) -> Input {
    let (Some(p), Some(g)) = (&w.players[i], &w.level.floor) else { return Input::default() };
    let v = Vec3::new;
    let press = w.tick % 4 < 2;
    let grounded = p.ground.is_some();
    let feet = p.pos.y - RADIUS;
    let (x, z) = (p.pos.x, p.pos.z);
    let flat = |to: Vec3| (to - p.pos).with_y(0.0);
    let mut attack = sees_enemy(w, i);
    let mut special = false;

    // 턱이나 끝에서 뛰고, 모자라면 한 번 더 뛴다.
    let hop = |to: Vec3| {
        let ahead = p.pos + flat(to).normalize_or_zero();
        let edge = w.level.ground_below(ahead).is_none_or(|g| g.dist > 2.0) && to.y > feet - 1.0;
        let step = to.y > feet + 0.3 && flat(to).length() < 5.5;
        let short = feet < to.y + 0.3 && flat(to).length() > 1.0;
        (to, if grounded { press && (edge || step) } else { p.vel.y > 0.0 || short && press })
    };
    // 새싹에 올라타 발밑에 방울을 불고, 다 자라면 `to`로 건너간다.
    let ride = |bud: usize, to: Vec3, attack: &mut bool| {
        let block = &w.level.blocks[g.sprouts[bud].block];
        let top = block.center + Vec3::Y * block.half.y;
        let on = flat(top).abs().max_element() < 1.7 && (feet - top.y).abs() < 0.3;
        // 모서리에 걸쳐 멈췄으면 내려와서 다시 탄다.
        let hung = !grounded && p.vel.length() < 0.5;
        if on && top.y < BUDS[bud].1 - 0.1 {
            *attack = true;
            // 동쪽 화단의 적을 보고 있으면 방울이 그리로 솟아 새싹을 비켜 간다.
            (if p.facing.x > 0.0 { p.pos - Vec3::X } else { p.pos }, false)
        } else if on || !grounded && !hung && feet > BUDS[bud].1 - 0.5 {
            hop(to)
        } else {
            // 혼자 자라 버렸으면 다시 움츠러들 때까지 밑에서 기다린다. 덜 움츠러든 새싹 곁에서 불면 또 자란다.
            let wait = top.y > feet + 5.0;
            *attack &= top.y < BUDS[bud].0.y + 1.0;
            if wait { (top - Vec3::X * 2.8, false) } else { hop(top) }
        }
    };

    let crystal = |at: Vec3| w.level.blocks.iter().any(|b| b.look == Look::Crystal && b.overlap(at, 0.6).is_some());
    let lit = |s: usize| w.level.switches[s].on_until >= w.tick;
    let grab = |to: Vec3| press && grounded && flat(to).normalize_or_zero().dot(p.facing) > 0.8 && w.pick_hook(p.pos, p.facing).is_some();
    let side = if i == 0 { -1.0 } else { 1.0 };
    let (goal, jump) = if x < 10.5 && feet < 7.0 {
        ride(0, v(12.5, 7.2, 0.0), &mut attack)
    } else if (28.5..38.5).contains(&x) {
        hop(v(40.5, 0.0, 0.0))
    } else if (44.0..62.5).contains(&x) && feet < 7.4 {
        let first = BUDS[1].0;
        if x < 51.5 || (x < 55.4 && !grounded && p.vel.x < 1.0) { hop(first) } else { ride(2, v(64.0, 7.5, -1.0), &mut attack) }
    } else if (71.0..78.5).contains(&x) && feet < 6.9 && !w.can(Skill::Hook) {
        (HOOK_ORB, false)
    } else if (71.0..78.5).contains(&x) && feet < 6.9 {
        ride(3, v(80.0, 7.0, 1.5), &mut attack)
    } else if (77.5..84.5).contains(&x) && feet < 13.5 {
        special = p.hook.is_none() && grab(v(87.0, 0.0, 0.0));
        (v(83.0, 0.0, 0.0), false)
    } else if (96.0..105.0).contains(&x) && (feet < 9.9 || i == 1 && !lit(BLOOM)) {
        let crate_ = &w.level.crates[0];
        let wind = &g.winds[0];
        if lit(BLOOM) {
            special = p.hook.is_none() && grab(v(107.5, 0.0, 0.0));
            (v(103.0, 0.0, 0.0), false)
        } else if w.solo() {
            attack = p.facing.x > 0.8;
            (v(102.0, 0.0, 0.0), false)
        } else if i == 1 {
            special = wind.on && !grounded;
            let over = p.pos.y > 12.0 || !grounded && p.pos.y > 10.6 && !g.lifts(p.pos);
            (if over { v(108.0, 0.0, -4.5) } else { wind.pos }, wind.on && (flat(wind.pos).length() < 1.2 || !grounded))
        } else if crate_.held {
            let to = flat(w.level.switches[CASE].pos).normalize_or_zero();
            special = press && p.facing.dot(to) > 0.95;
            (p.pos + to, false)
        } else if crate_.pos.distance(crate_.home) < 0.5 {
            special = press && crate_.pos.distance(p.pos) < 1.8;
            (crate_.pos, false)
        } else {
            (v(100.0, 0.0, 0.0), false)
        }
    } else if (105.0..111.0).contains(&x) && !lit(BLOOM) {
        attack = p.facing.x > 0.8;
        // 북쪽에서 내렸어도 표적 쪽으로 몸을 돌린다.
        let lined = (z + 4.5).abs() < 0.8 && x < 109.0;
        (if lined { p.pos + Vec3::X * 0.8 } else { v(107.0, 0.0, -4.5) }, false)
    } else if (105.0..122.0).contains(&x) && w.level.gates[0].t < 1.0 {
        let climb = if w.solo() { !lit(HIGH) } else { i == 1 };
        let plate = w.level.switches[if climb { HIGH } else { LOW }].pos;
        if climb && feet < 6.4 {
            if x < 112.0 && grounded && feet > 9.0 { (v(113.0, 0.0, 0.0), false) } else { ride(4, plate, &mut attack) }
        } else if !climb && (x < 118.0 || feet > 5.0 || z < -3.2 && z > -4.1 && crystal(p.pos + Vec3::NEG_Z)) {
            // 수정을 정면으로 들이받게 앞에서 줄을 맞춘다.
            (v(119.2, 0.0, 0.0), false)
        } else {
            (plate, false)
        }
    } else if (122.0..143.5).contains(&x) && feet < 8.4 {
        if x < 131.5 {
            hop(LILY)
        } else if x < 137.5 && grounded {
            hop(v(138.5, 0.4, 0.0))
        } else {
            ride(5, v(144.5, 8.5, 0.0), &mut attack)
        }
    } else {
        // 다음 방의 문 안쪽까지 간다.
        let next = g.walls().iter().find(|&&wall| wall + 1.0 > x).map_or(173.0, |wall| wall + 1.5);
        (v(next, 0.0, side), false)
    };
    let dash = crystal(p.pos + p.facing * 2.0)
        && flat(goal).normalize_or_zero().dot(p.facing) > 0.9
        && press;
    Input { stick: walk(w, i, goal), jump, attack, special, dash, ..Default::default() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rpg::{FLAME, GUST};

    fn greenhouse(players: usize) -> World {
        let mut w = World::new(level());
        (0..players).for_each(|i| w.join(i));
        w
    }

    /// 끝낼 때까지 걸린 틱. `limit` 안에 못 끝내면 `None`.
    fn finish(w: &mut World, limit: u32) -> Option<u32> {
        (0..limit).find(|_| {
            w.step([w.bot(0), w.bot(1)]);
            w.finished.is_some()
        })
    }

    fn at(w: &World) -> Vec<Vec3> {
        w.players.iter().flatten().map(|p| p.pos).collect()
    }

    #[test]
    fn greenhouse_can_be_finished_alone_and_together() {
        for (players, story) in [(1, false), (2, false), (1, true), (2, true)] {
            let mut w = greenhouse(players);
            w.story = story;
            assert!(finish(&mut w, 60 * 420).is_some(), "{players}인 {:?}", at(&w));
            assert!(w.faints < 6 * players as u32, "{}", w.faints);
            assert!(w.party.cleared.contains(&Place::Crystal));
            println!("{players}인 {:.1}초, 추락 {}, 기절 {}", w.finished.unwrap() as f32 / 60.0, w.falls, w.faints);
        }
    }

    /// 어느 순간에 끊어도 이어서 끝낼 수 있어야 한다.
    #[test]
    fn no_save_leaves_you_stuck() {
        let mut stuck = vec![];
        for players in [1, 2] {
            let mut w = greenhouse(players);
            while w.finished.is_none() {
                if w.tick.is_multiple_of(60) {
                    let mut again = World::new(level());
                    assert!(again.restore(&w.save()));
                    (0..players).for_each(|i| again.join(i));
                    if finish(&mut again, 60 * 420).is_none() {
                        stuck.push(format!("{players}인 {}틱 {:?} -> {:?}", w.tick, at(&w), at(&again)));
                    }
                }
                w.step([w.bot(0), w.bot(1)]);
            }
        }
        assert!(stuck.is_empty(), "{stuck:#?}");
    }

    #[test]
    fn magnet_opens_the_iron_door_and_its_treasure_can_be_taken() {
        for (weapon, taken) in [(0, 0), (FLAME, 6)] {
            let mut w = greenhouse(1);
            w.party.own(weapon);
            w.heroes[0].weapon = weapon;
            w.level.enemies.clear();
            w.players[0].as_mut().unwrap().pos = Vec3::new(39.9, 0.5, 0.0);
            let purse = w.party.purse;
            for _ in 0..240 {
                let near = Vec3::new(39.9, 0.0, if w.tick % 60 < 30 { -5.2 } else { -6.2 });
                w.step([Input { stick: walk(&w, 0, near), attack: true, jump: w.tick % 40 < 3, ..Default::default() }, Input::default()]);
            }
            assert_eq!(w.party.purse - purse, taken);
        }
    }

    #[test]
    fn beds_are_too_high_without_a_bud() {
        for [from, _, top] in BEDS {
            // 14m 화단은 7m 화단 위에서 오른다.
            let base = if top > 13.0 { 7.0 } else { 0.0 };
            for again in 15..45 {
                let mut w = greenhouse(1);
                w.level.enemies.clear();
                w.step([Input::default(); 2]);
                w.players[0].as_mut().unwrap().pos = Vec3::new(from - 2.0, base + 0.5, 5.0);
                for t in 0..90 {
                    let stick = Vec2::X;
                    w.step([Input { stick, jump: t != again, ..Default::default() }, Input::default()]);
                    let p = w.players[0].as_ref().unwrap();
                    assert!(p.pos.x < from || p.pos.y < top, "{from} {}", p.pos);
                }
            }
        }
    }

    #[test]
    fn only_a_thrown_crate_reaches_the_glass_case() {
        let mut w = greenhouse(2);
        let case = w.level.switches[CASE].pos;
        for turn in 8..=16 {
            let way = Quat::from_rotation_y(turn as f32 * TAU / 16.0) * Vec3::X;
            w.players[0].as_mut().unwrap().pos = case + way * (2.45 / way.abs().max_element()) + Vec3::Y * 0.5;
            for t in 0..90 {
                w.step([Input { stick: walk(&w, 0, case), jump: t != 30, ..Default::default() }, Input::default()]);
            }
        }
        assert_eq!(w.level.switches[CASE].on_until, 0);
    }

    #[test]
    fn coin_shelves_need_the_hidden_step_and_the_grown_bud() {
        // 선반의 동전, 뛰어오를 자리, 거기에 발판이 있는지
        for (shelf, from, reached) in [
            (Vec3::new(-3.0, 7.7, -5.6), Vec3::new(1.2, 1.9, -5.2), true),
            (Vec3::new(-3.0, 7.7, -5.6), Vec3::new(1.2, 0.5, -5.2), false),
            (Vec3::new(53.5, 7.8, -5.8), Vec3::new(53.5, 3.7, 1.0), true),
            (Vec3::new(53.5, 7.8, -5.8), Vec3::new(53.5, 0.9, 1.0), false),
        ] {
            let mut taken = false;
            for again in 20..45 {
                let mut w = greenhouse(1);
                w.step([Input::default(); 2]);
                if from.x < 2.0 && reached {
                    w.level.blocks.iter_mut().filter(|b| b.look == Look::Ghost).for_each(|b| b.reveal());
                }
                if from.x > 2.0 && reached {
                    let bud = &w.level.floor_mut().sprouts[1];
                    let (block, high) = (bud.block, bud.high);
                    w.level.blocks[block].center = high;
                    w.level.floor_mut().sprouts[1].wake(0);
                }
                w.players[0].as_mut().unwrap().pos = from;
                for t in 0..90 {
                    let stick = if t > 15 { walk(&w, 0, shelf) } else { Vec2::ZERO };
                    w.step([Input { stick, jump: t != again && t > 2, ..Default::default() }, Input::default()]);
                }
                taken |= !w.level.floor_mut().coins.iter().any(|c| c.distance(shelf) < 1.0);
            }
            assert_eq!(taken, reached, "{shelf} {from}");
        }
    }

    /// 날던 2P가 유리 상자 위에 내려도 빠지지 않는다.
    #[test]
    fn nobody_falls_into_the_glass_case() {
        let mut w = World::new(level());
        w.join(1);
        w.players[1].as_mut().unwrap().pos = Vec3::new(102.0, 10.0, -5.0);
        for _ in 0..180 {
            w.step([Input::default(); 2]);
        }
        let p = w.players[1].as_ref().unwrap().pos;
        assert!(p.y > 7.0, "{p}");
    }

    /// 어느 대롱을 들고 언제 도착해도 새싹을 타고 올라간다.
    #[test]
    fn buds_grow_for_every_weapon() {
        for (weapon, late) in [(0, 0), (GUST, 20), (FLAME, 0), (FLAME, 45), (FLAME, 90)] {
            let mut w = greenhouse(1);
            w.party.own(weapon);
            w.heroes[0].weapon = weapon;
            (0..late).for_each(|_| w.step([Input::default(); 2]));
            assert!(finish(&mut w, 60 * 420).is_some(), "{weapon} {late} {:?}", at(&w));
        }
    }

    const STILL: [Input; 2] = [Input { stick: Vec2::ZERO, jump: false, roll: false, attack: false, special: false, dash: false, swap: false, menu: false }; 2];
    const SOLO_AND_DUO: [&[usize]; 3] = [&[0], &[1], &[0, 1]];

    /// 반짝이 깨어 `act`를 막 시작한 무대. 사람은 문 쪽에 선다.
    fn stage(phase: usize, who: &[usize], act: u32) -> World {
        let mut w = crate::boss::tests::arena(Place::Crystal, phase, who);
        w.step(STILL);
        (0..2).for_each(|i| put(&mut w, i, Vec3::new(156.0, 0.5, 5.0 - i as f32), Vec3::X));
        w.step(STILL);
        let b = queen(&mut w);
        b.phase = phase as u32;
        b.hp = b.max * if phase == 0 { 1.0 } else { b.turns()[phase - 1] };
        b.shield = 0;
        b.act(act);
        b.beat = u32::from(act != act::VANISH);
        w
    }

    /// 여왕이 아무것도 하지 않는 한 틱.
    fn idle(w: &mut World, inputs: [Input; 2]) {
        let b = queen(w);
        (b.act, b.ticks) = (act::VANISH, 1);
        w.step(inputs);
    }

    /// 원소 도둑이 세우는 것과 같은 거울 한 쌍으로 지키는 여왕.
    fn mirrored(who: &[usize]) -> World {
        let mut w = stage(3, who, act::VANISH);
        yard(&mut w, |a| [a.west + 3.0, a.east - 3.0].into_iter().for_each(|x| mirror(a, x)));
        queen(&mut w).guard = true;
        w
    }

    /// 무대에 바로 무언가를 놓는다. 사람은 서쪽에 하나 있는 것으로 친다.
    fn yard(w: &mut World, put: impl FnOnce(&mut Arena)) {
        let floor = w.level.floor_mut();
        put(&mut Arena { prey: vec![Vec3::new(156.0, 0.5, 0.0)], hazards: &mut floor.hazards, props: &mut floor.props, solo: true, push: Vec3::ZERO, west: 150.0, east: 176.0 });
    }

    fn queen(w: &mut World) -> &mut Boss {
        w.level.floor_mut().boss.as_mut().unwrap()
    }

    fn put(w: &mut World, i: usize, pos: Vec3, facing: Vec3) {
        if let Some(p) = &mut w.players[i] {
            (p.pos, p.prev_pos, p.facing, p.vel) = (pos, pos, facing, Vec3::ZERO);
        }
    }

    fn count(w: &World, kind: PropKind) -> usize {
        w.level.floor.as_ref().unwrap().props.iter().filter(|p| p.kind == kind).count()
    }

    fn give(w: &mut World, kind: PropKind, pos: Vec3, size: f32, hp: f32, life: u32) {
        yard(w, |a| a.prop(kind, pos, size, hp, life));
    }

    /// `i`만 누른다.
    fn press(i: usize, input: Input) -> [Input; 2] {
        let mut inputs = STILL;
        inputs[i] = input;
        inputs
    }

    #[test]
    fn rain_leaves_pillars() {
        for who in SOLO_AND_DUO {
            let mut w = stage(0, who, act::RAIN);
            let mut most = 0;
            for _ in 0..300 {
                w.step(STILL);
                most = most.max(count(&w, PropKind::Pillar));
            }
            assert_eq!(most, 2);
            (0..PILLAR_LIFE).for_each(|_| w.step(STILL));
        }
    }

    /// 누구의 대시든 기둥을 깨서 여왕에게 날린다. 불은 한 번에, 다른 방울은 다섯 번에 없앤다.
    #[test]
    fn pillars_shatter_into_the_queen() {
        let at = Vec3::new(156.0, 1.0, 0.0);
        for i in 0..2 {
            let mut w = stage(0, &[i], act::DANCE);
            let hp = queen(&mut w).hp;
            give(&mut w, PropKind::Pillar, at, 1.0, PILLAR_HP, 600);
            put(&mut w, i, at + Vec3::new(-3.0, -0.5, 0.0), Vec3::X);
            w.step(press(i, Input { dash: true, ..Default::default() }));
            (0..70).for_each(|_| w.step(STILL));
            assert!(queen(&mut w).hp <= hp - SHARDS && count(&w, PropKind::Pillar) == 0, "{i}");
        }
        for (element, hits) in [(Some(Element::Fire), 1), (None, 5)] {
            let mut w = stage(0, &[0], act::DANCE);
            give(&mut w, PropKind::Pillar, at, 1.0, PILLAR_HP, 600);
            for n in 0..hits {
                assert_eq!(count(&w, PropKind::Pillar), 1, "{element:?} {n}");
                assert!(w.shoot_prop(at, 0.3, 10.0, element, 0));
                w.step(STILL);
            }
            assert_eq!((count(&w, PropKind::Pillar), queen(&mut w).dazed), (0, 0));
        }
    }

    #[test]
    fn pillars_and_mirrors_cannot_be_walked_through() {
        let mut w = stage(0, &[0], act::DANCE);
        let at = Vec3::new(156.0, 1.0, 0.0);
        give(&mut w, PropKind::Pillar, at, 1.0, PILLAR_HP, 600);
        put(&mut w, 0, at + Vec3::new(-3.0, -0.5, 0.0), Vec3::X);
        for _ in 0..60 {
            w.step(press(0, Input { stick: walk(&w, 0, at), ..Default::default() }));
            assert!((w.players[0].as_ref().unwrap().pos - at).with_y(0.0).length() > 1.0);
        }
    }

    /// 가짜를 겨눠 쏘면 가짜에 맞고, 부풀 틈을 준 뒤 꽃잎을 뿌린다.
    #[test]
    fn a_shot_fake_swells_and_then_bursts() {
        for who in SOLO_AND_DUO {
            for weapon in [0, FLAME] {
                let i = who[0];
                let mut w = stage(3, who, act::VANISH);
                w.party.own(weapon);
                w.heroes[i].weapon = weapon;
                while queen(&mut w).act != act::TRICK {
                    w.step(STILL);
                }
                assert_eq!(count(&w, PropKind::Double), 2);
                let fake = w.level.floor_mut().props[0].pos;
                assert!(fake.distance(queen(&mut w).pos) > 4.0);
                let hp = queen(&mut w).hp;
                put(&mut w, i, (fake + Vec3::Z * 4.0).with_y(0.5), Vec3::NEG_Z);
                w.step(press(i, Input { attack: true, ..Default::default() }));
                let swells = |w: &World| w.level.floor.as_ref().unwrap().props.iter().any(|p| p.hp <= 0.0);
                (0..30).take_while(|_| !swells(&w)).count();
                (0..30).for_each(|_| if !swells(&w) { w.step(STILL) });
                assert!(swells(&w) && queen(&mut w).hp == hp, "{who:?} {weapon}");
                let orbs = |w: &World| w.level.floor.as_ref().unwrap().hazards.iter().filter(|h| h.pos.distance(fake.with_y(0.9)) < 0.5).count();
                let warned = (0..90).take_while(|_| { w.step(STILL); orbs(&w) == 0 }).count();
                assert!((30..90).contains(&warned), "{warned}");
                assert_eq!((orbs(&w), count(&w, PropKind::Double)), (4, 1));
            }
        }
    }

    /// 두 거울이 함께 멈춰야 보호가 풀린다. 혼자면 기다려 주는 시간이 길다.
    #[test]
    fn both_mirrors_break_the_guard() {
        for (who, late, broken) in [(&[0][..], 700, true), (&[1], 700, true), (&[0], 730, false), (&[0, 1], 170, true), (&[0, 1], 190, false)] {
            let mut w = mirrored(who);
            let first = who[0];
            w.touch(0, Touch::Dash, first);
            for _ in 0..late {
                // 이 시험은 시간만 본다.
                w.heroes.iter_mut().for_each(|h| h.hp = 100.0);
                idle(&mut w, STILL);
            }
            let n = w.level.floor_mut().props.iter().position(|p| p.kind == PropKind::Mirror && p.pos.x > 163.0).unwrap();
            w.touch(n, Touch::Hook, who[who.len() - 1]);
            assert_eq!((queen(&mut w).guard, queen(&mut w).dazed > 200), (!broken, broken), "{who:?} {late}");
        }
    }

    /// 대시, 갈고리, 다섯 방울로 멈추고, 아무도 풀지 않아도 거울은 언젠가 사라진다.
    #[test]
    fn mirrors_stop_by_dash_hook_or_bubbles_and_fade_by_themselves() {
        for i in 0..2 {
            for (from, input) in [(3.0, Input { dash: true, ..Default::default() }), (8.0, Input { special: true, ..Default::default() }), (8.0, Input { attack: true, ..Default::default() })] {
                let mut w = mirrored(&[i]);
                put(&mut w, i, Vec3::new(153.0 + from, 0.5, 0.0), Vec3::NEG_X);
                let stopped = |w: &World| w.level.floor.as_ref().unwrap().props.iter().any(|p| p.down > 0);
                let took = (0..110).take_while(|_| { idle(&mut w, press(i, input)); !stopped(&w) }).count();
                assert!(took < 110, "{i} {input:?}");
            }
        }
        let mut w = mirrored(&[0]);
        for _ in 0..MIRROR_LIFE + 5 {
            w.heroes[0].hp = 100.0;
            idle(&mut w, STILL);
        }
        assert_eq!(count(&w, PropKind::Mirror), 0);
    }

    /// 물 때까지 1초가 있어 걸어서 피하고, 물리면 동료가 바로 구하거나 저절로 열린다. 물린 동안에는 다치지 않는다.
    #[test]
    fn buds_can_be_dodged_and_always_let_go() {
        let here = Vec3::new(156.0, 0.5, 4.0);
        let held = |w: &World| w.level.floor.as_ref().unwrap().props.iter().any(|p| p.holds.is_some());
        for (who, longest) in [(&[0][..], HOLD_SOLO), (&[1], HOLD_SOLO), (&[0, 1], HOLD)] {
            let i = who[0];
            for flee in [true, false] {
                let mut w = stage(6, who, act::VANISH);
                put(&mut w, 1, Vec3::new(170.0, 0.5, 5.0), Vec3::X);
                put(&mut w, i, here, Vec3::X);
                give(&mut w, PropKind::Bud, here, 0.9, 1.0, WILT);
                let mut time = 0;
                for t in 0..300 {
                    w.level.floor_mut().hazards.clear();
                    let shut = held(&w);
                    if shut {
                        // 물린 사람 위로 고리가 지나가게 한다.
                        let hp = w.heroes[i].hp;
                        yard(&mut w, |a| a.ring(here.with_y(0.0), 8.0));
                        idle(&mut w, STILL);
                        assert_eq!(w.heroes[i].hp, hp);
                        time += 1;
                    } else {
                        // 알아차리는 데 0.3초를 준다.
                        let go = if flee && t > 18 { walk(&w, i, here - Vec3::Z * 5.0) } else { Vec2::ZERO };
                        idle(&mut w, press(i, Input { stick: go, ..Default::default() }));
                    }
                }
                assert_eq!(time > 0, !flee, "{who:?}");
                assert!(time <= longest + 1, "{who:?} {time}");
            }
        }
        // 동료의 방울은 놓아주고, 물린 사람의 방울은 듣지 않는다.
        for (friend, free) in [(1, true), (0, false)] {
            for how in [Touch::Dash, Touch::Bubble(10.0, None)] {
                let mut w = stage(6, &[0, 1], act::VANISH);
                give(&mut w, PropKind::Bud, here, 0.9, 1.0, 300);
                let bud = &mut w.level.floor_mut().props[0];
                bud.ticks = BITE;
                w.touch(0, Touch::Bump, 0);
                assert!(held(&w));
                w.touch(0, how, friend);
                idle(&mut w, STILL);
                assert_eq!(held(&w), !free);
            }
        }
    }

    /// 열 단계가 저마다 정해 둔 첫 동작부터 보이고, 도움말은 화면에 들어간다.
    #[test]
    fn hints_fit_the_screen_and_every_phase_starts_with_its_own_trick() {
        for (phase, beats) in PHASES.iter().enumerate() {
            let mut w = stage(phase, &[0], act::VANISH);
            let mut seen = vec![];
            for _ in 0..1500 {
                put(&mut w, 0, Vec3::new(156.0, 0.5, 5.0), Vec3::X);
                w.heroes[0].hp = 100.0;
                w.step(STILL);
                let floor = w.level.floor_mut();
                let b = floor.boss.as_ref().unwrap();
                assert!(hint(b, &floor.props).is_none_or(|h| h.chars().count() <= 22));
                if b.act != act::VANISH && b.ticks == 1 {
                    let over = b.over.iter().map(|l| (l.act, l.level));
                    seen.push([(b.act, b.level)].into_iter().chain(over).collect::<Vec<_>>());
                }
            }
            // 처음 두 동작은 새로 나온 것부터 차례대로다.
            assert!(seen.len() >= 2 && seen[0] == beats[0] && seen[1] == beats[1], "{phase} {seen:?}");
        }
    }

    #[test]
    fn complexity_follows_the_curve_and_every_phase_is_new() {
        crate::boss::tests::follows_the_curve(&PHASES, weight, 20);
        let opens = |act| matches!(act, act::BEAM | act::DANCE);
        for (n, beats) in PHASES.iter().enumerate() {
            // 격추나 되돌린 광선으로 비틀거린 다음에는 다른 동작이 온다.
            for k in 0..beats.len() {
                assert!(!(opens(beats[k][0].0) && opens(beats[(k + 1) % beats.len()][0].0)), "{n} {k}");
            }
            if let Some(next) = PHASES.get(n + 1) {
                assert!(next[0] != beats[0] && next[1] != beats[1], "{n}");
                assert!(beats.iter().all(|b| *b != next[0]), "{n}");
            }
        }
    }

    /// 비틀거린 여왕은 하던 동작을 되풀이하지 않는다. 되풀이하면 끝없이 비틀거리게 할 수 있다.
    #[test]
    fn a_dazed_queen_never_repeats_the_same_act() {
        for (act, by) in [(act::DANCE, 100.0), (act::RAIN, 0.0)] {
            let mut w = stage(3, &[0, 1], act);
            while queen(&mut w).dazed == 0 {
                w.step(STILL);
                assert_eq!(queen(&mut w).act, act);
                (0..w.level.floor_mut().props.len()).for_each(|n| w.touch(n, Touch::Dash, n % 2));
                let at = queen(&mut w).pos;
                if queen(&mut w).grip > 0.0 {
                    w.strike_boss(by, None, at);
                }
            }
            while queen(&mut w).dazed > 0 {
                w.step(STILL);
                assert!(w.level.floor_mut().hazards.is_empty() && queen(&mut w).over.is_empty());
            }
            w.step(STILL);
            assert_eq!(queen(&mut w).act, act::VANISH, "{act}");
            assert!((queen(&mut w).pos.y - 1.7).abs() < 0.4);
        }
    }

    /// 겨누는 광선은 켜지기 0.5초 전에 멎고, 기둥 뒤의 사람은 다치지 않으며, 그 기둥이 여왕에게 날아간다.
    #[test]
    fn a_lured_beam_breaks_the_pillar_onto_the_queen() {
        for behind in [true, false] {
            let mut w = stage(0, &[0], act::BEAM);
            queen(&mut w).pos = Vec3::new(163.0, 1.7, 0.0);
            let at = Vec3::new(159.0, 1.0, 0.0);
            give(&mut w, PropKind::Pillar, at, 1.0, PILLAR_HP, 900);
            let me = Vec3::new(156.0, 0.5, if behind { 0.0 } else { 5.0 });
            put(&mut w, 0, me, Vec3::X);
            let (hp, max) = (w.heroes[0].hp, queen(&mut w).hp);
            let mut locked = None;
            for _ in 0..165 {
                w.step(STILL);
                let Some(h) = w.level.floor_mut().hazards.iter().find(|h| h.size == AIMED).cloned() else { continue };
                if h.ticks + LOCK > h.wait {
                    assert_eq!(*locked.get_or_insert(h.way), h.way);
                }
            }
            assert!(locked.is_some());
            // 저절로 줄어드는 체력은 3을 넘지 않는다.
            assert_eq!((hp - w.heroes[0].hp < 5.0, queen(&mut w).hp <= max - SHARDS), (behind, behind));
        }
    }

    /// 날아오른 여왕은 기본 방울을 절반만 맞혀도 다 추기 전에 떨어진다. 스스로 내려오면 격추할 수 없다.
    #[test]
    fn a_dancing_queen_can_be_shot_down_or_lands_by_herself() {
        for level in 1..=3 {
            let mut w = stage(1, &[0], act::DANCE);
            queen(&mut w).level = level;
            for t in 0.. {
                w.step(STILL);
                w.heroes[0].hp = 100.0;
                let b = queen(&mut w);
                let (at, act) = (b.pos, b.act);
                if t > 25 && t % 30 == 0 && act == act::DANCE {
                    w.strike_boss(10.0, None, at);
                }
                if queen(&mut w).dazed > 0 {
                    break;
                }
                assert_eq!(act, act::DANCE, "{level}");
            }
            let mut w = stage(1, &[0], act::DANCE);
            queen(&mut w).level = level;
            while queen(&mut w).act == act::DANCE {
                w.step(STILL);
                w.heroes[0].hp = 100.0;
            }
            assert_eq!((queen(&mut w).grip, queen(&mut w).dazed), (0.0, 0));
        }
    }

    /// 춤추는 도중에 단계가 바뀌어도 물결은 알린 쪽에서 나가고, 다 추고 내려오며 밑에 선 사람을 덮치지 않는다.
    #[test]
    fn a_dance_keeps_its_word_through_a_phase_change() {
        for beat in 1..3 {
            let mut w = stage(1, &[0], act::DANCE);
            queen(&mut w).beat = beat;
            let (mut told, mut waves) = (0.0, 0);
            while queen(&mut w).act == act::DANCE {
                if queen(&mut w).ticks == 120 {
                    queen(&mut w).hp = queen(&mut w).max * 0.8;
                }
                w.step(STILL);
                w.heroes[0].hp = 100.0;
                let b = queen(&mut w).clone();
                if let Some((from, .., near)) = sweep(&b) {
                    // 표시는 처음 알린 자리에서 물결이 나갈 때까지 움직이지 않는다.
                    if near < 0.03 {
                        (told, waves) = (from.x, waves + 1);
                    }
                    assert_eq!(told, from.x);
                }
            }
            assert_eq!((waves, queen(&mut w).phase), (3, 2));
            let under = queen(&mut w).pos.with_y(0.5);
            w.players[0].as_mut().unwrap().invulnerable = 0;
            while queen(&mut w).ticks < blink(queen(&mut w)) - 1 {
                put(&mut w, 0, under, Vec3::X);
                w.step(STILL);
                assert!(w.players[0].as_ref().unwrap().invulnerable == 0);
            }
        }
    }

    /// 나는 중에 수정 기둥에 맞아 떨어진 여왕은 땅에서 다시 격추되지 않는다.
    #[test]
    fn a_grounded_queen_has_nothing_left_to_shoot_down() {
        let mut w = stage(1, &[0], act::DANCE);
        (0..60).for_each(|_| w.step(STILL));
        let at = queen(&mut w).pos;
        give(&mut w, PropKind::Pillar, at, 1.0, PILLAR_HP, 900);
        w.level.floor_mut().props[0].flung = Some(SHARDS);
        (0..3).for_each(|_| w.step(STILL));
        assert!(queen(&mut w).dazed > 0 && queen(&mut w).grip == 0.0);
    }

    /// 어느 동작이든, 어디 서 있든 위험이 닿기 0.5초 전에는 알 수 있다. 꽃잎은 여왕 곁에서 나므로 따로 본다.
    #[test]
    fn every_light_and_spear_warns_first_and_leaves_room() {
        for level in 1..=3 {
            for act in [act::BEAM, act::PRISM, act::SPEAR, act::CAROUSEL] {
                let mut w = stage(8, &[0], act);
                queen(&mut w).level = level;
                queen(&mut w).pos = Vec3::new(163.0, 1.7, -0.5);
                let mut drawn = 0;
                while queen(&mut w).act == act {
                    w.step(STILL);
                    w.heroes[0].hp = 100.0;
                    let me = w.players[0].as_ref().unwrap().pos;
                    let floor = w.level.floor_mut();
                    drawn = drawn.max(floor.hazards.len());
                    let beams: Vec<_> = floor.hazards.iter().filter(|h| h.kind == HazardKind::Beam).collect();
                    assert!(beams.iter().all(|h| h.wait >= 50));
                    if act == act::PRISM || act == act::SPEAR {
                        // 켜질 때까지 뛰지 않고 걸어갈 만한 곳에 빈자리가 있다.
                        let free = (0..16).any(|n| (0..6).any(|far| {
                            let at = me + Quat::from_rotation_y(n as f32 * TAU / 16.0) * Vec3::X * far as f32 * 0.5;
                            at.z.abs() < 6.3 && at.x > 150.6 && beams.iter().all(|h| h.gap(at).length() > h.size + RADIUS * 0.6)
                        }));
                        assert!(free, "{act} {level} {me}");
                    }
                }
                assert!(drawn >= level as usize, "{act} {level}");
            }
        }
    }

    /// 자리를 바꾸는 도중에 맞거나 사람이 쓰러져도 셋은 여전히 세 자리에 서고, 왕관도 몸을 돌린 쪽도 진짜를 알려 주지 않는다.
    #[test]
    fn the_shell_game_swaps_places_overhead() {
        for level in 2..=3 {
            let mut w = stage(5, &[0], act::VANISH);
            while queen(&mut w).act != act::TRICK {
                w.step(STILL);
                queen(&mut w).beat = 1;
            }
            queen(&mut w).level = level;
            let places = |w: &mut World| {
                let mut all: Vec<Vec3> = w.level.floor_mut().props.iter().filter(|p| p.kind == PropKind::Double).map(|p| p.pos).collect();
                all.push(queen(w).pos);
                all.sort_by(|a, b| a.x.total_cmp(&b.x));
                all
            };
            let (first, from) = (places(&mut w), queen(&mut w).pos);
            assert_eq!(first.len(), 3);
            let (count, long) = SHUFFLES[level as usize - 1];
            let (mut high, mut far) = (0.0_f32, 0.0_f32);
            while queen(&mut w).ticks < SHOW + count * (long + 10) {
                w.step(STILL);
                w.heroes[0].hp = 100.0;
                w.level.floor_mut().hazards.clear();
                assert_eq!(tell(queen(&mut w)), queen(&mut w).ticks < SHOW);
                assert_eq!(queen(&mut w).facing, Vec3::Z);
                let (at, ticks) = (queen(&mut w).pos, queen(&mut w).ticks);
                if ticks.is_multiple_of(13) {
                    w.strike_boss(3.0, None, at);
                }
                if ticks == SHOW + long / 2 {
                    // 아무도 없는 동안에는 가짜도 함께 멈춘다.
                    let me = w.players[0].take();
                    (0..60).for_each(|_| w.step(STILL));
                    w.players[0] = me;
                }
                high = high.max(queen(&mut w).pos.y);
                far = far.max(queen(&mut w).pos.with_y(0.0).distance(from.with_y(0.0)));
            }
            let last = places(&mut w);
            assert!(high > 4.0 && far > 4.0, "{high} {far}");
            assert!(first.iter().zip(&last).all(|(a, b)| a.with_y(0.0).distance(b.with_y(0.0)) < 0.2), "{first:?} {last:?}");
        }
    }

    /// 나타나자마자 비틀거려 다시 사라져도 가짜가 늘거나 진짜와 겹치지 않는다.
    #[test]
    fn fakes_never_pile_up() {
        for shift in 0..12 {
            let mut w = stage(3, &[0], act::VANISH);
            while count(&w, PropKind::Double) == 0 {
                w.step(STILL);
            }
            queen(&mut w).hp -= shift as f32;
            queen(&mut w).daze(70);
            for _ in 0..240 {
                w.step(STILL);
                let at = queen(&mut w).pos;
                let trick = queen(&mut w).act == act::TRICK;
                assert!(count(&w, PropKind::Double) <= 2);
                assert!(!trick || w.level.floor_mut().props.iter().all(|p| p.pos.distance(at) > 3.0), "{shift}");
            }
        }
    }

    /// 물린 사람 밑에는 새 봉오리가 돋지 않아, 풀려나 달아나면 다시 물리지 않는다.
    #[test]
    fn one_bite_never_becomes_a_chain() {
        for who in SOLO_AND_DUO {
            for dir in 0..8 {
                let mut w = stage(6, who, act::BUDS);
                put(&mut w, 1, Vec3::new(160.0, 0.5, 4.0), Vec3::X);
                put(&mut w, who[0], Vec3::new(157.0, 0.5, 0.0), Vec3::X);
                let (mut bites, mut was) = (0, false);
                // 다음 봉오리가 새로 물 수 있는 때(239틱) 앞까지만 본다.
                for _ in 0..230 {
                    let held = w.level.floor_mut().props.iter().any(|p| p.holds == Some(who[0]));
                    bites += u32::from(held && !was);
                    was = held;
                    let turn = dir as f32 * TAU / 8.0;
                    let stick = if bites > 0 { Vec2::new(turn.cos(), turn.sin()) } else { Vec2::ZERO };
                    w.level.floor_mut().hazards.clear();
                    w.step(press(who[0], Input { stick, ..Default::default() }));
                    let floor = w.level.floor.as_ref().unwrap();
                    let me = w.players[who[0]].as_ref().unwrap().pos;
                    assert!(!held || !floor.props.iter().any(|p| p.kind == PropKind::Bud && p.holds.is_none() && p.pos.distance(me) < 1.4));
                }
                assert_eq!(bites, 1, "{who:?} {dir}");
            }
        }
    }

    /// 봉오리는 곁의 동료가 아니라 물린 사람을 감싸고, 나갔다 들어온 사람은 놓아준다.
    #[test]
    fn a_bud_wraps_the_one_it_holds() {
        let at = Vec3::new(165.0, 0.5, 4.0);
        let mut w = stage(6, &[0, 1], act::VANISH);
        put(&mut w, 1, at + Vec3::X * 1.2, Vec3::X);
        put(&mut w, 0, at, Vec3::X);
        give(&mut w, PropKind::Bud, at, 0.9, 1.0, 300);
        w.level.floor_mut().props[0].ticks = BITE;
        w.touch(0, Touch::Bump, 1);
        idle(&mut w, STILL);
        let bud = w.level.floor_mut().props[0].clone();
        assert!(bud.holds == Some(1) && bud.pos.distance(w.players[1].as_ref().unwrap().pos) < 0.1, "{bud:?}");
        w.leave(1);
        w.join(1);
        (0..2).for_each(|_| idle(&mut w, STILL));
        assert_eq!(count(&w, PropKind::Bud), 0);
    }

    /// 꽃잎은 어느 쪽으로 휘어도 가만히 선 사람에게 닿는다.
    #[test]
    fn curling_petals_bend_towards_whoever_stands_still() {
        for (far, side) in [4.0, 6.0, 8.0].into_iter().flat_map(|far| [(far, 1.0), (far, -1.0)]) {
            let mut w = stage(0, &[0], act::VANISH);
            let from = Vec3::new(163.0, 1.7, 0.0);
            let at = Vec3::new(163.0 - far, 0.5, 0.0);
            yard(&mut w, |a| curl(a, from, at, side));
            let mut h = w.level.floor_mut().hazards.remove(0);
            let hit = (0..120).any(|_| {
                h.vel = Quat::from_rotation_y(h.turn * DT) * h.vel;
                h.pos += h.vel * DT;
                h.touches(at)
            });
            assert!(hit, "{far} {side}");
        }
    }
}
