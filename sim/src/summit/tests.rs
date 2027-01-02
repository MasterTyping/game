//! 두 방에 도는 시험과, 둘의 손을 재는 시험.

use glam::Vec2;

use super::hoist::{Hands, READY, Stage, Turn};
use super::*;
use crate::level::Look;

const ALL: [&[usize]; 3] = [&[0], &[1], &[0, 1]];
const CAMPS: usize = 4;

/// 이정표 `camp` 옆에서 옆으로 `off`만큼 비켜 시작한다. 거기까지 오는 동안 켠 스위치를 갖고 있다.
fn wake(players: &[usize], camp: usize, off: f32) -> World {
    let mut w = World::new(Level::of(Place::Summit));
    climb(&mut w);
    let floor = w.level.floor_mut();
    floor.camp = Some(camp);
    floor.visited[..usize::from(camp > 0) + usize::from(camp > 2)].fill(true);
    if camp == 3 {
        for s in &mut w.level.switches {
            s.on_until = if s.group == LAST { 0 } else { u32::MAX };
        }
    }
    players.iter().for_each(|&i| w.join(i));
    w.step([Input::IDLE; 2]);
    for &i in players {
        let p = w.players[i].as_ref().unwrap().pos;
        let at = p + ahead(&w.level, p).cross(Vec3::Y) * off;
        w.players[i].as_mut().unwrap().seat(at, ahead(&w.level, at));
    }
    w.cut_cameras();
    w
}

/// 마루에서 돌이 `group`까지 된 채로 시작한다.
fn on_deck(players: &[usize], groups: &[usize]) -> World {
    let mut w = wake(players, 2, 0.0);
    w.level.floor_mut().summit.hoist.begun = false;
    w.level.switches.iter_mut().filter(|s| groups.contains(&s.group)).for_each(|s| s.on_until = u32::MAX);
    w
}

fn run(w: &mut World, ticks: u32, press: impl Fn(&World, usize) -> Input, done: impl Fn(&World) -> bool) -> bool {
    for _ in 0..ticks {
        if done(w) {
            return true;
        }
        w.step([press(w, 0), press(w, 1)]);
    }
    done(w)
}

fn finish(w: &mut World) -> bool {
    run(w, 60 * 300, |w, i| w.bot(i), |w| w.finished.is_some())
}

fn places(w: &World) -> String {
    let at = |p: &Player| { let room = room_of(p.pos); (room, polar(room, p.pos), feet(p).y, p.active()) };
    format!("{:?} {:?}", w.players.iter().flatten().map(at).collect::<Vec<_>>(), hoist_of(w))
}

fn hoist_of(w: &World) -> &hoist::Works {
    &floor(w).summit.hoist
}

fn forward() -> Input {
    Input { stick: Vec2::Y, ..Input::IDLE }
}

#[test]
fn every_party_gets_down() {
    for (players, story) in ALL.into_iter().flat_map(|p| [(p, false), (p, true)]) {
        let mut w = wake(players, 0, 0.0);
        w.story = story;
        assert!(finish(&mut w), "{players:?} {}", places(&w));
        println!("{players:?} {story} {}초", w.time() / 60);
        assert_eq!(w.falls, 0, "{players:?}");
        assert!(w.level.group_on(SET, w.tick) && w.party.cleared.len() == crate::well::LEAVES.len());
    }
}

/// 어느 이정표에서 다시 서도 아래 문까지 간다. 저장하고 이어도 같은 데서 선다.
#[test]
fn every_camp_leads_on() {
    for camp in 0..CAMPS {
        let mut w = wake(&[0], camp, 0.0);
        let mut again = World::new(Level::of(Place::Roof));
        assert!(again.restore(&w.save()), "{camp}");
        again.join(0);
        let at = |w: &World| w.players[0].as_ref().unwrap().pos;
        assert!(at(&w).distance(at(&again)) < 1.5, "{camp} {} {}", at(&w), at(&again));
        assert!(finish(&mut again), "{camp} {}", places(&again));
        assert!(finish(&mut w));
    }
}

/// 돌을 올리다, 세우고, 놓고 그만두어도 그 자리에서 이어진다.
#[test]
fn every_state_is_restored() {
    for (groups, stage, y) in [(&[][..], Stage::Rig, hoist::LOW), (&[HUNG], Stage::Raise, hoist::LOW), (&[HUNG, SEATED], Stage::Ask, hoist::HELD), (&[HUNG, SEATED, SET], Stage::After, DECK)] {
        let w = on_deck(&[0], groups);
        let mut again = World::new(Level::of(Place::Roof));
        assert!(again.restore(&w.save()));
        again.join(0);
        again.step([Input::IDLE; 2]);
        let works = hoist_of(&again);
        assert!(works.stage == stage && works.y == y, "{works:?}");
        assert!(finish(&mut again), "{groups:?} {}", places(&again));
    }
}

