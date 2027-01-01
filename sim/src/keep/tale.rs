//! 새 4층의 이야기. 누가 무슨 말을 하는지와, 길에서 언제 말을 꺼내는지를 적는다. 말하는 법은 `docs/REMAKE.md`의 3장을 따른다. 지하실 전에는 이름도 햇수도 말하지 않는다.
//!
//! 틀은 `story.rs`에 있다: `Scene::Cellar`의 토막은 `told`에 남아 저장되고, 이름과 등의 주인은 거기서 되살린다(`World::named`, `World::swapped`).

use std::collections::VecDeque;

use glam::Vec3;

use super::cellar::{BACK, BEDS, CANVAS, HATCH, LANDING, OPENING, RAMP, WRECK, below, ramp};
use super::{ATTIC, AXIS, CELLAR, COURT, MODEL, RING, polar, shade};
use crate::castle::Place;
use crate::folk::{Pose, Stand, Who};
use crate::story::Speaker::{Gatekeeper, Greng, Lamp, One, Two};
use crate::story::{Line, Scene, cry, ease, say, tease, wonder};
use crate::camera::nearest;
use crate::{RADIUS, World};

pub(crate) const ENTER: &[Line] = &[
    say(Lamp, "그 밑은 오래 닫아 둔 데다. 돌아오너라."),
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

/// 지하실의 네 토막: 눈금, 등, 줄, 들창. 뒤의 둘은 혼자일 때 앞칸에서 두레박을 타고 먼저 올라가는 짝의 인사로, 2P와 1P의 차례다.
pub(crate) const CELLARS: [&[Line]; 6] = [
    &[
        say(Two, "키를 잰 자국이다. 한 해에 하나씩."),
        wonder(One, "맨 밑은 막내 키다. ...맨 위는 누구지."),
        cry(One, "...장여냐."),
        cry(Gatekeeper, "예. 늦었습니다, 버팀. 매듭. 일곱 해나 늦었습니다."),
        say(Two, "심부름 보낸 아이가 이만큼 컸다."),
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
    ],
    &[say(Two, "먼저 가라. 이 다리로는 두레박이 빠르다.")],
    &[say(One, "먼저 가라. 이 다리로는 두레박이 빠르다.")],
];
/// 이름이 밝혀지는 대사, 저마다 제 단추로 등을 내미는 대사, 그 뒤 아무 소리도 없는 틱, 아무도 누르지 않아도 건네는 틱.
const NAMED: usize = 3;
const HANDS: usize = 3;
pub(crate) const HUSH: u32 = 230;
pub(crate) const PATIENCE: u32 = 600;
/// 건넨 뒤의 침묵에서 두 등이 엇갈려 가는 틱의 처음과 끝, 허리에 거는 틱의 처음과 끝, 줄이 끊기는 틱. 부러지는 소리 셋이 나고 나면 땅에 닿는 소리는 끝내 없다.
const CROSS: [u32; 2] = [8, 44];
const HANG: [u32; 2] = [56, 80];
pub const SNAPS: u32 = 72;
/// 짝이 앞칸에서 두레박까지 걸어가 타는 틱과, 인사한 다음 올라가는 틱.
const BOARD: u32 = 130;
pub const RISE: u32 = 190;
/// 두레박 안에서 디디는 높이.
pub const TUB: f32 = 0.12;
/// 짝이 두레박까지 걸어가는 길. 나선의 난간이 끝난 데로 돌아든다.
const ABOARD: [Vec3; 4] = [Vec3::new(-52.3, 0.0, -22.6), Vec3::new(-51.3, 0.0, -26.4), Vec3::new(-52.0, 0.0, -30.6), Vec3::new(-54.0, TUB, -33.0)];

/// `n`째 대사가 이 사람 수에서 나오는지. 들창에서 짝을 옮긴 이야기는 혼자와 둘이 다르다.
pub(crate) fn fits(scene: Scene, n: usize, alone: bool) -> bool {
    match (scene, n) {
        (Scene::Cellar(3), 2) => !alone,
        (Scene::Cellar(3), 3) => alone,
        _ => true,
    }
}

/// 저마다의 단추를 따로 받는 대사인지.
pub(crate) fn hands(scene: Scene, line: usize) -> bool {
    (scene, line) == (Scene::Cellar(1), HANDS)
}

/// 키를 잰 판의 밑동의 가운데. 지하실의 남쪽 벽에 붙었다.
pub const MARKS: Vec3 = Vec3::new(-101.2, 0.0, -18.0);

/// `line`째 대사에서 얼굴 대신 비출 것. 지하실의 것은 `frame`에 있다.
pub(crate) fn look(scene: Scene, line: usize) -> Option<crate::tale::Look> {
    match (scene, line) {
        (Scene::Sight(Place::Keep, 0), 0) => Some((super::spot(ATTIC, super::attic::HOLE[1], super::attic::HOLE[0], super::attic::FLOOR + 2.0), Some([22.0, 0.3, 1.2]))),
        // 비계의 단마다 감긴 실까지, 남탑의 세 단이 한 화면에 든다.
        (Scene::Sight(Place::Keep, 2 | 4), 0 | 2) => Some((super::model::HEART + Vec3::new(12.0, 8.6, 22.2), Some([19.0, 0.25, 0.1]))),
        (Scene::Sight(Place::Keep, 1), 0) => Some((super::ring::CASTLE + Vec3::Y * 12.0, None)),
        _ => None,
    }
}

// --- 지하실의 네 토막 ---------------------------------------------------------------
// 말하는 동안에는 규칙이 멈추므로, 사람을 세우고 물건을 움직이는 일을 `perform`이 틱마다 한다.

/// 대사 앞에 말없이 일이 벌어지는 틱: 눈금을 훑고, 장여가 맨 윗눈금 밑에 서고, 천이 흘러내리고, 무릎이 꺾이고, 줄을 보고, 들창을 민다.
pub(crate) fn beat(scene: Scene, line: usize) -> Option<u32> {
    if scene == Scene::Supper {
        return Some(super::supper::beat(line));
    }
    let Scene::Cellar(n) = scene else { return None };
    Some(match (n, line) {
        (0, 0) => 60,
        (0, 2) => 170,
        (1, 0) => 100,
        (1, 2) => 80,
        (2, 0) => 50,
        (3, 0) => 120,
        (4 | 5, 0) => BOARD,
        _ => 0,
    })
}

/// 짜 둔 컷. 눈과 보는 데의 처음과 끝, 렌즈, 움직이는 틱이고, 자리는 밑둥의 축에서 잰다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Frame {
    pub eye: [Vec3; 2],
    pub look: [Vec3; 2],
    pub lens: [f32; 2],
    pub all: u32,
}

