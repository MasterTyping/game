//! 말을 걸면 들려주는 이야기. 모리는 상점에 있고, 이긴 보스들은 안뜰로 놀러 온다.

use glam::Vec3;

use crate::World;
use crate::castle::Place;
use crate::level::{Level, Look};
use crate::rpg::{Bubble, Event, WEAPONS};
use crate::story::Speaker::{self, Boss, Keeper, One, Princess};
use crate::story::{Line, Scene, cry, say, shout, smile};

const CHAT_REACH: f32 = 2.4;
/// 부탁을 들어주면 받는 동전.
const GIFT: u32 = 10;

const PALANG: Speaker = Boss(Place::Garden);
const JEKKAK: Speaker = Boss(Place::Clock);
const GOLEM: Speaker = Boss(Place::Crystal);
const CLOUD: Speaker = Boss(Place::Heart);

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
        _ => &[],
    }
}

const MORI: &[Chat] = &[
    Chat {
        when: |t| !won(t, Place::Garden),
        lines: &[
            say(Keeper, "모자? 봄마다 공주님이 챙을 기워 주셨지. 올해는 아직이네."),
            say(One, "직접 꿰매시면 안 돼요?"),
            say(Keeper, "해 봤네. 바늘땀이 두더지 굴처럼 휘어서 도로 뜯었지. 솜씨에도 임자가 있더군."),
        ],
    },
    Chat {
        when: |t| !won(t, Place::Garden),
        lines: &[
            say(Keeper, "성이 내려앉을 때마다 화분을 하나씩 안으로 옮기고 있네."),
            say(One, "지금까지 몇 개예요?"),
            cry(Keeper, "열아홉. 스무 번째는 놓을 자리가 없네."),
            say(One, "그 전에 다녀올게요."),
            smile(Keeper, "외상 같은 말이군. ...이번 한 번은 달아 두지."),
        ],
    },
    Chat {
        when: |t| !won(t, Place::Garden),
        lines: &[
            say(Keeper, "정원 끝에 바람의 정령이 사네. 날개에서 참새가 졸면 저녁까지 꼼짝 않던 녀석이지."),
            say(One, "지금은요?"),
            say(Keeper, "참새가 놀러 가도 돌기만 하더군. ...바람은 되찾되, 너무 몰아붙이지는 말게."),
        ],
    },
    Chat {
        when: |t| won(t, Place::Garden) && !won(t, Place::Clock),
        lines: &[
            say(Keeper, "요즘은 탑의 종이 한밤중에도 울리네. 베개를 둘이나 베도 소용없더군."),
            say(One, "밤마다요?"),
            say(Keeper, "하루는 걸렀지. 조용해서 깼더니, 탑 앞에서 누가 울고 있더군."),
            say(Keeper, "등불을 들고 나가 봤네만 아무도 없었네. 돌바닥만 젖어 있었지."),
        ],
    },
    Chat {
        when: |t| won(t, Place::Garden) && !won(t, Place::Crystal),
        lines: &[
            say(Keeper, "온실에 물을 주러 갔다가 수정 덩치한테 쫓겨났네. 내 콧김에 온몸이 뿌예진다더군."),
            say(One, "많이 뿌예졌어요?"),
            say(Keeper, "...조금. 꽃보다 그 덩치가 더 목말라 보이던데, 그 말은 못 하고 왔네."),
        ],
    },
    Chat {
        when: |t| won(t, Place::Garden) && !won(t, Place::Heart),
        lines: &[
            say(Keeper, "밤마다 갓 구운 빵을 하나 문 앞에 놓네. 아침이면 부스러기만 남지."),
            say(One, "누가 먹는데요?"),
            say(Keeper, "발자국은 없고 문턱만 젖어 있더군. 비도 안 왔는데."),
            say(One, "누군지도 모르고 계속 놓으시는 거예요?"),
            smile(Keeper, "배고픈 손님이 이름까지 대야 하나."),
        ],
    },
    Chat {
        when: |t| [Place::Garden, Place::Clock, Place::Crystal].iter().all(|&p| won(t, p)) && !won(t, Place::Heart),
        lines: &[
            say(Keeper, "꼭대기에 다녀오면 다 같이 저녁이나 들지. 빵은 몇 개면 되겠나?"),
            say(One, "먹을 사람 수대로요. 공주님 것까지."),
            say(Keeper, "하나 더 굽겠네. 문 앞에 둘 것도 있으니."),
            say(One, "다 앉을 수 있어요?"),
            smile(Keeper, "의자는 넉넉하네. 예전에 위에서 빌려 온 게 있지."),
        ],
    },
    Chat {
        when: ended,
        lines: &[
            say(Keeper, "이제 빵은 문 앞에 안 두네."),
            say(One, "먹으러 오던 손님은요?"),
            smile(Keeper, "식탁에 앉아 있지. 들어오라는 한마디면 될 것을. 방석부터 적셔 놓더군."),
        ],
    },
    Chat {
        when: |t| won(t, Place::Heart) && !t.contains(&Scene::Enter(Place::Throne)) && !ended(t),
        lines: &[
            say(Keeper, "공주님이 구슬에서 나오셨다고? 그런데 왜 안 내려오시나."),
            say(One, "옥좌에서 기다리신대요."),
            say(Keeper, "옥좌라. 예전에는 밤마다 다들 거기 모여 같이 불렀네. 나는 낮은 소리였지."),
            say(One, "지금은 왜 안 부르세요?"),
            say(Keeper, "수박 따는 철에 하룻밤 빠졌네. 성은 잘만 떠 있더군. 그래서 다음 날도 빠졌지."),
            say(One, "공주님은 뭐라고 하셨어요?"),
            cry(Keeper, "아무 말씀 없으셨네. ...이듬해 봄에도 모자는 기워 주시더군."),
        ],
    },
    Chat {
        when: |t| t.contains(&Scene::Enter(Place::Throne)) && !ended(t),
        lines: &[
            say(One, "공주님이 꾸미신 일이었어요. 편지도, 도둑도요."),
            cry(Keeper, "...모자를 기워 주시다가 물으신 적이 있네. 정원 밖에는 뭐가 있느냐고."),
            say(One, "뭐라고 하셨어요?"),
            cry(Keeper, "별것 없다고 했지. 바쁘신 줄 알고."),
            say(Keeper, "다시 올라갈 텐가? 빵을 싸 주겠네. 공주님 몫까지."),
        ],
    },
    Chat {
        when: ended,
        lines: &[
            say(Keeper, "쉬는 날이라고 공주님이 가게에 오셨네. 수박 앞에 한참 서 계시더군."),
            say(One, "사시려고요?"),
            say(Keeper, "씨를 뱉어도 되느냐고 물으시기에, 성의 법도에는 안 적혀 있다고 했네."),
            say(One, "그래서 뱉으셨어요?"),
            smile(Keeper, "나보다 멀리."),
        ],
    },
    Chat {
        when: |t| won(t, Place::Garden) && !won(t, Place::Heart),
        lines: &[
            say(Keeper, "첫 노래지기 벼리 이야기일세. 삼백 년 전 큰 홍수가 나서, 이 언덕이 다 잠길 판이었네."),
            say(Keeper, "벼리가 흙과 바람과 불과 물에게 부탁했지. 성을 하늘로 들어 달라고."),
            say(One, "그냥 들어줬어요?"),
            say(Keeper, "값을 묻더라네. 가진 게 노래뿐이라 그걸 내놓았지. 밤마다 한 곡씩."),
            say(One, "언제까지요?"),
            say(Keeper, "그걸 안 정했다더군. 옛 분들도 셈이 어두웠지."),
        ],
    },
];

