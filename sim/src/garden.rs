//! 성 1층 "바람의 정원".
//!
//! 숨은 상점 | 앞뜰(시작) | 바람 뜰(열쇠) | 뒤뜰 | 팔랑의 무대

use glam::Vec3;

use crate::boss::{Arena, Boss, Prop, PropKind, Touch};
use crate::castle::{DEPTH, DOOR_HEIGHT, Door, Floor, Good, Place, Wind, sees_enemy, walk};
use crate::level::{EnemyKind, Lesson, Level, Look, Sign, SwitchKind};
use crate::rpg::{Element, FAN, BOULDER, HOPPER, STAR, Skill, Ware};
use crate::{Bar, DT, Input, World, chat};

/// 2단 점프로는 닿지 않는 높이.
pub const LEDGE: f32 = 7.5;
/// 숨은 발판. 앞의 둘은 차례로 밟으면 열쇠에 닿는다.
const STEPS: [Vec3; 3] = [Vec3::new(31.0, 0.85, -5.0), Vec3::new(27.0, 2.65, -5.0), Vec3::new(51.0, 0.85, -4.0)];
const WIND: usize = 3;
const LOCK: usize = 4;
/// 앞뜰 동쪽의 빗장.
pub(crate) const BAR: usize = 5;
const BEAST: usize = 6;
/// 변신을 배우는 앞뜰 선반의 윗면. 한 번 뛰어서는 닿지 않는다.
const SHELF: f32 = 4.5;
const ORB: Vec3 = Vec3::new(16.4, SHELF + 1.4, -5.2);

/// 상점의 물건. 안뜰의 상점도 같은 자리에 진열한다.
pub(crate) fn stall(goods: [(Ware, u32); 4]) -> Vec<Good> {
    let spots = [-3.2, -6.0, -8.8, -11.6].map(|x| Vec3::new(x, 0.5, -3.5));
    goods.into_iter().zip(spots).map(|((ware, price), pos)| Good { ware, pos, price }).collect()
}

pub(crate) fn level() -> Level {
    let mut l = Level::shell(Place::Garden, &[-15.0, 0.0, 20.0, 41.0, 61.0, 86.0], &[], 82.0);
    let v = Vec3::new;
    // 상점으로 가는 금 간 벽
    l.wall(v(-0.45, 0.0, -2.0), v(0.45, DOOR_HEIGHT, 2.0), Look::Cracked);
    for step in STEPS {
        let half = v(1.1, 0.35, 1.1);
        l.wall(step - half, step + half, Look::Ghost);
    }
    // 앞뜰의 동전 선반과 바람 뜰의 열쇠 선반
    l.wall(v(13.5, 4.0, -DEPTH), v(19.5, SHELF, -3.5), Look::Prop);
    l.wall(v(34.0, LEDGE - 0.5, -DEPTH), v(40.5, LEDGE, -3.0), Look::Prop);

    // 다른 원소를 얻고 돌아오면 열 수 있는 선반 밑. 위로 타고 오르지 못하게 선반까지 막는다.
    for (west, east, front, top, element) in [(13.5, 20.0, -4.2, 4.0, Element::Wind), (34.0, 41.0, -3.6, LEDGE - 0.5, Element::Fire)] {
        l.wall(v(west, 0.0, -DEPTH), v(west + 0.5, top, front), Look::Prop);
        l.wall(v(east - 0.5, 0.0, -DEPTH), v(east, top, front), Look::Prop);
        l.seal(v(west + 0.5, 0.0, front - 0.6), v(east - 0.5, top, front), element);
        l.add_fruit(v(west + 1.6, 0.8, -6.0), true);
    }

    // 열쇠로 여는 무대
    l.shut(61.0, LOCK);
    l.switch(SwitchKind::Lock, LOCK, v(60.0, 0.0, 0.0));
    l.switch(SwitchKind::Plate, WIND, v(24.0, 0.0, 4.0));
    l.add_crate(WIND, v(36.5, 0.6, 3.5));
    // 새 방의 종을 울리고 변신을 배워야 나가는 앞뜰
    l.shut(20.0, BAR);
    l.switch(SwitchKind::Lock, BAR, v(19.0, 0.0, 0.0));
    l.switch(SwitchKind::Orb(Skill::Beast), BEAST, ORB);
    for (kind, at) in [
        (EnemyKind::Chaser, v(13.0, 0.6, 2.0)),
        (EnemyKind::Chaser, v(47.0, 0.6, 1.0)),
        (EnemyKind::Spiky, v(55.0, 0.6, 0.0)),
        (EnemyKind::Chaser, v(16.0, 0.6, -2.5)),
        (EnemyKind::Chaser, v(33.0, 0.6, -1.0)),
        (EnemyKind::Spiky, v(50.0, 0.6, 1.0)),
    ] {
        l.add_enemy(kind, at, Vec3::Z);
    }
    for (lesson, player, x, y, z) in [
        (Lesson::Shoot, 0, 6.4, 4.2, -6.6),
        (Lesson::Shoot, 1, 11.1, 4.2, -6.6),
        (Lesson::DoubleJump, 0, 10.0, 8.0, -6.6),
        (Lesson::DoubleJump, 1, 16.5, 8.0, -6.6),
        (Lesson::Throw, 0, 31.3, 4.4, -6.6),
        (Lesson::Glide, 1, 26.2, 4.4, -6.6),
    ] {
        l.signs.push(Sign { lesson, player, pos: v(x, y, z), across: Vec3::X });
    }

    for (x, z, big) in [(10.0, 4.5, false), (38.5, 5.0, true), (43.5, -5.0, false), (58.0, 5.0, true)] {
        l.add_fruit(v(x, 0.8, z), big);
    }
    let mut coins = vec![];
    for (x, y, z, count) in
        [(6.0, 0.7, 0.0, 5), (14.5, 5.2, -5.5, 3), (22.5, 0.7, -1.0, 4), (44.0, 0.7, 3.0, 4), (50.5, 8.0, -4.0, 2), (16.3, 1.2, -6.0, 2), (37.3, 1.2, -6.0, 2)]
    {
        coins.extend((0..count).map(|i| v(x + i as f32 * 1.7, y, z)));
    }
    let floor = l.floor_mut();
    *floor = Floor {
        coins,
        key: Some(v(38.0, LEDGE + 1.0, -5.0)),
        goods: stall([(Ware::Lens, 5), (Ware::Boots, 10), (Ware::Weapon(FAN), 6), (Ware::Weapon(HOPPER), 8)]),
        rest: Some(0),
        finds: vec![(v(18.6, 5.2, -5.0), BOULDER), (v(53.0, 8.0, -4.0), STAR)],
        winds: vec![Wind { pos: v(29.0, 0.0, 2.0), radius: 2.0, height: 12.0, group: Some(WIND), on: false }],
        camps: vec![v(-1.8, 0.0, 3.2), v(2.5, 0.0, -3.0), v(22.2, 0.0, -3.0), v(43.2, 0.0, -3.0), v(58.5, 0.0, -4.0)],
        // 새 방으로 가는 문. 1번 방의 자리에 맞춰 앞뜰에 둔다.
        doors: vec![Door { to: Place::Rooms, pos: v(8.8, 0.0, -4.4) }],
        folks: chat::keeper(),
        boss: Some(Boss::new(Place::Garden, v(76.0, 1.8, 0.0), 1.5, 850.0)),
        ..floor.clone()
    };
    l
}