/// 앞만 눌러도, 옆으로 비켜 서 있었어도 물레까지, 줄까지, 아래 문까지 간다. 화면은 부드럽게 돌고 몸은 가리지 않는다.
#[test]
fn forward_alone_follows_the_road() {
    for (camp, off, calm, me) in (0..CAMPS).flat_map(|c| [(c, 0.0, false, 0), (c, -1.2, false, 1), (c, 1.2, false, 0), (c, 0.0, true, 1)]) {
        let mut w = wake(&[me], camp, off);
        w.calm = calm;
        w.reveal = None;
        let what = format!("이정표 {camp} {off} {calm} {me}");
        let (mut turned, mut moved, mut hidden) = ((0f32, String::new()), (0f32, String::new()), 0);
        let end = |w: &World| if camp == 3 { w.finished.is_some() } else { hoist::view(w, me).is_some() };
        while !end(&w) {
            w.step([forward(); 2]);
            let p = w.players[me].as_ref().unwrap();
            assert!(p.active() && w.time() < 60 * 60, "{what} {}", places(&w));
            let (new, old) = (w.cameras[me].pose(), w.prev_cameras[me].pose());
            let (t, m) = ((new.target - new.eye).angle_between(old.target - old.eye), new.eye.distance(old.eye));
            if t > turned.0 && !w.paused() { turned = (t, places(&w)) }
            if m > moved.0 && !w.paused() { moved = (m, places(&w)) }
            let body = p.pos + Vec3::Y * 0.3;
            hidden += u32::from(w.level.blocks.iter().any(|b| b.look == Look::Stage && b.ray(new.eye, (body - new.eye).normalize()).is_some_and(|(d, _)| d < body.distance(new.eye) - 0.5)));
        }
        println!("{what}: 가림 {hidden}, 돎 {:.3}, 눈 {:.2}", turned.0, moved.0);
        assert_eq!(w.falls, 0, "{what}");
        assert!(turned.0 < 0.08 && moved.0 < 1.5, "{what} {turned:?} {moved:?}");
        assert!(hidden < 20, "{what} {hidden}");
    }
    // 돌이 멎은 다음 물레에서 앞만 누르면 줄이고, 놓은 다음 줄에서 앞만 누르면 돌집이다.
    for me in [0, 1] {
        let mut w = on_deck(&[me], &[HUNG, SEATED]);
        w.players[me].as_mut().unwrap().seat(hoist::winches()[me].0 + Vec3::Y * RADIUS, Vec3::X);
        assert!(run(&mut w, 300, |_, _| forward(), |w| hoist_of(w).stage >= Stage::Cover), "{}", places(&w));
        let mut w = on_deck(&[me], &[HUNG, SEATED, SET]);
        w.players[me].as_mut().unwrap().seat(hoist::rope(me) + Vec3::Y * RADIUS, Vec3::X);
        w.cut_cameras();
        assert!(run(&mut w, 900, |_, _| forward(), |w| w.room() == Some(DOWN)), "{}", places(&w));
    }
}

/// 이정표에서 다시 서거나 문을 지나온 사람이 바닥만 내려다보지 않는다. 발은 화면의 아래 띠에 잘리지 않는다.
#[test]
fn arrivals_look_ahead() {
    for (players, camp) in ALL.into_iter().flat_map(|p| (0..CAMPS).map(move |c| (p, c))) {
        let mut w = wake(players, camp, 0.0);
        w.reveal = None;
        w.cut_cameras();
        for &i in players {
            let (pose, p) = (w.cameras[i].pose(), w.players[i].as_ref().unwrap());
            let down = |v: Vec3| (-v.y).atan2(v.with_y(0.0).length());
            let (sight, low) = (down(pose.target - pose.eye), down(feet(p) - pose.eye));
            let low = (low - sight).tan() / (pose.lens / 2.0).to_radians().tan();
            assert!(sight < 0.55 && low < 0.78, "{players:?} {camp} {i} 숙임 {sight:.2} 발 {low:.2}");
        }
    }
}

/// 짝이 어디서 들어오든 떠나든 끝까지 간다.
#[test]
fn partner_may_join_or_leave() {
    for (camp, groups) in [(0, &[][..]), (2, &[]), (2, &[HUNG]), (2, &[HUNG, SEATED]), (3, &[])] {
        for first in [0, 1] {
            let mut w = if camp == 2 { on_deck(&[first], groups) } else { wake(&[first], camp, 0.0) };
            (0..240).for_each(|_| w.step([w.bot(0), w.bot(1)]));
            w.join(1 - first);
            (0..240).for_each(|_| w.step([w.bot(0), w.bot(1)]));
            w.leave(first);
            assert!(finish(&mut w), "{camp} {groups:?} {first} {}", places(&w));
        }
    }
}

/// 짝이 내내 가만히 있어도 처음부터 끝까지 간다.
#[test]
fn an_idle_partner_blocks_nothing() {
    for (camp, idle) in (0..CAMPS).flat_map(|c| [(c, 0), (c, 1)]) {
        let mut w = wake(&[0, 1], camp, 0.0);
        assert!(run(&mut w, 60 * 300, |w, i| if i == idle { Input::IDLE } else { w.bot(i) }, |w| w.finished.is_some()), "{camp} {idle} {}", places(&w));
    }
}

