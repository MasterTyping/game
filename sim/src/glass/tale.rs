//! 새 3층의 이야기. 누가 무슨 말을 하는지와, 길에서 언제 말을 꺼내는지를 적는다. 말하는 법은 `docs/REMAKE.md`의 3장을 따른다.

use glam::Vec3;

use super::{CASCADE, FLUME, GALLERY, PUZZLE, ROSE, STAGE, cascade, flume, gallery, polar, puzzle, rose, spot};
use crate::castle::Place;
use crate::story::Speaker::{Boss, Lamp, One, Two};
use crate::story::{Line, Scene, ease, say, tease, wonder};
use crate::{RADIUS, World};

pub(crate) const ENTER: &[Line] = &[
    wonder(Two, "발자국이 한 줄이다. 아주 무겁다."),
    say(One, "돌을 지고 다니나 보지."),
    say(Two, "걸음마다 깊이가 같다. 한 번도 내려놓지 않았다."),
    say(Two, "아까 왜 내려왔다고 했나."),
    say(One, "...문이 보인다. 가자."),
];

/// 길에서 눈에 띈 것. 창살 너머의 홀, 맞춘 창, 배, 언 빛, 겹친 그림자, 돌아온 창살의 차례다.
pub(crate) const SIGHTS: [&[Line]; 6] = [
    &[say(One, "저 아래다. 창살만 없으면 열 걸음이군."), say(Two, "빗장이 안쪽에 있다. 돌아와야 열린다.")],
    &[
        wonder(Two, "깨진 창을 다 주워 맞췄다. 남의 창까지 있다."),
        say(One, "빠진 조각은 없나."),
        say(Two, "세 칸이 비었다. 맞는 조각이 곁에 있는데 끼우지 않았다."),
    ],
    &[say(One, "배가 하나다. 먼저 타라."), say(Two, "줄이 말라 있다. 어제 묶은 줄이다."), tease(One, "둘이 타도 안 무겁다.")],
    &[say(Two, "깨면 못 돌아온다."), say(One, "네가 오면 된다.")],
    &[wonder(Two, "그림자가 하나다."), say(One, "겹쳐 서서 그렇다."), say(Two, "등은 둘이다.")],
    &[say(One, "열 걸음 맞지."), say(Two, "한 층을 돌았다.")],
];
/// 겹친 그림자를 보는 번호.
pub(crate) const SHADOWS: usize = 4;

const GOLEM: crate::story::Speaker = Boss(Place::Crystal);

pub(crate) const BOSS: &[Line] = &[
    say(GOLEM, "멈추시오. 그 위는 금이 갔소. 두 걸음 왼쪽으로 오시오."),
    say(One, "마감돌을 찾으러 왔습니다."),
    say(GOLEM, "그 신발은 많이 올랐소. 내려온 자국이 없구려."),
    say(One, "...먼지가 묻어 그렇습니다."),
    say(GOLEM, "먼지는 거짓말을 못 하오."),
    wonder(Two, "내려온 자국이 왜 없습니까?"),
    say(GOLEM, "나도 없소. 그래서 묻지 않으려 했소."),
    say(GOLEM, "돌을 원하거든 나를 밀어 보시오. 가벼운 것은 떨어지오."),
];

pub(crate) const WON: &[Line] = &[
    ease(GOLEM, "밀렸소. ...아무도 밑에 없었소?"),
    say(Two, "없습니다."),
    say(GOLEM, "마감돌을 찾는다면 이미 찾았소. 내가 그 돌이오."),
    say(GOLEM, "그 밤에 불을 셋 켰소. 둘은 사람이고 하나는 나요."),
    wonder(Two, "그 밤이 언제입니까?"),
    say(GOLEM, "올려 준다면 따르겠소. 홍예에 끼이면 다시 떨어질 일이 없으니."),
    say(GOLEM, "하지만 거중기가 멎었소. 첫 도편수가 도르래를 떼어 옛 성 밑둥으로 가져갔소."),
    say(Lamp, "이만하면 됐다. 내려가 쉬거라."),
    say(One, "거의 다 됐습니다."),
    say(Two, "...등에서 나는 목소리다. 쉬라고 하신 건 처음이다."),
];
/// 불 셋의 말이 끝나고, 두 허리등과 가슴의 수정이 함께 가물거린 뒤에 오는 대사.
pub(crate) const THREE: usize = 4;

/// 들어선 사람 앞의 먼지에 난 깊은 발자국: 홀의 길에서 잰 처음과 끝.
pub const PRINTS: [f32; 2] = [3.0, 15.0];

/// `far`만큼 홀의 길을 간 자리와 가는 쪽.
pub fn print(far: f32) -> (Vec3, Vec3) {
    let mut left = far;
    for p in gallery::HALL.windows(2) {
        let long = p[0].distance(p[1]);
        if left <= long {
            return (p[0].lerp(p[1], left / long), (p[1] - p[0]).normalize());
        }
        left -= long;
    }
    (gallery::HALL[0], Vec3::X)
}

