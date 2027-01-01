//! 말을 걸면 들려주는 이야기. 가게 주인들은 가게에 있고, 이긴 보스들은 안뜰로 놀러 온다.

use glam::Vec3;

use crate::World;
use crate::castle::Place;
use crate::level::{Level, Look};
use crate::rpg::{Bubble, Event, WEAPONS};
use crate::shop::{GALES, Gale};
use crate::story::Speaker::{self, Boss, Byeotnwi, Gatekeeper, Greng, Keeper, One, Peddler, Princess, Seogi, Two};
use crate::story::{Line, Scene, blush, cry, ease, say, shout, smile, tease, wonder};

pub(crate) const CHAT_REACH: f32 = 2.4;
/// 부탁을 들어주면 받는 동전.
const GIFT: u32 = 10;

const PALANG: Speaker = Boss(Place::Garden);
const NEOSAE: Speaker = Boss(Place::Roof);
const DANGMOK: Speaker = Boss(Place::Belfry);
const JEKKAK: Speaker = Boss(Place::Clock);
const GOLEM: Speaker = Boss(Place::Crystal);
const CLOUD: Speaker = Boss(Place::Heart);
/// 정원의 바람 장수. 무슨 말이든 되묻는 말로 끝낸다.
const DALLAE: Speaker = Peddler(Place::Garden);
/// 시계탑의 값 장부지기. 줄마다 수를 하나씩 댄다.
const HANGYEOL: Speaker = Peddler(Place::Clock);
/// 온실의 거울 장수. 본 것은 말하지 않고 들은 것만 말한다.
const SEORI: Speaker = Peddler(Place::Crystal);
/// 심장부의 외상 장수. 무엇이든 조건을 달아 말한다.
const GEUMEUM: Speaker = Peddler(Place::Heart);

/// 옥좌 곁의 외투지기. 사람과 자리를 세고, 슬프다는 말은 하지 않는다.
const MARU: Speaker = Peddler(Place::Throne);

/// 모리 이야기 가운데 빵 이야기의 번호. 꼬마 구름이 나중에 이어서 말한다.
const BREAD: usize = 5;

/// 말을 걸 수 있는 이웃. `pos`는 발밑이다.
#[derive(Clone, Debug)]
pub struct Folk {
    pub who: Speaker,
    pub pos: Vec3,
}

/// 가게를 지키는 모리.
pub(crate) fn keeper(pos: Vec3) -> Vec<Folk> {
    vec![Folk { who: Keeper, pos }]
}

/// 지금까지 본 장면에 맞춰 안뜰에 친구들을 세운다.
pub(crate) fn gather(level: &mut Level, told: &[Scene]) {
    if level.floor_mut().place != Place::Hub {
        return;
    }
    let v = Vec3::new;
    // 저마다 제 층의 문 곁에 있고, 엔딩 뒤에 오는 둘은 꼭대기에 있다.
    let friends = [
        (PALANG, Scene::Won(Place::Garden), v(57.0, 0.0, -5.4)),
        (JEKKAK, Scene::Won(Place::Clock), v(17.6, 16.5, -12.6)),
        (GOLEM, Scene::Won(Place::Crystal), v(137.0, 16.5, -12.4)),
        (Princess, Scene::Ending, v(68.4, 36.0, -23.8)),
        (CLOUD, Scene::Ending, v(82.3, 36.0, -23.8)),
    ];
    for (who, _, pos) in friends.into_iter().filter(|(_, after, _)| told.contains(after)) {
        let half = Vec3::new(0.7, 0.0, 0.7);
        level.wall(pos - half, pos + half + Vec3::Y * 3.0, Look::Unseen);
        level.floor_mut().folks.push(Folk { who, pos });
    }
}

pub(crate) struct Chat {
    /// 지금까지 본 장면을 보고 꺼낼 이야기인지 정한다.
    when: fn(&[Scene]) -> bool,
    pub(crate) lines: &'static [Line],
}

fn won(told: &[Scene], place: Place) -> bool {
    told.contains(&Scene::Won(place))
}

fn ended(told: &[Scene]) -> bool {
    told.contains(&Scene::Ending)
}

/// 앞에서부터 하나씩 나온다. 저장 파일이 번호로 기억하므로 새 이야기는 뒤에 붙인다.
pub(crate) fn chats(who: Speaker) -> &'static [Chat] {
    match who {
        Keeper => MORI,
        PALANG => WIND,
        JEKKAK => FIRE,
        GOLEM => WATER,
        CLOUD => FRIEND,
        Princess => ARI,
        DALLAE => PEDDLER,
        HANGYEOL => LEDGER,
        SEORI => ECHO,
        GEUMEUM => TERMS,
        MARU => VIGIL,
        NEOSAE => SUPPER,
        DANGMOK => TALLY,
        Greng => MASON,
        Gatekeeper => TURNED,
        Byeotnwi => LADLING,
        Seogi => LAYING,
        _ => &[],
    }
}

/// 지붕에서 내려와 우물 마당의 상머리에 선 너새.
const SUPPER: &[Chat] = &[
    Chat {
        when: |t| !t.contains(&Scene::Supper),
        lines: &[
            say(NEOSAE, "왔냐. 앉아서 한술 떠."),
            wonder(Two, "이 두 그릇은 아무도 손대지 않았습니다."),
            cry(NEOSAE, "...너희 거다. 아무리 두어도 식지를 않아."),
            say(One, "그럼 잘 먹겠습니다."),
        ],
    },
    Chat {
        when: |_| true,
        lines: &[
            say(Two, "지붕은 비워 두셨습니까?"),
            say(NEOSAE, "해 지면 도로 올라간다. 줄이 성한지 봐야 할 그물이 있어."),
            tease(One, "또 칩니까. 지붕보다 그물이 넓겠습니다."),
            shout(NEOSAE, "모자란 것보다 나아. 등이나 잘 차고 다녀."),
        ],
    },
    Chat {
        when: |t| won(t, Place::Glass) && !won(t, Place::Keep),
        lines: &[
            say(NEOSAE, "바닥 꺼지면 내가 고친다. 서 있지 말고 먹어."),
            say(Seogi, "그릇이 늘었네요. 품삯은 그릇 수로 안 셈해요."),
        ],
    },
    Chat { when: |t| t.contains(&Scene::Supper), lines: &[say(NEOSAE, "그물은 안 걷었어. 걷으라고 하지 마.")] },
];

/// 바닥의 문 곁에 앉은 그렝이. 첫 이야기는 밥상의 밤이 지나고 덮개가 열리면 먼저 꺼낸다(`well::step`).
const MASON: &[Chat] = &[
    Chat { when: |t| t.contains(&Scene::Supper), lines: &[ease(Greng, "해가 드는군. 고칠 데가 다 보여서 큰일일세.")] },
    Chat { when: |t| t.contains(&Scene::Supper), lines: &[ease(Greng, "볕에 좀 탔네. 삼백 년이면 누구나 타지.")] },
    Chat { when: |t| t.contains(&Scene::Supper), lines: &[say(Greng, "이 상, 다리 하나가 짧네. ...그냥 두지. 오늘은.")] },
];

/// 처음으로 상에 앉은 장여. 첨탑을 이긴 다음에는 끝 층의 문 옆에서 물레를 잡는다.
const TURNED: &[Chat] = &[
    Chat { when: |t| t.contains(&Scene::Supper), lines: &[ease(Gatekeeper, "이름을 부르셔도 됩니다. 이제 돌아볼 수 있습니다.")] },
    Chat {
        when: |t| t.contains(&Scene::Supper),
        lines: &[
            say(Gatekeeper, "떨어진 덮개를 뜯어, 밤새 다 같이 맨 위까지 계단을 놓았습니다."),
            say(Gatekeeper, "끝의 문은 볕뉘의 첨탑으로 이어집니다."),
        ],
    },
    Chat {
        when: |t| won(t, Place::Steeple),
        lines: &[
            say(Gatekeeper, "첨탑 옆의 문은 남탑 꼭대기로 갑니다."),
            say(Gatekeeper, "내려오고 싶으시면 줄을 두 번 당기십시오."),
        ],
    },
];

/// 첨탑에서 내려와 상머리에 서서 국을 푸는 볕뉘. 첫 이야기는 두 사람이 바닥에 내려서면 먼저 꺼낸다(`well::step`).
const LADLING: &[Chat] = &[
    Chat {
        when: |_| true,
        lines: &[
            ease(NEOSAE, "아이고, 볕이 다 드네. 빨래 널어도 되겠다."),
            say(Byeotnwi, "밥부터 먹어라. 다 먹을 때까지 기다리마."),
            say(Byeotnwi, "그 도르래는 가져가라. 두레박은 내 것으로 돌리마."),
        ],
    },
    Chat {
        when: |_| true,
        lines: &[
            ease(Byeotnwi, "손이 비니 국을 두 배로 푸게 되는구나."),
            say(DANGMOK, "앉지 않은 사람, 하나. 볕뉘."),
            say(Byeotnwi, "나는 푸는 게 편하다."),
            say(Greng, "부탁을 너무 오래 맡겨 두었구먼."),
        ],
    },
];

