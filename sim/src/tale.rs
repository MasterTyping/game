//! 새 1층의 이야기. 누가 무슨 말을 하는지와, 길에서 언제 말을 꺼내는지를 적는다. 말하는 법은 `docs/REMAKE.md`의 3장을 따른다.

use glam::Vec3;

use crate::castle::Place;
use crate::folk::{Pose, Stand, Who};
use crate::roof::{AXIS, gutter, loft, ridge};
use crate::story::Speaker::{Boss, One, Seogi, Two};
use crate::story::{Line, Scene, cry, say, shout, tease, wonder};
use crate::{RADIUS, World};

/// 두 사람이 깨어나는 우물가와, 서기가 잔을 들고 선 장작더미 앞. 처음 비추는 화면의 왼쪽이고 길을 막지 않는다.
pub const WAKE: Vec3 = Vec3::new(AXIS.x - 16.0, 0.0, -3.6);
const STAND: Vec3 = Vec3::new(AXIS.x - 18.6, 0.0, -4.2);
/// 둘이 이보다 떨어져 있으면 함께 보고 하는 말을 꺼내지 않는다.
const APART: f32 = 12.0;

/// 진 너새의 말이 끊기는 자리와 그 뒤의 침묵(틱).
pub(crate) const HUSH: usize = 3;
pub(crate) const BEAT: u32 = 150;
/// 침묵 속에서 두 등이 가물거리는 때. 1초 사이를 두어 눈이 부신 깜박임이 되지 않게 한다.
const DIPS: [f32; 2] = [46.0, 106.0];

pub(crate) const ENTER: &[Line] = &[
    wonder(Two, "하룻밤에 장작을 이만큼 땠나."),
    say(One, "밤새 지켰나 보지. ...들켰군."),
    tease(One, "돌을 찾아 올려놓으면 할 말이 없을 거다."),
    say(Two, "머리맡에 등이 둘 있다. 하나씩 차자."),
    say(Seogi, "다들 마감돌을 올리지 못하게 해요. 문도 잠갔고요."),
    say(Two, "어제 일입니까?"),
    say(Seogi, "아니요. 좀 됐어요. 자세한 건 식구들한테 들으세요."),
    wonder(One, "며칠 앓아누웠나 보군. 쫓겨나기 전에 올리자."),
];

/// 길에서 눈에 띈 것. 꺼졌다 붙은 등, 그물, 장갑, 새 기와의 차례다.
pub(crate) const SIGHTS: [&[Line]; 4] = [
    &[
        wonder(Two, "등이 바람에 꺼졌다가 도로 붙었다."),
        say(One, "심지가 좋은가 보지."),
        say(Two, "손댄 사람이 없다."),
    ],
    &[
        wonder(One, "어디를 봐도 그물이다."),
        say(Two, "우리가 돌을 지고 오를 때는 하나도 없었다."),
        say(One, "너새 솜씨군. 손도 빠르다."),
    ],
    &[
        say(Two, "장갑이 일곱 켤레다. 왼쪽 것은 색이 다 빠졌다."),
        say(One, "맨 끝 것은 아직 새까맣다."),
    ],
    &[
        wonder(One, "기와를 새로 져다 놓았다. 아직도 고치는 중이군."),
        say(Two, "탑에 불이 켜져 있다. 너새는 저기 있다."),
        tease(One, "썰매길로 가면 금방이다. 눈 감고도 탄다."),
    ],
];

pub(crate) const BOSS: &[Line] = &[
    shout(Boss(Place::Roof), "내려가. 오늘 지붕은 닫았어."),
    say(Boss(Place::Roof), "...밥은 먹었냐."),
    say(One, "돌만 올리고 내려가겠습니다."),
    shout(Boss(Place::Roof), "돌 소리 하지 마. 허리의 등, 이리 내."),
    wonder(Two, "등은 왜 달라고 하십니까?"),
    shout(Boss(Place::Roof), "알 것 없어. 안 주면 내가 뗀다."),
];