const WIND: &[Chat] = &[
    Chat {
        when: |_| true,
        lines: &[
            smile(PALANG, "왔구나. 안뜰은 처음이라 구경하고 있었어. 가만히 있으니까 참새가 앉더라."),
            say(One, "산들바람도 괜찮아?"),
            say(PALANG, "나쁘지 않아. 여전히 아무도 이름은 안 묻지만."),
            smile(One, "팔랑이잖아. 나는 아는데."),
            smile(PALANG, "...그럼 부탁 하나만. 딱 한 번만 더 돌아 보고 싶어. 바람 방울 하나만 불어 줄래?"),
        ],
    },
    Chat {
        when: |t| !won(t, Place::Heart),
        lines: &[
            say(PALANG, "도둑님이 바람을 맡기면서 물었어. 옆에서 같이 돌아도 되냐고."),
            say(One, "뭐라고 했는데?"),
            cry(PALANG, "못 들은 척했지. 바로 옆이었으니까, 도둑님도 알았을 거야."),
            say(One, "지금 물어보면?"),
            say(PALANG, "대답은 벌써 정해 놨어. 그런데 다시는 안 물어볼 것 같아."),
        ],
    },
    Chat {
        when: |_| true,
        lines: &[
            smile(PALANG, "다시 붙고 싶으면 정원 끝으로 와. 먼저 가 있을게."),
            say(One, "저번에 졌잖아."),
            smile(PALANG, "그러니까 하자는 거지. 이긴 쪽이 먼저 그러는 거 봤어?"),
        ],
    },
    Chat {
        when: ended,
        lines: &[
            smile(PALANG, "꼬마 구름이랑 같이 돌았어. 이번에는 내가 먼저 물어봤지."),
            say(One, "뭐래?"),
            say(PALANG, "못 들은 척하던데. 그러면서 벌써 돌고 있더라."),
            smile(PALANG, "돌 때마다 비를 뿌려서 나만 홀딱 젖었어. 참새는 목욕했다고 좋아하고."),
        ],
    },
];