/// 아무것이나 눌러 대도 갇히지 않고, 그다음에 제대로 가면 끝까지 간다.
#[test]
fn keys_mashed() {
    for (camp, groups) in [(0, &[][..]), (1, &[]), (2, &[]), (2, &[HUNG]), (2, &[HUNG, SEATED]), (2, &[HUNG, SEATED, SET]), (3, &[])] {
        let mut w = if camp == 2 { on_deck(&[0, 1], groups) } else { wake(&[0, 1], camp, 0.0) };
        let mut seed = (camp + groups.len()) as u32 * 7919 + 1;
        let mut next = move || { seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); seed >> 16 };
        let mut now = [Input::IDLE; 2];
        for t in 0..1800 {
            if t % 14 == 0 {
                now = [0, 1].map(|_| { let n = next(); Input { stick: Vec2::from_angle(n as f32), jump: n & 1 > 0, special: n & 2 > 0, dash: n & 4 > 0, roll: n & 8 > 0, spell: n & 16 > 0, ..Input::IDLE } });
            }
            w.step(now);
            assert!(w.players.iter().flatten().all(|p| p.pos.is_finite() && p.pos.y > -8.0), "{camp} {t} {}", places(&w));
        }
        assert!(finish(&mut w), "{camp} {groups:?} {}", places(&w));
    }
}

/// 길의 어디서 어느 쪽으로 뛰고 대시해도 받아지거나 내려서고, 거기서 제대로 가면 끝까지 간다.
#[test]
fn leaping_off_the_road() {
    let spots: Vec<Vec3> = roads(&Level::of(Place::Summit), CRANE)[0][0].iter().step_by(24).copied().collect();
    for (n, at) in spots.into_iter().enumerate() {
        for k in 0..8 {
            let mut w = wake(&[0], 0, 0.0);
            let dir = crate::keep::around(1.0, k as f32 * 45.0, 0.0);
            w.players[0].as_mut().unwrap().seat(at + Vec3::Y * RADIUS, dir);
            (0..3).for_each(|_| w.step([Input::IDLE; 2]));
            for t in 0..90 {
                let c = w.cameras[0];
                let stick = Vec2::new(dir.dot(c.right()), dir.dot(c.heading));
                w.step([Input { stick, jump: t % 24 < 14, dash: t % 30 == 20, ..Input::IDLE }, Input::IDLE]);
            }
            (0..200).for_each(|_| w.step([Input::IDLE; 2]));
            let sealed = w.players[0].as_ref().is_some_and(|p| polar(CRANE, p.pos)[0] < WALL[0] && p.pos.y < TOP);
            assert!(!sealed && w.room() == Some(CRANE), "{n} {k} {}", places(&w));
            assert!(run(&mut w, 60 * 90, |w, i| w.bot(i), |w| hoist_of(w).stage >= Stage::Raise), "{n} {k} {}", places(&w));
        }
    }
}

/// 길의 어디에서나 바닥이 발밑에 있고, 몸이 지날 만큼 비어 있다.
#[test]
fn walking_surfaces() {
    let mut w = on_deck(&[0], &[HUNG, SEATED, SET]);
    (0..5).for_each(|_| w.step([Input::IDLE; 2]));
    let mut holes = vec![];
    for (n, line) in crane::LINES.iter().chain(crane::CLOSE.iter()).chain(crane::HOME.iter()).chain(stair::LINES.iter()).enumerate() {
        for at in crate::keep::along(&line[0], 0.3, 0.0) {
            let under = w.level.ground_below(at + Vec3::Y * 0.8).map(|g| g.dist - 0.8);
            let hit = w.level.blocks.iter().find(|b| b.look == Look::Stage && b.push_out(at + Vec3::Y, 0.4).is_some_and(|(n, _)| n.y.abs() < 0.8));
            if under.is_none_or(|d| d.abs() > 0.4) || hit.is_some() {
                let room = room_of(at);
                holes.push((n, room, polar(room, at), at.y, under, hit.map(|b| b.half)));
            }
        }
    }
    assert!(holes.is_empty(), "{} {:?}", holes.len(), &holes[..holes.len().min(12)]);
}

/// 등과 이정표의 등은 단단한 바닥에 길을 비켜 서 있고, 어디를 걸어도 9 m 안에 등이 있다.
#[test]
fn lamps_are_never_far_apart() {
    let l = Level::of(Place::Summit);
    let floor = l.floor.as_ref().unwrap();
    assert_eq!(floor.camps.len(), CAMPS);
    let shrines: Vec<Vec3> = (0..CAMPS).map(|n| shrine(n, floor.camps[n])).collect();
    for &at in shrines.iter().chain(lamps(CRANE)) {
        let ground = l.ground_below(at + Vec3::Y * 0.5).map(|g| g.dist - 0.5);
        assert!(ground.is_some_and(|d| d.abs() < 0.4), "{:?} {at} {ground:?}", polar(room_of(at), at));
        let off = (0..2).map(|i| nearest(&roads(&l, room_of(at))[i][0], at).1.distance(at)).fold(f32::MAX, f32::min);
        assert!(off > 0.8, "{:?} 길에서 {off}", polar(room_of(at), at));
    }
    for at in crane::LINES.iter().flat_map(|line| &line[0]) {
        let near = lamps(CRANE).iter().chain(&shrines).map(|l| l.distance(*at)).fold(f32::MAX, f32::min);
        assert!(near < 9.0, "{:?} {near}", polar(CRANE, *at));
    }
}