pub(crate) const WON: &[Line] = &[
    cry(Boss(Place::Roof), "...됐다. 그만하자. 다친 데는 없냐."),
    say(Two, "다들 말을 안 해 줍니다. 무슨 일이 있었습니까?"),
    cry(Boss(Place::Roof), "너희는 그날..."),
    cry(Boss(Place::Roof), "그물은 그 뒤에 쳤어."),
];

/// `SIGHTS[n]`에서 말하는 것이 있는 자리와, 다가가 비출 거리.
pub(crate) fn look(n: usize) -> (Vec3, Option<f32>) {
    match n {
        0 => (lamp() + Vec3::Y * 2.0, Some(4.5)),
        1 => (loft::at(8.5, 0.0, loft::SLACK), None),
        2 => (loft::at(loft::RAIL[0], 0.4, loft::RAIL[1] - 0.5), Some(5.5)),
        _ => (ridge::spot(10.0, 0.0, 22.0), None),
    }
}

fn lamp() -> Vec3 {
    gutter::AXIS + gutter::LAMP
}

/// 발이 `feet`인 사람 앞에 `SIGHTS[n]`의 것이 보이는지.
fn seen(w: &World, n: usize, feet: Vec3) -> bool {
    let inside = loft::local(feet);
    match n {
        0 => w.room() == Some(1) && gutter::dry(&w.level, gutter::LOW) >= 1.0 && feet.distance(lamp()) < 9.0,
        1 => w.room() == Some(2) && (38.0..58.0).contains(&loft::along(feet).0),
        2 => w.room() == Some(2) && (4.0..11.0).contains(&inside.z) && (inside.y - loft::SLACK).abs() < 1.5 && loft::tight(&w.level) < 0.01,
        _ => w.room() == Some(4) && (91.0..110.0).contains(&(feet - ridge::AXIS).with_y(0.0).length()),
    }
}

/// 서기를 우물가에 세우고, 모두 땅에 모여 섰을 때 말을 꺼낸다. 말하는 동안 세상이 멈추므로 아무도 공중에 매달지 않는다.
pub(crate) fn step(w: &mut World) {
    let here = w.room() == Some(0) && w.players.iter().flatten().any(|p| p.pos.distance(WAKE) < 60.0);
    w.folk.retain(|_| here);
    if here && w.folk.is_empty() {
        w.folk.push(Stand { who: Who::Seogi, feet: STAND, facing: (WAKE - STAND).normalize(), pose: Pose::Rest, since: w.tick });
    }
    for s in w.folk.iter_mut().filter(|s| s.pose != Pose::Rest) {
        (s.pose, s.since) = (Pose::Rest, w.tick);
    }
    let feet: Vec<Vec3> = w.players.iter().flatten().filter(|p| p.active() && p.ground.is_some() && p.grind.is_none()).map(|p| p.pos - Vec3::Y * RADIUS).collect();
    let all = feet.len() == w.players.iter().flatten().count();
    if w.reveal.is_some() || !all || feet.iter().any(|f| f.distance(feet[0]) > APART) {
        return;
    }
    if here && feet[0].distance(WAKE) < APART && w.tell(Scene::Enter(Place::Roof)) {
        w.folk.iter_mut().for_each(|s| (s.pose, s.since) = (Pose::Talk, w.tick));
        w.players.iter_mut().flatten().for_each(|p| p.facing = (STAND - p.pos).with_y(0.0).normalize_or(p.facing));
    }
    if let Some(n) = (0..SIGHTS.len()).find(|&n| seen(w, n, feet[0])) {
        w.tell(Scene::Sight(Place::Roof, n));
    }
}