/// 서기가 상에 등 덮개 둘을 놓으며 먼저 하는 말(`well::step`). 말을 걸어서는 나오지 않는다.
const LAYING: &[Chat] = &[Chat { when: |_| false, lines: &[say(Seogi, "덮개예요. 둥근 것 하나, 모난 것 하나."), say(Seogi, "쓰실지는 두 분이 정하세요.")] }];

/// 종탑에서 내려와 상 뒤에 무릎을 꿇고 앉은 당목. 무엇이든 세어서 보고한다.
const TALLY: &[Chat] = &[
    Chat {
        when: |t| !won(t, Place::Steeple),
        lines: &[
            say(DANGMOK, "그릇, 여섯. 맞다. 사람, 다섯. 하나는 아직 위에 있다."),
            say(Two, "종추를 벽에 걸어 두었습니다."),
            say(DANGMOK, "보았다. 녹은 닦아 두겠다."),
            tease(One, "언제 답니까? 저라면 오늘 답니다."),
            ease(DANGMOK, "재촉하지 않는다. 먹고 해라."),
        ],
    },
    Chat {
        when: |_| true,
        lines: &[
            say(Two, "빈 침상 둘은 날마다 새로 개십니까?"),
            say(DANGMOK, "둘. 날마다. 자는 사람이 없어도 갠다."),
            tease(One, "그럼 오늘은 저희가 눕겠습니다."),
            cry(DANGMOK, "...그래. 둘. 비워 두겠다."),
        ],
    },
];

const MORI: &[Chat] = &[
    Chat {
        when: |t| !won(t, Place::Heart),
        lines: &[
            say(Keeper, "이 모자는 봄마다 공주님이 챙을 기워 주셨네. 올해는 아직일세."),
            say(One, "손수 꿰매실 수는 없습니까?"),
            blush(Keeper, "해 보았네. 바늘땀이 두더지 굴처럼 휘어서 도로 뜯었지. 뜯어진 채로 쓰고 있네."),
        ],
    },
    Chat {
        when: |t| !won(t, Place::Heart),
        lines: &[
            say(Keeper, "성이 내려앉을 때마다 화분을 하나씩 안으로 들이고 있네."),
            say(One, "지금까지 몇 개를 들이셨습니까?"),
            cry(Keeper, "열아홉일세. 스무 번째는 놓을 자리가 없네."),
            say(One, "그 전에 다녀오겠습니다."),
            tease(Keeper, "말로 치르는 값은 받지 않네만. ...이번 한 번은 달아 두지."),
        ],
    },
    // 달래가 하는 이야기가 되었다. 뒤의 번호가 밀리지 않게 빈자리로 둔다.
    Chat { when: |_| false, lines: &[] },
    Chat {
        when: |t| won(t, Place::Garden) && !won(t, Place::Clock),
        lines: &[
            say(Keeper, "요즘은 탑의 종이 한밤중에도 울리네. 베개로 귀를 덮어도 소용이 없더군."),
            say(One, "밤마다 울립니까?"),
            wonder(Keeper, "하룻밤은 걸렀네. 너무 조용해서 깨어 보니, 탑 앞에서 누군가 울고 있더군."),
            say(Keeper, "등불을 들고 나갔을 때는 아무도 없었네. 돌바닥만 젖어 있었지."),
        ],
    },
    Chat {
        when: |t| won(t, Place::Garden) && !won(t, Place::Crystal),
        lines: &[
            wonder(Keeper, "온실에 물을 주러 갔다가 수정 골렘에게 쫓겨났네. 내 입김에 몸이 흐려진다더군."),
            say(One, "정말 흐려졌습니까?"),
            blush(Keeper, "...조금. 꽃보다 그 큰 몸이 더 목말라 보였네. 그 말은 하지 못하고 나왔지."),
        ],
    },
    Chat {
        when: |t| won(t, Place::Garden) && !won(t, Place::Heart),
        lines: &[
            say(Keeper, "밤마다 갓 구운 빵 하나를 문 앞에 두네. 아침이면 부스러기만 남아 있지."),
            say(One, "누가 가져갑니까?"),
            wonder(Keeper, "발자국은 없고 문턱만 젖어 있더군. 비도 오지 않은 밤이었네."),
            wonder(One, "누구인지도 모르면서 계속 두십니까?"),
            ease(Keeper, "배고픈 손님에게 이름부터 묻겠나."),
        ],
    },
    Chat {
        when: |t| [Place::Garden, Place::Clock, Place::Crystal].iter().all(|&p| won(t, p)) && !won(t, Place::Heart),
        lines: &[
            say(Keeper, "꼭대기에 다녀오거든 모두 함께 저녁을 드세. 빵은 몇 개면 되겠나?"),
            say(One, "앉을 사람 수대로 부탁드립니다. 공주님 몫도 구워 주십시오."),
            say(Keeper, "하나 더 굽겠네. 문 앞에 둘 몫이 있으니."),
            say(One, "모두 앉을 자리가 있습니까?"),
            blush(Keeper, "의자는 넉넉하네. 오래전에 위에서 빌려 온 것이 있지."),
        ],
    },
    Chat {
        when: ended,
        lines: &[
            say(Keeper, "이제 빵을 문 앞에 두지 않네."),
            say(One, "밤마다 오던 손님은 어디로 갔습니까?"),
            ease(Keeper, "식탁에 앉아 있네. 들어오라는 한마디면 될 일이었지. 방석부터 적셔 놓더군."),
        ],
    },
    Chat {
        when: |t| won(t, Place::Heart) && !t.contains(&Scene::Enter(Place::Throne)) && !ended(t),
        lines: &[
            wonder(Keeper, "공주님이 구슬에서 나오셨다고? 그런데 왜 내려오지 않으시나."),
            say(One, "옥좌에서 기다리겠다고 하셨습니다."),
            say(Keeper, "옥좌라. 예전에는 밤마다 온 성이 거기 모여 함께 불렀네. 나는 낮은 소리를 맡았지."),
            say(One, "지금은 왜 부르지 않으십니까?"),
            blush(Keeper, "수박을 거두던 철에 하룻밤 빠졌네. 성은 그대로 떠 있더군. 그래서 이튿날도 가지 않았네."),
            say(One, "공주님은 뭐라고 하셨습니까?"),
            cry(Keeper, "아무 말씀 없으셨네. ...이듬해 봄에도 내 모자는 기워 주셨지."),
        ],
    },
    Chat {
        when: |t| t.contains(&Scene::Enter(Place::Throne)) && !ended(t),
        lines: &[
            say(One, "편지도 도둑도, 모두 공주님이 꾸미신 일이었습니다."),
            cry(Keeper, "...모자를 기워 주시다가 물으신 적이 있네. 정원 밖에는 무엇이 있느냐고."),
            say(One, "무엇이라고 답하셨습니까?"),
            blush(Keeper, "별것 없다고 했네. 바쁘신 줄 알았지."),
            say(Keeper, "다시 올라가겠나? 빵을 싸 주겠네. 공주님 몫까지 가져가게."),
        ],
    },
    Chat {
        when: ended,
        lines: &[
            say(Keeper, "쉬는 날이라며 공주님이 가게에 오셨네. 수박 앞에 한참을 서 계시더군."),
            say(One, "한 통 드렸습니까?"),
            tease(Keeper, "드렸지. 씨를 뱉어도 되느냐고 물으시기에, 성의 법도에는 적혀 있지 않다고 했네."),
            tease(One, "그래서 뱉으셨습니까?"),
            smile(Keeper, "나보다 멀리 뱉으셨네."),
        ],
    },
    Chat {
        when: |t| won(t, Place::Garden) && !won(t, Place::Heart),
        lines: &[
            say(Keeper, "첫 노래지기 벼리의 이야기를 들려주지. 삼백 년 전, 큰비에 이 언덕이 다 잠길 판이었네."),
            say(Keeper, "벼리가 성을 하늘로 올려 달라고 네 원소에게 청했네. 그러자 원소들이 값을 물었지."),
            say(One, "무엇을 내놓았습니까?"),
            say(Keeper, "가진 것이 노래뿐이었네. 그래서 밤마다 한 곡을 부르겠다고 맹세했지."),
            say(Keeper, "'큰비 내려와 언덕이 잠길 때, 흙과 바람이 이 성을 올렸네.' 밤노래는 그날의 일로 시작하네."),
            say(One, "그 맹세는 언제까지입니까?"),
            tease(Keeper, "끝을 정하지 않았네. 그래서 지금도 누군가는 밤마다 불러야 하지. 옛 분들도 셈이 어두웠어."),
        ],
    },
];

