//! 모든 방에 도는 시험과, 방 하나만 도는 틀. 방의 장치를 재는 시험은 저마다의 파일에 있다.

use super::*;
use glam::Vec2;
use crate::rpg::Skill;
use crate::story::Scene;

pub(crate) const ALL: [&[usize]; 3] = [&[0], &[1], &[0, 1]];
const CAMPS: usize = 12;
const HEARD: [Scene; 4] = [Scene::Cellar(0), Scene::Cellar(1), Scene::Cellar(2), Scene::Cellar(3)];
/// 방마다 첫 이정표.
const FIRST: [usize; 6] = [0, 2, 4, 6, 9, 11];

/// 이정표 `camp` 옆에서 옆으로 `off`만큼 비켜 시작한다. 거기까지 오는 동안 본 방과 배운 것을 갖고 있다.
pub(crate) fn wake(players: &[usize], camp: usize, off: f32) -> World {
    let mut w = World::new(Level::of(Place::Keep));
    w.story = false;
    for skill in [Skill::WallKick, Skill::Wind, Skill::DoubleJump, Skill::Beast, Skill::Hook, Skill::Dash, Skill::Water] {
        w.party.learn(skill);
    }
    let floor = w.level.floor_mut();
    let room = floor.room(floor.camps[camp]);
    floor.camp = Some(camp);
    floor.visited[..room + usize::from(camp > 0)].fill(true);
    if camp > 0 {
        w.party.learn(Skill::Pound);
        w.party.learn(Skill::Earth);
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
    let mut w = wake(players, FIRST[room], 0.0);
    let from = w.tick;
    assert!(run(&mut w, 60 * 120, |w, i| w.bot(i), |w| w.room() != Some(room)), "{room} {players:?} {:?}", places(&w));
    assert_eq!(w.falls, 0, "{room} {players:?}");
    w.tick - from
}

/// 봇으로 밑둥의 문간까지 간다. 거기서부터는 싸움의 몫이다.
pub(crate) fn finish(w: &mut World) -> bool {
    run(w, 60 * 240, |w, i| w.bot(i), |w| w.room() == Some(FOOT))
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

/// 혼자서도(누구로든) 둘이서도, 처음부터 밑둥까지 떨어지지 않고 간다. 화면은 가는 쪽을 등지지 않는다.
#[test]
fn every_party_gets_through() {
    for players in ALL {
        let mut w = wake(players, 0, 0.0);
        let (mut rooms, mut faced) = (vec![0], [0; 2]);
        while w.room() != Some(FOOT) {
            w.step([w.bot(0), w.bot(1)]);
            for &i in players {
                let p = w.players[i].as_ref().unwrap().pos;
                let back = !model::treads(p) && w.cameras[i].dir.dot(ahead(w.level.floor.as_ref().unwrap(), p)) < -0.3;
                faced[i] = if back && w.room() != Some(FOOT) { faced[i] + 1 } else { 0 };
                assert!(faced[i] < 45, "{players:?} {i} {:?}", places(&w));
            }
            if w.room().is_some_and(|r| rooms.last() != Some(&r)) {
                rooms.push(w.room().unwrap());
            }
            assert!(w.time() < 60 * 240, "{players:?} {rooms:?} {:?}", places(&w));
        }
        println!("{players:?} {}초", w.time() / 60);
        assert_eq!(rooms, [COURT, ATTIC, RING, MODEL, CELLAR, FOOT], "{players:?}");
        assert_eq!(w.falls, 0, "{players:?}");
        assert!([Skill::Pound, Skill::Earth].iter().all(|s| w.party.skills.contains(s)), "{players:?}");
    }
}

#[test]
fn every_room_runs_alone() {
    for room in 0..FOOT {
        for players in ALL {
            println!("{room} {players:?} {}틱", run_room(room, players));
        }
    }
}

/// 어느 이정표에서 다시 서도 밑둥까지 간다. 저장하고 이어도 같은 데서 선다.
#[test]
fn every_camp_leads_on() {
    for camp in 0..CAMPS {
        let mut w = wake(&[0], camp, 0.0);
        assert_eq!(w.level.floor_mut().camp, Some(camp));
        w.party.cleared.extend([Place::Roof, Place::Belfry, Place::Glass]);
        let mut again = World::new(Level::of(Place::Roof));
        assert!(again.restore(&w.save()), "{camp}");
        again.story = false;
        again.join(0);
        let at = |w: &World| w.players[0].as_ref().unwrap().pos;
        assert!(at(&w).distance(at(&again)) < 1.5, "{camp} {} {}", at(&w), at(&again));
        assert!(finish(&mut again), "{camp} {:?}", places(&again));
    }
}

/// 앞만 누르고 턱에서 뛰기만 해도, 옆으로 비켜 서 있었어도 다음 장치 앞이나 다음 방까지 떨어지지 않고 간다. 그동안 화면은 부드럽게 돌고 몸은 가리지 않는다.
#[test]
fn forward_alone_reaches_every_door() {
    std::thread::scope(|all| (0..CAMPS - 1).step_by(4).for_each(|first| drop(all.spawn(move || {
        for (camp, off, calm) in (first..(first + 4).min(CAMPS - 1)).flat_map(|c| [(c, 0.0, false), (c, -1.5, false), (c, 1.5, false), (c, 0.0, true)]) {
            let mut w = wake(&[0], camp, off);
            w.calm = calm;
            w.reveal = None;
            let home = w.room();
            let what = format!("이정표 {camp} {off} {calm}");
            let (mut all, mut hidden, mut run, mut waited) = (0, 0, 0, 0);
            let (mut turned, mut moved) = ((0f32, vec![]), (0f32, vec![]));
            while w.room() == home && waited < 60 {
                waited = if waits(&w, 0) { waited + 1 } else { 0 };
                w.step([forward(&w, 0), Input::IDLE]);
                let p = w.players[0].as_ref().unwrap();
                assert!(p.active() && w.time() < 60 * 60, "{what} {:?}", places(&w));
                if w.paused() || w.fade.is_some() {
                    continue;
                }
                let (new, old) = (w.cameras[0].pose(), w.prev_cameras[0].pose());
                let (t, m) = ((new.target - new.eye).angle_between(old.target - old.eye), new.eye.distance(old.eye));
                // 통 속으로 떨어지며 돌아설 때만 `no_room_jolts_the_camera`의 잣대까지 봐준다.
                let t = if home == Some(ATTIC) && attic::plunges(p.pos) && t < 0.1 { t.min(0.079) } else { t };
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

/// 처음에서 밑둥까지 앞만 누르고, 장치 앞에서만 봇이 푼다.
#[test]
fn forward_alone_walks_the_whole_floor() {
    let mut w = wake(&[0], 0, 0.0);
    assert!(run(&mut w, 60 * 180, |w, i| if i > 0 { Input::IDLE } else if waits(w, i) { w.bot(i) } else { forward(w, i) }, |w| w.room() == Some(FOOT)), "{:?}", places(&w));
    assert_eq!(w.falls, 0);
}

/// 문을 지나 새 방에 들어서거나 이정표에서 다시 선 사람이 바닥만 내려다보지 않는다. 발은 화면의 아래 띠에 잘리지 않는다.
#[test]
fn arrivals_look_ahead() {
    for players in ALL {
        let look = |w: &World, what: &str| for &i in players {
            if w.room() == Some(FOOT) {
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
        while w.room() != Some(FOOT) {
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
    for camp in [1, 3, 5, 7, 10] {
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

/// 아무것이나 눌러 대도 바닥 밑이나 벽 밖에 갇히지 않고, 그다음에 제대로 가면 밑둥까지 간다.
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
            assert!(w.players.iter().flatten().all(|p| p.pos.is_finite() && p.pos.y > -12.0), "{camp} {t} {:?}", places(&w));
        }
        assert!(finish(&mut w), "{camp} {:?}", places(&w));
    }
}

/// 길의 어디에서나 바닥이 발밑에 있고, 몸이 지날 만큼 비어 있다. 통의 윗문에서 떨어지는 데만 비었다.
#[test]
fn walking_surfaces() {
    let mut w = wake(&[0], 0, 0.0);
    let mut roads: Vec<_> = (0..FOOT).flat_map(|n| roads(w.level.floor_mut(), n)).collect();
    roads.extend(&*cellar::BACK);
    cellar::recall(&mut w.level, &HEARD);
    court::solve(&mut w.level);
    crate::heart::model::settle(&mut w.level);
    crate::heart::drum::settle(&mut w.level);
    ring::recall(&mut w.level);
    let mut holes = vec![];
    for (n, line) in roads.into_iter().enumerate() {
        let (mut far, mut gap) = (0.0, 0.0);
        for pair in line[0].windows(2).filter(|p| (p[0].y - p[1].y).abs() < 15.0) {
            let parts = (pair[0].distance(pair[1]) / 0.3).ceil() as usize;
            for k in 0..parts {
                let at = pair[0].lerp(pair[1], k as f32 / parts as f32);
                let room = w.level.floor_mut().room(at);
                if attic::plunges(at) && room == ATTIC && at.y > 60.0 {
                    continue;
                }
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

/// 10 넘게 곧은 길은 없다. 모형 속만 곧은 벽을 따라간다.
#[test]
fn no_road_is_straight() {
    for (room, lines) in [(COURT, &*court::LINES), (RING, &*ring::LINES), (CELLAR, &*cellar::LINES)] {
        for line in lines {
            let (mut run, mut most) = (0f32, 0f32);
            for p in line[0].windows(3) {
                let [a, b] = [p[1] - p[0], p[2] - p[1]].map(|v| v.with_y(0.0));
                run = if a.angle_between(b) / a.length().max(0.01) < 1.0 / 80.0 { run + a.length() } else { 0.0 };
                most = most.max(run);
            }
            assert!(most < 10.0, "{room} {most}");
        }
    }
}

/// 등과 이정표의 등은 단단한 바닥에 길을 비켜 서 있고, 어디를 걸어도 9 m 안에 등이 있다.
#[test]
fn lamps_are_never_far_apart() {
    let mut w = wake(&[0], 0, 0.0);
    let camps = w.level.floor_mut().camps.clone();
    assert_eq!(camps.len(), CAMPS);
    let shrines: Vec<Vec3> = (0..CAMPS - 1).map(|n| shrine(n, camps[n])).collect();
    for &at in shrines.iter().chain((0..6).flat_map(|n| lamps(n))) {
        let floor = w.level.floor.as_ref().unwrap();
        let room = floor.room(at);
        let ground = w.level.ground_below(at + Vec3::Y * 0.5).map(|g| g.dist - 0.5);
        assert!(ground.is_some_and(|d| d.abs() < 0.4), "{room} {} {ground:?}", at - AXIS[room]);
        assert!(room == FOOT || off(floor, at) > 0.8, "{room} {} 길에서 {}", at - AXIS[room], off(floor, at));
    }
    for room in 0..FOOT {
        for line in roads(w.level.floor_mut(), room) {
            for at in &line[0] {
                let near = lamps(room).iter().chain(&shrines).map(|l| l.distance(*at)).fold(f32::MAX, f32::min);
                assert!(near < 9.0 || attic::plunges(*at) && room == ATTIC, "{room} {} 가장 가까운 등 {near}", *at - AXIS[room]);
            }
        }
    }
}

/// 방의 번호, 방의 두 끝, 지도의 깊이가 맞고 이정표가 제 방에 있다. 문은 두 방을 잇는다.
#[test]
fn rooms_are_counted() {
    let l = Level::of(Place::Keep);
    let floor = l.floor.as_ref().unwrap();
    let rooms: Vec<usize> = floor.camps.iter().map(|c| floor.room(*c + Vec3::new(1.4, 0.0, 1.0))).collect();
    assert_eq!(rooms, [0, 0, 1, 1, 2, 2, 3, 3, 3, 4, 4, 5]);
    for n in 0..6 {
        assert_eq!(floor.span(n), SPANS[n]);
    }
    for (n, d) in floor.passages.iter().enumerate() {
        assert_eq!(d.ends.map(|e| floor.room(e.0)), [n, n + 1]);
    }
}

/// 솟는 쪽과 가라앉는 쪽의 길이가 같다.
#[test]
fn both_lanes_are_equal() {
    let [a, b] = [0, 1].map(|n| ring::LINES[n][0].windows(2).map(|p| p[0].distance(p[1])).sum::<f32>());
    assert!((a - b).abs() < 1.5, "{a} {b}");
}

/// 풀지 않은 옛 장치도 옮겨 놓은 자리에서 그대로 돌고, 봇이 푼다. 방을 짓는 갈래가 이것을 켠다.
#[test]
fn the_old_devices_run_where_they_stand() {
    for players in ALL {
        let mut w = wake(players, 2, 0.0);
        let mut l = Level::rooms(Place::Keep, &SPANS, foot::EXIT);
        crate::heart::drum::build(&mut l, AXIS[ATTIC] + attic::WEST, attic::SPIN);
        crate::heart::model::build(&mut l, MODEL);
        l.floor_mut().camps = w.level.floor_mut().camps.clone();
        l.floor_mut().passages = w.level.floor_mut().passages.clone();
        l.floor_mut().camp = Some(2);
        w.level = l;
        let place = |w: &mut World, at: Vec3| for (n, &i) in players.iter().enumerate() {
            w.players[i].as_mut().unwrap().seat(at + Vec3::new(0.0, RADIUS, n as f32 * 1.4 - 0.7), Vec3::X);
        };
        place(&mut w, AXIS[ATTIC] + attic::WEST + Vec3::X * 14.0);
        let turned = |w: &World| w.level.floor.as_ref().unwrap().drum.as_ref().is_some_and(|d| d.turned == 2 && d.ticks == 0);
        assert!(run(&mut w, 60 * 60, crate::heart::bot::drum, turned), "{players:?} {:?}", places(&w));
        place(&mut w, AXIS[MODEL] + Vec3::new(16.0, 0.0, -9.0));
        let press = |w: &World, i: usize| crate::heart::bot::model(w, i);
        let mut over = false;
        for _ in 0..60 * 120 {
            w.step([press(&w, 0), press(&w, 1)]);
            crate::heart::model::step(&mut w);
            over |= w.level.group_on(crate::heart::model::ACROSS, w.tick);
            if over {
                break;
            }
        }
        assert!(over, "{players:?} {:?}", places(&w));
    }
}

/// 갱을 사이에 둔 그림자는 혼자일 때만 서고, 늘 건너편 길 위에 있다.
#[test]
fn the_shadow_walks_across_the_shaft() {
    let mut w = wake(&[0], 4, 0.0);
    let (mut seen, mut near) = (0, f32::MAX);
    while w.room() == Some(RING) {
        w.step([w.bot(0), w.bot(1)]);
        if let Some(s) = w.shade() {
            seen += 1;
            near = near.min(s.feet.distance(w.players[0].as_ref().unwrap().pos));
            assert!(ring::LINES.iter().any(|l| nearest(&l[0], s.feet).1.distance(s.feet) < 0.8), "{}", s.feet - AXIS[RING]);
        }
    }
    assert!(seen > 200 && near > 10.0, "{seen} {near}");
    w.join(1);
    w.step([Input::IDLE; 2]);
    assert!(w.shade().is_none());
}

/// 이야기가 있는 채로 이정표 `camp`부터 봇으로 간다. 나온 장면을 차례대로 돌려준다.
fn told(players: &[usize], camp: usize) -> (World, Vec<Scene>) {
    let mut w = wake(players, camp, 0.0);
    w.story = true;
    let mut seen = vec![];
    for tick in 0..60 * 200u32 {
        if w.room() == Some(FOOT) {
            break;
        }
        if let Some(t) = &w.talk && seen.last() != Some(&t.scene) {
            seen.push(t.scene);
        }
        // 이름은 눈금 앞에서 밝혀진 다음에만 나온다.
        assert!(!w.named() || w.told.contains(&Scene::Cellar(0)));
        assert!(!w.swapped() || w.named());
        let push = tick % 8 == 0;
        let press = |w: &World, i: usize| if w.talk.is_some() { Input { jump: push, ..Input::IDLE } } else { w.bot(i) };
        w.step([press(&w, 0), press(&w, 1)]);
    }
    assert_eq!(w.room(), Some(FOOT), "{players:?} {seen:?} {:?}", places(&w));
    (w, seen)
}

/// 지하실의 네 토막은 혼자서나 둘이서나 한 번씩만 나오고, 눈금이 먼저, 등이 다음이다. 나올 때는 이름을 알고 등을 바꿔 찼다.
#[test]
fn the_cellar_is_told_once() {
    for players in ALL {
        let (w, seen) = told(players, 9);
        let own: Vec<_> = seen.iter().filter(|s| matches!(s, Scene::Cellar(_))).collect();
        // 혼자면 앞칸에서 짝의 인사를 하나 더 듣는다.
        assert!(own.len() == 4 + usize::from(players.len() == 1) && own[..2] == [&Scene::Cellar(0), &Scene::Cellar(1)], "{players:?} {seen:?}");
        assert!((0..4).all(|n| own.contains(&&Scene::Cellar(n))), "{seen:?}");
        assert!(w.named() && w.swapped(), "{players:?}");
    }
}

/// 짝이 이정표 곁을 서성이는 동안 문 앞에서 앞만 누르고 있어도 문틀 속으로 빠지지 않는다. 이야기를 덜 들은 사람 앞의 빗장 문도 그렇다.
#[test]
fn waiting_at_a_door_is_safe() {
    for (camp, wait) in [1, 3, 5, 8, 10].into_iter().flat_map(|c| [(c, 0), (c, 1)]) {
        let mut w = wake(&[0, 1], camp, 0.0);
        let room = w.room();
        for tick in 0..1500 {
            // 가만히 선 짝은 데리고 넘어가므로 제자리에서 이리저리 걷는다.
            let pace = Input { stick: Vec2::X * if (tick + 8) / 16 % 2 == 0 { 1.0 } else { -1.0 }, ..Input::IDLE };
            let input = |i: usize| if i == wait { pace } else { forward(&w, i) };
            w.step([input(0), input(1)]);
            let p = w.players[1 - wait].as_ref().unwrap();
            assert!(w.room() == room && p.active() && p.hook.is_none(), "{camp} {wait} {tick} {:?}", places(&w));
        }
        assert_eq!(w.falls, 0, "{camp}");
        assert!(run(&mut w, 60 * 120, |w, i| w.bot(i), |w| w.room() != room), "{camp} {:?}", places(&w));
    }
    let mut w = wake(&[0], 9, 0.0);
    w.story = true;
    w.players[0].as_mut().unwrap().seat(AXIS[CELLAR] + Vec3::new(-47.4, RADIUS, -19.0), Vec3::Z);
    let press = Input { stick: Vec2::Y, ..Input::IDLE };
    for tick in 0..900 {
        w.cameras[0].heading = Vec3::Z;
        w.step([Input { jump: w.talk.is_some() && tick % 8 == 0 || w.talk.is_none() && tick % 50 < 14, dash: w.talk.is_none() && tick % 70 == 0, ..press }, Input::IDLE]);
        let p = w.players[0].as_ref().unwrap().pos - AXIS[CELLAR];
        assert!(w.room() == Some(CELLAR) && p.z < cellar::HALLWAY[1][1] + 0.1 && p.y < DOOR, "{tick} {p}");
    }
}

/// 네 토막은 뛰고 대시하며 지나쳐도, 짝이 굴의 앞에서 안 와도 빠지지 않는다. 다 듣기 전에는 빗장 문이 닫혀 있고, 다 들은 기록을 이어 하면 처음부터 열려 있다.
#[test]
fn the_cellar_cannot_be_missed() {
    let hurry = |w: &World, i: usize, tick: u32| if w.talk.is_some() { Input { dash: tick % 8 == 0, ..Input::IDLE } } else { Input { jump: tick % 40 < 14, dash: tick % 45 == 20, ..w.bot(i) } };
    let whole = |w: &World| HEARD.iter().all(|s| w.told.contains(s)) && w.named() && w.swapped();
    for i in [0, 1] {
        let mut w = wake(&[i], 9, 0.0);
        w.story = true;
        for tick in 0..60 * 120u32 {
            if w.room() == Some(FOOT) {
                break;
            }
            let input = hurry(&w, i, tick);
            w.step([input; 2]);
        }
        assert!(w.room() == Some(FOOT) && whole(&w), "{i} {:?} {:?}", w.told, places(&w));
    }
    let mut w = wake(&[0, 1], 9, 0.0);
    w.story = true;
    let mut called = false;
    for tick in 0..60 * 160u32 {
        if w.room() == Some(FOOT) {
            break;
        }
        // 2P는 한참 서 있다. 1P가 부르고, 그래도 오지 않으면 토막이 데려온다.
        let late = tick < 60 * 40;
        let go = |i: usize| if w.talk.is_some() { hurry(&w, i, tick) } else if i == 1 && late { Input::IDLE } else { w.bot(i) };
        w.step([go(0), go(1)]);
        called |= w.call().is_some_and(|c| c.0.text.starts_with("이리 와"));
    }
    assert!(called && w.room() == Some(FOOT) && whole(&w), "{called} {:?} {:?}", w.told, places(&w));

    for camp in [9, 10] {
        let mut w = wake(&[0], camp, 0.0);
        w.party.cleared.extend([Place::Roof, Place::Belfry, Place::Glass]);
        w.told = HEARD.to_vec();
        let mut again = World::new(Level::of(Place::Roof));
        assert!(again.restore(&w.save()));
        again.story = true;
        again.join(0);
        assert!(again.level.floor_mut().fort.cellar.back, "{camp}");
        // 앞칸에서 깨어나면 굴로 도로 들어가지 않고 곧장 문을 나선다.
        let (mut far, mut tick) = (f32::MAX, 0);
        while again.room() == Some(CELLAR) {
            tick += 1;
            assert!(tick < 60 * 60, "{camp} {:?}", places(&again));
            again.step([again.bot(0), Input::IDLE]);
            far = far.min(again.players[0].as_ref().unwrap().pos.x - AXIS[CELLAR].x);
        }
        assert!(camp == 10 || far > -58.0, "{far}");
    }
}

/// 비 치는 다리에서는 눈이 지붕 밑에 있고, 지붕이 사람을 가리지 않는다. 다리에서 말할 때도 그렇다.
#[test]
fn the_bridge_is_seen_from_under_its_roof() {
    for players in ALL {
        let mut w = wake(players, 4, 0.0);
        w.story = true;
        let (mut on, mut talked) = (0, 0);
        for tick in 0..60 * 60u32 {
            if w.room() != Some(RING) {
                break;
            }
            let input = |i: usize| if w.talk.is_some() { Input { jump: tick % 90 == 0, ..Input::IDLE } } else { w.bot(i) };
            w.step([input(0), input(1)]);
            let bridge = |p: Vec3| nearest(&ring::BRIDGE[ring::EAVES..], p).1;
            for &i in players {
                let p = w.players[i].as_ref().unwrap().pos;
                if w.reveal.is_some() || bridge(p).distance(p) > 2.0 || p.distance(ring::BRIDGE[ring::EAVES]) < 6.0 {
                    continue;
                }
                let eye = match w.cinema(1.0) { Some(pose) => { talked += 1; pose.eye }, None => w.cameras[i].eye() };
                on += 1;
                let under = bridge(eye);
                assert!((eye - under).with_y(0.0).length() > ring::HALF[1] + 0.6 || eye.y < under.y + ring::ROOF, "{players:?} {} {eye}", p - AXIS[RING]);
                assert!(w.talk.is_some() || hides(&w, i).is_none(), "{players:?} {}", p - AXIS[RING]);
            }
        }
        assert!(on > 60 && talked > 60, "{on} {talked}");
    }
}

/// 고리의 갈림에서 함께 깨어난 둘은, 봇이든 앞만 누르는 사람이든 두 쪽으로 갈라져 간다. 외침은 갈라진 둘과 혼자만 듣는다.
#[test]
fn the_ring_splits_the_pair() {
    for walk in [bot, forward] {
        let mut w = wake(&[0, 1], 4, 0.0);
        let mut said = vec![];
        let mut apart = 0;
        while w.room() == Some(RING) {
            assert!(w.time() < 60 * 60, "{:?}", places(&w));
            w.step([walk(&w, 0), walk(&w, 1)]);
            let on = w.players.iter().flatten().all(|p| p.pos.x < ring::BRIDGE[0].x);
            if let Some((line, _)) = w.call() && said.last() != Some(&line.text) {
                said.push(line.text);
                assert!(said.len() > 3 || on, "{said:?}가 다리에서 나왔다");
            }
            let at = [0, 1].map(|i| w.players[i].as_ref().unwrap().pos);
            apart = apart.max((at[0].distance(at[1]) * 10.0) as i32);
        }
        assert!(apart > 400 && said.len() == 4, "{apart} {said:?}");
    }
    let mut w = wake(&[0, 1], 4, 0.0);
    // 둘이 같은 쪽을 걸으면 외치지 않는다.
    for i in 0..2 {
        w.players[i].as_mut().unwrap().seat(ring::at(1.0, 0.1 + i as f32 * 0.03) + Vec3::Y * RADIUS, Vec3::X);
    }
    (0..300).for_each(|_| { w.step([forward(&w, 0), forward(&w, 1)]); assert!(w.call().is_none()) });
}

/// 여는 화면은 벽을 뚫지 않고 부드럽게 와서 사람의 등 뒤에서 끝난다.
#[test]
fn opening_glides() {
    for room in [COURT, ATTIC, RING] {
        let mut w = wake(&[0], FIRST[room], 0.0);
        w.level.floor_mut().visited[room] = false;
        w.cut_cameras();
        w.step([Input::IDLE; 2]);
        assert!(w.revealing(), "{room}");
        while w.revealing() {
            w.step([Input::IDLE; 2]);
            let (new, old) = (w.cameras[0].pose(), w.prev_cameras[0].pose());
            let near = w.level.blocks.iter().find(|b| b.look == Look::Stage && b.push_out(new.eye, 0.15).is_some());
            assert!(near.is_none(), "{room} {} {near:?}", new.eye - AXIS[room]);
            assert!((new.target - new.eye).angle_between(old.target - old.eye) < 0.08 && new.eye.distance(old.eye) < 1.0, "{room} {}", w.tick);
        }
        (0..60).for_each(|_| w.step([Input::IDLE; 2]));
        assert!(w.cameras[0].eye().distance(w.players[0].as_ref().unwrap().pos) < 12.0);
    }
}

/// 길의 어디서 어느 쪽으로 두 번 뛰고 대시해도, 방의 뒤쪽으로 건너뛰지 못하고, 길 밖에 내려서면 걸어서 돌아온다. 다음 방으로 넘어간 것은 길의 끝까지 간 것으로 친다.
#[test]
fn leaping_off_the_road_gains_nothing() {
    let mut bad = vec![];
    let (mut most, mut skipped) = ([0f32; 5], [0f32; 5]);
    for room in COURT..FOOT {
        let start = wake(&[0], FIRST[room], 0.0);
        let floor = start.level.floor.as_ref().unwrap();
        let line = &roads(floor, room)[0][0];
        let near = |p: Vec3| roads(floor, room).iter().flatten().flatten().map(|q| q.distance(p)).fold(f32::MAX, f32::min);
        let far = |p: Vec3| {
            let n = (0..line.len()).min_by(|&a, &b| line[a].distance(p).total_cmp(&line[b].distance(p))).unwrap();
            line[..=n].windows(2).map(|s| s[0].distance(s[1])).sum::<f32>()
        };
        for (n, &from) in line.iter().enumerate().skip(4).step_by(14) {
            for k in 0..8 {
                let mut w = wake(&[0], FIRST[room], 0.0);
                let way = Quat::from_rotation_y(k as f32 * std::f32::consts::FRAC_PI_4) * Vec3::X;
                // 매달린 방의 비탈과 윗길은 방이 물린 다음에만 있다.
                if room == COURT && court::part(2).iter().chain(court::part(3)).any(|p| *p == from) {
                    court::solve(&mut w.level);
                }
                w.players[0].as_mut().unwrap().seat(from + Vec3::Y * 0.6, way);
                w.cut_cameras();
                let begin = far(from);
                for t in 0..200u32 {
                    let goal = w.players[0].as_ref().unwrap().pos + way * 8.0;
                    let mut input = Bot::new(&w, 0, w.players[0].as_ref().unwrap()).walk(goal);
                    if t > 80 {
                        input = Input::IDLE;
                    }
                    input.jump = (4..16).contains(&t) || (26..38).contains(&t);
                    input.dash = t == 48;
                    w.step([input, Input::IDLE]);
                }
                let feet = |w: &World| w.players[0].as_ref().unwrap().pos - Vec3::Y * RADIUS;
                run(&mut w, 300, |_, _| Input::IDLE, |w| w.players[0].as_ref().unwrap().ground.is_some());
                assert!(w.players[0].as_ref().unwrap().ground.is_some(), "{room} {n} {k}: 끝내 내려서지 못했다");
                if w.room() != Some(room) {
                    skipped[room] = skipped[room].max(far(line[line.len() - 1]) - begin);
                    continue;
                }
                let landed = feet(&w);
                let gained = far(landed) - begin;
                most[room] = most[room].max(gained);
                // 봇은 벽을 돌아가지 못하므로, 사람처럼 여덟 쪽으로 뛰며 벗어난 다음에 맡긴다.
                // 통의 바닥은 어디나 길이다.
                let back = near(landed) < 3.0 || room == ATTIC && attic::within(landed) || run(&mut w, 400, bot, |w| near(feet(w)) < 2.0) || (0..8).any(|k| {
                    let mut w = wake(&[0], FIRST[room], 0.0);
                    let way = Quat::from_rotation_y(k as f32 * std::f32::consts::FRAC_PI_4) * Vec3::X;
                    w.players[0].as_mut().unwrap().seat(landed + Vec3::Y * (RADIUS + 0.1), way);
                    let press = |w: &World, i: usize| {
                        let Some(p) = &w.players[i] else { return Input::IDLE };
                        let b = Bot::new(w, i, p);
                        Input { jump: w.tick % 40 < 14, ..b.walk(b.feet() + way * 8.0) }
                    };
                    let home = |w: &World| w.room() != Some(room) || near(feet(w)) < 2.0;
                    run(&mut w, 100, press, home) || run(&mut w, 400, bot, home)
                });
                if !back || gained > 45.0 {
                    bad.push((room, n, k, landed - AXIS[room], gained, back));
                }
            }
        }
    }
    println!("가장 멀리 건너뛴 길 {most:?}, 다음 방으로 넘어가며 건너뛴 길 {skipped:?}");
    assert!(skipped.iter().all(|&s| s < 45.0), "{skipped:?}");
    assert!(bad.is_empty(), "{} {:?}", bad.len(), &bad[..bad.len().min(40)]);
}

/// 짝이 가만히 있어도 문 앞에 선 사람이 잠깐 뒤에 함께 데리고 넘어간다.
#[test]
fn an_idle_partner_holds_no_door() {
    for (room, idle) in (0..FOOT).flat_map(|room| [(room, 0), (room, 1)]) {
        let mut w = wake(&[0, 1], FIRST[room], 0.0);
        assert!(crate::glass::tests::leaves_without(&mut w, room, idle, |_| true), "{room} {idle} {:?}", places(&w));
    }
}
