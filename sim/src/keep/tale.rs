//! 새 4층의 이야기. 누가 무슨 말을 하는지와, 길에서 언제 말을 꺼내는지를 적는다. 말하는 법은 `docs/REMAKE.md`의 3장을 따른다. 지하실 전에는 이름도 햇수도 말하지 않는다.
//!
//! 틀은 `story.rs`에 있다: `Scene::Cellar`의 토막은 `told`에 남아 저장되고, 이름과 등의 주인은 거기서 되살린다(`World::named`, `World::swapped`).

use std::collections::VecDeque;

use glam::Vec3;

use super::{ATTIC, AXIS, CELLAR, COURT, MODEL, RING, polar};
use crate::castle::Place;
use crate::folk::{Pose, Stand, Who};
use crate::story::Speaker::{Gatekeeper, Greng, Lamp, One, Two};
use crate::story::{Line, Scene, cry, ease, say, tease, wonder};
use crate::{RADIUS, World};

pub(crate) const ENTER: &[Line] = &[
    say(Lamp, "그 밑은 오래 비어 있던 데다. 돌아오너라."),
    wonder(Two, "성 속에 성이 있다. 맨 밑에 등이 하나 켜져 있다."),
    say(One, "도르래도 거기 있겠군. 내려가는 건 자신 있다."),
    tease(Two, "지난번에도 그렇게 말했다."),
];

/// 구멍, 비 치는 다리, 모형의 남탑, 굳은 빗장. 다섯째는 2P가 모형 속에 있을 때의 남탑이다.
pub(crate) const SIGHTS: [&[Line]; 5] = [
    &[
        say(Two, "반짝이 서 있던 바닥이다. 위에서 보니 멀다."),
        say(One, "...비 샌다. 가자."),
    ],
    &[
        say(Two, "불이 켜진 데가 셋이다. 우리가 지나온 데만."),
        wonder(One, "길이 자꾸 되돌아온다 했더니, 멀리서 보니 한 채다."),
        say(Two, "너는 왜 안 묻나. 며칠이나 누워 있었는지."),
        cry(One, "...너도 안 묻지 않나."),
    ],
    &[
        say(One, "비계가 세 단 부러져 있다."),
        say(Two, "위에서는 끊긴 실만 보인다."),
        wonder(One, "...단마다 실이 감겨 있다."),
    ],
    &[
        wonder(One, "안에서 누가 돌을 두드린다."),
        say(Two, "빗장이 석회에 묻혔다. 쇠지레가 있어야겠다."),
    ],
    &[
        say(Two, "비계가 세 단 부러져 있다."),
        say(One, "위에서는 끊긴 실만 보인다."),
        wonder(Two, "...단마다 실이 감겨 있다."),
    ],
];

pub(crate) const BOSS: &[Line] = &[
    say(Greng, "발밑 조심하게. 그 돌은 내가 아직 못 맞췄네."),
    say(One, "도르래를 받으러 왔습니다."),
    say(Greng, "주면 자네들이 돌을 올리겠지. 올리면 자네들 등도 꺼질 테고."),
    say(Two, "쉬고 싶지 않으십니까."),
    cry(Greng, "나는 쉬고 싶네. 그래서 더 못 비키네."),
    say(Greng, "내가 쉬자고 자네들을 보낼 수는 없지 않은가."),
];

pub(crate) const WON: &[Line] = &[
    ease(Greng, "곱자를 내려놓으니 손이 이렇게 가벼운 줄 몰랐네."),
    cry(Greng, "숨이 넘어가던 것이었는지, 넘어갈지도 모르던 것이었는지. 아무도 확인하지 않았네."),
    cry(Greng, "그게 무서워 일곱 해를 미룬 거지."),
    say(Two, "줄이 세 번 받아 줬습니다. 제가 봤습니다."),
    say(Greng, "그런가. 그럼 셈을 다시 해야겠네."),
    ease(Greng, "받게. 둘이 들게. 그러라고 줄이 두 가닥일세."),
];

/// 싸우는 자리가 바뀔 때 멈추지 않고 하는 말과 그 단계.
pub(crate) const TURNS: [(u32, &[Line]); 3] = [
    (3, &[say(Greng, "이 마루는 그해에 다 탔네.")]),
    (6, &[say(Greng, "그해에는 물이 여기까지 찼네.")]),
    (8, &[say(Greng, "여기가 지금일세.")]),
];

