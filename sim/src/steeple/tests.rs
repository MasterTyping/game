//! 모든 방에 도는 시험과, 방 하나만 도는 틀. 방의 장치를 재는 시험은 저마다의 파일에 있다.

use glam::{Quat, Vec2};

use super::*;
use crate::level::Look;
use crate::rpg::Skill;

pub(crate) const ALL: [&[usize]; 3] = [&[0], &[1], &[0, 1]];
pub(crate) const CAMPS: usize = 9;
/// 방마다 첫 이정표.
const FIRST: [usize; 5] = [0, 2, 5, 7, 8];

/// 이정표 `camp` 옆에서 옆으로 `off`만큼 비켜 시작한다. 거기까지 오는 동안 본 방과 배운 것을 갖고 있다.
pub(crate) fn wake(players: &[usize], camp: usize, off: f32) -> World {
    let mut w = World::new(Level::of(Place::Steeple));
    w.story = false;
    for skill in [Skill::WallKick, Skill::Wind, Skill::DoubleJump, Skill::Beast, Skill::Hook, Skill::Dash, Skill::Water, Skill::Pound, Skill::Earth] {
        w.party.learn(skill);
    }
    let floor = w.level.floor_mut();
    let room = floor.room(floor.camps[camp]);
    floor.camp = Some(camp);
    floor.visited[..room + usize::from(camp > 0)].fill(true);
    players.iter().for_each(|&i| w.join(i));
    w.step([Input::IDLE; 2]);
    for &i in players {
        let p = w.players[i].as_ref().unwrap().pos;
        let at = p + ahead(w.level.floor.as_ref().unwrap(), p).cross(Vec3::Y) * off;
        let dir = ahead(w.level.floor.as_ref().unwrap(), at);
        w.players[i].as_mut().unwrap().seat(at, dir);
    }
    w.cut_cameras();
    w
}

/// `done`이 될 때까지 `press`대로 누른다. 틱이 다하면 `false`.
pub(crate) fn run(w: &mut World, ticks: u32, press: impl Fn(&World, usize) -> Input, done: impl Fn(&World) -> bool) -> bool {
    for _ in 0..ticks {
        if done(w) {
            return true;
        }
        w.step([press(w, 0), press(w, 1)]);
    }
    done(w)
}

/// `room`번 방의 첫 이정표에서 다음 방까지 봇으로 간다. 걸린 틱을 돌려준다.
pub(crate) fn run_room(room: usize, players: &[usize]) -> u32 {
    let mut w = wake(players, FIRST[room], 0.0);
    let from = w.tick;
    assert!(run(&mut w, 60 * 120, |w, i| w.bot(i), |w| w.room() != Some(room)), "{room} {players:?} {:?}", places(&w));
    assert_eq!(w.falls, 0, "{room} {players:?}");
    w.tick - from
}

/// 봇으로 무대의 문간까지 간다. 거기서부터는 싸움의 몫이다.
pub(crate) fn finish(w: &mut World) -> bool {
    run(w, 60 * 240, |w, i| w.bot(i), |w| w.room() == Some(STAGE))
}

pub(crate) fn places(w: &World) -> Vec<(Option<usize>, [f32; 2], Vec3)> {
    let room = w.room().unwrap_or(0);
    w.players.iter().flatten().map(|p| (w.room(), polar(room, p.pos), p.pos - AXIS[room])).collect()
}

/// 눈에서 가슴까지 가리는 것.
pub(crate) fn hides(w: &World, i: usize) -> Option<Vec3> {
    let chest = w.players[i].as_ref()?.pos + Vec3::Y * 0.3;
    let eye = w.cameras[i].eye();
    w.level.blocks.iter().filter(|b| b.solid() && !matches!(b.look, Look::Unseen | Look::Barrier)).find(|b| b.ray(eye, chest - eye).is_some_and(|(t, _)| t < 1.0) || b.push_out(eye, 0.05).is_some()).map(|b| b.center)
}

