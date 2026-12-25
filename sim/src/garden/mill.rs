//! 정원의 바람 풍차. 자리는 `docs/LEVEL_DESIGN.md` 5장의 것이고, x는 방의 서쪽 끝부터 잰다.
//! 통 하나를 옆에서 보며 47m를 오르고, 반쪽 열쇠를 쥐면 서쪽 끝의 빈 통으로 뛰어내려 맷돌 옆으로 나간다.

use glam::{Vec2, Vec3};

use super::{HALVES, MILL};
use crate::camera::{CLIMB, Shot, View, Way};
use crate::castle::{Blade, Drop, HEDGE, Lamp, Mover};
use crate::level::{EnemyKind, Lesson, Level, Look, SwitchKind};
use crate::rooms::{Bot, bell, plate, sign, slide};
use crate::{Input, World};

pub(super) const WIDE: f32 = 48.0;
/// 옆에서 보는 방이라 깊이는 우물처럼 얕다.
const DEEP: [f32; 2] = [-6.0, 6.0];
/// 들어서는 자리와 나오는 쪽.
pub(super) const ENTER: (Vec3, Vec3) = (Vec3::new(6.0, 0.0, 0.0), Vec3::X);
/// 끝난 뒤 앞마당으로 나가는 문의 자리와 나오는 쪽.
pub(super) const LEAVE: (Vec3, Vec3) = (Vec3::new(45.5, 0.0, 0.0), Vec3::NEG_X);

pub const KEY: usize = MILL + 1;
const SAILS: usize = MILL + 2;
const BRAKE: usize = MILL + 3;
const SCALE: usize = MILL + 4;
const GRIST: usize = MILL + 5;
/// 반쪽 열쇠가 도는 자리.
pub const HALF: Vec3 = Vec3::new(7.0, 48.4, 0.0);
/// 뛰어내리는 통의 동쪽 끝.
const CHUTE: f32 = 3.8;