/// 팔랑의 동작. 그림도 이 번호를 본다.
pub mod act {
    pub const DRIFT: u32 = 0;
    pub const FAN: u32 = 1;
    pub const STOMP: u32 = 2;
    pub const SEEDS: u32 = 3;
    /// 바람막이. 지켜 줄 바람개비를 양쪽 끝에 꽂는다.
    pub const WALL: u32 = 4;
    /// 한쪽 끝으로 날아가 반대쪽으로 바람을 분다. `facing`이 바람의 방향이다.
    pub const GALE: u32 = 5;
}

/// `GALE`에서 바람이 부는 틱.
pub const BLOW: std::ops::Range<u32> = 90..240;
/// 바람이 미는 빠르기. 거슬러 달리면 제자리에서 버틴다.
const BLOW_SPEED: f32 = 3.5;
/// 건초를 남기는 마지막 씨앗의 크기.
pub(crate) const LAST_SEED: f32 = 1.1;
/// 사람이 부딪치지 않게 떠다닐 때 더 오르는 높이.
const HIGH: f32 = 2.6;
pub(crate) const BALE: f32 = 0.9;
/// 건초를 쳐 보내는 데 드는 방울의 피해. 기본 방울로 네 번이다.
pub(crate) const BALE_HP: f32 = 40.0;
const PINWHEEL_HP: f32 = 30.0;
/// 바람개비가 멈춰 있는 틱. 혼자면 반대쪽 끝까지 달려갈 수 있다.
const PINWHEEL_DOWN: u32 = 210;
const SOLO_PINWHEEL_DOWN: u32 = 720;

/// 비틀거리는 동안 바닥으로 내려앉는다. 하던 공격은 그만둔다.
pub(crate) fn slump(b: &mut Boss) {
    b.pos.y = (b.pos.y - 0.2).max(b.home.y - 0.3).min(b.pos.y);
    if b.act != act::DRIFT {
        b.act(act::DRIFT);
    }
}