/// 이 대사에서 얼굴 대신, 또는 얼굴을 담아 보는 컷. 없으면 말하는 이를 여느 때처럼 비춘다.
pub(crate) fn frame(scene: Scene, line: usize, waiting: bool) -> Option<Frame> {
    let v = Vec3::new;
    let cut = |eye: [Vec3; 2], look: [Vec3; 2], lens: [f32; 2], all: u32| Some(Frame { eye, look, lens, all });
    let Scene::Cellar(n) = scene else { return None };
    match (n, line, waiting) {
        // 앞칸에 남은 사람의 어깨 너머로, 짝이 두레박에 타고 올라가는 것을 본다.
        (4 | 5, 0, _) => cut([v(-50.4, 1.9, -19.4), v(-50.6, 1.8, -19.8)], [v(-53.2, 1.1, -30.0), v(-53.6, 1.2, -33.0)], [44.0, 36.0], 130),
        (4 | 5, ..) => cut([v(-50.6, 1.8, -19.8), v(-51.2, 1.3, -21.6)], [v(-53.6, 1.2, -33.0), v(-54.0, 4.9, -33.0)], [36.0, 40.0], RISE),
        // 맨 밑의 눈금에서 맨 위의 눈금까지 훑어 오른다.
        (0, 0 | 1, _) => cut([v(-102.0, 1.15, -19.9), v(-101.7, 1.35, -19.9)], [v(-101.2, 0.75, -18.1), v(-101.2, 1.22, -18.1)], [40.0, 36.0], 260),
        // 문지기가 걸어와 판을 등지고 맨 윗눈금 밑에 서고, 1P가 그 줄기에 꽃을 맞춘다.
        (0, 2, true) => cut([v(-102.35, 1.25, -21.0), v(-102.45, 1.15, -20.4)], [v(-101.2, 0.95, -19.0), v(-101.25, 0.95, -18.95)], [52.0, 42.0], 150),
        // 천이 흘러내리고, 불 켜진 침상이 드러난다.
        (1, 0, true) => cut([v(-100.3, 1.7, -24.0), v(-101.3, 1.6, -23.7)], [v(-106.4, 1.1, -20.4), v(-106.5, 0.9, -19.8)], [56.0, 50.0], 100),
        // 못 둘과 그을음 둘을 하나씩 짚는다.
        (1, 0 | 1, _) => cut([v(-105.3, 1.55, -21.3), v(-107.3, 1.55, -21.3)], [v(BEDS[0], 1.35, -18.1), v(BEDS[1], 1.35, -18.1)], [44.0; 2], 260),
        (1, 2, _) => cut([v(-104.9, 0.9, -25.6), v(-105.3, 0.85, -25.0)], [v(-106.5, 0.8, -22.1); 2], [44.0, 40.0], 80),
        // 마주 선 둘과 그 사이의 두 등.
        (1, HANDS, _) | (1, 4, true) => cut([v(-106.5, 1.3, -26.4), v(-106.5, 1.2, -25.3)], [v(-106.5, 1.0, -23.0); 2], [40.0, 38.0], 420),
        // 세 단에 감긴 줄을 하나씩 지나, 끊긴 끝에서 멎는다.
        (2, 0 | 1, _) => cut([v(-105.3, 1.6, -31.7), v(-108.0, 1.6, -31.7)], [v(-105.6, 1.0, WRECK[2]), v(-108.0, 1.5, WRECK[2])], [44.0, 40.0], 300),
        // 비탈 위에 모인 셋이 널문을 민다.
        (3, 0, true) => cut([v(-112.3, 4.35, -22.9), v(-112.3, 4.4, -22.5)], [v(-112.3, 5.85, -20.3), v(-112.3, 6.1, -20.3)], [62.0, 54.0], 120),
        // 틈으로 내다본 마을. 들린 널문의 끝이 위를, 돌테와 장작이 아래를 가린다.
        (3, 0 | 1, _) => cut([v(-112.15, 6.5, -20.65), v(-112.1, 6.52, -20.68)], [v(-101.2, 7.1, -24.0), v(-101.2, 6.9, -23.9)], [42.0, 28.0], 420),
        // 비탈은 좁아서 장여는 두 사람의 앞에서 내려다보고, 두 사람은 밑에서 올려다본다.
        (3, 2 | 5, _) => cut([v(-112.75, 4.45, -21.6), v(-112.7, 4.4, -21.8)], [v(-112.3, 3.75, -23.4); 2], [44.0, 40.0], 420),
        (3, _, _) => cut([v(-112.9, 4.7, -25.0), v(-112.8, 4.75, -24.6)], [v(-112.2, 4.95, -20.8); 2], [48.0, 44.0], 420),
        _ => None,
    }
}