/// `at`은 방의 서쪽 끝 x다.
pub(super) fn build(l: &mut Level, at: f32) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(at + x, y, z);
    let [north, south] = DEEP;
    l.chamber([at, at + WIDE], DEEP, [52.0, 52.0, 52.0, HEDGE]);
    let deck = |l: &mut Level, [west, east]: [f32; 2], y: f32| {
        l.slab(v((west + east) / 2.0, y, 0.0), Vec2::new(east - west, 12.0), Look::Prop);
    };
    let wall = |l: &mut Level, [west, east]: [f32; 2], [low, high]: [f32; 2]| l.wall(v(west, low, north), v(east, high, south), Look::Prop);

    // 1 맷돌, 2 곡식 단
    l.floor_mut().blades.push(Blade { from: v(12.5, 0.9, 0.0), to: v(19.5, 0.9, 0.0), period: 270, phase: 0.0, radius: 0.9, lamp: None, frost: Default::default() });
    for (span, y) in [([CHUTE, 12.0], 5.5), ([16.0, 30.6], 11.0), ([30.6, 41.4], 23.0), ([CHUTE, 16.0], 23.0), ([15.0, 24.0], 35.5), ([28.0, 38.5], 42.5), ([CHUTE, 18.0], 47.0)] {
        deck(l, span, y);
    }

    // 3 홈통: 곡식이 가운데로 쏟아진다. 쏟아질 때는 벽에 붙어 미끄러지고 멎을 때 찬다.
    // 서쪽 벽이 더 높아 다 오르면 동쪽 단에 올라선다.
    wall(l, [25.2, 25.8], [14.0, 24.6]);
    wall(l, [30.8, 31.4], [11.0, 22.3]);
    l.rough(at + 26.0, 1.0, [14.0, 23.9], DEEP);
    l.rough(at + 30.6, -1.0, [11.0, 22.3], DEEP);
    l.floor_mut().drops.push(Drop { top: v(28.3, 26.0, 0.0), floor: 11.0, period: 260, late: 0, lamp: false, when: None, on: false, frost: Default::default() });

    // 4 날개 사이로: 오르내리는 날개가 비킬 때 쏘아 들보 끝의 문을 연다.
    let sail = l.wall(v(43.2, 22.0, north), v(43.6, 25.4, south), Look::Mover);
    let from = l.blocks[sail].center;
    l.floor_mut().movers.push(Mover { block: sail, from, to: from + Vec3::Y * 5.0, period: 210, phase: 0.0, group: None, arm: None, frost: Default::default() });
    l.switches.push(bell(SAILS, v(46.6, 24.6, 0.0), None));
    // 밑에서 쏘아 맞히지 못하게 받친다.
    l.slab(v(46.2, 23.4, 0.0), Vec2::new(3.6, 12.0), Look::Prop);
    // 5 긴 들보. 문을 못 연 채 건너면 문 앞의 턱에 선다.
    wall(l, [13.0, 13.8], [27.0, 33.5]);
    let door = l.wall(v(13.0, 23.0, north), v(13.8, 27.0, south), Look::Gate(SAILS));
    slide(l, SAILS, door, Vec3::NEG_Z * 14.0, true);

    // 6 제동 손잡이: 격자 너머 빈 통에 달린 종. 멈춰 있던 날개가 돈다. 7 날개 위에서
    l.wall(v(CHUTE - 0.2, 4.0, north), v(CHUTE, 46.3, south), Look::Barrier);
    l.switches.push(bell(BRAKE, v(1.9, 25.4, 0.0), None));
    let shelf = l.wall(v(0.0, 23.4, north), v(CHUTE - 0.2, 24.0, south), Look::Gate(KEY));
    slide(l, KEY, shelf, Vec3::NEG_Z * 14.0, true);
    l.mover(v(6.4, 23.3, 0.0), v(6.4, 31.0, 0.0), Vec2::new(4.0, 6.0), 5.0, 0.0);
    l.floor_mut().movers.last_mut().expect("방금 넣었다").group = Some(BRAKE);

    // 8 바람받이 문지기, 9 곡식 저울: 접시에 공이 앉으면 곡식 통이 오르내린다.
    l.add_nest(EnemyKind::Chaser, v(19.5, 36.1, 0.0), Vec3::X);
    plate(l, SCALE, v(22.0, 35.5, 0.0), Some(30));
    l.mover(v(26.0, 35.6, 0.0), v(26.0, 42.3, 0.0), Vec2::new(3.4, 6.0), 4.0, 0.0);
    l.floor_mut().movers.last_mut().expect("방금 넣었다").group = Some(SCALE);
    // 10 빗장: 반쪽 열쇠 앞을 오르내리는 톱니의 밑을 지난다. 11 마지막 들보에는 등불이 오르내린다.
    l.floor_mut().blades.push(Blade { from: v(12.0, 47.9, 0.0), to: v(12.0, 51.9, 0.0), period: 200, phase: 0.0, radius: 0.8, lamp: None, frost: Default::default() });
    l.floor_mut().blades.push(Blade { from: v(22.5, 45.0, 0.0), to: v(22.5, 53.0, 0.0), period: 240, phase: 0.0, radius: 0.8, lamp: Some(Lamp { from: SCALE, until: KEY, lit: false }), frost: Default::default() });

    // 12 뛰어내리기: 열쇠를 쥐면 빈 통의 뚜껑이 북쪽 벽 뒤로 빠진다.
    l.switch(SwitchKind::Touch, KEY, at * Vec3::X + HALF);
    let lid = l.wall(v(0.0, 46.3, north), v(CHUTE, 47.0, south), Look::Gate(KEY));
    slide(l, KEY, lid, Vec3::NEG_Z * 14.0, true);

    // 13 밀가루 폭풍: 열쇠를 쥔 뒤에만 자루가 떨어진다.
    for (n, x) in [10.0, 14.0, 18.0, 22.0].into_iter().enumerate() {
        l.floor_mut().drops.push(Drop { top: v(x, 10.0 - if x < 13.0 { 5.5 } else { 0.0 }, 0.0), floor: 0.0, period: 200, late: n as u32 * 30, lamp: false, when: Some((KEY, true)), on: false, frost: Default::default() });
    }
    // 14 맷돌 접시: 무거운 공을 올려 두어야 동쪽 문이 열려 있다. 앞의 문은 열쇠를 쥐어야 열린다.
    for (x, group, latch) in [(36.0, KEY, true), (40.0, GRIST, false)] {
        wall(l, [x, x + 0.8], [4.0, 6.0]);
        let gate = l.wall(v(x, 0.0, north), v(x + 0.8, 4.0, south), Look::Gate(group));
        slide(l, group, gate, Vec3::NEG_Y * 4.1, latch);
    }
    deck(l, [36.0, WIDE], 6.0);
    l.add_nest(EnemyKind::Chaser, v(33.0, 0.6, 0.0), Vec3::X);
    plate(l, GRIST, v(26.0, 0.0, 0.0), Some(30));
    l.switch(SwitchKind::Touch, MILL, v(46.0, 1.2, 0.0));
    l.switch(SwitchKind::Touch, HALVES, v(46.0, 1.2, 0.0));

    l.add_enemy(EnemyKind::Spiky, v(21.5, 11.6, 0.0), Vec3::X * 0.5);
    l.add_enemy(EnemyKind::Spiky, v(37.0, 23.6, 0.0), Vec3::X * 0.6);

    // 빈 통에는 그물이 없다.
    for top in [7.0, 18.5, 31.5, 38.5] {
        l.net([at + CHUTE, at + WIDE], DEEP, top);
    }
    let floor = l.floor_mut();
    floor.coins.extend([(20.0, 12.0), (14.5, 24.0), (28.3, 20.0), (1.9, 40.0), (1.9, 32.0), (1.9, 18.0), (1.9, 10.0), (37.2, 43.5), (47.0, 7.0)].map(|(x, y)| v(x, y, 0.0)));
    // 이정표는 어느 층에서든 바로 오를 수 있는 단에 둔다.
    floor.camps.extend([(8.0, 0.0), (6.5, 5.5), (19.0, 11.0), (34.0, 23.0), (15.0, 23.0), (17.0, 35.5), (34.6, 42.5), (28.5, 0.0), (42.0, 0.0)].map(|(x, y)| v(x, y, 1.0)));
    for (x, y, big) in [(22.0, 0.0, false), (24.0, 11.0, false), (40.0, 23.0, true), (10.5, 23.0, false), (30.0, 42.5, false), (15.0, 47.0, true)] {
        l.add_fruit(v(x, y + 0.8, 0.0), big);
    }
    sign(l, Lesson::WallKick, v(18.5, 16.0, -5.2));

    // 안을 드러낸 풍차라 옆에서 본다. 날개에 타면 낮은 데서 올려다보고, 뛰어내릴 때는 위에서 내려다본다.
    let sail = Shot { back: 15.0, ahead: 0.0, ..CLIMB };
    l.zone(v(CHUTE, 22.6, north), v(12.9, 34.5, south), View::Chase { way: Way::Line(Vec3::NEG_Z), shot: sail });
    l.zone(v(-1.0, 7.0, north), v(CHUTE - 0.4, 46.6, south), View::fall(Vec3::NEG_Z));
    l.floor_mut().reveals.push((4, View::fixed(v(24.0, 30.0, 66.0), v(24.0, 25.0, 0.0))));
    l.zone(v(-1.0, -20.0, north), v(WIDE + 1.0, 60.0, south), View::side(Vec3::NEG_Z, Vec3::ZERO));
}

