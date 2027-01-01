//! 끝 층의 말. 말하는 법은 `docs/REMAKE.md`의 3장을 따른다. 쥐고 떼는 동안에는 아무도 말하지 않는다. 2P는 서기에게 말하지 않는다.

use glam::Vec3;

use super::{CRANE, DECK, DOWN, SPANS, feet, polar, ramp, spot, stair};
use crate::castle::Place;
use crate::keep::tale::{Frame, call, speak};
use crate::story::Speaker::{Boss, Byeotnwi, Gatekeeper, One, Seogi, Two};
use crate::story::{Line, Scene, cry, ease, say, wonder};
use crate::World;

const SPARK: crate::story::Speaker = Boss(Place::Crystal);

pub(crate) const ENTER: &[Line] = &[
    ease(SPARK, "왔구려. 껴입은 것은 여기 벗어 두었소."),
    say(Two, "가벼운 것은 떨어진다고 하셨습니다."),
    say(SPARK, "지금도 무섭소. 그러니 천천히 감아 주시오."),
];

/// 줄을 꿰고 나서, 서기의 창가, 아래 문.
pub(crate) const SIGHTS: [&[Line]; 3] = [
    &[wonder(SPARK, "무겁소?"), say(One, "무겁다. 같이 들자.")],
    &[wonder(Seogi, "식었어요. 일곱 해 동안 한 번도 안 식었는데."), wonder(Seogi, "...들리세요? 아랫집 아이예요. 물을 달래요.")],
    &[ease(Gatekeeper, "다녀오십시오.")],
];
pub(crate) const END: Scene = Scene::Sight(Place::Summit, 2);

/// 두 줄 앞에서 서로에게 하는 부탁. 둘일 때, 혼자 1P일 때, 혼자 2P일 때다. 혼자면 짝이 먼저 제 입으로 부탁한다.
pub(crate) const ASKS: [&[Line]; 3] = [
    &[
        say(One, "여기서 놓으면 끝이다. 너는 어떠냐."),
        say(Two, "살고 싶다. 그래도 놓겠다. 이번에는 알고 놓는다."),
        say(One, "나도 그렇다."),
        ease(Two, "내 등을 덮어 다오."),
        ease(One, "내 것도 부탁한다."),
    ],
    &pleas(Two, One),
    &pleas(One, Two),
];

const fn pleas(mate: crate::story::Speaker, me: crate::story::Speaker) -> [Line; 4] {
    [
        say(mate, "내 등은 네가 덮어 다오. 내가 하는 부탁이다."),
        wonder(me, "정말이냐."),
        say(mate, "그날은 서로 묻지 않았다. 이번에는 내가 먼저 말한다."),
        cry(me, "...알았다. 내 것도 부탁한다."),
    ]
}

/// 놀이를 멈추지 않는 외침.
const TIER: &[Line] = &[say(Two, "여기서도 한 번 받아 줬다."), say(One, "세 번 다 네가 먼저 줄을 잡았다.")];
pub(crate) const SWAYS: &[Line] = &[say(Two, "흔들린다. 함께 쥐면 멎는다.")];
/// 먼저 손을 뗀 사람의 짝이 한다.
pub(crate) const AGAIN: [&[Line]; 2] = [&[ease(One, "괜찮다. 다시 잡자.")], &[ease(Two, "괜찮다. 다시 잡자.")]];
pub(crate) const SEVEN: &[Line] = &[say(Two, "일곱 번이다."), ease(One, "그래. 다 셌다.")];
/// 창가의 식구를 지나며: 너새, 그렝이, 볕뉘.
const WINDOWS: [&[Line]; 3] = [
    &[ease(Boss(Place::Roof), "들리냐. 저 사자 놈, 한 박자 늦었어."), say(One, "맞는 박자입니다.")],
    &[wonder(Two, "주무십니까."), ease(One, "두고 가자. 볕이 좋다.")],
    &[ease(Byeotnwi, "손 다오. 이 손은 이제 줄은 못 쥔다. 숟가락은 쥔다."), say(One, "그거면 됩니다.")],
];

/// 다시 오르면 처음부터 묻고 답하는 말인지. 이름이 올라가기 시작하면 잊는다.
pub(crate) fn fades(scene: Scene) -> bool {
    matches!(scene, Scene::Enter(Place::Summit) | Scene::Sight(Place::Summit, _) | Scene::Ask(_))
}

/// 이름을 끝까지 본 표. 다시 오른 사람은 이름을 넘길 수 있다. 저장에 남는다.
const SEEN: Scene = Scene::Won(Place::Summit);
/// 이름이 다 오른 뒤 어두워지는 틱.
pub const FADE: u32 = 60;

impl World {
    pub fn credited(&self) -> bool {
        self.told.contains(&SEEN)
    }

    /// 남은 이름을 건너뛰고 어두워진다. 처음에는 끝까지 본다.
    pub fn hasten(&mut self) {
        if self.place() == Place::Summit && self.credited() && self.menu.is_none() {
            let now = self.tick - self.entered;
            self.finished = self.finished.map(|t| t.min(now.saturating_sub(super::CREDITS - FADE)));
        }
    }