/// 두 사람이 설 자리와 바라볼 데.
fn marks(n: u8, line: usize) -> ([Vec3; 2], [Vec3; 2]) {
    let (v, c) = (Vec3::new, AXIS[CELLAR]);
    match (n, line) {
        (0, 0 | 1 | 3..) => ([v(-102.0, 0.0, -21.2), v(-100.5, 0.0, -21.4)], [MARKS; 2]),
        // 1P는 문지기의 손에 닿는 데까지 다가선다.
        (0, _) => ([v(-101.2, 0.0, -19.32), v(-100.5, 0.0, -21.4)], [MARKS; 2]),
        (1, ..HANDS) => ([v(-105.8, 0.0, -22.3), v(-107.3, 0.0, -22.2)], [v(BEDS[0], 0.0, -18.0), v(BEDS[1], 0.0, -18.0)]),
        (1, _) => ([v(-105.85, 0.0, -23.0), v(-107.15, 0.0, -23.0)], [v(-107.15, 0.0, -23.0), v(-105.85, 0.0, -23.0)]),
        (2, _) => ([v(-106.0, 0.0, -30.4), v(-107.5, 0.0, -30.2)], [v(-106.4, 0.0, WRECK[2]), v(-107.2, 0.0, WRECK[2])]),
        (4.., _) => ([v(-52.6, 0.0, -22.2); 2], [v(-54.0, 0.0, -33.0); 2]),
        (_, 0 | 1) => ([v(-112.75, LANDING, -20.1), v(-111.8, LANDING, -21.0)], [HATCH + Vec3::X * 2.0; 2]),
        _ => ([v(-112.75, LANDING, -21.0), ramp(-21.7) - c + v(0.5, 0.0, 0.0)], [v(-112.4, 0.0, -25.0); 2]),
    }
}