const WIND: &[Chat] = &[
    Chat {
        when: |_| true,
        lines: &[
            smile(PALANG, "왔구나. 안뜰은 처음이라 둘러보고 있었다. 가만히 있으니 참새가 날개에 앉더구나."),
            say(One, "산들바람으로 지내시니 서운하지는 않으십니까?"),
            tease(PALANG, "나쁘지 않구나. 이름을 묻는 이는 여전히 없다만."),
            smile(One, "팔랑. 제가 기억하고 있습니다."),
            blush(PALANG, "...그렇다면 청이 하나 있다. 한 번만 더 돌아 보고 싶구나. 바람의 룬을 한 번만 써 주겠느냐?"),
        ],
    },
    Chat {
        when: |t| !won(t, Place::Heart),
        lines: &[
            say(PALANG, "두건 쓴 이가 바람을 맡기며 묻더구나. 곁에서 함께 돌아도 되겠느냐고."),
            say(One, "그러라고 하셨습니까?"),
            blush(PALANG, "못 들은 척했다. 바로 곁에서 한 말이니, 내가 들은 줄도 알았겠구나."),
            say(One, "지금 다시 묻는다면 어떻게 하시겠습니까?"),
            say(PALANG, "대답은 벌써 정해 두었다. 그런데 다시는 묻지 않을 것 같구나."),
        ],
    },
    Chat {
        when: |_| true,
        lines: &[
            tease(PALANG, "다시 겨루고 싶거든 정원 끝으로 오너라. 먼저 가서 기다리마."),
            tease(One, "지난번에는 지셨습니다."),
            tease(PALANG, "그래서 청하는 것이다. 이긴 쪽이 먼저 다시 겨루자고 하겠느냐?"),
        ],
    },
    Chat {
        when: ended,
        lines: &[
            smile(PALANG, "꼬마 구름이 나와 함께 도는 것을 보았느냐? 이번에는 내가 먼저 청했다."),
            say(One, "꼬마 구름이 좋아했습니까?"),
            tease(PALANG, "못 들은 척하더구나. 그러면서 벌써 내 곁을 돌고 있었다."),
            smile(PALANG, "돌 때마다 비를 뿌려 나만 흠뻑 젖었다. 참새들은 그 물에 몸을 씻고 좋아하더구나."),
        ],
    },
];

const FIRE: &[Chat] = &[
    Chat {
        when: |_| true,
        lines: &[
            blush(JEKKAK, "자지 않았다. 눈꺼풀을 점검했다."),
            say(One, "몇 번이나 점검하셨습니까?"),
            cry(JEKKAK, "세 번. 불을 돌려준 뒤로 발이 시리다. 더는 못 잔다."),
            say(One, "불의 룬으로 덥혀 드려도 되겠습니까?"),
            blush(JEKKAK, "청한 적 없다. 덥힌다면 말리지는 않겠다. 금지하는 규정, 없음."),
        ],
    },
    Chat {
        when: |t| !won(t, Place::Heart),
        lines: &[
            say(JEKKAK, "두건 쓴 이는 아침마다 물었다. 간밤에 종이 몇 번 울렸느냐고."),
            say(One, "무슨 까닭으로 물었습니까?"),
            say(JEKKAK, "자기가 센 수와 맞추어 보았다. 하룻밤을 걸렀더니 탑 앞에 와서 앉아 있었다."),
            say(One, "그 뒤로는 거르지 않으셨군요."),
            blush(JEKKAK, "당직이니 쳤다. 밤마다 한 번씩 더 친 것은 계산 착오다."),
        ],
    },
    Chat {
        when: ended,
        lines: &[
            smile(JEKKAK, "당직표를 노래 당번표로 바꾸었다. 공주님이 쉬는 날부터 적었다."),
            say(One, "그날 일지에는 무엇이라고 적으십니까?"),
            ease(JEKKAK, "비워 둔다. 일지에 생긴 첫 빈칸이다. 보기 좋다."),
            ease(One, "이제 밤에는 주무실 수 있겠습니다."),
            say(JEKKAK, "노래가 '누가 이 밤을 지키나' 물으면, 내가 대답한다. 자는 것은 그다음이다."),
        ],
    },
    Chat {
        when: |t| !t.contains(&Scene::Enter(Place::Throne)) && !ended(t),
        lines: &[
            say(JEKKAK, "등의 태엽 열쇠는 이름 없이 왔다. 쪽지가 한 장. '늘 수고가 많으십니다.'"),
            wonder(One, "보낸 이도 모르고 꽂으셨습니까?"),
            blush(JEKKAK, "그런 말은 처음 들었다. 글씨는 당직표에 손님을 적어 둔 것과 같았다."),
            say(One, "일지에는 무엇이라고 적으셨습니까?"),
            say(JEKKAK, "'이상 없음.' 공주님이 쉰 날은 하루도 없다. 그런데 앞장도 모두 '이상 없음'이다."),
            wonder(JEKKAK, "그것이 이상한 줄을 몰랐다."),
        ],
    },
];

const WATER: &[Chat] = &[
    Chat {
        when: |t| !won(t, Place::Glass),
        lines: &[
            blush(GOLEM, "또 왔소? 보려거든 말이라도 건네시오."),
            say(One, "목은 이제 괜찮으십니까?"),
            ease(GOLEM, "덕분이오. 고개를 드니 하늘이 있더군. 왜 아무도 말해 주지 않았소?"),
            say(One, "마음에 드십니까?"),
            blush(GOLEM, "하늘은 마음에 드오. 볕이 문제요. 어깨가 자꾸 갈라지는구려. 물의 룬으로 한 번만 적셔 주겠소?"),
        ],
    },
    Chat {
        when: |t| !won(t, Place::Glass) && !won(t, Place::Heart),
        lines: &[
            say(GOLEM, "두건 쓴 이는 거울을 내밀면 고개를 돌렸소. 두건은 한 번도 벗지 않더군."),
            say(One, "거울을 싫어했습니까?"),
            blush(GOLEM, "...나도 왕관을 쓴 동안에는, 물 앞에서 그렇게 고개를 돌렸소."),
        ],
    },
    Chat {
        when: ended,
        lines: &[
            smile(GOLEM, "공주님이 손거울을 돌려주셨소. 지금은 꼬마 구름에게 빌려주었소."),
            wonder(One, "아끼시던 손거울을 빌려주셨습니까?"),
            smile(GOLEM, "한참 들여다보더니, 이것이 자기냐고 묻더군. 그렇다고 했더니 웃었소."),
            say(One, "언제 돌려받으시겠습니까?"),
            say(GOLEM, "서두르지 않소. 요즘은 물을 들여다보고 있소."),
        ],
    },
    Chat {
        when: |t| !won(t, Place::Glass) && !t.contains(&Scene::Enter(Place::Throne)) && !ended(t),
        lines: &[
            say(GOLEM, "공주님의 목소리가 온실에 들리던 날, 손거울에 물기가 맺히더니 그 얼굴이 비쳤소."),
            say(One, "어떤 얼굴이었습니까?"),
            say(GOLEM, "목소리는 차분했소. 그러나 거울 속에서는 울고 계셨소. 물은 거짓을 비추지 않소."),
            say(One, "갇혀 계셨으니 두려우셨겠지요."),
            wonder(GOLEM, "나도 그런 줄 알았소. 그런데 문은 한 번도 보지 않으셨소. 내내 창밖만 보고 계시더군."),
        ],
    },
    // 여기부터는 우물 마당의 상머리다.
    Chat {
        when: |t| won(t, Place::Glass),
        lines: &[
            say(GOLEM, "내 그릇이오. 물만 조금 주시오. 이제 가벼워지면 곤란하오."),
            say(GOLEM, "저 빨랫줄은 묶은 자리가 셋 다 다르오. 누가 늘 고쳐 매는구려."),
        ],
    },
];
/// 새 3층을 이기고 우물 마당에 선 반짝의 첫 이야기의 번호. 앞의 것은 옛 안뜰에서 한다.
pub(crate) const GUEST: usize = 4;

