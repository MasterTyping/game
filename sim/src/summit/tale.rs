//! 끝 층의 말. 말하는 법은 `docs/REMAKE.md`의 3장을 따른다. 쥐고 떼는 동안에는 아무도 말하지 않는다. 2P는 서기에게 말하지 않는다.

use glam::Vec3;

use super::{CRANE, DOWN, SPANS, feet, polar, ramp, spot, stair};
use crate::castle::Place;
use crate::folk::{Pose, Stand, Who};
use crate::keep::tale::{call, speak};
use crate::story::Speaker::{Boss, Byeotnwi, Gatekeeper, One, Seogi, Two};
use crate::story::{Line, Scene, cry, ease, say, wonder};
use crate::World;

const SPARK: crate::story::Speaker = Boss(Place::Crystal);

pub(crate) const ENTER: &[Line] = &[
    ease(SPARK, "왔구려. 껴입은 것은 여기 벗어 두었소."),
    say(Two, "무서워서 입은 돌이라 하셨습니다."),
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
const TIER: &[Line] = &[say(Two, "여기서도 한 번 받아 주셨다."), say(One, "세 번 다 네가 먼저 줄을 잡았다.")];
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

/// 아래 문의 장여와, 창가의 식구들. 길에서 비켜난 턱에 있다.
fn stands(room: usize, since: u32) -> Vec<Stand> {
    let at = |who: Who, a: f32, pose: Pose| {
        let feet = spot(DOWN, 11.3, a, stair::fall(a));
        Stand { who, feet, facing: (spot(DOWN, stair::ROUND, a + 20.0, feet.y) - feet).normalize(), pose, since }
    };
    if room != DOWN {
        return vec![];
    }
    let door = spot(DOWN, 10.3, 99.0, 0.0);
    vec![
        at(Who::Greng, stair::STOPS[1], Pose::Sit),
        at(Who::Byeotnwi, stair::STOPS[2], Pose::Look),
        at(Who::Seogi, stair::STOPS[3], Pose::Look),
        Stand { who: Who::Jangyeo, feet: door, facing: (spot(DOWN, stair::ROUND, 98.0, 0.0) - door).normalize(), pose: Pose::Rest, since },
    ]
}

pub(crate) fn step(w: &mut World) {
    speak(w);
    let Some(room) = w.room() else { return };
    // 방을 옮겼으면 그 방의 사람들을 다시 세운다.
    let inside = |p: Vec3| (SPANS[room][0]..SPANS[room][1]).contains(&p.x);
    if w.folk.is_empty() || w.folk.iter().any(|s| !inside(s.feet)) {
        w.folk = stands(room, w.tick);
    }
    let at: Vec<Vec3> = w.players.iter().flatten().filter(|p| p.active() && p.ground.is_some()).map(feet).collect();
    if at.is_empty() || at.len() < w.players.iter().flatten().count() {
        return;
    }
    let any = |here: &dyn Fn(Vec3) -> bool| at.iter().any(|f| here(*f));
    if room == CRANE {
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