/// 장여가 설 자리와 바라볼 데.
fn post(n: u8, line: usize) -> (Vec3, Vec3) {
    let v = Vec3::new;
    match (n, line) {
        (0, 0 | 1) => (WAITING, MARKS),
        (0, _) => (v(MARKS.x, 0.0, -18.5), v(-101.2, 0.0, -21.4)),
        (1, _) => (v(-104.2, 0.0, -21.9), v(-106.5, 0.0, -22.8)),
        (2, _) => (v(-104.5, 0.0, -30.6), v(-106.8, 0.0, -31.4)),
        _ => (ramp(-23.4) - AXIS[CELLAR], v(-112.2, 0.0, -20.5)),
    }
}

/// `from`에서 `to`로 한 틱에 `by`까지만 다가간다.
fn toward(from: Vec3, to: Vec3, by: f32) -> Vec3 {
    from + (to - from).clamp_length_max(by)
}

/// 장여를 `feet`으로 옮기고, 멎어 있으면 `pose`로 `look`을 보게 한다.
fn send(w: &mut World, feet: Vec3, look: Vec3, pose: Pose) {
    let tick = w.tick;
    let Some(s) = w.folk.iter_mut().find(|s| s.who == Who::Jangyeo) else { return };
    let moved = (feet - s.feet).with_y(0.0);
    let pose = if moved.length() > 0.002 { Pose::Walk } else { pose };
    let way = if pose == Pose::Walk { moved } else { (look - feet).with_y(0.0) };
    (s.feet, s.facing) = (feet, way.normalize_or(s.facing));
    if s.pose != pose {
        (s.pose, s.since) = (pose, tick);
    }
}

/// 지하실의 토막을 말하는 동안 틱마다 부른다. 사람을 제자리에 세우고, 천과 들창과 등과 장여를 움직인다.
/// 짝이 도중에 나가면 그 몸은 `shade`로 남아 제 몫을 마저 하고, 들어오면 그 자리에 선다.
pub(crate) fn perform(w: &mut World) {
    if let Some(feet) = w.hoisted() {
        // 빗장 문의 틱은 놀이에서만 흐른다.
        return part(w, feet);
    }
    let Some(talk) = w.talk.as_ref().filter(|t| !t.over()) else { return };
    let Scene::Cellar(n) = talk.scene else { return };
    let asleep = w.sleeper().is_some();
    let (line, waiting, offers, speaker) = (talk.at(), talk.wait > 0, talk.offers(), talk.line().who);
    let left = talk.wait;
    let c = AXIS[CELLAR];
    let (feet, looks) = marks(n, line);
    let mut cut = false;
    for i in 0..2 {
        let (at, way) = (c + feet[i], (looks[i] - feet[i]).with_y(0.0).normalize());
        let Some(p) = &mut w.players[i] else {
            // 침상에 누운 제 몸 곁에서는 그림자가 스러진다.
            if n == 1 && asleep {
                w.level.floor_mut().fort.shade = None;
            } else {
                shade(w, at, way, Pose::Rest);
            }
            continue;
        };
        if !p.active() || (p.pos - Vec3::Y * RADIUS).distance(at) > 0.3 {
            if !p.active() {
                p.leave_bubble();
                w.heroes[i].recover();
            }
            p.seat(at + Vec3::Y * RADIUS, way);
            cut = true;
        }
        (p.facing, p.ground) = (way, Some(Vec3::Y));
    }
    if cut {
        w.cut_cameras();
    }
    let works = &mut w.level.floor_mut().fort.cellar;
    super::cellar::run(works);
    match n {
        1 if works.veil == 0 => works.veil = 1,
        // 웅크렸다가 어깨로 민다.
        3 if works.hatch == 0 && (!waiting || left < 80) => works.hatch = 1,
        _ => {}
    }
    for i in 0..2 {
        works.gave[i] = if offers.is_some_and(|g| g[i]) { works.gave[i] + 1 } else { 0 };
    }
    let (goal, look) = post(n, line);
    let from = w.folk.iter().find(|s| s.who == Who::Jangyeo).map_or(c + goal, |s| s.feet);
    // 다른 토막에서 온 길은 화면이 잘리는 사이에 건넌다.
    let feet = if from.distance(c + goal) > 4.0 { c + goal } else { toward(from, c + goal, 0.026) };
    let pose = if speaker == Gatekeeper && !waiting { Pose::Talk } else if (n, line, waiting) == (0, 2, true) && left < 80 { Pose::Offer } else { Pose::Look };
    send(w, feet, c + look, pose);
}

