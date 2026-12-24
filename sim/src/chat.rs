//! 말을 걸면 들려주는 이야기. 모리는 상점에 있고, 이긴 보스들은 안뜰로 놀러 온다.

use glam::Vec3;

use crate::World;
use crate::castle::Place;
use crate::level::{Level, Look};
use crate::rpg::{Bubble, Event, WEAPONS};
use crate::story::Speaker::{self, Boss, Keeper, One, Princess, Two};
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
            say(One, "직접 꿰매면 안 돼요?"),
            say(Keeper, "해 봤네. 삐뚤빼뚤해서 도로 뜯었지. ...기다리는 편이 낫겠더군."),
        ],
    },
    Chat {
        when: |t| !won(t, Place::Garden),
        lines: &[
            say(Keeper, "바닥이 흔들릴 때마다 화분을 하나씩 안쪽으로 옮기고 있네."),
            say(Two, "지금까지 몇 개나요?"),
            cry(Keeper, "벌써 열아홉 개째일세. 스무 번째는 놓을 자리가 없네."),
            say(One, "그 전에 다녀올게요."),
            smile(Keeper, "뛰다가 넘어지지나 말게."),
        ],
    },
    Chat {
        when: |t| !won(t, Place::Garden),
        lines: &[
            say(Keeper, "정원 끝에 바람의 정령이 하나 사네. 요즘은 참새가 놀러 가도 돌기만 하더군."),
            say(One, "전에는 안 그랬어요?"),
            say(Keeper, "참새가 날개 위에서 졸면 저녁까지 꼼짝도 안 하던 녀석이네. ...너무 세게는 말게."),
        ],
    },
    Chat {
        when: |t| won(t, Place::Garden) && !won(t, Place::Clock),
        lines: &[
            say(Keeper, "탑의 종이 요즘은 한밤중에도 울리네. 베개를 두 개 베도 소용없더군."),
            say(One, "밤에는 왜요?"),
            say(Keeper, "모르지. 딱 하루 종이 안 울렸는데, 탑 앞에서 누가 훌쩍이더군. 나가 보니 아무도 없었네."),
        ],
    },
    Chat {
        when: |t| won(t, Place::Garden) && !won(t, Place::Crystal),
        lines: &[
            say(Keeper, "온실 꽃에 물을 주러 갔다가 쫓겨났네. 내 콧김에 온몸이 뿌예진다나."),
            say(Two, "많이 뿌예졌어요?"),
            say(Keeper, "...조금. 두더지 코가 이런 걸 어쩌겠나."),
        ],
    },
    Chat {
        when: |t| won(t, Place::Garden) && !won(t, Place::Heart),
        lines: &[
            say(Keeper, "밤마다 문 앞에 빵을 하나 두네. 아침이면 부스러기만 남지."),
            say(One, "누가 먹는데요?"),
            say(Keeper, "발자국은 없고 바닥만 젖어 있더군. 비도 안 왔는데."),
            say(One, "누군지도 모르면서 계속 두시네요."),
            smile(Keeper, "배고픈 줄은 알지."),
        ],
    },
    Chat {
        when: |t| [Place::Garden, Place::Clock, Place::Crystal].iter().all(|&p| won(t, p)) && !won(t, Place::Heart),
        lines: &[
            say(Keeper, "꼭대기에 다녀오면 다 같이 저녁이나 먹지. 빵은 몇 개면 되겠나?"),
            say(One, "저희 거랑 모리 할아버지 거, 공주님 거요."),
            say(Keeper, "하나 더 굽겠네."),
            say(One, "그건 누구 건데요?"),
            smile(Keeper, "문 앞에 둘 것."),
        ],
    },
    Chat {
        when: ended,
        lines: &[
            say(Keeper, "밤마다 문 앞에 두던 빵 말일세. 이제는 안 두네."),
            say(One, "먹으러 오던 손님은요?"),
            smile(Keeper, "식탁에 앉아 있지. 들어오라고 했더니 의자부터 적셔 놓더군."),
        ],
    },
    Chat {
        when: |t| won(t, Place::Heart) && !t.contains(&Scene::Enter(Place::Throne)) && !ended(t),
        lines: &[
            say(Keeper, "공주님이 구슬에서 나오셨다고? 그런데 왜 안 내려오시나."),
            say(One, "옥좌로 올라오래요."),
            say(Keeper, "옥좌라. 도둑이 들기 전까지는 그 창에서 노래가 안 들린 밤이 없었네."),
            say(One, "한 번도요?"),
            cry(Keeper, "...여태 그게 이상한 줄도 몰랐군."),
        ],
    },
    Chat {
        when: |t| t.contains(&Scene::Enter(Place::Throne)) && !ended(t),
        lines: &[
            say(One, "공주님이 꾸민 일이었어요. 전부 다요."),
            cry(Keeper, "...모자를 기워 주시다가, 정원 밖에는 뭐가 있느냐고 물으신 적이 있네."),
            say(One, "뭐라고 하셨어요?"),
            cry(Keeper, "별것 없다고 했지. 바쁘신데 붙잡기 미안해서."),
            say(Keeper, "다시 올라갈 텐가? 빵을 하나 더 싸 주겠네. 공주님 걸로."),
        ],
    },
    Chat {
        when: ended,
        lines: &[
            say(Keeper, "쉬는 날이라고 공주님이 가게에 오셨네. 수박 앞에 한참을 서 계시더군."),
            say(One, "왜요?"),
            say(Keeper, "씨를 뱉어도 되느냐고 물으시더라고."),
            say(One, "그래서요?"),
            smile(Keeper, "나보다 멀리 뱉으셨네."),
        ],
    },
];

