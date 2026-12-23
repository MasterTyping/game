//! 성 3층 "수정 온실".
//!
//! 새싹 문간 | 수정 커튼 | 수련 연못 | 덩굴 탑 | 두 꽃밭 | 깨지는 지붕 | 반짝의 무대

use std::f32::consts::FRAC_PI_2;

use glam::{Quat, Vec2, Vec3};

use crate::boss::{Arena, Boss, Prop, Touch};
use crate::castle::{DEPTH, Floor, Place, Wind, sees_enemy, walk};
use crate::level::{Block, EnemyKind, Hook, Lesson, Level, Look, Sign, SwitchKind};
use crate::rpg::{Element, Skill};
use crate::story::Speaker::{Boss as Queen, Keeper, One, Princess, Shadow, Two};
use crate::story::{Line, cry, say, shout, smile};
use crate::{Input, RADIUS, World};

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
        boss: Some(Boss::new(Place::Crystal, v(163.0, 1.7, 0.0), 1.4, 1200.0)),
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
}

/// 사라졌다가 다시 나타나는 틱. 화난 뒤에는 서두른다.
pub fn blink(b: &Boss) -> u32 {
    if b.rage() { 42 } else { 60 }
}

/// 이번에 사라지면 나타날 자리. 미리 반짝여서 알린다.
pub fn spot(b: &Boss) -> Vec3 {
    let spots = [(-4.5, -2.5), (4.5, 2.0), (0.0, -4.0), (-5.0, 2.5), (5.0, -2.5)];
    let (x, z) = spots[(b.round / 2) as usize % spots.len()];
    b.home + Vec3::new(x, 0.0, z)
}

/// 자리를 옮길 때마다 꽃잎 부채, 수정 비, 고리를 퍼뜨리는 춤을 차례로 쓴다.
pub(crate) fn attack(b: &mut Boss, a: &mut Arena) {
    let prey = a.nearest(b.pos);
    let rage = b.rage();
    match b.act {
        act::PETALS => {
            b.face(prey);
            let beat = if rage { 24 } else { 32 };
            let waves = if rage { 3 } else { 2 };
            if b.ticks > beat && b.ticks.is_multiple_of(beat) && b.ticks / beat <= waves + 1 {
                // 짝수 번째 부채는 앞 부채의 틈으로 날아간다.
                let count = 5 - (b.ticks / beat) % 2;
                for n in 0..count {
                    let turn = (n as f32 - (count - 1) as f32 / 2.0) * 0.36;
                    a.orb(b.pos.with_y(0.9), Quat::from_rotation_y(turn) * b.facing * 8.5, 0.45);
                }
            }
            if b.ticks > beat * (waves + 2) {
                b.act(act::VANISH);
            }
        }
        act::RAIN => {
            b.face(prey);
            b.pos.y = (b.pos.y + 0.03).min(b.home.y + 1.0);
            let every = if rage { 15 } else { 20 };
            if b.ticks > 30 && b.ticks <= 30 + every * 6 && (b.ticks - 30).is_multiple_of(every) {
                a.rock(prey, 0.9, 52);
                // 달아날 길 하나는 늘 남도록 쫓는 비 말고는 한 줄로만 내린다.
                let n = (b.ticks - 30) / every;
                a.rock(Vec3::new(a.west + 2.5 + n as f32 * 3.4, 0.0, if b.round % 4 < 2 { 3.5 } else { -3.5 }), 0.9, 52);
            }
            if b.ticks > 60 + every * 6 {
                b.act(act::VANISH);
            }
        }
        act::DANCE => {
            // 빙글빙글 돌며 무대 가운데를 한 바퀴 돌고, 발을 구를 때마다 고리를 퍼뜨린다.
            let spin = b.ticks as f32 * 0.2;
            b.facing = Vec3::new(spin.cos(), 0.0, spin.sin());
            let turn = b.ticks as f32 * 0.03;
            b.pos = b.pos.move_towards(b.home + Vec3::new(turn.cos() * 4.0, 0.0, turn.sin() * 3.0), 0.09);
            let beat = if rage { 40 } else { 55 };
            if b.ticks.is_multiple_of(beat) && b.ticks / beat <= 3 {
                a.ring(b.pos.with_y(0.0), 8.0);
            }
            if b.ticks > beat * 3 + 40 {
                b.act(act::VANISH);
            }
        }
        _ => {
            b.face(prey);
            let gone = blink(b);
            if b.ticks == gone {
                b.pos = spot(b);
                // 사이를 가로지르지 않고 새 자리에서 피어난다.
                b.prev_pos = b.pos;
            }
            if b.ticks > gone + 25 {
                b.act([act::PETALS, act::RAIN, act::DANCE][b.round as usize / 2 % 3]);
            }
        }
    }
    let float = b.home.y + (b.ticks as f32 * 0.07).sin() * 0.15;
    if b.act != act::RAIN {
        b.pos.y += (float - b.pos.y) * 0.1;
    }
}

/// 물건을 건드렸을 때. 건드린 사람이 다치면 `true`.
pub(crate) fn touch(_b: &mut Boss, _a: &mut Arena, _n: usize, _how: Touch, _who: usize) -> bool {
    false
}

/// 자동 입력이 싸우며 풀 장치. 갈 자리와, 그쪽으로 쏘기만 하면 되는지.
pub(crate) fn aid(_w: &World, _i: usize, _boss: &Boss) -> Option<(Vec3, bool)> {
    None
}

/// 지금 해야 할 일. 화면 아래에 뜬다.
pub(crate) fn hint(_b: &Boss, _props: &[Prop]) -> Option<&'static str> {
    None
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
            (top, false)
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
    use crate::rpg::FLAME;
    use std::f32::consts::TAU;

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
            assert!(finish(&mut w, 60 * 300).is_some(), "{players}인 {:?}", at(&w));
            assert!(w.faints < 4, "{}", w.faints);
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
                    if finish(&mut again, 60 * 240).is_none() {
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
}