const FIRE: &[Chat] = &[
    Chat {
        when: |_| true,
        lines: &[
            shout(JEKKAK, "안 잤다. 눈꺼풀을 점검했다."),
            say(One, "몇 번이나?"),
            cry(JEKKAK, "세 번. 불을 돌려주고 나니 발이 시리다. 더는 못 잔다."),
            say(One, "불 방울이라도 불어 줄까?"),
            say(JEKKAK, "부탁한 적 없다. 분다면 말리지는 않겠다. 막으라는 규정이 없으니까."),
        ],
    },
    Chat {
        when: |t| !won(t, Place::Heart),
        lines: &[
            say(JEKKAK, "도둑님은 아침마다 물었다. 간밤에 종이 몇 번 울렸느냐고."),
            say(One, "그건 왜?"),
            say(JEKKAK, "자기가 센 것과 맞춰 봤다. 하루 빼먹었더니 탑 앞에 와서 앉아 있었다."),
            say(One, "그래서 그 뒤로는 매일 쳤구나."),
            say(JEKKAK, "당직이니까 친 거다. 한 번씩 더 친 건 계산 착오고."),
        ],
    },
    Chat {
        when: ended,
        lines: &[
            smile(JEKKAK, "당직표를 노래 당번표로 바꿨다. 공주님 쉬는 날부터 적었다."),
            say(One, "그날은 일지에 뭐라고 써?"),
            smile(JEKKAK, "비워 둔다. 일지에 빈칸이 생긴 건 처음이다. 보기 좋다."),
            smile(One, "이제 밤에는 자겠네."),
            say(JEKKAK, "노래가 '누가 이 밤을 지키나' 물으면 내가 손을 든다. 자는 건 그다음이다."),
        ],
    },
    Chat {
        when: |t| !t.contains(&Scene::Enter(Place::Throne)) && !ended(t),
        lines: &[
            say(JEKKAK, "등의 태엽 열쇠는 이름 없이 왔다. 쪽지만 있었지. '늘 수고 많으십니다.'"),
            say(One, "누가 보냈는지도 모르고 꽂았어?"),
            say(JEKKAK, "그런 말은 처음 들었으니까. 글씨는 당직표에 손님을 적어 둔 것과 같았다."),
            say(One, "수상하잖아. 일지에는 적었어?"),
            say(JEKKAK, "'이상 없음'이라고 적었다. 공주님이 쉰 날은 하루도 없는데, 앞장도 전부 '이상 없음'이다."),
            cry(JEKKAK, "그게 이상한 줄은 몰랐다."),
        ],
    },
];