/// 혼자서도(누구로든) 둘이서도, 처음부터 무대까지 떨어지지 않고 간다. 화면은 가는 쪽을 등지지 않는다.
#[test]
fn every_party_gets_through() {
    for players in ALL {
        let mut w = wake(players, 0, 0.0);
        let (mut rooms, mut faced) = (vec![0], [0; 2]);
        while w.room() != Some(STAGE) {
            w.step([w.bot(0), w.bot(1)]);
            for &i in players {
                let p = w.players[i].as_ref().unwrap().pos;
                let back = w.cameras[i].dir.dot(ahead(w.level.floor.as_ref().unwrap(), p)) < -0.3;
                faced[i] = if back && w.room() != Some(STAGE) { faced[i] + 1 } else { 0 };
                assert!(faced[i] < 45, "{players:?} {i} {:?}", places(&w));
            }
            if w.room().is_some_and(|r| rooms.last() != Some(&r)) {
                rooms.push(w.room().unwrap());
            }
            assert!(w.time() < 60 * 240, "{players:?} {rooms:?} {:?}", places(&w));
        }
        println!("{players:?} {}초", w.time() / 60);
        assert_eq!(rooms, [BOARD, STAIR, HUSH, WIND, STAGE], "{players:?}");
        assert_eq!(w.falls, 0, "{players:?}");
    }
}

#[test]
fn every_room_runs_alone() {
    for room in 0..STAGE {
        for players in ALL {
            println!("{room} {players:?} {}틱", run_room(room, players));
        }
    }
}

/// 어느 이정표에서 다시 서도 무대까지 간다. 저장하고 이어도 같은 데서 선다.
#[test]
fn every_camp_leads_on() {
    for camp in 0..CAMPS {
        let mut w = wake(&[0], camp, 0.0);
        assert_eq!(w.level.floor_mut().camp, Some(camp));
        w.party.cleared.extend([Place::Roof, Place::Belfry, Place::Glass, Place::Keep]);
        let mut again = World::new(Level::of(Place::Roof));
        assert!(again.restore(&w.save()), "{camp}");
        again.story = false;
        again.join(0);
        let at = |w: &World| w.players[0].as_ref().unwrap().pos;
        assert!(at(&w).distance(at(&again)) < 1.5, "{camp} {} {}", at(&w), at(&again));
        assert!(finish(&mut again), "{camp} {:?}", places(&again));
    }
}

/// 앞만 눌러도, 옆으로 비켜 서 있었어도 다음 방까지 떨어지지 않고 간다. 그동안 화면은 부드럽게 돌고 몸은 가리지 않는다.
#[test]
fn forward_alone_reaches_every_door() {
    std::thread::scope(|all| (0..CAMPS - 1).step_by(3).for_each(|first| drop(all.spawn(move || {
        for (camp, off, calm, me) in (first..(first + 3).min(CAMPS - 1)).flat_map(|c| [(c, 0.0, false, 0), (c, -1.5, false, 0), (c, 1.5, false, 0), (c, 0.0, true, 0), (c, 0.0, false, 1)]) {
            let mut w = wake(&[me], camp, off);
            w.calm = calm;
            w.reveal = None;
            let home = w.room();
            let what = format!("이정표 {camp} {off} {calm} {me}");
            let (mut all, mut hidden, mut run) = (0, 0, 0);
            let (mut turned, mut moved) = ((0f32, vec![]), (0f32, vec![]));
            while w.room() == home {
                w.step([forward(); 2]);
                let p = w.players[me].as_ref().unwrap();
                assert!(p.active() && w.time() < 60 * 60, "{what} {:?}", places(&w));
                if w.paused() || w.fade.is_some() {
                    continue;
                }
                let (new, old) = (w.cameras[me].pose(), w.prev_cameras[me].pose());
                let (t, m) = ((new.target - new.eye).angle_between(old.target - old.eye), new.eye.distance(old.eye));
                if t > turned.0 { turned = (t, places(&w)) }
                if m > moved.0 { moved = (m, places(&w)) }
                all += 1;
                if let Some(at) = hides(&w, me) {
                    (hidden, run) = (hidden + 1, run + 1);
                    assert!(run <= 20, "{what} {:?} 눈 {} {at}에 가렸다", places(&w), new.eye);
                } else {
                    run = 0;
                }
            }
            println!("{what}: {all}틱, 가림 {hidden}, 돎 {:.3}, 눈 {:.2}", turned.0, moved.0);
            assert_eq!(w.falls, 0, "{what}");
            assert!(turned.0 < 0.08, "{what} {turned:?}");
            assert!(moved.0 < 1.5, "{what} {moved:?}");
            assert!(hidden * 100 <= all * 3, "{what} {hidden}/{all}");
        }
    }))));
}