/// 떠다니다가 떨어지는 씨앗, 바람개비 부채, 내려찍기를 차례로 쓴다. 제 물건인 건초부터 보인다.
/// 두 번째 단계에서는 바람막이로 시작하고 바람도 분다.
pub(crate) fn attack(b: &mut Boss, a: &mut Arena) {
    let prey = a.nearest(b.pos);
    let rage = b.rage();
    if b.act != act::GALE {
        b.face(prey);
    }
    a.land(PropKind::Bale, 2, 720);
    // 지키는 동안에는 그 밑으로 지나다닐 수 있게 높이 떠서 가운데에 머문다.
    let middle = Vec3::new((a.west + a.east) / 2.0, b.home.y + HIGH, 0.0);
    let float = b.home.y + (b.ticks as f32 * 0.08).sin() * 0.25;
    match b.act {
        act::FAN => {
            if b.ticks == 30 || rage && b.ticks == 55 {
                let count = if rage { 5 } else { 3 };
                for n in 0..count {
                    let turn = (n as f32 - (count - 1) as f32 / 2.0) * 0.32;
                    a.orb(b.pos.with_y(0.9), glam::Quat::from_rotation_y(turn) * b.facing * 9.0, 0.45);
                }
            }
            if b.ticks > 75 {
                b.act(act::DRIFT);
            }
        }
        act::STOMP => {
            // 솟았다가 내리꽂히면서 바닥에 고리를 퍼뜨린다.
            let t = b.ticks as f32;
            b.pos.y = if t < 40.0 { (b.home.y + t * 0.09).max(b.pos.y) } else { (b.pos.y - 0.45).max(b.home.y - 0.3) };
            if b.ticks == 52 || rage && b.ticks == 80 {
                a.ring(b.pos.with_y(0.0), 8.0);
            }
            if b.ticks > 110 {
                b.act(act::DRIFT);
            }
        }
        act::SEEDS => {
            let last = if rage { 120 } else { 76 };
            if b.ticks % 22 == 10 && b.ticks <= last {
                let at = prey.clamp(Vec3::new(a.west + 1.5, 0.0, -5.5), Vec3::new(a.east - 1.5, 9.0, 5.5));
                a.rock(at, if b.ticks == last { LAST_SEED } else { 0.9 }, 50);
            }
            if b.ticks > 140 {
                b.act(act::DRIFT);
            }
        }
        act::WALL => {
            // 가운데로 가야 양쪽 바람개비를 겨눌 때 앞을 가리지 않는다.
            b.pos.y = (b.pos.y + 0.12).min(middle.y);
            b.pos = b.pos.move_towards(middle, 0.12);
            if b.ticks == 45 && a.count(PropKind::Pinwheel) == 0 {
                [a.west + 3.0, a.east - 3.0].into_iter().for_each(|x| pinwheel(a, x));
                b.guard = true;
            }
            if b.ticks > 75 {
                b.act(act::DRIFT);
            }
        }
        act::GALE => {
            let (west, east) = (b.home.with_x(a.west + 2.5), b.home.with_x(a.east - 2.5));
            if b.ticks == 1 {
                // 사람에게서 먼 끝으로 간다.
                let gap = |end: Vec3| a.nearest(end).distance(end);
                b.facing = if gap(east) > gap(west) { Vec3::NEG_X } else { Vec3::X };
            }
            let end = if b.facing.x < 0.0 { east.x } else { west.x };
            // 옮겨 다닐 때는 사람이 부딪치지 않게 높이 난다.
            let (x, y) = match b.ticks {
                0..15 => (b.pos.x, middle.y),
                15..68 => (end, middle.y),
                68..240 => (end, float),
                240..256 => (end, middle.y),
                _ => (b.home.x, middle.y),
            };
            b.pos.x += (x - b.pos.x).clamp(-0.45, 0.45);
            b.pos.y += (y - b.pos.y).clamp(-0.2, 0.2);
            b.pos.z += (-b.pos.z).clamp(-0.1, 0.1);
            if BLOW.contains(&b.ticks) {
                a.push = b.facing * BLOW_SPEED;
                for bale in a.props.iter_mut().filter(|p| p.kind == PropKind::Bale && p.flung.is_none()) {
                    bale.pos.x = (bale.pos.x + a.push.x * DT).clamp(a.west + 1.5, a.east - 1.5);
                }
                let since = b.ticks - BLOW.start;
                if since % 35 == 10 {
                    let z = [prey.z, -4.0, 4.0, prey.z][since as usize / 35 % 4];
                    a.orb(Vec3::new(b.pos.x, 0.9, z) + b.facing * 1.5, b.facing * 6.0, 0.45);
                }
            }
            if b.ticks > 300 {
                b.act(act::DRIFT);
            }
        }
        _ => {
            // 단계가 바뀐 직후에는 새 순서의 처음부터 한다.
            if b.ticks == 1 && b.shield > 0 {
                b.round = 0;
            }
            // 무대를 좌우로 오가며 다음 공격을 고른다. 지키는 동안에는 가운데에 머문다.
            let side = if (b.round / 2).is_multiple_of(2) { 3.0 } else { -3.0 };
            let goal = if b.guard { middle } else { Vec3::new(b.home.x + side, float, side * 0.8) };
            b.pos = b.pos.move_towards(goal, if rage { 0.11 } else { 0.07 });
            if b.ticks > if rage || b.phase > 0 { 55 } else { 85 } {
                let turn = b.round as usize / 2;
                b.act(match [act::WALL, act::SEEDS, act::STOMP, act::GALE, act::FAN][turn % 5] {
                    _ if b.phase == 0 => [act::SEEDS, act::FAN, act::STOMP][turn % 3],
                    act::WALL if b.guard => act::FAN,
                    // 바람개비 앞에 선 사람 위로 날아들지 않는다.
                    act::GALE if b.guard => act::STOMP,
                    next => next,
                });
            }
        }
    }
}

pub(crate) fn pinwheel(a: &mut Arena, x: f32) {
    a.prop(PropKind::Pinwheel, Vec3::new(x, 1.3, -4.5), 1.1, PINWHEEL_HP, u32::MAX);
}

/// 물건을 건드렸을 때. 건드린 사람이 다치면 `true`.
pub(crate) fn touch(b: &mut Boss, a: &mut Arena, n: usize, how: Touch, who: usize) -> bool {
    let p = &mut a.props[n];
    let shot = match how {
        Touch::Bubble(damage, _) => {
            p.hp -= damage;
            true
        }
        Touch::Roll | Touch::Dash | Touch::Pound | Touch::Hook => false,
        Touch::Stomp | Touch::Bump => return false,
    };
    if shot && p.hp > 0.0 {
        return false;
    }
    if p.kind == PropKind::Bale {
        // 고양이가 가장 세게 굴린다.
        p.flung = Some(if shot { 30.0 } else if who == 0 { 70.0 } else { 50.0 });
        p.life = p.ticks + 180;
        return false;
    }
    p.hp = PINWHEEL_HP;
    if p.down == 0 {
        p.down = if a.solo { SOLO_PINWHEEL_DOWN } else { PINWHEEL_DOWN };
    }
    a.unlock(b, 240);
    false
}