const FRIEND: &[Chat] = &[
    Chat {
        when: |_| true,
        lines: &[
            blush(CLOUD, "왔네. 백까지 세고 안 오면 들어가려고 했어."),
            say(One, "몇까지 셌니?"),
            blush(CLOUD, "...삼백이십."),
            smile(One, "다음에는 안에서 세. 문은 열려 있어."),
        ],
    },
    Chat {
        when: |t| t.contains(&Scene::Chat(Keeper, BREAD)),
        lines: &[
            wonder(CLOUD, "모리네 빵 말이야. 몰래 먹은 거, 말해야 할까?"),
            say(One, "모리 어르신은 이미 알고 계신 것 같아."),
            wonder(CLOUD, "어떻게?"),
            say(One, "앉은 자리마다 젖어 있었으니까. 그걸 보고도 밤마다 새로 구워 두셨어."),
            ease(CLOUD, "...그래서 늘 따뜻했구나."),
        ],
    },
    Chat {
        when: |_| true,
        lines: &[
            tease(CLOUD, "성이 높아져서 별이 가까워. 하나쯤 가져와도 모르지 않을까?"),
            tease(One, "이번에도 말없이 가져오려고?"),
            tease(CLOUD, "농담이야. 먼저 물어볼 거야. 언제까지 빌려줄 수 있냐고."),
        ],
    },
    Chat {
        when: |_| true,
        lines: &[
            say(CLOUD, "비밀을 지켜 달라는 부탁은 이제 안 받아."),
            say(One, "왜 안 받니?"),
            blush(CLOUD, "비밀이 있으면 말을 못 걸어. 입을 열면 그것부터 나올 것 같아서."),
            say(One, "노래해 달라는 부탁은 받니?"),
            smile(CLOUD, "그건 받아. 오늘은 내 차례야. 창문 열어 놓고 들어."),
        ],
    },
    Chat {
        when: |_| true,
        lines: &[
            say(CLOUD, "내가 놓친 무리가 지난밤에 성 위를 지나갔어. 같이 가자고 했어."),
            say(One, "뭐라고 대답했니?"),
            smile(CLOUD, "내가 부를 차례라서 안 된다고 했어. 그랬더니 다들 멈춰서 끝까지 듣고 갔어."),
            say(One, "따라가고 싶지는 않았니?"),
            smile(CLOUD, "봄에 다시 온대. 그때는 다녀올 거야. 창문은 열어 두고 가면 되니까."),
        ],
    },
];

const ARI: &[Chat] = &[
    Chat {
        when: |_| true,
        lines: &[
            blush(Princess, "오늘은 제가 쉬는 날이에요. 그런데 아침부터 목을 세 번이나 가다듬었어요."),
            say(One, "오늘은 부르지 않으셔도 됩니다."),
            blush(Princess, "알면서도 그래요. 쉬는 일에는 아직 솜씨가 없네요."),
            say(One, "그럼 들으러 가시지요. 이번에는 공주님이 창밖에 서실 차례입니다."),
            tease(Princess, "좋아요. 노래가 끝나면 창을 두드려도 되겠지요?"),
        ],
    },
    Chat {
        when: |_| true,
        lines: &[
            say(Princess, "그 편지는 여섯 번을 고쳐 썼어요. 틀린 말이 한 줄도 없도록요."),
            tease(One, "빠진 줄은 있었습니다."),
            cry(Princess, "네. 알면서 뺐으니 더 나빴어요. 제 잘못이에요."),
            say(One, "다음 편지에는 무엇을 쓰시겠습니까?"),
            ease(Princess, "다음 편지는 초대장이에요. 돌아가시는 길도 적어 둘게요."),
        ],
    },
    Chat {
        when: |_| true,
        lines: &[
            say(Princess, "선물을 하나씩 돌려드리고 왔어요. 문 앞마다 서서 사과도 드렸어요."),
            say(One, "사과를 받아 주었습니까?"),
            ease(Princess, "팔랑은 함께 돌자고 했어요. 째깍은 제 사과가 삼 초 늦었다고 했고요."),
            say(One, "반짝은 무엇을 바랐습니까?"),
            tease(Princess, "손거울을 들고 있어 달라고 했어요. 저녁까지 들었지요. 그만하면 싼값이에요."),
        ],
    },
    Chat {
        when: |_| true,
        lines: &[
            say(Princess, "어젯밤에 처음으로 성 밖에 나갔어요. 구름 아래 언덕까지 걸었는데, 거기서도 노래가 들렸어요."),
            say(One, "저도 그 언덕에서 들었습니다."),
            blush(Princess, "꼬마 구름이 '누가 이 밤을 지키나' 하고 물었어요. 받아 부르려다 웃음이 나서, 그만 박을 놓쳤지요."),
            say(One, "들어 보시니 어떠셨습니까?"),
            ease(Princess, "...좋은 노래였어요. 저만 모르고 있었네요."),
        ],
    },
];

const PEDDLER: &[Chat] = &[
    Chat {
        when: |t| !won(t, Place::Garden),
        lines: &[
            say(DALLAE, "정원 끝에 바람의 정령이 산다오. 날개에서 참새가 졸면 저녁까지 꼼짝하지 않던 이를 아시오?"),
            say(One, "지금은 어떻습니까?"),
            cry(DALLAE, "참새가 찾아가도 돌기만 하오. 바람은 되찾되, 너무 몰아붙이지는 않으시겠소?"),
        ],
    },
    Chat {
        when: |t| !solved(t),
        lines: &[
            wonder(DALLAE, "성을 띄우던 바람을 아직 찾지 못하셨소? 단지를 하나씩 열고, 발밑이 어떤지 살피시겠소?"),
            tease(DALLAE, "떠밀려도 아니고, 맴돌아도 아니고, 멎어도 아니라오. 그러면 무엇이 남소?"),
        ],
    },
    Chat {
        when: solved,
        lines: &[
            say(One, "단지 속의 바람은 어디서 모으셨습니까?"),
            say(DALLAE, "이 우물에서 길었소. 물이 마른 뒤로는 바람만 올라오더이다. 두레박으로 바람을 길어 보셨소?"),
            say(One, "없습니다. 무겁습니까?"),
            ease(DALLAE, "빈 두레박보다 조금 가볍소. 그러니 값을 싸게 받는 것 아니겠소?"),
        ],
    },
    Chat {
        when: |t| won(t, Place::Garden),
        lines: &[
            wonder(DALLAE, "간밤에 봉하지도 않은 단지가 혼자 울더이다. 정원에 바람이 돌아온 것이오?"),
            say(One, "팔랑이 놓아주었습니다."),
            ease(DALLAE, "그러면 바람 장수는 이제 무엇을 팔아야 하오? 이렇게 반가운 손해가 또 있겠소?"),
        ],
    },
];

const LEDGER: &[Chat] = &[
    Chat {
        when: |t| !won(t, Place::Clock),
        lines: &[
            say(HANGYEOL, "종이 울린 수를 밤마다 적습니다. 그 가운데 한 밤의 칸에만 영이라고 적혀 있습니다."),
            say(One, "적는 것을 잊으신 것은 아닙니까?"),
            say(HANGYEOL, "서른 해 동안 잊은 밤은 없습니다. 그 밤은 종이 울리지 않은 것입니다."),
            wonder(HANGYEOL, "종지기는 한 분뿐입니다. 그분이 그 밤에 어디에 계셨는지는 적을 칸이 없었습니다."),
        ],
    },
    Chat {
        when: |_| true,
        lines: &[
            say(One, "등에 지신 것은 무엇입니까?"),
            say(HANGYEOL, "멎은 시계의 속입니다. 톱니바퀴 아홉에 추가 둘인데, 이 하나가 모자랍니다."),
            say(One, "톱니바퀴를 하나 구해 드리겠습니까?"),
            blush(HANGYEOL, "이입니다. 톱니의 이 하나입니다. ...삼십 년째 같은 이를 찾고 있습니다."),
        ],
    },
    Chat {
        when: |_| true,
        lines: &[
            wonder(HANGYEOL, "안뜰의 모리 누님은 빵값을 십 년째 올리지 않으십니다."),
            say(One, "걱정되십니까?"),
            ease(HANGYEOL, "한 해에 예순 닢이 모자랍니다. 그래서 제가 달마다 다섯 닢어치를 사러 갑니다."),
        ],
    },
    Chat {
        when: |t| won(t, Place::Clock),
        lines: &[
            say(HANGYEOL, "어젯밤 종이 열두 번 울렸습니다. 장부에 열둘이라고 적는 데 한 식경이 걸렸습니다."),
            say(One, "숫자 하나를 적는 데 말입니까?"),
            blush(HANGYEOL, "글씨가 세 번 번졌습니다. 눈에 먼지가 하나 들어갔을 뿐입니다."),
        ],
    },
];