/// 처음에서 무대까지 앞만 누른다. 짝이 있어도 없어도, 짝도 앞만 눌러도 된다.
#[test]
fn forward_alone_walks_the_whole_floor() {
    for players in ALL {
        let mut w = wake(players, 0, 0.0);
        assert!(run(&mut w, 60 * 180, |_, _| forward(), |w| w.room() == Some(STAGE)), "{players:?} {:?}", places(&w));
        assert_eq!(w.falls, 0, "{players:?}");
    }
}

/// 문을 지나 새 방에 들어서거나 이정표에서 다시 선 사람이 바닥만 내려다보지 않는다. 발은 화면의 아래 띠에 잘리지 않는다.
#[test]
fn arrivals_look_ahead() {
    for players in ALL {
        let look = |w: &World, what: &str| for &i in players {
            if w.room() == Some(STAGE) {
                continue;
            }
            let (pose, p) = (w.cameras[i].pose(), w.players[i].as_ref().unwrap());
            let down = |v: Vec3| (-v.y).atan2(v.with_y(0.0).length());
            let (sight, feet) = (down(pose.target - pose.eye), down(p.pos - Vec3::Y * RADIUS - pose.eye));
            let low = (feet - sight).tan() / (pose.lens / 2.0).to_radians().tan();
            assert!(sight < 0.55 && low < 0.78, "{players:?} {i} {what} 숙임 {sight:.2} 발 {low:.2} {:?}", places(w));
        };
        for camp in 0..CAMPS - 1 {
            let mut w = wake(players, camp, 0.0);
            w.reveal = None;
            w.cut_cameras();
            look(&w, &format!("이정표 {camp}"));
        }
        let mut w = wake(players, 0, 0.0);
        let (mut room, mut since) = (w.room(), 60);
        while w.room() != Some(STAGE) {
            w.step([w.bot(0), w.bot(1)]);
            if w.room() != room {
                (room, since) = (w.room(), 0);
            }
            if since < 60 && w.fade.is_none() && !w.revealing() {
                since += 1;
                look(&w, &format!("문 {room:?}"));
            }
        }
    }
}

/// 짝이 어느 방에서 들어오든 떠나든 길이 막히지 않는다.
#[test]
fn partner_may_join_or_leave() {
    for camp in [0, 1, 3, 5, 7] {
        for first in [0, 1] {
            let mut w = wake(&[first], camp, 0.0);
            (0..120).for_each(|_| w.step([w.bot(0), w.bot(1)]));
            w.join(1 - first);
            (0..180).for_each(|_| w.step([w.bot(0), w.bot(1)]));
            w.leave(first);
            assert!(finish(&mut w), "{camp} {first} {:?}", places(&w));
        }
    }
}

/// 짝이 가만히 있어도 문 앞에 선 사람이 잠깐 뒤에 함께 데리고 넘어간다. 걷는 짝은 기다린다.
#[test]
fn an_idle_partner_holds_no_door() {
    for (room, idle) in (0..STAGE).flat_map(|room| [(room, 0), (room, 1)]) {
        let mut w = wake(&[0, 1], FIRST[room], 0.0);
        assert!(run(&mut w, 60 * 60, |w, i| if i == idle { Input::IDLE } else { w.bot(i) }, |w| w.room() != Some(room)), "{room} {idle} {:?}", places(&w));
    }
}