pub(super) fn goal(w: &World) -> &'static str {
    let on = |group| w.level.group_on(group, w.tick);
    match () {
        _ if on(KEY) => "빈 통으로 뛰어내려 동쪽 문으로",
        _ if on(BRAKE) => "꼭대기의 반쪽 열쇠를 쥐자",
        _ if on(SAILS) => "들보를 건너 날개를 돌리자",
        _ => "풍차를 올라 날개 사이의 종을 치자",
    }
}

/// 방 안에 있고 아직 끝내지 않았을 때의 자동 입력. 끝낸 뒤 나가는 것은 `garden::bot`이 한다.
pub(super) fn bot(bot: &Bot, at: f32) -> Input {
    let (p, w) = (bot.p, bot.w);
    let (x, y) = (p.pos.x - at, bot.feet().y);
    let air = p.ground.is_none();
    let go = |x: f32, y: f32| bot.go(at + x, y, 0.0);
    let leap = |edge: f32, room: f32, x: f32, y: f32| two_step(bot, bot.leap([at + edge, 0.0, room], Vec3::new(at + x, y, 0.0)));
    let open = |group| w.level.gates.iter().any(|g| g.group == group && g.t >= 1.0);
    let floor = w.level.floor.as_ref().expect("방 안이다");
    // 앞을 막은 적은 재우고 지나간다.
    let foe = w.level.enemies.iter().find(|e| e.alive && (e.pos.y - p.pos.y).abs() < 1.0 && (e.pos.x - p.pos.x).abs() < 9.0 && !e.nest);
    if let Some(foe) = foe.filter(|_| !air) {
        let way = Vec3::X * (foe.pos.x - p.pos.x).signum();
        let turned = p.facing.dot(way) > 0.8;
        return Input { attack: turned, ..bot.walk(p.pos + way * if turned { 0.0 } else { 0.4 }) };
    }
    if bot.on(KEY) {
        match y {
            _ if x < CHUTE && y > 5.0 => return bot.walk(Vec3::new(at + 1.9, 0.0, 0.0)),
            46.0.. => return Input { jump: bot.hop(false), ..bot.walk(Vec3::new(at + 1.5, 0.0, 0.0)) },
            _ if x > 40.0 => return go(46.0, 0.0),
            _ if y < 5.0 => return grist(bot, at),
            _ if y < 10.5 => return go(14.0, 0.0),
            // 그물이 밑을 막으므로, 짝이 열쇠를 쥐었을 때 위에 있었으면 마저 올라가 뛰어내린다.
            _ => {}
        }
    }
    match y {
        46.0.. => go(HALF.x, 47.0),
        37.0.. if air && p.vel.x < -2.0 => two_step(bot, Input { jump: bot.hop(false), ..go(10.0, 47.0) }),
        42.0.. if x > 27.4 || !air && x > 24.0 => {
            if air && p.vel.x > -2.0 { go(30.0, 42.5) } else { leap(28.0, 7.0, 16.5, 47.0) }
        }
        _ if y > 40.5 && x > 24.0 && air => go(30.0, 42.5),
        _ if y > 35.0 && x > 14.6 => scale(bot, at),
        22.0.. if x < 16.6 && (y > 22.5 || !air) => {
            let sail = floor.movers.iter().find(|m| m.group == Some(BRAKE)).expect("날개가 있다");
            let high = sail.at(w.tick).y + 0.35;
            if y > 26.5 || !air && y > 23.2 && x < 8.6 {
                // 다 올라왔을 때 힘껏 뛴다.
                let now = high > 30.6 || air;
                return two_step(bot, Input { jump: bot.hop(now && x > 7.6), ..bot.walk(Vec3::new(at + if now { 20.0 } else { 5.4 }, 0.0, 0.0)) });
            }
            match () {
                _ if x > 12.6 => go(10.0, 23.0),
                _ if !bot.on(BRAKE) => Input { attack: x < 9.0 && p.facing.x < 0.0, ..go(8.6, 23.0) },
                _ if high < 24.4 => Input { jump: bot.hop(true), ..go(6.0, 23.3) },
                _ => go(10.4, 23.0),
            }
        }
        22.0.. if x > 30.7 && !air || y > 22.4 && x > 31.5 => {
            if open(SAILS) { leap(30.7, 7.0, 14.6, 23.0) } else if x < 38.6 { go(40.2, 23.0) } else { Input { attack: p.facing.x > 0.0 && !p.held.attack, ..go(if x > 40.4 { x } else { 41.0 }, 23.0) } }
        }
        _ if y > 23.2 && x < 30.6 && open(SAILS) && p.vel.x < 0.0 => two_step(bot, Input { jump: bot.hop(false), ..bot.walk(Vec3::new(at + 14.6, 0.0, 0.0)) }),
        10.5.. if x > 25.3 => if air || x > 28.6 && x < 30.6 { bot.climb(if x > 29.0 { -1.0 } else { 1.0 }) } else { go(29.2, 11.0) },
        10.5.. => go(27.0, 11.0),
        // 윗단의 밑면에 머리를 부딪치지 않게 틈에서 다 올라간 다음에 넘어간다.
        5.0.. if x < 12.6 && !air => Input { jump: bot.hop(x > 11.2), ..go(13.5, 5.5) },
        5.0.. if x > 11.0 && p.vel.x > 0.0 || y > 7.0 => two_step(bot, Input { jump: bot.hop(false), ..bot.walk(Vec3::new(at + if y > 11.0 { 19.0 } else { 14.4 }, 0.0, 0.0)) }),
        _ if air => two_step(bot, Input { jump: bot.hop(false), ..bot.walk(Vec3::new(at + if y > 3.5 { 9.0 } else { 13.0 }, 0.0, 0.0)) }),
        // 곡식 단의 밑에서 뛰면 머리를 부딪친다.
        _ if x < 13.0 || x > 14.6 => go(13.8, 0.0),
        _ => Input { jump: bot.hop(true), ..bot.walk(Vec3::new(at + 12.8, 0.0, 0.0)) },
    }
}