/// 방의 번호와 두 끝이 맞고 이정표가 제 방에 있다. 벽돌은 저마다의 방에 든다.
#[test]
fn rooms_are_counted() {
    let l = Level::of(Place::Summit);
    let floor = l.floor.as_ref().unwrap();
    assert_eq!(floor.camps.iter().map(|c| floor.room(*c)).collect::<Vec<_>>(), [0, 0, 0, 1]);
    for n in 0..2 {
        assert_eq!(floor.span(n), SPANS[n]);
    }
    assert_eq!(floor.passages[0].ends.map(|e| floor.room(e.0)), [0, 1]);
}

const YY: [Option<bool>; 2] = [Some(true); 2];
const YN: [Option<bool>; 2] = [Some(true), Some(false)];
const NY: [Option<bool>; 2] = [Some(false), Some(true)];
const NN: [Option<bool>; 2] = [Some(false); 2];
const XX: [Option<bool>; 2] = [None; 2];
const XY: [Option<bool>; 2] = [None, Some(true)];

fn turns(runs: &[([Option<bool>; 2], u32)]) -> Vec<Turn> {
    let mut hands = Hands::default();
    let mut out = vec![];
    for (h, n) in runs {
        for _ in 0..*n {
            if out.last() != Some(&Turn::Set) {
                out.push(hands.tick(*h));
            }
        }
    }
    out
}

/// 둘이 넉넉히 쥔 다음 30틱 안에 함께 놓아야만 놓인다.
#[test]
fn letting_go_needs_both() {
    for yes in [&[(YY, 75), (NN, 1)][..], &[(YY, 75), (NY, 30), (NN, 1)], &[(YY, 900), (YN, 1), (NN, 1)], &[(YY, 80), (NY, 20), (YY, 5), (NN, 1)]] {
        assert!(turns(yes).contains(&Turn::Set), "{yes:?}");
    }
    let no = [
        &[(YY, 74), (NN, 99)][..],
        &[(YY, 75), (NY, 31), (NN, 99)],
        &[(YY, 80), (NY, 900)],
        &[(YY, 80), (XX, 1), (NN, 99)],
        &[(YY, 80), (XY, 1), (NY, 1), (NN, 99)],
        &[(YY, 80), (NY, 20), (XY, 1), (NN, 99)],
        &[(NN, 900)],
        &[(YN, 900), (NN, 9)],
    ];
    for no in no {
        assert!(!turns(no).contains(&Turn::Set), "{no:?}");
    }
    assert_eq!(turns(&[(YY, 75), (NY, 40)]).iter().filter(|t| **t == Turn::Back).count(), 1);
}

/// 두 사람이 줄 앞에서 쥘 차례까지 간다.
fn gripping(players: &[usize]) -> World {
    let mut w = on_deck(players, &[HUNG, SEATED]);
    assert!(run(&mut w, 60 * 30, |w, i| w.bot(i), |w| hoist_of(w).hands.tight == READY), "{players:?} {}", places(&w));
    w
}

fn grip(on: bool) -> Input {
    Input { spell: on, ..Input::IDLE }
}

/// 눈앞의 짝이 쥐고 있는 동안에는 혼자 아무리 떼고 쥐어도 놓이지 않는다. 대신 떼어 주지도 않는다.
#[test]
fn one_alone_never_ends_it() {
    for me in [0, 1] {
        let mut w = gripping(&[0, 1]);
        let hold = |n: u32, i: usize| grip(i != me || n % 120 < 60);
        for n in 0..3000 {
            w.step([hold(n, 0), hold(n, 1)]);
        }
        assert!(hoist_of(&w).set == 0 && !w.level.group_on(SET, w.tick));
    }
}

/// 쥔 채로 메뉴를 열고, 닫으면서 손을 떼어도 놓은 것이 아니다. 짝이 나가도 그렇다.
#[test]
fn a_pause_is_not_letting_go() {
    let mut w = gripping(&[0, 1]);
    let menu = |on: bool, held: bool| [Input { menu: on, ..grip(held) }, grip(held)];
    w.step(menu(true, true));
    (0..10).for_each(|_| w.step(menu(false, true)));
    assert!(w.paused());
    w.step(menu(true, true));
    (0..200).for_each(|_| w.step(menu(false, false)));
    assert!(!w.paused() && hoist_of(&w).set == 0);
    let mut w = gripping(&[0, 1]);
    w.leave(1);
    (0..200).for_each(|_| w.step([grip(false); 2]));
    assert_eq!(hoist_of(&w).set, 0);
    // 다시 쥐고 떼면 놓인다.
    assert!(finish(&mut w));
}

/// 줄 앞에서 내내 아무것도 안 누르는 짝의 손은 늦게나마 함께 놓인다. 막대라도 움직이는 짝의 손은 대신 놓지 않는다.
#[test]
fn a_still_partner_lets_go_along() {
    for stirs in [false, true] {
        let mut w = on_deck(&[0, 1], &[HUNG, SEATED]);
        assert!(run(&mut w, 60 * 30, |w, i| w.bot(i), |w| hoist_of(w).stage == Stage::Grip));
        let hands = |w: &World, i: usize| if i == 0 { grip(hoist_of(w).hands.tight < READY) } else { Input { stick: if stirs && w.tick % 200 < 3 { Vec2::X } else { Vec2::ZERO }, ..Input::IDLE } };
        assert!(!run(&mut w, 300, hands, |w| hoist_of(w).set > 0));
        assert_eq!(run(&mut w, 2400, hands, |w| hoist_of(w).set > 0), !stirs);
    }
}

