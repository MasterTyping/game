//! 모든 방에 도는 시험과, 방 하나만 도는 틀. 방의 장치를 재는 시험은 저마다의 파일에 있다.

use super::*;
use glam::Vec2;
use crate::rpg::Skill;

pub(crate) const ALL: [&[usize]; 3] = [&[0], &[1], &[0, 1]];
const CAMPS: usize = 14;

/// 이정표 `camp` 옆에서 옆으로 `off`만큼 비켜 시작한다. 거기까지 오는 동안 본 방과 배운 것을 갖고 있다.
pub(crate) fn wake(players: &[usize], camp: usize, off: f32) -> World {
    let mut w = World::new(Level::of(Place::Belfry));
    w.story = false;
    let floor = w.level.floor_mut();
    let room = floor.room(floor.camps[camp]);
    floor.camp = Some(camp);
    let seen = if camp >= RETURN { DIAL } else { room + usize::from(camp > 0) };
    floor.visited[..seen].fill(true);
    if camp > 0 {
        w.party.learn(Skill::Hook);
    }
    players.iter().for_each(|&i| w.join(i));
    w.step([Input::IDLE; 2]);
    for &i in players {
        let p = w.players[i].as_ref().unwrap().pos;
        let dir = ahead(w.level.floor.as_ref().unwrap(), p);
        let at = p + dir.cross(Vec3::Y) * off;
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
    let mut w = wake(players, [0, 2, 3, 5, 7, 13][room], 0.0);
    let from = w.tick;
    assert!(run(&mut w, if room == DIAL { dial::FIGHT } else { 60 * 120 }, |w, i| w.bot(i), |w| w.room() != Some(room) || w.finished.is_some()), "{room} {players:?} {:?}", places(&w));
    assert!(room == DIAL || w.falls == 0, "{room} {players:?}");
    w.tick - from
}

/// 봇으로 층을 끝낸다. 무대까지 4분, 거기서부터는 싸움의 몫이다.
fn finish(w: &mut World) -> bool {
    let over = |w: &World| w.finished.is_some();
    run(w, 60 * 240, |w, i| w.bot(i), |w| over(w) || w.room() == Some(DIAL)) && run(w, dial::FIGHT, |w, i| w.bot(i), over)
}

fn places(w: &World) -> Vec<(Option<usize>, [f32; 2], f32)> {
    let room = w.room().unwrap_or(0);
    w.players.iter().flatten().map(|p| (w.room(), polar(room, p.pos), p.pos.y)).collect()
}

/// 눈에서 가슴까지 가리는 것. 무대의 도는 기둥은 앞을 지나는 동안 비쳐 보이게 그리므로 세지 않는다.
fn hides(w: &World, i: usize) -> Option<Vec3> {
    let chest = w.players[i].as_ref()?.pos + Vec3::Y * 0.3;
    let eye = w.cameras[i].eye();
    let post = |n: usize| w.level.floor.as_ref().unwrap().stage.pieces.iter().any(|p| p.post.is_some() && p.blocks.iter().any(|b| b.0 == n));
    w.level.blocks.iter().enumerate().filter(|(n, _)| !post(*n)).map(|(_, b)| b).filter(|b| b.solid() && !matches!(b.look, Look::Unseen | Look::Barrier)).find(|b| b.ray(eye, chest - eye).is_some_and(|(t, _)| t < 1.0) || b.push_out(eye, 0.05).is_some()).map(|b| b.center)
}

/// 혼자서도(누구로든) 둘이서도, 처음부터 무대까지 구역 4 → 0 → 5를 지나 떨어지지 않고 간다. 무대의 싸움은 제 시험이 잰다.
#[test]
fn every_party_gets_through() {
    for players in ALL {
        let mut w = wake(players, 0, 0.0);
        let mut rooms = vec![0];
        let mut faced = [0; 2];
        let (mut there, mut falls) = (0, 0);
        while w.finished.is_none() {
            w.step([w.bot(0), w.bot(1)]);
            // 갈림에서 급히 꺾어도 화면이 가는 쪽을 등지지 않는다. 싸움이 시작된 뒤에는 길이 아니라 보스를 본다.
            for &i in players.iter().filter(|_| w.level.floor.as_ref().unwrap().boss.as_ref().is_none_or(|b| !b.awake)) {
                let p = w.players[i].as_ref().unwrap().pos;
                let back = w.cameras[i].dir.dot(ahead(w.level.floor.as_ref().unwrap(), p)) < -0.3;
                faced[i] = if back { faced[i] + 1 } else { 0 };
                assert!(faced[i] < 30, "{players:?} {i} {:?}", places(&w));
            }
            if w.room().is_some_and(|r| rooms.last() != Some(&r)) {
                rooms.push(w.room().unwrap());
                (there, falls) = (w.time(), w.falls);
            }
            let left = if w.room() == Some(DIAL) { there + dial::FIGHT } else { 60 * 240 };
            assert!(w.time() < left, "{players:?} {rooms:?} {:?}", places(&w));
        }
        println!("{players:?} {}초, 떨어짐 {falls}", w.time() / 60);
        assert_eq!(rooms, [PORCH, SCALE, DRUM, LODGE, PEAL, PORCH, DIAL], "{players:?}");
        assert_eq!(falls, 0, "{players:?}");
        assert!(w.party.cleared.contains(&Place::Belfry));
    }
}

#[test]
fn every_room_runs_alone() {
    for room in 0..6 {
        for players in ALL {
            println!("{room} {players:?} {}틱", run_room(room, players));
        }
    }
}

/// 어느 이정표에서 다시 서도 층의 끝까지 간다. 저장하고 이어도 같은 데서 선다.
#[test]
fn every_camp_leads_on() {
    std::thread::scope(|all| (0..CAMPS).step_by(5).for_each(|first| drop(all.spawn(move || {
        for camp in first..(first + 5).min(CAMPS) {
            let mut w = wake(&[0], camp, 0.0);
            assert_eq!(w.level.floor_mut().camp, Some(camp));
            w.party.cleared.push(Place::Roof);
            let mut again = World::new(Level::of(Place::Roof));
            assert!(again.restore(&w.save()), "{camp}");
            again.story = false;
            again.join(0);
            let at = |w: &World| w.players[0].as_ref().unwrap().pos;
            assert!(at(&w).distance(at(&again)) < 1.5, "{camp} {} {}", at(&w), at(&again));
            assert!(finish(&mut again), "{camp} {:?}", places(&again));
        }
    }))));
}

/// 앞만 누르고 끊긴 데에서 뛰고 고리에 걸기만 해도, 옆으로 비켜 서 있었어도 다음 장치 앞이나 다음 방까지 떨어지지 않고 간다. 장치 앞에서는 계속 앞을 눌러도 그 자리에 서 있다. 그동안 화면은 부드럽게 돌고 몸은 가리지 않는다.
#[test]
fn forward_alone_reaches_the_next_machine() {
    std::thread::scope(|all| (0..CAMPS).step_by(5).for_each(|first| drop(all.spawn(move || {
        for (camp, off, calm) in (first..(first + 5).min(CAMPS)).flat_map(|c| [(c, 0.0, false), (c, -1.5, false), (c, 1.5, false), (c, 0.0, true)]) {
            let mut w = wake(&[0], camp, off);
            w.calm = calm;
            w.reveal = None;
            let home = w.room();
            let what = format!("이정표 {camp} {off} {calm}");
            let (mut all, mut hidden, mut run) = (0, 0, 0);
            let (mut turned, mut moved) = ((0f32, vec![]), (0f32, vec![]));
            let mut waited = 0;
            while w.room() == home && w.finished.is_none() && waited < 60 {
                waited = if waits(&w, 0) { waited + 1 } else { 0 };
                w.step([forward(&w, 0), Input::IDLE]);
                let p = w.players[0].as_ref().unwrap();
                assert!(p.active() && w.time() < 60 * 60, "{what} {:?}", places(&w));
                if w.paused() || w.fade.is_some() {
                    continue;
                }
                let (new, old) = (w.cameras[0].pose(), w.prev_cameras[0].pose());
                let (t, m) = ((new.target - new.eye).angle_between(old.target - old.eye), new.eye.distance(old.eye));
                if t > turned.0 { turned = (t, places(&w)) }
                if m > moved.0 { moved = (m, places(&w)) }
                all += 1;
                if let Some(at) = hides(&w, 0) {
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

/// 방을 나가던 쪽과 들어선 쪽이 반대여도 화면이 새 방의 앞을 본다. 첫 이정표에서 무대까지 앞만 누르고, 장치 앞에서만 봇이 푼다.
#[test]
fn forward_alone_walks_the_whole_floor() {
    let mut w = wake(&[0], 0, 0.0);
    assert!(run(&mut w, 60 * 120, |w, i| if i > 0 { Input::IDLE } else if waits(w, i) { w.bot(i) } else { forward(w, i) }, |w| w.room() == Some(DIAL)), "{:?}", places(&w));
    assert_eq!(w.falls, 0);
}

/// 문을 지나 새 방에 들어서거나 이정표에서 다시 선 사람이 바닥만 내려다보지 않는다. 발은 화면의 아래 띠에 잘리지 않는다.
#[test]
fn arrivals_look_ahead() {
    for players in ALL {
        let look = |w: &World, what: &str| for &i in players {
            let (pose, p) = (w.cameras[i].pose(), w.players[i].as_ref().unwrap());
            let down = |v: Vec3| (-v.y).atan2(v.with_y(0.0).length());
            let (sight, feet) = (down(pose.target - pose.eye), down(p.pos - Vec3::Y * RADIUS - pose.eye));
            let low = (feet - sight).tan() / (pose.lens / 2.0).to_radians().tan();
            assert!(sight < 0.5 && low < 0.75, "{players:?} {i} {what} 숙임 {sight:.2} 발 {low:.2} {:?}", places(w));
        };
        for camp in 0..CAMPS {
            let mut w = wake(players, camp, 0.0);
            w.reveal = None;
            w.cut_cameras();
            look(&w, &format!("이정표 {camp}"));
        }
        let mut w = wake(players, 0, 0.0);
        let (mut room, mut since) = (w.room(), 60);
        while w.finished.is_none() {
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
    for camp in [1, 2, 3, 6, 8, 12] {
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

/// 아무것이나 눌러 대도 바닥 밑이나 벽 밖에 갇히지 않고, 그다음에 제대로 가면 끝까지 간다.
#[test]
fn keys_mashed() {
    for camp in 0..CAMPS {
        let mut w = wake(&[0, 1], camp, 0.0);
        let mut seed = camp as u32 * 7919 + 1;
        let mut next = move || { seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); seed >> 16 };
        let mut now = [Input::IDLE; 2];
        for t in 0..1200 {
            if t % 14 == 0 {
                now = [0, 1].map(|_| { let n = next(); Input { stick: Vec2::from_angle(n as f32), jump: n & 1 > 0, special: n & 2 > 0, dash: n & 4 > 0, roll: n & 8 > 0, ..Input::IDLE } });
            }
            w.step(now);
            assert!(w.players.iter().flatten().all(|p| p.pos.is_finite() && p.pos.y > -12.0), "{camp} {t} {:?}", places(&w));
        }
        assert!(finish(&mut w), "{camp} {:?}", places(&w));
    }
}

/// 길의 어디에서나 바닥이 발밑에 있고, 몸이 지날 만큼 비어 있다. 뛰어 건너는 데만 비었다.
#[test]
fn walking_surfaces() {
    let w = wake(&[0], 0, 0.0);
    let roads = [&*porch::LINES, &*porch::BACK, &*scale::LINES, &*drum::LINES, &*lodge::LINES, &*peal::LINES, &*dial::LINES];
    let floor = w.level.floor.as_ref().unwrap();
    let mut holes = vec![];
    for (n, line) in roads.into_iter().flatten().enumerate() {
        let (mut far, mut gap) = (0.0, 0.0);
        for pair in line[0].windows(2) {
            let parts = (pair[0].distance(pair[1]) / 0.3).ceil() as usize;
            for k in 0..parts {
                let at = pair[0].lerp(pair[1], k as f32 / parts as f32);
                far += pair[0].distance(pair[1]) / parts as f32;
                // 저울 방의 접시는 사람을 싣고 오르고 현관의 접히는 계단은 하나씩만 서므로 제 시험이 잰다.
                if scale::lifts(at) || porch::folds(at) {
                    gap = 0.0;
                    continue;
                }
                match w.level.ground_below(at + Vec3::Y * 0.6).map(|g| g.dist - 0.6) {
                    Some(d) if d.abs() < 0.35 => gap = 0.0,
                    // 종탑의 허공은 움직이는 종이 잇는다. 그 차례는 `peal`의 시험이 잰다.
                    _ if floor.room(at) == PEAL && polar(PEAL, at)[0] < 9.6 && at.y > 27.9 && at.y < CROWN => gap = 0.0,
                    // 윗문의 턱에서는 둘을 내려선다.
                    _ if polar(PORCH, at)[0] > 18.8 && between(polar(PORCH, at)[1], UPPER[0]) < 8.0 => {}
                    _ => gap += pair[0].distance(pair[1]) / parts as f32,
                }
                if gap > 6.0 && !(at.x < SPANS[0][1] && at.x < AXIS[0].x - WALL) {
                    holes.push((n, far, at));
                }
                let hit = w.level.blocks.iter().find(|b| b.solid() && b.push_out(at + Vec3::Y * 1.0, 0.45).is_some_and(|(n, _)| n.y.abs() < 0.9) && b.look == Look::Stage);
                assert!(hit.is_none() || polar(floor.room(at), at)[0] > 18.4, "{n} {far:.1} {at} {hit:?}");
            }
        }
    }
    assert!(holes.is_empty(), "{holes:?}");
}

/// 두 나선은 길이가 같다.
#[test]
fn both_lanes_are_equal() {
    let long = |line: &[Vec3]| line.windows(2).map(|p| p[0].distance(p[1])).sum::<f32>();
    for lines in [&porch::LINES, &scale::LINES, &lodge::LINES] {
        assert!((long(&lines[0][0]) - long(&lines[1][0])).abs() < 1.0, "{} {}", long(&lines[0][0]), long(&lines[1][0]));
    }
}

/// 아래층의 바닥에서 위층의 바닥으로 뛰어오르지 못한다. 층의 높이는 두 번 뛴 높이보다 높다.
#[test]
fn no_storey_can_be_jumped() {
    let mut w = wake(&[0], 5, 0.0);
    let from = spot(LODGE, 14.6, 165.0, lodge::FLOOR + RADIUS);
    w.players[0].as_mut().unwrap().seat(from, Vec3::X);
    let mut top = f32::MIN;
    for t in 0..120 {
        let p = w.players[0].as_ref().unwrap();
        let jump = t == 1 || t > 10 && p.vel.y < 0.5 && !p.held.jump;
        w.step([Input { jump, ..Input::IDLE }, Input::IDLE]);
        top = top.max(w.players[0].as_ref().unwrap().pos.y - from.y);
    }
    assert!(top < STOREY - 0.6, "{top}");
}

/// 등과 이정표의 등은 길에서 비켜 단단한 바닥에 서 있다.
#[test]
fn lamps_stand_beside_the_road() {
    let w = wake(&[0], 0, 0.0);
    let floor = w.level.floor.as_ref().unwrap();
    let shrines = (0..CAMPS).map(|n| shrine(n, floor.camps[n]));
    assert_eq!(floor.camps.len(), CAMPS);
    for at in shrines.chain((0..6).flat_map(|n| lamps(n).iter().copied())) {
        let ground = w.level.ground_below(at + Vec3::Y * 0.5).map(|g| g.dist - 0.5);
        assert!(ground.is_some_and(|d| d.abs() < 0.3), "{at} {ground:?}");
    }
}

/// 짝이 가만히 있어도 문 앞에 선 사람이 잠깐 뒤에 함께 데리고 넘어간다.
#[test]
fn an_idle_partner_holds_no_door() {
    for (camp, passage, idle) in [(0, PORCH), (2, SCALE), (3, DRUM), (5, LODGE), (7, LOOP), (RETURN, LAST)].into_iter().flat_map(|(c, p)| [(c, p, 0), (c, p, 1)]) {
        let mut w = wake(&[0, 1], camp, 0.0);
        // 첫 문은 둘이 함께 태엽을 놓아야, 셋째 문은 함께 나무를 두드려야 풀리고, 넷째 방의 우리는 서로 들어 주어야 든다.
        let solved = |w: &World| match passage {
            PORCH => w.level.group_on(porch::PAWL, w.tick),
            DRUM => w.level.floor.as_ref().unwrap().belfry.drum.split > 0,
            LODGE => w.players[1 - idle].as_ref().is_some_and(|p| lodge::caged(p.pos)),
            _ => true,
        };
        assert!(crate::glass::tests::leaves_without(&mut w, passage, idle, solved), "{camp} {idle} {:?}", places(&w));
    }
}

/// 짝이 쉬는 모양. 처음부터나 가다가 멎거나, 쉬면서 가끔 스치듯 누르거나, 놀다 쉬기를 되풀이하거나, 한참 쉬다 돌아온다.
pub(crate) const DOZES: usize = 11;
pub(crate) fn doze(w: &World, i: usize, kind: usize) -> Input {
    let t = w.time();
    let tap = |every: u32| Input { jump: t % every < 3, ..Input::IDLE };
    match kind {
        0..5 if t <= [0, 200, 420, 700, 1000][kind] => w.bot(i),
        5 => tap(200),
        6 => tap(430),
        7 if t % 650 < 400 => w.bot(i),
        8 if t % 400 < 45 => w.bot(i),
        9 if !(700..1300).contains(&t) => w.bot(i),
        10 if !(200..1100).contains(&t) => w.bot(i),
        _ => Input::IDLE,
    }
}

/// 어느 이정표에서든 짝이 어떻게 쉬어도 층의 끝 방까지 간다. 한 방에 오래 머물지 않는다.
#[test]
fn an_idle_partner_stops_no_room() {
    std::thread::scope(|all| (0..3).for_each(|part| drop(all.spawn(move || {
        for (n, (camp, idle, kind)) in (0..CAMPS).flat_map(|c| [0, 1].into_iter().flat_map(move |i| (0..DOZES).map(move |k| (c, i, k)))).enumerate() {
            if n % 3 != part {
                continue;
            }
            let mut w = wake(&[0, 1], camp, 0.0);
            let out = |w: &World| w.room() == Some(DIAL) || w.finished.is_some();
            let (mut room, mut since) = (w.room(), w.tick);
            while !out(&w) {
                w.step([0, 1].map(|i| if i == idle { doze(&w, i, kind) } else { w.bot(i) }));
                if w.room() != room {
                    (room, since) = (w.room(), w.tick);
                }
                assert!(w.tick - since < 60 * 90, "{camp} {idle} {kind} {room:?} {:?}", places(&w));
            }
        }
    }))));
}