/// 자동 입력이 싸우며 풀 장치. 갈 자리와, 그쪽으로 쏘기만 하면 되는지.
pub(crate) fn aid(w: &World, i: usize, _boss: &Boss) -> Option<(Vec3, bool)> {
    let mut wheels = w.level.floor.as_ref()?.props.iter().filter(|p| p.kind == PropKind::Pinwheel);
    // 둘이면 1P가 서쪽, 2P가 동쪽을 맡는다.
    let mine = if w.solo() { wheels.find(|p| p.down == 0) } else { wheels.nth(i).filter(|p| p.down == 0) };
    mine.map(|p| (p.pos, true))
}

/// 지금 해야 할 일. 화면 아래에 뜬다.
pub(crate) fn hint(b: &Boss, props: &[Prop]) -> Option<&'static str> {
    let wheels = || props.iter().filter(|p| p.kind == PropKind::Pinwheel);
    if b.act == act::GALE && b.ticks < BLOW.end {
        Some("바람을 거슬러 달려라")
    } else if wheels().any(|p| p.down > 0) {
        Some("남은 바람개비도 멈춰라!")
    } else if wheels().next().is_some() {
        Some("양쪽 바람개비를 쏴서 멈춰라")
    } else if props.iter().any(|p| p.kind == PropKind::Bale && p.flung.is_none()) {
        Some("달려와 굴러서 건초를 날려라")
    } else {
        None
    }
}

