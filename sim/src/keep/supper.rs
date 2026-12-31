//! 4층을 이기고 돌아온 마당의 밥상. 두 사람이 모두에게 털어놓는다. 말의 표만 있고, 서는 자리와 꺼내는 때는 마당을 짓는 갈래가 `well.rs`에 적는다.

use crate::castle::Place;
use crate::story::Speaker::{Boss, Greng, One, Seogi, Two};
use crate::story::{Line, cry, ease, say};

const NEOSAE: crate::story::Speaker = Boss(Place::Roof);
const DANGMOK: crate::story::Speaker = Boss(Place::Belfry);

pub(crate) const SUPPER: &[Line] = &[
    cry(NEOSAE, "...등을 바꿔 찼네. 다 들었구나."),
    cry(One, "몰래 올라갔습니다. 내가 가자고 했습니다. ...무거웠습니다."),
    say(DANGMOK, "여섯. 맞다."),
    cry(NEOSAE, "이 미련한 것들아. 나를 깨웠어야지. 날개는 뒀다 뭐 해."),
    say(Two, "알고 깨우셨습니까."),
    say(Seogi, "네. 어머니가 먼저였어요. 물으셨으면 말했을 거예요."),
    say(Two, "돌은 놓지 말지요. 살고 싶습니다. 부끄럽지 않습니다."),
    say(DANGMOK, "네 목숨만 걸린 일이 아니다."),
    say(Seogi, "물어보고 올게요. 한 집씩."),
    say(One, "네가 싫다면 안 올린다."),
    cry(Two, "살고 싶다. 저분도 그랬을 거다. ...줄은 내가 잡는다."),
    say(Two, "이번에는 둘 다 알고 올라간다."),
    ease(Greng, "해가 드는군. 고칠 데가 다 보여서 큰일일세."),
];