/// 꼭대기에서 한 번 더 뛴다.
fn two_step(bot: &Bot, input: Input) -> Input {
    let p = bot.p;
    let again = p.ground.is_none() && p.wall.is_none() && p.air_jump && p.vel.y < 1.0;
    Input { jump: if again { !p.held.jump } else { input.jump }, ..input }
}

/// 공을 접시에 올려 두고 곡식 통에 탄다.
fn scale(bot: &Bot, at: f32) -> Input {
    let (p, w) = (bot.p, bot.w);
    let x = p.pos.x - at;
    let nest = [at + 15.0, at + 24.0];
    let tray = |later: u32| w.level.floor.as_ref().expect("방 안이다").movers.iter().find(|m| m.group == Some(SCALE)).expect("곡식 통이 있다").at(w.tick + later).y + 0.35;
    let ready = bot.on(SCALE);
    if x > 24.4 {
        // 다 올라오면 동쪽으로 건너간다.
        let up = bot.feet().y > 41.6;
        return Input { jump: bot.hop(up), ..bot.walk(Vec3::new(at + if up { 31.0 } else { 26.0 }, 0.0, 0.0)) };
    }
    match bot.ball(nest) {
        Some(ball) if (ball.x - at - 22.0).abs() < 1.3 => {
            // 공을 뛰어넘어 통에 내려선다.
            let come = ready && tray(20) < 36.6 && tray(40) < 37.6;
            if x > 22.6 {
                return Input { jump: bot.hop(come), ..bot.walk(Vec3::new(at + if come || p.ground.is_none() { 26.0 } else { 23.6 }, 0.0, 0.0)) };
            }
            Input { jump: bot.hop(come && x > 18.6), ..bot.walk(Vec3::new(at + if come || p.ground.is_none() { 26.0 } else { 19.0 }, 0.0, 0.0)) }
        }
        Some(_) if !bot.lead(nest) => bot.walk(p.pos),
        Some(ball) => bot.push(ball, if ball.x < at + 22.0 { Vec3::X } else { Vec3::NEG_X }),
        None => bot.wrap(Vec3::new(at + 16.2, 35.5, 0.0), nest),
    }
}