/// 아무것이나 눌러 대도 바닥 밑이나 벽 밖에 갇히지 않고, 그다음에 제대로 가면 무대까지 간다.
#[test]
fn keys_mashed() {
    for camp in 0..CAMPS - 1 {
        let mut w = wake(&[0, 1], camp, 0.0);
        let mut seed = camp as u32 * 7919 + 1;
        let mut next = move || { seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); seed >> 16 };
        let mut now = [Input::IDLE; 2];
        for t in 0..1200 {
            if t % 14 == 0 {
                now = [0, 1].map(|_| { let n = next(); Input { stick: Vec2::from_angle(n as f32), jump: n & 1 > 0, special: n & 2 > 0, dash: n & 4 > 0, roll: n & 8 > 0, ..Input::IDLE } });
            }
            w.step(now);
            assert!(w.players.iter().flatten().all(|p| p.pos.is_finite() && p.pos.y > -8.0), "{camp} {t} {:?}", places(&w));
        }
        assert!(finish(&mut w), "{camp} {:?} {:?}", places(&w), w.level.floor.as_ref().unwrap().throne.lanes.iter().map(|l| (l.owner, l.rank, l.lit, l.lead, l.done(&w))).filter(|l| !l.4).collect::<Vec<_>>());
    }
}

/// 길의 어디에서나 바닥이 발밑에 있고, 몸이 지날 만큼 비어 있다.
#[test]
fn walking_surfaces() {
    let mut w = wake(&[0], 2, 0.0);
    let roads = (0..STAGE).flat_map(roads);
    // 널이 오가는 상과 계단은 다 놓인 모습으로 잰다.
    w.level.switches.iter_mut().for_each(|s| s.on_until = u32::MAX);
    (0..200).for_each(|_| w.step([Input::IDLE; 2]));
    let mut holes = vec![];
    for (n, line) in roads.enumerate() {
        let (mut far, mut gap) = (0.0, 0.0);
        for pair in line[0].windows(2).filter(|p| (p[0].y - p[1].y).abs() < 15.0) {
            let parts = (pair[0].distance(pair[1]) / 0.3).ceil() as usize;
            for k in 0..parts {
                let at = pair[0].lerp(pair[1], k as f32 / parts as f32);
                let room = w.level.floor_mut().room(at);
                far += pair[0].distance(pair[1]) / parts as f32;
                match w.level.ground_below(at + Vec3::Y * 0.8).map(|g| g.dist - 0.8) {
                    Some(d) if d.abs() < 0.45 => gap = 0.0,
                    _ => gap += pair[0].distance(pair[1]) / parts as f32,
                }
                if gap > 0.8 {
                    holes.push((n, far, room, at - AXIS[room]));
                }
                let hit = w.level.blocks.iter().find(|b| b.solid() && b.look == Look::Stage && b.push_out(at + Vec3::Y * 1.0, 0.4).is_some_and(|(n, _)| n.y.abs() < 0.8));
                if let Some(hit) = hit {
                    holes.push((n + 100, far, room, at - AXIS[room]));
                    println!("{:?} {:?}", at - AXIS[room], hit);
                }
            }
        }
    }
    assert!(holes.is_empty(), "{holes:?}");
}

