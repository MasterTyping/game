//! 성 1층 "바람의 정원".
//!
//! 앞마당(시작, 숨은 상점의 문) | 나선 나무 | 긴 풀밭 | 산울타리 미로 | 바람 풍차 | 성벽 | 팔랑의 무대
//! 앞마당에서 갈라졌다가 돌아오고, 능력을 얻을 때마다 더 높은 문에 닿는다. 성벽부터는 무대까지 한 길이다.

use glam::Vec3;

use crate::boss::{Arena, Boss, Prop, PropKind, Touch};
use crate::castle::{APART, DEPTH, HEDGE, Place};
use crate::level::Level;
use crate::rpg::Skill;
use crate::rooms::Bot;
use crate::{DT, Input, World};

mod maze;
mod meadow;
mod mill;
mod tree;
mod wall;
mod yard;

// 방마다 스무 개씩 쓰는 스위치 번호. 첫 번호는 방을 끝내면 켜진다.
pub(crate) const TREE: usize = 20;
pub(crate) const MEADOW: usize = 40;
pub(crate) const MAZE: usize = 60;
pub(crate) const MILL: usize = 80;
pub(crate) const WALL: usize = 100;
/// 미로와 풍차의 반쪽 열쇠. 둘 다 켜지면 성벽으로 가는 문이 열린다.
pub(crate) const HALVES: usize = 9;

/// 앞마당, 나무, 풀밭, 미로, 풍차, 성벽, 무대. 무대의 폭은 보스의 움직임에 맞춘 것이다.
const ARENA_WIDE: f32 = 25.0;
pub const SPANS: [[f32; 2]; 7] = {
    let wide = [yard::WIDE, tree::WIDE, meadow::WIDE, maze::WIDE, mill::WIDE, wall::WIDE, ARENA_WIDE];
    let mut spans = [[0.0; 2]; 7];
    let (mut n, mut west) = (0, 0.0);
    while n < 7 {
        spans[n] = [west, west + wide[n]];
        west += wide[n] + APART;
        n += 1;
    }
    spans
};

pub(crate) fn level() -> Level {
    let arena = SPANS[6][0];
    let mut l = Level::rooms(Place::Garden, &SPANS, arena + 21.0);
    let v = Vec3::new;
    yard::build(&mut l);
    let builds: [fn(&mut Level, f32); 5] = [tree::build, meadow::build, maze::build, mill::build, wall::build];
    for (build, [west, _]) in builds.into_iter().zip(&SPANS[1..]) {
        build(&mut l, *west);
    }
    l.chamber(SPANS[6], [-DEPTH, DEPTH], [10.0, 10.0, 10.0, HEDGE]);
    l.floor_mut().camps.push(v(arena + 2.5, 0.0, 4.0));

    // 방마다 들어가는 문과, 끝낸 뒤 나오는 문이 다르다. 순서는 `yard::DOORS`와 같다.
    let ends = [(tree::ENTER, tree::LEAVE, TREE), (meadow::ENTER, meadow::LEAVE, MEADOW), (maze::ENTER, maze::LEAVE, MAZE), (mill::ENTER, mill::LEAVE, MILL)];
    let locks = [(Skill::DoubleJump, None), (Skill::DoubleJump, Some(TREE)), (Skill::Beast, None), (Skill::Beast, None)];
    for (n, ((skill, group), (enter, leave, done))) in locks.into_iter().zip(ends).enumerate() {
        let west = Vec3::X * SPANS[n + 1][0];
        l.passage([(yard::DOORS[n * 2], Vec3::Z), (west + enter.0, enter.1)], Some(skill), group);
        l.passage([(west + leave.0, leave.1), (yard::DOORS[n * 2 + 1], Vec3::Z)], None, Some(done));
    }
    let wall = Vec3::X * SPANS[5][0];
    l.passage([(yard::DOORS[8], Vec3::Z), (wall + wall::ENTER.0, wall::ENTER.1)], Some(Skill::Beast), Some(HALVES));
    l.passage([(wall + wall::LEAVE, Vec3::NEG_X), (v(arena + 2.0, 0.0, 0.0), Vec3::X)], None, Some(WALL));
    l.floor_mut().boss = Some(Boss::new(Place::Garden, v(arena + 15.0, 1.8, 0.0), 1.5, 850.0));
    l
}

