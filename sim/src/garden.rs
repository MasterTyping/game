//! 성 1층 "바람의 정원".
//!
//! 숨은 상점 | 앞뜰(시작) | 바람 뜰(열쇠) | 뒤뜰 | 팔랑의 무대

use glam::Vec3;

use crate::boss::{Arena, Boss, Prop, Touch};
use crate::castle::{DEPTH, DOOR_HEIGHT, Door, Floor, Good, Place, Wind, sees_enemy, walk};
use crate::level::{EnemyKind, Lesson, Level, Look, Sign, SwitchKind};
use crate::rpg::{Element, FAN, BOULDER, HOPPER, STAR, Skill, Ware};
use crate::{Bar, Input, World, chat};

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
        boss: Some(Boss::new(Place::Garden, v(76.0, 1.8, 0.0), 1.5, 550.0)),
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
}

/// 떠다니다가 바람개비 부채, 내려찍기, 떨어지는 씨앗을 차례로 쓴다.
pub(crate) fn attack(b: &mut Boss, a: &mut Arena) {
    let prey = a.nearest(b.pos);
    let rage = b.rage();
    b.face(prey);
    let float = b.home.y + (b.ticks as f32 * 0.08).sin() * 0.25;
    match b.act {
        act::FAN => {
            if b.ticks == 30 || rage && b.ticks == 55 {
                let count = if rage { 5 } else { 3 };
                for n in 0..count {
                    let turn = (n as f32 - (count - 1) as f32 / 2.0) * 0.32;
                    a.orb(b.pos - Vec3::Y * 0.9, glam::Quat::from_rotation_y(turn) * b.facing * 9.0, 0.45);
                }
            }
            if b.ticks > 75 {
                b.act(act::DRIFT);
            }
        }
        act::STOMP => {
            // 솟았다가 내리꽂히면서 바닥에 고리를 퍼뜨린다.
            let t = b.ticks as f32;
            b.pos.y = if t < 40.0 { b.home.y + t * 0.09 } else { (b.pos.y - 0.45).max(b.home.y - 0.3) };
            if b.ticks == 52 || rage && b.ticks == 80 {
                a.ring(b.pos.with_y(0.0), 8.0);
            }
            if b.ticks > 110 {
                b.act(act::DRIFT);
            }
        }
        act::SEEDS => {
            if b.ticks % 22 == 10 && b.ticks < if rage { 130 } else { 80 } {
                a.rock(prey, 0.9, 50);
            }
            if b.ticks > 140 {
                b.act(act::DRIFT);
            }
        }
        _ => {
            // 무대를 좌우로 오가며 다음 공격을 고른다.
            let side = if (b.round / 2).is_multiple_of(2) { 3.0 } else { -3.0 };
            let goal = Vec3::new(b.home.x + side, float, side * 0.8);
            b.pos = b.pos.move_towards(goal, if rage { 0.11 } else { 0.07 });
            if b.ticks > if rage { 55 } else { 85 } {
                b.act([act::FAN, act::STOMP, act::SEEDS][b.round as usize / 2 % 3]);
            }
        }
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
}