/// 정원을 끝까지 푸는 자동 입력.
pub(crate) fn bot(w: &World, i: usize) -> Input {
    let (Some(p), Some(g)) = (&w.players[i], &w.level.floor) else { return Input::default() };
    let v = Vec3::new;
    let press = w.tick % 4 < 2;
    let grounded = p.ground.is_some();
    let looks = |look: Look, at: Vec3| w.level.blocks.iter().any(|b| b.look == look && b.center.distance(at) < 0.1);
    let mut goal = v(83.0, 0.0, if i == 0 { -1.0 } else { 1.0 });
    let mut jump = false;
    let mut special = false;
    let mut attack = sees_enemy(w, i);
    if let Some(bar) = w.bar() {
        let lead = i == 0 || w.solo();
        if bar == Bar::Bell {
            goal = g.doors[0].pos + Vec3::Z;
            special = press && lead && goal.distance(p.pos) < 1.2;
        } else {
            // 선반 앞에서 두 번 뛰어, 윗면보다 높아지면 올라선다.
            let foot = v(ORB.x, 0.0, -2.4);
            goal = if !lead { v(12.0, 0.0, 2.0) } else if p.pos.y > SHELF + 0.5 { ORB } else { foot };
            jump = lead && (p.pos - foot).with_y(0.0).length() < 0.8 && (if grounded { press } else { p.vel.y > 0.0 || press });
        }
    } else if i == 1 && g.key.is_some() {
        // 바람이 불면 새가 되어 떠오른 뒤 선반으로 건너간다.
        let wind = &g.winds[0];
        goal = wind.pos;
        if wind.on {
            special = !grounded;
            jump = goal.distance(p.pos) < 1.2 || !grounded;
            if p.pos.y > 11.0 || !grounded && p.pos.y > LEDGE && !g.lifts(p.pos) {
                goal = v(38.0, 0.0, -5.0);
            }
        }
    } else if i == 0 && !w.party.has(Ware::Lens) {
        let lens = &g.goods[0];
        let coin = g.coins.iter().filter(|c| c.y < 1.0 && g.room(**c) == 1);
        let nearest = coin.min_by(|a, b| a.distance(p.pos).total_cmp(&b.distance(p.pos)));
        if w.party.purse < lens.price && let Some(&coin) = nearest {
            goal = coin;
        } else if w.level.blocks.iter().any(|b| b.look == Look::Cracked && b.half.y > 0.0) {
            goal = v(1.5, 0.0, 0.0);
            attack = p.facing.x < -0.9;
        } else {
            goal = lens.pos + Vec3::Z;
            special = press && goal.distance(p.pos) < 1.0;
        }
    } else if i == 0 && g.key.is_some() && w.solo() {
        let [first, second, _] = STEPS;
        let above = |step: Vec3| p.pos.y > step.y && (p.pos - step).with_y(0.0).length() < 1.6;
        if looks(Look::Ghost, first) || looks(Look::Ghost, second) {
            // 서쪽에서 동쪽을 보며 낮은 것은 서서, 높은 것은 뛰면서 쏜다.
            let lined = (p.pos.z - first.z).abs() < 0.4 && p.pos.x > 21.5 && p.pos.x < 24.5;
            goal = if lined { p.pos + Vec3::X * 0.4 } else { v(22.0, 0.0, first.z) };
            attack = lined && p.facing.x > 0.95;
            jump = attack && !looks(Look::Ghost, first) && (grounded || p.vel.y > 0.0);
        } else if grounded && above(second) || !grounded && p.pos.y > 1.6 && p.facing.x > 0.7 {
            goal = v(38.0, 0.0, first.z);
            jump = p.facing.x > 0.95 && (grounded || p.vel.y > 0.0 || p.pos.y < LEDGE + 1.0 && press);
        } else if grounded && above(first) || !grounded && p.pos.y > 1.6 && p.facing.x < -0.7 {
            goal = second;
            jump = p.facing.x < -0.95 && (grounded || p.vel.y > 0.0);
        } else {
            // 북쪽 벽이 막아 주므로 남쪽에서 뛰어오른다.
            let south = first + Vec3::Z * 3.0;
            let ready = (p.pos.x - first.x).abs() < 0.5 && p.pos.z < south.z + 0.5;
            goal = if ready { first } else { south };
            jump = ready && p.facing.z < -0.95 && (grounded || p.vel.y > 0.0);
        }
    } else if i == 0 && g.key.is_some() {
        let c = &w.level.crates[0];
        let plate = v(24.0, 0.0, 4.0);
        if c.held {
            goal = p.pos + (plate - p.pos).with_y(0.0).normalize_or_zero() * 2.0;
            special = press && p.pos.x > 21.0 && p.facing.dot((goal - p.pos).normalize_or_zero()) > 0.95;
        } else if c.pos.distance(c.home) < 0.5 {
            goal = c.pos;
            special = press && c.pos.distance(p.pos) < 1.8;
        } else {
            goal = v(36.0, 0.0, 1.0);
        }
    }

    Input { stick: walk(w, i, goal), jump, attack, special, ..Default::default() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::castle::BOUNTY;
    use crate::rpg::{GUST, FLAME};
    use crate::story::Scene;

    /// 새 방의 종은 이미 울렸다.
    fn garden(players: usize) -> World {
        let mut w = World::new(level());
        w.party.clear(Place::Garden);
        w.party.cleared.clear();
        w.party.cleared.push(Place::Rooms);
        (0..players).for_each(|i| w.join(i));
        wait(&mut w, 10);
        w
    }

    fn wait(w: &mut World, ticks: u32) {
        (0..ticks).for_each(|_| w.step([Input::default(); 2]));
    }

    fn state(w: &World) -> &Floor {
        w.level.floor.as_ref().unwrap()
    }

    fn put(w: &mut World, i: usize, x: f32, y: f32, z: f32) {
        w.players[i].as_mut().unwrap().pos = Vec3::new(x, y, z);
        wait(w, 5);
    }

    fn count(w: &World, look: Look) -> usize {
        w.level.blocks.iter().filter(|b| b.look == look && b.half.y > 0.0).count()
    }

    #[test]
    fn garden_can_be_finished_alone_and_together() {
        for (players, story) in [(1, false), (2, false), (1, true), (2, true)] {
            let mut w = garden(players);
            w.story = story;
            while w.finished.is_none() && w.tick < 60 * 240 {
                w.step([w.bot(0), w.bot(1)]);
            }
            let at: Vec<_> = w.players.iter().flatten().map(|p| p.pos).collect();
            assert!(w.finished.is_some(), "{players}인: {at:?} {:?}", state(&w));
            assert!(w.falls == 0 && w.faints < 3, "{}", w.faints);
            assert!(w.party.cleared.contains(&Place::Garden));
            assert_eq!(w.told.len(), if story { 6 } else { 0 }, "{players}인 {:?}", w.told);
            println!("{players}인 {:.1}초", w.finished.unwrap() as f32 / 60.0);
        }
    }

    #[test]
    fn shots_reveal_what_is_hidden() {
        let mut w = garden(1);
        w.level.enemies.clear();
        let shoot = Input { attack: true, ..Default::default() };
        put(&mut w, 0, 4.0, 0.5, 0.0);
        w.players[0].as_mut().unwrap().facing = Vec3::NEG_X;
        w.step([shoot, Input::default()]);
        wait(&mut w, 30);
        assert_eq!(count(&w, Look::Cracked), 0);
        // 드러나기 전의 발판은 그대로 지나간다.
        assert!(w.level.blocks.iter().filter(|b| b.look == Look::Ghost).all(|b| b.push_out(b.center, 0.5).is_none()));
        put(&mut w, 0, 26.0, 0.5, -5.0);
        w.players[0].as_mut().unwrap().facing = Vec3::X;
        w.step([shoot, Input::default()]);
        wait(&mut w, 30);
        assert_eq!((count(&w, Look::Ghost), count(&w, Look::Found)), (2, 1));
    }

    #[test]
    fn exit_needs_the_key() {
        let mut w = garden(1);
        put(&mut w, 0, 59.0, 0.5, 0.0);
        wait(&mut w, 60);
        assert_eq!(w.level.gates[0].t, 0.0);
        w.level.floor_mut().key = None;
        wait(&mut w, 60);
        assert_eq!(w.level.gates[0].t, 1.0);
    }

    /// 새 방의 종, 선반의 구슬 차례로 앞뜰의 빗장이 풀린다.
    #[test]
    fn yard_opens_after_the_bell_and_the_beast() {
        for (cleared, beast, bar) in [
            (None, false, Some(Bar::Bell)),
            (None, true, Some(Bar::Bell)),
            (Some(Place::Rooms), false, Some(Bar::Beast)),
            (Some(Place::Rooms), true, None),
            (Some(Place::Garden), true, None),
        ] {
            let mut w = World::new(level());
            w.join(0);
            cleared.into_iter().for_each(|p| w.party.clear(p));
            if beast {
                w.party.learn(Skill::Beast);
            }
            assert_eq!(w.bar(), bar);
            put(&mut w, 0, 18.5, 0.5, 0.0);
            assert!(w.at_bar(w.players[0].as_ref().unwrap().pos));
            wait(&mut w, 60);
            assert_eq!(w.level.gates[1].t == 1.0, bar.is_none(), "{cleared:?} {beast}");
        }
    }

    /// 변신의 구슬은 2단 점프를 배운 뒤에만 닿는다.
    #[test]
    fn beast_orb_needs_the_double_jump() {
        for player in [0, 1] {
            for (doubles, reached) in [(false, false), (true, true)] {
                let mut w = World::new(level());
                w.level.enemies.clear();
                w.party.cleared.push(Place::Rooms);
                if doubles {
                    w.party.learn(Skill::DoubleJump);
                }
                w.join(player);
                for _ in 0..60 * 15 {
                    w.step([w.bot(0), w.bot(1)]);
                }
                assert_eq!(w.can(Skill::Beast), reached, "{player} {doubles}");
            }
        }
    }

    #[test]
    fn wind_lifts_only_the_bird_and_only_while_pressed() {
        let glide = |w: &World| Input { jump: true, special: w.players[1].as_ref().unwrap().ground.is_none(), ..Default::default() };
        for (pressed, lifted) in [(false, false), (true, true)] {
            let mut w = garden(2);
            put(&mut w, 0, if pressed { 24.0 } else { 21.5 }, 0.5, 4.0);
            put(&mut w, 1, 29.0, 0.5, 2.0);
            let mut top: f32 = 0.0;
            for _ in 0..180 {
                w.step([Input::default(), glide(&w)]);
                top = top.max(w.players[1].as_ref().unwrap().pos.y);
            }
            assert_eq!(top > LEDGE + 1.0, lifted, "{top}");
        }
    }

    #[test]
    fn key_is_out_of_reach_until_something_helps() {
        // 선반 옆에서 가장 높이 뛰어도 장화 없이는 오르지 못한다.
        for (boots, reached) in [(false, false), (true, true)] {
            let mut w = garden(1);
            if boots {
                w.party.wares.push(Ware::Boots);
            }
            let mut found = false;
            for again in 20..60 {
                put(&mut w, 0, 32.0, 0.5, -5.0);
                for t in 0..100 {
                    let stick = glam::Vec2::new(if t > again { 1.0 } else { 0.0 }, 0.0);
                    w.step([Input { stick, jump: t != again, ..Default::default() }, Input::default()]);
                }
                found |= state(&w).key.is_none();
            }
            assert_eq!(found, reached, "장화 {boots}");
        }
    }

    #[test]
    fn shop_takes_exactly_the_price() {
        let mut w = garden(1);
        let boots = state(&w).goods[1].clone();
        let press = Input { special: true, ..Default::default() };
        for (purse, bought, left) in [(9, false, 9), (12, true, 2), (12, true, 12)] {
            w.party.purse = purse;
            put(&mut w, 0, boots.pos.x, 0.5, -2.2);
            w.step([press, Input::default()]);
            assert_eq!((w.party.has(Ware::Boots), w.party.purse), (bought, left));
        }
        let g = state(&w);
        // 동전을 다 모으고 적을 다 쓰러뜨리면 모두 살 수 있다.
        let all = g.coins.len() as u32 + BOUNTY * w.level.enemies.len() as u32;
        assert!(all >= g.goods.iter().map(|g| g.price).sum(), "{all}");
    }

    #[test]
    fn found_and_bought_weapons_are_equipped() {
        let mut w = garden(2);
        w.party.purse = 6;
        put(&mut w, 1, -8.8, 0.5, -2.2);
        w.step([Input::default(), Input { special: true, ..Default::default() }]);
        assert_eq!((w.heroes[1].weapon, w.heroes[0].weapon), (FAN, 0));
        put(&mut w, 0, 18.6, 5.0, -5.0);
        assert_eq!(w.heroes[0].weapon, BOULDER);
        // 무기는 함께 쓰므로 상대가 구한 것으로도 바꿀 수 있다.
        w.step([Input { swap: true, ..Default::default() }, Input::default()]);
        assert_eq!(w.heroes[0].weapon, 0);
        wait(&mut w, 1);
        w.step([Input { swap: true, ..Default::default() }, Input::default()]);
        assert_eq!(w.heroes[0].weapon, FAN);
    }

    #[test]
    fn first_earth_explains_the_clothes_once() {
        let mut w = World::new(level());
        w.story = true;
        w.join(0);
        put(&mut w, 0, 18.6, 5.0, -5.0);
        assert_eq!((w.heroes[0].weapon, w.talk.take().map(|t| t.scene)), (BOULDER, Some(Scene::Earth)));
        wait(&mut w, 1);
        assert_eq!(w.talk.take().map(|t| t.scene), Some(Scene::Start));
        wait(&mut w, 5);
        assert!(w.talk.is_none());
    }

    #[test]
    fn hopper_does_not_pass_through_walls() {
        for gap in 0..15 {
            let mut w = garden(1);
            w.level.enemies.clear();
            put(&mut w, 0, 19.0 - gap as f32 * 0.1, 0.5, -4.0);
            w.heroes[0].weapon = HOPPER;
            w.players[0].as_mut().unwrap().facing = Vec3::X;
            w.step([Input { attack: true, ..Default::default() }, Input::default()]);
            assert_eq!(w.shots.len(), 1);
            while let Some(shot) = w.shots.first() {
                assert!(shot.pos.x < 20.0, "{gap}");
                wait(&mut w, 1);
            }
        }
    }

    #[test]
    fn late_friend_and_late_shop_still_get_their_scenes() {
        let mut w = World::new(level());
        w.story = true;
        w.join(0);
        wait(&mut w, 5);
        w.join(1);
        let skip = |w: &mut World| {
            let mut lines = 1;
            while w.talk.as_mut().is_some_and(|t| t.advance()) {
                lines += 1;
            }
            w.talk = None;
            lines
        };
        assert_eq!(skip(&mut w), 16);
        w.level.floor_mut().key = None;
        put(&mut w, 0, -5.0, 0.5, 0.0);
        for scene in [Scene::Key, Scene::Shop] {
            wait(&mut w, 2);
            assert_eq!(w.talk.as_ref().map(|t| t.scene), Some(scene));
            skip(&mut w);
        }
    }

    fn palang(w: &mut World) -> &mut Boss {
        w.level.floor_mut().boss.as_mut().unwrap()
    }

    /// 두 번째 단계에서 `act`를 막 시작한 싸움.
    fn duel(who: &[usize], act: u32) -> World {
        let mut w = crate::boss::tests::arena(Place::Garden, 0, who);
        wait(&mut w, 1);
        let b = palang(&mut w);
        (b.phase, b.hp, b.shield) = (1, b.max * 0.54, 0);
        b.act(act);
        w
    }

    fn kinds(w: &World, kind: PropKind) -> Vec<&Prop> {
        state(w).props.iter().filter(|p| p.kind == kind).collect()
    }

    /// `at`의 서쪽에서 달려와 구른다.
    fn roll(w: &mut World, i: usize, at: Vec3) {
        let p = w.players[i].as_mut().unwrap();
        (p.pos, p.vel) = (Vec3::new(at.x - 3.0, 0.5, at.z), Vec3::X * 11.0);
        let mut inputs = [Input::default(); 2];
        inputs[i].roll = true;
        (0..25).for_each(|_| w.step(inputs));
    }

    #[test]
    fn last_seed_becomes_a_bale() {
        let mut w = duel(&[0], act::SEEDS);
        wait(&mut w, 100);
        assert!(kinds(&w, PropKind::Bale).is_empty());
        wait(&mut w, 110);
        let bales = kinds(&w, PropKind::Bale);
        assert!(bales.len() == 1 && bales[0].pos.y == BALE, "{bales:?}");
        // 그대로 두면 사라진다.
        palang(&mut w).ticks = 0;
        for _ in 0..730 {
            palang(&mut w).act(act::DRIFT);
            wait(&mut w, 1);
        }
        assert!(kinds(&w, PropKind::Bale).is_empty());
    }

    #[test]
    fn anyone_can_send_a_bale_back() {
        let at = Vec3::new(70.0, BALE, 4.0);
        let hurt = |i: usize, shots: u32| {
            let mut w = duel(&[i], act::DRIFT);
            palang(&mut w).ticks = 2;
            w.level.floor_mut().props.clear();
            let (props, hazards) = (&mut vec![], &mut vec![]);
            Arena { prey: vec![], hazards, props, solo: true, push: Vec3::ZERO, west: 61.0, east: 86.0 }.prop(PropKind::Bale, at, BALE, BALE_HP, 720);
            w.level.floor_mut().props.append(props);
            let hp = palang(&mut w).hp;
            if shots == 0 {
                roll(&mut w, i, at);
            }
            (0..shots).for_each(|_| assert!(w.shoot_prop(at, 0.3, 10.0, None, i)));
            (0..60).for_each(|_| {
                palang(&mut w).ticks = 2;
                wait(&mut w, 1);
            });
            hp - palang(&mut w).hp
        };
        let [cat, bird, bubbles, few] = [hurt(0, 0), hurt(1, 0), hurt(0, 4), hurt(0, 3)];
        assert!(cat > bird && bird > bubbles && bubbles > 0.0 && few == 0.0, "{cat} {bird} {bubbles} {few}");
    }

    /// 바람개비 둘을 `gap`틱 사이로 멈추면 지키는 힘이 풀리는지.
    fn breaks(who: &[usize], gap: u32) -> bool {
        let mut w = duel(who, act::WALL);
        wait(&mut w, 50);
        assert!(palang(&mut w).guard);
        let at = [0, 1].map(|n| kinds(&w, PropKind::Pinwheel)[n].pos);
        roll(&mut w, who[0], at[0]);
        assert_eq!((kinds(&w, PropKind::Pinwheel)[0].down > 0, palang(&mut w).guard), (true, true));
        for _ in 0..gap {
            palang(&mut w).act(act::DRIFT);
            wait(&mut w, 1);
        }
        (0..3).for_each(|_| assert!(w.shoot_prop(at[1], 0.3, 10.0, None, *who.last().unwrap())));
        let b = palang(&mut w);
        let broke = !b.guard && b.dazed > 200;
        wait(&mut w, 1);
        assert_eq!(kinds(&w, PropKind::Pinwheel).is_empty(), broke);
        broke
    }

    #[test]
    fn pinwheels_must_rest_together() {
        for (who, gap, broke) in [(&[0][..], 600, true), (&[1], 600, true), (&[0], 740, false), (&[0, 1], 150, true), (&[0, 1], 220, false)] {
            assert_eq!(breaks(who, gap), broke, "{who:?} {gap}");
        }
    }

    /// 방울만 쏘는 자동 입력도 혼자서든 둘이서든 바람막이를 푼다.
    #[test]
    fn bubbles_alone_break_the_guard() {
        for who in [&[0][..], &[1], &[0, 1]] {
            let mut w = duel(who, act::WALL);
            wait(&mut w, 50);
            let start = w.tick;
            while palang(&mut w).guard {
                w.step([w.bot(0), w.bot(1)]);
                assert!(w.tick - start < 60 * 20, "{who:?}");
            }
        }
    }

    #[test]
    fn gale_pushes_but_can_be_held_and_stays_inside() {
        for x in [66.0, 81.0] {
            for hold in [false, true] {
                let mut w = duel(&[0, 1], act::GALE);
                for i in 0..2 {
                    let p = w.players[i].as_mut().unwrap();
                    (p.pos, p.invulnerable) = (Vec3::new(x, 0.5, 1.5 - 3.0 * i as f32), 1000);
                }
                wait(&mut w, BLOW.start - 1);
                let b = palang(&mut w);
                let (from, wind) = (b.pos, b.facing);
                assert!((from.x - x).abs() > 12.0 && wind.x * (x - from.x) > 0.0, "{from} {wind}");
                let start = w.players[0].as_ref().unwrap().pos;
                for _ in BLOW {
                    let stick = [0, 1].map(|i| {
                        let against = if hold { -wind } else { Vec3::ZERO };
                        glam::Vec2::new(against.dot(w.cameras[i].right()), against.dot(w.cameras[i].heading))
                    });
                    w.step(stick.map(|stick| Input { stick, ..Default::default() }));
                }
                for p in w.players.iter().flatten() {
                    let moved = (p.pos - start).dot(wind);
                    assert!((61.0..86.0).contains(&p.pos.x), "{}", p.pos);
                    assert!(if hold { moved < 0.5 } else { moved > 3.0 }, "{x} {hold} {moved}");
                    // 바람을 맞으며 보스를 겨눌 수 있다.
                    assert!(p.facing.dot(-wind) > 0.9);
                }
            }
        }
    }

    /// 메뉴로 돌아가 불을 먼저 찾았으면, 불을 찾으러 가자는 말은 나오지 않는다.
    #[test]
    fn exit_scene_fits_what_is_already_found() {
        for (cleared, said) in [(vec![Place::Garden], true), (vec![Place::Garden, Place::Clock], false)] {
            let mut w = World::new(level());
            w.story = true;
            w.told = vec![Scene::Start, Scene::Key];
            w.party.cleared = cleared;
            w.join(0);
            let floor = w.level.floor_mut();
            floor.key = None;
            let boss = floor.boss.as_mut().unwrap();
            (boss.awake, boss.hp) = (true, 0.0);
            w.level.floor_mut().signed = true;
            put(&mut w, 0, 83.0, 0.5, 0.0);
            assert!(w.finished.is_some());
            assert_eq!(w.talk.is_some_and(|t| t.scene == Scene::Exit), said);
        }
    }

    #[test]
    fn talking_stops_the_world() {
        let mut w = World::new(level());
        w.story = true;
        w.join(0);
        wait(&mut w, 5);
        let (tick, hp) = (w.tick, w.heroes[0].hp);
        assert!(w.talk.is_some());
        wait(&mut w, 300);
        assert_eq!((w.tick, w.heroes[0].hp), (tick, hp));
        // 대시로 건너뛴 버튼이 대시가 되지는 않는다.
        let dash = Input { dash: true, ..Default::default() };
        w.step([dash, Input::default()]);
        w.step([dash, Input::default()]);
        assert!(w.talk.is_none() && w.players[0].as_ref().unwrap().dash == 0);
    }

    /// 막힌 선반 밑은 맞는 대롱으로만 열리고, 열면 동전을 주울 수 있다.
    #[test]
    fn sealed_shelves_need_the_right_wind() {
        for (x, z, right, wrong) in [(16.5, -2.6, GUST, FLAME), (37.5, -2.0, FLAME, GUST)] {
            let mut w = World::new(level());
            w.join(0);
            w.level.enemies.clear();
            w.players[0].as_mut().unwrap().pos = Vec3::new(x, 1.0, z);
            let coins = w.level.floor.as_ref().unwrap().coins.len();
            for (weapon, opens) in [(wrong, false), (right, true)] {
                w.heroes[0].weapon = weapon;
                for t in 0..240 {
                    let stick = glam::Vec2::new(if t % 80 < 40 { 0.4 } else { -0.4 }, 1.0);
                    w.step([Input { stick, attack: t % 20 == 0, ..Default::default() }, Input::default()]);
                }
                assert_eq!(w.level.floor.as_ref().unwrap().coins.len() < coins, opens, "대롱 {weapon}, x {x}");
            }
        }
    }

    /// 바람막이가 무너진 팔랑은 바닥에 내려앉고, 깨어나서 바람막이를 되풀이하지 않는다.
    #[test]
    fn a_broken_wall_is_not_put_up_again() {
        let mut w = duel(&[0, 1], act::WALL);
        wait(&mut w, 60);
        assert!(palang(&mut w).pos.y > 3.0);
        (0..2).for_each(|i| w.touch(i, Touch::Roll, i));
        assert!(palang(&mut w).dazed > 200);
        wait(&mut w, 30);
        let b = palang(&mut w);
        assert!(b.pos.y < b.home.y, "{}", b.pos);
        while palang(&mut w).dazed > 0 {
            wait(&mut w, 1);
        }
        for _ in 0..200 {
            assert!(palang(&mut w).act != act::WALL && kinds(&w, PropKind::Pinwheel).is_empty());
            wait(&mut w, 1);
        }
    }
}
