//! 새 5층의 이야기. 말하는 법은 `docs/REMAKE.md`의 3장을 따른다. 여기서는 모두 이름으로 부르고, 볕뉘는 거짓을 말하지 않는다.

use glam::Vec3;

use super::{BOARD, HUSH, STAIR, WIND, board, stair};
use crate::castle::Place;
use crate::keep::tale::{call, speak};
use crate::story::Speaker::{Byeotnwi, One, Two};
use crate::story::{Line, Scene, cry, ease, say, tease, wonder};
use crate::{RADIUS, World};

pub(crate) const ENTER: &[Line] = &[
    ease(Byeotnwi, "왔구나. 국은 식지 않게 해 두었다."),
    wonder(Two, "등에서 듣던 목소리다. 이번에는 위에서 들린다."),
    say(One, "...널을 걷으셨습니다."),
    say(Byeotnwi, "그래. 올라오지 말라고 걷었다. 내려가는 문은 안 잠갔다."),
    say(Two, "맞줄은 그대로 두셨습니다."),
    cry(Byeotnwi, "그건 못 걷겠더구나. 너희가 처음 건넌 줄이다."),
];

/// 두 그릇 앞과, 등의 방.
pub(crate) const SIGHTS: [&[Line]; 2] = [
    &[
        ease(Byeotnwi, "먹고 내려가거라."),
        say(Two, "먹고 올라가겠습니다."),
        wonder(One, "일곱 해 동안 매일 뜨셨습니까."),
        ease(Byeotnwi, "매일 떴다. 두 번 태웠다."),
    ],
    &[
        say(Byeotnwi, "발소리를 낮추어라. 여기 남아 사는 사람들 등이다. 바람이 세어 들여놓았다."),
        say(One, "다들 덮었습니다. 끝내도 좋다는 뜻입니다."),
        cry(Byeotnwi, "안다. 그래도 오늘까지는 켜져 있어야지."),
        wonder(Two, "가운데 것은 안 덮으셨습니다."),
    ],
];

pub(crate) const BOSS: &[Line] = &[
    ease(Byeotnwi, "밥은 먹었니."),
    say(One, "먹었습니다. 두 그릇 다 비웠습니다."),
    say(Byeotnwi, "그럼 됐다. 이제 내려가거라."),
    say(Two, "돌을 놓고 내려가겠습니다."),
    say(Byeotnwi, "돌을 놓으면 불은 다 꺼진다. 숨이 돌아오는 이도 있고 안 돌아오는 이도 있다."),
    cry(Byeotnwi, "몇은 죽을 거다. 그 몇을 너희가 고르는 거다."),
    cry(One, "...맞는 말씀입니다."),
    say(Two, "서기가 물었습니다. 한 집씩. 다들 덮었습니다."),
    cry(Byeotnwi, "내게는 안 물었다. 내 등은 덮지 않았다. 그래서 못 비킨다."),
];

pub(crate) const WON: &[Line] = &[
    cry(Byeotnwi, "...놓쳤구나. 이 손이."),
    cry(Byeotnwi, "떨어지는 소리를 들었다. 일곱 해 동안 그 소리만 막았다."),
    say(Two, "가르쳐 주신 대로 줄은 둘이 잡겠습니다."),
    say(One, "무거우면 무겁다고 하겠습니다."),
    ease(Byeotnwi, "먼저 내려가 있거라. 국을 다시 데우마."),
];

/// 싸우는 자리가 바뀔 때 멈추지 않고 하는 말과 그 단계.
pub(crate) const TURNS: [(u32, &[Line]); 4] = [
    (3, &[say(Byeotnwi, "당목의 망치다. 이걸로 첫 말뚝을 박았다.")]),
    (6, &[say(Byeotnwi, "반짝의 유리다. 눈이 부시면 멈추어라.")]),
    (7, &[say(Byeotnwi, "그렝이가 그은 줄이다. 한 줄은 늘 비워 두더라.")]),
    (8, &[cry(Byeotnwi, "다 너희를 붙들던 손이다. 혼자 들기에는 많구나.")]),
];
/// 한 단 아래로 떨어진 사람에게 차례로 하는 말과, 둘이 함께 멈춘 틈에 하는 말.
pub(crate) const BELOW: [&[Line]; 2] = [&[say(Byeotnwi, "거기 있거라. 다치지는 않았지.")], &[say(Byeotnwi, "그 길은 가파르다. 등이 켜진 쪽으로 돌아가거라.")]];
pub(crate) const CAUGHT: &[Line] = &[say(One, "잡았나."), say(Two, "잡았다.")];