const ECHO: &[Chat] = &[
    Chat {
        when: |t| !won(t, Place::Crystal),
        lines: &[
            say(SEORI, "온실에서 밤마다 같은 소리가 난다. 돌이 유리를 문지르는 소리. 골렘이 거울을 닦는 소리다."),
            say(One, "소리만으로 아십니까?"),
            cry(SEORI, "닦을 때마다 조금 더 세게 문지른다. 비치는 것이 마음에 들지 않는 모양이다."),
        ],
    },
    Chat {
        when: |_| true,
        lines: &[
            say(One, "귀에 대신 것은 무엇입니까?"),
            say(SEORI, "나팔이다. 물이 얼음이 되기 직전에 내는 소리까지 들린다."),
            wonder(One, "어떤 소리입니까?"),
            blush(SEORI, "한숨이다. 물도 멈추는 것은 아쉬운 게지."),
        ],
    },
    Chat {
        when: |_| true,
        lines: &[
            tease(SEORI, "안뜰의 모리는 반죽을 서른 번 치댄다. 스물아홉 번째에 꼭 숨을 한 번 고른다."),
            say(One, "여기서 그 소리가 들립니까?"),
            ease(SEORI, "언 못 밑으로 안뜰의 물길이 지난다. 빵 굽는 소리는 귀로 맡는 냄새다."),
        ],
    },
    Chat {
        when: |t| won(t, Place::Crystal),
        lines: &[
            wonder(SEORI, "온실에서 처음 듣는 소리가 났다. 돌이 고개를 드는 소리였다."),
            say(One, "어떤 소리였습니까?"),
            ease(SEORI, "목이 먼저 울고, 그다음은 아무 소리도 없었다. 하늘을 보는 이는 다 조용하다."),
        ],
    },
];

const TERMS: &[Chat] = &[
    Chat {
        when: |t| !won(t, Place::Heart),
        lines: &[
            say(GEUMEUM, "꼭대기에서 노래가 들리나? 원소 넷을 쥐고도 박자를 하나씩 놓치더군."),
            say(One, "솜씨가 모자란 것입니까?"),
            cry(GEUMEUM, "아닐세. 빌린 것을 많이 쥘수록 손이 떨리는 법이네. 단, 떨린다고 빚이 줄지는 않지."),
        ],
    },
    Chat {
        when: |_| true,
        lines: &[
            say(One, "몸에 두르신 사슬은 무엇입니까?"),
            say(GEUMEUM, "내가 갚지 못한 빚일세. 단, 받을 이가 잊었다고 해서 벗을 수는 없더군."),
            wonder(One, "누구에게 지신 빚입니까?"),
            blush(GEUMEUM, "모리 누님일세. 빵 한 덩이. 열두 살 겨울이었네."),
        ],
    },
    Chat {
        when: |_| true,
        lines: &[
            say(GEUMEUM, "모리 누님은 깎아 주고, 한결은 적고, 서리는 듣네. 나는 기다리는 쪽일세."),
            say(One, "무엇을 기다리십니까?"),
            ease(GEUMEUM, "돌아오는 발소리네. 단, 빚진 이의 발소리는 늘 조금 느리지."),
        ],
    },
    Chat {
        when: |t| won(t, Place::Heart),
        lines: &[
            wonder(GEUMEUM, "도둑이 빌린 것을 모두 돌려주었다지. 장부 없이 갚는 빚은 처음 보았네."),
            say(One, "기쁘십니까?"),
            blush(GEUMEUM, "기쁘네. 단, 조금일세. 외상 장수가 빚 없는 세상을 반기면 가게를 닫아야 하니."),
        ],
    },
];

const VIGIL: &[Chat] = &[
    Chat {
        when: |t| !ended(t),
        lines: &[
            say(MARU, "노래가 밤마다 들리던 때에는 이 못에 외투 일흔 벌이 걸렸습니다."),
            say(One, "왜 발길이 끊겼습니까?"),
            cry(MARU, "한 분이 빠지시면 그 옆자리가 넓어 보입니다. 그러면 다음 날은 두 분이 빠지시지요."),
        ],
    },
    Chat {
        when: |_| true,
        lines: &[
            say(One, "어깨에 메신 외투들은 누구의 것입니까?"),
            say(MARU, "돌아올 날을 말씀하고 가신 네 분의 것입니다. 부르시면 바로 내어 드리려고 메고 있습니다."),
            wonder(One, "그날이 언제입니까?"),
            blush(MARU, "지났습니다. 네 분 모두. ...그래도 내려놓으면 구겨질 것 같아서요."),
        ],
    },
    Chat {
        when: |_| true,
        lines: &[
            say(MARU, "심장부의 그믐은 돌아오는 발소리를 기다린다지요. 저는 한마디를 기다립니다."),
            say(One, "어떤 말입니까?"),
            ease(MARU, "'여기 자리 있습니까.' 네 마디도 안 되는 말인데, 들은 지 오래되었습니다."),
        ],
    },
    Chat {
        when: |t| ended(t),
        lines: &[
            wonder(MARU, "어제저녁 자리가 있느냐고 물으신 분이 서른한 분입니다."),
            say(One, "뭐라고 답하셨습니까?"),
            blush(MARU, "서른한 번 모두, 있다고 했습니다. 목이 조금 쉬었습니다."),
        ],
    },
];

/// 달래의 물음에 맞게 답했는지.
fn solved(told: &[Scene]) -> bool {
    [Gale::Lift as usize, GALES.len()].iter().any(|&n| told.contains(&Scene::Deal(Place::Garden, n)))
}

/// 가게 주인과 처음 만났을 때.
pub(crate) fn meet(place: Place) -> &'static [Line] {
    match place {
        Place::Garden => const { &[
            wonder(DALLAE, "벽을 허물고 들어오는 손님이라니, 문이라는 것을 모르시오?"),
            blush(One, "용서하십시오. 벽의 빛이 달라 한번 쳐 보았습니다. 이곳은 어디입니까?"),
            say(DALLAE, "바람 장수 달래의 가게라오. 마른 우물 곁에 단지만 늘어선 곳에 달리 누가 살겠소?"),
            say(One, "아리 공주님을 찾고 있습니다. 혹시 도둑을 보셨습니까?"),
            say(DALLAE, "공주님이 노래하시는 밤마다 두건 쓴 그림자가 창밖에 서 있었소. 그이를 찾으시오?"),
            say(One, "쫓아내지 않으셨습니까?"),
            blush(DALLAE, "담 너머로 몰래 듣기는 나도 마찬가지인데, 무슨 낯으로 쫓겠소?"),
            say(DALLAE, "노래가 끝나기 전에 꼭 한 번 한참을 멎었소. 그때마다 그림자가 창에 바짝 다가선 까닭을 아시겠소?"),
            say(DALLAE, "흙의 원소는 나선 나무 위쪽에 떨어졌소. 아직 줍지 못했거든 올라가 보지 않겠소?"),
            tease(DALLAE, "단지마다 바람이 하나씩 들었소. 그 가운데 이 성을 띄우던 바람을 맞혀 보시겠소?"),
            say(DALLAE, "단지를 열고, 그 바람이 부는 동안 내 곁에서 답하시오. 틀려도 잃을 것이 없는데 망설이시겠소?"),
            tease(DALLAE, "맞히면 여덟 닢을 넘지 않는 물건 하나를 거저 드리리다. 제값에 그냥 사셔도 좋소. 어찌하시겠소?"),
        ] },
        // 모리와는 안뜰에서 이미 만났으므로 이름을 대지 않는다.
        Place::Hub => const { &[
            say(Keeper, "어서 들게. 값은 내가 부르지만, 깎는 일은 저 돌이 정하네."),
            say(One, "판 위의 저 돌 말씀이십니까?"),
            say(Keeper, "스무 면을 다 깎는 데 겨울이 두 번 지났네. 던지는 데는 숨 한 번이면 되지."),
            say(Keeper, "검기나 마법으로 맞혀도 좋고, 위로 뛰어내려도 좋네. 두 번 던져 높은 쪽을 쳐주지."),
            say(Two, "저희가 한 번씩 던지면 되겠군요."),
            tease(Keeper, "열이 넘으면 두 할, 스물이면 네 할을 깎겠네. 물건 하나에 한해서일세."),
            ease(Keeper, "낮은 수가 나와도 값이 오르지는 않네. 던지지 않고 제값에 사 가도 빵은 똑같이 싸 주지."),
        ] },
        Place::Clock => const { &[
            say(HANGYEOL, "서른한 걸음 만에 들어오셨습니다. 앞 손님보다 두 걸음 빠르십니다."),
            blush(One, "벽을 허문 것은 세지 않으시는군요."),
            say(HANGYEOL, "벽돌 마흔두 장입니다. 적어 두었습니다. 값의 장부지기 한결이라고 합니다."),
            say(HANGYEOL, "문 위의 바늘이 값입니다. 백에서 일흔까지 네 숨에 내려오고, 바닥에 닿으면 덧문이 닫힙니다."),
            say(HANGYEOL, "기둥의 열쇠는 둘입니다. 왼쪽만 돌면 바늘을 재촉하고, 오른쪽만 돌면 되돌립니다. 혼자 오신 손님께는 둘이 함께 잡힙니다."),
            tease(HANGYEOL, "둘을 함께 잡아 바늘이 꽉 물렸을 때 놓으십시오. 그 값으로 물건 하나를 새겨 드립니다."),
            say(HANGYEOL, "백에 사셔도 됩니다. 제값에 사신 손님이 어제까지 삼천이백여섯 분입니다."),
        ] },
        Place::Crystal => const { &[
            wonder(SEORI, "벽이 무너지는 소리, 그다음에 숨소리. 놀란 쪽은 벽이 아니라 너로구나."),
            blush(One, "실례했습니다. 거울이 많은데 모두 천을 덮어 두셨군요."),
            say(SEORI, "거울은 거짓말을 못 한다. 그래서 다들 천으로 덮어 두었다. 나는 서리다."),
            say(SEORI, "온실의 골렘은 반대다. 거울 앞을 떠나지 못해, 목이 우는 소리가 여기까지 들린다."),
            say(SEORI, "레일 위의 저 거울만은 덮지 않았다. 꾸민 것만 비추고, 참된 것은 비추지 않는다."),
            wonder(One, "정말 저희는 비치지 않는군요."),
            ease(SEORI, "그래서 들인 것이다."),
            say(SEORI, "궤짝 넷 가운데 셋은 흉내다. 거울을 잡고 걸어라. 비치지 않는 하나가 진짜다."),
            tease(SEORI, "진짜를 열면 물건 하나에서 세 할을 덜어 주마. 흉내는 덜컹거리고 자리를 바꿀 뿐이다."),
            say(SEORI, "열지 않고 제값에 사도 된다. 동전 소리는 어느 쪽이든 맑다."),
        ] },
        Place::Heart => const { &[
            say(GEUMEUM, "들어오게. 단, 허문 벽의 값은 장부에 달아 두겠네."),
            wonder(One, "벌써 빚을 진 것입니까?"),
            tease(GEUMEUM, "농담일세. 서명 없는 빚은 빚이 아니네. 외상을 파는 그믐일세."),
            say(GEUMEUM, "두건 쓴 이가 한 번 다녀갔네. 빌린 것을 말없이 가져가면 무엇이 되느냐고 묻더군."),
            say(One, "무엇이라고 답하셨습니까?"),
            cry(GEUMEUM, "도둑이 된다고 했네. 한참을 서 있다가, 문턱만 적시고 갔지."),
            say(GEUMEUM, "제단에 걸린 것이 내 계약서일세. 물건 하나를 절반 값에 내주지. 단, 조건이 있네."),
            say(GEUMEUM, "조건은 제단 앞에서 다 읽어 주겠네. 내 장사는 속이는 장사가 아닐세."),
            ease(GEUMEUM, "제값에 사겠다면 계약서는 쳐다보지 않아도 되네. 그러면 아무 조건도 없지."),
        ] },
        Place::Throne => const { &[
            say(MARU, "어서 오십시오. 오늘은 빈자리가 아니라 손님을 세겠습니다. 외투를 맡아 두는 마루입니다."),
            say(One, "천장에 걸린 것이 모두 맡긴 외투입니까?"),
            cry(MARU, "한 곡만 듣고 찾아가겠다고 하셨습니다. 그 밤에 채워진 자리가 일흔이었지요."),
            wonder(One, "찾으러 오신 분은 계셨습니까?"),
            say(MARU, "아직은 안 계십니다. 그래서 이 문은 잠그지 않습니다."),
            say(MARU, "다섯 벌은 주인의 자리를 잊었습니다. 등불에 비추면 그 자락에 남은 흔적이 보입니다."),
            say(MARU, "등불의 줄을 당기고, 그 빛에 외투를 비추어 맞는 문장 밑에 걸어 주십시오."),
            say(Two, "한 사람은 줄을 잡고, 한 사람은 외투를 들면 되겠군요."),
            ease(MARU, "모두 제자리를 찾으면 열다섯 닢을 넘지 않는 물건 하나를 드리겠습니다. 제값에 사셔도 고맙습니다."),
        ] },
        _ => &[],
    }
}