    /// 이름이 다 올라갔으면, 시작 화면에서 이어 할 기록. 마지막으로 오르기 전의 마당이다.
    pub fn close(&mut self) -> Option<crate::save::Save> {
        let time = self.finished.filter(|_| self.place() == Place::Summit)?;
        if self.tick - self.entered < time + super::CREDITS {
            return None;
        }
        if !self.credited() {
            self.told.push(SEEN);
        }
        Some(self.save())
    }
}

/// 말하는 얼굴 대신 비추는 것. 반짝은 몸이 없어 바구니의 돌을 보고, 부탁은 마주 선 둘을 돌 너머에서 본다.
pub(crate) fn frame(scene: Scene, line: usize) -> Option<Frame> {
    let at = |r: f32, a: f32, y: f32| spot(CRANE, r, a, y);
    let cut = |eye: [Vec3; 2], look: Vec3, lens: [f32; 2], all: u32| Some(Frame { eye, look: [look; 2], lens, all });
    match (scene, line) {
        // 벽 밑의 벗은 돌과 바구니에 담긴 돌.
        (Scene::Enter(Place::Summit), 0) => cut([at(16.9, 226.0, 2.2), at(16.6, 230.0, 2.0)], at(14.6, 249.0, 0.5), [52.0, 48.0], 300),
        (Scene::Enter(Place::Summit), 2) => cut([at(13.6, 238.0, 1.9), at(13.9, 240.0, 1.8)], at(15.9, 252.0, 0.8), [46.0, 42.0], 300),
        // 마루에서 내려다본 바구니.
        (Scene::Sight(Place::Summit, 0), 0) => cut([at(17.6, 262.0, 9.0), at(17.2, 260.0, 7.0)], at(15.9, 252.0, 1.0), [46.0, 42.0], 200),
        (Scene::Ask(_), 0..3) => cut([at(5.0, 78.0, DECK + 3.5), at(4.3, 76.0, DECK + 3.2)], at(1.6, 252.0, DECK - 0.1), [46.0, 42.0], 900),
        // 장여의 얼굴과 그 옆의 문.
        (END, _) => {
            let at = |r: f32, a: f32, y: f32| spot(DOWN, r, a, y);
            cut([at(6.9, 107.0, 1.8), at(7.3, 106.0, 1.7)], at(10.6, 95.0, 1.0), [46.0, 42.0], 300)
        }
        // 등을 부탁할 때는 허리의 등까지 다가간다.
        (Scene::Ask(_), _) => cut([at(3.4, 72.0, DECK + 2.9), at(3.0, 72.0, DECK + 2.7)], at(1.8, 252.0, DECK + 0.1), [44.0, 40.0], 600),
        _ => None,
    }
}

/// 두 줄 앞에 모였다. 다시 온 사람에게도 다시 묻는다.
pub(super) fn ask(w: &mut World) {
    let n = if !w.solo() { 0 } else if w.players[0].is_some() { 1 } else { 2 };
    w.told.retain(|s| !matches!(s, Scene::Ask(_)));
    w.tell(Scene::Ask(n));
}

/// 이미 들은 말이어도 다시 한다.
pub(super) fn again(w: &mut World, scene: Scene) {
    w.told.retain(|s| *s != scene);
    w.tell(scene);
}

pub(crate) fn step(w: &mut World) {
    speak(w);
    let Some(room) = w.room() else { return };
    // 방을 옮겼으면 그 방의 사람들을 다시 세운다.
    let inside = |p: Vec3| (SPANS[room][0]..SPANS[room][1]).contains(&p.x);
    if w.folk.is_empty() || w.folk.iter().any(|s| !inside(s.feet)) {
        w.folk = if room == DOWN { stair::stands(w.tick) } else { vec![] };
    }
    let at: Vec<Vec3> = w.players.iter().flatten().filter(|p| p.active() && p.ground.is_some()).map(feet).collect();
    if at.is_empty() || at.len() < w.players.iter().flatten().count() {
        return;
    }
    let any = |here: &dyn Fn(Vec3) -> bool| at.iter().any(|f| here(*f));
    if room == CRANE {
        // 방을 한 번 훑어본 다음, 바구니와 벗어 둔 돌의 앞에서 말을 건다.
        if w.reveal.is_none() && any(&|f| f.y < 1.0 && f.distance(spot(CRANE, 14.2, 246.0, 0.0)) < 4.5) {
            w.tell(Scene::Enter(Place::Summit));
        }
        if any(&|f| (f.y - ramp::TIERS[1]).abs() < 0.3) {
            call(w, TIER);
        }
        return;
    }
    // 창마다 한 번씩, 그 앞에 닿기 조금 전에.
    for (n, lines) in WINDOWS.into_iter().enumerate() {
        let y = stair::fall(stair::STOPS[n]);
        if any(&|f| (y - 0.3..y + 0.9).contains(&f.y)) {
            call(w, lines);
        }
    }
    let y = stair::fall(stair::STOPS[3]);
    if any(&|f| (f.y - y).abs() < 0.2 && (polar(DOWN, f)[1] - 177.0).abs() < 12.0) {
        w.tell(Scene::Sight(Place::Summit, 1));
    }
}