/// `line`째 대사에서 얼굴 대신 비출 것.
pub(crate) fn look(scene: Scene, line: usize) -> Option<crate::tale::Look> {
    Some(match (scene, line) {
        (Scene::Enter(_), 0) => (print(7.0).0, Some([4.6, 0.35, 0.5])),
        (Scene::Sight(_, 0), 0) => (Vec3::new(-300.0, 20.0, 0.0), None),
        (Scene::Sight(_, 1), 0) => (spot(PUZZLE, puzzle::GOODS[1].0 - 0.4, puzzle::GOODS[1].1, puzzle::FLOOR + 1.3), Some([4.2, 0.3, 0.12])),
        (Scene::Sight(_, 2), 0) => (flume::afloat(flume::BERTH).0 + Vec3::Y * 0.5, None),
        (Scene::Sight(_, 3), 0) => (cascade::beam(0, 300.0, 0.0), None),
        // 그림자가 누운 쪽에서 창을 마주 보고, 말이 다 끝날 때까지 놓지 않는다.
        (Scene::Sight(_, SHADOWS), _) => (rose::front(1.3, -0.2, rose::PILLARS[2].0.y + 0.1), Some([8.6, 3.25, 0.55])),
        (Scene::Sight(_, 5), 0) => (spot(GALLERY, 19.0, gallery::BARS, 22.3), None),
        _ => return None,
    })
}

/// `SIGHTS[n]`을 볼 자리인지.
fn seen(w: &World, n: usize, all: &[Vec3]) -> bool {
    let feet = all[0];
    let room = w.room();
    let Some(works) = w.level.floor.as_ref().map(|f| &f.glass) else { return false };
    let back = w.level.floor.as_ref().is_some_and(|f| f.visited[ROSE]);
    let [r, a] = polar(GALLERY, feet);
    let porch = room == Some(GALLERY) && r > gallery::BALCONY[0] && feet.y > 20.5;
    match n {
        0 => porch && !back && !(20.0..340.0).contains(&a),
        // 계단에 선 사람은 밑에서 말하는 이의 화면에 다리만 걸린다.
        1 => room == Some(PUZZLE) && !puzzle::open(w) && all.iter().all(|f| f.y < puzzle::FLOOR + 0.2),
        2 => room == Some(FLUME) && works.flume.gone == flume::BERTH && works.flume.laden == 0 && feet.distance(flume::afloat(flume::BERTH).0) < 11.0,
        3 => room == Some(CASCADE) && cascade::runs(w, 0) && cascade::whole(w, 0),
        SHADOWS => room == Some(ROSE) && works.rose.joined.is_some_and(|t| (rose::GATHER + 100..rose::GATHER + rose::TOGETHER - 40).contains(&t)),
        _ => porch && back && (40.0..gallery::NORTH).contains(&a),
    }
}