/// 두 사람이 저마다 제 물레 앞에 섰다.
fn at_winches(groups: &[usize]) -> World {
    let mut w = on_deck(&[0, 1], groups);
    for i in [0, 1] {
        w.players[i].as_mut().unwrap().seat(hoist::winches()[i].0 + Vec3::Y * RADIUS, Vec3::X);
    }
    w.step([Input::IDLE; 2]);
    w
}

/// 기다리기만 하던 짝의 차례를 바로 빼앗지 않는다. 도르래를 건 다음과 돌을 내릴 때, 등을 덮을 때 모두 거기서부터 센다.
#[test]
fn waiting_is_not_idling() {
    let mut w = at_winches(&[]);
    (0..400).for_each(|t| w.step([Input { jump: t % 100 == 0, ..Input::IDLE }, Input::IDLE]));
    w.step([grip(true), Input::IDLE]);
    (0..PATIENCE).for_each(|_| w.step([Input::IDLE; 2]));
    assert_eq!(hoist_of(&w).rigged, [true, false]);
    assert!(run(&mut w, 120, |_, _| Input::IDLE, |w| hoist_of(w).rigged[1]));

    let mut w = at_winches(&[HUNG]);
    assert!(run(&mut w, 60 * 120, |w, i| w.bot(i), |w| hoist_of(w).stage == Stage::Lower));
    let y = hoist_of(&w).y;
    (0..PATIENCE - 2).for_each(|_| w.step([grip(true), Input::IDLE]));
    assert_eq!(hoist_of(&w).y, y);
    assert!(run(&mut w, 600, |_, i| grip(i == 0), |w| hoist_of(w).stage >= Stage::Ask));

    let mut w = on_deck(&[0, 1], &[HUNG, SEATED]);
    assert!(run(&mut w, 60 * 30, |w, i| w.bot(i), |w| hoist_of(w).stage == Stage::Cover));
    (0..380).for_each(|_| w.step([Input::IDLE; 2]));
    w.step([grip(true), Input::IDLE]);
    (0..PATIENCE * 2).for_each(|_| w.step([Input::IDLE; 2]));
    assert_eq!(hoist_of(&w).covers, [0, hoist::COVER]);
}

/// 화면의 그림이 하라는 대로만 해도 끝까지 간다. 그림은 깜빡거리지 않는다.
#[test]
fn the_pictures_alone_are_enough() {
    for players in ALL {
        let mut w = on_deck(players, &[]);
        let obey = |w: &World, i: usize| match calls(w, i) {
            Some((_, hoist::Press::Hold)) => grip(true),
            Some((_, hoist::Press::Tap)) => grip(w.tick % 20 < 10),
            Some((_, hoist::Press::Let)) => Input::IDLE,
            None if w.players[i].is_some() && (hoist_of(w).stage >= Stage::Ask || hoist::view(w, i).is_none()) => w.bot(i),
            None => Input::IDLE,
        };
        let (mut last, mut changes) = ([None; 2], 0);
        while hoist_of(&w).set == 0 {
            w.step([obey(&w, 0), obey(&w, 1)]);
            let now = [0, 1].map(|i| calls(&w, i).map(|c| c.1));
            changes += u32::from(hoist_of(&w).stage == Stage::Raise && now != last);
            last = now;
            assert!(w.time() < 60 * 100, "{players:?} {}", places(&w));
        }
        println!("{players:?} {}초, 감는 동안 그림이 {changes}번 바뀐다", w.time() / 60);
        assert!(changes < 20, "{players:?} {changes}");
    }
}

/// 받침틀을 뛰어넘어 빈 테에 든 사람은 빠졌다가 마루로 돌아온다. 돌이 내려오는 동안에도 그렇다.
#[test]
fn nobody_stays_in_the_ring() {
    for groups in [&[][..], &[HUNG]] {
        let mut w = on_deck(&[0, 1], groups);
        let at = w.players[0].as_ref().unwrap().pos;
        w.players[0].as_mut().unwrap().pos = spot(CRANE, 0.2, 90.0, DECK + 1.5);
        (0..300).for_each(|_| w.step([Input::IDLE; 2]));
        let p = w.players[0].as_ref().unwrap();
        assert!(p.active() && p.pos.distance(at) < 1.0, "{}", places(&w));
    }
}

/// 버팀목이 빠지기 전에는 아무도 그 안에 서지 못한다.
#[test]
fn the_strut_stands_in_the_way() {
    let mut w = gripping(&[0, 1]);
    w.step([grip(false); 2]);
    let strut = w.level.blocks[hoist_of(&w).strut].clone();
    while hoist_of(&w).set < hoist::OPEN {
        w.step([forward(); 2]);
        assert!(w.players.iter().flatten().all(|p| strut.push_out(p.pos, 0.1).is_none()), "{}", places(&w));
    }
    assert!(run(&mut w, 600, |_, _| forward(), |w| w.room() == Some(DOWN)), "{}", places(&w));
}