/// 맞물린 열쇠를 들고 있고, 아직 성벽에 들어가지 않았는지.
pub fn holds_key(w: &World) -> bool {
    w.level.group_on(HALVES, w.tick) && w.level.floor.as_ref().is_some_and(|f| !f.visited[5])
}

/// 문 너머의 이름과, 잠겨 있을 때 할 일. 번호와 쪽은 `passages`의 것이다.
pub fn door(w: &World, n: usize, side: usize) -> (&'static str, &'static str) {
    let beast = !w.can(Skill::Beast);
    match n {
        // 되돌아 나가는 쪽
        0..9 if n.is_multiple_of(2) == (side == 1) => ("앞마당", "이 방을 끝내면 열린다"),
        1 => ("쌍둥이 나선 나무의 뒷문", "안에서 종을 울리면 열린다"),
        3 => ("긴 풀밭의 뒷문", "안에서 종을 울리면 열린다"),
        5 => ("산울타리 미로의 뒷문", "안에서 종을 울리면 열린다"),
        7 => ("바람 풍차의 뒷문", "안에서 종을 울리면 열린다"),
        0 => ("쌍둥이 나선 나무", "둥근 문 너머에서 바람을 되찾아야 열린다"),
        2 => ("긴 풀밭", "나선 나무의 종을 울려야 열린다"),
        4 => ("산울타리 미로", "긴 풀밭에서 변신을 배워야 열린다"),
        6 => ("바람 풍차", "긴 풀밭에서 변신을 배워야 열린다"),
        8 if beast => ("성벽", "긴 풀밭에서 변신을 배워야 열린다"),
        8 => ("성벽", "미로와 풍차의 반쪽 열쇠가 모두 있어야 열린다"),
        _ if side == 1 => ("성벽", ""),
        _ => ("팔랑의 무대", "성벽 끝의 종을 울려야 열린다"),
    }
}

