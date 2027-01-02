//! 말을 걸면 들려주는 이야기. 이긴 보스들은 안뜰로 놀러 온다.

use glam::Vec3;

use crate::World;
use crate::castle::Place;
use crate::level::{Level, Look};
use crate::rpg::{Bubble, Event, WEAPONS};
use crate::story::Speaker::{self, Boss, Byeotnwi, Gatekeeper, Greng, Keeper, One, Seogi, Two};
use crate::story::{Line, Scene, blush, cry, ease, say, shout, smile, tease, wonder};

pub(crate) const CHAT_REACH: f32 = 2.4;
/// 부탁을 들어주면 받는 동전.
const GIFT: u32 = 10;

const PALANG: Speaker = Boss(Place::Garden);
const NEOSAE: Speaker = Boss(Place::Roof);
const DANGMOK: Speaker = Boss(Place::Belfry);
const JEKKAK: Speaker = Boss(Place::Clock);
const GOLEM: Speaker = Boss(Place::Crystal);

/// 말을 걸 수 있는 이웃. `pos`는 발밑이다.
#[derive(Clone, Debug)]
pub struct Folk {
    pub who: Speaker,
    pub pos: Vec3,
}

/// 안뜰의 모리.
pub(crate) fn keeper(pos: Vec3) -> Vec<Folk> {
    vec![Folk { who: Keeper, pos }]
}

/// 지금까지 본 장면에 맞춰 안뜰에 친구들을 세운다.
pub(crate) fn gather(level: &mut Level, told: &[Scene]) {
    if level.floor_mut().place != Place::Hub {
        return;
    }
    let v = Vec3::new;
    // 저마다 제 층의 문 곁에 있다.
    let friends = [
        (PALANG, Scene::Won(Place::Garden), v(57.0, 0.0, -5.4)),
        (JEKKAK, Scene::Won(Place::Clock), v(17.6, 16.5, -12.6)),
        (GOLEM, Scene::Won(Place::Crystal), v(137.0, 16.5, -12.4)),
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

/// 앞에서부터 하나씩 나온다. 저장 파일이 번호로 기억하므로 새 이야기는 뒤에 붙인다.
pub(crate) fn chats(who: Speaker) -> &'static [Chat] {
    match who {
        Keeper => MORI,
        PALANG => WIND,
        JEKKAK => FIRE,
        GOLEM => WATER,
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
        when: |t| won(t, Place::Heart) && !t.contains(&Scene::Enter(Place::Throne)),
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
        when: |t| t.contains(&Scene::Enter(Place::Throne)),
        lines: &[
            say(One, "편지도 도둑도, 모두 공주님이 꾸미신 일이었습니다."),
            cry(Keeper, "...모자를 기워 주시다가 물으신 적이 있네. 정원 밖에는 무엇이 있느냐고."),
            say(One, "무엇이라고 답하셨습니까?"),
            blush(Keeper, "별것 없다고 했네. 바쁘신 줄 알았지."),
            say(Keeper, "다시 올라가겠나? 빵을 싸 주겠네. 공주님 몫까지 가져가게."),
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
        when: |t| !t.contains(&Scene::Enter(Place::Throne)),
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
        when: |t| !won(t, Place::Glass) && !t.contains(&Scene::Enter(Place::Throne)),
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
pub(crate) const GUEST: usize = 3;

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
        let near = |f: &&Folk| f.who != Keeper && (f.pos + Vec3::Y).distance(at) < 1.2 + bubble.radius;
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
        let all = [Scene::Won(Place::Garden), Scene::Won(Place::Clock), Scene::Won(Place::Crystal)];
        for (seen, count) in [(0, 1), (1, 2), (3, 4)] {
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
        let all = [&floors[..], &[Scene::Enter(Place::Throne)]].concat();
        for (told, who, expected) in [
            (&all[..1], Keeper, vec![0, 1, 3, 4, 5, 9, 9]),
            (&all[..3], Keeper, vec![0, 1, 5, 6, 9, 9]),
            (&all[..1], PALANG, vec![0, 1, 2, 2]),
            (&all[..3], JEKKAK, vec![0, 1, 2, 2]),
            (&all[..3], GOLEM, vec![0, 1, 2, 2]),
            // 도둑을 이기고 옥좌에 오르기 전, 옥좌에 다녀온 뒤.
            (&all[..4], Keeper, vec![7, 7]),
            (&all[..5], Keeper, vec![8, 8]),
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