const WIND: &[Chat] = &[
    Chat {
        when: |_| true,
        lines: &[
            smile(PALANG, "왔구나. 구경 좀 하고 있었어. 안뜰은 처음이라."),
            say(One, "아직도 어지러워?"),
            smile(PALANG, "이제 괜찮아. 가만히 있으니까 참새가 앉더라. 두 마리나."),
            smile(One, "잘됐네."),
            say(PALANG, "잘됐지. ...그런데 딱 한 번만 더 돌아 보고 싶어. 바람 방울, 하나만 불어 줄래?"),
        ],
    },
    Chat {
        when: |t| !won(t, Place::Heart),
        lines: &[
            say(PALANG, "도둑님이 바람을 맡길 때 물어봤어. 옆에서 같이 돌아도 되냐고."),
            say(One, "뭐라고 했는데?"),
            cry(PALANG, "못 들은 척했지. 도느라 신났었거든."),
            say(One, "지금 물어보면?"),
            say(PALANG, "...다시는 안 물어볼 것 같아서 그래."),
        ],
    },
    Chat {
        when: |_| true,
        lines: &[
            smile(PALANG, "다시 붙고 싶으면 정원 끝으로 와. 먼저 가 있을게."),
            say(One, "저번에 졌잖아."),
            shout(PALANG, "그러니까 하자는 거지!"),
        ],
    },
    Chat {
        when: ended,
        lines: &[
            smile(PALANG, "꼬마 구름이랑 같이 돌았어. 걔, 돌면 비를 뿌리더라. 홀딱 젖었어."),
            say(One, "날개가 젖으면 못 날지 않아?"),
            smile(PALANG, "참새가 목욕하고 갔으니까 됐어."),
        ],
    },
];