/// 지하실의 네 토막: 눈금, 등, 줄, 들창.
pub(crate) const CELLARS: [&[Line]; 4] = [
    &[
        say(Two, "키를 잰 자국이다. 한 해에 하나씩."),
        wonder(One, "맨 밑은 막내 키다. ...맨 위는 누구지."),
        cry(One, "...장여냐."),
        cry(Gatekeeper, "예. 늦었습니다, 버팀. 매듭. 일곱 해나 늦었습니다."),
        say(Two, "막내는 심부름을 갔다더니."),
        ease(Gatekeeper, "좀 오래 걸렸습니다."),
    ],
    &[
        say(Two, "머리맡에 못이 둘. 둥근 것 하나, 모난 것 하나."),
        say(One, "우리 등이 걸려 있던 자리군."),
        cry(One, "그날, 우리는 못 내려왔다."),
        cry(Two, "말하지 마라. ...아니다. 끝까지 해라. 등을 이리 다오. 내 것을 차라."),
        say(Gatekeeper, "처음입니다. 두 분 등이 가만히 있는 것은."),
    ],
    &[
        say(Two, "내가 묶은 자리는 그대로다. 끊긴 데는 다른 데다."),
        say(One, "비계가 세 단. 모형하고 같다."),
        cry(Two, "...세 번을 받아 줬다."),
        say(Gatekeeper, "그다음은 저도 모릅니다. 아무도 내려가 확인하지 못했습니다."),
    ],
    &[
        wonder(One, "...여기서 깼다. 내내 이 위였다."),
        say(Two, "장작을 땐 게 아니었다. 문을 덮어 둔 거다."),
        say(Gatekeeper, "품삯 셈하시는 분이 그 밤에 한 분씩 올리셨습니다. 끌대로, 밤새."),
        say(Gatekeeper, "한 분은 심지가 걸려 옮기지 못하셨습니다."),
        say(Two, "돌은 어떻게 할 거냐."),
        say(One, "쓸지 말지는 도르래를 들고 나가서 정하자."),
        say(Gatekeeper, "밑의 문은 제가 열겠습니다. 마당 바닥의 문도 열어 두겠습니다."),
        say(Two, "먼저 가라. 이 다리로는 두레박이 빠르다."),
    ],
];
/// 이름이 밝혀지는 대사, 저마다 제 단추로 등을 내미는 대사, 그 뒤 아무 소리도 없는 틱, 아무도 누르지 않아도 건네는 틱.
const NAMED: usize = 3;
const HANDS: usize = 3;
pub(crate) const HUSH: u32 = 150;
pub(crate) const PATIENCE: u32 = 600;

/// `n`째 대사가 이 사람 수에서 나오는지. 들창에서 짝을 옮긴 이야기는 혼자와 둘이 다르다.
pub(crate) fn fits(scene: Scene, n: usize, alone: bool) -> bool {
    match (scene, n) {
        (Scene::Cellar(3), 2) => !alone,
        (Scene::Cellar(3), 3 | 7) => alone,
        _ => true,
    }
}

/// 저마다의 단추를 따로 받는 대사인지.
pub(crate) fn hands(scene: Scene, line: usize) -> bool {
    (scene, line) == (Scene::Cellar(1), HANDS)
}

/// 키를 잰 자국의 가운데. 지하실의 남쪽 벽에 있다.
pub const MARKS: Vec3 = Vec3::new(-101.6, 1.7, -18.15);

/// `line`째 대사에서 얼굴 대신 비출 것. 방을 짓는 갈래가 더 채운다.
pub(crate) fn look(scene: Scene, line: usize) -> Option<crate::tale::Look> {
    match (scene, line) {
        (Scene::Sight(Place::Keep, 0), 0) => Some((super::spot(ATTIC, super::attic::HOLE[1], super::attic::HOLE[0], super::attic::FLOOR + 6.0), Some([17.0, 0.3, 0.95]))),
        (Scene::Sight(Place::Keep, 1), 0) => Some((super::ring::CASTLE + Vec3::Y * 12.0, None)),
        (Scene::Cellar(0), 0) => Some((AXIS[CELLAR] + MARKS - Vec3::Z * 0.5, Some([2.0, 0.25, 0.04]))),
        _ => None,
    }
}