const WATER: &[Chat] = &[
    Chat {
        when: |_| true,
        lines: &[
            say(GOLEM, "또 왔네. 볼 거면 말이라도 걸든가."),
            say(One, "목은 이제 괜찮아?"),
            smile(GOLEM, "덕분에. 고개를 드니까 하늘이 있던데. 왜 아무도 말 안 해 줬어?"),
            say(One, "마음에 들어?"),
            say(GOLEM, "하늘은. 볕이 문제지. 어깨가 자꾸 갈라져. 물 방울 하나만 불어 줄래?"),
        ],
    },
    Chat {
        when: |t| !won(t, Place::Heart),
        lines: &[
            say(GOLEM, "도둑님은 거울을 내밀면 고개를 돌렸어. 두건도 절대 안 벗고."),
            say(One, "거울이 싫었나?"),
            cry(GOLEM, "...왕관을 벗기 전에는 나도 그런 얼굴이었을걸."),
        ],
    },
    Chat {
        when: ended,
        lines: &[
            smile(GOLEM, "공주님이 손거울을 돌려주러 왔길래, 꼬마 구름한테 빌려줬어."),
            say(One, "그걸? 네가?"),
            smile(GOLEM, "한참 들여다보더니 이게 자기냐고 묻잖아. 그렇다고 했더니 웃었어."),
            say(One, "언제 돌려받을 건데?"),
            say(GOLEM, "천천히. 요즘은 물을 들여다보거든."),
        ],
    },
    Chat {
        when: |t| !t.contains(&Scene::Enter(Place::Throne)) && !ended(t),
        lines: &[
            say(GOLEM, "공주님 목소리가 온실에 들리던 날, 손거울에 물기가 맺히더니 그 얼굴이 비쳤어."),
            say(One, "어땠는데?"),
            say(GOLEM, "목소리는 차분했잖아. 거울 속에서는 울고 있었어. 물은 거짓을 못 비추거든."),
            say(One, "갇혀 있었으니까 무서웠겠지."),
            say(GOLEM, "나도 그런 줄 알았어. 그런데 문은 한 번도 안 봤어. 내내 창밖만 보던데."),
        ],
    },
];

const FRIEND: &[Chat] = &[
    Chat {
        when: |_| true,
        lines: &[
            say(CLOUD, "왔네. 백까지 세고 안 오면 들어가려고 했어."),
            say(One, "몇까지 셌는데?"),
            cry(CLOUD, "...삼백이십."),
            smile(One, "다음에는 안에서 세. 문 열려 있잖아."),
        ],
    },
    Chat {
        when: |t| t.contains(&Scene::Chat(Keeper, BREAD)),
        lines: &[
            cry(CLOUD, "모리네 빵 말이야. 몰래 먹은 거, 말해야 할까?"),
            say(One, "이미 아는 것 같던데."),
            say(CLOUD, "어떻게?"),
            say(One, "앉은 데마다 젖잖아. 그걸 보고도 밤마다 새로 구워 놓으셨대."),
            smile(CLOUD, "...그래서 늘 따뜻했구나."),
        ],
    },
    Chat {
        when: |_| true,
        lines: &[
            say(CLOUD, "성이 높아져서 별이 가까워. 하나쯤 가져와도 모르지 않을까?"),
            shout(One, "또?"),
            smile(CLOUD, "농담이야. 먼저 물어볼 거야. 언제까지 빌려줄 수 있냐고."),
        ],
    },
    Chat {
        when: |_| true,
        lines: &[
            say(CLOUD, "비밀 지켜 달라는 부탁은 이제 안 받아."),
            say(One, "왜?"),
            say(CLOUD, "비밀이 있으면 말을 못 걸겠더라. 입을 열면 그것부터 나올 것 같아서."),
            say(One, "노래해 달라는 부탁은?"),
            smile(CLOUD, "그건 받지. 오늘 내 차례야. 창문 열어 놓고 들어."),
        ],
    },
    Chat {
        when: |_| true,
        lines: &[
            say(CLOUD, "내가 놓친 무리 있잖아. 지난밤에 성 위를 지나갔어. 같이 가재."),
            say(One, "그래서?"),
            say(CLOUD, "내가 부를 차례라 안 된다고 했지. 그랬더니 다들 멈춰서 끝까지 듣고 갔어."),
            say(One, "따라가고 싶지는 않았어?"),
            smile(CLOUD, "봄에 다시 온대. 그때는 다녀올 거야. 창문은 열어 두고 가면 되니까."),
        ],
    },
];