const FIRE: &[Chat] = &[
    Chat {
        when: |_| true,
        lines: &[
            shout(JEKKAK, "안 잤다. 눈꺼풀을 점검하던 중이다."),
            say(One, "졸리면 자도 돼."),
            cry(JEKKAK, "자고 싶지. 불을 돌려주고 나니 발이 시려서 잠이 안 온다."),
            say(One, "불 방울이라도 불어 줄까?"),
            say(JEKKAK, "부탁한 적 없다. ...분다면 말리지는 않겠지만."),
        ],
    },
    Chat {
        when: |t| !won(t, Place::Heart),
        lines: &[
            say(JEKKAK, "도둑님은 아침마다 물었다. 간밤에 종이 몇 번 울렸느냐고."),
            say(One, "그건 왜?"),
            say(JEKKAK, "세다가 잠드는 모양이더군. 하루 빼먹었더니 탑 앞에 와서 앉아 있었다."),
            say(One, "그래서 그 뒤로는 매일 친 거야?"),
            say(JEKKAK, "당직이니까 친 거다."),
        ],
    },
    Chat {
        when: ended,
        lines: &[
            smile(JEKKAK, "야간 당직은 없앴다. 대신 노래 당번표를 짰지. 공주님 쉬는 날부터 적었다."),
            smile(One, "드디어 푹 자겠네."),
            shout(JEKKAK, "무슨 소리냐. 맨 앞자리를 맡아야지. 삼 초 먼저 가 있을 테니 늦지 마라."),
        ],
    },
    Chat {
        when: |t| !t.contains(&Scene::Enter(Place::Throne)) && !ended(t),
        lines: &[
            say(JEKKAK, "등의 태엽 열쇠는 선물이다. 누가 보냈는지는 모른다."),
            say(One, "모르는데 등에 꽂았어?"),
            say(JEKKAK, "쪽지가 있었다. '늘 수고 많으십니다.' ...그런 말은 처음 들었다."),
        ],
    },
];

const WATER: &[Chat] = &[
    Chat {
        when: |_| true,
        lines: &[
            say(GOLEM, "그렇게 빤히 보지 마. 볼 거면 말이라도 걸든가."),
            say(One, "목은 이제 괜찮아?"),
            smile(GOLEM, "덕분에. 고개를 드니까 하늘이 있더라. 거울에는 한 번도 안 비쳤는데."),
            say(One, "마음에 들어?"),
            say(GOLEM, "하늘은. 그런데 볕에 어깨가 자꾸 갈라져. 물 방울 하나만 불어 줄래?"),
        ],
    },
    Chat {
        when: |t| !won(t, Place::Heart),
        lines: &[
            say(GOLEM, "도둑님은 거울을 내밀면 고개를 돌렸어. 두건도 절대 안 벗고."),
            say(Two, "거울이 싫은가?"),
            cry(GOLEM, "...나도 왕관을 벗기 전에는 그런 얼굴이었을걸."),
        ],
    },
    Chat {
        when: ended,
        lines: &[
            smile(GOLEM, "공주님이 손거울을 돌려주러 왔길래, 꼬마 구름한테 빌려줬어."),
            say(One, "그걸? 네가?"),
            smile(GOLEM, "한참 보더니 묻더라. 이게 자기냐고. 그렇다고 했더니 웃었어."),
            say(One, "언제 돌려받을 건데?"),
            say(GOLEM, "...천천히."),
        ],
    },
];

const FRIEND: &[Chat] = &[
    Chat {
        when: |_| true,
        lines: &[
            say(CLOUD, "왔네. 백까지만 세 보고 안 오면 들어가려고 했어."),
            say(One, "몇까지 셌는데?"),
            cry(CLOUD, "...삼백이십."),
            smile(One, "다음에는 열까지만 세. 그 전에 올게."),
        ],
    },
    Chat {
        when: |t| t.contains(&Scene::Chat(Keeper, BREAD)),
        lines: &[
            cry(CLOUD, "모리네 빵 말이야. 몰래 먹은 거, 말해야 할까?"),
            say(One, "이미 아는 것 같던데."),
            say(CLOUD, "언제부터?"),
            say(One, "글쎄. 밤마다 하나씩 놓여 있었다며."),
            smile(CLOUD, "...그래서 늘 따뜻했구나."),
        ],
    },
    Chat {
        when: |_| true,
        lines: &[
            say(CLOUD, "별이 가까워졌어. 하나쯤 가져와도 모르지 않을까?"),
            shout(One, "야."),
            smile(CLOUD, "농담이야. 먼저 물어볼 거야. 빌려줄 수 있냐고."),
        ],
    },
    Chat {
        when: |_| true,
        lines: &[
            say(CLOUD, "비밀 지켜 달라는 부탁은 이제 안 받아."),
            say(One, "왜?"),
            say(CLOUD, "비밀이 있으니까 아무한테도 말을 못 걸겠더라고."),
            say(One, "노래해 달라는 부탁은?"),
            smile(CLOUD, "그건 받지. 오늘 내 차례야."),
        ],
    },
];