/// 앞칸의 사람은 그 자리에 서서, 두레박에 타고 올라가는 짝(`feet`)을 본다.
fn part(w: &mut World, feet: Vec3) {
    let c = AXIS[CELLAR];
    let ([at, _], [look, _]) = marks(4, 0);
    let way = (look - at).normalize();
    let Some(p) = w.players.iter_mut().flatten().next() else { return };
    let moved = (p.pos - Vec3::Y * RADIUS).distance(c + at) > 0.3;
    if moved {
        p.seat(c + at + Vec3::Y * RADIUS, way);
    }
    (p.facing, p.ground) = (way, Some(Vec3::Y));
    if moved {
        w.cut_cameras();
    }
    let aboard = feet.distance(c + ABOARD[3]) < 0.02 || feet.y > c.y + TUB;
    let leg = nearest(&ABOARD, feet - c).0;
    let facing = if aboard { -way } else { (ABOARD[leg + 1] - ABOARD[leg]).with_y(0.0).normalize() };
    shade(w, feet, facing, if aboard { Pose::Rest } else { Pose::Walk });
}

/// 들창을 본 다음에는 장여가 등을 들고 앞서간다. 사람보다 조금 앞에서 걷고, 문 앞에 닿으면 석회를 깬다. 문이 열리면 옆으로 비켜선다.
fn lead(w: &mut World) {
    let road = &BACK[0][0];
    let far = |p: Vec3| {
        let (n, at) = nearest(road, p);
        road[..=n].windows(2).map(|l| l[0].distance(l[1])).sum::<f32>() + road[n].distance(at)
    };
    let along = |mut s: f32| {
        for l in road.windows(2) {
            let leg = l[0].distance(l[1]);
            if s <= leg {
                return l[0].lerp(l[1], s / leg);
            }
            s -= leg;
        }
        road[road.len() - 1]
    };
    let Some(from) = w.folk.iter().find(|s| s.who == Who::Jangyeo).map(|s| s.feet) else { return };
    let c = AXIS[CELLAR];
    let pry = w.level.floor_mut().fort.cellar.pry;
    let door = c + DOORSTEP;
    if pry >= super::cellar::OPENED || from.distance(door) < 3.2 {
        let (goal, look, pose) = if pry >= super::cellar::PRIED + 10 { (c + ASIDE, c + DOORSTEP - Vec3::Z * 3.0, Pose::Look) } else { (door, door + Vec3::Z, Pose::Pull) };
        let feet = if from.distance(goal) > 6.0 { goal } else { toward(from, goal, 0.05) };
        return send(w, feet, look, pose);
    }
    let first = w.players.iter().flatten().map(|p| far(p.pos - Vec3::Y * RADIUS)).fold(0.0, f32::max);
    let own = far(from);
    let next = (own + if own - first < 9.0 { 0.15 } else { 0.02 }).max(first + 2.0).min(own + 0.3).min(far(door));
    // 비탈에서 내려올 때는 길로 먼저 들어선다.
    let at = along(next);
    send(w, toward(from, at, 0.3), at, Pose::Look);
}

/// 장여가 빗장 앞에서 설 자리와, 문이 열린 뒤 비켜설 자리.
const DOORSTEP: Vec3 = Vec3::new(-48.0, 0.0, -16.75);
const ASIDE: Vec3 = Vec3::new(-50.6, 0.0, -17.2);