/// 자루를 피해 동쪽으로 가서 공을 접시로 밀고, 닫히기 전에 문을 지난다.
fn grist(bot: &Bot, at: f32) -> Input {
    let x = bot.p.pos.x - at;
    let nest = [at + 23.6, at + 36.0];
    // 문은 둘을 함께 옮기므로, 아직 위에 있는 짝을 기다린다.
    let late = bot.w.players.iter().flatten().any(|o| o.pos.y > 6.0);
    if x < 24.0 || late {
        return bot.go(at + 25.0, 0.0, 0.0);
    }
    match bot.ball(nest) {
        Some(ball) if (ball.x - at - 26.0).abs() < 1.3 => bot.go(at + if bot.on(GRIST) { 46.0 } else { 39.0 }, 0.0, 0.0),
        // 짝이 반대쪽에서 미는 공을 마주 밀면 둘 다 멈추므로 뛰어넘는다.
        ball if !bot.lead([at + 20.0, at + WIDE]) => {
            let ahead = ball.is_some_and(|b| (0.0..2.0).contains(&(b.x - bot.p.pos.x)));
            Input { jump: bot.hop(ahead), ..bot.go(at + 38.4, 0.0, 0.0) }
        }
        // 공의 동쪽으로 뛰어넘어 서쪽으로 민다.
        Some(ball) if bot.p.pos.x < ball.x + 1.2 => Input { jump: bot.hop(bot.p.pos.x < ball.x), ..bot.walk(ball + Vec3::X * 3.0) },
        Some(ball) => bot.push(ball, if ball.x > at + 26.0 { Vec3::NEG_X } else { Vec3::X }),
        None => bot.wrap(Vec3::new(at + 28.0, 0.0, 0.0), nest),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::garden::maze::trial;

    const ROOM: (fn(&mut Level, f32), fn(&Bot, f32) -> Input, usize) = (build, bot, MILL);

    #[test]
    fn mill_is_finished_from_every_camp() {
        for players in [&[0][..], &[1], &[0, 1]] {
            for camp in [None].into_iter().chain((0..9).map(Some)) {
                let lit: &[usize] = match camp {
                    Some(7 | 8) => &[KEY],
                    Some(4..7) => &[SAILS],
                    _ => &[],
                };
                trial(ROOM, (WIDE, ENTER.0), players, (camp, lit), None);
            }
        }
    }

    #[test]
    fn joining_or_leaving_never_blocks_the_mill() {
        for tick in (100..2400).step_by(200) {
            for (players, i) in [(&[0, 1][..], 0), (&[0, 1], 1), (&[0], 1), (&[1], 0)] {
                trial(ROOM, (WIDE, ENTER.0), players, (None, &[]), Some((tick, i)));
            }
        }
    }
}