const ARI: &[Chat] = &[
    Chat {
        when: |_| true,
        lines: &[
            smile(Princess, "오늘은 쉬는 날이에요. 노래는 꼬마 구름 차례고요."),
            say(One, "쉬어 보니까 어때요?"),
            say(Princess, "...아침부터 목을 세 번 풀었어요. 버릇이라서요."),
            say(One, "그럼 들으러 가요. 이번에는 공주님이 창밖에서."),
            smile(Princess, "창문을 두드려도 되겠죠?"),
        ],
    },
    Chat {
        when: |_| true,
        lines: &[
            say(Princess, "그 편지, 여섯 번 고쳐 썼어요. 거짓말을 적는 줄에서 자꾸 손이 멈춰서요."),
            say(One, "그래도 띄웠잖아요."),
            cry(Princess, "네. 띄웠어요. 그건 제 잘못이에요."),
            say(One, "다음에는 그냥 놀러 오라고 써요. 받으러 올게요."),
            smile(Princess, "다음 건 초대장이에요. 돌아가는 길도 적어 둘게요."),
        ],
    },
    Chat {
        when: |_| true,
        lines: &[
            say(Princess, "선물을 하나씩 돌려드리러 다녔어요. 사과도 같이요."),
            say(One, "다들 뭐래요?"),
            say(Princess, "팔랑 씨는 같이 돌자고 했고, 째깍 씨는 삼 초 늦었다고 하셨어요."),
            say(One, "반짝은요?"),
            smile(Princess, "팔이 너무 커서 손거울을 못 들겠대요. 그래서 저녁까지 들어 드렸죠."),
        ],
    },
];

/// 되찾은 원소를 조금 나눠 줬을 때.
pub(crate) fn favor(place: Place) -> &'static [Line] {
    match place {
        Place::Garden => const { &[
            smile(PALANG, "어, 어어... 돈다! 잠깐, 그만. 참새가 어지럽대."),
            smile(One, "참새 핑계 대지 마."),
            smile(PALANG, "...들켰네. 돌다가 떨어진 동전인데, 너희 써."),
        ] },
        Place::Clock => const { &[
            smile(JEKKAK, "...따뜻하군. 삼 초만 눈을 감겠다."),
            say(One, "벌써 자는데."),
            say(JEKKAK, "안 잔다. 지각했다고 뭐라 한 건... 이걸로 갚지..."),
        ] },
        Place::Crystal => const { &[
            smile(GOLEM, "아... 시원하다. 금 간 데가 아무는 거 보여?"),
            say(One, "거울도 안 보고 어떻게 알아?"),
            smile(GOLEM, "그러게. 안 봤네. ...이건 비밀이야. 자, 입막음 값."),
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
            (&all[..1], Keeper, vec![3, 4, 5, 5]),
            (&all[..3], Keeper, vec![5, 6, 6]),
            (&all[..1], PALANG, vec![0, 1, 2, 2]),
            (&all[..3], JEKKAK, vec![0, 1, 3, 3]),
            (&all[..], GOLEM, vec![0, 2, 2]),
            (&all[..], CLOUD, vec![0, 2, 3, 3]),
            (&all[..], Princess, vec![0, 1, 2, 2]),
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