/// 놀이를 멈추지 않는 외침.
const PLANK: &[Line] = &[wonder(One, "내 앞은 안 나오는데."), say(Two, "제 상은 제가 못 편다. 네 앞은 내가 편다.")];
const RAFTS: [&[Line]; 2] = [&[say(One, "타라. 이번엔 내가 걷는다.")], &[say(Two, "내 차례다. 타.")]];
const FOLDS: &[Line] = &[say(Byeotnwi, "뒤는 접힌다. 돌아올 때는 내가 놓아 주마.")];
const HEART: &[Line] = &[tease(Two, "아까 화냈다. 아직 난다."), say(One, "안다.")];
const SWAPPED: &[Line] = &[tease(Two, "네 계단 삐걱거린다."), say(One, "안 떨어진다. 내가 놓았다.")];
/// 쇠판에 선 사람이 짝을 보낸다. 쇠판을 짓는 갈래가 부른다.
#[allow(dead_code)]
pub(crate) const PLATES: [&[Line]; 2] = [&[say(One, "가라. 내가 잡고 있다.")], &[say(Two, "이제 네가 가라. 내가 선다.")]];
/// 바깥 나선에서 나란히 걸을 때만 한다.
const ABREAST: &[Line] = &[
    say(One, "저 밑에 우리가 누워 있었지."),
    ease(Two, "지금은 저기서 국을 푸고 있을 거다."),
    say(Two, "서기가 집집마다 물었지. 다 덮어 주더라."),
    wonder(One, "내려가라고 하시면?"),
    say(Two, "내려가지. 돌을 놓고."),
];
/// 나란한 것으로 치는 거리.
const NEAR: f32 = 3.0;

pub(crate) fn step(w: &mut World) {
    speak(w);
    let Some(room) = w.room() else { return };
    let feet: Vec<Vec3> = w.players.iter().flatten().filter(|p| p.active() && p.ground.is_some()).map(|p| p.pos - Vec3::Y * RADIUS).collect();
    if feet.is_empty() || feet.len() < w.players.iter().flatten().count() {
        return;
    }
    let any = |here: &dyn Fn(Vec3) -> bool| feet.iter().any(|f| here(*f));
    match room {
        BOARD => {
            // 두 그릇 앞에 모이면 그 이야기다.
            if board::fed(w) && any(&|f| f.x > board::BOWLS[0].x - 4.0) {
                w.tell(Scene::Sight(Place::Steeple, 0));
            }
            let far = |f: Vec3| (0..2).map(|side| board::measure(side, f)).filter(|m| m.1.abs() < board::WIDE / 2.0).map(|m| m.0).fold(0.0, f32::max);
            if any(&|f| far(f) > board::CELL) {
                call(w, PLANK);
            }
            for (n, from) in board::GULFS.into_iter().enumerate() {
                if any(&|f| far(f) > from - 2.0) {
                    call(w, RAFTS[n]);
                }
            }
        }
        STAIR => {
            let high = |f: Vec3| f.y;
            // shortcut: 뒤의 계단이 물러나는 것은 방을 짓는 갈래가 잇는다, 그때 첫 칸이 접히는 틱으로 옮긴다
            if any(&|f| high(f) > 2.5) {
                call(w, FOLDS);
            }
            if any(&|f| (high(f) - stair::HEART).abs() < 0.5 && super::polar(STAIR, f)[0] < 6.0) {
                call(w, HEART);
            }
            if any(&|f| high(f) > stair::HEART + 2.0) {
                call(w, SWAPPED);
            }
        }
        HUSH => {
            w.tell(Scene::Sight(Place::Steeple, 1));
        }
        WIND if any(&|f| f.y > 3.0) && (feet.len() == 1 || feet[0].distance(feet[1]) < NEAR) => call(w, ABREAST),
        _ => {}
    }
}