/// 방을 훑어본 다음, 벗어 둔 돌 앞에서 첫말이 나온다. 이름이 올라가는 동안 꺼도 다음에 다시 듣는다.
#[test]
fn the_first_words_wait_for_the_basket() {
    let mut w = World::new(Level::of(Place::Summit));
    climb(&mut w);
    (w.story, w.calm) = (true, false);
    for i in [0, 1] {
        w.join(i);
    }
    assert!(w.reveal.is_some());
    while w.reveal.is_some() {
        w.step([Input::IDLE; 2]);
        assert!(w.talk.is_none() && w.time() < 400);
    }
    assert!(run(&mut w, 600, |_, _| forward(), |w| w.talk.as_ref().is_some_and(|t| t.scene == Scene::Enter(Place::Summit))));
    let mut w = wake(&[0], 3, 0.0);
    w.story = true;
    w.told.push(Scene::Enter(Place::Summit));
    assert!(finish(&mut w));
    let mut again = World::new(Level::of(Place::Roof));
    assert!(again.restore(&w.save()) && !again.told.iter().any(|s| tale::fades(*s)), "{:?}", again.told);
}

/// 저마다 짝의 등만 덮는다. 제 등은 덮지 못하고, 혼자면 짝이 나중에 덮는다.
#[test]
fn each_covers_the_other() {
    let cover = |w: &World| hoist_of(w).covers;
    let mut w = on_deck(&[0, 1], &[HUNG, SEATED]);
    assert!(run(&mut w, 900, |w, i| if hoist_of(w).stage >= Stage::Cover { Input::IDLE } else { w.bot(i) }, |w| hoist_of(w).stage == Stage::Cover));
    (0..120).for_each(|n| w.step([grip(n % 2 == 1), Input::IDLE]));
    assert_eq!(cover(&w), [0, hoist::COVER]);
    (0..120).for_each(|_| w.step([Input { stick: Vec2::ZERO, ..Input::IDLE }; 2]));
    assert_eq!(cover(&w)[0], 0);
    assert!(w.wick(1).min(w.wick(0)) < 0.3 && w.wick(0).max(w.wick(1)) == 1.0);
    // 둘이 한꺼번에 눌러도 차례로 씌우고 제 줄로 돌아온다.
    let mut w = on_deck(&[0, 1], &[HUNG, SEATED]);
    assert!(run(&mut w, 900, |w, i| if hoist_of(w).stage >= Stage::Cover { Input::IDLE } else { w.bot(i) }, |w| hoist_of(w).stage == Stage::Cover));
    (0..400).for_each(|n| w.step([grip(n % 20 == 1); 2]));
    assert!(hoist_of(&w).stage >= Stage::Grip && (0..2).all(|i| feet(w.players[i].as_ref().unwrap()).distance(hoist::post(i).0) < 0.1), "{}", places(&w));
    let mut w = on_deck(&[1], &[HUNG, SEATED]);
    assert!(run(&mut w, 900, |w, i| if hoist_of(w).stage >= Stage::Cover { Input::IDLE } else { w.bot(i) }, |w| hoist_of(w).stage == Stage::Cover));
    (0..600).for_each(|_| w.step([Input::IDLE; 2]));
    assert_eq!(cover(&w), [0; 2], "부탁은 들어 줘야 한다");
}

/// 누가 어떻게 누르든 돌은 오르기만 하고 끝내 오른다.
#[test]
fn any_hands_raise_the_stone() {
    let mash = |seed: u32, [p, q]: [u32; 2]| move |t: u32| {
        let roll = |k: u32| (t / 10 + 1).wrapping_mul(2_654_435_761).wrapping_add(seed * 97 + k * 7919).wrapping_mul(1_664_525) >> 8 & 255;
        [roll(1) < p, roll(2) < q]
    };
    let hands: [(&str, &[usize], Box<dyn Fn(u32) -> [bool; 2]>); 6] = [
        ("1P가 누르고만", &[0, 1], Box::new(|t| [true, t % 100 == 0])),
        ("혼자 누르고만", &[1], Box::new(|_| [true; 2])),
        ("마구", &[0, 1], Box::new(mash(1, [154, 128]))),
        ("마구", &[0, 1], Box::new(mash(2, [128, 154]))),
        ("마구", &[0, 1], Box::new(mash(3, [102, 180]))),
        ("마구", &[0], Box::new(mash(4, [205, 51]))),
    ];
    for (name, players, hands) in hands {
        let mut w = on_deck(players, &[HUNG]);
        for &i in players {
            w.players[i].as_mut().unwrap().seat(hoist::winches()[i].0 + Vec3::Y * RADIUS, Vec3::X);
        }
        w.step([Input::IDLE; 2]);
        let (mut t, mut y) = (0, 0.0);
        while hoist_of(&w).stage == Stage::Raise {
            w.step(hands(t).map(grip));
            t += 1;
            assert!(hoist_of(&w).y >= y && t < 60 * 150, "{name} {t} {}", places(&w));
            y = hoist_of(&w).y;
        }
        println!("{name} {players:?} {}초", t / 60);
    }
}