/// 그 층을 이미 되찾은 뒤에 가게 주인과 처음 만났을 때.
pub(crate) fn late(place: Place) -> &'static [Line] {
    match place {
        Place::Garden => const { &[
            wonder(DALLAE, "정원에 바람을 되돌린 손님이 이제야 벽을 허물고 드시는구려. 바람 장수 달래를 모르시오?"),
            blush(One, "인사가 늦었습니다. 이 단지들에는 무엇이 들었습니까?"),
            tease(DALLAE, "단지마다 바람이 하나씩 들었소. 그대들이 되찾은 바람, 이 성을 띄우던 그 바람을 맨몸으로 알아보시겠소?"),
            say(DALLAE, "단지를 열고, 그 바람이 부는 동안 내 곁에서 답하시오. 틀려도 잃을 것이 없는데 망설이시겠소?"),
            tease(DALLAE, "맞히면 여덟 닢을 넘지 않는 물건 하나를 거저 드리리다. 제값에 그냥 사셔도 좋소. 어찌하시겠소?"),
        ] },
        Place::Clock => const { &[
            say(HANGYEOL, "탑의 바늘을 돌려놓으신 두 손이군요. 그날 종소리를 열둘까지 세었습니다. 한결이라고 합니다."),
            say(One, "그 종소리가 여기까지 들렸습니까?"),
            blush(HANGYEOL, "한 번도 놓치지 않았습니다. 값의 장부지기는 귀가 둘뿐이라 늘 아쉽습니다."),
            say(HANGYEOL, "문 위의 바늘이 값입니다. 백에서 일흔까지 네 숨에 내려오고, 바닥에 닿으면 덧문이 닫힙니다."),
            say(HANGYEOL, "기둥의 열쇠는 둘입니다. 왼쪽만 돌면 바늘을 재촉하고, 오른쪽만 돌면 되돌립니다. 혼자 오신 손님께는 둘이 함께 잡힙니다."),
            tease(HANGYEOL, "둘을 함께 잡아 바늘이 꽉 물렸을 때 놓으십시오. 그 값으로 물건 하나를 새겨 드립니다."),
            say(HANGYEOL, "백에 사셔도 됩니다. 제값에 사신 손님이 어제까지 삼천이백여섯 분입니다."),
        ] },
        Place::Crystal => const { &[
            ease(SEORI, "온실의 물이 다시 흐르던 날, 그 물가에 있던 발소리로구나. 나는 서리다."),
            wonder(One, "발소리를 기억하십니까?"),
            say(SEORI, "얼굴보다 오래 기억한다. 레일 위의 저 거울은 꾸민 것만 비추고, 참된 것은 비추지 않는다."),
            say(SEORI, "궤짝 넷 가운데 셋은 흉내다. 거울을 잡고 걸어라. 비치지 않는 하나가 진짜다."),
            tease(SEORI, "진짜를 열면 물건 하나에서 세 할을 덜어 주마. 흉내는 덜컹거리고 자리를 바꿀 뿐이다."),
            say(SEORI, "열지 않고 제값에 사도 된다. 동전 소리는 어느 쪽이든 맑다."),
        ] },
        Place::Heart => const { &[
            wonder(GEUMEUM, "꼭대기의 묵은 빚을 받아 낸 이들이로군. 문턱이 마른 것을 보고 알았네."),
            say(One, "이곳은 어떤 가게입니까?"),
            say(GEUMEUM, "외상을 파는 그믐의 가게일세. 물건 하나를 절반 값에 내주지. 단, 조건이 있네."),
            say(GEUMEUM, "조건은 제단 앞에서 다 읽어 주겠네. 내 장사는 속이는 장사가 아닐세."),
            ease(GEUMEUM, "제값에 사겠다면 계약서는 쳐다보지 않아도 되네. 그러면 아무 조건도 없지."),
        ] },
        Place::Throne => const { &[
            wonder(MARU, "그 밤의 노래가 이 문까지 닿았습니다. 부르신 분을 이제야 뵙습니다. 외투를 맡아 두는 마루입니다."),
            say(One, "외투의 주인들이 돌아오셨습니까?"),
            ease(MARU, "여섯 분이 다녀가셨습니다. 여섯 벌을 제 손으로 내어 드렸습니다."),
            say(MARU, "다섯 벌은 주인의 자리를 잊었습니다. 등불에 비추면 그 자락에 남은 흔적이 보입니다."),
            say(MARU, "등불의 줄을 당기고, 그 빛에 외투를 비추어 맞는 문장 밑에 걸어 주십시오."),
            say(Two, "한 사람은 줄을 잡고, 한 사람은 외투를 들면 되겠군요."),
            ease(MARU, "모두 제자리를 찾으면 열다섯 닢을 넘지 않는 물건 하나를 드리겠습니다. 제값에 사셔도 고맙습니다."),
        ] },
        _ => &[],
    }
}