/// 놀이를 멈추지 않고 화면 밑에 뜨는 말이 머무는 틱. 짧은 말은 빨리 비켜, 말하는 데가 지나기 전에 다음 말이 나온다.
pub fn dwell(line: &Line) -> u32 {
    30 + 5 * line.text.chars().count() as u32
}

/// 외친 말의 줄과, 이미 한 말. 저장하지 않으므로 이어 하면 다시 외칠 수 있다.
#[derive(Clone, Default, Debug)]
pub struct Calls {
    queue: VecDeque<&'static Line>,
    age: u32,
    said: Vec<&'static str>,
    /// 외친 방. 다른 방으로 넘어가면 남은 말은 버린다.
    room: usize,
}

/// 놀이 중에 한 번만 외친다. 같은 말을 다시 부르면 아무 일도 없다.
pub(crate) fn call(w: &mut World, lines: &'static [Line]) {
    let room = w.room().unwrap_or(COURT);
    let calls = &mut w.level.floor_mut().fort.calls;
    let Some(first) = lines.first().filter(|l| !calls.said.contains(&l.text)) else { return };
    calls.said.push(first.text);
    calls.room = room;
    calls.queue.extend(lines);
}

/// 지하실에 혼자 먼저 든 사람이 짝을 부른다. 네 토막은 둘이 함께 있어야 나온다.
const COME: [&[Line]; 2] = [&[wonder(One, "이리 와 봐라. 혼자 볼 것이 아니다.")], &[wonder(Two, "이리 와 봐라. 혼자 볼 게 아니다.")]];

/// 고리의 두 쪽으로 갈라져 갱을 사이에 두고 한다. 같은 쪽을 함께 걸으면 하지 않는다.
/// 솟는 길에 선 사람이 먼저 부른다: 1P일 때와 2P일 때다.
const ACROSS: [&[Line]; 2] = [
    &[say(One, "거기 있나."), say(Two, "있다. 등이 보인다."), say(One, "네 쪽이 낮다."), say(Two, "여기서는 네 쪽이 높다.")],
    &[say(Two, "거기 있나."), say(One, "있다. 등이 보인다."), say(Two, "네 쪽이 낮다."), say(One, "여기서는 네 쪽이 높다.")],
];

/// `SIGHTS[n]`을 볼 자리인지. `feet`은 앞선 사람의 발이다.
fn seen(w: &World, n: usize, feet: Vec3) -> bool {
    let room = w.room().unwrap_or(COURT);
    let off = feet - AXIS[room];
    let (r, a) = polar(room, feet).into();
    match n {
        0 => room == ATTIC && off.y > 60.0 && (186.0..198.0).contains(&a),
        1 => room == RING && r > 48.0 && off.z < -35.0,
        2 | 4 => room == MODEL && (72.0..80.0).contains(&off.x) && off.z > -2.0,
        _ => room == CELLAR && off.y < 0.5 && off.x > -52.0 && !w.level.floor.as_ref().is_some_and(|f| f.fort.cellar.back),
    }
}

/// 지하실의 `n`째 토막을 볼 자리인지. 뛰거나 대시로 지나친 것도 그다음에 내려선 데서 나온다. `back`이면 들창을 이미 보았다.
fn found(n: u8, off: Vec3, back: bool) -> bool {
    match n {
        0 => off.x < -100.0,
        1 => off.x < -103.6,
        3 => off.x < -108.0,
        // 비계는 북쪽 벽이다. 들창을 보고 나가는 사람은 어디로 가든 그 앞에서 멈춘다.
        _ => off.x > -104.6 && (off.z < -28.4 || back),
    }
}

/// 지하실에서 장여가 선 자리. 눈금 앞의 길을 막지 않는다.
const WAITING: Vec3 = Vec3::new(-98.4, 0.0, -22.2);

