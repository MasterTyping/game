//! 옥좌에서 오가는 말과 엔딩.

use crate::castle::Place;
use crate::story::Speaker::{self, Keeper, One, Princess, Two};
use crate::story::{Line, cry, say, shout, smile};

/// 싸움 상대로서의 아리.
const ARI: Speaker = Speaker::Boss(Place::Throne);
const CLOUD: Speaker = Speaker::Boss(Place::Heart);

pub(crate) const ENTER: &[Line] = &[
    smile(Princess, "어서 오세요. 딱 제시간이네요. 문은 제가 닫을게요."),
    say(One, "공주님, 같이 내려가요. 모리 할아버지가 기다리세요."),
    say(Princess, "벌써요? 걸쇠는 방금 걸었는데요. 안쪽에서요."),
    say(Two, "안쪽에서. 구슬이랑 똑같네."),
    say(One, "...구슬도 공주님이 잠근 거예요?"),
    say(Princess, "네. 꼬마 구름은 부탁을 들어준 것뿐이에요. 원소를 나눠 맡긴 것도, 편지를 띄운 것도 저고요."),
    say(One, "원소가 없으면 성이 떨어지잖아요."),
    say(Princess, "그러니 꼭 되찾아 주실 줄 알았어요. 한 번 길든 원소는 모이면 말을 잘 듣거든요."),
    say(Two, "우리가 배달을 해 준 거네."),
    smile(Princess, "옥좌로 오세요. 고생하셨으니 앉을 자리부터 드릴게요."),
];

pub(crate) const BOSS: &[Line] = &[
    say(One, "그 바람개비, 팔랑이 거잖아요. 열쇠랑 거울이랑 왕관도."),
    smile(ARI, "제가 보낸 선물이에요. 이제 다 쓰신 것 같아서 돌려받았어요. 심부름꾼의 망토도요."),
    say(One, "그걸 왜 전부 걸치고 있어요?"),
    say(ARI, "원소들이 길든 물건이라서요. 이러고 있으면 넷이 다 제 머리카락에서 노래해요."),
    say(Two, "어쩐지 머리가 무지개색이더라."),
    say(ARI, "이제 성을 하늘 끝까지 올릴 거예요. 거기서는 집에 간다는 말씀을 안 하시겠죠."),
    say(One, "우리는 가야 해요."),
    say(ARI, "다들 그러셨어요. 한 곡만 듣고 가겠다고."),
    smile(ARI, "제 빛깔이 바뀌면 약점도 바뀌어요. 알려 드려도 괜찮아요. 시간은 많으니까요."),
    shout(One, "온다. 빛깔을 보고 대롱을 바꾸자."),
];

pub(crate) const WON: &[Line] = &[
    cry(ARI, "...이상하다. 노래가 안 나와요. 겨우 며칠 쉬었는데."),
    say(One, "그 전에는 하루도 안 쉬었어요?"),
    cry(ARI, "제가 쉬면 성이 떨어지니까요. 생일에도 불렀고, 목이 쉰 날에도 불렀어요."),
    say(Two, "쉬고 싶다고 말한 적은 있어요?"),
    say(One, "왜 아무한테도 말 안 했어요?"),
    cry(ARI, "노래가 끝나면 다들 문을 닫고 가시거든요. 붙잡을 말을 못 찾았어요."),
    say(One, "그래서 저희 발소리를 세고 있었어요?"),
    cry(ARI, "...올라오는 발소리는 처음이었어요."),
    say(One, "일어날 수 있어요? 저 문까지 같이 가요. 꼬마 구름이 밖에 와 있어요."),
];

pub(crate) const ENDING: &[Line] = &[
    say(One, "바닥이 기울고 있어요. 공주님, 노래는요?"),
    cry(Princess, "...목이 안 열려요. 저 혼자서는 이제 안 되나 봐요."),
    say(CLOUD, "첫 소절은 내가 알아. 창밖에서 매일 들었으니까."),
    smile(One, "그다음은 저희가 할게요. 틀려도 웃기 없기예요."),
    smile(One, "성이 올라가요. 온실에서 물소리도 나고요. 원소들이 돌아갔나 봐요."),
    smile(Two, "박자는 엉망이었는데. 구름이 벌써 발밑이야!"),
    smile(Keeper, "내 모자! ...됐네, 가라지. 이렇게 높은 데서 잃어버리는 건 나쁘지 않군."),
    say(One, "그래도 거짓말은 거짓말이에요. 저희도 속았고, 아래층 친구들도 속았어요."),
    cry(Princess, "네. 제가 속였어요. 여러분도, 그분들도. 잘못했습니다."),
    cry(Princess, "너한테도. 매일 들려준다고 해 놓고 한 번도 안 불렀지. 미안해."),
    cry(CLOUD, "응. ...기다렸어. 나도 훔친 거, 미안해."),
    say(One, "그럼 약속해요. 노래는 나눠 부르고, 공주님도 쉬는 날을 갖기로."),
    say(Princess, "쉬는 날에는... 뭘 하면 되죠?"),
    smile(One, "성 밖에 나가 봐요. 저희가 데리러 올게요."),
    smile(Keeper, "나가는 길에 가게에 들르게. 수박을 잘라 두지. 그날은 외상도 받겠네."),
    say(CLOUD, "나는 이제 어디서 들어?"),
    smile(Princess, "옆자리에서. 문으로 들어와. 이제 안 잠글게."),
    smile(Princess, "그럼 한 곡만 더 할게요. 끝나면 다들 조심히 가세요. ...내일 또 오시고요."),
];