/// 가게의 놀이에 답했을 때. 틀린 답에는 다음 실마리가 들어 있다.
pub(crate) fn deal(place: Place, n: usize) -> &'static [Line] {
    match (place, n) {
        (Place::Garden, 0) => const { &[
            ease(DALLAE, "발이 땅에서 떨어지지 않더이까? 흙이 떠받치고 그 바람이 들어 올려, 이 성이 하늘에 선 것이라오."),
            say(One, "그래서 바람이 멎자 성이 가라앉은 것이로군요."),
            smile(DALLAE, "여덟 닢을 넘지 않는 물건 하나를 고르시오. 이번 값은 바람이 냈는데, 내가 또 받겠소?"),
        ] },
        (Place::Garden, 1) => const { &[
            tease(DALLAE, "옆으로 떠미는 바람이오. 떠밀려 간 돌은 많이 보았소만, 떠밀려서 하늘에 오른 돌을 보셨소?"),
        ] },
        (Place::Garden, 2) => const { &[
            tease(DALLAE, "감아 도는 바람이오. 한자리에서 맴돌기만 해서야 이 무거운 성이 구름 위에 오르겠소?"),
        ] },
        (Place::Garden, 3) => const { &[
            cry(DALLAE, "이것도 바람이오. 노래가 멎은 밤의 바람이지. 아무것도 움직이지 않는데 성인들 떠오르겠소?"),
        ] },
        (Place::Garden, _) => const { &[
            ease(DALLAE, "발이 땅에서 떨어지지 않더이까? 흙이 떠받치고 그 바람이 들어 올려, 이 성이 하늘에 선 것이라오."),
            blush(DALLAE, "그런데 거저 드릴 물건이 남지 않았구려. 대신 여덟 닢을 받아 가시겠소?"),
        ] },
        (Place::Hub, 0) => const { &[
            ease(Keeper, "돌이 두 할을 깎으라는군. 하나 고르게. 저 고집을 내가 이긴 적이 없네."),
        ] },
        (Place::Hub, 1) => const { &[
            wonder(Keeper, "스물일세. ...깎아 놓고도 저 면은 몇 번 보지 못했네."),
            smile(Keeper, "네 할을 빼 주지. 오늘 저녁 빵은 조금 작게 굽겠네."),
        ] },
        (Place::Hub, 2) => const { &[
            tease(Keeper, "낮은 수로군. 값은 그대로일세. 한 번 더 던져 보게. 돌도 첫마디는 늘 무뚝뚝하네."),
        ] },
        (Place::Clock, 0) => const { &[
            say(HANGYEOL, "새겼습니다. 물건 하나를 이 값에 드립니다. 다시 재시려면 열쇠를 한 번 더 잡으십시오."),
        ] },
        (Place::Clock, 1) => const { &[
            wonder(HANGYEOL, "바닥에서 한 뼘 앞이었습니다. 이렇게 늦게 놓은 손님은 다섯 분이 되지 않습니다."),
            smile(HANGYEOL, "새겼습니다. 물건 하나를 이 값에 드립니다. 밑지는 값도 정확히 적겠습니다."),
        ] },
        (Place::Clock, 2) => const { &[
            tease(HANGYEOL, "한 박 늦으셨습니다. 덧문은 세 숨 뒤에 열리고, 값은 다시 백에서 시작합니다."),
        ] },
        (Place::Crystal, 0) => const { &[
            ease(SEORI, "경첩이 웃지 않았다. 진짜다. 물건 하나를 골라라. 세 할을 덜어 주마."),
        ] },
        (Place::Crystal, 1) => const { &[
            tease(SEORI, "덜컹거린 것은 흉내가 웃는 소리다. 잃은 것은 없다. 자리를 바꾸었으니 다시 비추어 보아라."),
            say(SEORI, "거울에 비친 궤짝은 꾸민 것이다. 앞에 서 있는데 비치지 않는 궤짝을 찾아라."),
        ] },
        (Place::Heart, 0) => const { &[
            say(GEUMEUM, "조건을 읽겠네. 물건 하나를 절반 값에 내주지. 단, 이 성에서 한 번뿐일세."),
            say(GEUMEUM, "나머지 절반을 갚거나 보스가 하나 쓰러질 때까지, 과일은 체력을 절반만 채우네."),
            say(GEUMEUM, "빚이 스스로 동전을 가져가는 일은 없네. 갚고 싶을 때 이 제단에 다시 손을 얹게."),
            say(GEUMEUM, "사기 전이라면 손을 다시 얹어 물릴 수 있네. 물리는 데는 값이 없지."),
            tease(GEUMEUM, "뜻이 있다면 인장이 붉어질 때까지 손을 떼지 말게. 함께 온 이가 있다면 둘 다 얹어야 하네."),
        ] },
        (Place::Heart, 1) => const { &[
            smile(GEUMEUM, "맺었네. 이제 어느 물건이든 절반 값일세. 단, 하나를 사는 순간 나머지는 빚이 되네."),
        ] },
        (Place::Heart, 2) => const { &[
            ease(GEUMEUM, "가져가게. 나머지는 자네의 상처가 천천히 낫는 것으로 치지. 보스 하나가 쓰러지면 빚은 재가 되네."),
        ] },
        (Place::Heart, 3) => const { &[
            say(GEUMEUM, "물렸네. 서명은 지웠고 값은 제자리로 돌아갔지. 마음이 바뀌면 다시 맺어도 되네."),
        ] },
        (Place::Heart, 4) => const { &[
            ease(GEUMEUM, "다 받았네. 빚은 재가 되었고 과일은 다시 온전히 듣네. 단, 같은 계약은 두 번 맺지 않네."),
        ] },
        (Place::Heart, 5) => const { &[
            say(GEUMEUM, "동전이 모자라네. 재촉하지는 않겠네. 단, 그동안 과일은 절반만 듣네."),
        ] },
        (Place::Throne, 0) => const { &[
            ease(MARU, "꽃잎이 아직 떨어지지 않았군요. 정원에서 오신 분입니다. 늘 셋째 줄에 앉으셨습니다."),
        ] },
        (Place::Throne, 1) => const { &[
            say(MARU, "소매의 기름이 마르지 않았습니다. 맨 뒷자리에서 발끝으로 박자를 세시던 분이지요."),
        ] },
        (Place::Throne, 2) => const { &[
            ease(MARU, "수정 가루가 별처럼 앉았습니다. 창가의 한 자리를 좋아하셨습니다."),
        ] },
        (Place::Throne, 3) => const { &[
            blush(MARU, "재가 아직 따뜻합니다. 불을 비우고 한 곡만 듣고 뛰어 내려가시던 분입니다."),
        ] },
        (Place::Throne, 4) => const { &[
            cry(MARU, "이 리본은 제가 매어 둔 것입니다. 맨 앞의 한 자리였지요. ...다음 외투를 보시겠습니까."),
        ] },
        (Place::Throne, 5) => const { &[
            ease(MARU, "다섯 분이 모두 자리에 앉으셨습니다. 빈자리를 세지 않는 밤은 오랜만입니다."),
            say(One, "저희가 찾아뵙고, 외투가 여기 있다고 전하겠습니다."),
            smile(MARU, "그 말씀이면 됩니다. 열다섯 닢을 넘지 않는 물건 하나를 골라 주십시오. 값은 이미 받았습니다."),
        ] },
        (Place::Throne, 6) => const { &[
            ease(MARU, "다섯 분이 모두 자리에 앉으셨습니다. 빈자리를 세지 않는 밤은 오랜만입니다."),
            blush(MARU, "그런데 드릴 물건이 남지 않았습니다. 열다섯 닢을 외투 주머니에 넣어 두었습니다. 받아 주십시오."),
        ] },
        (Place::Throne, 7) => const { &[
            say(MARU, "그 자리는 아니라 하십니다. 꽃잎이 붙은 외투입니다. 바람이 도는 뜰에서 오신 분이지요."),
        ] },
        (Place::Throne, 8) => const { &[
            say(MARU, "그 자리는 아니라 하십니다. 소매가 기름에 절었습니다. 톱니를 돌보시던 분이지요."),
        ] },
        (Place::Throne, 9) => const { &[
            say(MARU, "그 자리는 아니라 하십니다. 어깨에 수정 가루가 앉았습니다. 유리 지붕 밑에서 오신 분이지요."),
        ] },
        (Place::Throne, 10) => const { &[
            say(MARU, "그 자리는 아니라 하십니다. 자락에서 재가 떨어집니다. 큰 불 곁을 지키시던 분이지요."),
        ] },
        (Place::Throne, 11) => const { &[
            say(MARU, "그 자리는 아니라 하십니다. 깃에 무지개 리본이 있습니다. 가장 가까이에 계시던 분이지요."),
        ] },
        _ => &[],
    }
}