pub(crate) fn step(w: &mut World) {
    let room = w.room().unwrap_or(COURT);
    let calls = &mut w.level.floor_mut().fort.calls;
    calls.age += 1;
    if calls.room != room {
        calls.queue.clear();
    }
    if calls.queue.front().is_none_or(|l| calls.age > dwell(l)) {
        calls.queue.pop_front();
        calls.age = 0;
    }
    w.folk.retain(|s| s.who != Who::Jangyeo || room == CELLAR);
    if room == CELLAR && w.folk.is_empty() {
        w.folk.push(Stand { who: Who::Jangyeo, feet: AXIS[CELLAR] + WAITING, facing: Vec3::new(-0.6, 0.0, -0.8), pose: Pose::Rest, since: w.tick });
    }
    let bodies = || w.players.iter().flatten();
    let feet: Vec<Vec3> = bodies().filter(|p| p.active() && p.ground.is_some()).map(|p| p.pos - Vec3::Y * RADIUS).collect();
    let all = feet.len() == bodies().count();
    // 갈림에서 돈 각. 양수면 솟는 쪽이다.
    let turned: Vec<f32> = feet.iter().map(|f| (polar(RING, *f)[1] - super::ring::DOORS[0] + 180.0).rem_euclid(360.0) - 180.0).collect();
    if room == RING && all && turned.iter().all(|a| (super::ring::APART - 6.0..110.0).contains(&a.abs())) && (turned.len() == 1 || turned[0] * turned[1] < 0.0) && feet.iter().all(|f| f.x < super::ring::BRIDGE[0].x) {
        let one = w.players[0].is_some() == (turned[0] > 0.0);
        call(w, ACROSS[usize::from(!one)]);
    }
    let deep = |f: &Vec3| f.x < AXIS[CELLAR].x - 100.0;
    if w.story && room == CELLAR && w.talk.is_none() && !w.told.contains(&Scene::Cellar(3)) && let [Some(a), Some(b)] = &w.players {
        let inside = [a, b].map(|p| deep(&p.pos));
        if let Some(i) = (0..2).find(|&i| inside[i] && !inside[1 - i] && a.pos.distance(b.pos) > 14.0) {
            call(w, COME[i]);
        }
    }
    if !w.story || w.reveal.is_some() || !all || feet.iter().any(|f| f.distance(feet[0]) > 14.0) && room != MODEL {
        return;
    }
    let new = |w: &World, scene: Scene| !w.told.contains(&scene);
    let scene = if room == COURT && feet[0].distance(super::court::door().0) < 14.0 {
        Some(Scene::Enter(Place::Keep))
    } else if room == CELLAR && feet.iter().any(deep) {
        // 눈금이 먼저고 등이 다음이다. 줄과 들창의 차례는 가는 대로다.
        let back = !new(w, Scene::Cellar(3));
        let ready = |n: u8| n == 0 || !new(w, Scene::Cellar(if n > 1 { 1 } else { 0 }));
        (0..4).find(|&n| ready(n) && new(w, Scene::Cellar(n)) && feet.iter().any(|f| found(n, *f - AXIS[CELLAR], back))).map(Scene::Cellar)
    } else {
        let inside = |i: usize| w.players[i].as_ref().is_some_and(|p| seen(w, 2, p.pos - Vec3::Y * RADIUS));
        let tower = if room == MODEL { [(inside(0), 2), (inside(1), 4)].into_iter().find(|t| t.0).map(|t| t.1) } else { None };
        let twice = [2, 4].iter().any(|&n| !new(w, Scene::Sight(Place::Keep, n)));
        tower.filter(|_| !twice).or_else(|| [0, 1, 3].into_iter().find(|&n| seen(w, n, feet[0]))).map(|n| Scene::Sight(Place::Keep, n))
    };
    if let Some(scene) = scene.filter(|&s| new(w, s)) {
        w.tell(scene);
    }
}

impl World {
    /// 두 사람의 이름을 아는지. 지하실의 눈금 앞에서 밝혀진 다음부터 끝까지 그렇다.
    pub fn named(&self) -> bool {
        self.told.contains(&Scene::Cellar(0)) && !self.talk.as_ref().is_some_and(|t| t.scene == Scene::Cellar(0) && t.at() < NAMED)
    }

    /// 둘이 서로의 등을 차고 있는지. 1P가 모난 등, 2P가 둥근 등이다.
    pub fn swapped(&self) -> bool {
        self.told.contains(&Scene::Cellar(1)) && !self.talk.as_ref().is_some_and(|t| t.scene == Scene::Cellar(1) && t.at() <= HANDS)
    }

    /// 지금 화면 밑에 뜬 외침과 나온 뒤의 틱.
    pub fn call(&self) -> Option<(&'static Line, u32)> {
        let calls = &self.level.floor.as_ref()?.fort.calls;
        Some((*calls.queue.front()?, calls.age))
    }
}