/// 앞서간 장여가 빗장 앞에 섰는지.
pub(super) fn arrived(w: &World) -> bool {
    w.folk.iter().any(|s| s.who == Who::Jangyeo && s.feet.distance(AXIS[CELLAR] + DOORSTEP) < 0.1)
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
    let calls = &mut w.level.floor_mut().calls;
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

/// 지하실의 `n`째 토막을 볼 자리인지. 뛰거나 대시로 지나친 것도 그다음에 내려선 데서 나온다.
fn found(n: u8, off: Vec3) -> bool {
    match n {
        0 => off.x < -100.0,
        // 손이 천에 닿는 데다.
        1 => off.x < CANVAS + 0.4 && off.z > OPENING[0] && off.z < OPENING[1] || off.x < CANVAS - 0.2,
        2 => off.x < CANVAS && (off.z < -28.6 || off.x < RAMP[0] + RAMP[1]),
        _ => below(off + AXIS[CELLAR]),
    }
}

/// 굴을 나와 빗장 앞칸에 들어선 자리인지.
fn hall(off: Vec3) -> bool {
    let [[_, east], [north, south]] = super::cellar::HALLWAY;
    off.y < 1.0 && off.x > -54.4 && off.x < east && off.z > north && off.z < south
}

/// 볼 것 앞에서 짝을 기다리는 몫. 가만히 선 짝이면 3초, 움직이는 짝이면 15초다.
const FETCH: u32 = 900;

/// 지하실에서 장여가 기다리는 자리. 눈금 곁이고, 길을 막지 않는다.
const WAITING: Vec3 = Vec3::new(-98.9, 0.0, -19.3);

/// 외친 말의 차례를 한 틱 넘긴다. 새 층들이 함께 쓴다.
pub(crate) fn speak(w: &mut World) {
    let room = w.room().unwrap_or(COURT);
    let calls = &mut w.level.floor_mut().calls;
    calls.age += 1;
    if calls.room != room {
        calls.queue.clear();
    }
    if calls.queue.front().is_none_or(|l| calls.age > dwell(l)) {
        calls.queue.pop_front();
        calls.age = 0;
    }
}

pub(crate) fn step(w: &mut World) {
    speak(w);
    let room = w.room().unwrap_or(COURT);
    w.folk.retain(|s| s.who != Who::Jangyeo || room == CELLAR);
    if room == CELLAR && w.folk.is_empty() {
        // 이어 하면 하던 데서 기다린다.
        let done = (0..4).take_while(|&n| w.told.contains(&Scene::Cellar(n))).count() as u8;
        let feet = AXIS[CELLAR] + match done { 0 => WAITING, 4 => ASIDE, n => post(n - 1, 9).0 };
        w.folk.push(Stand { who: Who::Jangyeo, feet, facing: Vec3::new(-0.6, 0.0, -0.8), pose: Pose::Rest, since: w.tick });
    }
    if room == CELLAR {
        wander(w);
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
    let new = |w: &World, scene: Scene| !w.told.contains(&scene);
    let apart = !all || feet.iter().any(|f| f.distance(feet[0]) > 14.0);
    // 눈금, 등, 줄, 들창의 차례는 바뀌지 않는다.
    let piece = (0..4).find(|&n| new(w, Scene::Cellar(n))).filter(|&n| room == CELLAR && feet.iter().any(|f| deep(f) && found(n, *f - AXIS[CELLAR])));
    // 볼 것 앞에 선 사람을 짝이 오래 기다리게 하면 그대로 시작한다. `perform`이 짝을 데려온다. 오고 있는 짝은 더 기다린다.
    let idle = w.players.iter().flatten().filter(|p| !deep(&p.pos)).all(|p| p.speed() < 0.5);
    let lone = if apart && piece.is_some() && w.story { w.level.floor_mut().fort.cellar.lone + if idle { 5 } else { 1 } } else { 0 };
    w.level.floor_mut().fort.cellar.lone = lone;
    let fetched = lone > FETCH;
    if !w.story || w.reveal.is_some() || apart && room != MODEL && !fetched || !all && !fetched {
        return;
    }
    let scene = if room == COURT && feet[0].distance(super::court::door().0) < 14.0 {
        Some(Scene::Enter(Place::Keep))
    } else if let Some(n) = piece {
        Some(Scene::Cellar(n))
    } else if room == CELLAR && w.solo() && w.fleshed() && w.level.floor_mut().fort.cellar.back && feet.iter().any(|f| hall(*f - AXIS[CELLAR])) {
        // 앞칸까지 함께 걸어온 짝은 두레박을 타고 먼저 올라간다.
        Some(Scene::Cellar(if w.players[0].is_some() { 4 } else { 5 }))
    } else if room == CELLAR && feet.iter().any(deep) {
        None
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

/// 걷는 동안의 장여와, 혼자일 때 곁에서 걷는 짝.
fn wander(w: &mut World) {
    let c = AXIS[CELLAR];
    if w.level.floor_mut().fort.cellar.back {
        lead(w);
    } else if let Some(s) = w.folk.iter().find(|s| s.who == Who::Jangyeo).copied() {
        send(w, s.feet, s.feet + s.facing, Pose::Look);
    }
    let Some(p) = w.players.iter().flatten().next().filter(|p| w.solo() && (w.fleshed() || w.parted() || p.pos.x < c.x - 98.0)) else { return };
    let (feet, facing, slow) = (p.pos - Vec3::Y * RADIUS, p.facing, p.speed() < 0.5);
    let to = nearest(super::roads(w.level.floor.as_ref().expect("층 안이다"), CELLAR)[0][0].as_slice(), feet + facing * 0.9).1 + facing.cross(Vec3::Y) * -0.95;
    let shut = w.level.floor_mut().fort.cellar.pry < super::cellar::OPENED && to.x > c.x - 52.0;
    let to = if shut { to.with_z(to.z.min(c.z - 17.0)) } else { to };
    let from = w.level.floor_mut().fort.cellar.mate.filter(|m| m.distance(to) < 6.0).unwrap_or(to);
    let next = toward(from, to, (from.distance(to) * 0.12).clamp(0.11, 0.3));
    let ground = w.level.ground_below(next.with_y(next.y.max(feet.y) + 1.0)).map_or(next, |g| next.with_y(next.y.max(feet.y) + 1.0 - g.dist));
    w.level.floor_mut().fort.cellar.mate = Some(ground);
    let moved = (next - from).with_y(0.0);
    let (way, pose) = if moved.length() > 0.01 { (moved.normalize(), Pose::Walk) } else if slow { (facing, Pose::Look) } else { (facing, Pose::Walk) };
    shade(w, ground, way, pose);
}

impl World {
    /// 들창의 틈으로 마을을 내다보는 화면인지.
    pub fn peering(&self) -> bool {
        self.talk.as_ref().is_some_and(|t| t.scene == Scene::Cellar(3) && t.at() < 2 && t.wait == 0)
    }

    /// 두 사람의 이름을 아는지. 지하실의 눈금 앞에서 밝혀진 다음부터 끝까지 그렇다.
    pub fn named(&self) -> bool {
        self.told.contains(&Scene::Cellar(0)) && !self.talk.as_ref().is_some_and(|t| t.scene == Scene::Cellar(0) && t.at() < NAMED)
    }

    /// 둘이 서로의 등을 차고 있는지. 1P가 모난 등, 2P가 둥근 등이다.
    pub fn swapped(&self) -> bool {
        self.told.contains(&Scene::Cellar(1)) && !self.talk.as_ref().is_some_and(|t| t.scene == Scene::Cellar(1) && t.at() <= HANDS)
    }

    /// 혼자일 때 두레박에 오르는 짝의 발. 걸어가 타고, 인사하고, 줄에 매달려 올라간다.
    pub fn hoisted(&self) -> Option<Vec3> {
        let talk = self.talk.as_ref().filter(|t| matches!(t.scene, Scene::Cellar(4 | 5)))?;
        if talk.over() {
            let t = (RISE - talk.wait.min(RISE)) as f32;
            // 매듭을 풀고 한 번 당겨 본 다음 오른다.
            return Some(AXIS[CELLAR] + ABOARD[3] + Vec3::Y * 0.00032 * (t - 24.0).max(0.0).powi(2));
        }
        let long: f32 = ABOARD.windows(2).map(|l| l[0].distance(l[1])).sum();
        let mut left = long * (1.0 - talk.wait as f32 / BOARD as f32);
        for l in ABOARD.windows(2) {
            let leg = l[0].distance(l[1]);
            if left <= leg {
                return Some(AXIS[CELLAR] + l[0].lerp(l[1], left / leg));
            }
            left -= leg;
        }
        Some(AXIS[CELLAR] + ABOARD[3])
    }

    /// 혼자일 때 짝이 두레박을 타고 먼저 올라갔는지.
    pub fn parted(&self) -> bool {
        self.hoisted().is_none() && [4, 5].iter().any(|&n| self.told.contains(&Scene::Cellar(n)))
    }

    /// 혼자일 때 지하실의 짝이 그림자가 아니라 제 몸으로 있는지. 등을 받으려 일어난 다음부터 두레박을 탈 때까지이고, 둘이 듣다 하나가 나간 토막에서는 끝까지다.
    pub fn fleshed(&self) -> bool {
        let woken = self.told.contains(&Scene::Cellar(1)) && !self.talk.as_ref().is_some_and(|t| t.scene == Scene::Cellar(1) && t.at() < HANDS);
        let left = self.talk.as_ref().is_some_and(|t| matches!(t.scene, Scene::Cellar(_)) && !t.alone());
        // 꼭대기에는 둘이 함께 오른다.
        if self.place() == Place::Summit {
            return true;
        }
        if self.place() == Place::Well {
            // 마당의 상에 앉은 짝은 지하실에서 깨어나 먼저 올라온 그 사람이다.
            return self.party.cleared.contains(&Place::Keep);
        }
        self.room() == Some(CELLAR) && (left || woken) && !self.parted()
    }

    /// 혼자일 때 제 침상에 아직 누워 있는 짝.
    pub fn sleeper(&self) -> Option<usize> {
        let i = self.players.iter().position(Option::is_none).filter(|_| self.room() == Some(CELLAR) && self.solo())?;
        let woken = self.told.contains(&Scene::Cellar(1)) && !self.talk.as_ref().is_some_and(|t| t.scene == Scene::Cellar(1) && t.at() < HANDS);
        (!woken && !self.fleshed()).then_some(i)
    }

    /// 등을 건네는 동안 저마다 제 등을 내민 몫(0..1)과, 두 등이 상대에게 건너간 몫(0..1). 허리에 도로 걸면 `None`이다.
    pub fn passing(&self) -> Option<([f32; 2], f32)> {
        let talk = self.talk.as_ref().filter(|t| t.scene == Scene::Cellar(1))?;
        let part = |now: u32, [from, to]: [u32; 2]| crate::camera::smooth((now.saturating_sub(from) as f32 / (to - from) as f32).min(1.0));
        if talk.at() == HANDS {
            let gave = self.level.floor.as_ref()?.fort.cellar.gave;
            return Some((gave.map(|t| part(t, [0, 24])), 0.0));
        }
        let now = self.quiet()?;
        (now < HANG[1]).then(|| ([1.0 - part(now, HANG); 2], part(now, CROSS)))
    }

    /// 등을 건넨 뒤 이어지는 침묵에서 흐른 틱.
    pub fn quiet(&self) -> Option<u32> {
        self.talk.as_ref().filter(|t| t.scene == Scene::Cellar(1) && t.at() == HANDS + 1 && t.wait > 0).map(|t| HUSH - t.wait)
    }

    /// 그날을 떠올리다 두 등이 꺼질 듯 흔들리고 무릎이 꺾인 동안 흐른 틱.
    pub fn faltering(&self) -> Option<u32> {
        let talk = self.talk.as_ref().filter(|t| t.scene == Scene::Cellar(1) && t.at() == 2)?;
        Some(80 - talk.wait + talk.age)
    }

    /// 지금 화면 밑에 뜬 외침과 나온 뒤의 틱.
    pub fn call(&self) -> Option<(&'static Line, u32)> {
        let calls = &self.level.floor.as_ref()?.calls;
        Some((*calls.queue.front()?, calls.age))
    }
}