/// 할 일 줄에 적을 것. 무대에서는 보스의 것을 쓴다.
pub(crate) fn goal(w: &World) -> Option<&'static str> {
    let on = |group| w.level.group_on(group, w.tick);
    Some(match w.room()? {
        0 if !w.can(Skill::DoubleJump) => "둥근 문으로 들어가자",
        0 if !on(TREE) => "나선 나무로 가자",
        0 if !on(MEADOW) => "긴 풀밭으로 가자",
        0 if !on(HALVES) => "반쪽 열쇠 둘을 찾자",
        0 => "성벽으로 오르자",
        1 if !on(TREE) => tree::goal(w),
        2 if !on(MEADOW) => meadow::goal(w),
        3 if !on(MAZE) => maze::goal(w),
        4 if !on(MILL) => mill::goal(w),
        5 => wall::goal(w),
        6 => return None,
        _ => "열린 문으로 나가자",
    })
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
    let (Some(p), Some(floor)) = (&w.players[i], &w.level.floor) else { return Input::default() };
    let bot = Bot::new(w, i, p);
    let on = |group| w.level.group_on(group, w.tick);
    // 문은 둘을 함께 옮기므로 한 사람만 누른다. 짝이 못 오는 자리에 있으면 온 사람이 누른다.
    let through = |at: Vec3| {
        let lead = i == 0 || w.players[0].as_ref().is_none_or(|p| p.pos.distance(at) > 4.0);
        let near = at.distance(p.pos) < 1.8 && p.ground.is_some();
        near.then(|| Input { special: lead && !p.held.special, ..Input::default() })
    };
    let gate = |n: usize| floor.passages[n].ends[0].0;
    let room = floor.room(p.pos);
    let at = SPANS[room][0];
    match room {
        0 => {
            let to = match () {
                _ if !w.party.cleared.contains(&Place::Rooms) => floor.doors[0].pos,
                _ if !on(TREE) => gate(0),
                _ if !on(MEADOW) => gate(2),
                _ if !on(MAZE) => gate(4),
                _ if !on(MILL) => gate(6),
                _ => gate(8),
            };
            through(to).unwrap_or_else(|| yard::bot(&bot, to))
        }
        1 if !on(TREE) => tree::bot(&bot, at),
        2 if !on(MEADOW) => meadow::bot(&bot, at),
        3 if !on(MAZE) => maze::bot(&bot, at),
        4 if !on(MILL) => mill::bot(&bot, at),
        1..5 => through(gate(room * 2 - 1)).unwrap_or_else(|| bot.walk(gate(room * 2 - 1))),
        5 => through(gate(9)).filter(|_| on(WALL)).unwrap_or_else(|| wall::bot(&bot, at)),
        _ => bot.walk(Vec3::new(at + 22.0, 0.0, bot.lane)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::castle::Floor;
    use crate::level::{Block, Look};
    use crate::rpg::{BOULDER, Element, FAN, FLAME, GUST, HOPPER, STAR, Ware};
    use crate::story::Scene;

    /// 무대의 서쪽 끝.
    const STAGE: f32 = SPANS[6][0];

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

    /// 진행을 재는 시험. 층마다 걸린 시간과 걸은 거리를 보여 준다.
    #[test]
    fn walks_through_every_room() {
        for players in [&[0][..], &[1], &[0, 1]] {
            let mut w = World::new(level());
            w.party.clear(Place::Rooms);
            players.iter().for_each(|&i| w.join(i));
            let (mut walked, mut spent) = ([0.0; SPANS.len()], [0; SPANS.len()]);
            while w.finished.is_none() {
                assert!(w.tick < 60 * 900, "{players:?} {:?} {:?}", w.room(), w.players.iter().flatten().map(|p| p.pos).collect::<Vec<_>>());
                w.step([w.bot(0), w.bot(1)]);
                let room = w.room().unwrap();
                walked[room] += w.players.iter().flatten().next().map_or(0.0, |p| p.pos.distance(p.prev_pos).min(1.0));
                spent[room] += 1;
            }
            println!("{players:?}: 방마다 {:?}초, {walked:.0?}m, 모두 {:.0}m, 떨어짐 {}, 기절 {}", spent.map(|t| t / 60), walked.iter().sum::<f32>(), w.falls, w.faints);
        }
    }

    #[test]
    fn garden_can_be_finished_alone_and_together() {
        for (players, story) in [(1, false), (2, false), (1, true), (2, true)] {
            let mut w = garden(players);
            w.story = story;
            while w.finished.is_none() && w.tick < 60 * 900 {
                w.step([w.bot(0), w.bot(1)]);
            }
            let at: Vec<_> = w.players.iter().flatten().map(|p| p.pos).collect();
            assert!(w.finished.is_some(), "{players}인: {at:?} {:?}", state(&w));
            assert!(w.falls == 0 && w.faints < 3, "{}", w.faints);
            assert!(w.party.cleared.contains(&Place::Garden));
            assert_eq!(w.told.len(), if story { 5 } else { 0 }, "{players}인 {:?}", w.told);
            println!("{players}인 {:.1}초", w.finished.unwrap() as f32 / 60.0);
        }
    }

    /// 앞마당에 선 한 사람. 새 방을 다녀왔고, `on`의 종은 울렸다.
    fn yard(player: usize, on: &[usize], skills: &[Skill]) -> World {
        let mut w = World::new(level());
        w.level.enemies.clear();
        w.party.cleared.push(Place::Rooms);
        skills.iter().for_each(|&s| w.party.learn(s));
        w.level.switches.iter_mut().filter(|s| on.contains(&s.group)).for_each(|s| s.on_until = u32::MAX);
        w.join(player);
        wait(&mut w, 1);
        w
    }

    /// 이정표 `camp`에서 시작한다. 성벽이면 앞의 방들은 다 끝냈다.
    fn from_camp(who: &[usize], camp: usize) -> World {
        let mut w = World::new(level());
        let floor = w.level.floor_mut();
        let late = floor.room(floor.camps[camp]) == 5;
        floor.camp = Some(camp);
        w.party.cleared.push(Place::Rooms);
        Place::Rooms.skills().iter().for_each(|&s| w.party.learn(s));
        if late {
            w.party.learn(Skill::Beast);
            w.level.switches.iter_mut().filter(|s| s.group < WALL).for_each(|s| s.on_until = u32::MAX);
        }
        who.iter().for_each(|&i| w.join(i));
        w
    }

    /// 앞마당이면 나무의 종을, 성벽이면 무대를 볼 때까지 간다. `flip`의 틱에는 그 사람이 들어오거나 나간다.
    fn next(w: &mut World, flip: Option<(u32, usize)>, about: &str) {
        let wall = w.room() == Some(5);
        // 첫 틱에는 모든 스위치가 켜져 있다고 나온다.
        w.step([Input::default(); 2]);
        while if wall { w.room() != Some(6) } else { !w.level.group_on(TREE, w.tick) } {
            assert!(w.tick < 60 * 200, "{about} {flip:?} {:?}", w.players.iter().flatten().map(|p| p.pos - Vec3::X * SPANS[w.room().unwrap()][0]).collect::<Vec<_>>());
            if let Some((_, i)) = flip.filter(|f| f.0 == w.tick) {
                if w.players[i].is_some() { w.leave(i) } else { w.join(i) }
            }
            w.step([w.bot(0), w.bot(1)]);
        }
    }

    #[test]
    fn every_camp_of_the_yard_and_the_wall_leads_on() {
        let level = level();
        let floor = level.floor.as_ref().unwrap();
        for camp in (0..floor.camps.len()).filter(|&c| [0, 5].contains(&floor.room(floor.camps[c]))) {
            for who in [&[0][..], &[1], &[0, 1]] {
                next(&mut from_camp(who, camp), None, &format!("{who:?} 이정표 {camp}"));
            }
        }
    }

    /// 혼자 하던 사람 곁에 들어오거나, 둘이 하다가 한쪽이 나가도 끝까지 간다.
    #[test]
    fn friends_may_come_and_go_on_the_wall() {
        let camps = &level().floor.unwrap().camps;
        let first = (0..camps.len()).find(|&c| SPANS[5][0] < camps[c].x).unwrap();
        for (who, i) in [(&[0][..], 1), (&[1], 0), (&[0, 1], 0), (&[0, 1], 1)] {
            for at in (300..3300).step_by(150) {
                next(&mut from_camp(who, first), Some((at, i)), &format!("{who:?}"));
            }
        }
    }

    /// 앞의 방을 끝내야 다음 문이 열린다.
    #[test]
    fn yard_doors_open_one_by_one() {
        let steps = [(&[][..], false, vec![0]), (&[TREE], false, vec![0, 2]), (&[TREE, MEADOW], true, vec![0, 2, 4, 6]), (&[TREE, MEADOW, MAZE, MILL], false, vec![0, 2]), (&[TREE, MEADOW, MAZE, MILL], true, vec![0, 2, 4, 6, 8])];
        for (on, beast, open) in steps {
            let mut w = yard(0, on, &[Skill::WallKick, Skill::DoubleJump]);
            if on.contains(&MILL) {
                w.level.switches.iter_mut().filter(|s| s.group == HALVES).for_each(|s| s.on_until = u32::MAX);
            }
            if beast {
                w.party.learn(Skill::Beast);
            }
            wait(&mut w, 60);
            let ways = &state(&w).passages;
            let found: Vec<_> = (0..9).step_by(2).filter(|&n| w.passable(&ways[n])).collect();
            assert_eq!(found, open, "{on:?} {beast}");
            assert!((0..9).step_by(2).all(|n| open.contains(&n) || !door(&w, n, 0).1.is_empty()));
        }
    }

    /// 높은 자리는 그만큼 뛸 수 있어야 닿는다: 봉인 위의 선반, 풀밭의 문이 있는 테라스, 성벽의 창턱.
    #[test]
    fn high_shelves_need_something_that_helps() {
        let wall = SPANS[5][0];
        for (from, to, boots) in [(Vec3::new(89.8, 0.5, -2.7), 3.8, true), (Vec3::new(81.2, 24.5, -5.0), 29.5, false), (Vec3::new(wall + 239.0, 12.5, -5.8), 17.6, false)] {
            for (skill, ware) in [(false, false), (false, true), (true, false)] {
                let mut w = yard(0, &[], if skill { &[Skill::DoubleJump] } else { &[] });
                if ware {
                    w.party.wares.push(Ware::Boots);
                }
                let mut found = false;
                for again in 14..60 {
                    put(&mut w, 0, from.x, from.y, from.z);
                    for t in 0..100 {
                        let east = from.y > 20.0;
                        let stick = if t > 14 { glam::Vec2::new(f32::from(east), f32::from(!east)) } else { glam::Vec2::ZERO };
                        // 성벽에서는 동쪽을 보므로 북쪽이 왼쪽이다.
                        let stick = if from.x > wall { glam::Vec2::new(-stick.y, 0.0) } else { stick };
                        w.step([Input { stick, jump: t != again, ..Default::default() }, Input::default()]);
                        let p = w.players[0].as_ref().unwrap();
                        found |= p.ground.is_some() && p.pos.y > to;
                    }
                }
                assert_eq!(found, skill || ware && boots, "{from} 두 번 뛰기 {skill} 장화 {ware}");
            }
        }
    }

    /// 승강기 밑에 서 있어도 끼거나 다치지 않는다.
    #[test]
    fn lifts_never_crush_anyone() {
        for x in [36.0, 79.8] {
            for z in [-1.0, 0.0, 1.9] {
                let mut w = yard(0, &[TREE], &[]);
                w.drain = false;
                put(&mut w, 0, x, 0.5, z);
                for _ in 0..60 * 30 {
                    w.step([Input::default(); 2]);
                    let p = w.players[0].as_ref().unwrap();
                    assert!(p.active() && p.pos.distance(Vec3::new(x, 0.5, z)) < 0.2, "{x} {z} {}", p.pos);
                }
            }
        }
    }

    #[test]
    fn shots_reveal_what_is_hidden() {
        let mut w = yard(0, &[], &[]);
        for x in [31.0, 34.0, 37.0] {
            w.level.blocks.push(Block { center: Vec3::new(x, 0.6, 5.0), half: Vec3::splat(0.6), rot: glam::Quat::IDENTITY, look: Look::Ghost });
        }
        let count = |w: &World, look: Look| w.level.blocks.iter().filter(|b| b.look == look && b.center.x < yard::WIDE).count();
        // 드러나기 전의 발판은 그대로 지나간다.
        assert!(w.level.blocks.iter().filter(|b| b.look == Look::Ghost).all(|b| b.push_out(b.center, 0.5).is_none()));
        put(&mut w, 0, 26.0, 0.5, 5.0);
        w.players[0].as_mut().unwrap().facing = Vec3::X;
        w.step([Input { attack: true, ..Default::default() }, Input::default()]);
        wait(&mut w, 30);
        assert_eq!((count(&w, Look::Ghost), count(&w, Look::Found)), (2, 1));
    }

    /// 바람은 날개를 편 새만, 부는 동안에만 올린다.
    #[test]
    fn wind_lifts_only_the_bird_and_only_while_it_blows() {
        for (player, blows, lifted) in [(1, true, true), (1, false, false), (0, true, false)] {
            let mut w = yard(player, &[], &[Skill::Beast]);
            if !blows {
                w.level.floor_mut().winds.iter_mut().for_each(|wind| wind.group = Some(TREE));
            }
            put(&mut w, player, 2.7, 0.5, -5.0);
            let mut top: f32 = 0.0;
            for _ in 0..400 {
                let mut inputs = [Input::default(); 2];
                inputs[player] = Input { jump: true, special: w.players[player].as_ref().unwrap().ground.is_none(), ..Default::default() };
                w.step(inputs);
                top = top.max(w.players[player].as_ref().unwrap().pos.y);
            }
            assert_eq!(top > 24.5, lifted, "{player} {blows} {top}");
        }
    }

    #[test]
    fn found_weapons_are_equipped_and_shared() {
        let mut w = garden(2);
        w.party.own(FAN);
        let (at, star) = state(&w).finds.iter().find(|f| f.1 == STAR).copied().unwrap();
        put(&mut w, 0, at.x, at.y, at.z);
        assert_eq!(w.heroes[0].weapon, star);
        // 무기는 함께 쓰므로 상대가 구한 것으로도 바꿀 수 있다.
        for weapon in [0, FAN] {
            w.step([Input { swap: true, ..Default::default() }, Input::default()]);
            assert_eq!(w.heroes[0].weapon, weapon);
            wait(&mut w, 1);
        }
    }

    #[test]
    fn first_earth_explains_the_clothes_once() {
        let mut w = World::new(level());
        w.story = true;
        w.join(0);
        // 나무 방에 흙의 대롱이 놓이기 전에도 이 장면을 볼 수 있다.
        let at = Vec3::new(8.0, 0.5, 4.0);
        w.level.floor_mut().finds.push((at, BOULDER));
        put(&mut w, 0, at.x, at.y, at.z);
        assert_eq!((w.heroes[0].weapon, w.talk.take().map(|t| t.scene)), (BOULDER, Some(Scene::Earth)));
        wait(&mut w, 1);
        assert_eq!(w.talk.take().map(|t| t.scene), Some(Scene::Start));
        wait(&mut w, 5);
        assert!(w.talk.is_none());
    }

    #[test]
    fn hopper_does_not_pass_through_walls() {
        for gap in 0..15 {
            let mut w = yard(0, &[], &[]);
            put(&mut w, 0, 4.4 - gap as f32 * 0.1, 0.5, -4.0);
            w.heroes[0].weapon = HOPPER;
            w.players[0].as_mut().unwrap().facing = Vec3::X;
            w.step([Input { attack: true, ..Default::default() }, Input::default()]);
            assert_eq!(w.shots.len(), 1);
            while let Some(shot) = w.shots.first() {
                assert!(shot.pos.x < 5.4, "{gap}");
                wait(&mut w, 1);
            }
        }
    }

    /// 뒤늦게 온 친구도 첫 이야기를 듣고, 열쇠 이야기는 반쪽 둘을 들고 앞마당에 돌아왔을 때 나온다.
    #[test]
    fn late_friend_still_gets_the_scenes() {
        let mut w = World::new(level());
        w.story = true;
        w.join(0);
        wait(&mut w, 5);
        w.join(1);
        let mut lines = 1;
        while w.talk.as_mut().is_some_and(|t| t.advance()) {
            lines += 1;
        }
        w.talk = None;
        assert_eq!(lines, 16);
        wait(&mut w, 60);
        assert!(w.talk.is_none() && !holds_key(&w));
        let halves: Vec<_> = (0..w.level.switches.len()).filter(|&s| w.level.switches[s].group == HALVES).collect();
        for (n, &s) in halves.iter().enumerate() {
            w.level.switches[s].on_until = u32::MAX;
            wait(&mut w, 2);
            assert_eq!(w.talk.as_ref().map(|t| t.scene), (n + 1 == halves.len()).then_some(Scene::Key));
        }
        assert!(holds_key(&w));
    }

    #[test]
    fn sealed_shelves_need_the_right_wind() {
        for (x, z, right, wrong) in [(23.7, -1.0, GUST, FLAME), (89.8, -2.4, FLAME, GUST)] {
            let mut w = yard(0, &[], &[]);
            put(&mut w, 0, x, 0.5, z);
            let coins = state(&w).coins.len();
            for (weapon, opens) in [(wrong, false), (right, true)] {
                w.heroes[0].weapon = weapon;
                for t in 0..240 {
                    let stick = glam::Vec2::new(if t % 80 < 40 { 0.4 } else { -0.4 }, 1.0);
                    w.step([Input { stick, attack: t % 20 == 0, ..Default::default() }, Input::default()]);
                }
                assert_eq!(state(&w).coins.len() < coins, opens, "대롱 {weapon}, x {x}");
            }
        }
        let seals = level().blocks.iter().filter(|b| matches!(b.look, Look::Sealed(Element::Wind | Element::Fire))).count();
        assert!(seals >= 2);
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
        let at = Vec3::new(STAGE + 9.0, BALE, 4.0);
        let hurt = |i: usize, shots: u32| {
            let mut w = duel(&[i], act::DRIFT);
            palang(&mut w).ticks = 2;
            w.level.floor_mut().props.clear();
            let (props, hazards) = (&mut vec![], &mut vec![]);
            Arena { prey: vec![], hazards, props, solo: true, push: Vec3::ZERO, west: STAGE, east: STAGE + 25.0 }.prop(PropKind::Bale, at, BALE, BALE_HP, 720);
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
        for x in [STAGE + 5.0, STAGE + 20.0] {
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
                    assert!((STAGE..STAGE + 25.0).contains(&p.pos.x), "{}", p.pos);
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
            let boss = floor.boss.as_mut().unwrap();
            (boss.awake, boss.hp) = (true, 0.0);
            w.level.floor_mut().signed = true;
            put(&mut w, 0, STAGE + 22.0, 0.5, 0.0);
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