impl World {
    /// 침묵을 비추기 전에, 싸우느라 흩어진 둘을 화면이 너새를 비추는 사이에 곁에 세운다. 멈춘 세상에 걸려 있던 탄과 마법도 거둔다.
    pub(crate) fn gather(&mut self) {
        let Some(at) = self.level.floor.as_ref().and_then(|f| f.boss.as_ref()).map(|b| b.pos) else { return };
        let up = Vec3::Y * RADIUS;
        let Some(foot) = self.players.iter().flatten().map(|p| p.safe - up).min_by(|a, b| a.distance(at).total_cmp(&b.distance(at))) else { return };
        let mut feet = [foot, self.level.beside(foot)].into_iter();
        for (p, foot) in self.players.iter_mut().flatten().zip(&mut feet) {
            p.seat(foot + up, (at - foot).with_y(0.0).normalize_or(p.facing));
            p.ground = Some(Vec3::Y);
        }
        self.shots.clear();
        self.cut_cameras();
    }

    /// 허리의 등 둘의 밝기. 너새가 그날의 말을 꺼내다 멈추면 두 번 꺼질 듯 가물거린다. 등의 불빛에 곱해서 그린다.
    pub fn lamp(&self) -> f32 {
        let Some(t) = self.talk.as_ref().and_then(|t| t.hush()) else { return 1.0 };
        let near = |at: f32| { let off = t as f32 - at; (1.0 - off.abs() / if off < 0.0 { 12.0 } else { 30.0 }).max(0.0) };
        1.0 - 0.9 * DIPS.map(near).into_iter().sum::<f32>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::story::{FALL, Speaker, Talk};
    use crate::{Input, Level};

    const JUMP: Input = Input { jump: true, ..Input::IDLE };

    fn scenes() -> impl Iterator<Item = Scene> {
        [Scene::Enter(Place::Roof), Scene::Boss(Place::Roof), Scene::Won(Place::Roof)].into_iter().chain((0..SIGHTS.len()).map(|n| Scene::Sight(Place::Roof, n)))
    }

    fn world(level: Level, players: &[usize], ready: impl Fn(&mut World)) -> World {
        let mut w = World::new(level);
        w.story = true;
        ready(&mut w);
        players.iter().for_each(|&i| w.join(i));
        w.cut_cameras();
        w
    }

    /// 짝이 없어도 같은 말을 하고, 상자에 들어가며, 아직 밝히지 않은 이름과 세월을 입 밖에 내지 않는다.
    #[test]
    fn one_alone_hears_the_same_words() {
        let spoken = |scene, solo| {
            let mut talk = Talk::new(scene, solo);
            let mut all = vec![talk.line().text];
            while talk.advance() {
                if all.last() != Some(&talk.line().text) {
                    all.push(talk.line().text);
                }
            }
            all
        };
        for scene in scenes() {
            let lines = spoken(scene, true);
            assert_eq!(lines, spoken(scene, false));
            assert!(lines.len() > 1 && lines.iter().all(|l| l.chars().count() <= 70), "{scene:?}");
            for word in ["버팀", "매듭", "장여", "서기", "년", "해째", "일곱 해"] {
                assert!(lines.iter().all(|l| !l.contains(word)), "{scene:?} {word}");
            }
        }
    }

    /// 혼자든 둘이든 처음부터 끝까지 가면 깨어난 말부터 차례로 한 번씩만 나오고, 서기는 첫 방에만 서 있다.
    #[test]
    fn the_road_tells_its_story_once_and_in_order() {
        let order: Vec<Scene> = [Scene::Enter(Place::Roof)].into_iter().chain((0..SIGHTS.len()).map(|n| Scene::Sight(Place::Roof, n))).collect();
        std::thread::scope(|s| {
            for players in [&[0][..], &[1], &[0, 1]] {
                let order = &order;
                s.spawn(move || {
                    let mut w = world(Level::of(Place::Roof), players, |_| {});
                    while w.finished.is_none() {
                        assert!(w.time() < 60 * 300, "{players:?} {:?}", w.told);
                        let tick = w.tick;
                        w.step([w.bot(0), w.bot(1)]);
                        // 문을 지나느라 멈춘 동안에는 떠나는 방의 사람이 남아 있다.
                        assert!(w.tick == tick || w.folk.len() == usize::from(w.room() == Some(0)), "{players:?}");
                        if let Some(talk) = &w.talk {
                            assert!(w.players.iter().flatten().all(|p| p.active() && p.ground.is_some()), "{players:?} {:?}", talk.scene);
                            assert!(talk.scene != order[0] || w.folk[0].pose == Pose::Talk);
                        }
                    }
                    assert_eq!(&w.told, order, "{players:?}");
                    assert_eq!(w.falls, 0, "{players:?}");
                });
            }
        });
    }

    /// 다른 이정표에서 이어 하면 깨어나는 말을 하지 않고, 이 층을 떠나면 옛 층의 이야기가 나오지 않는다.
    #[test]
    fn the_first_scene_stays_at_the_well() {
        for mut w in [world(crate::garden::nest::level(), &[0, 1], |w| w.face_boss(0)), world(Level::of(Place::Roof), &[0, 1], |w| assert!(w.start_in(2)))] {
            (0..600).for_each(|_| w.step([Input::IDLE; 2]));
            assert!(!w.told.contains(&Scene::Enter(Place::Roof)) && w.folk.is_empty());
            w.talk = None;
            w.enter(Place::Hub);
            (0..120).for_each(|_| w.step([Input::IDLE; 2]));
            assert!(!w.story && w.talk.is_none());
        }
    }

    /// 너새는 깨자마자 말을 걸고, 지면 한 번만 무너진다. 말을 끊은 사이에 두 등이 두 번 가물거리고 나서 마지막 말이 온다.
    #[test]
    fn the_lamps_dip_twice_before_the_last_words() {
        for players in [&[0][..], &[1], &[0, 1]] {
            let mut w = world(crate::garden::nest::level(), players, |w| w.face_boss(0));
            while w.talk.is_none() {
                assert!(w.tick < 600);
                w.step([w.bot(0), w.bot(1)]);
            }
            assert_eq!(w.told, [Scene::Boss(Place::Roof)]);
            w.talk = None;
            let b = w.level.floor_mut().boss.as_mut().unwrap();
            (b.phase, b.shield, b.hp) = (9, 0, 1.0);
            let at = b.pos;
            assert!(w.strike_boss(1e6, None, at));
            let (mut fell, mut hush, mut lights, mut last) = (0, vec![], vec![], None);
            for n in 0..6000 {
                let Some(talk) = &w.talk else { break };
                assert_eq!(talk.scene, Scene::Won(Place::Roof));
                fell += u32::from(w.falling().is_some());
                assert!(w.falling().is_none() || talk.hush().is_none());
                if talk.wait > 0 && let Some(t) = talk.hush() {
                    hush.push(t);
                    // 침묵이 흐르는 동안 둘은 땅에 나란히 있다.
                    let feet: Vec<Vec3> = w.players.iter().flatten().map(|p| p.pos).collect();
                    assert!(t == 0 || w.players.iter().flatten().all(|p| p.ground.is_some()) && feet.iter().all(|f| f.distance(feet[0]) < 1.5));
                    lights.push(w.lamp());
                }
                last = (talk.wait == 0).then(|| talk.line());
                w.step([if n % 2 == 0 { JUMP } else { Input::IDLE }; 2]);
            }
            assert!(w.talk.is_none() && w.lamp() == 1.0);
            assert_eq!(last.map(|l| (l.who, l.text)), Some((Speaker::Boss(Place::Roof), "그물은 그 뒤에 쳤어.")));
            assert_eq!((fell, hush), (FALL, (0..BEAT).collect()));
            let dips = lights.windows(3).filter(|l| l[1] < 0.2 && l[1] < l[0] && l[1] <= l[2]).count();
            assert_eq!((dips, lights[0], lights[BEAT as usize - 1]), (2, 1.0, 1.0));
        }
    }
}
