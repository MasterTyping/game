//! 모든 방에 도는 시험과, 방 하나만 도는 틀. 방의 장치를 재는 시험은 저마다의 파일에 있다.

use super::*;
use glam::Vec2;
use crate::rpg::Skill;

pub(crate) const ALL: [&[usize]; 3] = [&[0], &[1], &[0, 1]];
const CAMPS: usize = 12;

/// 이정표 `camp` 옆에서 옆으로 `off`만큼 비켜 시작한다. 거기까지 오는 동안 본 방과 배운 것을 갖고 있다.
pub(crate) fn wake(players: &[usize], camp: usize, off: f32) -> World {
    let mut w = World::new(Level::of(Place::Glass));
    w.story = false;
    let floor = w.level.floor_mut();
    let room = floor.room(floor.camps[camp]);
    floor.camp = Some(camp);
    let seen = if camp >= RETURN { STAGE } else { room + usize::from(camp > 0) };
    floor.visited[..seen].fill(true);
    if camp > 0 {
        w.party.learn(Skill::Dash);
    }
    if room > CASCADE || camp == 6 || camp >= RETURN {
        w.party.learn(Skill::Water);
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
    let mut w = wake(players, [0, 2, 3, 5, 7, 11][room], 0.0);
    let from = w.tick;
    assert!(run(&mut w, if room == STAGE { FIGHT } else { 60 * 120 }, |w, i| w.bot(i), |w| w.room() != Some(room) || w.finished.is_some()), "{room} {players:?} {:?}", places(&w));
    assert!(room == STAGE || w.falls == 0, "{room} {players:?}");
    w.tick - from
}

/// 무대에 든 봇이 반짝을 이기고 층을 끝내기까지 기다려 주는 틱.
const FIGHT: u32 = 60 * 420;

/// 봇으로 층을 끝낸다. 무대까지 4분, 거기서부터는 싸움의 몫이다.
fn finish(w: &mut World) -> bool {
    let over = |w: &World| w.finished.is_some();
    run(w, 60 * 240, |w, i| w.bot(i), |w| over(w) || w.room() == Some(STAGE)) && run(w, FIGHT, |w, i| w.bot(i), over)
}

fn places(w: &World) -> Vec<(Option<usize>, [f32; 2], Vec3)> {
    let room = w.room().unwrap_or(0);
    w.players.iter().flatten().map(|p| (w.room(), polar(room, p.pos), p.pos)).collect()
}

/// 눈에서 가슴까지 가리는 것.
fn hides(w: &World, i: usize) -> Option<Vec3> {
    let chest = w.players[i].as_ref()?.pos + Vec3::Y * 0.3;
    let eye = w.cameras[i].eye();
    w.level.blocks.iter().filter(|b| b.solid() && !matches!(b.look, Look::Unseen | Look::Barrier)).find(|b| b.ray(eye, chest - eye).is_some_and(|(t, _)| t < 1.0) || b.push_out(eye, 0.05).is_some()).map(|b| b.center)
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
            // 갈림에서 급히 꺾어도 화면이 가는 쪽을 등지지 않는다. 멎은 화면이 다 보이는 무대에는 등질 앞이 없다.
            for &i in players {
                let p = w.players[i].as_ref().unwrap().pos;
                let back = w.cameras[i].dir.dot(ahead(w.level.floor.as_ref().unwrap(), p)) < -0.3;
                faced[i] = if back && !matches!(w.room(), Some(STAGE)) { faced[i] + 1 } else { 0 };
                assert!(faced[i] < 30, "{players:?} {i} {:?}", places(&w));
            }
            if w.room().is_some_and(|r| rooms.last() != Some(&r)) {
                rooms.push(w.room().unwrap());
                (there, falls) = (w.time(), w.falls);
            }
            let left = if w.room() == Some(STAGE) { there + FIGHT } else { 60 * 240 };
            assert!(w.time() < left, "{players:?} {rooms:?} {:?}", places(&w));
        }
        println!("{players:?} {}초, 떨어짐 {falls}", w.time() / 60);
        assert_eq!(rooms, [GALLERY, PUZZLE, FLUME, CASCADE, ROSE, GALLERY, STAGE], "{players:?}");
        assert_eq!(falls, 0, "{players:?}");
        assert!(w.party.cleared.contains(&Place::Glass));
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
            w.party.cleared.extend([Place::Roof, Place::Belfry]);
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

/// 앞만 누르고 턱에서 뛰기만 해도, 옆으로 비켜 서 있었어도 다음 장치 앞이나 다음 방까지 떨어지지 않고 간다. 장치 앞에서는 계속 앞을 눌러도 그 자리에 서 있다. 그동안 화면은 부드럽게 돌고 몸은 가리지 않는다. 무대의 화면은 옛 층의 시험이 잰다.
#[test]
fn forward_alone_reaches_the_next_machine() {
    std::thread::scope(|all| (0..CAMPS - 1).step_by(4).for_each(|first| drop(all.spawn(move || {
        for (camp, off, calm) in (first..(first + 4).min(CAMPS - 1)).flat_map(|c| [(c, 0.0, false), (c, -1.5, false), (c, 1.5, false), (c, 0.0, true)]) {
            let mut w = wake(&[0], camp, off);
            w.calm = calm;
            w.reveal = None;
            let home = w.room();
            let what = format!("이정표 {camp} {off} {calm}");
            let (mut all, mut hidden, mut run) = (0, 0, 0);
            let (mut turned, mut moved) = ((0f32, vec![]), (0f32, vec![]));
            let mut waited = 0;
            while w.room() == home && w.finished.is_none() && waited < 60 {
                // 사람을 세우고 다른 데를 비추는 화면은 재지 않는다. 끝나면 등 뒤로 자른다.
                let shown = w.revealing();
                waited = if waits(&w, 0) { waited + 1 } else { 0 };
                w.step([forward(&w, 0), Input::IDLE]);
                let p = w.players[0].as_ref().unwrap();
                assert!(p.active() && w.time() < 60 * 60, "{what} {:?}", places(&w));
                if w.paused() || w.fade.is_some() || shown || w.revealing() {
                    continue;
                }
                let (new, old) = (w.cameras[0].pose(), w.prev_cameras[0].pose());
                let (t, m) = ((new.target - new.eye).angle_between(old.target - old.eye), new.eye.distance(old.eye));
                if t > 0.08 { println!("{what} {:?} {} {:?} {:?}", places(&w), t, w.cameras[0].heading, p.vel); }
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
    assert!(run(&mut w, 60 * 120, |w, i| if i > 0 { Input::IDLE } else if waits(w, i) { w.bot(i) } else { forward(w, i) }, |w| w.room() == Some(STAGE)), "{:?}", places(&w));
    assert_eq!(w.falls, 0);
}

/// 문을 지나 새 방에 들어서거나 이정표에서 다시 선 사람이 바닥만 내려다보지 않는다. 발은 화면의 아래 띠에 잘리지 않는다.
#[test]
fn arrivals_look_ahead() {
    for players in ALL {
        let look = |w: &World, what: &str| for &i in players {
            // 무대의 화면은 옛 층의 것 그대로다.
            if w.room() == Some(STAGE) {
                continue;
            }
            let (pose, p) = (w.cameras[i].pose(), w.players[i].as_ref().unwrap());
            let down = |v: Vec3| (-v.y).atan2(v.with_y(0.0).length());
            let (sight, feet) = (down(pose.target - pose.eye), down(p.pos - Vec3::Y * RADIUS - pose.eye));
            let low = (feet - sight).tan() / (pose.lens / 2.0).to_radians().tan();
            // 조각 맞추는 방은 판을 통째로 내려다보는 멎은 화면이다.
            assert!((sight < 0.5 || w.room() == Some(PUZZLE)) && low < 0.75, "{players:?} {i} {what} 숙임 {sight:.2} 발 {low:.2} {:?}", places(w));
        };
        for camp in 0..CAMPS - 1 {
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
    for camp in [1, 3, 6, 8, 10] {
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
    let roads = [&*gallery::LINES, &*gallery::BACKWARD, &*puzzle::LINES, &*flume::LINES, &*cascade::LINES, &*rose::LINES];
    let floor = w.level.floor.as_ref().unwrap();
    let mut holes = vec![];
    for (n, line) in roads.into_iter().flatten().enumerate() {
        let (mut far, mut gap) = (0.0, 0.0);
        for pair in line[0].windows(2) {
            let parts = (pair[0].distance(pair[1]) / 0.3).ceil() as usize;
            for k in 0..parts {
                let at = pair[0].lerp(pair[1], k as f32 / parts as f32);
                far += pair[0].distance(pair[1]) / parts as f32;
                match w.level.ground_below(at + Vec3::Y * 0.8).map(|g| g.dist - 0.8) {
                    Some(d) if d.abs() < 0.45 => gap = 0.0,
                    _ => gap += pair[0].distance(pair[1]) / parts as f32,
                }
                // 뿌리가 든 돌의 틈과 오름, 물길의 널다리가 누울 데, 폭포의 끊은 데, 빛이 얼 틈만 넓다.
                if gap > 1.0 && !flume::gap(at) && !cascade::bare(at) && !rose::bare(at) && (at - rose::stone(at.y)).with_y(0.0).length() > 5.4 {
                    holes.push((n, far, at));
                }
                let hit = w.level.blocks.iter().find(|b| b.solid() && b.look == Look::Stage && b.push_out(at + Vec3::Y * 1.0, 0.45).is_some_and(|(n, _)| n.y.abs() < 0.9));
                assert!(hit.is_none() || (at - rose::stone(at.y)).with_y(0.0).length() < 5.4, "{n} {far:.1} {} {at} {hit:?}", floor.room(at));
            }
        }
    }
    assert!(holes.is_empty(), "{holes:?}");
}

/// 10 넘게 곧은 길은 없다.
#[test]
fn no_road_is_straight() {
    for (room, lines) in [(GALLERY, &*gallery::LINES), (FLUME, &*flume::LINES), (CASCADE, &*cascade::LINES)] {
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

/// 등과 이정표의 등은 단단한 바닥에 서 있다.
#[test]
fn lamps_stand_beside_the_road() {
    let w = wake(&[0], 0, 0.0);
    let floor = w.level.floor.as_ref().unwrap();
    let shrines = (0..CAMPS - 1).map(|n| shrine(n, floor.camps[n]));
    assert_eq!(floor.camps.len(), CAMPS);
    for at in shrines.chain((0..6).flat_map(|n| lamps(n).iter().copied())) {
        let ground = w.level.ground_below(at + Vec3::Y * 0.5).map(|g| g.dist - 0.5);
        assert!(ground.is_some_and(|d| d.abs() < 0.3), "{} {at} {ground:?}", floor.room(at));
        let lines = roads(floor, floor.room(at));
        let near = lines.iter().map(|line| nearest(&line[0], at).1.distance(at)).fold(f32::MAX, f32::min);
        assert!(near > 0.8, "{} {at} 길에서 {near}", floor.room(at));
        assert!(lamps(floor.room(at)).len() < 8);
    }
}

/// x가 0보다 작은 방에서도 방의 번호, 방의 두 끝, 지도의 깊이가 맞고 이정표가 제 방에 있다.
#[test]
fn rooms_west_of_zero_are_counted() {
    let l = Level::of(Place::Glass);
    let floor = l.floor.as_ref().unwrap();
    for n in 0..6 {
        assert_eq!((floor.room(AXIS[n]), floor.span(n)), (n, SPANS[n]));
        let [north, south] = l.deep(n);
        assert!(north < -8.0 && south > 8.0 && south - north < 80.0, "{n} {north} {south}");
    }
    let rooms: Vec<usize> = floor.camps.iter().map(|c| floor.room(*c + Vec3::new(1.4, 0.0, 1.0))).collect();
    assert_eq!(rooms, [0, 0, 1, 2, 2, 3, 3, 4, 4, 4, 0, 5]);
    for d in &floor.passages {
        println!("{:?}", d.ends.map(|e| (floor.room(e.0), e.0)));
        assert!(floor.room(d.ends[0].0) != floor.room(d.ends[1].0));
    }
}

/// 옛 층의 무대와 상자, 싸우는 자리, 보스가 같다. 층이 바뀌어도 이름과 약점은 반짝의 것이다.
#[test]
fn the_stage_is_the_old_one() {
    let [old, new] = [Place::Crystal, Place::Glass].map(Level::of);
    let here = |l: &Level| format!("{:?}", l.blocks.iter().filter(|b| b.center.x > 145.0).collect::<Vec<_>>());
    assert_eq!(here(&old), here(&new));
    let of = |l: &Level| { let f = l.floor.as_ref().unwrap(); format!("{:?} {:?} {:?} {:?} {:?}", f.boss, f.stage, f.winds.iter().filter(|w| w.pos.x > 145.0).collect::<Vec<_>>(), f.camps.last(), f.reveals.last().unwrap().1) };
    // 상자의 번호는 앞의 방들이 놓은 만큼 다르다.
    let own = |text: &str| text.split(", ").filter(|part| !part.contains("block: ")).map(String::from).collect::<Vec<_>>();
    assert_eq!(own(&of(&old)), own(&of(&new)));
    assert_eq!(new.floor.unwrap().boss.unwrap().name(), "수정 골렘 반짝");
}

/// 둘이 함께 오다가 한 사람이 `passage`의 문에 닿을 때 `idle`번은 9 m 뒤의 지나온 데에 멎어 있다. 둘이 함께 풀어야 하는 장치가 `solved`된 다음이다. 그래도 그 방을 떠나는지. 2층부터 4층까지의 시험이 함께 쓴다.
pub(crate) fn leaves_without(w: &mut World, passage: usize, idle: usize, solved: impl Fn(&World) -> bool) -> bool {
    let (room, end) = (w.room(), w.level.floor_mut().passages[passage].ends[0]);
    let (mut behind, mut rests) = (Vec3::ZERO, false);
    for _ in 0..60 * 120 {
        if w.room() != room {
            return rests;
        }
        let [me, other] = [idle, 1 - idle].map(|i| w.players[i].as_ref().unwrap());
        if me.ground.is_some() && me.pos.distance(end.0) > 9.0 {
            behind = me.pos;
        }
        if !rests && solved(w) && other.pos.distance(end.0) < 6.5 {
            rests = true;
            w.players[idle].as_mut().unwrap().seat(behind, end.1);
        }
        w.step([0, 1].map(|i| if i == idle && rests { Input::IDLE } else { w.bot(i) }));
    }
    false
}

/// 짝이 가만히 있어도 문 앞에 선 사람이 잠깐 뒤에 함께 데리고 넘어간다. 둘째 방은 바닥이 꺼져 누구든 떨어지면 함께 가므로 뺀다.
#[test]
fn an_idle_partner_holds_no_door() {
    for (camp, passage, idle) in [(0, GALLERY), (3, FLUME), (5, CASCADE), (7, LOOP), (RETURN, LAST)].into_iter().flat_map(|(c, p)| [(c, p, 0), (c, p, 1)]) {
        let mut w = wake(&[0, 1], camp, 0.0);
        assert!(leaves_without(&mut w, passage, idle, |_| true), "{camp} {idle} {:?}", places(&w));
    }
}