/// 되찾은 원소를 조금 나눠 줬을 때.
pub(crate) fn favor(place: Place) -> &'static [Line] {
    match place {
        Place::Garden => const { &[
            ease(PALANG, "좋구나. 다시 한번 이렇게 돌고 싶었다. ...이만 멈추마. 참새가 어지럽다는구나."),
            tease(One, "참새는 벌써 날아갔습니다."),
            blush(PALANG, "...들켰구나. 돌다가 떨어진 동전이 있으니 가져가서 쓰거라."),
        ] },
        Place::Clock => const { &[
            ease(JEKKAK, "...따뜻하다. 삼 초만 눈을 감겠다."),
            tease(One, "벌써 주무시는군요."),
            blush(JEKKAK, "자지 않았다. 늦었다고 따진 값은 이 동전으로 갚는다. ...일지에는 적지 마라."),
        ] },
        Place::Crystal => const { &[
            ease(GOLEM, "시원하오. 금 간 자리가 아물고 있소."),
            say(One, "거울도 보지 않고 어떻게 아십니까?"),
            blush(GOLEM, "...그렇군. 보지 않았소. 이 일은 비밀이오. 입막음 값을 받으시오."),
        ] },
        _ => &[],
    }
}

impl World {
    /// 말을 걸 수 있는 이웃. 물건이나 문 앞에서는 그쪽이 먼저다.
    pub fn neighbor(&self, p: Vec3) -> Option<&Folk> {
        let floor = self.level.floor.as_ref().filter(|f| self.story && self.level.door(p).is_none() && f.offer(p, &self.party).is_none())?;
        // 당목은 상 뒤에 앉아 있어 상 건너에서도 말을 건다.
        let reach = |f: &&Folk| f.pos.distance(p) < if f.who == DANGMOK { 3.6 } else { CHAT_REACH };
        floor.folks.iter().filter(reach).min_by(|a, b| a.pos.distance(p).total_cmp(&b.pos.distance(p)))
    }

    /// 이웃이 보는 쪽. 우물 마당의 너새와 반짝만 다가온 사람에게 천천히 돌아선다. 상의 동쪽 끝에 선 반짝은 상을 보고 있다.
    pub fn gaze(&self, folk: &Folk) -> Vec3 {
        let guest = folk.who == GOLEM && self.place() == Place::Well;
        let rest = if guest { Vec3::new(-0.7, 0.0, 0.7) } else { Vec3::Z };
        let ways = self.players.iter().flatten().map(|p| (p.pos - folk.pos).with_y(0.0));
        match ways.min_by(|a, b| a.length().total_cmp(&b.length())).filter(|_| folk.who == NEOSAE || guest) {
            Some(way) => rest.lerp(way.normalize_or(rest), ((6.0 - way.length()) / 2.5).clamp(0.0, 1.0)).normalize_or(rest),
            None => rest,
        }
    }

    /// 다음에 할 이야기의 번호. 다 들었으면 마지막 이야기를 되풀이한다.
    fn topic(&self, who: Speaker) -> Option<usize> {
        let open = || chats(who).iter().enumerate().filter(|(_, c)| (c.when)(&self.told)).map(|(n, _)| n);
        open().find(|&n| !self.told.contains(&Scene::Chat(who, n))).or_else(|| open().last())
    }

    /// 아직 안 들은 이야기가 있는지.
    pub fn has_news(&self, who: Speaker) -> bool {
        self.topic(who).is_some_and(|n| !self.told.contains(&Scene::Chat(who, n)))
    }

    /// 이야기를 꺼냈으면 `true`. 들은 이야기도 다시 들을 수 있다.
    pub(crate) fn chat(&mut self, pos: Vec3) -> bool {
        let Some(who) = self.neighbor(pos).filter(|_| self.talk.is_none()).map(|f| f.who) else { return false };
        let Some(n) = self.topic(who) else { return false };
        self.again(Scene::Chat(who, n))
    }

    /// 들은 이야기라도 다시 들려준다.
    pub(crate) fn again(&mut self, scene: Scene) -> bool {
        self.told.retain(|&s| s != scene);
        self.tell(scene)
    }

    /// 방울이 안뜰의 친구에게 닿았으면 `true`. 바라던 원소면 한 번 답례한다.
    pub(crate) fn treat(&mut self, at: Vec3, bubble: &Bubble) -> bool {
        let Some(floor) = &self.level.floor else { return false };
        let near = |f: &&Folk| !matches!(f.who, Keeper | Peddler(_)) && (f.pos + Vec3::Y).distance(at) < 1.2 + bubble.radius;
        let Some(Folk { who, pos }) = floor.folks.iter().find(near).cloned() else { return false };
        if let Boss(place) = who
            && let Some(prize) = place.prize()
            && bubble.element == WEAPONS[prize].bubble.element
            && self.tell(Scene::Favor(place))
        {
            self.party.purse += GIFT;
            (0..GIFT).for_each(|_| self.notify(Event::Coin, pos + Vec3::Y));
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rpg::{FLAME, GUST, TIDE};
    use crate::Input;

    fn hub(told: &[Scene]) -> World {
        let mut w = World::new(Level::of(Place::Garden));
        w.story = true;
        w.told = told.to_vec();
        w.told.push(Scene::Enter(Place::Hub));
        [GUST, FLAME, TIDE].into_iter().for_each(|g| w.party.own(g));
        w.join(0);
        w.enter(Place::Hub);
        w
    }

    fn near(w: &mut World, who: Speaker) {
        let at = w.level.floor.as_ref().unwrap().folks.iter().find(|f| f.who == who).unwrap().pos;
        w.players[0].as_mut().unwrap().pos = at + Vec3::new(if who == Keeper { 1.2 } else { 0.0 }, 0.5, 1.6);
        (0..10).for_each(|_| w.step([Input::default(); 2]));
    }

    /// 특수 동작으로 말을 걸고 끝까지 넘긴다.
    fn listen(w: &mut World) -> Option<Scene> {
        w.step([Input { special: true, ..Default::default() }, Input::default()]);
        let scene = w.talk.take().map(|t| t.scene);
        w.step([Input::default(); 2]);
        scene
    }

    #[test]
    fn friends_come_only_after_their_scene() {
        let all = [Scene::Won(Place::Garden), Scene::Won(Place::Clock), Scene::Won(Place::Crystal), Scene::Ending];
        for (seen, count) in [(0, 1), (1, 2), (3, 4), (4, 6)] {
            let w = hub(&all[..seen]);
            assert_eq!(w.level.floor.as_ref().unwrap().folks.len(), count);
            let text = serde_json::to_string(&w.save()).unwrap();
            let mut again = hub(&[]);
            assert!(again.restore(&serde_json::from_str(&text).unwrap()));
            assert_eq!(again.level.floor.as_ref().unwrap().folks.len(), count);
        }
    }

    #[test]
    fn everyone_tells_each_story_once_then_repeats_the_last() {
        let floors = [Place::Garden, Place::Clock, Place::Crystal, Place::Heart].map(Scene::Won);
        let all = [&floors[..], &[Scene::Enter(Place::Throne), Scene::Won(Place::Throne), Scene::Ending]].concat();
        for (told, who, expected) in [
            (&all[..1], Keeper, vec![0, 1, 3, 4, 5, 11, 11]),
            (&all[..3], Keeper, vec![0, 1, 5, 6, 11, 11]),
            (&all[..1], PALANG, vec![0, 1, 2, 2]),
            (&all[..3], JEKKAK, vec![0, 1, 3, 3]),
            (&all[..], GOLEM, vec![0, 2, 2]),
            (&all[..], CLOUD, vec![0, 2, 3, 4, 4]),
            (&all[..], Princess, vec![0, 1, 2, 3, 3]),
            // 도둑을 이기고 옥좌에 오르기 전, 옥좌에 다녀온 뒤, 엔딩 뒤.
            (&all[..4], Keeper, vec![8, 8]),
            (&all[..5], Keeper, vec![9, 9]),
            (&all[..], Keeper, vec![7, 10, 10]),
        ] {
            let mut w = hub(told);
            near(&mut w, who);
            for n in expected {
                assert_eq!(listen(&mut w), Some(Scene::Chat(who, n)));
            }
            assert!(!w.has_news(who));
        }
    }

    #[test]
    fn a_favor_needs_the_right_element_and_pays_once() {
        for (place, right, wrong) in [(Place::Garden, GUST, FLAME), (Place::Clock, FLAME, TIDE), (Place::Crystal, TIDE, GUST)] {
            let mut w = hub(&[Scene::Won(place)]);
            near(&mut w, Boss(place));
            for (weapon, thanked, purse) in [(wrong, false, 0), (right, true, GIFT), (right, false, GIFT)] {
                w.heroes[0].weapon = weapon;
                w.players[0].as_mut().unwrap().facing = Vec3::NEG_Z;
                let mut heard = false;
                for t in 0..90 {
                    w.step([Input { attack: t == 0, ..Default::default() }, Input::default()]);
                    heard |= w.talk.take().is_some_and(|t| t.scene == Scene::Favor(place));
                }
                assert_eq!((heard, w.party.purse), (thanked, purse), "{place:?} {weapon}");
            }
        }
    }
}