/// 말을 꺼낸다. 말하는 동안 세상이 멈추므로 뛰던 사람은 디디던 자리에 세운다.
pub(crate) fn step(w: &mut World) {
    let bodies = || w.players.iter().flatten();
    let feet: Vec<Vec3> = bodies().filter(|p| p.active() && p.grind.is_none()).map(|p| if p.ground.is_some() { p.pos } else { p.pos.with_y(p.safe.y) } - Vec3::Y * RADIUS).collect();
    if !w.story || w.room() == Some(STAGE) || feet.is_empty() || feet.len() < bodies().count() {
        return;
    }
    let new = |scene: Scene| !w.told.contains(&scene);
    let scene = if w.room() == Some(GALLERY) && feet[0].distance(gallery::HALL[0]) < 14.0 && new(Scene::Enter(Place::Glass)) {
        Some(Scene::Enter(Place::Glass))
    } else {
        (0..SIGHTS.len()).find(|&n| seen(w, n, &feet)).map(|n| Scene::Sight(Place::Glass, n)).filter(|&s| new(s))
    };
    // 그림자는 그것을 비추는 화면 속에서 말한다.
    if let Some(scene) = scene.filter(|&s| w.reveal.is_none() || s == Scene::Sight(Place::Glass, SHADOWS)) {
        w.set_down();
        w.tell(scene);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tale::pause;
    use crate::{Input, Level};

    fn world(players: &[usize]) -> World {
        let mut w = World::new(Level::of(Place::Glass));
        w.story = true;
        players.iter().for_each(|&i| w.join(i));
        w.cut_cameras();
        w
    }

    /// 혼자든 둘이든 처음부터 무대까지 가면 층의 말이 차례로 한 번씩만 나오고, 말하는 동안 모두 땅에 서 있다.
    #[test]
    fn the_road_tells_its_story_once_and_in_order() {
        let order: Vec<Scene> = [Scene::Enter(Place::Glass)].into_iter().chain((0..SIGHTS.len()).map(|n| Scene::Sight(Place::Glass, n))).chain([Scene::Boss(Place::Glass)]).collect();
        std::thread::scope(|s| {
            for players in [&[0][..], &[0, 1]] {
                let order = &order;
                s.spawn(move || {
                    let mut w = world(players);
                    while !w.told.contains(&Scene::Boss(Place::Glass)) {
                        assert!(w.time() < 60 * 900, "{players:?} {:?} {:?}", w.told, w.room());
                        w.step([w.bot(0), w.bot(1)]);
                        assert!(w.talk.is_none() || w.players.iter().flatten().all(|p| p.active() && p.ground.is_some()), "{players:?} {:?}", w.told.last());
                    }
                    assert_eq!(&w.told, order, "{players:?}");
                });
            }
        });
    }

    /// 둘 다 앞만 누르고 장치 앞에서만 봇이 풀어도, 한 사람이 쉬지 않고 뛰어도 길의 말을 하나도 잃지 않는다.
    #[test]
    fn running_and_hopping_lose_no_line() {
        std::thread::scope(|s| {
            for hopper in [None, Some(0), Some(1)] {
                s.spawn(move || {
                    let mut w = world(&[0, 1]);
                    while w.room() != Some(STAGE) {
                        assert!(w.time() < 60 * 900, "{hopper:?} {:?} {:?}", w.told, w.room());
                        let input = |i| {
                            let bot = w.bot(i);
                            // 말이 나올 만한 자리를 뛰며 지난다. 장치는 봇이 푼다.
                            match hopper {
                                _ if w.talk.is_some() || super::super::waits(&w, i) => bot,
                                Some(n) => Input { jump: bot.jump || n == i && w.tick % 40 < 8, ..bot },
                                None => super::super::forward(&w, i),
                            }
                        };
                        let inputs = [input(0), input(1)];
                        w.step(inputs);
                        assert!(w.talk.is_none() || w.players.iter().flatten().all(|p| p.ground.is_some()), "{hopper:?} {:?}", w.told.last());
                    }
                    let sights: Vec<Scene> = (0..SIGHTS.len()).map(|n| Scene::Sight(Place::Glass, n)).collect();
                    assert_eq!(w.told.iter().filter(|t| matches!(t, Scene::Sight(..))).copied().collect::<Vec<_>>(), sights, "{hopper:?}");
                });
            }
        });
    }

    /// 반짝은 싸우기 전에도, 지고 나서도 둘과 마주 서서 말하고, 말하는 이는 늘 화면에 든다. 불 셋의 말 뒤에서 등과 수정이 두 번 가물거린다.
    #[test]
    fn the_stone_speaks_face_to_face() {
        for (players, calm, won, at) in [&[0][..], &[1], &[0, 1]].into_iter().flat_map(|p| [(p, false, false, [-14.0, 0.0]), (p, false, true, [3.0, 2.0]), (p, false, true, [20.0, 12.0]), (p, true, true, [-30.0, -11.0])]) {
            let axis = super::super::AXIS[STAGE];
            let mut w = world(players);
            w.calm = calm;
            let floor = w.level.floor_mut();
            let boss = floor.boss.as_mut().unwrap();
            (boss.pos, boss.awake) = (axis + Vec3::new(at[0], 1.7, at[1]), true);
            boss.prev_pos = boss.pos;
            if won {
                boss.hp = 0.0;
            }
            floor.stage.center = Some(axis);
            players.iter().for_each(|&i| w.players[i].as_mut().unwrap().seat(axis + Vec3::new(at[0] - 9.0, RADIUS, i as f32), Vec3::X));
            let scene = if won { Scene::Won(Place::Glass) } else { Scene::Boss(Place::Glass) };
            assert!(w.tell(scene));
            if !won {
                w.meet();
            }
            let (mut spoken, mut ticks, mut lights) = (vec![], 0, vec![]);
            while let Some(talk) = w.talk.clone() {
                ticks += 1;
                assert!(ticks < 60 * 60, "{players:?} {scene:?}");
                if talk.wait > 0 && pause(scene, talk.at()) > 0 {
                    lights.push(w.lamp());
                } else if talk.wait == 0 && talk.age > 0 && !talk.over() {
                    let who = talk.line().who;
                    let there = |n: usize| w.players[n].as_ref().or(w.players[1 - n].as_ref()).unwrap().pos + Vec3::Y * 0.6;
                    let at = match who { One => Some(there(0)), Two => Some(there(1)), Boss(_) => Some(w.level.floor.as_ref().unwrap().boss.as_ref().unwrap().pos + Vec3::Y * 0.3), _ => None };
                    assert!(at.is_none_or(|at| w.cinema(1.0).unwrap().frames(at)), "{players:?} {calm} {scene:?} {} {who:?}", talk.at());
                    if spoken.last() != Some(&talk.at()) {
                        spoken.push(talk.at());
                    }
                }
                let jump = !w.players.iter().flatten().any(|p| p.held.jump);
                w.step([Input { jump, ..Input::IDLE }; 2]);
            }
            assert_eq!(spoken.len(), if won { WON } else { BOSS }.len(), "{players:?} {scene:?}");
            let dips = lights.windows(3).filter(|l| l[1] < 0.3 && l[1] < l[0] && l[1] <= l[2]).count();
            assert_eq!((lights.len(), dips), if won { (crate::tale::BEAT as usize, 2) } else { (0, 0) });
        }
    }
}