/// 등과 이정표의 등은 단단한 바닥에 길을 비켜 서 있고, 어디를 걸어도 9 m 안에 등이 있다.
#[test]
fn lamps_are_never_far_apart() {
    let mut w = wake(&[0], 0, 0.0);
    let camps = w.level.floor_mut().camps.clone();
    assert_eq!(camps.len(), CAMPS);
    let shrines: Vec<Vec3> = (0..CAMPS - 1).map(|n| shrine(n, camps[n])).collect();
    for &at in shrines.iter().chain((0..5).flat_map(|n| lamps(n))) {
        let floor = w.level.floor.as_ref().unwrap();
        let room = floor.room(at);
        let ground = w.level.ground_below(at + Vec3::Y * 0.5).map(|g| g.dist - 0.5);
        // 상의 등은 받침다리에, 계단의 등은 기둥의 등걸이에 걸려 있다.
        let hung = room == BOARD || room == STAIR;
        assert!(hung || ground.is_some_and(|d| d.abs() < 0.4), "{room} {} {ground:?}", at - AXIS[room]);
        assert!(room == STAGE || off(at) > 0.8, "{room} {} 길에서 {}", at - AXIS[room], off(at));
    }
    for room in 0..STAGE {
        for line in roads(room) {
            for at in &line[0] {
                let near = lamps(room).iter().chain(&shrines).map(|l| l.distance(*at)).fold(f32::MAX, f32::min);
                assert!(near < 9.0, "{room} {} 가장 가까운 등 {near}", *at - AXIS[room]);
            }
        }
    }
}

/// 방의 번호, 방의 두 끝, 지도의 깊이가 맞고 이정표가 제 방에 있다. 문은 두 방을 잇는다.
#[test]
fn rooms_are_counted() {
    let l = Level::of(Place::Steeple);
    let floor = l.floor.as_ref().unwrap();
    let rooms: Vec<usize> = floor.camps.iter().map(|c| floor.room(*c + Vec3::new(1.4, 0.0, 1.0))).collect();
    assert_eq!(rooms, [0, 0, 1, 1, 1, 2, 2, 3, 4]);
    for n in 0..5 {
        assert_eq!(floor.span(n), SPANS[n]);
    }
    for (n, d) in floor.passages.iter().enumerate() {
        assert_eq!(d.ends.map(|e| floor.room(e.0)), [n, n + 1]);
    }
}

/// 길의 어디서 어느 쪽으로 두 번 뛰고 대시해도 내려서고, 거기서 제 길을 찾아 다음 방까지 간다. 밥상의 방은 널이 놓이기 전이라 뺀다.
#[test]
fn leaping_off_the_road_strands_nobody() {
    let mut most = [0f32; 5];
    for (room, camp) in [HUSH, WIND, STAIR].map(|n| (n, FIRST[n])) {
        for (i, line) in roads(room).iter().map(|l| &l[0]).enumerate() {
            let far = |p: Vec3| { let (n, at) = nearest(line, p); line[..=n].windows(2).map(|s| s[0].distance(s[1])).sum::<f32>() + line[n].distance(at) };
            for (from, k) in line.iter().step_by(47).flat_map(|p| (0..8).map(move |k| (*p, k))) {
                let mut w = wake(&[i], camp, 0.0);
                let way = Quat::from_rotation_y(k as f32 * std::f32::consts::FRAC_PI_4) * Vec3::X;
                w.players[i].as_mut().unwrap().seat(from + Vec3::Y * 0.6, way);
                w.cut_cameras();
                for t in 0..80u32 {
                    let p = w.players[i].as_ref().unwrap();
                    let mut input = Bot::new(&w, i, p).walk(p.pos + way * 8.0);
                    (input.jump, input.dash) = ((4..16).contains(&t) || (26..38).contains(&t), t == 48);
                    w.step([input; 2]);
                }
                run(&mut w, 300, |_, _| Input::IDLE, |w| w.players[i].as_ref().unwrap().ground.is_some());
                if w.room() == Some(room) {
                    most[room] = most[room].max(far(w.players[i].as_ref().unwrap().pos - Vec3::Y * RADIUS) - far(from));
                    let landed = places(&w);
                    assert!(run(&mut w, 60 * 60, |w, i| w.bot(i), |w| w.room() == Some(room + 1)), "{room} {i} {from} {k} {landed:?} -> {:?}", places(&w));
                }
            }
        }
    }
    println!("가장 멀리 건너뛴 거리 {most:?}");
}