/// 도는 돌은 누구의 머리 위로도 지나지 않고, 테의 한가운데에 멎는다.
#[test]
fn the_stone_never_crosses_a_head() {
    for k in 0..=60 {
        let at = hoist::hang(k as f32 / 60.0);
        for (post, _) in hoist::winches() {
            assert!((at - post).with_y(0.0).length() > 2.4, "{k}");
        }
        assert!((at - hoist::mast()).with_y(0.0).length() - hoist::ARM < 0.01);
    }
    assert!(polar(CRANE, hoist::hang(0.0))[0] - 16.0 < 0.01 && polar(CRANE, hoist::hang(1.0))[0] < 0.01);
}

/// 할 일이 있는 동안에는 늘 누군가에게 버튼 그림이 뜬다.
#[test]
fn keys_always_show() {
    for players in ALL {
        let mut w = on_deck(players, &[]);
        let mut blank = 0;
        while hoist_of(&w).set == 0 {
            w.step([w.bot(0), w.bot(1)]);
            let ready = hoist::view(&w, players[0]).is_some() && hoist_of(&w).stage != Stage::Ask && !(1..hoist::COVER).contains(&hoist_of(&w).covers[players[0]]) && hoist_of(&w).errand == [0; 2] && hoist_of(&w).rig.iter().all(|t| *t % hoist::RIG == 0);
            blank = if ready && players.iter().all(|&i| calls(&w, i).is_none()) { blank + 1 } else { 0 };
            assert!(blank < 75 && w.time() < 60 * 120, "{players:?} {}", places(&w));
        }
    }
}

/// 돌을 놓기 전에는 돌집에 들 수 없고, 돌아가는 길은 열려 있다. 놓은 다음에는 그 반대다.
#[test]
fn the_stairhead_is_shut_until_the_stone_is_set() {
    for (groups, opens) in [(&[][..], false), (&[HUNG, SEATED, SET], true)] {
        let mut w = on_deck(&[0], groups);
        let door = crane::out().0;
        w.players[0].as_mut().unwrap().seat(spot(CRANE, 7.0, 188.0, DECK) + Vec3::Y * RADIUS, Vec3::NEG_X);
        w.cut_cameras();
        assert_eq!(w.can_go_home(), !opens);
        for t in 0..400 {
            let (c, p) = (w.cameras[0], w.players[0].as_ref().unwrap().pos);
            let dir = (door - p).with_y(0.0).normalize_or(Vec3::NEG_X);
            w.step([Input { stick: Vec2::new(dir.dot(c.right()), dir.dot(c.heading)), special: t % 20 == 0, jump: t % 50 > 30, ..Input::IDLE }, Input::IDLE]);
        }
        assert_eq!(w.room() == Some(DOWN), opens, "{}", places(&w));
    }
}

/// 안쪽과 바깥쪽에서 앞만 누르는 두 사람이 끝까지 나란하고, 앞선 사람은 기다리듯 느려진다.
#[test]
fn side_by_side() {
    let mut w = wake(&[0, 1], 3, 0.0);
    for (i, r) in [(0, 7.2), (1, 9.8)] {
        w.players[i].as_mut().unwrap().seat(spot(DOWN, r, 160.0, stair::HIGH) + Vec3::Y * RADIUS, Vec3::X);
    }
    w.cut_cameras();
    let mut far = 0f32;
    while w.finished.is_none() {
        w.step([forward(); 2]);
        assert!(w.time() < 60 * 60 && w.players.iter().flatten().all(|p| p.active()), "{}", places(&w));
        let gone = w.players.each_ref().map(|p| super::gone(&stair::ROAD, feet(p.as_ref().unwrap())));
        far = far.max((gone[0] - gone[1]).abs());
        assert!(w.one_screen, "{}", places(&w));
    }
    println!("{far}");
    assert!(far < 3.5, "{far}");
    // 멀리 떨어지면 저마다 제 화면을 본다.
    let mut w = wake(&[0, 1], 3, 0.0);
    w.players[1].as_mut().unwrap().seat(spot(DOWN, stair::ROUND, 80.0, stair::fall(80.0)) + Vec3::Y * RADIUS, Vec3::X);
    w.step([Input::IDLE; 2]);
    assert!(!w.one_screen);
}

/// 창가의 말은 다음 창에 닿기 전에 끝난다.
#[test]
fn words_end_before_the_next_window() {
    let mut w = wake(&[0], 3, 0.0);
    w.story = true;
    let mut heard = vec![];
    while w.finished.is_none() {
        w.step([if w.talk.is_some() { w.bot(0) } else { forward() }, Input::IDLE]);
        if let Some((line, _)) = w.call().filter(|c| heard.last() != Some(&c.0.text)) {
            heard.push(line.text);
        }
        assert!(w.time() < 60 * 90, "{}", places(&w));
    }
    println!("{heard:?}");
    // 일곱 해 만의 계단을 걸어 내려온다. 내리막이라고 달리게 되지 않는다.
    assert!(w.time() > 60 * 15, "{}", w.time());
    assert!(heard.len() == 6 && w.told.contains(&Scene::Sight(Place::Summit, 1)), "{heard:?}");
}