const ARI: &[Chat] = &[
    Chat {
        when: |_| true,
        lines: &[
            smile(Princess, "오늘은 쉬는 날이에요. 그런데 아침부터 목을 세 번이나 풀었어요."),
            say(One, "부를 일도 없는데요?"),
            say(Princess, "버릇이라서요. 쉬는 데는 아직 솜씨가 없네요."),
            say(One, "그럼 들으러 가요. 이번에는 공주님이 창밖에서."),
            smile(Princess, "좋아요. 다 듣고 나면 창문을 두드려도 되겠죠?"),
        ],
    },
    Chat {
        when: |_| true,
        lines: &[
            say(Princess, "그 편지, 여섯 번 고쳐 썼어요. 틀린 말은 한 줄도 없게요."),
            say(One, "빠진 줄은 있었죠."),
            cry(Princess, "네. 알고 뺐으니 그게 더 나빴어요. 제 잘못이에요."),
            say(One, "다음에는 뭐라고 쓸 거예요?"),
            smile(Princess, "다음 건 초대장이에요. 돌아가는 길도 적어 둘게요."),
        ],
    },
    Chat {
        when: |_| true,
        lines: &[
            say(Princess, "선물을 하나씩 돌려드리고 왔어요. 사과도 같이요."),
            say(One, "다들 뭐래요?"),
            say(Princess, "팔랑 씨는 같이 돌자고 했고, 째깍 씨는 사과가 삼 초 늦었다고 하셨어요."),
            say(One, "반짝은요?"),
            smile(Princess, "손거울을 들고 있어 달래요. 그래서 저녁까지 들었죠. 그만하면 싼값이에요."),
        ],
    },
    Chat {
        when: |_| true,
        lines: &[
            say(Princess, "어젯밤에 처음으로 성 밖에 나가 봤어요. 구름 아래 언덕까지요. 거기서도 노래가 들리던데요."),
            say(One, "밤마다 들렸어요."),
            say(Princess, "꼬마 구름이 '누가 이 밤을 지키나' 묻는데, 받아 부르려다 웃음이 나서 박을 놓쳤어요."),
            say(One, "들어 보니까 어땠어요?"),
            smile(Princess, "...좋은 노래더라고요. 저는 몰랐어요."),
        ],
    },
];

/// 되찾은 원소를 조금 나눠 줬을 때.
pub(crate) fn favor(place: Place) -> &'static [Line] {
    match place {
        Place::Garden => const { &[
            smile(PALANG, "돈다. 이 느낌이었지. ...그만할래. 참새가 어지럽대."),
            smile(One, "참새 핑계 대지 마."),
            smile(PALANG, "들켰네. 돌다가 떨어진 동전이야. 가져가서 써."),
        ] },
        Place::Clock => const { &[
            smile(JEKKAK, "...따뜻하군. 삼 초만 눈을 감겠다."),
            say(One, "벌써 자는데."),
            say(JEKKAK, "안 잔다. 늦었다고 트집 잡은 값은 이걸로 갚지. ...일지에는 쓰지 마라."),
        ] },
        Place::Crystal => const { &[
            smile(GOLEM, "시원하다. 금 간 데가 아물고 있어."),
            say(One, "거울도 안 보고 어떻게 알아?"),
            smile(GOLEM, "그러게. 안 봤네. ...이건 비밀이야. 받아, 입막음 값."),
        ] },
        _ => &[],
    }
}

impl World {
    /// 말을 걸 수 있는 이웃. 물건이나 문 앞에서는 그쪽이 먼저다.
    pub fn neighbor(&self, p: Vec3) -> Option<&Folk> {
        let floor = self.level.floor.as_ref().filter(|f| self.story && self.level.door(p).is_none() && f.offer(p, &self.party).is_none())?;
        floor.folks.iter().filter(|f| f.pos.distance(p) < CHAT_REACH).min_by(|a, b| a.pos.distance(p).total_cmp(&b.pos.distance(p)))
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
        self.told.retain(|&s| s != Scene::Chat(who, n));
        self.tell(Scene::Chat(who, n))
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
            self.notify(Event::Pick, pos + Vec3::Y);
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
            (&all[..1], Keeper, vec![3, 4, 5, 11, 11]),
            (&all[..3], Keeper, vec![5, 6, 11, 11]),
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