/// 물레의 옆이나 뒤에 선 사람도 누르라는 그림을 보고, 누르면 돌아가서 손잡이를 쥔다. 손잡이 앞에서 쉬는 짝은 비켜선다.
#[test]
fn a_winch_takes_hands_from_any_side() {
    for (s, all) in [(0, [(9.9, 290.0), (9.9, 299.0), (9.4, 299.0)]), (1, [(10.5, 214.0), (9.9, 215.0), (9.1, 202.0)])] {
        for (out, a) in all {
            let mut w = on_deck(&[0, 1], &[HUNG]);
            let idle = spot(CRANE, 9.0, 255.0, DECK);
            for (i, at) in [(s, spot(CRANE, out, a, DECK)), (1 - s, idle)] {
                let p = w.players[i].as_mut().unwrap();
                (p.pos, p.prev_pos, p.vel) = (at + Vec3::Y * RADIUS, at + Vec3::Y * RADIUS, Vec3::ZERO);
            }
            w.step([Input::IDLE; 2]);
            assert!(s == 1 || calls(&w, s).is_some(), "{s} {out} {a} {}", places(&w));
            let took = run(&mut w, 120, |_, i| grip(i == s), |w| hoist_of(w).hold[s] == Some(s));
            assert!(took, "{s} {out} {a} {}", places(&w));
        }
    }
    let mut w = on_deck(&[0, 1], &[HUNG]);
    for (i, far) in [(0, 1.0), (1, 0.3)] {
        let (to, face) = hoist::winches()[0];
        let at = to - face * far + Vec3::Y * RADIUS;
        let p = w.players[i].as_mut().unwrap();
        (p.pos, p.prev_pos, p.vel) = (at, at, Vec3::ZERO);
    }
    assert!(run(&mut w, 200, |_, i| grip(i == 0), |w| hoist_of(w).hold[0] == Some(0) && hoist_of(w).work[0]), "{}", places(&w));
}

/// 무게가 다 옮겨 오기 전에 떼고 앞을 밀어도, 앞은 돌 쪽이다. 놓은 다음의 앞은 돌집 쪽이다.
#[test]
fn forward_stays_toward_the_stone() {
    let out = |w: &World, i: usize| polar(CRANE, w.players[i].as_ref().unwrap().pos)[0];
    for players in ALL {
        for when in [10, 20, 30, 60] {
            let mut w = on_deck(players, &[HUNG, SEATED]);
            assert!(run(&mut w, 60 * 30, |w, i| w.bot(i), |w| hoist_of(w).hands.tight == when), "{}", places(&w));
            for _ in 0..90 {
                w.step([forward(); 2]);
                assert!(players.iter().all(|&i| out(&w, i) < 3.2), "{players:?} {when} {}", places(&w));
            }
        }
        let mut w = on_deck(players, &[HUNG, SEATED]);
        assert!(run(&mut w, 60 * 60, |w, i| w.bot(i), |w| hoist_of(w).set == 20));
        assert!(run(&mut w, 60 * 20, |_, _| forward(), |w| w.room() == Some(DOWN)), "{}", places(&w));
    }
}

/// 비계를 한 번 오르면 새 널 셋이 휘고, 동인 줄 셋이 조이고, 바람이 세 번 돈다. 둘이 나란히 올라도 한 자리에서 한 번만 운다.
#[test]
fn the_scaffold_answers_each_step() {
    for who in [&[0][..], &[0, 1]] {
        let mut w = wake(who, 0, 0.0);
        let (mut heard, mut seen) = ([0; 3], 0);
        while hoist_of(&w).stage == Stage::Rig && w.time() < 60 * 60 {
            w.step([w.bot(0), if who.len() > 1 { w.bot(1) } else { Input::IDLE }]);
            for n in w.notices.iter().filter(|n| n.tick > seen) {
                if let crate::Event::Cue(k @ ramp::BOARD..=ramp::GUST) = n.event {
                    heard[usize::from(k - ramp::BOARD)] += 1;
                }
            }
            seen = w.tick;
        }
        assert_eq!(heard, [3, 3, 3], "{who:?}");
    }
}

/// 이름이 다 오르면 마지막으로 오르기 전의 마당이 남는다. 처음에는 넘길 수 없고 다시 보면 넘긴다.
#[test]
fn the_end_returns_to_the_yard() {
    let mut w = on_deck(&[0, 1], &[]);
    w.story = true;
    for again in [false, true] {
        w.finished = Some(w.tick - w.entered);
        assert_eq!(w.credited(), again);
        w.hasten();
        let mut ticks = 0;
        let save = loop {
            if let Some(save) = w.close() {
                break save;
            }
            // 넘기는 Start는 메뉴 버튼이기도 하다. 한동안 누르고 있어도 이름이 멎지 않는다.
            w.step([Input { menu: ticks < 6, ..Input::IDLE }; 2]);
            ticks += 1;
        };
        // 넘겨도 어두워질 틈은 남는다.
        assert!(ticks == if again { tale::FADE } else { CREDITS }, "{ticks}");
        let mut next = World::new(crate::level::Level::of(Place::Well));
        next.story = true;
        next.restore(&save);
        assert_eq!(next.place(), Place::Well);
        assert!(next.credited() && !next.told.iter().any(|s| tale::fades(*s)) && next.finished.is_none());
        // 다시 오르고 한참 지난 뒤로 친다.
        w = on_deck(&[0, 1], &[]);
        w.story = true;
        w.told = next.told;
        w.tick += CREDITS;
    }
}
